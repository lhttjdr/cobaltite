//! Which release of a compiler has which directives, and which of their values and forms, where in a source they can be,
//! and defaults which differ by release, as data.
//!
//! `directives/<vendor>.toml` has them, by the releases of `releases/<vendor>.toml`: what is said of a release holds for
//! those which come from it too. See docs/execution/semantic-rules.md. What a directive does is told by
//! [`crate::options`].

use std::path::Path;
use std::sync::LazyLock;

use toml_edit::{Document, Item, TableLike};

use crate::releases::{self, Vendor};
use crate::{check_format, line_at, Problem, RuleError};

// `FILES`: those of `directives`, by the names of the vendors, as build.rs lists them.
include!(concat!(env!("OUT_DIR"), "/directive_files.rs"));

/// The version of the format of these files.
pub const FORMAT: i64 = 1;

/// Whether a release has something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    There,
    /// It has not, and why it is refused; `None` for the reason which the file gives for all directives.
    Missing(Option<&'static str>),
    /// No page tells whether it has: the code of the point which decides (unspecified/*.toml), and what is not told.
    Untold(&'static str, &'static str),
}

/// Where in a source a directive can be. From outside the source each can be given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InSource {
    Anywhere,
    /// Where it changes something, only before the first program.
    BeforeProgram,
    /// Only before the first line of code, by the word "初期" on its page; with why a later one is refused, where that is
    /// not told with the page.
    Initial(Option<&'static str>),
    /// The same by the word "最初の行".
    FirstLine(Option<&'static str>),
    /// Not in the source, and why.
    Never(&'static str),
}

impl InSource {
    /// Why it cannot be in the source at all.
    pub fn never(self) -> Option<&'static str> {
        match self {
            InSource::Never(why) => Some(why),
            _ => None,
        }
    }
}

/// From where on something holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Start {
    /// This release, and all which come from it.
    Release(&'static str),
    /// Every release of this level or above, on all lines of products.
    Level(u32),
}

/// What holds from the first release on, and what from later ones on, in the order of the releases.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Since<T> {
    first: T,
    later: Vec<(Start, T)>,
}

impl<T> Since<T> {
    fn at(&self, vendor: &Vendor, release: &str) -> &T {
        let holds = |start: &Start| match start {
            Start::Release(from) => vendor.descends(release, from),
            Start::Level(from) => vendor.meant(release).and_then(|r| r.level).is_some_and(|level| level >= *from),
        };
        self.later.iter().rev().find(|(start, _)| holds(start)).map_or(&self.first, |(_, what)| what)
    }
}

