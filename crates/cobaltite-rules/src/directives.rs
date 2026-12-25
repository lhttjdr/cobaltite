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
        let cobopt = std::env::var("COBOPT").ok();
        Self::gather_with(current, cobdir, platform, cobopt.as_deref(), lines)
    }

    /// As [`Directives::gather`], with what the environment variable `COBOPT` holds in place
    /// of the variable.
    fn gather_with(current: &Path, cobdir: Option<&Path>, platform: Option<Platform>, cobopt: Option<&str>, lines: &[String]) -> Result<Directives, String> {
        let folders: Vec<PathBuf> = std::iter::once(current.to_path_buf()).chain(cobdir.map(Path::to_path_buf)).collect();
        let mut out = Directives { outside: Vec::new(), folders, cobol_dir: None };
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
            let (text, own) = out.expand_marking(&file_text(&read(&file)?))?;
            out.outside.push(text);
            out.cobol_dir = own;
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
            let text = file.map(|f| read(&f)).transpose()?;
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
                let file = self.find(&name).ok_or_else(|| format!("the file of directives {name} is not there"))?;
                out.push(self.expand_within(&file_text(&read(&file)?), depth + 1)?);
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
    let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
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
        assert_eq!(d.expand("USE\"mine\" DIR(mine.dir) DIRECTIVES\"mine\"").unwrap(), "NOTRUNC NOTRUNC NOTRUNC");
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

    #[test]
    fn cobol_dir_of_the_system() {
        let f = Folder::new("system", &[("etc/cobol.dir", "NOMF\n")]);
        let d = Directives::gather_with(&f.0.join("elsewhere"), Some(&f.0), None, None, &[]).unwrap();
        assert_eq!(d.outside, ["NOMF"]);
        let f = Folder::new("loop", &[("a.dir", "USE\"a\"\n")]);
        assert!(Directives::gather_with(&f.0, None, None, None, &lines(&["USE\"a\""])).unwrap_err().contains("name each other"));
    }
}
