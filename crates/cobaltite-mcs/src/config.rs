//! What a message control system has, as it is in a `.toml` file. See
//! docs/execution/communication.md.

use std::fmt;
use std::ops::Range;
use std::path::{Path, PathBuf};

use cobaltite_rules::{check_format, line_at, Problem};
use toml_edit::{Document, Item, TableLike, Value};

use crate::message::Names;
use crate::shown;

/// The version of the format. It goes up when files would mean something else
/// than before.
pub const FORMAT: i64 = 1;

/// The most characters of a symbolic name, and of a key.
const MOST_NAME: usize = 12;
const MOST_KEY: usize = 10;

/// What a key is compared with. It is not shown anywhere.
#[derive(Clone, PartialEq, Eq)]
pub struct Key(String);

impl Key {
    pub fn is(&self, key: &str) -> bool {
        self.0 == key.trim_end_matches(' ')
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Key(...)")
    }
}

#[derive(Clone, Debug)]
pub struct Queue {
    pub names: Names,
    /// Without one, any will do.
    pub key: Option<Key>,
    pub enabled: bool,
}

#[derive(Clone, Debug)]
pub struct Terminal {
    pub name: String,
    pub key: Option<Key>,
    pub enabled: bool,
}

#[derive(Clone, Debug)]
pub struct Destination {
    pub name: String,
    pub key: Option<Key>,
    pub enabled: bool,
    pub route: Route,
}

/// What becomes of the messages for a destination.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    /// They are kept until somebody at the terminal takes them.
    Reader,
    /// They go to this one of the queues, as if they were from this terminal.
    Queue { queue: usize, source: String },
    /// They are written to a file, as a device with lines of this width does.
    File { path: PathBuf, width: usize },
}

#[derive(Clone, Debug)]
pub struct Configuration {
    pub queues: Vec<Queue>,
    pub terminals: Vec<Terminal>,
    pub destinations: Vec<Destination>,
    /// The most messages which wait in a queue, or for a destination.
    pub capacity: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigurationError {
    pub file: String,
    pub line: Option<u32>,
    pub message: String,
}

impl fmt::Display for ConfigurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}, line {line}: {}", self.file, self.message),
            None => write!(f, "{}: {}", self.file, self.message),
        }
    }
}

impl std::error::Error for ConfigurationError {}

type Read<T> = Result<T, Problem>;
type Entry<'a> = (&'a dyn TableLike, Option<Range<usize>>);

impl Configuration {
    /// Reads a file. The paths in it start from its folder.
    pub fn read(path: &Path) -> Result<Configuration, ConfigurationError> {
        let file = path.display().to_string();
        let text = std::fs::read_to_string(path)
            .map_err(|e| ConfigurationError { file: file.clone(), line: None, message: e.to_string() })?;
        Configuration::parse(&text, &file, path.parent().unwrap_or(Path::new("")))
    }

    /// `file` is what it is called in messages.
    pub fn parse(text: &str, file: &str, folder: &Path) -> Result<Configuration, ConfigurationError> {
        let failed = |(message, span): Problem| {
            ConfigurationError { file: file.to_string(), line: span.map(|s| line_at(text, &s)), message }
        };
        let document = Document::parse(text).map_err(|e| failed((e.message().trim().to_string(), e.span())))?;
        check_format(document.get("format"), "the configuration of a message control system", FORMAT).map_err(failed)?;
        let mut out = Configuration { queues: Vec::new(), terminals: Vec::new(), destinations: Vec::new(), capacity: 100_000 };
        // Destinations have names of the others, so these come last.
        let mut destinations = None;
        for (key, item) in document.iter().filter(|(k, _)| *k != "format") {
            match key {
                "destinations" => destinations = Some(item),
                _ => out.entry(key, item).map_err(failed)?,
            }
        }
        for t in destinations.map_or(Ok(Vec::new()), |d| tables("destinations", d)).map_err(failed)? {
            out.destination(t, folder).map_err(failed)?;
        }
        Ok(out)
    }

    fn entry(&mut self, key: &str, item: &Item) -> Read<()> {
        match key {
            "queues" => {
                for (table, span) in tables(key, item)? {
                    let common = Common::read(table, "a queue", &[])?;
                    let Some(name) = table.get("name") else { return Err(("a queue must have a name".into(), span)) };
                    let names = names("name", name)?;
                    if self.queues.iter().any(|q| q.names == names) {
                        return Err((format!("there are two queues {}", shown(&names)), span));
                    }
                    self.queues.push(Queue { names, key: common.key, enabled: common.enabled });
                }
            }
            "terminals" => {
                for (table, span) in tables(key, item)? {
                    let common = Common::read(table, "a terminal", &[])?;
                    let name = common.only_name(table, "a terminal", span.clone())?;
                    if self.terminals.iter().any(|t| t.name == name) {
                        return Err((format!("there are two terminals {name}"), span));
                    }
                    self.terminals.push(Terminal { name, key: common.key, enabled: common.enabled });
                }
            }
            "capacity" => {
                let n = item.as_integer().filter(|n| (1..=1_000_000).contains(n));
                self.capacity = n.ok_or_else(|| ("capacity must be a number from 1 to 1000000".to_string(), item.span()))? as usize;
            }
            _ => return Err((format!("{key} is not something which a message control system has"), item.span())),
        }
        Ok(())
    }

