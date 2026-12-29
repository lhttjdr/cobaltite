//! The calls of the XATMI interface which a run executes: TPCALL (PCBL0168), TPSVCSTART (PCBL0176) and TPRETURN
//! (PCBL0174 of 3000-3-D55-A0, which translate the X/Open CAE Specification "The XATMI Specification"; 5.1 of
//! プログラム作成の手引 3000-3-D51-A0, PROG0188 to PROG0192), and the services of `[[opentp1.xatmi-services]]`. The areas are
//! those of PCBL0165.

use std::ops::Range;

use toml_edit::{Item, TableLike};

use super::{
    ascii, before_open, hex, integer, long_at, name_of, refusal, registry, set_long_at, stop, text, too_short, unknown, yes_or_no, Arguments, Around, Next, OpenTp1, Policy, Program, Read, ServiceCall, Session, State,
};

/// The type of a record; one of X_COMMON has the subtype which the XATMI interface definition gives it (PCBL0017).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Octet,
    Common(String),
}

impl Type {
    /// "X_OCTET", or "X_COMMON" and a subtype.
    fn read(t: &str) -> Option<Type> {
        match t.split_once(' ') {
            None => (t == "X_OCTET").then_some(Type::Octet),
            Some((kind, sub)) => (kind == "X_COMMON" && is_subtype(sub)).then(|| Type::Common(sub.to_string())),
        }
    }
}

/// An item of the areas without the spaces which fill it. Only SPACES is a type which is not there (PCBL0168, PCBL0174): X"00" and
/// spaces before a name belong to it.
fn name_in(item: &[u8]) -> &[u8] {
    let end = item.iter().rposition(|&b| b != b' ').map_or(0, |i| i + 1);
    &item[..end]
}

fn is_subtype(t: &str) -> bool {
    (1..=16).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_graphic()) && !is_reserved(t)
}

/// "“dc”，“DC”，“CBLDC”，“tx”，“TX”，“tp”，“TP”で始まる名称は使えません" (1.3.2 (5), PCBL0017).
fn is_reserved(t: &str) -> bool {
    ["dc", "DC", "CBLDC", "tx", "TX", "tp", "TP"].iter().any(|p| t.starts_with(p))
}

const TYPES: &str = "\"X_OCTET\", or \"X_COMMON\" with a space and its subtype of 1 to 16 characters, which does not start with dc, tx, tp or CBLDC (PCBL0017)";

/// A record which is sent; without a type it has no data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Data {
    kind: Option<Type>,
    bytes: Vec<u8>,
}

/// What a service gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// TPESVCERR.
    Error,
    /// By TPRETURN, with TPFAIL or TPSUCCESS and APPL-CODE.
    Returned { fail: bool, code: i32, data: Data },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The service program, by its PROGRAM-ID.
    Program(String),
    Outcome(Outcome),
    /// TP-STATUS which OpenTP1 gives instead, and whether the transaction can only roll back then.
    Status(i32, bool),
}

/// `[[opentp1.xatmi-services]]`: a service which TPCALL calls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XatmiService {
    pub name: String,
    pub group: String,
    pub atomic_update: Option<bool>,
    /// The types which its `service` clause has in the XATMI interface definition, none for `void`; `None` is `ALL`.
    accepts: Option<Vec<Type>>,
    pub answer: Answer,
}

/// The services, and the lengths of the records of X_COMMON by their subtype.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Xatmi {
    pub services: Vec<XatmiService>,
    records: Vec<(String, usize)>,
}

/// "XATMIインタフェースAPIで送受信できる最大データ長は500キロバイトです" (5.1.5, PROG0190); the smaller reading of it.
const MAX_DATA: usize = 500_000;

// TP-STATUS (TPSTATUS of PCBL0165).
const TPOK: i32 = 0;
const TPEINVAL: i32 = 4;
const TPENOENT: i32 = 6;
const TPEOS: i32 = 7;
const TPEPROTO: i32 = 9;
const TPESVCERR: i32 = 10;
const TPESVCFAIL: i32 = 11;
const TPESYSTEM: i32 = 12;
const TPETIME: i32 = 13;
const TPETRAN: i32 = 14;
const TPEOTYPE: i32 = 18;

