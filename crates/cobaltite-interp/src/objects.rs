//! Object-oriented COBOL, as IBM has it for Java: objects, and INVOKE of the methods of classes
//! written in COBOL. java.lang.Object is the root of each hierarchy, with NEW and `equals`, the
//! only of its methods which the manuals name. Objects stay until the run ends.
//!
//! Micro Focus has its own, of native OO COBOL: each class has a class object, an instance of
//! the metaclass Behavior with its own copy of the data of each CLASS-OBJECT of its hierarchy;
//! methods are found by name, first in the class and those it inherits from, then in Behavior
//! and Base of the class library ("OO Programming with Object COBOL" of Server Express 2.0,
//! 11.3.1, 11.4.1); and "finalize" of Base destroys an object.

use std::ops::Range;

use cobaltite_description::screens::Screens;
use cobaltite_ir::{is_little, Argument, BlockId, Invoke, Invoked, Java, Operand, Passing, Place, Returning, Unit, BASE, ROOT};
use cobaltite_runtime::{statements, Kind, Repr};

use crate::{Frame, Machine, Problem, Result1};

pub(crate) mod sorted;
use sorted::{Sorted, SORTED};

/// An object.
pub(crate) struct Instance {
    /// The program of its class; `None` for java.lang.Object itself and a CharacterArray.
    class: Option<usize>,
    /// Where its copy of the data of each OBJECT paragraph starts, by the program of that; for
    /// a class object that of each CLASS-OBJECT paragraph.
    data: Vec<(usize, usize)>,
    /// [MF] It is the class object of its class.
    is_class: bool,
    /// [MF] "finalize" destroyed it.
    is_gone: bool,
    /// [MF] It is an object of the class library which is not written in COBOL.
    library: Option<Library>,
}

fn wrong<T>(text: String) -> Result1<T> {
    Err(Problem::Text(text))
}

impl<'a> Machine<'a> {
    /// The class which Java has by this name.
    fn class(&self, name: &str) -> Option<usize> {
        self.programs.iter().position(|p| matches!(&p.unit, Unit::Class { name: n, .. } if n == name))
    }

    fn class_name(&self, class: usize) -> &'a str {
        match &self.programs[class].unit {
            Unit::Class { name, .. } => name,
            _ => unreachable!("it is a class"),
        }
    }

    /// A class, and those it inherits from, up to java.lang.Object, which is not in it.
    fn hierarchy(&self, class: usize) -> Result1<Vec<usize>> {
        let mut out = vec![class];
        loop {
            let last = out[out.len() - 1];
            let Unit::Class { name, parent, .. } = &self.programs[last].unit else { unreachable!("it is a class") };
            // Micro Focus: Base of the class library, or no class.
            if parent == ROOT || parent == BASE || parent.is_empty() {
                return Ok(out);
            }
            match self.class(parent) {
                Some(c) if out.contains(&c) => return wrong(format!("the class {name} inherits from itself")),
                Some(c) => out.push(c),
                None => {
                    return wrong(format!(
                        "the class {name} inherits from {parent}, which is not a class of this run: classes of Java are not executed"
                    ))
                }
            }
        }
    }

    /// Whether an object is one of a class, or of one which inherits from it.
    fn is_of(&self, object: usize, class: &str) -> Result1<bool> {
        if class == ROOT {
            return Ok(true);
        }
        let Some(c) = self.objects[object].class else { return Ok(false) };
        Ok(self.hierarchy(c)?.into_iter().any(|k| self.class_name(k) == class))
    }

    fn name_of_object(&self, object: usize) -> &'a str {
        match &self.objects[object] {
            Instance { library: Some(l), .. } => l.class(),
            o => o.class.map_or(ROOT, |c| self.class_name(c)),
        }
    }

    /// The object which an object reference refers to.
    pub(crate) fn object_in(&self, place: &Place) -> Result1<Option<usize>> {
        let bytes = &self.memory[self.range(place)?];
        let n = bytes.iter().fold(0u64, |n, b| n << 8 | *b as u64);
        match usize::try_from(n) {
            Ok(0) => Ok(None),
            Ok(n) if n <= self.objects.len() => Ok(Some(n - 1)),
            _ => wrong(format!("{} does not refer to an object", place.name)),
        }
    }

    fn put_object(&mut self, range: Range<usize>, object: Option<usize>) {
        let n = object.map_or(0, |o| o as u64 + 1).to_be_bytes();
        let size = range.len();
        self.memory[range].copy_from_slice(&n[8 - size..]);
    }

    /// SET of an object reference.
    pub(crate) fn set_object(&mut self, to: &Place, from: Option<&Place>, class: Option<&str>) -> Result1<()> {
        let object = match from {
            Some(p) => self.object_in(p)?,
            None => None,
        };
        if let (Some(o), Some(c)) = (object, class) {
            if !self.is_of(o, c)? {
                return wrong(format!("{} cannot refer to an object of {}, which is not {c} and does not inherit from it", to.name, self.name_of_object(o)));
            }
        }
        let range = self.range(to)?;
        self.put_object(range, object);
        Ok(())
    }

    /// Whether two object references refer to the same object, or the first one to none.
    pub(crate) fn same(&self, a: &Place, b: Option<&Place>) -> Result1<bool> {
        let other = match b {
            Some(b) => self.object_in(b)?,
            None => None,
        };
        Ok(self.object_in(a)? == other)
    }

    /// Where the current object has the data of an OBJECT paragraph. A class extension WITH DATA
    /// has a copy of the definitions of the data of the class it extends, whose data it is (17.3).
    pub(crate) fn object_data(&self, unit: usize) -> Result1<usize> {
        let unit = self.extended_data(unit).unwrap_or(unit);
        let found = self.current.object.and_then(|o| self.objects[o].data.iter().find(|d| d.0 == unit));
        match found {
            Some(&(_, base)) => Ok(base),
            None => wrong("the data of an object is used outside of its methods".into()),
        }
    }

    /// [MF] For the OBJECT or CLASS-OBJECT paragraph of a class extension WITH DATA, that of the
    /// class it extends.
    fn extended_data(&self, unit: usize) -> Option<usize> {
        let class = self.programs[unit].parent?;
        let Unit::Class { extends: Some(e), with_data: true, .. } = &self.programs[class].unit else { return None };
        let extended = self.class(e)?;
        let kind = std::mem::discriminant(&self.programs[unit].unit);
        self.programs.iter().position(|p| p.parent == Some(extended) && std::mem::discriminant(&p.unit) == kind)
    }

    /// [MF] The data of the OBJECT or CLASS-OBJECT paragraphs of a class and of those it inherits
    /// from, as it is at first, with where each one is. That of a class which inherits WITH DATA
    /// begins with the definitions of that of the class it inherits from, which so has the same
    /// place: "the data item that gets updated is instanceItemA held in instance object B1's
    /// storage" (11.3.2.2).
    fn data_of_hierarchy(&mut self, class: usize, is_factory: bool) -> Result1<Vec<(usize, usize)>> {
        let mut data = Vec::new();
        // Where the data of the class before is, and its size, if it inherits WITH DATA.
        let mut shared: Option<(usize, usize)> = None;
        for k in self.hierarchy(class)? {
            if is_factory {
                self.load_once(k)?;
            }
            let is_it = |p: &cobaltite_ir::Program| p.parent == Some(k) && matches!((&p.unit, is_factory), (Unit::Object, false) | (Unit::Factory, true));
            let Some(u) = self.programs.iter().position(is_it) else {
                shared = None;
                continue;
            };
            let size = self.programs[u].memory.len();
            let base = match shared {
                Some((base, room)) if size <= room => base,
                Some(_) => return wrong(format!("the data of the class {} is larger than the copy which a class has which inherits WITH DATA from it", self.class_name(k))),
                None => {
                    let base = self.memory.len();
                    self.memory.extend(&self.programs[u].memory);
                    base
                }
            };
            data.push((u, base));
            shared = matches!(self.programs[k].unit, Unit::Class { with_data: true, .. }).then_some((base, size));
        }
        Ok(data)
    }

    /// NEW: an object, with the data of each OBJECT paragraph as it is at first.
    fn new_object(&mut self, class: Option<usize>) -> Result1<usize> {
        let data = match class {
            Some(c) => self.data_of_hierarchy(c, false)?,
            None => Vec::new(),
        };
        self.objects.push(Instance { class, data, is_class: false, is_gone: false, library: None });
        Ok(self.objects.len() - 1)
    }

    /// The method of a class with this signature.
    fn method_of(&self, class: usize, name: &str, is_factory: bool, types: &[&Java]) -> Option<usize> {
        let programs = self.programs;
        programs.iter().position(|p| match &p.unit {
            Unit::Method(m) => {
                let unit = p.parent.expect("a method is in a factory or object definition");
                programs[unit].parent == Some(class)
                    && m.is_factory == is_factory
                    && m.name == name
                    && m.parameters.len() == types.len()
                    && m.parameters.iter().zip(types).all(|(a, b)| a == *b)
            }
            _ => false,
        })
    }

    /// The class of a method.
    fn class_of_method(&self, method: usize) -> usize {
        let unit = self.programs[method].parent.expect("a method is in a factory or object definition");
        self.programs[unit].parent.expect("which is in a class")
    }

    /// Makes the data of a class or of its factory, the first time it is needed.
    fn load_once(&mut self, id: usize) -> Result1<()> {
        if self.loaded[id].is_none() {
            self.load(id)?;
        }
        Ok(())
    }

    /// INVOKE. Gives where to go on.
    pub(crate) fn invoke(&mut self, invoke: &'a Invoke) -> Result1<BlockId> {
        // [MF] A method which a SortedCollection asked came back.
        if let Some(then) = self.sort_again(invoke)? {
            return Ok(then);
        }
        let name = match &invoke.method {
            Some(o) => {
                let bytes = self.characters(o, 1)?;
                let is_national = matches!(o, Operand::National(_)) || matches!(o, Operand::Item(p) if p.kind.is_national());
                let bytes = if is_national { cobaltite_runtime::characters_of_national(&bytes)? } else { bytes };
                Some(String::from_utf8_lossy(&bytes).trim_end_matches(' ').to_string())
            }
            None => None,
        };
        if let (Some(arguments), Some(name)) = (&invoke.cobol, &name) {
            return self.invoke_by_name(invoke, arguments, name);
        }
        // Before anything is changed, also by the method.
        let values = invoke.arguments.iter().map(|a| Ok(self.memory[self.range(&a.place)?].to_vec())).collect::<Result1<Vec<_>>>()?;
        let types: Vec<&Java> = invoke.arguments.iter().map(|a| &a.java).collect();
        let (object, classes, is_factory) = match &invoke.target {
            Invoked::Class(c) => {
                let class = self.class(c);
                if class.is_none() && c != ROOT {
                    return wrong(format!("there is no class {c} in this run: classes of Java are not executed"));
                }
                if name.is_none() {
                    return self.new(class, invoke);
                }
                (None, class.map_or(Ok(Vec::new()), |k| self.hierarchy(k))?, true)
            }
            Invoked::Object(p) => {
                let Some(object) = self.object_in(p)? else {
                    return wrong(format!("a method is invoked on {}, which refers to no object", p.name));
                };
                let classes = self.objects[object].class.map_or(Ok(Vec::new()), |k| self.hierarchy(k))?;
                (Some(object), classes, false)
            }
            Invoked::Super => {
                let mut classes = self.hierarchy(self.class_of_method(self.current.program))?;
                classes.remove(0);
                (self.current.object, classes, false)
            }
        };
        let name = name.expect("NEW was before");
        match classes.iter().find_map(|&k| self.method_of(k, &name, is_factory, &types)) {
            Some(method) => self.enter(method, object, values, invoke),
            None if !is_factory && name == "equals" && types == [&Java::Class(ROOT.into())] => {
                let other = values[0].iter().fold(0u64, |n, b| n << 8 | *b as u64);
                let is_same = object.map_or(0, |o| o as u64 + 1) == other;
                self.equals(is_same, invoke)?;
                Ok(invoke.then)
            }
            None => match invoke.otherwise {
                Some(otherwise) => Ok(otherwise),
                None => {
                    let of = match object {
                        Some(o) => format!("an object of {}", self.name_of_object(o)),
                        None => match &invoke.target {
                            Invoked::Class(c) => format!("the class {c}"),
                            _ => unreachable!("only a class has no object"),
                        },
                    };
                    let types: Vec<String> = types.iter().map(|t| t.to_string()).collect();
                    wrong(format!("{of} has no method {name:?} with the parameters ({})", types.join(", ")))
                }
            },
        }
    }

    /// NEW, for a class written in COBOL or java.lang.Object.
    fn new(&mut self, class: Option<usize>, invoke: &Invoke) -> Result1<BlockId> {
        let object = self.new_object(class)?;
        let Returning::Item(to) = &invoke.returning else { unreachable!("NEW has RETURNING") };
        if let Some(Java::Class(c)) = &invoke.returning_type {
            if !self.is_of(object, c)? {
                return wrong(format!("{} cannot refer to an object of {}, which is not {c} and does not inherit from it", to.name, self.name_of_object(object)));
            }
        }
        let range = self.range(to)?;
        self.put_object(range, Some(object));
        Ok(invoke.then)
    }

    /// `equals` of java.lang.Object: whether it is the same object.
    fn equals(&mut self, is_same: bool, invoke: &Invoke) -> Result1<()> {
        match (&invoke.returning, &invoke.returning_type) {
            (Returning::Item(to), Some(Java::Boolean)) => {
                let range = self.range(to)?;
                self.memory[range].copy_from_slice(&[is_same as u8]);
                Ok(())
            }
            (Returning::Item(to), _) => wrong(format!("equals gives back a boolean, but {} is not one", to.name)),
            (_, _) => wrong("equals gives back a boolean, but INVOKE has no RETURNING".into()),
        }
    }

    /// Calls a method, with its own parameters.
    fn enter(&mut self, id: usize, object: Option<usize>, values: Vec<Vec<u8>>, invoke: &'a Invoke) -> Result1<BlockId> {
        let programs = self.programs;
        let program = &programs[id];
        let Unit::Method(m) = &program.unit else { unreachable!("it is a method") };
        match (&invoke.returning, &m.returning) {
            (Returning::Item(to), Some(java)) if invoke.returning_type.as_ref() != Some(java) => {
                return wrong(format!("the method {:?} gives back {java}, but {} is not one", m.name, to.name));
            }
            (Returning::Item(to), None) => return wrong(format!("the method {:?} gives nothing back, but INVOKE has {} after RETURNING", m.name, to.name)),
            (Returning::Nothing, Some(_)) => return wrong(format!("the method {:?} gives something back, but INVOKE has no RETURNING", m.name)),
            _ => {}
        }
        let class = self.class_of_method(id);
        self.load_once(class)?;
        if m.is_factory {
            self.load_once(program.parent.expect("it is in a factory definition"))?;
        }
        let is_called_again = self.is_called_again(id)?;
        let base = self.load(id)?;
        let local = if is_called_again { self.activation(id) } else { base };
        // The parameters are what each call has of its own.
        for ((place, value), sent) in program.by_value.iter().zip(values).zip(&invoke.arguments) {
            let place = place.as_ref().expect("the parameters of methods are BY VALUE");
            let range = local + place.address..local + place.address + place.size;
            if range.len() != value.len() {
                return wrong(format!("{} is not described as the parameter {} of the method {:?}", sent.place.name, place.name, m.name));
            }
            self.memory[range.clone()].copy_from_slice(&value);
            let is_other_order = match (&*sent.place.kind, &*place.kind) {
                (Kind::Number(a), Kind::Number(b)) => is_little(a).zip(is_little(b)).is_some_and(|(a, b)| a != b),
                _ => false,
            };
            if is_other_order {
                self.memory[range].reverse();
            }
        }
        if let Some(myself) = &m.myself {
            let at = if program.is_local(myself.address) { local } else { base };
            self.put_object(at + myself.address..at + myself.address + myself.size, object);
        }
        let frame = Frame {
            program: id,
            base,
            parameters: Vec::new(),
            returning: Some(&invoke.returning),
            performs: Vec::new(),
            then: invoke.then,
            declarative: None,
            copies: Vec::new(),
            object,
            local,
            saved: Vec::new(),
            again: None,
        };
        self.callers.push(std::mem::replace(&mut self.current, frame));
        self.tell_addresses()?;
        Ok(program.entry)
    }
}

/// [MF] The instance methods of Base in its class library reference (clbase00 of Server Express
/// 2.0), and those of Behavior, of which class objects are instances (clbeha00).
const OF_BASE: &[&str] = &[
    "addSpy", "addSpyCallback", "basicCopy", "becomes", "class", "className", "CompatibilityError", "connect", "connectTo",
    "containsCharacters", "containsDBCSCharacters", "copy", "copyContents", "dealloc", "deepCopy", "deepfinalize",
    "deepfinalizeWithDepth", "defineInSocket", "description", "disconnectSignal", "dispatchEvent", "display", "displayRecursion",
    "doEvent", "doIdleProcessing", "duplicatesNotOK", "duplicatesOK", "equal", "finalize", "getSignalHandlers", "getTraceLevel",
    "hash", "isBitmap", "isClass", "isColor", "isComp5", "isCompX", "isDBCSCharacterArray", "isDBCSEnvironment", "isDesktop",
    "isIcon", "isInputSignal", "isMenu", "isMenubar", "isMenuParent", "isMetaClass", "isOutputSignal", "isPopUp", "isPrinter",
    "isProcessItem", "isSequenced", "isSubMenu", "isTypeOf", "isWindow", "makeComponent", "malloc", "prepareToBeSaved",
    "raiseExceptionWithTextCollection", "readyForApplicationStart", "reallydeepfinalize", "registerBaseMessageFile",
    "removeDelegate", "removeSignalDependant", "removeSpy", "removeSpyCallback", "setDelegate", "setEvent", "setTraceLevel", "size",
    "sizeInBytes", "species", "translateEvent", "translateEventToSignal", "whatdidntIUnderstand",
];
/// [MF] "raiseException", which "is implemented in the Base class and is inherited by all
/// subclasses" (20.2.2 of "OO Programming with Object COBOL"), though the page of Base in the
/// class library reference does not list it (clbase00).
const RAISING: &[&str] = &["raiseException"];
const OF_BEHAVIOR: &[&str] = &[
    "allClasses", "allInstances", "allmethods", "baseClass", "basicnew", "description", "getFileName", "GetNumberOfObjects",
    "handlefromfilename", "handlefromfilenameAndClassName", "immediatesubclasses", "implements", "initializeClass",
    "initializeClassExtension", "isClass", "isimmediatesubclass", "isMetaClass", "isSubclass", "Name", "new", "newIndexedInstance",
    "respondsTo", "superclass",
];

impl<'a> Machine<'a> {
    /// [MF] Whether the program of a factory or object definition has data which each object has
    /// its own copy of: that of OBJECT, and for Micro Focus that of CLASS-OBJECT, which the class
    /// object has.
    pub(crate) fn is_object_data(&self, id: usize) -> bool {
        match self.programs[id].unit {
            Unit::Object => true,
            Unit::Factory => self.programs[id].rules.objects == cobaltite_rules::Objects::MicroFocus,
            _ => false,
        }
    }

    /// [MF] The class object of a class, made when it gets its first message, with its own copy
    /// of the data of the CLASS-OBJECT paragraph of each class of its hierarchy (11.4.1).
    fn class_object(&mut self, class: usize) -> Result1<usize> {
        if let Some(&o) = self.class_objects.get(&class) {
            return Ok(o);
        }
        let data = self.data_of_hierarchy(class, true)?;
        self.objects.push(Instance { class: Some(class), data, is_class: true, is_gone: false, library: None });
        let object = self.objects.len() - 1;
        self.class_objects.insert(class, object);
        Ok(object)
    }

    /// [MF] Whether the hierarchy of a class has Base at its root, and so its methods.
    fn has_base(&self, class: usize) -> Result1<bool> {
        let top = *self.hierarchy(class)?.last().expect("it has the class");
        Ok(matches!(&self.programs[top].unit, Unit::Class { parent, .. } if parent == BASE))
    }

