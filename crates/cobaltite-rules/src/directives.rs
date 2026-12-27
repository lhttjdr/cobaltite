//! Directives of Micro Focus which are not in `$SET` of the source: those of the file
//! `cobol.dir`, of the project and of the command line, and those in the files which
//! `DIRECTIVES` and `USE` name. The compiler takes them in this order, and then the `$SET`
//! statements of the source, so that these override the others ("コンパイラ指令の処理順序",
//! GUID-BC811861 of Visual COBOL 8.0). `$COBDIR/etc/cobopt` and `COBOPT` hold options of
//! the command `cob`, which are read on UNIX alone, as the manual has it: on the platform of the
//! rules, not on the machine which runs Cobaltite. All these files are read in the encoding of the
//! sources (`--encoding`).

use std::path::{Path, PathBuf};

use crate::options::settings;
use crate::{releases, Platform, Rules};

/// The directives from outside the source, and where files of directives are found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Directives {
    /// In the order in which they count, each a line as after `$SET`, with the directives of
    /// the files which `DIRECTIVES` and `USE` name in place of these.
    pub outside: Vec<String>,
    /// Where these files are looked for: the current folder, then the folder of the COBOL
    /// system (HHBUCHCOMP0A of Visual COBOL 8.0). Where COBDIR has several paths, each of them is here after its
    /// whole value; see `cobdir_list` for what no page tells then.
    pub folders: Vec<PathBuf>,
    /// COBDIR, if it has several paths. For `cobol.dir`, `cobopt` and the files which `DIRECTIVES` and
    /// `USE` name no page tells whether each of the paths is looked in: where the file of one of them gives a directive
    /// which would count, it is refused.
    pub cobdir_list: Option<PathBuf>,
    /// Where the first of `outside` is that of `cobol.dir`: for each of its directives, whether it is in `cobol.dir`
    /// itself, not in a file which `cobol.dir` names. The compilers of some levels go on without a directive of
    /// `cobol.dir` itself which they reject (HHBUCHCOMP09, see `Settings::apply_cobol_dir`); of those in the files
    /// which it names no page tells that.
    pub cobol_dir: Option<Vec<bool>>,
}

/// Files of directives may name each other; the compiler goes into each, and back (HHBUCHCOMP0A).
/// A file which names itself would not end.
const DEPTH: usize = 32;

impl Directives {
    /// Those of `cobol.dir`, unless the lines say `NOCOBOLDIR`, and then the lines, which are
    /// those of the project and of the command line, in this order. `current` is the folder
    /// which the compiler would have as the current one, `cobdir` that of `COBDIR`. The compiler
    /// looks for `cobol.dir` first in the current folder, then in `etc` below that of COBDIR
    /// (HHBUCHCOMP09), and for other files in these two folders (HHBUCHCOMP0A). `platform` is
    /// that of the rules: `$COBDIR/etc/cobopt` and `COBOPT` count on UNIX alone, whichever
    /// machine runs Cobaltite; where it is not told and either is there, that is an error.
    pub fn gather(current: &Path, cobdir: Option<&Path>, platform: Option<Platform>, lines: &[String]) -> Result<Directives, String> {
        Self::gather_of(current, cobdir, platform, None, lines)
    }

