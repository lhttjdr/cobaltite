//! CBLDCMCF on TP1/NET/TCP/IP: the message calls of OpenTP1 which a run executes, with the
//! description tables `[[opentp1.mcf-applications]]`, `[[opentp1.mcf-terminals]]` and
//! `[[opentp1.mcf-messages]]`.
//!
//! The calls are those of OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編
//! 3000-3-D55-A0 (2024-04), PCBL0074 to PCBL0105, and for the formats which that manual sends to
//! the protocol manual, of OpenTP1 Version 7 プロトコル TP1/NET/TCP/IP編 3000-3-D70-50 (2024-04),
//! TCPI0068 to TCPI0086. A run is the process of an MHP: its main program calls
//! `CBLDCMCF('OPEN    ')`, `CBLDCMCF('MAINLOOP')` and `CBLDCMCF('CLOSE   ')`; for each message of
//! `mcf-messages`, the service program of its application is executed then, without parameters
//! (PCBL0031), and its calls of `RECEIVE`, `SEND`, `REPLY`, `COMMIT`, `ROLLBACK`, `CONTEND`,
//! `TEMPGET` and `TEMPPUT` are executed. Every other request code is refused with its page, and
//! every protocol other than TCP/IP is refused when the description is read.

use std::ops::Range;

use toml_edit::TableLike;

use super::{
    ascii, before_open, field, hex, integer, long_at, refusal, registry, set_long_at, set_status, shown_bytes, stop, text, too_short, unknown, up_to_space, yes_or_no, Arguments, Around, Next, OpenTp1, Policy, Read,
    Session, State,
};

/// The application type of MCF (type of mcfaalcap, 3000-3-D52-E0; 3.6.1 (3), PROG0104).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppType {
    NoAns,
    Ans,
    Cont,
}

impl AppType {
    fn read(s: &str) -> Option<AppType> {
        match s {
            "noans" => Some(AppType::NoAns),
            "ans" => Some(AppType::Ans),
            "cont" => Some(AppType::Cont),
            _ => None,
        }
    }
}

/// The MCF events, whose names mcfaalcap defines an MHP under with kind=mcf: table 3-13 of 3.10 of 3000-3-D51-A0, and those
/// of TP1/NET/TCP/IP, table 5-1 of 5.2.1 of 3000-3-D70-60. MCF starts such an MHP itself, and the run does not. An
/// application with kind=user, the default, can have the same name, as names are unique only within a kind (3000-3-D52-E0).
const EVENTS: [&str; 15] = [
    "ERREVT1", "ERREVT2", "ERREVT3", "ERREVT4", "ERREVTA", "SERREVT", "SCMPEVT", "CERREVT", "VERREVT", "COPNEVT", "VOPNEVT", "CCLSEVT", "VCLSEVT", "RHLDEVT", "MDELEVT",
];

/// `[[opentp1.mcf-applications]]`: an application name of the MHP and its service program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McfApplication {
    /// The application name, 1 to 8 ASCII letters and digits (PROG0106).
    pub name: String,
    /// The PROGRAM-ID of its service program (PCBL0031).
    pub program: String,
    pub kind: AppType,
    /// `tempsize`: the bytes of the temporary memory of a continuation query response application
    /// (mcfaalcap -n; PCBL0096, PCBL0097). 0 where the description does not say it.
    pub tempsize: usize,
}

/// `[[opentp1.mcf-terminals]]`: a logical terminal of MCF.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McfTerminal {
    /// The logical terminal name, 1 to 8 ASCII characters without spaces; data name P pads it with spaces.
    pub name: String,
    /// `replymsg` of the connection definition: whether REPLY can send to a message from it.
    pub reply: bool,
}

/// `[[opentp1.mcf-messages]]`: one received message, which MCF schedules its application with.
/// TP1/NET/TCP/IP receives every message as one segment (TCPI0069).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McfMessage {
    pub application: String,
    /// The logical terminal from which it comes, data name P of RECEIVE (TCPI0069).
    pub terminal: String,
    /// The bytes of its segment, data name W of RECEIVE (TCPI0069).
    pub data: Vec<u8>,
    /// The day and the time of its arrival, data names E and F of RECEIVE: YYYYMMDD and HHMMSS00.
    /// Where omitted, `now` of the description is used.
    pub date: Option<String>,
    pub time: Option<String>,
}

/// `[opentp1]` keys for MCF, and what a run knows of the MCF environment around the MHP.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mcf {
    pub applications: Vec<McfApplication>,
    pub terminals: Vec<McfTerminal>,
    /// `None` when the description does not have `mcf-messages`; `Some([])` for `mcf-messages = []`.
    pub messages: Option<Vec<McfMessage>>,
    /// `mcf-events = []`: the system has no MHP for any MCF event. Where it is not said, the run stops at the end of an MHP
    /// which gives one, and at a SEND which asks for one.
    pub no_events: bool,
}

impl Mcf {
    pub fn application_of(&self, name: &str) -> Option<&McfApplication> {
        self.applications.iter().find(|a| a.name == name)
    }

    pub fn terminal_of(&self, name: &str) -> Option<&McfTerminal> {
        self.terminals.iter().find(|t| t.name == name)
    }

    /// Reads `mcf-events`, which can only be `[]`.
    pub(super) fn events(&mut self, item: &toml_edit::Item) -> Read<()> {
        if !item.as_array().is_some_and(|all| all.is_empty()) {
            return Err((
                "not supported: mcf-events can only be [], for a system which has no MHP for any MCF event; the run does not carry out such an MHP. Leave mcf-events out if the system has one: the run then stops where an MHP ends in a way which gives ERREVT2 or ERREVT3, or a SEND asks for SCMPEVT".into(),
                item.span(),
            ));
        }
        self.no_events = true;
        Ok(())
    }

