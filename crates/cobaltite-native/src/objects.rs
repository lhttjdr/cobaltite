//! Native OO COBOL of Micro Focus, as the interpreter's `objects` does it: objects, the class
//! object of each class, and INVOKE, which finds a method by its name when the program runs.
//! The program calls the method which [`cbl_invoke`] found itself, as it calls a program.
//!
//! An object reference has the number of its object from 1, in big-endian, and 0 for null, so
//! that the numbers are those of the interpreter, which "hash" gives.

use std::collections::HashMap;
use std::io::Write;

use cobaltite_runtime::statements;

use crate::meta::UnitMeta;
use crate::{bytes, Ctx};

/// The root of the hierarchies of IBM, and the file of Base, as `cobaltite_ir::ROOT` and
/// `cobaltite_ir::BASE`.
const ROOT: &str = "java.lang.Object";
const BASE: &str = "base";

/// An object, as `Instance` of the interpreter.
struct Instance {
    /// The program of its class.
    class: Option<usize>,
    /// Its copies of the data of OBJECT paragraphs, for a class object of CLASS-OBJECT ones,
    /// and which of them each paragraph has, by its program: a class which inherits WITH DATA
    /// has the same one as that which it inherits from.
    areas: Vec<Box<[u8]>>,
    data: Vec<(usize, usize)>,
    is_class: bool,
    /// "finalize" destroyed it.
    is_gone: bool,
}

#[derive(Default)]
pub(crate) struct Objects {
    all: Vec<Instance>,
    /// The class object of each class which has one.
    class_objects: HashMap<usize, usize>,
    /// The object of each method which has not come back, the last last.
    current: Vec<usize>,
    /// The class extensions which a CALL registered.
    extensions: Vec<usize>,
    /// The classes whose PROCEDURE DIVISION was executed, or is.
    initialized: Vec<usize>,
}

/// An argument of INVOKE, as the program gives it: where the item is, its name, and whether it
/// is an object reference.
#[repr(C)]
pub struct Arg {
    ptr: *mut u8,
    len: u64,
    name: u32,
    is_object: u32,
}

/// What is after RETURNING of INVOKE, as far as the methods of the class library ask for it.
pub const GIVES_NOTHING: u32 = 0;
pub const GIVES_OBJECT: u32 = 1;
/// An unsigned binary item of one byte without decimals, for true or false.
pub const GIVES_BOOLEAN: u32 = 2;
/// A signed binary item of four bytes without decimals, big-endian and little-endian.
pub const GIVES_INTEGER: u32 = 3;
pub const GIVES_LITTLE_INTEGER: u32 = 4;
pub const GIVES_OTHER: u32 = 5;

/// What is after RETURNING.
struct Given {
    ptr: *mut u8,
    len: u64,
    shape: u32,
    name: u32,
}

/// The target of INVOKE, see [`cbl_invoke`].
pub const TO_OBJECT: u32 = 0;
pub const TO_CLASS: u32 = 1;
pub const TO_SUPER: u32 = 2;

/// [`cbl_invoke`] did it all.
const DONE: i32 = -1;

fn put(ptr: *mut u8, len: u64, object: Option<usize>) {
    let n = object.map_or(0, |o| o as u64 + 1).to_be_bytes();
    let len = len as usize;
    // SAFETY: an object reference has at most eight bytes, which the program gives.
    unsafe { std::ptr::copy_nonoverlapping(n[8 - len..].as_ptr(), ptr, len) };
}

/// The instance methods of Base, and those of Behavior, as `OF_BASE` and `OF_BEHAVIOR` of the
/// interpreter.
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
/// The methods of the NilObject, as `OF_NIL` of the interpreter.
const OF_NIL: &[&str] = &["asParameter", "copy", "deepCopy", "display", "equal", "finalize", "getAddress", "new", "shallowCopy", "storingObjects"];
const OF_BEHAVIOR: &[&str] = &[
    "allClasses", "allInstances", "allmethods", "baseClass", "basicnew", "description", "getFileName", "GetNumberOfObjects",
    "handlefromfilename", "handlefromfilenameAndClassName", "immediatesubclasses", "implements", "initializeClass",
    "initializeClassExtension", "isClass", "isimmediatesubclass", "isMetaClass", "isSubclass", "Name", "new", "newIndexedInstance",
    "respondsTo", "superclass",
];

