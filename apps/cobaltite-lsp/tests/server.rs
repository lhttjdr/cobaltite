//! Talks to the server as an editor does.

use std::path::{Path, PathBuf};
use std::thread::JoinHandle;
use std::time::Duration;

use lsp_server::{Connection, Message, Notification, Request, Response};
use lsp_types::Url;
use serde_json::{json, Value};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let root = std::env::temp_dir().join(format!("cobaltite-lsp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let f = Folder(root);
        files.iter().for_each(|(p, text)| f.write(p, text));
        f
    }

    fn write(&self, path: &str, text: &str) {
        let p = self.0.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn uri(&self, path: &str) -> String {
        Url::from_file_path(self.0.join(path)).unwrap().to_string()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Editor {
    connection: Connection,
    server: JoinHandle<()>,
    id: i32,
}

impl Editor {
    fn new(folder: Option<&Folder>, capabilities: Value) -> Editor {
        // PREPROCESS(cobsql) would read the system configuration file of an Oracle of the machine.
        static WITHOUT_ORACLE: std::sync::Once = std::sync::Once::new();
        WITHOUT_ORACLE.call_once(|| std::env::remove_var("ORACLE_HOME"));
        let (connection, other) = Connection::memory();
        let server = std::thread::spawn(move || cobaltite_lsp::run(other).unwrap());
        let mut e = Editor { connection, server, id: 0 };
        let folders = folder.map(|f| json!([{ "uri": f.uri(""), "name": "test" }]));
        let params = json!({ "processId": null, "rootUri": null, "capabilities": capabilities, "workspaceFolders": folders });
        let result = e.ask("initialize", params).response_result.unwrap();
        assert_eq!(result["capabilities"]["definitionProvider"], true);
        assert_eq!(result["capabilities"]["hoverProvider"], true);
        assert!(result["capabilities"]["completionProvider"].is_object());
        e.tell("initialized", json!({}));
        e
    }

    fn tell(&self, method: &str, params: Value) {
        self.connection.sender.send(Notification::new(method.into(), params).into()).unwrap();
    }

    fn receive(&self) -> Message {
        self.connection.receiver.recv_timeout(Duration::from_secs(60)).expect("a message from the server")
    }

    /// Sends a request. Leaves out what else comes before its response.
    fn ask(&mut self, method: &str, params: Value) -> Response {
        self.id += 1;
        self.connection.sender.send(Request::new(self.id.into(), method.into(), params).into()).unwrap();
        loop {
            if let Message::Response(r) = self.receive() {
                assert_eq!(r.id, self.id.into());
                return r;
            }
        }
    }

    fn open(&self, uri: &str, text: &str) {
        let document = json!({ "uri": uri, "languageId": "cobol", "version": 1, "text": text });
        self.tell("textDocument/didOpen", json!({ "textDocument": document }));
    }

    fn change(&self, uri: &str, version: i32, text: &str) {
        let document = json!({ "uri": uri, "version": version });
        self.tell("textDocument/didChange", json!({ "textDocument": document, "contentChanges": [{ "text": text }] }));
    }

    /// The next diagnostics for a file.
    fn diagnostics(&self, uri: &str) -> (Value, Vec<Value>) {
        loop {
            if let Message::Notification(n) = self.receive() {
                if n.method == "textDocument/publishDiagnostics" && n.params["uri"] == uri {
                    return (n.params["version"].clone(), n.params["diagnostics"].as_array().unwrap().clone());
                }
            }
        }
    }

    /// Where the definitions are of what is at the given text.
    fn definition(&mut self, uri: &str, text: &str, of: &str) -> Vec<(String, String)> {
        let (line, column) = position(text, of);
        let params = json!({ "textDocument": { "uri": uri }, "position": { "line": line, "character": column } });
        let r = self.ask("textDocument/definition", params).response_result.unwrap();
        let found = r.as_array().unwrap().iter();
        found.map(|l| (l["uri"].as_str().unwrap().to_string(), show(&l["range"]))).collect()
    }

    /// The answer to a request about a line and character, which count from 0.
    fn at(&mut self, method: &str, uri: &str, (line, character): (usize, usize)) -> Value {
        let params = json!({ "textDocument": { "uri": uri }, "position": { "line": line, "character": character } });
        self.ask(method, params).response_result.unwrap()
    }

    /// What hover shows at the given text, and for which range; `None` if nothing.
    fn hover(&mut self, uri: &str, at: (usize, usize)) -> Option<(String, String)> {
        let r = self.at("textDocument/hover", uri, at);
        if r.is_null() {
            return None;
        }
        assert_eq!(r["contents"]["kind"], "markdown");
        Some((r["contents"]["value"].as_str().unwrap().to_string(), show(&r["range"])))
    }

    /// What completion offers at the given text: the label, the kind and the detail of each.
    fn completion(&mut self, uri: &str, at: (usize, usize)) -> Vec<(String, u64, String)> {
        let r = self.at("textDocument/completion", uri, at);
        assert_eq!(r["isIncomplete"], false);
        let items = r["items"].as_array().unwrap().iter();
        let detail = |i: &Value| i["detail"].as_str().unwrap_or_default().to_string();
        items.map(|i| (i["label"].as_str().unwrap().to_string(), i["kind"].as_u64().unwrap(), detail(i))).collect()
    }

    fn stop(mut self) {
        self.ask("shutdown", Value::Null);
        self.tell("exit", Value::Null);
        self.server.join().unwrap();
    }
}

fn position(text: &str, of: &str) -> (usize, usize) {
    let found = text.lines().enumerate().find_map(|(i, l)| Some((i, l[..l.find(of)?].encode_utf16().count())));
    found.unwrap_or_else(|| panic!("{of} is not there"))
}

fn show(range: &Value) -> String {
    let at = |p: &Value| format!("{}:{}", p["line"], p["character"]);
    format!("{}-{}", at(&range["start"]), at(&range["end"]))
}

fn same_file(uri: &str, file: &Path) -> bool {
    let path = Url::parse(uri).unwrap().to_file_path().unwrap();
    std::fs::canonicalize(path).unwrap() == std::fs::canonicalize(file).unwrap()
}

/// Lines 4 and 5 are the COPY statements.
const PROGRAM: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAYCALC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY REC.
       COPY GONE.
       01  TOTAL PIC 9(4).
       PROCEDURE DIVISION.
       MAIN-PARA.
           DISPLAY '日本𠮷' TOTAL.
           MOVE 1 TO REC-ID.
           PERFORM SUB-PARA.
           GOBACK.
       SUB-PARA.
           MOVE 1 TO NOWHERE.
";

const REC: &str = "       01  REC.
           05 REC-ID PIC 9(4).
           05 REC-BAD PIC Q(4).
";

const CONFIG: &str = "[copybooks]\npaths = [\"copy\"]\n";

fn project(name: &str) -> Folder {
    Folder::new(name, &[("cobaltite.toml", CONFIG), ("src/PAYCALC.cbl", PROGRAM), ("copy/REC.cpy", REC)])
}

#[test]
fn diagnostics_are_at_names_and_copy_statements() {
    let f = project("diagnostics");
    let e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("src/PAYCALC.cbl");
    e.open(&uri, PROGRAM);
    let (version, found) = e.diagnostics(&uri);
    assert_eq!(version, 1);
    let at = |text: &str| {
        let all: Vec<&Value> = found.iter().filter(|d| d["message"].as_str().unwrap().contains(text)).collect();
        assert_eq!(all.len(), 1, "{text}: {found:#?}");
        (show(&all[0]["range"]), all[0])
    };
    assert_eq!(at("GONE").0, "5:7-5:17");
    assert_eq!(at("NOWHERE").0, "14:21-14:28");
    let (range, in_copybook) = at("REC.cpy, line 3: ");
    assert_eq!(range, "4:7-4:16");
    let related = &in_copybook["relatedInformation"][0]["location"];
    assert!(same_file(related["uri"].as_str().unwrap(), &f.0.join("copy/REC.cpy")));
    assert_eq!(related["range"]["start"]["line"], 2);

    // Closing a file takes them away.
    e.tell("textDocument/didClose", json!({ "textDocument": { "uri": uri } }));
    assert_eq!(e.diagnostics(&uri).1, Vec::<Value>::new());
    e.stop();
}

#[test]
fn definitions_in_the_file_and_in_copybooks() {
    let f = project("definitions");
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("src/PAYCALC.cbl");
    e.open(&uri, PROGRAM);
    // It is after characters of one and of two UTF-16 code units.
    assert_eq!(e.definition(&uri, PROGRAM, "TOTAL."), [(uri.clone(), "6:11-6:16".to_string())]);
    assert_eq!(e.definition(&uri, PROGRAM, "SUB-PARA."), [(uri.clone(), "13:7-13:15".to_string())]);
    for (of, range) in [("REC-ID", "1:14-1:20"), ("COPY REC", "0:0-0:0"), ("REC.", "0:0-0:0")] {
        let found = e.definition(&uri, PROGRAM, of);
        assert_eq!(found.len(), 1, "{of}");
        assert!(same_file(&found[0].0, &f.0.join("copy/REC.cpy")));
        assert_eq!(found[0].1, range, "{of}");
    }
    for of in ["COPY GONE", "NOWHERE", "GOBACK"] {
        assert_eq!(e.definition(&uri, PROGRAM, of), [], "{of}");
    }
    e.stop();
}

/// Where the reader counts a column as a byte of the encoding (Micro Focus: FLAGEUC, message 1092,
/// Visual COBOL 8.0, HRCDRHCDIRCH), the places of the backend still count characters within a line
/// (`position_in_line`), and so does `Text::offset_at`: a definition after katakana of half width,
/// two bytes each in EUC-JP, is at the name itself, not two characters further on.
#[test]
fn definitions_after_euc_half_width_katakana_are_at_the_name() {
    let config = "[source]\ndialect = \"mf\"\nencoding = \"EUC-JP\"\n\n[copybooks]\npaths = [\"copy\"]\n";
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. KANA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY REC.
       PROCEDURE DIVISION.
           MOVE 1 TO REC-ID.
           GOBACK.
";
    let rec = "       01  REC.\n           05 K PIC X(4) VALUE \"ｱｲ\". 05 REC-ID PIC 9(4).\n";
    let f = Folder::new("euc-columns", &[("cobaltite.toml", config), ("src/KANA.cbl", program)]);
    std::fs::create_dir_all(f.0.join("copy")).unwrap();
    std::fs::write(f.0.join("copy/REC.cpy"), cobaltite_core::util::encode_with(rec, Some("EUC-JP")).unwrap()).unwrap();
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("src/KANA.cbl");
    e.open(&uri, program);
    let (line, character) = position(rec, "REC-ID");
    let found = e.definition(&uri, program, "REC-ID");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(same_file(&found[0].0, &f.0.join("copy/REC.cpy")));
    assert_eq!(found[0].1, format!("{line}:{character}-{line}:{}", character + 6));
    e.stop();
}

/// The same in UTF-8, whose bytes are the columns of Micro Focus too (on indirect evidence: 256 bytes of
/// source in UTF8, Visual COBOL 12.0, qEqyn_rdUHZxTI1S~ofKyA; docs/evidence/README.md, utf8-source-columns): after
/// あい, three bytes each, and é, two, a definition is at the name, and so is a diagnostic in the program.
#[test]
fn definitions_after_utf8_characters_are_at_the_name() {
    let config = "[source]\ndialect = \"mf\"\n\n[copybooks]\npaths = [\"copy\"]\n";
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. UTF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY REC.
       PROCEDURE DIVISION.
           DISPLAY \"あいé\" NOWHERE.
           MOVE 1 TO REC-ID.
           GOBACK.
";
    let rec = "       01  REC.\n           05 K PIC X(8) VALUE \"あいé\". 05 REC-ID PIC 9(4).\n";
    let f = Folder::new("utf8-columns", &[("cobaltite.toml", config), ("src/UTF.cbl", program), ("copy/REC.cpy", rec)]);
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("src/UTF.cbl");
    e.open(&uri, program);
    let (_, diagnostics) = e.diagnostics(&uri);
    let (line, character) = position(program, "NOWHERE");
    let at: Vec<String> = diagnostics.iter().filter(|d| d["message"].as_str().unwrap().contains("NOWHERE")).map(|d| show(&d["range"])).collect();
    assert_eq!(at, [format!("{line}:{character}-{line}:{}", character + 7)], "{diagnostics:#?}");
    let (line, character) = position(rec, "REC-ID");
    let found = e.definition(&uri, program, "REC-ID");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(same_file(&found[0].0, &f.0.join("copy/REC.cpy")));
    assert_eq!(found[0].1, format!("{line}:{character}-{line}:{}", character + 6));
    e.stop();
}

#[test]
fn outline_is_nested() {
    let f = project("outline");
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("src/PAYCALC.cbl");
    e.open(&uri, PROGRAM);
    let result = e.ask("textDocument/documentSymbol", json!({ "textDocument": { "uri": uri } })).response_result.unwrap();
    fn list(symbols: &Value, depth: usize, out: &mut Vec<String>) {
        for s in symbols.as_array().into_iter().flatten() {
            out.push(format!("{}{} {}", " ".repeat(depth), s["name"].as_str().unwrap(), show(&s["selectionRange"])));
            list(&s["children"], depth + 1, out);
        }
    }
    let mut out = Vec::new();
    list(&result, 0, &mut out);
    assert_eq!(
        out,
        [
            "PAYCALC 0:7-0:31",
            " IDENTIFICATION DIVISION 0:7-0:31",
            " DATA DIVISION 2:7-2:21",
            "  WORKING-STORAGE SECTION 3:7-3:31",
            "   01 REC 4:16-4:16",
            "   01 TOTAL 6:7-6:26",
            " PROCEDURE DIVISION 7:7-7:26",
            "  MAIN-PARA 8:7-8:17",
            "  SUB-PARA 13:7-13:16",
        ]
    );
    e.stop();
}

#[test]
fn follows_changes_in_the_editor_and_on_disk() {
    let f = project("changes");
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("src/PAYCALC.cbl");
    let has = |found: &[Value], text: &str| found.iter().any(|d| d["message"].as_str().unwrap().contains(text));
    e.open(&uri, PROGRAM);
    assert!(has(&e.diagnostics(&uri).1, "NOWHERE"));

    // Only the last of several changes is looked at.
    e.change(&uri, 2, "       nonsense");
    e.change(&uri, 3, &PROGRAM.replace("NOWHERE", "TOTAL"));
    let (version, found) = e.diagnostics(&uri);
    assert_eq!(version, 3);
    assert!(!has(&found, "NOWHERE"));

    // A request does not wait for a pause, and is answered for the new text.
    let moved = PROGRAM.replace("       01  TOTAL", "\n       01  TOTAL");
    e.change(&uri, 4, &moved);
    assert_eq!(e.definition(&uri, &moved, "TOTAL."), [(uri.clone(), "7:11-7:16".to_string())]);

    // A missing copybook is added, and another one corrected.
    f.write("copy/GONE.cpy", "       01  GONE PIC X.\n");
    e.tell("workspace/didChangeWatchedFiles", json!({ "changes": [{ "uri": f.uri("copy/GONE.cpy"), "type": 1 }] }));
    let found = e.diagnostics(&uri).1;
    assert!(!has(&found, "GONE") && has(&found, "REC.cpy"), "{found:#?}");
    f.write("copy/REC.cpy", &REC.replace("Q(4)", "X(4)"));
    e.tell("textDocument/didSave", json!({ "textDocument": { "uri": f.uri("copy/REC.cpy") } }));
    assert!(!has(&e.diagnostics(&uri).1, "REC.cpy"));
    e.stop();
}

/// Debugging lines are program text WITH DEBUGGING MODE (HRLHLHPDF203): the item on one is defined. The clause taken out, and written again: what is
/// told is what is told of the text opened anew.
#[test]
fn debugging_lines_follow_the_clause_hrlhlhpdf203() {
    let program = "       PROGRAM-ID. M.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. PC WITH DEBUGGING MODE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 1.
      D01 X PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           MOVE X TO N
      D    ADD 1 TO N
      D    PERFORM P1
           DISPLAY N
           STOP RUN.
       P1.
           DISPLAY \"P1\".
";
    let without = program.replace(" WITH DEBUGGING MODE", "");
    let f = Folder::new("debugging", &[("cobaltite.toml", "[source]\ndialect = \"mf\"\nformat = \"fixed\"\n"), ("a.cbl", program), ("b.cbl", &without)]);
    let e = Editor::new(Some(&f), json!({}));
    let texts = |found: Vec<Value>| found.iter().map(|d| d["message"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let uri = f.uri("a.cbl");
    e.open(&uri, program);
    let first = texts(e.diagnostics(&uri).1);
    assert!(!first.iter().any(|t| t.contains("X is not defined") || t.contains("never executed")), "{first:?}");
    e.change(&uri, 2, &without);
    let second = texts(e.diagnostics(&uri).1);
    assert!(second.iter().any(|t| t.contains("X is not defined")), "{second:?}");
    let other = f.uri("b.cbl");
    e.open(&other, &without);
    assert_eq!(texts(e.diagnostics(&other).1), second);
    e.change(&uri, 3, program);
    assert_eq!(texts(e.diagnostics(&uri).1), first);
    e.stop();
}

/// An edited configuration file of Pro*COBOL (Programmer's Guide 26, 14.8.8) counts for an open program also where it is
/// the only one of the project, so that no file is read from disk; and where both were saved together.
#[test]
fn a_configuration_file_of_an_open_program_14_8_8() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n           GOBACK.\n";
    let config = "[source]\nsql = \"oracle\"\nprecompiler-options = [\"CONFIG=my.cfg\"]\n";
    let f = Folder::new("configuration-file", &[("cobaltite.toml", config), ("my.cfg", "MODE=ANSI\n"), ("A.cbl", program)]);
    let e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("A.cbl");
    // Those told before may be told again; without the ones waited for, no more come and this fails.
    let is_refused = || e.diagnostics(&uri).1.iter().any(|d| d["message"].as_str().unwrap().contains("my.cfg:1: "));
    let wait_for = |refused: bool| {
        while is_refused() != refused {}
    };
    e.open(&uri, program);
    wait_for(false);
    let changed = |files: &[&str]| {
        let changes: Vec<Value> = files.iter().map(|p| json!({ "uri": f.uri(p), "type": 2 })).collect();
        e.tell("workspace/didChangeWatchedFiles", json!({ "changes": changes }));
    };
    f.write("my.cfg", "NOSUCHOPTION=1\n");
    changed(&["my.cfg"]);
    wait_for(true);
    f.write("my.cfg", "MODE=ANSI\n");
    changed(&["A.cbl", "my.cfg"]);
    wait_for(false);
    e.stop();
}

/// PREPROCESS(cobsql), which makes Pro*COBOL run (qfm1742952511753), is taken from the text in the editor, not
/// from the file as it is saved (cobaltite_project::Project::settings_of_text): a `$SET P(cobsql)` added or taken
/// out counts before it is saved. Seen here by what the project cannot take with it, `sql = "db2"`; and by a
/// U+FFFD in its line of directives, whose bytes in Shift_JIS are not known (HHBUCHCOMP08: columns are bytes).
#[test]
fn cobsql_of_unsaved_text() {
    let plain = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n           GOBACK.\n";
    let set = format!("      $SET P(cobsql) END-C ENDP\n{plain}");
    let config = "[source]\ndialect = \"mf\"\nsql = \"db2\"\n";
    let f = Folder::new("cobsql-unsaved", &[("cobaltite.toml", config), ("A.cbl", plain), ("B.cbl", &set)]);
    let e = Editor::new(Some(&f), json!({}));
    let conflict = "sql = Db2 and PREPROCESS(cobsql)";
    let has = |found: &[Value], text: &str| found.iter().any(|d| d["message"].as_str().unwrap().contains(text));
    let uri = f.uri("A.cbl");
    e.open(&uri, plain);
    assert!(!has(&e.diagnostics(&uri).1, conflict));
    e.change(&uri, 2, &set);
    let (version, found) = e.diagnostics(&uri);
    assert_eq!(version, 2);
    assert!(has(&found, conflict), "{found:#?}");
    e.change(&uri, 3, plain);
    assert!(!has(&e.diagnostics(&uri).1, conflict));
    // Saved with it, taken out in the editor.
    let saved = f.uri("B.cbl");
    e.open(&saved, plain);
    assert!(!has(&e.diagnostics(&saved).1, conflict));
    e.stop();

    let f = Folder::new("cobsql-unsaved-sjis", &[("cobaltite.toml", "[source]\ndialect = \"mf\"\nencoding = \"Shift_JIS\"\n"), ("A.cbl", plain)]);
    let e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("A.cbl");
    e.open(&uri, &format!("      $SET P(cobsql) END-C DEFINE=\u{FFFD} ENDP\n{plain}"));
    let found = e.diagnostics(&uri).1;
    assert!(has(&found, "line 1: the character U+FFFD of the text in the editor stands for bytes which are no character of Shift_JIS, in a line of directives"), "{found:#?}");
    // Not in a comment line of a file without directives, also with Ⅰ, which two codes of Shift_JIS stand for.
    let comment = format!("      * 売上 Ⅰ期 \u{FFFD}\n{plain}");
    e.change(&uri, 2, &comment);
    let (version, found) = e.diagnostics(&uri);
    assert_eq!(version, 2);
    assert!(!has(&found, "of the text in the editor"), "{found:#?}");
    e.stop();
}

#[test]
fn mistakes_in_the_configuration_are_shown_there() {
    let f = project("configuration");
    let e = Editor::new(Some(&f), json!({}));
    let (uri, config) = (f.uri("src/PAYCALC.cbl"), f.uri("cobaltite.toml"));
    f.write("cobaltite.toml", "[copybooks]\npaths = 1\n");
    e.open(&uri, PROGRAM);
    let found = e.diagnostics(&config).1;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["range"]["start"]["line"], 1);

    f.write("cobaltite.toml", CONFIG);
    e.tell("workspace/didChangeWatchedFiles", json!({ "changes": [{ "uri": config, "type": 2 }] }));
    assert_eq!(e.diagnostics(&config).1, Vec::<Value>::new());
    let found = e.diagnostics(&uri).1;
    assert!(!found.iter().any(|d| d["message"].as_str().unwrap().contains("copybook REC ")), "{found:#?}");
    e.stop();
}

/// VS Code has drive letters in lower case, and their colon escaped.
#[test]
#[cfg(windows)]
fn drive_letters_in_any_case() {
    let f = project("drive");
    let mut e = Editor::new(None, json!({}));
    let uri = f.uri("src/PAYCALC.cbl");
    let drive = uri.strip_prefix("file:///").unwrap().chars().next().unwrap();
    let uri = uri.replacen(&format!("{drive}:"), &format!("{}%3A", drive.to_ascii_lowercase()), 1);
    e.open(&uri, PROGRAM);
    assert_eq!(e.definition(&uri, PROGRAM, "TOTAL."), [(uri.clone(), "6:11-6:16".to_string())]);
    assert_eq!(e.definition(&uri, PROGRAM, "REC-ID")[0].1, "1:14-1:20");
    e.stop();
}

#[test]
fn files_without_a_project_or_not_saved_yet() {
    let f = Folder::new("loose", &[("REC.cpy", REC)]);
    let mut e = Editor::new(None, json!({}));
    let free = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\nA-PARA.\n  PERFORM A-PARA.\n";
    for uri in ["untitled:Untitled-1".to_string(), f.uri("new.cbl")] {
        e.open(&uri, free);
        assert_eq!(e.definition(&uri, free, "PERFORM A-PARA"), []);
        assert_eq!(e.definition(&uri, free, "A-PARA."), [(uri.clone(), "3:0-3:6".to_string())]);
    }
    // The copybook is next to it.
    e.open(&f.uri("other.cbl"), PROGRAM);
    assert_eq!(e.definition(&f.uri("other.cbl"), PROGRAM, "REC-ID")[0].1, "1:14-1:20");
    e.stop();
}

#[test]
fn asks_to_watch_files_and_refuses_what_it_does_not_know() {
    let mut e = Editor::new(None, json!({ "workspace": { "didChangeWatchedFiles": { "dynamicRegistration": true } } }));
    let Message::Request(r) = e.receive() else { panic!("not a request") };
    assert_eq!(r.method, "client/registerCapability");
    // The configuration files of Pro*COBOL too, whose options are settings (Programmer's Guide 26, 14.8.8).
    assert!(r.params.to_string().contains("**/*.[cC][fF][gG]"), "{}", r.params);
    e.connection.sender.send(Response::new_ok(r.id, Value::Null).into()).unwrap();
    assert!(e.ask("textDocument/hover", json!({})).response_result.is_err());
    assert!(e.ask("textDocument/definition", json!({})).response_result.is_err());
    e.tell("textDocument/didOpen", json!({ "wrong": 1 }));
    e.stop();
}

/// `CALL 'HELPER'` is to one which only OTHER has, in itself.
const CALLER: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALLER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  REC PIC X(4) VALUE 'A'.
       01  ITS-NAME PIC X(8) VALUE 'CALLED'.
       PROCEDURE DIVISION.
           CALL 'CALLED' USING REC.
           CALL 'HELPER'.
           CALL 'ENTERED'.
           CALL ITS-NAME.
           EXEC CICS LINK PROGRAM('OTHER') END-EXEC.
           GOBACK.
";

const CALLED: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALLED.
       DATA DIVISION.
       LINKAGE SECTION.
       01  PARM PIC X(9).
       PROCEDURE DIVISION USING PARM.
           DISPLAY PARM.
           GOBACK.
           ENTRY 'ENTERED'.
           GOBACK.
";

const OTHER: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. OTHER.
       PROCEDURE DIVISION.
           CALL 'HELPER'.
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HELPER.
       PROCEDURE DIVISION.
           GOBACK.
       END PROGRAM HELPER.
       END PROGRAM OTHER.
";

const TOO_SHORT: &str = "CALLED uses 9 bytes of PARM, but REC has only 4 bytes";

fn calls(name: &str) -> Folder {
    let files = [("cobaltite.toml", ""), ("CALLER.cbl", CALLER), ("CALLED.cbl", CALLED), ("sub/OTHER.cbl", OTHER)];
    Folder::new(name, &files)
}

fn too_short(found: &[Value]) -> Vec<String> {
    let of_call = found.iter().filter(|d| d["message"].as_str().unwrap().contains(TOO_SHORT));
    of_call.map(|d| show(&d["range"])).collect()
}

fn changed(e: &Editor, f: &Folder, file: &str) {
    e.tell("workspace/didChangeWatchedFiles", json!({ "changes": [{ "uri": f.uri(file), "type": 2 }] }));
}

#[test]
fn calls_lead_to_programs_in_other_files() {
    let f = calls("programs");
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("CALLER.cbl");
    e.open(&uri, CALLER);
    // The others are read after it.
    assert_eq!(too_short(&e.diagnostics(&uri).1), Vec::<String>::new());
    let (version, found) = e.diagnostics(&uri);
    assert_eq!((version, too_short(&found)), (json!(1), vec!["7:31-7:34".to_string()]));

    for (of, file, range) in [
        ("'CALLED' USING", "CALLED.cbl", "1:19-1:25"),
        ("'ENTERED'", "CALLED.cbl", "8:17-8:18"),
        ("'OTHER'", "sub/OTHER.cbl", "1:19-1:24"),
        ("ITS-NAME.", "CALLER.cbl", "5:11-5:19"),
    ] {
        let found = e.definition(&uri, CALLER, of);
        assert_eq!(found.len(), 1, "{of}");
        assert!(same_file(&found[0].0, &f.0.join(file)), "{of}");
        assert_eq!(found[0].1, range, "{of}");
    }
    assert_eq!(e.definition(&uri, CALLER, "'HELPER'"), []);

    // In an open file it is where it is in the editor; also the one within it.
    let (other, text) = (f.uri("sub/OTHER.cbl"), format!("\n{OTHER}"));
    e.open(&other, &text);
    assert_eq!(e.definition(&uri, CALLER, "'OTHER'"), [(other.clone(), "2:19-2:24".to_string())]);
    assert_eq!(e.definition(&other, &text, "'HELPER'"), [(other.clone(), "7:19-7:25".to_string())]);
    e.stop();
}

/// IDX-027 (HRLHLHCLANU008, HRLHLHPDF804): from a CALL in OUTER to its own INNER, also two levels down; from one in MAIN, of the same file or of
/// another, to the separate INNER, or nowhere where there is none.
#[test]
fn a_call_leads_to_the_program_in_its_scope_hrlhlhclanu008_hrlhlhpdf804() {
    let program = |name: &str, statement: &str, inside: &str| {
        format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       PROCEDURE DIVISION.\n           {statement}\n           GOBACK.\n{inside}       END PROGRAM {name}.\n")
    };
    // The names in the CALLs are told apart by their letters only for the test: Micro Focus finds each.
    let deep = program("MID", "CALL 'Inner'.", &program("INNER", "CONTINUE.", ""));
    let outer = program("OUTER", "CALL 'INNER'.", &format!("{}{deep}", program("INNER", "CONTINUE.", "")));
    let both = format!("{outer}{}", program("MAIN", "CALL 'inner'.", ""));
    let other = program("OTHER", "CALL 'INNER'.", "");
    let separate = program("INNER", "CONTINUE.", "");
    for is_there in [false, true] {
        let files = [("cobaltite.toml", "[source]\ndialect = \"mf\"\n"), ("BOTH.cbl", both.as_str()), ("OTHER.cbl", other.as_str()), ("sub/SEPARATE.cbl", separate.as_str())];
        let f = Folder::new(if is_there { "scope" } else { "scope-none" }, &files[..if is_there { 4 } else { 3 }]);
        let mut e = Editor::new(Some(&f), json!({}));
        let (uri, uri_of_other) = (f.uri("BOTH.cbl"), f.uri("OTHER.cbl"));
        e.open(&uri, &both);
        e.open(&uri_of_other, &other);
        assert_eq!(e.definition(&uri, &both, "'INNER'"), [(uri.clone(), "6:19-6:24".to_string())]);
        assert_eq!(e.definition(&uri, &both, "'Inner'"), [(uri.clone(), "17:19-17:24".to_string())]);
        for (from, text, name) in [(&uri, &both, "'inner'"), (&uri_of_other, &other, "'INNER'")] {
            let found = e.definition(from, text, name);
            assert_eq!(found.len(), usize::from(is_there), "{name}: {found:?}");
            assert!(found.iter().all(|(file, at)| same_file(file, &f.0.join("sub/SEPARATE.cbl")) && at == "1:19-1:24"), "{name}: {found:?}");
        }
        e.stop();
    }
}

/// IDX-048, 051 and 053: to an ENTRY of a contained program only from where that program is reached, and to one whose literal has a space at its end.
#[test]
fn a_call_leads_to_an_entry_and_a_name_with_a_space() {
    let text = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. OUTER.\n       PROCEDURE DIVISION.\n           CALL 'E1'.\n           CALL 'INNER'.\n       ENTRY 'E2'.\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. \"Inner \".\n       PROCEDURE DIVISION.\n           CALL 'e2'.\n       ENTRY 'E1'.\n           GOBACK.\n       END PROGRAM \"Inner \".\n       END PROGRAM OUTER.\n";
    let main = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           CALL 'E1'.\n           GOBACK.\n";
    let f = Folder::new("entry-inside", &[("cobaltite.toml", "[source]\ndialect = \"mf\"\n"), ("OUTER.cbl", text), ("MAIN.cbl", main)]);
    let mut e = Editor::new(Some(&f), json!({}));
    let (uri, uri_of_main) = (f.uri("OUTER.cbl"), f.uri("MAIN.cbl"));
    e.open(&uri, text);
    e.open(&uri_of_main, main);
    let line = |found: Vec<(String, String)>| found.into_iter().map(|(file, at)| (file, at.split(':').next().unwrap().to_string())).collect::<Vec<_>>();
    assert_eq!(line(e.definition(&uri, text, "'E1'")), [(uri.clone(), "10".to_string())]);
    assert_eq!(line(e.definition(&uri, text, "'INNER'")), [(uri.clone(), "7".to_string())]);
    assert_eq!(line(e.definition(&uri, text, "'e2'")), [(uri.clone(), "5".to_string())]);
    assert_eq!(e.definition(&uri_of_main, main, "'E1'"), []);
    e.stop();
}

/// Right after the file is opened, the others have not been read yet.
#[test]
fn calls_lead_to_programs_which_have_to_be_read_first() {
    let f = calls("early");
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("CALLER.cbl");
    e.open(&uri, CALLER);
    let found = e.definition(&uri, CALLER, "'OTHER'");
    assert_eq!(found.len(), 1);
    assert!(same_file(&found[0].0, &f.0.join("sub/OTHER.cbl")));
    // There is none, which is known by now.
    assert_eq!(e.definition(&uri, CALLER, "'HELPER'"), []);
    e.stop();
}

#[test]
fn calls_are_checked_with_what_is_open_else_on_disk() {
    let f = calls("checked");
    let mut e = Editor::new(Some(&f), json!({}));
    let (caller, called) = (f.uri("CALLER.cbl"), f.uri("CALLED.cbl"));
    let next = |e: &Editor| too_short(&e.diagnostics(&caller).1).len();
    e.open(&caller, CALLER);
    assert_eq!((next(&e), next(&e)), (0, 1));

    // Not saved, then given up.
    let shorter = CALLED.replace("X(9)", "X(4)");
    e.open(&called, CALLED);
    e.change(&called, 2, &shorter);
    assert_eq!(next(&e), 0);
    e.tell("textDocument/didClose", json!({ "textDocument": { "uri": called } }));
    assert_eq!(next(&e), 1);

    // Changed outside of the editor, removed and added.
    f.write("CALLED.cbl", &shorter);
    changed(&e, &f, "CALLED.cbl");
    assert_eq!(next(&e), 0);
    f.write("CALLED.cbl", CALLED);
    changed(&e, &f, "CALLED.cbl");
    assert_eq!(next(&e), 1);
    std::fs::remove_file(f.0.join("CALLED.cbl")).unwrap();
    changed(&e, &f, "CALLED.cbl");
    assert_eq!(next(&e), 0);
    assert_eq!(e.definition(&caller, CALLER, "'CALLED' USING"), []);
    f.write("sub/NEW.cbl", CALLED);
    changed(&e, &f, "sub/NEW.cbl");
    assert_eq!(next(&e), 1);
    assert!(same_file(&e.definition(&caller, CALLER, "'CALLED' USING")[0].0, &f.0.join("sub/NEW.cbl")));
    e.stop();
}

#[test]
fn calls_follow_the_configuration() {
    let f = calls("excluded");
    let e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("CALLER.cbl");
    let until = |count: usize| while too_short(&e.diagnostics(&uri).1).len() != count {};
    e.open(&uri, CALLER);
    until(1);
    // With a mistake in it, it stays as it was.
    f.write("cobaltite.toml", "[project]\nexclude = 1\n");
    changed(&e, &f, "cobaltite.toml");
    assert_eq!(e.diagnostics(&f.uri("cobaltite.toml")).1.len(), 1);
    assert_eq!(too_short(&e.diagnostics(&uri).1).len(), 1);
    f.write("cobaltite.toml", "[project]\nexclude = [\"CALLED.cbl\"]\n");
    changed(&e, &f, "cobaltite.toml");
    until(0);
    f.write("cobaltite.toml", "");
    changed(&e, &f, "cobaltite.toml");
    until(1);
    e.stop();
}

#[test]
fn calls_within_a_file_without_a_project() {
    let f = Folder::new("within", &[]);
    let mut e = Editor::new(None, json!({}));
    let uri = f.uri("BOTH.cbl");
    let both = format!("{CALLER}       END PROGRAM CALLER.\n{CALLED}       END PROGRAM CALLED.\n");
    e.open(&uri, &both);
    let found = e.diagnostics(&uri).1;
    assert_eq!(too_short(&found), ["7:31-7:34"], "{found:#?}");
    assert_eq!(e.definition(&uri, &both, "'CALLED' USING"), [(uri.clone(), "15:19-15:25".to_string())]);
    e.stop();
}

/// Hover shows the declaration of what a name stands for: what it is, its level and clauses, where
/// its bytes are, and where it is declared, also in a copybook.
#[test]
fn hover_shows_declarations() {
    let f = project("hover");
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("src/PAYCALC.cbl");
    e.open(&uri, PROGRAM);
    let range = |(line, character): (usize, usize), length: usize| format!("{line}:{character}-{line}:{}", character + length);

    let at = position(PROGRAM, "TOTAL.");
    let (text, shown) = e.hover(&uri, at).unwrap();
    assert_eq!(shown, range(at, 5));
    for part in ["**data item** `TOTAL`", "```cobol\n01 PIC 9(4)\n```", "offset 0, length 4", "Defined in this file, line 7"] {
        assert!(text.contains(part), "{part}: {text}");
    }
    // At the declaration itself.
    let at = position(PROGRAM, "TOTAL PIC");
    assert_eq!(e.hover(&uri, at).unwrap().1, range(at, 5));

    let at = position(PROGRAM, "REC-ID");
    let (text, shown) = e.hover(&uri, at).unwrap();
    assert_eq!(shown, range(at, 6));
    for part in ["**data item** `REC-ID OF REC`", "```cobol\n05 PIC 9(4)\n```", "offset 0, length 4", "Defined in copybook `REC.cpy`, line 2"] {
        assert!(text.contains(part), "{part}: {text}");
    }

    let (text, _) = e.hover(&uri, position(PROGRAM, "SUB-PARA.")).unwrap();
    assert_eq!(text, "**paragraph** `SUB-PARA`\n\nDefined in this file, line 14");
    assert_eq!(e.hover(&uri, (13, 7)).unwrap().1, "13:7-13:15");

    // Not declared, and no name.
    for of in ["NOWHERE", "GOBACK", "PROCEDURE"] {
        assert_eq!(e.hover(&uri, position(PROGRAM, of)), None, "{of}");
    }
    e.stop();
}

/// Names which CICS provides are not declared; hover tells what is known of them.
#[test]
fn hover_on_names_of_cics() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MENU.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-AREA PIC X(10).
       PROCEDURE DIVISION.
           IF EIBCALEN = 0 MOVE SPACE TO WS-AREA END-IF.
           EXEC CICS RETURN END-EXEC.
";
    let f = Folder::new("hover-cics", &[("cobaltite.toml", ""), ("MENU.cbl", program)]);
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("MENU.cbl");
    e.open(&uri, program);
    let at = position(program, "EIBCALEN");
    let (text, shown) = e.hover(&uri, at).unwrap();
    assert_eq!(text, "**built-in** `EIBCALEN`\n\nCICS: PIC S9(4) COMP");
    assert_eq!(shown, format!("{}:{}-{}:{}", at.0, at.1, at.0, at.1 + 8));
    e.stop();
}

const VARIABLE: u64 = 6;
const FUNCTION: u64 = 3;
const STRUCT: u64 = 22;
const KEYWORD: u64 = 14;

fn labels(found: &[(String, u64, String)], kind: u64) -> Vec<&str> {
    found.iter().filter(|(_, k, _)| *k == kind).map(|(l, _, _)| l.as_str()).collect()
}

/// Completion offers the names of the program, those of its copybooks too, and the reserved words
/// of the dialect: IBM reserves MOVE but not CURSOR, which Table 83 of Appendix E "Reserved words"
/// (p. 761 ff., Enterprise COBOL for z/OS 6.4 Language Reference, SC27-8713-03) lists without a mark
/// under Reserved; the parser has that list (`Dialect::reserves`).
#[test]
fn completion_offers_names_and_reserved_words() {
    let f = project("completion");
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("src/PAYCALC.cbl");
    e.open(&uri, PROGRAM);
    let found = e.completion(&uri, position(PROGRAM, "PERFORM"));
    let mut names = labels(&found, VARIABLE);
    names.sort();
    assert_eq!(names, ["REC-BAD", "REC-ID", "TOTAL"]);
    assert_eq!(labels(&found, STRUCT), ["REC"]);
    let mut paragraphs = labels(&found, FUNCTION);
    paragraphs.sort();
    assert_eq!(paragraphs, ["MAIN-PARA", "SUB-PARA"]);
    let total = found.iter().find(|(l, ..)| l == "TOTAL").unwrap();
    assert_eq!(total.2, "data item: 01 PIC 9(4)");
    let words = labels(&found, KEYWORD);
    assert!(words.contains(&"MOVE") && words.contains(&"PERFORM"));
    assert!(!words.contains(&"CURSOR"));
    // Each once.
    let mut all: Vec<&str> = found.iter().map(|(l, ..)| l.as_str()).collect();
    let count = all.len();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), count);
    e.stop();
}

