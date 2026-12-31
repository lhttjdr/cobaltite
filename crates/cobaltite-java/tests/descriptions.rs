//! The description of the input, read in Rust (`cobaltite_description::Description::parse`, which
//! the interpreter uses) and in Java (`CobolDescription.parse`): for `[database]` and its session
//! values (`[database.session]`) both take the same keys and refuse the same with the same
//! messages. Needs a JDK (17 or later).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// Reads a description in Java and writes what it has of `[database]`, as [`ours`] writes it, or
/// the message of its refusal.
const MAIN: &str = r#"
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.Map;
import java.util.TreeMap;

public class ParseDescription {
    public static void main(String[] args) throws Exception {
        PrintStream out = new PrintStream(System.out, true, "UTF-8");
        String text = new String(Files.readAllBytes(Paths.get(args[0])), StandardCharsets.UTF_8);
        try {
            CobolDescription.Description d = CobolDescription.parse(text, "in.toml");
            out.print("OK" + described(d));
        } catch (CobolSql.Wrong w) {
            out.print("ERR " + w.getMessage());
        }
    }

    static String quoted(Object o) {
        return o == null ? "null" : "'" + o.toString().replace("'", "''") + "'";
    }

    static String described(CobolDescription.Description d) {
        StringBuilder sb = new StringBuilder();
        CobolDescription.Database db = d.database;
        if (db != null) {
            sb.append(" version=").append(quoted(db.version())).append(" connect=").append(quoted(db.connect())).append(" plsql=").append(db.plsql());
            CobolDescription.Session s = db.session();
            if (s != null) {
                sb.append(" user=").append(quoted(s.user())).append(" uid=").append(quoted(s.uid()));
                for (Map.Entry<String, String> e : new TreeMap<>(s.userenv()).entrySet()) {
                    sb.append(" ").append(e.getKey()).append("=").append(e.getValue() == null ? "<null>" : e.getValue());
                }
            }
        }
        return sb.toString();
    }
}
"#;

/// Writes what `CobolSql.withoutPassword` shows of each text of a file, and `CobolSql.withoutPasswords` of the values of host variables, one
/// after another with U+0000 between them.
const HIDE: &str = r#"
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.List;

public class HidePasswords {
    public static void main(String[] args) throws Exception {
        PrintStream out = new PrintStream(System.out, false, "UTF-8");
        double all = 0;
        double before = 0;
        int count = 0;
        for (String text : new String(Files.readAllBytes(Paths.get(args[0])), StandardCharsets.UTF_8).split("\\x00", -1)) {
            out.print(CobolSql.withoutPassword(text));
            out.print('\0');
            List<CobolDescription.Pair<String, String>> values = List.of(new CobolDescription.Pair<>(":Q", "p"), new CobolDescription.Pair<>(":NAME", args.length > 1 ? text : "UID=U;PWD=p"));
            for (String executed : new String[] {null, text}) {
                for (CobolDescription.Pair<String, String> v : CobolSql.withoutPasswords(executed == null ? text : "EXECUTE S1 USING :Q", executed, values)) {
                    out.print(v.second + "|");
                }
            }
            out.print('\0');
            // Each kind comes twice, the second time four times as long, which takes about four times the time of the processor.
            double seconds = java.lang.management.ManagementFactory.getThreadMXBean().getCurrentThreadCpuTime() / 1e9 - all;
            all += seconds;
            if (args.length > 1 && count++ % 2 == 1 && seconds > 4 && seconds > 10 * before) {
                throw new IllegalStateException(before + " s, and " + seconds + " s for four times the length: " + text.substring(0, Math.min(60, text.length())));
            }
            before = seconds;
        }
        out.flush();
    }
}
"#;