impl Ctx {
    fn unit(&self, id: usize) -> &UnitMeta {
        &self.meta.programs[id].unit
    }

    fn class(&self, name: &str) -> Option<usize> {
        self.meta.programs.iter().position(|p| matches!(&p.unit, UnitMeta::Class { name: n, .. } if n == name))
    }

    fn class_name(&self, class: usize) -> String {
        match self.unit(class) {
            UnitMeta::Class { name, .. } => name.clone(),
            _ => unreachable!("it is a class"),
        }
    }

    /// A class, and those it inherits from, as `hierarchy` of the interpreter.
    fn hierarchy(&mut self, class: usize) -> Vec<usize> {
        let mut out = vec![class];
        loop {
            let last = out[out.len() - 1];
            let UnitMeta::Class { name, parent, .. } = self.unit(last).clone() else { unreachable!("it is a class") };
            if parent == ROOT || parent == BASE || parent.is_empty() {
                return out;
            }
            match self.class(&parent) {
                Some(c) if out.contains(&c) => self.fail(&format!("the class {name} inherits from itself")),
                Some(c) => out.push(c),
                None => self.fail(&format!("the class {name} inherits from {parent}, which is not a class of this run: classes of Java are not executed")),
            }
        }
    }

    fn is_of(&mut self, object: usize, class: &str) -> bool {
        if class == ROOT {
            return true;
        }
        let Some(c) = self.objects.all[object].class else { return false };
        self.hierarchy(c).into_iter().any(|k| self.class_name(k) == class)
    }

    fn name_of_object(&self, object: usize) -> String {
        self.objects.all[object].class.map_or(ROOT.to_string(), |c| self.class_name(c))
    }

    /// The object which an object reference refers to.
    unsafe fn object_in(&mut self, ptr: *const u8, len: u64, name: u32) -> Option<usize> {
        let n = bytes(ptr, len).iter().fold(0u64, |n, b| n << 8 | *b as u64);
        match usize::try_from(n) {
            Ok(0) => None,
            Ok(n) if n <= self.objects.all.len() => Some(n - 1),
            _ => {
                let text = format!("{} does not refer to an object", self.text(name));
                self.fail(&text)
            }
        }
    }

    /// The memory of a program as it is at first: that of an OBJECT or CLASS-OBJECT paragraph,
    /// which no program changes, as their data is that of each object.
    fn first_memory(&self, id: usize) -> Box<[u8]> {
        // SAFETY: the memory of each program has the size which its metadata tells.
        unsafe { bytes(self.memories[id], self.meta.programs[id].size).into() }
    }

    /// The data of the paragraphs of a class and those it inherits from which are `unit`, as
    /// `data_of_hierarchy` of the interpreter: that of a class which inherits WITH DATA begins
    /// with the definitions of that of the class it inherits from, which so has the same place.
    fn data_of(&mut self, class: usize, unit: &UnitMeta) -> (Vec<Box<[u8]>>, Vec<(usize, usize)>) {
        let (mut areas, mut data) = (Vec::new(), Vec::new());
        // The area of the class before, and its size, if it inherits WITH DATA.
        let mut shared: Option<(usize, u64)> = None;
        for k in self.hierarchy(class) {
            if *unit == UnitMeta::Factory {
                self.load(k);
            }
            let is_it = |p: &crate::ProgramMeta| p.parent == Some(k as u32) && p.unit == *unit;
            let Some(u) = self.meta.programs.iter().position(is_it) else {
                shared = None;
                continue;
            };
            let size = self.meta.programs[u].size;
            let area = match shared {
                Some((area, room)) if size <= room => area,
                Some(_) => {
                    let text = format!("the data of the class {} is larger than the copy which a class has which inherits WITH DATA from it", self.class_name(k));
                    self.fail(&text);
                }
                None => {
                    areas.push(self.first_memory(u));
                    areas.len() - 1
                }
            };
            data.push((u, area));
            shared = matches!(self.unit(k), UnitMeta::Class { with_data: true, .. }).then_some((area, size));
        }
        (areas, data)
    }

