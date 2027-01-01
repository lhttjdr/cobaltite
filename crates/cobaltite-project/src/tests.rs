use cobaltite_api::{Dialect, DialogSystem, SqlPrecompiler};

use super::*;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &[u8])]) -> Folder {
        let root = std::env::temp_dir().join(format!("cobaltite-project-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for (path, bytes) in files {
            let p = root.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, bytes).unwrap();
        }
        // As a project calls it.
        Folder(PathBuf::from(&*canonical_name(&root)))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

use cobaltite_api::SourceFormat;

const FIXED: &[u8] = b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n";
const FREE: &[u8] = b"IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\n";

const SAMPLE: &str = r#"# Ours.
[project]
name = "payroll"
sources = ["src"]
exclude = ["src/old/**"]

[source]
encoding = "GBK" # from the host

[copybooks]
paths = ["copy", "../nowhere"]

[[override]]
files = "src/online/**"
format = "free"
encoding = "Shift_JIS"

[[override]]
files = ["src/online/special/*.cbl"]
encoding = "UTF-8"
expand = false

[[column]]
title = "Program"
xpath = "//programName"
"#;

#[test]
fn files_and_settings() {
    let f = Folder::new(
        "files",
        &[
            ("cobaltite.toml", SAMPLE.as_bytes()),
            ("src/batch/A.CBL", FIXED),
            ("src/batch/LOCAL.cpy", b""),
            ("src/batch/notes.txt", b""),
            ("src/old/B.cbl", FIXED),
            ("src/online/C.cbl", FREE),
            ("src/online/special/D.cbl", FREE),
            ("src/.hidden/E.cbl", FIXED),
            ("copy/REC.cpy", b""),
            ("copy/deeper/NOT.cpy", b""),
            ("elsewhere/F.cbl", FIXED),
        ],
    );
    let p = Project::open(&f.0).unwrap();
    assert_eq!(p.name(), "payroll");
    assert_eq!(p.missing_folders(), ["../nowhere"]);
    use ProjectFileKind::*;
    let files: Vec<_> = p.files().into_iter().map(|f| (f.relative.unwrap(), f.kind)).collect();
    let expected = [
        ("copy/REC.cpy", Copybook),
        ("src/batch/A.CBL", Program),
        ("src/batch/LOCAL.cpy", Copybook),
        ("src/online/C.cbl", Program),
        ("src/online/special/D.cbl", Program),
    ];
    assert_eq!(files, expected.map(|(p, k)| (p.to_string(), k)));

    let s = |path: &str| p.settings_for(&f.0.join(path));
    let a = s("src/batch/A.CBL");
    assert_eq!((a.format, a.encoding.as_str(), a.preprocessing), (SourceFormat::Fixed, "GBK", true));
    assert_eq!(a.copybook_paths, [f.0.join("copy").to_string_lossy()], "only folders which are there");
    assert_eq!(a.custom_columns.len(), 1);
    let c = s("src/online/C.cbl");
    assert_eq!((c.format, c.encoding.as_str(), c.preprocessing), (SourceFormat::Free, "Shift_JIS", true));
    let d = s("src/online/special/D.cbl");
    assert_eq!((d.format, d.encoding.as_str(), d.preprocessing), (SourceFormat::Free, "UTF-8", false));
}

#[test]
fn copybooks_outside_of_the_project() {
    let f = Folder::new(
        "outside",
        &[("a/cobaltite.toml", b"[copybooks]\npaths = [\"../shared\"]\n"), ("shared/X.cpy", b""), ("a/P.cbl", FIXED)],
    );
    let files = Project::open(&f.0.join("a")).unwrap().files();
    assert_eq!(files.iter().map(|f| f.relative.as_deref()).collect::<Vec<_>>(), [Some("P.cbl"), None]);
    assert_eq!(files[1].path, f.0.join("shared").join("X.cpy").to_string_lossy());
}

#[test]
fn copybooks_named_like_programs() {
    let config: &[u8] = b"[copybooks]\npaths = [\"tp1\", \"../shared\"]\n";
    let f = Folder::new(
        "named",
        &[
            ("a/cobaltite.toml", config),
            ("a/P.cbl", FIXED),
            ("a/FRAGMENT.cbl", b""),
            ("a/tp1/DCTRN.cbl", b""),
            ("a/tp1/SAMPLE.cbl", FIXED),
            ("shared/DCRPC.cbl", b""),
            ("shared/OTHER.cbl", FIXED),
        ],
    );
    use ProjectFileKind::*;
    let files = Project::open(&f.0.join("a")).unwrap().files();
    let found: Vec<_> = files.iter().map(|f| (Path::new(&f.path).file_stem().unwrap().to_str().unwrap(), f.kind)).collect();
    let expected =
        [("FRAGMENT", Program), ("P", Program), ("DCTRN", Copybook), ("SAMPLE", Program), ("DCRPC", Copybook)];
    assert_eq!(found, expected);
}

#[test]
fn mistakes_have_a_line() {
    let line = |text: &str| Config::parse(text).unwrap_err().line;
    assert_eq!(line("[source]\nformat = \"fixd\"\n"), Some(2));
    assert_eq!(line("[source]\n\nformt = \"fixed\"\n"), Some(3));
    assert_eq!(line("[source\n"), Some(1));
    assert!(Config::parse("[source]\nencoding = \"klingon\"\n").is_err());
    assert!(Config::parse("[source]\ntab-length = 0\n").is_err());
    assert!(Config::parse("[source]\ntab-stops = [11, 7]\n").is_err());
    let bad = Config::parse("[project]\nexclude = [\"a[\"]\n").unwrap();
    assert!(Project::new(Path::new("."), bad).is_err());
}

#[test]
fn strict_for_some_files() {
    let text = "[source]\nstrict = true\n[[override]]\nfiles = \"old/**\"\nstrict = false\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    assert!(p.settings_for(Path::new("x/A.cbl")).strict);
    assert!(!p.settings_for(Path::new("x/old/A.cbl")).strict);
    let mut c = Config::parse("[source]\ndialect = \"mf\" # ours\n").unwrap();
    assert!(!c.source.strict);
    c.source.strict = true;
    assert_eq!(update("[source]\ndialect = \"mf\" # ours\n", &c).unwrap(), "[source]\ndialect = \"mf\" # ours\nstrict = true\n");
}

#[test]
fn syntax_for_some_files() {
    let text = "[source]\nstrict = true\nsyntax = \"ISO:2002\"\n[[override]]\nfiles = \"old/**\"\nsyntax = \"ISO:1985\"\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    assert_eq!(p.settings_for(Path::new("x/A.cbl")).syntax, "ISO:2002");
    assert_eq!(p.settings_for(Path::new("x/old/A.cbl")).syntax, "ISO:1985");
    assert!(Config::parse("[source]\nsyntax = \"ISO:1999\"\n").unwrap_err().message.contains("ISO:1985, ISO:2002"));
}

#[test]
fn directives_of_micro_focus() {
    let text = "[source]\ndialect = \"mf\"\ndirectives = [\"IBMCOMP\", 'USE\"proj\"']\n\
                [[override]]\nfiles = \"new/**\"\ndirectives = [\"NOIBMCOMP\"]\n\
                [[override]]\nfiles = \"ibm/**\"\ndialect = \"ibm\"\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    let s = p.settings_for(Path::new("x/A.cbl"));
    assert_eq!(s.directives, ["IBMCOMP", "USE\"proj\""]);
    assert_eq!(s.directives_folder, p.root().to_string_lossy());
    assert_eq!(p.settings_for(Path::new("x/new/A.cbl")).directives, ["NOIBMCOMP"]);
    assert!(p.settings_for(Path::new("x/ibm/A.cbl")).directives.is_empty());
    let only_mf = |t: &str| Config::parse(t).unwrap_err().message.contains("only for the dialect mf");
    assert!(only_mf("[source]\ndirectives = [\"IBMCOMP\"]\n"));
    assert!(only_mf("[source]\ndialect = \"mf\"\n[[override]]\nfiles = \"a\"\ndialect = \"gc\"\ndirectives = [\"IBMCOMP\"]\n"));
}

#[test]
fn sql_for_some_files() {
    let text = "[source]\nsql = \"oracle\"\n[[override]]\nfiles = \"db2/**\"\nsql = \"none\"\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    assert_eq!(p.settings_for(Path::new("x/A.cbl")).sql, SqlPrecompiler::Oracle);
    assert_eq!(p.settings_for(Path::new("x/db2/A.cbl")).sql, SqlPrecompiler::None);
}

/// FORMAT=VARIABLE of Pro*COBOL (Programmer's Guide 26, GUID-B054DAC4; 11.1, 14-17) is the format VARIABLE
/// where the project gives none, in [source] and in an override; a format given stays.
#[test]
fn pro_cobol_format_variable() {
    let format = |text: &str, file: &str| Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap().settings_for(Path::new(file)).format;
    let variable = "[source]\nsql = \"oracle\"\nprecompiler-options = [\"FORMAT=VARIABLE\"]\n";
    assert_eq!(format(variable, "x/A.cbl"), SourceFormat::Variable);
    assert_eq!(format(&variable.replace("VARIABLE", "ANSI"), "x/A.cbl"), SourceFormat::Fixed);
    assert_eq!(format(&format!("{variable}format = \"free\"\n"), "x/A.cbl"), SourceFormat::Free);
    let by_override = "[source]\nsql = \"oracle\"\n[[override]]\nfiles = \"new/**\"\nprecompiler-options = [\"FORMAT=VARIABLE\"]\n";
    assert_eq!(format(by_override, "x/A.cbl"), SourceFormat::Fixed);
    assert_eq!(format(by_override, "x/new/A.cbl"), SourceFormat::Variable);
    // By each file's own sql and options: another precompiler, or options without FORMAT=VARIABLE.
    let others = format!("{variable}[[override]]\nfiles = \"db2/**\"\nsql = \"db2\"\n[[override]]\nfiles = \"none/**\"\nsql = \"none\"\n\
                          [[override]]\nfiles = \"old/**\"\nprecompiler-options = [\"MODE=ORACLE\"]\n");
    for file in ["x/db2/A.cbl", "x/none/A.cbl", "x/old/A.cbl"] {
        assert_eq!(format(&others, file), SourceFormat::Fixed, "{file}");
    }
    assert_eq!(format(&others, "x/A.cbl"), SourceFormat::Variable);
    // Options of the command line, added after those of the project.
    let p = Project::new(Path::new("x"), Config::parse("[source]\nsql = \"oracle\"\n").unwrap()).unwrap();
    let mut s = p.settings_for(Path::new("x/A.cbl"));
    s.precompiler_options.push(vec!["FORMAT=VARIABLE".to_string()]);
    p.imply_format(Path::new("x/A.cbl"), &mut s);
    assert_eq!(s.format, SourceFormat::Variable);
    let p = Project::new(Path::new("x"), Config::parse(variable).unwrap()).unwrap();
    let mut s = p.settings_for(Path::new("x/A.cbl"));
    s.precompiler_options.push(vec!["FORMAT=ANSI".to_string()]);
    p.imply_format(Path::new("x/A.cbl"), &mut s);
    assert_eq!(s.format, SourceFormat::Fixed);
}

#[test]
fn precompiler_options() {
    let text = "[source]\nsql = \"oracle\"\nprecompiler-options = [\"MODE=ANSI\"]\n\
                [[override]]\nfiles = \"old/**\"\nprecompiler-options = [\"MODE=ORACLE\"]\n\
                [[override]]\nfiles = \"db2/**\"\nsql = \"db2\"\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    assert_eq!(p.settings_for(Path::new("x/A.cbl")).precompiler_options, [["MODE=ANSI"]]);
    assert_eq!(p.settings_for(Path::new("x/old/A.cbl")).precompiler_options, [["MODE=ORACLE"]]);
    assert!(p.settings_for(Path::new("x/db2/A.cbl")).precompiler_options.is_empty());
    let only_oracle = |t: &str| Config::parse(t).unwrap_err().message.contains("only for sql = \"oracle\"");
    assert!(only_oracle("[source]\nprecompiler-options = [\"MODE=ANSI\"]\n"));
    assert!(only_oracle("[source]\nsql = \"oracle\"\n[[override]]\nfiles = \"a\"\nsql = \"db2\"\nprecompiler-options = [\"MODE=ANSI\"]\n"));
}

/// The file of CONFIG= is the lowest level of the options, below all given ones (Programmer's Guide 26, 14.3.1, 14.8.8;
/// 10.2, 14-3, 14-4): of `[source]`, of an override, of the command line, of which the last one counts, and of
/// PREPROCESS(cobsql). Its FORMAT=VARIABLE gives the format. One which cannot be read refuses the settings.
#[test]
fn pro_cobol_configuration_file_14_8_8() {
    let cobsql = b"      $SET P(cobsql) END-C CONFIG=ansi.cfg ENDP\n       IDENTIFICATION DIVISION.\n".to_vec();
    let f = Folder::new("oracle-config", &[("ansi.cfg", b"MODE=ANSI\n"), ("wide.cfg", b"FORMAT=VARIABLE\n"), ("a.cbl", FIXED), ("new/a.cbl", FIXED), ("cobsql.cbl", &cobsql)]);
    let project = |text: &str| Project::new(&f.0, Config::parse(text).unwrap()).unwrap();
    // Without the empty levels.
    let options = |s: &ParserSettings| -> Vec<Vec<String>> { s.precompiler_options.iter().filter(|l| !l.is_empty()).cloned().collect() };
    let p = project("[source]\nsql = \"oracle\"\nprecompiler-options = [\"CONFIG=ansi.cfg\", \"ORACA=YES\"]\n[[override]]\nfiles = \"new/**\"\nprecompiler-options = [\"CONFIG=wide.cfg\"]\n");
    let s = p.settings_for(&f.0.join("a.cbl"));
    assert_eq!((options(&s), s.format, s.refused), (vec![vec!["MODE=ANSI".to_string()], vec!["ORACA=YES".to_string()]], SourceFormat::Fixed, vec![]));
    let s = p.settings_for(&f.0.join("new/a.cbl"));
    assert_eq!((options(&s), s.format, s.refused), (vec![vec!["FORMAT=VARIABLE".to_string()]], SourceFormat::Variable, vec![]));
    let s = p.settings_with(&f.0.join("a.cbl"), &["CONFIG=wide.cfg".to_string(), "FIPS=YES".to_string()]);
    assert_eq!((options(&s), s.format), (vec![vec!["FORMAT=VARIABLE".to_string()], vec!["ORACA=YES".to_string()], vec!["FIPS=YES".to_string()]], SourceFormat::Variable));
    let s = p.settings_with(&f.0.join("a.cbl"), &["CONFIG=none.cfg".to_string()]);
    assert!(s.refused.len() == 1 && s.refused[0].contains("none.cfg of Pro*COBOL: "), "{:?}", s.refused);
    let s = project("[source]\ndialect = \"mf\"\n").settings_for(&f.0.join("cobsql.cbl"));
    assert_eq!((s.sql, options(&s), s.refused), (SqlPrecompiler::Oracle, vec![vec!["MODE=ANSI".to_string()]], vec![]));
}

/// An edited configuration file of Pro*COBOL (Programmer's Guide 26, 14.8.8) gives other settings, so the language server
/// and the desktop application index the programs again, as after a change of `cobaltite.toml`.
#[test]
fn an_edited_configuration_file_starts_the_index_again_14_8_8() {
    let f = Folder::new("oracle-config-refresh", &[("cobaltite.toml", b"[source]\nsql = \"oracle\"\nprecompiler-options = [\"CONFIG=my.cfg\"]\n"), ("my.cfg", b"MODE=ANSI\n"), ("a.cbl", FIXED)]);
    let mut w = Workspace::open(&f.0).unwrap();
    let settings = |w: &Workspace| w.jobs(&w.programs()).remove(0).settings;
    assert_eq!(settings(&w).precompiler_options[0], ["MODE=ANSI"]);
    assert!(!w.refresh(&[]).unwrap().restart);
    std::fs::write(f.0.join("my.cfg"), "MODE=ORACLE\n").unwrap();
    let r = w.refresh(&[f.0.join("my.cfg").to_string_lossy().into_owned()]).unwrap();
    assert_eq!((r.restart, r.stale), (true, w.programs()));
    assert_eq!(settings(&w).precompiler_options[0], ["MODE=ORACLE"]);
    assert!(!w.refresh(&[]).unwrap().restart);
    // One which is gone is refused, and taken again when it is back.
    std::fs::remove_file(f.0.join("my.cfg")).unwrap();
    assert!(w.refresh(&[]).unwrap().restart);
    assert!(settings(&w).refused[0].contains("my.cfg of Pro*COBOL: "));
    std::fs::write(f.0.join("my.cfg"), "MODE=ANSI\n").unwrap();
    assert!(w.refresh(&[]).unwrap().restart);
    assert!(settings(&w).refused.is_empty());
}

/// Each option of Pro*COBOL with where it is from (Programmer's Guide 26, 14.3.1, 14.3.3): the levels and options are those of
/// the settings, also with PREPROCESS(cobsql) (qfm1742952511753), whose level is below the project's.
#[test]
fn precompiler_options_with_their_sources_14_3_3() {
    let cobsql: &[u8] = b"      $SET P(cobsql) END-C ORACA=YES ENDP\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n";
    let f = Folder::new("oracle-sources", &[("my.cfg", b"\nMODE=ANSI\n"), ("a.cbl", FIXED), ("cobsql.cbl", cobsql)]);
    let project = |text: &str| Project::new(&f.0, Config::parse(text).unwrap()).unwrap();
    let list = |options: &[&str], from: OptionSource| -> Vec<(String, OptionSource)> { options.iter().map(|o| (o.to_string(), from.clone())).collect() };
    let line = ["PICX=CHARF".to_string()];
    let (oracle, mf) = ("sql = \"oracle:19\"\nprecompiler-options = [\"CONFIG=my.cfg\", \"NESTED=NO\"]\n", "dialect = \"mf\"\n");
    // The project has its folder in full.
    let of_file = list(&["MODE=ANSI"], OptionSource::File(project("").root().join("my.cfg"), 2));
    let (of_project, of_line) = (list(&["NESTED=NO"], OptionSource::Project), list(&["PICX=CHARF"], OptionSource::CommandLine));
    let latest = cobaltite_grammars::pro_cobol::LATEST;
    for (text, file, command_line, version, expected) in [
        (oracle.to_string(), "a.cbl", &line[..], "19", vec![of_file.clone(), of_project.clone(), of_line.clone()]),
        (oracle.to_string(), "a.cbl", &[], "19", vec![of_file, of_project]),
        (mf.to_string(), "cobsql.cbl", &line[..], latest, vec![list(&["ORACA=YES"], OptionSource::Cobsql), of_line]),
    ] {
        let p = project(&format!("[source]\n{text}"));
        let path = f.0.join(file);
        let (found, levels) = p.precompiler_option_sources(&path, command_line).unwrap().unwrap();
        assert_eq!((found.as_str(), levels.iter().filter(|l| !l.is_empty()).cloned().collect::<Vec<_>>()), (version, expected), "{text}");
        let plain: Vec<Vec<String>> = levels.iter().map(|l| l.iter().map(|(o, _)| o.clone()).collect()).collect();
        assert_eq!(plain, p.settings_with(&path, command_line).precompiler_options, "{text}");
    }
    assert_eq!(project(&format!("[source]\n{mf}")).precompiler_option_sources(&f.0.join("a.cbl"), &[]), Ok(None));
    let why = project("[source]\nsql = \"oracle\"\nprecompiler-options = [\"CONFIG=none.cfg\"]\n").precompiler_option_sources(&f.0.join("a.cbl"), &[]).unwrap_err();
    assert!(why.contains("none.cfg of Pro*COBOL: "), "{why}");
}

/// The settings are compared by what was read of a configuration file of Pro*COBOL (Programmer's Guide 26, 14.8.8), not
/// by what it has when they are all found: one which an editor is still writing is seen at the next refresh.
#[test]
fn a_configuration_file_written_while_it_is_read_14_8_8() {
    let f = Folder::new("oracle-config-half", &[("cobaltite.toml", b"[source]\nsql = \"oracle\"\nprecompiler-options = [\"CONFIG=my.cfg\"]\n"), ("my.cfg", b""), ("a.cbl", FIXED)]);
    let mut w = Workspace::open(&f.0).unwrap();
    let write = |text: &str| std::fs::write(f.0.join("my.cfg"), text).unwrap();
    let options = |w: &Workspace| w.project().settings_for(&f.0.join("a.cbl")).precompiler_options;
    // Emptied by the editor when it is read, whole before the settings of all programs are found.
    let read = w.noting_files(|| {
        let read = options(&w);
        write("MODE=ANSI\n");
        read
    });
    assert!(!read.contains(&vec!["MODE=ANSI".to_string()]), "{read:?}");
    assert!(w.refresh(&[]).unwrap().restart);
    // Whole for the first program, half for the second, and as at first in the end.
    let read = w.noting_files(|| {
        let first = options(&w);
        write("");
        let second = options(&w);
        write("MODE=ANSI\n");
        (first, second)
    });
    assert_eq!(read.0[0], ["MODE=ANSI"]);
    assert_ne!(read.0, read.1);
    assert!(w.refresh(&[]).unwrap().restart);
    // The same for the text of an editor, without any job.
    assert_eq!(w.settings_of_text(&f.0.join("a.cbl"), "").precompiler_options[0], ["MODE=ANSI"]);
    assert!(!w.refresh(&[]).unwrap().restart);
    write("MODE=ORACLE\n");
    assert!(w.refresh(&[]).unwrap().restart);
    assert!(!w.refresh(&[]).unwrap().restart);
}

/// `cobol.dir` (HHBUCHCOMP09) and a rule file are compared by what was read of them too.
#[test]
fn directives_and_rules_written_while_they_are_read_hhbuchcomp09() {
    let f = Folder::new("directives-half", &[("cobaltite.toml", b"[source]\ndialect = \"mf\"\n"), ("cobol.dir", b""), ("my.toml", b""), ("a.cbl", FIXED)]);
    let mut w = Workspace::open(&f.0).unwrap();
    let rules = |w: &Workspace| {
        let mut s = w.project().settings_for(&f.0.join("a.cbl"));
        s.rules = vec![f.0.join("my.toml").to_string_lossy().into_owned()];
        rules_of(&s).is_ok()
    };
    for (file, text) in [("cobol.dir", "SOURCETABSTOP\"3\"\n"), ("my.toml", "format = 1\nname = \"my\"\nextends = [\"MF\"]\n")] {
        w.noting_files(|| {
            rules(&w);
            std::fs::write(f.0.join(file), text).unwrap();
        });
        assert!(w.refresh(&[]).unwrap().restart, "{file}");
        assert!(w.noting_files(|| rules(&w)) || file == "cobol.dir");
        assert!(!w.refresh(&[]).unwrap().restart, "{file}");
    }
}

/// `pro-cobol` chooses the version of Pro*COBOL whose SQL strict mode checks, as `--sql oracle:8.0.5`
/// does (see cobaltite_grammars::pro_cobol).
#[test]
fn versions_of_pro_cobol() {
    let text = "[source]\nsql = \"oracle\"\npro-cobol = \"8.0.5\"\n\
                [[override]]\nfiles = \"new/**\"\npro-cobol = \"26\"\n\
                [[override]]\nfiles = \"db2/**\"\nsql = \"db2\"\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    assert_eq!(p.settings_for(Path::new("x/A.cbl")).pro_cobol, "8.0.5");
    assert_eq!(p.settings_for(Path::new("x/new/A.cbl")).pro_cobol, "26");
    assert_eq!(p.settings_for(Path::new("x/db2/A.cbl")).pro_cobol, "");
    let wrong = |t: &str| Config::parse(t).unwrap_err().message;
    assert!(wrong("[source]\npro-cobol = \"8.0.5\"\n").contains("pro-cobol is only for sql = \"oracle\""));
    assert!(wrong("[source]\nsql = \"oracle\"\npro-cobol = \"8.2\"\n").contains("unknown version of Pro*COBOL `8.2`"));
}

/// `sql = "oracle:19"` is `--sql oracle:19` (T0187): `sql = "oracle"` with `pro-cobol = "19"`, in
/// `[source]` and in an `[[override]]`, with the versions of cobaltite_grammars::pro_cobol.
#[test]
fn sql_with_the_version_of_pro_cobol() {
    for v in cobaltite_grammars::pro_cobol::VERSIONS {
        let c = Config::parse(&format!("[source]\nsql = \"oracle:{v}\"\n")).unwrap();
        assert_eq!((c.source.sql, c.source.pro_cobol.as_str()), (SqlPrecompiler::Oracle, *v));
        assert_eq!(c, Config::parse(&format!("[source]\nsql = \"oracle\"\npro-cobol = \"{v}\"\n")).unwrap());
    }
    let text = "[source]\nsql = \"oracle:19\" # the one of the host\n\
                [[override]]\nfiles = \"old/**\"\nsql = \"oracle:8.0.5\"\n\
                [[override]]\nfiles = \"new/**\"\nsql = \"oracle\"\n\
                [[override]]\nfiles = \"db2/**\"\nsql = \"db2\"\n\
                [[override]]\nfiles = \"same/**\"\nsql = 'oracle:12.2'\npro-cobol = \"12.2\"\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    let at = |f: &str| {
        let s = p.settings_for(Path::new(f));
        (s.sql, s.pro_cobol)
    };
    assert_eq!(at("x/A.cbl"), (SqlPrecompiler::Oracle, "19".into()));
    assert_eq!(at("x/old/A.cbl"), (SqlPrecompiler::Oracle, "8.0.5".into()));
    // As sql = "oracle" with no pro-cobol: the latest.
    assert_eq!(at("x/new/A.cbl"), (SqlPrecompiler::Oracle, "".into()));
    assert_eq!(at("x/db2/A.cbl"), (SqlPrecompiler::Db2, "".into()));
    assert_eq!(at("x/same/A.cbl"), (SqlPrecompiler::Oracle, "12.2".into()));
    let inline = Config::parse("override = [{ files = \"a\", sql = \"oracle:21\" }]\n").unwrap();
    assert_eq!(inline.overrides[0].pro_cobol.as_deref(), Some("21"));

    // Refused, with the line and what is accepted.
    let wrong = |t: &str| Config::parse(t).unwrap_err();
    let accepted = format!(
        "expected one of \"none\", \"oracle\", \"db2\", \"hirdb\", \"openesql\", or \"oracle:\" and a version of Pro*COBOL: {}",
        cobaltite_grammars::pro_cobol::VERSIONS.join(", ")
    );
    for (text, message, line) in [
        ("[source]\nsql = \"oracle:8.2\"\n", "unknown version of Pro*COBOL in sql = \"oracle:8.2\"", 2),
        ("[source]\nsql = \"oracle:\"\n", "unknown version of Pro*COBOL in sql = \"oracle:\"", 2),
        // 8.0.3 has a guide in reference/ (Programmer's Guide to the Oracle Pro*COBOL Precompiler, Release 8.0,
        // A54659-01), but strict mode has no rules of its own for it: it is not a version, and 8.0.5 is the nearest.
        ("[source]\nsql = \"oracle:8.0.3\"\n", "unknown version of Pro*COBOL in sql = \"oracle:8.0.3\"", 2),
        ("[source]\nsql = \"oracle\"\n[[override]]\nfiles = \"a\"\nsql = \"oracle:23.4\"\n", "unknown version of Pro*COBOL in sql = \"oracle:23.4\"", 5),
        ("[source]\nsql = \"db2:12\"\n", "unknown sql \"db2:12\"", 2),
        ("[source]\nsql = \"pro*cobol\"\n", "unknown sql \"pro*cobol\"", 2),
    ] {
        let e = wrong(text);
        assert_eq!((e.message.as_str(), e.line), (format!("{message}, {accepted}").as_str(), Some(line)), "{text}");
    }
    let e = wrong("[source]\nsql = \"oracle:19\"\npro-cobol = \"8.0.5\"\n");
    assert_eq!(e.message, "sql = \"oracle:19\" and pro-cobol = \"8.0.5\" disagree: give the version of Pro*COBOL in one of them");
    assert_eq!(e.line, Some(3));
    let e = wrong("[[override]]\nfiles = \"a\"\nsql = \"oracle:19\"\npro-cobol = \"26\"\n");
    assert!(e.message.contains("disagree"), "{e:?}");
    // The lines of other messages are where they were.
    assert_eq!(wrong("[source]\nsql = \"oracle:19\"\ntab-length = 0\n").message, "tab-length must be at least 1");
    assert_eq!(wrong("[source]\nsql = \"oracle:19\"\nformat = \"wide\"\n").line, Some(3));

    // The names listed are those of serde, all of them.
    for sql in crate::config::SQL {
        let c = Config { source: Source { sql, ..Source::default() }, ..Config::default() };
        assert_eq!(Config::parse(&update("", &c).unwrap()).unwrap().source.sql, sql);
    }
}

