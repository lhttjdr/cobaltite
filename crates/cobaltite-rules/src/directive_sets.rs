//! What a directive sets which sets others, as data: DIALECT of Micro Focus with each dialect, by release, and ACU, RM, NORM and MS.
//!
//! `directive-sets/<vendor>.toml` has them, by the releases of `releases/<vendor>.toml`; its head tells the format. See
//! docs/execution/semantic-rules.md. How the settings and the grammars take them is told by [`crate::options`].

use std::path::Path;
use std::sync::LazyLock;

use toml_edit::{Document, Item, TableLike, Value};

use crate::releases::{self, kept, table, text, Vendor};
use crate::{check_format, directive_files, line_at, Problem, RuleError};

// `FILES`: those of `directive-sets`, by the names of the vendors, as build.rs lists them.
include!(concat!(env!("OUT_DIR"), "/directive_set_files.rs"));

/// The version of the format of these files.
pub const FORMAT: i64 = 1;

/// Keys of rules with their values, as TOML text.
pub type RuleValues = Vec<(&'static str, &'static str)>;

/// A dialect of DIALECT.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dialect {
    pub name: &'static str,
    pub page: &'static str,
    /// What it sets by the last book, as after `$SET`.
    pub sets: &'static str,
    also: Vec<&'static str>,
    called: Option<(&'static str, Vec<&'static str>)>,
    /// The rules which it sets beside its list.
    pub rules: RuleValues,
    instead: Vec<(&'static str, RuleValues)>,
}

/// Dialects in books, and what is said of them.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Of<T> {
    dialects: Vec<&'static str>,
    at: Vec<&'static str>,
    what: T,
}

fn of<'a, T>(all: &'a [Of<T>], dialect: &'a str, book: &'a str) -> impl Iterator<Item = &'a T> {
    all.iter().filter(move |o| o.dialects.contains(&dialect) && o.at.contains(&book)).map(|o| &o.what)
}

/// The items which a book lacks of the list of the last one, and those which it has besides, each in their order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub remove: Vec<&'static str>,
    pub add: Vec<&'static str>,
}

/// The directives of a vendor which set others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectiveSets {
    vendor: &'static Vendor,
    books: Vec<&'static str>,
    each_dialect_from: usize,
    /// The books for the grammars: for a release without one, and for a dialect without a list.
    without_book: &'static str,
    without_list: &'static str,
    directives: Vec<(&'static str, &'static str)>,
    dialects: Vec<Dialect>,
    /// The rules which only a dialect sets, without one.
    pub without_dialect: RuleValues,
    /// The whole lists, and whether each is only for the grammars.
    lists: Vec<Of<(&'static str, bool)>>,
    differs: Vec<Of<Change>>,
    untold: Vec<Of<&'static str>>,
}

static ALL: LazyLock<Vec<DirectiveSets>> = LazyLock::new(|| {
    // A built-in file which cannot be read is a defect of Cobaltite: the tests read them all.
    FILES.iter().map(|(name, text)| DirectiveSets::parse(&format!("directive-sets/{name}.toml"), text).unwrap_or_else(|e| panic!("{e}"))).collect()
});

/// Those of Micro Focus.
pub fn micro_focus() -> &'static DirectiveSets {
    ALL.iter().find(|d| d.vendor.name == "MF").expect("directive-sets/MF.toml is built in")
}

impl DirectiveSets {
    /// Reads a file of them; `file` is its path, which has the name of the vendor and which errors tell.
    pub fn parse(file: &str, text: &str) -> Result<DirectiveSets, RuleError> {
        let vendor = Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        read(vendor, text).map_err(|(message, span): Problem| {
            RuleError { file: file.to_string(), line: span.map(|s| line_at(text, &s)), message }
        })
    }

