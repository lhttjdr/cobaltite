//! The messages of the analysis in the languages of the desktop application, which finds them by their text (`backend` of
//! apps/cobaltite-gui/src/i18n). Needs Node.js and `npm ci` in apps/cobaltite-gui; without them the test skips.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// What the window shows for each of `messages`, or `None` without the packages of the application.
fn shown(language: &str, messages: &[&str]) -> Option<Vec<String>> {
    let gui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cobaltite-gui");
    if !gui.join("node_modules/esbuild").is_dir() {
        eprintln!("Skipped: apps/cobaltite-gui has no node_modules (npm ci).");
        return None;
    }
    let mut node = Command::new("node").arg("scripts/texts.mjs").arg(language).current_dir(&gui).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("node");
    node.stdin.take().unwrap().write_all(messages.join("\n").as_bytes()).unwrap();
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

/// What is told of source units which do nothing (HRLHLHPDF101), with the words of crates/cobaltite-semantics/src/source_units.rs.
#[test]
fn units_which_do_nothing() {
    let messages = [
        "there is no program; if this is a copybook, give its folder with -I, or in paths of [copybooks] in cobaltite.toml",
        "the text before PROGRAM-ID M is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101), and CLASS-CONTROL belongs to the Environment Division (HRLHLHOOXT04); put it behind the Identification Division of PROGRAM-ID M",
        "the text before PROGRAM-ID M is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101); leave it out",
        "the text before PROGRAM-ID M is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101); put it behind the Identification Division of PROGRAM-ID M, without its header IDENTIFICATION DIVISION",
        "the text before PROGRAM-ID M is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101); put its paragraphs into the Environment Division of PROGRAM-ID M, and put its Data Division behind the Environment Division of PROGRAM-ID M, which has each header and paragraph once",
        "the text before PROGRAM-ID M takes it in, so that the program has no name: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101); put it behind the Identification Division of PROGRAM-ID M",
        "a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)",
        "E has neither a PROCEDURE DIVISION nor END PROGRAM before PROGRAM-ID M, so it does nothing: a source unit before another one has its end marker (HRLHLHPDF102)",
        "E has no PROCEDURE DIVISION, so it does nothing, and PROGRAM-ID M in it is not executed: a program contains others only in its Procedure Division (HRLHLHPDF101)",
    ];
    for (language, words) in [("zh", ["用 -I 或", "请把它放到 PROGRAM-ID M 的标识部之后", "请删除它", "PROGRAM-ID M 的标识部之后，并去掉", "请把其中的段放进 PROGRAM-ID M 的环境部，请把其中的数据部放到 PROGRAM-ID M 的环境部之后，其中每个头", "程序因此没有名字：各部的顺序是标识部、环境部、数据部、过程部；请把它放到 PROGRAM-ID M 的标识部之后", "什么都不做（HRLHLHPDF601）", "E 在 PROGRAM-ID M 之前既没有", "其中的 PROGRAM-ID M 也不会执行"]), ("ja", ["そのフォルダーを -I", "PROGRAM-ID M の見出し部の後ろに置いてください", "消してください", "PROGRAM-ID M の見出し部の後ろに置いてください（その見出し", "その段落を PROGRAM-ID M の環境部に入れてください。そのデータ部を PROGRAM-ID M の環境部の後ろに置いてください（見出し", "プログラムに名前がありません", "何もしません（HRLHLHPDF601）", "E には PROGRAM-ID M の前に", "その中の PROGRAM-ID M も実行されません"])] {
        let Some(shown) = shown(language, &messages) else { return };
        for (text, words) in shown.iter().zip(words) {
            assert!(text.contains(words), "{language}: {text}");
        }
    }
}