    /// For the OBJECT or CLASS-OBJECT paragraph of a class extension WITH DATA, that of the
    /// class it extends, whose data it is, as `extended_data` of the interpreter.
    fn extended_data(&self, unit: usize) -> Option<usize> {
        let class = self.meta.programs[unit].parent? as usize;
        let UnitMeta::Class { extends: Some(e), with_data: true, .. } = self.unit(class) else { return None };
        let extended = self.class(e)?;
        let kind = self.unit(unit);
        self.meta.programs.iter().position(|p| p.parent == Some(extended as u32) && p.unit == *kind)
    }

    fn new_object(&mut self, class: usize) -> usize {
        let (areas, data) = self.data_of(class, &UnitMeta::Object);
        self.objects.all.push(Instance { class: Some(class), areas, data, is_class: false, is_gone: false });
        self.objects.all.len() - 1
    }

    /// The class object of a class, made when it is first needed, as `class_object` of the
    /// interpreter.
    fn class_object(&mut self, class: usize) -> usize {
        if let Some(&o) = self.objects.class_objects.get(&class) {
            return o;
        }
        let (areas, data) = self.data_of(class, &UnitMeta::Factory);
        self.objects.all.push(Instance { class: Some(class), areas, data, is_class: true, is_gone: false });
        let object = self.objects.all.len() - 1;
        self.objects.class_objects.insert(class, object);
        object
    }

    fn has_base(&mut self, class: usize) -> bool {
        let top = *self.hierarchy(class).last().expect("it has the class");
        matches!(self.unit(top), UnitMeta::Class { parent, .. } if parent == BASE)
    }

    fn class_of_method(&self, method: usize) -> usize {
        let unit = self.meta.programs[method].parent.expect("a method is in a factory or object definition");
        self.meta.programs[unit as usize].parent.expect("which is in a class") as usize
    }

    /// The method of this name, in any case, of the first of these classes which has one,
    /// itself or in a class extension of it which a CALL registered, as `method_by_name` of the
    /// interpreter.
    fn method_by_name(&mut self, classes: &[usize], is_class: bool, name: &str) -> Option<usize> {
        for &k in classes {
            let found: Vec<usize> = (0..self.meta.programs.len())
                .filter(|&id| match self.unit(id) {
                    UnitMeta::Method { name: n, is_factory, .. } => {
                        let class = self.class_of_method(id);
                        (class == k || self.objects.extensions.contains(&class) && self.extended(class) == Some(k)) && *is_factory == is_class && n.eq_ignore_ascii_case(name)
                    }
                    _ => false,
                })
                .collect();
            match found.as_slice() {
                [] => {}
                [one] => return Some(*one),
                [..] => {
                    let text = format!("not supported: {name:?} to {}, which it has more than once with its class extensions, as the manual does not tell which is executed", self.class_name(k));
                    self.fail(&text);
                }
            }
        }
        None
    }

    /// The class which a class extension extends, if it is one and the class is in the run.
    fn extended(&self, class: usize) -> Option<usize> {
        match self.unit(class) {
            UnitMeta::Class { extends: Some(e), .. } => self.class(e),
            _ => None,
        }
    }

    /// The class for SUPER in a method: that which a class extension extends, as
    /// `class_for_super` of the interpreter.
    fn class_for_super(&mut self, program: usize) -> usize {
        let class = self.class_of_method(program);
        match self.unit(class).clone() {
            UnitMeta::Class { extends: Some(e), name, .. } => match self.class(&e) {
                Some(c) => c,
                None => self.fail(&format!("the class extension {name} extends {e}, which is not a class of this run")),
            },
            _ => class,
        }
    }

