//! CALL of a program whose name is in an item, and CANCEL, as the interpreter does them, with
//! the functions of `cobaltite_runtime::programs`. The program knows which of its programs a
//! literal stands for when it is compiled, and asks here for the others.

use std::io::Write;

use cobaltite_rules::libraries;
use cobaltite_runtime::files;
use cobaltite_runtime::performs::{no_room_for_call, MOST_FOR_CALLS};
use cobaltite_runtime::letters::Wanted;
use cobaltite_runtime::programs::{self, activated_again, By, ByName, Named};
use cobaltite_runtime::statements;
use cobaltite_runtime::undefined::Register;

use crate::{bytes, Ctx, ProgramMeta};

impl Named for ProgramMeta {
    fn name(&self) -> &str {
        &self.name
    }

    fn name_in_capitals(&self) -> Option<&cobaltite_runtime::letters::InCapitals> {
        self.name_in_capitals.as_ref()
    }

    fn file_name(&self) -> Option<&str> {
        self.file_name.as_deref()
    }

    fn ranked_file(&self) -> Option<&str> {
        self.file_name.as_deref().or(self.file_without_id.as_deref())
    }

    fn file_letters(&self) -> Option<programs::FileLetters> {
        programs::file_letters(&self.rules, self.windows)
    }

    fn name_without_as(&self) -> &str {
        self.name_without_as.as_deref().unwrap_or(&self.name)
    }

    fn parent(&self) -> Option<usize> {
        self.parent.map(|p| p as usize)
    }

    fn is_common(&self) -> bool {
        self.is_common
    }

    fn is_seen_inside(&self) -> bool {
        self.is_seen_inside
    }

    fn is_program(&self) -> bool {
        self.unit == crate::UnitMeta::Program
    }

    fn is_function(&self) -> bool {
        self.unit == crate::UnitMeta::Function
    }

    fn entries(&self) -> Vec<&str> {
        self.entries.iter().map(String::as_str).collect()
    }

    fn names(&self) -> cobaltite_rules::ProgramNames {
        self.rules.program_names
    }
}

/// The name of a program, as the interpreter takes it from an item: with EBCDIC it is converted
/// to ASCII (prnals 8.11 of Server Express 2.0), then read in the encoding of the source. Where
/// the name is first read, [`cbl_find_program`] and `cbl_program_address`, bytes which are no
/// character of it end the run with the name of the item; this is for the places after those.
pub(crate) unsafe fn name_in(ctx: &mut Ctx, ptr: *const u8, len: u64) -> String {
    // Of the program which makes the CALL, as in the interpreter: the programs of a run can be of several dialects.
    let library = ctx.meta.programs.get(ctx.running()).and_then(|p| p.library);
    ctx.name_as_in_item(bytes(ptr, len), library, |_| "the name of the program".to_string())
}

/// Puts what it has at first into an EXTERNAL record, whose global variable starts with zeros.
pub(crate) fn start_external(record: *mut u8, size: u64, start: &crate::meta::ExternalStart) {
    if start.first != 0 {
        // SAFETY: the EXTERNAL record, which has at least this size, and which no program has used.
        start.fill(unsafe { std::slice::from_raw_parts_mut(record, size as usize) });
    }
}

impl Ctx {
    /// The name of a program in the bytes of an item, or of a literal which is given as one, in the characters of the run:
    /// as the interpreter's `name_of_program`.
    pub(crate) fn name_as_in_item(&mut self, raw: &[u8], library: Option<libraries::Library>, what: impl FnOnce(&Ctx) -> String) -> String {
        let written = statements::written(raw);
        if !cobaltite_runtime::charset::ebcdic() {
            return self.called_name(&written, library, what);
        }
        let encoding = self.meta.source_encoding.as_deref();
        let read = libraries::called_name_in_ebcdic(raw, library, || cobaltite_core::util::decode_strict_with(&written, encoding));
        let name = match read {
            Ok(name) => name,
            // It ends the run.
            Err(_) => self.decoded_name(&written, what),
        };
        name.trim_matches([' ', '\0']).to_string()
    }

    /// The same, or `None` for bytes which are no characters.
    pub(crate) fn name_if_read(&self, raw: &[u8], library: Option<libraries::Library>) -> Option<String> {
        let written = statements::written(raw);
        let decode = |b: &[u8]| cobaltite_core::util::decode_strict_with(b, self.meta.source_encoding.as_deref());
        let read = match cobaltite_runtime::charset::ebcdic() {
            true => libraries::called_name_in_ebcdic(raw, library, || decode(&written)),
            false => libraries::called_name(&written, library, decode),
        };
        read.ok().map(|name| name.trim_matches([' ', '\0']).to_string())
    }

    /// Whether no program, entry point or class extension is found by this name.
    pub(crate) fn is_no_program(&self, caller: u32, name: &str, is_dynamic: bool) -> bool {
        let from = &self.meta.programs[caller as usize];
        let all = &self.meta.programs;
        let lower = name.to_lowercase();
        let is_program = !libraries::is_before_programs(from.library, name) && !matches!(programs::find_program(all, from.rules.program_names, caller as usize, By::Call, name, is_dynamic, self.reading()), Ok(None));
        !is_program
            && matches!(programs::find_entry(all, programs::names_for_entries(&from.rules), By::Call, name, is_dynamic), Ok(None))
            && !all.iter().any(|p| matches!(&p.unit, crate::UnitMeta::Class { name: n, extends: Some(_), .. } if *n == lower))
    }

