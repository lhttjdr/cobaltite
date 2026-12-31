//! What the rule files say by release, kept beside the values which the rules have: so that `--dialect` can ask for another
//! release, and `cobaltite rules --why` can tell where a value is from.
//!
//! Also what a rule file of a user adds to the built-in data, by the same keys (docs/using/rule-files.md): releases
//! (`[release]`) and directives (`[directive]`). A release of a user is, for the code and for all built-in data, the
//! release of `releases/*.toml` from which it comes; only what users say by release tells it from that one.

use std::collections::BTreeMap;

use toml_edit::{Document, Item, Value};

use crate::directive_files::Directives;
use crate::file::{set, Lines};
use crate::releases::{self, table, text, Since, Vendor};
use crate::{Evidence, Known, Problem, Rules};

/// A value in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Said {
    /// In TOML.
    pub(crate) value: String,
    pub(crate) line: u32,
    /// The comment directly above it or behind it, which has its pages; empty without one.
    pub(crate) comment: String,
}

impl Said {
    /// `lines`: those of the text of the file.
    pub(crate) fn new(lines: &Lines, value: &Value) -> Said {
        let span = value.span().unwrap_or_default();
        let line = lines.at(&span);
        let mut above: Vec<&str> = lines.above(line).map(str::trim_start).take_while(|l| l.starts_with('#')).map(|l| l.trim_start_matches('#').trim()).collect();
        above.reverse();
        let behind = lines.rest(span.end).and_then(|rest| rest.split_once('#')).map(|(_, comment)| comment.trim());
        let comment: Vec<&str> = above.into_iter().chain(behind).filter(|l| !l.is_empty()).collect();
        Said { value: value.to_string().trim().to_string(), line, comment: comment.join(" ") }
    }
}

/// What one file says of one rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Step {
    /// As in [`Rules::known`].
    pub(crate) key: String,
    pub(crate) file: String,
    /// The one whose releases `later` names.
    pub(crate) vendor: Option<&'static str>,
    /// `None`: nothing, so what the files before it say holds.
    pub(crate) value: Since<Option<Said>>,
    /// How the file which says it, or one which extends that, knows it.
    evidence: Option<Evidence>,
}

impl Step {
    pub(crate) fn new(key: String, file: &str, first: Option<Said>) -> Step {
        Step { key, file: file.to_string(), vendor: None, value: Since { first, later: Vec::new() }, evidence: None }
    }
}

/// See the head of this file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layers {
    /// In the order in which they count: of two which say something the later one holds.
    steps: Vec<Step>,
    /// The vendor which the files of users name, with the releases which they add, and the first of these files.
    vendor: Option<(&'static Vendor, String)>,
    /// Those of users, in the order of the files.
    directives: Vec<Directives>,
    /// What to tell of the syntax which a file of a user names.
    warning: Option<String>,
}

/// A release as `--dialect`, `syntax` of a project or that of a rule file names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// The name by which the grammars and all built-in data know it, as `MF:VC-2.3-U2`.
    pub syntax: String,
    /// Its own name, where a rule file adds it.
    pub own: Option<String>,
    /// What to tell of it: that a patch is not listed.
    pub warning: Option<String>,
}

/// Where the value of a rule is from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    /// In TOML.
    pub value: String,
    /// The name of the built-in rules, or the path of the file.
    pub file: String,
    pub line: u32,
    /// The release from which on the file says it, as `VC-2.3-U1` or `level 18`; `None`: it does not differ, or it is the value
    /// before the first of these.
    pub since: Option<String>,
    /// The comment of the file on it, which has its pages; empty without one.
    pub comment: String,
}

/// What one file says of a directive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfDirective {
    /// As its page writes it, also for the form with NO.
    pub name: &'static str,
    pub file: String,
    pub line: u32,
    pub page: Option<&'static str>,
    pub has: Has,
    /// The values which the file names.
    pub values: Vec<(String, Has)>,
}

/// What a file says of whether a release has a directive, or a value of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Has {
    Yes,
    /// Not, and why; empty where the file gives no reason.
    No(&'static str),
    /// No page tells it: the code of the point which decides, and what is not told.
    Untold(&'static str, &'static str),
    /// The file of a user says nothing of it, so what is under it holds.
    NotSaid,
}

/// The vendor and the release for which values are asked.
type At<'a> = Option<(&'a Vendor, &'a str)>;

