//! [MF] Native OO COBOL of Micro Focus.
//!
//! A class is a Java class whose one object has the class WORKING-STORAGE. Its CLASS-OBJECT
//! paragraph is the inner class `Factory`, and its OBJECT paragraph `Instance`: each object has
//! one of those of each class of its hierarchy, as in the interpreter. A method is an inner class
//! of these, as a program in another one is, and each invocation is a new object of it: it sees
//! the data of the object it was invoked on, and its parameters are its own.
//!
//! What INVOKE invokes is found when the program runs, by `Cobol.Objects` of the runtime, which
//! also does what the class library does. The program then calls the method as it calls a
//! program. An object reference is a `long`: the number of its object from 1, and 0 for none.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir as ir;
use cobaltite_ir::{End, Invoked, Operand, Passing, Place, Returning};
use cobaltite_runtime::{Kind, Repr};
use cobaltite_semantics::Section;

use crate::areas::assigned;
use crate::calls::{Call, World};
use crate::numbers::{Num, Type, PRIMARY};
use crate::statements::Reach;
use crate::syntax::{error, position, unsupported, Result};
use crate::texts::quoted;
use crate::{key, Error, Translator};

impl World<'_> {
    pub fn unit(&self, id: usize) -> &ir::Unit {
        &self.all[id].1.unit
    }

    /// The class of the run whose file is this one.
    pub fn class_named(&self, name: &str) -> Option<usize> {
        (0..self.all.len()).find(|&i| matches!(self.unit(i), ir::Unit::Class { name: n, .. } if n == name))
    }

    /// The class which a method is in.
    pub fn class_of_method(&self, method: usize) -> usize {
        let unit = self.parents[method].expect("a method is in a factory or object definition");
        self.parents[unit].expect("which is in a class")
    }

    /// The methods in a factory or object definition.
    fn methods_in(&self, unit: usize) -> impl Iterator<Item = (usize, &ir::Method)> {
        (0..self.all.len()).filter(move |&i| self.parents[i] == Some(unit)).filter_map(|i| match self.unit(i) {
            ir::Unit::Method(m) => Some((i, m)),
            _ => None,
        })
    }
}

/// What Java does not have of the classes of a run.
pub(crate) fn unsupported_in(world: &World) -> Vec<Error> {
    let mut errors = Vec::new();
    let mut refuse = |node: &Rc<Tree>, text: String| errors.extend(error::<()>(node, format!("not supported in Java: {text}")).err());
    for (i, (p, l)) in world.all.iter().enumerate() {
        match &l.unit {
            ir::Unit::Class { word, extends: Some(_), .. } => refuse(&p.node, format!("the class extension {word}, yet")),
            ir::Unit::Class { word, initializes: true, .. } => refuse(&p.node, format!("the PROCEDURE DIVISION of the class {word}, yet")),
            ir::Unit::Class { word, with_data: true, .. } => refuse(&p.node, format!("WITH DATA of {word}, yet")),
            ir::Unit::Class { word, parent, .. } if parent != ir::BASE && world.class_named(parent).is_none() => {
                refuse(&p.node, format!("{word}, which inherits from {parent}, which is neither Base nor one of the given classes"));
            }
            ir::Unit::Class { .. } => {}
            ir::Unit::Factory | ir::Unit::Object => {
                let methods: Vec<(usize, &ir::Method)> = world.methods_in(i).collect();
                for (n, (j, m)) in methods.iter().enumerate() {
                    if let Some((_, other)) = methods[..n].iter().find(|(_, o)| o.name.eq_ignore_ascii_case(&m.name)) {
                        let text = format!("the methods {:?} and {:?} of the same paragraph, whose names differ only in case", other.name, m.name);
                        refuse(&world.all[*j].0.node, text);
                    }
                }
            }
            ir::Unit::Method(m) => {
                let shared = p.own_items.clone().any(|item| p.items[item].parent.is_none() && p.items[item].section == Section::WorkingStorage);
                if shared {
                    // The interpreter has it once for each method; here each invocation is an object.
                    refuse(&p.node, format!("the WORKING-STORAGE of the method {:?}, which all its invocations share", m.name));
                }
            }
            ir::Unit::Program => {}
        }
    }
    errors
}

/// What is after RETURNING of INVOKE, as `Cobol.Objects` takes it for the class library.
fn shape(to: &Place) -> &'static str {
    let is_binary = |n: &cobaltite_runtime::Number| n.scale == 0 && matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Wrapped { .. });
    match &*to.kind {
        Kind::Object => "Cobol.Objects.GIVES_OBJECT",
        Kind::Number(n) if to.size == 1 && !n.signed && is_binary(n) => "Cobol.Objects.GIVES_BOOLEAN",
        Kind::Number(n) if to.size == 4 && n.signed && is_binary(n) => "Cobol.Objects.GIVES_INTEGER",
        _ => "Cobol.Objects.GIVES_OTHER",
    }
}

