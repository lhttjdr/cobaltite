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
//! A run is one process of OpenTP1 (a SUP, or a client of RPC). The services which it calls are
//! answered by `services` of `[opentp1]`, or executed: a service with `program` is a service
//! program of an SPP (PCBL0030) among the programs of the run, and each service group has a process
//! of its own for them ([`Occupied`]). With `requests` the run is the process of an SPP itself,
//! whose `CBLDCRSV('MAINLOOP')` (PCBL0129) gets these service requests. What the program does
//! against a rule which a page states (such as calling `CBLDCRPC('OPEN    ')` first, PCBL0124)
//! stops the run, naming the page, where the page gives no status code for it: the points UTP001 to
//! UTP034 (docs/unspecified-behaviour.md). The user files, CBLDCDAM and CBLDCTAM, are in [`data`].
//!
//! The calls of the X/Open interfaces (chapter 4 of the manual, PCBL0163) have no request code: XATMI is in [`xatmi`],
//! TX in [`tx`].

pub mod data;
pub mod mcf;
mod tx;
pub mod xatmi;

use std::io::Write;
use std::path::Path;

use toml_edit::{Item, TableLike};

use super::mq::WholeArguments as Arguments;
use cobaltite_rules::unspecified::{registry, Decision, Policy};
use cobaltite_runtime::functions::Now;

use super::{choice, integer, tables, text, unknown, yes_or_no, Read};

/// `[opentp1]` of the description.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenTp1 {
    /// `atomic-update`: whether the UAP has the transaction attribute, as `atomic_update` of its
    /// user service definition says, which CBLDCTRN needs (PCBL0139); `None` if it is not said.
    pub atomic_update: Option<bool>,
    /// What the services which the program calls by `CBLDCRPC('CALL    ')` give back.
    pub services: Vec<Service>,
    /// The service requests which `CBLDCRSV('MAINLOOP')` gets, in their order; then OpenTP1 asks
    /// the SPP to end (PCBL0129). `None` if the description does not tell them.
    pub requests: Option<Vec<ServiceRequest>>,
    /// `jnl-max-datasize`: `jnl_max_datasize` of the system journal service definition, from which the longest
    /// UJ record follows (PCBL0063); [`JNL_MAX_DATASIZE`] where nothing says it.
    pub jnl_max_datasize: Option<i32>,
    /// The DAM files and TAM tables, with the keys of their services.
    pub files: data::FileServices,
    /// `xatmi-services` and `records`: what TPCALL calls.
    pub xatmi: xatmi::Xatmi,
    /// `trn-expiration-time`: `trn_expiration_time` of the system definition, which TXINFORM gives until TXSETTIMEOUT
    /// sets another (PCBL0187); 0 where nothing says it, but XATMI needs another value (PROG0190).
    pub trn_expiration_time: Option<i32>,
    /// MCF on TCP/IP: the applications, logical terminals and messages of the MHP.
    pub mcf: mcf::Mcf,
}

/// `jnl_max_datasize` where nothing sets it: 〈符号なし整数〉((32000〜4000000))《32000》 (システムジャーナル
/// サービス定義 of システム定義 3000-3-D52-E0).
const JNL_MAX_DATASIZE: i32 = 32000;

/// `[[opentp1.requests]]`: a CBLDCRPC('CALL    ') of a client UAP which is not there (PCBL0114).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceRequest {
    pub group: String,
    pub name: String,
    /// Data name H, whose length is data name G.
    pub input: Vec<u8>,
    /// Data name I, the length of the area for the answer; `None` for RPC without an answer.
    pub answer_length: Option<i32>,
    /// The client has a transaction, and did not add 32 to data name C.
    pub in_transaction: bool,
    /// `ends`: whether the client commits that transaction after it, which only the user files need.
    pub commits: Option<bool>,
}

/// `[[opentp1.services]]`: a service of an SPP.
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
    /// The service program, by its PROGRAM-ID, which is among the programs of the run: `service` of
    /// the user service definition has "サービス名=エントリポイント名" (DEFI0138, PCBL0030).
    Program(String),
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
    /// Reads `[opentp1]`. The paths in it start from `folder`.
    pub(crate) fn read(table: &dyn TableLike, folder: &Path) -> Read<OpenTp1> {
        let mut out = OpenTp1::default();
        let mut requests = None;
        let mut xatmi_spans = Vec::new();
        let mut mcf_span = None;
        let mut mcf_message_spans = Vec::new();
        for (key, item) in table.iter() {
            match key {
                "atomic-update" => out.atomic_update = Some(yes_or_no(key, item)?),
                "jnl-max-datasize" => {
                    let n = integer(key, item)?;
                    if !(JNL_MAX_DATASIZE..=4_000_000).contains(&n) {
                        return Err(("jnl-max-datasize must be 32000 to 4000000, as jnl_max_datasize of the system journal service definition is (3000-3-D52-E0)".into(), item.span()));
                    }
                    out.jnl_max_datasize = Some(n);
                }
                "requests" => {
                    let all = tables(key, item)?.into_iter().map(|(t, span)| Ok((ServiceRequest::read(t, span.clone())?, span)));
                    requests = Some(all.collect::<Read<Vec<_>>>()?);
                }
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
                        // A service name and an entry point are one to one (DEFI0138 of 3000-3-D52-D0).
                        if let Answer::Program(p) = &s.answer {
                            let same = |o: &&Service| o.group == s.group && matches!(&o.answer, Answer::Program(q) if q.eq_ignore_ascii_case(p));
                            if let Some(o) = out.services.iter().find(same) {
                                return Err((format!("the services {} and {} of the group {} have the same program {p}, but each service has an entry point of its own (DEFI0138)", o.name, s.name, s.group), span));
                            }
                        }
                        out.services.push(s);
                    }
                }
                "xatmi-services" => {
                    for (t, span) in tables(key, item)? {
                        out.xatmi.service(t, span.clone())?;
                        xatmi_spans.push(span);
                    }
                }
                "records" => {
                    for (t, span) in tables(key, item)? {
                        out.xatmi.record(t, span)?;
                    }
                }
                "trn-expiration-time" => {
                    let n = integer(key, item)?;
                    if !(0..=65535).contains(&n) {
                        return Err(("trn-expiration-time must be 0 to 65535, as trn_expiration_time of the system definition is (3000-3-D52-E0)".into(), item.span()));
                    }
                    out.trn_expiration_time = Some(n);
                }
                "mcf-applications" => {
                    for (t, span) in tables(key, item)? {
                        if mcf_span.is_none() {
                            mcf_span = span.clone();
                        }
                        out.mcf.application(t, span)?;
                    }
                }
                "mcf-events" => out.mcf.events(item)?,
                "mcf-terminals" => {
                    for (t, span) in tables(key, item)? {
                        if mcf_span.is_none() {
                            mcf_span = span.clone();
                        }
                        out.mcf.terminal(t, span)?;
                    }
                }
                "mcf-messages" => {
                    let mut all = Vec::new();
                    for (t, span) in tables(key, item)? {
                        if mcf_span.is_none() {
                            mcf_span = span.clone();
                        }
                        let m = out.mcf.message(t, span.clone())?;
                        all.push((m, span));
                    }
                    out.mcf.messages = Some(all.iter().map(|(m, _)| m.clone()).collect());
                    mcf_message_spans = all.into_iter().map(|(_, s)| s).collect();
                }
                _ if out.files.entry(key, item, folder)? => {}
                _ => return Err(unknown(key, "opentp1", item)),
            }
        }
        if let Err((i, text)) = out.xatmi.check() {
            return Err((text, xatmi_spans[i].clone()));
        }
        if out.trn_expiration_time == Some(0) && !xatmi_spans.is_empty() {
            return Err(("trn-expiration-time cannot be 0 with xatmi-services: XATMI needs another value of trn_expiration_time (PROG0190 of 3000-3-D51-A0)".into(), xatmi_spans[0].clone()));
        }
        if let Some((i, group)) = xatmi::shares_group(&out) {
            return Err((format!("services and xatmi-services both have the group {group}, but server_type of the user service definition makes a group one of CBLDCRPC or of XATMI (DEFI0138)"), xatmi_spans[i].clone()));
        }
        for (r, span) in requests.iter().flatten() {
            if out.xatmi.services.iter().any(|s| s.group == r.group && s.name == r.name) {
                return Err((format!("not supported: requests has the service {} of the group {}, one of XATMI, which CBLDCRSV('MAINLOOP') does not get from the description yet; requests are for services", r.name, r.group), span.clone()));
            }
            if out.program_of(&r.group, &r.name).is_none() {
                return Err((format!("requests has the service {} of the group {}, for which services has no program", r.name, r.group), span.clone()));
            }
            // One process of an SPP is for one service group (PCBL0029).
            if let Some((o, _)) = requests.iter().flatten().find(|(o, _)| o.group != r.group) {
                return Err((format!("requests has the service groups {} and {}, but an SPP is one service group (PCBL0029)", o.group, r.group), span.clone()));
            }
            if r.in_transaction && out.atomic_update.is_none() {
                return Err(("a request with in-transaction needs atomic-update in [opentp1], whether the SPP has the transaction attribute (PCBL0030)".into(), span.clone()));
            }
            if r.commits.is_some() && !(r.in_transaction && !out.files.is_empty()) {
                return Err(("ends is only for a request with in-transaction, and with dam or tam, whose files it is for".into(), span.clone()));
            }
            if r.commits.is_none() && r.in_transaction && !out.files.is_empty() {
                return Err(("a request with in-transaction needs ends = \"commit\" or \"rollback\" with dam or tam: whether the client commits decides what the files have then".into(), span.clone()));
            }
            let of_group = out.services.iter().filter(|s| s.group == r.group).find_map(|s| s.atomic_update);
            if let (Some(own), Some(other)) = (out.atomic_update, of_group) {
                if own != other {
                    return Err((format!("atomic-update of [opentp1] and that of the services of the group {} differ, but with requests both are that of the SPP which runs", r.group), span.clone()));
                }
            }
        }
        if let Err((i, text)) = out.mcf.check() {
            let span = mcf_message_spans.get(i).cloned().flatten().or_else(|| mcf_span.clone());
            return Err((text, span));
        }
        if requests.is_some() && out.mcf.messages.is_some() {
            return Err(("requests and mcf-messages both: a run is an SPP or an MHP (PCBL0029, PCBL0081)".into(), mcf_span.clone()));
        }
        if (!out.mcf.applications.is_empty() || out.mcf.messages.is_some()) && out.atomic_update.is_none() {
            return Err(("mcf-applications need atomic-update in [opentp1]: whether the MHP has the transaction attribute (PCBL0078, PCBL0087)".into(), mcf_span));
        }
        out.requests = requests.map(|all: Vec<_>| all.into_iter().map(|(r, _)| r).collect());
        Ok(out)
    }

    /// The service program of a service, by its PROGRAM-ID.
    pub fn program_of(&self, group: &str, name: &str) -> Option<&str> {
        let s = self.services.iter().find(|s| s.group == group && s.name == name)?;
        match &s.answer {
            Answer::Program(p) => Some(p),
            _ => None,
        }
    }

    /// The service group whose process the run itself is: that of `requests`.
    pub fn own_group(&self) -> Option<&str> {
        self.requests.as_ref()?.first().map(|r| r.group.as_str())
    }

    /// The first service whose program is executed by another process than the run itself: its name and its group.
    pub fn served_elsewhere(&self) -> Option<(&str, &str)> {
        let elsewhere = |s: &&Service| matches!(s.answer, Answer::Program(_)) && Some(s.group.as_str()) != self.own_group();
        self.services.iter().find(elsewhere).map(|s| (s.name.as_str(), s.group.as_str())).or_else(|| self.xatmi.served())
    }

    /// Whether the services of `group` join the transaction of the caller.
    pub fn joins(&self, group: &[u8]) -> bool {
        let of_rpc = self.services.iter().filter(|s| s.group.as_bytes() == group).find_map(|s| s.atomic_update);
        let of_xatmi = || self.xatmi.services.iter().filter(|s| s.group.as_bytes() == group).find_map(|s| s.atomic_update);
        of_rpc.or_else(of_xatmi).unwrap_or(true)
    }

    /// Whether a compiled program executes this description: the single-process base (S1), a
    /// description with no `requests`, no service program of RPC or XATMI, no MCF table and no
    /// DAM or TAM file. Such a description starts no service-program process and touches no host
    /// file; `execute` gives the same statuses and refusals as `cobaltite run`.
    pub fn is_single_process(&self) -> bool {
        self.requests.is_none()
            && self.services.iter().all(|s| !matches!(s.answer, Answer::Program(_)))
            && self.xatmi.services.iter().all(|s| !matches!(s.answer, xatmi::Answer::Program(_)))
            && self.mcf == mcf::Mcf::default()
            && self.files.is_empty()
    }
}

