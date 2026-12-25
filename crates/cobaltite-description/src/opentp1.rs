//! Hitachi OpenTP1: `CALL 'CBLDCRPC' USING ...` and the other programs of its COBOL interface,
//! with `[opentp1]` in the description of the input (docs/using/input/README.md, "OpenTP1").
//!
//! What each call does rests on its page of OpenTP1 Version 7 プログラム作成リファレンス
//! COBOL言語編 3000-3-D55-A0 (2024-04), whose page IDs are the names of its HTML pages (PCBL….HTM):
//! the first parameter starts with the request code, `PIC X(8)`, and the status code, `PIC X(5)`,
//! which gets five digits (PCBL0027). Every program and request code of the manual is either
//! executed here, or refused with its page before anything of the call is done:
//!
//! - programs of which nothing is executed are refused before the run starts, by the name of a
//!   CALL by a literal ([`refused_program`]);
//! - a request code which is refused is known only when the call is made, so the run stops there.
//!
//! A run is one process of OpenTP1 (a SUP, or a client of RPC): there is no other process to
//! contend with for locks, and the services which it calls are answered by `services` of
//! `[opentp1]`. What the program does against a rule which a page states (such as calling
//! `CBLDCRPC('OPEN    ')` first, PCBL0124) stops the run, naming the page, where the page gives no
//! status code for it: the points UTP001 to UTP005 (docs/unspecified-behaviour.md).

use std::io::Write;

use toml_edit::{Item, TableLike};

use super::mq::Arguments;
use cobaltite_rules::unspecified::{registry, Decision, Policy};

use super::{tables, text, unknown, yes_or_no, Read};

/// `[opentp1]` of the description.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenTp1 {
    /// `atomic-update`: whether the UAP has the transaction attribute, as `atomic_update` of its
    /// user service definition says, which CBLDCTRN needs (PCBL0139); `None` if it is not said.
    pub atomic_update: Option<bool>,
    /// What the services which the program calls by `CBLDCRPC('CALL    ')` give back.
    pub services: Vec<Service>,
}

/// `[[opentp1.services]]`: a service of an SPP which is not among the programs of the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Service {
    pub group: String,
    pub name: String,
    pub answer: Answer,
    /// `atomic-update`: `atomic_update` of the user service definition of the group, whether its
    /// service joins the transaction of the UAP which calls it (PROG0061 of 3000-3-D51-A0). `Y`
    /// where nothing says it (DEFI0133 of システム定義 3000-3-D52-C0).
    pub atomic_update: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The answer of the service program, its bytes; its length is the length of the answer.
    Bytes(Vec<u8>),
    /// The status code which OpenTP1 gives instead, one of those of PCBL0114 other than 00000.
    Status(String),
}

/// The status codes of `CBLDCRPC('CALL    ')` other than 00000 (PCBL0114).
const RPC_STATUSES: [&str; 31] = [
    "00301", "00302", "00304", "00306", "00307", "00308", "00309", "00310", "00311", "00312", "00313", "00314", "00315", "00316", "00317", "00318", "00319", "00320", "00323",
    "00324", "00325", "00326", "00327", "00328", "00329", "00356", "00366", "00367", "00370", "00372", "00378",
];

impl OpenTp1 {
    pub(crate) fn read(table: &dyn TableLike) -> Read<OpenTp1> {
        let mut out = OpenTp1::default();
        for (key, item) in table.iter() {
            match key {
                "atomic-update" => out.atomic_update = Some(yes_or_no(key, item)?),
                "services" => {
                    for (t, span) in tables(key, item)? {
                        let s = Service::read(t, span.clone())?;
                        if out.services.iter().any(|o| o.group == s.group && o.name == s.name) {
                            return Err((format!("services has the service {} of the group {} more than once", s.name, s.group), span));
                        }
                        // The user service definition is one for the service group (DEFI0138 of 3000-3-D52-D0).
                        let other = |o: &&Service| o.group == s.group && o.atomic_update.is_some_and(|a| s.atomic_update.is_some_and(|b| a != b));
                        if let Some(o) = out.services.iter().find(other) {
                            return Err((format!("the services {} and {} of the group {} have different atomic-update, which is one for a service group", o.name, s.name, s.group), span));
                        }
                        out.services.push(s);
                    }
                }
                _ => return Err(unknown(key, "opentp1", item)),
            }
        }
        Ok(out)
    }

    /// Whether the services of `group` join the transaction of the caller.
    fn joins(&self, group: &[u8]) -> bool {
        self.services.iter().filter(|s| s.group.as_bytes() == group).find_map(|s| s.atomic_update).unwrap_or(true)
    }
}

