//! Documents: DOCUMENT CREATE, INSERT, SET, RETRIEVE and DELETE of the API reference
//! (dfhp4_documentcreate and the others), and symbols and templates as chapters 40 to 42 of the
//! Application Programming Guide of CICS TS 5.3 (SC34-7403) have them. The templates are those of
//! `cics.templates` of the description. The characters of templates and symbol lists are those of
//! the program: the guide has them in code page 037.

use std::collections::BTreeMap;

use cobaltite_runtime::cics::{CicsCommand, Command, Value};
use cobaltite_runtime::Decimal;

use super::{decide, has, option, raised, unsettled, wrong, Done, Executes};
use crate::executing::Problem;

/// "Up to 32 levels of embedding are allowed."
const LEVELS: usize = 32;
/// "Value must be between 1 and (16M - 1)."
const LONGEST: i128 = 16 * 1024 * 1024 - 1;
/// "The disallowed values are: null, shift in, shift out, space, plus sign, colon, equals, percent
/// sign, backslash."
const NOT_DELIMITERS: &[u8] = b"\x00\x0e\x0f +:=%\\";

#[derive(Default)]
pub struct Documents {
    all: BTreeMap<[u8; 16], Document>,
    /// How many were created.
    created: u32,
}

#[derive(Default, Clone)]
pub struct Document {
    pieces: Vec<Piece>,
    symbols: BTreeMap<Vec<u8>, Symbol>,
}

#[derive(Clone)]
pub enum Piece {
    Data(Vec<u8>),
    Bookmark(String),
}

#[derive(Clone)]
struct Symbol {
    value: Vec<u8>,
    /// "A #set command in the template is ignored if the symbol to which it applies has already
    /// been given a value using the DOCUMENT SET command."
    by_program: bool,
}

pub trait Docs: Executes {
    fn documents(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        for (option, why) in [
            ("HOSTCODEPAGE", "the conversions of code pages are not in the description"),
            ("CHARACTERSET", "the conversions of code pages are not in the description"),
            ("CLNTCODEPAGE", "the conversions of code pages are not in the description"),
            ("DOCSIZE", "it counts the tags of DOCUMENT RETRIEVE, which no page shows"),
        ] {
            if has(c, option) {
                return wrong(format!("not supported: {option}, as {why}: {}", c.text));
            }
        }
        match c.command {
            CicsCommand::DocumentCreate => self.creates_document(c),
            CicsCommand::DocumentInsert => {
                let token = self.document_token(c)?;
                self.inserts(c, token)
            }
            CicsCommand::DocumentSet => {
                let token = self.document_token(c)?;
                self.sets_symbols(c, token, true)
            }
            CicsCommand::DocumentRetrieve => self.retrieves_document(c),
            _ => {
                let token = self.document_token(c)?;
                self.state_mut().documents.all.remove(&token);
                Ok(())
            }
        }
    }

    /// The document of DOCTOKEN: "NOTFND 1: The document has not been created, or the name is
    /// incorrectly specified."
    fn document_token(&self, c: &Command<Self::Parts>) -> Done<[u8; 16]> {
        let token = self.token_in(c, "DOCTOKEN")?;
        if self.state().documents.all.contains_key(&token) { Ok(token) } else { raised("NOTFND", 1) }
    }

    fn token_in(&self, c: &Command<Self::Parts>, name: &str) -> Result<[u8; 16], Problem> {
        let bytes = self.sent_bytes(c, name, self.part_of(c, name, 16)?, 16)?;
        Ok(bytes.try_into().expect("it has 16 bytes"))
    }

    fn creates_document(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let documents = &mut self.state_mut().documents;
        documents.created += 1;
        // "a CICS-generated name": what it holds is not said.
        let mut token = [b' '; 16];
        let name = format!("DOCUMENT{:08}", documents.created);
        token.copy_from_slice(name.as_bytes());
        documents.all.insert(token, Document::default());
        // "When you use TEMPLATE and SYMBOLLIST together on DOCUMENT CREATE, the symbols from the
        // symbol list are resolved when the template is added to the document."
        let set = if has(c, "SYMBOLLIST") { self.sets_symbols(c, token, false) } else { Ok(()) };
        let inserted = set.and_then(|_| self.inserts(c, token));
        if inserted.is_err() {
            self.state_mut().documents.all.remove(&token);
            return inserted;
        }
        let Some(Value::Target(p)) = option(c, "DOCTOKEN") else { unreachable!("DOCTOKEN is there") };
        self.puts_text_at("DOCTOKEN", p, &token, 16)?;
        Ok(())
    }

