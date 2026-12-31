//! The programs which find the rules of a compiler (`crates/cobaltite-rules/probe`), executed with the
//! rules of Micro Focus: each has to display the value which `rules/MF-run.toml` has, or be refused
//! where that rule is not known. All in one test, as some make files in the folder they run in.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use cobaltite_interp::{now, run_in, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// What a probe displays, or why it is not executed.
fn probe(source: &str) -> Result<String, String> {
    probe_with(source, &[])
}

/// As [`probe`], with these levels for behaviour no manual settles, as `--unspecified` gives them
/// (docs/unspecified-behaviour.md).
fn probe_with(source: &str, levels: &[&str]) -> Result<String, String> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    if !results.valid {
        return Err(format!("not parsed: {:?}", results.errors));
    }
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let options = Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false })
        .map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>().join("; "))?;
    let mut out = Vec::new();
    // PROBE32 asks for 5.
    let world = World {
        input: &mut &b"5\n"[..],
        out: &mut out,
        errors: &mut Vec::new(),
        now: &now,
        switches: Vec::new(),
        arguments: Vec::new(),
        debugging: true,
        mcs: None,
        described: None,
        terminal: None,
    };
    let failed = match run_in(&programs, world) {
        Err(Failure::Program { text, .. }) => Some(text),
        Err(other) => Some(format!("{other:?}")),
        Ok(_) => None,
    };
    let shown = String::from_utf8_lossy(&out).into_owned();
    match failed {
        Some(text) => Err(format!("{shown}{text}")),
        None => Ok(shown),
    }
}

