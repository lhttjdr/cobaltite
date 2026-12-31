//! `pm-server [--db <file>] [--port <number>] [--repository <folder>]`

use actix_web::{App, HttpServer};
use pm_server::{Paths, Service, routes, server};
use std::io::{Error, Result};
use std::path::PathBuf;
use std::time::Duration;

const LINK_EVERY: Duration = Duration::from_secs(15);

#[actix_web::main]
async fn main() -> Result<()> {
    let home = std::env::home_dir().ok_or_else(|| Error::other("no home folder"))?;
    let mut paths = Paths {
        database: home.join(".cobaltite/pm/pm.db"),
        repository: home.join("Workspaces/koopa-rs"),
        transcripts: home.join(".claude/projects"),
    };
    let mut port = 8766;
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        let value = words
            .next()
            .ok_or_else(|| Error::other(format!("{word} needs a value")))?;
        match word.as_str() {
            "--db" => paths.database = PathBuf::from(value),
            "--repository" => paths.repository = PathBuf::from(value),
            "--port" => {
                port = value
                    .parse()
                    .map_err(|_| Error::other(format!("{value} is no port")))?
            }
            _ => {
                return Err(Error::other(format!(
                    "{word} is not known: --db, --port, --repository"
                )));
            }
        }
    }
    if let Some(folder) = paths.database.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let shown = paths.database.display().to_string();
    let service = Service::open(paths).map_err(Error::other)?;
    // With a fault in a file on main the service goes on with what it has.
    match service.load(&server()) {
        Ok(loaded) => println!("pm-server: from main: {}", loaded.join(", ")),
        Err(refused) => eprintln!("pm-server: not loaded from main: {}", refused.message),
    }
    let linking = service.clone();
    std::thread::spawn(move || {
        loop {
            if let Err(refused) = linking.link_agents() {
                eprintln!("pm-server: agents: {}", refused.message);
            }
            std::thread::sleep(LINK_EVERY);
        }
    });
    let server = HttpServer::new(move || App::new().configure(routes(service.clone())))
        .workers(2)
        .bind(("127.0.0.1", port))?;
    println!("pm-server: {shown} at http://127.0.0.1:{port}");
    server.run().await
}
