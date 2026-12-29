//! The releases of compilers, as data: which there are, from which each one comes, and what it is called.
//!
//! `releases/<vendor>.toml` has them, the oldest first. A release names its `parent`, so nothing here compares
//! numbers: product lines run side by side, as Net Express and Server Express of Micro Focus, which both come
//! from Object COBOL 4.1. See docs/execution/semantic-rules.md.

use std::collections::BTreeSet;
use std::ops::Range;
use std::path::Path;
use std::sync::LazyLock;

use toml_edit::{Document, Item, TableLike};

use crate::{check_format, line_at, Problem, RuleError};

// `FILES`: those of `releases`, by the names of the vendors, as build.rs lists them.
include!(concat!(env!("OUT_DIR"), "/release_files.rs"));

/// The version of the format of these files.
pub const FORMAT: i64 = 1;

/// One release. All names are as the file has them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    /// As after the colon in `MF:VC-2.3-U2`.
    pub name: &'static str,
    /// The release from which it comes; only the first of a vendor has none.
    pub parent: Option<&'static str>,
    /// [MF] The level of `MFLEVEL` (`LANGLEVEL`, HRCDRHCDIR4E).
    pub level: Option<u32>,
    /// [MF] Its table of reserved words, a file of `words/mf` of cobaltite-grammars.
    pub words: Option<&'static str>,
    /// What the product is called.
    pub title: Option<&'static str>,
    /// This is only a name for another release, as a level of Micro Focus for its latest product.
    pub stands_for: Option<&'static str>,
    /// The name which it had before, only for the message on it ([`renamed`]): [`Vendor::find`] does not take it.
    pub was: Option<&'static str>,
    /// The pages by which the built-in rules of storage are known to hold at it (`checked`); `None` where nobody read them.
    pub storage_checked: Option<&'static str>,
    /// The rule file of a user which adds it; `None` for those of `releases/*.toml`.
    pub file: Option<&'static str>,
}

/// The releases of a vendor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vendor {
    /// As the dialect is called: `MF`.
    pub name: &'static str,
    /// What the name of the dialect alone stands for.
    pub latest: &'static str,
    /// What begins the last part of a name which is a patch, as `WP` in `NE-5.1-WP7`: such a release need not be listed.
    patches: Vec<&'static str>,
    releases: Vec<Release>,
    versions: Vec<&'static str>,
    levels: Vec<&'static str>,
}

static ALL: LazyLock<Vec<Vendor>> = LazyLock::new(|| {
    // A built-in file which cannot be read is a defect of Cobaltite: the tests read them all.
    FILES.iter().map(|(name, text)| Vendor::parse(&format!("releases/{name}.toml"), text).unwrap_or_else(|e| panic!("{e}"))).collect()
});

/// The vendors whose releases are told apart.
pub fn vendors() -> &'static [Vendor] {
    &ALL
}

/// The releases of a dialect, by its name; `None` if they are not told apart.
pub fn vendor(name: &str) -> Option<&'static Vendor> {
    ALL.iter().find(|v| v.name.eq_ignore_ascii_case(name))
}

/// Those of Micro Focus.
pub fn micro_focus() -> &'static Vendor {
    vendor("MF").expect("releases/MF.toml is built in")
}

/// The dialect which `syntax` of a rule file names, with its version if it has one, as the file of its releases writes
/// them: `mf:sx-4.0-sp2` is `MF:SX-4.0-SP2`, as the rules are asked by these names. A version which there is not is an
/// error, not the latest one. A name without a file of releases is given as it is: which dialects there are, the grammars
/// tell.
pub fn syntax(name: &str) -> Result<String, String> {
    let (dialect, version) = name.split_once(':').map_or((name, None), |(dialect, version)| (dialect, Some(version)));
    let Some(version) = version else {
        return Ok(vendor(dialect).map_or(name, |v| v.name).to_string());
    };
    let Some(vendor) = vendor(dialect) else {
        return Err(format!("is {name}, but the versions of {dialect} are not told apart: give {dialect} alone"));
    };
    match vendor.find(version) {
        Some(release) => Ok(format!("{}:{}", vendor.name, release.name)),
        None => {
            if let Some(now) = renamed(name) {
                return Err(format!("is {name}, which is now called {now}"));
            }
            let names: Vec<&str> = vendor.releases.iter().map(|r| r.name).collect();
            Err(format!("is {name}, but {} has no version \"{version}\": it has {}", vendor.name, names.join(", ")))
        }
    }
}

