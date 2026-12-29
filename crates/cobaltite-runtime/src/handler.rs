//! The file handler configuration file of Micro Focus, `extfh.cfg` (構成ファイル, BKFHFHCNFGU002 and GUID-E050FCC9 of the
//! File Handling Guide, GUID-F4672AB1, of Visual COBOL 2.3
//! Update 2). It is read when the run starts, with the run-time configuration file ([`crate::configuration`]), for
//! programs whose rules have `run.configuration = "micro-focus"`.
//!
//! The file is the one which the environment variable EXTFH names, else `extfh.cfg` (BKFHFHCNFGU002). Where that is,
//! the pages of 2.3 do not tell; those which do agree: on UNIX `$COBDIR/etc/extfh.cfg` and then the one in the current
//! folder (6.1 of fhcnfg, Server Express 4.0 SP2, and BKFHFHCNFGU002 of Visual COBOL 8.0), on Windows the one in the
//! current folder and then `%COBDIR%\etc\extfh.cfg` (BKFHFHCNFGU002 of Visual COBOL 8.0). The first which is there
//! counts. None is no error. Of a COBDIR with several paths no page tells whether the file is looked for in each of them:
//! where one of them has the file the run is refused, else it is as without a COBDIR.
//!
//! Its lines are tags in square brackets, which tell to which files the options after them apply (XFH-DEFAULT for all
//! of them, a folder, an extension, a name; 構成ファイルのフォーマット, GUID-040699E3), and options as `NAME=value`.
//! Of the 71 options of 2.3 (構成ファイルのオプション, HRFLRHEXFH0P) and the 6 of striping (BKFHFHCNFGS008):
//! - 15 change only the speed, the memory, traces, logs, Fileshare or how a file is kept on the disk, which no program sees,
//!   and take any value (see [`OPTIONS`]);
//! - WRITETHRU is OFF or ON, which puts each change on the disk at once (HRFLRHEXFH26; [`Handler::writes_through`]);
//! - IDXFORMAT tells the format of indexed files (HRFLRHEXFH15). Indexed files are kept here in a format of their
//!   own, which stands for the default, 0, and for 8, which the page makes the same. Another format is taken, but a run
//!   with a statement which opens an indexed file is then refused when it starts, unless the program has IDXFORMAT and
//!   that wins over the file, which depends on the release ([`Directive`]); as which files a tag applies to is not
//!   decided here, that is so for any tag. 17 to 21 cannot be under [XFH-DEFAULT], and are refused there;
//! - INTEROP=RM keeps the files of every organization in the formats of RM/COBOL and wins over IDXFORMAT (GUID-D5474B13). Those of record
//!   sequential files with records of one length are the bytes which are kept here (RM/COBOL User's Guide 12, p. 248). A run with a statement
//!   which opens another file is refused when it starts, under any tag; for line sequential files that is the point UFI062. INTEROP=ACU
//!   is not done here. Another value "is ignored";
//! - SEARCHONCREATE is OFF or, under [XFH-DEFAULT] alone, ON, which the mapping of path lists does (HRFLRHEXFH29;
//!   [`crate::files::Search`]);
//! - the others are taken only with their defaults, as what another value does is not done here; those without a
//!   default (a name of a file, of a program, a suffix, the place of a stripe) not at all. So is a line which is
//!   neither a tag nor an option, as no page tells of comments in this file, an option before the first tag, of which
//!   no page tells to which files it applies, and a name which is no option. The names and values of the options of
//!   striping are in any case ("大文字と小文字を区別しません", BKFHFHCNFGS008); no page tells that of the others.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::files::Organization;