    /// [MF] INVOKE: the method of the class of the object, or of one it inherits from, by its
    /// name, which has no case, as OOCTRL(+F) folds it to lower case (HRCDRHCDIR4U) and the class
    /// library reference writes "basicnew" beside "isMetaClass"; then Behavior for a class object
    /// and Base. What none of them has, Base answers with "doesNotUnderstand", which stops the
    /// run (11.3.1).
    fn invoke_by_name(&mut self, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let (object, classes) = match &invoke.target {
            Invoked::Class(c) => {
                let Some(class) = self.class(c) else {
                    return self.to_library_class(c, invoke, arguments, name);
                };
                if let Unit::Class { extends: Some(e), .. } = &self.programs[class].unit {
                    return wrong(format!("{name:?} is sent to the class extension {c}, which gets no messages: its methods are those of {e} (17.3)"));
                }
                (self.class_object(class)?, self.hierarchy(class)?)
            }
            Invoked::Object(p) => {
                // "A null object handle is always taken to refer to the NilObject" (10.6.1).
                let Some(object) = self.object_in(p)? else {
                    return self.to_nil(invoke, arguments, name);
                };
                if self.objects[object].is_gone {
                    return wrong(format!("a method is invoked on {}, which refers to an object which \"finalize\" destroyed", p.name));
                }
                if self.objects[object].library.is_some() {
                    return self.to_library(object, invoke, arguments, name);
                }
                let class = self.objects[object].class.expect("objects of Micro Focus have a class");
                (object, self.hierarchy(class)?)
            }
            Invoked::Super => {
                let mut classes = self.hierarchy(self.class_for_super()?)?;
                classes.remove(0);
                (self.current.object.expect("a method of Micro Focus has SELF"), classes)
            }
        };
        // "A class is guaranteed to be loaded and initialized by the time it receives its first
        // message": its PROCEDURE DIVISION, "only ever executed once" (11.4.2). Those of the
        // classes it inherits from come first, as it has a copy of their data (11.4.1). Then the
        // INVOKE is executed again.
        let uninitialized = classes.iter().rev().find(|&&k| !self.initialized.contains(&k) && matches!(self.programs[k].unit, Unit::Class { initializes: true, .. }));
        if let Some(&class) = uninitialized {
            return self.initialize(class, invoke);
        }
        let is_class = self.objects[object].is_class;
        if let Some(method) = self.method_by_name(&classes, is_class, name)? {
            return self.enter_by_name(method, object, invoke, arguments);
        }
        // "A COBOL call statement to extension-name-1 must be executed before any of the
        // methods in the class extension are invoked" (17.3).
        let programs = self.programs;
        let unregistered = programs.iter().enumerate().find(|&(id, p)| match &p.unit {
            Unit::Method(m) if m.is_factory == is_class && m.name.eq_ignore_ascii_case(name) => {
                let class = self.class_of_method(id);
                !self.extensions.contains(&class) && self.extended(class).is_some_and(|k| classes.contains(&k))
            }
            _ => false,
        });
        if let Some((id, _)) = unregistered {
            let extension = self.class_name(self.class_of_method(id));
            return wrong(format!("{name:?} is a method of the class extension {extension}, which no CALL registered before it was invoked (17.3)"));
        }
        let class = self.objects[object].class.expect("objects of Micro Focus have a class");
        let what = if is_class { "the class object of" } else { "an object of" };
        let class_name = self.class_name(class);
        // "All class objects are instances of Behavior", which "is a subclass of Base" (11.3.1),
        // also those of a class which does not inherit from Base: "The "new" method ... is part
        // of the metaclass, Behavior, and is always available" (11.3). What an object of such
        // a class does with a message which it has no method for, the manual does not tell.
        if !is_class && !self.has_base(class)? {
            return wrong(format!(
                "not supported: {name:?} to {what} {class_name}, which has no method of this name and does not inherit from Base"
            ));
        }
        let of_library = |all: &[&'static str]| all.iter().find(|m| m.eq_ignore_ascii_case(name)).copied();
        if let Some(m) = of_library(OF_BEHAVIOR).filter(|_| is_class).or_else(|| of_library(OF_BASE)).or_else(|| of_library(RAISING)) {
            return self.of_library(m, object, invoke, arguments);
        }
        // "If you want to create objects which can handle messages they don't understand, you
        // can reimplement the "doesNotUnderstand" message", which Base sends "back to the
        // object which originally received the message" (11.3.1). What it gets, the manual
        // does not tell, so only one without parameters is executed, for an INVOKE without
        // RETURNING, after which the program goes on after the INVOKE.
        let all = self.hierarchy(class)?;
        let Some(own) = self.method_by_name(&all, is_class, "doesNotUnderstand")? else {
            return wrong(format!("{what} {class_name} does not understand {name:?}, so Base stops the run"));
        };
        let program = &self.programs[own];
        if !program.parameters.is_empty() || program.returning.is_some() {
            return wrong(format!("not supported: \"doesNotUnderstand\" of {class_name} with parameters or RETURNING, as the manual does not tell what it gets"));
        }
        if let Returning::Item(to) = &invoke.returning {
            return wrong(format!("not supported: {name:?}, which {what} {class_name} does not understand, with {} after RETURNING, as the manual does not tell what it gets after \"doesNotUnderstand\"", to.name));
        }
        self.enter_by_name(own, object, invoke, &[])
    }

    /// [MF] Executes the PROCEDURE DIVISION of a class, after which the INVOKE is executed again.
    /// It gives nothing back.
    fn initialize(&mut self, class: usize, invoke: &'a Invoke) -> Result1<BlockId> {
        const NOTHING: &Returning = &Returning::Nothing;
        self.initialized.push(class);
        let base = self.load(class)?;
        let frame = Frame {
            program: class,
            base,
            parameters: Vec::new(),
            returning: Some(NOTHING),
            performs: Vec::new(),
            then: invoke.then,
            declarative: None,
            copies: Vec::new(),
            object: None,
            local: base,
            saved: Vec::new(),
            again: Some(invoke),
        };
        self.callers.push(std::mem::replace(&mut self.current, frame));
        self.tell_addresses()?;
        Ok(self.programs[class].entry)
    }

    /// [MF] The method of this name, in any case, of the first of these classes which has one,
    /// itself or in a class extension of it which a CALL registered (17.3).
    fn method_by_name(&self, classes: &[usize], is_class: bool, name: &str) -> Result1<Option<usize>> {
        let programs = self.programs;
        for &k in classes {
            let found: Vec<usize> = (0..programs.len())
                .filter(|&id| match &programs[id].unit {
                    Unit::Method(m) => {
                        let unit = programs[id].parent.expect("a method is in a factory or object definition");
                        let class = programs[unit].parent.expect("which is in a class");
                        (class == k || self.extensions.contains(&class) && self.extended(class) == Some(k))
                            && m.is_factory == is_class
                            && m.name.eq_ignore_ascii_case(name)
                    }
                    _ => false,
                })
                .collect();
            match found.as_slice() {
                [] => {}
                [one] => return Ok(Some(*one)),
                [..] => {
                    return wrong(format!(
                        "not supported: {name:?} to {}, which it has more than once with its class extensions, as the manual does not tell which is executed",
                        self.class_name(k)
                    ))
                }
            }
        }
        Ok(None)
    }

    /// [MF] The class which a class extension extends, if it is one and the class is in the run.
    fn extended(&self, class: usize) -> Option<usize> {
        match &self.programs[class].unit {
            Unit::Class { extends: Some(e), .. } => self.class(e),
            _ => None,
        }
    }

    /// [MF] The class for SUPER in a method: that which a class extension extends, as its
    /// methods are those of that class (17.3).
    fn class_for_super(&self) -> Result1<usize> {
        let class = self.class_of_method(self.current.program);
        match &self.programs[class].unit {
            Unit::Class { extends: Some(e), name, .. } => self.class(e).ok_or_else(|| Problem::Text(format!("the class extension {name} extends {e}, which is not a class of this run"))),
            _ => Ok(class),
        }
    }

    /// [MF] CALL of a class extension registers its methods "with the OO runtime system" (17.3).
    pub(crate) fn register_extension(&mut self, id: usize, arguments: &[Argument], returning: Option<&Returning>) -> Result1<()> {
        let Unit::Class { name, extends: Some(e), .. } = &self.programs[id].unit else { unreachable!("it is a class extension") };
        if !arguments.is_empty() || returning.is_some() {
            return wrong(format!("not supported: CALL of the class extension {name} with USING or RETURNING, as the manual tells only that the CALL registers its methods"));
        }
        if self.class(e).is_none() {
            return wrong(format!("the class extension {name} extends {e}, which is not a class of this run"));
        }
        if !self.extensions.contains(&id) {
            self.extensions.push(id);
        }
        Ok(())
    }

    /// [MF] Calls a method, which gets the arguments as a program which is called does.
    fn enter_by_name(&mut self, id: usize, object: usize, invoke: &'a Invoke, arguments: &'a [Argument]) -> Result1<BlockId> {
        self.check_method_returning(id, invoke)?;
        let parameters = self.parameters_for(id, arguments)?;
        let copies = self.copies_of(arguments)?;
        self.enter_method(id, object, invoke, parameters, copies)
    }

    /// The copies made BY CONTENT for a call, if a program of the run uses pointers.
    fn copies_of(&self, arguments: &[Argument]) -> Result1<Vec<Range<usize>>> {
        match self.programs.iter().any(|p| p.uses_pointers) {
            true => arguments.iter().filter(|a| a.is_copy).map(|a| self.range(&a.place)).collect(),
            false => Ok(Vec::new()),
        }
    }

    /// [MF] Whether a method gives something back exactly when the INVOKE has RETURNING.
    fn check_method_returning(&self, id: usize, invoke: &Invoke) -> Result1<()> {
        let program = &self.programs[id];
        let Unit::Method(m) = &program.unit else { unreachable!("it is a method") };
        match (&invoke.returning, &program.returning) {
            (Returning::Item(to), None) => wrong(format!("the method {:?} gives nothing back, but INVOKE has {} after RETURNING", m.name, to.name)),
            (Returning::Nothing, Some(_)) => wrong(format!("the method {:?} gives something back, but INVOKE has no RETURNING", m.name)),
            (Returning::Item(_), Some(_)) => self.check_returning(program, Some(&invoke.returning)),
            (Returning::Nothing, None) => Ok(()),
        }
    }

    /// [MF] Calls a method of an object with its parameters where they are.
    fn enter_method(&mut self, id: usize, object: usize, invoke: &'a Invoke, parameters: Vec<Option<Range<usize>>>, copies: Vec<Range<usize>>) -> Result1<BlockId> {
        let programs = self.programs;
        let program = &programs[id];
        let Unit::Method(m) = &program.unit else { unreachable!("it is a method") };
        self.load_once(self.class_of_method(id))?;
        let is_called_again = self.is_called_again(id)?;
        let base = self.load(id)?;
        let local = if is_called_again { self.activation(id) } else { base };
        let class = self.objects[object].class.expect("objects of Micro Focus have a class");
        let selfclass = match &m.selfclass {
            Some(place) => Some((place, self.class_object(class)?)),
            None => None,
        };
        for (place, o) in m.myself.iter().map(|p| (p, object)).chain(selfclass) {
            let at = if program.is_local(place.address) { local } else { base };
            self.put_object(at + place.address..at + place.address + place.size, Some(o));
        }
        let frame = Frame {
            program: id,
            base,
            parameters,
            returning: Some(&invoke.returning),
            performs: Vec::new(),
            then: invoke.then,
            declarative: None,
            copies,
            object: Some(object),
            local,
            saved: Vec::new(),
            again: None,
        };
        self.callers.push(std::mem::replace(&mut self.current, frame));
        self.tell_addresses()?;
        Ok(program.entry)
    }

    /// [MF] A method of Behavior or Base. Only those whose pages in the class library reference
    /// tell all they do are executed.
    fn of_library(&mut self, method: &str, object: usize, invoke: &'a Invoke, arguments: &'a [Argument]) -> Result1<BlockId> {
        let is_class = self.objects[object].is_class;
        let class = self.objects[object].class.expect("objects of Micro Focus have a class");
        let no_arguments = |m: &str| match arguments.is_empty() {
            true => Ok(()),
            false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
        };
        match method {
            // An instance with the data of each OBJECT paragraph of its hierarchy as at first
            // (11.6.3).
            "new" => {
                no_arguments(method)?;
                let made = self.new_object(Some(class))?;
                self.give_object(method, invoke, Some(made))?;
            }
            // "Destroys the object to which this message is sent. The result is always set to
            // null" (clbase0u).
            "finalize" if !is_class => {
                no_arguments(method)?;
                self.objects[object].is_gone = true;
                self.give_object(method, invoke, None)?;
            }
            // "Return the class of the receiver" (clbase05).
            "class" if !is_class => {
                no_arguments(method)?;
                let made = self.class_object(class)?;
                self.give_object(method, invoke, Some(made))?;
            }
            // "Return a shallow copy of the receiver" (clbase03, clbase0d): object references in
            // it refer to the same objects.
            "copy" | "basicCopy" if !is_class => {
                no_arguments(method)?;
                let mut data = Vec::new();
                for &(unit, at) in &self.objects[object].data.clone() {
                    let size = self.programs[unit].memory.len();
                    let base = self.memory.len();
                    self.memory.extend_from_within(at..at + size);
                    data.push((unit, base));
                }
                self.objects.push(Instance { class: Some(class), data, is_class: false, is_gone: false, library: None });
                let made = self.objects.len() - 1;
                self.give_object(method, invoke, Some(made))?;
            }
            // "The default behavior for this method is to determine whether they are identical"
            // (clbase0t): "The default "equal" method in Base simply compares the object references
            // of the two objects" (17.2.1 of "OO Programming with Object COBOL").
            "equal" => {
                let [other] = arguments else { return wrong(format!("the method {method:?} has one parameter")) };
                if !matches!(&*other.place.kind, Kind::Object) {
                    return wrong(format!("the method {method:?} compares with an object, but {} is not an object reference", other.place.name));
                }
                let is_same = self.object_in(&other.place)? == Some(object);
                self.give_boolean(method, invoke, is_same, "PIC 99 COMP-5")?;
            }
            // "Return true is this object is a class otherwise return false", in PIC 9 COMP-5 of
            // Behavior (clbeha0d) and PIC 99 COMP-5 of Base (clbase10).
            "isClass" => {
                no_arguments(method)?;
                self.give_boolean(method, invoke, is_class, if is_class { "PIC 9 COMP-5" } else { "PIC 99 COMP-5" })?;
            }
            // "Empty initialization method for classes" (clbeha0c).
            "initializeClass" if is_class => {
                no_arguments(method)?;
                if let Returning::Item(to) = &invoke.returning {
                    return wrong(format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", to.name));
                }
            }
            // "The default "hash" mechanism in base returns the object reference to the object"
            // (17.3), in PIC S9(9) COMP-5 (clbase0x). Object references are numbers of their own
            // here, so the values are not those of Micro Focus.
            "hash" => {
                no_arguments(method)?;
                self.give_integer(method, invoke, object as i32 + 1)?;
            }
            // "Return true if this class responds to the message lnkMessage" (clbeha0m), whose
            // name a CharacterArray has: a method of the class object, of its class or one it
            // inherits from, or of Behavior, which "is a subclass of Base" (11.3.1). The name
            // has no case and no spaces at its end, as that of INVOKE.
            "respondsTo" if is_class => {
                let [message] = arguments else { return wrong(format!("the method {method:?} has one parameter")) };
                let characters = self.characters_of(method, message)?;
                let asked = String::from_utf8_lossy(&characters).trim_end_matches(' ').to_string();
                let classes = self.hierarchy(class)?;
                let is_library = |all: &[&str]| all.iter().any(|m| m.eq_ignore_ascii_case(&asked));
                let responds = self.method_by_name(&classes, true, &asked)?.is_some() || is_library(OF_BEHAVIOR) || is_library(OF_BASE);
                self.give_boolean(method, invoke, responds, "PIC 99 COMP-5")?;
            }
            // "Return an instance of the receiver" (clbeha05 of the copy of Server Express 4.0
            // SP2), as "new" of Behavior.
            "basicnew" => {
                no_arguments(method)?;
                let made = self.new_object(Some(class))?;
                self.give_object(method, invoke, Some(made))?;
            }
            // "Return the name of this class" (clbeha0i of the copy of Server Express 4.0 SP2), as
            // a CharacterArray, as "className" of Base.
            "Name" => {
                no_arguments(method)?;
                let name = self.name_for_people(method, class)?;
                let made = self.new_characters(name.into_bytes());
                self.give_object(method, invoke, Some(made))?;
            }
            // "Return the classname of this instance" (clbase06), as a CharacterArray.
            "className" if !is_class => {
                no_arguments(method)?;
                let name = self.name_for_people(method, class)?;
                let made = self.new_characters(name.into_bytes());
                self.give_object(method, invoke, Some(made))?;
            }
            // "Return a string which contains the description of this object" (clbase0j), which
            // is "an instance of the class checkaccount" for an object of CheckAccount (17.4.1).
            "description" if !is_class => {
                no_arguments(method)?;
                let name = self.name_for_people(method, class)?;
                let made = self.new_characters(format!("an instance of the class {name}").into_bytes());
                self.give_object(method, invoke, Some(made))?;
            }
            // "The default "display" method in Base displays a description of the object"
            // (17.4.1), without ending the line, as "display" of a collection displays all its
            // elements "between parentheses" by sending each one "display", and the tutorial of
            // collections has `display " "` after "display" of a CharacterArray (7.1).
            "display" if !is_class => {
                no_arguments(method)?;
                if let Returning::Item(to) = &invoke.returning {
                    return wrong(format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", to.name));
                }
                let name = self.name_for_people(method, class)?;
                self.write_out(format!("an instance of the class {name}").as_bytes())?;
            }
            // "Report an error for this instance using ErrNumber, and a collection of text
            // strings" (clbase1n), and "raiseException", which "is implemented in the Base
            // class" (20.2.2 of "OO Programming with Object COBOL").
            "raiseException" | "raiseExceptionWithTextCollection" => return self.raise_exception(method, object, invoke, arguments),
            _ => {
                let of = if OF_BEHAVIOR.contains(&method) && is_class { "Behavior" } else { "Base" };
                let why = match method {
                    "className" | "display" => ", for a class object, as the class library reference does not tell what it gives",
                    "description" => ", as the class library reference does not tell what it gives for a class object",
                    "implements" => ", as the class library reference does not tell whether the methods which an instance inherits count",
                    _ => "",
                };
                return wrong(format!("not supported: the method {method:?} of {of} of the class library{why}"));
            }
        }
        Ok(invoke.then)
    }

    /// [MF] What a method of the class library gives back for true or false: 1 or 0 in PIC X
    /// COMP-5 (17.2.1, 17.6 of "OO Programming with Object COBOL"), in an unsigned binary item of one byte.
    fn give_boolean(&mut self, method: &str, invoke: &Invoke, value: bool, picture: &str) -> Result1<()> {
        let is_binary = |n: &cobaltite_runtime::Number| {
            n.scale == 0 && !n.signed && matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Wrapped { .. })
        };
        match &invoke.returning {
            Returning::Item(to) if to.size == 1 && matches!(&*to.kind, Kind::Number(n) if is_binary(n)) => {
                let range = self.range(to)?;
                self.memory[range].copy_from_slice(&[value as u8]);
                Ok(())
            }
            Returning::Item(to) => wrong(format!("the method {method:?} gives back {picture}, but {} is not described so", to.name)),
            Returning::Nothing => wrong(format!("the method {method:?} gives back {picture}, but INVOKE has no RETURNING")),
        }
    }

    /// [MF] What a method of the class library gives back, an object or null, into the object
    /// reference after RETURNING.
    fn give_object(&mut self, method: &str, invoke: &Invoke, object: Option<usize>) -> Result1<()> {
        match &invoke.returning {
            Returning::Item(to) if matches!(&*to.kind, Kind::Object) => {
                let range = self.range(to)?;
                self.put_object(range, object);
                Ok(())
            }
            Returning::Item(to) => wrong(format!("the method {method:?} gives back an object reference, but {} is not one", to.name)),
            Returning::Nothing => wrong(format!("the method {method:?} gives back an object reference, but INVOKE has no RETURNING")),
        }
    }
}

/// [MF] The methods of the NilObject (clnill02 of the class library reference of Server Express
/// 2.0 and 4.0 SP2), whose pages are in the copy of 4.0 SP2 of Rocket Software
/// (amc.rocketsoftware.co.jp/manuals/SE40SP2).
const OF_NIL: &[&str] = &["asParameter", "copy", "deepCopy", "display", "equal", "finalize", "getAddress", "new", "shallowCopy", "storingObjects"];

impl<'a> Machine<'a> {
    /// [MF] A message to a null object reference, which "is always taken to refer to the
    /// NilObject" (10.6.1 of "OO Programming with Object COBOL").
    fn to_nil(&mut self, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let method = OF_NIL.iter().find(|m| m.eq_ignore_ascii_case(name)).copied();
        let no_arguments = |m: &str| match arguments.is_empty() {
            true => Ok(()),
            false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
        };
        match method {
            // "Return true if anObject is equal to NULL" (clnill06).
            Some("equal") => {
                let [other] = arguments else { return wrong("the method \"equal\" has one parameter".into()) };
                if !matches!(&*other.place.kind, Kind::Object) {
                    return wrong(format!("the method \"equal\" compares with an object, but {} is not an object reference", other.place.name));
                }
                let is_null = self.object_in(&other.place)?.is_none();
                self.give_boolean("equal", invoke, is_null, "PIC 99 COMP-5")?;
            }
            // "Return NULL" (clnill03, clnill04, clnill0a); "Cannot finalize this class. Return
            // Null" (clnill07).
            Some(m @ ("shallowCopy" | "copy" | "deepCopy" | "finalize")) => {
                no_arguments(m)?;
                self.give_object(m, invoke, None)?;
            }
            // "Return NULL" in PIC 9(9) COMP-5 (clnill01).
            Some("asParameter") => {
                no_arguments("asParameter")?;
                match &invoke.returning {
                    Returning::Item(to) if to.size == 4 && matches!(&*to.kind, Kind::Number(n) if n.scale == 0 && is_little(n).is_some()) => {
                        let range = self.range(to)?;
                        self.memory[range].fill(0);
                    }
                    Returning::Item(to) => return wrong(format!("the method \"asParameter\" gives back PIC 9(9) COMP-5, but {} is not described so", to.name)),
                    Returning::Nothing => return wrong("the method \"asParameter\" gives back PIC 9(9) COMP-5, but INVOKE has no RETURNING".into()),
                }
            }
            // "Return NULL" in a POINTER (clnill08).
            Some("getAddress") => {
                no_arguments("getAddress")?;
                match &invoke.returning {
                    Returning::Item(to) if matches!(&*to.kind, Kind::Pointer(_)) => self.put_address(to, 0)?,
                    Returning::Item(to) => return wrong(format!("the method \"getAddress\" gives back a POINTER, but {} is not one", to.name)),
                    Returning::Nothing => return wrong("the method \"getAddress\" gives back a POINTER, but INVOKE has no RETURNING".into()),
                }
            }
            // "Display "nil" on the screen" (clnill05), without ending the line, as "display" of
            // Base does.
            Some("display") => {
                no_arguments("display")?;
                if let Returning::Item(to) = &invoke.returning {
                    return wrong(format!("the method \"display\" gives nothing back, but INVOKE has {} after RETURNING", to.name));
                }
                self.write_out(b"nil")?;
            }
            // "Raise an exception as there can be no instances of NULL" (clnill09).
            Some("new") => return raised("\"new\" of the NilObject, as \"there can be no instances of NULL\" (clnill09)".into()),
            Some("storingObjects") => {
                return wrong("not supported: \"storingObjects\" of the NilObject, as its page (clnill0b) does not tell what it gives back".into());
            }
            Some(_) => unreachable!("all methods of the NilObject are above"),
            // What the NilObject has of Behavior and Base, the reference does not tell.
            None if OF_BASE.iter().chain(OF_BEHAVIOR).any(|m| m.eq_ignore_ascii_case(name)) => {
                return wrong(format!("not supported: {name:?} to the NilObject, which a null object reference refers to, as the class library reference does not tell what it does with methods of Base and Behavior"));
            }
            // "Should you accidentally send a message to the NilObject it will raise a
            // "doesNotUnderstand" exception" (10.6.1).
            None => return wrong(format!("the NilObject, which a null object reference refers to, does not understand {name:?}, so Base stops the run")),
        }
        Ok(invoke.then)
    }
}

/// [MF] The file of CharacterArray in the class library: "CharacterArray is class "chararry""
/// (clchar00 of the class library reference of Server Express 2.0).
const CHARACTER_ARRAY: &str = "chararry";
/// [MF] The file of ByteArray: "ByteArray is class "bytearry"" (clbyar00).
const BYTE_ARRAY: &str = "bytearry";

/// [MF] Which of the two classes of strings of the class library an object is: CharacterArray,
/// or ByteArray, which "stores strings as objects" (clbyar00). Both are subclasses of Array and
/// have pages which say the same of most methods; where they do not, see the method.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Text {
    CharacterArray,
    ByteArray,
}

impl Text {
    fn name(self) -> &'static str {
        match self {
            Text::CharacterArray => "CharacterArray",
            Text::ByteArray => "ByteArray",
        }
    }