/// The name which a release has now, with its dialect, for the one which it had before (`was`); `None` for any other name.
/// For the message on an old name, which is an error everywhere.
pub fn renamed(name: &str) -> Option<String> {
    let (dialect, version) = name.split_once(':')?;
    let vendor = vendor(dialect)?;
    let release = vendor.releases.iter().find(|r| r.was.is_some_and(|was| was.eq_ignore_ascii_case(version)))?;
    Some(format!("{}:{}", vendor.name, release.name))
}

impl Vendor {
    /// Reads a file of releases; `file` is its path, which has the name of the vendor and which errors tell.
    pub fn parse(file: &str, text: &str) -> Result<Vendor, RuleError> {
        let vendor = Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        read(vendor, text).map_err(|(message, span): Problem| {
            RuleError { file: file.to_string(), line: span.map(|s: Range<usize>| line_at(text, &s)), message }
        })
    }

    /// All of them, in the order of the file.
    pub fn releases(&self) -> &[Release] {
        &self.releases
    }

    /// The names of those which are releases of their own, oldest first.
    pub fn versions(&self) -> &[&'static str] {
        &self.versions
    }

    /// [MF] The levels, as marks of the grammars name them, in ascending order.
    pub fn levels(&self) -> &[&'static str] {
        &self.levels
    }

    /// [MF] Whether some release has this level.
    pub fn has_level(&self, level: u32) -> bool {
        self.releases.iter().any(|r| r.level == Some(level))
    }

    /// The release with this name, in any case.
    pub fn find(&self, name: &str) -> Option<&Release> {
        self.releases.iter().find(|r| r.name.eq_ignore_ascii_case(name))
    }

    /// The release with this name, in any case, or the one for which this name stands.
    pub fn meant(&self, name: &str) -> Option<&Release> {
        let release = self.find(name)?;
        release.stands_for.map_or(Some(release), |other| self.find(other))
    }

    /// These with a release which a rule file of a user adds. It stands behind its parent, and has the level, the words and,
    /// without a title, that of its parent.
    pub(crate) fn with_release(&self, name: &str, parent: &str, title: Option<&'static str>, file: &str) -> Result<&'static Vendor, String> {
        if let Some(other) = self.find(name) {
            return Err(match other.file {
                None => format!("the release {name} is there already: {} has it", self.name),
                Some(other) if other == file => format!("the release {name} is there twice"),
                Some(other) => format!("the release {name} is there already, in {other}"),
            });
        }
        if let Some(now) = renamed(&format!("{}:{name}", self.name)) {
            return Err(format!("{name} is the old name of {now}, so no other release can have it"));
        }
        let of_parent = self.releases.iter().position(|r| r.name.eq_ignore_ascii_case(parent) && r.stands_for.is_none());
        let Some(at) = of_parent else { return Err(format!("the parent of {name} is {parent}, which is no release of {} before it", self.name)) };
        let parent = &self.releases[at];
        let release = Release { name: kept(name), parent: Some(parent.name), title: title.or(parent.title), was: None, storage_checked: None, file: Some(kept(file)), ..parent.clone() };
        let place = at + 1 + self.releases[at + 1..].iter().take_while(|r| r.file.is_some() && self.descends(r.name, parent.name)).count();
        let mut all = self.clone();
        all.releases.insert(place, release);
        all.versions = all.releases.iter().filter(|r| r.stands_for.is_none()).map(|r| r.name).collect();
        Ok(Box::leak(Box::new(all)))
    }

    /// The release of `releases/*.toml` which a release is, or from which one of a user comes: what the code and the
    /// built-in files say of releases, they say of these.
    pub(crate) fn built_in(&self, name: &str) -> Option<&Release> {
        let mut at = self.find(name)?;
        while at.file.is_some() {
            at = self.find(at.parent?)?;
        }
        Some(at)
    }

    /// The release before a patch which is not listed, as `NE-5.1` for `NE-5.1-WP7`.
    pub(crate) fn before_patch(&self, name: &str) -> Option<&Release> {
        let (before, patch) = name.rsplit_once('-')?;
        let number = self.patches.iter().find_map(|p| patch.get(..p.len()).filter(|s| s.eq_ignore_ascii_case(p)).map(|_| &patch[p.len()..]))?;
        if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        self.find(before).filter(|r| r.stands_for.is_none()).or_else(|| self.before_patch(before))
    }

    /// The full names of the releases at which the built-in rules of storage are known to hold, as `MF:VC-2.1`, oldest first.
    pub fn storage_checked(&self) -> impl Iterator<Item = String> + '_ {
        self.releases.iter().filter(|r| r.storage_checked.is_some()).map(|r| format!("{}:{}", self.name, r.name))
    }

