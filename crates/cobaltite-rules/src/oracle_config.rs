//! The configuration files of Pro*COBOL: text files "that contain precompiler options. Each record (line) in the
//! file contains one option, with its associated value or values" (Programmer's Guide 26, 14.4.3; 10.2, 14-6).
//!
//! - The system configuration file is `pcbcfg.cfg`, on most UNIX systems and on Windows in `precomp/admin` below
//!   ORACLE_HOME (26, 14.4.3; 10.2, 14-6; Getting Started for Windows 10.2, 2-2). That of 1.8 is `pcccob.cfg`, in
//!   `procob` below ORACLE_HOME (Precompilers 1.8, chapter 6, Table 6-2), on Windows in `precomp\admin` (Getting
//!   Started for Windows 10.2, 2-2).
//! - A user configuration file is the one which CONFIG= names on the command line (26, 14.8.8; 10.2, 14-4).
//! - Option values "in order of increasing precedence": the built-in default, the system configuration file, the
//!   user configuration file, the command line, an inline specification (26, 14.3.1; 10.2, 14-3).

use std::path::{Path, PathBuf};

use crate::oracle::{option_name, OracleOptions, OPTIONS};

/// The pages which the messages cite.
const PAGES: &str = "Programmer's Guide 26, 14.4.3; 10.2, 14-6";

/// Where the system configuration file of a release may be, the first one which is there counts.
pub fn system_files(oracle_home: &Path, release: u16) -> Vec<PathBuf> {
    match release < 800 {
        true => vec![oracle_home.join("procob").join("pcccob.cfg"), oracle_home.join("precomp").join("admin").join("pcccob.cfg")],
        false => vec![oracle_home.join("precomp").join("admin").join("pcbcfg.cfg")],
    }
}

/// The options of Pro*COBOL by level, the lowest first, with those of its configuration files below them: first those
/// of the system configuration file, if there is one below `oracle_home` (the value of ORACLE_HOME), then those of the
/// file which the last CONFIG= of `levels` names, a relative one in `current`, the folder which Pro*COBOL would be
/// started in ("there is a file named my_config_file.cfg in the current directory", 26, 14.3.3). CONFIG itself is not in
/// the result. A level is added only for a file with options. The files are read in `encoding`, that of the sources.
///
/// Without a system configuration file Pro*COBOL goes on ("If the file is not found, you get a warning but the
/// precompiler continues processing", Precompilers 1.8, chapter 6). A file of CONFIG= which cannot be read is an error.
/// An error which an option of the files brings in names its file and line. The files are told to
/// [`cobaltite_core::inputs`] with what they had, also a system configuration file which is not there.
pub fn with_files(levels: &[&[String]], release: u16, current: &Path, oracle_home: Option<&Path>, encoding: Option<&str>) -> Result<Vec<Vec<String>>, String> {
    let files = file_options(levels, release, current, oracle_home, encoding)?;
    let of_files = files.into_iter().map(|options| options.into_iter().map(|o| o.text).collect());
    Ok(of_files.chain(levels.iter().map(|l| l.iter().filter(|o| config_of(o).is_none()).cloned().collect())).collect())
}

/// Where an option of Pro*COBOL is from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// A configuration file, and the line, from 1.
    File(PathBuf, usize),
    /// Between END-C and ENDP of PREPROCESS(cobsql).
    Cobsql,
    /// `precompiler-options` of the `cobaltite.toml`.
    Project,
    /// `--precompiler-option`.
    CommandLine,
}

/// As [`with_files`], with where each option is from.
pub fn with_sources(levels: Vec<Vec<(String, Source)>>, release: u16, current: &Path, oracle_home: Option<&Path>, encoding: Option<&str>) -> Result<Vec<Vec<(String, Source)>>, String> {
    let plain: Vec<Vec<String>> = levels.iter().map(|l| l.iter().map(|(o, _)| o.clone()).collect()).collect();
    let plain: Vec<&[String]> = plain.iter().map(Vec::as_slice).collect();
    let files = file_options(&plain, release, current, oracle_home, encoding)?;
    let of_files = files.into_iter().map(|options| options.into_iter().map(|o| (o.text, Source::File(o.file, o.line))).collect());
    Ok(of_files.chain(levels.into_iter().map(|l| l.into_iter().filter(|(o, _)| config_of(o).is_none()).collect())).collect())
}

