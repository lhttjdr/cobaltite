//! Directives of Micro Focus which are not in `$SET` of the source: those of the file
//! `cobol.dir`, of the project and of the command line, and those in the files which
//! `DIRECTIVES` and `USE` name. The compiler takes them in this order, and then the `$SET`
//! statements of the source, so that these override the others ("コンパイラ指令の処理順序",
//! GUID-BC811861 of Visual COBOL 8.0). `$COBDIR/etc/cobopt` and `COBOPT` hold options of
//! the command `cob`, which are read on UNIX alone, as the manual has it: on the platform of the
//! rules, not on the machine which runs Cobaltite.

use std::path::{Path, PathBuf};

use crate::options::settings;
use crate::Platform;

/// The directives from outside the source, and where files of directives are found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Directives {
    /// In the order in which they count, each a line as after `$SET`, with the directives of
    /// the files which `DIRECTIVES` and `USE` name in place of these.
    pub outside: Vec<String>,
    /// Where these files are looked for: the current folder, then the folder of the COBOL
    /// system (HHBUCHCOMP0A of Visual COBOL 8.0).
    pub folders: Vec<PathBuf>,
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
        let cobopt = std::env::var("COBOPT").ok();
        Self::gather_with(current, cobdir, platform, cobopt.as_deref(), lines)
    }

    /// As [`Directives::gather`], with what the environment variable `COBOPT` holds in place
    /// of the variable.
    fn gather_with(current: &Path, cobdir: Option<&Path>, platform: Option<Platform>, cobopt: Option<&str>, lines: &[String]) -> Result<Directives, String> {
        let folders: Vec<PathBuf> = std::iter::once(current.to_path_buf()).chain(cobdir.map(Path::to_path_buf)).collect();
        let mut out = Directives { outside: Vec::new(), folders };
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
        let cobol_dir = [Some(current.join("cobol.dir")), cobdir.map(|d| d.join("etc").join("cobol.dir"))];
        cobol_dir.iter().flatten().for_each(|f| cobaltite_core::inputs::file(f));
        if let Some(file) = cobol_dir.into_iter().flatten().filter(|_| reads_cobol_dir).find(|f| f.is_file()) {
            let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            out.outside.push(out.expand(&file_text(&text))?);
        }
        // After `cobol.dir` and before the lines: the directives which the options of `cob` in
        // `$COBDIR/etc/cobopt` and in `COBOPT` give (GUID-BC811861), on UNIX alone: the platform
        // of the rules, not the machine which runs this.
        let file = cobdir.map(|d| d.join("etc").join("cobopt")).inspect(|f| cobaltite_core::inputs::file(f)).filter(|f| f.is_file());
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
            let text = file.map(|f| std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))).transpose()?;
            for directive in text.as_deref().into_iter().chain(cobopt).flat_map(directives_of_cob) {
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
                let name = argument_as_written(&s.text).ok_or_else(|| format!("no file in {}", s.text))?;
                let file = self.find(&name).ok_or_else(|| format!("the file of directives {name} is not there"))?;
                let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
                out.push(self.expand_within(&file_text(&text), depth + 1)?);
            } else {
                out.push(s.text.clone());
            }
        }
        Ok(out.join(" "))
    }

    /// The file, in the current folder and then in that of the COBOL system. Without an
    /// extension, `.dir` is tried first (HHBUCHCOMP0A). The name can be an environment variable,
    /// as `$mydirs`.
    fn find(&self, name: &str) -> Option<PathBuf> {
        let name = match name.strip_prefix('$') {
            Some(variable) => {
                cobaltite_core::inputs::variable(variable);
                std::env::var(variable).ok()?
            }
            None => name.to_string(),
        };
        let path = Path::new(&name);
        let tried: Vec<PathBuf> = if path.extension().is_none() { vec![path.with_extension("dir"), path.to_path_buf()] } else { vec![path.to_path_buf()] };
        tried.iter().find_map(|t| {
            // Each place looked at, also those where it is not: it can come there.
            let is_file = |f: &PathBuf| {
                cobaltite_core::inputs::file(f);
                f.is_file()
            };
            if t.is_absolute() {
                return is_file(t).then(|| t.clone());
            }
            self.folders.iter().map(|f| f.join(t)).find(is_file)
        })
    }
}

/// The directives which options of the command `cob` give: each `-C` has a text as after
/// `$SET` (HRCDRHCDIR13 of Visual COBOL 11.0: `cob -C 'addsyn "low" == "lowlight"' a.cbl`).
/// The other options are no directives.
fn directives_of_cob(text: &str) -> Vec<String> {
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

/// What is in the quotes or parentheses of `USE"name"`, in its case.
fn argument_as_written(text: &str) -> Option<String> {
    let start = text.find(['"', '\'', '('])?;
    let close = match &text[start..start + 1] {
        "(" => ')',
        q => q.chars().next()?,
    };
    let end = text[start + 1..].find(close)? + start + 1;
    Some(text[start + 1..end].trim().to_string())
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
            let dir = std::env::temp_dir().join(format!("cobaltite-directives-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            for (path, text) in files {
                let path = dir.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, text).unwrap();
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
        assert_eq!(d.expand("NOTRUNC USE'mine.dir'").unwrap(), "NOTRUNC VSC2\"2\" SIGN\"ASCII\" NOTRUNC");
        assert_eq!(d.expand("CONSTANT A \"B\"").unwrap(), "CONSTANT A \"B\"");
        assert!(d.expand("USE\"nowhere\"").unwrap_err().contains("nowhere"));
        let without = Directives::gather_with(&f.0, None, None, None, &lines(&["NOCOBOLDIR", "TRUNC"])).unwrap();
        assert_eq!(without.outside, ["NOCOBOLDIR", "TRUNC"]);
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

    #[test]
    fn cobol_dir_of_the_system() {
        let f = Folder::new("system", &[("etc/cobol.dir", "NOMF\n")]);
        let d = Directives::gather_with(&f.0.join("elsewhere"), Some(&f.0), None, None, &[]).unwrap();
        assert_eq!(d.outside, ["NOMF"]);
        let f = Folder::new("loop", &[("a.dir", "USE\"a\"\n")]);
        assert!(Directives::gather_with(&f.0, None, None, None, &lines(&["USE\"a\""])).unwrap_err().contains("name each other"));
    }
}