/// The classes of the runtime of Java, with [`MAIN`] and [`HIDE`], compiled once.
fn classes() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("descriptions-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut files = Vec::new();
        for (name, source) in [
            ("Cobol", cobaltite_java::RUNTIME),
            ("CobolSql", cobaltite_java::SQL),
            ("CobolDescription", cobaltite_java::DESCRIPTION),
            ("CobolDatabase", cobaltite_java::DATABASE),
            ("Unspecified", cobaltite_java::UNSPECIFIED),
            ("HexFloat", cobaltite_java::FLOATS),
            ("Functions", cobaltite_java::FUNCTIONS),
            ("ParseDescription", MAIN),
            ("HidePasswords", HIDE),
        ] {
            files.push(format!("{name}.java"));
            std::fs::write(folder.join(files.last().unwrap()), source).unwrap();
        }
        let made = Command::new("javac")
            .args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-Xlint:all", "-Werror"])
            .args(&files)
            .current_dir(&folder)
            .output()
            .expect("Java is needed for this test: javac and java have to be on the PATH");
        let errors = String::from_utf8_lossy(&made.stderr).into_owned() + &String::from_utf8_lossy(&made.stdout);
        assert!(made.status.success(), "javac in {}:\n{errors}", folder.display());
        folder
    })
}

/// What Java says of a description, of format 1.
fn theirs(text: &str) -> String {
    let text = &format!("format = 1\n{text}");
    let folder = classes();
    let file = folder.join(format!("in-{:x}.toml", fnv(text.as_bytes())));
    std::fs::write(&file, text).unwrap();
    let out = Command::new("java")
        .arg("-XX:-UsePerfData")
        .args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-cp"])
        .arg(folder)
        .arg("ParseDescription")
        .arg(&file)
        .output()
        .expect("Java is needed for this test: javac and java have to be on the PATH");
    let _ = std::fs::remove_file(&file);
    let stdout = String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "Java failed: {stderr}");
    stdout
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3))
}

/// What the Rust says of a description, of format 1, in the words of [`MAIN`].
fn ours(text: &str) -> String {
    let text = &format!("format = 1\n{text}");
    use cobaltite_interp::description::{Description, Plsql};
    let quoted = |s: Option<&str>| match s {
        None => "null".to_string(),
        Some(s) => format!("'{}'", s.replace('\'', "''")),
    };
    match Description::parse(text, "in.toml", Path::new("")) {
        Err(e) => format!("ERR {e}"),
        Ok(d) => {
            let mut out = String::from("OK");
            if let Some(db) = &d.database {
                out.push_str(&format!(
                    " version={} connect={} plsql={}",
                    quoted(db.version.map(|v| v.to_string()).as_deref()),
                    quoted(db.connect.as_deref()),
                    match db.plsql {
                        Plsql::Database => "database",
                        Plsql::Interpreter => "interpreter",
                        Plsql::Mock => "mock",
                    }
                ));
                if let Some(s) = &db.session {
                    out.push_str(&format!(" user={} uid={}", quoted(s.user.as_deref()), quoted(s.uid.map(|u| u.to_string()).as_deref())));
                    for (k, v) in &s.userenv {
                        out.push_str(&format!(" {k}={}", v.as_deref().unwrap_or("<null>")));
                    }
                }
            }
            out
        }
    }
}

