//! JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE.

use std::ops::Range;

use cobaltite_ir::{BlockId, Element, Flag, Generate, Markup, Operand, ParseJson, ParseXml, Place, Role, Shape, XmlForm};
use cobaltite_runtime::json::{quoted, Dialect, Json, JsonError};
use cobaltite_runtime::xml::{escaped, has_illegal, is_local_name, is_namespace, EventKind, Stop, Xml};
use cobaltite_runtime::{characters_of_national, class_test, national, Arithmetic, compare, move_to, Class, Decimal, Exact, Figurative, Kind, Repr, Source};

use crate::{not_a_number, Machine, Outcome, Performed, Problem, Result1};

/// A document which XML PARSE is at.
pub(crate) struct Reading {
    /// How many programs have called this one.
    depth: usize,
    ask: BlockId,
    xml: Xml,
    /// The last event which the program was told: what it is, and the code it had.
    told: Option<(EventKind, i128, bool)>,
}

/// What an item is in the text.
enum Node<'e> {
    Null,
    Boolean(bool),
    Number(String),
    /// Without spaces at the end, and as it is in the memory.
    Text(Vec<u8>, Vec<u8>),
    Object(Vec<(&'e Element, Node<'e>)>),
    Array(Vec<Node<'e>>),
}

/// The same, or why there is nothing.
enum Found<'e> {
    Node(Node<'e>),
    /// SUPPRESS without WHEN.
    Never,
    /// SUPPRESS with WHEN.
    NotNow,
    /// A group of which nothing is left.
    Nothing,
}

/// What is looked at to make a text.
struct Maker<'m, 'a> {
    machine: &'m Machine<'a>,
    xml: Option<&'m XmlForm>,
    dialect: Dialect,
    /// As if there was no SUPPRESS.
    has_all: bool,
}

fn unsupported<T>(text: impl std::fmt::Display) -> Result1<T> {
    Err(Problem::Text(format!("not supported: {text}")))
}

fn has(flag: &Flag, value: u8) -> bool {
    flag.yes.iter().any(|(low, high)| (*low..=*high).contains(&value))
}

