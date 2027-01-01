//! The dialects of COBOL which the grammar files tell apart.
//!
//! One grammar covers all dialects. `%only(MF GC)` before a part of it says
//! that only these dialects have that syntax, `%except(IBM)` that all but
//! these have it. `ISO<2002` in a mark are the versions before that one, and
//! `ISO>=2002` that one and later. The parser accepts everything, whatever the dialect, and
//! keeps track of what it met (`cobaltite_core::parse::Parse::dialect_uses`), so
//! that others can object to it. Only words which the source defines as names are not
//! taken for the start of such syntax, see [`Dialect::names`].
//!
//! Syntax without a mark is syntax which all dialects have, or of which we do
//! not know who lacks it.
//!
//! `OSVS`, `DOSVS` and `VSC2` in a mark are Micro Focus with that directive set, and
//! `VSC2<3` with `VSC2"1"` or `VSC2"2"`. They say that it has the syntax, in `%except`
//! too: `%except(IBM MF OSVS)` is all but IBM and Micro Focus, which has it with OSVS.
//! `PROGIDCOMMENT` and `NOPROGIDCOMMENT` are Micro Focus with PROGID-COMMENT and without it,
//! `MS` with MS"1" or MS"2" (`MS>=2` with MS"2"), the syntax of Microsoft COBOL (HRLHLHDMSO01),
//! `DG` with DG, that of Data General Interactive COBOL (HRLHLHDDGI01), and `BS2000` with BS2000,
//! which DIALECT"BS2000" sets, that of Siemens BS2000 COBOL (HRLHLHDSNI01).
//! The words which such syntax needs are only reserved with these directives, and
//! syntax which needs a word is only there where it is reserved: the notation of the
//! Language Reference of Visual COBOL 8.0 (HRLHLHNOTN) says so.
//!
//! `FLAGOSVS`, `FLAGDOSVS` and `FLAGVSC2` in a mark are Micro Focus with FLAG"OSVS", FLAG"DOSVS"
//! or FLAG"VSC2" and FLAGAS"S" or "E", which makes what that dialect lacks an error; DIALECT"OSVS"
//! and the like set both (HRCDRHCDIRBA, BB, BC). They take the syntax away, in `%only` too. Where
//! they are comes from the boxes of the Language Reference of Enterprise Developer 11.0, whose
//! icons tell the dialects which have what is boxed; what has no box is of the standard of 1974,
//! which all have (HRLHLHNOTN). An icon OSVS stands for DOS/VS COBOL too, which is OS/VS COBOL
//! but for the special register COM-REG (HRLHLHDDVS01), and ANS85 for VS COBOL II, as the
//! notation says, with the limits of its releases 1.0 and 2.0 (HRCDRHCDIR76) as `FLAGVSC2<2` and `FLAGVSC2<3`.
//!
//! `ICONANS85`, `ICONMF` and the like are the icons of that box themselves, for FLAG of the other
//! dialects which have icons (see `ICON_DIALECTS`). They name no dialect, so a mark with only
//! them, as `%except(ICONOSVS ICONVSC2)`, is there for all and only FLAG takes it away. An icon may
//! name levels of Micro Focus, where the boxes of 3.0 to 5.0 differ: `ICONISO2002>=21` is an icon of
//! the box from level 21 on.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::{Arc, LazyLock, Mutex};

use cobaltite_cobol::{Extensions, FirstFolder, Later, NameCase, PathsOrder};
use std::path::PathBuf;
use cobaltite_cobol::sources::{Characters, CompilerDirectives, DebuggingPlace, DebuggingReach, ProgramArea, SourceFormat, Tabs};
use cobaltite_core::data::{self, tokens, Data, DialectMark, DialectUse, Tag, TokenRef};
use cobaltite_core::grammar::Grammars;
use cobaltite_core::names::Names;
use cobaltite_core::parse::Comments;
use cobaltite_core::trees::Tree;
pub use cobaltite_rules::directives::Directives;
use cobaltite_rules::releases;
pub use cobaltite_rules::{Platform, Rules, Word};

/// What programs are compiled to, as far as the sources can ask for it: see
/// [`Dialect::predefined`]. Running them, as the interpreter does, counts as native code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeTarget {
    #[default]
    Native,
    /// Java, for the JVM.
    Jvm,
}

/// A dialect, or a version of one: the name it has in grammar files, and what
/// it stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dialect {
    pub name: &'static str,
    pub title: &'static str,
    /// The versions which are told apart, oldest first. Often none.
    pub versions: &'static [&'static str],
    /// The version this is, one of `versions`; the latest unless asked for
    /// another. `None` if there are none.
    pub version: Option<&'static str>,
    /// Words which are reserved otherwise than by the dialect, see [`Dialect::with_words`].
    pub words: Option<&'static BTreeMap<String, Word>>,
    /// The directives of Micro Focus which change its reserved words.
    pub word_directives: WordDirectives,
    /// The list of reserved words of cobc which is used in place of that of GnuCOBOL, as with
    /// `-freserved-words`; see [`Dialect::with_rules`].
    pub list: Option<&'static str>,
    /// The directives of Micro Focus from outside the source, which `word_directives` has
    /// taken, and where the files which `DIRECTIVES` and `USE` in `$SET` name are found; see
    /// [`Dialect::with_outside`].
    pub outside: Option<&'static Directives>,
    /// The version of Pro*COBOL whose SQL strict mode checks (`--sql oracle:8.0.5`), one of
    /// [`crate::pro_cobol::VERSIONS`], [`crate::pro_cobol::LATEST`] for `--sql oracle`; `None` if the
    /// precompiler is not that of Oracle, when its pseudotypes are reported. See [`Dialect::with_pro_cobol`].
    pub pro_cobol: Option<&'static str>,
    /// The options of Pro*COBOL from outside the sources which strict mode follows; see
    /// [`Dialect::with_pro_cobol_options`].
    pub pro_cobol_options: crate::pro_cobol::Options,
    /// Whether the precompiler is OpenESQL (`--sql openesql`), whose keywords strict mode reports as
    /// names in SQL; see [`crate::open_esql`] and [`Dialect::with_open_esql`].
    pub open_esql: bool,
    /// Whether the precompiler is that of Db2 (`--sql db2`), which allows no COPY statement in a block; see [`Dialect::with_db2`].
    pub db2: bool,
    /// Where it runs, which some defaults of Micro Focus depend on (`platform` of the rules); `None` if it is not
    /// known. See [`Dialect::with_rules`].
    pub platform: Option<Platform>,
    /// Whether strict mode checks the layout of the source too, not only its syntax; see
    /// [`Dialect::without_layout_checks`].
    pub layout_checks: bool,
    /// Whether a lone CR ends a line of its sources too: in a dialect of Micro Focus whose USR001 the policy accepts
    /// (T0411, GUID-69AC447D); see [`Dialect::with_unspecified`]. The reader and the parser read with it
    /// (`cobaltite_core::sources::line_endings::set_thread_cr_ends_lines`).
    pub cr_ends_lines: bool,
    /// The levels which the policy gives the points of the BASIS mechanism of Micro Focus, met while the lines are
    /// read (T0484); see [`Dialect::with_unspecified`].
    pub basis_levels: BasisLevels,
    /// The same for the points of [`CONDITION_POINTS`].
    pub condition_levels: [cobaltite_rules::unspecified::Level; CONDITION_POINTS.len()],
}

/// The levels of the points of behaviour no manual settles which the BASIS mechanism of Micro Focus meets before
/// any rules, while its preprocessing edits the subject program (T0484, docs/using/input/README.md#the-basis-mechanism):
/// those of [`BASIS_POINTS`], in their order, each `refuse` unless the policy says otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BasisLevels(pub [cobaltite_rules::unspecified::Level; BASIS_POINTS.len()]);

/// The points of conditional compilation of Micro Focus, which are met while the lines are read, and that of REPLACE in EXEC SQL.
pub const CONDITION_POINTS: [&str; 4] = ["USR011", "USR013", "USR014", "UDI031"];

/// The points of [`BasisLevels`].
pub const BASIS_POINTS: [&str; 9] = ["UDI069", "USR003", "USR004", "USR005", "USR006", "USR007", "USR008", "USR009", "USR010"];

impl BasisLevels {
    pub const REFUSE: BasisLevels = BasisLevels([cobaltite_rules::unspecified::Level::Refuse; BASIS_POINTS.len()]);

    /// The level of `code`, one of [`BASIS_POINTS`]; `refuse` for any other.
    pub fn of(&self, code: &str) -> cobaltite_rules::unspecified::Level {
        BASIS_POINTS.iter().position(|c| *c == code).map_or(cobaltite_rules::unspecified::Level::Refuse, |i| self.0[i])
    }
}

/// The directives of Micro Focus which change its reserved words, by the table of Visual
/// COBOL 8.0 (HRLHLHARES01U005), which tells for each word which directives reserve it.
/// MF reserves the words of Micro Focus itself, of the level which is the version of the
/// dialect (HRCDRHCDIR4E); ANS85 those of the standard of 1985 (HRCDRHCDIR18); both are on by
/// default. OSVS, DOSVS and VSC2 reserve the words of OS/VS COBOL, DOS/VS COBOL and VS COBOL
/// II, and are off by default (HRCDRHCDIR4Y, 8N, 76); so are COBOL370, ENTCOBOL, MVS, OS390,
/// SAA, ISO2002, BS2000, XOPEN and MS, with the columns C370, ENT, MVS, OS390, SAA, I2, BS, XO and MS of
/// the table (HRCDRHCDIR8L, 9D, 8Y, 91, 97, 3V, 1K, 7E; 4H of Visual COBOL 8.0). DG reserves no words, as the
/// chapter on Data General Interactive COBOL tells (HRLHLHDDGI01); the key of the table names no directive for
/// its column DG. The words of the standard of 1974 need no
/// directive, as the table says. The level of MF only changes the words of Micro Focus itself
/// (HRCDRHCDIR4E), so those of the standards count at every level: at levels before 7 the table
/// gives some words of the standard of 1985, such as BINARY, to ANS85 alone, and ANS85 is on by
/// default and with DIALECT"MF" (HRCDRHCDIR18, B7). At the last level MF has them all anyway.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WordDirectives {
    /// NOMF.
    pub no_mf: bool,
    /// NOANS85.
    pub no_ans85: bool,
    pub osvs: bool,
    pub dosvs: bool,
    /// The level, 1 to 4.
    pub vsc2: Option<u8>,
    /// The level of COBOL370, 1 or 2.
    pub cobol370: Option<u8>,
    pub entcobol: bool,
    pub mvs: bool,
    pub os390: bool,
    /// The level of SAA, 1 or 2.
    pub saa: Option<u8>,
    pub iso2002: bool,
    pub bs2000: bool,
    pub xopen: bool,
    /// The level of MS, 1 or 2; IBM-MS and PC1 are MS"1" (HRCDRHCDIR4H of Visual COBOL 8.0, 3L, 52).
    pub ms: Option<u8>,
    /// DG, the syntax of Data General Interactive COBOL rev 1.30 (HRCDRHCDIR2O); it reserves no
    /// words (HRLHLHDDGI01).
    pub dg: bool,
    /// PREPROCESS"window1", the window syntax of ACUCOBOL-GT (BKUIUIWNSYS002 of Visual COBOL 11.0).
    pub window1: bool,
    /// COLOR given to that preprocessor, before ENDP, which adds `WITH COLOR` and reserves COLOR
    /// (BKUIUIWNSYS003F003, BKUIUIWNSYS004).
    pub window1_color: bool,
    /// PREPROCESS(PREXML), the XML syntax of Micro Focus (BKDIDIXMLOS002, HRLHLHXMLS16 of Visual
    /// COBOL 11.0).
    pub prexml: bool,
    /// PREPROCESS(BASIS): the BASIS mechanism, with BASIS, INSERT and DELETE (VXx5lDb2L5_aJr7hhpO9UQ
    /// of Visual COBOL 12.0, General Rules; HRLHLHCOMP0C to 0F).
    pub basis: bool,
    /// LIBRARIAN, 1 or 2: -INC is taken; with 1 it is ignored, with 2 the file is included
    /// (HRCDRHCDIR8W; HRLHLHCOMP0H). Without a level it is 2.
    pub librarian: Option<u8>,
    /// PANVALET, 1 or 2: ++INCLUDE is taken; with 1 it is ignored, with 2 the file is included
    /// (HRCDRHCDIR93; HRLHLHCOMP0I). Without a level it is 2.
    pub panvalet: Option<u8>,
    /// NOPANVALET-INCLUDES-IN-COMMENTS: ++INCLUDE in a comment line is not done. Its default is
    /// PANVALET-INCLUDES-IN-COMMENTS, which needs PANVALET (GUID-5E14B067 of Visual COBOL 11.0).
    pub no_panvalet_in_comments: bool,
    /// TRUNCINC: the names of ++INCLUDE are cut to so many characters, 8 to 255; its default is
    /// TRUNCINC"10", `None` is NOTRUNCINC (HRCDRHCDIRCC).
    pub inc_names: Option<u8>,
    /// INC-FORMAT"MAINFRAME": a period in the names of -INC and ++INCLUDE is part of a
    /// superset.subset name of the mainframe; its default "PC" takes it for an extension
    /// (GUID-EDF17D22 of Visual COBOL 11.0).
    pub inc_format_mainframe: bool,
    /// MF-OO: at levels up to 12 the words of object orientation are reserved only with it (the
    /// tables of Object COBOL 4.1, Net Express 3.0 and 4.0, `lrares`: "MFOO Word reserved as part of
    /// OO syntax when MFOO directive used"; the directive MF-OO, default NOMF-OO, in cyadir of Object
    /// COBOL 4.1). These words are those marked `OO` in the files of `words/mf`.
    pub mf_oo: bool,
    /// PROGID-COMMENT, by which PROGRAM-ID is of its format 1, a comment entry after the program name, and not
    /// of format 2, with the attributes (HRCDRHCDIR94; HRLHLHPDFX02 of Enterprise Developer 11.0). DIALECT"MF"
    /// (from level 12 on) and "ANS85" set NOPROGID-COMMENT (HRCDRHCDIRB7, B0).
    pub progid_comment: bool,
    /// The level of MF or MFLEVEL, whose words are reserved in place of those of the version
    /// of the dialect. The table tells for each word of Micro Focus the level which reserves it,
    /// and the levels add up (HRLHLHARES01U005).
    pub mf_level: Option<u8>,
    /// The dialect of FLAG, one of [`FLAG_DIALECTS`]: what it does not have is flagged (cyadir of
    /// Object COBOL 4.1).
    pub flag: Option<&'static str>,
    /// The severity of FLAGAS: `S` and `E` make the flags errors.
    pub flag_as: Option<char>,
    /// FLAGSTD: the levels and optional modules of the standard of 1985 which are not flagged,
    /// and whether its obsolete elements are (HRCDRHCDIR3E). FLAGAS makes these flags errors too.
    pub flag_std: Option<Standard85>,
    /// TRUNCCOPY: the names of copybooks are cut to so many characters, from 8 to 255
    /// (HRCDRHCDIR9A). It changes no words, but is set as these are, also by DIALECT.
    pub copy_names: Option<u8>,
    /// OLDCOPY: COPY in an entry of level 01 or 77 as the standard of 1968 has it (HRCDRHCDIR90). Its default is NOOLDCOPY,
    /// which each list of DIALECT has from level 12 on.
    pub old_copy: bool,
    /// COPYEXT: the extensions tried in turn for the name of a copybook without one, `""` for none, in
    /// upper case and as written, with commas (HRCDRHCDIR27). `None` for its default, which is
    /// another on Windows than on UNIX; DIALECT"RM" sets `,cbl,CBL`.
    pub copy_extensions: Option<&'static str>,
    /// COPYSEARCH: `"MF"`, `"RM"` or `"RM-EXPANDED"`, in upper case, where a copybook is looked for
    /// first, the folder of the source or the current one (GUID-FBE3DF53). `None` for its default,
    /// "MF"; DIALECT"RM" sets "RM".
    pub copy_search: Option<&'static str>,
    /// COPYPATH: the folders which the compiler looks in for copybooks in place of those of COBCPY
    /// (HRCDRHCDIRCQ), as written, or NOCOPYPATH. `None` for its default, `COPYPATH($COBCPY)`.
    /// Not a word directive, and DIALECT does not set it. See [`Dialect::copy_later`].
    pub copy_path: Option<CopyPath>,
    /// COPYDIR, from 11.0 on: the folders of the list, a line each, as written; NOCOPYDIR empties it (nge1742953117033). As
    /// COPYPATH no word directive. See [`Dialect::copy_later`].
    pub copy_dirs: &'static str,
    /// FOLD-COPY-NAME: converts the text and library names of COPY, words or literals, to this
    /// case before it looks for the copybook (HRCDRHCDIR3G; cyadir of Server Express 4.0 SP2).
    /// `None` for NOFOLD-COPY-NAME, its default; the DIALECT sets of the mainframe dialects have
    /// FOLDCOPYNAME"UPPER".
    pub fold_copy_name: Option<FoldCase>,
    /// COMS85: the syntax which the standard of 1985 added to the communication module, which
    /// the chapter of it in the Language Reference - Additional Topics marks ANS85 (atcomm of
    /// Server Express 4.0 SP2; cyadir).
    pub coms85: bool,
    /// ILGEN, DOTNET and JVMGEN: the source is compiled to .NET or JVM code, and the words of managed COBOL
    /// are reserved (HRCDRHCDIRBL, HRCDRHCDIRCR, GUID-A042F670; `words/MF-MANAGED.txt`). ILGEN sets DOTNET.
    /// ILGEN and DOTNET are "supported for .NET COBOL only", where ILGEN"MAIN" is the default from 2.3
    /// Update 2 on (NOILGEN up to 2.3 Update 1); NODOTNET and NOJVMGEN are the defaults of the others. None
    /// is allowed in $SET, so a source does not tell which it is. No page says what NOILGEN and NODOTNET do
    /// to the other: here NOILGEN takes back ILGEN with the DOTNET it set, not a DOTNET of its own, and
    /// NODOTNET takes back both.
    pub ilgen: bool,
    pub dotnet: bool,
    pub jvmgen: bool,
}

/// What COPYPATH of Micro Focus gives (HRCDRHCDIRCQ).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyPath {
    /// `COPYPATH"list-of-directories"`: the folders by [`copy_path_folders`].
    Listed(&'static str),
    /// NOCOPYPATH.
    No,
}

/// The folders of `COPYPATH"list-of-directories"`: "Separate the directories with semicolons. Enclose a
/// path which has spaces in quotes" (HRCDRHCDIRCQ); on UNIX with colons too, from 10.0 on (avm1743378378012_1 of 10.0, mtq1742953117195_1 of 11.0 and 12.0).
/// An empty one, a colon elsewhere, and an environment variable, which the page says cannot be a parameter, cobaltite-rules refuses
/// (`options.rs`).
pub fn copy_path_folders(list: &str, version: Option<&str>, platform: Option<Platform>) -> Vec<PathBuf> {
    cobaltite_rules::directives::copy_path_parts(list, version, platform)
        .0
        .into_iter()
        .map(str::trim)
        .map(|f| f.strip_prefix('"').and_then(|f| f.strip_suffix('"')).or_else(|| f.strip_prefix('\'').and_then(|f| f.strip_suffix('\''))).unwrap_or(f))
        .filter(|f| !f.is_empty())
        .map(PathBuf::from)
        .collect()
}

/// The case to which FOLD-COPY-NAME of Micro Focus converts the names of copybooks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoldCase {
    Upper,
    Lower,
}

/// The dialects which FLAG takes (cyadir of Object COBOL 4.1; HRCDRHCDIRB3, B5, B6 and B9 of
/// Visual COBOL 11.0 for COBOL370, ENTCOBOL, ISO2002 and OS390; HRCDRHCDIR39 of Visual COBOL 8.0
/// and 11.0, which adds BS2000 and MVS, and says that DG, RM and MS are not taken).
const FLAG_DIALECTS: &[&str] = &["MF", "ANS74", "ANS85", "SAA", "VSC2", "OSVS", "DOSVS", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "BS2000", "MVS"];

/// The icons on the boxes of the Language Reference which each dialect of FLAG has (HRLHLHNOTN
/// of Enterprise Developer 11.0): what is not in a box is of the standard of 1974, which all
/// have; ANS85 is in all of them; COBOL/370, OS/390 and Enterprise COBOL have all of VS COBOL
/// II, each the one before it, and what has its own icon. "Developing solely for your COBOL
/// environment you can use any feature" (lrfrnt of Net Express 4.0, HRLHLHNOTN), so MF has all.
/// OSVS, DOSVS and VSC2 are not here: their marks say what they lack. ANS74 has no icon, as
/// what is not in a box is of its standard, so all that is boxed is flagged. SAA, BS2000 and MVS
/// have no icons and are not here: what FLAG flags for them, the Language Reference does not tell.
const ICON_DIALECTS: &[(&str, &[&str])] = &[
    ("ANS74", &[]),
    ("ANS85", &["ANS85"]),
    ("COBOL370", &["ANS85", "VSC2", "COB370"]),
    ("OS390", &["ANS85", "VSC2", "COB370", "OS390"]),
    ("ENTCOBOL", &["ANS85", "VSC2", "COB370", "OS390", "ENT"]),
    ("ISO2002", &["ANS85", "ISO2002"]),
    ("MF", ICONS),
];

/// The levels of the modules of the standard of 1985 (ANSI X3.23-1985, 1.4 and 2): Nucleus,
/// Sequential, Relative and Indexed I-O, Inter-Program Communication, Sort-Merge, Source Text
/// Manipulation, and the optional modules Report Writer, Communication, Debug and Segmentation.
/// Sort-Merge and Report Writer have level 1 alone. Level 2 of a module has all of level 1.
pub const STD_UNITS: &[&str] = &[
    "NUC1", "NUC2", "SEQ1", "SEQ2", "REL1", "REL2", "INX1", "INX2", "IPC1", "IPC2", "SRT1", "STM1", "STM2", "RPW1", "COM1", "COM2", "DEB1", "DEB2",
    "SEG1", "SEG2",
];

/// What FLAGSTD does not flag (HRCDRHCDIR3E): one subset of the standard of 1985, the levels of
/// optional modules, and `O`, by which it flags the obsolete elements too. The subsets are those
/// of 1.5.1 of ANSI X3.23-1985: the minimum subset is level 1 of the Nucleus, Sequential I-O and
/// Inter-Program Communication; the intermediate one level 1 of all required modules; the high
/// one level 2 of them, and level 1 of Sort-Merge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standard85 {
    /// `M`, `I` or `H`.
    pub subset: char,
    /// The levels of the optional modules: `C1`, `C2`, `D1`, `D2`, `S1`, `S2` and `R`.
    pub optional: [Option<u8>; 4],
    pub obsolete: bool,
}

impl Standard85 {
    /// From the string of FLAGSTD: one of `M`, `I` and `H`, at most one level of each optional
    /// module, and `O`, in any order. `None` if it is not such a string.
    pub fn new(text: &str) -> Option<Standard85> {
        let (mut subset, mut optional, mut obsolete) = (None, [None; 4], false);
        for part in text.split_whitespace().map(str::to_ascii_uppercase) {
            match part.as_str() {
                "M" | "I" | "H" if subset.is_none() => subset = part.chars().next(),
                "R" if optional[0].is_none() => optional[0] = Some(1),
                "O" if !obsolete => obsolete = true,
                _ => {
                    let mut chars = part.chars();
                    let first = chars.next()?;
                    let module = ['R', 'C', 'D', 'S'].iter().position(|m| *m == first)?;
                    let level = chars.as_str().parse::<u8>().ok().filter(|l| module > 0 && (1..=2).contains(l))?;
                    optional[module].is_none().then_some(())?;
                    optional[module] = Some(level);
                }
            }
        }
        Some(Standard85 { subset: subset?, optional, obsolete })
    }

    /// Whether the level of a module, one of [`STD_UNITS`], is not flagged.
    pub fn has(&self, unit: &str) -> bool {
        let (module, level) = unit.split_at(3);
        let level: u8 = level.parse().unwrap_or(9);
        let top = match (module, self.subset) {
            ("NUC" | "SEQ" | "IPC", 'M' | 'I') | ("REL" | "INX" | "SRT" | "STM", 'I') | ("SRT", 'H') => Some(1),
            ("NUC" | "SEQ" | "REL" | "INX" | "IPC" | "STM", 'H') => Some(2),
            ("RPW", _) => self.optional[0],
            ("COM", _) => self.optional[1],
            ("DEB", _) => self.optional[2],
            ("SEG", _) => self.optional[3],
            _ => None,
        };
        top.is_some_and(|t| level <= t)
    }
}

impl std::fmt::Display for Standard85 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut parts = vec![self.subset.to_string()];
        for (module, level) in ["R", "C", "D", "S"].iter().zip(self.optional) {
            match (*module, level) {
                ("R", Some(_)) => parts.push("R".into()),
                (m, Some(l)) => parts.push(format!("{m}{l}")),
                _ => {}
            }
        }
        if self.obsolete {
            parts.push("O".into());
        }
        write!(f, "{}", parts.join(" "))
    }
}

/// The icons of HRLHLHNOTN; ROCKET is written MF.
const ICONS: &[&str] = &["ANS85", "OSVS", "VSC2", "COB370", "OS390", "ENT", "XOPEN", "ISO2002", "MF", "NET", "JVM"];

/// The defaults of COPYEXT (HRCDRHCDIR27 of Visual COBOL 11.0: "cbl,CPY" on Windows, ",cbl,cpy"
/// on UNIX, the latter also in cyadir of Server Express 4.0 SP2). On UNIX names match in their
/// case, which is why programs from the mainframe need "both upper and lower case extensions"
/// there.
const WINDOWS_COPYEXT: &str = "CBL,CPY";

/// The names which IBM tries for a copybook named by a word in the z/OS UNIX shell, in this
/// order, `""` for the name itself (p. 440 of the Programming Guide of Enterprise COBOL 6.4).
const IBM_COPY_EXTENSIONS: [&str; 7] = ["cpy", "CPY", "cbl", "CBL", "cob", "COB", ""];
const UNIX_COPYEXT: &str = ",cbl,cpy";

/// Text kept for as long as the program runs, once for each.
fn interned(text: &str) -> &'static str {
    static KEPT: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(k) = kept.iter().find(|k| **k == text) {
        return k;
    }
    let new: &'static str = Box::leak(text.to_string().into_boxed_str());
    kept.push(new);
    new
}

impl WordDirectives {
    const NONE: WordDirectives = WordDirectives {
        no_mf: false,
        no_ans85: false,
        osvs: false,
        dosvs: false,
        vsc2: None,
        cobol370: None,
        entcobol: false,
        mvs: false,
        os390: false,
        saa: None,
        iso2002: false,
        bs2000: false,
        xopen: false,
        ms: None,
        dg: false,
        window1: false,
        window1_color: false,
        prexml: false,
        basis: false,
        librarian: None,
        panvalet: None,
        no_panvalet_in_comments: false,
        inc_names: Some(10),
        inc_format_mainframe: false,
        mf_oo: false,
        progid_comment: false,
        mf_level: None,
        flag: None,
        flag_as: None,
        flag_std: None,
        copy_names: None,
        old_copy: false,
        copy_extensions: None,
        copy_search: None,
        copy_path: None,
        copy_dirs: "",
        fold_copy_name: None,
        coms85: false,
        ilgen: false,
        dotnet: false,
        jvmgen: false,
    };