/// The file which an option names, if it is CONFIG=.
fn config_of(option: &str) -> Option<String> {
    option.split_once('=').filter(|(name, _)| option_name(name) == Ok("CONFIG")).map(|(_, value)| value.trim().to_string())
}

/// The options of the configuration files, the lowest file first, see [`with_files`].
fn file_options(levels: &[&[String]], release: u16, current: &Path, oracle_home: Option<&Path>, encoding: Option<&str>) -> Result<Vec<Vec<FileOption>>, String> {
    let user = levels.iter().flat_map(|l| l.iter()).filter_map(|o| config_of(o)).last();
    let given: Vec<Vec<String>> = levels.iter().map(|l| l.iter().filter(|o| config_of(o).is_none()).cloned().collect()).collect();
    let system = oracle_home.filter(|h| !h.as_os_str().is_empty()).and_then(|h| {
        system_files(&current.join(h), release).into_iter().find(|f| cobaltite_core::inputs::is_file(f))
    });
    let user = match user {
        Some(name) if name.is_empty() => return Err("CONFIG= needs the name of a file (Programmer's Guide 26, 14.8.8; 10.2, 14-4)".into()),
        Some(name) => Some(current.join(name)),
        None => None,
    };
    let mut files = Vec::new();
    for file in [system, user].into_iter().flatten() {
        let options = options_of(&read(&file, encoding)?, &file)?;
        if !options.is_empty() {
            files.push(options);
        }
    }
    // The levels without the first `dropped` options of the files.
    let without = |dropped: usize| -> Vec<Vec<String>> {
        let mut n = 0;
        let of_files = files.iter().map(|options| {
            let start = n;
            n += options.len();
            options.iter().enumerate().filter(|(i, _)| start + i >= dropped).map(|(_, o)| o.text.clone()).collect::<Vec<_>>()
        });
        of_files.chain(given.iter().cloned()).collect()
    };
    let checked = |levels: &[Vec<String>]| {
        let levels: Vec<&[String]> = levels.iter().map(Vec::as_slice).collect();
        OracleOptions::of(&levels).and_then(|o| o.for_release(&levels, release)).map(|_| ())
    };
    if let Err(why) = checked(&without(0)) {
        // That of the files which brings it in is the one without which it is gone. What stays without the files too is
        // told where the options are taken.
        for (dropped, option) in files.iter().flatten().enumerate() {
            if checked(&without(dropped + 1)) != Err(why.clone()) {
                return Err(format!("{}:{}: {why}", option.file.display(), option.line));
            }
        }
    }
    Ok(files)
}

/// An option of a configuration file.
#[derive(Debug)]
struct FileOption {
    file: PathBuf,
    /// From 1.
    line: usize,
    /// As `NAME=VALUE`.
    text: String,
}

fn read(file: &Path, encoding: Option<&str>) -> Result<String, String> {
    let wrong = |why: String| format!("the configuration file {} of Pro*COBOL: {why}", file.display());
    let bytes = cobaltite_core::inputs::read(file).map_err(|e| wrong(e.to_string()))?;
    cobaltite_core::util::decode_strict_with(&bytes, encoding).map_err(wrong)
}