/// What a value of an option does here.
#[derive(Clone, Copy, Debug)]
enum Value {
    /// Any: it changes nothing which the program sees.
    Any,
    /// Only this, its default.
    Default(&'static str),
    /// Only its default, on Windows the first and on UNIX the second.
    ByPlatform(&'static str, &'static str),
    /// None: it has no default, and what any value does is not done here.
    Not,
}

use Value::*;

/// The values of INTEROP (GUID-D5474B13), names of file systems, and whether what each does is done here.
const INTEROP: [(&str, bool); 2] = [("RM", true), ("ACU", false)];

/// The options of the file handler configuration file of Visual COBOL 2.3 Update 2 (HRFLRHEXFH0P), with their pages,
/// but IDXFORMAT (HRFLRHEXFH15) and INTEROP (GUID-D5474B13), which [`parse`] takes itself.
#[rustfmt::skip]
const OPTIONS: &[(&str, &str, Value)] = &[
    // The file handler of ACUCOBOL-GT, for the formats 17 to 21 of IDXFORMAT.
    ("ACUFH", "GUID-E993FB0D", Default("ON")),
    ("ASCIIMAINFRAMEPRINT", "HRFLRHEXFH30", Default("OFF")),
    ("BASENAME", "HRFLRHEXFH0Q", Default("OFF")),
    ("C$FORMAT", "GUID-5905D510", Not),
    // Whether COMMIT and ROLLBACK write the updates to the disk.
    ("COMMITFLUSH", "HRFLRHEXFH0R", Any),
    ("CONCATNAME", "HRFLRHEXFH0S", Default("OFF")),
    ("CONVERTDBSPACE", "HRFLRHEXFH0T", Default("OFF")),
    ("CONVERTEUCKATAKANA", "HRFLRHEXFH0U", Default("OFF")),
    ("CONVERTSTATUS", "HRFLRHEXFH0V", Not),
    ("DATACOMPRESS", "HRFLRHEXFH0W", Default("0")),
    ("DATAFILE", "HRFLRHEXFH0X", Not),
    ("ESACUFH", "GUID-E3C8E7F3", Default("OFF")),
    ("EXPANDPOSITIONING", "HRFLRHEXFH0Y", Default("OFF")),
    ("EXPANDTAB", "HRFLRHEXFH0Z", Default("ON")),
    ("EXTENDEDESDS", "GUID-1833BA68", Default("OFF")),
    ("EXTENDEDESDSXRBA", "GUID-391E537A", Default("OFF")),
    // Checks of the file handler when it reads an indexed file.
    ("FASTREAD", "HRFLRHEXFH10", Any),
    ("FHREDIR", "HRFLRHEXFH11", Default("OFF")),
    ("FILECASE", "GUID-BAEA4B83", Default("0")),
    ("FILEMAXSIZE", "HRFLRHEXFH12", Default("8")),
    // How file pointers are kept in indexed files of format 8.
    ("FILEPOINTERSIZE", "HRFLRHEXFH13", Any),
    ("FILESUFFIX", "GUID-5754FA7D", Not),
    // For Fileshare.
    ("FSIDXINTEGRITY", "HRFLRHEXFH2A", Any),
    ("IDXDATBUF", "HRFLRHEXFH14", Any),
    ("IDXNAMETYPE", "HRFLRHEXFH16", ByPlatform("0", "1")),
    ("IGNORELOCK", "HRFLRHEXFH17", Default("OFF")),
    ("INDEXCOUNT", "HRFLRHEXFH18", Any),
    ("INDEXFILE", "HRFLRHEXFH19", Not),
    ("INSERTNULL", "HRFLRHEXFH1A", Default("ON")),
    ("INSERTTAB", "HRFLRHEXFH1B", Default("OFF")),
    ("KEYCHECK", "HRFLRHEXFH1C", Default("ON")),
    ("KEYCOMPRESS", "HRFLRHEXFH1D", Default("0")),
    // Whether the file is kept in memory while it is open.
    ("LOADONTOHEAP", "HRFLRHEXFH1E", Any),
    ("LOCKTYPE", "HRFLRHEXFH1F", Default("0")),
    ("LOG", "HRFLRHEXFH1G", Any),
    ("LOGFILENAME", "HRFLRHEXFH1H", Any),
    ("LSEQNAMETYPE", "GUID-E9396705", Default("0")),
    ("LSFILETERM", "HRFLRHEXFH32", ByPlatform("ON", "OFF")),
    ("LSRECDELIM", "HRFLRHEXFH1I", ByPlatform("0D0A", "0A")),
    ("MAINFRAMEPRINT", "HRFLRHEXFH1J", Default("OFF")),
    ("NAMEOPTIONS", "HRFLRHEXFH1K", Default("OFF")),
    ("NFSFILELOCK", "HRFLRHEXFH1L", Default("OFF")),
    // The size of the nodes of the index on the disk.
    ("NODESIZE", "HRFLRHEXFH1M", Any),
    ("NOSEQCHECK", "HRFLRHEXFH1N", Default("OFF")),
    ("OPENINPUTSHARED", "HRFLRHEXFH1O", Default("OFF")),
    ("OSVSREWRITE", "HRFLRHEXFH1P", Default("OFF")),
    ("READSEMA", "HRFLRHEXFH1Q", Default("OFF")),
    ("READTODELIM", "HRFLRHEXFH31", Default("OFF")),
    ("RELDATBUF", "HRFLRHEXFH1R", Any),
    ("RELNAMETYPE", "GUID-77AF5E0E", Default("0")),
    ("RELRECDELIM", "HRFLRHEXFH1S", ByPlatform("0D0A", "0A")),
    ("RETRYLOCK", "HRFLRHEXFH1T", Default("OFF")),
    ("RETRYOPEN", "HRFLRHEXFH1U", Default("OFF")),
    ("RETRYTIME", "HRFLRHEXFH1V", Default("OFF")),
    ("RUNITLOCKDETECT", "HRFLRHEXFH1W", Default("ON")),
    ("SEARCHONCREATE", "HRFLRHEXFH29", Default("OFF")),
    ("SEQDATBUF", "HRFLRHEXFH1X", Any),
    ("SEQNAMETYPE", "GUID-DBB77EE8", Default("0")),
    ("SKIPLOCK", "HRFLRHEXFH1Y", Default("OFF")),
    ("SPACEFILL", "HRFLRHEXFH1Z", Default("ON")),
    ("STARTUNLOCK", "HRFLRHEXFH20", Default("OFF")),
    ("STRIPSPACE", "HRFLRHEXFH21", Default("ON")),
    ("SUPPRESSADV", "HRFLRHEXFH22", Default("OFF")),
    ("TRACE", "HRFLRHEXFH23", Any),
    ("TRACEFILEEXTEND", "HRFLRHEXFH24", Any),
    ("TRACEFILENAME", "HRFLRHEXFH25", Any),
    ("USEVSAMKEYDEFS", "HRFLRHEXFH2B", Default("ON")),

    ("WRITELINE", "HRFLRHEXFH27", Default("OFF")),
];

/// The options of striping (オプション, BKFHFHCNFGS008 of Visual COBOL 2.3 Update 2), with their defaults; their names
/// and values are in any case. MAXSTRIPESIZE is in bytes, "1 GB (1,073,741,824 バイト)". STRIPE-x, the place and size
/// of the stripe x, has no default (see [`is_stripe`]).
const STRIPING: &[(&str, &str)] =
    &[("MAXSTRIPEDIGITS", "2"), ("MAXSTRIPEFILES", "16"), ("MAXSTRIPESIZE", "1073741824"), ("STRIPENAMETYPE", "0"), ("STRIPING", "OFF")];

/// STRIPE-x of BKFHFHCNFGS008, in any case: `Stripe-1` in the examples (BKFHFHCNFGS009).
fn is_stripe(name: &str) -> bool {
    name.get(..7).is_some_and(|p| p.eq_ignore_ascii_case("STRIPE-")) && name.len() > 7 && name[7..].bytes().all(|b| b.is_ascii_digit())
}

/// [MF] What IDXFORMAT of a program is against that of the file (`Rules::mf_handler_entries`). Of an EXTERNAL file the least of the programs
/// which describe it, as no page tells whose directive it is opened with (HRLHLHPDF409).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Directive {
    /// The program has none.
    #[default]
    None,
    /// The file wins: Server Express (mgdirs), and Net Express as it.
    Loses,
    /// IDXFORMAT"0" in Object COBOL 4.1, where only another value wins (mgdirs of Server Express).
    IsZero,
    /// No page of the release tells which one wins: UFI050.
    Untold,
    /// The directive wins (HRCDRHCDIR3N, HRFLRHEXFH15).
    Wins,
}

/// [MF] What KEYCHECK=ON of the file is for a program (`Rules::mf_handler_entries`). Of an EXTERNAL file the greatest of the programs which describe it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum KeyCheck {
    /// The program does not have NOKEYCHECK, so nothing depends on the file.
    #[default]
    Same,
    /// NOKEYCHECK, and no page of the release tells which one counts: UFI051.
    Untold,
    /// NOKEYCHECK, and the file wins: Server Express (mgdirs), and Net Express as it.
    Wins,
}

/// The point of line sequential files with INTEROP=RM.
pub const LINES_OF_RM: &str = "UFI062";

