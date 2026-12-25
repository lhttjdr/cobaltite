//! COBALTITE_ENCODING against the encoding which a `cobaltite.toml` gives a file (docs/using/input/README.md, "Copybooks in an
//! encoding of their own"). A test binary of its own: the variable is of the process, which other tests share.

use std::path::Path;
use std::time::Duration;

use lsp_server::{Connection, Message, Notification, Request};
use lsp_types::Url;
use serde_json::{json, Value};

/// A project in Shift_JIS, opened with COBALTITE_ENCODING set to EUC-JP: the file is read in Shift_JIS, which its
/// `cobaltite.toml` gives it, and the server tells the other encoding of the variable on the first line of the
/// document, as `cobaltite check` tells it on standard error (cobaltite_project::Project::environment_disagrees).
/// The same encoding by another label, `sjis`, is not told.
#[test]
fn cobaltite_encoding_against_the_project() {
    a_lone_file_with_an_unknown_cobaltite_encoding();
    let root = std::env::temp_dir().join(format!("cobaltite-lsp-environment-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[source]\nformat = \"fixed\"\nencoding = \"Shift_JIS\"\n").unwrap();
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    std::fs::write(root.join("P.cbl"), program).unwrap();
    let uri = Url::from_file_path(root.join("P.cbl")).unwrap().to_string();
    let told = |encoding: &str| -> Vec<(String, Value)> {
        std::env::set_var("COBALTITE_ENCODING", encoding);
        let found = diagnostics(&root, &uri, program);
        found.into_iter().filter(|d| d["message"].as_str().unwrap().contains("COBALTITE_ENCODING")).map(|d| (d["message"].as_str().unwrap().to_string(), d["range"].clone())).collect()
    };
    let found = told("EUC-JP");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].0.contains("is read in Shift_JIS, the encoding which") && found[0].0.contains("not in EUC-JP of COBALTITE_ENCODING"), "{found:?}");
    assert_eq!(found[0].1["start"]["line"], 0, "{found:?}");
    assert!(told("sjis").is_empty());
    // One which is no encoding is told once (T0308): with the cobaltite.toml in place of the disagreement, without
    // one by the settings of the file, which refuse it.
    let unknown = "Unknown encoding in COBALTITE_ENCODING: bogus";
    let found = told("bogus");
    assert_eq!(found.iter().filter(|(m, _)| m.contains(unknown)).count(), 1, "{found:?}");
    std::fs::remove_file(root.join("cobaltite.toml")).unwrap();
    let found = told("bogus");
    assert_eq!(found.iter().filter(|(m, _)| m.contains(unknown)).count(), 1, "{found:?}");
    std::env::remove_var("COBALTITE_ENCODING");
    let _ = std::fs::remove_dir_all(&root);
}

/// A file outside any folder of the server, with COBALTITE_ENCODING set to a label which is no encoding: its
/// settings refuse it, told once, never read as UTF-8 (T0308). In the same binary as the test above, which sets the
/// variable too, so both are one test.
fn a_lone_file_with_an_unknown_cobaltite_encoding() {
    let folder = std::env::temp_dir().join(format!("cobaltite-lsp-environment-folder-{}", std::process::id()));
    let alone = std::env::temp_dir().join(format!("cobaltite-lsp-environment-alone-{}", std::process::id()));
    for f in [&folder, &alone] {
        let _ = std::fs::remove_dir_all(f);
        std::fs::create_dir_all(f).unwrap();
    }
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    std::fs::write(alone.join("P.cbl"), program).unwrap();
    let uri = Url::from_file_path(alone.join("P.cbl")).unwrap().to_string();
    std::env::set_var("COBALTITE_ENCODING", "bogus");
    let found = diagnostics(&folder, &uri, program);
    std::env::remove_var("COBALTITE_ENCODING");
    let told = found.iter().filter(|d| d["message"].as_str().unwrap().contains("Unknown encoding in COBALTITE_ENCODING: bogus")).count();
    assert_eq!(told, 1, "{found:?}");
    for f in [&folder, &alone] {
        let _ = std::fs::remove_dir_all(f);
    }
}

/// The diagnostics which a server for the folder `root` publishes for the document `uri` with `text`.
fn diagnostics(root: &Path, uri: &str, text: &str) -> Vec<Value> {
    let (connection, other) = Connection::memory();
    let server = std::thread::spawn(move || cobaltite_lsp::run(other).unwrap());
    let folders = json!([{ "uri": Url::from_file_path(root).unwrap().to_string(), "name": "test" }]);
    let ask = |id: i32, method: &str, params: Value| {
        connection.sender.send(Request::new(id.into(), method.into(), params).into()).unwrap();
        loop {
            if let Message::Response(r) = receive(&connection) {
                assert_eq!(r.id, id.into());
                return;
            }
        }
    };
    let tell = |method: &str, params: Value| connection.sender.send(Notification::new(method.into(), params).into()).unwrap();
    ask(1, "initialize", json!({ "processId": null, "rootUri": null, "capabilities": {}, "workspaceFolders": folders }));
    tell("initialized", json!({}));
    let document = json!({ "uri": uri, "languageId": "cobol", "version": 1, "text": text });
    tell("textDocument/didOpen", json!({ "textDocument": document }));
    let found = loop {
        if let Message::Notification(n) = receive(&connection) {
            if n.method == "textDocument/publishDiagnostics" && n.params["uri"] == uri {
                break n.params["diagnostics"].as_array().unwrap().clone();
            }
        }
    };
    ask(2, "shutdown", Value::Null);
    tell("exit", Value::Null);
    server.join().unwrap();
    found
}

fn receive(connection: &Connection) -> Message {
    connection.receiver.recv_timeout(Duration::from_secs(60)).expect("a message from the server")
}