    /// Reads one of `mcf-applications`.
    pub(super) fn application(&mut self, table: &dyn TableLike, span: Option<Range<usize>>) -> Read<()> {
        let (mut name, mut program, mut kind, mut tempsize) = (None, None, None, None);
        let (mut name_span, mut is_event) = (None, None);
        for (key, item) in table.iter() {
            match key {
                "name" => {
                    let t = text(key, item)?;
                    // "アプリケーション名は，メッセージの先頭から，空白の手前までの1から8バイトの英数字です" (3.6.3, PROG0106).
                    if t.is_empty() || t.len() > 8 || !t.bytes().all(|b| b.is_ascii_alphanumeric()) {
                        return Err(("name must be 1 to 8 ASCII letters and digits, as an application name is (PROG0106 of 3000-3-D51-A0)".into(), item.span()));
                    }
                    name_span = item.span();
                    name = Some(t);
                }
                "program" => {
                    let t = text(key, item)?;
                    // The entry point has 1 to 31 characters (DEFI0138 of 3000-3-D52-D0).
                    if t.is_empty() || t.len() > 31 || !t.bytes().all(|b| b.is_ascii_graphic()) {
                        return Err(("program must be the PROGRAM-ID of an MHP service program, 1 to 31 characters of ASCII without spaces (DEFI0138)".into(), item.span()));
                    }
                    program = Some(t);
                }
                "type" => {
                    let t = text(key, item)?;
                    let Some(k) = AppType::read(&t) else {
                        return Err((format!("type {t} is not an application type of MCF: it must be \"noans\", \"ans\" or \"cont\" (type of mcfaalcap; PROG0104 of 3000-3-D51-A0)"), item.span()));
                    };
                    kind = Some(k);
                }
                "kind" => {
                    is_event = Some(match text(key, item)?.as_str() {
                        "user" => false,
                        "mcf" => true,
                        _ => return Err(("kind must be \"user\" or \"mcf\", as kind of mcfaalcap is (3000-3-D52-E0)".into(), item.span())),
                    });
                }
                "tempsize" => {
                    let n = integer(key, item)?;
                    if !(1..=32_000).contains(&n) {
                        return Err(("tempsize must be 1 to 32000, as tempsize of mcfaalcap is (3000-3-D52-E0)".into(), item.span()));
                    }
                    tempsize = Some(n as usize);
                }
                _ => return Err(unknown(key, "an application of opentp1.mcf-applications", item)),
            }
        }
        if let Some(n) = &name {
            const PAGES: &str = "3.10 of 3000-3-D51-A0; 5.2.1 of 3000-3-D70-60";
            let problem = match (EVENTS.contains(&n.as_str()), is_event) {
                (true, None) => Some(format!(
                    "the application {n} has the name of an MCF event ({PAGES}) and needs kind: \"user\" for an application of your own, \"mcf\" for the MHP of the event (kind of mcfaalcap; 3000-3-D52-E0)"
                )),
                (true, Some(true)) => {
                    let rest = match n.as_str() {
                        "ERREVT2" | "ERREVT3" => "To run the other applications, take it out and do not write mcf-events: the run then stops where an MHP ends in a way which gives this event",
                        "SCMPEVT" => "To run the other applications, take it out and do not write mcf-events: the run then stops where a SEND asks for this event",
                        _ => "To run the other applications, take it out: the run then does not show what this MHP does",
                    };
                    Some(format!("not supported: the application {n} with kind \"mcf\" is the MHP of an MCF event ({PAGES}), which MCF starts itself and the run does not carry out. {rest}"))
                }
                (false, Some(true)) => Some(format!("kind \"mcf\" is for the MHP of an MCF event, and {n} is not the name of one ({PAGES}); an application of your own has kind \"user\" or none")),
                _ => None,
            };
            if let Some(problem) = problem {
                return Err((problem, name_span));
            }
        }
        let (Some(name), Some(program), Some(kind)) = (name, program, kind) else {
            return Err(("an application of opentp1.mcf-applications needs name, program, and type of \"noans\", \"ans\" or \"cont\"".into(), span));
        };
        if self.applications.iter().any(|a| a.name == name) {
            return Err((format!("mcf-applications has the application {name} more than once"), span));
        }
        if tempsize.is_some() && kind != AppType::Cont {
            return Err((format!("the application {name} has tempsize, which is only for a continuation query response application of type \"cont\" (PCBL0096)"), span));
        }
        self.applications.push(McfApplication { name, program, kind, tempsize: tempsize.unwrap_or(4096) });
        Ok(())
    }

    /// Reads one of `mcf-terminals`.
    pub(super) fn terminal(&mut self, table: &dyn TableLike, span: Option<Range<usize>>) -> Read<()> {
        let (mut name, mut reply) = (None, false);
        for (key, item) in table.iter() {
            match key {
                "name" => {
                    let t = text(key, item)?;
                    // Logical terminal names have at most 8 bytes and are padded with spaces (TCPI0069).
                    if t.is_empty() || t.len() > 8 || !t.bytes().all(|b| b.is_ascii_graphic()) {
                        return Err(("name must be 1 to 8 characters of ASCII without spaces, as a logical terminal name is (TCPI0069)".into(), item.span()));
                    }
                    name = Some(t);
                }
                "protocol" => {
                    let t = text(key, item)?;
                    // The formats of the message calls are those of the protocol manual: PCBL0088 sends
                    // them to the protocol. Only TP1/NET/TCP/IP (TCPI0068 to TCPI0086) is executed.
                    if t != "tcp/ip" {
                        return Err((format!("not supported: the logical terminal has protocol {t}, where only the message formats of TP1/NET/TCP/IP (TCPI0068 to TCPI0086) are executed"), item.span()));
                    }
                }
                "reply" => reply = yes_or_no(key, item)?,
                _ => return Err(unknown(key, "a terminal of opentp1.mcf-terminals", item)),
            }
        }
        let Some(name) = name else { return Err(("a terminal of opentp1.mcf-terminals needs name".into(), span)) };
        if self.terminals.iter().any(|t| t.name == name) {
            return Err((format!("mcf-terminals has the logical terminal {name} more than once"), span));
        }
        self.terminals.push(McfTerminal { name, reply });
        Ok(())
    }

    /// Reads one of `mcf-messages`.
    pub(super) fn message(&mut self, table: &dyn TableLike, span: Option<Range<usize>>) -> Read<McfMessage> {
        let (mut application, mut terminal, mut data, mut date, mut time) = (None, None, None, None, None);
        for (key, item) in table.iter() {
            match key {
                "application" => {
                    let t = text(key, item)?;
                    if t.is_empty() || t.len() > 8 || !t.bytes().all(|b| b.is_ascii_alphanumeric()) {
                        return Err(("application must be the name of an application of mcf-applications, 1 to 8 ASCII letters and digits (PROG0106)".into(), item.span()));
                    }
                    application = Some(t);
                }
                "terminal" => {
                    let t = text(key, item)?;
                    if t.is_empty() || t.len() > 8 || !t.bytes().all(|b| b.is_ascii_graphic()) {
                        return Err(("terminal must be the name of a terminal of mcf-terminals, 1 to 8 ASCII characters without spaces (TCPI0069)".into(), item.span()));
                    }
                    terminal = Some(t);
                }
                "data" | "data-hex" if data.is_some() => return Err(("a message has one of data and data-hex".into(), item.span())),
                "data" => data = Some(ascii(key, item)?),
                "data-hex" => data = Some(hex(key, item)?),
                "date" => {
                    let t = text(key, item)?;
                    if t.len() != 8 || !t.bytes().all(|b| b.is_ascii_digit()) {
                        return Err(("date must be YYYYMMDD, the day of the received message (TCPI0069)".into(), item.span()));
                    }
                    date = Some(t);
                }
                "time" => {
                    let t = text(key, item)?;
                    if t.len() != 8 || !t.bytes().all(|b| b.is_ascii_digit()) || &t[6..] != "00" {
                        return Err(("time must be HHMMSS00, the time of the received message with 00 fixed (TCPI0069)".into(), item.span()));
                    }
                    time = Some(t);
                }
                _ => return Err(unknown(key, "a message of opentp1.mcf-messages", item)),
            }
        }
        let (Some(application), Some(terminal), Some(data)) = (application, terminal, data) else {
            return Err(("a message of opentp1.mcf-messages needs application, terminal, and data or data-hex".into(), span));
        };
        if data.len() > MAX_SEGMENT {
            return Err((format!("the data of a message has {} bytes, more than the 1048576 bytes of a segment of TP1/NET/TCP/IP (TCPI0069)", data.len()), span));
        }
        Ok(McfMessage { application, terminal, data, date, time })
    }