/// Both read the same description and say the same: `[database]` and its `[database.session]`.
#[test]
fn database_and_its_session_read_the_same_in_rust_and_java() {
    const INTERPRETER: &str = "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
    // What both accept, with what they have.
    let accepted: &[(&str, &str)] = &[
        (
            &format!("{INTERPRETER}[database.session]\nuser = \"COBALTITE\"\nuid = 136\n[database.session.userenv]\ncurrent_schema = \"APP\"\nPROXY_USER = false\n"),
            "OK version='23' connect=null plsql=interpreter user='COBALTITE' uid='136' CURRENT_SCHEMA=APP PROXY_USER=<null>",
        ),
        (
            "[database]\nkind = \"oracle:26\"\nplsql = \"interpreter\"\nsession = { user = \"A\", uid = 1, userenv = { sid = \"7\", \"SESSION_USER\" = \"B\" } }\n",
            "OK version='26' connect=null plsql=interpreter user='A' uid='1' SESSION_USER=B SID=7",
        ),
        (INTERPRETER, "OK version='23' connect=null plsql=interpreter"),
        // [database] as it was.
        (
            "[database]\nkind = \"oracle\"\n",
            "OK version=null connect=null plsql=mock",
        ),
        (
            "[database]\nkind = \"oracle:23\"\nconnect = \"//h:1521/X\"\n",
            "OK version='23' connect='//h:1521/X' plsql=database",
        ),
        (
            "[database]\nkind = \"oracle:23\"\nconnect = \"//h:1521/X\"\nplsql = \"interpreter\"\n",
            "OK version='23' connect='//h:1521/X' plsql=interpreter",
        ),
    ];
    for (text, expected) in accepted {
        assert_eq!(ours(text), *expected, "in Rust:\n{text}");
        assert_eq!(theirs(text), *expected, "in Java:\n{text}");
    }
    // What both refuse, with the message and the line.
    let refused: &[(&str, &str)] = &[
        (
            "[database]\nkind = \"oracle:23\"\nconnect = \"//h:1521/X\"\nplsql = \"interpreter\"\n[database.session]\nuser = \"A\"\n",
            "database with connect cannot be there with session: the database answers the session functions then",
        ),
        (
            "[database]\nkind = \"oracle:23\"\n[database.session]\nuser = \"A\"\n",
            "session needs plsql = \"interpreter\": without it the description of the input answers the blocks of PL/SQL, not the interpreter",
        ),
        (
            "[database]\nkind = \"oracle:23\"\nplsql = \"mock\"\nsession = { user = \"A\" }\n",
            "session needs plsql = \"interpreter\": without it the description of the input answers the blocks of PL/SQL, not the interpreter",
        ),
        (
            &format!("{INTERPRETER}session = \"A\"\n"),
            "session must be a table",
        ),
        (
            &format!("{INTERPRETER}[database.session]\nfoo = \"A\"\n"),
            "foo is not something which session has",
        ),
        (
            &format!("{INTERPRETER}[database.session]\nuser = 1\n"),
            "user must be a text",
        ),
        (
            &format!("{INTERPRETER}[database.session]\nuid = \"1\"\n"),
            "uid must be an integer, and not too large",
        ),
        (
            &format!("{INTERPRETER}[database.session]\nuid = 3000000000\n"),
            "uid must be an integer, and not too large",
        ),
        (
            &format!("{INTERPRETER}[database.session]\nuserenv = \"x\"\n"),
            "userenv must be a table",
        ),
        (
            &format!("{INTERPRETER}[database.session.userenv]\nSID = 1\n"),
            "userenv.SID must be a text",
        ),
        (
            &format!("{INTERPRETER}[database.session.userenv]\nSID = true\n"),
            "userenv.SID must be a text",
        ),
        (
            &format!("{INTERPRETER}[database.session.userenv]\nNOPE = \"x\"\n"),
            "'NOPE' is not a parameter of USERENV: SYS_CONTEXT('USERENV', 'NOPE') raises ORA-02003",
        ),
        (
            &format!("{INTERPRETER}[database.session.userenv]\n\" CURRENT_SCHEMA \" = \"x\"\n"),
            "' CURRENT_SCHEMA ' is not a parameter of USERENV: SYS_CONTEXT('USERENV', ' CURRENT_SCHEMA ') raises ORA-02003",
        ),
        (
            &format!("{INTERPRETER}[database.session.userenv]\nCONNECTION_CLASS = \"x\"\n"),
            "'CONNECTION_CLASS' is not a parameter of USERENV: SYS_CONTEXT('USERENV', 'CONNECTION_CLASS') raises ORA-02003",
        ),
        (
            &format!("{INTERPRETER}[database.session.userenv]\nsid = \"1\"\nSID = \"2\"\n"),
            "userenv has SID more than once",
        ),
        // [database] as it was.
        (
            "[database]\nkind = \"oracle\"\nconnect = \"//h:1521/X\"\nplsql = \"both\"\n",
            "plsql both is not known: it can be \"database\", \"interpreter\" or \"mock\"",
        ),
        (
            "[database]\nconnect = \"//h:1521/X\"\n",
            "database needs kind, which can be \"oracle\" or \"oracle:\" and the major version, such as \"oracle:23\"",
        ),
        (
            "[database]\nkind = \"oracle:18\"\nplsql = \"interpreter\"\n",
            "not supported: the interpreter of PL/SQL for Oracle Database 18; it is for \"oracle:19\", \"oracle:21\", \"oracle:23\", \"oracle:26\" only",
        ),
        (
            "[other-sql]\nsqlcode = 0\n[database]\nkind = \"oracle:23\"\nconnect = \"//h:1521/X\"\n",
            "database with connect cannot be there with sql or other-sql",
        ),
    ];
    for (text, fragment) in refused {
        let ours = ours(text);
        assert!(ours.starts_with("ERR ") && ours.contains(fragment) && ours.contains("in.toml, line "), "in Rust, {fragment} expected:\n{text}\n{ours}");
        assert_eq!(theirs(text), ours, "in Java:\n{text}");
    }
}