/// The names of one program are not offered in another one of the file, nested or not.
#[test]
fn completion_offers_the_names_of_the_program_there() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  OUTER-ITEM PIC X.
       PROCEDURE DIVISION.
       OUTER-PARA.
           DISPLAY OUTER-ITEM.
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  INNER-ITEM PIC X.
       PROCEDURE DIVISION.
       INNER-PARA.
           DISPLAY INNER-ITEM.
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM OUTER.
";
    let f = Folder::new("completion-nested", &[("cobaltite.toml", ""), ("OUTER.cbl", program)]);
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("OUTER.cbl");
    e.open(&uri, program);
    // After the last END PROGRAM, where the next lines are being written, it is the outer one.
    let (line, character) = position(program, "END PROGRAM OUTER.");
    let after_end = (line, character + "END PROGRAM OUTER.".len());
    let cases = [
        ("DISPLAY OUTER-ITEM", position(program, "DISPLAY OUTER-ITEM"), "OUTER", "INNER"),
        ("DISPLAY INNER-ITEM", position(program, "DISPLAY INNER-ITEM"), "INNER", "OUTER"),
        ("after END PROGRAM OUTER", after_end, "OUTER", "INNER"),
    ];
    for (at, cursor, own, other) in cases {
        let found = e.completion(&uri, cursor);
        let named = |kind: u64| labels(&found, kind).into_iter().map(String::from).collect::<Vec<_>>();
        assert_eq!(named(VARIABLE), [format!("{own}-ITEM")], "{at}");
        assert_eq!(named(FUNCTION), [format!("{own}-PARA")], "{at}");
        assert!(!found.iter().any(|(l, ..)| l.starts_with(other)), "{at}");
    }
    e.stop();
}