    fn file(self) -> &'static str {
        match self {
            Text::CharacterArray => CHARACTER_ARRAY,
            Text::ByteArray => BYTE_ARRAY,
        }
    }

    /// The name with "a": "a CharacterArray", "a ByteArray".
    fn a(self) -> String {
        format!("a {}", self.name())
    }
}

/// [MF] Characters folded to lower or upper case (clchar06, clchar0a, clbyar06, clbyar0a):
/// those of ASCII; what folding does to others, the pages do not tell.
fn folded(text: &[u8], upper: bool, method: &str, which: &str) -> Result<Vec<u8>, String> {
    if let Some(b) = text.iter().find(|b| !b.is_ascii()) {
        return Err(format!("not supported: {method:?} of {which} with the byte x\"{b:02X}\", which is not of ASCII, as the class library reference does not tell how it is folded"));
    }
    Ok(if upper { text.to_ascii_uppercase() } else { text.to_ascii_lowercase() })
}

/// [MF] "converting this instance from an external filename to an internal one. This means
/// stripping any enclosing quotes from the value" (clchar05, clbyar05): a quote or an apostrophe
/// at both ends. One at a single end, the page does not tell what becomes of.
fn internal_filename(text: &[u8], which: &str) -> Result<Vec<u8>, String> {
    let is_quote = |b: Option<&u8>| matches!(b, Some(b'"' | b'\''));
    match (text.first(), text.last()) {
        (Some(f), Some(l)) if text.len() >= 2 && is_quote(Some(f)) && f == l => Ok(text[1..text.len() - 1].to_vec()),
        (f, l) if is_quote(f) || is_quote(l) => Err(format!(
            "not supported: \"asInternalFilename\" of {which} which has a quote at one end only, or different ones at its ends, as the class library reference does not tell what it does then"
        )),
        _ => Ok(text.to_vec()),
    }
}

/// [MF] "this instance divided into substrings by white space", which is "any character with
/// ASCII value <= 32" (clchar1b, clbyar1a).
fn sub_strings(text: &[u8]) -> Vec<Vec<u8>> {
    text.split(|&b| b <= b' ').filter(|s| !s.is_empty()).map(<[u8]>::to_vec).collect()
}

/// [MF] "Each new instance represents a separate line of this instance. Lines are assumed to be
/// delimeted by the linefeed character" (clchar09, clbyar09). Whether there is a line after a
/// linefeed at the end, or one in an empty string, the pages do not tell.
fn lines(text: &[u8], which: &str) -> Result<Vec<Vec<u8>>, String> {
    if text.is_empty() || text.ends_with(b"\n") {
        return Err(format!("not supported: \"asSeparateLines\" of {which} which is empty or ends with a linefeed, as the class library reference does not tell whether a line comes after it"));
    }
    Ok(text.split(|&b| b == b'\n').map(<[u8]>::to_vec).collect())
}

/// [MF] "Assumes contents of this instance are numbers and returns as a PIC S9(9) COMP-5"
/// (clchar02, clbyar02): of digits only, as what it does with others, the pages do not tell.
fn digits_value(text: &[u8], which: &str) -> Result<i32, String> {
    let refused = || format!("not supported: \"asCOMP5\" of {which} which is not only digits of a number up to 999999999, as the class library reference does not tell what it does then");
    if text.is_empty() || text.len() > 9 || !text.iter().all(u8::is_ascii_digit) {
        return Err(refused());
    }
    std::str::from_utf8(text).ok().and_then(|s| s.parse().ok()).ok_or_else(refused)
}

/// [MF] Where "the first occurrence of the contents of lnkSearch..." is, from a position on, as
/// an index from 1, or 0 (clchar13, clbyar12).
fn index_of(text: &[u8], search: &[u8], start: usize) -> usize {
    text[start - 1..].windows(search.len()).position(|w| w == search).map_or(0, |i| i + start)
}

impl<'a> Machine<'a> {
    /// [MF] A message to the class CharacterArray or ByteArray: only those which make one with
    /// characters which the program gives are executed; "new" and "withLength" make one whose
    /// "contents are undefined" (clchar14, clchar1e, clbyar1d, and clbyar13 of the copy of
    /// Server Express 4.0 SP2, which has the pages of ByteArray which those of 2.0 and 1.0 lack).
    fn to_texts(&mut self, text: Text, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        let characters = if is("withValue") {
            // "Returns an instance of CharacterArray with the value of null-terminated string
            // lnkString" (clchar1g; clbyar1f of Server Express 4.0 SP2 says the same of ByteArray).
            let [value] = arguments else { return wrong("the method \"withValue\" has one parameter".into()) };
            let bytes = self.item_bytes(&value.place)?;
            let Some(end) = bytes.iter().position(|&b| b == 0) else {
                return wrong(format!("the method \"withValue\" takes a string which ends with a null, but {} has none", value.place.name));
            };
            bytes[..end].to_vec()
        } else if is("withSpaceOrNullTerminator") {
            // "with the value of null or space-terminated string lnkString" (clchar1i; clbyar1h of
            // Server Express 4.0 SP2).
            let [value] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
            let bytes = self.item_bytes(&value.place)?;
            let Some(end) = bytes.iter().position(|&b| b == 0 || b == b' ') else {
                return wrong(format!("the method {name:?} takes a string which ends with a null or a space, but {} has none", value.place.name));
            };
            bytes[..end].to_vec()
        } else if is("withLengthValue") || is("withByteLengthValue") {
            // "Returns a new CharacterArray instance of length lnkSize and value lnkValue.
            // Although lnkValue here is specified as PIC X, you can pass in a string of any
            // length. Specify lnkSize in bytes" (clchar1f), which the pages of
            // "withByteLengthValue" say too (clchar1h, clbyar1e, clbyar1g).
            let [size, value] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
            let size = self.size_in(name, &size.place)?;
            let bytes = self.item_bytes(&value.place)?;
            if size > bytes.len() {
                return wrong(format!("not supported: {name:?} with {size} bytes of {}, which has {}: what is after it is not read", value.place.name, bytes.len()));
            }
            bytes[..size].to_vec()
        } else if is("fromBuffer") {
            // "The length of the data is calculated by searching backwards from the end of the
            // buffer and finding the last non-space and non-null character. Specify the buffer
            // size in bytes in lnkSize" (clchar0n; clbyar0m of Server Express 4.0 SP2).
            let [size, value] = arguments else { return wrong("the method \"fromBuffer\" has two parameters".into()) };
            let size = self.size_in("fromBuffer", &size.place)?;
            let bytes = self.item_bytes(&value.place)?;
            if size > bytes.len() {
                return wrong(format!("not supported: \"fromBuffer\" with {size} bytes of {}, which has {}: what is after it is not read", value.place.name, bytes.len()));
            }
            let end = bytes[..size].iter().rposition(|&b| b != b' ' && b != 0).map_or(0, |i| i + 1);
            bytes[..end].to_vec()
        } else if is("withAll") {
            // "Returns a new instance with the same size and value as CharacterArray instance
            // lnkObject" (clchar1d; clbyar1c of Server Express 1.0).
            let [other] = arguments else { return wrong("the method \"withAll\" has one parameter".into()) };
            self.string_of("withAll", text, other)?
        } else if is("ofReferences") {
            // "Raises an exception as "ofReferences" is not a valid message for CharacterArray"
            // (clchar15, clbyar14).
            return raised(format!("\"ofReferences\" is not a valid message for {}", text.name()));
        } else if is("withSpaceTerminator") {
            return wrong(format!(
                "not supported: \"withSpaceTerminator\" of {}, whose name tells of a space at the end, but whose page tells of a null-terminated string (clchar1j, clbyar1i)",
                text.name()
            ));
        } else {
            return wrong(format!("not supported: the method {name:?} of the class {} of the class library", text.name()));
        };
        let made = self.new_text(characters, text);
        self.give_object(name, invoke, Some(made))?;
        Ok(invoke.then)
    }

    /// [MF] A size of the class library, PIC S9(9) COMP-5, which the method reads from the
    /// argument as it is there.
    fn size_in(&self, method: &str, place: &Place) -> Result1<usize> {
        let is_it = place.size == 4 && matches!(&*place.kind, Kind::Number(n) if n.scale == 0 && is_little(n) == Some(true));
        if !is_it {
            return wrong(format!("the method {method:?} takes a size in PIC S9(9) COMP-5, but {} is not described so", place.name));
        }
        let size = self.integer(place)?;
        usize::try_from(size).map_err(|_| Problem::Text(format!("the method {method:?} takes a size, but {} is {size}", place.name)))
    }

