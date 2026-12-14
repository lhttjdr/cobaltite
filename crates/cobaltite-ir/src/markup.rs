//! JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE, with their special registers.
//!
//! What IBM does is told in the Language Reference and the Programming Guide of
//! Enterprise COBOL 6.4. What GnuCOBOL does was found out with cobc 3.2, where the two
//! PARSE statements do nothing, so they are refused. Nothing is known of others.

use std::fmt;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Figurative, Kind, Number, Repr};
use cobaltite_semantics::{self as sem, Category, Definition, ItemId, Outcome, Target, Usage};

use crate::lower::Lowerer;
use crate::statements::Context;
use crate::syntax::{error, nodes, parts, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

#[derive(Debug)]
pub enum Markup {
    /// Fails with a code.
    Generate(Generate),
    /// JSON PARSE. Fails with a code.
    ParseJson(ParseJson),
    /// Starts XML PARSE. What follows is in [`End::XmlEvent`].
    StartXml(Rc<ParseXml>),
}

/// JSON GENERATE and XML GENERATE.
#[derive(Debug)]
pub struct Generate {
    /// `None` for JSON.
    pub xml: Option<XmlForm>,
    pub into: Place,
    pub count: Option<Place>,
    /// JSON-CODE or XML-CODE.
    pub code: Place,
    pub from: Shape,
}

#[derive(Debug)]
pub struct XmlForm {
    pub has_declaration: bool,
    pub namespace: Option<Operand>,
    pub prefix: Option<Operand>,
    /// The decimal point.
    pub point: char,
    /// There is a SUPPRESS, so that groups without anything in them are left out.
    pub suppresses: bool,
}

#[derive(Debug)]
pub struct ParseJson {
    pub text: Place,
    pub into: Shape,
    /// JSON-CODE
    pub code: Place,
    /// JSON-STATUS
    pub status: Place,
}

/// XML PARSE: each event performs the processing procedure from `first` to `last`.
#[derive(Debug)]
pub struct ParseXml {
    pub from: Place,
    /// With ENCODING 1208.
    pub is_unicode: bool,
    pub first: BlockId,
    pub last: ProcedureId,
    /// Where the next event is looked for, and where the program goes on at the end.
    pub ask: BlockId,
    pub done: BlockId,
    pub code: Place,
    pub event: Place,
    pub information: Place,
    /// XML-TEXT, XML-NAMESPACE and XML-NAMESPACE-PREFIX, with all they have room for, and
    /// the lengths of what they have.
    pub texts: [(Place, Place); 3],
}

/// A group or item, and what its text looks like.
#[derive(Debug)]
pub struct Shape {
    /// An occurrence, or the first one of the whole table.
    pub place: Place,
    pub element: Element,
    /// JSON: there is only the value, without the name.
    pub is_omitted: bool,
}

/// An item of a [`Shape`].
#[derive(Debug)]
pub struct Element {
    /// As it is in the text.
    pub name: String,
    /// The same for reading: if not it can be in upper or lower case.
    pub is_exact: bool,
    /// Where the first occurrence is, from the start of the first one of the shape.
    pub offset: usize,
    /// The bytes of one occurrence.
    pub size: usize,
    pub kind: Rc<Kind>,
    pub is_alphabetic: bool,
    pub occurs: Option<Table>,
    /// `None` for an elementary item.
    pub items: Option<Vec<Element>>,
    pub role: Role,
    /// SUPPRESS without WHEN.
    pub is_suppressed: bool,
    /// SUPPRESS with WHEN: if it is equal to one of them.
    pub unless: Vec<Figurative>,
    /// CONVERTING with BOOLEAN. All other values are false, if there is none for that.
    pub boolean: Option<Flag>,
    /// CONVERTING with NULL.
    pub null: Option<Figurative>,
    /// INDICATING: the item which tells whether it is null.
    pub indicator: Option<Indicator>,
    /// IGNORING
    pub ignores_null: bool,
}

/// In what way XML has an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Element,
    Attribute,
    Content,
}

/// The values of an item with one character.
#[derive(Clone, Debug)]
pub struct Flag {
    pub yes: Vec<(u8, u8)>,
    pub no: Option<u8>,
}

#[derive(Clone, Debug)]
pub struct Indicator {
    pub offset: usize,
    /// Of the tables it is in, from the outermost.
    pub strides: Vec<usize>,
    pub flag: Flag,
}

impl fmt::Display for Markup {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Markup::Generate(g) => {
                write!(f, "generate {} in {} from {}", if g.xml.is_some() { "XML" } else { "JSON" }, g.into, g.from)?;
                g.count.iter().try_for_each(|c| write!(f, " count {c}"))
            }
            Markup::ParseJson(p) => write!(f, "parse JSON in {} into {}", p.text, p.into),
            Markup::StartXml(p) => write!(f, "parse XML in {}", p.from),
        }
    }
}

impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} as {}", self.place, self.element)
    }
}

impl fmt::Display for Element {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}{}", if self.role == Role::Attribute { "@" } else { "" }, self.name)?;
        if let Some(t) = &self.occurs {
            write!(f, "[{}]", t.count)?;
        }
        if self.is_suppressed {
            write!(f, " suppressed")?;
        }
        if let Some(items) = &self.items {
            write!(f, " (")?;
            for (i, e) in items.iter().enumerate() {
                write!(f, "{}{e}", if i > 0 { ", " } else { "" })?;
            }
            write!(f, ")")?;
        }
        Ok(())
    }
}

/// What the program can only read.
const READ_ONLY: &[&str] = &["XML-EVENT", "XML-TEXT", "XML-NAMESPACE", "XML-NAMESPACE-PREFIX", "XML-INFORMATION", "JSON-STATUS"];

pub(crate) type Registers = Vec<(&'static str, Place)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verb {
    JsonGenerate,
    JsonParse,
    XmlGenerate,
}

/// Generic ones are for all items, or for those of a class or with a role.
struct Suppression {
    item: Option<ItemId>,
    is_numeric: Option<bool>,
    role: Option<Role>,
    /// Empty without WHEN.
    when: Vec<Figurative>,
    node: Rc<Tree>,
}

