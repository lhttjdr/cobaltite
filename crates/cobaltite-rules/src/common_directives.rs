//! `directives.mf`, the common directives of Micro Focus, which the compiler reads from 9.0 on after `cobol.dir`
//! (yqb1776857029111 of Visual COBOL 12.0, abv1742951388503 of 11.0, ocv1760453527613 of 10.0, GUID-F4E050FE of 9.0).
//!
//! - Where: in the current folder and the ones above it, up to the one marked `@root`. The directives of the root come first,
//!   those of the current folder last, and the last one counts (syf1742953090009 of 12.0; GUID-10EA0775 of 9.0).
//! - What: blocks `[pattern]`, each with a directive a line for the sources which the pattern matches, `#` for comments and
//!   `${...}` for paths and environment variables (chw1776857187575 of 12.0, cdq1761133693009 of 10.0, tqm1743705955857 of 9.0).
//! - The patterns are those of `.editorconfig`, whose style the pages tell to follow (GUID-73AE92B6 of the extension for Visual
//!   Studio Code), by its specification 0.17.2.
//! - `directives.CONFIG.mf` beside it counts if MFCROW_CONFIG names CONFIG, from 11.0 on (pby1745568686328 of 11.0 and 12.0).
//!
//! Where the pages leave open what counts, and a directive for the source depends on it, that is refused with what to write
//! instead. A file which gives the source no directive stops nothing.

use std::path::{Path, PathBuf};

use crate::directives::read;
use crate::options::settings;
use crate::Platform;

/// What the directives are looked for with.
pub(crate) struct Asked<'a> {
    /// The current folder of the compiler.
    pub current: &'a Path,
    /// The source which is compiled; where it is not told, a file with directives is refused.
    pub source: Option<&'a Path>,
    pub platform: Option<Platform>,
    /// Whether the version has `directives.CONFIG.mf`.
    pub has_configurations: bool,
    /// Whether a `#` after something else starts a comment: from 10.0 on; the page of 9.0 has it at the start of a line alone.
    pub has_comments_after: bool,
    /// The environment of the compiler.
    pub variable: Variable<'a>,
}

/// What an environment variable has; the error is why that is not told.
pub(crate) type Variable<'a> = &'a dyn Fn(&str) -> Result<Option<String>, String>;

/// The end of each message: what always helps.
const INSTEAD: &str = "or give the directives with --directives, or as `directives` in cobaltite.toml, and set the environment variable MFCROW_DISABLE to Y";

/// A file with common directives.
struct Common {
    path: PathBuf,
    text: String,
}

/// What is found on the way up, from the current folder.
struct Found {
    levels: Vec<Level>,
    /// The folder of the file which is marked `@root`.
    root: Option<PathBuf>,
    /// Why it is open which files count: refused where one of them gives a directive.
    open: Option<String>,
}

/// Whether a file is marked `@root`.
enum Root {
    No,
    Yes,
    /// Not told, with why.
    Open(String),
}

/// The files of a folder.
struct Level {
    folder: PathBuf,
    base: Option<Common>,
    /// Those of MFCROW_CONFIG, in the order in which they count.
    configured: Vec<Common>,
}

/// A line of such a file.
enum Line {
    Attribute(String),
    Pattern(String),
    Directive(String),
}

struct Numbered {
    number: usize,
    line: Line,
    /// Whether a comment came after it on the line.
    commented: bool,
    /// Whether that starts in quotes.
    in_quotes: bool,
}

/// Whether there is a file with common directives in the folder or above it, whatever the version. What was looked for is told
/// to [`cobaltite_core::inputs`].
pub(crate) fn is_around(current: &Path, configured: Option<String>) -> bool {
    let names: Vec<String> = std::iter::once("directives.mf".to_string()).chain(configurations(configured).into_iter().map(|c| file_of(c.trim()))).collect();
    absolute(current).ancestors().any(|f| names.iter().any(|n| cobaltite_core::inputs::is_file(&f.join(n))))
}

