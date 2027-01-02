//! The code screen's reading: places, tree, files by place, refs, diff, graph (DESIGN.md 7.9, 9.14).

mod support;

use pm_api::{Code, Refusal, Request};
use pm_core::Places;
use pm_core::leads::{Asked, GraphAsked, GraphTool, Leads};
use pm_core::search::Search;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use support::*;

const SIGN: &str = "▇▇▇";

struct World {
    test: Test,
    leads: Leads,
    root: PathBuf,
    /// Initial commit of main.
    a: String,
    /// Second commit of main: added, changed, deleted, renamed, binary and huge files.
    b: String,
    /// A merge commit of main with its first parent.
    merge: String,
    merge_parent: String,
    /// Tip of branch t0001 (the worktree koopa-rs-t0001).
    t0001: String,
    /// A detached commit with 501 changed files, z.cbl last.
    many: String,
    scripts: PathBuf,
    graphs: PathBuf,
}

fn git_env(at: &Path, words: &[&str], date: Option<&str>) -> String {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(words);
    if let Some(date) = date {
        command.env("GIT_AUTHOR_DATE", date).env("GIT_COMMITTER_DATE", date);
    }
    let done = command.output().unwrap();
    assert!(
        done.status.success(),
        "{words:?}: {}",
        String::from_utf8_lossy(&done.stderr)
    );
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

fn git(at: &Path, words: &[&str]) -> String {
    git_env(at, words, None)
}

fn write(at: &Path, content: impl AsRef<[u8]>) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, content).unwrap();
}

fn key() -> String {
    format!("AKIA{}", "Q".repeat(16))
}

fn script(world: &mut World, name: &str, body: &str) -> PathBuf {
    let file = world.scripts.join(name);
    std::fs::create_dir_all(&world.scripts).unwrap();
    std::fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    file
}

impl World {
    fn new() -> World {
        let mut test = Test::with_issue();
        test.add_issue(json!({ "title": "Other" })); // T0002
        test.done(
            "server",
            Request::LoadWords {
                text: "bunny hill\n".into(),
            },
        );
        test.done(
            "pm",
            set("T0001", json!({ "version": 2, "branch": "t0001", "worktree": "../koopa-rs-t0001" })),
        );
        test.done("pm", set("T0002", json!({ "version": 2, "branch": "t0002", "worktree": "" })));
        let root = test.folder.path().canonicalize().unwrap();
        let repository = root.join("koopa-rs");
        std::fs::create_dir_all(&repository).unwrap();
        git(&repository, &["init", "-q", "-b", "main"]);
        let date = |n: i64| format!("@{n} +0000");
        // Files of commit A.
        let old_lines: Vec<_> = (1..=5).map(|n| format!("old {n}")).collect();
        let mut files: Vec<(String, Vec<u8>)> = vec![
            ("src/a.cbl".into(), b"       DISPLAY 1\n".to_vec()),
            ("src/unchanged.txt".into(), b"unchanged\n".to_vec()),
            ("src/modified.txt".into(), b"before\n".to_vec()),
            ("src/changed.txt".into(), (old_lines.join("\n") + "\n").into_bytes()),
            ("src/delete.txt".into(), b"deleted later\n".to_vec()),
            ("src/rename.txt".into(), b"rename me\nsecond line of the rename\n".to_vec()),
            ("src/deleted-wt.txt".into(), b"gone in the worktree\n".to_vec()),
            ("src/wt-modified.txt".into(), b"before in the worktree\n".to_vec()),
            ("src/private.cbl".into(), format!("       MOVE 1 TO A *> the Bunny Hill\n{}\n", key()).into_bytes()),
            ("tools/pm/DESIGN.md".into(), b"# design\n".to_vec()),
            ("tools/pm/core/src/lib.rs".into(), b"pub fn x() {}\n".to_vec()),
            ("bin.dat".into(), b"a\0b".to_vec()),
            ("sjis.cbl".into(), b"\x93\xfa\x96\x7b\n".to_vec()),
            (".env".into(), b"SECRET=1\n".to_vec()),
            ("certs/key.pem".into(), b"key\n".to_vec()),
            ("tools/pm/private-words.txt".into(), b"bunny hill\n".to_vec()),
            (".gitignore".into(), b"target/\nnode_modules/\ndist/\n*.ign\nreference/*\n!reference/README.md\n".to_vec()),
        ];
        files.sort_by(|a, b| a.0.cmp(&b.0));
        for (path, content) in &files {
            write(&repository.join(path), content);
        }
        write(&repository.join(".claude/ledger/README.md"), "# ledger\n");
        git(&repository, &["add", "-A"]);
        git_env(&repository, &["commit", "-qm", "initial"], Some(&date(1000)));
        let a = git(&repository, &["rev-parse", "HEAD"]);

        // A commit on branch t0001, newer than main later: based on A.
        git(&repository, &["checkout", "-q", "-b", "t0001"]);
        write(&repository.join("src/t0001.cbl"), "       DISPLAY 2\n");
        git(&repository, &["add", "-A"]);
        git_env(&repository, &["commit", "-qm", "work of t0001"], Some(&date(1800)));
        let t0001 = git(&repository, &["rev-parse", "HEAD"]);
        git(&repository, &["checkout", "-q", "main"]);

        // Branch old and t0002 at A (old older name order), no commits after.
        git(&repository, &["branch", "old", &a]);
        git(&repository, &["branch", "t0002", &a]);

        // Feature branch merged into main.
        git(&repository, &["checkout", "-q", "-b", "feature", &a]);
        write(&repository.join("src/feature.txt"), "from the feature\n");
        git(&repository, &["add", "-A"]);
        git_env(&repository, &["commit", "-qm", "feature work"], Some(&date(1500)));
        git(&repository, &["checkout", "-q", "main"]);

        // Commit B: changed, added, deleted, renamed, binary, huge file, private word, .env.
        let new_lines: Vec<_> = (1..=5).map(|n| format!("new {n}")).collect();
        let huge: String = (0..50_000).map(|n| format!("line {n:06} of the huge file to make the difference longer than 512 KB\n")).collect();
        for (path, content) in [
            ("src/changed.txt", new_lines.join("\n") + "\n"),
            ("src/added.txt", "added in b\n".into()),
            ("src/rename.txt", "rename me, now renamed\nsecond line of the rename\n".into()),
            ("src/private.cbl", format!("       MOVE 2 TO A *> the Bunny Hill\n{}\n", key())),
            ("bin.dat", "a\0c".into()),
            ("src/huge.txt", huge),
            ("src/mention.env.txt", "the file .env is named here\n".into()),
            (".env", "SECRET=2\n".into()),
        ] {
            write(&repository.join(path), content);
        }
        std::fs::remove_file(repository.join("src/delete.txt")).unwrap();
        git(&repository, &["mv", "src/rename.txt", "src/renamed.txt"]);
        // A secret path renamed to a non-secret one stays hidden: the entry's `was` is secret (C35).
        git(&repository, &["mv", "certs/key.pem", "certs/moved.txt"]);
        git(&repository, &["add", "-A"]);
        git_env(&repository, &["commit", "-qm", "words of the Bunny Hill"], Some(&date(1600)));
        let b = git(&repository, &["rev-parse", "HEAD"]);

        // Merge feature into main (second parent), with a merge commit.
        git_env(
            &repository,
            &["merge", "--no-ff", "-m", "merge feature of the Bunny Hill", "feature"],
            Some(&date(1700)),
        );
        let merge = git(&repository, &["rev-parse", "HEAD"]);
        let merge_parent = b.clone();
        git(&repository, &["branch", "-d", "feature"]);

        // 501 non-secret changed files on a branch which is then deleted: a000.txt .. a499.txt and z.cbl;
        // .env changes too and must be left out before the 500 cap (C35).
        git(&repository, &["checkout", "-q", "-b", "many", &a]);
        for n in 0..500 {
            write(&repository.join(format!("many/a{n:03}.txt")), format!("{n}\n"));
        }
        write(&repository.join("many/z.cbl"), "       DISPLAY 501\n");
        write(&repository.join(".env"), "SECRET=many\n");
        git(&repository, &["add", "-A"]);
        git_env(&repository, &["commit", "-qm", "many files"], Some(&date(1900)));
        let many = git(&repository, &["rev-parse", "HEAD"]);
        git(&repository, &["checkout", "-q", "main"]);
        git(&repository, &["branch", "-D", "many"]);

        // Worktree on t0001 (already has src/t0001.cbl committed): keep one tracked unchanged, modify one,
        // add an untracked file, delete src/deleted-wt.txt, and a private file for masking.
        let worktree = root.join("koopa-rs-t0001");
        git(&repository, &["worktree", "add", "-q", worktree.to_str().unwrap(), "t0001"]);
        write(&worktree.join("src/wt-modified.txt"), "after in the worktree\n");
        write(&worktree.join("src/new-untracked.txt"), "only in the worktree\n");
        std::fs::remove_file(worktree.join("src/deleted-wt.txt")).unwrap();
        write(&worktree.join("src/private.cbl"), format!("       MOVE 3 TO A *> the Bunny Hill\n{}\n", key()));
        // A detached worktree and a worktree on branch t0002 for issue matching.
        let detached = root.join("koopa-rs-detached");
        git(&repository, &["worktree", "add", "-q", "--detach", detached.to_str().unwrap(), &a]);
        let t0002 = root.join("koopa-rs-t0002");
        git(&repository, &["worktree", "add", "-q", t0002.to_str().unwrap(), "t0002"]);

        // Untracked and ignored files of the main checkout, and a tracked file deleted on its disk.
        write(&repository.join("src/untracked.txt"), "untracked\n");
        write(&repository.join("target/ignored.txt"), "x");
        write(&repository.join("node_modules/x.js"), "x");
        write(&repository.join("dist/x.js"), "x");
        write(&repository.join("x.ign"), "x");
        write(&repository.join("reference/manual.pdf"), "the text of a vendor");
        std::os::unix::fs::symlink("/etc/hostname", repository.join("link.txt")).unwrap();
        std::fs::remove_file(repository.join("src/deleted-wt.txt")).unwrap();

        let places = Places {
            files: Default::default(),
            ledger: repository.join(".claude/ledger"),
            repository,
            programs: root.join("checks"),
        };
        let search = Search::open(&root.join("search.db"), &test.path, places.clone(), "main").unwrap();
        search.renew(true).unwrap();
        let leads = Leads::new(&places, "main", root.join("logs"), Arc::new(search));
        let scripts = root.join("scripts");
        let graphs = root.join("db/graphs");
        World {
            test,
            leads,
            root,
            a,
            b,
            merge,
            merge_parent,
            t0001,
            many,
            scripts,
            graphs,
        }
    }