    /// The number of a routine which the byte of the letter `name` in an item of EBCDIC data is as well, as the
    /// interpreter's `number_for_letter`; the run ends if nothing answers either.
    pub(crate) fn number_for_letter(&mut self, caller: u32, raw: &[u8], name: &str, statement: &str) -> Option<String> {
        if !cobaltite_runtime::charset::ebcdic() {
            return None;
        }
        let library = self.meta.programs[caller as usize].library;
        let number = libraries::listed_in_ebcdic(raw, library)?;
        let lower = name.to_lowercase();
        let is_extension = self.meta.programs.iter().any(|p| matches!(&p.unit, crate::UnitMeta::Class { name: n, extends: Some(_), .. } if *n == lower));
        if number == name || is_extension || self.is_described(caller, name) {
            return None;
        }
        let by = if statement == "CHAIN" { By::Chain } else { By::Call };
        match programs::find_entry(&self.meta.programs, programs::names_for_entries(&self.meta.programs[caller as usize].rules), by, name, true) {
            Ok(None) => {}
            Ok(Some(_)) => return None,
            Err(text) => self.fail(&text),
        }
        if self.is_described(caller, &number) {
            return Some(number);
        }
        match libraries::refused_in_ebcdic(library, &number, name, statement) {
            Some(text) => self.fail(&text),
            None => None,
        }
    }

    /// The name of a program in these bytes, or the number of a routine of the library, as the interpreter's
    /// `name_of_program`: without the spaces and NULs around it. Else as [`Ctx::decoded_name`].
    pub(crate) fn called_name(&mut self, bytes: &[u8], library: Option<libraries::Library>, what: impl FnOnce(&Ctx) -> String) -> String {
        let read = libraries::called_name(bytes, library, |b| cobaltite_core::util::decode_strict_with(b, self.meta.source_encoding.as_deref()));
        let name = match read {
            Ok(name) => name,
            // It ends the run.
            Err(_) => self.decoded_name(bytes, what),
        };
        name.trim_matches([' ', '\0']).to_string()
    }

    /// Why the run ends at a CALL or SET ... TO ENTRY of a name which no program has, as the interpreter's
    /// `lacks_routine`: it is a routine of the library which Cobaltite does not have, and no description answers it.
    pub(crate) fn lacks_routine(&self, caller: u32, name: &str, statement: &str) -> Option<String> {
        if self.is_described(caller, name) {
            return None;
        }
        let is_given = self.meta.programs.iter().any(|p| p.unit == crate::UnitMeta::Program && p.name == name);
        match statement {
            "CHAIN" => libraries::chain_refused(self.meta.programs[caller as usize].library, name, is_given),
            _ => libraries::refused(self.meta.programs[caller as usize].library, name, statement, is_given, libraries::Way::Run),
        }
    }

    /// The characters of a name of a program, file or method in these bytes, in the encoding which
    /// the source is read in, as `cobaltite_ir::Program::name_of_bytes`. Bytes which are no
    /// character of it end the run, as `what` tells, never U+FFFD, which would find another program
    /// or file, or none.
    pub(crate) fn decoded_name(&mut self, bytes: &[u8], what: impl FnOnce(&Ctx) -> String) -> String {
        match cobaltite_core::util::decode_strict_with(bytes, self.meta.source_encoding.as_deref()) {
            Ok(name) => name,
            Err(e) => {
                let text = format!("not supported: {}: {e}, the encoding in which the source is read", what(self));
                self.fail(&text)
            }
        }
    }

    /// The characters of the bytes of a name of the system (see `cobaltite_runtime::outside::os_name`), for the
    /// description of the input and for messages.
    pub(crate) fn shown_os_name(&self, bytes: &[u8]) -> String {
        cobaltite_runtime::outside::shown_os_name(bytes, |b| cobaltite_core::util::decode_strict_with(b, self.meta.source_encoding.as_deref()))
    }

    /// As [`Ctx::decoded_name`], with the refusal as the error, as the interpreter's `name_in_source`.
    pub(crate) fn name_in_source(&self, bytes: &[u8], what: &str) -> Result<String, String> {
        cobaltite_core::util::decode_strict_with(bytes, self.meta.source_encoding.as_deref())
            .map_err(|e| format!("not supported: {what}: {e}, the encoding in which the source is read"))
    }

    /// The characters of national characters, which [`cobaltite_runtime::characters_of_national`]
    /// gives as UTF-8, or those of other bytes as [`Ctx::decoded_name`] reads them.
    pub(crate) fn name_of_maybe_national(&mut self, bytes: Vec<u8>, is_national: bool, what: impl FnOnce(&Ctx) -> String) -> String {
        match is_national {
            true => match cobaltite_runtime::characters_of_national(&bytes) {
                Ok(characters) => String::from_utf8(characters).expect("national characters are made UTF-8"),
                Err(f) => self.fault(f),
            },
            false => self.decoded_name(&bytes, what),
        }
    }

    /// Which program a name stands for in program `caller`, as the interpreter's `find`. A name of
    /// several programs ends the run.
    pub(crate) fn find_program(&mut self, caller: u32, by: By, name: &str, is_dynamic: bool) -> Option<usize> {
        let from = &self.meta.programs[caller as usize];
        // [GC] Its own routine is before a program of the user, as in cobaltite-ir.
        if libraries::is_before_programs(from.library, name) {
            return None;
        }
        let names = from.rules.program_names;
        match programs::find_program(&self.meta.programs, names, caller as usize, by, name, is_dynamic, self.reading()) {
            Ok(found) => found,
            Err(text) => self.fail(&text),
        }
    }

    /// Whether the description of the input tells of a program by this name, as the
    /// interpreter's `is_described`.
    pub(crate) fn is_described(&self, caller: u32, name: &str) -> bool {
        let has_case = self.meta.programs[caller as usize].rules.program_names.has_case();
        self.described.as_ref().is_some_and(|d| cobaltite_description::given::tells_of(&d.description, name, has_case))
    }

