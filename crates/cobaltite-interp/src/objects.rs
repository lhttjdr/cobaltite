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

use cobaltite_ir::{is_little, Argument, BlockId, Invoke, Invoked, Java, Operand, Place, Returning, Unit, BASE, ROOT};
use cobaltite_runtime::{Kind, Repr};

use crate::{Frame, Machine, Problem, Result1};

/// An object.
pub(crate) struct Instance {
    /// The program of its class; `None` for java.lang.Object itself.
    class: Option<usize>,
    /// Where its copy of the data of each OBJECT paragraph starts, by the program of that; for
    /// a class object that of each CLASS-OBJECT paragraph.
    data: Vec<(usize, usize)>,
    /// [MF] It is the class object of its class.
    is_class: bool,
    /// [MF] "finalize" destroyed it.
    is_gone: bool,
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
            let Unit::Class { name, parent } = &self.programs[last].unit else { unreachable!("it is a class") };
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
        self.objects[object].class.map_or(ROOT, |c| self.class_name(c))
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

    /// Where the current object has the data of an OBJECT paragraph.
    pub(crate) fn object_data(&self, unit: usize) -> Result1<usize> {
        let found = self.current.object.and_then(|o| self.objects[o].data.iter().find(|d| d.0 == unit));
        match found {
            Some(&(_, base)) => Ok(base),
            None => wrong("the data of an object is used outside of its methods".into()),
        }
    }