/// A service name or a service group name: at most 31 characters of ASCII, without spaces, as data
/// names E and F take them (PCBL0114).
fn name_of(key: &str, item: &Item) -> Read<String> {
    let t = text(key, item)?;
    if t.is_empty() || t.len() > 31 || !t.bytes().all(|b| b.is_ascii_graphic()) {
        return Err((format!("{key} must be 1 to 31 characters of ASCII without spaces, as a service name and a service group name are (PCBL0114)"), item.span()));
    }
    Ok(t)
}

/// Bytes given as characters of ASCII: those of others depend on the encoding of the program.
fn ascii(key: &str, item: &Item) -> Read<Vec<u8>> {
    let t = text(key, item)?;
    if !t.is_ascii() {
        return Err((format!("{key} can only have characters of ASCII; others can be given as {key}-hex"), item.span()));
    }
    Ok(t.into_bytes())
}

/// Bytes given as pairs of hexadecimal digits.
fn hex(key: &str, item: &Item) -> Read<Vec<u8>> {
    let digits: Option<Vec<u8>> = text(key, item)?.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect();
    match digits {
        Some(d) if d.len() % 2 == 0 => Ok(d.chunks(2).map(|p| p[0] << 4 | p[1]).collect()),
        _ => Err((format!("{key} must be pairs of hexadecimal digits"), item.span())),
    }
}

impl ServiceRequest {
    fn read(table: &dyn TableLike, span: Option<std::ops::Range<usize>>) -> Read<ServiceRequest> {
        let (mut group, mut name, mut input, mut answer_length, mut no_answer, mut in_transaction, mut commits) = (None, None, None, None, false, false, None);
        for (key, item) in table.iter() {
            match key {
                "group" => group = Some(name_of(key, item)?),
                "name" => name = Some(name_of(key, item)?),
                "input" | "input-hex" if input.is_some() => return Err(("a request has one of input and input-hex".into(), item.span())),
                "input" => input = Some(ascii(key, item)?),
                "input-hex" => input = Some(hex(key, item)?),
                "answer-length" => {
                    let n = integer(key, item)?;
                    if !(1..=MAX_MESSAGE).contains(&n) {
                        return Err(("answer-length must be 1 to 1048576, as data name I of CBLDCRPC('CALL    ') is (PCBL0114)".into(), item.span()));
                    }
                    answer_length = Some(n);
                }
                "no-answer" => no_answer = yes_or_no(key, item)?,
                "in-transaction" => in_transaction = yes_or_no(key, item)?,
                "ends" => commits = Some(choice(key, item, &[("commit", true), ("rollback", false)], "")?),
                _ => return Err(unknown(key, "a request of opentp1", item)),
            }
        }
        let (Some(group), Some(name), Some(input)) = (group, name, input) else { return Err(("a request of opentp1 needs group, name, and input or input-hex".into(), span)) };
        if input.is_empty() || input.len() > MAX_MESSAGE as usize {
            return Err(("the input of a request must have 1 to 1048576 bytes, as data name G of CBLDCRPC('CALL    ') says (PCBL0114)".into(), span));
        }
        if no_answer == answer_length.is_some() {
            return Err(("a request of opentp1 needs either answer-length, or no-answer = true for RPC without an answer (PCBL0114)".into(), span));
        }
        Ok(ServiceRequest { group, name, input, answer_length, in_transaction, commits })
    }
}