/// Those which a description can give. TPCALL of OpenTP1 never gives TPEBLOCK, TPEGOTSIG and TPEITYPE (notes 1, 3 and 4 of
/// PCBL0168); the others follow from the call itself.
const STATUSES: [(&str, i32); 6] = [("TPENOENT", TPENOENT), ("TPEOS", TPEOS), ("TPEPROTO", TPEPROTO), ("TPESVCERR", TPESVCERR), ("TPESYSTEM", TPESYSTEM), ("TPETIME", TPETIME)];

// TPSVCDEF-REC.
const TPBLOCK_FLAG: usize = 4;
const TPTRAN_FLAG: usize = 8;
const TPREPLY_FLAG: usize = 12;
const TPTIME_FLAG: usize = 16;
const TPSIGRSTRT_FLAG: usize = 20;
const TPNOCHANGE_FLAG: usize = 32;
const TPSERVICETYPE_FLAG: usize = 36;
const SERVICE_NAME: Range<usize> = 40..55;
// TPTYPE-REC.
const REC_TYPE: Range<usize> = 0..8;
const SUB_TYPE: Range<usize> = 8..24;
const LEN: usize = 24;
const TPTYPE_STATUS: usize = 28;
// TPSTATUS-REC.
const APPL_RETURN_CODE: usize = 8;

/// The areas of a call, with their lengths (PCBL0165).
const TPSVCDEF: (usize, &str) = (55, "TPSVCDEF-REC with the items of TPSVCDEF (PCBL0165)");
const TPTYPE: (usize, &str) = (32, "TPTYPE-REC with the items of TPTYPE (PCBL0165)");
const TPSTATUS: (usize, &str) = (12, "TPSTATUS-REC with the items of TPSTATUS (PCBL0165)");
const TPSVCRET: (usize, &str) = (8, "TPSVCRET-REC with the items of TPSVCRET (PCBL0165)");

impl Xatmi {
    /// Reads `xatmi-services` with the place of each.
    pub(super) fn service(&mut self, table: &dyn TableLike, span: Option<Range<usize>>) -> Read<()> {
        let s = XatmiService::read(table, span.clone())?;
        if self.services.iter().any(|o| o.name == s.name) {
            return Err((format!("xatmi-services has the service {} more than once: TPCALL names a service without its group", s.name), span));
        }
        // The user service definition is one for the service group (DEFI0138 of 3000-3-D52-D0).
        if let Some(o) = self.services.iter().find(|o| o.group == s.group && o.atomic_update.is_some_and(|a| s.atomic_update.is_some_and(|b| a != b))) {
            return Err((format!("the services {} and {} of the group {} have different atomic-update, which is one for a service group", o.name, s.name, s.group), span));
        }
        if let Answer::Program(p) = &s.answer {
            if let Some(o) = self.services.iter().find(|o| o.group == s.group && matches!(&o.answer, Answer::Program(q) if q.eq_ignore_ascii_case(p))) {
                return Err((format!("the services {} and {} of the group {} have the same program {p}, but each service has an entry point of its own (DEFI0138)", o.name, s.name, s.group), span));
            }
        }
        self.services.push(s);
        Ok(())
    }

    /// Reads one of `records`.
    pub(super) fn record(&mut self, table: &dyn TableLike, span: Option<Range<usize>>) -> Read<()> {
        let (mut subtype, mut length) = (None, None);
        for (key, item) in table.iter() {
            match key {
                "subtype" => {
                    let t = text(key, item)?;
                    if !is_subtype(&t) {
                        return Err(("subtype must be 1 to 16 characters of ASCII without spaces, which do not start with dc, tx, tp or CBLDC (PCBL0017)".into(), item.span()));
                    }
                    subtype = Some(t);
                }
                "length" => {
                    let n = usize::try_from(integer(key, item)?).unwrap_or(0);
                    if !(1..=MAX_DATA).contains(&n) {
                        return Err(("length must be 1 to 500000, the bytes of the record: XATMI sends at most 500 KB (PROG0190 of 3000-3-D51-A0)".into(), item.span()));
                    }
                    length = Some(n);
                }
                _ => return Err(unknown(key, "a record of opentp1", item)),
            }
        }
        let (Some(subtype), Some(length)) = (subtype, length) else { return Err(("a record of opentp1 needs subtype and length".into(), span)) };
        if self.length_of(&subtype).is_some() {
            return Err((format!("records has the subtype {subtype} more than once"), span));
        }
        self.records.push((subtype, length));
        Ok(())
    }

