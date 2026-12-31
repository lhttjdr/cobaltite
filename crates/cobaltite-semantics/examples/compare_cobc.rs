//! Compares what cobaltite takes for valid, in strict mode, with GnuCOBOL's `cobc`.
//!
//!     cargo run --release -p cobaltite-semantics --example compare_cobc -- \
//!         [--cobc <path>] [--dialect <name>]... [--names] [<file>...]
//!
//! With `--names` it lists instead what our check with the rules of GnuCOBOL says
//! about the names and data of those programs which cobc compiles, with the options
//! which they have in the test suite: `-std=ibm`, `-std=mf`, `-fintrinsics`, `-freserved`,
//! `-fnot-reserved`, `-freserved-words`, `-fregister` and `-fhp-octal-literals` are taken as rules.
//!
//! The files are lists of constructs like those in `tests/understood/` (the
//! default), `.at` files of GnuCOBOL's own test suite, or COBOL sources in fixed
//! format. Without `--cobc`, `cobc` has to be on the path.
//!
//! Mind that `cobc -std=ibm-strict` is not IBM's compiler, so a difference is
//! something to look up in the manual and not necessarily an error. Constructs
//! use names which they do not define; what cobc says about names is ignored.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use cobaltite_grammars::dialects::Word;
use cobaltite_parser::{CobolParser, Dialect, ParserConfig, SourceFormat};
use cobaltite_semantics::{analyze, not_understood, Options};

#[path = "../tests/understood/source.rs"]
mod source;

/// Our dialects, and the nearest configuration of cobc. It has none for
/// Fujitsu, Hitachi, ILE or NonStop.
const CONFIGURATIONS: &[(&str, &str)] = &[
    ("GC", "default"),
    ("IBM", "ibm-strict"),
    ("MF", "mf-strict"),
    ("ACU", "acu-strict"),
    ("RM", "rm-strict"),
    ("ISO:1985", "cobol85"),
    ("ISO:2002", "cobol2002"),
    ("ISO:2014", "cobol2014"),
];

struct Case {
    /// Where it is from.
    origin: String,
    /// What to show of it.
    title: String,
    source: String,
    free: bool,
    /// What the test suite gives to cobc with it.
    options: Vec<String>,
    /// Further files, i.e. copybooks.
    files: Vec<(String, String)>,
}

fn cases_of_list(name: &str, text: &str) -> Vec<Case> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|(i, l)| Case {
            origin: format!("{name}:{}", i + 1),
            title: l.to_string(),
            source: source::source_for(l),
            free: true,
            options: Vec::new(),
            files: Vec::new(),
        })
        .collect()
}

/// The argument in brackets at the start of the text, and the length of it all.
fn m4_argument(text: &str) -> Option<(&str, usize)> {
    let start = text.len() - text.trim_start_matches([',', ' ', '\n']).len();
    let mut depth = 0;
    for (i, c) in text[start..].char_indices() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return (i > 0).then(|| (&text[start + 1..start + i], start + i + 1));
        }
    }
    None
}

/// Whether an option of cobc changes what is valid, and not what is made of it.
fn is_about_language(option: &str) -> bool {
    ["-std=", "-f", "-D", "-I"].iter().any(|o| option.starts_with(o)) && !option.starts_with("-fformat") && option != "-free"
}

