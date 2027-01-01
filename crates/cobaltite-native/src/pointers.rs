//! Pointers, as the interpreter has them, with `cobaltite_runtime::pointer`: an address is a
//! number which only tells where something is through [`Addresses`], whose positions are
//! addresses of the machine. A piece of storage is a record of a program, an EXTERNAL record or
//! what ALLOCATE gave.

use std::collections::HashMap;
use std::ops::Range;

use cobaltite_runtime::pointer::{self as addresses, Callable, Pointer};
use cobaltite_runtime::programs::By;

use crate::{bytes, bytes_mut, Ctx};

/// Instead of a parameter whose storage is gone, in the arguments of a call.
#[no_mangle]
pub static cbl_gone: u8 = 0;

#[derive(Default)]
pub(crate) struct Storage {
    pub(crate) addresses: addresses::Addresses<Callable>,
    /// What ALLOCATE gave, by where it starts: the storage which is kept for it.
    allocations: HashMap<usize, Box<[u8]>>,
}

impl Storage {
    /// The storage at an address, from there to its end.
    pub(crate) fn storage_at(&self, address: u64, name: &str) -> Result<Range<usize>, String> {
        self.addresses.storage_at(address, name)
    }
}

impl Ctx {
    /// The piece of storage which `at` is in, as the interpreter's `piece`.
    fn piece(&self, at: usize) -> Option<Range<usize>> {
        let storage = &self.storage;
        if let Some(block) = storage.addresses.block_with(at) {
            return Some(block);
        }
        for (&memory, p) in self.memories.iter().zip(&self.meta.programs) {
            let base = memory as usize;
            let Some(i) = p.records.partition_point(|r| base + r.0 as usize <= at).checked_sub(1) else { continue };
            let r = base + p.records[i].0 as usize..base + p.records[i].1 as usize;
            if r.contains(&at) {
                return Some(r);
            }
        }
        let externals = self.meta.programs.iter().flat_map(|p| &p.externals);
        let external = externals.map(|e| self.externals[e.0 as usize] as usize..self.externals[e.0 as usize] as usize + e.2 as usize).find(|r| r.contains(&at));
        // What the first program is called with is not in any of these.
        external.or_else(|| self.parameters.iter().map(|p| p.as_ptr() as usize..p.as_ptr() as usize + p.len()).find(|r| r.contains(&at))).or_else(|| self.mask_with(at))
    }

    /// The storage there is gone, or is to be used for something else: the interpreter's
    /// `forget`. Its marks are gone, of both kinds, and so are parameters which were there.
    pub(crate) fn forget(&mut self, gone: Range<usize>) {
        self.undefined.defines(gone.start as *const u8, gone.len() as u64);
        self.storage.addresses.forget(&gone);
        for &(args, _, count) in self.called_with.iter().flatten() {
            let args = args as *mut *const u8;
            for i in 0..count as usize {
                // SAFETY: the arguments of a call which has not come back.
                unsafe {
                    let arg = args.add(i);
                    if gone.contains(&(*arg as usize)) {
                        *arg = &cbl_gone;
                    }
                }
            }
        }
    }

    /// The memory of a program is not there any more for what it has.
    pub(crate) fn forget_program(&mut self, id: usize) {
        let base = self.memories[id] as usize;
        self.forget(base..base + self.meta.programs[id].size as usize);
    }

    /// What each call has of its own goes when the call comes back.
    pub(crate) fn forget_local(&mut self, id: usize) {
        // Only the first call has it in the memory of the program, see `cbl_activation`.
        let base = match self.activations[id].last().filter(|_| self.active[id] > 1) {
            Some(own) => (own.as_ptr() as usize).wrapping_sub(self.meta.programs[id].own_span().start),
            None => self.memories[id] as usize,
        };
        for (start, end) in self.meta.programs[id].local.clone() {
            self.forget(base + start as usize..base + end as usize);
        }
    }