/// The reserved words are those of the table of the version of Micro Focus (HRLHLHARES01U005,
/// `words/mf`): 11.0 reserves JSON from level 19, Object COBOL 4.1 has no JSON; both reserve CURSOR
/// and MOVE. Without a version the parser takes a table too, which has JSON.
#[test]
fn completion_offers_the_reserved_words_of_the_version() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MFPROG.
       PROCEDURE DIVISION.
           GOBACK.
";
    let cases = [("words-mf11", "syntax = \"MF:VC-11.0\"\n", true), ("words-oc41", "syntax = \"MF:OC-4.1\"\n", false), ("words-mf", "", true)];
    for (name, syntax, has_json) in cases {
        let config = format!("[source]\ndialect = \"mf\"\n{syntax}");
        let f = Folder::new(name, &[("cobaltite.toml", &config), ("MFPROG.cbl", program)]);
        let mut e = Editor::new(Some(&f), json!({}));
        let uri = f.uri("MFPROG.cbl");
        e.open(&uri, program);
        let found = e.completion(&uri, position(program, "GOBACK"));
        let words = labels(&found, KEYWORD);
        assert!(words.contains(&"CURSOR") && words.contains(&"MOVE"), "{config}");
        assert_eq!(words.contains(&"JSON"), has_json, "{config}");
        e.stop();
    }
}

