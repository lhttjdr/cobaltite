//! Object-oriented COBOL, as IBM has it for Java: objects, and INVOKE of the methods of classes
//! written in COBOL. java.lang.Object is the root of each hierarchy, with NEW and `equals`, the
//! only of its methods which the manuals name. Objects stay until the run ends.
//!
//! Micro Focus has its own, of native OO COBOL: each class has a class object, an instance of
//! the metaclass Behavior with its own copy of the data of each CLASS-OBJECT of its hierarchy;
//! methods are found by name, first in the class and those it inherits from, then in Behavior
//! and Base of the class library ("OO Programming with Object COBOL" of Server Express 2.0,
//! 11.3.1, 11.4.1); and "finalize" of Base destroys an object.

use std::collections::VecDeque;
use std::io;
use std::ops::Range;

use cobaltite_description::screens::Screens;
use cobaltite_ir::{is_little, Argument, BlockId, Invoke, Invoked, Java, Operand, Passing, Place, Returning, Unit, BASE, ROOT};
use cobaltite_runtime::programs::ByName;
use cobaltite_runtime::{statements, Kind};

use crate::memory::RETURNING;
use crate::{held_length, Frame, Machine, Problem, Result1};

pub(crate) mod asking;
pub(crate) mod iterating;
pub(crate) mod sorted;
use cobaltite_runtime::objects::*;

