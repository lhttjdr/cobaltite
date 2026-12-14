//! XML documents: what is in one, event after event, by XML 1.0 and Namespaces in XML
//! 1.0; and writing text as XML GENERATE does.
//!
//! A document can come in segments. Events are those of XML PARSE of IBM with
//! `XMLPARSE(XMLSS)`. What is not well formed is told by a text, except where the code
//! for it is known, see [`Event::exception`].

use std::collections::VecDeque;

use crate::json::Dialect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    StartOfDocument,
    VersionInformation,
    EncodingDeclaration,
    StandaloneDeclaration,
    DocumentTypeDeclaration,
    StartOfElement,
    NamespaceDeclaration,
    AttributeName,
    AttributeCharacters,
    ContentCharacters,
    StartOfCdata,
    EndOfCdata,
    Comment,
    InstructionTarget,
    InstructionData,
    UnresolvedReference,
    EndOfElement,
    /// It goes on after [`Xml::more`] or [`Xml::finish`].
    EndOfInput,
    EndOfDocument,
    Exception,
}

impl EventKind {
    /// What XML-EVENT has.
    pub fn name(self) -> &'static str {
        match self {
            EventKind::StartOfDocument => "START-OF-DOCUMENT",
            EventKind::VersionInformation => "VERSION-INFORMATION",
            EventKind::EncodingDeclaration => "ENCODING-DECLARATION",
            EventKind::StandaloneDeclaration => "STANDALONE-DECLARATION",
            EventKind::DocumentTypeDeclaration => "DOCUMENT-TYPE-DECLARATION",
            EventKind::StartOfElement => "START-OF-ELEMENT",
            EventKind::NamespaceDeclaration => "NAMESPACE-DECLARATION",
            EventKind::AttributeName => "ATTRIBUTE-NAME",
            EventKind::AttributeCharacters => "ATTRIBUTE-CHARACTERS",
            EventKind::ContentCharacters => "CONTENT-CHARACTERS",
            EventKind::StartOfCdata => "START-OF-CDATA-SECTION",
            EventKind::EndOfCdata => "END-OF-CDATA-SECTION",
            EventKind::Comment => "COMMENT",
            EventKind::InstructionTarget => "PROCESSING-INSTRUCTION-TARGET",
            EventKind::InstructionData => "PROCESSING-INSTRUCTION-DATA",
            EventKind::UnresolvedReference => "UNRESOLVED-REFERENCE",
            EventKind::EndOfElement => "END-OF-ELEMENT",
            EventKind::EndOfInput => "END-OF-INPUT",
            EventKind::EndOfDocument => "END-OF-DOCUMENT",
            EventKind::Exception => "EXCEPTION",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub kind: EventKind,
    pub text: Vec<u8>,
    pub namespace: Vec<u8>,
    pub prefix: Vec<u8>,
    /// For characters: whether these are the last ones.
    pub is_complete: Option<bool>,
    /// The code of an exception, and whether the document cannot be read on after it.
    pub exception: Option<(i32, bool)>,
}

/// An end tag with another name than the start tag.
const NAME_MISMATCH: i32 = 0x000C_3035;
/// The prefix of an attribute, or of an element, is not declared.
const ATTRIBUTE_PREFIX: i32 = 0x0004_0800;
const ELEMENT_PREFIX: i32 = 0x0004_0801;

const XML: &[u8] = b"http://www.w3.org/XML/1998/namespace";
const XMLNS: &[u8] = b"http://www.w3.org/2000/xmlns/";

impl Event {
    fn new(kind: EventKind, text: &[u8]) -> Event {
        Event { kind, text: text.into(), namespace: Vec::new(), prefix: Vec::new(), is_complete: None, exception: None }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Start,
    /// There can be an XML declaration.
    Declaration,
    Prolog,
    Content,
    Cdata,
    /// After the root element.
    Epilog,
    Done,
}

/// An element which was not ended yet.
struct Open {
    name: Vec<u8>,
    /// How many of [`Xml::declared`] there were before it.
    declared: usize,
}

/// The reader of one document.
pub struct Xml {
    /// What was not read of the segment before, and then the current one.
    text: Vec<u8>,
    at: usize,
    /// Where the current segment starts.
    segment: usize,
    /// There is no other segment.
    is_last: bool,
    stage: Stage,
    events: VecDeque<Event>,
    open: Vec<Open>,
    /// Prefixes and their namespaces, the innermost last.
    declared: Vec<(Vec<u8>, Vec<u8>)>,
    standalone: Option<bool>,
    has_type: bool,
    /// Characters were split by the end of a segment, and go on.
    is_split: bool,
    /// How many `]` there are right before.
    brackets: usize,
    /// The text is in UTF-8 for certain. If not, only what is ASCII can be read.
    is_unicode: bool,
}

/// Why it cannot be read: what is not well formed, or not supported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    NotWellFormed(String),
    NotSupported(String),
}

type Read<T> = Result<T, Stop>;

fn wrong<T>(text: impl Into<String>) -> Read<T> {
    Err(Stop::NotWellFormed(text.into()))
}

fn unsupported<T>(text: impl Into<String>) -> Read<T> {
    Err(Stop::NotSupported(text.into()))
}

fn shown(text: &[u8]) -> String {
    String::from_utf8_lossy(text).into_owned()
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r')
}

/// `None` for characters other than ASCII.
fn is_name_character(c: u8, is_first: bool) -> Option<bool> {
    match c {
        b'A'..=b'Z' | b'a'..=b'z' | b'_' | b':' => Some(true),
        b'0'..=b'9' | b'-' | b'.' => Some(!is_first),
        0x80.. => None,
        _ => Some(false),
    }
}

/// Whether it is a name without a colon. `None` if it has characters other than ASCII.
pub fn is_local_name(name: &[u8]) -> Option<bool> {
    let mut is_name = !name.is_empty();
    for (i, &c) in name.iter().enumerate() {
        is_name &= is_name_character(c, i == 0)? && c != b':';
    }
    Some(is_name)
}

/// Whether GnuCOBOL takes a text for the URI of a namespace. `None` if this was not
/// found out with cobc 3.2.
pub fn is_namespace(text: &[u8]) -> Option<bool> {
    let is_hexadecimal = |i: usize| text.get(i).is_some_and(u8::is_ascii_hexdigit);
    let is_valid = |(i, c): (usize, &u8)| match c {
        b'%' => is_hexadecimal(i + 1) && is_hexadecimal(i + 2),
        _ => c.is_ascii_alphanumeric() || b"!#$()*+,-./:;=?@_~&".contains(c),
    };
    if text.is_empty() || !text.iter().enumerate().all(is_valid) {
        // An apostrophe was not tried.
        return (!text.contains(&b'\'')).then_some(false);
    }
    let end = text.iter().position(|c| b"/?#".contains(c)).unwrap_or(text.len());
    let scheme = text[..end].iter().position(|c| *c == b':').map(|i| &text[..i]);
    let is_scheme = |s: &[u8]| s.first().is_some_and(u8::is_ascii_alphabetic) && s.iter().all(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c));
    let rest = &text[scheme.map_or(0, |s| s.len() + 1)..];
    let has_port = rest.starts_with(b"//") && rest[2..].iter().take_while(|c| !b"/?#".contains(c)).any(|c| *c == b':');
    let is_usual = scheme.is_none_or(is_scheme) && !has_port && text.iter().filter(|c| **c == b'#').count() <= 1;
    is_usual.then_some(true)
}

