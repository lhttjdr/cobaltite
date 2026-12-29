//! JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE, which the interpreter and compiled
//! programs share. What executes them gives the items and the numbers by [`Executes`]. Of XML
//! PARSE this is each event; the processing procedure, which it performs for each, is for what
//! executes it.

use std::collections::VecDeque;
use std::ops::Range;

use cobaltite_runtime::json::{quoted, Dialect, Json, JsonError};
use cobaltite_runtime::markup::{AtNull, Element, Flag, Generate, Indicating, ParseJson, ParseXml, Parts, Role, Shape, Unsettled, XmlForm, STATUS_AFTER_NULL};
use cobaltite_runtime::statements::{not_a_number, why_not_read};
use cobaltite_runtime::xml::{escaped, has_illegal, is_local_name, is_namespace, Event, EventKind, Stop, Xml};
use cobaltite_runtime::{characters_of_national, class_test, compare, move_to, national, Arithmetic, Class, Collation, Decimal, Exact, Figurative, Kind, Repr, Source};

use crate::executing::Problem;

type Done<T> = Result<T, Problem>;

/// The parts of the statements of what executes them.
pub type Item<E> = <<E as Executes>::Parts as Parts>::Item;
pub type Text<E> = <<E as Executes>::Parts as Parts>::Text;
pub type Table<E> = <<E as Executes>::Parts as Parts>::Table;

/// What executes a program with these statements.
pub trait Executes {
    type Parts: Parts;

    /// Whether the rules are those of GnuCOBOL, else those of IBM.
    fn markup_is_gnucobol(&self) -> bool;
    fn name<'a>(&'a self, i: &'a Item<Self>) -> &'a str;
    fn kind<'a>(&'a self, i: &'a Item<Self>) -> &'a Kind;
    fn collation(&self) -> Option<&Collation>;
    /// Where the bytes of an item are, to tell whether items overlap.
    fn span(&mut self, i: &Item<Self>) -> Done<Range<usize>>;
    /// The occurrences which the subscripts of the statement give for an item, each less one.
    fn numbers(&mut self, i: &Item<Self>) -> Done<Vec<usize>>;
    /// The bytes of an occurrence of an item. `numbers` are those of the statement and then
    /// one for each table of the group around it, each less one; if there are fewer, the
    /// subscripts of the statement give the rest.
    fn bytes(&mut self, i: &Item<Self>, numbers: &[usize]) -> Done<Vec<u8>>;
    /// Changes all bytes of an occurrence of an item, found as by [`Executes::bytes`].
    fn change<R>(&mut self, i: &Item<Self>, numbers: &[usize], f: impl FnOnce(&mut [u8]) -> R) -> Done<R>;
    /// How many bytes such an occurrence has, without a look at them.
    fn length_of(&mut self, i: &Item<Self>, numbers: &[usize]) -> Done<usize> {
        self.change(i, numbers, |bytes| bytes.len())
    }
    /// Puts bytes at the start of an item: what is after them stays.
    fn put_first(&mut self, i: &Item<Self>, bytes: &[u8]) -> Done<()> {
        self.change(i, &[], |all| all[..bytes.len()].copy_from_slice(bytes))
    }
    /// How many occurrences a table has now, if that is an integer, and at most.
    fn occurrences(&mut self, t: &Table<Self>) -> Done<(Option<i128>, u64, u64)>;
    /// The characters of a literal or an item, and whether they are national ones.
    fn text(&mut self, t: &Text<Self>) -> Done<(Vec<u8>, bool)>;
    /// The value of an item which is a number.
    fn number_in(&mut self, i: &Item<Self>) -> Done<Decimal>;
    /// Puts an integer into an item which is a number.
    fn put_number(&mut self, i: &Item<Self>, n: i128) -> Done<()>;
    /// Writes a line to the error output.
    fn tell(&mut self, line: &str) -> Done<()>;
    /// What the item has now is not told: the program ends with this text where it uses it, until something is put there.
    fn leave_untold(&mut self, i: &Item<Self>, text: &str) -> Done<()>;
    /// What the statement ended with, for ON EXCEPTION.
    fn set_failed(&mut self, failed: bool);
}

/// A document which XML PARSE is at.
pub struct XmlReading {
    xml: Xml,
    /// The events which were read and not told yet: the rest of the segment, up to END-OF-INPUT,
    /// or of the document. All are read before the first is told (`read_xml`).
    events: VecDeque<Event>,
    /// The last event which the program was told: what it is, and the code it had.
    told: Option<(EventKind, i128, bool)>,
}

/// The statements, for what executes them.
pub trait Markups: Executes {
    /// JSON GENERATE and XML GENERATE.
    fn generate(&mut self, g: &Generate<Self::Parts>) -> Done<()>;
    /// JSON PARSE.
    fn parse_json(&mut self, p: &ParseJson<Self::Parts>) -> Done<()>;
    /// The document which XML PARSE starts with.
    fn start_xml(&mut self, p: &ParseXml<Self::Parts>) -> Done<XmlReading>;
    /// The next event of XML PARSE, after the processing procedure did what it does with the
    /// last one: whether there is one, for which the procedure is performed, or the statement
    /// ended.
    fn xml_event(&mut self, reading: &mut XmlReading, p: &ParseXml<Self::Parts>) -> Done<bool>;
}

impl<E: Executes + ?Sized> Markups for E {
    fn generate(&mut self, g: &Generate<Self::Parts>) -> Done<()> {
        Shared::generate(self, g)
    }

    fn parse_json(&mut self, p: &ParseJson<Self::Parts>) -> Done<()> {
        Shared::parse_json(self, p)
    }

    fn start_xml(&mut self, p: &ParseXml<Self::Parts>) -> Done<XmlReading> {
        let document = self.document(&p.from)?;
        if p.micro_focus && document.contains(&b'&') {
            // Only for COMPAT in native code and XMLSS in the JVM is it told what a reference gives.
            return Err(Problem::Text(p.unsettled.refusal("UXJ001", "a document with &, as the manuals of Micro Focus do not tell which events its references give")));
        }
        let mut reading = XmlReading { xml: Xml::new(&document, p.is_unicode), events: VecDeque::new(), told: None };
        self.read_xml(&mut reading, p)?;
        Ok(reading)
    }