    /// The address of `at`, which is called `name`, as the interpreter's `address_at`.
    pub(crate) fn address_at(&mut self, at: usize, name: &str) -> Result<u64, String> {
        let Some(piece) = self.piece(at) else { return Err(addresses::no_address(name)) };
        Ok(self.storage.addresses.give(piece.clone()) + (at - piece.start) as u64)
    }

    /// New storage of `size` bytes, as ALLOCATE has it: where it is, how many bytes it has and
    /// its address. `None` if there is no room.
    pub(crate) fn allocate(&mut self, size: cobaltite_runtime::Decimal) -> Option<(*mut u8, usize, u64)> {
        let storage = &mut self.storage;
        let room = storage.addresses.room_for(size)?;
        let (size, kept) = (room.size, room.kept);
        // As the interpreter, which uses its memory again.
        let free = storage.addresses.free.get_mut(&kept);
        let start = match free.filter(|all| !all.is_empty()).map(|all| all.swap_remove(0)) {
            Some(start) => start,
            None => {
                let block = vec![0u8; kept].into_boxed_slice();
                let start = block.as_ptr() as usize;
                storage.allocations.insert(start, block);
                start
            }
        };
        let block = &mut storage.allocations.get_mut(&start).expect("it was allocated")[..size];
        block.fill(0);
        let ptr = block.as_mut_ptr();
        Some((ptr, size, storage.addresses.allocated(start..start + size, room)))
    }

    /// Gives back what was allocated at the address, as the interpreter's `give_back`.
    pub(crate) fn give_back(&mut self, address: u64) -> Option<Range<usize>> {
        let (block, kept) = self.storage.addresses.freed(address)?;
        self.cics.not_task_storage(block.start);
        self.forget(block.clone());
        self.storage.addresses.free.entry(kept).or_default().push(block.start);
        Some(block)
    }

    /// The number `h`, which `cbl_n_decimal` made.
    pub(crate) fn decimal(&self, h: u32) -> cobaltite_runtime::Decimal {
        match self.num(h) {
            crate::Num::Decimal(d) => *d,
            _ => unreachable!("is evaluated as a decimal"),
        }
    }

    pub(crate) fn put(&mut self, ptr: *mut u8, len: u64, is_little: bool, address: u64, name: u32) {
        let pointer = Pointer { is_little, of_program: false };
        self.undefined.defines(ptr, len);
        // SAFETY: the item of a pointer.
        if !pointer.put(unsafe { bytes_mut(ptr, len) }, address) {
            let text = addresses::no_more_addresses(self.text(name));
            self.fail(&text);
        }
    }
}

/// What a pointer has in it.
#[no_mangle]
pub unsafe extern "C" fn cbl_get_address(ptr: *const u8, len: u64, is_little: bool) -> u64 {
    Pointer { is_little, of_program: false }.get(bytes(ptr, len))
}

/// Puts an address in a pointer.
#[no_mangle]
pub extern "C" fn cbl_put_address(ctx: &mut Ctx, ptr: *mut u8, len: u64, is_little: bool, address: u64, name: u32) {
    ctx.put(ptr, len, is_little, address, name);
}

/// The address of what is at `ptr`, which is called `name`.
#[no_mangle]
pub extern "C" fn cbl_address_of(ctx: &mut Ctx, ptr: *const u8, name: u32) -> u64 {
    let name = ctx.text(name).to_string();
    match ctx.address_at(ptr as usize, &name) {
        Ok(address) => address,
        Err(text) => ctx.fail(&text),
    }
}

/// The address of something in a record of `program` was taken, whose start has the address `record`: its binary items, `list` of
/// [`crate::meta::ProgramMeta::numbers_of_records`], are kept, as the interpreter's `note_numbers`.
#[no_mangle]
pub extern "C" fn cbl_note_numbers(ctx: &mut Ctx, program: u32, list: u32, record: u64) {
    let of = (program as usize, list as usize);
    ctx.storage.addresses.note_numbers(record, of, &ctx.meta.programs[of.0].numbers_of_records[of.1]);
}