    /// Whether `name` is the release `from` or comes from it, by the parents. A level of Micro Focus alone is the
    /// release for which it stands, on either side: what holds since 2.3 holds for level 18, which is 2.3 Update 2.
    pub fn descends(&self, name: &str, from: &str) -> bool {
        let Some(from) = self.meant(from) else { return false };
        let mut at = self.meant(name);
        while let Some(release) = at {
            if release.name == from.name {
                return true;
            }
            at = release.parent.and_then(|p| self.find(p));
        }
        false
    }

    /// [MF] Whether `later` comes from `name`, is another release, and has the same level. A level alone is before
    /// none, and none is before it.
    pub fn is_before_at_level(&self, name: &str, later: &str) -> bool {
        let product = |n: &str| self.find(n).filter(|r| r.stands_for.is_none());
        let (Some(name), Some(later)) = (product(name), product(later)) else { return false };
        name.name != later.name && name.level.is_some() && name.level == later.level && self.descends(later.name, name.name)
    }
}

/// From where on something holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Start {
    /// This release, and all which come from it.
    Release(&'static str),
    /// Every release of this level or above, on all lines of products.
    Level(u32),
}

impl std::fmt::Display for Start {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Start::Release(name) => f.write_str(name),
            Start::Level(level) => write!(f, "level {level}"),
        }
    }
}

/// What holds from the first release on, and what from later ones on, in the order of the releases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Since<T> {
    pub(crate) first: T,
    pub(crate) later: Vec<(Start, T)>,
}

impl<T> Since<T> {
    pub(crate) fn at(&self, vendor: &Vendor, release: &str) -> &T {
        self.later_at(vendor, release).unwrap_or(&self.first)
    }

    /// What a later entry says of the release; `None` where the first holds.
    pub(crate) fn later_at(&self, vendor: &Vendor, release: &str) -> Option<&T> {
        let holds = |start: &Start| match start {
            Start::Release(from) => vendor.descends(release, from),
            Start::Level(from) => vendor.meant(release).and_then(|r| r.level).is_some_and(|level| level >= *from),
        };
        self.later.iter().rev().find(|(start, _)| holds(start)).map(|(_, what)| what)
    }
}

/// The texts of a file are kept for the whole run, as the names of the dialects are.
pub(crate) fn kept(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

/// A text of a file. Its lines end with LF also where the file has CR LF, as in a checkout on Windows: toml_edit keeps what the
/// file has, and what the program does must not depend on it.
pub(crate) fn text(table: &dyn TableLike, key: &str, of: &str) -> Result<Option<&'static str>, Problem> {
    let Some(item) = table.get(key) else { return Ok(None) };
    match item.as_str() {
        Some(text) if !text.is_empty() => Ok(Some(kept(&text.replace("\r\n", "\n")))),
        _ => Err((format!("{key} of {of} must be a text"), item.span())),
    }
}

/// `file` is the name of the file without its ending: that of the vendor, by which the file is found.
fn read(file: &str, source: &str) -> Result<Vendor, Problem> {
    let document = Document::parse(source).map_err(|e| (e.message().trim().to_string(), e.span()))?;
    check_format(document.get("format"), "a file of releases", FORMAT)?;
    for (key, item) in document.iter() {
        if !["format", "vendor", "latest", "patches", "release"].contains(&key) {
            return Err((format!("a file of releases has no {key}"), item.span()));
        }
    }
    let table = document.as_table();
    let missing = |what: &str| -> Problem { (format!("a file of releases must have {what}"), None) };
    let needed = |key: &str| -> Result<&'static str, Problem> { text(table, key, "the file")?.ok_or_else(|| missing(key)) };
    let (name, latest) = (needed("vendor")?, needed("latest")?);
    if name != file {
        return Err((format!("this file is {file}.toml, but its vendor is {name}"), document.get("vendor").and_then(Item::span)));
    }
    let all = document.get("release").and_then(Item::as_table_like).ok_or_else(|| missing("releases"))?;
    let patches: Option<Vec<&'static str>> = match document.get("patches") {
        None => Some(Vec::new()),
        Some(item) => item.as_array().and_then(|a| a.iter().map(|v| v.as_str().filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphabetic())).map(kept)).collect()),
    };
    let patches = patches.ok_or_else(|| ("patches must be a list of letters, as [\"WP\"]".to_string(), document.get("patches").and_then(Item::span)))?;
    let mut vendor = Vendor { name, latest, patches, releases: Vec::new(), versions: Vec::new(), levels: Vec::new() };
    for (name, item) in all.iter() {
        let release = release(&vendor, name, item).map_err(|(message, span)| (message, span.or(item.span())))?;
        vendor.releases.push(release);
    }
    for r in vendor.releases.iter().filter(|r| r.stands_for.is_some()) {
        let other = r.stands_for.and_then(|o| vendor.find(o)).filter(|o| o.stands_for.is_none());
        if other.is_none_or(|o| o.level != r.level) {
            let span = all.get(r.name).and_then(Item::span);
            return Err((format!("{} must stand for a release of its level", r.name), span));
        }
    }
    // A level stands for its latest product, so a new one of this level takes the name over.
    for (r, other) in vendor.releases.iter().filter_map(|r| Some((r, r.stands_for?))) {
        let last = vendor.releases.iter().rfind(|o| o.stands_for.is_none() && o.level == r.level);
        if let Some(last) = last.filter(|last| !last.name.eq_ignore_ascii_case(other)) {
            let span = all.get(r.name).and_then(Item::span);
            return Err((format!("{} stands for {other}, but the last release of its level is {}", r.name, last.name), span));
        }
    }
    // An old name which is one of today as well would mean two releases.
    for (at, r) in vendor.releases.iter().enumerate() {
        let Some(was) = r.was else { continue };
        let twice = vendor.releases[..at].iter().any(|o| o.was.is_some_and(|w| w.eq_ignore_ascii_case(was)));
        if twice || vendor.find(was).is_some() {
            let span = all.get(r.name).and_then(Item::span);
            return Err((format!("{} was {was}, which is a name of another release", r.name), span));
        }
    }
    vendor.versions = vendor.releases.iter().filter(|r| r.stands_for.is_none()).map(|r| r.name).collect();
    if !vendor.versions.contains(&latest) {
        return Err((format!("latest is {latest}, which is no release"), document.get("latest").and_then(Item::span)));
    }
    let levels: BTreeSet<u32> = vendor.releases.iter().filter_map(|r| r.level).collect();
    vendor.levels = levels.iter().map(|l| kept(&l.to_string())).collect();
    Ok(vendor)
}