    /// [MF] The program whose file has the name of a CALL or CANCEL in program `caller`, as the interpreter's `found_by_file`.
    pub(crate) fn found_by_file(&self, caller: u32, name: &str, is_dynamic: bool) -> Result<Option<usize>, String> {
        if self.is_described(caller, name) {
            return Ok(None);
        }
        let p = &self.meta.programs[caller as usize];
        let from = programs::Caller { rules: &p.rules, library: p.library, windows: p.windows };
        programs::by_file(&self.meta.programs, from, name, is_dynamic, cobaltite_description::services::is_routine)
    }

    /// [MF] The run ends at a CHAIN in program `caller` by a name which only the file of a program has: not yet, as in the interpreter's `chain`.
    fn chains_to_no_file(&mut self, caller: u32, name: &str, is_dynamic: bool) {
        let p = &self.meta.programs[caller as usize];
        let from = programs::Caller { rules: &p.rules, library: p.library, windows: p.windows };
        if let Some(text) = programs::chain_by_file(&self.meta.programs, from, name, is_dynamic) {
            self.fail(&text);
        }
    }

    /// [MF] Before a CALL or CANCEL in program `caller` of a program by one of its names: the run ends if it is there by the other one (UCA083).
    pub(crate) fn has_one_name(&mut self, caller: u32, id: usize, verb: &str, by: ByName) {
        let policy = &self.meta.programs[caller as usize].unspecified;
        if let Err(text) = programs::one_name(&self.meta.programs[id], verb, by, self.there_by[id], policy) {
            self.fail(&text);
        }
    }

    /// [MF] Before a CALL or CANCEL of a program by its own name: the run ends if another program of that name is there, which the name of a file
    /// told apart, as in the interpreter.
    pub(crate) fn has_no_other(&mut self, id: usize, verb: &str) {
        if let Err(text) = programs::no_other_copy(&self.meta.programs, id, verb, |i| self.there_by[i].is_some()) {
            self.fail(&text);
        }
    }

    /// Notes how a program of IBM is called by its name, or SET finds it, as the interpreter's
    /// `called_as`.
    pub(crate) fn called_as(&mut self, id: usize, is_dynamic: bool) {
        if self.is_of_ibm(id) {
            let name = self.meta.programs[id].name.clone();
            if let Err(text) = self.ways[id].note(&name, is_dynamic) {
                self.fail(&text);
            }
        }
    }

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
        self.held(id);
        self.load_external_files(id);
        let p = &self.meta.programs[id];
        for (g, name, size, start) in &p.externals {
            let g = *g as usize;
            match self.first_records[g] {
                None => {
                    self.first_records[g] = Some(*size);
                    // Where it is is not known yet for the program which runs first, see `cbl_memories`.
                    if let Some(&record) = self.externals.get(g) {
                        start_external(record, *size, start);
                    }
                }
                Some(first) => {
                    if let Err(text) = programs::external_record(name, *size as usize, &p.name, first as usize, p.rules.externals_can_be_shorter) {
                        self.fail(&text);
                    }
                }
            }
        }
    }

    /// The EXTERNAL files of a program, or of the OBJECT or CLASS-OBJECT paragraph of an object which is being made.
    pub(crate) fn load_external_files(&mut self, id: usize) {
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
        for &(file, shares, locks, through) in &self.meta.programs[id].external_shares {
            // Refused if the file is open together with another one and locks its records in another way now.
            if let Err(text) = self.files[file as usize].is_shared_as(&self.meta.files[file as usize].name, shares, locks, through) {
                self.fail(&text);
            }
        }
    }

    /// Closes the files of program `id` which are open, as CANCEL does, and EXIT PROGRAM with RM of
    /// Micro Focus.
    fn close_files(&mut self, id: usize) {
        let closes_externals = self.meta.programs[id].rules.cancel_closes_externals;
        let own = |f: &crate::meta::FileMeta| f.programs.contains(&(id as u32)) && (closes_externals || !f.is_external);
        let own: Vec<usize> = (0..self.files.len()).filter(|&f| own(&self.meta.files[f])).collect();
        self.close_connectors(&own);
    }

    /// Closes those of these files which are open, as CANCEL does: without a USE procedure and without a FILE STATUS.
    pub(crate) fn close_connectors(&mut self, own: &[usize]) {
        let mut result = Ok(());
        for &f in own {
            let c = &mut self.files[f];
            // A lock does not last longer than they do.
            c.forget_lock();
            if c.opened.is_on_pipe() {
                let displayed = self.out.flush().and(self.errors.flush());
                result = result.and(displayed.map_err(|e| cobaltite_runtime::end_of_run::io_text(&e)));
            }
            if c.opened.is_open() && c.opened.close_left() != files::OK {
                result = result.and(Err(files::not_closed_text(&self.meta.files[f].name)));
            }
            if let Some(why) = c.opened.take_refusal() {
                result = crate::refused_left(why, result, false, &mut self.errors, |why| why);
            }
            if let Some(text) = c.opened.take_unsaved() {
                result = result.and(self.errors.write_all(text.as_bytes()).map_err(|e| cobaltite_runtime::end_of_run::io_text(&e)));
            }
            // [MF] HOSTFD (HRCDRHCDIR8S): with the file closed, the marks of nothing filled since OPEN are gone.
            if self.meta.files[f].area_while_open && !self.files[f].opened.is_open() {
                self.undefined.closed_file(f as u32);
            }
        }
        if let Err(e) = result {
            // As `cobaltite run` reports what cannot be written, without a place.
            self.close_after_failure();
            if !self.failed_for_runner(&e, e.starts_with("not supported")) {
                eprintln!("{e}");
            }
            self.exit_failed(&e);
        }
    }

    /// As `unload` of the interpreter: closes the files of the program and of those in it, and
    /// the next CALL starts them anew.
    fn unload(&mut self, id: usize) {
        if self.active[id] > 0 {
            let text = programs::cancelled_before_it_came_back(&self.meta.programs[id].name);
            self.fail(&text);
        }
        if self.called[id] && !self.renew[id] {
            self.renew[id] = true;
            self.sticky[id].clear();
            // [MF] STICKY-LINKAGE"2": in the initial state links are NULL again (HRCDRHCDIR6S).
            self.kept_copies.retain(|&(program, _)| program != id as u32);
            self.forget_program(id);
            // What the next CALL finds there is as at first: nothing of it is undefined.
            self.undefined.defines(self.memories[id], self.meta.programs[id].size as u64);
            self.close_files(id);
            // [MF] What it has from CBL_ALLOC_MEM goes with it (HRCLRHCALL1B).
            for address in self.storage.addresses.owned_by(id) {
                self.give_back(address);
            }
        }
        let inside: Vec<usize> = (0..self.meta.programs.len()).filter(|&i| self.meta.programs[i].parent == Some(id as u32)).collect();
        for i in inside {
            self.unload(i);
        }
    }

    /// [MF] Cancels every program of the run for CHAIN (HRLHLHPDF805, HRLHLHPDF806), whether it is active or not.
    /// It does not touch `active`: every increment keeps its decrement (the callees by `leaves_if_unwinding`, the leaving
    /// main by `main`), so that a later `cbl_came_back` does not underflow.
    pub(crate) fn chain_cancel_all(&mut self) {
        let ids: Vec<usize> = (0..self.meta.programs.len()).filter(|&id| self.called[id] || self.loaded[id]).collect();
        for id in ids {
            self.renew[id] = true;
            self.sticky[id].clear();
            self.forget_program(id);
            self.undefined.defines(self.memories[id], self.meta.programs[id].size);
            self.close_files(id);
            for address in self.storage.addresses.owned_by(id) {
                self.give_back(address);
            }
        }
        self.callers.clear();
        // Each program can come in by either of its names again.
        self.there_by.fill(None);
        self.letters = None;
        self.given.clear();
        self.objects = crate::objects::Objects::default();
        self.is_area_kept = false;
        self.outcome = crate::Outcome::Succeeded;
    }

    /// CANCEL of a program which is found, as the interpreter's `cancel`.
    fn cancel(&mut self, caller: u32, id: usize) {
        self.unload(id);
        self.forget_addresses_of(caller, id);
        self.there_by[id] = None;
    }
}