    fn main(&self) -> PathBuf {
        self.root.join("koopa-rs")
    }

    fn reader(&self) -> pm_core::Reader {
        self.test.store.reader().unwrap()
    }

    fn places(&self) -> Value {
        self.leads.code_places(&self.reader()).unwrap()
    }

    fn tree(&self, place: &str, dir: Option<&str>) -> Result<Value, Refusal> {
        self.leads.code_tree(place, dir)
    }

    fn file(&self, asked: Asked) -> Result<Value, Refusal> {
        self.leads.file(&self.reader(), &asked)
    }

    fn by_tree(&self, path: &str, tree: &str) -> Result<Value, Refusal> {
        self.file(Asked {
            path: path.into(),
            tree: Some(tree.into()),
            ..Asked::default()
        })
    }

    fn refs(&self) -> Value {
        self.leads.refs(&self.reader()).unwrap()
    }

    fn diff(&self, from: &str, to: &str, path: Option<&str>) -> Result<Value, Refusal> {
        self.leads.diff(&self.reader(), from, to, path)
    }

    fn graph(&self, path: &str, tree: &str, program: &str, tool: &GraphTool) -> Result<Value, Refusal> {
        self.leads.graph(
            &self.reader(),
            &GraphAsked {
                path: path.into(),
                tree: tree.into(),
                program: program.into(),
            },
            tool,
        )
    }

    fn tool(&self, program: PathBuf, timeout_secs: u64) -> GraphTool {
        GraphTool {
            program,
            graphs: self.graphs.clone(),
            timeout_secs,
        }
    }
}