/// The programs in a file of GnuCOBOL's test suite.
fn cases_of_testsuite(name: &str, text: &str) -> Vec<Case> {
    let mut cases = Vec::new();
    let mut line = 1;
    for group in text.split_inclusive("AT_CLEANUP") {
        let first_line = line;
        line += group.matches('\n').count();
        let Some(setup) = group.find("AT_SETUP(") else { continue };
        let title = m4_argument(&group[setup + "AT_SETUP(".len()..]).map_or("", |a| a.0);
        let mut files: Vec<(String, String)> = Vec::new();
        let mut at = setup;
        while let Some(i) = group[at..].find("\nAT_DATA(") {
            at += i + "\nAT_DATA(".len();
            let Some((file, n)) = m4_argument(&group[at..]) else { break };
            let Some((content, m)) = m4_argument(&group[at + n..]) else { break };
            at += n + m;
            let content = content.strip_prefix('[').and_then(|c| c.strip_suffix(']')).unwrap_or(content);
            let content = content.replace("@<:@", "[").replace("@:>@", "]").replace("@%:@", "#").replace("@S|@", "$");
            files.push((file.to_string(), content));
        }
        for (file, content) in &files {
            if !(file.ends_with(".cob") || file.ends_with(".cbl")) {
                continue;
            }
            let joined = group.replace("\\\n", " ");
            let command = joined.lines().find(|l| l.contains("COMPILE") && l.contains(file.as_str())).unwrap_or("");
            if command.contains("-fformat=") && !command.contains("-fformat=free") {
                continue;
            }
            cases.push(Case {
                origin: format!("{name}:{}", first_line + group[..setup].matches('\n').count()),
                title: format!("{title} ({file})"),
                source: content.clone(),
                free: ["-free", "-F ", "-fformat=free"].iter().any(|o| command.contains(o)),
                options: command.replace("-I ", "-I").split(|c: char| c.is_whitespace() || "[]()".contains(c)).filter(|o| is_about_language(o)).map(String::from).collect(),
                files: files.iter().filter(|f| f.0 != *file).cloned().collect(),
            });
        }
    }
    cases
}

fn write_files(case: &Case, folder: &Path) {
    let _ = std::fs::remove_dir_all(folder);
    std::fs::create_dir_all(folder).expect("a folder for the source");
    for (name, content) in &case.files {
        let path = folder.join(name);
        std::fs::create_dir_all(path.parent().unwrap_or(folder)).expect("a folder for a copybook");
        std::fs::write(path, content).expect("to write a copybook");
    }
    std::fs::write(folder.join("source.cob"), &case.source).expect("to write the source");
}