/// The common directives for the source, in the order in which they count, each a line as after `$SET`.
pub(crate) fn gather(asked: &Asked) -> Result<Vec<String>, String> {
    let Found { levels, root, mut open } = levels(asked)?;
    let source = asked.source.map(absolute);
    let mut out: Vec<String> = Vec::new();
    // A file of a configuration which gave a directive in a folder above.
    let mut above: Option<PathBuf> = None;
    for level in levels.iter().rev() {
        let of_configuration = level.configured.iter().map(|c| (c, true));
        let mut here: Option<PathBuf> = None;
        for (file, is_configured) in level.base.iter().map(|b| (b, false)).chain(of_configuration) {
            let (found, open_here) = Reading { asked, file, folder: &level.folder, root: root.as_deref(), source: source.as_deref(), is_configured }.directives()?;
            open = open.or(open_here);
            if found.is_empty() {
                continue;
            }
            if let Some(why) = open {
                return Err(why);
            }
            if root.is_none() {
                return Err(format!(
                    "not supported: {} gives directives for {}, but neither it nor one in a folder above is marked @root, and the pages tell only that the compiler goes up until it finds \
                     that one (syf1742953090009 of Visual COBOL 12.0, GUID-10EA0775 of 9.0): write @root as the first line of the uppermost directives.mf which counts, {INSTEAD}",
                    file.path.display(),
                    source.as_deref().unwrap_or(Path::new("")).display(),
                ));
            }
            if is_configured && level.base.is_none() {
                return Err(format!(
                    "not supported: {} gives directives, but there is no directives.mf in its folder, and the page has it side by side with one (pby1745568686328 of Visual COBOL 12.0): \
                     put a directives.mf there, which can be empty, {INSTEAD}",
                    file.path.display(),
                ));
            }
            if is_configured && !asked.has_configurations {
                return Err(format!(
                    "not supported: {} gives directives, and MFCROW_CONFIG names it, but the pages of 9.0 and 10.0 do not have such files, which came with 11.0 (pby1745568686328 of Visual \
                     COBOL 11.0): set the version, as MF:VC-11.0, or take the name out of MFCROW_CONFIG, {INSTEAD}",
                    file.path.display(),
                ));
            }
            if let Some(before) = &above {
                return Err(format!(
                    "not supported: {} and {}, in a folder below, both give directives, and no page tells whether those of a configuration come after the directives.mf of the folders below \
                     (pby1745568686328 of Visual COBOL 12.0 has one folder): put the files of the configuration in the folder of the last directives.mf, {INSTEAD}",
                    before.display(),
                    file.path.display(),
                ));
            }
            if is_configured {
                here = Some(file.path.clone());
            }
            out.extend(found);
        }
        above = above.or(here);
    }
    // One in a file which was read after those with the directives.
    match open {
        Some(why) if !out.is_empty() => Err(why),
        _ => Ok(out),
    }
}

/// The names in MFCROW_CONFIG, a list with commas; those which come first count last (pby1745568686328).
fn configurations(value: Option<String>) -> Vec<String> {
    let value = value.unwrap_or_default();
    if value.trim().is_empty() {
        return Vec::new();
    }
    value.split(',').map(str::to_string).collect()
}

fn file_of(configuration: &str) -> String {
    format!("directives.{configuration}.mf")
}

/// Without `..`, by which a folder below would count as one above: Windows takes it out by the name, UNIX by the disk.
fn absolute(path: &Path) -> PathBuf {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let has_parents = path.components().any(|c| c == std::path::Component::ParentDir);
    if has_parents {
        std::fs::canonicalize(&path).unwrap_or(path)
    } else {
        path
    }
}