/// update keeps `sql = "oracle:19"` and gives it the new version, without a pro-cobol beside it.
#[test]
fn updates_of_sql_with_a_version() {
    let text = "[source]\nsql = \"oracle:19\" # the host\nstrict = true\n";
    let mut c = Config::parse(text).unwrap();
    assert_eq!(update(text, &c).unwrap(), text);
    c.source.pro_cobol = "8.0.5".into();
    let new = update(text, &c).unwrap();
    assert_eq!(new, "[source]\nsql = \"oracle:8.0.5\" # the host\nstrict = true\n");
    assert_eq!(Config::parse(&new).unwrap(), c);
    c.source.pro_cobol = String::new();
    let new = update(text, &c).unwrap();
    assert_eq!(new, "[source]\nsql = \"oracle\" # the host\nstrict = true\n");
    assert_eq!(Config::parse(&new).unwrap(), c);
    c.source.sql = SqlPrecompiler::Db2;
    assert_eq!(Config::parse(&update(text, &c).unwrap()).unwrap(), c);
    // Both given: both change.
    let both = "[source]\nsql = \"oracle:19\"\npro-cobol = \"19\"\n";
    let mut c = Config::parse(both).unwrap();
    c.source.pro_cobol = "21".into();
    let new = update(both, &c).unwrap();
    assert_eq!(new, "[source]\nsql = \"oracle:21\"\npro-cobol = \"21\"\n");
    assert_eq!(Config::parse(&new).unwrap(), c);
}