impl Service {
    fn read(table: &dyn TableLike, span: Option<std::ops::Range<usize>>) -> Read<Service> {
        let (mut group, mut name, mut answer, mut atomic_update) = (None, None, None, None);
        let name_of = |key: &str, item: &Item| -> Read<String> {
            let t = text(key, item)?;
            // At most 31 characters of ASCII, without spaces, as data names E and F take them (PCBL0114).
            if t.is_empty() || t.len() > 31 || !t.bytes().all(|b| b.is_ascii_graphic()) {
                return Err((format!("{key} must be 1 to 31 characters of ASCII without spaces, as a service name and a service group name are (PCBL0114)"), item.span()));
            }
            Ok(t)
        };
        for (key, item) in table.iter() {
            match key {
                "group" => group = Some(name_of(key, item)?),
                "name" => name = Some(name_of(key, item)?),
                "atomic-update" => atomic_update = Some(yes_or_no(key, item)?),
                "answer" | "answer-hex" | "status" if answer.is_some() => {
                    return Err(("a service has one of answer, answer-hex and status".into(), item.span()));
                }
                "answer" => {
                    let t = text(key, item)?;
                    // The bytes of other characters depend on the encoding of the program.
                    if !t.is_ascii() {
                        return Err(("answer can only have characters of ASCII; others can be given as answer-hex".into(), item.span()));
                    }
                    answer = Some(Answer::Bytes(t.into_bytes()));
                }
                "answer-hex" => {
                    let t = text(key, item)?;
                    let digits: Option<Vec<u8>> = t.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect();
                    match digits {
                        Some(d) if d.len() % 2 == 0 => answer = Some(Answer::Bytes(d.chunks(2).map(|p| p[0] << 4 | p[1]).collect())),
                        _ => return Err(("answer-hex must be pairs of hexadecimal digits".into(), item.span())),
                    }
                }
                "status" => {
                    let t = text(key, item)?;
                    if !RPC_STATUSES.contains(&t.as_str()) {
                        return Err((format!("status {t} is not a status code of CBLDCRPC('CALL    ') other than 00000 (PCBL0114); the answer of a service which ends normally is answer"), item.span()));
                    }
                    answer = Some(Answer::Status(t));
                }
                _ => return Err(unknown(key, "a service of opentp1", item)),
            }
        }
        let (Some(group), Some(name)) = (group, name) else { return Err(("a service of opentp1 needs group and name".into(), span)) };
        let answer = answer.ok_or_else(|| (format!("the service {name} of the group {group} needs answer, answer-hex or status"), span.clone()))?;
        Ok(Service { group, name, answer, atomic_update })
    }
}

// -- the programs and request codes -------------------------------------------

/// What a program or a request code of the manual is in a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// Executed.
    Executed,
    /// Executed in part: see [`REQUESTS`].
    InPart,
    /// Not executed yet (it is in the implementation of OpenTP1, T0589's later pieces).
    NotYet,
    /// Refused, for this reason.
    Refused(&'static str),
}

/// A program of the COBOL interface, with its page.
#[derive(Debug)]
pub struct Program {
    pub name: &'static str,
    pub page: &'static str,
    pub does: Does,
}

const ASYNCHRONOUS: &str = "asynchronous RPC is not executed";
const ADMINISTRATION: &str = "it needs the OpenTP1 system around the process, which a run does not have";