    /// Once all is read: the records which the services name are there. Gives the service and what is wrong.
    pub(super) fn check(&self) -> Result<(), (usize, String)> {
        for (i, s) in self.services.iter().enumerate() {
            let sent = match &s.answer {
                Answer::Outcome(Outcome::Returned { data, .. }) => Some(data),
                _ => None,
            };
            for t in s.accepts.iter().flatten().chain(sent.and_then(|d| d.kind.as_ref())) {
                let Type::Common(sub) = t else { continue };
                let Some(length) = self.length_of(sub) else {
                    return Err((i, format!("the service {} has X_COMMON {sub}, whose length [[opentp1.records]] does not have", s.name)));
                };
                if let Some(d) = sent.filter(|d| d.kind.as_ref() == Some(t) && d.bytes.len() != length) {
                    return Err((i, format!("the answer of the service {} has {} bytes, but the record X_COMMON {sub} has {length}", s.name, d.bytes.len())));
                }
            }
        }
        Ok(())
    }

    fn length_of(&self, subtype: &str) -> Option<usize> {
        self.records.iter().find(|(s, _)| s == subtype).map(|&(_, n)| n)
    }

    /// The first service with a service program: its name and its group. Its process is never the run itself.
    pub fn served(&self) -> Option<(&str, &str)> {
        self.services.iter().find(|s| matches!(s.answer, Answer::Program(_))).map(|s| (s.name.as_str(), s.group.as_str()))
    }
}