    /// As [`Directives::gather`], by the platform and the version of Micro Focus of `rules`: the version tells where in the folder of
    /// COBDIR `cobol.dir` and `cobopt` are ([`place_of_cobol_dir`], [`place_of_cobopt`]) and whether there is `directives.mf`.
    pub fn gather_for(current: &Path, cobdir: Option<&Path>, rules: &Rules, lines: &[String]) -> Result<Directives, String> {
        Self::gather_of(current, cobdir, rules.platform, rules.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")), lines)
    }

    fn gather_of(current: &Path, cobdir: Option<&Path>, platform: Option<Platform>, version: Option<&str>, lines: &[String]) -> Result<Directives, String> {
        let cobopt = std::env::var("COBOPT").ok();
        cobaltite_core::inputs::variable("MFCROW_DISABLE");
        // "Y" in 9.0 (GUID-18794181), "true" from 10.0 on (yqb1776857029111 of 12.0).
        let is_off = std::env::var("MFCROW_DISABLE").is_ok_and(|v| ["Y", "true"].iter().any(|off| v.trim().eq_ignore_ascii_case(off)));
        Self::gather_at(&Around { current, cobdir, platform, version, cobopt: cobopt.as_deref(), reads_common: !is_off }, lines)
    }

    /// As [`Directives::gather`], with what the environment variable `COBOPT` holds in place
    /// of the variable.
    #[cfg(test)]
    fn gather_with(current: &Path, cobdir: Option<&Path>, platform: Option<Platform>, cobopt: Option<&str>, lines: &[String]) -> Result<Directives, String> {
        Self::gather_at(&Around { current, cobdir, platform, version: None, cobopt, reads_common: true }, lines)
    }

    fn gather_at(around: &Around, lines: &[String]) -> Result<Directives, String> {
        let Around { current, cobdir, platform, version, cobopt, reads_common } = *around;
        let paths = cobdir.map(paths_of_cobdir).unwrap_or_default();
        // An empty path is the current folder.
        let listed: Vec<PathBuf> = paths.iter().map(|p| if p.as_os_str().is_empty() { current.to_path_buf() } else { p.clone() }).collect();
        let folders: Vec<PathBuf> = std::iter::once(current.to_path_buf()).chain(cobdir.map(Path::to_path_buf)).chain(listed.iter().cloned()).collect();
        let mut out = Directives { outside: Vec::new(), folders, cobdir_list: cobdir.filter(|_| !listed.is_empty()).map(Path::to_path_buf), cobol_dir: None };
        // COBOLDIR cannot be in $SET (cyadir of Object COBOL 4.1), so only these lines can have it.
        let mut reads_cobol_dir = true;
        for line in lines {
            for s in settings(line).unwrap_or_default() {
                match s.name.replace('-', "").as_str() {
                    "COBOLDIR" => reads_cobol_dir = true,
                    "NOCOBOLDIR" => reads_cobol_dir = false,
                    _ => {}
                }
            }
        }
        let here = current.join("cobol.dir");
        cobaltite_core::inputs::file(&here);
        let cobol_dir = if !reads_cobol_dir {
            None
        } else if cobaltite_core::inputs::is_file(&here) {
            Some(here)
        } else {
            let found = out.look(
                cobdir,
                &listed,
                &SystemFile {
                    name: "cobol.dir",
                    place: place_of_cobol_dir(version),
                    gives: gives_directives,
                    pages: "HHBUCHCOMP09 of Visual COBOL 8.0; 10.2.6.2.1 of cycobc, Server Express 4.0 SP2",
                    instead_of_list: "put the cobol.dir which counts in the current folder, that of the project with --project, or set COBDIR to the one folder with all the files which count, or give NOCOBOLDIR if none counts",
                    instead: "put the cobol.dir which counts in the current folder, that of the project with --project, or give NOCOBOLDIR if none counts",
                },
            )?;
            if let Some((_, why)) = found.refused {
                return Err(why);
            }
            found.file
        };
        if let Some(file) = cobol_dir {
            let (text, own) = out.expand_marking(&file_text(&read(&file)?))?;
            out.outside.push(text);
            out.cobol_dir = own;
        }
        // Then the compiler reads directives.mf, whose directives are for the sources which match a pattern: not done here.
        if let Some(file) = (reads_common && has_common_directives(version)).then(|| common_directives(current)).flatten() {
            return Err(format!(
                "not supported: {} is there, whose directives count from 9.0 on, after those of cobol.dir, for each source which its patterns match, \
                 and Cobaltite does not read it (yqb1776857029111 of Visual COBOL 12.0; GUID-F4E050FE of 9.0): give its directives with --directives, \
                 or as `directives` in cobaltite.toml, and set the environment variable MFCROW_DISABLE to Y",
                file.display()
            ));
        }
        // After `cobol.dir` and before the lines: the directives which the options of `cob` in
        // `$COBDIR/etc/cobopt` and in `COBOPT` give (GUID-BC811861), on UNIX alone: the platform
        // of the rules, not the machine which runs this.
        let Looked { file, refused } = if platform == Some(Platform::Windows) {
            Looked::default()
        } else {
            out.look(
                cobdir,
                &listed,
                &SystemFile {
                    name: "cobopt",
                    place: place_of_cobopt(version),
                    gives: |text| !directives_of_cob(text).is_empty(),
                    pages: "GUID-BC811861 of Visual COBOL 8.0; 10.2.2.1.1 of cycobc, Server Express 4.0 SP2",
                    instead_of_list: "set COBDIR to the one folder whose cobopt counts, with the cobol.dir and the cobsql.dir which count in the current folder, that of the project with --project",
                    instead: "put the cobol.dir and the cobsql.dir which count in the current folder, that of the project with --project, set COBDIR to a folder without a cobopt, and COBOPT to the path of the cobopt which counts, if one does (where COBOPT has options already, to that of a copy of it with these at the end)",
                },
            )?
        };
        let file = refused.as_ref().map(|(file, _)| file.clone()).or(file);
        if platform.is_none() && (file.is_some() || cobopt.is_some()) {
            return Err(format!(
                "{} the options of cob, which count on UNIX alone (GUID-BC811861), and the rules do not tell the platform: {}",
                match (&file, cobopt) {
                    (Some(f), Some(_)) => format!("{} and the environment variable COBOPT have", f.display()),
                    (Some(f), None) => format!("{} has", f.display()),
                    _ => String::from("The environment variable COBOPT has"),
                },
                Platform::HOW_TO_SET
            ));
        }
        if platform == Some(Platform::Unix) {
            if let Some((_, why)) = refused {
                return Err(why);
            }
            let text = file.map(|f| read(&f)).transpose()?;
            // COBOPT has options, or the path of a file with them, as those of `cobopt`.
            let own = match cobopt.and_then(file_of_cobopt) {
                Some(name) => {
                    let file = current.join(name);
                    if !cobaltite_core::inputs::is_file(&file) {
                        return Err(format!(
                            "The environment variable COBOPT names a file with options of cob, {}, which is not there (COBOPT in cyaenv, Server Express 4.0 SP2: either options or such a file)",
                            file.display()
                        ));
                    }
                    Some(read(&file)?)
                }
                None => cobopt.map(str::to_string),
            };
            for directive in text.iter().chain(&own).flat_map(|t| directives_of_cob(t)) {
                out.outside.push(out.expand(&directive)?);
            }
        }
        for line in lines {
            out.outside.push(out.expand(line)?);
        }
        Ok(out)
    }

    /// The text of a line, as after `$SET`, with the directives of the files which `DIRECTIVES`
    /// and `USE` name in place of these. What does not look like directives is left as it is.
    pub fn expand(&self, text: &str) -> Result<String, String> {
        self.expand_within(text, 0)
    }

    /// As [`Directives::expand`], and for each directive of the text which comes out whether it was in `text` itself,
    /// not in a file which `text` names; none where the text does not look like directives.
    fn expand_marking(&self, text: &str) -> Result<(String, Option<Vec<bool>>), String> {
        let Ok(all) = settings(text) else { return Ok((text.to_string(), None)) };
        if !all.iter().any(names_file) {
            return Ok((text.to_string(), Some(vec![true; all.len()])));
        }
        let (mut out, mut own) = (Vec::new(), Vec::new());
        for s in &all {
            if names_file(s) {
                let named = self.expand_within(&s.text, 0)?;
                own.resize(own.len() + settings(&named).map_or(0, |n| n.len()), false);
                out.push(named);
            } else {
                own.push(true);
                out.push(s.text.clone());
            }
        }
        Ok((out.join(" "), Some(own)))
    }

    fn expand_within(&self, text: &str, depth: usize) -> Result<String, String> {
        let Ok(all) = settings(text) else { return Ok(text.to_string()) };
        if !all.iter().any(names_file) {
            return Ok(text.to_string());
        }
        if depth == DEPTH {
            return Err(format!("the files of directives name each other: {text}"));
        }
        let mut out = Vec::new();
        for s in &all {
            if names_file(s) {
                let name = argument_as_written(&s.text)?;
                let file = self.find(&name)?.ok_or_else(|| format!("the file of directives {name} is not there"))?;
                out.push(self.expand_within(&file_text(&read(&file)?), depth + 1)?);
            } else {
                out.push(s.text.clone());
            }
        }
        Ok(out.join(" "))
    }

    /// The file, in the current folder and then in that of the COBOL system. Without an
    /// extension, `.dir` is tried first (HHBUCHCOMP0A). The name can be an environment variable,
    /// as `$mydirs`. One which is only in a path of a COBDIR with several is refused, unless
    /// it gives no directive.
    fn find(&self, name: &str) -> Result<Option<PathBuf>, String> {
        let name = match name.strip_prefix('$') {
            Some(variable) => {
                cobaltite_core::inputs::variable(variable);
                match std::env::var(variable) {
                    Ok(value) => value,
                    Err(_) => return Ok(None),
                }
            }
            None => name.to_string(),
        };
        let path = Path::new(&name);
        let tried: Vec<PathBuf> = if path.extension().is_none() { vec![path.with_extension("dir"), path.to_path_buf()] } else { vec![path.to_path_buf()] };
        let gives = |file: &Path| -> Result<bool, String> { Ok(gives_directives(&read(file)?)) };
        // The first one in a path of the list, which gives no directive.
        let mut without: Option<PathBuf> = None;
        for t in &tried {
            let places = if t.is_absolute() { vec![t.clone()] } else { self.folders.iter().map(|f| f.join(t)).collect() };
            for (place, file) in places.into_iter().enumerate() {
                // Each place looked at, also those where it is not: it can come there.
                if !cobaltite_core::inputs::is_file(&file) {
                    continue;
                }
                // The current folder and the whole value of COBDIR are the first two.
                let is_of_list = self.cobdir_list.is_some() && place > 1;
                if !is_of_list && without.is_none() {
                    return Ok(Some(file));
                }
                if gives(&file)? {
                    return Err(self.not_told(
                        without.as_deref().unwrap_or(&file),
                        &format!("the file of directives {name}"),
                        "HHBUCHCOMP0A of Visual COBOL 8.0; HRCDRHCDIR2R",
                        "put it in the current folder, that of the project with --project, or give its whole path",
                    ));
                }
                without = without.or(Some(file));
            }
        }
        Ok(without)
    }

    /// Looks for a file of the system in the folder of COBDIR, or in those of its list, by the version. A file where it is not told whether
    /// it counts is refused if it gives a directive: without one, the result is the same. Each place looked at is told: it can come there.
    fn look(&self, cobdir: Option<&Path>, listed: &[PathBuf], what: &SystemFile) -> Result<Looked, String> {
        let is_giving = |file: &Path| -> Result<bool, String> { Ok(cobaltite_core::inputs::is_file(file) && (what.gives)(&read(file)?)) };
        let Some(folder) = cobdir else { return Ok(Looked::default()) };
        if let Some(why) = what.place.others {
            for place in Place::ALL.into_iter().filter(|p| what.place.told != Some(*p)) {
                let file = place.of(folder, what.name);
                if is_giving(&file)? {
                    let why = format!("not supported: {} is there, but {why}: {}{}", file.display(), what.place.settled_by, what.instead);
                    return Ok(Looked { file: None, refused: Some((file, why)) });
                }
            }
        }
        if let Some(file) = what.place.told.map(|p| p.of(folder, what.name)).filter(|f| cobaltite_core::inputs::is_file(f)) {
            return Ok(Looked { file: Some(file), refused: None });
        }
        for folder in listed {
            for place in Place::ALL.into_iter().filter(|p| what.place.others.is_some() || what.place.told == Some(*p)) {
                let file = place.of(folder, what.name);
                if is_giving(&file)? {
                    let why = self.not_told(&file, what.name, what.pages, what.instead_of_list);
                    return Ok(Looked { file: None, refused: Some((file, why)) });
                }
            }
        }
        Ok(Looked::default())
    }

    /// Why `file`, which is in one of the paths of COBDIR, is refused.
    fn not_told(&self, file: &Path, what: &str, pages: &str, instead: &str) -> String {
        let list = self.cobdir_list.as_deref().unwrap_or(Path::new("")).display();
        format!(
            "not supported: COBDIR has several paths, {list}, and there is {}, but no page tells whether {what} is looked for in each of them ({pages}): {instead}",
            file.display()
        )
    }
}

/// What the directives from outside the source are gathered from.
#[derive(Clone, Copy)]
struct Around<'a> {
    current: &'a Path,
    cobdir: Option<&'a Path>,
    platform: Option<Platform>,
    /// That of Micro Focus, as after `MF:`; none for the latest.
    version: Option<&'a str>,
    /// What the environment variable has.
    cobopt: Option<&'a str>,
    /// Not with MFCROW_DISABLE, which turns `directives.mf` off.
    reads_common: bool,
}