/// Which program the name in an item stands for in program `caller`, or -1 for none. A name of
/// several programs ends the run, and so do bytes which are no character of the encoding of the
/// source: `what` is the text which says where the name is, as "the name of the program in NAMED".
/// [MF] The name of a function of the source ends it as well (UCA079); `is_cancel` tells CANCEL from CALL.
/// `has_phrase`: the CALL has ON EXCEPTION or ON OVERFLOW.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cbl_find_program(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, is_dynamic: bool, is_cancel: bool, what: u32, has_phrase: bool) -> i32 {
    let library = ctx.meta.programs[caller as usize].library;
    let name = ctx.name_as_in_item(bytes(name, len), library, |c| c.text(what).to_string());
    let by = if is_cancel { By::Cancel } else { By::Call };
    if !ctx.settles(caller, &Wanted { name: &name, in_capitals: None, by, is_dynamic }, has_phrase) {
        return -1;
    }
    if let Some(id) = ctx.find_program(caller, by, &name, is_dynamic) {
        return id as i32;
    }
    let all = &ctx.meta.programs;
    let from = &all[caller as usize];
    if programs::is_function_named(all, &name, |i| all[i].source == from.source) {
        if let Err(text) = programs::function_called(if is_cancel { "CANCEL" } else { "CALL" }, &name, &from.unspecified) {
            ctx.fail(&text);
        }
    }
    -1
}

/// [MF] Which entry point the name in an item stands for in program `caller`, if no program has it: the program in
/// `program` and the number of the entry point, which is returned, or -1 for none. A name of several
/// ends the run, as for the interpreter.
#[no_mangle]
pub unsafe extern "C" fn cbl_find_entry(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, is_dynamic: bool, program: *mut i32) -> i32 {
    let name = name_in(ctx, name, len);
    match programs::find_entry(&ctx.meta.programs, programs::names_for_entries(&ctx.meta.programs[caller as usize].rules), By::Call, &name, is_dynamic) {
        Ok(Some((id, k))) => {
            *program = id as i32;
            k as i32
        }
        Ok(None) => -1,
        Err(text) => ctx.fail(&text),
    }
}

/// After no program and no entry point has the name in an item of EBCDIC data, in program `caller`: the name with which the
/// CALL goes on, in the characters of the run. It is the one given, or the number of a routine whose byte the letter is as
/// well (`number_for_letter`); the run ends if nothing answers either.
#[no_mangle]
pub unsafe extern "C" fn cbl_number_for_letter(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, to: *mut *const u8, to_len: *mut u64) {
    let raw = bytes(name, len).to_vec();
    let letter = name_in(ctx, name, len);
    (*to, *to_len) = match ctx.number_for_letter(caller, &raw, &letter, "CALL") {
        Some(number) => {
            ctx.called_name = cobaltite_runtime::charset::from_ascii_bytes(number.as_bytes());
            (ctx.called_name.as_ptr(), ctx.called_name.len() as u64)
        }
        None => (name, len),
    };
}

/// [MF] Before a CALL of entry point `k` of program `id`: the run ends unless the program was
/// called and not cancelled since (HRPGRHPROG03 of Visual COBOL 11.0), as in the interpreter.
#[no_mangle]
pub extern "C" fn cbl_entered(ctx: &mut Ctx, id: u32, k: u32) {
    let id = id as usize;
    if !ctx.called[id] || ctx.renew[id] {
        let p = &ctx.meta.programs[id];
        let text = programs::entry_before_program(&p.entries[k as usize], &p.name);
        ctx.fail(&text);
    }
}