/// The programs of PCBL0032 to PCBL0147 and PCBL0190, and the calls of XATMI (PCBL0164) and TX
/// (PCBL0178), with the page which introduces them (or their own page).
pub const PROGRAMS: [Program; 40] = [
    Program { name: "CBLDCADM", page: "PCBL0032", does: Does::InPart },
    Program { name: "CBLDCADT", page: "PCBL0036", does: Does::Refused("the audit log is not written by a run") },
    Program { name: "CBLDCDAM", page: "PCBL0038", does: Does::NotYet },
    Program { name: "CBLDCDMB", page: "PCBL0038", does: Does::Refused("the block access of DAM files ('DCDAMINT') is not executed") },
    Program { name: "CBLDCIST", page: "PCBL0057", does: Does::Refused("the internode shared table (IST) is not executed") },
    Program { name: "CBLDCJNL", page: "PCBL0062", does: Does::NotYet },
    Program { name: "CBLDCJUP", page: "PCBL0064", does: Does::Refused("the journal files of OpenTP1 which it edits are not there in a run") },
    Program { name: "CBLDCLCK", page: "PCBL0068", does: Does::InPart },
    Program { name: "CBLDCLOG", page: "PCBL0072", does: Does::InPart },
    Program { name: "CBLDCMCF", page: "PCBL0074", does: Does::NotYet },
    Program { name: "CBLDCPRF", page: "PCBL0106", does: Does::Refused("the performance verification trace is not written by a run") },
    Program { name: "CBLDCRAP", page: "PCBL0109", does: Does::Refused("the remote API function is not executed") },
    Program { name: "CBLDCRPC", page: "PCBL0113", does: Does::InPart },
    Program { name: "CBLDCRSV", page: "PCBL0129", does: Does::NotYet },
    Program { name: "CBLDCRTS", page: "PCBL0130", does: Does::Refused("the real-time statistics service is not executed") },
    Program { name: "CBLDCTAM", page: "PCBL0132", does: Does::NotYet },
    Program { name: "CBLDCTRN", page: "PCBL0138", does: Does::InPart },
    Program { name: "CBLDCUTO", page: "PCBL0146", does: Does::Refused("the online tester is not executed") },
    Program { name: "CBLDCXAT", page: "PCBL0190", does: Does::Refused("associations of OSI TP are not executed") },
    Program { name: "TPACALL", page: "PCBL0166", does: Does::Refused(ASYNCHRONOUS) },
    Program { name: "TPADVERTISE", page: "PCBL0167", does: Does::Refused(ADMINISTRATION) },
    Program { name: "TPCALL", page: "PCBL0168", does: Does::NotYet },
    Program { name: "TPCANCEL", page: "PCBL0169", does: Does::Refused(ASYNCHRONOUS) },
    Program { name: "TPCONNECT", page: "PCBL0170", does: Does::Refused("conversational services are not executed") },
    Program { name: "TPDISCON", page: "PCBL0171", does: Does::Refused("conversational services are not executed") },
    Program { name: "TPGETRPLY", page: "PCBL0172", does: Does::Refused(ASYNCHRONOUS) },
    Program { name: "TPRECV", page: "PCBL0173", does: Does::Refused("conversational services are not executed") },
    Program { name: "TPRETURN", page: "PCBL0174", does: Does::NotYet },
    Program { name: "TPSEND", page: "PCBL0175", does: Does::Refused("conversational services are not executed") },
    Program { name: "TPSVCSTART", page: "PCBL0176", does: Does::NotYet },
    Program { name: "TPUNADVERTISE", page: "PCBL0177", does: Does::Refused(ADMINISTRATION) },
    Program { name: "TXBEGIN", page: "PCBL0180", does: Does::NotYet },
    Program { name: "TXCLOSE", page: "PCBL0181", does: Does::NotYet },
    Program { name: "TXCOMMIT", page: "PCBL0182", does: Does::NotYet },
    Program { name: "TXINFORM", page: "PCBL0183", does: Does::NotYet },
    Program { name: "TXOPEN", page: "PCBL0184", does: Does::NotYet },
    Program { name: "TXROLLBACK", page: "PCBL0185", does: Does::NotYet },
    Program { name: "TXSETCOMMITRET", page: "PCBL0186", does: Does::NotYet },
    Program { name: "TXSETTIMEOUT", page: "PCBL0187", does: Does::NotYet },
    Program { name: "TXSETTRANCTL", page: "PCBL0188", does: Does::NotYet },
];

/// A request code of a program which is executed in part, with its page.
#[derive(Debug)]
pub struct Request {
    pub program: &'static str,
    pub code: &'static str,
    pub page: &'static str,
    pub does: Does,
}

const fn r(program: &'static str, code: &'static str, page: &'static str, does: Does) -> Request {
    Request { program, code, page, does }
}

const E: Does = Does::Executed;
const SYSTEM: Does = Does::Refused("it tells or sets what the OpenTP1 system around the process has, which a run does not have");