/// An object.
pub(crate) struct Instance {
    /// The program of its class; `None` for java.lang.Object itself and a CharacterArray.
    class: Option<usize>,
    /// Where its copy of the data of each OBJECT paragraph starts, by the program of that; for
    /// a class object that of each CLASS-OBJECT paragraph.
    data: Vec<(usize, usize)>,
    /// [MF] Its connectors for the files of each of these paragraphs, by the program of that, in the order of
    /// `Program::files`: places in `Machine::files`. That of an EXTERNAL file is the one of the run.
    files: Vec<(usize, Vec<usize>)>,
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
    pub(crate) fn class(&self, name: &str) -> Option<usize> {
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
            // Micro Focus: Base or Dependent of the class library, or no class. Their source, as
            // that of the class library of Personal COBOL 1.1, is used when it is in the run, as
            // the class of that file.
            let of_library = (parent == BASE || parent == DEPENDENT) && self.class(parent).is_none();
            if parent == ROOT || of_library || parent.is_empty() {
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

    /// Whether an object is one of a class, or of one which inherits from it. [MF] One of the class library, or of a class which
    /// inherits from Base or Dependent there, by the pages of the library (`library_superclass`).
    fn is_of(&self, object: usize, class: &str) -> Result1<bool> {
        if class == ROOT {
            return Ok(true);
        }
        let o = &self.objects[object];
        if let Some(l) = &o.library {
            return Ok(l.conforms(o.is_class, class));
        }
        if self.is_behavior(object)? {
            return Ok(class_object_conforms(class));
        }
        let Some(c) = o.class else { return Ok(false) };
        Ok(self.hierarchy(c)?.into_iter().any(|k| self.class_name(k) == class) || library_inherits(self.root_of(c)?, class))
    }

    /// [MF] Whether it is a class object, an instance of Behavior (clbeha00): of the class library, or of a class which inherits
    /// from Base or is the root of a hierarchy of its own, whose metaclass is Behavior too (11.3).
    fn is_behavior(&self, object: usize) -> Result1<bool> {
        let o = &self.objects[object];
        Ok(o.is_class && (o.library.is_some() || o.class.map(|c| self.root_of(c)).transpose()?.is_some_and(|root| root.is_empty() || library_inherits(root, BASE))))
    }

    /// [MF] The instance-of condition (HRLHLHPDF60M, general rules 1 to 4): whether the object which `object` refers to
    /// is one of `class` or of a subclass, with `only` not of a subclass; with `factory` whether it is the class object
    /// of `class`. `None` is NIL.
    /// - A null reference refers to the NilObject (10.6.1 of "OO Programming with Object COBOL"), of the class "nil",
    ///   which inherits from Base (nil.cbl of Personal COBOL for Windows 1.1, 1996).
    /// - A class object tested without FACTORY: its metaclass is Behavior, which inherits from Base, so it may be an
    ///   instance of Behavior and Base; the page tells only of instances there, so that is refused for every class.
    /// - With FACTORY and without ONLY, rule 2 tells only of the factory of `class` itself, while rule 4 adds "and not one
    ///   of its subclasses" with ONLY: for the factory of a subclass that is refused.
    /// - An object of the class library has the hierarchy of `library_superclass`. Of a clone of an intrinsic class or of
    ///   Association no page tells whether its objects are those of the class itself (ONLY), nor whether it is its factory.
    pub(crate) fn instance_of(&self, object: Option<&Place>, class: &str, factory: bool, only: bool) -> Result1<bool> {
        let name = object.map_or("NIL", |p| p.name.as_str());
        let refused = |why: &str| wrong(format!("not supported: {name} IS INSTANCE OF {class}, {why} (HRLHLHPDF60M)"));
        if self.class(class).is_some_and(|c| matches!(&self.programs[c].unit, Unit::Class { extends: Some(_), .. })) {
            return refused("as the file names a class extension, which adds methods to another class and has no objects of its own");
        }
        let object = match object {
            Some(p) => self.object_in(p)?,
            None => None,
        };
        let Some(object) = object else {
            return Ok(!factory && (class == "nil" || !only && class == BASE));
        };
        let o = &self.objects[object];
        if o.is_gone {
            return wrong(format!("{name} IS INSTANCE OF {class}: {name} refers to an object which \"finalize\" destroyed"));
        }
        if let Some(l) = &o.library {
            let own = l.class();
            let is_clone = matches!(l, Library::Intrinsic(_) | Library::Value(..) | Library::Association { .. } | Library::Pair { .. });
            return match (o.is_class, factory) {
                (false, true) => Ok(false),
                (true, false) => refused(&format!("as {name} refers to the class object of {own}, whose metaclass is Behavior, which inherits from Base, and without FACTORY the page tells only of instances")),
                (false, false) if !l.conforms(false, class) => Ok(false),
                (false, false) if !only => Ok(true),
                (true, true) if !l.class_inherits(class) => Ok(false),
                _ if is_clone => refused(&format!("as {name} refers to an object of {own}, which can be of a clone, and no page tells whether a clone is the class itself")),
                (false, false) => Ok(own == class),
                (true, true) if own == class => Ok(true),
                (true, true) if only => Ok(false),
                (true, true) => refused(&format!("as {name} refers to the class object of {own}, a subclass of {class}, and without ONLY the page tells only of the factory of the class itself")),
            };
        }
        let Some(own) = o.class else { return refused(&format!("as {name} refers to an object without a class")) };
        let hierarchy = self.hierarchy(own)?;
        let is_own = self.class_name(own) == class;
        let inherits = hierarchy.iter().any(|&k| self.class_name(k) == class) || match self.root_of(own)? {
            // Dependent "is an abstract class" whose superclass is Base (cldepn00).
            DEPENDENT => class == DEPENDENT || class == BASE,
            BASE => class == BASE,
            _ => false,
        };
        Ok(match (o.is_class, factory) {
            (false, true) => false,
            (true, false) => {
                return refused(&format!(
                    "as {name} refers to the class object of {}, whose metaclass is Behavior, which inherits from Base, and without FACTORY the page \
                     tells only of instances",
                    self.class_name(own)
                ))
            }
            (false, false) => is_own || !only && inherits,
            (true, true) if is_own => true,
            (true, true) if only || !inherits => false,
            (true, true) => return refused(&format!("as {name} refers to the class object of {}, a subclass of {class}, and without ONLY the page tells only of the factory of the class itself", self.class_name(own))),
        })
    }

    fn name_of_object(&self, object: usize) -> &'a str {
        match &self.objects[object] {
            Instance { library: Some(l), .. } => l.class(),
            o => o.class.map_or(ROOT, |c| self.class_name(c)),
        }
    }

    /// The object which an object reference refers to.
    pub(crate) fn object_in(&self, place: &Place) -> Result1<Option<usize>> {
        self.object_at(self.range(place)?, &place.name)
    }

    /// The same for the one at `range`, whose name is `name`.
    fn object_at(&self, range: Range<usize>, name: &str) -> Result1<Option<usize>> {
        let n = self.memory[range].iter().fold(0u64, |n, b| n << 8 | *b as u64);
        match usize::try_from(n) {
            Ok(0) => Ok(None),
            Ok(n) if n <= self.objects.len() => Ok(Some(n - 1)),
            _ => wrong(format!("{name} does not refer to an object")),
        }
    }

    fn put_object(&mut self, range: Range<usize>, object: Option<usize>) {
        let n = object.map_or(0, |o| o as u64 + 1).to_be_bytes();
        let size = range.len();
        self.defines(&range);
        self.memory[range].copy_from_slice(&n[8 - size..]);
    }

    /// SET of an object reference.
    pub(crate) fn set_object(&mut self, to: &Place, from: Option<&Place>, class: Option<&str>) -> Result1<()> {
        let object = match from {
            Some(p) => self.object_in(p)?,
            None => None,
        };
        self.check_class(to, object, class)?;
        let range = self.range(to)?;
        self.put_object(range, object);
        Ok(())
    }

    /// Whether the reference `to`, for objects of `class` if it has one, can refer to `object`.
    fn check_class(&self, to: &Place, object: Option<usize>, class: Option<&str>) -> Result1<()> {
        if let (Some(o), Some(c)) = (object, class) {
            if !self.is_of(o, c)? {
                return wrong(does_not_conform(&to.name, self.name_of_object(o), self.is_behavior(o)?, c));
            }
        }
        Ok(())
    }

    /// [MF] The object which came back into the reference `to` of a CALL or INVOKE has to be of `class`, or of one which
    /// inherits from it (HRLHLHPDF620S008). It is where the CALL or INVOKE put it: its subscripts are not looked at again,
    /// as the program or method can have changed them.
    pub(crate) fn check_returned(&mut self, to: &Place, class: &str) -> Result1<()> {
        let range = match self.returned_at.take() {
            Some(range) => range,
            None => self.range(to)?,
        };
        self.unknown.check(range.clone(), &to.name).map_err(Problem::Text)?;
        let object = self.object_at(range, &to.name)?;
        self.check_class(to, object, Some(class))
    }

    /// Whether two object references refer to the same object, or the first one to none.
    pub(crate) fn same(&self, a: &Place, b: Option<&Place>) -> Result1<bool> {
        let object = self.object_in(a)?;
        let other = match b {
            Some(b) => self.object_in(b)?,
            None => None,
        };
        Ok(object == other)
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

    /// [MF] The connectors which the current object has for the files of an OBJECT or CLASS-OBJECT paragraph.
    pub(crate) fn object_files(&self, unit: usize) -> &[usize] {
        let object = &self.objects[self.current.object.expect("a method has an object")];
        let found = object.files.iter().find(|f| f.0 == unit);
        &found.expect("the object has the files of each paragraph whose methods it has").1
    }

    /// [MF] Connectors for the files of these paragraphs, for an object which is being made: "initialized and not open"
    /// (HRLHLHCPRO01U962). An EXTERNAL file has one in the run.
    fn files_of_object(&mut self, data: &[(usize, usize)]) -> Result1<Vec<(usize, Vec<usize>)>> {
        let programs = self.programs;
        data.iter().map(|&(unit, _)| Ok((unit, programs[unit].files.iter().map(|f| self.connector(unit, f)).collect::<Result1<_>>()?))).collect()
    }

    /// [MF] The connectors which an object has for itself: not those of EXTERNAL files.
    fn own_connectors(&self, object: usize) -> Vec<usize> {
        self.objects[object].files.iter().flat_map(|f| &f.1).copied().filter(|&f| self.files[f].file.external.is_none()).collect()
    }

    /// [MF] "finalize" of Base for an object of a class written in COBOL: "Destroys the object to which this message is sent"
    /// (clbase0u). Its files which are open are closed (ISO/IEC FCD 1989:2001, 9.1.4: "for file connectors in an object when
    /// the object is deleted"); no page of Micro Focus tells it.
    fn destroy(&mut self, object: usize) -> Result1<()> {
        let own = self.own_connectors(object);
        self.close_connectors(&own)?;
        self.objects[object].is_gone = true;
        // dependnt.cbl of Personal COBOL 1.1: "Cleans up the dependency links before
        // finalizing this object".
        self.dependents.forget(object);
        Ok(())
    }

    /// [MF] The files of all objects, before CHAIN forgets these.
    pub(crate) fn close_files_of_objects(&mut self) -> io::Result<()> {
        let own: Vec<usize> = (0..self.objects.len()).flat_map(|o| self.own_connectors(o)).collect();
        self.close_connectors(&own)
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
            if !self.programs[u].shared.is_empty() && !self.shared.contains_key(&u) {
                let base = self.memory.len();
                self.memory.extend(&self.programs[u].memory);
                self.shared.insert(u, base);
            }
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
        let files = self.files_of_object(&data)?;
        self.objects.push(Instance { class, data, files, is_class: false, is_gone: false, library: None });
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
        // Where the item after RETURNING is counts as before any method is executed, for one of the class library too.
        self.current.invoke_held = self.held_subscripts(Some(&invoke.returning))?;
        self.invoke_again(invoke)
    }

    /// The same when a method which the class library asked came back, or the initialization of a class, and at first.
    pub(crate) fn invoke_again(&mut self, invoke: &'a Invoke) -> Result1<BlockId> {
        self.returned_at = None;
        self.pending_held = None;
        // [MF] A method which a SortedCollection asked came back.
        if let Some(then) = self.sort_again(invoke)? {
            return Ok(then);
        }
        // [MF] A method "finalize" of an element which a collection removed came back.
        if let Some(then) = self.finalize_again(invoke)? {
            return Ok(then);
        }
        // [MF] The method of the Callback of an iterator method came back.
        if let Some(then) = self.iterate_again(invoke)? {
            return Ok(then);
        }
        // [MF] A method which the class library asked came back.
        self.ask_again(invoke)?;
        let name = match &invoke.method {
            Some(o) => {
                let bytes = self.characters(o, 1)?;
                let is_national = matches!(o, Operand::National(_)) || matches!(o, Operand::Item(p) if p.kind.is_national());
                let name = match is_national {
                    // UTF-16, whose characters are those of the name.
                    true => String::from_utf8(cobaltite_runtime::characters_of_national(&bytes)?).expect("from UTF-16"),
                    false => {
                        let what = match o {
                            Operand::Item(p) => format!("the name of the method in {}", p.name),
                            _ => "the name of the method".to_string(),
                        };
                        self.name_in_source(&bytes, &what)?
                    }
                };
                Some(name.trim_end_matches(' ').to_string())
            }
            None => None,
        };
        if let (Some(arguments), Some(name)) = (&invoke.cobol, &name) {
            self.eib_outside(name, true, arguments)?;
            let done = self.invoke_by_name(invoke, arguments, name);
            return self.asked(invoke, done);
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
            Invoked::Data => unreachable!("INVOKE ... AS is of Micro Focus, which has the arguments of COBOL"),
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
        let range = self.memory.during(RETURNING, || self.range(to))?;
        self.put_object(range, Some(object));
        Ok(invoke.then)
    }

    /// `equals` of java.lang.Object: whether it is the same object.
    fn equals(&mut self, is_same: bool, invoke: &Invoke) -> Result1<()> {
        match (&invoke.returning, &invoke.returning_type) {
            (Returning::Item(to), Some(Java::Boolean)) => {
                let range = self.memory.during(RETURNING, || self.range(to))?;
                self.defines(&range);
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
        let altered = Some(std::mem::take(&mut self.loaded[id].as_mut().expect("it was called").altered));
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
        // Where each value is, for the address of a parameter (`tell_addresses`).
        let parameters = program.by_value.iter().flatten().map(|p| Some(local + p.address..local + p.address + p.size)).collect();
        let frame = Frame {
            program: id,
            base,
            parameters,
            returning: Some(&invoke.returning),
            performs: Vec::new(),
            ends: Default::default(),
            then: invoke.then,
            declarative: None,
            copies: Vec::new(),
            object,
            local,
            saved: Default::default(),
            again: None,
            given_null: Vec::new(),
            omitted_values: Vec::new(),
            first_returned: None,
            held: Vec::new(),
            invoke_held: Vec::new(),
            has_given_code: false,
            altered,
        };
        self.callers.push(std::mem::replace(&mut self.current, frame));
        self.tell_addresses()?;
        Ok(program.entry)
    }
}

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
        let files = self.files_of_object(&data)?;
        self.objects.push(Instance { class: Some(class), data, files, is_class: true, is_gone: false, library: None });
        let object = self.objects.len() - 1;
        self.class_objects.insert(class, object);
        Ok(object)
    }

    /// [MF] Whether the hierarchy of a class has Base at its root, and so its methods, or
    /// Dependent, whose superclass Base is (cldepn00).
    fn has_base(&self, class: usize) -> Result1<bool> {
        Ok(matches!(self.root_of(class)?, BASE | DEPENDENT))
    }

    /// [MF] What the hierarchy of a class inherits from: Base, Dependent, or nothing.
    fn root_of(&self, class: usize) -> Result1<&'a str> {
        let top = *self.hierarchy(class)?.last().expect("it has the class");
        let programs = self.programs;
        let Unit::Class { parent, .. } = &programs[top].unit else { unreachable!("it is a class") };
        Ok(parent)
    }

    /// [MF] INVOKE: the method of the class of the object, or of one it inherits from, by its
    /// name, which has no case, as OOCTRL(+F) folds it to lower case (HRCDRHCDIR4U) and the class
    /// library reference writes "basicnew" beside "isMetaClass"; then Behavior for a class object
    /// and Base. What none of them has, Base answers with "doesNotUnderstand", which stops the
    /// run (11.3.1).
    fn invoke_by_name(&mut self, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let (object, classes) = match &invoke.target {
            // [MF] INVOKE ... AS (opfwin).
            Invoked::Data => {
                to_data(&mut Call { m: self, invoke }, arguments, name)?;
                return Ok(invoke.then);
            }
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
        self.dispatch(object, classes, invoke, arguments, name, &[])
    }

    /// [MF] The method of `classes` by its name, for `object`, as `invoke_by_name`; `delegators`
    /// are the objects whose delegate it is, which did not understand the message.
    fn dispatch(&mut self, object: usize, classes: Vec<usize>, invoke: &'a Invoke, arguments: &'a [Argument], name: &str, delegators: &[usize]) -> Result1<BlockId> {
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
        if let Some(m) = of_library(OF_BEHAVIOR).filter(|_| is_class).or_else(|| of_library(OF_BASE)).or_else(|| of_library(RAISING)).or_else(|| of_library(cobaltite_runtime::components::NOT_ON_THE_PAGE)) {
            return self.of_library(m, object, invoke, arguments);
        }
        if let Some(method) = dependent_method(name).filter(|_| !is_class) {
            if self.root_of(class)? == DEPENDENT {
                return self.of_dependent(method, object, invoke, arguments);
            }
        }
        // "If you want to create objects which can handle messages they don't understand, you
        // can reimplement the "doesNotUnderstand" message", which Base sends "back to the
        // object which originally received the message" (11.3.1). What it gets, the manual
        // does not tell, so only one without parameters is executed, for an INVOKE without
        // RETURNING, after which the program goes on after the INVOKE.
        let all = self.hierarchy(class)?;
        let own = self.method_by_name(&all, is_class, "doesNotUnderstand")?;
        if let Some(&delegate) = self.delegates.get(&object) {
            let super_sent = matches!(invoke.target, Invoked::Super) && delegators.is_empty();
            let delegators = [delegators, &[object]].concat();
            let to = delegated::<String>(delegate, own.is_some(), super_sent, &delegators, name, what, &class_name)?;
            if self.objects[to].is_gone {
                return wrong(format!("{name:?} is delegated to an object which \"finalize\" destroyed"));
            }
            if self.objects[to].library.is_some() {
                return self.to_library(to, invoke, arguments, name);
            }
            let classes = self.hierarchy(self.objects[to].class.expect("objects of Micro Focus have a class"))?;
            return self.dispatch(to, classes, invoke, arguments, name, &delegators);
        }
        let Some(own) = own else {
            return wrong(format!("{what} {class_name} does not understand {name:?}, so Base stops the run"));
        };
        let program = &self.programs[own];
        if !program.parameters.is_empty() || program.returning.is_some() {
            return wrong(decide("UOO002", self.unspecified(), format!("not supported: \"doesNotUnderstand\" of {class_name} with parameters or RETURNING, as the manual does not tell what it gets")));
        }
        if let Returning::Item(to) = &invoke.returning {
            return wrong(decide("UOO003", self.unspecified(), format!("not supported: {name:?}, which {what} {class_name} does not understand, with {} after RETURNING, as the manual does not tell what it gets after \"doesNotUnderstand\"", to.name)));
        }
        // It can ask for the message with "whatdidntIUnderstand" (clbase25).
        self.not_understood.push((self.callers.len() + 1, object, name.to_string()));
        let entered = self.enter_by_name(own, object, invoke, &[]);
        if entered.is_err() {
            self.not_understood.pop();
        }
        entered
    }

    /// [MF] A method of Dependent for an object which inherits from it, as dependnt.cbl of Personal
    /// COBOL for Windows 1.1 has it: see `Dependents` of the class library in cobaltite-runtime.
    fn of_dependent(&mut self, method: &'static str, object: usize, invoke: &'a Invoke, arguments: &'a [Argument]) -> Result1<BlockId> {
        if method == "getDependents" {
            return wrong(get_dependents_refused(method));
        }
        if let Returning::Item(to) = &invoke.returning {
            return wrong(format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", to.name));
        }
        if let Some(a) = arguments.iter().find(|a| !matches!(&*a.place.kind, Kind::Object)) {
            return wrong(format!("the method {method:?} takes an object, but {} is not an object reference", a.place.name));
        }
        match method {
            "removeDependencies" => {
                if !arguments.is_empty() {
                    return wrong(format!("the method {method:?} has no parameters, but INVOKE has USING"));
                }
                self.dependents.remove_all(object);
                Ok(invoke.then)
            }
            "addDependent" | "removeDependent" => {
                let [dependent] = arguments else { return wrong(format!("the method {method:?} has one parameter")) };
                let found = self.object_in(&dependent.place)?;
                if method == "removeDependent" {
                    if let Some(d) = found {
                        self.dependents.remove(object, d);
                    }
                    return Ok(invoke.then);
                }
                let Some(d) = found else {
                    return wrong(format!("not supported: \"addDependent\" with {}, which is null, as the NilObject would then get \"addAssociate\" (dependnt.cbl of Personal COBOL 1.1)", dependent.place.name));
                };
                if self.objects[d].is_gone {
                    return wrong(format!("\"addDependent\" with {}, which refers to an object which \"finalize\" destroyed", dependent.place.name));
                }
                if let Some(library) = &self.objects[d].library {
                    // Of the class library, the collections, CharacterArray, ByteArray, Callback
                    // and entryCallback inherit "addAssociate" from Dependent.
                    if !library.is_dependent() {
                        let what = if self.objects[d].is_class { "the class object of" } else { "an object of" };
                        return wrong(not_associate(what, library.class()));
                    }
                    self.dependents.add(object, d);
                    return Ok(invoke.then);
                }
                let of = self.objects[d].class.expect("objects of Micro Focus have a class");
                if self.objects[d].is_class || self.root_of(of)? != DEPENDENT {
                    let what = if self.objects[d].is_class { "the class object of" } else { "an object of" };
                    return wrong(not_associate(what, self.class_name(of)));
                }
                self.dependents.add(object, d);
                Ok(invoke.then)
            }
            _ => {
                let to = match self.dependents.notified(object, method, arguments.len(), &self.notifying) {
                    Ok(to) => to,
                    Err(text) => return wrong(text),
                };
                let Some(d) = to else { return Ok(invoke.then) };
                self.notifying.push(object);
                // An object of the class library has no method of this name of its own: that of
                // Dependent sends it on to its dependents.
                let done = match self.objects[d].library.is_some() {
                    true => self.of_dependent(method, d, invoke, arguments),
                    false => {
                        let classes = self.hierarchy(self.objects[d].class.expect("objects of Micro Focus have a class"))?;
                        self.dispatch(d, classes, invoke, arguments, method, &[])
                    }
                };
                self.notifying.pop();
                done
            }
        }
    }

    /// [MF] Executes the PROCEDURE DIVISION of a class, after which the INVOKE is executed again.
    /// It gives nothing back.
    fn initialize(&mut self, class: usize, invoke: &'a Invoke) -> Result1<BlockId> {
        const NOTHING: &Returning = &Returning::Nothing;
        self.initialized.push(class);
        // That of a class with a CLASS-OBJECT paragraph is executed as a method of its own class object, whose copy of the
        // data it sets: each class object has its own (11.4.1).
        let code = cobaltite_ir::class_initialization(self.programs, class);
        if code != class {
            let object = self.class_object(class)?;
            let entry = self.enter_method(code, object, invoke, Vec::new(), Vec::new(), false)?;
            self.current.returning = Some(NOTHING);
            self.current.again = Some(self.block);
            return Ok(entry);
        }
        let base = self.load(class)?;
        let frame = Frame {
            program: class,
            base,
            parameters: Vec::new(),
            returning: Some(NOTHING),
            performs: Vec::new(),
            ends: Default::default(),
            then: invoke.then,
            declarative: None,
            copies: Vec::new(),
            object: None,
            local: base,
            saved: Default::default(),
            again: Some(self.block),
            given_null: Vec::new(),
            omitted_values: Vec::new(),
            first_returned: None,
            held: Vec::new(),
            invoke_held: Vec::new(),
            has_given_code: false,
            altered: None,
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
                    return wrong(decide("UOO004", self.unspecified(), format!(
                        "not supported: {name:?} to {}, which it has more than once with its class extensions, as the manual does not tell which is executed",
                        self.class_name(k)
                    )))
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
        // Its own WORKING-STORAGE, and with OOCTRL(-W) that of its CLASS-OBJECT and OBJECT
        // paragraphs, one copy of each, which its methods reach (17.3, opmfdi).
        self.load_once(id)?;
        for u in (0..self.programs.len()).filter(|&u| self.programs[u].parent == Some(id) && !self.programs[u].shared.is_empty()) {
            if !self.shared.contains_key(&u) {
                let base = self.memory.len();
                self.memory.extend(&self.programs[u].memory);
                self.shared.insert(u, base);
            }
        }
        if !self.extensions.contains(&id) {
            self.extensions.push(id);
        }
        Ok(())
    }

    /// [MF] Calls a method, which gets the arguments as a program which is called does.
    fn enter_by_name(&mut self, id: usize, object: usize, invoke: &'a Invoke, arguments: &'a [Argument]) -> Result1<BlockId> {
        self.check_method_returning(id, invoke)?;
        self.needs_eib(id)?;
        let parameters = self.parameters_for(id, arguments, &self.programs[id].by_value, None)?;
        let copies = self.copies_of(arguments)?;
        self.enter_method(id, object, invoke, parameters, copies, true)
    }

    /// The copies made BY CONTENT for a call, if a program of the run uses pointers or keeps the address of a host variable.
    fn copies_of(&self, arguments: &[Argument]) -> Result1<Vec<Range<usize>>> {
        match self.programs.iter().any(|p| p.uses_pointers || p.holds_host_variables) {
            true => arguments.iter().filter(|a| a.is_copy).map(|a| self.range(&a.place)).collect(),
            false => Ok(Vec::new()),
        }
    }

    /// [MF] Whether a method gives something back exactly when the INVOKE has RETURNING.
    fn check_method_returning(&mut self, id: usize, invoke: &Invoke) -> Result1<()> {
        let program = &self.programs[id];
        let Unit::Method(m) = &program.unit else { unreachable!("it is a method") };
        match (&invoke.returning, &program.returning) {
            (Returning::Item(to), None) => wrong(format!("the method {:?} gives nothing back, but INVOKE has {} after RETURNING", m.name, to.name)),
            (Returning::Nothing, Some(_)) => wrong(format!("the method {:?} gives something back, but INVOKE has no RETURNING", m.name)),
            (Returning::Item(_), Some(_)) => {
                self.pending_held = Some(self.current.invoke_held.clone());
                self.check_returning(id, Some(&invoke.returning))
            }
            (Returning::Nothing, None) => Ok(()),
        }
    }

    /// [MF] Calls a method of an object with its parameters where they are. `is_invoked`: `invoke` calls it, whose item
    /// after RETURNING is that of the method; else the class library does, while `invoke` waits.
    fn enter_method(&mut self, id: usize, object: usize, invoke: &'a Invoke, mut parameters: Vec<Option<Range<usize>>>, copies: Vec<Range<usize>>, is_invoked: bool) -> Result1<BlockId> {
        let programs = self.programs;
        let program = &programs[id];
        let Unit::Method(m) = &program.unit else { unreachable!("it is a method") };
        self.load_once(self.class_of_method(id))?;
        let is_called_again = self.is_called_again(id)?;
        let base = self.load(id)?;
        let local = if is_called_again { self.activation(id) } else { base };
        let altered = Some(std::mem::take(&mut self.loaded[id].as_mut().expect("it was called").altered));
        const NOTHING: &Returning = &Returning::Nothing;
        let returning = Some(&invoke.returning).filter(|_| is_invoked);
        let held = self.take_held(returning)?;
        let is_shared = self.place_returning(id, &mut parameters, returning, local, &held)?;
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
            returning: Some(if is_shared { NOTHING } else { &invoke.returning }),
            performs: Vec::new(),
            ends: Default::default(),
            then: invoke.then,
            declarative: None,
            copies,
            object: Some(object),
            local,
            saved: Default::default(),
            again: None,
            given_null: std::mem::take(&mut self.pending_nulls),
            omitted_values: std::mem::take(&mut self.pending_omitted),
            first_returned: None,
            held: Vec::new(),
            invoke_held: Vec::new(),
            has_given_code: false,
            altered,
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
                self.not_abstract(class, method)?;
                let made = self.new_object(Some(class))?;
                self.give_object(method, invoke, Some(made))?;
            }
            // "Destroys the object to which this message is sent. The result is always set to
            // null" (clbase0u).
            "finalize" if !is_class => {
                no_arguments(method)?;
                self.destroy(object)?;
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
                if self.delegates.contains_key(&object) {
                    return wrong(format!("not supported: {method:?} of an object which has a delegate, as no page tells whether the copy has it too"));
                }
                if self.dependents.has_any(object) {
                    return wrong(format!("not supported: {method:?} of an object which has dependents or is one, as no page tells whether the copy has them too"));
                }
                let made = self.shallow_copy(object)?;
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
            // "Specify an object (aDelegate) that acts as the delegate for this object if the
            // message is not understood" (clbase1x); "Remove any delegate for this object"
            // (clbase1r).
            "setDelegate" | "removeDelegate" => {
                if let Returning::Item(to) = &invoke.returning {
                    return wrong(format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", to.name));
                }
                if method == "removeDelegate" {
                    no_arguments(method)?;
                    self.delegates.remove(&object);
                } else {
                    let [delegate] = arguments else { return wrong(format!("the method {method:?} has one parameter")) };
                    if !matches!(&*delegate.place.kind, Kind::Object) {
                        return wrong(format!("the method {method:?} takes an object, but {} is not an object reference", delegate.place.name));
                    }
                    let Some(d) = self.object_in(&delegate.place)? else {
                        return wrong(decide("UOO005", self.unspecified(), format!("not supported: \"setDelegate\" with {}, which is null, as the page does not tell whether it removes the delegate or makes the NilObject one", delegate.place.name)));
                    };
                    self.delegates.insert(object, d);
                }
            }
            // "Change references to this object to point to lnkObject and vice versa" (clbase04): the
            // two swap places, see `becomes_refused` in cobaltite-runtime.
            "becomes" => {
                if let Returning::Item(to) = &invoke.returning {
                    return wrong(format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", to.name));
                }
                let [other] = arguments else { return wrong(format!("the method {method:?} has one parameter")) };
                if !matches!(&*other.place.kind, Kind::Object) {
                    return wrong(format!("the method {method:?} takes an object, but {} is not an object reference", other.place.name));
                }
                let found = self.object_in(&other.place)?;
                let of = |m: &Self, x: usize| Becoming {
                    is_class: m.objects[x].is_class,
                    is_gone: m.objects[x].is_gone,
                    has_delegate: m.delegates.contains_key(&x),
                    has_handler: m.handlers.iter().any(|&(h, _)| h == x),
                    has_dependents: m.dependents.has_any(x),
                    is_executing: m.current.object == Some(x) || m.callers.iter().any(|f| f.object == Some(x)),
                };
                if let Some(why) = becomes_refused(self.unspecified(), of(self, object), found.map(|x| of(self, x)), &other.place.name) {
                    return wrong(why);
                }
                self.objects.swap(object, found.expect("it is not null"));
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
            // has no case and no spaces at its end, as that of INVOKE. The source of Behavior in
            // Personal COBOL for Windows 1.1 sends "implements" to the class and the classes it
            // inherits from, which asks about their instances instead; the page is followed.
            "respondsTo" if is_class => {
                let [message] = arguments else { return wrong(format!("the method {method:?} has one parameter")) };
                let characters = self.characters_of(method, message)?;
                let asked = self.name_in_source(&characters, &format!("the name which {} gives to \"respondsTo\"", message.place.name))?.trim_end_matches(' ').to_string();
                let classes = self.hierarchy(class)?;
                let is_library = |all: &[&str]| all.iter().any(|m| m.eq_ignore_ascii_case(&asked));
                let responds = self.method_by_name(&classes, true, &asked)?.is_some() || is_library(OF_BEHAVIOR) || is_library(OF_BASE);
                self.give_boolean(method, invoke, responds, "PIC 99 COMP-5")?;
            }
            // "Return an instance of the receiver" (clbeha05 of the copy of Server Express 4.0
            // SP2), as "new" of Behavior.
            "basicnew" => {
                no_arguments(method)?;
                self.not_abstract(class, method)?;
                let made = self.new_object(Some(class))?;
                self.give_object(method, invoke, Some(made))?;
            }
            // "Return the name of this class" (clbeha0i of the copy of Server Express 4.0 SP2), as
            // a CharacterArray, as "className" of Base.
            "Name" => {
                no_arguments(method)?;
                let name = self.name_for_people(method, class)?;
                let made = self.new_characters(self.in_source(method, &name)?);
                self.give_object(method, invoke, Some(made))?;
            }
            // "Return the classname of this instance" (clbase06), as a CharacterArray.
            "className" if !is_class => {
                no_arguments(method)?;
                let name = self.name_for_people(method, class)?;
                let made = self.new_characters(self.in_source(method, &name)?);
                self.give_object(method, invoke, Some(made))?;
            }
            // "Return a string which contains the description of this object" (clbase0j), see
            // `description_of` of the class library in cobaltite-runtime.
            "description" => {
                no_arguments(method)?;
                let name = self.name_for_people(method, class)?;
                let made = self.new_characters(self.in_source(method, &description_of(&name, is_class))?);
                self.give_object(method, invoke, Some(made))?;
            }
            // "The default "display" method in Base displays a description of the object"
            // (17.4.1), without ending the line, as "display" of a collection displays all its
            // elements "between parentheses" by sending each one "display", and the tutorial of
            // collections has `display " "` after "display" of a CharacterArray (7.1); and so
            // "displayRecursion", see `recursion_of` of the class library in cobaltite-runtime.
            "display" | "displayRecursion" => {
                no_arguments(method)?;
                if let Returning::Item(to) = &invoke.returning {
                    return wrong(format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", to.name));
                }
                let name = self.name_for_people(method, class)?;
                let description = description_of(&name, is_class);
                let text = if method == "display" { description } else { recursion_of(&description) };
                let bytes = self.in_source(method, &text)?;
                self.write_out(&bytes)?;
            }
            // See `OBJECT_HANDLE_SIZE` of the class library in cobaltite-runtime.
            "size" | "sizeInBytes" => {
                no_arguments(method)?;
                Call { m: self, invoke }.give_word(method, OBJECT_HANDLE_SIZE)?;
            }
            // "Return true if an instance of this class implements lsMessage. Otherwise false will
            // be returned" (clbeha0b), whose name a CharacterArray has: the source of Behavior in
            // Personal COBOL for Windows 1.1 looks only in the method dictionary of the class
            // itself, not in those of the classes it inherits from, and compares the names without
            // case. The name has no spaces at its end, as that of INVOKE and in "respondsTo".
            "implements" if is_class => {
                let [message] = arguments else { return wrong(format!("the method {method:?} has one parameter")) };
                let characters = self.characters_of(method, message)?;
                let asked = self.name_in_source(&characters, &format!("the name which {} gives to \"implements\"", message.place.name))?.trim_end_matches(' ').to_string();
                if self.extensions.iter().any(|&e| self.extended(e) == Some(class)) {
                    return wrong(implements_refused(&self.class_name(class)));
                }
                let implements = self.method_by_name(&[class], false, &asked)?.is_some();
                self.give_boolean(method, invoke, implements, "PIC 99 COMP-5")?;
            }
            // See `INCOMPATIBLE` of the class library in cobaltite-runtime.
            "CompatibilityError" => {
                no_arguments(method)?;
                return self.raise_number(method, object, invoke, INCOMPATIBLE);
            }
            // "Allocate a new piece of memory which is lnkSize byes large, and return a pointer to it in lnkPtr"
            // (clbase1m), see `malloc_size` of the class library in cobaltite-runtime.
            "malloc" => {
                let [size] = arguments else { return wrong(format!("the method {method:?} takes the size in PIC 9(9) COMP-5")) };
                let is_size = size.place.size == 4 && matches!(&*size.place.kind, Kind::Number(n) if n.scale == 0 && !n.signed && is_little(n).is_some());
                if !is_size {
                    return wrong(format!("the method {method:?} takes the size in PIC 9(9) COMP-5, but {} is not described so", size.place.name));
                }
                let Returning::Item(to) = &invoke.returning else { return wrong(format!("the method {method:?} gives back a POINTER, but INVOKE has no RETURNING")) };
                if !matches!(&*to.kind, Kind::Pointer(_)) {
                    return wrong(format!("the method {method:?} gives back a POINTER, but {} is not one", to.name));
                }
                let asked = self.integer(&size.place)? as u32;
                match self.new_storage(cobaltite_runtime::Decimal::new(malloc_size(asked) as i128, 0)) {
                    Some((_, address)) => {
                        self.addresses.get_mut().is_of(address, cobaltite_runtime::pointer::Origin::ClassLibrary, None, false);
                        Call { m: self, invoke }.put_address(address)?
                    }
                    None => return self.raise_number(method, object, invoke, NO_MEMORY),
                }
            }
            // "Deallocate memory pointed to by lnkPtr. This memory must have been allocated using
            // malloc method" (clbase0f), which the source of Base in Personal COBOL for Windows 1.1 frees
            // with CBL_FREE_MEM.
            "dealloc" => {
                let [pointer] = arguments else { return wrong(format!("the method {method:?} takes a POINTER")) };
                if !matches!(&*pointer.place.kind, Kind::Pointer(_)) {
                    return wrong(format!("the method {method:?} takes a POINTER, but {} is not one", pointer.place.name));
                }
                if let Returning::Item(to) = &invoke.returning {
                    return wrong(format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", to.name));
                }
                let Kind::Pointer(p) = &*pointer.place.kind else { unreachable!("it is a POINTER") };
                let address = p.get(&self.memory[self.range(&pointer.place)?]);
                if self.give_back(address).is_none() {
                    return wrong(dealloc_refused(&pointer.place.name));
                }
            }
            // The message for which Base sent "doesNotUnderstand" to a method which still runs, see
            // `not_understood` of the class library in cobaltite-runtime.
            "whatdidntIUnderstand" => {
                no_arguments(method)?;
                let running = self.not_understood.last().filter(|n| n.1 == object).map(|n| n.2.as_str());
                let message = cobaltite_runtime::objects::not_understood(self.unspecified(), running).map_err(Problem::Text)?;
                let made = self.new_characters(self.in_source(method, &message)?);
                self.give_object(method, invoke, Some(made))?;
            }
            m if cobaltite_runtime::components::SIGNALLING.contains(&m) => return self.to_component(m, object, invoke, arguments),
            // See `ANSWERING_FALSE` of the class library in cobaltite-runtime.
            m if cobaltite_runtime::objects::ANSWERING_FALSE.contains(&m) => {
                no_arguments(method)?;
                self.give_boolean(method, invoke, false, "PIC 99 COMP-5")?;
            }
            // "Return false this is not a metaclass" of Base (clbase1b) and "Return true this is a
            // metaclass" of Behavior (clbeha0e), of which class objects are instances.
            "isMetaClass" => {
                no_arguments(method)?;
                self.give_boolean(method, invoke, is_class, "PIC 99 COMP-5")?;
            }
            // "Default is to do nothing but return true so other idle interested parties can be
            // called" (clbase0p).
            "doIdleProcessing" => {
                no_arguments(method)?;
                self.give_boolean(method, invoke, true, "PIC 99 COMP-5")?;
            }
            // "By default prepareToBeSaved will do nothing" (clbase1o); "Dummy method so we can
            // write a trigger to run a class" (clbase1p); "Empty initialization method for
            // extension classes" (clbeha0l).
            "prepareToBeSaved" | "readyForApplicationStart" | "initializeClassExtension" if method != "initializeClassExtension" || is_class => {
                no_arguments(method)?;
                if let Returning::Item(to) = &invoke.returning {
                    return wrong(format!("the method {method:?} gives nothing back, but INVOKE has {} after RETURNING", to.name));
                }
            }
            // "Return the class of the receiver as the default implementation of species"
            // (clbase22), as "class".
            "species" if !is_class => {
                no_arguments(method)?;
                let made = self.class_object(class)?;
                self.give_object(method, invoke, Some(made))?;
            }
            // "Return self as the base Class for a class (unless the class is a cloned class)"
            // (clbeha04): a class written in COBOL is not a clone.
            "baseClass" if is_class => {
                no_arguments(method)?;
                self.give_object(method, invoke, Some(object))?;
            }
            // "Return the superclass of this class" (clbeha0o).
            "superclass" if is_class => {
                no_arguments(method)?;
                let Some(&parent) = self.hierarchy(class)?.get(1) else {
                    let name = self.class_name(class);
                    return wrong(format!("not supported: \"superclass\" of {name}, which inherits from Base, which is not a class written in COBOL"));
                };
                let made = self.class_object(parent)?;
                self.give_object(method, invoke, Some(made))?;
            }
            // "Return true if this instance is an instance of the class lnkClass or if its class
            // inherits either directly or indirectly from lnkClass" (clbase1j); "Return true if
            // lnkClass is the a superclass of this class" (clbeha0f), and "the superclass"
            // (clbeha0n).
            "isTypeOf" | "isSubclass" | "isimmediatesubclass" if is_class == (method != "isTypeOf") => {
                let [asked] = arguments else { return wrong(format!("the method {method:?} has one parameter")) };
                if !matches!(&*asked.place.kind, Kind::Object) {
                    return wrong(format!("the method {method:?} takes a class, but {} is not an object reference", asked.place.name));
                }
                let k = self.object_in(&asked.place)?.filter(|&o| self.objects[o].is_class).and_then(|o| self.objects[o].class);
                let Some(k) = k else {
                    return wrong(format!("not supported: {method:?} with {}, which is not the class object of a class written in COBOL", asked.place.name));
                };
                let classes = self.hierarchy(class)?;
                let is = match method {
                    "isTypeOf" => classes.contains(&k),
                    "isSubclass" => classes[1..].contains(&k),
                    _ => classes.get(1) == Some(&k),
                };
                self.give_boolean(method, invoke, is, "PIC 99 COMP-5")?;
            }
            // "Report an error for this instance using ErrNumber, and a collection of text
            // strings" (clbase1n), and "raiseException", which "is implemented in the Base
            // class" (20.2.2 of "OO Programming with Object COBOL").
            "raiseException" | "raiseExceptionWithTextCollection" => return self.raise_exception(method, object, invoke, arguments),
            // "Answer true if we are in a DBCS environment otherwise return false" (clbase14), by
            // the rule run.dbcs-environment, see `dbcs_environment` of the class library.
            "isDBCSEnvironment" => {
                no_arguments(method)?;
                let is = cobaltite_runtime::objects::dbcs_environment(self.rules().dbcs_environment, "Base").map_err(Problem::Text)?;
                self.give_boolean(method, invoke, is, "PIC 99 COMP-5")?;
            }
            _ => {
                let of = if OF_BEHAVIOR.contains(&method) && is_class { "Behavior" } else { "Base" };
                return wrong(cobaltite_runtime::objects::not_executed(self.unspecified(), method, of));
            }
        }
        Ok(invoke.then)
    }

    /// [MF] True or false, see `give_boolean` of the class library in cobaltite-runtime.
    fn give_boolean(&mut self, method: &str, invoke: &Invoke, value: bool, picture: &str) -> Result1<()> {
        Call { m: self, invoke }.give_boolean(method, value, picture)
    }

    /// [MF] An object reference, see `give_object` of the class library in cobaltite-runtime.
    /// [MF] "The ABSTRACT clause indicates that class-name-1 is an abstract class. You cannot create
    /// an instance of an abstract class" (17.2 Class Definition of lrooxt in Object COBOL 4.1): the
    /// class library raises the exception 23, "Did not create instance" (behavior.cbl, oocobol.err
    /// of Personal COBOL 1.1).
    fn not_abstract(&mut self, class: usize, method: &str) -> Result1<()> {
        if matches!(&self.programs[class].unit, Unit::Class { is_abstract: true, .. }) {
            return raised(format!("{method:?} of the abstract class {}, as \"You cannot create an instance of an abstract class\" (17.2 Class Definition of lrooxt in Object COBOL 4.1)", self.class_name(class)));
        }
        Ok(())
    }

    fn give_object(&mut self, method: &str, invoke: &Invoke, object: Option<usize>) -> Result1<()> {
        Call { m: self, invoke }.give_object(method, object)
    }

    /// [MF] "Return a shallow copy of the receiver" (clbase03, clbase0d), of an object written in
    /// COBOL: object references in it refer to the same objects, and what is not known of its data is
    /// not known of the copy. It has connectors of its own, as an object at first; whether a file which the object has open
    /// is open there too, no page tells: UOO134.
    fn shallow_copy(&mut self, object: usize) -> Result1<usize> {
        if let Some(&open) = self.own_connectors(object).iter().find(|&&f| self.files[f].connection.opened.is_open()) {
            copies_open_file(&self.files[open].file.name, self.unspecified()).map_err(Problem::Text)?;
        }
        let mut data = Vec::new();
        for &(unit, at) in &self.objects[object].data.clone() {
            let size = self.programs[unit].memory.len();
            let base = self.memory.len();
            let taken = self.unknown.taken(&(at..at + size));
            self.memory.extend_from_within(at..at + size);
            // The recorder does not see what the vector itself does.
            self.memory.read(at..at + size);
            self.memory.wrote(base..base + size);
            self.unknown.put(&taken, base..base + size);
            data.push((unit, base));
        }
        let class = self.objects[object].class;
        let files = self.files_of_object(&data)?;
        self.objects.push(Instance { class, data, files, is_class: false, is_gone: false, library: None });
        Ok(self.objects.len() - 1)
    }
}

impl<'a> Machine<'a> {
    /// [MF] PIC S9(9) COMP-5, see `give_integer` of the class library in cobaltite-runtime.
    fn give_integer(&mut self, method: &str, invoke: &Invoke, value: i32) -> Result1<()> {
        Call { m: self, invoke }.give_integer(method, value)
    }

    /// [MF] The bytes of a data item which a method of the class library reads.
    fn item_bytes(&self, place: &Place) -> Result1<Vec<u8>> {
        Ok(self.memory[self.range(place)?].to_vec())
    }

    /// [MF] Characters, see `give_bytes` of the class library in cobaltite-runtime.
    fn give_bytes(&mut self, method: &str, invoke: &Invoke, bytes: &[u8]) -> Result1<()> {
        Call { m: self, invoke }.give_bytes(method, bytes)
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
}

impl<'a> Machine<'a> {
    /// [MF] A CharacterArray with these characters.
    fn new_characters(&mut self, characters: Vec<u8>) -> usize {
        self.new_text(characters, Text::CharacterArray)
    }

    /// [MF] A CharacterArray or ByteArray with these characters.
    fn new_text(&mut self, characters: Vec<u8>, text: Text) -> usize {
        self.objects.push(Instance { class: None, data: Vec::new(), files: Vec::new(), is_class: false, is_gone: false, library: Some(Library::Characters(characters, text)) });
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
            return wrong(decide("UOO006", self.unspecified(), format!(
                "not supported: {method:?} of an object of {word}, whose file is {name:?}: whether the class library takes the name of CLASS-ID or that of the file, the manual does not tell"
            )));
        }
        Ok(name.clone())
    }

    /// [MF] The bytes of a text with a name which the class library gives the program, in the
    /// encoding of its source, as `name_in_source` reads its names: see `text_in_encoding` of the
    /// class library in cobaltite-runtime.
    fn in_source(&self, method: &str, text: &str) -> Result1<Vec<u8>> {
        let encoding = self.programs[self.current.program].source_encoding.as_deref();
        text_in_encoding(method, cobaltite_core::util::encode_with(text, encoding), encoding).map_err(Problem::Text)
    }
}

impl<'a> Machine<'a> {
    /// [MF] A message to the NilObject, see `to_nil` of the class library in cobaltite-runtime.
    fn to_nil(&mut self, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_nil(&mut Call { m: self, invoke }, arguments, name)?;
        Ok(invoke.then)
    }
}

impl<'a> Machine<'a> {
    /// [MF] SET of an object reference to the class object of a class: of one written in COBOL,
    /// or of CharacterArray, ByteArray, Dictionary, IdentityDictionary, Association, Bag, Array,
    /// OrderedCollection, ValueSet or IdentitySet of the class library.
    pub(crate) fn set_class(&mut self, to: &Place, class: &str) -> Result1<()> {
        let object = match self.class(class) {
            Some(c) => self.class_object(c)?,
            None => class_object(self, class)?,
        };
        let range = self.range(to)?;
        self.put_object(range, Some(object));
        Ok(())
    }

    /// [MF] A message to a class of the class library, see `to_library_class` of the class
    /// library in cobaltite-runtime.
    fn to_library_class(&mut self, class: &str, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let left = to_library_class(&mut Call { m: self, invoke }, class, arguments, name)?;
        self.to_left(left, None, invoke, arguments, name)
    }

    /// [MF] A message to an object of the class library, see `to_library` of the class library
    /// in cobaltite-runtime.
    fn to_library(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let left = to_library(&mut Call { m: self, invoke }, object, arguments, name)?;
        self.to_left(left, Some(object), invoke, arguments, name)
    }

    /// [MF] What the class library leaves to the interpreter: methods which execute methods
    /// written in COBOL.
    fn to_left(&mut self, left: Option<Left>, object: Option<usize>, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        match (left, object) {
            (None, _) => Ok(invoke.then),
            (Some(Left::Callbacks { is_callback }), _) => self.to_callbacks(is_callback, invoke, arguments, name),
            (Some(Left::ExceptionManager), _) => self.to_exception_manager(invoke, arguments, name),
            (Some(Left::Sorted), Some(o)) => self.to_sorted(o, invoke, arguments, name),
            (Some(Left::Callback), Some(o)) => self.to_callback(o, invoke, arguments, name),
            (Some(Left::Finalize { elements, removed }), Some(o)) => self.finalize_elements(o, invoke, elements, removed),
            (Some(Left::Sort { collection, elements }), _) => self.sort_into(collection, invoke, cobaltite_runtime::objects::Sorter::sorting(elements)),
            (Some(Left::Iterate(iteration)), Some(_)) => self.iterate(invoke, iteration),
            (Some(Left::Dependent(method)), Some(o)) => self.of_dependent(method, o, invoke, arguments),
            (Some(Left::QuitIteration), Some(o)) => {
                self.quit_iteration(o)?;
                Ok(invoke.then)
            }
            (Some(_), None) => unreachable!("a class of the class library leaves only \"new\" of Callback and the ExceptionManager"),
        }
    }








    /// [MF] Sends "finalize" to the elements which "removeFirstandFinalize" or
    /// "removeLastandFinalize" of `collection` removed, as dynarray.cbl of Personal COBOL 1.1
    /// does: see `Left::Finalize` of the class library in cobaltite-runtime. A method "finalize"
    /// written in COBOL is entered as the INVOKE of the collection would enter its own, and the
    /// INVOKE is executed again when it comes back, as after the initialization of a class
    /// (11.4.2); then the next element gets it.
    fn finalize_elements(&mut self, collection: usize, invoke: &'a Invoke, elements: Vec<usize>, removed: bool) -> Result1<BlockId> {
        self.finalizings.push(Finalizing { invoke, depth: self.callers.len(), collection, waiting: elements.into(), removed });
        self.go_on_finalizing()
    }

    /// [MF] Where the INVOKE goes on, if it is that of a collection which sends "finalize" to its
    /// elements, after the method of one came back.
    fn finalize_again(&mut self, invoke: &'a Invoke) -> Result1<Option<BlockId>> {
        match self.finalizings.last() {
            Some(f) if std::ptr::eq(f.invoke, invoke) && f.depth == self.callers.len() => self.go_on_finalizing().map(Some),
            _ => Ok(None),
        }
    }

    /// [MF] "finalize" to the elements which wait for it, until one has a method of it written in
    /// COBOL or none is left.
    fn go_on_finalizing(&mut self) -> Result1<BlockId> {
        loop {
            let f = self.finalizings.last_mut().expect("elements wait for \"finalize\"");
            let invoke = f.invoke;
            let Some(e) = f.waiting.pop_front() else {
                self.finalizings.pop();
                return Ok(invoke.then);
            };
            let removed = f.removed;
            let what = self.object_for_people(e);
            if self.objects[e].is_gone {
                return wrong(finalize_gone(&what, removed));
            }
            if self.objects[e].is_class {
                return wrong(finalize_class_refused(&what));
            }
            if self.objects[e].library.is_some() {
                // Each object of the class library is destroyed, as by "finalize" of Base, with
                // a collection "but not the objects stored within the collection" (clbase0u,
                // clcoll0n); what it gives back dynarray.cbl does not look at.
                Make::finalize(self, e);
                continue;
            }
            let class = self.objects[e].class.expect("objects of Micro Focus have a class");
            let classes = self.hierarchy(class)?;
            let Some(method) = self.method_by_name(&classes, false, "finalize")? else {
                if !self.has_base(class)? {
                    self.dispatch(e, classes, invoke, &[], "finalize", &[])?;
                    unreachable!("an object which does not inherit from Base does not understand \"finalize\"");
                }
                // That of Base, as `of_library` has it.
                self.destroy(e)?;
                continue;
            };
            if !self.programs[method].parameters.is_empty() {
                return wrong(finalize_parameters(&what, removed));
            }
            let entry = self.enter_method(method, e, invoke, Vec::new(), Vec::new(), false)?;
            self.current.again = Some(self.block);
            return Ok(entry);
        }
    }

    /// [MF] A message to an OrderedCollection, see `to_ordered` of the class library in cobaltite-runtime.
    fn to_ordered(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        to_ordered(&mut Call { m: self, invoke }, object, arguments, name)?;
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
        let (message, bytes) = self.named_by(which, &format!("the method \"new\" of {which}"), message)?;
        let parameters = parameters.iter().map(|p| self.address_of(which, "new", p)).collect::<Result1<Vec<_>>>()?;
        let library = match receiver {
            Some(receiver) => Library::Callback { receiver, message, bytes, parameters },
            None => Library::EntryCallback { entry: message, bytes, parameters },
        };
        self.objects.push(Instance { class: None, data: Vec::new(), files: Vec::new(), is_class: false, is_gone: false, library: Some(library) });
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
        Ok(self.named_by(which, of, argument)?.0)
    }

    /// [`Self::message_of`] with the bytes which the program gave for the name, which "getMessage" gives back.
    fn named_by(&self, which: &str, of: &str, argument: &Argument) -> Result1<(String, Vec<u8>)> {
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
            return wrong(decide("UOO007", self.unspecified(), format!("not supported: a name of {} characters for {which}, as \"the maximum message length is 30 characters\" and the pages do not tell what happens to a longer one", name.len())));
        }
        Ok((self.name_in_source(name, &format!("the name which {} gives to {which}", argument.place.name))?, name.to_vec()))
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
        let (receiver, message, named, parameters) = match self.objects[object].library.clone() {
            Some(Library::Callback { receiver, message, bytes, parameters }) => (Some(receiver), message, bytes, parameters),
            Some(Library::EntryCallback { entry, bytes, parameters }) => (None, entry, bytes, parameters),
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
            // The bytes which the program gave, not the UTF-8 of their characters.
            let mut bytes = named;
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
                return wrong(decide("UOO008", self.unspecified(), format!("not supported: \"getParameter\" {i} of {which} with {} parameters, as the page does not tell what it gives back then (clentr07)", parameters.len())));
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
                    return wrong(decide("UOO009", self.unspecified(), format!("not supported: \"equal\" of entryCallbacks for {message:?} and {entry:?}, as the page does not tell whether names of entry-points have case")));
                }
                (None, Some(Library::EntryCallback { entry, .. })) => entry == message,
                (None, Some(Library::Callback { .. })) => {
                    return wrong(decide("UOO010", self.unspecified(), "not supported: \"equal\" of an entryCallback with a Callback, as the page does not tell whether a Callback is \"an instance of EntryCallback\" for it".into()));
                }
                _ => false,
            };
            self.give_boolean("equal", invoke, is_same, "PIC 99 COMP-5")?;
        } else if is("active") {
            // "Return true if this bound method is executing in the current call chain"
            // (clentr01).
            no_arguments("active")?;
            let is_active = self.is_callback_active(receiver, "active", &message)?;
            self.give_boolean("active", invoke, is_active, "PIC 99 COMP-5")?;
        } else if is("finalize") {
            // Of Callback: "Destroys the object to which this message is sent. The result is
            // always set to null" (clcalb03); of entryCallback: "Destroy this callback if it is
            // not on the stack" (clentr05), and what it does if it is, the page does not tell.
            no_arguments("finalize")?;
            if receiver.is_none() && self.is_callback_active(None, "finalize", &message)? {
                return wrong(format!("not supported: \"finalize\" of an entryCallback for {message:?}, which is executing, as the page tells only that it destroys one \"if it is not on the stack\" (clentr05)"));
            }
            self.objects[object].is_gone = true;
            self.give_object("finalize", invoke, None)?;
        } else {
            return wrong(callback_refused(which, name));
        }
        Ok(invoke.then)
    }

    /// [MF] Whether the method of a Callback for its receiver, or the program of an entryCallback,
    /// is executing, for the message `method`.
    fn is_callback_active(&self, receiver: Option<usize>, method: &str, message: &str) -> Result1<bool> {
        match receiver {
            // The system exception handler of the class library ends the run.
            Some(r) if self.objects[r].library.is_some() => Ok(false),
            Some(r) => {
                let class = self.objects[r].class.expect("objects of Micro Focus have a class");
                let Some(method) = self.method_by_name(&self.hierarchy(class)?, self.objects[r].is_class, message)? else { return Ok(false) };
                Ok(std::iter::once(&self.current).chain(&self.callers).any(|f| f.program == method && f.object == Some(r)))
            }
            None => self.is_name_executing(method, message),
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
        if receiver.is_some_and(|r| self.objects[r].library.is_some()) {
            // The Callback of the system exception handler of the class library, whose method has
            // "procedure division using anobject errnumber", with "01 errnumber pic x(4) comp-5"
            // (base.cbl of Personal COBOL for Windows 1.1).
            let [anobject, number] = arguments else {
                return wrong("\"invoke\" of the Callback of the system exception handler of the class library takes the object and the exception number".into());
            };
            if !matches!(&*anobject.place.kind, Kind::Object) {
                return wrong(format!("the system exception handler of the class library takes the object in an object reference, but {} is not one", anobject.place.name));
            }
            let is_number = number.place.size == 4 && matches!(&*number.place.kind, Kind::Number(n) if n.scale == 0 && is_little(n).is_some());
            if !is_number {
                return wrong(format!("the system exception handler of the class library takes the exception number in PIC X(4) COMP-5, but {} is not described so", number.place.name));
            }
            let object = self.object_in(&anobject.place)?;
            let id = self.integer(&number.place)?;
            return self.default_handler(object, id, invoke);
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
            // As a CALL without a phrase.
            let by = cobaltite_runtime::programs::By::Call;
            self.settles(&cobaltite_runtime::letters::Wanted { name: message, in_capitals: None, by, is_dynamic: true }, false)?;
            let (found, name) = match self.find(by, message, true)? {
                Some(id) => (Some(id), ByName::Own),
                None => (self.found_by_file(message, true).map_err(Problem::Text)?, ByName::File),
            };
            let Some(id) = found else {
                return wrong(format!("not supported: \"invoke\" of an entryCallback for {message:?}, which is not a program of this run"));
            };
            if name == ByName::Own {
                self.has_no_other(id, "CALL")?;
            }
            self.has_one_name(id, "CALL", name)?;
            self.there_by[id] = Some(name);
            cobaltite_ir::check_called_by_system(&self.programs[id], "\"invoke\" of an entryCallback", self.policy()).map_err(Problem::Text)?;
            self.check_addresses(id, parameters.len(), which)?;
            let returning = match &invoke.returning {
                Returning::Nothing => None,
                r => Some(r),
            };
            self.pending_held = returning.map(|_| self.current.invoke_held.clone());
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
        self.enter_method(method, r, invoke, parameters, copies, true)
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
    /// (clexpt00). "register", "cancel", "getSystemHandler" and "setSystemHandler" are executed,
    /// and "errorMessage" and "querymessagefile" (see `error_message` and `query_message_file` of
    /// cobaltite-runtime); the others are not (`exception_manager_refusal`).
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
                return wrong(decide("UOO011", self.unspecified(), format!("not supported: \"register\" of {} again, which has an exception handler, as the pages do not tell whether the new one replaces it", self.object_for_people(object))));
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
        } else if is("errorMessage") {
            error_message(&mut Call { m: self, invoke }, arguments)?;
        } else if is("querymessagefile") {
            query_message_file(&mut Call { m: self, invoke }, arguments)?;
        } else if is("getSystemHandler") {
            // "Return the system handler" (clexpt04).
            if !arguments.is_empty() {
                return wrong("the method \"getSystemHandler\" has no parameters, but INVOKE has USING".into());
            }
            let handler = self.system_handler_now()?;
            self.give_object("getSystemHandler", invoke, handler)?;
        } else if is("setSystemHandler") {
            // "Overrides the system handler and returns the previous system handler" (clexpt09):
            // any object or null, which the ExceptionManager keeps as it is (exptnmgr.cbl of
            // Personal COBOL for Windows 1.1), and which `raise_exception` checks.
            let [new] = arguments else { return wrong("the method \"setSystemHandler\" has one parameter".into()) };
            if !matches!(&*new.place.kind, Kind::Object) {
                return wrong(format!("the method \"setSystemHandler\" takes an object reference, but {} is not one", new.place.name));
            }
            let handler = match self.object_in(&new.place)? {
                Some(o) if self.objects[o].is_gone => return wrong(format!("{} refers to an object which \"finalize\" destroyed", new.place.name)),
                o => o,
            };
            let old = self.system_handler_now()?;
            self.system_handler = Some(handler);
            set_own_system_handler(handler.is_some_and(|h| !is_default_handler(self, h)));
            self.give_object("setSystemHandler", invoke, old)?;
        } else {
            return wrong(exception_manager_refusal(name));
        }
        Ok(invoke.then)
    }

    /// [MF] The system exception handler: the Callback of the class library until
    /// "setSystemHandler" sets another (`default_handler` of cobaltite-runtime).
    fn system_handler_now(&mut self) -> Result1<Option<usize>> {
        if let Some(handler) = self.system_handler {
            return Ok(handler);
        }
        let handler = default_handler(self)?;
        self.system_handler = Some(Some(handler));
        Ok(Some(handler))
    }

    /// [MF] The system exception handler of the class library: it displays what
    /// `default_handler_text` of cobaltite-runtime tells for an exception of an object, reads a
    /// line as `accept achar` does, and ends the run as `stop run` does ("defaultHandler" of
    /// base.cbl of Personal COBOL for Windows 1.1).
    fn default_handler(&mut self, object: Option<usize>, id: i128, invoke: &'a Invoke) -> Result1<BlockId> {
        let description = self.handler_description(object, id)?;
        let text = default_handler_text(id, description).map_err(Problem::Text)?;
        let bytes = self.in_source("description", &text)?;
        self.write_out(&bytes)?;
        self.out.flush()?;
        if self.input.read_until(b'\n', &mut Vec::new())? == 0 {
            return wrong("there is nothing more to ACCEPT, which the system exception handler of the class library does after \"Hit enter to terminate program.\"".into());
        }
        self.is_stopping = true;
        Ok(invoke.then)
    }

    /// [MF] The "description" of the object which the system exception handler of the class
    /// library displays, or why it is not known: Base gives "an instance of the class" and the
    /// name for an object of a class written in COBOL (17.4.1), and a method of its own for it is
    /// not executed from there.
    fn handler_description(&self, object: Option<usize>, id: i128) -> Result1<Result<String, String>> {
        let refused = |what: String, why: &str| Ok(Err(format!("not supported: the exception {id} of {what} for the system exception handler of the class library, which displays the \"description\" of it (base.cbl of Personal COBOL for Windows 1.1), {why}")));
        let Some(o) = object else { return refused("null".into(), "which is the NilObject") };
        if self.objects[o].library.is_some() {
            return refused("an object of the class library".into(), "whose \"description\" no page tells");
        }
        let class = self.objects[o].class.expect("objects of Micro Focus have a class");
        if self.objects[o].is_class {
            return refused(self.object_for_people(o), "whose \"description\" no page tells");
        }
        if self.method_by_name(&self.hierarchy(class)?, false, "description")?.is_some() {
            return refused(self.object_for_people(o), "which has a method of its own for it, which is not executed from there");
        }
        Ok(Ok(format!("an instance of the class {}", self.name_for_people("description", class)?)))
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
    /// message, then terminates the application" (20.2.2), see `default_handler`.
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
        self.to_handler(method, object, invoke, id, addresses, arguments)
    }

    /// [MF] An exception which a method of Base raises itself, as the source of Base in Personal
    /// COBOL for Windows 1.1 does with "raiseException" and a PIC X(4) COMP-5 item of its
    /// LOCAL-STORAGE: here the item is storage of its own, which stays.
    fn raise_number(&mut self, method: &str, object: usize, invoke: &'a Invoke, id: u32) -> Result1<BlockId> {
        let Some((block, _)) = self.new_storage(cobaltite_runtime::Decimal::new(4, 0)) else {
            return wrong(format!("there is no room for the exception number of {method:?}"));
        };
        let is_little = self.programs[self.current.program].rules.is_little_endian;
        self.memory[block.clone()].copy_from_slice(&if is_little { id.to_le_bytes() } else { id.to_be_bytes() });
        self.to_handler(method, object, invoke, id as i128, vec![block], &[])
    }

    /// [MF] The exception handler of the object gets the exception `id`, whose number and
    /// collection are at `addresses`, see `raise_exception`.
    fn to_handler(&mut self, method: &str, object: usize, invoke: &'a Invoke, id: i128, addresses: Vec<Range<usize>>, arguments: &'a [Argument]) -> Result1<BlockId> {
        // The handler registered for the object or its class, else the system handler, and if
        // that is null or "active", the system handler of the class library (exptnmgr.cbl of
        // Personal COBOL for Windows 1.1).
        let handler = match self.handler_for(object)? {
            Some(c) => Some(c),
            None => self.system_handler.flatten(),
        };
        if handler.is_some_and(|h| self.objects[h].is_gone) {
            return wrong(format!("the exception handler of {} is a Callback which \"finalize\" destroyed", self.object_for_people(object)));
        }
        let handler = match handler.map(|h| (h, self.objects[h].library.clone())) {
            Some((h, _)) if is_default_handler(self, h) => None,
            Some((_, Some(Library::Callback { receiver, message, .. }))) if self.is_callback_active(Some(receiver), "active", &message)? => None,
            Some((h, Some(Library::Callback { .. }))) => Some(h),
            Some((_, Some(Library::EntryCallback { .. }))) => {
                return wrong("not supported: an entryCallback as the system exception handler, as an exception handler is \"a CallBack pointing to a method\" (clexpt06)".into());
            }
            Some(_) => return wrong(format!("not supported: the exception {id} of {}, whose system exception handler is no Callback, to which the ExceptionManager sends \"invoke\"", self.object_for_people(object))),
            None => None,
        };
        let Some(handler) = handler else { return self.default_handler(Some(object), id, invoke) };
        let Some(Library::Callback { receiver, message, parameters, .. }) = self.objects[handler].library.clone() else { unreachable!("it is a Callback") };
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
            Invoked::Data => unreachable!("INVOKE ... AS sends messages to intrinsic data, which raise no exceptions"),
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

    fn name_in(&self, bytes: &[u8], what: &str) -> Result1<String> {
        self.name_in_source(bytes, what)
    }

    fn shape(&self, argument: &Argument) -> u32 {
        shape_of(&argument.place.kind)
    }

    fn bytes_of(&self, argument: &Argument) -> Result1<Vec<u8>> {
        self.item_bytes(&argument.place)
    }

    fn object_in(&self, argument: &Argument) -> Result1<Option<usize>> {
        Machine::object_in(self, &argument.place)
    }

    fn library(&self, object: usize) -> Option<&Library> {
        self.objects[object].library.as_ref()
    }

    fn is_gone(&self, object: usize) -> bool {
        self.objects[object].is_gone
    }

    fn is_class(&self, object: usize) -> bool {
        self.objects[object].is_class
    }

    fn count(&self) -> usize {
        self.objects.len()
    }

    fn object_for_people(&self, object: usize) -> String {
        Machine::object_for_people(self, object)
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

    /// That of the source file of the INVOKE, in compiled programs too.
    fn unspecified(&self) -> &cobaltite_rules::unspecified::Policy {
        self.policy()
    }

    fn is_finalizing(&self, object: usize) -> bool {
        self.finalizings.iter().any(|f| f.removed && f.collection == object)
    }
}

/// [MF] A collection which sends "finalize" to the elements which "removeFirstandFinalize" or
/// "removeLastandFinalize" removed, and the INVOKE of it, which is executed again after a
/// method "finalize" written in COBOL.
pub(crate) struct Finalizing<'a> {
    invoke: &'a Invoke,
    /// How many callers the INVOKE had.
    depth: usize,
    collection: usize,
    waiting: VecDeque<usize>,
    /// Whether the collection removed them, or holds them, of "deepFinalizeWithDepth".
    removed: bool,
}

/// [MF] An INVOKE of a method of the class library in cobaltite-runtime.
struct Call<'m, 'a, 'i> {
    m: &'m mut Machine<'a>,
    invoke: &'i Invoke,
}

impl Objects for Call<'_, '_, '_> {
    type Arg = Argument;
    type Error = Problem;

    fn name_of(&self, argument: &Argument) -> String {
        Objects::name_of(&*self.m, argument)
    }

    fn name_in(&self, bytes: &[u8], what: &str) -> Result1<String> {
        self.m.name_in_source(bytes, what)
    }

    fn shape(&self, argument: &Argument) -> u32 {
        Objects::shape(&*self.m, argument)
    }

    fn bytes_of(&self, argument: &Argument) -> Result1<Vec<u8>> {
        Objects::bytes_of(&*self.m, argument)
    }

    fn object_in(&self, argument: &Argument) -> Result1<Option<usize>> {
        Objects::object_in(&*self.m, argument)
    }

    fn library(&self, object: usize) -> Option<&Library> {
        Objects::library(&*self.m, object)
    }

    fn is_gone(&self, object: usize) -> bool {
        Objects::is_gone(&*self.m, object)
    }

    fn is_class(&self, object: usize) -> bool {
        Objects::is_class(&*self.m, object)
    }

    fn count(&self) -> usize {
        Objects::count(&*self.m)
    }

    fn own_method(&self, object: usize, name: &str) -> Result1<Option<String>> {
        Objects::own_method(&*self.m, object, name)
    }

    fn object_for_people(&self, object: usize) -> String {
        Machine::object_for_people(&*self.m, object)
    }

    fn error_text(error: Problem) -> String {
        <Machine as Objects>::error_text(error)
    }

    fn unspecified(&self) -> &cobaltite_rules::unspecified::Policy {
        Objects::unspecified(&*self.m)
    }

    fn is_finalizing(&self, object: usize) -> bool {
        Objects::is_finalizing(&*self.m, object)
    }
}

impl Make for Machine<'_> {
    fn set_library(&mut self, object: usize, library: Library) {
        self.objects[object].library = Some(library);
    }

    fn finalize(&mut self, object: usize) {
        self.objects[object].is_gone = true;
        // That of Dependent "Cleans up the dependency links before finalizing this object"
        // (dependnt.cbl of Personal COBOL 1.1), which those of the collections and Callback send.
        self.dependents.forget(object);
    }

    fn new_library(&mut self, library: Library, is_class: bool) -> usize {
        self.objects.push(Instance { class: None, data: Vec::new(), files: Vec::new(), is_class, is_gone: false, library: Some(library) });
        self.objects.len() - 1
    }

    fn forget(&mut self, element: usize) {
        if element + 1 == self.objects.len() && matches!(self.objects[element].library, Some(Library::Value(..))) {
            self.objects.pop();
        }
    }
}

impl Make for Call<'_, '_, '_> {
    fn set_library(&mut self, object: usize, library: Library) {
        Make::set_library(&mut *self.m, object, library)
    }

    fn finalize(&mut self, object: usize) {
        Make::finalize(&mut *self.m, object)
    }

    fn new_library(&mut self, library: Library, is_class: bool) -> usize {
        Make::new_library(&mut *self.m, library, is_class)
    }

    fn forget(&mut self, element: usize) {
        Make::forget(&mut *self.m, element)
    }
}

impl Host for Call<'_, '_, '_> {
    fn is_little_endian(&self) -> bool {
        self.m.rules().is_little_endian
    }

    fn dbcs_environment(&self) -> Option<bool> {
        self.m.rules().dbcs_environment
    }

    fn has_dependents(&self, object: usize) -> bool {
        self.m.dependents.has_any(object)
    }

    fn has_delegate(&self, object: usize) -> bool {
        self.m.delegates.contains_key(&object)
    }

    fn shallow_copy(&mut self, object: usize) -> Result1<usize> {
        self.m.shallow_copy(object)
    }

    fn ask(&self, ask: Ask) -> Result1<Answered> {
        self.m.answer_to(self.invoke, ask)
    }

    fn returning(&self) -> Option<Given> {
        match &self.invoke.returning {
            Returning::Item(to) => Some(Given { name: to.name.clone(), size: held_length(to, &self.m.current.invoke_held).unwrap_or_else(|| cobaltite_ir::returned_size(to)), shape: shape_of(&to.kind) }),
            Returning::Nothing => None,
        }
    }

    fn put_returning(&mut self, bytes: &[u8]) -> Result1<()> {
        let Returning::Item(to) = &self.invoke.returning else { unreachable!("the method checked that INVOKE has RETURNING") };
        let start = self.m.memory.during(RETURNING, || self.m.range_at(to, &self.m.current.invoke_held))?.start;
        let range = start..start + bytes.len();
        self.m.defines(&range);
        // For the check of its class, see `Machine::check_returned`.
        self.m.returned_at = matches!(&*to.kind, Kind::Object).then(|| range.clone());
        self.m.memory[range].copy_from_slice(bytes);
        Ok(())
    }

    fn put_argument(&mut self, argument: &Argument, bytes: &[u8]) -> Result1<()> {
        let range = self.m.range(&argument.place)?;
        self.m.memory[range.start..range.start + bytes.len()].copy_from_slice(bytes);
        Ok(())
    }

    fn put_address(&mut self, address: u64) -> Result1<()> {
        let Returning::Item(to) = &self.invoke.returning else { unreachable!("the method checked that INVOKE has RETURNING") };
        let range = self.m.memory.during(RETURNING, || self.m.range_at(to, &self.m.current.invoke_held))?;
        self.m.defines(&range);
        self.m.put_address_at(to, range, address)
    }

    fn write_out(&mut self, characters: &[u8]) -> Result1<()> {
        self.m.write_out(characters)
    }
}

/// [MF] A signal which is being sent: the INVOKE of "signal", at this number of callers, is
/// executed again after each method which it invokes, until none is left.
pub(crate) struct Signalling {
    depth: usize,
    waiting: std::collections::VecDeque<cobaltite_runtime::components::Delivery>,
    is_waiting: bool,
}

impl<'a> Machine<'a> {
    /// [MF] A message of the component framework of Base, see `components` of cobaltite-runtime:
    /// "signal" invokes the methods of the input components one after the other, each with the
    /// INVOKE to execute again when it comes back.
    fn to_component(&mut self, method: &str, object: usize, invoke: &'a Invoke, arguments: &'a [Argument]) -> Result1<BlockId> {
        use cobaltite_runtime::components::{check_delivery, to_component, Done};
        let depth = self.callers.len();
        let is_going_on = method == "signal" && self.signalling.last().is_some_and(|s| s.depth == depth && s.is_waiting);
        if !is_going_on {
            let mut components = std::mem::take(&mut self.components);
            let has_returning = matches!(invoke.returning, Returning::Item(_));
            let done = to_component(&mut components, &*self, object, method, arguments, has_returning);
            self.components = components;
            match done? {
                Done::Nothing => return Ok(invoke.then),
                Done::Boolean(b) => {
                    self.give_boolean(method, invoke, b, "PIC 99 COMP-5")?;
                    return Ok(invoke.then);
                }
                Done::Deliver(d) => self.signalling.push(Signalling { depth, waiting: d.into(), is_waiting: false }),
            }
        }
        let s = self.signalling.last_mut().expect("a signal is being sent");
        s.is_waiting = false;
        let Some(d) = s.waiting.pop_front() else {
            self.signalling.pop();
            return Ok(invoke.then);
        };
        let class = self.objects[d.receiver].class.expect("components are objects of classes written in COBOL");
        let classes = self.hierarchy(class)?;
        // As INVOKE does, the class is initialized first, and then the INVOKE executed again.
        let uninitialized = classes.iter().rev().find(|&&k| !self.initialized.contains(&k) && matches!(self.programs[k].unit, Unit::Class { initializes: true, .. }));
        if let Some(&k) = uninitialized {
            let s = self.signalling.last_mut().expect("a signal is being sent");
            s.waiting.push_front(d);
            s.is_waiting = true;
            return self.initialize(k, invoke);
        }
        let is_class = self.objects[d.receiver].is_class;
        let Some(m) = self.method_by_name(&classes, is_class, &d.method)? else {
            let what = if is_class { "the class object of" } else { "an object of" };
            return wrong(format!("not supported: the signal to {:?}, which {what} {} has no method of its own for, as no page tells whether it is then sent \"doesNotUnderstand\"", d.method, self.class_name(class)));
        };
        check_delivery(&d, self.programs[m].parameters.len(), &d.method).map_err(Problem::Text)?;
        if self.programs[m].returning.is_some() {
            return wrong(format!("not supported: the signal to the method {:?}, which has RETURNING, as no page tells what becomes of what it gives back", d.method));
        }
        let (parameters, copies) = match d.with_data {
            true => (vec![Some(self.passed_address("signal", &arguments[1])?)], self.copies_of(&arguments[1..])?),
            false => (Vec::new(), Vec::new()),
        };
        self.check_addresses(m, parameters.len(), "a signal")?;
        self.signalling.last_mut().expect("a signal is being sent").is_waiting = true;
        let entered = self.enter_method(m, d.receiver, invoke, parameters, copies, false)?;
        self.current.again = Some(self.block);
        Ok(entered)
    }
}
