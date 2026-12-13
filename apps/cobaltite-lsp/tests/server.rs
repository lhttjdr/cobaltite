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
        let (connection, other) = Connection::memory();
        let server = std::thread::spawn(move || cobaltite_lsp::run(other).unwrap());
        let mut e = Editor { connection, server, id: 0 };
        let folders = folder.map(|f| json!([{ "uri": f.uri(""), "name": "test" }]));
        let params = json!({ "processId": null, "rootUri": null, "capabilities": capabilities, "workspaceFolders": folders });
        let result = e.ask("initialize", params).response_result.unwrap();
        assert_eq!(result["capabilities"]["definitionProvider"], true);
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
    e.connection.sender.send(Response::new_ok(r.id, Value::Null).into()).unwrap();
    assert!(e.ask("textDocument/hover", json!({})).response_result.is_err());
    assert!(e.ask("textDocument/definition", json!({})).response_result.is_err());
    e.tell("textDocument/didOpen", json!({ "wrong": 1 }));
    e.stop();
}