    /// The dialect of FLAG, if its flags are errors: then the compiler does not take what that
    /// dialect does not have.
    pub fn flags_errors(&self) -> Option<&'static str> {
        self.flag.filter(|_| matches!(self.flag_as, Some('S' | 'E')))
    }

    /// What `$SET` with this text after `SET` does. OSVS sets NODOSVS and DOSVS
    /// sets NOOSVS, as `DIALECT"OSVS"` and `DIALECT"DOSVS"` show; VSC2 without a level is
    /// `VSC2"4"`. VSC2"3", VSC2"4", COBOL370, ENTCOBOL, MVS, OS390 and SAA"2" set ANS85
    /// (HRCDRHCDIR18, 76). DIALECT sets those which the list of the dialect names in the version of the
    /// product, `None` for the latest (`cobaltite_rules::options::micro_focus_dialect_at`): HRCDRHCDIRB0 to BC, and
    /// GUID-890698BF-7D91-41D2-AFF6-356B10298198 for DOSVS. An earlier setting of what it does not name stays: DIALECT sets
    /// "some other directives", "to a value that overrides ... any value to which you have the directives" (HRCDRHCDIR0X).
    /// Not known are the words of the levels of MF after 22.
    fn set(mut self, text: &str, version: Option<&str>) -> WordDirectives {
        let parts = set_parts(text);
        // Between PREPROCESS and ENDP the directives are for the preprocessor (HRCDRHCDIR56).
        let mut in_preprocessor = false;
        for (i, part) in parts.iter().enumerate() {
            let SetPart::Name(name) = part else { continue };
            // The name of a constant (HRCDRHCDIR24), not a directive.
            if i > 0 && parts[i - 1] == SetPart::Name("CONSTANT".to_string()) {
                continue;
            }
            if in_preprocessor {
                match name.as_str() {
                    "ENDP" => in_preprocessor = false,
                    "COLOR" if self.window1 => self.window1_color = true,
                    _ => {}
                }
                continue;
            }
            // A parameter can be in parentheses in place of quotes (HRCDRHCDIR0X).
            let text = match parts.get(i + 1) {
                Some(SetPart::Text(t) | SetPart::Parenthesized(t)) => Some(t.as_str()),
                Some(SetPart::Other) => continue,
                _ => None,
            };
            match (name.as_str(), text) {
                ("PREPROCESS" | "P", Some(preprocessor)) => {
                    in_preprocessor = true;
                    if preprocessor.eq_ignore_ascii_case("window1") {
                        self.window1 = true;
                    }
                    if preprocessor.eq_ignore_ascii_case("prexml") {
                        self.prexml = true;
                    }
                    if preprocessor.eq_ignore_ascii_case("basis") {
                        self.basis = true;
                    }
                }
                ("NOPREPROCESS" | "NOP", _) => (self.window1, self.window1_color, self.prexml, self.basis) = (false, false, false, false),
                // Without a level LIBRARIAN is LIBRARIAN"2", PANVALET PANVALET"2" (HRCDRHCDIR8W, 93).
                ("LIBRARIAN", None) => self.librarian = Some(2),
                ("LIBRARIAN", Some(level)) => self.librarian = level.parse().ok().filter(|l| (1..=2).contains(l)).or(self.librarian),
                ("NOLIBRARIAN", _) => self.librarian = None,
                ("PANVALET", None) => self.panvalet = Some(2),
                ("PANVALET", Some(level)) => self.panvalet = level.parse().ok().filter(|l| (1..=2).contains(l)).or(self.panvalet),
                ("NOPANVALET", _) => self.panvalet = None,
                ("PANVALET-INCLUDES-IN-COMMENTS" | "PANVALETINCLUDESINCOMMENTS", _) => self.no_panvalet_in_comments = false,
                ("NOPANVALET-INCLUDES-IN-COMMENTS" | "NOPANVALETINCLUDESINCOMMENTS", _) => self.no_panvalet_in_comments = true,
                ("TRUNCINC", Some(length)) => self.inc_names = length.parse().ok().filter(|l| *l >= 8).or(self.inc_names),
                ("NOTRUNCINC", _) => self.inc_names = None,
                ("INC-FORMAT" | "INCFORMAT", Some(format)) if format.eq_ignore_ascii_case("MAINFRAME") => self.inc_format_mainframe = true,
                ("INC-FORMAT" | "INCFORMAT", Some(format)) if format.eq_ignore_ascii_case("PC") => self.inc_format_mainframe = false,
                // LANGLEVEL is the name since Visual COBOL 11.0; MF and MFLEVEL still work
                // (HRCDRHCDIR4E).
                ("MF" | "MFLEVEL" | "LANGLEVEL", Some(level)) => {
                    self.no_mf = false;
                    // Levels of which the words are known; another changes nothing.
                    self.mf_level = level.parse().ok().filter(|l| (1..=24).contains(l)).or(self.mf_level);
                }
                // MF"10" where its page says so (cyadir), else the words of the release; what else it does, and where that is not
                // told, is in `Settings` of cobaltite-rules.
                ("MF" | "MFLEVEL" | "LANGLEVEL", None) => {
                    let (level, is_told) = cobaltite_rules::options::mf_alone(version);
                    (self.no_mf, self.mf_level) = (false, is_told.then_some(level));
                }
                ("NOMF" | "NOMFLEVEL" | "NOLANGLEVEL", _) => self.no_mf = true,
                // "MF-OO sets MF immediately" (cyadir of Object COBOL 4.1); the tables call it MFOO.
                ("MF-OO" | "MFOO", _) => (self.mf_oo, self.no_mf) = (true, false),
                ("NOMF-OO" | "NOMFOO", _) => self.mf_oo = false,
                ("ANS85", _) => self.no_ans85 = false,
                ("NOANS85", _) => self.no_ans85 = true,
                ("OSVS", _) => (self.osvs, self.dosvs) = (true, false),
                ("NOOSVS", _) => self.osvs = false,
                ("COMS85", _) => self.coms85 = true,
                ("NOCOMS85", _) => self.coms85 = false,
                ("ILGEN", _) => self.ilgen = true,
                ("NOILGEN", _) => self.ilgen = false,
                ("DOTNET", _) => self.dotnet = true,
                ("NODOTNET", _) => (self.ilgen, self.dotnet) = (false, false),
                ("JVMGEN", _) => self.jvmgen = true,
                ("NOJVMGEN", _) => self.jvmgen = false,
                ("DOSVS", _) => (self.osvs, self.dosvs) = (false, true),
                ("NODOSVS", _) => self.dosvs = false,
                ("VSC2", None) => self.vsc2 = Some(4),
                ("VSC2", Some(level)) => self.vsc2 = level.parse().ok().filter(|l| (1..=4).contains(l)).or(self.vsc2),
                ("NOVSC2", _) => self.vsc2 = None,
                ("PROGID-COMMENT" | "PROGIDCOMMENT", _) => self.progid_comment = true,
                ("NOPROGID-COMMENT" | "NOPROGIDCOMMENT", _) => self.progid_comment = false,
                // Without a level COBOL370 is COBOL370"2", SAA SAA"2" (HRCDRHCDIR8L, 97).
                ("COBOL370", None) => (self.cobol370, self.no_ans85) = (Some(2), false),
                ("COBOL370", Some(level)) => {
                    self.cobol370 = level.parse().ok().filter(|l| (1..=2).contains(l)).or(self.cobol370);
                    self.no_ans85 = false;
                }
                ("NOCOBOL370", _) => self.cobol370 = None,
                ("SAA", None) => (self.saa, self.no_ans85) = (Some(2), false),
                ("SAA", Some(level)) => {
                    self.saa = level.parse().ok().filter(|l| (1..=2).contains(l)).or(self.saa);
                    if self.saa == Some(2) {
                        self.no_ans85 = false;
                    }
                }
                ("NOSAA", _) => self.saa = None,
                ("ENTCOBOL", _) => (self.entcobol, self.no_ans85) = (true, false),
                ("NOENTCOBOL", _) => self.entcobol = false,
                ("MVS", _) => (self.mvs, self.no_ans85) = (true, false),
                ("NOMVS", _) => self.mvs = false,
                ("OS390", _) => (self.os390, self.no_ans85) = (true, false),
                ("NOOS390", _) => self.os390 = false,
                // Its parameter changes what it does, not its words (HRCDRHCDIR3V).
                ("ISO2002", _) => self.iso2002 = true,
                ("NOISO2002", _) => self.iso2002 = false,
                ("BS2000" | "BS2000-OFFLOAD" | "BS2000OFFLOAD", _) => self.bs2000 = true,
                ("NOBS2000" | "NOBS2000-OFFLOAD" | "NOBS2000OFFLOAD", _) => self.bs2000 = false,
                // Each word of its column is reserved at both levels (HRLHLHARES01U005), so the level
                // does not matter.
                ("XOPEN", _) => self.xopen = true,
                ("NOXOPEN", _) => self.xopen = false,
                // Without a level MS is MS"2"; IBM-MS and PC1 are MS"1" (HRCDRHCDIR4H, 3L, 52).
                ("MS", None) => self.ms = Some(2),
                ("MS", Some(level)) => self.ms = level.parse().ok().filter(|l| (1..=2).contains(l)).or(self.ms),
                ("IBM-MS" | "PC1", _) => self.ms = Some(1),
                ("NOMS" | "NOIBM-MS" | "NOPC1", _) => self.ms = None,
                ("DG", _) => self.dg = true,
                ("NODG", _) => self.dg = false,
                ("FLAG", Some(dialect)) if dialect.eq_ignore_ascii_case("ROCKET") => self.flag = Some("MF"),
                ("FLAG", Some(dialect)) => self.flag = FLAG_DIALECTS.iter().find(|d| d.eq_ignore_ascii_case(dialect)).copied(),
                ("NOFLAG", _) => self.flag = None,
                ("FLAGAS", Some(severity)) => self.flag_as = severity.chars().next().map(|c| c.to_ascii_uppercase()),
                ("NOFLAGAS", _) => self.flag_as = None,
                ("FLAGSTD", Some(levels)) => self.flag_std = Standard85::new(levels).or(self.flag_std),
                ("NOFLAGSTD", _) => self.flag_std = None,
                ("TRUNCCOPY", Some(length)) => self.copy_names = length.parse().ok().filter(|l| *l >= 8).or(self.copy_names),
                ("NOTRUNCCOPY", _) => self.copy_names = None,
                ("OLDCOPY", None) => self.old_copy = true,
                ("NOOLDCOPY", None) => self.old_copy = false,
                ("COPYEXT", Some(extensions)) => self.copy_extensions = Some(interned(extensions)),
                ("COPYSEARCH", Some(search)) => self.copy_search = Some(interned(&search.to_ascii_uppercase())),
                // COPYPATH($COBCPY), its default as each edition writes it (HRCDRHCDIRCQ): the folders of COBCPY.
                ("COPYPATH", Some("$COBCPY")) => self.copy_path = None,
                ("COPYPATH", Some(folders)) => self.copy_path = Some(CopyPath::Listed(interned(folders))),
                // "The effect of multiple COPYDIR directives is accumulative" (nge1742953117033).
                ("COPYDIR", Some(folder)) if self.copy_dirs.is_empty() => self.copy_dirs = interned(folder),
                ("COPYDIR", Some(folder)) => self.copy_dirs = interned(&format!("{}\n{folder}", self.copy_dirs)),
                ("NOCOPYDIR", _) => self.copy_dirs = "",
                ("NOCOPYPATH", _) => self.copy_path = Some(CopyPath::No),
                // FOLD-COPY-NAME"UPPER" or "LOWER"; "FOLDCOPYNAME without the hyphens is recognized
                // too" (HRCDRHCDIR3G). Its default is NOFOLD-COPY-NAME.
                ("FOLDCOPYNAME" | "FOLD-COPY-NAME", Some(case)) if case.eq_ignore_ascii_case("UPPER") => self.fold_copy_name = Some(FoldCase::Upper),
                ("FOLDCOPYNAME" | "FOLD-COPY-NAME", Some(case)) if case.eq_ignore_ascii_case("LOWER") => self.fold_copy_name = Some(FoldCase::Lower),
                ("NOFOLDCOPYNAME" | "NOFOLD-COPY-NAME", _) => self.fold_copy_name = None,
                ("DIALECT", Some(dialect)) => {
                    if let Some(list) = cobaltite_rules::options::micro_focus_dialect_at(dialect, version) {
                        self = self.set(list, version);
                        // MF is the last level of the product, NOMF none.
                        if list.split_whitespace().any(|item| matches!(item.split('"').next(), Some("MF" | "NOMF"))) {
                            self.mf_level = None;
                        }
                    }
                }
                _ => {}
            }
            if name == "VSC2" && self.vsc2 >= Some(3) {
                self.no_ans85 = false;
            }
        }
        self
    }

    /// Whether these directives reserve the word, but for MF, whose words depend on the level
    /// and are in `words/mf`. Those of the standards count at every level, see [`WordDirectives`].
    fn reserves(&self, word: &str) -> bool {
        let listed = |words: &str| words.lines().any(|l| l.trim_end().eq_ignore_ascii_case(word));
        let standard = listed(include_str!("../words/MF-ANS74.txt"))
            || (!self.no_ans85 && listed(include_str!("../words/MF-ANS85.txt")));
        standard || self.reserves_for_ibm(word)
    }

    /// Whether the source is compiled to .NET or JVM code.
    fn is_managed(&self) -> bool {
        self.ilgen || self.dotnet || self.jvmgen
    }

    /// Whether the directives of other dialects reserve the word: OSVS, DOSVS, VSC2, COBOL370,
    /// ENTCOBOL, MVS, OS390, SAA, ISO2002, BS2000, XOPEN or MS. A line of their lists is the word, then the
    /// levels which reserve it, if the directive has levels.
    fn reserves_for_ibm(&self, word: &str) -> bool {
        let listed = |words: &str| words.lines().any(|l| l.trim_end().eq_ignore_ascii_case(word));
        let at_level = |words: &str, level: u8| {
            words.lines().any(|line| {
                let mut parts = line.split_whitespace();
                parts.next().is_some_and(|w| w.eq_ignore_ascii_case(word)) && parts.any(|l| l.parse() == Ok(level))
            })
        };
        (self.osvs && listed(include_str!("../words/MF-OSVS.txt")))
            || (self.dosvs && listed(include_str!("../words/MF-DOSVS.txt")))
            || self.vsc2.is_some_and(|level| at_level(include_str!("../words/MF-VSC2.txt"), level))
            || self.cobol370.is_some_and(|level| at_level(include_str!("../words/MF-COBOL370.txt"), level))
            || self.saa.is_some_and(|level| at_level(include_str!("../words/MF-SAA.txt"), level))
            || (self.entcobol && listed(include_str!("../words/MF-ENTCOBOL.txt")))
            || (self.mvs && listed(include_str!("../words/MF-MVS.txt")))
            || (self.os390 && listed(include_str!("../words/MF-OS390.txt")))
            || (self.iso2002 && listed(include_str!("../words/MF-ISO2002.txt")))
            || (self.bs2000 && listed(include_str!("../words/MF-BS2000.txt")))
            || (self.xopen && listed(include_str!("../words/MF-XOPEN.txt")))
            || self.ms.is_some_and(|level| at_level(include_str!("../words/MF-MS.txt"), level))
            || (self.window1 && listed(include_str!("../words/MF-WINDOW1.txt")))
            || (self.window1_color && word.eq_ignore_ascii_case("COLOR"))
    }

    /// Whether some words of Micro Focus are no longer reserved.
    fn drops_words(&self) -> bool {
        self.no_mf || self.no_ans85 || self.mf_level.is_some()
    }
}

const fn dialect(name: &'static str, title: &'static str) -> Dialect {
    Dialect { name, title, versions: &[], version: None, words: None, list: None, word_directives: WordDirectives::NONE, outside: None, pro_cobol: None, pro_cobol_options: crate::pro_cobol::Options::DEFAULT, open_esql: false, db2: false, platform: None, layout_checks: true, cr_ends_lines: false, basis_levels: BasisLevels::REFUSE, condition_levels: [cobaltite_rules::unspecified::Level::Refuse; CONDITION_POINTS.len()] }
}

/// A dialect whose versions are in its file of releases (`cobaltite_rules::releases`).
fn versioned(name: &'static str, title: &'static str) -> Dialect {
    let vendor = releases::vendor(name).unwrap_or_else(|| panic!("no file of releases for {name}"));
    Dialect { versions: vendor.versions(), version: Some(vendor.latest), ..dialect(name, title) }
}

/// The dialects, each with its versions, oldest first. The versions are data: `releases/<name>.toml` of
/// cobaltite-rules. Those of Micro Focus are its products, and the levels of the directive LANGLEVEL, formerly
/// MFLEVEL, which have no product here; a level which has products stands for the latest of them.
pub static DIALECTS: LazyLock<Vec<Dialect>> = LazyLock::new(|| {
    vec![
        versioned("IBM", "IBM Enterprise COBOL for z/OS"),
        dialect("ILE", "IBM ILE COBOL"),
        versioned("MF", "Micro Focus"),
        dialect("GC", "GnuCOBOL"),
        dialect("ACU", "ACUCOBOL-GT"),
        dialect("RM", "RM/COBOL"),
        versioned("FUJITSU", "Fujitsu NetCOBOL"),
        dialect("HITACHI", "Hitachi COBOL2002"),
        dialect("TANDEM", "HP NonStop COBOL"),
        versioned("ISO", "ISO standard COBOL"),
    ]
});

// `WORD_TABLES`: the files of `words/mf`, by their names, as build.rs lists them.
include!(concat!(env!("OUT_DIR"), "/word_tables.rs"));

/// The words of a table of `words/mf`, which the releases of Micro Focus name (`words` in `releases/MF.toml`).
fn micro_focus_table(name: &str) -> &'static str {
    WORD_TABLES.iter().find(|(n, _)| *n == name).map(|(_, words)| *words).unwrap_or_else(|| unreachable!("no table {name}"))
}

/// Whether a COPY in a comment-entry is a statement ([`Dialect::has_no_copy_in_comment_entries`]); without a dialect it is text, as for IBM.
pub fn copies_in_comment_entries(dialect: Option<Dialect>) -> bool {
    dialect.is_some_and(|d| !d.has_no_copy_in_comment_entries())
}

/// What the comments of the Identification Division are in `source` ([`Dialect::comments`]); without a dialect no page tells it.
pub fn comments_of(dialect: Option<Dialect>, source: &[Data]) -> Comments {
    dialect.map(|d| d.comments(source)).unwrap_or_default()
}

/// Whose rules about the operands of COPY REPLACING and REPLACE count, see [`Dialect::operand_rules`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandRules {
    MicroFocus,
    /// "partial-word-1 consists of one text word", "partial-word-2 consists of zero or one text word" (Enterprise COBOL 6.5 Language
    /// Reference, COPY and REPLACE statements). Its other rules are not looked at.
    Ibm,
    /// cobc 3.2 takes nothing else than one word or literal after LEADING and TRAILING (measured: a syntax error).
    GnuCobol,
}

/// How the COPY statement of a dialect can change the names of a copybook, see [`Dialect::copy_renaming`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyRenaming {
    /// By PREFIXING, SUFFIXING and JOINING. Hitachi has the first two too, but its standard part, which tells of them,
    /// is not among our manuals.
    Any,
    /// By JOINING without DISJOINING, only for the descriptors in XMDLIB and XFDLIB (NetCOBOL V11.1 Language Reference, COPY).
    JoiningOfDescriptors,
    None,
}

impl Dialect {
    /// The dialect with the given name, in any case: `ISO`, or `ISO:1985` for
    /// one of its versions.
    pub fn from_name(name: &str) -> Option<Dialect> {
        let (name, version) = name.split_once(':').map_or((name, None), |(n, v)| (n, Some(v)));
        let known = DIALECTS.iter().find(|d| d.name.eq_ignore_ascii_case(name)).copied()?;
        // A release which stands for another one, as a level of Micro Focus for its latest product.
        let other = version.and_then(|v| releases::vendor(known.name)?.find(v)?.stands_for);
        match version {
            None => Some(known),
            Some(_) if other.is_some() => Some(Dialect { version: other, ..known }),
            Some(v) => known.all_versions().find(|d| d.version.is_some_and(|x| x.eq_ignore_ascii_case(v))),
        }
    }

    /// The level of Micro Focus which this version is (HRCDRHCDIR4E); none for other dialects.
    pub fn micro_focus_level(&self) -> Option<u32> {
        self.version.filter(|_| self.name == "MF").and_then(cobaltite_rules::micro_focus_level)
    }

    /// The constants which the compiler defines itself for conditional compilation, as
    /// [`CompilerDirectives::with_defines`] takes them. Micro Focus defines, from Visual COBOL and
    /// Enterprise Developer 9.0 on, one for the platform which compiles, `__unix` or `__windows`,
    /// and one for the code it compiles to, `__dotnet`, `__jvm` or `__native`, for `$IF ... DEFINED`
    /// (the pages of $IF and $DISPLAY of 9.0, HRLHLHCOMP0N and HRLHLHCOMP0K; Cumulative Changes from
    /// Server Express to Visual COBOL for Eclipse (UNIX) 12.0, p. 37, among what 9.0 added). They get
    /// no value. The pages of 8.0 do not have them. The English pages of 11.0 and 12.0 do
    /// (F_OHIvRdNqw_07PRG8U6Yw, 92iUBR5~NysOsdQ2WkhOnw); only the Japanese ones of 10.0 and 11.0 do not.
    /// The platform is that of the rules, not the computer this runs on; when it is not known,
    /// the source is read as on each, and refused where that differs (see [`Dialect::not_known`]). There
    /// is no .NET code here, so never `__dotnet`.
    pub fn predefined(&self, target: CodeTarget) -> Vec<String> {
        if !self.has_predefined() {
            return Vec::new();
        }
        let platform = match self.platform {
            Some(Platform::Windows) => Some("__windows"),
            Some(Platform::Unix) => Some("__unix"),
            None => None,
        };
        let code = match target {
            CodeTarget::Native => "__native",
            CodeTarget::Jvm => "__jvm",
        };
        platform.into_iter().chain([code]).map(String::from).collect()
    }

    /// The constants of [`Dialect::predefined`] which are not known, as the platform is not:
    /// `__windows` and `__unix`. Those given with `--define` win.
    pub fn not_known(&self) -> Vec<String> {
        match self.platform {
            None if self.has_predefined() => vec!["__windows".into(), "__unix".into()],
            _ => Vec::new(),
        }
    }

    /// Micro Focus from 9.0 on, or without a version.
    fn has_predefined(&self) -> bool {
        let since = self.versions.iter().position(|v| *v == "VC-9.0");
        let at = self.version.and_then(|v| self.versions.iter().position(|each| *each == v));
        self.name == "MF" && !at.zip(since).is_some_and(|(at, since)| at < since)
    }

    /// The table of reserved words of this version of Micro Focus, and its title, if it is a
    /// product.
    fn micro_focus_version(&self) -> (&'static str, Option<&'static str>) {
        let mf = releases::micro_focus();
        let release = mf.find(self.version.unwrap_or(mf.latest));
        (release.and_then(|r| r.words).unwrap_or_default(), release.and_then(|r| r.title))
    }

    /// Whether the table of this version of Micro Focus marks the word `ER`: early release, as the eleventh column of
    /// Appendix D of the Language Reference of COBOL 3.2 (HP's reprint for MPE/iX 5.0, language-reference-81 to -83)
    /// marks it ("MFER Word reserved as part of Early Release syntax"). Such a word is not reserved, and its syntax is
    /// not there, unless ADDRSV adds it: COMP-6 needs ADDRSV(COMP-6) (changes.1 of 3.2, V3.0).
    fn early_release(&self, word: &str) -> bool {
        self.name == "MF"
            && micro_focus_table(self.micro_focus_version().0).lines().any(|line| {
                let mut parts = line.trim_end().split(' ');
                parts.next().is_some_and(|w| w.eq_ignore_ascii_case(word)) && parts.next() == Some("ER")
            })
    }

    /// Whether the table of this version of Micro Focus has words of early release (see [`Dialect::early_release`]).
    fn has_early_release(&self) -> bool {
        self.name == "MF" && micro_focus_table(self.micro_focus_version().0).lines().any(|line| line.trim_end().ends_with(" ER"))
    }

    /// Each version of the dialect, oldest first; just the dialect if there
    /// are none.
    pub fn all_versions(&self) -> impl Iterator<Item = Dialect> {
        let (d, versions) = (*self, self.versions);
        let one = versions.is_empty().then_some(d);
        // Not `Dialect { version: Some(*v), ..d }`: the closure would then hold each field of `d` by itself, and Rust 1.91.1,
        // the oldest which the crates allow, stops with an internal error (broken MIR) at a field that is an array of
        // computed length (`condition_levels`). A copy of the whole `d` is held whole.
        one.into_iter().chain(versions.iter().map(move |v| {
            let mut of_version = d;
            of_version.version = Some(*v);
            of_version
        }))
    }

    /// What [`Dialect::from_name`] takes: `IBM`, `ISO:1985`.
    pub fn full_name(&self) -> String {
        self.version.map_or(self.name.into(), |v| format!("{}:{}", self.name, v))
    }

    pub fn full_title(&self) -> String {
        match (self.name, self.version) {
            ("MF", Some(_)) => match self.micro_focus_version().1 {
                Some(product) => format!("{} {} (MFLEVEL {})", self.title, product, self.micro_focus_level().unwrap_or_default()),
                None => format!("{} MFLEVEL {}", self.title, self.micro_focus_level().unwrap_or_default()),
            },
            (_, Some(v)) => format!("{} {}", self.title, v),
            (_, None) => self.title.into(),
        }
    }

    /// Where a version is among those of the dialect. Their names need not sort. Those of
    /// Micro Focus go by their levels, so that the products of one level are that level.
    fn age(&self, version: &str) -> Option<usize> {
        if self.name == "MF" {
            return cobaltite_rules::micro_focus_level(version).map(|l| l as usize);
        }
        self.versions.iter().position(|v| *v == version)
    }

    /// Whether REPLACING and REPLACE find the words of debugging lines, as they do
    /// by the COBOL 85 standard and the manual of IBM. For GnuCOBOL (cobc 3.2)
    /// such a line is a comment before that, unless it compiles these lines.
    pub fn replaces_in_debugging_lines(&self) -> bool {
        self.name != "GC"
    }

    /// How far WITH DEBUGGING MODE reaches: "all clauses of the Source-Computer paragraph apply to the source unit in which they are
    /// explicitly or implicitly specified and to any source unit contained within that source unit" (HRLHLHPDF203 of Enterprise
    /// Developer 2.1; so X3.23-1985, VI-10, and RM/COBOL 12 Language Reference, p. 61). For cobc 3.2 it is on up to the end of the file.
    /// For Hitachi the clause is only a note, and the option -DebugLine decides (3021-3-602-50, PDF page 784).
    pub fn debugging_reach(&self) -> DebuggingReach {
        match self.name {
            "GC" => DebuggingReach::File,
            "HITACHI" => DebuggingReach::Nothing,
            // By the page it is Program; not done yet (RM/COBOL 12 Language Reference, pp. 31, 32, 61).
            "RM" => DebuggingReach::Unsettled,
            _ => DebuggingReach::Program,
        }
    }

    /// Whether REPLACE ends with the separately compiled program in which it stands, by a page of the dialect: Micro Focus (HRLHLHCOMP03),
    /// IBM (Enterprise COBOL 6.4 Language Reference, p. 700), the standard of 1985 (X3.23-1985, XII-6), Fujitsu (B1WD-3477-04, p. 434),
    /// RM/COBOL (8.0 Language Reference, p. 1-41), ACUCOBOL-GT (8.1.3 Reference Manual, p. 2-24), NonStop (HPE COBOL Manual for TNS/E and
    /// TNS/X, p. 533). Otherwise it holds up to the end of the source: the standard from 2002 on (N4561, 7.2.3, rule 5) and cobc 3.2
    /// (measured); so too where the pages contradict each other (ILE COBOL 7.5 Language Reference, pp. 18 and 562) or none is here (Hitachi).
    pub fn replace_ends_with_unit(&self) -> bool {
        match self.name {
            "MF" | "IBM" | "FUJITSU" | "RM" | "ACU" | "TANDEM" => true,
            "ISO" => self.version == Some("1985"),
            _ => false,
        }
    }

    /// Where a debugging line can stand: "only after the OBJECT-COMPUTER paragraph" (HRLHLHDEBU01S004 of Enterprise Developer 2.1;
    /// Enterprise COBOL 6.5 Language Reference, PDF page 150; X3.23-1985, VI-141; B1WD-3442-06, PDF page 60), or no page tells.
    pub fn debugging_place(&self) -> DebuggingPlace {
        match self.name {
            "MF" | "IBM" | "ILE" | "ISO" | "FUJITSU" => DebuggingPlace::BehindClause,
            _ => DebuggingPlace::NotTold,
        }
    }

    /// Whether `>=` is one text-word of COPY REPLACING and REPLACE, and `#` a part of one: `#` stands before a data name for Micro
    /// Focus (tzq1742952433174 of Visual COBOL 12.0). See `cobaltite_cobol::sources::Replacing::with_words_of_micro_focus`.
    pub fn has_text_words_of_micro_focus(&self) -> bool {
        self.name == "MF"
    }

    /// The rules about the operands of COPY REPLACING and REPLACE; `None` where they are not looked at.
    pub fn operand_rules(&self) -> Option<OperandRules> {
        match self.name {
            "MF" => Some(OperandRules::MicroFocus),
            "IBM" => Some(OperandRules::Ibm),
            "GC" => Some(OperandRules::GnuCobol),
            _ => None,
        }
    }

    /// Whether a closed literal which another quotation mark continues has a quotation mark in it (HRLHLHCPRO01U070).
    pub fn joins_closed_literals(&self) -> bool {
        self.name == "MF"
    }

    /// Whether COPY is a word of the comment in a comment-entry, by a page of the dialect: Micro Focus, but not with OSVS (HRLHLHCOMP02)
    /// nor with DOSVS, which is as OSVS but for what HRLHLHDDVS01 lists; IBM ("If the word COPY appears in a comment-entry, or in the place where a comment-entry can appear, it is considered part of the
    /// comment-entry", Enterprise COBOL 6.4 Language Reference, p. 692; so ILE COBOL 7.5, p. 537); the standard of 1985 (X3.23-1985, XII-2);
    /// Fujitsu (B1WD-3442-06, PDF page 445); RM/COBOL (12 Language Reference, p. 53); NonStop (HPE COBOL Manual for TNS/E and TNS/X,
    /// p. 525); and cobc 3.2 (measured). Otherwise a COPY can stand there: ACUCOBOL-GT has it wherever a separator can be (8.1.3 Reference
    /// Manual, PDF page 30), the standard from 2002 on has no comment-entries (FCD 1989:2001, 7.1.2.2), and for Hitachi it is a comment only with -Compati85,IDParag (3021-3-602-50, PDF page 807), which is not known here. A source without a dialect follows
    /// IBM: ask for [`copies_in_comment_entries`].
    pub fn has_no_copy_in_comment_entries(&self) -> bool {
        match self.name {
            "MF" => !(self.word_directives.osvs || self.word_directives.dosvs),
            "IBM" | "ILE" | "GC" | "FUJITSU" | "RM" | "TANDEM" => true,
            "ISO" => self.version == Some("1985"),
            _ => false,
        }
    }

    /// What the comments of the Identification Division are, with the directives in the source (design/program-structure.md, "A header
    /// behind the program name"). The text behind the program name is a comment of its own with PROGID-COMMENT (HRCDRHCDIR94,
    /// HRLHLHPDFX02). The comment-entry of AUTHOR and its like is restricted to area B, so a line in area A ends it: Micro Focus
    /// (HRLHLHPDFX01), but not with OSVS (its part with that icon, HRLHLHCLANU919), nor with DOSVS, which is as OSVS but for what
    /// HRLHLHDDVS01 lists; IBM (Enterprise COBOL 6.4 Language Reference, p. 117; ILE COBOL 7.5, PDF p. 98); the standard of 1985
    /// (X3.23-1985, IV-42 and IV-43); cobc 3.2 (measured); RM/COBOL (12 Language Reference, PDF p. 69); ACUCOBOL-GT (8.1.3 Reference
    /// Manual, PDF p. 23); NonStop (COBOL Manual for TNS/E and TNS/X, PDF p. 97). No page read tells it for Hitachi and Fujitsu, and
    /// the standards from 2002 on have no comment-entries, so there nothing which is taken is refused.
    pub fn comments(&self, source: &[Data]) -> Comments {
        let directives = source.iter().filter_map(|d| match d {
            Data::Tree(t) => as_directive(t),
            _ => None,
        });
        let set = self.with_directives(directives).word_directives;
        let in_area_a = match self.name {
            "MF" => set.osvs || set.dosvs,
            "IBM" | "ILE" | "GC" | "RM" | "ACU" | "TANDEM" => false,
            "ISO" => self.version != Some("1985"),
            _ => true,
        };
        let options_paragraph = self.name == "GC" || self.name == "ISO" && self.version != Some("1985");
        Comments { behind_program_name: self.name == "MF" && set.progid_comment, in_area_a, options_paragraph }
    }

    /// Whether one COPY of those which are in each other can have REPLACING, and the text which it or REPLACE makes has no COPY and
    /// no REPLACE statement (HRLHLHCOMP02, HRLHLHCOMP03).
    pub fn has_one_replacing(&self) -> bool {
        self.name == "MF"
    }

    /// Whether the dialect has debugging lines with this indicator: `D` in the indicator area,
    /// or the floating `>>D`. The standard has the first since 1985 (FIPS 21-2, 7.3), the
    /// second since 2002 (6.2.7 of the FCD of 2001), and has neither since 2014, which
    /// removed them with WITH DEBUGGING MODE (Annex D.2 of the CD 1.2 of 2009). Other
    /// dialects keep them.
    pub fn has_debugging_indicator(&self, indicator: &str) -> bool {
        let lacking = if indicator.contains(">>") { "ISO<2002 ISO>=2014" } else { "ISO>=2014" };
        !lacking.split(' ').filter_map(Term::new).any(|t| t.covers(self))
    }

    /// Whether COPY takes a copybook from elsewhere, as if the library had not been named,
    /// when the library does not have it. cobc 3.2 does, with a warning.
    pub fn ignores_missing_libraries(&self) -> bool {
        self.name == "GC"
    }

    /// Whether underscores in COBOL words are hyphens: ACU-UNDERSCORE of Micro Focus, which
    /// DIALECT"ACU" and ACU set, and which is off by default (GUID-EBF6F038), as the directives
    /// from outside the source have it.
    pub fn has_underscores_as_hyphens(&self) -> bool {
        self.name == "MF" && self.outside.is_some_and(|o| o.outside.iter().fold(false, |is, t| by_acu("ACUUNDERSCORE", t, is, self.version)))
    }

    /// Whether underscores in COBOL words are hyphens after this directive, when they were or
    /// were not before: `$SET` with ACU-UNDERSCORE, NOACU-UNDERSCORE, ACU or DIALECT.
    pub fn underscores_as_hyphens_after(&self, directive: &Rc<Tree>, before: bool) -> bool {
        if self.name != "MF" {
            return before;
        }
        let Some(text) = set_text(directive) else { return before };
        let text = self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
        by_acu("ACUUNDERSCORE", &text, before, self.version)
    }

    /// How much of a COBOL word counts: IDENTIFIERLEN of Micro Focus, 30 or 31 characters, or 62 or 128 bytes, and 128
    /// by default (GUID-E0DE015B), as the directives from outside the source have it. `None` for the versions without the
    /// directive, and for other dialects: nothing is cut there.
    pub fn identifier_length(&self) -> Option<usize> {
        if self.name != "MF" || !cobaltite_rules::options::cuts_long_words(self.version) {
            return None;
        }
        Some(self.outside.map_or(128, |o| o.outside.iter().fold(128, |n, t| identifier_length_by(t, n, self.version))))
    }

    /// The same after this directive, when it was `before`: `$SET` with IDENTIFIERLEN, ACU or DIALECT, which the options
    /// allow only on the first line.
    pub fn identifier_length_after(&self, directive: &Rc<Tree>, before: Option<usize>) -> Option<usize> {
        let before = before?;
        let Some(text) = set_text(directive) else { return Some(before) };
        let text = self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
        Some(identifier_length_by(&text, before, self.version))
    }

    /// Whether a line with `|` in its indicator area is a comment line: ACUCOMMENT of Micro Focus,
    /// which DIALECT"ACU" and ACU set, and which is off by default (GUID-200F1867), as the directives
    /// from outside the source have it.
    pub fn has_pipe_comments(&self) -> bool {
        self.name == "MF" && self.outside.is_some_and(|o| o.outside.iter().fold(false, |is, t| by_acu("ACUCOMMENT", t, is, self.version)))
    }

    /// Whether a line with `|` in its indicator area is a comment line after this directive, when
    /// it was or was not before: `$SET` with ACUCOMMENT, which can be anywhere, NOACUCOMMENT, ACU
    /// or DIALECT.
    pub fn pipe_comments_after(&self, directive: &Rc<Tree>, before: bool) -> bool {
        if self.name != "MF" {
            return before;
        }
        let Some(text) = set_text(directive) else { return before };
        let text = self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
        by_acu("ACUCOMMENT", &text, before, self.version)
    }

    /// Whether a line with `*` in the first column of fixed or variable format is a comment
    /// line: the directive MFCOMMENT of Micro Focus, which is on by default (HRCDRHCDIR4F), unless
    /// the directives from outside the source turn it off.
    pub fn has_comments_by_sequence_numbers(&self) -> bool {
        self.name == "MF" && self.outside.is_none_or(|o| o.outside.iter().fold(true, |is, t| mf_comment(t, is, self.version)))
    }

    /// Whether a format which a copybook sets ends with it: as the standard has it, but for Micro
    /// Focus, which has it only with LOCALSOURCEFORMAT (GUID-7E443122), from outside the source
    /// here. ACU and DIALECT"ACU" set it (GUID-338E190E).
    pub fn has_local_formats(&self) -> bool {
        self.name != "MF" || self.outside.is_some_and(|o| o.outside.iter().fold(false, |is, t| by_acu("LOCALSOURCEFORMAT", t, is, self.version)))
    }

    /// The same after this directive, when it was or was not before: `$SET` with
    /// LOCALSOURCEFORMAT, which can be anywhere, NOLOCALSOURCEFORMAT, ACU or DIALECT.
    pub fn local_formats_after(&self, directive: &Rc<Tree>, before: bool) -> bool {
        if self.name != "MF" {
            return before;
        }
        let Some(text) = set_text(directive) else { return before };
        let text = self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
        by_acu("LOCALSOURCEFORMAT", &text, before, self.version)
    }

    /// The format of a source before its own directives: for Micro Focus as SOURCEFORMAT in the
    /// directives from outside the source sets it, also through DIALECT, which sets FIXED for
    /// some (HRCDRHCDIR63: the directive can be given anywhere, on the command line too, whose
    /// default is FIXED). `None` where they do not set it, and for other dialects.
    pub fn source_format(&self) -> Option<SourceFormat> {
        if self.name != "MF" {
            return None;
        }
        self.outside?.outside.iter().fold(None, |format, t| source_format_by(t, format, self.version))
    }

    /// [MF] The preprocessors other than BASIS which the directives from outside the source name with PREPROCESS or
    /// P, as written, after the last NOPREPROCESS (HRCDRHCDIR56): with PREPROCESS(BASIS) the BASIS mechanism then
    /// meets the rule that a preprocessor handles it (prprep 17.3.3 of Object COBOL 4.1; HRPPRHPREP0F), see T0484.
    pub fn other_preprocessors(&self) -> Vec<String> {
        let mut found = Vec::new();
        let Some(outside) = self.outside.filter(|_| self.name == "MF") else { return found };
        for line in &outside.outside {
            let parts = set_parts(line);
            for (i, part) in parts.iter().enumerate() {
                match (part, parts.get(i + 1)) {
                    (SetPart::Name(n), Some(SetPart::Text(p) | SetPart::Parenthesized(p))) if n == "PREPROCESS" || n == "P" => {
                        if !p.trim().eq_ignore_ascii_case("BASIS") {
                            found.push(p.trim().to_string());
                        }
                    }
                    (SetPart::Name(n), _) if n == "NOPREPROCESS" || n == "NOP" => found.clear(),
                    _ => {}
                }
            }
        }
        found
    }