impl Service {
    fn read(table: &dyn TableLike, span: Option<std::ops::Range<usize>>) -> Read<Service> {
        let (mut group, mut name, mut answer, mut atomic_update) = (None, None, None, None);
        for (key, item) in table.iter() {
            match key {
                "group" => group = Some(name_of(key, item)?),
                "name" => name = Some(name_of(key, item)?),
                "atomic-update" => atomic_update = Some(yes_or_no(key, item)?),
                "answer" | "answer-hex" | "status" | "program" if answer.is_some() => {
                    return Err(("a service has one of answer, answer-hex, status and program".into(), item.span()));
                }
                "answer" => answer = Some(Answer::Bytes(ascii(key, item)?)),
                "answer-hex" => answer = Some(Answer::Bytes(hex(key, item)?)),
                "program" => {
                    let t = text(key, item)?;
                    // The entry point has 1 to 31 characters (DEFI0138 of 3000-3-D52-D0).
                    if t.is_empty() || t.len() > 31 || !t.bytes().all(|b| b.is_ascii_graphic()) {
                        return Err(("program must be the PROGRAM-ID of a service program, 1 to 31 characters of ASCII without spaces (DEFI0138)".into(), item.span()));
                    }
                    answer = Some(Answer::Program(t));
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
        let answer = answer.ok_or_else(|| (format!("the service {name} of the group {group} needs answer, answer-hex, status or program"), span.clone()))?;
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
    Program { name: "CBLDCDAM", page: "PCBL0038", does: Does::InPart },
    Program { name: "CBLDCDMB", page: "PCBL0038", does: Does::Refused("the block access of DAM files ('DCDAMINT') is not executed") },
    Program { name: "CBLDCIST", page: "PCBL0057", does: Does::Refused("the internode shared table (IST) is not executed") },
    Program { name: "CBLDCJNL", page: "PCBL0062", does: Does::InPart },
    Program { name: "CBLDCJUP", page: "PCBL0064", does: Does::Refused("the journal files of OpenTP1 which it edits are not there in a run") },
    Program { name: "CBLDCLCK", page: "PCBL0068", does: Does::InPart },
    Program { name: "CBLDCLOG", page: "PCBL0072", does: Does::InPart },
    Program { name: "CBLDCMCF", page: "PCBL0074", does: Does::InPart },
    Program { name: "CBLDCPRF", page: "PCBL0106", does: Does::Refused("the performance verification trace is not written by a run") },
    Program { name: "CBLDCRAP", page: "PCBL0109", does: Does::Refused("the remote API function is not executed") },
    Program { name: "CBLDCRPC", page: "PCBL0113", does: Does::InPart },
    Program { name: "CBLDCRSV", page: "PCBL0129", does: Does::InPart },
    Program { name: "CBLDCRTS", page: "PCBL0130", does: Does::Refused("the real-time statistics service is not executed") },
    Program { name: "CBLDCTAM", page: "PCBL0132", does: Does::InPart },
    Program { name: "CBLDCTRN", page: "PCBL0138", does: Does::InPart },
    Program { name: "CBLDCUTO", page: "PCBL0146", does: Does::Refused("the online tester is not executed") },
    Program { name: "CBLDCXAT", page: "PCBL0190", does: Does::Refused("associations of OSI TP are not executed") },
    Program { name: "TPACALL", page: "PCBL0166", does: Does::Refused(ASYNCHRONOUS) },
    Program { name: "TPADVERTISE", page: "PCBL0167", does: Does::Refused(ADMINISTRATION) },
    Program { name: "TPCALL", page: "PCBL0168", does: E },
    Program { name: "TPCANCEL", page: "PCBL0169", does: Does::Refused(ASYNCHRONOUS) },
    Program { name: "TPCONNECT", page: "PCBL0170", does: Does::Refused("conversational services are not executed") },
    Program { name: "TPDISCON", page: "PCBL0171", does: Does::Refused("conversational services are not executed") },
    Program { name: "TPGETRPLY", page: "PCBL0172", does: Does::Refused(ASYNCHRONOUS) },
    Program { name: "TPRECV", page: "PCBL0173", does: Does::Refused("conversational services are not executed") },
    Program { name: "TPRETURN", page: "PCBL0174", does: E },
    Program { name: "TPSEND", page: "PCBL0175", does: Does::Refused("conversational services are not executed") },
    Program { name: "TPSVCSTART", page: "PCBL0176", does: E },
    Program { name: "TPUNADVERTISE", page: "PCBL0177", does: Does::Refused(ADMINISTRATION) },
    Program { name: "TXBEGIN", page: "PCBL0180", does: E },
    Program { name: "TXCLOSE", page: "PCBL0181", does: E },
    Program { name: "TXCOMMIT", page: "PCBL0182", does: E },
    Program { name: "TXINFORM", page: "PCBL0183", does: E },
    Program { name: "TXOPEN", page: "PCBL0184", does: E },
    Program { name: "TXROLLBACK", page: "PCBL0185", does: E },
    Program { name: "TXSETCOMMITRET", page: "PCBL0186", does: E },
    Program { name: "TXSETTIMEOUT", page: "PCBL0187", does: E },
    Program { name: "TXSETTRANCTL", page: "PCBL0188", does: E },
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
const SHUTDOWN: &str = "the shutdown of a logical file (論理閉塞) is not executed";
const SYSTEM: Does = Does::Refused("it tells or sets what the OpenTP1 system around the process has, which a run does not have");
const MCF_CONNECTION: &str = "the state and events of MCF connections and logical terminals are not executed";
const MCF_TIMER: &str = "a timer to start an MHP is not executed";

/// The request codes of the programs executed in part, with their pages (the table of contents
/// of 3000-3-D55-A0, PCBL0032 to PCBL0105).
pub const REQUESTS: [Request; 112] = [
    r("CBLDCADM", "COMMAND", "PCBL0033", Does::Refused("it executes an operation command of OpenTP1, which a run does not have")),
    r("CBLDCADM", "COMPLETE", "PCBL0034", E),
    r("CBLDCADM", "STATUS", "PCBL0035", SYSTEM),
    r("CBLDCDAM", "CLOS", "PCBL0039", E),
    r("CBLDCDAM", "END", "PCBL0040", E),
    r("CBLDCDAM", "HOLD", "PCBL0041", Does::Refused(SHUTDOWN)),
    r("CBLDCDAM", "OPEN", "PCBL0042", E),
    r("CBLDCDAM", "READ", "PCBL0043", E),
    r("CBLDCDAM", "REWT", "PCBL0044", E),
    r("CBLDCDAM", "RLES", "PCBL0045", Does::Refused(SHUTDOWN)),
    r("CBLDCDAM", "STAT", "PCBL0046", E),
    r("CBLDCDAM", "STRT", "PCBL0047", E),
    r("CBLDCDAM", "WRIT", "PCBL0048", E),
    r("CBLDCJNL", "UJPUT", "PCBL0063", E),
    r("CBLDCLCK", "GET", "PCBL0069", E),
    r("CBLDCLCK", "RELALL", "PCBL0070", E),
    r("CBLDCLCK", "RELNAME", "PCBL0071", E),
    r("CBLDCLOG", "PRINT", "PCBL0073", E),
    r("CBLDCMCF", "ADLTAP", "PCBL0075", Does::Refused(MCF_TIMER)),
    r("CBLDCMCF", "APINFO", "PCBL0076", Does::Refused("the state of MCF applications, which a run does not have")),
    r("CBLDCMCF", "CLOSE", "PCBL0077", E),
    r("CBLDCMCF", "COMMIT", "PCBL0078", E),
    r("CBLDCMCF", "CONTEND", "PCBL0079", E),
    r("CBLDCMCF", "EXECAP", "PCBL0080", Does::Refused("starting an MHP from a UAP is not executed")),
    r("CBLDCMCF", "MAINLOOP", "PCBL0081", E),
    r("CBLDCMCF", "OPEN", "PCBL0082", E),
    r("CBLDCMCF", "RECEIVE", "PCBL0083", E),
    r("CBLDCMCF", "RECVSYNC", "PCBL0084", Does::Refused("synchronous message receive is not executed")),
    r("CBLDCMCF", "REPLY", "PCBL0085", E),
    r("CBLDCMCF", "RESEND", "PCBL0086", Does::Refused("resending a message is not executed")),
    r("CBLDCMCF", "ROLLBACK", "PCBL0087", E),
    r("CBLDCMCF", "SEND", "PCBL0088", E),
    r("CBLDCMCF", "SENDRECV", "PCBL0089", Does::Refused("synchronous message send and receive is not executed")),
    r("CBLDCMCF", "SENDSYNC", "PCBL0090", Does::Refused("synchronous message send is not executed")),
    r("CBLDCMCF", "TACTCN", "PCBL0091", Does::Refused(MCF_CONNECTION)),
    r("CBLDCMCF", "TACTLE", "PCBL0092", Does::Refused(MCF_CONNECTION)),
    r("CBLDCMCF", "TDCTCN", "PCBL0093", Does::Refused(MCF_CONNECTION)),
    r("CBLDCMCF", "TDCTLE", "PCBL0094", Does::Refused(MCF_CONNECTION)),
    r("CBLDCMCF", "TDLQLE", "PCBL0095", Does::Refused(MCF_CONNECTION)),
    r("CBLDCMCF", "TEMPGET", "PCBL0096", E),
    r("CBLDCMCF", "TEMPPUT", "PCBL0097", E),
    r("CBLDCMCF", "TIMERCAN", "PCBL0098", Does::Refused(MCF_TIMER)),
    r("CBLDCMCF", "TIMERSET", "PCBL0099", Does::Refused(MCF_TIMER)),
    r("CBLDCMCF", "TLSCN", "PCBL0100", Does::Refused(MCF_CONNECTION)),
    r("CBLDCMCF", "TLSCOM", "PCBL0101", Does::Refused("the state of the MCF communication service, which a run does not have")),
    r("CBLDCMCF", "TLSLE", "PCBL0102", Does::Refused(MCF_CONNECTION)),
    r("CBLDCMCF", "TLSLN", "PCBL0103", Does::Refused(MCF_CONNECTION)),
    r("CBLDCMCF", "TOFLN", "PCBL0104", Does::Refused(MCF_CONNECTION)),
    r("CBLDCMCF", "TONLN", "PCBL0105", Does::Refused(MCF_CONNECTION)),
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
    r("CBLDCRSV", "MAINLOOP", "PCBL0129", E),
    r("CBLDCTAM", "ERS", "PCBL0133", E),
    r("CBLDCTAM", "ERSR", "PCBL0133", E),
    r("CBLDCTAM", "ZRS", "PCBL0133", E),
    r("CBLDCTAM", "ZRSR", "PCBL0133", E),
    r("CBLDCTAM", "FCHR", "PCBL0134", E),
    r("CBLDCTAM", "FCHU", "PCBL0134", E),
    r("CBLDCTAM", "FGER", "PCBL0134", E),
    r("CBLDCTAM", "FGEU", "PCBL0134", E),
    r("CBLDCTAM", "FGTR", "PCBL0134", E),
    r("CBLDCTAM", "FGTU", "PCBL0134", E),
    r("CBLDCTAM", "FLER", "PCBL0134", E),
    r("CBLDCTAM", "FLEU", "PCBL0134", E),
    r("CBLDCTAM", "FLTR", "PCBL0134", E),
    r("CBLDCTAM", "FLTU", "PCBL0134", E),
    r("CBLDCTAM", "FTPR", "PCBL0134", E),
    r("CBLDCTAM", "FTPU", "PCBL0134", E),
    r("CBLDCTAM", "FNXR", "PCBL0134", E),
    r("CBLDCTAM", "FNXU", "PCBL0134", E),
    r("CBLDCTAM", "VCHR", "PCBL0134", E),
    r("CBLDCTAM", "VCHU", "PCBL0134", E),
    r("CBLDCTAM", "VGER", "PCBL0134", E),
    r("CBLDCTAM", "VGEU", "PCBL0134", E),
    r("CBLDCTAM", "VGTR", "PCBL0134", E),
    r("CBLDCTAM", "VGTU", "PCBL0134", E),
    r("CBLDCTAM", "VLER", "PCBL0134", E),
    r("CBLDCTAM", "VLEU", "PCBL0134", E),
    r("CBLDCTAM", "VLTR", "PCBL0134", E),
    r("CBLDCTAM", "VLTU", "PCBL0134", E),
    r("CBLDCTAM", "VTPR", "PCBL0134", E),
    r("CBLDCTAM", "VTPU", "PCBL0134", E),
    r("CBLDCTAM", "VNXR", "PCBL0134", E),
    r("CBLDCTAM", "VNXU", "PCBL0134", E),
    r("CBLDCTAM", "GST", "PCBL0135", SYSTEM),
    r("CBLDCTAM", "INFO", "PCBL0136", SYSTEM),
    r("CBLDCTAM", "MFY", "PCBL0137", E),
    r("CBLDCTAM", "MFYS", "PCBL0137", E),
    r("CBLDCTAM", "STR", "PCBL0137", E),
    r("CBLDCTAM", "WFY", "PCBL0137", E),
    r("CBLDCTAM", "WFYS", "PCBL0137", E),
    r("CBLDCTAM", "YTR", "PCBL0137", E),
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
        "CBLDCJNL" => "01101", // PCBL0063
        "CBLDCLCK" => "00401", // PCBL0069
        "CBLDCLOG" => "01900", // PCBL0073
        "CBLDCMCF" => "72028", // PCBL0082 and every page of CBLDCMCF
        "CBLDCRPC" => "00301", // PCBL0114
        "CBLDCRSV" => "00301", // PCBL0129
        // Of CBLDCDAM and CBLDCTAM: data::execute.
        _ => "00908", // CBLDCTRN, PCBL0139
    }
}

/// The program of OpenTP1 of this name, if it is one.
pub fn program(name: &str) -> Option<&'static Program> {
    let name = name.trim_end();
    PROGRAMS.iter().find(|p| p.name.eq_ignore_ascii_case(name))
}

/// Why a run unit whose data are EBCDIC does not start with `[opentp1]`: the run reads and sets
/// the request and status codes of OpenTP1 (3000-3-D55-A0 PCBL0027) as characters of ASCII only.
pub const EBCDIC: &str = "not supported: [opentp1] in a run unit whose data are EBCDIC (CHARSET\"EBCDIC\"): the run reads and sets the request and status codes of OpenTP1 (3000-3-D55-A0 PCBL0027) as characters of ASCII only; nothing was executed";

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
    /// Another branch made the transaction only roll back, and no page tells whether this one, which began later or was
    /// between it and the root branch, has that state: TXINFORM asks (UTP033).
    others_roll_back: bool,
    /// Whether the client of the service program which this process of an SPP executes is an MHP, or below one.
    under_mhp: BelowMhp,
    /// The resources which the transaction has locked: data name C of CBLDCLCK('GET     '), and
    /// whether for updates ('EX'). A global transaction has them, with all of its branches (PCBL0069).
    locks: Vec<(Vec<u8>, bool)>,
    /// The locks of the global transactions of the processes which called this one.
    foreign: Vec<(Vec<u8>, bool)>,
    /// Which process it is: 0 for the run itself, the others for service groups.
    process: usize,
    /// Which global transaction it is in, or was last in.
    transaction: u64,
    /// Which branch of it: the CALLs of a chained RPC are one (PROG0062).
    branch_id: u64,
    /// The transaction is that of the client: this process is not its root branch.
    branch: bool,
    /// A CALL as part of the transaction was RPC without an answer.
    without_answer: bool,
    /// A branch of the transaction other than its root called CBLDCTRN('U-ROLL  ').
    branch_rolled_back: bool,
    /// CBLDCRSV('MAINLOOP') was called.
    main_loop: bool,
    /// A service program is executed.
    serving: bool,
    /// How many branches the branch of the service program made by CALLs. One which goes on by chained
    /// RPC keeps them (2.3.4 (4) of 3000-3-D51-A0, PROG0062).
    children: usize,
    /// CBLDCTRN was called, together with which most calls of TX cannot be used.
    trn_used: bool,
    tx: tx::Tx,
    /// The service of XATMI which this process executes.
    xatmi: Option<xatmi::Serving>,
    /// What the service of XATMI gives which this process called.
    outcome: Option<xatmi::Outcome>,
    /// MCF on TCP/IP: its OPEN, MAINLOOP, CLOSE, and the service of the message executed now.
    pub mcf: mcf::McfSession,
}

/// Whether a service program of an SPP is executed for the service program of an MHP.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum BelowMhp {
    #[default]
    No,
    /// The service program of the MHP called it.
    Called,
    /// Another SPP called it, which is below an MHP itself.
    Further,
}

/// The number of the next global transaction.
fn next_transaction() -> u64 {
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    LAST.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1
}

impl Session {
    /// The process `process` of a service group, whose main program, which the run does not execute,
    /// waits in CBLDCRSV('MAINLOOP').
    pub fn server(process: usize) -> Session {
        Session { process, state: State::Opened, open_called: true, main_loop: true, ..Session::default() }
    }

