//! GETMAIN, FREEMAIN and ADDRESS: storage of the task, and where what CICS
//! has is.
//!
//! What GETMAIN gives stays until FREEMAIN or the end of the task, also
//! after the program which got it is gone.

use cobaltite_runtime::cics::{CicsCommand, Command, Value};

use super::{has, option, raised, wrong, Done, Executes};

/// What a pointer is set to for what is not there, "the null value" of the API
/// reference.
const NOTHING: u64 = 0xff00_0000;

/// The most LENGTH can have.
const MOST: i128 = 65520;

/// The commands of storage.
pub trait Storage: Executes {
    fn storage_command(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        match c.command {
            CicsCommand::GetMain => self.get_main(c),
            CicsCommand::FreeMain => self.free_main(c),
            _ => self.address_command(c),
        }
    }

    fn get_main(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let Some(Value::Target(to)) = option(c, "SET") else { unreachable!("GETMAIN needs SET") };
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
            self.put_pointer(to, 0)?;
            return raised("LENGERR", 1);
        }
        let fill = match option(c, "INITIMG") {
            Some(Value::Area(_)) => {
                let size = self.area_in(c, "INITIMG")?.expect("it is an area");
                if size != 1 {
                    return wrong(format!("INITIMG of {} needs one byte, not {size}", c.text));
                }
                Some(self.bytes(self.part_of(c, "INITIMG", 1)?, 1)[0])
            }
            _ => None,
        };
        // CICS gives a multiple of 16 bytes.
        let size = (length as u128).next_multiple_of(16);
        let Some((at, address)) = self.get_storage(size) else {
            // Neither LENGERR nor NOSTG, as how much there is is not known.
            return wrong(format!("not supported: {}, as it is not known whether there is room for {length} bytes", c.text));
        };
        // Without INITIMG what is in it is not known: here it has zeros.
        if let Some(byte) = fill {
            self.bytes_mut(at, size as usize).fill(byte);
        }
        self.put_pointer(to, address)?;
        Ok(())
    }

    fn free_main(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let address = match option(c, "DATA").or(option(c, "DATAPOINTER")) {
            Some(Value::Area(a)) => self.address_of(a)?,
            Some(Value::Target(p)) => self.pointer_in(p)?,
            _ => unreachable!("FREEMAIN needs DATA or DATAPOINTER"),
        };
        if self.state().freed.contains(&address) {
            return wrong(format!("not supported: {}, as what it gives back was given back before", c.text));
        }
        // It has to be its start, as GETMAIN gave it.
        if !self.free_storage(address) {
            return raised("INVREQ", 1);
        }
        self.state_mut().freed.insert(address);
        Ok(())
    }

    fn address_command(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        if let Some(Value::Target(p)) = option(c, "COMMAREA") {
            let address = self.commarea_address()?.unwrap_or(NOTHING);
            self.put_pointer(p, address)?;
        }
        if has(c, "EIB") {
            let Some(Value::Target(p)) = option(c, "EIB") else { unreachable!("it is a pointer") };
            let address = self.eib_address()?;
            self.put_pointer(p, address)?;
        }
        Ok(())
    }
}

impl<E: Executes + ?Sized> Storage for E {}