    /// INVOKE, as `invoke_by_name` of the interpreter. Gives the method to call, or [`DONE`].
    unsafe fn invoke(&mut self, program: usize, target: (u32, *const u8, u64, u32), name: &str, arguments: &[Arg], given: &Given) -> i32 {
        let (object, classes) = match target {
            (TO_CLASS, _, _, c) => {
                let c = self.text(c).to_string();
                let Some(class) = self.class(&c) else {
                    self.fail(&format!("not supported in a compiled program yet: {name:?} to {c}, a class of the class library"));
                };
                if let UnitMeta::Class { extends: Some(e), .. } = self.unit(class).clone() {
                    self.fail(&format!("{name:?} is sent to the class extension {c}, which gets no messages: its methods are those of {e} (17.3)"));
                }
                (self.class_object(class), self.hierarchy(class))
            }
            (TO_OBJECT, ptr, len, place) => {
                // "A null object handle is always taken to refer to the NilObject" (10.6.1).
                let Some(object) = self.object_in(ptr, len, place) else {
                    self.to_nil(arguments, given, name);
                    return DONE;
                };
                if self.objects.all[object].is_gone {
                    let text = format!("a method is invoked on {}, which refers to an object which \"finalize\" destroyed", self.text(place));
                    self.fail(&text);
                }
                let class = self.objects.all[object].class.expect("objects of Micro Focus have a class");
                (object, self.hierarchy(class))
            }
            _ => {
                let class = self.class_for_super(program);
                let mut classes = self.hierarchy(class);
                classes.remove(0);
                (*self.objects.current.last().expect("a method of Micro Focus has SELF"), classes)
            }
        };
        // "A class is guaranteed to be loaded and initialized by the time it receives its first
        // message" (11.4.2), the classes it inherits from first; then the INVOKE is executed
        // again, as in the interpreter's `invoke_by_name`.
        let uninitialized = classes.iter().rev().find(|&&k| !self.objects.initialized.contains(&k) && matches!(self.unit(k), UnitMeta::Class { initializes: true, .. }));
        if let Some(&class) = uninitialized {
            self.objects.initialized.push(class);
            self.load(class);
            return (2 * self.meta.programs.len() + class) as i32;
        }
        let is_class = self.objects.all[object].is_class;
        if let Some(method) = self.method_by_name(&classes, is_class, name) {
            return self.enter_method(method, object, given) as i32;
        }
        // A method of a class extension which no CALL registered (17.3).
        let unregistered = (0..self.meta.programs.len()).find(|&id| match self.unit(id) {
            UnitMeta::Method { name: n, is_factory, .. } if *is_factory == is_class && n.eq_ignore_ascii_case(name) => {
                let class = self.class_of_method(id);
                !self.objects.extensions.contains(&class) && self.extended(class).is_some_and(|k| classes.contains(&k))
            }
            _ => false,
        });
        if let Some(id) = unregistered {
            let extension = self.class_name(self.class_of_method(id));
            self.fail(&format!("{name:?} is a method of the class extension {extension}, which no CALL registered before it was invoked (17.3)"));
        }
        let class = self.objects.all[object].class.expect("objects of Micro Focus have a class");
        let what = if is_class { "the class object of" } else { "an object of" };
        let class_name = self.class_name(class);
        if !is_class && !self.has_base(class) {
            self.fail(&format!("not supported: {name:?} to {what} {class_name}, which has no method of this name and does not inherit from Base"));
        }
        let of_library = |all: &[&'static str]| all.iter().find(|m| m.eq_ignore_ascii_case(name)).copied();
        if let Some(m) = of_library(OF_BEHAVIOR).filter(|_| is_class).or_else(|| of_library(OF_BASE)) {
            self.of_library(program, m, object, arguments, given);
            return DONE;
        }
        let all = self.hierarchy(class);
        let Some(own) = self.method_by_name(&all, is_class, "doesNotUnderstand") else {
            self.fail(&format!("{what} {class_name} does not understand {name:?}, so Base stops the run"));
        };
        if let UnitMeta::Method { returns: true, .. } | UnitMeta::Method { has_parameters: true, .. } = self.unit(own) {
            self.fail(&format!("not supported: \"doesNotUnderstand\" of {class_name} with parameters or RETURNING, as the manual does not tell what it gets"));
        }
        if given.shape != GIVES_NOTHING {
            let text = format!(
                "not supported: {name:?}, which {what} {class_name} does not understand, with {} after RETURNING, as the manual does not tell what it gets after \"doesNotUnderstand\"",
                self.text(given.name)
            );
            self.fail(&text);
        }
        // Without the arguments.
        (self.enter_method(own, object, given) + self.meta.programs.len()) as i32
    }

    /// A message to the NilObject, as `to_nil` of the interpreter.
    unsafe fn to_nil(&mut self, arguments: &[Arg], given: &Given, name: &str) {
        let method = OF_NIL.iter().find(|m| m.eq_ignore_ascii_case(name)).copied();
        match method {
            Some("equal") => {
                let [other] = arguments else { self.fail("the method \"equal\" has one parameter") };
                if other.is_object == 0 {
                    let text = format!("the method \"equal\" compares with an object, but {} is not an object reference", self.text(other.name));
                    self.fail(&text);
                }
                let is_null = self.object_in(other.ptr, other.len, other.name).is_none();
                self.give_boolean("equal", given, is_null, "PIC 99 COMP-5");
            }
            Some("shallowCopy") => {
                if !arguments.is_empty() {
                    self.fail("the method \"shallowCopy\" has no parameters, but INVOKE has USING");
                }
                self.give_object("shallowCopy", given, None);
            }
            Some("storingObjects") => self.fail("not supported: \"storingObjects\" of the NilObject, as its page (clnill0b) does not tell what it gives back"),
            Some(m) => self.fail(&format!("not supported: {m:?} of the NilObject, which a null object reference refers to, as its page is not in the copies of the class library reference which are left")),
            None if OF_BASE.iter().chain(OF_BEHAVIOR).any(|m| m.eq_ignore_ascii_case(name)) => self.fail(&format!(
                "not supported: {name:?} to the NilObject, which a null object reference refers to, as the class library reference does not tell what it does with methods of Base and Behavior"
            )),
            None => self.fail(&format!("the NilObject, which a null object reference refers to, does not understand {name:?}, so Base stops the run")),
        }
    }

    /// Before a method is called, as `enter_by_name` of the interpreter: it is the method of
    /// the object until it comes back.
    fn enter_method(&mut self, id: usize, object: usize, given: &Given) -> usize {
        let UnitMeta::Method { name, returns, .. } = self.unit(id).clone() else { unreachable!("it is a method") };
        match (given.shape == GIVES_NOTHING, returns) {
            (false, false) => {
                let text = format!("the method {name:?} gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name));
                self.fail(&text);
            }
            (true, true) => self.fail(&format!("the method {name:?} gives something back, but INVOKE has no RETURNING")),
            _ => {}
        }
        self.load(self.class_of_method(id));
        self.objects.current.push(object);
        id
    }

    /// A method of Behavior or Base, as `of_library` of the interpreter.
    unsafe fn of_library(&mut self, program: usize, method: &str, object: usize, arguments: &[Arg], given: &Given) {
        let is_class = self.objects.all[object].is_class;
        let class = self.objects.all[object].class.expect("objects of Micro Focus have a class");
        let no_arguments = |ctx: &mut Ctx, m: &str| {
            if !arguments.is_empty() {
                ctx.fail(&format!("the method {m:?} has no parameters, but INVOKE has USING"));
            }
        };
        match method {
            "new" => {
                no_arguments(self, method);
                let made = self.new_object(class);
                self.give_object(method, given, Some(made));
            }
            "finalize" if !is_class => {
                no_arguments(self, method);
                self.objects.all[object].is_gone = true;
                self.give_object(method, given, None);
            }
            "class" if !is_class => {
                no_arguments(self, method);
                let made = self.class_object(class);
                self.give_object(method, given, Some(made));
            }
            "copy" | "basicCopy" if !is_class => {
                no_arguments(self, method);
                let (areas, data) = (self.objects.all[object].areas.clone(), self.objects.all[object].data.clone());
                self.objects.all.push(Instance { class: Some(class), areas, data, is_class: false, is_gone: false });
                let made = self.objects.all.len() - 1;
                self.give_object(method, given, Some(made));
            }
            "equal" => {
                let [other] = arguments else { self.fail(&format!("the method {method:?} has one parameter")) };
                if other.is_object == 0 {
                    let text = format!("the method {method:?} compares with an object, but {} is not an object reference", self.text(other.name));
                    self.fail(&text);
                }
                let is_same = self.object_in(other.ptr, other.len, other.name) == Some(object);
                self.give_boolean(method, given, is_same, "PIC 99 COMP-5");
            }
            "isClass" => {
                no_arguments(self, method);
                self.give_boolean(method, given, is_class, if is_class { "PIC 9 COMP-5" } else { "PIC 99 COMP-5" });
            }
            "initializeClass" if is_class => {
                no_arguments(self, method);
                if given.shape != GIVES_NOTHING {
                    let text = format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name));
                    self.fail(&text);
                }
            }
            "hash" => {
                no_arguments(self, method);
                self.give_integer(method, given, object as i32 + 1);
            }
            "respondsTo" if is_class => self.fail(&format!("not supported in a compiled program yet: {method:?}, which takes a CharacterArray")),
            "className" | "description" if !is_class => {
                no_arguments(self, method);
                self.name_for_people(method, class);
                self.fail(&format!("not supported in a compiled program yet: {method:?}, which gives a CharacterArray"));
            }
            "display" if !is_class => {
                no_arguments(self, method);
                if given.shape != GIVES_NOTHING {
                    let text = format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name));
                    self.fail(&text);
                }
                let name = self.name_for_people(method, class);
                self.write_out(program, format!("an instance of the class {name}").as_bytes());
            }
            _ => {
                let of = if OF_BEHAVIOR.contains(&method) && is_class { "Behavior" } else { "Base" };
                let why = match method {
                    "basicnew" | "Name" => ", whose page is not in the copies of the class library reference which are left",
                    "className" | "display" => ", for a class object, as the class library reference does not tell what it gives",
                    "description" => ", as the class library reference does not tell what it gives for a class object",
                    "implements" => ", as the class library reference does not tell whether the methods which an instance inherits count",
                    _ => "",
                };
                self.fail(&format!("not supported: the method {method:?} of {of} of the class library{why}"));
            }
        }
    }

    fn give_boolean(&mut self, method: &str, given: &Given, value: bool, picture: &str) {
        match given.shape {
            GIVES_BOOLEAN => unsafe { *given.ptr = value as u8 },
            GIVES_NOTHING => self.fail(&format!("the method {method:?} gives back {picture}, but INVOKE has no RETURNING")),
            _ => {
                let text = format!("the method {method:?} gives back {picture}, but {} is not described so", self.text(given.name));
                self.fail(&text);
            }
        }
    }

    fn give_object(&mut self, method: &str, given: &Given, object: Option<usize>) {
        match given.shape {
            GIVES_OBJECT => put(given.ptr, given.len, object),
            GIVES_NOTHING => self.fail(&format!("the method {method:?} gives back an object reference, but INVOKE has no RETURNING")),
            _ => {
                let text = format!("the method {method:?} gives back an object reference, but {} is not one", self.text(given.name));
                self.fail(&text);
            }
        }
    }

    fn give_integer(&mut self, method: &str, given: &Given, value: i32) {
        let bytes = match given.shape {
            GIVES_INTEGER => value.to_be_bytes(),
            GIVES_LITTLE_INTEGER => value.to_le_bytes(),
            GIVES_NOTHING => self.fail(&format!("the method {method:?} gives back PIC S9(9) COMP-5, but INVOKE has no RETURNING")),
            _ => {
                let text = format!("the method {method:?} gives back PIC S9(9) COMP-5, but {} is not described so", self.text(given.name));
                self.fail(&text);
            }
        };
        // SAFETY: the item has four bytes.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), given.ptr, 4) };
    }

    /// What "display" of the class library writes: where DISPLAY writes, without ending the line.
    fn write_out(&mut self, program: usize, characters: &[u8]) {
        let text = statements::written(characters);
        if self.uses_screen(program as u32) {
            return self.print_on_screen(program as u32, &text);
        }
        if let Err(e) = self.out.write_all(&text) {
            let _ = self.close_all();
            eprintln!("{e}");
            self.exit(3);
        }
    }

    /// The name of a class which the class library gives people, as `name_for_people` of the
    /// interpreter.
    fn name_for_people(&mut self, method: &str, class: usize) -> String {
        let UnitMeta::Class { name, word, .. } = self.unit(class).clone() else { unreachable!("it is a class") };
        if word.to_lowercase() != name {
            self.fail(&format!(
                "not supported: {method:?} of an object of {word}, whose file is {name:?}: whether the class library takes the name of CLASS-ID or that of the file, the manual does not tell"
            ));
        }
        name
    }
}