#[test]
fn places_main_and_worktrees() {
    let world = World::new();
    let list = world.places()["places"].as_array().unwrap().clone();
    assert!(list.len() >= 2);
    let main = &list[0];
    assert_eq!(
        json!([main["id"], main["kind"], main["label"], main["branch"], main["issue"]]),
        json!(["main", "main", "main", "main", null])
    );
    assert_eq!(main["root"], world.main().display().to_string());
    assert_eq!(main["commit"].as_str().unwrap(), world.merge);
    assert_eq!(main["commit"].as_str().unwrap().len(), 40);
    let rest: Vec<&Value> = list[1..].iter().collect();
    let labels: Vec<&str> = rest.iter().map(|p| p["label"].as_str().unwrap()).collect();
    let mut sorted = labels.clone();
    sorted.sort();
    assert_eq!(labels, sorted, "worktrees by label");
    assert_eq!(
        labels,
        vec!["koopa-rs-detached", "koopa-rs-t0001", "koopa-rs-t0002"]
    );
    let detached = rest.iter().find(|p| p["label"] == "koopa-rs-detached").unwrap();
    assert_eq!(detached["kind"], "worktree");
    assert_eq!(detached["id"], "koopa-rs-detached");
    assert!(detached["branch"].is_null());
    assert_eq!(detached["issue"], Value::Null);
    let own = rest.iter().find(|p| p["label"] == "koopa-rs-t0001").unwrap();
    assert_eq!(own["branch"], "t0001");
    assert_eq!(own["issue"], "T0001");
    assert_eq!(own["commit"].as_str().unwrap(), world.t0001);
    // The main checkout is not listed twice.
    assert_eq!(labels.iter().filter(|l| **l == "koopa-rs").count(), 0);
}

#[test]
fn places_without_worktrees() {
    let test = Test::with_issue();
    let root = test.folder.path().canonicalize().unwrap();
    let repository = root.join("repo");
    std::fs::create_dir_all(&repository).unwrap();
    git(&repository, &["init", "-q", "-b", "main"]);
    write(&repository.join("a.txt"), "x\n");
    git(&repository, &["add", "-A"]);
    git(&repository, &["commit", "-qm", "a"]);
    let places = Places {
        files: Default::default(),
        ledger: repository.join(".claude/ledger"),
        repository,
        programs: root.join("checks"),
    };
    let search = Search::open(&root.join("search.db"), &test.path, places.clone(), "main").unwrap();
    search.renew(true).unwrap();
    let leads = Leads::new(&places, "main", root.join("logs"), Arc::new(search));
    let answer = leads.code_places(&test.store.reader().unwrap()).unwrap();
    let list = answer["places"].as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["id"], "main");
    assert_eq!(list[0]["commit"].as_str().unwrap().len(), 40);
}

#[test]
fn places_issue_of_worktree() {
    let world = World::new();
    let list = world.places()["places"].as_array().unwrap().clone();
    let by_id = |id: &str| list.iter().find(|p| p["id"] == id).unwrap().clone();
    // worktree ../koopa-rs-t0001 -> T0001; empty worktree but branch t0002 -> T0002; detached -> null.
    assert_eq!(by_id("koopa-rs-t0001")["issue"], "T0001");
    assert_eq!(by_id("koopa-rs-t0002")["issue"], "T0002");
    assert_eq!(by_id("koopa-rs-detached")["issue"], Value::Null);
}

#[test]
fn tree_main_root() {
    let world = World::new();
    let answer = world.tree("main", None).unwrap();
    assert_eq!(answer["place"], "main");
    assert_eq!(answer["dir"], "");
    let entries = answer["entries"].as_array().unwrap();
    let names: Vec<&str> = entries.iter().map(|e| e["name"].as_str().unwrap()).collect();
    // dirs first, then files, each by name
    let kinds: Vec<&str> = entries.iter().map(|e| e["kind"].as_str().unwrap()).collect();
    let first_file = kinds.iter().position(|k| *k == "file").unwrap();
    assert!(kinds[..first_file].iter().all(|k| *k == "dir"));
    assert!(kinds[first_file..].iter().all(|k| *k == "file"));
    let dir_names: Vec<&str> = names[..first_file].to_vec();
    let mut sorted_dirs = dir_names.clone();
    sorted_dirs.sort();
    assert_eq!(dir_names, sorted_dirs);
    let file_names: Vec<&str> = names[first_file..].to_vec();
    let mut sorted_files = file_names.clone();
    sorted_files.sort();
    assert_eq!(file_names, sorted_files);
    assert!(dir_names.contains(&".claude") || file_names.contains(&".gitignore") || dir_names.contains(&"src"));
    assert!(file_names.contains(&".gitignore"));
    for absent in [".git", "target", "node_modules", "dist"] {
        assert!(!names.contains(&absent), "{absent} must not be listed");
    }
}

#[test]
fn tree_dir() {
    let world = World::new();
    let answer = world.tree("main", Some("tools/pm")).unwrap();
    let entries = answer["entries"].as_array().unwrap();
    let has = |name: &str, kind: &str, path: &str| {
        entries
            .iter()
            .any(|e| e["name"] == name && e["kind"] == kind && e["path"] == path)
    };
    assert!(has("DESIGN.md", "file", "tools/pm/DESIGN.md"));
    assert!(has("core", "dir", "tools/pm/core"));
    assert!(answers_dir(&entries));
    assert!(!entries.iter().any(|e| e["name"] == "tools"));
    fn answers_dir(entries: &[Value]) -> bool {
        // No subdirectory under tools/pm yet; every entry is one segment.
        entries
            .iter()
            .all(|e| !e["path"].as_str().unwrap()["tools/pm/".len()..].contains('/'))
    }
    assert!(entries.len() >= 2);
}

#[test]
fn tree_lists_real_files_only() {
    let world = World::new();
    let root = world.main();
    let answer = world.tree("main", None).unwrap();
    let entries = answer["entries"].as_array().unwrap();
    let names: Vec<&str> = entries.iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert!(!names.contains(&"link.txt"), "a link leaving the place is absent");
    assert!(!names.contains(&".env"));
    let paths: Vec<String> = world
        .leads
        .working_tree(&root)
        .unwrap()
        .paths()
        .map(str::to_owned)
        .collect();
    assert!(paths.contains(&"src/untracked.txt".to_owned()));
    assert!(paths.contains(&"src/unchanged.txt".to_owned()));
    assert!(paths.contains(&"src/modified.txt".to_owned()));
    assert!(!paths.contains(&"src/deleted-wt.txt".to_owned()));
    for absent in [
        "target/ignored.txt",
        "node_modules/x.js",
        "dist/x.js",
        "x.ign",
        "link.txt",
        ".env",
        "certs/key.pem",
        "tools/pm/private-words.txt",
        "reference/manual.pdf",
    ] {
        assert!(!paths.contains(&absent.to_owned()), "{absent} must not be listed");
    }
    assert!(paths.contains(&"tools/pm/DESIGN.md".to_owned()));
}