    fn xml_event(&mut self, reading: &mut XmlReading, p: &ParseXml<Self::Parts>) -> Done<bool> {
        Shared::xml_event(self, reading, p)
    }
}

/// What an item is in the text.
enum Node<'e, P: Parts> {
    Null,
    Boolean(bool),
    Number(String),
    /// Without spaces at the end, and as it is in the memory.
    Text(Vec<u8>, Vec<u8>),
    Object(Vec<(&'e Element<P>, Node<'e, P>)>),
    Array(Vec<Node<'e, P>>),
}

/// The same, or why there is nothing.
enum Found<'e, P: Parts> {
    Node(Node<'e, P>),
    /// SUPPRESS without WHEN.
    Never,
    /// SUPPRESS with WHEN.
    NotNow,
    /// A group of which nothing is left.
    Nothing,
}

/// What is looked at to make a text.
struct Maker<'m, 'x, E: Executes + ?Sized> {
    machine: &'m mut E,
    xml: Option<&'x XmlForm<E::Parts>>,
    /// The decimal point.
    point: char,
    dialect: Dialect,
    /// As the manuals of Micro Focus have it.
    micro_focus: bool,
    /// As if there was no SUPPRESS.
    has_all: bool,
    /// The decisions at the points of behaviour no manual settles.
    unsettled: &'x Unsettled,
}

fn unsupported<T>(text: impl std::fmt::Display) -> Done<T> {
    Err(Problem::Text(format!("not supported: {text}")))
}

fn has(flag: &Flag, value: u8) -> bool {
    flag.yes.iter().any(|(low, high)| (*low..=*high).contains(&value))
}

fn dialect_of<E: Executes + ?Sized>(e: &E) -> Dialect {
    if e.markup_is_gnucobol() { Dialect::GnuCobol } else { Dialect::Ibm }
}

/// The place of UXJ031.
fn unused_room(item: &str, group: &str) -> String {
    format!("{item} in the room of {group} for occurrences which its table does not have now")
}

/// The number of occurrences of a table, which has to be one it can have.
fn occurrences<E: Executes + ?Sized>(machine: &mut E, name: &str, table: &Table<E>) -> Done<usize> {
    let (n, min, max) = machine.occurrences(table)?;
    match n.filter(|n| (min as i128..=max as i128).contains(n)) {
        Some(n) => Ok(n as usize),
        None => {
            let n = n.map_or("not an integer".to_string(), |n| n.to_string());
            Err(Problem::Text(format!("the number of occurrences of {name} is {n}, and has to be from {min} to {max}")))
        }
    }
}