/// [MF] A CALL with the call convention 1024 of a name in an item, which no program has: the run ends if it is a routine
/// of the run-time system, as in the interpreter (`cobaltite_description::services`).
#[no_mangle]
pub unsafe extern "C" fn cbl_with_1024(ctx: &mut Ctx, name: *const u8, len: u64) {
    let name = name_in(ctx, name, len);
    let refused = cobaltite_description::services::refused_with_1024(&name, ctx.policy());
    if let Some(text) = refused {
        ctx.fail(&text);
    }
}

/// Before a routine of the run-time system does anything, with the item `item`, a text, after RETURNING of its CALL, for
/// which it has no value: the run ends, or goes on if a level accepts the point UCA040, whose warning the end of the run
/// tells (`Ctx::exit`), as in the interpreter (`cobaltite_description::services`).
#[no_mangle]
pub unsafe extern "C" fn cbl_returning_from(ctx: &mut Ctx, name: *const u8, len: u64, item: u32) {
    let name = name_in(ctx, name, len);
    match cobaltite_description::services::returning_from(&name, ctx.text(item), ctx.policy()) {
        Ok(notice) => cobaltite_rules::unspecified::note(&notice),
        Err(text) => ctx.fail(&text),
    }
}

/// A CALL without ON EXCEPTION of a program which is not there.
#[no_mangle]
pub unsafe extern "C" fn cbl_no_program(ctx: &mut Ctx, name: *const u8, len: u64) -> ! {
    let name = name_in(ctx, name, len);
    ctx.fail(&statements::no_program(&name))
}

/// Before the arguments of a CALL of program `id` by its name: notes how a program of IBM is called.
#[no_mangle]
pub extern "C" fn cbl_calls(ctx: &mut Ctx, id: u32, is_dynamic: bool) {
    ctx.called_as(id as usize, is_dynamic);
}

/// So many bytes of the stack are not for calls of RECURSIVE programs: a statement and the message need some, and the stack of the
/// main thread of Windows has 1 MB.
const LEFT_OF_STACK: usize = 256 << 10;

/// After the arguments of a CALL of program `id`: if it has not come back yet, the run ends unless
/// it is RECURSIVE, as the interpreter's `is_called_again` decides.
#[no_mangle]
pub extern "C" fn cbl_called_again(ctx: &mut Ctx, id: u32) {
    let id = id as usize;
    if ctx.active[id] > 0 {
        let p = &ctx.meta.programs[id];
        if !p.is_recursive {
            let text = statements::called_again(&p.name);
            ctx.fail(&text);
        }
        if p.has_pointers {
            let text = statements::called_again_with_pointers(&p.name);
            ctx.fail(&text);
        }
        // What `cbl_activation` gives each call, and the stack, of which some is left for what the program does in the call.
        let own = p.own_span().len();
        let here = &own as *const usize as usize;
        let is_full = ctx.end_of_stack.is_some_and(|end| here.saturating_sub(end) < LEFT_OF_STACK);
        if is_full || (ctx.active[id] as usize).saturating_mul(own) > MOST_FOR_CALLS {
            let text = no_room_for_call(&p.name);
            ctx.fail(&text);
        }
    }
}

/// [MF] The same for the function of the user `id`, which the program `by` refers to: it has one activation at a time, which begins now, and
/// no CALL has given its RETURN-CODE a code.
#[no_mangle]
pub extern "C" fn cbl_activates(ctx: &mut Ctx, id: u32, by: u32) {
    let id = id as usize;
    if ctx.active[id] > 0 {
        let text = activated_again(&ctx.meta.programs[id].name, &ctx.meta.programs[by as usize].name);
        ctx.fail(&text);
    }
    ctx.has_given_code[id] = false;
}

/// [MF] A CALL in the function of the user `id` gave its RETURN-CODE a code.
#[no_mangle]
pub extern "C" fn cbl_code_given(ctx: &mut Ctx, id: u32) {
    ctx.has_given_code[id as usize] = true;
}

/// [MF] The function of the user `id` came back to the program `to`, whose registers RETURN-CODE are at `code` and `own`, with these sizes and
/// kinds, as `code_of_function` of the interpreter.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cbl_code_of_function(ctx: &mut Ctx, id: u32, code: *const u8, code_len: u64, code_kind: u32, to: u32, own: *const u8, own_len: u64, own_kind: u32) {
    if !ctx.has_given_code[id as usize] {
        return;
    }
    let register = |unit: u32, ptr: *const u8, len: u64, kind: u32| Register {
        unit: &ctx.meta.programs[unit as usize].name,
        at: ptr as usize..ptr as usize + len as usize,
        kind: &ctx.meta.kinds[kind as usize],
        // SAFETY: the register in the memory of the program.
        bytes: std::slice::from_raw_parts(ptr, len as usize),
    };
    let (given, kept) = (register(id, code, code_len, code_kind), register(to, own, own_len, own_kind));
    let done = ctx.undefined.code_of_function(&given, &kept);
    ctx.has_given_code[to as usize] = true;
    if let Err(text) = done {
        ctx.fail(&text);
    }
}

