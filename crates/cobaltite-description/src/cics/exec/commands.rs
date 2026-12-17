//! What every command does: the EIB, RESP and RESP2, the conditions which the
//! description of the input has, and the commands which do not change where
//! control goes.

use cobaltite_runtime::cics::{CicsCommand, Command, Value, CONDITIONS};
use cobaltite_runtime::Decimal;

use super::{has, option, raised, wrong, Containers, Docs, Done, Executes, Maps, Spools, Storage, Store, Tasks, Terminal, Times, Webs, LONGEST};
use crate::executing::Problem;
use crate::{fits, words, Forced};

/// What EIBRCODE has, after "EIBRCODE" in the API reference: for the first byte
/// of EIBFN, which byte of it has which value.
const RETURN_CODES: &[(u8, &str, usize, u8)] = &[
    (0x02, "INVREQ", 0, 0xe0),
    (0x04, "EOF", 0, 0x04), (0x04, "EODS", 0, 0x10), (0x04, "EOC", 0, 0xc2), (0x04, "SIGNAL", 0, 0xe5), (0x04, "INVREQ", 0, 0xe0),
    (0x04, "LENGERR", 0, 0xe1), (0x04, "TERMERR", 0, 0xf1), (0x04, "TERMIDERR", 0, 0xe6), (0x04, "SYSIDERR", 0, 0xd0),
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
    (0x18, "OVERFLOW", 2, 0x01), (0x18, "EODS", 2, 0x04), (0x18, "EOC", 2, 0x08), (0x18, "IGREQID", 2, 0x10),
    (0x4a, "INVREQ", 3, 0x01),
];

/// The abend codes of conditions: "AEIA" in "CICS Transaction Server for z/OS,
/// Messages and Codes".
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
    ("CHANNELERR", "AEZV"),
];

/// The default action for these is to go on.
pub const IGNORED: [&str; 5] = ["EOC", "RDATT", "WRBRK", "RETPAGE", "EXPIRED"];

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
        None => wrong(format!("not supported: {condition} after {text}, as it is not known what CICS does")),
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
        let resource = ["FILE", "QUEUE", "MAP", "PROGRAM", "TRANSID"].iter().find_map(|n| option(c, n));
        if let Some(Value::Name(..)) = resource.filter(|_| !matches!(c.command, CicsCommand::Retrieve)) {
            let name = ["FILE", "QUEUE", "MAP", "PROGRAM", "TRANSID"].iter().find(|n| has(c, n)).expect("it has one");
            let name = self.name_in(c, name)?.unwrap_or_default();
            self.eib_text("EIBRSRCE", name.as_bytes());
            if has(c, "FILE") {
                self.eib_text("EIBDS", name.as_bytes());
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
        self.eib_field("EIBRCODE").copy_from_slice(&code);
        for (field, place, n) in [("EIBRESP", &c.resp, number), ("EIBRESP2", &c.resp2, resp2)] {
            self.eib_number(field, n as i128);
            if let Some(p) = place {
                self.set_number(p, Decimal::new(n as i128, 0))?;
            }
        }
        Ok(())
    }

    /// A condition which the description has for this command.
    fn forced(&mut self, c: &Command<Self::Parts>) -> Result<Option<(&'static str, i32)>, Problem> {
        if let Some(forced) = self.forced_condition(c)? {
            return Ok(Some(forced));
        }
        self.on_this_system(c)?;
        Ok(None)
    }

    /// SYSID which names the local system, which ASSIGN SYSID gives: "in which case the resource
    /// to be accessed is assumed to be on the local system" (ASSIGN, dfhp4_assign), "the resource
    /// definitions on the local system are not referenced, unless the SYSID option names the local
    /// system" (function shipping, dfht124), "If you specify a local system name in the SYSID
    /// option ..., CICS ignores the name" (LINK, dfhp4_link).
    fn on_this_system(&self, c: &Command<Self::Parts>) -> Result<(), Problem> {
        let Some(sysid) = self.name_in(c, "SYSID")? else { return Ok(()) };
        let local = self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.assigns.get("SYSID"));
        match local {
            Some(crate::Value::Text(name)) if name.trim_end() == sysid.trim_end() => Ok(()),
            Some(crate::Value::Text(_)) => wrong(format!(
                "not supported: SYSID('{}'), which is not the local system, SYSID in `cics.assign`, as nothing describes another one: {}",
                sysid.trim_end(),
                c.text
            )),
            _ => wrong(format!("the description of the input needs the name of the local system, as a text, as SYSID in `cics.assign`: {}", c.text)),
        }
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
        self.commarea_in(c)?;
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
            Read | ReadNext | ReadPrevious | Write | Rewrite | Delete | Unlock | StartBrowse | ResetBrowse | EndBrowse => self.file_command(c),
            ReadTs | WriteTs | DeleteTs | ReadTd | WriteTd | DeleteTd => self.queue_command(c),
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
