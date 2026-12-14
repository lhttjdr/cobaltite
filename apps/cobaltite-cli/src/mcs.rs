//! `mcs`: the message control system as a service, and terminals for it.

use std::io::{BufRead, IsTerminal, Write};
use std::net::{SocketAddr, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cobaltite_interp::{moment, now};
use cobaltite_mcs::{Configuration, Control, Data, From, Page, Remote, Request, Service, To};

use crate::run::names;
use crate::terminal::Characters;

/// Where the service is, if nothing else is said.
pub const ADDRESS: &str = "127.0.0.1:7585";

const USAGE: &str = "\
Usage: cobaltite mcs --config <file.toml> [--listen <address>] [--journal <file>]
       cobaltite mcs send [--mcs <address>] --queue <names> | --terminal <name>
                          [--source <terminal>] [--ends-group] [<text>...]
       cobaltite mcs receive [--mcs <address>] --destination <name> | --terminal <name>
                          [--wait] [--width <n>]

The first one is a message control system for `cobaltite run --mcs <address>`.
send puts in a message as a terminal does. Each text is a segment of it. Without
any, each line of the standard input is a message. receive shows what was sent to
a destination or terminal, and with --wait goes on until it is stopped.
The address is 127.0.0.1:7585 unless another one is given. See docs/communication.md.
";

/// For the arguments after `mcs`.
pub fn cmd_mcs(args: &[String]) -> ExitCode {
    let result = match args.first().map(String::as_str) {
        None | Some("help" | "--help" | "-h") => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Some("send") => send(&args[1..]),
        Some("receive") => receive(&args[1..]),
        Some(_) => serve(args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err((code, why)) => {
            eprintln!("{why}");
            ExitCode::from(code)
        }
    }
}

type Done = Result<(), (u8, String)>;

/// For what is wrong with the arguments.
fn wrong<T>(why: impl Into<String>) -> Result<T, (u8, String)> {
    Err((2, why.into()))
}

fn failed(why: String) -> (u8, String) {
    (1, why)
}

/// The options with their values, and what is not one. `flags` have no value.
struct Given<'a> {
    options: Vec<(&'a str, &'a str)>,
    others: Vec<&'a str>,
}

impl<'a> Given<'a> {
    fn new(args: &'a [String], known: &[&str], flags: &[&str]) -> Result<Given<'a>, (u8, String)> {
        let mut out = Given { options: Vec::new(), others: Vec::new() };
        let mut args = args.iter().map(String::as_str);
        while let Some(a) = args.next() {
            if a == "--" {
                out.others.extend(args.by_ref());
            } else if !a.starts_with("--") {
                out.others.push(a);
            } else if out.get(a).is_some() {
                return wrong(format!("{a} is given twice"));
            } else if flags.contains(&a) {
                out.options.push((a, ""));
            } else if known.contains(&a) {
                let Some(value) = args.next() else { return wrong(format!("{a} needs a value")) };
                out.options.push((a, value));
            } else {
                return wrong(format!("Unknown option: {a}\n\n{USAGE}"));
            }
        }
        Ok(out)
    }

    fn get(&self, option: &str) -> Option<&'a str> {
        self.options.iter().find(|(o, _)| *o == option).map(|(_, v)| *v)
    }

    fn connect(&self) -> Result<Remote, (u8, String)> {
        Remote::connect(self.get("--mcs").unwrap_or(ADDRESS), None).map_err(failed)
    }
}

/// Whether `--mcs` of `run` has an address. Anything else is a file.
pub fn is_address(text: &str) -> bool {
    text.rsplit_once(':').is_some_and(|(host, port)| !host.is_empty() && port.parse::<u16>().is_ok()) && !Path::new(text).exists()
}

fn serve(args: &[String]) -> Done {
    let given = Given::new(args, &["--config", "--listen", "--journal"], &[])?;
    if let Some(other) = given.others.first() {
        return wrong(format!("{other} is not something which mcs can do\n\n{USAGE}"));
    }
    let Some(config) = given.get("--config") else { return wrong("mcs needs --config with the file that tells what queues there are.") };
    let configuration = Configuration::read(Path::new(config)).map_err(|e| (2, e.to_string()))?;
    let address = given.get("--listen").unwrap_or(ADDRESS);
    let address: SocketAddr = match address.to_socket_addrs().map(|mut all| all.next()) {
        Ok(Some(a)) => a,
        Ok(None) => return wrong(format!("{address}: there is no such address")),
        Err(e) => return wrong(format!("{address}: {e}")),
    };
    let journal = given.get("--journal").map_or_else(|| PathBuf::from(format!("{config}.journal")), PathBuf::from);
    let clock = Box::new(|| moment(&now()));
    let (service, told) = Service::new(&configuration, &journal, address, clock).map_err(failed)?;
    told.iter().for_each(|t| eprintln!("{t}"));
    let address = service.address().map_err(|e| failed(e.to_string()))?;
    if !address.ip().is_loopback() {
        eprintln!("Others in the network can connect to {address}. Messages and keys are not encrypted, so it has to be one which you trust.");
    }
    println!("Listening on {address}");
    let _ = std::io::stdout().flush();
    Err(failed(service.run()))
}

fn send(args: &[String]) -> Done {
    let given = Given::new(args, &["--mcs", "--queue", "--terminal", "--source"], &["--ends-group"])?;
    let to = match (given.get("--queue"), given.get("--terminal")) {
        (Some(q), None) => From::Queue(names(q).map_err(|e| (2, format!("--queue: {e}")))?),
        (None, Some(t)) => From::Terminal(t.to_string()),
        _ => return wrong("send needs either --queue or --terminal."),
    };
    let source = given.get("--source").unwrap_or_default().to_string();
    let ends_group = given.get("--ends-group").is_some();
    let mut remote = given.connect()?;
    let mut put = |segments: Vec<Vec<u8>>| match remote.ask(Request::Put { to: to.clone(), source: source.clone(), segments, ends_group }) {
        Ok(answer) => match answer.data {
            Data::Refused(why) => Err(failed(format!("The message was not accepted: {why}"))),
            _ => Ok(()),
        },
        Err(why) => Err(failed(why)),
    };
    if !given.others.is_empty() {
        return put(given.others.iter().map(|t| t.as_bytes().to_vec()).collect());
    }
    for line in std::io::stdin().lock().split(b'\n') {
        let mut line = line.map_err(|e| failed(e.to_string()))?;
        if line.ends_with(b"\r") {
            line.pop();
        }
        put(vec![line])?;
    }
    Ok(())
}

fn receive(args: &[String]) -> Done {
    let given = Given::new(args, &["--mcs", "--destination", "--terminal", "--width"], &["--wait"])?;
    if let Some(other) = given.others.first() {
        return wrong(format!("receive does not need {other}."));
    }
    let from = match (given.get("--destination"), given.get("--terminal")) {
        (Some(d), None) => To::Destinations(vec![d.to_string()]),
        (None, Some(t)) => To::Terminal(t.to_string()),
        _ => return wrong("receive needs either --destination or --terminal."),
    };
    let width = match given.get("--width").map(str::parse) {
        None => 80,
        Some(Ok(n)) if n > 0 => n,
        Some(_) => return wrong("--width must be a number of characters."),
    };
    let waits = given.get("--wait").is_some();
    let mut remote = given.connect()?;
    let stdout = std::io::stdout();
    let is_terminal = stdout.is_terminal();
    // Whoever waits wants to see each message at once.
    let is_live = is_terminal || waits;
    let mut out: Box<dyn Write> = if is_terminal { Box::new(Characters::new(stdout)) } else { Box::new(stdout) };
    let mut page = Page::new(width);
    // What can be seen of the line which is not finished.
    let mut shown: Vec<u8> = Vec::new();
    let mut show = |text: &[u8]| out.write_all(text).and_then(|_| out.flush()).map_err(|e| failed(e.to_string()));
    loop {
        match remote.ask(Request::Take { from: from.clone(), waits }).map_err(failed)?.data {
            Data::Message(m) => {
                let mut text = page.show(&m);
                if is_live {
                    text.extend(page.line());
                    match text.strip_prefix(&shown[..]) {
                        Some(rest) => show(rest)?,
                        None => show(&[b"\r", &b" ".repeat(shown.len())[..], b"\r", &text].concat())?,
                    }
                    shown = page.line().to_vec();
                } else {
                    show(&text)?;
                }
            }
            Data::NoData => break,
            Data::Refused(why) => return Err(failed(why)),
            other => return Err(failed(format!("The answer is not possible: {other:?}"))),
        }
    }
    let line = if is_live { b"" } else { page.line() };
    if page.line().is_empty() { Ok(()) } else { show(&[line, b"\n"].concat()) }
}