/// The folders with files, from the current one up to the root, or to the top where none is marked.
fn levels(asked: &Asked) -> Result<Found, String> {
    let mut open: Option<String> = None;
    let (names, not_told) = match (asked.variable)("MFCROW_CONFIG") {
        Ok(value) => (configurations(value), None),
        Err(why) => (Vec::new(), Some(format!("not supported: {why}: write the value itself, or set MFCROW_CONFIG in the environment, {INSTEAD}")).filter(|_| asked.has_configurations)),
    };
    // "Configuration names can only consist of alpha-numeric ASCII characters and underscore".
    let is_name = |name: &str| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if let Some(name) = names.iter().find(|n| !is_name(n)).filter(|_| asked.has_configurations) {
        open = Some(format!(
            "not supported: MFCROW_CONFIG has the name `{name}`, and the name of a configuration has only the letters A to Z, digits and `_` (pby1745568686328 of Visual COBOL 12.0): \
             write the names with a comma between them and no space, as debug,64, {INSTEAD}"
        ));
    }
    let load = |path: PathBuf| -> Result<Option<Common>, String> {
        Ok(if cobaltite_core::inputs::is_file(&path) { Some(Common { text: read(&path)?, path }) } else { None })
    };
    let (mut levels, mut root) = (Vec::new(), None);
    for folder in absolute(asked.current).ancestors() {
        let base = load(folder.join("directives.mf"))?;
        let mut configured = Vec::new();
        // That of a name with a space beside it too, so that the name is told where the file gives a directive.
        for name in names.iter().rev().map(|n| n.trim()).filter(|n| is_name(n)) {
            configured.extend(load(folder.join(file_of(name)))?);
        }
        if let Some(why) = &not_told {
            // Which of them count is not told, so one which is there may.
            if has_configuration(folder) {
                return Err(why.clone());
            }
        }
        let mark = base.as_ref().map_or(Root::No, is_root);
        if base.is_some() || !configured.is_empty() {
            levels.push(Level { folder: folder.to_path_buf(), base, configured });
        }
        match mark {
            Root::Yes => {
                root = Some(folder.to_path_buf());
                break;
            }
            // Those above may count then.
            Root::Open(why) => open = open.or(Some(why)),
            Root::No => {}
        }
    }
    Ok(Found { levels, root, open })
}

/// Whether the folder has a file of any configuration.
fn has_configuration(folder: &Path) -> bool {
    cobaltite_core::inputs::folder(folder);
    let is_one = |name: &str| name.strip_prefix("directives.").and_then(|n| n.strip_suffix(".mf")).is_some_and(|n| !n.is_empty());
    std::fs::read_dir(folder).is_ok_and(|all| all.flatten().any(|e| e.file_name().to_str().is_some_and(is_one)))
}

/// Whether the file is marked `@root`. After a block that is open: `mfcrown lint` warns that it "should appear before any
/// block" (quc1743088039063 of 12.0), and no page tells whether it counts.
fn is_root(file: &Common) -> Root {
    let mut is_after_block = false;
    for l in lines(&file.text) {
        match &l.line {
            Line::Attribute(name) if name == "@root" && is_after_block => {
                return Root::Open(refused(
                    file,
                    l.number,
                    "@root is after a block, and mfcrown warns that it should appear before any block, without telling whether it counts (quc1743088039063 of Visual COBOL 12.0)",
                    "write it as the first line",
                ));
            }
            Line::Attribute(name) if name == "@root" => return Root::Yes,
            Line::Attribute(_) => {}
            Line::Pattern(_) | Line::Directive(_) => is_after_block = true,
        }
    }
    Root::No
}

fn refused(file: &Common, number: usize, why: &str, instead: &str) -> String {
    format!("not supported: {}, line {number}: {why}: {instead}, {INSTEAD}", file.path.display())
}

/// The lines which are not empty and not comments. "Any text after the # character will be ignored" (chw1776857187575).
fn lines(text: &str) -> Vec<Numbered> {
    let mut out = Vec::new();
    for (i, whole) in text.lines().enumerate() {
        let (text, commented) = match whole.split_once('#') {
            Some((before, _)) => (before.trim(), true),
            None => (whole.trim(), false),
        };
        if text.is_empty() {
            continue;
        }
        let mut quote = None;
        for c in text.chars().filter(|_| commented) {
            match quote {
                Some(q) if c == q => quote = None,
                None if matches!(c, '"' | '\'') => quote = Some(c),
                _ => {}
            }
        }
        let line = match text.chars().next() {
            Some('@') => Line::Attribute(text.to_string()),
            Some('[') => Line::Pattern(text.to_string()),
            _ => Line::Directive(text.to_string()),
        };
        out.push(Numbered { number: i + 1, line, commented, in_quotes: quote.is_some() });
    }
    out
}

/// Whether the directives of a block are for the source.
enum Block {
    /// Before the first pattern.
    Outside,
    Matches,
    Differs,
    /// Not told, with why and what to write instead.
    Open(usize, String, String),
}

/// A file which is read for a source.
struct Reading<'a> {
    asked: &'a Asked<'a>,
    file: &'a Common,
    folder: &'a Path,
    root: Option<&'a Path>,
    source: Option<&'a Path>,
    is_configured: bool,
}

