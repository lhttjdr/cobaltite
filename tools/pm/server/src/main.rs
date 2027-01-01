//! `pm-server [<command>] [--db <file>] [--port <number>] [--repository <folder>] [--revision <name>] [--pool <folder>] [--spool <folder>]`
//!
//! Without a command it serves. The others work on the database while no server does:
//!   mirror    takes the ledger over into an empty database, or follows it once; with `--notices all` each thing it met
//!   figures   points, wake and next as JSON
//!   export    writes the whole ledger, as the database has it, into the folder `--to`
//!   backup    writes a copy of the database beside it
//!   restore   puts the backup `--from` in the place of the database
//!   switch-table  writes who worked at what into the file `--to`, for the PM to fill (DESIGN.md, 11.2)
//!   switch    takes over from the files, with the table `--from`; `--next`: the branch in which joined issues are;
//!             `--explained "<words>"`: why the last comparison with the files (`compare.tsv`) is not clean
//!   index     builds the index of the search, and with `--new` all of it anew
//!   switch-back   gives the ledger back to the files
//!
//! `--write-ledger yes`: a server which has taken over from the files also writes them, and commits them each hour.
//! `--copy-command "<words>"`: gets each day the newest backup as its last word (copy-to-s3.sh).
//! `--test-data`: a server of its own with made data in a temporary folder, a copy of the files of main, port 8767 (DESIGN.md, 2.4).

use actix_web::{App, HttpServer};
use pm_core::Pass;
use pm_server::{Paths, Service, routes, server};
use std::io::{Error, Result};
use std::path::PathBuf;
use std::time::Duration;

const LOOK_EVERY: Duration = Duration::from_secs(15);
const PER_HOUR: u64 = 240;

fn all_of_it(refusal: pm_api::Refusal) -> Error {
    let details: String = refusal.details.iter().map(|d| format!("\n  {d}")).collect();
    Error::other(format!("{}{details}", refusal.message))
}

/// A made repository for `--test-data`: the files of `tools/pm` and `design/interfaces.tsv` of this checkout's main, as a commit on `main`.
fn made_repository(repository: &std::path::Path) -> Result<()> {
    let here = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let home_main = std::env::home_dir().map_or_else(
        || PathBuf::from("/nonexistent"),
        |h| h.join("Workspaces/koopa-rs"),
    );
    let has = |p: &std::path::Path| p.join("tools/pm/workflow.toml").is_file();
    let source = if has(&here) {
        here
    } else if has(&home_main) {
        home_main
    } else {
        return Err(Error::other(
            "no checkout with tools/pm/workflow.toml is here or in ~/Workspaces/koopa-rs",
        ));
    };
    for name in [
        "tools/pm/workflow.toml",
        "tools/pm/roles.toml",
        "tools/pm/people.toml",
        "tools/pm/private-words.txt",
        "tools/pm/epics.toml",
        "tools/pm/machines.toml",
        "tools/pm/templates",
        "tools/pm/checks",
        "design/interfaces.tsv",
    ] {
        copy_tree(&source.join(name), &repository.join(name))?;
    }
    std::fs::create_dir_all(repository.join(".claude/ledger/selfcheck"))?;
    std::fs::create_dir_all(repository.join(".claude/ledger/it"))?;
    let git = |words: &[&str]| -> Result<()> {
        let done = std::process::Command::new("git")
            .arg("-C")
            .arg(repository)
            .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
            .args(words)
            .output()?;
        if done.status.success() {
            Ok(())
        } else {
            Err(Error::other(format!(
                "git {} failed: {}",
                words.join(" "),
                String::from_utf8_lossy(&done.stderr)
            )))
        }
    };
    git(&["init", "-q", "-b", "main"])?;
    git(&["add", "."])?;
    git(&["commit", "-qm", "test data"])?;
    Ok(())
}

fn copy_tree(from: &std::path::Path, to: &std::path::Path) -> Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            copy_tree(&entry.path(), &to.join(entry.file_name()))?;
        }
    } else if from.is_file() {
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(from, to)?;
    }
    Ok(())
}

/// The hourly comparison with the files (`pm-compare.timer`) has a sense only while these rule. `own`: this is the database of
/// this machine; a trial with another one leaves the timer alone. The switch stands, whatever comes of this.
fn compares(own: bool, verb: &str) {
    let words = ["--user", verb, "--now", "pm-compare.timer"];
    if !own {
        return;
    }
    let done = std::process::Command::new("systemctl").args(words).output();
    if done.is_ok_and(|d| d.status.success()) {
        println!("pm-compare.timer: {verb}d");
    } else {
        println!(
            "pm-compare.timer was not {verb}d; do it by hand: systemctl {}",
            words.join(" ")
        );
    }
}