    /// The format which a `$SET` of Micro Focus sets, if any: by SOURCEFORMAT, anywhere
    /// (HRCDRHCDIR63), and by DIALECT, whose directives set SOURCEFORMAT"FIXED" for all but ACU, RM,
    /// SAA1 and SAA2 (HRCDRHCDIR2P), and at level 11 only for ANS85, BS2000 and ISO2000 (cyadir), in their order. DIALECT is only allowed in a `$SET` before
    /// the first line of COBOL code ("$SET: Initial" on its page; the meaning of Initial in cyadir
    /// of Object COBOL 4.1 and Server Express 2.0); elsewhere the options refuse it, and so the
    /// program, as they do a format which is not read here, such as TERMINAL.
    pub fn source_format_after(&self, directive: &Rc<Tree>) -> Option<SourceFormat> {
        let text = set_text(directive)?;
        let text = self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
        source_format_by(&text, None, self.version)
    }

    /// What some characters of a source are, before its directives: for Micro Focus NULL-ESCAPE, the default
    /// (GUID-4B78F3D5), EOF-1A on Windows and NOEOF-1A on UNIX, the defaults (GUID-F58A04C3), not known
    /// if the platform is not, and SOURCETABSTOP"8", the default of the command line (HRCDRHCDIRCE), as
    /// the directives from outside the source change them. GnuCOBOL pads each tab with spaces to the next stop, in literals too
    /// (cobc 3.2, measured: `VALUE "A<tab>B"`, a continued literal, copybooks, REPLACE and `cobc -E` of EXEC SQL). Other dialects
    /// read the characters as they are.
    pub fn characters(&self) -> Characters {
        match self.name {
            "MF" => {}
            "GC" => return Characters { tabs: Tabs::PaddedAsTheProject, ..Characters::default() },
            _ => return Characters::default(),
        }
        let ends_at_1a = self.platform.map(|p| p == Platform::Windows);
        let product = self.version.and_then(cobaltite_rules::micro_focus_level);
        // CONVSPACE is the default (HRCDRHCDIR26) of each product which has it.
        let converts_spaces = cobaltite_rules::options::has_convspace(product);
        let dbcs_space = cobaltite_rules::options::dbspace_at_first(product);
        let first = Characters { ends_at_1a, null_escapes: true, tabs: Tabs::Stops(8), converts_spaces, dbcs_space, dbcs_space_given: false, as_written: false };
        self.outside.map_or(first, |o| o.outside.iter().fold(first, |c, t| characters_by(t, c, self.version)))
    }

    /// The columns from one tab stop to the next where the dialect, and not the tab length of the
    /// project, tells them, with words which say so: for Micro Focus those of SOURCETABSTOP from outside
    /// the source, "8" without it, and 1 with NO-SOURCETABSTOP, where a tab is one column (HRCDRHCDIRCE).
    /// A tab length or tab stops of a project which would say otherwise are refused, not ignored.
    pub fn own_tab_length(&self) -> Option<(u32, String)> {
        match self.characters().tabs {
            Tabs::Stops(n) => Some((u32::try_from(n).unwrap_or(u32::MAX), format!("every {n} columns"))),
            Tabs::OneColumn => Some((1, "none, with NO-SOURCETABSTOP".to_string())),
            Tabs::AsTheProject | Tabs::PaddedAsTheProject => None,
        }
    }

    /// Whether a Ctrl-Z after the text of a source is left for its characters to tell what it is (see
    /// [`Dialect::characters`]): for Micro Focus, where EOF-1A tells whether it ends the source, and a NUL
    /// before it makes it a character (NULL-ESCAPE, GUID-4B78F3D5; "except when preceded by a null
    /// character", 30.2.1.1 of fhfile of Object COBOL 4.1). Other dialects cut it, as files of DOS end so.
    pub fn keeps_ctrl_z(&self) -> bool {
        self.name == "MF"
    }

    /// Whether the directives in the source count for what follows them while the statements which put files in are
    /// read: for Micro Focus, whose `$SET` has TRUNCCOPY, COPYEXT, PANVALET and LIBRARIAN.
    pub fn follows_directives_in_source(&self) -> bool {
        self.name == "MF"
    }

    /// The directives which tell what -INC and ++INCLUDE are, LIBRARIAN and PANVALET (HRCDRHCDIR8W, HRCDRHCDIR93):
    /// `None` where no compiler of this dialect has those statements.
    pub fn directives_of_libraries(&self) -> Option<WordDirectives> {
        (self.name == "MF").then_some(self.word_directives)
    }

    /// Whether COPY in an entry of level 01 or 77 replaces the entry: OLDCOPY of Micro Focus (HRCDRHCDIR90).
    pub fn has_old_copy(&self) -> bool {
        self.name == "MF" && self.word_directives.old_copy
    }

    /// Whether the BASIS mechanism edits the program before it is read: PREPROCESS(BASIS) from outside the source.
    pub fn has_basis_mechanism(&self) -> bool {
        self.name == "MF" && self.word_directives.basis
    }

    /// The level, where no page names the directive which turns the BASIS mechanism on: before 5.0, level 20 (UDI069).
    pub fn level_without_basis_directive(&self) -> Option<u32> {
        self.micro_focus_level().filter(|level| *level < 20)
    }

    /// Whether COPY has the phrases PREFIXING, SUFFIXING, JOINING and DISJOINING only where their words are reserved:
    /// formats 2 to 4 of Micro Focus, which have no dialect icon (HRLHLHCOMP02).
    pub fn copy_needs_reserved_words(&self) -> bool {
        self.name == "MF"
    }

    /// How COPY can change the names of a copybook.
    pub fn copy_renaming(&self) -> CopyRenaming {
        match self.name {
            "MF" => CopyRenaming::Any,
            "FUJITSU" => CopyRenaming::JoiningOfDescriptors,
            _ => CopyRenaming::None,
        }
    }

    /// The same after this directive, when they were so before: `$SET` with EOF-1A or NULL-ESCAPE,
    /// which can be anywhere, or with NO before them, and with SOURCETABSTOP, which the options allow
    /// only on the first line.
    pub fn characters_after(&self, directive: &Rc<Tree>, before: Characters) -> Characters {
        if self.name != "MF" {
            return before;
        }
        let Some(text) = set_text(directive) else { return before };
        let text = self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
        characters_by(&text, before, self.version)
    }

    /// The level which the policy gives one of [`CONDITION_POINTS`].
    pub fn level_of_condition_point(&self, code: &str) -> cobaltite_rules::unspecified::Level {
        CONDITION_POINTS.iter().position(|c| *c == code).map_or(cobaltite_rules::unspecified::Level::Refuse, |i| self.condition_levels[i])
    }

