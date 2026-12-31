//! `pm-server [<database>] [<port>]`: ~/.cobaltite/pm/pm.db and 8766 when they are left out.

use actix_web::{App, HttpServer};
use pm_server::{Service, nobody, routes};
use std::io::{Error, Result};
use std::path::PathBuf;

#[actix_web::main]
async fn main() -> Result<()> {
    let mut words = std::env::args_os().skip(1);
    let path = match words.next() {
        Some(path) => PathBuf::from(path),
        None => std::env::home_dir()
            .ok_or_else(|| Error::other("no home folder"))?
            .join(".cobaltite/pm/pm.db"),
    };
    let port = match words.next() {
        Some(port) => port
            .to_str()
            .and_then(|p| p.parse().ok())
            .ok_or_else(|| Error::other("the port is not a number"))?,
        None => 8766,
    };
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let service = Service::open(path.clone(), nobody()).map_err(Error::other)?;
    let server = HttpServer::new(move || App::new().configure(routes(service.clone())))
        .workers(2)
        .bind(("127.0.0.1", port))?;
    println!(
        "pm-server: {} at http://127.0.0.1:{port}, reading only until there are tokens",
        path.display()
    );
    server.run().await
}
