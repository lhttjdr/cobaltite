//! Directives of Micro Focus which are not in `$SET` of the source: those of the file
//! `cobol.dir`, of the project and of the command line, and those in the files which
//! `DIRECTIVES` and `USE` name. The compiler takes them in this order, and then the `$SET`
//! statements of the source, so that these override the others ("コンパイラ指令の処理順序",
//! GUID-BC811861 of Visual COBOL 8.0). From 9.0 on `directives.mf` comes after
//! `cobol.dir` (`common_directives.rs`). `$COBDIR/etc/cobopt` and `COBOPT` hold options of the
//! command `cob`, which are read on UNIX alone, as the manual has it: on the platform of the rules,
//! not on the machine which runs Cobaltite. All these files are read in the encoding of the
//! sources (`--encoding`).

use std::path::{Path, PathBuf};

use crate::common_directives;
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
    /// The folders of COBCPY where `cobopt` or `COBOPT` sets it (`set COBCPY=...`, 10.2.2.1.2 of cycobc, Server Express 4.0 SP2;
    /// system-reference-1-39 of COBOL for UNIX): `cob` sets the variable, whatever it had. An empty one is the current folder.
    pub cobcpy: Option<Vec<PathBuf>>,
    /// What sets `cobcpy`: the file or COBOPT, with its line.
    pub cobcpy_from: Option<String>,
    /// Why the folders are not told which the last such line sets: refused where a copybook is looked for in those of COBCPY.
    pub cobcpy_untold: Option<String>,
    /// The environment variables which the lines `set` of `cobopt` and `COBOPT` set, in their order: the value, or why it is not told.
    pub set: Vec<(String, Result<String, String>)>,
}

/// The source for which the directives are gathered: those of `directives.mf` are for the sources which its patterns match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compiled<'a> {
    Source(&'a Path),
    /// Nothing is compiled, so that `directives.mf` does not count.
    Nothing,
    /// It is not told: a `directives.mf` with directives is refused.
    NotTold,
}

/// Whether there is a file with common directives (`directives.mf`, or one which MFCROW_CONFIG names) in the folder or above it, so
/// that the directives may depend on the source. Whether the version reads it is not asked here. `found` are the directives
/// gathered for one source or for none, whose `cobopt` may set MFCROW_CONFIG.
pub fn has_common_directives_around(current: &Path, found: Option<&Directives>) -> bool {
    let configured = match found.and_then(|d| set_by_cob(&d.set, "MFCROW_CONFIG")) {
        Some(value) => value.ok(),
        None => environment("MFCROW_CONFIG"),
    };
    common_directives::is_around(current, configured)
}

