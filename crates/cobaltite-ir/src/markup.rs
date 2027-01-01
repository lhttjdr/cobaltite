//! JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE, with their special registers.
//!
//! What IBM does is told in the Language Reference and the Programming Guide of
//! Enterprise COBOL 6.4. What GnuCOBOL does was found out with cobc 3.2, where the two
//! PARSE statements do nothing, so they are refused. Micro Focus has JSON, and XML with
//! `XMLPARSE"XMLSS"`, as IBM has them, with what its manuals tell otherwise or not at all
//! refused. Nothing is known of others.

use std::fmt;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::markup::{self as generic, AtNull};
use cobaltite_runtime::{Figurative, Kind, Number, Repr};
use cobaltite_semantics::{self as sem, Category, Definition, ItemId, Outcome, Target, Usage};

use crate::length::Length;
use crate::lower::Lowerer;
use crate::statements::Context;
use crate::syntax::{error, nodes, parts, position, text_of, unsupported, upper, Result};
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

impl generic::Parts for crate::cics::InProgram {
    type Item = Place;
    type Text = Operand;
    type Table = Table;
}

/// JSON GENERATE and XML GENERATE.
pub type Generate = generic::Generate<crate::cics::InProgram>;
pub type XmlForm = generic::XmlForm<crate::cics::InProgram>;
pub type ParseJson = generic::ParseJson<crate::cics::InProgram>;
/// The items of XML PARSE.
pub type XmlItems = generic::ParseXml<crate::cics::InProgram>;
/// A group or item, and what its text looks like.
pub type Shape = generic::Shape<crate::cics::InProgram>;
/// An item of a [`Shape`]. Its place has the subscripts of the statement, and then one for
/// each table in the shape.
pub type Element = generic::Element<crate::cics::InProgram>;
pub type Indicator = generic::Indicator<crate::cics::InProgram>;
pub use generic::{Flag, Role};

/// XML PARSE: each event performs the processing procedure from `first` to `last`.
#[derive(Debug)]
pub struct ParseXml {
    pub items: XmlItems,
    pub first: BlockId,
    pub last: ProcedureId,
    /// Where the next event is looked for, and where the program goes on at the end.
    pub ask: BlockId,
    pub done: BlockId,
}

impl fmt::Display for Markup {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Markup::Generate(g) => {
                write!(f, "generate {} in {} from {}", if g.xml.is_some() { "XML" } else { "JSON" }, g.into, ShapeOf(&g.from))?;
                g.count.iter().try_for_each(|c| write!(f, " count {c}"))
            }
            Markup::ParseJson(p) => write!(f, "parse JSON in {} into {}", p.text, ShapeOf(&p.into)),
            Markup::StartXml(p) => write!(f, "parse XML in {}", p.items.from),
        }
    }
}

struct ShapeOf<'a>(&'a Shape);
struct ElementOf<'a>(&'a Element);

impl fmt::Display for ShapeOf<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} as {}", self.0.place, ElementOf(&self.0.element))
    }
}

impl fmt::Display for ElementOf<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let e = self.0;
        write!(f, "{}{}", if e.role == Role::Attribute { "@" } else { "" }, e.name)?;
        if let Some(t) = &e.occurs {
            write!(f, "[{}]", t.count)?;
        }
        if e.is_suppressed {
            write!(f, " suppressed")?;
        }
        if let Some(items) = &e.items {
            write!(f, " (")?;
            for (i, e) in items.iter().enumerate() {
                write!(f, "{}{}", if i > 0 { ", " } else { "" }, ElementOf(e))?;
            }
            write!(f, ")")?;
        }
        Ok(())
    }
}

/// What the program can only read.
const READ_ONLY: &[&str] = &[
    "XML-EVENT", "XML-TEXT", "XML-NAMESPACE", "XML-NAMESPACE-PREFIX", "XML-NTEXT", "XML-NNAMESPACE", "XML-NNAMESPACE-PREFIX", "XML-INFORMATION",
    "JSON-STATUS",
];