    /// The transaction which this process began and which is still open.
    pub fn own_transaction(&self) -> Option<u64> {
        (self.in_transaction && !self.branch).then_some(self.transaction)
    }

    /// Whether the call is one of an MHP: its service program is executed, or the run is its process and executes the main
    /// program. The process of a service group is one of an SPP, also if the MHP called it.
    fn is_mhp(&self, opentp1: &OpenTp1) -> bool {
        !self.is_server() && (self.mcf.is_serving() || opentp1.mcf.messages.is_some())
    }

    /// Before a service program is executed in this process of an SPP: who calls it.
    ///
    /// The main program of an MHP is not meant: it can begin a transaction before and after MAINLOOP (3.7.1 (5) of
    /// 3000-3-D51-A0, PROG0112), and what forbids the calls in an SPP is on the service programs of an MHP.
    pub fn called_by(&mut self, client: &Session) {
        self.under_mhp = match client.under_mhp {
            BelowMhp::No if client.mcf.is_serving() => BelowMhp::Called,
            BelowMhp::No => BelowMhp::No,
            BelowMhp::Called | BelowMhp::Further => BelowMhp::Further,
        };
    }

    /// Before a call which would begin a transaction or make it roll back in a service program of an SPP below an MHP: the
    /// guide forbids it where the MHP calls the SPP, and the pages of the calls allow it in every SPP; of an SPP which that
    /// one calls no page tells. The calls which would do nothing have a status there.
    fn controls_below_mhp(&self, what: &str, policy: &Policy) -> Result<(), String> {
        let place = match self.under_mhp {
            BelowMhp::No => return Ok(()),
            BelowMhp::Called => "an SPP which the service program of an MHP called",
            BelowMhp::Further => "an SPP which was called by an SPP below an MHP, where no page tells whether it is forbidden",
        };
        // "as-in-spp"
        accepted(registry().decide("UTP034", policy), format!("{what} in a service program of {place}"))
    }