/// Whether XML 1.0 can have a character.
fn is_character(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..)
}

/// The end of a line is always one LF.
fn with_line_ends(text: &[u8]) -> Vec<u8> {
    let ends = |i: usize| text[i] == b'\r' && text.get(i + 1) == Some(&b'\n');
    (0..text.len()).filter(|&i| !ends(i)).map(|i| if text[i] == b'\r' { b'\n' } else { text[i] }).collect()
}

/// The name before the colon, or nothing, and the one after it.
fn split_name(name: &[u8]) -> Read<(&[u8], &[u8])> {
    let (prefix, local) = match name.iter().position(|c| *c == b':') {
        Some(i) => (&name[..i], &name[i + 1..]),
        None => (&name[..0], name),
    };
    let is_valid = (prefix.is_empty() && !name.contains(&b':')) || is_local_name(prefix) == Some(true);
    match is_valid && is_local_name(local) == Some(true) {
        true => Ok((prefix, local)),
        false => wrong(format!("{} is not a qualified name", shown(name))),
    }
}

fn find(text: &[u8], what: &[u8]) -> Option<usize> {
    text.windows(what.len()).position(|w| w == what)
}

/// Reads what is inside of a tag or a declaration.
struct Inside<'a> {
    text: &'a [u8],
    at: usize,
}

