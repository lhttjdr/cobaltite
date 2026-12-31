//! What every command does: the EIB, RESP and RESP2, the conditions which the
//! description of the input has, and the commands which do not change where
//! control goes.

use cobaltite_runtime::cics::{CicsCommand, Command, Value, CONDITIONS};
use cobaltite_runtime::Decimal;

use super::{decide, has, option, raised, unsettled, wrong, Containers, Docs, Done, Executes, Maps, Spools, Storage, Store, Tasks, Terminal, Times, Webs, LONGEST};
use crate::executing::Problem;
use crate::{fits, words, Forced};

/// What EIBRCODE has, after "EIBRCODE" in the API reference: for the first byte
/// of EIBFN, which byte of it has which value.
const RETURN_CODES: &[(u8, &str, usize, u8)] = &[
    (0x02, "INVREQ", 0, 0xe0),
    (0x04, "EOF", 0, 0x04), (0x04, "EODS", 0, 0x10), (0x04, "EOC", 1, 0x20), (0x04, "SIGNAL", 0, 0xe5), (0x04, "INVREQ", 0, 0xe0),
    (0x04, "LENGERR", 0, 0xe1), (0x04, "TERMERR", 0, 0xf1), (0x04, "TERMIDERR", 0, 0xe6), (0x04, "SYSIDERR", 0, 0xd0),
    (0x04, "ENDINPT", 0, 0xc2), (0x04, "SESSIONERR", 0, 0xd2), (0x04, "SYSBUSY", 0, 0xd3), (0x04, "SESSBUSY", 0, 0xd4),
    (0x04, "NOTALLOC", 0, 0xd5), (0x04, "WRBRK", 0, 0xe3), (0x04, "RDATT", 0, 0xe4), (0x04, "NOPASSBKRD", 0, 0xe7),
    (0x04, "NOPASSBKWR", 0, 0xe8), (0x04, "IGREQCD", 0, 0xea), (0x04, "CBIDERR", 0, 0xeb), (0x04, "PARTNERIDERR", 0, 0xec),
    (0x04, "NETNAMEIDERR", 0, 0xed), (0x04, "INBFMH", 1, 0x40), (0x04, "NOSTART", 3, 0xf6), (0x04, "NONVAL", 3, 0xf7),
    (0x06, "FILENOTFOUND", 0, 0x01), (0x06, "ILLOGIC", 0, 0x02), (0x06, "LOCKED", 0, 0x03), (0x06, "RECORDBUSY", 0, 0x05),
    (0x06, "INVREQ", 0, 0x08), (0x06, "NOTOPEN", 0, 0x0c), (0x06, "DISABLED", 0, 0x0d), (0x06, "ENDFILE", 0, 0x0f),
    (0x06, "IOERR", 0, 0x80), (0x06, "NOTFND", 0, 0x81), (0x06, "DUPREC", 0, 0x82), (0x06, "NOSPACE", 0, 0x83),
    (0x06, "DUPKEY", 0, 0x84), (0x06, "SUPPRESSED", 0, 0x85), (0x06, "LOADING", 0, 0x86), (0x06, "SYSIDERR", 0, 0xd0),
    (0x06, "ISCINVREQ", 0, 0xd1), (0x06, "NOTAUTH", 0, 0xd6), (0x06, "LENGERR", 0, 0xe1),
    (0x08, "QZERO", 0, 0x01), (0x08, "QIDERR", 0, 0x02), (0x08, "IOERR", 0, 0x04), (0x08, "NOTOPEN", 0, 0x08),
    (0x08, "NOSPACE", 0, 0x10), (0x08, "QBUSY", 0, 0xc0), (0x08, "SYSIDERR", 0, 0xd0), (0x08, "ISCINVREQ", 0, 0xd1),
    (0x08, "NOTAUTH", 0, 0xd6), (0x08, "DISABLED", 0, 0xd7), (0x08, "INVREQ", 0, 0xe0), (0x08, "LENGERR", 0, 0xe1),
    (0x0a, "ITEMERR", 0, 0x01), (0x0a, "QIDERR", 0, 0x02), (0x0a, "IOERR", 0, 0x04), (0x0a, "NOSPACE", 0, 0x08),
    (0x0a, "INVREQ", 0, 0x20), (0x0a, "SYSIDERR", 0, 0xd0), (0x0a, "ISCINVREQ", 0, 0xd1), (0x0a, "NOTAUTH", 0, 0xd6),
    (0x0a, "LENGERR", 0, 0xe1),
    (0x0c, "INVREQ", 0, 0xe0), (0x0c, "LENGERR", 0, 0xe1), (0x0c, "NOSTG", 0, 0xe2),
    (0x0e, "PGMIDERR", 0, 0x01), (0x0e, "NOTAUTH", 0, 0xd6), (0x0e, "RESUNAVAIL", 0, 0xd9), (0x0e, "CHANNELERR", 0, 0xda),
    (0x0e, "INVREQ", 0, 0xe0), (0x0e, "LENGERR", 0, 0xe1), (0x0e, "TERMERR", 0, 0xf1),
    (0x10, "ENDDATA", 0, 0x01), (0x10, "IOERR", 0, 0x04), (0x10, "TRANSIDERR", 0, 0x11), (0x10, "TERMIDERR", 0, 0x12),
    (0x10, "EXPIRED", 0, 0x20), (0x10, "NOTFND", 0, 0x81), (0x10, "SYSIDERR", 0, 0xd0), (0x10, "ISCINVREQ", 0, 0xd1),
    (0x10, "NOTAUTH", 0, 0xd6), (0x10, "USERIDERR", 0, 0xd8), (0x10, "RESUNAVAIL", 0, 0xd9), (0x10, "CHANNELERR", 0, 0xda),
    (0x10, "LENGERR", 0, 0xe1), (0x10, "ENVDEFERR", 0, 0xe9), (0x10, "INVREQ", 0, 0xff),
    (0x12, "ENQBUSY", 0, 0x32), (0x12, "INVREQ", 0, 0xe0), (0x12, "LENGERR", 0, 0xe1),
    (0x16, "ROLLEDBACK", 0, 0x01),
    (0x18, "INVREQ", 0, 0x01), (0x18, "RETPAGE", 0, 0x02), (0x18, "MAPFAIL", 0, 0x04), (0x18, "INVMPSZ", 0, 0x08),
    (0x18, "INVERRTERM", 0, 0x20), (0x18, "RTESOME", 0, 0x40), (0x18, "RTEFAIL", 0, 0x80), (0x18, "LENGERR", 0, 0xe1),
    (0x18, "WRBRK", 0, 0xe3), (0x18, "RDATT", 0, 0xe4), (0x18, "INVLDC", 1, 0x10), (0x18, "TSIOERR", 1, 0x80),
    (0x18, "PARTNFAIL", 1, 0x02), (0x18, "INVPARTN", 1, 0x04), (0x18, "INVPARTNSET", 1, 0x08), (0x18, "UNEXPIN", 1, 0x20),
    (0x18, "IGREQCD", 1, 0x40),
    (0x18, "OVERFLOW", 2, 0x01), (0x18, "EODS", 2, 0x04), (0x18, "EOC", 2, 0x08), (0x18, "IGREQID", 2, 0x10),
    (0x4a, "INVREQ", 3, 0x01),
];

