//! The messages of the analysis in the languages of the desktop application, which finds them by their text (`backend` of
//! apps/cobaltite-gui/src/i18n). Needs Node.js and `npm ci` in apps/cobaltite-gui; without them the test skips.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// What the window shows for each of `messages`, or `None` without the packages of the application.
fn shown(language: &str, messages: &[&str]) -> Option<Vec<String>> {
    said(&["scripts/texts.mjs", language], &messages.join("\n"))
}

/// The lines which a script of the application gives for `input`.
fn said(script: &[&str], input: &str) -> Option<Vec<String>> {
    let gui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cobaltite-gui");
    if !gui.join("node_modules/esbuild").is_dir() {
        eprintln!("Skipped: apps/cobaltite-gui has no node_modules (npm ci).");
        return None;
    }
    let mut node = Command::new("node").args(script).current_dir(&gui).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("node");
    node.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = node.wait_with_output().unwrap();
    assert!(out.status.success());
    Some(String::from_utf8(out.stdout).unwrap().lines().map(str::to_string).collect())
}

/// LKP-185: DAT001 to DAT003 of Micro Focus with the words of "The words" in design/mf-linkage-parts.md.
#[test]
fn remarks_with_what_is_not_known() {
    let messages = [
        "D is given a value, but it is never used",
        "D is given a value, but it is never used, unless it is reached through A, which T gets",
        "D is used before it is given a value, unless it is reached through A, which T or U gets",
        "D is used, but never given a value, unless it is reached through A, which T, U or others gets",
        "D is used by S, but never given a value, unless it is reached through the address of A",
        "D is given a value, but it is never used, unless it is reached through A, which the called program gets, or B, which the method \"go\" gets",
        "D is given a value, but it is never used, unless it is reached through A, which the invoked method gets, or the address of B, or in another way",
    ];
    let expected = [
        ("zh", [
            "D 被赋值，但从未使用",
            "D 被赋值，但从未使用，除非经由以下途径访问：T 得到的 A",
            "D 在赋值之前就被使用，除非经由以下途径访问：T 或 U 得到的 A",
            "D 被使用，但从未被赋值，除非经由以下途径访问：T、U 或其他得到的 A",
            "S 使用了 D，但它从未被赋值，除非经由以下途径访问：A 的地址",
            "D 被赋值，但从未使用，除非经由以下途径访问：被调用的程序得到的 A，或方法 \"go\" 得到的 B",
            "D 被赋值，但从未使用，除非经由以下途径访问：被调用的方法得到的 A，或 B 的地址，或其他途径",
        ]),
        ("ja", [
            "D に値が設定されますが、使用されていません",
            "D に値が設定されますが、使用されていません(次を通して届く場合を除く: T が受け取る A)",
            "D は値が設定される前に使用されます(次を通して届く場合を除く: T または U が受け取る A)",
            "D が使用されますが、値が設定されることはありません(次を通して届く場合を除く: T、U またはほかが受け取る A)",
            "S が D を使用しますが、値が設定されることはありません(次を通して届く場合を除く: A のアドレス)",
            "D に値が設定されますが、使用されていません(次を通して届く場合を除く: 呼ばれるプログラムが受け取る A、またはメソッド \"go\" が受け取る B)",
            "D に値が設定されますが、使用されていません(次を通して届く場合を除く: 呼び出されるメソッドが受け取る A、または B のアドレス、またはほかの方法)",
        ]),
    ];
    for (language, texts) in expected {
        let Some(shown) = shown(language, &messages) else { return };
        assert_eq!(shown, texts);
    }
}

/// STR-270 (HRLHLHCOMP02): what is told of a copybook which cannot be read alone, with the message of the parser in it.
#[test]
fn a_copybook_which_cannot_be_read_alone() {
    let text = cobaltite_semantics::source_units::copybook_part("Incomplete parse. Last successful match: copybook.");
    for (language, words) in [("zh", ["这个 copybook 无法单独读取", "解析在此处中断。"]), ("ja", ["この copybook は単独では読めません", "解析がここで止まりました。"])] {
        let Some(shown) = shown(language, &[&text]) else { return };
        assert!(shown.len() == 1 && words.iter().all(|w| shown[0].contains(w)), "{language}: {shown:?}");
    }
}

/// STR-272 (HRLHLHCOMP02): in the overview and the tree of the application such a copybook has no problem, and its details have the
/// information; a warning and an error count.
#[test]
fn an_information_is_no_problem_in_the_overview() {
    let of = |severities: &[&str]| {
        let messages: Vec<_> = severities.iter().map(|s| serde_json::json!({ "severity": s, "text": "x" })).collect();
        serde_json::json!({ "row": { "messages": messages }, "names": [], "between": [] }).to_string()
    };
    for (severities, counted) in [(&["info"][..], "0 1"), (&["error", "warning", "info"], "2 3")] {
        let Some(counts) = said(&["scripts/problems.mjs"], &of(severities)) else { return };
        assert_eq!(counts, [counted], "{severities:?}");
    }
}

