//! The program itself against a service of its own: what each command prints, what it refuses, and what it does without an
//! answer (DESIGN.md, 8 and 12).

use pm_server::{Paths, Service, routes, server};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[path = "../../core/tests/support/zone.rs"]
mod zone;

/// A service on a free port, with a repository whose `main` has the files of this folder.
struct World {
    folder: tempfile::TempDir,
    service: Service,
    address: String,
}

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

/// Copies the repository's `.claude/agents` beside the files of `tools/pm`, as `main` has both (DESIGN.md, 2.7).
fn copy_agents(own: &Path, repository: &Path) {
    let source = own.join("../../.claude/agents");
    let to = repository.join(".claude/agents");
    std::fs::create_dir_all(&to).unwrap();
    for file in std::fs::read_dir(source).unwrap().flatten().filter(|f| f.path().is_file()) {
        std::fs::copy(file.path(), to.join(file.file_name())).unwrap();
    }
}

/// Answers at this socket until the test is over.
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
    /// Nothing answers yet.
    fn silent() -> World {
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
        let people = include_str!("../../core/tests/support/people.toml");
        std::fs::write(repository.join("tools/pm/people.toml"), people).unwrap();
        copy_agents(&own, &repository);
        std::fs::create_dir_all(repository.join(".claude/ledger/selfcheck")).unwrap();
        std::fs::create_dir_all(repository.join("docs")).unwrap();
        let doc =
            "# Locks\nof files, as T0002 has them\n## Result\nnone\n## Result\n一个编译缓存\n";
        std::fs::write(repository.join("docs/locks.md"), doc).unwrap();
        git(folder.path(), &["init", "-q", "-b", "main", "repository"]);
        git(&repository, &["add", "."]);
        git(&repository, &["commit", "-qm", "The first commit"]);
        let service = Service::start(Paths {
            database: folder.path().join("pm.db"),
            transcripts: folder.path().join("projects"),
            spool: folder.path().join("spool"),
            revision: "main".into(),
            pool: folder.path().join("pool"),
            chat: folder.path().join("chat"),
            repository,
        })
        .unwrap();
        service.load(&server()).unwrap();
        service.copies_go_away(); // else a line of `wake` depends on the hour
        World {
            folder,
            service,
            address: String::new(),
        }
    }

    fn new() -> World {
        let mut world = World::silent();
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        world.address = socket.local_addr().unwrap().to_string();
        serve(socket, world.service.clone());
        world
    }

    fn base_command(&self, address: &str, words: &[String]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pm"));
        command
            .args(["--server", address])
            .args(words)
            .current_dir(self.folder.path())
            .env("HOME", self.folder.path());
        zone::fix_env(&mut command);
        command
    }

    fn command(&self, words: &[String]) -> Command {
        self.base_command(&self.address, words)
    }

    /// Exit code, output, messages.
    fn pm(&self, words: &[String], input: &str) -> (i32, String, String) {
        self.run(self.command(words), input)
    }

    fn run(&self, mut command: Command, input: &str) -> (i32, String, String) {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // A command that is refused before it reads closes its end.
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        let done = child.wait_with_output().unwrap();
        let words = |b: Vec<u8>| String::from_utf8(b).unwrap();
        (
            done.status.code().unwrap(),
            words(done.stdout),
            words(done.stderr),
        )
    }

    /// One that has to succeed.
    fn done(&self, line: &str) -> String {
        let (code, out, err) = self.pm(&split(line), "");
        assert_eq!(code, 0, "{line}: {out}{err}");
        out
    }

    /// Number of the last change.
    fn last_change(&self) -> i64 {
        let answer = self.human("GET", "/api/health", json!({}));
        answer["change"].as_i64().unwrap()
    }

    /// The human leaves out all tasks of an issue.
    fn through(&self, issue: &str) {
        for n in 1..=3 {
            self.human(
                "POST",
                &format!("/api/tasks/{issue}-{n}/skip"),
                json!({ "why": "a" }),
            );
        }
        for to in ["doing", "merge-queue"] {
            self.human(
                "POST",
                &format!("/api/items/{issue}/state"),
                json!({ "to": to }),
            );
        }
    }

    fn pool(&self, path: &str, body: Value) {
        let token = std::fs::read_to_string(self.folder.path().join("pool.token")).unwrap();
        self.request(
            "POST",
            path,
            &format!("Authorization: Bearer {token}\r\n"),
            body,
        );
    }

    fn report(&self, machines: &str) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        std::fs::create_dir_all(self.folder.path().join("pool/ec2")).unwrap();
        let one = |m: &str| {
            let (id, load) = m.split_once(':').unwrap();
            // Up for an hour, less a little: the minutes left are the same for the whole session.
            json!({ "id": id, "size": 32, "state": "running", "since": now - 3580, "answers": true, "processor": 50.0, "load": load.parse::<f64>().unwrap(), "disk_free_gb": 90.0, "disk_percent": 40.0, "memory_free_gb": 40.0, "ready": true })
        };
        self.pool("/api/machines/samples", json!({ "at": now, "spent": 3.5, "machines": machines.split(' ').map(one).collect::<Vec<_>>() }));
        self.service.look_at_the_machines().unwrap();
    }

    /// As `pool-run.sh` writes it.
    fn test_run(&self, issue: &str, command: &str) {
        let folder = self.folder.path().join("spool");
        std::fs::create_dir_all(&folder).unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap();
        let run = json!({ "event": "ended", "issue": issue, "worktree": "x", "command": command, "machine": "i-1", "asked": now.as_secs(), "exit_code": 101, "pid": 1 });
        let name = format!("{}-1-ended.json", now.as_micros());
        std::fs::write(folder.join(name), run.to_string()).unwrap();
    }

    /// As the page sends it.
    fn human(&self, method: &str, path: &str, body: Value) -> Value {
        let page = format!("Origin: http://{}\r\nX-PM-Request: 1\r\n", self.address);
        self.request(method, path, &page, body)
    }

    fn request(&self, method: &str, path: &str, who: &str, body: Value) -> Value {
        let (body, host) = (body.to_string(), &self.address);
        let mut stream = std::net::TcpStream::connect(host).unwrap();
        let head = format!(
            "{method} {path} HTTP/1.1\r\nHost: {host}\r\n{who}Connection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(head.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        assert!(head.starts_with("HTTP/1.1 2"), "{path}: {answer}");
        serde_json::from_str(body).unwrap()
    }
}

/// Words of a line; `"…"` is one word, `\n` in it a new line.
fn split(line: &str) -> Vec<String> {
    let (mut words, mut word, mut inside, mut begun) = (Vec::new(), String::new(), false, false);
    for c in line.chars() {
        match c {
            '"' => (inside, begun) = (!inside, true),
            ' ' if !inside => {
                if begun {
                    words.push(std::mem::take(&mut word));
                }
                begun = false;
            }
            c => {
                word.push(c);
                begun = true;
            }
        }
    }
    if begun {
        words.push(word);
    }
    words.iter().map(|w| w.replace("\\n", "\n")).collect()
}

/// A valid brief in the six fixed sections (DESIGN.md, 5.1): one content line each.
fn six_sections() -> String {
    "### 背景\nwhy\n### 作业内容\nwork\n### 参考资料·输入\nrefs\n### 完成·交付条件\ndone\n### 成果物·输出\nout\n### 边界\nedge\n".into()
}

/// The token on the line `first line for its agent: ... -t <token> brief`.
fn token_of(out: &str) -> String {
    let line = out
        .lines()
        .find(|l| l.contains("first line for its agent:"))
        .unwrap_or_else(|| panic!("no token line: {out}"));
    let mut words = line.split_whitespace();
    while let Some(w) = words.next() {
        if w == "-t" {
            return words.next().expect("a token after -t").to_owned();
        }
    }
    panic!("no -t in {line}");
}