    /// This branch knows that the transaction can only roll back: by what it called itself, or by the status of its CALL.
    fn can_only_roll_back(&mut self) {
        (self.rollback_only, self.others_roll_back) = (true, false);
    }

    /// The process of a service group, and not the run itself.
    pub fn is_server(&self) -> bool {
        self.process != 0
    }

    /// The transaction which it is in, or was last in.
    pub fn last_transaction(&self) -> u64 {
        self.transaction
    }

    /// The transaction `ended` has ended: the chained RPCs which this process made in it have too.
    pub fn transaction_ended(&mut self, ended: u64) {
        if self.transaction == ended {
            self.chained.clear();
            (self.without_answer, self.branch_rolled_back) = (false, false);
        }
    }

    /// Before a service program is executed in this process for `client`, or for a client which is
    /// not there: it is a branch of the client's transaction, or executed without one (PCBL0030).
    /// `continues`: it is the branch of the CALL before ([`Occupied::continues`]).
    pub fn serve(&mut self, joins: bool, continues: bool, client: Option<&mut Session>) {
        self.serving = true;
        if !continues {
            self.children = 0;
        }
        // The next CALL of a chained RPC is the same branch, with what it did before.
        self.rollback_only &= joins && continues;
        self.others_roll_back = match self.rollback_only {
            true => self.others_roll_back,
            false => joins && client.as_ref().is_some_and(|c| c.rollback_only || c.others_roll_back),
        };
        (self.in_transaction, self.branch) = (joins, joins);
        if joins && !continues {
            self.branch_id = next_transaction();
        }
        match client {
            Some(c) => {
                self.foreign = c.foreign.clone();
                if joins {
                    self.transaction = c.transaction;
                    (self.without_answer, self.branch_rolled_back) = (c.without_answer, c.branch_rolled_back);
                    self.locks = std::mem::take(&mut c.locks);
                } else {
                    self.foreign.extend(c.locks.iter().cloned());
                }
            }
            None if joins => {
                self.transaction = next_transaction();
                (self.without_answer, self.branch_rolled_back) = (false, false);
            }
            None => {}
        }
    }

    /// After it. Refuses a transaction which the service program began and did not end.
    pub fn served(&mut self, service: &str, mut client: Option<&mut Session>, policy: &Policy) -> Result<(), String> {
        if self.own_transaction().is_some() {
            let place = format!("the service program of {service} comes back with a transaction which it began with CBLDCTRN('BEGIN   ') or TXBEGIN and did not end (PCBL0030, PCBL0176)");
            return stop(refusal(registry().decide("UTP011", policy), place));
        }
        let outcome = self.end_of_service();
        if let Some(c) = client.as_deref_mut() {
            c.outcome = outcome;
        }
        if let Some(c) = client.filter(|_| self.branch) {
            c.locks = std::mem::take(&mut self.locks);
            // The root branch is told of it (PROG0060 of 3000-3-D51-A0); of a branch between them nothing is said.
            if self.rollback_only && !c.rollback_only {
                (c.rollback_only, c.others_roll_back) = (true, c.branch);
            }
            c.without_answer |= self.without_answer;
            c.branch_rolled_back |= self.branch_rolled_back;
        }
        self.locks.clear();
        self.foreign.clear();
        (self.serving, self.in_transaction, self.branch) = (false, false, false);
        Ok(())
    }

    /// Whether the transaction which it is a branch of can only be rolled back.
    pub fn rolls_back(&self) -> bool {
        self.rollback_only
    }
}

/// What a CALL of a program of OpenTP1 comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// It is done.
    Done,
    /// A service program has to be executed; [`answered`] ends the call.
    Service(ServiceCall),
    /// The same for TPCALL, whose service program gets this; [`xatmi::answered`] ends the call.
    Xatmi(ServiceCall, xatmi::Request),
    /// CBLDCRSV('MAINLOOP'): the service programs of these requests have to be executed, one after the
    /// other; [`main_loop_ended`] ends the call.
    MainLoop(Vec<ServiceRequest>),
    /// CBLDCMCF('MAINLOOP'): the service programs of these messages have to be executed, one after the
    /// other; [`main_loop_ended`] ends the call.
    McfMainLoop(Vec<mcf::McfMessage>),
}

/// A CALL of a service with a service program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceCall {
    pub group: String,
    pub name: String,
    pub program: String,
    pub input: Vec<u8>,
    /// Data name I.
    pub answer_length: i32,
    /// Data name C.
    kind: i32,
    /// The service is a branch of the transaction.
    pub joins: bool,
}

impl ServiceCall {
    /// What the service program gets for its answer: nothing for RPC without an answer.
    pub fn room(&self) -> Option<i32> {
        (self.kind & !32 != 1).then_some(self.answer_length)
    }
}

/// What keeps the process of a service group. The run has one process for each, as `parallel_count`
/// is 1 where nothing sets it (DEFI0133 of システム定義 3000-3-D52-C0); what needs another one is refused.
#[derive(Clone, Debug, Default)]
pub struct Occupied {
    /// By chained RPC: the process of the client, the transaction in which the first CALL was made,
    /// and whether it is part of it.
    chain: Option<(usize, Option<u64>, bool)>,
    /// By a transaction, until it ends (2.3.4 of 3000-3-D51-A0, PROG0062), and why.
    held: Option<(u64, &'static str)>,
}

impl Occupied {
    /// Why the process cannot take this CALL, if it cannot. A chained RPC goes on in the same process
    /// with C = 4, and ends with C = 0 (2.1.11 (1) of 3000-3-D51-A0, PROG0043).
    pub fn keeps_from(&self, call: &ServiceCall, client: &Session) -> Option<&'static str> {
        if let Some((_, why)) = self.held {
            return Some(why);
        }
        match self.chain {
            Some((process, _, joins)) if process != client.process || !(call.kind == 0 || call.kind & !32 == 4 && call.joins == joins) => Some("a chained RPC keeps it (PROG0043)"),
            _ => None,
        }
    }

    /// Whether the CALL goes on with the branch of the transaction which a chained RPC has open: the
    /// CALLs of a chained RPC are one branch (2.3.4 (4) of 3000-3-D51-A0, PROG0062).
    pub fn continues(&self, call: &ServiceCall) -> bool {
        call.joins && matches!(self.chain, Some((_, _, true)))
    }