/// The release `name`; `vendor` has those before it.
fn release(vendor: &Vendor, name: &str, item: &Item) -> Result<Release, Problem> {
    let wrong = |message: String| Err((message, None));
    let Some(table) = item.as_table_like() else { return wrong(format!("the release {name} must be a table")) };
    if let Some((key, item)) = table.iter().find(|(k, _)| !["parent", "level", "words", "title", "stands-for", "was", "checked"].contains(k)) {
        return Err((format!("a release has no {key}"), item.span()));
    }
    if vendor.find(name).is_some() {
        return wrong(format!("the release {name} is there twice"));
    }
    let level = match table.get("level") {
        None => None,
        Some(l) => Some(l.as_integer().and_then(|l| u32::try_from(l).ok()).ok_or_else(|| (format!("level of {name} must be a number"), l.span()))?),
    };
    let storage_checked = match table.get("checked") {
        None => None,
        Some(item) => {
            let of = format!("checked of {name}");
            let checked = self::table(item, &of)?;
            if let Some((key, item)) = checked.iter().find(|(k, _)| *k != "storage") {
                return Err((format!("{of} has no {key}"), item.span()));
            }
            text(checked, "storage", &of)?
        }
    };
    let release = Release {
        name: kept(name),
        parent: text(table, "parent", name)?,
        level,
        words: text(table, "words", name)?,
        title: text(table, "title", name)?,
        stands_for: text(table, "stands-for", name)?,
        was: text(table, "was", name)?,
        storage_checked,
        file: None,
    };
    if release.stands_for.is_some() {
        if release.parent.or(release.words).or(release.title).or(release.storage_checked).is_some() {
            return wrong(format!("{name} stands for another release, so it has only a level"));
        }
        return Ok(release);
    }
    // Without it the grammars have no words for the release.
    if release.level.is_some() && release.words.is_none() {
        return wrong(format!("the release {name} has a level, so it must name its words"));
    }
    match release.parent {
        None if vendor.releases.is_empty() => Ok(release),
        None => wrong(format!("the release {name} must have a parent")),
        // Those before it only, so that none comes from itself.
        Some(parent) => match vendor.find(parent).filter(|p| p.stands_for.is_none()) {
            None => wrong(format!("the parent of {name} is {parent}, which is no release before it")),
            Some(p) if p.level > release.level => wrong(format!("the level of {name} is below that of its parent {parent}")),
            Some(_) => Ok(release),
        },
    }
}

pub(crate) fn table<'a>(item: &'a Item, of: &str) -> Result<&'a dyn TableLike, Problem> {
    item.as_table_like().ok_or_else(|| (format!("{of} must be a table"), item.span()))
}

/// What `since` of a table says, each read by `read`, which gets the name of the table too.
pub(crate) fn later<T>(vendor: &Vendor, own: &dyn TableLike, of: &str, mut read: impl FnMut(&Item, &str) -> Result<T, Problem>) -> Result<Vec<(Start, T)>, Problem> {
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