const GROUPS: [&str; 9] = [
    "person", "run", "sprint", "delivery", "template", "machine", "stats", "chat", "file",
];

/// Every command of the program, as its help names them: `start`, `person add`.
fn all_commands(world: &World) -> BTreeSet<String> {
    let named = |words: &str| -> Vec<String> {
        let help = world.done(&format!("{words} --help"));
        let list = help.split_once("Commands:\n").unwrap().1.to_owned();
        list.lines()
            .take_while(|l| !l.is_empty())
            .filter(|l| l.starts_with("  ") && !l.starts_with("   "))
            .map(|l| l.split_whitespace().next().unwrap().to_owned())
            .filter(|n| n != "help")
            .collect()
    };
    let groups = GROUPS;
    let mut all = BTreeSet::new();
    for name in named("") {
        if groups.contains(&name.as_str()) {
            all.extend(named(&name).iter().map(|sub| format!("{name} {sub}")));
        } else {
            all.insert(name);
        }
    }
    all
}

/// Those which only read, and the one with which a session of the PM begins.
const WITHOUT_TOKEN: [&str; 35] = [
    "files",
    "file get",
    "named",
    "notices",
    "page",
    "tests",
    "machines",
    "machine watch",
    "machine problems",
    "check",
    "comments",
    "delivery show",
    "find",
    "hello",
    "history",
    "list",
    "next",
    "show",
    "sprint show",
    "team",
    "person show",
    "wake",
    "brief",
    "resume",
    "report",
    "path",
    "tree",
    "stats burn",
    "stats flow",
    "stats returns",
    "stats cost",
    "chat list",
    "chat show",
    "chat unread",
    "template brief",
];

/// A civil date: year, month (1 to 12), day (1 to 31).
type Day = (i32, u32, u32);

/// Howard Hinnant's civil-date functions, without a dependency: days since 1970-01-01 and back.
fn civil_from_days(days: i64) -> Day {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y as i32, m as u32, d as u32)
}

fn days_from_civil((y, m, d): Day) -> i64 {
    let y = if m <= 2 { y as i64 - 1 } else { y as i64 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m as i64 - 3 } else { m as i64 + 9 };
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The UTC date at a moment. Under `TZ=Asia/Tokyo`, `sprint::day_of` is that date (DESIGN.md, 12.1).
fn today_utc(now: SystemTime) -> Day {
    let secs = now
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs() as i64)
        .unwrap_or_default();
    civil_from_days(secs.div_euclid(86_400))
}

/// The two sprint channels of the run day and the next: `sprint:2027-01-02  Sprint 01-02` becomes
/// `sprint:<date>  Sprint <today>`, the next day's pair `Sprint <tomorrow>`. Only the pair with the
/// run day's ISO date is replaced, so a stored sprint (`2100-01-01`, `Sprint 01-01`) keeps its title.
fn replace_sprint_days(text: &str, today: Day) -> String {
    let mut out = text.to_owned();
    for (offset, name) in [(0, "<today>"), (1, "<tomorrow>")] {
        let day = civil_from_days(days_from_civil(today) + offset);
        let from = format!(
            "sprint:{:04}-{:02}-{:02}  Sprint {:02}-{:02}",
            day.0, day.1, day.2, day.1, day.2
        );
        out = out.replace(&from, &format!("sprint:<date>  Sprint {name}"));
    }
    out
}

/// Times, tokens and folders are different each time.
fn same_each_time(text: &str, folder: &Path, today: Day) -> String {
    let commit = Command::new("git")
        .arg("-C")
        .arg(folder.join("repository"))
        .args(["log", "-1", "--format=%h %H"])
        .output()
        .unwrap();
    let commits = String::from_utf8(commit.stdout).unwrap();
    let (commit, long) = commits.split_once(' ').unwrap();
    let long = long.trim()[..10].to_owned();
    let text = text
        .replace(&folder.display().to_string(), "{folder}")
        .replace(&long, "<commit>")
        .replace(commit.trim(), "<commit>");
    // The minutes a machine has left go on while the session runs.
    let left = |line: &str| match line.split_once(" min left") {
        Some((before, after)) => format!(
            "{} <n> min left{after}",
            before
                .trim_end_matches(|c: char| c.is_ascii_digit())
                .trim_end()
        ),
        None => line.to_owned(),
    };
    let text: String = text.split('\n').map(left).collect::<Vec<_>>().join("\n");
    let text = replace_sprint_days(&text, today);
    let chars: Vec<char> = text.chars().collect();
    let form = |at: usize, form: &str| {
        let fits = |(n, f): (usize, char)| {
            chars.get(at + n).is_some_and(|c| match f {
                '0' => c.is_ascii_digit(),
                'a' => c.is_ascii_alphanumeric(),
                f => *c == f,
            })
        };
        form.chars().enumerate().all(fits)
    };
    let (mut out, mut at) = (String::new(), 0);
    while at < chars.len() {
        let (length, words) = if form(at, "0000-00-00") {
            (10, "<date>".to_owned())
        } else if form(at, "00-00 00:00") {
            (11, "<day>".to_owned())
        } else if form(at, "00:00") {
            (5, "<time>".into())
        } else if form(at, &format!("R0000.{}", "a".repeat(24))) {
            (30, chars[at..at + 6].iter().collect::<String>() + "…")
        } else {
            (1, chars[at].to_string())
        };
        out.push_str(&words);
        at += length;
    }
    out
}