    /// What DOCUMENT CREATE and INSERT add.
    fn inserts(&mut self, c: &Command<Self::Parts>, token: [u8; 16]) -> Done<()> {
        let is_create = c.command == CicsCommand::DocumentCreate;
        let given: Vec<&str> = ["TEXT", "BINARY", "FROM", "FROMDOC", "TEMPLATE", "SYMBOL", "BOOKMARK"].into_iter().filter(|o| has(c, o)).collect();
        if given.len() > 1 {
            return wrong(format!("{} and {} cannot both be there: {}", given[0], given[1], c.text));
        }
        let mut new = Vec::new();
        match given.first().copied() {
            None => {}
            Some(data @ ("TEXT" | "BINARY" | "FROM")) => {
                let length = match self.count(c, "LENGTH")? {
                    Some(n) if n < 0 => return raised("LENGERR", 1),
                    Some(n) => n as usize,
                    None => self.area_in(c, data)?.unwrap_or(0),
                };
                let bytes = self.sent_bytes(c, data, self.part_of(c, data, length)?, length)?.to_vec();
                if data == "FROM" {
                    // "If the data is a template, symbol substitution will take place"
                    new = self.expands(c, token, &bytes, 0)?;
                } else {
                    new.push(Piece::Data(bytes));
                }
            }
            Some("FROMDOC") => {
                let from = self.token_in(c, "FROMDOC")?;
                let Some(d) = self.state().documents.all.get(&from) else { return raised("NOTFND", 2) };
                // "All bookmark and conversion tags are copied"
                new = d.pieces.clone();
            }
            Some("TEMPLATE") => {
                let name = self.name_in(c, "TEMPLATE")?.unwrap_or_default();
                let Some(template) = self.template(&name) else { return raised("NOTFND", 3) };
                new = self.expands(c, token, &template, 0)?;
            }
            Some("SYMBOL") => {
                let name = self.name_in(c, "SYMBOL")?.unwrap_or_default();
                let document = &self.state().documents.all[&token];
                let Some(s) = document.symbols.get(name.trim_end().as_bytes()) else {
                    return unsettled(decide("UCI013"), format!("not supported: SYMBOL('{name}') which has no value, as the API reference does not say what then: {}", c.text));
                };
                new.push(Piece::Data(s.value.clone()));
            }
            _ => {
                let name = self.name_in(c, "BOOKMARK")?.unwrap_or_default().trim_end().to_string();
                // "can be up to 16 characters in length, and must not contain any imbedded spaces"
                if name.is_empty() || name.contains(' ') {
                    return raised("INVREQ", 2);
                }
                if name == "TOP" {
                    return unsettled(decide("UCI014"), format!("not supported: BOOKMARK('TOP'), the bookmark which CICS has, as the API reference does not say what then: {}", c.text));
                }
                new.push(Piece::Bookmark(name));
            }
        }
        let document = &self.state().documents.all[&token];
        let marks = |pieces: &[Piece]| pieces.iter().filter_map(|p| if let Piece::Bookmark(b) = p { Some(b.clone()) } else { None }).collect::<Vec<_>>();
        let there = marks(&document.pieces);
        for m in marks(&new) {
            if there.contains(&m) {
                return if given.first() == Some(&"BOOKMARK") {
                    raised("DUPREC", 0)
                } else {
                    unsettled(decide("UCI015"), format!("not supported: inserting the bookmark {m} which the document has already, as the API reference does not say what then: {}", c.text))
                };
            }
        }
        let place = |name: &str| -> Option<usize> {
            if name == "TOP" {
                return Some(0);
            }
            document.pieces.iter().position(|p| matches!(p, Piece::Bookmark(b) if b == name)).map(|i| i + 1)
        };
        let at = match self.name_in(c, "AT")? {
            Some(name) if !is_create => match place(name.trim_end()) {
                Some(i) => i,
                None => return raised("NOTFND", 5),
            },
            _ => document.pieces.len(),
        };
        let to = match self.name_in(c, "TO")? {
            Some(name) if !is_create => match place(name.trim_end()) {
                // "The bookmark specified on the TO option appears before the bookmark specifed on
                // the AT bookmark."
                Some(i) if i - 1 < at => return raised("INVREQ", 0),
                Some(i) => i - 1,
                None => return raised("NOTFND", 6),
            },
            _ => at,
        };
        if document.pieces[at..to].iter().any(|p| matches!(p, Piece::Bookmark(_))) {
            return unsettled(decide("UCI016"), format!("not supported: an overlay of bookmarks, as the API reference does not say whether they go too: {}", c.text));
        }
        self.state_mut().documents.all.get_mut(&token).expect("it is there").pieces.splice(at..to, new);
        Ok(())
    }