impl<'a> Translator<'a> {
    /// The `Cobol.Objects.Kind` of a class, by its file.
    fn kind_of(&self, class: &str) -> Result<String> {
        match self.world.class_named(class) {
            Some(k) => Ok(format!("{}.KIND", self.world.classes[k])),
            None => self.no(format!("{class}, a class of the class library, yet")),
        }
    }

    /// SELF, SELFCLASS and NIL, which are not items.
    pub(crate) fn object_register(&self, p: &Place) -> Option<String> {
        if !matches!(&*p.kind, Kind::Object) || p.item.is_some() {
            return None;
        }
        let part = || self.program.parent.map(|unit| format!("{}.this.handle", self.world.classes[unit]));
        match p.name.as_str() {
            "NIL" => Some("0L".into()),
            "SELF" => part(),
            "SELFCLASS" => part().map(|h| format!("Cobol.Objects.classOf({h})")),
            _ => None,
        }
    }

    pub(crate) fn invokes(&self) -> bool {
        self.ir.blocks.iter().any(|b| matches!(b.end, End::Invoke(_)))
    }

    /// SET of an object reference, to another one or to none.
    pub(crate) fn set_object(&mut self, to: &Place, from: Option<&Place>, class: Option<&str>) -> Result<()> {
        let mut value = match from {
            Some(p) => self.path(p)?,
            None => "0L".into(),
        };
        // All classes of the run inherit from Base.
        if let Some(c) = class.filter(|c| *c != ir::BASE) {
            value = format!("Cobol.Objects.conforming({value}, {}, {})", self.kind_of(c)?, quoted(to.name.as_bytes()));
        }
        let code = assigned(&self.path(to)?, &value);
        self.method.line(code + ";");
        Ok(())
    }

    /// SET of an object reference to the class object of a class.
    pub(crate) fn set_class(&mut self, to: &Place, class: &str) -> Result<()> {
        let value = format!("Cobol.Objects.classObject({})", self.kind_of(class)?);
        let code = assigned(&self.path(to)?, &value);
        self.method.line(code + ";");
        Ok(())
    }