/// `commands.txt` is a session: each command with what it prints. `{R0002}` stands for the token of this run, `<<<` gives
/// the standard input, `human T0005 through` and
/// `human says T0001 …` are what the human does on the screen, `[1]` is the exit code when it is not 0. `# run <issue> <command>` leaves the report of a test run
/// which ended with 101; `# machines i-1:8` is a report with these loads,
/// after which the service looks for problems. `# index` brings the search up to date,
/// `# file <name> <words>` lies in the folder of the one who works.
///
/// Each command with a token is given without it first, where tokens lie about: it changes nothing.
#[test]
fn a_session_of_each_command() {
    let world = World::new();
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/commands.txt");
    let session = std::fs::read_to_string(&file).unwrap();
    let mut tokens: BTreeMap<String, String> = BTreeMap::new();
    let (mut seen, mut refused) = (BTreeSet::new(), BTreeSet::new());
    let mut got = String::new();
    let today = today_utc(SystemTime::now());
    for (number, line) in session.lines().enumerate() {
        if line.starts_with("# ") || line.is_empty() {
            // A blank line is a separator when a comment follows it; a blank line of a command's output (for example
            // in `pm template brief`) is in that output already and is not written twice.
            let separator = line.is_empty()
                && session
                    .lines()
                    .nth(number + 1)
                    .is_some_and(|next| next.starts_with("# "));
            if !line.is_empty() || separator {
                got.push_str(&format!("{line}\n"));
            }
            if let Some((issue, command)) =
                line.strip_prefix("# run ").and_then(|l| l.split_once(' '))
            {
                world.test_run(issue, command);
            }
            if let Some(machines) = line.strip_prefix("# machines ") {
                world.report(machines);
            }
            if let Some((name, words)) =
                line.strip_prefix("# file ").and_then(|l| l.split_once(' '))
            {
                std::fs::write(world.folder.path().join(name), words.replace("\\n", "\n")).unwrap();
            }
            if line == "# index" {
                world.service.renew_index(true).unwrap();
            }
            if let Some(name) = line.strip_prefix("# asks for a machine: ") {
                let ask = json!({ "request": format!("1-{name}"), "worktree": format!("/w/koopa-rs-{name}"), "command": "cargo test" });
                world.pool("/api/tests", ask);
            }
            continue;
        }
        let Some(line) = line.strip_prefix("$ pm ") else {
            continue; // what was printed the last time
        };
        got.push_str(&format!("$ pm {line}\n"));
        if let Some(issue) = line
            .strip_prefix("human ")
            .and_then(|l| l.strip_suffix(" through"))
        {
            world.through(issue);
            continue;
        }
        if let Some((issue, said)) = line
            .strip_prefix("human says ")
            .and_then(|l| l.split_once(' '))
        {
            world.human(
                "POST",
                &format!("/api/items/{issue}/comments"),
                json!({ "text": said.replace("\\n", "\n") }),
            );
            continue;
        }
        if let Some((channel, said)) = line
            .strip_prefix("human chats ")
            .and_then(|l| l.split_once(' '))
        {
            world.human(
                "POST",
                "/api/chat/messages",
                json!({ "channel": channel, "text": said.replace("\\n", "\n") }),
            );
            continue;
        }
        let (words, input) = line.split_once(" <<< ").unwrap_or((line, ""));
        let mut words = split(words);
        let mut name = words.clone();
        if let Some(run) = words
            .first()
            .filter(|w| *w == "-t")
            .map(|_| words[1].clone())
        {
            name.drain(..2);
            words[1] = tokens
                .get(&run)
                .unwrap_or_else(|| panic!("no token {run}: {line}"))
                .clone();
        }
        let groups = GROUPS;
        let name = name[..if groups.contains(&name[0].as_str()) {
            2
        } else {
            1
        }]
            .join(" ");
        if words[0] == "-t" {
            let before = world.last_change();
            for place in [".pm-token", "pm.token", ".pm/token", ".config/pm/token"] {
                let place: PathBuf = world.folder.path().join(place);
                std::fs::create_dir_all(place.parent().unwrap()).unwrap();
                std::fs::write(place, &words[1]).unwrap();
            }
            let mut without = world.command(&words[2..]);
            for variable in ["PM_TOKEN", "TOKEN", "PM_RUN", "CLAUDE_PM_TOKEN"] {
                without.env(variable, &words[1]);
            }
            let (code, out, err) = world.run(without, input);
            assert_eq!(
                before,
                world.last_change(),
                "{line}: changed without a token"
            );
            // A new brief is checked before any request, so without a token its format refusal is the same.
            if code == 1
                && (err.starts_with("No user: ")
                    || err.starts_with("The brief must have the six sections"))
            {
                refused.insert(name.clone());
            } else {
                // Wrong use is told before anything is sent.
                assert!(
                    code == 2 || WITHOUT_TOKEN.contains(&name.as_str()),
                    "{line}: {code} {out}{err}"
                );
            }
        }
        seen.insert(name);
        let (code, out, err) = world.pm(&words, &input.replace("\\n", "\n"));
        for word in out
            .split_whitespace()
            .filter(|w| w.len() == 30 && w.starts_with('R'))
        {
            tokens.insert(format!("{{{}}}", &word[..5]), word.to_owned());
        }
        got.push_str(&same_each_time(&format!("{out}{err}"), world.folder.path(), today));
        if code != 0 {
            got.push_str(&format!("[{code}]\n"));
        }
    }
    let all = all_commands(&world);
    assert_eq!(seen, all, "each command has to be in {}", file.display());
    let changing: BTreeSet<_> = all
        .into_iter()
        .filter(|n| !WITHOUT_TOKEN.contains(&n.as_str()))
        .collect();
    assert_eq!(
        changing.difference(&refused).collect::<Vec<_>>(),
        Vec::<&String>::new()
    );
    if std::env::var_os("PM_WRITE_SESSION").is_some() {
        std::fs::write(&file, got).unwrap();
        return;
    }
    for (n, (is, was)) in got.lines().zip(session.lines()).enumerate() {
        assert_eq!(is, was, "line {}", n + 1);
    }
    assert_eq!(got.lines().count(), session.lines().count());
}

#[test]
fn sprint_days_are_placeholders() {
    for (today, today_pair, tomorrow_pair) in [
        (
            (2027, 1, 1),
            "sprint:2027-01-01  Sprint 01-01",
            "sprint:2027-01-02  Sprint 01-02",
        ),
        (
            (2027, 12, 31),
            "sprint:2027-12-31  Sprint 12-31",
            "sprint:2028-01-01  Sprint 01-01",
        ),
        (
            (2028, 1, 1),
            "sprint:2028-01-01  Sprint 01-01",
            "sprint:2028-01-02  Sprint 01-02",
        ),
    ] {
        let text = format!("{today_pair}\n{tomorrow_pair}");
        assert_eq!(
            replace_sprint_days(&text, today),
            "sprint:<date>  Sprint <today>\nsprint:<date>  Sprint <tomorrow>",
            "{today:?}"
        );
    }
    // A stored sprint of another day keeps its title, also on a day of the same month and day.
    let stored = "sprint:2100-01-01  Sprint 01-01 · 目标：Threads run";
    for today in [(2027, 1, 1), (2027, 1, 2), (2028, 1, 1)] {
        let out = replace_sprint_days(stored, today);
        assert!(
            out.contains("sprint:2100-01-01  Sprint 01-01"),
            "{today:?}: {out}"
        );
    }
}

