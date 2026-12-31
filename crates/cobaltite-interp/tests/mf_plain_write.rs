//! FILES-1380: whether the description of a file of Micro Focus makes a WRITE without ADVANCING write the record area alone beside one with it is found
//! twice: by the lowering, `ir::File::plain_write`, over the whole description, and by the remark FIL003, `Program::writes_area_alone` of
//! cobaltite-semantics, by a shorter list. Both have to be the same for each file (HRLHLHPDFC0E; system-reference-2-54 of COBOL for UNIX 5.0;
//! design/files.md, "The remark FIL003").

use std::sync::Arc;

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::{Platform, Rules};
use cobaltite_runtime::files::PlainRecord;
use cobaltite_semantics::{Dialect, Model, Options};

/// What both make of the files of a program: its name, that of the file, what the remark finds, and what the lowering does.
type Compared = Vec<(String, String, bool, bool)>;

struct Case<'a> {
    source: &'a str,
    syntax: &'a str,
    platform: Platform,
    /// The points of behaviour no manual settles which are accepted.
    levels: Vec<String>,
}

impl Case<'_> {
    fn model(&self) -> Model {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() }).unwrap();
        let results = parser.parse_string(self.source);
        assert!(results.valid, "{:?}\n{}", results.errors, self.source);
        let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = Some(self.platform);
        rules.syntax = Some(self.syntax.to_string());
        for level in &self.levels {
            rules.unspecified.take(level).unwrap();
        }
        cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: Arc::new(rules), ..Options::of(Dialect::MicroFocus) })
    }

    /// The files which are no sort files, each with both answers, or why the lowering refuses the program.
    fn compared(&self) -> Result<Compared, String> {
        let model = self.model();
        let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>().join("\n"))?;
        // What was lowered stands in the order of the model, without the prototypes: a method has no name there.
        let programs: Vec<_> = model.programs.iter().filter(|p| !p.is_prototype()).collect();
        assert_eq!(lowered.len(), programs.len(), "{}", self.source);
        let mut all = Vec::new();
        for (p, q) in programs.iter().zip(&lowered) {
            for f in p.files.iter().filter(|f| !f.is_sort_file) {
                let mut same = q.files.iter().filter(|g| g.outer.is_none() && g.name.eq_ignore_ascii_case(&f.name));
                let (Some(g), None) = (same.next(), same.next()) else { panic!("{} of {} is not once in what was lowered:\n{}", f.name, q.name, self.source) };
                all.push((q.name.clone(), f.name.clone(), p.writes_area_alone(f), g.plain_write == PlainRecord::WholeArea));
            }
        }
        Ok(all)
    }
}

/// A program with one file, which it only opens: the lowering takes no phrase for some kinds of file. `clauses` are those of SELECT behind ASSIGN TO.
fn program(set: &str, clauses: &str, description: &str, records: &str) -> String {
    format!(
        "{set}\nidentification division.\nprogram-id. t.\nenvironment division.\ninput-output section.\nfile-control.\nselect f assign to {clauses}.\n\
         data division.\nfile section.\nfd f {description}.\n{records}\nworking-storage section.\n01 w pic x(20) value \"o.dat\".\n01 n pic 9 value 2.\n\
         01 m pic 9(4) value 1.\nprocedure division.\nopen output f\nclose f\nstop run.\n"
    )
}

/// A class whose method m1 has the file.
fn in_a_method(description: &str) -> String {
    format!(
        "identification division.\nprogram-id. t.\nenvironment division.\nclass-control.\nC is class \"c\".\ndata division.\nworking-storage section.\n\
         01 o object reference.\nprocedure division.\ninvoke C \"new\" returning o\ninvoke o \"m1\"\nstop run.\nend program t.\n\
         class-id. C inherits from base.\nenvironment division.\nclass-control.\nbase is class \"base\"\nC is class \"c\".\nobject.\nmethod-id. \"m1\".\n\
         environment division.\ninput-output section.\nfile-control.\nselect g assign to \"g.dat\".\ndata division.\nfile section.\nfd g {description}.\n\
         01 r pic x(4).\nprocedure division.\nopen output g\nwrite r\nclose g\nexit method.\nend method \"m1\".\nend object.\nend class C.\n"
    )
}

const R: &str = "01 r pic x(4).";
const DEPENDING: &str = "01 r. 02 r1 pic x(2). 02 g. 03 t pic x occurs 1 to 4 depending on n.";
const DISK: &str = "\"o.dat\"";