impl<'e> Maker<'_, '_> {
    /// `numbers`: how many occurrences are before this one, for each table it is in.
    fn bytes(&self, e: &Element, numbers: &[usize]) -> Result1<&[u8]> {
        Ok(&self.machine.memory[self.machine.range_at(&e.place, numbers)?])
    }

    /// Whether an item has the value of a figurative constant.
    fn is(&self, e: &Element, numbers: &[usize], f: &Figurative) -> Result1<bool> {
        let bytes = self.bytes(e, numbers)?;
        if *f == Figurative::Zero {
            match &*e.place.kind {
                Kind::Number(n) => return Ok(n.get(bytes).map_err(|_| not_a_number(&e.name, bytes))?.is_zero()),
                Kind::Floating(x) => return Ok(x.get(bytes)?.order(&Decimal::new(0, 0).into()).is_eq()),
                _ => {}
            }
        }
        if self.dialect == Dialect::GnuCobol {
            return Ok(bytes == cobaltite_runtime::figurative_bytes(f, bytes.len()));
        }
        Ok(compare(Source::Item(&e.place.kind, bytes), Source::Figurative(f), self.machine.collation())?.is_eq())
    }

    /// All occurrences of an item. `numbers` are for the tables around it.
    fn found(&self, e: &'e Element, numbers: &mut Vec<usize>) -> Result1<Found<'e>> {
        let Some(table) = &e.occurs else { return self.one(e, numbers) };
        let count = self.machine.occurrences(&e.name, table)?;
        let mut all = Vec::new();
        let mut missing = 0;
        for i in 0..count {
            numbers.push(i);
            match self.one(e, numbers)? {
                Found::Node(n) => all.push(n),
                _ => missing += 1,
            }
            numbers.pop();
        }
        if missing > 0 && missing == count {
            return Ok(Found::Never);
        }
        if missing > 0 && self.xml.is_none() {
            return unsupported(format_args!("an occurrence of {} for which SUPPRESS leaves nothing, while there are others", e.name));
        }
        Ok(Found::Node(Node::Array(all)))
    }

    fn one(&self, e: &'e Element, numbers: &mut Vec<usize>) -> Result1<Found<'e>> {
        if !self.has_all {
            if e.is_suppressed {
                return Ok(Found::Never);
            }
            for f in &e.unless {
                if self.is(e, numbers, f)? {
                    return Ok(Found::NotNow);
                }
            }
        }
        if let Some(i) = &e.indicator {
            if has(&i.flag, self.machine.memory[self.machine.range_at(&i.place, numbers)?.start]) {
                return Ok(Found::Node(Node::Null));
            }
        }
        if let Some(f) = &e.null {
            if self.is(e, numbers, f)? {
                return Ok(Found::Node(Node::Null));
            }
        }
        if let Some(flag) = &e.boolean {
            return Ok(Found::Node(Node::Boolean(has(flag, self.bytes(e, numbers)?[0]))));
        }
        let Some(items) = &e.items else { return self.value(e, numbers).map(Found::Node) };
        let mut all = Vec::new();
        let (mut has_never, mut has_not_now, mut has_nothing) = (false, false, false);
        for i in items {
            match self.found(i, numbers)? {
                Found::Node(Node::Array(a)) if a.is_empty() && self.xml.is_some() => {}
                Found::Node(n) => all.push((i, n)),
                Found::Never => has_never = true,
                Found::NotNow => has_not_now = true,
                Found::Nothing => has_nothing = true,
            }
        }
        let is_left = match (self.dialect, self.xml) {
            _ if !all.is_empty() => true,
            (Dialect::Ibm, Some(form)) => !form.suppresses || self.has_all,
            (Dialect::Ibm, None) => !(has_never || has_not_now || has_nothing),
            // A group which was left out does not count as suppressed there.
            (Dialect::GnuCobol, Some(_)) => has_nothing || !has_not_now,
            (Dialect::GnuCobol, None) => has_nothing,
        };
        Ok(if is_left { Found::Node(Node::Object(all)) } else { Found::Nothing })
    }

    fn value(&self, e: &Element, numbers: &[usize]) -> Result1<Node<'e>> {
        let bytes = self.bytes(e, numbers)?;
        let is_gnucobol = self.dialect == Dialect::GnuCobol;
        let point = self.xml.map_or('.', |x| x.point);
        Ok(match &*e.place.kind {
            Kind::Number(n) => {
                if is_gnucobol && !class_test(&e.place.kind, bytes, Class::Numeric) {
                    return Err(not_a_number(&e.name, bytes));
                }
                if is_gnucobol && e.role == Role::Attribute && matches!(n.repr, Repr::Zoned(_)) {
                    return Ok(Node::Text(bytes.into(), bytes.into()));
                }
                Node::Number(n.generated(bytes, point).map_err(|_| not_a_number(&e.name, bytes))?)
            }
            Kind::Floating(f) => Node::Number(f.generated(bytes)?),
            kind => {
                let is_right = matches!(kind, Kind::RightText | Kind::RightNational);
                let characters = if kind.is_national() { characters_of_national(bytes)? } else { bytes.to_vec() };
                let bytes = &characters[..];
                let is_filled = |c: &u8| *c != b' ';
                let text = match (bytes.iter().position(is_filled), bytes.iter().rposition(is_filled)) {
                    (Some(first), _) if is_right => &bytes[first..],
                    (_, Some(last)) => &bytes[..=last],
                    _ => &bytes[..1],
                };
                Node::Text(text.into(), bytes.into())
            }
        })
    }
}

// -- JSON --------------------------------------------------------------------

fn write_json(node: &Node, dialect: Dialect, out: &mut Vec<u8>) {
    let separated = |out: &mut Vec<u8>, i: usize| if i > 0 { out.push(b',') };
    match node {
        Node::Null => out.extend(b"null"),
        Node::Boolean(b) => out.extend(b.to_string().bytes()),
        Node::Number(n) => out.extend(n.bytes()),
        Node::Text(text, _) => out.extend(quoted(text, dialect)),
        Node::Array(all) => {
            out.push(b'[');
            for (i, n) in all.iter().enumerate() {
                separated(out, i);
                write_json(n, dialect, out);
            }
            out.push(b']');
        }
        Node::Object(all) => {
            out.push(b'{');
            for (i, (e, n)) in all.iter().enumerate() {
                separated(out, i);
                out.extend(quoted(e.name.as_bytes(), dialect));
                out.push(b':');
                write_json(n, dialect, out);
            }
            out.push(b'}');
        }
    }
}

// -- XML ---------------------------------------------------------------------