/// `dialect = "MF:VC-2.3-U2"` is `--dialect MF:VC-2.3-U2` (T0415): `dialect = "mf"` with `syntax = "MF:VC-2.3-U2"`, in
/// `[source]` and in an `[[override]]`; the storage rules are those of Micro Focus, and the version is that of the
/// rules (cobaltite_rules::Rules::with_syntax). A level, as `MF:LEVEL-18`
/// (HRCDRHCDIR4E of 2.3 Update 2), stands for its product. IBM and Fujitsu alike; ISO:2002 has no storage rules.
#[test]
fn dialect_with_a_version() {
    let c = Config::parse("[source]\ndialect = \"MF:VC-2.3-U2\"\n").unwrap();
    assert_eq!((c.source.dialect, c.source.syntax.as_str()), (Dialect::Mf, "MF:VC-2.3-U2"));
    assert_eq!(c, Config::parse("[source]\ndialect = \"mf\"\nsyntax = \"MF:VC-2.3-U2\"\n").unwrap());
    for (given, dialect, syntax) in [
        ("mf:vc-2.3-u2", Dialect::Mf, "MF:VC-2.3-U2"),
        ("MF:LEVEL-18", Dialect::Mf, "MF:VC-2.3-U2"),
        ("MF:LEVEL-12", Dialect::Mf, "MF:NE-5.1"),
        ("IBM:6.2", Dialect::Ibm, "IBM:6.2"),
        ("fujitsu:12", Dialect::Fujitsu, "FUJITSU:12"),
        ("ISO:1985", Dialect::Iso1985, ""),
    ] {
        let c = Config::parse(&format!("[source]\ndialect = \"{given}\"\n")).unwrap();
        assert_eq!((c.source.dialect, c.source.syntax.as_str()), (dialect, syntax), "{given}");
    }
    // The same version given in syntax as well: taken as it is written.
    let c = Config::parse("[source]\ndialect = \"MF:VC-2.3-U2\"\nsyntax = \"MF:LEVEL-18\"\n").unwrap();
    assert_eq!((c.source.dialect, c.source.syntax.as_str()), (Dialect::Mf, "MF:LEVEL-18"));

    let text = "[source]\ndialect = \"MF:VC-2.3-U2\" # production\n\
                [[override]]\nfiles = \"old/**\"\ndialect = \"MF:SX-4.0-SP2\"\n\
                [[override]]\nfiles = \"ibm/**\"\ndialect = \"ibm\"\nsyntax = \"IBM:6.2\"\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    let at = |f: &str| {
        let s = p.settings_for(Path::new(f));
        (s.dialect, s.syntax.clone(), crate::rules_of(&s).unwrap().name.clone(), crate::rules_of(&s).unwrap().syntax.clone())
    };
    assert_eq!(at("x/A.cbl"), (Dialect::Mf, "MF:VC-2.3-U2".into(), "MF".into(), Some("MF:VC-2.3-U2".into())));
    assert_eq!(at("x/old/A.cbl"), (Dialect::Mf, "MF:SX-4.0-SP2".into(), "MF".into(), Some("MF:SX-4.0-SP2".into())));
    assert_eq!(at("x/ibm/A.cbl").0, Dialect::Ibm);
    let inline = Config::parse("override = [{ files = \"a\", dialect = \"MF:VC-2.3-U1\" }]\n").unwrap();
    assert_eq!((inline.overrides[0].dialect, inline.overrides[0].syntax.as_deref()), (Some(Dialect::Mf), Some("MF:VC-2.3-U1")));

    // Whether the storage rules hold at the version (cobaltite_rules::storage_checked): at 2.3 Update 2, whose
    // pages were read, they do; at SX-4.0-SP2 and IBM 6.2 they are not known, so layout and run refuse them.
    let unknown = |f: &str| crate::storage_unknown(&p.settings_for(Path::new(f)));
    assert_eq!(unknown("x/A.cbl"), None);
    let why = unknown("x/old/A.cbl").unwrap();
    assert!(why.starts_with("The storage rules of Micro Focus ") && why.contains("Server Express 4.0 SP2") && why.contains("give them with `rules` in cobaltite.toml"), "{why}");
    assert!(why.contains("known to hold only at MF:VC-2.1, MF:VC-2.2, MF:VC-2.2-U1, MF:VC-2.2-U2, MF:VC-2.3, MF:VC-2.3-U1, MF:VC-2.3-U2, MF:VC-8.0, MF:VC-9.0, MF:VC-10.0, MF:VC-11.0, MF:VC-12.0, IBM:6.4, FUJITSU:10.2"), "{why}");
    assert!(unknown("x/ibm/A.cbl").unwrap().starts_with("The storage rules of IBM Enterprise COBOL for z/OS 6.2 are not known"));
    let settings = |dialect: Dialect, syntax: &str, rules: &[&str]| ParserSettings {
        dialect,
        syntax: syntax.into(),
        rules: rules.iter().map(|r| r.to_string()).collect(),
        ..ParserSettings::default()
    };
    for (dialect, syntax, rules, known) in [
        (Dialect::Mf, "MF:VC-2.1", &[][..], true),
        (Dialect::Mf, "MF:LEVEL-16", &[], true),
        (Dialect::Mf, "MF:LEVEL-18", &[], true),
        (Dialect::Mf, "MF:VC-2.3-U1", &[], true),
        (Dialect::Mf, "MF:VC-11.0", &[], true),
        (Dialect::Mf, "", &[], true),
        (Dialect::Mf, "MF:VC-3.0", &[], false),
        (Dialect::Mf, "MF:LEVEL-12", &[], false),
        (Dialect::Mf, "MF:VC-12.0", &[], true),
        (Dialect::Ibm, "IBM:6.4", &[], true),
        (Dialect::Ibm, "IBM:4.2", &[], false),
        (Dialect::Fujitsu, "FUJITSU:12", &[], false),
        (Dialect::Fujitsu, "FUJITSU:10.2", &[], true),
        // The storage rules chosen apart from the syntax: those of IBM, or of the rule files.
        (Dialect::Ibm, "MF:LEVEL-3", &[], true),
        (Dialect::Mf, "MF:LEVEL-3", &["MF"], true),
    ] {
        assert_eq!(crate::storage_unknown(&settings(dialect, syntax, rules)).is_none(), known, "{dialect:?} {syntax} {rules:?}");
    }

    // Refused, with the line and what is wrong.
    let wrong = |t: &str| Config::parse(t).unwrap_err();
    for (text, message, line) in [
        ("[source]\ndialect = \"MF:2.4\"\n", "unknown version in dialect = \"MF:2.4\", expected \"iso:1985\", or the name of ibm, mf or fujitsu", 2),
        ("[source]\ndialect = \"MF:\"\n", "unknown version in dialect = \"MF:\"", 2),
        ("[source]\ndialect = \"gc:3.2\"\n", "unknown dialect \"gc:3.2\", expected \"iso:1985\"", 2),
        ("[source]\ndialect = \"hitachi:11\"\n", "unknown dialect \"hitachi:11\", expected \"iso:1985\"", 2),
        (
            "[source]\ndialect = \"ISO:2002\"\n",
            "unknown dialect \"ISO:2002\", the versions of ISO have no storage rules: give the storage rules with `dialect` (or `rules`) and the version with `syntax = \"ISO:2002\"`",
            2,
        ),
        ("[source]\nstrict = true\n[[override]]\nfiles = \"a\"\ndialect = \"MF:99\"\n", "unknown version in dialect = \"MF:99\"", 5),
        (
            "[source]\ndialect = \"MF:VC-2.3-U2\"\nsyntax = \"MF:VC-2.3-U1\"\n",
            "dialect = \"MF:VC-2.3-U2\" and syntax = \"MF:VC-2.3-U1\" disagree: give the version of the dialect in one of them",
            3,
        ),
    ] {
        let e = wrong(text);
        assert!(e.message.starts_with(message), "{text}: {e:?}");
        assert_eq!(e.line, Some(line), "{text}");
    }
    assert!(wrong("[source]\ndialect = \"MF:2.4\"\n").message.contains("MF:VC-2.3-U2, MF:VC-3.0"));
    // A syntax which is none: as without a version in `dialect`, not a disagreement.
    assert!(wrong("[source]\ndialect = \"MF:VC-2.3-U2\"\nsyntax = \"COBOL\"\n").message.starts_with("unknown syntax `COBOL`"));
    // Without a version the deserializer still says what it takes.
    assert!(wrong("[source]\ndialect = \"MF\"\n").message.contains("unknown variant"));
    // The lines of other messages are where they were.
    assert_eq!(wrong("[source]\ndialect = \"MF:VC-2.3-U2\"\nformat = \"wide\"\n").line, Some(3));

    // The names listed are those of serde, all of them.
    for dialect in [
        Dialect::Ibm,
        Dialect::Mf,
        Dialect::Fujitsu,
        Dialect::Fujitsu64,
        Dialect::Hitachi,
        Dialect::Hitachi64,
        Dialect::Gc,
        Dialect::Iso1985,
        Dialect::Rm,
    ] {
        let c = Config { source: Source { dialect, ..Source::default() }, ..Config::default() };
        let written = toml_edit::ser::to_document(&c).unwrap();
        assert_eq!(written["source"]["dialect"].as_str(), Some(crate::config::dialect_name(dialect)));
        assert_eq!(Config::parse(&update("", &c).unwrap()).unwrap().source.dialect, dialect);
    }
}