impl<'e, E: Executes + ?Sized> Maker<'_, '_, E> {
    /// `numbers`: how many occurrences are before this one, for each table it is in.
    fn bytes(&mut self, e: &Element<E::Parts>, numbers: &[usize]) -> Done<Vec<u8>> {
        self.machine.bytes(&e.place, numbers)
    }

    /// Whether an item has the value of a figurative constant.
    fn is(&mut self, e: &Element<E::Parts>, numbers: &[usize], f: &Figurative) -> Done<bool> {
        let bytes = self.bytes(e, numbers)?;
        let kind = self.machine.kind(&e.place);
        if *f == Figurative::Zero {
            match kind {
                Kind::Number(n) => return Ok(n.get(&bytes).map_err(|f| Problem::Text(why_not_read(f, &e.name, &bytes)))?.is_zero()),
                Kind::Floating(x) => return Ok(x.get(&bytes)?.order(&Decimal::new(0, 0).into()).is_eq()),
                _ => {}
            }
        }
        if self.dialect == Dialect::GnuCobol {
            return Ok(bytes == cobaltite_runtime::figurative_bytes(f, bytes.len()));
        }
        Ok(compare(Source::Item(kind, &bytes), Source::Figurative(f), self.machine.collation())?.is_eq())
    }

    /// All occurrences of an item. `numbers` are for the tables around it.
    fn found(&mut self, e: &'e Element<E::Parts>, numbers: &mut Vec<usize>) -> Done<Found<'e, E::Parts>> {
        let Some(table) = &e.occurs else { return self.one(e, numbers) };
        // Also without occurrences.
        if e.is_suppressed && !self.has_all {
            return Ok(Found::Never);
        }
        let count = occurrences(self.machine, &e.name, table)?;
        if count == 0 && self.micro_focus && self.xml.is_some() && !self.has_all {
            // JSON has "{"table-name":[]}" (c5hUvFM3~REdTprn24lLIg of Visual COBOL 11.0, general rule 8), as the output of the tutorial (cpb1742952288102).
            return Err(Problem::Text(self.unsettled.refusal("UXJ002", format_args!("{} without occurrences, as the manuals of Micro Focus do not tell what XML has then", e.name))));
        }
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

    fn one(&mut self, e: &'e Element<E::Parts>, numbers: &mut Vec<usize>) -> Done<Found<'e, E::Parts>> {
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
        // Each phrase for itself: null if one of them says so.
        for i in &e.indicators {
            if has(&i.flag, self.machine.bytes(&i.place, numbers)?[0]) {
                return Ok(Found::Node(Node::Null));
            }
        }
        for f in &e.nulls {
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

    fn value(&mut self, e: &Element<E::Parts>, numbers: &[usize]) -> Done<Node<'e, E::Parts>> {
        let bytes = self.bytes(e, numbers)?;
        let bytes = &bytes[..];
        let is_gnucobol = self.dialect == Dialect::GnuCobol;
        let point = self.point;
        let kind = self.machine.kind(&e.place);
        Ok(match kind {
            Kind::Number(n) => {
                if is_gnucobol && !class_test(kind, bytes, Class::Numeric) {
                    return Err(Problem::Text(not_a_number(&e.name, bytes)));
                }
                if is_gnucobol && e.role == Role::Attribute && matches!(n.repr, Repr::Zoned(_)) {
                    return Ok(Node::Text(bytes.into(), bytes.into()));
                }
                Node::Number(n.generated(bytes, point).map_err(|f| Problem::Text(why_not_read(f, &e.name, bytes)))?)
            }
            Kind::Floating(f) => Node::Number(f.generated(bytes)?),
            kind => {
                let is_right = matches!(kind, Kind::RightText | Kind::RightNational);
                let characters = if kind.is_national() { characters_of_national(bytes)? } else { bytes.to_vec() };
                let bytes = &characters[..];
                if self.micro_focus && !bytes.is_ascii() {
                    // They are converted to UTF-8, but from which code page is not told.
                    return Err(Problem::Text(self.unsettled.refusal("UXJ025", format_args!("characters other than ASCII in {} for JSON GENERATE of Micro Focus", e.name))));
                }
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

fn write_json<P: Parts>(node: &Node<P>, dialect: Dialect, out: &mut Vec<u8>) {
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

struct Writer<'u> {
    out: Vec<u8>,
    dialect: Dialect,
    prefix: Vec<u8>,
    /// For the first element.
    namespace: Option<Vec<u8>>,
    had_illegal: bool,
    /// As the manuals of Micro Focus have it.
    micro_focus: bool,
    /// The decisions at the points of behaviour no manual settles.
    unsettled: &'u Unsettled,
}

impl Writer<'_> {
    /// The name, and the characters, which are hexadecimal if XML cannot have them.
    fn characters<P: Parts>(&mut self, e: &Element<P>, node: &Node<P>) -> Done<(Vec<u8>, Vec<u8>)> {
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
        if self.micro_focus && !raw.is_ascii() {
            // No page tells their code page.
            return Err(Problem::Text(self.unsettled.refusal("UXJ025", format_args!("characters other than ASCII in {} for XML GENERATE of Micro Focus", e.name))));
        }
        // U+FFFE and U+FFFF
        let has_no_character = self.dialect == Dialect::Ibm && text.windows(3).any(|c| matches!(c, [0xEF, 0xBF, 0xBE | 0xBF]));
        if has_illegal(text) || has_no_character {
            // Micro Focus writes the bytes as hexadecimal digits too, but does not tell whether
            // they are upper or lower case, nor what is done for attributes and content.
            let is_digits = raw.iter().all(|b| b >> 4 < 10 && b & 15 < 10);
            if self.micro_focus && (!is_digits || e.role != Role::Element) {
                return Err(Problem::Text(self.unsettled.refusal("UXJ003", format_args!("characters in {} which XML cannot have, as the manuals of Micro Focus do not tell how they are written then", e.name))));
            }
            if self.dialect == Dialect::Ibm && !self.micro_focus {
                return unsupported(format_args!("characters in {} which XML cannot have, for which IBM writes the bytes of its own code page", e.name));
            }
            self.had_illegal = true;
            let digits = raw.iter().flat_map(|b| format!("{b:02x}").into_bytes()).collect();
            return Ok(([b"hex.", &name[..]].concat(), digits));
        }
        Ok((name, escaped(text, is_attribute, self.dialect)))
    }

    fn element<P: Parts>(&mut self, e: &Element<P>, node: &Node<P>) -> Done<()> {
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
        if self.out.len() == start + 1 && self.micro_focus {
            return Err(Problem::Text(self.unsettled.refusal("UXJ004", format_args!("the element {} with nothing in it, as the manuals of Micro Focus do not tell how XML GENERATE writes it", e.name))));
        }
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
struct Generated {
    bytes: Vec<u8>,
    /// It is all there, but with this code.
    code: Option<i128>,
}

/// What the statements do, with what [`Executes`] gives.
trait Shared: Executes {
    /// The text of a document, also in UTF-8 if it is national.
    fn document(&mut self, i: &Item<Self>) -> Done<Vec<u8>> {
        let bytes = self.bytes(i, &[])?;
        Ok(if self.kind(i).is_national() { characters_of_national(&bytes)? } else { bytes })
    }

    /// Whether `span` is all in the room of one table of `e` for occurrences which it does not have now, and in no item:
    /// no page of Micro Focus tells whether that room is a part of the group (UXJ031). A table with a number of
    /// occurrences which it cannot have has no such room here.
    fn is_in_unused_room(&mut self, e: &Element<Self::Parts>, span: &Range<usize>) -> Done<bool> {
        let mut ranges = (Vec::new(), Vec::new());
        self.used_and_unused(e, &mut ranges)?;
        let (used, unused) = ranges;
        // With ODOSLIDE the items after the table are in its room.
        let is_used = used.iter().any(|r: &Range<usize>| r.start < span.end && span.start < r.end);
        Ok(!is_used && unused.iter().any(|r: &Range<usize>| r.start <= span.start && span.end <= r.end))
    }

    /// Where the items of `e` are, a table as a whole, and the room of the tables for more occurrences.
    fn used_and_unused(&mut self, e: &Element<Self::Parts>, ranges: &mut (Vec<Range<usize>>, Vec<Range<usize>>)) -> Done<()> {
        if let (None, Some(items)) = (&e.occurs, &e.items) {
            return items.iter().try_for_each(|i| self.used_and_unused(i, ranges));
        }
        let first = self.span(&e.place)?;
        let (mut now, mut most) = (1, 1);
        if let Some(table) = &e.occurs {
            let (n, min, max) = self.occurrences(table)?;
            most = max as usize;
            now = n.filter(|n| (min as i128..=max as i128).contains(n)).map_or(most, |n| n as usize);
        }
        let end = first.start + now * first.len();
        ranges.0.push(first.start..end);
        ranges.1.push(end..first.start + most * first.len());
        Ok(())
    }

    // -- GENERATE ------------------------------------------------------------

    fn generate(&mut self, g: &Generate<Self::Parts>) -> Done<()> {
        let into = self.span(&g.into)?;
        let from = self.span(&g.from.place)?;
        let overlaps = |a: &Range<usize>, b: &Range<usize>| a.start < b.end && b.start < a.end;
        let count = g.count.as_ref().map(|c| self.span(c)).transpose()?;
        let mut in_room = None;
        for (item, span) in std::iter::once((&g.into, &into)).chain(g.count.iter().zip(&count)) {
            if overlaps(span, &from) && g.micro_focus && self.is_in_unused_room(&g.from.element, span)? {
                in_room.get_or_insert(item);
            } else if overlaps(span, &from) {
                return Err(Problem::Text(format!("{} overlaps another item of the same statement", self.name(&g.into))));
            }
        }
        if count.as_ref().is_some_and(|c| overlaps(c, &into)) {
            return Err(Problem::Text(format!("{} overlaps another item of the same statement", self.name(&g.into))));
        }
        if let Some(item) = in_room {
            return Err(Problem::Text(g.unsettled.refusal("UXJ031", unused_room(self.name(item), self.name(&g.from.place)))));
        }
        let is_gnucobol = self.markup_is_gnucobol();
        let text = match self.generated_text(g, false)? {
            Ok(text) => text,
            // Nothing was written.
            Err(code) => {
                if let Some(c) = g.count.as_ref().filter(|_| !is_gnucobol) {
                    self.put_number(c, 0)?;
                }
                self.put_number(&g.code, code)?;
                self.set_failed(true);
                return Ok(());
            }
        };
        let size = into.len();
        if !is_gnucobol && suppresses(&g.from.element) {
            if let Ok(all) = self.generated_text(g, true)? {
                if all.bytes.len() > size && text.bytes.len() <= size {
                    return Err(Problem::Text(format!("{} has to be large enough for what there would be without SUPPRESS", self.name(&g.into))));
                }
            }
        }
        let length = text.bytes.len();
        let is_short = length + (is_gnucobol && g.xml.is_some()) as usize > size;
        let written = length.min(size);
        match is_gnucobol {
            true => self.change(&g.into, &[], |bytes| {
                bytes[..written].copy_from_slice(&text.bytes[..written]);
                bytes[written..].fill(b' ');
            })?,
            false => self.put_first(&g.into, &text.bytes[..written])?,
        }
        if let Some(c) = &g.count {
            let count = match is_short {
                // With the byte which ends a string in C.
                true if is_gnucobol => length + g.xml.is_some() as usize,
                true => size,
                false => length,
            };
            // National ones are counted in positions.
            let count = if self.kind(&g.into).is_national() { count / 2 } else { count };
            self.put_number(c, count as i128)?;
        }
        let code = match (is_short, &g.xml) {
            (true, None) => 1,
            (true, Some(_)) => 400,
            _ => text.code.unwrap_or(0),
        };
        self.put_number(&g.code, code)?;
        // For cobc the hexadecimal digits are no exception.
        self.set_failed(!matches!(code, 0 | 417));
        Ok(())
    }

    /// The text, or the code if there is none. `has_all`: as if nothing was suppressed.
    fn generated_text(&mut self, g: &Generate<Self::Parts>, has_all: bool) -> Done<Result<Generated, i128>> {
        let dialect = dialect_of(self);
        let is_national = self.kind(&g.into).is_national();
        let encoded = |text: Vec<u8>| if is_national { national(&text) } else { Ok(text) };
        let e = &g.from.element;
        let mut numbers = self.numbers(&g.from.place)?;
        let mut maker = Maker { machine: self, xml: g.xml.as_ref(), point: g.point, dialect, has_all, micro_focus: g.micro_focus, unsettled: &g.unsettled };
        let found = maker.found(e, &mut numbers)?;
        if g.micro_focus && g.xml.is_none() && !matches!(found, Found::Node(_)) {
            // {"identifier-2":{}} from 5.0 on, null in 3.0 and 4.0.
            return unsupported(format_args!("SUPPRESS which leaves nothing of {}, as the manuals of Micro Focus do not agree on what JSON GENERATE writes then", e.name));
        }
        let Some(form) = &g.xml else { return Ok(Ok(Generated { bytes: encoded(json_text(&g.from, found, dialect))?, code: None })) };
        let (namespace, prefix) = match self.namespace(form)? {
            Ok(names) => names,
            Err(code) => return Ok(Err(code)),
        };
        let mut w = Writer { out: Vec::new(), dialect, prefix, namespace, had_illegal: false, micro_focus: g.micro_focus, unsettled: &g.unsettled };
        if form.has_declaration {
            w.out.extend(match dialect {
                Dialect::GnuCobol => &b"<?xml version=\"1.0\"?>\n"[..],
                Dialect::Ibm if is_national => b"<?xml version=\"1.0\" encoding=\"UTF-16\"?>",
                Dialect::Ibm => b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
            });
        }
        match found {
            Found::Node(n) => w.element(e, &n)?,
            _ if e.items.is_some() => w.element(e, &Node::<Self::Parts>::Object(Vec::new()))?,
            // For GnuCOBOL: nothing but the declaration.
            _ if form.has_declaration => return unsupported("XML-DECLARATION, and SUPPRESS for the only item there is"),
            _ => {}
        }
        Ok(Ok(Generated { bytes: encoded(w.out)?, code: (w.had_illegal && !g.micro_focus).then_some(417) }))
    }

    /// The namespace and its prefix, or the code if one of them is not valid.
    fn namespace(&mut self, form: &XmlForm<Self::Parts>) -> Done<Result<(Option<Vec<u8>>, Vec<u8>), i128>> {
        let is_gnucobol = self.markup_is_gnucobol();
        let mut text = |o: &Option<Text<Self>>| -> Done<Vec<u8>> {
            let Some(o) = o else { return Ok(Vec::new()) };
            let (text, is_national) = self.text(o)?;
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

    fn parse_json(&mut self, p: &ParseJson<Self::Parts>) -> Done<()> {
        let text = self.span(&p.text)?;
        let into = self.span(&p.into.place)?;
        if text.start < into.end && into.start < text.end {
            if p.micro_focus && self.is_in_unused_room(&p.into.element, &text)? {
                return Err(Problem::Text(p.unsettled.refusal("UXJ031", unused_room(self.name(&p.text), self.name(&p.into.place)))));
            }
            return Err(Problem::Text(format!("{} overlaps {}", self.name(&p.text), self.name(&p.into.place))));
        }
        let mut status = 0;
        let mut numbers = self.numbers(&p.into.place)?;
        let document = self.document(&p.text)?;
        // The reasons of JSON-STATUS, and then that of JSON-CODE.
        let mut reasons = Vec::new();
        let mut is_untold = false;
        let code = match Json::parse(&document) {
            Err(JsonError::Invalid) => 100,
            Err(JsonError::Empty) => 101,
            Err(JsonError::Rest) if p.micro_focus => return Err(Problem::Text(p.unsettled.refusal("UXJ027", "JSON text with more after it, for which the manuals of Micro Focus have no code"))),
            Err(JsonError::Rest) => 102,
            Err(JsonError::TooDeep) => return unsupported("JSON with so many objects and arrays in each other"),
            Ok(json) => {
                let mut filler = Filler { machine: self, status: 0, has_matches: false, micro_focus: p.micro_focus, encoding: p.encoding.as_deref(), path: Vec::new(), called: None, reasons: Vec::new(), indicating: p.indicating, is_untold: false, unsettled: &p.unsettled };
                let done = filler.whole(&p.into, &json, &mut numbers);
                status = filler.status;
                is_untold = filler.is_untold;
                if let Err(Wrong::Code(code)) = done {
                    filler.because(code, None);
                }
                reasons = std::mem::take(&mut filler.reasons);
                match done {
                    Ok(()) if filler.has_matches => 0,
                    Ok(()) => 106,
                    Err(Wrong::Code(code)) => code,
                    Err(Wrong::Problem(p)) => return Err(p),
                }
            }
        };
        if let Some(detail) = &p.detail {
            if matches!(code, 100 | 101 | 106) {
                reasons.push(Reason { code, name: String::new(), path: Vec::new() });
            }
            if !reasons.is_empty() && !detail.is_written {
                let place = format!("the messages of JSON PARSE WITH DETAIL on line {}, for JSON-CODE {code} and JSON-STATUS {status}", detail.line);
                return Err(Problem::Text(p.unsettled.refusal("UXJ030", place)));
            }
            for r in &reasons {
                self.tell(&r.message(detail.line, &document))?;
            }
        }
        self.put_number(&p.status, status)?;
        if is_untold {
            self.leave_untold(&p.status, &p.unsettled.refusal(at_null_code(p.micro_focus), STATUS_AFTER_NULL))?;
        }
        self.put_number(&p.code, code)?;
        self.set_failed(code != 0);
        Ok(())
    }

    // -- XML PARSE -----------------------------------------------------------

    fn xml_event(&mut self, reading: &mut XmlReading, p: &ParseXml<Self::Parts>) -> Done<bool> {
        if let Some((kind, told, is_fatal)) = reading.told.take() {
            let code = self.number_in(&p.code)?.to_integer().unwrap_or(0);
            let ended = match (kind, code) {
                (EventKind::Exception, 0) if !is_fatal => None,
                (EventKind::Exception, _) => Some(told),
                (_, -1) => Some(-1),
                (EventKind::EndOfInput, 0) => {
                    reading.xml.finish();
                    None
                }
                (EventKind::EndOfInput, 1) => {
                    reading.xml.more(&self.document(&p.from)?);
                    None
                }
                (_, 0) => None,
                _ => {
                    let name = kind.name();
                    return Err(Problem::Text(format!("the processing procedure of XML PARSE has put {code} into XML-CODE for {name}")));
                }
            };
            if let Some(code) = ended {
                self.put_number(&p.code, code)?;
                self.set_failed(true);
                return Ok(false);
            }
        }
        if reading.events.is_empty() {
            // After END-OF-INPUT: the segment which the processing procedure gave, or the rest.
            self.read_xml(reading, p)?;
        }
        let Some(event) = reading.events.pop_front() else {
            self.put_number(&p.code, 0)?;
            self.set_failed(false);
            return Ok(false);
        };
        let (code, is_fatal) = event.exception.unwrap_or((0, false));
        self.put_number(&p.code, code as i128)?;
        let information = match event.is_complete {
            None => 0,
            Some(true) => 1,
            Some(false) => 2,
        };
        self.put_number(&p.information, information)?;
        self.change(&p.event, &[], |bytes| move_to(&Kind::Text, bytes, Source::Text(event.kind.name().as_bytes())))??;
        for ((place, length), text) in p.texts.iter().zip([&event.text, &event.namespace, &event.prefix]) {
            let room = self.span(place)?.len();
            let text = if self.kind(place).is_national() { national(text)? } else { text.clone() };
            if text.len() > room {
                // Not a refusal: read_xml refused the event before any was told.
                return Err(Problem::Text(format!("internal error: XML PARSE has {} characters for {}", text.len(), self.name(place))));
            }
            self.put_first(place, &text)?;
            self.put_number(length, text.len() as i128)?;
        }
        p.empty.iter().try_for_each(|length| self.put_number(length, 0))?;
        reading.told = Some((event.kind, code as i128, is_fatal));
        Ok(true)
    }

    /// Reads the events up to the end of the segment (END-OF-INPUT) or of the document, and refuses
    /// what cannot be told of them before the processing procedure runs for the first of them:
    /// a refusal executes nothing (T0378).
    /// - The procedure could stop the statement earlier, with -1 in XML-CODE or an exception which
    ///   it leaves so: such a document is refused although the program would not read it to the end.
    /// - What follows END-OF-INPUT depends on the procedure (more text, or the end of the document),
    ///   so it is read once the procedure has answered, before the next event is told.
    fn read_xml(&mut self, reading: &mut XmlReading, p: &ParseXml<Self::Parts>) -> Done<()> {
        loop {
            let event = match reading.xml.next_event() {
                Ok(Some(event)) => event,
                Ok(None) => return Ok(()),
                Err(Stop::NotSupported(text)) => return unsupported(format_args!("{text}, in XML PARSE")),
                Err(Stop::NotWellFormed(text)) => {
                    let code = if p.micro_focus { "UXJ023" } else { "UXJ005" };
                    return Err(Problem::Text(p.unsettled.refusal(code, format_args!("this document, in which {text}, as it is not known which code XML-CODE has then"))));
                }
            };
            if p.micro_focus && matches!(event.exception, Some((code, false)) if code != 0) {
                // The prefixes which are not declared: Micro Focus has no warnings of XMLSS (HRLHLHAXME01).
                return Err(Problem::Text(p.unsettled.refusal("UXJ028", format_args!("{}, for which the manuals of Micro Focus have no code", String::from_utf8_lossy(&event.text)))));
            }
            for ((place, _), text) in p.texts.iter().zip([&event.text, &event.namespace, &event.prefix]) {
                let room = self.span(place)?.len();
                let length = if self.kind(place).is_national() { national(text)?.len() } else { text.len() };
                if length > room {
                    return unsupported(format_args!("{length} characters in {}", self.name(place)));
                }
            }
            let is_end = event.kind == EventKind::EndOfInput;
            reading.events.push_back(event);
            if is_end {
                return Ok(());
            }
        }
    }
}

impl<E: Executes + ?Sized> Shared for E {}

/// The point about JSON-STATUS after a null for an item with INDICATING.
fn at_null_code(micro_focus: bool) -> &'static str {
    if micro_focus { "UXJ032" } else { "UXJ033" }
}

fn suppresses<P: Parts>(e: &Element<P>) -> bool {
    e.is_suppressed || !e.unless.is_empty() || e.items.iter().flatten().any(suppresses)
}

fn json_text<P: Parts>(shape: &Shape<P>, found: Found<P>, dialect: Dialect) -> Vec<u8> {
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
struct Filler<'m, 'u, E: Executes + ?Sized> {
    machine: &'m mut E,
    /// JSON-STATUS
    status: i128,
    /// As the manuals of Micro Focus have it, which do not have the codes 102, 103, 107 and 108,
    /// nor JSON-STATUS 4.
    micro_focus: bool,
    /// [`ParseJson::encoding`]
    encoding: Option<&'u str>,
    /// At least one item has a value.
    has_matches: bool,
    /// Where it is in the text, see [`Json::place`].
    path: Vec<usize>,
    /// The name of the pair which it is in.
    called: Option<String>,
    /// For WITH DETAIL.
    reasons: Vec<Reason>,
    indicating: Indicating,
    /// There was a null whose JSON-STATUS is not told ([`AtNull::AtUse`]).
    is_untold: bool,
    /// The decisions at the points of behaviour no manual settles.
    unsettled: &'u Unsettled,
}

/// [MF] Why JSON-STATUS or JSON-CODE has a code, for the messages of WITH DETAIL.
struct Reason {
    code: i128,
    name: String,
    path: Vec<usize>,
}

impl Reason {
    /// The text which the tables of JSON-STATUS (XFDxownIyb4srCaYz71Jpw) and JSON-CODE (fuBtLnZ~pzGPW_x~V7aQ5g of Visual COBOL
    /// 11.0) have for the code. No page tells whether an offset counts from 0 or 1 (UXJ030): here from 1, in bytes.
    fn message(&self, line: usize, text: &[u8]) -> String {
        let name = &self.name;
        let at = 1 + if self.code == 100 { Json::invalid_at(text) } else { Json::place(text, &self.path) };
        let what = match self.code {
            1 => format!("no JSON name matched {name}."),
            2 => format!("no data item matched JSON name {name}."),
            8 => format!("JSON array {name} at offset {at} had fewer elements than matching table."),
            16 => format!("JSON array {name} at offset {at} had more elements than matching table."),
            32 => format!("data item matching JSON name {name} was unmodified because of value null at offset {at}."),
            64 => format!("JSON array {name} included null at offset {at}, corresponding element unmodified."),
            128 => format!("SIZE ERROR during assignment to numeric item from JSON name {name} at offset {at}."),
            256 => format!("truncation during assignment from JSON name {name} at offset {at}."),
            100 => format!("JSON text invalid at offset {at}."),
            101 => "JSON text zero-length or entirely whitespace.".to_string(),
            104 => format!("JSON name/value pair with name {name} at offset {at} was incompatible with matching data item."),
            105 => format!("matching JSON name had value true or false at offset {at}."),
            106 => "no JSON name matched any data item. Target was unmodified.".to_string(),
            code => unreachable!("Micro Focus does not have the code {code}"),
        };
        format!("JSON PARSE on line {line}, {what}")
    }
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

impl<E: Executes + ?Sized> Filler<'_, '_, E> {
    /// A code of JSON-STATUS, by the name of the pair, or that of an item without a pair.
    fn counts(&mut self, code: i128, name: Option<&str>) {
        self.status |= code;
        self.because(code, name);
    }

    fn because(&mut self, code: i128, name: Option<&str>) {
        // The items of IBM have no messages here.
        if self.micro_focus {
            let name = name.or(self.called.as_deref()).unwrap_or_default().to_string();
            self.reasons.push(Reason { code, name, path: self.path.clone() });
        }
    }

    /// What JSON PARSE does with the text is not known: UXJ006, or UXJ024 for Micro Focus.
    fn unknown(&self, text: impl std::fmt::Display) -> Filled {
        let code = if self.micro_focus { "UXJ024" } else { "UXJ006" };
        Err(Wrong::Problem(Problem::Text(self.unsettled.refusal(code, format_args!("{text}, as it is not known what JSON PARSE does then")))))
    }

    /// A point which each of the two vendors has: that of Micro Focus, or that of IBM.
    fn refused(&self, codes: (&str, &str), place: impl std::fmt::Display) -> Filled {
        let code = if self.micro_focus { codes.0 } else { codes.1 };
        Err(Wrong::Problem(Problem::Text(self.unsettled.refusal(code, place))))
    }

    /// There is no value for the item, so no null was found for it, nor for those in it: their indicators say so.
    fn not_found(&mut self, e: &Element<E::Parts>, numbers: &mut Vec<usize>) -> Filled {
        if !has_indicator(e) {
            return Ok(());
        }
        let Some(table) = &e.occurs else { return self.not_found_in(e, numbers) };
        for i in 0..occurrences(self.machine, &e.name, table)? {
            numbers.push(i);
            let done = self.not_found_in(e, numbers);
            numbers.pop();
            done?;
        }
        Ok(())
    }

    /// The same for an occurrence.
    fn not_found_in(&mut self, e: &Element<E::Parts>, numbers: &mut Vec<usize>) -> Filled {
        self.indicate(e, false, numbers)?;
        e.items.iter().flatten().try_for_each(|i| self.not_found(i, numbers))
    }

    fn indicate(&mut self, e: &Element<E::Parts>, is_null: bool, numbers: &[usize]) -> Filled {
        for i in &e.indicators {
            let value = if is_null { i.flag.yes[0].0 } else { i.flag.no.expect("it has both") };
            self.machine.change(&i.place, numbers, |bytes| bytes[0] = value)?;
        }
        Ok(())
    }

    fn whole(&mut self, shape: &Shape<E::Parts>, json: &Json, numbers: &mut Vec<usize>) -> Filled {
        let e = &shape.element;
        if shape.is_omitted {
            return match (json, e.occurs.is_some()) {
                (Json::Array(_), true) | (Json::Object(_), false) => self.all(e, json, numbers),
                // There is no OCCURS.
                (Json::Array(_), false) => self.of_ibm(108, "JSON text which is an array"),
                _ => self.unknown(format_args!("JSON text which does not have what {} is", e.name)),
            };
        }
        match json {
            Json::Object(pairs) => self.object(std::slice::from_ref(e), &[], pairs, numbers),
            Json::Array(_) => self.of_ibm(108, "JSON text which is an array"),
            _ => self.unknown("JSON text which is neither an object nor an array"),
        }
    }

    fn object(&mut self, items: &[Element<E::Parts>], indicator_names: &[String], pairs: &[(String, Json)], numbers: &mut Vec<usize>) -> Filled {
        let is_for = |e: &Element<E::Parts>, name: &str| if e.is_exact { e.name == name } else { e.name.eq_ignore_ascii_case(name) };
        let mut had: Vec<(usize, &Json)> = Vec::new();
        let mut suppressed = Vec::new();
        for (at, (name, value)) in pairs.iter().enumerate() {
            let Some(i) = items.iter().position(|e| is_for(e, name)) else {
                // "Otherwise ignored by the parsing process, and should not be present in the JSON document" (rO5PKRtYxXpyRfrc_2cbqw
                // of Visual COBOL 11.0): no page tells what a text with it does.
                if !self.indicating.passes_names && indicator_names.iter().any(|n| n.eq_ignore_ascii_case(name)) {
                    return self.refused(("UXJ041", "UXJ042"), format_args!("{name} in the text, which is the name of an item which tells whether another one is null"));
                }
                self.counts(2, Some(name));
                continue;
            };
            if items[i].is_suppressed {
                if self.micro_focus {
                    // As if there was no such item (Appendix E of JSON PARSE).
                    self.counts(2, Some(name));
                    suppressed.push(i);
                    continue;
                }
                self.has_matches = true;
                continue;
            }
            match had.iter().find(|h| h.0 == i) {
                Some(_) if self.micro_focus => return self.unknown(format_args!("{name} twice in an object")),
                Some((_, before)) if *before == value => self.status |= 4,
                Some((_, Json::Number(_))) if matches!(value, Json::Number(_)) => {
                    return self.unknown(format_args!("two numbers for {name} which are written differently"));
                }
                Some(_) => return Err(Wrong::Code(103)),
                None => {
                    had.push((i, value));
                    self.path.push(at);
                    let outer = self.called.replace(name.clone());
                    // What is wrong in it keeps its place, for `because`.
                    self.all(&items[i], value, numbers)?;
                    self.called = outer;
                    self.path.pop();
                }
            }
        }
        for (i, e) in items.iter().enumerate().filter(|(_, e)| !is_all_suppressed(e)) {
            if !had.iter().any(|h| h.0 == i) {
                // "If no null value is found literal-3 is used" (rO5PKRtYxXpyRfrc_2cbqw).
                self.not_found(e, numbers)?;
                self.counts(1, Some(&e.name));
            }
        }
        // Its example only has a name for the item which is suppressed.
        if let Some(e) = items.iter().enumerate().find(|(i, e)| self.micro_focus && e.is_suppressed && !suppressed.contains(i)) {
            return self.unknown(format_args!("no name for {}, which SUPPRESS has", e.1.name));
        }
        Ok(())
    }

    /// A code which only IBM has.
    fn of_ibm(&self, code: i128, what: &str) -> Filled {
        match self.micro_focus {
            true => self.unknown(format_args!("{what}, for which the manuals of Micro Focus have no code")),
            false => Err(Wrong::Code(code)),
        }
    }

    /// The value of an item, with all of its occurrences.
    fn all(&mut self, e: &Element<E::Parts>, json: &Json, numbers: &mut Vec<usize>) -> Filled {
        let Some(table) = &e.occurs else { return self.one(e, json, numbers, false) };
        if *json == Json::Null && e.ignores_null && e.indicators.is_empty() && e.nulls.is_empty() {
            // IGNORING: the table stays as it is.
            self.has_matches = true;
            return self.not_found(e, numbers);
        }
        let Json::Array(values) = json else {
            return self.unknown(format_args!("a value for the table {} which is not an array", e.name));
        };
        let count = occurrences(self.machine, &e.name, table)?;
        match values.len().cmp(&count) {
            std::cmp::Ordering::Less => self.counts(8, None),
            std::cmp::Ordering::Greater => self.counts(16, None),
            std::cmp::Ordering::Equal => {}
        }
        self.has_matches = true;
        for (i, value) in values.iter().take(count).enumerate() {
            numbers.push(i);
            self.path.push(i);
            let done = self.one(e, value, numbers, true);
            numbers.pop();
            done?;
            self.path.pop();
        }
        if values.len() < count && has_indicator(e) {
            if !self.indicating.fills_missing {
                return self.refused(("UXJ034", "UXJ035"), format_args!("an array for {} with fewer values than the table has occurrences, for which there is INDICATING", e.name));
            }
            for i in values.len()..count {
                numbers.push(i);
                let done = self.not_found_in(e, numbers);
                numbers.pop();
                done?;
            }
        }
        Ok(())
    }

    fn one(&mut self, e: &Element<E::Parts>, json: &Json, numbers: &mut Vec<usize>, in_table: bool) -> Filled {
        // That the item is there comes first.
        self.machine.length_of(&e.place, numbers)?;
        if *json == Json::Null {
            self.has_matches = true;
            if let Some(f) = e.nulls.first() {
                // Before the indicators, one of which can be in it.
                let kind = self.machine.kind(&e.place).clone();
                self.machine.change(&e.place, numbers, |bytes| move_to(&kind, bytes, Source::Figurative(f)))??;
            } else if !e.indicators.is_empty() && self.indicating.at_null != AtNull::Counted {
                if self.indicating.at_null == AtNull::AtOnce {
                    return self.refused(("UXJ032", "UXJ033"), format_args!("a null for {}, which has INDICATING, where JSON-STATUS or a message of WITH DETAIL depends on it", e.name));
                }
                self.is_untold |= self.indicating.at_null == AtNull::AtUse;
            } else if !e.indicators.is_empty() || !e.ignores_null {
                self.counts(if in_table { 64 } else { 32 }, None);
            }
            // Nothing was found for the items in it.
            e.items.iter().flatten().try_for_each(|i| self.not_found(i, numbers))?;
            return self.indicate(e, true, numbers);
        }
        self.indicate(e, false, numbers)?;
        if let Some(items) = &e.items {
            let Json::Object(pairs) = json else { return Err(Wrong::Code(104)) };
            return self.object(items, &e.indicator_names, pairs, numbers);
        }
        self.has_matches = true;
        match json {
            Json::Boolean(b) => {
                let Some(flag) = &e.boolean else { return Err(Wrong::Code(if self.micro_focus { 105 } else { 107 })) };
                let value = if *b { flag.yes[0].0 } else { flag.no.expect("it has both") };
                self.machine.change(&e.place, numbers, |bytes| bytes[0] = value)?;
                Ok(())
            }
            Json::Number(n) => self.number(e, n, numbers),
            Json::Text(t) => self.text(e, t, numbers),
            Json::Array(_) | Json::Object(_) => Err(Wrong::Code(104)),
            Json::Null => unreachable!("was before"),
        }
    }

    fn number(&mut self, e: &Element<E::Parts>, text: &str, numbers: &[usize]) -> Filled {
        let (mantissa, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
        let is_integer = !text.contains(['.', 'e', 'E']);
        let exponent = exponent.parse::<i32>().ok().filter(|n| n.abs() <= 400);
        let (Some(mut value), Some(exponent)) = (Decimal::parse(mantissa), exponent) else {
            return Err(Wrong::Problem(Problem::Text(format!("not supported: the number {text} in JSON, as it has so many digits"))));
        };
        value.scale -= exponent;
        if !is_numeric(self.machine.kind(&e.place)) {
            if self.micro_focus {
                return self.unknown(format_args!("a number for {}, which is not numeric", e.name));
            }
            if !is_integer || e.is_alphabetic {
                return Err(Wrong::Code(104));
            }
            // As MOVE does it with an integer: without its sign.
            return self.characters(e, text.trim_start_matches('-').as_bytes(), numbers);
        }
        self.numeric(e, value, numbers)
    }

    fn text(&mut self, e: &Element<E::Parts>, text: &str, numbers: &[usize]) -> Filled {
        if !is_numeric(self.machine.kind(&e.place)) {
            return self.characters(e, text.as_bytes(), numbers);
        }
        if text.is_empty() || !text.bytes().all(|c| c.is_ascii_digit()) {
            return Err(Wrong::Code(104));
        }
        match Decimal::parse(text) {
            Some(n) => self.numeric(e, n, numbers),
            None => Err(Wrong::Problem(Problem::Text(format!("not supported: the number {text} in JSON, as it has so many digits")))),
        }
    }

    fn numeric(&mut self, e: &Element<E::Parts>, value: Decimal, numbers: &[usize]) -> Filled {
        let kind = self.machine.kind(&e.place).clone();
        let put = |bytes: &mut [u8], checked| match &kind {
            Kind::Number(n) => Ok(n.put(bytes, Exact::from(value), false, checked)),
            Kind::Floating(f) => f.put_moved(bytes, &value.into()).map(|_| true),
            Kind::Edited(x) => Ok(x.put(bytes, Exact::from(value), false, checked)),
            Kind::NationalEdited(x) => Ok(x.put_national(bytes, Exact::from(value), false, checked)),
            _ => unreachable!("is a number"),
        };
        let is_exact = self.machine.change(&e.place, numbers, |bytes| -> Result<bool, Wrong> {
            if !put(bytes, true)? {
                put(bytes, false)?;
                return Ok(false);
            }
            Ok(true)
        })??;
        if !is_exact {
            self.counts(128, None);
        }
        Ok(())
    }

    /// Characters other than ASCII for an alphanumeric item, which are UTF-8 in the text (UXJ029).
    fn encoded(&self, e: &Element<E::Parts>, text: &[u8]) -> Result<Vec<u8>, Wrong> {
        let place = format!("characters other than ASCII for {} in JSON", e.name);
        let Some(encoding) = self.encoding else {
            let text = if self.micro_focus { self.unsettled.refusal("UXJ029", place) } else { format!("not supported: {place}") };
            return Err(Wrong::Problem(Problem::Text(text)));
        };
        let characters = String::from_utf8_lossy(text);
        cobaltite_core::util::encode_with(&characters, Some(encoding))
            .map_err(|c| Wrong::Problem(Problem::Text(format!("not supported: the character {c} (U+{:04X}) for {} in JSON, which has no code of its own in {encoding}, the encoding of the source", u32::from(c), e.name))))
    }

    fn characters(&mut self, e: &Element<E::Parts>, text: &[u8], numbers: &[usize]) -> Filled {
        let kind = self.machine.kind(&e.place).clone();
        let is_national = kind.is_national();
        let encoded = if text.is_ascii() || is_national { Vec::new() } else { self.encoded(e, text)? };
        let text = if encoded.is_empty() { text } else { &encoded };
        let wide = if is_national { national(text)? } else { Vec::new() };
        let (source, length) = match is_national {
            true => (Source::National(&wide), wide.len() / 2),
            false => (Source::Text(text), text.len()),
        };
        let room = self.machine.length_of(&e.place, numbers)?;
        let size = match &kind {
            Kind::Edited(x) | Kind::NationalEdited(x) => x.places(),
            _ if is_national => room / 2,
            _ => room,
        };
        if length > size {
            self.counts(256, None);
        }
        self.machine.change(&e.place, numbers, |bytes| move_to(&kind, bytes, source))??;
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

fn is_all_suppressed<P: Parts>(e: &Element<P>) -> bool {
    e.is_suppressed || e.items.as_ref().is_some_and(|i| i.iter().all(is_all_suppressed))
}

fn has_indicator<P: Parts>(e: &Element<P>) -> bool {
    !e.indicators.is_empty() || e.items.iter().flatten().any(has_indicator)
}