    fn template(&self, name: &str) -> Option<Vec<u8>> {
        let templates = &self.description()?.cics.as_ref()?.templates;
        templates.get(name.trim_end()).cloned()
    }

    /// A template with the values of the symbols in place of them: "Embedded template commands"
    /// and "Using symbols in document templates" in chapter 41 of the guide.
    fn expands(&mut self, c: &Command<Self::Parts>, token: [u8; 16], template: &[u8], level: usize) -> Done<Vec<Piece>> {
        if level >= LEVELS {
            // "zero (if the maximum of 32 levels of embedded templates is exceeded)"
            return raised("TEMPLATERR", 0);
        }
        let commands = server_side_includes(template);
        // "You can also include a default value for the symbol at any location in the document
        // template, using the embedded template command #set", and "If you include more than one
        // #set command in the template for the same symbol name, the last command is used."
        for (_, _, command) in &commands {
            match parse(command) {
                Some(Include::Set(name, value)) => {
                    let symbols = &mut self.state_mut().documents.all.get_mut(&token).expect("it is there").symbols;
                    if !symbols.get(&name).is_some_and(|s| s.by_program) {
                        symbols.insert(name, Symbol { value, by_program: false });
                    }
                }
                Some(_) => {}
                None => {
                    return unsettled(decide("UCI017"), format!(
                        "not supported: the template command <!--{}-->, as RESP2 of TEMPLATERR is its offset, and the pages do not say from where it counts: {}",
                        String::from_utf8_lossy(command),
                        c.text
                    ));
                }
            }
        }
        let mut out = Vec::new();
        let mut text = Vec::new();
        let mut i = 0;
        let mut next = commands.iter().peekable();
        while i < template.len() {
            if let Some((start, end, command)) = next.peek().filter(|(s, ..)| *s == i) {
                let (start, end, command) = (*start, *end, command.clone());
                next.next();
                match parse(&command).expect("it was parsed") {
                    Include::Set(..) => {}
                    Include::Echo(name) => match self.state().documents.all[&token].symbols.get(&name) {
                        // "the string containing the #echo command is completely replaced by the
                        // value defined for the symbol"
                        Some(s) => text.extend_from_slice(&s.value),
                        // "If no symbol definition has been provided with that name, the #echo
                        // command remains in the output data."
                        None => text.extend_from_slice(&template[start..end]),
                    },
                    Include::Template(name) => {
                        let Some(inner) = self.template(&name) else {
                            return wrong(format!("not supported: <!--#include template={name}-->, which is not in `cics.templates`, as RESP2 of TEMPLATERR is its offset: {}", c.text));
                        };
                        out.push(Piece::Data(std::mem::take(&mut text)));
                        out.extend(self.expands(c, token, &inner, level + 1)?);
                    }
                }
                i = end;
                continue;
            }
            // "Within HTML comments in document templates, symbols are normally ignored"
            if template[i..].starts_with(b"<!--") {
                let end = find(&template[i + 4..], b"-->").map_or(template.len(), |e| i + 4 + e + 3);
                text.extend_from_slice(&template[i..end]);
                i = end;
                continue;
            }
            // "the symbol name, preceded with an ampersand (&) and terminated with a semicolon (;)"
            if template[i] == b'&' {
                let name: Vec<u8> = template[i + 1..].iter().copied().take_while(|b| is_symbol_byte(*b)).collect();
                if !name.is_empty() && template.get(i + 1 + name.len()) == Some(&b';') {
                    if let Some(s) = self.state().documents.all[&token].symbols.get(&name) {
                        text.extend_from_slice(&s.value);
                        i += name.len() + 2;
                        continue;
                    }
                }
            }
            text.push(template[i]);
            i += 1;
        }
        out.push(Piece::Data(text));
        out.retain(|p| !matches!(p, Piece::Data(d) if d.is_empty()));
        Ok(out)
    }