/// After [`cbl_enter`]: the storage of what the call of program `id` has of its own, as at first,
/// which is in `first`. The first call which has not come back has it in the program's memory,
/// `memory`; one which comes before that came back has storage of its own, as the interpreter's
/// `activation` gives it.
#[no_mangle]
pub unsafe extern "C" fn cbl_activation(ctx: &mut Ctx, id: u32, memory: *mut u8, first: *const u8) -> *mut u8 {
    let id = id as usize;
    let span = ctx.meta.programs[id].own_span();
    let to = if ctx.active[id] > 1 {
        ctx.activations[id].push(vec![0; span.len()].into_boxed_slice());
        ctx.activations[id].last_mut().expect("is there").as_mut_ptr().wrapping_sub(span.start)
    } else {
        memory
    };
    for &(start, end) in &ctx.meta.programs[id].local {
        std::ptr::copy_nonoverlapping(first.add(start as usize), to.add(start as usize), (end - start) as usize);
    }
    ctx.undefined.marks.mark_unset(to as usize, ctx.meta.programs[id].unset.iter().map(|&(a, b)| a as usize..b as usize));
    to
}

/// Where the last call of program `id` which has not come back has what each call has of its own:
/// in the program's memory `memory`, unless it was called before it came back.
#[no_mangle]
pub unsafe extern "C" fn cbl_local(ctx: &mut Ctx, id: u32, memory: *mut u8) -> *mut u8 {
    let p = &ctx.meta.programs[id as usize];
    match ctx.activations[id as usize].last_mut() {
        Some(a) => a.as_mut_ptr().wrapping_sub(p.own_span().start),
        None => memory,
    }
}

/// [MF] The length of the argument for a parameter `ANY LENGTH` of program `id`: into its hidden
/// count of 8 bytes at `address` in the memory of this call, which `cbl_activation` put as at first.
#[no_mangle]
pub unsafe extern "C" fn cbl_any_length(ctx: &mut Ctx, id: u32, memory: *mut u8, address: u64, is_little: bool, length: i64) {
    let local = cbl_local(ctx, id, memory);
    let at = local.add(address as usize);
    let bytes = if is_little { (length as u64).to_le_bytes() } else { (length as u64).to_be_bytes() };
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), at, 8);
}

/// The program starts: whether it has to be made anew first, as it is INITIAL, in one, or was
/// cancelled.
#[no_mangle]
pub extern "C" fn cbl_enter(ctx: &mut Ctx, id: u32) -> bool {
    let id = id as usize;
    ctx.load(id);
    ctx.active[id] += 1;
    ctx.called[id] = true;
    // A call which comes before the program came back has the GO TOs of ALTER as written; what the call around has is kept
    // for its return. A method begins as written at each INVOKE; its own entry stores -1 for that.
    if ctx.active[id] > 1 {
        let all = ctx.cics.holders.alters.get(id).cloned().unwrap_or_default();
        if !all.is_empty() {
            // SAFETY: the globals of ALTER of the program, which `cbl_alters` told.
            let kept: Vec<i32> = all.iter().map(|&a| unsafe { std::mem::replace(&mut *a, -1) }).collect();
            ctx.altered[id].push(kept);
        }
    }
    let renews = std::mem::take(&mut ctx.renew[id]);
    if renews {
        ctx.sticky[id].clear();
        // Its files are as they were at first, as `renew` of the interpreter makes them. An
        // EXTERNAL one stays.
        for f in (0..ctx.files.len()).filter(|&f| ctx.meta.files[f].programs.contains(&(id as u32)) && !ctx.meta.files[f].is_external) {
            ctx.files[f] = crate::levels::fresh(&ctx.meta.files[f]);
        }
    }
    renews
}

/// The program `id` came back, after what it gives back was taken: the storage which
/// [`cbl_activation`] gave a call before it came back is gone.
#[no_mangle]
pub extern "C" fn cbl_came_back(ctx: &mut Ctx, id: u32) {
    let id = id as usize;
    ctx.forget_local(id);
    if ctx.active[id] > 1 && !ctx.meta.programs[id].local.is_empty() {
        ctx.activations[id].pop();
    }
    if ctx.active[id] > 1 {
        if let Some(kept) = ctx.altered[id].pop() {
            if let Some(all) = ctx.cics.holders.alters.get(id) {
                for (&a, v) in all.iter().zip(kept) {
                    // SAFETY: the globals of ALTER of the program, which `cbl_alters` told.
                    unsafe { *a = v; }
                }
            }
        }
    }
    ctx.active[id] -= 1;
}

/// The program `id` calls another one, or performs a GLOBAL declarative of another one: it is
/// the caller of that one, as MODULE-CALLER-ID has it.
#[no_mangle]
pub extern "C" fn cbl_caller(ctx: &mut Ctx, id: u32) {
    ctx.callers.push(id);
    ctx.copied_parameters.push(Vec::new());
}

/// [MF] Which parameters of the call which is about to be made got a copy BY CONTENT or of a literal, as the `copies`
/// of a frame of the interpreter: called after [`cbl_caller`] and before the program starts.
#[no_mangle]
pub extern "C" fn cbl_call_copies(ctx: &mut Ctx, mask: *const u8, count: u64) {
    let Some(frame) = ctx.copied_parameters.last_mut() else { return };
    frame.clear();
    if !mask.is_null() {
        // SAFETY: the caller gives `count` bytes.
        frame.extend((0..count as usize).map(|i| unsafe { *mask.add(i) != 0 }));
    }
}

/// [MF] Whether parameter `n` of the call which is being made got a copy, as `current.copies` of the interpreter.
#[no_mangle]
pub extern "C" fn cbl_parameter_copy(ctx: &Ctx, n: u32) -> bool {
    ctx.copied_parameters.last().and_then(|frame| frame.get(n as usize)).copied().unwrap_or(false)
}

/// [MF] Notes whether the kept link of record `item` of program `program` is to a copy, as `kept_copies` of the interpreter.
#[no_mangle]
pub extern "C" fn cbl_note_kept_copy(ctx: &mut Ctx, program: u32, item: u32, copied: bool) {
    if copied {
        ctx.kept_copies.insert((program, item));
    } else {
        ctx.kept_copies.remove(&(program, item));
    }
}