/// Where the current object has the data of the OBJECT or CLASS-OBJECT paragraph which is
/// program `unit`.
#[no_mangle]
pub extern "C" fn cbl_object_data(ctx: &mut Ctx, unit: u32) -> *mut u8 {
    let unit = ctx.extended_data(unit as usize).unwrap_or(unit as usize);
    let found = ctx.objects.current.last().and_then(|&o| {
        let object = &mut ctx.objects.all[o];
        object.data.iter().find(|d| d.0 == unit).map(|&(_, area)| object.areas[area].as_mut_ptr())
    });
    match found {
        Some(data) => data,
        None => ctx.fail("the data of an object is used outside of its methods"),
    }
}

/// SET of the object reference at `to` to that at `from`, or to null without it. With a class,
/// which is a text, the object has to be of it.
#[no_mangle]
pub unsafe extern "C" fn cbl_set_object(ctx: &mut Ctx, to: *mut u8, to_len: u64, to_name: u32, from: *const u8, from_len: u64, from_name: u32, class: u32) {
    let object = if from.is_null() { None } else { ctx.object_in(from, from_len, from_name) };
    if let (Some(o), true) = (object, class != crate::NONE) {
        let class = ctx.text(class).to_string();
        if !ctx.is_of(o, &class) {
            let text = format!("{} cannot refer to an object of {}, which is not {class} and does not inherit from it", ctx.text(to_name), ctx.name_of_object(o));
            ctx.fail(&text);
        }
    }
    put(to, to_len, object);
}

