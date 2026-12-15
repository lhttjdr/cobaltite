//! GETMAIN, FREEMAIN and ADDRESS: storage of the task, and where what CICS
//! has is.
//!
//! What GETMAIN gives stays until FREEMAIN or the end of the task, also
//! after the program which got it is gone.

use cobaltite_ir::{Address, Cics, CicsCommand, CicsValue, EIB};
use cobaltite_runtime::Decimal;

use super::{has, option, raised, wrong, Done};
use crate::Machine;

/// What a pointer is set to for what is not there, "the null value" of the API
/// reference.
const NOTHING: u64 = 0xff00_0000;

/// The most LENGTH can have.
const MOST: i128 = 65520;

impl Machine<'_> {
    pub(super) fn storage_command(&mut self, c: &Cics) -> Done<()> {
        match c.command {
            CicsCommand::GetMain => self.get_main(c),
            CicsCommand::FreeMain => self.free_main(c),
            _ => self.address_command(c),
        }
    }

    fn get_main(&mut self, c: &Cics) -> Done<()> {
        let Some(CicsValue::Target(to)) = option(c, "SET") else { unreachable!("GETMAIN needs SET") };
        let length = match (self.count(c, "FLENGTH")?, self.count(c, "LENGTH")?) {
            (Some(n), _) => n,
            (None, Some(n)) if n > MOST => {
                return wrong(format!("not supported: {} with LENGTH {n}, which is more than {MOST}", c.text));
            }
            (None, Some(n)) => n,
            (None, None) => unreachable!("GETMAIN needs FLENGTH or LENGTH"),
        };
        if length < 1 {
            // "sets ptr-ref to zero"
            self.put_address(to, 0)?;
            return raised("LENGERR", 1);
        }
        let fill = match option(c, "INITIMG") {
            Some(CicsValue::Area(_)) => {
                let range = self.area_in(c, "INITIMG")?.expect("it is an area");
                if range.len() != 1 {
                    return wrong(format!("INITIMG of {} needs one byte, not {}", c.text, range.len()));
                }
                Some(self.memory[range.start])
            }
            _ => None,
        };
        // CICS gives a multiple of 16 bytes.
        let size = (length as u128).next_multiple_of(16);
        let Some((block, address)) = self.new_storage(Decimal::new(size as i128, 0)) else {
            // Neither LENGERR nor NOSTG, as how much there is is not known.
            return wrong(format!("not supported: {}, as it is not known whether there is room for {length} bytes", c.text));
        };
        // Without INITIMG what is in it is not known: here it has zeros.
        if let Some(byte) = fill {
            self.memory[block.clone()].fill(byte);
        }
        self.cics.task_storage.insert(block.start);
        self.put_address(to, address)?;
        Ok(())
    }

    fn free_main(&mut self, c: &Cics) -> Done<()> {
        let address = match option(c, "DATA").or(option(c, "DATAPOINTER")) {
            Some(CicsValue::Area(a)) => self.address(&Address::Of(a.place.clone()))?,
            Some(CicsValue::Target(p)) => self.address(&Address::In(p.clone()))?,
            _ => unreachable!("FREEMAIN needs DATA or DATAPOINTER"),
        };
        if self.cics.freed.contains(&address) {
            return wrong(format!("not supported: {}, as what it gives back was given back before", c.text));
        }
        let is_storage = self.memory_at(address, "it").is_ok_and(|r| self.cics.task_storage.contains(&r.start));
        // It has to be its start, as GETMAIN gave it.
        if !is_storage || self.give_back(address).is_none() {
            return raised("INVREQ", 1);
        }
        self.cics.freed.insert(address);
        Ok(())
    }

    fn address_command(&mut self, c: &Cics) -> Done<()> {
        if let Some(CicsValue::Target(p)) = option(c, "COMMAREA") {
            let commarea = self.cics.levels.last().and_then(|l| l.commarea.clone()).filter(|r| !r.is_empty());
            let address = match commarea {
                Some(r) => self.address_at(r.start, "DFHCOMMAREA")?,
                None => NOTHING,
            };
            self.put_address(p, address)?;
        }
        if has(c, "EIB") {
            let Some(CicsValue::Target(p)) = option(c, "EIB") else { unreachable!("it is a pointer") };
            let address = self.address_at(self.eib()?, EIB)?;
            self.put_address(p, address)?;
        }
        Ok(())
    }
}