/// Numbers which a description cannot keep are refused with the same words (T0653), and those of 38 digits are taken
/// by both: their digits are in `numbers_of_answers_keep_their_digits_t0653_4_5_4_31`.
#[test]
fn numbers_with_too_many_digits_t0653() {
    let row = |n: &str| format!("[[sql]]\nstatement = 'SELECT A FROM T'\nrows = [[{n}]]\n");
    let with = |n: &str| format!("[[sql]]\nstatement = 'INSERT INTO T VALUES (:A)'\nsqlcode = 0\nwith = {{ A = {n} }}\n");
    let sets = |n: &str| format!("[[sql]]\nstatement = 'BEGIN P(:A); END;'\nsqlcode = 0\nsets = {{ A = {n} }}\n");
    let result_sets = |n: &str| format!("[[sql]]\nstatement = 'CALL P'\nrows = [[1]]\nresult-sets = [[[{n}]]]\n");
    let all: [(fn(&str) -> String, bool); 4] = [(row, true), (with, false), (sets, true), (result_sets, true)];
    let forty = "0.3333333333333333333333333333333333333333";
    for (text, by_oracle) in all {
        // `rows`, `sets` and `result-sets` have what a database gives, so each NUMBER of Oracle, of up to 20 pairs of digits from the point
        // to both sides (SQL Language Reference 10.2, 2-10) from 1E-130 to below 1E126 (23, 2-12); `with` what COBOL has.
        for n in ["0.12345678901234567890123456789012345678", "1e38", "1e-130", "1e125", forty, "1.71428571428571428571428571428571428571", "3.333333333333333333333333333333333333333e-21"] {
            assert_eq!(ours(&text(n)).starts_with("OK"), by_oracle, "{n}: {}", ours(&text(n)));
            assert_eq!(theirs(&text(n)), ours(&text(n)), "{n}");
        }
        if by_oracle {
            for n in ["0.33333333333333333333333333333333333333333", "1.714285714285714285714285714285714285714", "1e126", "1e-131"] {
                let ours = ours(&text(n));
                assert!(ours.starts_with("ERR ") && ours.contains("or be a NUMBER of Oracle, which has 20 pairs of digits on both sides of the point, 39 or 40 digits, from 1e-130 to below 1e126"), "{n}: {ours}");
                assert_eq!(theirs(&text(n)), ours, "{n}");
            }
        }
        for n in ["9223372036854775807", "9223372036854775808.0", "0.1234567890123456789012345678901234567", "1_0.5e3", "-0.0", "0e99999999999"] {
            assert!(ours(&text(n)).starts_with("OK"), "{n}: {}", ours(&text(n)));
            assert_eq!(theirs(&text(n)), ours(&text(n)), "{n}");
        }
        for (n, fragment) in [
            ("9223372036854775808", "9223372036854775808 is too large for an integer of TOML"),
            ("-9_223_372_036_854_775_809", "-9_223_372_036_854_775_809 is too large for an integer of TOML"),
            ("0x8000000000000000", "0x8000000000000000 is too large for an integer of TOML"),
            ("0.123456789012345678901234567890123456789012", if by_oracle { "a number can have 38 digits, those after the point included, or be a NUMBER of Oracle" } else { "a number can have 38 digits, those after the point included, and this one needs more" }),
            ("1e400", "a number can have 38 digits, those after the point included, and this one needs more"),
            ("100e2147483647", "a number can have 38 digits, those after the point included, and this one needs more"),
            ("1e-99999999999", "a number can have 38 digits, those after the point included, "),
        ] {
            let ours = ours(&text(n));
            assert!(ours.starts_with("ERR ") && ours.contains(fragment) && (ours.contains("in.toml, line 4") || ours.contains("in.toml, line 5")), "{n}: {ours}");
            assert_eq!(theirs(&text(n)), ours, "{n}");
        }
    }
}

