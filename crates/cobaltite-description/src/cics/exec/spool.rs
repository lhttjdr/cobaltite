//! Reports for the system spooler, which SPOOLOPEN OUTPUT opens, SPOOLWRITE writes and SPOOLCLOSE
//! closes: "SPOOLOPEN OUTPUT" (dfhp4_spoolopenoutput), "SPOOLWRITE" (dfhp4_spoolwrite) and
//! "SPOOLCLOSE" (dfhp4_spoolclose) of the API reference. What is kept goes to the standard output.

use cobaltite_runtime::cics::{CicsCommand, Command, Value};

use super::{decide, has, option, quoted, raised, unsettled, wrong, Done, Executes, Store};
use crate::executing::Problem;

/// "RECORDLENGTH ... The default is 32 760."
const LONGEST: i128 = 32760;

#[derive(Default)]
pub struct Spool {
    open: Vec<Report>,
    /// How many were opened.
    opened: u32,
}

struct Report {
    token: String,
    /// NODE, USERID and CLASS.
    to: (String, String, String),
    longest: i128,
    records: Vec<Vec<u8>>,
}

pub trait Spools: Executes {
    fn spools(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        match c.command {
            CicsCommand::SpoolOpen => self.opens_report(c),
            CicsCommand::SpoolWrite => {
                let i = self.report(c)?;
                let record = self.bytes_of(c, "FROM")?;
                let longest = self.state().spool.open[i].longest;
                let length = self.count(c, "FLENGTH")?.unwrap_or(record.len() as i128);
                // "FLENGTH not in 1 to the RECORDLENGTH": RESP2 is the difference, or zero if it
                // is negative or more than 32 760.
                if !(1..=longest).contains(&length) {
                    let resp2 = if (0..=LONGEST).contains(&length) { (length - longest) as i32 } else { 0 };
                    return raised("LENGERR", resp2);
                }
                let mut record = record;
                record.resize(length as usize, b' ');
                self.state_mut().spool.open[i].records.push(record);
                Ok(())
            }
            _ => {
                let i = self.report(c)?;
                let report = self.state_mut().spool.open.remove(i);
                // "When an INPUT report is explicitly closed ... the default disposition is
                // DELETE. In all other cases, the default disposition is KEEP."
                let lines = if has(c, "DELETE") {
                    Vec::new()
                } else {
                    let (node, userid, class) = &report.to;
                    let to = format!("to NODE({}) USERID({}) CLASS({})", quoted(node.as_bytes()), quoted(userid.as_bytes()), quoted(class.as_bytes()));
                    std::iter::once(to).chain(report.records.iter().map(|r| quoted(r))).collect()
                };
                Ok(self.tells(c, &lines)?)
            }
        }
    }

    fn opens_report(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        if has(c, "OUTDESCR") {
            return wrong(format!("not supported: OUTDESCR, the parameters of OUTPUT of JCL: {}", c.text));
        }
        let Some(userid) = self.name_in(c, "USERID")? else { return raised("INVREQ", 16) };
        let Some(node) = self.name_in(c, "NODE")? else { return raised("INVREQ", 20) };
        // "If it is omitted, class A is assumed."
        let class = self.name_in(c, "CLASS")?.unwrap_or_else(|| "A".into());
        if !class.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()) {
            return unsettled(decide("UCI022"), format!("not supported: CLASS('{class}'), as the API reference does not say which classes are valid: {}", c.text));
        }
        let longest = self.count(c, "RECORDLENGTH")?.unwrap_or(LONGEST);
        if !(0..=LONGEST).contains(&longest) {
            return raised("LENGERR", i32::try_from(longest).unwrap_or(0));
        }
        if let Some(r) = self.state().spool.open.first() {
            return unsettled(decide("UCI023"), format!(
                "not supported: a second report while {} is open, as the API reference does not say whether that is SPOLBUSY: {}",
                quoted(r.token.as_bytes()),
                c.text
            ));
        }
        // "the 8-character CICS-allocated token": what it holds is not said.
        let spool = &mut self.state_mut().spool;
        spool.opened += 1;
        let token = format!("SPOOL{:03}", spool.opened % 1000);
        spool.open.push(Report { token: token.clone(), to: (node, userid, class), longest, records: Vec::new() });
        let Some(Value::Target(p)) = option(c, "TOKEN") else { unreachable!("TOKEN is there") };
        self.puts_text_at("TOKEN", p, token.as_bytes(), 8)?;
        Ok(())
    }

    /// The open report which TOKEN names: "NOTOPEN ... RESP2 8: report not opened".
    fn report(&self, c: &Command<Self::Parts>) -> Done<usize> {
        let token = self.name_in(c, "TOKEN")?.unwrap_or_default();
        match self.state().spool.open.iter().position(|r| r.token == token.trim_end()) {
            Some(i) => Ok(i),
            None => raised("NOTOPEN", 8),
        }
    }

    /// A report which is open when the task ends, or at SYNCPOINT or RETURN: "If you do not issue
    /// SPOOLCLOSE before the end of the transaction, CICS performs an implicit SPOOLCLOSE DELETE"
    /// (SPOOLOPEN OUTPUT), but "if the report is closed implicitly by a SYNCPOINT or RETURN
    /// command ... the default disposition is KEEP" (SPOOLCLOSE).
    fn no_open_report(&self, at: &str) -> Result<(), Problem> {
        match self.state().spool.open.first() {
            Some(r) => wrong(format!(
                "not supported: {at} while the spool report {} is open, as SPOOLOPEN OUTPUT of the API reference says that CICS deletes it then, and SPOOLCLOSE that it keeps it",
                quoted(r.token.as_bytes())
            )),
            None => Ok(()),
        }
    }
}

impl<E: Executes + ?Sized> Spools for E {}