impl<'a> Inside<'a> {
    fn new(text: &'a [u8]) -> Inside<'a> {
        Inside { text, at: 0 }
    }

    fn is_empty(&self) -> bool {
        self.at == self.text.len()
    }

    fn spaces(&mut self) -> bool {
        let start = self.at;
        while self.text.get(self.at).is_some_and(|c| is_space(*c)) {
            self.at += 1;
        }
        self.at > start
    }

    fn takes(&mut self, what: &[u8]) -> bool {
        let is_it = self.text[self.at..].starts_with(what);
        self.at += if is_it { what.len() } else { 0 };
        is_it
    }

    fn name(&mut self) -> Read<&'a [u8]> {
        let start = self.at;
        while let Some(&c) = self.text.get(self.at) {
            match is_name_character(c, self.at == start) {
                Some(true) => self.at += 1,
                Some(false) => break,
                None => return unsupported("names with characters other than ASCII"),
            }
        }
        if self.at == start { wrong("a name is missing") } else { Ok(&self.text[start..self.at]) }
    }

    /// What is between quotation marks or apostrophes.
    fn literal(&mut self) -> Read<&'a [u8]> {
        let rest = &self.text[self.at..];
        let Some(&quote) = rest.first().filter(|c| matches!(c, b'"' | b'\'')) else {
            return wrong("a value is not in quotation marks");
        };
        let Some(length) = rest[1..].iter().position(|c| *c == quote) else { return wrong("a value has no end") };
        self.at += length + 2;
        Ok(&rest[1..length + 1])
    }

    /// ` = "value"`
    fn value(&mut self) -> Read<&'a [u8]> {
        self.spaces();
        if !self.takes(b"=") {
            return wrong("a value is missing");
        }
        self.spaces();
        self.literal()
    }
}

/// Where the `>` of a tag or declaration is, or else whether the text ends in a value.
/// Fails at the character `not`, if that is outside of a value.
fn end_of_tag(text: &[u8], not: u8) -> Result<Result<usize, bool>, ()> {
    let mut quote = None;
    for (i, &c) in text.iter().enumerate().skip(1) {
        match (quote, c) {
            (None, b'>') => return Ok(Ok(i)),
            (None, b'"' | b'\'') => quote = Some(c),
            (None, c) if c == not => return Err(()),
            (Some(q), c) if q == c => quote = None,
            _ => {}
        }
    }
    Ok(Err(quote.is_some()))
}

impl Xml {
    pub fn new(segment: &[u8], is_unicode: bool) -> Xml {
        Xml {
            text: segment.into(),
            at: 0,
            segment: 0,
            is_last: false,
            stage: Stage::Start,
            events: VecDeque::new(),
            open: Vec::new(),
            declared: vec![(b"xml".into(), XML.into())],
            standalone: None,
            has_type: false,
            is_split: false,
            brackets: 0,
            is_unicode,
        }
    }

    /// The next segment, after [`EventKind::EndOfInput`].
    pub fn more(&mut self, segment: &[u8]) {
        self.text.drain(..self.at);
        self.segment = self.text.len();
        self.text.extend(segment);
        self.at = 0;
    }

    /// There are no more segments.
    pub fn finish(&mut self) {
        self.is_last = true;
    }

    /// `None` after the end of the document.
    pub fn next_event(&mut self) -> Read<Option<Event>> {
        while self.events.is_empty() {
            if self.stage == Stage::Done {
                return Ok(None);
            }
            if !self.read()? {
                if self.is_last {
                    return wrong("the document is not complete");
                }
                self.tell(EventKind::EndOfInput, b"");
            }
        }
        Ok(self.events.pop_front())
    }