/// [MF] What kind of file one is for INTEROP=RM. Of an EXTERNAL file the greatest of the programs which describe it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FileKind {
    /// Record sequential, with records of one length.
    Fixed,
    Varying,
    Lines,
    /// Written with ADVANCING, or a line advancing file.
    Printed,
    Relative,
    Indexed,
}

impl FileKind {
    /// `is_indexed`: none for a sequential file.
    pub fn of(organization: Organization, is_indexed: Option<bool>) -> FileKind {
        match (is_indexed, organization) {
            (Some(true), _) => FileKind::Indexed,
            (Some(false), _) => FileKind::Relative,
            (None, Organization::Fixed) => FileKind::Fixed,
            (None, Organization::Varying | Organization::Counted | Organization::Headed) => FileKind::Varying,
            (None, Organization::Lines) => FileKind::Lines,
            (None, Organization::Print | Organization::LineAdvancing) => FileKind::Printed,
        }
    }

    /// Its name in the refusal.
    pub fn shown(self) -> &'static str {
        match self {
            FileKind::Fixed => "a record sequential file",
            FileKind::Varying => "a record sequential file with records of varying length",
            FileKind::Lines => "a line sequential file",
            FileKind::Printed => "a file for a printer",
            FileKind::Relative => "a relative file",
            FileKind::Indexed => "an indexed file",
        }
    }
}

/// What the file sets which counts here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Handler {
    /// The file.
    pub path: Option<PathBuf>,
    /// IDXFORMAT other than 0 and 8, with the tag it is under: a run which opens an indexed file is refused at its start.
    pub index_formats: Vec<(String, String)>,
    /// SEARCHONCREATE=ON under [XFH-DEFAULT]: OPEN OUTPUT of a file whose environment variable has several paths
    /// looks for it in them, and overwrites it where it is, instead of making it in the first (HRFLRHEXFH29 of
    /// Enterprise Developer 2.1 to 2.3 Update 1; BKFHFHNAMES009 of Visual COBOL 2.3 Update 2).
    pub search_on_create: bool,
    /// WRITETHRU=ON, "Write out all modifications to disk immediately" (HRFLRHEXFH26; yza1742952086742 of Visual COBOL 12.0). Which files a tag
    /// applies to is not decided here, so under any tag it is for all files: OFF, "Flush modifications later", does not tell when, and at once
    /// is right for it too.
    pub writes_through: bool,
    /// The first tag with INTEROP=RM: a run which opens a file that RM/COBOL keeps otherwise is refused at its start.
    pub interop: Option<String>,
    /// KEYCHECK=ON, with the tags it is under. [`KeyCheck`] tells what it is against NOKEYCHECK.
    pub key_checks: Vec<String>,
}

impl Handler {
    /// Why a run with a statement which opens the indexed file `name` is refused when it starts: when the file sets
    /// IDXFORMAT to a format other than 0 and 8, and it wins over the directive of the program.
    pub fn refused_open(&self, name: &str, directive: Directive, policy: &cobaltite_rules::unspecified::Policy) -> Option<String> {
        let ((tag, format), path) = (self.index_formats.first()?, self.path.as_ref()?);
        let wins = match directive {
            Directive::Wins => return None,
            Directive::None => "",
            Directive::Loses => "; in Server Express, and here in Net Express as in it, the file wins over the directive IDXFORMAT, which the program has (mgdirs of Server Express)",
            Directive::IsZero => "; in Object COBOL 4.1 only IDXFORMAT with another value than \"0\", which the program has, wins over the file (mgdirs of Server Express)",
            Directive::Untold => "",
        };
        let place = format!(
            "not supported: opening {name}, an indexed file, as the file handler configuration file {} has IDXFORMAT={format} \
             under [{tag}], and indexed files are kept here in a format of their own, which stands only for the default, \
             0, and for 8, which is the same; to which files a tag applies is not decided here (HRFLRHEXFH15, \
             GUID-040699E3){wins}. Take IDXFORMAT out of the file, or set it to 0 or 8",
            path.display()
        );
        if directive != Directive::Untold {
            return Some(place);
        }
        let decided = cobaltite_rules::unspecified::registry().decide("UFI050", policy).noted();
        decided.err().map(|r| r.with(&place))
    }

    /// Why a run with a statement which opens the file `name` is refused when it starts: with INTEROP=RM the file handler of RM/COBOL has the
    /// file, also where the program has IDXFORMAT, over which INTEROP wins (GUID-D5474B13).
    pub fn refused_interop(&self, name: &str, kind: FileKind, policy: &cobaltite_rules::unspecified::Policy) -> Option<String> {
        let (path, tag) = (self.path.as_ref()?, self.interop.as_ref()?);
        let place = format!(
            "not supported: opening {name}, {}, as the file handler configuration file {} has INTEROP=RM under [{tag}], with which the file handler \
             of RM/COBOL has the files",
            kind.shown(),
            path.display()
        );
        let remedy = "Take INTEROP out of the file, and the files are those of Micro Focus";
        match kind {
            FileKind::Fixed => None,
            FileKind::Lines | FileKind::Printed => {
                let place = format!("{place} (GUID-D5474B13). {remedy}");
                cobaltite_rules::unspecified::registry().decide("UFI062", policy).noted().err().map(|r| r.with(&place))
            }
            FileKind::Varying | FileKind::Relative | FileKind::Indexed => Some(format!(
                "{place}, and its format for this one is not read or written here; to which files a tag applies is not decided here (GUID-D5474B13, \
                 GUID-040699E3; RM/COBOL User's Guide 12, pp. 248 and 254). {remedy}"
            )),
        }
    }

    /// Why a run with a statement which opens the indexed file `name` of a program with NOKEYCHECK is refused when it starts, as the file has
    /// KEYCHECK=ON: under a tag of which it is not decided here whether it is for this file, where the file wins, or under any where no page tells
    /// which one counts (UFI051).
    pub fn refused_key_check(&self, name: &str, of: KeyCheck, policy: &cobaltite_rules::unspecified::Policy) -> Option<String> {
        let (path, tag) = (self.path.as_ref()?, self.key_checks.first()?);
        let place = format!(
            "not supported: opening {name}, an indexed file, with NOKEYCHECK, as the file handler configuration file {} has KEYCHECK=ON under [{tag}]",
            path.display()
        );
        let remedy = "Take KEYCHECK out of the file, or NOKEYCHECK out of the program";
        match of {
            KeyCheck::Same => None,
            KeyCheck::Wins if self.checks_all_keys() => None,
            KeyCheck::Wins => Some(format!(
                "{place}, which wins over the directive in Server Express, and here in Net Express as in it (mgdirs of Server Express), for the files to \
                 which the tag applies, and which those are is not decided here (GUID-040699E3); under [XFH-DEFAULT] it is for all files. {remedy}"
            )),
            KeyCheck::Untold => {
                let decided = cobaltite_rules::unspecified::registry().decide("UFI051", policy).noted();
                decided.err().map(|r| r.with(&format!("{place}. {remedy}")))
            }
        }
    }