    /// What the conditional compilation of Micro Focus asks of the directives, those from outside the source first.
    fn conditions(self) -> cobaltite_cobol::sources::conditional_compilation::MicroFocus {
        use cobaltite_cobol::sources::conditional_values::Value;
        use cobaltite_rules::options::{is_set, named_values};
        /// CONSTANT N(3) and N"text" (HRCDRHCDIR24); DEFINE has TRUE and FALSE in parentheses too (GUID-57C303C9).
        fn values(text: &str, directive: &str) -> Vec<(String, Value)> {
            let of = |around: char, value: &str| match value.trim() {
                _ if around != '(' => Value::Text(value.to_string()),
                v if directive == "DEFINE" && v.eq_ignore_ascii_case("TRUE") => Value::Bool(true),
                v if directive == "DEFINE" && v.eq_ignore_ascii_case("FALSE") => Value::Bool(false),
                // The page has quotes for text, but parentheses around a text in quotes are taken elsewhere too.
                v => match v.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
                    Some(text) => Value::Text(text.to_string()),
                    None => v.parse().map_or_else(|_| Value::Unknown(format!("{directive} gives it {v}, which is no integer")), Value::Number),
                },
            };
            named_values(text, directive).into_iter().map(|(name, around, value)| (name, of(around, &value))).collect()
        }
        let expand = move |text: String| self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
        cobaltite_cobol::sources::conditional_compilation::MicroFocus {
            given: self.outside.map(|o| o.outside.to_vec()).unwrap_or_default(),
            text_of: std::rc::Rc::new(move |directive| set_text(directive).map(expand)),
            is_set: std::rc::Rc::new(move |given, asked| is_set(given, asked, self.version)),
            constants_of: |text| values(text, "CONSTANT"),
            parameters_of: |text| values(text, "DEFINE"),
            // lrcomp of Net Express 3.0 to 4.0 and Server Express 1.0 to 4.0: levels 11 and 12.
            cuts_quotients: self.micro_focus_level().is_some_and(|l| matches!(l, 11 | 12)),
            binlit_of: cobaltite_rules::options::binlit_of,
            // The English page of 11.0 is the first which tells it; the Japanese ones up to 11.0 do not.
            booleans_need_binlit: self.version.is_none() || self.micro_focus_level().is_some_and(|l| l >= 24),
            refusal: std::rc::Rc::new(move |code, place| {
                use cobaltite_rules::unspecified::{registry, Decision, Policy};
                match registry().decide(code, &Policy::all(self.level_of_condition_point(code))) {
                    Decision::Refuse(r) => r.with(place),
                    // The points have no value to accept.
                    Decision::Accept { .. } => format!("{place}, which Cobaltite does not carry out"),
                }
            }),
        }
    }

    /// The directives of a source, with LOCALSOURCEFORMAT as this dialect has it.
    pub fn with_formats(self, directives: CompilerDirectives) -> CompilerDirectives {
        // And DEFINE of Micro Focus, in `$SET` and from outside the source (GUID-57C303C9).
        let outside = self.outside.map(|o| o.outside.iter().flat_map(|t| defines_of(t)).collect::<Vec<_>>()).unwrap_or_default();
        let directives = match self.name {
            "MF" => directives.with_format_directives(move |directive| self.source_format_after(directive)).with_micro_focus(self.conditions()),
            _ => directives,
        };
        // The lines which Pro*COBOL reads, by its FORMAT and IRECLEN (crate::pro_cobol::Options).
        let directives = match self.pro_cobol {
            Some(_) => {
                // Whether the compiler has tab stops of its own and pads the tabs by them (SOURCETABSTOP of Micro Focus,
                // HRCDRHCDIRCE), where the precompiler has stops every 8 columns.
                let input = cobaltite_rules::oracle::InputLines { compiler_tab_stops: self.own_tab_length().is_some(), ..self.pro_cobol_options.input };
                directives.with_precompiler_lines(move |line| {
                    // The encoding counts only for a line with a character which is not ASCII; that of its file,
                    // which may be a copybook with one of its own.
                    let encoding = match line.text.iter().all(char::is_ascii) {
                        true => None,
                        false => cobaltite_cobol::util::file_encoding(line.file),
                    };
                    let facts = cobaltite_rules::oracle::InputLine { format: line.format.name(), text: line.text, columns: line.columns, in_block: line.in_block, tabs: line.tabs, in_comment: line.in_comment, encoding: encoding.as_deref(), in_copybook: line.in_copybook };
                    // And whether it leaves a comment /* ... */ of SQL open for the next line of the block.
                    let (found, open) = cobaltite_rules::oracle::input_line_check(input, &facts);
                    (found.into_iter().map(|(kind, text, refused)| cobaltite_cobol::sources::LineProblem { kind, text, refused }).collect(), open)
                })
            }
            None => directives,
        };
        directives
            // What the three do is told for Micro Focus (HRLHLHDEBU08, HRLHLHDEBU09, HRLHLHPDF901) and IBM (Enterprise COBOL 6.4 Language
            // Reference, pp. 698 and 699). cobc 3.2 ends an IF at the full stop of READY TRACE and RESET TRACE, and has no ENTER (measured).
            .with_statements(matches!(self.name, "MF" | "IBM" | "GC"))
            .with_precompiled_blocks(self.pro_cobol.is_some())
            .with_parameters(self.name == "MF", &outside)
            // cobc 3.2 ignores a CBL or PROCESS line, DEFINE in it too (measured).
            .ignoring_process_defines(self.name == "GC")
            .with_local_formats(self.has_local_formats())
            .with_local_format_directives(move |directive, before| self.local_formats_after(directive, before))
            .with_line_end_literals(self.has_line_end_literals(), move |directive, before| self.line_end_literals_after(directive, before))
            .with_directives_in_comments(self.has_directives_in_comments(), move |directive, before| self.directives_in_comments_after(directive, before))
    }

    /// Whether DIRECTIVES-IN-COMMENTS of Micro Focus holds before the source, by the directives from outside it:
    /// a `$SET` first in a comment line with an asterisk in column 7 is processed (HRCDRHCDIR2S of Visual COBOL 8.0
    /// and 11.0; cyadir of Object COBOL 4.1). Its default is NODIRECTIVES-IN-COMMENTS, and no DIALECT sets it.
    fn has_directives_in_comments(&self) -> bool {
        self.name == "MF" && self.outside.is_some_and(|o| o.outside.iter().fold(false, |is, t| by_switch("DIRECTIVESINCOMMENTS", t, is)))
    }

    /// The same after this directive, when it held or did not before: `$SET` with DIRECTIVES-IN-COMMENTS or
    /// NODIRECTIVES-IN-COMMENTS, which can be anywhere ("$SET: 任意", HRCDRHCDIR2S), also in a comment line.
    pub fn directives_in_comments_after(&self, directive: &Rc<Tree>, before: bool) -> bool {
        if self.name != "MF" {
            return before;
        }
        let Some(text) = set_text(directive) else { return before };
        let text = self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
        by_switch("DIRECTIVESINCOMMENTS", &text, before)
    }

    /// Whether ALPHA-LIT-CONT"CR" of Micro Focus holds before the source, by the directives from
    /// outside it: a continued alphanumeric literal ends at the end of its line, not at the right
    /// margin (GUID-134D0D5E of Visual COBOL 11.0); ALPHA-LIT-CONT"margin" is the default.
    fn has_line_end_literals(&self) -> bool {
        self.name == "MF" && self.outside.is_some_and(|o| o.outside.iter().fold(false, |is, t| alpha_lit_cont(t, is)))
    }

    /// The same after this directive, when it held or did not before: `$SET` with ALPHA-LIT-CONT,
    /// which can be anywhere.
    pub fn line_end_literals_after(&self, directive: &Rc<Tree>, before: bool) -> bool {
        if self.name != "MF" {
            return before;
        }
        let Some(text) = set_text(directive) else { return before };
        let text = self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
        alpha_lit_cont(&text, before)
    }

    /// The program areas of a source, with MFCOMMENT and ACUCOMMENT as this dialect has them, and as `$SET`
    /// changes them; and for Micro Focus the column of the `$` of a line of directives, the same rule as the look
    /// for `$SET` before parsing has (`cobaltite_rules::cobsql::dollar_column`).
    pub fn with_comments(self, area: ProgramArea) -> ProgramArea {
        let area = if self.name == "MF" { area.with_dollar_column(mf_dollar_column) } else { area };
        area.with_comments_by_sequence_numbers(self.has_comments_by_sequence_numbers())
            .with_comment_directives(move |directive, before| self.comments_by_sequence_numbers_after(directive, before))
            .with_pipe_comments(self.has_pipe_comments())
            .with_pipe_directives(move |directive, before| self.pipe_comments_after(directive, before))
            // Tabs are padded before, see [`Dialect::characters`].
            .with_tabs_in_one_column(self.name == "MF")
            .with_byte_columns(self.counts_bytes())
            .with_free_lines_of_250(self.micro_focus_level().is_some_and(|l| l < 19))
    }

    /// Whether a column of the source is a byte of its encoding (`--encoding`, UTF-8 by default), so
    /// that a katakana of half width in EUC takes two columns, and é of UTF-8 two:
    /// - Micro Focus: FLAGEUC, message 1092 (Visual COBOL 8.0, HRCDRHCDIRCH), 250 single-byte or 125
    ///   double-byte characters a line (HRLHLHINTR01U999); in UTF-8 on indirect evidence, 256 bytes of
    ///   source in UTF8 in free format (Visual COBOL 12.0, qEqyn_rdUHZxTI1S~ofKyA; HRLHLHINTR01U008) and a
    ///   column as the storage of one character (glossary, UlZubuEfG3a7MzmmzMWEYg);
    /// - IBM: a column is "a byte position within a print line or within a reference format line"
    ///   (Enterprise COBOL 6.4 Language Reference, SC27-8713-03, glossary, p. 809; COBOL for Linux on x86
    ///   1.2, SC28-3117-01, p. 648, whose source may be in UTF-8, SC28-3118-01, pp. 201 and 205);
    /// - GnuCOBOL: cobc 3.2 measured with -std=default, mf and ibm, in Shift_JIS, EUC and UTF-8;
    /// - Pro*COBOL: the user's decision of 2026-12-22 (docs/evidence/sql.md, procobol-multibyte-columns).
    ///
    /// The other dialects keep the columns of Koopa (two for a character of full width), as their
    /// manuals were not found to say (docs/evidence/micro-focus.md, euc-halfwidth-kana-columns).
    pub fn counts_bytes(&self) -> bool {
        matches!(self.name, "MF" | "IBM" | "GC") || self.pro_cobol.is_some()
    }

    /// Whether a line with `*` in the first column is a comment line after this directive,
    /// when it was or was not before: `$SET` with MFCOMMENT or NOMFCOMMENT, which can be
    /// anywhere (HRCDRHCDIR4F), or with DIALECT.
    pub fn comments_by_sequence_numbers_after(&self, directive: &Rc<Tree>, before: bool) -> bool {
        if self.name != "MF" {
            return before;
        }
        let Some(text) = set_text(directive) else { return before };
        let text = self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
        mf_comment(&text, before, self.version)
    }

    /// Takes the EXEC statements of the procedure division out of the tree where IGNOREEXEC of
    /// Micro Focus holds, which makes them comments (GUID-BD48A3B0 of Visual COBOL 11.0); it is
    /// off by default. As the directives from outside the source have it, then as `$SET` changes
    /// it, which can be anywhere; the options refuse it after the start of the first program. Those in the
    /// data division stay.
    pub fn drop_ignored_exec(&self, tree: &Rc<Tree>) {
        for statement in self.ignored_exec(tree) {
            if let (Some(around), Ok(i)) = (statement.parent(), usize::try_from(statement.child_index())) {
                around.remove_child(i);
            }
        }
    }

    /// The statements which [`Self::drop_ignored_exec`] takes out.
    pub fn ignored_exec(&self, tree: &Rc<Tree>) -> Vec<Rc<Tree>> {
        let mut out = Vec::new();
        if self.name == "MF" {
            let mut on = self.outside.is_some_and(|o| o.outside.iter().fold(false, |is, t| by_switch("IGNOREEXEC", t, is)));
            self.ignored_exec_within(tree, &mut on, &mut out);
        }
        out
    }

    fn ignored_exec_within(&self, tree: &Rc<Tree>, on: &mut bool, out: &mut Vec<Rc<Tree>>) {
        for c in tree.children() {
            if c.is_node_named("directive") {
                if let Some(text) = set_text(&c) {
                    let text = self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
                    *on = by_switch("IGNOREEXEC", &text, *on);
                }
            } else if *on && c.is_node_named("statement") && c.children().iter().any(|e| e.name().is_some_and(|n| EXEC_STATEMENTS.contains(&n))) {
                out.push(c);
            } else {
                self.ignored_exec_within(&c, on, out);
            }
        }
    }

    pub fn allows(&self, mark: &DialectMark) -> bool {
        let terms: Vec<Term> = mark.dialects.iter().filter_map(|d| Term::new(d)).collect();
        let named = terms.iter().any(|t| t.directive.is_none() && t.covers(self));
        let by_directive = terms.iter().any(|t| t.directive.is_some() && !t.flag && t.covers(self));
        let flagged = terms.iter().any(|t| t.flag && t.covers(self));
        ((named != mark.except) || by_directive) && !flagged && self.flagged_by_icons(&terms).is_none() && self.flagged_by_standard(&terms).is_none()
    }

    /// The dialect of FLAG which flags as an error what has these terms: one of
    /// [`ICON_DIALECTS`], if the mark has the icons of its box and none of them is of that
    /// dialect. A mark without icons is not known for these.
    fn flagged_by_icons(&self, terms: &[Term]) -> Option<&'static str> {
        let flag = self.word_directives.flags_errors().filter(|_| self.name == "MF")?;
        let (_, has) = ICON_DIALECTS.iter().find(|(f, _)| *f == flag)?;
        let mut icons = terms.iter().filter_map(|t| t.icon_at(self)).peekable();
        icons.peek()?;
        let has_none = icons.all(|i| !has.contains(&i));
        has_none.then_some(flag)
    }

    /// Why FLAGSTD with FLAGAS"S" or "E" flags what has these terms (HRCDRHCDIR3E): it is of no
    /// level or optional module of the standard of 1985 which FLAGSTD names, it is obsolete and
    /// FLAGSTD has `O`, or its box has no icon `ANS85`, so it is an extension. A mark with none of
    /// these terms is not known for it.
    fn flagged_by_standard(&self, terms: &[Term]) -> Option<&'static str> {
        let std = self.word_directives.flag_std.filter(|_| self.name == "MF" && matches!(self.word_directives.flag_as, Some('S' | 'E')))?;
        let units: Vec<&str> = terms.iter().filter_map(|t| t.std).filter(|u| *u != "OBS").collect();
        if !units.is_empty() && !units.iter().any(|u| std.has(u)) {
            return Some("of no level or optional module of the standard of 1985 which it names");
        }
        if std.obsolete && terms.iter().any(|t| t.std == Some("OBS")) {
            return Some("an obsolete element of the standard of 1985");
        }
        let mut icons = terms.iter().filter_map(|t| t.icon_at(self)).peekable();
        icons.peek()?;
        (!icons.any(|i| i == "ANS85")).then_some("no part of the standard of 1985")
    }

    /// Whether the dialect has the syntax, or would have it with some directive which
    /// reserves the words of IBM's compilers.
    pub fn may_allow(&self, mark: &DialectMark) -> bool {
        let with = |word_directives| Dialect { word_directives, ..*self };
        let all = [WordDirectives { osvs: true, ..WordDirectives::NONE }, WordDirectives { dosvs: true, ..WordDirectives::NONE }]
            .into_iter()
            .chain((1..=4).map(|l| WordDirectives { vsc2: Some(l), ..WordDirectives::NONE }));
        self.allows(mark) || (self.name == "MF" && all.into_iter().any(|w| with(w).allows(mark)))
    }

    /// The uses of syntax this dialect does not have. Those within another
    /// one are left out.
    pub fn objections<'a>(&self, uses: &'a [DialectUse]) -> Vec<&'a DialectUse> {
        let mut objects = vec![false; uses.len()];
        let mut found = Vec::new();
        for (i, u) in uses.iter().enumerate() {
            let covered = u.within.is_some_and(|w| objects[w]);
            objects[i] = covered || !self.allows(&u.mark);
            if objects[i] && !covered {
                found.push(u);
            }
        }
        found
    }

    /// The dialect with the reserved words of the rules: the list of cobc which
    /// `names.reserved-words` names, as `-freserved-words` does, and then `[names.words]`, see
    /// [`Dialect::with_words`]. Only GnuCOBOL has these.
    pub fn with_rules(self, rules: &Rules) -> Result<Dialect, String> {
        if rules.reserved_words.is_some() && self.name != "GC" {
            return Err(self.only_gnucobol("names.reserved-words"));
        }
        let list = rules.reserved_words.filter(|l| *l != "default");
        Dialect { list, platform: rules.platform, ..self }.with_words(&rules.words)
    }

    fn only_gnucobol(&self, rule: &str) -> String {
        format!("not supported: {rule} for {}, as these are options of cobc, and only GnuCOBOL has its syntax", self.full_title())
    }

    /// The dialect with these words reserved otherwise, as the options `-freserved` and
    /// `-fnot-reserved` of cobc do. An alias has to stand for a word which the dialect
    /// itself reserves, else cobc 3.2 does not compile anything. Only GnuCOBOL and Micro Focus
    /// have these: the options are those of cobc, and Micro Focus changes its words with the
    /// directives `ADDRSV`, `ADDSYN`, `MAKESYN`, `OVERRIDE` and `REMOVE` too.
    pub fn with_words(self, words: &BTreeMap<String, Word>) -> Result<Dialect, String> {
        if !words.is_empty() && self.name != "GC" && self.name != "MF" {
            return Err(self.only_gnucobol("[names.words]"));
        }
        for (alias, word) in words {
            match word {
                Word::Alias(target) if self.reserves_itself(target) == Some(false) => {
                    return Err(format!("{alias} cannot stand for {target}, which is not a reserved word of {}", self.full_title()));
                }
                _ => {}
            }
        }
        Ok(self.changed(words))
    }

    /// With the version of Pro*COBOL whose SQL strict mode checks, as `--sql oracle:8.0.5` gives it;
    /// `None` if the precompiler is not that of Oracle.
    /// Gives what is wrong if it is not one of [`crate::pro_cobol::VERSIONS`].
    pub fn with_pro_cobol(self, version: Option<&str>) -> Result<Dialect, String> {
        let Some(v) = version else { return Ok(Dialect { pro_cobol: None, ..self }) };
        match crate::pro_cobol::version(v) {
            Some(v) => Ok(Dialect { pro_cobol: Some(v), ..self }),
            None => Err(format!("Unknown version of Pro*COBOL: {v} (use one of {}).", crate::pro_cobol::VERSIONS.join(", "))),
        }
    }

    /// With the options of Pro*COBOL from outside the sources, by levels, the lowest first: those
    /// of a cobaltite.toml, then of the command line. Without Pro*COBOL there are none. Gives what
    /// is wrong with them for its version (see [`crate::pro_cobol::Options::of`]).
    pub fn with_pro_cobol_options(self, levels: &[&[String]]) -> Result<Dialect, String> {
        let Some(version) = self.pro_cobol else { return Ok(self) };
        let mut options = crate::pro_cobol::Options::of(levels, version)?;
        // The level of the point of a tab, which the policy gave (Dialect::with_unspecified), stays.
        options.input.tabs = self.pro_cobol_options.input.tabs;
        Ok(Dialect { pro_cobol_options: options, ..self })
    }

    /// With the policy for behaviour no manual settles (docs/unspecified-behaviour.md) where a point is met
    /// while the lines are read, before any rules: the level of a tab in a line of EXEC SQL of Pro*COBOL
    /// ([`cobaltite_rules::oracle::TAB_IN_SQL_LINE`]), which the check of the lines of Pro*COBOL asks; and whether a lone CR ends
    /// a line ([`Dialect::cr_ends_lines`]).
    pub fn with_unspecified(mut self, policy: &cobaltite_rules::unspecified::Policy) -> Dialect {
        let code = cobaltite_rules::oracle::TAB_IN_SQL_LINE;
        self.pro_cobol_options.input.tabs = policy.level_of(code, cobaltite_rules::unspecified::registry().point(code));
        // A file whose lines do not all end alike, or with a lone CR: in a dialect of Micro Focus, accepted, a lone CR
        // ends a line too, as on the page of SOURCEFORMAT"TERMINAL" (GUID-69AC447D, T0411).
        self.cr_ends_lines = self.name == "MF" && matches!(cobaltite_rules::unspecified::registry().decide("USR001", policy), cobaltite_rules::unspecified::Decision::Accept { .. });
        // The points of the BASIS mechanism, which the preprocessing decides where it meets them (T0484).
        for (i, code) in BASIS_POINTS.iter().enumerate() {
            self.basis_levels.0[i] = policy.level_of(code, cobaltite_rules::unspecified::registry().point(code));
        }
        self.condition_levels = CONDITION_POINTS.map(|code| policy.level_of(code, cobaltite_rules::unspecified::registry().point(code)));
        self
    }

    /// With OpenESQL as the precompiler, or not, as `--sql openesql` gives it.
    pub fn with_open_esql(self, open_esql: bool) -> Dialect {
        Dialect { open_esql, ..self }
    }

    /// With Db2 as the precompiler, or not, as `--sql db2` gives it.
    pub fn with_db2(self, db2: bool) -> Dialect {
        Dialect { db2, ..self }
    }

    /// Without the checks of the layout of the source which strict mode makes besides those of syntax: for
    /// the window syntax of ACUCOBOL-GT, fixed format, column 73, each window statement alone on its lines
    /// and no literal continued over their ends (BKUIUIWNSYS004, see [`crate::window1`]). For the checks of
    /// the syntax diagrams, whose sentences are written in free format, one to a line.
    pub fn without_layout_checks(self) -> Dialect {
        Dialect { layout_checks: false, ..self }
    }

    /// In which order COPY tries the extensions for the name of a copybook without one. Micro Focus
    /// tries those of COPYEXT in turn, by default "cbl,CPY" on Windows and ",cbl,cpy" on UNIX
    /// (HRCDRHCDIR27), so by the platform of the rules; if that is not known, both have to give
    /// the same file. GnuCOBOL see [`Dialect::copy_extensions_with`]. Others any.
    pub fn copy_extensions(&self) -> Extensions {
        self.copy_extensions_with(&[])
    }

    /// As [`Dialect::copy_extensions`], with the extensions which the project or the command line
    /// set (`[copybooks] extensions`), which are those of `-ext` for GnuCOBOL. GnuCOBOL tries
    /// the name as it is, then these, then ".CPY", ".CBL", ".COB", ".cpy", ".cbl", ".cob", all of
    /// them in one folder before the next, and no other: so cobc 3.2.0 did, run on 2026-12-19
    /// as `cobc -E [-ext inc] -I ../lib T.cbl` in the folder of T.cbl, with copybooks there
    /// and in ../lib, on Windows and on Linux (see `gnucobol_copybook_extensions` of the parser
    /// tests). Its guides give the same extensions in the same order, but the name as it is
    /// last, and say nothing of `-ext` but "Add default file extension" (7.1.8 "Locating
    /// Copybooks at Compilation Time" of the OpenCOBOL 1.1 Programmers Guide; 10.1.4 "Locating
    /// Copybooks" of the GnuCOBOL Programmer's Guide, 3.1; 2.1.8 of the GnuCOBOL 3.2 manual);
    /// what cobc 3.2 does wins, as for executing. Names are compared by the platform of the rules,
    /// not the computer this runs on: in their case on UNIX, as cobc 3.2.0 did on Linux on
    /// 2026-12-19 (`cobc -E T.cbl` with X.cpy, y.cpy, Z.CPY and z.cpy: COPY x and COPY Y were
    /// not found, COPY z took z.cpy), without case on Windows; where the platform is not known,
    /// both have to give the same file (see `gnucobol_copybook_names_by_platform` of the parser
    /// tests).
    pub fn copy_extensions_with(&self, explicit: &[String]) -> Extensions {
        if self.name == "GC" {
            let defaults = ["CPY", "CBL", "COB", "cpy", "cbl", "cob"].map(String::from);
            let explicit = explicit.iter().map(|e| e.trim().trim_start_matches('.').to_string());
            return Extensions::InEachFolder(std::iter::once(String::new()).chain(explicit).chain(defaults).collect(), self.name_case());
        }
        if self.name == "IBM" {
            return Extensions::InEachFolder(IBM_COPY_EXTENSIONS.iter().map(|e| e.to_string()).collect(), self.name_case());
        }
        if self.name != "MF" {
            return Extensions::Any;
        }
        let list = |text: &str| text.split(',').map(|e| e.trim().to_string()).collect::<Vec<_>>();
        // Names are compared in their case on UNIX, where COPYEXT tells to set "both upper and
        // lower case extensions" for programs from the mainframe "(UNIX only)", and without case
        // on Windows (HRCDRHCDIR27); where the platform is not known, both have to give the same
        // file. Not the computer this runs on.
        match (self.word_directives.copy_extensions, self.platform) {
            (Some(text), Some(Platform::Windows)) => Extensions::Only(list(text), NameCase::Ignored),
            (Some(text), Some(Platform::Unix)) => Extensions::Only(list(text), NameCase::Exact),
            (Some(text), None) => Extensions::EitherOf { windows: list(text), unix: list(text) },
            (None, Some(Platform::Windows)) => Extensions::Only(list(WINDOWS_COPYEXT), NameCase::Ignored),
            (None, Some(Platform::Unix)) => Extensions::Only(list(UNIX_COPYEXT), NameCase::Exact),
            (None, None) => Extensions::EitherOf { windows: list(WINDOWS_COPYEXT), unix: list(UNIX_COPYEXT) },
        }
    }

    /// The extensions tried for the file of -INC or ++INCLUDE of Micro Focus: with INC-FORMAT"PC", its
    /// default, a period in the name gives the extension, and those of COPYEXT are then not tried
    /// (GUID-EDF17D22 of Visual COBOL 11.0); without a period they are, as for COPY.
    pub fn library_include_extensions(&self, name: &str, explicit: &[String]) -> Extensions {
        let all = self.copy_extensions_with(explicit);
        if !name.contains('.') {
            return all;
        }
        let none = || vec![String::new()];
        match all {
            Extensions::Only(_, case) => Extensions::Only(none(), case),
            Extensions::EitherOf { .. } => Extensions::EitherOf { windows: none(), unix: none() },
            other => other,
        }
    }

    /// How the names of copybooks are compared with those of files, by the platform of the rules,
    /// not the computer this runs on: in their case on UNIX, without case on Windows; where the
    /// platform is not known, both have to give the same file.
    fn name_case(&self) -> NameCase {
        match self.platform {
            Some(Platform::Unix) => NameCase::Exact,
            Some(Platform::Windows) => NameCase::Ignored,
            None => NameCase::EitherOf,
        }
    }

    /// The name which COPY looks for, as written in the statement (a word, or a literal with its
    /// quotes), and the order of its extensions. With IBM in the z/OS UNIX shell (Programming
    /// Guide of Enterprise COBOL 6.4, p. 440, "Compiling in the z/OS UNIX shell"; the same text is
    /// in the Programming Guide of 4.2, SC23-8529-01):
    /// - "User-defined words are folded to uppercase. Literals are not folded. Because UNIX is
    ///   case sensitive, if your file-name is lowercase or mixed case, you must specify it as a
    ///   literal."
    /// - A literal "is used directly: as a file-name, a relative path name, or an absolute path
    ///   name", so with no extension.
    /// - A word for which "an environment variable of that name is defined" names the file by its
    ///   value ("text-name", p. 283), with no extension either.
    /// - Otherwise the names text-name.cpy, .CPY, .cbl, .CBL, .cob, .COB and text-name, "in this
    ///   order", in each folder ("Copy member search order" of the Language Reference of 6.4:
    ///   "When the compiler searches for a copy member in a z/OS UNIX directory ... with the
    ///   following extensions").
    ///
    /// Micro Focus folds the name by FOLD-COPY-NAME, or else if it is a word (see
    /// [`Dialect::fold_copy_name`]); the others look for it as written. A name from an environment
    /// variable is given as a literal.
    pub fn copy_lookup(&self, text_name: &str, explicit: &[String]) -> (String, Extensions) {
        if self.name != "IBM" {
            return (self.fold_copy_name(text_name), self.copy_extensions_with(explicit));
        }
        let exactly = Extensions::InEachFolder(vec![String::new()], self.name_case());
        if text_name.starts_with(['"', '\'']) {
            return (text_name.to_string(), exactly);
        }
        let word = text_name.to_uppercase();
        cobaltite_core::inputs::variable(&word);
        match std::env::var(&word) {
            Ok(file) => (format!("\"{file}\""), exactly),
            _ => (word, self.copy_extensions_with(explicit)),
        }
    }

    /// The name of a copybook, or of its library, as written in the statement (a word, or a literal
    /// with its quotes), as Micro Focus looks for it:
    /// - With FOLD-COPY-NAME in its case, whether it is a word or a literal (HRCDRHCDIR3G; cyadir of
    ///   Server Express 4.0 SP2).
    /// - Else a name without quotation marks in upper case, that of a library too: "If NOFOLDCOPYNAME
    ///   is set, text-names and unquoted external-file-name-literals are converted to upper case"
    ///   (the COPY statement of Visual COBOL 11.0 and 12.0, in English), "always" in the editions before
    ///   (HRLHLHCOMP02), and "library-name-literals not inside quotation marks are always converted to
    ///   upper case" in all. NOFOLDCOPYNAME is the default.
    /// - Else a literal as written.
    ///
    /// The other dialects look for it as written.
    pub fn fold_copy_name(&self, name: &str) -> String {
        match self.word_directives.fold_copy_name {
            Some(FoldCase::Upper) => name.to_uppercase(),
            Some(FoldCase::Lower) => name.to_lowercase(),
            None if self.folds_words_of_copy() && !name.starts_with(['"', '\'']) => name.to_uppercase(),
            None => name.to_string(),
        }
    }

    /// Whether COPY converts names without quotation marks to upper case though no directive says so
    /// (see [`Dialect::fold_copy_name`]).
    pub fn folds_words_of_copy(&self) -> bool {
        self.name == "MF" && self.word_directives.fold_copy_name.is_none()
    }

    /// The same for `EXEC SQL INCLUDE`: Pro*COBOL tries its default extension of source files
    /// first, "usually COB" (2.3.3.1 "Filename Extensions" of its guide, 12.2 and 23); the
    /// INCLUDE of OpenESQL "is the same as the COBOL COPY" (HRDBRHESQL0J). Others any.
    pub fn sql_include_extensions(&self) -> Extensions {
        match (self.pro_cobol, self.open_esql) {
            (Some(_), _) => Extensions::First(vec!["cob".to_string()]),
            (None, true) => self.copy_extensions(),
            (None, false) => Extensions::Any,
        }
    }

    /// Which folder a copybook is looked for in before the copybook paths. IBM under z/OS UNIX
    /// takes the current one, then the folders of -I and SYSLIB ("Copy member search order" of
    /// Enterprise COBOL 6.1 and 6.2; Programming Guide of 4.2, SC23-8529-01, pp. 283, 288 and
    /// 364). Micro Focus takes that of the main source program ("Copybook search order",
    /// HHBUCHCOMP0D), or the current one with COPYSEARCH"RM" and "RM-EXPANDED" (GUID-FBE3DF53).
    /// GnuCOBOL takes the current one, then -I: so cobc 3.2.0 did on 2026-12-19, run as `cobc -E -I
    /// lib main/T.cbl` from the folder above main, on Linux and on Windows, where it did not find
    /// a copybook next to T.cbl but found one in the current folder. Its guides say "The folder in
    /// which the program being compiled resides" (7.1.8 of the OpenCOBOL 1.1 Programmers Guide;
    /// 10.1.4 "Locating Copybooks" of the GnuCOBOL Programmer's Guide, 3.1); what cobc 3.2 does wins.
    /// The others take that of the program, as before.
    pub fn copy_first_folder(&self) -> FirstFolder {
        match (self.name, self.word_directives.copy_search) {
            ("IBM" | "GC", _) => FirstFolder::Working,
            ("MF", Some("RM")) => FirstFolder::OnlyWorking,
            ("MF", Some("RM-EXPANDED")) => FirstFolder::Working,
            _ => FirstFolder::OfSource,
        }
    }

    /// The folders which are looked in after the copybook paths, and where those come (see
    /// [`Later`]): COBCPY, as the command line or the project gives it, for Micro Focus and
    /// GnuCOBOL; no other dialect reads it.
    ///
    /// - GnuCOBOL: the current folder, -I, then COBCPY, each folder with all its extensions before
    ///   the next, and the library a folder under those of COBCPY too: so cobc 3.2.0 did on Windows
    ///   and on Linux on 2026-12-25 (`COBCPY=... cobc -E [-I ...] main/T.cbl`).
    /// - Micro Focus: "Copybook search order" (HHBUCHCOMP0D) gives the folder of the library or of
    ///   the main source program, the copybook paths of the project and the folders of COBCPY in
    ///   their order (指定順); from 4.0 on in this order, in 2.1 to 3.0 with the copybook paths first.
    ///   Before 2.1, 6.6.1 "Search order" of the Compiler chapter of Server Express 4.0 SP2 names
    ///   only the folder and COBCPY: where the copybook paths come against COBCPY is not known.
    /// - COPYPATH lists the folders in place of COBCPY from 2.3 Update 2 on, when the command line
    ///   (`cobol`, `cob`) compiles; up to 2.3 Update 1 it is "無効" for UNIX and unmanaged Windows
    ///   code, as it was for .NET in Visual Studio only (HRCDRHCDIRCQ of each version).
    /// - A name with a folder is looked for in these folders too before Object COBOL 4.1 only (system-reference-1-45 of
    ///   COBOL for UNIX, HP MPE/iX 5.0, against 5.6.1 and 5.6.2 of cycomp of Object COBOL 4.1).
    /// - COPYSEARCH"RM" looks only in the current folder; "RM-EXPANDED" also in COBCPY, "the same
    ///   as RM" otherwise (GUID-FBE3DF53), which does not tell where the copybook paths come.
    pub fn copy_later(&self, cobcpy: &[PathBuf]) -> Later {
        let at = |v: &str| self.versions.iter().position(|x| *x == v);
        // No version is the latest.
        let from = |v: &str| self.version.and_then(at).map_or(true, |here| at(v).is_some_and(|first| here >= first));
        match self.name {
            "GC" => Later { folders: cobcpy.to_vec(), order: PathsOrder::AfterFirst, under_library: true, ..Later::default() },
            "MF" => {
                let search = self.word_directives.copy_search;
                let copy_dirs: Vec<PathBuf> = match from("VC-11.0") {
                    true => self.word_directives.copy_dirs.lines().flat_map(|folder| copy_path_folders(folder, self.version, self.platform)).collect(),
                    false => Vec::new(),
                };
                if search == Some("RM") {
                    return Later { copy_dirs, ..Later::default() };
                }
                // `set COBCPY=...` of `cobopt` and COBOPT sets the variable of the compiler, whatever it had (10.2.2.1.2 of cycobc, Server Express 4.0 SP2).
                let cobcpy = self.outside.and_then(|o| o.cobcpy.as_deref()).unwrap_or(cobcpy);
                let (folders, or_none) = match self.word_directives.copy_path.filter(|_| from("VC-2.3-U2")) {
                    None => (cobcpy.to_vec(), None),
                    Some(CopyPath::Listed(list)) => (copy_path_folders(list, self.version, self.platform), None),
                    Some(CopyPath::No) => (cobcpy.to_vec(), Some("the page of COPYPATH does not tell whether with NOCOPYPATH the compiler looks in the folders of COBCPY again or in none (HRCDRHCDIRCQ)")),
                };
                let order = match () {
                    _ if search == Some("RM-EXPANDED") => PathsOrder::NotKnown("COPYSEARCH\"RM-EXPANDED\" adds COBCPY to \"RM\", and its page does not tell where the copybook paths come against COBCPY (GUID-FBE3DF53)"),
                    _ if from("VC-4.0") => PathsOrder::AfterFirst,
                    _ if from("VC-2.1") => PathsOrder::BeforeFirst,
                    _ => PathsOrder::NotKnown("the manual of this version names only the folder of the program and COBCPY (6.6.1 \"Search order\" of the Compiler chapter of Server Express 4.0 SP2), so where the copybook paths come against COBCPY is not known"),
                };
                // The last `set COBCPY` counts in place of the folders given, though what it sets is not told.
                let is_listed = matches!(self.word_directives.copy_path, Some(CopyPath::Listed(_))) && from("VC-2.3-U2");
                let untold = self.outside.and_then(|o| o.cobcpy_untold.clone()).filter(|_| !is_listed);
                let folders = if untold.is_some() { Vec::new() } else { folders };
                Later { folders, order, under_library: false, or_none, for_names_with_folders: !from("OC-4.1"), untold, copy_dirs }
            }
            _ => Later::default(),
        }
    }

    /// What to tell where a line `set COBCPY=...` of `cobopt` or COBOPT counts in place of the folders of COBCPY which were given (`by` the
    /// option or the setting), see [`Directives::cobcpy_instead`]; none where COBCPY is not looked in, as with COPYPATH.
    pub fn cobcpy_instead(&self, given: &[PathBuf], by: &str) -> Option<String> {
        let outside = self.outside.filter(|_| self.name == "MF")?;
        let is_looked_in = outside.cobcpy.as_ref().is_some_and(|set| self.copy_later(&[]).folders == *set);
        outside.cobcpy_instead(given, by).filter(|_| is_looked_in)
    }

    /// Whether the library of `COPY X OF LIB` is an environment variable which names its folders,
    /// or a literal which is one, as for IBM in the z/OS UNIX shell (see
    /// [`cobaltite_cobol::library_folders`]). Else the library is a folder under each folder which
    /// is looked in.
    pub fn copy_library_from_environment(&self) -> bool {
        self.name == "IBM"
    }

    /// The same for `EXEC SQL INCLUDE`: Pro*COBOL "searches first in the current directory, then
    /// in the directory specified by INCLUDE" (the INCLUDE option of its guide, 8.0.5 to 26); the
    /// INCLUDE of OpenESQL as COPY (HRDBRHESQL0J). Others as before.
    pub fn sql_include_first_folder(&self) -> FirstFolder {
        match (self.pro_cobol, self.open_esql) {
            (Some(_), _) => FirstFolder::Working,
            (None, true) => self.copy_first_folder(),
            (None, false) => FirstFolder::OfSource,
        }
    }

    /// The same as [`Dialect::copy_later`] for `EXEC SQL INCLUDE`: that of OpenESQL "is the same as
    /// the COBOL COPY" (HRDBRHESQL0J); Pro*COBOL looks in the current folder, the folders of INCLUDE=
    /// and those of copybooks (the INCLUDE option of its guide, 8.0.5 to 26), not in COBCPY.
    pub fn sql_include_later(&self, cobcpy: &[PathBuf]) -> Later {
        match (self.pro_cobol, self.open_esql) {
            (None, true) => self.copy_later(cobcpy),
            _ => Later::default(),
        }
    }

    /// Why a file next to the program is not taken where the first folder is the current one
    /// (see [`Dialect::copy_first_folder`] and [`Dialect::sql_include_first_folder`]).
    pub fn working_folder_why(&self, include: bool) -> &'static str {
        match (include, self.pro_cobol, self.name) {
            (true, Some(_), _) => "Pro*COBOL \"searches first in the current directory\", then in the folders of INCLUDE, not in that of the program (the INCLUDE option of its guide, 8.0.5 to 26)",
            (_, _, "IBM") => "IBM looks in the current folder, then in the copybook paths (-I, SYSLIB), not in that of the program (\"Copy member search order\", rlcdscopc; Programming Guide of 4.2, SC23-8529-01, p. 283)",
            (_, _, "GC") => "cobc 3.2 looks in the current folder, then in the copybook paths (-I), not in that of the program, unlike its guides (\"Locating Copybooks\" of the Programmer's Guide)",
            _ => "with COPYSEARCH\"RM\" and \"RM-EXPANDED\" Micro Focus looks in the current folder, not in that of the source (GUID-FBE3DF53)",
        }
    }

    /// Micro Focus with the directives from outside the source, which come before those of
    /// `$SET` (see [`Directives`]). Others do not have them. Gives what is wrong with the
    /// directives which change the words, as [`Dialect::set_words`] does.
    pub fn with_outside(self, directives: &Directives) -> Result<Dialect, String> {
        static KEPT: Mutex<Vec<&'static Directives>> = Mutex::new(Vec::new());
        if self.name != "MF" || *directives == Directives::default() {
            return Ok(self);
        }
        let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
        let found = match kept.iter().find(|k| **k == directives) {
            Some(k) => *k,
            None => {
                let new: &'static Directives = Box::leak(Box::new(directives.clone()));
                kept.push(new);
                new
            }
        };
        let mut word_directives = self.word_directives;
        let mut words = self.words.cloned().unwrap_or_default();
        let mut problems = Vec::new();
        for t in &found.outside {
            word_directives = word_directives.set(t, self.version);
            let this = Dialect { word_directives, ..self };
            problems.extend(this.set_words(t, &mut words));
        }
        if !problems.is_empty() {
            return Err(problems.join("; "));
        }
        let dialect = Dialect { word_directives, outside: Some(found), ..self };
        Ok(if self.words.map_or(words.is_empty(), |w| *w == words) { dialect } else { dialect.changed(&words) })
    }

    /// The same words are kept once, so that a dialect can be copied.
    fn changed(self, words: &BTreeMap<String, Word>) -> Dialect {
        static KEPT: Mutex<Vec<&'static BTreeMap<String, Word>>> = Mutex::new(Vec::new());
        if words.is_empty() {
            return Dialect { words: None, ..self };
        }
        let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
        let found = match kept.iter().find(|k| **k == words) {
            Some(k) => *k,
            None => {
                let new: &'static BTreeMap<String, Word> = Box::leak(Box::new(words.clone()));
                kept.push(new);
                new
            }
        };
        Dialect { words: Some(found), ..self }
    }

    /// With what `$SET` and `>>SET` in these directives do to the reserved words, see
    /// [`Dialect::set_words`].
    /// For Micro Focus, with what `$SET` does with the directives which change its reserved
    /// words, see [`WordDirectives`].
    /// A file of directives which `DIRECTIVES` or `USE` names is read in its place. One which is
    /// not there changes nothing here; the semantic analysis tells of it.
    pub fn with_directives(self, directives: impl IntoIterator<Item = Rc<Tree>>) -> Dialect {
        if self.name == "MF" {
            let expanded = |t: String| self.outside.and_then(|o| o.expand(&t).ok()).unwrap_or(t);
            let texts: Vec<String> = directives.into_iter().filter_map(|d| set_text(&d)).map(expanded).collect();
            let mut word_directives = self.word_directives;
            let mut words = self.words.cloned().unwrap_or_default();
            for t in &texts {
                word_directives = word_directives.set(t, self.version);
                let this = Dialect { word_directives, ..self };
                // What is wrong with them is told by `ReservedWords` when the source is read.
                this.set_words(t, &mut words);
            }
            let dialect = Dialect { word_directives, ..self };
            return if self.words.map_or(words.is_empty(), |w| *w == words) { dialect } else { dialect.changed(&words) };
        }
        if self.name != "GC" {
            return self;
        }
        let mut words = self.words.cloned().unwrap_or_default();
        for text in directives.into_iter().filter_map(|d| set_text(&d)) {
            self.set_words(&text, &mut words);
        }
        if self.words.map_or(words.is_empty(), |w| *w == words) { self } else { self.changed(&words) }
    }

    /// The dialect with the directives in the source of `root`, from its top, as [`Dialect::check`] applies them.
    pub fn with_source_directives(self, root: &Tree) -> Dialect {
        let mut directives = Vec::new();
        directives_in(root, &mut directives);
        self.with_directives(directives)
    }

    /// What `$SET` or `>>SET` with this text after `SET` does to the reserved words, from
    /// where it is on. Gives what is wrong with it.
    /// For GnuCOBOL this is measured with cobc 3.2: `ADDRSV "word"` reserves a word, without
    /// the syntax which starts with it; `ADDSYN "reserved" = "word"` makes a word which is not
    /// reserved stand for a word which the dialect reserves; `OVERRIDE` does so too, and the
    /// reserved word is no longer reserved; `MAKESYN "reserved" = "reserved"` makes the second
    /// stand for the first. cobc does not compile anything with `REMOVE`, and some forms of
    /// these which are not supported here.
    /// For Micro Focus it is from the pages of the directives in the manual of Visual COBOL 11.0
    /// (HRCDRHCDIR12, 13, 4C, 50 and 5L) and of Server Express 2.0 (`cyadir.htm`): `ADDRSV` takes
    /// one or more words, and so does `REMOVE`, which takes them out of the list; `OVERRIDE`
    /// takes one or more pairs, and `ADDSYN` and `MAKESYN` one pair; in the last three the `=`
    /// must have spaces around it. What is not a reserved word cannot be aliased, and what is one
    /// cannot be the word of an `ADDSYN` or `OVERRIDE`.
    pub fn set_words(&self, text: &str, words: &mut BTreeMap<String, Word>) -> Vec<String> {
        let mut problems = Vec::new();
        // The reserved words are kept in upper case, whatever the case in the quotes.
        let parts: Vec<SetPart> = set_parts(text)
            .into_iter()
            .map(|p| match p {
                SetPart::Text(t) => SetPart::Text(t.to_ascii_uppercase()),
                SetPart::Parenthesized(t) => SetPart::Parenthesized(t.to_ascii_uppercase()),
                other => other,
            })
            .collect();
        let is_reserved = |w: &str, words: &BTreeMap<String, Word>| match words.get(w) {
            Some(Word::NotReserved) => false,
            Some(_) => true,
            None => self.reserves_itself(w) == Some(true),
        };
        let mut i = 0;
        while i < parts.len() {
            let SetPart::Name(name) = &parts[i] else {
                i += 1;
                continue;
            };
            i += 1;
            let name = name.replace('-', "");
            if self.name == "MF" {
                match name.as_str() {
                    "ADDRSV" | "REMOVE" => {
                        let before = i;
                        while let Some(SetPart::Text(word) | SetPart::Parenthesized(word)) = parts.get(i) {
                            words.insert(word.clone(), if name == "ADDRSV" { Word::Reserved } else { Word::NotReserved });
                            i += 1;
                        }
                        if i == before {
                            problems.push(format!("{name} needs a word in quotes"));
                            break;
                        }
                    }
                    "ADDSYN" | "MAKESYN" | "OVERRIDE" => {
                        // Its syntax has one, and only the example of the command line of cob has two (HRCDRHCDIR13).
                        if parts[i..].windows(2).any(|w| w == [SetPart::Equals, SetPart::Equals]) {
                            problems.push(format!("{name} has one equals sign between its words, not == (HRCDRHCDIR13: \"rsv-word\" = \"user-word\")"));
                            break;
                        }
                        if has_unspaced_equals(text) {
                            problems.push(format!("the equals sign of {name} must be surrounded by spaces"));
                            break;
                        }
                        let once = name != "OVERRIDE";
                        let mut done = 0;
                        while !once || done == 0 {
                            let [SetPart::Text(first), SetPart::Equals, SetPart::Text(second), ..] = &parts[i..] else { break };
                            i += 3;
                            done += 1;
                            if !is_reserved(first, words) {
                                problems.push(format!("'{first}' is not a reserved word"));
                            } else if name == "MAKESYN" {
                                if !is_reserved(second, words) {
                                    problems.push(format!("'{second}' is not a reserved word"));
                                } else {
                                    words.insert(second.clone(), Word::Alias(first.clone()));
                                }
                            } else if is_reserved(second, words) {
                                problems.push(format!("'{second}' is already reserved"));
                            } else {
                                words.insert(second.clone(), Word::Alias(first.clone()));
                                if name == "OVERRIDE" {
                                    words.insert(first.clone(), Word::NotReserved);
                                }
                            }
                        }
                        if done == 0 || matches!(parts.get(i), Some(SetPart::Text(_) | SetPart::Parenthesized(_) | SetPart::Equals)) {
                            problems.push(format!("{name} needs \"word\" = \"word\""));
                            break;
                        }
                    }
                    // The page of the directive of each product names its levels up to its own
                    // (HRCDRHCDIR4E, cyadir), and none says what a later one does there.
                    "MF" | "MFLEVEL" | "LANGLEVEL" => {
                        let given = match parts.get(i) {
                            Some(SetPart::Text(level) | SetPart::Parenthesized(level)) => level.parse::<u32>().ok(),
                            _ => None,
                        };
                        let own = self.micro_focus_level().unwrap_or(u32::MAX);
                        if let Some(given) = given.filter(|g| *g > own) {
                            problems.push(format!(
                                "not supported: {name}\"{given}\" with {}, whose levels go up to {own}: its manual does not say what a later level does",
                                self.full_title()
                            ));
                        }
                    }
                    _ => {}
                }
                continue;
            }
            if !["ADDRSV", "ADDSYN", "MAKESYN", "OVERRIDE"].contains(&name.as_str()) {
                continue;
            }
            match (&parts[i..], name.as_str()) {
                ([SetPart::Text(word), SetPart::Text(_), ..], "ADDRSV") => {
                    problems.push(format!("not supported: ADDRSV with more than \"{word}\""));
                    break;
                }
                ([SetPart::Text(word), ..], "ADDRSV") => {
                    words.insert(word.clone(), Word::Reserved);
                    i += 1;
                }
                ([SetPart::Text(first), SetPart::Equals, SetPart::Text(second), ..], _) => {
                    i += 3;
                    let default = self.reserves_itself(first) != Some(false);
                    if !default {
                        problems.push(format!("'{first}' is not a default reserved word, so cannot be aliased"));
                    } else if name == "MAKESYN" && !is_reserved(second, words) {
                        problems.push(format!("'{second}' is not a reserved word"));
                    } else if name != "MAKESYN" && is_reserved(second, words) {
                        problems.push(format!("'{second}' is already reserved"));
                    } else {
                        words.insert(second.clone(), Word::Alias(first.clone()));
                        if name == "OVERRIDE" {
                            words.insert(first.clone(), Word::NotReserved);
                        }
                    }
                }
                _ => {
                    problems.push(format!("not supported: {name} in this form"));
                    break;
                }
            }
        }
        problems
    }

    /// Whether the dialect reserves the word; `None` if its reserved words are
    /// not known. Words which are only reserved in some contexts do not count.
    pub fn reserves(&self, word: &str) -> Option<bool> {
        match self.words.and_then(|w| w.get(&word.to_ascii_uppercase())) {
            Some(Word::NotReserved) => Some(false),
            Some(_) => Some(true),
            None => self.reserves_itself(word),
        }
    }

    /// Whether ILGEN, DOTNET or JVMGEN reserves the word in this version of Micro Focus: column NET of the table of
    /// Server Express 4.0 SP1 (lhares01) to Enterprise Developer 2.3 (HRLHLHARES01U005), MGD from 2.3
    /// Update 1 on. A line of the list is the word, the version whose table has it first, and the one which no
    /// longer has it, if any: PARENT is in those of 2.3 Update 1 to 5.0. From 10.0 on they are the English tables, as in
    /// `releases/MF.toml`. Earlier products have no such column.
    fn reserves_for_managed(&self, word: &str) -> bool {
        let place = |version: &str| self.versions.iter().position(|v| *v == version);
        // Without a version it is the latest.
        let own = self.version.and_then(place).unwrap_or(self.versions.len());
        self.name == "MF"
            && self.word_directives.is_managed()
            && include_str!("../words/MF-MANAGED.txt").lines().any(|line| {
                let mut parts = line.split_whitespace();
                parts.next().is_some_and(|w| w.eq_ignore_ascii_case(word))
                    && parts.next().and_then(place).is_some_and(|since| since <= own)
                    && parts.next().and_then(place).is_none_or(|until| own < until)
            })
    }

    /// As [`Dialect::reserves`], by the list of the dialect alone.
    fn reserves_itself(&self, word: &str) -> Option<bool> {
        // Those of GnuCOBOL are what `cobc --list-reserved` of 3.2 gives, with
        // `-freserved-words` for the other lists, without those which it calls context
        // sensitive. From the manuals: the Enterprise COBOL Language References 4.2 to
        // 6.4, ILE COBOL 7.3 Reference, the HP
        // COBOL Manual for TNS/E, the RM/COBOL 12 Language Reference, and those of NetCOBOL V10.2 to V12.2 (what V13
        // added is not known). Those of Micro Focus are in `words/mf`, one file for each table
        // of a product (HRLHLHARES01U005, `lhares01`, `lrares`; see `releases/MF.toml`): a word
        // with the level from which the table reserves it, or `OO` for those which it reserves
        // only with MF-OO. Left out are what the tables of 2.1 to 5.0 call context-sensitive
        // (HRLHLHARES04), and `CHAR-VARYING` from 6.0 on, which the context tables of 6.0 to
        // 11.0 leave out though they list every other SQL type, as `BLOB` and `CHAR`. Those of
        // ISO are from a draft of 2014 and its list of changes; those of 1985 are the ones on
        // which cobc and the manual of IBM agree. Not known are those of 2023. For Micro Focus,
        // the directives tell which are reserved, see [`WordDirectives`]: those of MF are in
        // `words/mf`, the others from the table of Visual COBOL 8.0 (HRLHLHARES01U005).
        if self.name == "MF" && (self.word_directives.reserves(word) || self.reserves_for_managed(word)) {
            return Some(true);
        }
        if self.name == "MF" {
            if self.word_directives.no_mf {
                return Some(false);
            }
            // The level of MF in the source, else that of the version; the table is that of
            // the version (HRCDRHCDIR4E: the level chooses the words of the product's table).
            let level = self.word_directives.mf_level.map(u32::from).or(self.micro_focus_level())?;
            let table = micro_focus_table(self.micro_focus_version().0);
            return Some(table.lines().any(|line| {
                let mut parts = line.trim_end().split(' ');
                parts.next().is_some_and(|w| w.eq_ignore_ascii_case(word))
                    && match parts.next() {
                        Some("OO") => self.word_directives.mf_oo,
                        Some(since) => since.parse::<u32>().is_ok_and(|since| since <= level),
                        None => false,
                    }
            }));
        }
        let words = match self.name {
            "ISO" => match self.version {
                Some("1985") => include_str!("../words/ISO1985.txt"),
                Some("2002") => include_str!("../words/ISO2002.txt"),
                Some("2014") => include_str!("../words/ISO2014.txt"),
                _ => return None,
            },
            "IBM" => include_str!("../words/IBM.txt"),
            "FUJITSU" => include_str!("../words/FUJITSU.txt"),
            "ILE" => include_str!("../words/ILE.txt"),
            "GC" => match self.list {
                None => include_str!("../words/GC.txt"),
                Some("acu") => include_str!("../words/gnucobol/acu.txt"),
                Some("bs2000") => include_str!("../words/gnucobol/bs2000.txt"),
                Some("cobol2002") => include_str!("../words/gnucobol/cobol2002.txt"),
                Some("cobol2014") => include_str!("../words/gnucobol/cobol2014.txt"),
                Some("cobol85") => include_str!("../words/gnucobol/cobol85.txt"),
                Some("gcos") => include_str!("../words/gnucobol/gcos.txt"),
                Some("ibm") => include_str!("../words/gnucobol/ibm.txt"),
                Some("mf") => include_str!("../words/gnucobol/mf.txt"),
                Some("mvs") => include_str!("../words/gnucobol/mvs.txt"),
                Some("realia") => include_str!("../words/gnucobol/realia.txt"),
                Some("rm") => include_str!("../words/gnucobol/rm.txt"),
                Some(_) => return None,
            },
            "TANDEM" => include_str!("../words/TANDEM.txt"),
            "RM" => include_str!("../words/RM.txt"),
            _ => return None,
        };
        // After a word is the version it came with, if not with the first, and then
        // the one which no longer reserves it, if any. A word can have more lines.
        let own = self.version.and_then(|v| self.age(v));
        Some(words.lines().any(|line| {
            let mut parts = line.split(' ');
            parts.next().is_some_and(|w| w.eq_ignore_ascii_case(word))
                && parts.next().is_none_or(|since| self.age(since) <= own)
                && parts.next().is_none_or(|until| own < self.age(until))
        }))
    }

    /// Words which the source defines as names of data, files or indexes, and which this
    /// dialect does not reserve, though some syntax starts with them. If that is syntax
    /// of other dialects, the names are meant.
    pub fn names(&self, grammars: &Grammars, source: &[Data]) -> Option<Names> {
        let grammar = grammars.grammar_id(crate::COBOL)?;
        let directives = source.iter().filter_map(|d| match d {
            Data::Tree(t) => as_directive(t),
            _ => None,
        });
        let this = self.with_directives(directives);
        // FLAG only tells what to object to; the compiler reads the same.
        let this = Dialect { word_directives: WordDirectives { flag: None, ..this.word_directives }, ..this };
        let this = &this;
        let is_one =|w: &String| grammars.has_word(w) && this.reserves(w) == Some(false);
        let words: BTreeSet<Arc<str>> = declared(source).into_iter().filter(is_one).map(Arc::from).collect();
        let has_own = (this.name == "GC" || this.name == "MF") && (this.list.is_some() || this.words.is_some());
        let free = words.iter().filter(|w| has_own && this.frees(w)).cloned().collect();
        // The syntax of managed code is not marked as such, but a source which defines one of its words is native,
        // unless a directive says that it is managed.
        let is_managed = |w: &String| MANAGED_OR_ISO2002.contains(&w.as_str());
        let absent = match this.name {
            "MF" if !this.word_directives.is_managed() => declared_items(source).into_iter().filter(is_managed).map(Arc::from).filter(|w: &Arc<str>| words.contains(w)).collect(),
            _ => BTreeSet::new(),
        };
        (!words.is_empty()).then(|| Names::new(grammars, grammar, words, &|m| !this.allows(m)).with_free(free).with_absent(absent))
    }

    /// All which this dialect does not have: the syntax, and names which are
    /// reserved words. Each with where it is.
    /// `apart` are the trees of what was parsed on its own, as compiler directives and COPY
    /// statements, whose words the objections to them name.
    pub fn check(&self, uses: &[DialectUse], tree: Option<&Rc<Tree>>, apart: &[Rc<Tree>]) -> Vec<(TokenRef, String)> {
        let (window1, window1_set) = {
            let mut directives = Vec::new();
            if let Some(t) = tree {
                directives_in(t, &mut directives);
            }
            self.window1_directives(tree, &directives)
        };
        let (this, reserved_names) = match tree {
            Some(t) => self.reserved_name_uses(t),
            None => (*self, Vec::new()),
        };
        let all_words = Words::of(tree.into_iter().chain(apart));
        // The limits of the window syntax of ACUCOBOL-GT (BKUIUIWNSYS004, see crate::window1).
        let window1 = window1.into_iter().chain(tree.filter(|_| self.name == "MF" && window1_set).map(|t| crate::window1::objections(t, apart, self.layout_checks)).unwrap_or_default());
        let window1 = window1.map(|(token, needs)| {
            let word = all_words.starting_with(&token);
            let say = format!("{}: {} with PREPROCESS\"window1\": {needs} ({}).", word.text(), self.full_title(), crate::window1::PAGE);
            (word, say)
        });
        let syntax = this.objections(uses).into_iter().map(|u| {
            // It takes nothing, and is about the word behind it.
            let word = if u.mark.rule.ends_with(OUTSIDE_AREA_A) { all_words.behind(&u.first) } else { all_words.starting_with(&u.first) };
            let text = this.explain(&u.mark, word.text());
            (word, text)
        });
        let names = reserved_names.into_iter().map(|r| (r.word, format!("{} is a reserved word of {}{}.", r.text, self.full_title(), r.by)));
        // cobc 3.2 does not compile anything with these.
        let has_own = self.name == "GC" && (self.list.is_some() || self.words.is_some());
        let freed = tree.filter(|_| has_own).map(|t| keywords(t, &[])).unwrap_or_default().into_iter().filter_map(|t| {
            let word = all_words.starting_with(&t);
            let text = word.text().to_string();
            let say = format!("{text} is no reserved word of {} with these rules, so it cannot be used as one.", self.full_title());
            self.frees(&text).then_some((word, say))
        });
        // Syntax which needs a word is only there where it is reserved (HRLHLHNOTN), so
        // Micro Focus with NOMF, NOANS85 or a lower level of MF lacks what needs the words which
        // these drop.
        // So too the words of early release of COBOL 3.2 (`ER`), which are reserved only when added: "COMP-6 is now
        // supported ... you need to set the following directives: COMP-6 ADDRSV(COMP-6)" (changes.1, V3.0).
        let drops = self.name == "MF" && (this.word_directives.drops_words() || this.has_early_release());
        let dropped = tree.filter(|_| drops).map(|t| keywords(t, NOT_KEYWORDS)).unwrap_or_default().into_iter().filter_map(|t| {
            let word = all_words.starting_with(&t);
            let text = word.text().to_string();
            if this.reserves(&text) != Some(false) {
                return None;
            }
            if this.early_release(&text) {
                let say = format!("{text} is no reserved word of {}, so it cannot be used as one: it is early release, reserved only with ADDRSV.", self.full_title());
                return Some((word, say));
            }
            let default = Dialect { word_directives: WordDirectives::NONE, ..this };
            let is_dropped = this.word_directives.drops_words() && default.reserves(&text) == Some(true);
            let say = || format!("{text} is no reserved word of {} with {}, so it cannot be used as one.", self.title, this.word_directives);
            is_dropped.then(|| (word, say()))
        });
        // A relative subscript of OS/VS COBOL has an index name, one of the standard of 1985 a data
        // name too (HRLHLHCLANU045F002 of Enterprise Developer 11.0): the grammar does not know
        // which a name is.
        let flag = this.word_directives.flags_errors().filter(|f| self.name == "MF" && matches!(*f, "OSVS" | "DOSVS"));
        let relative = tree.filter(|_| flag.is_some()).map(relative_by_data_names).unwrap_or_default().into_iter().filter_map(|s| {
            let word = all_words.starting_with(&s.start_token()?);
            let flag = flag.unwrap_or_default();
            let severity = this.word_directives.flag_as.unwrap_or('S');
            let say = format!(
                "{}: {} with FLAG\"{flag}\" and FLAGAS\"{severity}\" does not take this relative subscript of a data name, as {flag} only has index names there.",
                word.text(),
                self.title
            );
            Some((word, say))
        });
        // What only the files of a format have (HRLHLHPDF209, HRLHLHPDF401 and HRLHLHRWRI0G of
        // Enterprise Developer 11.0): the grammar does not know which format a file has.
        let flag = this.word_directives.flags_errors().filter(|f| self.name == "MF" && matches!(*f, "OSVS" | "DOSVS" | "VSC2"));
        let formats = tree.filter(|_| flag.is_some()).map(|t| by_file_formats(t, flag.unwrap_or_default())).unwrap_or_default().into_iter().filter_map(|(token, what)| {
            let word = all_words.starting_with(&token);
            let flag = flag.unwrap_or_default();
            let severity = this.word_directives.flag_as.unwrap_or('S');
            let say = format!(
                "{}: {} with FLAG\"{flag}\" and FLAGAS\"{severity}\" does not take this {what}, as {flag} does not have it.",
                word.text(),
                self.title
            );
            Some((word, say))
        });
        // With FLAG"OSVS", FLAG"DOSVS" and FLAG"VSC2" no function can be defined: the REPOSITORY
        // paragraph, the prototypes and the definitions are flagged for them (HRLHLHPDF101 of
        // Enterprise Developer 11.0). So what follows a name in parentheses without FUNCTION is a
        // subscript, and an arithmetic expression in it is the subscript of Micro Focus and the
        // standard of 2002 (HRLHLHCLANU045F002), which these do not have.
        let flag = this.word_directives.flags_errors().filter(|f| self.name == "MF" && matches!(*f, "OSVS" | "DOSVS" | "VSC2"));
        let subscripts = tree.filter(|_| flag.is_some()).map(arithmetic_subscripts).unwrap_or_default().into_iter().filter_map(|(token, _)| {
            let word = all_words.starting_with(&token);
            let flag = flag.unwrap_or_default();
            let severity = this.word_directives.flag_as.unwrap_or('S');
            let say = format!(
                "{}: {} with FLAG\"{flag}\" and FLAGAS\"{severity}\" does not take this arithmetic expression as a subscript, as {flag} does not have it.",
                word.text(),
                self.title
            );
            Some((word, say))
        });
        // An arithmetic expression as a subscript came with Server Express 4.0 SP1: lhclan24 of its lhclan draws it, and
        // lrclan24 of Net Express 3.0 to 4.0 and Server Express 2.2 does not. The grammar takes a subscripted item and a
        // function without its keyword as one.
        let is_before = ["MF<12", "MF=NE-4.0"].iter().any(|t| Term::new(t).is_some_and(|t| t.covers(&this)));
        let expressions = tree.filter(|_| is_before && flag.is_none()).map(expression_subscripts).unwrap_or_default().into_iter().map(|token| {
            let word = all_words.starting_with(&token);
            let say = format!(
                "{}: {} does not have an arithmetic expression as a subscript, which came with Server Express 4.0 SP1.",
                word.text(),
                self.full_title()
            );
            (word, say)
        });
        // What only the file control section and data division tell: a split key in READ and START
        // (HRLHLHPDFB10IMG and HRLHLHPDFC18IMG), and a procedure pointer as the program of CALL
        // (GUID-53ED6D97). The grammar takes all of them for data names.
        let split_keys = tree.filter(|_| flag.is_some()).map(split_key_uses).unwrap_or_default();
        let pointers = tree.filter(|_| flag.is_some()).map(procedure_pointer_calls).unwrap_or_default();
        // A comparison with the key on the right in SEARCH ALL is OSVS alone (HRLHLHPDFC06IMG).
        let reversed = tree.filter(|_| flag == Some("VSC2")).map(reversed_search_keys).unwrap_or_default();
        let contextual = split_keys.into_iter().chain(pointers).chain(reversed).filter_map(|(token, what)| {
            let word = all_words.starting_with(&token);
            let flag = flag.unwrap_or_default();
            let severity = this.word_directives.flag_as.unwrap_or('S');
            let say = format!(
                "{}: {} with FLAG\"{flag}\" and FLAGAS\"{severity}\" does not take this {what}, as {flag} does not have it.",
                word.text(),
                self.title
            );
            Some((word, say))
        });
        let right_names = tree.filter(|_| flag.is_some()).map(relative_subscript_data_names).unwrap_or_default().into_iter().filter_map(|(token, what)| {
            let word = all_words.starting_with(&token);
            let flag = flag.unwrap_or_default();
            let severity = this.word_directives.flag_as.unwrap_or('S');
            let say = format!(
                "{}: {} with FLAG\"{flag}\" and FLAGAS\"{severity}\" does not take this {what}, as {flag} does not have it.",
                word.text(),
                self.title
            );
            Some((word, say))
        });
        // Format 3 of WRITE (record sequential) has NOT INVALID KEY and END-WRITE, which VS COBOL II
        // does not have; format 4 (relative and indexed) has them in VS COBOL II (HRLHLHPDFC33IMG,
        // HRLHLHPDFC34IMG of Enterprise Developer 11.0). The grammar takes both for format 4.
        let write_flag = flag.filter(|f| *f == "VSC2");
        let level = this.word_directives.vsc2.unwrap_or(4);
        let writes = tree.filter(|_| write_flag.is_some()).map(|t| by_write_formats(t, write_flag.unwrap_or_default(), level)).unwrap_or_default().into_iter().filter_map(|(token, what)| {
            // VS COBOL II has format 3, and so INVALID KEY.
            if what.starts_with("INVALID KEY") {
                return None;
            }
            let word = all_words.starting_with(&token);
            let flag = write_flag.unwrap_or_default();
            let severity = this.word_directives.flag_as.unwrap_or('S');
            let say = format!(
                "{}: {} with FLAG\"{flag}\" and FLAGAS\"{severity}\" does not take this {what}, as {flag} does not have it.",
                word.text(),
                self.title
            );
            Some((word, say))
        });
        // KEY after INVALID, which Micro Focus draws as required in WRITE and, from level 20 on,
        // REWRITE; the grammar takes it as optional, as for the other statements.
        let micro_focus = self.name == "MF";
        let mf_level = this.micro_focus_level();
        let bare = tree.filter(|_| micro_focus).map(|t| bare_invalid_keys(t, mf_level)).unwrap_or_default().into_iter().map(|(token, what)| {
            let word = all_words.starting_with(&token);
            let say = format!("{}: {} has no {what}.", word.text(), self.full_title());
            (word, say)
        });
        // OCCURS is not for level 01, 66, 77 or 88 in the standard (5.8.3 of ANSI X3.23-1985,
        // 13.16.36.2 of the FCD of 2001, 13.18.37.2 of the CD 1.2 of 2009); the grammar takes it
        // at any level. Levels 66 and 88 have no OCCURS there anyway.
        let standard = self.name == "ISO";
        let occurs = tree.filter(|_| standard).map(top_level_occurs).unwrap_or_default().into_iter().map(|(token, level)| {
            let word = all_words.starting_with(&token);
            let say = format!("{} has no OCCURS at level {level}.", self.full_title());
            (word, say)
        });
        // The same for FLAG of the dialects with icons, by the icons of the box of each; what is
        // within syntax objected to already is left to that.
        let by_icons = this.word_directives.flags_errors().filter(|_| self.name == "MF").and_then(|f| ICON_DIALECTS.iter().find(|(d, _)| *d == f));
        // FLAGSTD flags what is not of the standard of 1985, what has no icon ANS85.
        let by_std = this.word_directives.flag_std.filter(|_| self.name == "MF" && matches!(this.word_directives.flag_as, Some('S' | 'E')));
        let objected = if by_icons.is_some() || by_std.is_some() { this.objections(uses) } else { Vec::new() };
        let inside = |t: &TokenRef| {
            let at = t.start();
            objected.iter().any(|u| {
                let (first, last) = (u.first.start(), u.last.start());
                first.resource() == at.resource() && first.position_in_file <= at.position_in_file && at.position_in_file <= last.position_in_file
            })
        };
        let iconed = tree.filter(|_| by_icons.is_some()).map(|t| by_box_icons(t, self)).unwrap_or_default().into_iter().filter_map(|(token, what, icons)| {
            let (flag, has) = by_icons?;
            if icons.iter().any(|i| has.contains(i)) || inside(&token) {
                return None;
            }
            let word = all_words.starting_with(&token);
            let severity = this.word_directives.flag_as.unwrap_or('S');
            let say = format!("{}: {} with FLAG\"{flag}\" and FLAGAS\"{severity}\" does not take this {what}, as {flag} does not have it.", word.text(), self.title);
            Some((word, say))
        });
        let std_iconed = tree.filter(|_| by_std.is_some()).map(|t| by_box_icons(t, self)).unwrap_or_default().into_iter().filter_map(|(token, what, icons)| {
            let std = by_std?;
            if icons.contains(&"ANS85") || inside(&token) {
                return None;
            }
            let word = all_words.starting_with(&token);
            let severity = this.word_directives.flag_as.unwrap_or('S');
            let say = format!("{}: {} with FLAGSTD\"{std}\" and FLAGAS\"{severity}\" does not take this {what}, as it is no part of the standard of 1985.", word.text(), self.title);
            Some((word, say))
        });
        // Pro*COBOL: what came after its version, or is too long for it; without its precompiler,
        // its pseudotypes (see crate::pro_cobol).
        let pro_cobol = tree.map(|t| match self.pro_cobol {
            Some(v) => crate::pro_cobol::objections(t, v, self.pro_cobol_options),
            None => crate::pro_cobol::pseudotypes(t),
        });
        let pro_cobol = pro_cobol.unwrap_or_default().into_iter().map(|(token, say)| (all_words.starting_with(&token), say));
        // OpenESQL: its keywords as names in SQL (see crate::open_esql).
        let open_esql = tree.filter(|_| self.open_esql).map(crate::open_esql::objections).unwrap_or_default();
        let open_esql = open_esql.into_iter().map(|(token, say)| (all_words.starting_with(&token), say));
        syntax.chain(names).chain(freed).chain(dropped).chain(relative).chain(formats).chain(subscripts).chain(expressions).chain(contextual).chain(right_names).chain(writes).chain(bare).chain(occurs).chain(iconed).chain(std_iconed).chain(pro_cobol).chain(open_esql).chain(window1).collect()
    }

    /// What the directives, from outside the source and in it in their order, do to the window syntax of
    /// Micro Focus: whether `PREPROCESS"window1"` holds at any point, so that its limits are checked
    /// (BKUIUIWNSYS004, see crate::window1), and where both it and NOANS85 first hold, which a directive
    /// sets explicitly or implicitly, as `DIALECT"OSVS"` does: the window syntax needs ANS85, which
    /// "must not" be unset. That is put on the directive which makes it so, or on the first word if the
    /// directives from outside the source do.
    fn window1_directives(&self, tree: Option<&Rc<Tree>>, directives: &[Rc<Tree>]) -> (Option<(TokenRef, String)>, bool) {
        if self.name != "MF" {
            return (None, false);
        }
        let both = |w: &WordDirectives| w.window1 && w.no_ans85;
        let needs = || "ANS85 must not be unset, explicitly or implicitly".to_string();
        let mut w = self.word_directives;
        let mut set = w.window1;
        let first_word = || tree.and_then(|t| t.tokens().into_iter().find(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.text().trim().is_empty()));
        let mut found = both(&w).then(|| first_word().map(|t| (t, needs()))).flatten();
        for d in directives {
            let Some(text) = set_text(d) else { continue };
            let text = self.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
            w = w.set(&text, self.version);
            set |= w.window1;
            if found.is_none() && both(&w) {
                found = d.start_token().map(|t| (t, needs()));
            }
        }
        (found, set)
    }

    /// What this dialect does not have of the syntax without text in a source without any token
    /// ([`cobaltite_core::parse::Parse::unplaced_dialect_uses`]): an empty compilation group, which
    /// only ISO2002 and MF have (HRLHLHPDF101). There is no word to put it on.
    pub fn check_unplaced(&self, marks: &[Rc<DialectMark>], tree: Option<&Rc<Tree>>) -> Vec<String> {
        let mut directives = Vec::new();
        if let Some(t) = tree {
            directives_in(t, &mut directives);
        }
        let this = self.with_directives(directives);
        marks.iter().filter(|m| !this.allows(m)).map(|m| format!("The source is empty. {}", this.explain(m, "").trim_start_matches(": "))).collect()
    }

    /// The dialect with the directives of the source `tree`, and the names which the program defines, and those of
    /// devices, which that dialect reserves: not `FILLER`, and not the name of a program for GnuCOBOL. The one list of
    /// reserved names, for [`Dialect::check`] and [`Dialect::new_reserved_names`].
    fn reserved_name_uses(&self, tree: &Rc<Tree>) -> (Dialect, Vec<ReservedName>) {
        let mut directives = Vec::new();
        directives_in(tree, &mut directives);
        let this = self.with_directives(directives);
        let words = Words::new(tree);
        // ILGEN, DOTNET and JVMGEN come from outside the source only, so the message has to name them.
        let mut native = *self;
        let directives = &mut native.word_directives;
        (directives.ilgen, directives.dotnet, directives.jvmgen) = (false, false, false);
        let uses = defined_names(tree).into_iter().chain(device_mnemonic_names(tree)).filter_map(|name| {
            let text = name.program_text();
            let text = text.trim();
            // GnuCOBOL takes any word for the name of a program.
            let any_word = self.name == "GC" && name.name() == Some("programName");
            let objects = this.reserves(text) == Some(true) && !any_word && !text.eq_ignore_ascii_case("FILLER");
            let by = if (this.word_directives.reserves_for_ibm(text) || this.reserves_for_managed(text)) && native.reserves(text) != Some(true) {
                format!(" with {}", this.word_directives)
            } else {
                String::new()
            };
            let word = words.starting_with(&name.start_token()?);
            objects.then(|| ReservedName { word, text: text.to_string(), by })
        }).collect();
        (this, uses)
    }

    /// [MF] Whether the word is one of the eight which Micro Focus 9.0 reserves and 2.3 Update 2 does not
    /// (HRLHLHARES01U005). Whether a dialect reserves it is [`Dialect::reserves`].
    pub fn reserves_a_word_new_in_9(&self, word: &str) -> bool {
        self.name == "MF"
            && matches!(
                word.to_ascii_uppercase().as_str(),
                "ALLOCATE" | "FREE" | "JSON" | "END-JSON" | "JSON-CODE" | "JSON-STATUS" | "DECLARE" | "POINTER-32"
            )
    }

    /// [MF] The names of the program which are words newly reserved in 9.0 (against 2.3 Update 2) at this dialect, with
    /// the warning for each without `--strict` (ppu1743704978514; design/mf-9-names.md, text 1). For `FREE` and
    /// `ALLOCATE` only `REMOVE` is named, as `$SET MFLEVEL"18"` does not stop the 9.0 grammar from taking
    /// `MOVE FREE TO X` as the statement (text 1b).
    pub fn new_reserved_names(&self, tree: &Rc<Tree>) -> Vec<(TokenRef, String)> {
        let (this, uses) = self.reserved_name_uses(tree);
        let title = self.full_title();
        uses.into_iter().filter(|r| this.reserves_a_word_new_in_9(&r.text)).map(|r| {
            let earlier = if matches!(r.text.to_ascii_uppercase().as_str(), "FREE" | "ALLOCATE") { "" } else { " or $SET MFLEVEL\"18\"" };
            let text = format!(
                "{} is a reserved word of {title} and is used as a name. Give it another name, or put $SET REMOVE\"{}\"{earlier} at the start of the source (ppu1743704978514).",
                r.text, r.text
            );
            (r.word, text)
        }).collect()
    }

    /// Whether the word is reserved by GnuCOBOL, but not with the list or the words of
    /// the rules: as with `-freserved-words` and `-fnot-reserved`, measured with cobc 3.2.
    /// What directives change is not taken into account.
    fn frees(&self, word: &str) -> bool {
        let default = Dialect { list: None, words: None, ..*self };
        self.reserves(word) == Some(false) && default.reserves_itself(word) == Some(true)
    }

    /// What to say about an objection, to what starts with this word.
    fn explain(&self, mark: &DialectMark, word: &str) -> String {
        let rule = words(&mark.rule);
        let terms: Vec<Term> = mark.dialects.iter().filter_map(|d| Term::new(d)).collect();
        // Is it flagged?
        let by_icons = self.flagged_by_icons(&terms);
        if let Some(flag) = terms.iter().find(|t| t.flag && t.covers(self)).and_then(|t| t.directive).or(by_icons) {
            let severity = self.word_directives.flag_as.unwrap_or('S');
            return format!("{word}: {} with FLAG\"{flag}\" and FLAGAS\"{severity}\" does not take this {rule}, as {flag} does not have it.", self.title);
        }
        if let (Some(why), Some(std)) = (self.flagged_by_standard(&terms), self.word_directives.flag_std) {
            let severity = self.word_directives.flag_as.unwrap_or('S');
            return format!("{word}: {} with FLAGSTD\"{std}\" and FLAGAS\"{severity}\" does not take this {rule}, as it is {why}.", self.title);
        }
        // Would a directive give it?
        if self.name == "MF" && terms.iter().any(|t| t.directive.is_some() && !t.flag) {
            let with: Vec<String> = terms.iter().filter(|t| t.directive.is_some() && !t.flag).map(Term::directive_title).collect();
            let set = match self.word_directives.to_string() {
                s if s.is_empty() => s,
                s => format!(" with {s}"),
            };
            return format!(
                "{}: {}{} does not have this {}, only with the directive {}.",
                word,
                self.title,
                set,
                rule,
                with.join(" or ")
            );
        }
        // Do some other versions have it?
        let own = terms.iter().filter(|t| t.directive.is_none() && t.icon.is_none() && t.std.is_none() && t.dialect.name == self.name);
        // Of several terms of `%except`, as `MF<11 MF=NE-5.0 MF=13`, the one which this version is.
        let term = own.clone().find(|t| mark.except && t.covers(self)).or_else(|| own.clone().next());
        // A product of Micro Focus by its name: "Visual COBOL and Enterprise Developer 2.3 Update 1".
        let title = |v: &str| releases::vendor(self.name)?.find(v)?.title;
        let named = |v: &'static str| title(v).unwrap_or(v);
        let when = match (mark.except, term.map(|t| t.range)) {
            (true, Some(Range::Before(v))) | (false, Some(Range::Since(v))) => format!("which came with {}", named(v)),
            (true, Some(Range::Since(v))) | (false, Some(Range::Before(v))) => format!("which {} removed", named(v)),
            // Not in this version, as `MF=NE-5.0`. If a level before had it, the next level which has it again; otherwise
            // the version which brought it, a product of this level or a level.
            (true, Some(Range::At(_))) if self.name == "MF" => {
                let has_it = |d: &Dialect| !own.clone().any(|t| t.covers(d));
                let own_level = self.micro_focus_level();
                let before = self.all_versions().any(|d| d.micro_focus_level() < own_level && has_it(&d));
                let later = self.all_versions().skip_while(|d| d.version != self.version);
                let next = later.filter(|d| !before || d.micro_focus_level() > own_level).find(has_it).and_then(|d| {
                    let level = d.micro_focus_level()?;
                    let title = d.version.and_then(title).filter(|_| Some(level) == own_level);
                    Some(title.map_or_else(|| level.to_string(), str::to_string))
                });
                match next {
                    Some(level) if before => format!("which came again with {level}"),
                    Some(level) => format!("which came with {level}"),
                    None => return format!("{}: {} does not have this {}.", word, self.full_title(), rule),
                }
            }
            (true, _) => return format!("{}: {} does not have this {}.", word, self.title, rule),
            (false, _) => {
                // FLAG only takes syntax away: it is no dialect which has it.
                let others: Vec<String> = mark
                    .dialects
                    .iter()
                    .filter_map(|d| match Term::new(d) {
                        Some(t) if t.flag || t.icon.is_some() || t.std.is_some() => None,
                        Some(t) => Some(t.title()),
                        None => Some(d.to_string()),
                    })
                    .collect();
                return format!("{}: {} does not have this {}, only {}.", word, self.title, rule, others.join(", "));
            }
        };
        format!("{}: {} does not have this {}, {}.", word, self.full_title(), rule, when)
    }
}