    fn tell(&mut self, kind: EventKind, text: &[u8]) {
        self.events.push_back(Event::new(kind, text));
    }

    /// Reads on. Not if it needs another segment for that.
    fn read(&mut self) -> Read<bool> {
        match self.stage {
            Stage::Start => {
                self.tell(EventKind::StartOfDocument, b"");
                self.stage = Stage::Declaration;
                Ok(true)
            }
            Stage::Declaration => self.declaration(),
            Stage::Prolog | Stage::Epilog => {
                while self.text.get(self.at).is_some_and(|c| is_space(*c)) {
                    self.at += 1;
                }
                match self.text.get(self.at) {
                    None if self.stage == Stage::Epilog => {
                        self.tell(EventKind::EndOfDocument, b"");
                        self.stage = Stage::Done;
                        Ok(true)
                    }
                    None => Ok(false),
                    Some(b'<') => self.markup(),
                    Some(_) => wrong("there is text outside of the root element"),
                }
            }
            Stage::Content if !self.is_split && self.text.get(self.at) == Some(&b'<') => self.markup(),
            Stage::Content | Stage::Cdata => self.characters(),
            Stage::Done => Ok(true),
        }
    }

    /// `<?xml version="1.0"?>`
    fn declaration(&mut self) -> Read<bool> {
        const START: &[u8] = b"<?xml";
        if self.text.starts_with(&[0xEF, 0xBB, 0xBF]) {
            return unsupported("a byte order mark");
        }
        if START.starts_with(&self.text) && !self.is_last {
            return Ok(false);
        }
        if !self.text.starts_with(START) || !self.text.get(START.len()).is_some_and(|c| is_space(*c)) {
            self.stage = Stage::Prolog;
            return Ok(true);
        }
        let Some(length) = find(&self.text, b"?>") else { return Ok(false) };
        let text = self.text[START.len()..length].to_vec();
        let mut inside = Inside::new(&text);
        let mut had = 0;
        while inside.spaces() && !inside.is_empty() {
            let name = inside.name()?;
            let value = inside.value()?;
            let (place, kind) = match name {
                b"version" => (1, EventKind::VersionInformation),
                b"encoding" => (2, EventKind::EncodingDeclaration),
                b"standalone" => (3, EventKind::StandaloneDeclaration),
                _ => return wrong(format!("{} is in the XML declaration", shown(name))),
            };
            if place <= had || had == 0 && place > 1 {
                return wrong("the XML declaration does not have its parts in order");
            }
            had = place;
            match (place, value) {
                (1, b"1.0") => {}
                (1, _) => return unsupported(format!("version {} of XML", shown(value))),
                (2, v) => {
                    let is_name = v.first().is_some_and(u8::is_ascii_alphabetic)
                        && v.iter().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(c));
                    if !is_name {
                        return wrong("this is not the name of an encoding");
                    }
                }
                (_, b"yes") => self.standalone = Some(true),
                (_, b"no") => self.standalone = Some(false),
                _ => return wrong("standalone is neither yes nor no"),
            }
            self.tell(kind, value);
        }
        if !inside.is_empty() || had == 0 {
            return wrong("the XML declaration is not valid");
        }
        self.stage = Stage::Prolog;
        self.at = length + 2;
        Ok(true)
    }

    /// Something which starts with `<`.
    fn markup(&mut self) -> Read<bool> {
        const COMMENT: &[u8] = b"<!--";
        const CDATA: &[u8] = b"<![CDATA[";
        const TYPE: &[u8] = b"<!DOCTYPE";
        let rest = self.text[self.at..].to_vec();
        let is_outside = self.stage != Stage::Content;
        let is_cut = |what: &[u8]| rest.len() < what.len() && what.starts_with(&rest);
        if rest.len() < 2 || [COMMENT, CDATA, TYPE].into_iter().any(is_cut) {
            return Ok(false);
        }
        match rest[1] {
            b'!' if rest.starts_with(COMMENT) => self.comment(&rest),
            b'!' if rest.starts_with(CDATA) && !is_outside => {
                self.tell(EventKind::StartOfCdata, b"");
                self.stage = Stage::Cdata;
                self.at += CDATA.len();
                Ok(true)
            }
            b'!' if rest.starts_with(TYPE) && self.stage == Stage::Prolog => self.document_type(&rest),
            b'!' => wrong("there is a declaration here"),
            b'?' => self.instruction(&rest),
            b'/' if is_outside => wrong("there is an end tag without a start tag"),
            _ if self.stage == Stage::Epilog => wrong("there is more than one root element"),
            _ => match end_of_tag(&rest, b'<') {
                Err(()) => wrong("there is a < in a tag"),
                Ok(Err(true)) if !self.is_last => unsupported("the end of a segment within the value of an attribute"),
                Ok(Err(_)) => Ok(false),
                Ok(Ok(end)) if rest[1] == b'/' => self.end_tag(&rest[2..end], end + 1),
                Ok(Ok(end)) => self.start_tag(&rest[1..end], end + 1),
            },
        }
    }

    fn checked(&self, text: &[u8]) -> Read<()> {
        match std::str::from_utf8(text) {
            Err(_) => wrong("there are bytes which are not characters in UTF-8"),
            Ok(t) if !t.chars().all(is_character) => wrong("there are characters which XML cannot have"),
            Ok(t) if !t.is_ascii() && !self.is_unicode => {
                unsupported("characters other than ASCII without ENCODING 1208, as it is not known which code page they are of")
            }
            Ok(_) => Ok(()),
        }
    }

    fn comment(&mut self, rest: &[u8]) -> Read<bool> {
        let inner = &rest[4..];
        match find(inner, b"--") {
            Some(end) => match inner.get(end + 2) {
                Some(b'>') => {
                    self.checked(&inner[..end])?;
                    self.tell(EventKind::Comment, &with_line_ends(&inner[..end]));
                    self.at += 4 + end + 3;
                    Ok(true)
                }
                None => Ok(false),
                Some(_) => wrong("there is -- in a comment"),
            },
            None if inner.is_empty() || self.is_last => Ok(false),
            None => unsupported("the end of a segment within a comment"),
        }
    }

    fn instruction(&mut self, rest: &[u8]) -> Read<bool> {
        let Some(end) = find(&rest[2..], b"?>").map(|e| e + 2) else {
            let in_target = !rest.iter().any(|c| is_space(*c));
            return if in_target || self.is_last { Ok(false) } else { unsupported("the end of a segment within a processing instruction") };
        };
        self.checked(&rest[2..end])?;
        let mut inside = Inside::new(&rest[2..end]);
        let target = inside.name()?;
        if target.eq_ignore_ascii_case(b"xml") {
            return wrong("there is an XML declaration which is not at the start");
        }
        if target.contains(&b':') {
            return wrong("there is a colon in the target of a processing instruction");
        }
        if !inside.spaces() && !inside.is_empty() {
            return wrong("there is no space after the target of a processing instruction");
        }
        self.tell(EventKind::InstructionTarget, target);
        if !inside.is_empty() {
            self.tell(EventKind::InstructionData, &with_line_ends(&inside.text[inside.at..]));
        }
        self.at += end + 2;
        Ok(true)
    }

    fn document_type(&mut self, rest: &[u8]) -> Read<bool> {
        if self.has_type {
            return wrong("there is more than one document type declaration");
        }
        let end = match end_of_tag(rest, b'[') {
            Err(()) => return unsupported("a document type declaration with declarations in it"),
            Ok(Err(true)) if !self.is_last => return unsupported("the end of a segment within a document type declaration"),
            Ok(Err(_)) => return Ok(false),
            Ok(Ok(end)) => end,
        };
        self.checked(&rest[..end])?;
        let mut inside = Inside::new(&rest[9..end]);
        if !inside.spaces() {
            return wrong("there is no space after DOCTYPE");
        }
        let name = inside.name()?;
        split_name(name)?;
        if inside.spaces() && !inside.is_empty() {
            let is_public = inside.takes(b"PUBLIC");
            if !is_public && !inside.takes(b"SYSTEM") {
                return wrong("the document type declaration is not valid");
            }
            // The public identifier, and that of the system.
            for is_name in [true, false].into_iter().skip(!is_public as usize) {
                if !inside.spaces() {
                    return wrong("the document type declaration is not valid");
                }
                let literal = inside.literal()?;
                let is_valid = |c: &u8| c.is_ascii_alphanumeric() || b" \r\n-'()+,./:=?;!*#@$_%".contains(c);
                if is_name && !literal.iter().all(is_valid) {
                    return wrong("the public identifier is not valid");
                }
            }
            inside.spaces();
        }
        if !inside.is_empty() {
            return wrong("the document type declaration is not valid");
        }
        self.has_type = true;
        self.tell(EventKind::DocumentTypeDeclaration, name);
        self.at += end + 1;
        Ok(true)
    }

    /// `None` if a prefix is not declared.
    fn namespace_of(&self, prefix: &[u8]) -> Option<Vec<u8>> {
        self.declared.iter().rev().find(|d| d.0 == prefix).map(|d| d.1.clone())
    }

    /// `length`: that of the whole tag.
    fn start_tag(&mut self, text: &[u8], length: usize) -> Read<bool> {
        self.checked(text)?;
        let (text, is_empty) = match text.strip_suffix(b"/") {
            Some(text) => (text, true),
            None => (text, false),
        };
        let mut inside = Inside::new(text);
        let name = inside.name()?;
        let mut attributes: Vec<(&[u8], Vec<u8>)> = Vec::new();
        while inside.spaces() && !inside.is_empty() {
            let name = inside.name()?;
            let value = self.attribute_value(inside.value()?)?;
            if attributes.iter().any(|a| a.0 == name) {
                return wrong(format!("there is more than one attribute {}", shown(name)));
            }
            attributes.push((name, value));
        }
        if !inside.is_empty() {
            return wrong(format!("the tag of {} is not valid", shown(name)));
        }
        let open = Open { name: name.into(), declared: self.declared.len() };
        let mut declarations = Vec::new();
        let mut others = Vec::new();
        for (name, value) in attributes {
            let (prefix, local) = split_name(name)?;
            let of: &[u8] = match (prefix, local) {
                (b"", b"xmlns") => b"",
                (b"xmlns", local) => local,
                _ => {
                    others.push((prefix, local, value));
                    continue;
                }
            };
            let is_xml = of == b"xml";
            if of == b"xmlns" || value == XMLNS || is_xml != (value == XML) || value.is_empty() && !of.is_empty() {
                return wrong(format!("{} cannot be declared like this", shown(name)));
            }
            declarations.push(Event { namespace: value.clone(), prefix: of.into(), ..Event::new(EventKind::NamespaceDeclaration, b"") });
            self.declared.push((of.into(), value));
        }
        let (prefix, local) = split_name(name)?;
        if prefix == b"xmlns" {
            return wrong("an element has the prefix xmlns");
        }
        let warning = |code, name: &[u8]| Event { exception: Some((code, false)), ..Event::new(EventKind::Exception, name) };
        let namespace = self.namespace_of(prefix);
        if namespace.is_none() && !prefix.is_empty() {
            self.events.push_back(warning(ELEMENT_PREFIX, name));
        }
        let element = Event { namespace: namespace.unwrap_or_default(), prefix: prefix.into(), ..Event::new(EventKind::StartOfElement, local) };
        self.events.push_back(element.clone());
        self.events.extend(declarations);
        let mut had: Vec<(Vec<u8>, &[u8])> = Vec::new();
        for (prefix, local, value) in others {
            // The default namespace is not for attributes.
            let namespace = if prefix.is_empty() { None } else { self.namespace_of(prefix) };
            match &namespace {
                Some(n) if had.iter().any(|h| h.0 == *n && h.1 == local) => {
                    return wrong(format!("there is more than one attribute {} of the same namespace", shown(local)));
                }
                Some(n) => had.push((n.clone(), local)),
                None if prefix.is_empty() => {}
                None => self.events.push_back(warning(ATTRIBUTE_PREFIX, &[prefix, b":", local].concat())),
            }
            let name = Event { namespace: namespace.unwrap_or_default(), prefix: prefix.into(), ..Event::new(EventKind::AttributeName, local) };
            self.events.push_back(name);
            self.events.push_back(Event { is_complete: Some(true), ..Event::new(EventKind::AttributeCharacters, &value) });
        }
        self.at += length;
        if is_empty {
            self.events.push_back(Event { kind: EventKind::EndOfElement, ..element });
            self.declared.truncate(open.declared);
        } else {
            self.open.push(open);
        }
        self.stage = if self.open.is_empty() { Stage::Epilog } else { Stage::Content };
        Ok(true)
    }

    fn end_tag(&mut self, text: &[u8], length: usize) -> Read<bool> {
        self.checked(text)?;
        let mut inside = Inside::new(text);
        let name = inside.name()?;
        inside.spaces();
        if !inside.is_empty() {
            return wrong(format!("the end tag of {} is not valid", shown(name)));
        }
        let open = self.open.pop().expect("it is in an element");
        self.at += length;
        if open.name != name {
            let so_far = Event::new(EventKind::Exception, &self.text[self.segment..self.at]);
            self.events.push_back(Event { exception: Some((NAME_MISMATCH, true)), ..so_far });
            self.stage = Stage::Done;
            return Ok(true);
        }
        let (prefix, local) = split_name(name)?;
        let namespace = self.namespace_of(prefix).unwrap_or_default();
        self.events.push_back(Event { namespace, prefix: prefix.into(), ..Event::new(EventKind::EndOfElement, local) });
        self.declared.truncate(open.declared);
        if self.open.is_empty() {
            self.stage = Stage::Epilog;
        }
        Ok(true)
    }

    /// With spaces for the characters which end lines, and for tabs.
    fn attribute_value(&self, text: &[u8]) -> Read<Vec<u8>> {
        let text = with_line_ends(text);
        let mut out = Vec::new();
        let mut at = 0;
        while let Some(&c) = text.get(at) {
            at += 1;
            match c {
                b'<' => return wrong("there is a < in the value of an attribute"),
                b'\t' | b'\n' => out.push(b' '),
                b'&' => {
                    let Some(length) = text[at..].iter().position(|c| *c == b';') else {
                        return wrong("there is a & which is not for a reference");
                    };
                    match self.reference(&text[at..at + length])? {
                        Some(c) => out.extend(c),
                        None => return wrong(format!("the entity {} is not declared", shown(&text[at..at + length]))),
                    }
                    at += length + 1;
                }
                _ => out.push(c),
            }
        }
        Ok(out)
    }

    /// What is between `&` and `;`. `None` for an entity which is not declared.
    fn reference(&self, name: &[u8]) -> Read<Option<Vec<u8>>> {
        let Some(number) = name.strip_prefix(b"#") else {
            let c = match name {
                b"amp" => b'&',
                b"lt" => b'<',
                b"gt" => b'>',
                b"apos" => b'\'',
                b"quot" => b'"',
                _ => {
                    let mut inside = Inside::new(name);
                    inside.name()?;
                    return if inside.is_empty() { Ok(None) } else { wrong("there is a & which is not for a reference") };
                }
            };
            return Ok(Some(vec![c]));
        };
        let (digits, base) = match number.strip_prefix(b"x") {
            Some(digits) => (digits, 16),
            None => (number, 10),
        };
        let mut code = Some(0u32).filter(|_| !digits.is_empty());
        for &d in digits {
            let Some(d) = (d as char).to_digit(base) else { return wrong("this is not a reference to a character") };
            code = code.and_then(|c| c.checked_mul(base)?.checked_add(d));
        }
        let Some(c) = code.and_then(char::from_u32).filter(|c| is_character(*c)) else {
            return wrong("there is a reference to a character which XML cannot have");
        };
        let text = c.to_string().into_bytes();
        self.checked(&text)?;
        Ok(Some(text))
    }

    /// The content of an element, or of a CDATA section, up to the next markup.
    fn characters(&mut self) -> Read<bool> {
        let is_cdata = self.stage == Stage::Cdata;
        let start = self.at;
        if start == self.text.len() {
            return Ok(false);
        }
        let mut out = Vec::new();
        let mut reference = None;
        let mut at = start;
        // Whether there is markup after them, or a reference which is told.
        let is_end = loop {
            let Some(&c) = self.text.get(at) else { break false };
            match c {
                b']' => {
                    self.brackets += 1;
                    at += 1;
                    out.push(c);
                    continue;
                }
                b'>' if self.brackets >= 2 && is_cdata => {
                    // Those were not characters.
                    out.truncate(out.len() - 2);
                    break true;
                }
                b'>' if self.brackets >= 2 => return wrong("there is ]]> in the content of an element"),
                b'<' if !is_cdata => break true,
                b'&' if !is_cdata => {
                    let Some(length) = self.text[at..].iter().position(|c| *c == b';') else {
                        return match self.is_last {
                            true => wrong("there is a & which is not for a reference"),
                            false => unsupported("the end of a segment after a &"),
                        };
                    };
                    let name = self.text[at + 1..at + length].to_vec();
                    at += length;
                    match self.reference(&name)? {
                        Some(c) => out.extend(c),
                        None if self.has_type && self.standalone == Some(false) => {
                            reference = Some(name);
                            break true;
                        }
                        None => return wrong(format!("the entity {} is not declared", shown(&name))),
                    }
                }
                b'\r' => match self.text.get(at + 1) {
                    Some(b'\n') => {}
                    None if !self.is_last => return unsupported("the end of a segment after a carriage return"),
                    _ => out.push(b'\n'),
                },
                0x80.. => {
                    let length = match c {
                        0xF0.. => 4,
                        0xE0.. => 3,
                        _ => 2,
                    };
                    let part = &self.text[at..self.text.len().min(at + length)];
                    if part.len() < length && !self.is_last {
                        break false;
                    }
                    self.checked(part)?;
                    out.extend(part);
                    at += length - 1;
                }
                _ => {
                    self.checked(&[c])?;
                    out.push(c);
                }
            }
            self.brackets = 0;
            at += 1;
        };
        if is_end {
            self.brackets = 0;
        } else if is_cdata && self.brackets > 0 && !self.is_last {
            return unsupported("the end of a segment after a ] in a CDATA section");
        } else if at == start {
            // There is only a part of a character.
            return Ok(false);
        }
        self.at = at;
        if !out.is_empty() || self.is_split {
            self.events.push_back(Event { is_complete: Some(is_end), ..Event::new(EventKind::ContentCharacters, &out) });
        }
        self.is_split = !is_end;
        if let Some(name) = reference {
            self.tell(EventKind::UnresolvedReference, &name);
            self.at += 1;
        } else if is_end && is_cdata {
            self.tell(EventKind::EndOfCdata, b"");
            self.stage = Stage::Content;
            self.at += 1;
        }
        Ok(true)
    }
}