/// `None` if fine, else what is wrong. Expands COPY and REPLACE, like cobc does.
fn cobaltite(parser: &CobolParser, case: &Case, folder: &Path) -> Option<String> {
    write_files(case, folder);
    let results = parser.parse_file(folder.join("source.cob")).expect("to read the source");
    if !results.valid {
        return Some(format!("does not parse: {}", results.errors.first().map(|e| e.to_string()).unwrap_or_default()));
    }
    let skipped: Vec<String> =
        not_understood(&results.tree.unwrap()).iter().map(|n| n.text().split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    if !skipped.is_empty() {
        return Some(format!("skipped: {}", skipped.join(" / ")));
    }
    let warnings: Vec<String> = results.warnings.iter().map(|w| w.to_string()).collect();
    (!warnings.is_empty()).then(|| warnings.join(" / "))
}

enum Cobc {
    /// It compiles without any error.
    Compiles,
    /// There are errors, but none about the syntax.
    Fine,
    Objects(String),
    /// It failed for some other reason.
    Unclear(String),
}

/// Whether an error of cobc is about the syntax rather than about names,
/// types and so on.
fn is_about_syntax(error: &str) -> bool {
    if error.contains("is a reserved word in another dialect") {
        // The constructs have names like C and E, which some reserve.
        return error.split('\'').nth(1).is_some_and(|w| w.len() > 2);
    }
    ["syntax error", "does not conform to", "isn't supported", "not supported", "unknown statement", "unknown USAGE", "is not a valid USAGE", "is not implemented", "invalid symbol"]
        .iter()
        .any(|m| error.contains(m))
}

fn cobc(program: &Path, options: &[String], case: &Case, folder: &Path) -> Cobc {
    write_files(case, folder);
    let mut command = Command::new(program);
    command
        .current_dir(folder)
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .args(["-fsyntax-only", "-fdiagnostics-plain-output", "-w"])
        .arg(if case.free { "-fformat=free" } else { "-fformat=fixed" })
        .args(options)
        .arg("source.cob");
    // MSYS2's cobc only finds these by itself in a shell of MSYS2.
    for (variable, sub) in [("COB_CONFIG_DIR", "config"), ("COB_COPY_DIR", "copy")] {
        if let Some(folder) = folder_of(program, sub).filter(|_| std::env::var_os(variable).is_none()) {
            command.env(variable, folder);
        }
    }
    let output = command.output().unwrap_or_else(|e| panic!("cannot run {}: {e}", program.display()));
    if output.status.success() {
        return Cobc::Compiles;
    }
    let text = String::from_utf8_lossy(&output.stderr).into_owned();
    let errors: Vec<&str> = text.lines().filter_map(|l| l.split_once("error: ").map(|e| e.1.trim())).collect();
    if let Some(e) = errors.iter().find(|e| is_about_syntax(e)) {
        return Cobc::Objects(e.to_string());
    }
    if errors.is_empty() || errors.iter().any(|e| e.contains("No such file")) {
        return Cobc::Unclear(text.lines().next().unwrap_or("no message").to_string());
    }
    Cobc::Fine
}

/// The folder of cobc for its configurations or copybooks.
fn folder_of(program: &Path, sub: &str) -> Option<PathBuf> {
    Some(program.parent()?.parent()?.join("share").join("gnucobol").join(sub)).filter(|f| f.is_dir())
}

fn find_cobc() -> Option<PathBuf> {
    let name = format!("cobc{}", std::env::consts::EXE_SUFFIX);
    std::env::split_paths(&std::env::var_os("PATH")?).map(|p| p.join(&name)).find(|p| p.is_file())
}

/// What `f` gives for each of the programs. It gets a folder of its own, and what
/// `start` makes for each thread.
fn for_each<C, T: Send>(cases: &[Case], scratch: &Path, start: impl Fn() -> C + Sync, f: impl Fn(&C, &Case, &Path) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let found = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for t in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            let (next, found, start, f) = (&next, &found, &start, &f);
            let folder = scratch.join(t.to_string());
            s.spawn(move || {
                let own = start();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(case) = cases.get(i) else { break };
                    let result = f(&own, case, &folder);
                    found.lock().unwrap().push((i, result));
                }
            });
        }
    });
    let mut found = found.into_inner().unwrap();
    found.sort_by_key(|v| v.0);
    found.into_iter().map(|v| v.1).collect()
}

/// What we say about the names and data of a program.
fn issues(parser: &CobolParser, case: &Case, folder: &Path) -> Vec<String> {
    write_files(case, folder);
    let results = parser.parse_file(folder.join("source.cob")).expect("to read the source");
    let Some(tree) = results.tree.filter(|_| results.valid) else { return vec!["does not parse".into()] };
    let rules = match rules_of(&case.options, folder) {
        Ok(rules) => rules,
        Err(e) => return vec![e],
    };
    // As `cobaltite check` gives them: the encoding of each file as it was read, and that of the program file
    // (COBALTITE_ENCODING, else UTF-8; UTF-8 with a byte order mark, GUID-8D8BB85B).
    let file = folder.join("source.cob");
    let encoding = cobaltite_core::util::program_encoding(&file, &cobaltite_core::util::source_encoding().unwrap_or_else(|| "UTF-8".into()));
    let source_bytes = std::sync::Arc::new(results.source_bytes.clone());
    let model = analyze(&tree, Options { initialized: true, rules, source_bytes, encoding: Some(encoding), ..Options::of(cobaltite_semantics::Dialect::GnuCobol) });
    let issues = model.programs.iter().flat_map(|p| &p.issues).filter(|i| !i.certainty.is_remark());
    issues.map(|i| format!("{}: {}", i.node.start_position().map_or(0, |p| p.linenumber), i.text)).collect()
}