#[test]
fn chat_inbox_read_marked_and_brief_json() {
    let world = World::new();
    let hello = world.done("hello pm");
    let pm = hello.split_whitespace().last().unwrap().to_owned();
    world.human("POST", "/api/items", json!({ "title": "Chat", "template": "tool", "brief": "x" }));
    world.human("PATCH", "/api/items/T0001", json!({ "version": 1, "estimate_h": 4 }));
    let out = world.done(&format!("-t {pm} dispatch T0001-1 --user designer-a"));
    let member = token_of(&out);
    let get = |token: &str, path: &str| -> Value {
        world.request("GET", path, &format!("Authorization: Bearer {token}\r\n"), json!({}))
    };
    // A root, a reply of the member (following the thread), then a human reply.
    let root = world.human("POST", "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "root" }))["key"].as_str().unwrap().to_owned();
    let out = world.done(&format!("-t {member} chat reply {root} \"member reply\""));
    let member_reply = out.split_whitespace().next().unwrap().to_owned();
    assert!(member_reply.starts_with('m'), "{out}");
    let r2 = world.human("POST", "/api/chat/messages", json!({ "thread": root, "text": "human reply" }))["key"].as_str().unwrap().to_owned();
    let before = get(&member, "/api/chat/unread");
    assert_eq!(before["total"], 2, "{before}");
    let thread_before = get(&member, &format!("/api/chat/messages/{root}"));
    assert_eq!(thread_before["root"]["replies"]["unread"], 1, "{thread_before}");
    // Reading a reply key moves the root thread cursor up to it: the reply is read, the root stays unread.
    let marked = world.done(&format!("-t {member} chat read {r2}"));
    assert_eq!(marked.trim(), "marked 1");
    let after = get(&member, "/api/chat/unread");
    assert_eq!(after["total"], 1, "{after}");
    let thread_after = get(&member, &format!("/api/chat/messages/{root}"));
    assert_eq!(thread_after["root"]["replies"]["unread"], 0, "{thread_after}");
    assert_eq!(thread_after["root"]["replies"]["following"], true, "{thread_after}");
    let marked = world.done(&format!("-t {member} chat read"));
    assert_eq!(marked.trim(), "marked 1");
    // Nine unread messages: inbox shows 8 then more; brief JSON has chat; read marks 9; brief then has no chat.
    for i in 0..9 {
        world.human("POST", "/api/chat/messages", json!({ "channel": "issue:T0001", "text": format!("unread {i}") }));
    }
    assert_eq!(get(&member, "/api/chat/unread")["total"], 9);
    let inbox = world.done(&format!("-t {member} chat inbox"));
    assert_eq!(inbox.lines().filter(|l| l.starts_with('m')).count(), 8, "{inbox}");
    assert!(inbox.contains("… and 1 more: pm chat read"), "{inbox}");
    let brief: Value = serde_json::from_str(&world.done(&format!("-t {member} brief --json"))).unwrap();
    assert_eq!(brief["chat_unread"], 9, "{brief}");
    assert_eq!(brief["chat"]["unread"], 9, "{brief}");
    assert_eq!(brief["chat"]["count"], 9, "{brief}");
    assert_eq!(brief["chat"]["more"], true, "{brief}");
    assert_eq!(brief["chat"]["messages"].as_array().unwrap().len(), 8, "{brief}");
    let text = world.done(&format!("-t {member} brief"));
    assert!(text.contains("## 聊天 (unread 9)"), "{text}");
    assert!(text.contains("… and 1 more: pm chat read"), "{text}");
    assert_eq!(world.done(&format!("-t {member} chat read")).trim(), "marked 9");
    let brief: Value = serde_json::from_str(&world.done(&format!("-t {member} brief --json"))).unwrap();
    assert_eq!(brief["chat_unread"], 0, "{brief}");
    assert!(brief.get("chat").is_none(), "{brief}");
    let text = world.done(&format!("-t {member} brief"));
    assert!(!text.contains("## 聊天"), "{text}");
    // list --all; a human chat word not heard shows a CHAT line of wake; claim takes no --how.
    let all = world.done(&format!("-t {pm} chat list --all"));
    assert!(all.contains("issue:T0001"), "{all}");
    world.human("POST", "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "from the human" }));
    let wake = world.done(&format!("-t {pm} wake"));
    assert!(wake.lines().any(|l| l.starts_with("CHAT ") && l.contains("from the user in #T0001")), "{wake}");
    let (code, _, _) = world.pm(&split(&format!("-t {pm} chat claim designer-a --how wake")), "");
    assert_eq!(code, 2);
}

#[test]
fn a_check_refuses_what_a_push_would_and_only_that() {
    let world = World::new();
    let hello = world.done("hello pm");
    let pm = hello.split_whitespace().last().unwrap();
    let skip = |task: &str| {
        world.human(
            "POST",
            &format!("/api/tasks/{task}/skip"),
            json!({ "why": "a" }),
        )
    };
    for issue in ["T0001", "T0002"] {
        world.done(&format!("-t {pm} new Threads --template tool --brief \"{}\"", six_sections()));
        world.through(issue);
        world.done(&format!("-t {pm} joined {issue} abc"));
    }
    // The same answer: refused for the same reasons, or not at all.
    let both = |confirm: &str, refused: &str| {
        let (checked, out, _) = world.pm(&split(&format!("check B001 --push {confirm}")), "");
        let before = world.last_change();
        let (pushed, done, err) = world.pm(
            &split(&format!(
                "-t {pm} delivery push B001 --commit def {confirm}"
            )),
            "",
        );
        assert_eq!(
            (checked, pushed),
            if refused.is_empty() { (0, 0) } else { (1, 1) },
            "{refused}: {out}{done}{err}"
        );
        if refused.is_empty() {
            assert_eq!(
                (out.as_str(), done.as_str()),
                ("B001 can be pushed.\n", "B001 is pushed, done: T0002\n")
            );
        } else {
            assert!(err.contains(refused), "{refused}: {err}");
            // A delivery which is not there cannot be checked either: it says so itself.
            assert!(out.is_empty() == (refused == "There is no"), "{out}");
            assert!(
                out.is_empty() || out == format!("The push would be refused: {err}"),
                "{out}{err}"
            );
            assert_eq!(before, world.last_change());
        }
    };
    let points = "--confirm docs-read --confirm precheck-clean";
    both(points, "There is no");
    world.done(&format!("-t {pm} delivery open"));
    both(points, "B001-1 itdesign is todo");
    skip("B001-1");
    both(points, "B001-2 merge is todo");
    ["B001-2", "B001-3", "B001-4"]
        .into_iter()
        .for_each(|t| drop(skip(t)));
    both("", "docs-read");
    both("--confirm docs-read", "precheck-clean");
    // A part which was cut from an issue and is still open stops nothing (`core/tests/change.rs`); nor does it here.
    world.done(&format!("-t {pm} new Rest --template tool --parent T0002"));
    world.done(&format!(
        "-t {pm} delivery remove B001 T0001 --red a --cause b --repeat c"
    ));
    both(points, "");
    both(points, "B001 is pushed");
}

#[test]
fn without_an_answer_it_ends_with_3() {
    let mut world = World::silent();
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    world.address = socket.local_addr().unwrap().to_string();
    drop(socket);
    for line in ["wake", "-t R0001.x log a", "list --json"] {
        let (code, out, err) = world.pm(&split(&format!("--patience 0 {line}")), "");
        assert_eq!((code, out.as_str()), (3, ""), "{line}");
        assert!(
            err.starts_with("The service does not answer (") && err.lines().count() == 1,
            "{err}"
        );
    }
    // It comes back while a command waits: the change is made, once.
    let child = world
        .command(&split("hello pm"))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(700));
    serve(
        TcpListener::bind(&world.address).unwrap(),
        world.service.clone(),
    );
    assert!(child.wait_with_output().unwrap().status.success());
    let history = world.done("history pm");
    assert_eq!(
        history.lines().filter(|l| l.contains(" hello ")).count(),
        1,
        "{history}"
    );
}

#[test]
fn wrong_use_ends_with_2() {
    let world = World::new();
    let token = world.done("hello pm");
    let token = token.split_whitespace().last().unwrap();
    for line in [
        "",
        "nothing",
        "first T0001",
        "machine drain i-1",
        "machine propose down --why a",
        "log",
        "hello java-a",
        "set T0001 size",
        "skip T0001 --why a",
        "sprint reached 2100-01-01 perhaps",
    ] {
        let (code, _, err) = world.pm(&split(&format!("-t {token} {line}")), "");
        assert_eq!((code, err.is_empty()), (2, false), "{line}: {err}");
    }
}

/// A whole request: what its head says of its length, however slowly it comes.
fn request_of(from: &mut std::net::TcpStream) -> Vec<u8> {
    let (mut request, mut some) = (Vec::new(), [0; 4096]);
    loop {
        let words = String::from_utf8_lossy(&request).to_ascii_lowercase();
        if let Some((head, _)) = words.split_once("\r\n\r\n") {
            let length = head.lines().find_map(|l| l.strip_prefix("content-length:"));
            let length = length.map_or(0, |l| l.trim().parse::<usize>().unwrap());
            if request.len() >= head.len() + 4 + length {
                return request;
            }
        }
        match from.read(&mut some).unwrap() {
            0 => return request,
            n => request.extend(&some[..n]),
        }
    }
}

/// Stands between the program and the service: hands each request on. `answers`: how many of the first answers are lost. The
/// number grows with each answer of the service.
fn losing(world: &World, answers: usize) -> (String, Arc<AtomicUsize>) {
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    let (address, to) = (
        socket.local_addr().unwrap().to_string(),
        world.address.clone(),
    );
    let answered = Arc::new(AtomicUsize::new(0));
    let came = answered.clone();
    std::thread::spawn(move || {
        for (n, from) in socket.incoming().flatten().enumerate() {
            let mut from = from;
            let request = request_of(&mut from);
            let mut service = std::net::TcpStream::connect(&to).unwrap();
            service.write_all(&request).unwrap();
            let mut answer = Vec::new();
            service.read_to_end(&mut answer).unwrap();
            came.fetch_add(1, Ordering::SeqCst);
            if n >= answers {
                let _ = from.write_all(&answer); // it can have given up
            }
        }
    });
    (address, answered)
}

#[test]
fn a_lost_answer_is_told_and_nothing_is_done_twice() {
    let world = World::new();
    let at = |address: String, line: &str| {
        let command = world.base_command(&address, &split(line));
        world.run(command, "")
    };
    // The program asks again by itself; the token was in the answer which was lost.
    let (code, out, err) = at(losing(&world, 1).0, "hello pm");
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert_eq!(
        err,
        "You are registered as run R0001, but the answer with its token was lost, and it is given only once. Register again, in the place of R0001: pm hello pm --take-over\n"
    );
    let hello = world.done("hello pm --take-over");
    let pm = hello.split_whitespace().last().unwrap();
    // It gives up, and is given again by hand with the key it named.
    for (line, count) in [
        ("new Threads --template tool", "find Threads"),
        ("comment T0001 seen", "comments T0001"),
    ] {
        let line = format!("-t {pm} --patience 0 {line}");
        let (address, answered) = losing(&world, 9);
        let (code, _, err) = at(address, &line);
        assert_eq!(code, 3, "{err}");
        // It gives up after a second; the service can need longer.
        let begun = std::time::Instant::now();
        while answered.load(Ordering::SeqCst) == 0 {
            assert!(begun.elapsed() < Duration::from_secs(60));
            std::thread::sleep(Duration::from_millis(20));
        }
        let key = err
            .split_once("--key ")
            .unwrap()
            .1
            .split(':')
            .next()
            .unwrap();
        let before = world.last_change();
        world.done(&format!("{line} --key {key}"));
        assert_eq!(before, world.last_change(), "{line}");
        let lines = world.done(count);
        assert_eq!(
            lines
                .lines()
                .filter(|l| l.contains("Threads") || l.contains("seen"))
                .count(),
            1,
            "{lines}"
        );
    }
    let (code, _, err) = world.pm(&split("--key a-b wake"), "");
    assert_eq!(
        (code, err.as_str()),
        (2, "a-b is no key which a command named.\n")
    );
}

#[test]
fn a_service_which_says_nothing_is_away() {
    let mut world = World::silent();
    let socket = TcpListener::bind("127.0.0.1:0").unwrap(); // takes connections and never answers
    world.address = socket.local_addr().unwrap().to_string();
    let begun = std::time::Instant::now();
    let (code, _, err) = world.pm(&split("--patience 1 wake"), "");
    assert_eq!(code, 3, "{err}");
    assert!(
        err.contains("Try again.") && begun.elapsed() < Duration::from_secs(20),
        "{err}"
    );
}

/// An answer to an agent costs at most 2.5 KB, however much there is.
#[test]
fn few_lines_of_many_hits() {
    let world = World::new();
    let docs = world.folder.path().join("repository/docs");
    for n in 0..200 {
        let line = "增量编译的缓存放在哪里 ".repeat(40);
        let doc = format!("# {n} {}\n## 缓存\n{line}T0001\n", "很长的标题".repeat(30));
        std::fs::write(docs.join(format!("{n}.md")), doc).unwrap();
    }
    git(&world.folder.path().join("repository"), &["add", "."]);
    git(
        &world.folder.path().join("repository"),
        &["commit", "-qm", "b"],
    );
    world.service.renew_index(true).unwrap();
    let found = world.done("find 缓存");
    assert!(
        found.len() <= 2500 && found.lines().count() > 6,
        "{}: {found}",
        found.len()
    );
    assert!(
        found
            .lines()
            .last()
            .unwrap()
            .contains("more; of all: page 201"),
        "{found}"
    );
    assert!(world.done("find 缓存 --all").lines().count() > 390);
    // Of a page nothing but its headings, unless more is asked for.
    let page = world.done("page docs/7.md");
    assert!(
        !page.contains("增量编译") && page.contains("缓存"),
        "{page}"
    );
    assert!(world.done("page docs/7.md --all").contains("增量编译"));
}

/// C23: `pm template load` prints a roles drift as the message and the other details with two spaces, exits 1, and stores
/// nothing of the roles item; with `--json` the refusal stands on stdout too.
#[test]
fn template_load_prints_a_roles_drift_and_succeeds_after() {
    let world = World::new();
    let hello = world.done("hello pm");
    let token = hello.split_whitespace().last().unwrap().to_owned();
    let repository = world.folder.path().join("repository");
    let agents = repository.join(".claude/agents");
    let file = agents.join("runtime-engineer.md");
    let original = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    std::fs::write(
        agents.join("foo.md"),
        "---\nname: foo\ndescription: x\n---\n",
    )
    .unwrap();
    git(&repository, &["add", "-A"]);
    git(&repository, &["commit", "-qm", "drift"]);
    let before = world.last_change();
    let words = split(&format!("-t {token} template load"));
    let (code, out, err) = world.pm(&words, "");
    let details = [
        ".claude/agents/foo.md: this agent belongs to no role in roles.toml",
        "tools/pm/roles.toml line 57: runtime-engineer runs as runtime-engineer, but .claude/agents/runtime-engineer.md is not there",
    ];
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out, "");
    assert_eq!(err, format!("{}\n  {}\n", details[0], details[1]));
    assert_eq!(world.last_change(), before, "nothing of the roles item stored");

    let json_words = split(&format!("-t {token} --json template load"));
    let (code, out, err) = world.pm(&json_words, "");
    assert_eq!(code, 1);
    let refusal: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(refusal["error"], "bad_request");
    assert_eq!(refusal["message"], details[0]);
    assert_eq!(refusal["details"], json!(details));
    assert_eq!(err, format!("{}\n  {}\n", details[0], details[1]));
    assert_eq!(world.last_change(), before);

    std::fs::write(&file, original).unwrap();
    std::fs::remove_file(agents.join("foo.md")).unwrap();
    git(&repository, &["add", "-A"]);
    git(&repository, &["commit", "-qm", "good"]);
    let (code, out, err) = world.pm(&words, "");
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.starts_with("from main: roles, private-words,"),
        "{out}"
    );
}