impl XatmiService {
    fn read(table: &dyn TableLike, span: Option<Range<usize>>) -> Read<XatmiService> {
        let (mut name, mut group, mut atomic_update, mut accepts) = (None, None, None, None);
        let (mut program, mut bytes, mut status) = (None, None, None);
        let (mut kind, mut code, mut fail, mut rollback_only) = (None, None, None, None);
        let is_answered = |a: &Option<String>, b: &Option<Vec<u8>>, c: &Option<i32>| a.is_some() || b.is_some() || c.is_some();
        for (key, item) in table.iter() {
            match key {
                "name" => {
                    let t = text(key, item)?;
                    if !(1..=15).contains(&t.len()) || !t.bytes().all(|b| b.is_ascii_graphic()) {
                        return Err(("name must be 1 to 15 characters of ASCII without spaces, as SERVICE-NAME of TPCALL has 15 (PCBL0165)".into(), item.span()));
                    }
                    name = Some(t);
                }
                "group" => group = Some(name_of(key, item)?),
                "atomic-update" => atomic_update = Some(yes_or_no(key, item)?),
                "accepts" => accepts = Some(accepted(item)?),
                "program" | "answer" | "answer-hex" | "status" if is_answered(&program, &bytes, &status) => {
                    return Err(("a service of XATMI has one of program, answer, answer-hex and status".into(), item.span()));
                }
                "program" => {
                    let t = text(key, item)?;
                    if !(1..=20).contains(&t.len()) || !t.bytes().all(|b| b.is_ascii_graphic()) || is_reserved(&t) {
                        return Err(("program must be the PROGRAM-ID of a service program, 1 to 20 characters of ASCII without spaces, which do not start with dc, tx, tp or CBLDC (PCBL0017)".into(), item.span()));
                    }
                    program = Some(t);
                }
                "answer" => bytes = Some(ascii(key, item)?),
                "answer-hex" => bytes = Some(hex(key, item)?),
                "type" => kind = Some(Type::read(&text(key, item)?).ok_or_else(|| (format!("type must be {TYPES}"), item.span()))?),
                "appl-code" => code = Some(integer(key, item)?),
                "fail" => fail = Some(yes_or_no(key, item)?),
                "status" => {
                    let t = text(key, item)?;
                    let Some(&(_, n)) = STATUSES.iter().find(|(s, _)| *s == t) else {
                        return Err((format!("status {t} is not one which the description of a service of XATMI can give: TPENOENT, TPEOS, TPEPROTO, TPESVCERR, TPESYSTEM or TPETIME (PCBL0168); fail = true with answer is for TPESVCFAIL"), item.span()));
                    };
                    status = Some(n);
                }
                "rollback-only" => rollback_only = Some(yes_or_no(key, item)?),
                _ => return Err(unknown(key, "a service of XATMI", item)),
            }
        }
        let (Some(name), Some(group), Some(accepts)) = (name, group, accepts) else {
            return Err(("a service of XATMI needs name, group, and accepts with the types of its service clause in the XATMI interface definition (PCBL0017)".into(), span));
        };
        if bytes.is_none() && (kind.is_some() || code.is_some() || fail.is_some()) {
            return Err((format!("the service {name} has type, appl-code or fail, which are only for answer and answer-hex"), span));
        }
        // "TPESYSTEMがリターンしても，rollback_only状態とならない場合もあります" (note 6 of PCBL0168).
        if rollback_only.is_some() != (status == Some(TPESYSTEM)) {
            return Err((format!("the service {name}: rollback-only is needed with status = \"TPESYSTEM\", and only there: whether a transaction of the caller can only roll back then (PCBL0168)"), span));
        }
        let answer = match (program, bytes, status) {
            (Some(p), ..) => Answer::Program(p),
            (_, Some(b), _) if b.is_empty() && kind.is_some() => return Err((format!("the service {name} has a type for an answer without data"), span)),
            (_, Some(b), _) if b.len() > MAX_DATA => return Err((format!("the answer of the service {name} has more than 500000 bytes: XATMI sends at most 500 KB (PROG0190 of 3000-3-D51-A0)"), span)),
            (_, Some(b), _) => {
                let kind = if b.is_empty() { None } else { Some(kind.unwrap_or(Type::Octet)) };
                Answer::Outcome(Outcome::Returned { fail: fail.unwrap_or(false), code: code.unwrap_or(0), data: Data { kind, bytes: b } })
            }
            (.., Some(TPESVCERR)) => Answer::Outcome(Outcome::Error),
            (.., Some(n)) => Answer::Status(n, rollback_only.unwrap_or(false)),
            _ => return Err((format!("the service {name} needs program, answer, answer-hex or status"), span)),
        };
        Ok(XatmiService { name, group, atomic_update, accepts, answer })
    }

    /// Whether it can get such a record. One without data is taken by every service, and X_OCTET also by one with `void`
    /// (1.3.2 (2)(b), PCBL0017).
    fn takes(&self, kind: Option<&Type>) -> bool {
        match (&self.accepts, kind) {
            (None, _) | (_, None) => true,
            (Some(all), Some(k)) => all.contains(k) || all.is_empty() && *k == Type::Octet,
        }
    }

    /// `void`: it uses no record.
    fn is_void(&self) -> bool {
        self.accepts.as_ref().is_some_and(Vec::is_empty)
    }
}

/// `accepts`: the types, or `["ALL"]`.
fn accepted(item: &Item) -> Read<Option<Vec<Type>>> {
    let wrong = || (format!("accepts must be a list: [\"ALL\"], [] for void, or types, each {TYPES}"), item.span());
    let all = item.as_array().ok_or_else(wrong)?;
    let texts: Vec<&str> = all.iter().map(|v| v.as_str()).collect::<Option<_>>().ok_or_else(wrong)?;
    if texts == ["ALL"] {
        return Ok(None);
    }
    texts.into_iter().map(Type::read).collect::<Option<Vec<_>>>().map(Some).ok_or_else(wrong)
}

// -- executing ----------------------------------------------------------------

/// What TPCALL sends to a service program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    service: String,
    joins: bool,
    data: Data,
}

/// The service which the process of a service group executes.
#[derive(Clone, Debug)]
pub(super) struct Serving {
    request: Request,
    /// TPSVCSTART was successful.
    started: bool,
    /// What TPRETURN gave.
    pub(super) returned: Option<Outcome>,
}