    /// [MF] What a method of the class library gives back in PIC S9(9) COMP-5.
    fn give_integer(&mut self, method: &str, invoke: &Invoke, value: i32) -> Result1<()> {
        match &invoke.returning {
            Returning::Item(to) if to.size == 4 && matches!(&*to.kind, Kind::Number(n) if n.scale == 0 && n.signed && matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Wrapped { .. })) => {
                let is_little = matches!(&*to.kind, Kind::Number(n) if is_little(n) == Some(true));
                let range = self.range(to)?;
                self.memory[range].copy_from_slice(&if is_little { value.to_le_bytes() } else { value.to_be_bytes() });
                Ok(())
            }
            Returning::Item(to) => wrong(format!("the method {method:?} gives back PIC S9(9) COMP-5, but {} is not described so", to.name)),
            Returning::Nothing => wrong(format!("the method {method:?} gives back PIC S9(9) COMP-5, but INVOKE has no RETURNING")),
        }
    }

    /// [MF] The bytes of a data item which a method of the class library reads.
    fn item_bytes(&self, place: &Place) -> Result1<Vec<u8>> {
        Ok(self.memory[self.range(place)?].to_vec())
    }

    /// [MF] Characters which a method of the class library puts at the start of the data item
    /// after RETURNING, which has to be long enough for them.
    fn give_bytes(&mut self, method: &str, invoke: &Invoke, bytes: &[u8]) -> Result1<()> {
        let Returning::Item(to) = &invoke.returning else { return wrong(format!("the method {method:?} gives back the characters, but INVOKE has no RETURNING")) };
        let range = self.range(to)?;
        if range.len() < bytes.len() {
            return wrong(format!("{method:?} puts {} characters into {}, which has {}, so it would write over what is after it", bytes.len(), to.name, range.len()));
        }
        self.memory[range.start..range.start + bytes.len()].copy_from_slice(bytes);
        Ok(())
    }

    /// [MF] The characters of the CharacterArray which an argument refers to.
    fn characters_of(&self, method: &str, argument: &Argument) -> Result1<Vec<u8>> {
        self.string_of(method, Text::CharacterArray, argument)
    }

    /// [MF] The characters of the CharacterArray or ByteArray which an argument refers to, of the
    /// same class as the one which gets the message: what a method does with one of the other,
    /// the pages do not tell, but of COBOLPicX for "concat" (clchar0f, clbyar0e), which is not
    /// executed.
    fn string_of(&self, method: &str, text: Text, argument: &Argument) -> Result1<Vec<u8>> {
        if !matches!(&*argument.place.kind, Kind::Object) {
            return wrong(format!("the method {method:?} takes {}, but {} is not an object reference", text.a(), argument.place.name));
        }
        match self.object_in(&argument.place)?.map(|o| &self.objects[o]) {
            Some(Instance { library: Some(Library::Characters(c, t)), is_gone: false, .. }) if *t == text => Ok(c.clone()),
            _ => wrong(format!("not supported: {method:?} with {}, which does not refer to {}", argument.place.name, text.a())),
        }
    }

    /// [MF] A message to a CharacterArray or ByteArray. Of its methods and those it inherits
    /// (clchar00, clbyar00), only these are executed. Comparing by order ("compareTo",
    /// "greaterThan", "lessThan" and the others) is not, as no page tells how it orders
    /// characters, nor are "hash" and "description", whose values no page tells.
    fn to_character_array(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let Some(Library::Characters(characters, text)) = self.objects[object].library.clone() else { unreachable!("it is a CharacterArray or ByteArray") };
        let which = text.a();
        let no_arguments = |m: &str| match arguments.is_empty() {
            true => Ok(()),
            false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
        };
        let nothing_back = |m: &str| match &invoke.returning {
            Returning::Item(to) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {} after RETURNING", to.name)),
            Returning::Nothing => Ok(()),
        };
        let one = |m: &str| match arguments {
            [a] => Ok(a),
            _ => wrong(format!("the method {m:?} has one parameter")),
        };
        // An index from 1 to the size, or else the exception of "atPut" (clchar0b, clbyar0b) or
        // of "at" (clarry01).
        let at = |this: &Self, m: &str, a: &Argument| -> Result1<usize> {
            let i = this.index_in(m, &a.place)?;
            match usize::try_from(i) {
                Ok(i) if (1..=characters.len()).contains(&i) => Ok(i - 1),
                _ => raised(format!("{} is {i}, which is outside the bounds of {which}, 1 to {}, for {m:?}", a.place.name, characters.len())),
            }
        };
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        // A new one of the same class with these characters.
        let mut made: Option<Vec<u8>> = None;
        if is("display") {
            // "Display the value of this instance" (clchar0k, clbyar0j).
            no_arguments("display")?;
            nothing_back("display")?;
            self.write_out(&characters)?;
        } else if is("equal") || is("equalsIgnoreCase") {
            // "Returns true (1) if anotherstring is equal to this instance else returns false
            // (0)" (clchar0l, clbyar0k); "ignoring case of characters" (clchar0m, clbyar0l). For
            // strings of other lengths see `same_characters`.
            let other = one(name)?;
            let others = self.string_of(name, text, other)?;
            let is_equal = if is("equal") {
                self.same_characters(name, &characters, &others)?
            } else {
                let x = folded(&characters, false, name, &which).map_err(Problem::Text)?;
                let y = folded(&others, false, name, &which).map_err(Problem::Text)?;
                self.same_characters(name, &x, &y)?
            };
            self.give_boolean(name, invoke, is_equal, "PIC 99 COMP-5")?;
        } else if is("getValue") {
            // "Returns the value of this instance into buffer lnkString", which has to be "long
            // enough to hold the value of this instance" (clchar0p, clbyar0o).
            no_arguments("getValue")?;
            self.give_bytes("getValue", invoke, &characters)?;
        } else if is("getValueZ") || is("asParameter") {
            // "Returns the value of this string as a null-terminated string", with "one extra
            // byte for the null byte" (clchar0r, clchar07, clbyar0q, clbyar07).
            no_arguments(name)?;
            let mut z = characters.clone();
            z.push(0);
            self.give_bytes(name, invoke, &z)?;
        } else if is("getValueWithSize") {
            // "Returns the first lnksize bytes of this instance into buffer lnkString"
            // (clchar0q, clbyar0p).
            let size = one(name)?;
            let size = self.size_in(name, &size.place)?;
            if size > characters.len() {
                return wrong(format!("not supported: \"getValueWithSize\" of {size} bytes of {which} of {}, as the class library reference does not tell what it gives after them", characters.len()));
            }
            self.give_bytes(name, invoke, &characters[..size])?;
        } else if is("setValue") {
            // "Set the value of this instance to lnkString. This method reads the same number
            // of bytes from lnkstring as the current size of this CharacterArray instance"
            // (clchar19, clbyar18).
            let value = one("setValue")?;
            let bytes = self.item_bytes(&value.place)?;
            if bytes.len() < characters.len() {
                return wrong(format!("not supported: \"setValue\" reads {} characters from {}, which has {}: what is after it is not read", characters.len(), value.place.name, bytes.len()));
            }
            self.objects[object].library = Some(Library::Characters(bytes[..characters.len()].to_vec(), text));
        } else if is("moveValue") || is("resetValue") {
            // "Move the contents of lnkString to this instance. If lnkString is longer than this
            // string, the contents are truncated. If it is shorter, then the remaining space in
            // this instance is space filled" (clchar12, clbyar11); "Reset the contents of this
            // instance so it has the same contents as lnkString. This method also resets the
            // size of this instance" (clchar18, clbyar17).
            let other = one(name)?;
            nothing_back(name)?;
            let mut others = self.string_of(name, text, other)?;
            if is("moveValue") {
                others.resize(characters.len(), b' ');
            }
            self.objects[object].library = Some(Library::Characters(others, text));
        } else if is("atPut") {
            // "Stores character aValue at position anIndex. Raises an exception if anindex is
            // outside the bounds of this instance" (clchar0b, clbyar0b).
            let [index, value] = arguments else { return wrong("the method \"atPut\" has two parameters".into()) };
            nothing_back("atPut")?;
            let i = at(self, "atPut", index)?;
            let bytes = self.item_bytes(&value.place)?;
            let [b] = bytes[..] else { return wrong(format!("the method \"atPut\" takes a character in PIC X, but {} has {} bytes", value.place.name, bytes.len())) };
            let mut changed = characters.clone();
            changed[i] = b;
            self.objects[object].library = Some(Library::Characters(changed, text));
        } else if is("at") {
            // "Return the element at index position anIndex. Raise an exception if anIndex is
            // outside the bounds of the array" (clarry01): a character.
            let index = one("at")?;
            let i = at(self, "at", index)?;
            if let Returning::Item(to) = &invoke.returning {
                if to.size != 1 {
                    return wrong(format!("not supported: \"at\" of {which} into {}, which has {} bytes, as the class library reference does not tell what it puts after the character", to.name, to.size));
                }
            }
            self.give_bytes("at", invoke, &characters[i..=i])?;
        } else if is("sizeInBytes") || is("size") {
            // "Returns the number of bytes required for this instance" (clchar1a, clbyar19);
            // "Return the number of elements stored within this collection" (clseqn11).
            no_arguments(name)?;
            let size = i32::try_from(characters.len()).map_err(|_| Problem::Text(format!("{which} is too long for {name:?}")))?;
            self.give_integer(name, invoke, size)?;
        } else if is("containsCharacters") {
            // "Returns true if this type of collection contains characters" (clchar0h,
            // clbyar0g).
            no_arguments(name)?;
            self.give_boolean(name, invoke, true, "PIC 99 COMP-5")?;
        } else if is("asCOMP5") {
            no_arguments(name)?;
            let value = digits_value(&characters, &which).map_err(Problem::Text)?;
            self.give_integer(name, invoke, value)?;
        } else if is("indexOfSubCollection") {
            // "Search through this instance starting at position lnkStartCharIndexPosition,
            // looking for the first occurrence of the contents of lnkSearch...", giving its
            // index, or "If unsuccessful, zero" (clchar13, clbyar12).
            let [search, start] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
            let search = self.string_of(name, text, search)?;
            let from = self.index_in(name, &start.place)?;
            let from = match usize::try_from(from) {
                Ok(f) if (1..=characters.len()).contains(&f) && !search.is_empty() => f,
                _ => return wrong(format!("not supported: {name:?} of {which} of {} characters from {from}, or of an empty string, as the class library reference does not tell what it does then", characters.len())),
            };
            let found = i32::try_from(index_of(&characters, &search, from)).map_err(|_| Problem::Text(format!("{which} is too long for {name:?}")))?;
            self.give_integer(name, invoke, found)?;
        } else if is("asCharacterArray") && text == Text::CharacterArray || is("asByteArray") && text == Text::ByteArray {
            // "Return a copy of this object as it is already a character array" (clchar01,
            // clbyar01).
            no_arguments(name)?;
            made = Some(characters.clone());
        } else if is("asLowercase") || is("asUppercase") {
            no_arguments(name)?;
            made = Some(folded(&characters, is("asUppercase"), name, &which).map_err(Problem::Text)?);
        } else if is("asInternalFilename") {
            no_arguments(name)?;
            made = Some(internal_filename(&characters, &which).map_err(Problem::Text)?);
        } else if is("trimBlanks") {
            // "Returns a new instance stripped of all leading and trailing spaces" (clchar1c,
            // clbyar1b).
            no_arguments(name)?;
            let start = characters.iter().position(|&b| b != b' ').unwrap_or(characters.len());
            let end = characters.iter().rposition(|&b| b != b' ').map_or(start, |i| i + 1);
            made = Some(characters[start..end].to_vec());
        } else if is("reverse") {
            // "Return a new collection which is of the same species as this sequenced
            // collection, and with the same contents, but in reverse order" (clseqn0x).
            no_arguments(name)?;
            made = Some(characters.iter().rev().copied().collect());
        } else if is("concat") {
            // "Returns a new CharacterArray instance, with the value of CharacterArray or
            // COBOLPicX instance lnkString concatenated to the value of this instance"
            // (clchar0f, clbyar0e).
            let other = one(name)?;
            let others = self.string_of(name, text, other)?;
            made = Some([&characters[..], &others[..]].concat());
        } else if is("concatZ") {
            // "with the null-terminated string in lnkString concatenated to the value of this
            // instance" (clchar0g, clbyar0f).
            let value = one(name)?;
            let bytes = self.item_bytes(&value.place)?;
            let Some(end) = bytes.iter().position(|&b| b == 0) else {
                return wrong(format!("the method \"concatZ\" takes a string which ends with a null, but {} has none", value.place.name));
            };
            made = Some([&characters[..], &bytes[..end]].concat());
        } else if is("copyFromTo") {
            // "Return a new CharacterArray instance containing the same characters as this
            // instance between indices lnkStartIndex and lnkEndIndex" (clchar0i, clbyar0h).
            let [from, to] = arguments else { return wrong("the method \"copyFromTo\" has two parameters".into()) };
            let (f, t) = (self.index_in(name, &from.place)?, self.index_in(name, &to.place)?);
            let len = i128::try_from(characters.len()).unwrap_or(i128::MAX);
            if !(1 <= f && f <= t && t <= len) {
                return wrong(format!("not supported: \"copyFromTo\" of {which} of {len} characters from {f} to {t}, as the class library reference does not tell what it does then"));
            }
            made = Some(characters[f as usize - 1..t as usize].to_vec());
        } else if is("asArrayOfSubStrings") || is("asSeparateLines") {
            // "Returns an Array instance of CharacterArray instances" (clchar1b, clbyar1a);
            // "Returns an OrderedCollection instance of CharacterArray instances" (clchar09,
            // clbyar09).
            no_arguments(name)?;
            let parts = if is("asArrayOfSubStrings") { sub_strings(&characters) } else { lines(&characters, &which).map_err(Problem::Text)? };
            let elements: Vec<usize> = parts.into_iter().map(|p| self.new_text(p, text)).collect();
            let library = match is("asArrayOfSubStrings") {
                true => Library::Array { elements: elements.into_iter().map(Some).collect(), values: None },
                false => Library::Ordered { capacity: elements.len(), elements, values: None, sorted: None },
            };
            self.objects.push(Instance { class: None, data: Vec::new(), is_class: false, is_gone: false, library: Some(library) });
            let collection = self.objects.len() - 1;
            self.give_object(name, invoke, Some(collection))?;
        } else if is("growTo") {
            // "Causes this instance to become larger or smaller according to the requiredSize
            // parameter" (clchar0u, clbyar0t): what a larger one holds after its characters, the
            // page does not tell, nor what it gives back.
            let size = one(name)?;
            if let Returning::Item(to) = &invoke.returning {
                return wrong(format!("not supported: \"growTo\" with {} after RETURNING, as the class library reference does not tell what it gives back", to.name));
            }
            let size = self.size_in(name, &size.place)?;
            if size > characters.len() {
                return wrong(format!("not supported: \"growTo\" of {which} of {} characters to {size}, as the class library reference does not tell what it holds after them", characters.len()));
            }
            self.objects[object].library = Some(Library::Characters(characters[..size].to_vec(), text));
        } else if is("finalize") {
            // Of Base: "Destroys the object to which this message is sent. The result is always
            // set to null" (clbase0u).
            no_arguments("finalize")?;
            self.objects[object].is_gone = true;
            self.give_object("finalize", invoke, None)?;
        } else if is("isClass") {
            // Of Base (clbase10).
            no_arguments("isClass")?;
            self.give_boolean("isClass", invoke, false, "PIC 99 COMP-5")?;
        } else {
            return wrong(format!("not supported: the method {name:?} of {which} of the class library"));
        }
        if let Some(characters) = made {
            let new = self.new_text(characters, text);
            self.give_object(name, invoke, Some(new))?;
        }
        Ok(invoke.then)
    }
}

impl<'a> Machine<'a> {
    /// [MF] A CharacterArray with these characters.
    fn new_characters(&mut self, characters: Vec<u8>) -> usize {
        self.new_text(characters, Text::CharacterArray)
    }

    /// [MF] A CharacterArray or ByteArray with these characters.
    fn new_text(&mut self, characters: Vec<u8>, text: Text) -> usize {
        self.objects.push(Instance { class: None, data: Vec::new(), is_class: false, is_gone: false, library: Some(Library::Characters(characters, text)) });
        self.objects.len() - 1
    }

    /// [MF] What "display" of the class library writes: on the console, where DISPLAY writes,
    /// without ending the line.
    fn write_out(&mut self, characters: &[u8]) -> Result1<()> {
        let text = statements::written(characters);
        if self.uses_screen() {
            return self.print_on_screen(&text);
        }
        self.out.write_all(&text)?;
        Ok(())
    }

    /// [MF] The name of a class which the class library gives people, as "checkaccount" for
    /// CheckAccount (17.4.1): in lower case, whether it is that of CLASS-ID or the file which
    /// CLASS-CONTROL gives it, which "names the class at run time" (11.2), the manual does not
    /// tell, so only a class whose two names are the same has one.
    fn name_for_people(&self, method: &str, class: usize) -> Result1<String> {
        let Unit::Class { name, word, .. } = &self.programs[class].unit else { unreachable!("it is a class") };
        if word.to_lowercase() != *name {
            return wrong(format!(
                "not supported: {method:?} of an object of {word}, whose file is {name:?}: whether the class library takes the name of CLASS-ID or that of the file, the manual does not tell"
            ));
        }
        Ok(name.clone())
    }
}

/// [MF] The file of Dictionary: "dictionary is class "dictinry"" (cldict00).
const DICTIONARY: &str = "dictinry";
/// [MF] The file of Association: "Association is class "associtn"" (classn00).
const ASSOCIATION: &str = "associtn";
/// [MF] The file of Bag: "Bag is class "bag"" (clbagg00).
const BAG: &str = "bag";
/// [MF] The file of IdentityDictionary: "identitydictionary is class "idictnry"" (clidic00).
const IDENTITY_DICTIONARY: &str = "idictnry";
/// [MF] The file of ValueSet: "ValueSet is class "valueset"" (clvalu00).
const VALUE_SET: &str = "valueset";
/// [MF] The file of IdentitySet: "IdentitySet is class "iset"" (cliset00).
const IDENTITY_SET: &str = "iset";

/// [MF] The file of COBOLComp5: "COBOLComp5 is class "comp5"" (clcmp500).
const COMP5: &str = "comp5";
/// [MF] The file of cobolcompx: "cobolcompx is class "compx"" (clcmpx00).
const COMPX: &str = "compx";
/// [MF] The file of cobolpicx: "cobolpicx is class "picx"" (clpicx00).
const PICX: &str = "picx";
/// [MF] The file of Callback: "Callback is class "callback"" (clcalb00).
const CALLBACK: &str = "callback";
/// [MF] The file of entryCallback: "entryCallback is class "entrycll"" (clentr00).
const ENTRY_CALLBACK: &str = "entrycll";
/// [MF] The file of the ExceptionManager: "Exceptionmanager is class "exptnmgr"" (clexpt00).
const EXCEPTION_MANAGER: &str = "exptnmgr";

/// [MF] An intrinsic class of the library: "The three COBOL data types supported by the Class
/// Library are: PIC X(n), PIC X(n) COMP-X, PIC X(n) COMP-5" (18.1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Intrinsic {
    PicX,
    Comp5,
    CompX,
}

impl Intrinsic {
    fn name(self) -> &'static str {
        match self {
            Intrinsic::PicX => "cobolpicx",
            Intrinsic::Comp5 => "COBOLComp5",
            Intrinsic::CompX => "cobolcompx",
        }
    }

    fn file(self) -> &'static str {
        match self {
            Intrinsic::PicX => PICX,
            Intrinsic::Comp5 => COMP5,
            Intrinsic::CompX => COMPX,
        }
    }
}

/// [MF] An intrinsic class for data of a length, which "the Array knows how much space to
/// allocate for each element" by (7.2): one of the library, which "can store data one byte in
/// length" (COBOLPICX) or "four bytes in length" (the others), or a clone which "newClass"
/// made for another length (18.2.1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Template {
    intrinsic: Intrinsic,
    size: usize,
}

/// [MF] An object of the class library which is not written in COBOL.
#[derive(Clone)]
pub(crate) enum Library {
    /// A CharacterArray or ByteArray, with its characters.
    Characters(Vec<u8>, Text),
    /// The class object of a class of the library, by its file.
    Class(&'static str),
    /// The class object of an intrinsic class or of a clone of one, a template.
    Intrinsic(Template),
    /// A clone of Association, "with templates for the key and data part" or "an object
    /// reference set to null" for a part which is an object (7.3).
    Association { key: Option<Template>, data: Option<Template> },
    /// The data of an element of a collection "ofValues", which "stores intrinsic data
    /// instead of object handles" (7.2), as long as its template.
    Value(Template, Vec<u8>),
    /// A Dictionary or IdentityDictionary "ofValues", whose template is Association, with keys
    /// and data which are objects, or a clone of it: each key, and its data or null; an
    /// IdentityDictionary compares keys by object reference.
    Dictionary { entries: Vec<(usize, Option<usize>)>, identity: bool, keys: Option<Template>, data: Option<Template> },
    /// A Bag, with its elements, as often as each was added, "ofValues" of a template or
    /// "ofReferences".
    Bag { elements: Vec<usize>, values: Option<Template> },
    /// An Array, with an element at each index, or none where "atPut" did not store one.
    Array { elements: Vec<Option<usize>>, values: Option<Template> },
    /// An OrderedCollection, with its elements in order and the capacity it was made with; or a
    /// SortedCollection, with how it sorts them.
    Ordered { elements: Vec<usize>, capacity: usize, values: Option<Template>, sorted: Option<Sorted> },
    /// A ValueSet or IdentitySet, with its elements, the capacity it was made with until
    /// "grow" makes it larger by what the reference does not tell, and whether it compares
    /// elements by object reference, as an IdentitySet does.
    Set { elements: Vec<usize>, capacity: Option<usize>, identity: bool, values: Option<Template> },
    /// A Callback: the object which gets the message, its name, and where the parameters which
    /// "new" got are, whose "addresses ... are stored" (clcalb06).
    Callback { receiver: usize, message: String, parameters: Vec<Range<usize>> },
    /// An entryCallback: the name of the entry-point, and where the parameters which "new" got
    /// are (clentr09).
    EntryCallback { entry: String, parameters: Vec<Range<usize>> },
}

/// [MF] The classes of the class library which are executed, as messages tell them.
const LIBRARY_CLASSES: &str = "CharacterArray, ByteArray, Dictionary, IdentityDictionary, Association, Bag, Array, OrderedCollection, SortedCollection, ValueSet, IdentitySet, COBOLComp5, cobolcompx, cobolpicx, Callback, entryCallback and ExceptionManager";

/// [MF] The class object of a class of the class library, by its file, which is not written in
/// COBOL: "COBOLPICX can store data one byte in length; COBOLCOMP5 and COBOLCOMPX can store data
/// four bytes in length" (18.2.1).
fn library_class(file: &str) -> Option<Library> {
    let intrinsic = |intrinsic, size| Some(Library::Intrinsic(Template { intrinsic, size }));
    match file {
        PICX => intrinsic(Intrinsic::PicX, 1),
        COMP5 => intrinsic(Intrinsic::Comp5, 4),
        COMPX => intrinsic(Intrinsic::CompX, 4),
        _ => [CHARACTER_ARRAY, BYTE_ARRAY, DICTIONARY, IDENTITY_DICTIONARY, ASSOCIATION, BAG, ARRAY, ORDERED, SORTED, VALUE_SET, IDENTITY_SET, CALLBACK, ENTRY_CALLBACK, EXCEPTION_MANAGER].into_iter().find(|f| *f == file).map(Library::Class),
    }
}

impl Library {
    /// The file of its class.
    fn class(&self) -> &'static str {
        match self {
            Library::Characters(_, t) => t.file(),
            Library::Class(c) => c,
            Library::Intrinsic(t) | Library::Value(t, _) => t.intrinsic.file(),
            Library::Association { .. } => ASSOCIATION,
            Library::Dictionary { identity: false, .. } => DICTIONARY,
            Library::Dictionary { identity: true, .. } => IDENTITY_DICTIONARY,
            Library::Set { identity: false, .. } => VALUE_SET,
            Library::Set { identity: true, .. } => IDENTITY_SET,
            Library::Bag { .. } => BAG,
            Library::Array { .. } => ARRAY,
            Library::Ordered { sorted: None, .. } => ORDERED,
            Library::Ordered { sorted: Some(_), .. } => SORTED,
            Library::Callback { .. } => CALLBACK,
            Library::EntryCallback { .. } => ENTRY_CALLBACK,
        }
    }
}

impl<'a> Machine<'a> {
    /// [MF] SET of an object reference to the class object of a class: of one written in COBOL,
    /// or of CharacterArray, ByteArray, Dictionary, IdentityDictionary, Association, Bag, Array,
    /// OrderedCollection, ValueSet or IdentitySet of the class library.
    pub(crate) fn set_class(&mut self, to: &Place, class: &str) -> Result1<()> {
        let object = match self.class(class) {
            Some(c) => self.class_object(c)?,
            None => {
                let Some(library) = library_class(class) else {
                    return wrong(format!("not supported: the class object of {class:?}, which is not a class of this run: of the class library only {LIBRARY_CLASSES} are"));
                };
                let is_it = |o: &Instance| matches!((&o.library, &library), (Some(Library::Class(c)), Library::Class(d)) if c == d) || matches!((&o.library, &library), (Some(Library::Intrinsic(s)), Library::Intrinsic(t)) if s == t && o.is_class);
                match self.objects.iter().position(is_it) {
                    Some(o) => o,
                    None => {
                        self.objects.push(Instance { class: None, data: Vec::new(), is_class: true, is_gone: false, library: Some(library) });
                        self.objects.len() - 1
                    }
                }
            }
        };
        let range = self.range(to)?;
        self.put_object(range, Some(object));
        Ok(())
    }

