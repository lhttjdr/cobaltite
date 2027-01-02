//! `pm notices`, and the notices in `pm brief`, `pm dispatch`, `pm show` and `pm submit --try` (DESIGN.md, 18.5, 18.6, 8.1).

use pm_server::{Paths, Service, routes, server};
use std::io::Write;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Stdio};

#[path = "../../core/tests/support/zone.rs"]
mod zone;

struct World {
    folder: tempfile::TempDir,
    address: String,
}

const QUICK: &str = r#"
name = "quick"
label = "q"
finish = "push"
change_files = ["code"]

[[task]]
key = "code"
label = "实装"
author = ["runtime-engineer"]
progress = 75
written = true
"#;

fn git(at: &Path, words: &[&str]) {
    let done = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(words)
        .env("GIT_COMMITTER_DATE", "2026-12-30T12:00:00Z")
        .env("GIT_AUTHOR_DATE", "2026-12-30T12:00:00Z")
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

/// Copies the repository's `.claude/agents` beside the files of `tools/pm`, as `main` has both (DESIGN.md, 2.7).
fn copy_agents(own: &Path, repository: &Path) {
    let source = own.join("../../.claude/agents");
    let to = repository.join(".claude/agents");
    std::fs::create_dir_all(&to).unwrap();
    for file in std::fs::read_dir(source).unwrap().flatten().filter(|f| f.path().is_file()) {
        std::fs::copy(file.path(), to.join(file.file_name())).unwrap();
    }
}

impl World {
    fn new() -> World {
        zone::pin_zone();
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
        copy_agents(&own, &repository);
        let people = include_str!("../../core/tests/support/people.toml");
        std::fs::write(repository.join("tools/pm/people.toml"), people).unwrap();
        // A one-task written template: an issue through in a few commands, used for an empty delivery.
        std::fs::write(repository.join("tools/pm/templates/quick.toml"), QUICK).unwrap();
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
            chat: folder.path().join("chat"),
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
        zone::fix_env(&mut command);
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

/// A valid brief in the six fixed sections (DESIGN.md, 5.1): one content line each.
fn six_sections() -> String {
    "### 背景\nwhy\n### 作业内容\nwork\n### 参考资料·输入\nrefs\n### 完成·交付条件\ndone\n### 成果物·输出\nout\n### 边界\nedge\n".into()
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
    let brief = six_sections();
    let out = world.done_args(&["-t", pm, "new", title, "--template", "tool", "--brief", &brief], "");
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
    let a = token_of(&world.done(&format!("-t {pm} dispatch {code} --role runtime-engineer")));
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
        (
            vec!["notices", "--task", "T0001-2"],
            "No surface notice matches.",
        ),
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
    let (code, out, err) = world.run(&["-t", &author, "submit", "--try", "x"]);
    assert_eq!(code, 1);
    assert_eq!(
        out,
        format!(
            "{issue}-2 would not be handed over:\n  The Result has no Public surface block: write \"Public surface: none\", or one \"- \" line for each changed surface.\n"
        )
    );
    assert!(err.is_empty());
    // Write the block and hand over.
    let text = "Done.\nPublic surface:\n- files: tools/pm/core/a.rs | codes: UCA040 | fronts: run, java | dialects: MF, IBM\n- files: tools/pm/server/b.rs | fronts: none | dialects: none\n";
    world.done_args(&["-t", &author, "result", text], "");
    let out = world.done(&format!("-t {author} submit \"x\" --commit 1a2b3c4d5e"));
    assert!(out.contains("submitted (round 1)"), "{out}");
    // Pending notices, newest by number first, two lines each.
    let (code, out, _) = world.run(&["notices", "--state", "pending"]);
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 4, "{out}");
    assert!(
        lines[0].starts_with(&format!(
            "#2 {issue}-2 pending tools/pm/server/b.rs · none · none · 1a2b3c4d5e · runtime-a · "
        )),
        "{}",
        lines[0]
    );
    assert_eq!(lines[1], "  files: tools/pm/server/b.rs");
    assert!(lines[2].starts_with(&format!("#1 {issue}-2 pending tools/pm/core/a.rs · run, java · MF, IBM · 1a2b3c4d5e · runtime-a · ")), "{}", lines[2]);
    assert_eq!(lines[3], "  files: tools/pm/core/a.rs · codes: UCA040");
    // Paging line echoes the options, --after last.
    let (code, out, _) = world.run(&["notices", "--state", "pending", "--limit", "1"]);
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3, "{out}");
    assert!(lines[0].starts_with("#2 "), "{}", lines[0]);
    assert_eq!(
        lines[2],
        "… more: pm notices --state pending --limit 1 --after 2"
    );
    let (_, out, _) = world.run(&[
        "notices",
        "--state",
        "pending",
        "tools/pm/**",
        "--after",
        "2",
    ]);
    assert!(out.starts_with("#1 "), "{out}");
    assert!(!out.contains("… more:"), "{out}");
    // show prints the block below the texts, hidden when there is none.
    let (_, out, _) = world.run(&["show", &issue]);
    assert!(out.contains("Public-surface notices: 2"), "{out}");
    assert!(
        out.contains(&format!("#1 {issue}-2 pending tools/pm/core/a.rs")),
        "{out}"
    );
    let other = new_issue(&world, &pm, "Second", "tools/other/**");
    let (_, out, _) = world.run(&["show", &other]);
    assert!(!out.contains("Public-surface notices"), "{out}");
    // Pass the code task: both notices become accepted; the default lists them.
    let reviewer = token_of(&world.done(&format!("-t {pm} dispatch {issue}-2")));
    world.done(&format!("-t {reviewer} pass \"ok\""));
    let (_, out, _) = world.run(&["notices"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 4, "{out}");
    assert!(
        lines[0].contains(&format!("#2 {issue}-2 accepted tools/pm/server/b.rs")),
        "{}",
        lines[0]
    );
    // Dispatch of the second issue prints the matching accepted notice after the two lines today, and its brief carries it.
    world.done(&format!("-t {pm} waive {other} claim_overlap --why test"));
    world.done(&format!("-t {pm} set {other} claims=tools/pm/core/**"));
    let dispatched = world.done(&format!(
        "-t {pm} dispatch {other}-1 --role internal-designer"
    ));
    let lines: Vec<&str> = dispatched.lines().collect();
    assert!(
        lines[0].starts_with(&format!("{other}-1 → ")),
        "{dispatched}"
    );
    assert!(
        lines[1].starts_with("first line for its agent: "),
        "{dispatched}"
    );
    assert_eq!(
        lines[2],
        format!("Notices for {other}-1 (they changed what it claims; name them in its brief):")
    );
    assert!(lines[3].starts_with(&format!("  #1 {issue}-2 accepted tools/pm/core/a.rs · run, java · MF, IBM · 1a2b3c4d5e · runtime-a · ")), "{}", lines[3]);
    assert_eq!(lines[4], "    files: tools/pm/core/a.rs · codes: UCA040");
    let token = token_of(&dispatched);
    let brief = world.done(&format!("-t {token} brief"));
    let b: Vec<&str> = brief.lines().collect();
    assert!(
        b[0].starts_with("You are ") && b[0].contains("internal-designer), run R"),
        "{}",
        b[0]
    );
    assert!(b[1].starts_with("Give this with every command:"));
    assert!(b[2].starts_with(&format!("{other}-1 design · author · round 1 · todo")));
    assert!(
        b[3].starts_with(&format!("{other} Second · doing · 4 h")),
        "{}",
        b[3]
    );
    assert_eq!(b[4], "## Public-surface notices (1)");
    assert!(b[5].starts_with(&format!("  #1 {issue}-2 accepted tools/pm/core/a.rs · run, java · MF, IBM · 1a2b3c4d5e · runtime-a · ")), "{}", b[5]);
    assert_eq!(b[6], "    files: tools/pm/core/a.rs · codes: UCA040");
    assert!(b[7].starts_with("## Brief (version 1)"), "{}", b[7]);
}

/// Takes an issue in work through `merge-queue` and `next`, so that a delivery can carry it.
fn carried(world: &World, pm: &str, issue: &str) -> String {
    world.done(&format!("-t {pm} state {issue} merge-queue"));
    world.done(&format!("-t {pm} joined {issue} 1a2b3c4d5e"));
    let opened = world.done(&format!("-t {pm} delivery open"));
    opened
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().next())
        .unwrap()
        .to_owned()
}

#[test]
fn show_delivery_block() {
    let world = World::new();
    let pm = token_of(&world.done("hello pm"));
    // A delivery whose only issue makes no notice prints no block (SN-161).
    let brief = six_sections();
    let quick = world
        .done_args(&["-t", &pm, "new", "Quick", "--template", "quick", "--brief", &brief], "")
        .split_whitespace()
        .next()
        .unwrap()
        .to_owned();
    world.done(&format!("-t {pm} set {quick} estimate_h=4 claims=quick/**"));
    let a = token_of(&world.done(&format!(
        "-t {pm} dispatch {quick}-1 --role runtime-engineer"
    )));
    world.done(&format!("-t {a} start"));
    world.done_args(&["-t", &a, "result", "Public surface: none\n"], "");
    world.done(&format!("-t {a} submit \"x\" --commit 1a2b3c4d5e"));
    let empty = carried(&world, &pm, &quick);
    let (_, out, _) = world.run(&["show", &empty]);
    assert!(!out.contains("Public-surface notices"), "{out}");
    // An issue with an accepted notice: `pm show B###` reads /api/deliveries/{id} and prints the block.
    let issue = new_issue(&world, &pm, "Noticed", "tools/pm/**");
    let author = code_author(&world, &pm, &issue);
    world.done_args(
        &[
            "-t",
            &author,
            "result",
            "Public surface:\n- files: tools/pm/core/a.rs | fronts: run | dialects: MF\n",
        ],
        "",
    );
    world.done(&format!("-t {author} submit \"x\" --commit 1a2b3c4d5e"));
    let reviewer = token_of(&world.done(&format!("-t {pm} dispatch {issue}-2")));
    world.done(&format!("-t {reviewer} pass \"ok\""));
    let t = token_of(&world.done(&format!(
        "-t {pm} dispatch {issue}-3 --role runtime-engineer"
    )));
    world.done(&format!("-t {t} start"));
    world.done(&format!("-t {t} submit \"x\" --commit 1a2b3c4d5e"));
    let t_reviewer = token_of(&world.done(&format!("-t {pm} dispatch {issue}-3")));
    world.done(&format!("-t {t_reviewer} pass \"ok\""));
    let delivery = carried(&world, &pm, &issue);
    let (code, out, err) = world.run(&["show", &delivery]);
    assert_eq!(code, 0, "{out}{err}");
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "Public-surface notices: 1")
        .unwrap_or_else(|| panic!("no block in {out}"));
    assert!(
        lines[at + 1].starts_with(&format!(
            "#1 {issue}-2 accepted tools/pm/core/a.rs · run · MF · 1a2b3c4d5e · "
        )),
        "{}",
        lines[at + 1]
    );
    assert_eq!(lines[at + 2], "  files: tools/pm/core/a.rs");
}