/// Which form of a directive is meant.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Which {
    Values(Vec<&'static str>),
    /// Any value but these.
    OtherThan(Vec<&'static str>),
    /// The form with NO, without a value.
    No,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Form {
    which: Which,
    state: Since<State>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Directive {
    /// As its page writes it.
    name: &'static str,
    /// Without hyphens, as it is found.
    bare: String,
    page: Option<&'static str>,
    state: Since<State>,
    in_source: Since<InSource>,
    /// The form which holds if none is given; `None` where the file does not say it.
    default: Since<Option<&'static str>>,
    forms: Vec<Form>,
}

/// The directives of a vendor of which something has to be said: not all of its releases have them, or not in all forms, or
/// it matters where in a source they are, or their default differs by release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Directives {
    vendor: &'static Vendor,
    /// Why a directive which a release does not have is refused, where it has no reason of its own; `None`: not for this.
    missing: Since<Option<&'static str>>,
    /// The other reasons, by their keys.
    why: Vec<(&'static str, &'static str)>,
    directives: Vec<Directive>,
}

static ALL: LazyLock<Vec<Directives>> = LazyLock::new(|| {
    // A built-in file which cannot be read is a defect of Cobaltite: the tests read them all.
    FILES.iter().map(|(name, text)| Directives::parse(&format!("directives/{name}.toml"), text).unwrap_or_else(|e| panic!("{e}"))).collect()
});

/// Those of Micro Focus.
pub fn micro_focus() -> &'static Directives {
    ALL.iter().find(|d| d.vendor.name == "MF").expect("directives/MF.toml is built in")
}

impl Directives {
    /// Reads a file of directives; `file` is its path, which has the name of the vendor and which errors tell.
    pub fn parse(file: &str, text: &str) -> Result<Directives, RuleError> {
        let vendor = Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        read(vendor, text).map_err(|(message, span): Problem| {
            RuleError { file: file.to_string(), line: span.map(|s| line_at(text, &s)), message }
        })
    }

    /// The names of those which the file has, as their pages write them.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.directives.iter().map(|d| d.name)
    }

    /// The text of `[why]` with this key.
    pub fn why(&self, key: &str) -> Option<&'static str> {
        self.why.iter().find(|(k, _)| *k == key).map(|(_, text)| *text)
    }

    /// A directive by its name, with hyphens or without; with NO before it too, which is the second.
    fn find(&self, name: &str) -> Option<(&Directive, bool)> {
        let name = name.replace('-', "");
        let find = |n: &str| self.directives.iter().find(|d| d.bare == n);
        find(&name).map(|d| (d, false)).or_else(|| name.strip_prefix("NO").and_then(find).map(|d| (d, true)))
    }

    /// The page of a directive, or of the one of which this is the form with NO.
    pub fn page(&self, name: &str) -> Option<&'static str> {
        self.find(name)?.0.page
    }

    /// Where in a source a directive can be, or its form with NO.
    pub fn in_source(&self, name: &str, release: &str) -> InSource {
        self.find(name).map_or(InSource::BeforeProgram, |(d, _)| *d.in_source.at(self.vendor, release))
    }

    /// The form of a directive which holds if none is given, as in a program: `NOFASTINIT`, `SOURCE-ENCODING"OEM"`. `None`
    /// where the file does not say it.
    pub fn default_form(&self, name: &str, release: &str) -> Option<&'static str> {
        *self.find(name)?.0.default.at(self.vendor, release)
    }

    /// The forms and the defaults which the file names, as in a program, but with the name without hyphens. Of a form for all
    /// values but some, these.
    pub fn forms_and_defaults(&self) -> Vec<String> {
        let mut all = Vec::new();
        for d in &self.directives {
            for form in &d.forms {
                match &form.which {
                    Which::Values(values) | Which::OtherThan(values) => all.extend(values.iter().map(|v| format!("{}\"{v}\"", d.bare))),
                    Which::No => all.push(format!("NO{}", d.bare)),
                }
            }
            for default in std::iter::once(&d.default.first).chain(d.default.later.iter().map(|(_, form)| form)).flatten() {
                let end = default.find('"').unwrap_or(default.len());
                all.push(default[..end].replace('-', "") + &default[end..]);
            }
        }
        all
    }

    /// Whether this release has a directive, or the one of which this is the form with NO; `None` if the file does not
    /// have it, which tells nothing of it.
    pub fn has(&self, name: &str, release: &str) -> Option<bool> {
        self.find(name).map(|(d, _)| *d.state.at(self.vendor, release) == State::There)
    }

    /// Why a directive, or its form with NO, is refused because this release does not have it. `None` if it has it, and
    /// where the file gives no reason, as for the last release: there it is told of each what is known of it.
    pub fn missing(&self, name: &str, release: &str) -> Option<&'static str> {
        match self.find(name)?.0.state.at(self.vendor, release) {
            // Only a form can be untold.
            State::There | State::Untold(..) => None,
            State::Missing(why) => why.or(*self.missing.at(self.vendor, release)),
        }
    }

    /// Why a directive is refused because this release does not have this value of it, or its form with NO, while it has the
    /// directive. The value is `None` if none is given.
    pub fn missing_form(&self, name: &str, value: Option<&str>, release: &str) -> Option<&'static str> {
        match self.form(name, value, release)? {
            State::Missing(why) => why,
            State::There | State::Untold(..) => None,
        }
    }

    /// The code of the point which decides whether this release has this value of a directive, or its form with NO, and what
    /// no page tells; `None` where the pages tell it.
    pub fn untold_form(&self, name: &str, value: Option<&str>, release: &str) -> Option<(&'static str, &'static str)> {
        match self.form(name, value, release)? {
            State::Untold(code, why) => Some((code, why)),
            State::There | State::Missing(_) => None,
        }
    }

    /// What the file says of this form at this release, if it names it.
    fn form(&self, name: &str, value: Option<&str>, release: &str) -> Option<State> {
        let (directive, is_no) = self.find(name)?;
        let find = |is: &dyn Fn(&Which) -> bool| directive.forms.iter().find(|f| is(&f.which));
        let form = match value {
            None if is_no => find(&|w| *w == Which::No),
            Some(value) if !is_no => find(&|w| matches!(w, Which::Values(all) if all.contains(&value)))
                .or_else(|| find(&|w| matches!(w, Which::OtherThan(all) if !all.contains(&value)))),
            _ => None,
        };
        form.map(|f| *f.state.at(self.vendor, release))
    }
}