/// Where in the folder of COBDIR a file of the system is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Itself,
    Etc,
}

impl Place {
    const ALL: [Place; 2] = [Place::Itself, Place::Etc];

    fn of(self, folder: &Path, name: &str) -> PathBuf {
        match self {
            Place::Itself => folder.join(name),
            Place::Etc => folder.join("etc").join(name),
        }
    }
}

/// Where the compiler of a version looks for a file of the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Told {
    /// None if no page tells it.
    told: Option<Place>,
    /// Why a file in another place is refused; none if the page of the version settles that it does not count.
    others: Option<&'static str>,
    /// What else settles it, before the remedy which the file has.
    settled_by: &'static str,
}

impl Told {
    const fn by_page(place: Place) -> Told {
        Told { told: Some(place), others: None, settled_by: "" }
    }
}

/// `cobol.dir` is in the folder of COBDIR itself by system-reference-1-39 of COBOL 3.2 for UNIX, 10.2.6.2.1 of cycobc (Server Express 4.0 SP2;
/// 9.2.6.2.1 of 5.0 and 5.1) and HHBUCHCOMP09 of Enterprise Developer 2.1, 2.2, 2.2 Update 1 and 2.3; in its folder `etc` by HHBUCHCOMP09 of
/// 2.2 Update 2, 2.3 Update 1 and all later ones. No page was found for the others.
fn place_of_cobol_dir(version: Option<&str>) -> Told {
    let Some(version) = version else {
        return Told {
            told: Some(Place::Etc),
            others: Some("no version of Micro Focus is set, and up to 2.2 Update 1 the compiler looks for cobol.dir in the folder of COBDIR itself, later in its folder etc (HHBUCHCOMP09 of Enterprise Developer 2.1 and 2.2 Update 2; 10.2.6.2.1 of cycobc, Server Express 4.0 SP2)"),
            settled_by: "set the version, as MF:12.0 or MF:SX5.0, or ",
        };
    };
    let release = releases::micro_focus().meant(version);
    match release.map(|r| (r.name, r.level)) {
        Some(("3.2" | "SX4.0SP2" | "SX5.0" | "2.1" | "2.2" | "2.2U1", _)) => Told::by_page(Place::Itself),
        Some(("2.3", _)) => Told {
            told: Some(Place::Itself),
            others: Some("the page of 2.3 tells that cobol.dir is looked for in the folder of COBDIR itself, but those of 2.2 Update 2 and 2.3 Update 1 in its folder etc (HHBUCHCOMP09)"),
            settled_by: "",
        },
        Some((_, Some(18..))) => Told::by_page(Place::Etc),
        _ => Told { told: None, others: Some("no page was found which tells whether this version looks for cobol.dir in the folder of COBDIR itself or in its folder etc"), settled_by: "" },
    }
}

/// `cobopt` is in the folder of COBDIR itself by system-reference-1-39 of COBOL 3.2 for UNIX; in its folder `etc` by 10.2.2.1.1 of cycobc (Server Express
/// 4.0 SP2; 5.0 and 5.1 alike), HRCDRHCDIR2R from 2.2 Update 2 on and GUID-BC811861. Between the first two no page was found.
fn place_of_cobopt(version: Option<&str>) -> Told {
    let Some(version) = version else {
        return Told {
            told: Some(Place::Etc),
            others: Some("no version of Micro Focus is set, and COBOL 3.2 reads cobopt in the folder of COBDIR itself, Server Express 4.0 SP2 and later ones in its folder etc (system-reference-1-39 of COBOL for UNIX; 10.2.2.1.1 of cycobc, Server Express 4.0 SP2)"),
            settled_by: "set the version, as MF:12.0 or MF:3.2, or ",
        };
    };
    let release = releases::micro_focus().meant(version);
    match release.map(|r| (r.name, r.level)) {
        Some(("3.2", _)) => Told::by_page(Place::Itself),
        Some((name, Some(12..))) if !matches!(name, "NE4.0" | "SX4.0SP1") => Told::by_page(Place::Etc),
        _ => Told { told: None, others: Some("no page was found which tells whether this version reads cobopt in the folder of COBDIR itself or in its folder etc"), settled_by: "" },
    }
}

/// A file of the system in the folder of COBDIR, for [`Directives::look`].
struct SystemFile {
    name: &'static str,
    place: Told,
    gives: fn(&str) -> bool,
    /// Of the place, for the message on a COBDIR with several paths, with what to do instead.
    pages: &'static str,
    instead_of_list: &'static str,
    instead: &'static str,
}

/// What [`Directives::look`] finds: the file which counts, or one which is refused, with the message.
#[derive(Default)]
struct Looked {
    file: Option<PathBuf>,
    refused: Option<(PathBuf, String)>,
}

/// Whether the compiler of a version reads `directives.mf`: from 9.0 on (GUID-F4E050FE of 9.0, a technology preview there; ocv1760453527613 of 10.0,
/// abv1742951388503 of 11.0, yqb1776857029111 of 12.0). 8.0 has the level of 9.0, but not the page.
fn has_common_directives(version: Option<&str>) -> bool {
    version.is_none_or(|v| crate::micro_focus_level(v).is_some_and(|l| l >= 22) && !crate::micro_focus_product_before(v, "9.0"))
}

/// The first `directives.mf` with a directive among those which the compiler reads: in the current folder and the ones above it, up to that which is
/// marked `@root` (syf1742953090009 of 12.0, GUID-10EA0775 of 9.0). `#` starts a comment, `@` an attribute and `[` a pattern (chw1776857187575).
fn common_directives(current: &Path) -> Option<PathBuf> {
    let current = std::path::absolute(current).unwrap_or_else(|_| current.to_path_buf());
    for file in current.ancestors().map(|f| f.join("directives.mf")) {
        if !cobaltite_core::inputs::is_file(&file) {
            continue;
        }
        // One which cannot be read as text may have directives.
        let Ok(text) = read(&file) else { return Some(file) };
        let (mut is_root, mut is_for_cobol) = (false, true);
        for line in text.lines().map(|l| l.split('#').next().unwrap_or_default().trim()).filter(|l| !l.is_empty()) {
            if line.starts_with('[') {
                is_for_cobol = !is_pattern_of_ims(line);
            } else if line.starts_with('@') {
                is_root |= line.eq_ignore_ascii_case("@root");
            } else if is_for_cobol {
                return Some(file);
            }
        }
        if is_root {
            return None;
        }
    }
    None
}

/// Whether a pattern of `directives.mf` matches only the sources of IMS, whose compilers are others, as `[*.{psb,PSB}]`, `[*.{dbd,DBD}]` and
/// `[*.{mfs,MFS}]` in the example of 12.0 (oex1742953089935): "The file extension specifications indicate the type of code and therefore which compiler
/// to use" (chw1776857187575).
fn is_pattern_of_ims(pattern: &str) -> bool {
    let Some((_, extension)) = pattern.strip_prefix('[').and_then(|p| p.strip_suffix(']')).and_then(|p| p.rsplit_once('.')) else { return false };
    let several = extension.strip_prefix('{').and_then(|e| e.strip_suffix('}'));
    several.unwrap_or(extension).split(',').all(|e| ["psb", "dbd", "mfs"].iter().any(|ims| e.trim().eq_ignore_ascii_case(ims)))
}