/// SET of the object reference at `to` to the class object of a class, whose name is a text.
#[no_mangle]
pub unsafe extern "C" fn cbl_set_class(ctx: &mut Ctx, to: *mut u8, to_len: u64, class: u32) {
    let name = ctx.text(class).to_string();
    let Some(c) = ctx.class(&name) else {
        ctx.fail(&format!("not supported in a compiled program yet: the class object of {name:?}, a class of the class library"));
    };
    let object = ctx.class_object(c);
    put(to, to_len, Some(object));
}

/// Whether two object references refer to the same object, or the first one to none if `b`
/// is null.
#[no_mangle]
pub unsafe extern "C" fn cbl_same(ctx: &mut Ctx, a: *const u8, a_len: u64, a_name: u32, b: *const u8, b_len: u64, b_name: u32) -> bool {
    let other = if b.is_null() { None } else { ctx.object_in(b, b_len, b_name) };
    ctx.object_in(a, a_len, a_name) == other
}

/// INVOKE in `program`: of the object at `target` with the name `target_name` for
/// [`TO_OBJECT`], of the class whose name is the text `target_name` for [`TO_CLASS`], or of
/// SUPER for [`TO_SUPER`]. The name of the method is at `method`. `given` is what is after
/// RETURNING, with its shape, `GIVES_` and the like. Gives the method which the program
/// calls with the arguments; that number and the number of programs to call it without them;
/// a class and twice that number, whose PROCEDURE DIVISION the program executes and then the
/// INVOKE again; or -1 if it was all done here.
#[no_mangle]
pub unsafe extern "C" fn cbl_invoke(
    ctx: &mut Ctx,
    program: u32,
    target_kind: u32,
    target: *const u8,
    target_len: u64,
    target_name: u32,
    method: *const u8,
    method_len: u64,
    is_national: bool,
    arguments: *const Arg,
    count: u64,
    given: *mut u8,
    given_len: u64,
    shape: u32,
    given_name: u32,
) -> i32 {
    let characters = bytes(method, method_len).to_vec();
    let characters = match is_national {
        true => cobaltite_runtime::characters_of_national(&characters).unwrap_or_else(|f| ctx.fault(f)),
        false => characters,
    };
    let name = String::from_utf8_lossy(&characters).trim_end_matches(' ').to_string();
    let arguments = if count == 0 { &[][..] } else { std::slice::from_raw_parts(arguments, count as usize) };
    let given = Given { ptr: given, len: given_len, shape, name: given_name };
    ctx.invoke(program as usize, (target_kind, target, target_len, target_name), &name, arguments, &given)
}