#[test]
fn brief_no_task() {
    let world = World::new();
    let pm = token_of(&world.done("hello pm"));
    let out = world.done(&format!("-t {pm} brief"));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3, "{out}");
    assert_eq!(lines[2], "You have no task now.");
    assert!(!out.contains("Public-surface notices"), "{out}");
}

#[test]
fn empty_messages_and_fields() {
    let world = World::new();
    for (args, want) in [
        (vec!["notices"], "No surface notices yet."),
        (vec!["notices", "nope"], "No surface notice matches nope."),
        (vec!["notices", "a", "b"], "No surface notice matches a b."),
        (
            vec!["notices", "--state", "pending"],
            "No surface notice matches.",
        ),
        (
            vec!["notices", "--task", "T0001-2"],
            "No surface notice matches.",
        ),
    ] {
        let (code, out, err) = world.run(&args);
        assert_eq!((code, out.trim()), (0, want), "{args:?}: {err}");
    }
    // `fronts: all` expands to the seven fronts and `dialects: all` prints all (SN-163).
    let pm = token_of(&world.done("hello pm"));
    let issue = new_issue(&world, &pm, "All", "tools/pm/**");
    let author = code_author(&world, &pm, &issue);
    world.done_args(
        &[
            "-t",
            &author,
            "result",
            "Public surface:\n- files: tools/pm/core/a.rs | fronts: all | dialects: all\n",
        ],
        "",
    );
    world.done(&format!("-t {author} submit \"x\" --commit 1a2b3c4d5e"));
    let reviewer = token_of(&world.done(&format!("-t {pm} dispatch {issue}-2")));
    world.done(&format!("-t {reviewer} pass \"ok\""));
    let (code, out, err) = world.run(&["notices"]);
    assert_eq!(code, 0, "{out}{err}");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert!(
        lines[0].starts_with(&format!(
            "#1 {issue}-2 accepted tools/pm/core/a.rs · run, compiled, java, check, lint, graph, format · all · 1a2b3c4d5e · runtime-a · "
        )),
        "{}",
        lines[0]
    );
    assert_eq!(lines[1], "  files: tools/pm/core/a.rs");
}

