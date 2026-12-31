//! Native OO COBOL of Micro Focus, as the interpreter's `objects` does it: objects, the class
//! object of each class, and INVOKE, which finds a method by its name when the program runs.
//! The program calls the method which [`cbl_invoke`] found itself, as it calls a program.
//!
//! An object reference has the number of its object from 1, in big-endian, and 0 for null, so
//! that the numbers are those of the interpreter, which "hash" gives.

use std::collections::HashMap;
use std::io::Write;

use cobaltite_runtime::objects::{self as library, delegated, dependent_method, Host as _, Left, Library, Text, DEPENDENT, OF_BASE, OF_BEHAVIOR, RAISING, SHAPE_OBJECT, SHAPE_POINTER, SHAPE_SIGNED, SHAPE_WHOLE};
use cobaltite_runtime::statements;

use crate::meta::UnitMeta;
use crate::{bytes, Ctx};

mod asking;
mod callbacks;
mod finalizing;
mod iterating;
mod sorted;
mod signals;
pub use asking::{cbl_ask_answer, ASK_CALL};
pub use callbacks::{cbl_left_arguments, LEFT_ARGUMENTS, LEFT_CALL};
pub use finalizing::FINALIZE_CALL;
pub use iterating::{cbl_iterate_answer, ITERATE_CALL};
pub use sorted::{cbl_sort_answer, SORT_CALL};
pub use signals::SIGNAL_CALL;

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
    /// Its connectors for the internal files of these paragraphs: the number in the metadata of each, and that of its own, in
    /// `Ctx::files` and `Meta::files`. An EXTERNAL file has the number in the metadata for all.
    files: Vec<(u32, u32)>,
    is_class: bool,
    /// "finalize" destroyed it.
    is_gone: bool,
    /// What an object of the class library which is not written in COBOL holds.
    library: Option<Library>,
}

#[derive(Default)]
pub(crate) struct Objects {
    all: Vec<Instance>,
    /// The class object of each class which has one.
    class_objects: HashMap<usize, usize>,
    /// The object of each method which has not come back, the last last, and the method.
    current: Vec<usize>,
    methods: Vec<usize>,
    /// For "whatdidntIUnderstand": each "doesNotUnderstand" which Base sent and which still runs,
    /// as the number of methods which had not come back with it, its object and the message, as
    /// in the interpreter.
    not_understood: Vec<(usize, usize, String)>,
    /// The class extensions which a CALL registered.
    extensions: Vec<usize>,
    /// The classes whose PROCEDURE DIVISION was executed, or is.
    initialized: Vec<usize>,
    /// The delegate of each object which "setDelegate" gave one (clbase1x), and the size of the
    /// object reference which it came in.
    delegates: HashMap<usize, (usize, u64)>,
    /// The exception handlers which "register" of the ExceptionManager stored: the object and
    /// its Callback.
    handlers: Vec<(usize, usize)>,
    /// The system exception handler which "setSystemHandler" set, as `system_handler` of the
    /// interpreter.
    system_handler: Option<Option<usize>>,
    /// The dependents of objects which inherit from Dependent (cldepn01), and the objects which
    /// sent "changed" or "deleted" on to them, while it goes on.
    dependents: library::Dependents,
    notifying: Vec<usize>,
    /// Where the arguments are of the call which the runtime gave the program to do, see
    /// [`LEFT_CALL`].
    left: Vec<std::ops::Range<usize>>,
    /// The sorts of SortedCollections which wait for methods written in COBOL, the last last.
    sortings: Vec<sorted::Sorting>,
    /// The collections which send "finalize" to the elements which "removeFirstandFinalize" or
    /// "removeLastandFinalize" removed, the last last.
    finalizings: Vec<finalizing::Finalizing>,
    /// The iterations over collections which wait for the methods of their Callbacks, the last last.
    iterations: Vec<iterating::Iterating>,
    /// The INVOKEs whose methods of the class library wait for methods written in COBOL.
    askings: asking::Askings,
    /// The components of the component framework of Base, and the signals which are being sent.
    components: cobaltite_runtime::components::Components,
    signalling: Vec<signals::Signalling>,
}

/// An argument of INVOKE, as the program gives it: where the item is, its name, what it is, in
/// bits of `SHAPE_*` of the class library, and how it is passed, [`BY_REFERENCE`] and the others.
#[repr(C)]
pub struct Arg {
    ptr: *mut u8,
    len: u64,
    name: u32,
    shape: u32,
    passing: u32,
}

/// How an argument of INVOKE is passed: BY CONTENT passes a copy, which the program made.
pub const BY_REFERENCE: u32 = 0;
pub const BY_CONTENT: u32 = 1;
pub const BY_VALUE: u32 = 2;
pub const OMITTED: u32 = 3;

/// What is after RETURNING of INVOKE: where the item is, null without RETURNING, and what it is,
/// in bits of `SHAPE_*` of the class library.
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
/// [MF] Intrinsic data, which INVOKE ... AS passes as the first argument, and the class as the
/// second (opfwin).
pub const TO_DATA: u32 = 3;

/// [`cbl_invoke`] did it all.
const DONE: i32 = -1;