    /// NEW: an object, with the data of each OBJECT paragraph as it is at first.
    fn new_object(&mut self, class: Option<usize>) -> Result1<usize> {
        let mut data = Vec::new();
        if let Some(c) = class {
            for k in self.hierarchy(c)? {
                let is_it = |p: &cobaltite_ir::Program| p.parent == Some(k) && matches!(p.unit, Unit::Object);
                if let Some(o) = self.programs.iter().position(is_it) {
                    let base = self.memory.len();
                    self.memory.extend(&self.programs[o].memory);
                    data.push((o, base));
                }
            }
        }
        self.objects.push(Instance { class, data, is_class: false, is_gone: false });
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
        let mut data = Vec::new();
        for k in self.hierarchy(class)? {
            self.load_once(k)?;
            let is_it = |p: &cobaltite_ir::Program| p.parent == Some(k) && matches!(p.unit, Unit::Factory);
            if let Some(f) = self.programs.iter().position(is_it) {
                let base = self.memory.len();
                self.memory.extend(&self.programs[f].memory);
                data.push((f, base));
            }
        }
        self.objects.push(Instance { class: Some(class), data, is_class: true, is_gone: false });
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
                    return wrong(format!("there is no class {c:?} in this run: of the class library only Base and Behavior are executed"));
                };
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
                let class = self.objects[object].class.expect("objects of Micro Focus have a class");
                (object, self.hierarchy(class)?)
            }
            Invoked::Super => {
                let mut classes = self.hierarchy(self.class_of_method(self.current.program))?;
                classes.remove(0);
                (self.current.object.expect("a method of Micro Focus has SELF"), classes)
            }
        };
        let is_class = self.objects[object].is_class;
        if let Some(method) = self.method_by_name(&classes, is_class, name) {
            return self.enter_by_name(method, object, invoke, arguments);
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
        if let Some(m) = of_library(OF_BEHAVIOR).filter(|_| is_class).or_else(|| of_library(OF_BASE)) {
            return self.of_library(m, object, invoke, arguments);
        }
        // "If you want to create objects which can handle messages they don't understand, you
        // can reimplement the "doesNotUnderstand" message", which Base sends "back to the
        // object which originally received the message" (11.3.1). What it gets, the manual
        // does not tell, so only one without parameters is executed, for an INVOKE without
        // RETURNING, after which the program goes on after the INVOKE.
        let all = self.hierarchy(class)?;
        let Some(own) = self.method_by_name(&all, is_class, "doesNotUnderstand") else {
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

    /// [MF] The method of this name, in any case, of the first of these classes which has one.
    fn method_by_name(&self, classes: &[usize], is_class: bool, name: &str) -> Option<usize> {
        let programs = self.programs;
        classes.iter().find_map(|&k| {
            programs.iter().position(|p| match &p.unit {
                Unit::Method(m) => {
                    let unit = p.parent.expect("a method is in a factory or object definition");
                    programs[unit].parent == Some(k) && m.is_factory == is_class && m.name.eq_ignore_ascii_case(name)
                }
                _ => false,
            })
        })
    }

    /// [MF] Calls a method, which gets the arguments as a program which is called does.
    fn enter_by_name(&mut self, id: usize, object: usize, invoke: &'a Invoke, arguments: &'a [Argument]) -> Result1<BlockId> {
        let programs = self.programs;
        let program = &programs[id];
        let Unit::Method(m) = &program.unit else { unreachable!("it is a method") };
        match (&invoke.returning, &program.returning) {
            (Returning::Item(to), None) => return wrong(format!("the method {:?} gives nothing back, but INVOKE has {} after RETURNING", m.name, to.name)),
            (Returning::Nothing, Some(_)) => return wrong(format!("the method {:?} gives something back, but INVOKE has no RETURNING", m.name)),
            (Returning::Item(_), Some(_)) => self.check_returning(program, Some(&invoke.returning))?,
            (Returning::Nothing, None) => {}
        }
        self.load_once(self.class_of_method(id))?;
        let is_called_again = self.is_called_again(id)?;
        let parameters = self.parameters_for(id, arguments)?;
        let base = self.load(id)?;
        let local = if is_called_again { self.activation(id) } else { base };
        let copies = match self.programs.iter().any(|p| p.uses_pointers) {
            true => arguments.iter().filter(|a| a.is_copy).map(|a| self.range(&a.place)).collect::<Result1<_>>()?,
            false => Vec::new(),
        };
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
                self.objects.push(Instance { class: Some(class), data, is_class: false, is_gone: false });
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
                let value = object as i32 + 1;
                match &invoke.returning {
                    Returning::Item(to) if to.size == 4 && matches!(&*to.kind, Kind::Number(n) if n.scale == 0 && n.signed && matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Wrapped { .. })) => {
                        let is_little = matches!(&*to.kind, Kind::Number(n) if matches!(n.repr, Repr::Native { is_little: true } | Repr::Wrapped { is_little: true }));
                        let range = self.range(to)?;
                        self.memory[range].copy_from_slice(&if is_little { value.to_le_bytes() } else { value.to_be_bytes() });
                    }
                    Returning::Item(to) => return wrong(format!("the method {method:?} gives back PIC S9(9) COMP-5, but {} is not described so", to.name)),
                    Returning::Nothing => return wrong(format!("the method {method:?} gives back PIC S9(9) COMP-5, but INVOKE has no RETURNING")),
                }
            }
            _ => {
                let of = if OF_BEHAVIOR.contains(&method) && is_class { "Behavior" } else { "Base" };
                let why = match method {
                    "basicnew" => ", whose page is not in the copies of the class library reference which are left",
                    "className" | "description" | "display" | "respondsTo" | "implements" | "Name" => {
                        ", as it needs objects of CharacterArray, which is not executed"
                    }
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
/// 2.0), of which only `equal` and `shallowCopy` have pages which tell what they do. The class
/// library references of Net Express 3.0, 3.1 and 4.0, Server Express 4.0 and 5.1 and Object
/// COBOL 4.1 are not in the Wayback Machine.
const OF_NIL: &[&str] = &["asParameter", "copy", "deepCopy", "display", "equal", "finalize", "getAddress", "new", "shallowCopy", "storingObjects"];

impl<'a> Machine<'a> {
    /// [MF] A message to a null object reference, which "is always taken to refer to the
    /// NilObject" (10.6.1 of "OO Programming with Object COBOL").
    fn to_nil(&mut self, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let method = OF_NIL.iter().find(|m| m.eq_ignore_ascii_case(name)).copied();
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
            // "Return NULL" (clnill0a).
            Some("shallowCopy") => {
                if !arguments.is_empty() {
                    return wrong("the method \"shallowCopy\" has no parameters, but INVOKE has USING".into());
                }
                self.give_object("shallowCopy", invoke, None)?;
            }
            Some("storingObjects") => {
                return wrong("not supported: \"storingObjects\" of the NilObject, as its page (clnill0b) does not tell what it gives back".into());
            }
            Some(m) => return wrong(format!("not supported: {m:?} of the NilObject, which a null object reference refers to, as its page is not in the copies of the class library reference which are left")),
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
