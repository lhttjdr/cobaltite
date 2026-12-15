//! CALL of a program whose name is in an item, and CANCEL, as the interpreter does them, with
//! the functions of `cobaltite_runtime::programs`. The program knows which of its programs a
//! literal stands for when it is compiled, and asks here for the others.

use std::io::Write;

use cobaltite_runtime::connection::{Connection, Opened};
use cobaltite_runtime::files;
use cobaltite_runtime::programs::{self, Named};
use cobaltite_runtime::statements;

use crate::{bytes, Ctx, ProgramMeta};

impl Named for ProgramMeta {
    fn name(&self) -> &str {
        &self.name
    }

    fn parent(&self) -> Option<usize> {
        self.parent.map(|p| p as usize)
    }

    fn is_common(&self) -> bool {
        self.is_common
    }

    fn is_program(&self) -> bool {
        true
    }
}

/// The name of a program, as the interpreter takes it from an item.
pub(crate) unsafe fn name_in(ptr: *const u8, len: u64) -> String {
    String::from_utf8_lossy(bytes(ptr, len)).trim_matches([' ', '\0']).to_string()
}

impl Ctx {


    fn is_of_ibm(&self, id: usize) -> bool {
        let p = &self.meta.programs[id];
        p.parent.is_none() && programs::has_names_of_ibm(p.rules.program_names)
    }

    /// What the interpreter does when it calls a program for the first time: it finds its
    /// EXTERNAL files and records, which the first program that has them makes.
    pub(crate) fn load(&mut self, id: usize) {
        if std::mem::replace(&mut self.loaded[id], true) {
            return;
        }
        let p = &self.meta.programs[id];
        for &(g, m) in &p.external_files {
            match self.first_files[g as usize] {
                None => self.first_files[g as usize] = Some(m),
                Some(first) => {
                    if let Some(text) = self.meta.external_files[g as usize][first as usize][m as usize].clone() {
                        self.fail(&text);
                    }
                }
            }
        }
        let p = &self.meta.programs[id];
        for (g, name, size) in &p.externals {
            let g = *g as usize;
            match self.first_records[g] {
                None => self.first_records[g] = Some(*size),
                Some(first) => {
                    if let Err(text) = programs::external_record(name, *size as usize, &p.name, first as usize, p.rules.externals_can_be_shorter) {
                        self.fail(&text);
                    }
                }
            }
        }
    }

    /// As `unload` of the interpreter: closes the files of the program and of those in it, and
    /// the next CALL starts them anew.
    fn unload(&mut self, id: usize) {
        if self.active[id] {
            let text = programs::cancelled_before_it_came_back(&self.meta.programs[id].name);
            self.fail(&text);
        }
        if self.called[id] && !self.renew[id] {
            self.renew[id] = true;
            let mut result = Ok(());
            let closes_externals = self.meta.programs[id].rules.cancel_closes_externals;
            let own = |f: &crate::meta::FileMeta| f.programs.contains(&(id as u32)) && (closes_externals || !f.is_external);
            for f in (0..self.files.len()).filter(|&f| own(&self.meta.files[f])) {
                let c = &mut self.files[f];
                // A lock does not last longer than they do.
                c.is_locked = false;
                if c.opened.is_open() && c.opened.close() != files::OK {
                    result = result.and(Err(files::not_closed_text(&self.meta.files[f].name)));
                }
            }
            if let Err(e) = result {
                // As `cobaltite run` reports what cannot be written, without a place.
                let _ = self.close_all();
                let _ = self.out.flush();
                eprintln!("{e}");
                self.exit(3);
            }
        }
        let inside: Vec<usize> = (0..self.meta.programs.len()).filter(|&i| self.meta.programs[i].parent == Some(id as u32)).collect();
        for i in inside {
            self.unload(i);
        }
    }
}

/// Which program the name in an item stands for in program `caller`, or -1 for none. A name of
/// several programs ends the run.
#[no_mangle]
pub unsafe extern "C" fn cbl_find_program(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, is_dynamic: bool) -> i32 {
    let name = name_in(name, len);
    let names = ctx.meta.programs[caller as usize].rules.program_names;
    match programs::find_program(&ctx.meta.programs, names, caller as usize, &name, is_dynamic) {
        Ok(Some(id)) => id as i32,
        Ok(None) => -1,
        Err(text) => ctx.fail(&text),
    }
}

/// A CALL without ON EXCEPTION of a program which is not there.
#[no_mangle]
pub unsafe extern "C" fn cbl_no_program(ctx: &mut Ctx, name: *const u8, len: u64) -> ! {
    let name = name_in(name, len);
    ctx.fail(&statements::no_program(&name))
}

/// Before the arguments of a CALL of program `id`: notes how a program of IBM is called, and
/// ends the run if the program has not come back yet.
#[no_mangle]
pub extern "C" fn cbl_calls(ctx: &mut Ctx, id: u32, is_dynamic: bool) {
    let id = id as usize;
    if ctx.is_of_ibm(id) {
        let name = ctx.meta.programs[id].name.clone();
        if let Err(text) = ctx.ways[id].note(&name, is_dynamic) {
            ctx.fail(&text);
        }
    }
    if ctx.active[id] {
        let text = statements::called_again(&ctx.meta.programs[id].name);
        ctx.fail(&text);
    }
}

/// The program starts: whether it has to be made anew first, as it is INITIAL, in one, or was
/// cancelled.
#[no_mangle]
pub extern "C" fn cbl_enter(ctx: &mut Ctx, id: u32) -> bool {
    let id = id as usize;
    ctx.load(id);
    ctx.active[id] = true;
    ctx.called[id] = true;
    let renews = std::mem::take(&mut ctx.renew[id]);
    if renews {
        // Its files are as they were at first, as `renew` of the interpreter makes them. An
        // EXTERNAL one stays.
        for f in (0..ctx.files.len()).filter(|&f| ctx.meta.files[f].programs.contains(&(id as u32)) && !ctx.meta.files[f].is_external) {
            let m = &ctx.meta.files[f];
            ctx.files[f] = Connection::new(if m.is_for_sort { Opened::Sort(None) } else { Opened::new(&m.shape) });
        }
    }
    renews
}

/// The program `id` calls another one, or performs a GLOBAL declarative of another one: it is
/// the caller of that one, as MODULE-CALLER-ID has it.
#[no_mangle]
pub extern "C" fn cbl_caller(ctx: &mut Ctx, id: u32) {
    ctx.callers.push(id);
}

/// The program which was called, or the declarative, came back.
#[no_mangle]
pub extern "C" fn cbl_caller_back(ctx: &mut Ctx) {
    ctx.callers.pop();
}

/// The program came back. An INITIAL one starts anew the next time, and those in it.
#[no_mangle]
pub extern "C" fn cbl_leave(ctx: &mut Ctx, id: u32) {
    let id = id as usize;
    ctx.active[id] = false;
    if ctx.meta.programs[id].is_initial {
        ctx.unload(id);
    }
}

/// CANCEL of program `id`, or of none if it is negative. It does nothing for a program of IBM
/// which is not in another one and has not been called dynamically: see the CANCEL statement in
/// its Language Reference of 6.4.
#[no_mangle]
pub extern "C" fn cbl_cancel(ctx: &mut Ctx, id: i32) {
    let Ok(id) = usize::try_from(id) else { return };
    if ctx.is_of_ibm(id) && !ctx.ways[id].dynamically {
        return;
    }
    ctx.unload(id);
}