/// update keeps `dialect = "MF:VC-2.3-U2"` and gives it the new version, without a syntax beside it; with another
/// dialect the two are written apart.
#[test]
fn updates_of_dialect_with_a_version() {
    let text = "[source]\ndialect = \"MF:VC-2.3-U2\" # production\nstrict = true\n";
    let mut c = Config::parse(text).unwrap();
    assert_eq!(update(text, &c).unwrap(), text);
    c.source.syntax = "MF:VC-2.3-U1".into();
    let new = update(text, &c).unwrap();
    assert_eq!(new, "[source]\ndialect = \"MF:VC-2.3-U1\" # production\nstrict = true\n");
    assert_eq!(Config::parse(&new).unwrap(), c);
    c.source.syntax = String::new();
    let new = update(text, &c).unwrap();
    assert_eq!(Config::parse(&new).unwrap(), c);
    assert!(new.contains("dialect = \"mf\" # production"), "{new}");
    // Another dialect, the syntax kept: written apart, not lost.
    let mut c = Config::parse(text).unwrap();
    c.source.dialect = Dialect::Ibm;
    let new = update(text, &c).unwrap();
    assert_eq!(Config::parse(&new).unwrap(), c);
    assert!(new.contains("dialect = \"ibm\"") && new.contains("syntax = \"MF:VC-2.3-U2\""), "{new}");
}

#[test]
fn dialog_system_for_some_files() {
    let text = "[source]\ndialog-system = \"character\"\n[[override]]\nfiles = \"gui/**\"\ndialog-system = \"by-names\"\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    assert_eq!(p.settings_for(Path::new("x/A.cbl")).dialog_system, DialogSystem::Character);
    assert_eq!(p.settings_for(Path::new("x/gui/A.cbl")).dialog_system, DialogSystem::ByNames);
}

#[test]
fn updates_keep_the_rest() {
    let mut c = Config::parse(SAMPLE).unwrap();
    assert_eq!(update(SAMPLE, &c).unwrap(), SAMPLE);
    c.source.encoding = "GB18030".into();
    c.source.dialect = Dialect::Mf;
    c.copybooks.paths.pop();
    c.parser.word_length = 60;
    let text = update(SAMPLE, &c).unwrap();
    assert!(text.starts_with("# Ours.\n"), "{text}");
    assert!(text.contains("encoding = \"GB18030\" # from the host\n"), "{text}");
    assert!(text.contains("\ndialect = \"mf\"\n"), "{text}");
    assert!(text.contains("paths = [\"copy\"]\n"), "{text}");
    assert!(text.contains("files = \"src/online/**\"\n"), "overrides did not change: {text}");
    assert!(text.contains("[parser]\nword-length = 60\n"), "{text}");
    assert_eq!(Config::parse(&text).unwrap(), c);

    c.overrides.remove(0);
    c.columns.clear();
    let text = update(&text, &c).unwrap();
    assert!(!text.contains("column") && text.matches("[[override]]").count() == 1, "{text}");
    assert_eq!(Config::parse(&text).unwrap(), c);
    // From nothing.
    assert_eq!(Config::parse(&update("", &c).unwrap()).unwrap(), c);
}

#[test]
fn transactions() {
    let text = "[cics.transactions]\n# The menu.\nMENU = \"MENUPGM\" # first\nACCT = \"ACCTPGM\"\n";
    let mut c = Config::parse(text).unwrap();
    assert_eq!(c.cics.transactions["MENU"], "MENUPGM");
    assert_eq!(update(text, &c).unwrap(), text);
    c.cics.transactions.remove("ACCT");
    c.cics.transactions.insert("HELP".into(), "HELPPGM".into());
    let new = update(text, &c).unwrap();
    assert_eq!(new, "[cics.transactions]\n# The menu.\nMENU = \"MENUPGM\" # first\nHELP = \"HELPPGM\"\n");
    assert_eq!(Config::parse(&new).unwrap(), c);
    assert_eq!(Config::parse(&update("", &c).unwrap()).unwrap(), c);
}