/// `-freserved=WORD`, `-freserved=ALIAS=WORD` (or `:`) and `-fnot-reserved=WORD`, several
/// separated by commas. The last one for a word counts. cobc ignores an asterisk after the
/// word an alias stands for; one after a word makes it reserved only where it is a keyword,
/// which is taken as reserved here.
fn words_of(options: &[String]) -> BTreeMap<String, Word> {
    let mut words = BTreeMap::new();
    for o in options {
        let (list, reserved) = match (o.strip_prefix("-freserved="), o.strip_prefix("-fnot-reserved=")) {
            (Some(l), _) => (l, true),
            (_, Some(l)) => (l, false),
            _ => continue,
        };
        // A word with * is an alias only where its target is a keyword; that is not modelled.
        for item in list.trim_matches('"').split(',') {
            let item = item.trim();
            if item.split_once(['=', ':']).is_some_and(|(alias, _)| alias.trim().ends_with('*')) {
                continue;
            }
            let (word, what) = match item.split_once(['=', ':']).filter(|_| reserved) {
                Some((alias, target)) => (alias.trim(), Word::Alias(target.trim().trim_end_matches('*').to_uppercase())),
                None if reserved => (item.trim_end_matches('*'), Word::Reserved),
                None => (item.trim_end_matches('*'), Word::NotReserved),
            };
            words.insert(word.to_uppercase(), what);
        }
    }
    words
}

/// The list of reserved words of `-freserved-words`. One which is not built into cobc is a file,
/// which is not supported here.
fn word_list(options: &[String]) -> Result<Option<&'static str>, String> {
    let Some(list) = options.iter().rev().find_map(|o| o.strip_prefix("-freserved-words=")) else { return Ok(None) };
    let list = list.trim_matches('"');
    cobaltite_rules::RESERVED_WORD_LISTS.iter().find(|l| **l == list).map(|l| Some(*l)).ok_or_else(|| format!("not supported: -freserved-words={list}"))
}

/// `-fregister=LIN,COL`, in upper case: special registers which are not there otherwise.
fn registers_of(options: &[String]) -> Vec<String> {
    options.iter().filter_map(|o| o.strip_prefix("-fregister=")).flat_map(|o| o.trim_matches('"').split(',')).map(|r| r.trim().to_uppercase()).collect()
}

/// The rules of cobc with these options. A long of C has 4 bytes on Windows, else 8.
fn rules_of(options: &[String], folder: &Path) -> Result<std::sync::Arc<cobaltite_rules::Rules>, String> {
    let mut names: Vec<String> = vec!["GC".into(), if cfg!(windows) { "GC-LLP64" } else { "GC-LP64" }.into()];
    let std = options.iter().rev().find_map(|o| o.strip_prefix("-std="));
    match std.map(|s| s.trim_end_matches("-strict")) {
        Some("ibm") => names.push("GC+IBM".into()),
        Some("mf") => names.push("GC+MF".into()),
        // Only their layouts of records are known.
        Some("cobol85") => names.push("GC+COBOL85".into()),
        Some("bs2000") => names.push("GC+BS2000".into()),
        Some("mvs" | "realia") => names.push("GC+MVS".into()),
        Some("acu") => names.push("GC+ACU".into()),
        Some("rm") => names.push("GC+RM".into()),
        Some("gcos") => names.push("GC+GCOS".into()),
        _ => {}
    }
    let intrinsics: Vec<String> = options.iter().filter_map(|o| o.strip_prefix("-fintrinsics=")).flat_map(|o| o.split(',')).map(|n| format!("{:?}", n.to_uppercase())).collect();
    let words = words_of(options);
    // Measured with cobc 3.2: with skip and ignore such a literal is 0, which is not modelled.
    let octal = match options.iter().rev().find_map(|o| o.strip_prefix("-fhp-octal-literals=")) {
        None => None,
        Some("ok" | "warning" | "archaic" | "obsolete") => Some(true),
        Some("error" | "unconformable") => Some(false),
        Some(other) => return Err(format!("not supported: -fhp-octal-literals={other}")),
    };
    let list = word_list(options)?;
    let added = registers_of(options);
    if !intrinsics.is_empty() || !words.is_empty() || octal.is_some() || list.is_some() || !added.is_empty() {
        let file = folder.join("options.toml");
        let mut text = String::from("format = 1\nname = \"options\"\n\n");
        if let Some(octal) = octal {
            text.push_str(&format!("[types]\nhp-octal-literals = {octal}\n\n"));
        }
        text.push_str(&format!("[names]\nintrinsics = [{}]\n", intrinsics.join(", ")));
        if let Some(list) = list {
            text.push_str(&format!("reserved-words = {list:?}\n"));
        }
        // They are added to those which the dialect has.
        if !added.is_empty() {
            let mut all = cobaltite_rules::Rules::load(&names, folder).map_err(|e| e.to_string())?.provided.registers;
            all.extend(added.into_iter().filter(|r| !all.contains(r)).collect::<Vec<_>>());
            text.push_str(&format!("registers = {all:?}\n"));
        }
        text.push_str("\n[names.words]\n");
        for (word, what) in &words {
            let value = match what {
                Word::Reserved => "\"reserved\"".to_string(),
                Word::NotReserved => "\"not-reserved\"".to_string(),
                Word::Alias(target) => format!("{{ alias = {target:?} }}"),
            };
            text.push_str(&format!("{word:?} = {value}\n"));
        }
        std::fs::write(&file, text).map_err(|e| e.to_string())?;
        names.push(file.to_string_lossy().into_owned());
    }
    cobaltite_rules::Rules::load(&names, folder).map(std::sync::Arc::new).map_err(|e| e.to_string())
}