impl Reading<'_> {
    /// The directives for the source, and why it is open whether they count, as for an attribute which no page has.
    fn directives(&self) -> Result<(Vec<String>, Option<String>), String> {
        let refused = |number: usize, why: &str, instead: &str| Err(refused(self.file, number, why, instead));
        let mut out = Vec::new();
        let mut open: Option<String> = None;
        let mut block = Block::Outside;
        for l in lines(&self.file.text) {
            let is_open = l.commented && !self.asked.has_comments_after;
            let comment = "a # after something else on the line, while the page of 9.0 has comments at the start of a line alone (tqm1743705955857 of Visual COBOL 9.0)";
            let own_line = "put the comment on a line of its own";
            match &l.line {
                Line::Attribute(name) if name != "@root" || self.is_configured || is_open => {
                    let why = match () {
                        _ if is_open => comment.to_string(),
                        _ if self.is_configured => format!("the attribute {name} in the file of a configuration, whose page has none (pby1745568686328 of Visual COBOL 12.0)"),
                        _ => format!("the attribute {name}, of which no page tells: they have only @root (chw1776857187575 of Visual COBOL 12.0)"),
                    };
                    open = open.or(Some(crate::common_directives::refused(self.file, l.number, &why, if is_open { own_line } else { "take the line out" })));
                }
                Line::Attribute(_) => {}
                Line::Pattern(_) if is_open => block = Block::Open(l.number, comment.to_string(), own_line.to_string()),
                Line::Pattern(pattern) => block = self.block(l.number, pattern),
                Line::Directive(text) => match &block {
                    _ if self.source.is_none() => return refused(l.number, "its directives are for the sources which a pattern matches, and no source is told", "name the source"),
                    Block::Differs => {}
                    Block::Outside => {
                        return refused(
                            l.number,
                            &format!("{text} is before the first pattern, and the pages tell only of directives in a block, which are for the sources which its pattern matches (chw1776857187575 of Visual COBOL 12.0)"),
                            "write a pattern above it, as [*.cbl]",
                        )
                    }
                    Block::Open(number, why, instead) => return refused(*number, why, instead),
                    Block::Matches if is_open => return refused(l.number, comment, own_line),
                    Block::Matches if l.in_quotes => {
                        return refused(l.number, "a # in quotes, and the page tells that any text after a # is ignored (chw1776857187575 of Visual COBOL 12.0), which leaves the quotes open", "give this directive in cobol.dir or in $SET")
                    }
                    Block::Matches => {
                        let text = self.with_variables(text).map_err(|(why, instead)| crate::common_directives::refused(self.file, l.number, &why, &instead))?;
                        if has_several(&text) {
                            return refused(l.number, &format!("{text} has several directives, and the pages have one directive a line (chw1776857187575 of Visual COBOL 12.0)"), "write each on a line of its own");
                        }
                        out.push(text);
                    }
                },
            }
        }
        Ok((out, open))
    }

    fn block(&self, number: usize, line: &str) -> Block {
        let open = |why: String, instead: &str| Block::Open(number, why, instead.to_string());
        let Some(pattern) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')).map(str::trim).filter(|p| !p.is_empty()) else {
            return open(format!("{line} is no pattern in square brackets (chw1776857187575 of Visual COBOL 12.0)"), "write it as [*.cbl]");
        };
        let Some(source) = self.source else { return Block::Matches };
        let Some(path) = below(self.folder, source) else {
            // Which source it is for where that is elsewhere, the style of .editorconfig does not have.
            let name = source.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            return match matches(name_of(pattern), name) {
                Ok(false) => Block::Differs,
                _ => open(
                    format!("the pattern {line} would match {}, which is not in the folder of the file or below it, and the patterns of .editorconfig, whose style the file has, are for those (GUID-73AE92B6 of the extension for Visual Studio Code)", source.display()),
                    "start Cobaltite in the folder of the source or above it",
                ),
            };
        };
        match matches(pattern, &path) {
            Ok(true) => Block::Matches,
            Ok(false) => Block::Differs,
            Err(_) if differs_at_its_end(pattern, &path) => Block::Differs,
            Err((why, instead)) => open(format!("the pattern {line} has {why}"), instead),
        }
    }

    /// The text with the values of `${...}` (chw1776857187575). The error is why and what to do instead.
    fn with_variables(&self, text: &str) -> Result<String, (String, String)> {
        let source = self.source.unwrap_or(Path::new(""));
        let mut out = String::new();
        let mut rest = text;
        while let Some(at) = rest.find("${") {
            out.push_str(&rest[..at]);
            let Some(end) = rest[at..].find('}') else {
                return Err((format!("a ${{ without }} in {text}"), "close it".to_string()));
            };
            let name = &rest[at + 2..at + end];
            rest = &rest[at + end + 1..];
            let part = |p: Option<&std::ffi::OsStr>| p.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
            let of_platform = |windows: &str, unix: &str| match self.asked.platform {
                Some(Platform::Windows) => Ok(windows.to_string()),
                Some(Platform::Unix) => Ok(unix.to_string()),
                None => Err((format!("${{{name}}} depends on the platform, which the rules do not tell (chw1776857187575 of Visual COBOL 12.0)"), Platform::HOW_TO_SET.to_string())),
            };
            let value = match name {
                "root.dir" => folder_text(self.root.unwrap_or(self.folder)),
                "directives.dir" => folder_text(self.folder),
                "source.path" => source.display().to_string(),
                "source.dir" => folder_text(source.parent().unwrap_or(Path::new(""))),
                "source.basename" => part(source.file_name()),
                "source.name" => part(source.file_stem()),
                "source.ext" => source.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default(),
                "os.ds" => of_platform("\\", "/")?,
                "os.ps" => of_platform(";", ":")?,
                _ => match name.strip_prefix("env.") {
                    Some(variable) => (self.asked.variable)(variable).map_err(|why| (why, format!("set {variable} in the environment")))?.ok_or_else(|| {
                        (format!("${{{name}}} names an environment variable which is not set, and no page tells what it is then (chw1776857187575 of Visual COBOL 12.0)"), format!("set {variable}"))
                    })?,
                    None => return Err((format!("${{{name}}} is none of the variables of the page (chw1776857187575 of Visual COBOL 12.0)"), "write its value".to_string())),
                },
            };
            // In a path these would end the parameter, or part the folders of a list.
            let is_path = name.ends_with(".dir") || name.starts_with("source.");
            let parts = |(i, c): (usize, char)| matches!(c, '"' | '\'' | '(' | ')' | '\n') || is_path && (c == ';' || c == ':' && i != 1);
            if value.chars().enumerate().any(parts) {
                return Err((format!("the value of ${{{name}}}, {value}, has a character which would end or part the parameter"), "write the directive with the value in quotes".to_string()));
            }
            out.push_str(&value);
        }
        out.push_str(rest);
        Ok(out)
    }
}