/// The address of something `offset` bytes into a record which is where a pointer says, with
/// `first` in it: as the interpreter's `address` of it.
#[no_mangle]
pub extern "C" fn cbl_based_address(ctx: &mut Ctx, program: u32, first: u64, offset: u64, name: u32) -> u64 {
    if first != 0 {
        return first + offset;
    }
    let has_gnucobol_pointers = ctx.rules(program).has_gnucobol_pointers();
    addresses::without_address(offset as usize, ctx.text(name), has_gnucobol_pointers).unwrap_or_else(|text| ctx.fail(&text))
}

/// Where a record which is where a pointer says is, as the interpreter's `based`; how many
/// bytes there are from there go to `len`.
#[no_mangle]
pub unsafe extern "C" fn cbl_based(ctx: &mut Ctx, address: u64, name: u32, len: *mut u64) -> *mut u8 {
    match ctx.storage.addresses.storage_at(address, ctx.text(name)) {
        Ok(range) => {
            *len = range.len() as u64;
            range.start as *mut u8
        }
        Err(text) => {
            ctx.not_there(&text);
            *len = 0;
            std::ptr::null_mut()
        }
    }
}

/// The same for a look which passes over a record which is not there: null then, and nothing is told.
///
/// # Safety
/// `len` can be written.
#[no_mangle]
pub unsafe extern "C" fn cbl_based_there(ctx: &mut Ctx, address: u64, name: u32, len: *mut u64) -> *mut u8 {
    let Ok(range) = ctx.storage.addresses.storage_at(address, ctx.text(name)) else { return std::ptr::null_mut() };
    *len = range.len() as u64;
    range.start as *mut u8
}

/// An item goes beyond the storage at the address of its record.
#[no_mangle]
pub extern "C" fn cbl_beyond_address(ctx: &mut Ctx, name: u32, last: u64, all: u64) -> ! {
    let text = addresses::beyond_address(ctx.text(name), last as usize, all as usize);
    ctx.fail(&text)
}

/// A parameter is used whose storage is gone.
#[no_mangle]
pub extern "C" fn cbl_storage_gone(ctx: &mut Ctx, name: u32) -> ! {
    let text = addresses::storage_gone(ctx.text(name));
    ctx.fail(&text)
}

/// SET … UP BY or DOWN BY, with the number in `h`.
#[no_mangle]
pub extern "C" fn cbl_moved_address(ctx: &mut Ctx, address: u64, h: u32) -> u64 {
    let by = ctx.decimal(h);
    addresses::moved_by(address, by)
}

/// SET … UP BY or DOWN BY for Micro Focus, where the pointer has to stay in the record which it
/// points into (HRLHLHPDFC03); `name` is that of the pointer.
#[no_mangle]
pub extern "C" fn cbl_moved_address_within(ctx: &mut Ctx, address: u64, h: u32, name: u32) -> u64 {
    let by = ctx.decimal(h);
    match ctx.storage.addresses.moved_within(address, by, ctx.text(name)) {
        Ok(moved) => moved,
        Err(text) => ctx.fail(&text),
    }
}

/// ALLOCATE of as many bytes as the number in `h`: its address, or 0 if there is no room. The
/// storage, which has only zeros, and how many bytes it has go to `ptr` and `len`.
#[no_mangle]
pub unsafe extern "C" fn cbl_allocate(ctx: &mut Ctx, h: u32, ptr: *mut *mut u8, len: *mut u64) -> u64 {
    let size = ctx.decimal(h);
    let Some((block, size, address)) = ctx.allocate(size) else {
        *ptr = std::ptr::null_mut();
        *len = 0;
        return 0;
    };
    *ptr = block;
    *len = size as u64;
    address
}