/// The abend codes of conditions: "AEIA" in "CICS Transaction Server for z/OS,
/// Messages and Codes"; ENDINPT and NOTALLOC from the table of AEIx, AEXx and AEYx in CICS/MVS 2.1.2
/// Messages and Codes (SC33-0514-2, 1991) p. 232, where the pages of CICS TS here are silent.
const CODES: &[(&str, &str)] = &[
    ("ERROR", "AEIA"), ("EOF", "AEID"), ("EODS", "AEIE"), ("INBFMH", "AEIG"), ("NONVAL", "AEII"), ("NOSTART", "AEIJ"),
    ("TERMIDERR", "AEIK"), ("FILENOTFOUND", "AEIL"), ("NOTFND", "AEIM"), ("DUPREC", "AEIN"), ("DUPKEY", "AEIO"), ("INVREQ", "AEIP"),
    ("IOERR", "AEIQ"), ("NOSPACE", "AEIR"), ("NOTOPEN", "AEIS"), ("ENDFILE", "AEIT"), ("ILLOGIC", "AEIU"), ("LENGERR", "AEIV"),
    ("QZERO", "AEIW"), ("ITEMERR", "AEIZ"), ("PGMIDERR", "AEI0"), ("TRANSIDERR", "AEI1"), ("ENDDATA", "AEI2"), ("INVTSREQ", "AEI3"),
    ("TSIOERR", "AEI8"), ("MAPFAIL", "AEI9"), ("RESIDERR", "AEXC"), ("UOWLNOTFOUND", "AEXG"), ("TERMERR", "AEXI"),
    ("ROLLEDBACK", "AEXJ"), ("END", "AEXK"), ("DISABLED", "AEXL"), ("VOLIDERR", "AEXV"), ("TASKIDERR", "AEXW"),
    ("DSNNOTFOUND", "AEX1"), ("LOADING", "AEX2"), ("MODELIDERR", "AEX3"), ("UOWNOTFOUND", "AEX4"), ("PARTNERIDERR", "AEX5"),
    ("PROFILEIDERR", "AEX6"), ("NETNAMEIDERR", "AEX7"), ("LOCKED", "AEX8"), ("RECORDBUSY", "AEX9"), ("INVERRTERM", "AEYA"),
    ("INVMPSZ", "AEYB"), ("IGREQID", "AEYC"), ("INVLDC", "AEYE"), ("JIDERR", "AEYG"), ("QIDERR", "AEYH"), ("DSSTAT", "AEYJ"),
    ("SELNERR", "AEYK"), ("FUNCERR", "AEYL"), ("UNEXPIN", "AEYM"), ("NOPASSBKRD", "AEYN"), ("NOPASSBKWR", "AEYO"),
    ("SEGIDERR", "AEYP"), ("SYSIDERR", "AEYQ"), ("ISCINVREQ", "AEYR"), ("ENVDEFERR", "AEYT"), ("IGREQCD", "AEYU"),
    ("SESSIONERR", "AEYV"), ("USERIDERR", "AEYX"), ("CBIDERR", "AEYZ"), ("INVEXITREQ", "AEY0"), ("INVPARTNSET", "AEY1"),
    ("INVPARTN", "AEY2"), ("PARTNFAIL", "AEY3"), ("NOTAUTH", "AEY7"), ("CHANGED", "AEZE"), ("RESUNAVAIL", "AEZU"),
    ("CHANNELERR", "AEZV"), ("ENDINPT", "AEIH"), ("NOTALLOC", "AEYY"),
];