#[test]
fn probes_of_micro_focus() {
    let folder = std::env::temp_dir().join(format!("cobaltite-mf-probes-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let before = std::env::current_dir().unwrap();
    let probes = root().join("crates/cobaltite-rules/probe");
    let mut names: Vec<PathBuf> = std::fs::read_dir(&probes).unwrap().map(|e| e.unwrap().path()).collect();
    names.sort();
    std::env::set_current_dir(&folder).unwrap();
    let mut all = BTreeMap::new();
    for path in names {
        let source = std::fs::read_to_string(&path).unwrap();
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        all.insert(name, probe(&source));
    }
    let mut wrong = Vec::new();
    for (name, levels, expected) in ACCEPTED {
        let source = std::fs::read_to_string(probes.join(format!("{name}.cbl"))).unwrap();
        let result = probe_with(&source, levels);
        let is_right = match (expected, &result) {
            (Shown(text), Ok(shown)) => shown == text,
            (Fails(part), Err(why)) => why.contains(part),
            _ => false,
        };
        if !is_right {
            wrong.push(format!("{name} with {levels:?}: {result:?}"));
        }
    }
    std::env::set_current_dir(before).unwrap();
    let _ = std::fs::remove_dir_all(&folder);
    for (name, _, expected, _) in PROBES {
        let result = all.remove(*name).unwrap_or_else(|| panic!("there is no {name}"));
        let is_right = match (expected, &result) {
            (Shown(text), Ok(shown)) => shown == text,
            (Fails(part), Err(why)) => why.contains(part),
            _ => false,
        };
        if !is_right {
            wrong.push(format!("{name}: {result:?}"));
        }
    }
    assert!(all.is_empty(), "probes which are not in PROBES: {:?}", all.keys());
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The probes of the rules which no manual of Micro Focus settles (points of the registry, `unspecified/run.toml`
/// of cobaltite-rules), with levels of `--unspecified` and what they then give. Refused by default, with the code
/// of the point and how to accept it; `unguaranteed` takes the recorded choice; `measured` refuses, as nothing may
/// be measured for Micro Focus.
const ACCEPTED: &[(&str, &[&str], Expected)] = &[
    // URR020: HRLHLHCLANU020, lrclan and lrpdfa of Server Express 2.0, cyadir of Object COBOL 4.1, udpmda of Server
    // Express 4.0 SP2 do not tell whether a contained program has its own SORT-RETURN.
    ("PROBE29", &[], Fails("there is no rule for run.sort.sort-return (URR020 unspecified.run.sort-return-mf, unknown: ")),
    ("PROBE29", &[], Fails("--unspecified URR020=<level> accepts it with unguaranteed")),
    ("PROBE29", &["URR020=unguaranteed"], Shown("RULE run.sort.sort-return own\n")),
    ("PROBE29", &["measured"], Fails("measured was asked, but no source may be measured for MF")),
];

/// What a probe has to give with the rules of Micro Focus.
enum Expected {
    /// All that it displays.
    Shown(&'static str),
    /// It ends or is refused with this in the reason.
    Fails(&'static str),
}
use Expected::{Fails, Shown};

/// Each probe, the rule of MF-run.toml it is for, what it has to give, and the page which tells
/// it, or "未定" with what was checked (the header of MF-run.toml lists the books searched).
const PROBES: &[(&str, &str, Expected, &str)] = &[
    ("PROBE13", "run.arithmetic", Shown("RULE run.arithmetic exact\n"),
        "ARITHMETIC\"MF\", 40 digits (HRCDRHCDIR1A, HRLHLPDF603S005); the probe tells only limited or exact, see micro_focus.rs intermediate_results"),
    ("PROBE14", "run.division-by-zero", Fails("not supported: division by zero without ON SIZE ERROR, whose result is undefined"),
        "CHECKDIV\"ANSI\" goes on with an undefined result (Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0, HRCDRHCDIR1U), so it is refused when it happens"),
    ("PROBE15", "run.data-without-value", Shown("RULE run.data-without-value spaces\n"), "DEFAULTBYTE\"32\" (HRCDRHCDIR2L)"),
    ("PROBE16", "run.max-digits", Shown("RULE run.max-digits 18\n"), "38 digits (HRLHLHPDF40G), so 18 compiles"),
    ("PROBE17", "run.max-digits", Shown("RULE run.max-digits 31\n"), "38 digits (HRLHLHPDF40G), so 31 compiles"),
    ("PROBE18", "run.max-digits", Shown("RULE run.max-digits 38\n"), "38 digits (HRLHLHPDF40G)"),
    ("PROBE19", "run.return-code", Shown("RULE run.return-code s9(9)-comp-5\n"), "RTNCODE-SIZE\"4\" (HRCDRHCDIR5S)"),
    ("PROBE20", "run.length-digits", Shown("RULE run.length-digits 09\n"), "HRLHLHCLANU020"),
    ("PROBE21", "run.floating-point", Shown("RULE run.floating-point binary\n"), "HRCDRHCDIRBD"),
    ("PROBE22", "run.display-comp-5", Shown("RULE run.display-comp-5 shown:+000150\n"),
        "as-described: S9(4) and S9(9) from the manual (prh2cp, kft1742952402734), others, as here, assumed: converted as other numbers (HRLHLHPDF80D), with one digit more for COMP-5 as seen in the vendor's forum (MF-run.toml); the probe would call this as-integer, as it has no point"),
    ("PROBE23", "run.whole-groups", Shown("RULE run.whole-groups if-changed\n"), "HRLHLHPDF40F"),
    ("PROBE24", "run.program-names", Shown("RULE run.program-names any-case\n"), "NOCASE, the default for Windows, which is assumed (HRCDRHCDIR1R; cyadir of Server Express 4.0 SP2)"),
    ("PROBE25", "run.inspect", Shown("RULE run.inspect by-position\n"), "HRLHLHPDF90C"),
    ("PROBE26", "run.external-records", Fails("the EXTERNAL record X has 5 bytes in INNER2, but 10 bytes in the program before"), "same length (HRLHLHPDF409)"),
    ("PROBE27", "run.sort.return-after-end", Fails("RETURN for S is not in the OUTPUT PROCEDURE of its SORT, or after the end"),
        "programs must not do it (ael1742953054297, HRLHLHPDFB04; lrpdfb of Server Express 4.0 SP2), so it is refused; error 099 is only for RETURN outside the output procedure (emrunt)"),
    ("PROBE28", "run.sort.records", Shown("RULE run.sort.records as-released\n"), "HRLHLHPDFC04, HRLHLHPDF40I"),
    ("PROBE29", "run.sort.sort-return", Fails("there is no rule for run.sort.sort-return"),
        "未定: HRLHLHCLANU020, lrclan and lrpdfa of Server Express 2.0, cyadir of Object COBOL 4.1 and udpmda of Server Express 4.0 SP2 checked; none tells whether a contained program has its own; refused"),
    ("PROBE30", "run.on-exception-after-display", Shown("NOT FOUND, WHICH IS RIGHT\nRULE run.on-exception-after-display of-call\n"), "HRLHLHPDF80D"),
    ("PROBE31", "run.search-varying", Shown("RULE run.search-varying by-one\n"), "HRLHLHPDFC01"),
    ("PROBE32", "run.accept", Shown("RULE run.accept characters\n"), "HRLHLHPDF801"),
    ("PROBE33", "run.files.assigned-name", Shown("RULE run.files.assigned-name item-or-name\n"), "ASSIGN\"DYNAMIC\" (HRCDRHCDIR1D, BKFHFHNAMES005; 3.2.2 of fhname of Server Express 5.1)"),
    ("PROBE34", "run.files.length-of-record", Shown("RULE run.files.length-of-record other\n"),
        "headers of Micro Focus (HRFLRHFILE05 to HRFLRHFILE07), which the probe does not know; see micro_focus.rs lengths_of_records"),
    ("PROBE35", "run.files.rest-of-area", Shown("RULE run.files.rest-of-area spaces\n"),
        "未定 (evidence open): what is there after READ is undefined (sxw1742952255288, HRLHLHPDFB02, lrpdfb of Server Express 4.0 SP2); kept: spaces, as SPACEFILL=ON gives lines (fhorgs, fhcnfg)"),
    ("PROBE36", "run.files.write-without-advancing", Shown("RULE run.files.write-without-advancing same-line\n"), "HRLHLHPDFC0E, system-reference-2-54 of COBOL for UNIX 5.0"),
    ("PROBE37", "run.files.too-large-length", Shown("RULE run.files.too-large-length started\nRULE run.files.too-large-length error\n"), "HRLHLHPDF40I"),
    ("PROBE38", "run.files.status", Shown("THE STATUS CODES ARE 020223\nRULE run.files.status ibm\n"), "the codes of COBOL 85 with 02 for duplicates (HRLHLHASTA02, HRLHLHASTA03, lnq1742953084718, jsg1742952094026; fhscod and fhfsta of Server Express 4.0 SP2)"),
    ("PROBE39", "run.files.declaratives-after-close", Fails("RULE run.files.declaratives-after-close started\n"),
        "no: the files open in the mode or being opened in it (X3.23-1985, VII-51), so the WRITE after CLOSE has no declarative and ends the run"),
    ("PROBE40", "run.files.first-declarative", Shown("RULE run.files.first-declarative innermost\n"), "X3.23-1985, X-34; HRLHLHRWRI1C has the same for USE BEFORE REPORTING"),
    ("PROBE41", "run.files.external-names", Shown("RULE run.files.external-names any-case\n"), "HRLHLHCLANU005"),
    ("PROBE42", "run.files.external-after-cancel", Shown("RULE run.files.external-after-cancel open\n"), "HRLHLHPDF805"),
    ("PROBE43", "run.sort.missing-files", Fails("failed with the status 35"), "opened as by OPEN (HRLHLHPDFC04)"),
    ("PROBE44", "run.sort.file-status", Shown("RULE run.sort.file-status set\n"), "HRLHLHPDF209"),
    ("PROBE45", "run.display-numbers", Shown("RULE run.display-numbers shown:-15\n"),
        "COMP-3 with a sign: in front, by printed runs (docs/evidence/micro-focus.md#mf-display-signs); HRLHLHPDF80D has a separate sign. The rest: design/cases/mf-display-numbers.tsv and micro_focus.rs binary_numbers_shown, zoned_numbers_shown, unknown_rules"),
    ("PROBE46", "run.separate-signs-without-value", Shown("RULE run.separate-signs-without-value as-others\n"), "DEFAULTBYTE\"32\" (HRCDRHCDIR2L)"),
    ("PROBE47", "run.collating-sequence", Shown("RULE run.collating-sequence inherited\n"), "HRLHLHPDF204"),
    ("PROBE48", "run.ord-and-char", Shown("RULE run.ord-and-char by-sequence\n"), "HRLHLHPDF712, HRLHLHPDF706"),
    ("PROBE49", "run.sort.tables", Shown("RULE run.sort.tables by-sequence\n"), "HRLHLHPDFC04"),
    ("PROBE50", "run.files.same-area", Shown("RULE run.files.same-area record-area-if-keyed\n"),
        "storage (HRLHLHPDF20A), which the probe with two indexed files cannot tell from record-area-if-keyed; see micro_focus.rs same_area"),
    ("PROBE51", "run.binary", Shown("RULE run.binary picture\n"), "TRUNC\"ANSI\" (HRCDRHCDIR73)"),
    ("PROBE52", "run.independent-segments", Shown("RULE run.independent-segments initial\n"), "HRLHLHSEGM01U006"),
    ("PROBE53", "run.files.advancing-names", Shown("RULE run.files.advancing-names by-name\n"),
        "as-after-1 (prdevc of Object COBOL 4.1), which the probe tells only from page; see micro_focus.rs names_for_channels"),
    ("PROBE54", "run.files.lines-of-page", Shown("RULE run.files.lines-of-page by-advancing\n"), "HRLHLHPDFC0E"),
    ("PROBE55", "run.files.record-contains", Shown("RULE run.files.record-contains all-records\n"),
        "fixed, RECMODE\"F\" (HRCDRHCDIR5H, HRLHLHPDF40J): the record has the 40 of RECORD CONTAINS; see micro_focus.rs lengths_of_records"),
    ("PROBE56", "run.debug-item", Shown("RULE run.debug-item cause\n"), "HRLHLHDEBU0A"),
    ("PROBE57", "run.reports", Shown("RULE run.reports gnucobol\n"),
        "micro-focus: NORWHARDPAGE, no form feed (HRCDRHCDIR5T), which the probe calls gnucobol"),
    ("PROBE58", "run.debug-subjects", Shown("RULE run.debug-subjects all\n"), "HRLHLHDEBU0A"),
    ("PROBE59", "storage.after-variable-table", Shown("RULE storage.after-variable-table stays\n"), "not a rule of MF-run.toml"),
    ("PROBE60", "run.byte-order", Shown("RULE run.byte-order little-endian\n"), "on x86 and x86-64 (prenvi of Object COBOL 4.1, wsr1742952511382); assumed is the machine (bhx1742953021833, HRLHLHCLANU943, HRLHLHCLANU944)"),
    ("PROBE61", "run.files.missing-for-update", Shown("RULE run.files.missing-for-update started\nRULE run.files.missing-for-update created\n"), "OPTIONAL-FILE (HRCDRHCDIR4W, HRLHLHPDFA07)"),
    ("PROBE62", "run.invalid-zoned", Fails("(error 163, COBRT163"), "HRRTRHRTSW0E, COBRT163"),
    ("PROBE63", "run.numval-f-sign", Shown("RULE run.numval-f-sign before-and-in-exponent\n"), "a sign only before the number, and one in the exponent (GUID-5166B535 NUMVAL-F, GUID-65449310 TEST-NUMVAL-F)"),
    ("PROBE64", "run.files.into-with-varying", Shown("RULE run.files.into-with-varying group\n"), "RECORD VARYING: HRLHLHPDFB04; X3.23-1985 VII-45"),
    ("PROBE65", "run.abbreviated-not", Shown("RULE run.abbreviated-not before-simple-operators\n"), "HRLHLHPDF60Q"),
    ("PROBE66", "run.set-condition", Shown("RULE run.set-condition as-value\n"), "HRLHLHPDFC03, HRLHLHPDF40R"),
    ("PROBE68", "run.occurs-count", Fails("RULE run.occurs-count started\nRULE run.occurs-count zero-for-one\nthe number of occurrences in U is 1, and has to be from 2 to 5"),
        "HRLHLHPDF40F, general rule 4b; 0 for OCCURS 1 TO 5: abk1742952287635"),
    ("PROBE67", "run.initialize-depending", Shown("RULE run.initialize-depending all\n"), "HRLHLHPDF90B, from 7.0 on"),
    ("PROBE69", "run.moved-floats", Shown("RULE run.moved-floats nearest\n"), "the powers of 2 \"that comes closest to the required value\": prwrit 1.4.4 of Object COBOL 4.1, 1.3.4 of Server Express 2.0"),
    ("PROBE70", "run.string-subscripts", Shown("RULE run.string-subscripts once\n"), "HRLHLHPDFC0B rule 22 with HRLHLHNOTN; OLDSTRSUB of Object COBOL 4.1"),
];

/// The rules which no probe is for, with the test which pins each, its file from `tests/` on, and its page.
const OTHERS: &[(&str, &str, &str, &str)] = &[
    ("run.performs-left", "micro_focus", "performs_stay_active_hrlhlhpdfb01", "HRLHLHPDFB01, HRLHLHDRMF01U919, error 154 of emrunt, Server Express 2.0"),
    ("run.remainder", "micro_focus", "remainders", "REMAINDER\"1\" (HRCDRHCDIR96, HRLHLHPDF80E)"),
    ("run.comp-5", "micro_focus", "comp_5_wraps", "HRLHLHCLANU943, HRCDRHCDIR20"),
    ("run.files.variable-contents", "micro_focus", "variables_hold_paths_for_micro_focus", "BKFHFHNAMEU002, HHFLCHNAME06, HRLHLHPDF209; Filename Mapping of mgfile, Server Express 4.0 SP2"),
    ("run.comp-5-moves", "micro_focus", "comp_5_moves", "HRCDRHCDIR73, HRLHLHCLANU943"),
    ("run.size-error-decimal", "micro_focus", "size_error_undefined_yagifm", "yaGIFm~isanvDJYFRzN45g, HRLHLHPDF60TU902; HOSTARITHMETIC: HRCDRHCDIR8C, see host_arithmetic_hrcdrhcdir8c"),
    ("run.size-error-binary", "micro_focus", "trunc_decimal_cut_and_ansi_undefined_e_tgrnvvqqi1suyfwfushw_hrcdrhcdir73", "HRCDRHCDIR73, e_tGrNvvqQi1SuyfwFUsHw (HRLHLHCLANU940)"),
    ("run.size-error-bytes", "micro_focus", "comp_x_comp_5_capacity_gor1gbcfj", "e_tGrNvvqQi1SuyfwFUsHw, gor1gbCfj_mv7KpGDb7mTQ (HRLHLHCLANU943); see notrunc_binary_e_tgrnvvqqi1suyfwfushw"),
    ("run.not-on-size-error-alone", "size_errors", "micro_focus_not_on_size_error_alone_yagifm", "yaGIFm~isanvDJYFRzN45g: ON SIZE ERROR Phrase Not Specified"),
    ("run.screens", "screens", "what_is_shown", "HRLHLHPDF801, HRLHLHPDF80D, HRLHLHPDF501"),
    ("run.environment", "outside", "variables_of_micro_focus", "HRLHLHPDF801, HRLHLHPDF80D, HRRTRHRTCF0P"),
    ("run.external-record-names", "micro_focus", "letters_of_external_records_hrlhlhclanu005", "same-case (HRLHLHCLANU005)"),
    ("run.by-value", "micro_focus", "by_value_and_giving", "HRLHLHPDF804, HRLHLHPDF907, HRLHLHPDF908"),
    ("run.dbcs-environment", "objects", "micro_focus_dbcs_environment", "clbase14, cldbar00, base.cbl of Personal COBOL 1.1, cyaenv"),
    ("run.pointers", "micro_focus", "pointers", "HRLHLHPDF60E, HRLHLHPDFC03, HRLHLHPDF90B; xkg1742953046390, egh1742953021911"),
    ("run.recursion", "micro_focus", "recursion_by_local_storage", "HRLHLHPDFX02, HRLHLHPDF306"),
    ("run.finding-programs", "programs", "a_common_program_is_not_seen_inside_itself_hrlhlhclanu008", "HRLHLHCLANU008, HRLHLHPDFX02"),
    ("run.objects", "objects", "micro_focus_class_initialization", "HRLHLHOOXT01 to 08"),
    ("run.quote", "micro_focus", "quote_of_micro_focus", "HRCDRHCDIRB7, HRCDRHCDIR5E; cyadir of Server Express 4.0 SP2"),
    ("run.integer-dates", "micro_focus", "integer_dates", "INTDATE\"ANSI\" (HRCDRHCDIR3S)"),
    ("run.communication", "micro_focus", "no_communication", "NOCOMS85 (HRCDRHCDIRB7), COBCH1895"),
    ("run.configuration", "micro_focus", "run_time_configuration", "HRRTRHRTCF01, HRRTRHRTCF02, HRRTRHRTCF04, HRERRHRERR1T; 14.2 of cyconf, Server Express 4.0 SP2"),
    ("run.files.line-sequential", "micro_focus", "lines_of_micro_focus", "HRRTRHRTSW0N, BKFHFHORGSS005, HRLHLHPDFA07"),
    ("run.files.longer-in-indd-outdd", "../../../apps/cobaltite-cli/tests/mf_outdd", "long_text_is_cut_in_object_cobol_4_1_cyadir_hrlhlhpdf80d", "cyadir of Object COBOL 4.1; HRLHLHPDF80D"),
    ("run.json-all-suppressed", "markup/micro_focus", "json_all_suppressed_guid_ea039140", "null in 3.0, an empty object from 4.0 on (GUID-EA039140)"),
    ("run.json-and-xml", "markup/micro_focus", "json_of_micro_focus", "GUID-EA039140, GUID-B0078DBA, GUID-199F7690"),
    ("run.fractional-position", "micro_focus", "positions_with_decimals_hrlhlhclanu045f005", "HRLHLHCLANU045F005"),
    ("run.unstring", "micro_focus", "unstring_into_any_usage_hrlhlhpdfc0b_hrlhlhpdf792", "HRLHLHPDFC0B, HRLHLHPDF792"),
    ("run.numval-comma", "micro_focus", "numval_with_decimal_comma_hrlhlhpdf710_hrlhlhpdf711_guid_5166b535", "HRLHLHPDF710, HRLHLHPDF711, GUID-5166B535"),
    ("run.string-operands", "micro_focus", "string_operands_hrlhlhpdfc07_hrlhlhpdfc0b_hrlhlhpdf71a", "HRLHLHPDFC07, HRLHLHPDFC0B, HRLHLHPDF71A"),
    ("run.zoned-moves", "gnucobol", "zoned_moves", "by-value: the number, which run.invalid-zoned reads, so error 163 (HRRTRHRTSW0E, COBRT163)"),
    ("run.binary-byte-order", "micro_focus", "binary_with_bytes", "HRLHLHPDF40Q; HRLHLHCLANU943: BINARY has the highest byte first"),
    ("run.sign-of-zero", "../../../apps/cobaltite-cli/tests/hitachi_cases", "hitachi_cases", "HRLHLHDPF60RS005 (ED 2.1 en): MOVE keeps the sign of a number which is cut to zero (HIT-035a, HIT-185a, HIT-185d)"),
    ("run.stop-with-text", "../../../apps/cobaltite-cli/tests/hitachi_cases", "hitachi_cases", "HIT-068: STOP with a literal shows it on the standard output, and the program goes on; no page of Micro Focus tells it"),
    ("run.literals-of-add", "gnucobol", "literals_of_add", "used only by GnuCOBOL: design/move-arithmetic.md, docs/using/other-results.md; GC+ACU apart (cobc 3.2, measured)"),
    ("run.renames-moves", "../../../apps/cobaltite-cli/tests/call_cases", "level_66_cases", "HRLHLHPDF40L (ED 2.1 en): a level 66 of several items or of a group is a group for MOVE (NUM-786, NUM-787)"),
];

/// The keys of MF-run.toml, with those which its header lists as not known.
fn keys_of_mf_run() -> Vec<String> {
    let text = std::fs::read_to_string(root().join("crates/cobaltite-rules/rules/MF-run.toml")).unwrap();
    let mut keys = Vec::new();
    let mut section = String::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("# - ").and_then(|l| l.split_once(':')).map(|(k, _)| k) {
            if !name.contains(' ') {
                keys.push(format!("run.{name}"));
            }
        } else if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.to_string();
        } else if section.starts_with("run") && !line.starts_with('#') {
            if let Some((key, _)) = line.split_once(" = ") {
                keys.push(format!("{section}.{key}"));
            }
        }
    }
    keys.sort();
    keys.dedup();
    keys
}

/// Every rule of MF-run.toml, known or not, has a probe or a test, so that a new one cannot be
/// left without.
#[test]
fn every_rule_of_micro_focus_is_tested() {
    let keys = keys_of_mf_run();
    assert!(keys.len() >= 60, "{keys:?}");
    for key in &keys {
        let probed = PROBES.iter().any(|(_, k, _, _)| k == key);
        let other = OTHERS.iter().find(|(k, _, _, _)| k == key);
        assert!(probed || other.is_some(), "no test for {key} of MF-run.toml: add it to PROBES or OTHERS");
        if let Some((_, file, test, _)) = other {
            let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/{file}.rs"))).unwrap().replace("\r\n", "\n");
            assert!(text.contains(&format!("#[test]\nfn {test}()")), "there is no test {test} in tests/{file}.rs for {key}");
        }
    }
    for (name, key, _, why) in PROBES {
        assert!(!why.is_empty(), "{name}");
        assert!(key.starts_with("storage.") || keys.contains(&key.to_string()), "{name}: {key} is not in MF-run.toml");
    }
}
