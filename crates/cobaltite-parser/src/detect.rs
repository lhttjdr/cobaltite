//! Finds out for which compiler sources were written.
//!
//! There are three kinds of evidence, which do not get weights:
//!
//! 1. What excludes dialects: syntax which they do not have, as the marks of the
//!    grammar tell, and names which they reserve. The latter count less, as the words
//!    differ between versions, and can be changed with options.
//! 2. What only one of them has: such syntax, some directives, and the files of
//!    projects for its tools.
//! 3. Hints: what is usual with a compiler, but also possible with others, such as
//!    what a comment tells. They never decide more than what is probable.
//!
//! That nothing excludes a dialect only means that we know of nothing.

use std::collections::{BTreeMap, BTreeSet};

use cobaltite_core::data::{Data, Tag, TokenRef};
use cobaltite_grammars::dialects::{declared, defined_names, Dialect, Words, DIALECTS};

use crate::ParseResults;

/// Of these we do not know the functions, nor the words they reserve, so that it tells
/// little if they are not excluded.
pub const LITTLE_KNOWN: &[&str] = &["ACU"];

/// Something in the sources which tells dialects apart.
#[derive(Debug, Clone)]
pub struct Evidence {
    /// What it is, such as "SCREEN (screen section)".
    pub what: String,
    /// The first place, and how many there are.
    pub file: String,
    pub line: i32,
    pub count: usize,
    /// Which dialects can have it, or, for a hint, with which it is usual. A version
    /// has its [`Dialect::full_name`].
    pub dialects: BTreeSet<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Something in the sources is only for this one.
    Certain(&'static str),
    /// The others are excluded, or hints tell it.
    Probable(&'static str),
    /// One of [`Report::candidates`].
    Open,
    /// Nothing tells any compiler apart.
    Common,
    /// Nothing could be read.
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub verdict: Verdict,
    /// The dialects which are left, each with those of its versions which are.
    pub candidates: Vec<(Dialect, Vec<&'static str>)>,
    /// The first version of the standard which has all of the syntax.
    pub standard: Option<Dialect>,
    /// What excludes dialects, the most frequent first.
    pub excluding: Vec<Evidence>,
    /// What only one has.
    pub exclusive: Vec<Evidence>,
    pub hints: Vec<Evidence>,
    /// Files which none of the candidates accepts, by what we know.
    pub misfits: Vec<String>,
    /// Files which could not be parsed. Only their directives and hints count.
    pub failed: Vec<String>,
    /// Copybooks which cannot be read alone ([`ParseResults::is_only_part`]), which is no fault. As of those which could not be
    /// parsed, only their directives and hints count.
    pub parts: Vec<String>,
    pub files: usize,
}

/// Dialects and versions, as the bits of [`Detector::all`].
type Set = u128;

#[derive(Default)]
struct Found {
    /// By what it is.
    items: BTreeMap<String, (Set, Evidence)>,
}

impl Found {
    fn add(&mut self, what: String, set: Set, file: &str, line: i32) {
        let (_, e) = self.items.entry(what).or_insert_with_key(|what| {
            let dialects = BTreeSet::new();
            (set, Evidence { what: what.clone(), file: file.into(), line, count: 0, dialects })
        });
        e.count += 1;
    }

    /// With what was found in files after these.
    fn merge(&mut self, later: Found) {
        for (what, (set, e)) in later.items {
            match self.items.get_mut(&what) {
                Some((_, known)) => known.count += e.count,
                None => {
                    self.items.insert(what, (set, e));
                }
            }
        }
    }

    /// Those which all of it is for.
    fn common(&self) -> Set {
        self.items.values().fold(Set::MAX, |s, (of, _)| s & of)
    }

    fn list(self, all: &[Dialect]) -> Vec<Evidence> {
        let full = |(s, e): (Set, Evidence)| {
            let names = all.iter().enumerate().filter(|(i, _)| s >> i & 1 == 1).map(|(_, d)| d.full_name());
            Evidence { dialects: names.collect(), ..e }
        };
        let mut list: Vec<Evidence> = self.items.into_values().map(full).collect();
        list.sort_by_key(|e| std::cmp::Reverse(e.count));
        list
    }
}

/// What in a comment points to a compiler: the text, the dialect, and how it is told.
const COMMENTS: &[(&str, &str, &str)] = &[
    ("GNUCOBOL", "GC", "GnuCOBOL"),
    ("GNU COBOL", "GC", "GnuCOBOL"),
    ("OPENCOBOL", "GC", "OpenCOBOL"),
    ("OPEN COBOL", "GC", "OpenCOBOL"),
    ("COBC", "GC", "cobc"),
    ("MICRO FOCUS", "MF", "Micro Focus"),
    ("MICROFOCUS", "MF", "Micro Focus"),
    ("NET EXPRESS", "MF", "Net Express"),
    ("VISUAL COBOL", "MF", "Visual COBOL"),
    ("ENTERPRISE COBOL", "IBM", "Enterprise COBOL"),
    ("COBOL FOR MVS", "IBM", "COBOL for MVS"),
    ("ILE COBOL", "ILE", "ILE COBOL"),
    ("NETCOBOL", "FUJITSU", "NetCOBOL"),
    ("COBOL2002", "HITACHI", "COBOL2002"),
    ("ACUCOBOL", "ACU", "ACUCOBOL"),
    ("RM/COBOL", "RM", "RM/COBOL"),
];

/// How the names of called programs start, with which dialects that is usual, and how
/// it is told.
const CALLS: &[(&str, &[&str], &str)] = &[
    ("CBL_GC_", &["GC"], "CALL of a routine of GnuCOBOL"),
    ("CBL_OC_", &["GC"], "CALL of a routine of GnuCOBOL"),
    // Those which GnuCOBOL has as well are in OF_GNUCOBOL.
    ("CBL_", &["MF"], "CALL of a routine CBL_... which GnuCOBOL does not have"),
    ("X\"", &["MF"], "CALL of a routine X\"..\" which GnuCOBOL does not have"),
    ("C$", &["ACU", "RM"], "CALL of a routine C$... which GnuCOBOL does not have"),
    ("W$", &["ACU"], "CALL of a routine W$..."),
    ("QCMDEXC", &["ILE"], "CALL of a program of IBM i"),
    ("QUS", &["ILE"], "CALL of a program of IBM i"),
    ("CBLTDLI", &["IBM"], "CALL of IMS"),
    ("AIBTDLI", &["IBM"], "CALL of IMS"),
    ("CEE3", &["IBM"], "CALL of Language Environment"),
    ("CEEDA", &["IBM"], "CALL of Language Environment"),
    ("CEEGMT", &["IBM"], "CALL of Language Environment"),
    ("CEELO", &["IBM"], "CALL of Language Environment"),
    ("CEETEST", &["IBM"], "CALL of Language Environment"),
    ("DSNTIAR", &["IBM"], "CALL of Db2 for z/OS"),
];

/// Routines of others which GnuCOBOL 3.2 has as well, as `cobc --list-system` tells.
const OF_GNUCOBOL: &[&str] = &[
    "CBL_AND", "CBL_ALARM_SOUND", "CBL_BELL_SOUND", "CBL_CHANGE_DIR", "CBL_CHECK_FILE_EXIST", "CBL_CLOSE_FILE",
    "CBL_COPY_FILE", "CBL_CREATE_DIR", "CBL_CREATE_FILE", "CBL_DELETE_DIR", "CBL_DELETE_FILE", "CBL_EQ",
    "CBL_ERROR_PROC", "CBL_EXIT_PROC", "CBL_RUNTIME_ERROR", "CBL_FLUSH_FILE", "CBL_GET_CSR_POS",
    "CBL_GET_CURRENT_DIR", "CBL_GET_SCR_SIZE", "CBL_IMP", "CBL_NIMP", "CBL_NOR", "CBL_NOT", "CBL_OPEN_FILE", "CBL_OR",
    "CBL_READ_FILE", "CBL_READ_KBD_CHAR", "CBL_RENAME_FILE", "CBL_SET_CSR_POS", "CBL_TOLOWER", "CBL_TOUPPER",
    "CBL_WRITE_FILE", "CBL_XOR", "C$CALLEDBY", "C$CHDIR", "C$COPY", "C$DELETE", "C$FILEINFO", "C$GETPID", "C$JUSTIFY",
    "C$MAKEDIR", "C$NARG", "C$PARAMSIZE", "C$PRINTABLE", "C$SLEEP", "C$TOLOWER", "C$TOUPPER", "X\"91", "X\"E4",
    "X\"E5", "X\"F4", "X\"F5",
];

/// Commands and programs which compile COBOL, in scripts. Whose they are is from the
/// manuals; a script can also be for another program than the one at hand.
const COMMANDS: &[(&str, &str)] = &[
    ("COBC", "GC"),
    ("IGYCRCTL", "IBM"),
    ("IGYWC", "IBM"),
    ("IGYWCL", "IBM"),
    ("IGYWCLG", "IBM"),
    ("CRTBNDCBL", "ILE"),
    ("CRTCBLMOD", "ILE"),
    ("CCBL", "ACU"),
    ("CCBL32", "ACU"),
    ("RMCOBOL", "RM"),
    ("NMCOBOL", "TANDEM"),
    ("ECOBOL", "TANDEM"),
    ("XCOBOL", "TANDEM"),
];

/// Whether a file which is no COBOL can tell something to [`Detector::add_other`].
pub fn tells_compiler(name: &str) -> bool {
    let name = name.to_lowercase();
    let extension = name.rsplit_once('.').map_or("", |(_, e)| e);
    is_project(&name) || name.starts_with("makefile") || matches!(extension, "mk" | "mak" | "sh" | "bat" | "cmd" | "jcl" | "clle")
}

/// Of Visual Studio, and of Eclipse.
fn is_project(name: &str) -> bool {
    let name = name.to_lowercase();
    name.ends_with(".cblproj") || name.ends_with(".cobolproj") || name == ".project"
}

/// Directives which only Enterprise COBOL has, under `iso/instruction`.
const OF_IBM: &[&str] = &["callInterface", "dataAddressing", "inline", "javaCallable", "javaShareable"];

/// One which was parsed, and who accepts its syntax and its names.
struct File {
    name: String,
    syntax: Set,
    names: Set,
}

/// Puts together what the files of a program, or of a folder, tell.
pub struct Detector {
    all: Vec<Dialect>,
    excluding: Found,
    exclusive: Found,
    hints: Found,
    files: Vec<File>,
    failed: Vec<String>,
    parts: Vec<String>,
}

impl Default for Detector {
    fn default() -> Self {
        let all: Vec<Dialect> = DIALECTS.iter().flat_map(|d| d.all_versions()).collect();
        assert!(all.len() <= Set::BITS as usize);
        let found = Found::default;
        Detector { all, excluding: found(), exclusive: found(), hints: found(), files: Vec::new(), failed: Vec::new(), parts: Vec::new() }
    }
}

impl Detector {
    /// The results have to be with trees and tokens, and without a dialect.
    pub fn add(&mut self, file: &str, r: &ParseResults) {
        self.directives(file, r);
        self.hints(file, r);
        if !r.valid {
            self.failed.push(file.into());
            return;
        }
        let names = names(r);
        // Some syntax starts with words which are names here, and then was not meant: an
        // item called DECIMAL is no unnamed one with that usage.
        let source: Vec<Data> = r.tokens.iter().flatten().cloned().map(Data::Token).collect();
        let words: BTreeSet<String> = names.keys().cloned().chain(declared(&source)).collect();
        let mut syntax = self.by_syntax(file, r, &words);
        let is_free = |t: &&TokenRef| t.has_tag(Tag::FREE) && t.has_tag(Tag::WORD);
        if let Some(t) = r.tokens.iter().flatten().find(is_free) {
            // Enterprise COBOL only has fixed format, as had the standard until 2002.
            let who = self.set(|d| !matches!(d.name, "IBM" | "TANDEM") && d.full_name() != "ISO:1985");
            self.excluding.add("free format".into(), who, file, t.start().linenumber);
            syntax &= who;
        }
        let names = self.by_names(file, &names);
        self.files.push(File { name: file.into(), syntax, names });
    }

    /// Adds a copybook which cannot be read alone.
    pub fn add_part(&mut self, file: &str, r: &ParseResults) {
        self.directives(file, r);
        self.hints(file, r);
        self.parts.push(file.into());
    }

    /// Adds what another one found in files which come after those of this one. So files
    /// can be read by several threads, each into its own.
    pub fn merge(&mut self, later: Detector) {
        self.excluding.merge(later.excluding);
        self.exclusive.merge(later.exclusive);
        self.hints.merge(later.hints);
        self.files.extend(later.files);
        self.failed.extend(later.failed);
        self.parts.extend(later.parts);
    }

    /// Files of projects, and scripts: those for which [`tells_compiler`] holds.
    pub fn add_other(&mut self, file: &str, text: &str) {
        let name = file.rsplit(['/', '\\']).next().unwrap_or(file);
        for (line, text) in (1..).zip(text.lines()) {
            let text = text.to_uppercase();
            if is_project(name) {
                if text.contains("MICROFOCUS") {
                    self.exclusive.add("project of Micro Focus".into(), self.named(&["MF"]), file, line);
                    return;
                }
                continue;
            }
            let words = text.split(|c: char| !c.is_alphanumeric() && c != '_' && c != '-');
            for (command, who) in words.filter_map(|w| COMMANDS.iter().find(|(c, _)| *c == w)) {
                self.hints.add(format!("{command} in a script"), self.named(&[who]), file, line);
            }
        }
    }

    fn set(&self, test: impl Fn(&Dialect) -> bool) -> Set {
        self.all.iter().enumerate().filter(|(_, d)| test(d)).fold(0, |s, (i, _)| s | 1 << i)
    }

    fn named(&self, names: &[&str]) -> Set {
        self.set(|d| names.contains(&d.name))
    }

    /// Those with any version in the set.
    fn names_in(&self, s: Set) -> Vec<&'static str> {
        DIALECTS.iter().map(|d| d.name).filter(|n| s & self.named(&[n]) != 0).collect()
    }

    fn by_syntax(&mut self, file: &str, r: &ParseResults, names: &BTreeSet<String>) -> Set {
        let words = r.tree.as_ref().map(Words::new).unwrap_or_default();
        let mut fits = Set::MAX;
        for u in &r.dialect_uses {
            let word = words.starting_with(&u.first);
            let text = word.text().to_uppercase();
            // What is missing is a mistake which some compilers forgive, and not known of all.
            let is_mistake = u.mark.rule.starts_with("missingPeriod") || matches!(&text[..], "ELSE" | "END-IF");
            if names.contains(&text) || is_mistake {
                continue;
            }
            let line = word.start().linenumber;
            // Micro Focus may compile it with a directive which is not in the source.
            let who = self.set(|d| d.may_allow(&u.mark));
            // As one which only FLAG takes away: it tells nothing of the dialect.
            if who == self.set(|_| true) {
                continue;
            }
            let what = format!("{text} ({})", rule_in_words(&u.mark.rule));
            if matches!(self.names_in(who)[..], [one] if one != "ISO") {
                self.exclusive.add(what.clone(), who, file, line);
            }
            self.excluding.add(what, who, file, line);
            fits &= who;
        }
        fits
    }

    fn by_names(&mut self, file: &str, names: &BTreeMap<String, i32>) -> Set {
        let everybody = self.set(|_| true);
        let mut fits = Set::MAX;
        for (name, line) in names {
            let who = self.set(|d| d.reserves(name) != Some(true));
            if who != everybody {
                self.excluding.add(format!("{name} (as a name)"), who, file, *line);
                fits &= who;
            }
        }
        fits
    }

    fn directives(&mut self, file: &str, r: &ParseResults) {
        for (_, tree) in &r.token_trees {
            let itself = tree.is_node_named("directive").then(|| tree.clone());
            let Some(d) = itself.or_else(|| tree.child_named("directive")) else { continue };
            let line = tree.line();
            // A name can look like this directive, but is not followed by options then.
            let option = d.descendant(&["ibm", "process", "optionsList", "option"]);
            let instruction = d.descendant(&["iso", "instruction"]);
            if option.is_some_and(|o| !o.has_child("unknown")) {
                // cobc warns that it does not know this.
                self.exclusive.add("CBL or PROCESS with options".into(), self.named(&["IBM"]), file, line);
            } else if instruction.is_some_and(|i| OF_IBM.iter().any(|n| i.has_child(n))) {
                self.exclusive.add("directive of Enterprise COBOL".into(), self.named(&["IBM"]), file, line);
            } else if d.has_child("fujitsu") {
                self.exclusive.add("@OPTIONS".into(), self.named(&["FUJITSU"]), file, line);
            } else if d.has_child("nonstop") {
                self.exclusive.add("directive with ?".into(), self.named(&["TANDEM"]), file, line);
            } else if d.descendant(&["mf", "set"]).is_some() {
                // cobc accepts it without a word.
                self.hints.add("$SET".into(), self.named(&["MF"]), file, line);
            } else if d.descendant(&["ibm", "control"]).is_some() {
                self.hints.add("*CBL or *CONTROL".into(), self.named(&["IBM"]), file, line);
            }
        }
    }

    fn hints(&mut self, file: &str, r: &ParseResults) {
        let tokens = r.tokens.as_deref().unwrap_or_default();
        for t in tokens.iter().filter(|t| t.has_tag(Tag::COMMENT)) {
            let text = t.text().to_uppercase();
            if let Some((_, name, what)) = COMMENTS.iter().find(|(word, _, _)| text.contains(word)) {
                self.hints.add(format!("a comment with \"{what}\""), self.named(&[name]), file, t.start().linenumber);
            }
        }
        let pieces = pieces(tokens);
        for (i, (word, line)) in pieces.iter().enumerate() {
            let next = |n: usize| pieces.get(i + n).map_or("", |p| p.0.as_str());
            let hint: Option<(String, &[&str])> = match (word.as_str(), next(1)) {
                ("CALL", "X") => called(&format!("X{}", next(2))).map(|(what, who)| (what.into(), who)),
                ("CALL", program) => called(program).map(|(what, who)| (what.into(), who)),
                // ACUCOBOL-GT has windows as objects.
                ("DISPLAY", "FLOATING" | "INITIAL" | "STANDARD" | "INDEPENDENT" | "TOOL-BAR")
                    if matches!(next(2), "WINDOW" | "GRAPHICAL") =>
                {
                    Some(("DISPLAY of a window".into(), &["ACU"]))
                }
                ("ENTER", "TAL") => Some(("ENTER TAL".into(), &["TANDEM"])),
                // What Visual COBOL puts into a new program: its namespace and its name.
                ("PROGRAM-ID", ".") if next(3) == "AS" && is_qualified(next(4), next(2)) => {
                    Some(("AS with a namespace in PROGRAM-ID".into(), &["MF"]))
                }
                // Others have this too, but most programs with it are for this one.
                ("EXEC", product @ ("CICS" | "DLI")) => Some((format!("EXEC {product}"), &["IBM"])),
                ("SOURCE-COMPUTER" | "OBJECT-COMPUTER", ".") => {
                    computer(next(2)).map(|who| (format!("{word}. {}", next(2)), who))
                }
                ("ASSIGN", to) => {
                    let name = if to == "TO" { next(2) } else { to };
                    let of_ile = ["WORKSTATION-", "DATABASE-", "FORMATFILE-"].iter().any(|d| name.starts_with(d));
                    if of_ile {
                        self.hints.add("ASSIGN to a device of IBM i".into(), self.named(&["ILE"]), file, *line);
                    }
                    let has_class = ["UT-", "DA-", "AS-"].iter().any(|class| name.starts_with(class));
                    has_class.then(|| ("ASSIGN with a device class".into(), &["IBM"][..]))
                }
                _ => None,
            };
            if let Some((what, names)) = hint {
                self.hints.add(what, self.named(names), file, *line);
            }
        }
    }

    /// Of these, those which the most files are for: marks can be wrong, and folders
    /// mixed. If none is for any file, those with the fewest objections.
    fn most(&self, of: Set, accepted: impl Fn(&File) -> Set) -> Set {
        let count = |i: usize| self.files.iter().filter(|f| accepted(f) >> i & 1 == 1).count();
        let against = |i: usize| self.excluding.items.values().filter(|(s, _)| s >> i & 1 == 0).count();
        let ranks = (0..self.all.len()).filter(|i| of >> i & 1 == 1).map(|i| (i, count(i)));
        let ranks: Vec<(usize, usize)> = ranks.collect();
        let most = ranks.iter().map(|(_, n)| *n).max().unwrap_or(0);
        let least = ranks.iter().map(|(i, _)| against(*i)).min().unwrap_or(0);
        let is_one = |(i, n): &&(usize, usize)| *n == most && (most > 0 || self.files.is_empty() || against(*i) == least);
        ranks.iter().filter(is_one).fold(0, |s, (i, _)| s | 1 << i)
    }

    pub fn report(self) -> Report {
        let compilers = self.set(|d| d.name != "ISO");
        let by_syntax = self.most(compilers, |f| f.syntax);
        let by_names = self.most(by_syntax, |f| f.syntax & f.names);
        let well_known = |s: Set| {
            let mut names = self.names_in(s);
            names.retain(|n| !LITTLE_KNOWN.contains(n));
            names
        };
        // Whoever is left only as we do not know the words it reserves does not count.
        let has_words = |n: &str| DIALECTS.iter().any(|d| d.name == n && d.reserves("MOVE").is_some());
        let refined = if well_known(by_names).iter().any(|n| has_words(n)) { by_names } else { by_syntax };

        let all_of = |found: &Found| if found.items.is_empty() { Vec::new() } else { self.names_in(found.common()) };
        let exclusive = all_of(&self.exclusive);
        let possible = self.names_in(by_syntax);
        let mut hinted = all_of(&self.hints);
        hinted.retain(|n| possible.contains(n));
        let nothing = self.exclusive.items.is_empty() && self.hints.items.is_empty();
        let (syntax, names) = (well_known(by_syntax), well_known(refined));
        // Hints against it count more than words.
        let agrees = |one: &str| self.hints.items.is_empty() || all_of(&self.hints).contains(&one);
        let verdict = match (&exclusive[..], &syntax[..], &hinted[..], &names[..]) {
            _ if self.files.is_empty() && nothing => Verdict::Unknown,
            ([one], ..) if possible.contains(one) => Verdict::Certain(one),
            ([one], ..) | (_, [one], ..) | (_, _, [one], _) => Verdict::Probable(one),
            (.., [one]) if agrees(one) => Verdict::Probable(one),
            _ if nothing && self.names_in(refined).len() + 1 == DIALECTS.len() => Verdict::Common,
            _ => Verdict::Open,
        };
        let shown = match verdict {
            // Hints which agree leave fewer.
            Verdict::Open if refined & self.named(&hinted) != 0 => refined & self.named(&hinted),
            Verdict::Certain(d) | Verdict::Probable(d) if refined & self.named(&[d]) == 0 => by_syntax,
            Verdict::Open if names.len() == 1 => by_syntax,
            _ => refined,
        };
        let fits = |f: &File| f.syntax & f.names;
        let misfits = self.files.iter().filter(|f| fits(f) & shown == 0).map(|f| f.name.clone()).collect();
        let versions = |d: &Dialect| {
            let own = self.all.iter().enumerate().filter(|(i, a)| a.name == d.name && shown >> i & 1 == 1);
            own.filter_map(|(_, a)| a.version).collect::<Vec<_>>()
        };
        let shown_names = self.names_in(shown);
        let candidates = DIALECTS.iter().filter(|d| shown_names.contains(&d.name)).map(|d| (*d, versions(d))).collect();
        let has_all = |i: &usize| compilers >> i & 1 == 0 && self.files.iter().all(|f| fits(f) >> i & 1 == 1);
        let standard = (0..self.all.len()).find(has_all).filter(|_| !self.files.is_empty()).map(|i| self.all[i]);
        Report {
            verdict,
            candidates,
            standard,
            misfits,
            files: self.files.len() + self.failed.len() + self.parts.len(),
            excluding: self.excluding.list(&self.all),
            exclusive: self.exclusive.list(&self.all),
            hints: self.hints.list(&self.all),
            failed: self.failed,
            parts: self.parts,
        }
    }
}

/// The names which the source defines, in upper case, with a line of each. Not those of
/// programs: GnuCOBOL takes any word for these, and quotes do elsewhere.
fn names(r: &ParseResults) -> BTreeMap<String, i32> {
    let mut names = BTreeMap::new();
    for n in r.tree.iter().flat_map(defined_names).filter(|n| n.name() != Some("programName")) {
        let name = n.program_text().trim().to_uppercase();
        if !name.is_empty() && name != "FILLER" {
            names.entry(name).or_insert_with(|| n.line());
        }
    }
    names
}

/// Program text as words and other tokens, in upper case, with their lines. Words with
/// digits are several tokens.
fn pieces(tokens: &[TokenRef]) -> Vec<(String, i32)> {
    let mut out: Vec<(String, i32)> = Vec::new();
    let mut goes_on = false;
    for t in tokens {
        if !t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.has_tag(Tag::COMMENT) || t.text().trim().is_empty() {
            goes_on = false;
            continue;
        }
        let is_word = t.text().chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'));
        match out.last_mut() {
            Some(last) if goes_on && is_word => last.0.push_str(&t.text().to_uppercase()),
            _ => out.push((t.text().to_uppercase(), t.start().linenumber)),
        }
        goes_on = is_word;
    }
    out
}

/// With which dialects a routine is usual, and how that is told. The name is a literal.
fn called(program: &str) -> Option<(&'static str, &'static [&'static str])> {
    let is_hexadecimal = program.starts_with("X\"") || program.starts_with("X'");
    if !is_hexadecimal && !program.starts_with(['"', '\'']) {
        return None;
    }
    let name = match is_hexadecimal {
        true => program.replace('\'', "\""),
        false => program.to_string(),
    };
    let name = name.trim_matches(['"', '\'']).trim_end();
    if OF_GNUCOBOL.contains(&name) {
        let who: &[&str] = if name.starts_with("C$") { &["ACU", "RM", "GC"] } else { &["MF", "GC"] };
        return Some(("CALL of a routine which GnuCOBOL has as well", who));
    }
    CALLS.iter().find(|(start, _, _)| name.starts_with(start)).map(|(_, who, what)| (*what, *who))
}

/// `"Program1.Program1"` for `Program1`.
fn is_qualified(literal: &str, name: &str) -> bool {
    let parts = literal.trim_matches(['"', '\'']).rsplit_once('.');
    literal.starts_with(['"', '\'']) && parts.is_some_and(|(_, last)| last == name)
}

/// Which compilers are for a computer with such a name.
fn computer(name: &str) -> Option<&'static [&'static str]> {
    for (start, who) in [("TANDEM", &["TANDEM"]), ("NONSTOP", &["TANDEM"]), ("FACOM", &["FUJITSU"]), ("HITAC", &["HITACHI"])] {
        if name.starts_with(start) {
            return Some(who);
        }
    }
    let model = name.strip_prefix("IBM-")?;
    match model {
        _ if model.starts_with("AS400") || model.starts_with("ISERIES") => Some(&["ILE"]),
        // Such as IBM-370 and IBM-Z15, but not IBM-PC.
        _ if model.starts_with(['3', '4', '9', 'Z']) => Some(&["IBM"]),
        _ => None,
    }
}

/// `execCICSStatement` is "exec cics statement".
fn rule_in_words(rule: &str) -> String {
    let chars: Vec<char> = rule.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        let is_lower = |at: Option<usize>| at.and_then(|at| chars.get(at)).is_some_and(|c| c.is_lowercase());
        if c.is_uppercase() && i > 0 && (is_lower(i.checked_sub(1)) || is_lower(Some(i + 1))) {
            out.push(' ');
        }
        out.extend(if c == '_' { ' ' } else { c }.to_lowercase());
    }
    out
}