/// C15: `pm person show` prints the agent type right after the first line, `（内置）` for a built-in; `pm team` has none.
#[test]
fn person_show_prints_the_agent_type() {
    let world = World::new();
    let (code, out, err) = world.pm(&split("person show helper-a"), "");
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.lines().nth(1) == Some("  agent general-purpose（内置）"),
        "{out}"
    );
    let (_, out, _) = world.pm(&split("person show java-a"), "");
    assert_eq!(out.lines().nth(1), Some("  agent java-engineer"), "{out}");
    let (_, out, _) = world.pm(&split("person show human"), "");
    assert!(!out.contains("agent "), "{out}");
    let (_, out, _) = world.pm(&split("team --all"), "");
    assert!(!out.contains("agent "), "{out}");
}

/// Bytes come and go as they are, and nothing on the disk is written over.
#[test]
fn a_file_there_and_back() {
    let world = World::new();
    world.done("hello pm");
    let token = std::cell::RefCell::new(String::new());
    let (_, out, _) = world.pm(&split("hello pm --take-over --json"), "");
    *token.borrow_mut() = serde_json::from_str::<Value>(&out).unwrap()["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let pm = |line: &str| {
        let line = format!("-t {} {line}", token.borrow());
        world.pm(&split(&line), "")
    };
    assert_eq!(pm(&format!("new Threads --brief \"{}\"", six_sections())).0, 0);
    let at = |name: &str| world.folder.path().join(name);
    let bytes = b"\x93\xfa\x96\x7b \r\n".repeat(300_000);
    std::fs::write(at("sjis.log"), &bytes).unwrap();
    let (code, out, err) = pm("file add sjis.log --at T0001");
    assert_eq!(
        (code, out.as_str()),
        (0, "D0001 log sjis.log at T0001\n"),
        "{err}"
    );
    assert_eq!(pm("file get D0001 --to back.log").0, 0);
    assert!(std::fs::read(at("back.log")).unwrap() == bytes);
    let (code, _, err) = pm("file get D0001 --to back.log");
    assert!(code == 1 && err.contains("exists"), "{err}");
    // Of a long text the end, unless more is asked for.
    let long: String = (1..=1000).map(|n| format!("line {n}\n")).collect();
    std::fs::write(at("long.log"), &long).unwrap();
    assert_eq!(pm("file add long.log --at T0001").0, 0);
    let few = pm("file get D0002").1;
    assert!(few.starts_with("… 800 lines before these") && few.ends_with("line 1000\n"));
    assert_eq!(few.lines().count(), 201);
    assert_eq!(pm("file get D0002 --all").1, long);
    assert_eq!(pm("file get D0002 --lines 3-4").1, "line 3\nline 4\n");
    assert_eq!(pm("file get D0002 --lines -1").1, "line 1000\n");
    // A picture is only written into a file.
    std::fs::write(at("a.png"), b"\x89PNG\r\n\x1a\nx").unwrap();
    let out = pm("file add a.png --at T0001").1;
    assert!(
        out.contains("D0003 picture") && out.contains("not looked through"),
        "{out}"
    );
    assert_eq!(pm("file get D0003").0, 2);
    std::fs::write(at("a.bin"), b"x").unwrap();
    assert_eq!(pm("file add a.bin --at T0001").0, 2);
    assert_eq!(pm("file add none.log --at T0001").0, 2);
}