/// The request codes of the programs executed in part, with their pages (the table of contents
/// of 3000-3-D55-A0, PCBL0032 to PCBL0145).
pub const REQUESTS: [Request; 29] = [
    r("CBLDCADM", "COMMAND", "PCBL0033", Does::Refused("it executes an operation command of OpenTP1, which a run does not have")),
    r("CBLDCADM", "COMPLETE", "PCBL0034", E),
    r("CBLDCADM", "STATUS", "PCBL0035", SYSTEM),
    r("CBLDCLCK", "GET", "PCBL0069", E),
    r("CBLDCLCK", "RELALL", "PCBL0070", E),
    r("CBLDCLCK", "RELNAME", "PCBL0071", E),
    r("CBLDCLOG", "PRINT", "PCBL0073", E),
    r("CBLDCRPC", "CALL", "PCBL0114", E),
    r("CBLDCRPC", "CLOSE", "PCBL0115", E),
    r("CBLDCRPC", "CLTSEND", "PCBL0116", Does::Refused("sending to a client by the remote API function is not executed")),
    r("CBLDCRPC", "DISCARDF", "PCBL0117", Does::Refused(ASYNCHRONOUS)),
    r("CBLDCRPC", "DISCARDS", "PCBL0118", Does::Refused(ASYNCHRONOUS)),
    r("CBLDCRPC", "GETCLADR", "PCBL0119", SYSTEM),
    r("CBLDCRPC", "GETERDES", "PCBL0120", Does::Refused(ASYNCHRONOUS)),
    r("CBLDCRPC", "GETGWADR", "PCBL0121", SYSTEM),
    r("CBLDCRPC", "GETSVPRI", "PCBL0122", SYSTEM),
    r("CBLDCRPC", "GETWATCH", "PCBL0123", SYSTEM),
    r("CBLDCRPC", "OPEN", "PCBL0124", E),
    r("CBLDCRPC", "POLLANYR", "PCBL0125", Does::Refused(ASYNCHRONOUS)),
    r("CBLDCRPC", "SETSVPRI", "PCBL0126", SYSTEM),
    r("CBLDCRPC", "SETWATCH", "PCBL0127", SYSTEM),
    r("CBLDCRPC", "SVRETRY", "PCBL0128", Does::Refused("retrying the service request of an SPP is not executed")),
    r("CBLDCTRN", "BEGIN", "PCBL0139", E),
    r("CBLDCTRN", "C-COMMIT", "PCBL0140", E),
    r("CBLDCTRN", "C-ROLL", "PCBL0141", E),
    r("CBLDCTRN", "INFO", "PCBL0142", E),
    r("CBLDCTRN", "RMSELECT", "PCBL0143", Does::Refused("selecting the resource managers of the transaction is not executed")),
    r("CBLDCTRN", "U-COMMIT", "PCBL0144", E),
    r("CBLDCTRN", "U-ROLL", "PCBL0145", E),
];

/// The status code of a program executed in part for a request code which is none of its own:
/// each page of the program gives it ("要求コード（データ名A）が間違っている場合も含みます", or
/// "要求コード（データ名A）が間違っています").
fn wrong_code(program: &str) -> &'static str {
    match program {
        "CBLDCADM" => "01802", // PCBL0034
        "CBLDCLCK" => "00401", // PCBL0069
        "CBLDCLOG" => "01900", // PCBL0073
        "CBLDCRPC" => "00301", // PCBL0114
        _ => "00908",          // CBLDCTRN, PCBL0139
    }
}

/// The program of OpenTP1 of this name, if it is one.
pub fn program(name: &str) -> Option<&'static Program> {
    let name = name.trim_end();
    PROGRAMS.iter().find(|p| p.name.eq_ignore_ascii_case(name))
}

/// Why a CALL of this program is refused before the run starts: nothing of it is executed.
pub fn refused_program(name: &str) -> Option<String> {
    let p = program(name)?;
    match p.does {
        Does::NotYet => Some(format!(
            "not supported: CALL '{}' of OpenTP1 (3000-3-D55-A0 {}) is not executed yet with [opentp1]; nothing was executed",
            p.name, p.page
        )),
        Does::Refused(why) => Some(format!("not supported: CALL '{}' of OpenTP1 (3000-3-D55-A0 {}): {why}; nothing was executed", p.name, p.page)),
        Does::Executed | Does::InPart => None,
    }
}

// -- executing ----------------------------------------------------------------

/// What the process has done with OpenTP1 so far.
#[derive(Clone, Debug, Default)]
pub struct Session {
    state: State,
    completed: bool,
    in_transaction: bool,
    /// CBLDCRPC('OPEN    ') was called, also if it failed (PCBL0115: CLOSE is called then too).
    open_called: bool,
    /// The service groups whose chained RPC the transaction has open as part of it (C = 4): a CALL
    /// without the transaction (+32) to one of them gives 00367 (PCBL0114, (2)). The end of the
    /// transaction or a synchronous CALL (C = 0) to the group ends the chain (2.1.11 (1)(b) of
    /// プログラム作成の手引 3000-3-D51-A0, PROG0043, without the operand rpc_extend_function).
    chained: Vec<Vec<u8>>,
    /// The transaction can only be rolled back: a CALL as part of it gave a status code of
    /// [`ROLLS_BACK`].
    rollback_only: bool,
    /// The resources which the transaction has locked (data name C of CBLDCLCK('GET     ')).
    locks: Vec<Vec<u8>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    NotOpened,
    Opened,
    Closed,
}

/// What the run around the call has, which the calls need.
pub struct Around<'a> {
    pub opentp1: &'a OpenTp1,
    /// Whether a program of the run has EXEC SQL, whose database would be a resource manager of
    /// the transactions of OpenTP1.
    pub has_sql: bool,
    /// The levels of the points no manual settles, of the first program.
    pub policy: &'a Policy,
    /// Where the message log goes.
    pub log: &'a mut dyn Write,
}

fn stop<T>(text: String) -> Result<T, String> {
    Err(text)
}