fn refused(refusal: pm_api::Refusal) -> Error {
    Error::other(refusal.message)
}

#[actix_web::main]
async fn main() -> std::process::ExitCode {
    match run().await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("pm-server: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<()> {
    let home = std::env::home_dir().ok_or_else(|| Error::other("no home folder"))?;
    let mut paths = Paths {
        database: home.join(".cobaltite/pm/pm.db"),
        repository: home.join("Workspaces/koopa-rs"),
        transcripts: home.join(".claude/projects"),
        spool: home.join(".cobaltite/pm/spool"),
        revision: "main".into(),
        pool: home.join(".cobaltite"),
    };
    let own_database = paths.database.clone();
    let mut explained = None;
    let mut port = 8766;
    let mut port_given = false;
    let mut test_data = false;
    let mut every_notice = false;
    let mut next = "next".to_owned();
    let mut anew = false;
    let (mut to, mut from, mut writes, mut away) = (None, None, false, Vec::new());
    let mut words = std::env::args().skip(1).peekable();
    let command = words
        .next_if(|w| !w.starts_with("--"))
        .unwrap_or_else(|| "serve".into());
    while let Some(word) = words.next() {
        if word == "--new" {
            anew = true;
            continue;
        }
        if word == "--test-data" {
            test_data = true;
            continue;
        }
        let value = words
            .next()
            .ok_or_else(|| Error::other(format!("{word} needs a value")))?;
        match word.as_str() {
            "--db" => paths.database = PathBuf::from(value),
            "--repository" => paths.repository = PathBuf::from(value),
            "--revision" => paths.revision = value,
            "--pool" => paths.pool = PathBuf::from(value),
            "--spool" => paths.spool = PathBuf::from(value),
            "--notices" => every_notice = value == "all",
            "--to" => to = Some(PathBuf::from(value)),
            "--from" => from = Some(PathBuf::from(value)),
            "--next" => next = value,
            "--explained" => explained = Some(value),
            "--write-ledger" => writes = value == "yes",
            "--copy-command" => {
                away = value
                    .split_whitespace()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            }
            "--port" => {
                port = value
                    .parse()
                    .map_err(|_| Error::other(format!("{value} is no port")))?;
                port_given = true;
            }
            _ => {
                return Err(Error::other(format!(
                    "{word} is not known: the head of server/src/main.rs has the list"
                )));
            }
        }
    }
    if test_data {
        // A server of its own with made data: a temporary folder, a copy of the files of main, port 8767 (DESIGN.md, 2.4).
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let base =
            std::env::temp_dir().join(format!("pm-test-data-{}-{stamp}", std::process::id()));
        paths.database = base.join("pm.db");
        paths.repository = base.join("repository");
        paths.pool = base.join("pool");
        paths.spool = base.join("spool");
        if !port_given {
            port = 8767;
        }
        made_repository(&paths.repository)?;
        println!(
            "pm-server --test-data: {} at http://127.0.0.1:{port}",
            paths.database.display()
        );
    }
    if let Some(folder) = paths.database.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let shown = paths.database.display().to_string();
    if command == "restore" {
        let from = from.ok_or_else(|| Error::other("which backup? --from <file>"))?;
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
            .to_string();
        let done = pm_core::backup::restore(&from, &paths.database, &paths.repository, &at)
            .map_err(refused)?;
        println!(
            "restored up to change {}; what was there: {}",
            done.last_change,
            done.aside
                .map_or("nothing".into(), |p| p.display().to_string())
        );
        println!(
            "issues whose file is newer: {}",
            if done.newer.is_empty() {
                "none".into()
            } else {
                done.newer.join(" ")
            }
        );
        return Ok(());
    }
    let database = paths.database.clone();
    let own = database == own_database;
    let service = Service::start(paths).map_err(refused)?;
    // With a fault in a file on main the service goes on with what it has.
    match service.load(&server()) {
        Ok(loaded) => eprintln!("pm-server: loaded: {}", loaded.join(", ")),
        Err(refusal) => eprintln!("pm-server: not loaded from main: {}", refusal.message),
    }
    match command.as_str() {
        "serve" => {}
        "mirror" => {
            match service.follow_the_files(true).map_err(refused)? {
                Some(pass) => {
                    tell(&pass, true);
                    for (kind, of, words) in pass.notices.iter().filter(|_| every_notice) {
                        println!("{kind}\t{of}\t{words}");
                    }
                }
                None => println!("nothing was changed"),
            }
            return Ok(());
        }
        "export" => {
            let to = to.ok_or_else(|| Error::other("where to? --to <folder>"))?;
            println!(
                "{} files in {}",
                service.export_to(&to).map_err(refused)?,
                to.display()
            );
            return Ok(());
        }
        "backup" => {
            let file = service.back_up().map_err(refused)?;
            println!(
                "{}",
                file.map_or("nothing was changed since the last one".into(), |f| f
                    .display()
                    .to_string())
            );
            return Ok(());
        }
        "switch-table" => {
            let to = to.ok_or_else(|| Error::other("where to? --to <file>"))?;
            std::fs::write(&to, service.switch_table().map_err(refused)?)?;
            println!(
                "{}: fill the column user (a member, nobody or old), and commit for the issues which are joined",
                to.display()
            );
            return Ok(());
        }
        "switch" => {
            let from = from.ok_or_else(|| Error::other("which table? --from <file>"))?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs() as i64);
            let compared = pm_server::compared(&database, now, explained.as_deref());
            println!("{}", compared.map_err(refused)?);
            let given = service
                .switch(&std::fs::read_to_string(&from)?, &next)
                .map_err(all_of_it)?;
            println!("the service rules the ledger now: start the server with --write-ledger yes");
            Service::told(&given).iter().for_each(|l| println!("{l}"));
            compares(own, "disable");
            return Ok(());
        }
        "switch-back" => {
            if service.switch_back().map_err(all_of_it)? {
                compares(own, "enable");
                println!("the files rule again: start the server without --write-ledger");
            } else {
                println!(
                    "a switch had been stopped on its way: the files are open again, and rule as before"
                );
            }
            return Ok(());
        }
        "index" => {
            let begun = std::time::Instant::now();
            let done = if anew {
                service.new_index()
            } else {
                service.renew_index(true)
            };
            let done = done.map_err(refused)?;
            println!(
                "{} texts taken in, {} taken away, in {:.1} s",
                done.taken,
                done.gone,
                begun.elapsed().as_secs_f64()
            );
            return Ok(());
        }
        "figures" => {
            println!("{}", service.figures().map_err(refused)?);
            return Ok(());
        }
        _ => {
            return Err(Error::other(format!(
                "{command} is not known: mirror, figures, index, export, backup, restore, switch-table, switch, switch-back"
            )));
        }
    }
    if !away.is_empty() {
        service.copies_go_away();
    }
    let warming = service.clone();
    std::thread::spawn(move || warming.warm());
    service.keep_the_index();
    if writes {
        service.writes_the_ledger();
    }
    let reading = service.clone();
    std::thread::spawn(move || {
        if let Err(refusal) = reading.read_the_history() {
            eprintln!("pm-server: history: {}", refusal.message);
        }
    });
    let looking = service.clone();
    std::thread::spawn(move || {
        let say = |what: &str, done: pm_core::Result<()>| {
            if let Err(refusal) = done {
                eprintln!("pm-server: {what}: {}", refusal.message);
            }
        };
        let mut round = 0_u64;
        loop {
            // Of each hour and day the first round; a backup waits a little, so that the start is not held up.
            let (hourly, daily) = (round % PER_HOUR == 1, round % (24 * PER_HOUR) == 1);
            if writes && round.is_multiple_of(4) {
                say("export", looking.write_the_files().map(drop));
            }
            if writes && hourly {
                say("commit", looking.commit_the_files().map(drop));
            }
            if daily {
                say("measurements", looking.tidy_the_measurements());
            }
            if hourly {
                say("backup", looking.back_up().map(drop));
                if !away.is_empty() {
                    say("copy", looking.copy_away(&away).map(drop));
                }
            }
            if round % (PER_HOUR / 4) == 2 {
                say("usage", looking.keep_usage());
            }
            let followed = looking
                .follow_the_files(false)
                .map(|p| p.iter().for_each(|p| tell(p, false)));
            for (what, done) in [
                ("ledger", followed),
                ("main", looking.look_at_main()),
                ("agents", looking.link_agents().map(drop)),
                ("clock", looking.look_at_the_clock()),
                ("machines", looking.look_at_the_machines()),
            ] {
                say(what, done);
            }
            round += 1;
            std::thread::sleep(LOOK_EVERY);
        }
    });
    let server = HttpServer::new(move || App::new().configure(routes(service.clone())))
        .workers(2)
        .bind(("127.0.0.1", port))?;
    println!("pm-server: {shown} at http://127.0.0.1:{port}");
    server.run().await
}

fn tell(pass: &Pass, all: bool) {
    let what = if pass.first { "taken over" } else { "changed" };
    println!(
        "ledger: {} {what}, {} changes: {}",
        pass.changed.len(),
        pass.changes,
        pass.changed
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join(" ")
    );
    if all {
        for (kind, (count, example)) in pass.summary() {
            println!(
                "  {count:5}  {kind}; {}",
                example.chars().take(90).collect::<String>()
            );
        }
    }
}