/// The file which COBOPT names, if it has a path and no options (COBOPT in cyaenv and 10.2.2.1.2 of cycobc, Server Express 4.0 SP2; system-reference-2-78 of
/// COBOL for UNIX): options start with `-`, and the other lines with `set` or `cobextn:`.
fn file_of_cobopt(text: &str) -> Option<&str> {
    let text = text.trim();
    let first = text.split_whitespace().next()?;
    let has_options = text.split_whitespace().any(|w| w.starts_with('-')) || first.eq_ignore_ascii_case("set") || first.to_ascii_lowercase().starts_with("cobextn:");
    (!has_options && !text.contains('\n')).then_some(text)
}

/// Whether the text of a file of directives has any: not one which is empty or has only comments. What is not understood
/// counts, as it is refused later.
fn gives_directives(text: &str) -> bool {
    settings(&file_text(text)).map_or(true, |all| !all.is_empty())
}

/// The paths of a COBDIR which has several, none if it has one: apart by `;` ("[;] path-name [; path-name ] ...", 1.12 of prwrit,
/// Object COBOL 4.1) or by `:` (2.2.1.2 of prcall, Server Express 2.0), as on UNIX. Both part them on every platform, as Cobaltite
/// can run on another than that of the rules, but a `:` after a drive letter and before `\` or `/` does not. A name of one folder
/// which has such a character is no list to the caller, who looks in the whole value first.
fn paths_of_cobdir(value: &Path) -> Vec<PathBuf> {
    // In the code sets of Japanese and in UTF-8 neither character is a part of another one.
    let bytes = value.as_os_str().as_encoded_bytes();
    let mut paths = Vec::new();
    let mut start = 0;
    for (i, &b) in bytes.iter().enumerate() {
        let is_drive = b == b':' && i == start + 1 && bytes[start].is_ascii_alphabetic() && matches!(bytes.get(i + 1), Some(b'\\' | b'/'));
        if b == b';' || b == b':' && !is_drive {
            paths.push(path_of(&bytes[start..i]));
            start = i + 1;
        }
    }
    if paths.is_empty() {
        return paths;
    }
    paths.push(path_of(&bytes[start..]));
    paths
}

#[cfg(unix)]
fn path_of(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

#[cfg(not(unix))]
fn path_of(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

/// The directives which options of the command `cob` give: each `-C` has a text as after
/// `$SET` (HRCDRHCDIR13 of Visual COBOL 11.0: `cob -C 'addsyn "low" == "lowlight"' a.cbl`).
/// The other options are no directives. A parameter after `=`, as `-C assign=external`, `cob` makes one in
/// parentheses (6.5.1 of cycomp, Server Express 4.0 SP2), which `$SET` and the files of directives do not take.
fn directives_of_cob(text: &str) -> Vec<String> {
    directives_of_cob_as_written(text).iter().map(|d| equals_as_parentheses(d)).collect()
}

/// `assign=external flag=ans85` as `assign(external) flag(ans85)`: an `=` right after a name, outside quotes and
/// parentheses, and the parameter after it up to the next space (6.5.1 of cycomp, Server Express 4.0 SP2, where
/// "cob は等号 … を、かっこを使用する形式 … にマップします"). `ADDSYN "low" == "lowlight"` stays as it is.
fn equals_as_parentheses(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_');
    let (mut out, mut quote, mut depth, mut open) = (String::new(), None, 0, false);
    for (i, &c) in chars.iter().enumerate() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => depth -= 1,
            (None, '=') if depth == 0 && !open && i > 0 && is_name(chars[i - 1]) && chars.get(i + 1).is_some_and(|n| *n != '=' && !n.is_whitespace()) => {
                out.push('(');
                open = true;
                continue;
            }
            (None, _) if c.is_whitespace() && open && depth == 0 => {
                out.push(')');
                open = false;
            }
            _ => {}
        }
        out.push(c);
    }
    if open {
        out.push(')');
    }
    out
}

/// The text of each `-C` as it is written.
fn directives_of_cob_as_written(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (word, tail) = rest.split_at(end);
        rest = tail.trim_start();
        if word != "-C" {
            continue;
        }
        match rest.chars().next() {
            Some(quote @ ('\'' | '"')) => {
                let body = &rest[quote.len_utf8()..];
                let close = body.find(quote).unwrap_or(body.len());
                found.push(body[..close].to_string());
                rest = body[(close + quote.len_utf8()).min(body.len())..].trim_start();
            }
            Some(_) => {
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                found.push(rest[..end].to_string());
                rest = rest[end..].trim_start();
            }
            None => {}
        }
    }
    found
}

/// `DIRECTIVES"file"`, `DIR"file"` and `USE"file"` (cyadir of Object COBOL 4.1).
fn names_file(s: &crate::options::Setting) -> bool {
    matches!(s.name.replace('-', "").as_str(), "DIRECTIVES" | "DIR" | "USE") && s.arguments.len() == 1
}

/// What is in the quotes or parentheses of `USE"name"`, in its case. A parameter is in double quotes
/// or in parentheses (HRCDRHCDIR0X of Visual COBOL 11.0; HHBUCHCOMP0A of 8.0 and cycomp of Server Express
/// 4.0 SP2 add `=` on the command line of `cob`); single quotes, as `USE'name'`, no page searched takes, so
/// such a file is not read.
fn argument_as_written(text: &str) -> Result<String, String> {
    let start = text.find(['"', '\'', '(']).ok_or_else(|| format!("no file in {text}"))?;
    let close = match &text[start..start + 1] {
        "(" => ')',
        "\"" => '"',
        _ => return Err(format!("{text}: a file name in single quotes is not read: the pages searched (HRCDRHCDIR0X of Visual COBOL 11.0, HHBUCHCOMP0A of 8.0, cyadir of Object COBOL 4.1 and Server Express 2.0 and 2.2 SP1) put a parameter in double quotes or parentheses, and none was found that takes single quotes")),
    };
    let end = text[start + 1..].find(close).ok_or_else(|| format!("no file in {text}"))? + start + 1;
    Ok(text[start + 1..end].trim().to_string())
}

/// The text of a file of directives (`cobol.dir`, those which `DIRECTIVES` and `USE` name) or of the
/// options of `cob` (`$COBDIR/etc/cobopt`), in the encoding of the sources (`--encoding`,
/// [`cobaltite_core::util::source_encoding`]): such a file has the code set of the system, as the
/// sources have, such as Shift_JIS or EUC-JP for the literals of `CONSTANT` and for comments.
fn read(file: &Path) -> Result<String, String> {
    let bytes = cobaltite_core::inputs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    text_of(&bytes, cobaltite_core::util::source_encoding().as_deref()).map_err(|why| format!("{}: {why}", file.display()))
}

/// The bytes of a file as [`read`] takes them. Bytes which are no characters of the encoding are an
/// error, not U+FFFD: what the compiler would read there is not known. A byte order mark is kept as
/// before, so that the first directive is not understood: no page tells that the compiler takes it away.
fn text_of(bytes: &[u8], encoding: Option<&str>) -> Result<String, String> {
    use cobaltite_core::util::{decode_bytes_with, is_utf8};
    if is_utf8(encoding) {
        return String::from_utf8(bytes.to_vec()).map_err(|e| {
            format!("the bytes from {} on are no characters of UTF-8; another code set is given with --encoding", e.utf8_error().valid_up_to())
        });
    }
    let text = decode_bytes_with(bytes, encoding);
    // Of these code sets GB18030 alone has U+FFFD as a character: such a file is refused, never misread.
    if text.contains('\u{FFFD}') {
        return Err(format!("it has bytes which are no characters of {}", encoding.unwrap_or_default()));
    }
    Ok(text)
}