    /// Once all is read: the messages name applications and terminals which are there.
    pub(super) fn check(&self) -> Result<(), (usize, String)> {
        for (i, m) in self.messages.iter().flatten().enumerate() {
            if self.application_of(&m.application).is_none() {
                return Err((i, format!("mcf-messages has the application {}, which mcf-applications does not have (PCBL0031)", m.application)));
            }
            if self.terminal_of(&m.terminal).is_none() {
                return Err((i, format!("mcf-messages has the logical terminal {}, which mcf-terminals does not have (TCPI0069)", m.terminal)));
            }
        }
        Ok(())
    }
}

const MAX_SEGMENT: usize = 1_048_576;

// -- the process state ---------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum McfState {
    #[default]
    NotOpened,
    Opened,
    Closed,
}

/// What the process has done with MCF so far: its main program's OPEN, MAINLOOP and CLOSE, and
/// the service program of the message which it executes now.
#[derive(Clone, Debug, Default)]
pub struct McfSession {
    state: McfState,
    /// CBLDCMCF('OPEN    ') was called, also if it failed ("すでに呼び出しています", PCBL0082).
    open_called: bool,
    service: Option<Serving>,
    /// Temporary memory of continuation query responses, by logical terminal (PCBL0096, PCBL0097). It is deleted when the
    /// response ends (3.6.6 (3) of 3000-3-D51-A0): by CONTEND, or by an abnormal end of the MHP, which is one without
    /// REPLY, or one whose transaction rolls back at its end, as `mcf-events = []` says that there is no MHP for ERREVT3 which could go on with the
    /// response (3.6.6 (4); 2.3.5 (6)(b) of 3000-3-D70-60). ROLLBACK('RTN ') cancels what the MHP did since its start
    /// (PCBL0087) and brings no ERREVT3 (3.7.1 (3)): the response goes on, with the data as it was before the MHP
    /// updated it (2.3.5 (4)(d) of 3000-3-D70-60).
    temps: Vec<(String, Vec<u8>)>,
    /// Messages sent by SEND and REPLY, which go out when the transaction commits or the MHP ends
    /// without rollback (3.6.4, PROG0107).
    outgoing: Vec<String>,
}

#[derive(Clone, Debug)]
struct Serving {
    app: McfApplication,
    message: McfMessage,
    /// The MHP has the transaction attribute: the service is a transaction of its own (PROG0112).
    transaction: bool,
    /// RECEIVE of the first segment was done since the last COMMIT or ROLLBACK('RTN ').
    received: bool,
    /// 71001 was given: the next RECEIVE gives 72000 (TCPI0069).
    at_end: bool,
    /// COMMIT or ROLLBACK('RTN ') ended the transaction of the message; no RECEIVE until the
    /// service program ends ("dc_mcf_commit関数で同期点を取得したあとで，そのMHPでメッセージを受信できません", PROG0112).
    committed: bool,
    replied: bool,
    /// Data name R of REPLY: the next-start application of a continuation query response.
    replied_next: Option<String>,
    /// CONTEND was called.
    contended: bool,
    /// TEMPGET was called in this service program, which TEMPPUT asks for (PCBL0097, 72105).
    temp_got: bool,
    /// The temporary memory of the terminal when the service program started, if there was any: ROLLBACK('RTN ') brings it back.
    temp_before: Option<Vec<u8>>,
}

impl McfSession {
    /// Whether a service program of an MHP is executed now.
    pub fn is_serving(&self) -> bool {
        self.service.is_some()
    }
}

/// A service program of an MHP starts for a message: the MHP is the root branch of its own
/// transaction (PROG0112 of 3000-3-D51-A0), unlike a service program of an SPP which is a branch
/// of the client's transaction.
pub fn serve_mhp(session: &mut Session, joins: bool) {
    session.serve(joins, false, None);
    session.branch = false;
    if joins {
        session.branch_id = session.transaction;
    }
}

/// A service program of an MHP starts for a message: after [`serve_mhp`].
pub fn start_service(session: &mut Session, app: McfApplication, message: McfMessage, transaction: bool) {
    session.mcf.outgoing.clear();
    let temp_before = session.mcf.temps.iter().find(|(t, _)| t == &message.terminal).map(|(_, data)| data.clone());
    session.mcf.service = Some(Serving { temp_before, app, message, transaction, received: false, at_end: false, committed: false, replied: false, replied_next: None, contended: false, temp_got: false });
}

/// After the service program of an MHP came back: its transaction ends, its messages go out only
/// if nothing was rolled back, and the lines for the messages of the run are given back. Gives
/// also the transaction which ended, for the processes of service groups which it held.
pub fn end_service(session: &mut Session, o: &OpenTp1, files: &mut super::data::Files) -> Result<(Option<u64>, Vec<String>), String> {
    let Some(svc) = session.mcf.service.take() else { return Ok((None, Vec::new())) };
    let mut lines = Vec::new();
    let mut ended = None;
    // "応答型のMHPで，dc_mcf_reply関数を使わないで終了した場合...MHPの処理がロールバックされます" (3.6.1 (3), PROG0104).
    let complete = match svc.app.kind {
        AppType::NoAns => true,
        AppType::Ans | AppType::Cont => svc.replied,
    };
    // An abnormal end of the MHP ends a continuation query response, and its temporary memory is deleted (3.6.6 (3), p. 206 of
    // 3000-3-D51-A0): "継続問い合わせ応答処理をした MHP で，dc_mcf_reply 関数を呼び出さないで終了しても，異常終了します"; and a
    // transaction which rolls back at the end of the MHP gives ERREVT3 (3.7.1 (3)(a) and table of 3.10), without whose MHP the
    // response ends (3.6.6 (4); 2.3.5 (6)(b), p. 96 of 3000-3-D70-60).
    let rolls_back = svc.transaction && session.rollback_only;
    // Every type gets the event, whose MHP can send messages too: ERREVT3 once the first segment was received, else ERREVT2
    // (3.7.1 (3)(a) of 3000-3-D51-A0), without the transaction attribute as well (3.8.3 (3) there).
    if (!complete || rolls_back) && !o.mcf.no_events {
        let event = if svc.received || svc.committed { "ERREVT3" } else { "ERREVT2" };
        let how = if complete { "with a rollback of its transaction" } else { "without REPLY" };
        return stop(format!(
            "not supported: the MHP of the application {}, for the logical terminal {}, ended {how}, which gives the MCF event {event} (3.7.1 (3) and 3.10 of 3000-3-D51-A0), and the description does not say whether the system has an MHP for it. If the system has no MHP for any MCF event, write mcf-events = [] in [opentp1]; if it has one for {event}, the run cannot go on here, as it does not carry out that MHP",
            svc.app.name, svc.message.terminal
        ));
    }
    if svc.app.kind == AppType::Cont && (!svc.replied || rolls_back) {
        session.mcf.temps.retain(|(t, _)| t != &svc.message.terminal);
    }
    if svc.transaction {
        if let Some(t) = session.own_transaction() {
            let commits = complete && !session.rollback_only;
            files.ended(o, t, commits)?;
            ended = Some(t);
            if commits {
                lines.append(&mut session.mcf.outgoing);
            } else {
                session.mcf.outgoing.clear();
            }
            (session.without_answer, session.branch_rolled_back) = (false, false);
        } else if complete && !session.rollback_only {
            lines.append(&mut session.mcf.outgoing);
        } else {
            session.mcf.outgoing.clear();
        }
    } else if complete {
        lines.append(&mut session.mcf.outgoing);
    } else {
        session.mcf.outgoing.clear();
    }
    session.serving = false;
    session.in_transaction = false;
    session.branch = false;
    session.rollback_only = false;
    session.locks.clear();
    session.foreign.clear();
    session.chained.clear();
    Ok((ended, lines))
}