/// The default action for these is to go on. Of the API reference of CICS TS 5.3 (SC34-7402-00):
/// "ignore the condition" for OVERFLOW (SEND MAP), SIGNAL, SESSBUSY and SYSBUSY (ALLOCATE), and
/// "return control to the application program at the point immediately following the ROUTE
/// command" for RTEFAIL and RTESOME (ROUTE); CICS/MVS 2.1.2 (SC33-0512-1, 1991) pp. 218 and 262
/// say the same of OVERFLOW, SIGNAL, RTEFAIL and RTESOME.
pub const IGNORED: [&str; 11] = ["EOC", "RDATT", "WRBRK", "RETPAGE", "EXPIRED", "OVERFLOW", "SIGNAL", "SESSBUSY", "SYSBUSY", "RTEFAIL", "RTESOME"];

/// What CICS does by default for a condition which nothing handles: `None` to go on, or else
/// the code of the abend.
pub fn by_default(text: &str, condition: &str) -> Result<Option<&'static str>, Problem> {
    if IGNORED.contains(&condition) {
        return Ok(None);
    }
    if matches!(condition, "ENQBUSY" | "QBUSY") {
        return wrong(format!("the task waits for ever after {text}: {condition}"));
    }
    match CODES.iter().find(|x| x.0 == condition) {
        Some((_, code)) => Ok(Some(code)),
        None => unsettled(decide("UCI010"), format!("not supported: {condition} after {text}, as it is not known what CICS does")),
    }
}