/// FREE of what the pointer has.
#[no_mangle]
pub unsafe extern "C" fn cbl_free(ctx: &mut Ctx, program: u32, ptr: *mut u8, len: u64, is_little: bool, name: u32) {
    let address = cbl_get_address(ptr, len, is_little);
    let is_free = ctx.storage.addresses.is_for_free(address);
    let Some((block, kept)) = is_free.then(|| ctx.storage.addresses.freed(address)).flatten() else {
        if ctx.rules(program).has_gnucobol_pointers() {
            return;
        }
        let text = addresses::not_allocated(ctx.text(name));
        ctx.fail(&text)
    };
    // This can be in the storage itself.
    ctx.put(ptr, len, is_little, 0, name);
    ctx.cics.not_task_storage(block.start);
    ctx.forget(block.clone());
    ctx.storage.addresses.free.entry(kept).or_default().push(block.start);
}

/// The storage of a copy which a program was called with is gone.
#[no_mangle]
pub extern "C" fn cbl_forget_copy(ctx: &mut Ctx, ptr: *const u8, len: u64) {
    ctx.forget(ptr as usize..ptr as usize + len as usize);
}

/// SET … TO ENTRY in program `caller` of the program whose name is at `name`: its address, as the
/// interpreter's `address_of_program`. `is_dynamic`: whether the program is loaded for it. Bytes
/// of the name which are no character of the encoding of the source end the run, as `what` says
/// where the name is. `is_item`: whether the name is in an item, not a literal.
#[no_mangle]
pub unsafe extern "C" fn cbl_program_address(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, is_dynamic: bool, what: u32, is_item: bool) -> u64 {
    let raw = bytes(name, len).to_vec();
    let library = ctx.meta.programs[caller as usize].library;
    let mut name = ctx.name_as_in_item(&raw, library, |c| c.text(what).to_string());
    ctx.settles(caller, &cobaltite_runtime::letters::Wanted { name: &name, in_capitals: None, by: By::Entry, is_dynamic }, true);
    let found = ctx.find_program(caller, By::Entry, &name, is_dynamic).map(|id| (id, ctx.meta.programs[id].parent.is_some()));
    if found.is_none() && is_item {
        name = ctx.number_for_letter(caller, &raw, &name, "SET ... TO ENTRY").unwrap_or(name);
    }
    // [MF] An entry point of an ENTRY statement, as the interpreter's `address_of_program`.
    let point = match found {
        Some(_) => None,
        None => cobaltite_runtime::programs::find_entry(&ctx.meta.programs, cobaltite_runtime::programs::names_for_entries(&ctx.meta.programs[caller as usize].rules), By::Entry, &name, is_dynamic).unwrap_or_else(|text| ctx.fail(&text)),
    };
    let point = point.map(|(id, k)| {
        let program = &ctx.meta.programs[id];
        addresses::entry_point((id, k), &program.entries[k], &program.name, ctx.called[id] && !ctx.renew[id])
    });
    let is_described = found.is_none() && ctx.is_described(caller, &name);
    if let Some(text) = ctx.lacks_routine(caller, &name, "SET ... TO ENTRY").filter(|_| found.is_none() && point.is_none()) {
        ctx.fail(&text);
    }
    let pointers = ctx.rules(caller).pointers;
    match addresses::entry(&name, found, point, is_described, cobaltite_description::services::no_call(&name), pointers) {
        Ok(None) => 0,
        Ok(Some(callable)) => {
            if let Callable::Program(id) = callable {
                ctx.called_as(id, is_dynamic);
            }
            ctx.storage.addresses.of_program(callable)
        }
        Err(text) => ctx.fail(&text),
    }
}