    /// After the service program came back; `server` is its process, `files` and `services` the user files of the run.
    pub fn after(&mut self, call: &ServiceCall, client: &mut Session, server: &Session, files: &data::Files, services: &data::FileServices) {
        let transaction = client.in_transaction.then_some(client.transaction);
        let continues = self.continues(call);
        match call.kind & !32 {
            4 => self.chain = self.chain.or(Some((client.process, transaction, call.joins))),
            _ if call.kind == 0 => self.chain = None,
            _ => {}
        }
        if call.joins {
            client.children += usize::from(!continues);
            // A synchronous CALL frees the process where nothing of it uses a resource manager and it has at most
            // one branch of its own ("ノーアクセス最適化", 2.3.5 (6) and (7) of 3000-3-D51-A0, PROG0063); RPC
            // without an answer does not.
            if call.kind == 1 || call.kind == 0 && server.children > 1 {
                self.held = transaction.map(|t| (t, "it is part of a transaction until that ends (PROG0062)"));
            } else if call.kind == 0 && files.keeps(services, client, server) {
                self.held = transaction.map(|t| (t, "it used DAM files or TAM tables as part of a transaction, which keeps it until that ends, unless the client is linked with the same resource managers (PROG0062, PROG0063): all-linked = true in [opentp1] says so"));
            }
        }
    }

    /// The transaction `ended` has ended (PROG0043, PROG0062).
    pub fn transaction_ended(&mut self, ended: u64) {
        self.held = self.held.filter(|&(t, _)| t != ended);
        self.chain = self.chain.filter(|(_, t, _)| *t != Some(ended));
    }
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
    /// Whether the process has the transaction attribute: `atomic-update` of `[opentp1]`, or of the
    /// service group whose service program is executed.
    pub atomic_update: Option<bool>,
    /// A service program is executed, and the call is in a program which it called.
    pub in_subprogram: bool,
    /// The levels of the points no manual settles, of the first program.
    pub policy: &'a Policy,
    /// Where the message log goes.
    pub log: &'a mut dyn Write,
    /// The user files, one for all processes of the run.
    pub files: &'a mut data::Files,
    /// The date and time of the description, where a message does not give its own (TCPI0069).
    pub now: Option<Now>,
}

fn stop<T>(text: String) -> Result<T, String> {
    Err(text)
}

/// The text of `bytes` up to the first space (or NUL), as the names of PCBL0114 end.
fn up_to_space(bytes: &[u8]) -> &[u8] {
    let end = bytes.iter().position(|&b| b == b' ' || b == 0).unwrap_or(bytes.len());
    &bytes[..end]
}

/// Executes a CALL of a program of OpenTP1: `name` is one for which [`program`] gives [`Does::Executed`] or
/// [`Does::InPart`]. Gives an error, and changes nothing, for what is refused.
pub fn execute(name: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let p = program(name).expect("a program of OpenTP1");
    let policy = around.policy;
    if p.does == Does::Executed {
        return xopen(p, args, session, around);
    }
    // The parameters of each page are its form (形式); another number is the point UTP004.
    if args.count() == 0 || args.is_omitted(0) {
        let place = format!("CALL '{}' without its first parameter, with the request code and the status code (3000-3-D55-A0 PCBL0027)", p.name);
        return stop(refusal(registry().decide("UTP004", policy), place));
    }
    let first = args.bytes(0)?;
    if first.len() < 13 {
        return stop(too_short(args, policy, 0, first.len(), 13, &format!("the request code and the status code of CALL '{}' (PCBL0027)", p.name)));
    }
    let is_file_service = matches!(p.name, "CBLDCDAM" | "CBLDCTAM");
    let code = if is_file_service { data::request_code(args)? } else { String::from_utf8_lossy(&first[..8]).trim_end_matches(' ').to_string() };
    // PCBL0115: after CLOSE the programs of OpenTP1 cannot be used, whatever the request code, and OPEN cannot be called again.
    if session.state == State::Closed {
        return stop(refusal(registry().decide("UTP002", policy), format!("CALL '{}' with the request code '{code}' after CBLDCRPC('CLOSE   ') (PCBL0115)", p.name)));
    }
    if is_file_service {
        // With TXOPEN the UAP has transactions whatever its atomic_update is (5.2.2 of 3000-3-D51-A0, PROG0196).
        if session.tx.open == Some(true) {
            around.atomic_update = Some(true);
        }
        return data::execute(p.name, &code, args, session, around).map(|_| Next::Done);
    }
    let Some(request) = REQUESTS.iter().find(|r| r.program == p.name && r.code == code) else {
        return set_status(args, wrong_code(p.name)).map(|_| Next::Done);
    };
    if let Does::Refused(why) = request.does {
        return stop(format!("not supported: CALL '{}' with the request code '{code}' of OpenTP1 (3000-3-D55-A0 {}): {why}; nothing of the call was executed", p.name, request.page));
    }
    let what = format!("CALL '{}' with the request code '{code}' ({})", p.name, request.page);
    let parameters = match (p.name, code.as_str()) {
        ("CBLDCRPC", "CALL") | ("CBLDCLOG", _) => 3,
        ("CBLDCMCF", "RECEIVE" | "SEND" | "REPLY" | "TEMPGET" | "TEMPPUT") => 3,
        ("CBLDCLCK" | "CBLDCJNL", _) => 2,
        _ => 1,
    };
    let given = (0..args.count()).filter(|&i| !args.is_omitted(i)).count();
    if args.count() != parameters || given != parameters {
        return stop(refusal(registry().decide("UTP004", policy), format!("{what} with {given} arguments, where its page has {parameters}")));
    }
    // PCBL0030 and PCBL0031 name these as not to be called from a service program; the page of the C interface says
    // that what the UAP does then is not guaranteed (PRGC0029 of 3000-3-D54-A0).
    if session.serving && matches!((p.name, code.as_str()), ("CBLDCRPC", "OPEN" | "CLOSE") | ("CBLDCADM", "COMPLETE") | ("CBLDCRSV", "MAINLOOP") | ("CBLDCMCF", "OPEN" | "CLOSE" | "MAINLOOP")) {
        let page = if session.mcf.is_serving() { "PCBL0031" } else { "PCBL0030" };
        return stop(refusal(registry().decide("UTP007", policy), format!("{what} from a service program, which cannot call it ({page})")));
    }
    // PROG0112 (2): the service function of an MHP cannot use the functions of transaction control.
    if session.mcf.is_serving() && p.name == "CBLDCTRN" {
        return stop(refusal(registry().decide("UTP007", policy), format!("{what} from a service program, which cannot call it (PROG0112 of 3000-3-D51-A0)")));
    }
    // PCBL0124: OPEN comes before all other programs of OpenTP1. CALL, CBLDCLOG and CBLDCJNL have a status code
    // for an OPEN which was not called; one which failed was called, as for OPEN again and CLOSE.
    let done = match (p.name, code.as_str()) {
        ("CBLDCRPC", "OPEN") => {
            let c = long_at(args, policy, 0, 16)?;
            // It was called, even if it fails: CLOSE is called then too (PCBL0115), and OPEN, which
            // a process calls once, gives 00302, "すでに呼び出しています" (PCBL0124).
            let again = std::mem::replace(&mut session.open_called, true);
            if c != 0 {
                return set_status(args, "00301").map(|_| Next::Done);
            }
            if again {
                return set_status(args, "00302").map(|_| Next::Done);
            }
            session.state = State::Opened;
            set_status(args, "00000")
        }
        ("CBLDCRPC", "CLOSE") => {
            if !session.open_called {
                return stop(before_open(&what, policy));
            }
            if long_at(args, policy, 0, 16)? != 0 {
                return set_status(args, "00301").map(|_| Next::Done);
            }
            session.state = State::Closed;
            set_status(args, "00000")
        }
        // PCBL0114: 00302, "CBLDCRPC('OPEN    ')を呼び出していません".
        ("CBLDCRPC", "CALL") if !session.open_called => set_status(args, "00302"),
        // PCBL0073: 01901 is also for "CBLDCRPC('OPEN    ')が発行されていません".
        ("CBLDCLOG", _) if !session.open_called => set_status(args, "01901"),
        // PCBL0063: 01105, "CBLDCRPC('OPEN    ')が呼び出されていません".
        ("CBLDCJNL", _) if !session.open_called => set_status(args, "01105"),
        // PCBL0129: 00302 is for an OPEN which was not called, and for MAINLOOP which was.
        ("CBLDCRSV", _) if !session.open_called => set_status(args, "00302"),
        ("CBLDCMCF", _) => return mcf::execute(&what, &code, args, session, around),
        _ if session.state == State::NotOpened => stop(before_open(&what, policy)),
        ("CBLDCRPC", "CALL") => return rpc_call(args, &what, around, session, policy),
        ("CBLDCRSV", "MAINLOOP") => {
            if long_at(args, policy, 0, 16)? != 0 {
                return set_status(args, "00301").map(|_| Next::Done);
            }
            if session.main_loop {
                return set_status(args, "00302").map(|_| Next::Done);
            }
            if session.in_transaction {
                return stop(refusal(registry().decide("UTP011", policy), format!("{what} in a transaction, which no page tells of")));
            }
            let Some(requests) = &around.opentp1.requests else {
                return stop(format!("{what} gets the service requests of [[opentp1.requests]], which the description of the input does not have; requests = [] is for none"));
            };
            session.main_loop = true;
            return Ok(Next::MainLoop(requests.clone()));
        }
        ("CBLDCADM", "COMPLETE") => {
            if long_at(args, policy, 0, 16)? != 0 {
                return set_status(args, "01831").map(|_| Next::Done);
            }
            // 01833: the user server is not starting any more once its start was reported complete (PCBL0034).
            if session.completed {
                return set_status(args, "01833").map(|_| Next::Done);
            }
            session.completed = true;
            set_status(args, "00000")
        }
        ("CBLDCTRN", _) => transaction(args, &what, &code, session, around),
        ("CBLDCLCK", _) => lock(args, &what, &code, session, policy),
        ("CBLDCLOG", "PRINT") => print(args, &what, around),
        ("CBLDCJNL", "UJPUT") => journal(args, around),
        _ => unreachable!("every executed request code is above"),
    };
    done.map(|_| Next::Done)
}