/// The texts of a file are kept for the whole run, as the refusals of the options are.
fn kept(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

fn read(file: &str, source: &str) -> Result<Directives, Problem> {
    let document = Document::parse(source).map_err(|e| (e.message().trim().to_string(), e.span()))?;
    check_format(document.get("format"), "a file of directives", FORMAT)?;
    let vendor_item = document.get("vendor");
    let name = vendor_item.and_then(Item::as_str).ok_or_else(|| ("a file of directives must have vendor, a text".to_string(), vendor_item.and_then(Item::span)))?;
    if name != file {
        return Err((format!("this file is {file}.toml, but its vendor is {name}"), vendor_item.and_then(Item::span)));
    }
    let vendor = releases::vendor(name).filter(|v| v.name == name).ok_or_else(|| (format!("{name} has no file of releases"), vendor_item.and_then(Item::span)))?;

    let mut all = Directives { vendor, missing: Since { first: None, later: Vec::new() }, why: Vec::new(), directives: Vec::new() };
    if let Some(item) = document.get("why") {
        for (key, text) in table(item, "why")?.iter() {
            let text = text.as_str().filter(|t| !t.is_empty()).ok_or_else(|| (format!("{key} of why must be a text"), text.span()))?;
            all.why.push((kept(key), kept(text)));
        }
    }
    if let Some(item) = document.get("missing") {
        let missing = table(item, "missing")?;
        known(missing, "missing", &["since"])?;
        all.missing.later = later(vendor, missing, "missing", |item, of| match (item.as_str(), item.as_bool()) {
            (Some(text), _) if !text.is_empty() => Ok(Some(kept(text))),
            (_, Some(false)) => Ok(None),
            _ => Err((format!("since of {of} must be a text or false"), item.span())),
        })?;
    }
    let mut used = Vec::new();
    for (name, item) in document.iter().filter(|(k, _)| !["format", "vendor", "why", "missing"].contains(k)) {
        // The names of directives are in capitals, so that no key of the file can be taken for one.
        if !name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-') {
            return Err((format!("a file of directives has no {name}"), item.span()));
        }
        let directive = directive(&all, &mut used, name, item).map_err(|(message, span)| (message, span.or(item.span())))?;
        all.directives.push(directive);
    }
    if let Some((key, _)) = all.why.iter().find(|(key, _)| !used.contains(key)) {
        let span = document.get("why").and_then(|w| w.get(key)).and_then(Item::span);
        return Err((format!("no directive uses the text {key} of why"), span));
    }
    Ok(all)
}

fn table<'a>(item: &'a Item, of: &str) -> Result<&'a dyn TableLike, Problem> {
    item.as_table_like().ok_or_else(|| (format!("{of} must be a table"), item.span()))
}