fn report_names(program: &Path, cases: &[Case], scratch: &Path) {
    let parser = |case: &Case, folder: &Path| {
        let format = if case.free { SourceFormat::FREE } else { SourceFormat::FIXED };
        let given = case.options.iter().filter_map(|o| o.strip_prefix("-I")).map(|f| folder.join(f));
        let copybook_paths: Vec<PathBuf> = given.chain(folder_of(program, "copy")).collect();
        // The words of the options and of the -std, as the rules have them. Options which are
        // not supported are told when the program is analyzed.
        let rules = rules_of(&case.options, folder).unwrap_or_default();
        let (words, list) = (rules.words.clone(), rules.reserved_words);
        // cobc does not compile anything with a wrong alias, and this is only for what it compiles.
        let dialect = Dialect::from_name("GC").map(|d| d.with_rules(&rules).unwrap_or(d));
        ((copybook_paths.clone(), words, list), ParserConfig { format, preprocessing: true, copybook_paths, dialect, ..Default::default() })
    };
    // Making one takes time, so each thread keeps the last one of each format.
    type Parsers = std::cell::RefCell<[Option<((Vec<PathBuf>, BTreeMap<String, Word>, Option<&'static str>), CobolParser)>; 2]>;
    let found = for_each(cases, scratch, Parsers::default, |parsers, case, folder| {
        let compiles = matches!(cobc(program, &case.options, case, folder), Cobc::Compiles);
        compiles.then(|| {
            let (paths, config) = parser(case, folder);
            let kept = &mut parsers.borrow_mut()[usize::from(case.free)];
            let is_kept = kept.as_ref().is_some_and(|k| k.0 == paths);
            if !is_kept {
                *kept = Some((paths, CobolParser::new(config).expect("a parser")));
            }
            issues(&kept.as_ref().expect("it was just made").1, case, folder)
        })
    });
    let (mut reported, mut reports) = (0, 0);
    for (case, issues) in cases.iter().zip(&found).filter_map(|(c, i)| Some((c, i.as_ref()?))).filter(|(_, i)| !i.is_empty()) {
        reported += 1;
        reports += issues.len();
        println!("{} {}\n    {}", case.origin, case.title, issues.join("\n    "));
    }
    let compiled = found.iter().flatten().count();
    println!("===== {reports} reports in {reported} of {compiled} programs which compile, of {}", cases.len());
}

fn main() {
    let mut names = false;
    let mut program = None;
    let mut dialects: Vec<String> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--names" => names = true,
            "--cobc" => program = args.next().map(PathBuf::from),
            "--dialect" => dialects.extend(args.next().map(|d| d.to_uppercase())),
            _ => files.push(a.into()),
        }
    }
    let Some(program) = program.or_else(find_cobc) else {
        eprintln!("No cobc on the path; use --cobc <path>.");
        std::process::exit(2);
    };
    if let Some(d) = dialects.iter().find(|d| !CONFIGURATIONS.iter().any(|c| c.0 == **d)) {
        eprintln!("cobc has no configuration for {d}.");
        std::process::exit(2);
    }
    if files.is_empty() {
        let lists = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/understood");
        files = ["ibm_iso", "gnucobol", "microfocus"].iter().map(|n| lists.join(format!("{n}.txt"))).collect();
    }
    let mut cases = Vec::new();
    for file in &files {
        let bytes = std::fs::read(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
        let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
        match file.extension().and_then(|e| e.to_str()) {
            Some("txt") => cases.extend(cases_of_list(&name, &text)),
            Some("at") => cases.extend(cases_of_testsuite(&name, &text)),
            _ => cases.push(Case { origin: name, title: String::new(), source: text, free: false, options: Vec::new(), files: Vec::new() }),
        }
    }

    let scratch = std::env::temp_dir().join(format!("cobaltite-cobc-{}", std::process::id()));
    if names {
        report_names(&program, &cases, &scratch);
        let _ = std::fs::remove_dir_all(&scratch);
        return;
    }
    for (dialect, config) in CONFIGURATIONS {
        if !dialects.is_empty() && !dialects.iter().any(|d| d == dialect) {
            continue;
        }
        let verdicts = for_each(&cases, &scratch, || (), |_, case, folder| cobc(&program, &[format!("-std={config}")], case, folder));

        let parser = |format| {
            let strict = Dialect::from_name(dialect);
            CobolParser::new(ParserConfig { format, strict, preprocessing: true, ..Default::default() }).expect("a parser")
        };
        let (free, fixed) = (parser(SourceFormat::FREE), parser(SourceFormat::FIXED));
        let (mut both_fine, mut both_object) = (0, 0);
        let (mut surely, mut only_cobaltite, mut only_cobc, mut unclear) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (case, verdict) in cases.iter().zip(verdicts) {
            let what = format!("{} {}", case.origin, case.title);
            let ours = cobaltite(if case.free { &free } else { &fixed }, case, &scratch.join("cobaltite"));
            match (ours, verdict) {
                (_, Cobc::Unclear(m)) => unclear.push(format!("{what}\n    {m}")),
                (None, Cobc::Compiles | Cobc::Fine) => both_fine += 1,
                (Some(_), Cobc::Objects(_)) => both_object += 1,
                (Some(m), Cobc::Compiles) => surely.push(format!("{what}\n    cobaltite: {m}")),
                (Some(m), Cobc::Fine) => only_cobaltite.push(format!("{what}\n    cobaltite: {m}")),
                (None, Cobc::Objects(m)) => only_cobc.push(format!("{what}\n    cobc: {m}")),
            }
        }
        println!("===== {dialect} (cobc -std={config}): both accept {both_fine}, both object {both_object}, only cobaltite objects {} (and to {} which compile), only cobc objects {}, unclear {}", only_cobaltite.len() + surely.len(), surely.len(), only_cobc.len(), unclear.len());
        for (title, list) in [("Only cobaltite objects, and it compiles", surely), ("Only cobaltite objects, with other errors", only_cobaltite), ("Only cobc objects", only_cobc), ("Unclear", unclear)] {
            if !list.is_empty() {
                println!("\n--- {dialect}: {title}\n{}", list.join("\n"));
            }
        }
        println!();
    }
    let _ = std::fs::remove_dir_all(&scratch);
}