    /// INVOKE: `Cobol.Objects` finds the method, and the method of the class library does it
    /// all. The others are called here, of those which can have the name.
    pub(crate) fn invoke(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let ends = self.ends.get(&key(&position(s)));
        let found = ends.into_iter().flatten().find_map(|e| match e {
            End::Invoke(i) => Some(&**i),
            _ => None,
        });
        let Some(invoke) = found else { return unsupported(s) };
        let (Some(arguments), Some(method)) = (&invoke.cobol, &invoke.method) else { return unsupported(s) };
        if invoke.otherwise.is_some() {
            return self.no("INVOKE with ON EXCEPTION");
        }
        if arguments.iter().any(|a| matches!(a.passing, Passing::Omitted)) {
            return self.no("INVOKE with OMITTED");
        }
        let (name, known) = match method {
            Operand::Text(bytes) => (quoted(bytes), Some(String::from_utf8_lossy(bytes).trim_end_matches(' ').to_string())),
            Operand::Item(p) if !p.kind.is_national() => (self.text(method, p.size)?.code, None),
            _ => return self.no("the name of a method which is neither a literal nor an item of characters"),
        };
        let (gives, given) = match &invoke.returning {
            Returning::Item(to) => (shape(to), quoted(to.name.as_bytes())),
            _ => ("Cobol.Objects.GIVES_NOTHING", "null".to_string()),
        };
        let mut sent = vec![name, gives.to_string(), given];
        for a in arguments {
            sent.push(match &*a.place.kind {
                Kind::Object => self.path(&a.place)?,
                _ => quoted(a.place.name.as_bytes()),
            });
        }
        let sent = sent.join(", ");
        let send = match &invoke.target {
            Invoked::Class(c) if self.world.class_named(c).is_none() => return self.no(format!("INVOKE of {c}, a class of the class library, yet")),
            Invoked::Class(c) => format!("Cobol.Objects.sendToClass({}, {sent})", self.kind_of(c)?),
            Invoked::Object(p) => format!("Cobol.Objects.send({}, {}, {sent})", self.path(p)?, quoted(p.name.as_bytes())),
            Invoked::Super => {
                let class = self.world.class_of_method(self.id);
                let unit = self.program.parent.expect("a method is in a paragraph");
                format!("Cobol.Objects.sendToSuper({}.this.handle, {}.KIND, {sent})", self.world.classes[unit], self.world.classes[class])
            }
        };
        let found = self.method.names.add("found");
        self.method.line(format!("Object {found} = {send};"));

        let copies = self.operations(s).into_iter().filter_map(|o| match o {
            ir::Operation::Move { from, to } => Some((&to[0], from)),
            _ => None,
        });
        let addresses = self.operations(s).into_iter().filter_map(|o| match o {
            ir::Operation::Point { to, at } if to.len() == 1 => Some((&to[0], at)),
            _ => None,
        });
        let returning = match &invoke.returning {
            Returning::Item(_) => Some(&invoke.returning),
            _ => None,
        };
        let call = Call { copies: copies.collect(), addresses: addresses.collect(), arguments, returning };
        let alone = Call { copies: Vec::new(), addresses: Vec::new(), arguments: &[], returning: None };
        // The methods which can have the name, and "doesNotUnderstand", which gets no arguments.
        let world = self.world;
        let mut first = true;
        for id in 0..world.all.len() {
            let ir::Unit::Method(m) = world.unit(id) else { continue };
            let is_named = known.as_ref().is_none_or(|k| m.name.eq_ignore_ascii_case(k));
            let does_not_understand = m.name.eq_ignore_ascii_case("doesNotUnderstand");
            if !is_named && !does_not_understand {
                continue;
            }
            let class = &world.classes[id];
            let unit = world.parents[id].expect("a method is in a paragraph");
            let type_name = format!("{}.{}.{class}", world.classes[world.class_of_method(id)], world.classes[unit]);
            let variable = self.method.names.add(&crate::names::camel(&world.all[id].1.name));
            for with_arguments in [true, false] {
                if with_arguments && !is_named || !with_arguments && !does_not_understand {
                    continue;
                }
                let test = match with_arguments {
                    true => format!("{found} instanceof {type_name} {variable}"),
                    false => format!("{found} instanceof Cobol.Objects.NotUnderstood notUnderstood && notUnderstood.method instanceof {type_name} {variable}"),
                };
                self.method.line(format!("{}if ({test}) {{", if first { "" } else { "} else " }));
                first = false;
                self.method.indent += 1;
                let failure = match with_arguments {
                    true => self.cannot_call(id, &call),
                    false if !world.all[id].1.parameters.is_empty() || world.all[id].1.returning.is_some() => {
                        let class = &world.all[world.class_of_method(id)].1.name;
                        Some(format!("not supported: \"doesNotUnderstand\" of {class} with parameters or RETURNING, as the manual does not tell what it gets"))
                    }
                    false => None,
                };
                match failure {
                    Some(text) => self.method.line(format!("throw new IllegalStateException({});", quoted(text.as_bytes()))),
                    None => {
                        self.invoked = Some(variable.clone());
                        let called = self.call_one(id, if with_arguments { &call } else { &alone });
                        self.invoked = None;
                        called?;
                    }
                }
                self.method.indent -= 1;
            }
        }
        // What a method of the class library gave back.
        if let Returning::Item(to) = &invoke.returning {
            let given = self.method.names.add("given");
            let (class, value) = match shape(to) {
                "Cobol.Objects.GIVES_OBJECT" => ("Long", given.clone()),
                "Cobol.Objects.GIVES_BOOLEAN" => {
                    let n = Num::new(format!("({given} ? 1 : 0)"), PRIMARY, Type::Int, 2, 0, false);
                    ("Boolean", self.stored_any(n, to, false)?)
                }
                "Cobol.Objects.GIVES_INTEGER" => {
                    let n = Num::new(given.clone(), PRIMARY, Type::Int, i32::MAX as u128 + 1, 0, true);
                    ("Integer", self.stored_any(n, to, false)?)
                }
                _ => ("", String::new()),
            };
            if !class.is_empty() {
                let code = assigned(&self.path(to)?, &value);
                self.method.line(format!("{}if ({found} instanceof {class} {given}) {{", if first { "" } else { "} else " }));
                self.method.line(format!("    {code};"));
                first = false;
            }
        }
        if !first {
            self.method.line("}");
        }
        Ok(Reach::Yes)
    }