/// [MF] ADDRESS OF PROGRAM in program `caller`: the address of the outermost program whose name is at `name`, or 0, as the interpreter's
/// `address_of_outermost` (HRLHLHCLANU045F012). `item`: the name of the item with the name, if `is_item`.
#[no_mangle]
pub unsafe extern "C" fn cbl_outermost_address(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, is_dynamic: bool, item: u32, is_item: bool) -> u64 {
    const STATEMENT: &str = "ADDRESS OF PROGRAM";
    let raw = bytes(name, len).to_vec();
    let library = ctx.meta.programs[caller as usize].library;
    let written = ctx.name_as_in_item(&raw, library, |c| if is_item { format!("the name of the program in {}", c.text(item)) } else { "the name of the program".to_string() });
    let wanted = cobaltite_runtime::letters::Wanted { name: &written, in_capitals: None, by: By::Address, is_dynamic };
    ctx.settles(caller, &wanted, true);
    if let Some(id) = ctx.find_program(caller, By::Address, &written, is_dynamic) {
        ctx.called_as(id, is_dynamic);
        return ctx.storage.addresses.of_program(Callable::Program(id));
    }
    let number = if is_item { ctx.number_for_letter(caller, &raw, &written, STATEMENT) } else { None };
    let name = number.unwrap_or_else(|| written.clone());
    if ctx.is_described(caller, &name) {
        return ctx.storage.addresses.of_program(Callable::Described(name));
    }
    if let Some(text) = ctx.lacks_routine(caller, &name, STATEMENT).or_else(|| cobaltite_description::services::no_address(&name)) {
        ctx.fail(&text);
    }
    // A literal which nothing finds by any reading was told before the run.
    let finds = || {
        let programs = &ctx.meta.programs;
        let all = cobaltite_runtime::letters::findings(programs, &programs[caller as usize].rules, caller as usize, &wanted);
        all.iter().any(|f| *f != cobaltite_runtime::letters::Finding::Nothing)
    };
    if is_item || finds() {
        let text = cobaltite_runtime::programs::not_given(&name, is_item.then(|| ctx.text(item)));
        cobaltite_rules::unspecified::tell(cobaltite_runtime::programs::NOT_GIVEN, text);
    }
    0
}

/// CALL through the pointer at `ptr`, which is called `name`: the program which it has the
/// address of, as the interpreter's `callable`, or -1 for one which is only described, whose name
/// then goes to `called` and `called_len`. [MF] An entry point has the numbers after those of the
/// programs, by its place in `cobaltite_runtime::programs::entry_points`.
#[no_mangle]
pub unsafe extern "C" fn cbl_called(ctx: &mut Ctx, ptr: *const u8, len: u64, is_little: bool, name: u32, called: *mut *const u8, called_len: *mut u64) -> i32 {
    let address = cbl_get_address(ptr, len, is_little);
    let found = match ctx.storage.addresses.called(address, ctx.text(name)) {
        Ok(Callable::Program(id)) => Ok(*id),
        Ok(&Callable::Entry(id, k)) => {
            let all = cobaltite_runtime::programs::entry_points(&ctx.meta.programs);
            Ok(ctx.meta.programs.len() + all.iter().position(|e| *e == (id, k)).expect("it is one of them"))
        }
        Ok(Callable::Unavailable(why)) => unreachable!("`called` refuses it: {why}"),
        Ok(Callable::Described(n)) => Err(n.clone()),
        Err(text) => ctx.fail(&text),
    };
    match found {
        Ok(id) => id as i32,
        Err(n) => {
            // In the encoding of the source, or its EBCDIC characters, as the name in an item, which is how the code
            // after this reads it.
            let encoding = ctx.meta.source_encoding.clone();
            match cobaltite_core::util::encode_with(&n, encoding.as_deref()) {
                Ok(encoded) => ctx.called_name = cobaltite_runtime::charset::from_ascii_bytes(&encoded),
                Err(c) => {
                    let text = format!("not supported: CALL of {n}, as {} has no single sequence of bytes for the character {c} (U+{:04X}) of its name", encoding.as_deref().unwrap_or("UTF-8"), u32::from(c));
                    ctx.fail(&text)
                }
            }
            *called = ctx.called_name.as_ptr();
            *called_len = ctx.called_name.len() as u64;
            -1
        }
    }
}

impl Ctx {
    /// CANCEL in program `caller` of program `id`: its addresses are not good any more, as the
    /// interpreter's `forget_program`.
    pub(crate) fn forget_addresses_of(&mut self, caller: u32, id: usize) {
        let has_gnucobol_pointers = self.rules(caller).has_gnucobol_pointers();
        self.storage.addresses.cancelled(id, has_gnucobol_pointers);
    }
}
