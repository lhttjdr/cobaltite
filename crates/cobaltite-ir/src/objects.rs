//! Object-oriented COBOL, as IBM has it for Java: classes written in COBOL with their factory
//! and object data, methods, INVOKE, and object references. On z/OS these classes are Java
//! classes. Here only those written in COBOL can be executed, and java.lang.Object is the root of
//! each hierarchy, with only what the manuals name of it: NEW and `equals`.
//!
//! Micro Focus has its own, of native OO COBOL (HRLHLHOOXT01 to 08, and "OO Programming with
//! Object COBOL" of Server Express 2.0): classes are named by the files which CLASS-CONTROL gives
//! them, each class has a class object with data of its own, methods are found by their names
//! alone and get their parameters as CALL gives them, and Base and Behavior of the class library
//! give the methods which create and destroy objects.

use std::fmt;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::objects::CLASS_INITIALIZATION;
use cobaltite_runtime::{Figurative, Floating, Kind, Number, Signs, Repr};
use cobaltite_semantics::{Definition, ItemId, Target, Usage};

use crate::length::Length;
use crate::lower::Lowerer;
use crate::operands::Value;
use crate::statements::{part, Context};
use crate::syntax::{error, nodes, parts, text_of, unsupported, upper, Part, Result};
use crate::*;

/// The class at the root of all others.
pub const ROOT: &str = "java.lang.Object";

/// [MF] The file of the class Base of the class library, at the root of those which have its
/// methods ("OO Programming with Object COBOL", 11.3). A class which inherits from no class has
/// [`Unit::Class`] with an empty parent.
pub const BASE: &str = "base";

/// What a program of the IR is.
#[derive(Clone, Debug, Default)]
pub enum Unit {
    #[default]
    Program,
    /// [MF] A function of the user, which FUNCTION-ID defines (HRLHLHPDFX08). Nothing which looks for a program finds it: the start of the
    /// run, CALL, CANCEL. Only [`End::Activate`] names it.
    Function,
    /// A class, by the names which Java has for it and for the class it inherits from. It has
    /// no statements, and the programs in it are its factory and object definitions. For Micro
    /// Focus the names are those of the files which CLASS-CONTROL gives, in lower case.
    /// `word` is the name in CLASS-ID, in upper case.
    /// For a class extension of Micro Focus, `extends` is the file of the class it extends, and
    /// `parent` is empty.
    /// `initializes` tells that it has a PROCEDURE DIVISION, which is executed once, before the
    /// first message to the class or a class which inherits from it (11.4.2).
    /// `with_data` tells that it inherits from its parent, or extends a class, WITH DATA: its
    /// data begins with a copy of the definitions of that of the other class, and so has the
    /// same place in each object (11.3.2.1, 11.3.2.2).
    /// `is_abstract` tells that the class is ABSTRACT, of which no instance can be made (17.2 of lrooxt
    /// in Object COBOL 4.1).
    /// `position` is where its CLASS-ID is.
    Class { name: String, parent: String, word: String, extends: Option<String>, initializes: bool, with_data: bool, is_abstract: bool, position: Position },
    /// The data of the factory of a class, of which there is one. The methods in it are factory
    /// methods.
    Factory,
    /// The data which each object of a class has a copy of, as it is at first. The methods in it
    /// are instance methods.
    Object,
    Method(Method),
}

/// A method. Its parameters are in its own data, as each invocation has its own.
#[derive(Clone, Debug)]
pub struct Method {
    /// As METHOD-ID has it, which is also its case.
    pub name: String,
    pub is_factory: bool,
    /// Those of the parameters, which are in [`Program::by_value`].
    pub parameters: Vec<Java>,
    /// That of what is after RETURNING, which is [`Program::returning`].
    pub returning: Option<Java>,
    /// For an instance method: where it has the object it was invoked on, SELF. For Micro Focus
    /// also for a class method, where it is the class object.
    pub myself: Option<Place>,
    /// [MF] Where an instance method has the class object of SELF, SELFCLASS.
    pub selfclass: Option<Place>,
    /// [MF] PRIVATE: it "may be invoked only from within the containing class" (HRLHLHPDFX06), see [`check_classes`].
    pub is_private: bool,
    /// [MF] ABSTRACT: it "must be overridden in every derived class that is not itself ABSTRACT" (HRLHLHPDFX06), see
    /// [`check_classes`].
    pub is_abstract: bool,
    /// Where its METHOD-ID is.
    pub position: Position,
}

impl Method {
    /// [MF] Whether it is the class initialization code of its class, which no message starts.
    pub fn is_class_initialization(&self) -> bool {
        self.name == CLASS_INITIALIZATION
    }
}

/// [MF] The class initialization code of a class which `initializes`: the method in its CLASS-OBJECT paragraph, or without
/// such a paragraph the class itself.
pub fn class_initialization(programs: &[Program], class: usize) -> usize {
    let is_it = |p: &Program| matches!(&p.unit, Unit::Method(m) if m.is_class_initialization()) && p.parent.and_then(|unit| programs[unit].parent) == Some(class);
    programs.iter().position(is_it).unwrap_or(class)
}

/// The types which COBOL and Java have in common: a method is found by them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Java {
    Boolean,
    Byte,
    Short,
    Int,
    Long,
    Float,
    Double,
    Char,
    /// An object reference to this class, by the name which Java has for it.
    Class(String),
}

impl fmt::Display for Java {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = match self {
            Java::Boolean => "boolean",
            Java::Byte => "byte",
            Java::Short => "short",
            Java::Int => "int",
            Java::Long => "long",
            Java::Float => "float",
            Java::Double => "double",
            Java::Char => "char",
            Java::Class(c) => c,
        };
        f.write_str(name)
    }
}

/// What INVOKE invokes a method on.
#[derive(Clone, Debug)]
pub enum Invoked {
    /// The object in an object reference, also SELF.
    Object(Place),
    /// A factory method of a class, or NEW.
    Class(String),
    /// The object of the instance method which invokes, with a method of the class which that
    /// one's class inherits from.
    Super,
    /// [MF] Intrinsic data, which `INVOKE ... AS` "uses ... as an instance of the cloned class"
    /// (Chapter 16 of "OO Programming with Object COBOL", opfwin): the item is the first argument,
    /// passed by reference, and the intrinsic class, an object reference, the second.
    Data,
}

/// INVOKE.
#[derive(Clone, Debug)]
pub struct Invoke {
    pub target: Invoked,
    /// The name of the method, as characters. `None` for NEW.
    pub method: Option<Operand>,
    /// All BY VALUE, each in an item which has its type, made for it if it is a literal.
    pub arguments: Vec<Sent>,
    /// [`Returning::Nothing`] without RETURNING, as INVOKE does not set RETURN-CODE.
    pub returning: Returning,
    /// That of the item after RETURNING; `None` if it is a universal object reference.
    pub returning_type: Option<Java>,
    /// Where it goes on after the method came back.
    pub then: BlockId,
    /// ON EXCEPTION, when there is no such method. Without it that is an error.
    pub otherwise: Option<BlockId>,
    /// [MF] The arguments, as CALL has them, in place of `arguments`: the method is found by its
    /// name alone, and gets them as a program gets those of a CALL (HRLHLHPDF90D).
    pub cobol: Option<Vec<Argument>>,
}

#[derive(Clone, Debug)]
pub struct Sent {
    pub place: Place,
    pub java: Java,
}

/// The name which Java has for a class whose external name is not given.
fn derived_name(word: &str) -> String {
    let mut out: String = word.to_uppercase().chars().map(|c| if c == '-' { '0' } else { c }).collect();
    if let Some(first) = out.chars().next().filter(char::is_ascii_digit) {
        let letter = if first == '0' { 'J' } else { (b'A' + (first as u8 - b'1')) as char };
        out.replace_range(..1, &letter.to_string());
    }
    out
}

/// The definition which a node of an IBM SELF, SUPER or NULL is, if it is one of them.
pub(crate) fn special(node: &Rc<Tree>) -> Option<String> {
    let mut n = node.clone();
    while !n.is_node_named("identifier_format6") {
        let [one] = nodes(&n).try_into().ok()?;
        n = one;
    }
    Some(upper(&n))
}

/// The kind of unit which a program of the semantic model is.
pub(crate) fn unit_node(node: &Tree) -> Option<&'static str> {
    if node.has_child("classDefinition") {
        return Some("class");
    }
    match node.name()? {
        "factoryDefinition" | "classObjectDefinition" => Some("factory"),
        "instanceDefinition" => Some("object"),
        // [MF] The class initialization code sees what a class method sees.
        "methodDefinition" | cobaltite_semantics::class_body::INITIALIZATION => Some("method"),
        "valueTypeDefinition" | "interfaceDefinition" | "propertyDefinition" | "iteratorDefinition" | "operatorDefinition" => Some("other"),
        _ if node.has_child("valueTypeDefinition") || node.has_child("interfaceDefinition") => Some("other"),
        _ => None,
    }
}

/// [MF] Whether the unit is the class initialization code: the PROCEDURE DIVISION of a class, in its CLASS-OBJECT paragraph
/// (`cobaltite_semantics::class_body`).
pub(crate) fn is_class_initialization(node: &Tree) -> bool {
    node.is_node_named(cobaltite_semantics::class_body::INITIALIZATION)
}

/// [MF] What the phrases of a METHOD-ID tell the rest of the lowering.
#[derive(Default)]
struct Modifiers {
    is_private: bool,
    is_abstract: bool,
    /// GET or SET of GET PROPERTY and SET PROPERTY.
    accessor: Option<&'static str>,
}

/// [MF] Whether a METHOD-ID has ABSTRACT: such a method can be without a PROCEDURE DIVISION, which "must be empty"
/// (HRLHLHPDFX06), as in the examples of the page of methods (GUID-09EFFEEC).
pub(crate) fn is_abstract_method(heading: &Rc<Tree>) -> bool {
    parts(heading).iter().any(|p| matches!(p, Part::Word(w) if w == "ABSTRACT"))
}