#[test]
fn proposals() {
    let gbk =
        encoding_rs::GBK.encode("       IDENTIFICATION DIVISION.\n      * 计算工资，然后打印。\n").0.into_owned();
    let f = Folder::new(
        "proposal",
        &[("programs/x/A.cbl", &gbk), ("programs/B.cbl", FIXED), ("programs/cpy/R.cpy", b""), ("docs/x.txt", b"")],
    );
    let d = detect(&f.0);
    assert_eq!((d.programs, d.copybooks), (2, 1));
    assert_eq!(d.config.project.sources, ["programs"]);
    assert_eq!(d.config.copybooks.paths, ["programs/cpy"]);
    assert_eq!((d.config.source.format, d.config.source.encoding.as_str()), (SourceFormat::Fixed, "GBK"));
    assert_eq!(Config::parse(&d.text).unwrap(), d.config);
    assert!(d.text.starts_with("# How Cobaltite"), "{}", d.text);

    assert!(d.text.contains("\nsql = \"none\" #"), "{}", d.text);

    let f = Folder::new("proposal3", &[("A.cbl", FIXED), ("B.PCO", FIXED)]);
    let d = detect(&f.0);
    assert_eq!(d.config.source.sql, SqlPrecompiler::Oracle);
    assert!(d.text.contains("\nsql = \"oracle\" #"), "{}", d.text);

    let f = Folder::new("proposal2", &[("A.cbl", FREE), ("B.cbl", FIXED)]);
    let d = detect(&f.0);
    assert_eq!(d.config.project.sources, ["."]);
    assert_eq!(d.config.source.format, SourceFormat::Auto);
}

#[test]
fn encodings() {
    let guess = |e: &'static encoding_rs::Encoding, text: &str| {
        let f = Folder::new(&format!("enc-{}", e.name()), &[("A.cbl", &e.encode(text).0)]);
        detect(&f.0).config.source.encoding
    };
    assert_eq!(guess(encoding_rs::SHIFT_JIS, "      * 給与を計算してから印刷する。\n"), "Shift_JIS");
    assert_eq!(guess(encoding_rs::EUC_JP, "      * 給与を計算してから印刷する。\n"), "EUC-JP");
    assert_eq!(guess(encoding_rs::GBK, "      * 计算工资，然后打印结果。\n"), "GBK");
    assert_eq!(guess(encoding_rs::EUC_KR, "      * 급여를 계산하고 인쇄한다\n"), "EUC-KR");
    assert_eq!(guess(encoding_rs::WINDOWS_1252, "      * Gehälter für März\n"), "windows-1252");
    assert_eq!(guess(encoding_rs::UTF_8, "      * 计算工资\n"), "UTF-8");
}

#[test]
fn a_mistake_made_elsewhere_is_shown() {
    let f = Folder::new("broken", &[("A.CBL", FIXED), ("cobaltite.toml", b"")]);
    let mut w = Workspace::open(&f.0).unwrap();
    let config = f.0.join("cobaltite.toml");
    let broken = "[source]\nformat = \"fixd\"\n";
    std::fs::write(&config, broken).unwrap();
    let changed = [config.to_string_lossy().into_owned()];
    assert_eq!(w.refresh(&changed).err().and_then(|e| e.line), Some(2));
    // The text as it is now, with the last settings that worked.
    assert_eq!(w.info().config_text.as_deref(), Some(broken));
    assert_eq!(w.programs().len(), 1);
    std::fs::write(&config, "[source]\nformat = \"free\"\n").unwrap();
    assert!(w.refresh(&changed).unwrap().restart);
}

#[test]
fn rules_for_some_files() {
    let text = "[source]\nrules = [\"GC\", \"our.toml\"]\n[[override]]\nfiles = \"ibm/**\"\ndialect = \"ibm\"\n\
                [[override]]\nfiles = \"mf/**\"\nrules = [\"mf.toml\"]\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    let rules = |f: &str| p.settings_for(Path::new(f)).rules;
    let all = rules("x/A.cbl");
    assert_eq!(all[0], "GC");
    assert!(all[1].ends_with("our.toml") && all[1].len() > "our.toml".len(), "{all:?}");
    assert!(rules("x/ibm/A.cbl").is_empty());
    assert!(rules("x/mf/A.cbl")[0].ends_with("mf.toml"));
}

#[test]
fn project_of_a_file() {
    let f = Folder::new("root-of", &[("cobaltite.toml", b""), ("a/b/P.cbl", b""), ("c/cobaltite.toml", b""), ("c/d/Q.cbl", b"")]);
    for (file, root) in [("a/b/P.cbl", ""), ("a/GONE.cbl", ""), ("c/d/Q.cbl", "c"), ("c", "")] {
        let found = root_of(&f.0.join(file)).map(Path::to_path_buf);
        assert_eq!(found, Some(f.0.join(root).components().collect()), "{file}");
    }
    assert_eq!(root_of(Path::new("P.cbl")), None);
}

#[test]
fn programs_which_are_called() {
    use cobaltite_api::{BatchRow, CallEntry, ContainedEntry, FileIndex, FileStatus, Metrics, Place, ProgramEntry};
    let names = ["MAIN.cbl", "a/ONE.cbl", "a/TWO.cbl", "b/TWO.cbl", "b/OTHER.cbl"];
    let files: Vec<(&str, &[u8])> = names.iter().map(|n| (*n, FREE)).collect();
    let f = Folder::new("called", &files);
    let mut w = Workspace::open(&f.0).unwrap();
    let path = |name: &str| f.0.join(name).to_string_lossy().into_owned();
    let mut add = |file: &str, programs: &[(&str, bool)], calls: &[&[&str]]| {
        let entry = |(name, is_nested): &(&str, bool)| ProgramEntry { name: name.to_string(), is_nested: *is_nested, around: Vec::new(), place: Place::default() };
        // The calls of a file go to its own contained programs.
        let contained = |name: &&str| programs.contains(&(*name, true)).then(|| ContainedEntry { name: name.to_string(), around: vec![programs[0].0.to_string()] });
        let call = |c: &&[&str]| CallEntry {
            programs: c.iter().map(|n| n.to_string()).collect(),
            text: String::new(),
            place: Place::default(),
            caller: String::new(),
            caller_around: Vec::new(),
            contained: c.iter().filter_map(contained).collect(),
            unknown: None,
        };
        let row = BatchRow {
            file: path(file),
            name: file.into(),
            dir: String::new(),
            status: FileStatus::Ok,
            errors: 0,
            warnings: 0,
            metrics: Metrics::default(),
            elapsed_ms: 0,
            custom: Vec::new(),
            messages: Vec::new(),
        };
        w.add(FileIndex {
            row,
            lines: 1,
            programs: programs.iter().map(entry).collect(),
            calls: calls.iter().map(call).collect(),
            copies: Vec::new(),
            skipped: Vec::new(),
            tables: Vec::new(),
            names: Vec::new(),
            between: Vec::new(),
            read: Default::default(),
        });
    };
    // INNER is its own, though another file has one; one is only known at run time.
    add("MAIN.cbl", &[("MAIN", false), ("INNER", true)], &[&["ONE"], &["INNER"], &[], &["GONE"]]);
    add("a/ONE.cbl", &[("ONE", false)], &[&["GONE", "TWO"], &["MAIN"]]);
    add("a/TWO.cbl", &[("TWO", false)], &[&["HIDDEN"]]);
    add("b/TWO.cbl", &[("TWO", false)], &[]);
    add("b/OTHER.cbl", &[("OTHER", false), ("INNER", false), ("HIDDEN", true)], &[&["TWO"]]);
    assert_eq!(w.called_from(&path("MAIN.cbl"), &[]), [path("a/ONE.cbl"), path("a/TWO.cbl")]);
    // The one next to it.
    assert_eq!(w.called_from(&path("b/OTHER.cbl"), &[]), [path("b/TWO.cbl")]);
    assert!(w.called_from("not in the index", &[]).is_empty());
    // What was chosen comes along with what it calls, and is not chosen again.
    let also = [path("MAIN.cbl"), path("b/TWO.cbl")];
    assert_eq!(w.called_from(&path("MAIN.cbl"), &also), [path("b/TWO.cbl"), path("a/ONE.cbl")]);
    let unknown = w.unknown_calls(&[path("MAIN.cbl"), path("a/ONE.cbl")]);
    assert_eq!(unknown.iter().map(|(f, _)| f.as_str()).collect::<Vec<_>>(), [path("MAIN.cbl")]);
    // IDX-025: ONE calls INNER as well. The one contained in MAIN, a file already taken, is not that program.
    let mut one = w.index().find(|e| e.row.file == path("a/ONE.cbl")).unwrap().clone();
    one.calls[0].programs = vec!["INNER".to_string()];
    w.add(one);
    assert_eq!(w.called_from(&path("MAIN.cbl"), &[]), [path("a/ONE.cbl"), path("b/OTHER.cbl"), path("b/TWO.cbl")]);
}

/// The extensions of copybooks are set or not: only a list which is set is that of `-ext` of
/// GnuCOBOL, which cobc 3.2.0 tries before its own (see `gnucobol_copybook_extensions` of the
/// parser tests). Without one, those of the default are taken, but not as `-ext`, so that
/// GnuCOBOL does not take X.copy, as cobc 3.2.0 does not. A new project leaves them unset.
#[test]
fn copybook_extensions_set_or_not() {
    let p = Project::new(Path::new("x"), Config::parse("[copybooks]\nexpand = true\n").unwrap()).unwrap();
    let s = p.settings_for(Path::new("x/A.cbl"));
    assert_eq!(s.copybook_extensions, None);
    assert_eq!(s.copybook_extensions_or_default(), ["cpy", "copy"]);
    let p = Project::new(Path::new("x"), Config::parse("[copybooks]\nextensions = [\"inc\"]\n").unwrap()).unwrap();
    assert_eq!(p.settings_for(Path::new("x/A.cbl")).copybook_extensions, Some(vec!["inc".to_string()]));
    let detected = crate::detect::detect(Path::new("none-such-folder"));
    assert_eq!(detected.config.copybooks.extensions, None);
    assert!(detected.text.contains("# extensions = [\"cpy\", \"copy\"]"), "{}", detected.text);
    // Set and unset again.
    let mut c = Config::parse("[copybooks]\npaths = []\n").unwrap();
    c.copybooks.extensions = Some(vec!["inc".into()]);
    let text = update("[copybooks]\npaths = []\n", &c).unwrap();
    assert_eq!(text, "[copybooks]\npaths = []\nextensions = [\"inc\"]\n");
    c.copybooks.extensions = None;
    assert_eq!(update(&text, &c).unwrap(), "[copybooks]\npaths = []\n");
}

/// `[lint]` and the lint of an exception (docs/using/lint.md, Settings): those of the exception come
/// after, so that they win; which IDs are rules is for the linter.
#[test]
fn lint_for_some_files() {
    let text = "[lint]\nrules = { \"lint.flow.go-to\" = \"warning\", \"lint.sql.select-star\" = \"off\" }\n\
                [[override]]\nfiles = \"old/**\"\nlint = { rules = { \"lint.flow.go-to\" = \"off\" } }\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    assert_eq!(p.lint_for(Path::new("x/A.cbl")), [("lint.flow.go-to", "warning"), ("lint.sql.select-star", "off")]);
    assert_eq!(p.lint_for(Path::new("x/old/A.cbl")), [("lint.flow.go-to", "warning"), ("lint.sql.select-star", "off"), ("lint.flow.go-to", "off")]);
    assert!(Config::parse("[lint]\nrule = {}\n").unwrap_err().message.contains("unknown field `rule`"));
    assert_eq!(Project::new(Path::new("x"), Config::default()).unwrap().lint_for(Path::new("x/A.cbl")), []);
}

