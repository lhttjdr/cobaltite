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
use cobaltite_runtime::objects::{library_class, ARRAY, BAG, CALLBACK, DEPENDENT, DICTIONARY, ENTRY_CALLBACK, EXCEPTION_MANAGER, IDENTITY_SET, ORDERED, SORTED, VALUE_SET};
use cobaltite_runtime::{move_to, Kind, Repr, Source};
use cobaltite_semantics::Section;

use crate::areas::assigned;
use crate::calls::{Call, World};
use crate::encoded::quoted_text;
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

/// What Java does not have of the classes of a run, each with the index of the program which it is in.
pub(crate) fn unsupported_in(world: &World) -> Vec<(usize, Error)> {
    let mut errors = Vec::new();
    let mut refuse = |i: usize, text: String| errors.extend(error::<()>(&world.all[i].0.node, format!("not supported in Java: {text}")).err().map(|e| (i, e)));
    for (i, (_, l)) in world.all.iter().enumerate() {
        match &l.unit {
            ir::Unit::Class { word, extends: Some(e), .. } if world.class_named(e).is_none() => {
                refuse(i, format!("the class extension {word} of {e}, which is not one of the given classes"));
            }
            // Which the IR refuses too.
            ir::Unit::Class { word, extends: Some(_), initializes: true, .. } => {
                refuse(i, format!("the PROCEDURE DIVISION of the class extension {word}"));
            }
            ir::Unit::Class { word, parent, extends: None, .. } if parent != ir::BASE && parent != DEPENDENT && world.class_named(parent).is_none() => {
                refuse(i, format!("{word}, which inherits from {parent}, which is neither Base, Dependent nor one of the given classes"));
            }
            ir::Unit::Class { .. } => {}
            ir::Unit::Factory | ir::Unit::Object => {
                let methods: Vec<(usize, &ir::Method)> = world.methods_in(i).collect();
                for (n, (j, m)) in methods.iter().enumerate() {
                    if let Some((_, other)) = methods[..n].iter().find(|(_, o)| o.name.eq_ignore_ascii_case(&m.name)) {
                        let text = format!("the methods {:?} and {:?} of the same paragraph, whose names differ only in case", other.name, m.name);
                        refuse(*j, text);
                    }
                }
            }
            ir::Unit::Method(_) | ir::Unit::Program | ir::Unit::Function => {}
        }
    }
    errors
}

/// [MF] The class whose class initialization code a program is, as a method of its class object.
fn class_initialized_by(world: &World, id: usize) -> Option<usize> {
    matches!(world.unit(id), ir::Unit::Method(m) if m.is_class_initialization()).then(|| world.class_of_method(id))
}

/// [MF] Whether `Cobol.Objects` executes a class of the class library, by its file.
fn is_java_library(class: &str) -> bool {
    library_class(class).is_some()
}

/// [MF] The classes of the class library whose methods call methods and programs written in COBOL:
/// those implement `Cobol.Objects.Entered` then. An OrderedCollection or a SortedCollection
/// sends "finalize" to the elements which "removeFirstandFinalize" or "removeLastandFinalize"
/// removed; a Dictionary sends "hash" and "equal" to keys which have them (see `hashing` of
/// cobaltite-runtime); a collection sends "copy" to elements in "deepCopy" (see `deep` of
/// cobaltite-runtime).
pub(crate) const CALLING_BACK: [&str; 10] = [CALLBACK, ENTRY_CALLBACK, EXCEPTION_MANAGER, ORDERED, SORTED, DICTIONARY, ARRAY, BAG, VALUE_SET, IDENTITY_SET];