    /// What a directive sets, by its name in the file, as `RM"ANSI"`.
    pub fn of_directive(&self, name: &str) -> &'static str {
        self.directives.iter().find(|(n, _)| *n == name).map(|(_, sets)| *sets).unwrap_or_else(|| panic!("directive-sets/{}.toml has no {name}", self.vendor.name))
    }

    /// The dialects of the last book, in the order of the file.
    pub fn dialects(&self) -> &[Dialect] {
        &self.dialects
    }

    /// The dialect with this name, or another one which it always has, in any case.
    pub fn dialect(&self, name: &str) -> Option<&Dialect> {
        self.dialects.iter().find(|d| d.name.eq_ignore_ascii_case(name) || d.also.iter().any(|a| a.eq_ignore_ascii_case(name)))
    }

    /// The dialect which a release calls by this name, in any case, while others do not.
    pub fn called(&self, name: &str, release: &str) -> Option<&Dialect> {
        let book = self.book(release)?;
        self.dialects.iter().find(|d| d.called.as_ref().is_some_and(|(n, at)| n.eq_ignore_ascii_case(name) && at.contains(&book)))
    }

    /// The rules which this directive sets in the list of a dialect, where they are not those which it sets alone.
    pub fn instead(&self, dialect: &str, directive: &str) -> Option<&RuleValues> {
        let dialect = self.dialects.iter().find(|d| d.name == dialect)?;
        dialect.instead.iter().find(|(d, _)| *d == directive).map(|(_, rules)| rules)
    }

    /// The book of a release: the last one from which it comes.
    pub fn book(&self, release: &str) -> Option<&'static str> {
        self.books.iter().rev().find(|b| self.vendor.descends(release, b)).copied()
    }

    /// Whether the book of a release has a list of each dialect.
    pub fn has_each_dialect(&self, release: &str) -> bool {
        self.vendor.descends(release, self.books[self.each_dialect_from])
    }

    /// The book of a release whose lists are the last ones with [`DirectiveSets::changes`]; `None` for the last book, and for
    /// those which do not have each dialect.
    pub fn changed_book(&self, release: &str) -> Option<&'static str> {
        self.book(release).filter(|b| self.has_each_dialect(release) && Some(b) != self.books.last())
    }

    /// How the list of a dialect in a book differs from its last one.
    pub fn changes(&self, dialect: &str, book: &str) -> Change {
        let mut all = Change::default();
        for change in of(&self.differs, dialect, book) {
            all.remove.extend(&change.remove);
            all.add.extend(&change.add);
        }
        all
    }

    /// The dialects of the whole lists, those which only the grammars read among them.
    pub fn names_of_lists(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.lists.iter().flat_map(|l| l.dialects.iter().copied())
    }

    /// Whether the settings have whole lists of a dialect, for the books which do not have each dialect.
    pub fn has_lists(&self, dialect: &str) -> bool {
        self.lists.iter().any(|l| !l.what.1 && l.dialects.contains(&dialect))
    }

    /// The whole list of a dialect in a book, for the settings.
    pub fn list(&self, dialect: &str, book: &str) -> Option<&'static str> {
        of(&self.lists, dialect, book).find(|(_, only_grammars)| !only_grammars).map(|(sets, _)| *sets)
    }

    /// Why a dialect is refused in a book: no page gives its list.
    pub fn untold(&self, dialect: &str, book: &str) -> Option<&'static str> {
        of(&self.untold, dialect, book).next().copied()
    }

    /// The whole list of a dialect at a release whose book does not have each dialect, for the grammars, or else the book
    /// whose list they take.
    pub fn list_for_grammars(&self, dialect: &str, release: &str) -> Result<&'static str, &'static str> {
        let find = |book: &str| of(&self.lists, dialect, book).next().map(|(sets, _)| *sets);
        let book = self.book(release).filter(|b| self.untold.iter().all(|u| !u.at.contains(b)));
        find(book.unwrap_or(self.without_book)).ok_or(self.without_list)
    }
}

