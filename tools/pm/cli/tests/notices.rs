//! `pm notices`, and the notices in `pm brief`, `pm dispatch`, `pm show` and `pm submit --try` (DESIGN.md, 18.5, 18.6, 8.1).

use pm_server::{Paths, Service, routes, server};
use std::io::Write;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Stdio};

struct World {
    folder: tempfile::TempDir,
    address: String,
}

fn git(at: &Path, words: &[&str]) {
    let done = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(words)
        .env("GIT_COMMITTER_DATE", "2026-12-30T12:00:00Z")
        .output()
        .unwrap();
    assert!(done.status.success(), "{words:?}: {done:?}");
}

fn serve(socket: TcpListener, service: Service) {
    std::thread::spawn(move || {
        let app = move || actix_web::App::new().configure(routes(service.clone()));
        let running = actix_web::HttpServer::new(app)
            .workers(1)
            .disable_signals()
            .listen(socket)
            .unwrap()
            .run();
        actix_web::rt::System::new().block_on(running)
    });
}

impl World {
    fn new() -> World {
        let folder = tempfile::tempdir().unwrap();
        let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let repository = folder.path().join("repository");
        for sub in ["templates", "checks", "."] {
            let to = repository.join("tools/pm").join(sub);
            std::fs::create_dir_all(&to).unwrap();
            for file in std::fs::read_dir(own.join(sub)).unwrap().flatten() {
                if file.path().is_file() {
                    std::fs::copy(file.path(), to.join(file.file_name())).unwrap();
                }
            }
        }
        let people = include_str!("../../core/tests/support/people.toml");
        std::fs::write(repository.join("tools/pm/people.toml"), people).unwrap();
        std::fs::create_dir_all(repository.join(".claude/ledger/selfcheck")).unwrap();
        std::fs::create_dir_all(repository.join(".claude/ledger/it")).unwrap();
        git(folder.path(), &["init", "-q", "-b", "main", "repository"]);
        git(&repository, &["add", "."]);
        git(&repository, &["commit", "-qm", "The first commit"]);
        let service = Service::start(Paths {
            database: folder.path().join("pm.db"),
            repository,
            transcripts: folder.path().join("projects"),
            spool: folder.path().join("spool"),
            revision: "main".into(),
            pool: folder.path().join("pool"),
        })
        .unwrap();
        service.load(&server()).unwrap();
        service.copies_go_away();
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = socket.local_addr().unwrap().to_string();
        serve(socket, service);
        World { folder, address }
    }

    fn command(&self, words: &[String]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pm"));
        command
            .args(["--server", &self.address])
            .args(words)
            .current_dir(self.folder.path())
            .env("HOME", self.folder.path());
        command
    }

    fn pm(&self, words: &[String], input: &str) -> (i32, String, String) {
        let mut child = self
            .command(words)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        let done = child.wait_with_output().unwrap();
        (
            done.status.code().unwrap(),
            String::from_utf8(done.stdout).unwrap(),
            String::from_utf8(done.stderr).unwrap(),
        )
    }

    fn done(&self, line: &str) -> String {
        let words: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
        let (code, out, err) = self.pm(&words, "");
        assert_eq!(code, 0, "{line}: {out}{err}");
        out
    }

    fn done_args(&self, words: &[&str], input: &str) -> String {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        let (code, out, err) = self.pm(&words, input);
        assert_eq!(code, 0, "{words:?}: {out}{err}");
        out
    }

    fn run(&self, words: &[&str]) -> (i32, String, String) {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        self.pm(&words, "")
    }
}

fn token_of(output: &str) -> String {
    output
        .split_whitespace()
        .find(|w| w.len() == 30 && w.starts_with('R'))
        .unwrap_or_else(|| panic!("no token in {output}"))
        .to_owned()
}

/// Creates a tool issue with a claim; gives its id.
fn new_issue(world: &World, pm: &str, title: &str, claim: &str) -> String {
    let out = world.done(&format!("-t {pm} new {title} --template tool --brief Do"));
    let id = out.split_whitespace().next().unwrap().to_owned();
    world.done(&format!("-t {pm} set {id} estimate_h=4 claims={claim}"));
    id
}

/// Passes the design of the issue; gives the token of the code author, started.
fn code_author(world: &World, pm: &str, issue: &str) -> String {
    let design = format!("{issue}-1");
    let a = token_of(&world.done(&format!(
        "-t {pm} dispatch {design} --role internal-designer"
    )));
    world.done(&format!("-t {a} start"));
    world.done(&format!("-t {a} submit \"design\""));
    let r = token_of(&world.done(&format!("-t {pm} dispatch {design}")));
    world.done(&format!("-t {r} pass \"ok\""));
    let code = format!("{issue}-2");
    let a = token_of(&world.done(&format!(
        "-t {pm} dispatch {code} --role runtime-engineer"
    )));
    world.done(&format!("-t {a} start"));
    a
}

#[test]
fn empty_messages_of_notices() {
    let world = World::new();
    for (args, want) in [
        (vec!["notices"], "No surface notices yet."),
        (vec!["notices", "nope"], "No surface notice matches nope."),
        (vec!["notices", "a", "b"], "No surface notice matches a b."),
        (
            vec!["notices", "--state", "pending"],
            "No surface notice matches.",
        ),
        (vec!["notices", "--task", "T0001-2"], "No surface notice matches."),
    ] {
        let (code, out, err) = world.run(&args);
        assert_eq!((code, out.trim()), (0, want), "{args:?}: {err}");
    }
}