impl Layers {
    pub(crate) fn vendor(&self) -> Option<&'static Vendor> {
        self.vendor.as_ref().map(|(vendor, _)| *vendor)
    }

    /// The directives which users add, those of the last file first.
    pub(crate) fn directives(&self) -> impl Iterator<Item = &Directives> {
        self.directives.iter().rev()
    }

    /// Whether a file says something of the rule `key`, also that it is `"unknown"`.
    pub(crate) fn has_said(&self, key: &str) -> bool {
        self.steps.iter().any(|s| s.key == key)
    }

    pub(crate) fn add(&mut self, steps: Vec<Step>) {
        self.steps.extend(steps);
    }

    /// How `file` knows the rules whose keys `is` takes: its own value of each, or the inherited ones if it has none, as what
    /// it says of its own value tells nothing of the one which holds at other releases. Whether one of them differs by
    /// release, and so may be there while it has no value now.
    pub(crate) fn tell(&mut self, how: Evidence, file: &str, is: impl Fn(&str) -> bool) -> bool {
        let own: std::collections::BTreeSet<String> = self.steps.iter().filter(|s| s.file == file).map(|s| s.key.clone()).collect();
        let mut is_there = false;
        for step in self.steps.iter_mut().filter(|s| is(&s.key)) {
            is_there |= !step.value.later.is_empty();
            if step.file == file || !own.contains(&step.key) {
                step.evidence = Some(how);
            }
        }
        is_there
    }

    /// The step which gives the value of a rule, and that value.
    fn said<'a>(&'a self, key: &'a str, at: At<'a>) -> Option<(&'a Step, &'a Said)> {
        self.all_said(key, at).next()
    }

    /// All which say something of a rule, the one which counts first.
    fn all_said<'a>(&'a self, key: &'a str, at: At<'a>) -> impl Iterator<Item = (&'a Step, &'a Said)> + 'a {
        self.steps.iter().rev().filter(move |s| s.key == key).filter_map(move |step| {
            let last = || step.vendor.and_then(releases::vendor).map(|v| (v, v.latest));
            // The rules of another dialect are those of its last release.
            let said = match at.filter(|(vendor, _)| step.vendor.is_none_or(|v| v == vendor.name)).or_else(last) {
                Some((vendor, release)) => step.value.at(vendor, release),
                None => &step.value.first,
            };
            Some((step, said.as_ref()?))
        })
    }
}

/// Whether the releases of a dialect are told apart, so that a rule file can add one.
pub fn has_releases(dialect: &str) -> bool {
    releases::vendor(dialect).is_some()
}

impl Rules {
    /// What a name of a syntax with a version means here, in any case: a release of `releases/*.toml`, one which a rule file of
    /// these rules adds, or a patch which is not listed, which is taken as the release before it. `None` if it is none.
    pub fn named_release(&self, name: &str) -> Option<Named> {
        let (dialect, version) = name.split_once(':')?;
        let vendor = self.layers.vendor().filter(|v| v.name.eq_ignore_ascii_case(dialect)).or_else(|| releases::vendor(dialect))?;
        let (release, warning) = match vendor.find(version) {
            Some(release) => (release, None),
            None => {
                let release = vendor.before_patch(version)?;
                let warning = format!("{name} is a patch which is not listed: it is taken as {}:{}, the release before it. A rule file can add it with [release] and say what differs.", vendor.name, release.name);
                (release, Some(warning))
            }
        };
        let own = release.file.is_some().then(|| release.name.to_string());
        let syntax = format!("{}:{}", vendor.name, vendor.built_in(release.name)?.name);
        Some(Named { syntax, own, warning })
    }

    /// What to tell of the syntax which the rule files name.
    pub fn syntax_warning(&self) -> Option<&str> {
        self.layers.warning.as_deref()
    }

    /// The release of these rules by the name which the user gives it, with the dialect, as `MF:VC-2.3-U2-OURS`.
    pub fn full_release(&self) -> Option<String> {
        let syntax = self.syntax.as_deref()?;
        Some(self.own_release.as_ref().map_or(syntax.to_string(), |own| format!("{}:{own}", syntax.split(':').next().unwrap_or_default())))
    }

    /// The vendor and the release for which these rules are.
    pub(crate) fn release_in_layers(&self) -> Option<(&'static Vendor, &'static str)> {
        let syntax = self.syntax.as_deref()?;
        let (dialect, version) = syntax.split_once(':').map_or((syntax, None), |(d, v)| (d, Some(v)));
        let vendor = self.layers.vendor().filter(|v| v.name.eq_ignore_ascii_case(dialect)).or_else(|| releases::vendor(dialect))?;
        let release = match self.own_release.as_deref().or(version) {
            None => vendor.latest,
            Some(version) => vendor.meant(version)?.name,
        };
        Some((vendor, release))
    }