/// [MF] The phrases of METHOD-ID beside the name of the method (HRLHLHPDFX06). Those which change nothing in a correct
/// program are accepted; it is not checked that the program keeps to them:
/// - the access modifiers, which tell from where the method "may be invoked"; for PRIVATE see [`check_classes`];
/// - FINAL, "this method must not be overridden in any subclasses";
/// - OVERRIDE, "this method overrides the inherited method", as each method of the name of an inherited one does here;
/// - STATIC in the CLASS-OBJECT paragraph, whose methods are "accessed through the class" anyway;
/// - SYNC, "equivalent to wrapping the whole method in a SYNC statement", which keeps other threads out: no program has
///   any here, as START of a thread (HRLHLHPDFC05), ThreadedCallback (clmclb02) and the CBL_THREAD routines are not
///   executed.
///
/// ABSTRACT is checked when all classes of the run are known ([`check_classes`]). The others change what the method does or
/// how it is found, and are refused before anything runs.
fn method_modifiers(heading: &Rc<Tree>, is_static: bool) -> Result<Modifiers> {
    let mut found = Modifiers::default();
    for p in parts(heading) {
        let Part::Word(w) = p else { continue };
        let why = match w.as_str() {
            "METHOD-ID" | "IS" | "(" | ")" | "PROPERTY" | "PUBLIC" | "PROTECTED" | "INTERNAL" | "FINAL" | "OVERRIDE" | "SYNC" => continue,
            "GET" => {
                found.accessor = Some("GET");
                continue;
            }
            "SET" => {
                found.accessor = Some("SET");
                continue;
            }
            "PRIVATE" => {
                found.is_private = true;
                continue;
            }
            "ABSTRACT" if is_static => return error(heading, "ABSTRACT of a method in the CLASS-OBJECT paragraph, while it \"must not be specified in a static method\" (HRLHLHPDFX06)"),
            "ABSTRACT" => {
                found.is_abstract = true;
                continue;
            }
            "STATIC" if is_static => continue,
            "STATIC" => "in the OBJECT paragraph, which has it \"accessed through the class rather than an instance of the class\" (HRLHLHPDFX06); the methods of the class are in the CLASS-OBJECT paragraph",
            "EXTENSION" => "which adds it to the class of its first parameter, \"always a value parameter\" (HRLHLHPDFX06)",
            "REDEFINE" => "which hides the inherited method, so that the class in the description of an object reference tells which of the two is executed (HRLHLHPDFX06)",
            "ASYNC" | "ASYNC-VALUE" | "ASYNC-VOID" => "which makes it \"an asynchronous one\" of .NET (L~sgAzfTLui2B4yRxcgBDA of Visual COBOL 12.0)",
            _ => return error(heading, format!("not supported: {w} in {}", text_of(heading))),
        };
        let comma = if why.starts_with("in ") { "" } else { "," };
        return error(heading, format!("not supported: {w} of a method{comma} {why}"));
    }
    Ok(found)
}

/// What [`check_classes`] finds, each with the number of the source it is in.
#[derive(Clone, Debug, Default)]
pub struct ClassFaults {
    pub errors: Vec<(usize, Error)>,
    /// What `run` and compiled programs refuse besides, and Java by a rule of its own where it cannot do it.
    pub not_in_java: Vec<(usize, Error)>,
    /// The points of behaviour no manual settles which the policy accepted.
    pub notices: Vec<(usize, cobaltite_rules::unspecified::Notice)>,
}

impl ClassFaults {
    /// Why neither `run` nor a compiled program executes the classes, each with the number of the source it is in.
    pub fn of_run(&self) -> impl Iterator<Item = &(usize, Error)> {
        self.errors.iter().chain(&self.not_in_java)
    }
}

/// A class of Micro Focus, for [`check_classes`].
struct Known<'a> {
    source: usize,
    /// Its file, and that of the class it inherits from or extends.
    name: &'a str,
    above: &'a str,
    word: &'a str,
    is_extension: bool,
    /// It has the data of that class WITH DATA.
    with_data: bool,
    /// Its OBJECT and CLASS-OBJECT paragraphs.
    object: Option<&'a Program>,
    factory: Option<&'a Program>,
    is_abstract: bool,
    position: &'a Position,
    methods: Vec<(&'a Program, &'a Method)>,
}

/// [MF] WITH DATA, not yet, where one of the two classes describes a file in the paragraph whose data are shared: the record areas
/// of a paragraph are before its data, and the class which inherits has a copy of the data alone at its
/// start, so the two would not find the data at the same place (HRLHLHOOXT02, HRLHLHOOXT03: they are the same data). An EXTERNAL
/// record is not among the data, and a paragraph with methods alone gives none.
fn with_data_and_file(class: &Known, other: &Known) -> Vec<String> {
    // A LINAGE-COUNTER is there with the record area alone, as LINAGE of an EXTERNAL file is refused.
    let file_of = |p: &Program| p.files.iter().find(|f| f.outer.is_none() && f.record.area == Area::Own).map(|f| f.name.clone());
    let mut found = Vec::new();
    for (paragraph, own, theirs) in [("OBJECT", class.object, other.object), ("CLASS-OBJECT", class.factory, other.factory)] {
        let (Some(own), Some(theirs)) = (own, theirs.filter(|p| !p.memory.is_empty())) else { continue };
        let (k, c) = (class.word, other.word);
        let (of_whom, file, body) = match (file_of(theirs), file_of(own)) {
            (Some(file), _) => (format!("whose {paragraph} paragraph describes the file {file}"), file, c),
            (None, Some(file)) => (format!("as the {paragraph} paragraph of {k} describes the file {file}"), file, k),
            (None, None) => continue,
        };
        found.push(format!(
            "not supported: WITH DATA of {k} with {c}, {of_whom}: the record area of {file} is before the data which {k} gets, so the two classes would not find them at the same place; describe {file} as EXTERNAL, or in the body of the class {body}"
        ));
    }
    found
}

/// [MF] What only all classes of a run together tell, before anything runs. `sources` is what [`lower`] gave for each source,
/// before [`join`](crate::join).
///
/// - A class which is not ABSTRACT overrides each ABSTRACT method it inherits, and has none itself (HRLHLHPDFX06, and the
///   message COBCH1731). Otherwise the empty method would be executed without a word. A class extension has none at all.
/// - The point UDT058: a method with the name of a PRIVATE one of a class above. No page tells whether a PRIVATE method is
///   inherited, and so which of the two INVOKE SELF executes in that class. `unguaranteed` finds the method by its name from
///   the class of the object on, as any other.
/// - The point UDI080, of programs and not of classes: a call with the whole name of a program of another source, whose word
///   IDENTIFIERLEN has cut. Within one source the lowering has refused it.
pub fn check_classes(sources: &[Vec<Program>]) -> ClassFaults {
    use cobaltite_rules::unspecified::{registry, Decision};
    let mut found = ClassFaults::default();
    for (source, p) in sources.iter().enumerate().flat_map(|(s, all)| all.iter().map(move |p| (s, p))) {
        for called in &p.called_names {
            // A program which has the name as it is given is found.
            let is_found = |text: &str| sources.iter().flatten().any(|q| q.parent.is_none() && matches!(q.unit, Unit::Program) && q.name.eq_ignore_ascii_case(text));
            if matches!(&called.name, crate::NameGiven::Text(text) if is_found(text)) {
                continue;
            }
            let others = sources.iter().enumerate().filter(|(s, _)| *s != source).flat_map(|(_, all)| all).filter(|q| q.parent.is_none());
            let Some(place) = others.filter_map(|q| q.cut_name.as_ref()).find_map(|c| c.refused(&called.name, called.what)) else { continue };
            match registry().decide("UDI080", &p.unspecified) {
                Decision::Accept { notice, .. } => found.notices.push((source, notice)),
                Decision::Refuse(refusal) => found.errors.push((source, Error::refused(called.position.clone(), &place, &refusal))),
            }
        }
    }
    let mut classes: Vec<Known> = Vec::new();
    for (source, programs) in sources.iter().enumerate() {
        for (id, p) in programs.iter().enumerate().filter(|(_, p)| p.rules.objects == cobaltite_rules::Objects::MicroFocus) {
            let Unit::Class { name, parent, word, extends, is_abstract, with_data, position, .. } = &p.unit else { continue };
            let is_in = |q: &Program| q.parent == Some(id);
            // A method is in a CLASS-OBJECT or OBJECT paragraph, and that in the class.
            let is_in_it = |m: &Program| m.parent.and_then(|u| programs[u].parent) == Some(id);
            let methods = programs.iter().filter(|m| is_in_it(m)).filter_map(|m| match &m.unit {
                Unit::Method(method) => Some((m, method)),
                _ => None,
            });
            classes.push(Known {
                source,
                name,
                above: extends.as_ref().unwrap_or(parent),
                word,
                is_extension: extends.is_some(),
                with_data: *with_data,
                object: programs.iter().find(|q| is_in(q) && matches!(q.unit, Unit::Object)),
                factory: programs.iter().find(|q| is_in(q) && matches!(q.unit, Unit::Factory)),
                is_abstract: *is_abstract,
                position,
                methods: methods.collect(),
            });
        }
    }
    let is_same = |a: &Method, b: &Method| a.is_factory == b.is_factory && a.name.eq_ignore_ascii_case(&b.name);
    for (k, class) in classes.iter().enumerate() {
        // The classes above it, the nearest first.
        let mut above: Vec<usize> = Vec::new();
        let mut next = class.above;
        while let Some(a) = (0..classes.len()).find(|&a| a != k && !classes[a].is_extension && classes[a].name == next && !above.contains(&a)) {
            above.push(a);
            next = classes[a].above;
        }
        if let Some(&a) = above.first().filter(|_| class.with_data) {
            found.not_in_java.extend(with_data_and_file(class, &classes[a]).into_iter().map(|text| (class.source, Error { position: class.position.clone(), text })));
        }
        for (program, method) in &class.methods {
            // Its own methods, and those which class extensions add to it.
            let of_class = |a: usize, o: usize| o != k && (o == a || classes[o].is_extension && classes[o].above == classes[a].name);
            let private = above.iter().find(|&&a| {
                (0..classes.len()).filter(|&o| of_class(a, o)).any(|o| classes[o].methods.iter().any(|(_, m)| m.is_private && is_same(m, method)))
            });
            let Some(&a) = private else { continue };
            match registry().decide("UDT058", &program.unspecified) {
                Decision::Accept { notice, .. } => found.notices.push((class.source, notice)),
                Decision::Refuse(refusal) => {
                    let place = format!(
                        "not supported: the method {:?} of {}, as {}, which it inherits from or extends, has a PRIVATE method of this name, and it is not known which of the two INVOKE SELF executes there (HRLHLHPDFX06)",
                        method.name, class.word, classes[a].word
                    );
                    found.errors.push((class.source, Error::refused(method.position.clone(), &place, &refusal)));
                }
            }
        }
        if class.is_extension {
            for (_, m) in class.methods.iter().filter(|(_, m)| m.is_abstract) {
                let text = format!("not supported: ABSTRACT of the method {:?} in the class extension {}, as it is not checked for one that the method is overridden, while it \"must be overridden in every derived class that is not itself ABSTRACT\" (HRLHLHPDFX06)", m.name, class.word);
                found.errors.push((class.source, Error { position: m.position.clone(), text }));
            }
            continue;
        }
        if class.is_abstract {
            continue;
        }
        if let Some((_, m)) = class.methods.iter().find(|(_, m)| m.is_abstract) {
            let text = format!("the class {} has the ABSTRACT method {:?} and is not ABSTRACT itself, while \"the ABSTRACT phrase must also be specified in the CLASS-ID paragraph of the containing class\" (HRLHLHPDFX06)", class.word, m.name);
            found.errors.push((class.source, Error { position: m.position.clone(), text }));
        }
        let mut told: Vec<&Method> = Vec::new();
        for (n, &a) in above.iter().enumerate() {
            for (_, m) in classes[a].methods.iter().filter(|(_, m)| m.is_abstract) {
                let nearer = std::iter::once(k).chain(above[..n].iter().copied());
                let is_overridden = nearer.flat_map(|c| &classes[c].methods).any(|(_, o)| !o.is_abstract && is_same(o, m));
                if is_overridden || told.iter().any(|t| is_same(t, m)) {
                    continue;
                }
                told.push(*m);
                let text = format!("the class {} has no method {:?}, while that of {}, which it inherits, is ABSTRACT and \"must be overridden in every derived class that is not itself ABSTRACT\" (HRLHLHPDFX06)", class.word, m.name, classes[a].word);
                found.errors.push((class.source, Error { position: class.position.clone(), text }));
            }
        }
    }
    found
}