/// A variable of the environment, told to [`cobaltite_core::inputs`].
fn environment(name: &str) -> Option<String> {
    cobaltite_core::inputs::variable(name);
    std::env::var(name).ok()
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
        Self::gather_of(current, cobdir, platform, None, Compiled::NotTold, lines)
    }

    /// As [`Directives::gather`], by the platform and the version of Micro Focus of `rules`: the version tells where in the folder of
    /// COBDIR `cobol.dir` and `cobopt` are ([`place_of_cobol_dir`], [`place_of_cobopt`]) and whether there is `directives.mf`,
    /// whose directives are those for `compiled`.
    pub fn gather_for(current: &Path, cobdir: Option<&Path>, rules: &Rules, compiled: Compiled, lines: &[String]) -> Result<Directives, String> {
        Self::gather_of(current, cobdir, rules.platform, rules.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")), compiled, lines)
    }

    fn gather_of(current: &Path, cobdir: Option<&Path>, platform: Option<Platform>, version: Option<&str>, compiled: Compiled, lines: &[String]) -> Result<Directives, String> {
        let cobopt = std::env::var("COBOPT").ok();
        Self::gather_at(&Around { current, cobdir, platform, version, cobopt: cobopt.as_deref(), compiled, environment: &environment }, lines)
    }

    /// As [`Directives::gather`], with what the environment variable `COBOPT` holds in place
    /// of the variable.
    #[cfg(test)]
    fn gather_with(current: &Path, cobdir: Option<&Path>, platform: Option<Platform>, cobopt: Option<&str>, lines: &[String]) -> Result<Directives, String> {
        Self::gather_at(&Around { current, cobdir, platform, version: None, cobopt, compiled: Compiled::NotTold, environment: &|_| None }, lines)
    }

    fn gather_at(around: &Around, lines: &[String]) -> Result<Directives, String> {
        let Around { current, cobdir, platform, version, compiled, environment, .. } = *around;
        let paths = cobdir.map(paths_of_cobdir).unwrap_or_default();
        // An empty path is the current folder.
        let listed: Vec<PathBuf> = paths.iter().map(|p| if p.as_os_str().is_empty() { current.to_path_buf() } else { p.clone() }).collect();
        let folders: Vec<PathBuf> = std::iter::once(current.to_path_buf()).chain(cobdir.map(Path::to_path_buf)).chain(listed.iter().cloned()).collect();
        let cobdir_list = cobdir.filter(|_| !listed.is_empty()).map(Path::to_path_buf);
        let mut out = Directives { outside: Vec::new(), folders, cobdir_list, cobol_dir: None, cobcpy: None, cobcpy_from: None, cobcpy_untold: None, set: Vec::new() };
        // `cob` reads its options first, and sets the variables of their lines `set` for the compiler. What is wrong with them is told
        // in their place, after the files which come before them.
        let options = out.options_of_cob(around, &listed);
        if let Ok(options) = &options {
            let told = |(line, name, value): (String, String, Result<String, &'static str>), of: &OfCob| {
                let value = match &of.untold {
                    Some(why) => Err(format!("{} has the line `{line}`, but {why}", of.whose)),
                    None => value.map_err(|why| of.untold_value(&line, why)),
                };
                (name, value)
            };
            out.set = options.iter().flat_map(|o| variables_of_cob(&o.text).into_iter().map(move |v| told(v, o))).collect();
        }
        let variable = |name: &str| set_by_cob(&out.set, name).map_or_else(|| Ok(environment(name)), |v| v.map(Some));
        // "Y" in 9.0 (GUID-18794181), "true" from 10.0 on (yqb1776857029111 of 12.0).
        let is_off = || -> Result<bool, String> {
            let value = variable("MFCROW_DISABLE").map_err(|why| format!("not supported: {why}: write the value itself, or set MFCROW_DISABLE in the environment"))?;
            Ok(value.is_some_and(|v| ["Y", "true"].iter().any(|off| v.trim().eq_ignore_ascii_case(off))))
        };
        let off = if compiled == Compiled::Nothing || !has_common_directives(version) { Ok(true) } else { is_off() };
        let common = if off == Ok(true) {
            Vec::new()
        } else {
            let found = common_directives::gather(&common_directives::Asked {
                current,
                source: match compiled {
                    Compiled::Source(source) => Some(source),
                    _ => None,
                },
                platform,
                has_configurations: version.is_none_or(|v| crate::micro_focus_level(v).is_some_and(|l| l >= 24)),
                has_comments_after: version.is_none_or(|v| crate::micro_focus_level(v).is_some_and(|l| l >= 23)),
                variable: &variable,
            });
            // Whether it is off matters only where it gives a directive.
            match off {
                Err(why) if !found.as_ref().is_ok_and(Vec::is_empty) => return Err(why),
                _ => found?,
            }
        };
        // COBOLDIR cannot be in $SET (cyadir of Object COBOL 4.1). "If NOCOBOLDIR is set anywhere, the directives in this file are
        // not processed" (iqb1742952353169 of 12.0): in directives.mf and in the options of `cob` too, before these lines.
        let of_cob: Vec<String> = options.iter().flatten().flat_map(|o| directives_of_cob(&o.text)).collect();
        let mut reads_cobol_dir = true;
        for line in common.iter().chain(&of_cob).chain(lines) {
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
        // Then those of directives.mf, and after them, before the lines, the directives which the options of `cob` in
        // `$COBDIR/etc/cobopt` and in `COBOPT` give (GUID-BC811861; iqb1742952353169 of 12.0).
        for line in &common {
            out.outside.push(out.expand(line)?);
        }
        let options = options?;
        for directive in options.iter().flat_map(|o| directives_of_cob(&o.text)) {
            out.outside.push(out.expand(&directive)?);
        }
        match cobcpy_of_cob(&options, around)? {
            Some(Ok((folders, from))) => (out.cobcpy, out.cobcpy_from) = (Some(folders), Some(from)),
            Some(Err(why)) => out.cobcpy_untold = Some(why),
            None => {}
        }
        for line in lines {
            out.outside.push(out.expand(line)?);
        }
        Ok(out)
    }

    /// What to tell where a line `set` of `cobopt` or COBOPT gives other folders of COBCPY than `given`, which `by` gave: the line
    /// counts, as `cob` sets the variable for the compiler (10.2.2.1.2 of cycobc, Server Express 4.0 SP2; system-reference-1-39 of COBOL for
    /// UNIX: "to force the cob command to set the specified environment variable").
    pub fn cobcpy_instead(&self, given: &[PathBuf], by: &str) -> Option<String> {
        let set = self.cobcpy.as_deref()?;
        let current = self.folders.first().map_or(Path::new(""), PathBuf::as_path);
        // An empty one is the current folder. By their parts, so that a separator at the end is no difference.
        let whole = |folders: &[PathBuf]| -> Vec<PathBuf> { folders.iter().map(|f| if f.as_os_str().is_empty() { current.to_path_buf() } else { current.join(f) }).collect() };
        if given.is_empty() || whole(set) == whole(given) {
            return None;
        }
        let shown = |folders: &[PathBuf]| match whole(folders) {
            all if all.is_empty() => "none".to_string(),
            all => all.iter().map(|f| f.display().to_string()).collect::<Vec<_>>().join(", "),
        };
        Some(format!(
            "{}, so the folders of COBCPY are {}, not those of {by}, {}: cob sets the variable for the compiler (10.2.2.1.2 of cycobc, Server Express 4.0 SP2). Take one of the two out, or give both the same folders",
            self.cobcpy_from.as_deref().unwrap_or_default(),
            shown(set),
            shown(given)
        ))
    }

    /// The texts with options of `cob`, that of `$COBDIR/etc/cobopt` and then that of `COBOPT` (GUID-BC811861). They count on UNIX
    /// alone: on the platform of the rules, not on the machine which runs this.
    fn options_of_cob(&self, around: &Around, listed: &[PathBuf]) -> Result<Vec<OfCob>, String> {
        let Around { current, cobdir, platform, version, cobopt, .. } = *around;
        if platform == Some(Platform::Windows) {
            return Ok(Vec::new());
        }
        let Looked { file, refused, without } = self.look(
            cobdir,
            listed,
            &SystemFile {
                name: "cobopt",
                place: place_of_cobopt(version),
                gives: options_count,
                pages: "GUID-BC811861 of Visual COBOL 8.0; 10.2.2.1.1 of cycobc, Server Express 4.0 SP2",
                instead_of_list: "set COBDIR to the one folder whose cobopt counts, with the cobol.dir and the cobsql.dir which count in the current folder, that of the project with --project",
                instead: "put the cobol.dir and the cobsql.dir which count in the current folder, that of the project with --project, set COBDIR to a folder without a cobopt, and COBOPT to the path of the cobopt which counts, if one does (where COBOPT has options already, to that of a copy of it with these at the end)",
            },
        )?;
        // Those where it is not told whether they count, and which set only variables which few read: refused where one is read.
        let without = without.into_iter().map(|(file, why)| Ok(OfCob { text: read(&file)?, whose: file.display().to_string(), untold: Some(why) })).collect::<Result<Vec<_>, String>>()?;
        let file = refused.as_ref().map(|(file, _)| file.clone()).or(file);
        if platform.is_none() {
            if file.is_none() && cobopt.is_none() {
                return Ok(without);
            }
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
        if let Some((_, why)) = refused {
            return Err(why);
        }
        let mut texts = Vec::new();
        let mut take = |text: String, whose: String| texts.push(OfCob { text, whose, untold: None });
        if let Some(file) = file {
            take(read(&file)?, file.display().to_string());
        }
        // COBOPT has options, or the path of a file with them, as those of `cobopt`.
        match cobopt.map(|c| (c, file_of_cobopt(c))) {
            Some((_, Some(name))) => {
                let file = current.join(name);
                if !cobaltite_core::inputs::is_file(&file) {
                    return Err(format!(
                        "The environment variable COBOPT names a file with options of cob, {}, which is not there (COBOPT in cyaenv, Server Express 4.0 SP2: either options or such a file)",
                        file.display()
                    ));
                }
                take(read(&file)?, file.display().to_string());
            }
            Some((options, None)) => take(options.to_string(), String::from(COBOPT)),
            None => {}
        }
        // Before those of COBOPT, which count in any case.
        let at = texts.len() - usize::from(cobopt.is_some());
        texts.splice(at..at, without);
        Ok(texts)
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
            Some(variable) => match set_by_cob(&self.set, variable) {
                Some(value) => value.map_err(|why| format!("not supported: the file of directives {name} is named by a variable: {why}: write the value itself"))?,
                None => match environment(variable) {
                    Some(value) => value,
                    None => return Ok(None),
                },
            },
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
        let mut without = Vec::new();
        if let Some(why) = what.place.others {
            for place in Place::ALL.into_iter().filter(|p| what.place.told != Some(*p)) {
                let file = place.of(folder, what.name);
                if is_giving(&file)? {
                    let why = format!("not supported: {} is there, but {why}: {}{}", file.display(), what.place.settled_by, what.instead);
                    return Ok(Looked { file: None, refused: Some((file, why)), without });
                }
                if file.is_file() {
                    without.push((file, why.to_string()));
                }
            }
        }
        if let Some(file) = what.place.told.map(|p| p.of(folder, what.name)).filter(|f| cobaltite_core::inputs::is_file(f)) {
            return Ok(Looked { file: Some(file), refused: None, without });
        }
        for folder in listed {
            for place in Place::ALL.into_iter().filter(|p| what.place.others.is_some() || what.place.told == Some(*p)) {
                let file = place.of(folder, what.name);
                if is_giving(&file)? {
                    let why = self.not_told(&file, what.name, what.pages, what.instead_of_list);
                    return Ok(Looked { file: None, refused: Some((file, why)), without });
                }
                if file.is_file() {
                    without.push((file, format!("COBDIR has several paths, and no page tells whether {} is looked for in each of them ({})", what.name, what.pages)));
                }
            }
        }
        Ok(Looked { without, ..Looked::default() })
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
    compiled: Compiled<'a>,
    /// The environment variables, but COBDIR and COBOPT.
    environment: &'a dyn Fn(&str) -> Option<String>,
}

/// How the messages name the text of COBOPT.
const COBOPT: &str = "the environment variable COBOPT";

/// A text with options of `cob`.
struct OfCob {
    text: String,
    /// The name of what has it.
    whose: String,
    /// Why it is not told whether it counts, for one without directives.
    untold: Option<String>,
}

impl OfCob {
    /// Why the value of a line `set` is not told. In double quotes around the text of COBOPT "the shell expands $COBDIR and $HOME", not in
    /// single ones (10.2.2.1.2 of cycobc, Server Express 4.0 SP2); what `cob` does with a `$` which reaches it, no page tells.
    fn untold_value(&self, line: &str, why: &str) -> String {
        let shell = if self.whose == COBOPT && line.contains('$') { "; with double quotes around the text of COBOPT, not single ones, the shell puts in the values of $COBDIR and $HOME" } else { "" };
        format!("{} has the line `{line}`, but {why}, and no page tells what cob makes of that (10.2.2.1.2 of cycobc, Server Express 4.0 SP2{shell})", self.whose)
    }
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
            settled_by: "set the version, as MF:VC-12.0 or MF:SX-5.0, or ",
        };
    };
    let release = releases::micro_focus().meant(version);
    match release.map(|r| (r.name, r.level)) {
        Some(("COBOL-3.2" | "SX-4.0-SP2" | "SX-5.0" | "VC-2.1" | "VC-2.2" | "VC-2.2-U1", _)) => Told::by_page(Place::Itself),
        Some(("VC-2.3", _)) => Told {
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
            settled_by: "set the version, as MF:VC-12.0 or MF:COBOL-3.2, or ",
        };
    };
    let release = releases::micro_focus().meant(version);
    match release.map(|r| (r.name, r.level)) {
        Some(("COBOL-3.2", _)) => Told::by_page(Place::Itself),
        Some((name, Some(12..))) if !matches!(name, "NE-4.0" | "SX-4.0-SP1") => Told::by_page(Place::Etc),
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

/// What [`Directives::look`] finds: the file which counts, or one which is refused, with the message; and those where it is not told
/// whether they count, with why, which give nothing.
#[derive(Default)]
struct Looked {
    file: Option<PathBuf>,
    refused: Option<(PathBuf, String)>,
    without: Vec<(PathBuf, String)>,
}

/// Whether the compiler of a version reads `directives.mf`: from 9.0 on (GUID-F4E050FE of 9.0, a technology preview there; ocv1760453527613 of 10.0,
/// abv1742951388503 of 11.0, yqb1776857029111 of 12.0). 8.0 has the level of 9.0, but not the page.
fn has_common_directives(version: Option<&str>) -> bool {
    version.is_none_or(|v| crate::micro_focus_level(v).is_some_and(|l| l >= 22) && !crate::micro_focus_product_before(v, "VC-9.0"))
}

/// The variables which the lines `set` of the options of `cob` set, as `set COBCPY=/usr/lib/cblcpy`: each line with its name and value,
/// or with why the value is not told. `cob` "sets the environment variable" (10.2.2.1.1 and 10.2.2.1.2 of cycobc, Server Express 4.0 SP2;
/// system-reference-1-39 and 2-78 of COBOL for UNIX). What `cob` does with quotes, `$` or a space there, the pages do not tell, nor what a second
/// variable on the line is: cycobc has `set environment-variable=value`, system-reference-2-78 `SET environment-variable=value...`.
fn variables_of_cob(text: &str) -> Vec<(String, String, Result<String, &'static str>)> {
    let mut found = Vec::new();
    for line in text.lines().map(str::trim) {
        let Some(rest) = line.get(..3).filter(|w| w.eq_ignore_ascii_case("set")).map(|_| &line[3..]).filter(|r| r.starts_with(char::is_whitespace)) else { continue };
        let (name, value) = match rest.split_once('=') {
            Some((name, value)) => (name.trim(), Ok(value)),
            None => (rest.split_whitespace().next().unwrap_or_default(), Err("it has no =")),
        };
        let value = value.and_then(|v| match v {
            _ if name.contains(char::is_whitespace) => Err("it has something between set and the name"),
            _ if v.contains(char::is_whitespace) => Err("its value has a space"),
            _ if v.contains(['$', '"', '\'', '`']) => Err("its value has a $ or quotes"),
            v => Ok(v.to_string()),
        });
        let name = name.split_whitespace().last().unwrap_or_default();
        found.push((line.to_string(), name.to_string(), value));
        // The first word after the first `=` is the end of the value.
        let after = rest.split_once('=').and_then(|(_, after)| after.split_once(char::is_whitespace)).map_or("", |(_, after)| after);
        let others = after.split_whitespace().filter_map(|w| w.split_once('=')).map(|(name, _)| name).filter(|n| !n.is_empty());
        found.extend(others.map(|n| (line.to_string(), n.to_string(), Err("it sets another variable before this one"))));
    }
    found
}

/// Whether the options of `cob` give what counts here: directives, or a variable which changes where files are looked for.
fn options_count(text: &str) -> bool {
    const READ: [&str; 5] = ["COBCPY", "COBDIR", "COBOPT", "MFCROW_DISABLE", "MFCROW_CONFIG"];
    !directives_of_cob(text).is_empty() || variables_of_cob(text).iter().any(|(_, name, _)| READ.contains(&name.as_str()))
}

/// The folders of COBCPY and what sets them, or why they are not told.
type Cobcpy = Result<(Vec<PathBuf>, String), String>;

/// The folders of COBCPY which the options of `cob` set; the last line counts, whatever those before it have. COBDIR and COBOPT there are
/// refused unless they are what the environment has: no page tells whether `cob` then reads its files anew.
fn cobcpy_of_cob(options: &[OfCob], around: &Around) -> Result<Option<Cobcpy>, String> {
    let mut cobcpy = None;
    // By their parts, so that a separator at the end is no difference.
    let folders = |value: &str| -> Vec<PathBuf> {
        let several = paths_of_cobdir(Path::new(value));
        let all = if several.is_empty() { vec![PathBuf::from(value)] } else { several };
        all.into_iter().map(|p| around.current.join(p)).collect()
    };
    for of in options {
        let whose = &of.whose;
        for (line, name, value) in variables_of_cob(&of.text) {
            let is_the_same = match (name.as_str(), &value) {
                ("COBCPY", Ok(value)) => {
                    cobcpy = Some(Ok((folders_of_cobcpy(value, around.current), format!("{whose} has the line `{line}`"))));
                    continue;
                }
                ("COBCPY", Err(why)) => {
                    cobcpy = Some(Err(format!(
                        "not supported: {}: write it as set COBCPY=folder:folder on a line of its own, with the folders themselves, or take the line out and give the folders with --cobcpy, or as \
                         `cobcpy` in [copybooks] of cobaltite.toml",
                        of.untold_value(&line, why)
                    )));
                    continue;
                }
                ("COBDIR", Ok(value)) => around.cobdir.is_some_and(|d| folders(&d.to_string_lossy()) == folders(value)),
                ("COBOPT", Ok(value)) => around.cobopt == Some(value.as_str()),
                ("COBDIR" | "COBOPT", Err(_)) => false,
                _ => continue,
            };
            if !is_the_same {
                // A value which is not told is refused in the environment and here alike.
                let instead = match value {
                    Ok(_) => format!("set {name} to this value in the environment too, or take the line out"),
                    Err(_) => format!("take the line out, and set {name} in the environment alone"),
                };
                return Err(format!(
                    "not supported: {whose} has the line `{line}`, and no page tells whether cob, which has read its files by then, reads others by the new value (10.2.2.1.1 of cycobc, Server \
                     Express 4.0 SP2): {instead}"
                ));
            }
        }
    }
    Ok(cobcpy)
}

/// The folders of COBCPY, relative ones of the current folder; an empty one is that folder, and stays empty, as `cobcpy` of a project has it.
fn folders_of_cobcpy(value: &str, current: &Path) -> Vec<PathBuf> {
    if value.is_empty() {
        return Vec::new();
    }
    let several = paths_of_cobdir(Path::new(value));
    let all = if several.is_empty() { vec![PathBuf::from(value)] } else { several };
    all.into_iter().map(|p| if p.as_os_str().is_empty() { p } else { current.join(p) }).collect()
}

/// What the lines `set` give a variable, the last one; none if they do not set it. The error is why its value is not told.
fn set_by_cob(set: &[(String, Result<String, String>)], name: &str) -> Option<Result<String, String>> {
    set.iter().rev().find(|(n, _)| n == name).map(|(_, value)| value.clone())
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

/// [MF] The folders of COPYPATH"list-of-directories" as written, at a version of Micro Focus (none for the latest) and on a platform, and why
/// the list is refused, for the message on the directive.
///
/// - Semicolons part them: "Use semicolons to separate the directories" (HRCDRHCDIRCQ of each version, mqm1743705986778_1 of 9.0).
/// - From 10.0 on: "Use semicolons (Windows), or colons (UNIX)" (avm1743378378012_1 of 10.0; mtq1742953117195_1 of 11.0 and 12.0). A `:` elsewhere is
///   refused, as it is hardly a part of the name.
/// - Neither does in quotes, nor does the `:` of a drive, as in `C:\copy`; `C:copy` has one too, but not on UNIX.
pub fn copy_path_parts<'a>(list: &'a str, version: Option<&str>, platform: Option<Platform>) -> (Vec<&'a str>, Option<&'static str>) {
    let has_colons = version.is_none_or(|v| crate::micro_focus_level(v).is_some_and(|l| l >= 23));
    // Where C:copy may be two folders on UNIX, it is no drive.
    let is_unix = platform == Some(Platform::Unix) || platform.is_none() && has_colons;
    let bytes = list.as_bytes();
    let (mut parts, mut start, mut quote, mut why) = (Vec::new(), 0, None, None);
    for (i, &b) in bytes.iter().enumerate() {
        let is_drive = || matches!(list[start..i].trim_start().as_bytes(), [letter] if letter.is_ascii_alphabetic()) && (!is_unix || matches!(bytes.get(i + 1), Some(b'\\' | b'/')));
        let is_end = match quote {
            Some(q) => {
                quote = Some(q).filter(|q| b != *q);
                false
            }
            None if b == b'"' || b == b'\'' => {
                quote = Some(b);
                false
            }
            None if b == b':' && !is_drive() => match platform {
                Some(Platform::Unix) if has_colons => true,
                None if has_colons => {
                    why = Some(COPYPATH_COLON_NO_PLATFORM);
                    false
                }
                _ => {
                    why = Some(COPYPATH_COLON);
                    false
                }
            },
            None => b == b';',
        };
        if is_end {
            parts.push(&list[start..i]);
            start = i + 1;
        }
    }
    parts.push(&list[start..]);
    (parts, why)
}

/// The text of `Platform::HOW_TO_SET` at its end, as the tests check.
const COPYPATH_COLON_NO_PLATFORM: &str = "with a : in its list, which parts the folders on UNIX alone (avm1743378378012_1 of Visual COBOL 10.0, mtq1742953117195_1 of 11.0 and 12.0), and the rules do not tell the \
     platform: write ; between the folders, or set `platform = 'windows'` or `'unix'` in a rule file, given by `--rules` or by `rules = [...]` in cobaltite.toml";

const COPYPATH_COLON: &str = "with a : in its list, which parts the folders on UNIX alone, from 10.0 on (avm1743378378012_1 of Visual COBOL 10.0; the pages before it have semicolons alone, HRCDRHCDIRCQ): write ; between the folders, \
     and a folder whose name has a : in quotes";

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
/// "cob は等号 … を、かっこを使用する形式 … にマップします"). The `==` between spaces of `ADDSYN "low" == "lowlight"` is the one `=` of
/// the syntax of ADDSYN, as only the example of the command line has two (HRCDRHCDIR13).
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
            (None, '=') if depth == 0 && i > 1 && chars[i - 1] == '=' && chars[i - 2].is_whitespace() && chars.get(i + 1).is_some_and(|n| n.is_whitespace()) => continue,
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
pub(crate) fn read(file: &Path) -> Result<String, String> {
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
        assert_eq!(directives_of_cob("cob -C 'addsyn \"low\" == \"lowlight\"' a.cbl"), ["addsyn \"low\" = \"lowlight\""]);
        assert_eq!(directives_of_cob("-C 'NOMF' -x -C \"ANS85\"\n-C OSVS -C 'USE\"mine\"'"), ["NOMF", "ANS85", "OSVS", "USE\"mine\""]);
        assert_eq!(directives_of_cob("-C"), Vec::<String>::new());
        assert_eq!(directives_of_cob("-CNOMF x -c 'OSVS'"), Vec::<String>::new());
    }

    /// `-C assign=external` of `cob`: the parameter after `=` becomes one in parentheses, as `cob` maps it (6.5.1 of
    /// cycomp, Server Express 4.0 SP2, with its two examples); `=` inside quotes stays, and `==` of ADDSYN is `=` (HRCDRHCDIR13). `$SET` and the
    /// files of directives do not take `=` (HHBUCHCOMP08): there it is not understood as an option (`options.rs`).
    #[test]
    fn equals_in_options_of_cob_cycomp() {
        assert_eq!(directives_of_cob("cob -C assign=external -C flag=ans85 pi.cbl"), ["assign(external)", "flag(ans85)"]);
        assert_eq!(directives_of_cob("cob -C \"assign=external flag=ans85\" pi.cbl"), ["assign(external) flag(ans85)"]);
        assert_eq!(directives_of_cob("-C 'addsyn \"low\" == \"lowlight\"' -C 'CONSTANT A \"x=y\"' -C NOOOCTRL=+W"), ["addsyn \"low\" = \"lowlight\"", "CONSTANT A \"x=y\"", "NOOOCTRL(+W)"]);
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
            for (name, text) in [("etc/cobol.dir", ""), ("etc/cobol.dir", "& NOMF\n"), ("etc/cobopt", "\n"), ("etc/cobopt", "set COBPATH=/usr/lib\ncobextn: .AD .FD\n-v\n"), ("mine.dir", "& NOMF\n")] {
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
        Directives::gather_at(&Around { current: &current, cobdir: Some(&cobdir), platform, version, cobopt, compiled: Compiled::NotTold, environment: &|_| None }, &lines(given))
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
        for version in ["COBOL-3.2", "SX-4.0-SP2", "SX-5.0", "VC-2.1", "VC-2.2", "VC-2.2-U1", "LEVEL-16", "LEVEL-17"] {
            assert_eq!(at("place-own", "NOMF\n", "OSVS\n", Some(version), &[]).unwrap(), ["NOMF"], "{version}");
        }
        for version in ["VC-2.2-U2", "VC-2.3-U1", "VC-2.3-U2", "LEVEL-18", "VC-3.0", "VC-8.0", "VC-11.0", "VC-12.0"] {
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
        assert_eq!(at("place-23", "NOMF\n", "", Some("VC-2.3"), &[]).unwrap(), ["NOMF"]);
        refused(at("place-23", "", "OSVS\n", Some("VC-2.3"), &[]), "system/etc/cobol.dir", "the page of 2.3 tells");
        refused(at("place-23", "NOMF\n", "OSVS\n", Some("VC-2.3"), &[]), "system/etc/cobol.dir", "the page of 2.3 tells");
        // No page.
        for version in ["OC-4.1", "LEVEL-10", "NE-3.0", "SX-2.2", "LEVEL-11", "NE-4.0", "SX-4.0-SP1", "NE-5.1", "LEVEL-12", "LEVEL-14"] {
            refused(at("place-untold", "NOMF\n", "", Some(version), &[]), "system/cobol.dir", "no page was found");
            refused(at("place-untold", "", "OSVS\n", Some(version), &[]), "system/etc/cobol.dir", "no page was found");
            assert_eq!(at("place-untold", "", "", Some(version), &["OSVS"]).unwrap(), ["OSVS"], "{version}");
        }
        // The current folder comes first at every version.
        for version in [None, Some("VC-2.3"), Some("NE-3.0")] {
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
        assert_eq!(at("-C NOMF\n", "-C OSVS\n", Some("COBOL-3.2"), Platform::Unix).unwrap(), ["NOMF"]);
        for version in ["SX-4.0-SP2", "SX-5.0", "VC-2.1", "VC-2.3", "VC-2.3-U2", "VC-12.0"] {
            assert_eq!(at("-C NOMF\n", "-C OSVS\n", Some(version), Platform::Unix).unwrap(), ["OSVS"], "{version}");
        }
        assert_eq!(at("set COBPATH=/a\n", "-C OSVS\n", None, Platform::Unix).unwrap(), ["OSVS"]);
        for (own, etc, version, why) in [
            ("-C NOMF\n", "-C OSVS\n", None, "no version of Micro Focus is set"),
            ("set COBCPY=/a\n", "", None, "no version of Micro Focus is set"),
            ("-C NOMF\n", "", Some("SX-2.2"), "no page was found"),
            ("", "-C OSVS\n", Some("OC-4.1"), "no page was found"),
        ] {
            let error = at(own, etc, version, Platform::Unix).unwrap_err();
            assert!(error.starts_with("not supported: ") && error.contains(&format!("cobopt is there, but {why}")) && error.contains("COBOPT to the path of the cobopt which counts"), "{error}");
            assert_eq!(at(own, etc, version, Platform::Windows).unwrap(), Vec::<String>::new());
        }
        // In a list, by the version.
        let f = Folder::new("place-list", &[("here/x", ""), ("one/x", ""), ("two/cobol.dir", "NOMF\n")]);
        let (here, list) = (f.0.join("here"), [f.0.join("one"), f.0.join("two")].map(|p| p.to_str().unwrap().to_string()).join(";"));
        let gather = |version: Option<&str>| Directives::gather_at(&Around { current: &here, cobdir: Some(Path::new(&list)), platform: None, version, cobopt: None, compiled: Compiled::NotTold, environment: &|_| None }, &[]);
        assert_eq!(gather(Some("VC-12.0")).unwrap().outside, Vec::<String>::new());
        for version in [None, Some("SX-5.0"), Some("NE-5.1")] {
            assert!(gather(version).unwrap_err().starts_with("not supported: COBDIR has several paths, "), "{version:?}");
        }
    }

    /// COBOPT has options, or the path of a file with options (COBOPT in cyaenv and 10.2.2.1.2 of cycobc, Server Express 4.0 SP2; system-reference-2-78 of COBOL for
    /// UNIX), whose example is `COBOPT=temp/options`. It counts on UNIX alone.
    #[test]
    fn cobopt_names_a_file_cyaenv() {
        let f = Folder::new("cobopt-file", &[("here/temp/options", "set COBCPY=/a\n-C ANS85\n-C \"USE(mine)\"\n"), ("here/mine.dir", "OSVS\n"), ("system/etc/cobopt", "-C NOMF\n")]);
        let at = |platform: Option<Platform>, cobopt: &str| at_version(&f, Some("SX-5.0"), platform, Some(cobopt), &["IBMCOMP"]).map(|d| d.outside);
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

    /// What is around the compiler in the tests of `directives.mf`: the folder `top/here`, no COBDIR, and these variables.
    struct Here<'a> {
        version: Option<&'a str>,
        platform: Option<Platform>,
        variables: &'a [(&'a str, &'a str)],
        cobopt: Option<&'a str>,
    }

    const LATEST: Here = Here { version: None, platform: None, variables: &[], cobopt: None };

    impl Here<'_> {
        fn gather(&self, f: &Folder, source: &str, given: &[&str]) -> Result<Vec<String>, String> {
            let source = f.0.join(source);
            self.gather_of(f, Compiled::Source(&source), given)
        }

        fn gather_of(&self, f: &Folder, compiled: Compiled, given: &[&str]) -> Result<Vec<String>, String> {
            let current = f.0.join("top").join("here");
            std::fs::create_dir_all(&current).unwrap();
            let environment = |name: &str| self.variables.iter().find(|(n, _)| *n == name).map(|(_, value)| value.to_string());
            let around = Around { current: &current, cobdir: None, platform: self.platform, version: self.version, cobopt: self.cobopt, compiled, environment: &environment };
            Directives::gather_at(&around, &lines(given)).map(|d| d.outside)
        }
    }

    /// A refusal of `directives.mf`: why, and the remedy which always helps.
    fn is_refused(result: Result<Vec<String>, String>, why: &str) {
        let error = result.unwrap_err();
        assert!(error.starts_with("not supported: ") && error.contains(why), "{why}: {error}");
        assert!(error.ends_with("or give the directives with --directives, or as `directives` in cobaltite.toml, and set the environment variable MFCROW_DISABLE to Y"), "{error}");
    }

    /// The order: cobol.dir, directives.mf, the options of `cob`, the command line (yrq1743705125260 of 9.0, kdj1743377586382 of 10.0,
    /// iqb1742952353169 of 11.0 and 12.0), from 9.0 on (GUID-F4E050FE of 9.0, ocv1760453527613 of 10.0, abv1742951388503 of 11.0,
    /// yqb1776857029111 of 12.0). "If NOCOBOLDIR is set anywhere, the
    /// directives in this file are not processed".
    #[test]
    fn order_of_directives_mf_yrq1743705125260_kdj1743377586382_iqb1742952353169() {
        let at = |common: &str, version: Option<&str>, cobopt: &str| {
            let f = Folder::new("common-order", &[("top/here/cobol.dir", "NOMF\n"), ("top/here/directives.mf", common)]);
            Here { version, platform: Some(Platform::Unix), cobopt: Some(cobopt), ..LATEST }.gather(&f, "top/here/a.cbl", &["NOTRUNC"]).unwrap()
        };
        let text = "@root\n# Of all\n[*.cbl]\nOSVS\n";
        for version in [None, Some("VC-9.0"), Some("VC-10.0"), Some("VC-11.0"), Some("VC-12.0"), Some("LEVEL-22"), Some("LEVEL-24")] {
            assert_eq!(at(text, version, "-C ANS85"), ["NOMF", "OSVS", "ANS85", "NOTRUNC"], "{version:?}");
        }
        for version in ["VC-8.0", "VC-7.0", "VC-2.3-U2", "SX-5.0"] {
            assert_eq!(at(text, Some(version), "-C ANS85"), ["NOMF", "ANS85", "NOTRUNC"], "{version}");
        }
        assert_eq!(at("@root\n[*.cbl]\nNOCOBOLDIR\nOSVS\n", None, "-v"), ["NOCOBOLDIR", "OSVS", "NOTRUNC"]);
        assert_eq!(at(text, None, "-C NOCOBOLDIR"), ["OSVS", "NOCOBOLDIR", "NOTRUNC"]);
        // The last one counts.
        assert_eq!(at("@root\n[*.cbl]\nNOCOBOLDIR\n", None, "-C COBOLDIR"), ["NOMF", "NOCOBOLDIR", "COBOLDIR", "NOTRUNC"]);
    }

    /// The folders: from the current one up to that marked `@root`, whose directives come first (syf1742953090009 of 12.0, acq1743705956004 and
    /// GUID-10EA0775 of 9.0, eab1743378350130 of 10.0). A file which `USE` names there is read as in the other places (HHBUCHCOMP0A).
    #[test]
    fn folders_of_directives_mf_syf1742953090009_guid_10ea0775() {
        let f = Folder::new(
            "common-folders",
            &[
                ("directives.mf", "[*.cbl]\nMF\"1\"\n"),
                ("top/directives.mf", "@root\n[*.cbl]\nTRUNC\nNOLIST\n[*.{mfs,MFS}]\nIBMCOMP\n"),
                ("top/here/directives.mf", "[*.cbl]\nNOTRUNC\n[b.cbl]\nUSE\"mine\"\n[b.CBL]\nANS85\n"),
                ("top/here/mine.dir", "OSVS\n"),
            ],
        );
        assert_eq!(LATEST.gather(&f, "top/here/a.cbl", &[]).unwrap(), ["TRUNC", "NOLIST", "NOTRUNC"]);
        assert_eq!(LATEST.gather(&f, "top/here/b.cbl", &[]).unwrap(), ["TRUNC", "NOLIST", "NOTRUNC", "OSVS"]);
        assert_eq!(LATEST.gather(&f, "top/here/deep/b.cbl", &[]).unwrap(), ["TRUNC", "NOLIST", "NOTRUNC", "OSVS"]);
        // The letters have their case on every platform (chw1776857187575).
        assert_eq!(LATEST.gather(&f, "top/here/b.CBL", &[]).unwrap(), ["ANS85"]);
        assert_eq!(LATEST.gather(&f, "top/here/a.cob", &[]).unwrap(), Vec::<String>::new());
        // Nothing is compiled, or it is not told what.
        assert_eq!(LATEST.gather_of(&f, Compiled::Nothing, &[]).unwrap(), Vec::<String>::new());
        is_refused(LATEST.gather_of(&f, Compiled::NotTold, &[]), "no source is told: name the source");
        assert!(has_common_directives_around(&f.0.join("top").join("here"), None) && has_common_directives_around(&f.0, None));
        // Neither a directive nor a root: nothing to refuse.
        let f = Folder::new("common-none", &[("top/here/directives.mf", "# NOLIST\n[*.cbl]\n")]);
        assert_eq!(LATEST.gather(&f, "top/here/a.cbl", &["OSVS"]).unwrap(), ["OSVS"]);
        assert_eq!(LATEST.gather_of(&f, Compiled::NotTold, &[]).unwrap(), Vec::<String>::new());
    }

    /// MFCROW_DISABLE turns it off: Y in 9.0 (GUID-18794181) and 12.0 (omy1763463770907), true in 12.0 (yqb1776857029111); also where cobopt sets it
    /// (10.2.2.1.2 of cycobc, Server Express 4.0 SP2).
    #[test]
    fn mfcrow_disable_guid_18794181_omy1763463770907_yqb1776857029111() {
        let f = Folder::new("common-off", &[("top/here/directives.mf", "@root\n[*.cbl]\nOSVS\n")]);
        for (value, is_off) in [("Y", true), ("y", true), ("true", true), ("", false), ("N", false), ("false", false)] {
            let found = Here { variables: &[("MFCROW_DISABLE", value)], ..LATEST }.gather(&f, "top/here/a.cbl", &[]).unwrap();
            assert_eq!(found.is_empty(), is_off, "{value}");
        }
        let unix = Here { platform: Some(Platform::Unix), ..LATEST };
        assert_eq!(Here { cobopt: Some("set MFCROW_DISABLE=Y"), ..unix }.gather(&f, "top/here/a.cbl", &[]).unwrap(), Vec::<String>::new());
        let error = Here { platform: Some(Platform::Unix), cobopt: Some("set MFCROW_DISABLE=$OFF"), ..LATEST }.gather(&f, "top/here/a.cbl", &[]).unwrap_err();
        assert!(error.contains("the line `set MFCROW_DISABLE=$OFF`, but its value has a $ or quotes") && error.contains("set MFCROW_DISABLE in the environment"), "{error}");
        // Where the file gives the source nothing, or is not there, that stops nothing.
        for text in ["@root\n[*.psb]\nOSVS\n", ""] {
            let f = Folder::new("common-off", &[("top/here/directives.mf", text)]);
            assert_eq!(Here { cobopt: Some("set MFCROW_DISABLE=$OFF"), ..unix }.gather(&f, "top/here/a.cbl", &["OSVS"]).unwrap(), ["OSVS"]);
        }
    }

    /// The variables of the page (chw1776857187575 of 12.0, edi1742953089859 of 11.0, cdq1761133693009 of 10.0): folders end with a separator.
    #[test]
    fn variables_of_directives_mf_chw1776857187575_edi1742953089859_cdq1761133693009() {
        let one = |directive: &str, here: &Here| {
            let f = Folder::new("common-variables", &[("top/directives.mf", "@root\n"), ("top/here/directives.mf", &format!("[*.cbl]\n{directive}\n"))]);
            let found = here.gather(&f, "top/here/src/a.b.cbl", &[]);
            let folder = |parts: &[&str]| parts.iter().fold(f.0.clone(), |all, p| all.join(p)).display().to_string() + std::path::MAIN_SEPARATOR_STR;
            (found, folder(&["top"]), folder(&["top", "here"]), folder(&["top", "here", "src"]))
        };
        let (unix, windows) = (Here { platform: Some(Platform::Unix), ..LATEST }, Here { platform: Some(Platform::Windows), ..LATEST });
        let (found, root, ..) = one("COPYPATH(${root.dir}cpy)", &LATEST);
        assert_eq!(found.unwrap(), [format!("COPYPATH({root}cpy)")]);
        let (found, _, here, _) = one("COPYPATH(${directives.dir}cpy)", &LATEST);
        assert_eq!(found.unwrap(), [format!("COPYPATH({here}cpy)")]);
        let (found, _, _, src) = one("COPYPATH(${source.dir}cpy)", &LATEST);
        assert_eq!(found.unwrap(), [format!("COPYPATH({src}cpy)")]);
        let (found, _, _, src) = one("LIST(${source.path}.lst)", &LATEST);
        assert_eq!(found.unwrap(), [format!("LIST({src}a.b.cbl.lst)")]);
        assert_eq!(one("LIST(${source.basename}+${source.name}+${source.ext})", &LATEST).0.unwrap(), ["LIST(a.b.cbl+a.b+.cbl)"]);
        assert_eq!(one("COPYPATH(a${os.ps}b${os.ds}c)", &unix).0.unwrap(), ["COPYPATH(a:b/c)"]);
        assert_eq!(one("COPYPATH(a${os.ps}b${os.ds}c)", &windows).0.unwrap(), ["COPYPATH(a;b\\c)"]);
        let set = Here { variables: &[("LIB", "/lib")], ..unix };
        assert_eq!(one("COPYPATH(${env.LIB}/cpy)", &set).0.unwrap(), ["COPYPATH(/lib/cpy)"]);
        assert_eq!(one("COPYPATH(${env.LIB}/cpy)", &Here { cobopt: Some("set LIB=/own"), ..set }).0.unwrap(), ["COPYPATH(/own/cpy)"]);

        is_refused(one("COPYPATH(${env.LIB}/cpy)", &LATEST).0, "${env.LIB} names an environment variable which is not set, and no page tells what it is then (chw1776857187575 of Visual COBOL 12.0): set LIB, ");
        is_refused(one("COPYPATH(${env.LIB}/cpy)", &Here { platform: Some(Platform::Unix), cobopt: Some("set LIB=$HOME"), ..LATEST }).0, "set LIB in the environment, ");
        is_refused(one("COPYPATH(${home}cpy)", &LATEST).0, "${home} is none of the variables of the page (chw1776857187575 of Visual COBOL 12.0): write its value, ");
        is_refused(one("COPYPATH(${root.dir)", &LATEST).0, "a ${ without }");
        is_refused(one("COPYPATH(a${os.ps}b)", &LATEST).0, Platform::HOW_TO_SET);
        is_refused(one("COPYPATH(${env.LIB})", &Here { variables: &[("LIB", "a)b")], ..LATEST }).0, "has a character which would end or part the parameter");
    }

    /// `directives.CONFIG.mf` beside it, by MFCROW_CONFIG: applied back to front, so that the first name counts most (pby1745568686328 of 11.0 and
    /// 12.0; its example has debug and 64). 9.0 and 10.0 have no such page.
    #[test]
    fn configurations_pby1745568686328() {
        let files = [
            ("top/directives.mf", "@root\n[*.cbl]\nNOLIST\n"),
            ("top/directives.64.mf", "[*.cbl]\nP64\n"),
            ("top/directives.debug.mf", "[*.cbl]\nconstant DEBUG (1)\n[*.cob]\nANIM\n"),
        ];
        let f = Folder::new("common-configurations", &files);
        let at = |version: Option<&str>, value: &str| Here { version, variables: &[("MFCROW_CONFIG", value)], ..LATEST }.gather(&f, "top/here/a.cbl", &[]);
        for version in [None, Some("VC-11.0"), Some("VC-12.0")] {
            assert_eq!(at(version, "debug,64").unwrap(), ["NOLIST", "P64", "constant DEBUG (1)"], "{version:?}");
            assert_eq!(at(version, "64,debug").unwrap(), ["NOLIST", "constant DEBUG (1)", "P64"]);
            assert_eq!(at(version, "debug").unwrap(), ["NOLIST", "constant DEBUG (1)"]);
            // One which is not there, and none.
            assert_eq!(at(version, "release").unwrap(), ["NOLIST"]);
            assert_eq!(at(version, "").unwrap(), ["NOLIST"]);
            is_refused(at(version, "debug, 64"), "MFCROW_CONFIG has the name ` 64`");
        }
        for version in ["VC-9.0", "VC-10.0"] {
            is_refused(at(Some(version), "debug,64"), "the pages of 9.0 and 10.0 do not have such files, which came with 11.0");
            assert_eq!(at(Some(version), "release").unwrap(), ["NOLIST"], "{version}");
        }
        // In another folder than the last directives.mf, and without one beside it.
        let debug = Here { variables: &[("MFCROW_CONFIG", "debug")], ..LATEST };
        let below = ("top/here/directives.mf", "[*.cbl]\nOSVS\n");
        let f = Folder::new("common-configurations-above", &[files[0], files[2], below]);
        is_refused(debug.gather(&f, "top/here/a.cbl", &[]), "put the files of the configuration in the folder of the last directives.mf");
        let own = ("top/here/directives.debug.mf", files[2].1);
        let f = Folder::new("common-configurations-below", &[files[0], own, below]);
        assert_eq!(debug.gather(&f, "top/here/a.cbl", &[]).unwrap(), ["NOLIST", "OSVS", "constant DEBUG (1)"]);
        let f = Folder::new("common-configurations-alone", &[files[0], own]);
        is_refused(debug.gather(&f, "top/here/a.cbl", &[]), "put a directives.mf there, which can be empty");
        let f = Folder::new("common-configurations-empty", &[files[0], own, (below.0, "")]);
        assert_eq!(debug.gather(&f, "top/here/a.cbl", &[]).unwrap(), ["NOLIST", "constant DEBUG (1)"]);
        let f = Folder::new("common-configurations-root", &[files[0], ("top/directives.debug.mf", "@root\n[*.cbl]\nOSVS\n")]);
        is_refused(debug.gather(&f, "top/here/a.cbl", &[]), "the attribute @root in the file of a configuration");
        // A name which is none stops nothing where no directive counts.
        let f = Folder::new("common-configurations-none", &[("top/here/directives.mf", "@root\n[*.psb]\nNOLIST\n")]);
        assert_eq!(Here { variables: &[("MFCROW_CONFIG", "debug, 64")], ..LATEST }.gather(&f, "top/here/a.cbl", &[]).unwrap(), Vec::<String>::new());
    }

    /// MFCROW_CONFIG by a line `set` of cobopt (10.2.2.1.2 of cycobc, Server Express 4.0 SP2; pby1745568686328 of Visual COBOL 12.0): its value counts, also
    /// for whether a file is around; one which is not told is refused where a file of a configuration is there.
    #[test]
    fn configuration_by_cobopt_cycobc_pby1745568686328() {
        let common = ("top/here/directives.mf", "@root\n[*.cbl]\nNOLIST\n");
        let f = Folder::new("common-configuration-set", &[common, ("top/here/directives.debug.mf", "[*.cbl]\nOSVS\n")]);
        let unix = |cobopt: &'static str| Here { platform: Some(Platform::Unix), cobopt: Some(cobopt), ..LATEST };
        assert_eq!(unix("set MFCROW_CONFIG=debug").gather(&f, "top/here/a.cbl", &[]).unwrap(), ["NOLIST", "OSVS"]);
        is_refused(unix("set MFCROW_CONFIG=$MINE").gather(&f, "top/here/a.cbl", &[]), "the line `set MFCROW_CONFIG=$MINE`, but its value has a $ or quotes");
        // 10.0 has no configurations.
        assert_eq!(Here { version: Some("VC-10.0"), ..unix("set MFCROW_CONFIG=$MINE") }.gather(&f, "top/here/a.cbl", &[]).unwrap(), ["NOLIST"]);
        let f = Folder::new("common-configuration-alone", &[common]);
        assert_eq!(unix("set MFCROW_CONFIG=$MINE").gather(&f, "top/here/a.cbl", &[]).unwrap(), ["NOLIST"]);

        let f = Folder::new("common-configuration-around", &[("here/x", ""), ("here/directives.debug.mf", "[*.cbl]\nOSVS\n")]);
        let current = f.0.join("here");
        assert!(!has_common_directives_around(&current, None));
        let found = Directives { set: vec![("MFCROW_CONFIG".to_string(), Ok("debug".to_string()))], ..Directives::default() };
        assert!(has_common_directives_around(&current, Some(&found)));
    }

    /// Comments: from 10.0 on "any text after the #" (cdq1761133693009; chw1776857187575 of 12.0); the page of 9.0 has them at the start of a line alone
    /// (tqm1743705955857).
    #[test]
    fn comments_of_directives_mf_tqm1743705955857_cdq1761133693009_chw1776857187575() {
        let at = |text: &str, version: &str| {
            let f = Folder::new("common-comments", &[("top/here/directives.mf", text)]);
            Here { version: Some(version), ..LATEST }.gather(&f, "top/here/a.cbl", &[])
        };
        for text in ["@root\n[*.cbl] # COBOL\nOSVS\n", "@root\n[*.cbl]\nOSVS # old\n", "@root # top\n[*.cbl]\nOSVS\n"] {
            assert_eq!(at(text, "VC-10.0").unwrap(), ["OSVS"]);
            assert_eq!(at(text, "VC-12.0").unwrap(), ["OSVS"]);
            is_refused(at(text, "VC-9.0"), "(tqm1743705955857 of Visual COBOL 9.0): put the comment on a line of its own, ");
        }
        assert_eq!(at("# top\n@root\n[*.cbl]\n  # old\nOSVS\n", "VC-9.0").unwrap(), ["OSVS"]);
        is_refused(at("@root\n[*.cbl]\nCONSTANT A \"#1\"\n", "VC-12.0"), "a # in quotes");
    }

    /// What the pages leave open (chw1776857187575, syf1742953090009, quc1743088039063 of 12.0) is refused where it counts for the source, with what to
    /// write instead, and that is taken; where it does not count, all goes on.
    #[test]
    fn open_points_of_directives_mf_chw1776857187575_syf1742953090009_quc1743088039063() {
        let at = |name: &str, text: &str| {
            let f = Folder::new("common-open", &[("top/here/directives.mf", text)]);
            LATEST.gather(&f, name, &[])
        };
        let cbl = "top/here/a.cbl";
        for (text, why, instead) in [
            ("[*.cbl]\nOSVS\n", "write @root as the first line of the uppermost directives.mf which counts", "@root\n[*.cbl]\nOSVS\n"),
            ("[*.cbl]\nOSVS\n@root\n", "@root is after a block", "@root\n[*.cbl]\nOSVS\n"),
            ("@root\nOSVS\n", "OSVS is before the first pattern", "@root\n[*.cbl]\nOSVS\n"),
            ("@root\n@other\n[*.cbl]\nOSVS\n", "the attribute @other, of which no page tells", "@root\n[*.cbl]\nOSVS\n"),
            ("@root\n[*.cbl]\nNOTRUNC OSVS\n[*.cbl]\nOSVS\n", "NOTRUNC OSVS has several directives", "@root\n[*.cbl]\nOSVS\n"),
            ("@root\n[*]\nOSVS\n", "has no extension", "@root\n[*.cbl]\nOSVS\n"),
            ("@root\n[*.cbl\nOSVS\n", "is no pattern in square brackets", "@root\n[*.cbl]\nOSVS\n"),
            ("@root\n[*.{cbl}]\nOSVS\n", "has only one name in braces", "@root\n[*.{cbl,cob}]\nOSVS\n"),
            ("@root\n[a{1..3}.cbl]\nOSVS\n", "has a range of numbers in braces", "@root\n[a{,1,2,3}.cbl]\nOSVS\n"),
            ("@root\n[.\\*.cbl]\nOSVS\n", "write / between folders", "@root\n[/*.cbl]\nOSVS\n"),
            ("@root\n[[].cbl]\nOSVS\n", "has square brackets with nothing in them", "@root\n[[abc].cbl]\nOSVS\n"),
            ("@root\n[[a.cbl]\nOSVS\n", "has a [ without ]", "@root\n[[a].cbl]\nOSVS\n"),
            ("@root\n[*.{cbl]\nOSVS\n", "has a { without }", "@root\n[*.{cbl,cob}]\nOSVS\n"),
            ("@root\n[${source.name}.cbl]\nOSVS\n", "has a variable, and the page has these in directives", "@root\n[a.cbl]\nOSVS\n"),
            ("@root\n[{a,b}{,b}{,b}{,b}{,b}{,b}{,b}{,b}{,b}{,b}{,b}.cbl]\nOSVS\n", "has too many names in braces", "@root\n[{a,b}{,b}{,b}{,b}{,b}{,b}{,b}{,b}{,b}{,b}.cbl]\nOSVS\n"),
            ("@root\n[**/a.cbl]\nOSVS\n", "write a pattern without **/ too", "@root\n[a.cbl]\nOSVS\n"),
            ("@ROOT\n[*.cbl]\nOSVS\n", "the attribute @ROOT, of which no page tells", "@root\n[*.cbl]\nOSVS\n"),
        ] {
            is_refused(at(cbl, text), why);
            assert_eq!(at(cbl, instead).unwrap(), ["OSVS"], "{instead}");
        }
        // The - in square brackets, where its two readings differ for the source.
        is_refused(at("top/here/b.cbl", "@root\n[[a-c].cbl]\nOSVS\n"), "has a - in square brackets");
        assert_eq!(at("top/here/b.cbl", "@root\n[[abc].cbl]\nOSVS\n").unwrap(), ["OSVS"]);
        assert_eq!(at(cbl, "@root\n[[a-c].cbl]\nOSVS\n").unwrap(), ["OSVS"]);
        // Nothing depends on it.
        for text in [
            "@root\n[*.cob]\nNOTRUNC OSVS\n",
            "@root\n[.\\*.cob]\nOSVS\n",
            "@root\n[*]\n",
            "@root\n@other\n[*.psb]\nNOLIST\n",
            "@other\n",
            "@ROOT\n[*.psb]\nNOLIST\n",
            "[*.psb]\nNOLIST\n@root\n",
        ] {
            assert_eq!(at(cbl, text).unwrap(), Vec::<String>::new(), "{text}");
        }
        // An attribute after the directive, and in a file of another folder than the directive.
        is_refused(at(cbl, "@root\n[*.cbl]\nOSVS\n@other\n"), "line 4: the attribute @other");
        let f = Folder::new("common-open", &[("top/directives.mf", "@root\n[*.cbl]\nOSVS\n"), ("top/here/directives.mf", "@other\n")]);
        is_refused(LATEST.gather(&f, cbl, &[]), "line 1: the attribute @other");
        // An @root after a block, with a directive above it which counts if it is none.
        let f = Folder::new("common-open", &[("top/directives.mf", "@root\n[*.cbl]\nOSVS\n"), ("top/here/directives.mf", "[*.psb]\nNOLIST\n@root\n")]);
        is_refused(LATEST.gather(&f, cbl, &[]), "@root is after a block");
        // A source which is not below the folder of the file.
        is_refused(at("top/other/a.cbl", "@root\n[*.cbl]\nOSVS\n"), "start Cobaltite in the folder of the source or above it");
        assert_eq!(at("top/other/a.cbl", "@root\n[*.cob]\nOSVS\n").unwrap(), Vec::<String>::new());
        let f = Folder::new("common-open", &[("top/directives.mf", "@root\n[other/*.cbl]\nOSVS\n"), ("top/other/a.cbl", "")]);
        assert_eq!(LATEST.gather(&f, "top/other/a.cbl", &[]).unwrap(), ["OSVS"]);
        // The folder by another way.
        std::fs::create_dir_all(f.0.join("top").join("here")).unwrap();
        assert_eq!(LATEST.gather(&f, "top/here/../other/a.cbl", &[]).unwrap(), ["OSVS"]);
    }

    /// `set COBCPY=...` in cobopt and COBOPT sets the variable for the compiler on UNIX (10.2.2.1.1 and 10.2.2.1.2 of cycobc, Server Express 4.0 SP2;
    /// system-reference-1-39 and system-reference-2-78 of COBOL for UNIX), and the last line counts. Other variables change nothing which is read here.
    #[test]
    fn set_lines_of_cobopt_cycobc_system_reference_1_39_system_reference_2_78() {
        let at = |own: &str, cobopt: Option<&str>, platform: Platform| {
            let f = Folder::new("set-lines", &[("here/mine.dir", "OSVS\n"), ("system/etc/cobopt", own)]);
            let found = at_version(&f, Some("SX-5.0"), Some(platform), cobopt, &[]);
            (found, f.0.join("here"), f.0.join("system"))
        };
        let (found, here, _) = at("set COBCPY=/a:rel:\n-C NOMF\n", None, Platform::Unix);
        let found = found.unwrap();
        assert_eq!((found.outside, found.cobcpy), (vec!["NOMF".to_string()], Some(vec![here.join("/a"), here.join("rel"), PathBuf::new()])));
        assert_eq!(at("set COBCPY=/a\n", Some("set COBCPY=/b"), Platform::Unix).0.unwrap().cobcpy, Some(vec![here.join("/b")]));
        assert_eq!(at("set COBCPY=/a\nset COBCPY=\n", None, Platform::Unix).0.unwrap().cobcpy, Some(Vec::new()));
        assert_eq!(at("set COBCPY=/a\n", Some("set COBCPY=/b"), Platform::Windows).0.unwrap().cobcpy, None);
        for own in ["", "-C NOMF\n", "set COBPATH=$HOME/lib\nset LANG=ja_JP.sjis\n", "settle COBCPY=/a\n"] {
            assert_eq!(at(own, None, Platform::Unix).0.unwrap().cobcpy, None, "{own}");
        }
        // What the shell would do, no page tells.
        for (line, why) in [
            ("set COBCPY=$HOME/cpy", "its value has a $ or quotes"),
            ("set COBCPY=\"/a\"", "its value has a $ or quotes"),
            ("set COBCPY=/a -C NOMF", "its value has a space"),
            ("set COBCPY=/a LANG=C", "its value has a space"),
            ("set COBCPY /a", "it has no ="),
            ("set only COBCPY=/a", "it has something between set and the name"),
            // SET environment-variable=value... (system-reference-2-78).
            ("set LANG=C COBCPY=/a", "it sets another variable before this one"),
        ] {
            for (own, cobopt) in [(line, None), ("", Some(line))] {
                // Told where COBCPY is looked in (`copy_later` of cobaltite-grammars).
                let found = at(own, cobopt, Platform::Unix).0.unwrap();
                assert_eq!((found.cobcpy, found.cobcpy_from), (None, None));
                let error = found.cobcpy_untold.unwrap();
                assert!(error.starts_with("not supported: ") && error.contains(&format!("the line `{line}`, but {why}")) && error.contains("give the folders with --cobcpy, or as `cobcpy` in [copybooks]"), "{error}");
                // Double quotes in the shell help COBOPT alone (10.2.2.1.2 of cycobc).
                assert_eq!(error.contains("with double quotes around the text of COBOPT, not single ones, the shell puts in the values of $COBDIR and $HOME"), line.contains('$') && cobopt.is_some(), "{error}");
                let on_windows = at(own, cobopt, Platform::Windows).0.unwrap();
                assert_eq!((on_windows.cobcpy, on_windows.cobcpy_untold), (None, None));
            }
            // The last line counts, in both ways.
            for (own, cobopt) in [(format!("{line}\nset COBCPY=/b\n"), None), (line.to_string(), Some("set COBCPY=/b"))] {
                let found = at(&own, cobopt, Platform::Unix).0.unwrap();
                assert_eq!((found.cobcpy, found.cobcpy_untold), (Some(vec![here.join("/b")]), None), "{own}");
            }
            let found = at("set COBCPY=/b\n", Some(line), Platform::Unix).0.unwrap();
            assert!(found.cobcpy.is_none() && found.cobcpy_from.is_none() && found.cobcpy_untold.is_some(), "{line}");
        }
        assert_eq!(at("set LANG=C COBPATH=/a\n", None, Platform::Unix).0.unwrap().cobcpy, None);
        // The files are read by then.
        for (line, instead) in [
            ("set COBDIR=/other", ": set COBDIR to this value in the environment too, or take the line out"),
            ("set COBOPT=-v", ": set COBOPT to this value in the environment too, or take the line out"),
            // The same in the environment would not help, as it is not told what `cob` makes of them.
            ("set COBDIR=$HOME", ": take the line out, and set COBDIR in the environment alone"),
            ("set COBDIR='/other'", ": take the line out, and set COBDIR in the environment alone"),
            ("set COBOPT=-C ANS85", ": take the line out, and set COBOPT in the environment alone"),
        ] {
            let error = at(line, None, Platform::Unix).0.unwrap_err();
            assert!(error.starts_with("not supported: ") && error.contains(&format!("the line `{line}`, and no page tells whether cob")) && error.ends_with(instead), "{error}");
        }
        let (_, _, system) = at("", None, Platform::Unix);
        for end in ["", "/"] {
            assert!(at(&format!("set COBDIR={}{end}\n", system.display()), None, Platform::Unix).0.is_ok(), "{end}");
        }
        // The name of a file of directives (HHBUCHCOMP0A).
        assert_eq!(at("set MINE=mine.dir\n-C 'USE\"$MINE\"'\n", None, Platform::Unix).0.unwrap().outside, ["OSVS"]);
        let error = at("set MINE=$HOME/mine.dir\n-C 'USE\"$MINE\"'\n", None, Platform::Unix).0.unwrap_err();
        assert!(error.contains("the line `set MINE=$HOME/mine.dir`, but") && error.ends_with("write the value itself"), "{error}");
    }

    /// A cobopt of which it is not told whether it counts, with nothing but variables which are read only where a directive names them: refused where one
    /// does (HHBUCHCOMP0A for USE"$MINE"), and passed over otherwise. A line of COBOPT, which counts in any case, comes after it (cycobc, 10.2.2.1.2).
    #[test]
    fn set_lines_of_a_cobopt_which_may_count_hhbuchcomp0a() {
        let files = [("here/mine.dir", "OSVS\n"), ("one/x", ""), ("two/etc/cobopt", "set MINE=mine.dir\n"), ("system/cobopt", "set MINE=mine.dir\n")];
        let f = Folder::new("set-untold", &files);
        let list = PathBuf::from([f.0.join("one"), f.0.join("two")].map(|p| p.to_str().unwrap().to_string()).join(";"));
        let here = f.0.join("here");
        let gather = |cobdir: &Path, platform: Option<Platform>, cobopt: Option<&str>, given: &[&str]| {
            Directives::gather_at(&Around { current: &here, cobdir: Some(cobdir), platform, version: None, cobopt, compiled: Compiled::NotTold, environment: &|_| None }, &lines(given)).map(|d| d.outside)
        };
        let system = f.0.join("system");
        for (cobdir, why) in [(&list, "COBDIR has several paths, and no page tells whether cobopt is looked for in each of them"), (&system, "no version of Micro Focus is set")] {
            for platform in [None, Some(Platform::Unix)] {
                assert_eq!(gather(cobdir, platform, None, &["TRUNC"]).unwrap(), ["TRUNC"]);
                let error = gather(cobdir, platform, None, &["USE\"$MINE\""]).unwrap_err();
                assert!(error.starts_with("not supported: the file of directives $MINE is named by a variable: ") && error.contains(&format!("has the line `set MINE=mine.dir`, but {why}")), "{error}");
            }
            assert_eq!(gather(cobdir, Some(Platform::Unix), Some("set MINE=mine.dir"), &["USE\"$MINE\""]).unwrap(), ["OSVS"]);
            // Not read on Windows, where the variable is not set.
            assert_eq!(gather(cobdir, Some(Platform::Windows), None, &["USE\"$MINE\""]).unwrap_err(), "the file of directives $MINE is not there");
        }
    }

    /// COBCPY of cobopt or COBOPT wins over the one given, as `cob` sets the variable (10.2.2.1.2 of cycobc, Server Express 4.0 SP2; system-reference-1-39 of
    /// COBOL for UNIX), and that is told with the file and its line; not where both have the same folders.
    #[test]
    fn cobcpy_of_cobopt_instead_of_the_one_given_cycobc_system_reference_1_39() {
        let f = Folder::new("cobcpy-instead", &[("here/x", ""), ("system/etc/cobopt", "-v\nset COBCPY=/a:rel:\n")]);
        let d = at_version(&f, Some("SX-5.0"), Some(Platform::Unix), None, &[]).unwrap();
        let told = |given: &[&str]| d.cobcpy_instead(&given.iter().map(PathBuf::from).collect::<Vec<_>>(), "--cobcpy");
        let text = told(&["/b"]).unwrap();
        let file = f.0.join("system").join("etc").join("cobopt");
        assert!(text.starts_with(&format!("{} has the line `set COBCPY=/a:rel:`, so the folders of COBCPY are ", file.display())), "{text}");
        assert!(text.contains("not those of --cobcpy, ") && text.contains("(10.2.2.1.2 of cycobc, Server Express 4.0 SP2)"), "{text}");
        assert_eq!(told(&[]), None);
        assert_eq!(told(&["/a", "rel", ""]), None);
        assert_eq!(told(&["/a", f.0.join("here").join("rel").to_str().unwrap(), f.0.join("here").to_str().unwrap()]), None);
        assert!(told(&["rel", "/a", ""]).is_some());
        let of_variable = at_version(&f, Some("SX-5.0"), Some(Platform::Unix), Some("set COBCPY="), &[]).unwrap();
        let text = of_variable.cobcpy_instead(&[PathBuf::from("/b")], "--cobcpy").unwrap();
        assert!(text.starts_with("the environment variable COBOPT has the line `set COBCPY=`, so the folders of COBCPY are none, not those of --cobcpy, "), "{text}");
        assert_eq!(at_version(&f, Some("SX-5.0"), Some(Platform::Windows), None, &[]).unwrap().cobcpy_instead(&[PathBuf::from("/b")], "--cobcpy"), None);
    }

    /// Semicolons part the folders at every version (HRCDRHCDIRCQ; mqm1743705986778_1 of 9.0), colons on UNIX from 10.0 on (avm1743378378012_1 of 10.0;
    /// mtq1742953117195_1 of 11.0 and 12.0: "semicolons (Windows), or colons (UNIX)"). A colon elsewhere is refused, but not that of a drive or in quotes.
    #[test]
    fn parts_of_copypath_hrcdrhcdircq_mqm1743705986778_1_avm1743378378012_1_mtq1742953117195_1() {
        let (unix, windows) = (Some(Platform::Unix), Some(Platform::Windows));
        let platforms = [None, unix, windows];
        for version in [None, Some("VC-12.0"), Some("VC-11.0"), Some("VC-10.0"), Some("LEVEL-23"), Some("VC-9.0"), Some("VC-8.0"), Some("VC-2.3-U2")] {
            for platform in platforms {
                for (list, parts) in [
                    ("cpy", &["cpy"][..]),
                    ("cpy;/u/copy", &["cpy", "/u/copy"]),
                    ("C:\\cpy;D:/cpy", &["C:\\cpy", "D:/cpy"]),
                    ("'/u/my:copy';\"a;b\"", &["'/u/my:copy'", "\"a;b\""]),
                    ("a;;b", &["a", "", "b"]),
                    ("", &[""]),
                ] {
                    assert_eq!(copy_path_parts(list, version, platform), (parts.to_vec(), None), "{version:?} {platform:?} {list}");
                }
            }
            let has_colons = !matches!(version, Some("VC-9.0" | "VC-8.0" | "VC-2.3-U2"));
            for (list, parts) in [
                ("/a:/b;c", &["/a", "/b", "c"][..]),
                ("C:\\cpy: D:\\cpy", &["C:\\cpy", " D:\\cpy"]),
                ("a::b", &["a", "", "b"]),
                ("/a:", &["/a", ""]),
                ("./c:/u", &["./c", "/u"]),
            ] {
                if has_colons {
                    assert_eq!(copy_path_parts(list, version, unix), (parts.to_vec(), None), "{version:?} {list}");
                    assert!(copy_path_parts(list, version, None).1.unwrap().ends_with(Platform::HOW_TO_SET), "{version:?} {list}");
                } else {
                    assert_eq!(copy_path_parts(list, version, unix).1, Some(COPYPATH_COLON), "{version:?} {list}");
                    assert_eq!(copy_path_parts(list, version, None).1, Some(COPYPATH_COLON), "{version:?} {list}");
                }
                assert_eq!(copy_path_parts(list, version, windows).1, Some(COPYPATH_COLON), "{version:?} {list}");
            }
            // The current folder of a drive on Windows, two folders on UNIX.
            assert_eq!(copy_path_parts("C:cpy", version, windows), (vec!["C:cpy"], None));
            assert_eq!(copy_path_parts("C:cpy", version, unix), if has_colons { (vec!["C", "cpy"], None) } else { (vec!["C:cpy"], Some(COPYPATH_COLON)) });
        }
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