impl Session {
    /// After [`Session::serve`]: the service is one of XATMI, with this request.
    pub fn deliver(&mut self, request: Request) {
        self.xatmi = Some(Serving { request, started: false, returned: None });
    }

    /// What the client gets of the service, if it was one of XATMI. One which comes back without TPRETURN gives TPESVCERR, and
    /// so does TPSUCCESS where the branch can only roll back; TPESVCERR and TPFAIL make the transaction only roll back
    /// (PCBL0174, PCBL0168).
    pub(super) fn end_of_service(&mut self) -> Option<Outcome> {
        let outcome = match self.xatmi.take()?.returned {
            Some(Outcome::Returned { fail: false, .. }) if self.branch && self.rollback_only => Outcome::Error,
            Some(o) => o,
            None => Outcome::Error,
        };
        self.rollback_only |= self.branch && !matches!(outcome, Outcome::Returned { fail: false, .. });
        Some(outcome)
    }
}

fn needs(args: &dyn Arguments, policy: &Policy, i: usize, (size, what): (usize, &str)) -> Result<(), String> {
    match args.bytes(i)?.len() {
        has if has < size => stop(too_short(args, policy, i, has, size, what)),
        _ => Ok(()),
    }
}

/// The first `n` bytes of a data record.
fn record_of(args: &dyn Arguments, policy: &Policy, i: usize, n: usize) -> Result<Vec<u8>, String> {
    let mut bytes = args.bytes(i)?;
    if bytes.len() < n {
        return stop(too_short(args, policy, i, bytes.len(), n, "the record by its type and length (LEN, or the record of X_COMMON; PCBL0165)"));
    }
    bytes.truncate(n);
    Ok(bytes)
}

impl Session {
    /// The service program of XATMI has called TPRETURN.
    pub fn has_returned(&self) -> bool {
        self.xatmi.as_ref().is_some_and(|s| s.returned.is_some())
    }
}

/// Executes a call of XATMI. The number of its parameters is that of its page.
pub(super) fn execute(p: &Program, what: &str, args: &mut dyn Arguments, session: &mut Session, around: &Around) -> Result<Next, String> {
    match p.name {
        "TPCALL" => call(what, args, session, around),
        "TPSVCSTART" => start(what, args, session, around.policy).map(|_| Next::Done),
        "TPRETURN" => give_back(what, args, session, around).map(|_| Next::Done),
        _ => unreachable!("every executed call of XATMI is above"),
    }
}

/// What REC-TYPE, SUB-TYPE and LEN of a TPTYPE-REC say of the record to be sent.
enum Sent {
    Data(Data),
    /// X_OCTET with LEN 0.
    Empty,
    /// A negative LEN.
    Wrong,
    /// A type which is none of COBOL, or a record of X_COMMON which nothing describes.
    NoType,
    NoRecord(String),
}

fn sent(args: &dyn Arguments, policy: &Policy, i: usize, xatmi: &Xatmi) -> Result<Sent, String> {
    let head = args.bytes(i)?;
    let len = long_at(args, policy, i, LEN)?;
    Ok(match name_in(&head[REC_TYPE]) {
        // Without a type the record and LEN are ignored.
        b"" => Sent::Data(Data::default()),
        b"X_OCTET" if len < 0 => Sent::Wrong,
        b"X_OCTET" if len == 0 => Sent::Empty,
        b"X_OCTET" => Sent::Data(Data { kind: Some(Type::Octet), bytes: record_of(args, policy, i + 1, limited(len as usize)?)? }),
        // LEN is ignored where the type has a length of its own.
        b"X_COMMON" => {
            let sub = name_in(&head[SUB_TYPE]).escape_ascii().to_string();
            match xatmi.length_of(&sub) {
                Some(n) => Sent::Data(Data { kind: Some(Type::Common(sub)), bytes: record_of(args, policy, i + 1, n)? }),
                None => Sent::NoRecord(sub),
            }
        }
        _ => Sent::NoType,
    })
}