struct Writer {
    out: Vec<u8>,
    dialect: Dialect,
    prefix: Vec<u8>,
    /// For the first element.
    namespace: Option<Vec<u8>>,
    had_illegal: bool,
}

impl Writer {
    /// The name, and the characters, which are hexadecimal if XML cannot have them.
    fn characters(&mut self, e: &Element, node: &Node) -> Result1<(Vec<u8>, Vec<u8>)> {
        let is_attribute = e.role == Role::Attribute;
        let name = e.name.clone().into_bytes();
        let (text, raw) = match node {
            Node::Number(n) => return Ok((name, n.clone().into_bytes())),
            Node::Text(text, raw) => (text, raw),
            _ => unreachable!("XML does not have these"),
        };
        if e.role == Role::Content && self.dialect == Dialect::GnuCobol {
            let text = text.split(|c| *c == 0).next().unwrap_or_default();
            return Ok((name, escaped(text, false, self.dialect)));
        }
        // U+FFFE and U+FFFF
        let has_no_character = self.dialect == Dialect::Ibm && text.windows(3).any(|c| matches!(c, [0xEF, 0xBF, 0xBE | 0xBF]));
        if has_illegal(text) || has_no_character {
            if self.dialect == Dialect::Ibm {
                return unsupported(format_args!("characters in {} which XML cannot have, for which IBM writes the bytes of its own code page", e.name));
            }
            self.had_illegal = true;
            let digits = raw.iter().flat_map(|b| format!("{b:02x}").into_bytes()).collect();
            return Ok(([b"hex.", &name[..]].concat(), digits));
        }
        Ok((name, escaped(text, is_attribute, self.dialect)))
    }

    fn element(&mut self, e: &Element, node: &Node) -> Result1<()> {
        if let Node::Array(all) = node {
            return all.iter().try_for_each(|n| self.element(e, n));
        }
        let (name, text) = match node {
            Node::Object(_) => (e.name.clone().into_bytes(), Vec::new()),
            _ => self.characters(e, node)?,
        };
        if e.role == Role::Content {
            self.out.extend(text);
            return Ok(());
        }
        let name = if self.prefix.is_empty() { name } else { [&self.prefix[..], b":", &name].concat() };
        self.out.push(b'<');
        self.out.extend(&name);
        let items = if let Node::Object(all) = node { &all[..] } else { &[] };
        let (attributes, others): (Vec<_>, Vec<_>) = items.iter().partition(|i| i.0.role == Role::Attribute);
        for (e, n) in attributes {
            let (name, text) = self.characters(e, n)?;
            self.out.extend([b" ", &name[..], b"=\"", &text, b"\""].concat());
        }
        if let Some(namespace) = self.namespace.take() {
            let colon: &[u8] = if self.prefix.is_empty() { b"" } else { b":" };
            let text = escaped(&namespace, true, self.dialect);
            self.out.extend([b" xmlns", colon, &self.prefix, b"=\"", &text, b"\""].concat());
        }
        let start = self.out.len();
        self.out.push(b'>');
        self.out.extend(text);
        others.into_iter().try_for_each(|(e, n)| self.element(e, n))?;
        if self.out.len() == start + 1 && self.dialect == Dialect::GnuCobol {
            self.out.truncate(start);
            self.out.extend(b"/>");
        } else {
            self.out.extend([b"</", &name[..], b">"].concat());
        }
        Ok(())
    }
}

/// What has to be told to the program.
struct Text {
    bytes: Vec<u8>,
    /// It is all there, but with this code.
    code: Option<i128>,
}