/// The refusal of a call which needs an OPEN before it, and whose page has no status code for it.
fn before_open(what: &str, policy: &Policy) -> String {
    refusal(registry().decide("UTP001", policy), format!("{what} without a successful CBLDCRPC('OPEN    ') before it (PCBL0124)"))
}

/// Executes a call of the X/Open interfaces, whose parameters are the areas of its page: the status is in the last one
/// (chapter 4 of the manual, PCBL0163).
fn xopen(p: &Program, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<Next, String> {
    let policy = around.policy;
    let what = format!("CALL '{}' ({})", p.name, p.page);
    let parameters = match p.name {
        "TPCALL" => 6,
        "TPSVCSTART" => 4,
        "TPRETURN" => 3,
        "TXINFORM" | "TXSETCOMMITRET" | "TXSETTIMEOUT" | "TXSETTRANCTL" => 2,
        _ => 1,
    };
    let given = (0..args.count()).filter(|&i| !args.is_omitted(i)).count();
    if args.count() != parameters || given != parameters {
        return stop(refusal(registry().decide("UTP004", policy), format!("{what} with {given} arguments, where its page has {parameters}")));
    }
    if session.state == State::Closed {
        return stop(refusal(registry().decide("UTP002", policy), format!("{what} after CBLDCRPC('CLOSE   ') (PCBL0115)")));
    }
    if p.name.starts_with("TX") {
        return tx::execute(p, &what, args, session, around).map(|_| Next::Done);
    }
    xatmi::execute(p, &what, args, session, around)
}

/// OpenTP1 asks the SPP to end after the last request: CBLDCRSV('MAINLOOP') gives 00000 (PCBL0129).
pub fn main_loop_ended(args: &mut dyn Arguments) -> Result<(), String> {
    set_status(args, "00000")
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
        Ok(value) => unreachable!("this point of OpenTP1 has no value to accept, but {value} for {place}"),
    }
}

/// For a point with a recorded choice: goes on, with its warning, if a level accepts it.
fn accepted(decision: Decision, place: String) -> Result<(), String> {
    decision.noted().map(|_| ()).map_err(|r| r.with(&place))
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
fn rpc_call(args: &mut dyn Arguments, what: &str, around: &Around, session: &mut Session, policy: &Policy) -> Result<Next, String> {
    let o = around.opentp1;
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
        _ => return set_status(args, "00301").map(|_| Next::Done),
    }
    let (g, i) = (long_at(args, policy, 1, 0)?, long_at(args, policy, 2, 0)?);
    // The names have at most 31 characters, and a space after them.
    let (name, group) = (up_to_space(&service), up_to_space(&group));
    // Without an answer its length is ignored, "応答の長さを設定しても無視されます" (PCBL0114, (1)).
    let answers = c & !32 != 1;
    if name.is_empty() || name.len() > 31 || group.is_empty() || group.len() > 31 || g < 1 || answers && i < 1 {
        return set_status(args, "00301").map(|_| Next::Done);
    }
    if g > MAX_MESSAGE || answers && i > MAX_MESSAGE {
        return stop(format!(
            "not supported: {what} with an input or answer of more than 1 MB, DCRPC_MAX_MESSAGE_SIZE, whose limit the operand rpc_max_message_size can change (PCBL0114); nothing of the call was executed"
        ));
    }
    // A CALL without the transaction to a server which the transaction calls by chained RPC (PCBL0114, (2)).
    if c & 32 != 0 && session.chained.iter().any(|g| g[..] == *group) {
        return set_status(args, "00367").map(|_| Next::Done);
    }
    // The input is read only for a service program: the other answers of `services` do not depend on it.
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
    // "グローバルトランザクションのRPCの形態がすべて同期応答型RPCでなければなりません", for access to TAM tables.
    if joins && c == 1 {
        if around.files.used_tam(session.transaction) {
            return stop(refusal(registry().decide("UTP021", policy), format!("{what} without an answer in a transaction which has used a TAM table, for which every RPC has to be synchronous (4.2.2 (2) of 3000-3-D51-A0, PROG0151)")));
        }
        session.without_answer = true;
    }
    let status = match &s.answer {
        Answer::Program(program) => {
            let input = field(args, policy, 1, 4..4 + g as usize)?;
            return Ok(Next::Service(ServiceCall { group: s.group.clone(), name: s.name.clone(), program: program.clone(), input, answer_length: i, kind: c, joins }));
        }
        Answer::Status(status) if c & !32 == 1 && NOT_WITHOUT_ANSWER.contains(&status.as_str()) => {
            return stop(format!(
                "{what} with 1 in data name C, RPC without an answer, never gives the status {status} which the description of the input has for the service {} of the group {} (PCBL0114, (9)); nothing of the call was executed",
                s.name, s.group
            ));
        }
        Answer::Status(status) => status.as_str(),
        // Without an answer, data names I and J are not set (PCBL0114, (1)).
        Answer::Bytes(_) if c & !32 == 1 => "00000",
        Answer::Bytes(answer) => match status_of_answer(answer.len() as i64, i, joins) {
            "00000" => {
                set_answer(args, policy, answer)?;
                "00000"
            }
            status => status,
        },
    };
    end_call(args, session, c, joins, group, matches!(s.answer, Answer::Bytes(_)), status).map(|_| Next::Done)
}

/// The status code for an answer of `length` bytes, data name D of a service program, where the
/// client has room for `room`, data name I (PCBL0114).
pub fn status_of_answer(length: i64, room: i32, joins: bool) -> &'static str {
    match length {
        // The length of an answer is 1 to DCRPC_MAX_MESSAGE_SIZE.
        n if n < 1 || n > i64::from(MAX_MESSAGE) => "00319",
        // Both codes are for an answer longer than I; with 00326 the branch is rolled back.
        n if n > i64::from(room) => if joins { "00326" } else { "00309" },
        _ => "00000",
    }
}

/// The status code makes the transaction of which the service is a branch only roll back.
pub fn rolls_back(status: &str) -> bool {
    ROLLS_BACK.contains(&status)
}

/// Puts an answer into data name J, and its length into data name I.
fn set_answer(args: &mut dyn Arguments, policy: &Policy, answer: &[u8]) -> Result<(), String> {
    // A J shorter than the answer, with I larger, is the point UTP005.
    let has = args.bytes(2)?.len();
    if has < 4 + answer.len() {
        return stop(too_short(args, policy, 2, has, 4 + answer.len(), "the answer of the service with its length (data names I and J)"));
    }
    args.set_bytes(2, 4, answer)?;
    set_long_at(args, 2, 0, answer.len() as i32)
}