    /// Where the value of a rule is from, by its key in [`Rules::known`], and below it what it is in place of: the value of each
    /// file, the one which counts first.
    pub fn origins(&self, key: &str) -> Vec<Origin> {
        let at = self.release_in_layers();
        let since = |step: &Step, said: &Said| step.value.later.iter().find(|(_, v)| v.as_ref() == Some(said)).map(|(start, _)| start.to_string());
        let origin = |(step, said): (&Step, &Said)| Origin { value: said.value.clone(), file: step.file.clone(), line: said.line, since: since(step, said), comment: said.comment.clone() };
        self.layers.all_said(key, at).map(origin).collect()
    }

    /// What the files say of a directive of Micro Focus, or its form with NO, the one which counts first; none if no file has it.
    pub fn directive_origins(&self, name: &str) -> Vec<OfDirective> {
        let Some((vendor, own)) = self.release_in_layers() else { return Vec::new() };
        let name = name.to_ascii_uppercase();
        let of = |d: &Directives, release: &str, has: Has, is_under: bool| {
            let (of, line) = d.written(&name)?;
            let mut values = d.values(&name, release, is_under);
            // A release which does not have the directive has none of its values.
            if let Has::No(_) = has {
                values.iter_mut().filter(|(_, v)| *v == Has::Yes).for_each(|(_, v)| *v = has);
            }
            Some(OfDirective { name: of, file: d.file().to_string(), line, page: d.page(&name), has, values })
        };
        let built_in = crate::directive_files::of(vendor.name);
        // Where a file under it, of a user or built in, has the directive too, a file which does not say whether the release has
        // it leaves that to the one under it.
        let of_users = self.layers.directives().enumerate().filter_map(|(at, d)| {
            let is_under = self.layers.directives().skip(at + 1).chain(built_in).any(|d| d.written(&name).is_some());
            let has = match d.says_missing(&name, own) {
                Some(why) => why.map_or(Has::Yes, Has::No),
                None if is_under => Has::NotSaid,
                None => Has::Yes,
            };
            of(d, own, has, is_under)
        });
        let release = vendor.built_in(own).map_or(own, |r| r.name);
        let has = |d: &Directives| if d.has(&name, release) == Some(false) { Has::No(d.missing(&name, release).unwrap_or_default()) } else { Has::Yes };
        let built_in = built_in.and_then(|d| of(d, release, has(d), false));
        of_users.chain(built_in).collect()
    }

    /// The names of the releases which rule files add, with the dialect.
    pub fn own_releases(&self) -> Vec<String> {
        let Some(vendor) = self.layers.vendor() else { return Vec::new() };
        vendor.releases().iter().filter(|r| r.file.is_some()).map(|r| format!("{}:{}", vendor.name, r.name)).collect()
    }

    /// The keys of all rules of which a file says something.
    pub fn keys_in_files(&self) -> std::collections::BTreeSet<&str> {
        self.layers.steps.iter().map(|s| s.key.as_str()).collect()
    }
}

/// Gives the rules which differ by release the value of the one which they now have, where they have that of `before`: another
/// value was given by an option. For a release which there is not, all stays.
pub(crate) fn for_release(rules: &mut Rules, before: Option<(&'static Vendor, &'static str)>) {
    let Some(now) = rules.release_in_layers() else { return };
    let layers = rules.layers.clone();
    let differing: std::collections::BTreeSet<&str> = layers.steps.iter().filter(|s| !s.value.later.is_empty()).map(|s| s.key.as_str()).collect();
    // What is known does not count when values are compared.
    let mut bare = Rules { known: BTreeMap::new(), layers: Default::default(), ..rules.clone() };
    let value = |said: Option<(&Step, &Said)>| said.map_or_else(|| Value::from("unknown"), |(_, said)| said.value.parse::<Value>().expect("it was read before"));
    for key in differing {
        let (old, new) = (layers.said(key, before), layers.said(key, Some(now)));
        if old == new {
            continue;
        }
        let mut with_old = bare.clone();
        set(&mut with_old, key, &value(old)).expect("it was read before");
        if with_old != bare {
            continue;
        }
        for rules in [&mut *rules, &mut bare] {
            set(rules, key, &value(new)).expect("it was read before");
        }
        match new.filter(|_| value(new).as_str() != Some("unknown")) {
            None => {
                rules.known.remove(key);
            }
            Some((step, said)) => {
                let known = Known { value: said.value.clone(), file: step.file.clone(), evidence: step.evidence };
                rules.known.insert(key.to_string(), known);
            }
        }
    }
}