#[test]
fn tree_worktree() {
    let world = World::new();
    let answer = world.tree("koopa-rs-t0001", None).unwrap();
    let paths: Vec<String> = world
        .leads
        .working_tree(&world.root.join("koopa-rs-t0001"))
        .unwrap()
        .paths()
        .map(str::to_owned)
        .collect();
    assert!(paths.contains(&"src/unchanged.txt".to_owned()));
    assert!(paths.contains(&"src/wt-modified.txt".to_owned()));
    assert!(paths.contains(&"src/new-untracked.txt".to_owned()));
    assert!(!paths.contains(&"src/deleted-wt.txt".to_owned()));
    assert!(answer["entries"].as_array().unwrap().iter().any(|e| e["name"] == "src"));
    // Paths are relative to the worktree, not the main checkout.
    let src = world.tree("koopa-rs-t0001", Some("src")).unwrap();
    assert!(src["entries"].as_array().unwrap().iter().any(|e| e["path"] == "src/new-untracked.txt"));
}

#[test]
fn file_working() {
    let world = World::new();
    let unmodified = world.by_tree("tools/pm/DESIGN.md", "main").unwrap();
    assert_eq!(unmodified["where"], "working");
    assert_eq!(unmodified["text"], "# design");
    assert_eq!(unmodified["masked"], false);
    assert_eq!(unmodified["from"], 1);
    assert_eq!(unmodified["lines"], 1);
    // Tracked file modified on disk reads the disk content.
    write(&world.main().join("src/modified.txt"), "after on disk\n");
    let modified = world.by_tree("src/modified.txt", "main").unwrap();
    assert_eq!(modified["text"], "after on disk");
    assert_eq!(modified["where"], "working");
    let untracked = world.by_tree("src/untracked.txt", "main").unwrap();
    assert_eq!(untracked["text"], "untracked");
    assert_eq!(untracked["change"], Value::Null);
}

#[test]
fn file_worktree() {
    let world = World::new();
    for (path, text) in [
        ("src/unchanged.txt", "unchanged"),
        ("src/wt-modified.txt", "after in the worktree"),
        ("src/new-untracked.txt", "only in the worktree"),
    ] {
        let answer = world.by_tree(path, "koopa-rs-t0001").unwrap();
        assert_eq!(answer["text"], text, "{path}");
        assert_eq!(answer["where"], "worktree", "{path}");
        assert_eq!(answer["masked"], false, "{path}");
    }
    for path in ["src/deleted-wt.txt", "x.ign", ".git/config", "src/a.hid"] {
        let refused = world.by_tree(path, "koopa-rs-t0001").unwrap_err();
        assert_eq!(refused.error, Code::NotFound, "{path}");
        assert_eq!(refused.message, "没有这个文件。", "{path}");
    }
}

#[test]
fn secrets_never_shown() {
    let world = World::new();
    for path in [".env", "certs/key.pem", "id_rsa", "tools/pm/private-words.txt"] {
        for tree in ["main", "koopa-rs-t0001"] {
            let refused = world
                .file(Asked {
                    path: path.into(),
                    tree: Some(tree.into()),
                    ..Asked::default()
                })
                .unwrap_err();
            assert_eq!(refused.message, "没有这个文件。", "{path} in {tree}");
        }
        let listing = world.leads.working_tree(&world.main()).unwrap();
        assert!(!listing.paths().any(|p| p.ends_with(path) || p == path), "{path}");
    }
}

#[test]
fn paths_not_opened_as_asked() {
    let world = World::new();
    for path in ["../x", "a/../b", "/etc/passwd", "a\0b", "link.txt", "", "src"] {
        for tree in ["main", "koopa-rs-t0001"] {
            let refused = world
                .file(Asked {
                    path: path.into(),
                    tree: Some(tree.into()),
                    ..Asked::default()
                })
                .unwrap_err();
            assert_eq!(refused.message, "没有这个文件。", "{path} in {tree}");
        }
    }
}

#[test]
fn file_unknown_place() {
    let world = World::new();
    let refused = world.by_tree("tools/pm/DESIGN.md", "nope").unwrap_err();
    assert_eq!(refused.error, Code::NotFound);
    assert_eq!(refused.message, "没有这个位置：nope。");
    // Path syntax is checked before the place.
    let bad = world
        .file(Asked {
            path: "../x".into(),
            tree: Some("nope".into()),
            ..Asked::default()
        })
        .unwrap_err();
    assert_eq!(bad.message, "没有这个文件。");
}

#[test]
fn file_working_alias() {
    let world = World::new();
    let answer = world.by_tree("tools/pm/DESIGN.md", "koopa-rs").unwrap();
    assert_eq!(answer["where"], "working");
    assert_eq!(answer["text"], "# design");
}

#[test]
fn masked_flag() {
    let world = World::new();
    for tree in ["main", "koopa-rs-t0001"] {
        let answer = world.by_tree("src/private.cbl", tree).unwrap();
        assert_eq!(answer["masked"], true, "{tree}");
        let text = answer["text"].as_str().unwrap();
        assert!(text.contains(SIGN), "{tree}: {text}");
        let shown = answer.to_string();
        assert!(!shown.contains("Bunny"), "{tree}: {shown}");
        assert!(!shown.contains("AKIA"), "{tree}: {shown}");
    }
    // A file without private words is not masked.
    assert_eq!(world.by_tree("src/a.cbl", "main").unwrap()["masked"], false);
}

#[test]
fn file_notes() {
    let world = World::new();
    let binary = world.by_tree("bin.dat", "main").unwrap();
    assert_eq!(
        json!([binary["text"], binary["binary"], binary["note"], binary["masked"]]),
        json!([null, true, "不是文本文件。", false])
    );
    let sjis = world.by_tree("sjis.cbl", "main").unwrap();
    assert!(sjis["text"] == "日本" && sjis["note"].as_str().unwrap().contains("Shift_JIS"));
    assert_eq!(sjis["masked"], false);
    let utf8 = world.by_tree("src/a.cbl", "main").unwrap();
    assert!(utf8["note"].is_null());
    assert_eq!(utf8["masked"], false);
}