/// `[unspecified]` and an exception make the policy of a file (docs/unspecified-behaviour.md,
/// "Configuration"); what is not a level, class, code, prefix or name is a mistake of the file.
#[test]
fn unspecified_for_some_files() {
    use cobaltite_rules::unspecified::Level;
    let text = "[unspecified]\ndefault = \"unguaranteed\"\nclasses = { undefined = \"refuse\" }\nrules = { URR = \"measured\" }\n\
                [[override]]\nfiles = \"old/**\"\nunspecified = { default = \"refuse\", rules = { \"unspecified.run.byte-order-mf\" = \"unguaranteed\" } }\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    let pairs = |v: &[(&str, &str)]| v.iter().map(|(k, l)| (k.to_string(), l.to_string())).collect::<Vec<_>>();
    let here = [("default", "unguaranteed"), ("undefined", "refuse"), ("URR", "measured")];
    assert_eq!(p.unspecified_for(Path::new("x/A.cbl")), pairs(&here));
    let old = p.settings_for(Path::new("x/old/A.cbl"));
    assert_eq!(old.unspecified, pairs(&[&here[..], &[("default", "refuse"), ("unspecified.run.byte-order-mf", "unguaranteed")]].concat()));
    // The rules of the settings carry the policy, for every caller of rules_of.
    let policy = &rules_of(&old).unwrap().unspecified;
    assert_eq!((policy.project.default, policy.project.rules.get("URR"), policy.project.rules.get("URR035")), (Some(Level::Refuse), Some(&Level::Measured), Some(&Level::Unguaranteed)));
    assert_eq!(rules_of(&p.settings_for(Path::new("x/A.cbl"))).unwrap().unspecified.project.default, Some(Level::Unguaranteed));
    let wrong = ParserSettings { unspecified: pairs(&[("URR035", "sometimes")]), ..Default::default() };
    assert!(rules_of(&wrong).unwrap_err().contains("[unspecified]"));
    for wrong in ["default = \"maybe\"", "classes = { odd = \"refuse\" }", "rules = { UZZ = \"refuse\" }", "rules = { unknown = \"refuse\" }", "level = \"refuse\""] {
        assert!(Config::parse(&format!("[unspecified]\n{wrong}\n")).is_err(), "{wrong}");
    }
    // An exception which is wrong is named, by its place and its files.
    let e = Config::parse("[[override]]\nfiles = \"a\"\n[[override]]\nfiles = \"old/**\"\nunspecified = { rules = { URR999 = \"refuse\" } }\n").unwrap_err();
    assert!(e.message.starts_with("[[override]] 2 (files = \"old/**\"): unspecified: "), "{}", e.message);
    // A configuration which did not come through Config::parse is checked as well.
    let mut c = Config::default();
    c.unspecified.default = Some("maybe".into());
    assert!(Project::new(Path::new("x"), c).is_err());
    let mut c = Config::parse("[source]\nstrict = true\n").unwrap();
    c.unspecified.rules.insert("UMQ".into(), "measured".into());
    let changed = update("[source]\nstrict = true\n", &c).unwrap();
    assert_eq!(Config::parse(&changed).unwrap(), c, "{changed}");
}

/// What is changed in `[lint]` is written, and taken away when nothing is left.
#[test]
fn updates_of_lint() {
    let text = "[source]\nstrict = true\n";
    let mut c = Config::parse(text).unwrap();
    c.lint.rules.insert("lint.flow.alter".into(), "error".into());
    let changed = update(text, &c).unwrap();
    assert_eq!(Config::parse(&changed).unwrap(), c, "{changed}");
    assert_eq!(update(&changed, &c).unwrap(), changed);
    assert_eq!(update(&changed, &Config::parse(text).unwrap()).unwrap(), text);
}

/// The options of the rules of the linter: `[lint]` and an exception (docs/using/lint.md, Settings).
#[test]
fn lint_options_for_some_files() {
    let text = "[lint]\noptions = { \"lint.size.paragraph\" = { max-lines = 60 } }\n\
                [[override]]\nfiles = \"old/**\"\nlint = { options = { \"lint.size.paragraph\" = { max-lines = 10 }, \"lint.style.magic-number\" = { allowed = [2, 10] } } }\n\
                [[override]]\nfiles = \"off/**\"\nlint = { options = { \"lint.style.magic-number\" = { allowed = [] } } }\n";
    let p = Project::new(Path::new("x"), Config::parse(text).unwrap()).unwrap();
    assert_eq!(p.lint_options_for(Path::new("x/A.cbl")), [("lint.size.paragraph", "max-lines", &LintValue::Int(60))]);
    assert_eq!(
        p.lint_options_for(Path::new("x/old/A.cbl")),
        [("lint.size.paragraph", "max-lines", &LintValue::Int(60)), ("lint.size.paragraph", "max-lines", &LintValue::Int(10)), ("lint.style.magic-number", "allowed", &LintValue::Ints(vec![2, 10]))]
    );
    assert_eq!(p.lint_options_for(Path::new("x/off/A.cbl")), [("lint.size.paragraph", "max-lines", &LintValue::Int(60)), ("lint.style.magic-number", "allowed", &LintValue::Ints(vec![]))]);
    assert!(Config::parse("[lint.options.\"lint.size.paragraph\"]\nmax-lines = \"x\"\n").is_ok());
    assert!(Config::parse("[lint]\noptions = \"x\"\n").unwrap_err().message.contains("invalid type"));
}

/// Options in `[lint]` are written by update, and kept.
#[test]
fn updates_of_lint_options() {
    let text = "[source]\nstrict = true\n";
    let mut c = Config::parse(text).unwrap();
    c.lint.options.insert("lint.size.paragraph".into(), [("max-lines".to_string(), LintValue::Int(60))].into_iter().collect());
    let changed = update(text, &c).unwrap();
    assert_eq!(Config::parse(&changed).unwrap(), c, "{changed}");
    assert!(changed.contains("max-lines = 60"), "{changed}");
    assert_eq!(update(&changed, &c).unwrap(), changed);
    assert_eq!(update(&changed, &Config::parse(text).unwrap()).unwrap(), text);
}

/// PREPROCESS(cobsql) of Micro Focus makes the precompiler of Oracle, Pro*COBOL, run (qfm1742952511753), so it
/// chooses `sql` Oracle before the file is parsed: from `$SET` at the start of the file, in fixed and in free
/// format, and from the directives of the project, which come first (GUID-BC811861 of Visual COBOL 8.0). The
/// options between END-C and ENDP are the lowest level of the options for Pro*COBOL, below those of the project
/// and the command line. Not from a `$SET` after the start, nor in a copybook, nor for another dialect.
#[test]
fn cobsql_chooses_pro_cobol() {
    let set = |line: &str| format!("      $SET {line}\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n").into_bytes();
    let cobsql = set("P(cobsql) CSQLT=ORA END-C MODE=ANSI ENDP");
    let free = b"$SET P(cobsql) END-C END_OF_FETCH=100 ENDP\nIDENTIFICATION DIVISION.\nPROGRAM-ID. A.\n".to_vec();
    let later = b"       IDENTIFICATION DIVISION.\n      $SET P(cobsql) END-C ENDP\n       PROGRAM-ID. A.\n".to_vec();
    let copied = b"       COPY C.\n       IDENTIFICATION DIVISION.\n".to_vec();
    let f = Folder::new(
        "cobsql",
        &[("a.cbl", &cobsql), ("free/a.cbl", &free), ("later.cbl", &later), ("copied.cbl", &copied), ("C.cpy", &set("P(cobsql) END-C ENDP")), ("plain.cbl", FIXED)],
    );
    let text = "[source]\ndialect = \"mf\"\nsql = \"oracle\"\nprecompiler-options = [\"END_OF_FETCH=1403\"]\n[[override]]\nfiles = \"free/**\"\nformat = \"free\"\nprecompiler-options = []\n";
    let p = Project::new(&f.0, Config::parse(text).unwrap()).unwrap();
    let s = p.settings_for(&f.0.join("a.cbl"));
    assert_eq!((s.sql, s.precompiler_options), (SqlPrecompiler::Oracle, vec![vec!["MODE=ANSI".to_string()], vec!["END_OF_FETCH=1403".to_string()]]));
    let s = p.settings_with(&f.0.join("free/a.cbl"), &["MODE=ANSI".to_string()]);
    assert_eq!((s.sql, s.format, s.precompiler_options), (SqlPrecompiler::Oracle, SourceFormat::Free, vec![vec!["END_OF_FETCH=100".to_string()], vec![], vec!["MODE=ANSI".to_string()]]));
    let none = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\n").unwrap()).unwrap();
    assert_eq!(none.settings_for(&f.0.join("a.cbl")).sql, SqlPrecompiler::Oracle);
    for file in ["later.cbl", "copied.cbl", "plain.cbl"] {
        assert_eq!(none.settings_for(&f.0.join(file)).sql, SqlPrecompiler::None, "{file}");
        assert_eq!(p.settings_for(&f.0.join(file)).precompiler_options, [vec!["END_OF_FETCH=1403".to_string()]], "{file}");
    }
    // From the directives of the project, for every file.
    let outside = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\ndirectives = [\"P(cobsql) END-C MODE=ORACLE ENDP\"]\n").unwrap()).unwrap();
    let s = outside.settings_for(&f.0.join("plain.cbl"));
    assert_eq!((s.sql, s.precompiler_options), (SqlPrecompiler::Oracle, vec![vec!["MODE=ORACLE".to_string()], vec![]]));
    // Only Micro Focus has the directive.
    let ibm = Project::new(&f.0, Config::parse("[source]\ndialect = \"ibm\"\n").unwrap()).unwrap();
    assert_eq!(ibm.settings_for(&f.0.join("a.cbl")).sql, SqlPrecompiler::None);
}

/// What cannot be taken with PREPROCESS(cobsql): another precompiler in `sql` (not `none`, the default), and an option for Pro*COBOL named both there and in the project or
/// on the command line, as which of them counts is not told (qfm1742952511753). The settings are then those of the
/// configuration with the reason in `refused`, with which no file is read (cobaltite_backend::session::options).
#[test]
fn cobsql_conflicts() {
    let source = b"      $SET P(cobsql) END-C MODE=ANSI DEFINE=X ENDP\n       IDENTIFICATION DIVISION.\n".to_vec();
    let f = Folder::new("cobsql-conflicts", &[("a.cbl", &source)]);
    let project = |text: &str| Project::new(&f.0, Config::parse(&format!("[source]\ndialect = \"mf\"\n{text}")).unwrap()).unwrap();
    let file = f.0.join("a.cbl");
    let refused = |p: &Project, command_line: &[String]| p.settings_with(&file, command_line).refused;
    let db2 = project("sql = \"db2\"\n");
    assert!(refused(&db2, &[])[0].contains("sql = Db2 and PREPROCESS(cobsql)"));
    assert_eq!(db2.settings_for(&file).sql, SqlPrecompiler::Db2);
    // `sql = "none"` is the default, which a proposed cobaltite.toml writes too (detect), so it is no other one.
    for text in ["", "sql = \"none\"\n", "[[override]]\nfiles = \"*.cbl\"\nsql = \"none\"\n"] {
        let s = project(text).settings_for(&file);
        assert_eq!((s.sql, s.refused), (SqlPrecompiler::Oracle, vec![]), "{text}");
    }
    let twice = project("sql = \"oracle\"\nprecompiler-options = [\"mode=oracle\"]\n");
    assert!(refused(&twice, &[])[0].contains("the option MODE of Pro*COBOL"));
    assert_eq!(twice.settings_for(&file).precompiler_options, [vec!["mode=oracle".to_string()]]);
    let plain = project("sql = \"oracle\"\n");
    assert!(refused(&plain, &["MODE=ORACLE".to_string()])[0].contains("MODE"));
    let s = plain.settings_with(&file, &["DEFINE=Y".to_string()]);
    assert_eq!((s.precompiler_options.len(), s.refused), (3, vec![]));
}