/// What XML GENERATE writes for the characters of an item.
pub fn escaped(text: &[u8], is_attribute: bool, dialect: Dialect) -> Vec<u8> {
    let is_gnucobol = dialect == Dialect::GnuCobol;
    let mut out = Vec::new();
    for &c in text {
        match c {
            b'&' => out.extend(b"&amp;"),
            b'<' => out.extend(b"&lt;"),
            b'>' => out.extend(b"&gt;"),
            b'"' => out.extend(b"&quot;"),
            b'\'' if !is_gnucobol => out.extend(b"&apos;"),
            b'\r' if is_gnucobol => out.extend(b"&#13;"),
            b'\t' if is_gnucobol && is_attribute => out.extend(b"&#9;"),
            b'\n' if is_gnucobol && is_attribute => out.extend(b"&#10;"),
            _ => out.push(c),
        }
    }
    match std::str::from_utf8(&out) {
        // IBM has references for what is beyond U+FFFF.
        Ok(text) if !is_gnucobol && text.chars().any(|c| c > '\u{FFFF}') => {
            let one = |c: char| if c > '\u{FFFF}' { format!("&#x{:X};", c as u32) } else { c.to_string() };
            text.chars().map(one).collect::<String>().into_bytes()
        }
        _ => out,
    }
}

/// Whether there is a control character which XML cannot have.
pub fn has_illegal(text: &[u8]) -> bool {
    text.iter().any(|&c| c < 0x20 && !is_space(c))
}