fn put(ptr: *mut u8, len: u64, object: Option<usize>) {
    let n = object.map_or(0, |o| o as u64 + 1).to_be_bytes();
    let len = len as usize;
    // SAFETY: an object reference has at most eight bytes, which the program gives.
    unsafe { std::ptr::copy_nonoverlapping(n[8 - len..].as_ptr(), ptr, len) };
}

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
        self.hierarchy_of(class).unwrap_or_else(|text| self.fail(&text))
    }

    /// [MF] "Return a shallow copy of the receiver" (clbase03, clbase0d), of an object written in
    /// COBOL: object references in it refer to the same objects. It has connectors of its own, as an object at first; whether a
    /// file which the object has open is open there too, no page tells: UOO134.
    fn shallow_copy(&mut self, object: usize) -> Result<usize, String> {
        if let Some(&(_, open)) = self.objects.all[object].files.iter().find(|f| self.files[f.1 as usize].opened.is_open()) {
            library::copies_open_file(&self.meta.files[open as usize].name, library::Objects::unspecified(self))?;
        }
        let (class, areas, data) = (self.objects.all[object].class, self.objects.all[object].areas.clone(), self.objects.all[object].data.clone());
        let files = self.files_of_object(&data);
        self.objects.all.push(Instance { class, areas, data, files, is_class: false, is_gone: false, library: None });
        Ok(self.objects.all.len() - 1)
    }

    /// Connectors for the internal files of these paragraphs, for an object which is being made: each object "has its own file
    /// connector unless the EXTERNAL clause is specified" (`opclap` of Server Express 4.0 SP2), "initialized and not open"
    /// (HRLHLHCPRO01U962). Each has a copy of the metadata beside it, for all which go over both.
    fn files_of_object(&mut self, data: &[(usize, usize)]) -> Vec<(u32, u32)> {
        let mut files = Vec::new();
        for &(unit, _) in data {
            if !std::mem::replace(&mut self.loaded[unit], true) {
                self.load_external_files(unit);
            }
            // Those of other objects are behind the ones which the metadata describe.
            for described in 0..self.described_files {
                let meta = &self.meta.files[described];
                if meta.is_external || meta.program != unit as u32 {
                    continue;
                }
                let meta = meta.clone();
                self.files.push(crate::levels::fresh(&meta));
                self.meta.files.push(meta);
                files.push((described as u32, self.files.len() as u32 - 1));
            }
        }
        files
    }

    /// "finalize" of Base for an object of a class written in COBOL, as `destroy` of the interpreter.
    fn destroy(&mut self, object: usize) {
        let own: Vec<usize> = self.objects.all[object].files.iter().map(|f| f.1 as usize).collect();
        self.close_connectors(&own);
        self.objects.all[object].is_gone = true;
        self.objects.dependents.forget(object);
    }

    fn hierarchy_of(&self, class: usize) -> Result<Vec<usize>, String> {
        let mut out = vec![class];
        loop {
            let last = out[out.len() - 1];
            let UnitMeta::Class { name, parent, .. } = self.unit(last) else { unreachable!("it is a class") };
            // As `hierarchy` of the interpreter: the source of Base or Dependent is used when it
            // is in the run.
            let of_library = (parent == BASE || parent == DEPENDENT) && self.class(parent).is_none();
            if parent == ROOT || of_library || parent.is_empty() {
                return Ok(out);
            }
            match self.class(parent) {
                Some(c) if out.contains(&c) => return Err(format!("the class {name} inherits from itself")),
                Some(c) => out.push(c),
                None => return Err(format!("the class {name} inherits from {parent}, which is not a class of this run: classes of Java are not executed")),
            }
        }
    }

    fn is_of(&mut self, object: usize, class: &str) -> bool {
        if class == ROOT {
            return true;
        }
        // As `is_of` of the interpreter.
        let o = &self.objects.all[object];
        if let Some(l) = &o.library {
            return l.conforms(o.is_class, class);
        }
        let Some(c) = o.class else { return false };
        if self.is_behavior(object) {
            return library::class_object_conforms(class);
        }
        let hierarchy = self.hierarchy(c);
        let top = *hierarchy.last().expect("it has the class");
        let UnitMeta::Class { parent, .. } = self.unit(top) else { unreachable!("it is a class") };
        library::library_inherits(parent, class) || hierarchy.into_iter().any(|k| self.class_name(k) == class)
    }

    /// As `is_behavior` of the interpreter.
    fn is_behavior(&mut self, object: usize) -> bool {
        let o = &self.objects.all[object];
        if !o.is_class || o.library.is_some() {
            return o.is_class;
        }
        let Some(c) = o.class else { return false };
        let top = *self.hierarchy(c).last().expect("it has the class");
        let UnitMeta::Class { parent, .. } = self.unit(top) else { unreachable!("it is a class") };
        parent.is_empty() || library::library_inherits(parent, BASE)
    }

    fn name_of_object(&self, object: usize) -> String {
        match &self.objects.all[object] {
            Instance { library: Some(l), .. } => l.class().to_string(),
            o => o.class.map_or(ROOT.to_string(), |c| self.class_name(c)),
        }
    }

    /// The object which an object reference refers to.
    unsafe fn object_in(&mut self, ptr: *const u8, len: u64, name: u32) -> Option<usize> {
        self.object_at(ptr, len, name).unwrap_or_else(|text| self.fail(&text))
    }

    unsafe fn object_at(&self, ptr: *const u8, len: u64, name: u32) -> Result<Option<usize>, String> {
        let n = bytes(ptr, len).iter().fold(0u64, |n, b| n << 8 | *b as u64);
        match usize::try_from(n) {
            Ok(0) => Ok(None),
            Ok(n) if n <= self.objects.all.len() => Ok(Some(n - 1)),
            _ => Err(format!("{} does not refer to an object", self.text(name))),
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
        let files = self.files_of_object(&data);
        self.objects.all.push(Instance { class: Some(class), areas, data, files, is_class: false, is_gone: false, library: None });
        self.objects.all.len() - 1
    }

    /// The class object of a class, made when it is first needed, as `class_object` of the
    /// interpreter.
    fn class_object(&mut self, class: usize) -> usize {
        if let Some(&o) = self.objects.class_objects.get(&class) {
            return o;
        }
        let (areas, data) = self.data_of(class, &UnitMeta::Factory);
        let files = self.files_of_object(&data);
        self.objects.all.push(Instance { class: Some(class), areas, data, files, is_class: true, is_gone: false, library: None });
        let object = self.objects.all.len() - 1;
        self.objects.class_objects.insert(class, object);
        object
    }

    /// Whether the hierarchy of a class has Base or Dependent at its root, as `has_base` of the
    /// interpreter.
    fn has_base(&mut self, class: usize) -> bool {
        let top = *self.hierarchy(class).last().expect("it has the class");
        matches!(self.unit(top), UnitMeta::Class { parent, .. } if parent == BASE || parent == DEPENDENT)
    }

    /// Whether the hierarchy of a class has Dependent at its root.
    fn is_dependent(&mut self, class: usize) -> bool {
        let top = *self.hierarchy(class).last().expect("it has the class");
        matches!(self.unit(top), UnitMeta::Class { parent, .. } if parent == DEPENDENT)
    }

    fn class_of_method(&self, method: usize) -> usize {
        let unit = self.meta.programs[method].parent.expect("a method is in a factory or object definition");
        self.meta.programs[unit as usize].parent.expect("which is in a class") as usize
    }

    /// The method of this name, in any case, of the first of these classes which has one,
    /// itself or in a class extension of it which a CALL registered, as `method_by_name` of the
    /// interpreter.
    fn method_by_name(&mut self, classes: &[usize], is_class: bool, name: &str) -> Option<usize> {
        self.method_named(classes, is_class, name).unwrap_or_else(|text| self.fail(&text))
    }

    fn method_named(&self, classes: &[usize], is_class: bool, name: &str) -> Result<Option<usize>, String> {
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
                [one] => return Ok(Some(*one)),
                [..] => {
                    return Err(library::decide("UOO004", library::Objects::unspecified(self), format!("not supported: {name:?} to {}, which it has more than once with its class extensions, as the manual does not tell which is executed", self.class_name(k))));
                }
            }
        }
        Ok(None)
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
        // That of a SortedCollection again, after a method which it asked came back.
        if let Some(found) = self.sort_again() {
            return found;
        }
        // That of a collection which sends "finalize" to its elements, after the method of one
        // came back.
        if let Some(found) = self.finalize_again(program, given) {
            return found;
        }
        // That of an iterator method, after the method of its Callback came back.
        if let Some(found) = self.iterate_again(program, given) {
            return found;
        }
        // That of a method of the class library, after a method which it asked came back.
        self.ask_again();
        let (object, classes) = match target {
            (TO_DATA, ..) => {
                let done = library::to_data(&mut Call { ctx: self, program, given }, arguments, name);
                return self.left(program, None, 0, done.map(|_| None), target, name, arguments, given);
            }
            (TO_CLASS, _, _, c) => {
                let c = self.text(c).to_string();
                let Some(class) = self.class(&c) else {
                    let left = library::to_library_class(&mut Call { ctx: self, program, given }, &c, arguments, name);
                    return self.left(program, None, target.2, left, target, name, arguments, given);
                };
                if let UnitMeta::Class { extends: Some(e), .. } = self.unit(class).clone() {
                    self.fail(&format!("{name:?} is sent to the class extension {c}, which gets no messages: its methods are those of {e} (17.3)"));
                }
                (self.class_object(class), self.hierarchy(class))
            }
            (TO_OBJECT, ptr, len, place) => {
                // "A null object handle is always taken to refer to the NilObject" (10.6.1).
                let Some(object) = self.object_in(ptr, len, place) else {
                    let done = library::to_nil(&mut Call { ctx: self, program, given }, arguments, name);
                    return self.left(program, None, len, done.map(|_| None), target, name, arguments, given);
                };
                if self.objects.all[object].is_gone {
                    let text = format!("a method is invoked on {}, which refers to an object which \"finalize\" destroyed", self.text(place));
                    self.fail(&text);
                }
                if self.objects.all[object].library.is_some() {
                    let left = library::to_library(&mut Call { ctx: self, program, given }, object, arguments, name);
                    return self.left(program, Some(object), len, left, target, name, arguments, given);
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
        self.dispatch(program, object, classes, target, name, arguments, given, &[])
    }

    /// The method of `classes` by its name, for `object`, as `dispatch` of the interpreter;
    /// `delegators` are the objects whose delegate it is.
    #[allow(clippy::too_many_arguments, reason = "As invoke, with the objects which delegated it.")]
    unsafe fn dispatch(&mut self, program: usize, object: usize, classes: Vec<usize>, target: (u32, *const u8, u64, u32), name: &str, arguments: &[Arg], given: &Given, delegators: &[usize]) -> i32 {
        // "A class is guaranteed to be loaded and initialized by the time it receives its first
        // message" (11.4.2), the classes it inherits from first; then the INVOKE is executed
        // again, as in the interpreter's `invoke_by_name`.
        let uninitialized = classes.iter().rev().find(|&&k| !self.objects.initialized.contains(&k) && matches!(self.unit(k), UnitMeta::Class { initializes: true, .. }));
        if let Some(&class) = uninitialized {
            return self.initialize(class);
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
        if let Some(m) = of_library(OF_BEHAVIOR).filter(|_| is_class).or_else(|| of_library(OF_BASE)).or_else(|| of_library(RAISING)).or_else(|| of_library(cobaltite_runtime::components::NOT_ON_THE_PAGE)) {
            return self.of_library(program, m, object, target, arguments, given);
        }
        if let Some(method) = dependent_method(name).filter(|_| !is_class) {
            if self.is_dependent(class) {
                return self.of_dependent(program, method, object, target, arguments, given);
            }
        }
        let all = self.hierarchy(class);
        let own = self.method_by_name(&all, is_class, "doesNotUnderstand");
        if let Some(&(delegate, size)) = self.objects.delegates.get(&object) {
            let super_sent = target.0 != TO_CLASS && target.0 != TO_OBJECT && delegators.is_empty();
            let delegators = [delegators, &[object]].concat();
            let to = delegated::<String>(delegate, own.is_some(), super_sent, &delegators, name, what, &class_name).unwrap_or_else(|text| self.fail(&text));
            if self.objects.all[to].is_gone {
                self.fail(&format!("{name:?} is delegated to an object which \"finalize\" destroyed"));
            }
            if self.objects.all[to].library.is_some() {
                let left = library::to_library(&mut Call { ctx: self, program, given }, to, arguments, name);
                return self.left(program, Some(to), size, left, target, name, arguments, given);
            }
            let classes = self.hierarchy(self.objects.all[to].class.expect("objects of Micro Focus have a class"));
            return self.dispatch(program, to, classes, target, name, arguments, given, &delegators);
        }
        let Some(own) = own else {
            self.fail(&format!("{what} {class_name} does not understand {name:?}, so Base stops the run"));
        };
        if let UnitMeta::Method { returns: true, .. } | UnitMeta::Method { has_parameters: true, .. } = self.unit(own) {
            self.fail(&library::decide("UOO002", library::Objects::unspecified(&*self), format!("not supported: \"doesNotUnderstand\" of {class_name} with parameters or RETURNING, as the manual does not tell what it gets")));
        }
        if !given.ptr.is_null() {
            let text = library::decide("UOO003", library::Objects::unspecified(&*self), format!(
                "not supported: {name:?}, which {what} {class_name} does not understand, with {} after RETURNING, as the manual does not tell what it gets after \"doesNotUnderstand\"",
                self.text(given.name)
            ));
            self.fail(&text);
        }
        // Without the arguments. It can ask for the message with "whatdidntIUnderstand" (clbase25).
        self.objects.not_understood.push((self.objects.current.len() + 1, object, name.to_string()));
        (self.enter_method(own, object, given) + self.meta.programs.len()) as i32
    }

    /// [MF] The PROCEDURE DIVISION of a class is about to be executed, as `initialize` of the interpreter: that of a class with
    /// a CLASS-OBJECT paragraph is a method of its class object. Gives what [`cbl_invoke`] gives for it.
    fn initialize(&mut self, class: usize) -> i32 {
        self.objects.initialized.push(class);
        let is_it = |id: &usize| matches!(self.unit(*id), UnitMeta::Method { name, .. } if name == cobaltite_runtime::objects::CLASS_INITIALIZATION) && self.class_of_method(*id) == class;
        let code = (0..self.meta.programs.len()).find(is_it);
        match code {
            Some(code) => {
                let object = self.class_object(class);
                self.push_method(code, object);
            }
            None => {
                self.load(class);
            }
        }
        (2 * self.meta.programs.len() + class) as i32
    }

    /// What a method of the class library did, and what it leaves to the program, which
    /// executes methods written in COBOL: Callback, entryCallback and the ExceptionManager are
    /// done in [`callbacks`], SortedCollection in [`sorted`]; `object` is that which got the
    /// message, by an object reference of `size` bytes.
    unsafe fn left(&mut self, program: usize, object: Option<usize>, size: u64, left: Result<Option<Left>, String>, target: (u32, *const u8, u64, u32), name: &str, arguments: &[Arg], given: &Given) -> i32 {
        if let Ok(Some(Left::Dependent(method))) = left {
            return self.of_dependent(program, method, object.expect("an object of the class library got it"), target, arguments, given);
        }
        let done = match left {
            Ok(None) => Ok(DONE),
            Err(text) => Err(text),
            Ok(Some(Left::Callbacks { is_callback })) => self.to_callbacks(program, is_callback, arguments, name, given),
            Ok(Some(Left::Callback)) => self.to_callback(program, object.expect("a Callback got it"), arguments, name, given),
            Ok(Some(Left::ExceptionManager)) => self.to_exception_manager(program, arguments, name, given),
            Ok(Some(Left::Sorted)) => self.to_sorted(program, object.expect("a SortedCollection got it"), size, arguments, name, given),
            Ok(Some(Left::Finalize { elements, removed })) => self.finalize_elements(program, object.expect("a collection got it"), elements, removed, given),
            Ok(Some(Left::Sort { collection, elements })) => self.sort_into(program, collection, if object.is_some() { size } else { given.len }, cobaltite_runtime::objects::Sorter::sorting(elements)),
            Ok(Some(Left::Iterate(iteration))) => self.iterate(program, size, iteration, given),
            Ok(Some(Left::QuitIteration)) => self.quit_iteration(object.expect("a collection got it")),
            Ok(Some(Left::Dependent(_))) => unreachable!("it is done above"),
        };
        // A method written in COBOL which the class library asked, see `asking`.
        let done = self.asked(done, size, name);
        done.unwrap_or_else(|text| self.fail(&text))
    }

    /// Before a method is called, as `enter_by_name` of the interpreter: it is the method of
    /// the object until it comes back.
    fn enter_method(&mut self, id: usize, object: usize, given: &Given) -> usize {
        let UnitMeta::Method { name, returns, .. } = self.unit(id).clone() else { unreachable!("it is a method") };
        match (given.ptr.is_null(), returns) {
            (false, false) => {
                let text = format!("the method {name:?} gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name));
                self.fail(&text);
            }
            (true, true) => self.fail(&format!("the method {name:?} gives something back, but INVOKE has no RETURNING")),
            _ => {}
        }
        self.push_method(id, object);
        id
    }

    /// A method is called on an object: it is the method of the object until it comes back.
    fn push_method(&mut self, id: usize, object: usize) {
        self.load(self.class_of_method(id));
        self.objects.current.push(object);
        self.objects.methods.push(id);
    }

    /// A method of Behavior or Base, as `of_library` of the interpreter, for an INVOKE of
    /// `target`. Gives what [`cbl_invoke`] gives.
    /// A method of Dependent for an object which inherits from it, as `of_dependent` of the
    /// interpreter.
    unsafe fn of_dependent(&mut self, program: usize, method: &'static str, object: usize, target: (u32, *const u8, u64, u32), arguments: &[Arg], given: &Given) -> i32 {
        if method == "getDependents" {
            self.fail(&library::get_dependents_refused(method));
        }
        if !given.ptr.is_null() {
            let text = format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name));
            self.fail(&text);
        }
        if let Some(a) = arguments.iter().find(|a| a.shape & SHAPE_OBJECT == 0) {
            let text = format!("the method {method:?} takes an object, but {} is not an object reference", self.text(a.name));
            self.fail(&text);
        }
        match method {
            "removeDependencies" => {
                if !arguments.is_empty() {
                    self.fail(&format!("the method {method:?} has no parameters, but INVOKE has USING"));
                }
                self.objects.dependents.remove_all(object);
                DONE
            }
            "addDependent" | "removeDependent" => {
                let [dependent] = arguments else { self.fail(&format!("the method {method:?} has one parameter")) };
                let found = self.object_in(dependent.ptr, dependent.len, dependent.name);
                let name = self.text(dependent.name).to_string();
                if method == "removeDependent" {
                    if let Some(d) = found {
                        self.objects.dependents.remove(object, d);
                    }
                    return DONE;
                }
                let Some(d) = found else {
                    self.fail(&format!("not supported: \"addDependent\" with {name}, which is null, as the NilObject would then get \"addAssociate\" (dependnt.cbl of Personal COBOL 1.1)"));
                };
                if self.objects.all[d].is_gone {
                    self.fail(&format!("\"addDependent\" with {name}, which refers to an object which \"finalize\" destroyed"));
                }
                if let Some(l) = &self.objects.all[d].library {
                    // Of the class library, the collections, CharacterArray, ByteArray, Callback
                    // and entryCallback inherit "addAssociate" from Dependent.
                    if !l.is_dependent() {
                        let what = if self.objects.all[d].is_class { "the class object of" } else { "an object of" };
                        let text = library::not_associate(what, l.class());
                        self.fail(&text);
                    }
                    self.objects.dependents.add(object, d);
                    return DONE;
                }
                let of = self.objects.all[d].class.expect("objects of Micro Focus have a class");
                if self.objects.all[d].is_class || !self.is_dependent(of) {
                    let what = if self.objects.all[d].is_class { "the class object of" } else { "an object of" };
                    let text = library::not_associate(what, &self.class_name(of));
                    self.fail(&text);
                }
                self.objects.dependents.add(object, d);
                DONE
            }
            _ => {
                let to = self.objects.dependents.notified(object, method, arguments.len(), &self.objects.notifying).unwrap_or_else(|text| self.fail(&text));
                let Some(d) = to else { return DONE };
                self.objects.notifying.push(object);
                // An object of the class library has no method of this name of its own: that of
                // Dependent sends it on to its dependents.
                let done = match self.objects.all[d].library.is_some() {
                    true => self.of_dependent(program, method, d, target, arguments, given),
                    false => {
                        let classes = self.hierarchy(self.objects.all[d].class.expect("objects of Micro Focus have a class"));
                        self.dispatch(program, d, classes, target, method, arguments, given, &[])
                    }
                };
                self.objects.notifying.pop();
                done
            }
        }
    }

    unsafe fn of_library(&mut self, program: usize, method: &str, object: usize, target: (u32, *const u8, u64, u32), arguments: &[Arg], given: &Given) -> i32 {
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
                self.give_object(program, method, given, Some(made));
            }
            "finalize" if !is_class => {
                no_arguments(self, method);
                self.destroy(object);
                self.give_object(program, method, given, None);
            }
            "class" if !is_class => {
                no_arguments(self, method);
                let made = self.class_object(class);
                self.give_object(program, method, given, Some(made));
            }
            "copy" | "basicCopy" if !is_class => {
                no_arguments(self, method);
                if self.objects.delegates.contains_key(&object) {
                    self.fail(&format!("not supported: {method:?} of an object which has a delegate, as no page tells whether the copy has it too"));
                }
                if self.objects.dependents.has_any(object) {
                    self.fail(&format!("not supported: {method:?} of an object which has dependents or is one, as no page tells whether the copy has them too"));
                }
                let made = self.shallow_copy(object).unwrap_or_else(|text| self.fail(&text));
                self.give_object(program, method, given, Some(made));
            }
            "equal" => {
                let [other] = arguments else { self.fail(&format!("the method {method:?} has one parameter")) };
                if other.shape & SHAPE_OBJECT == 0 {
                    let text = format!("the method {method:?} compares with an object, but {} is not an object reference", self.text(other.name));
                    self.fail(&text);
                }
                let is_same = self.object_in(other.ptr, other.len, other.name) == Some(object);
                self.give_boolean(program, method, given, is_same, "PIC 99 COMP-5");
            }
            // "Specify an object (aDelegate) that acts as the delegate for this object if the
            // message is not understood" (clbase1x); "Remove any delegate for this object"
            // (clbase1r).
            "setDelegate" | "removeDelegate" => {
                if !given.ptr.is_null() {
                    let text = format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name));
                    self.fail(&text);
                }
                if method == "removeDelegate" {
                    no_arguments(self, method);
                    self.objects.delegates.remove(&object);
                } else {
                    let [delegate] = arguments else { self.fail(&format!("the method {method:?} has one parameter")) };
                    if delegate.shape & SHAPE_OBJECT == 0 {
                        let text = format!("the method {method:?} takes an object, but {} is not an object reference", self.text(delegate.name));
                        self.fail(&text);
                    }
                    let Some(d) = self.object_in(delegate.ptr, delegate.len, delegate.name) else {
                        let text = library::decide("UOO005", library::Objects::unspecified(&*self), format!("not supported: \"setDelegate\" with {}, which is null, as the page does not tell whether it removes the delegate or makes the NilObject one", self.text(delegate.name)));
                        self.fail(&text);
                    };
                    self.objects.delegates.insert(object, (d, delegate.len));
                }
            }
            // "Change references to this object to point to lnkObject and vice versa" (clbase04), as
            // in the interpreter.
            "becomes" => {
                if !given.ptr.is_null() {
                    let text = format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name));
                    self.fail(&text);
                }
                let [other] = arguments else { self.fail(&format!("the method {method:?} has one parameter")) };
                if other.shape & SHAPE_OBJECT == 0 {
                    let text = format!("the method {method:?} takes an object, but {} is not an object reference", self.text(other.name));
                    self.fail(&text);
                }
                let found = self.object_in(other.ptr, other.len, other.name);
                let objects = &self.objects;
                let of = |x: usize| library::Becoming {
                    is_class: objects.all[x].is_class,
                    is_gone: objects.all[x].is_gone,
                    has_delegate: objects.delegates.contains_key(&x),
                    has_handler: objects.handlers.iter().any(|&(h, _)| h == x),
                    has_dependents: objects.dependents.has_any(x),
                    is_executing: objects.current.contains(&x),
                };
                let name = self.text(other.name).to_string();
                if let Some(why) = library::becomes_refused(library::Objects::unspecified(&*self), of(object), found.map(of), &name) {
                    self.fail(&why);
                }
                self.objects.all.swap(object, found.expect("it is not null"));
            }
            "isClass" => {
                no_arguments(self, method);
                self.give_boolean(program, method, given, is_class, if is_class { "PIC 9 COMP-5" } else { "PIC 99 COMP-5" });
            }
            "initializeClass" if is_class => {
                no_arguments(self, method);
                if !given.ptr.is_null() {
                    let text = format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name));
                    self.fail(&text);
                }
            }
            "hash" => {
                no_arguments(self, method);
                self.give_integer(program, method, given, object as i32 + 1);
            }
            "respondsTo" if is_class => {
                let [message] = arguments else { self.fail(&format!("the method {method:?} has one parameter")) };
                let characters = library::string_of(&*self, method, Text::CharacterArray, message).unwrap_or_else(|text| self.fail(&text));
                let asked = self.decoded_name(&characters, |c| format!("the name which {} gives to \"respondsTo\"", c.text(message.name))).trim_end_matches(' ').to_string();
                let classes = self.hierarchy(class);
                let is_library = |all: &[&str]| all.iter().any(|m| m.eq_ignore_ascii_case(&asked));
                let responds = self.method_by_name(&classes, true, &asked).is_some() || is_library(OF_BEHAVIOR) || is_library(OF_BASE);
                self.give_boolean(program, method, given, responds, "PIC 99 COMP-5");
            }
            "basicnew" => {
                no_arguments(self, method);
                let made = self.new_object(class);
                self.give_object(program, method, given, Some(made));
            }
            // The name of the class, of Behavior for a class object (clbeha0i) and of Base for an
            // object (clbase06), and the description of an object (clbase0j), as CharacterArrays.
            "Name" => {
                no_arguments(self, method);
                let name = self.name_for_people(method, class);
                let bytes = self.in_source(method, &name);
                self.give_characters(program, method, given, bytes);
            }
            "className" if !is_class => {
                no_arguments(self, method);
                let name = self.name_for_people(method, class);
                let bytes = self.in_source(method, &name);
                self.give_characters(program, method, given, bytes);
            }
            "description" => {
                no_arguments(self, method);
                let name = self.name_for_people(method, class);
                let bytes = self.in_source(method, &library::description_of(&name, is_class));
                self.give_characters(program, method, given, bytes);
            }
            // "display" and "displayRecursion", "size" and "sizeInBytes", "implements",
            // "CompatibilityError", "malloc" and "dealloc", as in the interpreter.
            "display" | "displayRecursion" => {
                no_arguments(self, method);
                if !given.ptr.is_null() {
                    let text = format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name));
                    self.fail(&text);
                }
                let name = self.name_for_people(method, class);
                let description = library::description_of(&name, is_class);
                let text = if method == "display" { description } else { library::recursion_of(&description) };
                let bytes = self.in_source(method, &text);
                self.write_out(program, &bytes);
            }
            "size" | "sizeInBytes" => {
                no_arguments(self, method);
                let done = Call { ctx: self, program, given }.give_word(method, library::OBJECT_HANDLE_SIZE);
                done.unwrap_or_else(|text| self.fail(&text));
            }
            "implements" if is_class => {
                let [message] = arguments else { self.fail(&format!("the method {method:?} has one parameter")) };
                let characters = library::string_of(&*self, method, Text::CharacterArray, message).unwrap_or_else(|text| self.fail(&text));
                let asked = self.decoded_name(&characters, |c| format!("the name which {} gives to \"implements\"", c.text(message.name))).trim_end_matches(' ').to_string();
                if self.objects.extensions.iter().any(|&e| self.extended(e) == Some(class)) {
                    let text = library::implements_refused(&self.class_name(class));
                    self.fail(&text);
                }
                let implements = self.method_by_name(&[class], false, &asked).is_some();
                self.give_boolean(program, method, given, implements, "PIC 99 COMP-5");
            }
            "CompatibilityError" => {
                no_arguments(self, method);
                let done = self.raise_number(program, method, object, target, library::INCOMPATIBLE, given);
                return done.unwrap_or_else(|text| self.fail(&text));
            }
            "malloc" => {
                let [size] = arguments else { self.fail(&format!("the method {method:?} takes the size in PIC 9(9) COMP-5")) };
                if !(size.len == 4 && size.shape & SHAPE_WHOLE != 0 && size.shape & SHAPE_SIGNED == 0) {
                    let text = format!("the method {method:?} takes the size in PIC 9(9) COMP-5, but {} is not described so", self.text(size.name));
                    self.fail(&text);
                }
                if given.ptr.is_null() {
                    self.fail(&format!("the method {method:?} gives back a POINTER, but INVOKE has no RETURNING"));
                }
                if given.shape & SHAPE_POINTER == 0 {
                    let text = format!("the method {method:?} gives back a POINTER, but {} is not one", self.text(given.name));
                    self.fail(&text);
                }
                let asked = callbacks::integer_of(size) as u32;
                match self.allocate(cobaltite_runtime::Decimal::new(library::malloc_size(asked) as i128, 0)) {
                    Some((_, _, address)) => {
                        self.storage.addresses.is_of(address, cobaltite_runtime::pointer::Origin::ClassLibrary, None, false);
                        let done = Call { ctx: self, program, given }.give_address(method, address);
                        done.unwrap_or_else(|text| self.fail(&text));
                    }
                    None => {
                        let done = self.raise_number(program, method, object, target, library::NO_MEMORY, given);
                        return done.unwrap_or_else(|text| self.fail(&text));
                    }
                }
            }
            "dealloc" => {
                let [pointer] = arguments else { self.fail(&format!("the method {method:?} takes a POINTER")) };
                if pointer.shape & SHAPE_POINTER == 0 {
                    let text = format!("the method {method:?} takes a POINTER, but {} is not one", self.text(pointer.name));
                    self.fail(&text);
                }
                if !given.ptr.is_null() {
                    let text = format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name));
                    self.fail(&text);
                }
                let is_little = self.meta.programs[program].rules.is_little_endian;
                // SAFETY: the program gives where the POINTER is and how long it is.
                let address = cobaltite_runtime::pointer::Pointer { is_little, of_program: false }.get(unsafe { bytes(pointer.ptr, pointer.len) });
                if self.give_back(address).is_none() {
                    let text = library::dealloc_refused(self.text(pointer.name));
                    self.fail(&text);
                }
            }
            // The message for which Base sent "doesNotUnderstand" to a method which still runs, as in
            // the interpreter.
            "whatdidntIUnderstand" => {
                no_arguments(self, method);
                let running = self.objects.not_understood.last().filter(|n| n.1 == object).map(|n| n.2.clone());
                match cobaltite_runtime::objects::not_understood(library::Objects::unspecified(&*self), running.as_deref()) {
                    Ok(message) => {
                        let bytes = self.in_source(method, &message);
                        self.give_characters(program, method, given, bytes);
                    }
                    Err(text) => self.fail(&text),
                }
            }
            m if cobaltite_runtime::components::SIGNALLING.contains(&m) => {
                return self.to_component(program, m, object, arguments, given).unwrap_or_else(|text| self.fail(&text));
            }
            // The methods which answer false, "isMetaClass", "doIdleProcessing", those which do
            // nothing, "species", "baseClass", "superclass" and "isTypeOf", "isSubclass" and
            // "isimmediatesubclass", as in the interpreter.
            m if library::ANSWERING_FALSE.contains(&m) => {
                no_arguments(self, method);
                self.give_boolean(program, method, given, false, "PIC 99 COMP-5");
            }
            "isMetaClass" => {
                no_arguments(self, method);
                self.give_boolean(program, method, given, is_class, "PIC 99 COMP-5");
            }
            "doIdleProcessing" => {
                no_arguments(self, method);
                self.give_boolean(program, method, given, true, "PIC 99 COMP-5");
            }
            "prepareToBeSaved" | "readyForApplicationStart" | "initializeClassExtension" if method != "initializeClassExtension" || is_class => {
                no_arguments(self, method);
                if !given.ptr.is_null() {
                    let text = format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name));
                    self.fail(&text);
                }
            }
            "species" if !is_class => {
                no_arguments(self, method);
                let made = self.class_object(class);
                self.give_object(program, method, given, Some(made));
            }
            "baseClass" if is_class => {
                no_arguments(self, method);
                self.give_object(program, method, given, Some(object));
            }
            "superclass" if is_class => {
                no_arguments(self, method);
                let Some(&parent) = self.hierarchy(class).get(1) else {
                    let name = self.class_name(class);
                    self.fail(&format!("not supported: \"superclass\" of {name}, which inherits from Base, which is not a class written in COBOL"));
                };
                let made = self.class_object(parent);
                self.give_object(program, method, given, Some(made));
            }
            "isTypeOf" | "isSubclass" | "isimmediatesubclass" if is_class == (method != "isTypeOf") => {
                let [asked] = arguments else { self.fail(&format!("the method {method:?} has one parameter")) };
                if asked.shape & SHAPE_OBJECT == 0 {
                    let text = format!("the method {method:?} takes a class, but {} is not an object reference", self.text(asked.name));
                    self.fail(&text);
                }
                let k = self.object_in(asked.ptr, asked.len, asked.name).filter(|&o| self.objects.all[o].is_class).and_then(|o| self.objects.all[o].class);
                let Some(k) = k else {
                    let text = format!("not supported: {method:?} with {}, which is not the class object of a class written in COBOL", self.text(asked.name));
                    self.fail(&text);
                };
                let classes = self.hierarchy(class);
                let is = match method {
                    "isTypeOf" => classes.contains(&k),
                    "isSubclass" => classes[1..].contains(&k),
                    _ => classes.get(1) == Some(&k),
                };
                self.give_boolean(program, method, given, is, "PIC 99 COMP-5");
            }
            // The exception handlers are methods written in COBOL, which the ExceptionManager
            // registers, as `raise_exception` of the interpreter.
            "raiseException" | "raiseExceptionWithTextCollection" => {
                let done = self.raise_exception(program, method, object, target, arguments, given);
                return done.unwrap_or_else(|text| self.fail(&text));
            }
            // "isDBCSEnvironment" by the rule run.dbcs-environment, as in the interpreter.
            "isDBCSEnvironment" => {
                no_arguments(self, method);
                match library::dbcs_environment(self.meta.programs[program].rules.dbcs_environment, "Base") {
                    Ok(is) => self.give_boolean(program, method, given, is, "PIC 99 COMP-5"),
                    Err(text) => self.fail(&text),
                }
            }
            _ => {
                let of = if OF_BEHAVIOR.contains(&method) && is_class { "Behavior" } else { "Base" };
                let text = library::not_executed(library::Objects::unspecified(&*self), method, of);
                self.fail(&text);
            }
        }
        DONE
    }

    /// True or false, see `give_boolean` of the class library in cobaltite-runtime.
    fn give_boolean(&mut self, program: usize, method: &str, given: &Given, value: bool, picture: &str) {
        let done = Call { ctx: self, program, given }.give_boolean(method, value, picture);
        done.unwrap_or_else(|text| self.fail(&text))
    }

    /// An object reference, see `give_object` of the class library in cobaltite-runtime.
    fn give_object(&mut self, program: usize, method: &str, given: &Given, object: Option<usize>) {
        let done = Call { ctx: self, program, given }.give_object(method, object);
        done.unwrap_or_else(|text| self.fail(&text))
    }

    /// A new CharacterArray with these characters.
    fn give_characters(&mut self, program: usize, method: &str, given: &Given, characters: Vec<u8>) {
        let made = library::Make::new_library(self, Library::Characters(characters, Text::CharacterArray), false);
        self.give_object(program, method, given, Some(made));
    }

    /// PIC S9(9) COMP-5, see `give_integer` of the class library in cobaltite-runtime.
    fn give_integer(&mut self, program: usize, method: &str, given: &Given, value: i32) {
        let done = Call { ctx: self, program, given }.give_integer(method, value);
        done.unwrap_or_else(|text| self.fail(&text))
    }

    /// What "display" of the class library writes: where DISPLAY writes, without ending the line.
    fn write_out(&mut self, program: usize, characters: &[u8]) {
        let text = statements::written(characters);
        if self.uses_screen(program as u32) {
            return self.print_on_screen(program as u32, &text);
        }
        if let Err(e) = self.out.write_all(&text) {
            self.close_after_failure();
            eprintln!("{e}");
            self.exit_failed(&cobaltite_runtime::end_of_run::io_text(&e));
        }
    }

    /// The name of a class which the class library gives people, as `name_for_people` of the
    /// interpreter.
    fn name_for_people(&mut self, method: &str, class: usize) -> String {
        let UnitMeta::Class { name, word, .. } = self.unit(class).clone() else { unreachable!("it is a class") };
        if word.to_lowercase() != name {
            self.fail(&library::decide("UOO006", library::Objects::unspecified(&*self), format!(
                "not supported: {method:?} of an object of {word}, whose file is {name:?}: whether the class library takes the name of CLASS-ID or that of the file, the manual does not tell"
            )));
        }
        name
    }

    /// The bytes of a text with a name which the class library gives the program, in the encoding of the source, as the
    /// interpreter's `in_source`.
    fn in_source(&mut self, method: &str, text: &str) -> Vec<u8> {
        let encoding = self.meta.source_encoding.as_deref();
        library::text_in_encoding(method, cobaltite_core::util::encode_with(text, encoding), encoding).unwrap_or_else(|why| self.fail(&why))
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

/// The number of the connector which the current object has for an internal file, `file` in the metadata, of the OBJECT or
/// CLASS-OBJECT paragraph which is program `unit`.
#[no_mangle]
pub extern "C" fn cbl_object_file(ctx: &mut Ctx, unit: u32, file: u32) -> u32 {
    let object = ctx.objects.current.last().map(|&o| &ctx.objects.all[o]);
    match object.and_then(|o| o.files.iter().find(|f| f.0 == file)) {
        Some(&(_, own)) => own,
        None => ctx.fail(&format!("a file of {} is used outside of the methods of an object", ctx.meta.programs[unit as usize].name)),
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
            let is_class_object = ctx.is_behavior(o);
            let text = library::does_not_conform(ctx.text(to_name), &ctx.name_of_object(o), is_class_object, &class);
            ctx.fail(&text);
        }
    }
    ctx.undefined.defines(to, to_len);
    put(to, to_len, object);
}