pub(crate) type Registers = Vec<(&'static str, Place)>;

/// Who reads JSON-STATUS in a source unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum StatusReaders {
    #[default]
    None,
    /// Only the outermost program, whose storage it is.
    Outermost,
    /// Also a program in it.
    Contained,
}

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
    has_national_name: bool,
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
    /// [MF] The last subscript is ALL.
    is_all: bool,
    /// The others.
    subscripts: Vec<Rc<Tree>>,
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
        let is_micro_focus = self.markup_of_micro_focus();
        if self.program.parent.is_some() || !self.knows("run.arithmetic") || !self.knows("run.json-and-xml") || !(self.rules.markup_is_gnucobol || self.rules.is_limited() || is_micro_focus) {
            return Vec::new();
        }
        let inside: Vec<&sem::Program> = model.programs.iter().enumerate().filter(|(i, p)| is_in(*i) && uses(p)).map(|x| x.1).collect();
        if inside.is_empty() {
            return Vec::new();
        }
        let reads_status = |p: &sem::Program| p.references.iter().any(|r| r.name == "JSON-STATUS" && r.outcome == Outcome::BuiltIn);
        self.status_readers = match () {
            _ if inside.iter().any(|p| p.parent.is_some() && reads_status(p)) => StatusReaders::Contained,
            _ if inside.iter().any(|p| reads_status(p)) => StatusReaders::Outermost,
            _ => StatusReaders::None,
        };
        if self.rules.markup_is_gnucobol && model.programs.iter().any(|p| p.parent == Some(id)) {
            self.fail(error::<()>(&self.program.node, "not supported: the special registers of XML and JSON in a program with others in it, for GnuCOBOL").unwrap_err());
        }
        let number = match self.rules.markup_is_gnucobol {
            true => crate::rules::return_code(&self.rules, self.program.settings.return_code_comp5),
            false => Number { repr: if self.rules.cuts_binaries { Repr::Binary } else { Repr::WholeBinary }, ..Number::counter(9) },
        };
        // S9(9) BINARY and COMP for Micro Focus too (HRLHLHCLANU020).
        for name in ["JSON-CODE", "JSON-STATUS", "XML-CODE", "XML-INFORMATION"] {
            let place = Place { kind: Rc::new(Kind::Number(number)), ..self.counter(name, 9, crate::lower::Lifetime::Program) };
            self.registers.push((name, place));
        }
        let event = self.temporary("XML-EVENT", 30, crate::lower::Lifetime::Program);
        let spaces = (event.address, vec![b' '; event.size]);
        self.registers.push(("XML-EVENT", event));
        // Twice, as something can start in one segment and go on in the next one.
        let longest = inside.iter().map(|p| longest_document(model, p)).max().unwrap_or(0) * 2;
        let mut texts = vec![("XML-TEXT", usize::MAX, 1), ("XML-NAMESPACE", 32768, 1), ("XML-NAMESPACE-PREFIX", 4096, 1)];
        // Micro Focus has them too, but national items are refused for it, so only XML PARSE uses
        // them there.
        if self.rules.is_limited() || is_micro_focus {
            texts.extend([("XML-NTEXT", usize::MAX, 2), ("XML-NNAMESPACE", 32768, 2), ("XML-NNAMESPACE-PREFIX", 4096, 2)]);
        }
        for (name, most, width) in texts {
            let length = self.counter(name, 9, crate::lower::Lifetime::Program);
            let size = (longest * width).min(most);
            let count = Expression::Item(length);
            let cut = Some(Box::new(Cut { count, max: size as u64, min: 0, least: 0, is_point: false, stride: 1, is_inside: false, within: Vec::new() }));
            let kind = Rc::new(if width == 2 { Kind::National } else { Kind::Text });
            let place = Place { cut, kind, ..self.temporary(name, size, crate::lower::Lifetime::Program) };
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
        self.needs("run.arithmetic", s)?;
        self.needs("run.json-and-xml", s)?;
        let verb = if upper(s).starts_with("JSON") { "JSON" } else { "XML" };
        let verb = format!("{verb} {}", if is_parse { "PARSE" } else { "GENERATE" });
        match () {
            _ if self.rules.markup_is_gnucobol && !is_parse => Ok(()),
            _ if self.rules.markup_is_gnucobol => error(s, format!("not supported: {verb}, which cobc 3.2 does not execute")),
            _ if self.rules.is_limited() => Ok(()),
            // See "XML and JSON" in docs/dialects/compatibility/execution.md.
            _ if self.markup_of_micro_focus() => Ok(()),
            _ => error(s, format!("not supported: {verb}, as it is not known how it is executed")),
        }
    }

    pub fn generate_markup(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let is_micro_focus = self.markup_of_micro_focus();
        self.knows_markup(s, false)?;
        let is_xml = s.is_node_named("xmlGenerateStatement");
        let verb = if is_xml { Verb::XmlGenerate } else { Verb::JsonGenerate };
        let is_gnucobol = self.rules.markup_is_gnucobol;
        let (mut into, mut from, mut count) = (None, None, None);
        let (mut namespace, mut prefix) = (None, None);
        let (mut has_declaration, mut encoding) = (false, None);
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
                    ("codepage" | "jsonEncoding", _) => encoding = Some(n),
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
        // For XML it is only documentary there (HRLHLHPDFC0G).
        if is_micro_focus && is_xml {
            encoding = None;
            if has_declaration {
                return unsettled(s, decide("UXJ008", self), "XML-DECLARATION of Micro Focus for a receiver which is not national, as its manuals do not tell which encoding it declares");
            }
        }
        if let Some(n) = encoding.as_ref().filter(|_| is_micro_focus) {
            return error(n, "JSON GENERATE of Micro Focus has no ENCODING: its text is in UTF-8, or in UTF-16 for a national receiver");
        }
        let target = self.receiver_of_markup(&into)?;
        let is_unicode = self.is_unicode(encoding.as_ref(), &target)?;
        if has_declaration && !is_gnucobol && !is_unicode {
            return error(s, "not supported: XML-DECLARATION without ENCODING 1208, as it has the encoding of the compiler option CODEPAGE then");
        }
        let root = self.root(&from, verb)?;
        let phrases = self.phrases_for(s, &rest, &root)?;
        if is_gnucobol && has_attribute_with_when(&phrases) {
            // It goes on writing the same until the disk is full.
            return error(s, "not supported: SUPPRESS with WHEN and TYPE with ATTRIBUTE or CONTENT, for which cobc 3.2 does not come to an end");
        }
        self.check_names_in(&phrases, is_unicode, s)?;
        let suppresses = !phrases.suppressions.is_empty();
        if suppresses && !is_xml {
            self.needs("run.json-all-suppressed", s)?;
        }
        let shape = self.shape(&root, &from, phrases)?;
        if shape.is_omitted && shape.element.items.is_none() && is_gnucobol {
            return error(s, "not supported: OMITTED for an item which is not a group, for which cobc 3.2 fails");
        }
        if is_gnucobol && !has_item(&shape.element) {
            return error(s, format!("{} has nothing for this statement", shape.element.name));
        }
        let has_attributes = shape.element.items.iter().flatten().any(|e| e.role == Role::Attribute);
        if namespace.is_some() && has_attributes && !is_gnucobol {
            let point = if is_micro_focus { decide("UXJ017", self) } else { decide("UXJ009", self) };
            return unsettled(s, point, "NAMESPACE and attributes of the first element, as it is not known which of them is first");
        }
        if is_xml && !is_unicode && has_national(&shape.element) {
            return error(s, "this needs a national receiver or ENCODING 1208, as there are national items");
        }
        if let Some(why) = refused_by_micro_focus(&shape.element).filter(|_| is_micro_focus) {
            return unsettled(s, decide("UXJ016", self), why);
        }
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
        let text = |l: &Self, n: Option<Rc<Tree>>, is_prefix| n.map(|n| l.name_of_namespace(&n, is_prefix, is_unicode)).transpose();
        // For Micro Focus DPC-IN-DATA tells whether DECIMAL-POINT IS COMMA counts for XML, for JSON, or
        // for both (GUID-CBAA6E54 of Visual COBOL 11.0). Enterprise COBOL writes a period in JSON
        // "regardless of" the clause (Language Reference of 6.4), and so does GnuCOBOL here.
        let settings = &self.program.settings;
        let counts = match (is_xml, is_micro_focus) {
            (true, true) => settings.comma_in_xml,
            (false, true) => settings.comma_in_json,
            (is_xml, false) => is_xml,
        };
        let point = if counts && self.program.pictures.decimal_point_is_comma { ',' } else { '.' };
        let xml = match is_xml {
            true => {
                if point == ',' && !is_gnucobol && !is_micro_focus && has_decimals(&shape.element) {
                    return unsettled(s, decide("UXJ010", self), "numbers with decimals in XML with DECIMAL-POINT IS COMMA, as it is not known how they are written");
                }
                Some(XmlForm { has_declaration, namespace: text(self, namespace, false)?, prefix: text(self, prefix, true)?, suppresses })
            }
            false => None,
        };
        let code = self.needed_register(if is_xml { "XML-CODE" } else { "JSON-CODE" }, s)?;
        self.add(Operation::Markup(Box::new(Markup::Generate(Generate { xml, into: target, count, code, from: shape, point, micro_focus: is_micro_focus, all_suppressed_is_null: self.rules.all_suppressed_is_null, unsettled: run_time_points(self) }))), s);
        self.markup_phrases(s, context)
    }

    pub fn parse_json(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let is_micro_focus = self.markup_of_micro_focus();
        self.knows_markup(s, true)?;
        let (mut text, mut into, mut encoding, mut detail) = (None, None, None, None);
        let mut word = String::new();
        let mut rest = Vec::new();
        for p in parts(s) {
            match p {
                Part::Word(w) if w == "DETAIL" && is_micro_focus => {
                    let is_written = self.decide("UXJ030", "").is_ok();
                    detail = Some(generic::Detail { line: position(s).line.max(0) as usize, is_written });
                }
                Part::Word(w) if w == "DETAIL" => return error(s, "not supported: WITH DETAIL, which issues messages of the runtime of IBM"),
                // Micro Focus counts it (Appendix E of JSON PARSE).
                Part::Word(w) if w == "SUPPRESS" && self.uses("JSON-STATUS") && !is_micro_focus => {
                    return unsettled(s, decide("UXJ011", self), "SUPPRESS and JSON-STATUS, as it is not known whether what is suppressed counts for that");
                }
                Part::Word(w) if !matches!(w.as_str(), "WITH" | "OF" | "ALSO") => word = w,
                Part::Word(_) => {}
                Part::Node(n) => match (n.name().unwrap_or_default(), word.as_str()) {
                    ("onException" | "notOnException" | "end", _) => {}
                    ("jsonEncoding", _) => encoding = Some(n),
                    ("identifier", "PARSE") => text = Some(n),
                    ("identifier", "INTO") => into = Some(n),
                    _ => rest.push(n),
                },
            }
        }
        let (Some(text), Some(into)) = (text, into) else { return unsupported(s) };
        if let Some(n) = encoding.as_ref().filter(|_| is_micro_focus) {
            return error(n, "JSON PARSE of Micro Focus has no ENCODING: its text is in UTF-8");
        }
        let text = self.document(&text)?;
        let is_unicode = self.is_unicode(encoding.as_ref(), &text)?;
        let root = self.root(&into, Verb::JsonParse)?;
        let phrases = self.phrases_for(s, &rest, &root)?;
        self.check_names_in(&phrases, is_unicode, s)?;
        let shape = self.shape(&root, &into, phrases)?;
        if shape.is_omitted && shape.element.items.is_none() && shape.element.occurs.is_none() {
            return error(&into, "OMITTED is only for groups and tables here");
        }
        let (code, status) = (self.needed_register("JSON-CODE", s)?, self.needed_register("JSON-STATUS", s)?);
        let indicating = self.indicating_by_policy(&shape.element, detail.is_some());
        self.add(Operation::Markup(Box::new(Markup::ParseJson(ParseJson { text, into: shape, code, status, micro_focus: is_micro_focus, encoding: self.encoding_of_json(), detail, indicating, unsettled: run_time_points(self) }))), s);
        self.markup_phrases(s, context)
    }

    /// The encoding in which JSON PARSE of Micro Focus puts characters other than ASCII into an alphanumeric item: that of
    /// the source, if the policy accepts the point UXJ029. `None` refuses them.
    /// With CHARSET"EBCDIC" no statement for JSON is executed (`ebcdic::refused`).
    fn encoding_of_json(&self) -> Option<String> {
        let accepted = self.markup_of_micro_focus() && self.decide("UXJ029", "").is_ok();
        accepted.then(|| self.source_encoding().unwrap_or_else(|| "UTF-8".into()))
    }

    /// What the policy says about JSON PARSE with INDICATING. The points are asked for, with their warnings, only where
    /// there is an indicator.
    fn indicating_by_policy(&self, element: &Element, has_detail: bool) -> generic::Indicating {
        fn has(e: &Element, what: fn(&Element) -> bool) -> bool {
            what(e) || e.items.iter().flatten().any(|i| has(i, what))
        }
        fn has_indicator(e: &Element) -> bool {
            has(e, |e| !e.indicators.is_empty())
        }
        let accepts = |mf: &str, ibm: &str| self.decide(if self.markup_of_micro_focus() { mf } else { ibm }, "").is_ok();
        let has_table = has(element, |e| e.occurs.is_some() && has_indicator(e));
        let readers = self.outwards().last().map_or(StatusReaders::None, |l| l.status_readers);
        let at_null = match readers {
            _ if !has_indicator(element) => AtNull::Unread,
            StatusReaders::None if !has_detail => AtNull::Unread,
            _ if accepts("UXJ032", "UXJ033") => AtNull::Counted,
            StatusReaders::Outermost if !has_detail && self.program.parent.is_none() => AtNull::AtUse,
            _ => AtNull::AtOnce,
        };
        generic::Indicating {
            at_null,
            fills_missing: has_table && accepts("UXJ034", "UXJ035"),
            passes_names: has(element, |e| !e.indicator_names.is_empty()) && accepts("UXJ041", "UXJ042"),
        }
    }

    pub fn parse_xml(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let is_micro_focus = self.markup_of_micro_focus();
        self.knows_markup(s, true)?;
        if self.debugging.is_some() {
            return error(s, "not supported: XML PARSE in a program with USE FOR DEBUGGING");
        }
        let (mut from, mut encoding, mut returns_national) = (None, None, false);
        for p in parts(s) {
            match p {
                Part::Word(w) if w == "VALIDATING" => return error(s, "not supported: VALIDATING in XML PARSE"),
                Part::Word(w) if w == "RETURNING" => returns_national = true,
                Part::Word(_) => {}
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "identifier" => from = Some(n),
                    "codepage" => encoding = Some(n),
                    "procedureName" | "onException" | "notOnException" | "end" => {}
                    _ => return unsupported(&n),
                },
            }
        }
        if let Some(n) = from.as_ref().filter(|n| self.any_place(n, Length::Sent).is_ok_and(|p| self.is_unbounded_group(&p))) {
            return error(n, format!("not supported: XML PARSE of {}, which has OCCURS UNBOUNDED, as the room for XML-TEXT follows from its maximum length", upper(n)));
        }
        let names = s.children_named("procedureName");
        let (Some(from), Some(first), Some(last)) = (from, names.first(), names.last()) else { return unsupported(s) };
        let (first, last) = (self.procedure(first)?, self.procedure(last)?);
        if self.declarative_of(Some(first)).or(self.declarative_of(Some(last))).is_some() {
            return error(s, "not supported: a section of the DECLARATIVES here");
        }
        let from = self.document(&from)?;
        let is_unicode = self.is_unicode(encoding.as_ref(), &from)?;
        if returns_national && is_micro_focus {
            return error(s, "not supported: RETURNING NATIONAL, as national items are refused for Micro Focus");
        }
        if from.kind.is_national() && returns_national {
            return error(s, "not supported: RETURNING NATIONAL for a document which is national anyway");
        }
        returns_national |= from.kind.is_national();
        let register = |name| self.needed_register(name, s);
        let text = |name| {
            let place = register(name)?;
            match place.cut.as_ref().map(|c| &c.count) {
                Some(Expression::Item(length)) => Ok((Place { cut: None, ..place.clone() }, length.clone())),
                _ => unreachable!("its length varies"),
            }
        };
        let texts = [text("XML-TEXT")?, text("XML-NAMESPACE")?, text("XML-NAMESPACE-PREFIX")?];
        let wide = [text("XML-NTEXT")?, text("XML-NNAMESPACE")?, text("XML-NNAMESPACE-PREFIX")?];
        let (texts, others) = if returns_national { (wide, texts) } else { (texts, wide) };
        let empty = others.map(|o| o.1);
        let (code, event, information) = (register("XML-CODE")?, register("XML-EVENT")?, register("XML-INFORMATION")?);
        let (ask, done) = (self.block(), self.block());
        let parse = Rc::new(ParseXml { items: XmlItems { from, is_unicode, code, event, information, texts, empty, micro_focus: is_micro_focus, unsettled: run_time_points(self) }, first: self.starts[first], last, ask, done });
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

    /// Whether a text is national, or has an ENCODING with UTF-8. There cannot be a code page
    /// of the mainframe.
    fn is_unicode(&self, encoding: Option<&Rc<Tree>>, place: &Place) -> Result<bool> {
        let is_national = place.kind.is_national();
        let Some(node) = encoding else { return Ok(is_national) };
        let text = upper(node);
        let number = text.split_whitespace().last().unwrap_or_default();
        match number {
            "1200" if is_national => Ok(true),
            _ if is_national => error(node, format!("the encoding {text}, which has to be 1200 for {}", place.name)),
            "1208" => Ok(true),
            _ => error(node, format!("not supported: the encoding {text}; only 1208 is, which is UTF-8")),
        }
    }

    /// National literals as names need a text in Unicode.
    fn check_names_in(&self, phrases: &Phrases, is_unicode: bool, s: &Tree) -> Result<()> {
        match phrases.has_national_name && !is_unicode {
            true => error(s, "national literals in NAME need a national text or ENCODING 1208"),
            false => Ok(()),
        }
    }

    fn name_of_namespace(&self, node: &Rc<Tree>, is_prefix: bool, is_unicode: bool) -> Result<Operand> {
        let is_text = |l: &Self, p: &Place| p.item.is_some_and(|i| !l.owner(p).program.items[i].is_group()) && l.has_characters(p);
        let operand = if node.is_node_named("alphanumericLiteral") { self.literal(node)? } else { self.operand(node)? };
        match operand {
            Operand::Text(t) => {
                // cobc does not translate it if it is not valid.
                let is_valid = match is_prefix {
                    _ if !self.rules.markup_is_gnucobol => Some(true),
                    true => cobaltite_runtime::xml::is_local_name(&t),
                    false => cobaltite_runtime::xml::is_namespace(&t),
                };
                match is_valid {
                    Some(true) => Ok(Operand::Text(t)),
                    Some(false) => error(node, format!("{} is not valid here", text_of(node))),
                    None => unsupported(node),
                }
            }
            o if o.is_national() && !is_unicode => error(node, format!("{} needs a national receiver or ENCODING 1208", upper(node))),
            Operand::National(t) => Ok(Operand::National(t)),
            Operand::Item(p) if is_text(self, &p) => Ok(Operand::Item(p)),
            _ => error(node, format!("{} has to be alphanumeric or national", upper(node))),
        }
    }

    /// Whether an item is alphanumeric or national, or a group.
    fn has_characters(&self, place: &Place) -> bool {
        let item = place.item.map(|i| &self.owner(place).program.items[i]);
        let is_text = |i: &sem::DataItem| i.is_group() || i.renames.is_none() && is_text_item(i);
        item.is_some_and(is_text) && matches!(&*place.kind, Kind::Text | Kind::National)
    }

    /// The text for PARSE.
    fn document(&self, node: &Rc<Tree>) -> Result<Place> {
        let place = self.place(node, Length::Sent)?;
        if !self.has_characters(&place) {
            return error(node, format!("not supported: {} here, as it is neither an alphanumeric or national item nor a group", place.name));
        }
        Ok(place)
    }

    /// Where GENERATE writes.
    fn receiver_of_markup(&self, node: &Rc<Tree>) -> Result<Place> {
        let place = self.changed(node)?;
        let is_changed = !place.subscripts.is_empty() || place.part.is_some();
        if !self.has_characters(&place) || is_changed && self.rules.markup_is_gnucobol {
            return error(node, format!("{} has to be an alphanumeric or national item or a group here", upper(node)));
        }
        Ok(place)
    }

    // -- shapes --------------------------------------------------------------

    fn root<'l>(&'l self, node: &Rc<Tree>, verb: Verb) -> Result<Root<'l, 'a>> {
        let is_micro_focus = self.markup_of_micro_focus();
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
        if verb == Verb::JsonParse && owner.program.is_unbounded(id) {
            return error(node, format!("{} cannot be in JSON PARSE, as it has OCCURS UNBOUNDED (GUID-B0078DBA; Enterprise COBOL 6.5 Language Reference, p. 394)", upper(node)));
        }
        let tables = owner.tables(id)?;
        if !tables.is_empty() && self.rules.markup_is_gnucobol {
            return error(node, format!("not supported: {} here, as cobc 3.2 does not take tables into account", upper(node)));
        }
        // An example of IBM for JSON PARSE has a number, and XML can have any item.
        if !item.is_group() && verb == Verb::JsonGenerate && !self.rules.markup_is_gnucobol && !is_text_item(item) && !is_micro_focus {
            return error(node, format!("{} has to be alphanumeric, national or a group", upper(node)));
        }
        // [MF] "Only the last subscript can be omitted or replaced with ALL" (c5hUvFM3~REdTprn24lLIg, rO5PKRtYxXpyRfrc_2cbqw of
        // Visual COBOL 11.0); as an extension, so not with DIALECT"ENTCOBOL" (ap9ZLBEBQgJvQ8RYDXbucA).
        let is_extended = is_micro_focus && verb != Verb::XmlGenerate && self.program.settings.mf_dialect != "ENTCOBOL";
        let mut subscripts = name.subscripts.clone();
        let is_all = is_extended && subscripts.last().is_some_and(crate::operands::is_all);
        if is_all {
            subscripts.pop();
            if item.occurs.is_none() || subscripts.len() + 1 != tables.len() {
                return error(node, format!("{}, as the subscript ALL is for the occurrences of a table itself, after the subscripts of those around it", upper(node)));
            }
        }
        let is_whole_table = item.occurs.is_some() && subscripts.len() + 1 == tables.len();
        if is_whole_table && verb == Verb::XmlGenerate {
            return error(node, format!("{} needs a subscript here", upper(node)));
        }
        Ok(Root { owner, up, id, verb, is_whole_table, is_all, subscripts })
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
        let is_gnucobol = self.rules.markup_is_gnucobol;
        let mut had_every = false;
        for n in rest {
            let items = n.children_named("identifier");
            match n.name().unwrap_or_default() {
                "naming" => {
                    let [item] = &items[..] else { return unsupported(n) };
                    let id = self.item_in(root, item)?;
                    match n.child_named("literal") {
                        Some(literal) => {
                            let (name, is_national) = self.name_by_literal(&literal, root.verb)?;
                            out.has_national_name |= is_national;
                            out.names.push((id, name));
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
        self.check_indicators(s, root, &out)?;
        if is_gnucobol && !out.roles.is_empty() && out.suppressions.iter().any(|s| s.role == Some(Role::Attribute)) {
            return error(s, "not supported: EVERY ATTRIBUTE and TYPE, which has no effect in cobc 3.2");
        }
        Ok(out)
    }

    /// What no page tells about INDICATING and the other phrases together.
    fn check_indicators(&self, s: &Rc<Tree>, root: &Root, phrases: &Phrases) -> Result<()> {
        let is_micro_focus = self.markup_of_micro_focus();
        let named = || if is_micro_focus { decide("UXJ039", self) } else { decide("UXJ040", self) };
        let told = || if is_micro_focus { decide("UXJ036", self) } else { decide("UXJ037", self) };
        for (at, (id, by, flag)) in phrases.indicators.iter().enumerate() {
            let is_told = |i: &ItemId| i == by;
            if phrases.names.iter().any(|n| is_told(&n.0)) || phrases.suppressions.iter().filter_map(|s| s.item.as_ref()).any(is_told) {
                let code = if is_micro_focus { "UXJ039" } else { "UXJ040" };
                self.decide(code, "").or_else(|_| {
                    unsettled(s, named(), format!("NAME or SUPPRESS of {}, which tells whether {} is null", root.name(*by), root.name(*id)))
                })?;
            }
            if root.verb != Verb::JsonParse {
                continue;
            }
            if let Some(other) = phrases.indicators[..at].iter().find(|o| o.1 == *by && (o.0 != *id || o.2 != *flag)) {
                return unsettled(s, told(), format!("{} as what tells whether {} is null, and also for {}", root.name(*by), root.name(*id), root.name(other.0)));
            }
            let suppressed = phrases.suppressions.iter().filter_map(|s| s.item).find(|&i| root.owner.is_below(*id, i));
            if let Some(i) = suppressed {
                return unsettled(s, told(), format!("SUPPRESS of {} and INDICATING of {}", root.name(i), root.name(*id)));
            }
        }
        for (at, (id, value)) in phrases.nulls.iter().enumerate().filter(|_| root.verb == Verb::JsonParse) {
            if phrases.nulls[..at].iter().any(|o| o.0 == *id && o.1 != *value) {
                return unsettled(s, told(), format!("CONVERTING {} from NULL with two values", root.name(*id)));
            }
        }
        Ok(())
    }

    fn item_below(&self, root: &Root, node: &Rc<Tree>) -> Result<ItemId> {
        let id = self.item_in(root, node)?;
        if id == root.id {
            return error(node, format!("{} is all there is", upper(node)));
        }
        Ok(id)
    }

    /// Also whether the literal is national.
    fn name_by_literal(&self, node: &Rc<Tree>, verb: Verb) -> Result<(String, bool)> {
        let (text, is_national) = match self.literal(node)? {
            Operand::Text(text) => (text, false),
            Operand::National(text) => match cobaltite_runtime::characters_of_national(&text) {
                Ok(text) => (text, true),
                Err(_) => return unsupported(node),
            },
            _ => return error(node, "a name has to be in quotes"),
        };
        let Ok(name) = String::from_utf8(text) else { return unsupported(node) };
        if self.markup_of_micro_focus() && !name.is_ascii() {
            return unsettled(node, decide("UXJ022", self), "a name with characters other than ASCII, as the code page of programs of Micro Focus is not known");
        }
        if verb == Verb::XmlGenerate || self.rules.markup_is_gnucobol {
            match cobaltite_runtime::xml::is_local_name(name.as_bytes()) {
                Some(true) => {}
                Some(false) => return error(node, format!("{name} is not a valid name here")),
                None => return error(node, "not supported: a name with characters other than ASCII"),
            }
        }
        Ok((name, is_national))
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
                    "CONTENT" if self.rules.markup_is_gnucobol => return error(n, "not supported: EVERY with CONTENT for GnuCOBOL"),
                    "CONTENT" => out.role = Some(Role::Content),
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
            if !self.rules.markup_is_gnucobol && out.when.iter().any(|f| !root.can_be(id, f)) {
                return error(n, format!("{} cannot be compared with this", root.name(id)));
            }
        }
        if self.rules.markup_is_gnucobol && root.verb == Verb::JsonGenerate && !out.when.is_empty() {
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
            // Subscripts are allowed, as a reference to the condition-names of an item in a table "also requires the same combination of
            // subscripting" (IBM Enterprise COBOL 6.4 Language Reference, p. 71); the phrase is for each occurrence all the same.
            if self.name(node)?.modifier.is_some() {
                return error(node, format!("{} is a condition-name, which cannot have reference modification", upper(node)));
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
                // JSON GENERATE compares it, JSON PARSE moves it: by the rules of comparisons and of MOVE (c5hUvFM3~REdTprn24lLIg,
                // rO5PKRtYxXpyRfrc_2cbqw of Visual COBOL 11.0; p. 378 and 390 of the Language Reference of 6.4).
                let is_alphabetic = root.owner.program.items[id].picture.as_ref().is_some_and(|p| p.category == Category::Alphabetic);
                match root.verb {
                    Verb::JsonParse if is_alphabetic && value == Figurative::Zero => {
                        return error(n, format!("{} is alphabetic, which cannot receive ZERO", root.name(id)));
                    }
                    Verb::JsonParse => crate::statements::check_move(&Operand::Figurative(value.clone()), &root.name(id), &root.owner.kind_of(id)?, n)?,
                    _ if !root.can_be(id, &value) => return error(n, format!("{} cannot be compared with this", root.name(id))),
                    _ => {}
                }
            }
            if !out.nulls.contains(&(id, value.clone())) {
                out.nulls.push((id, value));
            }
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
            Some((last, values)) if word_in(n, "IN") => (values, Some(self.indicator_in(root, last)?)),
            _ => (values, None),
        };
        let (flag, of) = self.flag(root, n, values)?;
        let Some(by) = named.or(of) else { return error(n, "literals here need IN with the item which has them") };
        self.check_indicator(root, by, n)?;
        let refused = |why: &str| error(n, format!("{} cannot tell whether {} is null: {why}", root.name(by), root.name(id)));
        if by == id {
            return refused("it is the same item");
        }
        // "Within the same dimension" (p. 387 of the Language Reference of 6.4; rO5PKRtYxXpyRfrc_2cbqw).
        let (own, others) = (root.owner.tables(by)?, root.owner.tables(id)?);
        if own.len() != others.len() || own.iter().zip(&others).any(|(a, b)| a.2 < b.2) {
            return refused("it is not in as many tables, with as many occurrences");
        }
        self.one_character(root, by, n)?;
        if !out.indicators.contains(&(id, by, flag.clone())) {
            out.indicators.push((id, by, flag));
        }
        Ok(())
    }

    /// The item which tells whether another one is null, by its name.
    fn indicator_in(&self, root: &Root, node: &Rc<Tree>) -> Result<ItemId> {
        let name = self.name(node)?;
        match self.resolved(&name.node)? {
            Some(Target { program, definition: Definition::Item(id) }) if program == root.owner.id && name.subscripts.is_empty() && name.modifier.is_none() => Ok(id),
            _ => error(node, format!("{} cannot tell whether an item of {} is null", upper(node), root.name(root.id))),
        }
    }

    /// For JSON GENERATE it has to be below the group, also with REDEFINES. JSON PARSE has this rule only for the item which
    /// it tells about (rO5PKRtYxXpyRfrc_2cbqw of Visual COBOL 11.0; p. 386 and 387 of the Language Reference of 6.4).
    fn check_indicator(&self, root: &Root, by: ItemId, node: &Tree) -> Result<()> {
        if root.owner.program.items[by].renames.is_some() {
            return error(node, format!("{} has the clause RENAMES", root.name(by)));
        }
        match root.verb == Verb::JsonParse || by != root.id && root.owner.is_below(by, root.id) {
            true => Ok(()),
            false => error(node, format!("{} is not an item of {}", root.name(by), root.name(root.id))),
        }
    }

    fn shape(&self, root: &Root, node: &Rc<Tree>, phrases: Phrases) -> Result<Shape> {
        let name = self.name(node)?;
        let subscripts = self.subscripts(&root.subscripts)?;
        if root.is_all && !phrases.omitted {
            return unsettled(node, decide("UXJ038", self), format!("{} without NAME OF {} IS OMITTED", upper(node), root.name(root.id)));
        }
        let place = match root.is_whole_table {
            true => root.owner.whole_table(root.id, &name.node, subscripts.clone())?.0,
            false => root.owner.place_by_items(root.id, &name.node, subscripts.clone())?,
        };
        let place = self.with_unset(self.seen(place, root.up));
        let mut names = Vec::new();
        let Some(element) = self.element(root, root.id, &phrases, &subscripts, &mut names)? else {
            return error(node, format!("{} has no items which count here", root.name(root.id)));
        };
        if self.rules.markup_is_gnucobol && element.items.as_ref().is_some_and(Vec::is_empty) {
            return error(node, format!("{} has no items which count here", root.name(root.id)));
        }
        let ambiguous = (1..names.len()).find(|&i| names[..i].contains(&names[i]));
        if let Some(i) = ambiguous.filter(|_| root.verb != Verb::XmlGenerate || self.rules.markup_is_gnucobol) {
            return error(node, format!("{} has more than one item {}", root.name(root.id), names[i]));
        }
        self.check_names(&element, root.verb, node)?;
        if !self.rules.markup_is_gnucobol && element.items.is_none() && phrases.suppressions.iter().any(|s| s.item.is_none()) {
            return error(node, "not supported: SUPPRESS for an item which is all there is");
        }
        Ok(Shape { place, element, is_omitted: phrases.omitted })
    }

    /// The names which are written have to be different as well.
    fn check_names(&self, e: &Element, verb: Verb, node: &Tree) -> Result<()> {
        let Some(items) = &e.items else { return Ok(()) };
        let is_same = |a: &Element, b: &Element| match verb {
            Verb::JsonParse if !(a.is_exact && b.is_exact) => a.name.eq_ignore_ascii_case(&b.name),
            Verb::XmlGenerate if self.rules.markup_is_gnucobol => a.name == b.name && a.role == Role::Attribute && b.role == Role::Attribute,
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
    fn element(&self, root: &Root, id: ItemId, phrases: &Phrases, subscripts: &[Expression], names: &mut Vec<String>) -> Result<Option<Element>> {
        let is_micro_focus = self.markup_of_micro_focus();
        let owner = root.owner;
        let item = &owner.program.items[id];
        let is_gnucobol = self.rules.markup_is_gnucobol;
        let node = &item.node;
        let is_root = id == root.id;
        // [MF] NOPRESERVECASE upper-cases the data names of XML GENERATE (HRCDRHCDIRC9), which does not name JSON GENERATE. It counts
        // for the data descriptions after it.
        let preserves_case = owner.program.settings_at(node).preserves_case;
        if root.verb == Verb::JsonGenerate && !preserves_case {
            return unsettled(node, decide("UXJ021", self), "JSON GENERATE with NOPRESERVECASE, as its page tells only that the names of XML GENERATE are then upper case (HRCDRHCDIRC9)");
        }
        let layout = owner.layout(id, node)?;
        if item.occurs.is_some() && is_gnucobol {
            return error(node, format!("not supported: {}, as cobc 3.2 does not take tables into account", root.name(id)));
        }
        names.extend(item.name.clone());
        let mut indicator_names = Vec::new();
        let items = match item.is_group() {
            false => None,
            true => {
                let mut items = Vec::new();
                for &c in &item.children {
                    let is_indicator = phrases.indicators.iter().any(|i| i.1 == c);
                    if is_indicator && !root.is_ignored(c) {
                        // As the names of the items in the text: without the # of Micro Focus.
                        let name = owner.program.items[c].name.clone();
                        indicator_names.extend(name.map(|n| n.strip_prefix('#').filter(|_| is_micro_focus).map(str::to_string).unwrap_or(n)));
                    }
                    if root.is_ignored(c) || is_indicator {
                        continue;
                    }
                    items.extend(self.element(root, c, phrases, subscripts, names)?);
                }
                if items.is_empty() && !is_gnucobol {
                    return Ok(None);
                }
                if item.name.is_none() {
                    let place = "a group without a name, as it is not known what it is here";
                    // GnuCOBOL passes over such groups (`is_ignored`).
                    return match (is_gnucobol, is_micro_focus) {
                        (true, _) => error(node, format!("not supported: {place}")),
                        (false, true) => unsettled(node, decide("UXJ018", self), place),
                        (false, false) => unsettled(node, decide("UXJ012", self), place),
                    };
                }
                Some(items)
            }
        };
        if items.is_none() {
            self.check_for_markup(root, id)?;
        }
        let place = self.place_of_element(root, id, subscripts)?;
        let written = item.name_node.as_ref().map_or_else(String::new, |n| text_of(n));
        // [MF] "If the data name is prefixed with a # character, the character is omitted from the processed result", and
        // JSON PARSE matches #pid to pid (c5hUvFM3~REdTprn24lLIg, Su1UnFQnEH6nn8hS27gU_Q, AseJ0ppO6JrB4gBS5rE5FA).
        let written = match written.strip_prefix('#') {
            Some(rest) if is_micro_focus => rest.to_string(),
            _ => written,
        };
        let named = phrases.names.iter().find(|n| n.0 == id).map(|n| n.1.clone());
        let is_exact = named.is_some();
        let starts_badly = written.starts_with(|c: char| c.is_ascii_digit()) || !is_gnucobol && is_xml_like(&written);
        if root.verb == Verb::XmlGenerate && named.is_none() && is_xml_like(&written) && is_micro_focus {
            // It only tells that a name which starts with a digit gets an underscore (HRLHLHPDFC0G).
            return unsettled(node, decide("UXJ013", self), format!("the name {written} in XML of Micro Focus, as its manuals do not tell what is done with names which start with xml"));
        }
        // [MF] NOPRESERVECASE: the data names are upper case, "as COBOL normally does" (HRCDRHCDIRC9); a name which
        // NAME OF gives is as it is written.
        let written = match preserves_case || named.is_some() {
            true => written,
            false => written.to_ascii_uppercase(),
        };
        let name = match named {
            Some(name) => name,
            None if root.verb == Verb::XmlGenerate && starts_badly => format!("_{written}"),
            None => written,
        };
        if !name.is_ascii() && !is_exact {
            return error(node, format!("not supported: the name {name}, which has characters other than ASCII"));
        }
        if root.verb == Verb::XmlGenerate && is_micro_focus && name.starts_with('#') {
            // ##a, without the first one. A name in XML has to be valid (literal-6 in Su1UnFQnEH6nn8hS27gU_Q).
            return error(node, format!("not supported: {} in XML, as {name} is not a valid name there", root.name(id)));
        }
        // cobc makes attributes only of the items directly in the record.
        let is_near = !is_gnucobol || item.parent == Some(root.id);
        let can_be_attribute = items.is_none() && !is_root && item.occurs.is_none() && is_near;
        let role = match phrases.roles.iter().find(|r| r.0 == id) {
            Some(r) => r.1,
            None if phrases.has_attributes && can_be_attribute => Role::Attribute,
            None => Role::Element,
        };
        if is_gnucobol && role == Role::Attribute && matches!(&*place.kind, Kind::Number(n) if !matches!(n.repr, Repr::Zoned(_))) {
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
                if let (Expression::Item(p), true) = (&count, is_micro_focus) {
                    // [MF] "Data-name-1 … must not follow an item that contains an OCCURS DEPENDING ON clause" (HRLHLHPDF40F
                    // of Enterprise Developer 2.1, general rule 3). Only in the group of the statement: elsewhere no statement
                    // checks it.
                    if p.item.is_some_and(|i| std::ptr::eq(self.owner(p), owner) && owner.is_below(i, root.id) && owner.follows_variable_table(i)) {
                        return error(node, format!("{} cannot have a number of occurrences, as it is after an OCCURS DEPENDING ON itself", p.name));
                    }
                }
                // [MF] "The value of the data item referenced by data-name-1 must fall within the range of integer-1 through
                // integer-2" (HRLHLHPDF40F of Enterprise Developer 2.1, general rule 4b). The tutorial on JSON GENERATE has
                // 0 for `1 to 5` and shows [] (abk1742952287635, cpb1742952288102 of Enterprise Developer 12.0).
                // One below that is the point URR060, as where the length of the group is needed.
                let (min, is_point) = match o.variable && is_micro_focus {
                    true => (self.rules.occurs_count.least(o.min.unwrap_or(0)), self.rules.occurs_count.below_is_point()),
                    false => (0, false),
                };
                Some(Table { count, least: 1, is_point, min, max: layout.occurrences, stride: layout.size as usize })
            }
            _ => None,
        };
        let is_numeric = matches!(&*place.kind, Kind::Number(_) | Kind::Floating(_) | Kind::ExternalFloat(_));
        let (is_suppressed, unless) = self.suppressed(root, id, phrases, (items.is_some(), is_numeric, role))?;
        let of_item = phrases.indicators.iter().filter(|i| i.0 == id);
        let indicators = of_item.map(|(_, by, flag)| Ok(Indicator { place: self.place_of_element(root, *by, subscripts)?, flag: flag.clone() })).collect::<Result<Vec<_>>>()?;
        let boolean = phrases.booleans.iter().find(|b| b.0 == id).map(|b| b.1.clone());
        let nulls: Vec<Figurative> = phrases.nulls.iter().filter(|b| b.0 == id).map(|b| b.1.clone()).collect();
        let is_named = phrases.ignored_nulls.contains(&id);
        // [MF] Not with CONVERTING at all (rO5PKRtYxXpyRfrc_2cbqw); of IBM only its form for null (p. 386).
        if is_named && (!nulls.is_empty() || !indicators.is_empty() || is_micro_focus && boolean.is_some()) {
            return error(node, format!("{} cannot have IGNORING and another phrase for its value", root.name(id)));
        }
        Ok(Some(Element {
            name,
            is_exact,
            place,
            is_alphabetic: item.picture.as_ref().is_some_and(|p| p.category == Category::Alphabetic) && items.is_none(),
            occurs,
            items,
            role,
            is_suppressed,
            unless,
            boolean,
            nulls,
            indicators,
            indicator_names,
            ignores_null: phrases.ignores_all || is_named,
        }))
    }

    /// Whether SUPPRESS is for an item, and for which values. `about`: whether it is a
    /// group, a number, and what it is in XML.
    fn suppressed(&self, root: &Root, id: ItemId, phrases: &Phrases, about: (bool, bool, Role)) -> Result<(bool, Vec<Figurative>)> {
        let is_micro_focus = self.markup_of_micro_focus();
        let (is_group, is_numeric, role) = about;
        let is_gnucobol = self.rules.markup_is_gnucobol;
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
            let point = if is_micro_focus { decide("UXJ019", self) } else { decide("UXJ014", self) };
            return unsettled(&s.node, point, format!("this for {}, as it is not known whether an index counts as numeric", root.name(id)));
        }
        if root.verb == Verb::JsonGenerate && !explicit.is_empty() && all.len() > 1 && all.iter().any(|s| !s.when.is_empty()) {
            let point = if is_micro_focus { decide("UXJ020", self) } else { decide("UXJ015", self) };
            return unsettled(&explicit[0].node, point, format!("{} in SUPPRESS more than once, as it is not known which one counts", root.name(id)));
        }
        if let Some(last) = explicit.last() {
            return Ok((last.when.is_empty(), last.when.clone()));
        }
        Ok((false, all.iter().flat_map(|s| &s.when).filter(|f| root.can_be(id, f)).cloned().collect()))
    }

    /// An item of the shape. `subscripts` are those of the statement.
    fn place_of_element(&self, root: &Root, id: ItemId, subscripts: &[Expression]) -> Result<Place> {
        let item = &root.owner.program.items[id];
        let mut subscripts = subscripts.to_vec();
        // The machine has its own values for these.
        subscripts.resize(root.owner.tables(id)?.len(), Expression::Number(Decimal::new(1, 0)));
        let name = item.name_node.as_ref().unwrap_or(&item.node);
        Ok(self.with_unset(self.seen(root.owner.place_by_items(id, name, subscripts)?, root.up)))
    }

    fn check_for_markup(&self, root: &Root, id: ItemId) -> Result<()> {
        let owner = root.owner;
        let item = &owner.program.items[id];
        let no = |why: &str| error(&item.node, format!("not supported: {} in XML or JSON, {why}", root.name(id)));
        if root.verb == Verb::JsonParse && item.usage == Usage::Index {
            return error(&item.node, format!("{} is an index, which cannot be in what JSON PARSE changes", root.name(id)));
        }
        match owner.kind_of(id)? {
            // [MF] An external floating-point item in JSON or XML GENERATE: slice 2 (HRLHLHPDFC0G defines the conversion).
            Kind::ExternalFloat(_) => {
                let verb = match root.verb {
                    Verb::JsonGenerate => "JSON GENERATE",
                    Verb::XmlGenerate => "XML GENERATE",
                    Verb::JsonParse => "JSON PARSE",
                };
                return error(&item.node, format!("not yet: {verb} with the external floating-point item {}: the page defines the conversion (HRLHLHPDFC0G)", root.name(id)));
            }
            Kind::Floating(_) if self.rules.markup_is_gnucobol => no("as cobc 3.2 cannot write COMP-1 and COMP-2"),
            Kind::Dbcs(..) => no("as the code page of DBCS characters is not known"),
            // As the Language Reference of IBM says. Those with REDEFINES are passed over before.
            Kind::Pointer(_) => error(&item.node, format!("{} is a pointer, which cannot be in XML or JSON", root.name(id))),
            _ => Ok(()),
        }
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
        let is_unnamed = item.name.is_none() && (!item.is_group() || self.owner.rules.markup_is_gnucobol);
        is_unnamed || item.redefines.is_some() || item.renames.is_some()
    }

    /// Whether SUPPRESS can compare an item with a figurative constant, for IBM: with
    /// others than ZERO only if it consists of characters.
    fn can_be(&self, id: ItemId, f: &Figurative) -> bool {
        let item = &self.owner.program.items[id];
        let is_integer = item.picture.as_ref().is_none_or(|p| p.category != Category::Numeric || p.scale <= 0);
        *f == Figurative::Zero || matches!(item.usage, Usage::Display | Usage::National) && is_integer
    }
}

// -- behaviour no manual settles ---------------------------------------------

/// The decision at the point `code` of the area `UXJ` (docs/unspecified-behaviour.md), under the policy
/// of the program, as the text of a refusal. Those with a value which the statements can take are asked for elsewhere too
/// (`Lowerer::encoding_of_json`, `Lowerer::parse_json`, `Lowerer::indicating_by_policy`, `Lowerer::check_indicators`), and every
/// level refuses the others; a value which a policy could choose is refused with its code ("The interpreter, Java and compiled programs" there).
fn decide(code: &str, l: &Lowerer) -> (String, String) {
    use cobaltite_rules::unspecified::{registry, Decision};
    let text = match registry().decide(code, &l.program.settings.rules.unspecified) {
        Decision::Refuse(r) => r.text,
        Decision::Accept { value, notice } => format!("{}; the statements for XML and JSON cannot do {value}", notice.text),
    };
    (code.to_string(), text)
}

/// Refuses a point decided by [`decide`] at `node`, with what the program does there.
fn unsettled<T>(node: &Tree, point: (String, String), place: impl fmt::Display) -> Result<T> {
    let code = point.0.clone();
    error(node, generic::Unsettled(vec![point]).refusal(&code, place))
}

/// The points which the statements can reach while they run (`cobaltite_description::markup`): they
/// are decided here, with the policy of the program, and go with the statement, so that the
/// interpreter and compiled programs refuse them with the same text.
fn run_time_points(l: &Lowerer) -> generic::Unsettled {
    generic::Unsettled(vec![
        decide("UXJ001", l),
        decide("UXJ002", l),
        decide("UXJ003", l),
        decide("UXJ004", l),
        decide("UXJ005", l),
        decide("UXJ006", l),
        decide("UXJ023", l),
        decide("UXJ024", l),
        decide("UXJ025", l),
        decide("UXJ027", l),
        decide("UXJ028", l),
        decide("UXJ029", l),
        decide("UXJ030", l),
        decide("UXJ032", l),
        decide("UXJ033", l),
        decide("UXJ034", l),
        decide("UXJ035", l),
        decide("UXJ041", l),
        decide("UXJ042", l),
    ])
}

fn has_decimals(e: &Element) -> bool {
    let has_point = |k: &Kind| match k {
        Kind::Number(n) => n.scale > 0,
        Kind::Floating(_) | Kind::ExternalFloat(_) => true,
        _ => false,
    };
    has_point(&e.place.kind) || e.items.iter().flatten().any(has_decimals)
}

/// Whether there is an item in it which is not a group.
fn has_item(e: &Element) -> bool {
    e.items.as_ref().is_none_or(|i| i.iter().any(has_item))
}

fn is_text_item(item: &sem::DataItem) -> bool {
    item.picture.as_ref().is_some_and(|p| matches!(p.category, Category::Alphanumeric | Category::National))
}

/// Why an item cannot be written by JSON or XML GENERATE of Micro Focus, if it cannot: Appendix C of
/// the statement gives COMP-2 the picture -9.9(17)E+99 and calls it invalid, and does not tell how
/// COMP-1 is rounded.
fn refused_by_micro_focus(e: &Element) -> Option<String> {
    let why = match &*e.place.kind {
        Kind::Floating(_) => Some("is floating point, for which the manuals of Micro Focus do not tell how it is rounded"),
        _ => None,
    };
    match why {
        Some(why) if !e.is_suppressed => Some(format!("{} here, as it {why}", e.name)),
        _ => e.items.iter().flatten().find_map(refused_by_micro_focus),
    }
}

/// Whether items of class national are written.
fn has_national(e: &Element) -> bool {
    let is_wide = matches!(&*e.place.kind, Kind::National | Kind::RightNational | Kind::NationalEdited(_));
    !e.is_suppressed && e.items.as_ref().map_or(is_wide, |i| i.iter().any(has_national))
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
            Outcome::Resolved(Target { program, definition: Definition::Item(i) }) => model.programs[program].greatest_length(i).map(|n| n as usize),
            _ => None,
        }
    };
    sizes.filter_map(size).max().unwrap_or(0)
}
