//! What IMS gives a program: the table `ims` of a description, with the PSB, its PCBs,
//! the databases with their segments, and the input messages.

pub mod exec;

use cobaltite_rules::line_at;
use toml_edit::{Item, TableLike, Value as Toml};

use super::cics::{not_yet, Enc};
use super::{choice, integer, table, tables, text, unknown, words, yes_or_no, Entry, Read};

#[derive(Clone, Debug, Default)]
pub struct Ims {
    /// The name of the PSB, for SCHD.
    pub psb: Option<String>,
    pub databases: Vec<Database>,
    /// In the order of the PSB: the I/O PCB, the alternate PCBs, and the DB PCBs.
    pub pcbs: Vec<Pcb>,
    /// The input messages, if the program gets some.
    pub messages: Option<Vec<Message>>,
    /// Whether each message is a unit of work: MODE=SNGL of the transaction.
    pub single: Option<bool>,
    pub status: Vec<Forced>,
    /// It has texts which are not ASCII and were read before the encoding of the program was known ([`Enc::NotYet`]):
    /// [`crate::Description::with_ims_in`] reads it again in that encoding.
    pub(crate) texts_not_yet: bool,
}

#[derive(Clone, Debug)]
pub struct Database {
    pub name: String,
    /// HIDAM, HDAM and so on.
    pub organization: String,
    /// In hierarchic order: those of each parent after it.
    pub segments: Vec<Segment>,
    /// In the order in which they are, each after its parent: the segment and its data.
    pub records: Vec<(usize, Vec<u8>)>,
}

impl Database {
    /// Whether the roots are not in the order of their keys, as with a randomizing routine.
    pub fn is_random(&self) -> bool {
        matches!(self.organization.as_str(), "HDAM" | "PHDAM" | "DEDB")
    }
}

#[derive(Clone, Debug)]
pub struct Segment {
    pub name: String,
    pub parent: Option<usize>,
    /// 1 for the root.
    pub level: usize,
    /// The longest; and for one of variable length, which starts with its length in
    /// two bytes, the shortest.
    pub length: usize,
    pub shortest: Option<usize>,
    pub key: Option<Field>,
    pub is_unique: bool,
    pub fields: Vec<Field>,
    pub rule: Rule,
}

impl Segment {
    /// A field, which can be the key.
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.key.iter().chain(&self.fields).find(|f| f.name.eq_ignore_ascii_case(name.trim_end()))
    }
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    /// The first byte is 0.
    pub start: usize,
    pub length: usize,
}

/// Where ISRT puts one of several with the same key, or without a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    First,
    Last,
    Here,
}

#[derive(Clone, Debug)]
pub struct Pcb {
    /// PCBNAME, for the AIB.
    pub name: Option<String>,
    pub kind: PcbKind,
}

#[derive(Clone, Debug)]
pub enum PcbKind {
    Io,
    Alternate { destination: Option<String>, modifiable: bool, express: bool },
    Database { database: usize, procopt: String, sensitive: Vec<usize> },
}

#[derive(Clone, Debug)]
pub struct Message {
    pub line: u32,
    pub terminal: String,
    pub segments: Vec<Vec<u8>>,
    pub user: Option<String>,
    pub group: Option<String>,
    /// MOD
    pub module: Option<String>,
}

/// A call or command which does nothing but to end with a status code.
#[derive(Clone, Debug)]
pub struct Forced {
    /// See [`words`]: the function, the PCB, and the names of the segments.
    pub command: Vec<String>,
    pub line: u32,
    pub status: [u8; 2],
    pub repeats: bool,
}

