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
                    .map_err(|_| Error::other(format!("{value} is no port")))?
            }
            _ => {
                return Err(Error::other(format!(
                    "{word} is not known: the head of server/src/main.rs has the list"
                )));
            }
        }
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
        if !done.without_content.is_empty() {
            println!(
                "files whose content is not here: {}",
                done.without_content.join(" ")
            );
        }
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
    // The reports of the agents come at once, not with the next look at everything else.
    let taking = service.clone();
    std::thread::spawn(move || {
        loop {
            if let Err(refusal) = taking.take_reports() {
                eprintln!("pm-server: reports: {}", refusal.message);
                std::thread::sleep(LOOK_EVERY);
            }
            std::thread::sleep(Duration::from_secs(1));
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