impl Machine<'_> {
    pub(crate) fn markup(&mut self, what: &Markup) -> Result1<()> {
        match what {
            Markup::Generate(g) => self.generate(g),
            Markup::ParseJson(p) => self.parse_json(p),
            Markup::StartXml(p) => {
                let depth = self.callers.len();
                self.documents.retain(|d| d.depth < depth || d.depth == depth && self.current.performs.iter().any(|p| p.by == d.ask));
                if self.documents.iter().any(|d| d.depth == depth) {
                    return Err(Problem::Text("XML PARSE is executed by the processing procedure of another one".into()));
                }
                let xml = Xml::new(&self.document(&p.from)?, p.is_unicode);
                self.documents.push(Reading { depth, ask: p.ask, xml, told: None });
                Ok(())
            }
        }
    }

    /// The text of a document, also in UTF-8 if it is national.
    fn document(&self, place: &Place) -> Result1<Vec<u8>> {
        let bytes = &self.memory[self.range(place)?];
        Ok(if place.kind.is_national() { characters_of_national(bytes)? } else { bytes.to_vec() })
    }

    /// The subscripts of the statement, less one. They are right, as the place was found.
    fn numbers_of(&self, place: &Place) -> Result1<Vec<usize>> {
        let one = |n: Decimal| n.to_integer().expect("it was found") as usize - 1;
        place.subscripts.iter().map(|s| Ok(one(self.evaluate(&s.value)?))).collect()
    }

    fn dialect(&self) -> Dialect {
        if self.rules().is_exact() { Dialect::GnuCobol } else { Dialect::Ibm }
    }

    fn occurrences(&self, name: &str, table: &cobaltite_ir::Table) -> Result1<usize> {
        let n = self.evaluate(&table.count)?.to_integer();
        match n.filter(|n| (0..=table.max as i128).contains(n)) {
            Some(n) => Ok(n as usize),
            None => {
                let n = n.map_or("not an integer".to_string(), |n| n.to_string());
                Err(Problem::Text(format!("the number of occurrences of {name} is {n}, and has to be from 0 to {}", table.max)))
            }
        }
    }

    fn tell_code(&mut self, to: &Place, code: i128) -> Result1<()> {
        self.put(to, Decimal::new(code, 0), false, false)
    }

    // -- GENERATE ------------------------------------------------------------

    fn generate(&mut self, g: &Generate) -> Result1<()> {
        let into = self.range(&g.into)?;
        let from = self.range(&g.from.place)?;
        let overlaps = |a: &Range<usize>, b: &Range<usize>| a.start < b.end && b.start < a.end;
        let count = g.count.as_ref().map(|c| self.range(c)).transpose()?;
        if overlaps(&into, &from) || count.as_ref().is_some_and(|c| overlaps(c, &into) || overlaps(c, &from)) {
            return Err(Problem::Text(format!("{} overlaps another item of the same statement", g.into.name)));
        }
        let dialect = self.dialect();
        let is_gnucobol = dialect == Dialect::GnuCobol;
        let text = match self.generated_text(g, false)? {
            Ok(text) => text,
            // Nothing was written.
            Err(code) => {
                if let Some(c) = g.count.as_ref().filter(|_| !is_gnucobol) {
                    self.tell_code(c, 0)?;
                }
                self.tell_code(&g.code, code)?;
                self.outcome = Outcome::Failed;
                return Ok(());
            }
        };
        let size = into.len();
        if !is_gnucobol && suppresses(&g.from.element) {
            if let Ok(all) = self.generated_text(g, true)? {
                if all.bytes.len() > size && text.bytes.len() <= size {
                    return Err(Problem::Text(format!("{} has to be large enough for what there would be without SUPPRESS", g.into.name)));
                }
            }
        }
        let length = text.bytes.len();
        let is_short = length + (is_gnucobol && g.xml.is_some()) as usize > size;
        let written = length.min(size);
        self.memory[into.start..into.start + written].copy_from_slice(&text.bytes[..written]);
        if is_gnucobol {
            self.memory[into.start + written..into.end].fill(b' ');
        }
        if let Some(c) = &g.count {
            let count = match is_short {
                // With the byte which ends a string in C.
                true if is_gnucobol => length + g.xml.is_some() as usize,
                true => size,
                false => length,
            };
            // National ones are counted in positions.
            let count = if g.into.kind.is_national() { count / 2 } else { count };
            self.tell_code(c, count as i128)?;
        }
        let code = match (is_short, &g.xml) {
            (true, None) => 1,
            (true, Some(_)) => 400,
            _ => text.code.unwrap_or(0),
        };
        self.tell_code(&g.code, code)?;
        // For cobc the hexadecimal digits are no exception.
        self.outcome = if matches!(code, 0 | 417) { Outcome::Succeeded } else { Outcome::Failed };
        Ok(())
    }

    /// The text, or the code if there is none. `has_all`: as if nothing was suppressed.
    fn generated_text(&self, g: &Generate, has_all: bool) -> Result1<Result<Text, i128>> {
        let dialect = self.dialect();
        let encoded = |text: Vec<u8>| if g.into.kind.is_national() { national(&text) } else { Ok(text) };
        let maker = Maker { machine: self, xml: g.xml.as_ref(), dialect, has_all };
        let e = &g.from.element;
        let found = maker.found(e, &mut self.numbers_of(&g.from.place)?)?;
        let Some(form) = &g.xml else { return Ok(Ok(Text { bytes: encoded(json_text(&g.from, found, dialect))?, code: None })) };
        let (namespace, prefix) = match self.namespace(form)? {
            Ok(names) => names,
            Err(code) => return Ok(Err(code)),
        };
        let mut w = Writer { out: Vec::new(), dialect, prefix, namespace, had_illegal: false };
        if form.has_declaration {
            w.out.extend(match dialect {
                Dialect::GnuCobol => &b"<?xml version=\"1.0\"?>\n"[..],
                Dialect::Ibm if g.into.kind.is_national() => b"<?xml version=\"1.0\" encoding=\"UTF-16\"?>",
                Dialect::Ibm => b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
            });
        }
        match found {
            Found::Node(n) => w.element(e, &n)?,
            _ if e.items.is_some() => w.element(e, &Node::Object(Vec::new()))?,
            // For GnuCOBOL: nothing but the declaration.
            _ if form.has_declaration => return unsupported("XML-DECLARATION, and SUPPRESS for the only item there is"),
            _ => {}
        }
        Ok(Ok(Text { bytes: encoded(w.out)?, code: w.had_illegal.then_some(417) }))
    }

    /// The namespace and its prefix, or the code if one of them is not valid.
    fn namespace(&self, form: &XmlForm) -> Result1<Result<(Option<Vec<u8>>, Vec<u8>), i128>> {
        let is_gnucobol = self.dialect() == Dialect::GnuCobol;
        let text = |o: &Option<Operand>| -> Result1<Vec<u8>> {
            let is_national = match o {
                Some(Operand::National(_)) => true,
                Some(Operand::Item(p)) => p.kind.is_national(),
                _ => false,
            };
            let text = o.as_ref().map(|o| self.characters(o, 1)).transpose()?.unwrap_or_default();
            let text = if is_national { characters_of_national(&text)? } else { text };
            let length = text.iter().rposition(|c| *c != b' ').map_or(0, |i| i + 1);
            Ok(text[..length].to_vec())
        };
        let (namespace, prefix) = (text(&form.namespace)?, text(&form.prefix)?);
        if !namespace.is_empty() {
            let is_valid = match is_gnucobol {
                true => is_namespace(&namespace),
                false if namespace.iter().any(|c| b"&<>\"' ".contains(c) || *c >= 0x80) => None,
                false => Some(!has_illegal(&namespace)),
            };
            match is_valid {
                Some(true) => {}
                Some(false) => return Ok(Err(416)),
                None => return unsupported(format_args!("the namespace {}", String::from_utf8_lossy(&namespace))),
            }
        }
        if !prefix.is_empty() {
            match is_local_name(&prefix) {
                Some(true) => {}
                Some(false) => return Ok(Err(419)),
                None => return unsupported("a namespace prefix with characters other than ASCII"),
            }
            if namespace.is_empty() && !is_gnucobol {
                return unsupported("a prefix for a namespace which is not there");
            }
        }
        Ok(Ok((Some(namespace).filter(|n| !n.is_empty()), prefix)))
    }

    // -- JSON PARSE ----------------------------------------------------------

    fn parse_json(&mut self, p: &ParseJson) -> Result1<()> {
        let text = self.range(&p.text)?;
        let into = self.range(&p.into.place)?;
        if text.start < into.end && into.start < text.end {
            return Err(Problem::Text(format!("{} overlaps {}", p.text.name, p.into.place.name)));
        }
        let mut status = 0;
        let mut numbers = self.numbers_of(&p.into.place)?;
        let code = match Json::parse(&self.document(&p.text)?) {
            Err(JsonError::Invalid) => 100,
            Err(JsonError::Empty) => 101,
            Err(JsonError::Rest) => 102,
            Err(JsonError::TooDeep) => return unsupported("JSON with so many objects and arrays in each other"),
            Ok(json) => {
                let mut filler = Filler { machine: self, status: 0, has_matches: false };
                let done = filler.whole(&p.into, &json, &mut numbers);
                status = filler.status;
                match done {
                    Ok(()) if filler.has_matches => 0,
                    Ok(()) => 106,
                    Err(Wrong::Code(code)) => code,
                    Err(Wrong::Problem(p)) => return Err(p),
                }
            }
        };
        self.tell_code(&p.status, status)?;
        self.tell_code(&p.code, code)?;
        self.outcome = if code == 0 { Outcome::Succeeded } else { Outcome::Failed };
        Ok(())
    }

    // -- XML PARSE -----------------------------------------------------------

    /// Where the program goes on: in the processing procedure, if there is another event.
    pub(crate) fn xml_event(&mut self, at: BlockId, p: &ParseXml) -> Result1<BlockId> {
        let depth = self.callers.len();
        self.documents.retain(|d| d.depth <= depth);
        // It can have left the procedure by a GO TO.
        if let Some(i) = self.current.performs.iter().position(|x| x.by == at) {
            self.current.performs.truncate(i);
        }
        let mut reading = self.documents.pop().expect("XML PARSE has started it");
        if let Some((kind, told, is_fatal)) = reading.told.take() {
            let code = self.number(&p.code)?.to_integer().unwrap_or(0);
            let end = |m: &mut Self, code| {
                m.tell_code(&p.code, code)?;
                m.outcome = Outcome::Failed;
                Ok(p.done)
            };
            match (kind, code) {
                (EventKind::Exception, 0) if !is_fatal => {}
                (EventKind::Exception, _) => return end(self, told),
                (_, -1) => return end(self, -1),
                (EventKind::EndOfInput, 0) => reading.xml.finish(),
                (EventKind::EndOfInput, 1) => reading.xml.more(&self.document(&p.from)?),
                (_, 0) => {}
                _ => {
                    let name = kind.name();
                    return Err(Problem::Text(format!("the processing procedure of XML PARSE has put {code} into XML-CODE for {name}")));
                }
            }
        }
        let event = match reading.xml.next_event() {
            Ok(event) => event,
            Err(Stop::NotSupported(text)) => return unsupported(format_args!("{text}, in XML PARSE")),
            Err(Stop::NotWellFormed(text)) => {
                return unsupported(format_args!("this document, in which {text}, as it is not known which code XML-CODE has then"));
            }
        };
        let Some(event) = event else {
            self.tell_code(&p.code, 0)?;
            self.outcome = Outcome::Succeeded;
            return Ok(p.done);
        };
        let (code, is_fatal) = event.exception.unwrap_or((0, false));
        self.tell_code(&p.code, code as i128)?;
        let information = match event.is_complete {
            None => 0,
            Some(true) => 1,
            Some(false) => 2,
        };
        self.tell_code(&p.information, information)?;
        let range = self.range(&p.event)?;
        move_to(&Kind::Text, &mut self.memory[range], Source::Text(event.kind.name().as_bytes()))?;
        for ((place, length), text) in p.texts.iter().zip([&event.text, &event.namespace, &event.prefix]) {
            let range = self.range(place)?;
            let text = if place.kind.is_national() { national(text)? } else { text.clone() };
            if text.len() > range.len() {
                return unsupported(format_args!("{} characters in {}", text.len(), place.name));
            }
            self.memory[range][..text.len()].copy_from_slice(&text);
            self.tell_code(length, text.len() as i128)?;
        }
        p.empty.iter().try_for_each(|length| self.tell_code(length, 0))?;
        reading.told = Some((event.kind, code as i128, is_fatal));
        self.documents.push(reading);
        self.current.performs.push(Performed { by: at, last: p.last, then: p.ask, debugs: None });
        Ok(p.first)
    }
}