pub(super) fn ims(all: &dyn TableLike, at: &Item, source: &str, e: Enc) -> Read<Ims> {
    let before = not_yet();
    let mut out = Ims::default();
    let line = |entry: &Entry| entry.1.as_ref().map_or(0, |s| line_at(source, s));
    let mut pcbs = Vec::new();
    for (key, item) in all.iter() {
        match key {
            "psb" => out.psb = Some(name(key, item)?),
            "databases" => out.databases = tables(key, item)?.into_iter().map(|t| database(t, e)).collect::<Read<_>>()?,
            "pcbs" => pcbs = tables(key, item)?,
            "messages" => out.messages = Some(tables(key, item)?.into_iter().map(|t| message(line(&t), t, e)).collect::<Read<_>>()?),
            "mode" => out.single = Some(choice(key, item, &[("single", true), ("multiple", false)], "")?),
            "status" => out.status = tables(key, item)?.into_iter().map(|t| forced(line(&t), t)).collect::<Read<_>>()?,
            _ => return Err(unknown(key, "ims", item)),
        }
    }
    out.pcbs = pcbs.into_iter().map(|t| pcb(t, &out.databases)).collect::<Read<_>>()?;
    let rank = |p: &Pcb| match p.kind {
        PcbKind::Io => 0,
        PcbKind::Alternate { .. } => 1,
        PcbKind::Database { .. } => 2,
    };
    if out.pcbs.windows(2).any(|w| rank(&w[0]) > rank(&w[1])) || out.pcbs.iter().filter(|p| rank(p) == 0).count() > 1 {
        return Err(("the PCBs must be in the order of a PSB: the I/O PCB, the alternate PCBs, then the DB PCBs".into(), at.span()));
    }
    let has_io = out.pcbs.first().is_some_and(|p| rank(p) == 0);
    if out.messages.is_some() && !has_io {
        return Err(("messages are only for a program with an I/O PCB".into(), at.span()));
    }
    if out.messages.as_ref().is_some_and(|m| m.len() > 1) && out.single.is_none() {
        return Err(("with more than one message, ims needs mode = \"single\" or \"multiple\": whether each is a unit of work".into(), at.span()));
    }
    for (i, p) in out.pcbs.iter().enumerate() {
        if p.name.is_some() && out.pcbs[..i].iter().any(|q| q.name == p.name) {
            return Err((format!("two PCBs are called {}", p.name.as_deref().unwrap_or_default()), at.span()));
        }
    }
    out.texts_not_yet = not_yet() > before;
    Ok(out)
}

/// A name in upper case, of 8 characters of ASCII at most: the names of IMS are of letters, digits
/// and a few signs, and a program gives them as bytes, which are compared with these (`dli::exec`).
fn name(key: &str, item: &Item) -> Read<String> {
    let name = text(key, item)?;
    match name.len() {
        1..=8 if !name.contains(' ') && name.is_ascii() => Ok(name.to_uppercase()),
        _ => Err((format!("{key} must have from 1 to 8 characters of ASCII, and no spaces"), item.span())),
    }
}

fn number(key: &str, item: &Item, most: i32) -> Read<usize> {
    let n = integer(key, item)?;
    if (1..=most).contains(&n) { Ok(n as usize) } else { Err((format!("{key} must be from 1 to {most}"), item.span())) }
}

/// `{ name = "CUSTNO", start = 1, length = 6 }`
fn field(key: &str, item: &dyn TableLike, at: Option<std::ops::Range<usize>>, length: usize) -> Read<(Field, Option<bool>)> {
    let (mut called, mut start, mut size, mut unique) = (None, None, None, None);
    for (k, v) in item.iter() {
        match k {
            "name" => called = Some(name(k, v)?),
            "start" => start = Some(number(k, v, 32767)?),
            "length" => size = Some(number(k, v, 255)?),
            "unique" if key == "key" => unique = Some(yes_or_no(k, v)?),
            _ => return Err(unknown(k, &format!("a {key}"), v)),
        }
    }
    let (Some(called), Some(start), Some(size)) = (called, start, size) else {
        return Err((format!("a {key} must have a name, the start, which is 1 for the first byte, and the length"), at));
    };
    if start - 1 + size > length {
        return Err((format!("the field {called} goes beyond the end of its segment"), at));
    }
    Ok((Field { name: called, start: start - 1, length: size }, unique))
}