    /// Whether KEYCHECK=ON is for all files. A tag of a single file cannot take it away, as only ON is taken.
    pub fn checks_all_keys(&self) -> bool {
        self.key_checks.iter().any(|tag| tag.eq_ignore_ascii_case("XFH-DEFAULT"))
    }
}

/// The paths of COBDIR, in order: apart by `;` on Windows ("[;] path-name [; path-name ] ...", 1.12 of prwrit, Object COBOL
/// 4.1) and by `:` on UNIX. Where the platform is not known, both part them, but a `:` after a drive letter does not. An
/// empty one is the current folder, as a leading `;` is there. The quotes around one are no part of its name but on UNIX.
pub(crate) fn folders_of_cobdir(value: &str, windows: Option<bool>) -> Vec<String> {
    let mut folders = Vec::new();
    let mut start = 0;
    for (i, c) in value.char_indices() {
        // The letter can be after a quote.
        let letter = value[start..i].strip_prefix('"').unwrap_or(&value[start..i]);
        let is_drive = letter.len() == 1 && letter.as_bytes()[0].is_ascii_alphabetic();
        let parts = match windows {
            Some(true) => c == ';',
            Some(false) => c == ':',
            None => c == ';' || c == ':' && !is_drive,
        };
        if parts {
            folders.push(&value[start..i]);
            start = i + 1;
        }
    }
    folders.push(&value[start..]);
    let plain = |f: &str| match f.strip_prefix('"').and_then(|f| f.strip_suffix('"')) {
        Some(inner) if windows != Some(false) => inner.to_string(),
        _ => f.to_string(),
    };
    folders.into_iter().map(plain).map(|f| if f.is_empty() { ".".to_string() } else { f }).collect()
}

/// Whether a path of COBDIR does not have the file: also where its name can be no name of a file, which Windows tells by the
/// errors 123 and 161.
pub(crate) fn is_not_in_cobdir(e: &std::io::Error) -> bool {
    is_not_there(e) || e.kind() == std::io::ErrorKind::InvalidFilename || cfg!(windows) && matches!(e.raw_os_error(), Some(123 | 161))
}

/// Whether the error tells that there is no such file; a path of COBDIR can be a library, which is no folder.
pub(crate) fn is_not_there(e: &std::io::Error) -> bool {
    matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory)
}

/// The file, and its text: `None` if there is none.
pub fn file(
    windows: Option<bool>,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    read: &dyn Fn(&Path) -> std::io::Result<String>,
) -> Result<Option<(PathBuf, String)>, String> {
    let there = |path: PathBuf| -> Result<Option<(PathBuf, String)>, String> {
        match read(&path) {
            Ok(text) => Ok(Some((path, text))),
            Err(e) if is_not_there(&e) => Ok(None),
            Err(e) => Err(format!("the file handler configuration file {} cannot be read: {e}", path.display())),
        }
    };
    if let Some(named) = found("EXTFH") {
        if let Some(file) = there(PathBuf::from(named))? {
            return Ok(Some(file));
        }
    }
    let here = there(PathBuf::from("extfh.cfg"))?;
    let folder = found("COBDIR").map(|f| f.to_string_lossy().into_owned());
    let in_cobdir = || -> Result<Option<(PathBuf, String)>, String> {
        let Some(folder) = &folder else { return Ok(None) };
        let folders = folders_of_cobdir(folder, windows);
        match folders.iter().map(|f| format!("{f}/etc/extfh.cfg")).find(|f| !read(Path::new(f)).is_err_and(|e| is_not_in_cobdir(&e))) {
            None => Ok(None),
            Some(file) if folders.len() == 1 => there(PathBuf::from(file)),
            Some(file) => Err(format!(
                "not supported: COBDIR has several paths, {folder}, and there is {file}, but no page tells whether the file \
                 handler configuration file is looked for in each of them (BKFHFHCNFGU002 of Visual COBOL 8.0; 6.1 of fhcnfg, \
                 Server Express 4.0 SP2): name it in EXTFH"
            )),
        }
    };
    match windows {
        Some(true) => match here {
            Some(file) => Ok(Some(file)),
            None => in_cobdir(),
        },
        Some(false) => match in_cobdir()? {
            Some(file) => Ok(Some(file)),
            None => Ok(here),
        },
        // Only where there are both does the order matter.
        None => match (here, in_cobdir()?) {
            (Some(a), Some(b)) => Err(format!(
                "not supported: there are the file handler configuration files {} and {}, and which counts depends on the \
                 platform, which is not known: on UNIX the one in COBDIR (6.1 of fhcnfg, Server Express 4.0 SP2), on \
                 Windows the one in the current folder (BKFHFHCNFGU002 of Visual COBOL 8.0); {}",
                a.0.display(),
                b.0.display(),
                cobaltite_rules::Platform::HOW_TO_SET
            )),
            (a, b) => Ok(a.or(b)),
        },
    }
}