// -- executing ----------------------------------------------------------------

fn done(args: &mut dyn Arguments, status: &str) -> Result<Next, String> {
    set_status(args, status).map(|_| Next::Done)
}

fn need(args: &dyn Arguments, policy: &Policy, i: usize, size: usize, what: &str) -> Result<(), String> {
    let has = args.bytes(i)?.len();
    if has < size {
        return stop(too_short(args, policy, i, has, size, what));
    }
    Ok(())
}

fn bin_short_at(args: &dyn Arguments, policy: &Policy, i: usize, offset: usize) -> Result<i32, String> {
    let bytes = args.bytes(i)?;
    let Some(b) = bytes.get(offset..offset + 2) else {
        return stop(too_short(args, policy, i, bytes.len(), offset + 2, &format!("the PIC 9(4) COMP at byte {offset}")));
    };
    let b: [u8; 2] = b.try_into().expect("2 bytes");
    Ok(if args.is_little(i, offset, 2)? { u16::from_le_bytes(b) as i32 } else { u16::from_be_bytes(b) as i32 })
}

fn set_short_at(args: &mut dyn Arguments, i: usize, offset: usize, value: i32) -> Result<(), String> {
    let v = value as u16;
    let bytes = if args.is_little(i, offset, 2)? { v.to_le_bytes() } else { v.to_be_bytes() };
    args.set_bytes(i, offset, &bytes)
}

/// The buffer format of data name M7: `Some(false)` for format 1, `Some(true)` for format 2.
fn fmt2_of(b: u8, blank_is_one: bool) -> Option<bool> {
    match b {
        b'1' => Some(false),
        b'2' => Some(true),
        b' ' if blank_is_one => Some(false),
        _ => None,
    }
}

fn low_value(bytes: &[u8]) -> bool {
    bytes.iter().all(|&b| b == 0)
}

fn spaces(bytes: &[u8]) -> bool {
    bytes.iter().all(|&b| b == b' ')
}

fn item_refusal(what: &str, detail: &str, policy: &Policy) -> String {
    refusal(registry().decide("UTP031", policy), format!("{what} {detail}"))
}

fn order_refusal(what: &str, detail: &str, policy: &Policy) -> String {
    refusal(registry().decide("UTP030", policy), format!("{what} {detail}"))
}

/// A data name which the page asks to be spaces, and for which it gives no status code (UTP031).
fn need_spaces(args: &dyn Arguments, policy: &Policy, what: &str, i: usize, range: Range<usize>, name: &str, page: &str) -> Result<(), String> {
    let bytes = args.bytes(i)?;
    let Some(s) = bytes.get(range.clone()) else {
        return stop(too_short(args, policy, i, bytes.len(), range.end, &format!("the layout of its page up to byte {}", range.end)));
    };
    if !spaces(s) {
        return stop(item_refusal(what, &format!("with data name {name} not spaces, which {page} asks to be spaces and gives no status code for ({page})"), policy));
    }
    Ok(())
}

/// A numeric data name which the page asks to be 0, and for which it gives no status code (UTP031).
fn need_zero_long(args: &dyn Arguments, policy: &Policy, what: &str, i: usize, offset: usize, name: &str, page: &str) -> Result<(), String> {
    if long_at(args, policy, i, offset)? != 0 {
        return stop(item_refusal(what, &format!("with data name {name} not 0, which {page} asks to be 0 and gives no status code for ({page})"), policy));
    }
    Ok(())
}

/// The data names of CBLDCMCF('RECEIVE ') whose pages ask for spaces or 0 and give no status code (TCPI0069).
fn receive_items(args: &dyn Arguments, policy: &Policy, what: &str) -> Result<(), String> {
    for (name, range) in [("H", 44..48), ("I", 48..52), ("J", 52..56), ("K", 56..60), ("L", 60..68), ("M1", 68..72), ("M2", 72..80), ("M3", 80..84)] {
        need_spaces(args, policy, what, 0, range, name, "TCPI0069")?;
    }
    need_zero_long(args, policy, what, 0, 84, "M4", "TCPI0069")?;
    need_zero_long(args, policy, what, 0, 88, "M5", "TCPI0069")?;
    need_spaces(args, policy, what, 0, 92..93, "M6", "TCPI0069")?;
    need_spaces(args, policy, what, 1, 20..28, "R", "TCPI0069")
}

/// The data names of CBLDCMCF('SEND    ') and ('REPLY   ') which their TCP/IP pages ask for spaces or 0 and give no status code.
fn send_items(args: &dyn Arguments, policy: &Policy, what: &str, reply: bool) -> Result<(), String> {
    let page = if reply { "TCPI0071" } else { "TCPI0073" };
    need_spaces(args, policy, what, 0, 16..20, "C", page)?;
    need_spaces(args, policy, what, 0, 20..24, "D", page)?;
    need_zero_long(args, policy, what, 0, 40, "G", page)?;
    need_spaces(args, policy, what, 0, 60..68, "L", page)?;
    need_spaces(args, policy, what, 0, 72..80, "M2", page)?;
    need_spaces(args, policy, what, 0, 80..84, "M3", page)?;
    need_zero_long(args, policy, what, 0, 88, "M5", page)?;
    if reply {
        need_spaces(args, policy, what, 0, 52..56, "J", page)?;
        need_spaces(args, policy, what, 0, 68..72, "M1", page)?;
        need_spaces(args, policy, what, 1, 0..4, "O", page)?;
        need_spaces(args, policy, what, 1, 4..12, "P", page)?;
        need_spaces(args, policy, what, 1, 12..20, "Q", page)
    } else {
        need_spaces(args, policy, what, 1, 12..20, "Q", page)?;
        need_spaces(args, policy, what, 1, 20..28, "R", page)
    }
}

/// The data names of CBLDCMCF('TEMPGET ') and ('TEMPPUT ') whose pages ask for spaces or 0 and give no status code (PCBL0096, PCBL0097).
fn temp_items(args: &dyn Arguments, policy: &Policy, what: &str, page: &str) -> Result<(), String> {
    need_spaces(args, policy, what, 0, 16..20, "C", page)?;
    need_spaces(args, policy, what, 0, 20..24, "D", page)?;
    for (name, range) in [("H", 44..48), ("I", 48..52), ("J", 52..56), ("K", 56..60), ("L", 60..68), ("M1", 68..72), ("M2", 72..80), ("M3", 80..84)] {
        need_spaces(args, policy, what, 0, range, name, page)?;
    }
    need_zero_long(args, policy, what, 0, 84, "M4", page)?;
    need_zero_long(args, policy, what, 0, 88, "M5", page)?;
    need_spaces(args, policy, what, 0, 92..93, "M6", page)?;
    for (name, range) in [("O", 0..4), ("P", 4..12), ("Q", 12..20), ("R", 20..28)] {
        need_spaces(args, policy, what, 1, range, name, page)?;
    }
    Ok(())
}