fn database((all, span): Entry, e: Enc) -> Read<Database> {
    let (mut called, mut organization, mut segments, mut records) = (None, None, Vec::new(), None);
    for (key, item) in all.iter() {
        match key {
            "name" => called = Some(name(key, item)?),
            "organization" => {
                let all = ["HSAM", "SHSAM", "HISAM", "SHISAM", "HIDAM", "PHIDAM", "HDAM", "PHDAM", "DEDB"].map(|o| (o, o));
                organization = Some(choice(key, item, &all, "")?.to_string());
            }
            "segments" => {
                for (t, span) in tables(key, item)? {
                    segments.push(segment(t, span, &segments)?);
                }
            }
            "records" => records = Some(item),
            _ => return Err(unknown(key, "a database", item)),
        }
    }
    let Some(name) = called else { return Err(("a database must have a name".into(), span)) };
    // It is in the PCB when the program starts.
    let Some(organization) = organization else { return Err((format!("the database {name} needs its organization, such as \"HIDAM\""), span)) };
    if segments.is_empty() {
        return Err((format!("the database {name} must have segments"), span));
    }
    let records = match records {
        None => Vec::new(),
        Some(item) => {
            let wrong = || ("records must be a list of segments, each a list of its name and its characters: [\"PATIENT\", \"00001SMITH\"]".to_string(), item.span());
            let all = item.as_array().ok_or_else(wrong)?;
            let mut out = Vec::new();
            for v in all {
                let Some(parts) = v.as_array().filter(|a| a.len() >= 2) else { return Err(wrong()) };
                let mut parts = parts.iter();
                let kind = parts.next().and_then(Toml::as_str).ok_or_else(wrong)?;
                let Some(kind) = segments.iter().position(|s: &Segment| s.name.eq_ignore_ascii_case(kind)) else {
                    return Err((format!("{kind} is not a segment of {name}"), v.span()));
                };
                let before = not_yet();
                let data = parts.map(|p| characters("records", p, e)).collect::<Read<Vec<_>>>()?.concat();
                // The length of a segment with a text which is not ASCII is checked when `ims` is read again in the
                // encoding of the source.
                let is_known = not_yet() == before;
                if let Err(why) = fits(&segments[kind], &data).or_else(|why| if is_known { Err(why) } else { Ok(()) }) {
                    return Err((format!("a segment {} of {name} {why}", segments[kind].name), v.span()));
                }
                out.push((kind, data));
            }
            out
        }
    };
    Ok(Database { name, organization, segments, records })
}

/// Whether data can be a segment of this type.
pub fn fits(segment: &Segment, data: &[u8]) -> Result<(), String> {
    match segment.shortest {
        None if data.len() != segment.length => Err(format!("has {} bytes, not {}", data.len(), segment.length)),
        Some(shortest) => {
            let length = data.get(..2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]) as usize);
            if length != data.len() || length < shortest || length > segment.length {
                return Err(format!("needs its length in its first two bytes, from {shortest} to {}", segment.length));
            }
            match &segment.key {
                Some(k) if k.start + k.length > length => Err("is too short for its key".into()),
                _ => Ok(()),
            }
        }
        None => Ok(()),
    }
}

