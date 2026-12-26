//! EXEC SQL in Java. The tests are those of the interpreter, crates/cobaltite-interp/tests/sql/cases.rs,
//! which this file includes with a `ran` of its own: it runs each program with the interpreter, which
//! the tests check against the pages of the manuals, and in Java, which has to do the same, byte for
//! byte: what it displays, why it ends, and for each statement what the description records (its text,
//! the dynamic statement, the values of the host variables and SQLCODE). So the rules of
//! `cobaltite_description::sql` and their Java in `CobolSql` stay the same, and a test of the
//! interpreter is a test of Java without being written twice.
//!
//! Needs a JDK (17 or later). The runtime is compiled once, and each program on its own.

use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

#[path = "common/compiler.rs"]
mod compiler;

/// The tests whose programs Java does not run yet, with why. Each has to be taken out when Java
/// does what it tests; a test which is not here and fails in Java fails.
const NOT_YET: &[(&str, &str)] = &[
    ("whenever_do_call_has_the_convention_of_defaultcalls_hrcdrhcdir2m_hhmxchmixl19", "the call convention 1024 is refused in Java: Micro Focus has DEFAULTCALLS for native COBOL only (HRCDRHCDIR2M)"),
    ("numbers_in_comp_with_notrunc_by_their_bytes_4_5_4_31_hrcdrhcdir73", "NOTRUNC binary items are not translated (rules.rs, storage of COMP by its bytes)"),
    ("sqlerrd5_through_the_sqlca_8_3_3_4_usq076", "the Java runtime ends at a MOVE from storage which is not known (USQ076, T0532), the interpreter moves the marks on and ends at the use of the copy"),
    ("blocks_of_pl_sql_by_the_interpreter", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    ("host_tables_in_blocks_by_the_interpreter", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    ("charf_host_variables_by_the_interpreter_guid_c6e97cc3", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    ("a_text_bind_cut_usq056", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    ("a_text_bind_cut_once_for_each_element_usq056", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    ("picx_charf_keeps_the_blanks_of_table_elements_in_blocks_14_25", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    ("cursors_and_dynamic_sql_by_the_interpreter", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    ("rowtype_by_the_interpreter_with_answers", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    ("session_functions_by_the_interpreter", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    ("open_esql_through_odbc_without_a_driver_bcj1764777205979", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("connect_through_odbc_bcj1764777205979", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("sqlcode_of_the_driver_through_odbc_fne1742952527671", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("select_into_and_cursors_through_odbc_hrdbrhsqlo0b", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("nulls_and_timestamps_through_odbc_guid_e8bbd698_hrdbrhesql13", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("autocommit_through_odbc_hrdbrhsqlo06", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("a_run_which_ends_in_a_transaction_through_odbc_usq055", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("not_done_through_odbc_yet_hrdbrhsqlo0b", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("open_again_with_ansi92entry_through_odbc_hrdbrhsqlo0a", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("picxbinding_through_odbc_ski1742952487030", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("what_a_run_changed_through_odbc_usq055", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("what_a_run_may_have_changed_through_odbc_usq055", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("a_failed_run_rolls_back_through_odbc_ibk1742952485065", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("connect_reset_with_changes_through_odbc_usq058", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("texts_of_minus_19701_and_19702_through_odbc_usq059", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("warnings_of_select_into_through_odbc_fne1742952527671", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("dynamic_sql_through_odbc_jmt1742952515913", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports dynamic SQL through JDBC)"),
    ("execute_of_a_query_through_odbc_usq063", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports dynamic SQL through JDBC)"),
    ("dynamic_sql_through_odbc_usq064", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports dynamic SQL through JDBC)"),
    ("prepared_at_another_connection_through_odbc_usq065", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports dynamic SQL through JDBC)"),
    ("set_connection_through_odbc_yfj1742952516683", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports SET CONNECTION through JDBC)"),
    ("scrollable_cursors_through_odbc_wyi1742952484157", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports scrollable cursors through JDBC)"),
    ("cursors_through_odbc_by_behavior_hrdbrhsqlo08", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports cursors through JDBC)"),
    ("positioned_update_through_odbc_bmh1742952517431", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports cursors through JDBC)"),
    ("cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports cursors through JDBC)"),
    ("mysql_definitions_through_odbc_on_cursor_and_connection_paths_usq055", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("definitions_commit_with_mysql_through_odbc_usq055", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("describe_through_odbc_hrdbrhesql0c", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("describe_through_odbc_usq074_usq075", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("describe_bind_variables_through_odbc_hrdbrhesql0c", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("host_tables_through_odbc_hrdbrhesql0k", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("fetch_into_host_tables_through_odbc_hrdbrhesql0i", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("binary_columns_through_odbc_guid_54084bf1", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("floating_point_through_odbc_uie1742952528511", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("texts_cut_through_odbc_iaf1742952518103", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("execute_with_host_tables_through_odbc_xhp1742952515067", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("statements_without_a_connection_through_odbc_hqm1742952528237", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("statements_which_need_no_connection_through_odbc_zao1742952516965", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("set_host_variable_to_option_through_odbc_dvh1742952516867", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("get_diagnostics_without_a_connection_through_odbc_ykl1742952515265", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("options_and_information_through_odbc_zao1742952516965_dvh1742952516867", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("get_diagnostics_through_odbc_ykl1742952515265", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("hexadecimal_floating_point_through_odbc_uie1742952528511", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("varbinary_through_odbc_tvg1742952540748", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("level_49_group_through_odbc_tvg1742952540748", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("calls_through_odbc_iaq1742951816041", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("calls_with_host_tables_through_odbc_yiw1742952217328", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("result_sets_through_odbc_yiw1742952217328_qez1742952484255_hrdbrhesql0l", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("changes_of_procedures_through_odbc_hrdbrhsqlo06", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("level_49_text_into_binary_columns_through_odbc_tvg1742952540748", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("errors_of_the_server_for_level_49_text_through_odbc_hqm1742952528237", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("level_49_text_of_unknown_type_through_odbc_usq113_xmk1742952487196", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("binary_parameters_through_odbc_tvg1742952540748_guid_4c913416", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("password_of_init_is_not_shown_kwt1742952485167", "INIT of OpenESQL is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("init_through_odbc_hqm1742952528237", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("init_with_answers_ibk1742952485065", "INIT of OpenESQL, which connects at the start: the translation refuses it (`init_of_open_esql_is_refused_in_java_ibk1742952485065`; T0514)"),
    ("init_in_a_later_program_usq111_ibk1742952485065", "INIT of OpenESQL, which connects at the start: the translation refuses it (`init_of_open_esql_is_refused_in_java_ibk1742952485065`; T0514)"),
    ("for_beyond_the_tables_and_of_zero_through_odbc_bkdbdbhostu002", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("application_of_connect_through_odbc_zao1742952516965", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    ("dates_by_set_option_and_row_numbers_through_odbc_zao1742952516965_ykl1742952515265", "OpenESQL through ODBC is not in the Java runtime yet (T0514 ports OpenESQL through JDBC)"),
    (
        "sqlrowidget_in_the_default_context_of_pro_cobol",
        "CALL \"SQLROWIDGET\" for the default runtime context, 0 BY VALUE or OMITTED (G 10.2, 4-27): the translation refuses CALL with OMITTED, and `CobolSql.sqllib` is not told how an argument is passed",
    ),
    (
        "gen_sqlca_of_open_esql_guid_f3afccf2",
        "the SQLCA which GEN-SQLCA of OpenESQL adds (GUID-F3AFCCF2) is storage of the program without items, which the lowering gives as places of its own, while the translation declares fields only for items; it refuses the program (`gen_sqlca_is_refused_in_java_guid_f3afccf2`)",
    ),
    (
        "gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015",
        "GEN-SQLCA of OpenESQL, with SQLCODE and SQLSTATE of the program's own (BKDBDBESQLS015): the translation refuses GEN-SQLCA (`gen_sqlca_is_refused_in_java_guid_f3afccf2`)",
    ),
    (
        "gen_sqlca_own_sqlcode_not_known_and_linkage_bkdbdbesqls015",
        "GEN-SQLCA of OpenESQL, with SQLCODE and SQLSTATE of the program's own (BKDBDBESQLS015): the translation refuses GEN-SQLCA (`gen_sqlca_is_refused_in_java_guid_f3afccf2`)",
    ),
    (
        "gen_sqlca_own_sqlcode_sqlstate_defined_by_sqlca_guid_f3afccf2",
        "GEN-SQLCA of OpenESQL, with one of SQLCODE and SQLSTATE of the program's own (GUID-F3AFCCF2): the translation refuses GEN-SQLCA (`gen_sqlca_is_refused_in_java_guid_f3afccf2`)",
    ),
    ("texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    ("dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    (
        "varraw_rest_is_not_known_usq078_4_8",
        "USQ078: Java checks the marks of bytes which are not known by whole fields (`Cobol.Area.text`, ledger T0326), so it refuses the statement which leaves the rest of a VARRAW not known, as a compiled program does (`CobolSql.varrawRest`; apps/cobaltite-cli/tests/oracle-refused/varraw-rest), instead of ending where the program uses those bytes",
    ),
    ("a_first_byte_before_sent_blanks_for_the_interpreter_4_23", "the interpreter of PL/SQL (T0007) is not in the Java runtime"),
    (
        "oraca_groups_with_orastxtc_not_known_8_22",
        "Java stops too, but `Cobol.checkUnknown` names the item which was marked not known (ORASTXTL), not the group which is used (ORASTXT), and stops at MOVE ORASTXT TO Q, not at DISPLAY Q: its marks are ranges, which neither know the name nor move with the characters. Named checks as for parameters (`unknown_before`) take `text_of`, which refuses decimal numbers such as PRICE PIC S9(5)V99 COMP-3 of these tests, so every such SQL program would be refused (T0326, design in its task file)",
    ),
];

/// Where Java says the same as the interpreter in its own words, with why: the test, the text of
/// the interpreter and that of Java. Only for what each does without its own client of Oracle, and
/// for the name of what is not known (T0556): the Java runtime names the item which the statement of
/// SQL left not known (SQLERRD), the interpreter the item which redefines it and is read.
const OTHER_WORDS: &[(&str, &str, &str)] = &[
    (
        "a_database_for_pro_cobol",
        "this was built without Oracle (the cargo feature \"oracle\")",
        "the Oracle JDBC driver (oracle.jdbc.OracleDriver, as in ojdbc11) is not on the class path",
    ),
    ("file_statements_reading_sqlerrd5_not_known_end_there_8_3_3_4_usq076", "ERRD5-X is used", "SQLERRD is used"),
    ("file_statements_reading_sqlerrd5_not_known_end_there_8_3_3_4_usq076", "ERRD5 is used", "SQLERRD is used"),
];

/// Where the runtime is compiled, with the compiler of the tests.
fn runtime() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sql-runtime-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut files = Vec::new();
        for (name, source) in [("Cobol", cobaltite_java::RUNTIME), ("CobolSql", cobaltite_java::SQL), ("CobolDescription", cobaltite_java::DESCRIPTION), ("CobolDatabase", cobaltite_java::DATABASE), ("Unspecified", cobaltite_java::UNSPECIFIED), ("HexFloat", cobaltite_java::FLOATS), ("Functions", cobaltite_java::FUNCTIONS), (compiler::CLASS, compiler::SOURCE)] {
            files.push(format!("{name}.java"));
            std::fs::write(folder.join(files.last().unwrap()), source).unwrap();
        }
        javac(&folder, &files, None);
        folder
    })
}

fn javac(folder: &Path, files: &[String], classpath: Option<&Path>) {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-encoding", "UTF-8", "-Xlint:all", "-Werror"]);
    if let Some(p) = classpath {
        c.arg("-cp").arg(p);
    }
    let made = c.args(files).current_dir(folder).output().expect("Java is needed for this test: javac and java have to be on the PATH");
    let errors = String::from_utf8_lossy(&made.stderr).into_owned() + &String::from_utf8_lossy(&made.stdout);
    assert!(made.status.success(), "in {}:\n{errors}", folder.display());
}

/// The compilers of the test threads (see [`compiler`]), each in a JVM which starts once.
fn servers() -> &'static [std::sync::Mutex<compiler::Server>] {
    static POOL: OnceLock<Vec<std::sync::Mutex<compiler::Server>>> = OnceLock::new();
    POOL.get_or_init(|| compiler::pool(runtime()))
}

/// Compiles the files of `folder` into `output`, against `classpath`, with one of [`servers`].
fn server_javac(folder: &Path, files: &[String], classpath: &Path, output: &Path) -> Result<(), String> {
    let files: Vec<PathBuf> = files.iter().map(|f| folder.join(f)).collect();
    compiler::compile(servers(), classpath, output, &files)
}

/// The classes of each program, compiled once for the same Java sources: a test runs one program
/// with several descriptions of its input, whose Java is the same.
fn compiled(folder: &Path, sources: &[String]) -> PathBuf {
    static CLASSES: OnceLock<std::sync::Mutex<std::collections::HashMap<String, PathBuf>>> = OnceLock::new();
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let key: String = sources.iter().map(|f| format!("{f}\n{}\n", std::fs::read_to_string(folder.join(f)).unwrap())).collect();
    let cache = CLASSES.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    if let Some(dir) = cache.lock().unwrap().get(&key) {
        return dir.clone();
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("sql-classes-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    if let Err(errors) = server_javac(folder, sources, runtime(), &dir) {
        panic!("in {}:\n{errors}", folder.display());
    }
    cache.lock().unwrap().insert(key, dir.clone());
    dir
}

/// The name of the test which runs, as the threads of the tests are named.
fn test_name() -> String {
    let thread = std::thread::current();
    let name = thread.name().unwrap_or_default();
    name.rsplit("::").next().unwrap_or(name).to_string()
}

/// What the description recorded of a statement, as the Java records it.
fn recorded(s: &cobaltite_interp::Statement) -> serde_json::Value {
    let values: Vec<serde_json::Value> = s.values.iter().map(|(n, v)| serde_json::json!([n, v])).collect();
    serde_json::json!([s.text, s.dynamic, s.executes, values, s.code, s.partial])
}

/// Runs the programs in Java, in a folder of their own for the test `name`: the folder, the file
/// where the statements are recorded, what they display, why the run ended, and the standard error.
fn in_java(models: &[cobaltite_semantics::Model], utf8: bool, description: Option<&str>, name: &str) -> (PathBuf, PathBuf, String, Result<i32, String>, String) {
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sql-{name}-{n}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let all: Vec<&cobaltite_semantics::Model> = models.iter().collect();
    let files = (0..models.len()).map(|i| format!("source{i}.cbl")).collect();
    let options = cobaltite_java::Options { utf8, files, ..Default::default() };
    let classes = cobaltite_java::translate(&all, options).unwrap_or_else(|e| panic!("{name}: Java refuses the program: {:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
    let names: Vec<String> = classes.iter().map(|c| format!("{}.java", c.name)).collect();
    for (c, file) in classes.iter().zip(&names) {
        std::fs::write(folder.join(file), &c.source).unwrap();
    }
    for (runtime_class, source) in cobaltite_java::runtime(&classes) {
        if !["Cobol", "CobolSql", "CobolDescription", "CobolDatabase", "Unspecified", "HexFloat", "Functions"].contains(&runtime_class) {
            std::fs::write(folder.join(format!("{runtime_class}.java")), source).unwrap();
        }
    }
    let others: Vec<String> = cobaltite_java::runtime(&classes).iter().map(|(c, _)| format!("{c}.java")).filter(|f| folder.join(f).exists()).collect();
    let classes_dir = compiled(&folder, &[names.clone(), others].concat());
    let separator = if cfg!(windows) { ";" } else { ":" };
    let classpath = format!("{}{separator}{}", classes_dir.display(), runtime().display());
    let mut java = Command::new("java");
    java.args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC"]);
    java.arg("-cp").arg(&classpath);
    if let Some(text) = description {
        std::fs::write(folder.join("in.toml"), text).unwrap();
        java.arg(format!("-Dcobaltite.input={}", folder.join("in.toml").display()));
    }
    let record = folder.join("statements.txt");
    java.arg(format!("-Dcobaltite.sql.record={}", record.display()));
    let out = java.arg(&classes[0].name).current_dir(&folder).output().unwrap();
    let theirs_out = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let errors = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
    let theirs: Result<i32, String> = match out.status.code() {
        Some(3) => {
            // As `Cobol.failed` tells it: where, then the text; the notices of the points no manual settles
            // which the run accepted come after it (`CobolSql.tellReached`).
            let line = errors.lines().filter(|l| !l.starts_with("warning: ")).last().unwrap_or_default();
            let text = line.split_once(": ").filter(|(at, _)| at.starts_with("source")).map_or(line, |(_, text)| text);
            Err(text.to_string())
        }
        Some(code) => Ok(code),
        None => Err(format!("ended by a signal: {errors}")),
    };
    (folder, record, theirs_out, theirs, errors)
}

/// Runs the programs with the interpreter and in Java, and gives what the interpreter does, after
/// checking that Java does the same.
fn ran(models: &[cobaltite_semantics::Model], utf8: bool, description: Option<&str>) -> (String, Result<i32, String>, Option<cobaltite_interp::Described>) {
    let ours = interpreted(models, utf8, description);
    let name = test_name();
    if NOT_YET.iter().any(|(n, _)| *n == name) {
        return ours;
    }
    let (folder, record, theirs_out, theirs, errors) = in_java(models, utf8, description, &name);
    let mut different = Vec::new();
    if theirs_out != ours.0 {
        different.push(format!("it displays {:?}, but in Java {theirs_out:?}", ours.0));
    }
    // The same refusal, of a client which each has its own (see [`OTHER_WORDS`]).
    let expected = ours.1.clone().map_err(|e| OTHER_WORDS.iter().filter(|(n, _, _)| *n == name).fold(e, |e, (_, rust, java)| e.replace(rust, java)));
    if theirs != expected {
        different.push(format!("it ends with {:?}, but in Java {theirs:?} ({errors})", ours.1));
    }
    if let Some(d) = &ours.2 {
        let expected: Vec<serde_json::Value> = d.statements().iter().map(recorded).collect();
        let text = std::fs::read_to_string(&record).unwrap_or_default();
        let got: Vec<serde_json::Value> = text.lines().map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{l}: {e}"))).collect();
        if got != expected {
            different.push(format!("the statements are {expected:?}, but in Java {got:?}"));
        }
    }
    assert!(different.is_empty(), "{name}, in {}:\n{}", folder.display(), different.join("\n"));
    let _ = std::fs::remove_dir_all(&folder);
    ours
}

/// T0237: the translation refuses a program with GEN-SQLCA of OpenESQL (GUID-F3AFCCF2), which the interpreter
/// runs (`gen_sqlca_of_open_esql_guid_f3afccf2`, in [`NOT_YET`]): its SQLCA has no data items to declare as fields.
/// T0325: also with SQLCODE and SQLSTATE of the program's own, which get the values of the SQLCA's after each statement
/// in the interpreter (`gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`, BKDBDBESQLS015).
#[test]
fn gen_sqlca_is_refused_in_java_guid_f3afccf2() {
    for data in ["", "77 SQLSTATE PIC X(5). 01 SQLCODE PIC S9(9) COMP-5."] {
        let source = format!("$SET SQL(GEN-SQLCA)\n{}", source("SQL{DELETE FROM T}. DISPLAY SQLCODE.").replace(SQLCA, data));
        MICRO_FOCUS.with(|m| m.set(true));
        let model = model_with(&source, None);
        MICRO_FOCUS.with(|m| m.set(false));
        let options = cobaltite_java::Options { utf8: true, files: vec!["source0.cbl".into()], ..Default::default() };
        let errors = cobaltite_java::translate(&[&model], options).map(|_| ()).unwrap_err();
        let texts: Vec<&str> = errors.iter().map(|e| e.text.as_str()).collect();
        assert!(texts.iter().any(|t| t.contains("not supported in Java: GEN-SQLCA of OpenESQL")), "{data}: {texts:?}");
    }
}

/// The translation refuses INIT of OpenESQL, which connects at the start of the program (ibk1742952485065 of Visual COBOL 12.0),
/// before anything runs; INIT=PROT, which makes no connection, is translated.
#[test]
fn init_of_open_esql_is_refused_in_java_ibk1742952485065() {
    for (directive, refused) in [("SQL(INIT DB=D PASS=A.B)", true), ("SQL(INIT=PROT DB=D)", false)] {
        let source = format!("$SET {directive}\n{}", source("DISPLAY SQLCODE.").replace(SQLCA, OPEN_ESQL_SQLCA));
        MICRO_FOCUS.with(|m| m.set(true));
        let model = model_with(&source, None);
        MICRO_FOCUS.with(|m| m.set(false));
        let options = cobaltite_java::Options { utf8: true, files: vec!["source0.cbl".into()], ..Default::default() };
        let texts: Vec<String> = cobaltite_java::translate(&[&model], options).map(|_| ()).err().into_iter().flatten().map(|e| e.text).collect();
        assert_eq!(texts.iter().any(|t| t.contains("not supported in Java: INIT of OpenESQL, which connects at the start of the program (ibk1742952485065")), refused, "{directive}: {texts:?}");
    }
}

/// The classes which go with a program of EXEC SQL (`CobolSql`, `CobolDescription`, `CobolDatabase`,
/// `Unspecified`) are names which neither a program nor an item takes, as `Cobol` is not: a program
/// called so gets another class, the program runs and does in Java what it does in the interpreter.
#[test]
fn runtime_classes_of_sql_are_reserved_in_java() {
    let toml = answer("DELETE FROM T", "sqlcode = 0");
    for (id, class) in [("UNSPECIFIED", "Unspecified"), ("COBOL-SQL", "CobolSql"), ("COBOL-DESCRIPTION", "CobolDescription"), ("COBOL-DATABASE", "CobolDatabase")] {
        let data = format!("01 {id}. 05 {id}-E PIC X.");
        let text = source(&format!("MOVE \"A\" TO {id}-E. SQL{{DELETE FROM T}}. DISPLAY {id}.")).replace("PROGRAM-ID. P.", &format!("PROGRAM-ID. {id}.")).replace("01 C PIC", &format!("{data}\n01 C PIC"));
        let model = model_with(&text, None);
        let options = cobaltite_java::Options { utf8: true, files: vec!["source0.cbl".into()], ..Default::default() };
        let classes = cobaltite_java::translate(&[&model], options).unwrap_or_else(|e| panic!("{id}: {:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
        assert!(classes.iter().all(|c| c.name != class), "{id}: {:?}", classes.iter().map(|c| &c.name).collect::<Vec<_>>());
        assert!(classes.iter().all(|c| !c.source.contains(&format!("class {class} "))), "{id}");
        let (out, end, _) = ran(&[model], true, Some(&description(&toml)));
        assert_eq!((out.as_str(), end), ("A\n", Ok(0)), "{id}");
    }
}

/// The comment above a statement in the translation has `***` for the password of its CONNECT (CONNECT, bcj1764777205979 of
/// Visual COBOL 12.0). The statement itself has it, as the program connects with it.
#[test]
fn comments_have_no_password_bcj1764777205979() {
    let source = source("SQL{CONNECT USING 'DSN=D;UID=Me;PWD=Secret9'}.").replace(SQLCA, OPEN_ESQL_SQLCA);
    let model = open_esql(|| model_with(&source, None));
    let options = cobaltite_java::Options { utf8: true, files: vec!["source0.cbl".into()], ..Default::default() };
    let classes = cobaltite_java::translate(&[&model], options).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
    let comments: Vec<&str> = classes[0].source.lines().filter(|l| l.contains("/** EXEC SQL")).collect();
    assert!(comments.len() == 1 && comments[0].contains("CONNECT USING 'DSN=D;UID=Me;PWD=***' */"), "{comments:?}");
    // Each form of the grammar with the password written.
    for form in include_str!("../../cobaltite-core/tests/data/connect-passwords.txt").lines().filter(|l| !l.starts_with('#') && l.contains("Secret9")) {
        let model = model_with(&self::source(&format!("SQL{{{form}}}.")), None);
        let options = cobaltite_java::Options { utf8: true, files: vec!["source0.cbl".into()], ..Default::default() };
        let classes = cobaltite_java::translate(&[&model], options).unwrap_or_else(|e| panic!("{form}: {:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
        let comments: Vec<&str> = classes[0].source.lines().filter(|l| l.contains("/** EXEC SQL")).collect();
        assert!(comments.len() == 1 && comments[0].contains("***") && !comments[0].contains("Secret9"), "{form}: {comments:?}");
    }
}

/// Every test of [`NOT_YET`] is one of the interpreter.
#[test]
fn not_yet_are_tests() {
    let cases = include_str!("../../cobaltite-interp/tests/sql/cases.rs");
    for name in NOT_YET.iter().map(|(n, _)| n).chain(OTHER_WORDS.iter().map(|(n, _, _)| n)) {
        assert!(cases.contains(&format!("fn {name}()")), "{name} is not a test of cases.rs");
    }
}

/// T0133, T0223: a compiler of the tests which writes one line which is no answer fails only the
/// request which meets it. It is replaced at once, and the requests after it get their own
/// answers, so their classes are there when the answer is (out of step, each later request got the
/// `OK` of the one before it, before its own classes were written). What javac says about a source
/// which it does not compile comes back whole.
#[test]
fn a_stray_line_fails_one_request() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sql-stray-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // The class of the compiler is in runtime(); its standard error goes to `dir`.
    std::fs::copy(runtime().join(format!("{}.class", compiler::CLASS)), dir.join(format!("{}.class", compiler::CLASS))).unwrap();
    let mut server = compiler::Server::start(&dir, 0, true);
    let mut compile = |i: usize, text: &str| {
        let folder = dir.join(format!("P{i}"));
        std::fs::create_dir_all(&folder).unwrap();
        let source = folder.join(format!("P{i}.java"));
        std::fs::write(&source, text).unwrap();
        let result = server.request(i, &dir, &folder, &[source]);
        (result, folder.join(format!("P{i}.class")).exists())
    };
    let program = |i: usize| format!("public class P{i} {{\n    public static void main(String[] a) {{\n    }}\n}}\n");
    let (first, _) = compile(0, &program(0));
    let said = first.expect_err("the line out of step fails the request which meets it");
    assert!(said.contains("it answered \"a stray line\" to request 0"), "{said}");
    for i in 1..4 {
        let (result, is_there) = compile(i, &program(i));
        assert!(result.is_ok() && is_there, "P{i}, after the compiler was replaced: {result:?}, class written: {is_there}");
    }
    let (wrong, _) = compile(4, "public class P4 {\n");
    let said = wrong.expect_err("P4 does not compile");
    assert!(said.contains("P4.java") && !said.contains("the compiler of the tests failed"), "{said}");
    drop(compile);
    let _ = std::fs::remove_dir_all(&dir);
}

include!("../../cobaltite-interp/tests/sql/cases.rs");

/// T0380: a point no manual settles which Java accepts at run time is told on standard error when the run ends, as
/// `cobaltite run` tells it, "warning: <notice> (reached n times)", once for each point: USQ006 to USQ008 with `measured`
/// (Pro*COBOL Programmer's Guide 10.2, 13-14, 13-16; the values of Oracle Database Free 23.26.4). What the program does is
/// compared with the interpreter by `lob_points_no_manual_settles`.
#[test]
fn accepted_lob_points_warn_as_run_does_13_14_13_16() {
    let decl = "01 A-BFILE SQL-BFILE. 01 BUF PIC X(5). 01 DIR PIC X(10) VARYING. 01 FNAME PIC X(20) VARYING. 01 AMT PIC S9(9) COMP. 01 OFF PIC S9(9) COMP. 01 A-BLOB SQL-BLOB.";
    let procedure = "MOVE 'LOB_DIR' TO DIR-ARR. MOVE 7 TO DIR-LEN. MOVE 'a.txt' TO FNAME-ARR. MOVE 5 TO FNAME-LEN. MOVE 4 TO AMT.
        EXEC SQL ALLOCATE :A-BFILE END-EXEC. EXEC SQL LOB FILE SET :A-BFILE DIRECTORY = :DIR, FILENAME = :FNAME END-EXEC.
        EXEC SQL LOB READ :AMT FROM :A-BFILE INTO :BUF END-EXEC. DISPLAY SQLCODE.
        MOVE 20 TO OFF. EXEC SQL LOB READ :AMT FROM :A-BFILE AT :OFF INTO :BUF END-EXEC. DISPLAY SQLCODE.
        EXEC SQL LOB OPEN :A-BFILE READ ONLY END-EXEC. EXEC SQL LOB OPEN :A-BFILE READ ONLY END-EXEC. EXEC SQL LOB OPEN :A-BFILE READ ONLY END-EXEC.
        DISPLAY SQLCODE.";
    let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}\n");
    let toml = description("[[bfiles]]\ndirectory = 'LOB_DIR'\nfilename = 'a.txt'\ncontent = 'FILE DATA'\n");
    with_unspecified("USQ=measured", || {
        let model = model_with(&program, Some(OracleOptions::of(&[&Vec::<String>::new()]).unwrap()));
        let (_, _, out, end, errors) = in_java(&[model], true, Some(&toml), "accepted_lob_points");
        // After the end of the unopened BFILE too (measured).
        assert_eq!((out.as_str(), end), ("-0000022289\n-0000022289\n+0000000000\n", Ok(0)), "{errors}");
        let notice = |code: &str| match registry_decision(code) {
            cobaltite_rules::unspecified::Decision::Accept { notice, .. } => notice.text,
            d => panic!("{code}: {d:?}"),
        };
        let expected = format!("warning: {} (reached 2 times)\nwarning: {} (reached 2 times)\n", notice("USQ008"), notice("USQ006"));
        assert_eq!(errors, expected);
        // LOAD of an amount of 0 from the unopened BFILE is no place of USQ008: ORA-21560 (DBMS_LOB, GUID-25F5EE35; T0471),
        // with no warning.
        let cut = procedure.find("EXEC SQL LOB READ").unwrap();
        let load = format!(
            "{} MOVE 0 TO AMT. EXEC SQL ALLOCATE :A-BLOB END-EXEC. EXEC SQL LOB CREATE TEMPORARY :A-BLOB END-EXEC.
        EXEC SQL LOB LOAD :AMT FROM FILE :A-BFILE INTO :A-BLOB END-EXEC. DISPLAY SQLCODE.",
            &procedure[..cut]
        );
        let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{load}\n");
        let model = model_with(&program, Some(OracleOptions::of(&[&Vec::<String>::new()]).unwrap()));
        let (_, _, out, end, errors) = in_java(&[model], true, Some(&toml), "zero_amount_load");
        assert_eq!((out.as_str(), end), ("-0000021560\n", Ok(0)), "{errors}");
        assert_eq!(errors, "");
    });
}

/// T0637: SET TRACELEVEL with a level which asks for a trace warns on standard error once in a run that none is written, as
/// `cobaltite run` tells it, and not with OFF nor where the answer is an error (SET TRACELEVEL, dkf1742952517148 of Visual COBOL
/// 12.0). What the program does is compared with the interpreter by `set_tracelevel_with_answers_dkf1742952517148`.
#[test]
fn tracelevel_of_openesql_warns_as_run_does_dkf1742952517148() {
    let others = "other-sql = { sqlcode = 0 }\n";
    let error = "other-sql = { sqlcode = -1, sqlstate = \"42000\" }\n";
    let warning = "warning: SET TRACELEVEL of OpenESQL writes no trace file: Cobaltite does not write its traces (dkf1742952517148 of Visual COBOL 12.0)\n";
    for (toml, procedure, expected) in [
        (others, "PERFORM 2 TIMES SQL{SET TRACELEVEL 2} END-PERFORM. SQL{SET TRACELEVEL 6}.", warning),
        (others, "SQL{SET TRACELEVEL 0} SQL{SET TRACELEVEL OFF} SQL{SET TRACELEVEL DEFAULT}.", ""),
        (error, "SQL{SET TRACELEVEL 2}.", ""),
    ] {
        let model = open_esql(|| model_with(&source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA), None));
        let (_, _, out, end, errors) = in_java(&[model], true, Some(&description(toml)), "tracelevel");
        assert_eq!((out.as_str(), end), ("", Ok(0)), "{procedure}: {errors}");
        assert_eq!(errors, expected, "{procedure}");
    }
}

/// The decision of the registry at `code` with `measured`.
fn registry_decision(code: &str) -> cobaltite_rules::unspecified::Decision<'static> {
    let mut policy = cobaltite_rules::unspecified::Policy::default();
    policy.take(&format!("{code}=measured")).unwrap();
    cobaltite_rules::unspecified::registry().decide(code, &policy)
}

// -- texts of the description in the encoding of the source (T0299) ----------------------------------

/// A first program with the parameters `linkage` (`USING` names them), which the description fills.
fn given_program(linkage: &str, using: &str, procedure: &str) -> cobaltite_semantics::Model {
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nLINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION USING {using}.\n{procedure}\n");
    model_with(&source, None)
}

/// T0299, as the interpreter since T0295 (GUID-12D27CD2: a literal is not converted while RUNTIME-ENCODING is the
/// encoding of the source, and so are the texts which the program gets): `parm` and the values of `parameters` go into
/// the program as the bytes of their characters in the encoding of the source, in Java as in the interpreter. ソ
/// (X'835C') and 表 (X'955C') have X'5C' as their second byte, and ｶﾅ is X'B6C5'; a national item gets UTF-16. ¥, ‾ and −,
/// which have no code that decodes back (T0313), are refused: see the test of refusals. The length of `parm` counts the bytes of
/// Shift_JIS: 11000 kanji fit (22000 bytes, 33000 in UTF-8), 16384 do not.
#[test]
fn description_texts_parm_and_parameters_in_shift_jis_guid_12d27cd2() {
    shift_jis(|| {
        let parm = given_program("01 P. 05 L PIC S9(4) COMP. 05 T PIC X(10).", "P", "IF L = 8 AND T(1:8) = X'835C955C93FA967B' DISPLAY 'PARM' END-IF.");
        let (out, result, _) = ran(&[parm], false, Some(&description("parm = 'ソ表日本'\n")));
        assert_eq!((out.as_str(), result), ("PARM\n", Ok(0)));

        let long = given_program("01 P. 05 L PIC S9(4) COMP. 05 T PIC X(22000).", "P", "IF L = 22000 AND T(21999:2) = X'93FA' DISPLAY 'PARM 22000' END-IF.");
        let (out, result, _) = ran(&[long], false, Some(&description(&format!("parm = '{}'\n", "日".repeat(11000)))));
        assert_eq!((out.as_str(), result), ("PARM 22000\n", Ok(0)));
        let long = given_program("01 P. 05 L PIC S9(4) COMP. 05 T PIC X(22000).", "P", "DISPLAY 'STARTED'.");
        let (out, result, _) = ran(&[long], false, Some(&description(&format!("parm = '{}'\n", "日".repeat(16384)))));
        let error = result.unwrap_err();
        assert!(out.is_empty() && error.contains("parm is too long: it has 32768 bytes in Shift_JIS, and its length has to fit into a halfword"), "{error}");

        let parameters = given_program(
            "01 P. 05 T PIC X(6). 05 U PIC X(4).\n01 Q PIC X(4).\n01 W. 05 N PIC N(3) USAGE NATIONAL.\n01 WX REDEFINES W PIC X(6).",
            "P Q W",
            "IF T = X'955C835C2020' AND U = SPACES DISPLAY 'T' END-IF.\nIF Q = X'B6C52020' DISPLAY 'Q' END-IF.\nIF WX = X'65E5672C0020' DISPLAY 'N' END-IF.",
        );
        let toml = "[[parameters]]\nname = 'P'\nrest = 'spaces'\n[parameters.values]\nT = '表ソ'\n[[parameters]]\nname = 'Q'\nvalue = 'ｶﾅ'\n\
                    [[parameters]]\nname = 'W'\nrest = 'unknown'\n[parameters.values]\nN = '日本'\n";
        let (out, result, _) = ran(&[parameters], false, Some(&description(toml)));
        assert_eq!((out.as_str(), result), ("T\nQ\nN\n", Ok(0)));
    });
}

/// T0299: the same in EUC-JP, where 日本 is X'C6FCCBDC' and ｶ X'8EB6'.
#[test]
fn description_texts_parm_and_parameters_in_euc_jp_guid_12d27cd2() {
    encoded("EUC-JP", || {
        let parm = given_program("01 P. 05 L PIC S9(4) COMP. 05 T PIC X(10).", "P", "IF L = 6 AND T(1:6) = X'C6FCCBDC8EB6' DISPLAY 'PARM' END-IF.");
        let (out, result, _) = ran(&[parm], false, Some(&description("parm = '日本ｶ'\n")));
        assert_eq!((out.as_str(), result), ("PARM\n", Ok(0)));
        let parameters = given_program("01 P. 05 T PIC X(6).", "P", "IF T = X'C6FCCBDC2020' DISPLAY 'T' END-IF.");
        let (out, result, _) = ran(&[parameters], false, Some(&description("[[parameters]]\nname = 'P'\n[parameters.values]\nT = '日本'\n")));
        assert_eq!((out.as_str(), result), ("T\n", Ok(0)));
    });
}

/// T0299: a character which the encoding of the source has no code for (한), or more than one (∪ is X'81BE' and
/// X'879B' of Shift_JIS), is refused before the program starts, with the words of the
/// interpreter (GUID-12D27CD2). Of a text with both, the one of more than one code is named, as `encode_with` does.
/// A text too long for its item in Shift_JIS is refused with the bytes it has there; one too long for a national item
/// with its characters.
#[test]
fn description_texts_without_one_code_are_refused_in_java_guid_12d27cd2() {
    let refused = |encoding: &str, toml: &str, linkage: &str, using: &str| {
        encoded(encoding, || {
            let main = given_program(linkage, using, "DISPLAY 'STARTED'.");
            let (out, result, _) = ran(&[main], false, Some(&description(toml)));
            assert_eq!(out, "", "{encoding} {toml}");
            result.unwrap_err()
        })
    };
    let parm = "01 P. 05 L PIC S9(4) COMP. 05 T PIC X(10).";
    let parameters = "01 P. 05 T PIC X(6).";
    let p = |text: &str| format!("[[parameters]]\nname = 'P'\n[parameters.values]\nT = '{text}'\n");
    let words = |text: &str, c: char, what: &str, encoding: &str| {
        format!("in the description of the input, not supported: {text:?} for {what} has {c:?}, for which {encoding}, the encoding in which the source of the program is read, has no code, or more than one")
    };
    // ¥, ‾ and − have no code which decodes back (T0313); of ¥ and 한 the encoder names 한, which it cannot write, but with a
    // user-defined character, which goes character by character, the first.
    let cases = [
        ("Shift_JIS", "한", '한'),
        ("EUC-JP", "한", '한'),
        ("Shift_JIS", "∪", '∪'),
        ("Shift_JIS", "a한∪", '∪'),
        ("Shift_JIS", "¥", '¥'),
        ("Shift_JIS", "‾", '‾'),
        ("Shift_JIS", "−", '−'),
        ("EUC-JP", "¥", '¥'),
        ("EUC-JP", "−", '−'),
        ("Shift_JIS", "¥한", '한'),
        ("Shift_JIS", "\u{E000}¥한", '¥'),
    ];
    for (encoding, text, c) in cases {
        let error = refused(encoding, &format!("parm = '{text}'\n"), parm, "P");
        assert!(error.contains(&words(text, c, "`parm`", encoding)), "{error}");
        let error = refused(encoding, &p(text), parameters, "P");
        assert!(error.contains(&words(text, c, "T", encoding)), "{error}");
    }
    let error = refused("Shift_JIS", &p("日本語ソ"), parameters, "P");
    assert!(error.contains("in the description of the input, \"日本語ソ\" is too long for T, which has 6 bytes, and it has 8 in Shift_JIS"), "{error}");
    let error = refused("Shift_JIS", "[[parameters]]\nname = 'W'\nvalue = '日本語'\n", "01 W PIC N(2) USAGE NATIONAL.", "W");
    assert!(error.contains("in the description of the input, Text(\"日本語\") is too long for W, which has 2 characters"), "{error}");
}

/// T0299 review: a refusal names the item as the description writes it, as `given::fill_parameter` does (`name.text`
/// of `values`, the name of the parameter for `value`, which the description reads in capitals): `t`, `T OF P`, `Q`.
#[test]
fn description_texts_refusals_name_the_item_as_written_guid_12d27cd2() {
    let words = |what: &str| {
        format!("in the description of the input, not supported: \"한\" for {what} has '한', for which Shift_JIS, the encoding in which the source of the program is read, has no code, or more than one")
    };
    for (toml, what) in [
        ("[[parameters]]\nname = 'P'\n[parameters.values]\nt = '한'\n[[parameters]]\nname = 'Q'\nvalue = 'A'\n", "t"),
        ("[[parameters]]\nname = 'P'\n[parameters.values]\n'T OF P' = '한'\n[[parameters]]\nname = 'Q'\nvalue = 'A'\n", "T OF P"),
        ("[[parameters]]\nname = 'P'\nrest = 'spaces'\n[[parameters]]\nname = 'q'\nvalue = '한'\n", "Q"),
    ] {
        let error = shift_jis(|| {
            let main = given_program("01 P. 05 T PIC X(6).\n01 Q PIC X(4).", "P Q", "DISPLAY 'STARTED'.");
            let (out, result, _) = ran(&[main], false, Some(&description(toml)));
            assert_eq!(out, "", "{toml}");
            result.unwrap_err()
        });
        assert!(error.contains(&words(what)), "{toml}: {error}");
    }
    let error = shift_jis(|| {
        let main = given_program("01 P. 05 T PIC X(4).", "P", "DISPLAY 'STARTED'.");
        ran(&[main], false, Some(&description("[[parameters]]\nname = 'P'\n[parameters.values]\nt = '日本語'\n"))).1.unwrap_err()
    });
    assert!(error.contains("in the description of the input, \"日本語\" is too long for t, which has 4 bytes, and it has 6 in Shift_JIS"), "{error}");
}

/// T0299 review: in ISO-8859-1 a character is its one byte, é X'E9', and one beyond U+00FF has no code, in Java as in
/// the interpreter.
#[test]
fn description_texts_in_iso_8859_1_guid_12d27cd2() {
    encoded("ISO-8859-1", || {
        let parm = given_program("01 P. 05 L PIC S9(4) COMP. 05 T PIC X(4).", "P", "IF L = 2 AND T(1:2) = X'E9FC' DISPLAY 'PARM' END-IF.");
        let (out, result, _) = ran(&[parm], false, Some(&description("parm = 'éü'\n")));
        assert_eq!((out.as_str(), result), ("PARM\n", Ok(0)));
        let parm = given_program("01 P. 05 L PIC S9(4) COMP. 05 T PIC X(4).", "P", "DISPLAY 'STARTED'.");
        let (out, result, _) = ran(&[parm], false, Some(&description("parm = 'Ā'\n")));
        let error = result.unwrap_err();
        assert!(out.is_empty() && error.contains("not supported: \"Ā\" for `parm` has 'Ā', for which ISO-8859-1,"), "{error}");
    });
}

/// T0299 review: for a source in another encoding than UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII, such as
/// windows-1252, Java refuses a text of the description beyond ASCII, which the interpreter puts in the bytes of that
/// encoding (é is X'E9'): `CobolSql.textBytes` has no encoder for it. ASCII goes in, as in the interpreter.
#[test]
fn description_texts_in_other_encodings_are_refused_in_java() {
    encoded("windows-1252", || {
        let main = || given_program("01 P. 05 L PIC S9(4) COMP. 05 T PIC X(4).", "P", "IF T(1:1) = X'E9' OR T(1:1) = 'a' DISPLAY 'PARM' END-IF.");
        let toml = description("parm = 'é'\n");
        let (out, result, _) = interpreted(&[main()], false, Some(&toml));
        assert_eq!((out.as_str(), result), ("PARM\n", Ok(0)));
        let (folder, _, out, result, _) = in_java(&[main()], false, Some(&toml), "description_texts_in_other_encodings_are_refused_in_java");
        let refused = "not supported in Java: the text \"é\" for `parm` in the description of the input, as the source is read in windows-1252: \
                       Java makes the bytes of texts of the description only in UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII";
        assert_eq!((out.as_str(), result), ("", Err(refused.to_string())), "{}", folder.display());
        let _ = std::fs::remove_dir_all(&folder);
        let (out, result, _) = ran(&[main()], false, Some(&description("parm = 'a'\n")));
        assert_eq!((out.as_str(), result), ("PARM\n", Ok(0)));
    });
}

/// T0299 review, after T0311: the user-defined characters of Shift_JIS (X'F040' to X'F9FC', U+E000 to U+E757, as the
/// WHATWG encoding standard decodes them) go back to their codes in `parm` and `parameters`, in Java as in the
/// interpreter; EUC-JP has no code for them, and both refuse them with the same words, written as Rust writes them.
#[test]
fn description_texts_user_defined_characters_of_shift_jis_guid_12d27cd2() {
    shift_jis(|| {
        let parm = given_program("01 P. 05 L PIC S9(4) COMP. 05 T PIC X(6).", "P", "IF L = 4 AND T(1:4) = X'F040F9FC' DISPLAY 'PARM' END-IF.");
        let (out, result, _) = ran(&[parm], false, Some(&description("parm = '\u{E000}\u{E757}'\n")));
        assert_eq!((out.as_str(), result), ("PARM\n", Ok(0)));
        let parameters = given_program("01 P. 05 T PIC X(6).", "P", "IF T = X'F9FCF0402020' DISPLAY 'T' END-IF.");
        let (out, result, _) = ran(&[parameters], false, Some(&description("[[parameters]]\nname = 'P'\n[parameters.values]\nT = '\u{E757}\u{E000}'\n")));
        assert_eq!((out.as_str(), result), ("T\n", Ok(0)));
    });
    let error = encoded("EUC-JP", || {
        let parm = given_program("01 P. 05 L PIC S9(4) COMP. 05 T PIC X(6).", "P", "DISPLAY 'STARTED'.");
        let (out, result, _) = ran(&[parm], false, Some(&description("parm = '\u{E000}'\n")));
        assert!(out.is_empty());
        result.unwrap_err()
    });
    // Rust's `{:?}` writes a user-defined character and the ideographic space escaped, and so does Java.
    assert!(error.contains("not supported: \"\\u{e000}\" for `parm` has '\\u{e000}', for which EUC-JP,"), "{error}");
    let error = shift_jis(|| {
        let parameters = given_program("01 P. 05 T PIC X(6).", "P", "DISPLAY 'STARTED'.");
        ran(&[parameters], false, Some(&description("[[parameters]]\nname = 'P'\n[parameters.values]\nT = '\u{3000}한'\n"))).1.unwrap_err()
    });
    assert!(error.contains("not supported: \"\\u{3000}한\" for T has '한'"), "{error}");
}

/// T0299 re-review: `CobolSql.debug` escapes exactly the code points which Rust's `{:?}` of a text escapes
/// (`char::escape_debug` with grapheme extenders escaped), for all of U+0000 to U+10FFFF: its table `ESCAPED` is that
/// of the Rust which builds this, so a new toolchain with another Unicode makes this fail until the table is made again.
#[test]
fn debug_escapes_what_rust_escapes() {
    let source = cobaltite_java::SQL;
    let from = source.find("static final String ESCAPED =").expect("ESCAPED in CobolSql.java");
    let to = from + source[from..].find(';').unwrap();
    let text: String = source[from..to].split('"').skip(1).step_by(2).collect();
    let java: Vec<(u32, u32)> = text
        .split_whitespace()
        .map(|r| {
            let (a, b) = r.split_once('-').unwrap();
            (u32::from_str_radix(a, 16).unwrap(), u32::from_str_radix(b, 16).unwrap())
        })
        .collect();
    let escaped_by_java = |u: u32| java.iter().any(|&(a, b)| a <= u && u <= b);
    let special = ['\t', '\r', '\n', '\\', '"', '\0'];
    for u in 0..=0x10FFFFu32 {
        let Some(c) = char::from_u32(u) else { continue };
        if special.contains(&c) {
            continue;
        }
        let rust = format!("{:?}", c.to_string()).contains("\\u{");
        assert_eq!(escaped_by_java(u), rust, "U+{u:04X}: Rust {}", if rust { "escapes it" } else { "writes it as it is" });
    }
}

/// T0299 re-review: messages write a text as Rust's `{:?}` does, from the table of the toolchain, not from the Unicode
/// of the JDK. With rustc 1.100.1 the half-width sound marks ﾞ (U+FF9E) and ﾟ (U+FF9F) are written as they are (they
/// are no longer Grapheme_Extend), while the vowel sign ো's part U+09BE (Mc, Other_Grapheme_Extend) and the Hangul tone
/// mark U+302E are escaped, which the categories of the JDK did not tell: in a text too long for its item, and in one
/// with a character without a code.
#[test]
fn description_texts_messages_escape_as_rust_does() {
    let refused = |toml: &str| {
        shift_jis(|| {
            let main = given_program("01 P. 05 T PIC X(4).", "P", "DISPLAY 'STARTED'.");
            let (out, result, _) = ran(&[main], false, Some(&description(toml)));
            assert_eq!(out, "", "{toml}");
            result.unwrap_err()
        })
    };
    let p = |text: &str| format!("[[parameters]]\nname = 'P'\n[parameters.values]\nT = '{text}'\n");
    let error = refused(&p("ﾃﾞｰﾀﾍﾞｰｽ"));
    assert!(error.contains("\"ﾃﾞｰﾀﾍﾞｰｽ\" is too long for T, which has 4 bytes, and it has 8 in Shift_JIS"), "{error}");
    let error = refused(&p("ｶﾞﾟ한"));
    assert!(error.contains("not supported: \"ｶﾞﾟ한\" for T has '한', for which Shift_JIS,"), "{error}");
    let error = refused(&p("ｶ\u{9BE}"));
    assert!(error.contains("not supported: \"ｶ\\u{9be}\" for T has '\\u{9be}', for which Shift_JIS,"), "{error}");
    let error = refused(&p("\u{302E}"));
    assert!(error.contains("not supported: \"\\u{302e}\" for T has '\\u{302e}', for which Shift_JIS,"), "{error}");
}

// -- what the description gives the parameters, as `given::fill_parameter` (T0317) ---------------------------------

/// The description and the run of a program whose parameters it fills: the program with `linkage` and `using`, which
/// displays with `procedure`, run with `toml` in the interpreter and in Java (`ran`): what it displays, or why it fails.
/// D1 and D2 of its WORKING-STORAGE show numbers.
fn filled(linkage: &str, using: &str, procedure: &str, toml: &str) -> Result<String, String> {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D1 PIC -99999.\n01 D2 PIC -99999.\n\
         LINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION USING {using}.\n{procedure}\n"
    );
    let main = model_with(&source, None);
    let (out, result, _) = ran(&[main], false, Some(&description(toml)));
    match result {
        Ok(0) => Ok(out),
        Ok(code) => Err(format!("ended with {code}: {out}")),
        Err(e) => {
            assert_eq!(out, "", "{toml}: nothing runs when the parameters cannot be filled");
            Err(e)
        }
    }
}

/// T0317: Java fills the parameters with the items of the interpreter (`given::Item` of the data of the IR), and does
/// what `given::fill_parameter` does (docs/using/input/README.md, "Parameters"), as the test `parameters` of the interpreter
/// (crates/cobaltite-interp/tests/described.rs) pins: `rest = "initialized"` puts ZERO into every occurrence of a
/// number in a table, COMP-3 included, and into the numeric-edited E (Z9: " 0"), a number goes into a number item
/// (it was "not supported in Java"), subscripts name an occurrence, and the refusals have the interpreter's words.
#[test]
fn description_parameters_as_the_interpreter_fills_them() {
    let area = "01 K PIC X(3).\n01 CA.\n 05 NAME PIC X(4).\n 05 R OCCURS 2.\n  10 NAME PIC X.\n  10 V PIC S9(5) COMP-3.\n 05 E PIC Z9.";
    let show = "MOVE V(1) TO D1. MOVE V(2) TO D2. DISPLAY K '|' CA(1:4) '|' D1 D2 E '|' NAME OF R(1) '|'.";
    let text = |rest: &str, values: &str| format!("[[parameters]]\nname = 'K'\nvalue = 'k'\n[[parameters]]\nname = 'ca'\n{rest}\n[parameters.values]\n{values}");
    let run = |rest: &str, values: &str| filled(area, "K CA", show, &text(rest, values));
    assert_eq!(run("rest = 'initialized'", "'V(2)' = -1250"), Ok("k  |    | 00000-01250 0| |\n".to_string()));
    assert_eq!(run("rest = 'initialized'", "'NAME OF R (1)' = 'x'\n'V (2)' = { hex = '00123F' }"), Ok("k  |    | 00000 00123 0|x|\n".to_string()));
    let of = |text: &str| Err(format!("in the description of the input, {text}"));
    assert_eq!(run("", "'V(1)' = 1"), Err("the description of the input does not tell what is in CA from byte 1 on: it needs more values, or `rest`".to_string()));
    assert_eq!(run("rest = 'spaces'", "'V(2)' = 1.234"), of("1.234 does not fit into V(2)"));
    assert_eq!(run("rest = 'spaces'", "'V(2)' = 123456"), of("123456 does not fit into V(2)"));
    assert_eq!(run("rest = 'spaces'", "'V(2)' = 'A'"), of("V(2) needs a number, not a text"));
    assert_eq!(run("rest = 'spaces'", "V = 1"), of("V needs 1 subscripts, not 0"));
    assert_eq!(run("rest = 'spaces'", "'V(3)' = 1"), of("a subscript of V(3) has to be from 1 to 2"));
    assert_eq!(run("rest = 'spaces'", "E = 1"), of("E needs a text, not a number"));
    assert_eq!(run("rest = 'spaces'", "E = '123'"), of("\"123\" is too long for E, which has 2 bytes"));
    assert_eq!(run("rest = 'spaces'", "K = 'x'"), of("K is not in the parameter CA"));
    assert_eq!(run("rest = 'spaces'", "Q = 'x'"), of("Q is not an item of MAIN, or one which is not supported"));
    assert_eq!(run("rest = 'spaces'", "NAME = 'x'"), of("NAME can be several items: name a group with OF"));
    // The groups in their order, the innermost first: R OF CA, not CA OF R.
    assert_eq!(run("rest = 'spaces'", "'NAME OF CA OF R (1)' = 'x'"), of("NAME OF CA OF R (1) is not an item of MAIN, or one which is not supported"));
    // An item of WORKING-STORAGE is one of the program, but not in the parameter; one of a parameter after it has no
    // storage yet, as the program is called without it until then.
    let others = "01 K PIC X(3).\n01 L. 05 M PIC X(2).";
    let main = |toml: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X.\nLINKAGE SECTION.\n{others}\nPROCEDURE DIVISION USING K L.\nDISPLAY K L.\n"
        );
        let (out, result, _) = ran(&[model_with(&source, None)], false, Some(&description(toml)));
        assert_eq!(out, "", "{toml}");
        result
    };
    assert_eq!(main("[[parameters]]\nname = 'K'\n[parameters.values]\nW = 'x'\n"), Err("in the description of the input, W is not in the parameter K".to_string()));
    assert_eq!(main("[[parameters]]\nname = 'K'\n[parameters.values]\nM = 'x'\n"), Err("L is used, but the program was called without it".to_string()));
    // `value` is for the record, a group here: a text, though N, as long as it, is a number.
    assert_eq!(filled("01 G. 05 N PIC 9(4).", "G", "DISPLAY G '|'.", "[[parameters]]\nname = 'G'\nvalue = 'ab'\n"), Ok("ab  |\n".to_string()));
}

/// T0317: a JUSTIFIED RIGHT item (JUSTIFIED clause, ISO/IEC 1989:2002 13.16.30; `Kind::RightText`) gets a text of the
/// description at its right end, by `value` and by `values`, also as the bytes of Shift_JIS (`give_text_bytes`), in
/// Java as in the interpreter; Java put it at the left.
#[test]
fn description_parameters_justified_right() {
    let linkage = "01 J PIC X(6) JUSTIFIED RIGHT.\n01 G. 05 H PIC X(4) JUST RIGHT. 05 I PIC X(2).";
    let toml = "[[parameters]]\nname = 'J'\nvalue = 'ab'\n[[parameters]]\nname = 'G'\nrest = 'spaces'\n[parameters.values]\nH = 'c'\n";
    assert_eq!(filled(linkage, "J G", "DISPLAY '[' J '][' G ']'.", toml), Ok("[    ab][   c  ]\n".to_string()));
    let shown = shift_jis(|| {
        filled(linkage, "J G", "IF J = X'2020955C835C' AND H = X'2020955C' DISPLAY 'RIGHT' END-IF.", "[[parameters]]\nname = 'J'\nvalue = '表ソ'\n[[parameters]]\nname = 'G'\nrest = 'spaces'\n[parameters.values]\nH = '表'\n")
    });
    assert_eq!(shown, Ok("RIGHT\n".to_string()));
}

/// T0317: a pointer gets no value but its bytes ("PT is a pointer, and cannot get a value"), and a floating-point item
/// (COMP-1, COMP-2 of Micro Focus) a number, not a text, as `given::give_in` has it; Java took a text for both. USAGE
/// POINTER holds an address and COMP-1 and COMP-2 floating-point numbers, not characters (USAGE clause, HRLHLHPDF40Q of
/// Visual COBOL 11.0; POINTER, HRLHLHCLANU944); docs/using/input/README.md, "Parameters", for the description. A
/// number goes into COMP-2 as `move_to` puts it, and ZERO with `rest = "initialized"`. An object reference (HRLHLHPDF620S008),
/// which has the number of its object, gets no value either.
#[test]
fn description_parameters_pointers_and_floating_point() {
    MICRO_FOCUS.with(|m| m.set(true));
    let linkage = "01 G.\n 05 PT USAGE POINTER.\n 05 F USAGE COMP-2.\n 05 FX REDEFINES F PIC X(8).\n 05 S USAGE COMP-1.\n 05 SX REDEFINES S PIC X(4).\n 05 T PIC X(2).\n 05 OB OBJECT REFERENCE.";
    let show = "IF FX = LOW-VALUES AND SX = LOW-VALUES DISPLAY 'ZERO' END-IF. IF FX NOT = LOW-VALUES DISPLAY 'F' END-IF. DISPLAY T '|'.";
    let run = |values: &str| filled(linkage, "G", show, &format!("[[parameters]]\nname = 'G'\nrest = 'initialized'\n[parameters.values]\n{values}\n"));
    let of = |text: &str| Err(format!("in the description of the input, {text}"));
    let results = [
        run("PT = 'x'"),
        run("PT = 1"),
        run("F = 'x'"),
        run("S = 'x'"),
        run("F = 1.5"),
        run("PT = { hex = '00000000' }"),
        run("T = 'ab'"),
        run("OB = 'x'"),
    ];
    MICRO_FOCUS.with(|m| m.set(false));
    assert_eq!(results[7], of("OB is an object reference, and cannot get a value"));
    assert_eq!(results[0], of("PT is a pointer, and cannot get a value"));
    assert_eq!(results[1], of("PT is a pointer, and cannot get a value"));
    assert_eq!(results[2], of("F needs a number, not a text"));
    assert_eq!(results[3], of("S needs a number, not a text"));
    assert_eq!(results[4], Ok("F\n  |\n".to_string()));
    assert_eq!(results[5], Ok("ZERO\n  |\n".to_string()));
    assert_eq!(results[6], Ok("ZERO\nab|\n".to_string()));
}

/// T0317: names of the program in Japanese (HRLHLHDBCS01S007) are found by the names of the description: Java had
/// the bytes of their UTF-8 as the names of the parameters and items, which a name of the description never is, and
/// in the messages.
#[test]
fn description_parameters_with_japanese_names() {
    shift_jis(|| {
        let linkage = "01 入力.\n 05 名前 PIC X(4).\n 05 数 PIC 9(3).";
        let toml = "[[parameters]]\nname = '入力'\nrest = 'initialized'\n[parameters.values]\n'名前' = 'ab'\n";
        assert_eq!(filled(linkage, "入力", "DISPLAY 名前 '|' 数 '|'.", toml), Ok("ab  |000|\n".to_string()));
        let toml = "[[parameters]]\nname = '入力'\n[parameters.values]\n'名前' = 'ab'\n";
        assert_eq!(filled(linkage, "入力", "DISPLAY 名前.", toml), Err("the description of the input does not tell what is in 入力 from byte 5 on: it needs more values, or `rest`".to_string()));
    });
}

/// T0317: with `parm` the interpreter calls the program with the 2 bytes of the length and the bytes of the text only:
/// a place which goes beyond them ends the run where it is used, read or written (`range_at`, `beyond_parameter`; the
/// test `parameters` of crates/cobaltite-interp/tests/described.rs), and so does Java (`Cobol.reach` before each
/// statement), with the same words; what is within, `C(1:L)`, is used as in the interpreter.
#[test]
fn description_parm_shorter_than_the_parameter() {
    let main = |procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(100).\nLINKAGE SECTION.\n\
             01 P.\n 05 L PIC S9(4) COMP.\n 05 C PIC X(100).\nPROCEDURE DIVISION USING P.\nDISPLAY 'BEFORE'.\n{procedure}\nDISPLAY 'AFTER'.\nGOBACK.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC X(102).\nPROCEDURE DIVISION USING Q.\nDISPLAY 'IN SUB'.\nGOBACK.\n\
             END PROGRAM SUB.\nEND PROGRAM MAIN.\n"
        );
        model_with(&source, None)
    };
    let toml = description("parm = 'A,42'\n");
    let (out, result, _) = ran(&[main("DISPLAY L '[' C(1:L) ']'. MOVE 'xy' TO C(1:2). DISPLAY C(1:L).")], false, Some(&toml));
    assert_eq!((out.as_str(), result), ("BEFORE\n+0004[A,42]\nxy42\nAFTER\n", Ok(0)));
    let beyond = |what: &str| Err(format!("{what} goes up to byte 102, but the program was called with something of 6 bytes"));
    for (procedure, what) in [
        ("DISPLAY C.", "C"),
        ("MOVE SPACES TO C.", "C"),
        ("MOVE C TO W.", "C"),
        ("MOVE C(1:4) TO W.", "C"),
        ("MOVE C(1:5) TO W.", "C"),
        ("INITIALIZE P.", "P"),
        ("CALL 'SUB' USING P.", "P"),
        ("IF C = SPACES DISPLAY 'SPACES' END-IF.", "C"),
    ] {
        let (out, result, _) = ran(&[main(procedure)], false, Some(&toml));
        let expected = match procedure {
            "MOVE C(1:4) TO W." => Ok(0),
            "MOVE C(1:5) TO W." => Err("C goes up to byte 7, but the program was called with something of 6 bytes".to_string()),
            _ => beyond(what),
        };
        let shown = if expected.is_ok() { "BEFORE\nAFTER\n" } else { "BEFORE\n" };
        assert_eq!((out.as_str(), result), (shown, expected), "{procedure}");
    }
}

/// T0317 review: the program is called with the bytes of the record of a parameter (`described.rs`: `record.size`),
/// which a longer REDEFINES after it passes: the interpreter ends the run where PX is used (`beyond_parameter`), and so
/// does Java. A parameter left out is not known here, as these tests record the statements of SQL; without that it is
/// missing (`messages_of_unknown_parameters_show_japanese_data_names`).
#[test]
fn description_parameters_shorter_than_their_area() {
    let main = |procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X(4).\n01 PX REDEFINES P PIC X(10).\n01 Q PIC X(2).\n\
             PROCEDURE DIVISION USING P Q.\nDISPLAY 'BEFORE'.\n{procedure}\nDISPLAY 'AFTER'.\n"
        );
        model_with(&source, None)
    };
    let toml = description("[[parameters]]\nname = 'P'\nvalue = 'abcd'\n");
    let cases: [(&str, Result<i32, String>); 4] = [
        ("DISPLAY P PX(1:4).", Ok(0)),
        ("DISPLAY PX.", Err("PX goes up to byte 10, but the program was called with something of 4 bytes".to_string())),
        ("MOVE SPACES TO PX.", Err("PX goes up to byte 10, but the program was called with something of 4 bytes".to_string())),
        // The tests record the statements of SQL, for which a parameter left out is there, but not known.
        ("DISPLAY Q.", Err("Q is used, but what is in it is not known, as it comes from the parameter Q, which the description of the input does not have".to_string())),
    ];
    for (procedure, expected) in cases {
        let (out, result, _) = ran(&[main(procedure)], false, Some(&toml));
        let shown = match (&expected, procedure) {
            (Ok(_), _) => "BEFORE\nabcdabcd\nAFTER\n",
            _ => "BEFORE\n",
        };
        assert_eq!((out.as_str(), result), (shown, expected), "{procedure}");
    }
}

/// T0317 review: the items which the description can name are made in methods of 100 each, not in `main`, whose code
/// a method of Java has at most 64 KB of: a program with 5000 items of WORKING-STORAGE and a parameter of 500 compiles
/// and gets its parameter.
#[test]
fn description_parameters_of_a_program_with_many_items() {
    let working: String = (0..5000).map(|i| format!("01 W{i} PIC X.\n")).collect();
    let linkage: String = (0..500).map(|i| format!(" 05 F{i} PIC 9.\n")).collect();
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{working}LINKAGE SECTION.\n01 P.\n{linkage}\
         PROCEDURE DIVISION USING P.\nDISPLAY F0 F499 P(250:3).\n"
    );
    let toml = description("[[parameters]]\nname = 'P'\nrest = 'initialized'\n[parameters.values]\nF499 = 7\n");
    let (out, result, _) = ran(&[model_with(&source, None)], false, Some(&toml));
    assert_eq!((out.as_str(), result), ("07000\n", Ok(0)));
}

/// The probe of [`raw_route_scanner_rows_and_refusals_t0350`]: it calls `CobolDatabase.bound`, `asBytes`, `bytesSent` and
/// `withoutOrai18n` of the runtime, and writes what they give, characters other than ASCII as `\uXXXX`.
const RAW_ROUTE_PROBE: &str = r#"import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

public class RawRoute {
    static String esc(String s) {
        StringBuilder out = new StringBuilder();
        for (char c : s.toCharArray()) {
            if (c == '\n') {
                out.append("\\n");
            } else if (c < 0x80) {
                out.append(c);
            } else {
                out.append(String.format("\\u%04X", (int) c));
            }
        }
        return out.toString();
    }

    static void marks(String text, int... raw) {
        CobolDescription.Pair<String, List<String>> b = CobolDatabase.bound(text);
        boolean[] bytes = new boolean[b.second.size()];
        for (int r : raw) {
            bytes[r - 1] = true;
        }
        System.out.println(esc(b.second + " " + CobolDatabase.asBytes(b.first, bytes)));
    }

    static CobolDatabase.Bind text(String value, byte... sent) {
        CobolDatabase.Bind b = new CobolDatabase.Bind(value, "Text");
        b.sent = sent.length == 0 ? null : sent;
        return b;
    }

    static void rows(String what, String set, CobolDatabase.Bind... column) {
        List<List<CobolDatabase.Bind>> rows = new ArrayList<>();
        for (CobolDatabase.Bind b : column) {
            rows.add(List.of(b));
        }
        try {
            boolean[] out = CobolDatabase.bytesSent(rows, set);
            StringBuilder s = new StringBuilder(what + ": " + Arrays.toString(out));
            for (List<CobolDatabase.Bind> row : rows) {
                if (out[0]) {
                    byte[] raw = CobolDatabase.rawBytes(row.get(0), set, 1);
                    s.append(' ');
                    if (raw == null) {
                        s.append("NULL");
                    } else {
                        for (byte x : raw) {
                            s.append(String.format("%02X", x & 0xFF));
                        }
                    }
                }
            }
            System.out.println(esc(s.toString()));
        } catch (CobolDatabase.Failed f) {
            System.out.println(esc(what + ": " + f.getMessage()));
        }
    }

    public static void main(String[] a) {
        marks("INSERT INTO T VALUES (:A, ':B', 'it''s', :C)", 1, 2);
        marks("SELECT X FROM T WHERE K = :A -- :B\n AND L = :C", 2);
        marks("DELETE FROM T WHERE K = :A /* :B */", 2);
        marks("UPDATE T SET X = :A /* it's :B */ WHERE Y = :C", 1);
        StringBuilder ten = new StringBuilder("INSERT INTO T VALUES (");
        for (int i = 1; i <= 10; i++) {
            ten.append(i == 1 ? "" : ", ").append(":A").append(i);
        }
        ten.append(')');
        marks(ten.toString(), 1);
        marks(ten.toString(), 10);
        CobolDatabase.Bind b8790 = text("\u2252", (byte) 0x87, (byte) 0x90);
        rows("no route", null, b8790);
        rows("unknown bytes", "JA16SJIS", b8790, text("\u3042"), text("AB"), text(null));
        rows("one long", "JA16SJIS", text("\u3042".repeat(1001), new byte[2002]));
        rows("long beside", "JA16SJIS", b8790, text("\u3042".repeat(1001)));
        rows("replaced", "JA16SJIS", b8790, text("\uD55C"));
        rows("not in the set", "JA16SJIS", b8790, text("\u00EA"));
        rows("no text", "JA16SJIS", b8790, new CobolDatabase.Bind("1", "Number"));
        System.out.println(CobolDatabase.withoutOrai18n("ORA-17056", false));
        System.out.println(CobolDatabase.withoutOrai18n("ORA-17056", true));
    }
}
"#;

/// T0350 review: the scanner by which `CobolDatabase.asBytes` wraps the marks `:n` of host variables which go as RAWs in
/// UTL_RAW.CAST_TO_VARCHAR2 at a database in JA16SJIS reads quotes as `bound` does (`quoteEnd`), so both see the same marks:
/// a doubled quote, a mark in a quote, `--` and `/* */` comments (in which `bound`, as `database::bound`, sees host variables
/// too), a quote in a comment, `:10` beside `:1`. `bytesSent`: no RAWs where the driver keeps the bytes; a text without known
/// bytes beside a row of X'8790' goes as its characters in JA16SJIS (X'82A0'; 한, which it has not, as X'8148', as
/// Oracle Free 23.26.4 stores it, `encode_sjis` of nls.rs), ASCII as it is, NULL as NULL; refused beside
/// it: more than the 2000 bytes of a RAW, a character which goes to no code (ê, `TO_GARBLED_SJIS`), no text. The refusal of
/// ORA-17056 says a second logon only after one which worked.
#[test]
fn raw_route_scanner_rows_and_refusals_t0350() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("raw-route-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("RawRoute.java"), RAW_ROUTE_PROBE).unwrap();
    javac(&folder, &["RawRoute.java".to_string()], Some(runtime()));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let out = Command::new("java").arg("-cp").arg(format!("{}{separator}{}", folder.display(), runtime().display())).arg("RawRoute").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let shown = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    // With NVL to an empty text of a bind variable of its own, bound as one of more than 4000 bytes (T0623).
    let raw = |n: usize| format!("NVL(UTL_RAW.CAST_TO_VARCHAR2(:{n}), :E{n})");
    let names: Vec<String> = (1..=10).map(|i| format!("A{i}")).collect();
    let ten = |wrapped: usize| {
        let marks: Vec<String> = (1..=10).map(|i| if i == wrapped { raw(i) } else { format!(":{i}") }).collect();
        format!("[{}] INSERT INTO T VALUES ({})", names.join(", "), marks.join(", "))
    };
    let refused = |what: &str, why: &str| {
        format!(
            "{what}: not supported in Java: the text of the bind variable 1, which goes as a RAW in UTL_RAW.CAST_TO_VARCHAR2 at a database in the \
             character set of NLS_LANG whose bytes the JDBC driver converts, as the text of another row of it does, but {why} (T0350)"
        )
    };
    let expected = [
        format!("[A, C] INSERT INTO T VALUES ({}, ':B', 'it''s', {})", raw(1), raw(2)),
        format!("[A, B, C] SELECT X FROM T WHERE K = :1 -- {}\\n AND L = :3", raw(2)),
        format!("[A, B] DELETE FROM T WHERE K = :1 /* {} */", raw(2)),
        format!("[A] UPDATE T SET X = {} /* it's :B */ WHERE Y = :C", raw(1)),
        ten(1),
        ten(10),
        "no route: [false]".to_string(),
        "unknown bytes: [true] 8790 82A0 4142 NULL".to_string(),
        "one long: [false]".to_string(),
        refused("long beside", "has 2002 bytes, more than the 2000 of a RAW"),
        "replaced: [true] 8790 8148".to_string(),
        refused("not in the set", "has a character which JA16SJIS does not have (\\u00EA)"),
        refused("no text", "is no text but of the kind Number"),
        "not supported in Java without orai18n.jar: a connection to a database whose character set the Oracle JDBC driver takes only with \
         orai18n.jar (ORA-17056); it is the first logon of this JVM: put orai18n.jar of the version of ojdbc11 on the class path"
            .to_string(),
        "not supported in Java without orai18n.jar: a connection to a database whose character set the Oracle JDBC driver takes only with \
         orai18n.jar (ORA-17056); a logon of this JVM worked before it, and ojdbc11 fails a second logon in the same JVM without orai18n.jar \
         at a database in JA16SJIS, such as for AT a database: put orai18n.jar of the version of ojdbc11 on the class path"
            .to_string(),
    ];
    assert_eq!(shown.lines().collect::<Vec<_>>(), expected.iter().map(String::as_str).collect::<Vec<_>>());
    let _ = std::fs::remove_dir_all(&folder);
}

/// The probe of [`charf_cast_to_char_and_its_refusals_t0352`]: it calls `CobolDatabase.fixedChars` and `asBytes` of the
/// runtime for one column of CHARF binds ("Char") and writes the sizes of the casts, the text, or the refusal.
const FIXED_CHARS_PROBE: &str = r#"import java.util.ArrayList;
import java.util.List;

public class FixedChars {
    static CobolDatabase.Bind charf(String value, byte[] sent) {
        CobolDatabase.Bind b = new CobolDatabase.Bind(value, "Char");
        b.sent = sent;
        return b;
    }

    static void column(String what, boolean raw, boolean kept, CobolDatabase.Bind... binds) {
        List<List<CobolDatabase.Bind>> rows = new ArrayList<>();
        for (CobolDatabase.Bind b : binds) {
            rows.add(List.of(b));
        }
        boolean[] bytes = {raw};
        try {
            int[] fixed = CobolDatabase.fixedChars(rows, bytes, kept);
            System.out.println(what + ": " + fixed[0] + " " + CobolDatabase.asBytes("SELECT 1 FROM T WHERE C = :1", bytes, fixed));
        } catch (CobolDatabase.Failed f) {
            System.out.println(what + ": " + f.getMessage());
        }
    }

    static byte[] filled(int n, int last) {
        byte[] out = new byte[n];
        java.util.Arrays.fill(out, (byte) 0x20);
        out[0] = (byte) 0x82;
        out[1] = (byte) 0xA0;
        out[n - 1] = (byte) last;
        return out;
    }

    public static void main(String[] a) {
        column("ascii", false, true, charf("AB   ", null));
        column("bytes kept", false, true, charf("x", filled(5, 0x20)));
        column("raw", true, false, charf("x", filled(5, 0x20)));
        column("2000", false, true, charf("x", filled(2000, 0x20)), charf("y", filled(3, 0x20)));
        column("2500", false, true, charf("x", filled(2500, 0x20)));
        column("raw 2001", true, false, charf("x", filled(2001, 0x20)));
        String wide = "\u3042".repeat(1000);
        column("characters", false, true, charf(wide, wide.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        column("half", true, false, charf("x", filled(5, 0x82)));
        column("half kept", false, true, charf("x", filled(5, 0x82)));
        column("text", true, false, new CobolDatabase.Bind("x", "Text"));
    }
}
"#;

/// The probe of `raw_route_returning_and_block_wrap_t0353`.
const RAW_RETURNING_PROBE: &str = r#"import java.util.List;

public class RawReturning {
    static CobolDatabase.Returning r(String kind) {
        return new CobolDatabase.Returning(kind);
    }

    static void returning(String text, int binds, CobolDatabase.Returning... into) {
        try {
            System.out.println(CobolDatabase.returnedRaw(text, binds, List.of(into)).replace("\n", "\\n"));
        } catch (CobolDatabase.Failed f) {
            System.out.println(f.getMessage());
        }
    }

    public static void main(String[] a) throws Exception {
        returning("INSERT INTO T VALUES (:1) RETURNING T, N INTO :2, :3", 1, r("Text"), r("Number"));
        returning("UPDATE T SET A = 1 RETURN SUBSTR(A, 1, ','), /* x, y */ B -- z, w\n INTO :1, :2", 0, r("Number"), r("Text"));
        returning("DELETE FROM T RETURNING A INTO :1, :2", 0, r("Text"), r("Text"));
        System.out.println(CobolDatabase.wrapped("BEGIN :1 := 'A'; :2 := 1; END;", List.of("Text", "Number"), true).text());
        System.out.println(CobolDatabase.wrapped("BEGIN :1 := 'A'; :2 := 1; END;", List.of("Text", "Number"), false).text());
    }
}
"#;

/// T0352: a CHARF whose bytes go as they are (setCHAR where the charsets are equal, or the RAW of T0350 at JA16SJIS) is cast
/// to `CHAR(n BYTE)`, n the most bytes of its rows, so that it compares blank-padded (SQL Language Reference 23, "Blank-Padded
/// and Nonpadded Comparison Semantics"); ASCII goes by setFixedCHAR without a cast, and so does, of any size, a text in AL32UTF8
/// whose characters are its bytes (T0623). Refused: more than the 2000 bytes of a CHAR
/// (SQL Language Reference 23, "CHAR Data Type"), and on the RAW route bytes which end with a JA16SJIS first byte alone, which
/// Oracle Free 23.26.4 drops in that cast (tests/oracle-sjis `invalid-82`). A VARCHAR2 ("Text") is not cast.
#[test]
fn charf_cast_to_char_and_its_refusals_t0352() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fixed-chars-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("FixedChars.java"), FIXED_CHARS_PROBE).unwrap();
    javac(&folder, &["FixedChars.java".to_string()], Some(runtime()));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let out = Command::new("java").arg("-cp").arg(format!("{}{separator}{}", folder.display(), runtime().display())).arg("FixedChars").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let shown = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let over = |n: usize| {
        format!(
            "not supported in Java: the CHARF of the bind variable 1, which goes as the bytes of its host variable and so is cast to a CHAR \
             to be compared blank-padded, has {n} bytes, more than the 2000 of a CHAR (SQL Language Reference 23, \"CHAR Data Type\"; T0352)"
        )
    };
    let expected = [
        "ascii: 0 SELECT 1 FROM T WHERE C = :1".to_string(),
        "bytes kept: 5 SELECT 1 FROM T WHERE C = CAST(:1 AS CHAR(5 BYTE))".to_string(),
        "raw: 5 SELECT 1 FROM T WHERE C = CAST(UTL_RAW.CAST_TO_VARCHAR2(:1) AS CHAR(5 BYTE))".to_string(),
        "2000: 2000 SELECT 1 FROM T WHERE C = CAST(:1 AS CHAR(2000 BYTE))".to_string(),
        format!("2500: {}", over(2500)),
        format!("raw 2001: {}", over(2001)),
        "characters: 0 SELECT 1 FROM T WHERE C = :1".to_string(),
        "half: not supported in Java: the CHARF of the bind variable 1 ends with X'82', the first byte of a JA16SJIS character without \
         its second; its bytes go as RAW and are cast to a CHAR to be compared blank-padded, and Oracle Free 23.26 drops such a byte in \
         that cast, so the value stored would not be the bytes of the host variable (T0352)"
            .to_string(),
        "half kept: 5 SELECT 1 FROM T WHERE C = CAST(:1 AS CHAR(5 BYTE))".to_string(),
        "text: 0 SELECT 1 FROM T WHERE C = NVL(UTL_RAW.CAST_TO_VARCHAR2(:1), :E1)".to_string(),
    ];
    assert_eq!(shown.lines().collect::<Vec<_>>(), expected.iter().map(String::as_str).collect::<Vec<_>>());
    let _ = std::fs::remove_dir_all(&folder);
}

/// At a database in JA16SJIS, whose bytes the JDBC driver converts, Java gets each text of
/// RETURNING as the pieces of DUMP of TO_CHAR of its expression (SQL Language Reference 19, DUMP,
/// GUID-A05793C9), with the marks of INTO one for each piece, and refuses RETURNING whose
/// expressions it does not read as many as INTO has; a block gives back a text as
/// UTL_RAW.CAST_TO_RAW of its variable (PL/SQL Packages and Types Reference 19, UTL_RAW,
/// GUID-E837A246), as the driver drops a first byte at the end of a text (GUID-B53EF51C, T0353).
/// At a database, `tests/oracle-sjis` (returning-4182, block-4182).
#[test]
fn raw_route_returning_and_block_wrap_t0353() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("raw-returning-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("RawReturning.java"), RAW_RETURNING_PROBE).unwrap();
    javac(&folder, &["RawReturning.java".to_string()], Some(runtime()));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let out = Command::new("java").arg("-cp").arg(format!("{}{separator}{}", folder.display(), runtime().display())).arg("RawReturning").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let shown = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let dumped = |e: &str| (0..33).map(|p| format!("DUMP(TO_CHAR({e}), 16, {}, 1000)", p * 1000 + 1)).collect::<Vec<_>>().join(", ");
    let marks = |from: usize, to: usize| (from..=to).map(|k| format!(":{k}")).collect::<Vec<_>>().join(", ");
    let expected = [
        format!("INSERT INTO T VALUES (:1) RETURNING {}, N INTO {}", dumped("T"), marks(2, 35)),
        format!("UPDATE T SET A = 1 RETURN SUBSTR(A, 1, ','), {} INTO {}", dumped("B"), marks(1, 34)),
        "not supported in Java: RETURNING whose expressions the runtime does not read as 2, as many as INTO has, at a database of the \
         character set of NLS_LANG whose bytes the JDBC driver converts, where it gets each text as the bytes which DUMP gives of its \
         expression (T0353)"
            .to_string(),
        "DECLARE Q1 VARCHAR2(8191 CHAR) := :i1; Q2 NUMBER := :i2; BEGIN BEGIN Q1 := 'A'; Q2 := 1; END; :o1 := UTL_RAW.CAST_TO_RAW(Q1); :o2 := Q2; END;"
            .to_string(),
        "DECLARE Q1 VARCHAR2(8191 CHAR) := :i1; Q2 NUMBER := :i2; BEGIN BEGIN Q1 := 'A'; Q2 := 1; END; :o1 := Q1; :o2 := Q2; END;".to_string(),
    ];
    assert_eq!(shown.lines().collect::<Vec<_>>(), expected.iter().map(String::as_str).collect::<Vec<_>>());
    let _ = std::fs::remove_dir_all(&folder);
}

/// The probe of `a_text_bind_where_nls_lang_is_another_set_guid_2a4c92cd`.
const TEXT_BIND_PROBE: &str = r#"import java.util.List;

public class TextBind {
    public static void main(String[] a) throws Exception {
        for (String c : new String[] {null, "UTF8", "JA16EUC", "JA16SJISTILDE", "US7ASCII"}) {
            System.out.println("client " + c + " " + CobolDatabase.clientBind(c));
        }
        String[][] pairs = {{"US7ASCII", "AL32UTF8"}, {"JA16SJIS", "AL32UTF8"}, {"US7ASCII", "JA16SJIS"}, {"JA16SJISTILDE", "JA16SJIS"}, {"US7ASCII", "WE8ISO8859P1"}};
        for (String[] p : pairs) {
            System.out.println("plsql " + p[0] + " " + p[1] + " " + CobolDatabase.textBind(p[0], p[1]));
        }
        String ascii = "a".repeat(8190);
        String kana = "\u30A2".repeat(8190);
        System.out.println("cut " + CobolDatabase.mayBeCut(ascii, "US7ASCII") + " " + CobolDatabase.mayBeCut(ascii + "a", "US7ASCII") + " "
                + CobolDatabase.mayBeCut(kana, "JA16SJIS") + " " + CobolDatabase.mayBeCut(kana + "a", "JA16SJIS") + " "
                + CobolDatabase.mayBeCut(kana + "a", null) + " " + CobolDatabase.mayBeCut("a".repeat(32760), null) + " "
                + CobolDatabase.mayBeCut("a".repeat(32761), null));
        System.out.println("cut to " + CobolDatabase.cutTo("a".repeat(8192), "US7ASCII", 8191).length() + " " + CobolDatabase.cutTo(kana + "\u30A2\u30A2", "JA16SJIS", 16382).length() + " " + CobolDatabase.cutTo("\u00E9".repeat(8192), "US7ASCII", 8191).length() + " " + CobolDatabase.mayBeCut("\u00E9".repeat(8190), "US7ASCII"));
        System.out.println(CobolDatabase.wrapped("BEGIN :1 := 'A'; END;", List.of("Text"), false, k -> " VARCHAR2(24573 BYTE)").text());
        int[][] sized = {{8191, 1}, {8192, 1}, {32767, 1}, {32768, 1}, {32764, 4}, {32765, 4}, {16383, 2}, {32767, 2}, {24574, 3}, {32767, 3}, {40000, 1}, {0, 4}};
        StringBuilder chars = new StringBuilder("chars");
        for (int[] s : sized) {
            chars.append(' ').append(CobolDatabase.textChars(s[0], s[1]));
        }
        System.out.println(chars);
        int[][] given = {{1, 100, 1}, {1, 8191, 1}, {1, 8192, 1}, {1, 40000, 1}, {40000, 40000, 1}, {1, 16382, 2}, {1, 16383, 2}, {1, 40000, 2}, {32767, 40000, 2}, {1, 40000, 3}, {1, 40000, 4}, {9000, 0, 1}, {0, 9000, 1}};
        StringBuilder block = new StringBuilder("given");
        for (int[] s : given) {
            block.append(' ').append(CobolDatabase.givenChars(s[0], s[1], s[2]));
        }
        System.out.println(block);
        System.out.println("cut sized " + CobolDatabase.mayBeCut("a".repeat(32764), "US7ASCII", 32767) + " " + CobolDatabase.mayBeCut("a".repeat(32767), "US7ASCII", 32767));
    }
}
"#;

/// USQ056 in Java (T0506): where NLS_LANG is not the database character set, OCI binds a text as 8191 characters of NLS_LANG
/// and gives a longer value back cut to the whole characters within those bytes, without an error, while PL/SQL has more bytes
/// for it (measured on Oracle Database Free 23.26.4, T0455; the OCI Programmer's Guide 19c, GUID-2A4C92CD, leaves the size open).
/// Java takes the sizes of run (`client_bind` and `text_bind` of interpreted.rs): the local variable of a text in the wrapped
/// block has the bytes of PL/SQL, so that a longer value ends with ORA-06502 as through OCI; and a value with more bytes than the
/// bind of the client less one widest character, which run cannot tell from a cut one, is cut as OCI does (`cutTo`, a
/// character which NLS_LANG lacks as the one byte of its replacement) and is the point USQ056 (`Jdbc.cutGiven`, through Oracle in cobaltite-cli tests/oracle.rs, `a_text_bind_cut_usq056_with_the_database_t0506`).
#[test]
fn a_text_bind_where_nls_lang_is_another_set_guid_2a4c92cd() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("text-bind-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("TextBind.java"), TEXT_BIND_PROBE).unwrap();
    javac(&folder, &["TextBind.java".to_string()], Some(runtime()));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let out = Command::new("java").arg("-cp").arg(format!("{}{separator}{}", folder.display(), runtime().display())).arg("TextBind").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let shown = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let expected = [
        "client null 32764",
        "client UTF8 24573",
        "client JA16EUC 24573",
        "client JA16SJISTILDE 16382",
        "client US7ASCII 8191",
        "plsql US7ASCII AL32UTF8 24573",
        "plsql JA16SJIS AL32UTF8 32767",
        "plsql US7ASCII JA16SJIS 16382",
        "plsql JA16SJISTILDE JA16SJIS 32764",
        "plsql US7ASCII WE8ISO8859P1 null",
        "cut false true false true false false true",
        "cut to 8191 8191 8191 false",
        "DECLARE Q1 VARCHAR2(24573 BYTE) := :i1; BEGIN BEGIN Q1 := 'A'; END; :o1 := Q1; END;",
        // T0551: as `text_chars` of oracle.rs (`a_text_bind_is_sized_to_its_value_guid_2a4c92cd`, cobaltite-description).
        "chars 8191 32767 32767 32768 8191 8192 16383 16384 10922 10923 40000 8191",
        // T0571: as `given_chars` of oracle.rs (`a_text_bind_of_a_block_has_the_declared_length_4_8`, cobaltite-description).
        "given 8191 8191 32767 32767 40000 8191 16383 16383 16384 10922 8191 32767 32767",
        "cut sized false true",
    ];
    assert_eq!(shown.lines().collect::<Vec<_>>(), expected);
    let _ = std::fs::remove_dir_all(&folder);
}

/// T0029: a CALL of a program which is not given checks the items which it gives first, as `check_known` of the
/// interpreter does before ON EXCEPTION (CALL, HRLHLHPDF902): one whose bytes are not known ends the run, in Java as
/// in the interpreter, also BY CONTENT after a literal. Not known are a parameter which the description of the input
/// does not have (W) and SQLCODE after a dynamic statement of which only part of the text is known. Then, as there is a
/// description of the input which tells nothing of the program, the run ends before ON EXCEPTION too (`Calls::next`).
#[test]
fn call_of_a_program_not_given_checks_what_it_gives_hrlhlhpdf902() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n01 Q PIC X(60). 01 N PIC 9 VALUE 3.
LINKAGE SECTION.\n01 W PIC X(10).\nPROCEDURE DIVISION USING W.\n{procedure}\n"
        )
    };
    let other = "other-sql = { sqlcode = 0 }";
    let run = |procedure: &str| outcome(other, &program(procedure));
    let call = |by: &str| format!("DISPLAY 'ON'. CALL 'NOPE' USING BY CONTENT 'abc' {by} ON EXCEPTION DISPLAY 'X' END-CALL. DISPLAY 'END'.");
    let (out, result, _) = run(&call("BY CONTENT N"));
    assert_eq!((out.as_str(), result), ("ON\n", Err("there is no program \"NOPE\", and nothing about it in the description of the input".to_string())));
    let missing = "W is used, but what is in it is not known, as it comes from the parameter W, which the description of the input does not have";
    for by in ["BY CONTENT W", "BY REFERENCE W"] {
        let (out, result, _) = run(&call(by));
        assert_eq!((out.as_str(), result), ("ON\n", Err(missing.to_string())), "{by}");
    }
    let text = "MOVE 'DELETE FROM T WHERE ' TO Q. MOVE W TO Q(21:10). SQL{EXECUTE IMMEDIATE :Q}.";
    let executed = "an SQL statement of which only part of the text is known: EXECUTE IMMEDIATE :Q";
    let (out, result, _) = run(&format!("{text} {}", call("BY CONTENT SQLCODE")));
    assert_eq!((out.as_str(), result), ("ON\n", Err(format!("SQLCODE is used, but what is in it is not known, as it comes from {executed}"))));
}

/// The probe of `dbms_sql_route_for_long_and_cursor_variables_t0357`.
const DBMS_SQL_PROBE: &str = r#"import java.util.List;

public class DbmsRoute {
    public static void main(String[] a) throws Exception {
        CobolDatabase.Wrapped w = CobolDatabase.wrapped("BEGIN OPEN :1 FOR SELECT T FROM X; :2 := 1; END;", List.of("Cursor", "Number"), true);
        System.out.println(w.text());
        System.out.println(w.slots());
        System.out.println(CobolDatabase.dbmsFetched(new int[] {2, 1, 8, 96}, List.of(false, false, false, true)));
        System.out.println(java.util.Arrays.toString(CobolDatabase.dbmsTypes("2,1,8,96,")));
        java.sql.SQLException e = new java.sql.SQLException("ORA-01476: divisor is equal to zero\nORA-06512: at \"COBALTITE.CBL_F\", line 3\nORA-06512: at \"SYS.DBMS_SQL\", line 1955\nORA-06512: \u884c1\nORA-06512: at line 1", "22012", 1476);
        System.out.println(CobolDatabase.withoutBlockLines(e).getMessage().replace("\n", "|") + " " + CobolDatabase.withoutBlockLines(e).getErrorCode());
    }
}
"#;

/// At a database in JA16SJIS, whose bytes the JDBC driver converts, Java reads a query with a LONG
/// column and a cursor variable through DBMS_SQL (T0357): the block of a cursor variable has it
/// as a local REF CURSOR, which after the block becomes a cursor of DBMS_SQL (TO_CURSOR_NUMBER,
/// PL/SQL Packages and Types Reference 19, DBMS_SQL, GUID-C105E213) where DESCRIBE_COLUMNS2
/// (GUID-D78D23FA; names of up to 32767 bytes, those of DESCRIBE_COLUMNS, GUID-E7924792, have 32) finds CHAR data and else NUMBER columns only, defined there (DEFINE_COLUMN,
/// GUID-7D8E4D94), a LONG too as a VARCHAR2, else a REF CURSOR again (TO_REFCURSOR, GUID-6006977D);
/// each FETCH gets a row by a block, each text as UTL_RAW.CAST_TO_RAW (GUID-E837A246), a LONG with
/// the column_error of COLUMN_VALUE (GUID-4BD2A96C), ORA-01406 above 32767 bytes. At a database,
/// `tests/oracle-sjis` (longcolumn-4182, curvar-4182, dbms-4182).
#[test]
fn dbms_sql_route_for_long_and_cursor_variables_t0357() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("dbms-route-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("DbmsRoute.java"), DBMS_SQL_PROBE).unwrap();
    javac(&folder, &["DbmsRoute.java".to_string()], Some(runtime()));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let out = Command::new("java").arg("-cp").arg(format!("{}{separator}{}", folder.display(), runtime().display())).arg("DbmsRoute").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let shown = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(lines.len(), 5, "{shown}");
    // The block: Q1 a local REF CURSOR on the first line, the conversion after the block, each mark once.
    assert!(lines[0].starts_with("DECLARE Q1 SYS_REFCURSOR; Q2 NUMBER := :i2; BEGIN BEGIN OPEN Q1 FOR SELECT T FROM X; Q2 := 1; END; DECLARE COBALTITE_N INTEGER;"), "{}", lines[0]);
    for part in [
        " BEGIN IF Q1%ISOPEN THEN COBALTITE_N := DBMS_SQL.TO_CURSOR_NUMBER(Q1); DBMS_SQL.DESCRIBE_COLUMNS2(COBALTITE_N, COBALTITE_C, COBALTITE_D);",
        " IF COBALTITE_D(COBALTITE_J).col_type IN (1, 8, 96) AND COBALTITE_D(COBALTITE_J).col_charsetform = 1 THEN COBALTITE_OK := TRUE;",
        " IF COBALTITE_D(COBALTITE_J).col_type = 2 THEN DBMS_SQL.DEFINE_COLUMN(COBALTITE_N, COBALTITE_J, COBALTITE_M); ELSE DBMS_SQL.DEFINE_COLUMN(COBALTITE_N, COBALTITE_J, COBALTITE_V, 32767); END IF; END LOOP;",
        " ELSE COBALTITE_R := DBMS_SQL.TO_REFCURSOR(COBALTITE_N); COBALTITE_N := NULL; COBALTITE_T := NULL; END IF; ELSE COBALTITE_R := Q1; END IF;",
        " :n1 := COBALTITE_N; :t1 := COBALTITE_T; :r1 := COBALTITE_R; EXCEPTION WHEN OTHERS THEN IF COBALTITE_N IS NOT NULL THEN IF DBMS_SQL.IS_OPEN(COBALTITE_N) THEN \
         DBMS_SQL.CLOSE_CURSOR(COBALTITE_N); END IF; END IF; RAISE; END; :o2 := Q2; END;",
    ] {
        assert!(lines[0].contains(part), "{part} not in {}", lines[0]);
    }
    for mark in [":n1", ":t1", ":r1", ":i2", ":o2"] {
        assert_eq!(lines[0].matches(mark).count(), 1, "{mark} in {}", lines[0]);
    }
    assert_eq!(lines[1], "[Slot[k=2, how=In], Slot[k=1, how=CursorNumber], Slot[k=1, how=CursorTypes], Slot[k=1, how=CursorRows], Slot[k=2, how=Out]]");
    assert_eq!(
        lines[2],
        "DECLARE COBALTITE_N INTEGER := :1; COBALTITE_F INTEGER; COBALTITE_V VARCHAR2(32767); COBALTITE_M NUMBER; COBALTITE_E NUMBER; COBALTITE_A INTEGER; \
         BEGIN COBALTITE_F := DBMS_SQL.FETCH_ROWS(COBALTITE_N); :2 := COBALTITE_F; IF COBALTITE_F > 0 THEN \
         DBMS_SQL.COLUMN_VALUE(COBALTITE_N, 1, COBALTITE_M); :c1 := COBALTITE_M; \
         DBMS_SQL.COLUMN_VALUE(COBALTITE_N, 2, COBALTITE_V); :c2 := UTL_RAW.CAST_TO_RAW(COBALTITE_V); \
         DBMS_SQL.COLUMN_VALUE(COBALTITE_N, 3, COBALTITE_V, COBALTITE_E, COBALTITE_A); :c3 := UTL_RAW.CAST_TO_RAW(COBALTITE_V); :e3 := COBALTITE_E; :a3 := COBALTITE_A; \
         DBMS_SQL.COLUMN_VALUE(COBALTITE_N, 4, COBALTITE_V); :c4 := TO_NCHAR(COBALTITE_V); END IF; END;"
    );
    assert_eq!(lines[3], "[2, 1, 8, 96]");
    // The lines of ORA-06512 of SYS.DBMS_SQL and of the runtime's own block go, in English or Japanese (\u884c, "line"), as OCI runs the query
    // itself; that of a function which the query calls stays (dbms-error-4182).
    assert_eq!(lines[4], "ORA-01476: divisor is equal to zero|ORA-06512: at \"COBALTITE.CBL_F\", line 3 1476");
    let _ = std::fs::remove_dir_all(&folder);
}

/// The probe of `raw_route_host_tables_of_blocks_t0358`.
const BLOCK_TABLE_PROBE: &str = r#"import java.util.List;

public class BlockTables {
    static void wrapped(String text, List<String> kinds) {
        try {
            CobolDatabase.Wrapped w = CobolDatabase.wrapped(text, kinds, true);
            System.out.println(w.text());
            System.out.println(w.slots());
        } catch (CobolDatabase.Failed f) {
            System.out.println(f.getMessage());
        }
    }

    static CobolDatabase.Bind text(String value, byte[] sent) {
        CobolDatabase.Bind b = new CobolDatabase.Bind(value, "Text");
        b.sent = sent;
        return b;
    }

    static void hex(List<CobolDatabase.Bind> column) {
        try {
            System.out.println(java.util.Arrays.toString(CobolDatabase.tableHex(CobolDatabase.Bound.table("Varchar2", column), 2, "JA16SJIS")));
        } catch (CobolDatabase.Failed f) {
            System.out.println(f.getMessage());
        }
    }

    public static void main(String[] a) throws Exception {
        wrapped("BEGIN :1(1) := :1 (2) || 'A'; :2 := :1.COUNT; END;", List.of("TextTable", "Number"));
        wrapped("BEGIN P(:1); END;", List.of("TextTable"));
        hex(java.util.Arrays.asList(text("AB", null), text(null, null), text("\u2252", new byte[] {(byte) 0x87, (byte) 0x90}), text("\u3042", null)));
        hex(List.of(text("A".repeat(16384), null)));
        java.sql.SQLException e = new java.sql.SQLException("ORA-01476: divisor is equal to zero\nORA-06512: at line 1\nORA-06512: at \"SYS.DBMS_SQL\", line 1955\nORA-06512: at line 1\n\nhttps://docs.oracle.com/error-help/db/ora-01476/", "22012", 1476);
        System.out.println(CobolDatabase.withoutBlockLines(e).getMessage().replace("\n", "|"));
    }
}
"#;

/// At a database in JA16SJIS, whose bytes the JDBC driver converts, a host table of VARCHAR2 in a
/// block of PL/SQL (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13) is a local table of the wrap
/// of the block (T0358): its elements come from a bound table of the hexadecimal characters of
/// their bytes by UTL_RAW.CAST_TO_VARCHAR2 (PL/SQL Packages and Types Reference 19, UTL_RAW,
/// GUID-E972F35F) and go back into another by UTL_RAW.CAST_TO_RAW (GUID-E837A246), in the same
/// places, as the driver gives the elements of a PL/SQL table only as characters, from which a
/// first byte at the end has gone (GUID-B53EF51C). A use of the table other than by its elements or
/// methods is refused before the block runs; the bytes of an element are those of its host
/// variable, else its characters in JA16SJIS, at most 16383. An error at a FETCH through DBMS_SQL
/// (FETCH_ROWS, GUID-B086571D) loses only the last lines ORA-06512, of the runtime's own block and
/// of SYS.DBMS_SQL: a line without a unit before them, of a function of a WITH, stays. At a
/// database, `tests/oracle-sjis` (blocktable-4182, blocktable-8790, blocktable-whole,
/// curvar-with-4182).
#[test]
fn raw_route_host_tables_of_blocks_t0358() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("block-tables-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("BlockTables.java"), BLOCK_TABLE_PROBE).unwrap();
    javac(&folder, &["BlockTables.java".to_string()], Some(runtime()));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let out = Command::new("java").arg("-cp").arg(format!("{}{separator}{}", folder.display(), runtime().display())).arg("BlockTables").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let shown = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(lines.len(), 6, "{shown}");
    assert_eq!(
        lines[0],
        "DECLARE TYPE COBALTITE_TT IS TABLE OF VARCHAR2(8000 CHAR) INDEX BY BINARY_INTEGER; \
         TYPE COBALTITE_HT IS TABLE OF VARCHAR2(32766) INDEX BY BINARY_INTEGER; COBALTITE_HI PLS_INTEGER; \
         Q1 COBALTITE_TT; COBALTITE_H1 COBALTITE_HT; Q2 NUMBER := :i2; \
         BEGIN COBALTITE_H1 := :h1; COBALTITE_HI := COBALTITE_H1.FIRST; WHILE COBALTITE_HI IS NOT NULL LOOP \
         Q1(COBALTITE_HI) := UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW(COBALTITE_H1(COBALTITE_HI))); COBALTITE_HI := COBALTITE_H1.NEXT(COBALTITE_HI); END LOOP; \
         BEGIN Q1(1) := Q1 (2) || 'A'; Q2 := Q1.COUNT; END; \
         COBALTITE_H1.DELETE; COBALTITE_HI := Q1.FIRST; WHILE COBALTITE_HI IS NOT NULL LOOP \
         COBALTITE_H1(COBALTITE_HI) := RAWTOHEX(UTL_RAW.CAST_TO_RAW(Q1(COBALTITE_HI))); COBALTITE_HI := Q1.NEXT(COBALTITE_HI); END LOOP; \
         :g1 := COBALTITE_H1; :o2 := Q2; END;"
    );
    assert_eq!(lines[1], "[Slot[k=2, how=In], Slot[k=1, how=TableIn], Slot[k=1, how=TableOut], Slot[k=2, how=Out]]");
    assert!(lines[2].starts_with("not supported in Java: the host table of the bind variable 1 in a block of PL/SQL other than by its elements, :1(i), or its methods, :1.COUNT,"), "{}", lines[2]);
    assert_eq!(lines[3], "[4142, null, 8790, 82A0]");
    assert_eq!(
        lines[4],
        "not supported in Java: the element 1 of the host table of the bind variable 2 has 16384 bytes, more than the 16383 which go into the block as \
         hexadecimal characters in a VARCHAR2 of PL/SQL (T0358)"
    );
    assert_eq!(lines[5], "ORA-01476: divisor is equal to zero|ORA-06512: at line 1||https://docs.oracle.com/error-help/db/ora-01476/");
    let _ = std::fs::remove_dir_all(&folder);
}

/// The probe of `binds_a_block_may_give_values_in_java_guid_edb24807`.
const GIVEN_PROBE: &str = r#"import java.util.List;

public class GivenValues {
    public static void main(String[] a) throws Exception {
        String[] texts = {
            "BEGIN INSERT INTO T VALUES (:K, :H2); END;",
            "BEGIN :1 := 'Q'; :2 := LENGTH(:1); END;",
            "BEGIN :T(2) := :T(1); END;",
            "BEGIN :X:XI := 'A'; :Y INDICATOR :YI := 'B'; END;",
            "BEGIN SELECT REGEXP_SUBSTR(DUMP(:TXT, 1016), 'A') INTO :OUT FROM DUAL; END;",
            "BEGIN SELECT A INTO :V FROM T WHERE B = :W; END;",
            "BEGIN P(:A, UPPER(:B)); :C := F(:D); END;",
            "BEGIN EXECUTE IMMEDIATE 'X' USING :A, OUT :B, IN OUT :C; END;",
            "CALL PROC(:A)",
            "BEGIN IF (:A = ':B := 1') THEN NULL; END IF; -- :C := 1\n /* :D := 2 */ END;",
        };
        for (String t : texts) {
            System.out.println(java.util.Arrays.toString(CobolDatabase.givenValues(t)));
        }
        CobolDatabase.refuseCharfGiven("BEGIN IF :1 = 'A' THEN SELECT B INTO :2 FROM T; END IF; END;", List.of("Char", "Number"));
        System.out.println("read only: not refused");
        try {
            CobolDatabase.refuseCharfGiven("BEGIN :1 := 'Q'; END;", List.of("Char"));
        } catch (CobolDatabase.Failed f) {
            System.out.println(f.getMessage());
        }
    }
}
"#;

/// The bind variables to which a block of PL/SQL may give a value, in Java as in Rust (`given_values` of
/// cobaltite-description, its test `binds_a_block_may_give_values_guid_edb24807`, the same cases): Java
/// refuses a CHARF host variable among them before the block runs, as not yet (T0387), as `run` binds it
/// as a CHAR of its bytes (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3) and the JDBC driver
/// has no such bind. At a database, tests/oracle-sjis `block-4182.java.out`.
#[test]
fn binds_a_block_may_give_values_in_java_guid_edb24807() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("given-values-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("GivenValues.java"), GIVEN_PROBE).unwrap();
    javac(&folder, &["GivenValues.java".to_string()], Some(runtime()));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let out = Command::new("java").arg("-cp").arg(format!("{}{separator}{}", folder.display(), runtime().display())).arg("GivenValues").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let shown = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(
        lines[..10],
        [
            "[false, false]",
            "[true, true]",
            "[true]",
            "[true, true]",
            "[false, true]",
            "[true, false]",
            "[true, false, true, true]",
            "[false, true, true]",
            "[true]",
            "[false]",
        ],
        "{shown}"
    );
    assert_eq!(lines[10], "read only: not refused");
    assert!(lines[11].starts_with("not supported in Java yet: the CHARF host variable of the bind variable 1, to which"), "{shown}");
    let _ = std::fs::remove_dir_all(&folder);
}