impl<'a> Lowerer<'a> {
    /// Not the class initialization code, which ends with EXIT PROGRAM as a program does (11.4 of opclap in Server Express 2.0).
    pub fn is_method(&self) -> bool {
        self.program.node.is_node_named("methodDefinition")
    }

    /// [IBM] A parameter of a method whose address is used is where a pointer says, and the value goes into a copy which is the method's own at each
    /// INVOKE, "only a temporary copy" (Enterprise COBOL 6.4 Language Reference, pp. 262, 364): `by_value` gets the place of the copy.
    pub(crate) fn keep_values_of_method(&mut self, by_value: &mut [Option<Place>]) {
        if !self.is_method() || self.is_micro_focus_objects() {
            return;
        }
        for p in by_value.iter_mut().flatten().filter(|p| matches!(p.area, Area::Based(_))) {
            let copy = self.temporary("the value of a parameter", p.size);
            self.local.push(copy.address..copy.address + copy.size);
            (p.area, p.address) = (Area::Own, copy.address);
        }
    }

    /// [MF] Whether this is a method of Micro Focus. One of IBM has the rules of a program for the storage of its parameters, whose copies are its
    /// arguments (Enterprise COBOL 6.4 Language Reference, p. 262).
    pub(crate) fn is_micro_focus_method(&self) -> bool {
        self.is_method() && self.is_micro_focus_objects()
    }

    /// [MF] Whether this is the class initialization code.
    pub fn is_class_initialization(&self) -> bool {
        is_class_initialization(&self.program.node)
    }

    /// RECURSIVE, and a method, which is recursive by itself; for Micro Focus also a program with
    /// a LOCAL-STORAGE SECTION, or in a recursive one, which `by_storage` tells (methods too).
    pub fn recursion(&self, node: &Tree, by_storage: bool) -> Result<()> {
        use cobaltite_rules::Recursion;
        self.needs("run.recursion", node)?;
        match self.rules.recursion {
            Recursion::None => error(node, format!("not supported: {} is RECURSIVE", self.program.name)),
            Recursion::Recursive => Ok(()),
            // RECURSIVE makes it recursive (HRLHLHPDFX02), but "the COBOL system allows recursion
            // in programs if and only if a Local-Storage Section appears in the program"
            // (HRLHLHPDF306, and lrpdf3 of Net Express 3.0).
            Recursion::MicroFocus if !by_storage => error(
                node,
                format!(
                    "not supported: {} is RECURSIVE without a LOCAL-STORAGE SECTION, for which the manuals of Micro Focus do not agree whether it can be called again",
                    self.program.name
                ),
            ),
            Recursion::MicroFocus => Ok(()),
        }
    }

    /// [MF] The class data and class methods are in a CLASS-OBJECT paragraph with OOCTRL(+N), and in
    /// the class body with OOCTRL(-N) (17.4 "Class-body", formats 1 and 2, of lrooxt in Object COBOL
    /// 4.1); without OOCTRL N the class body is taken in the format it has, see `class_body`.
    pub fn class_body_format(&self, node: &Tree) -> Result<()> {
        let of_body = cobaltite_semantics::class_body::is_of_class_body(node);
        match (self.program.settings.class_object_paragraph, of_body) {
            (Some(true), true) => error(node, "with OOCTRL(+N) the class data and class methods are in a CLASS-OBJECT paragraph, not in the class body (17.4 of lrooxt in Object COBOL 4.1, format 1)"),
            (Some(false), false) if node.is_node_named("classObjectDefinition") => error(node, "with OOCTRL(-N) the class data and class methods are in the class body, not in a CLASS-OBJECT paragraph (17.4 of lrooxt in Object COBOL 4.1, format 2)"),
            _ => Ok(()),
        }
    }

    /// Classes and methods are refused unless the rules have them.
    pub fn objects_allowed(&self, node: &Tree) -> Result<()> {
        self.needs("run.objects", node)?;
        if self.rules.objects == cobaltite_rules::Objects::None {
            return error(node, "not supported: classes, methods and INVOKE, as the compiler does not have them");
        }
        Ok(())
    }

    /// The names of a class: as the program has it, and as Java has it, or for Micro Focus the
    /// file which CLASS-CONTROL gives it.
    pub fn class_names(&self, node: &Rc<Tree>) -> Result<(String, String)> {
        let word = upper(node).trim().to_string();
        let is_it = |l: &&Lowerer<'a>| l.program.others.iter().any(|o| o.kind == "class" && o.name == word);
        match self.outwards().find(is_it) {
            Some(_) if self.is_micro_focus_objects() => {
                let file = self.file_of_class(&word, node)?;
                // Its "invoke" finds the program as CALL does.
                if file == cobaltite_runtime::objects::ENTRY_CALLBACK {
                    self.uses_unsettled("run.program-names");
                }
                Ok((word.clone(), file))
            }
            Some(l) => Ok((word.clone(), l.java_name(&word, node)?)),
            None if self.is_micro_focus_objects() => error(node, format!("{word} is not a class in the CLASS-CONTROL paragraph")),
            None => error(node, format!("{word} is not a class in the REPOSITORY paragraph")),
        }
    }

    /// Whether classes are those of Micro Focus.
    pub(crate) fn is_micro_focus_objects(&self) -> bool {
        self.rules.objects == cobaltite_rules::Objects::MicroFocus
    }

    /// [MF] The file which the CLASS-CONTROL paragraph of this program, or of one around it,
    /// gives a class, in lower case: it names the class at run time ("OO Programming with Object
    /// COBOL", 11.2), and the files of Windows have no case.
    fn file_of_class(&self, word: &str, node: &Tree) -> Result<String> {
        for l in self.outwards() {
            let mut paragraphs = Vec::new();
            crate::environment::all_below(&l.program.node, "classControlParagraph", &mut paragraphs);
            for p in paragraphs {
                let children = nodes(&p);
                let is_it = |n: &Rc<Tree>| n.is_node_named("className") && text_of(n).trim().eq_ignore_ascii_case(word);
                let Some(at) = children.iter().position(is_it) else { continue };
                let Some(literal) = children[at + 1..].iter().find(|n| n.is_node_named("literal")) else { return unsupported(&p) };
                return match l.literal(literal)? {
                    Operand::Text(t) if !t.is_empty() => Ok(l.name_of(&t, "the file of the class", literal)?.to_lowercase()),
                    _ => error(literal, format!("not supported: {}, as the file of a class", text_of(literal))),
                };
            }
        }
        error(node, format!("{word} is not a class in the CLASS-CONTROL paragraph"))
    }

    /// The name which Java has for a class of the REPOSITORY paragraph of this program, or that
    /// of its CLASS-ID.
    fn java_name(&self, word: &str, node: &Tree) -> Result<String> {
        let mut specifiers = Vec::new();
        crate::environment::all_below(&self.program.node, "classSpecifier", &mut specifiers);
        let is_it = |s: &&Rc<Tree>| s.child_named("className").is_some_and(|n| text_of(&n).eq_ignore_ascii_case(word));
        let Some(specifier) = specifiers.iter().find(is_it) else { return Ok(derived_name(word)) };
        let Some(literal) = specifier.child_named("literal") else { return Ok(derived_name(word)) };
        let name = match self.literal(&literal)? {
            Operand::Text(t) => self.name_of(&t, "the class of Java", &literal)?,
            _ => return unsupported(&literal),
        };
        if name.starts_with("jobjectArray") || name.is_empty() {
            return error(node, format!("not supported: {word}, which is {name:?} for Java, as Java classes are not executed"));
        }
        Ok(name)
    }