/// The text of `bytes` up to the first space (or NUL), as the names of PCBL0114 end.
fn up_to_space(bytes: &[u8]) -> &[u8] {
    let end = bytes.iter().position(|&b| b == b' ' || b == 0).unwrap_or(bytes.len());
    &bytes[..end]
}

/// Executes a CALL of a program of OpenTP1 which is executed in part: `name` is one for which
/// [`program`] gives [`Does::InPart`]. Gives an error, and changes nothing, for what is refused.
pub fn execute(name: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<(), String> {
    let p = program(name).expect("a program of OpenTP1");
    let policy = around.policy;
    // The parameters of each page are its form (形式); another number is the point UTP004.
    if args.count() == 0 || args.is_omitted(0) {
        let place = format!("CALL '{}' without its first parameter, with the request code and the status code (3000-3-D55-A0 PCBL0027)", p.name);
        return stop(refusal(registry().decide("UTP004", policy), place));
    }
    let first = args.bytes(0)?;
    if first.len() < 13 {
        return stop(too_short(args, policy, 0, first.len(), 13, &format!("the request code and the status code of CALL '{}' (PCBL0027)", p.name)));
    }
    let code = String::from_utf8_lossy(&first[..8]).trim_end_matches(' ').to_string();
    // PCBL0115: after CLOSE the programs of OpenTP1 cannot be used, whatever the request code, and OPEN cannot be called again.
    if session.state == State::Closed {
        return stop(refusal(registry().decide("UTP002", policy), format!("CALL '{}' with the request code '{code}' after CBLDCRPC('CLOSE   ') (PCBL0115)", p.name)));
    }
    let Some(request) = REQUESTS.iter().find(|r| r.program == p.name && r.code == code) else {
        return set_status(args, wrong_code(p.name));
    };
    if let Does::Refused(why) = request.does {
        return stop(format!("not supported: CALL '{}' with the request code '{code}' of OpenTP1 (3000-3-D55-A0 {}): {why}; nothing of the call was executed", p.name, request.page));
    }
    let what = format!("CALL '{}' with the request code '{code}' ({})", p.name, request.page);
    let parameters = match (p.name, code.as_str()) {
        ("CBLDCRPC", "CALL") | ("CBLDCLOG", _) => 3,
        ("CBLDCLCK", _) => 2,
        _ => 1,
    };
    let given = (0..args.count()).filter(|&i| !args.is_omitted(i)).count();
    if args.count() != parameters || given != parameters {
        return stop(refusal(registry().decide("UTP004", policy), format!("{what} with {given} arguments, where its page has {parameters}")));
    }
    // PCBL0124: OPEN comes before all other programs of OpenTP1. CALL and CBLDCLOG have a status code
    // for an OPEN which was not called; one which failed was called, as for OPEN again and CLOSE.
    let before_open = |what: &str| refusal(registry().decide("UTP001", policy), format!("{what} without a successful CBLDCRPC('OPEN    ') before it (PCBL0124)"));
    match (p.name, code.as_str()) {
        ("CBLDCRPC", "OPEN") => {
            let c = long_at(args, policy, 0, 16)?;
            // It was called, even if it fails: CLOSE is called then too (PCBL0115), and OPEN, which
            // a process calls once, gives 00302, "すでに呼び出しています" (PCBL0124).
            let again = std::mem::replace(&mut session.open_called, true);
            if c != 0 {
                return set_status(args, "00301");
            }
            if again {
                return set_status(args, "00302");
            }
            session.state = State::Opened;
            set_status(args, "00000")
        }
        ("CBLDCRPC", "CLOSE") => {
            if !session.open_called {
                return stop(before_open(&what));
            }
            if long_at(args, policy, 0, 16)? != 0 {
                return set_status(args, "00301");
            }
            session.state = State::Closed;
            set_status(args, "00000")
        }
        // PCBL0114: 00302, "CBLDCRPC('OPEN    ')を呼び出していません".
        ("CBLDCRPC", "CALL") if !session.open_called => set_status(args, "00302"),
        // PCBL0073: 01901 is also for "CBLDCRPC('OPEN    ')が発行されていません".
        ("CBLDCLOG", _) if !session.open_called => set_status(args, "01901"),
        _ if session.state == State::NotOpened => stop(before_open(&what)),
        ("CBLDCRPC", "CALL") => rpc_call(args, &what, around.opentp1, session, policy),
        ("CBLDCADM", "COMPLETE") => {
            if long_at(args, policy, 0, 16)? != 0 {
                return set_status(args, "01831");
            }
            // 01833: the user server is not starting any more once its start was reported complete (PCBL0034).
            if session.completed {
                return set_status(args, "01833");
            }
            session.completed = true;
            set_status(args, "00000")
        }
        ("CBLDCTRN", _) => transaction(args, &what, &code, session, around),
        ("CBLDCLCK", _) => lock(args, &code, session, policy),
        ("CBLDCLOG", "PRINT") => print(args, &what, around),
        _ => unreachable!("every executed request code is above"),
    }
}

fn set_status(args: &mut dyn Arguments, status: &str) -> Result<(), String> {
    args.set_bytes(0, 8, status.as_bytes())
}

/// A parameter shorter than the layout of its page: PCBL0027 asks not to change the lengths of the
/// data names, or the program may not work ("正常に動作しないことがあります"), the point UTP005.
fn too_short(args: &dyn Arguments, policy: &Policy, i: usize, has: usize, needs: usize, what: &str) -> String {
    refusal(registry().decide("UTP005", policy), format!("{} has {has} bytes, but {what} needs {needs}", args.name(i)))
}

/// The text with which a point which no level accepts stops the run: these points have neither a
/// value which a source measured nor a choice (unspecified/opentp1.toml), so every level refuses.
fn refusal(decision: Decision, place: String) -> String {
    match decision.noted() {
        Err(r) => r.with(&place),
        Ok(value) => unreachable!("a point of OpenTP1 has no value to accept, but {value} for {place}"),
    }
}

/// The binary fullword at `offset` of argument `i`, `PIC S9(9) COMP` on the pages.
fn long_at(args: &dyn Arguments, policy: &Policy, i: usize, offset: usize) -> Result<i32, String> {
    let bytes = args.bytes(i)?;
    let Some(b) = bytes.get(offset..offset + 4) else {
        return stop(too_short(args, policy, i, bytes.len(), offset + 4, &format!("the PIC S9(9) COMP at byte {offset}")));
    };
    let b: [u8; 4] = b.try_into().expect("4 bytes");
    Ok(if args.is_little(i, offset, 4)? { i32::from_le_bytes(b) } else { i32::from_be_bytes(b) })
}

fn set_long_at(args: &mut dyn Arguments, i: usize, offset: usize, value: i32) -> Result<(), String> {
    let bytes = if args.is_little(i, offset, 4)? { value.to_le_bytes() } else { value.to_be_bytes() };
    args.set_bytes(i, offset, &bytes)
}

fn field(args: &dyn Arguments, policy: &Policy, i: usize, range: std::ops::Range<usize>) -> Result<Vec<u8>, String> {
    let bytes = args.bytes(i)?;
    match bytes.get(range.clone()) {
        Some(b) => Ok(b.to_vec()),
        None => stop(too_short(args, policy, i, bytes.len(), range.end, &format!("the layout of its page up to byte {}", range.end))),
    }
}

/// The largest input and answer of RPC: DCRPC_MAX_MESSAGE_SIZE, 1 MB, unless the operand
/// rpc_max_message_size of the system says another (PCBL0114).
const MAX_MESSAGE: i32 = 1024 * 1024;

/// The status codes of a CALL as part of the transaction after which it is always rolled back:
/// PCBL0114, (8), and 00323 to 00325 by what the page says of each.
const ROLLS_BACK: [&str; 7] = ["00311", "00317", "00319", "00323", "00324", "00325", "00326"];

/// The status codes which a CALL without an answer (C = 1) does not give (PCBL0114, (9)).
const NOT_WITHOUT_ANSWER: [&str; 7] = ["00309", "00310", "00311", "00313", "00316", "00319", "00370"];

/// CBLDCRPC('CALL    ') with a service of `services` (PCBL0114): id1 has C at byte 16, D at 20,
/// the service name E, X(32), at 24 and the service group name F after it; id2 the length of the
/// input G and the input H; id3 the length of the answer I and the answer J.
fn rpc_call(args: &mut dyn Arguments, what: &str, o: &OpenTp1, session: &mut Session, policy: &Policy) -> Result<(), String> {
    let c = long_at(args, policy, 0, 16)?;
    let service = field(args, policy, 0, 24..56)?;
    let first = args.bytes(0)?;
    let group = first.get(56..).unwrap_or_default().to_vec();
    if c & 256 != 0 {
        return stop(format!("not supported: {what} with 256 in data name C, a service group name with a domain, which is not executed; nothing of the call was executed"));
    }
    match c & !32 {
        0 | 1 | 4 => {}
        2 => return stop(format!("not supported: {what} with 2 in data name C, asynchronous RPC, which is not executed (nor CBLDCRPC('POLLANYR'), PCBL0125); nothing of the call was executed")),
        _ => return set_status(args, "00301"),
    }
    let (g, i) = (long_at(args, policy, 1, 0)?, long_at(args, policy, 2, 0)?);
    // The names have at most 31 characters, and a space after them.
    let (name, group) = (up_to_space(&service), up_to_space(&group));
    if name.is_empty() || name.len() > 31 || group.is_empty() || group.len() > 31 || g < 1 || i < 1 {
        return set_status(args, "00301");
    }
    if g > MAX_MESSAGE || i > MAX_MESSAGE {
        return stop(format!(
            "not supported: {what} with an input or answer of more than 1 MB, DCRPC_MAX_MESSAGE_SIZE, whose limit the operand rpc_max_message_size can change (PCBL0114); nothing of the call was executed"
        ));
    }
    // A CALL without the transaction to a server which the transaction calls by chained RPC (PCBL0114, (2)).
    if c & 32 != 0 && session.chained.iter().any(|g| g[..] == *group) {
        return set_status(args, "00367");
    }
    // The input itself is not read: the answer of `services` does not depend on it.
    let found = o.services.iter().find(|s| s.name.as_bytes() == name && s.group.as_bytes() == group);
    let Some(s) = found else {
        return stop(format!(
            "{what}: the description of the input has no answer of the service {} of the group {} in [[opentp1.services]]; nothing of the call was executed",
            String::from_utf8_lossy(name),
            String::from_utf8_lossy(group)
        ));
    };
    // The service is a branch of the transaction: in one, without 32, and the service has the attribute.
    let joins = session.in_transaction && c & 32 == 0 && o.joins(group);
    let status = match &s.answer {
        Answer::Status(status) if c & !32 == 1 && NOT_WITHOUT_ANSWER.contains(&status.as_str()) => {
            return stop(format!(
                "{what} with 1 in data name C, RPC without an answer, never gives the status {status} which the description of the input has for the service {} of the group {} (PCBL0114, (9)); nothing of the call was executed",
                s.name, s.group
            ));
        }
        Answer::Status(status) => status.as_str(),
        // Without an answer, data names I and J are not set (PCBL0114, (1)).
        Answer::Bytes(_) if c & !32 == 1 => "00000",
        // The length of an answer is 1 to DCRPC_MAX_MESSAGE_SIZE.
        Answer::Bytes(answer) if answer.is_empty() || answer.len() > MAX_MESSAGE as usize => "00319",
        // Both codes are for an answer longer than I; with 00326 the branch is rolled back.
        Answer::Bytes(answer) if answer.len() > i as usize => if joins { "00326" } else { "00309" },
        Answer::Bytes(answer) => {
            // The answer goes into data name J: a J shorter than it, with I larger, is the point UTP005.
            let has = args.bytes(2)?.len();
            if has < 4 + answer.len() {
                return stop(too_short(args, policy, 2, has, 4 + answer.len(), "the answer of the service with its length (data names I and J)"));
            }
            args.set_bytes(2, 4, answer)?;
            set_long_at(args, 2, 0, answer.len() as i32)?;
            "00000"
        }
    };
    // Chained RPC as part of the transaction, which the service answered: the server stays in it.
    if joins && c == 4 && matches!(s.answer, Answer::Bytes(_)) && !session.chained.iter().any(|g| g[..] == *group) {
        session.chained.push(group.to_vec());
    }
    if c == 0 {
        session.chained.retain(|g| g[..] != *group);
    }
    if joins && ROLLS_BACK.contains(&status) {
        session.rollback_only = true;
    }
    set_status(args, status)
}

/// CBLDCTRN (PCBL0139 to PCBL0145). The UAP needs the transaction attribute.
fn transaction(args: &mut dyn Arguments, what: &str, code: &str, session: &mut Session, around: &mut Around) -> Result<(), String> {
    match around.opentp1.atomic_update {
        None => return stop(format!("{what} needs the transaction attribute of the UAP, atomic_update of its user service definition, which the description of the input does not tell: atomic-update in [opentp1] (PCBL0139)")),
        Some(false) => {
            let place = format!("{what} from a UAP without the transaction attribute, which the page asks for (atomic-update = false in [opentp1]; PCBL0139)");
            return stop(refusal(registry().decide("UTP003", around.policy), place));
        }
        Some(true) => {}
    }
    let ends = matches!(code, "C-COMMIT" | "C-ROLL" | "U-COMMIT" | "U-ROLL");
    if ends && around.has_sql && session.in_transaction {
        return stop(format!("not supported: {what} in a run with EXEC SQL, whose database would be a resource manager of the transaction, which the run does not commit or roll back with it; nothing of the call was executed"));
    }
    let status = match code {
        "BEGIN" if session.in_transaction => "00905",
        "BEGIN" => {
            session.in_transaction = true;
            "00000"
        }
        "INFO" if session.in_transaction => "00001",
        "INFO" => "00000",
        _ if !session.in_transaction => "00905",
        // The locks of the transaction are released when it ends (PCBL0070); its chained RPC is no
        // longer processed as a transaction (PCBL0114, (2)). A commit which could only roll back gives
        // 00902, and starts the next transaction or not as another does (PCBL0140, PCBL0144).
        _ => {
            session.locks.clear();
            session.chained.clear();
            session.in_transaction = code.starts_with("C-");
            let rolled_back = std::mem::take(&mut session.rollback_only);
            if rolled_back && code.ends_with("COMMIT") { "00902" } else { "00000" }
        }
    };
    set_status(args, status)
}

/// CBLDCLCK (PCBL0069 to PCBL0071). One process contends with nobody: a lock is always got.
fn lock(args: &mut dyn Arguments, code: &str, session: &mut Session, policy: &Policy) -> Result<(), String> {
    if long_at(args, policy, 0, 16)? != 0 {
        return set_status(args, "00401");
    }
    let status = match code {
        "GET" => {
            let second = field(args, policy, 1, 0..48)?;
            let valid = matches!(&second[16..18], b"PR" | b"EX") && matches!(&second[24..30], b"WAIT  " | b"NOWAIT") && matches!(&second[32..38], b"TEST  " | b"NOTEST") && &second[40..47] == b"MIGRATE";
            if !valid {
                "00401"
            } else if !session.in_transaction {
                "00455"
            } else {
                // A test does not lock the resource (PCBL0069, data name F).
                if &second[32..38] == b"NOTEST" && !session.locks.iter().any(|l| l[..] == second[..16]) {
                    session.locks.push(second[..16].to_vec());
                }
                "00000"
            }
        }
        "RELALL" => {
            if field(args, policy, 1, 0..7)? != b"MIGRATE" {
                "00401"
            } else if !session.in_transaction {
                "00455"
            } else if session.locks.is_empty() {
                "00456"
            } else {
                session.locks.clear();
                "00000"
            }
        }
        _ => {
            let second = field(args, policy, 1, 0..23)?;
            if &second[16..23] != b"MIGRATE" {
                "00401"
            } else if !session.in_transaction {
                "00455"
            } else if let Some(k) = session.locks.iter().position(|l| l[..] == second[..16]) {
                session.locks.remove(k);
                "00000"
            } else {
                "00456"
            }
        }
    };
    set_status(args, status)
}

/// The longest text of the message log which the run takes: 222 bytes, the limit of OSs other
/// than Linux; Linux has 444 (PCBL0073), and which OS OpenTP1 runs on the description does not say.
const MAX_LOG: i32 = 222;

/// CBLDCLOG('PRINT   ') (PCBL0073): id1 has Z at byte 16, the message ID C, X(12), at 20, the
/// program ID D, X(3), at 32 and the colour E at 36; id2 the length F and the text G; id3 H.
/// The run writes the message ID, the program ID and the text as a line to the messages of the
/// run; the line header, the OpenTP1 identifier, the date and time and the node of the message
/// log file are not written.
fn print(args: &mut dyn Arguments, what: &str, around: &mut Around) -> Result<(), String> {
    let policy = around.policy;
    let id = field(args, policy, 0, 20..32)?;
    let program = field(args, policy, 0, 32..35)?;
    let (z, f, h) = (long_at(args, policy, 0, 16)?, long_at(args, policy, 1, 0)?, long_at(args, policy, 2, 0)?);
    long_at(args, policy, 0, 36)?;
    // KFCAn1n2n3n4n5-x and a space, 12 characters; the program ID is two characters of letters and digits and a space.
    let id_valid = id.starts_with(b"KFCA") && id[4..9].iter().all(u8::is_ascii_digit) && id[9] == b'-' && id[10].is_ascii_alphabetic() && id[11] == b' ';
    let program_valid = program[..2].iter().all(u8::is_ascii_alphanumeric) && program[2] == b' ';
    if z != 0 || h != 0 || f < 1 || !id_valid || !program_valid {
        return set_status(args, "01900");
    }
    if f > MAX_LOG {
        return stop(format!("not supported: {what} with a text of {f} bytes, more than the 222 bytes which OpenTP1 takes on OSs other than Linux, which takes 444 (PCBL0073); nothing of the call was executed"));
    }
    let text = field(args, policy, 1, 4..4 + f as usize)?;
    // A NUL before the length ends the text (PCBL0073, data name G).
    let text = &text[..text.iter().position(|&b| b == 0).unwrap_or(text.len())];
    let mut line = id[..11].to_vec();
    line.push(b' ');
    line.extend_from_slice(&program[..2]);
    line.extend_from_slice(b": ");
    line.extend_from_slice(text);
    line.push(b'\n');
    around.log.write_all(&line).map_err(|e| e.to_string())?;
    set_status(args, "00000")
}