/// The reserved words follow `cobol.dir` as it changes, without a restart: REMOVE takes CURSOR away,
/// ADDRSV adds a word which no list has (HRCDRHCDIR12, 13, 4C, 50 and 5L of Visual COBOL 11.0), and
/// MFLEVEL"10" takes away the words of later levels, as JSON of level 19 (HRCDRHCDIR4E).
#[test]
fn completion_follows_the_directives_of_cobol_dir() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MFPROG.
       PROCEDURE DIVISION.
           GOBACK.
";
    let keywords = |e: &mut Editor, uri: &str| -> Vec<String> {
        let found = e.completion(uri, position(program, "GOBACK"));
        labels(&found, KEYWORD).into_iter().map(String::from).collect()
    };

    let config = "[source]\ndialect = \"mf\"\nsyntax = \"MF:VC-11.0\"\n";
    let f = Folder::new("words-cobol-dir", &[("cobaltite.toml", config), ("MFPROG.cbl", program)]);
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("MFPROG.cbl");
    e.open(&uri, program);
    let words = keywords(&mut e, &uri);
    assert!(words.iter().any(|w| w == "CURSOR") && !words.iter().any(|w| w == "MYWORD"));
    f.write("cobol.dir", "REMOVE\"CURSOR\" ADDRSV\"MYWORD\"\n");
    let words = keywords(&mut e, &uri);
    assert!(!words.iter().any(|w| w == "CURSOR") && words.iter().any(|w| w == "MYWORD"), "{words:?}");
    e.stop();

    let f = Folder::new("words-cobol-dir-level", &[("cobaltite.toml", "[source]\ndialect = \"mf\"\n"), ("MFPROG.cbl", program)]);
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("MFPROG.cbl");
    e.open(&uri, program);
    assert!(keywords(&mut e, &uri).iter().any(|w| w == "JSON"));
    f.write("cobol.dir", "MFLEVEL\"10\"\n");
    let words = keywords(&mut e, &uri);
    assert!(!words.iter().any(|w| w == "JSON") && words.iter().any(|w| w == "MOVE"), "{words:?}");
    e.stop();
}