/// After all files: that those of users are for the syntax which the rules have, and the values of its release.
pub(crate) fn finish(rules: &mut Rules) -> Result<(), String> {
    if let Some((vendor, file)) = &rules.layers.vendor {
        match rules.syntax.as_deref() {
            None => return Err(format!("{file} names releases of {}, but these rules have no syntax: extend {0}, or give syntax = \"{0}\"", vendor.name)),
            Some(syntax) if syntax.split(':').next() != Some(vendor.name) => {
                return Err(format!("{file} names releases of {}, but the syntax of these rules is {syntax}", vendor.name));
            }
            Some(_) => {}
        }
    }
    let last = rules.release_in_layers().map(|(vendor, _)| (vendor, vendor.latest));
    for_release(rules, last);
    let (at, layers) = (rules.release_in_layers(), rules.layers.clone());
    for (key, known) in &mut rules.known {
        known.evidence = layers.said(key, at).and_then(|(step, _)| step.evidence);
    }
    Ok(())
}

/// `syntax` of a file of a user.
pub(crate) fn set_syntax(rules: &mut Rules, value: &Value) -> Result<(), Problem> {
    let named = value.as_str().filter(|name| releases::syntax(name).is_err()).and_then(|name| rules.named_release(name));
    match named {
        None => {
            set(rules, "syntax", value).map_err(|message| (format!("syntax {message}"), value.span()))?;
            rules.own_release = None;
            std::sync::Arc::make_mut(&mut rules.layers).warning = None;
        }
        Some(named) => {
            (rules.syntax, rules.own_release) = (Some(named.syntax), named.own);
            std::sync::Arc::make_mut(&mut rules.layers).warning = named.warning;
        }
    }
    Ok(())
}

/// What a file of a user adds: its vendor, its releases and its directives. `file` is its path.
pub(crate) fn of_user(rules: &mut Rules, file: &str, source: &str, document: &Document<&str>) -> Result<(), Problem> {
    let first_of = |keys: &[&str]| keys.iter().find_map(|k| document.get(k).map(|item| (k.to_string(), item.span())));
    let Some(item) = document.get("vendor") else {
        return match first_of(&["since", "release", "directive", "why"]) {
            Some((key, span)) => Err((format!("a file with {key} must have vendor, whose releases it names"), span)),
            None => Ok(()),
        };
    };
    let known = || releases::vendors().iter().map(|v| v.name).collect::<Vec<_>>().join(", ");
    let vendor = item.as_str().and_then(releases::vendor).ok_or_else(|| (format!("vendor must be one of {}", known()), item.span()))?;
    if first_of(&["since", "release", "directive"]).is_none() {
        return Err(("a file has vendor only for since, release and directive".into(), item.span()));
    }
    let layers = std::sync::Arc::make_mut(&mut rules.layers);
    let mut vendor = match &layers.vendor {
        Some((other, of)) if other.name != vendor.name => {
            return Err((format!("vendor is {}, but {of}, which is read with this file, has {}", vendor.name, other.name), item.span()));
        }
        Some((own, _)) => *own,
        None => vendor,
    };
    // One file can be reached twice, by `extends` of two others.
    let is_read = vendor.releases().iter().any(|r| r.file == Some(file));
    if let Some(item) = document.get("release").filter(|_| !is_read) {
        for (name, item) in table(item, "release")?.iter() {
            vendor = release(vendor, name, item, file).map_err(|(message, span)| (message, span.or(item.span())))?;
        }
    }
    layers.vendor = Some((vendor, layers.vendor.take().map_or_else(|| file.to_string(), |(_, first)| first)));
    layers.directives.iter_mut().for_each(|d| d.set_vendor(vendor));
    if document.get("directive").or(document.get("why")).is_some() {
        layers.directives.push(Directives::of_user(file, vendor, source, document)?);
    }
    Ok(())
}

fn release(vendor: &'static Vendor, name: &str, item: &Item, file: &str) -> Result<&'static Vendor, Problem> {
    let own = table(item, &format!("the release {name}"))?;
    for (key, item) in own.iter() {
        let why = match key {
            "parent" | "title" => continue,
            "level" | "words" => "it has that of its parent".to_string(),
            "stands-for" | "was" => "only the built-in files have other names for a release".to_string(),
            "checked" => "the rules of a file hold at every release".to_string(),
            _ => return Err((format!("a release has no {key}"), item.span())),
        };
        return Err((format!("a release of a rule file cannot have {key}: {why}"), item.span()));
    }
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || "-.".contains(c)) {
        return Err((format!("the name of a release has letters, digits, hyphens and periods: \"{name}\""), None));
    }
    let parent = text(own, "parent", name)?.ok_or_else(|| (format!("the release {name} must have a parent"), None))?;
    vendor.with_release(name, parent, text(own, "title", name)?, file).map_err(|message| (message, None))
}