/// A folder as the page writes it, with a separator at its end: `/app/`, `C:\app\`.
fn folder_text(folder: &Path) -> String {
    let text = folder.display().to_string();
    if text.ends_with(['/', std::path::MAIN_SEPARATOR]) {
        text
    } else {
        text + std::path::MAIN_SEPARATOR_STR
    }
}

/// Whether a line has more than one directive. The name after CONSTANT is none, as in `constant DEBUG (1)` (pby1745568686328), nor
/// are those from PREPROCESS to ENDP, which are for the preprocessor.
fn has_several(text: &str) -> bool {
    let Ok(all) = settings(text) else { return false };
    let mut names = all.iter().map(|s| s.name.replace('-', ""));
    match names.next().as_deref() {
        Some("CONSTANT") => all.len() > if all[0].arguments.is_empty() { 2 } else { 1 },
        Some("PREPROCESS" | "P") => names.any(|n| n == "ENDP") && all.last().is_some_and(|s| s.name != "ENDP"),
        _ => all.len() > 1,
    }
}

/// The path of the source from the folder, with `/`; none if it is not in it or below it.
fn below(folder: &Path, source: &Path) -> Option<String> {
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let rest = match source.strip_prefix(folder) {
        Ok(rest) => rest.to_path_buf(),
        Err(_) => real(source).strip_prefix(real(folder)).ok()?.to_path_buf(),
    };
    Some(rest.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"))
}

/// Whether no reading of an open pattern matches: the end of the path is another than what follows the last special character.
fn differs_at_its_end(pattern: &str, path: &str) -> bool {
    let end = pattern.rfind(['*', '?', '[', ']', '{', '}', ',', '\\']).map_or(pattern, |i| &pattern[i + 1..]);
    let end = end.rsplit('/').next().unwrap_or_default();
    !path.ends_with(end)
}

/// Where the last `/` of a pattern is which parts folders: "a / not inside square brackets" (0.17.2, "Glob Expressions").
fn last_separator(pattern: &str) -> Option<usize> {
    let (mut last, mut is_inside) = (None, false);
    for (i, c) in pattern.char_indices() {
        match c {
            '[' => is_inside = true,
            ']' => is_inside = false,
            '/' if !is_inside => last = Some(i),
            _ => {}
        }
    }
    last
}

/// The end of a pattern, for the name of the file.
fn name_of(pattern: &str) -> &str {
    last_separator(pattern).map_or(pattern, |i| &pattern[i + 1..])
}

/// A character of a pattern.
#[derive(Clone, Debug, PartialEq)]
enum Part {
    One(char),
    /// `?`: one, but no `/`.
    Any,
    /// `[seq]` and `[!seq]`.
    In(Vec<char>, bool),
    /// `*`: some, but no `/`.
    Some,
    /// `**`.
    All,
}

/// So many patterns at most from the braces of one.
const MOST: usize = 1024;

/// Whether a pattern of `.editorconfig` matches the path from the folder of the file: "If the glob contains a path separator …, then
/// the glob is relative to the directory level of the particular .editorconfig file itself. Otherwise the pattern may also match at
/// any level below" (0.17.2, "Glob Expressions"). The letters have their case on every platform (chw1776857187575). The error is what
/// is not told of the pattern, and what to write instead.
fn matches(pattern: &str, path: &str) -> Result<bool, (&'static str, &'static str)> {
    if pattern.contains('\\') {
        return Err(("a \\, which parts no folders in the patterns of .editorconfig (0.17.2, \"Glob Expressions\")", "write / between folders"));
    }
    if pattern.contains("${") {
        return Err(("a variable, and the page has these in directives (chw1776857187575 of Visual COBOL 12.0)", "write its value"));
    }
    // "The GLOB pattern must include one or more file extensions".
    if !name_of(pattern).contains('.') {
        return Err(("no extension, which it must include (chw1776857187575 of Visual COBOL 12.0)", "write it as [*.cbl] or [*.{cbl,cob}]"));
    }
    let chars: Vec<char> = pattern.chars().collect();
    let is_from_here = last_separator(pattern).is_some();
    let chars_of_path: Vec<char> = path.chars().collect();
    let starts: Vec<usize> = if is_from_here { vec![0] } else { std::iter::once(0).chain(chars_of_path.iter().enumerate().filter(|(_, c)| **c == '/').map(|(i, _)| i + 1)).collect() };
    let is_match_of = |p: &Vec<Part>| {
        let p = if is_from_here && p.first() == Some(&Part::One('/')) { &p[1..] } else { &p[..] };
        starts.iter().any(|&s| is_match(p, &chars_of_path[s..]))
    };
    let is_matching = alternatives(&chars, false)?.iter().any(is_match_of);
    // "Any character inside those brackets is considered literally", so `[a-c]` is an a, a - or a c. That sentence is in 0.17.2, and which
    // version the compiler follows is not told, so what matches by one reading alone is refused.
    if is_matching != alternatives(&chars, true)?.iter().any(is_match_of) {
        return Err(("a - in square brackets, which is that character by the specification of .editorconfig 0.17.2 (\"Glob Expressions\") and a range as shells have it, and the source matches by one of the two alone", "write each character, as [abc]"));
    }
    if is_matching {
        return Ok(true);
    }
    // `**` is "any string of characters", so that `**/a.cbl` asks for a `/`; whether it also stands for no folder is not told.
    let without = pattern.replace("/**/", "/");
    let without = without.strip_prefix("**/").unwrap_or(&without);
    if without != pattern && matches(without, path)? {
        return Err(("**/ where the source has no folder in its place, for which the specification of .editorconfig does not tell whether it matches (0.17.2, \"Glob Expressions\")", "write a pattern without **/ too, as [*.cbl], which matches in every folder"));
    }
    Ok(false)
}

/// The characters in square brackets, with those of the ranges in them, as `a-c`.
fn with_ranges(inside: &[char]) -> Vec<char> {
    let ranges = inside.windows(3).filter(|w| w[1] == '-').flat_map(|w| w[0]..=w[2]);
    inside.iter().copied().enumerate().filter(|(i, c)| *c != '-' || *i == 0 || *i == inside.len() - 1).map(|(_, c)| c).chain(ranges).collect()
}

/// The patterns without braces which a pattern stands for; `has_ranges` for `[a-c]` as a range.
fn alternatives(chars: &[char], has_ranges: bool) -> Result<Vec<Vec<Part>>, (&'static str, &'static str)> {
    let mut out: Vec<Vec<Part>> = vec![Vec::new()];
    let mut i = 0;
    while i < chars.len() {
        let part = match chars[i] {
            '*' if chars.get(i + 1) == Some(&'*') => {
                i += 1;
                Part::All
            }
            '*' => Part::Some,
            '?' => Part::Any,
            '[' => {
                let end = chars[i..].iter().position(|c| *c == ']').map(|e| i + e).ok_or(("a [ without ]", "close it"))?;
                let is_not = chars.get(i + 1) == Some(&'!');
                let inside = &chars[i + 1 + usize::from(is_not)..end];
                if inside.is_empty() {
                    return Err(("square brackets with nothing in them, which the specification of .editorconfig does not have (0.17.2, \"Glob Expressions\")", "write the characters, as [abc]"));
                }
                i = end;
                Part::In(if has_ranges { with_ranges(inside) } else { inside.to_vec() }, is_not)
            }
            '{' => {
                let end = closing(chars, i).ok_or(("a { without }", "close it"))?;
                let inside = &chars[i + 1..end];
                let choices = parted(inside);
                if choices.len() < 2 {
                    return Err(match inside.windows(2).any(|w| w == ['.', '.']) {
                        true => ("a range of numbers in braces, of which the pages of directives.mf do not tell", "write each number, as {1,2,3}"),
                        false => ("only one name in braces, which .editorconfig takes with the braces (0.17.2, \"Glob Expressions\")", "write it without them"),
                    });
                }
                let mut all = Vec::new();
                for choice in choices {
                    let endings = alternatives(choice, has_ranges)?;
                    if (all.len() + endings.len()) * out.len() > MOST {
                        return Err(("too many names in braces", "write several patterns"));
                    }
                    all.extend(endings);
                }
                out = out.iter().flat_map(|start| all.iter().map(move |end| [&start[..], &end[..]].concat())).collect();
                i = end + 1;
                continue;
            }
            c => Part::One(c),
        };
        out.iter_mut().for_each(|p| p.push(part.clone()));
        i += 1;
    }
    Ok(out)
}

/// Where the brace at `start` is closed.
fn closing(chars: &[char], start: usize) -> Option<usize> {
    let mut depth = 0;
    for (i, c) in chars.iter().enumerate().skip(start) {
        match c {
            '{' => depth += 1,
            '}' if depth == 1 => return Some(i),
            '}' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// What is between the commas which are not in braces of their own.
fn parted(chars: &[char]) -> Vec<&[char]> {
    let (mut out, mut depth, mut start) = (Vec::new(), 0, 0);
    for (i, c) in chars.iter().enumerate() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&chars[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&chars[start..]);
    out
}

fn is_match(pattern: &[Part], path: &[char]) -> bool {
    // Whether the pattern so far matches the path up to each place.
    let mut at = vec![false; path.len() + 1];
    at[0] = true;
    for part in pattern {
        let mut next = vec![false; path.len() + 1];
        for i in 0..=path.len() {
            next[i] = match part {
                Part::Some => at[i] || i > 0 && next[i - 1] && path[i - 1] != '/',
                Part::All => at[i] || i > 0 && next[i - 1],
                Part::One(c) => i > 0 && at[i - 1] && path[i - 1] == *c,
                Part::Any => i > 0 && at[i - 1] && path[i - 1] != '/',
                Part::In(set, false) => i > 0 && at[i - 1] && set.contains(&path[i - 1]),
                Part::In(set, true) => i > 0 && at[i - 1] && path[i - 1] != '/' && !set.contains(&path[i - 1]),
            };
        }
        at = next;
    }
    at[path.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The patterns of `.editorconfig` (0.17.2, "Glob Expressions"), whose style `directives.mf` has (GUID-73AE92B6), and those of the pages of
    /// Micro Focus (oex1742953089935, chw1776857187575 of 12.0).
    #[test]
    fn patterns_oex1742953089935_chw1776857187575_guid_73ae92b6() {
        for (pattern, path, expected) in [
            ("*.cbl", "a.cbl", true),
            ("*.cbl", "src/deep/a.cbl", true),
            ("*.cbl", "a.CBL", false),
            ("*.cbl", "a.cbl.txt", false),
            ("*.{cbl,cob,CBL}", "src/a.CBL", true),
            ("*.{cbl,cob,CBL}", "src/a.Cbl", false),
            ("builtin.cbl", "x/builtin.cbl", true),
            ("builtin.cbl", "x/notbuiltin.cbl", false),
            ("mf*.cbl", "mfa.cbl", true),
            ("mf*.cbl", "mf/a.cbl", false),
            ("mf*.cbl", "amf.cbl", false),
            ("sql/*.cbl", "sql/a.cbl", true),
            ("/sql/*.cbl", "sql/a.cbl", true),
            ("sql/*.cbl", "sql/deep/a.cbl", false),
            ("sql/*.cbl", "x/sql/a.cbl", false),
            ("sql/**.cbl", "sql/deep/a.cbl", true),
            ("**/sql/*.cbl", "x/y/sql/a.cbl", true),
            ("/a.cbl", "x/a.cbl", false),
            ("a?.cbl", "ab.cbl", true),
            ("a?.cbl", "a.cbl", false),
            ("[ab]x.cbl", "bx.cbl", true),
            ("[!ab]x.cbl", "bx.cbl", false),
            ("[!ab]x.cbl", "cx.cbl", true),
            ("{a,{b,c}d}.{cbl,cob}", "cd.cob", true),
            ("{a,{b,c}d}.{cbl,cob}", "c.cob", false),
            ("a{,b}.cbl", "a.cbl", true),
            // "[ab*c{1..2}] is considered literally"; a / there parts no folders.
            ("[ab*c{1..2}]x.cbl", "{x.cbl", true),
            ("[ab*c{1..2}]x.cbl", "dx.cbl", false),
            ("[[]x.cbl", "y/[x.cbl", true),
            ("[+/]x.cbl", "y/+x.cbl", true),
            // By both readings of the -.
            ("[a-c].cbl", "a.cbl", true),
            ("[a-c].cbl", "d.cbl", false),
            ("[-a].cbl", "-.cbl", true),
            ("[!a-c].cbl", "a.cbl", false),
        ] {
            assert_eq!(matches(pattern, path), Ok(expected), "{pattern} {path}");
        }
        for (pattern, why) in [
            ("sql\\*.cbl", "a \\"),
            ("${source.name}.cbl", "a variable"),
            ("*", "no extension"),
            ("a.b/*", "no extension"),
            ("[a.cbl", "a [ without ]"),
            ("[].cbl", "square brackets with nothing"),
            ("*.{cbl", "a { without }"),
            ("*.{cbl}", "only one name in braces"),
            ("p{1..3}.cbl", "a range of numbers"),
            ("**/a.cbl", "**/ where the source has no folder"),
            ("/**/*.cbl", "**/ where the source has no folder"),
        ] {
            assert!(matches(pattern, "a.cbl").unwrap_err().0.starts_with(why), "{pattern}");
        }
        for (pattern, path) in [("[a-c].cbl", "b.cbl"), ("[a-c].cbl", "-.cbl"), ("[!a-c].cbl", "b.cbl"), ("{[a-c],d}.cbl", "b.cbl")] {
            assert!(matches(pattern, path).unwrap_err().0.starts_with("a - in square brackets"), "{pattern} {path}");
        }
        assert!(differs_at_its_end("sql\\*.psb", "sql/a.cbl") && !differs_at_its_end("sql\\*.cbl", "sql/a.cbl") && !differs_at_its_end("*", "a.cbl"));
    }

    /// One directive a line (chw1776857187575), and what looks like several.
    #[test]
    fn one_directive_a_line_chw1776857187575() {
        for one in ["DIALECT(ROCKET)", "SQL(BEHAVIOR=OPTIMIZED)", "constant DEBUG (1)", "CONSTANT DEBUG \"1\"", "ADDSYN \"low\" = \"lowlight\"", "P(cobsql) CSTOP ENDP", "preprocess(cobsql)", "change-message\"CH1209 N\""] {
            assert!(!has_several(one), "{one}");
        }
        for several in ["ANS85 NOTRUNC", "constant DEBUG (1) P64", "P(cobsql) CSTOP ENDP ANS85"] {
            assert!(has_several(several), "{several}");
        }
    }
}