/// CBLDCMCF: `what` is `CALL 'CBLDCMCF' with the request code '…' (page)`.
pub(super) fn execute(what: &str, code: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let policy = around.policy;
    // CBLDCRPC('OPEN    ') comes first (PCBL0124). CBLDCMCF('OPEN    ') and ('MAINLOOP') have 70901
    // for one which was not called (PCBL0082, PCBL0081); the other calls have no status code for it.
    if !session.open_called {
        if matches!(code, "OPEN" | "MAINLOOP") {
            return done(args, "70901");
        }
        return stop(before_open(what, policy));
    }
    // An OPEN of CBLDCRPC which failed was called too: every other program is UTP001.
    if session.state == State::NotOpened {
        return stop(before_open(what, policy));
    }
    if code == "OPEN" {
        return open(args, session, policy);
    }
    if session.mcf.state == McfState::Closed && code != "CLOSE" {
        return stop(order_refusal(what, "after CBLDCMCF('CLOSE   '), where the environment is closed and no page gives a status code for it (PCBL0077)", policy));
    }
    match code {
        "CLOSE" => close(what, args, session, policy),
        "MAINLOOP" => main_loop(what, args, session, around),
        "RECEIVE" => receive(what, args, session, around),
        "SEND" => send(what, args, session, around),
        "REPLY" => reply(what, args, session, around),
        "COMMIT" => commit(what, args, session, around),
        "ROLLBACK" => rollback(what, args, session, around),
        "CONTEND" => contend(what, args, session, around),
        "TEMPGET" => tempget(what, args, session, around),
        "TEMPPUT" => tempput(what, args, session, around),
        _ => unreachable!("every executed request code of CBLDCMCF is above"),
    }
}

/// CBLDCMCF('OPEN    ') (PCBL0082): id1 has C, S9(9) COMP, at byte 16 and D, X(12), at 20.
fn open(args: &mut dyn Arguments, session: &mut Session, policy: &Policy) -> Result<Next, String> {
    need(args, policy, 0, 32, "the data names of CBLDCMCF('OPEN    ') (PCBL0082)")?;
    let c = long_at(args, policy, 0, 16)?;
    let d = field(args, policy, 0, 20..32)?;
    // It was called, also if it failed: OPEN again gives 70901 ("すでに呼び出しています", PCBL0082).
    let again = std::mem::replace(&mut session.mcf.open_called, true);
    if c != 0 {
        return done(args, "70900");
    }
    if !low_value(&d) {
        return done(args, "72016");
    }
    if again {
        return done(args, "70901");
    }
    session.mcf.state = McfState::Opened;
    done(args, "00000")
}

/// CBLDCMCF('CLOSE   ') (PCBL0077): id1 has C, S9(9) COMP, at byte 16 and D, X(12), at 20.
fn close(what: &str, args: &mut dyn Arguments, session: &mut Session, policy: &Policy) -> Result<Next, String> {
    need(args, policy, 0, 32, "the data names of CBLDCMCF('CLOSE   ') (PCBL0077)")?;
    let c = long_at(args, policy, 0, 16)?;
    let d = field(args, policy, 0, 20..32)?;
    if c != 0 {
        // The page asks for 0 in data name C and gives no status code for another value.
        return stop(item_refusal(what, "with data name C not 0, which PCBL0077 asks to be 0 and gives no status code for (PCBL0077)", policy));
    }
    if !low_value(&d) {
        return done(args, "72016");
    }
    if session.mcf.state != McfState::Opened {
        return stop(order_refusal(what, "without a successful CBLDCMCF('OPEN    ') before it, or after CBLDCMCF('CLOSE   ') already (PCBL0082, PCBL0077)", policy));
    }
    session.mcf.state = McfState::Closed;
    done(args, "00000")
}

/// CBLDCMCF('MAINLOOP') (PCBL0081): id1 has C, X(16), at byte 16.
fn main_loop(what: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let policy = around.policy;
    need(args, policy, 0, 32, "the data names of CBLDCMCF('MAINLOOP') (PCBL0081)")?;
    let c = field(args, policy, 0, 16..32)?;
    if !low_value(&c) {
        return done(args, "72016");
    }
    if session.mcf.state != McfState::Opened {
        return stop(order_refusal(what, "without a successful CBLDCMCF('OPEN    ') before it (PCBL0082, PCBL0081)", policy));
    }
    if session.main_loop {
        return stop(order_refusal(what, "more than once in one process (PCBL0081)", policy));
    }
    if session.in_transaction {
        return stop(format!("not supported: {what} in a transaction, which the run does not execute; the MHP processes each message in a transaction of its own (PROG0112 of 3000-3-D51-A0)"));
    }
    let Some(messages) = &around.opentp1.mcf.messages else {
        return stop(format!("{what} gets the messages of [[opentp1.mcf-messages]], which the description of the input does not have; mcf-messages = [] is for none"));
    };
    session.main_loop = true;
    Ok(Next::McfMainLoop(messages.clone()))
}

/// The date and time which RECEIVE gives in data names E and F (TCPI0069).
fn arrival(svc: &Serving, around: &Around) -> Result<(Vec<u8>, Vec<u8>), String> {
    let date = match &svc.message.date {
        Some(d) => d.clone(),
        None => {
            let Some(now) = around.now else {
                return stop("the program needs the date or time of a received message, but there is no `now` in the description of the input, and no date or time in the message".into());
            };
            format!("{:08}", now.date())
        }
    };
    let time = match &svc.message.time {
        Some(t) => t.clone(),
        None => {
            let Some(now) = around.now else {
                return stop("the program needs the date or time of a received message, but there is no `now` in the description of the input, and no date or time in the message".into());
            };
            format!("{:02}{:02}{:02}00", now.hour, now.minute, now.second)
        }
    };
    Ok((date.into_bytes(), time.into_bytes()))
}