    /// A class: its names, and the class it inherits from.
    pub fn class_unit(&self) -> Result<Unit> {
        let node = &self.program.node;
        self.objects_allowed(node)?;
        let Some(heading) = crate::syntax::below(node, "classIdParagraph") else { return unsupported(node) };
        if self.is_micro_focus_objects() {
            return self.class_of_micro_focus(&heading);
        }
        let (mut name, mut parents, mut is_inherits) = (None, Vec::new(), false);
        for p in parts(&heading) {
            match p {
                Part::Word(w) if w == "CLASS-ID" && name.is_none() => {}
                Part::Word(w) if w == "INHERITS" && name.is_some() && !is_inherits => is_inherits = true,
                Part::Word(w) if w == "FROM" && is_inherits && parents.is_empty() => {}
                Part::Node(n) if name.is_none() => name = Some(n),
                Part::Node(n) if is_inherits => parents.push(n),
                _ => return error(&heading, format!("not supported: {}", text_of(&heading))),
            }
        }
        let Some(name) = name else { return unsupported(&heading) };
        let word = upper(&name);
        let [parent] = parents.as_slice() else {
            return error(&heading, format!("the class {word} has to inherit from one class, with INHERITS"));
        };
        let parent_word = upper(parent);
        let is_known = self.program.others.iter().any(|o| o.kind == "class" && o.name == parent_word);
        if !is_known {
            return error(parent, format!("{parent_word} is not a class in the REPOSITORY paragraph"));
        }
        Ok(Unit::Class { name: self.java_name(&word, &heading)?, parent: self.java_name(&parent_word, parent)?, word, extends: None, initializes: false, with_data: false, is_abstract: false, position: crate::syntax::position(&heading) })
    }

    /// [MF] A class: the file of its own, and that of the class it inherits from, if it does
    /// (HRLHLHOOXT02). DATA IS PROTECTED, PRIVATE and RESTRICTED only tell whether a class which
    /// inherits WITH DATA can use its data by name. A class extension, with EXTEND, adds its
    /// methods to the class it extends, and so to all classes which inherit from it (17.3).
    fn class_of_micro_focus(&self, heading: &Rc<Tree>) -> Result<Unit> {
        let (mut name, mut parents, mut is_inherits, mut is_data) = (None, Vec::new(), false, false);
        let (mut is_abstract, mut is_is) = (false, false);
        let (mut is_extend, mut extended, mut is_with, mut with_data) = (false, None, false, false);
        for p in parts(heading) {
            match p {
                Part::Word(w) if w == "CLASS-ID" && name.is_none() => {}
                Part::Word(w) if w == "DATA" && name.is_some() && !is_inherits && !is_extend => is_data = true,
                Part::Word(w) if w == "IS" && is_data => {}
                // "The ABSTRACT clause indicates that class-name-1 is an abstract class. You cannot
                // create an instance of an abstract class" (17.2 Class Definition of lrooxt in Object
                // COBOL 4.1).
                Part::Word(w) if w == "IS" && name.is_some() && !is_inherits && !is_extend => is_is = true,
                Part::Word(w) if is_is && w == "ABSTRACT" => {
                    is_abstract = true;
                    is_is = false;
                }
                Part::Word(_) if is_is => return error(heading, format!("not supported: {}", text_of(heading))),
                Part::Word(w) if is_data && ["PROTECTED", "PRIVATE", "RESTRICTED"].contains(&w.as_str()) => is_data = false,
                Part::Word(w) if w == "INHERITS" && name.is_some() && !is_inherits && !is_extend => is_inherits = true,
                Part::Word(w) if w == "FROM" && is_inherits && parents.is_empty() => {}
                Part::Word(w) if w == "EXTEND" && name.is_some() && !is_inherits && !is_extend => is_extend = true,
                Part::Node(n) if is_extend && extended.is_none() => extended = Some(n),
                // The definitions of the data of the class it inherits from or extends come first
                // in its own (11.3.2.1, 17.3): see cobaltite_semantics::inherited.
                Part::Word(w) if w == "WITH" && (extended.is_some() || !parents.is_empty()) && !is_with => is_with = true,
                Part::Word(w) if w == "DATA" && is_with && !with_data => with_data = true,
                Part::Node(n) if name.is_none() => name = Some(n),
                Part::Node(n) if is_inherits && parents.is_empty() => parents.push(n),
                _ => return error(heading, format!("not supported: {}", text_of(heading))),
            }
        }
        let Some(name) = name else { return unsupported(heading) };
        if is_extend && extended.is_none() {
            return unsupported(heading);
        }
        // "Class initialization code is executed when the class is loaded", by the time "it
        // receives its first message" (11.4.2).
        let mut divisions = Vec::new();
        crate::environment::all_below(&self.program.node, "procedureDivision", &mut divisions);
        let class = self.program.node.child_named("classDefinition");
        let is_its = |p: &Rc<Tree>| is_class_initialization(p) || class.as_ref().is_some_and(|c| Rc::ptr_eq(p, c));
        let initializes = divisions.iter().any(|d| d.parent().is_some_and(|p| is_its(&p)));
        // Refused when the class is lowered, before any run unit exists, so with the policy of
        // the class's own source and not that of the first program, as the class library asks at
        // run time. Every source of one `cobaltite run` or compile takes the same rules, so the
        // two policies are the same (docs/unspecified-behaviour.md).
        if initializes && extended.is_some() {
            return error(heading, cobaltite_runtime::objects::decide("UOO012", &self.program.settings.rules.unspecified, "not supported: the PROCEDURE DIVISION of a class extension, as the manual does not tell when it is executed: a class \"is guaranteed to be loaded and initialized by the time it receives its first message\" (opclap), and an extension gets none".into()));
        }
        let parent = match parents.first() {
            Some(p) => self.file_of_class(&upper(p), p)?,
            None => String::new(),
        };
        let word = upper(&name).trim().to_string();
        let extends = match &extended {
            Some(e) if upper(e).trim() == word => {
                return error(e, format!("the class extension {word} has a name of its own, not that of the class it extends (17.3)"));
            }
            Some(e) => Some(self.file_of_class(upper(e).trim(), e)?),
            None => None,
        };
        if is_with && !with_data {
            return unsupported(heading);
        }
        Ok(Unit::Class { name: self.file_of_class(&word, &name)?, parent, word, extends, initializes, with_data, is_abstract, position: crate::syntax::position(heading) })
    }

    /// A method, after its header and its data.
    pub fn method_unit(&mut self, by_value: &[Option<Place>], returning: &Option<Place>) -> Result<Unit> {
        let node = self.program.node.clone();
        self.objects_allowed(&node)?;
        // [MF] SELF is the class object, to which the class library of Personal COBOL 1.1 sends messages there (comp5.cbl,
        // exptnmgr.cbl).
        if self.is_class_initialization() {
            let size = self.reference_size();
            let myself = Place { kind: Rc::new(Kind::Object), ..self.temporary("SELF", size) };
            self.local.push(myself.address..myself.address + size);
            self.registers.push(("SELF", myself.clone()));
            let (name, position) = (CLASS_INITIALIZATION.to_string(), crate::syntax::position(&node));
            return Ok(Unit::Method(Method { name, is_factory: true, parameters: Vec::new(), returning: None, myself: Some(myself), selfclass: None, is_private: false, is_abstract: false, position }));
        }
        let Some(heading) = crate::syntax::below(&node, "methodIdParagraph") else { return unsupported(&node) };
        if self.is_micro_focus_objects() {
            return self.method_of_micro_focus(&heading, returning.is_some());
        }
        let name = match nodes(&heading).as_slice() {
            [literal] if literal.is_node_named("alphanumericLiteral") => match self.literal(literal)? {
                Operand::Text(t) => self.name_of(&t, "METHOD-ID", literal)?,
                Operand::National(t) => String::from_utf8_lossy(&cobaltite_runtime::characters_of_national(&t).map_err(|_| self.wrong(&heading))?).into_owned(),
                _ => return unsupported(literal),
            },
            _ => return error(&heading, format!("not supported: {}, as IBM has a literal for the name of a method", text_of(&heading))),
        };
        let is_factory = match self.outer.as_deref().and_then(|o| o.program.node.name()) {
            Some("factoryDefinition" | "classObjectDefinition") => true,
            Some("instanceDefinition") => false,
            _ => return error(&heading, "a method has to be in the FACTORY or OBJECT paragraph of a class"),
        };
        let mut parameters = Vec::new();
        for (i, p) in by_value.iter().enumerate() {
            let item = self.parameters()[i];
            let Some(p) = p else {
                return error(&self.program.items[item].node, format!("the parameter {} of a method has to be BY VALUE", self.program.items[item].name.as_deref().unwrap_or("FILLER")));
            };
            parameters.push(self.java_or_error(p, &self.program.items[item].node.clone(), "a parameter of a method")?);
        }
        let returning = match returning {
            Some(r) => Some(self.java_or_error(r, &heading, "what a method gives back")?),
            None => None,
        };
        let myself = (!is_factory).then(|| {
            let size = self.reference_size();
            let place = Place { kind: Rc::new(Kind::Object), ..self.temporary("SELF", size) };
            self.local.push(place.address..place.address + size);
            self.registers.push(("SELF", place.clone()));
            place
        });
        let position = crate::syntax::position(&heading);
        Ok(Unit::Method(Method { name, is_factory, parameters, returning, myself, selfclass: None, is_private: false, is_abstract: false, position }))
    }