/// What the phrases say about items.
#[derive(Default)]
struct Phrases {
    names: Vec<(ItemId, String)>,
    omitted: bool,
    roles: Vec<(ItemId, Role)>,
    has_attributes: bool,
    suppressions: Vec<Suppression>,
    booleans: Vec<(ItemId, Flag)>,
    nulls: Vec<(ItemId, Figurative)>,
    /// The item, and the one which tells about it.
    indicators: Vec<(ItemId, ItemId, Flag)>,
    ignored_nulls: Vec<ItemId>,
    ignores_all: bool,
}

/// The group or item of a statement.
struct Root<'l, 'a> {
    owner: &'l Lowerer<'a>,
    /// How many programs further out it is.
    up: usize,
    id: ItemId,
    verb: Verb,
    is_whole_table: bool,
}

fn word_in(node: &Tree, word: &str) -> bool {
    parts(node).iter().any(|p| matches!(p, Part::Word(w) if w == word))
}

fn has_named(node: &Rc<Tree>, names: &[&str]) -> bool {
    node.name().is_some_and(|n| names.contains(&n)) || node.children().iter().any(|c| has_named(c, names))
}

fn all_named(node: &Rc<Tree>, name: &str, out: &mut Vec<Rc<Tree>>) {
    if node.is_node_named(name) {
        out.push(node.clone());
    }
    node.children().iter().for_each(|c| all_named(c, name, out));
}

fn is_xml_like(name: &str) -> bool {
    name.get(..3).is_some_and(|n| n.eq_ignore_ascii_case("xml"))
}

impl<'a> Lowerer<'a> {
    // -- special registers ---------------------------------------------------

    /// Those of a source unit are in its outermost program. Gives what they start with.
    pub fn markup_registers(&mut self, model: &sem::Model) -> Vec<(usize, Vec<u8>)> {
        let statements = ["jsonGenerateStatement", "jsonParseStatement", "xmlGenerateStatement", "xmlParseStatement"];
        let uses = |p: &sem::Program| {
            let is_register = |r: &sem::Reference| (r.name.starts_with("XML-") || r.name.starts_with("JSON-")) && r.outcome == Outcome::BuiltIn;
            p.references.iter().any(is_register) || has_named(&p.node, &statements)
        };
        let id = self.id;
        let is_in = |i: usize| std::iter::successors(Some(i), |&i| model.programs[i].parent).any(|i| i == id);
        if self.program.parent.is_some() || !(self.rules.is_exact() || self.rules.is_limited()) {
            return Vec::new();
        }
        let inside: Vec<&sem::Program> = model.programs.iter().enumerate().filter(|(i, p)| is_in(*i) && uses(p)).map(|x| x.1).collect();
        if inside.is_empty() {
            return Vec::new();
        }
        if self.rules.is_exact() && model.programs.iter().any(|p| p.parent == Some(id)) {
            self.fail(error::<()>(&self.program.node, "not supported: the special registers of XML and JSON in a program with others in it, for GnuCOBOL").unwrap_err());
        }
        let number = match self.rules.is_exact() {
            true => crate::rules::return_code(&self.rules),
            false => Number { repr: if self.rules.cuts_binaries { Repr::Binary } else { Repr::WholeBinary }, ..Number::counter(9) },
        };
        for name in ["JSON-CODE", "JSON-STATUS", "XML-CODE", "XML-INFORMATION"] {
            let place = Place { kind: Rc::new(Kind::Number(number)), ..self.counter(name, 9) };
            self.registers.push((name, place));
        }
        let event = self.temporary("XML-EVENT", 30);
        let spaces = (event.address, vec![b' '; event.size]);
        self.registers.push(("XML-EVENT", event));
        // Twice, as something can start in one segment and go on in the next one.
        let longest = inside.iter().map(|p| longest_document(model, p)).max().unwrap_or(0) * 2;
        for (name, most) in [("XML-TEXT", usize::MAX), ("XML-NAMESPACE", 32768), ("XML-NAMESPACE-PREFIX", 4096)] {
            let length = self.counter(name, 9);
            let size = longest.min(most);
            let count = Expression::Item(length);
            let cut = Some(Box::new(Cut { count, max: size as u64, min: 0, stride: 1, is_inside: false, within: Vec::new() }));
            let place = Place { cut, ..self.temporary(name, size) };
            self.registers.push((name, place));
        }
        vec![spaces]
    }

    /// One of them, if the program has them.
    pub fn markup_register(&self, name: &str) -> Option<Place> {
        let of = |l: &Lowerer<'a>| l.registers.iter().find(|r| r.0 == name).map(|r| r.1.clone());
        of(self).or_else(|| self.shared(of))
    }

    fn needed_register(&self, name: &str, node: &Tree) -> Result<Place> {
        self.markup_register(name).map_or_else(|| error(node, format!("not supported: {name} here")), Ok)
    }

    /// An error if a statement changes something which is only to be read.
    pub fn can_change(&self, place: &Place, node: &Tree) -> Result<()> {
        match place.item.is_none() && READ_ONLY.contains(&place.name.as_str()) {
            true => error(node, format!("only the statements for XML and JSON can change {}", place.name)),
            false => Ok(()),
        }
    }

    // -- statements ----------------------------------------------------------

    fn knows_markup(&self, s: &Tree, is_parse: bool) -> Result<()> {
        let verb = if upper(s).starts_with("JSON") { "JSON" } else { "XML" };
        let verb = format!("{verb} {}", if is_parse { "PARSE" } else { "GENERATE" });
        match () {
            _ if self.rules.is_limited() => Ok(()),
            _ if self.rules.is_exact() && !is_parse => Ok(()),
            _ if self.rules.is_exact() => error(s, format!("not supported: {verb}, which cobc 3.2 does not execute")),
            _ => error(s, format!("not supported: {verb}, as it is not known how it is executed")),
        }
    }