/// CBLDCMCF('RECEIVE ') with the TCP/IP form (PCBL0083, TCPI0069): id1 is 108 bytes, id2 56,
/// id3 has U at 0, V at 4 (format 2: 2) and the segment at 12 (format 2: 4).
fn receive(what: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let policy = around.policy;
    need(args, policy, 0, 108, "the data names of CBLDCMCF('RECEIVE ') (TCPI0069)")?;
    need(args, policy, 1, 56, "the data names of CBLDCMCF('RECEIVE ') (TCPI0069)")?;
    receive_items(args, policy, what)?;

    let head = args.bytes(0)?;
    let second = args.bytes(1)?;
    let c = &head[16..20];
    let d = &head[20..24];
    let n = &head[94..108];
    let t = &second[28..56];
    let g = long_at(args, policy, 0, 40)?;
    let Some(fmt2) = fmt2_of(head[93], true) else { return done(args, "72016") };
    if d != b"    " || !low_value(n) || !low_value(t) {
        return done(args, "72016");
    }
    if !spaces(&second[0..4]) {
        return done(args, "72024");
    }
    if c != b"FRST" && c != b"SEG " {
        return done(args, "72025");
    }
    let least = if fmt2 { 5 } else { 9 };
    if g < least {
        return done(args, "72036");
    }

    // SPP cannot call RECEIVE (PCBL0083, TCPI0069 72000); only an MHP service program can.
    let Some(svc) = session.mcf.service.as_mut() else {
        if session.serving {
            return done(args, "72000");
        }
        return done(args, "72000");
    };
    if svc.committed || svc.at_end {
        return done(args, "72000");
    }
    if c == b"SEG " {
        if !svc.received {
            return done(args, "72000");
        }
        // TP1/NET/TCP/IP receives every message as one segment: after it, another SEG gives 71001,
        // and after that a call gives 72000 (TCPI0069).
        svc.at_end = true;
        return done(args, "71001");
    }
    if svc.received {
        return done(args, "71000");
    }
    // First segment of a single-segment message.
    let (date, time) = arrival(svc, around)?;
    let data = svc.message.data.clone();
    let terminal = svc.message.terminal.clone();
    let wstart = if fmt2 { 4 } else { 12 };
    // TCPI0069, figure ZU020400 and PCBL0083: format 1 has G-8 bytes of segment in W and needs
    // 4+G bytes of id3; format 2 has G-4 (at most 32763) in W and needs G bytes.
    let (cap, item) = if fmt2 { (((g - 4) as usize).min(32763), g as usize) } else { ((g - 8) as usize, 4 + g as usize) };
    need(args, policy, 2, item, "the data names of CBLDCMCF('RECEIVE ') (TCPI0069)")?;
    let copied = data.len().min(cap);
    let status = if data.len() > cap { "72013" } else { "00000" };
    args.set_bytes(0, 24, &date)?;
    args.set_bytes(0, 32, &time)?;
    let mut padded = terminal.into_bytes();
    padded.resize(8, b' ');
    args.set_bytes(1, 4, &padded)?;
    if fmt2 {
        set_short_at(args, 2, 0, (copied + 4) as i32)?;
    } else {
        set_long_at(args, 2, 0, copied as i32)?;
    }
    if copied > 0 {
        args.set_bytes(2, wstart, &data[..copied])?;
    }
    svc.received = true;
    done(args, status)
}

/// Where data name V of SEND asks for the event SCMPEVT: the byte, counted from 0, whose bit X"10" does it, and the platforms.
/// The figures of pp. 238 and 239 of 3000-3-D70-60 number the bits of V from the right end: bit 4 on AIX and HP-UX; on Linux
/// and Windows bit 28 of the 8 bytes of format 1 and bit 12 of the 2 bytes of format 2. The description does not say on which
/// platform the system is, so either of them counts.
fn completion_event(v: &[u8], fmt2: bool) -> Option<(usize, &'static str)> {
    let places = if fmt2 { [(1, "AIX and HP-UX"), (0, "Linux and Windows")] } else { [(7, "AIX and HP-UX"), (4, "Linux and Windows")] };
    places.into_iter().find(|&(byte, _)| v[byte] & 0x10 != 0)
}

/// CBLDCMCF('SEND    ') with the TCP/IP form (PCBL0088, TCPI0073): id1 108 bytes, id2 56, id3
/// has U at 0, V at 4 (format 2: 2) and the segment at 12 (format 2: 4).
fn send(what: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let policy = around.policy;
    need(args, policy, 0, 108, "the data names of CBLDCMCF('SEND    ') (TCPI0073)")?;
    need(args, policy, 1, 56, "the data names of CBLDCMCF('SEND    ') (TCPI0073)")?;
    let payload = match send_fields(what, args, around, false)? {
        Ok(payload) => payload,
        Err(status) => return done(args, status),
    };
    // Where SEND is called from: an MHP service program after RECEIVE, or an SPP service program in
    // a transaction (TCPI0073 72000). The latter is not executed by the run.
    if let Some(svc) = session.mcf.service.as_mut() {
        if !svc.received || svc.committed {
            return done(args, "72000");
        }
    } else if session.serving {
        if !session.in_transaction {
            return done(args, "72000");
        }
        return stop(format!("not supported: {what} in a service program of an SPP, which the run does not execute; nothing of the call was executed"));
    } else {
        return done(args, "72000");
    }
    if !around.opentp1.mcf.no_events {
        let fmt2 = args.bytes(0)?[93] == b'2';
        let v = field(args, policy, 2, if fmt2 { 2..4 } else { 4..12 })?;
        if let Some((byte, platforms)) = completion_event(&v, fmt2) {
            return stop(format!(
                "not supported: {what} with the bit X\"10\" of byte {} of data name V, which asks for the MCF event SCMPEVT on {platforms} (pp. 238 and 239 of 3000-3-D70-60), and the description does not say whether the system has an MHP for it. The run does not know the platform of the system, so the bit counts on every platform. If the system has no MHP for any MCF event, write mcf-events = [] in [opentp1]; if it has one for SCMPEVT, the run cannot go on here, as it does not carry out that MHP; nothing of the call was executed",
                byte + 1
            ));
        }
    }
    let target = args.bytes(1)?[4..12].to_vec();
    let target = String::from_utf8_lossy(up_to_space(&target)).to_string();
    session.mcf.outgoing.push(format!("OpenTP1: MCF SEND to {target}, {}", shown_bytes(&payload)));
    done(args, "00000")
}

/// Validates the data names of SEND and REPLY (TCPI0071, TCPI0073), and gives the bytes of the
/// segment. An inner `Err(status)` is the status code to return; an outer `Err` is a refusal or an
/// error.
fn send_fields(what: &str, args: &mut dyn Arguments, around: &Around, reply: bool) -> Result<Result<Vec<u8>, &'static str>, String> {
    let policy = around.policy;
    send_items(args, policy, what, reply)?;
    let head = args.bytes(0)?;
    let second = args.bytes(1)?;
    let Some(fmt2) = fmt2_of(head[93], true) else { return Ok(Err("72016")) };
    if !low_value(&head[94..108]) || !low_value(&second[28..56]) {
        return Ok(Err("72016"));
    }
    if &head[44..48] != b"EMI " {
        return Ok(Err("72026"));
    }
    if !spaces(&head[48..52]) {
        return Ok(Err("72020"));
    }
    // K: SEQ, NSEQ or spaces (TCPI0071, TCPI0073).
    if !matches!(&head[56..60], b"SEQ " | b"NSEQ" | b"    ") {
        return Ok(Err("72017"));
    }
    if !spaces(&head[92..93]) {
        return Ok(Err("72019"));
    }
    let m4 = long_at(args, policy, 0, 84)?;
    if m4 != 0 && m4 != 16 {
        return Ok(Err("72016"));
    }
    if fmt2 && m4 == 16 {
        return Ok(Err("72016"));
    }
    if !reply {
        // J is NORM, PRIO or spaces; M1 is spaces (TCPI0073).
        if !matches!(&head[52..56], b"NORM" | b"PRIO" | b"    ") {
            return Ok(Err("72016"));
        }
        if !spaces(&head[68..72]) {
            return Ok(Err("72016"));
        }
        if &second[0..4] != b"OUT " {
            return Ok(Err("72024"));
        }
        let name = up_to_space(&second[4..12]);
        let name = String::from_utf8_lossy(name);
        if around.opentp1.mcf.terminal_of(name.as_ref()).is_none() {
            return Ok(Err("72001"));
        }
    }
    let wstart = if fmt2 { 4 } else { 12 };
    let raw_u = if fmt2 { bin_short_at(args, policy, 2, 0)? } else { long_at(args, policy, 2, 0)? };
    let length = if fmt2 {
        if raw_u <= 4 {
            return Ok(Err("72041"));
        }
        if raw_u > 32004 {
            return Ok(Err("71002"));
        }
        raw_u - 4
    } else {
        if raw_u <= 0 {
            return Ok(Err("72041"));
        }
        let limit = if m4 == 0 { 32000 } else { 1_048_576 };
        if raw_u > limit {
            return Ok(Err("71002"));
        }
        raw_u
    };
    let payload = field(args, policy, 2, wstart..wstart + length as usize)?;
    let _ = what;
    Ok(Ok(payload))
}

