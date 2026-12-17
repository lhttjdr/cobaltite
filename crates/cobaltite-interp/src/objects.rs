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
use cobaltite_runtime::objects::*;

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

impl<'a> Machine<'a> {
    /// [MF] A message to the class CharacterArray or ByteArray, see `to_texts` of the class library
    /// in cobaltite-runtime.
    fn to_texts(&mut self, text: Text, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_texts(&mut Call { m: self, invoke }, text, arguments, name)?;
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

    /// [MF] The characters of the CharacterArray or ByteArray which an argument refers to, see
    /// `string_of` of the class library in cobaltite-runtime.
    fn string_of(&self, method: &str, text: Text, argument: &Argument) -> Result1<Vec<u8>> {
        string_of(self, method, text, argument)
    }

    /// [MF] A message to a CharacterArray or ByteArray, see `to_character_array` of the class
    /// library in cobaltite-runtime.
    fn to_character_array(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_character_array(&mut Call { m: self, invoke }, object, arguments, name)?;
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

    /// [MF] An index in PIC S9(9) COMP-5.
    fn index_in(&self, method: &str, place: &Place) -> Result1<i128> {
        let is_it = place.size == 4 && matches!(&*place.kind, Kind::Number(n) if n.scale == 0 && is_little(n) == Some(true));
        if !is_it {
            return wrong(format!("the method {method:?} takes an index in PIC S9(9) COMP-5, but {} is not described so", place.name));
        }
        self.integer(place)
    }

    /// [MF] A message to Dictionary and IdentityDictionary, see `to_dictionaries` of the class library in cobaltite-runtime.
    fn to_dictionaries(&mut self, identity: bool, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_dictionaries(&mut Call { m: self, invoke }, identity, arguments, name)?;
        Ok(invoke.then)
    }

    /// [MF] A message to a Dictionary, see `to_dictionary` of the class library in cobaltite-runtime.
    fn to_dictionary(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_dictionary(&mut Call { m: self, invoke }, object, arguments, name)?;
        Ok(invoke.then)
    }

    /// [MF] A message to Bag, see `to_bags` of the class library in cobaltite-runtime.
    fn to_bags(&mut self, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_bags(&mut Call { m: self, invoke }, arguments, name)?;
        Ok(invoke.then)
    }

    /// [MF] A message to a Bag, see `to_bag` of the class library in cobaltite-runtime.
    fn to_bag(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_bag(&mut Call { m: self, invoke }, object, arguments, name)?;
        Ok(invoke.then)
    }

    /// [MF] A message to Array, OrderedCollection and SortedCollection, see `to_sequences` of the class library in cobaltite-runtime.
    fn to_sequences(&mut self, class: &'static str, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_sequences(&mut Call { m: self, invoke }, class, arguments, name)?;
        Ok(invoke.then)
    }

    /// [MF] A message to an Array, see `to_array` of the class library in cobaltite-runtime.
    fn to_array(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_array(&mut Call { m: self, invoke }, object, arguments, name)?;
        Ok(invoke.then)
    }

    /// [MF] A message to an OrderedCollection, see `to_ordered` of the class library in cobaltite-runtime.
    fn to_ordered(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_ordered(&mut Call { m: self, invoke }, object, arguments, name)?;
        Ok(invoke.then)
    }

    /// [MF] A message to ValueSet and IdentitySet, see `to_sets` of the class library in cobaltite-runtime.
    fn to_sets(&mut self, identity: bool, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_sets(&mut Call { m: self, invoke }, identity, arguments, name)?;
        Ok(invoke.then)
    }

    /// [MF] A message to a ValueSet or an IdentitySet, see `to_set` of the class library in cobaltite-runtime.
    fn to_set(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_set(&mut Call { m: self, invoke }, object, arguments, name)?;
        Ok(invoke.then)
    }

    /// [MF] A message to a class of intrinsic data, see `to_intrinsic_class` of the class library in cobaltite-runtime.
    fn to_intrinsic_class(&mut self, template: Template, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_intrinsic_class(&mut Call { m: self, invoke }, template, arguments, name)?;
        Ok(invoke.then)
    }

    /// [MF] A message to Association, see `to_associations` of the class library in cobaltite-runtime.
    fn to_associations(&mut self, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_associations(&mut Call { m: self, invoke }, arguments, name)?;
        Ok(invoke.then)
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

/// [MF] The objects of the interpreter, as the class library in cobaltite-runtime reads them.
impl<'a> Objects for Machine<'a> {
    type Arg = Argument;
    type Error = Problem;

    fn name_of(&self, argument: &Argument) -> String {
        argument.place.name.clone()
    }

    fn is_object(&self, argument: &Argument) -> bool {
        matches!(&*argument.place.kind, Kind::Object)
    }

    fn bytes_of(&self, argument: &Argument) -> Result1<Vec<u8>> {
        self.item_bytes(&argument.place)
    }

    fn object_in(&self, argument: &Argument) -> Result1<Option<usize>> {
        Machine::object_in(self, &argument.place)
    }

    fn size_in(&self, method: &str, argument: &Argument) -> Result1<usize> {
        Machine::size_in(self, method, &argument.place)
    }

    fn index_in(&self, method: &str, argument: &Argument) -> Result1<i128> {
        Machine::index_in(self, method, &argument.place)
    }

    fn library(&self, object: usize) -> Option<&Library> {
        self.objects[object].library.as_ref()
    }

    fn is_gone(&self, object: usize) -> bool {
        self.objects[object].is_gone
    }

    fn own_method(&self, object: usize, name: &str) -> Result1<Option<String>> {
        let Some(class) = self.objects[object].class else { return Ok(None) };
        let classes = self.hierarchy(class)?;
        Ok(self.method_by_name(&classes, self.objects[object].is_class, name)?.map(|_| self.class_name(class).to_string()))
    }

    fn error_text(error: Problem) -> String {
        match error {
            Problem::Text(t) => t,
            other => format!("{other:?}"),
        }
    }
}

/// [MF] An INVOKE of a method of the class library in cobaltite-runtime.
struct Call<'m, 'a> {
    m: &'m mut Machine<'a>,
    invoke: &'a Invoke,
}

impl Objects for Call<'_, '_> {
    type Arg = Argument;
    type Error = Problem;

    fn name_of(&self, argument: &Argument) -> String {
        Objects::name_of(&*self.m, argument)
    }

    fn is_object(&self, argument: &Argument) -> bool {
        Objects::is_object(&*self.m, argument)
    }

    fn bytes_of(&self, argument: &Argument) -> Result1<Vec<u8>> {
        Objects::bytes_of(&*self.m, argument)
    }

    fn object_in(&self, argument: &Argument) -> Result1<Option<usize>> {
        Objects::object_in(&*self.m, argument)
    }

    fn size_in(&self, method: &str, argument: &Argument) -> Result1<usize> {
        Objects::size_in(&*self.m, method, argument)
    }

    fn index_in(&self, method: &str, argument: &Argument) -> Result1<i128> {
        Objects::index_in(&*self.m, method, argument)
    }

    fn library(&self, object: usize) -> Option<&Library> {
        Objects::library(&*self.m, object)
    }

    fn is_gone(&self, object: usize) -> bool {
        Objects::is_gone(&*self.m, object)
    }

    fn own_method(&self, object: usize, name: &str) -> Result1<Option<String>> {
        Objects::own_method(&*self.m, object, name)
    }

    fn error_text(error: Problem) -> String {
        <Machine as Objects>::error_text(error)
    }
}

impl Host for Call<'_, '_> {
    fn returning(&self) -> Option<(String, usize, bool)> {
        match &self.invoke.returning {
            Returning::Item(to) => Some((to.name.clone(), to.size, matches!(&*to.kind, Kind::Object))),
            Returning::Nothing => None,
        }
    }

    fn give_boolean(&mut self, method: &str, value: bool, picture: &str) -> Result1<()> {
        self.m.give_boolean(method, self.invoke, value, picture)
    }

    fn give_integer(&mut self, method: &str, value: i32) -> Result1<()> {
        self.m.give_integer(method, self.invoke, value)
    }

    fn give_bytes(&mut self, method: &str, bytes: &[u8]) -> Result1<()> {
        self.m.give_bytes(method, self.invoke, bytes)
    }

    fn give_object(&mut self, method: &str, object: Option<usize>) -> Result1<()> {
        self.m.give_object(method, self.invoke, object)
    }

    fn set_library(&mut self, object: usize, library: Library) {
        self.m.objects[object].library = Some(library);
    }

    fn finalize(&mut self, object: usize) {
        self.m.objects[object].is_gone = true;
    }

    fn new_library(&mut self, library: Library, is_class: bool) -> usize {
        self.m.objects.push(Instance { class: None, data: Vec::new(), is_class, is_gone: false, library: Some(library) });
        self.m.objects.len() - 1
    }

    fn forget(&mut self, element: usize) {
        if element + 1 == self.m.objects.len() && matches!(self.m.objects[element].library, Some(Library::Value(..))) {
            self.m.objects.pop();
        }
    }

    fn write_out(&mut self, characters: &[u8]) -> Result1<()> {
        self.m.write_out(characters)
    }
}