    pub fn generate_markup(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        self.knows_markup(s, false)?;
        let is_xml = s.is_node_named("xmlGenerateStatement");
        let verb = if is_xml { Verb::XmlGenerate } else { Verb::JsonGenerate };
        let is_gnucobol = self.rules.is_exact();
        let (mut into, mut from, mut count) = (None, None, None);
        let (mut namespace, mut prefix) = (None, None);
        let (mut has_declaration, mut is_unicode) = (false, false);
        let mut word = String::new();
        let mut rest = Vec::new();
        for p in parts(s) {
            match p {
                Part::Word(w) if w == "XML-DECLARATION" => has_declaration = true,
                // See `phrases_for`.
                Part::Word(w) if w == "ATTRIBUTES" => {}
                Part::Word(w) if !matches!(w.as_str(), "IN" | "WITH" | "IS" | "OF") => word = w,
                Part::Word(_) => {}
                Part::Node(n) => match (n.name().unwrap_or_default(), word.as_str()) {
                    ("onException" | "notOnException" | "end", _) => {}
                    ("codepage" | "jsonEncoding", _) if is_gnucobol && is_xml => {}
                    ("codepage" | "jsonEncoding", _) => is_unicode = self.is_unicode(&n)?,
                    ("identifier", "GENERATE") => into = Some(n),
                    ("identifier", "FROM") => from = Some(n),
                    ("identifier", "COUNT") => count = Some(n),
                    ("identifier" | "literal" | "alphanumericLiteral", "NAMESPACE") => namespace = Some(n),
                    ("identifier" | "literal" | "alphanumericLiteral", "NAMESPACE-PREFIX") => prefix = Some(n),
                    _ => rest.push(n),
                },
            }
        }
        let (Some(into), Some(from)) = (into, from) else { return unsupported(s) };
        if has_declaration && !is_gnucobol && !is_unicode {
            return error(s, "not supported: XML-DECLARATION without ENCODING 1208, as it has the encoding of the compiler option CODEPAGE then");
        }
        let root = self.root(&from, verb)?;
        let phrases = self.phrases_for(s, &rest, &root)?;
        if is_gnucobol && has_attribute_with_when(&phrases) {
            // It goes on writing the same until the disk is full.
            return error(s, "not supported: SUPPRESS with WHEN and TYPE with ATTRIBUTE or CONTENT, for which cobc 3.2 does not come to an end");
        }
        let suppresses = !phrases.suppressions.is_empty();
        let shape = self.shape(&root, &from, phrases)?;
        if shape.is_omitted && shape.element.items.is_none() && is_gnucobol {
            return error(s, "not supported: OMITTED for an item which is not a group, for which cobc 3.2 fails");
        }
        if is_gnucobol && !has_item(&shape.element) {
            return error(s, format!("{} has nothing for this statement", shape.element.name));
        }
        let has_attributes = shape.element.items.iter().flatten().any(|e| e.role == Role::Attribute);
        if namespace.is_some() && has_attributes && !is_gnucobol {
            return error(s, "not supported: NAMESPACE and attributes of the first element, as it is not known which of them is first");
        }
        let target = self.receiver_of_markup(&into)?;
        let count = match count {
            Some(n) => {
                let place = self.changed(&n)?;
                if !matches!(&*place.kind, Kind::Number(k) if k.scale == 0) {
                    return error(&n, format!("{} has to be an integer", place.name));
                }
                Some(place)
            }
            None => None,
        };
        let text = |l: &Self, n: Option<Rc<Tree>>, is_prefix| n.map(|n| l.name_of_namespace(&n, is_prefix)).transpose();
        let xml = match is_xml {
            true => {
                let point = if self.program.pictures.decimal_point_is_comma { ',' } else { '.' };
                if point == ',' && !is_gnucobol && has_decimals(&shape.element) {
                    return error(s, "not supported: numbers with decimals in XML with DECIMAL-POINT IS COMMA, as it is not known how they are written");
                }
                Some(XmlForm { has_declaration, namespace: text(self, namespace, false)?, prefix: text(self, prefix, true)?, point, suppresses })
            }
            false => None,
        };
        let code = self.needed_register(if is_xml { "XML-CODE" } else { "JSON-CODE" }, s)?;
        self.add(Operation::Markup(Box::new(Markup::Generate(Generate { xml, into: target, count, code, from: shape }))), s);
        self.markup_phrases(s, context)
    }

    pub fn parse_json(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        self.knows_markup(s, true)?;
        let (mut text, mut into) = (None, None);
        let mut word = String::new();
        let mut rest = Vec::new();
        for p in parts(s) {
            match p {
                Part::Word(w) if w == "DETAIL" => return error(s, "not supported: WITH DETAIL, which issues messages of the runtime of IBM"),
                Part::Word(w) if w == "SUPPRESS" && self.uses("JSON-STATUS") => {
                    return error(s, "not supported: SUPPRESS and JSON-STATUS, as it is not known whether what is suppressed counts for that");
                }
                Part::Word(w) if !matches!(w.as_str(), "WITH" | "OF" | "ALSO") => word = w,
                Part::Word(_) => {}
                Part::Node(n) => match (n.name().unwrap_or_default(), word.as_str()) {
                    ("onException" | "notOnException" | "end", _) => {}
                    ("jsonEncoding", _) => _ = self.is_unicode(&n)?,
                    ("identifier", "PARSE") => text = Some(n),
                    ("identifier", "INTO") => into = Some(n),
                    _ => rest.push(n),
                },
            }
        }
        let (Some(text), Some(into)) = (text, into) else { return unsupported(s) };
        let root = self.root(&into, Verb::JsonParse)?;
        let phrases = self.phrases_for(s, &rest, &root)?;
        let shape = self.shape(&root, &into, phrases)?;
        if shape.is_omitted && shape.element.items.is_none() && shape.element.occurs.is_none() {
            return error(&into, "OMITTED is only for groups and tables here");
        }
        let text = self.document(&text)?;
        let (code, status) = (self.needed_register("JSON-CODE", s)?, self.needed_register("JSON-STATUS", s)?);
        self.add(Operation::Markup(Box::new(Markup::ParseJson(ParseJson { text, into: shape, code, status }))), s);
        self.markup_phrases(s, context)
    }