/// CBLDCMCF('REPLY   ') with the TCP/IP form (PCBL0085, TCPI0071).
fn reply(what: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let policy = around.policy;
    need(args, policy, 0, 108, "the data names of CBLDCMCF('REPLY   ') (TCPI0071)")?;
    need(args, policy, 1, 56, "the data names of CBLDCMCF('REPLY   ') (TCPI0071)")?;
    let payload = match send_fields(what, args, around, true)? {
        Ok(payload) => payload,
        Err(status) => return done(args, status),
    };
    let next = args.bytes(1)?[20..28].to_vec();
    let next = up_to_space(&next).to_vec();
    let (received, committed, kind, terminal, contended, replied_next) = {
        let Some(s) = session.mcf.service.as_ref() else {
            if session.serving {
                return done(args, "72000");
            }
            return done(args, "72000");
        };
        (s.received, s.committed, s.app.kind, s.message.terminal.clone(), s.contended, s.replied_next.clone())
    };
    if !received || committed || kind == AppType::NoAns {
        return done(args, "72000");
    }
    // TCPI0071 72011: an application which is not of type cont sets a next-start application.
    if kind != AppType::Cont && !next.is_empty() {
        return done(args, "72011");
    }
    let Some(term) = around.opentp1.mcf.terminal_of(&terminal) else { unreachable!("checked before the run") };
    if !term.reply {
        return done(args, "72001");
    }
    if contended && !next.is_empty() {
        return done(args, "72044");
    }
    let mut next_name = None;
    if !next.is_empty() {
        let name = String::from_utf8_lossy(&next).to_string();
        let Some(app) = around.opentp1.mcf.application_of(&name) else { return done(args, "72047") };
        if app.kind != AppType::Cont {
            return done(args, "72045");
        }
        if let Some(prev) = &replied_next {
            if prev != &name {
                return done(args, "72046");
            }
        }
        next_name = Some(name);
    }
    if let Some(svc) = session.mcf.service.as_mut() {
        svc.replied = true;
        if let Some(name) = next_name {
            svc.replied_next = Some(name);
        }
    }
    session.mcf.outgoing.push(format!("OpenTP1: MCF REPLY to {terminal}, {}", shown_bytes(&payload)));
    done(args, "00000")
}

/// CBLDCMCF('COMMIT  ') (PCBL0078): id1 has C, X(16), at byte 16.
fn commit(what: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let policy = around.policy;
    need(args, policy, 0, 32, "the data names of CBLDCMCF('COMMIT  ') (PCBL0078)")?;
    let c = field(args, policy, 0, 16..32)?;
    if !low_value(&c) {
        return stop(item_refusal(what, "with data name C not LOW-VALUE, which PCBL0078 asks to be LOW-VALUE and gives no status code for (PCBL0078)", policy));
    }
    let (kind, transaction, received, committed) = {
        let Some(s) = session.mcf.service.as_ref() else {
            if session.serving {
                return done(args, "72000");
            }
            return done(args, "72000");
        };
        (s.app.kind, s.transaction, s.received, s.committed)
    };
    if kind != AppType::NoAns || !transaction || !received || committed {
        return done(args, "72000");
    }
    // A commit sends what SEND and REPLY put out; one which can only roll back sends nothing
    // (PROG0107: a rollback invalidates every segment put out).
    let rolls_back = session.rollback_only;
    let old = session.transaction;
    around.files.ended(around.opentp1, old, !rolls_back)?;
    if rolls_back {
        session.mcf.outgoing.clear();
    } else if !session.mcf.outgoing.is_empty() {
        let lines: Vec<String> = session.mcf.outgoing.drain(..).collect();
        for line in lines {
            writeln!(around.log, "{line}").map_err(|e| e.to_string())?;
        }
    }
    session.locks.clear();
    session.chained.clear();
    (session.without_answer, session.branch_rolled_back) = (false, false);
    session.rollback_only = false;
    // A new global transaction starts (PCBL0078).
    session.transaction = super::next_transaction();
    session.branch_id = session.transaction;
    if let Some(svc) = session.mcf.service.as_mut() {
        svc.committed = true;
        svc.received = false;
    }
    done(args, if rolls_back { "70906" } else { "00000" })
}

/// CBLDCMCF('ROLLBACK') (PCBL0087): id1 has C, X(4), at byte 16 and D, X(12), at 20.
fn rollback(what: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let policy = around.policy;
    need(args, policy, 0, 32, "the data names of CBLDCMCF('ROLLBACK') (PCBL0087)")?;
    let head = args.bytes(0)?;
    let c = &head[16..20];
    if !low_value(&head[20..32]) {
        return done(args, "72016");
    }
    if !matches!(c, b"RTRY" | b"RTN " | b"NRTN") {
        return done(args, "72027");
    }
    let (transaction, received, committed) = {
        let Some(s) = session.mcf.service.as_ref() else {
            if session.serving {
                return done(args, "72000");
            }
            return done(args, "72000");
        };
        (s.transaction, s.received, s.committed)
    };
    if !transaction || !received || committed {
        return done(args, "72000");
    }
    if c != b"RTN " {
        let action = if c == b"RTRY" { "RTRY" } else { "NRTN" };
        return stop(format!(
            "not supported: {what} with data name C '{action}': the MHP ends or is rescheduled, which the run does not execute (PCBL0087); nothing of the call was executed"
        ));
    }
    let old = session.transaction;
    around.files.ended(around.opentp1, old, false)?;
    session.mcf.outgoing.clear();
    session.locks.clear();
    session.foreign.clear();
    session.chained.clear();
    (session.without_answer, session.branch_rolled_back) = (false, false);
    session.rollback_only = false;
    // "あとの処理は，別のトランザクションとして処理します" (PCBL0087).
    session.transaction = super::next_transaction();
    session.branch_id = session.transaction;
    if let Some(svc) = session.mcf.service.as_mut() {
        svc.committed = true;
        svc.received = false;
        let (terminal, before) = (svc.message.terminal.clone(), svc.temp_before.take());
        // "一時記憶データの更新要求が取り消され" (2.3.5 (4)(d), pp. 94 and 95 of 3000-3-D70-60).
        session.mcf.temps.retain(|(t, _)| t != &terminal);
        session.mcf.temps.extend(before.map(|data| (terminal, data)));
    }
    done(args, "00000")
}