/// SOURCEFORMAT of the directives of the project, which come before the source (GUID-BC811861 of Visual COBOL
/// 8.0), tells how its first lines are read: a `$SET` in column 1 of free format (qfm1742952511753).
#[test]
fn cobsql_in_free_format_by_directives() {
    let source = b"$SET P(cobsql) END-C MODE=ANSI ENDP\nIDENTIFICATION DIVISION.\n".to_vec();
    let f = Folder::new("cobsql-free", &[("a.cbl", &source)]);
    let free = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\ndirectives = [\"SOURCEFORMAT\\\"FREE\\\"\"]\n").unwrap()).unwrap();
    let s = free.settings_for(&f.0.join("a.cbl"));
    assert_eq!((s.sql, s.precompiler_options), (SqlPrecompiler::Oracle, vec![vec!["MODE=ANSI".to_string()], vec![]]));
    let fixed = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\n").unwrap()).unwrap();
    assert_eq!(fixed.settings_for(&f.0.join("a.cbl")).sql, SqlPrecompiler::None);
}

/// The language server gives the settings the text of the editor (`settings_of_text`), so that a `$SET P(cobsql)`
/// added or removed there and not saved yet chooses Pro*COBOL or not at once (qfm1742952511753). Its lines are
/// taken as the bytes which they have in the encoding in which the file is read, as columns are bytes
/// (HHBUCHCOMP08 of Visual COBOL 11.0): that of its `[[override]]`, UTF-8 where the saved file has the byte order
/// mark of UTF-8 (GUID-8D8BB85B). A character whose bytes are not known is refused only where it changes what is
/// found: in columns 1 to 6, and in a line of directives up to column 72; not in a comment line, after column 72,
/// or in a file without directives. A character which two codes of the same length stand for is taken.
#[test]
fn cobsql_of_unsaved_text() {
    let set = "      $SET P(cobsql) END-C MODE=ANSI ENDP\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n";
    let plain = std::str::from_utf8(FIXED).unwrap();
    let f = Folder::new("cobsql-unsaved", &[("saved.cbl", set.as_bytes()), ("plain.cbl", FIXED)]);
    let (saved, unsaved) = (f.0.join("saved.cbl"), f.0.join("plain.cbl"));
    let p = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\n").unwrap()).unwrap();
    // Added in the editor.
    let s = p.settings_of_text(&unsaved, set);
    assert_eq!((s.sql, s.precompiler_options, s.refused), (SqlPrecompiler::Oracle, vec![vec!["MODE=ANSI".to_string()], vec![]], vec![]));
    assert_eq!(p.settings_for(&unsaved).sql, SqlPrecompiler::None);
    // Taken out in the editor.
    assert_eq!(p.settings_of_text(&saved, plain).sql, SqlPrecompiler::None);
    assert_eq!(p.settings_for(&saved).sql, SqlPrecompiler::Oracle);
    // Never saved.
    assert_eq!(p.settings_of_text(&f.0.join("new.cbl"), set).sql, SqlPrecompiler::Oracle);
    // What cannot be taken is refused for the text as for the file.
    let db2 = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\nsql = \"db2\"\n").unwrap()).unwrap();
    assert!(db2.settings_of_text(&unsaved, set).refused[0].contains("sql = Db2 and PREPROCESS(cobsql)"));
    assert_eq!(db2.settings_of_text(&saved, plain).refused, Vec::<String>::new());

    // Shift_JIS: U+FFFD, which an editor shows for bytes which are no character, has no bytes; nor has 😀.
    let sjis = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\nencoding = \"Shift_JIS\"\n").unwrap()).unwrap();
    let refused = |text: &str| sjis.settings_of_text(&unsaved, text).refused;
    let chosen = |text: &str| {
        let s = sjis.settings_of_text(&unsaved, text);
        (s.sql, s.refused)
    };
    let bad = "      $SET P(cobsql) END-C DEFINE=\u{FFFD} ENDP\n       IDENTIFICATION DIVISION.\n";
    let why = refused(bad);
    assert!(why[0].contains("line 1: the character U+FFFD of the text in the editor stands for bytes which are no character of Shift_JIS, in a line of directives"), "{why:?}");
    let why = refused(&format!("12😀456{}", &set[6..]));
    assert!(why[0].contains("line 1: the character U+1F600 of the text in the editor is not written by the encoder of Shift_JIS, as the encoding does not have it or only reads it, in columns 1 to 6, so that it is not known where column 7 is"), "{why:?}");
    // Where it does not count: after the directives, in a comment line before them, in columns 73 to 80 of a line of
    // directives, in a file without directives.
    assert_eq!(chosen(&format!("{set}      * \u{FFFD}\n")), (SqlPrecompiler::Oracle, vec![]));
    assert_eq!(chosen(&format!("      * \u{FFFD} 売上\n{set}")), (SqlPrecompiler::Oracle, vec![]));
    assert_eq!(chosen(&format!("{:<72}😀\u{FFFD}\n{plain}", "      $SET P(cobsql) END-C ENDP")), (SqlPrecompiler::Oracle, vec![]));
    assert_eq!(chosen(&format!("      * 売上 \u{FFFD}期\n{plain}")), (SqlPrecompiler::None, vec![]));
    assert_eq!(chosen(&format!("      \u{FFFD}IDENTIFICATION DIVISION.\n{plain}")), (SqlPrecompiler::None, vec![]));
    // Ⅰ is X'8754' (NEC row 13) and X'FA4A' (IBM), two bytes each: taken, also in a line of directives.
    assert_eq!(chosen(&format!("      * 売上 Ⅰ期\n{plain}")), (SqlPrecompiler::None, vec![]));
    assert_eq!(chosen(&format!("      * 売上 Ⅰ期\n{set}")), (SqlPrecompiler::Oracle, vec![]));
    assert_eq!(chosen("      $SET P(cobsql) END-C ENDP *> Ⅰ≒∵\n       IDENTIFICATION DIVISION.\n"), (SqlPrecompiler::Oracle, vec![]));

    // あ in columns 71 and 72 of a line of directives in Shift_JIS; in UTF-8 it has three bytes, in columns 71 to 73.
    let line = format!("{:<70}あ\n       IDENTIFICATION DIVISION.\n", "      $SET P(cobsql) END-C ENDP *>");
    let cut = "a character of the line of directives is in both columns 72 and 73";
    let (in_sjis, _, _) = encoding_rs::SHIFT_JIS.encode(&line);
    let marked = [b"\xEF\xBB\xBF".as_slice(), line.as_bytes()].concat();
    let f = Folder::new("cobsql-unsaved-columns", &[("sjis.cbl", &*in_sjis), ("marked.cbl", &marked), ("own/sjis.cbl", &*in_sjis)]);
    let sjis = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\nencoding = \"Shift_JIS\"\n").unwrap()).unwrap();
    let (file, file_marked) = (f.0.join("sjis.cbl"), f.0.join("marked.cbl"));
    // Also where U+FEFF begins the text and not the saved file: it is parsed in the encoding of the file.
    let shown = format!("\u{FEFF}{line}");
    for s in [sjis.settings_for(&file), sjis.settings_of_text(&file, &line), sjis.settings_of_text(&file, &shown), sjis.settings_of_text(&f.0.join("new.cbl"), &shown)] {
        assert_eq!((s.sql, s.refused), (SqlPrecompiler::Oracle, vec![]));
    }
    // With the mark it is UTF-8, saved and in the editor, which shows no mark.
    for s in [sjis.settings_for(&file_marked), sjis.settings_of_text(&file_marked, &line), sjis.settings_of_text(&file_marked, &shown)] {
        assert!(s.refused.first().is_some_and(|r| r.contains(cut)), "{:?}", s.refused);
    }
    let utf8 = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\n").unwrap()).unwrap();
    assert!(utf8.settings_of_text(&file, &line).refused[0].contains(cut));
    assert!(utf8.settings_for(&file).refused[0].contains("no character of UTF-8"));
    // The encoding of its `[[override]]`, saved and in the editor.
    let own = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\n[[override]]\nfiles = \"own/**\"\nencoding = \"Shift_JIS\"\n").unwrap()).unwrap();
    for s in [own.settings_for(&f.0.join("own/sjis.cbl")), own.settings_of_text(&f.0.join("own/sjis.cbl"), &line)] {
        assert_eq!((s.sql, s.refused), (SqlPrecompiler::Oracle, vec![]));
    }

    // EUC-JP: a character only in JIS X 0212, which its decoder reads (three bytes) and its encoder does not write,
    // and one both there and in JIS X 0208 (two bytes), whose codes differ in length. Refused in a line of
    // directives, taken in a comment line.
    let euc = encoding_rs::EUC_JP;
    let one = |b: &[u8]| {
        let text = euc.decode_without_bom_handling_and_without_replacement(b)?;
        let mut chars = text.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => Some(c),
            _ => None,
        }
    };
    let x0212: Vec<char> = (0xA1..=0xFEu8).flat_map(|b| (0xA1..=0xFEu8).map(move |c| [0x8F, b, c])).filter_map(|s| one(&s)).filter(|c| !c.is_ascii()).collect();
    let written = |c: char| !euc.encode(c.encode_utf8(&mut [0; 4])).2;
    let only = *x0212.iter().find(|&&c| !written(c)).unwrap();
    let twice = *x0212.iter().find(|&&c| written(c)).unwrap();
    let in_euc = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\nencoding = \"EUC-JP\"\n").unwrap()).unwrap();
    let new = f.0.join("new.cbl");
    for (c, why) in [(only, "is not written by the encoder of EUC-JP, as the encoding does not have it or only reads it"), (twice, "has codes of different lengths in EUC-JP")] {
        let refused = in_euc.settings_of_text(&new, &format!("      $SET P(cobsql) END-C ENDP *> {c}\n{plain}")).refused;
        let expected = format!("line 1: the character U+{:04X} of the text in the editor {why}, in a line of directives", u32::from(c));
        assert!(refused.first().is_some_and(|r| r.contains(&expected)), "{refused:?}");
        let s = in_euc.settings_of_text(&new, &format!("      * {c}\n{set}"));
        assert_eq!((s.sql, s.refused), (SqlPrecompiler::Oracle, vec![]), "{c}");
    }

    // ISO-2022-JP: a code depends on those before it (ESC $ B before the first kanji, ESC ( B after the last), so
    // that a line is counted as a whole, as the saved file has it. 34 bytes, ESC $ B in columns 35 to 37, then two
    // bytes for each kanji: with 16 the line ends at column 72; with 17 the ESC ( B after them is in columns 72 to
    // 74; with 18 the 18th kanji is in columns 72 and 73, refused as in Shift_JIS, EUC-JP and UTF-8, never as bytes
    // which are no character (the two bytes of a kanji are bytes of ASCII). With one blank more the 18th kanji is in
    // columns 73 and 74: column 72 ends after the 17th, and the line is taken. Counted one character at a time, each
    // kanji would have its own escape sequences, six bytes more.
    let iso = Project::new(&f.0, Config::parse("[source]\ndialect = \"mf\"\nencoding = \"ISO-2022-JP\"\n").unwrap()).unwrap();
    let cut = |what: &str| format!("line 1: {what} of the line of directives is in both columns 72 and 73");
    for (comment, n, refused) in [("*>", 16, None), ("*>", 17, Some(cut("an escape sequence"))), ("*>", 18, Some(cut("a character"))), ("*> ", 18, None)] {
        let line = format!("      $SET P(cobsql) END-C ENDP {comment}{}\n{plain}", "漢".repeat(n));
        let (saved, _, _) = encoding_rs::ISO_2022_JP.encode(&line);
        let d = Folder::new(&format!("cobsql-unsaved-iso-{}-{n}", comment.len()), &[("a.cbl", &*saved)]);
        let file = d.0.join("a.cbl");
        let (on_disk, in_editor) = (iso.settings_for(&file), iso.settings_of_text(&file, &line));
        assert_eq!((on_disk.sql, &on_disk.refused), (in_editor.sql, &in_editor.refused), "{comment} {n}");
        match refused {
            None => assert_eq!((in_editor.sql, in_editor.refused), (SqlPrecompiler::Oracle, vec![]), "{comment} {n}"),
            Some(cut) => assert!(in_editor.refused.first().is_some_and(|r| r.contains(&cut)), "{comment} {n}: {:?}", in_editor.refused),
        }
    }
}