    fn destination(&mut self, (table, span): Entry, folder: &Path) -> Read<()> {
        let common = Common::read(table, "a destination", &["queue", "source", "file", "width"])?;
        let name = common.only_name(table, "a destination", span.clone())?;
        if self.destinations.iter().any(|d| d.name == name) {
            return Err((format!("there are two destinations {name}"), span));
        }
        let get = |key: &str| table.get(key);
        let only_with = |key: &str, other: &str| match get(key) {
            Some(item) if get(other).is_none() => Err((format!("{key} is only for a destination with {other}"), item.span())),
            _ => Ok(()),
        };
        only_with("source", "queue")?;
        only_with("width", "file")?;
        let route = match (get("queue"), get("file")) {
            (Some(_), Some(file)) => return Err((format!("{name} cannot have both a queue and a file"), file.span())),
            (Some(item), None) => {
                let names = names("queue", item)?;
                let queue = self.queues.iter().position(|q| q.names == names);
                let queue = queue.ok_or_else(|| (format!("there is no queue {}", shown(&names)), item.span()))?;
                let source = match get("source") {
                    None => String::new(),
                    Some(item) => {
                        let source = name_of("source", item.as_str(), item.span())?;
                        if !self.terminals.iter().any(|t| t.name == source) {
                            return Err((format!("there is no terminal {source}"), item.span()));
                        }
                        source
                    }
                };
                Route::Queue { queue, source }
            }
            (None, Some(item)) => {
                let path = item.as_str().ok_or_else(|| ("file must be a text".to_string(), item.span()))?;
                let width = match get("width") {
                    None => 80,
                    Some(item) => {
                        let n = item.as_integer().filter(|n| (1..=32767).contains(n));
                        n.ok_or_else(|| ("width must be a number from 1 to 32767".to_string(), item.span()))? as usize
                    }
                };
                Route::File { path: folder.join(path), width }
            }
            (None, None) => Route::Reader,
        };
        self.destinations.push(Destination { name, key: common.key, enabled: common.enabled, route });
        Ok(())
    }
}

/// What all of them have.
struct Common {
    key: Option<Key>,
    enabled: bool,
}

impl Common {
    fn read(table: &dyn TableLike, what: &str, others: &[&str]) -> Read<Common> {
        let mut out = Common { key: None, enabled: true };
        for (key, item) in table.iter() {
            match key {
                "name" => {}
                "key" => {
                    let text = item.as_str().map(|t| t.trim_end_matches(' '));
                    let text = text.filter(|t| !t.is_empty() && t.len() <= MOST_KEY);
                    let text = text.ok_or_else(|| (format!("key must be a text of 1 to {MOST_KEY} characters"), item.span()))?;
                    out.key = Some(Key(text.to_string()));
                }
                "enabled" => out.enabled = item.as_bool().ok_or_else(|| ("enabled must be true or false".to_string(), item.span()))?,
                _ if others.contains(&key) => {}
                _ => return Err((format!("{key} is not something which {what} has"), item.span())),
            }
        }
        Ok(out)
    }

    fn only_name(&self, table: &dyn TableLike, what: &str, span: Option<Range<usize>>) -> Read<String> {
        match table.get("name") {
            Some(item) => name_of("name", item.as_str(), item.span()),
            None => Err((format!("{what} must have a name"), span)),
        }
    }
}

fn name_of(key: &str, text: Option<&str>, span: Option<Range<usize>>) -> Read<String> {
    let text = text.map(|t| t.trim_end_matches(' '));
    let is_name = |t: &&str| !t.is_empty() && t.len() <= MOST_NAME && t.bytes().all(|b| (b' '..=b'~').contains(&b));
    let text = text.filter(is_name).ok_or_else(|| (format!("{key} must be a text of 1 to {MOST_NAME} characters of ASCII"), span))?;
    Ok(text.to_string())
}

/// The name of a queue, or a list with the names of one and its sub-queues.
pub fn names(key: &str, item: &Item) -> Read<Names> {
    let mut out = Names::default();
    let Some(all) = item.as_array() else {
        out[0] = name_of(key, item.as_str(), item.span())?;
        return Ok(out);
    };
    if all.is_empty() || all.len() > out.len() {
        return Err((format!("{key} must have 1 to {} names", out.len()), item.span()));
    }
    for (to, value) in out.iter_mut().zip(all.iter()) {
        *to = name_of(key, value.as_str(), value.span())?;
    }
    Ok(out)
}

/// `[[key]]`, or a list of tables in braces.
fn tables<'a>(key: &str, item: &'a Item) -> Read<Vec<Entry<'a>>> {
    let wrong = |span| (format!("{key} must be a list of tables: [[{key}]]"), span);
    match item {
        Item::ArrayOfTables(all) => Ok(all.iter().map(|t| (t as &dyn TableLike, t.span())).collect()),
        Item::Value(Value::Array(all)) => {
            let one = |v: &'a Value| match v.as_inline_table() {
                Some(t) => Ok((t as &dyn TableLike, v.span())),
                None => Err(wrong(v.span())),
            };
            all.iter().map(one).collect()
        }
        _ => Err(wrong(item.span())),
    }
}