/// The options of the text of a configuration file, one on each line which is not blank, as `NAME=VALUE`. White space
/// around the equals sign, which only the command line does not have as "spaces delimit individual options" there (26,
/// 14.3), is taken away: the Getting Started for Windows shows `COMP-5= yes` in `pcbcfg.cfg` (10.2, 2-2). Refused:
/// - CONFIG: "You cannot nest configuration files" (26, 14.4.3, 14.8.8);
/// - a line which is no `NAME=VALUE`, such as a comment, which no guide has;
/// - a second option on a line, as each line has one, and no guide tells what becomes of another.
fn options_of(text: &str, file: &Path) -> Result<Vec<FileOption>, String> {
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let place = format!("{}:{}", file.display(), n + 1);
        let Some((name, value)) = line.split_once('=').map(|(name, value)| (name.trim(), value.trim())) else {
            return Err(format!("{place}: {line:?} is no option NAME=VALUE: each line of a configuration file of Pro*COBOL \"contains one option, with its associated value or values\", and no guide has comments there ({PAGES})"));
        };
        if option_name(name) == Ok("CONFIG") {
            return Err(format!("{place}: CONFIG in a configuration file of Pro*COBOL: \"You cannot nest configuration files\" ({PAGES}; 26, 14.8.8)"));
        }
        let another = value.split_whitespace().skip(1).find_map(|w| w.split_once('=').map(|(name, _)| name.to_uppercase()).filter(|name| OPTIONS.contains(&name.as_str())));
        if let Some(another) = another {
            return Err(format!("{place}: {another} is a second option on the line of {}: each line of a configuration file of Pro*COBOL \"contains one option\" ({PAGES})", name.to_uppercase()));
        }
        out.push(FileOption { file: file.to_path_buf(), line: n + 1, text: format!("{name}={value}") });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, files: &[(&str, &[u8])]) -> Folder {
            let folder = std::env::temp_dir().join(format!("cobaltite-oracle-config-{name}-{}", std::process::id()));
            for (file, bytes) in files {
                let path = folder.join(file);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, bytes).unwrap();
            }
            Folder(folder)
        }

        /// With ORACLE_HOME `home` where it is in the folder.
        fn with(&self, levels: &[&[&str]], release: u16) -> Result<Vec<Vec<String>>, String> {
            let levels: Vec<Vec<String>> = levels.iter().map(|l| l.iter().map(|o| o.to_string()).collect()).collect();
            let levels: Vec<&[String]> = levels.iter().map(Vec::as_slice).collect();
            with_files(&levels, release, &self.0, Some(Path::new("home")), None)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn taken(levels: &[Vec<String>]) -> OracleOptions {
        let levels: Vec<&[String]> = levels.iter().map(Vec::as_slice).collect();
        OracleOptions::of(&levels).unwrap()
    }

    /// "A value set in the system configuration file", "in a user configuration file", "entered in the command line", in
    /// order of increasing precedence (26, 14.3.1; 10.2, 14-3), and the examples of 14.3.2 (10.2, 14-3, 14-4): MODE=ANSI in
    /// the user file gives 100 at the end of a fetch, with END_OF_FETCH=1403 beside it 1403, and with END_OF_FETCH=1403 in
    /// the file and MODE=ANSI on the command line 100.
    #[test]
    fn levels_by_14_3_1_and_14_3_2() {
        let f = Folder::new("levels", &[("home/precomp/admin/pcbcfg.cfg", b"MODE=ANSI\r\nPICX=VARCHAR2\r\n"), ("both.cfg", b"MODE=ANSI\nEND_OF_FETCH=1403\n"), ("fetch.cfg", b"END_OF_FETCH=1403\n"), ("oracle.cfg", b"MODE=ORACLE\n")]);
        let list = |levels: &[&[&str]]| -> Vec<Vec<String>> { levels.iter().map(|l| l.iter().map(|o| o.to_string()).collect()).collect() };
        let system: &[&str] = &["MODE=ANSI", "PICX=VARCHAR2"];
        let levels = f.with(&[&[], &["ORACA=YES"]], 1900).unwrap();
        assert_eq!(levels, list(&[system, &[], &["ORACA=YES"]]));
        assert_eq!(taken(&levels).end_of_fetch, 100);
        // The user file is above the system one, whose other options stay.
        let levels = f.with(&[&["CONFIG=oracle.cfg"]], 1900).unwrap();
        assert_eq!(levels, list(&[system, &["MODE=ORACLE"], &[]]));
        assert_eq!((taken(&levels).end_of_fetch, taken(&levels).picx), (1403, crate::oracle::Picx::Varchar2));
        assert_eq!(taken(&f.with(&[&["CONFIG=both.cfg"]], 1900).unwrap()).end_of_fetch, 1403);
        assert_eq!(taken(&f.with(&[&["CONFIG=fetch.cfg", "MODE=ANSI"]], 1900).unwrap()).end_of_fetch, 100);
        // The last CONFIG counts, by an abbreviation and a whole path too; nothing of the files before it.
        let whole = format!("conf={}", f.0.join("fetch.cfg").display());
        assert_eq!(f.with(&[&["CONFIG=both.cfg"], &[&whole]], 1900).unwrap(), list(&[system, &["END_OF_FETCH=1403"], &[], &[]]));
    }

    /// Each option with the file and line it is from (26, 14.4.3), in the levels of [`with_files`].
    #[test]
    fn options_with_their_sources_14_4_3() {
        let f = Folder::new("sources", &[("home/precomp/admin/pcbcfg.cfg", b"FIPS=YES\n\nMODE = ANSI\n"), ("my.cfg", b"ORACA=YES\n")]);
        let home = f.0.join("home");
        let levels = vec![vec![("PICX=CHARF".to_string(), Source::Project), ("CONFIG=my.cfg".to_string(), Source::Project)], vec![("NESTED=NO".to_string(), Source::CommandLine)]];
        let found = with_sources(levels, 2600, &f.0, Some(&home), None).unwrap();
        let system = home.join("precomp").join("admin").join("pcbcfg.cfg");
        let expected = vec![
            vec![("FIPS=YES".to_string(), Source::File(system.clone(), 1)), ("MODE=ANSI".to_string(), Source::File(system, 3))],
            vec![("ORACA=YES".to_string(), Source::File(f.0.join("my.cfg"), 1))],
            vec![("PICX=CHARF".to_string(), Source::Project)],
            vec![("NESTED=NO".to_string(), Source::CommandLine)],
        ];
        assert_eq!(found, expected);
        let plain: Vec<Vec<String>> = expected.iter().map(|l| l.iter().map(|(o, _)| o.clone()).collect()).collect();
        assert_eq!(f.with(&[&["PICX=CHARF", "CONFIG=my.cfg"], &["NESTED=NO"]], 2600).unwrap(), plain);
    }

    /// `pcbcfg.cfg` in precomp/admin from 8.0 on (26, 14.4.3); `pcccob.cfg` in procob for 1.8 (Precompilers 1.8, Table 6-2),
    /// on Windows in precomp\admin (Getting Started for Windows 10.2, 2-2). Without one nothing is added.
    #[test]
    fn system_file_by_release() {
        let f = Folder::new("release", &[("home/precomp/admin/pcbcfg.cfg", b"ORACA=YES"), ("home/procob/pcccob.cfg", b"FIPS=YES")]);
        assert_eq!(f.with(&[&[]], 805).unwrap()[0], ["ORACA=YES"]);
        assert_eq!(f.with(&[&[]], 108).unwrap()[0], ["FIPS=YES"]);
        let windows = Folder::new("release-windows", &[("home/precomp/admin/pcccob.cfg", b"FIPS=YES\n")]);
        assert_eq!(windows.with(&[&[]], 108).unwrap()[0], ["FIPS=YES"]);
        assert_eq!(windows.with(&[&["MODE=ANSI"]], 2600).unwrap(), [["MODE=ANSI"]]);
        // An option of a later release than the one given is refused, with the file it is from.
        let later = Folder::new("release-later", &[("home/precomp/admin/pcbcfg.cfg", b"PREFETCH=10\nSTMT_CACHE=5\n")]);
        let why = later.with(&[&[]], 1002).unwrap_err();
        assert!(why.contains("pcbcfg.cfg:2: ") && why.contains("STMT_CACHE is only in Pro*COBOL from 11.1 on"), "{why}");
    }

    /// Each line has one option (26, 14.4.3; 10.2, 14-6), blank ones none, with the `COMP-5= yes` of the Getting Started for
    /// Windows (10.2, 2-2), of which COMP5=NO is refused; no CONFIG ("You cannot nest configuration files", 26, 14.8.8).
    #[test]
    fn lines_of_a_file() {
        let f = Folder::new("lines", &[("ok.cfg", b"\xEF\xBB\xBF\n  FIPS = YES  \n\nINCLUDE=C:\\Program Files\\cob\n"), ("nest.cfg", b"FIPS=YES\nconfig=ok.cfg\n"), ("comment.cfg", b"# mine\n"), ("two.cfg", b"FIPS=YES MODE=ANSI\n"), ("comp.cfg", b"COMP-5= no\n"), ("shipped.cfg", b"COMP-5= yes\n"), ("empty.cfg", b"FIPS=YES\nCOMP-5=\n"), ("bad.cfg", b"DEFINE=\xFF\n"), ("wrong.cfg", b"END_OF_FETCH=7\n")]);
        assert_eq!(f.with(&[&["CONFIG=ok.cfg"]], 1900).unwrap()[0], ["FIPS=YES", "INCLUDE=C:\\Program Files\\cob"]);
        assert_eq!(f.with(&[&["CONFIG=shipped.cfg"]], 1900).unwrap()[0], ["COMP-5=yes"]);
        for (file, why) in [
            ("nest.cfg", "nest.cfg:2: CONFIG in a configuration file of Pro*COBOL: \"You cannot nest configuration files\""),
            ("comment.cfg", "comment.cfg:1: \"# mine\" is no option NAME=VALUE"),
            ("two.cfg", "two.cfg:1: MODE is a second option on the line of FIPS"),
            ("comp.cfg", "comp.cfg:1: not supported: COMP5=NO of Pro*COBOL"),
            ("empty.cfg", "empty.cfg:2: COMP5= is neither YES nor NO"),
            ("bad.cfg", "bad.cfg of Pro*COBOL: bytes X'FF"),
            ("wrong.cfg", "wrong.cfg:1: END_OF_FETCH=7"),
            ("none.cfg", "none.cfg of Pro*COBOL: "),
            ("", "CONFIG= needs the name of a file"),
        ] {
            let failed = f.with(&[&[&format!("CONFIG={file}")]], 1900).unwrap_err();
            assert!(failed.contains(why), "{file}: {failed}");
        }
        // What is wrong without a file is not laid to it.
        assert!(f.with(&[&["CONFIG=ok.cfg", "END_OF_FETCH=7"]], 1900).is_ok());
    }

    /// With both files, a refused option names the file and the line it is from; the same one in both, a line of
    /// one of them (the levels of 26, 14.3.1).
    #[test]
    fn refused_option_of_one_of_two_files_14_3_1() {
        let f = Folder::new(
            "two-files",
            &[("home/precomp/admin/pcbcfg.cfg", b"ORACA=YES\nFIPS=YES\n"), ("user.cfg", b"PICX=CHARF\n\nCOMP-5=no\n"), ("old/precomp/admin/pcbcfg.cfg", b"FIPS=YES\nCOMP-5= no\n"), ("fine.cfg", b"ORACA=YES\n")],
        );
        let why = f.with(&[&["CONFIG=user.cfg"]], 1900).unwrap_err();
        assert!(why.contains("user.cfg:3: not supported: COMP5=NO") && !why.contains("pcbcfg.cfg:"), "{why}");
        let old = |options: &[&str]| {
            let options: Vec<String> = options.iter().map(|o| o.to_string()).collect();
            with_files(&[&options], 1900, &f.0, Some(Path::new("old")), None).unwrap_err()
        };
        let why = old(&["CONFIG=fine.cfg"]);
        assert!(why.contains("pcbcfg.cfg:2: not supported: COMP5=NO") && !why.contains("fine.cfg"), "{why}");
        let why = old(&["CONFIG=user.cfg"]);
        assert!(why.contains("COMP5") && (why.contains("user.cfg:3: ") || why.contains("pcbcfg.cfg:2: ")), "{why}");
        // YES above it counts instead (26, 14.3.1).
        let above = ["CONFIG=fine.cfg".to_string(), "COMP5=YES".to_string()];
        assert!(with_files(&[&above], 1900, &f.0, Some(Path::new("old")), None).is_ok());
    }
}