fn segment(all: &dyn TableLike, span: Option<std::ops::Range<usize>>, before: &[Segment]) -> Read<Segment> {
    let (mut called, mut parent, mut length, mut shortest, mut key, mut fields, mut rule) = (None, None, None, None, None, Vec::new(), Rule::Last);
    let mut is_unique = true;
    for (k, item) in all.iter() {
        match k {
            "name" => called = Some(name(k, item)?),
            "parent" => {
                let p = name(k, item)?;
                let found = before.iter().position(|s| s.name == p);
                parent = Some(found.ok_or_else(|| (format!("the parent {p} must be one of the segments before"), item.span()))?);
            }
            "length" => match item.as_array() {
                Some(a) => match a.iter().map(|n| n.as_integer().and_then(|n| usize::try_from(n).ok())).collect::<Vec<_>>()[..] {
                    [Some(low), Some(high)] if 4 <= low && low <= high && high <= 32767 => (shortest, length) = (Some(low), Some(high)),
                    _ => return Err(("the length of a segment of variable length is [shortest, longest], from 4 on".into(), item.span())),
                },
                None => length = Some(number(k, item, 32767)?),
            },
            "key" | "fields" => {}
            "insert" => rule = choice(k, item, &[("first", Rule::First), ("last", Rule::Last), ("here", Rule::Here)], "")?,
            _ => return Err(unknown(k, "a segment", item)),
        }
    }
    let Some(called) = called else { return Err(("a segment must have a name".into(), span)) };
    let Some(length) = length else { return Err((format!("the segment {called} must have a length"), span)) };
    for (k, item) in all.iter() {
        match k {
            "key" => {
                let (f, unique) = field("key", table(k, item)?, item.span(), length)?;
                is_unique = unique.unwrap_or(true);
                key = Some(f);
            }
            "fields" => {
                for (t, at) in tables(k, item)? {
                    fields.push(field("field", t, at, length)?.0);
                }
            }
            _ => {}
        }
    }
    if before.iter().any(|s| s.name == called) {
        return Err((format!("there are two segments {called}"), span));
    }
    // A parent comes before its children, and these before the next one at its level.
    let level = parent.map_or(1, |p| before[p].level + 1);
    let mut path = std::iter::successors(before.len().checked_sub(1), |&i| before[i].parent);
    if level > 15 || parent.is_some_and(|p| !path.any(|i| i == p)) {
        return Err((format!("the segment {called} must come right after its parent, or after the others below its parent"), span));
    }
    if parent.is_none() && !before.is_empty() {
        return Err((format!("the segment {called} must have a parent, as there is only one root"), span));
    }
    let names = key.iter().chain(&fields).map(|f| &f.name).collect::<Vec<_>>();
    if names.iter().enumerate().any(|(i, n)| names[..i].contains(n)) {
        return Err((format!("two fields of {called} have the same name"), span));
    }
    Ok(Segment { name: called, parent, level, length, shortest, key, is_unique, fields, rule })
}

fn pcb((all, span): Entry, databases: &[Database]) -> Read<Pcb> {
    let (mut called, mut kind, mut database, mut procopt, mut sensitive) = (None, None, None, None, None);
    let (mut destination, mut modifiable, mut express) = (None, false, false);
    for (key, item) in all.iter() {
        match key {
            "name" => called = Some(name(key, item)?),
            "type" => kind = Some(choice(key, item, &[("io", 0), ("alternate", 1), ("db", 2)], "")?),
            "database" => {
                let n = name(key, item)?;
                database = Some(databases.iter().position(|d| d.name == n).ok_or_else(|| (format!("there is no database {n}"), item.span()))?);
            }
            "procopt" => {
                let p = text(key, item)?.to_uppercase();
                let known = ["A", "G", "I", "R", "D", "P", "O", "L", "S", "E", "K", "N", "T", "H"];
                if p.is_empty() || p.len() > 4 || !p.chars().all(|c| known.contains(&c.to_string().as_str())) {
                    return Err(("procopt has from 1 to 4 of the letters of PROCOPT, such as \"A\" or \"GP\"".into(), item.span()));
                }
                procopt = Some(p);
            }
            "segments" => {
                let wrong = || ("segments must be a list of the names of segments".to_string(), item.span());
                let all = item.as_array().ok_or_else(wrong)?;
                sensitive = Some(all.iter().map(|v| v.as_str().map(str::to_uppercase).ok_or_else(wrong)).collect::<Read<Vec<_>>>()?);
            }
            "destination" => destination = Some(name(key, item)?),
            "modifiable" => modifiable = yes_or_no(key, item)?,
            "express" => express = yes_or_no(key, item)?,
            _ => return Err(unknown(key, "a PCB", item)),
        }
    }
    let wrong = |text: &str| Err((text.to_string(), span.clone()));
    if kind != Some(2) && procopt.is_some() {
        return wrong("only a DB PCB has procopt");
    }
    let kind = match kind {
        None => return wrong("a PCB must have a type: \"io\", \"alternate\" or \"db\""),
        Some(0) if database.is_some() || destination.is_some() => return wrong("an I/O PCB has no database or destination"),
        Some(0) => PcbKind::Io,
        Some(1) if database.is_some() => return wrong("an alternate PCB has no database"),
        Some(1) if destination.is_none() && !modifiable => return wrong("an alternate PCB needs a destination, or modifiable = true"),
        Some(1) => PcbKind::Alternate { destination, modifiable, express },
        _ => {
            let Some(database) = database else { return wrong("a DB PCB needs a database") };
            let d = &databases[database];
            let sensitive = match sensitive {
                None => (0..d.segments.len()).collect(),
                Some(names) => {
                    let mut out = Vec::new();
                    for n in names {
                        let Some(i) = d.segments.iter().position(|s| s.name == n) else { return wrong(&format!("{n} is not a segment of {}", d.name)) };
                        if d.segments[i].parent.is_some_and(|p| !out.contains(&p)) {
                            return wrong(&format!("the parent of {n} must be among the segments before it"));
                        }
                        out.push(i);
                    }
                    out
                }
            };
            PcbKind::Database { database, procopt: procopt.unwrap_or_else(|| "A".into()), sensitive }
        }
    };
    Ok(Pcb { name: called, kind })
}

