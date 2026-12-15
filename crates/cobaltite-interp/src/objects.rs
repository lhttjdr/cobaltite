//! Object-oriented COBOL, as IBM has it for Java: objects, and INVOKE of the methods of classes
//! written in COBOL. java.lang.Object is the root of each hierarchy, with NEW and `equals`, the
//! only of its methods which the manuals name. Objects stay until the run ends.

use std::ops::Range;

use cobaltite_ir::{is_little, BlockId, Invoke, Invoked, Java, Operand, Place, Returning, Unit, ROOT};
use cobaltite_runtime::Kind;

use crate::{Frame, Machine, Problem, Result1};

/// An object.
pub(crate) struct Instance {
    /// The program of its class; `None` for java.lang.Object itself.
    class: Option<usize>,
    /// Where its copy of the data of each OBJECT paragraph starts, by the program of that.
    data: Vec<(usize, usize)>,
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
            if parent == ROOT {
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
        self.objects.push(Instance { class, data });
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
        let saved = self.saved(id)?;
        let base = self.load(id)?;
        for ((place, value), sent) in program.by_value.iter().zip(values).zip(&invoke.arguments) {
            let place = place.as_ref().expect("the parameters of methods are BY VALUE");
            let range = base + place.address..base + place.address + place.size;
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
            self.put_object(base + myself.address..base + myself.address + myself.size, object);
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
            saved,
        };
        self.callers.push(std::mem::replace(&mut self.current, frame));
        self.tell_addresses()?;
        Ok(program.entry)
    }

    /// For a program which is called again before it came back: what its LOCAL-STORAGE and its
    /// parameters have, to be put back when this call comes back.
    pub(crate) fn saved(&self, id: usize) -> Result1<Option<Vec<u8>>> {
        if !self.is_active(id) {
            return Ok(None);
        }
        let p = &self.programs[id];
        if !p.is_recursive {
            return wrong(format!("{} is called again before it came back, but it is not RECURSIVE", p.name));
        }
        if p.uses_pointers || !p.based.is_empty() {
            return wrong(format!("not supported: {} is called again before it came back, and it uses pointers", p.name));
        }
        let base = self.loaded[id].as_ref().expect("it is active").base;
        Ok(Some(p.local.iter().flat_map(|part| self.memory[base + part.start..base + part.end].to_vec()).collect()))
    }

    /// Puts back what [`Self::saved`] gave.
    pub(crate) fn restore(&mut self, id: usize, base: usize, saved: Vec<u8>) {
        let mut at = 0;
        for part in &self.programs[id].local {
            let n = part.len();
            self.memory[base + part.start..base + part.end].copy_from_slice(&saved[at..at + n]);
            at += n;
        }
    }
}