    /// SYMBOL and VALUE, or SYMBOLLIST, of DOCUMENT SET, and SYMBOLLIST of DOCUMENT CREATE.
    fn sets_symbols(&mut self, c: &Command<Self::Parts>, token: [u8; 16], is_set: bool) -> Done<()> {
        let unescaped = has(c, "UNESCAPED");
        let length_of = if is_set { "LENGTH" } else { "LISTLENGTH" };
        let mut pairs = Vec::new();
        if has(c, "SYMBOLLIST") {
            if has(c, "SYMBOL") {
                return wrong(format!("SYMBOL and SYMBOLLIST cannot both be there: {}", c.text));
            }
            let delimiter = match option(c, "DELIMITER") {
                None => b'&',
                // "an optional 1-byte value"
                Some(_) => match self.sent_bytes(c, "DELIMITER", self.part_of(c, "DELIMITER", 1)?, 1)?[0] {
                    d if NOT_DELIMITERS.contains(&d) => return if is_set { raised("INVREQ", 8) } else { raised("NOTFND", 8) },
                    d => d,
                },
            };
            let length = match self.count(c, length_of)? {
                Some(n) if !(1..=LONGEST).contains(&n) => return raised("LENGERR", 9),
                Some(n) => n as usize,
                None => self.area_in(c, "SYMBOLLIST")?.unwrap_or(0),
            };
            let list = self.sent_bytes(c, "SYMBOLLIST", self.part_of(c, "SYMBOLLIST", length)?, length)?.to_vec();
            for definition in list.split(|b| *b == delimiter) {
                let Some(equals) = definition.iter().position(|b| *b == b'=') else {
                    return unsettled(decide("UCI018"), format!("not supported: a symbol list with {:?}, which has no equals sign, as the pages do not say what then: {}", String::from_utf8_lossy(definition), c.text));
                };
                let name = definition[..equals].to_vec();
                if !is_symbol_name(&name) {
                    return unsettled(decide("UCI019"), format!(
                        "not supported: the symbol {:?} which is not valid in a symbol list, as RESP2 of SYMBOLERR is its offset, and the pages do not say from where it counts: {}",
                        String::from_utf8_lossy(&name),
                        c.text
                    ));
                }
                let value = &definition[equals + 1..];
                pairs.push((name, if unescaped { value.to_vec() } else { unescape(value) }));
            }
        } else {
            let name = self.name_in(c, "SYMBOL")?.unwrap_or_default().trim_end().as_bytes().to_vec();
            if !has(c, "VALUE") {
                return wrong(format!("DOCUMENT SET needs SYMBOL and VALUE, or SYMBOLLIST: {}", c.text));
            }
            let length = match self.count(c, "LENGTH")? {
                Some(n) if !(1..=LONGEST).contains(&n) => return raised("LENGERR", 10),
                Some(n) => n as usize,
                None => self.area_in(c, "VALUE")?.unwrap_or(0),
            };
            // "SYMBOLERR ... 0 SYMBOLLIST was not used."
            if !is_symbol_name(&name) {
                return raised("SYMBOLERR", 0);
            }
            let value = self.sent_bytes(c, "VALUE", self.part_of(c, "VALUE", length)?, length)?.to_vec();
            // "unescaping symbol values contained in a symbol list or in the VALUE option"
            pairs.push((name, if unescaped { value } else { unescape(&value) }));
        }
        let symbols = &mut self.state_mut().documents.all.get_mut(&token).expect("it is there").symbols;
        for (name, value) in pairs {
            symbols.insert(name, Symbol { value, by_program: true });
        }
        Ok(())
    }

    /// What a document holds without its bookmarks, as DOCUMENT RETRIEVE DATAONLY gives it.
    fn document_data(&self, token: &[u8; 16]) -> Option<Vec<u8>> {
        let document = self.state().documents.all.get(token)?;
        Some(document.pieces.iter().flat_map(|p| if let Piece::Data(d) = p { d.clone() } else { Vec::new() }).collect())
    }

    fn copy_of_document(&self, token: &[u8; 16]) -> Option<Document> {
        self.state().documents.all.get(token).cloned()
    }

    fn deletes_document(&mut self, token: &[u8; 16]) {
        self.state_mut().documents.all.remove(token);
    }

    /// The document is again as it was, as WEB RETRIEVE gives it.
    fn restores_document(&mut self, token: [u8; 16], document: Document) {
        self.state_mut().documents.all.insert(token, document);
    }