#[test]
fn semantics_and_ir_agree_on_plain_write_hrlhlhpdfc0e() {
    let organized = |o: &str| format!("{DISK} {o}");
    let (plain, sequential, record, binary) = ("", "organization sequential", "organization record sequential", "organization binary sequential");
    let line = "organization line sequential";
    let mut table: Vec<(String, &str, &str, bool)> = Vec::new();
    let mut add = |source: String, syntax: &'static str, level: &'static str, expected: bool| table.push((source, syntax, level, expected));
    // Each ORGANIZATION with each directive which can change it.
    for (set, level, expected) in [
        ("", "", [true, true, true, true]),
        ("$set sequential\"line\"", "", [false, false, true, true]),
        ("$set rm", "", [false, false, true, true]),
        ("$set rm\"ansi\"", "", [true, true, true, false]),
        ("$set sequential\"advancing\"", "UFI054", [false, false, true, true]),
    ] {
        for (organization, expected) in [plain, sequential, record, binary].into_iter().zip(expected) {
            add(program(set, &organized(organization), "", R), "MF", level, expected);
        }
        add(program(set, &organized(line), "", R), "MF", level, false);
    }
    add(program("", &organized("organization indexed access sequential record key r"), "", R), "MF", "", false);
    add(program("", &organized("organization relative access sequential relative key m"), "", R), "MF", "", false);
    // The words of ASSIGN.
    for (assign, expected) in [
        ("printer \"o.dat\"", false),
        ("printer", false),
        ("printer-1", false),
        ("line advancing file \"o.dat\"", false),
        ("external line advancing file odat", false),
        ("keyboard \"o.dat\"", true),
        ("display \"o.dat\"", true),
        ("disk", true),
        ("disk \"o.dat\"", true),
        ("disk from w", true),
        ("file \"o.dat\"", true),
        ("w", true),
        ("dynamic w", true),
        ("external odat", true),
        // The name is no part of the description.
        ("\"/dev/stdout\"", true),
        ("\"LPT1\"", true),
    ] {
        add(program("", assign, "", R), "MF", "", expected);
    }
    for syntax in ["MF:OC-4.1", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:SX-5.0"] {
        for assign in ["keyboard \"o.dat\"", "display \"o.dat\"", "display \"o.dat\" organization record sequential"] {
            add(program("", assign, "", R), syntax, "UFI029", false);
        }
        add(program("", DISK, "", R), syntax, "", true);
    }
    for syntax in ["MF:COBOL-3.2", "MF:NE-5.1", "MF:VC-2.3-U2"] {
        add(program("", "display \"o.dat\"", "", R), syntax, "", true);
    }
    // The format of the records, and what the file is written for.
    let second = format!("{R}\n{}", DEPENDING.replacen("01 r.", "01 r2.", 1));
    for (set, description, records, expected) in [
        ("", "recording mode f", R, true),
        ("", "recording mode f", DEPENDING, true),
        ("", "recording mode is fixed", DEPENDING, true),
        ("", "recording mode v", R, false),
        ("", "recording mode is variable", R, false),
        ("", "record is varying in size from 2 to 4 characters", R, false),
        ("", "record contains 2 to 4", "01 r pic x(4). 01 r2 pic x(2).", true),
        ("", "", "01 r pic x(4). 01 r2 pic x(8).", true),
        ("", "", DEPENDING, false),
        ("", "", &second, false),
        ("", "linage is 10", R, false),
        ("", "external", R, true),
        ("", "global", R, true),
        ("$set recmode\"f\"", "", R, true),
        ("$set recmode\"v\"", "", R, false),
        ("$set recmode\"osvs\"", "", R, false),
        ("$set recmode\"rmcobol\"", "", R, false),
        ("$set charset\"ebcdic\"", "", R, false),
        ("$set dialect\"entcobol\" sourceformat\"free\"", "", R, false),
    ] {
        add(program(set, DISK, description, records), "MF", "", expected);
    }
    let report = program("", DISK, "report is rr", "").replace("procedure division.", "report section.\nrd rr.\n01 d type detail line plus 1. 02 column 1 pic x value \"x\".\nprocedure division.");
    add(report, "MF", "", false);
    let translated = program("", DISK, "code-set is a", R).replacen("environment division.\n", "environment division.\nconfiguration section.\nspecial-names. alphabet a is standard-1.\n", 1);
    add(translated, "MF", "", true);
    add(in_a_method(""), "MF", "", true);
    add(in_a_method("recording mode v"), "MF", "", false);
    for (source, syntax, level, expected) in &table {
        let levels = if level.is_empty() { Vec::new() } else { vec![format!("{level}=unguaranteed")] };
        let compared = Case { source, syntax, platform: Platform::Unix, levels }.compared().unwrap_or_else(|e| panic!("{syntax}: {e}\n{source}"));
        let answers: Vec<(bool, bool)> = compared.iter().map(|c| (c.2, c.3)).collect();
        assert_eq!(answers, [(*expected, *expected)], "FIL003 and the lowering, {syntax}\n{source}");
    }
    assert_eq!(table.len(), 85);
    // A sort file, which no WRITE can name.
    let sort = program("", DISK, "", R).replace("fd f", "sd f");
    let model = Case { source: &sort, syntax: "MF", platform: Platform::Unix, levels: Vec::new() }.model();
    let file = &model.programs[0].files[0];
    assert!(file.is_sort_file && !model.programs[0].writes_area_alone(file));
    // DIALECT"RM": the lowering refuses the program.
    for set in ["$set dialect\"rm\"", "$set dialect\"rm\" recmode\"f\""] {
        let rm = program(set, &organized(record), "", R);
        let case = Case { source: &rm, syntax: "MF", platform: Platform::Unix, levels: Vec::new() };
        let model = case.model();
        assert!(!model.programs[0].writes_area_alone(&model.programs[0].files[0]), "{set}");
        assert!(case.compared().unwrap_err().contains("running a program with DIALECT\"RM\""), "{set}");
    }
}