    /// [MF] A message to a class of the class library, by its name or its class object.
    fn to_library_class(&mut self, class: &str, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        match class {
            CHARACTER_ARRAY => self.to_texts(Text::CharacterArray, invoke, arguments, name),
            BYTE_ARRAY => self.to_texts(Text::ByteArray, invoke, arguments, name),
            DICTIONARY | IDENTITY_DICTIONARY => self.to_dictionaries(class == IDENTITY_DICTIONARY, invoke, arguments, name),
            VALUE_SET | IDENTITY_SET => self.to_sets(class == IDENTITY_SET, invoke, arguments, name),
            BAG => self.to_bags(invoke, arguments, name),
            ARRAY => self.to_sequences(ARRAY, invoke, arguments, name),
            ORDERED => self.to_sequences(ORDERED, invoke, arguments, name),
            SORTED => self.to_sequences(SORTED, invoke, arguments, name),
            ASSOCIATION => self.to_associations(invoke, arguments, name),
            CALLBACK | ENTRY_CALLBACK => self.to_callbacks(class == CALLBACK, invoke, arguments, name),
            EXCEPTION_MANAGER => self.to_exception_manager(invoke, arguments, name),
            _ => match library_class(class) {
                Some(Library::Intrinsic(t)) => self.to_intrinsic_class(t, invoke, arguments, name),
                _ => wrong(format!("there is no class {class:?} in this run: of the class library only Base, Behavior, {LIBRARY_CLASSES} are executed")),
            },
        }
    }

    /// [MF] A message to an object of the class library.
    fn to_library(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        match self.objects[object].library.as_ref().expect("it is one of the class library") {
            Library::Characters(..) => self.to_character_array(object, invoke, arguments, name),
            Library::Class(c) => self.to_library_class(c, invoke, arguments, name),
            Library::Intrinsic(t) => {
                let t = *t;
                self.to_intrinsic_class(t, invoke, arguments, name)
            }
            Library::Association { .. } => wrong(format!(
                "not supported: the method {name:?} of a clone of Association: of it only the class object is executed, as the template of a Dictionary"
            )),
            Library::Value(..) => unreachable!("the elements of collections of values are given back as data"),
            Library::Dictionary { .. } => self.to_dictionary(object, invoke, arguments, name),
            Library::Set { .. } => self.to_set(object, invoke, arguments, name),
            Library::Bag { .. } => self.to_bag(object, invoke, arguments, name),
            Library::Array { .. } => self.to_array(object, invoke, arguments, name),
            Library::Ordered { sorted: Some(_), .. } => self.to_sorted(object, invoke, arguments, name),
            Library::Ordered { sorted: None, .. } => self.to_ordered(object, invoke, arguments, name),
            Library::Callback { .. } | Library::EntryCallback { .. } => self.to_callback(object, invoke, arguments, name),
        }
    }
    /// [MF] A Dictionary: "Send the message "ofValues" to create a dictionary which stores
    /// key/data pairs" (cldict00), with a template which "is either the Association class, or a
    /// clone of the Association class"; "If both the key and data entries in the dictionary are
    /// to be objects you can use the Association class itself as a template" (7.3), and a clone
    /// tells the templates of the parts which are intrinsic data. "ofAssociations", which
    /// stores instances of Association, is not executed. An IdentityDictionary "compares object
    /// references instead of values" (clidic00).
    fn to_dictionaries(&mut self, identity: bool, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let which = if identity { "IdentityDictionary" } else { "Dictionary" };
        if !name.eq_ignore_ascii_case("ofValues") {
            return wrong(format!("not supported: the method {name:?} of the class {which} of the class library"));
        }
        // "Returns a new instance of Dictionary capable of holding a number of associations
        // indicated by lnkSize", which "grows automatically if more elements than this are
        // added" (cldict0u, 7.3).
        let [template, size] = arguments else { return wrong("the method \"ofValues\" has two parameters".into()) };
        let association = match &*template.place.kind {
            Kind::Object => self.object_in(&template.place)?.and_then(|o| self.objects[o].library.clone()),
            _ => None,
        };
        let (keys, data) = match association {
            Some(Library::Class(ASSOCIATION)) => (None, None),
            Some(Library::Association { key, data }) => (key, data),
            _ => return wrong(format!("not supported: \"ofValues\" of {which} with {} as the template: only the class Association and its clones are executed", template.place.name)),
        };
        if identity && keys.is_some() {
            return wrong(format!("not supported: an IdentityDictionary with keys which are intrinsic data, which have no object references to compare, as the class library reference does not tell how it compares them"));
        }
        self.size_in("ofValues", &size.place)?;
        self.objects.push(Instance { class: None, data: Vec::new(), is_class: false, is_gone: false, library: Some(Library::Dictionary { entries: Vec::new(), identity, keys, data }) });
        let made = self.objects.len() - 1;
        self.give_object("ofValues", invoke, Some(made))?;
        Ok(invoke.then)
    }
    /// [MF] The object which an argument of a method of a Dictionary refers to, which has to be
    /// an object reference.
    fn object_of(&self, method: &str, argument: &Argument) -> Result1<Option<usize>> {
        if !matches!(&*argument.place.kind, Kind::Object) {
            return wrong(format!("the method {method:?} of a collection of objects takes an object reference, but {} is not one", argument.place.name));
        }
        self.object_in(&argument.place)
    }

    /// [MF] Whether two objects are equal for a collection, which "sends one object the "equal"
    /// message, passing it the other as a parameter" (7.1): with "equal" of Base, which
    /// "simply compares the object references" (17.2.1), of the NilObject (clnill06) and of
    /// CharacterArray (clchar0l). An "equal" or "hash" which a class has of its own is not
    /// executed from a collection.
    fn are_equal(&self, method: &str, a: Option<usize>, b: Option<usize>) -> Result1<bool> {
        // Intrinsic data of one template, of the same length and type: their bytes, which for
        // binary data of one length are equal exactly when the numbers are.
        let value = |o: Option<usize>| match o.map(|o| &self.objects[o].library) {
            Some(Some(Library::Value(t, bytes))) => Some((*t, bytes)),
            _ => None,
        };
        match (value(a), value(b)) {
            (Some((s, x)), Some((t, y))) if s == t => return Ok(x == y),
            (None, None) => {}
            _ => return wrong(format!("not supported: {method:?} of a collection, which compares intrinsic data with an object or with data of another template")),
        }
        let characters = |o: Option<usize>| match o.map(|o| &self.objects[o].library) {
            Some(Some(Library::Characters(c, t))) => Some((c, *t)),
            _ => None,
        };
        match (characters(a), characters(b)) {
            (Some((x, s)), Some((y, t))) if s == t => return self.same_characters(method, x, y),
            (Some((_, t)), _) | (_, Some((_, t))) => {
                return wrong(format!(
                    "not supported: {method:?} of a collection, which compares {} with an object of another class, as the class library reference does not tell what \"equal\" of {} does then",
                    t.a(),
                    t.name()
                ));
            }
            (None, None) => {}
        }
        // "equal" of a collection compares its elements (clseqn0d), and is not executed from
        // another collection.
        let is_collection = |o: Option<usize>| matches!(o.map(|o| &self.objects[o].library), Some(Some(Library::Dictionary { .. } | Library::Bag { .. } | Library::Array { .. } | Library::Ordered { .. } | Library::Set { .. })));
        if is_collection(a) || is_collection(b) {
            return wrong(format!("not supported: {method:?} of a collection with an element which is a collection, whose \"equal\" is not executed from another collection"));
        }
        for o in [a, b].into_iter().flatten() {
            if let Some(class) = self.objects[o].class {
                let classes = self.hierarchy(class)?;
                let is_class = self.objects[o].is_class;
                for own in ["equal", "hash"] {
                    if self.method_by_name(&classes, is_class, own)?.is_none() {
                        continue;
                    }
                    return wrong(format!("not supported: {method:?} of a collection with an object of {}, which has a method {own:?} of its own: methods written in COBOL are not executed from the class library", self.class_name(class)));
                }
            }
        }
        Ok(a == b)
    }

    /// [MF] "equal" of CharacterArray: "Returns true (1) if anotherstring is equal to this
    /// instance" (clchar0l). Strings of other lengths are equal only if the longer one has
    /// spaces after the shorter one; whether they are then, the page does not tell.
    fn same_characters(&self, method: &str, x: &[u8], y: &[u8]) -> Result1<bool> {
        let (short, long) = if x.len() <= y.len() { (x, y) } else { (y, x) };
        if short.len() == long.len() || !long.starts_with(short) || long[short.len()..].iter().any(|&b| b != b' ') {
            return Ok(x == y);
        }
        wrong(format!("not supported: {method:?} of CharacterArrays of {} and {} characters which differ only by spaces at the end, as the class library reference does not tell whether they are equal", x.len(), y.len()))
    }

    /// [MF] A message to a Dictionary of objects (cldict00). What depends on the order of its
    /// entries, which the reference does not tell, is not executed. An IdentityDictionary
    /// "would only find it if the dictionary contained the same object reference as myKey"
    /// (clidic00).
    fn to_dictionary(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let Some(Library::Dictionary { entries, identity, keys, data }) = self.objects[object].library.clone() else { unreachable!("it is a Dictionary") };
        let which = if identity { "IdentityDictionary" } else { "Dictionary" };
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        let one = |m: &str| match arguments {
            [a] => Ok(a),
            _ => wrong(format!("the method {m:?} has one parameter")),
        };
        let find = |this: &Self, m: &str, key: Option<usize>| -> Result1<Option<usize>> {
            let keys: Vec<usize> = entries.iter().map(|(k, _)| *k).collect();
            first_of(&keys, key, &this.equality(m, identity)).map_err(Problem::Text)
        };
        // "Raise an exception if the dictionary does not contain aKey" (cldict05): without a
        // handler, "The default behavior is to display the exception number with an exception
        // message, then end the program" (20.2.6).
        let missing = |m: &str, key: &Argument| raised(format!("the {which} has no key {} for {m:?}", key.place.name));
        let mut entries = entries.clone();
        if is("atPut") {
            // "Store lnkData at aKey. If this dictionary does not contain aKey then it creates a
            // new entry" (cldict07).
            let [key, value] = arguments else { return wrong("the method \"atPut\" has two parameters".into()) };
            if let Returning::Item(to) = &invoke.returning {
                return wrong(format!("the method \"atPut\" gives nothing back, but INVOKE has {} after RETURNING", to.name));
            }
            let Some(k) = self.part_in("atPut", key, keys)? else { return wrong(format!("not supported: \"atPut\" with {}, which is null, as the key", key.place.name)) };
            let found = find(self, "atPut", Some(k))?;
            if found.is_some() {
                self.forget_probe(k);
            }
            let d = self.part_in("atPut", value, data)?;
            match found {
                Some(i) => entries[i].1 = d,
                None => entries.push((k, d)),
            }
        } else if is("at") || is("atOrNil") {
            // "Returns the data at aKey" (cldict05); "If this dictionary does not contain aKey
            // then NULL is returned" (cldict06).
            let key = one(name)?;
            let k = self.part_in(name, key, keys)?;
            let found = find(self, name, k)?;
            k.map(|k| self.forget_probe(k));
            let value = match found {
                Some(i) => entries[i].1,
                None if is("at") => return missing("at", key),
                None => None,
            };
            self.give_element(name, invoke, value, data)?;
        } else if is("includesKey") {
            // "Return true if this dictionary includes aKey otherwise return false" (cldict0j).
            let key = one(name)?;
            let k = self.part_in(name, key, keys)?;
            let found = find(self, name, k)?.is_some();
            k.map(|k| self.forget_probe(k));
            self.give_boolean("includesKey", invoke, found, "PIC 99 COMP-5")?;
        } else if is("removeKey") {
            // "Remove aKey from this dictionary. Raise an exception if this dictionary does not
            // include aKey" (cldict0z).
            let key = one(name)?;
            let k = self.part_in(name, key, keys)?;
            let found = find(self, name, k)?;
            k.map(|k| self.forget_probe(k));
            match found {
                Some(i) => {
                    entries.remove(i);
                }
                None => return missing("removeKey", key),
            }
        } else if is("includes") || is("occurrencesOf") {
            // "Returns true (1) if this Dictionary contains anElement" (cldict0i); "Return the
            // number of times lnkData occurs within this dictionary" (cldict0q): of the data.
            // Whether an IdentityDictionary compares its data by object reference too, the
            // reference does not tell: it tells so only of its keys (clidic00).
            if identity {
                return wrong(format!("not supported: {name:?} of an IdentityDictionary, as the class library reference does not tell whether it compares the data by value or by object reference"));
            }
            let value = one(name)?;
            let d = self.part_in(name, value, data)?;
            let mut count = 0;
            for (_, e) in &entries {
                if self.are_equal(name, *e, d)? {
                    count += 1;
                }
            }
            d.map(|d| self.forget_probe(d));
            if is("includes") {
                self.give_boolean("includes", invoke, count > 0, "PIC 99 COMP-5")?;
            } else {
                self.give_integer("occurrencesOf", invoke, count)?;
            }
        } else if is("size") {
            // "Return the number of elements stored" (clbagg0d of Bag, which Dictionary
            // inherits through ValueSet).
            if !arguments.is_empty() {
                return wrong("the method \"size\" has no parameters, but INVOKE has USING".into());
            }
            let size = i32::try_from(entries.len()).map_err(|_| Problem::Text(format!("the {which} is too large for \"size\"")))?;
            self.give_integer("size", invoke, size)?;
        } else if is("isEmpty") {
            // "Return true (1) if this collection has nothing stored in it" (clcoll0s).
            if !arguments.is_empty() {
                return wrong("the method \"isEmpty\" has no parameters, but INVOKE has USING".into());
            }
            self.give_boolean("isEmpty", invoke, entries.is_empty(), "PIC 99 COMP-5")?;
        } else if is("finalize") {
            // "Destroys the collection but not the objects stored within the collection"
            // (clcoll0n), giving back NULL as "finalize" of Base.
            if !arguments.is_empty() {
                return wrong("the method \"finalize\" has no parameters, but INVOKE has USING".into());
            }
            self.objects[object].is_gone = true;
            self.give_object("finalize", invoke, None)?;
        } else {
            return wrong(format!("not supported: the method {name:?} of a{} {which} of the class library", if identity { "n" } else { "" }));
        }
        if !self.objects[object].is_gone {
            self.objects[object].library = Some(Library::Dictionary { entries, identity, keys, data });
        }
        Ok(invoke.then)
    }
}

impl<'a> Machine<'a> {
    /// [MF] What a collection is made for: "ofReferences", for objects, or "ofValues", "to store
    /// values rather than objects. The type and length of data to be stored is specified by
    /// lnkTemplate", "a subclass of Intrinsic for the data type, and cloned to the length of
    /// data which you want to store" (clbagg0b, clseqn0t, clvalu0d); and its size.
    fn made_for(&self, which: &str, arguments: &'a [Argument], name: &str) -> Result1<(Option<Template>, usize)> {
        if name.eq_ignore_ascii_case("ofReferences") {
            let [size] = arguments else { return wrong("the method \"ofReferences\" has one parameter".into()) };
            Ok((None, self.size_in("ofReferences", &size.place)?))
        } else if name.eq_ignore_ascii_case("ofValues") {
            let [template, size] = arguments else { return wrong("the method \"ofValues\" has two parameters".into()) };
            let t = self.template_of("ofValues", which, template)?;
            Ok((Some(t), self.size_in("ofValues", &size.place)?))
        } else {
            wrong(format!("not supported: the method {name:?} of the class {which} of the class library"))
        }
    }

    /// [MF] Bag: "Use the "ofReferences" method to create an instance for storing objects"
    /// (clbagg00, clbagg0a), or "ofValues" (clbagg0b).
    fn to_bags(&mut self, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let (values, _) = self.made_for("Bag", arguments, name)?;
        self.objects.push(Instance { class: None, data: Vec::new(), is_class: false, is_gone: false, library: Some(Library::Bag { elements: Vec::new(), values }) });
        let made = self.objects.len() - 1;
        self.give_object(name, invoke, Some(made))?;
        Ok(invoke.then)
    }
    /// [MF] A message to a Bag of objects, "a collection which stores non-ordered elements"
    /// (clbagg00), which compares them by "equal" as a collection does (7.1). What depends on
    /// the order of its elements is not executed.
    fn to_bag(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let Some(Library::Bag { mut elements, values }) = self.objects[object].library.clone() else { unreachable!("it is a Bag") };
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        let no_arguments = |m: &str| match arguments.is_empty() {
            true => Ok(()),
            false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
        };
        let count = |this: &Self, m: &str, e: usize, all: &[usize]| -> Result1<i32> {
            let mut n = 0;
            for &o in all {
                if this.are_equal(m, Some(o), Some(e))? {
                    n += 1;
                }
            }
            Ok(n)
        };
        if is("add") || is("addwithOccurrences") {
            // "Add anElement to this bag" (clbagg01); "Add anElement lnkOccurs times to this
            // bag" (clbagg02).
            let (e, times) = match arguments {
                [e] if is("add") => (e, 1),
                [e, times] if is("addwithOccurrences") => (e, self.size_in("addwithOccurrences", &times.place)?),
                _ => return wrong(format!("the method {name:?} has {} parameters", if is("add") { "one" } else { "two" })),
            };
            if let Returning::Item(to) = &invoke.returning {
                return wrong(format!("the method {name:?} gives nothing back, but INVOKE has {} after RETURNING", to.name));
            }
            let o = self.element_in(name, "a Bag", e, values)?;
            // Each one is compared with those there, as the bag does to count them.
            count(self, name, o, &elements)?;
            elements.extend(std::iter::repeat(o).take(times));
        } else if is("includes") || is("occurrencesOf") {
            // "Return true if this bag contains anElement" (clbagg07); "Return the number of
            // occurrences of anElement" (clbagg09).
            let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
            let o = self.element_in(name, "a Bag", e, values)?;
            let n = count(self, name, o, &elements)?;
            self.forget_probe(o);
            if is("includes") {
                self.give_boolean("includes", invoke, n > 0, "PIC 99 COMP-5")?;
            } else {
                self.give_integer("occurrencesOf", invoke, n)?;
            }
        } else if is("remove") {
            // "Remove a single occurrence of anElement from this bag" (clbagg0c). What it does
            // without one, the page does not tell.
            let [e] = arguments else { return wrong("the method \"remove\" has one parameter".into()) };
            let o = self.element_in(name, "a Bag", e, values)?;
            let mut found = None;
            for (i, &k) in elements.iter().enumerate() {
                if self.are_equal("remove", Some(k), Some(o))? {
                    found = Some(i);
                    break;
                }
            }
            self.forget_probe(o);
            match found {
                Some(i) => {
                    elements.remove(i);
                }
                None => return wrong(format!("not supported: \"remove\" of a Bag which does not have {}, as the class library reference does not tell what it does then", e.place.name)),
            }
        } else if is("size") {
            // "Return the number of elements stored within this bag" (clbagg0d).
            no_arguments("size")?;
            let size = i32::try_from(elements.len()).map_err(|_| Problem::Text("the Bag is too large for \"size\"".into()))?;
            self.give_integer("size", invoke, size)?;
        } else if is("isEmpty") {
            // "Return true (1) if this collection has nothing stored in it" (clcoll0s).
            no_arguments("isEmpty")?;
            self.give_boolean("isEmpty", invoke, elements.is_empty(), "PIC 99 COMP-5")?;
        } else if is("isIndexed") {
            // "Return true is this object is an indexed instance" (clbagg08), in PIC 9 COMP-5:
            // "non-ordered elements" (clbagg00).
            no_arguments("isIndexed")?;
            self.give_boolean("isIndexed", invoke, false, "PIC 9 COMP-5")?;
        } else if is("finalize") {
            // "Delete this bag" (clbagg06), "but not the objects stored within the collection"
            // (clcoll0n).
            no_arguments("finalize")?;
            self.objects[object].is_gone = true;
            self.give_object("finalize", invoke, None)?;
        } else {
            return wrong(format!("not supported: the method {name:?} of a Bag of the class library"));
        }
        if !self.objects[object].is_gone {
            self.objects[object].library = Some(Library::Bag { elements, values });
        }
        Ok(invoke.then)
    }
}

/// [MF] The file of Array of the class library (clarry00).
const ARRAY: &str = "array";
/// [MF] The file of OrderedCollection of the class library (clordc00).
const ORDERED: &str = "ordrdcll";