    fn retrieves_document(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        if !has(c, "DATAONLY") {
            return wrong(format!(
                "not supported: DOCUMENT RETRIEVE without DATAONLY, as no page shows the tags which CICS inserts \"to identify the bookmarks and to delimit the blocks that do not require code page conversion\": {}",
                c.text
            ));
        }
        let token = self.document_token(c)?;
        let most = match self.count(c, "MAXLENGTH")? {
            // "MAXLENGTH is less than zero. The document size is not returned in the LENGTH field."
            Some(n) if n < 0 => return raised("LENGERR", 1),
            Some(n) => n as usize,
            None => self.area_in(c, "INTO")?.unwrap_or(0),
        };
        let data = self.document_data(&token).expect("it is there");
        let n = data.len().min(most);
        let at = self.part_of(c, "INTO", n)?;
        self.bytes_mut(at, n).copy_from_slice(&data[..n]);
        if let Some(Value::Number(length)) = option(c, "LENGTH") {
            self.set_count(length, Decimal::new(data.len() as i128, 0))?;
        }
        // "The length of the receiving buffer is zero, or is too short to contain the document
        // contents."
        if most == 0 || data.len() > most { raised("LENGERR", 2) } else { Ok(()) }
    }
}

impl<E: Executes + ?Sized> Docs for E {}

enum Include {
    Set(Vec<u8>, Vec<u8>),
    Echo(Vec<u8>),
    Template(String),
}

/// Where the commands of a template are, and what is between "<!--" and "-->": "A Server Side
/// Include command starts with the characters left angle bracket, exclamation mark, hyphen, hyphen,
/// number sign (hash), followed by the command. It is terminated with the characters hyphen,
/// hyphen, right angle bracket."
fn server_side_includes(template: &[u8]) -> Vec<(usize, usize, Vec<u8>)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(s) = find(&template[i..], b"<!--") {
        let start = i + s;
        let Some(e) = find(&template[start + 4..], b"-->") else { break };
        let end = start + 4 + e + 3;
        if template[start + 4..].starts_with(b"#") {
            out.push((start, end, template[start + 4..end - 3].to_vec()));
        }
        i = end;
    }
    out
}

/// `#set var=NAME value='VALUE'`, `#echo var=NAME`, `#include template=NAME` or with the name
/// in double quotes.
/// The template has the bytes of the program, so the value of `#set` is its bytes, such as those of Japanese
/// characters in Shift_JIS.
fn parse(command: &[u8]) -> Option<Include> {
    let name_of = |s: &[u8]| is_symbol_name(s).then(|| s.to_vec());
    if let Some(rest) = command.strip_prefix(b"#set var=") {
        let at = find(rest, b" value='")?;
        let value = rest[at + b" value='".len()..].strip_suffix(b"'")?;
        return Some(Include::Set(name_of(&rest[..at])?, value.to_vec()));
    }
    if let Some(name) = command.strip_prefix(b"#echo var=") {
        return Some(Include::Echo(name_of(name)?));
    }
    let text = std::str::from_utf8(command).ok()?;
    let name = text.strip_prefix("#include template=")?;
    let name = name.strip_prefix('"').and_then(|n| n.strip_suffix('"')).unwrap_or(name);
    (!name.is_empty() && name.len() <= 48 && !name.contains(' ')).then(|| Include::Template(name.to_string()))
}

fn find(bytes: &[u8], what: &[u8]) -> Option<usize> {
    bytes.windows(what.len()).position(|w| w == what)
}

/// "The name of a symbol must contain only uppercase and lowercase letters, numbers and the special
/// characters dollar ($), underscore (_), hyphen (-), number sign (#), period (.) and at sign (@)."
fn is_symbol_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"$_-#.@".contains(&b)
}

/// "The name can be 1 to 32 characters in length with no embedded spaces."
fn is_symbol_name(name: &[u8]) -> bool {
    (1..=32).contains(&name.len()) && name.iter().all(|b| is_symbol_byte(*b))
}

/// "A space can be represented as a single space, or as a plus sign, or as the escape sequence
/// %20"; "If the characters following the percent sign are not two valid hexadecimal digits, the
/// percent sign and the following characters are put into the symbol table as they appear".
fn unescape(value: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < value.len() {
        let hex = |b: u8| (b as char).to_digit(16);
        match value[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < value.len() => match (hex(value[i + 1]), hex(value[i + 2])) {
                (Some(h), Some(l)) => {
                    out.push((h * 16 + l) as u8);
                    i += 3;
                    continue;
                }
                _ => out.push(b'%'),
            },
            b => out.push(b),
        }
        i += 1;
    }
    out
}