/// IBM MQ: `[mq]`, which the interpreter and compiled programs take (communication.md, "IBM MQ:
/// the mode \"ibm-mq\""; IBM MQ 9.4 q101640_, the calls), is refused by Java with a clear message:
/// Java stays pure Java and has no client of IBM MQ, so a translated program makes no call of the
/// MQI and the run does not start.
#[test]
fn java_refuses_mq_q101640_() {
    assert!(ours("[mq]\nmode = \"ibm-mq\"\n").starts_with("OK"));
    let java = theirs("[mq]\nmode = \"ibm-mq\"\n");
    assert!(
        java.starts_with("ERR ") && java.contains("mq is not taken by a program translated to Java") && java.contains("Java has no client of IBM MQ") && java.contains("nothing was executed"),
        "{java}"
    );
}

/// DL/I: `[ims]`, which the interpreter and compiled programs take (IMS 13 Application Programming APIs, SC19-3647-01, p. 12; design/dli.md,
/// "Purpose and limits"), is refused by Java before the program starts: also one which could be translated, as its CALL has the name in
/// an item, or a program of the source has the name CBLTDLI (DLI-099, DLI-101).
#[test]
fn java_refuses_ims() {
    let ims = "[ims]\n[[ims.pcbs]]\ntype = \"io\"\n";
    assert!(ours(ims).starts_with("OK"), "{}", ours(ims));
    let java = theirs(ims);
    assert!(java.starts_with("ERR ") && java.contains("ims is not taken by a program translated to Java, which takes only what EXEC SQL needs of a description of the input"), "{java}");
}

/// Hitachi OpenTP1: `[opentp1]`, which the interpreter takes (input/README.md, "OpenTP1";
/// OpenTP1 V7 3000-3-D55-A0 PCBL0114, the services; PCBL0030 and PCBL0129, service programs and their
/// requests; PCBL0168, the services of XATMI), is refused by Java as not there yet, before the program starts.
#[test]
fn java_refuses_opentp1_pcbl0114() {
    let answered = "[opentp1]\natomic-update = true\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nanswer = \"OK\"\n";
    let served = answered.replace("answer = \"OK\"", "program = \"SVPGM\"") + "[[opentp1.requests]]\ngroup = \"G\"\nname = \"S\"\ninput = \"A\"\nanswer-length = 1\n";
    let xatmi = "[opentp1]\natomic-update = true\ntrn-expiration-time = 180\n[[opentp1.records]]\nsubtype = \"acct\"\nlength = 2\n[[opentp1.xatmi-services]]\ngroup = \"X\"\nname = \"S\"\naccepts = [\"X_COMMON acct\"]\nprogram = \"SVPGM\"\n";
    for text in [answered, &served, xatmi] {
        assert!(ours(text).starts_with("OK"), "{}", ours(text));
        let java = theirs(text);
        assert!(java.starts_with("ERR ") && java.contains("opentp1 is not taken by a program translated to Java") && java.contains("nothing was executed"), "{java}");
    }
}