/// That a table has no other keys than these.
fn known(table: &dyn TableLike, of: &str, keys: &[&str]) -> Result<(), Problem> {
    match table.iter().find(|(key, _)| !keys.contains(key)) {
        Some((key, item)) => Err((format!("{of} has no {key}"), item.span())),
        None => Ok(()),
    }
}

/// A directive of the file; `all` has what was read before it, and `used` takes the keys of the texts which it names.
fn directive(all: &Directives, used: &mut Vec<&'static str>, name: &str, item: &Item) -> Result<Directive, Problem> {
    let bare = name.replace('-', "");
    // One with NO before it would be the form of the other, whichever comes first.
    let with_no = format!("NO{bare}");
    if let Some(other) = all.find(name).map(|(d, _)| d).or_else(|| all.directives.iter().find(|d| d.bare == with_no)) {
        return Err((format!("{name} is there already, as {}", other.name), None));
    }
    let own = table(item, name)?;
    known(own, name, &["page", "has", "why", "set", "set-why", "default", "since", "form"])?;
    let page = match own.get("page") {
        None => None,
        Some(item) => Some(item.as_str().filter(|t| !t.is_empty()).map(kept).ok_or_else(|| (format!("page of {name} must be a text"), item.span()))?),
    };
    let mut state = Since { first: state(all, used, own, name)?.unwrap_or(State::There), later: Vec::new() };
    let mut in_source = Since { first: place(all, used, own, name, page)?.unwrap_or(InSource::BeforeProgram), later: Vec::new() };
    let mut default = Since { first: default_form(own, name)?.flatten(), later: Vec::new() };
    let entries = later(all.vendor, own, name, |item, of| {
        let of = format!("since of {of}");
        let own = table(item, &of)?;
        known(own, &of, &["has", "why", "set", "set-why", "default"])?;
        let entry = (self::state(all, used, own, &of)?, place(all, used, own, &of, page)?, default_form(own, name)?);
        match entry {
            (None, None, None) => Err((format!("{of} must say what it has"), item.span())),
            entry => Ok(entry),
        }
    })?;
    // What an entry does not say stays as it was.
    for (start, (has, set, form)) in entries {
        state.later.extend(has.map(|s| (start, s)));
        in_source.later.extend(set.map(|s| (start, s)));
        default.later.extend(form.map(|f| (start, f)));
    }
    let mut forms: Vec<Form> = Vec::new();
    if let Some(item) = own.get("form") {
        let list = item.as_array_of_tables().ok_or_else(|| (format!("form of {name} must be [[{name}.form]]"), item.span()))?;
        for own in list.iter() {
            let of = format!("a form of {name}");
            let form = form(all, used, own, &of).map_err(|(message, span)| (message, span.or(own.span())))?;
            // One which two forms name would be that of the first, whatever the second says.
            let twice = |a: &Which, b: &Which| match (a, b) {
                (Which::Values(a), Which::Values(b)) => a.iter().any(|v| b.contains(v)),
                (Which::OtherThan(_), Which::OtherThan(_)) | (Which::No, Which::No) => true,
                _ => false,
            };
            if forms.iter().any(|f| twice(&f.which, &form.which)) {
                return Err((format!("{of} is there twice"), own.span()));
            }
            forms.push(form);
        }
    }
    Ok(Directive { name: kept(name), bare, page, state, in_source, default, forms })
}

