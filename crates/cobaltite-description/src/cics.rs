//! What CICS gives a program: the table `cics` of a description.

use std::collections::BTreeMap;
use std::path::Path;

pub mod bms;
pub mod exec;

use cobaltite_runtime::cics::{CONDITIONS, KEYS};
use cobaltite_rules::line_at;
use toml_edit::{Item, TableLike, Value as Toml};

use super::{choice, integer, items, table, tables, text, unknown, value_of, words, yes_or_no, Entry, ItemName, Parameter, Read, Rest, Value};

#[derive(Clone, Debug, Default)]
pub struct Cics {
    pub transaction: Option<String>,
    pub terminal: Option<String>,
    pub task: Option<i32>,
    /// The CCSID of the region, LOCALCCSID.
    pub ccsid: Option<i32>,
    /// The key which started the task, and where the cursor was.
    pub key: Option<Key>,
    pub cursor: Option<i32>,
    pub commarea: Option<Commarea>,
    /// What the TCTUA has at first.
    pub tctua: Option<Vec<u8>>,
    /// What LOAD gives, by the names of the programs, in upper case.
    pub loads: BTreeMap<String, Vec<u8>>,
    /// The templates of DOCUMENT, by their names.
    pub templates: BTreeMap<String, Vec<u8>>,
    pub files: Vec<DataSet>,
    /// All queues which there are.
    pub temporary: Option<Vec<Queue>>,
    pub transient: Vec<Queue>,
    pub inputs: Option<Vec<Input>>,
    pub retrieves: Option<Vec<Retrieve>>,
    /// For ASSIGN, by its options.
    pub assigns: BTreeMap<String, Value>,
    pub conditions: Vec<Forced>,
    /// DATFORM: YYMMDD, DDMMYY or MMDDYY.
    pub date_format: Option<&'static str>,
    /// The programs of transactions, by their names, in upper case.
    pub transactions: BTreeMap<String, String>,
    /// The request which CICS as an HTTP server got, for the first task.
    pub web: Option<Request>,
    /// The mapsets of BMS, by their names, read from their macros.
    pub mapsets: BTreeMap<String, bms::Mapset>,
    /// DEFSCREEN of the terminal: lines and columns.
    pub screen: Option<(usize, usize)>,
    /// PAGESIZE of the terminal: lines and columns.
    pub page: Option<(usize, usize)>,
    /// The codes of CSPG, and whether the terminal has ATI.
    pub paging: Option<Paging>,
    /// The remote systems, which SYSID can name besides the local one.
    pub systems: Vec<System>,
    /// It has texts which are not ASCII and were read before the encoding of the program was known ([`Enc::NotYet`]):
    /// [`crate::Description::with_cics_in`] reads it again in that encoding.
    pub(crate) texts_not_yet: bool,
}

/// A remote system, "defined by a CONNECTION or IPCONN definition" (dfhp4_read), to which the
/// commands for its files and queues are shipped: "Requests that are shipped to a remote system can
/// raise any of the exception conditions for the command that can occur if the resource is local"
/// (Intercommunication Guide 5.3, SC34-7415-00, "Function shipping exception conditions", p. 253).
#[derive(Clone, Debug)]
pub struct System {
    pub name: String,
    /// "The link to the remote system is out of service", so its commands end with SYSIDERR.
    pub out_of_service: bool,
    pub files: Vec<DataSet>,
    /// All its temporary storage queues, if the description tells them.
    pub temporary: Option<Vec<Queue>>,
    pub transient: Vec<Queue>,
}

/// What CSPG needs: the codes of PGRET and PGPURGE of the SIT, which have no default
/// (dfha2_sitparm_descriptions), those of PGCHAIN and PGCOPY if the region has them, and ATI of
/// the terminal, by which CSPG starts at the end of the task (dfhp320).
#[derive(Clone, Debug)]
pub struct Paging {
    pub retrieve: String,
    pub purge: String,
    pub chain: Option<String>,
    pub copy: Option<String>,
    pub ati: Option<bool>,
}

