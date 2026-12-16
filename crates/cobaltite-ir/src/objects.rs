//! Object-oriented COBOL, as IBM has it for Java: classes written in COBOL with their factory
//! and object data, methods, INVOKE, and object references. On z/OS these classes are Java
//! classes. Here only those written in COBOL can be executed, and java.lang.Object is the root of
//! each hierarchy, with only what the manuals name of it: NEW and `equals`.

use std::fmt;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Figurative, Floating, Kind, Number, Signs, Repr};
use cobaltite_semantics::{Definition, ItemId, Target, Usage};

use crate::lower::Lowerer;
use crate::operands::Value;
use crate::statements::{part, Context};
use crate::syntax::{error, nodes, parts, text_of, unsupported, upper, Part, Result};
use crate::*;

/// The class at the root of all others.
pub const ROOT: &str = "java.lang.Object";

/// What a program of the IR is.
#[derive(Clone, Debug, Default)]
pub enum Unit {
    #[default]
    Program,
    /// A class, by the names which Java has for it and for the class it inherits from. It has
    /// no statements, and the programs in it are its factory and object definitions.
    Class { name: String, parent: String },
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
    /// For an instance method: where it has the object it was invoked on, SELF.
    pub myself: Option<Place>,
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
        "factoryDefinition" => Some("factory"),
        "instanceDefinition" => Some("object"),
        "methodDefinition" => Some("method"),
        "valueTypeDefinition" | "interfaceDefinition" | "propertyDefinition" | "iteratorDefinition" => Some("other"),
        _ if node.has_child("valueTypeDefinition") || node.has_child("interfaceDefinition") => Some("other"),
        _ => None,
    }
}

impl<'a> Lowerer<'a> {
    pub fn is_method(&self) -> bool {
        self.program.node.is_node_named("methodDefinition")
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

    /// Classes and methods are refused unless the rules have them.
    pub fn objects_allowed(&self, node: &Tree) -> Result<()> {
        self.needs("run.objects", node)?;
        if !self.rules.has_java_objects {
            return error(node, "not supported: classes, methods and INVOKE, as the compiler does not have them");
        }
        Ok(())
    }

    /// The names of a class: as the program has it, and as Java has it.
    pub fn class_names(&self, node: &Rc<Tree>) -> Result<(String, String)> {
        let word = upper(node).trim().to_string();
        let is_it = |l: &&Lowerer<'a>| l.program.others.iter().any(|o| o.kind == "class" && o.name == word);
        match self.outwards().find(is_it) {
            Some(l) => Ok((word.clone(), l.java_name(&word, node)?)),
            None => error(node, format!("{word} is not a class in the REPOSITORY paragraph")),
        }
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
            Operand::Text(t) => String::from_utf8_lossy(&t).into_owned(),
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
        Ok(Unit::Class { name: self.java_name(&word, &heading)?, parent: self.java_name(&parent_word, parent)? })
    }

    /// A method, after its header and its data.
    pub fn method_unit(&mut self, by_value: &[Option<Place>], returning: &Option<Place>) -> Result<Unit> {
        let node = self.program.node.clone();
        self.objects_allowed(&node)?;
        let Some(heading) = crate::syntax::below(&node, "methodIdParagraph") else { return unsupported(&node) };
        let name = match nodes(&heading).as_slice() {
            [literal] if literal.is_node_named("alphanumericLiteral") => match self.literal(literal)? {
                Operand::Text(t) => String::from_utf8_lossy(&t).into_owned(),
                Operand::National(t) => String::from_utf8_lossy(&cobaltite_runtime::characters_of_national(&t).map_err(|_| self.wrong(&heading))?).into_owned(),
                _ => return unsupported(literal),
            },
            _ => return error(&heading, format!("not supported: {}, as IBM has a literal for the name of a method", text_of(&heading))),
        };
        let is_factory = match self.outer.as_deref().and_then(|o| o.program.node.name()) {
            Some("factoryDefinition") => true,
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
            let size = self.address_size().unwrap_or(8);
            let place = Place { kind: Rc::new(Kind::Object), ..self.temporary("SELF", size) };
            self.local.push(place.address..place.address + size);
            self.registers.push(("SELF", place.clone()));
            place
        });
        Ok(Unit::Method(Method { name, is_factory, parameters, returning, myself }))
    }

    fn wrong(&self, node: &Tree) -> Error {
        crate::syntax::unsupported::<()>(node).unwrap_err()
    }

    /// Where SELF is, in an instance method.
    fn myself(&self, node: &Tree) -> Result<Place> {
        match self.registers.iter().find(|r| r.0 == "SELF") {
            Some((_, p)) => Ok(p.clone()),
            None => error(node, "SELF is only in an instance method, the object it was invoked on"),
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
            (Usage::Binary | Usage::NativeBinary, Kind::Number(n)) if n.scale == 0 && n.signed => match n.digits {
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
        let from = match value.name().unwrap_or_default() {
            "null" => None,
            _ if special(value).as_deref() == Some("SELF") => Some((self.myself(value)?, Some(None))),
            _ => match self.object_target(value)? {
                Some(p) => {
                    let class = self.java_of(&p, value)?;
                    Some((p, Some(class)))
                }
                None => return error(value, format!("{} is not an object reference, NULL or SELF", upper(value))),
            },
        };
        for (place, node) in to {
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
            self.add(Operation::SetObject { to: place, from, class }, s);
        }
        Ok(Vec::new())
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
        let place = self.any_place(node)?;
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

    /// SELF as an operand.
    pub fn special_value(&self, node: &Rc<Tree>) -> Option<Result<Value>> {
        match special(node)?.as_str() {
            "SELF" => Some(self.myself(node).map(|p| Value::Operand(Operand::Item(p)))),
            "SUPER" => Some(error(node, "SUPER is only in INVOKE")),
            _ => None,
        }
    }

    /// INVOKE.
    pub fn invoke(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        self.objects_allowed(s)?;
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
                    let place = self.any_place(&n)?;
                    if place.part.is_some() {
                        return error(&n, format!("a part of {} cannot be after RETURNING", place.name));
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
                let place = self.place(&n)?;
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
        let invoke = Invoke { target, method, arguments, returning, returning_type, then, otherwise };
        self.end(End::Invoke(Box::new(invoke)), s, after);
        self.body(then, called, after, s, context);
        self.body(otherwise.unwrap_or(after), failed, after, s, context);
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
