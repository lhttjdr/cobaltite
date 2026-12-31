//! The programs which an item can name (design/names-in-items.md): `run` calls what the item holds (HRLHLHPDF804), and `check`, `lint`, the graph and
//! the index know no name which it never has. The names themselves, for more forms of a MOVE, are in `what_an_item_can_hold_hrlhlhpdf804` of
//! `cobaltite-semantics`.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("names-in-items-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn cobaltite(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&self.0).env_remove("COBDIR").env_remove("COBOPT").output().unwrap()
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    /// A project with p.cbl, and its graph.
    fn graph(&self, dialect: &str) -> Vec<serde_json::Value> {
        self.write("cobaltite.toml", &format!("[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"{}\"\n", dialect.to_lowercase()));
        let _ = std::fs::remove_dir_all(self.0.join("graph"));
        let o = self.cobaltite(&["analyze", "--project", ".", "--compress", "none", "-o", "graph"]);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        std::fs::read_to_string(self.0.join("graph/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// M with these data and statements, which then calls `called` with 2 bytes, and the programs of `sizes`, `SUBA=2`: each shows its name, and then its
/// parameter of so many bytes.
fn source(data: &str, statements: &str, called: &str, sizes: &str) -> String {
    let mut out = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 I PIC X(8) VALUE \"SUBA\".\n01 J PIC X(8) VALUE \"SUBB\".\n\
         01 K PIC X(8).\n01 L1 PIC X VALUE \"B\".\n01 N PIC 9 VALUE 4.\n01 A PIC X(2) VALUE \"ab\".\n{data}\nPROCEDURE DIVISION.\n    {statements}\n    CALL {called} USING A\n    GOBACK.\nEND PROGRAM M.\n"
    );
    for program in sizes.split_whitespace() {
        let (name, size) = program.split_once('=').unwrap();
        out += &format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X({size}).\nPROCEDURE DIVISION USING L.\n    DISPLAY \"{name}\"\n    DISPLAY L\n    GOBACK.\nEND PROGRAM {name}.\n");
    }
    out
}

const DIALECTS: [&str; 3] = ["MF", "IBM", "GC"];
const G: &str = "01 G.\n02 G1 PIC X(3) VALUE \"SUB\".\n02 G2 PIC X VALUE \"A\".";
const LONG: &str = "01 G.\n02 G1 PIC X(3) VALUE \"SUB\".\n02 G2 PIC X(5) VALUE \"A\".";
/// SUBA and SUBB take what they get, SUB and B do not.
const SHORT: &str = "SUBA=2 SUBB=2 B=5 SUB=5";
/// SUBA takes it, SUBB and SUBS do not.
const LONGER: &str = "SUBA=2 SUBB=5 SUBS=5";
const PLACE: &str = "I names are not all known: I is given a value in a part whose place is not known here; it can name SUBA";

/// What a program shows first, or what the run tells where it stops: `!there is no program "SUBS"`.
struct Row {
    id: &'static str,
    data: &'static str,
    statements: &'static str,
    called: &'static str,
    sizes: &'static str,
    run: &'static str,
    /// The programs whose size `check` tells, and the remark behind `the programs which `.
    told: &'static str,
    remark: &'static str,
}

const fn row(id: &'static str, data: &'static str, statements: &'static str, called: &'static str, sizes: &'static str, run: &'static str, told: &'static str, remark: &'static str) -> Row {
    Row { id, data, statements, called, sizes, run, told, remark }
}

const ROWS: &[Row] = &[
    row("1600", "", "MOVE \"B\" TO I (4:1)", "I", SHORT, "SUBB", "", ""),
    row("1601", "", "MOVE \"SUB\" TO I (1:3)", "I", SHORT, "SUBA", "", ""),
    row("1601", "", "MOVE \"SUBX\" TO I (1:3)", "I", SHORT, "SUBA", "", ""),
    row("1602", "", "MOVE \"B\" TO I (4:)", "I", SHORT, "SUBB", "", ""),
    row("1603", "", "MOVE \"SUBB\" TO I (1:8)", "I", SHORT, "SUBB", "", ""),
    row("1603", "", "MOVE \"SUBB\" TO I (1:)", "I", SHORT, "SUBB", "", ""),
    row("1604", "", "MOVE \"B\" TO I (N:1)", "I", SHORT, "SUBB", "", PLACE),
    row("1604", "", "MOVE \"B\" TO I (3 + 1:1)", "I", SHORT, "SUBB", "", PLACE),
    row("1604", "", "MOVE L1 TO I (4:N)", "I", SHORT, "SUBB", "", PLACE),
    row("1605", "", "MOVE L1 TO I (4:1)", "I", SHORT, "SUBB", "", ""),
    row("1605", "", "MOVE J TO I (1:4)", "I", SHORT, "SUBB", "", ""),
    row("1606", "", "MOVE SPACE TO I (4:1)", "I", SHORT, "SUB", "SUB", ""),
    row("1607", "", "MOVE SPACES TO I (5:4)", "I", SHORT, "SUBA", "", ""),
    row("1608", "", "MOVE ZERO TO I (4:1)", "I", SHORT, "!there is no program \"SUB0\"", "", "I names are not all known: I is given ZERO, which is not an alphanumeric literal; it can name SUBA"),
    row("1609", G, "MOVE \"B\" TO G (4:1)", "G", SHORT, "SUBB", "", ""),
    row("1609", G, "MOVE \"SUBB\" TO G (1:4)", "G", SHORT, "SUBB", "", ""),
    row("1609", G, "MOVE \"B\" TO G2 (1:1)", "G", SHORT, "SUBB", "", ""),
    row("1609", G, "MOVE \"B\" TO G2 OF G (1:1)", "G", SHORT, "SUBB", "", ""),
    row("1610", LONG, "MOVE \"XYZ\" TO G (1:3)", "G2", "A=2 SUBB=5", "A", "", ""),
    row("1610", LONG, "MOVE \"XYZSUBB\" TO G (1:7)", "G2", "A=2 SUBB=5", "SUBB", "SUBB", ""),
    row("1611", "", "MOVE \"B\" TO I (4:1) K", "K", SHORT, "B", "B", ""),
    row("1612", "", "MOVE \"B\" TO I (4:1) I", "I", SHORT, "B", "", "I names are not all known: I is given values in parts; it can name B, SUBA"),
    row("1612", "", "MOVE \"SUBB\" TO I I (5:1)", "I", SHORT, "!there is no program \"SUBBS\"", "", "I names are not all known: I is given values in parts; it can name SUBA, SUBB"),
    row("1613", "", "MOVE \"B\" TO I (4:1) MOVE \"SUBB\" TO I", "I", SHORT, "SUBB", "", ""),
    row("1614", "", "MOVE \"B\" TO I (4:1) MOVE \"X\" TO I (1:1)", "I", SHORT, "!there is no program \"XUBB\"", "", "I names are not all known: I is given values in parts; it can name SUBA"),
    row("1614", "", "EVALUATE N WHEN 4 MOVE \"B\" TO I (4:1) WHEN 2 MOVE \"Z\" TO I (4:1) END-EVALUATE", "I", "SUBA=2 SUBB=2 SUBZ=2 B=5", "SUBB", "", ""),
    row("1615", "", "MOVE \"SUBB\" TO K (1:4) MOVE SPACES TO K (5:4)", "K", SHORT, "SUBB", "", ""),
    row("1615", "", "MOVE \"SUBB\" TO K (1:4)", "K", SHORT, "", "", "K names are not known: K is given a value only in a part"),
    row("1616", "", "MOVE \"B\" TO J (4:1) MOVE J TO I", "I", SHORT, "SUBB", "", ""),
    row("1617", "01 G.\n02 G1 PIC X VALUE \"P\".\n02 N4 PIC 9(4) VALUE 1000.", "MOVE \"5\" TO N4 (4:1)", "G", "P1000=2 P1005=2 P0005=5", "P1005", "", "G names are not all known: N4 is given a value in a part; it can name P1000"),
    row("1618", "", "MOVE \"SUBB\" TO I MOVE \"Z\" TO J (4:1)", "I", SHORT, "SUBB", "", ""),
    row("1619", "01 T.\n02 E PIC X(8) OCCURS 2 VALUE \"SUBA\".", "MOVE \"B\" TO E (1) (4:1)", "E (1)", SHORT, "SUBB", "", "E (1) names are not known: E is in a table which does not REDEFINE items with its values"),
    row("1621", "", "MOVE \"B\" TO I (9:1)", "I", SHORT, "!(9:1) is not within I", "", PLACE),
    row("1621", "", "MOVE \"B\" TO I (4:18446744073709551615)", "I", SHORT, "!(4:18446744073709551615) is not within I", "", PLACE),
    row("1621", "", "MOVE \"B\" TO I (18446744073709551615:1)", "I", SHORT, "!is not within I", "", PLACE),
    row("1622", G, "MOVE \"XYZB\" TO G", "G", "SUBA=2 XYZB=2 SUBB=5", "XYZB", "", ""),
    // Not yet: the MOVE behind the other one counts too, and the finding is false.
    row("1623", "", "MOVE \"SUBA\" TO K MOVE K TO I MOVE \"SUBB\" TO K", "I", LONGER, "SUBA", "SUBB", ""),
    row("1624", "", "MOVE I TO K MOVE K TO I (4:1)", "I", LONGER, "SUBS", "", "I names are not all known: I is given its own value through K; it can name SUBA"),
    row("1625", "", "MOVE L1 TO I (4:1) MOVE L1 TO I (4:)", "I", LONGER, "SUBB", "", "I names are not all known: I is given values in parts; it can name SUBA"),
    row("1626", "01 S PIC X(8) VALUE \"SUBA\".", "MOVE S TO I MOVE S TO I (4:)", "I", LONGER, "!there is no program \"SUBSUBA\"", "", "I names are not all known: I is given values in parts; it can name SUBA"),
    row("1627", G, "MOVE J TO G (1:4)", "G", LONGER, "SUBB", "SUBB", ""),
    row("1628", G, "MOVE J TO G", "G", LONGER, "SUBB", "SUBB", ""),
    row("1628", G, "MOVE \"SUBB\" TO G", "G", LONGER, "SUBB", "SUBB", ""),
    row("1629", "", "MOVE \"B\" TO K (4:1) MOVE \"SUBA\" TO K", "K", LONGER, "SUBA", "", "K names are not all known: K is given values in parts; it can name SUBA"),
    row("1629", "", "IF N = 1 MOVE \"B\" TO K (4:1) ELSE MOVE \"SUBA\" TO K END-IF", "K", LONGER, "SUBA", "", "K names are not all known: K is given values in parts; it can name SUBA"),
    row("1646", "01 V VALUE \"SUBA\".\n02 X1 PIC X(8).", "MOVE \"B\" TO X1 (4:1)", "X1", LONGER, "SUBB", "SUBB", ""),
    row("1646", "01 V PIC X(4) VALUE \"SUBA\".\n01 X1 REDEFINES V PIC X(4).", "CALL X1 USING A MOVE \"SUBB\" TO X1", "X1", "SUBA=5 SUBB=2", "SUBA", "SUBA SUBA", ""),
    row("1647", "01 G.\n02 G1 PIC X(3) VALUE \"SUB\".\n02 G2 PIC X.", "MOVE \"A\" TO G2 MOVE \"B\" TO G2", "G", SHORT, "SUBB", "", ""),
    row("1648", "01 G.\n02 G1 PIC X(3).\n02 G2 PIC X.", "MOVE \"SUB\" TO G1 MOVE \"B\" TO G2 MOVE \"A\" TO G2", "G", LONGER, "SUBA", "", "G names are not known: G is given a value only in a part"),
    row("1648", "01 G.\n02 PFX PIC X(3) VALUE SPACES.\n02 SFX PIC X VALUE SPACES.", "MOVE \"SUB\" TO PFX MOVE \"A\" TO SFX", "G", "SUBA=5", "SUBA", "", "G names are not known: G is given values in parts"),
    row("1649", "01 G.\n02 G1 PIC X(3).\n02 G2 PIC X.", "MOVE \"SUB\" TO G1 MOVE \"A\" TO G2", "G", LONGER, "SUBA", "", ""),
    row("1650", "01 PGM.\n02 PGM-ID PIC X(4) VALUE \"ABCD\".\n02 PGM-NO PIC 99.", "MOVE \"XYZ\" TO PGM", "PGM", "XYZ=2 ABCD=5", "XYZ", "", ""),
    row("1651", "", "MOVE I TO K MOVE K TO I", "I", LONGER, "SUBA", "", ""),
    row("1651", "01 S5 PIC X(5) VALUE \"SUBAX\".\n01 S4 PIC X(4).", "MOVE S5 TO S4 MOVE S4 TO S5", "S5", "SUBA=2 SUBAX=5", "SUBA", "", "S5 names are not all known: S5 is given its own value through S4; it can name SUBAX"),
    row("1652", "01 F.\n02 F1 PIC X(4) VALUE \"SUBA\".\n02 F2 PIC X(4) VALUE \"XXXX\".\n01 T REDEFINES F.\n02 E PIC X(4) OCCURS 2.", "MOVE \"SUBB\" TO F2", "E (1)", LONGER, "SUBA", "", ""),
    row("1652", "01 F.\n02 F1 PIC X(4) VALUE \"SUBA\".\n02 F2 PIC X(4) VALUE \"XXXX\".\n01 T REDEFINES F.\n02 E PIC X(4) OCCURS 2.\n01 M1 PIC 9 VALUE 1.", "MOVE \"SUBB\" TO F2", "E (M1)", LONGER, "SUBA", "", "E (M1) names are not all known: the subscript of E (M1) is not a literal; it can name SUBA, SUBB, XXXX"),
    row("1653", "01 H.\n02 Q PIC X(8) VALUE \"SUBB\".\n01 G.\n02 Q PIC X(8) VALUE \"SUBA\".", "MOVE CORRESPONDING H TO G", "Q OF G", LONGER, "SUBB", "", "Q OF G names are not all known: Q is set by MOVE; it can name SUBA"),
];

/// CALLS-1600 to 1629, but 1620, and 1646 to 1653 (HRLHLHPDF804): `run` calls what is in the item. `check` compares the arguments with the programs
/// which are known, and with no other, and fails only for these; `lint` tells the same. K of CALLS-1615 has bytes without a value, which are
/// not the same everywhere: what `run` does with them is not looked at.
#[test]
fn check_knows_what_run_calls_hrlhlhpdf804() {
    let f = Folder::new("rows");
    let mut wrong = Vec::new();
    for dialect in DIALECTS {
        for r in ROWS {
            f.write("p.cbl", &source(r.data, r.statements, r.called, r.sizes));
            let o = f.cobaltite(&["run", "--format", "free", "--dialect", dialect, "p.cbl"]);
            let (out, errors) = (String::from_utf8_lossy(&o.stdout).to_string(), String::from_utf8_lossy(&o.stderr).to_string());
            let runs = match r.run.strip_prefix('!') {
                Some(told) => out.is_empty() && !o.status.success() && errors.contains(told),
                None => r.run.is_empty() || out.lines().next().map(str::trim_end) == Some(r.run),
            };
            let sizes: Vec<String> = r.told.split_whitespace().map(|name| format!("{name} uses 5 bytes of L, but A has only 2 bytes")).collect();
            let remarks: Vec<String> = Some(format!("the programs which {}", r.remark)).filter(|_| !r.remark.is_empty()).into_iter().collect();
            for command in ["check", "lint"] {
                let o = f.cobaltite(&[command, "--json", "--format", "free", "--dialect", dialect, "p.cbl"]);
                let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stderr)));
                let of = |has: &dyn Fn(&str) -> bool| -> Vec<String> {
                    document["diagnostics"].as_array().unwrap().iter().map(|d| d["text"].as_str().unwrap().to_string()).filter(|t| has(t)).collect()
                };
                let found = (of(&|t| t.contains("bytes of L")), of(&|t| t.starts_with("the programs which")));
                // (9:1) of 8 bytes is an error of its own.
                let fails = !sizes.is_empty() || r.id == "1621";
                if !runs || found != (sizes.clone(), remarks.clone()) || command == "check" && o.status.success() == fails {
                    wrong.push(format!("CALLS-{} {dialect} {}: run {out:?} {errors:?}, {command} {:?} {found:?}, not {sizes:?} {remarks:?}", r.id, r.statements, o.status.code()));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// GRF-137 (HRLHLHPDF804): the graph has CALLS to the programs which are known, and `unknown` where they are not all.
#[test]
fn graph_of_names_in_items_hrlhlhpdf804() {
    let f = Folder::new("graph");
    for dialect in DIALECTS {
        for (id, to, is_unknown) in [("1600", "SUBA SUBB", false), ("1604", "", true), ("1606", "SUB SUBA", false), ("1613", "SUBA SUBB", false), ("1622", "SUBA XYZB", false), ("1648", "", true)] {
            let r = ROWS.iter().find(|r| r.id == id).unwrap();
            f.write("p.cbl", &source(r.data, r.statements, r.called, r.sizes));
            let graph = f.graph(dialect);
            let calls: BTreeSet<&str> = graph.iter().filter(|v| v["label"] == "CALLS").filter_map(|v| v["end"]["id"].as_str()?.strip_prefix("program:")).collect();
            assert_eq!(calls, to.split_whitespace().collect(), "CALLS-{id} {dialect}");
            let of = |reason: &str| graph.iter().any(|v| v["id"].as_str().is_some_and(|i| i.starts_with("statement:M/")) && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == reason)));
            assert_eq!(of("call-target"), is_unknown, "CALLS-{id} {dialect}");
        }
    }
}

/// CALLS-1620 (HRLHLHPDF804): the index has the same programs. B, whose name the item never has, has no caller.
#[test]
fn index_of_names_in_items_hrlhlhpdf804() {
    let f = Folder::new("index");
    for (id, known, unknown) in [("1600", "SUBA SUBB", ""), ("1604", "", "SUBA")] {
        let r = ROWS.iter().find(|r| r.id == id).unwrap();
        f.write("p.cbl", &source(r.data, r.statements, r.called, r.sizes));
        f.write("cobaltite.toml", "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n");
        let _ = std::fs::remove_dir_all(f.0.join("out"));
        let o = f.cobaltite(&["export", "--project", ".", "-o", "out"]);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let calls = std::fs::read_to_string(f.0.join("out/calls.csv")).unwrap();
        let of = |mark: &str| -> Vec<String> {
            let mut all: Vec<String> = calls.lines().skip(1).map(|l| l.split(',').collect::<Vec<_>>()).filter(|c| c.get(8) == Some(&mark)).map(|c| c[3].to_string()).collect();
            all.sort();
            all
        };
        assert_eq!((of("yes").join(" "), of("partly").join(" ")), (known.to_string(), unknown.to_string()), "CALLS-{id}: {calls}");
        let find = |arguments: &[&str]| String::from_utf8(f.cobaltite(&[&["find"], arguments, &["--project", "."]].concat()).stdout).unwrap();
        assert_eq!(find(&["callers", "SUBB"]).contains(",M,SUBB,"), id == "1600", "CALLS-{id}");
        assert!(!find(&["callers", "B"]).contains(",M,"), "CALLS-{id}");
        assert_eq!(find(&["unresolved"]).contains("is given a value in a part whose place is not known here"), id == "1604", "CALLS-{id}");
    }
}