/// Micro Focus has no tab length of a project: a tab is padded to the stops of SOURCETABSTOP from outside the
/// source, every 8 columns without it, and is one column with NO-SOURCETABSTOP (HRCDRHCDIRCE of Visual COBOL
/// 11.0). With the dialect `mf` a `tab-length` which is not set is that; one which differs, also in an
/// override, and any `tab-stops` are refused, never ignored; one which is the same is taken. Other dialects
/// keep theirs.
#[test]
fn micro_focus_tabs_are_those_of_sourcetabstop_hrcdrhcdirce() {
    // Rules of Micro Focus, but with the syntax of IBM.
    let ibm_syntax = b"format = 1\nname = \"ibm-syntax\"\nextends = [\"MF\"]\nsyntax = \"IBM\"\n";
    let f = Folder::new("mf-tabs", &[("a.cbl", FIXED), ("cobol.dir", b"SOURCETABSTOP\"3\"\n"), ("ibm-syntax.toml", ibm_syntax)]);
    let file = f.0.join("a.cbl");
    let settings = |text: &str| Project::new(&f.0, Config::parse(text).unwrap()).unwrap().settings_for(&file);
    let taken = |text: &str| {
        let s = settings(text);
        assert_eq!(s.refused, Vec::<String>::new(), "{text}");
        s.tab_length
    };
    // Not set: that of SOURCETABSTOP, from cobol.dir or from the directives of the project after it.
    assert_eq!(taken("[source]\ndialect = \"mf\"\n"), 3);
    assert_eq!(taken("[source]\ndialect = \"mf\"\ndirectives = [\"SOURCETABSTOP\\\"4\\\"\"]\n"), 4);
    assert_eq!(taken("[source]\ndialect = \"mf\"\ndirectives = [\"NOSOURCETABSTOP\"]\n"), 1);
    // The same is taken.
    assert_eq!(taken("[source]\ndialect = \"mf\"\ntab-length = 3\n"), 3);
    let refused = |text: &str| settings(text).refused.first().cloned().unwrap_or_default();
    for (text, given) in [
        ("[source]\ndialect = \"mf\"\ntab-length = 8\n", "tab-length = 8 in cobaltite.toml:"),
        ("[source]\ndialect = \"mf\"\ntab-stops = [7, 11]\n", "tab-stops in cobaltite.toml:"),
        ("[source]\ndialect = \"mf\"\ntab-length = 4\ntab-stops = [7]\n", "tab-length = 4 and tab-stops in cobaltite.toml:"),
        ("[source]\ndialect = \"mf\"\n[[override]]\nfiles = \"*.cbl\"\ntab-length = 4\n", "tab-length = 4 in cobaltite.toml:"),
        // That of [source] is for this file too.
        ("[source]\ntab-length = 4\n[[override]]\nfiles = \"*.cbl\"\ndialect = \"mf\"\n", "tab-length = 4 in cobaltite.toml:"),
    ] {
        let why = refused(text);
        assert!(why.starts_with(given) && why.contains("SOURCETABSTOP (HRCDRHCDIRCE), here every 3 columns"), "{text}: {why}");
    }
    // Other dialects: the tab length of the project, 8 if it is not set.
    assert_eq!(taken("[source]\ndialect = \"ibm\"\n"), 8);
    assert_eq!(taken("[source]\ndialect = \"ibm\"\ntab-length = 4\ntab-stops = [7]\n"), 4);
    // By the syntax, which the rules may name, as the backend reads (cobaltite_backend::session::syntax_of,
    // through crate::syntax_of): rules with another one than that of Micro Focus keep the tab length with the
    // dialect `mf`, and rules with that of Micro Focus take it with another dialect, whose directives from
    // outside are none, so the stops are every 8 columns.
    for rules in ["rules = [\"IBM\"]", "rules = [\"ibm-syntax.toml\"]", "syntax = \"IBM\""] {
        assert_eq!(taken(&format!("[source]\ndialect = \"mf\"\n{rules}\n")), 8, "{rules}");
        assert_eq!(taken(&format!("[source]\ndialect = \"mf\"\n{rules}\ntab-length = 4\ntab-stops = [7]\n")), 4, "{rules}");
    }
    assert_eq!(taken("[source]\ndialect = \"ibm\"\nrules = [\"MF\"]\n"), 8);
    let why = refused("[source]\ndialect = \"ibm\"\nrules = [\"MF\"]\ntab-length = 4\n");
    assert!(why.starts_with("tab-length = 4 in cobaltite.toml:") && why.contains("here every 8 columns"), "{why}");
    // Not set, it is not written either.
    assert!(!update("", &Config::parse("[source]\ndialect = \"mf\"\n").unwrap()).unwrap().contains("tab-length"));
}

/// Copybooks and members are read in the encoding which an `[[override]]` gives them by their own paths, the last
/// one which has the path winning; one which none has, or whose encoding is that of the program, is read in the
/// program's. Micro Focus reads the files of a compilation in one SOURCE-ENCODING, which a byte order mark of a
/// file overrides (GUID-8D8BB85B of Visual COBOL 11.0).
#[test]
fn copybooks_in_encodings_of_their_own_guid_8d8bb85b() {
    let toml = b"[source]\nencoding = \"UTF-8\"\n[copybooks]\npaths = [\"copy\"]\n\
                 [[override]]\nfiles = \"copy/**\"\nencoding = \"Shift_JIS\"\n\
                 [[override]]\nfiles = \"copy/euc/*.cpy\"\nencoding = \"EUC-JP\"\n\
                 [[override]]\nfiles = \"sjis/*.cbl\"\nencoding = \"sjis\"\n";
    let f = Folder::new("file-encodings", &[("cobaltite.toml", toml), ("P.cbl", FIXED), ("sjis/Q.cbl", FIXED), ("copy/A.cpy", b""), ("copy/euc/B.cpy", b"")]);
    let p = Project::open(&f.0).unwrap();
    assert!(!p.is_detected());
    let s = p.settings_for(&f.0.join("P.cbl"));
    assert_eq!(s.file_encodings.len(), 3);
    let own = file_encodings(&s).unwrap().expect("some");
    assert_eq!(own(&f.0.join("copy/A.cpy")).as_deref(), Some("Shift_JIS"));
    assert_eq!(own(&f.0.join("copy/euc/B.cpy")).as_deref(), Some("EUC-JP"), "the last one wins");
    assert_eq!(own(&f.0.join("P.cbl")), None, "no override for it");
    assert_eq!(own(&std::env::temp_dir().join("elsewhere.cpy")), None, "outside of the project");
    // For a program in Shift_JIS (by another label), its copybooks in Shift_JIS have none of their own.
    let q = p.settings_for(&f.0.join("sjis/Q.cbl"));
    assert_eq!(q.encoding, "sjis");
    let own = file_encodings(&q).unwrap().expect("some");
    assert_eq!(own(&f.0.join("copy/A.cpy")), None);
    assert_eq!(own(&f.0.join("copy/euc/B.cpy")).as_deref(), Some("EUC-JP"));
    // What the cobaltite.toml gives a file, which --encoding does not change.
    assert_eq!(p.gives_encoding(&f.0.join("P.cbl")).as_deref(), Some("UTF-8"));
    assert_eq!(p.gives_encoding(&f.0.join("sjis/Q.cbl")).as_deref(), Some("sjis"));
    // Without any, nothing to look up.
    assert!(file_encodings(&ParserSettings::default()).unwrap().is_none());
}

#[test]
fn names_of_the_same_encoding() {
    assert!(same_encoding("", "UTF-8"));
    assert!(same_encoding("utf8", "UTF-8"));
    assert!(same_encoding("Shift_JIS", "sjis"));
    assert!(same_encoding("shift-jis", "SHIFT_JIS"));
    assert!(same_encoding("EUC-JP", "euc-jp"));
    assert!(!same_encoding("Shift_JIS", "EUC-JP"));
    assert!(!same_encoding("Shift_JIS", ""));
    // Latin-1 is read as itself, not as windows-1252 (cobaltite_core::util).
    assert!(same_encoding("latin1", "ISO-8859-1"));
    assert!(!same_encoding("latin1", "windows-1252"));
    assert!(!same_encoding("US-ASCII", "windows-1252"));
}

/// Without a `cobaltite.toml` the encoding is only guessed (crate::detect), so it gives none to keep against
/// --encoding.
#[test]
fn a_detected_project_gives_no_encoding() {
    let f = Folder::new("detected-encoding", &[("P.cbl", FIXED)]);
    let p = Project::open(&f.0).unwrap();
    assert!(p.is_detected());
    assert_eq!(p.config().source.encoding, "UTF-8");
    assert_eq!(p.gives_encoding(&f.0.join("P.cbl")), None);
    let g = Folder::new("given-encoding", &[("P.cbl", FIXED), ("cobaltite.toml", b"[source]\nformat = \"fixed\"\n")]);
    assert_eq!(Project::open(&g.0).unwrap().gives_encoding(&g.0.join("P.cbl")), None, "empty");
}
