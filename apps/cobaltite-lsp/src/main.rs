//! `cobaltite-lsp`: the language server, on standard input and output.

use lsp_server::Connection;

fn main() {
    match std::env::args().nth(1).as_deref() {
        // Many editors pass this.
        None | Some("--stdio") => {}
        Some("--version") => return println!("cobaltite-lsp {}", env!("CARGO_PKG_VERSION")),
        Some("--help") => {
            return println!("Language server for COBOL. Editors start it, and talk to it on standard input and output.")
        }
        Some(other) => {
            eprintln!("cobaltite-lsp: unknown option {other}");
            std::process::exit(2);
        }
    }
    let (connection, threads) = Connection::stdio();
    let result = cobaltite_lsp::run(connection);
    if let Err(e) = result.and_then(|()| Ok(threads.join()?)) {
        eprintln!("cobaltite-lsp: {e}");
        std::process::exit(1);
    }
}