/// SET of the object reference at `to` to the class object of a class, whose name is a text.
#[no_mangle]
pub unsafe extern "C" fn cbl_set_class(ctx: &mut Ctx, to: *mut u8, to_len: u64, class: u32) {
    let name = ctx.text(class).to_string();
    let object = match ctx.class(&name) {
        Some(c) => ctx.class_object(c),
        None => library::class_object(ctx, &name).unwrap_or_else(|text| ctx.fail(&text)),
    };
    ctx.undefined.defines(to, to_len);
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
/// SUPER for [`TO_SUPER`]. The name of the method is at `method`, in the encoding of the source or
/// national; bytes which are no character of it end the run, as the text `method_name` says where
/// the name is. `given` is what is after
/// RETURNING, null without RETURNING, with its shape, bits of `SHAPE_*`. Gives the method which the program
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
    method_name: u32,
    arguments: *const Arg,
    count: u64,
    given: *mut u8,
    given_len: u64,
    shape: u32,
    given_name: u32,
) -> i32 {
    let name = ctx.name_of_maybe_national(bytes(method, method_len).to_vec(), is_national, |c| c.text(method_name).to_string());
    let name = name.trim_end_matches(' ').to_string();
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
    ctx.objects.methods.pop();
    let depth = ctx.objects.current.len();
    ctx.objects.not_understood.retain(|n| n.0 <= depth);
}