/// OpenESQL through ODBC, `kind = "postgresql"` and the other kinds of `Server` (input.md, "A
/// database through ODBC"; CONNECT, bcj1764777205979 of Visual COBOL 12.0), which the interpreter
/// takes, is refused by Java as not there yet, not as a kind which is not known.
#[test]
fn java_refuses_openesql_through_odbc_bcj1764777205979() {
    for kind in ["postgresql", "sqlserver", "sqlserver:2022", "mysql", "db2"] {
        let text = format!("[database]\nkind = \"{kind}\"\n");
        assert!(ours(&text).starts_with("OK"), "{kind}: {}", ours(&text));
        let java = theirs(&text);
        assert!(java.starts_with("ERR ") && java.contains(&format!("the kind of database {kind}, OpenESQL through ODBC, is not in Java yet")), "{kind}: {java}");
    }
}

/// The list of the statements of SQL Server and Db2 with a password is the same in Java as in cobaltite-core.
#[test]
fn the_rows_with_passwords_are_those_of_rust() {
    let java = cobaltite_java::SQL;
    let start = java.find("static final String ROWS = \"\"\"\n").expect("the rows") + "static final String ROWS = \"\"\"\n".len();
    let of_java: Vec<&str> = java[start..start + java[start..].find("\"\"\"").unwrap()].lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let ours: Vec<&str> = cobaltite_rules::password::ROWS.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    assert_eq!(of_java, ours);
}

include!("../../cobaltite-core/tests/data/combinations.rs");

/// Java hides the same as Rust in each form with a password (CONNECT, and the statements of Oracle, SQL Server and Db2), whole and cut at
/// each place, at each place of a text and in each notation, behind everything, and in the texts which show what is no password and what is joined.
#[test]
fn passwords_are_hidden_as_in_rust() {
    let mut texts: Vec<String> = Vec::new();
    for file in [
        include_str!("../../cobaltite-core/tests/data/connect-passwords.txt"),
        include_str!("../../cobaltite-core/tests/data/statement-passwords.txt"),
        include_str!("../../cobaltite-core/tests/data/sqlserver-db2-passwords.txt"),
        include_str!("../../cobaltite-core/tests/data/sqlserver-db2-texts.txt"),
    ] {
        for line in file.lines().filter(|l| !l.starts_with('#')) {
            let text = line.split('\t').next().unwrap_or_default().replace("\\n", "\n").replace("\\uFFFC", "\u{FFFC}");
            texts.extend(text.char_indices().map(|(end, _)| text[..end].to_string()));
            texts.push(format!("EXEC SQL {text} END-EXEC"));
            texts.push(text.replace(' ', "\n /* PASSWORD = 1 */ "));
            texts.push(text.to_lowercase());
            texts.push(text);
        }
    }
    texts.extend(combinations(include_str!("../../cobaltite-core/tests/data/statement-passwords.txt"), true).into_iter().map(|(_, t)| t));
    texts.extend(combinations(include_str!("../../cobaltite-core/tests/data/sqlserver-db2-passwords.txt"), false).into_iter().map(|(_, t)| t));
    texts.extend(behind_everything());
    assert!(texts.len() > 40000, "{}", texts.len());
    same_as_in_rust("passwords", &texts, false);
}

/// 1 MB of each part over and over is read in Java in one pass too, as a statement and as a value, with the result of Rust.
#[test]
fn long_texts_are_hidden_as_in_rust() {
    let texts: Vec<String> = long_texts(1 << 18).into_iter().zip(long_texts(1 << 20)).flat_map(|((_, short), (_, long))| [short, long]).collect();
    same_as_in_rust("long-passwords", &texts, true);
}