/// At the start of a method: SELF, and SELFCLASS if `selfclass` is not null, get the object it
/// was invoked on and its class object.
#[no_mangle]
pub unsafe extern "C" fn cbl_self(ctx: &mut Ctx, myself: *mut u8, len: u64, selfclass: *mut u8, selfclass_len: u64) {
    let object = *ctx.objects.current.last().expect("a method is invoked on an object");
    put(myself, len, Some(object));
    if !selfclass.is_null() {
        let class = ctx.objects.all[object].class.expect("objects of Micro Focus have a class");
        let made = ctx.class_object(class);
        put(selfclass, selfclass_len, Some(made));
    }
}

/// A method came back: its object is not the current one any more.
#[no_mangle]
pub extern "C" fn cbl_method_back(ctx: &mut Ctx) {
    ctx.objects.current.pop();
}

/// CALL of a program whose name is not that of one: of a class extension, by the file which
/// CLASS-CONTROL gives it, it registers its methods "with the OO runtime system" (17.3), as
/// `register_extension` of the interpreter. Gives whether it was one. `is_given` tells that the
/// CALL has USING or RETURNING.
#[no_mangle]
pub unsafe extern "C" fn cbl_extension(ctx: &mut Ctx, name: *const u8, len: u64, is_item: bool, is_given: bool) -> bool {
    let name = match is_item {
        true => crate::programs::name_in(name, len),
        false => String::from_utf8_lossy(bytes(name, len)).trim_matches([' ', '\0']).to_string(),
    };
    let lower = name.to_lowercase();
    let is_it = |p: &crate::ProgramMeta| matches!(&p.unit, UnitMeta::Class { name: n, extends: Some(_), .. } if *n == lower);
    let Some(id) = ctx.meta.programs.iter().position(is_it) else { return false };
    let UnitMeta::Class { name, extends: Some(e), .. } = ctx.unit(id).clone() else { unreachable!("it is a class extension") };
    if is_given {
        ctx.fail(&format!("not supported: CALL of the class extension {name} with USING or RETURNING, as the manual tells only that the CALL registers its methods"));
    }
    if ctx.class(&e).is_none() {
        ctx.fail(&format!("the class extension {name} extends {e}, which is not a class of this run"));
    }
    if !ctx.objects.extensions.contains(&id) {
        ctx.objects.extensions.push(id);
    }
    true
}