/// What every command does.
pub trait Commands: Executes {
    /// What every command sets, with what it is for in EIBRSRCE.
    fn begins(&mut self, c: &Command<Self::Parts>) -> Result<(), Problem> {
        let mut function = c.function;
        // ASKTIME ABSTIME is another one.
        if c.command == CicsCommand::AskTime && has(c, "ABSTIME") {
            function = [0x4a, 0x02];
        }
        self.eib_field("EIBFN").copy_from_slice(&function);
        // "Interval control: Transaction name", also with QUEUE (EIBRSRCE, SC34-7402-00, p. 904).
        let names = if c.command == CicsCommand::Start { &["TRANSID"][..] } else { &["FILE", "QUEUE", "MAP", "PROGRAM", "TRANSID"] };
        let resource = names.iter().find_map(|n| option(c, n).map(|value| (*n, value)));
        if let Some((name, Value::Name(..))) = resource.filter(|_| !matches!(c.command, CicsCommand::Retrieve)) {
            let (_, mut name) = self.name_with_bytes_in(c, name)?.unwrap_or_default();
            // "Identifiers greater than eight characters in length are truncated" (note 3 there): only a queue of
            // temporary storage can have such a name, and it keeps it.
            if matches!(c.command, CicsCommand::ReadTs | CicsCommand::WriteTs | CicsCommand::DeleteTs) {
                name.truncate(8);
            }
            self.eib_text("EIBRSRCE", &name)?;
            if has(c, "FILE") {
                self.eib_text("EIBDS", &name)?;
            }
        }
        Ok(())
    }

    /// Tells how a command ended.
    fn ends(&mut self, c: &Command<Self::Parts>, condition: &str, resp2: i32) -> Result<(), Problem> {
        let number = CONDITIONS.iter().find(|x| x.0 == condition).expect("it is one of them").1;
        let mut code = [0; 6];
        if number != 0 {
            let found = RETURN_CODES.iter().find(|r| r.0 == c.function[0] && r.1 == condition);
            let (at, value) = found.map_or((3, number as u8), |r| (r.2, r.3));
            code[at] = value;
        }
        // "When SYSIDERR occurs, further information is provided in bytes 1 and 2 of EIBRCODE":
        // X'0C00', "name not that of TCTSE", for a name which no system has (EIB fields, EIBRCODE,
        // note 1 and figure 5 of the API reference of 5.3, SC34-7402-00). LINK has no row for
        // SYSIDERR there, so its byte 3 is EIBRESP, as for every condition without one ("byte 3 of
        // EIBRCODE has the same value as EIBRESP", the note of EIBRCODE). For a SYSIDERR which the
        // description gives for another cause, figure 5 has other values, which it does not tell.
        // X'0800', "no session available, all sessions are out of service, or released, or being
        // quiesced", under X'08..', "sysid is not available", for a link which is out of service.
        if condition == "SYSIDERR" && found_row(c.function[0], condition) {
            if let Some(bytes) = self.unavailable_system(c)? {
                code[1..3].copy_from_slice(&bytes);
            } else if self.program_uses("EIBRCODE") {
                return wrong(format!(
                    "not supported: SYSIDERR of the description of the input in a program which uses EIBRCODE, as its bytes 1 and 2 tell the cause (figure 5 of EIBRCODE in the API reference), which the description does not give: {}",
                    c.text
                ));
            }
        }
        // Note 2, "further information is provided in bytes 1 and 2", of which figure 6 (p. 899) has no X'0000', and note 6, the codes of
        // VSAM in bytes 1 to 4 (figure 10, p. 901), of which no page of CICS has the values for an address without a record.
        let cause = match condition {
            "SESSIONERR" if found_row(c.function[0], condition) => {
                "SESSIONERR of the description of the input in a program which uses EIBRCODE, as its bytes 1 and 2 tell the cause (figure 6 of EIBRCODE in the API reference), which the description does not give"
            }
            "ILLOGIC" if found_row(c.function[0], condition) => {
                "ILLOGIC in a program which uses EIBRCODE, as its bytes 1 to 4 have the codes of VSAM (figure 10 of EIBRCODE in the API reference), which are not known here"
            }
            _ => "",
        };
        if !cause.is_empty() && self.program_uses("EIBRCODE") {
            return wrong(format!("not supported: {cause}: {}", c.text));
        }
        self.eib_field("EIBRCODE").copy_from_slice(&code);
        for (field, place, n) in [("EIBRESP", &c.resp, number), ("EIBRESP2", &c.resp2, resp2)] {
            self.eib_number(field, n as i128);
            if let Some(p) = place {
                self.set_number(p, Decimal::new(n as i128, 0))?;
            }
        }
        Ok(())
    }