fn suppresses(e: &Element) -> bool {
    e.is_suppressed || !e.unless.is_empty() || e.items.iter().flatten().any(suppresses)
}

fn json_text(shape: &Shape, found: Found, dialect: Dialect) -> Vec<u8> {
    let e = &shape.element;
    let mut out = Vec::new();
    let node = match found {
        Found::Node(n) => n,
        _ if dialect == Dialect::GnuCobol => return b"{}".into(),
        // What is left of the outermost group.
        _ => Node::Object(Vec::new()),
    };
    if shape.is_omitted {
        write_json(&node, dialect, &mut out);
    } else {
        write_json(&Node::Object(vec![(e, node)]), dialect, &mut out);
    }
    out
}

/// Puts the values of JSON PARSE into items.
struct Filler<'m, 'a> {
    machine: &'m mut Machine<'a>,
    /// JSON-STATUS
    status: i128,
    /// At least one item has a value.
    has_matches: bool,
}

enum Wrong {
    /// JSON-CODE
    Code(i128),
    Problem(Problem),
}

impl From<Problem> for Wrong {
    fn from(p: Problem) -> Wrong {
        Wrong::Problem(p)
    }
}

impl From<cobaltite_runtime::Fault> for Wrong {
    fn from(f: cobaltite_runtime::Fault) -> Wrong {
        Wrong::Problem(f.into())
    }
}