/// A request to CICS web support: one of HTTP, or a message of the USER protocol.
#[derive(Clone, Debug)]
pub struct Request {
    /// `None` for a message of the USER protocol, which is only its data.
    pub http: Option<Http>,
    pub body: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Http {
    pub method: String,
    pub path: String,
    /// Escaped, as it is after the question mark.
    pub query: Option<String>,
    /// As the request line has it, such as "HTTP/1.1".
    pub version: String,
    pub is_https: bool,
    pub host: String,
    pub port: Option<i32>,
    /// In the order of the request.
    pub headers: Vec<(String, String)>,
}

/// Its name, with what EIBAID has for it.
pub type Key = (&'static str, u8);

#[derive(Clone, Debug)]
pub struct Commarea {
    pub given: Parameter,
    pub length: Option<usize>,
}

/// A key-sequenced or a relative record data set.
#[derive(Clone, Debug)]
pub struct DataSet {
    pub name: String,
    /// Where its key is. Nowhere for one of relative records, whose records are by
    /// their numbers, in four bytes as RIDFLD has them.
    pub key: std::ops::Range<usize>,
    pub is_relative: bool,
    /// For an entry-sequenced file, the bytes of its addresses: 4 for RBA, 8 for XRBA of an
    /// extended one. Its records are by their addresses, as RIDFLD has them.
    pub address: Option<usize>,
    /// Of the longest record.
    pub size: usize,
    pub is_variable: bool,
    pub records: BTreeMap<Vec<u8>, Vec<u8>>,
    pub recoverable: Option<bool>,
    /// For an entry-sequenced file, the addresses which WRITE gives its new records, in their
    /// order, as RIDFLD has them: "This RBA value is calculated for you by CICS" (dfhp4_write).
    pub new_rbas: Vec<Vec<u8>>,
    /// Whether it is accessed in RLS mode, which only `rls = true` makes it: "If you specify
    /// RLSACCESS(NO) or allow it to default, CICS opens the file in LSR or NSR access mode" (FILE
    /// attributes, dfha4_attributes). Only then can READNEXT and READPREV have UPDATE and TOKEN.
    pub rls: bool,
}

#[derive(Clone, Debug)]
pub struct Queue {
    pub name: String,
    pub records: Vec<Vec<u8>>,
    pub recoverable: Option<bool>,
}

/// What comes from the terminal.
#[derive(Clone, Debug)]
pub struct Input {
    pub line: u32,
    pub key: Key,
    pub cursor: Option<i32>,
    pub what: Entered,
}

#[derive(Clone, Debug)]
pub enum Entered {
    Nothing,
    Text(Vec<u8>),
    /// The fields of a map.
    Fields(Option<String>, Vec<(ItemName, Value)>),
}

/// What START has left for the task.
#[derive(Clone, Debug)]
pub struct Retrieve {
    pub data: Option<Vec<u8>>,
    pub transaction: Option<String>,
    pub terminal: Option<String>,
    pub queue: Option<String>,
}

/// A command which does nothing but to end with a condition.
#[derive(Clone, Debug)]
pub struct Forced {
    /// See [`words`].
    pub command: Vec<String>,
    pub line: u32,
    pub condition: &'static str,
    pub resp2: Option<i32>,
    pub repeats: bool,
}

pub(super) fn cics(all: &dyn TableLike, source: &str, folder: &Path, e: Enc) -> Read<Cics> {
    let mut out = Cics::default();
    let before = not_yet();
    let line = |entry: &Entry| entry.1.as_ref().map_or(0, |s| line_at(source, s));
    for (key, item) in all.iter() {
        match key {
            "transaction" => out.transaction = Some(name(key, item, 4, e)?),
            "terminal" => out.terminal = Some(name(key, item, 4, e)?),
            "task" => out.task = Some(integer(key, item)?),
            "ccsid" => out.ccsid = Some(integer(key, item)?),
            "aid" => out.key = Some(attention(key, item)?),
            "cursor" => out.cursor = Some(integer(key, item)?),
            "commarea" => out.commarea = Some(commarea(table(key, item)?, item, source, e)?),
            "tctua" => out.tctua = Some(characters_of(key, item, e)?),
            "load" => {
                for (program, value) in table(key, item)?.iter() {
                    if program.is_empty() || bytes_in(program, program, e, value)? > 8 {
                        return Err((format!("the name of the program {program} must have 1 to 8 bytes in the encoding of the source"), value.span()));
                    }
                    out.loads.insert(program.to_uppercase(), characters_of(program, value, e)?);
                }
            }
            "templates" => {
                for (name, value) in table(key, item)?.iter() {
                    // "the 48-byte name of a template"
                    if name.is_empty() || name.contains(' ') || bytes_in(name, name, e, value)? > 48 {
                        return Err((format!("the name of the template {name} must have 1 to 48 bytes in the encoding of the source and no spaces"), value.span()));
                    }
                    out.templates.insert(name.to_string(), characters_of(name, value, e)?);
                }
            }
            "files" => out.files = tables(key, item)?.into_iter().map(|t| data_set(t, e)).collect::<Read<_>>()?,
            "ts" => out.temporary = Some(tables(key, item)?.into_iter().map(|t| queue(t, "items", 16, e)).collect::<Read<_>>()?),
            "td" => out.transient = tables(key, item)?.into_iter().map(|t| queue(t, "records", 4, e)).collect::<Read<_>>()?,
            "input" => out.inputs = Some(tables(key, item)?.into_iter().map(|t| input(line(&t), t, source, e)).collect::<Read<_>>()?),
            "retrieve" => out.retrieves = Some(tables(key, item)?.into_iter().map(|t| retrieve(t, e)).collect::<Read<_>>()?),
            "assign" => {
                for (name, value) in table(key, item)?.iter() {
                    out.assigns.insert(name.to_uppercase(), value_of(name, value, source)?);
                }
            }
            "conditions" => out.conditions = tables(key, item)?.into_iter().map(|t| forced(line(&t), t)).collect::<Read<_>>()?,
            "transactions" => {
                for (id, program) in table(key, item)?.iter() {
                    if id.is_empty() || bytes_in(id, id, e, program)? > 4 {
                        return Err((format!("the name of the transaction {id} must have 1 to 4 bytes in the encoding of the source"), program.span()));
                    }
                    out.transactions.insert(id.to_uppercase(), name(id, program, 8, e)?.to_uppercase());
                }
            }
            "date-format" => {
                let all = ["YYMMDD", "DDMMYY", "MMDDYY"].map(|f| (f, f));
                out.date_format = Some(choice(key, item, &all, "")?);
            }
            "web" => out.web = Some(request(table(key, item)?, item)?),
            "mapsets" => {
                for (name, value) in table(key, item)?.iter() {
                    // A mapset has the name of its file, of 7 characters at most (CASXB0029, CASMS0008).
                    if name.is_empty() || name.len() > 7 {
                        return Err((format!("the name of the mapset {name} must have 1 to 7 characters"), value.span()));
                    }
                    out.mapsets.insert(name.to_uppercase(), mapset(name, value, folder)?);
                }
            }
            "screen" | "page" => {
                let size = item.as_array().and_then(|a| match (a.get(0).and_then(Toml::as_integer), a.get(1).and_then(Toml::as_integer), a.len()) {
                    (Some(l @ 1..=999), Some(c @ 1..=999), 2) => Some((l as usize, c as usize)),
                    _ => None,
                });
                // DEFSCREEN and PAGESIZE of DEFINE TYPETERM, from 0 to 999 each (HRMTRHCSDS08).
                let size = Some(size.ok_or_else(|| (format!("{key} has the lines and the columns, as [24, 80]"), item.span()))?);
                if key == "screen" { out.screen = size } else { out.page = size }
            }
            "paging" => out.paging = Some(paging(table(key, item)?, item)?),
            "systems" => out.systems = tables(key, item)?.into_iter().map(|t| system(t, e)).collect::<Read<_>>()?,
            _ => return Err(unknown(key, "cics", item)),
        }
    }
    if let Some(item) = all.get("systems") {
        let local = match out.assigns.get("SYSID") {
            Some(Value::Text(t)) => Some(t.trim_end().to_string()),
            _ => None,
        };
        for (i, s) in out.systems.iter().enumerate() {
            if out.systems[..i].iter().any(|o| o.name == s.name) {
                return Err((format!("the system {} is in `cics.systems` twice", s.name), item.span()));
            }
            if local.as_deref() == Some(s.name.as_str()) {
                return Err((format!("the system {} is the local one, SYSID in `cics.assign`, so not a remote one of `cics.systems`", s.name), item.span()));
            }
        }
    }
    out.texts_not_yet = not_yet() > before;
    Ok(out)
}

/// `[[cics.systems]]`: `name`, of 1 to 4 characters, as SYSID has it; `out-of-service`; and its
/// `files`, `ts` and `td`, as those of `cics`.
fn system((all, span): Entry, e: Enc) -> Read<System> {
    let mut called = None;
    let (mut out_of_service, mut files, mut temporary, mut transient) = (false, Vec::new(), None, Vec::new());
    for (key, item) in all.iter() {
        match key {
            "name" => called = Some(name(key, item, 4, e)?),
            "out-of-service" => out_of_service = yes_or_no(key, item)?,
            "files" => files = tables(key, item)?.into_iter().map(|t| data_set(t, e)).collect::<Read<_>>()?,
            "ts" => temporary = Some(tables(key, item)?.into_iter().map(|t| queue(t, "items", 16, e)).collect::<Read<_>>()?),
            "td" => transient = tables(key, item)?.into_iter().map(|t| queue(t, "records", 4, e)).collect::<Read<_>>()?,
            _ => return Err(unknown(key, "a system", item)),
        }
    }
    let Some(name) = called else { return Err(("a system must have a name".into(), span)) };
    Ok(System { name, out_of_service, files, temporary, transient })
}

/// `[cics.paging]`: `retrieve` and `purge`, the codes of PGRET and PGPURGE, `chain` and `copy`,
/// those of PGCHAIN and PGCOPY, and `ati`.
fn paging(all: &dyn TableLike, at: &Item) -> Read<Paging> {
    let (mut retrieve, mut purge, mut chain, mut copy, mut ati) = (None, None, None, None, None);
    for (key, item) in all.iter() {
        match key {
            "retrieve" | "purge" | "chain" | "copy" => {
                let code = text(key, item)?;
                // 1 to 7 characters, without parentheses, quotes, blanks and "=" (dfha2_pgret, and
                // dfha2_pgchain and dfha2_pgcopy, which refer to it).
                if code.is_empty() || code.len() > 7 || code.chars().any(|c| "()\x27\" =".contains(c) || !c.is_ascii_graphic()) {
                    return Err((format!("{key} of `cics.paging` has 1 to 7 characters, without parentheses, quotes, blanks and \"=\""), item.span()));
                }
                match key {
                    "retrieve" => retrieve = Some(code),
                    "purge" => purge = Some(code),
                    "chain" => chain = Some(code),
                    _ => copy = Some(code),
                }
            }
            "ati" => ati = Some(yes_or_no(key, item)?),
            _ => return Err(unknown(key, "cics.paging", item)),
        }
    }
    let (Some(retrieve), Some(purge)) = (retrieve, purge) else {
        return Err(("`cics.paging` has `retrieve` and `purge`, the codes of PGRET and PGPURGE".into(), at.span()));
    };
    let codes: Vec<&String> = [Some(&retrieve), Some(&purge), chain.as_ref(), copy.as_ref()].into_iter().flatten().collect();
    let alike = codes.iter().enumerate().any(|(i, a)| codes.iter().enumerate().any(|(j, b)| i != j && a.starts_with(b.as_str())));
    if alike {
        return Err(("the codes of `cics.paging` must not begin alike".into(), at.span()));
    }
    Ok(Paging { retrieve, purge, chain, copy, ati })
}

/// A mapset: the path of its file of macros, from the folder of the description, or a table with
/// `path` or `source` (the macros themselves) and `encoding`, the encoding of the bytes of the file
/// (UTF-8 if it is not there), as `--encoding` names them. Its texts in quotes go to the screen as
/// their bytes are; a program whose source is read in another encoding cannot send a map with texts
/// which are not ASCII (see `cics::exec::bms`).
fn mapset(name: &str, item: &Item, folder: &Path) -> Read<bms::Mapset> {
    let read = |path: &str| {
        let path = folder.join(path);
        let bytes = std::fs::read(&path).map_err(|e| (format!("the mapset {name}, {}: {e}", path.display()), item.span()))?;
        Ok::<_, (String, Option<std::ops::Range<usize>>)>((bytes, path.display().to_string()))
    };
    let (source, file, encoding) = match item.as_str() {
        Some(path) => {
            let (bytes, file) = read(path)?;
            (bytes, file, None)
        }
        None => {
            let wrong = || (format!("the mapset {name} is the path of a file, or {{ path = \"...\" }} or {{ source = \"...\" }}, maybe with encoding"), item.span());
            let t = item.as_table_like().ok_or_else(wrong)?;
            let (mut path, mut source, mut encoding) = (None, None, None);
            for (key, value) in t.iter() {
                match key {
                    "path" => path = Some(text(key, value)?),
                    "source" => source = Some(text(key, value)?),
                    "encoding" => {
                        let e = text(key, value)?;
                        cobaltite_core::util::check_encoding(&e).map_err(|why| (format!("encoding of the mapset {name}: {why}"), value.span()))?;
                        encoding = Some(e);
                    }
                    _ => return Err(unknown(key, "a mapset", value)),
                }
            }
            match (path, source) {
                (Some(path), None) => {
                    let (bytes, file) = read(&path)?;
                    (bytes, file, encoding)
                }
                // The text of the description is Unicode: it is the bytes of its characters in the encoding.
                (None, Some(source)) => {
                    let bytes = cobaltite_core::util::encode_with(&source, encoding.as_deref())
                        .map_err(|c| (format!("the mapset {name}: its source has {c:?}, which is no character of {}", encoding.as_deref().unwrap_or("UTF-8")), item.span()))?;
                    (bytes, "its source".to_string(), encoding)
                }
                _ => return Err(wrong()),
            }
        }
    };
    bms::mapset_in(&source, encoding.as_deref()).map_err(|(message, line)| (format!("the mapset {name}, {file}, line {line}: {message}"), item.span()))
}

/// A name in upper case, as CICS has them.
/// `[cics.web]`: `user = true` and `body` for a message of the USER protocol; else `method`,
/// `path`, `version`, `scheme`, `host`, and maybe `port`, `query`, `headers` and `body`.
fn request(all: &dyn TableLike, at: &Item) -> Read<Request> {
    let (mut is_user, mut body, mut headers) = (false, Vec::new(), Vec::new());
    let mut texts: BTreeMap<&str, String> = BTreeMap::new();
    let (mut port, mut is_https) = (None, None);
    for (key, item) in all.iter() {
        match key {
            "user" => is_user = yes_or_no(key, item)?,
            "body" => body = characters_of(key, item, Enc::In(None))?,
            "method" | "path" | "query" | "version" | "host" => {
                texts.insert(["method", "path", "query", "version", "host"].into_iter().find(|k| *k == key).expect("it is one"), text(key, item)?);
            }
            "scheme" => is_https = Some(choice(key, item, &[("http", false), ("https", true)], "")?),
            "port" => port = Some(integer(key, item)?),
            "headers" => {
                for (t, span) in tables(key, item)? {
                    let (mut name, mut value) = (None, None);
                    for (k, item) in t.iter() {
                        match k {
                            "name" => name = Some(text(k, item)?),
                            "value" => value = Some(text(k, item)?),
                            _ => return Err(unknown(k, "a header", item)),
                        }
                    }
                    let (Some(name), Some(value)) = (name, value) else { return Err(("a header must have a name and a value".into(), span)) };
                    headers.push((name, value));
                }
            }
            _ => return Err(unknown(key, "web", item)),
        }
    }
    if is_user {
        if !texts.is_empty() || port.is_some() || is_https.is_some() || !headers.is_empty() {
            return Err(("a message of the USER protocol has only its body".into(), at.span()));
        }
        return Ok(Request { http: None, body });
    }
    let mut needed = |key: &str| texts.remove(key).ok_or_else(|| (format!("web must have {key}, or be user = true"), at.span()));
    let (method, path, version, host) = (needed("method")?, needed("path")?, needed("version")?, needed("host")?);
    let Some(is_https) = is_https else { return Err(("web must have scheme, \"http\" or \"https\"".into(), at.span())) };
    let http = Http { method, path, query: texts.remove("query"), version, is_https, host, port, headers };
    Ok(Request { http: Some(http), body })
}

/// Its length is that of its bytes in the encoding of the source, as the program has the name: '端末' fits into 4
/// in Shift_JIS. Before that encoding is known, one which is not ASCII is checked when `cics` is read again.
fn name(key: &str, item: &Item, longest: usize, e: Enc) -> Read<String> {
    let name = text(key, item)?;
    match bytes_in(key, &name, e, item)? {
        n if n > longest => Err((format!("{key} has {longest} bytes at most in the encoding of the source"), item.span())),
        0 => Err((format!("{key} must not be empty"), item.span())),
        _ => Ok(name),
    }
}

/// How many bytes `text`, given by `item`, has in the encoding of the source. While that is not known, a text
/// which is not ASCII counts as 1 byte and is checked when `cics` is read again (see [`Enc::NotYet`]).
fn bytes_in(key: &str, text: &str, e: Enc, item: &Item) -> Read<usize> {
    match e {
        Enc::NotYet if !text.is_ascii() => {
            NOT_YET.with(|n| n.set(n.get() + 1));
            Ok(1)
        }
        Enc::NotYet => Ok(text.len()),
        Enc::In(e) => cobaltite_core::util::encode_with(text, e).map(|b| b.len()).map_err(|c| (no_character(key, c, e), item.span())),
    }
}

fn attention(key: &str, item: &Item) -> Read<Key> {
    let name = text(key, item)?.to_uppercase();
    match KEYS.iter().find(|k| k.0 == name) {
        Some(&(name, Some(byte))) => Ok((name, byte)),
        // DFHAID of IBM has X'4A' for PF22 and X'6A' for CLRPARTN, which are not ASCII; the description is read
        // before the characters of the program are known, so they are refused with CHARSET"EBCDIC" too.
        Some(_) => Err((format!("not supported: the key {name}, as its character is not in ASCII, and its byte in EBCDIC is not taken either"), item.span())),
        None => Err((format!("{key} must be a key such as ENTER, CLEAR, PA1 or PF3"), item.span())),
    }
}

/// The encoding in which the source of the program is read: the texts of `cics` which go into its data are the bytes
/// of their characters in it, see [`crate::Description::with_cics_in`].
#[derive(Clone, Copy)]
pub(super) enum Enc<'a> {
    /// Not known yet, when the description is read: a text of ASCII has the same bytes in every encoding which a
    /// source can have; one with other characters is in UTF-8 for now, and `cics` is read again when the program
    /// is known, so that what its bytes tell, the length of a record and the place of its key, is checked then.
    NotYet,
    /// That encoding, `None` for UTF-8.
    In(Option<&'a str>),
}

thread_local! {
    /// How many texts which are not ASCII were read with [`Enc::NotYet`].
    static NOT_YET: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Characters: a text, `{ hex = "00FF" }`, or a list of these, one after the other. A text is the bytes of its
/// characters in the encoding `e`, as a literal of the program has them; a character which the encoding has no code
/// for, or more than one, is refused. The bytes of `hex` stay as they are.
pub(super) fn characters(key: &str, value: &Toml, e: Enc) -> Read<Vec<u8>> {
    if let Some(all) = value.as_array() {
        return Ok(all.iter().map(|v| characters(key, v, e)).collect::<Read<Vec<_>>>()?.concat());
    }
    // A number is no text, so its digits do not matter.
    match (super::value_in(value, ""), e) {
        (Some(Value::Text(t)), Enc::NotYet) => {
            if !t.is_ascii() {
                NOT_YET.with(|n| n.set(n.get() + 1));
            }
            Ok(t.into_bytes())
        }
        (Some(Value::Text(t)), Enc::In(e)) => cobaltite_core::util::encode_with(&t, e).map_err(|c| (no_character(key, c, e), value.span())),
        (Some(Value::Bytes(b)), _) => Ok(b),
        _ => Err((format!("{key} must be a text, bytes as {{ hex = \"00FF\" }}, or a list of these"), value.span())),
    }
}

/// How many texts which are not ASCII were read so far without their encoding.
pub(super) fn not_yet() -> usize {
    NOT_YET.with(std::cell::Cell::get)
}

/// Why a text of `cics` cannot go into the data of the program.
pub(super) fn no_character(key: &str, c: char, e: Option<&str>) -> String {
    let encoding = e.unwrap_or("UTF-8");
    format!("not supported: {key} has {c:?}, for which {encoding}, the encoding in which the source of the program is read, has no code, or more than one")
}

fn characters_of(key: &str, item: &Item, e: Enc) -> Read<Vec<u8>> {
    let value = item.as_value().ok_or_else(|| (format!("{key} must be a text, or bytes"), item.span()))?;
    characters(key, value, e)
}

fn length(key: &str, item: &Item, most: i32) -> Read<usize> {
    let n = integer(key, item)?;
    if (0..=most).contains(&n) { Ok(n as usize) } else { Err((format!("{key} must be from 0 to {most}"), item.span())) }
}

fn commarea(all: &dyn TableLike, at: &Item, source: &str, e: Enc) -> Read<Commarea> {
    let (mut given, mut size) = (Parameter { name: "DFHCOMMAREA".into(), value: None, values: Vec::new(), rest: None }, None);
    for (key, item) in all.iter() {
        match key {
            "value" => given.value = Some(Value::Bytes(characters_of(key, item, e)?)),
            "values" => given.values = items(key, item, source)?,
            "rest" => {
                let all = [("spaces", Rest::Spaces), ("low-values", Rest::LowValues), ("initialized", Rest::Initialized)];
                given.rest = Some(choice(key, item, &all, "")?);
            }
            // The longest one which CICS passes.
            "length" => size = Some(length(key, item, 32763)?),
            _ => return Err(unknown(key, "commarea", item)),
        }
    }
    if given.value.is_some() && (!given.values.is_empty() || given.rest.is_some() || size.is_some()) {
        return Err(("the value of commarea is all of it, so there cannot be values, rest or length".into(), at.span()));
    }
    Ok(Commarea { given, length: size })
}

fn data_set((all, span): Entry, e: Enc) -> Read<DataSet> {
    let (mut called, mut key, mut size, mut is_variable, mut records, mut recoverable) = (None, None, None, false, Vec::new(), None);
    let (mut is_relative, mut is_entry_sequenced, mut is_extended) = (false, false, false);
    let mut new_rbas: Option<(Vec<u64>, Item)> = None;
    let mut rls = false;
    for (entry, item) in all.iter() {
        match entry {
            "name" => called = Some(name(entry, item, 8, e)?),
            "key" => {
                let (mut start, mut length) = (None, None);
                for (k, item) in table(entry, item)?.iter() {
                    match k {
                        "start" => start = Some(self::length(k, item, 32760)?),
                        "length" => length = Some(self::length(k, item, 255)?),
                        _ => return Err(unknown(k, "key", item)),
                    }
                }
                let (Some(start @ 1..), Some(length @ 1..)) = (start, length) else {
                    return Err(("key must have the start, which is 1 for the first byte, and the length".into(), item.span()));
                };
                key = Some(start - 1..start - 1 + length);
            }
            "record-length" => size = Some(length(entry, item, 32760)?),
            "variable" => is_variable = yes_or_no(entry, item)?,
            "records" => {
                let wrong = || ("records must be a list of records".to_string(), item.span());
                let all = item.as_array().ok_or_else(wrong)?;
                records = all.iter().map(|v| record(v, e)).collect::<Read<Vec<_>>>()?;
            }
            "recoverable" => recoverable = Some(yes_or_no(entry, item)?),
            "relative" => is_relative = yes_or_no(entry, item)?,
            "entry-sequenced" => is_entry_sequenced = yes_or_no(entry, item)?,
            "extended" => is_extended = yes_or_no(entry, item)?,
            "rls" => rls = yes_or_no(entry, item)?,
            "new-rbas" => {
                let all = item.as_array().map(|a| a.iter().map(|v| v.as_integer().and_then(|n| u64::try_from(n).ok())).collect::<Option<Vec<_>>>());
                let Some(Some(all)) = all else { return Err(("new-rbas must be a list of numbers from 0 on".into(), item.span())) };
                new_rbas = Some((all, item.clone()));
            }
            _ => return Err(unknown(entry, "a file", item)),
        }
    }
    let Some(called) = called else { return Err(("a file must have a name".into(), span)) };
    if is_relative && is_entry_sequenced {
        return Err((format!("the file {called} cannot have both relative records and be entry-sequenced"), span));
    }
    if is_extended && !is_entry_sequenced {
        return Err((format!("only an entry-sequenced file can be extended: {called}"), span));
    }
    let address = is_entry_sequenced.then_some(if is_extended { 8 } else { 4 });
    let key = match (key, is_relative || is_entry_sequenced) {
        (Some(_), true) => return Err((format!("the file {called} has records by their numbers or addresses, which have no key"), span)),
        (None, true) => 0..0,
        (Some(key), false) => key,
        (None, false) => return Err((format!("the file {called} must have a key"), span)),
    };
    let Some(size) = size.filter(|s| *s >= key.end.max(1)) else {
        return Err((format!("the file {called} must have a record-length, which the key fits into"), span));
    };
    let mut sorted = BTreeMap::new();
    let mut next = 1;
    for (number, r, at, not_known) in records {
        // The bytes of a text which is not ASCII are those of the program only when it is read again.
        let fits = not_known || if is_variable { (key.end.max(1)..=size).contains(&r.len()) } else { r.len() == size };
        if !fits {
            return Err((format!("a record of {called} has {} bytes, which does not fit", r.len()), at));
        }
        let key = match (number, is_relative) {
            _ if is_entry_sequenced => match number {
                // "After a record has been stored in an ESDS, its RBA remains constant": there is
                // no rule for it here.
                Some(Number::Rba(n)) if is_extended => n.to_be_bytes().to_vec(),
                Some(Number::Rba(n)) if n < u64::from(u32::MAX) => (n as u32).to_be_bytes().to_vec(),
                Some(Number::Rba(_)) => return Err((format!("an rba of {called}, which is not extended, must be less than 4294967295"), at)),
                _ => return Err((format!("each record of {called}, which is entry-sequenced, needs its rba"), at)),
            },
            (Some(Number::Rba(_)), _) => return Err((format!("only an entry-sequenced file has rba: {called}"), at)),
            (Some(_), false) => return Err((format!("only a file with relative records has rrn: {called}"), at)),
            (number, true) => {
                let number = number.map(|(Number::Rrn(n) | Number::Rba(n))| n as u32);
                let n = number.unwrap_or(next);
                next = n + 1;
                n.to_be_bytes().to_vec()
            }
            (None, false) => r.get(key.clone()).unwrap_or(&r).to_vec(),
        };
        if sorted.insert(key, r).is_some() && !not_known {
            return Err((format!("two records of {called} have the same key, or number"), at));
        }
    }
    let new_rbas = match new_rbas {
        None => Vec::new(),
        Some(_) if !is_entry_sequenced => return Err((format!("only an entry-sequenced file has new-rbas: {called}"), span)),
        Some((all, item)) => {
            // "the record is always added at the end of the data set" (dfhp4_write).
            let mut last = sorted.keys().next_back().map(|k| rba_of(k));
            let mut out = Vec::new();
            for n in all {
                if last.is_some_and(|l| n <= l) {
                    return Err((format!("each of new-rbas of {called} must be beyond the records and the new-rbas before it, as WRITE adds a record at the end"), item.span()));
                }
                if !is_extended && n >= u64::from(u32::MAX) {
                    return Err((format!("a new rba of {called}, which is not extended, must be less than 4294967295"), item.span()));
                }
                last = Some(n);
                out.push(if is_extended { n.to_be_bytes().to_vec() } else { (n as u32).to_be_bytes().to_vec() });
            }
            out
        }
    };
    Ok(DataSet { name: called, key, is_relative, address, size, is_variable, records: sorted, recoverable, new_rbas, rls })
}

/// The address of a record of an entry-sequenced file, from the bytes of RIDFLD.
fn rba_of(key: &[u8]) -> u64 {
    key.iter().fold(0, |n, b| n << 8 | u64::from(*b))
}

/// Where a record of the description is.
#[derive(Clone, Copy)]
enum Number {
    Rrn(u64),
    Rba(u64),
}

/// A record of a file, or `{ rrn = 5, record = "..." }` for that number of one with relative
/// records, or `{ rba = 0, record = "..." }` for the address of one of an entry-sequenced file.
/// Relative records without a number come after the one before.
/// The last is whether it has a text which is not ASCII, whose bytes are not known yet ([`Enc::NotYet`]).
fn record(value: &Toml, e: Enc) -> Read<(Option<Number>, Vec<u8>, Option<std::ops::Range<usize>>, bool)> {
    let at = value.span();
    let before = not_yet();
    let numbered = |t: &&toml_edit::InlineTable| t.contains_key("rrn") || t.contains_key("rba");
    let Some(t) = value.as_inline_table().filter(numbered) else { return Ok((None, characters("records", value, e)?, at, not_yet() > before)) };
    let (mut number, mut data) = (None, None);
    for (k, v) in t.iter() {
        match k {
            "rrn" => match v.as_integer().and_then(|n| u32::try_from(n).ok()).filter(|n| (1..i32::MAX as u32).contains(n)) {
                Some(n) => number = Some(Number::Rrn(n.into())),
                None => return Err(("rrn must be a number from 1 on".into(), v.span())),
            },
            "rba" => match v.as_integer().and_then(|n| u64::try_from(n).ok()) {
                Some(n) => number = Some(Number::Rba(n)),
                None => return Err(("rba must be a number from 0 on".into(), v.span())),
            },
            "record" => data = Some(characters(k, v, e)?),
            _ => return Err((format!("a record with rrn or rba has only that and record, not {k}"), v.span())),
        }
    }
    let Some(data) = data else { return Err(("a record with rrn or rba needs record".into(), value.span())) };
    Ok((number, data, at, not_yet() > before))
}

fn queue((all, span): Entry, what: &str, longest: usize, e: Enc) -> Read<Queue> {
    let (mut called, mut records, mut recoverable) = (None, Vec::new(), None);
    for (key, item) in all.iter() {
        match key {
            "name" => called = Some(name(key, item, longest, e)?),
            "recoverable" => recoverable = Some(yes_or_no(key, item)?),
            _ if key == what => {
                let all = item.as_array().ok_or_else(|| (format!("{key} must be a list"), item.span()))?;
                records = all.iter().map(|v| characters(key, v, e)).collect::<Read<_>>()?;
            }
            _ => return Err(unknown(key, "a queue", item)),
        }
    }
    let Some(name) = called else { return Err(("a queue must have a name".into(), span)) };
    if records.iter().any(Vec::is_empty) {
        return Err((format!("the queue {name} has something empty in it"), span));
    }
    Ok(Queue { name, records, recoverable })
}

fn input(line: u32, (all, span): Entry, source: &str, e: Enc) -> Read<Input> {
    let (mut key, mut cursor, mut typed, mut map, mut values) = (None, None, None, None, None);
    for (entry, item) in all.iter() {
        match entry {
            "aid" => key = Some(attention(entry, item)?),
            "cursor" => cursor = Some(integer(entry, item)?),
            "text" => typed = Some(characters_of(entry, item, e)?),
            "map" => map = Some(name(entry, item, 7, e)?),
            "values" => values = Some(items(entry, item, source)?),
            _ => return Err(unknown(entry, "an input", item)),
        }
    }
    let Some(key) = key else { return Err(("an input must have an aid, the key which sends it".into(), span)) };
    let what = match (typed, values) {
        (Some(_), Some(_)) => return Err(("an input cannot have both a text and values".into(), span)),
        (Some(t), None) => Entered::Text(t),
        (None, Some(v)) => Entered::Fields(map, v),
        (None, None) => Entered::Nothing,
    };
    if !matches!(what, Entered::Nothing) && (key.0 == "CLEAR" || key.0.starts_with("PA")) {
        return Err((format!("{} does not send any data", key.0), span));
    }
    Ok(Input { line, key, cursor, what })
}

fn retrieve((all, _): Entry, e: Enc) -> Read<Retrieve> {
    let mut out = Retrieve { data: None, transaction: None, terminal: None, queue: None };
    for (key, item) in all.iter() {
        match key {
            "data" => out.data = Some(characters_of(key, item, e)?),
            "rtransid" => out.transaction = Some(name(key, item, 4, e)?),
            "rtermid" => out.terminal = Some(name(key, item, 4, e)?),
            "queue" => out.queue = Some(name(key, item, 8, e)?),
            _ => return Err(unknown(key, "retrieve", item)),
        }
    }
    Ok(out)
}

fn forced(line: u32, (all, span): Entry) -> Read<Forced> {
    let (mut command, mut condition, mut resp2, mut repeats) = (None, None, None, false);
    for (key, item) in all.iter() {
        match key {
            "command" => command = Some(words(&text(key, item)?)),
            "condition" => {
                let name = text(key, item)?.to_uppercase();
                let found = CONDITIONS.iter().map(|c| c.0).find(|c| *c == name && *c != "NORMAL");
                condition = Some(found.ok_or_else(|| (format!("{name} is not a condition of CICS"), item.span()))?);
            }
            "resp2" => resp2 = Some(integer(key, item)?),
            "repeat" => repeats = yes_or_no(key, item)?,
            _ => return Err(unknown(key, "a condition", item)),
        }
    }
    match (command.filter(|c| !c.is_empty()), condition) {
        (Some(command), Some(condition)) => Ok(Forced { command, line, condition, resp2, repeats }),
        _ => Err(("a condition must have a command and a condition".into(), span)),
    }
}