fn limited(n: usize) -> Result<usize, String> {
    if n > MAX_DATA {
        return stop(format!("not supported: a record of {n} bytes, as XATMI of OpenTP1 sends at most 500 KB (PROG0190 of 3000-3-D51-A0); nothing of the call was executed"));
    }
    Ok(n)
}

fn no_record(what: &str, sub: &str) -> String {
    format!("{what} with a record of X_COMMON and the subtype {sub}, whose length the description of the input does not have in [[opentp1.records]]; nothing of the call was executed")
}

fn empty_octet(what: &str, policy: &Policy) -> String {
    refusal(registry().decide("UTP026", policy), format!("{what} with a record of X_OCTET whose LEN is 0, which is not to be set for it"))
}

/// TPCALL (PCBL0168): TPSVCDEF-REC, ITPTYPE-REC, IDATA-REC, OTPTYPE-REC, ODATA-REC, TPSTATUS-REC.
fn call(what: &str, args: &mut dyn Arguments, session: &mut Session, around: &Around) -> Result<Next, String> {
    let (o, policy) = (around.opentp1, around.policy);
    for (i, area) in [(0, TPSVCDEF), (1, TPTYPE), (3, TPTYPE), (5, TPSTATUS)] {
        needs(args, policy, i, area)?;
    }
    if session.state == State::NotOpened {
        return stop(before_open(what, policy));
    }
    // Table 4-2 has no place in an MHP for it (PCBL0163): "TPCALLが間違った状況で呼ばれました" (PCBL0168).
    if session.is_mhp(o) {
        return status(args, TPEPROTO).map(|_| Next::Done);
    }
    // "TPSVCSTARTを呼ぶ前に，サービスルーチン内でほかのXATMIの呼び出しをするとエラーになります" (PCBL0176).
    if session.xatmi.as_ref().is_some_and(|s| !s.started) {
        return status(args, TPEPROTO).map(|_| Next::Done);
    }
    let mut flags = Vec::new();
    for at in [TPBLOCK_FLAG, TPTRAN_FLAG, TPTIME_FLAG, TPSIGRSTRT_FLAG, TPNOCHANGE_FLAG] {
        flags.push(long_at(args, policy, 0, at)?);
    }
    let head = args.bytes(0)?;
    let name = name_in(&head[SERVICE_NAME]);
    let record = sent(args, policy, 1, &o.xatmi)?;
    if flags.iter().any(|f| !(0..=1).contains(f)) || name.is_empty() || long_at(args, policy, 3, LEN)? <= 0 || matches!(record, Sent::Wrong) {
        return status(args, TPEINVAL).map(|_| Next::Done);
    }
    let (no_tran, no_time) = (flags[1] == 1, flags[2] == 1);
    let Some(s) = o.xatmi.services.iter().find(|s| s.name.as_bytes() == name) else {
        return stop(format!("{what}: the description of the input does not have the service {} in [[opentp1.xatmi-services]]; nothing of the call was executed", name.escape_ascii()));
    };
    // TPTRAN is ignored outside a transaction.
    let joins = session.in_transaction && !no_tran;
    if joins && !o.joins(s.group.as_bytes()) {
        return status(args, TPETRAN).map(|_| Next::Done);
    }
    let data = match record {
        Sent::Data(d) if s.takes(d.kind.as_ref()) => d,
        // "送信データの長さが0の場合でも，サービスを要求できます" (PCBL0017), of a service with `void`.
        Sent::Empty if s.is_void() => Data { kind: Some(Type::Octet), bytes: Vec::new() },
        Sent::Empty if s.takes(Some(&Type::Octet)) => return stop(empty_octet(what, policy)),
        Sent::NoRecord(sub) if s.accepts.is_none() => return stop(no_record(what, &sub)),
        // Not TPEITYPE: "SERVICE-NAMEで使えない型のレコードを渡した場合は，TPESYSTEMがリターンされます。呼び出し側がトランザクションモードの場合は，
        // rollback_only状態となります" (note 4). With TPNOTRAN too, as no service was started, whose failure would leave the transaction alone.
        _ => {
            if session.in_transaction {
                session.can_only_roll_back();
            }
            return status(args, TPESYSTEM).map(|_| Next::Done);
        }
    };
    match &s.answer {
        Answer::Program(program) => {
            let request = Request { service: s.name.clone(), joins, data };
            let call = ServiceCall { group: s.group.clone(), name: s.name.clone(), program: program.clone(), input: Vec::new(), answer_length: 0, kind: 0, joins };
            return Ok(Next::Xatmi(call, request));
        }
        Answer::Outcome(outcome) => {
            finish(what, args, outcome, joins, session, policy)?;
        }
        // Of a transaction the time limit ends the process, so that TPETIME is only for the blocking timeout (note 5).
        Answer::Status(TPETIME, _) if session.in_transaction || no_time => {
            return stop(format!("{what} never gives TPETIME, which the description of the input has for the service {}, in a transaction or with TPNOTIME (PCBL0168); nothing of the call was executed", s.name));
        }
        Answer::Status(n, rolls_back) => {
            if *rolls_back && session.in_transaction {
                session.can_only_roll_back();
            }
            status(args, *n)?;
        }
    }
    Ok(Next::Done)
}