const BRIEF_MESSAGE: &str = "The brief must have the six sections, in this order: 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界.";
const BRIEF_REMEDY: &str = "Write it like this: pm template brief";
const BRIEF_HEADINGS: [&str; 6] = ["背景", "作业内容", "参考资料·输入", "完成·交付条件", "成果物·输出", "边界"];

/// One content line `x` per section, in template order, without one left out.
fn without_section(name: &str) -> String {
    BRIEF_HEADINGS
        .iter()
        .filter(|n| **n != name)
        .map(|n| format!("### {n}\nx\n"))
        .collect()
}

fn brief_lines_of(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|p| (*p).to_owned()).collect()
}

/// The lines of a `pm brief` or `pm show` answer under `## Brief (version N)` up to the first line which is neither
/// indented nor a `### ` heading (the next part of the answer).
fn brief_block(out: &str) -> Vec<String> {
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("## Brief (version "))
        .unwrap_or_else(|| panic!("no Brief block in: {out}"));
    let end = lines[at + 1..]
        .iter()
        .position(|l| !(l.starts_with("  ") || l.starts_with("### ")))
        .map_or(lines.len(), |i| at + 1 + i);
    lines[at..end].iter().map(|l| (*l).to_owned()).collect()
}

fn brief_details(problems: &[&str]) -> Vec<String> {
    problems
        .iter()
        .map(|p| (*p).to_owned())
        .chain([BRIEF_REMEDY.to_owned()])
        .collect()
}

fn refusal_lines(details: &[String]) -> String {
    let mut out = format!("{BRIEF_MESSAGE}\n");
    for detail in details {
        out.push_str(&format!("  {detail}\n"));
    }
    out
}

/// BR-019, BR-020: `pm template brief` prints the template without a token and without the service.
#[test]
fn template_brief_prints_the_template_without_token_or_service() {
    let mut world = World::silent();
    let socket = TcpListener::bind("127.0.0.1:0").unwrap(); // takes connections and never answers
    world.address = socket.local_addr().unwrap().to_string();
    let template = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("brief-template.md"),
    )
    .unwrap();
    assert_eq!(template.lines().count(), 17);
    let begun = std::time::Instant::now();
    let (code, out, err) = world.pm(&split("--patience 1 template brief"), "");
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(out, template, "BR-019");
    let (code, out, err) = world.pm(&split("--patience 1 template brief --json"), "");
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(answer["sections"], json!(BRIEF_HEADINGS), "BR-020");
    assert_eq!(answer["template"], template);
    assert!(begun.elapsed() < Duration::from_secs(10), "it waited on the service");
}

/// BR-005 to BR-017 and BR-035: a new brief without the six sections is refused before any request, with the details
/// in the order of DESIGN.md 5.1, as lines and with `--json`; nothing is made.
#[test]
fn new_brief_refusals_list_each_problem_in_order() {
    let world = World::new();
    let hello = world.done("hello pm");
    let pm = hello.split_whitespace().last().unwrap().to_owned();
    let template = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("brief-template.md"),
    )
    .unwrap();
    let valid = six_sections();
    let swap = format!(
        "### 作业内容\nwork\n### 背景\nwhy\n{}",
        BRIEF_HEADINGS[2..]
            .iter()
            .map(|n| format!("### {n}\nx\n"))
            .collect::<String>()
    );
    let all_missing = [
        "missing 背景",
        "missing 作业内容",
        "missing 参考资料·输入",
        "missing 完成·交付条件",
        "missing 成果物·输出",
        "missing 边界",
    ];
    let mut with_before = vec!["text before 背景: line 1"];
    with_before.extend(all_missing);
    let cases: Vec<(&str, String, Vec<&str>)> = vec![
        (
            "BR-005",
            template,
            vec![
                "empty 背景",
                "empty 作业内容",
                "empty 参考资料·输入",
                "empty 完成·交付条件",
                "empty 成果物·输出",
                "empty 边界",
            ],
        ),
        ("BR-006", "a".into(), with_before.clone()),
        ("BR-007", String::new(), all_missing.to_vec()),
        ("BR-008", without_section("边界"), vec!["missing 边界"]),
        ("BR-009", valid.replace("work\n", "\n"), vec!["empty 作业内容"]),
        (
            "BR-010",
            valid.replace("work\n", "<!-- todo -->\n"),
            vec!["empty 作业内容"],
        ),
        (
            "BR-011",
            valid.replace(
                "### 作业内容\nwork\n",
                "### 作业内容\nwork\n### 作业内容\nmore\n",
            ),
            vec!["twice 作业内容"],
        ),
        ("BR-012", swap, vec!["out of order 背景"]),
        (
            "BR-013",
            format!("{valid}### 计划\nx\n"),
            vec!["unknown heading ### 计划"],
        ),
        (
            "BR-014",
            valid.replace("work\n", "work\n## 备注\n"),
            vec!["unknown heading ## 备注"],
        ),
        ("BR-015", format!("前言\n{valid}"), vec!["text before 背景: line 1"]),
        (
            "BR-017",
            "note\n### 背景\nwhy\n## x\ny\n".into(),
            vec![
                "text before 背景: line 1",
                "unknown heading ## x",
                "missing 作业内容",
                "missing 参考资料·输入",
                "missing 完成·交付条件",
                "missing 成果物·输出",
                "missing 边界",
            ],
        ),
        (
            "BR-035",
            valid.replace("work\n", "work\n```\n## 备注\n```\n"),
            vec!["unknown heading ## 备注"],
        ),
    ];
    for (case, text, problems) in &cases {
        let before = world.last_change();
        let (code, out, err) =
            world.pm(&split(&format!("-t {pm} new {case} --template tool --brief -")), text);
        let details = brief_details(problems);
        assert_eq!(code, 1, "{case}: {out}{err}");
        assert_eq!(out, "", "{case}: {out}");
        assert_eq!(err, refusal_lines(&details), "{case}");
        assert_eq!(before, world.last_change(), "{case}: it changed something");
    }
    // BR-006 with --json: the refusal JSON on stdout and the same lines on stderr.
    let (code, out, err) = world.pm(
        &split(&format!("-t {pm} --json new JsonBad --template tool --brief -")),
        "a",
    );
    let details = brief_details(&with_before);
    assert_eq!(code, 1, "{out}{err}");
    let refusal: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(refusal["error"], "bad_request");
    assert_eq!(refusal["message"], BRIEF_MESSAGE);
    assert_eq!(refusal["details"], json!(details));
    assert_eq!(err, refusal_lines(&details));
}