/// The editor decodes a file in its own encoding, `check`, `run` and the copybooks read it in that of the project
/// (`encoding` of `cobaltite.toml`; docs/using/input/README.md, bytes which are no character). The server tells where the two
/// differ: a Shift_JIS file which the editor read as UTF-8, bytes which are no character of EUC-JP, named in hex at
/// their U+FFFD, and a U+FFFD which no bytes explain.
#[test]
fn editor_text_against_the_file_in_the_encoding_of_the_project() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. ENC.
       PROCEDURE DIVISION.
      * 日本語
           DISPLAY \"ｱｲ\".
           GOBACK.
";
    let has = |found: &[Value], text: &str| found.iter().filter(|d| d["message"].as_str().unwrap().contains(text)).map(|d| show(&d["range"])).collect::<Vec<_>>();
    // Shift_JIS on disk, read by the editor as UTF-8: its text has U+FFFD.
    let config = "[source]\nencoding = \"Shift_JIS\"\n";
    let f = Folder::new("enc-sjis", &[("cobaltite.toml", config)]);
    let bytes = cobaltite_core::util::encode_with(program, Some("Shift_JIS")).unwrap();
    std::fs::create_dir_all(f.0.join("src")).unwrap();
    std::fs::write(f.0.join("src/ENC.cbl"), &bytes).unwrap();
    let e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("src/ENC.cbl");
    let as_utf8 = String::from_utf8_lossy(&bytes).into_owned();
    e.open(&uri, &as_utf8);
    let found = e.diagnostics(&uri).1;
    let line = as_utf8.lines().position(|l| l.contains('\u{FFFD}')).unwrap();
    let width = as_utf8.lines().nth(line).unwrap().encode_utf16().count();
    assert_eq!(has(&found, "the editor reads this file as UTF-8, while it is read as Shift_JIS"), [format!("{line}:0-{line}:{width}")], "{found:#?}");
    assert!(!has(&found, "U+FFFD, which the editor puts in").is_empty(), "{found:#?}");
    // The same file in the editor as Shift_JIS: nothing about it.
    e.change(&uri, 2, program);
    let found = e.diagnostics(&uri).1;
    assert!(has(&found, "editor").is_empty() && has(&found, "no character").is_empty(), "{found:#?}");
    // A U+FFFD typed into it.
    e.change(&uri, 3, &program.replace("ｱｲ", "ｱ\u{FFFD}"));
    let found = e.diagnostics(&uri).1;
    assert_eq!(has(&found, "U+FFFD, which the editor puts in"), ["4:21-4:22"], "{found:#?}");
    assert!(has(&found, "it is no character of Shift_JIS").len() == 1);
    e.stop();

    // EUC-JP with X'FF', which is no character of it, in the comment: the editor has the U+FFFD where the reader has.
    let config = "[source]\nencoding = \"EUC-JP\"\n";
    let f = Folder::new("enc-euc", &[("cobaltite.toml", config)]);
    let mut bytes = cobaltite_core::util::encode_with(program, Some("EUC-JP")).unwrap();
    let at = bytes.windows(2).position(|w| w == b"* ").unwrap() + 2;
    bytes.insert(at, 0xFF);
    std::fs::create_dir_all(f.0.join("src")).unwrap();
    std::fs::write(f.0.join("src/ENC.cbl"), &bytes).unwrap();
    let e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("src/ENC.cbl");
    e.open(&uri, &cobaltite_core::util::decode_bytes_with(&bytes, Some("EUC-JP")));
    let found = e.diagnostics(&uri).1;
    assert_eq!(has(&found, "bytes X'FF' are no character of EUC-JP"), ["3:8-3:9"], "{found:#?}");
    assert!(has(&found, "U+FFFD, which the editor puts in").is_empty() && has(&found, "the editor reads").is_empty(), "{found:#?}");
    e.stop();
}