/// Where the words are no keywords of COBOL: the names of functions, which are not reserved;
/// mnemonic names, also those which are names of devices, as `PRINTER` in `SYSOUT IS PRINTER`;
/// pictures; comments; what NOTE comments out; and what EXEC gives to a preprocessor, such as
/// that of SQL, and copybooks.
const NOT_KEYWORDS: &[&str] = &[
    "functionName",
    "mnemonicName",
    "pictureString",
    "commentEntry",
    "programIdComment",
    "noteText",
    "paragraphNote",
    "copyStatement",
    "replaceStatement",
    "execSQLStatement",
    "execCICSStatement",
    "execDLIStatement",
    "execHTMLStatement",
    "execTextDataStatement",
];

/// The words of the program text which are not names: keywords, outside of directives and
/// of the nodes named in `skip`.
fn keywords(tree: &Rc<Tree>, skip: &[&str]) -> Vec<TokenRef> {
    let mut found = Vec::new();
    let mut todo = vec![tree.clone()];
    while let Some(t) = todo.pop() {
        for c in t.children().into_iter().rev() {
            if c.is_node() {
                if !c.is_node_named("cobolWord") && !c.is_node_named("directive") && !skip.iter().any(|s| c.is_node_named(s)) {
                    todo.push(c);
                }
                continue;
            }
            let Some(token) = c.token().filter(|_| !c.is_water()) else { continue };
            let is_word = token.text().starts_with(|c: char| c.is_alphabetic());
            let is_text = token.has_tag(Tag::PROGRAM_TEXT_AREA) && !token.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED, Tag::COMPILER_DIRECTIVE, Tag::STRING]);
            if is_word && is_text {
                found.push(token.clone());
            }
        }
    }
    found
}

/// Words which the grammar has as keywords of Micro Focus wherever it does not know better, though its
/// tables reserve them only for managed code or with ISO2002 (columns MGD and I2 of
/// HRLHLHARES01U005), and no table as context-sensitive (HRLHLHARES04). "Extra reserved words
/// needed by features outside ANS X3.23-1985 are reserved only when the appropriate dialect-control
/// directive is present" (HRLHLHNOTN of 2.1). For the words of column MGD that makes a program which
/// defines an item of the name native. For CONSTANT, EXCEPTION-OBJECT and BIT of ISO2002, and for
/// AWAIT, no page says that a managed program cannot define them: that such a program has none of that
/// syntax is inferred. AWAIT, of the await-expression of .NET COBOL (GUID-CF8F85BD), is in no table, and BIT is
/// of level 14 too, from 2.3 Update 1 on. FLOAT-LONG, FLOAT-SHORT and REPOSITORY are of level 11 with ISO2000 alone
/// (column I2 of lrares of Net Express 3.0 and 3.1), and reserved from level 12 on.
const MANAGED_OR_ISO2002: &[&str] =
    &["AWAIT", "BIT", "CONDITION-VALUE", "CONSTANT", "CREATE", "DECIMAL", "DECLARE", "END-SYNC", "END-TRY", "EXCEPTION-OBJECT", "FLOAT-LONG", "FLOAT-SHORT", "NEW", "RAISE", "REPOSITORY"];

/// A name which the program defines and the dialect reserves: its word as one token, its text, and the ` with …`
/// suffix of directives from outside the source which change the words.
struct ReservedName {
    word: TokenRef,
    text: String,
    by: String,
}

/// The directives in a tree.
fn directives_in(node: &Tree, out: &mut Vec<Rc<Tree>>) {
    for c in node.children().into_iter().filter(|c| c.is_node()) {
        if c.is_node_named("directive") {
            out.push(c);
        } else {
            directives_in(&c, out);
        }
    }
}

/// The directive in a tree of the stream of data, which can be below its root.
pub fn as_directive(tree: &Rc<Tree>) -> Option<Rc<Tree>> {
    if tree.is_node_named("directive") {
        return Some(tree.clone());
    }
    tree.children().iter().filter(|c| c.is_node()).find_map(as_directive)
}

/// What is after `SET` in `$SET` or `>>SET`, if the directive is one.
pub fn set_text(directive: &Rc<Tree>) -> Option<String> {
    let text = directive.all_text();
    let number = directive.descendant(&["mf", "sequenceNumber"]).map_or(0, |n| n.all_text().len());
    let text = text.get(number..)?.trim_start();
    // The `*` of a comment line before the `$`, with DIRECTIVES-IN-COMMENTS (HRCDRHCDIR2S), until ProgramArea takes it out.
    let in_comment = directive.descendant(&["mf", "set", "inComment"]).is_some();
    let text = if in_comment { text.strip_prefix('*').unwrap_or(text).trim_start() } else { text };
    let text = text.strip_prefix('$').or_else(|| text.strip_prefix(">>")).unwrap_or(text).trim_start();
    let rest = text.get(3..).filter(|_| text.get(..3).is_some_and(|s| s.eq_ignore_ascii_case("SET")))?;
    rest.starts_with(|c: char| c.is_whitespace() || c == '"' || c == '\'').then(|| rest.trim().to_string())
}

/// The column of the `$` of a line of directives of Micro Focus in the format: 7 in fixed and variable format, 1 in
/// free format (`cobaltite_rules::cobsql::dollar_column`, which gives the pages); none in another format.
fn mf_dollar_column(format: SourceFormat) -> Option<i32> {
    use cobaltite_rules::cobsql::{dollar_column, Layout};
    let layout = match format {
        SourceFormat::FIXED => Layout::Fixed,
        SourceFormat::VARIABLE => Layout::Variable,
        SourceFormat::FREE => Layout::Free,
        SourceFormat::TANDEM => return None,
    };
    i32::try_from(dollar_column(layout)).ok()
}

/// Whether MFCOMMENT holds after directives with this text after `SET`, when it did or did not
/// before. SOURCEFORMAT"FREE" sets NOMFCOMMENT at the end (HRCDRHCDIR4F).
fn mf_comment(text: &str, before: bool, version: Option<&str>) -> bool {
    let (mut is, mut is_free) = (before, false);
    mf_comment_within(text, &mut is, &mut is_free, version);
    is && !is_free
}

/// What a line of directives does to MFCOMMENT, and whether the last SOURCEFORMAT in it is FREE.
fn mf_comment_within(text: &str, is: &mut bool, is_free: &mut bool, version: Option<&str>) {
    let parts = set_parts(text);
    for (i, part) in parts.iter().enumerate() {
        let SetPart::Name(name) = part else { continue };
        // The name of a constant (HRCDRHCDIR24), not a directive.
        if i > 0 && parts[i - 1] == SetPart::Name("CONSTANT".to_string()) {
            continue;
        }
        match (name.replace('-', "").as_str(), parts.get(i + 1)) {
            // ALTCOMMENT is its name since Visual COBOL 11.0.
            ("MFCOMMENT" | "ALTCOMMENT", _) => *is = true,
            ("NOMFCOMMENT" | "NOALTCOMMENT", _) => *is = false,
            ("SOURCEFORMAT", Some(SetPart::Text(f) | SetPart::Parenthesized(f))) => *is_free = f.eq_ignore_ascii_case("FREE"),
            // A dialect which is not known is refused by the semantic analysis.
            ("DIALECT", Some(SetPart::Text(d) | SetPart::Parenthesized(d))) => {
                if let Some(directives) = cobaltite_rules::options::micro_focus_dialect_at(d, version) {
                    mf_comment_within(directives, is, is_free, version);
                }
            }
            _ => {}
        }
    }
}

/// The format after directives with this text after `SET`, when it was this before. A format
/// which is not read here, as TERMINAL, changes nothing: the options refuse it.
fn source_format_by(text: &str, before: Option<SourceFormat>, version: Option<&str>) -> Option<SourceFormat> {
    let parts = set_parts(text);
    let mut format = before;
    for (i, part) in parts.iter().enumerate() {
        let SetPart::Name(name) = part else { continue };
        // The name of a constant (HRCDRHCDIR24), not a directive.
        if i > 0 && parts[i - 1] == SetPart::Name("CONSTANT".to_string()) {
            continue;
        }
        match (name.replace('-', "").as_str(), parts.get(i + 1)) {
            ("SOURCEFORMAT", Some(SetPart::Text(f) | SetPart::Parenthesized(f))) => {
                if let Some(f) = SourceFormat::from_name(f) {
                    format = Some(f);
                }
            }
            ("DIALECT", Some(SetPart::Text(d) | SetPart::Parenthesized(d))) => {
                if let Some(directives) = cobaltite_rules::options::micro_focus_dialect_at(d, version) {
                    format = source_format_by(directives, format, version);
                }
            }
            _ => {}
        }
    }
    format
}
/// Whether a directive which ACU sets, ACU-UNDERSCORE or ACUCOMMENT, by its name without hyphens,
/// holds after directives with this text after `SET`, when it did or did not before.
fn characters_by(text: &str, before: Characters, version: Option<&str>) -> Characters {
    let parts = set_parts(text);
    let mut c = before;
    for (i, part) in parts.iter().enumerate() {
        let SetPart::Name(name) = part else { continue };
        // The name of a constant (HRCDRHCDIR24), not a directive.
        if i > 0 && parts[i - 1] == SetPart::Name("CONSTANT".to_string()) {
            continue;
        }
        match (name.replace('-', "").as_str(), parts.get(i + 1)) {
            ("EOF1A", _) => c.ends_at_1a = Some(true),
            ("NOEOF1A", _) => c.ends_at_1a = Some(false),
            ("NULLESCAPE", _) => c.null_escapes = true,
            ("NONULLESCAPE", _) => c.null_escapes = false,
            // From 1 to 255; others are refused by the options.
            ("SOURCETABSTOP", Some(SetPart::Text(n) | SetPart::Parenthesized(n))) => {
                if let Some(n) = n.trim().parse().ok().filter(|n| (1..=255).contains(n)) {
                    c.tabs = Tabs::Stops(n);
                }
            }
            ("NOSOURCETABSTOP", _) => c.tabs = Tabs::OneColumn,
            ("CONVSPACE", _) => c.converts_spaces = true,
            ("NOCONVSPACE", _) => c.converts_spaces = false,
            ("DIALECT", Some(SetPart::Text(d) | SetPart::Parenthesized(d))) => {
                if let Some(directives) = cobaltite_rules::options::micro_focus_dialect_at(d, version) {
                    c = characters_by(directives, c, version);
                }
            }
            // DBSPACE, which can be anywhere (HRCDRHCDIR2J), and the directives which set it.
            (other, _) => {
                let arguments: Vec<&str> = parts[i + 1..]
                    .iter()
                    .map_while(|p| match p {
                        SetPart::Text(a) | SetPart::Parenthesized(a) => Some(a.as_str()),
                        _ => None,
                    })
                    .collect();
                let on = match (other, arguments.as_slice()) {
                    // MF without a level is MF"10" or that of the release (cyadir; UDI070).
                    ("MF" | "MFLEVEL" | "LANGLEVEL", []) => cobaltite_rules::options::dbspace_by_mf_alone(version, c.dbcs_space, c.dbcs_space_given),
                    _ => cobaltite_rules::options::dbspace_by(other, &arguments, c.dbcs_space_given, version.and_then(cobaltite_rules::micro_focus_level)),
                };
                if let Some(on) = on {
                    (c.dbcs_space, c.dbcs_space_given) = (on, true);
                }
            }
        }
    }
    c
}

fn by_acu(directive: &str, text: &str, before: bool, version: Option<&str>) -> bool {
    let parts = set_parts(text);
    let mut is = before;
    for (i, part) in parts.iter().enumerate() {
        let SetPart::Name(name) = part else { continue };
        // The name of a constant (HRCDRHCDIR24), not a directive.
        if i > 0 && parts[i - 1] == SetPart::Name("CONSTANT".to_string()) {
            continue;
        }
        match (name.replace('-', "").as_str(), parts.get(i + 1)) {
            (n, _) if n == directive || n == "ACU" => is = true,
            (n, _) if n.strip_prefix("NO") == Some(directive) => is = false,
            ("DIALECT", Some(SetPart::Text(d) | SetPart::Parenthesized(d))) => {
                if let Some(directives) = cobaltite_rules::options::micro_focus_dialect_at(d, version) {
                    is = by_acu(directive, directives, is, version);
                }
            }
            _ => {}
        }
    }
    is
}