fn form(all: &Directives, used: &mut Vec<&'static str>, own: &dyn TableLike, of: &str) -> Result<Form, Problem> {
    known(own, of, &["value", "other-than", "no", "has", "point", "why", "since"])?;
    let values = |key: &str, item: &Item| -> Result<Vec<&'static str>, Problem> {
        let list = match (item.as_str(), item.as_array()) {
            (Some(one), _) => Some(vec![kept(one)]),
            (_, Some(list)) => list.iter().map(|v| v.as_str().map(kept)).collect(),
            _ => None,
        };
        let list = list.ok_or_else(|| (format!("{key} of {of} must be a text or a list of texts"), item.span()))?;
        // The values of a program are compared in capitals, so another one would never be found.
        if let Some(small) = list.iter().find(|v| v.to_uppercase() != **v) {
            return Err((format!("{key} of {of} must be in capitals: {small}"), item.span()));
        }
        Ok(list)
    };
    let which = match (own.get("value"), own.get("other-than"), own.get("no")) {
        (Some(item), None, None) => Which::Values(values("value", item)?),
        (None, Some(item), None) => Which::OtherThan(values("other-than", item)?),
        (None, None, Some(item)) if item.as_bool() == Some(true) => Which::No,
        (None, None, Some(item)) => return Err((format!("no of {of} can only be true"), item.span())),
        _ => return Err((format!("{of} must have one of value, other-than and no"), None)),
    };
    let first = state(all, used, own, of)?.unwrap_or(State::There);
    let later = later(all.vendor, own, of, |item, of| {
        let of = format!("since of {of}");
        let own = table(item, &of)?;
        known(own, &of, &["has", "point", "why"])?;
        state(all, used, own, &of)?.ok_or_else(|| (format!("{of} must say what it has"), item.span()))
    })?;
    let state = Since { first, later };
    if std::iter::once(&state.first).chain(state.later.iter().map(|(_, s)| s)).any(|s| *s == State::Missing(None)) {
        return Err((format!("{of} must say why where it is missing"), None));
    }
    Ok(Form { which, state })
}

/// The text of `[why]` which `key` of a table names.
fn text_of(all: &Directives, used: &mut Vec<&'static str>, key: &str, item: &Item, of: &str) -> Result<&'static str, Problem> {
    let found = item.as_str().and_then(|name| all.why.iter().find(|(k, _)| *k == name));
    let (name, text) = found.ok_or_else(|| (format!("{key} of {of} must be a key of [why]"), item.span()))?;
    used.push(*name);
    Ok(*text)
}

/// `has`, or `point`, and `why` of a directive, of a form or of a `since`; `None` if it says nothing of them.
fn state(all: &Directives, used: &mut Vec<&'static str>, own: &dyn TableLike, of: &str) -> Result<Option<State>, Problem> {
    let why = own.get("why");
    match (own.get("has"), own.get("point")) {
        (Some(_), Some(item)) => Err((format!("{of} has both has and point"), item.span())),
        (None, Some(item)) => {
            let point = item.as_str().and_then(|code| crate::unspecified::registry().point(code)).filter(|p| Some(p.code.as_str()) == item.as_str());
            let point = point.ok_or_else(|| (format!("point of {of} must be the code of a point of unspecified/*.toml"), item.span()))?;
            let why = why.ok_or_else(|| (format!("{of} must say why no page tells it"), item.span()))?;
            Ok(Some(State::Untold(&point.code, text_of(all, used, "why", why, of)?)))
        }
        (Some(item), None) => match (item.as_bool(), why) {
            (None, _) => Err((format!("has of {of} must be true or false"), item.span())),
            (Some(true), Some(why)) => Err((format!("{of} has a why, but is there"), why.span())),
            (Some(true), None) => Ok(Some(State::There)),
            (Some(false), why) => Ok(Some(State::Missing(why.map(|item| text_of(all, used, "why", item, of)).transpose()?))),
        },
        (None, None) => match why {
            Some(why) => Err((format!("{of} has a why, but does not say what it has"), why.span())),
            None => Ok(None),
        },
    }
}

/// `set` and `set-why` of a directive or of a `since`; `None` if it says nothing of them.
fn place(all: &Directives, used: &mut Vec<&'static str>, own: &dyn TableLike, of: &str, page: Option<&str>) -> Result<Option<InSource>, Problem> {
    let why = own.get("set-why");
    let Some(item) = own.get("set") else {
        return match why {
            Some(why) => Err((format!("{of} has a set-why, but no set"), why.span())),
            None => Ok(None),
        };
    };
    let text = why.map(|item| text_of(all, used, "set-why", item, of)).transpose()?;
    let place = match (item.as_str(), text) {
        (Some("any" | "before-program"), Some(_)) => return Err((format!("{of} has a set-why, which its set does not need"), item.span())),
        (Some("any"), None) => InSource::Anywhere,
        (Some("before-program"), None) => InSource::BeforeProgram,
        // The usual text names the page.
        (Some("initial" | "first-line"), None) if page.is_none() => return Err((format!("{of} needs a page or a set-why for its set"), item.span())),
        (Some("initial"), text) => InSource::Initial(text),
        (Some("first-line"), text) => InSource::FirstLine(text),
        (Some("never"), Some(text)) => InSource::Never(text),
        (Some("never"), None) => return Err((format!("{of} must have a set-why for its set"), item.span())),
        _ => return Err((format!("set of {of} must be any, initial, first-line, before-program or never"), item.span())),
    };
    Ok(Some(place))
}

/// `default` of the directive `name` or of a `since` of it: a form of it, or `Some(None)` for false; `None` if it is not there.
fn default_form(own: &dyn TableLike, name: &str) -> Result<Option<Option<&'static str>>, Problem> {
    let Some(item) = own.get("default") else { return Ok(None) };
    if item.as_bool() == Some(false) {
        return Ok(Some(None));
    }
    let is_form = |form: &str| {
        let value = |rest: &str| rest.is_empty() || rest.len() > 2 && rest.starts_with('"') && rest.ends_with('"') && rest.to_uppercase() == rest;
        form.strip_prefix(name).is_some_and(value) || form.strip_prefix("NO") == Some(name)
    };
    match item.as_str().filter(|form| is_form(form)) {
        Some(form) => Ok(Some(Some(kept(form)))),
        None => Err((format!("default of {name} must be a form of it, as NO{name} or {name}\"1\", or false"), item.span())),
    }
}