/// A case whose file the two find different: RECORD CONTAINS with a constant for its number. The remark takes it as RECORD CONTAINS, which leaves the
/// file with records of fixed format (HRLHLHPDFB02). The lowering knows numbers only, and makes a file with records of variable length of it: a defect there,
/// not yet corrected. Who corrects it takes the case out here.
const KNOWN: &[(&str, bool, bool)] = &[("FILES-1090", true, false)];

/// The programs of Micro Focus among the cases of files, which have files of all kinds. One which `run` executes has to be lowered.
#[test]
fn semantics_and_ir_agree_on_the_cases_of_files_hrlhlhpdfc0e() {
    // Read when the test runs, as `three_ways` takes the text of include_str! as programs of this test.
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/cobaltite-cli/tests/file_cases.txt");
    let text = std::fs::read_to_string(file).unwrap().replace("\r\n", "\n");
    let (mut files, mut whole, mut programs, mut refused) = (0, 0, 0, 0);
    let (mut wrong, mut known) = (Vec::new(), Vec::new());
    for case in text.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (facts, rest) = rest.split_once('\n').unwrap();
        let facts: Vec<&str> = facts.strip_prefix("--- ").unwrap().split(' ').collect();
        let fact = |name: &str| facts[facts.iter().position(|f| *f == name).unwrap() + 1];
        let (before, rest) = rest.split_once("--- source\n").unwrap();
        let source = rest.split_once("--- out\n").unwrap().0;
        if fact("dialect") != "MF" || before.lines().any(|l| l.starts_with("--- args ")) {
            continue;
        }
        let levels = before.lines().filter_map(|l| l.strip_prefix("--- unguaranteed ")).map(|c| format!("{c}=unguaranteed")).collect();
        let platform = if before.lines().any(|l| l == "--- platform windows") { Platform::Windows } else { Platform::Unix };
        match (Case { source, syntax: "MF", platform, levels }.compared(), fact("status") == "0" && fact("run") == "yes") {
            (Ok(all), _) => {
                programs += 1;
                files += all.len();
                whole += all.iter().filter(|c| c.3).count();
                for c in all.iter().filter(|c| c.2 != c.3) {
                    let one = (title.split(' ').next().unwrap(), c.2, c.3);
                    if KNOWN.contains(&one) { known.push(one) } else { wrong.push(format!("{title}: {c:?}")) }
                }
            }
            (Err(why), true) => wrong.push(format!("{title}: refused: {why}")),
            (Err(_), false) => refused += 1,
        }
    }
    println!("{files} files of {programs} programs, {whole} with the record area alone; {refused} programs are refused");
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(known, KNOWN, "known differences");
    assert!(files > 800 && whole > 300 && files - whole > 300, "{files} files, {whole}");
}