/// The items of a list: directives, with blanks between them outside quotation marks.
fn items(list: &'static str) -> Vec<&'static str> {
    let mut quoted = false;
    let is_between = |c: char| {
        quoted ^= c == '"';
        c.is_whitespace() && !quoted
    };
    list.split(is_between).filter(|item| !item.is_empty()).collect()
}

/// That the directives of the lists are those of `directives/<vendor>.toml`, or named by `other-directives`, each of which is one
/// that file does not have and some list does.
fn are_directives(vendor: &str, items: impl Iterator<Item = &'static str>, document: &Document<&str>) -> Result<(), Problem> {
    let own = directive_files::of(vendor);
    let is_there = |name: &str| own.is_some_and(|d| d.names().any(|n| n.replace('-', "") == name));
    let without_no = |name: &str| name.strip_prefix("NO").map(str::to_string);
    let others = match document.get("other-directives") {
        None => Vec::new(),
        Some(_) => names(document.as_table(), "other-directives", "the file", "directive which directives/ lacks", |n| !is_there(n))?,
    };
    let mut used = Vec::new();
    for item in items {
        let name = item.split(['"', '(']).next().unwrap_or_default().replace('-', "");
        let bare = without_no(&name);
        let one_of = |is: &dyn Fn(&str) -> bool| is(&name) || bare.as_deref().is_some_and(is);
        if let Some(other) = others.iter().find(|o| one_of(&|n| n == **o)) {
            used.push(*other);
        } else if !one_of(&is_there) {
            return Err((format!("{item} is no directive of directives/{vendor}.toml: name it in other-directives if it is one"), None));
        }
    }
    match others.iter().find(|o| !used.contains(o)) {
        Some(other) => Err((format!("other-directives has {other}, which no list has"), document.get("other-directives").and_then(Item::span))),
        None => Ok(()),
    }
}

fn known(table: &dyn TableLike, of: &str, keys: &[&str]) -> Result<(), Problem> {
    match table.iter().find(|(key, _)| !keys.contains(key)) {
        Some((key, item)) => Err((format!("{of} has no {key}"), item.span())),
        None => Ok(()),
    }
}

fn needed(table: &dyn TableLike, key: &str, of: &str) -> Result<&'static str, Problem> {
    text(table, key, of)?.ok_or_else(|| (format!("{of} must have {key}"), None))
}

/// A list of texts, each of which `is_one` takes.
fn names(table: &dyn TableLike, key: &str, of: &str, what: &str, is_one: impl Fn(&str) -> bool) -> Result<Vec<&'static str>, Problem> {
    let item = table.get(key).ok_or_else(|| (format!("{of} must have {key}"), None))?;
    let all: Option<Vec<&str>> = item.as_array().and_then(|a| a.iter().map(Value::as_str).collect());
    let all = all.filter(|a| !a.is_empty()).ok_or_else(|| (format!("{key} of {of} must be a list of texts"), item.span()))?;
    match all.iter().find(|n| !is_one(n)) {
        Some(n) => Err((format!("{key} of {of} has {n}, which is no {what}"), item.span())),
        None => Ok(all.into_iter().map(kept).collect()),
    }
}

/// Rules with their values: each is one of the rule files, with a value which it can have.
fn rules(item: &Item, of: &str) -> Result<RuleValues, Problem> {
    let mut all = Vec::new();
    for (key, item) in table(item, of)?.iter() {
        let value = item.as_value().ok_or_else(|| (format!("{key} of {of} must be a value"), item.span()))?;
        crate::file::set(&mut crate::Rules::default(), key, value).map_err(|message| (format!("{of}: {key} {message}"), item.span()))?;
        all.push((kept(key), kept(value.to_string().trim())));
    }
    Ok(all)
}

/// The tables of `[[key]]`, each read by `read`, with its dialects and books.
fn of_books<T>(document: &Document<&str>, key: &str, keys: &[&str], is_dialect: impl Fn(&str, &dyn TableLike) -> bool, is_book: impl Fn(&str) -> bool, read: impl Fn(&dyn TableLike, &str) -> Result<T, Problem>) -> Result<Vec<Of<T>>, Problem> {
    let Some(item) = document.get(key) else { return Ok(Vec::new()) };
    let list = item.as_array_of_tables().ok_or_else(|| (format!("{key} must be [[{key}]]"), item.span()))?;
    let mut all: Vec<Of<T>> = Vec::new();
    for own in list.iter() {
        let one = || -> Result<Of<T>, Problem> {
            known(own, key, &[&["dialects", "at"], keys].concat())?;
            let dialects = names(own, "dialects", key, "dialect of this file", |d| is_dialect(d, own))?;
            let at = names(own, "at", key, "book in which it can be", &is_book)?;
            Ok(Of { dialects, at, what: read(own, key)? })
        };
        all.push(one().map_err(|(message, span)| (message, span.or(own.span())))?);
    }
    Ok(all)
}