    /// A condition which the description has for this command, or SYSIDERR for a system which
    /// is neither the local one nor described.
    fn forced(&mut self, c: &Command<Self::Parts>) -> Result<Option<(&'static str, i32)>, Problem> {
        if let Some(forced) = self.forced_condition(c)? {
            return Ok(Some(forced));
        }
        self.on_this_system(c)
    }

    /// SYSID which names the local system, which ASSIGN SYSID gives: "in which case the resource
    /// to be accessed is assumed to be on the local system" (ASSIGN, dfhp4_assign), "the resource
    /// definitions on the local system are not referenced, unless the SYSID option names the local
    /// system" (function shipping, dfht124), "If you specify a local system name in the SYSID
    /// option ..., CICS ignores the name" (LINK, dfhp4_link).
    ///
    /// A name which is "neither the local system nor a remote system that is defined by a
    /// CONNECTION or IPCONN definition" is SYSIDERR (dfhp4_read, dfhp4_write), with RESP2 130 for
    /// the commands for files, 4 for READQ TS and WRITEQ TS, 18 for LINK, "The SYSID specified
    /// cannot be found in the intersystem table" (dfhp4_link), and none for the others.
    ///
    /// A system which `cics.systems` describes gets the commands for its files and queues shipped
    /// to it, with "any of the exception conditions for the command that can occur if the resource
    /// is local" (Intercommunication Guide 5.3, SC34-7415-00, "Function shipping exception
    /// conditions", p. 253); START is only written. If "The link to the remote system is out of
    /// service" (the same page), it is SYSIDERR: RESP2 130 for files, where "SYSIDERR also occurs
    /// when the link to the remote system is closed" (dfhp4_read, dfhp4_write, dfhp4_delete), 4 for
    /// READQ TS and WRITEQ TS, of which "The link to the remote system is closed" is one case
    /// (dfhp4_readqts, dfhp4_writeqts), 28 for LINK, "The remote system specified by SYSID is not
    /// in service" (dfhp4_link), and none for the others (dfhp4_deleteqts, dfhp4_writeqtd,
    /// dfhp4_start, dfhp4_cancel).
    fn on_this_system(&self, c: &Command<Self::Parts>) -> Result<Option<(&'static str, i32)>, Problem> {
        use CicsCommand::*;
        let Some(sysid) = self.name_in(c, "SYSID")? else { return Ok(None) };
        let cics = self.description().and_then(|d| d.cics.as_ref());
        let Some(crate::Value::Text(local)) = cics.and_then(|c| c.assigns.get("SYSID")) else {
            return wrong(format!("the description of the input needs the name of the local system, as a text, as SYSID in `cics.assign`: {}", c.text));
        };
        if local.trim_end() == sysid {
            return Ok(None);
        }
        needs_lengths(c)?;
        let system = cics.and_then(|x| x.systems.iter().find(|s| s.name == sysid));
        let resp2 = match (c.command, system) {
            (_, Some(s)) if !s.out_of_service => {
                return match c.command {
                    Link => wrong(format!(
                        "not supported: LINK with SYSID('{sysid}'), a remote system which `cics.systems` describes, which would run the program there as the server of a distributed program link: {}",
                        c.text
                    )),
                    Cancel => wrong(format!(
                        "not supported: CANCEL with SYSID('{sysid}'), a remote system which `cics.systems` describes, as the description does not tell which START requests that system has: {}",
                        c.text
                    )),
                    Read | ReadNext | ReadPrevious | Write | Rewrite | Delete | Unlock | StartBrowse | ResetBrowse | EndBrowse | ReadTs | WriteTs
                    | DeleteTs | ReadTd | WriteTd | DeleteTd | Start => Ok(None),
                    _ => wrong(format!("not supported: SYSID of EXEC CICS {}, which is not shipped: {}", c.command.name(), c.text)),
                };
            }
            // "Provided that the remote system is directly connected to this CICS system, and that
            // you specify the NOCHECK option on the START command, you can arrange for the request
            // to be queued locally", by LOCALQ(YES) or the exits XISLCLQ and XISQLCL
            // (Intercommunication Guide 5.3, "Local queuing of START commands", p. 59).
            (Start, Some(_)) if has(c, "NOCHECK") => {
                return wrong(format!(
                    "not supported: START NOCHECK to SYSID('{sysid}'), whose link is out of service, as the description does not tell whether the request is queued locally (LOCALQ, XISLCLQ, XISQLCL) or ends with SYSIDERR: {}",
                    c.text
                ));
            }
            (Read | ReadNext | ReadPrevious | Write | Rewrite | Delete | Unlock | StartBrowse | ResetBrowse | EndBrowse, _) => 130,
            (ReadTs | WriteTs, _) => 4,
            (Link, None) => 18,
            (Link, Some(_)) => 28,
            // The pages of DELETEQ TS, of the commands for transient data and of CANCEL give no
            // RESP2 for SYSIDERR; those of START, 1 and 2, are for routing and CHANNEL.
            (DeleteTs | ReadTd | WriteTd | DeleteTd | Start | Cancel, _) => 0,
            _ => return wrong(format!("not supported: SYSID of EXEC CICS {}, for which no page gives SYSIDERR: {}", c.command.name(), c.text)),
        };
        Ok(Some(("SYSIDERR", resp2)))
    }