/// IDX-028, 049 and 050 (HRLHLHCLANU008, HRLHLHPDF804): where the window goes to from a CALL, and by which calls a program is called: OUTER its own INNER, MAIN the
/// separate one, or none.
#[test]
fn definitions_and_callers_of_contained_programs() {
    let program = |name: &str, statement: &str, inside: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nPROCEDURE DIVISION.\n{statement}\nGOBACK.\n{inside}END PROGRAM {name}.\n");
    let root = std::env::temp_dir().join(format!("cobaltite-gui-programs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let write = |name: &str, text: &str| std::fs::write(root.join(name), text).unwrap();
    write("cobaltite.toml", "[source]\nformat = \"free\"\ndialect = \"mf\"\n");
    write("MAIN.cbl", &program("MAIN", "CALL 'INNER'.", ""));
    write("OUTER.cbl", &program("OUTER", "CALL 'INNER'.\nCALL 'E1'.", &program("INNER", "GOBACK.\nENTRY 'E1'.", "")));
    let lines = || {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["find", "unresolved", "--project"]).arg(&root).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let kept: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join(".cobaltite/index.json")).unwrap()).unwrap();
        let files: std::collections::BTreeMap<_, _> = kept["files"].as_object().unwrap().iter().collect();
        let entries: Vec<_> = files.values().map(|f| f["entry"].clone()).collect();
        said(&["scripts/programs.mjs"], &serde_json::Value::from(entries).to_string())
    };
    let without = lines();
    write("SEPARATE.cbl", &program("INNER", "CONTINUE.", ""));
    let with = lines();
    write("MAIN.cbl", &program("MAIN", "CALL 'E1'.", ""));
    write("SEPARATE.cbl", &program("E1", "CONTINUE.", ""));
    let with_e1 = lines();
    std::fs::remove_dir_all(&root).unwrap();
    let (Some(without), Some(with), Some(with_e1)) = (without, with, with_e1) else { return };
    assert_eq!(with_e1[0], "MAIN.cbl:4 -> E1 SEPARATE.cbl:2");
    assert_eq!(with_e1[2], "OUTER.cbl:5 -> OUTER/E1 OUTER.cbl:11");
    assert_eq!(with_e1.last().unwrap(), "E1 SEPARATE.cbl:2 <- MAIN.cbl:4");
    assert_eq!(without, ["MAIN.cbl:4 -> ", "OUTER.cbl:4 -> OUTER/INNER OUTER.cbl:8", "OUTER.cbl:5 -> OUTER/E1 OUTER.cbl:11", "MAIN MAIN.cbl:2 <- ", "OUTER OUTER.cbl:2 <- ", "OUTER/INNER OUTER.cbl:8 <- OUTER.cbl:4", "OUTER/E1 OUTER.cbl:11 <- OUTER.cbl:5"]);
    let expected = [
        "MAIN.cbl:4 -> INNER SEPARATE.cbl:2",
        "OUTER.cbl:4 -> OUTER/INNER OUTER.cbl:8",
        "OUTER.cbl:5 -> OUTER/E1 OUTER.cbl:11",
        "MAIN MAIN.cbl:2 <- ",
        "OUTER OUTER.cbl:2 <- ",
        "OUTER/INNER OUTER.cbl:8 <- OUTER.cbl:4",
        "OUTER/E1 OUTER.cbl:11 <- OUTER.cbl:5",
        "INNER SEPARATE.cbl:2 <- MAIN.cbl:4",
    ];
    assert_eq!(with, expected);
}

/// What is told of source units which do nothing (HRLHLHPDF101), with the words of crates/cobaltite-semantics/src/source_units.rs.
#[test]
fn units_which_do_nothing() {
    let messages = [
        "there is no program; if this is a copybook, give its folder with -I, or in paths of [copybooks] in cobaltite.toml",
        "the text before PROGRAM-ID M is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101), and CLASS-CONTROL belongs to the Environment Division (HRLHLHOOXT04); write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once",
        "the text before PROGRAM-ID M is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101); leave it out",
        "the text before PROGRAM-ID M takes it in, so that the program has no name: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101); write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once",
        "a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)",
        "E has neither a PROCEDURE DIVISION nor END PROGRAM before PROGRAM-ID M, so it does nothing: a source unit before another one has its end marker (HRLHLHPDF102)",
        "E has no PROCEDURE DIVISION, so it does nothing, and PROGRAM-ID M in it is not executed: a program contains others only in its Procedure Division (HRLHLHPDF101)",
        "PROGRAM-ID A takes in PROGRAM-ID B, as it has no END PROGRAM before that: a source unit before another one has its end marker (HRLHLHPDF102); write END PROGRAM A. before PROGRAM-ID B",
    ];
    for (language, words) in [("zh", ["用 -I 或", "请把它写到 PROGRAM-ID M 之后", "请删除它", "程序因此没有名字", "什么都不做（HRLHLHPDF601）", "E 在 PROGRAM-ID M 之前既没有", "其中的 PROGRAM-ID M 也不会执行", "PROGRAM-ID A 吞没了 PROGRAM-ID B"]), ("ja", ["そのフォルダーを -I", "PROGRAM-ID M の後ろに、それぞれが属する部に", "消してください", "プログラムに名前がありません", "何もしません（HRLHLHPDF601）", "E には PROGRAM-ID M の前に", "その中の PROGRAM-ID M も実行されません", "PROGRAM-ID A が PROGRAM-ID B を取り込んでいます"])] {
        let Some(shown) = shown(language, &messages) else { return };
        for (text, words) in shown.iter().zip(words) {
            assert!(text.contains(words), "{language}: {text}");
        }
    }
}