type Filled = Result<(), Wrong>;

fn unknown(text: impl std::fmt::Display) -> Filled {
    Err(Wrong::Problem(Problem::Text(format!("not supported: {text}, as it is not known what JSON PARSE does then"))))
}

impl Filler<'_, '_> {
    fn whole(&mut self, shape: &Shape, json: &Json, numbers: &mut Vec<usize>) -> Filled {
        let e = &shape.element;
        if shape.is_omitted {
            return match (json, e.occurs.is_some()) {
                (Json::Array(_), true) | (Json::Object(_), false) => self.all(e, json, numbers),
                // There is no OCCURS.
                (Json::Array(_), false) => Err(Wrong::Code(108)),
                _ => unknown(format_args!("JSON text which does not have what {} is", e.name)),
            };
        }
        match json {
            Json::Object(pairs) => self.object(std::slice::from_ref(e), pairs, numbers),
            Json::Array(_) => Err(Wrong::Code(108)),
            _ => unknown("JSON text which is neither an object nor an array"),
        }
    }

    fn object(&mut self, items: &[Element], pairs: &[(String, Json)], numbers: &mut Vec<usize>) -> Filled {
        let is_for = |e: &Element, name: &str| if e.is_exact { e.name == name } else { e.name.eq_ignore_ascii_case(name) };
        let mut had: Vec<(usize, &Json)> = Vec::new();
        for (name, value) in pairs {
            let Some(i) = items.iter().position(|e| is_for(e, name)) else {
                self.status |= 2;
                continue;
            };
            if items[i].is_suppressed {
                self.has_matches = true;
                continue;
            }
            match had.iter().find(|h| h.0 == i) {
                Some((_, before)) if *before == value => self.status |= 4,
                Some((_, Json::Number(_))) if matches!(value, Json::Number(_)) => {
                    return unknown(format_args!("two numbers for {name} which are written differently"));
                }
                Some(_) => return Err(Wrong::Code(103)),
                None => {
                    had.push((i, value));
                    self.all(&items[i], value, numbers)?;
                }
            }
        }
        for (i, e) in items.iter().enumerate().filter(|(_, e)| !is_all_suppressed(e)) {
            if !had.iter().any(|h| h.0 == i) {
                if has_indicator(e) {
                    return unknown(format_args!("no value for {}, for which there is INDICATING", e.name));
                }
                self.status |= 1;
            }
        }
        Ok(())
    }