/// IDENTIFIERLEN after directives with this text after `SET`. ACU sets "62" (GUID-338E190E); the options refuse other
/// values than those of its page.
fn identifier_length_by(text: &str, before: usize, version: Option<&str>) -> usize {
    let parts = set_parts(text);
    let mut most = before;
    for (i, part) in parts.iter().enumerate() {
        let SetPart::Name(name) = part else { continue };
        // The name of a constant (HRCDRHCDIR24), not a directive.
        if i > 0 && parts[i - 1] == SetPart::Name("CONSTANT".to_string()) {
            continue;
        }
        match (name.replace('-', "").as_str(), parts.get(i + 1)) {
            ("IDENTIFIERLEN", Some(SetPart::Text(n) | SetPart::Parenthesized(n))) => {
                if let Some(n) = n.trim().parse().ok().filter(|n| [30, 31, 62, 128].contains(n)) {
                    most = n;
                }
            }
            ("ACU", _) => most = 62,
            ("DIALECT", Some(SetPart::Text(d) | SetPart::Parenthesized(d))) => {
                if let Some(directives) = cobaltite_rules::options::micro_focus_dialect_at(d, version) {
                    most = identifier_length_by(directives, most, version);
                }
            }
            _ => {}
        }
    }
    most
}

/// Whether ALPHA-LIT-CONT"CR" holds after directives with this text after `SET`, when it did or
/// did not before. Other values than "margin" and "CR" change nothing here; the options refuse them.
fn alpha_lit_cont(text: &str, before: bool) -> bool {
    let parts = set_parts(text);
    let mut is = before;
    for (i, part) in parts.iter().enumerate() {
        let SetPart::Name(name) = part else { continue };
        // The name of a constant (HRCDRHCDIR24), not a directive.
        if i > 0 && parts[i - 1] == SetPart::Name("CONSTANT".to_string()) {
            continue;
        }
        if name.replace('-', "") != "ALPHALITCONT" {
            continue;
        }
        match parts.get(i + 1) {
            Some(SetPart::Text(v) | SetPart::Parenthesized(v)) if v.eq_ignore_ascii_case("CR") => is = true,
            Some(SetPart::Text(v) | SetPart::Parenthesized(v)) if v.eq_ignore_ascii_case("MARGIN") => is = false,
            _ => {}
        }
    }
    is
}

/// The kinds of EXEC statements, by the names of their rules.
pub const EXEC_STATEMENTS: &[&str] = &["execSQLStatement", "execCICSStatement", "execDLIStatement", "execHTMLStatement", "execTextDataStatement"];

/// Whether a directive which is on or off, by its name without hyphens, holds after directives
/// with this text after `SET`, when it did or did not before. No DIALECT sets IGNOREEXEC.
fn by_switch(directive: &str, text: &str, before: bool) -> bool {
    let parts = set_parts(text);
    let mut is = before;
    for (i, part) in parts.iter().enumerate() {
        let SetPart::Name(name) = part else { continue };
        // The name of a constant (HRCDRHCDIR24), not a directive.
        if i > 0 && parts[i - 1] == SetPart::Name("CONSTANT".to_string()) {
            continue;
        }
        let name = name.replace('-', "");
        if name == directive {
            is = true;
        } else if name.strip_prefix("NO") == Some(directive) {
            is = false;
        }
    }
    is
}

#[derive(Debug, PartialEq)]
enum SetPart {
    /// In upper case.
    Name(String),
    /// Between quotes, as written: the extensions of COPYEXT tell their case on UNIX (HRCDRHCDIR27).
    Text(String),
    /// Between parentheses, as written.
    Parenthesized(String),
    Equals,
    /// Something else.
    Other,
}

/// Whether a `=` is not surrounded by spaces, outside of quotes, as in `"a"="b"`. The pages of
/// `ADDSYN`, `MAKESYN` and `OVERRIDE` of Micro Focus want spaces around it.
fn has_unspaced_equals(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let mut quote = None;
    for (i, &c) in chars.iter().enumerate() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '=' => {
                let before = i > 0 && chars[i - 1].is_whitespace();
                let after = i + 1 < chars.len() && chars[i + 1].is_whitespace();
                if !before || !after {
                    return true;
                }
            }
            None => {}
        }
    }
    false
}

/// `DEFINE name (value)` and `DEFINE name "value"` among directives of Micro Focus: the names and
/// the values of the parameters, in the case in which they are written (GUID-57C303C9).
fn defines_of(text: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut words: Vec<(String, Option<char>)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '\'' || c == '(' {
            let close = if c == '(' { ')' } else { c };
            let end = (i + 1..chars.len()).find(|&j| chars[j] == close).unwrap_or(chars.len());
            words.push((chars[i + 1..end].iter().collect::<String>().trim().to_string(), Some(c)));
            i = end + 1;
        } else if c.is_alphanumeric() {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || matches!(chars[i], '-' | '_')) {
                i += 1;
            }
            words.push((chars[start..i].iter().collect(), None));
        } else {
            i += 1;
        }
    }
    words
        .windows(3)
        .filter(|w| w[0].1.is_none() && w[0].0.eq_ignore_ascii_case("DEFINE") && w[1].1.is_none() && w[2].1.is_some())
        .map(|w| (w[1].0.to_uppercase(), cobaltite_cobol::sources::conditional_compilation::parameter(&w[2].0, w[2].1 == Some('('))))
        .collect()
}

fn set_parts(text: &str) -> Vec<SetPart> {
    let chars: Vec<char> = text.chars().collect();
    let mut parts = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        i += 1;
        if c.is_whitespace() || c == ',' {
            continue;
        }
        if c == '=' {
            parts.push(SetPart::Equals);
        } else if c == '"' || c == '\'' {
            while i < chars.len() && chars[i] != c {
                i += 1;
            }
            parts.push(SetPart::Text(chars[start + 1..i].iter().collect::<String>().trim().to_string()));
            i += 1;
        } else if c.is_alphanumeric() {
            while i < chars.len() && (chars[i].is_alphanumeric() || matches!(chars[i], '-' | '_')) {
                i += 1;
            }
            parts.push(SetPart::Name(chars[start..i].iter().collect::<String>().to_uppercase()));
        } else if c == '(' {
            let mut depth = 1;
            while i < chars.len() && depth > 0 {
                depth += match chars[i] {
                    '(' => 1,
                    ')' => -1,
                    _ => 0,
                };
                i += 1;
            }
            let end = if depth == 0 { i - 1 } else { i };
            parts.push(SetPart::Parenthesized(chars[start + 1..end].iter().collect::<String>().trim().to_string()));
        } else {
            parts.push(SetPart::Other);
        }
    }
    parts
}

/// The words of a source. Those with digits are several tokens: `POINTER-32` is
/// `POINTER-` and `32`.
#[derive(Default)]
pub struct Words {
    tokens: Vec<TokenRef>,
    /// By the ranges of the tokens, as tokens get copied when they are tagged: the number of
    /// their ranges, which the copy keeps ([`data::Token::range_id`]).
    places: HashMap<u32, usize>,
}

impl Words {
    pub fn new(tree: &Rc<Tree>) -> Words {
        Words::of([tree])
    }

    /// The words of several trees, each of which goes on by itself.
    pub fn of<'a>(trees: impl IntoIterator<Item = &'a Rc<Tree>>) -> Words {
        let mut words = Words::default();
        for tree in trees {
            for t in tree.tokens() {
                words.places.entry(t.range_id()).or_insert(words.tokens.len());
                words.tokens.push(t);
            }
            // So that no word goes on into the next tree.
            words.tokens.push(data::Token::new(" ", data::Position::zero(), data::Position::zero(), &[]));
        }
        words
    }

    /// The word behind this token of the source.
    fn behind(&self, token: &TokenRef) -> TokenRef {
        let is_word = |t: &&TokenRef| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT) && t.text().chars().next().is_some_and(char::is_alphabetic);
        let next = self.places.get(&token.range_id()).and_then(|&at| self.tokens[at + 1..].iter().find(is_word));
        self.starting_with(next.unwrap_or(token))
    }

    /// The word which starts with this token of the source, as one token. The
    /// token itself if it is something else.
    pub fn starting_with(&self, first: &TokenRef) -> TokenRef {
        let Some(&from) = self.places.get(&first.range_id()) else { return first.clone() };
        let is_word = |t: &str| t.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'));
        // What starts a directive, as `++INCLUDE`, `>>SOURCE` and `$SET`.
        let leads = |t: &str| !t.is_empty() && t.chars().all(|c| matches!(c, '+' | '>' | '$'));
        let mut length = 0;
        let mut in_word = false;
        for t in &self.tokens[from..] {
            if !t.has_any_tag(&[Tag::PROGRAM_TEXT_AREA, Tag::COMPILER_DIRECTIVE]) {
                break;
            }
            if is_word(t.text()) {
                in_word = true;
            } else if in_word || !leads(t.text()) {
                break;
            }
            length += 1;
        }
        if length < 2 {
            return first.clone();
        }
        let tags: Vec<Tag> = first.tags().iter().collect();
        tokens::join(&self.tokens[from..from + length], &tags)
    }
}

/// What a mark names: a dialect, or some versions of it, or Micro Focus with a directive.
struct Term {
    dialect: Dialect,
    range: Range,
    /// One of [`DIRECTIVES`].
    directive: Option<&'static str>,
    /// `FLAG` before the directive: Micro Focus which flags as errors what the dialect of the
    /// directive does not have, with FLAG and FLAGAS"S" or "E". Such a term takes the syntax away.
    flag: bool,
    /// `ICON` before one of [`ICONS`]: an icon on the box of the syntax in the Language
    /// Reference. It names no dialect; with [`ICON_DIALECTS`] it tells what FLAG flags.
    icon: Option<&'static str>,
    /// `STD` before one of [`STD_UNITS`], or `STDOBS`: a level of a module of the standard of 1985
    /// which has the syntax, or an obsolete element of it. It names no dialect; FLAGSTD flags by it.
    std: Option<&'static str>,
}

/// [MF] Whether the version `own` comes before `bound` of a mark: a level, as `19`, which its products
/// are, or a product, as `VC-2.3-U1`, which the products of its level before it are not (2.2 Update 2 and
/// 2.3 come before 2.3 Update 1, all of level 18). A level alone stands for its latest product
/// (`MF:LEVEL-18` is 2.3 Update 2), so it is never before a product of its level.
fn micro_focus_before(own: &str, bound: &str) -> bool {
    let (mine, theirs) = (cobaltite_rules::micro_focus_level(own), cobaltite_rules::micro_focus_level(bound));
    mine < theirs || (mine == theirs && cobaltite_rules::micro_focus_product_before(own, bound))
}

impl Dialect {
    /// The name which a version has now, for the one which it had before: what the message says on an old name, which
    /// [`Dialect::from_name`] does not take.
    pub fn renamed(name: &str) -> Option<String> {
        releases::renamed(name)
    }
}

/// The directives of Micro Focus in marks, with their levels.
const DIRECTIVES: &[(&str, &[&str])] = &[("OSVS", &[]), ("DOSVS", &[]), ("VSC2", &["1", "2", "3", "4"]), ("WINDOW1", &[]), ("PREXML", &[]), ("COMS85", &[]), ("MS", &["1", "2"]), ("DG", &[]), ("BS2000", &[]), ("PROGIDCOMMENT", &[]), ("NOPROGIDCOMMENT", &[]), ("BASIS", &[]), ("LIBRARIAN", &[]), ("PANVALET", &[])];