    /// Bytes 1 and 2 of EIBRCODE, if SYSID names a system which is neither the local one nor
    /// described, X'0C00', or one whose link is out of service, X'0800' (figure 5 of EIBRCODE).
    fn unavailable_system(&self, c: &Command<Self::Parts>) -> Result<Option<[u8; 2]>, Problem> {
        let Some(sysid) = self.name_in(c, "SYSID")? else { return Ok(None) };
        let cics = self.description().and_then(|d| d.cics.as_ref());
        let Some(crate::Value::Text(local)) = cics.and_then(|c| c.assigns.get("SYSID")) else { return Ok(None) };
        if local.trim_end() == sysid {
            return Ok(None);
        }
        Ok(match cics.and_then(|x| x.systems.iter().find(|s| s.name == sysid)) {
            None => Some([0x0c, 0x00]),
            Some(s) if s.out_of_service => Some([0x08, 0x00]),
            Some(_) => None,
        })
    }

    /// Whether SYSID names a remote system which `cics.systems` describes, to which the command is
    /// shipped.
    fn is_shipped(&self, c: &Command<Self::Parts>) -> Result<bool, Problem> {
        let Some(sysid) = self.name_in(c, "SYSID")? else { return Ok(false) };
        let cics = self.description().and_then(|d| d.cics.as_ref());
        Ok(cics.is_some_and(|x| x.systems.iter().any(|s| s.name == sysid)))
    }