    /// The value of an item, with all of its occurrences.
    fn all(&mut self, e: &Element, json: &Json, numbers: &mut Vec<usize>) -> Filled {
        let Some(table) = &e.occurs else { return self.one(e, json, numbers, false) };
        let Json::Array(values) = json else {
            return unknown(format_args!("a value for the table {} which is not an array", e.name));
        };
        let count = self.machine.occurrences(&e.name, table)?;
        match values.len().cmp(&count) {
            std::cmp::Ordering::Less => self.status |= 8,
            std::cmp::Ordering::Greater => self.status |= 16,
            std::cmp::Ordering::Equal => {}
        }
        self.has_matches = true;
        for (i, value) in values.iter().take(count).enumerate() {
            numbers.push(i);
            let done = self.one(e, value, numbers, true);
            numbers.pop();
            done?;
        }
        Ok(())
    }

    fn one(&mut self, e: &Element, json: &Json, numbers: &mut Vec<usize>, in_table: bool) -> Filled {
        let range = self.machine.range_at(&e.place, numbers)?;
        let start = range.start;
        if let Some(i) = &e.indicator {
            let at = self.machine.range_at(&i.place, numbers)?.start;
            let value = if *json == Json::Null { i.flag.yes[0].0 } else { i.flag.no.expect("it has both") };
            self.machine.memory[at] = value;
        }
        if *json == Json::Null {
            self.has_matches = true;
            if let Some(f) = &e.null {
                move_to(&e.place.kind, &mut self.machine.memory[range], Source::Figurative(f))?;
            } else if e.indicator.is_none() && !e.ignores_null {
                self.status |= if in_table { 64 } else { 32 };
            }
            return Ok(());
        }
        if let Some(items) = &e.items {
            let Json::Object(pairs) = json else { return Err(Wrong::Code(104)) };
            return self.object(items, pairs, numbers);
        }
        self.has_matches = true;
        match json {
            Json::Boolean(b) => {
                let Some(flag) = &e.boolean else { return Err(Wrong::Code(107)) };
                self.machine.memory[start] = if *b { flag.yes[0].0 } else { flag.no.expect("it has both") };
                Ok(())
            }
            Json::Number(n) => self.number(e, n, range),
            Json::Text(t) => self.text(e, t, range),
            Json::Array(_) | Json::Object(_) => Err(Wrong::Code(104)),
            Json::Null => unreachable!("was before"),
        }
    }