#[derive(Clone, Copy)]
enum Range {
    All,
    Before(&'static str),
    Since(&'static str),
    /// `MF=23`: that version alone, for syntax which one version left out and a later one has again.
    At(&'static str),
}

impl Term {
    /// `None` if there is no such dialect, directive or version.
    fn new(text: &str) -> Option<Term> {
        let at = text.find(['<', '>', '=']).unwrap_or(text.len());
        let (name, range) = text.split_at(at);
        let (name, flag) = match name.strip_prefix("FLAG") {
            Some(n) => (n, true),
            None => (name, false),
        };
        if let Some(unit) = name.strip_prefix("STD").filter(|_| !flag && range.is_empty()) {
            let unit = STD_UNITS.iter().chain(&["OBS"]).find(|u| **u == unit).copied()?;
            return Some(Term { dialect: Dialect::from_name("MF")?, range: Range::All, directive: None, flag: false, icon: None, std: Some(unit) });
        }
        // An icon may name levels of Micro Focus, where the boxes of 3.0 to 5.0 differ from those
        // of 6.0 to 11.0: `ICONISO2002>=21` is an icon of the box from level 21 on.
        if let Some(icon) = name.strip_prefix("ICON").filter(|_| !flag) {
            let icon = ICONS.iter().find(|i| **i == icon).copied()?;
            let level = |v: &str| releases::micro_focus().levels().iter().find(|x| **x == v).copied();
            let range = match range.strip_prefix('<') {
                Some(v) => Range::Before(level(v)?),
                None if range.is_empty() => Range::All,
                None => Range::Since(level(range.strip_prefix(">=")?)?),
            };
            return Some(Term { dialect: Dialect::from_name("MF")?, range, directive: None, flag: false, icon: Some(icon), std: None });
        }
        let (dialect, versions, directive) = match DIRECTIVES.iter().find(|(n, _)| *n == name) {
            Some((n, levels)) => (Dialect::from_name("MF")?, *levels, Some(*n)),
            None if flag => return None,
            // Marks of Micro Focus name levels, which its products are (see `Dialect::age`), or a
            // product where the products of one level differ, as `MF<VC-2.3-U1` (see `micro_focus_before`).
            None if name == "MF" => (Dialect::from_name("MF")?, releases::micro_focus().levels(), None),
            None => {
                let d = *DIALECTS.iter().find(|d| d.name == name)?;
                (d, d.versions, None)
            }
        };
        let products = if name == "MF" && directive.is_none() { dialect.versions } else { &[] };
        let version = |v: &str| versions.iter().chain(products).find(|x| **x == v).copied();
        let range = match range.strip_prefix('<') {
            Some(v) => Range::Before(version(v)?),
            None if range.is_empty() => Range::All,
            None if range.starts_with('=') => Range::At(version(&range[1..])?),
            None => Range::Since(version(range.strip_prefix(">=")?)?),
        };
        Some(Term { dialect, range, directive, flag, icon: None, std: None })
    }

    /// The icon, if the box has it at the level of this dialect.
    fn icon_at(&self, d: &Dialect) -> Option<&'static str> {
        let own = d.version.and_then(|v| d.age(v));
        let at = match self.range {
            Range::All => true,
            Range::Before(v) => own < d.age(v),
            Range::Since(v) => own >= d.age(v),
            Range::At(v) => own == d.age(v),
        };
        self.icon.filter(|_| at)
    }

    fn covers(&self, d: &Dialect) -> bool {
        if self.icon.is_some() || self.std.is_some() {
            return false;
        }
        if let Some(directive) = self.directive {
            let w = &d.word_directives;
            let level = match directive {
                // What it flags depends on the level of VSC2 (cyadir of Object COBOL 4.1); without
                // one it is that of VSC2 alone.
                _ if self.flag => w.flags_errors().filter(|f| *f == directive).map(|f| if f == "VSC2" { w.vsc2.unwrap_or(4) } else { 0 }),
                "OSVS" => d.word_directives.osvs.then_some(0),
                "DOSVS" => d.word_directives.dosvs.then_some(0),
                "WINDOW1" => d.word_directives.window1.then_some(0),
                "PREXML" => d.word_directives.prexml.then_some(0),
                "BASIS" => d.word_directives.basis.then_some(0),
                // With level 1 the statement is ignored, without an error (HRCDRHCDIR8W, 93).
                "LIBRARIAN" => d.word_directives.librarian.map(|_| 0),
                "PANVALET" => d.word_directives.panvalet.map(|_| 0),
                "COMS85" => d.word_directives.coms85.then_some(0),
                "MS" => d.word_directives.ms,
                "DG" => d.word_directives.dg.then_some(0),
                "BS2000" => d.word_directives.bs2000.then_some(0),
                "PROGIDCOMMENT" => d.word_directives.progid_comment.then_some(0),
                "NOPROGIDCOMMENT" => (!d.word_directives.progid_comment).then_some(0),
                _ => d.word_directives.vsc2,
            };
            let number = |v: &str| v.parse::<u8>().unwrap_or(0);
            return d.name == "MF"
                && level.is_some_and(|l| match self.range {
                    Range::All => true,
                    Range::Before(v) => l < number(v),
                    Range::Since(v) => l >= number(v),
                    Range::At(v) => l == number(v),
                });
        }
        if self.dialect.name == "MF" && d.name == "MF" {
            let own = d.version.unwrap_or_default();
            return match self.range {
                Range::All => true,
                Range::Before(v) => micro_focus_before(own, v),
                Range::Since(v) => !micro_focus_before(own, v),
                Range::At(v) if releases::micro_focus().levels().contains(&v) => d.age(own) == d.age(v),
                Range::At(v) => own.eq_ignore_ascii_case(v),
            };
        }
        let own = d.version.and_then(|v| d.age(v));
        self.dialect.name == d.name
            && match self.range {
                Range::All => true,
                Range::Before(v) => own < d.age(v),
                Range::Since(v) => own >= d.age(v),
                Range::At(v) => own == d.age(v),
            }
    }

    fn title(&self) -> String {
        if self.directive.is_some() {
            return format!("{} with {}", self.dialect.title, self.directive_title());
        }
        match self.range {
            Range::All => self.dialect.title.into(),
            Range::Before(v) => format!("{} before {}", self.dialect.title, v),
            Range::Since(v) => format!("{} from {}", self.dialect.title, v),
            Range::At(v) => format!("{} {}", self.dialect.title, v),
        }
    }

    /// The directive as one sets it: `VSC2"1" or VSC2"2"` for `VSC2<3`.
    fn directive_title(&self) -> String {
        let Some((name, levels)) = DIRECTIVES.iter().find(|(n, _)| Some(*n) == self.directive) else {
            return String::new();
        };
        if *name == "WINDOW1" {
            return "PREPROCESS\"window1\"".to_string();
        }
        if *name == "PREXML" {
            return "PREPROCESS(PREXML)".to_string();
        }
        if *name == "BASIS" {
            return "PREPROCESS(BASIS)".to_string();
        }
        if *name == "PROGIDCOMMENT" {
            return "PROGID-COMMENT".to_string();
        }
        if *name == "NOPROGIDCOMMENT" {
            return "NOPROGID-COMMENT".to_string();
        }
        if levels.is_empty() {
            return name.to_string();
        }
        let at =|v: &str| levels.iter().position(|l| *l == v).unwrap_or(0);
        let chosen = match self.range {
            Range::All => &levels[..],
            Range::Before(v) => &levels[..at(v)],
            Range::Since(v) => &levels[at(v)..],
            Range::At(v) => &levels[at(v)..=at(v)],
        };
        chosen.iter().map(|l| format!("{name}\"{l}\"")).collect::<Vec<_>>().join(" or ")
    }
}

impl std::fmt::Display for WordDirectives {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut set = Vec::new();
        if self.no_mf {
            set.push("NOMF".to_string());
        }
        if self.no_ans85 {
            set.push("NOANS85".to_string());
        }
        if self.osvs {
            set.push("OSVS".to_string());
        }
        if self.dosvs {
            set.push("DOSVS".to_string());
        }
        if self.coms85 {
            set.push("COMS85".to_string());
        }
        if let Some(l) = self.vsc2 {
            set.push(format!("VSC2\"{l}\""));
        }
        if let Some(l) = self.cobol370 {
            set.push(format!("COBOL370\"{l}\""));
        }
        for (on, name) in [(self.entcobol, "ENTCOBOL"), (self.mvs, "MVS"), (self.os390, "OS390")] {
            if on {
                set.push(name.to_string());
            }
        }
        if let Some(l) = self.saa {
            set.push(format!("SAA\"{l}\""));
        }
        for (on, name) in [(self.iso2002, "ISO2002"), (self.bs2000, "BS2000"), (self.xopen, "XOPEN")] {
            if on {
                set.push(name.to_string());
            }
        }
        if let Some(l) = self.ms {
            set.push(format!("MS\"{l}\""));
        }
        if self.dg {
            set.push("DG".to_string());
        }
        if self.window1 {
            set.push(format!("PREPROCESS\"window1\"{} ENDP", if self.window1_color { " COLOR" } else { "" }));
        }
        if self.prexml {
            set.push("PREPROCESS(PREXML) ENDP".to_string());
        }
        if self.basis {
            set.push("PREPROCESS(BASIS) ENDP".to_string());
        }
        if let Some(l) = self.librarian {
            set.push(format!("LIBRARIAN\"{l}\""));
        }
        if let Some(l) = self.panvalet {
            set.push(format!("PANVALET\"{l}\""));
        }
        if self.mf_oo {
            set.push("MF-OO".to_string());
        }
        if self.progid_comment {
            set.push("PROGID-COMMENT".to_string());
        }
        for (on, name) in [(self.ilgen, "ILGEN"), (self.dotnet, "DOTNET"), (self.jvmgen, "JVMGEN")] {
            if on {
                set.push(name.to_string());
            }
        }
        if let Some(l) = self.mf_level {
            set.push(format!("MF\"{l}\""));
        }
        match set.split_last() {
            Some((last, [])) => write!(f, "{last}"),
            Some((last, others)) => write!(f, "{} and {last}", others.join(", ")),
            None => Ok(()),
        }
    }
}

/// The end of the name of a rule for what begins outside area A.
const OUTSIDE_AREA_A: &str = "OutsideAreaA";

/// The name of a rule as words: `unlockStatement` is "unlock statement", and
/// `screenPhraseWithoutWith` "screen phrase without WITH", the word of COBOL, and `headerOutsideAreaA` "header outside area A".
fn words(rule: &str) -> String {
    if let Some(phrase) = rule.strip_suffix("WithoutWith") {
        return format!("{} without WITH", words(phrase));
    }
    if let Some(what) = rule.strip_suffix(OUTSIDE_AREA_A) {
        return format!("{} outside area A", words(what));
    }
    let mut out = String::new();
    let mut before = None;
    for c in rule.chars() {
        if c.is_uppercase() && before.is_some_and(char::is_lowercase) {
            out.push(' ');
            out.extend(c.to_lowercase());
        } else {
            out.push(if c == '_' { ' ' } else { c });
        }
        before = Some(c);
    }
    out
}

/// Words which are after a level number, FD, SD, SELECT or INDEXED BY, upper case, and the
/// names of paragraphs and sections in a procedure division: a word between two periods, or
/// between a period and SECTION. Words which are reserved are left out by the caller, so these
/// are headers. This has to be found out before anything is parsed. A word after a level number
/// which an integer follows is no name: the clauses after a data name start with a word, so it is
/// a clause, as `COLUMNS 1` of a report of ISO 2002 in an entry without a name.
pub fn declared(source: &[Data]) -> Vec<String> {
    declared_where(source, false)
}

/// Of [`declared`], those which surely are: `SELECT` of a file starts an entry, unlike that of EXEC SQL, and
/// a sentence of one word, as `RAISE.` of managed code is, is not taken for a paragraph; nor is the last
/// part of `AS TYPE System.Decimal.`: the period which ends a sentence has a space or the end of the
/// line after it.
fn declared_items(source: &[Data]) -> Vec<String> {
    declared_where(source, true)
}

fn declared_where(source: &[Data], surely: bool) -> Vec<String> {
    let (pieces, touching) = pieces_and_touching(source);
    let is_level = |w: &str| matches!(w.parse(), Ok(1..=49 | 66 | 77 | 78 | 88)) && w.len() <= 2;
    let at = |i: usize, back: usize| i.checked_sub(back).map_or(".", |i| pieces[i].as_str());
    let after = |i: usize| pieces.get(i + 1).map_or("", String::as_str);
    // Whether each piece is in a procedure division.
    let mut in_procedures = Vec::with_capacity(pieces.len());
    let mut is_in = false;
    for (i, p) in pieces.iter().enumerate() {
        match (p.as_str(), after(i)) {
            ("PROCEDURE", "DIVISION") => is_in = true,
            ("IDENTIFICATION" | "ID" | "ENVIRONMENT" | "DATA", "DIVISION") => is_in = false,
            ("END", "PROGRAM" | "METHOD" | "CLASS" | "FACTORY" | "OBJECT" | "FUNCTION" | "INTERFACE") => is_in = false,
            (p, _) if p.ends_with("-ID") => is_in = false,
            _ => {}
        }
        in_procedures.push(is_in);
    }
    let integer_after = |i: usize| pieces.get(i + 1).is_some_and(|p| p.chars().all(|c| c.is_ascii_digit()));
    let is_declared = |&i: &usize| match at(i, 1) {
        "FD" | "SD" | "SELECT" => !surely || at(i, 2) == ".",
        "OPTIONAL" => at(i, 2) == "SELECT" && (!surely || at(i, 3) == "."),
        "INDEXED" => i > 0,
        "BY" => at(i, 2) == "INDEXED",
        "." if surely && touching[i] => false,
        "." if in_procedures[i] && after(i) == "SECTION" => true,
        "." if in_procedures[i] && after(i) == "." => !(surely && matches!(pieces[i].as_str(), "RAISE" | "END-TRY" | "END-SYNC")),
        level => i > 0 && is_level(level) && at(i, 2) == "." && !integer_after(i),
    };
    (0..pieces.len()).filter(is_declared).map(|i| pieces[i].clone()).collect()
}

/// Words with which statements start that the source defines itself, upper case: those
/// in `INVOKED AS ==MOVE-OBJECT-HANDLE <obj> <handle>==` (Micro Focus), of which there is
/// also a copybook with `INVOKE AS`. `AS` can be left out, and more signatures follow `OR`
/// (HRLHLHOOXT08IMG); one with `FUNCTION` defines a function, not a statement. A copybook
/// which is not expanded defines none.
pub fn defined_statements(source: &[Data]) -> BTreeSet<Rc<str>> {
    let is_invoked = |word: &str| ["INVOKED", "INVOKE"].iter().any(|w| word.eq_ignore_ascii_case(w));
    if !source.iter().any(|d| d.as_token().is_some_and(|t| is_invoked(&t.text()))) {
        return BTreeSet::new();
    }
    let pieces = pieces(source);
    let is_delimiter = |p: &String| !p.is_empty() && p.chars().all(|c| c == '=');
    // A verb signature at `j`: the word it defines, if a statement, and where it ends.
    let signature = |mut j: usize| -> Option<(Option<Rc<str>>, usize)> {
        if pieces.get(j).is_some_and(|p| p == "AS") {
            j += 1;
        }
        let function = pieces.get(j).is_some_and(|p| p == "FUNCTION");
        if function {
            j += 1;
        }
        let rest = pieces.get(j..)?;
        // Pseudo-text starts with `==`, so `INVOKED = B` of a data item INVOKED is none.
        let opening = rest.iter().take_while(|p| is_delimiter(p)).count();
        let equals: usize = rest[..opening].iter().map(String::len).sum();
        let word = rest.get(opening).filter(|w| equals >= 2 && w.starts_with(char::is_alphanumeric))?;
        let inside = rest[opening..].iter().take_while(|p| !is_delimiter(p)).count();
        let closing = rest[opening + inside..].iter().take_while(|p| is_delimiter(p)).count();
        Some(((!function).then(|| Rc::from(word.as_str())), j + opening + inside + closing))
    };
    let mut words = BTreeSet::new();
    for i in (0..pieces.len()).filter(|&i| is_invoked(&pieces[i])) {
        let mut next = signature(i + 1);
        while let Some((word, end)) = next {
            words.extend(word);
            next = if pieces.get(end).is_some_and(|p| p == "OR") { signature(end + 1) } else { None };
        }
    }
    words
}

/// The program text, upper case, with each word in one piece: those with digits are
/// several tokens.
fn pieces(source: &[Data]) -> Vec<String> {
    pieces_and_touching(source).0
}

/// The same, and whether each piece follows the one before it without a space or the end of a line.
fn pieces_and_touching(source: &[Data]) -> (Vec<String>, Vec<bool>) {
    let mut pieces: Vec<String> = Vec::new();
    let mut touching = Vec::new();
    let mut goes_on = false;
    let mut touches = false;
    for d in source {
        let Some(t) = d.as_token().filter(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.text().trim().is_empty()) else {
            (goes_on, touches) = (false, false);
            continue;
        };
        let is_word = t.text().chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'));
        match pieces.last_mut() {
            Some(last) if goes_on && is_word => last.push_str(&t.text().to_uppercase()),
            _ => {
                pieces.push(t.text().to_uppercase());
                touching.push(touches);
            }
        }
        (goes_on, touches) = (is_word, true);
    }
    (pieces, touching)
}

/// What the rest of the program tells, with the icons of its box in the Language Reference of
/// Enterprise Developer 11.0, for FLAG of the dialects with icons. A relative subscript of a data name is
/// here, as the grammar does not know an index name from a data name (its box has ANS85,
/// GUID-651DDF89). Not here is a
/// recording mode of a line sequential file, which no format has, while the file description
/// itself is here.
fn by_box_icons(tree: &Rc<Tree>, dialect: &Dialect) -> Vec<(TokenRef, &'static str, &'static [&'static str])> {
    let level = dialect.micro_focus_level().unwrap_or(u32::MAX);
    // GUID-651DDF89: an arithmetic expression ISO2002 MF, a relative subscript ANS85, a data name
    // after an index name MF. Without the REPOSITORY paragraph, of ISO2002, a name with parentheses
    // is a table.
    let mut found: Vec<(TokenRef, &'static str, &'static [&'static str])> = arithmetic_subscripts(tree)
        .into_iter()
        .map(|(t, relative)| if relative { (t, "relative subscript", &["ANS85"][..]) } else { (t, "arithmetic expression as a subscript", &["ISO2002", "MF"][..]) })
        .collect();
    found.extend(relative_subscript_data_names(tree).into_iter().map(|(t, what)| (t, what, &["MF"][..])));
    // GUID-651DDF89: a relative subscript of a data name ANS85; that of an index name is in the
    // standard of 1974.
    found.extend(relative_by_data_names(tree).into_iter().filter_map(|s| Some((s.start_token()?, "relative subscript", &["ANS85"][..]))));
    // HRLHLHPDFB10IMG (READ) ISO2002 MF, but MF alone in 3.0 and 4.0 (lrpdfb10), level 19;
    // HRLHLHPDFC18IMG (START) MF.
    let read: &'static [&'static str] = if level >= 20 { &["ISO2002", "MF"] } else { &["MF"] };
    found.extend(split_key_uses(tree).into_iter().map(|(t, what)| (t, what, if what.ends_with("READ") { read } else { &["MF"][..] })));
    // HRLHLHPDFC06IMG (SEARCH ALL): the key on the right OSVS.
    found.extend(reversed_search_keys(tree).into_iter().map(|(t, what)| (t, what, &["OSVS"][..])));
    // HRLHLHPDFC03 (SET): the formats of pointers, object references and condition values.
    found.extend(set_format_uses(tree, level));
    // HRLHLHPDFC45IMG (START format 3, of a thread): MF.
    found.extend(start_thread_uses(tree).into_iter().map(|(t, what)| (t, what, &["MF"][..])));
    // GUID-53ED6D97 (CALL): procedure-pointer-1 MF COB370.
    found.extend(procedure_pointer_calls(tree).into_iter().map(|(t, what)| (t, what, &["MF", "COB370"][..])));
    // HRLHLHPDFC33IMG (WRITE format 3): NOT INVALID KEY and END-WRITE MF; the format, and so
    // INVALID KEY, OSVS VSC2 MF (the icons of HRLHLHPDFC0E before format 3).
    found.extend(by_write_formats(tree, "VSC2", 4).into_iter().map(|(t, what)| {
        (t, what, if what.starts_with("INVALID KEY") { &["OSVS", "VSC2", "MF"][..] } else { &["MF"][..] })
    }));
    // HRLHLHPDF801IMG (ACCEPT format 1), HRLHLHPDF80D: a function name in place of a mnemonic name
    // OSVS VSC2 MF.
    found.extend(function_names_for_mnemonics(tree).into_iter().map(|(t, what)| (t, what, &["OSVS", "VSC2", "MF"][..])));
    found.extend(by_file_formats(tree, "VSC2").into_iter().filter_map(|(t, what)| {
        let icons: &'static [&'static str] = match what {
            // HRLHLHRWRI01IMG.
            "recording mode of a report file" | "data name in the LABEL clause of a report file" => &["OSVS"],
            "DATA RECORDS of a report file" => &["OSVS", "MF"],
            // HRLHLHPDF302IMG.
            "line sequential file description entry" => &["MF", "XOPEN"],
            // HRLHLHPDF406IMG, HRLHLHPDF407IMG.
            "recording mode of a relative file" | "recording mode of an indexed file" => &["MF"],
            // HRLHLHPDF210IMG (SELECT format 5).
            "EXTERNAL or DYNAMIC after ASSIGN TO of a sort file" | "FILE STATUS of a sort file" => &["MF"],
            _ => return None,
        };
        Some((t, what, icons))
    }));
    // GUID-49AC93D0 (IF): END-IF after NEXT SENTENCE VSC2 MF; after a statement ANS85, which the
    // grammar marks.
    found.extend(end_ifs_after_next_sentence(tree).into_iter().map(|t| (t, "END-IF after NEXT SENTENCE", &["VSC2", "MF"][..])));
    found
}

/// The END-IF of each IF whose last branch is NEXT SENTENCE.
fn end_ifs_after_next_sentence(tree: &Rc<Tree>) -> Vec<TokenRef> {
    let mut found = Vec::new();
    walk(tree, &mut |n| {
        if !n.is_node_named("ifStatement") {
            return;
        }
        let children = n.children();
        let Some(end) = children.iter().find(|c| c.is_node_named("end")).and_then(|e| e.start_token()) else {
            return;
        };
        let branch = children.iter().rev().find(|c| c.is_node_named("thenBranch") || c.is_node_named("elseBranch"));
        let next_sentence = branch.and_then(|b| b.child_named("nestedStatements")).is_some_and(|s| {
            let statements: Vec<_> = s.children().into_iter().filter(|c| c.is_node_named("statement")).collect();
            matches!(&statements[..], [only] if only.child_named("nextSentenceStatement").is_some())
        });
        if next_sentence {
            found.push(end);
        }
    });
    found
}

/// The names after FROM of ACCEPT and UPON of DISPLAY which the special names paragraph does not
/// define as mnemonic names: function names in their place. The grammar takes both alike.
fn function_names_for_mnemonics(tree: &Rc<Tree>) -> Vec<(TokenRef, &'static str)> {
    let mut defined = BTreeSet::new();
    walk(tree, &mut |n| {
        if n.is_node_named("specialNamesParagraph") {
            walk(n, &mut |m| {
                if m.is_node_named("mnemonicName") {
                    defined.insert(m.program_text().trim().to_ascii_uppercase());
                }
            });
        }
    });
    let mut found = Vec::new();
    let mut check = |name: &Rc<Tree>| {
        let text = name.program_text().trim().to_ascii_uppercase();
        if !defined.contains(&text) {
            found.extend(name.start_token().map(|t| (t, "function name in place of a mnemonic name")));
        }
    };
    walk(tree, &mut |n| {
        if n.is_node_named("acceptFromMnemonic") {
            if let Some(name) = n.children().into_iter().find(|c| c.is_node_named("mnemonicName")) {
                check(&name);
            }
        } else {
            // UPON of DISPLAY, wherever the rule has it.
            let mut upon = false;
            for c in n.children() {
                if c.is_token() && c.text().eq_ignore_ascii_case("UPON") {
                    upon = true;
                } else if upon && (c.is_node_named("environmentName") || c.is_node_named("mnemonicName")) {
                    check(&c);
                    break;
                }
            }
        }
    });
    found
}

/// The relative subscripts whose name is not that of an index, which INDEXED BY defines.
fn relative_by_data_names(tree: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let indexes: BTreeSet<String> = defined_names(tree)
        .iter()
        .filter(|n| n.is_node_named("indexName"))
        .map(|n| n.program_text().trim().to_uppercase())
        .collect();
    let mut found = Vec::new();
    let mut todo = vec![tree.clone()];
    while let Some(t) = todo.pop() {
        for c in t.children().into_iter().rev().filter(|c| c.is_node()) {
            if c.is_node_named("relativeSubscript") {
                let name = c.children().into_iter().find(|n| n.is_node_named("identifier"));
                if name.is_some_and(|n| !indexes.contains(&n.program_text().trim().to_uppercase())) {
                    found.push(c.clone());
                }
            }
            todo.push(c);
        }
    }
    found
}

/// The OCCURS clauses of data description entries at level 01 or 77, with that level.
fn top_level_occurs(tree: &Rc<Tree>) -> Vec<(TokenRef, String)> {
    let mut found = Vec::new();
    let mut todo = vec![tree.clone()];
    while let Some(t) = todo.pop() {
        if !t.is_node_named("dataDescriptionEntry") {
            todo.extend(t.children().into_iter().filter(|c| c.is_node()));
            continue;
        }
        // The first level number is that of the entry; there are no entries within.
        let mut level = None;
        let mut within = vec![t.clone()];
        while let Some(c) = within.pop() {
            if c.is_node_named("levelNumber") && level.is_none() {
                level = Some(c.program_text().trim().to_string());
            } else if c.is_node_named("occursClause") {
                let top = level.as_deref().and_then(|l| l.parse::<u32>().ok()).is_some_and(|l| l == 1 || l == 77);
                if let Some(token) = c.start_token().filter(|_| top) {
                    found.push((token, level.clone().unwrap_or_default()));
                }
            } else {
                within.extend(c.children().into_iter().filter(|c| c.is_node()).rev());
            }
        }
    }
    found
}

/// The subscripts with an operator which are no relative subscripts, a name and an integer with one `+` or `-` between
/// them. The name may be qualified, and in place of the integer stands any name which is not that of a data item, as it
/// may be a constant. In a source which names functions in REPOSITORY, a name with arguments may be a function.
fn expression_subscripts(tree: &Rc<Tree>) -> Vec<TokenRef> {
    const BITWISE: &[&str] = &["B-OR", "B-XOR", "B-EXOR", "B-AND", "B-SHIFT-L", "B-SHIFT-R", "B-SHIFT-LC", "B-SHIFT-RC"];
    // What has operators of its own, and names: B-AND and the like may be names of data items.
    const APART: &[&str] = &["cobolWord", "functionWithoutKeyword", "function", "referenceModifier", "arithmeticSubscript"];
    let data = data_item_names(tree);
    let mut has_functions = false;
    walk(tree, &mut |n| has_functions |= n.is_node_named("functionSpecifier"));
    let is_expression = |argument: &Rc<Tree>| {
        let (mut signs, mut others) = (0, false);
        let mut todo = argument.children();
        while let Some(n) = todo.pop() {
            match n.name() {
                Some("add" | "subtract") => signs += 1,
                Some("multiply" | "divide" | "power") => others = true,
                _ => others |= n.is_token() && BITWISE.contains(&n.text().to_ascii_uppercase().as_str()),
            }
            if !APART.iter().any(|a| n.is_node_named(a)) {
                todo.extend(n.children());
            }
        }
        let words: Vec<String> = argument.tokens().into_iter().map(|k| k.text().trim().to_ascii_uppercase()).filter(|k| !k.is_empty()).collect();
        let is_relative = match &words[..] {
            [name, qualifiers @ .., sign, right] => {
                name.starts_with(|c: char| c.is_ascii_alphabetic())
                    && qualifiers.first().is_none_or(|q| q == "OF" || q == "IN")
                    && (sign == "+" || sign == "-")
                    && !data.contains(right)
            }
            _ => false,
        };
        others || signs > 1 || (signs == 1 && !is_relative)
    };
    let mut found: Vec<TokenRef> = relative_subscript_data_names(tree).into_iter().map(|(token, _)| token).collect();
    walk(tree, &mut |n| {
        if n.is_node_named("functionWithoutKeyword") && !has_functions {
            if n.children().iter().any(|a| a.is_node_named("argument") && is_expression(a)) {
                found.extend(n.start_token());
            }
        } else if n.is_node_named("arithmeticSubscript") && is_expression(n) {
            found.extend(n.start_token());
        }
    });
    found
}

/// The names of the functions without the keyword FUNCTION which have an argument that no relative
/// subscript can be: a relative subscript is a name and an integer with one `+` or `-`
/// (HRLHLHCLANU045F002 of Enterprise Developer 11.0). And the first words of the arithmetic
/// subscripts of qualified names.
/// The subscripts which are arithmetic expressions, and, with `true`, the relative subscripts which
/// the parser took for the argument of a function without its keyword.
fn arithmetic_subscripts(tree: &Rc<Tree>) -> Vec<(TokenRef, bool)> {
    const SIGNS: &[&str] = &["add", "subtract"];
    const OTHERS: &[&str] = &["B-OR", "B-XOR", "B-EXOR", "B-AND", "B-SHIFT-L", "B-SHIFT-R", "B-SHIFT-LC", "B-SHIFT-RC"];
    let word = |t: &Rc<Tree>| t.tokens().into_iter().find(|k| !k.text().trim().is_empty());
    // An index name and an integer is the relative indexing of the standard of 1974, which is no
    // relative subscript (GUID-651DDF89).
    let mut indexes = BTreeSet::new();
    walk(tree, &mut |n| {
        if n.is_node_named("indexName") {
            indexes.insert(n.program_text().trim().to_ascii_uppercase());
        }
    });
    let mut found = Vec::new();
    let mut todo = vec![tree.clone()];
    while let Some(t) = todo.pop() {
        for c in t.children() {
            if c.is_node_named("functionWithoutKeyword") {
                let name = c.children().into_iter().find(|n| n.is_node_named("functionName")).and_then(|n| word(&n));
                let mut relatives = false;
                let impossible = c.children().into_iter().filter(|n| n.is_node_named("argument")).any(|a| {
                    let mut signs = 0;
                    let mut other = false;
                    let mut nodes = vec![a.clone()];
                    while let Some(n) = nodes.pop() {
                        for k in n.children() {
                            match k.name() {
                                Some(name) if SIGNS.contains(&name) => signs += 1,
                                Some("multiply" | "divide" | "power") => other = true,
                                _ => other |= k.is_token() && (k.text() == "(" || OTHERS.contains(&k.text().to_ascii_uppercase().as_str())),
                            }
                            if k.has_children() {
                                nodes.push(k);
                            }
                        }
                    }
                    // One sign is a relative subscript only between a name and an unsigned integer, as
                    // in (DN2 + 3); (2 + 3) or (DN2 + DN3) is an arithmetic expression (GUID-651DDF89).
                    let words: Vec<String> = a.tokens().into_iter().map(|k| k.text().trim().to_string()).filter(|k| !k.is_empty()).collect();
                    let relative = words.len() == 3
                        && words[0].starts_with(|c: char| c.is_ascii_alphabetic())
                        && words[2].chars().all(|c| c.is_ascii_digit());
                    relatives |= !other && signs == 1 && relative && !indexes.contains(&words[0].to_ascii_uppercase());
                    other || signs > 1 || (signs == 1 && !relative)
                });
                found.extend(name.clone().filter(|_| impossible).map(|t| (t, false)));
                found.extend(name.filter(|_| !impossible && relatives).map(|t| (t, true)));
            }
            // After a qualifier it can only be a subscript (see qualifiedDataName).
            if c.is_node_named("arithmeticSubscript") {
                found.extend(word(&c).map(|t| (t, false)));
            }
            if c.has_children() {
                todo.push(c);
            }
        }
    }
    found
}

/// Visits the nodes of a tree in document order.
fn walk(tree: &Rc<Tree>, f: &mut impl FnMut(&Rc<Tree>)) {
    f(tree);
    for c in tree.children() {
        walk(&c, f);
    }
}

/// The name of the first `dataName` in a tree and the token where it starts.
fn first_data_name(tree: &Rc<Tree>) -> Option<(String, TokenRef)> {
    if tree.is_node_named("dataName") {
        let name = tree.program_text().trim().to_ascii_uppercase();
        return Some((name, tree.start_token()?));
    }
    for c in tree.children() {
        if let Some(found) = first_data_name(&c) {
            return Some(found);
        }
    }
    None
}

/// A WHEN of SEARCH ALL which compares with the key on the right, `value EQUAL key`: boxed OSVS
/// (HRLHLHPDFC06IMG of Enterprise Developer 11.0, the same bytes in 3.0 to 10.0). The grammar takes
/// any condition after WHEN, so the keys are those which the KEY phrases of OCCURS in the program
/// name; a comparison is the other way round if its object is one of them and its subject is not.
fn reversed_search_keys(tree: &Rc<Tree>) -> Vec<(TokenRef, &'static str)> {
    let mut keys = BTreeSet::new();
    walk(tree, &mut |n| {
        if n.is_node_named("keyIs") {
            for c in n.children().into_iter().filter(|c| c.is_node_named("qualifiedDataName")) {
                if let Some((name, _)) = first_data_name(&c) {
                    keys.insert(name);
                }
            }
        }
    });
    if keys.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    walk(tree, &mut |n| {
        if !n.is_node_named("searchStatement") {
            return;
        }
        let children = n.children();
        let all = children.iter().find(|c| c.is_token() && !c.text().trim().is_empty() && !c.text().eq_ignore_ascii_case("SEARCH"));
        if !all.is_some_and(|c| c.text().eq_ignore_ascii_case("ALL")) {
            return;
        }
        for when in children.iter().filter(|c| c.is_node_named("when")) {
            let condition = when.children().into_iter().find(|c| c.is_node_named("condition"));
            let Some(condition) = condition else { continue };
            walk(&condition, &mut |r| {
                if !r.is_node_named("relationCondition") {
                    return;
                }
                let parts = r.children();
                let subject = parts.iter().find(|c| c.is_node_named("relationSubject"));
                let object = parts.iter().find(|c| c.is_node_named("relationObject"));
                let (Some(subject), Some(object)) = (subject, object) else { return };
                let is_key = |t: &Rc<Tree>| first_data_name(t).is_some_and(|(name, _)| keys.contains(&name));
                if is_key(object) && !is_key(subject) {
                    if let Some(token) = subject.tokens().into_iter().find(|t| !t.text().trim().is_empty()) {
                        found.push((token, "comparison with the key on the right in SEARCH ALL"));
                    }
                }
            });
        }
    });
    found
}

/// INVALID and NOT INVALID without KEY in WRITE and REWRITE, which Micro Focus draws with KEY
/// underlined: WRITE in all versions (lrpdfc33 and lrpdfc34 of Enterprise Developer 3.0 to 5.0,
/// HRLHLHPDFC33IMG and HRLHLHPDFC34IMG of 6.0 to 11.0), REWRITE from 5.0 on, level 20
/// (HRLHLHPDFC03IMG; lrpdfc03 of 3.0 and 4.0 has KEY not underlined). DELETE, READ and START draw
/// KEY not underlined in all versions (HRLHLHPDF818IMG, HRLHLHPDFB09IMG, HRLHLHPDFC17IMG), as the
/// standard of 1985 has it everywhere; the grammar takes it so for all statements.
fn bare_invalid_keys(tree: &Rc<Tree>, level: Option<u32>) -> Vec<(TokenRef, &'static str)> {
    let rewrite = level.map_or(true, |l| l >= 20);
    let mut found = Vec::new();
    walk(tree, &mut |n| {
        let what = match n.name() {
            Some("writeStatement") => "INVALID without KEY in WRITE",
            Some("rewriteStatement") if rewrite => "INVALID without KEY in REWRITE",
            _ => return,
        };
        for c in n.children() {
            if !(c.is_node_named("invalidKey") || c.is_node_named("notInvalidKey")) {
                continue;
            }
            let tokens: Vec<_> = c.tokens().into_iter().filter(|t| !t.text().trim().is_empty()).collect();
            let at = tokens.iter().position(|t| t.text().eq_ignore_ascii_case("INVALID"));
            let Some(at) = at else { continue };
            if !tokens.get(at + 1).is_some_and(|t| t.text().eq_ignore_ascii_case("KEY")) {
                found.push((tokens[at].clone(), what));
            }
        }
    });
    found
}

/// A split key in READ and START (HRLHLHPDFB10IMG and HRLHLHPDFC18IMG of Enterprise Developer
/// 11.0): the file control section names it in RECORD KEY or ALTERNATE RECORD KEY with a
/// concatenation of data names, and READ and START use it as a data name. The grammar cannot tell
/// it from a data name, so the names of the split keys of the program are collected first.
fn split_key_uses(tree: &Rc<Tree>) -> Vec<(TokenRef, &'static str)> {
    let mut split = BTreeSet::new();
    walk(tree, &mut |n| {
        if !n.is_node_named("recordKeyDefinition") {
            return;
        }
        let is_split = n.tokens().iter().any(|t| {
            let text = t.text();
            text == "=" || text.eq_ignore_ascii_case("SOURCE")
        });
        if !is_split {
            return;
        }
        if let Some(name) = n.children().into_iter().find(|c| c.is_node_named("identifier")).and_then(|i| first_data_name(&i)) {
            split.insert(name.0);
        }
    });
    if split.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    walk(tree, &mut |n| {
        if n.is_node_named("readStatement") {
            let mut key = false;
            for c in n.children() {
                if c.is_token() {
                    if c.text().eq_ignore_ascii_case("KEY") {
                        key = true;
                    }
                    continue;
                }
                if !key {
                    continue;
                }
                if c.is_node_named("qualifiedDataName") {
                    if let Some((name, token)) = first_data_name(&c) {
                        if split.contains(&name) {
                            found.push((token, "split key in READ"));
                        }
                    }
                }
                break;
            }
        } else if n.is_node_named("startStatement") {
            let mut key = false;
            let mut relop = false;
            for c in n.children() {
                if c.is_token() {
                    if c.text().eq_ignore_ascii_case("KEY") {
                        key = true;
                    }
                    continue;
                }
                if !key {
                    continue;
                }
                if c.is_node_named("relop") {
                    relop = true;
                    continue;
                }
                if !relop {
                    continue;
                }
                if c.is_node_named("identifier") {
                    if let Some((name, token)) = first_data_name(&c) {
                        if split.contains(&name) {
                            found.push((token, "split key in START"));
                        }
                    }
                    break;
                }
                if c.is_node_named("literal") {
                    break;
                }
            }
        }
    });
    found
}

/// A data name after `+` or `-` of an index name in a relative subscript (HRLHLHCLANU045F002 of
/// Enterprise Developer 11.0): only Micro Focus has it, and the grammar takes any word there for
/// an integer constant. The names of the data items of the program tell it from a constant.
fn relative_subscript_data_names(tree: &Rc<Tree>) -> Vec<(TokenRef, &'static str)> {
    let data = data_item_names(tree);
    if data.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    walk(tree, &mut |n| {
        if !n.is_node_named("relativeSubscript") {
            return;
        }
        let right = n.children().into_iter().find(|c| c.is_node_named("integer"));
        let Some(right) = right else { return };
        let text = right.program_text().trim().to_ascii_uppercase();
        if data.contains(&text) {
            if let Some(token) = right.start_token() {
                found.push((token, "data name after + or - of an index name"));
            }
        }
    });
    found
}

/// The names of the data items of the program, in upper case, but those which are constants too.
fn data_item_names(tree: &Rc<Tree>) -> BTreeSet<String> {
    let mut data = BTreeSet::new();
    let mut constants = BTreeSet::new();
    walk(tree, &mut |n| {
        let entry = match n.name() {
            Some("dataDescriptionEntry") => {
                n.children().into_iter().find(|c| c.is_node_named("entryName")).and_then(|e| first_data_name(&e))
            }
            Some("constantEntry") => {
                let mut found = None;
                walk(n, &mut |c| {
                    if found.is_none() && c.is_node_named("entryName") {
                        found = first_data_name(c);
                    }
                });
                found
            }
            _ => None,
        };
        if let Some((name, _)) = entry {
            if n.is_node_named("constantEntry") {
                constants.insert(name);
            } else {
                data.insert(name);
            }
        }
    });
    data.retain(|name| !constants.contains(name));
    data
}

/// A procedure pointer as the program of CALL (GUID-53ED6D97 of Enterprise Developer 11.0): it is
/// an identifier there, and only the data division tells it from a data name by its usage.
fn procedure_pointer_calls(tree: &Rc<Tree>) -> Vec<(TokenRef, &'static str)> {
    let mut pointers = BTreeSet::new();
    walk(tree, &mut |n| {
        if !n.is_node_named("dataDescriptionEntry") {
            return;
        }
        let is_pointer = n
            .children()
            .into_iter()
            .find(|c| c.is_node_named("usageClause"))
            .is_some_and(|u| u.tokens().iter().any(|t| t.text().eq_ignore_ascii_case("PROCEDURE-POINTER")));
        if !is_pointer {
            return;
        }
        let name = n.children().into_iter().find(|c| c.is_node_named("entryName")).and_then(|e| first_data_name(&e));
        if let Some((name, _)) = name {
            pointers.insert(name);
        }
    });
    if pointers.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    walk(tree, &mut |n| {
        if !n.is_node_named("callStatement") {
            return;
        }
        let program = n.children().into_iter().find(|c| c.is_node_named("programName"));
        let name = program.and_then(|p| first_data_name(&p));
        if let Some((name, token)) = name {
            if pointers.contains(&name) {
                found.push((token, "procedure pointer in CALL"));
            }
        }
    });
    found
}

/// The formats of SET which only the usage of the names before TO, UP or DOWN tells (HRLHLHPDFC03
/// of Enterprise Developer 11.0): a pointer, format 3 with TO (VSC2, HRLHLHPDFC10IMG) and format 5
/// with UP or DOWN (ISO2002 MF, HRLHLHPDFC11IMG); a procedure pointer, format 8 (MF,
/// HRLHLHPDFC14IMG); an object reference, format 9 (ISO2002 MF, HRLHLHPDFC35IMG); the pointers of
/// events, monitors, mutexes and semaphores, formats 10 to 17 (MF, HRLHLHPDFC36IMG to C39IMG,
/// C41IMG to C44IMG); a condition value, format 20 (NET JVM, GUID-7E83ECBD). The grammar takes
/// them as the formats of indexes and conditions, whose words they share, so the usages of the
/// program are collected first. The data of .NET of format 21 (GUID-CAD90412) is not told from an
/// index data item of format 6 by a usage, so it is not here. Below level 22 (4.0 to 6.0), a pointer
/// with TO is of format 4 too, ISO2002 MF (HRLHLHPDFC55IMG), which the grammar tells where it is
/// ADDRESS without OF.
fn set_format_uses(tree: &Rc<Tree>, level: u32) -> Vec<(TokenRef, &'static str, &'static [&'static str])> {
    let find = |t: &Rc<Tree>, name: &str| {
        let mut todo = vec![t.clone()];
        while let Some(n) = todo.pop() {
            for c in n.children().into_iter().rev() {
                if c.is_node_named(name) {
                    return Some(c);
                }
                if c.has_children() {
                    todo.push(c);
                }
            }
        }
        None
    };
    let mut usages: BTreeMap<String, &'static str> = BTreeMap::new();
    walk(tree, &mut |n| {
        if !n.is_node_named("dataDescriptionEntry") {
            return;
        }
        let Some(usage) = find(n, "usageClause") else { return };
        let words: Vec<String> = usage.tokens().iter().map(|t| t.text().trim().to_ascii_uppercase()).filter(|t| !t.is_empty()).collect();
        let kind = match words.iter().map(String::as_str).filter(|w| *w != "USAGE" && *w != "IS").collect::<Vec<_>>().as_slice() {
            ["POINTER"] => "pointer",
            ["PROCEDURE-POINTER"] => "procedure pointer",
            ["OBJECT", "REFERENCE", ..] => "object reference",
            ["EVENT-POINTER"] => "event pointer",
            ["MONITOR-POINTER"] => "monitor pointer",
            ["MUTEX-POINTER"] => "mutex pointer",
            ["SEMAPHORE-POINTER"] => "semaphore pointer",
            ["CONDITION-VALUE"] => "condition value",
            _ => return,
        };
        if let Some(entry) = find(n, "entryName") {
            let name = entry.program_text().trim().to_ascii_uppercase();
            usages.insert(name, kind);
        }
    });
    if usages.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    walk(tree, &mut |n| {
        if !n.is_node_named("setStatement") {
            return;
        }
        // The words, each with its first token: a name can be more than one token (`EP` `1`).
        let mut words: Vec<(String, TokenRef)> = Vec::new();
        let mut apart = true;
        for t in n.tokens() {
            let text = t.text();
            if text.trim().is_empty() {
                apart = true;
                continue;
            }
            match words.last_mut() {
                Some((word, _)) if !apart => word.push_str(&text.to_ascii_uppercase()),
                _ => words.push((text.to_ascii_uppercase(), t.clone())),
            }
            apart = false;
        }
        let mut target: Option<(TokenRef, &'static str)> = None;
        for (i, (text, t)) in words.iter().enumerate().skip(1) {
            if matches!(text.as_str(), "TO" | "UP" | "DOWN" | "=") {
                // A condition name set to a condition value is format 20 too (condition-name-3 TO
                // identifier-17, GUID-7E83ECBD).
                let value = words.get(i + 1).and_then(|(v, token)| {
                    let kind = *usages.get(v)?;
                    (kind == "condition value").then(|| (token.clone(), kind))
                });
                let Some((token, kind)) = target.take().or(value) else { break };
                let by = text == "UP" || text == "DOWN";
                let (what, icons): (&'static str, &'static [&'static str]) = match (kind, by) {
                    ("pointer", false) if level < 22 => ("SET of a pointer", &["VSC2", "ISO2002", "MF"]),
                    ("pointer", false) => ("SET of a pointer", &["VSC2"]),
                    ("pointer", true) => ("SET of a pointer UP or DOWN", &["ISO2002", "MF"]),
                    ("object reference", _) => ("SET of an object reference", &["ISO2002", "MF"]),
                    ("condition value", _) => ("SET of a condition value", &["NET", "JVM"]),
                    ("procedure pointer", _) => ("SET of a procedure pointer", &["MF"]),
                    ("event pointer", _) => ("SET of an event pointer", &["MF"]),
                    ("monitor pointer", _) => ("SET of a monitor pointer", &["MF"]),
                    ("mutex pointer", _) => ("SET of a mutex pointer", &["MF"]),
                    _ => ("SET of a semaphore pointer", &["MF"]),
                };
                found.push((token, what, icons));
                break;
            }
            if target.is_none() {
                if let Some(kind) = usages.get(text) {
                    target = Some((t.clone(), *kind));
                }
            }
        }
    });
    found
}

/// START with one name and nothing else: the START of a file (format 1, HRLHLHPDFC17IMG), or, if
/// the name is a data item of the program and no file, the START of a thread with an identifier or
/// a procedure pointer (format 3, MF, HRLHLHPDFC45IMG), which the grammar takes as a file name. A
/// name which the program does not declare is left a file, as a copybook may declare it.
fn start_thread_uses(tree: &Rc<Tree>) -> Vec<(TokenRef, &'static str)> {
    let mut files = BTreeSet::new();
    let mut data = BTreeSet::new();
    let mut starts = Vec::new();
    walk(tree, &mut |n| {
        if n.is_node_named("dataDescriptionEntry") {
            if let Some(entry) = n.children().into_iter().find(|c| c.is_node_named("entryName")) {
                data.insert(entry.program_text().trim().to_ascii_uppercase());
            }
        } else if n.is_node_named("selectStatement") || n.is_node_named("fdFileDescriptionEntry") || n.is_node_named("sdFileDescriptionEntry") {
            let mut todo = vec![n.clone()];
            while let Some(t) = todo.pop() {
                for c in t.children() {
                    if c.is_node_named("fileName") {
                        files.insert(c.program_text().trim().to_ascii_uppercase());
                        return;
                    }
                    if c.has_children() {
                        todo.push(c);
                    }
                }
            }
        } else if n.is_node_named("startStatement") {
            if let Some(file) = n.children().into_iter().find(|c| c.is_node_named("fileName")) {
                starts.push(file);
            }
        }
    });
    starts
        .into_iter()
        .filter(|f| {
            let name = f.program_text().trim().to_ascii_uppercase();
            data.contains(&name) && !files.contains(&name)
        })
        .filter_map(|f| Some((f.start_token()?, "START of a thread")))
        .collect()
}

/// NOT INVALID KEY and END-WRITE in format 3 of WRITE, of a record sequential file, which VS
/// COBOL II does not have; format 4, of relative and indexed files, has them in VS COBOL II
/// (HRLHLHPDFC33IMG and HRLHLHPDFC34IMG of Enterprise Developer 11.0). The grammar takes both
/// for format 4. The versions 1 and 2 of VS COBOL II lack NOT INVALID KEY in either format, and
/// the first one lacks a bare END-WRITE too, which the marks of the grammar tell. A WRITE is of
/// format 3 only with INVALID KEY or NOT INVALID KEY; INVALID KEY itself is returned too, for
/// the dialects of `FLAG` which have no format 3 (its icons are OSVS VSC2 MF).
fn by_write_formats(tree: &Rc<Tree>, flag: &str, level: u8) -> Vec<(TokenRef, &'static str)> {
    if flag != "VSC2" || level < 3 {
        return Vec::new();
    }
    let find = |t: &Rc<Tree>, name: &str| {
        let mut todo = vec![t.clone()];
        while let Some(n) = todo.pop() {
            for c in n.children().into_iter().rev() {
                if c.is_node_named(name) {
                    return Some(c);
                }
                if c.has_children() {
                    todo.push(c);
                }
            }
        }
        None
    };
    let file_name = |t: &Rc<Tree>| find(t, "fileName").map(|n| n.program_text().trim().to_ascii_uppercase());
    let word = |t: &Rc<Tree>, words: &[&str]| {
        t.tokens().into_iter().find(|k| words.iter().any(|w| k.text().eq_ignore_ascii_case(w)))
    };
    let mut organizations: BTreeMap<String, String> = BTreeMap::new();
    let mut files: BTreeSet<String> = BTreeSet::new();
    let mut records: BTreeMap<String, String> = BTreeMap::new();
    let mut writes: Vec<Rc<Tree>> = Vec::new();
    walk(tree, &mut |n| match n.name() {
        Some("selectStatement") => {
            if let Some(file) = file_name(n) {
                let organization = find(n, "organizationClause")
                    .and_then(|o| word(&o, &["LINE", "RELATIVE", "INDEXED"]))
                    .map(|t| t.text().to_ascii_uppercase())
                    .unwrap_or_else(|| "SEQUENTIAL".to_string());
                organizations.insert(file, organization);
            }
        }
        Some("fileSection") => {
            let mut file: Option<String> = None;
            for c in n.children() {
                if c.is_node_named("fileDescriptionEntry") {
                    file = if find(&c, "fdFileDescriptionEntry").is_some() {
                        let name = file_name(&c);
                        if let Some(name) = &name {
                            files.insert(name.clone());
                        }
                        name
                    } else {
                        None
                    };
                } else if c.is_node_named("recordDescriptionEntry") {
                    if let Some(file) = &file {
                        let name = find(&c, "entryName").and_then(|e| first_data_name(&e));
                        if let Some((name, _)) = name {
                            records.insert(name, file.clone());
                        }
                    }
                } else if c.is_node_named("copyStatement") {
                    // What is copied may hold file descriptions, which the parse on its own
                    // does not have here.
                    file = None;
                }
            }
        }
        Some("writeStatement") => writes.push(n.clone()),
        _ => {}
    });
    let mut found = Vec::new();
    for write in writes {
        let children = write.children();
        let mut file = None;
        for c in &children {
            if c.is_node_named("fileName") {
                file = file_name(c);
                break;
            }
            if c.is_node_named("recordName") {
                file = first_data_name(c).and_then(|(name, _)| records.get(&name).cloned());
                break;
            }
        }
        let Some(file) = file else { continue };
        if !files.contains(&file) {
            continue;
        }
        if let Some(o) = organizations.get(&file) {
            if o == "RELATIVE" || o == "INDEXED" || o == "LINE" {
                continue;
            }
        }
        let invalid = children.iter().find(|c| c.is_node_named("invalidKey")).and_then(|n| n.start_token());
        if let Some(token) = &invalid {
            found.push((token.clone(), "INVALID KEY of a WRITE to a sequential file"));
        }
        let not_invalid = children.iter().find(|c| c.is_node_named("notInvalidKey")).and_then(|n| n.start_token());
        if let Some(token) = &not_invalid {
            found.push((token.clone(), "NOT INVALID KEY of a WRITE to a sequential file"));
        }
        // A bare END-WRITE is also of format 1 (HRLHLHPDFC31IMG), which draws it with no box:
        // only with INVALID KEY is the WRITE of format 3.
        let end = children.iter().find(|c| c.is_node_named("end")).and_then(|e| e.start_token());
        if let Some(token) = end.filter(|_| invalid.is_some() || not_invalid.is_some()) {
            if token.text().eq_ignore_ascii_case("END-WRITE") {
                found.push((token, "END-WRITE of a WRITE to a sequential file"));
            }
        }
    }
    found
}

/// What only the files of a format have, which the grammar does not know: where it is, and what
/// is flagged there. A file is of the format which its SELECT names, a sort file if an SD
/// describes it, and a report file if its FD has a REPORT clause.
fn by_file_formats(tree: &Rc<Tree>, flag: &str) -> Vec<(TokenRef, &'static str)> {
    let find = |t: &Rc<Tree>, name: &str| {
        let mut todo = vec![t.clone()];
        while let Some(n) = todo.pop() {
            for c in n.children().into_iter().rev() {
                if c.is_node_named(name) {
                    return Some(c);
                }
                todo.push(c);
            }
        }
        None
    };
    let file_name = |t: &Rc<Tree>| find(t, "fileName").map(|n| n.program_text().trim().to_ascii_uppercase());
    let word = |t: &Rc<Tree>, words: &[&str]| {
        t.tokens().into_iter().find(|k| words.iter().any(|w| k.text().eq_ignore_ascii_case(w)))
    };
    let mut found = Vec::new();
    let mut organizations: BTreeMap<String, String> = BTreeMap::new();
    let mut sorts: BTreeSet<String> = BTreeSet::new();
    let mut selects: Vec<(Rc<Tree>, String)> = Vec::new();
    let mut descriptions: Vec<(Rc<Tree>, String)> = Vec::new();
    let mut todo = vec![tree.clone()];
    while let Some(t) = todo.pop() {
        for c in t.children() {
            match c.name() {
                Some("selectStatement") => {
                    if let Some(name) = file_name(&c) {
                        let organization = find(&c, "organizationClause").and_then(|o| word(&o, &["LINE", "RELATIVE", "INDEXED"]));
                        if let Some(o) = organization {
                            organizations.insert(name.clone(), o.text().to_ascii_uppercase());
                        }
                        selects.push((c.clone(), name));
                    }
                }
                Some("fdFileDescriptionEntry" | "sdFileDescriptionEntry") => {
                    if let Some(name) = file_name(&c) {
                        if c.is_node_named("sdFileDescriptionEntry") {
                            sorts.insert(name.clone());
                        }
                        descriptions.push((c.clone(), name));
                    }
                }
                _ => {}
            }
            if c.has_children() {
                todo.push(c);
            }
        }
    }
    for (entry, name) in &descriptions {
        let is_fd = entry.is_node_named("fdFileDescriptionEntry");
        if is_fd && flag == "VSC2" && find(entry, "reportClause").is_some() {
            // Of a report file (HRLHLHRWRI0G): what OS/VS COBOL has, which VS COBOL II lacks.
            found.extend(find(entry, "recordingMode").and_then(|m| m.start_token()).map(|t| (t, "recording mode of a report file")));
            found.extend(find(entry, "dataRecords").and_then(|m| m.start_token()).map(|t| (t, "DATA RECORDS of a report file")));
            // The icon OSVS is on the box of the data names, as the icons of this diagram are on
            // their boxes (HRLHLHRWRI01IMG).
            let names = find(entry, "labelRecords").and_then(|l| find(&l, "dataName"));
            found.extend(names.and_then(|n| n.start_token()).map(|t| (t, "data name in the LABEL clause of a report file")));
        }
        if !is_fd {
            continue;
        }
        let Some(organization) = organizations.get(name) else { continue };
        if organization == "LINE" {
            found.extend(entry.start_token().map(|t| (t, "line sequential file description entry")));
        }
        // Only FIXED and VARIABLE are in the format of relative and indexed files, none at all
        // in that of line sequential files (HRLHLHPDF401).
        let what = match organization.as_str() {
            "LINE" => "recording mode of a line sequential file",
            "RELATIVE" => "recording mode of a relative file",
            _ => "recording mode of an indexed file",
        };
        found.extend(find(entry, "recordingMode").and_then(|m| word(&m, &["F", "V", "U", "S"])).map(|t| (t, what)));
    }
    for (select, name) in &selects {
        if !sorts.contains(name) {
            continue;
        }
        // Of a sort file (HRLHLHPDF209, format 5).
        found.extend(find(select, "assignClause").and_then(|a| word(&a, &["EXTERNAL", "DYNAMIC"])).map(|t| (t, "EXTERNAL or DYNAMIC after ASSIGN TO of a sort file")));
        // SORT STATUS is flagged wherever it is.
        found.extend(find(select, "fileStatusClause").and_then(|s| word(&s, &["FILE"])).map(|t| (t, "FILE STATUS of a sort file")));
    }
    found
}

/// The names which the program itself defines: of data, also in the screen section,
/// paragraphs, sections, files, indexes, programs, and those of SPECIAL-NAMES. Not a
/// mnemonic name which is the name of a device, as `SYSOUT IS PRINTER`, which
/// [`device_mnemonic_names`] gives.
pub fn defined_names(tree: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let mut found = Vec::new();
    let mut todo = vec![tree.clone()];
    while let Some(t) = todo.pop() {
        for c in t.children().into_iter().rev() {
            let is_device = || c.children().iter().any(|d| d.is_node_named("cobolDevice"));
            let defines = matches!(
                (t.name(), c.name()),
                (_, Some("entryName"))
                    | (Some("paragraph"), Some("paragraphName"))
                    | (Some("section" | "declarativeSection"), Some("sectionName"))
                    | (Some("selectClause"), Some("fileName"))
                    | (Some("indexedBy"), Some("indexName"))
                    | (Some("programIdParagraph"), Some("programName"))
                    | (Some("declareStatement"), Some("dataName"))
                    | (Some("functionIdParagraph"), Some("name"))
                    | (Some("classIdParagraph" | "interfaceIdParagraph" | "methodIdParagraph" | "propertyIdParagraph"), Some("name"))
                    | (Some("reportDescriptionEntry"), Some("reportName"))
                    | (Some("reportGroupDescriptionEntry"), Some("dataName"))
                    | (Some("delegateIdParagraph"), Some("delegateName"))
                    | (Some("enumIdParagraph"), Some("enumName"))
                    | (Some("iteratorIdParagraph"), Some("iteratorName"))
                    | (Some("valueTypeIdParagraph"), Some("valuetypeName"))
                    | (Some("attributeIdParagraph"), Some("attributeName"))
                    | (Some("programPrototypeIdParagraph" | "functionPrototypeIdParagraph"), Some("name"))
                    | (Some("callPrototypeIdParagraph"), Some("programName"))
                    | (Some("screenDescriptionEntry" | "windowDescriptionEntry"), Some("screenName"))
                    | (Some("alphabetIs" | "classIs"), Some("identifier"))
                    | (Some("symbolicChars"), Some("symbolicCharacter"))
                    | (Some("symbolicConstantIs"), Some("symbolicConstant"))
                    | (Some("specialNameStatement" | "switchStatus"), Some("conditionName"))
            ) || matches!(
                (t.name(), c.name()),
                (Some("specialNameStatement" | "fileMnemonicIs" | "callConvention"), Some("mnemonicName"))
            ) && !is_device();
            // [MF] SELF of ITERATOR-ID SELF is the word of that syntax (the example of 4.0 to 11.0 in
            // GUID-A1AEE158; drawn as an option by GUID-CCCCC604 of 12.0), not a name the program defines:
            // the grammar keeps it in iteratorName for the diagram.
            let self_word = t.is_node_named("iteratorIdParagraph") && c.is_node_named("iteratorName") && c.program_text().trim().eq_ignore_ascii_case("SELF");
            if defines && !self_word {
                found.push(c);
            } else if !defines && c.has_children() {
                todo.push(c);
            }
        }
    }
    found
}

/// The mnemonic names of SPECIAL-NAMES which are also the names of devices, as `PRINTER` in
/// `SYSOUT IS PRINTER`. They are names, and so cannot be reserved words: a mnemonic name is a
/// user-defined word, and reserved words are apart from user-defined words, in all the manuals:
/// Micro Focus (HRLHLHPDF205, HRLHLHCLANU005; lrpdf2 and lrclan of Net Express 3.0 to 4.0,
/// Server Express 2.0 and Object COBOL 4.1), Enterprise COBOL 6.4 and ILE COBOL 7.3 (COBOL
/// words, SPECIAL-NAMES), NetCOBOL 11.1 (1.2.2.3), ACUCOBOL-GT 8.1.3, RM/COBOL 12, HPE COBOL for
/// NonStop and the standard of 1985; cobc 3.2 refuses those of its reserved words, as
/// `COMMAND-LINE`, and takes the others. That `PRINTER` may stand where a mnemonic name can
/// (HRLHLHPDF205) is for using a function name of Micro Focus, not for defining one.
pub fn device_mnemonic_names(tree: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let mut found = Vec::new();
    let mut todo = vec![tree.clone()];
    while let Some(t) = todo.pop() {
        for c in t.children().into_iter().rev() {
            let is_device = c.children().iter().any(|d| d.is_node_named("cobolDevice"));
            let named = matches!(t.name(), Some("specialNameStatement" | "fileMnemonicIs" | "callConvention"));
            if named && c.name() == Some("mnemonicName") && is_device {
                found.push(c);
            } else if c.has_children() {
                todo.push(c);
            }
        }
    }
    found
}

/// A dialect or version in the marks of the grammars which is not in [`DIALECTS`], and
/// the rule which names it.
pub(crate) fn unknown_dialect(grammars: &Grammars) -> Option<(String, String)> {
    grammars.dialect_marks().find_map(|m| {
        let unknown = m.dialects.iter().find(|d| Term::new(d).is_none())?;
        Some((unknown.to_string(), m.rule.to_string()))
    })
}

/// A mark which names a product by the name which it had before (`was` of its release), with the one which it has now. A level
/// is a number in marks, as ever.
pub(crate) fn renamed_mark(mark: &str) -> Option<String> {
    let at = mark.find(['<', '>', '='])?;
    let version = mark[at..].trim_start_matches(['<', '>', '=']);
    let now = Dialect::renamed(&format!("{}:{version}", &mark[..at]))?;
    Some(format!("{}{}", &mark[..mark.len() - version.len()], now.split_once(':')?.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RIF-055: what comes back after RETURNING is decided for each dialect and each of its versions
    /// (design/returning-item-flow.md, "PASSES by dialect"): a new one has to be put here and into `ResultOfCall::of`.
    #[test]
    fn result_of_call_of_each_dialect() {
        use cobaltite_rules::ResultOfCall::{self, *};
        for d in DIALECTS.iter() {
            let expected = match d.name {
                "MF" => Storage,
                "RM" => Argument,
                "IBM" | "ILE" | "FUJITSU" | "HITACHI" | "ISO" => Back,
                "GC" | "ACU" | "TANDEM" => Unknown,
                name => panic!("{name}: not decided"),
            };
            assert_eq!(ResultOfCall::of(d.name), Some(expected), "{}", d.name);
            for version in d.versions {
                let name = format!("{}:{version}", d.name);
                let expected = if name == "ISO:1985" { Unknown } else { expected };
                assert_eq!(ResultOfCall::of(&name), Some(expected), "{name}");
            }
        }
        assert_eq!(ResultOfCall::of("NEW"), None);
        // By the dialect of the source: that which the rules stand in for, else that by which it is read, else that of the rules.
        let rules = |syntax: &str, read_as: Option<&str>, stands_in_for: Option<&str>| {
            let own = |s: &str| s.to_string();
            cobaltite_rules::Rules { syntax: Some(own(syntax)), read_as: read_as.map(own), stands_in_for: stands_in_for.map(own), ..Default::default() }.result_of_call()
        };
        assert_eq!([rules("MF", None, None), rules("MF", Some("ILE"), None), rules("MF", Some("ILE"), Some("ACU")), rules("ISO:1985", None, None)], [Storage, Back, Unknown, Unknown]);
    }

    /// The names of 11.0 ("What was new in 11.0", page 28 of the Cumulative Changes of 12.0) do
    /// what the old names do.
    #[test]
    fn names_of_visual_cobol_11() {
        let set = |text: &str| WordDirectives::NONE.set(text, None);
        assert_eq!(set("FLAG\"ROCKET\" FLAGAS\"S\""), set("FLAG\"MF\" FLAGAS\"S\""));
        assert_eq!(set("FLAG\"rocket\"").flag, Some("MF"));
        assert_eq!(set("FLAG\"VSC2\" DIALECT\"ANS85\" DIALECT\"ROCKET\""), set("FLAG\"VSC2\" DIALECT\"ANS85\" DIALECT\"MF\""));
        assert_eq!(set("NOLANGLEVEL"), set("NOMF"));
        assert!(!mf_comment("NOALTCOMMENT", true, None) && mf_comment("NOALTCOMMENT ALTCOMMENT", false, None));
        assert!(!mf_comment("DIALECT\"ANS85\"", true, None) && mf_comment("DIALECT\"ANS85\" DIALECT\"ROCKET\"", false, None));
    }

    /// DIALECT"MF" and "ROCKET" set only the directives of their list (HRCDRHCDIRB7, HRCDRHCDIR0X), so an earlier
    /// setting of the others stays: COPYSEARCH (GUID-FBE3DF53), TRUNCINC (HRCDRHCDIRCC), INC-FORMAT
    /// (GUID-EDF17D22), PANVALET-INCLUDES-IN-COMMENTS (GUID-5E14B067), PREPROCESS (HRCDRHCDIR56) and MF-OO
    /// (cyadir of Object COBOL 4.1). FOLDCOPYNAME, LIBRARIAN, PANVALET, TRUNCCOPY, FLAG, FLAGAS and FLAGSTD are in it
    /// as NO...
    #[test]
    fn dialect_mf_leaves_what_its_list_does_not_name_hrcdrhcdirb7() {
        let set = |text: &str| WordDirectives::NONE.set(text, None);
        for dialect in ["DIALECT\"MF\"", "DIALECT\"ROCKET\""] {
            for kept in [
                "COPYSEARCH\"RM\"",
                "COPYSEARCH\"RM-EXPANDED\"",
                "TRUNCINC\"13\"",
                "NOTRUNCINC",
                "INC-FORMAT\"MAINFRAME\"",
                "NOPANVALET-INCLUDES-IN-COMMENTS",
                "PREPROCESS\"window1\" COLOR ENDP",
                "PREPROCESS(PREXML) ENDP",
                "P(BASIS) ENDP",
                "MF-OO",
            ] {
                assert_ne!(set(kept), WordDirectives::NONE, "{kept}");
                let after = set(&format!("{kept} {dialect}"));
                assert_eq!(after, set(&format!("{dialect} {kept}")), "{kept} {dialect}");
                assert_ne!(after, set(dialect), "{kept} {dialect}");
            }
            for reset in [
                "FOLDCOPYNAME\"UPPER\"",
                "LIBRARIAN",
                "PANVALET",
                "TRUNCCOPY\"8\"",
                "OLDCOPY",
                "OSVS",
                "NOMF",
                "FLAG\"VSC2\"",
                "FLAGAS\"S\"",
                "FLAGSTD\"H\"",
            ] {
                assert_ne!(set(reset), WordDirectives::NONE, "{reset}");
                assert_eq!(set(&format!("{reset} {dialect}")), set(dialect), "{reset} {dialect}");
            }
        }
    }

    /// The whole of what DIALECT"MF" and DIALECT"ANS85" do to these directives, each set before to something else:
    /// every one which the list names is set, and no other changes. The lists are those of cyadir of Server
    /// Express 2.0 and 2.2 SP1 (level 11), rhcdirb7 and rhcdirb0 of Server Express 4.0 to 5.1 (12) and
    /// HRCDRHCDIRB7 and HRCDRHCDIRB0 of 2.1 to 11.0. Those of 12.0 (njl1742953110771, edh1742953110263) set the
    /// same.
    #[test]
    fn dialect_mf_and_ans85_set_their_whole_lists_hrcdrhcdirb7_hrcdrhcdirb0() {
        let before = r#"VSC2"3" COBOL370 ENTCOBOL MVS OS390 SAA"2" ISO2002 BS2000 XOPEN MS DG PREPROCESS"window1" COLOR ENDP
            PREPROCESS(PREXML) ENDP PREPROCESS(BASIS) ENDP LIBRARIAN PANVALET NOPANVALET-INCLUDES-IN-COMMENTS TRUNCINC"13"
            INC-FORMAT"MAINFRAME" MF-OO PROGID-COMMENT MF"7" FLAG"VSC2" FLAGAS"S" FLAGSTD"H" TRUNCCOPY"9" OLDCOPY COPYEXT"abc"
            COPYSEARCH"RM" COPYPATH"abc" FOLDCOPYNAME"LOWER" COMS85 ILGEN NOMF NOANS85"#;
        for ibm in ["OSVS", "DOSVS"] {
            for level in [Some("LEVEL-11"), Some("LEVEL-12"), Some("LEVEL-16"), Some("LEVEL-19"), Some("LEVEL-20"), Some("LEVEL-24"), None] {
                let old = WordDirectives::NONE.set(&format!("{before} {ibm}"), level);
                assert!(old.no_mf && old.no_ans85 && old.osvs != old.dosvs, "{old:?}");
                let cyadir = level == Some("LEVEL-11");
                let named = WordDirectives {
                    no_ans85: false,
                    dg: false,
                    ms: None,
                    xopen: false,
                    flag: None,
                    flag_as: None,
                    copy_names: None,
                    mf_level: None,
                    old_copy: false,
                    ..old
                };
                let extensions = WordDirectives::NONE.set("COPYEXT\"cbl,CPY,\"", level).copy_extensions;
                let mf = WordDirectives {
                    no_mf: false,
                    osvs: false,
                    dosvs: false,
                    vsc2: None,
                    cobol370: None,
                    saa: None,
                    coms85: false,
                    flag_std: None,
                    fold_copy_name: None,
                    entcobol: cyadir,
                    os390: cyadir,
                    progid_comment: cyadir,
                    // The list of level 11 does not name it.
                    old_copy: cyadir,
                    librarian: old.librarian.filter(|_| cyadir),
                    panvalet: old.panvalet.filter(|_| cyadir),
                    copy_extensions: if cyadir { old.copy_extensions } else { extensions },
                    ..named
                };
                for dialect in ["MF", "ROCKET"] {
                    assert_eq!(old.set(&format!("DIALECT\"{dialect}\""), level), mf, "{dialect} {level:?}");
                }
                let ans85 = WordDirectives {
                    bs2000: false,
                    entcobol: cyadir,
                    iso2002: cyadir,
                    progid_comment: false,
                    // COMS85 is in the list up to 4.0; from 5.0 on the earlier one stays.
                    coms85: true,
                    flag_std: Standard85::new("H C2 D2 S2 R O"),
                    fold_copy_name: Some(FoldCase::Upper),
                    librarian: None,
                    copy_extensions: extensions,
                    ..named
                };
                assert_eq!(old.set("DIALECT\"ANS85\"", level), ans85, "{level:?}");
                let without = old.set("NOCOMS85 DIALECT\"ANS85\"", level).coms85;
                assert_eq!(without, matches!(level, Some("LEVEL-11" | "LEVEL-12" | "LEVEL-16" | "LEVEL-19")), "{level:?}");
            }
        }
    }

    /// The whole of what the other dialects do to these directives, each set before to something else, by level: their pages
    /// (HRCDRHCDIRB1 to BC, GUID-890698BF for DOSVS) from level 12 on, the table of cyadir of Server Express 2.2 SP1 at 11,
    /// which has fewer. COMS85 ends with 4.0, level 19. Those of 12.0 set the same (gxw1742952236125, zrt1742953110620,
    /// fkk1742953110986, bnb1742953111142).
    #[test]
    fn other_dialects_set_their_whole_lists_hrcdrhcdirb1_to_bc() {
        let before = r#"SAA"1" MVS OS390 ENTCOBOL COBOL370"1" VSC2"1" ISO2002 BS2000 XOPEN MS DG LIBRARIAN PANVALET TRUNCINC"13" COPYSEARCH"RM"
            PROGID-COMMENT OLDCOPY MF"7" FLAG"MF" FLAGAS"E" FLAGSTD"H" COPYEXT"abc" FOLDCOPYNAME"LOWER""#;
        let extensions = |text: &str| WordDirectives::NONE.set(&format!("COPYEXT\"{text}\""), None).copy_extensions;
        let upper = Some(FoldCase::Upper);
        // What all of them do from level 12 on; IBM those of its mainframes, which have the same but for the words of each.
        let common = |old: WordDirectives| WordDirectives {
            no_mf: true,
            mf_level: None,
            entcobol: false,
            xopen: false,
            dg: false,
            ms: None,
            librarian: None,
            flag_std: None,
            progid_comment: false,
            fold_copy_name: upper,
            old_copy: false,
            ..old
        };
        let ibm = |old: WordDirectives| WordDirectives { flag_as: Some('S'), panvalet: None, copy_names: Some(8), copy_extensions: extensions("CPY,CBL"), os390: false, ..common(old) };
        // Those before COBOL/370 and the ones after it end the other systems and SAA too.
        let single = |old: WordDirectives| WordDirectives { cobol370: None, osvs: false, dosvs: false, vsc2: None, mvs: false, saa: None, ..ibm(old) };
        for level in [Some("LEVEL-12"), Some("LEVEL-14"), Some("LEVEL-16"), Some("LEVEL-19"), Some("LEVEL-20"), Some("LEVEL-24"), None] {
            let coms85 = matches!(level, Some("LEVEL-12" | "LEVEL-14" | "LEVEL-16" | "LEVEL-19"));
            for system in ["OSVS", "DOSVS"] {
                for (coms85_before, given) in [(false, "NOCOMS85"), (true, "COMS85")] {
                    let old = WordDirectives::NONE.set(&format!("{before} {system} NOANS85 {given}"), level);
                    let to = |dialect: &str| old.set(&format!("DIALECT\"{dialect}\""), level);
                    let on = coms85 || coms85_before;
                    let why = |dialect: &str| format!("{dialect} after {system} {given} at {level:?}");
                    let bs2000 = WordDirectives { no_ans85: true, bs2000: true, iso2002: true, coms85: false, flag: Some("BS2000"), flag_as: Some('S'), copy_names: None, copy_extensions: extensions("cbl,CPY,"), ..common(old) };
                    assert_eq!(to("BS2000"), bs2000, "{}", why("BS2000"));
                    assert_eq!(to("BS2000-OFFLOAD"), bs2000, "{}", why("BS2000-OFFLOAD"));
                    let iso = WordDirectives { bs2000: false, flag: Some("ISO2002"), flag_as: None, ..bs2000 };
                    assert_eq!(to("ISO2002"), iso, "{}", why("ISO2002"));
                    let osvs = WordDirectives { no_ans85: true, osvs: true, coms85: false, flag: Some("OSVS"), ..single(old) };
                    assert_eq!(to("OSVS"), osvs, "{}", why("OSVS"));
                    let dosvs = WordDirectives { no_ans85: true, dosvs: true, coms85: false, flag: Some("DOSVS"), ..single(old) };
                    assert_eq!(to("DOSVS"), dosvs, "{}", why("DOSVS"));
                    for (dialect, n) in [("VSC21", 1), ("VSC22", 2), ("VSC23", 3), ("VSC24", 4)] {
                        let vsc2 = WordDirectives { no_ans85: n < 3, coms85: n > 2 && on, vsc2: Some(n), flag: Some("VSC2"), ..single(old) };
                        assert_eq!(to(dialect), vsc2, "{}", why(dialect));
                    }
                    for (dialect, n) in [("COBOL370", 2), ("COBOL371", 1), ("COBOL372", 2)] {
                        let cobol370 = WordDirectives { no_ans85: false, coms85: on, cobol370: Some(n), osvs: false, dosvs: false, flag: Some("COBOL370"), ..ibm(old) };
                        assert_eq!(to(dialect), cobol370, "{}", why(dialect));
                    }
                    let entcobol = WordDirectives { no_ans85: false, coms85: on, entcobol: true, flag: Some("ENTCOBOL"), ..single(old) };
                    assert_eq!(to("ENTCOBOL"), entcobol, "{}", why("ENTCOBOL"));
                    let mvs = WordDirectives { no_ans85: false, coms85: on, mvs: true, flag: Some("MVS"), vsc2: old.vsc2, ..single(old) };
                    assert_eq!(to("MVS"), mvs, "{}", why("MVS"));
                    let os390 = WordDirectives { no_ans85: false, coms85: on, os390: true, flag: Some("OS390"), ..single(old) };
                    assert_eq!(to("OS390"), os390, "{}", why("OS390"));
                }
            }
        }
        // Level 11: the dialects of IBM name neither FLAGSTD, PROGID-COMMENT nor the words of each other.
        let old = WordDirectives::NONE.set(&format!("{before} NOANS85"), Some("LEVEL-11"));
        let to = |dialect: &str| old.set(&format!("DIALECT\"{dialect}\""), Some("LEVEL-11"));
        let ibm = WordDirectives { no_mf: true, mf_level: None, flag_as: None, copy_names: Some(8), copy_extensions: extensions("CPY,CBL"), fold_copy_name: upper, ..old };
        assert_eq!(to("OSVS"), WordDirectives { osvs: true, flag: Some("OSVS"), ..ibm });
        assert_eq!(to("DOSVS"), WordDirectives { dosvs: true, flag: Some("DOSVS"), ..ibm });
        assert_eq!(to("VSC22"), WordDirectives { vsc2: Some(2), coms85: true, flag: Some("VSC2"), ..ibm });
        assert_eq!(to("VSC23"), WordDirectives { vsc2: Some(3), no_ans85: false, coms85: true, flag: Some("VSC2"), ..ibm });
        assert_eq!(to("COBOL370"), WordDirectives { cobol370: Some(2), no_ans85: false, coms85: true, flag: Some("COBOL370"), ..ibm });
        let bs2000 = WordDirectives { flag_std: None, progid_comment: false, ..to("BS2000") };
        assert_eq!((to("BS2000"), bs2000.bs2000, bs2000.flag, bs2000.flag_as), (bs2000, true, Some("BS2000"), Some('S')));
        assert!(to("ISO2000").flag_std.is_none() && !to("ISO2000").bs2000);
        // DIALECT"RM" (GUID-FFB75D4D) and "ACU" (GUID-04C1CFF2) name of these only COPYSEARCH and COPYEXT, and none.
        let old = WordDirectives::NONE.set(&before.replace("COPYSEARCH\"RM\"", ""), None);
        assert_eq!(old.set("DIALECT\"RM\"", None), WordDirectives { copy_search: Some("RM"), copy_extensions: extensions(",cbl,CBL"), ..old });
        assert_eq!(old.set("DIALECT\"ACU\"", None), old);
    }

    /// SOURCEFORMAT and MFCOMMENT by the list of the version: the pages from level 12 on have SOURCEFORMAT"FIXED"
    /// (HRCDRHCDIRB7, BA), the table of cyadir for MF and the dialects of IBM not.
    #[test]
    fn dialect_sets_the_format_by_its_version_hrcdrhcdir2p() {
        for version in [Some("LEVEL-12"), Some("LEVEL-20"), None] {
            for dialect in ["MF", "ANS85", "OSVS"] {
                assert_eq!(source_format_by(&format!("DIALECT\"{dialect}\""), Some(SourceFormat::FREE), version), Some(SourceFormat::FIXED), "{dialect} {version:?}");
            }
        }
        for (dialect, format) in [("MF", SourceFormat::FREE), ("OSVS", SourceFormat::FREE), ("ANS85", SourceFormat::FIXED), ("BS2000", SourceFormat::FIXED)] {
            assert_eq!(source_format_by(&format!("DIALECT\"{dialect}\""), Some(SourceFormat::FREE), Some("LEVEL-11")), Some(format), "{dialect}");
            assert_eq!(mf_comment(&format!("DIALECT\"{dialect}\""), dialect != "MF", Some("LEVEL-11")), dialect == "MF", "{dialect}");
        }
    }

    /// Micro Focus without a version is the latest product, Visual COBOL and Enterprise Developer
    /// 12.0, at its default level, LANGLEVEL"24" (the page of LANGLEVEL of 12.0,
    /// ~E4ZeWhLTSvyOkPcN7EanA; HRCDRHCDIR4E of 11.0): the reserved words of its table up to 24, as
    /// the rules take `MF` alone for the last level. MFLEVEL from outside, with no version, chooses
    /// the words of that table up to its level, not the table of the product of that level
    /// (HRCDRHCDIR4E: the level "enables the reserved words" of that level).
    #[test]
    fn micro_focus_without_a_version_e4zewhltsvyokpcn7eana() {
        let mf = Dialect::from_name("MF").unwrap();
        assert_eq!(mf.version, Some("VC-12.0"));
        assert_eq!(mf.micro_focus_level(), Some(24));
        assert_eq!(Dialect::from_name("MF:LEVEL-24").unwrap().version, Some("VC-12.0"));
        // Words which the table of 11.0 and 12.0 reserves at 24, and JSON at 19.
        for word in ["IGNORING", "CONDITION-VALUE", "JSON", "MOVE"] {
            assert_eq!(mf.reserves(word), Some(true), "{word}");
        }
        assert_eq!(Dialect::from_name("MF:VC-10.0").unwrap().reserves("IGNORING"), Some(false));
        // The rules: no level of their own is the last, 24, as the reserved words.
        let rules = cobaltite_rules::Rules::of(cobaltite_rules::Dialect::MicroFocus);
        assert_eq!(rules.syntax.as_deref(), Some("MF"));
        assert_eq!(rules.level_of_micro_focus(), None);
        assert!(!rules.mf_has_communication() && !rules.with_syntax("MF:LEVEL-24").mf_has_communication());
        assert_eq!(rules.with_syntax("MF:VC-12.0").level_of_micro_focus(), mf.micro_focus_level());
        // MFLEVEL"10" without a version: the table of 12.0 up to 10, so no JSON (19) nor IGNORING
        // (24), and no FORMAT, which that table does not have, though Object COBOL 4.1, the
        // product of level 10, reserves it (MF7).
        let directives = Directives { outside: vec!["MFLEVEL\"10\"".into()], ..Default::default() };
        let ten = mf.with_outside(&directives).unwrap();
        assert_eq!(ten.version, Some("VC-12.0"));
        for (word, reserved) in [("JSON", false), ("IGNORING", false), ("FORMAT", false), ("MOVE", true)] {
            assert_eq!(ten.reserves(word), Some(reserved), "{word}");
        }
        assert_eq!(Dialect::from_name("MF:OC-4.1").unwrap().reserves("FORMAT"), Some(true));
    }

    /// The table of reserved words and the title of each version of Micro Focus (HRCDRHCDIR4E, HRLHLHARES01U005;
    /// docs/dialects/dialect-versions.md), written by hand, apart from `releases/MF.toml`, which has them.
    #[test]
    fn tables_and_titles_of_micro_focus_hrcdrhcdir4e() {
        let products = [
            ("COBOL-3.2", "3.2", "COBOL 3.2"),
            ("OC-4.1", "OC4.1", "Object COBOL 4.1"),
            ("NE-3.0", "NE3.0", "Net Express 3.0"),
            ("NE-3.1", "NE3.1", "Net Express 3.1"),
            ("SX-2.0", "NE3.1", "Server Express 2.0"),
            ("SX-2.2", "NE3.1", "Server Express 2.2"),
            ("NE-4.0", "NE4.0", "Net Express 4.0"),
            ("SX-4.0-SP1", "SX4.0SP1", "Server Express 4.0 SP1"),
            ("SX-4.0-SP2", "SX4.0SP2", "Server Express 4.0 SP2"),
            ("NE-5.0", "NE5.0", "Net Express 5.0"),
            ("SX-5.0", "NE5.0", "Server Express 5.0"),
            ("NE-5.1", "NE5.0", "Net Express 5.1"),
            ("VC-2.1", "2.1", "Enterprise Developer 2.1"),
            ("VC-2.2", "2.1", "Visual COBOL and Enterprise Developer 2.2"),
            ("VC-2.2-U1", "2.1", "Visual COBOL and Enterprise Developer 2.2 Update 1"),
            ("VC-2.2-U2", "2.3", "Visual COBOL and Enterprise Developer 2.2 Update 2"),
            ("VC-2.3", "2.3", "Visual COBOL and Enterprise Developer 2.3"),
            ("VC-2.3-U1", "3.0", "Visual COBOL and Enterprise Developer 2.3 Update 1"),
            ("VC-2.3-U2", "3.0", "Visual COBOL and Enterprise Developer 2.3 Update 2"),
            ("VC-3.0", "3.0", "Visual COBOL and Enterprise Developer 3.0"),
            ("VC-4.0", "3.0", "Visual COBOL and Enterprise Developer 4.0"),
            ("VC-5.0", "3.0", "Visual COBOL and Enterprise Developer 5.0"),
            ("VC-6.0", "6.0", "Visual COBOL and Enterprise Developer 6.0"),
            ("VC-7.0", "6.0", "Visual COBOL and Enterprise Developer 7.0"),
            ("VC-8.0", "8.0", "Visual COBOL and Enterprise Developer 8.0"),
            ("VC-9.0", "9.0", "Visual COBOL and Enterprise Developer 9.0"),
            ("VC-10.0", "10.0", "Visual COBOL and Enterprise Developer 10.0"),
            ("VC-11.0", "11.0", "Visual COBOL and Enterprise Developer 11.0"),
            ("VC-12.0", "11.0", "Visual COBOL and Enterprise Developer 12.0"),
        ];
        let is_product = |v: &str| products.iter().any(|(p, ..)| *p == v);
        for (version, table, title) in products {
            let d = Dialect::from_name(&format!("MF:{version}")).unwrap();
            assert_eq!((d.version, d.micro_focus_version()), (Some(version), (table, Some(title))), "{version}");
            assert!(micro_focus_table(table).lines().any(|l| l.starts_with("MOVE ")), "{table}");
            let level = d.micro_focus_level().unwrap();
            assert_eq!(d.full_title(), format!("Micro Focus {title} (MFLEVEL {level})"));
        }
        for d in Dialect::from_name("MF").unwrap().all_versions().filter(|d| !is_product(d.version.unwrap())) {
            let level = d.micro_focus_level().unwrap();
            let table = if level < 10 { "MPE5.0" } else { "NX6.0WP2" };
            assert_eq!(d.micro_focus_version(), (table, None), "{level}");
            assert_eq!(d.full_title(), format!("Micro Focus MFLEVEL {level}"));
        }
        // A level which has products is the latest of them; a name in any case; no others.
        for (name, full) in [("MF:LEVEL-18", "MF:VC-2.3-U2"), ("MF:LEVEL-12", "MF:NE-5.1"), ("mf:sx-4.0-sp2", "MF:SX-4.0-SP2"), ("MF:LEVEL-13", "MF:LEVEL-13"), ("IBM", "IBM:6.4"), ("iso:2002", "ISO:2002")] {
            assert_eq!(Dialect::from_name(name).map(|d| d.full_name()).as_deref(), Some(full), "{name}");
        }
        for name in ["MF:2.4", "MF:25", "MF:0", "MF:", "GC:3.2", "IBM:7"] {
            assert!(Dialect::from_name(name).is_none(), "{name}");
        }
    }

    /// The dialects whose columns are bytes of the encoding of the source: Micro Focus (HRCDRHCDIRCH,
    /// HRLHLHINTR01U999), IBM (SC27-8713-03, p. 809), GnuCOBOL (cobc 3.2, measured) and any with
    /// Pro*COBOL (the user's decision of 2026-12-22). The others keep the columns of Koopa, as their
    /// manuals were not found to say (docs/evidence/micro-focus.md, euc-halfwidth-kana-columns).
    #[test]
    fn columns_count_bytes_by_dialect() {
        let counts = |name: &str| Dialect::from_name(name).unwrap().counts_bytes();
        assert!(counts("MF") && counts("IBM") && counts("GC"));
        for name in ["ILE", "ACU", "RM", "FUJITSU", "HITACHI", "TANDEM", "ISO"] {
            assert!(!counts(name), "{name}");
            assert!(Dialect::from_name(name).unwrap().with_pro_cobol(Some(crate::pro_cobol::LATEST)).unwrap().counts_bytes(), "{name} with Pro*COBOL");
        }
    }
}