/// BR-001 to BR-004, BR-016 and BR-036: a brief in the six sections is stored as sent, with no warning line; a new
/// issue without a brief warns (BR-018); an unknown template keeps the server's refusal and warns nothing (BR-037).
#[test]
fn new_brief_in_six_sections_is_stored_and_no_brief_warns() {
    let world = World::new();
    let hello = world.done("hello pm");
    let pm = hello.split_whitespace().last().unwrap().to_owned();
    let valid = six_sections();
    let cases = [
        ("BR-001", valid.clone()),
        (
            "BR-002",
            "### 背景\nwhy\n### 作业内容\nwork\n### 参考资料·输入\n不适用：无 COBOL 页面\n### 完成·交付条件\n不适用：工具任务\n### 成果物·输出\nfiles\n### 边界\n无\n".into(),
        ),
        ("BR-003", valid.replace("### 背景\n", "### 背景  \r\n")),
        ("BR-004", valid.replace("work\n", "work\n#### note\n")),
        ("BR-016", format!("\n\n{valid}")),
        ("BR-036", valid.replace("work\n", "work\n  ## indented\n")),
    ];
    for (case, text) in &cases {
        let before = world.last_change();
        let (code, out, err) = world.pm(
            &split(&format!("-t {pm} new Title{case} --template tool --brief -")),
            text,
        );
        assert_eq!(code, 0, "{case}: {out}{err}");
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 1, "{case}: no warning line expected: {out}");
        let id = lines[0].split_whitespace().next().unwrap().to_owned();
        assert_eq!(lines[0], format!("{id} Title{case}"), "{case}");
        assert_eq!(err, "", "{case}");
        assert!(world.last_change() > before, "{case}");
        let shown: Value = serde_json::from_str(&world.done(&format!("show {id} --json"))).unwrap();
        assert_eq!(shown["sections"][0]["name"], "Brief", "{case}");
        assert_eq!(shown["sections"][0]["text"], text.as_str(), "{case}: stored as sent");
    }
    // BR-018: without --brief the issue is made, with the warning line after its line; --json has no warning.
    let out = world.done(&format!("-t {pm} new NoBrief --template tool"));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    let id = lines[0].split_whitespace().next().unwrap();
    assert_eq!(lines[0], format!("{id} NoBrief"));
    assert_eq!(
        lines[1],
        format!("  ! no brief: pm result --item {id} --section Brief - (pm template brief)"),
        "BR-018"
    );
    let json_out = world.done(&format!("-t {pm} --json new NoBriefJson --template tool"));
    assert!(!json_out.contains("no brief"), "{json_out}");
    let answer: Value = serde_json::from_str(&json_out).unwrap();
    assert!(
        answer["id"].as_str().is_some_and(|id| id.starts_with('T')),
        "{json_out}"
    );
    // BR-037: an unknown template keeps the server's refusal; no warning line, nothing made.
    let before = world.last_change();
    let (code, out, err) = world.pm(&split(&format!("-t {pm} new Nothing --template nothing")), "");
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(
        err,
        "There is no template nothing. There are: audit, delivery, docs, ops, software, sprint, tool.\n"
    );
    assert_eq!(before, world.last_change());
}

/// BR-021, BR-022, BR-023 and BR-024: `pm result --section Brief` checks the text at the CLI before anything else;
/// append of Brief is wrong use; a valid brief by the PM makes version 2, while a member's format refusal comes
/// before the service's permission refusal with a well-formed text.
#[test]
fn result_brief_checks_the_text_and_refuses_append() {
    let world = World::new();
    let hello = world.done("hello pm");
    let pm = hello.split_whitespace().last().unwrap().to_owned();
    let (code, out, err) = world.pm(
        &split(&format!("-t {pm} new Threads --template tool --brief -")),
        &six_sections(),
    );
    assert_eq!(code, 0, "{out}{err}");
    let issue = out.split_whitespace().next().unwrap().to_owned();
    // BR-024: --append --section Brief is wrong use, nothing read or sent (with and without --item).
    let before = world.last_change();
    for line in [
        format!("-t {pm} result --append --section Brief x"),
        format!("-t {pm} result --append --section Brief x --item {issue}"),
    ] {
        let (code, out, err) = world.pm(&split(&line), "");
        assert_eq!((code, out.as_str()), (2, ""), "{line}: {err}");
        assert_eq!(
            err,
            "The brief is written whole: pm result --item <issue> --section Brief -\n"
        );
    }
    assert_eq!(before, world.last_change());
    // BR-022: a malformed brief is refused at the CLI with its details; nothing changed.
    let details = brief_details(&[
        "text before 背景: line 1",
        "missing 背景",
        "missing 作业内容",
        "missing 参考资料·输入",
        "missing 完成·交付条件",
        "missing 成果物·输出",
        "missing 边界",
    ]);
    let (code, out, err) = world.pm(
        &split(&format!("-t {pm} result --item {issue} --section Brief a")),
        "",
    );
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(err, refusal_lines(&details));
    assert_eq!(before, world.last_change());
    let (code, out, err) = world.pm(
        &split(&format!("-t {pm} --json result --item {issue} --section Brief a")),
        "",
    );
    assert_eq!(code, 1);
    let refusal: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(refusal["message"], BRIEF_MESSAGE);
    assert_eq!(refusal["details"], json!(details));
    assert_eq!(err, refusal_lines(&details));
    assert_eq!(before, world.last_change());
    // BR-021: a valid brief by the PM over the first one makes version 2.
    let second = six_sections().replace("refs\n", "refs 2\n");
    let (code, out, err) = world.pm(
        &split(&format!("-t {pm} result --item {issue} --section Brief --version 1 -")),
        &second,
    );
    let want = format!("Brief of {issue}: version 2\n");
    assert_eq!((code, out.as_str(), err.as_str()), (0, want.as_str(), ""));
    // BR-023: a member with a well-formed brief is refused by the service; a malformed one by the CLI.
    world.done(&format!("-t {pm} set {issue} estimate_h=4"));
    let member = token_of(&world.done(&format!("-t {pm} dispatch {issue}-1 --role internal-designer")));
    let before = world.last_change();
    let (code, out, err) = world.pm(
        &split(&format!("-t {member} result --item {issue} --section Brief -")),
        &six_sections(),
    );
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(
        err,
        "designer-a (internal-designer) may not create issues or change their fields, dependencies, claims or brief: the PM does. Write what is needed: pm comment \"…\".\n"
    );
    assert_eq!(before, world.last_change());
    let (code, out, err) = world.pm(
        &split(&format!("-t {member} result --item {issue} --section Brief a")),
        "",
    );
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(err, refusal_lines(&details));
    // A look-alike: --append on the Result section is unchanged.
    assert_eq!(world.pm(&split(&format!("-t {pm} result --item {issue} first")), "").0, 0);
    let want = format!("Result of {issue}: version 2\n");
    let out = world.done(&format!("-t {pm} result --item {issue} more --append"));
    assert_eq!(out, want);
}