/// A file which begins with the byte order mark of UTF-8 is read in UTF-8 in a project in Shift_JIS, as editors read
/// it: the mark overrides SOURCE-ENCODING for its file (GUID-8D8BB85B of Visual COBOL 11.0). The server tells no
/// difference from the editor's text then, and names bytes which are no character of UTF-8 as such.
#[test]
fn byte_order_mark_of_utf8_in_a_shift_jis_project_guid_8d8bb85b() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. ENC.
       PROCEDURE DIVISION.
      * 日本語
           GOBACK.
";
    let has = |found: &[Value], text: &str| found.iter().filter(|d| d["message"].as_str().unwrap().contains(text)).map(|d| show(&d["range"])).collect::<Vec<_>>();
    let f = Folder::new("enc-bom", &[("cobaltite.toml", "[source]\nencoding = \"Shift_JIS\"\n")]);
    std::fs::create_dir_all(f.0.join("src")).unwrap();
    std::fs::write(f.0.join("src/ENC.cbl"), [&b"\xEF\xBB\xBF"[..], program.as_bytes()].concat()).unwrap();
    let e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("src/ENC.cbl");
    e.open(&uri, program);
    let found = e.diagnostics(&uri).1;
    assert!(has(&found, "editor").is_empty() && has(&found, "no character").is_empty(), "{found:#?}");
    e.stop();

    // X'FF' in the comment: no character of UTF-8, where the editor has its U+FFFD.
    let mut bytes = [&b"\xEF\xBB\xBF"[..], program.as_bytes()].concat();
    let at = bytes.windows(2).position(|w| w == b"* ").unwrap() + 2;
    bytes.insert(at, 0xFF);
    std::fs::write(f.0.join("src/ENC.cbl"), &bytes).unwrap();
    let e = Editor::new(Some(&f), json!({}));
    e.open(&uri, &String::from_utf8_lossy(&bytes[3..]));
    let found = e.diagnostics(&uri).1;
    assert_eq!(has(&found, "bytes X'FF' are no character of UTF-8, by the byte order mark of the file"), ["3:8-3:9"], "{found:#?}");
    assert!(has(&found, "the editor reads").is_empty(), "{found:#?}");
    e.stop();

    // The byte order mark of UTF-16 in a project in Shift_JIS: the file is refused, naming the mark.
    let units: Vec<u8> = program.encode_utf16().flat_map(u16::to_le_bytes).collect();
    std::fs::write(f.0.join("src/ENC.cbl"), [&b"\xFF\xFE"[..], &units[..]].concat()).unwrap();
    let e = Editor::new(Some(&f), json!({}));
    e.open(&uri, program);
    let found = e.diagnostics(&uri).1;
    assert_eq!(has(&found, "the byte order mark of UTF-16LE"), ["0:0-0:31"], "{found:#?}");
    e.stop();
}

/// At a version of Micro Focus whose storage pages were not read (cobaltite_rules::storage_checked; 3.0 is not
/// known, 4.0 on lets COMP-X have 16 bytes, HRLHLHPDF40Q), hover shows no offset and length but says why, and a
/// warning tells it once for the file, as `cobaltite layout` refuses such a version (T0415, T0425). At 8.0
/// to 11.0, whose pages were read (10.0: orn0QZ4XgkL2ETAB_kfGIw), both are there.
#[test]
fn hover_withholds_layouts_where_the_storage_rules_are_not_known_hrlhlhpdf40q() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MFPROG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTAL PIC 9(4).
       PROCEDURE DIVISION.
           MOVE 1 TO TOTAL.
           GOBACK.
";
    for (name, syntax, known) in [
        ("storage-mf30", "MF:VC-3.0", false),
        ("storage-mf8", "MF:VC-8.0", true),
        ("storage-mf9", "MF:VC-9.0", true),
        ("storage-mf10", "MF:VC-10.0", true),
        ("storage-mf11", "MF:VC-11.0", true),
    ] {
        let config = format!("[source]\ndialect = \"mf\"\nsyntax = \"{syntax}\"\n");
        let f = Folder::new(name, &[("cobaltite.toml", &config), ("MFPROG.cbl", program)]);
        let mut e = Editor::new(Some(&f), json!({}));
        let uri = f.uri("MFPROG.cbl");
        e.open(&uri, program);
        let (_, found) = e.diagnostics(&uri);
        let warned: Vec<&Value> = found.iter().filter(|d| d["message"].as_str().unwrap().contains("The storage rules of")).collect();
        let (text, _) = e.hover(&uri, position(program, "TOTAL.")).unwrap();
        assert!(text.contains("**data item** `TOTAL`"), "{syntax}: {text}");
        if known {
            assert!(warned.is_empty(), "{syntax}: {found:#?}");
            assert!(text.contains("offset 0, length 4") && !text.contains("not shown"), "{syntax}: {text}");
        } else {
            assert_eq!(warned.len(), 1, "{syntax}: {found:#?}");
            assert_eq!(warned[0]["severity"], 2, "{syntax}: a warning");
            assert!(warned[0]["message"].as_str().unwrap().contains("Offsets and lengths of data items are not shown."), "{warned:#?}");
            assert!(!text.contains("offset 0"), "{syntax}: {text}");
            assert!(text.contains("Offset and length not shown: The storage rules of"), "{syntax}: {text}");
            assert!(text.contains("MF:VC-2.1, MF:VC-2.2"), "{syntax}: names the versions where they are known: {text}");
        }
        e.stop();
    }
}