    pub fn parse_xml(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        self.knows_markup(s, true)?;
        if self.debugging.is_some() {
            return error(s, "not supported: XML PARSE in a program with USE FOR DEBUGGING");
        }
        let mut from = None;
        let mut is_unicode = false;
        for p in parts(s) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "RETURNING" | "VALIDATING") => return error(s, format!("not supported: {w} in XML PARSE")),
                Part::Word(_) => {}
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "identifier" => from = Some(n),
                    "codepage" => is_unicode = self.is_unicode(&n)?,
                    "procedureName" | "onException" | "notOnException" | "end" => {}
                    _ => return unsupported(&n),
                },
            }
        }
        let names = s.children_named("procedureName");
        let (Some(from), Some(first), Some(last)) = (from, names.first(), names.last()) else { return unsupported(s) };
        let (first, last) = (self.procedure(first)?, self.procedure(last)?);
        if self.declarative_of(Some(first)).or(self.declarative_of(Some(last))).is_some() {
            return error(s, "not supported: a section of the DECLARATIVES here");
        }
        let from = self.document(&from)?;
        let register = |name| self.needed_register(name, s);
        let text = |name| {
            let place = register(name)?;
            match place.cut.as_ref().map(|c| &c.count) {
                Some(Expression::Item(length)) => Ok((Place { cut: None, ..place.clone() }, length.clone())),
                _ => unreachable!("its length varies"),
            }
        };
        let texts = [text("XML-TEXT")?, text("XML-NAMESPACE")?, text("XML-NAMESPACE-PREFIX")?];
        let (code, event, information) = (register("XML-CODE")?, register("XML-EVENT")?, register("XML-INFORMATION")?);
        let (ask, done) = (self.block(), self.block());
        let parse = Rc::new(ParseXml { from, is_unicode, first: self.starts[first], last, ask, done, code, event, information, texts });
        self.add(Operation::Markup(Box::new(Markup::StartXml(parse.clone()))), s);
        self.end(End::Jump(ask), s, ask);
        self.end(End::XmlEvent(parse), s, done);
        self.markup_phrases(s, context)
    }

    /// ON EXCEPTION and NOT ON EXCEPTION.
    fn markup_phrases(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        if let Some(name) = s.child_named("onException").and_then(|p| p.child_named("qualifiedDataName")) {
            return unsupported(&name);
        }
        self.exceptions(s, "onException", "notOnException", s, context);
        Ok(())
    }

    fn uses(&self, register: &str) -> bool {
        self.outwards().any(|l| l.program.references.iter().any(|r| r.name == register && r.outcome == Outcome::BuiltIn))
    }

    /// ENCODING: only UTF-8, and no code page of the mainframe.
    fn is_unicode(&self, node: &Rc<Tree>) -> Result<bool> {
        let text = upper(node);
        let number = text.split_whitespace().last().unwrap_or_default();
        match number {
            "1208" => Ok(true),
            _ => error(node, format!("not supported: the encoding {text}; only 1208 is, which is UTF-8")),
        }
    }

    fn name_of_namespace(&self, node: &Rc<Tree>, is_prefix: bool) -> Result<Operand> {
        let is_text = |l: &Self, p: &Place| {
            let item = p.item.map(|i| &l.owner(p).program.items[i]);
            item.is_some_and(|i| i.picture.as_ref().is_some_and(|p| p.category == Category::Alphanumeric)) && matches!(&*p.kind, Kind::Text)
        };
        let operand = if node.is_node_named("alphanumericLiteral") { self.literal(node)? } else { self.operand(node)? };
        match operand {
            Operand::Text(t) => {
                // cobc does not translate it if it is not valid.
                let is_valid = match is_prefix {
                    _ if !self.rules.is_exact() => Some(true),
                    true => cobaltite_runtime::xml::is_local_name(&t),
                    false => cobaltite_runtime::xml::is_namespace(&t),
                };
                match is_valid {
                    Some(true) => Ok(Operand::Text(t)),
                    Some(false) => error(node, format!("{} is not valid here", text_of(node))),
                    None => unsupported(node),
                }
            }
            Operand::Item(p) if is_text(self, &p) => Ok(Operand::Item(p)),
            _ => error(node, format!("{} has to be alphanumeric", upper(node))),
        }
    }

    /// Whether an item is alphanumeric, or a group.
    fn has_characters(&self, place: &Place) -> bool {
        let item = place.item.map(|i| &self.owner(place).program.items[i]);
        let is_text = |i: &sem::DataItem| {
            i.is_group() || i.renames.is_none() && i.picture.as_ref().is_some_and(|p| p.category == Category::Alphanumeric)
        };
        item.is_some_and(is_text) && matches!(&*place.kind, Kind::Text)
    }

    /// The text for PARSE.
    fn document(&self, node: &Rc<Tree>) -> Result<Place> {
        let place = self.place(node)?;
        if !self.has_characters(&place) {
            return error(node, format!("not supported: {} here, as it is neither an alphanumeric item nor a group", place.name));
        }
        Ok(place)
    }

    /// Where GENERATE writes.
    fn receiver_of_markup(&self, node: &Rc<Tree>) -> Result<Place> {
        let place = self.changed(node)?;
        let is_changed = !place.subscripts.is_empty() || place.part.is_some();
        if !self.has_characters(&place) || is_changed && self.rules.is_exact() {
            return error(node, format!("{} has to be an alphanumeric item or a group here", upper(node)));
        }
        Ok(place)
    }

    // -- shapes --------------------------------------------------------------

    fn root<'l>(&'l self, node: &Rc<Tree>, verb: Verb) -> Result<Root<'l, 'a>> {
        let name = self.name(node)?;
        if name.modifier.is_some() {
            return error(node, "this cannot have a reference modification");
        }
        let Some(Target { program, definition: Definition::Item(id) }) = self.resolved(&name.node)? else {
            return error(node, format!("{} is not an item", upper(node)));
        };
        let Some((up, owner)) = self.around(program) else { return unsupported(node) };
        let item = &owner.program.items[id];
        if item.renames.is_some() {
            return error(node, format!("{} has the clause RENAMES", upper(node)));
        }
        let tables = owner.tables(id)?;
        if !tables.is_empty() && self.rules.is_exact() {
            return error(node, format!("not supported: {} here, as cobc 3.2 does not take tables into account", upper(node)));
        }
        // An example of IBM for JSON PARSE has a number.
        let has_to_be_text = verb != Verb::JsonParse && !self.rules.is_exact();
        if !item.is_group() && has_to_be_text && !matches!((&item.picture, item.justified), (Some(p), false) if p.category == Category::Alphanumeric) {
            return error(node, format!("{} has to be alphanumeric or a group", upper(node)));
        }
        let is_whole_table = item.occurs.is_some() && name.subscripts.len() + 1 == tables.len();
        if is_whole_table && verb == Verb::XmlGenerate {
            return error(node, format!("{} needs a subscript here", upper(node)));
        }
        Ok(Root { owner, up, id, verb, is_whole_table })
    }

    /// An item which a phrase is for.
    fn item_in(&self, root: &Root, node: &Rc<Tree>) -> Result<ItemId> {
        let name = self.name(node)?;
        let target = self.resolved(&name.node)?;
        let id = match target {
            Some(Target { program, definition: Definition::Item(id) })
                if program == root.owner.id && name.subscripts.is_empty() && name.modifier.is_none() && root.owner.is_below(id, root.id) =>
            {
                id
            }
            _ => return error(node, format!("{} is not an item of {}", upper(node), root.name(root.id))),
        };
        let around = std::iter::successors(Some(id), |&i| root.owner.program.items[i].parent).take_while(|&i| i != root.id);
        match around.into_iter().any(|i| root.is_ignored(i)) {
            true => error(node, format!("{} is not part of what is generated or parsed", upper(node))),
            false => Ok(id),
        }
    }

    /// `rest`: the nodes of the statement which are for phrases.
    fn phrases_for(&self, s: &Rc<Tree>, rest: &[Rc<Tree>], root: &Root) -> Result<Phrases> {
        let mut out = Phrases { has_attributes: word_in(s, "ATTRIBUTES"), ..Phrases::default() };
        let is_gnucobol = self.rules.is_exact();
        let mut had_every = false;
        for n in rest {
            let items = n.children_named("identifier");
            match n.name().unwrap_or_default() {
                "naming" => {
                    let [item] = &items[..] else { return unsupported(n) };
                    let id = self.item_in(root, item)?;
                    match n.child_named("literal") {
                        Some(literal) => {
                            out.names.push((id, self.name_by_literal(&literal, root.verb)?));
                            out.omitted &= is_gnucobol || id != root.id;
                        }
                        None if id != root.id => return error(n, "OMITTED is only for the item of the statement itself"),
                        None => out.omitted |= !is_gnucobol || out.names.iter().all(|x| x.0 != id),
                    }
                }
                "typing" => {
                    let [item] = &items[..] else { return unsupported(n) };
                    let id = self.item_in(root, item)?;
                    let role = match () {
                        _ if word_in(n, "ATTRIBUTE") => Role::Attribute,
                        _ if word_in(n, "CONTENT") => Role::Content,
                        _ => Role::Element,
                    };
                    let entry = &root.owner.program.items[id];
                    if entry.is_group() || id == root.id || role == Role::Attribute && entry.occurs.is_some() {
                        return error(n, format!("{} cannot have this type", upper(item)));
                    }
                    out.roles.push((id, role));
                }
                "suppression" => {
                    let is_every = word_in(n, "EVERY");
                    if is_gnucobol && had_every && (is_every || !items.is_empty()) {
                        return error(n, "nothing but a WHEN can follow EVERY");
                    }
                    had_every |= is_every;
                    out.suppressions.push(self.suppression(root, n)?);
                }
                // SUPPRESS of JSON PARSE.
                "identifier" => {
                    let item = Some(self.item_below(root, n)?);
                    out.suppressions.push(Suppression { item, is_numeric: None, role: None, when: Vec::new(), node: n.clone() });
                }
                "converting" => self.converting(root, n, &mut out)?,
                "indicating" => self.indicating(root, n, &mut out)?,
                "ignoring" => {
                    out.ignores_all |= word_in(n, "ALL") || items.is_empty();
                    if word_in(n, "ALL") && !items.is_empty() {
                        return unsupported(n);
                    }
                    for i in &items {
                        out.ignored_nulls.push(self.item_in(root, i)?);
                    }
                }
                _ => return unsupported(n),
            }
        }
        if !is_gnucobol {
            // The last one counts.
            out.names.reverse();
            out.roles.reverse();
        }
        if is_gnucobol && !out.roles.is_empty() && out.suppressions.iter().any(|s| s.role == Some(Role::Attribute)) {
            return error(s, "not supported: EVERY ATTRIBUTE and TYPE, which has no effect in cobc 3.2");
        }
        Ok(out)
    }

    fn item_below(&self, root: &Root, node: &Rc<Tree>) -> Result<ItemId> {
        let id = self.item_in(root, node)?;
        if id == root.id {
            return error(node, format!("{} is all there is", upper(node)));
        }
        Ok(id)
    }

    fn name_by_literal(&self, node: &Rc<Tree>, verb: Verb) -> Result<String> {
        let Operand::Text(text) = self.literal(node)? else { return error(node, "a name has to be in quotes") };
        let Ok(name) = String::from_utf8(text) else { return unsupported(node) };
        if verb == Verb::XmlGenerate || self.rules.is_exact() {
            match cobaltite_runtime::xml::is_local_name(name.as_bytes()) {
                Some(true) => {}
                Some(false) => return error(node, format!("{name} is not a valid name here")),
                None => return error(node, "not supported: a name with characters other than ASCII"),
            }
        }
        Ok(name)
    }

    fn suppression(&self, root: &Root, n: &Rc<Tree>) -> Result<Suppression> {
        let mut out = Suppression { item: None, is_numeric: None, role: None, when: Vec::new(), node: n.clone() };
        for p in parts(n) {
            match p {
                Part::Word(w) => match w.as_str() {
                    "EVERY" => {}
                    "NUMERIC" => out.is_numeric = Some(true),
                    "NONNUMERIC" => out.is_numeric = Some(false),
                    "ATTRIBUTE" => out.role = Some(Role::Attribute),
                    "ELEMENT" => out.role = Some(Role::Element),
                    _ => return unsupported(n),
                },
                Part::Node(i) if i.is_node_named("identifier") => out.item = Some(self.item_below(root, &i)?),
                Part::Node(w) if w.is_node_named("whenPhrase") => {
                    for value in w.children_named("figurativeConstant") {
                        out.when.push(self.figurative(&value)?);
                    }
                }
                Part::Node(i) => return unsupported(&i),
            }
        }
        if let Some(id) = out.item.filter(|_| !out.when.is_empty()) {
            if root.owner.program.items[id].is_group() {
                return error(n, format!("{} is a group, which cannot have WHEN", root.name(id)));
            }
            if !self.rules.is_exact() && out.when.iter().any(|f| !root.can_be(id, f)) {
                return error(n, format!("{} cannot be compared with this", root.name(id)));
            }
        }
        if self.rules.is_exact() && root.verb == Verb::JsonGenerate && !out.when.is_empty() {
            return error(n, "SUPPRESS cannot have WHEN here for GnuCOBOL");
        }
        Ok(out)
    }

    /// ZERO, SPACE, LOW-VALUE or HIGH-VALUE.
    fn figurative(&self, node: &Rc<Tree>) -> Result<Figurative> {
        let is_one = matches!(upper(node).trim_end_matches('S').trim_end_matches('E'), "ZERO" | "SPAC" | "LOW-VALU" | "HIGH-VALU");
        match self.literal(node)? {
            Operand::Figurative(f) if is_one => Ok(f),
            _ => error(node, format!("{} cannot be here", upper(node))),
        }
    }

    /// An item with one character.
    fn one_character(&self, root: &Root, id: ItemId, node: &Tree) -> Result<()> {
        let item = &root.owner.program.items[id];
        let is_one = item.picture.as_ref().is_some_and(|p| p.category == Category::Alphanumeric && p.positions == 1);
        if is_one && !item.is_group() { Ok(()) } else { error(node, format!("{} has to have PICTURE X", root.name(id))) }
    }

    fn one_byte(&self, operand: &Operand, node: &Tree) -> Result<u8> {
        match operand {
            Operand::Text(t) if t.len() == 1 => Ok(t[0]),
            Operand::Figurative(f) => Ok(cobaltite_runtime::figurative_bytes(f, 1)[0]),
            _ => error(node, "this has to be one character"),
        }
    }

    /// What tells whether something is so: one or two level 88 of the item, or literals. Also
    /// gives the item which they are for.
    fn flag(&self, root: &Root, n: &Rc<Tree>, values: &[Rc<Tree>]) -> Result<(Flag, Option<ItemId>)> {
        let is_parse = root.verb == Verb::JsonParse;
        let of = |node: &Rc<Tree>| -> Result<(Vec<(u8, u8)>, Option<u8>, Option<ItemId>)> {
            let Some(condition) = self.condition_name(node) else {
                let value = self.one_byte(&self.literal(node)?, node)?;
                return Ok((vec![(value, value)], None, None));
            };
            if condition.0 != root.owner.id {
                return unsupported(node);
            }
            let item = root.owner.program.conditions[condition.1].item;
            let mut all = Vec::new();
            for v in self.condition_values(condition)? {
                let low = self.one_byte(&v.low, node)?;
                all.push((low, v.high.map_or(Ok(low), |h| self.one_byte(&h, node))?));
            }
            let no = self.false_value(condition)?.map(|f| self.one_byte(&f, node)).transpose()?;
            Ok((all, no, Some(item)))
        };
        match values {
            [one] => {
                let (yes, no, item) = of(one)?;
                if is_parse && no.is_none() {
                    return error(n, "this needs a value for false");
                }
                Ok((Flag { yes, no: no.filter(|_| is_parse) }, item))
            }
            [yes, no] if is_parse => {
                let ((yes, _, item), (no, _, other)) = (of(yes)?, of(no)?);
                if item != other {
                    return error(n, "these are not for the same item");
                }
                Ok((Flag { yes, no: no.first().map(|v| v.0) }, item))
            }
            _ => unsupported(n),
        }
    }

    fn converting(&self, root: &Root, n: &Rc<Tree>, out: &mut Phrases) -> Result<()> {
        let all = nodes(n);
        let Some((item, values)) = all.split_first() else { return unsupported(n) };
        let id = self.item_in(root, item)?;
        if word_in(n, "NULL") {
            let [value] = values else { return unsupported(n) };
            let value = self.figurative(value)?;
            if !root.owner.program.items[id].is_group() {
                if !root.can_be(id, &value) {
                    return error(n, format!("{} cannot be compared with this", root.name(id)));
                }
                crate::statements::check_move(&Operand::Figurative(value.clone()), &root.name(id), &root.owner.kind_of(id)?, n)?;
            }
            out.nulls.push((id, value));
            return Ok(());
        }
        self.one_character(root, id, n)?;
        let (flag, of) = self.flag(root, n, values)?;
        if of.is_some_and(|i| i != id) {
            return error(n, format!("the condition is not for {}", root.name(id)));
        }
        out.booleans.push((id, flag));
        Ok(())
    }

    fn indicating(&self, root: &Root, n: &Rc<Tree>, out: &mut Phrases) -> Result<()> {
        let all = nodes(n);
        let Some((item, values)) = all.split_first() else { return unsupported(n) };
        let id = self.item_below(root, item)?;
        // `'Y' IN X`
        let (values, named) = match values.split_last() {
            Some((last, values)) if word_in(n, "IN") => (values, Some(self.item_below(root, last)?)),
            _ => (values, None),
        };
        let (flag, of) = self.flag(root, n, values)?;
        let Some(by) = named.or(of) else { return unsupported(n) };
        let tables = |i| root.owner.tables(i).map(|t| t.len());
        if !root.owner.is_below(by, root.id) || by == id || tables(by)? != tables(id)? {
            return error(n, format!("not supported: {} as what tells whether {} is null", root.name(by), root.name(id)));
        }
        self.one_character(root, by, n)?;
        out.indicators.push((id, by, flag));
        Ok(())
    }

    fn shape(&self, root: &Root, node: &Rc<Tree>, phrases: Phrases) -> Result<Shape> {
        let name = self.name(node)?;
        let (subscripts, start) = (self.subscripts(&name.subscripts)?, root.owner.layout(root.id, node)?.offset);
        let place = match root.is_whole_table {
            true => root.owner.whole_table(root.id, &name.node, subscripts)?.0,
            false => root.owner.place_of(Some(Definition::Item(root.id)), &name.node, subscripts)?,
        };
        let place = self.seen(place, root.up);
        let mut names = Vec::new();
        let Some(element) = self.element(root, root.id, &phrases, start, &mut names)? else {
            return error(node, format!("{} has no items which count here", root.name(root.id)));
        };
        if self.rules.is_exact() && element.items.as_ref().is_some_and(Vec::is_empty) {
            return error(node, format!("{} has no items which count here", root.name(root.id)));
        }
        let ambiguous = (1..names.len()).find(|&i| names[..i].contains(&names[i]));
        if let Some(i) = ambiguous.filter(|_| root.verb != Verb::XmlGenerate || self.rules.is_exact()) {
            return error(node, format!("{} has more than one item {}", root.name(root.id), names[i]));
        }
        self.check_names(&element, root.verb, node)?;
        if !self.rules.is_exact() && element.items.is_none() && phrases.suppressions.iter().any(|s| s.item.is_none()) {
            return error(node, "not supported: SUPPRESS for an item which is all there is");
        }
        Ok(Shape { place, element, is_omitted: phrases.omitted })
    }

    /// The names which are written have to be different as well.
    fn check_names(&self, e: &Element, verb: Verb, node: &Tree) -> Result<()> {
        let Some(items) = &e.items else { return Ok(()) };
        let is_same = |a: &Element, b: &Element| match verb {
            Verb::JsonParse if !(a.is_exact && b.is_exact) => a.name.eq_ignore_ascii_case(&b.name),
            Verb::XmlGenerate if self.rules.is_exact() => a.name == b.name && a.role == Role::Attribute && b.role == Role::Attribute,
            Verb::XmlGenerate => a.name == b.name && a.role == b.role && a.role != Role::Content,
            _ => a.name == b.name,
        };
        for (i, a) in items.iter().enumerate() {
            if items[..i].iter().any(|b| is_same(a, b)) {
                return error(node, format!("not supported: two items of {} with the name {}", e.name, a.name));
            }
            self.check_names(a, verb, node)?;
        }
        Ok(())
    }

    /// `None` if it has nothing which counts. `names` gets those of all items.
    fn element(&self, root: &Root, id: ItemId, phrases: &Phrases, start: u64, names: &mut Vec<String>) -> Result<Option<Element>> {
        let owner = root.owner;
        let item = &owner.program.items[id];
        let is_gnucobol = self.rules.is_exact();
        let node = &item.node;
        let is_root = id == root.id;
        let layout = owner.layout(id, node)?;
        if item.occurs.is_some() && is_gnucobol {
            return error(node, format!("not supported: {}, as cobc 3.2 does not take tables into account", root.name(id)));
        }
        names.extend(item.name.clone());
        let items = match item.is_group() {
            false => None,
            true => {
                let mut items = Vec::new();
                for &c in &item.children {
                    let is_indicator = phrases.indicators.iter().any(|i| i.1 == c);
                    if root.is_ignored(c) || is_indicator {
                        continue;
                    }
                    items.extend(self.element(root, c, phrases, start, names)?);
                }
                if items.is_empty() && !is_gnucobol {
                    return Ok(None);
                }
                if item.name.is_none() {
                    return error(node, "not supported: a group without a name, as it is not known what it is here");
                }
                Some(items)
            }
        };
        let kind = match items.is_some() {
            true => Kind::Text,
            false => self.kind_for_markup(root, id)?,
        };
        let written = item.name_node.as_ref().map_or_else(String::new, |n| text_of(n));
        let named = phrases.names.iter().find(|n| n.0 == id).map(|n| n.1.clone());
        let is_exact = named.is_some();
        let starts_badly = written.starts_with(|c: char| c.is_ascii_digit()) || !is_gnucobol && is_xml_like(&written);
        let name = match named {
            Some(name) => name,
            None if root.verb == Verb::XmlGenerate && starts_badly => format!("_{written}"),
            None => written,
        };
        if !name.is_ascii() && !is_exact {
            return error(node, format!("not supported: the name {name}, which has characters other than ASCII"));
        }
        // cobc makes attributes only of the items directly in the record.
        let is_near = !is_gnucobol || item.parent == Some(root.id);
        let can_be_attribute = items.is_none() && !is_root && item.occurs.is_none() && is_near;
        let role = match phrases.roles.iter().find(|r| r.0 == id) {
            Some(r) => r.1,
            None if phrases.has_attributes && can_be_attribute => Role::Attribute,
            None => Role::Element,
        };
        if is_gnucobol && role == Role::Attribute && matches!(&kind, Kind::Number(n) if !matches!(n.repr, Repr::Zoned(_))) {
            return error(node, format!("not supported: {} as an attribute, as cobc 3.2 writes its bytes as they are", root.name(id)));
        }
        let occurs = match item.occurs {
            Some(o) if !is_root || root.is_whole_table => {
                let count = match o.variable {
                    true => Expression::Item(self.seen(owner.depending_on(id, node)?, root.up)),
                    false => Expression::Number(Decimal::new(layout.occurrences as i128, 0)),
                };
                if let (Expression::Item(p), Verb::JsonParse) = (&count, root.verb) {
                    if p.item.is_some_and(|i| std::ptr::eq(self.owner(p), owner) && owner.is_below(i, root.id)) {
                        return error(node, format!("{} cannot be in what JSON PARSE changes", p.name));
                    }
                }
                Some(Table { count, max: layout.occurrences, stride: layout.size as usize })
            }
            _ => None,
        };
        let is_numeric = matches!(kind, Kind::Number(_) | Kind::Floating(_));
        let (is_suppressed, unless) = self.suppressed(root, id, phrases, (items.is_some(), is_numeric, role))?;
        let indicator = match phrases.indicators.iter().find(|i| i.0 == id) {
            None => None,
            Some((_, by, flag)) => {
                let tables = owner.tables(*by)?;
                let outside = owner.tables(root.id)?.len() - root.is_whole_table as usize;
                let strides = tables[outside..].iter().map(|t| t.1).collect();
                Some(Indicator { offset: (owner.layout(*by, node)?.offset - start) as usize, strides, flag: flag.clone() })
            }
        };
        let boolean = phrases.booleans.iter().find(|b| b.0 == id).map(|b| b.1.clone());
        let null = phrases.nulls.iter().find(|b| b.0 == id).map(|b| b.1.clone());
        let is_named = phrases.ignored_nulls.contains(&id);
        if is_named && (null.is_some() || indicator.is_some()) {
            return error(node, format!("{} cannot have IGNORING and another phrase for null", root.name(id)));
        }
        if null.is_some() && indicator.is_some() {
            return error(node, format!("not supported: {} with both CONVERTING and INDICATING for null", root.name(id)));
        }
        Ok(Some(Element {
            name,
            is_exact,
            offset: (layout.offset - start) as usize,
            size: layout.size as usize,
            is_alphabetic: item.picture.as_ref().is_some_and(|p| p.category == Category::Alphabetic) && items.is_none(),
            kind: Rc::new(kind),
            occurs,
            items,
            role,
            is_suppressed,
            unless,
            boolean,
            null,
            indicator,
            ignores_null: phrases.ignores_all || is_named,
        }))
    }

    /// Whether SUPPRESS is for an item, and for which values. `about`: whether it is a
    /// group, a number, and what it is in XML.
    fn suppressed(&self, root: &Root, id: ItemId, phrases: &Phrases, about: (bool, bool, Role)) -> Result<(bool, Vec<Figurative>)> {
        let (is_group, is_numeric, role) = about;
        let is_gnucobol = self.rules.is_exact();
        let fits = |s: &&Suppression| s.is_numeric.is_none_or(|n| n == is_numeric) && s.role.is_none_or(|r| r == role);
        let all: Vec<&Suppression> = phrases.suppressions.iter().filter(|s| s.item == Some(id) || s.item.is_none() && !is_group && fits(s)).collect();
        let explicit: Vec<_> = all.iter().filter(|s| s.item.is_some()).collect();
        if is_gnucobol {
            let is_always = explicit.iter().any(|s| s.when.is_empty());
            // The first one counts, but one for the item before those for many.
            let first = explicit.first().copied().or(all.first());
            return Ok((is_always, if is_always { Vec::new() } else { first.map_or(Vec::new(), |s| s.when.clone()) }));
        }
        let is_index = root.owner.program.items[id].usage == Usage::Index;
        if let Some(s) = all.iter().find(|s| s.item.is_none() && s.is_numeric.is_some() && is_index) {
            return error(&s.node, format!("not supported: this for {}, as it is not known whether an index counts as numeric", root.name(id)));
        }
        if root.verb == Verb::JsonGenerate && !explicit.is_empty() && all.len() > 1 && all.iter().any(|s| !s.when.is_empty()) {
            return error(&explicit[0].node, format!("not supported: {} in SUPPRESS more than once, as it is not known which one counts", root.name(id)));
        }
        if let Some(last) = explicit.last() {
            return Ok((last.when.is_empty(), last.when.clone()));
        }
        Ok((false, all.iter().flat_map(|s| &s.when).filter(|f| root.can_be(id, f)).cloned().collect()))
    }

    fn kind_for_markup(&self, root: &Root, id: ItemId) -> Result<Kind> {
        let owner = root.owner;
        let item = &owner.program.items[id];
        let no = |why: &str| error(&item.node, format!("not supported: {} in XML or JSON, {why}", root.name(id)));
        if root.verb == Verb::JsonParse && item.usage == Usage::Index {
            return error(&item.node, format!("{} is an index, which cannot be in what JSON PARSE changes", root.name(id)));
        }
        let kind = owner.kind_of(id)?;
        match &kind {
            Kind::Floating(_) if self.rules.is_exact() => return no("as cobc 3.2 cannot write COMP-1 and COMP-2"),
            _ => {}
        }
        Ok(kind)
    }
}

