//! Which release of a compiler has which directives, and which of their values and forms, where in a source they can be,
//! and defaults which differ by release, as data.
//!
//! `directives/<vendor>.toml` has them, by the releases of `releases/<vendor>.toml`: what is said of a release holds for
//! those which come from it too. See docs/execution/semantic-rules.md. What a directive does is told by
//! [`crate::options`].

use std::path::Path;
use std::sync::LazyLock;

use toml_edit::{Document, Item, TableLike, Value};

use crate::file::Lines;
use crate::layers::Has;
use crate::releases::{self, kept, later, table, Since, Vendor};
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
    /// Not in the source, by "不可", "なし" or "No" on its page; with what the page says, where the usual text does not.
    Never(Option<&'static str>),
}

/// What a form of a directive does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Changes nothing.
    Nothing,
    /// Refused, with this text as the reason; empty for none.
    Refused(&'static str),
    /// Taken only from outside the source; the text is why not in it.
    OutsideOnly(&'static str),
    /// The form is there, and what it does is for a point of the registry of unspecified behaviour to decide: its code, and
    /// the text of the place.
    Point(&'static str, &'static str),
    /// Rules of the rule files, as TOML text per key, and whether the evidence is open (`Open`), else from the manual.
    Rules(Vec<(&'static str, &'static str)>, bool),
    /// Fields of [`Settings`](crate::options::Settings), by their names in `options.rs`.
    Setting(Vec<(&'static str, SettingValue)>),
    /// A Rust function of `options.rs`, by its name, for what computes.
    Code(&'static str),
}

/// A value of a setting of an outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingValue {
    Bool(bool),
    Int(i64),
    Text(&'static str),
}

/// Which form of a directive is meant.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Which {
    /// The form with NO before the name.
    no: bool,
    /// No argument, in parentheses: told from a plain form (`LIST()` against `LIST`).
    empty_parens: bool,
    kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind {
    Values(Vec<&'static str>),
    /// Any value but these.
    OtherThan(Vec<&'static str>),
    /// No argument.
    Plain,
    /// Not one argument: none, or more than one.
    NoValue,
    /// Any arguments.
    Any,
}

impl Which {
    /// Whether a directive written with `name` and these arguments is this form; `is_no` tells whether `name` is the form
    /// with NO of the directive, and `parenthesized` whether its arguments are in parentheses.
    fn matches(&self, is_no: bool, arguments: &[String], parenthesized: bool) -> bool {
        if self.no != is_no {
            return false;
        }
        let argument = match arguments {
            [one] => Some(one.as_str()),
            _ => None,
        };
        match &self.kind {
            Kind::Values(values) => argument.is_some_and(|a| values.contains(&a)),
            Kind::OtherThan(values) => argument.is_some_and(|a| !values.contains(&a)),
            Kind::Plain => arguments.is_empty() && (!self.empty_parens || parenthesized),
            Kind::NoValue => argument.is_none(),
            Kind::Any => true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Form {
    which: Which,
    state: Since<State>,
    says_state: bool,
    /// Where in a source this form can be, where its place differs from that of the directive.
    in_source: Option<InSource>,
    /// What the form does, where the file says it; by release where that differs. `None`: the file does not say (the form
    /// is there only to tell its presence).
    outcome: Since<Option<Outcome>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Directive {
    /// As its page writes it.
    name: &'static str,
    /// Where it is in the file.
    line: u32,
    /// Without hyphens, as it is found.
    bare: String,
    page: Option<&'static str>,
    state: Since<State>,
    in_source: Since<InSource>,
    /// Whether the file says `has` and `set` for the first release, not only for later ones.
    says_state: bool,
    says_place: bool,
    /// The form which holds if none is given; `None` where the file does not say it.
    default: Since<Option<&'static str>>,
    forms: Vec<Form>,
}

impl Directive {
    /// The rules which its forms set.
    fn rules(&self) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
        let outcomes = self.forms.iter().flat_map(|f| std::iter::once(&f.outcome.first).chain(f.outcome.later.iter().map(|(_, o)| o)));
        outcomes.flatten().filter_map(|o| if let Outcome::Rules(rules, _) = o { Some(rules.iter().copied()) } else { None }).flatten()
    }
}

/// The directives of a vendor of which something has to be said: not all of its releases have them, or not in all forms, or
/// it matters where in a source they are, or their default differs by release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Directives {
    vendor: &'static Vendor,
    /// Its path, as errors tell it.
    file: String,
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

/// Those of a vendor, by its name; `None` if there is no file of them.
pub fn of(vendor: &str) -> Option<&'static Directives> {
    ALL.iter().find(|d| d.vendor.name == vendor)
}

/// Those of Micro Focus.
pub fn micro_focus() -> &'static Directives {
    ALL.iter().find(|d| d.vendor.name == "MF").expect("directives/MF.toml is built in")
}

impl Directives {
    /// Reads a file of directives; `file` is its path, which has the name of the vendor and which errors tell.
    pub fn parse(file: &str, text: &str) -> Result<Directives, RuleError> {
        let vendor = Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        read(file, vendor, text).map_err(|(message, span): Problem| {
            RuleError { file: file.to_string(), line: span.map(|s| line_at(text, &s)), message }
        })
    }

    /// `[directive]` and `[why]` of a rule file of a user. Of a directive which Cobaltite knows it can only say which releases
    /// have it: the grammars read directives too, and would not follow it.
    pub(crate) fn of_user(file: &str, vendor: &'static Vendor, source: &str, document: &Document<&str>) -> Result<Directives, Problem> {
        let mut all = Directives { vendor, file: file.to_string(), missing: Since { first: None, later: Vec::new() }, why: texts(document)?, directives: Vec::new() };
        let mut used = Vec::new();
        if let Some(item) = document.get("directive") {
            let built_in = of(vendor.name).ok_or_else(|| (format!("the directives of {} are no data yet, so a rule file cannot add any", vendor.name), item.span()))?;
            for (name, item) in table(item, "directive")?.iter() {
                if name.is_empty() || !name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-') {
                    return Err((format!("the name of a directive is in capitals: {name}"), item.span()));
                }
                let bare = name.replace('-', "");
                if ELSEWHERE.iter().any(|e| bare == *e || bare.strip_prefix("NO") == Some(e)) {
                    return Err((format!("{name} counts when the source is read, so a rule file cannot say anything of it"), item.span()));
                }
                // One which begins with NO is the form of another, by whose name the file has to say it.
                if let Some((other, true)) = built_in.find(name) {
                    return Err((format!("{name} is the form with NO of {}: use that name, and no = true for this form", other.name), item.span()));
                }
                of_user_only(table(item, name)?, name, built_in.find(name).is_none())?;
                let mut directive = directive(&all, &mut used, name, item).map_err(|(message, span)| (message, span.or(item.span())))?;
                directive.line = item.span().map_or(0, |span| line_at(source, &span));
                let states = || std::iter::once(&directive.state.first).chain(directive.state.later.iter().map(|(_, s)| s));
                if states().any(|s| *s == State::Missing(None)) {
                    return Err((format!("{name} must say why where it is missing"), item.span()));
                }
                for (key, value) in directive.rules() {
                    let value: Value = value.parse().expect("it is written so");
                    crate::file::set(&mut crate::Rules::default(), key, &value).map_err(|message| (format!("{name}: {key} {message}"), item.span()))?;
                }
                all.directives.push(directive);
            }
        }
        all_used(&all, &used, document)?;
        Ok(all)
    }

    /// Another file adds releases.
    pub(crate) fn set_vendor(&mut self, vendor: &'static Vendor) {
        self.vendor = vendor;
    }

    /// Whether this file, of a user, says that a release has a directive or its form with NO, or why it has not; `None` if it
    /// says nothing of it.
    pub(crate) fn says_missing(&self, name: &str, release: &str) -> Option<Option<&'static str>> {
        let (d, _) = self.find(name)?;
        let state = d.state.later_at(self.vendor, release).or(d.says_state.then_some(&d.state.first))?;
        Some(if let State::Missing(why) = state { *why } else { None })
    }

    /// The same of a value of a directive.
    pub(crate) fn says_missing_form(&self, name: &str, value: Option<&str>, release: &str) -> Option<Option<&'static str>> {
        let form = self.named_form(name, value)?;
        let state = form.state.later_at(self.vendor, release).or(form.says_state.then_some(&form.state.first))?;
        Some(if let State::Missing(why) = state { *why } else { None })
    }

    /// Where this file, of a user, says that a directive, written with these arguments, can be in a source: what it says of the
    /// first form which matches, else what it says of the directive.
    pub(crate) fn says_place(&self, name: &str, arguments: &[String], parenthesized: bool, release: &str) -> Option<InSource> {
        let (d, is_no) = self.find(name)?;
        let of_form = d.forms.iter().find(|f| f.which.matches(is_no, arguments, parenthesized)).and_then(|f| f.in_source);
        of_form.or_else(|| d.in_source.later_at(self.vendor, release).or(d.says_place.then_some(&d.in_source.first)).copied())
    }

    /// The name of a directive as its page writes it, and the line where the file has it.
    pub fn written(&self, name: &str) -> Option<(&'static str, u32)> {
        self.find(name).map(|(d, _)| (d.name, d.line))
    }

    /// The path of the file, as `directives/MF.toml`.
    pub fn file(&self) -> &str {
        &self.file
    }

    /// The values which the file names of a directive, and whether this release has them. `is_under`: another file under this
    /// one has the directive too, so that a value of which this one only says what it does is not said to be there.
    pub(crate) fn values(&self, name: &str, release: &str, is_under: bool) -> Vec<(String, Has)> {
        let Some((d, _)) = self.find(name) else { return Vec::new() };
        let mut all = Vec::new();
        for form in &d.forms {
            let Kind::Values(values) = &form.which.kind else { continue };
            let is_said = !is_under || form.says_state || form.state.later_at(self.vendor, release).is_some();
            let has = match form.state.at(self.vendor, release) {
                _ if !is_said => Has::NotSaid,
                State::There => Has::Yes,
                State::Missing(why) => Has::No(why.unwrap_or_default()),
                State::Untold(code, why) => Has::Untold(code, why),
            };
            all.extend(values.iter().map(|v| (v.to_string(), has)));
        }
        all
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

    /// Where in a source a directive, written with these arguments, can be: the place of the first form which matches, where it
    /// has one, else that of the directive.
    pub fn place_of(&self, name: &str, arguments: &[String], parenthesized: bool, release: &str) -> InSource {
        let Some((directive, is_no)) = self.find(name) else { return InSource::BeforeProgram };
        if let Some(place) = directive.forms.iter().find(|f| f.which.matches(is_no, arguments, parenthesized)).and_then(|f| f.in_source) {
            return place;
        }
        *directive.in_source.at(self.vendor, release)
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
                match &form.which.kind {
                    Kind::Values(values) | Kind::OtherThan(values) => all.extend(values.iter().map(|v| format!("{}\"{v}\"", d.bare))),
                    Kind::Plain | Kind::NoValue | Kind::Any => {
                        let name = if form.which.no { format!("NO{}", d.bare) } else { d.bare.clone() };
                        all.push(if form.which.empty_parens { format!("{name}()") } else { name });
                    }
                }
            }
            for default in std::iter::once(&d.default.first).chain(d.default.later.iter().map(|(_, form)| form)).flatten() {
                let end = default.find('"').unwrap_or(default.len());
                all.push(default[..end].replace('-', "") + &default[end..]);
            }
        }
        all
    }

    /// What this directive, written with `name` and these arguments, does at `release`: the first form of the directive
    /// which matches it and says what it does there; `None` where the file does not say.
    pub fn outcome(&self, name: &str, arguments: &[String], parenthesized: bool, release: &str) -> Option<&Outcome> {
        let (directive, is_no) = self.find(name)?;
        directive.forms.iter().find_map(|f| {
            if !f.which.matches(is_no, arguments, parenthesized) {
                return None;
            }
            f.outcome.at(self.vendor, release).as_ref()
        })
    }

    /// The names of the settings which the forms set, as fields of `Settings` of `options.rs`.
    pub fn setting_keys(&self) -> Vec<&'static str> {
        let mut all = Vec::new();
        for d in &self.directives {
            for form in &d.forms {
                for outcome in std::iter::once(&form.outcome.first).chain(form.outcome.later.iter().map(|(_, o)| o)).flatten() {
                    if let Outcome::Setting(fields) = outcome {
                        all.extend(fields.iter().map(|(key, _)| *key));
                    }
                }
            }
        }
        all
    }

    /// The codes of the Rust functions which the forms name (`code`).
    pub fn codes(&self) -> Vec<&'static str> {
        let mut all = Vec::new();
        for d in &self.directives {
            for form in &d.forms {
                for outcome in std::iter::once(&form.outcome.first).chain(form.outcome.later.iter().map(|(_, o)| o)).flatten() {
                    if let Outcome::Code(code) = outcome {
                        all.push(*code);
                    }
                }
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
        self.named_form(name, value).map(|f| *f.state.at(self.vendor, release))
    }

    fn named_form(&self, name: &str, value: Option<&str>) -> Option<&Form> {
        let (directive, is_no) = self.find(name)?;
        let find = |is: &dyn Fn(&Which) -> bool| directive.forms.iter().find(|f| is(&f.which));
        match value {
            None if is_no => find(&|w| w.no && matches!(&w.kind, Kind::NoValue | Kind::Plain)),
            Some(value) if !is_no => find(&|w| !w.no && matches!(&w.kind, Kind::Values(all) if all.contains(&value)))
                .or_else(|| find(&|w| !w.no && matches!(&w.kind, Kind::OtherThan(all) if !all.contains(&value)))),
            _ => None,
        }
    }
}

/// `file` is the path, and `stem` its name without the ending.
fn read(file: &str, stem: &str, source: &str) -> Result<Directives, Problem> {
    let document = Document::parse(source).map_err(|e| (e.message().trim().to_string(), e.span()))?;
    check_format(document.get("format"), "a file of directives", FORMAT)?;
    let vendor_item = document.get("vendor");
    let name = vendor_item.and_then(Item::as_str).ok_or_else(|| ("a file of directives must have vendor, a text".to_string(), vendor_item.and_then(Item::span)))?;
    if name != stem {
        return Err((format!("this file is {stem}.toml, but its vendor is {name}"), vendor_item.and_then(Item::span)));
    }
    let vendor = releases::vendor(name).filter(|v| v.name == name).ok_or_else(|| (format!("{name} has no file of releases"), vendor_item.and_then(Item::span)))?;

    let mut all = Directives { vendor, file: file.to_string(), missing: Since { first: None, later: Vec::new() }, why: Vec::new(), directives: Vec::new() };
    all.why = texts(&document)?;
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
    let lines = Lines::new(source);
    for (name, item) in document.iter().filter(|(k, _)| !["format", "vendor", "why", "missing"].contains(k)) {
        // The names of directives are in capitals, so that no key of the file can be taken for one.
        if !name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-') {
            return Err((format!("a file of directives has no {name}"), item.span()));
        }
        let mut directive = directive(&all, &mut used, name, item).map_err(|(message, span)| (message, span.or(item.span())))?;
        directive.line = item.span().map_or(0, |span| lines.at(&span));
        all.directives.push(directive);
    }
    all_used(&all, &used, &document)?;
    Ok(all)
}

/// The texts of `[why]`.
fn texts(document: &Document<&str>) -> Result<Vec<(&'static str, &'static str)>, Problem> {
    let mut all = Vec::new();
    if let Some(item) = document.get("why") {
        for (key, text) in table(item, "why")?.iter() {
            let text = text.as_str().filter(|t| !t.is_empty()).ok_or_else(|| (format!("{key} of why must be a text"), text.span()))?;
            all.push((kept(key), kept(text)));
        }
    }
    Ok(all)
}

/// That a directive uses each of them.
fn all_used(all: &Directives, used: &[&'static str], document: &Document<&str>) -> Result<(), Problem> {
    match all.why.iter().find(|(key, _)| !used.contains(key)) {
        Some((key, _)) => Err((format!("no directive uses the text {key} of why"), document.get("why").and_then(|w| w.get(key)).and_then(Item::span))),
        None => Ok(()),
    }
}

/// Those which count when the source is read or for other directives, so that no file has them.
const ELSEWHERE: &[&str] = &["SOURCEFORMAT", "BS2000OFFLOAD", "CONSTANT", "DEFINE", "PREPROCESS", "P", "ENDP"];

/// That a directive of a rule file of a user says only what such a file can. `outcomes`: whether it can say what a form does.
fn of_user_only(own: &dyn TableLike, of: &str, outcomes: bool) -> Result<(), Problem> {
    for (key, item) in own.iter() {
        match key {
            "default" | "point" | "unsettled" | "unsettled-why" | "setting" | "code" => {
                return Err((format!("{of} cannot have {key} in a rule file: only the built-in files name what is in the code"), item.span()));
            }
            _ if !outcomes && (OUTCOME_KEYS.contains(&key) || key == "open") => {
                return Err((format!("{of} cannot have {key}: Cobaltite knows this directive, and a rule file can only say which releases have it; give the rules themselves instead"), item.span()));
            }
            "since" => {
                for (_, item) in item.as_table_like().iter().flat_map(|t| t.iter()) {
                    if let Some(entry) = item.as_table_like() {
                        of_user_only(entry, of, outcomes)?;
                    }
                }
            }
            "form" => {
                for form in item.as_array_of_tables().iter().flat_map(|a| a.iter()) {
                    of_user_only(form, of, outcomes)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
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
            let form = form(all, used, own, &of, page).map_err(|(message, span)| (message, span.or(own.span())))?;
            // One which two forms name would be that of the first, whatever the second says.
            let twice = |a: &Which, b: &Which| {
                if a.no != b.no || a.empty_parens != b.empty_parens {
                    return false;
                }
                match (&a.kind, &b.kind) {
                    (Kind::Values(a), Kind::Values(b)) => a.iter().any(|v| b.contains(v)),
                    (Kind::OtherThan(_), Kind::OtherThan(_)) | (Kind::Plain, Kind::Plain) | (Kind::Any, Kind::Any) => true,
                    _ => false,
                }
            };
            if forms.iter().any(|f| twice(&f.which, &form.which)) {
                return Err((format!("{of} is there twice"), own.span()));
            }
            forms.push(form);
        }
    }
    let (says_state, says_place) = (own.get("has").is_some(), own.get("set").is_some());
    Ok(Directive { name: kept(name), line: 0, bare, page, state, in_source, says_state, says_place, default, forms })
}

/// The keys of an outcome of a form.
const OUTCOME_KEYS: &[&str] = &["nothing", "refused", "outside-only", "unsettled", "rules", "setting", "code"];

fn form(all: &Directives, used: &mut Vec<&'static str>, own: &dyn TableLike, of: &str, page: Option<&str>) -> Result<Form, Problem> {
    let mut keys: Vec<&str> = vec!["value", "other-than", "no", "plain", "no-value", "any", "empty-parens", "set", "set-why", "has", "point", "why", "since"];
    keys.extend(OUTCOME_KEYS.iter().copied());
    keys.push("open");
    keys.push("unsettled-why");
    known(own, of, &keys)?;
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
    let no = match own.get("no") {
        None => false,
        Some(item) if item.as_bool() == Some(true) => true,
        Some(item) => return Err((format!("no of {of} can only be true"), item.span())),
    };
    let kind = match (own.get("value"), own.get("other-than"), own.get("plain"), own.get("no-value"), own.get("any"), own.get("empty-parens")) {
        (Some(item), None, None, None, None, None) => Kind::Values(values("value", item)?),
        (None, Some(item), None, None, None, None) => Kind::OtherThan(values("other-than", item)?),
        (None, None, Some(item), None, None, None) if item.as_bool() == Some(true) => Kind::Plain,
        (None, None, None, Some(item), None, None) if item.as_bool() == Some(true) => Kind::NoValue,
        (None, None, None, None, Some(item), None) if item.as_bool() == Some(true) => Kind::Any,
        (None, None, None, None, None, Some(item)) if item.as_bool() == Some(true) => Kind::Plain,
        (None, None, Some(item), None, None, None) | (None, None, None, Some(item), None, None) | (None, None, None, None, Some(item), None) => {
            return Err((format!("plain, no-value and any of {of} can only be true"), item.span()))
        }
        (None, None, None, None, None, Some(item)) => return Err((format!("empty-parens of {of} can only be true"), item.span())),
        (None, None, None, None, None, None) if no => Kind::NoValue,
        _ => return Err((format!("{of} must have one of value, other-than, plain, empty-parens, no-value and any"), None)),
    };
    let empty_parens = own.get("empty-parens").is_some();
    let which = Which { no, empty_parens, kind };
    let in_source = place(all, used, own, of, page)?;
    let first = state(all, used, own, of)?.unwrap_or(State::There);
    let first_outcome = outcome_of(own, of)?;
    let entries = later(all.vendor, own, of, |item, of| {
        let of = format!("since of {of}");
        let own = table(item, &of)?;
        let mut keys: Vec<&str> = vec!["has", "point", "why"];
        keys.extend(OUTCOME_KEYS.iter().copied());
        keys.push("open");
        keys.push("unsettled-why");
        known(own, &of, &keys)?;
        let state = state(all, used, own, &of)?;
        let outcome = outcome_of(own, &of)?;
        match (state, outcome) {
            (None, None) => Err((format!("{of} must say what it has"), item.span())),
            (state, outcome) => Ok((state, outcome)),
        }
    })?;
    let mut state_later = Vec::new();
    let mut outcome_later = Vec::new();
    for (start, (has, outcome)) in entries {
        if let Some(s) = has {
            state_later.push((start, s));
        }
        if let Some(o) = outcome {
            outcome_later.push((start, Some(o)));
        }
    }
    let state = Since { first, later: state_later };
    if std::iter::once(&state.first).chain(state.later.iter().map(|(_, s)| s)).any(|s| *s == State::Missing(None)) {
        return Err((format!("{of} must say why where it is missing"), None));
    }
    Ok(Form { which, state, says_state: own.get("has").is_some(), in_source, outcome: Since { first: first_outcome, later: outcome_later } })
}

/// What a form, or a `since` of one, says that it does: `None` where it has no outcome key.
fn outcome_of(own: &dyn TableLike, of: &str) -> Result<Option<Outcome>, Problem> {
    let given: Vec<&str> = OUTCOME_KEYS.iter().copied().filter(|k| own.get(k).is_some()).collect();
    if given.is_empty() {
        for key in ["open", "unsettled-why"] {
            if let Some(item) = own.get(key) {
                return Err((format!("{key} of {of} is only with {}", if key == "open" { "rules" } else { "unsettled" }), item.span()));
            }
        }
        return Ok(None);
    }
    if let Some(twice) = given.get(1) {
        let twice = *twice;
        return Err((format!("{of} has more than one of {}: {twice}", OUTCOME_KEYS.join(", ")), own.get(twice).and_then(Item::span)));
    }
    let rule_text = |value: &Value| -> Option<String> {
        match value {
            Value::String(s) => {
                let mut out = String::from("\"");
                for c in s.value().chars() {
                    match c {
                        '"' => out.push_str("\\\""),
                        '\\' => out.push_str("\\\\"),
                        '\n' => out.push_str("\\n"),
                        '\t' => out.push_str("\\t"),
                        '\r' => out.push_str("\\r"),
                        other => out.push(other),
                    }
                }
                out.push('"');
                Some(out)
            }
            Value::Integer(i) => Some(i.value().to_string()),
            Value::Boolean(b) => Some(b.value().to_string()),
            _ => None,
        }
    };
    let outcome = match given[0] {
        "nothing" => {
            let item = own.get("nothing").expect("it is given");
            if item.as_bool() != Some(true) {
                return Err((format!("nothing of {of} can only be true"), item.span()));
            }
            Outcome::Nothing
        }
        "refused" => {
            let item = own.get("refused").expect("it is given");
            Outcome::Refused(kept(item.as_str().ok_or_else(|| (format!("refused of {of} must be a text"), item.span()))?))
        }
        "outside-only" => {
            let item = own.get("outside-only").expect("it is given");
            Outcome::OutsideOnly(kept(item.as_str().ok_or_else(|| (format!("outside-only of {of} must be a text"), item.span()))?))
        }
        "unsettled" => {
            let item = own.get("unsettled").expect("it is given");
            let code = item.as_str().ok_or_else(|| (format!("unsettled of {of} must be the code of a point of unspecified/*.toml"), item.span()))?;
            let point = crate::unspecified::registry().point(code).filter(|p| p.code.as_str() == code);
            if point.is_none() {
                return Err((format!("unsettled of {of} must be the code of a point of unspecified/*.toml"), item.span()));
            }
            let why = own.get("unsettled-why").ok_or_else(|| (format!("unsettled of {of} must say with unsettled-why what no page tells"), item.span()))?;
            let why = why.as_str().filter(|t| !t.is_empty()).ok_or_else(|| (format!("unsettled-why of {of} must be a text"), why.span()))?;
            Outcome::Point(kept(code), kept(why))
        }
        "rules" => {
            let item = own.get("rules").expect("it is given");
            let table = item.as_table_like().ok_or_else(|| (format!("rules of {of} must be a table"), item.span()))?;
            let mut changes = Vec::new();
            for (key, value) in table.iter() {
                let value = value.as_value().and_then(|value| rule_text(value))
                    .ok_or_else(|| (format!("rules of {of} must be texts, numbers or true or false"), value.span()))?;
                changes.push((kept(key), kept(&value)));
            }
            let open = match own.get("open") {
                None => false,
                Some(item) if item.as_bool() == Some(true) => true,
                Some(item) => return Err((format!("open of {of} can only be true"), item.span())),
            };
            Outcome::Rules(changes, open)
        }
        "setting" => {
            let item = own.get("setting").expect("it is given");
            let table = item.as_table_like().ok_or_else(|| (format!("setting of {of} must be a table"), item.span()))?;
            let mut fields = Vec::new();
            for (key, value) in table.iter() {
                let value = match value.as_value() {
                    Some(Value::Boolean(b)) => SettingValue::Bool(*b.value()),
                    Some(Value::Integer(i)) => SettingValue::Int(*i.value()),
                    Some(Value::String(s)) => SettingValue::Text(kept(s.value())),
                    Some(_) => return Err((format!("setting of {of} must be true or false, a number or a text"), value.span())),
                    None => return Err((format!("setting of {of} must be true or false, a number or a text"), value.span())),
                };
                fields.push((kept(key), value));
            }
            Outcome::Setting(fields)
        }
        "code" => {
            let item = own.get("code").expect("it is given");
            let code = item.as_str().filter(|c| !c.is_empty()).ok_or_else(|| (format!("code of {of} must be a name"), item.span()))?;
            Outcome::Code(kept(code))
        }
        _ => unreachable!("it is one of OUTCOME_KEYS"),
    };
    for key in ["open", "unsettled-why"] {
        let only = if key == "open" { "rules" } else { "unsettled" };
        if own.get(key).is_some() && given[0] != only {
            return Err((format!("{key} of {of} is only with {only}"), own.get(key).and_then(Item::span)));
        }
    }
    Ok(Some(outcome))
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
        (Some("initial" | "first-line" | "never"), None) if page.is_none() => return Err((format!("{of} needs a page or a set-why for its set"), item.span())),
        (Some("initial"), text) => InSource::Initial(text),
        (Some("first-line"), text) => InSource::FirstLine(text),
        (Some("never"), text) => InSource::Never(text),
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