/// A class in fixed format: the text after CLASS-ID, the entry in its Object-Storage Section, and what its method shows.
fn class(head: &str, entry: &str, shown: &str) -> String {
    let lines = [
        &format!("CLASS-ID. {head}."), "OBJECT SECTION.", "CLASS-CONTROL.", "    Account IS CLASS \"account\"", "    Savings IS CLASS \"savings\"",
        "    Base IS CLASS \"base\".", "OBJECT.", "OBJECT-STORAGE SECTION.", &format!("01 {entry} PIC X(5)."), "METHOD-ID. \"show\".",
        "PROCEDURE DIVISION.", &format!("    DISPLAY {shown}"), "    EXIT METHOD.", "END METHOD \"show\".", "END OBJECT.",
        &format!("END CLASS {}.", head.split(' ').next().unwrap()),
    ];
    lines.iter().map(|l| format!("       {l}\n")).collect()
}

/// [MF] The data which a class gets by WITH DATA is that of the class in another file of the project (HRLHLHOOXT02; 11.3.2.1
/// and 15.2.1 of "OO Programming with Object COBOL", Server Express 2.0), as for `check --project`: its names are known, lead
/// to that file, and follow it when it is changed on disk. Without it the class is told, not the names.
#[test]
fn data_of_another_class_hrlhlhooxt02() {
    let account = |item: &str| class("Account DATA IS PROTECTED INHERITS FROM Base", item, item);
    let savings = class("Savings INHERITS FROM Account WITH DATA", "Own", "Item Gone Own");
    let config = "[source]\nformat = \"fixed\"\ndialect = \"mf\"\n";
    let f = Folder::new("with-data", &[("cobaltite.toml", config), ("Account.cbl", &account("Item")), ("Savings.cbl", &savings)]);
    let mut e = Editor::new(Some(&f), json!({}));
    let uri = f.uri("Savings.cbl");
    e.open(&uri, &savings);
    // Not the remarks.
    let texts = |found: Vec<Value>| -> Vec<String> {
        let all = found.iter().map(|d| format!("{} {}", show(&d["range"]), d["message"].as_str().unwrap()));
        all.filter(|t| t.contains("not defined") || t.contains("WITH DATA")).collect()
    };
    assert_eq!(texts(e.diagnostics(&uri).1), ["11:24-11:28 GONE is not defined"]);
    let found = e.definition(&uri, &savings, "Item Gone");
    assert!(found.len() == 1 && same_file(&found[0].0, &f.0.join("Account.cbl")) && found[0].1 == "8:10-8:14", "{found:?}");
    let hover = e.hover(&uri, position(&savings, "Item Gone")).unwrap();
    assert!(hover.0.contains("X(5)"), "{hover:?}");

    // The text in the editor is parsed again, with the same data once.
    let edited = savings.replace("Gone Own", "Own");
    e.change(&uri, 2, &edited);
    let (version, found) = e.diagnostics(&uri);
    assert_eq!((version, texts(found)), (json!(2), vec![]));

    // The class has another item now.
    f.write("Account.cbl", &account("Entry-1"));
    changed(&e, &f, "Account.cbl");
    assert_eq!(texts(e.diagnostics(&uri).1), ["11:19-11:23 ITEM is not defined"]);

    // It is gone.
    std::fs::remove_file(f.0.join("Account.cbl")).unwrap();
    e.tell("workspace/didChangeWatchedFiles", json!({ "changes": [{ "uri": f.uri("Account.cbl"), "type": 3 }] }));
    let found = texts(e.diagnostics(&uri).1);
    assert!(found.len() == 1 && found[0].starts_with("0:") && found[0].contains("the class \"account\" was not found"), "{found:?}");
    e.stop();
}

/// The rule file of a project and its release count in the editor (docs/using/rule-files.md): a directive which the file adds
/// is known, and refused at the release which does not have it.
#[test]
fn a_directive_of_a_rule_file() {
    let program = "      $SET OUR-TRACE\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n           GOBACK.\n";
    let ours = "format = 1\nname = 'our'\nextends = ['MF']\nvendor = 'MF'\n[release.'VC-2.3-U2-OURS']\nparent = 'VC-2.3-U2'\n[why]\nours = 'which only our release has'\n[directive.OUR-TRACE]\nhas = false\nwhy = 'ours'\nsince.'VC-2.3-U2-OURS' = { has = true }\n[[directive.OUR-TRACE.form]]\nplain = true\nnothing = true\n";
    for (release, is_there) in [("VC-2.3-U2-OURS", true), ("VC-2.3-U2", false)] {
        let config = format!("[source]\ndialect = \"MF:{release}\"\nrules = [\"our.toml\"]\n");
        let f = Folder::new(&format!("rule-file-{is_there}"), &[("cobaltite.toml", &config), ("our.toml", ours), ("A.cbl", program)]);
        let e = Editor::new(Some(&f), json!({}));
        let uri = f.uri("A.cbl");
        e.open(&uri, program);
        let (_, told) = e.diagnostics(&uri);
        let is_refused = told.iter().any(|d| d["message"].as_str().unwrap().contains("OUR-TRACE"));
        assert_eq!(is_refused, !is_there, "{release}: {told:?}");
        e.stop();
    }
}

/// STR-270, 272, 273 (HRLHLHCOMP02): a copybook which cannot be read alone is information in the editor, at the place where the parser
/// stopped, with copybooks read and without; a source and a copybook with a source unit are errors.
#[test]
fn a_copybook_which_is_a_part_is_information_hrlhlhcomp02() {
    for expand in [true, false] {
        let toml = format!("[project]\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n\n[copybooks]\npaths = [\"copy\"]\nexpand = {expand}\n");
        let part = "PIC X(20).\n";
        let folder = Folder::new(&format!("part-{expand}"), &[("cobaltite.toml", &toml), ("src/N.cpy", part), ("copy/N.cbl", part), ("src/N.cbl", part), ("src/W.cpy", "PROGRAM-ID. W.\n)( IS NOT COBOL.\n")]);
        let editor = Editor::new(Some(&folder), json!({}));
        for (file, text, severity) in [("src/N.cpy", part, 3), ("copy/N.cbl", part, 3), ("src/N.cbl", part, 1), ("src/W.cpy", "PROGRAM-ID. W.\n)( IS NOT COBOL.\n", 1)] {
            let uri = folder.uri(file);
            editor.open(&uri, text);
            let (_, found) = editor.diagnostics(&uri);
            let [one] = &found[..] else { panic!("{file} {expand}: {found:?}") };
            assert_eq!(one["severity"], severity, "{file} {expand}: {one}");
            let words = if severity == 3 { "this copybook cannot be read alone: " } else { "Incomplete parse." };
            assert!(one["message"].as_str().unwrap().starts_with(words), "{file} {expand}: {one}");
        }
        editor.stop();
    }
}

/// STR-338 (HRLHLHCOMP02): text of a data entry which is not understood is an error in the editor, for one in a copybook at the COPY with a link to its line; behind
/// a COPY which was not read it is a warning.
#[test]
fn a_mistake_in_a_data_entry_is_told_hrlhlhcomp02() {
    let toml = "[project]\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n\n[copybooks]\npaths = [\"copy\"]\n";
    let program = |entries: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{entries}PROCEDURE DIVISION.\nGOBACK.\n");
    let valu = "01 N PIC X(4) VALU \"A\".\n";
    let (copied, own, behind) = (program("01 N\nCOPY PART.\n"), program(valu), program(&format!("COPY NOTHERE.\n{valu}")));
    let folder = Folder::new("mistake-entry", &[("cobaltite.toml", toml), ("copy/PART.cpy", "PIC X(20) VALU \"A\".\n"), ("src/C.cbl", &copied), ("src/O.cbl", &own), ("src/B.cbl", &behind)]);
    let editor = Editor::new(Some(&folder), json!({}));
    for (file, text, severity, start) in [("src/C.cbl", &copied, 1, "5:0"), ("src/O.cbl", &own, 1, "4:19"), ("src/B.cbl", &behind, 2, "5:19")] {
        let uri = folder.uri(file);
        editor.open(&uri, text);
        let (_, found) = editor.diagnostics(&uri);
        let told: Vec<&Value> = found.iter().filter(|d| d["message"].as_str().unwrap().contains("not understood: \"A\"")).collect();
        let [one] = told[..] else { panic!("{file}: {found:?}") };
        assert!(one["severity"] == severity && show(&one["range"]).starts_with(&format!("{start}-")), "{file}: {one}");
        if file == "src/C.cbl" {
            assert!(one["message"].as_str().unwrap().contains("PART.cpy, line 1: "), "{one}");
            let related = &one["relatedInformation"][0]["location"];
            assert!(same_file(related["uri"].as_str().unwrap(), &folder.0.join("copy/PART.cpy")) && related["range"]["start"]["line"] == 0, "{one}");
        }
    }
    editor.stop();
}