/// Characters: a text, `{ hex = "00FF" }`, or a list of these, one after the other. A text is the bytes of its
/// characters in the encoding of the source, as the literals of the program have them, which DL/I compares with the
/// keys a program gives byte by byte: see [`crate::Description::with_ims_in`]. A character which the encoding has no
/// code for, or more than one, is refused, naming it.
fn characters(key: &str, value: &Toml, e: Enc) -> Read<Vec<u8>> {
    super::cics::characters(key, value, e)
}

fn message(line: u32, (all, span): Entry, e: Enc) -> Read<Message> {
    let before = not_yet();
    let mut out = Message { line, terminal: String::new(), segments: Vec::new(), user: None, group: None, module: None };
    for (key, item) in all.iter() {
        match key {
            "terminal" => out.terminal = name(key, item)?,
            "text" => out.segments = vec![characters(key, item.as_value().ok_or_else(|| (format!("{key} must be a text"), item.span()))?, e)?],
            "segments" => {
                let wrong = || ("segments must be a list of texts".to_string(), item.span());
                out.segments = item.as_array().ok_or_else(wrong)?.iter().map(|v| characters(key, v, e)).collect::<Read<_>>()?;
            }
            "user" => out.user = Some(name(key, item)?),
            "group" => out.group = Some(name(key, item)?),
            "mod" => out.module = Some(name(key, item)?),
            _ => return Err(unknown(key, "a message", item)),
        }
    }
    if out.terminal.is_empty() {
        return Err(("a message must have the terminal which sent it".into(), span));
    }
    // The lengths of texts which are not ASCII are checked when `ims` is read again in the encoding of the source.
    let is_known = not_yet() == before;
    if out.segments.is_empty() || (is_known && out.segments.iter().any(|s| s.len() > 32763)) {
        return Err(("a message must have a text or segments, of 32763 bytes at most".into(), span));
    }
    Ok(out)
}

fn forced(line: u32, (all, span): Entry) -> Read<Forced> {
    let (mut command, mut status, mut repeats) = (None, None, false);
    for (key, item) in all.iter() {
        match key {
            "call" => command = Some(words(&text(key, item)?)),
            "status" => {
                let s = text(key, item)?;
                let bytes: [u8; 2] = s.as_bytes().try_into().map_err(|_| (format!("{key} has two characters, such as \"GE\""), item.span()))?;
                status = Some(bytes);
            }
            "repeat" => repeats = yes_or_no(key, item)?,
            _ => return Err(unknown(key, "a status", item)),
        }
    }
    match (command.filter(|c| !c.is_empty()), status) {
        (Some(command), Some(status)) => Ok(Forced { command, line, status, repeats }),
        _ => Err(("a status must have a call, such as \"GU CUSTDB CUSTOMER\", and the status".into(), span)),
    }
}