#[test]
fn file_parts() {
    let world = World::new();
    let lines: Vec<String> = (1..=2500).map(|n| format!("line {n}")).collect();
    write(&world.main().join("many-lines.txt"), lines.join("\n") + "\n");
    let first = world
        .file(Asked {
            path: "many-lines.txt".into(),
            tree: Some("main".into()),
            from: 1,
            ..Asked::default()
        })
        .unwrap();
    assert_eq!(first["lines"], 2500);
    assert_eq!(first["to"], 2000);
    assert_eq!(first["more"], true);
    let second = world
        .file(Asked {
            path: "many-lines.txt".into(),
            tree: Some("main".into()),
            from: 2001,
            ..Asked::default()
        })
        .unwrap();
    assert_eq!(second["from"], 2001);
    assert_eq!(second["to"], 2500);
    assert_eq!(second["more"], false);
    let big = "a".repeat(600_000);
    write(&world.main().join("very-big.txt"), &big);
    let cut = world
        .file(Asked {
            path: "very-big.txt".into(),
            tree: Some("main".into()),
            ..Asked::default()
        })
        .unwrap();
    assert_eq!(cut["more"], true);
    assert!(cut["text"].as_str().unwrap().len() <= 512 * 1024);
}

#[test]
fn file_of_order() {
    let world = World::new();
    // A path on main with of=T0001 comes from main (main before the branch of the issue).
    let main_file = world
        .file(Asked {
            path: "src/a.cbl".into(),
            of: Some("T0001".into()),
            ..Asked::default()
        })
        .unwrap();
    assert_eq!(main_file["where"], "main");
    // A path only in the branch of T0001 comes from that branch.
    let branch = world
        .file(Asked {
            path: "src/t0001.cbl".into(),
            of: Some("T0001".into()),
            ..Asked::default()
        })
        .unwrap();
    assert_eq!(branch["where"], "branch");
    assert_eq!(branch["text"], "       DISPLAY 2");
}

#[test]
fn manual_in_place() {
    let world = World::new();
    // reference/ is ignored in the listing of a place.
    let refused = world.by_tree("reference/manual.pdf", "main").unwrap_err();
    assert_eq!(refused.message, "没有这个文件。");
    // Without tree the manual note is returned and masked is false.
    let manual = world
        .file(Asked {
            path: "reference/manual.pdf".into(),
            ..Asked::default()
        })
        .unwrap();
    assert!(manual["text"].is_null());
    assert_eq!(manual["where"], "reference");
    assert_eq!(manual["masked"], false);
    assert_eq!(manual["note"], "厂商手册不在公开仓库里，这里只写名字，不显示内容。");
}