    fn forced_condition(&mut self, c: &Command<Self::Parts>) -> Result<Option<(&'static str, i32)>, Problem> {
        let uses_resp2 = c.resp2.is_some() || self.program_uses("EIBRESP2");
        let Some((d, taken)) = self.taken() else { return Ok(None) };
        let Some(cics) = &d.cics else { return Ok(None) };
        let command = words(&c.text);
        let is_it = |(i, f): &(usize, &Forced)| (f.repeats || taken.forced[*i] == 0) && fits(&f.command, &command);
        let Some((i, f)) = cics.conditions.iter().enumerate().find(is_it) else { return Ok(None) };
        if f.resp2.is_none() && uses_resp2 {
            return wrong(format!("the program uses RESP2, so the condition in line {} of the description of the input needs `resp2`", f.line));
        }
        taken.forced[i] += 1;
        Ok(Some((f.condition, f.resp2.unwrap_or(0))))
    }

    /// COMMAREA, with its length.
    fn commarea_in(&self, c: &Command<Self::Parts>) -> Done<Option<(Self::At, usize)>> {
        let length = self.count(c, "LENGTH")?;
        if length.is_some_and(|n| !(0..=LONGEST).contains(&n)) {
            return raised("LENGERR", 11);
        }
        if !has(c, "COMMAREA") {
            return Ok(None);
        }
        let length = match length {
            Some(n) => n as usize,
            None => self.area_in(c, "COMMAREA")?.unwrap_or(0),
        };
        Ok(Some((self.part_of(c, "COMMAREA", length)?, length)))
    }

    /// What RETURN does before the program goes back to the one which started it by LINK, or
    /// the task ends.
    fn return_command(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let Some(level) = self.link_level() else { return wrong("RETURN in a program which CICS did not start") };
        if level > 0 && (has(c, "COMMAREA") || has(c, "IMMEDIATE") || has(c, "CHANNEL")) {
            return raised("INVREQ", 2);
        }
        self.no_open_report("RETURN")?;
        // What RETURN TRANSID passes to the next task is sent: LINK and XCTL pass theirs as CALL
        // does (`undefined::end_uses`).
        if let Some((at, length)) = self.commarea_in(c)? {
            self.sent_bytes(c, "COMMAREA", at, length)?;
        }
        let channel = self.channel_for(c, "CHANNEL", false)?;
        if !c.options.is_empty() {
            let lines = self.told_containers(channel);
            self.tells(c, &lines)?;
        }
        Ok(())
    }