/// BR-038, BR-039: without --item a malformed brief and an appended brief are refused before GET /api/me: against a
/// socket which never answers and `--patience 1` they end with 1 and 2, not 3.
#[test]
fn result_brief_refusals_happen_before_any_request() {
    let mut world = World::silent();
    let socket = TcpListener::bind("127.0.0.1:0").unwrap(); // takes connections and never answers
    world.address = socket.local_addr().unwrap().to_string();
    let begun = std::time::Instant::now();
    let (code, out, err) =
        world.pm(&split("-t R0001.x --patience 1 result --section Brief a"), "");
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert_eq!(
        err,
        refusal_lines(&brief_details(&[
            "text before 背景: line 1",
            "missing 背景",
            "missing 作业内容",
            "missing 参考资料·输入",
            "missing 完成·交付条件",
            "missing 成果物·输出",
            "missing 边界",
        ]))
    );
    let (code, out, err) = world.pm(
        &split("-t R0001.x --patience 1 result --append --section Brief x"),
        "",
    );
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert_eq!(
        err,
        "The brief is written whole: pm result --item <issue> --section Brief -\n"
    );
    assert!(begun.elapsed() < Duration::from_secs(10), "it waited on the service");
}

/// BR-025 to BR-031 and BR-034: a fixed-form brief is shown whole with its headings at column 0 and its content
/// indented, flagged when incomplete or with an unknown heading, by `pm brief` and `pm show`; an old brief is
/// unchanged.
#[test]
fn fixed_brief_is_rendered_whole_and_flagged() {
    let world = World::new();
    let hello = world.done("hello pm");
    let pm = hello.split_whitespace().last().unwrap().to_owned();
    // Seven briefs, each at an issue of its own: more designers than the three of the test roster.
    for (id, name) in [("designer-d", "设计师丁"), ("designer-e", "设计师戊"), ("designer-f", "设计师己"), ("designer-g", "设计师庚"), ("designer-h", "设计师辛")] {
        world.done(&format!("-t {pm} person add {id} --name {name} --role internal-designer --why \"brief test\""));
    }
    let create = |brief: &str| -> String {
        world.human(
            "POST",
            "/api/items",
            json!({ "title": "T", "template": "tool", "brief": brief }),
        )["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let author = |id: &str| -> String {
        world.done(&format!("-t {pm} set {id} estimate_h=4"));
        token_of(&world.done(&format!("-t {pm} dispatch {id}-1 --role internal-designer")))
    };
    // BR-025: a valid fixed brief shows its headings at column 0 and its content with two spaces.
    let short = create(&six_sections());
    let out = world.done(&format!("-t {} brief", author(&short)));
    assert_eq!(
        brief_block(&out),
        brief_lines_of(&[
            "## Brief (version 1)",
            "### 背景",
            "  why",
            "### 作业内容",
            "  work",
            "### 参考资料·输入",
            "  refs",
            "### 完成·交付条件",
            "  done",
            "### 成果物·输出",
            "  out",
            "### 边界",
            "  edge",
        ]),
        "BR-025"
    );
    // BR-026: a fixed brief over 16 lines is whole, also with --all.
    let long: String = BRIEF_HEADINGS
        .iter()
        .map(|n| format!("### {n}\nline one\nline two\nline three\n"))
        .collect();
    let long_id = create(&long);
    let token = author(&long_id);
    let out = world.done(&format!("-t {token} brief"));
    let mut want = vec!["## Brief (version 1)".to_owned()];
    for name in BRIEF_HEADINGS {
        want.push(format!("### {name}"));
        want.extend(brief_lines_of(&["  line one", "  line two", "  line three"]));
    }
    assert_eq!(brief_block(&out), want, "BR-026");
    assert!(!out.contains("more lines"), "{out}");
    let all = world.done(&format!("-t {token} brief --all"));
    assert_eq!(brief_block(&all), want, "BR-026 --all");
    // BR-027: an old brief over 16 lines keeps the 16-line cut and its more line; --all is whole; no flag.
    let old: String = (1..=19).map(|n| format!("line {n}\n")).collect();
    let old_id = create(old.trim_end());
    let token = author(&old_id);
    let out = world.done(&format!("-t {token} brief"));
    let mut want = vec!["## Brief (version 1)".to_owned()];
    want.extend((1..=16).map(|n| format!("  line {n}")));
    want.push("  … 3 more lines".into());
    assert_eq!(brief_block(&out), want, "BR-027");
    assert!(!out.contains("! brief:"), "{out}");
    let all = world.done(&format!("-t {token} brief --all"));
    let mut whole = vec!["## Brief (version 1)".to_owned()];
    whole.extend((1..=19).map(|n| format!("  line {n}")));
    assert_eq!(brief_block(&all), whole, "BR-027 --all");
    // BR-028: an old brief with a `## Notes` line is indented as before, not a fixed heading.
    let notes_id = create("x\n## Notes\ny");
    let out = world.done(&format!("-t {} brief", author(&notes_id)));
    assert_eq!(
        brief_block(&out),
        brief_lines_of(&["## Brief (version 1)", "  x", "  ## Notes", "  y"]),
        "BR-028"
    );
    // BR-029: a fixed brief with an empty section, written by the page, is flagged before its lines.
    let page_id = create("");
    let page_brief = six_sections().replace("work\n", "\n");
    world.human(
        "PUT",
        &format!("/api/items/{page_id}/sections/Brief"),
        json!({ "text": page_brief }),
    );
    let token = author(&page_id);
    let page_out = world.done(&format!("-t {token} brief"));
    let want = brief_lines_of(&[
        "## Brief (version 1)",
        "  ! brief: empty 作业内容",
        "### 背景",
        "  why",
        "### 作业内容",
        "### 参考资料·输入",
        "  refs",
        "### 完成·交付条件",
        "  done",
        "### 成果物·输出",
        "  out",
        "### 边界",
        "  edge",
    ]);
    assert_eq!(brief_block(&page_out), want, "BR-029");
    // BR-030: an unknown heading is flagged and shown with the other headings.
    let unknown_id = create(&six_sections().replace("work\n", "work\n### 计划\nx\n"));
    let out = world.done(&format!("-t {} brief", author(&unknown_id)));
    let want = brief_lines_of(&[
        "## Brief (version 1)",
        "  ! brief: unknown heading ### 计划",
        "### 背景",
        "  why",
        "### 作业内容",
        "  work",
        "### 计划",
        "  x",
        "### 参考资料·输入",
        "  refs",
        "### 完成·交付条件",
        "  done",
        "### 成果物·输出",
        "  out",
        "### 边界",
        "  edge",
    ]);
    assert_eq!(brief_block(&out), want, "BR-030");
    // BR-031: pm show renders the same lines as pm brief.
    let shown = world.done(&format!("show {page_id}"));
    assert_eq!(brief_block(&shown), brief_block(&page_out), "BR-031");
    // BR-034: an internal blank line is `  `; blank lines at the two ends of a section are left out.
    let blank_id = create("### 背景\n\nwhy\n\nmore\n\n### 作业内容\nwork\n### 参考资料·输入\nrefs\n### 完成·交付条件\ndone\n### 成果物·输出\nout\n### 边界\nedge\n");
    let out = world.done(&format!("-t {} brief", author(&blank_id)));
    assert_eq!(
        brief_block(&out)[..6].to_vec(),
        brief_lines_of(&[
            "## Brief (version 1)",
            "### 背景",
            "  why",
            "  ",
            "  more",
            "### 作业内容"
        ]),
        "BR-034"
    );
}