/// CALL of a program whose name is not that of one: of a class extension, by the file which
/// CLASS-CONTROL gives it, it registers its methods "with the OO runtime system" (17.3), as
/// `register_extension` of the interpreter. Gives whether it was one. `is_given` tells that the
/// CALL has USING or RETURNING.
#[no_mangle]
pub unsafe extern "C" fn cbl_extension(ctx: &mut Ctx, name: *const u8, len: u64, is_item: bool, is_given: bool) -> bool {
    let name = match is_item {
        true => crate::programs::name_in(ctx, name, len),
        // A literal, which the program has as the characters of its name.
        false => std::str::from_utf8(bytes(name, len)).expect("the name of a literal is given as UTF-8").trim_matches([' ', '\0']).to_string(),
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

/// [MF] The objects of a compiled program, as the class library in cobaltite-runtime reads them.
impl library::Objects for Ctx {
    type Arg = Arg;
    type Error = String;

    fn name_of(&self, argument: &Arg) -> String {
        self.text(argument.name).to_string()
    }

    fn name_in(&self, bytes: &[u8], what: &str) -> Result<String, String> {
        self.name_in_source(bytes, what)
    }

    fn shape(&self, argument: &Arg) -> u32 {
        argument.shape
    }

    fn bytes_of(&self, argument: &Arg) -> Result<Vec<u8>, String> {
        // SAFETY: the program gives where the item is and its size.
        Ok(unsafe { bytes(argument.ptr, argument.len) }.to_vec())
    }

    fn object_in(&self, argument: &Arg) -> Result<Option<usize>, String> {
        // SAFETY: as above.
        unsafe { self.object_at(argument.ptr, argument.len, argument.name) }
    }

    fn library(&self, object: usize) -> Option<&Library> {
        self.objects.all[object].library.as_ref()
    }

    fn is_gone(&self, object: usize) -> bool {
        self.objects.all[object].is_gone
    }

    fn is_class(&self, object: usize) -> bool {
        self.objects.all[object].is_class
    }

    fn count(&self) -> usize {
        self.objects.all.len()
    }

    fn object_for_people(&self, object: usize) -> String {
        Ctx::object_for_people(self, object)
    }

    fn own_method(&self, object: usize, name: &str) -> Result<Option<String>, String> {
        let Some(class) = self.objects.all[object].class else { return Ok(None) };
        let classes = self.hierarchy_of(class)?;
        Ok(self.method_named(&classes, self.objects.all[object].is_class, name)?.map(|_| self.class_name(class)))
    }

    fn error_text(error: String) -> String {
        error
    }

    /// That of the source file of the INVOKE, as in the interpreter.
    fn unspecified(&self) -> &cobaltite_rules::unspecified::Policy {
        self.policy()
    }

    fn is_finalizing(&self, object: usize) -> bool {
        self.objects.finalizings.iter().any(|f| f.removed && f.collection == object)
    }
}

impl library::Make for Ctx {
    fn set_library(&mut self, object: usize, library: Library) {
        self.objects.all[object].library = Some(library);
    }

    fn finalize(&mut self, object: usize) {
        self.objects.all[object].is_gone = true;
        // That of Dependent "Cleans up the dependency links before finalizing this object"
        // (dependnt.cbl of Personal COBOL 1.1), which those of the collections and Callback send.
        self.objects.dependents.forget(object);
    }

    fn new_library(&mut self, library: Library, is_class: bool) -> usize {
        self.objects.all.push(Instance { class: None, areas: Vec::new(), data: Vec::new(), files: Vec::new(), is_class, is_gone: false, library: Some(library) });
        self.objects.all.len() - 1
    }

    fn forget(&mut self, element: usize) {
        if element + 1 == self.objects.all.len() && matches!(self.objects.all[element].library, Some(Library::Value(..))) {
            self.objects.all.pop();
        }
    }
}

/// [MF] An INVOKE of a method of the class library in cobaltite-runtime, in `program`.
struct Call<'c, 'g> {
    ctx: &'c mut Ctx,
    program: usize,
    given: &'g Given,
}

impl library::Objects for Call<'_, '_> {
    type Arg = Arg;
    type Error = String;

    fn name_of(&self, argument: &Arg) -> String {
        library::Objects::name_of(&*self.ctx, argument)
    }

    fn name_in(&self, bytes: &[u8], what: &str) -> Result<String, String> {
        self.ctx.name_in_source(bytes, what)
    }

    fn shape(&self, argument: &Arg) -> u32 {
        library::Objects::shape(&*self.ctx, argument)
    }

    fn bytes_of(&self, argument: &Arg) -> Result<Vec<u8>, String> {
        library::Objects::bytes_of(&*self.ctx, argument)
    }

    fn object_in(&self, argument: &Arg) -> Result<Option<usize>, String> {
        library::Objects::object_in(&*self.ctx, argument)
    }

    fn library(&self, object: usize) -> Option<&Library> {
        library::Objects::library(&*self.ctx, object)
    }

    fn is_gone(&self, object: usize) -> bool {
        library::Objects::is_gone(&*self.ctx, object)
    }

    fn is_class(&self, object: usize) -> bool {
        library::Objects::is_class(&*self.ctx, object)
    }

    fn count(&self) -> usize {
        library::Objects::count(&*self.ctx)
    }

    fn own_method(&self, object: usize, name: &str) -> Result<Option<String>, String> {
        library::Objects::own_method(&*self.ctx, object, name)
    }

    fn object_for_people(&self, object: usize) -> String {
        Ctx::object_for_people(&*self.ctx, object)
    }

    fn error_text(error: String) -> String {
        error
    }

    fn unspecified(&self) -> &cobaltite_rules::unspecified::Policy {
        library::Objects::unspecified(&*self.ctx)
    }

    fn is_finalizing(&self, object: usize) -> bool {
        library::Objects::is_finalizing(&*self.ctx, object)
    }
}

impl library::Make for Call<'_, '_> {
    fn set_library(&mut self, object: usize, library: Library) {
        library::Make::set_library(&mut *self.ctx, object, library)
    }

    fn finalize(&mut self, object: usize) {
        library::Make::finalize(&mut *self.ctx, object)
    }

    fn new_library(&mut self, library: Library, is_class: bool) -> usize {
        library::Make::new_library(&mut *self.ctx, library, is_class)
    }

    fn forget(&mut self, element: usize) {
        library::Make::forget(&mut *self.ctx, element)
    }
}

impl library::Host for Call<'_, '_> {
    fn is_little_endian(&self) -> bool {
        self.ctx.meta.programs[self.program].rules.is_little_endian
    }

    fn dbcs_environment(&self) -> Option<bool> {
        self.ctx.meta.programs[self.program].rules.dbcs_environment
    }

    fn has_dependents(&self, object: usize) -> bool {
        self.ctx.objects.dependents.has_any(object)
    }

    fn has_delegate(&self, object: usize) -> bool {
        self.ctx.objects.delegates.contains_key(&object)
    }

    fn shallow_copy(&mut self, object: usize) -> Result<usize, String> {
        self.ctx.shallow_copy(object)
    }

    fn ask(&self, ask: library::Ask) -> Result<library::Answered, String> {
        self.ctx.answer_to(ask)
    }

    fn returning(&self) -> Option<library::Given> {
        match self.given.ptr.is_null() {
            true => None,
            false => Some(library::Given { name: self.ctx.text(self.given.name).to_string(), size: self.given.len as usize, shape: self.given.shape }),
        }
    }

    fn put_argument(&mut self, argument: &Arg, bytes: &[u8]) -> Result<(), String> {
        // SAFETY: the argument is passed by reference and is as long as the bytes, which the
        // class library checked.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), argument.ptr, bytes.len()) };
        Ok(())
    }

    fn put_returning(&mut self, bytes: &[u8]) -> Result<(), String> {
        // SAFETY: the item has room for them, which the class library checked.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.given.ptr, bytes.len()) };
        Ok(())
    }

    fn put_address(&mut self, address: u64) -> Result<(), String> {
        // The POINTER is in the byte order of the program, as an address of ALLOCATE.
        let is_little = self.ctx.meta.programs[self.program].rules.is_little_endian;
        let given = self.given;
        self.ctx.put(given.ptr, given.len, is_little, address, given.name);
        Ok(())
    }

    fn write_out(&mut self, characters: &[u8]) -> Result<(), String> {
        self.ctx.write_out(self.program, characters);
        Ok(())
    }
}