/// Compares what both show of `texts`, and of the values of host variables, one of which is the text itself with `as_value`.
fn same_as_in_rust(name: &str, texts: &[String], as_value: bool) {
    let file = classes().join(format!("{name}.txt"));
    std::fs::write(&file, texts.join("\0")).unwrap();
    let mut java = Command::new("java");
    java.args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes()).arg("HidePasswords").arg(&file);
    let run = java.args(as_value.then_some("value")).output().expect("java");
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let shown = String::from_utf8(run.stdout).unwrap();
    let shown: Vec<&str> = shown.split('\0').collect();
    assert_eq!(shown.len(), 2 * texts.len() + 1);
    for (text, java) in texts.iter().zip(shown.chunks(2)) {
        let start: String = text.chars().take(300).collect();
        assert!(cobaltite_rules::password::in_statement(text) == java[0], "{start}\n{:.300}", java[0]);
        let mut values = String::new();
        for executed in [None, Some(text.as_str())] {
            let given = vec![(":Q".to_string(), Some("p".to_string())), (":NAME".to_string(), Some(if as_value { text.clone() } else { "UID=U;PWD=p".into() }))];
            let statement = if executed.is_none() { text } else { "EXECUTE S1 USING :Q" };
            for (_, v) in cobaltite_rules::password::in_values(statement, executed, given) {
                values += &(v.unwrap() + "|");
            }
        }
        assert!(values == java[1], "{start}\n{values:.300}\n{:.300}", java[1]);
    }
}

/// Java's `Cobol.status` (design/exit-status.md): what `Cobol.error` marked, a division by zero and nothing else has 255, on Windows 32, once the
/// first program is entered (emrunt, 4.2.6, Server Express 2.0). An error which Java itself finds without a statement of COBOL is ours: 3 (EXS-057).
#[test]
fn the_status_of_an_error_of_java_emrunt() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("status-of-errors-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let main = r#"
public class Status {
    static RuntimeException of(Runnable code) {
        try {
            code.run();
        } catch (RuntimeException e) {
            return e;
        }
        throw new AssertionError("nothing was thrown");
    }

    static void tell() {
        RuntimeException[] errors = {
            of(() -> { throw Cobol.error(new IllegalStateException("there is no program \"X\"")); }),
            of(() -> { throw Cobol.error(new CobolSql.Wrong("L is used, but it has no address")); }),
            of(() -> { throw Cobol.error(new CobolDescription.Fault(CobolDescription.NOT_NUMERIC)); }),
            of(() -> { throw Cobol.notANumber("1 2"); }),
            of(() -> { throw new ArithmeticException("/ by zero"); }),
            of(() -> { throw new Functions.DivisionByZero(); }),
            of(() -> { throw Cobol.error(new Cobol.NotClosed("F could not be written")); })};
        RuntimeException[] others = {
            of(() -> ((Object) null).hashCode()),
            of(() -> System.out.println((Integer) (Object) "1")),
            of(() -> System.out.println((new int[1])[Integer.parseInt("5")])),
            of(() -> { throw new IllegalStateException("there is no program \"X\""); }),
            of(() -> { throw new CobolSql.Wrong("L is used, but it has no address"); }),
            of(() -> { throw new ArithmeticException("Rounding necessary"); }),
            of(() -> { throw new Cobol.NotClosed("not supported: closing the file F"); })};
        StringBuilder told = new StringBuilder();
        for (RuntimeException[] all : new RuntimeException[][] {errors, others}) {
            for (RuntimeException e : all) {
                told.append(Cobol.status(e)).append(' ');
            }
        }
        System.out.println(told.toString().trim());
    }

    public static void main(String[] args) {
        tell();
        Cobol.entersFirst(Boolean.FALSE);
        tell();
        Cobol.entersFirst(Boolean.TRUE);
        tell();
        Cobol.entersFirst(null);
        tell();
    }
}
"#;
    std::fs::write(folder.join("Status.java"), main).unwrap();
    let runtime = classes();
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-d", ".", "-cp"]).arg(runtime).arg("Status.java").current_dir(&folder).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let both = std::env::join_paths([folder.as_path(), runtime]).unwrap();
    let ran = Command::new("java").args(["-XX:-UsePerfData", "-cp"]).arg(both).arg("Status").output().unwrap();
    let line = |error: i32| format!("{}{}", format!("{error} ").repeat(7), "3 ".repeat(7)).trim().to_string();
    let host = if cfg!(windows) { 32 } else { 255 };
    let shown = String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n");
    assert_eq!(shown.lines().collect::<Vec<_>>(), [line(3), line(255), line(32), line(host)], "{}", String::from_utf8_lossy(&ran.stderr));
    let _ = std::fs::remove_dir_all(&folder);
}
