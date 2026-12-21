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
/// source in UTF8, Visual COBOL 12.0, qEqyn_rdUHZxTI1S~ofKyA; evidence.md, utf8-source-columns): after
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