/// STR-370 (HRLHLHCOMP0N): the editor parses a changed source again with what it kept: the message is uncertain only as long as the condition before the
/// entry has no value.
#[test]
fn a_condition_which_gets_its_value_in_the_editor_hrlhlhcomp0n() {
    let toml = "[project]\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n";
    let program = |constant: &str| format!("{constant}\n$IF A = 1\n*> ONE\n$END\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC X(4) VALU \"A\".\nPROCEDURE DIVISION.\nGOBACK.\n");
    let (without, with) = (program("*> NONE"), program("$SET CONSTANT A(1)"));
    let folder = Folder::new("condition-kept", &[("cobaltite.toml", toml), ("src/P.cbl", &without)]);
    let editor = Editor::new(Some(&folder), json!({}));
    let uri = folder.uri("src/P.cbl");
    editor.open(&uri, &without);
    for (version, text, severity) in [(1, &without, 2), (2, &with, 1), (3, &without, 2)] {
        if version > 1 {
            editor.change(&uri, version, text);
        }
        let (_, found) = editor.diagnostics(&uri);
        let told: Vec<&Value> = found.iter().filter(|d| d["message"].as_str().unwrap().contains("not understood: \"A\"")).map(|d| &d["severity"]).collect();
        assert_eq!(told, [&json!(severity)], "{version}: {found:?}");
    }
    editor.stop();
}

/// STR-401 (HRCDRHCDIR94): $SET PROGID-COMMENT makes the header behind the program name a comment, and without it it is a header again.
/// STR-409 (HRLHLHPDFX01): text behind a comment-entry is an error at its first word.
#[test]
fn a_header_and_text_in_the_comments_of_the_identification_division_hrcdrhcdir94_hrlhlhpdfx01() {
    let toml = "[project]\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n";
    // Behind another program, whose unit the change is in, so that that of A could be taken over.
    let program = |first: &str| format!("{first}\n       PROGRAM-ID. X.\n       END PROGRAM X.\n       PROGRAM-ID. A. PROCEDURE DIVISION.\n           DISPLAY \"RAN\".\n           STOP RUN.\n");
    let (without, with) = (program("      * NONE"), program("      $SET PROGID-COMMENT"));
    let text = "      * NONE\n       PROGRAM-ID. A.\n       AUTHOR. ME.\n       THIS IS A COMMENT.\n       PROCEDURE DIVISION.\n           STOP RUN.\n".to_string();
    let folder = Folder::new("header-kept", &[("cobaltite.toml", toml), ("src/A.cbl", &without)]);
    let editor = Editor::new(Some(&folder), json!({}));
    let uri = folder.uri("src/A.cbl");
    editor.open(&uri, &without);
    let lost = "A has no PROCEDURE DIVISION, so it does nothing: this one is in the comment behind the program name, which PROGID-COMMENT asks for";
    let refused = "this line begins in area A, so it ends the comment-entry of AUTHOR, and it is no header";
    for (version, source, told) in [(1, &without, None), (2, &with, Some((lost, 2, 3, 22))), (3, &without, None), (4, &text, Some((refused, 1, 3, 7))), (5, &with, Some((lost, 2, 3, 22)))] {
        if version > 1 {
            editor.change(&uri, version, source);
        }
        let (_, found) = editor.diagnostics(&uri);
        match told {
            None => assert!(found.is_empty(), "{version}: {found:?}"),
            Some((words, severity, line, character)) => {
                let [one] = &found[..] else { panic!("{version}: {found:?}") };
                assert!(one["message"].as_str().unwrap().contains(words), "{version}: {one}");
                assert_eq!((&one["severity"], &one["range"]["start"]), (&json!(severity), &json!({ "line": line, "character": character })), "{version}: {one}");
            }
        }
    }
    editor.stop();
}

/// MIF-086 (HRLHLHCOMP0N): the editor tells a condition on the platform as `check` does: alone, though the other branch has a mistake, and with what was read; also
/// when the source is changed and parsed again with what was kept, where the text as on UNIX does not parse.
#[test]
fn a_condition_on_the_platform_in_the_editor_hrlhlhcomp0n() {
    let toml = "[project]\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n";
    let program = |on_unix: &str, on_windows: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n>>IF __unix DEFINED\n{on_unix}\n>>ELSE\n{on_windows}\n>>END-IF\nGOBACK.\n");
    let (unix, windows) = (program("DISPLAY \"U\".", "DISPLAY NOPE."), program("THIS IS NOT COBOL.", "DISPLAY \"W\"."));
    let folder = Folder::new("condition-platform", &[("cobaltite.toml", toml), ("src/P.cbl", &unix)]);
    let editor = Editor::new(Some(&folder), json!({}));
    let uri = folder.uri("src/P.cbl");
    editor.open(&uri, &unix);
    for (version, text, note) in [(1, &unix, "; read as on UNIX: the branch for Windows was not checked"), (2, &windows, "; read as on Windows: the branch for UNIX was not checked"), (3, &unix, "; read as on UNIX: the branch for Windows was not checked")] {
        if version > 1 {
            editor.change(&uri, version, text);
        }
        let (_, found) = editor.diagnostics(&uri);
        assert!(found.len() == 1 && found[0]["message"].as_str().unwrap().ends_with(note) && found[0]["range"]["start"]["line"] == 3, "{version}: {found:?}");
    }
    editor.stop();
}

/// STR-244 (HRLHLHPDF101): text before a program is an error at its place, a source without a program has a warning, and a copybook
/// nothing.
#[test]
fn what_is_no_program_is_told() {
    let toml = "[project]\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n";
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nGOBACK.\n";
    let lost = format!("*> A NOTE\nENVIRONMENT DIVISION.\n{program}");
    let folder = Folder::new("no-program", &[("cobaltite.toml", toml), ("src/L.cbl", &lost), ("src/N.cbl", "*> A NOTE\n"), ("src/R.cpy", "01 R PIC X.\n")]);
    let editor = Editor::new(Some(&folder), json!({}));
    for (file, text, told) in [("src/L.cbl", &*lost, Some((1, 1, "the text before PROGRAM-ID M is a program of its own"))), ("src/N.cbl", "*> A NOTE\n", Some((2, 0, "there is no program; if this is a copybook"))), ("src/R.cpy", "01 R PIC X.\n", None), ("src/B.cbl", "hello world this is no cobol\n", Some((1, 0, "Incomplete parse")))] {
        let uri = folder.uri(file);
        editor.open(&uri, text);
        let (_, found) = editor.diagnostics(&uri);
        match told {
            Some((severity, line, words)) => {
                let one = found.iter().find(|d| d["message"].as_str().unwrap().starts_with(words)).unwrap_or_else(|| panic!("{file}: {found:?}"));
                assert_eq!((&one["severity"], &one["range"]["start"]["line"]), (&json!(severity), &json!(line)), "{file}");
                assert!(words == "there is no program; if this is a copybook" || !found.iter().any(|d| d["message"].as_str().unwrap().starts_with("there is no program")), "{file}: {found:?}");
            }
            None => assert!(found.is_empty(), "{file}: {found:?}"),
        }
    }
    editor.stop();
}

/// STR-284 (GUID-0499C071 of the Pro*COBOL Programmer's Guide 26; HRLHLHCOMP02): a program whose block or entry is partly in a copybook has the message of `check` at
/// its place, and no error of syntax; the copybook has one information.
#[test]
fn copybooks_and_refusals_of_sql_programs_guid_0499c071() {
    let head = |name: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nEXEC SQL INCLUDE SQLCA END-EXEC.\n");
    let total = format!("{}01 AMOUNT PIC X(5).\nPROCEDURE DIVISION.\nEXEC SQL SELECT A INTO :AMOUNT FROM\nCOPY TAB.\nEND-EXEC.\nDISPLAY AMOUNT.\nGOBACK.\n", head("TOTAL"));
    let cust = format!("{}01 CUSTNAME\nCOPY NAMEPIC.\nPROCEDURE DIVISION.\nEXEC SQL SELECT C INTO :CUSTNAME FROM PLACES END-EXEC\nDISPLAY CUSTNAME\nGOBACK.\n", head("CUST"));
    let toml = "[project]\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\nsql = \"oracle\"\n";
    // The words, and the line at which `check` tells them: for a block it has only the file, so the message is at its beginning.
    for (program, source, copybook, part, words, line) in [
        ("src/TOTAL.cbl", &total, "src/TAB.cpy", "ORDERS WHERE A = 1\n", "TOTAL.cbl: line 8, which is partly in the COPY at ", 1),
        ("src/CUST.cbl", &cust, "src/NAMEPIC.cpy", "PIC X(20).\n", "CUSTNAME, whose entry is partly in the COPY at ", 9),
    ] {
        let folder = Folder::new(&format!("sql-parts-{}", copybook.len()), &[("cobaltite.toml", toml), (program, source), (copybook, part)]);
        let editor = Editor::new(Some(&folder), json!({}));
        let uri = folder.uri(copybook);
        editor.open(&uri, part);
        let (_, found) = editor.diagnostics(&uri);
        let [one] = &found[..] else { panic!("{copybook}: {found:?}") };
        assert!(one["severity"] == 3 && one["message"].as_str().unwrap().starts_with("this copybook cannot be read alone: "), "{copybook}: {one}");
        let uri = folder.uri(program);
        editor.open(&uri, source);
        let (_, found) = editor.diagnostics(&uri);
        let of_copy: Vec<&Value> = found.iter().filter(|d| d["message"].as_str().unwrap().contains(words)).collect();
        let [one] = of_copy[..] else { panic!("{program}: {found:?}") };
        assert_eq!(one["range"]["start"]["line"], line - 1, "{program}: {one}");
        assert!(found.iter().all(|d| !["Incomplete parse", "Could not parse"].iter().any(|w| d["message"].as_str().unwrap().contains(w))), "{program}: {found:?}");
        editor.stop();
    }
}