    /// [MF] A method: its parameters and what it gives back are those of the header, as for a
    /// program which is called (HRLHLHOOXT07). The quotation marks around its name can be left
    /// out. Both class and instance methods have SELF; instance methods also SELFCLASS, as in a
    /// class method that is the metaclass Behavior (11.6.2).
    fn method_of_micro_focus(&mut self, heading: &Rc<Tree>, gives_back: bool) -> Result<Unit> {
        self.within_parameter_types(self.parameters.len(), heading)?;
        let name = match nodes(heading).as_slice() {
            [literal] if literal.is_node_named("alphanumericLiteral") => match self.literal(literal)? {
                Operand::Text(t) => self.name_of(&t, "METHOD-ID", literal)?,
                _ => return unsupported(literal),
            },
            [name] if name.is_node_named("name") => text_of(name).trim().to_string(),
            _ => return error(heading, format!("not supported: {}", text_of(heading))),
        };
        let is_factory = match self.outer.as_deref().and_then(|o| o.program.node.name()) {
            Some("classObjectDefinition") => true,
            Some("instanceDefinition") => false,
            _ => return error(heading, "a method has to be in the CLASS-OBJECT or OBJECT paragraph of a class"),
        };
        let Modifiers { is_private, is_abstract, accessor } = method_modifiers(heading, is_factory)?;
        // "the characters "GET" are concatenated to property-name-1 folded to upper case", and so with SET (general rule 1).
        let name = match accessor {
            None => name,
            Some("GET") if !self.parameters.is_empty() || !gives_back => {
                return error(heading, "a method with GET PROPERTY has no USING and has RETURNING in its PROCEDURE DIVISION header (HRLHLHPDFX06)");
            }
            Some("SET") if self.parameters.len() != 1 || gives_back => {
                return error(heading, "a method with SET PROPERTY has one parameter after USING and no RETURNING in its PROCEDURE DIVISION header (HRLHLHPDFX06)");
            }
            Some(accessor) => format!("{accessor}{}", name.to_uppercase()),
        };
        let mut register = |name: &'static str| {
            let size = self.reference_size();
            let place = Place { kind: Rc::new(Kind::Object), ..self.temporary(name, size) };
            self.local.push(place.address..place.address + size);
            self.registers.push((name, place.clone()));
            place
        };
        let myself = Some(register("SELF"));
        let selfclass = (!is_factory).then(|| register("SELFCLASS"));
        let position = crate::syntax::position(heading);
        Ok(Unit::Method(Method { name, is_factory, parameters: Vec::new(), returning: None, myself, selfclass, is_private, is_abstract, position }))
    }

    fn wrong(&self, node: &Tree) -> Error {
        crate::syntax::unsupported::<()>(node).unwrap_err()
    }

    /// Where SELF is, in an instance method.
    fn myself(&self, node: &Tree) -> Result<Place> {
        match self.registers.iter().find(|r| r.0 == "SELF") {
            Some((_, p)) => Ok(p.clone()),
            None => match cobaltite_semantics::class_body::why_not_used(&self.program.node, "SELF") {
                Some(why) => error(node, why),
                None => error(node, "SELF is only in an instance method, the object it was invoked on"),
            },
        }
    }

    /// [MF] Where SELFCLASS is, in an instance method.
    fn selfclass(&self, node: &Tree) -> Result<Place> {
        match self.registers.iter().find(|r| r.0 == "SELFCLASS") {
            Some((_, p)) => Ok(p.clone()),
            None if self.registers.iter().any(|r| r.0 == "SELF") => {
                error(node, "not supported: SELFCLASS in a class method, which is the metaclass Behavior")
            }
            None => error(node, "SELFCLASS is only in a method"),
        }
    }

    /// The type which Java has for an item; `None` for a universal object reference.
    pub fn java_of(&self, place: &Place, node: &Tree) -> Result<Option<Java>> {
        let what = |text: &str| error(node, format!("{} {text}", place.name));
        let Some(item) = place.item else { return what("is not of a type which Java has") };
        if place.part.is_some() || place.slides.is_some() || place.cut.is_some() {
            return what("is not supported here, as a part of an item or one whose place depends on an OCCURS DEPENDING ON");
        }
        let owner = self.owner(place);
        let i = &owner.program.items[item];
        if i.is_group() {
            return what("is a group, which Java does not have");
        }
        let java = match (&i.usage, &*place.kind) {
            (Usage::ObjectReference, Kind::Object) => return owner.class_of_reference(item, node),
            // The type goes by the digits, not by a number of bytes: only IBM has these classes, whose grammar has no BINARY (4).
            (Usage::Binary | Usage::NativeBinary, Kind::Number(n)) if i.usage_bytes.is_none() && n.scale == 0 && n.signed => match n.digits {
                1..=4 => Java::Short,
                5..=9 => Java::Int,
                10..=18 => Java::Long,
                _ => return what("has too many digits for Java"),
            },
            (Usage::Float, Kind::Floating(_)) => Java::Float,
            (Usage::Double, Kind::Floating(_)) => Java::Double,
            (Usage::Display, Kind::Text) if place.size == 1 => match owner.is_boolean(item) {
                true => Java::Boolean,
                false => Java::Byte,
            },
            (Usage::National, Kind::National) if place.size == 2 => Java::Char,
            _ => return what("is not of a type which Java has: one character, binary with a sign and no decimals, COMP-1, COMP-2 or an object reference"),
        };
        Ok(Some(java))
    }

    fn java_or_error(&self, place: &Place, node: &Tree, what: &str) -> Result<Java> {
        match self.java_of(place, node)? {
            Some(j) => Ok(j),
            None => error(node, format!("{} is a universal object reference, which cannot be {what}", place.name)),
        }
    }

    /// The class after OBJECT REFERENCE, if it has one.
    fn class_of_reference(&self, item: ItemId, node: &Tree) -> Result<Option<Java>> {
        let entry = &self.program.items[item].node;
        let mut usages = Vec::new();
        crate::environment::all_below(entry, "usageClause", &mut usages);
        let mut names = Vec::new();
        for u in &usages {
            crate::environment::all_below(u, "className", &mut names);
        }
        let Some(class) = names.first() else { return Ok(None) };
        if upper(&usages[0]).contains("FACTORY") || upper(&usages[0]).contains("ACTIVE-CLASS") {
            return unsupported(&usages[0]);
        }
        let (_, java) = self.class_names(class).map_err(|e| Error { position: crate::syntax::position(node), ..e })?;
        Ok(Some(Java::Class(java)))
    }

    /// PIC X with the condition-names of a boolean: X'00' for false, and X'01' THRU X'FF' for true.
    fn is_boolean(&self, item: ItemId) -> bool {
        let clean = |t: &str| {
            let t = t.to_uppercase().replace("THROUGH", "THRU");
            let t: String = t.split_whitespace().collect();
            t.trim_start_matches("VALUES").trim_start_matches("VALUE").trim_start_matches("ARE").trim_start_matches("IS").to_string()
        };
        let mut values: Vec<String> = self.program.conditions.iter().filter(|c| c.item == item).map(|c| clean(&c.values)).collect();
        values.sort();
        values == ["X'00'", "X'01'THRUX'FF'"]
    }

    /// SET of object references. Gives back the targets which are not.
    pub fn set_objects(&mut self, targets: Vec<Rc<Tree>>, value: &Rc<Tree>, s: &Rc<Tree>) -> Result<Vec<Rc<Tree>>> {
        let (mut to, mut others) = (Vec::new(), Vec::new());
        for t in targets {
            if self.is_nil(&t) {
                return error(&t, "NIL cannot be changed, as programs \"must not change their contents\" (11.7)");
            }
            match self.object_target(&t)? {
                Some(p) => to.push((p, t)),
                None => others.push(t),
            }
        }
        if to.is_empty() {
            return Ok(others);
        }
        if let Some(o) = others.first() {
            return error(o, format!("{} is not an object reference, so it cannot be set together with one", upper(o)));
        }
        let class_value = self.class_value(value)?;
        let mut from = match value.name().unwrap_or_default() {
            "null" => None,
            _ if self.is_nil(value) => None,
            _ if class_value.is_some() => {
                if let Some((_, t)) = to.iter().find(|(p, t)| matches!(self.java_of(p, t), Ok(Some(_)))) {
                    return error(t, format!("not supported: the class object of {} in {}, which is for objects of a class", upper(value), upper(t)));
                }
                Some((self.class_object_of(class_value.clone().expect("it is a class"), s), None))
            }
            _ if special(value).as_deref() == Some("SELF") => Some((self.myself(value)?, Some(None))),
            _ if special(value).as_deref() == Some("SELFCLASS") => Some((self.selfclass(value)?, Some(None))),
            _ => match self.object_target(value)? {
                Some(p) => {
                    let class = self.java_of(&p, value)?;
                    Some((p, Some(class)))
                }
                None => return error(value, format!("{} is not an object reference, NULL or SELF", upper(value))),
            },
        };
        // Subscripts are found once, as the first step: the page of SET has no other rule for object references (Enterprise COBOL 6.4
        // Language Reference, PDF p. 95; ANSI X3.23-1985, IV-18; ISO/IEC FCD 1989:2001, PDF p. 417).
        let (mut places, nodes): (Vec<Place>, Vec<Rc<Tree>>) = to.into_iter().unzip();
        if self.finds_set_once() {
            if let Some((from, _)) = &mut from {
                self.hold_place(from, &places[..places.len() - 1], s)?;
            }
            self.hold_receivers(&mut places, s)?;
        }
        for (place, node) in places.into_iter().zip(nodes) {
            let class = match self.java_of(&place, &node)? {
                Some(Java::Class(c)) => Some(c),
                _ => None,
            };
            // SELF is one of the class of the method, or of one which inherits from it.
            if let (Some(_), Some((_, Some(None)))) = (&class, &from) {
                if special(value).is_none() {
                    return error(value, format!("{} is a universal object reference, so it can only be set into another one", upper(value)));
                }
            }
            let from = from.as_ref().map(|f| f.0.clone());
            self.add(Operation::SetObject { to: place, from, class, returned: false }, s);
        }
        Ok(Vec::new())
    }

    /// [MF] What checks the object reference after RETURNING of a CALL or INVOKE at `s` once it came back, if it is one for
    /// objects of a class: the object has to be of that class or of one which inherits from it, as with SET
    /// (HRLHLHPDF620S008). One with FACTORY or ACTIVE-CLASS is not checked, as `java_of` has no class for it.
    pub(crate) fn returned_object(&self, returning: &Returning, s: &Tree) -> Option<Operation> {
        let Returning::Item(to) = returning else { return None };
        if !self.is_micro_focus_objects() || !matches!(&*to.kind, Kind::Object) {
            return None;
        }
        match self.java_of(to, s) {
            Ok(Some(Java::Class(class))) => Some(Operation::SetObject { to: to.clone(), from: Some(to.clone()), class: Some(class), returned: true }),
            _ => None,
        }
    }

    /// An object reference which can be set, if this is one.
    pub(crate) fn object_target(&self, node: &Rc<Tree>) -> Result<Option<Place>> {
        if node.is_node_named("addressOf") || special(node).is_some() {
            return Ok(None);
        }
        let Ok(name) = self.name(node) else { return Ok(None) };
        match self.resolved(&name.node) {
            Ok(Some(Target { definition: Definition::Item(_), .. })) => {}
            _ => return Ok(None),
        }
        let place = self.any_place(node, Length::Sent)?;
        Ok(matches!(&*place.kind, Kind::Object).then_some(place))
    }

    /// A relation condition, if one of its operands is an object reference.
    pub fn compared_objects(&self, a: &Value, relation: Relation, b: &Value, node: &Tree) -> Result<Option<Condition>> {
        let object = |v: &Value| match v {
            Value::Operand(Operand::Item(p)) if matches!(&*p.kind, Kind::Object) => Some(Some(p.clone())),
            Value::Address(Address::Null) => Some(None),
            _ => None,
        };
        let is_reference = |v: &Value| matches!(object(v), Some(Some(_)));
        if !is_reference(a) && !is_reference(b) {
            return Ok(None);
        }
        let (Some(x), Some(y)) = (object(a), object(b)) else {
            return error(node, "an object reference can only be compared with another one, NULL or SELF");
        };
        let (x, y) = match (x, y) {
            (Some(x), y) => (x, y),
            (None, Some(y)) => (y, None),
            (None, None) => unreachable!("one is a reference"),
        };
        let same = Condition::Same(x, y);
        match relation {
            Relation::Equal => Ok(Some(same)),
            Relation::NotEqual => Ok(Some(Condition::Not(Box::new(same)))),
            _ => error(node, "object references can only be equal or not"),
        }
    }

    /// [MF] Whether this is NIL, which "contains an object reference referencing a nil object"
    /// and which the Checker inserts into each class (11.7 of "OO Programming with Object
    /// COBOL"). It is no reserved word (HRLHLHARES01U005, HRLHLHCLANU023 of Visual COBOL 11.0),
    /// so a program can have an item of its own of that name.
    pub(crate) fn is_nil(&self, node: &Rc<Tree>) -> bool {
        if !self.is_micro_focus_objects() || special(node).is_some() || upper(node) != "NIL" {
            return false;
        }
        // It comes as an identifier, an arithmetic expression or a name, as after SET ... TO.
        let is_item = |p: &cobaltite_semantics::Program| p.items.iter().any(|i| i.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case("NIL")));
        !std::iter::successors(Some(self), |l| l.outer.as_deref()).any(|l| is_item(l.program))
    }

    /// [MF] NIL as an item: "An object handle with value x"0000" always refers to the NilObject"
    /// (14.2.1), which a null object handle is (10.6.1). Nothing sets it.
    pub(crate) fn nil(&mut self) -> Place {
        let size = self.reference_size();
        Place { kind: Rc::new(Kind::Object), ..self.temporary("NIL", size) }
    }

    /// [MF] The file of the class whose data item of CLASS-CONTROL this names, if it does: "It
    /// creates a data item for each class named. At run-time, these data items hold an object
    /// handle to the class object" (5.1.2 of "OO Programming with Object COBOL").
    pub(crate) fn class_value(&self, node: &Rc<Tree>) -> Result<Option<String>> {
        if !self.is_micro_focus_objects() || special(node).is_some() {
            return Ok(None);
        }
        let Ok(name) = self.name(node) else { return Ok(None) };
        let Ok(Some(Target { program, definition: Definition::Other(i) })) = self.resolved(&name.node) else { return Ok(None) };
        let Some((_, there)) = self.around(program) else { return Ok(None) };
        if there.program.others[i].kind != "class" {
            return Ok(None);
        }
        Ok(Some(self.class_names(node)?.1))
    }

    /// [MF] The WORKING-STORAGE of an object, class object or method, which OOCTRL W decides
    /// (see `Settings::object_working_storage`): with +W it is the object storage of the object
    /// or class object ("the Working-Storage Section is treated as the Object-Storage Section",
    /// lrooxt of Server Express 2.0, HRLHLHOOXT01, HRCDRHCDIR4U), and in a method the
    /// directives of Server Express 1.0 to 2.2 (cyadir) make it LOCAL-STORAGE, of which those of
    /// Visual COBOL do not tell; with -W that of a method keeps its values between calls
    /// (HRLHLHOOXT07), and that of an object or class object is read "as a Working-Storage
    /// Section", whose "scope .. is restricted to the factory (class object) or instance object in
    /// which the section appears" (opmfdi of Server Express 4.0 SP2): one copy, which all its
    /// objects share, see `shared_by_objects`. Which one is the default, the manuals do not agree.
    pub(crate) fn object_working_storage(&self, unit: &Unit) -> Result<()> {
        let is_method = matches!(unit, Unit::Method(_));
        if !self.is_micro_focus_objects() || !(is_method || matches!(unit, Unit::Object | Unit::Factory)) {
            return Ok(());
        }
        let node = &self.program.node;
        let in_data = node.child_named("dataDivision").and_then(|d| d.child_named("workingStorageSection"));
        let Some(section) = in_data.or_else(|| node.child_named("workingStorageSection")) else { return Ok(()) };
        // "A class extension adds methods to an object class", whose Object-Storage Section is empty,
        // besides which it has "the Working-Storage Section and the Linkage Section" (17.3): "the
        // extension class cannot declare new class or instance data of its own, although it can
        // declare its own working storage" (opmfdi of Server Express 4.0 SP2). With +W that of an
        // object or class object would be its object storage; with -W it is one copy.
        if !is_method && self.is_in_extension() && self.program.settings.working_storage_of_objects() == Some(true) {
            return error(&section, "with OOCTRL(+W) the WORKING-STORAGE of an object or class object is its Object-Storage Section, which that of a class extension has empty (17.3)");
        }
        let default = "as from level 12 on the pages of one version disagree on the default: +W in optrbl and -W in cyadir of Server Express 4.0 SP2, +W in HRCDRHCDIR4U and -W in HRLHLHOOXT01 of Visual COBOL 8.0 and 11.0 (up to level 11 all give -W)";
        // "When Working-Storage is used to mean Local-Storage or Object-Storage, a Local-Storage
        // Section or Object-Storage Section, respectively, must not be specified" (cyadir of Server
        // Express 2.0; HRCDRHCDIR4U of Visual COBOL 11.0 the same of the Object-Storage Section).
        let in_data = node.child_named("dataDivision").and_then(|d| d.child_named("objectStorageSection"));
        let object_storage = in_data.or_else(|| node.child_named("objectStorageSection"));
        let in_data = node.child_named("dataDivision").and_then(|d| d.child_named("localStorageSection"));
        let local_storage = in_data.or_else(|| node.child_named("localStorageSection"));
        match (self.program.settings.working_storage_of_objects(), is_method) {
            (Some(true), false) if object_storage.is_some() => error(&section, "with OOCTRL(+W) the WORKING-STORAGE SECTION is the Object-Storage Section, so an OBJECT-STORAGE SECTION must not be given too"),
            (Some(_), false) | (Some(false), true) => Ok(()),
            (None, false) => error(&section, format!("not supported: the WORKING-STORAGE of an object or class object without OOCTRL(+W) or (-W), {default}")),
            (Some(true), true) if local_storage.is_some() => error(&section, "with OOCTRL(+W) the WORKING-STORAGE SECTION of a method is its Local-Storage Section, so a LOCAL-STORAGE SECTION must not be given too"),
            (Some(true), true) => Ok(()),
            (None, true) => error(&section, format!("not supported: the WORKING-STORAGE of a method without OOCTRL(-W), as with +W it is different, {default}")),
        }
    }

    /// A FILE SECTION in the OBJECT, FACTORY or CLASS-OBJECT paragraph where the format has none, before anything uses the file:
    /// - IBM: "FILE SECTION" is of programs and methods only (Enterprise COBOL 6.4 Language Reference, p. 162);
    /// - [MF] a class extension: "The only other sections that may be specified in the Data Division of a Class Extension are the
    ///   Working-Storage Section and the Linkage Section" (17.3 of lrooxt).
    pub(crate) fn file_section_of_paragraph(&self, unit: &Unit) -> Result<()> {
        let is_micro_focus = self.is_micro_focus_objects();
        let paragraph = match unit {
            Unit::Object => "OBJECT",
            Unit::Factory if is_micro_focus => "CLASS-OBJECT",
            Unit::Factory => "FACTORY",
            _ => return Ok(()),
        };
        let node = &self.program.node;
        let in_data = node.child_named("dataDivision").and_then(|d| d.child_named("fileSection"));
        let Some(section) = in_data.or_else(|| node.child_named("fileSection")) else { return Ok(()) };
        if !is_micro_focus {
            return error(&section, format!("the {paragraph} paragraph has no FILE SECTION, only a program and a method have one (Enterprise COBOL 6.4 Language Reference, p. 162): describe the file in the method"));
        }
        let Some(class) = self.outer.as_deref().filter(|_| self.is_in_extension()) else { return Ok(()) };
        let class = &class.program.name;
        error(&section, format!("the {paragraph} paragraph of the class extension {class} has no FILE SECTION: \"the only other sections that may be specified in the Data Division of a Class Extension are the Working-Storage Section and the Linkage Section\" (17.3 of lrooxt in Object COBOL 4.1): describe the file in the class which it extends, with the methods which use it"))
    }

    /// [MF] Whether the class around this paragraph is a class extension.
    fn is_in_extension(&self) -> bool {
        let heading = self.outer.as_deref().and_then(|o| crate::syntax::below(&o.program.node, "classIdParagraph"));
        heading.is_some_and(|h| parts(&h).iter().any(|p| matches!(p, Part::Word(w) if w == "EXTEND")))
    }

    /// [MF] The point UDT065: STATIC on an item of which each object or each call has a copy of its own. Refused, or with
    /// `unguaranteed` the copies stay, as without the word.
    pub(crate) fn static_in_copies(&mut self, model: &cobaltite_semantics::Model) {
        use cobaltite_semantics::{static_in_copies, StaticInCopies};
        for i in 0..self.program.items.len() {
            let place = match static_in_copies(&model.programs, self.id, i) {
                None => continue,
                Some(StaticInCopies::Object) => "the OBJECT paragraph, where each object has a copy of its own (HRLHLHPDF305)",
                Some(StaticInCopies::LocalStorage) => "local storage, of which each call has a copy of its own (HRLHLHPDF306)",
                Some(StaticInCopies::Initial) => "a program with INITIAL, whose items each call finds in their initial state (HRLHLHPDFX02)",
            };
            let text = format!("not supported: STATIC of {} in {place}: no page tells whether there is then one item for all", self.program.qualified_name(i));
            if let Err(text) = self.decide("UDT065", &text) {
                let position = crate::syntax::position(&self.program.items[i].node);
                self.fail(Error { position, text });
            }
        }
    }

    /// [MF] [`Program::shared`]: the records of the WORKING-STORAGE of an object or class object
    /// with OOCTRL(-W), which "the Compiler interprets .. as a Working-Storage Section" (opmfdi of
    /// Server Express 4.0 SP2), so that its objects do not each have a copy.
    pub(crate) fn shared_by_objects(&self, unit: &Unit) -> Vec<std::ops::Range<usize>> {
        if !self.is_micro_focus_objects() || !matches!(unit, Unit::Object | Unit::Factory) || self.program.settings.working_storage_of_objects() != Some(false) {
            return Vec::new();
        }
        // That of the Object-Storage Section, which each object has of its own, is in
        // `Section::WorkingStorage` too.
        let is_working_storage = |node: &Rc<Tree>| node.ancestor("workingStorageSection").is_some();
        let items = &self.program.items;
        let records = self.records.iter().filter(|(&i, (area, _))| *area == Area::Own && items[i].section == cobaltite_semantics::Section::WorkingStorage && is_working_storage(&items[i].node));
        let mut all: Vec<_> = records.filter_map(|(&i, &(_, start))| Some(start..start + items[i].layout.as_ref()?.total() as usize)).collect();
        all.sort_by_key(|r| r.start);
        all
    }

    /// [MF] An object reference made for the class object of a class.
    fn class_object_of(&mut self, class: String, s: &Rc<Tree>) -> Place {
        let size = self.reference_size();
        let place = Place { kind: Rc::new(Kind::Object), ..self.temporary("class", size) };
        self.add(Operation::SetClass { to: place.clone(), class }, s);
        place
    }

    /// The bytes of an object reference which no item describes (SELF, SELFCLASS, NIL, a class), as of one which an item does:
    /// a method can get it as a parameter. For Micro Focus 4, also where addresses have 8 (HRLHLHPDF40Q).
    fn reference_size(&self) -> usize {
        match self.program.settings.rules.storage.usage("OBJECT-REFERENCE") {
            Some(cobaltite_rules::UsageSize::Bytes(n)) => *n as usize,
            _ => self.address_size().unwrap_or(8),
        }
    }

    /// SELF as an operand.
    pub fn special_value(&self, node: &Rc<Tree>) -> Option<Result<Value>> {
        if self.is_nil(node) {
            return Some(Ok(Value::Address(Address::Null)));
        }
        match special(node)?.as_str() {
            "SELF" => Some(self.myself(node).map(|p| Value::Operand(Operand::Item(p)))),
            "SELFCLASS" => Some(self.selfclass(node).map(|p| Value::Operand(Operand::Item(p)))),
            "SUPER" => Some(error(node, "SUPER is only in INVOKE")),
            _ => None,
        }
    }

    /// [MF] The instance-of condition, `object-identifier-1 IS [NOT] INSTANCE OF [FACTORY OF] class-name-1 [ONLY]`
    /// (HRLHLHPDF60M): object-identifier-1 is an object reference (syntax rule 1), also SELF, SELFCLASS or NIL; class-name-1
    /// a class of the CLASS-CONTROL paragraph (syntax rule 2), which is named at run time by its file. Not executed: an
    /// interface (interface-name-1, syntax rule 3), as Cobaltite has none, and the instance-of-expression of managed COBOL,
    /// whose subject is any expression and whose type any type (GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16).
    pub(crate) fn instance_condition(&self, node: &Rc<Tree>) -> Result<Condition> {
        self.objects_allowed(node)?;
        let text = upper(node);
        if !self.is_micro_focus_objects() {
            return error(node, format!(
                "not supported: the instance-of condition {text} with the classes of Java (run.objects = \"java\"), as HRLHLHPDF60M tells \
                 it for those of Micro Focus"
            ));
        }
        if let Some(why) = self.before_net_express_4("the instance-of condition", &text, self.dialect().omitted_and_instance_conditions, "lrpdf6") {
            return error(node, why);
        }
        let children = nodes(node);
        let (Some(subject), Some(class)) = (children.first(), node.child_named("typeName")) else {
            return crate::syntax::internal(node, "an instance-of condition without its object or class");
        };
        let managed = |what: &str| {
            error(node, format!(
                "not supported: {text}, an instance-of-expression of managed COBOL (GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16), as {what}, \
                 and Cobaltite does not execute managed COBOL"
            ))
        };
        if !subject.is_node_named("identifier") {
            return managed("its subject is an expression");
        }
        let object = match self.special_value(subject) {
            Some(Ok(Value::Address(Address::Null))) => None,
            Some(Ok(Value::Operand(Operand::Item(p)))) => Some(p),
            Some(Ok(_)) => return crate::syntax::internal(subject, "a special register which is no object reference"),
            Some(Err(e)) => return Err(e),
            None => match self.object_target(subject)? {
                Some(p) => Some(p),
                None => {
                    return error(subject, format!(
                        "{} is not an object reference, which the subject of the instance-of condition {text} has to be (HRLHLHPDF60M, \
                         syntax rule 1)",
                        upper(subject)
                    ))
                }
            },
        };
        let word = upper(&class).trim().to_string();
        if !word.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            return managed("its type is not the name of a class");
        }
        let is_interface = |l: &Lowerer<'a>| l.program.others.iter().any(|o| o.kind == "interface" && o.name == word);
        if self.outwards().any(is_interface) {
            return error(&class, format!(
                "not supported: the instance-of condition {text} with the interface {word} (HRLHLHPDF60M, interface-name-1), as Cobaltite \
                 does not execute interfaces"
            ));
        }
        let (_, file) = self.class_names(&class)?;
        let said = |w: &str| parts(node).iter().any(|p| matches!(p, Part::Word(x) if x.eq_ignore_ascii_case(w)));
        let c = Condition::InstanceOf { object, class: file, factory: said("FACTORY"), only: said("ONLY") };
        Ok(if node.has_child("not") { Condition::Not(Box::new(c)) } else { c })
    }

    /// INVOKE.
    pub fn invoke(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        self.objects_allowed(s)?;
        if self.is_micro_focus_objects() {
            return self.invoke_of_micro_focus(s, context);
        }
        let mut all = parts(s).into_iter();
        let (Some(Part::Word(_)), Some(Part::Node(first)), Some(second)) = (all.next(), all.next(), all.next()) else { return unsupported(s) };
        let (mut arguments, mut returning, mut returning_type) = (Vec::new(), Returning::Nothing, None);
        let (mut failed, mut called, mut using, mut is_returning) = (None, None, false, false);
        for p in all {
            match p {
                Part::Word(w) if w == "USING" => using = true,
                Part::Word(w) if using && (w == "BY" || w == "VALUE") => {}
                Part::Word(w) if w == "REFERENCE" || w == "CONTENT" => return error(s, "the arguments of INVOKE are BY VALUE"),
                Part::Word(w) if w == "RETURNING" => (using, is_returning) = (false, true),
                Part::Node(n) if is_returning => {
                    let place = self.any_place(&n, Length::Sent)?;
                    if place.part.is_some() {
                        return error(&n, format!("a part of {} cannot be after RETURNING: identifier-4 \"Must not be reference-modified\" (Enterprise COBOL 6.4 Language Reference, p. 364)", place.name));
                    }
                    returning_type = self.java_of(&place, &n)?;
                    returning = Returning::Item(place);
                    is_returning = false;
                }
                Part::Node(n) if n.is_node_named("onException") => failed = Some(part(&n, "nestedStatements")?),
                Part::Node(n) if n.is_node_named("notOnException") => called = Some(part(&n, "nestedStatements")?),
                Part::Node(n) if n.is_node_named("end") => {}
                Part::Node(n) if using => arguments.push(self.sent(&n, s)?),
                _ => return unsupported(s),
            }
        }
        if called.is_none() && failed.as_ref().and_then(crate::calls::misplaced).is_some() {
            self.needs("run.on-exception-after-display", s)?;
        }
        // NOT ON EXCEPTION after a DISPLAY, which can have the phrase as well.
        if let Some(phrase) = failed.as_ref().filter(|_| called.is_none() && !self.rules.display_has_exceptions).and_then(crate::calls::misplaced) {
            called = Some(part(&phrase, "nestedStatements")?);
            self.taken.push(phrase);
        }
        let is_new = matches!(&second, Part::Word(w) if w == "NEW");
        let target = match special(&first).as_deref() {
            Some("SELF") => Invoked::Object(self.myself(&first)?),
            Some("SUPER") if upper(&first) == "SUPER" => {
                self.myself(&first)?;
                Invoked::Super
            }
            Some(_) => return error(&first, format!("a method cannot be invoked on {}", upper(&first))),
            None => match self.object_target(&first)? {
                Some(p) => Invoked::Object(p),
                None => Invoked::Class(self.class_names(&first)?.1),
            },
        };
        let method = match second {
            Part::Word(_) if is_new => None,
            Part::Node(n) if n.is_node_named("literal") => Some(match self.literal(&n)? {
                o @ (Operand::Text(_) | Operand::National(_)) => o,
                _ => return error(&n, "the name of a method is an alphanumeric or national literal"),
            }),
            Part::Node(n) => {
                if let Invoked::Object(p) = &target {
                    if self.java_of(p, &first)?.is_some() {
                        return error(&n, format!("{} has to be a universal object reference, as the name of the method is in an item", p.name));
                    }
                }
                let place = self.place(&n, Length::Sent)?;
                if !matches!(&*place.kind, Kind::Text | Kind::National) {
                    return error(&n, format!("{} cannot have the name of a method", place.name));
                }
                Some(Operand::Item(place))
            }
            _ => return unsupported(s),
        };
        if is_new {
            if !matches!(target, Invoked::Class(_)) {
                return error(&first, "NEW is only for a class");
            }
            if !arguments.is_empty() {
                return error(s, "not supported: NEW with USING, which is for Java classes, as they are not executed");
            }
            if matches!(returning, Returning::Nothing) {
                return error(s, "INVOKE with NEW needs RETURNING");
            }
            if !matches!(returning_type, None | Some(Java::Class(_))) {
                return error(s, "what NEW gives is an object reference");
            }
        } else if let (Returning::Item(p), None) = (&returning, &returning_type) {
            return error(s, format!("{} is a universal object reference, which only NEW can give", p.name));
        }
        let after = self.block();
        let then = if called.is_some() { self.block() } else { after };
        let otherwise = failed.is_some().then(|| self.block());
        let invoke = Invoke { target, method, arguments, returning, returning_type, then, otherwise, cobol: None };
        self.end(End::Invoke(Box::new(invoke)), s, after);
        self.body(then, called, after, s, context);
        self.body(otherwise.unwrap_or(after), failed, after, s, context);
        Ok(())
    }

    /// [MF] INVOKE: the method is found by its name in the class of the object, then in those
    /// it inherits from, and it gets the arguments as a program called by CALL does
    /// (HRLHLHPDF90D, 13.1.13 of lrpdf9 of Server Express 2.0). For Micro Focus, unlike ISO2002,
    /// BY CONTENT and BY VALUE, and the name of the method in an item, are for any object
    /// reference. The general format of Micro Focus has no ON EXCEPTION.
    /// [MF] With OOCTRL(+P) "the number of parameters in any method called or declared is limited
    /// to 31, plus an optional return value" (optrbl of Server Express 4.0 SP2, HRCDRHCDIR4U).
    fn within_parameter_types(&self, count: usize, node: &Tree) -> Result<()> {
        if self.program.settings.parameter_types && count > 31 {
            return error(node, format!("{count} parameters, but OOCTRL(+P) allows 31 at most, besides the returning item"));
        }
        Ok(())
    }

    fn invoke_of_micro_focus(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        use crate::calls::By;
        let mut all = parts(s).into_iter().peekable();
        let (Some(Part::Word(_)), Some(Part::Node(first))) = (all.next(), all.next()) else {
            return error(s, format!("not supported: {}", text_of(s)));
        };
        // [MF] "You can send a message to COBOL intrinsic data by using INVOKE...AS", with an
        // intrinsic class or a clone of one (opfwin).
        let mut sent_to_data = Vec::new();
        // [MF] INVOKE ... AS OBJECT (HRLHLHPDF922IMG; associtn.cbl, dictinry.cbl and collectn.cbl of
        // Personal COBOL 1.1): the data item holds an object reference, and the method is invoked on
        // the object it refers to, as when it is in an object reference of its own. The other
        // object views are those of identifiers, of which the manual of Object COBOL tells nothing.
        let mut as_object = false;
        if let Some(view) = first.child_named("objectView") {
            let words: Vec<String> = text_of(&view).split_whitespace().map(|w| w.to_uppercase()).collect();
            if words == ["AS", "OBJECT"] {
                as_object = true;
            } else {
                return error(&view, format!("not supported: INVOKE {}, of which the manual of Object COBOL tells nothing", text_of(&first)));
            }
        }
        if matches!(all.peek(), Some(Part::Word(w)) if w == "AS") {
            all.next();
            let Some(Part::Node(class)) = all.next() else { return unsupported(s) };
            if special(&first).is_some() || self.object_target(&first)?.is_some() {
                return error(&first, format!("INVOKE ... AS sends a message to data, but {} is an object reference", upper(&first)));
            }
            let item = self.argument_of(&first, By::Reference, None, s)?;
            let class = match self.class_value(&class)? {
                Some(c) => {
                    let place = self.class_object_of(c, s);
                    Argument { length: ArgumentLength::OfPlace, end: None, place, passing: crate::Passing::Reference, is_copy: true, null: false, below_01: false  }
                }
                None => match self.object_target(&class)? {
                    Some(place) => Argument { length: ArgumentLength::OfPlace, end: None, place, passing: crate::Passing::Reference, is_copy: false, null: false, below_01: false  },
                    None => return error(&class, format!("INVOKE ... AS takes an intrinsic class or an object reference to one, but {} is neither", upper(&class))),
                },
            };
            sent_to_data = vec![item, class];
        }
        let Some(Part::Node(second)) = all.next() else {
            return error(s, format!("not supported: {}", text_of(s)));
        };
        let target = match special(&first).as_deref() {
            _ if as_object => Invoked::Object(self.any_place(&first, Length::Sent)?),
            _ if !sent_to_data.is_empty() => Invoked::Data,
            Some("SELF") => Invoked::Object(self.myself(&first)?),
            Some("SELFCLASS") => Invoked::Object(self.selfclass(&first)?),
            Some("SUPER") if upper(&first) == "SUPER" => {
                self.myself(&first)?;
                Invoked::Super
            }
            Some(_) => return error(&first, format!("a method cannot be invoked on {}", upper(&first))),
            None if self.is_nil(&first) => Invoked::Object(self.nil()),
            None => match self.object_target(&first)? {
                Some(p) => Invoked::Object(p),
                None => Invoked::Class(self.class_names(&first)?.1),
            },
        };
        let method = if second.is_node_named("literal") {
            match self.literal(&second)? {
                o @ Operand::Text(_) => o,
                _ => return error(&second, "the name of a method is an alphanumeric literal"),
            }
        } else {
            let place = self.place(&second, Length::Sent)?;
            if !matches!(&*place.kind, Kind::Text) {
                return error(&second, format!("{} cannot have the name of a method, as it is not alphanumeric", place.name));
            }
            Operand::Item(place)
        };
        let (mut arguments, mut returning) = (sent_to_data, Returning::Nothing);
        let (mut by, mut using, mut is_returning) = (By::Reference, false, false);
        for p in all {
            match p {
                Part::Word(w) if w == "USING" && !using => using = true,
                Part::Word(w) if using && w == "BY" => {}
                Part::Word(w) if using && w == "REFERENCE" => by = By::Reference,
                Part::Word(w) if using && w == "CONTENT" => by = By::Content,
                Part::Word(w) if using && w == "VALUE" => by = By::Value,
                Part::Word(w) if w == "RETURNING" || w == "GIVING" => (using, is_returning) = (false, true),
                Part::Node(n) if is_returning && n.is_node_named("identifier") => {
                    // [MF] INVOKE names no call convention, so it has that of DEFAULTCALLS, if it has one.
                    if self.has_returning_first(None, s)? {
                        return self.no_returning_first(&n, "INVOKE with RETURNING");
                    }
                    let place = self.any_place(&n, Length::Sent)?;
                    // [MF] Reference modification "is allowed anywhere an identifier referencing a data item of the class alphanumeric or
                    // national is permitted" (HRLHLHCLANU045F005), and the page of INVOKE does not say otherwise (HRLHLHPDF90D). Of an item
                    // with an OCCURS DEPENDING ON "the maximum length is used" (HRLHLHPDF620S007). The whole item is the storage of the
                    // one of the method, which has no length of its own.
                    returning = Returning::Item(match place.part.is_some() {
                        true => self.with_length(place, Length::Returned, &n)?,
                        false => place,
                    });
                    is_returning = false;
                }
                Part::Node(n) if n.is_node_named("onException") || n.is_node_named("notOnException") => {
                    return error(&n, "not supported: ON EXCEPTION of INVOKE, which the general format of Micro Focus does not have (HRLHLHPDF90D)");
                }
                Part::Node(n) if n.is_node_named("end") => {}
                // NIL is not an item, but it is passed as one which is null.
                Part::Node(n) if using && self.is_nil(&n) && by != By::Value => {
                    let place = self.nil();
                    arguments.push(Argument { length: ArgumentLength::OfPlace, end: None, place, passing: crate::Passing::Reference, is_copy: true, null: false, below_01: false  });
                }
                Part::Node(n) if using && ["identifier", "literal", "arithmeticExpression", "integer"].iter().any(|k| n.is_node_named(k)) => {
                    // The data item of a class in CLASS-CONTROL "holds an object handle to the
                    // class object" (5.1.2).
                    if let Some(class) = self.class_value(&n)? {
                        let place = self.class_object_of(class, s);
                        let passing = if by == By::Value { crate::Passing::Value(Operand::Item(place.clone())) } else { crate::Passing::Reference };
                        arguments.push(Argument { length: ArgumentLength::OfPlace, end: None, place, passing, is_copy: true, null: false, below_01: false  });
                        continue;
                    }
                    arguments.push(self.argument_of(&n, by, None, s)?);
                }
                _ => return error(s, format!("not supported: {}", text_of(s))),
            }
        }
        self.within_parameter_types(arguments.len(), s)?;
        let then = self.block();
        let returned = self.returned_object(&returning, s);
        let invoke = Invoke { target, method: Some(method), arguments: Vec::new(), returning, returning_type: None, then, otherwise: None, cobol: Some(arguments) };
        self.end(End::Invoke(Box::new(invoke)), s, then);
        if let Some(check) = returned {
            self.add(check, s);
        }
        self.body(then, None, then, s, context);
        Ok(())
    }

    /// An argument of INVOKE: an item, or a literal in an item made for it.
    fn sent(&mut self, node: &Rc<Tree>, s: &Tree) -> Result<Sent> {
        if special(node).is_some() {
            return error(node, format!("{} cannot be an argument", upper(node)));
        }
        if node.is_node_named("arithmeticExpression") {
            return error(node, "an argument of INVOKE cannot be an arithmetic expression");
        }
        if let Value::Operand(Operand::Item(place)) = self.value(node)? {
            return match self.java_of(&place, node)? {
                Some(java) => Ok(Sent { place, java }),
                None => error(node, format!("{} is a universal object reference, which cannot be an argument", place.name)),
            };
        }
        let what = || error::<Sent>(node, format!("{} is not a literal which Java has a type for", text_of(node)));
        let (java, kind, size) = if let Some(number) = self.floating_literal(node) {
            number?;
            let floating = if self.rules.has_binary_floats { Floating::Long } else { Floating::HexadecimalLong };
            (Java::Double, Kind::Floating(floating), 8)
        } else {
            let int = (Java::Int, Kind::Number(Number { repr: Repr::Binary, digits: 9, scale: 0, signed: true, signs: Signs::Ascii }), 4);
            match self.literal(node)? {
                Operand::Number(n, digits) if n.scale <= 0 && digits <= 9 => int,
                Operand::Figurative(Figurative::Zero) => int,
                Operand::Text(t) if t.len() == 1 => (Java::Byte, Kind::Text, 1),
                Operand::Figurative(Figurative::Space | Figurative::Quote | Figurative::HighValue | Figurative::LowValue | Figurative::Character(_)) => (Java::Byte, Kind::Text, 1),
                Operand::National(t) if t.len() == 2 => (Java::Char, Kind::National, 2),
                _ => return what(),
            }
        };
        let place = Place { kind: Rc::new(kind), ..self.temporary("argument", size) };
        let value = self.value(node)?;
        let from = match value {
            Value::Operand(o) => o,
            Value::Expression(e) => {
                self.assign(place.clone(), e, s);
                return Ok(Sent { place, java });
            }
            Value::Address(_) => return what(),
        };
        self.add(Operation::Move { from, to: vec![place.clone()] }, s);
        Ok(Sent { place, java })
    }
}