fn status(args: &mut dyn Arguments, n: i32) -> Result<(), String> {
    let last = args.count() - 1;
    set_long_at(args, last, 0, n)
}

/// Ends TPCALL after the service program came back.
pub fn answered(args: &mut dyn Arguments, call: &ServiceCall, session: &mut Session, policy: &Policy) -> Result<(), String> {
    let outcome = session.outcome.take().expect("the service program was one of XATMI");
    finish("CALL 'TPCALL' (PCBL0168)", args, &outcome, call.joins, session, policy)
}

/// What the client gets. TPESVCERR and TPESVCFAIL of a branch make the transaction only roll back (PCBL0168).
fn finish(what: &str, args: &mut dyn Arguments, outcome: &Outcome, joins: bool, session: &mut Session, policy: &Policy) -> Result<(), String> {
    if joins && !matches!(outcome, Outcome::Returned { fail: false, .. }) {
        session.can_only_roll_back();
    }
    let Outcome::Returned { fail, code, data } = outcome else { return status(args, TPESVCERR) };
    if long_at(args, policy, 0, TPNOCHANGE_FLAG)? == 1 {
        let head = args.bytes(3)?;
        let (kind, sub) = (name_in(&head[REC_TYPE]), name_in(&head[SUB_TYPE]));
        let matches = match &data.kind {
            None => kind.is_empty(),
            Some(Type::Octet) => kind == b"X_OCTET",
            Some(Type::Common(s)) => kind == b"X_COMMON" && sub == s.as_bytes(),
        };
        if !matches && (data.kind.is_none() || *fail) {
            let place = format!("{what} with TPNOCHANGE, where the answer {} than OTPTYPE-REC", if *fail { "with TPFAIL has another type" } else { "without data has another type" });
            return stop(refusal(registry().decide("UTP029", policy), place));
        }
        if !matches {
            if joins {
                session.can_only_roll_back();
            }
            return status(args, TPEOTYPE);
        }
    }
    put(args, policy, 3, data)?;
    let last = args.count() - 1;
    set_long_at(args, last, APPL_RETURN_CODE, *code)?;
    status(args, if *fail { TPESVCFAIL } else { TPOK })
}

/// Puts a record into the area after TPTYPE-REC `i`, as far as its LEN has room, and its type and length into TPTYPE-REC.
/// Without data the area stays as it is.
fn put(args: &mut dyn Arguments, policy: &Policy, i: usize, data: &Data) -> Result<(), String> {
    let room = long_at(args, policy, i, LEN)?.max(0) as usize;
    let stored = data.bytes.len().min(room);
    let has = args.bytes(i + 1)?.len();
    if has < stored {
        return stop(too_short(args, policy, i + 1, has, stored, "the record which it gets (LEN of TPTYPE-REC, PCBL0165)"));
    }
    if stored > 0 {
        args.set_bytes(i + 1, 0, &data.bytes[..stored])?;
    }
    let (kind, sub) = match &data.kind {
        None => ("", ""),
        Some(Type::Octet) => ("X_OCTET", ""),
        Some(Type::Common(s)) => ("X_COMMON", s.as_str()),
    };
    args.set_bytes(i, REC_TYPE.start, format!("{kind:<8}{sub:<16}").as_bytes())?;
    set_long_at(args, i, LEN, stored as i32)?;
    // TPTRUNCATE.
    set_long_at(args, i, TPTYPE_STATUS, i32::from(stored < data.bytes.len()))
}