/// [MF] What a collection raises, which ends the run, as no exception handler is registered
/// (20.2.6).
fn raised<T>(text: String) -> Result1<T> {
    wrong(format!("{text}, so it raises an exception, which ends the run as no exception handler is registered"))
}

impl<'a> Machine<'a> {
    /// [MF] Array, OrderedCollection and SortedCollection: "Returns a new instance of SequencedCollection capable
    /// of holding lnkSize objects" (clseqn0s), or "lnkSize intrinsics of type defined by the
    /// class lnkTemplate" (clseqn0t).
    fn to_sequences(&mut self, class: &'static str, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let which = match class {
            ARRAY => "Array",
            ORDERED => "OrderedCollection",
            _ => "SortedCollection",
        };
        let (values, size) = self.made_for(which, arguments, name)?;
        // "An instance of Array with space for ten elements", which "you can't exceed ... unless
        // you send it the "grow" message"; the others "grow in size if you add more elements
        // than initially specified" (7.1).
        let library = match class {
            ARRAY => Library::Array { elements: vec![None; size], values },
            ORDERED => Library::Ordered { elements: Vec::new(), capacity: size, values, sorted: None },
            // "A SortedCollection expands to accommodate new elements if you add more than the
            // initially specified size" (clsrtd00).
            _ => Library::Ordered { elements: Vec::new(), capacity: size, values, sorted: Some(Sorted::default()) },
        };
        self.objects.push(Instance { class: None, data: Vec::new(), is_class: false, is_gone: false, library: Some(library) });
        let made = self.objects.len() - 1;
        self.give_object("ofReferences", invoke, Some(made))?;
        Ok(invoke.then)
    }

    /// [MF] An index in PIC S9(9) COMP-5.
    fn index_in(&self, method: &str, place: &Place) -> Result1<i128> {
        let is_it = place.size == 4 && matches!(&*place.kind, Kind::Number(n) if n.scale == 0 && is_little(n) == Some(true));
        if !is_it {
            return wrong(format!("the method {method:?} takes an index in PIC S9(9) COMP-5, but {} is not described so", place.name));
        }
        self.integer(place)
    }

    /// [MF] The element which an argument has for a collection of objects: not null, as what a
    /// collection does with null, the class library reference does not tell.
    fn element_of(&self, method: &str, which: &str, argument: &Argument) -> Result1<usize> {
        match self.object_of(method, argument)? {
            Some(o) => Ok(o),
            None => wrong(format!("not supported: {method:?} of {which} with {}, which is null", argument.place.name)),
        }
    }

    /// [MF] Where the first element equal to this one is, by "equal" (7.1).
    fn position_of(&self, method: &str, all: &[usize], element: usize) -> Result1<Option<usize>> {
        for (i, &k) in all.iter().enumerate() {
            if self.are_equal(method, Some(k), Some(element))? {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }

    /// [MF] How many elements are equal to this one.
    fn count_of(&self, method: &str, all: &[usize], element: usize) -> Result1<i32> {
        let mut n = 0;
        for &k in all {
            if self.are_equal(method, Some(k), Some(element))? {
                n += 1;
            }
        }
        Ok(n)
    }

    /// [MF] A message to an Array of objects, "an indexed collection of objects" whose "indices
    /// ... range in value between 1 and the size of the array" (clarry00). An element which
    /// "atPut" did not store holds what the reference does not tell, so it is not used.
    fn to_array(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let Some(Library::Array { mut elements, values }) = self.objects[object].library.clone() else { unreachable!("it is an Array") };
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        let no_arguments = |m: &str| match arguments.is_empty() {
            true => Ok(()),
            false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
        };
        let at = |this: &Self, m: &str, a: &Argument, elements: &[Option<usize>]| -> Result1<usize> {
            let i = this.index_in(m, &a.place)?;
            match usize::try_from(i) {
                Ok(i) if (1..=elements.len()).contains(&i) => Ok(i - 1),
                _ => raised(format!("{} is {i}, which is outside the bounds of the Array, 1 to {}, for {m:?}", a.place.name, elements.len())),
            }
        };
        let stored = |m: &str, elements: &[Option<usize>]| -> Result1<Vec<usize>> {
            elements.iter().copied().collect::<Option<Vec<_>>>().ok_or_else(|| {
                Problem::Text(format!("not supported: {m:?} of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds"))
            })
        };
        let unstored = |m: &str| wrong::<BlockId>(format!("not supported: {m:?} of an element of an Array which \"atPut\" did not store, as the class library reference does not tell what it holds"));
        if is("atPut") {
            // "Store aValue at position anIndex. Raise an exception if anIndex is outside the
            // bounds of the array" (clarry02).
            let [index, value] = arguments else { return wrong("the method \"atPut\" has two parameters".into()) };
            let i = at(self, "atPut", index, &elements)?;
            elements[i] = Some(self.element_in("atPut", "an Array", value, values)?);
        } else if is("at") || is("first") || is("last") {
            // "Return the element at index position anIndex. Raise an exception if anIndex is
            // outside the bounds of the array" (clarry01); "the first element" (clseqn0g) and
            // "the last element" (clseqn0o), of an Array which has one.
            let i = match arguments {
                [index] if is("at") => at(self, "at", index, &elements)?,
                [] if !is("at") && !elements.is_empty() => if is("first") { 0 } else { elements.len() - 1 },
                [] if !is("at") => return wrong(format!("not supported: {name:?} of an Array of size 0, as the class library reference does not tell what it does then")),
                _ => return wrong(format!("the method {name:?} has {} parameters", if is("at") { "one" } else { "no" })),
            };
            let Some(e) = elements[i] else { return unstored(name) };
            self.give_element(name, invoke, Some(e), values)?;
        } else if is("size") {
            // "Return the number of elements stored within this collection" (clseqn11): the size
            // of the array, once all of them are stored.
            no_arguments("size")?;
            let all = stored("size", &elements)?;
            let size = i32::try_from(all.len()).map_err(|_| Problem::Text("the Array is too large for \"size\"".into()))?;
            self.give_integer("size", invoke, size)?;
        } else if is("includes") || is("occurrencesOf") {
            // "Return the number of elements anElement is equal to" (clseqn0r); "You can use
            // "occurrencesOf" and "includes" on indexed collections as well" (7.1).
            let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
            let all = stored(name, &elements)?;
            let o = self.element_in(name, "an Array", e, values)?;
            let n = self.count_of(name, &all, o)?;
            self.forget_probe(o);
            if is("includes") {
                self.give_boolean("includes", invoke, n > 0, "PIC 99 COMP-5")?;
            } else {
                self.give_integer("occurrencesOf", invoke, n)?;
            }
        } else if is("growTo") {
            // "Cause this Sequenced collection to become larger or smaller according to the
            // requiredSize parameter" (clseqn0k). What it gives back, the page does not tell.
            let [size] = arguments else { return wrong("the method \"growTo\" has one parameter".into()) };
            if let Returning::Item(to) = &invoke.returning {
                return wrong(format!("not supported: \"growTo\" with {} after RETURNING, as the class library reference does not tell what it gives back", to.name));
            }
            let size = self.size_in("growTo", &size.place)?;
            elements.resize(size, None);
        } else if is("add") {
            // "Raise an exception as elements cannot be added to instances of
            // ArrayedCollection" (clarrd01).
            return raised("elements cannot be added to an Array with \"add\"".into());
        } else if is("finalize") {
            // "but not the objects stored within the collection" (clcoll0n).
            no_arguments("finalize")?;
            self.objects[object].is_gone = true;
            self.give_object("finalize", invoke, None)?;
        } else {
            return wrong(format!("not supported: the method {name:?} of an Array of the class library"));
        }
        if !self.objects[object].is_gone {
            self.objects[object].library = Some(Library::Array { elements, values });
        }
        Ok(invoke.then)
    }

    /// [MF] A message to an OrderedCollection of objects, which "manages the storage of
    /// elements in the order in which they were added" and can "grow dynamically" (clordc00):
    /// "you can't use "atPut" until you have added elements" (7.1).
    fn to_ordered(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let Some(Library::Ordered { mut elements, capacity, values, sorted }) = self.objects[object].library.clone() else { unreachable!("it is an OrderedCollection") };
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        let (which, the) = if sorted.is_some() { ("a SortedCollection", "the SortedCollection") } else { ("an OrderedCollection", "the OrderedCollection") };
        let no_arguments = |m: &str| match arguments.is_empty() {
            true => Ok(()),
            false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
        };
        let nothing_back = |m: &str| match &invoke.returning {
            Returning::Item(to) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {} after RETURNING", to.name)),
            Returning::Nothing => Ok(()),
        };
        let at = |this: &Self, m: &str, a: &Argument, len: usize| -> Result1<usize> {
            let i = this.index_in(m, &a.place)?;
            match usize::try_from(i) {
                Ok(i) if (1..=len).contains(&i) => Ok(i - 1),
                _ => raised(format!("{} is {i}, which is out of the bounds of {the}, 1 to {len}, for {m:?}", a.place.name)),
            }
        };
        let number = |this: &Self, m: &str, a: &Argument, len: usize| -> Result1<usize> {
            let n = this.size_in(m, &a.place)?;
            if n > len {
                return raised(format!("{m:?} of {n} elements of {which} which has {len}"));
            }
            Ok(n)
        };
        if is("add") || is("addLast") || is("addFirst") {
            // "Add anElement to this Collection" (cldyar01); "Store anElement at the end"
            // (clordc08) or "at the beginning of this OrderedCollection" (clordc07).
            let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
            nothing_back(name)?;
            let o = self.element_in(name, which, e, values)?;
            if is("addFirst") {
                elements.insert(0, o);
            } else {
                elements.push(o);
            }
        } else if is("addAfterIndex") || is("addBeforeIndex") {
            // "Stores anElement within this OrderedCollection immediately after" or "before the
            // index position anIndex. Raise an exception if the anIndex is out of bounds"
            // (clordc02, clordc06).
            let [e, index] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
            nothing_back(name)?;
            let i = at(self, name, index, elements.len())?;
            let o = self.element_in(name, which, e, values)?;
            elements.insert(if is("addAfterIndex") { i + 1 } else { i }, o);
        } else if is("addAfter") || is("addBefore") {
            // "Store anElement within this OrderedCollection immediately after" or "before the
            // first occurrence of anElement2. Raise an exception if this collection does not
            // contain" it (clordc01, clordc05).
            let [e, e2] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
            nothing_back(name)?;
            let o = self.element_in(name, which, e, values)?;
            let o2 = self.element_in(name, which, e2, values)?;
            let Some(i) = self.position_of(name, &elements, o2)? else {
                return raised(format!("{the} does not contain {} for {name:?}", e2.place.name));
            };
            self.forget_probe(o2);
            elements.insert(if is("addAfter") { i + 1 } else { i }, o);
        } else if is("after") || is("before") {
            // "Return the element which appears after" or "before anElement. Raise an exception
            // if this collection does not contain anElement or if no element occurs" there
            // (cldyar03, cldyar07).
            let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
            let o = self.element_in(name, which, e, values)?;
            let Some(i) = self.position_of(name, &elements, o)? else {
                return raised(format!("{the} does not contain {} for {name:?}", e.place.name));
            };
            self.forget_probe(o);
            let found = if is("after") { elements.get(i + 1) } else { i.checked_sub(1).and_then(|k| elements.get(k)) };
            let Some(&found) = found else {
                return raised(format!("no element of {the} occurs {name} {}", e.place.name));
            };
            self.give_element(name, invoke, Some(found), values)?;
        } else if is("at") || is("atPut") {
            // "Return the element at the index position anIndex"; "Store anElement at position
            // anIndex. Raise an an exception if anIndex is out of bounds" (cldyar04, cldyar06).
            match arguments {
                [index] if is("at") => {
                    let i = at(self, "at", index, elements.len())?;
                    self.give_element("at", invoke, Some(elements[i]), values)?;
                }
                [index, e] if is("atPut") => {
                    nothing_back("atPut")?;
                    let i = at(self, "atPut", index, elements.len())?;
                    elements[i] = self.element_in("atPut", which, e, values)?;
                }
                _ => return wrong(format!("the method {name:?} has {} parameters", if is("at") { "one" } else { "two" })),
            }
        } else if is("first") || is("last") {
            // "Return the first element" (clseqn0g), "the last element" (clseqn0o).
            no_arguments(name)?;
            let found = if is("first") { elements.first() } else { elements.last() };
            let Some(&found) = found else {
                return wrong(format!("not supported: {name:?} of {which} which is empty, as the class library reference does not tell what it does then"));
            };
            self.give_element(name, invoke, Some(found), values)?;
        } else if is("remove") {
            // "Remove the first occurrrence of anElement within this OrderedCollection. Raise an
            // exception if this collection does not contain anElement" (cldyar0l).
            let [e] = arguments else { return wrong("the method \"remove\" has one parameter".into()) };
            nothing_back("remove")?;
            let o = self.element_in("remove", which, e, values)?;
            let Some(i) = self.position_of("remove", &elements, o)? else {
                return raised(format!("{the} does not contain {} for \"remove\"", e.place.name));
            };
            self.forget_probe(o);
            elements.remove(i);
        } else if is("removeAtIndex") {
            // "Remove the element at index position anIndex. The element that has just been
            // removed is returned in anElement" (cldyar0n), which does not tell what it does
            // with an index out of bounds.
            let [index] = arguments else { return wrong("the method \"removeAtIndex\" has one parameter".into()) };
            let i = self.index_in("removeAtIndex", &index.place)?;
            let Some(k) = usize::try_from(i).ok().filter(|k| (1..=elements.len()).contains(k)) else {
                return wrong(format!("not supported: \"removeAtIndex\" of {}, which is {i}, out of the bounds of {the}, as the class library reference does not tell what it does then", index.place.name));
            };
            let removed = elements.remove(k - 1);
            self.give_element("removeAtIndex", invoke, Some(removed), values)?;
        } else if is("removeFirst") || is("removeLast") {
            // "Remove the first" or "last aNumber of elements. Raise an exception if there are
            // fewer than aNumber of elements" (cldyar0o, cldyar0p).
            let [n] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
            nothing_back(name)?;
            let n = number(self, name, n, elements.len())?;
            if is("removeFirst") {
                elements.drain(..n);
            } else {
                elements.truncate(elements.len() - n);
            }
        } else if is("size") {
            // "Return the number of elements within this Collection" (cldyar0u).
            no_arguments("size")?;
            let size = i32::try_from(elements.len()).map_err(|_| Problem::Text(format!("{the} is too large for \"size\"")))?;
            self.give_integer("size", invoke, size)?;
        } else if is("capacity") {
            // "Return the number of elements this collection is capable of holding" (cldyar08):
            // by how much it grows, no page tells.
            no_arguments("capacity")?;
            if elements.len() > capacity {
                return wrong(format!("not supported: \"capacity\" of {which} which has grown, as the class library reference does not tell by how much it grows"));
            }
            let size = i32::try_from(capacity).map_err(|_| Problem::Text(format!("{the} is too large for \"capacity\"")))?;
            self.give_integer("capacity", invoke, size)?;
        } else if is("clear") {
            // "Clears out the contents of the collection, leaving the collection of the same
            // capacity, but containing no elements" (cldyar09).
            no_arguments("clear")?;
            nothing_back("clear")?;
            if elements.len() > capacity {
                return wrong(format!("not supported: \"clear\" of {which} which has grown, as the class library reference does not tell by how much it grows"));
            }
            elements.clear();
        } else if is("includes") || is("occurrencesOf") {
            // "Return the number of elements anElement is equal to" (clseqn0r).
            let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
            let o = self.element_in(name, which, e, values)?;
            let n = self.count_of(name, &elements, o)?;
            self.forget_probe(o);
            if is("includes") {
                self.give_boolean("includes", invoke, n > 0, "PIC 99 COMP-5")?;
            } else {
                self.give_integer("occurrencesOf", invoke, n)?;
            }
        } else if is("isEmpty") {
            // "Return true (1) if this collection has nothing stored in it" (clcoll0s).
            no_arguments("isEmpty")?;
            self.give_boolean("isEmpty", invoke, elements.is_empty(), "PIC 99 COMP-5")?;
        } else if is("finalize") {
            // "but not the objects stored within the collection" (clcoll0n).
            no_arguments("finalize")?;
            self.objects[object].is_gone = true;
            self.give_object("finalize", invoke, None)?;
        } else {
            return wrong(format!("not supported: the method {name:?} of {which} of the class library"));
        }
        if !self.objects[object].is_gone {
            self.objects[object].library = Some(Library::Ordered { elements, capacity, values, sorted });
        }
        Ok(invoke.then)
    }
}

/// [MF] How a collection compares two elements: by "equal" (7.1), or by object reference, as an
/// IdentitySet and the keys of an IdentityDictionary do (cliset00, clidic00).
type Equality<'e> = dyn Fn(Option<usize>, Option<usize>) -> Result<bool, String> + 'e;

/// [MF] Where the first element equal to this one is.
fn first_of(all: &[usize], element: Option<usize>, equal: &Equality) -> Result<Option<usize>, String> {
    for (i, &k) in all.iter().enumerate() {
        if equal(Some(k), element)? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// [MF] "add" of an element to a ValueSet or IdentitySet, in which "Duplicates are not allowed"
/// (clvalu00, cliset00): "If you attempt to add a duplicate element, it is ignored" (clvalu01
/// of Server Express 1.0, which the copy of 2.0 lacks). The class page settles what the
/// tutorial tells in two ways, an exception and "it will not be added a second time" (opcolu).
fn added_to_set(elements: &mut Vec<usize>, element: usize, equal: &Equality) -> Result<(), String> {
    if first_of(elements, Some(element), equal)?.is_none() {
        elements.push(element);
    }
    Ok(())
}

/// [MF] The elements which are in a set but not in another collection.
fn set_minus(elements: &[usize], other: &[usize], equal: &Equality) -> Result<Vec<usize>, String> {
    let mut kept = Vec::new();
    for &e in elements {
        if first_of(other, Some(e), equal)?.is_none() {
            kept.push(e);
        }
    }
    Ok(kept)
}

impl<'a> Machine<'a> {
    /// [MF] How a collection compares elements: by "equal", or by object reference.
    fn equality<'s>(&'s self, method: &'s str, identity: bool) -> Box<Equality<'s>> {
        Box::new(move |a, b| match identity {
            true => Ok(a == b),
            false => self.are_equal(method, a, b).map_err(|p| match p {
                Problem::Text(t) => t,
                other => format!("{other:?}"),
            }),
        })
    }

    /// [MF] ValueSet and IdentitySet: "ofReferences" makes one for objects, as of the other
    /// collections (clvalu03), and "ofValues" one of "intrinsics of type defined by the class
    /// aTemplate" (clvalu0d). An IdentitySet of intrinsic data, which have no object references
    /// to compare, is not executed, as no page tells how it compares them.
    fn to_sets(&mut self, identity: bool, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let which = if identity { "IdentitySet" } else { "ValueSet" };
        let (values, capacity) = self.made_for(which, arguments, name)?;
        if identity && values.is_some() {
            return wrong("not supported: an IdentitySet \"ofValues\", whose elements have no object references to compare, as the class library reference does not tell how it compares them".into());
        }
        let library = Library::Set { elements: Vec::new(), capacity: Some(capacity), identity, values };
        self.objects.push(Instance { class: None, data: Vec::new(), is_class: false, is_gone: false, library: Some(library) });
        let made = self.objects.len() - 1;
        self.give_object(name, invoke, Some(made))?;
        Ok(invoke.then)
    }

    /// [MF] The elements of a collection which is an argument of a method of a set, of objects
    /// or of values of the same template, and whether they are compared by object reference.
    fn members_for_set(&self, method: &str, which: &str, argument: &Argument, values: Option<Template>) -> Result1<(Vec<usize>, bool)> {
        let not_one = || {
            wrong(format!(
                "not supported: {method:?} of {which} with {}, which is not a Bag, Array, OrderedCollection, ValueSet or IdentitySet of the same kind of elements",
                argument.place.name
            ))
        };
        let Some(o) = self.object_of(method, argument)? else { return not_one() };
        let (members, by_reference, of) = match &self.objects[o].library {
            Some(Library::Bag { elements, values } | Library::Ordered { elements, values, .. }) => (elements.clone(), false, *values),
            Some(Library::Set { elements, identity, values, .. }) => (elements.clone(), *identity, *values),
            Some(Library::Array { elements, values }) => match elements.iter().copied().collect::<Option<Vec<_>>>() {
                Some(all) => (all, false, *values),
                None => return wrong(format!("not supported: {method:?} of {which} with an Array which has an element which \"atPut\" did not store, as the class library reference does not tell what it holds")),
            },
            _ => return not_one(),
        };
        if of != values {
            return not_one();
        }
        Ok((members, by_reference))
    }

    /// [MF] A message to a ValueSet, "a collection of non-ordered objects" which "tests for
    /// duplicates by sending elements the "equal" message", or to an IdentitySet, which
    /// "compares object references instead of values" (clvalu00, cliset00). "equal" is sent
    /// only to elements of the same hash, which for those compared here is that of Base, "based
    /// on object handles" (clvalu00), or that of CharacterArray, "calculated from its contents"
    /// (clchar0x): equal elements have the same hash. What depends on the order of the
    /// elements is not executed.
    fn to_set(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let Some(Library::Set { mut elements, mut capacity, identity, values }) = self.objects[object].library.clone() else { unreachable!("it is a set") };
        let which = if identity { "an IdentitySet" } else { "a ValueSet" };
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        let no_arguments = |m: &str| match arguments.is_empty() {
            true => Ok(()),
            false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
        };
        let nothing_back = |m: &str| match &invoke.returning {
            Returning::Item(to) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {} after RETURNING", to.name)),
            Returning::Nothing => Ok(()),
        };
        let size_of = |all: &[usize]| i32::try_from(all.len()).map_err(|_| Problem::Text(format!("{which} is too large for {name:?}")));
        if is("add") {
            // "add Using anelement" (clvalu00), with nothing after RETURNING.
            let [e] = arguments else { return wrong("the method \"add\" has one parameter".into()) };
            nothing_back("add")?;
            let o = self.element_in("add", which, e, values)?;
            let before = elements.len();
            added_to_set(&mut elements, o, &self.equality("add", identity)).map_err(Problem::Text)?;
            if elements.len() == before {
                self.forget_probe(o);
            }
        } else if is("includes") || is("occurrencesOf") {
            // "Return true if this set contains anElement" (clvalu09 of 1.0); "The result of this
            // is either one or zero because two equal elements cannot be stored in a set"
            // (clvalu0b).
            let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
            let o = self.element_in(name, which, e, values)?;
            let found = first_of(&elements, Some(o), &self.equality(name, identity)).map_err(Problem::Text)?.is_some();
            self.forget_probe(o);
            if is("includes") {
                self.give_boolean("includes", invoke, found, "PIC 99 COMP-5")?;
            } else {
                self.give_integer("occurrencesOf", invoke, i32::from(found))?;
            }
        } else if is("remove") {
            // "Remove anElement from this ValueSet's members. If anElement does not exist then
            // raise an exception. Return the element that has been removed" (clvalu0f), which
            // lists no returning parameter: so a RETURNING is not executed.
            let [e] = arguments else { return wrong("the method \"remove\" has one parameter".into()) };
            if let Returning::Item(to) = &invoke.returning {
                return wrong(format!("not supported: \"remove\" of {which} with {} after RETURNING, as the class library reference says that it gives back the element but lists no returning parameter", to.name));
            }
            let o = self.element_in("remove", which, e, values)?;
            let found = first_of(&elements, Some(o), &self.equality("remove", identity)).map_err(Problem::Text)?;
            self.forget_probe(o);
            match found {
                Some(i) => {
                    elements.remove(i);
                }
                None => return raised(format!("{which} does not have {} for \"remove\"", e.place.name)),
            }
        } else if is("size") || is("hash") {
            // "Return the number of elements stored" (clvalu0h); "Returns the size of a
            // collection as the hash value" (clcoll0o).
            no_arguments(name)?;
            let size = size_of(&elements)?;
            self.give_integer(name, invoke, size)?;
        } else if is("isEmpty") {
            // "Return true (1) if this collection has nothing stored in it" (clcoll0s).
            no_arguments("isEmpty")?;
            self.give_boolean("isEmpty", invoke, elements.is_empty(), "PIC 99 COMP-5")?;
        } else if is("capacity") {
            // "Return the number of elements this collection is capable of holding" (clvalu02):
            // the size it was made with, until it holds more, as it grows "automatically"
            // (opcolu), or "grow" makes it larger (clvalu08), by what the reference does not
            // tell.
            no_arguments("capacity")?;
            let Some(c) = capacity.filter(|c| elements.len() <= *c) else {
                return wrong(format!("not supported: \"capacity\" of {which} which has grown, as the class library reference does not tell by how much"));
            };
            let c = i32::try_from(c).map_err(|_| Problem::Text(format!("{which} is too large for \"capacity\"")))?;
            self.give_integer("capacity", invoke, c)?;
        } else if is("grow") {
            // "Cause this ValueSet collection to become larger in order to store more members"
            // (clvalu08).
            no_arguments("grow")?;
            nothing_back("grow")?;
            capacity = None;
        } else if is("copy") || is("concat") || is("minus") {
            // "Return a shallow copy of the receiver" (clvalu05), in which "if the elements are
            // objects they are not copied" (clcoll0d); "Return a new set containing the members
            // of this set concatenated with the members of aCollection" (clvalu04); "Return a
            // new ValueSet which containing those elements which are in this ValueSet but not in
            // aCollection" (clvalu0a). Of what the new one is capable of holding, the reference
            // does not tell.
            let made = match arguments {
                [] if is("copy") => elements.clone(),
                [other] if !is("copy") => {
                    let (members, by_reference) = self.members_for_set(name, which, other, values)?;
                    let equal = self.equality(name, identity);
                    if is("concat") {
                        let mut made = elements.clone();
                        for m in members {
                            added_to_set(&mut made, m, &equal).map_err(Problem::Text)?;
                        }
                        made
                    } else if by_reference == identity {
                        set_minus(&elements, &members, &equal).map_err(Problem::Text)?
                    } else {
                        return wrong(format!("not supported: \"minus\" of {which} with {}, which compares its elements otherwise, as the class library reference does not tell which comparison is used", other.place.name));
                    }
                }
                _ => return wrong(format!("the method {name:?} has {} parameters", if is("copy") { "no" } else { "one" })),
            };
            let library = Library::Set { elements: made, capacity: None, identity, values };
            self.objects.push(Instance { class: None, data: Vec::new(), is_class: false, is_gone: false, library: Some(library) });
            let made = self.objects.len() - 1;
            self.give_object(name, invoke, Some(made))?;
        } else if is("finalize") {
            // "Destroys the collection but not the objects stored within the collection"
            // (clcoll0n).
            no_arguments("finalize")?;
            self.objects[object].is_gone = true;
            self.give_object("finalize", invoke, None)?;
        } else {
            return wrong(format!("not supported: the method {name:?} of {which} of the class library"));
        }
        if !self.objects[object].is_gone {
            self.objects[object].library = Some(Library::Set { elements, capacity, identity, values });
        }
        Ok(invoke.then)
    }
}

impl<'a> Machine<'a> {
    /// [MF] A message to an intrinsic class or a clone of one. "newClass" "returns a class
    /// capable of storing data of the length given" (18.2.1): "Length of template must be
    /// specified. Hence only data of the same length can be stored in collections" (clintr0j).
    /// The other messages, and INVOKE ... AS, which sends messages to intrinsic data (18.2.2),
    /// are not executed.
    fn to_intrinsic_class(&mut self, template: Template, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let class = template.intrinsic.name();
        if !name.eq_ignore_ascii_case("newClass") {
            return wrong(format!("not supported: the method {name:?} of the intrinsic class {class} of the class library: of it only \"newClass\" is executed, for the templates of collections"));
        }
        let [size] = arguments else { return wrong("the method \"newClass\" has one parameter".into()) };
        let size = self.size_in("newClass", &size.place)?;
        // "a COMP-X data item can't be more than eight bytes long, so the "maximumSize" method
        // in the COBOLCOMPX class returns eight" (18.3.1); that of COBOLComp5, no page tells.
        let too_large = match template.intrinsic {
            Intrinsic::PicX => false,
            Intrinsic::Comp5 | Intrinsic::CompX => size > 8,
        };
        if size == 0 || too_large {
            return wrong(format!("not supported: \"newClass\" of {class} for data of {size} bytes, as it stores data of 1 to 8 bytes, or of a size which the class library reference does not tell"));
        }
        let clone = Library::Intrinsic(Template { intrinsic: template.intrinsic, size });
        self.objects.push(Instance { class: None, data: Vec::new(), is_class: true, is_gone: false, library: Some(clone) });
        let made = self.objects.len() - 1;
        self.give_object("newClass", invoke, Some(made))?;
        Ok(invoke.then)
    }

    /// [MF] "newClass" of Association: "Send it the "newClass" message, with templates for the
    /// key and data part of your association as parameters. If either of these is an object
    /// rather than intrinsic data, use an object reference set to null as the template" (7.3).
    fn to_associations(&mut self, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        if !name.eq_ignore_ascii_case("newClass") {
            return wrong(format!(
                "not supported: the method {name:?} of the class Association of the class library: of it only the class object, as the template of a Dictionary, and \"newClass\" are executed"
            ));
        }
        let [key, data] = arguments else { return wrong("the method \"newClass\" of Association has two parameters".into()) };
        let key = self.template_or_null("newClass", key)?;
        let data = self.template_or_null("newClass", data)?;
        self.objects.push(Instance { class: None, data: Vec::new(), is_class: true, is_gone: false, library: Some(Library::Association { key, data }) });
        let made = self.objects.len() - 1;
        self.give_object("newClass", invoke, Some(made))?;
        Ok(invoke.then)
    }

    /// [MF] The template which an argument refers to, an intrinsic class or a clone of one, or
    /// none for null.
    fn template_or_null(&self, method: &str, argument: &Argument) -> Result1<Option<Template>> {
        let not_one = || wrong(format!("the method {method:?} takes an intrinsic class, a clone of one or null, but {} is not one", argument.place.name));
        if !matches!(&*argument.place.kind, Kind::Object) {
            return not_one();
        }
        match self.object_in(&argument.place)?.map(|o| &self.objects[o].library) {
            None => Ok(None),
            Some(Some(Library::Intrinsic(t))) => Ok(Some(*t)),
            _ => not_one(),
        }
    }

    /// [MF] The template of "ofValues" of a collection, which has to be an intrinsic class or a
    /// clone of one.
    fn template_of(&self, method: &str, which: &str, argument: &Argument) -> Result1<Template> {
        match self.template_or_null(method, argument) {
            Ok(Some(t)) => Ok(t),
            _ => wrong(format!(
                "not supported: {method:?} of {which} with {} as the template: only an intrinsic class or a clone of one which \"newClass\" made is executed",
                argument.place.name
            )),
        }
    }

    /// [MF] The element which an argument gives to a collection: an object, or for one
    /// "ofValues" the data of the argument, which has to be as long as the template, as "only
    /// data of the same length can be stored in collections" (clintr0j).
    fn element_in(&mut self, method: &str, which: &str, argument: &Argument, values: Option<Template>) -> Result1<usize> {
        let Some(t) = values else { return self.element_of(method, which, argument) };
        let bytes = self.value_bytes(method, which, argument, t)?;
        self.objects.push(Instance { class: None, data: Vec::new(), is_class: false, is_gone: false, library: Some(Library::Value(t, bytes)) });
        Ok(self.objects.len() - 1)
    }

    /// [MF] The data which an argument gives to a collection "ofValues" of this template.
    fn value_bytes(&self, method: &str, which: &str, argument: &Argument, t: Template) -> Result1<Vec<u8>> {
        if matches!(&*argument.place.kind, Kind::Object) {
            return wrong(format!("{method:?} of {which} of values of {} takes data, but {} is an object reference: \"You can't mix objects and intrinsics inside a single collection\" (7.2)", t.intrinsic.name(), argument.place.name));
        }
        let bytes = self.item_bytes(&argument.place)?;
        if bytes.len() != t.size {
            return wrong(format!("{method:?} of {which} of values of {} bytes with {}, which has {}: \"only data of the same length can be stored in collections\" (clintr0j)", t.size, argument.place.name, bytes.len()));
        }
        Ok(bytes)
    }

    /// [MF] Forgets an element which `element_in` made only to look for it.
    fn forget_probe(&mut self, element: usize) {
        if element + 1 == self.objects.len() && matches!(self.objects[element].library, Some(Library::Value(..))) {
            self.objects.pop();
        }
    }

    /// [MF] What a method of a collection gives back of an element: an object, or of one
    /// "ofValues" its data, into an item as long as the template: "Because a data item is
    /// returned, we can show it using the display verb" (7.2).
    fn give_element(&mut self, method: &str, invoke: &Invoke, element: Option<usize>, values: Option<Template>) -> Result1<()> {
        let Some(t) = values else { return self.give_object(method, invoke, element) };
        let Some(e) = element else {
            return wrong(format!("not supported: {method:?} of a collection of values which gives back no element, as the class library reference does not tell what it puts into the data then"));
        };
        let Some(Library::Value(_, bytes)) = self.objects[e].library.clone() else { unreachable!("an element of a collection of values is one") };
        if let Returning::Item(to) = &invoke.returning {
            if to.size != t.size || matches!(&*to.kind, Kind::Object) {
                return wrong(format!("{method:?} gives back data of {} bytes, but {} is not data of that length", t.size, to.name));
            }
        }
        self.give_bytes(method, invoke, &bytes)
    }
}

impl<'a> Machine<'a> {
    /// [MF] The key or the data which an argument gives to a Dictionary: an object or null, or
    /// for a part of which a clone of Association has the template, the data (7.3).
    fn part_in(&mut self, method: &str, argument: &Argument, template: Option<Template>) -> Result1<Option<usize>> {
        match template {
            None => self.object_of(method, argument),
            Some(_) => Ok(Some(self.element_in(method, "a Dictionary", argument, template)?)),
        }
    }
}

impl<'a> Machine<'a> {
    /// [MF] "new" of Callback, which stores "the receiver aReceiver, the message selector
    /// aMessageName and up to six parameters" (clcalb06), and of entryCallback, which stores "the
    /// entry-point aMessageName and up to six parameters" (clentr09); "The addresses of any
    /// parameters you pass into the "new" method are stored", and "If you pass in more than six
    /// parameters with the "new" method then Callback raises an exception". Of the other methods
    /// of the classes (clcalb01, clentr02) none is executed. A receiver which is an object of the
    /// class library is not executed, as its methods are not written in COBOL.
    fn to_callbacks(&mut self, is_callback: bool, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let which = if is_callback { "Callback" } else { "entryCallback" };
        if !name.eq_ignore_ascii_case("new") {
            return wrong(format!("not supported: the method {name:?} of the class {which} of the class library"));
        }
        let (receiver, rest) = match (is_callback, arguments) {
            (true, [receiver, rest @ ..]) => (Some(receiver), rest),
            (false, rest) => (None, rest),
            (true, []) => return wrong("the method \"new\" of Callback takes the receiver and the name of the message".into()),
        };
        let [message, parameters @ ..] = rest else { return wrong(format!("the method \"new\" of {which} takes the name of the {}", if is_callback { "message" } else { "entry-point" })) };
        if parameters.len() > 6 {
            return raised(format!("\"new\" of {which} gets {} parameters after the name, more than six", parameters.len()));
        }
        let receiver = match receiver {
            Some(r) => Some(self.receiver_of("the method \"new\" of Callback", r)?),
            None => None,
        };
        let message = self.message_of(which, &format!("the method \"new\" of {which}"), message)?;
        let parameters = parameters.iter().map(|p| self.address_of(which, "new", p)).collect::<Result1<Vec<_>>>()?;
        let library = match receiver {
            Some(receiver) => Library::Callback { receiver, message, parameters },
            None => Library::EntryCallback { entry: message, parameters },
        };
        self.objects.push(Instance { class: None, data: Vec::new(), is_class: false, is_gone: false, library: Some(library) });
        let made = self.objects.len() - 1;
        self.give_object("new", invoke, Some(made))?;
        Ok(invoke.then)
    }

    /// [MF] The receiver of a Callback: an object or class object of a class written in COBOL.
    fn receiver_of(&self, of: &str, argument: &Argument) -> Result1<usize> {
        if !matches!(&*argument.place.kind, Kind::Object) {
            return wrong(format!("{of} takes the receiver in an object reference, but {} is not one", argument.place.name));
        }
        match self.object_in(&argument.place)? {
            Some(o) if self.objects[o].is_gone => wrong(format!("{} refers to an object which \"finalize\" destroyed", argument.place.name)),
            Some(o) if self.objects[o].library.is_none() => Ok(o),
            Some(_) => wrong(format!("not supported: a Callback whose receiver {} is an object of the class library, whose methods are not written in COBOL", argument.place.name)),
            None => wrong(format!("not supported: a Callback whose receiver {} is null, the NilObject, whose methods are not written in COBOL", argument.place.name)),
        }
    }

    /// [MF] The name in the PIC X(80) "amessagename", which ends at a space, as "getMessage"
    /// gives it back with "the space terminator" (clentr06); "The maximum message length is 30
    /// characters" (clcalb00, clentr00), and what happens to a longer one the pages do not tell.
    fn message_of(&self, which: &str, of: &str, argument: &Argument) -> Result1<String> {
        if !matches!(&*argument.place.kind, Kind::Text) {
            return wrong(format!("{of} takes the name in PIC X(80), but {} is not alphanumeric", argument.place.name));
        }
        let bytes = self.item_bytes(&argument.place)?;
        let name = &bytes[..bytes.iter().position(|&b| b == b' ').unwrap_or(bytes.len())];
        if name.is_empty() {
            return wrong(format!("{of} takes a name, but {} starts with a space", argument.place.name));
        }
        if name.contains(&0) {
            return wrong(format!("not supported: a name with x\"00\" in it for {which}, as its pages tell only of a space after it"));
        }
        if name.len() > 30 {
            return wrong(format!("not supported: a name of {} characters for {which}, as \"the maximum message length is 30 characters\" and the pages do not tell what happens to a longer one", name.len()));
        }
        Ok(String::from_utf8_lossy(name).into_owned())
    }

    /// [MF] Where an object reference is which a Callback or entryCallback passes on: BY
    /// REFERENCE, as the pages tell of addresses, or BY CONTENT for "invoke".
    fn address_of(&self, which: &str, method: &str, argument: &Argument) -> Result1<Range<usize>> {
        if !matches!(&*argument.place.kind, Kind::Object) {
            return wrong(format!("the method {method:?} of {which} takes object references, but {} is not one", argument.place.name));
        }
        let is_stored = method == "new";
        match argument.passing {
            Passing::Reference if !(is_stored && argument.is_copy) => self.range(&argument.place),
            _ if is_stored => wrong(format!("not supported: {} BY CONTENT or BY VALUE for \"new\" of {which}, which stores the addresses of the parameters", argument.place.name)),
            _ => wrong(format!("not supported: {} BY VALUE for \"invoke\" of {which}, which passes addresses", argument.place.name)),
        }
    }

    /// [MF] A message to a Callback or entryCallback (clcalb00, clentr00). "description", whose
    /// value the pages do not tell, the methods for dependents, and "prepareToBeSaved", which
    /// is "Not valid on a second run", are not executed.
    fn to_callback(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let (receiver, message, parameters) = match self.objects[object].library.clone() {
            Some(Library::Callback { receiver, message, parameters }) => (Some(receiver), message, parameters),
            Some(Library::EntryCallback { entry, parameters }) => (None, entry, parameters),
            _ => unreachable!("it is a Callback or entryCallback"),
        };
        let which = if receiver.is_some() { "Callback" } else { "entryCallback" };
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        let no_arguments = |m: &str| match arguments.is_empty() {
            true => Ok(()),
            false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
        };
        if is("invoke") {
            return self.invoke_callback(receiver, &message, parameters, invoke, arguments);
        } else if is("getMessage") {
            // "Return the entry-point name of this Callback. Returns 81 characters as it
            // includes the space terminator" (clentr06).
            no_arguments("getMessage")?;
            let mut bytes = message.into_bytes();
            bytes.resize(81, b' ');
            self.give_bytes("getMessage", invoke, &bytes)?;
        } else if let (true, Some(r)) = (is("getReceiver"), receiver) {
            // "Return the receiver" (clcalb04).
            no_arguments("getReceiver")?;
            self.give_object("getReceiver", invoke, Some(r))?;
        } else if is("getParameter") {
            // "Return the value of the nth parameter" (clentr07): of those which "new" got.
            let [n] = arguments else { return wrong("the method \"getParameter\" has one parameter".into()) };
            let is_it = n.place.size == 4 && matches!(&*n.place.kind, Kind::Number(x) if x.scale == 0 && is_little(x) == Some(true));
            if !is_it {
                return wrong(format!("the method \"getParameter\" takes PIC 9(9) COMP-5, but {} is not described so", n.place.name));
            }
            let i = self.integer(&n.place)?;
            let Some(range) = usize::try_from(i).ok().filter(|&i| i >= 1).and_then(|i| parameters.get(i - 1)) else {
                return wrong(format!("not supported: \"getParameter\" {i} of {which} with {} parameters, as the page does not tell what it gives back then (clentr07)", parameters.len()));
            };
            let bytes = &self.memory[range.clone()];
            let o = bytes.iter().fold(0u64, |n, b| n << 8 | *b as u64);
            let o = match usize::try_from(o) {
                Ok(0) => None,
                Ok(o) if o <= self.objects.len() => Some(o - 1),
                _ => return wrong(format!("the parameter {i} of {which} does not refer to an object")),
            };
            self.give_object("getParameter", invoke, o)?;
        } else if is("equal") {
            // Of Callback: "Returns true if lnkCallback is a callback pointing to the same
            // message and object as this callback" (clcalb02); of entryCallback: "Returns true
            // if lnkCallback is an instance of EntryCallback for the same entry-point as the
            // receiver" (clentr04). Messages have no case, as methods do not.
            let [other] = arguments else { return wrong("the method \"equal\" has one parameter".into()) };
            if !matches!(&*other.place.kind, Kind::Object) {
                return wrong(format!("the method \"equal\" takes an object reference, but {} is not one", other.place.name));
            }
            let other = self.object_in(&other.place)?.and_then(|o| self.objects[o].library.clone());
            let is_same = match (receiver, other) {
                (Some(r), Some(Library::Callback { receiver, message: m, .. })) => r == receiver && m.eq_ignore_ascii_case(&message),
                (None, Some(Library::EntryCallback { entry, .. })) if entry != message && entry.eq_ignore_ascii_case(&message) => {
                    return wrong(format!("not supported: \"equal\" of entryCallbacks for {message:?} and {entry:?}, as the page does not tell whether names of entry-points have case"));
                }
                (None, Some(Library::EntryCallback { entry, .. })) => entry == message,
                (None, Some(Library::Callback { .. })) => {
                    return wrong("not supported: \"equal\" of an entryCallback with a Callback, as the page does not tell whether a Callback is \"an instance of EntryCallback\" for it".into());
                }
                _ => false,
            };
            self.give_boolean("equal", invoke, is_same, "PIC 99 COMP-5")?;
        } else if is("active") {
            // "Return true if this bound method is executing in the current call chain"
            // (clentr01).
            no_arguments("active")?;
            let is_active = self.is_callback_active(receiver, &message)?;
            self.give_boolean("active", invoke, is_active, "PIC 99 COMP-5")?;
        } else if is("finalize") {
            // Of Callback: "Destroys the object to which this message is sent. The result is
            // always set to null" (clcalb03); of entryCallback: "Destroy this callback if it is
            // not on the stack" (clentr05), and what it does if it is, the page does not tell.
            no_arguments("finalize")?;
            if receiver.is_none() && self.is_callback_active(None, &message)? {
                return wrong(format!("not supported: \"finalize\" of an entryCallback for {message:?}, which is executing, as the page tells only that it destroys one \"if it is not on the stack\" (clentr05)"));
            }
            self.objects[object].is_gone = true;
            self.give_object("finalize", invoke, None)?;
        } else {
            return wrong(format!("not supported: the method {name:?} of {which} of the class library"));
        }
        Ok(invoke.then)
    }

    /// [MF] Whether the method of a Callback for its receiver, or the program of an entryCallback,
    /// is executing.
    fn is_callback_active(&self, receiver: Option<usize>, message: &str) -> Result1<bool> {
        match receiver {
            Some(r) => {
                let class = self.objects[r].class.expect("objects of Micro Focus have a class");
                let Some(method) = self.method_by_name(&self.hierarchy(class)?, self.objects[r].is_class, message)? else { return Ok(false) };
                Ok(std::iter::once(&self.current).chain(&self.callers).any(|f| f.program == method && f.object == Some(r)))
            }
            None => Ok(self.find(message, true)?.is_some_and(|id| self.is_active(id))),
        }
    }

    /// [MF] "invoke" of a Callback: "You can pass up to nine parameters to the "invoke" method,
    /// and they are passed to the encapsulated method in the same order, following any
    /// parameters you specified with the "new" method. Any return value from the encapsulated
    /// method is passed back in lnkReturnParam. The Callback instance raises an exception if you
    /// pass through more than nine parameters" (clcalb05). Of entryCallback the page says "The
    /// maximum number of parameters that can be passed with the invoke call is three, if any
    /// more are passed then an exception will be raised", but lists nine (clentr08), so four to
    /// nine are not executed. Only a method which the class of the receiver has of its own,
    /// written in COBOL, and a program of the run are executed.
    fn invoke_callback(&mut self, receiver: Option<usize>, message: &str, stored: Vec<Range<usize>>, invoke: &'a Invoke, arguments: &'a [Argument]) -> Result1<BlockId> {
        let which = if receiver.is_some() { "Callback" } else { "entryCallback" };
        if arguments.len() > 9 {
            return raised(format!("\"invoke\" of {which} gets {} parameters, more than nine", arguments.len()));
        }
        if receiver.is_none() && arguments.len() > 3 {
            return wrong(format!("not supported: \"invoke\" of an entryCallback with {} parameters, as its page says that more than three raise an exception, but lists nine (clentr08)", arguments.len()));
        }
        let mut parameters: Vec<Option<Range<usize>>> = stored.into_iter().map(Some).collect();
        for a in arguments {
            parameters.push(Some(self.address_of(which, "invoke", a)?));
        }
        let copies = self.copies_of(arguments)?;
        self.enter_callback(receiver, message, parameters, copies, invoke)
    }

    /// [MF] Calls the method of a Callback, or the program of an entryCallback, with these
    /// parameters, for this INVOKE.
    fn enter_callback(&mut self, receiver: Option<usize>, message: &str, parameters: Vec<Option<Range<usize>>>, copies: Vec<Range<usize>>, invoke: &'a Invoke) -> Result1<BlockId> {
        let which = if receiver.is_some() { "Callback" } else { "entryCallback" };
        let Some(r) = receiver else {
            let Some(id) = self.find(message, true)? else {
                return wrong(format!("not supported: \"invoke\" of an entryCallback for {message:?}, which is not a program of this run"));
            };
            self.check_addresses(id, parameters.len(), which)?;
            let returning = match &invoke.returning {
                Returning::Nothing => None,
                r => Some(r),
            };
            self.check_call(id, returning)?;
            return self.enter_program(id, parameters, copies, returning, invoke.then);
        };
        if self.objects[r].is_gone {
            return wrong("\"invoke\" of a Callback whose receiver \"finalize\" destroyed".into());
        }
        let class = self.objects[r].class.expect("objects of Micro Focus have a class");
        let classes = self.hierarchy(class)?;
        let uninitialized = classes.iter().rev().find(|&&k| !self.initialized.contains(&k) && matches!(self.programs[k].unit, Unit::Class { initializes: true, .. }));
        if let Some(&k) = uninitialized {
            return self.initialize(k, invoke);
        }
        let is_class = self.objects[r].is_class;
        let Some(method) = self.method_by_name(&classes, is_class, message)? else {
            let what = if is_class { "the class object of" } else { "an object of" };
            return wrong(format!("not supported: \"invoke\" of a Callback with {message:?}, which {what} {} has no method of its own for: only methods written in COBOL are executed from a Callback", self.class_name(class)));
        };
        self.check_addresses(method, parameters.len(), which)?;
        self.check_method_returning(method, invoke)?;
        self.enter_method(method, r, invoke, parameters, copies)
    }

    /// [MF] A Callback or entryCallback passes addresses, which a parameter BY VALUE does not get.
    fn check_addresses(&self, id: usize, count: usize, which: &str) -> Result1<()> {
        let program = &self.programs[id];
        match (0..count).find(|&i| matches!(program.by_value.get(i), Some(Some(_)))) {
            Some(i) => wrong(format!("{which} passes the addresses of its parameters, but {} has the parameter {} BY VALUE", program.name, program.parameters[i])),
            None => Ok(()),
        }
    }
}

impl<'a> Machine<'a> {
    /// [MF] A message to the ExceptionManager, which "stores and manages exception handlers"
    /// (clexpt00). "register" and "cancel" are executed. The offsets of message files and the
    /// numbers of messages depend on the message files registered before, that of the class
    /// library among them, which no page tells, so "registermessagefile", "querymessagefile"
    /// and "registermessagestring" are not executed, nor "errorMessage", which "looks in the file
    /// OOCOBOL.LNG" for the exceptions of Micro Focus and in other files for the others (clexpt03
    /// of the copy of Server Express 4.0 SP2), nor "setSystemHandler", whose handler gets the
    /// exceptions of the class library too, whose numbers no page gives, nor "getSystemHandler",
    /// which "Return[s] the system handler" (clexpt04), whose object no page tells.
    fn to_exception_manager(&mut self, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        if is("register") {
            // "Register aHandler with anObject so that when an exception is raised aHandler is
            // invoked. aHandler should be a CallBack pointing to a method which expects three
            // parameters and returns an object reference" (clexpt06).
            let [anobject, handler] = arguments else { return wrong("the method \"register\" has two parameters".into()) };
            if let Returning::Item(to) = &invoke.returning {
                return wrong(format!("the method \"register\" gives nothing back, but INVOKE has {} after RETURNING", to.name));
            }
            let object = self.registered_object(anobject)?;
            if !matches!(&*handler.place.kind, Kind::Object) {
                return wrong(format!("the method \"register\" takes a Callback, but {} is not an object reference", handler.place.name));
            }
            let callback = match self.object_in(&handler.place)? {
                Some(c) if self.objects[c].is_gone => return wrong(format!("{} refers to a Callback which \"finalize\" destroyed", handler.place.name)),
                Some(c) if matches!(self.objects[c].library, Some(Library::Callback { .. })) => c,
                Some(c) if matches!(self.objects[c].library, Some(Library::EntryCallback { .. })) => {
                    return wrong("not supported: an entryCallback as an exception handler, as \"aHandler should be a CallBack pointing to a method\" (clexpt06)".into());
                }
                _ => return wrong(format!("the method \"register\" takes a Callback as the handler, but {} does not refer to one", handler.place.name)),
            };
            if self.handlers.iter().any(|&(o, _)| o == object) {
                return wrong(format!("not supported: \"register\" of {} again, which has an exception handler, as the pages do not tell whether the new one replaces it", self.object_for_people(object)));
            }
            self.handlers.push((object, callback));
        } else if is("cancel") {
            // "Remove the ExceptionManager that is registered with anObject. Returns true if an
            // exception handler was cancelled, false otherwise", in PIC 99 COMP-5 (clexpt01 of the
            // copy of Server Express 4.0 SP2); "To cancel the registration of an object with the
            // ExceptionHandler, send it the
            // "cancel" message ... aBool is a PIC X COMP-5. It contains the value 1 if the
            // deregistration is successful" (20.2.4 of "OO Programming with Object COBOL").
            let [anobject] = arguments else { return wrong("the method \"cancel\" has one parameter".into()) };
            let object = self.registered_object(anobject)?;
            let found = self.handlers.iter().position(|&(o, _)| o == object);
            if let Some(i) = found {
                self.handlers.remove(i);
            }
            self.give_boolean("cancel", invoke, found.is_some(), "PIC 99 COMP-5")?;
        } else {
            let why = match name.to_ascii_lowercase().as_str() {
                "registermessagefile" | "querymessagefile" | "registermessagestring" => {
                    ", as the offsets and numbers it gives depend on the message files registered before, that of the class library among them, which no page tells"
                }
                "errormessage" => ", which looks in the file OOCOBOL.LNG, or in other message files, which are not available (clexpt03)",
                "setsystemhandler" => ", as the system exception handler also gets the exceptions of the class library, whose numbers no page gives",
                "getsystemhandler" => ", as its page tells only that it gives back the system handler, not what object that is (clexpt04)",
                _ => "",
            };
            return wrong(format!("not supported: the method {name:?} of the ExceptionManager of the class library{why}"));
        }
        Ok(invoke.then)
    }

    /// [MF] An object which an exception handler is registered for: one of a class written in
    /// COBOL, or its class object, as "If you register an exception handler against a class
    /// object, then all instances of the class are also automatically registered" (20.2.3).
    /// The exceptions of the class library have numbers in its message file, which no page gives.
    fn registered_object(&self, argument: &Argument) -> Result1<usize> {
        if !matches!(&*argument.place.kind, Kind::Object) {
            return wrong(format!("the ExceptionManager takes the object in an object reference, but {} is not one", argument.place.name));
        }
        match self.object_in(&argument.place)? {
            Some(o) if self.objects[o].is_gone => wrong(format!("{} refers to an object which \"finalize\" destroyed", argument.place.name)),
            Some(o) if self.objects[o].library.is_none() => Ok(o),
            Some(_) => wrong(format!("not supported: an exception handler for {}, an object of the class library, whose exceptions have numbers in its message file, which no page gives", argument.place.name)),
            None => wrong(format!("not supported: an exception handler for {}, which is null, the NilObject of the class library", argument.place.name)),
        }
    }

    /// [MF] "an object of" or "the class object of" its class, for messages.
    fn object_for_people(&self, object: usize) -> String {
        let what = if self.objects[object].is_class { "the class object of" } else { "an object of" };
        format!("{what} {}", self.name_of_object(object))
    }

    /// [MF] The exception handler for an object: "In order of descending priority, the
    /// ExceptionHandler will try to call exception handlers registered with: The object
    /// instance. The class of the object. The system exception handler" (20.2.2). Whether one
    /// registered with a class which the class of the object inherits from is called, the
    /// manual does not tell.
    fn handler_for(&self, object: usize) -> Result1<Option<usize>> {
        let of = |o: usize| self.handlers.iter().find(|&&(r, _)| r == o).map(|&(_, c)| c);
        if let Some(c) = of(object) {
            return Ok(Some(c));
        }
        let class = self.objects[object].class.expect("objects of Micro Focus have a class");
        let own = self.class_objects.get(&class).copied().filter(|_| !self.objects[object].is_class);
        if let Some(c) = own.and_then(of) {
            return Ok(Some(c));
        }
        for &k in &self.hierarchy(class)?[1..] {
            if self.class_objects.get(&k).is_some_and(|&o| of(o).is_some()) {
                return wrong(format!(
                    "not supported: an exception of {} with an exception handler registered for the class object of {}, which it inherits from, as the manual tells only of the class of the object",
                    self.object_for_people(object),
                    self.class_name(k)
                ));
            }
        }
        Ok(None)
    }

    /// [MF] "raiseException" and "raiseExceptionWithTextCollection" of Base: the exception
    /// handler of the object gets "an object reference containing the object upon which the
    /// exception was raised", "a pic x(4) comp-5 item containing the exception number", and
    /// for the second "an object reference containing either null or an ordered collection of
    /// characterarray objects", which "is optional" (clexpt06), so "raiseException" passes two;
    /// "execution returns to the statement following the "raiseException" after your exception
    /// handler has been invoked", which gets back what the handler gives back (20.2.2, 8.3).
    /// Without a handler, "the system exception handler displays the error number and
    /// message, then terminates the application" (20.2.2), whose message is in a message file
    /// which is not available.
    fn raise_exception(&mut self, method: &str, object: usize, invoke: &'a Invoke, arguments: &'a [Argument]) -> Result1<BlockId> {
        let with_text = method == "raiseExceptionWithTextCollection";
        let (number, text) = match (with_text, arguments) {
            (false, [n]) => (n, None),
            (true, [n, t]) => (n, Some(t)),
            (false, _) => return wrong("the method \"raiseException\" takes the exception number".into()),
            (true, _) => return wrong("the method \"raiseExceptionWithTextCollection\" takes the exception number and a collection".into()),
        };
        let is_number = number.place.size == 4 && matches!(&*number.place.kind, Kind::Number(n) if n.scale == 0 && is_little(n).is_some());
        if !is_number {
            return wrong(format!("the method {method:?} takes the exception number in PIC X(4) COMP-5, but {} is not described so", number.place.name));
        }
        let mut addresses = vec![self.passed_address(method, number)?];
        if let Some(t) = text {
            if !matches!(&*t.place.kind, Kind::Object) {
                return wrong(format!("the method {method:?} takes a collection in an object reference, but {} is not one", t.place.name));
            }
            if let Some(o) = self.object_in(&t.place)? {
                let is_texts = match &self.objects[o].library {
                    Some(Library::Ordered { elements, values: None, .. }) => elements.iter().all(|&e| matches!(self.objects[e].library, Some(Library::Characters(_, Text::CharacterArray)))),
                    _ => false,
                };
                if !is_texts {
                    return wrong(format!("not supported: {method:?} with {}, which refers neither to null nor to an OrderedCollection of CharacterArrays (clexpt06)", t.place.name));
                }
            }
            addresses.push(self.passed_address(method, t)?);
        }
        let id = self.integer(&number.place)?;
        let Some(handler) = self.handler_for(object)? else {
            return wrong(format!(
                "not supported: the exception {id} of {}, for which no exception handler is registered: the system exception handler \"displays the error number and message, then terminates the application\" (20.2.2), and the message is in a message file which is not available",
                self.object_for_people(object)
            ));
        };
        if self.objects[handler].is_gone {
            return wrong(format!("the exception handler of {} is a Callback which \"finalize\" destroyed", self.object_for_people(object)));
        }
        let Some(Library::Callback { receiver, message, parameters }) = self.objects[handler].library.clone() else { unreachable!("\"register\" takes only a Callback") };
        let raising = match &invoke.target {
            Invoked::Object(p) => self.range(p)?,
            Invoked::Super => {
                let program = &self.programs[self.current.program];
                let Unit::Method(m) = &program.unit else { unreachable!("SUPER is in a method") };
                let myself = m.myself.as_ref().expect("a method of Micro Focus has SELF");
                let at = if program.is_local(myself.address) { self.current.local } else { self.current.base };
                at + myself.address..at + myself.address + myself.size
            }
            Invoked::Class(c) => {
                return wrong(format!("not supported: {method:?} to the class {c} by its name, as its exception handler gets the object in an object reference, which there is none of"));
            }
        };
        let mut all: Vec<Option<Range<usize>>> = parameters.into_iter().map(Some).collect();
        all.push(Some(raising));
        all.extend(addresses.into_iter().map(Some));
        let copies = self.copies_of(arguments)?;
        self.enter_callback(Some(receiver), &message, all, copies, invoke)
    }

    /// [MF] Where an argument is which the exception handler gets: BY REFERENCE or BY CONTENT.
    fn passed_address(&self, method: &str, argument: &Argument) -> Result1<Range<usize>> {
        match argument.passing {
            Passing::Reference => self.range(&argument.place),
            _ => wrong(format!("not supported: {} BY VALUE for {method:?}, whose exception handler gets the addresses of its parameters", argument.place.name)),
        }
    }
}