    /// Why a method cannot be called with what INVOKE has, as the interpreter tells it.
    fn cannot_call(&self, id: usize, call: &Call) -> Option<String> {
        let to = self.world.all[id].1;
        let ir::Unit::Method(m) = &to.unit else { unreachable!("it is a method") };
        match (call.returning, &to.returning) {
            (Some(Returning::Item(r)), None) => return Some(format!("the method {:?} gives nothing back, but INVOKE has {} after RETURNING", m.name, r.name)),
            (None, Some(_)) => return Some(format!("the method {:?} gives something back, but INVOKE has no RETURNING", m.name)),
            _ => {}
        }
        let needed = self.needed(id);
        if call.arguments.len() < needed {
            return Some(format!("INVOKE of the method {:?} with {} of the {needed} items which it uses", m.name, call.arguments.len()));
        }
        if !self.is_as_in_header(id, call) {
            return Some(format!("INVOKE of the method {:?} with BY VALUE or RETURNING where its header has something else", m.name));
        }
        None
    }

    /// The declarations of a class: its object, and its `Cobol.Objects.Kind`.
    pub(crate) fn class_declarations(&self, out: &mut Vec<String>) {
        let ir::Unit::Class { name, parent, word, .. } = &self.ir.unit else { return };
        let world = self.world;
        let class = &self.class;
        let parent = match world.class_named(parent) {
            Some(k) => format!("{}.KIND", world.classes[k]),
            None => "null".into(),
        };
        let unit = |u: fn(&ir::Unit) -> bool| (0..world.all.len()).find(|&i| world.parents[i] == Some(self.id) && u(world.unit(i)));
        let factory = unit(|u| matches!(u, ir::Unit::Factory));
        let object = unit(|u| matches!(u, ir::Unit::Object));
        out.push("    /** Its class WORKING-STORAGE, which all its objects share. */".into());
        out.push(format!("    static final {class} program = new {class}();"));
        out.push(String::new());
        out.push(format!("    /** The class {word} for INVOKE, whose objects have a Factory or an Instance of it. */"));
        let (name, word) = (quoted(name.as_bytes()), quoted(word.as_bytes()));
        out.push(format!("    static final Cobol.Objects.Kind KIND = new Cobol.Objects.Kind({name}, {word}, {parent}) {{"));
        for (u, what) in [(factory, "Factory"), (object, "Instance")] {
            out.push("        @Override".into());
            out.push(format!("        Cobol.Objects.Part new{what}() {{"));
            match u {
                Some(u) => out.push(format!("            return program.new {}();", world.classes[u])),
                None => out.push("            return null;".into()),
            }
            out.push("        }".into());
            out.push(String::new());
        }
        out.push("        @Override".into());
        out.push("        Object method(Cobol.Objects.Part part, String name) {".into());
        for u in [factory, object].into_iter().flatten() {
            let methods: Vec<(usize, &ir::Method)> = world.methods_in(u).collect();
            if methods.is_empty() {
                continue;
            }
            let part_class = &world.classes[u];
            let variable = if Some(u) == factory { "factory" } else { "instance" };
            out.push(format!("            if (part instanceof {part_class} {variable}) {{"));
            out.push("                switch (name) {".into());
            for (j, m) in methods {
                out.push(format!("                    case {}:", quoted(m.name.to_lowercase().as_bytes())));
                out.push(format!("                        return {variable}.new {}();", world.classes[j]));
            }
            out.push("                    default:".into());
            out.push("                        return null;".into());
            out.push("                }".into());
            out.push("            }".into());
        }
        out.push("            return null;".into());
        out.push("        }".into());
        out.push("    };".into());
        out.push(String::new());
    }

    /// For "copy" of the class library: a copy of the data of the OBJECT paragraph.
    pub(crate) fn copy_method(&self, out: &mut Vec<String>) {
        if !matches!(self.ir.unit, ir::Unit::Object) {
            return;
        }
        let p = self.program;
        let class = &self.class;
        let mut lines = Vec::new();
        let mut can = true;
        for (item, _) in &self.fields.records {
            let i = &p.items[*item];
            let Some(name) = self.fields.names.get(item).filter(|_| p.has(*item)) else { continue };
            let is_alone = i.children.is_empty() && i.occurs.is_none() && i.redefines.is_none() && self.fields.areas.at(*item).is_none();
            if !is_alone || self.fields.hidden.contains(item) {
                can = false;
                break;
            }
            lines.push(format!("        copy.{name} = {name};"));
        }
        out.push(String::new());
        out.push("    @Override".into());
        out.push("    Cobol.Objects.Part copy() {".into());
        if can {
            out.push(format!("        {class} copy = new {class}();"));
            out.extend(lines);
            out.push("        return copy;".into());
        } else {
            let text = format!("not supported in Java: \"copy\" of an object of {}, whose data has groups or tables", self.world.all[p.parent.expect("in a class")].1.name);
            out.push(format!("        throw new IllegalStateException({});", quoted(text.as_bytes())));
        }
        out.push("    }".into());
    }
}