    fn number(&mut self, e: &Element, text: &str, range: Range<usize>) -> Filled {
        let (mantissa, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
        let is_integer = !text.contains(['.', 'e', 'E']);
        let exponent = exponent.parse::<i32>().ok().filter(|n| n.abs() <= 400);
        let (Some(mut value), Some(exponent)) = (Decimal::parse(mantissa), exponent) else {
            return Err(Wrong::Problem(Problem::Text(format!("not supported: the number {text} in JSON, as it has so many digits"))));
        };
        value.scale -= exponent;
        match &*e.place.kind {
            kind if !is_numeric(kind) => {
                if !is_integer || e.is_alphabetic {
                    return Err(Wrong::Code(104));
                }
                // As MOVE does it with an integer: without its sign.
                self.characters(e, text.trim_start_matches('-').as_bytes(), range)
            }
            _ => self.numeric(e, value, range),
        }
    }

    fn text(&mut self, e: &Element, text: &str, range: Range<usize>) -> Filled {
        if !is_numeric(&e.place.kind) {
            return self.characters(e, text.as_bytes(), range);
        }
        if text.is_empty() || !text.bytes().all(|c| c.is_ascii_digit()) {
            return Err(Wrong::Code(104));
        }
        match Decimal::parse(text) {
            Some(n) => self.numeric(e, n, range),
            None => Err(Wrong::Problem(Problem::Text(format!("not supported: the number {text} in JSON, as it has so many digits")))),
        }
    }

    fn numeric(&mut self, e: &Element, value: Decimal, range: Range<usize>) -> Filled {
        let bytes = &mut self.machine.memory[range];
        let put = |bytes: &mut [u8], checked| match &*e.place.kind {
            Kind::Number(n) => Ok(n.put(bytes, Exact::from(value), false, checked)),
            Kind::Floating(f) => f.put(bytes, &value.into()).map(|_| true),
            Kind::Edited(x) => Ok(x.put(bytes, Exact::from(value), false, checked)),
            Kind::NationalEdited(x) => Ok(x.put_national(bytes, Exact::from(value), false, checked)),
            _ => unreachable!("is a number"),
        };
        if !put(bytes, true)? {
            self.status |= 128;
            put(bytes, false)?;
        }
        Ok(())
    }

    fn characters(&mut self, e: &Element, text: &[u8], range: Range<usize>) -> Filled {
        let is_national = e.place.kind.is_national();
        if !text.is_ascii() && !is_national {
            return Err(Wrong::Problem(Problem::Text(format!("not supported: characters other than ASCII for {} in JSON", e.name))));
        }
        let wide = if is_national { national(text)? } else { Vec::new() };
        let (source, length) = match is_national {
            true => (Source::National(&wide), wide.len() / 2),
            false => (Source::Text(text), text.len()),
        };
        let size = match &*e.place.kind {
            Kind::Edited(x) | Kind::NationalEdited(x) => x.places(),
            _ if is_national => range.len() / 2,
            _ => range.len(),
        };
        if length > size {
            self.status |= 256;
        }
        move_to(&e.place.kind, &mut self.machine.memory[range], source)?;
        Ok(())
    }
}

fn is_numeric(kind: &Kind) -> bool {
    match kind {
        Kind::Number(_) | Kind::Floating(_) => true,
        Kind::Edited(e) | Kind::NationalEdited(e) => e.is_numeric,
        _ => false,
    }
}

fn is_all_suppressed(e: &Element) -> bool {
    e.is_suppressed || e.items.as_ref().is_some_and(|i| i.iter().all(is_all_suppressed))
}

fn has_indicator(e: &Element) -> bool {
    e.indicator.is_some() || e.items.iter().flatten().any(has_indicator)
}