/// [MF] Whether the kept link of record `item` of program `program` is to a copy, as `kept_copies` of the interpreter.
#[no_mangle]
pub extern "C" fn cbl_kept_copy(ctx: &Ctx, program: u32, item: u32) -> bool {
    ctx.kept_copies.contains(&(program, item))
}

/// The program which was called, or the declarative, came back.
#[no_mangle]
pub extern "C" fn cbl_caller_back(ctx: &mut Ctx) {
    ctx.callers.pop();
    ctx.copied_parameters.pop();
    // What it said by HANDLE is over, as the interpreter's `leave` has it.
    ctx.cics.left(ctx.callers.len());
}

/// After what the program gave back was put where it goes: an INITIAL one starts anew the next
/// time, and those in it.
#[no_mangle]
pub extern "C" fn cbl_leave(ctx: &mut Ctx, id: u32) {
    let id = id as usize;
    if ctx.meta.programs[id].is_initial {
        ctx.memory_outlives(id);
        ctx.unload(id);
    }
}

/// A copy BY VALUE whose bytes are to be in the other order, see `cobaltite_ir::Passed`.
#[no_mangle]
pub unsafe extern "C" fn cbl_reverse(ptr: *mut u8, len: u64) {
    // [MF] A copy BY VALUE of a formal parameter which is omitted is not made, and is passed on as omitted.
    if ptr.is_null() {
        return;
    }
    crate::bytes_mut(ptr, len).reverse();
}

/// EXIT PROGRAM in program `id`, with RM of Micro Focus, when it goes back to the program which called
/// it: see `Program::exit_closes_files` in cobaltite-ir.
#[no_mangle]
pub extern "C" fn cbl_close_files(ctx: &mut Ctx, id: u32) {
    ctx.close_files(id as usize);
}

/// CANCEL in program `caller` of program `id`, or of none if it is negative. It does nothing for
/// a program of IBM which is not in another one and has not been called dynamically: see the
/// CANCEL statement in its Language Reference of 6.4. Else the addresses of the program are not
/// good any more, as the interpreter's `cancel` has it.
#[no_mangle]
pub extern "C" fn cbl_cancel(ctx: &mut Ctx, caller: u32, id: i32) {
    let Ok(id) = usize::try_from(id) else { return };
    if ctx.is_of_ibm(id) && !ctx.ways[id].dynamically {
        return;
    }
    ctx.has_no_other(id, "CANCEL");
    ctx.has_one_name(caller, id, "CANCEL", ByName::Own);
    ctx.cancel(caller, id);
}

/// [MF] The same after a CANCEL which found the program `id`, or none if it is negative: then that whose file has the name, if it is there. Of two
/// files with the name no CALL can have found one.
#[no_mangle]
pub unsafe extern "C" fn cbl_cancel_by_file(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, id: i32) {
    if id >= 0 {
        return;
    }
    let name = name_in(ctx, name, len);
    if let Ok(Some(id)) = ctx.found_by_file(caller, &name, true) {
        ctx.has_one_name(caller, id, "CANCEL", ByName::File);
        if ctx.there_by[id].is_some() {
            ctx.cancel(caller, id);
        }
    }
}

/// [MF] The program whose file has the name of a CALL in program `caller` which nothing else has, or -1: from now on it is there by that name.
/// The run ends if several files have it, or if the program is there by its own name (UCA083).
#[no_mangle]
pub unsafe extern "C" fn cbl_find_by_file(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, is_dynamic: bool) -> i32 {
    let name = name_in(ctx, name, len);
    match ctx.found_by_file(caller, &name, is_dynamic) {
        Ok(None) => -1,
        Ok(Some(id)) => {
            ctx.has_one_name(caller, id, "CALL", ByName::File);
            ctx.there_by[id] = Some(ByName::File);
            id as i32
        }
        Err(text) => ctx.fail(&text),
    }
}

/// [MF] Before a CALL in program `caller` of program `id`, whose file has a name ([`Named::ranked_file`]): `by_name` for one by the name of the program, else by a
/// pointer, which finds it by whichever name it is there.
#[no_mangle]
pub extern "C" fn cbl_loaded_as(ctx: &mut Ctx, caller: u32, id: u32, by_name: bool) {
    let id = id as usize;
    if by_name {
        ctx.has_no_other(id, "CALL");
        ctx.has_one_name(caller, id, "CALL", ByName::Own);
    }
    ctx.there_by[id].get_or_insert(ByName::Own);
}

/// [MF] Before CHAIN: `cobaltite test` does not execute it (D3).
#[no_mangle]
pub extern "C" fn cbl_chain_unit_check(ctx: &mut Ctx) {
    if ctx.unit.is_some() {
        let text = cobaltite_runtime::statements::chain_unit_test();
        ctx.fail(&text);
    }
}