/// The directives of a file as one line: one or more on each line, apart by spaces, colons or
/// semicolons (HHBUCHCOMP09, 0A of Visual COBOL 8.0). A line with `&` and a space at its start
/// is a comment (DIRECTIVES in cyadir of Object COBOL 4.1).
fn file_text(text: &str) -> String {
    let lines = text.lines().filter(|l| !(l.starts_with("& ") || l.trim_end() == "&"));
    let mut out = String::new();
    for line in lines {
        let mut quote: Option<char> = None;
        let mut depth = 0;
        for c in line.chars() {
            match (quote, c) {
                (Some(q), _) if c == q => quote = None,
                (Some(_), _) => {}
                (None, '"' | '\'') => quote = Some(c),
                (None, '(') => depth += 1,
                (None, ')') => depth -= 1,
                (None, ':' | ';') if depth == 0 => {
                    out.push(' ');
                    continue;
                }
                _ => {}
            }
            out.push(c);
        }
        out.push(' ');
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, files: &[(&str, &str)]) -> Folder {
            let bytes: Vec<(&str, &[u8])> = files.iter().map(|(path, text)| (*path, text.as_bytes())).collect();
            Folder::of_bytes(name, &bytes)
        }

        fn of_bytes(name: &str, files: &[(&str, &[u8])]) -> Folder {
            let dir = std::env::temp_dir().join(format!("cobaltite-directives-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            for (path, bytes) in files {
                let path = dir.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, bytes).unwrap();
            }
            std::fs::create_dir_all(&dir).unwrap();
            Folder(dir)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn lines(all: &[&str]) -> Vec<String> {
        all.iter().map(|l| l.to_string()).collect()
    }

    #[test]
    fn files_of_directives() {
        let f = Folder::new(
            "files",
            &[
                ("cobol.dir", "& defaults\nNOMF:ANS85;OSVS\n"),
                ("mine.dir", "VSC2\"2\" USE\"inner\"\nNOTRUNC\n"),
                ("inner", "SIGN\"ASCII\"\n"),
                ("system/x.cfg", "DIALECT\"MF\" CHARSET(\"ASCII\")\n"),
            ],
        );
        let d = Directives::gather_with(&f.0, Some(&f.0.join("system")), None, None, &lines(&["USE\"mine\" MF\"18\"", "DIR(x.cfg)"])).unwrap();
        assert_eq!(d.outside, ["NOMF ANS85 OSVS", "VSC2\"2\" SIGN\"ASCII\" NOTRUNC MF\"18\"", "DIALECT\"MF\" CHARSET(\"ASCII\")"]);
        assert_eq!(d.expand("NOTRUNC USE\"mine.dir\"").unwrap(), "NOTRUNC VSC2\"2\" SIGN\"ASCII\" NOTRUNC");
        assert_eq!(d.expand("CONSTANT A \"B\"").unwrap(), "CONSTANT A \"B\"");
        assert!(d.expand("USE\"nowhere\"").unwrap_err().contains("nowhere"));
        let without = Directives::gather_with(&f.0, None, None, None, &lines(&["NOCOBOLDIR", "TRUNC"])).unwrap();
        assert_eq!(without.outside, ["NOCOBOLDIR", "TRUNC"]);
    }

    /// The name of a file of directives in double quotes or in parentheses (HRCDRHCDIR0X of Visual COBOL 11.0); in
    /// single quotes, which no page searched takes for a parameter (HRCDRHCDIR0X; HHBUCHCOMP0A of 8.0; cyadir of Object
    /// COBOL 4.1, Server Express 2.0 and 2.2 SP1, "quotation marks (" ")"; cycomp and cycobc of Server Express 4.0 SP2,
    /// where single quotes are only those of the shell around the text of `-C`), the file is
    /// not read and the directives are refused, also where a file of directives names another so.
    #[test]
    fn names_of_files_in_single_quotes_hrcdrhcdir0x() {
        let f = Folder::new("quotes", &[("mine.dir", "NOTRUNC\n"), ("a.dir", "USE'mine'\n")]);
        let d = Directives::gather_with(&f.0, None, None, None, &[]).unwrap();
        assert_eq!(d.expand("USE\"mine\" DIR(mine.dir) DIRECTIVES\"mine\" USE(mine)").unwrap(), "NOTRUNC NOTRUNC NOTRUNC NOTRUNC");
        for form in ["USE'mine'", "DIRECTIVES'mine.dir'", "OSVS DIR'mine'", "USE\"a\""] {
            let error = d.expand(form).unwrap_err();
            assert!(error.contains("a file name in single quotes is not read: the pages searched") && error.contains("HRCDRHCDIR0X"), "{form}: {error}");
        }
        let error = Directives::gather_with(&f.0, None, None, None, &lines(&["USE\"a\""])).unwrap_err();
        assert!(error.starts_with("USE'mine': a file name in single quotes is not read"), "{error}");
    }

    /// The files are read in the encoding of the sources, `--encoding`: `cobol.dir` (HHBUCHCOMP09 of Visual COBOL 8.0), a file
    /// which `USE` names (HHBUCHCOMP0A) and `$COBDIR/etc/cobopt` (GUID-BC811861), here with a comment (cyadir of Object
    /// COBOL 4.1) and the literal of `CONSTANT` (GUID-57C303C9) in Shift_JIS and in EUC-JP. Bytes which are no characters of
    /// the encoding are an error, never U+FFFD; so is a file in Shift_JIS without `--encoding`, which is UTF-8 then.
    #[test]
    fn files_in_the_encoding_of_the_sources() {
        use cobaltite_core::util::set_thread_source_encoding;
        // 日 and 本: X'93FA' and X'967B' in Shift_JIS, X'C6FC' and X'CBDC' in EUC-JP.
        let sjis = Folder::of_bytes(
            "sjis",
            &[
                ("cobol.dir", &b"& \x93\xfa\x96\x7b\nCONSTANT MSG \"\x93\xfa\x96\x7b\"\n"[..]),
                ("mine.dir", &b"CONSTANT SUB \"\x96\x7b\"\n"[..]),
                ("etc/cobopt", &b"-C 'CONSTANT OPT \"\x93\xfa\"'\n"[..]),
            ],
        );
        let euc = Folder::of_bytes("euc", &[("cobol.dir", &b"& \xc6\xfc\xcb\xdc\nCONSTANT MSG \"\xc6\xfc\xcb\xdc\"\n"[..])]);
        let gather = |f: &Folder| Directives::gather_with(&f.0, Some(&f.0), Some(Platform::Unix), None, &lines(&["USE\"mine\""]));
        set_thread_source_encoding(Some("Shift_JIS")).unwrap();
        let in_sjis = gather(&sjis);
        let euc_in_sjis = Directives::gather_with(&euc.0, None, None, None, &[]);
        set_thread_source_encoding(Some("EUC-JP")).unwrap();
        let in_euc = Directives::gather_with(&euc.0, None, None, None, &[]);
        let sjis_in_euc = gather(&sjis);
        set_thread_source_encoding(None).unwrap();
        let in_utf8 = gather(&sjis);
        assert_eq!(in_sjis.unwrap().outside, ["CONSTANT MSG \"日本\"", "CONSTANT OPT \"日\"", "CONSTANT SUB \"本\""]);
        assert_eq!(in_euc.unwrap().outside, ["CONSTANT MSG \"日本\""]);
        for (error, encoding) in [(euc_in_sjis, "Shift_JIS"), (sjis_in_euc, "EUC-JP")] {
            let error = error.unwrap_err();
            assert!(error.contains("cobol.dir: it has bytes which are no characters of ") && error.ends_with(encoding), "{error}");
        }
        let error = in_utf8.unwrap_err();
        assert!(error.contains("cobol.dir: the bytes from 2 on are no characters of UTF-8; another code set is given with --encoding"), "{error}");
    }

    /// `-C` of `cob` with its text in single quotes, in double quotes or without (HRCDRHCDIR13, 4C, 50
    /// and BT of Visual COBOL 11.0, GUID-5A026D58 of 8.0); `-C` joined to its text is in no manual.
    #[test]
    fn options_of_cob() {
        assert_eq!(directives_of_cob("cob -C 'addsyn \"low\" == \"lowlight\"' a.cbl"), ["addsyn \"low\" == \"lowlight\""]);
        assert_eq!(directives_of_cob("-C 'NOMF' -x -C \"ANS85\"\n-C OSVS -C 'USE\"mine\"'"), ["NOMF", "ANS85", "OSVS", "USE\"mine\""]);
        assert_eq!(directives_of_cob("-C"), Vec::<String>::new());
        assert_eq!(directives_of_cob("-CNOMF x -c 'OSVS'"), Vec::<String>::new());
    }

    /// `-C assign=external` of `cob`: the parameter after `=` becomes one in parentheses, as `cob` maps it (6.5.1 of
    /// cycomp, Server Express 4.0 SP2, with its two examples); `==` of ADDSYN and `=` inside quotes stay. `$SET` and the
    /// files of directives do not take `=` (HHBUCHCOMP08): there it is not understood as an option (`options.rs`).
    #[test]
    fn equals_in_options_of_cob_cycomp() {
        assert_eq!(directives_of_cob("cob -C assign=external -C flag=ans85 pi.cbl"), ["assign(external)", "flag(ans85)"]);
        assert_eq!(directives_of_cob("cob -C \"assign=external flag=ans85\" pi.cbl"), ["assign(external) flag(ans85)"]);
        assert_eq!(directives_of_cob("-C 'addsyn \"low\" == \"lowlight\"' -C 'CONSTANT A \"x=y\"' -C NOOOCTRL=+W"), ["addsyn \"low\" == \"lowlight\"", "CONSTANT A \"x=y\"", "NOOOCTRL(+W)"]);
        let f = Folder::new("equals", &[]);
        let d = Directives::gather_with(&f.0, None, Some(Platform::Unix), Some("-C sourcetabstop=4"), &lines(&["MF\"18\""])).unwrap();
        assert_eq!(d.outside, ["sourcetabstop(4)", "MF\"18\""]);
    }

    /// Which directives of the first of the outside ones are in `cobol.dir` itself, not in a file which it names
    /// (HHBUCHCOMP09 of Enterprise Developer 2.3: the compiler goes on without one of `cobol.dir` which it rejects;
    /// HHBUCHCOMP0A for the file named). Without `cobol.dir`, or with NOCOBOLDIR, there are none.
    #[test]
    fn directives_of_cobol_dir_itself_hhbuchcomp09() {
        let f = Folder::new("own", &[("cobol.dir", "NOTRUNC USE\"more\"\nOSVS\n"), ("more.dir", "SIGN\"ASCII\" MF\"18\"\n")]);
        let d = Directives::gather_with(&f.0, None, None, None, &lines(&["IBMCOMP"])).unwrap();
        assert_eq!(d.outside, ["NOTRUNC SIGN\"ASCII\" MF\"18\" OSVS", "IBMCOMP"]);
        assert_eq!(d.cobol_dir, Some(vec![true, false, false, true]));
        let plain = Folder::new("own-plain", &[("cobol.dir", "NOTRUNC\nOSVS\n")]);
        assert_eq!(Directives::gather_with(&plain.0, None, None, None, &[]).unwrap().cobol_dir, Some(vec![true, true]));
        assert_eq!(Directives::gather_with(&f.0, None, None, None, &lines(&["NOCOBOLDIR"])).unwrap().cobol_dir, None);
        let none = Folder::new("own-none", &[]);
        assert_eq!(Directives::gather_with(&none.0, None, None, None, &lines(&["OSVS"])).unwrap().cobol_dir, None);
    }

    /// `$COBDIR/etc/cobopt` and `COBOPT` count on UNIX alone (GUID-BC811861 of Visual COBOL 8.0): by the platform of
    /// the rules, whichever machine runs the test. Where the rules do not tell it, either of them is an error.
    #[test]
    fn cobopt_and_cobopt_of_the_system() {
        let f = Folder::new("cobopt", &[("etc/cobopt", "-C 'NOMF' -C 'USE\"mine\"'\n"), ("mine.dir", "OSVS\n")]);
        let on = |platform: Option<Platform>, cobdir: Option<&Path>, cobopt: Option<&str>| Directives::gather_with(&f.0, cobdir, platform, cobopt, &lines(&["MF\"18\""]));
        let d = on(Some(Platform::Unix), Some(f.0.as_path()), Some("-C \"ANS85\" -v")).unwrap();
        assert_eq!(d.outside, ["NOMF", "OSVS", "ANS85", "MF\"18\""]);
        let d = on(Some(Platform::Windows), Some(f.0.as_path()), Some("-C \"ANS85\" -v")).unwrap();
        assert_eq!(d.outside, ["MF\"18\""]);
        for (cobdir, cobopt, named) in [(Some(f.0.as_path()), Some("-C OSVS"), "cobopt and the environment variable COBOPT have"), (Some(f.0.as_path()), None, "cobopt has"), (None, Some("-C OSVS"), "The environment variable COBOPT has")] {
            let error = on(None, cobdir, cobopt).unwrap_err();
            assert!(error.contains(named) && error.contains("GUID-BC811861") && error.ends_with(Platform::HOW_TO_SET), "{error}");
        }
        assert_eq!(on(None, None, None).unwrap().outside, ["MF\"18\""]);
        let d = Directives::gather_with(&f.0, None, Some(Platform::Unix), None, &[]).unwrap();
        assert_eq!(d.outside, Vec::<String>::new());
    }

    /// The paths of COBDIR: `;` (1.12 of prwrit, Object COBOL 4.1) and `:` (2.2.1.2 of prcall, Server Express 2.0) part them, the `:` of a
    /// drive does not, and an empty one stays, for the current folder.
    #[test]
    fn paths_of_cobdir_prwrit_prcall() {
        let paths = |value: &str| paths_of_cobdir(Path::new(value)).iter().map(|p| p.to_str().unwrap().to_string()).collect::<Vec<_>>();
        for one in ["", "/opt/cobol", "C:\\cobol", "d:/cobol", "\\\\server\\cobol", "."] {
            assert_eq!(paths(one), Vec::<String>::new(), "{one}");
        }
        assert_eq!(paths("/a:/b"), ["/a", "/b"]);
        assert_eq!(paths("C:\\a;C:\\b"), ["C:\\a", "C:\\b"]);
        assert_eq!(paths("d:/cobol/lbr;d:/cobol/exedll"), ["d:/cobol/lbr", "d:/cobol/exedll"]);
        assert_eq!(paths(";C:\\a"), ["", "C:\\a"]);
        assert_eq!(paths(":/a:"), ["", "/a", ""]);
        assert_eq!(paths("a:b"), ["a", "b"]);
    }

    /// A COBDIR with several paths: no page tells whether `cobol.dir` (HHBUCHCOMP09 of Visual COBOL 8.0), `cobopt` (GUID-BC811861) and the
    /// files of USE and DIRECTIVES (HHBUCHCOMP0A, HRCDRHCDIR2R) are looked for in each of them. Where none has the file, all goes on; where one
    /// has and it would count, it is refused, and nothing is left out in silence.
    #[test]
    fn cobdir_with_several_paths_hhbuchcomp09_guid_bc811861_hhbuchcomp0a() {
        for (number, separator) in [(1, ";"), (2, ":")] {
            let f = Folder::new(&format!("list-{number}"), &[("one/x", ""), ("two/x", ""), ("here/x", "")]);
            let (here, two) = (f.0.join("here"), f.0.join("two"));
            let list = PathBuf::from([f.0.join("one"), two.clone()].map(|p| p.to_str().unwrap().to_string()).join(separator));
            let write = |path: PathBuf, text: &str| {
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, text).unwrap();
            };
            let gather = |platform: Option<Platform>, given: &[&str]| Directives::gather_with(&here, Some(&list), platform, None, &lines(given));
            let refused = |result: Result<Directives, String>, file: &Path, what: &str, instead: &str| {
                let error = result.unwrap_err();
                let start = format!("not supported: COBDIR has several paths, {}, and there is {}, but no page tells whether {what} is looked for in each of them (", list.display(), file.display());
                assert!(error.starts_with(&start) && error.contains(instead), "{error}");
            };
            let every = [None, Some(Platform::Unix), Some(Platform::Windows)];

            // None of them gives a directive: not there, empty, of comments, or a cobopt with other lines (10.2.2.1.1 of cycobc).
            for (name, text) in [("etc/cobol.dir", ""), ("etc/cobol.dir", "& NOMF\n"), ("etc/cobopt", "\n"), ("etc/cobopt", "set COBCPY=/usr/lib/cblcpy\ncobextn: .AD .FD\n-v\n"), ("mine.dir", "& NOMF\n")] {
                write(f.0.join("one").join(name), text);
                for platform in every {
                    assert_eq!(gather(platform, &["OSVS"]).unwrap().outside, ["OSVS"], "{separator} {name}: {text}");
                }
                if name == "mine.dir" {
                    assert_eq!(gather(None, &["USE\"mine\" OSVS"]).unwrap().outside.join(" ").split_whitespace().last(), Some("OSVS"));
                    std::fs::remove_file(f.0.join("one").join(name)).unwrap();
                }
            }
            // Those stay in the first folder, so what follows finds the file of the second.
            for platform in every {
                assert_eq!(gather(platform, &["OSVS"]).unwrap().outside, ["OSVS"], "{separator}");
            }
            assert_eq!(gather(None, &["USE\"mine\""]).unwrap_err(), "the file of directives mine is not there");

            // cobol.dir in the second: refused, but not with NOCOBOLDIR or one in the current folder.
            let file = two.join("etc").join("cobol.dir");
            write(file.clone(), "NOMF\n");
            for platform in every {
                refused(gather(platform, &[]), &file, "cobol.dir", "put the cobol.dir which counts in the current folder");
            }
            assert_eq!(gather(None, &["NOCOBOLDIR"]).unwrap().outside, ["NOCOBOLDIR"]);
            write(here.join("cobol.dir"), "OSVS\n");
            assert_eq!(gather(None, &[]).unwrap().outside, ["OSVS"]);

            // cobopt in the second counts on UNIX alone.
            let file = two.join("etc").join("cobopt");
            write(file.clone(), "-C NOMF\n");
            refused(gather(Some(Platform::Unix), &[]), &file, "cobopt", "set COBDIR to the one folder whose cobopt counts");
            assert_eq!(gather(Some(Platform::Windows), &[]).unwrap().outside, ["OSVS"]);
            let error = gather(None, &[]).unwrap_err();
            assert!(error.starts_with(&format!("{} has the options of cob", file.display())) && error.ends_with(Platform::HOW_TO_SET), "{error}");

            // A file of directives.
            let file = two.join("mine.dir");
            write(file.clone(), "NOTRUNC\n");
            for given in ["USE\"mine\"", "DIRECTIVES\"mine\"", "DIR(mine)"] {
                refused(gather(Some(Platform::Windows), &[given]), &file, "the file of directives mine", "give its whole path");
            }
            // As $SET of the source has it, which is expanded later.
            let set = gather(Some(Platform::Windows), &[]).unwrap().expand("USE\"mine\"").map(|_| Directives::default());
            refused(set, &file, "the file of directives mine", "give its whole path");
            let whole = format!("USE\"{}\"", file.display());
            assert_eq!(gather(Some(Platform::Windows), &[&whole]).unwrap().outside, ["OSVS", "NOTRUNC"]);
            write(here.join("mine.dir"), "TRUNC\n");
            assert_eq!(gather(Some(Platform::Windows), &["USE\"mine\""]).unwrap().outside, ["OSVS", "TRUNC"]);
        }
    }

    /// One folder whose name has a `:` or `;` is looked in as it is; an empty path of a list is the current folder (1.12 of prwrit, Object COBOL 4.1).
    #[test]
    fn cobdir_of_one_folder_with_a_separator_in_its_name_prwrit() {
        let f = Folder::new("one;name", &[("etc/cobol.dir", "NOMF\n"), ("elsewhere/x", "")]);
        assert_eq!(Directives::gather_with(&f.0.join("elsewhere"), Some(&f.0), None, None, &[]).unwrap().outside, ["NOMF"]);
        let empty = Directives::gather_with(&f.0, Some(Path::new(";nowhere")), None, None, &[]).unwrap_err();
        assert!(empty.contains("COBDIR has several paths, ;nowhere, and there is ") && empty.contains("cobol.dir is looked for in each"), "{empty}");
    }

    /// As [`Directives::gather_with`], for a version of Micro Focus.
    fn at_version(f: &Folder, version: Option<&str>, platform: Option<Platform>, cobopt: Option<&str>, given: &[&str]) -> Result<Directives, String> {
        let (current, cobdir) = (f.0.join("here"), f.0.join("system"));
        Directives::gather_at(&Around { current: &current, cobdir: Some(&cobdir), platform, version, cobopt, reads_common: true }, &lines(given))
    }

    /// Where `cobol.dir` is: in the folder of COBDIR itself by system-reference-1-39 of COBOL for UNIX 3.2, cycobc of Server Express 4.0 SP2 to 5.1 and
    /// HHBUCHCOMP09 of 2.1 to 2.2 Update 1 and 2.3; in its `etc` by HHBUCHCOMP09 of 2.2 Update 2, 2.3 Update 1 and later. The other place is not looked
    /// in; where no page tells the place, or no version is set, a file which would count is refused.
    #[test]
    fn place_of_cobol_dir_by_version_hhbuchcomp09() {
        let at = |name: &str, own: &str, etc: &str, version: Option<&str>, given: &[&str]| {
            let f = Folder::new(name, &[("here/x", ""), ("system/cobol.dir", own), ("system/etc/cobol.dir", etc)]);
            at_version(&f, version, None, None, given).map(|d| d.outside)
        };
        for version in ["3.2", "SX4.0SP2", "SX5.0", "2.1", "2.2", "2.2U1", "16", "17"] {
            assert_eq!(at("place-own", "NOMF\n", "OSVS\n", Some(version), &[]).unwrap(), ["NOMF"], "{version}");
        }
        for version in ["2.2U2", "2.3U1", "2.3U2", "18", "3.0", "8.0", "11.0", "12.0"] {
            assert_eq!(at("place-etc", "NOMF\n", "OSVS\n", Some(version), &[]).unwrap(), ["OSVS"], "{version}");
        }
        // No version: the latest, whose file is in etc; one in the folder itself would count for the older ones.
        let refused = |result: Result<Vec<String>, String>, place: &str, why: &str| {
            let error = result.unwrap_err();
            let path = place.split('/').fold(String::new(), |all, part| if all.is_empty() { part.to_string() } else { Path::new(&all).join(part).display().to_string() });
            assert!(error.starts_with("not supported: ") && error.contains(&format!("{path} is there, but {why}")) && error.contains("put the cobol.dir which counts in the current folder, that of the project with --project, or give NOCOBOLDIR if none counts"), "{error}");
        };
        assert_eq!(at("place-none", "", "OSVS\n", None, &[]).unwrap(), ["OSVS"]);
        assert_eq!(at("place-none", "& NOMF\n", "OSVS\n", None, &[]).unwrap(), ["OSVS"]);
        refused(at("place-none", "NOMF\n", "OSVS\n", None, &[]), "system/cobol.dir", "no version of Micro Focus is set");
        assert_eq!(at("place-none", "NOMF\n", "", None, &["NOCOBOLDIR"]).unwrap(), ["NOCOBOLDIR"]);
        // 2.3, between two whose pages tell the other place.
        assert_eq!(at("place-23", "NOMF\n", "", Some("2.3"), &[]).unwrap(), ["NOMF"]);
        refused(at("place-23", "", "OSVS\n", Some("2.3"), &[]), "system/etc/cobol.dir", "the page of 2.3 tells");
        refused(at("place-23", "NOMF\n", "OSVS\n", Some("2.3"), &[]), "system/etc/cobol.dir", "the page of 2.3 tells");
        // No page.
        for version in ["OC4.1", "10", "NE3.0", "SX2.2", "11", "NE4.0", "SX4.0SP1", "NE5.1", "12", "14"] {
            refused(at("place-untold", "NOMF\n", "", Some(version), &[]), "system/cobol.dir", "no page was found");
            refused(at("place-untold", "", "OSVS\n", Some(version), &[]), "system/etc/cobol.dir", "no page was found");
            assert_eq!(at("place-untold", "", "", Some(version), &["OSVS"]).unwrap(), ["OSVS"], "{version}");
        }
        // The current folder comes first at every version.
        for version in [None, Some("2.3"), Some("NE3.0")] {
            let f = Folder::new("place-here", &[("here/cobol.dir", "ANS85\n"), ("system/cobol.dir", "NOMF\n"), ("system/etc/cobol.dir", "OSVS\n")]);
            assert_eq!(at_version(&f, version, None, None, &[]).unwrap().outside, ["ANS85"]);
        }
    }

    /// Where `cobopt` is: in the folder of COBDIR itself by system-reference-1-39 of COBOL for UNIX 3.2, in its `etc` by 10.2.2.1.1 of cycobc (Server Express
    /// 4.0 SP2) and GUID-BC811861 of Visual COBOL 8.0. A list of folders is looked in by the same places.
    #[test]
    fn place_of_cobopt_by_version_guid_bc811861() {
        let at = |own: &str, etc: &str, version: Option<&str>, platform: Platform| {
            let f = Folder::new("place-cobopt", &[("here/x", ""), ("system/cobopt", own), ("system/etc/cobopt", etc)]);
            at_version(&f, version, Some(platform), None, &[]).map(|d| d.outside)
        };
        assert_eq!(at("-C NOMF\n", "-C OSVS\n", Some("3.2"), Platform::Unix).unwrap(), ["NOMF"]);
        for version in ["SX4.0SP2", "SX5.0", "2.1", "2.3", "2.3U2", "12.0"] {
            assert_eq!(at("-C NOMF\n", "-C OSVS\n", Some(version), Platform::Unix).unwrap(), ["OSVS"], "{version}");
        }
        assert_eq!(at("set COBCPY=/a\n", "-C OSVS\n", None, Platform::Unix).unwrap(), ["OSVS"]);
        for (own, etc, version, why) in [
            ("-C NOMF\n", "-C OSVS\n", None, "no version of Micro Focus is set"),
            ("-C NOMF\n", "", Some("SX2.2"), "no page was found"),
            ("", "-C OSVS\n", Some("OC4.1"), "no page was found"),
        ] {
            let error = at(own, etc, version, Platform::Unix).unwrap_err();
            assert!(error.starts_with("not supported: ") && error.contains(&format!("cobopt is there, but {why}")) && error.contains("COBOPT to the path of the cobopt which counts"), "{error}");
            assert_eq!(at(own, etc, version, Platform::Windows).unwrap(), Vec::<String>::new());
        }
        // In a list, by the version.
        let f = Folder::new("place-list", &[("here/x", ""), ("one/x", ""), ("two/cobol.dir", "NOMF\n")]);
        let (here, list) = (f.0.join("here"), [f.0.join("one"), f.0.join("two")].map(|p| p.to_str().unwrap().to_string()).join(";"));
        let gather = |version: Option<&str>| Directives::gather_at(&Around { current: &here, cobdir: Some(Path::new(&list)), platform: None, version, cobopt: None, reads_common: true }, &[]);
        assert_eq!(gather(Some("12.0")).unwrap().outside, Vec::<String>::new());
        for version in [None, Some("SX5.0"), Some("NE5.1")] {
            assert!(gather(version).unwrap_err().starts_with("not supported: COBDIR has several paths, "), "{version:?}");
        }
    }

    /// COBOPT has options, or the path of a file with options (COBOPT in cyaenv and 10.2.2.1.2 of cycobc, Server Express 4.0 SP2; system-reference-2-78 of COBOL for
    /// UNIX), whose example is `COBOPT=temp/options`. It counts on UNIX alone.
    #[test]
    fn cobopt_names_a_file_cyaenv() {
        let f = Folder::new("cobopt-file", &[("here/temp/options", "set COBCPY=/a\n-C ANS85\n-C \"USE(mine)\"\n"), ("here/mine.dir", "OSVS\n"), ("system/etc/cobopt", "-C NOMF\n")]);
        let at = |platform: Option<Platform>, cobopt: &str| at_version(&f, Some("SX5.0"), platform, Some(cobopt), &["IBMCOMP"]).map(|d| d.outside);
        let whole = f.0.join("here").join("temp").join("options");
        for cobopt in ["temp/options", " temp/options ", whole.to_str().unwrap()] {
            assert_eq!(at(Some(Platform::Unix), cobopt).unwrap(), ["NOMF", "ANS85", "OSVS", "IBMCOMP"], "{cobopt}");
        }
        let error = at(Some(Platform::Unix), "temp/other").unwrap_err();
        assert!(error.starts_with("The environment variable COBOPT names a file with options of cob, ") && error.contains("which is not there"), "{error}");
        assert_eq!(at(Some(Platform::Windows), "temp/other").unwrap(), ["IBMCOMP"]);
        assert!(at(None, "temp/options").unwrap_err().ends_with(Platform::HOW_TO_SET));
        // Options, not a path.
        for (cobopt, found) in [("", None), ("set COBCPY=/a", None), ("cobextn: .AD", None), ("-v", None), ("set COBCPY=/a\n-C ANS85", Some("ANS85")), ("a.cbl -C ANS85", Some("ANS85"))] {
            let all: Vec<&str> = ["NOMF"].into_iter().chain(found).chain(["IBMCOMP"]).collect();
            assert_eq!(at(Some(Platform::Unix), cobopt).unwrap(), all, "{cobopt}");
        }
    }

    /// `directives.mf` counts from 9.0 on (GUID-F4E050FE of 9.0, yqb1776857029111 of Visual COBOL 12.0), in the current folder and the ones above up to that marked
    /// `@root` (syf1742953090009): it is not read, so one with a directive is refused, and not with MFCROW_DISABLE (GUID-18794181).
    #[test]
    fn directives_mf_guid_f4e050fe_yqb1776857029111() {
        let text = "@root\n# Of all\n[*.cbl] # COBOL\nsourceformat(variable)\n";
        let at = |files: &[(&str, &str)], version: Option<&str>, reads_common: bool| {
            let f = Folder::new("common", files);
            let current = f.0.join("top").join("here");
            std::fs::create_dir_all(&current).unwrap();
            Directives::gather_at(&Around { current: &current, cobdir: None, platform: None, version, cobopt: None, reads_common }, &[]).map(|d| d.outside)
        };
        for file in ["top/here/directives.mf", "top/directives.mf"] {
            for version in [None, Some("9.0"), Some("10.0"), Some("11.0"), Some("12.0"), Some("22")] {
                let error = at(&[(file, text)], version, true).unwrap_err();
                assert!(error.starts_with("not supported: ") && error.contains("directives.mf is there, whose directives count from 9.0 on") && error.contains("set the environment variable MFCROW_DISABLE to Y"), "{version:?}: {error}");
            }
            for version in ["8.0", "7.0", "2.3U2", "SX5.0"] {
                assert_eq!(at(&[(file, text)], Some(version), true).unwrap(), Vec::<String>::new(), "{version}");
            }
            assert_eq!(at(&[(file, text)], None, false).unwrap(), Vec::<String>::new());
        }
        // Without a directive, and above the root.
        let root = ("top/here/directives.mf", "@root\n# sourceformat(variable)\n[*.cbl]\n");
        assert_eq!(at(&[root], None, true).unwrap(), Vec::<String>::new());
        assert_eq!(at(&[root, ("top/directives.mf", text)], None, true).unwrap(), Vec::<String>::new());
        assert!(at(&[("top/here/directives.mf", "[*.cbl]\n"), ("top/directives.mf", text)], None, true).is_err());
        // Blocks for the sources of IMS alone (oex1742953089935).
        for (pattern, counts) in [
            ("[*.{mfs,MFS}]", false),
            ("[*.{dbd,DBD}]", false),
            ("[*.psb] # PSB", false),
            ("[ims/*.PSB]", false),
            ("[*.{psb,cbl}]", true),
            ("[*]", true),
            ("[*.*]", true),
            ("[mf*.cbl]", true),
            ("[{a.cbl,b.psb}]", true),
            ("", true),
        ] {
            let found = at(&[("top/here/directives.mf", &format!("@root\n{pattern}\nNOLIST\n"))], None, true);
            assert_eq!(found.is_err(), counts, "{pattern}: {found:?}");
        }
        assert!(at(&[("top/here/directives.mf", "@root\n[*.psb]\nNOLIST\n[*.cbl]\nNOTRUNC\n")], None, true).is_err());
    }

    #[test]
    fn cobol_dir_of_the_system() {
        let f = Folder::new("system", &[("etc/cobol.dir", "NOMF\n")]);
        let d = Directives::gather_with(&f.0.join("elsewhere"), Some(&f.0), None, None, &[]).unwrap();
        assert_eq!(d.outside, ["NOMF"]);
        let f = Folder::new("loop", &[("a.dir", "USE\"a\"\n")]);
        assert!(Directives::gather_with(&f.0, None, None, None, &lines(&["USE\"a\""])).unwrap_err().contains("name each other"));
    }
}