/// The refusal of TPSVCSTART and TPRETURN in a service program which CBLDCRPC called.
fn of_rpc(what: &str, policy: &Policy) -> String {
    refusal(registry().decide("UTP027", policy), format!("{what} in a service program which CBLDCRPC called"))
}

/// TPSVCSTART (PCBL0176): TPSVCDEF-REC, TPTYPE-REC, DATA-REC, TPSTATUS-REC.
fn start(what: &str, args: &mut dyn Arguments, session: &mut Session, policy: &Policy) -> Result<(), String> {
    for (i, area) in [(0, TPSVCDEF), (1, TPTYPE), (3, TPSTATUS)] {
        needs(args, policy, i, area)?;
    }
    let serving = session.serving;
    let s = match &mut session.xatmi {
        Some(s) if !s.started => s,
        None if serving => return stop(of_rpc(what, policy)),
        // Again, or not in a service program (table 4-2, PCBL0163).
        _ => return status(args, TPEPROTO),
    };
    if long_at(args, policy, 1, LEN)? <= 0 {
        return status(args, TPEINVAL);
    }
    s.started = true;
    put(args, policy, 1, &s.request.data)?;
    set_long_at(args, 0, TPTRAN_FLAG, i32::from(!s.request.joins))?;
    // TPREPLY and TPREQRSP: TPCALL waits for the answer.
    set_long_at(args, 0, TPREPLY_FLAG, 0)?;
    set_long_at(args, 0, TPSERVICETYPE_FLAG, 0)?;
    args.set_bytes(0, SERVICE_NAME.start, format!("{:<15}", s.request.service).as_bytes())?;
    status(args, TPOK)
}

/// TPRETURN (PCBL0174): TPSVCRET-REC, TPTYPE-REC, DATA-REC. The copy file TPRETURN has the CALL, and EXIT PROGRAM after it.
fn give_back(what: &str, args: &mut dyn Arguments, session: &mut Session, around: &Around) -> Result<(), String> {
    let policy = around.policy;
    let Some(s) = &session.xatmi else {
        // "サービスルーチンの外で（例えば，サービスでないルーチンから）使った場合，何の効果もありません".
        return if session.serving { stop(of_rpc(what, policy)) } else { Ok(()) };
    };
    if around.in_subprogram {
        return stop(refusal(registry().decide("UTP028", policy), format!("{what} in a program which the service program called, where it is not to be called")));
    }
    needs(args, policy, 0, TPSVCRET)?;
    needs(args, policy, 1, TPTYPE)?;
    let outcome = if s.started {
        let (value, code) = (long_at(args, policy, 0, 0)?, long_at(args, policy, 0, 4)?);
        match sent(args, policy, 1, &around.opentp1.xatmi)? {
            // Another value than TPSUCCESS is TPFAIL.
            Sent::Data(data) => Outcome::Returned { fail: value != 0, code, data },
            Sent::Empty => return stop(empty_octet(what, policy)),
            Sent::NoRecord(sub) => return stop(no_record(what, &sub)),
            // An error in the arguments gives the client TPESVCERR.
            Sent::Wrong | Sent::NoType => Outcome::Error,
        }
    } else {
        Outcome::Error
    };
    if let Some(s) = &mut session.xatmi {
        s.returned = Some(outcome);
    }
    Ok(())
}

/// The services of XATMI and those of CBLDCRPC are in different groups: `server_type` is one for a user server
/// (DEFI0138 of 3000-3-D52-D0).
pub(super) fn shares_group<'a>(o: &'a OpenTp1) -> Option<(usize, &'a str)> {
    o.xatmi.services.iter().enumerate().find(|(_, s)| o.services.iter().any(|r| r.group == s.group)).map(|(i, s)| (i, s.group.as_str()))
}