/// What is after RETURNING of INVOKE, as `Cobol.Objects` takes it for the class library.
fn shape(to: &Place) -> &'static str {
    let is_binary = |n: &cobaltite_runtime::Number| n.scale == 0 && matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Wrapped { .. });
    match &*to.kind {
        Kind::Object => "Cobol.Objects.GIVES_OBJECT",
        Kind::Number(n) if to.size == 1 && !n.signed && is_binary(n) => "Cobol.Objects.GIVES_BOOLEAN",
        Kind::Number(n) if to.size == 4 && n.signed && is_binary(n) => "Cobol.Objects.GIVES_INTEGER",
        Kind::Number(n) if to.size == 4 && n.scale == 0 && cobaltite_runtime::is_little(n).is_some() => "Cobol.Objects.GIVES_WHOLE",
        Kind::Pointer(_) => "Cobol.Objects.GIVES_POINTER",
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

    /// The WORKING-STORAGE of a method, which all its invocations share (OOCTRL(-W)): a static
    /// field of its class, as each invocation is an object of it. The same for that of an object
    /// or class object with -W, which all its objects share (`ir::Program::shared`). A group, or
    /// an item in a `Cobol.Area`, as when the class library puts bytes into it, is a static field
    /// too, with static accessors.
    pub(crate) fn is_shared_by_invocations(&mut self, item: cobaltite_semantics::ItemId) -> bool {
        let i = &self.program.items[item];
        let is_object_data = self.is_shared_by_objects(item);
        // With OOCTRL(+W) that of a method is its Local-Storage Section (cyadir), of each invocation.
        let is_method = matches!(self.ir.unit, ir::Unit::Method(_)) && !self.program.has_local_working_storage;
        (is_method || is_object_data) && self.program.has(item) && i.parent.is_none() && i.section == Section::WorkingStorage
    }

    /// [MF] The WORKING-STORAGE of an object or class object with OOCTRL(-W), which all its objects
    /// share (`ir::Program::shared`), not that of its Object-Storage Section, which is in
    /// `Section::WorkingStorage` too.
    pub(crate) fn is_shared_by_objects(&self, item: cobaltite_semantics::ItemId) -> bool {
        matches!(self.ir.unit, ir::Unit::Object | ir::Unit::Factory) && !self.ir.shared.is_empty() && self.program.items[item].node.ancestor("workingStorageSection").is_some()
    }

    /// Whether another class inherits the data of this CLASS-OBJECT or OBJECT paragraph WITH DATA.
    pub(crate) fn has_inherited_data(&self) -> bool {
        let (world, id) = (self.world, self.id);
        let Some(class) = self.program.parent.filter(|_| matches!(self.ir.unit, ir::Unit::Factory | ir::Unit::Object)) else { return false };
        let ir::Unit::Class { name, .. } = world.unit(class) else { return false };
        let _ = id;
        (0..world.all.len()).any(|k| matches!(world.unit(k), ir::Unit::Class { parent, extends, with_data: true, .. } if parent == name || extends.as_ref() == Some(name)))
    }

    /// [MF] What the class of a method or program implements, for the class library to call it.
    pub(crate) fn entered(&self) -> &'static str {
        match (&self.ir.unit, self.world.calls_back) {
            (ir::Unit::Method(_) | ir::Unit::Program, true) => " implements Cobol.Objects.Entered",
            _ => "",
        }
    }

    /// [MF] An INITIAL program which the class library called starts with its first data again, as after a CALL (`start_anew`):
    /// its files are closed, and its object is replaced. This one still has what it gives back.
    fn starts_anew_after_entering(&mut self, lines: &mut Vec<String>) {
        if !self.ir.is_initial || !matches!(self.ir.unit, ir::Unit::Program) {
            return;
        }
        if self.world.forgets(self.id).1 {
            lines.push("        forgetStorage();".into());
        }
        if self.files_of(self.id) {
            self.closed.push(self.id);
            lines.push("        closeFiles();".into());
        }
        lines.push(match self.program.parent {
            Some(around) => format!("        {}.this.startAnew(this);", self.world.classes[around]),
            None => format!("        program = new {}();", self.class),
        });
    }

    /// [MF] The methods of `Cobol.Objects.Entered`, with which the class library calls this method
    /// or program with the addresses of its parameters: each gets the object reference, or the
    /// characters, and what the program changes goes back there.
    pub(crate) fn entered_methods(&mut self) -> Vec<String> {
        if self.entered().is_empty() {
            return Vec::new();
        }
        let interface = self.interface();
        let name = quoted(self.ir.name.as_bytes());
        let mut lines = vec![String::new(), "    @Override".to_string(), "    public Object enter(Cobol.Objects.Arg[] arguments) {".to_string()];
        lines.push(format!("        Cobol.Objects.count(arguments, {}, {name});", interface.parameters.len()));
        // One which can be running: it is not called again, or gets a frame of its own, as with a CALL (`call_one`).
        let is_program = matches!(self.ir.unit, ir::Unit::Program);
        let is_met = is_program && self.world.sharing.running.is_entered(self.id);
        let is_again = is_met && self.ir.is_recursive && !crate::executed::has_addresses(self.ir);
        if is_met && !is_again {
            lines.push(format!("        {}", crate::calls::not_running(&self.class, self.ir)));
        }
        // What it gets can be what the call which is running has: all of it is read before any is changed.
        if is_again {
            for (i, p) in interface.parameters.iter().enumerate().filter(|(_, p)| p.name.is_some()) {
                let item = &self.program.items[p.item];
                lines.push(match item.usage == cobaltite_semantics::Usage::ObjectReference {
                    true => format!("        long given{i} = arguments[{i}].current();"),
                    false => format!("        String given{i} = arguments[{i}].textFor({}, {});", p.size, quoted_text(item.name.as_deref().unwrap_or_default())),
                });
            }
            lines.push("        Object[] frame = saveFrame();".into());
        }
        let mut backs = Vec::new();
        let mut refused = None;
        for (i, p) in interface.parameters.iter().enumerate() {
            let Some(field) = &p.name else { continue };
            let item = &self.program.items[p.item];
            let cobol = item.name.clone().unwrap_or_default();
            if item.usage == cobaltite_semantics::Usage::ObjectReference {
                lines.push(match is_again {
                    true => format!("        this.{field} = given{i};"),
                    false => format!("        this.{field} = arguments[{i}].current();"),
                });
                if p.changes {
                    backs.push((i, "setObject", format!("this.{field}")));
                }
                continue;
            }
            let given = match is_again {
                true => format!("given{i}"),
                false => format!("arguments[{i}].textFor({}, {})", p.size, quoted_text(&cobol)),
            };
            let text = crate::texts::Text::known(given, p.size);
            match self.give(self.id, p, &cobol, text, "this") {
                Ok(code) => lines.push(format!("        {code};")),
                Err(_) => refused = Some(cobol.clone()),
            }
            if p.changes {
                let source = format!("this.{field}");
                let code = if p.is_area || item.is_group() {
                    if !p.is_area {
                        self.demands.push((self.id, p.item, false));
                    }
                    Some(format!("{source}.text()"))
                } else {
                    match crate::stored::Format::of_item(&self.ir.rules, self.program, p.item) {
                        None => Some(source),
                        Some(n) => n.encoded(p.size, &source),
                    }
                };
                match code {
                    Some(code) => backs.push((i, "setText", code)),
                    None => refused = Some(cobol.clone()),
                }
            }
        }
        // What it gives back: an object reference or a number.
        let back = match &interface.returning {
            None => Ok("null".to_string()),
            // It is the storage of the one of INVOKE, which would keep what it has (HRLHLHDPF602): the class library is not told.
            Some(r) if r.name.is_none() || !self.world.sharing.sets_returning(self.id) => {
                let item = self.program.items[r.item].name.clone().unwrap_or_default();
                Err(format!("not supported in Java: {} gives {item} back to the class library, but never sets it", self.ir.name))
            }
            Some(r) => {
                let item = &self.program.items[r.item];
                let is_number = crate::stored::Format::of_item(&self.ir.rules, self.program, r.item).is_some();
                match item.usage == cobaltite_semantics::Usage::ObjectReference || is_number {
                    true if r.is_area => {
                        let place = self.ir.returning.clone().expect("it is that of the header");
                        self.path(&place).map_err(|e| e.text)
                    }
                    true => Ok(format!("this.{}", r.name.clone().unwrap_or_default())),
                    false => Err(format!(
                        "not supported in Java: what {} gives back to the class library, {}, which is neither an object reference nor a number",
                        self.ir.name,
                        item.name.clone().unwrap_or_default()
                    )),
                }
            }
        };
        let back = match (refused, back) {
            (Some(cobol), _) => Err(format!("not supported in Java: {cobol} of {}, as a parameter which the class library passes", self.ir.name)),
            (None, back) => back,
        };
        if let Err(text) = &back {
            lines.truncate(3);
            lines.push(format!("        throw new IllegalStateException({});", quoted_text(text)));
            lines.push("    }".into());
        } else {
            lines.push("        Cobol.Objects.running(this, receiver());".into());
            let run = match is_program && self.world.sharing.running.is_counted(self.id) {
                true => crate::calls::counted(&self.class, "run();"),
                false => "run();".into(),
            };
            lines.extend(run.lines().map(|l| format!("        {l}")));
            lines.push("        Cobol.Objects.ranOut();".into());
            let mut back = back.expect("it is not refused");
            // What it gives back is taken before its frame is given back.
            if is_again {
                for (i, _, code) in &mut backs {
                    lines.push(format!("        var back{i} = {code};"));
                    *code = format!("back{i}");
                }
                if interface.returning.is_some() {
                    lines.push(format!("        Object result = {back};"));
                    back = "result".into();
                }
            }
            // The LOCAL-STORAGE of the call which has ended, before the call around it gets its own back.
            if self.world.forgets(self.id).0 {
                lines.push("        forgetLocalStorage();".into());
            }
            if is_again {
                lines.push("        restoreFrame(frame);".into());
            }
            lines.extend(backs.into_iter().map(|(i, set, code)| format!("        arguments[{i}].{set}({code});")));
            self.starts_anew_after_entering(&mut lines);
            lines.push(format!("        return {back};"));
            lines.push("    }".into());
        }
        let receiver = match (&self.ir.unit, self.program.parent) {
            (ir::Unit::Method(_), Some(unit)) => format!("{}.this.handle", self.world.classes[unit]),
            _ => "0L".into(),
        };
        let by_value: Vec<String> = (0..interface.parameters.len())
            .map(|i| match self.ir.by_value.get(i) {
                Some(Some(_)) => quoted_text(&self.ir.parameters[i]),
                _ => "null".into(),
            })
            .collect();
        let given = self.ir.returning.as_ref().map_or("null".to_string(), |r| quoted_text(&r.name));
        let gives_object = self.ir.returning.as_ref().is_some_and(|r| matches!(&*r.kind, Kind::Object));
        let gives_byte = self.ir.returning.as_ref().is_some_and(|r| r.size == 1 && matches!(&*r.kind, Kind::Number(_)));
        let gives_number = self.ir.returning.as_ref().is_some_and(|r| matches!(&*r.kind, Kind::Number(_)));
        for (signature, body) in [
            ("public long receiver()", receiver),
            ("public String name()", name),
            ("public int parameters()", interface.parameters.len().to_string()),
            ("public String byValue(int count)", format!("Cobol.Objects.byValue(count, new String[] {{ {} }})", by_value.join(", "))),
            ("public String given()", given),
            ("public boolean givesByte()", gives_byte.to_string()),
            ("public boolean givesObject()", gives_object.to_string()),
            ("public boolean givesNumber()", gives_number.to_string()),
            ("public int givenSize()", self.ir.returning.as_ref().map_or(0, |r| r.size).to_string()),
        ] {
            lines.extend([String::new(), "    @Override".into(), format!("    {signature} {{"), format!("        return {body};"), "    }".into()]);
        }
        lines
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
            value = format!("Cobol.Objects.conforming({value}, {}, {})", quoted_text(c), quoted_text(&to.name));
        }
        let code = assigned(&self.path(to)?, &value);
        self.method.line(code + ";");
        Ok(())
    }

    /// SET of an object reference to the class object of a class.
    pub(crate) fn set_class(&mut self, to: &Place, class: &str) -> Result<()> {
        let value = match self.world.class_named(class) {
            None if is_java_library(class) => format!("Cobol.Objects.libraryClass({})", quoted(class.as_bytes())),
            _ => format!("Cobol.Objects.classObject({})", self.kind_of(class)?),
        };
        // A class as an argument of INVOKE is an object reference which the IR makes for it, just
        // before the INVOKE: a local variable.
        if to.item.is_none() && to.area == cobaltite_ir::Area::Own && self.object_register(to).is_none() {
            let name = self.method.names.add("classObject");
            self.method.line(format!("long {name} = {value};"));
            self.temporaries.insert(to.address, name);
            return Ok(());
        }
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
        if let Some(name) = self.passes_on_omittable(arguments) {
            return self.no(crate::calls::passed_on_text(&name));
        }
        let (name, known) = match method {
            Operand::Text(bytes) => {
                // Its characters, as those of the method in the switch of its class: see `encoded.rs`.
                let name = self.name_of_literal(bytes, "INVOKE")?;
                (quoted(name.as_bytes()), Some(name))
            }
            Operand::Item(p) if !p.kind.is_national() => {
                let chars = self.text(method, p.size)?.code;
                (self.name_in_item(&chars, crate::encoded::Named::Method, &p.name)?, None)
            }
            _ => return self.no("the name of a method which is neither a literal nor an item of characters"),
        };
        // The classes which are arguments, as object references which the IR sets to them.
        for o in self.operations(s) {
            if let ir::Operation::SetClass { to, class } = o {
                self.set_class(to, class)?;
            }
        }
        // Where the item after RETURNING is counts as before any method runs: those which the class library asks, and the
        // initialization of a class, can change its subscripts.
        let returned = match &invoke.returning {
            Returning::Item(to) => Returning::Item(self.held_for_invoke(to)?),
            Returning::Nothing => Returning::Nothing,
        };
        let (gives, given, given_area) = match &returned {
            Returning::Item(to) if matches!(&*to.kind, Kind::Object) => (shape(to), quoted_text(&to.name), "null".to_string()),
            Returning::Item(to) => (shape(to), quoted_text(&to.name), self.library_area(to)?),
            _ => ("Cobol.Objects.GIVES_NOTHING", "null".to_string(), "null".to_string()),
        };
        let mut sent = vec![name, gives.to_string(), given, given_area];
        let calls_back = self.world.calls_back;
        // What BY CONTENT copies, as a literal, into a place which is not an item.
        let literals: Vec<(Place, Operand)> = self
            .operations(s)
            .into_iter()
            .filter_map(|o| match o {
                ir::Operation::Move { from, to } if to.len() == 1 && to[0].item.is_none() => Some((to[0].clone(), from.clone())),
                _ => None,
            })
            .collect();
        for a in arguments {
            let name = quoted_text(&a.place.name);
            // [MF] How it is passed, and where an object reference is, for a Callback, which
            // stores its address.
            let passing = match a.passing {
                Passing::Value(_) => "Cobol.Objects.BY_VALUE",
                Passing::Reference if a.is_copy => "Cobol.Objects.BY_CONTENT",
                _ => "Cobol.Objects.BY_REFERENCE",
            };
            let is_plain = a.place.item.is_some() && a.place.subscripts.is_empty() && a.place.part.is_none();
            sent.push(match &*a.place.kind {
                Kind::Object if calls_back && is_plain => {
                    let path = self.path(&a.place)?;
                    let set = assigned(&path, "v");
                    format!("new Cobol.Objects.Arg({path}, () -> {path}, v -> {{ {set}; }}, {name}, {passing})")
                }
                Kind::Object if calls_back => format!("new Cobol.Objects.Arg({}, null, null, {name}, {passing})", self.path(&a.place)?),
                Kind::Object => format!("new Cobol.Objects.Arg({}, {name})", self.path(&a.place)?),
                kind if calls_back => format!("new Cobol.Objects.Arg({}, {name}, {}, {passing})", self.argument_area(&a.place, &literals)?, cobaltite_runtime::objects::shape_of(kind)),
                kind => format!("new Cobol.Objects.Arg({}, {name}, {})", self.argument_area(&a.place, &literals)?, cobaltite_runtime::objects::shape_of(kind)),
            });
        }
        // [MF] The programs which an entryCallback can call, and the byte order of COMP-5 for a
        // SortedCollection, for the data INVOKE ... AS sends a message to, for instances of COBOLComp5
        // and cobolcompx, and of the exception number and the POINTER of "CompatibilityError",
        // "malloc" and "dealloc" of Base.
        let is_left = |k: &str| ["invoke", "add", "addAll", "reSort"].iter().any(|m| m.eq_ignore_ascii_case(k));
        // "active" and "finalize" ask whether such a program is executing (clentr01, clentr05).
        let asks = |k: &str| ["active", "finalize"].iter().any(|m| m.eq_ignore_ascii_case(k));
        if calls_back && known.as_deref().is_none_or(|k| is_left(k) || asks(k)) {
            let entries = self.entries();
            self.method.line(format!("Cobol.Objects.entries = {entries};"));
            if let Some(several) = self.several_called_back() {
                self.method.line(format!("Cobol.Objects.several = {several};"));
            }
            if let Some(files) = self.files_called_back() {
                self.method.line(format!("Cobol.Objects.files = {files};"));
            }
        }
        let to_instance = self.world.numbers && matches!(invoke.target, Invoked::Object(_));
        let is_base = |k: &str| ["CompatibilityError", "malloc", "dealloc"].iter().any(|m| m.eq_ignore_ascii_case(k));
        if (self.world.sorts && known.as_deref().is_none_or(is_left)) || known.as_deref().is_none_or(is_base) || matches!(invoke.target, Invoked::Data) || to_instance {
            self.method.line(format!("Cobol.Objects.isLittle = {};", self.ir.rules.is_little_endian));
        }
        // [MF] Whether the run is in a double-byte environment, by the rule run.dbcs-environment:
        // for "isDBCSEnvironment" of Base (clbase14), and for what the class library does
        // otherwise there, which any message may come to (see `dbcs_branch` of cobaltite-runtime).
        let dbcs = match self.ir.rules.dbcs_environment {
            None => "null",
            Some(true) => "Boolean.TRUE",
            Some(false) => "Boolean.FALSE",
        };
        self.method.line(format!("Cobol.Objects.dbcs = {dbcs};"));
        // The encoding in which the class library reads names which the program gives in data
        // ("respondsTo", a Callback and the like), where a program of the run has one other than UTF-8.
        if self.world.all.iter().any(|(_, p)| !crate::encoded::encoding_arguments(p).is_empty()) {
            let encoding = crate::encoded::encoding_arguments(self.ir).join(", ");
            self.method.line(format!("Cobol.Objects.encoding = new String[] {{{encoding}}};"));
        }
        let sent = sent.join(", ");
        let send = match &invoke.target {
            Invoked::Class(c) if self.world.class_named(c).is_none() => match is_java_library(c) {
                true => format!("Cobol.Objects.sendToLibrary({}, {sent})", quoted(c.as_bytes())),
                false if c == cobaltite_runtime::objects::DBCS_ARRAY => match known.as_deref() {
                    Some(k) => return Err(crate::Error { position: self.position.clone(), text: cobaltite_runtime::objects::dbcs_array_refused(k, self.ir.rules.dbcs_environment) }),
                    None => return self.no("INVOKE of DBCSCharacterArray with a message which is not a literal"),
                },
                false => match cobaltite_runtime::objects::refused_class(c) {
                    Some(why) => return Err(crate::Error { position: self.position.clone(), text: why }),
                    None => return self.no(format!("INVOKE of {c}, which is not a class of the class library")),
                },
            },
            Invoked::Class(c) => format!("Cobol.Objects.sendToClass({}, {sent})", self.kind_of(c)?),
            Invoked::Object(p) => format!("Cobol.Objects.send({}, {}, {sent})", self.path(p)?, quoted_text(&p.name)),
            // [MF] INVOKE ... AS, with the item and the class as the first arguments (opfwin).
            Invoked::Data => format!("Cobol.Objects.sendToData({sent})"),
            Invoked::Super => {
                // That of a class extension is the class it extends, whose methods its methods are (17.3).
                let class = self.world.class_of_method(self.id);
                let class = extended_class(self.world, class).unwrap_or(class);
                let unit = self.program.parent.expect("a method is in a paragraph");
                format!("Cobol.Objects.sendToSuper({}.this.handle, {}.KIND, {sent})", self.world.classes[unit], self.world.classes[class])
            }
        };
        let copies = self.operations(s).into_iter().filter_map(|o| match o {
            ir::Operation::Move { from, to } => Some((&to[0], from)),
            _ => None,
        });
        let addresses = self.operations(s).into_iter().filter_map(|o| match o {
            ir::Operation::Point { to, at } if to.len() == 1 => Some((&to[0], at)),
            _ => None,
        });
        let returning = match &returned {
            Returning::Item(_) => Some(&returned),
            _ => None,
        };
        let call = Call { copies: copies.collect(), addresses: addresses.collect(), arguments, returning };
        self.check_known_for_invoke(s, &call)?;
        let found = self.method.names.add("found");
        self.method.line(format!("Object {found} = {send};"));

        let alone = Call { copies: Vec::new(), addresses: Vec::new(), arguments: &[], returning: None };
        // The methods which can have the name, and "doesNotUnderstand", which gets no arguments.
        let world = self.world;
        let mut first = true;
        for id in 0..world.all.len() {
            let ir::Unit::Method(m) = world.unit(id) else { continue };
            // No message starts it.
            if m.is_class_initialization() {
                continue;
            }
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
                    Some(text) => self.method.line(format!("throw new IllegalStateException({});", quoted_text(&text))),
                    None => {
                        self.invoked = Some(variable.clone());
                        // [MF] For "becomes", which is refused while a method of its objects is executing.
                        self.method.line("Cobol.Objects.executing();".to_string());
                        // "whatdidntIUnderstand" asks for the message while it runs (clbase25).
                        if !with_arguments {
                            self.method.line("Cobol.Objects.understanding(notUnderstood);");
                            self.method.line("try {");
                            self.method.indent += 1;
                        }
                        let called = self.call_one(id, if with_arguments { &call } else { &alone });
                        self.invoked = None;
                        called?;
                        if !with_arguments {
                            self.method.indent -= 1;
                            self.method.line("} finally {");
                            self.method.line("    Cobol.Objects.understood();");
                            self.method.line("}");
                        }
                        self.method.line("Cobol.Objects.executed();".to_string());
                        if with_arguments {
                            let at = self.returned_at.take();
                            self.check_returned(s, at)?;
                        }
                    }
                }
                self.method.indent -= 1;
            }
        }
        // What a method of the class library gave back.
        if let Returning::Item(to) = &returned {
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
                // [MF] PIC 9(9) COMP-5, whose numbers up to 4294967295 come as a Long.
                "Cobol.Objects.GIVES_WHOLE" => {
                    let n = Num::new(format!("{given}.longValue()"), PRIMARY, Type::Long, u32::MAX as u128 + 1, 0, true);
                    ("java.lang.Number", self.stored_any(n, to, false)?)
                }
                // An address, which a pointer of four bytes has room for only if it is small.
                "Cobol.Objects.GIVES_POINTER" => match to.size < 8 {
                    true => ("Long", format!("Cobol.fitted({given}, {}, {})", to.size, quoted_text(&to.name))),
                    false => ("Long", given.clone()),
                },
                _ => ("", String::new()),
            };
            if !class.is_empty() {
                let code = assigned(&self.path(to)?, &value);
                self.method.line(format!("{}if ({found} instanceof {class} {given}) {{", if first { "" } else { "} else " }));
                self.method.indent += 1;
                self.method.line(format!("{code};"));
                self.check_returned(s, Some(to.clone()))?;
                self.method.indent -= 1;
                first = false;
            }
        }
        if !first {
            self.method.line("}");
        }
        // The item of RETURNING has its value now, from a method of the program or of the class library
        // (`undefined::call_forgotten_before`). No program reaches this today: of the items which can have undefined bytes, Java refuses
        // ACCEPT ... FROM ENVIRONMENT, and INVOKE refuses one of a record area of HOSTFD.
        if let (Returning::Item(to), true) = (&returned, self.tracks_undefined()) {
            self.defines(to, crate::looks::Form::There)?;
        }
        Ok(Reach::Yes)
    }

    /// [MF] The object which came back from the INVOKE `s` has to be of the class of the reference (HRLHLHPDF620S008). It is
    /// `at`, whose subscripts were read before the method was called, which can change them.
    fn check_returned(&mut self, s: &Rc<Tree>, at: Option<Place>) -> Result<()> {
        for o in self.operations(s) {
            if let ir::Operation::SetObject { to, class: Some(class), returned: true, .. } = o {
                if self.world.class_named(class).is_some() {
                    let to = at.as_ref().unwrap_or(to);
                    self.set_object(to, Some(to), Some(class.as_str()))?;
                }
            }
        }
        Ok(())
    }

    /// The `Cobol.Area` of an item of INVOKE, which a method of the class library reads or puts
    /// characters into (`find_areas` makes it one), or `null` for one which is not an item.
    /// The area of an argument for the class library: [MF] that of a copy holds its bytes, as
    /// BY CONTENT copies it.
    fn argument_area(&mut self, p: &Place, literals: &[(Place, Operand)]) -> Result<String> {
        let Some((_, from)) = literals.iter().find(|(to, _)| p.item.is_none() && to.address == p.address) else { return self.library_area(p) };
        let size = p.size;
        let bytes = match from {
            Operand::Number(n, digits) => {
                let mut bytes = vec![0; size];
                if cobaltite_runtime::with_nearest_floats(self.ir.rules.rounds_moved_floats, || move_to(&p.kind, &mut bytes, Source::Literal(*n, *digits))).is_err() {
                    return self.no(format!("INVOKE with {} for a method of the class library", p.name));
                }
                quoted(&bytes)
            }
            Operand::Text(_) | Operand::Figurative(_) if matches!(&*p.kind, Kind::Text) => self.text(from, size)?.code,
            // The bytes as they are, as CALL copies them.
            Operand::Item(from) if from.size == size && (from.kind == p.kind || matches!(&*from.kind, Kind::Text)) => self.bytes_of(from)?.full,
            // A method written in COBOL gets the copy as it is; one of the class library would
            // find no item.
            _ => return self.library_area(p),
        };
        Ok(format!("new Cobol.Area({size}, {bytes})"))
    }

    fn library_area(&mut self, p: &Place) -> Result<String> {
        let Some(item) = p.item else { return Ok("null".into()) };
        let i = &self.program.items[item];
        if i.layout.is_none() || i.renames.is_some() || !self.is_viewed(item) {
            return Ok("null".into());
        }
        self.area_of(item, p)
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
        // RETURN-CODE of other sizes through the system area (HRCDRHCDIR5S), as the interpreter checks it at INVOKE.
        if let Err(text) = ir::check_return_codes(self.ir, to, call.returning) {
            return Some(text);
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
        // [MF] Dependent of the class library (cldepn00); its source in the run, as dependnt.cbl of
        // Personal COBOL 1.1, is the class of that file, as `hierarchy` of cobaltite-interp has it.
        if matches!(&self.ir.unit, ir::Unit::Class { parent, .. } if parent == DEPENDENT && world.class_named(parent).is_none()) {
            out.push("        @Override".into());
            out.push("        boolean dependent() {".into());
            out.push("            return true;".into());
            out.push("        }".into());
            out.push(String::new());
        }
        if let ir::Unit::Class { with_data: true, extends: None, .. } = &self.ir.unit {
            out.push("        @Override".into());
            out.push("        boolean withData() {".into());
            out.push("            return true;".into());
            out.push("        }".into());
            out.push(String::new());
        }
        if let Some(k) = extended_class(world, self.id) {
            out.push("        @Override".into());
            out.push("        Cobol.Objects.Kind extended() {".into());
            out.push(format!("            return {}.KIND;", world.classes[k]));
            out.push("        }".into());
            out.push(String::new());
        }
        let extensions: Vec<String> = (0..world.all.len()).filter(|&k| extended_class(world, k) == Some(self.id)).map(|k| format!("{}.KIND", world.classes[k])).collect();
        if !extensions.is_empty() {
            out.push("        @Override".into());
            out.push("        java.util.List<Cobol.Objects.Kind> extensions() {".into());
            out.push(format!("            return java.util.List.of({});", extensions.join(", ")));
            out.push("        }".into());
            out.push(String::new());
        }
        // That of a class with a CLASS-OBJECT paragraph is a method of its class object.
        let code = (0..world.all.len()).filter(|&i| i != self.id).find(|&i| class_initialized_by(world, i) == Some(self.id));
        if code.is_some() || !self.units.is_empty() {
            out.push("        /** Its PROCEDURE DIVISION, before the first message to it or a class which inherits from it. */".into());
            out.push("        @Override".into());
            out.push("        void initialize() {".into());
            out.push(match code {
                Some(code) => format!("            (({}) Cobol.Objects.classPart(this)).new {}().run();", world.classes[world.parents[code].expect("it is in a paragraph")], world.classes[code]),
                None => "            program.run();".into(),
            });
            out.push("        }".into());
            out.push(String::new());
        }
        out.push("        @Override".into());
        out.push("        Object method(Cobol.Objects.Part part, String name) {".into());
        for u in [factory, object].into_iter().flatten() {
            let methods: Vec<(usize, &ir::Method)> = world.methods_in(u).filter(|(_, m)| !m.is_class_initialization()).collect();
            if methods.is_empty() {
                continue;
            }
            let part_class = &world.classes[u];
            let variable = if Some(u) == factory { "factory" } else { "instance" };
            out.push(format!("            if (part instanceof {part_class} {variable}) {{"));
            out.push("                switch (name) {".into());
            for (j, m) in methods {
                out.push(format!("                    case {}:", quoted(m.name.to_ascii_lowercase().as_bytes())));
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

    /// For "copy" of the class library: `copyData` copies the fields of the OBJECT paragraph into
    /// another object, those of the class whose data it inherits WITH DATA first. Not those which all
    /// its objects share.
    pub(crate) fn copy_method(&self, out: &mut Vec<String>) {
        if !matches!(self.ir.unit, ir::Unit::Object) {
            return;
        }
        let p = self.program;
        let class = &self.class;
        let mut lines = Vec::new();
        let mut cannot = None;
        for (item, _) in &self.fields.records {
            let i = &p.items[*item];
            let Some(name) = self.fields.names.get(item).filter(|_| p.has(*item) && !self.inherited.contains(item) && !self.is_shared_by_objects(*item)) else { continue };
            let is_alone = i.children.is_empty() && i.occurs.is_none() && i.redefines.is_none() && self.fields.areas.at(*item).is_none();
            if !is_alone || self.fields.hidden.contains(item) {
                cannot = Some(i.name.clone().unwrap_or_else(|| "FILLER".into()));
                break;
            }
            lines.push(format!("        to.{name} = {name};"));
        }
        let parent = self.inherits_from().map(|u| format!("{}.{}", self.world.classes[self.world.parents[u].expect("in a class")], self.world.classes[u]));
        out.push(String::new());
        out.push(format!("    /** Its data, as they are, into another object of {class}. */"));
        out.push(format!("    void copyData({class} to) {{"));
        match cannot {
            Some(item) => {
                let text = format!("not supported in Java: \"copy\" of an object of {}, whose data have the group or table {item}", self.world.all[p.parent.expect("in a class")].1.name);
                out.push(format!("        throw new IllegalStateException({});", quoted_text(&text)));
            }
            None => {
                if parent.is_some() {
                    out.push("        super.copyData(to);".into());
                }
                out.extend(lines);
            }
        }
        out.push("    }".into());
        out.push(String::new());
        out.push("    @Override".into());
        out.push("    Cobol.Objects.Part copy() {".into());
        out.push(format!("        {class} copy = new {class}();"));
        out.push("        copyData(copy);".into());
        out.push("        return copy;".into());
        out.push("    }".into());
    }

    /// The statements which close a file of the program without one of its own, as CANCEL does: no USE procedure and no FILE STATUS.
    pub(crate) fn close_left(&self, id: ir::FileId, name: &str, f: &ir::File, out: &mut Vec<String>) {
        out.push(format!("        if ({name}.isOpen()) {{\n            {name}.closeLeft();\n        }}"));
        // [MF] The lock is also for the other files of the run unit at its path.
        if matches!(f.mapping, cobaltite_runtime::files::Mapping::MicroFocus { .. }) {
            out.push(format!("        {name}.forgetLock();"));
        }
        // [MF] HOSTFD (HRCDRHCDIR8S): with the file closed, the marks of nothing filled since OPEN are gone.
        if f.area_while_open {
            if let Some((area, _)) = self.record_area(id) {
                out.push(format!("        if (!{name}.isOpen()) Cobol.closed({area});"));
            }
        }
    }

    /// [MF] The internal files of an OBJECT paragraph, of which each object has its own (`opclap` of Server Express 4.0 SP2): "finalize"
    /// closes them, and what a copy does with one which is open is decided at UOO134, as `destroy` and `shallow_copy` of the interpreter
    /// have it. The class of a class which inherits WITH DATA has those of the other one too.
    pub(crate) fn own_files_of_object(&self, out: &mut Vec<String>) {
        let own: Vec<_> = self.fields.files.iter().zip(&self.ir.files).enumerate().filter(|(_, (_, f))| f.outer.is_none() && !f.is_for_sort && f.external.is_none()).collect();
        if !matches!(self.ir.unit, ir::Unit::Object) || own.is_empty() {
            return;
        }
        let mut closing = Vec::new();
        let mut deciding = Vec::new();
        if self.inherits_from().is_some() {
            closing.push("        super.closeOwnFiles();".to_string());
            deciding.push("        if (super.decideCopy()) {\n            return true;\n        }".to_string());
        }
        let point = self.decided_point("UOO134");
        for (id, (name, f)) in own {
            self.close_left(id, name, f, &mut closing);
            let place = quoted_text(&cobaltite_runtime::objects::copy_with_open_file(&f.name));
            deciding.push(format!("        if ({name}.isOpen()) {{\n            CobolFile.decided(new String[] {{{point}}}, {place});\n            return true;\n        }}"));
        }
        deciding.push("        return false;".to_string());
        for (method, lines) in [("void closeOwnFiles", closing), ("boolean decideCopy", deciding)] {
            out.push(format!("\n    @Override\n    {method}() {{"));
            out.extend(lines);
            out.push("    }".into());
        }
    }

    /// For a CLASS-OBJECT or OBJECT paragraph of a class which inherits WITH DATA: that of the
    /// class it inherits from.
    pub(crate) fn inherits_from(&self) -> Option<usize> {
        inherited_unit(self.world, self.id)
    }

    /// The header of the class of a CLASS-OBJECT or OBJECT paragraph.
    pub(crate) fn part_header(&self) -> Vec<String> {
        let world = self.world;
        let class = &self.class;
        let is_final = if self.has_inherited_data() { "" } else { "final " };
        match self.inherits_from() {
            Some(u) => {
                let outer = &world.classes[world.parents[u].expect("in a class")];
                vec![
                    format!("{is_final}class {class} extends {outer}.{} {{", world.classes[u]),
                    format!("    /** Its data begin with those of {outer}, WITH DATA. */"),
                    format!("    {class}() {{"),
                    format!("        {outer}.program.super();"),
                    "    }".into(),
                    String::new(),
                ]
            }
            None => match extended_unit(world, self.id) {
                Some(u) => {
                    let outer = &world.classes[world.parents[u].expect("in a class")];
                    let theirs = format!("{outer}.{}", world.classes[u]);
                    vec![
                        format!("{is_final}class {class} extends Cobol.Objects.Part {{"),
                        format!("    /** The data of the object, of {outer}, which this class extension extends WITH DATA. */"),
                        format!("    {theirs} extended;"),
                        String::new(),
                        "    @Override".into(),
                        "    void extending(Cobol.Objects.Part data) {".into(),
                        format!("        extended = ({theirs}) data;"),
                        "    }".into(),
                        String::new(),
                    ]
                }
                None => vec![format!("{is_final}class {class} extends Cobol.Objects.Part {{")],
            },
        }
    }

    /// CALL of a class extension, by its name: it registers its methods "with the OO runtime
    /// system" (17.3), and nothing else.
    pub(crate) fn extension_called(&self, name: &str) -> Option<usize> {
        self.world.extension_named(name)
    }

    /// The class extensions of the run, for a CALL whose program is in an item.
    pub(crate) fn extensions(&self) -> Vec<String> {
        (0..self.world.all.len()).filter(|&k| extended_class(self.world, k).is_some()).map(|k| format!("{}.KIND", self.world.classes[k])).collect()
    }

    /// Why a class extension cannot be called so, as the interpreter tells it.
    pub(crate) fn extension_call_text(&self, k: usize) -> String {
        let ir::Unit::Class { name, .. } = self.world.unit(k) else { unreachable!("it is a class") };
        format!("CALL of the class extension {name} with USING or RETURNING, as the manual tells only that the CALL registers its methods")
    }
}

impl World<'_> {
    /// The class extension of this name.
    pub(crate) fn extension_named(&self, name: &str) -> Option<usize> {
        let name = name.to_lowercase();
        (0..self.all.len()).find(|&k| matches!(self.unit(k), ir::Unit::Class { name: n, extends: Some(_), .. } if *n == name))
    }
}

/// The class which a class extends, if it is a class extension.
fn extended_class(world: &World, class: usize) -> Option<usize> {
    match world.unit(class) {
        ir::Unit::Class { extends: Some(e), .. } => world.class_named(e),
        _ => None,
    }
}

/// For a CLASS-OBJECT or OBJECT paragraph of a class extension WITH DATA: that of the class it
/// extends, whose data it uses.
fn extended_unit(world: &World, unit: usize) -> Option<usize> {
    let class = world.parents[unit]?;
    let ir::Unit::Class { with_data: true, .. } = world.unit(class) else { return None };
    let other = extended_class(world, class)?;
    let kind = std::mem::discriminant(world.unit(unit));
    (0..world.all.len()).find(|&i| world.parents[i] == Some(other) && std::mem::discriminant(world.unit(i)) == kind)
}

/// The CLASS-OBJECT or OBJECT paragraph whose data this one inherits WITH DATA.
fn inherited_unit(world: &World, unit: usize) -> Option<usize> {
    let class = world.parents[unit]?;
    let ir::Unit::Class { parent, with_data: true, extends: None, .. } = world.unit(class) else { return None };
    let other = world.class_named(parent)?;
    let kind = std::mem::discriminant(world.unit(unit));
    (0..world.all.len()).find(|&i| world.parents[i] == Some(other) && std::mem::discriminant(world.unit(i)) == kind)
}

/// WITH DATA: the items of a CLASS-OBJECT or OBJECT paragraph which copy those of the class it
/// inherits from are the fields of that, which the class of this one extends. The items are in
/// the same order, at the start of its data. Those which that class does not use are its own.
pub(crate) fn inherit_fields(before: &[Translator], t: &mut Translator) {
    // Those of a class extension are in the data it extends.
    let found = inherited_unit(t.world, t.id).map(|u| (u, "")).or_else(|| extended_unit(t.world, t.id).map(|u| (u, "extended.")));
    let Some((u, prefix)) = found else { return };
    let (theirs, mine) = (&before[u], t.program);
    let top = |p: &crate::nest::Program| p.own_items.clone().filter(|&i| p.items[i].parent.is_none()).collect::<Vec<_>>();
    let (their_items, my_items) = (top(theirs.program), top(mine));
    for (&q, &c) in their_items.iter().zip(&my_items) {
        let Some(name) = theirs.fields.names.get(&q).cloned() else { continue };
        let (a, b) = (&theirs.program.items[q], &mine.items[c]);
        let is_alone = |i: &cobaltite_semantics::DataItem| i.children.is_empty() && i.occurs.is_none() && i.redefines.is_none();
        if a.name != b.name || !is_alone(a) || !is_alone(b) || theirs.fields.areas.at(q).is_some() || t.fields.areas.at(c).is_some() {
            let what = b.name.clone().unwrap_or_else(|| "FILLER".into());
            t.fail(Error { position: crate::syntax::position(&b.node), text: format!("not supported in Java: {what}, a group, table or redefinition which a class inherits WITH DATA") });
            continue;
        }
        t.fields.names.insert(c, format!("{prefix}{name}"));
        t.inherited.insert(c);
        // It is one field, which both see with the same type.
        if theirs.program.is_filled(q) || mine.is_filled(c) {
            theirs.program.filled.borrow_mut().insert(q);
            mine.filled.borrow_mut().insert(c);
        }
    }
    // Its own fields have other names.
    let own: Vec<&String> = t.fields.names.iter().filter(|(i, _)| mine.has(**i) && !t.inherited.contains(i)).map(|(_, n)| n).collect();
    let clash = t.inherited.iter().find(|i| own.contains(&&t.fields.names[*i])).copied();
    if let Some(c) = clash {
        let text = format!("not supported in Java: {}, whose field has the name of one of the class it inherits WITH DATA from", t.fields.names[&c]);
        t.fail(Error { position: crate::syntax::position(&mine.items[c].node), text });
    }
}