/// [MF] Which program the name in an item stands for at CHAIN in program `caller`: the program id, or -1 for a missing
/// program (the phrase of ON EXCEPTION runs, or the run ends). A routine of the library, an entry point and a name of
/// several programs end the run here. `has_phrase`: the CHAIN has ON EXCEPTION or ON OVERFLOW.
///
/// # Safety
///
/// `name` has `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_chain_item(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, is_dynamic: bool, has_phrase: bool) -> i32 {
    let library = ctx.meta.programs[caller as usize].library;
    let raw = bytes(name, len).to_vec();
    let name = ctx.name_as_in_item(bytes(name, len), library, |_| "the name of the program".to_string());
    if !ctx.settles(caller, &Wanted { name: &name, in_capitals: None, by: By::Chain, is_dynamic }, has_phrase) {
        return -1;
    }
    if let Some(id) = ctx.find_program(caller, By::Chain, &name, is_dynamic) {
        return id as i32;
    }
    if let Some(text) = ctx.lacks_routine(caller, &name, "CHAIN") {
        ctx.fail(&text);
    }
    let number = ctx.number_for_letter(caller, &raw, &name, "CHAIN");
    let looked = match &number {
        Some(number) => match ctx.find_program(caller, By::Chain, number, is_dynamic) {
            Some(id) => return id as i32,
            None => number.clone(),
        },
        None => name.clone(),
    };
    let rules = &ctx.meta.programs[caller as usize].rules;
    match programs::find_entry(&ctx.meta.programs, programs::names_for_entries(rules), By::Chain, &looked, is_dynamic) {
        Ok(Some((id, _))) => {
            let text = cobaltite_runtime::statements::chain_entry(&looked, &ctx.meta.programs[id].name);
            ctx.fail(&text);
        }
        Ok(None) => {}
        Err(text) => ctx.fail(&text),
    }
    if number.is_some() {
        if let Some(text) = ctx.lacks_routine(caller, &looked, "CHAIN") {
            ctx.fail(&text);
        }
    }
    ctx.chains_to_no_file(caller, &looked, is_dynamic);
    -1
}

/// [MF] After a literal CHAIN found no program: a routine of the library and the name of a file end the run, else nothing.
///
/// # Safety
///
/// `name` has `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_chain_no_program_check(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64) {
    let library = ctx.meta.programs[caller as usize].library;
    let name = ctx.name_as_in_item(bytes(name, len), library, |_| "the name of the program".to_string());
    if let Some(text) = ctx.lacks_routine(caller, &name, "CHAIN") {
        ctx.fail(&text);
    }
    ctx.chains_to_no_file(caller, &name, true);
}

/// [MF] The end of a CHAIN whose program is not there and which has no ON EXCEPTION.
///
/// # Safety
///
/// `name` has `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_no_chain_program(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64) -> ! {
    let library = ctx.meta.programs[caller as usize].library;
    let name = ctx.name_as_in_item(bytes(name, len), library, |_| "the name of the program".to_string());
    let text = cobaltite_runtime::statements::chain_no_program(&name);
    ctx.fail(&text)
}

/// [MF] Before the values are moved into the new run unit: the target of CHAIN `id` from program `caller` with
/// `count` operands. A target which is the chaining program, a contained program, has RETURNING, another number of
/// parameters, or a parameter whose kind and fixed length are not known, ends the run.
#[no_mangle]
pub extern "C" fn cbl_chain_target(ctx: &mut Ctx, caller: u32, id: u32, count: u64) {
    let target = &ctx.meta.programs[id as usize];
    let name = target.name.clone();
    let parent = target.parent.is_some();
    let parameters = target.parameters.len();
    let returning = target.returning.clone();
    let unknown = (0..count as usize).find_map(|i| match target.parameter_sizes.get(i).copied().flatten() {
        Some(_) => None,
        None => Some(target.parameters.get(i).cloned().unwrap_or_default()),
    });
    if id == caller {
        let text = cobaltite_runtime::statements::chain_self(&name);
        ctx.fail(&text);
    }
    if parent {
        let text = cobaltite_runtime::statements::chain_contained(&name);
        ctx.fail(&text);
    }
    if count as usize != parameters {
        let text = cobaltite_runtime::statements::chain_count(&name, count as usize, parameters);
        ctx.fail(&text);
    }
    if let Some(given) = returning {
        let text = cobaltite_runtime::statements::chain_returning(&name, &given);
        ctx.fail(&text);
    }
    if let Some(parameter) = unknown {
        let text = cobaltite_runtime::statements::chain_unknown_parameter(&parameter, &name);
        ctx.fail(&text);
    }
}

/// [MF] CHAIN from program `caller` to program `id`: cancels all programs and asks `main` to start `id` as the main
/// program of the new run unit, with the `count` values now in the globals `@chainarg` of the compiled program.
///
/// # Safety
///
/// `ptrs` and `lens` have `count` elements.
#[no_mangle]
pub unsafe extern "C" fn cbl_chain(ctx: &mut Ctx, id: u32, count: u64, ptrs: *const *const u8, lens: *const u64) {
    let args: Vec<*const u8> = (0..count as usize).map(|i| *ptrs.add(i)).collect();
    let lens: Vec<u64> = (0..count as usize).map(|i| *lens.add(i)).collect();
    ctx.chain_cancel_all();
    ctx.there_by[id as usize] = Some(ByName::Own);
    ctx.chain_next = Some(crate::ChainNext { program: id as usize, args, lens });
}

/// [MF] The program which `main` starts next after CHAIN: its id, or -1 to end the run. It takes `chain_next`, so that
/// the calls of the new main program go on.
#[no_mangle]
pub extern "C" fn cbl_chain_main(ctx: &mut Ctx) -> i32 {
    match ctx.chain_next.take() {
        Some(next) => {
            ctx.current_args = next.args;
            ctx.current_lens = next.lens;
            ctx.main_program = next.program;
            ctx.last_program = next.program;
            next.program as i32
        }
        None => -1,
    }
}

/// [MF] The pointers and lengths which the main program which `cbl_chain_main` started is called with, and how many.
///
/// # Safety
///
/// `args` and `lens` are where the pointers to their arrays go.
#[no_mangle]
pub unsafe extern "C" fn cbl_chain_arguments(ctx: &mut Ctx, args: *mut *const *const u8, lens: *mut *const u64) -> u64 {
    *args = ctx.current_args.as_ptr();
    *lens = ctx.current_lens.as_ptr();
    ctx.current_args.len() as u64
}

/// [MF] The program which ran last as the main program, whose RETURN-CODE or system area is the end of the run.
#[no_mangle]
pub extern "C" fn cbl_chain_last(ctx: &Ctx) -> i32 {
    ctx.last_program as i32
}