#[test]
fn refs() {
    let world = World::new();
    let list = world.refs()["refs"].as_array().unwrap().clone();
    let names: Vec<&str> = list.iter().map(|r| r["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"main"));
    assert!(!names.contains(&"feature"));
    assert!(!names.contains(&"many"));
    // Committer date newest first, then name: old and t0002 are at the same commit and date (C27).
    assert_eq!(names, vec!["t0001", "main", "old", "t0002"]);
    let ats: Vec<i64> = list.iter().map(|r| r["at"].as_i64().unwrap()).collect();
    assert_eq!(ats[2], ats[3], "old and t0002 share their committer date");
    let mut sorted = ats.clone();
    sorted.sort_by(|a, b| b.cmp(a));
    assert_eq!(ats, sorted);
    for r in &list {
        let commit = r["commit"].as_str().unwrap();
        assert_eq!(commit.len(), 40);
        assert_eq!(r["short"].as_str().unwrap(), &commit[..10]);
        assert!(r["short"].as_str().unwrap().chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    }
    // A commit subject with a private word is masked.
    let main = list.iter().find(|r| r["name"] == "main").unwrap();
    assert_eq!(main["subject"], format!("merge feature of the {SIGN}"));
}

#[test]
fn diff_list() {
    let world = World::new();
    let answer = world.diff(&world.a, &world.b, None).unwrap();
    assert_eq!(answer["from"]["id"], world.a);
    assert_eq!(answer["to"]["id"], world.b);
    assert_eq!(answer["from"]["short"], &world.a[..10]);
    assert_eq!(answer["to"]["short"], &world.b[..10]);
    assert_eq!(answer["to"]["subject"], format!("words of the {SIGN}"));
    assert!(answer["from"]["at"].as_i64().unwrap() > 0);
    assert!(answer["path"].is_null() || answer.get("path").is_none());
    assert!(answer.get("diff").is_none());
    let files = answer["files"].as_array().unwrap();
    let find = |path: &str| files.iter().find(|f| f["path"] == path).unwrap();
    assert_eq!(find("src/added.txt")["change"], "added");
    assert_eq!(find("src/changed.txt")["change"], "changed");
    assert_eq!(find("src/delete.txt")["change"], "deleted");
    let renamed = find("src/renamed.txt");
    assert_eq!(renamed["change"], "renamed");
    assert_eq!(renamed["was"], "src/rename.txt");
    assert!(find("src/changed.txt")["added"].as_i64().unwrap() > 0);
    assert!(find("src/changed.txt")["deleted"].as_i64().unwrap() > 0);
    assert_eq!(answer["more"], false);
}

#[test]
fn diff_same() {
    let world = World::new();
    let answer = world.diff(&world.a, &world.a, None).unwrap();
    assert_eq!(answer["files"], json!([]));
    assert_eq!(answer["more"], false);
    assert_eq!(answer["from"], answer["to"]);
}

#[test]
fn diff_merge() {
    let world = World::new();
    let answer = world.diff(&world.merge_parent, &world.merge, None).unwrap();
    let files = answer["files"].as_array().unwrap();
    assert!(files.iter().any(|f| f["path"] == "src/feature.txt"));
    // A two-tree diff against the first parent, not a combined diff.
    let text = world.diff(&world.merge_parent, &world.merge, Some("src/feature.txt")).unwrap();
    assert!(text["diff"].as_str().unwrap().contains("+from the feature"));
}

#[test]
fn diff_text() {
    let world = World::new();
    let answer = world.diff(&world.a, &world.b, Some("src/changed.txt")).unwrap();
    assert_eq!(answer["path"], "src/changed.txt");
    let diff = answer["diff"].as_str().unwrap();
    assert!(diff.contains("-old 1") && diff.contains("+new 1"), "{diff}");
    assert_eq!(answer["more"], false);
    let pathless = world.diff(&world.a, &world.b, None).unwrap();
    assert!(pathless.get("path").is_none());
    assert!(pathless.get("diff").is_none());
    // Private words in the difference are masked.
    let private = world.diff(&world.a, &world.b, Some("src/private.cbl")).unwrap();
    let text = private["diff"].as_str().unwrap();
    assert!(!text.contains("Bunny") && !text.contains("AKIA"), "{text}");
    assert!(text.contains(SIGN));
    // A difference larger than 512 KB is cut and more is true.
    let huge = world.diff(&world.a, &world.b, Some("src/huge.txt")).unwrap();
    assert_eq!(huge["more"], true);
    assert!(huge["diff"].as_str().unwrap().len() <= 512 * 1024);
}

#[test]
fn diff_path_match() {
    let world = World::new();
    for asked in ["src/rename.txt", "src/renamed.txt"] {
        let answer = world.diff(&world.a, &world.b, Some(asked)).unwrap();
        assert_eq!(answer["path"], "src/renamed.txt");
        let diff = answer["diff"].as_str().unwrap();
        assert!(diff.contains("-rename me") && diff.contains("+rename me, now renamed"), "{asked}: {diff}");
    }
    let unchanged = world.diff(&world.a, &world.b, Some("src/unchanged.txt")).unwrap_err();
    assert_eq!(unchanged.error, Code::NotFound);
    assert_eq!(unchanged.message, "这两个提交之间没有改这个文件。");
    // Secret paths are refused with the file words.
    let secret = world.diff(&world.a, &world.b, Some(".env")).unwrap_err();
    assert_eq!(secret.message, "没有这个文件。");
    // A secret path renamed to a non-secret one is not matched by its old name either (C35).
    let old_secret = world.diff(&world.a, &world.b, Some("certs/key.pem")).unwrap_err();
    assert_eq!(old_secret.error, Code::NotFound);
    assert_eq!(old_secret.message, "没有这个文件。");
    let renamed_secret = world.diff(&world.a, &world.b, Some("certs/moved.txt")).unwrap_err();
    assert_eq!(renamed_secret.error, Code::NotFound);
    assert_eq!(renamed_secret.message, "这两个提交之间没有改这个文件。");
    // Secret files are left out of the list, also when only their old name (was) is secret;
    // a file whose text names .env keeps it.
    let list = world.diff(&world.a, &world.b, None).unwrap();
    let files = list["files"].as_array().unwrap();
    assert!(!files.iter().any(|f| f["path"] == ".env"));
    assert!(!files.iter().any(|f| f["path"] == "certs/moved.txt" || f["was"] == "certs/key.pem"));
    assert!(files.iter().any(|f| f["path"] == "src/mention.env.txt"));
    let mentioning = world.diff(&world.a, &world.b, Some("src/mention.env.txt")).unwrap();
    assert!(mentioning["diff"].as_str().unwrap().contains(".env"));
}

#[test]
fn diff_binary() {
    let world = World::new();
    let answer = world.diff(&world.a, &world.b, Some("bin.dat")).unwrap();
    let text = answer["diff"].as_str().unwrap();
    assert!(text.contains("Binary files a/bin.dat and b/bin.dat differ"), "{text}");
    assert_eq!(answer["more"], false);
    let same = world.diff(&world.b, &world.b, Some("bin.dat")).unwrap_err();
    assert_eq!(same.message, "这两个提交之间没有改这个文件。");
}

#[test]
fn diff_many_files() {
    let world = World::new();
    let answer = world.diff(&world.a, &world.many, None).unwrap();
    let files = answer["files"].as_array().unwrap();
    assert_eq!(files.len(), 500);
    assert_eq!(answer["more"], true);
    // .env is a secret path and is left out before the cap: the 500 are a000 .. a499, not .env.
    assert!(!files.iter().any(|f| f["path"] == ".env"));
    assert!(files.iter().any(|f| f["path"] == "many/a499.txt"));
    // The 501st is not shown but is still reachable by path.
    assert!(!files.iter().any(|f| f["path"] == "many/z.cbl"));
    let z = world.diff(&world.a, &world.many, Some("many/z.cbl")).unwrap();
    assert_eq!(z["path"], "many/z.cbl");
    assert!(z["diff"].as_str().unwrap().contains("+       DISPLAY 501"));
}

#[test]
fn diff_path_beyond_cap() {
    let world = World::new();
    let z = world.diff(&world.a, &world.many, Some("many/z.cbl")).unwrap();
    assert_eq!(z["path"], "many/z.cbl");
    let unchanged = world.diff(&world.a, &world.many, Some("src/a.cbl")).unwrap_err();
    assert_eq!(unchanged.message, "这两个提交之间没有改这个文件。");
}

#[test]
fn diff_ids() {
    let world = World::new();
    // A short id of 4 to 40 hex resolves to the full commit.
    let short = world.diff(&world.a[..7], world.b.as_str(), None).unwrap();
    assert_eq!(short["from"]["id"], world.a);
    for (from, to, words) in [
        ("main", world.b.as_str(), "from is the number of a commit."),
        (world.a.as_str(), "zzzz", "to is the number of a commit."),
    ] {
        let refused = world.diff(from, to, None).unwrap_err();
        assert_eq!(refused.error, Code::BadRequest);
        assert_eq!(refused.message, words);
    }
    let unknown = world.diff("abcdef1", world.b.as_str(), None).unwrap_err();
    assert_eq!(unknown.error, Code::NotFound);
    assert_eq!(unknown.message, "没有这个提交。");
    // Path is checked after both commits.
    let order = world.diff("main", "zzzz", Some("../x")).unwrap_err();
    assert_eq!(order.message, "from is the number of a commit.");
}

impl World {
    fn write_graph_script(&mut self, name: &str, ndjson: &str, extra: &str) -> PathBuf {
        let data = self.scripts.join(format!("{name}.ndjson"));
        std::fs::create_dir_all(&self.scripts).unwrap();
        std::fs::write(&data, ndjson).unwrap();
        let argv = self.scripts.join(format!("{name}.argv"));
        let cwd = self.scripts.join(format!("{name}.cwd"));
        let body = format!(
            "printf '%s\\n' \"$@\" > '{}'\npwd > '{}'\nout=''\nprev=''\nfor a in \"$@\"; do if [ \"$prev\" = '-o' ]; then out=\"$a\"; fi; prev=\"$a\"; done\nmkdir -p \"$out\"\ncp '{}' \"$out/graph.ndjson\"\n{}",
            argv.display(), cwd.display(), data.display(), extra
        );
        script(self, name, &body)
    }
}

fn node_line(id: &str, label: &str, properties: Value) -> String {
    format!(
        "{{\"type\":\"node\",\"id\":{},\"labels\":[{}],\"properties\":{}}}",
        json!(id), json!(label), properties
    )
}

fn edge_line(label: &str, start: &str, end: &str, properties: Value) -> String {
    format!(
        "{{\"type\":\"relationship\",\"id\":\"e\",\"label\":{},\"start\":{{\"id\":{}}},\"end\":{{\"id\":{}}},\"properties\":{}}}",
        json!(label), json!(start), json!(end), properties
    )
}

fn graph_sample() -> String {
    [
        node_line("statement:p//1", "Statement", json!({"verb": "MOVE", "text": "MOVE 1 TO A", "line": 1})),
        node_line("block:p//#1", "BasicBlock", json!({"statements": ["statement:p//1"]})),
        edge_line("FLOWS_TO", "block:p//#1", "block:p//#1", json!({"case": "next"})),
    ]
    .join("\n")
}

#[test]
fn graph_runs() {
    let mut world = World::new();
    let tool_path = world.write_graph_script("good", &(graph_sample() + "\n"), "");
    let tool = world.tool(tool_path.clone(), 60);
    let answer = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap();
    assert_eq!(answer["path"], "src/a.cbl");
    assert_eq!(answer["place"], "main");
    assert_eq!(answer["program"], "PAYROLL");
    assert_eq!(answer["project"], world.main().join("src").display().to_string());
    assert_eq!(answer["nodes"].as_array().unwrap().len(), 2);
    assert_eq!(answer["edges"].as_array().unwrap().len(), 1);
    assert_eq!(answer["counts"], json!({"nodes": 2, "edges": 1}));
    assert_eq!(answer["more"], false);
    assert!(answer["notice"].is_null());
    // argv and cwd
    let argv: Vec<String> = std::fs::read_to_string(world.scripts.join("good.argv"))
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(argv[0], "analyze");
    assert_eq!(argv[1], "--project");
    assert_eq!(argv[2], answer["project"].as_str().unwrap());
    assert_eq!(argv[3], "--program");
    assert_eq!(argv[4], "PAYROLL");
    assert_eq!(&argv[5..9], ["--compress", "none", "--jobs", "1"]);
    assert_eq!(argv.len(), 11, "{argv:?}");
    assert_eq!(argv[9], "-o");
    let out = &argv[10];
    assert!(Path::new(out).starts_with(&world.graphs));
    let cwd = std::fs::read_to_string(world.scripts.join("good.cwd")).unwrap();
    assert_eq!(cwd.trim(), world.main().display().to_string());
    // The temporary out folder is removed.
    assert_eq!(std::fs::read_dir(&world.graphs).unwrap().count(), 0);
}

#[test]
fn graph_project() {
    let mut world = World::new();
    let tool_path = world.write_graph_script("project", &(graph_sample() + "\n"), "");
    let tool = world.tool(tool_path, 60);
    // No cobaltite.toml: the file's folder.
    let none = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap();
    assert_eq!(none["project"], world.main().join("src").display().to_string());
    // cobaltite.toml in the file's folder.
    write(&world.main().join("src/cobaltite.toml"), "x = 1\n");
    let own = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap();
    assert_eq!(own["project"], world.main().join("src").display().to_string());
    // Nearest one up to the place root.
    write(&world.main().join("cobaltite.toml"), "x = 1\n");
    let root = world.graph("tools/pm/DESIGN.md", "main", "PAYROLL", &tool).unwrap();
    assert_eq!(root["project"], world.main().display().to_string());
    write(&world.main().join("tools/cobaltite.toml"), "x = 1\n");
    let higher = world.graph("tools/pm/DESIGN.md", "main", "PAYROLL", &tool).unwrap();
    assert_eq!(higher["project"], world.main().join("tools").display().to_string());
    write(&world.main().join("tools/pm/cobaltite.toml"), "x = 1\n");
    let nested = world.graph("tools/pm/DESIGN.md", "main", "PAYROLL", &tool).unwrap();
    assert_eq!(nested["project"], world.main().join("tools/pm").display().to_string());
}

#[test]
fn graph_program_rule() {
    let mut world = World::new();
    let tool_path = world.write_graph_script("names", &(graph_sample() + "\n"), "");
    let tool = world.tool(tool_path, 60);
    for valid in [
        "PAYROLL",
        "OUTER/INNER",
        "name@unit",
        "a b",
        "A-B_C#D$E%F.G@H~I/J",
        "a;b",
        "A(B)C'D\"E",
        "プログラム",
    ] {
        let answer = world.graph("src/a.cbl", "main", valid, &tool).unwrap();
        assert_eq!(answer["program"], valid);
        let argv = std::fs::read_to_string(world.scripts.join("names.argv")).unwrap();
        assert!(argv.lines().any(|l| l == valid), "{valid}");
    }
    let long = "a".repeat(200);
    assert_eq!(world.graph("src/a.cbl", "main", &long, &tool).unwrap()["program"], long);
    for invalid in ["", "-bad", "a\nb", "a\tb", "a\0b", "a\x7fb", "a".repeat(201).as_str()] {
        let refused = world.graph("src/a.cbl", "main", invalid, &tool).unwrap_err();
        assert_eq!(refused.error, Code::BadRequest, "{invalid:?}");
        assert_eq!(refused.message, "program 只能是 PROGRAM-ID。", "{invalid:?}");
    }
}

#[test]
fn graph_order_and_program_refusal() {
    let mut world = World::new();
    let tool_path = world.write_graph_script("order", &(graph_sample() + "\n"), "");
    let tool = world.tool(tool_path, 60);
    let unknown = world.graph("src/a.cbl", "nope", "PAYROLL", &tool).unwrap_err();
    assert_eq!(unknown.message, "没有这个位置：nope。");
    let path = world.graph("../x", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(path.message, "没有这个文件。");
    let secret = world.graph(".env", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(secret.message, "没有这个文件。");
    // Path is checked before the program.
    let before = world.graph("../x", "main", "-bad", &tool).unwrap_err();
    assert_eq!(before.message, "没有这个文件。");
    let program = world.graph("src/a.cbl", "main", "-bad", &tool).unwrap_err();
    assert_eq!(program.error, Code::BadRequest);
    assert_eq!(program.message, "program 只能是 PROGRAM-ID。");
    let not_listed = world.graph("src/not-there.cbl", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(not_listed.message, "没有这个文件。");
}

#[test]
fn graph_missing_tool() {
    let world = World::new();
    let missing = world.scripts.join("no-such-cobaltite");
    let tool = world.tool(missing.clone(), 60);
    let refused = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(refused.error, Code::Internal);
    assert_eq!(
        refused.message,
        format!(
            "没有运行 cobaltite：找不到 {}（启动 pm-server 时用 --cobaltite 指定路径）。",
            missing.display()
        )
    );
}

#[test]
fn graph_refused() {
    let mut world = World::new();
    let failed = script(&mut world, "refuse", "echo 'a unit has PROGRAM-ID X in two files' >&2\nexit 1");
    let tool = world.tool(failed, 60);
    let refused = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(refused.error, Code::BadRequest);
    assert_eq!(refused.message, "cobaltite analyze 失败：a unit has PROGRAM-ID X in two files");
    let silent = script(&mut world, "silent", "exit 1");
    let tool = world.tool(silent, 60);
    let refused = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(refused.error, Code::BadRequest);
    assert_eq!(refused.message, "cobaltite analyze 失败（退出码 1）。");
    let long = script(&mut world, "long", &format!("echo '{}' >&2\nexit 2", "x".repeat(400)));
    let tool = world.tool(long, 60);
    let refused = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(refused.message.chars().count(), "cobaltite analyze 失败：".chars().count() + 300);
}

#[test]
fn graph_timeout() {
    let mut world = World::new();
    let slow = script(&mut world, "slow", "exec sleep 5");
    let tool = world.tool(slow, 1);
    let begun = std::time::Instant::now();
    let refused = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(refused.error, Code::Internal);
    assert_eq!(refused.message, "cobaltite analyze 超时（1 秒）。");
    assert!(begun.elapsed().as_secs_f64() < 4.0);
    assert_eq!(std::fs::read_dir(&world.graphs).unwrap().count(), 0);
}

#[test]
fn graph_no_graph() {
    let mut world = World::new();
    let empty = script(&mut world, "empty", "exit 0");
    let tool = world.tool(empty, 60);
    let refused = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(refused.error, Code::Internal);
    assert_eq!(refused.message, "cobaltite analyze 没有给出图。");
    let bad = world.write_graph_script("bad", "not json at all\n", "");
    let tool = world.tool(bad, 60);
    let refused = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(refused.message, "cobaltite analyze 没有给出图。");
    let wrong = world.write_graph_script("wrong", "{\"type\":\"other\"}\n", "");
    let tool = world.tool(wrong, 60);
    let refused = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(refused.message, "cobaltite analyze 没有给出图。");
}

#[test]
fn graph_caps() {
    let mut world = World::new();
    let mut lines = Vec::new();
    for n in 0..5100 {
        lines.push(node_line(&format!("n{n}"), "Statement", json!({"text": format!("text {n}")})));
    }
    for n in 0..21000 {
        lines.push(edge_line("FLOWS_TO", "a", "b", json!({"case": "next", "n": n})));
    }
    let big = lines.join("\n") + "\n";
    let tool_path = world.write_graph_script("caps", &big, "");
    let tool = world.tool(tool_path, 60);
    let answer = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap();
    assert_eq!(answer["nodes"].as_array().unwrap().len(), 5000);
    assert_eq!(answer["edges"].as_array().unwrap().len(), 20000);
    assert_eq!(answer["more"], true);
    assert_eq!(answer["notice"], "图太大，只显示前 5000 个顶点和 20000 个边。");
    assert_eq!(answer["counts"], json!({"nodes": 5100, "edges": 21000}));

    // More than 4 MiB of JSON is cut too.
    let mut wide = Vec::new();
    for n in 0..60 {
        wide.push(node_line(&format!("w{n}"), "Statement", json!({"text": "x".repeat(100_000)})));
    }
    let tool_path = world.write_graph_script("wide", &(wide.join("\n") + "\n"), "");
    let tool = world.tool(tool_path, 60);
    let answer = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap();
    assert_eq!(answer["more"], true);
    assert!(answer["nodes"].as_array().unwrap().len() < 60);
    assert_eq!(answer["counts"]["nodes"], 60);
}

#[test]
fn graph_masked() {
    let mut world = World::new();
    let line = node_line(
        "s1",
        "Statement",
        json!({"verb": "MOVE", "text": "MOVE 'Bunny Hill' TO X", "line": 1}),
    );
    let tool_path = world.write_graph_script("masked", &(line + "\n"), "");
    let tool = world.tool(tool_path, 60);
    let answer = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap();
    let shown = answer.to_string();
    assert!(!shown.contains("Bunny") && !shown.contains("AKIA"), "{shown}");
    assert_eq!(answer["nodes"][0]["properties"]["text"], format!("MOVE '{SIGN}' TO X"));
    assert_eq!(std::fs::read_dir(&world.graphs).unwrap().count(), 0);
    // The out folder is removed after a failure too.
    let failed = script(&mut world, "masked-fail", &format!("out=''\nprev=''\nfor a in \"$@\"; do if [ \"$prev\" = '-o' ]; then out=\"$a\"; fi; prev=\"$a\"; done\nmkdir -p \"$out\"\necho x > \"$out/graph.ndjson\"\necho 'Bunny Hill' >&2\nexit 1"));
    let tool = world.tool(failed, 60);
    let refused = world.graph("src/a.cbl", "main", "PAYROLL", &tool).unwrap_err();
    assert_eq!(refused.error, Code::BadRequest);
    assert!(!refused.message.contains("Bunny"));
    assert_eq!(std::fs::read_dir(&world.graphs).unwrap().count(), 0);
}