    /// A command which does not change where control goes. The others are
    /// executed by what executes the program.
    fn common_command(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        use CicsCommand::*;
        match c.command {
            Read | ReadNext | ReadPrevious | Write | Rewrite | Delete | Unlock | StartBrowse | ResetBrowse | EndBrowse => {
                let shipped = self.ships(c)?;
                let done = self.file_command(c);
                self.ships_back(shipped);
                done
            }
            ReadTs | WriteTs | DeleteTs | ReadTd | WriteTd | DeleteTd => {
                let shipped = self.ships(c)?;
                let done = self.queue_command(c);
                self.ships_back(shipped);
                done
            }
            SyncPoint => self.sync_point(c),
            Send | SendText | SendMap | SendControl | SendPage => self.sends(c),
            PurgeMessage => self.purges_message(c),
            Receive | ReceiveMap => self.receives(c),
            Retrieve => self.retrieves(c),
            AskTime | FormatTime | Delay => self.time_command(c),
            Cancel => self.cancels(c),
            GetMain | FreeMain | Address => self.storage_command(c),
            Load | Release => self.loads(c),
            SpoolOpen | SpoolWrite | SpoolClose => self.spools(c),
            DocumentCreate | DocumentInsert | DocumentSet | DocumentRetrieve | DocumentDelete => self.documents(c),
            WebEndBrowseFormField | WebEndBrowseHttpHeader | WebEndBrowseQueryParm | WebExtract | WebParseUrl | WebReadFormField
            | WebReadHttpHeader | WebReadQueryParm | WebReadNextFormField | WebReadNextHttpHeader | WebReadNextQueryParm | WebReceive
            | WebRetrieve | WebSend | WebStartBrowseFormField | WebStartBrowseHttpHeader | WebStartBrowseQueryParm
            | WebWriteHttpHeader => self.web(c),
            PutContainer => self.put_container(c),
            GetContainer => self.get_container(c),
            DeleteContainer => self.delete_container(c),
            MoveContainer => self.move_container(c),
            Enq | Deq => {
                // Nobody else has it.
                if let Some(n) = self.count(c, "LENGTH")? {
                    if !(1..=255).contains(&n) {
                        return raised("LENGERR", 1);
                    }
                    self.bytes_of(c, "RESOURCE")?;
                }
                Ok(())
            }
            Link | Xctl | Return | Abend | HandleCondition | IgnoreCondition | HandleAid | HandleAbend | Push | Pop | Start | Assign => {
                unreachable!("what executes the program executes EXEC CICS {}", c.command.name())
            }
        }
    }
}

impl<E: Executes + ?Sized> Commands for E {}

/// Whether the table of EIBRCODE has a row for this condition of a command.
fn found_row(function: u8, condition: &str) -> bool {
    RETURN_CODES.iter().any(|r| r.0 == function && r.1 == condition)
}

/// What a command for a file needs with SYSID of another system, as CICS cannot find it in the
/// resource definition then (API reference of 5.3, SC34-7402-00):
/// - LENGTH of READ, READNEXT, READPREV, WRITE and REWRITE: "This option must be specified if
///   SYSID is specified" (dfhp4_read, dfhp4_readnext, dfhp4_readprev, dfhp4_write,
///   dfhp4_rewrite); that of WRITE can be left to FROM only in assembler language and PL/I;
/// - KEYLENGTH of READ, READNEXT, READPREV, DELETE, STARTBR and RESETBR "If you specify SYSID, and
///   omit both RBA and RRN" (dfhp4_read, dfhp4_readnext, dfhp4_readprev, dfhp4_delete,
///   dfhp4_startbr, dfhp4_resetbr), and of WRITE without RBA, XRBA and RRN (dfhp4_write).
///
/// Without them "an INVREQ with RESP2=23 might occur" (dfhp4_write), which is no rule, so such a
/// command is refused. XRBA counts as RBA does, as KEYLENGTH does not go with it.
fn needs_lengths<P: cobaltite_runtime::cics::Parts>(c: &Command<P>) -> Result<(), Problem> {
    use CicsCommand::*;
    let numbered = ["RBA", "XRBA", "RRN"].iter().any(|o| has(c, o));
    let (length, keylength) = match c.command {
        Read | ReadNext | ReadPrevious | Write => (true, !numbered),
        Rewrite => (true, false),
        StartBrowse | ResetBrowse => (false, !numbered),
        Delete => (false, !numbered && has(c, "RIDFLD")),
        _ => (false, false),
    };
    for (needed, option) in [(length, "LENGTH"), (keylength, "KEYLENGTH")] {
        if needed && !has(c, option) {
            return wrong(format!(
                "not supported: EXEC CICS {} with SYSID of another system and without {option}, which CICS cannot find in the resource definition then: {}",
                c.command.name(),
                c.text
            ));
        }
    }
    Ok(())
}