/// CBLDCMCF('CONTEND ') with the TCP/IP form (PCBL0079, TCPI0068): id1 has C, X(16), at byte 16.
fn contend(_what: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let policy = around.policy;
    need(args, policy, 0, 32, "the data names of CBLDCMCF('CONTEND ') (TCPI0068)")?;
    let c = field(args, policy, 0, 16..32)?;
    if !low_value(&c) {
        return done(args, "72016");
    }
    let (kind, received, committed, contended, replied_next, terminal) = {
        let Some(s) = session.mcf.service.as_ref() else {
            if session.serving {
                return done(args, "72000");
            }
            return done(args, "72000");
        };
        (s.app.kind, s.received, s.committed, s.contended, s.replied_next.is_some(), s.message.terminal.clone())
    };
    if kind != AppType::Cont {
        return done(args, "72101");
    }
    if !received || committed {
        return done(args, "72000");
    }
    if contended {
        return done(args, "72107");
    }
    if replied_next {
        return done(args, "72111");
    }
    if let Some(svc) = session.mcf.service.as_mut() {
        svc.contended = true;
    }
    session.mcf.temps.retain(|(t, _)| t != &terminal);
    done(args, "00000")
}

/// CBLDCMCF('TEMPGET ') (PCBL0096): id1 108 bytes, id2 56; id3 has T at 0, U at 4 (format 2: 2)
/// and V at 12 (format 2: 6).
fn tempget(what: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let policy = around.policy;
    need(args, policy, 0, 108, "the data names of CBLDCMCF('TEMPGET ') (PCBL0096)")?;
    need(args, policy, 1, 56, "the data names of CBLDCMCF('TEMPGET ') (PCBL0096)")?;
    temp_items(args, policy, what, "PCBL0096")?;
    let head = args.bytes(0)?;
    let second = args.bytes(1)?;
    if !low_value(&head[94..108]) || !low_value(&second[28..56]) {
        return done(args, "72016");
    }
    let Some(fmt2) = fmt2_of(head[93], false) else {
        return stop(item_refusal(what, "with data name M7 not '1' or '2', which PCBL0096 asks for and gives no status code for (PCBL0096)", policy));
    };
    let g = long_at(args, policy, 0, 40)?;
    let least = if fmt2 { 7 } else { 9 };
    if g < least {
        return done(args, "72036");
    }
    let most = if fmt2 { 32_006 } else { 32_008 };
    if g > most {
        return stop(item_refusal(what, &format!("with data name G above {most}, which PCBL0096 asks to be {least} to {most} and gives no status code for (PCBL0096)"), policy));
    }
    let (kind, received, committed, contended, terminal, tempsize) = {
        let Some(s) = session.mcf.service.as_ref() else {
            if session.serving {
                return done(args, "72000");
            }
            return done(args, "72000");
        };
        (s.app.kind, s.received, s.committed, s.contended, s.message.terminal.clone(), s.app.tempsize)
    };
    if kind != AppType::Cont {
        return done(args, "72101");
    }
    if !received || committed {
        return done(args, "72106");
    }
    if contended {
        return done(args, "72107");
    }
    if !session.mcf.temps.iter().any(|(t, _)| t == &terminal) {
        session.mcf.temps.push((terminal.clone(), vec![0; tempsize]));
    }
    let temp = session.mcf.temps.iter().find(|(t, _)| t == &terminal).expect("just added").1.clone();
    let capacity = if fmt2 { (g as usize).saturating_sub(6) } else { (g as usize).saturating_sub(8) };
    let wstart = if fmt2 { 6 } else { 12 };
    need(args, policy, 2, wstart + capacity, "the data names of CBLDCMCF('TEMPGET ') (PCBL0096)")?;
    let copied = temp.len().min(capacity);
    let status = if temp.len() > capacity { "72013" } else { "00000" };
    let reported = if fmt2 { temp.len() + 6 } else { temp.len() };
    if fmt2 {
        set_short_at(args, 2, 0, reported as i32)?;
    } else {
        set_long_at(args, 2, 0, reported as i32)?;
    }
    if copied > 0 {
        args.set_bytes(2, wstart, &temp[..copied])?;
    }
    if let Some(svc) = session.mcf.service.as_mut() {
        svc.temp_got = true;
    }
    done(args, status)
}

/// CBLDCMCF('TEMPPUT ') (PCBL0097): id1 108 bytes, id2 56; id3 has T at 0, U at 4 (format 2: 2)
/// and V at 12 (format 2: 6).
fn tempput(what: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let policy = around.policy;
    need(args, policy, 0, 108, "the data names of CBLDCMCF('TEMPPUT ') (PCBL0097)")?;
    need(args, policy, 1, 56, "the data names of CBLDCMCF('TEMPPUT ') (PCBL0097)")?;
    temp_items(args, policy, what, "PCBL0097")?;
    need_zero_long(args, policy, what, 0, 40, "G", "PCBL0097")?;
    let head = args.bytes(0)?;
    let second = args.bytes(1)?;
    if !low_value(&head[94..108]) || !low_value(&second[28..56]) {
        return done(args, "72016");
    }
    let Some(fmt2) = fmt2_of(head[93], false) else {
        return stop(item_refusal(what, "with data name M7 not '1' or '2', which PCBL0097 asks for and gives no status code for (PCBL0097)", policy));
    };
    let raw = if fmt2 { bin_short_at(args, policy, 2, 0)? } else { long_at(args, policy, 2, 0)? };
    let (kind, received, committed, contended, temp_got, tempsize, terminal) = {
        let Some(s) = session.mcf.service.as_ref() else {
            if session.serving {
                return done(args, "72000");
            }
            return done(args, "72000");
        };
        (s.app.kind, s.received, s.committed, s.contended, s.temp_got, s.app.tempsize, s.message.terminal.clone())
    };
    if kind != AppType::Cont {
        return done(args, "72101");
    }
    if !received || committed {
        return done(args, "72106");
    }
    if contended {
        return done(args, "72107");
    }
    if !temp_got {
        return done(args, "72105");
    }
    let length = if fmt2 {
        if raw <= 6 {
            return done(args, "72035");
        }
        raw - 6
    } else {
        if raw <= 0 {
            return done(args, "72035");
        }
        raw
    };
    if length as usize > tempsize {
        return done(args, "72035");
    }
    let wstart = if fmt2 { 6 } else { 12 };
    let data = field(args, policy, 2, wstart..wstart + length as usize)?;
    match session.mcf.temps.iter_mut().find(|(t, _)| t == &terminal) {
        Some((_, temp)) => *temp = data,
        None => session.mcf.temps.push((terminal, data)),
    }
    done(args, "00000")
}