impl Root<'_, '_> {
    fn name(&self, id: ItemId) -> String {
        self.owner.program.items[id].name.clone().unwrap_or_else(|| "FILLER".into())
    }

    /// Whether the statements pass over an item.
    fn is_ignored(&self, id: ItemId) -> bool {
        let item = &self.owner.program.items[id];
        // GnuCOBOL also passes over groups without a name, with all which is in them.
        let is_unnamed = item.name.is_none() && (!item.is_group() || self.owner.rules.is_exact());
        is_unnamed || item.redefines.is_some() || item.renames.is_some()
    }

    /// Whether SUPPRESS can compare an item with a figurative constant, for IBM: with
    /// others than ZERO only if it consists of characters.
    fn can_be(&self, id: ItemId, f: &Figurative) -> bool {
        let item = &self.owner.program.items[id];
        let is_integer = item.picture.as_ref().is_none_or(|p| p.category != Category::Numeric || p.scale <= 0);
        *f == Figurative::Zero || item.usage == Usage::Display && is_integer
    }
}

fn has_decimals(e: &Element) -> bool {
    let has_point = |k: &Kind| match k {
        Kind::Number(n) => n.scale > 0,
        Kind::Floating(_) => true,
        _ => false,
    };
    has_point(&e.kind) || e.items.iter().flatten().any(has_decimals)
}

/// Whether there is an item in it which is not a group.
fn has_item(e: &Element) -> bool {
    e.items.as_ref().is_none_or(|i| i.iter().any(has_item))
}

fn has_attribute_with_when(p: &Phrases) -> bool {
    p.roles.iter().any(|r| r.1 != Role::Element) && p.suppressions.iter().any(|s| !s.when.is_empty())
}

/// The most bytes one of the documents of XML PARSE in a program has.
fn longest_document(model: &sem::Model, p: &sem::Program) -> usize {
    let mut statements = Vec::new();
    all_named(&p.node, "xmlParseStatement", &mut statements);
    let sizes = statements.iter().filter_map(|s| s.child_named("identifier")).flat_map(|i| {
        let mut names = Vec::new();
        all_named(&i, "dataName", &mut names);
        names
    });
    let size = |n: Rc<Tree>| {
        let reference = p.references.iter().find(|r| Rc::ptr_eq(&r.node, &n))?;
        match reference.outcome {
            Outcome::Resolved(Target { program, definition: Definition::Item(i) }) => model.programs[program].items[i].layout.map(|l| l.total() as usize),
            _ => None,
        }
    };
    sizes.filter_map(size).max().unwrap_or(0)
}