#[test]
fn notices_lines_show_brief_dispatch_and_paging() {
    let world = World::new();
    let pm = token_of(&world.done("hello pm"));
    let issue = new_issue(&world, &pm, "First", "tools/pm/**");
    let author = code_author(&world, &pm, &issue);
    // Without a block, --try names the missing line and the submit is refused.
    let (code, out, err) = world.run(&[
        "-t", &author, "submit", "--try", "x",
    ]);
    assert_eq!(code, 1);
    assert_eq!(out, format!("{issue}-2 would not be handed over:\n  The Result has no Public surface block: write \"Public surface: none\", or one \"- \" line for each changed surface.\n"));
    assert!(err.is_empty());
    // Write the block and hand over.
    let text = "Done.\nPublic surface:\n- files: tools/pm/core/a.rs | codes: UCA040 | fronts: run, java | dialects: MF, IBM\n- files: tools/pm/server/b.rs | fronts: none | dialects: none\n";
    world.done_args(&["-t", &author, "result", text], "");
    let out = world.done(&format!(
        "-t {author} submit \"x\" --commit 1a2b3c4d5e"
    ));
    assert!(out.contains("submitted (round 1)"), "{out}");
    // Pending notices, newest by number first, two lines each.
    let (code, out, _) = world.run(&["notices", "--state", "pending"]);
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 4, "{out}");
    assert!(lines[0].starts_with(&format!("#2 {issue}-2 pending tools/pm/server/b.rs · none · none · 1a2b3c4d5e · runtime-a · ")), "{}", lines[0]);
    assert_eq!(lines[1], "  files: tools/pm/server/b.rs");
    assert!(lines[2].starts_with(&format!("#1 {issue}-2 pending tools/pm/core/a.rs · run, java · MF, IBM · 1a2b3c4d5e · runtime-a · ")), "{}", lines[2]);
    assert_eq!(
        lines[3],
        "  files: tools/pm/core/a.rs · codes: UCA040"
    );
    // Paging line echoes the options, --after last.
    let (code, out, _) = world.run(&["notices", "--state", "pending", "--limit", "1"]);
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3, "{out}");
    assert!(lines[0].starts_with("#2 "), "{}", lines[0]);
    assert_eq!(lines[2], "… more: pm notices --state pending --limit 1 --after 2");
    let (_, out, _) = world.run(&["notices", "--state", "pending", "tools/pm/**", "--after", "2"]);
    assert!(out.starts_with("#1 "), "{out}");
    assert!(!out.contains("… more:"), "{out}");
    // show prints the block below the texts, hidden when there is none.
    let (_, out, _) = world.run(&["show", &issue]);
    assert!(out.contains("Public-surface notices: 2"), "{out}");
    assert!(out.contains(&format!("#1 {issue}-2 pending tools/pm/core/a.rs")), "{out}");
    let other = new_issue(&world, &pm, "Second", "tools/other/**");
    let (_, out, _) = world.run(&["show", &other]);
    assert!(!out.contains("Public-surface notices"), "{out}");
    // Pass the code task: both notices become accepted; the default lists them.
    let reviewer = token_of(&world.done(&format!("-t {pm} dispatch {issue}-2")));
    world.done(&format!("-t {reviewer} pass \"ok\""));
    let (_, out, _) = world.run(&["notices"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 4, "{out}");
    assert!(lines[0].contains(&format!("#2 {issue}-2 accepted tools/pm/server/b.rs")), "{}", lines[0]);
    // Dispatch of the second issue prints the matching accepted notice after the two lines today, and its brief carries it.
    world.done(&format!("-t {pm} waive {other} claim_overlap --why test"));
    world.done(&format!("-t {pm} set {other} claims=tools/pm/core/**"));
    let dispatched = world.done(&format!(
        "-t {pm} dispatch {other}-1 --role internal-designer"
    ));
    let lines: Vec<&str> = dispatched.lines().collect();
    assert!(lines[0].starts_with(&format!("{other}-1 → ")), "{dispatched}");
    assert!(lines[1].starts_with("first line for its agent: "), "{dispatched}");
    assert_eq!(
        lines[2],
        format!("Notices for {other}-1 (they changed what it claims; name them in its brief):")
    );
    assert!(lines[3].starts_with(&format!("  #1 {issue}-2 accepted tools/pm/core/a.rs · run, java · MF, IBM · 1a2b3c4d5e · runtime-a · ")), "{}", lines[3]);
    assert_eq!(lines[4], "    files: tools/pm/core/a.rs · codes: UCA040");
    let token = token_of(&dispatched);
    let brief = world.done(&format!("-t {token} brief"));
    let b: Vec<&str> = brief.lines().collect();
    assert!(b[0].starts_with("You are 设计师甲 (designer-a, internal-designer), run R"), "{}", b[0]);
    assert!(b[1].starts_with("Give this with every command:"));
    assert!(b[2].starts_with(&format!("{other}-1 design · author · round 1 · todo")));
    assert!(b[3].starts_with(&format!("{other} Second · doing · 4 h")), "{}", b[3]);
    assert_eq!(b[4], "## Public-surface notices (1)");
    assert!(b[5].starts_with(&format!("  #1 {issue}-2 accepted tools/pm/core/a.rs · run, java · MF, IBM · 1a2b3c4d5e · runtime-a · ")), "{}", b[5]);
    assert_eq!(b[6], "    files: tools/pm/core/a.rs · codes: UCA040");
    assert!(b[7].starts_with("## Brief (version 1)"), "{}", b[7]);
}