/// Ends CBLDCRPC('CALL    ') after the service program came back: `reply` is data name D and, if the
/// client has room for it, that many bytes of data name C; `None` for RPC without an answer.
pub fn answered(args: &mut dyn Arguments, call: &ServiceCall, reply: Option<(i32, Vec<u8>)>, session: &mut Session, policy: &Policy) -> Result<(), String> {
    let status = match reply {
        None => "00000",
        Some((length, answer)) => match status_of_answer(length.into(), call.answer_length, call.joins) {
            "00000" => {
                set_answer(args, policy, &answer)?;
                "00000"
            }
            status => status,
        },
    };
    end_call(args, session, call.kind, call.joins, call.group.as_bytes(), true, status)
}

/// What a CALL leaves in the process of the client, and its status code. `executed`: the service was
/// executed, and did not only give a status code.
fn end_call(args: &mut dyn Arguments, session: &mut Session, c: i32, joins: bool, group: &[u8], executed: bool, status: &str) -> Result<(), String> {
    // Chained RPC as part of the transaction, which the service answered: the server stays in it.
    if joins && c == 4 && executed && !session.chained.iter().any(|g| g[..] == *group) {
        session.chained.push(group.to_vec());
    }
    if c == 0 {
        session.chained.retain(|g| g[..] != *group);
    }
    if joins && rolls_back(status) {
        session.can_only_roll_back();
    }
    set_status(args, status)
}

/// A point of a service program, which the run asks where it is reached; every level refuses.
pub enum ServicePoint {
    /// A statement which ends the run unit (UTP006).
    Stops,
    /// Not the four parameters of PCBL0030 (UTP008).
    Form,
    /// A use of what its data areas do not have (UTP009).
    Beyond,
    /// The answer, before the program sets it (UTP010).
    Unset,
    /// Something after TPRETURN (UTP028).
    Returned,
}

/// Why the run stops there.
pub fn service_point(point: ServicePoint, place: String, policy: &Policy) -> String {
    let decision = match point {
        ServicePoint::Stops => registry().decide("UTP006", policy),
        ServicePoint::Form => registry().decide("UTP008", policy),
        ServicePoint::Beyond => registry().decide("UTP009", policy),
        ServicePoint::Unset => registry().decide("UTP010", policy),
        ServicePoint::Returned => registry().decide("UTP028", policy),
    };
    refusal(decision, place)
}

/// CBLDCTRN (PCBL0139 to PCBL0145). The UAP needs the transaction attribute.
fn transaction(args: &mut dyn Arguments, what: &str, code: &str, session: &mut Session, around: &mut Around) -> Result<(), String> {
    if session.tx.used {
        return stop(tx::mixed(what, "TX", around.policy));
    }
    session.trn_used = true;
    match around.atomic_update {
        None => return stop(format!("{what} needs the transaction attribute of the UAP, atomic_update of its user service definition, which the description of the input does not tell: atomic-update in [opentp1] (PCBL0139)")),
        Some(false) => {
            let place = format!("{what} from a UAP without the transaction attribute, which the page asks for (atomic-update = false in [opentp1]; PCBL0139)");
            return stop(refusal(registry().decide("UTP003", around.policy), place));
        }
        Some(true) => {}
    }
    let ends = matches!(code, "C-COMMIT" | "C-ROLL" | "U-COMMIT" | "U-ROLL");
    if ends {
        sql_keeps(what, session, around)?;
    }
    let status = match code {
        "BEGIN" if session.in_transaction => "00905",
        "BEGIN" => {
            session.controls_below_mhp(what, around.policy)?;
            begin_transaction(session);
            "00000"
        }
        "INFO" if session.in_transaction => "00001",
        "INFO" => "00000",
        _ if !session.in_transaction => "00905",
        // Only the root branch ends the transaction; U-ROLL from another branch makes it only roll back, and the
        // branch stays in it (PCBL0140, PCBL0141, PCBL0144, PCBL0145).
        "U-ROLL" if session.branch => {
            session.controls_below_mhp(what, around.policy)?;
            session.can_only_roll_back();
            session.branch_rolled_back = true;
            "00000"
        }
        _ if session.branch => "00905",
        // The locks of the transaction are released when it ends (PCBL0070); its chained RPC is no
        // longer processed as a transaction (PCBL0114, (2)). A commit which could only roll back gives
        // 00902, and starts the next transaction or not as another does (PCBL0140, PCBL0144).
        _ => {
            if end_transaction(session, around, code.ends_with("COMMIT"), code.starts_with("C-"))? { "00902" } else { "00000" }
        }
    };
    set_status(args, status)
}

/// Refuses the end of a transaction in a run with EXEC SQL.
fn sql_keeps(what: &str, session: &Session, around: &Around) -> Result<(), String> {
    if around.has_sql && session.in_transaction {
        return stop(format!("not supported: {what} in a run with EXEC SQL, whose database would be a resource manager of the transaction, which the run does not commit or roll back with it; nothing of the call was executed"));
    }
    Ok(())
}

fn begin_transaction(session: &mut Session) {
    session.in_transaction = true;
    session.transaction = next_transaction();
    session.branch_id = session.transaction;
    (session.without_answer, session.branch_rolled_back) = (false, false);
}

/// Ends the transaction of the root branch, and with `chained` begins the next one. Gives whether it was to be committed
/// and could only be rolled back.
fn end_transaction(session: &mut Session, around: &mut Around, commits: bool, chained: bool) -> Result<bool, String> {
    around.files.ended(around.opentp1, session.transaction, commits && !session.rollback_only)?;
    (session.without_answer, session.branch_rolled_back) = (false, false);
    session.locks.clear();
    session.chained.clear();
    session.in_transaction = false;
    if chained {
        begin_transaction(session);
    }
    Ok(std::mem::take(&mut session.rollback_only) && commits)
}

/// CBLDCLCK (PCBL0069 to PCBL0071). Only the transactions of the processes which called a service
/// program contend with its own.
fn lock(args: &mut dyn Arguments, what: &str, code: &str, session: &mut Session, policy: &Policy) -> Result<(), String> {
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
            } else if session.foreign.iter().any(|(l, updates)| l[..] == second[..16] && (*updates || &second[16..18] == b"EX")) {
                if &second[24..30] == b"WAIT  " {
                    return stop(format!("not supported: {what} waits for a resource which a transaction of a UAP that called this service program has locked, until that releases it or the time of the lock service is over: the run goes on with that UAP only after the service program, and has no such time; nothing of the call was executed"));
                }
                "00450"
            } else {
                // A test does not lock the resource (PCBL0069, data name F).
                if &second[32..38] == b"NOTEST" {
                    let updates = &second[16..18] == b"EX";
                    match session.locks.iter_mut().find(|(l, _)| l[..] == second[..16]) {
                        Some((_, had)) => *had |= updates,
                        None => session.locks.push((second[..16].to_vec(), updates)),
                    }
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
            } else if let Some(k) = session.locks.iter().position(|(l, _)| l[..] == second[..16]) {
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

/// Bytes of a program, for the messages of the run: their number, and the text if all are printable
/// characters of ASCII, else the bytes in hexadecimal.
pub fn shown_bytes(bytes: &[u8]) -> String {
    let n = bytes.len();
    match bytes.iter().all(|b| (b' '..=b'~').contains(b)) {
        true => format!("{n} bytes: {}", String::from_utf8_lossy(bytes)),
        false => format!("{n} bytes: X\"{}\"", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>()),
    }
}

/// CBLDCJNL('UJPUT   ') (PCBL0063): id1 has Z at byte 16, id2 the length C, the UJ code D and the data E. The UJ
/// record goes as a line to the messages of the run at once, as those of the message log do: the system journal file
/// gets it at a commit or when the buffer is full (Z = 0) or at once (Z = 1), but always, as no
/// rollback takes it back, and nothing which a run executes reads that file.
fn journal(args: &mut dyn Arguments, around: &mut Around) -> Result<(), String> {
    let policy = around.policy;
    let (z, length, code) = (long_at(args, policy, 0, 16)?, long_at(args, policy, 1, 0)?, long_at(args, policy, 1, 4)?);
    // "jnl_max_datasizeオペランドの値−8".
    let most = around.opentp1.jnl_max_datasize.unwrap_or(JNL_MAX_DATASIZE) - 8;
    let status = if !(0..=1).contains(&z) || !(0..=255).contains(&code) {
        "01101"
    } else if length <= 0 {
        "01102"
    } else if length > most {
        "01103"
    } else {
        let data = field(args, policy, 1, 8..8 + length as usize)?;
        writeln!(around.log, "OpenTP1: user journal, UJ code {code}, {}", shown_bytes(&data)).map_err(|e| e.to_string())?;
        "00000"
    };
    set_status(args, status)
}