/// What the text of the file `path` sets, or why it is refused.
pub fn parse(text: &str, path: &Path, windows: Option<bool>) -> Result<Handler, String> {
    let mut handler = Handler { path: Some(path.to_path_buf()), index_formats: Vec::new(), search_on_create: false, writes_through: false, interop: None, key_checks: Vec::new() };
    let mut tag: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let refused = |why: String| format!("not supported: the line {line:?} of the file handler configuration file {}, {why}", path.display());
        if let Some(inner) = line.strip_prefix('[') {
            match inner.strip_suffix(']') {
                Some(inner) if !inner.is_empty() => tag = Some(inner.to_string()),
                _ => return Err(refused("as no page tells what it is: a tag is in square brackets (GUID-040699E3)".into())),
            }
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            return Err(refused(
                "as it is neither a tag nor an option, and no page tells of other lines, nor of comments, in this file \
                 (GUID-040699E3, HRFLRHEXFH0P)"
                    .into(),
            ));
        };
        let (name, value) = (name.trim(), value.trim());
        let Some(tag) = &tag else {
            return Err(refused("as it is before the first tag, and no page tells to which files it applies (GUID-040699E3)".into()));
        };
        if let Some(&(_, default)) = STRIPING.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
            if !value.eq_ignore_ascii_case(default) {
                return Err(refused(format!("as {name} is taken here only with its default, {default}, which is what is done here (BKFHFHCNFGS008)")));
            }
            continue;
        }
        if is_stripe(name) {
            return Err(refused(format!("as what {name}, the place of a stripe, does is not done here (BKFHFHCNFGS008)")));
        }
        if name == "IDXFORMAT" {
            match value.parse::<u8>() {
                Ok(_) if !value.bytes().all(|b| b.is_ascii_digit()) => {
                    return Err(refused("as its value is an integer from 0 to 255 (HRFLRHEXFH15)".into()))
                }
                Ok(0 | 8) => {}
                Ok(17..=21) if tag.eq_ignore_ascii_case("XFH-DEFAULT") => {
                    return Err(refused("as IDXFORMAT 17 to 21 cannot be under [XFH-DEFAULT] (HRFLRHEXFH15)".into()))
                }
                Ok(_) => handler.index_formats.push((tag.clone(), value.to_string())),
                Err(_) => return Err(refused("as its value is an integer from 0 to 255 (HRFLRHEXFH15)".into())),
            }
            continue;
        }
        // "SEARCHONCREATE={ON|OFF}", which "[XFH-DEFAULT] タグの下でグローバルに設定することだけが可能です。このパラメタを
        // 個別のファイルに指定することはできません" (HRFLRHEXFH29): ON elsewhere is refused.
        if name == "SEARCHONCREATE" {
            match (value, tag.eq_ignore_ascii_case("XFH-DEFAULT")) {
                ("OFF", true) => handler.search_on_create = false,
                ("ON", true) => handler.search_on_create = true,
                ("OFF", false) => {}
                ("ON", false) => {
                    return Err(refused("as SEARCHONCREATE can be set only under [XFH-DEFAULT], not for single files (HRFLRHEXFH29)".into()))
                }
                _ => return Err(refused("as SEARCHONCREATE is ON or OFF (HRFLRHEXFH29)".into())),
            }
            continue;
        }
        // INTEROP = {ACU} {RM}: the values have to be in capitals, and invalid ones are ignored (GUID-D5474B13).
        if name == "INTEROP" {
            match INTEROP.iter().find(|(v, _)| *v == value) {
                Some((_, true)) => {
                    handler.interop.get_or_insert_with(|| tag.clone());
                }
                Some((_, false)) => return Err(refused(format!("as what INTEROP={value} does is not done here (GUID-D5474B13)"))),
                None => {}
            }
            continue;
        }
        if name == "WRITETHRU" {
            match value {
                "ON" => handler.writes_through = true,
                "OFF" => {}
                _ => return Err(refused("as WRITETHRU is ON or OFF (HRFLRHEXFH26)".into())),
            }
            continue;
        }
        let Some(&(_, page, kind)) = OPTIONS.iter().find(|(n, ..)| *n == name) else {
            return Err(refused(format!(
                "as {name} is no option of the file handler configuration file of Visual COBOL 2.3 (HRFLRHEXFH0P)"
            )));
        };
        if (name, value) == ("KEYCHECK", "ON") {
            handler.key_checks.push(tag.clone());
        }
        let taken_only = |default: &str| format!("as {name} is taken here only with its default, {default}, which is what is done here ({page})");
        match kind {
            Any => {}
            Default(default) if value == default => {}
            Default(default) => return Err(refused(taken_only(default))),
            ByPlatform(on_windows, on_unix) => match windows {
                Some(true) if value == on_windows => {}
                Some(false) if value == on_unix => {}
                Some(true) => return Err(refused(taken_only(on_windows))),
                Some(false) => return Err(refused(taken_only(on_unix))),
                None if value == on_windows || value == on_unix => {
                    return Err(refused(format!(
                        "as {name} is taken here only with its default, which is {on_windows} on Windows and {on_unix} on \
                         UNIX ({page}), and the platform is not known: {}",
                        cobaltite_rules::Platform::HOW_TO_SET
                    )))
                }
                None => return Err(refused(format!("as {name} is taken here only with its default, {on_windows} on Windows and {on_unix} on UNIX ({page})"))),
            },
            Not => return Err(refused(format!("as what {name} does is not done here ({page})"))),
        }
    }
    Ok(handler)
}

/// [`file`] and [`parse`].
pub fn load(
    windows: Option<bool>,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    read: &dyn Fn(&Path) -> std::io::Result<String>,
) -> Result<Handler, String> {
    match file(windows, found, read)? {
        Some((path, text)) => parse(&text, &path, windows),
        None => Ok(Handler::default()),
    }
}

static STARTED: OnceLock<Handler> = OnceLock::new();

/// Reads the file when the run starts, once, after the run-time configuration file, whose `setenv` can set EXTFH. One
/// which is refused stops the run before its first statement.
pub fn start(windows: Option<bool>) -> Result<(), String> {
    if STARTED.get().is_some() {
        return Ok(());
    }
    let found = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    let handler = load(windows, &found, &|p| std::fs::read_to_string(p))?;
    let _ = STARTED.set(handler);
    Ok(())
}

/// What the run started with, or nothing.
pub fn current() -> Handler {
    STARTED.get().cloned().unwrap_or_default()
}