/// That no dialect has two of them in one book.
fn once<T>(all: &[Of<T>], key: &str) -> Result<(), Problem> {
    for (i, one) in all.iter().enumerate() {
        for (dialect, book) in one.dialects.iter().flat_map(|d| one.at.iter().map(move |b| (d, b))) {
            if of(&all[..i], dialect, book).next().is_some() {
                return Err((format!("{key} is there twice for {dialect} in {book}"), None));
            }
        }
    }
    Ok(())
}

/// `file` is the name of the file without its ending: that of the vendor.
fn read(file: &str, source: &str) -> Result<DirectiveSets, Problem> {
    let document = Document::parse(source).map_err(|e| (e.message().trim().to_string(), e.span()))?;
    let what = "a file of directive sets";
    check_format(document.get("format"), what, FORMAT)?;
    let top = document.as_table();
    known(top, what, &["format", "vendor", "books", "each-dialect-from", "other-directives", "grammars", "directive", "without-dialect", "dialect", "differs", "untold", "list"])?;
    let span = |key: &str| document.get(key).and_then(Item::span);
    let name = needed(top, "vendor", what)?;
    if name != file {
        return Err((format!("this file is {file}.toml, but its vendor is {name}"), span("vendor")));
    }
    let vendor = releases::vendor(name).ok_or_else(|| (format!("{name} has no file of releases"), span("vendor")))?;

    let books = names(top, "books", what, "release", |b| vendor.find(b).is_some_and(|r| r.name == b && r.stands_for.is_none()))?;
    let place = |book: &&str| vendor.releases().iter().position(|r| r.name == *book);
    // The last one from which a release comes is its book, so none is before one from which it comes.
    if let Some(pair) = books.windows(2).find(|pair| place(&pair[0]) >= place(&pair[1])) {
        return Err((format!("books must be in the order of the releases, but {} is not after {}", pair[1], pair[0]), span("books")));
    }
    let from = needed(top, "each-dialect-from", what)?;
    let each_dialect_from = books.iter().position(|b| *b == from).ok_or_else(|| (format!("each-dialect-from is {from}, which is not one of books"), span("each-dialect-from")))?;
    let (before, after) = books.split_at(each_dialect_from);
    let changed = &after[..after.len() - 1];

    let missing = |key: &str| -> Problem { (format!("{what} must have {key}"), None) };
    let grammars = document.get("grammars").ok_or_else(|| missing("grammars"))?;
    let own = table(grammars, "grammars")?;
    known(own, "grammars", &["without-book", "without-list"])?;
    let book = |key: &str, of: &[&'static str]| -> Result<&'static str, Problem> {
        let book = needed(own, key, "grammars")?;
        if of.contains(&book) { Ok(book) } else { Err((format!("{key} of grammars is {book}, which is no book for it"), own.get(key).and_then(Item::span))) }
    };
    let (without_book, without_list) = (book("without-book", before)?, book("without-list", after)?);

    let mut directives = Vec::new();
    for (name, item) in document.get("directive").map(|i| table(i, "directive")).transpose()?.iter().flat_map(|t| t.iter()) {
        let own = table(item, name)?;
        known(own, name, &["page", "sets"])?;
        needed(own, "page", name)?;
        directives.push((kept(name), needed(own, "sets", name)?));
    }

    let mut dialects: Vec<Dialect> = Vec::new();
    for (name, item) in table(document.get("dialect").ok_or_else(|| missing("dialects"))?, "dialect")?.iter() {
        let dialect = dialect(name, item, &books).map_err(|(message, span)| (message, span.or(item.span())))?;
        let is_there = |n: &str| dialects.iter().any(|d| d.name.eq_ignore_ascii_case(n) || d.also.iter().any(|a| a.eq_ignore_ascii_case(n)));
        if let Some(twice) = std::iter::once(&dialect.name).chain(&dialect.also).find(|n| is_there(n)) {
            return Err((format!("the dialect {twice} is there twice"), item.span()));
        }
        dialects.push(dialect);
    }
    let without_dialect = match document.get("without-dialect") {
        None => Vec::new(),
        Some(item) => {
            let own = table(item, "without-dialect")?;
            known(own, "without-dialect", &["rules"])?;
            own.get("rules").map(|r| rules(r, "rules of without-dialect")).transpose()?.unwrap_or_default()
        }
    };
    // A rule which nothing sets back would stay after another DIALECT.
    for dialect in &dialects {
        if let Some((key, _)) = dialect.rules.iter().find(|(key, _)| !without_dialect.iter().any(|(k, _)| k == key)) {
            return Err((format!("without-dialect has no {key}, which the dialect {} sets", dialect.name), span("without-dialect")));
        }
    }

    let is_dialect = |name: &str, _: &dyn TableLike| dialects.iter().any(|d| d.name == name);
    // One which only the old books have has no list here.
    let is_dialect_of_list = |name: &str, own: &dyn TableLike| own.get("only-grammars").is_some() || is_dialect(name, own);
    let lists = of_books(&document, "list", &["sets", "only-grammars"], is_dialect_of_list, |b| before.contains(&b), |own, of| {
        let only_grammars = match own.get("only-grammars") {
            None => false,
            Some(item) if item.as_bool() == Some(true) => true,
            Some(item) => return Err((format!("only-grammars of {of} can only be true"), item.span())),
        };
        Ok((needed(own, "sets", of)?, only_grammars))
    })?;
    once(&lists, "list")?;
    let differs = of_books(&document, "differs", &["remove", "add"], is_dialect, |b| changed.contains(&b), |own, of| {
        let (remove, add) = (text(own, "remove", of)?, text(own, "add", of)?);
        if remove.or(add).is_none() {
            return Err((format!("{of} must have remove or add"), None));
        }
        Ok(Change { remove: remove.map(items).unwrap_or_default(), add: add.map(items).unwrap_or_default() })
    })?;
    let untold = of_books(&document, "untold", &["why"], is_dialect, |b| before.contains(&b) || changed.contains(&b), |own, of| needed(own, "why", of))?;
    once(&untold, "untold")?;
    // The settings would take the last list for it, in silence.
    for dialect in lists.iter().filter(|l| !l.what.1).flat_map(|l| &l.dialects) {
        let of_dialect = |book: &str| of(&lists, dialect, book).any(|(_, only_grammars)| !only_grammars) || of(&untold, dialect, book).next().is_some();
        if let Some(book) = before.iter().find(|book| !of_dialect(book)) {
            return Err((format!("{dialect} has neither a list nor untold in {book}"), span("list")));
        }
    }
    let of_lists = || directives.iter().map(|(_, sets)| *sets).chain(dialects.iter().map(|d| d.sets)).chain(lists.iter().map(|l| l.what.0)).flat_map(items);
    let all_items = of_lists().chain(differs.iter().flat_map(|d| d.what.remove.iter().chain(&d.what.add).copied()));
    are_directives(name, all_items, &document)?;
    Ok(DirectiveSets { vendor, books, each_dialect_from, without_book, without_list, directives, dialects, without_dialect, lists, differs, untold })
}

fn dialect(name: &str, item: &Item, books: &[&'static str]) -> Result<Dialect, Problem> {
    let own = table(item, name)?;
    known(own, name, &["page", "sets", "also", "called", "rules", "instead"])?;
    let called = match own.get("called") {
        None => None,
        Some(item) => {
            let of = format!("called of {name}");
            let called = table(item, &of)?;
            known(called, &of, &["name", "at"])?;
            Some((needed(called, "name", &of)?, names(called, "at", &of, "book", |b| books.contains(&b))?))
        }
    };
    let mut instead = Vec::new();
    for (directive, item) in own.get("instead").map(|i| table(i, &format!("instead of {name}"))).transpose()?.iter().flat_map(|t| t.iter()) {
        instead.push((kept(directive), rules(item, &format!("{directive} of instead of {name}"))?));
    }
    let dialect = Dialect {
        name: kept(name),
        page: needed(own, "page", name)?,
        sets: needed(own, "sets", name)?,
        also: if own.get("also").is_some() { names(own, "also", name, "name", |n| !n.is_empty())? } else { Vec::new() },
        called,
        rules: own.get("rules").map(|r| rules(r, &format!("rules of {name}"))).transpose()?.unwrap_or_default(),
        instead,
    };
    // One which the list does not have would never count.
    if let Some((directive, _)) = dialect.instead.iter().find(|(d, _)| !items(dialect.sets).contains(d)) {
        return Err((format!("instead of {name} has {directive}, which its list does not have"), own.get("instead").and_then(Item::span)));
    }
    Ok(dialect)
}