#[test]
fn dispatch_lines() {
    let world = World::new();
    let pm = token_of(&world.done("hello pm"));
    // 20 + 2 accepted notices from two quick issues, both matching tools/pm/**.
    for (title, count) in [("Many", 20usize), ("Few", 2)] {
        let brief = six_sections();
        let issue = world
            .done_args(&["-t", &pm, "new", title, "--template", "quick", "--brief", &brief], "")
            .split_whitespace()
            .next()
            .unwrap()
            .to_owned();
        world.done(&format!(
            "-t {pm} set {issue} estimate_h=4 claims=other/{}/**",
            title.to_lowercase()
        ));
        let a = token_of(&world.done(&format!(
            "-t {pm} dispatch {issue}-1 --role runtime-engineer"
        )));
        world.done(&format!("-t {a} start"));
        let items: String = (0..count)
            .map(|i| format!("- files: tools/pm/core/f{i}.rs | fronts: run | dialects: MF\n"))
            .collect();
        let text = format!("Public surface:\n{items}");
        world.done_args(&["-t", &a, "result", &text], "");
        world.done(&format!("-t {a} submit \"x\" --commit 1a2b3c4d5e"));
    }
    let brief = six_sections();
    let target = world
        .done_args(&["-t", &pm, "new", "Target", "--template", "tool", "--brief", &brief], "")
        .split_whitespace()
        .next()
        .unwrap()
        .to_owned();
    // zzz first, tools/pm second: the term is the first by ORDER BY pattern (SN-146).
    world.done(&format!(
        "-t {pm} set {target} estimate_h=4 claims=zzz/**,tools/pm/**"
    ));
    world.done(&format!("-t {pm} waive {target} claim_overlap --why test"));
    let dispatched = world.done(&format!(
        "-t {pm} dispatch {target}-1 --role internal-designer"
    ));
    let lines: Vec<&str> = dispatched.lines().collect();
    assert!(
        lines[0].starts_with(&format!("{target}-1 → ")),
        "{dispatched}"
    );
    assert!(
        lines[1].starts_with("first line for its agent: "),
        "{dispatched}"
    );
    assert_eq!(
        lines[2],
        format!("Notices for {target}-1 (they changed what it claims; name them in its brief):")
    );
    assert_eq!(lines.len(), 3 + 20 * 2 + 1, "{dispatched}");
    assert!(lines[3].starts_with("  #22 "), "{}", lines[3]);
    assert_eq!(lines.last().unwrap(), &"  … 2 more: pm notices tools/pm/**");
    let token = token_of(&dispatched);
    let brief = world.done(&format!("-t {token} brief"));
    assert!(brief.contains("## Public-surface notices (22)"), "{brief}");
    assert!(
        brief.contains("  … 2 more: pm notices tools/pm/**"),
        "{brief}"
    );
}

#[test]
fn notices_paging_keeps_after_in_place() {
    let world = World::new();
    let pm = token_of(&world.done("hello pm"));
    let issue = new_issue(&world, &pm, "Paging", "tools/pm/**");
    let author = code_author(&world, &pm, &issue);
    let text = "Public surface:\n- files: tools/pm/core/a.rs | fronts: run | dialects: MF\n- files: tools/pm/core/b.rs | fronts: run | dialects: MF\n";
    world.done_args(&["-t", &author, "result", text], "");
    world.done(&format!("-t {author} submit \"x\" --commit 1a2b3c4d5e"));
    // With an `--after` given, the paging line puts the new one in its place, before `--limit`.
    let (code, out, err) = world.run(&[
        "notices", "--state", "pending", "--after", "99", "--limit", "1",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines[0].starts_with("#2 "), "{}", lines[0]);
    assert_eq!(
        lines[2],
        "… more: pm notices --state pending --after 2 --limit 1"
    );
}