/// Whether the run started with WRITETHRU=ON.
pub(crate) fn writes_through() -> bool {
    STARTED.get().is_some_and(|h| h.writes_through)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// HRFLRHEXFH0P of Visual COBOL 2.3 Update 2 lists 71 options; IDXFORMAT, INTEROP and WRITETHRU are not in [`OPTIONS`].
    #[test]
    fn options_of_the_list_hrflrhexfh0p() {
        assert_eq!(OPTIONS.len() + 3, 71);
        // And the 6 of striping (BKFHFHCNFGS008): STRIPE-x and these, none of them in the list.
        assert_eq!(STRIPING.len() + 1, 6);
        assert!(STRIPING.iter().all(|(s, _)| OPTIONS.iter().all(|(n, ..)| n != s)));
        for (i, (name, page, _)) in OPTIONS.iter().enumerate() {
            assert!(OPTIONS[..i].iter().all(|(n, ..)| n != name), "{name}");
            assert!(page.starts_with("HRFLRHEXFH") || page.starts_with("GUID-"), "{name}");
        }
        assert_eq!(OPTIONS.iter().filter(|o| matches!(o.2, Any)).count(), 15);
    }

    /// The lines of the file (GUID-040699E3, HRFLRHEXFH0P, HRFLRHEXFH15 of Visual COBOL 2.3 Update 2).
    #[test]
    fn lines_of_the_file_guid_040699e3() {
        let p = Path::new("extfh.cfg");
        let unix = Some(false);
        let refused = |text: &str, windows| match parse(text, p, windows) {
            Err(r) => r,
            Ok(h) => panic!("{text}: {h:?}"),
        };
        // IDXFORMAT: 0 and 8 change nothing; another format is kept, with its tag, for an OPEN of an indexed file.
        assert_eq!(parse("[XFH-DEFAULT]\nIDXFORMAT=0\n\n[*.dat]\nIDXFORMAT=8\n", p, unix).unwrap().index_formats, []);
        let three = parse("[XFH-DEFAULT]\nIDXFORMAT=3\n[file1.dat]\nIDXFORMAT=17\n", p, unix).unwrap();
        assert_eq!(three.index_formats, [("XFH-DEFAULT".to_string(), "3".to_string()), ("file1.dat".to_string(), "17".to_string())]);
        assert_eq!(parse("[*.idx]\nIDXFORMAT=4\n", p, unix).unwrap().index_formats, [("*.idx".to_string(), "4".to_string())]);
        let policy = cobaltite_rules::unspecified::Policy::default();
        let open = three.refused_open("F", Directive::None, &policy).unwrap();
        assert!(open.starts_with("not supported: opening F, an indexed file, as the file handler configuration file extfh.cfg has IDXFORMAT=3 under [XFH-DEFAULT]"), "{open}");
        assert!(open.ends_with("(HRFLRHEXFH15, GUID-040699E3). Take IDXFORMAT out of the file, or set it to 0 or 8"), "{open}");
        // IDXFORMAT of the program wins over the file in Enterprise Developer and Visual COBOL (HRCDRHCDIR3N), not in Server Express (mgdirs).
        assert_eq!(three.refused_open("F", Directive::Wins, &policy), None);
        assert_eq!(Handler::default().refused_open("F", Directive::None, &policy), None);
        assert!(three.refused_open("F", Directive::Loses, &policy).unwrap().contains("the file wins over the directive IDXFORMAT, which the program has (mgdirs of Server Express)"));
        assert_eq!(Handler::default().refused_open("F", Directive::Loses, &policy), None);
        // KEYCHECK=ON against NOKEYCHECK: for all files it is not refused where it wins, and under another tag it is; where no page tells, at each tag (UFI051).
        let keys = |tag: &str| parse(&format!("[{tag}]\nKEYCHECK=ON\n"), p, unix).unwrap();
        let of = |tag: &str, of: KeyCheck| keys(tag).refused_key_check("F", of, &policy);
        assert!(["XFH-DEFAULT", "a.dat"].iter().all(|tag| of(tag, KeyCheck::Same).is_none() && of(tag, KeyCheck::Untold).unwrap().contains("(UFI051 ")));
        assert_eq!(of("XFH-DEFAULT", KeyCheck::Wins), None);
        assert!(of("a.dat", KeyCheck::Wins).unwrap().contains("has KEYCHECK=ON under [a.dat], which wins"));
        assert_eq!(three.refused_key_check("F", KeyCheck::Untold, &policy), None);
        // Of several programs the one which has least.
        assert!(Directive::None < Directive::Loses && Directive::IsZero < Directive::Untold && Directive::Untold < Directive::Wins);
        for wrong in ["IDXFORMAT=256", "IDXFORMAT=+3", "IDXFORMAT=", "IDXFORMAT=x"] {
            assert!(refused(&format!("[XFH-DEFAULT]\n{wrong}\n"), unix).ends_with("as its value is an integer from 0 to 255 (HRFLRHEXFH15)"), "{wrong}");
        }
        // Options of speed, memory and traces: any value.
        assert!(parse("[XFH-DEFAULT]\nINDEXCOUNT=64\nTRACE=ON\nSEQDATBUF=8192\n", p, None).is_ok());
        // WRITETHRU (HRFLRHEXFH26): ON or OFF, and ON under any tag is for all files.
        let through = |text: &str| parse(text, p, None).unwrap().writes_through;
        assert!(through("[XFH-DEFAULT]\nWRITETHRU=ON\n") && through("[*.dat]\nWRITETHRU=ON\n[XFH-DEFAULT]\nWRITETHRU=OFF\n"));
        assert!(!through("[XFH-DEFAULT]\nWRITETHRU=OFF\n") && !through("[XFH-DEFAULT]\nTRACE=ON\n"));
        assert!(refused("[XFH-DEFAULT]\nWRITETHRU=YES\n", None).ends_with("as WRITETHRU is ON or OFF (HRFLRHEXFH26)"));
        // Others only with their defaults.
        assert!(parse("[XFH-DEFAULT]\nSPACEFILL=ON\nKEYCHECK=ON\nLOCKTYPE=0\nFILEMAXSIZE=8\n", p, unix).is_ok());
        let spacefill = refused("[XFH-DEFAULT]\nSPACEFILL=OFF\n", unix);
        assert_eq!(
            spacefill,
            "not supported: the line \"SPACEFILL=OFF\" of the file handler configuration file extfh.cfg, as SPACEFILL is taken \
             here only with its default, ON, which is what is done here (HRFLRHEXFH1Z)"
        );
        assert!(refused("[*.dat]\nKEYCHECK=OFF\n", unix).ends_with("(HRFLRHEXFH1C)"));
        // No default.
        assert!(refused("[file1.dat]\nDATAFILE=a.dat\n", unix).ends_with("as what DATAFILE does is not done here (HRFLRHEXFH0X)"));
        // INTEROP (GUID-D5474B13): RM under any tag, ACU not, other values are ignored.
        let interop = |text: &str| parse(text, p, unix).unwrap().interop;
        assert_eq!(interop("[FOLDER:usr/files/rmfiles]\nINTEROP=RM\n[*.dat]\nINTEROP=RM\n").as_deref(), Some("FOLDER:usr/files/rmfiles"));
        assert!(["rm", "acu", "", "MF"].iter().all(|v| interop(&format!("[XFH-DEFAULT]\nINTEROP={v}\n")).is_none()));
        assert!(refused("[FOLDER:usr/files/acufiles]\nINTEROP=ACU\n", unix).ends_with("as what INTEROP=ACU does is not done here (GUID-D5474B13)"));
        let rm = parse("[*.dat]\nINTEROP=RM\n", p, unix).unwrap();
        assert_eq!(rm.refused_interop("F", FileKind::Fixed, &policy), None);
        assert_eq!(Handler::default().refused_interop("F", FileKind::Indexed, &policy), None);
        for kind in [FileKind::Varying, FileKind::Relative, FileKind::Indexed] {
            let text = rm.refused_interop("F", kind, &policy).unwrap();
            assert!(text.starts_with(&format!("not supported: opening F, {}, as the file handler configuration file extfh.cfg has INTEROP=RM under [*.dat]", kind.shown())), "{text}");
            assert!(text.contains("pp. 248 and 254") && !text.contains("UFI062"), "{text}");
        }
        for kind in [FileKind::Lines, FileKind::Printed] {
            assert!(rm.refused_interop("F", kind, &policy).unwrap().contains("(UFI062 "));
        }
        // By platform.
        assert!(parse("[XFH-DEFAULT]\nLSRECDELIM=0A\nIDXNAMETYPE=1\nLSFILETERM=OFF\n", p, unix).is_ok());
        assert!(parse("[XFH-DEFAULT]\nLSRECDELIM=0D0A\nIDXNAMETYPE=0\nLSFILETERM=ON\n", p, Some(true)).is_ok());
        assert!(refused("[XFH-DEFAULT]\nLSRECDELIM=0D0A\n", unix).ends_with("only with its default, 0A, which is what is done here (HRFLRHEXFH1I)"));
        let unknown = refused("[XFH-DEFAULT]\nLSRECDELIM=0A\n", None);
        assert!(unknown.contains("0D0A on Windows and 0A on UNIX (HRFLRHEXFH1I), and the platform is not known"), "{unknown}");
        // Names which are no options, other lines.
        assert!(refused("[XFH-DEFAULT]\nMAXFILES=2\n", unix).ends_with("as MAXFILES is no option of the file handler configuration file of Visual COBOL 2.3 (HRFLRHEXFH0P)"));
        // Before the first tag (GUID-040699E3).
        assert!(refused("SPACEFILL=ON\n", unix).ends_with("as it is before the first tag, and no page tells to which files it applies (GUID-040699E3)"));
        // IDXFORMAT 17 to 21 cannot be under [XFH-DEFAULT] (HRFLRHEXFH15).
        for n in 17..=21 {
            let text = format!("[XFH-DEFAULT]\nIDXFORMAT={n}\n");
            assert!(refused(&text, unix).ends_with("as IDXFORMAT 17 to 21 cannot be under [XFH-DEFAULT] (HRFLRHEXFH15)"), "{n}");
        }
        assert_eq!(parse("[XFH-DEFAULT]\nIDXFORMAT=16\n", p, unix).unwrap().index_formats, [("XFH-DEFAULT".to_string(), "16".to_string())]);
        // SEARCHONCREATE (HRFLRHEXFH29): ON or OFF, ON only under [XFH-DEFAULT].
        assert!(parse("[XFH-DEFAULT]\nSEARCHONCREATE=ON\n", p, unix).unwrap().search_on_create);
        assert!(!parse("[XFH-DEFAULT]\nSEARCHONCREATE=OFF\n", p, unix).unwrap().search_on_create);
        assert!(!parse("[*.dat]\nSEARCHONCREATE=OFF\n", p, unix).unwrap().search_on_create);
        assert!(refused("[*.dat]\nSEARCHONCREATE=ON\n", unix).ends_with("as SEARCHONCREATE can be set only under [XFH-DEFAULT], not for single files (HRFLRHEXFH29)"));
        assert!(refused("[XFH-DEFAULT]\nSEARCHONCREATE=YES\n", unix).ends_with("as SEARCHONCREATE is ON or OFF (HRFLRHEXFH29)"));
        // Striping (BKFHFHCNFGS008, BKFHFHCNFGS009): six options in any case; STRIPE-x never, the others at their defaults.
        assert!(parse("[test.dat]\nStriping=off\nMAXSTRIPEDIGITS=2\nmaxstripefiles=16\nMaxStripeSize=1073741824\nSTRIPENAMETYPE=0\n", p, unix).is_ok());
        assert!(refused("[test.dat]\nStriping=on\n", unix).ends_with("as Striping is taken here only with its default, OFF, which is what is done here (BKFHFHCNFGS008)"));
        assert!(refused("[test.dat]\nMAXSTRIPEDIGITS=5\n", unix).ends_with("only with its default, 2, which is what is done here (BKFHFHCNFGS008)"));
        assert!(refused("[test.dat]\nMAXSTRIPESIZE=65536\n", unix).ends_with("only with its default, 1073741824, which is what is done here (BKFHFHCNFGS008)"));
        for stripe in ["Stripe-1=dir2", "STRIPE-0=dir1,100000000", "stripe-12=dir3"] {
            let text = format!("[test.dat]\n{stripe}\n");
            assert!(refused(&text, unix).ends_with("the place of a stripe, does is not done here (BKFHFHCNFGS008)"), "{stripe}");
        }
        assert!(refused("[test.dat]\nSTRIPE-X=dir2\n", unix).contains("as STRIPE-X is no option"));
        assert!(refused("[XFH-DEFAULT]\nspacefill=ON\n", unix).contains("as spacefill is no option"));
        assert!(refused("# a comment\n", unix).ends_with("nor of comments, in this file (GUID-040699E3, HRFLRHEXFH0P)"));
        assert!(refused("[XFH-DEFAULT\n", unix).ends_with("a tag is in square brackets (GUID-040699E3)"));
    }

    /// Where the file is (BKFHFHCNFGU002 of Visual COBOL 2.3 Update 2 and 8.0; 6.1 of fhcnfg, Server Express 4.0 SP2).
    #[test]
    fn where_the_file_is_bkfhfhcnfgu002() {
        let files = |there: &'static [&'static str]| {
            move |p: &Path| {
                let p = p.to_string_lossy().replace('\\', "/");
                if there.contains(&p.as_str()) {
                    Ok(format!("# {p}"))
                } else {
                    Err(std::io::Error::from(std::io::ErrorKind::NotFound))
                }
            }
        };
        let env = |extfh: Option<&'static str>, cobdir: Option<&'static str>| {
            move |name: &str| match name {
                "EXTFH" => extfh.map(Into::into),
                "COBDIR" => cobdir.map(Into::into),
                _ => None,
            }
        };
        let at = |windows, extfh, cobdir, there: &'static [&'static str]| -> Result<Option<String>, String> {
            file(windows, &env(extfh, cobdir), &files(there)).map(|f| f.map(|(p, _)| p.to_string_lossy().replace('\\', "/")))
        };
        let both: &[&str] = &["extfh.cfg", "/cob/etc/extfh.cfg", "/my/test.cfg"];
        // EXTFH first; then on UNIX COBDIR, on Windows the current folder.
        assert_eq!(at(Some(false), Some("/my/test.cfg"), Some("/cob"), both), Ok(Some("/my/test.cfg".into())));
        assert_eq!(at(Some(false), None, Some("/cob"), both), Ok(Some("/cob/etc/extfh.cfg".into())));
        assert_eq!(at(Some(true), None, Some("/cob"), both), Ok(Some("extfh.cfg".into())));
        assert_eq!(at(Some(false), Some("/no/such.cfg"), Some("/cob"), &["extfh.cfg"]), Ok(Some("extfh.cfg".into())));
        assert_eq!(at(Some(true), None, Some("/cob"), &["/cob/etc/extfh.cfg"]), Ok(Some("/cob/etc/extfh.cfg".into())));
        assert_eq!(at(Some(false), None, None, &[]), Ok(None));
        // Without the platform, only where there are both does it matter.
        assert_eq!(at(None, None, Some("/cob"), &["/cob/etc/extfh.cfg"]), Ok(Some("/cob/etc/extfh.cfg".into())));
        let unknown = at(None, None, Some("/cob"), both).unwrap_err();
        assert!(unknown.starts_with("not supported: there are the file handler configuration files"), "{unknown}");
        assert!(unknown.contains(cobaltite_rules::Platform::HOW_TO_SET), "{unknown}");
        // A COBDIR with several paths, apart by ; on Windows, by : on UNIX, and where the platform is not known by either,
        // but for a drive letter: refused only where one of them has the file, whichever it is.
        let lists: [(Option<bool>, &str, [&'static [&'static str]; 2]); 5] = [
            (Some(true), "c:/a;c:/b", [&["c:/a/etc/extfh.cfg"], &["c:/b/etc/extfh.cfg"]]),
            (Some(false), "/a:/b", [&["/a/etc/extfh.cfg"], &["/b/etc/extfh.cfg"]]),
            (None, "/a:/b", [&["/a/etc/extfh.cfg"], &["/b/etc/extfh.cfg"]]),
            (None, "c:/a;c:/b", [&["c:/a/etc/extfh.cfg"], &["c:/b/etc/extfh.cfg"]]),
            (None, "c:/a:c:/b", [&["c:/a/etc/extfh.cfg"], &["c:/b/etc/extfh.cfg"]]),
        ];
        for (windows, list, files) in lists {
            assert_eq!(at(windows, None, Some(list), &[]), Ok(None), "{list}");
            assert_eq!(at(windows, None, Some(list), &["extfh.cfg"]), Ok(Some("extfh.cfg".into())), "{list}");
            for there in files {
                let several = at(windows, None, Some(list), there).unwrap_err();
                let told = format!("not supported: COBDIR has several paths, {list}, and there is {}, but no page tells", there[0]);
                assert!(several.starts_with(&told) && several.ends_with(": name it in EXTFH"), "{several}");
                // EXTFH comes first.
                let named: &[&str] = &["/my/test.cfg", there[0]];
                let named: &'static [&'static str] = Box::leak(named.to_vec().into_boxed_slice());
                assert_eq!(at(windows, Some("/my/test.cfg"), Some(list), named), Ok(Some("/my/test.cfg".into())), "{list}");
            }
        }
        // On Windows the one in the current folder comes before COBDIR, on UNIX after it.
        assert_eq!(at(Some(true), None, Some("c:/a;c:/b"), &["extfh.cfg", "c:/b/etc/extfh.cfg"]), Ok(Some("extfh.cfg".into())));
        assert!(at(Some(false), None, Some("/a:/b"), &["extfh.cfg", "/b/etc/extfh.cfg"]).is_err());
        // Quotes around a path, and a name which can be none, stop nothing where there is no such file.
        let quoted = "\"c:/my a\";\"c:/b\"";
        for windows in [Some(true), None] {
            assert_eq!(at(windows, None, Some(quoted), &[]), Ok(None));
            assert!(at(windows, None, Some(quoted), &["c:/b/etc/extfh.cfg"]).unwrap_err().contains("and there is c:/b/etc/extfh.cfg, but"));
        }
        // One path alone in quotes: the same, and a file which is there counts.
        for windows in [Some(true), None] {
            assert_eq!(at(windows, None, Some("\"c:/my a\""), &[]), Ok(None));
            assert_eq!(at(windows, None, Some("\"c:/my a\""), &["c:/my a/etc/extfh.cfg"]), Ok(Some("c:/my a/etc/extfh.cfg".into())));
        }
        assert_eq!(at(Some(false), None, Some("\"/a\""), &["/a/etc/extfh.cfg"]), Ok(None));
        let no_file_here = |p: &Path| {
            let kind = if p == Path::new("extfh.cfg") { std::io::ErrorKind::NotFound } else { std::io::ErrorKind::InvalidFilename };
            Err(std::io::Error::from(kind))
        };
        let list = |name: &str| (name == "COBDIR").then(|| "c:/a\"b;c:/c".into());
        assert_eq!(file(Some(true), &list, &no_file_here), Ok(None));
        let alone = |name: &str| (name == "COBDIR").then(|| "c:/a\"b".into());
        assert_eq!(file(Some(true), &alone, &no_file_here), Ok(None));
        // An empty path is the current folder.
        assert_eq!(folders_of_cobdir(";d:\\cobol", Some(true)), [".", "d:\\cobol"]);
        assert!(at(Some(true), None, Some(";c:/a"), &["./etc/extfh.cfg"]).is_err());
        assert_eq!(at(None, None, Some("c:/cob"), &["c:/cob/etc/extfh.cfg"]), Ok(Some("c:/cob/etc/extfh.cfg".into())));
        assert_eq!(at(Some(true), None, Some("c:/cob"), &["c:/cob/etc/extfh.cfg"]), Ok(Some("c:/cob/etc/extfh.cfg".into())));
    }
}