/// What `since` of a table says, each read by `read`, which gets the name of the table too.
fn later<T>(vendor: &Vendor, own: &dyn TableLike, of: &str, mut read: impl FnMut(&Item, &str) -> Result<T, Problem>) -> Result<Vec<(Start, T)>, Problem> {
    let Some(since) = own.get("since") else { return Ok(Vec::new()) };
    let mut all: Vec<(Start, T)> = Vec::new();
    let mut last = None;
    for (key, item) in table(since, &format!("since of {of}"))?.iter() {
        let wrong = |message: String| Err((message, item.span()));
        let releases = vendor.releases();
        let (start, place) = match key.strip_prefix("level ") {
            Some(level) => {
                let level = level.parse::<u32>().ok().filter(|l| vendor.has_level(*l));
                let Some(level) = level else { return wrong(format!("since of {of} names \"{key}\", which no release has")) };
                (Start::Level(level), releases.iter().position(|r| r.stands_for.is_none() && r.level >= Some(level)))
            }
            None => match releases.iter().position(|r| r.name == key) {
                None => return wrong(format!("since of {of} names {key}, which is no release of {}", vendor.name)),
                // It is one release, but reads as all of its level, which can be on two lines.
                Some(at) if releases[at].stands_for.is_some() => {
                    let level = releases[at].level.unwrap_or_default();
                    return wrong(format!("since of {of} names {key}, which only stands for a release: give that release, or \"level {level}\""));
                }
                Some(at) => (Start::Release(releases[at].name), Some(at)),
            },
        };
        // The last one which holds counts, so a release must not be after one which comes from it.
        if last.is_some() && place <= last {
            return wrong(format!("since of {of} must be in the order of the releases, but {key} is not after the one before it"));
        }
        last = place;
        all.push((start, read(item, of)?));
    }
    Ok(all)
}
