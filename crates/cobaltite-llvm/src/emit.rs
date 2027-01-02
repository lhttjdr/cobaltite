//! Writes the LLVM IR of programs.

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;

use cobaltite_ir::arithmetic::{self, Evaluated, Numbers, Ordered};
use cobaltite_ir::checks::Moment;
use cobaltite_ir::{
    Advance, Area, BlockId, CicsCommand, Closing, Condition, Convention, End, Expression, FileId, Found, Given, Half, Input, NumberCall, NumberFunction, Operand, Operation, Operator,
    Invoked, Part, Passing, Place, Position, Program, Reading, Relation, Returning, Start, Store, TextCall, TextFunction, Unchecked, Unit,
};
use cobaltite_native::{CallMeta, CdMeta, Constant, DataArea, DataMeta, ExternalStart, FileMeta, LettersMeta, ProgramMeta, UnitMeta, NONE, VERSION};
use cobaltite_runtime::files::OpenMode;
use cobaltite_runtime::letters::{self, Finding, Wanted};
use cobaltite_runtime::programs::{several_entries, several_programs, By, Named as _, Way};
use cobaltite_runtime::text::Search;
use cobaltite_rules::Objects;
use cobaltite_runtime::{Class, Decimal, Kind};

use crate::{Error, Tables};

mod cics;
mod described_args;
mod dli;
mod entries;
mod inline;
mod library;
mod markup;
mod mq;
mod opentp1;
mod screens;
mod sql;
mod undefined;
mod unit;

/// The functions of the runtime, as `cobaltite-native` has them.
const DECLARATIONS: &str = "\
declare ptr @cbl_start(ptr, i64)
declare void @cbl_at(ptr, i32)
declare void @cbl_fail(ptr, i32) noreturn
declare void @cbl_run_time_error(ptr, i32) noreturn
declare void @cbl_fail_number(ptr, i32, i64) noreturn
declare void @cbl_stop(ptr, i32, ptr, i64) noreturn
declare i32 @cbl_n_literal(ptr, i32, i64, i64, i32)
declare i32 @cbl_n_item(ptr, i32, i32, ptr, i64, i32)
declare i32 @cbl_n_binary(ptr, i32, i32, i32, i32, i32, i32, i32)
declare i32 @cbl_n_negate(ptr, i32)
declare i32 @cbl_n_decimal(ptr, i32)
declare void @cbl_arithmetic(ptr, i1 zeroext)
declare i32 @cbl_computed(ptr, i32, i1 zeroext)
declare void @cbl_ask(ptr)
declare zeroext i1 @cbl_asked(ptr)
declare void @cbl_store(ptr, i32, i32, ptr, i64, i1 zeroext, i1 zeroext, i32)
declare zeroext i1 @cbl_compute_start(ptr, i1 zeroext)
declare void @cbl_compute_end(ptr, i1 zeroext)
declare i32 @cbl_outcome(ptr)
declare zeroext i1 @cbl_area_kept(ptr)
declare void @cbl_succeed(ptr)
declare i32 @cbl_limited_division(ptr, i32, i32, i32, i32, i1 zeroext, i1 zeroext, ptr, ptr, i1 zeroext)
declare i32 @cbl_whole_quotient(ptr, i32, i32)
declare i32 @cbl_remainder(ptr, i32, i32, i32, i32, i1 zeroext)
declare zeroext i1 @cbl_puts_remainder(ptr, i32)
declare i64 @cbl_occurrence(ptr, i32, i64, i32, i1 zeroext)
declare void @cbl_index_unset(ptr, i32)
declare void @cbl_index_subscript(ptr, i32, i64, i1 zeroext, i32)
declare void @cbl_index_subscript_bits(ptr, i64, i64, i64, i1 zeroext, i32)
declare i64 @cbl_occurrence_or_outside(ptr, i32, i64, i32, ptr)
declare i64 @cbl_beside_table(ptr, i64, i64, i64, ptr)
declare void @cbl_reached(ptr, i64, i64, i64, i64, i32, i32, ptr)
declare i64 @cbl_part(ptr, i32, i32, i64, i64, i1 zeroext, i1 zeroext, i32, ptr)
declare void @cbl_beyond_parameter(ptr, i32, i64, i64) noreturn
declare void @cbl_missing_parameter(ptr, i32) noreturn
declare i64 @cbl_target(ptr, i32, i64)
declare i32 @cbl_order(ptr, i32, i32)
declare i32 @cbl_order_floating(ptr, i32, i32, i1 zeroext)
declare i32 @cbl_compare(ptr, i32, i32, i32, ptr, i64, i32, i32, ptr, i64, i32, i32)
declare zeroext i1 @cbl_may_be_between(ptr, i32, i32, i32, ptr, i64, i32, i32, ptr, i64, i32, i32, i32, i32, i32, ptr, i64, i32, i32, ptr, i64, i32, i32)
declare i32 @cbl_compare_mixed(ptr, i32, i32, i32, ptr, i64, i32, i32, ptr, i64, i32, i32, i32)
declare zeroext i1 @cbl_class(ptr, i32, ptr, i64, i32)
declare void @cbl_half_compared(ptr, i32, ptr, i64)
declare void @cbl_move_from(ptr, i32, i32, ptr, i64, i32)
declare void @cbl_move_rewrites(ptr, i1)
declare void @cbl_copy_fits(ptr, i32, i32, i64, i64)
declare void @cbl_move_to(ptr, i32, ptr, i64, i32)
declare void @cbl_move_to_mf(ptr, i32, ptr, i64, i1, i32)
declare void @cbl_move_to_ibm(ptr, i32, ptr, i64, i32)
declare void @cbl_shares(ptr, i32, i32, i32, ptr, i64, i32, ptr, i64)
declare void @cbl_display_item(ptr, i32, i32, ptr, i64, i32)
declare void @cbl_display_constant(ptr, i32)
declare void @cbl_display_file(ptr, i32, i32, ptr, i1 zeroext, i64)
declare void @cbl_display_end(ptr, i32, i1 zeroext, i1 zeroext)
declare void @cbl_accept(ptr, i32, i32, ptr, i64, i32, i64)
declare void @cbl_accept_file(ptr, i32, i32, ptr, ptr, i64, i32)
declare zeroext i1 @cbl_open(ptr, i32, ptr, i32, i1 zeroext, i32)
declare void @cbl_open_page(ptr, i32, ptr)
declare void @cbl_page(ptr, i32, i32, i32, i32)
declare zeroext i1 @cbl_turns_page(ptr, i32)
declare void @cbl_sort_begin(ptr, ptr, i32, i32, ptr)
declare void @cbl_sort_using(ptr, i32, i32, ptr, i32, ptr)
declare void @cbl_sort_records(ptr, i32, i32)
declare void @cbl_sort_giving(ptr, i32, i32, ptr, ptr, i1 zeroext)
declare void @cbl_sort_declared(ptr, i32, ptr, i1 zeroext)
declare void @cbl_sort_end(ptr, i32, ptr)
declare void @cbl_sort_table(ptr, ptr, i64, i64, i32)
declare void @cbl_release(ptr, i32, ptr, ptr, i64)
declare void @cbl_return_record(ptr, i32, ptr, ptr, i64)
declare i32 @cbl_stop_sort(ptr, ptr, i32, ptr, i1 zeroext)
declare void @cbl_close(ptr, i32, ptr, i32)
declare void @cbl_delete_file(ptr, i32, ptr)
declare i64 @cbl_key_size(ptr, i32, i32, i32, i32)
declare void @cbl_read(ptr, i32, ptr, i32, i32, i1 zeroext, i32, i1 zeroext)
declare void @cbl_free_record_locks(ptr)
declare void @cbl_write_begin(ptr, i32, i32, i32, i1 zeroext, i32, i32)
declare void @cbl_write(ptr, i32, ptr, ptr, i64, i1 zeroext)
declare void @cbl_rewrite(ptr, i32, ptr, ptr, i64, i1 zeroext)
declare void @cbl_delete(ptr, i32, ptr, i1 zeroext)
declare void @cbl_unnamed_key(ptr, i32)
declare void @cbl_start_key(ptr, i32, ptr, i32, i64, i32, i1 zeroext)
declare void @cbl_unlock(ptr, i32, ptr, i1)
declare i32 @cbl_declared(ptr)
declare void @cbl_perform_declarative(ptr, i32, i32, i32)
declare zeroext i1 @cbl_performing(ptr, i32, i32)
declare void @cbl_declaring(ptr, i32)
declare void @cbl_frame_enter(ptr, i32, ptr, ptr, i64, i32)
declare void @cbl_frame_leave(ptr, i32, i32)
declare void @cbl_frame(ptr, i32, ptr, ptr, ptr)
declare void @cbl_print(ptr, i32, ptr, i32, ptr, i64)
declare void @cbl_print_page(ptr, i32, ptr, i1)
declare void @cbl_pause(ptr, i32)
declare void @cbl_initial_cd(ptr, i32, i32, ptr, i1 zeroext)
declare zeroext i1 @cbl_is_new(ptr, i32)
declare void @cbl_receive(ptr, i32, i32, ptr, ptr, i64, i1 zeroext, i1 zeroext)
declare void @cbl_message_count(ptr, i32, i32, ptr)
declare zeroext i1 @cbl_send_advances(ptr)
declare void @cbl_send_lines(ptr, i32)
declare void @cbl_send(ptr, i32, i32, ptr, ptr, i64, i32, ptr, i1 zeroext, i1 zeroext, i1 zeroext)
declare void @cbl_purge(ptr, i32, i32, ptr)
declare void @cbl_switch_paths(ptr, i32, i32, ptr, i1 zeroext, i32)
declare ptr @cbl_performs(ptr, i32)
declare void @cbl_debug(ptr, i32, i32, i32)
declare void @cbl_outside_operand(ptr, i32, i32, ptr, i64)
declare void @cbl_outside(ptr, i32, i32, i32, ptr, i64, i32)
declare void @cbl_choose_argument(ptr, i32, i32)
declare zeroext i1 @cbl_debugs(ptr)
declare void @cbl_performs_end(ptr)
declare void @cbl_save_frame(ptr, ptr, i32)
declare void @cbl_restore_frame(ptr, ptr, i32)
declare void @cbl_count(ptr, i32, i32)
declare void @cbl_observe(ptr, i32, i32, i32, i1)
declare void @cbl_decide(ptr, i32, i32, i1)
declare i32 @cbl_find_program(ptr, i32, ptr, i64, i1, i1, i32, i1)
declare i32 @cbl_letters(ptr, i32, ptr, i64, i32)
declare void @cbl_counts_prototype(ptr, i32, ptr, i64, i32, i1)
declare i32 @cbl_find_entry(ptr, i32, ptr, i64, i1, ptr)
declare void @cbl_entered(ptr, i32, i32)
declare void @cbl_with_1024(ptr, ptr, i64)
declare void @cbl_number_for_letter(ptr, i32, ptr, i64, ptr, ptr)
declare void @cbl_returning_from(ptr, ptr, i64, i32)
declare void @cbl_unit_test(ptr, ptr, i32, ptr, i64)
declare i32 @cbl_unit_is(ptr, ptr, i64)
declare void @cbl_unit_routine(ptr, i32)
declare void @cbl_unit_fail(ptr, i32, ptr, i64, ptr, i64, i32, ptr, i64)
declare void @cbl_unit_fail_z(ptr, i32, ptr, i64, ptr, i64)
declare void @cbl_no_program(ptr, ptr, i64) noreturn
declare void @cbl_chain_unit_check(ptr)
declare i32 @cbl_chain_item(ptr, i32, ptr, i64, i1, i1)
declare void @cbl_chain_no_program_check(ptr, i32, ptr, i64)
declare void @cbl_no_chain_program(ptr, i32, ptr, i64) noreturn
declare void @cbl_chain_target(ptr, i32, i32, i64)
declare void @llvm.memset.p0.i64(ptr, i8, i64, i1)
declare void @cbl_chain(ptr, i32, i64, ptr, ptr)
declare i32 @cbl_chain_main(ptr)
declare i64 @cbl_chain_arguments(ptr, ptr, ptr)
declare i32 @cbl_chain_last(ptr)
declare i64 @cbl_parameters(ptr)
declare ptr @cbl_parameter_addresses(ptr)
declare ptr @cbl_parameter_lengths(ptr)
declare void @cbl_memories(ptr, ptr, ptr, i64)
declare zeroext i1 @cbl_described(ptr, i32, ptr, i64, i32, i32)
declare void @cbl_described_call(ptr, i32, ptr, ptr, i64, ptr, ptr, i64, ptr, i64, i32)
declare void @cbl_described_given(ptr, ptr, i64, i32, i32)
declare void @cbl_calls(ptr, i32, i1)
declare void @cbl_called_again(ptr, i32)
declare void @cbl_activates(ptr, i32, i32)
declare void @cbl_code_given(ptr, i32)
declare void @cbl_code_of_function(ptr, i32, ptr, i64, i32, i32, ptr, i64, i32)
declare i1 @cbl_enter(ptr, i32)
declare ptr @cbl_activation(ptr, i32, ptr, ptr)
declare ptr @cbl_local(ptr, i32, ptr)
declare void @cbl_any_length(ptr, i32, ptr, i64, i1 zeroext, i64)
declare void @cbl_came_back(ptr, i32)
declare void @cbl_leave(ptr, i32)
declare void @cbl_reverse(ptr, i64)
declare i64 @cbl_get_address(ptr, i64, i1 zeroext)
declare void @cbl_put_address(ptr, ptr, i64, i1 zeroext, i64, i32)
declare i64 @cbl_address_of(ptr, ptr, i32)
declare i64 @cbl_based_address(ptr, i32, i64, i64, i32)
declare void @cbl_note_numbers(ptr, i32, i32, i64)
declare ptr @cbl_based(ptr, i64, i32, ptr)
declare ptr @cbl_based_there(ptr, i64, i32, ptr)
declare void @cbl_beyond_address(ptr, i32, i64, i64) noreturn
declare void @cbl_storage_gone(ptr, i32) noreturn
declare i64 @cbl_moved_address(ptr, i64, i32)
declare i64 @cbl_moved_address_within(ptr, i64, i32, i32)
declare i64 @cbl_allocate(ptr, i32, ptr, ptr)
declare void @cbl_free(ptr, i32, ptr, i64, i1 zeroext, i32)
declare void @cbl_forget_copy(ptr, ptr, i64)
declare ptr @cbl_object_data(ptr, i32)
declare i32 @cbl_object_file(ptr, i32, i32)
declare void @cbl_set_object(ptr, ptr, i64, i32, ptr, i64, i32, i32)
declare void @cbl_set_class(ptr, ptr, i64, i32)
declare zeroext i1 @cbl_same(ptr, ptr, i64, i32, ptr, i64, i32)
declare i32 @cbl_invoke(ptr, i32, i32, ptr, i64, i32, ptr, i64, i1 zeroext, i32, ptr, i64, ptr, i64, i32, i32)
declare i64 @cbl_left_arguments(ptr, ptr, ptr)
declare void @cbl_sort_answer(ptr, ptr)
declare void @cbl_iterate_answer(ptr, ptr, i64)
declare void @cbl_ask_answer(ptr, ptr, i64)
declare void @cbl_self(ptr, ptr, i64, ptr, i64)
declare void @cbl_method_back(ptr)
declare zeroext i1 @cbl_extension(ptr, ptr, i64, i1 zeroext, i1 zeroext)
@cbl_gone = external global i8
declare void @cbl_caller(ptr, i32)
declare void @cbl_caller_back(ptr)
declare void @cbl_call_copies(ptr, ptr, i64)
declare i1 @cbl_parameter_copy(ptr, i32)
declare void @cbl_note_kept_copy(ptr, i32, i32, i1)
declare i1 @cbl_kept_copy(ptr, i32, i32)
declare void @cbl_cancel(ptr, i32, i32)
declare void @cbl_cancel_by_file(ptr, i32, ptr, i64, i32)
declare i32 @cbl_find_by_file(ptr, i32, ptr, i64, i1)
declare void @cbl_loaded_as(ptr, i32, i32, i1)
declare void @cbl_close_files(ptr, i32)
declare i64 @cbl_program_address(ptr, i32, ptr, i64, i1, i32, i1)
declare i64 @cbl_outermost_address(ptr, i32, ptr, i64, i1, i32, i1)
declare i32 @cbl_called(ptr, ptr, i64, i1, i32, ptr, ptr)
declare void @cbl_perform(ptr, i32, i32, i32)
declare void @cbl_perform_again(ptr, i32, i32, i32)
declare i32 @cbl_return(ptr, i32, i32)
declare zeroext i1 @cbl_string_start(ptr, i1 zeroext, i64, i32, ptr, i64, i32)
declare zeroext i1 @cbl_string_item(ptr, i32, i32, ptr, i64, i32, i32, ptr, i64, ptr, i64, i32, i1 zeroext)
declare void @cbl_string_pointer(ptr, i32, ptr, i64, i32)
declare zeroext i1 @cbl_unstring_start(ptr, i1 zeroext, i32, i32, ptr, i64, i32, ptr, i64, i32, i32)
declare void @cbl_unstring_delimiter(ptr, i32, i32, ptr, i64, i1 zeroext)
declare void @cbl_unstring_again(ptr, i32, i32, ptr, i64)
declare zeroext i1 @cbl_unstring_more(ptr)
declare void @cbl_unstring_field(ptr, i32, i32, ptr, i64, i32)
declare void @cbl_unstring_end(ptr)
declare void @cbl_unstring_count(ptr, i32, i32, ptr, i64, i32)
declare void @cbl_inspect_start(ptr, i32, ptr, i64, i32)
declare void @cbl_inspect_start_text(ptr, i1, i32, i32, ptr, i64)
declare void @cbl_inspect_operand(ptr, i32, i32, i32, ptr, i64)
declare void @cbl_inspect_phrase(ptr, i32)
declare void @cbl_inspect_search(ptr, i32, i1 zeroext)
declare void @cbl_inspect_tallied(ptr, i32, i32, ptr, i64, i32)
declare void @cbl_inspect_put(ptr, i1 zeroext, i32, ptr, i64, i32)
declare zeroext i1 @cbl_switch(ptr, i32)
declare void @cbl_set_switch(ptr, i32, i1 zeroext)
declare void @cbl_accept_clock(ptr, i32, i32, ptr, i64)
declare zeroext i1 @cbl_characters(ptr, ptr, i64, i32)
declare zeroext i1 @cbl_like(ptr, i32, i32, ptr, i64, i32, i32, ptr, i64, i32)
declare i64 @cbl_occurrences(ptr, i32, i64, i64, i1 zeroext, i32)
declare void @cbl_fill(ptr, ptr, i64, i64, ptr, i64)
declare void @cbl_call_begin(ptr)
declare void @cbl_call_number(ptr, i32)
declare void @cbl_call_text(ptr, i32, i32, i32, ptr, i64)
declare void @cbl_call_currency(ptr, i32)
declare void @cbl_call_integer(ptr, i32)
declare void @cbl_call_seconds(ptr, i32)
declare void @cbl_every_begin(ptr)
declare void @cbl_every_table(ptr, i32, i64, i64, i1 zeroext, i64, i32)
declare void @cbl_every_texts(ptr, ptr, i64, i64, i64, i32)
declare void @cbl_every_numbers(ptr, i32, i32, ptr, i64, i64, i64, i32)
declare i32 @cbl_text_function(ptr, i32, i32)
declare void @cbl_shown_begin(ptr)
declare void @cbl_shown_again(ptr)
declare void @cbl_call_shown(ptr)
declare void @cbl_every_shown(ptr, i32, i32, ptr, i64, i64, i64, i32)
declare i32 @cbl_shown_argument(ptr, i32, i1)
declare i32 @cbl_as_stored(ptr, i32, ptr, i64)
declare void @cbl_result_part(ptr, i32, i32, i32, i64, i1 zeroext, i32)
declare void @cbl_display_result(ptr, i32)
declare i32 @cbl_number_function(ptr, i32, i32, i32)
declare i32 @cbl_n_from(ptr, i32, i32)
declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)
declare void @llvm.memmove.p0.p0.i64(ptr, ptr, i64, i1)
";

/// A pair which an operation asks when the turn of a receiver comes: the text with the name of the statement, and the pointer and the
/// length of the first operand, once it was found.
type LateShares = (u32, cobaltite_ir::shared::Pair, Option<FirstOfPair>);

/// The operands of `CHAIN USING`, and how they are moved.
type ChainUsing<'a> = (&'a [cobaltite_ir::Argument], &'a cobaltite_ir::ChainMoves);

/// Where the first operand of such a pair is.
#[derive(Clone)]
enum FirstOfPair {
    At(String, String),
    /// Two variables with the pointer and the length, which is 0 if the operand was not there.
    IfThere(String, String),
}

/// Whether a place can be found in any case: it is no parameter and not where a pointer says, and no number tells where it is.
fn is_always_there(p: &Place) -> bool {
    let is_storage = matches!(p.area, Area::Own | Area::Outer(_) | Area::External(_));
    is_storage && p.subscripts.is_empty() && p.cut.is_none() && p.slides.is_none() && p.part.is_none()
}

/// Where a place is, once it was found.
struct Address {
    ptr: String,
    len: String,
    /// Where it starts in its area.
    offset: String,
    /// For a parameter: how many bytes the program was called with.
    known: Option<String>,
    /// The length does not change.
    fixed: Option<usize>,
}

impl Address {
    fn none() -> Address {
        Address { ptr: "null".into(), len: "0".into(), offset: "0".into(), known: None, fixed: Some(0) }
    }
}

pub(crate) struct Gen<'a> {
    programs: &'a [Program],
    sources: &'a [String],
    /// The first program starts the run, so that what cannot be first is refused.
    pub first_starts: bool,
    pub errors: Vec<Error>,
    pub(crate) t: Tables,
    globals: String,
    functions: String,
    /// Of the function which is written.
    body: String,
    allocas: String,
    next: usize,
    program: usize,
    position: Position,
    /// The index in [`cobaltite_native::Meta::files`] of each file of each program which has it.
    files: HashMap<(usize, FileId), u32>,
    /// The index in [`cobaltite_native::Meta::declaratives`] of the declaratives of each file
    /// of each program which has some.
    declaratives: HashMap<(usize, FileId), u32>,
    /// Programs which can be made anew, as they are INITIAL or in one which is.
    renewed: Vec<bool>,
    /// There is a CANCEL, or a CHAIN: any program can be made anew.
    cancels: bool,
    /// [MF] Some block ends with CHAIN: `main` starts the next main program in a loop, and a CALL can make the programs leave.
    has_chain: bool,
    /// There is LINK or XCTL of CICS: any program can be made anew in a link level, and the
    /// programs which called one can leave, see `cobaltite_native::cics`. Or START: another
    /// program can start a task, at link level 0.
    levels: bool,
    /// The programs which called one can leave, for LINK, XCTL and RETURN, or for an abend
    /// which goes to the label of HANDLE ABEND of a program which called it, or for RETURN and
    /// STOP RUN when another task comes after this one.
    unwinds: bool,
    /// There is START of CICS: STOP RUN ends the task, and the next one can start.
    starts: bool,
    /// The labels of HANDLE of the program whose function is written: a command or a call can
    /// give the runtime's number of one, see `cobaltite_native::cics::cbl_cics`.
    labels: BTreeSet<BlockId>,
    /// A program has pointers, so that the runtime has to know when storage is gone.
    pointers: bool,
    /// The paragraphs of each program whose GO TO ALTER can change.
    alters: Vec<Vec<usize>>,
    /// The segment of the block whose end is emitted, see [`Rules::renews_segments`].
    segment: Option<u8>,
    /// The paragraphs whose GO TO is in each independent segment which is renewed.
    altered_in: HashMap<u8, Vec<usize>>,
    /// The ways into a segment from another one, which reset what ALTER did there first.
    entries: BTreeSet<(Option<u8>, BlockId)>,
    /// [MF] The entry point which the next call of a program is for, see `entries.rs`.
    entry_called: Option<usize>,
    /// The program or entry point which the next `call_found_to` calls is that of a literal: the CALL always calls it.
    calls_literal: bool,
    /// Where the item after RETURNING of an INVOKE is, and how many bytes it has, for the next [`Gen::call_found_to`]: found
    /// before the object of the method became the current one.
    returning_at: Option<(String, String, Option<String>)>,
    /// [MF] Whether a program checks the object which RETURNING gave a reference: `@returned_at` then has where it is.
    checks_returned: bool,
    /// For each EXTERNAL record of each program, which of those of all programs it is: the
    /// global `@x` with that number.
    externals: Vec<Vec<usize>>,
    /// For each program, the first block and the last procedure of each of its declaratives
    /// which programs in it perform. The function of the program performs one of them when it
    /// is called with its number.
    outer_declaratives: Vec<Vec<(BlockId, usize)>>,
    /// How many EXTERNAL records all programs have.
    external_count: usize,
    /// The runtime knows what each call of a program which has not come back was called with
    /// (`cbl_frame_enter`): for pointers, and for the parameters of programs around others.
    frames: bool,
    /// The files of the program whose function is written which have items that are found
    /// when they are used, each with a function `@loc<program>.<file>` for that.
    locators: BTreeSet<FileId>,
    /// The EXEC SQL statements of that program, each with a function `@sql<n>` which finds
    /// where its places are when the runtime uses them: its number in the metadata and its places.
    sql_locators: Vec<(usize, Vec<Place>)>,
    /// [MF] See `if_flagged`.
    flags: std::collections::HashMap<usize, Vec<std::ops::Range<usize>>>,
    cics_locators: Vec<(usize, Vec<cics::Entry>)>,
    dli_locators: Vec<(usize, Vec<cics::Entry>)>,
    screen_locators: Vec<(usize, Vec<cics::Entry>)>,
    /// JSON and XML GENERATE and PARSE, whose functions also get the numbers of occurrences.
    markup_locators: Vec<(usize, Vec<cics::Entry>)>,
    /// Each XML PARSE by its number in the metadata, as its start and its events use it.
    xml_statements: HashMap<*const cobaltite_ir::ParseXml, usize>,
    /// The place whose first subscripts are the numbers of occurrences which the function of a
    /// statement of JSON or XML gets.
    given_numbers: Option<*const Place>,
    /// The place whose subscripts were evaluated before, and the occurrences, from 0, which they named, and after them the offset of its
    /// part, in bytes: see `place_held`. The last is where a subscript which left its table is noted, if it is still to be looked at.
    held: Option<(*const Place, Vec<String>, Option<String>)>,
    /// Whether the code follows what is not known after a statement of SQL: `cobaltite_ir::unknown::can_arise`.
    follows_not_known: bool,
    /// The pairs of the next operation which it asks when the turn of a receiver comes.
    late_shares: Vec<LateShares>,
    /// Where the code goes on if a place is not there, while the operands of a pair are looked for (`if_there`). Else that is the end.
    absent: Option<String>,
    /// Reading the index of a subscript whose warning the subscript tells itself (T1350).
    quiet_index: usize,
    /// Whether arithmetic of binary integers is in the code: see `inline`.
    inlines: bool,
    /// Between `cbl_arithmetic` and `cbl_computed`: the runtime may have had a fault.
    in_arithmetic: bool,
}

/// The label of a way into the block `to`, in an independent segment, from `from`.
fn entry_label(from: Option<u8>, to: BlockId) -> String {
    match from {
        Some(s) => format!("into{to}.{s}"),
        None => format!("into{to}"),
    }
}

fn numbers(n: Numbers) -> u32 {
    match n {
        Numbers::Forty => cobaltite_native::FORTY,
        Numbers::Exact => cobaltite_native::EXACT,
        Numbers::Float => cobaltite_native::FLOAT,
        Numbers::Decimal => cobaltite_native::DECIMAL,
    }
}

/// An LLVM string constant of these bytes.
fn llvm_bytes(bytes: &[u8]) -> String {
    let mut out = String::from("c\"");
    for &b in bytes {
        if (b' '..=b'~').contains(&b) && b != b'"' && b != b'\\' {
            out.push(b as char);
        } else {
            let _ = write!(out, "\\{b:02X}");
        }
    }
    out.push('"');
    out
}

/// The parts of a CALL by a literal.
struct Named<'a> {
    arguments: &'a [cobaltite_ir::Argument],
    returning: Option<&'a Returning>,
    convention: Convention,
    then: BlockId,
    otherwise: Option<BlockId>,
}

impl<'a> Gen<'a> {
    pub fn new(programs: &'a [Program], sources: &'a [String]) -> Gen<'a> {
        let renewed = (0..programs.len()).map(|i| (0..programs.len()).any(|a| programs[a].is_initial && is_within(programs, i, a))).collect();
        let has_chain = programs.iter().flat_map(|p| &p.blocks).any(|b| matches!(b.end, End::Chain { .. }));
        let pointers = programs.iter().any(|p| p.uses_pointers || p.holds_host_variables || !p.based.is_empty());
        let has_cics = |commands: &[CicsCommand]| programs.iter().flat_map(|p| &p.blocks).any(|b| matches!(&b.end, End::Cics { command, .. } if commands.contains(&command.command)));
        Gen {
            programs,
            sources,
            first_starts: true,
            errors: Vec::new(),
            t: Tables::of_sources(sources),
            globals: String::new(),
            functions: String::new(),
            body: String::new(),
            allocas: String::new(),
            next: 0,
            program: 0,
            position: Position::default(),
            files: HashMap::new(),
            declaratives: HashMap::new(),
            renewed,
            cancels: has_chain || programs.iter().flat_map(|p| &p.blocks).flat_map(|b| &b.operations).any(|(o, _)| matches!(o, Operation::Cancel { .. })),
            has_chain,
            // SEND PAGE: the chain request of CSPG starts a transaction, as START does.
            levels: has_cics(&[CicsCommand::Link, CicsCommand::Xctl, CicsCommand::Start, CicsCommand::SendPage]),
            unwinds: has_chain || has_cics(&[CicsCommand::Link, CicsCommand::Xctl, CicsCommand::HandleAbend, CicsCommand::Start, CicsCommand::SendPage]),
            starts: has_cics(&[CicsCommand::Start, CicsCommand::SendPage]),
            labels: BTreeSet::new(),
            pointers,
            frames: pointers || programs.iter().any(|p| p.parent.is_some()),
            alters: programs.iter().map(altered_paragraphs).collect(),
            segment: None,
            altered_in: HashMap::new(),
            entries: BTreeSet::new(),
            entry_called: None,
            calls_literal: false,
            returning_at: None,
            checks_returned: programs.iter().flat_map(|p| &p.blocks).flat_map(|b| &b.operations).any(|(o, _)| matches!(o, Operation::SetObject { returned: true, .. })),
            externals: Vec::new(),
            outer_declaratives: vec![Vec::new(); programs.len()],
            external_count: 0,
            locators: BTreeSet::new(),
            sql_locators: Vec::new(),
            flags: Default::default(),
            cics_locators: Vec::new(),
            dli_locators: Vec::new(),
            screen_locators: Vec::new(),
            markup_locators: Vec::new(),
            xml_statements: HashMap::new(),
            given_numbers: None,
            held: None,
            follows_not_known: cobaltite_ir::unknown::can_arise(programs),
            late_shares: Vec::new(),
            absent: None,
            quiet_index: 0,
            inlines: inline::inlines(programs),
            in_arithmetic: false,
        }
    }

    fn refuse(&mut self, what: impl std::fmt::Display) {
        let position = self.position.clone().in_file(&self.sources[self.program]);
        let e = Error { position, text: format!("not supported when compiling: {what}") };
        if !self.errors.contains(&e) {
            self.errors.push(e);
        }
    }

    fn value(&mut self) -> String {
        self.next += 1;
        format!("%v{}", self.next)
    }

    fn label(&mut self) -> String {
        self.next += 1;
        format!("l{}", self.next)
    }

    fn line(&mut self, text: impl AsRef<str>) {
        self.body.push_str("  ");
        self.body.push_str(text.as_ref());
        self.body.push('\n');
    }

    fn start(&mut self, label: &str) {
        let _ = writeln!(self.body, "{label}:");
    }

    fn alloca(&mut self, ty: &str) -> String {
        let v = self.value();
        let _ = writeln!(self.allocas, "  {v} = alloca {ty}, align 8");
        v
    }

    /// A place is not there: the end, which this function of the runtime tells, or on to the next pair.
    fn not_there(&mut self, end: &str) {
        match self.absent.clone() {
            Some(on) => self.line(format!("br label %{on}")),
            None => {
                self.line(format!("call void {end}"));
                self.line("unreachable");
            }
        }
    }

    /// A call which gives a value.
    fn call(&mut self, ty: &str, f: &str, args: &str) -> String {
        let v = self.value();
        self.line(format!("{v} = call {ty} @{f}({args})"));
        v
    }

    fn text(&mut self, t: &str) -> u32 {
        self.t.text(t)
    }

    fn fail(&mut self, text: &str) {
        let i = self.text(text);
        self.line(format!("call void @cbl_fail(ptr %ctx, i32 {i})"));
        self.line("unreachable");
    }

    /// The same for a text which is that of a run-time error of the program, not a refusal or a limit (design/exit-status.md).
    fn run_time_error(&mut self, text: &str) {
        let i = self.text(text);
        self.line(format!("call void @cbl_run_time_error(ptr %ctx, i32 {i})"));
        self.line("unreachable");
    }

    /// The characters of the name of a program which a literal gives, read in the encoding of the
    /// source as `Program::name_of_bytes` and the interpreter read it, without the spaces and NULs
    /// around it, and those bytes. Bytes which are no character of it give the text with which the
    /// run ends there, as in the interpreter.
    fn literal_name<'b>(&self, bytes: &'b [u8]) -> Result<(String, &'b [u8]), String> {
        let is_around = |b: &u8| *b == b' ' || *b == 0;
        let start = bytes.iter().position(|b| !is_around(b)).unwrap_or(bytes.len());
        let end = bytes.iter().rposition(|b| !is_around(b)).map_or(start, |e| e + 1);
        match self.programs[self.program].called_name(bytes) {
            Ok(name) => Ok((name, &bytes[start..end])),
            Err(e) => Err(format!("not supported: the name of the program: {e}, the encoding in which the source is read")),
        }
    }

    /// A name of a program which the runtime takes as it takes one in an item: in the characters
    /// of the program, which are EBCDIC with CHARSET"EBCDIC" (the IR has it in ASCII). With its length. The byte of a literal which is
    /// the number of a routine goes there as the text X"91": it is no character, which could be converted, and in an item it is the letter j.
    fn name_global(&mut self, name: &[u8]) -> (String, String) {
        let p = &self.programs[self.program];
        if !p.ebcdic {
            return (self.bytes_global(name), name.len().to_string());
        }
        let number = p.called_name(name).ok().filter(|n| n.starts_with("X\""));
        let name = number.as_ref().map_or(name, |n| n.as_bytes());
        let ebcdic: Vec<u8> = name.iter().map(|b| cobaltite_runtime::charset::to_ebcdic(*b)).collect();
        (self.bytes_global(&ebcdic), ebcdic.len().to_string())
    }

    fn bytes_global(&mut self, bytes: &[u8]) -> String {
        self.next += 1;
        let name = format!("@c{}.{}", self.program, self.next);
        let _ = writeln!(self.globals, "{name} = private unnamed_addr constant [{} x i8] {}", bytes.len(), llvm_bytes(bytes));
        name
    }

    fn rules(&self) -> &cobaltite_ir::Rules {
        &self.programs[self.program].rules
    }

    fn outer(&self, up: usize) -> usize {
        (0..up).fold(self.program, |i, _| self.programs[i].parent.expect("there are as many"))
    }

    /// [MF] Whether the data of a program is that of each object, as the interpreter's
    /// `is_object_data`: of OBJECT, and of CLASS-OBJECT, which the class object has.
    fn is_object_data(&self, id: usize) -> bool {
        match self.programs[id].unit {
            Unit::Object => true,
            Unit::Factory => self.programs[id].rules.objects == Objects::MicroFocus,
            _ => false,
        }
    }

    // -- all programs ------------------------------------------------------------

    pub fn all(&mut self) {
        let programs = self.programs;
        if programs.is_empty() {
            return;
        }
        if self.first_starts && !matches!(programs[0].unit, Unit::Program) {
            self.refuse(format_args!("{} is not a program, and a run starts with the first program", programs[0].name));
        }
        for (program, position, text) in cobaltite_ir::undefined::refused_calls(programs).into_iter().chain(cobaltite_ir::untold_arguments(programs)).chain(cobaltite_ir::externals::refused_records(programs)) {
            let (before, at) = (self.program, self.position.clone());
            (self.program, self.position) = (program, position);
            self.refuse(text);
            (self.program, self.position) = (before, at);
        }
        // [MF] The call conventions of a CALL and of what it calls (HRLHLHPDF804, HHMXCHMIXL19).
        for (program, position, text) in cobaltite_ir::refused_calls(programs, &cobaltite_native::refused_with_1024, &|p, name| cobaltite_native::can_answer(p.library, p.oracle.is_some(), name), &cobaltite_native::is_routine) {
            let (before, at) = (self.program, self.position.clone());
            (self.program, self.position) = (program, position);
            self.refuse(text);
            (self.program, self.position) = (before, at);
        }
        // [MF] CHAIN in a run with CICS, EXTERNAL data or files, or EXEC SQL (D2).
        for (program, position, text) in cobaltite_ir::chains::refused(programs) {
            let (before, at) = (self.program, self.position.clone());
            (self.program, self.position) = (program, position);
            self.refuse(text.strip_prefix("not supported: ").unwrap_or(&text));
            (self.program, self.position) = (before, at);
        }
        if self.levels && self.has_chain {
            self.refuse("CHAIN in a program for CICS");
        }
        if let Some(r) = programs[0].returned_by_header().filter(|_| self.first_starts) {
            self.refuse(format_args!("{} gives back {r} with RETURNING, so it has to be called by another program", programs[0].name));
        }
        if let Some(p) = programs[0].any_lengths.first().filter(|_| self.first_starts) {
            let name = programs[0].parameter_name(p.number);
            self.refuse(format_args!("{} has the parameter {name} with ANY LENGTH, so it has to be called by another program (HRLHLHPDF403)", programs[0].name));
        }
        // [MF] The status which GOBACK of the first program cannot give (HRLHLHPDFC06, UCA041).
        let starts = self.first_starts;
        for e in programs[0].as_first.refused.iter().filter(|_| starts) {
            let (before, at) = (self.program, self.position.clone());
            (self.program, self.position) = (0, e.position.clone());
            self.refuse(e.text.strip_prefix("not supported: ").unwrap_or(&e.text));
            (self.program, self.position) = (before, at);
        }
        // [MF] NOPARAMCOUNTCHECK (HRCDRHCDIR51): a call with fewer arguments, and a main program whose parameters get no
        // storage, which the interpreter refuses when they happen, are not checked by compiled code, so such a program
        // with parameters is refused.
        for (i, p) in programs.iter().enumerate().filter(|(_, p)| !p.checks_parameter_count && !(p.parameters.is_empty() && p.entry_parameters.is_empty())) {
            let before = self.program;
            self.program = i;
            self.refuse(format_args!("{} with NOPARAMCOUNTCHECK and parameters, as compiled code does not check the number of arguments of a call (HRCDRHCDIR51)", p.name));
            self.program = before;
        }
        // [MF] Bit data items (HRLHLHPDF40Q, HRLHLHPDF40V): compiled code has no places which are bits.
        for (i, p) in programs.iter().enumerate() {
            for (position, what) in &p.bit_items {
                let (before, at) = (self.program, self.position.clone());
                (self.program, self.position) = (i, position.clone());
                self.refuse(what);
                (self.program, self.position) = (before, at);
            }
        }
        // [MF] COMP without a value (HRCDRHCDIR1Z): the interpreter refuses a store of a number which does not fit a binary
        // item when it happens; compiled code does not check it.
        for (i, p) in programs.iter().enumerate().filter(|(_, p)| p.comp_overflow_undefined) {
            let before = self.program;
            self.program = i;
            self.refuse(format_args!("{} with the directive COMP without a value, as compiled code does not refuse a store of a number which does not fit a binary item (HRCDRHCDIR1Z)", p.name));
            self.program = before;
        }
        // [MF] STICKY-LINKAGE"2", or "1" with an ENTRY (HRCDRHCDIR6S): a link kept from a call which passed a copy BY CONTENT is to what was made
        // for that call; the interpreter refuses the call which would use it, compiled code would read the old copy.
        for (i, value) in cobaltite_ir::programs::keep_links_to_copies(&programs.iter().collect::<Vec<_>>()) {
            let before = std::mem::replace(&mut self.program, i);
            self.refuse(format_args!("{} with STICKY-LINKAGE\"{value}\" which is called with copies (BY CONTENT or of literals), as compiled code does not refuse a link kept to such a copy (HRCDRHCDIR6S)", programs[i].name));
            self.program = before;
        }
        // The names which items give at run time are read in it, as in the interpreter.
        self.t.meta.source_encoding = programs[0].source_encoding.clone();
        if programs.iter().any(|p| p.source_encoding != programs[0].source_encoding) {
            self.refuse("programs whose sources are read in different encodings, as the names which items give at run time are read in one");
        }
        let records = self.external_records();
        self.external_count = records.len();
        let described = self.described_data();
        let files = self.external_files();
        for (i, p) in programs.iter().enumerate() {
            let start_of = |e: &cobaltite_ir::External| ExternalStart { first: e.first, nulls: e.nulls.iter().map(|&(at, size)| (at as u64, size as u64)).collect() };
            let externals = p.externals.iter().zip(&self.externals[i]).map(|(e, &g)| (g as u32, e.name.clone(), e.size as u64, start_of(e))).collect();
            let external_files = files.iter().enumerate().flat_map(|(g, members)| members.iter().enumerate().filter(|(_, m)| m.0 == i).map(move |(m, _)| (g as u32, m as u32))).collect();
            let cds = p.communications.iter().map(|c| CdMeta { name: c.name.clone(), direction: c.direction, position: self.t.position(&c.position, &self.sources[i]) }).collect();
            let data = if described[i] { self.data(i) } else { Vec::new() };
            let cics = self.program_cics(i);
            // [MF] For the system exception handler of the class library, which ends the run.
            let return_code = match p.rules.objects == Objects::MicroFocus {
                true => self.fixed(i, &p.return_code).map(|(of, at)| (of as u32, at as u64, p.return_code.size as u64, self.t.kind(&p.return_code.kind))),
                false => None,
            };
            self.t.meta.programs.push(ProgramMeta {
                name_mapping: Some(p.name_mapping),
                cds,
                parameters: p.parameters.clone(),
                parameter_sizes: (0..p.parameters.len())
                    .map(|n| p.chain_parameter_size(n).map(|n| n as u64))
                    .collect(),
                returning: p.returned_by_header().map(str::to_string),
                eib_parameters: p.eib_parameters.clone(),
                by_value: p.by_value.iter().map(Option::is_some).collect(),
                command_line_linkage: p.command_line_linkage,
                data,
                externals,
                external_files,
                external_shares: Vec::new(),
                name: p.name.clone(),
                name_in_capitals: p.name_in_capitals.clone(),
                file_name: p.file_name.clone(),
                file_without_id: p.file_without_id.clone(),
                name_without_as: p.name_without_as.clone(),
                rules: p.rules,
                library: p.library,
                is_oracle: p.oracle.is_some(),
                unspecified: p.unspecified.clone(),
                windows: p.windows,
                native_floating_point: p.native_floating_point,
                converts_file_status: p.converts_file_status,
                configuration_edition: p.configuration_edition,
                comma_is_point: p.comma_is_point,
                first_value_untold: p.first_value_untold,
                unused_half: p.unused_half,
                ebcdic: p.ebcdic,
                collation: p.collation.as_deref().cloned(),
                parent: p.parent.map(|p| p as u32),
                source: p.source as u32,
                is_common: p.is_common,
                is_seen_inside: p.is_seen_inside,
                is_initial: p.is_initial,
                is_recursive: p.is_recursive,
                has_pointers: p.uses_pointers || !p.based.is_empty(),
                local: p.local.iter().map(|r| (r.start as u64, r.end as u64)).collect(),
                unset: p.unset.iter().map(|r| (r.start as u64, r.end as u64)).collect(),
                frames: p.frames.iter().map(|f| f.iter().map(|r| (r.start as u64, r.end as u64)).collect()).collect(),
                buckets: p.buckets.clone(),
                entries: p.entries.iter().map(|e| e.name.clone()).collect(),
                size: p.memory.len() as u64,
                records: p.records.iter().map(|r| (r.start as u64, r.end as u64)).collect(),
                numbers_of_records: p.numbers_of_records.iter().map(|r| r.numbers.clone()).collect(),
                cics,
                return_code,
                alters: self.alters[i].len() as u32,
                unit: unit_meta(p),
            });
            self.check_program(i, p);
        }
        // The first has no declaratives.
        self.t.meta.declaratives.push(Vec::new());
        for (i, p) in programs.iter().enumerate() {
            for (id, f) in p.files.iter().enumerate() {
                if !f.declaratives.is_empty() {
                    let modes = f.declaratives.iter().map(|d| (d.mode.map_or(cobaltite_native::ANY_MODE, mode_number), d.outer as u32)).collect();
                    self.declaratives.insert((i, id), self.t.meta.declaratives.len() as u32);
                    self.t.meta.declaratives.push(modes);
                }
                // An EXTERNAL one is that of the first program which has it.
                let group = files.iter().position(|members| members.contains(&(i, id)));
                if let Some(&index) = group.and_then(|g| self.files.get(&files[g][0])) {
                    self.files.insert((i, id), index);
                    self.t.meta.files[index as usize].programs.push(i as u32);
                    opened(&mut self.t.meta.files[index as usize], f);
                } else if f.outer.is_none() {
                    let index = self.t.meta.files.len() as u32;
                    self.files.insert((i, id), index);
                    let mut shape = cobaltite_ir::shape(f, p);
                    // As the interpreter's connector has it: some program writes it with ADVANCING.
                    if group.is_some_and(|g| files[g].iter().any(|&(q, f)| programs[q].files[f].organization == cobaltite_runtime::files::Organization::Print)) {
                        shape.organization = cobaltite_runtime::files::Organization::Print;
                    }
                    shape.plain_write = cobaltite_ir::externals::agreed(programs, p, f);
                    // Each program which has it adds its own when it is called for the first time.
                    if let Some(one_path) = shape.one_path.as_mut().filter(|_| group.is_some()) {
                        one_path.shares.clear();
                        one_path.locks.clear();
                    }
                    self.t.meta.files.push(FileMeta {
                        name: f.name.clone(),
                        shape,
                        programs: vec![i as u32],
                        is_external: group.is_some(),
                        closed_files_have_modes: p.rules.closed_files_have_modes,
                        cuts_lengths: p.rules.cuts_lengths,
                        has_control_byte: f.has_control_byte && f.organization == cobaltite_runtime::files::Organization::Print,
                        has_linage: f.linage.is_some(),
                        program: i as u32,
                        is_for_sort: f.is_for_sort,
                        area_while_open: f.area_while_open,
                        rm_file_errors: f.rm_file_errors,
                        rm_statuses: f.rm_statuses,
                        if_blank: f.if_blank.clone(),
                        mapping: f.mapping,
                    });
                }
                if group.is_some() {
                    let index = self.files[&(i, id)];
                    self.t.meta.programs[i].external_shares.push((index, f.shares_file, f.record_locks, f.writes_through));
                }
            }
        }
        for (i, p) in programs.iter().enumerate() {
            for (id, f) in p.files.iter().enumerate() {
                if let Some((up, theirs)) = f.outer {
                    let owner = (0..up).fold(i, |x, _| programs[x].parent.expect("there are as many"));
                    if let Some(&index) = self.files.get(&(owner, theirs)) {
                        opened(&mut self.t.meta.files[index as usize], f);
                        self.files.insert((i, id), index);
                    }
                }
            }
        }
        for (i, p) in programs.iter().enumerate() {
            for d in p.files.iter().flat_map(|f| &f.declaratives).filter(|d| d.outer > 0) {
                let owner = (0..d.outer).fold(i, |x, _| programs[x].parent.expect("there are as many"));
                if !self.outer_declaratives[owner].contains(&(d.first, d.last)) {
                    self.outer_declaratives[owner].push((d.first, d.last));
                }
            }
        }
        for (g, size) in records.into_iter().enumerate() {
            let _ = writeln!(self.globals, "@x{g} = internal global [{} x i8] zeroinitializer, align 16", size.max(1));
        }
        self.needs_description();
        self.mq_refused();
        self.opentp1_refused();
        self.library_refused();
        for i in 0..programs.len() {
            self.program_function(i);
        }
    }

    /// Which programs need their items in the metadata, for a description of the input which
    /// names them: the first one if it has parameters, and those which call programs that are
    /// not there, with those around them.
    fn described_data(&self) -> Vec<bool> {
        let programs = self.programs;
        let mut needs = vec![false; programs.len()];
        needs[0] = !programs[0].parameters.is_empty();
        for (i, p) in programs.iter().enumerate() {
            let calls_others = p.blocks.iter().any(|b| match &b.end {
                End::Call { program: Operand::Text(bytes), letters, .. } => match p.called_name(bytes) {
                    Ok(name) => cobaltite_ir::programs::can_miss(programs, i, By::Call, (&name, cobaltite_ir::second_name(letters)), !p.calls_statically),
                    // The CALL ends the run.
                    Err(_) => false,
                },
                End::Call { .. } => true,
                _ => false,
            });
            // The description can name the items of a program for CICS.
            if calls_others || p.cics.is_some() {
                std::iter::successors(Some(i), |&q| programs[q].parent).for_each(|q| needs[q] = true);
            }
        }
        needs
    }

    /// The items of program `i`, for the runtime.
    fn data(&mut self, i: usize) -> Vec<DataMeta> {
        let p = &self.programs[i];
        let mut out = Vec::new();
        for d in &p.data {
            let area = match d.area {
                Area::Own => DataArea::Own,
                Area::External(n) => DataArea::External(self.externals[i][n.own] as u32),
                Area::Parameter(n) => DataArea::Parameter(n as u32),
                Area::Outer(up) => DataArea::Outer(up as u32),
                Area::OuterParameter(up, n) => DataArea::OuterParameter(up as u32, n as u32),
                _ => DataArea::Other,
            };
            let kind = self.t.kind(&d.kind);
            out.push(DataMeta { name: d.name.clone(), groups: d.groups.clone(), address: d.address, size: d.size, kind, tables: d.tables.clone(), is_group: d.is_group, redefines: d.redefines, area });
        }
        out
    }

    /// Finds which EXTERNAL records of the programs are the same, as the interpreter's
    /// `external` does. Gives the largest size of each.
    fn external_records(&mut self) -> Vec<usize> {
        let programs = self.programs;
        let mut first: Vec<(usize, usize)> = Vec::new();
        let mut sizes = Vec::new();
        self.externals = programs
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let mut own = Vec::new();
                for e in &p.externals {
                    let g = match first.iter().position(|&(q, n)| cobaltite_ir::externals::is_same_record(&p.rules, e, &programs[q].externals[n])) {
                        Some(g) => g,
                        None => {
                            first.push((i, own.len()));
                            sizes.push(0);
                            first.len() - 1
                        }
                    };
                    sizes[g] = sizes[g].max(e.size);
                    own.push(g);
                }
                own
            })
            .collect();
        sizes
    }

    /// Finds which EXTERNAL files of the programs are the same: each with the files which have
    /// it, and for each two of them why the second cannot be what the first has made.
    fn external_files(&mut self) -> Vec<Vec<(usize, FileId)>> {
        let programs = self.programs;
        let mut all: Vec<Vec<(usize, FileId)>> = Vec::new();
        for (i, p) in programs.iter().enumerate() {
            for (id, f) in p.files.iter().enumerate() {
                if cobaltite_ir::externals::external_name(f).is_none() {
                    continue;
                }
                match all.iter_mut().find(|m| cobaltite_ir::externals::is_same_file(p, f, &programs[m[0].0].files[m[0].1])) {
                    Some(members) => members.push((i, id)),
                    None => all.push(vec![(i, id)]),
                }
            }
        }
        for members in &all {
            let differences = members
                .iter()
                .map(|&(q, a)| members.iter().map(|&(p, b)| cobaltite_ir::externals::not_same_file((&programs[q], &programs[q].files[a]), (&programs[p], &programs[p].files[b]))).collect())
                .collect();
            self.t.meta.external_files.push(differences);
        }
        // Which of them the first program which has it makes depends on the order in which they
        // are called, and their rules for the case of names must not.
        let mut cases = programs.iter().filter(|p| p.files.iter().any(|f| f.external.is_some()) || p.externals.iter().any(|e| e.of_file)).map(|p| p.rules.external_files_have_case);
        if let Some(first) = cases.next() {
            if cases.any(|c| c != first) {
                self.refuse("EXTERNAL files in programs with different rules for the case of their names");
            }
        }
        all
    }

    /// What the program has that is not compiled yet, apart from its statements.
    fn check_program(&mut self, i: usize, p: &Program) {
        self.program = i;
        self.position = p.blocks.get(p.entry).and_then(|b| b.operations.first().map(|o| o.1.clone())).unwrap_or_default();
        let checks: [(bool, &str); 4] = [
            (p.communications.iter().any(|c| self.fixed(i, &c.area) != Some((i, c.area.address))), "a CD which is not at a fixed place"),
            (!matches!(p.unit, Unit::Program) && p.rules.objects != Objects::MicroFocus, "object-oriented COBOL of IBM"),
            (p.asks_exceptions, "EXCEPTION-STATUS and EXCEPTION-FILE"),
            (p.blocks.iter().any(|b| b.spaces_zero), cobaltite_ir::SPACES_ZERO),
        ];
        for (is_there, what) in checks {
            if is_there {
                self.refuse(what);
            }
        }
    }

    // -- a program ----------------------------------------------------------------

    /// Whether program `i` has a copy of its memory as it is at first, `@first`.
    fn has_first(&self, i: usize) -> bool {
        self.renewed[i] || self.cancels || self.levels || !self.programs[i].local.is_empty()
    }

    fn program_function(&mut self, i: usize) {
        let programs = self.programs;
        let p = &programs[i];
        self.program = i;
        let memory = if p.memory.is_empty() { "[1 x i8] zeroinitializer".to_string() } else { format!("[{} x i8] {}", p.memory.len(), llvm_bytes(&p.memory)) };
        let _ = writeln!(self.globals, "@m{i} = internal global {memory}, align 16");
        if self.has_first(i) {
            let _ = writeln!(self.globals, "@first{i} = private unnamed_addr constant {memory}, align 16");
        }
        // [MF] CHAIN: the storage of the new run unit for the parameter `n` of the program, which `@main` passes to it.
        if !p.parameters.is_empty() {
            let mut ptrs = Vec::new();
            let mut lens = Vec::new();
            for n in 0..p.parameters.len() {
                match p.chain_parameter_size(n) {
                    Some(size) => {
                        let _ = writeln!(self.globals, "@chainarg{i}.{n} = internal global [{size} x i8] zeroinitializer, align 16");
                        if self.has_chain {
                            // Where the value for it is made, and the packed number through which one to COMP-5 can go.
                            let _ = writeln!(self.globals, "@chainnew{i}.{n} = internal global [{size} x i8] zeroinitializer, align 16");
                            if let Some(size) = p.parameter_places[n].as_ref().and_then(cobaltite_ir::moved::Described::cut_size) {
                                let _ = writeln!(self.globals, "@chaincut{i}.{n} = internal global [{size} x i8] zeroinitializer, align 16");
                            }
                        }
                        ptrs.push(format!("ptr @chainarg{i}.{n}"));
                        lens.push(format!("i64 {size}"));
                    }
                    None => {
                        ptrs.push("ptr null".to_string());
                        lens.push("i64 0".to_string());
                    }
                }
            }
            let _ = writeln!(self.globals, "@chainptrs{i} = private unnamed_addr constant [{} x ptr] [{}]", ptrs.len(), ptrs.join(", "));
            // Where a longer record redefines a parameter, each CHAIN writes how long that is.
            let lengths = if (0..p.parameters.len()).any(|n| p.is_under_longer_record(n)) { "internal global" } else { "private unnamed_addr constant" };
            let _ = writeln!(self.globals, "@chainlens{i} = {lengths} [{} x i64] [{}]", lens.len(), lens.join(", "));
        }
        if has_area(p) {
            // It has the size of an address (HRLHLHPDF804).
            match cobaltite_ir::system_area(p) {
                Ok((size, _)) => {
                    let _ = writeln!(self.globals, "@sa{i} = internal global [{size} x i8] zeroinitializer, align 8");
                }
                Err(text) => self.refuse(text),
            }
        }
        if gives(p) {
            // Which End::Leave filled it, for its type and usage: 1 and the number of its block,
            // or 0 for RETURN-CODE.
            let _ = writeln!(self.globals, "@sak{i} = internal global i32 0");
        }
        // Where ALTER can make a GO TO go.
        let mut altered: HashMap<usize, BTreeSet<BlockId>> = HashMap::new();
        for b in &p.blocks {
            for (o, _) in &b.operations {
                if let Operation::Alter { paragraph, to } = o {
                    altered.entry(*paragraph).or_default().insert(*to);
                }
            }
            if let End::Altered { paragraph, .. } = b.end {
                altered.entry(paragraph).or_default();
            }
        }
        let mut paragraphs: Vec<_> = altered.keys().copied().collect();
        paragraphs.sort();
        self.altered_in.clear();
        self.entries.clear();
        for paragraph in paragraphs {
            let _ = writeln!(self.globals, "@alt{i}.{paragraph} = internal global i32 -1");
            // As the interpreter's renew_segment: the GO TO is in the segment of its paragraph.
            let is_it = |b: &&cobaltite_ir::Block| matches!(b.end, End::Altered { paragraph: q, .. } if q == paragraph);
            if let Some(segment) = p.blocks.iter().find(is_it).and_then(|b| b.segment) {
                self.altered_in.entry(segment).or_default().push(paragraph);
            }
        }
        let mut thens: BTreeSet<BlockId> = p
            .blocks
            .iter()
            .filter_map(|b| match b.end {
                End::Perform { then, .. } | End::Declare { then, .. } | End::Debug { then, .. } => Some(then),
                End::XmlEvent(ref p) => Some(p.ask),
                _ => None,
            })
            .collect();
        let nexts: Vec<BlockId> = p.blocks.iter().filter_map(|b| if let End::Return { next, .. } = b.end { Some(next) } else { None }).collect();
        let returns = !nexts.is_empty();
        thens.extend(nexts);
        self.body.clear();
        self.allocas.clear();
        self.next = 0;
        self.locators.clear();
        self.sql_locators.clear();
        self.cics_locators.clear();
        self.dli_locators.clear();
        self.screen_locators.clear();
        self.markup_locators.clear();
        self.labels = cics::labels(p);
        let tracks = cobaltite_ir::undefined::has_tracked(p) || !p.unset.is_empty();
        for (at, block) in p.blocks.iter().enumerate() {
            self.start(&format!("b{at}"));
            for (operation, position) in &block.operations {
                self.position = position.clone();
                let pos = self.t.position(position, &self.sources[i]);
                self.line(format!("call void @cbl_at(ptr %ctx, i32 {pos})"));
                self.before_operation(operation, position, tracks);
                self.operation(operation);
                self.after_operation(operation, tracks);
            }
            self.position = block.end_position.clone();
            let pos = self.t.position(&block.end_position, &self.sources[i]);
            self.line(format!("call void @cbl_at(ptr %ctx, i32 {pos})"));
            self.before_end(&block.end, tracks);
            self.check_known_at_end(&block.end);
            self.segment = block.segment;
            self.end(at, &block.end, &altered);
        }
        for (from, to) in std::mem::take(&mut self.entries) {
            let segment = p.blocks[to].segment.expect("an entry is into a segment");
            let _ = writeln!(self.body, "{}:", entry_label(from, to));
            for paragraph in &self.altered_in[&segment] {
                let _ = writeln!(self.body, "  store i32 -1, ptr @alt{i}.{paragraph}");
            }
            let _ = writeln!(self.body, "  br label %b{to}");
        }
        let declaratives = self.outer_declaratives[i].clone();
        if returns {
            let mut cases: String = thens.iter().map(|t| format!(" i32 {t}, label %b{t}")).collect();
            if !declaratives.is_empty() {
                // The end of a declarative which a program in this one needed.
                cases += &format!(" i32 {}, label %declared", cobaltite_native::DECLARED as i32);
                // The counts of TIMES are again those of the call around it, as in the interpreter.
                let restored = p.declared_counts.map_or(String::new(), |n| format!("  call void @cbl_restore_frame(ptr %perf, ptr @m{i}, i32 {n})\n"));
                let _ = writeln!(self.body, "declared:\n{restored}  call void @cbl_frame_leave(ptr %ctx, i32 {i}, i32 %declarative)\n  call void @cbl_performs_end(ptr %perf)\n  ret void");
            }
            let _ = writeln!(self.body, "returned:\n  %to = load i32, ptr %back\n  switch i32 %to, label %nowhere [{cases} ]\nnowhere:\n  unreachable");
        }
        // A call first tells the pointers of the records in the LINKAGE SECTION where they are, and
        // makes NULL those which it unlinks.
        let mut first = format!("b{}", p.entry);
        // [MF] A call of an entry point goes there (entries.rs).
        if let Some(entering) = self.entering(p, &first) {
            first = entering;
        }
        if p.based.iter().any(|b| b.parameter.is_some() || b.unlinked) {
            self.start("called");
            self.tell_addresses();
            self.line(format!("br label %{first}"));
            first = "called".into();
        }
        // [MF] A method has the object it was invoked on in SELF, and its class object in
        // SELFCLASS, as the interpreter's `enter_by_name` puts them there.
        if let (Unit::Method(m), Objects::MicroFocus) = (&p.unit, p.rules.objects) {
            if let Some(myself) = &m.myself {
                self.start("myself");
                let a = self.place(myself);
                let (b, b_len) = match &m.selfclass {
                    Some(s) => {
                        let b = self.place(s);
                        (b.ptr, b.len)
                    }
                    None => ("null".to_string(), "0".to_string()),
                };
                self.line(format!("call void @cbl_self(ptr %ctx, ptr {}, i64 {}, ptr {b}, i64 {b_len})", a.ptr, a.len));
                self.line(format!("br label %{first}"));
                first = "myself".into();
            }
        }
        let mut entry = format!("  br label %{first}\n");
        // The runtime knows what a call has, for declaratives and for parameters whose storage
        // is gone.
        if !declaratives.is_empty() || self.frames {
            let cases: String = (0..declaratives.len()).map(|k| format!(" i32 {k}, label %declarative{k}")).collect();
            entry = format!("  call void @cbl_frame_enter(ptr %ctx, i32 {i}, ptr %args, ptr %lens, i64 %count, i32 %declarative)\n  switch i32 %declarative, label %{first} [{cases} ]\n");
            for (k, (first, last)) in declaratives.iter().enumerate() {
                let saved = p.declared_counts.map_or(String::new(), |n| format!("  call void @cbl_save_frame(ptr %perf, ptr @m{i}, i32 {n})\n"));
                let _ = write!(entry, "declarative{k}:\n  call void @cbl_declaring(ptr %perf, i32 {last})\n{saved}  br label %b{first}\n");
            }
        }
        // Where this call has what each call has of its own.
        let local = if p.local.is_empty() { String::new() } else { format!("  %local = call ptr @cbl_local(ptr %ctx, i32 {i}, ptr @m{i})\n") };
        let _ = writeln!(
            self.functions,
            "define internal void @p{i}(ptr %ctx, ptr %args, ptr %lens, i64 %count, i1 %main, i32 %declarative) {{\nentry:\n{}{local}  %perf = call ptr @cbl_performs(ptr %ctx, i32 {i})\n  %back = alloca i32, align 4\n{entry}{}}}\n",
            self.allocas, self.body
        );
        for file in std::mem::take(&mut self.locators) {
            self.locator(file);
        }
        for (index, places) in std::mem::take(&mut self.sql_locators) {
            self.sql_locator(index, &places);
        }
        for (index, entries) in std::mem::take(&mut self.cics_locators) {
            self.cics_locator("cics", index, &entries, false);
        }
        for (index, entries) in std::mem::take(&mut self.dli_locators) {
            self.cics_locator("dli", index, &entries, false);
        }
        for (index, entries) in std::mem::take(&mut self.screen_locators) {
            self.cics_locator("scr", index, &entries, false);
        }
        for (index, entries) in std::mem::take(&mut self.markup_locators) {
            self.cics_locator("mk", index, &entries, true);
        }
    }

    /// What a function which finds places gets of this call of the program: its arguments, their
    /// lengths and how many there are, which its parameters are.
    fn call_env(&mut self) -> String {
        let env = self.alloca("{ ptr, ptr, i64 }");
        let (lens, count) = (self.value(), self.value());
        self.line(format!("store ptr %args, ptr {env}"));
        self.line(format!("{lens} = getelementptr {{ ptr, ptr, i64 }}, ptr {env}, i32 0, i32 1"));
        self.line(format!("store ptr %lens, ptr {lens}"));
        self.line(format!("{count} = getelementptr {{ ptr, ptr, i64 }}, ptr {env}, i32 0, i32 2"));
        self.line(format!("store i64 %count, ptr {count}"));
        env
    }

    /// The start of a function which finds places, after `entry:`: what it gets of the call, and
    /// where what each call has of its own is. Its parameters are `%ctx` and `%env` first.
    fn env_entry(&self) -> String {
        let (i, p) = (self.program, &self.programs[self.program]);
        let local = if p.local.is_empty() { String::new() } else { format!("  %local = call ptr @cbl_local(ptr %ctx, i32 {i}, ptr @m{i})\n") };
        format!("  %args = load ptr, ptr %env\n  %env.lens = getelementptr {{ ptr, ptr, i64 }}, ptr %env, i32 0, i32 1\n  %lens = load ptr, ptr %env.lens\n  %env.count = getelementptr {{ ptr, ptr, i64 }}, ptr %env, i32 0, i32 2\n  %count = load i64, ptr %env.count\n{local}")
    }

    /// The function which finds where the items of file `file` of the program are, for the
    /// runtime when it uses them, as the interpreter finds them only then: see
    /// `cobaltite_native::Locate`. It gets what the call of the program has.
    fn locator(&mut self, file: FileId) {
        let programs = self.programs;
        let i = self.program;
        let p = &programs[i];
        let f = &p.files[file];
        self.body.clear();
        self.allocas.clear();
        self.next = 0;
        let number = f.keyed.as_ref().and_then(|k| k.number.as_ref());
        let assigned = if let Operand::Item(n) = &f.assigned { Some(n) } else { None };
        let items = [
            (cobaltite_native::ASSIGNED, assigned),
            (cobaltite_native::STATUS, f.status.as_ref()),
            (cobaltite_native::RECORD, Some(&f.record)),
            (cobaltite_native::NUMBER, number),
            (cobaltite_native::LENGTH, f.length.as_ref()),
            (cobaltite_native::LENGTH_READ, f.length_read.as_ref()),
            (cobaltite_native::RECORD_WORD, f.record_word.as_ref()),
            (cobaltite_native::COUNTER, f.linage.as_ref().map(|l| &l.counter)),
        ];
        let mut cases = String::new();
        for (which, item) in items {
            let Some(item) = item.filter(|item| is_located(p, item, which)) else { continue };
            let label = format!("item{which}");
            let _ = write!(cases, " i32 {which}, label %{label}");
            self.start(&label);
            let at = self.place(item);
            self.line(format!("store ptr {}, ptr %ptr", at.ptr));
            self.line(format!("store i64 {}, ptr %len", at.len));
            self.line("ret void");
        }
        let start = self.env_entry();
        let _ = writeln!(
            self.functions,
            "define internal void @loc{i}.{file}(ptr %ctx, ptr %env, i32 %which, ptr %ptr, ptr %len) {{\nentry:\n{}{start}  switch i32 %which, label %none [{cases} ]\nnone:\n  unreachable\n{}}}\n",
            self.allocas, self.body
        );
    }

    // -- places and values -----------------------------------------------------

    fn op(&mut self, op: &str, a: &str, b: &str) -> String {
        let v = self.value();
        self.line(format!("{v} = {op} i64 {a}, {b}"));
        v
    }

    /// The bytes which are not there, as tables have fewer occurrences than they can have: as
    /// the interpreter's `left_out`.
    fn left_out(&mut self, cuts: &[cobaltite_ir::Cut], name: u32) -> String {
        let mut all = "0".to_string();
        for cut in cuts {
            let h = self.evaluate(&cut.count);
            let n = self.call("i64", "cbl_occurrences", &format!("ptr %ctx, i32 {h}, i64 {}, i64 {}, i1 zeroext {}, i32 {name}", cut.least, cut.max, cut.is_point));
            let within = self.left_out(&cut.within, name);
            let one = self.op("sub", &cut.stride.to_string(), &within);
            let there = self.op("mul", &n, &one);
            let less = self.op("sub", &(cut.max as usize * cut.stride).to_string(), &there);
            all = self.op("add", &all, &less);
        }
        all
    }

    /// Where a place is, found in the order of the interpreter's `within`.
    fn place(&mut self, p: &Place) -> Address {
        self.place_with(p, None)
    }

    /// The same, with the occurrences, from 0, which its subscripts named before; without any they are evaluated now.
    fn place_held(&mut self, p: &Place, held: Vec<String>) -> Address {
        self.held = (!held.is_empty()).then(|| (p as *const Place, held, None));
        let at = self.place(p);
        self.held = None;
        at
    }

    /// The occurrences, from 0, which the subscripts of the item after RETURNING of a CALL name now, for `place_held` when the program has
    /// come back, as the interpreter's `held_subscripts`, and after them the offset of its part, and its length
    /// in bytes if no number in the program tells it; nothing where they are evaluated only then. Where a subscript which left its
    /// table leads to is looked at here, before the CALL does anything.
    fn held_subscripts(&mut self, returning: Option<&Returning>) -> Vec<String> {
        let mut held = Vec::new();
        if let Some(Returning::Item(to)) = returning.filter(|_| cobaltite_ir::holds_returning_subscripts(self.rules())) {
            let name = self.text(&to.name);
            let within = to.subscripts.first().and_then(|s| s.within);
            let outside = within.map(|_| self.nothing_outside());
            for s in &to.subscripts {
                held.push(self.occurrence(s, name, &to.name, outside.as_deref()));
            }
            if let Some(outside) = &outside {
                let after = self.if_outside(outside);
                let whole = Place { part: None, ..to.clone() };
                self.held = Some((&whole as *const Place, held.clone(), Some(outside.clone())));
                self.place(&whole);
                self.held = None;
                self.line(format!("br label %{after}"));
                self.start(&after);
            }
            if let Some(part) = &to.part {
                let (from, len) = self.part_in(part, &to.size.to_string(), name);
                held.push(from);
                if to.known_size().is_none() {
                    held.push(len);
                }
                // As the interpreter: one which goes beyond the item has to be in the storage there.
                if part.can_leave_item {
                    self.place_held(to, held.clone());
                }
            }
        }
        held
    }

    /// [MF] The part of the item `to` after RETURNING has `len` bytes, which is only known now: the run ends unless they are the `wanted` ones,
    /// with `text`, in which [`cobaltite_native::NUMBER_MARK`] stands for them; `at_most`: unless they are not more.
    fn wants_length(&mut self, len: &str, wanted: usize, at_most: bool, text: &str) {
        let (is, no, on) = (self.value(), self.label(), self.label());
        self.line(format!("{is} = icmp {} i64 {len}, {wanted}", if at_most { "ule" } else { "eq" }));
        self.line(format!("br i1 {is}, label %{on}, label %{no}"));
        self.start(&no);
        let text = self.text(text);
        self.line(format!("call void @cbl_fail_number(ptr %ctx, i32 {text}, i64 {len})"));
        self.line("unreachable");
        self.start(&on);
    }

    /// [MF] As the interpreter's `check_part_in_area`: a part whose length `held` tells has to fit into the system area (UCA022).
    fn wants_part_in_area(&mut self, returning: Option<&Returning>, held: &[String]) {
        let program = &self.programs[self.program];
        if let (Some(Returning::Item(to)), Some(size)) = (returning, program.system_area) {
            if let Some(len) = held.get(to.subscripts.len() + 1).filter(|_| to.part.is_some()) {
                let text = cobaltite_ir::beyond_system_area(&to.name, cobaltite_native::NUMBER_MARK, size, &program.unspecified);
                self.wants_length(len, size, true, &text);
            }
        }
    }

    /// The same, with the number of the innermost subscript in `last` if it is given, as a
    /// number of the runtime: the occurrence which `cobaltite_runtime::sql::Occurrence` asks for.
    fn place_with(&mut self, p: &Place, last: Option<&str>) -> Address {
        let (base, known) = match p.area {
            // [MF] What all objects of an OBJECT or CLASS-OBJECT paragraph share, its WORKING-STORAGE
            // with OOCTRL(-W), is its own memory, as the interpreter's `area_at` finds it.
            Area::Outer(up) if self.is_object_data(self.outer(up)) && self.programs[self.outer(up)].is_shared(p.address) => (format!("@m{}", self.outer(up)), None),
            // The data of the current object, as the interpreter's `object_data` finds it.
            Area::Outer(up) if self.is_object_data(self.outer(up)) => {
                let of = self.outer(up);
                (self.call("ptr", "cbl_object_data", &format!("ptr %ctx, i32 {of}")), None)
            }
            // What each call has of its own is where the call has it, as the interpreter's
            // `area_at` finds it.
            Area::Own if self.programs[self.program].is_local(p.address) => ("%local".to_string(), None),
            Area::Own => (format!("@m{}", self.program), None),
            Area::Outer(up) if self.programs[self.outer(up)].is_local(p.address) => {
                let of = self.outer(up);
                (self.call("ptr", "cbl_local", &format!("ptr %ctx, i32 {of}, ptr @m{of}")), None)
            }
            Area::Outer(up) => (format!("@m{}", self.outer(up)), None),
            Area::External(n) => (format!("@x{}", self.externals[self.program][n.own]), None),
            Area::Parameter(n) => {
                let (ptr, len) = self.parameter(self.program, n);
                (ptr, Some(len))
            }
            Area::OuterParameter(up, n) => {
                let (ptr, len) = self.parameter(self.outer(up), n);
                (ptr, Some(len))
            }
            Area::Based(n) => self.based(self.program, n),
            Area::OuterBased(up, n) => self.based(self.outer(up), n),
            _ => {
                self.refuse("data which is not the program's own, nor in one around it, nor a parameter");
                return Address::none();
            }
        };
        self.within_with(p, &base, known, last)
    }

    /// The occurrence, from 0, which a subscript stands for in its table. `outside` as for `inline_occurrence`.
    fn occurrence(&mut self, s: &cobaltite_ir::Subscript, name: u32, table: &str, outside: Option<&str>) -> String {
        if let Some(n) = self.inline_occurrence(s, name, table, outside) {
            return n;
        }
        let quiet = s.index.is_some();
        if quiet {
            self.quiet_index += 1;
        }
        let h = self.evaluate(&s.value);
        if quiet {
            self.quiet_index -= 1;
        }
        let max = s.max;
        if let (Some(index), true) = (&s.index, self.absent.is_none()) {
            let unset = self.flag_is_unset(index);
            let (check, after) = (self.label(), self.label());
            self.line(format!("br i1 {unset}, label %{check}, label %{after}"));
            self.start(&check);
            let text = self.text(&cobaltite_runtime::statements::index_not_set(&index.name, Some(table)));
            self.line(format!("call void @cbl_index_subscript(ptr %ctx, i32 {h}, i64 {max}, i1 zeroext {}, i32 {text})", s.is_asked));
            self.line(format!("br label %{after}"));
            self.start(&after);
        }
        if let Some(outside) = outside {
            return self.call("i64", "cbl_occurrence_or_outside", &format!("ptr %ctx, i32 {h}, i64 {max}, i32 {name}, ptr {outside}"));
        }
        self.call("i64", "cbl_occurrence", &format!("ptr %ctx, i32 {h}, i64 {max}, i32 {name}, i1 zeroext {}", s.is_asked))
    }

    /// Ends the run if a subscript was noted in `outside` and the place, of `len` bytes at `offset`, is not `within`, as the
    /// interpreter's `within` does.
    fn stays_within(&mut self, within: cobaltite_runtime::statements::Within, outside: &str, offset: &str, len: &str, name: u32) {
        let after = self.if_outside(outside);
        let (from, to, reach) = (within.from, within.to, within.reach.code());
        self.line(format!("call void @cbl_reached(ptr %ctx, i64 {offset}, i64 {len}, i64 {from}, i64 {to}, i32 {reach}, i32 {name}, ptr {outside})"));
        self.line(format!("br label %{after}"));
        self.start(&after);
    }

    /// Where the first subscript is noted which is not from 1 to the number of occurrences, and that number, which is 0 if there is none.
    fn nothing_outside(&mut self) -> String {
        let slot = self.alloca("[2 x i64]");
        self.line(format!("store [2 x i64] zeroinitializer, ptr {slot}"));
        slot
    }

    /// Starts what is done only if a subscript was noted in `outside`; gives the label of what is behind it.
    fn if_outside(&mut self, outside: &str) -> String {
        let (at, max, is_outside) = (self.value(), self.value(), self.value());
        self.line(format!("{at} = getelementptr i64, ptr {outside}, i64 1"));
        self.line(format!("{max} = load i64, ptr {at}"));
        self.line(format!("{is_outside} = icmp ne i64 {max}, 0"));
        let (check, after) = (self.label(), self.label());
        self.line(format!("br i1 {is_outside}, label %{check}, label %{after}"));
        self.start(&check);
        after
    }

    /// The offset and the length, in bytes, of a part of an item which has `all` bytes.
    fn part_in(&mut self, part: &Part, all: &str, name: u32) -> (String, String) {
        let start = self.evaluate(&part.start);
        let length = match &part.length {
            Some(l) => self.evaluate(l),
            None => "0".to_string(),
        };
        let slot = self.alloca("i64");
        let len = self.call("i64", "cbl_part", &format!("ptr %ctx, i32 {start}, i32 {length}, i64 {all}, i64 {}, i1 {}, i1 {}, i32 {name}, ptr {slot}", part.width, part.may_be_empty, part.can_leave_item));
        let from = self.value();
        self.line(format!("{from} = load i64, ptr {slot}"));
        (from, len)
    }

    /// Where a place is in its area, which starts at `base`; `known` is how many bytes there
    /// are from there, if that is checked.
    fn within(&mut self, p: &Place, base: &str, known: Option<String>) -> Address {
        self.within_with(p, base, known, None)
    }

    /// The same, with the number of the innermost subscript in `last` if it is given.
    fn within_with(&mut self, p: &Place, base: &str, known: Option<String>, last: Option<&str>) -> Address {
        let name = self.text(&p.name);
        let count = p.subscripts.len();
        let mut offset = p.address.to_string();
        // In the function of a statement of JSON or XML, the first `%given.count` subscripts
        // are the numbers at `%given`, as the interpreter's `within` takes them.
        let is_given = self.given_numbers == Some(p as *const Place);
        let within = p.subscripts.first().and_then(|s| s.within);
        let (held, noted) = match self.held.as_ref().filter(|(of, ..)| *of == p as *const Place) {
            Some((_, all, noted)) => (Some(all.clone()), noted.clone()),
            None => (None, None),
        };
        let outside = within.map(|_| noted.unwrap_or_else(|| self.nothing_outside()));
        let outside = outside.as_deref();
        for (i, s) in p.subscripts.iter().enumerate() {
            let n = match last {
                _ if held.is_some() => held.as_ref().expect("they are")[i].clone(),
                Some(h) if i + 1 == count => self.call("i64", "cbl_occurrence", &format!("ptr %ctx, i32 {h}, i64 {}, i32 {name}, i1 zeroext {}", s.max, s.is_asked)),
                _ if is_given => {
                    let slot = self.alloca("i64");
                    let has = self.value();
                    self.line(format!("{has} = icmp ult i64 {i}, %given.count"));
                    let (given, own, after) = (self.label(), self.label(), self.label());
                    self.line(format!("br i1 {has}, label %{given}, label %{own}"));
                    self.start(&given);
                    let at = self.value();
                    self.line(format!("{at} = getelementptr i64, ptr %given, i64 {i}"));
                    let number = self.value();
                    self.line(format!("{number} = load i64, ptr {at}"));
                    let n = self.call("i64", "cbl_given_occurrence", &format!("ptr %ctx, i64 {number}, i64 {}, i32 {name}, ptr {}, i1 zeroext {}", s.max, outside.unwrap_or("null"), s.is_asked));
                    self.line(format!("store i64 {n}, ptr {slot}"));
                    self.line(format!("br label %{after}"));
                    self.start(&own);
                    let n = self.occurrence(s, name, &p.name, outside);
                    self.line(format!("store i64 {n}, ptr {slot}"));
                    self.line(format!("br label %{after}"));
                    self.start(&after);
                    let n = self.value();
                    self.line(format!("{n} = load i64, ptr {slot}"));
                    n
                }
                _ => self.occurrence(s, name, &p.name, outside),
            };
            let m = self.value();
            self.line(format!("{m} = mul i64 {n}, {}", s.stride));
            offset = self.op("add", &offset, &m);
            if let Some(stride) = p.slides.as_ref().map(|s| &s.strides[i]).filter(|s| !s.is_empty()) {
                let less = self.left_out(stride, name);
                let m = self.op("mul", &n, &less);
                offset = self.op("sub", &offset, &m);
            }
        }
        let (mut len, mut fixed) = (p.size.to_string(), Some(p.size));
        if let Some(cut) = &p.cut {
            let less = self.left_out(std::slice::from_ref(cut), name);
            len = self.op("sub", &len, &less);
            fixed = None;
        }
        if let (Some(within), Some(outside)) = (within, outside) {
            self.stays_within(within, outside, &offset, &len, name);
        }
        if let Some(slides) = &p.slides {
            let before = self.left_out(&slides.before, name);
            offset = self.op("sub", &offset, &before);
            let less = self.left_out(&slides.size, name);
            len = self.op("sub", &len, &less);
            fixed = None;
        }
        if let Some(part) = &p.part {
            let from;
            (from, len) = match held.as_ref().and_then(|all| all.get(count)) {
                Some(from) => (from.clone(), held.as_ref().and_then(|all| all.get(count + 1)).cloned().unwrap_or_else(|| cobaltite_ir::returned_size(p).to_string())),
                None => self.part_in(part, &len, name),
            };
            let sum = self.value();
            self.line(format!("{sum} = add i64 {offset}, {from}"));
            offset = sum;
            fixed = None;
        }
        if let Some(all) = &known {
            let last = self.value();
            self.line(format!("{last} = add i64 {offset}, {len}"));
            let beyond = self.value();
            self.line(format!("{beyond} = icmp ugt i64 {last}, {all}"));
            let (bad, good) = (self.label(), self.label());
            self.line(format!("br i1 {beyond}, label %{bad}, label %{good}"));
            self.start(&bad);
            let beyond = match p.area {
                Area::Based(_) | Area::OuterBased(..) => "cbl_beyond_address",
                _ => "cbl_beyond_parameter",
            };
            self.not_there(&format!("@{beyond}(ptr %ctx, i32 {name}, i64 {last}, i64 {all})"));
            self.start(&good);
        }
        let ptr = self.value();
        self.line(format!("{ptr} = getelementptr i8, ptr {base}, i64 {offset}"));
        Address { ptr, len, offset, known, fixed }
    }

    // -- pointers, as the interpreter's `pointers` -----------------------------------

    /// The pointer of record `n` of `cobaltite_ir::Program::based` of program `program`, and
    /// whether its first byte is the last one of the address.
    fn pointer_of_based(&mut self, program: usize, n: usize) -> (Address, bool) {
        let pointer = self.programs[program].based[n].pointer.clone();
        let base = format!("@m{program}");
        (self.within(&pointer, &base, None), is_little(&pointer))
    }

    /// Whether a record which is where a pointer says has an address.
    fn has_address(&mut self, program: usize, n: usize) -> String {
        let address = self.address_of_based(program, n);
        let v = self.value();
        self.line(format!("{v} = icmp ne i64 {address}, 0"));
        v
    }

    /// The address which the pointer of a record which is where a pointer says has.
    fn address_of_based(&mut self, program: usize, n: usize) -> String {
        let (pointer, little) = self.pointer_of_based(program, n);
        self.call("i64", "cbl_get_address", &format!("ptr {}, i64 {}, i1 {little}", pointer.ptr, pointer.len))
    }

    /// Where such a record is, and how many bytes there are from there.
    fn based(&mut self, program: usize, n: usize) -> (String, Option<String>) {
        let address = self.address_of_based(program, n);
        let name = self.text(&self.programs[program].based[n].name.clone());
        let slot = self.alloca("i64");
        let base = match self.absent.clone().filter(|_| self.may_inline()) {
            // A look in the code: no address, or one without storage, is left by a branch and tells nothing.
            Some(on) => {
                let base = self.call("ptr", "cbl_based_there", &format!("ptr %ctx, i64 {address}, i32 {name}, ptr {slot}"));
                let (gone, there) = (self.value(), self.label());
                self.line(format!("{gone} = icmp eq ptr {base}, null"));
                self.line(format!("br i1 {gone}, label %{on}, label %{there}"));
                self.start(&there);
                base
            }
            None => self.call("ptr", "cbl_based", &format!("ptr %ctx, i64 {address}, i32 {name}, ptr {slot}")),
        };
        let len = self.value();
        self.line(format!("{len} = load i64, ptr {slot}"));
        (base, Some(len))
    }

    /// The value of an address, as an i64.
    fn address(&mut self, a: &cobaltite_ir::Address) -> String {
        match a {
            cobaltite_ir::Address::Null => "0".into(),
            cobaltite_ir::Address::In(p) => {
                let at = self.place(p);
                self.call("i64", "cbl_get_address", &format!("ptr {}, i64 {}, i1 {}", at.ptr, at.len, is_little(p)))
            }
            cobaltite_ir::Address::Of(p) => {
                let address = self.address_of_place(p);
                self.note_numbers(Some(p));
                address
            }
            cobaltite_ir::Address::Program(name) | cobaltite_ir::Address::Outermost(name) => {
                // As the interpreter's `address_of_program`: the program is found when the
                // statement is executed.
                let program = self.program;
                let (ptr, len, is_dynamic, what) = match name {
                    Operand::Text(bytes) => {
                        let (ptr, len) = self.name_global(bytes);
                        (ptr, len, !self.programs[program].calls_statically, "the name of the program".to_string())
                    }
                    Operand::Item(p) => {
                        let at = self.place(p);
                        (at.ptr, at.len, true, format!("the name of the program in {}", p.name))
                    }
                    _ => {
                        self.refuse("the name of a program which is not alphanumeric");
                        return "0".into();
                    }
                };
                // For ADDRESS OF PROGRAM the item alone, which its warning names.
                let (function, what) = match (a, name) {
                    (cobaltite_ir::Address::Outermost(_), Operand::Item(p)) => ("cbl_outermost_address", p.name.to_string()),
                    (cobaltite_ir::Address::Outermost(_), _) => ("cbl_outermost_address", String::new()),
                    _ => ("cbl_program_address", what),
                };
                let what = self.text(&what);
                self.call("i64", function, &format!("ptr %ctx, i32 {program}, ptr {ptr}, i64 {len}, i1 {is_dynamic}, i32 {what}, i1 {}", matches!(name, Operand::Item(_))))
            }
        }
    }

    /// The binary items of the storage of `place` are kept with it, and those of the records which are where a pointer says, as the
    /// interpreter's `note_numbers`.
    fn note_numbers(&mut self, place: Option<&Place>) {
        let (programs, program) = (self.programs, self.program);
        let taken = place.and_then(|p| programs[program].numbers_with(p));
        for (n, list) in programs[program].numbers_of_records.iter().enumerate() {
            let record = match list.record.area {
                Area::Based(b) => self.address_of_based(program, b),
                _ if taken == Some(n) => self.address_of_place(&list.record),
                _ => continue,
            };
            self.line(format!("call void @cbl_note_numbers(ptr %ctx, i32 {program}, i32 {n}, i64 {record})"));
        }
    }

    /// The address of a place, 0 of one in a parameter which is not there.
    fn address_of_place(&mut self, p: &Place) -> String {
        let name = self.text(&p.name);
        let (program, n) = match p.area {
            Area::Based(n) => (self.program, n),
            Area::OuterBased(up, n) => (self.outer(up), n),
            Area::Parameter(n) | Area::OuterParameter(_, n) => {
                // Nothing has no address.
                let of = if let Area::OuterParameter(up, _) = p.area { self.outer(up) } else { self.program };
                let (_, _, present) = self.parameter_of(of, n);
                let (have, none, join) = (self.label(), self.label(), self.label());
                self.line(format!("br i1 {present}, label %{have}, label %{none}"));
                self.start(&have);
                let at = self.place(p);
                let address = self.call("i64", "cbl_address_of", &format!("ptr %ctx, ptr {}, i32 {name}", at.ptr));
                let from = self.label();
                self.line(format!("br label %{from}"));
                self.start(&from);
                self.line(format!("br label %{join}"));
                self.start(&none);
                self.line(format!("br label %{join}"));
                self.start(&join);
                let v = self.value();
                self.line(format!("{v} = phi i64 [ {address}, %{from} ], [ 0, %{none} ]"));
                return v;
            }
            _ => {
                let at = self.place(p);
                return self.call("i64", "cbl_address_of", &format!("ptr %ctx, ptr {}, i32 {name}", at.ptr));
            }
        };
        // Something in a record without an address can have one, see the interpreter.
        let first = self.address_of_based(program, n);
        let at = self.within(p, "null", None);
        let current = self.program;
        self.call("i64", "cbl_based_address", &format!("ptr %ctx, i32 {current}, i64 {first}, i64 {}, i32 {name}", at.offset))
    }

    fn put_address(&mut self, to: &Place, address: &str) {
        let at = self.place(to);
        let name = self.text(&to.name);
        self.line(format!("call void @cbl_put_address(ptr %ctx, ptr {}, i64 {}, i1 {}, i64 {address}, i32 {name})", at.ptr, at.len, is_little(to)));
    }

    /// The pointers of records in the LINKAGE SECTION get the addresses of the parameters,
    /// as the interpreter's `tell_addresses`.
    fn tell_addresses(&mut self) {
        let programs = self.programs;
        let current = self.program;
        for (item, based) in programs[current].based.iter().enumerate() {
            let Some(n) = based.parameter else {
                if based.unlinked {
                    self.put_address(&based.pointer, "0");
                }
                continue;
            };
            let name = self.text(&based.name);
            let (ptr, _, present) = self.parameter_if_present(n);
            // [MF] STICKY-LINKAGE"2": a parameter which the call does not pass keeps its address, as the interpreter's
            // `tell_addresses` (HRCDRHCDIR6S). A link to a copy BY CONTENT of the call before ends the run when the
            // parameter is not passed, as in the interpreter.
            if based.kept {
                let (have, absent, join) = (self.label(), self.label(), self.label());
                self.line(format!("br i1 {present}, label %{have}, label %{absent}"));
                self.start(&have);
                let address = self.call("i64", "cbl_address_of", &format!("ptr %ctx, ptr {ptr}, i32 {name}"));
                self.put_address(&based.pointer, &address);
                let copied = self.call("i1", "cbl_parameter_copy", &format!("ptr %ctx, i32 {n}"));
                self.line(format!("call void @cbl_note_kept_copy(ptr %ctx, i32 {current}, i32 {item}, i1 {copied})"));
                self.line(format!("br label %{join}"));
                self.start(&absent);
                let check = self.call("i1", "cbl_kept_copy", &format!("ptr %ctx, i32 {current}, i32 {item}"));
                let (bad, keep) = (self.label(), self.label());
                self.line(format!("br i1 {check}, label %{bad}, label %{keep}"));
                self.start(&bad);
                let text = cobaltite_ir::programs::kept_copy(&based.name, "2");
                self.fail(&text);
                self.start(&keep);
                self.line(format!("br label %{join}"));
                self.start(&join);
                continue;
            }
            // [MF] STICKY-LINKAGE"1": a call of the program, or of an ENTRY, whose USING does not have it keeps it (HRCDRHCDIR6S).
            let entered = based.kept_at_entry.then(|| {
                let (called, on) = (self.label(), self.label());
                let p = &programs[current];
                let in_header = p.is_taken_at(None, n);
                let (first, other) = if in_header { (&called, &on) } else { (&on, &called) };
                let others = (0..p.entries.len()).filter(|&k| p.is_taken_at(Some(k), n) != in_header);
                let cases: String = others.map(|k| format!(" i32 {}, label %{other}", entries::entering_value(k))).collect();
                self.line(format!("switch i32 %declarative, label %{first} [{cases} ]"));
                self.start(&called);
                on
            });
            let (have, none, join) = (self.label(), self.label(), self.label());
            self.line(format!("br i1 {present}, label %{have}, label %{none}"));
            self.start(&have);
            let address = self.call("i64", "cbl_address_of", &format!("ptr %ctx, ptr {ptr}, i32 {name}"));
            if based.kept_at_entry {
                let copied = self.call("i1", "cbl_parameter_copy", &format!("ptr %ctx, i32 {n}"));
                self.line(format!("call void @cbl_note_kept_copy(ptr %ctx, i32 {current}, i32 {item}, i1 {copied})"));
            }
            let from = self.label();
            self.line(format!("br label %{from}"));
            self.start(&from);
            self.line(format!("br label %{join}"));
            self.start(&none);
            if based.kept_at_entry {
                self.line(format!("call void @cbl_note_kept_copy(ptr %ctx, i32 {current}, i32 {item}, i1 false)"));
            }
            self.line(format!("br label %{join}"));
            self.start(&join);
            let v = self.value();
            self.line(format!("{v} = phi i64 [ {address}, %{from} ], [ 0, %{none} ]"));
            self.put_address(&based.pointer, &v);
            if let Some(on) = entered {
                let after = self.label();
                self.line(format!("br label %{after}"));
                self.start(&on);
                let check = self.call("i1", "cbl_kept_copy", &format!("ptr %ctx, i32 {current}, i32 {item}"));
                let (bad, keep) = (self.label(), self.label());
                self.line(format!("br i1 {check}, label %{bad}, label %{keep}"));
                self.start(&bad);
                let text = cobaltite_ir::programs::kept_copy(&based.name, "1");
                self.fail(&text);
                self.start(&keep);
                self.line(format!("br label %{after}"));
                self.start(&after);
            }
        }
    }

    fn allocate(&mut self, size: &Expression, first: Option<&Operand>, pieces: &[(usize, Vec<u8>)], to: &[Place]) {
        let h = self.evaluate(size);
        let (ptr, len) = (self.alloca("ptr"), self.alloca("i64"));
        let address = self.call("i64", "cbl_allocate", &format!("ptr %ctx, i32 {h}, ptr {ptr}, ptr {len}"));
        let is_there = self.value();
        self.line(format!("{is_there} = icmp ne i64 {address}, 0"));
        let (fill, on) = (self.label(), self.label());
        self.line(format!("br i1 {is_there}, label %{fill}, label %{on}"));
        self.start(&fill);
        let (block, length) = (self.value(), self.value());
        self.line(format!("{block} = load ptr, ptr {ptr}"));
        self.line(format!("{length} = load i64, ptr {len}"));
        if let Some(first) = first {
            // An item is taken as its characters, as the interpreter does.
            let text = self.t.kind(&cobaltite_runtime::Kind::Text);
            let (tag, id, from, from_len, name) = match first {
                Operand::Item(p) => {
                    let a = self.place(p);
                    let name = self.text(&p.name);
                    (cobaltite_native::ITEM, text.to_string(), a.ptr, a.len, name)
                }
                o => self.source(o),
            };
            self.line(format!("call void @cbl_move_from(ptr %ctx, i32 {tag}, i32 {id}, ptr {from}, i64 {from_len}, i32 {name})"));
            let unnamed = self.text("");
            self.line(format!("call void @cbl_move_to(ptr %ctx, i32 {text}, ptr {block}, i64 {length}, i32 {unnamed})"));
        }
        for (offset, bytes) in pieces {
            let g = self.bytes_global(bytes);
            let at = self.value();
            self.line(format!("{at} = getelementptr i8, ptr {block}, i64 {offset}"));
            self.line(format!("call void @llvm.memcpy.p0.p0.i64(ptr {at}, ptr {g}, i64 {}, i1 false)", bytes.len()));
        }
        self.line(format!("br label %{on}"));
        self.start(&on);
        for p in to {
            self.put_address(p, &address);
        }
    }

    /// Where parameter `n` of program `of`, this one or one around it, is, and how many bytes it
    /// has; the program ends if it was called without it.
    fn parameter(&mut self, of: usize, n: usize) -> (String, String) {
        let (ptr, len, present) = self.parameter_of(of, n);
        let (missing, good) = (self.label(), self.label());
        self.line(format!("br i1 {present}, label %{good}, label %{missing}"));
        self.start(&missing);
        let name = self.text(self.programs[of].parameter_name(n));
        self.not_there(&format!("@cbl_missing_parameter(ptr %ctx, i32 {name})"));
        self.start(&good);
        if self.pointers {
            // Its storage can be gone, see `cobaltite_native::pointers`.
            let is_gone = self.value();
            self.line(format!("{is_gone} = icmp eq ptr {ptr}, @cbl_gone"));
            let (gone, there) = (self.label(), self.label());
            self.line(format!("br i1 {is_gone}, label %{gone}, label %{there}"));
            self.start(&gone);
            let name = self.text(self.programs[of].parameter_name(n));
            self.not_there(&format!("@cbl_storage_gone(ptr %ctx, i32 {name})"));
            self.start(&there);
        }
        (ptr, len)
    }

    /// The parameter, its length, and whether the program was called with it. The first two
    /// are only good with the last.
    fn parameter_if_present(&mut self, n: usize) -> (String, String, String) {
        self.parameter_of(self.program, n)
    }

    /// What the call of program `of` has: its arguments, their lengths and how many there are.
    /// For a program around this one that is its last call which has not come back, as the
    /// interpreter's `parameter` finds it.
    fn called_with(&mut self, of: usize) -> (String, String, String) {
        if of == self.program {
            return ("%args".into(), "%lens".into(), "%count".into());
        }
        let (args, lens, count) = (self.alloca("ptr"), self.alloca("ptr"), self.alloca("i64"));
        self.line(format!("call void @cbl_frame(ptr %ctx, i32 {of}, ptr {args}, ptr {lens}, ptr {count})"));
        let (a, l, c) = (self.value(), self.value(), self.value());
        self.line(format!("{a} = load ptr, ptr {args}"));
        self.line(format!("{l} = load ptr, ptr {lens}"));
        self.line(format!("{c} = load i64, ptr {count}"));
        (a, l, c)
    }

    /// [`Gen::parameter_if_present`] of parameter `n` of program `of`.
    fn parameter_of(&mut self, of: usize, n: usize) -> (String, String, String) {
        let (args, lens, count) = self.called_with(of);
        // Those it was not called with are missing, as those which were OMITTED.
        let c = self.value();
        self.line(format!("{c} = icmp ult i64 {n}, {count}"));
        let (from, read, after) = (self.label(), self.label(), self.label());
        self.line(format!("br label %{from}"));
        self.start(&from);
        self.line(format!("br i1 {c}, label %{read}, label %{after}"));
        self.start(&read);
        let slot = self.value();
        self.line(format!("{slot} = getelementptr ptr, ptr {args}, i64 {n}"));
        let p = self.value();
        self.line(format!("{p} = load ptr, ptr {slot}"));
        let lslot = self.value();
        self.line(format!("{lslot} = getelementptr i64, ptr {lens}, i64 {n}"));
        let l = self.value();
        self.line(format!("{l} = load i64, ptr {lslot}"));
        self.line(format!("br label %{after}"));
        self.start(&after);
        let ptr = self.value();
        self.line(format!("{ptr} = phi ptr [ {p}, %{read} ], [ null, %{from} ]"));
        let len = self.value();
        self.line(format!("{len} = phi i64 [ {l}, %{read} ], [ 0, %{from} ]"));
        let present = self.value();
        self.line(format!("{present} = icmp ne ptr {ptr}, null"));
        // [MF] The item of RETURNING, where nothing in COBOL activated the program: in its own data, as the
        // interpreter's `place_returning` has it.
        let p = &self.programs[of];
        if let (Some(own), Some(from)) = (p.returning_storage.filter(|_| n == p.parameters.len()), &p.returning) {
            let base = match of == self.program {
                true => "%local".to_string(),
                false => self.call("ptr", "cbl_local", &format!("ptr %ctx, i32 {of}, ptr @m{of}")),
            };
            let (at, there, size) = (self.value(), self.value(), self.value());
            self.line(format!("{at} = getelementptr i8, ptr {base}, i64 {own}"));
            self.line(format!("{there} = select i1 {present}, ptr {ptr}, ptr {at}"));
            self.line(format!("{size} = select i1 {present}, i64 {len}, i64 {}", from.size));
            return (there, size, "true".into());
        }
        (ptr, len, present)
    }

    /// The place of the byte which says whether an index was SET in this call, as this program sees it.
    fn flag_place(&self, index: &cobaltite_ir::UnsetIndexRef) -> Place {
        Place {
            name: format!("(set {})", index.name),
            area: if index.owner == 0 { Area::Own } else { Area::Outer(index.owner) },
            address: index.flag,
            size: 1,
            kind: std::rc::Rc::new(Kind::Text),
            subscripts: Vec::new(),
            cut: None,
            slides: None,
            part: None,
            item: None,
        }
    }

    /// Whether the byte of the index of each call is 0 (not SET in this call) as an i1.
    fn flag_is_unset(&mut self, index: &cobaltite_ir::UnsetIndexRef) -> String {
        let p = self.flag_place(index);
        let a = self.place(&p);
        let byte = self.value();
        self.line(format!("{byte} = load i8, ptr {}", a.ptr));
        let unset = self.value();
        self.line(format!("{unset} = icmp eq i8 {byte}, 0"));
        unset
    }

    /// Tells (as `run.data.undefined-bytes`) that the index of each call was read before this call SET it, as
    /// `Machine::number` of the interpreter, where the program looks at it.
    fn check_unset_read(&mut self, p: &Place) {
        if p.item.is_some() || self.quiet_index > 0 {
            return;
        }
        let (up, owner) = match p.area {
            Area::Own => (0, self.program),
            Area::Outer(up) => (up, self.outer(up)),
            _ => return,
        };
        let Some(u) = self.programs[owner].unset_index_at(p.address) else { return };
        let index = cobaltite_ir::UnsetIndexRef { name: u.name.clone(), flag: u.flag, owner: up };
        let unset = self.flag_is_unset(&index);
        let (tell, after) = (self.label(), self.label());
        self.line(format!("br i1 {unset}, label %{tell}, label %{after}"));
        self.start(&tell);
        let text = self.text(&cobaltite_runtime::statements::index_not_set(&u.name, None));
        self.line(format!("call void @cbl_index_unset(ptr %ctx, i32 {text})"));
        self.line(format!("br label %{after}"));
        self.start(&after);
    }

    fn literal(&mut self, ty: u32, d: &Decimal) -> String {
        let bits = d.value as u128;
        let (lo, hi) = (bits as u64 as i64, (bits >> 64) as u64 as i64);
        self.call("i32", "cbl_n_literal", &format!("ptr %ctx, i32 {ty}, i64 {lo}, i64 {hi}, i32 {}", d.scale))
    }

    fn item(&mut self, ty: u32, p: &Place) -> String {
        self.check_unset_read(p);
        let a = self.place(p);
        let kind = self.t.kind(&p.kind);
        let name = self.text(&p.name);
        self.call("i32", "cbl_n_item", &format!("ptr %ctx, i32 {ty}, i32 {kind}, ptr {}, i64 {}, i32 {name}", a.ptr, a.len))
    }

    /// A number which is computed, with these numbers.
    fn expression(&mut self, e: &Expression, ty: u32, value: Option<&str>) -> String {
        match e {
            Expression::Number(n) | Expression::Float(n) => self.literal(ty, n),
            Expression::Item(p) => self.item(ty, p),
            Expression::Value(_) => value.expect("is only used after something was computed").to_string(),
            Expression::Function(f) => self.number_function(f, ty),
            Expression::Negate(e) => {
                let a = self.expression(e, ty, value);
                self.call("i32", "cbl_n_negate", &format!("ptr %ctx, i32 {a}"))
            }
            Expression::Binary { operator, left, right, form } => {
                let a = self.expression(left, ty, value);
                let b = self.expression(right, ty, value);
                let op = match operator {
                    Operator::Add => cobaltite_native::ADD,
                    Operator::Subtract => cobaltite_native::SUBTRACT,
                    Operator::Multiply => cobaltite_native::MULTIPLY,
                    Operator::Divide => cobaltite_native::DIVIDE,
                    Operator::Power => cobaltite_native::POWER,
                };
                let program = self.program;
                self.call("i32", "cbl_n_binary", &format!("ptr %ctx, i32 {program}, i32 {ty}, i32 {op}, i32 {a}, i32 {b}, i32 {}, i32 {}", form.integer, form.decimals))
            }
        }
    }

    /// A decimal, where it cannot need more digits than that, such as a subscript.
    fn evaluate(&mut self, e: &Expression) -> String {
        let decimal = cobaltite_native::DECIMAL;
        match (arithmetic::evaluated_with(self.rules(), e), e) {
            (Evaluated::Literal, Expression::Number(n) | Expression::Float(n)) => self.literal(decimal, n),
            (Evaluated::Item, Expression::Item(p)) => self.item(decimal, p),
            (Evaluated::With(n), _) => {
                let h = self.expression(e, numbers(n), None);
                self.call("i32", "cbl_n_decimal", &format!("ptr %ctx, i32 {h}"))
            }
            _ => unreachable!("is decided by the kind of expression"),
        }
    }

    /// The source of a MOVE or a comparison: its tag, index, bytes and length.
    fn source(&mut self, o: &Operand) -> (u32, String, String, String, u32) {
        let constant = match o {
            Operand::Item(p) => {
                let a = self.place(p);
                let kind = self.t.kind(&p.kind);
                let name = self.text(&p.name);
                return (cobaltite_native::ITEM, kind.to_string(), a.ptr, a.len, name);
            }
            Operand::Text(t) => Constant::Text(t.clone()),
            Operand::National(t) => Constant::National(t.clone()),
            Operand::Number(n, digits) => Constant::Number(*n, *digits),
            Operand::Figurative(f) => Constant::Figurative(f.clone()),
            Operand::Function(f) => {
                let id = self.text_function(f);
                return (cobaltite_native::RESULT, id, "null".into(), "0".into(), 0);
            }
        };
        let id = self.t.constant(constant);
        (cobaltite_native::CONSTANT, id.to_string(), "null".into(), "0".into(), 0)
    }

    // -- conditions ---------------------------------------------------------------

    /// [GC] After the order of two numbers is known: the run ends if the unused half byte of an item of them is not zero, where cobc may
    /// count it (`cobaltite_ir::unused_half`). Those which are compared in the code have none.
    fn halves_compared(&mut self, a: &Expression, b: &Expression) {
        if self.programs[self.program].unused_half != cobaltite_runtime::UnusedHalf::LeftOut {
            return;
        }
        for p in cobaltite_ir::unused_half::compared(a, b) {
            let x = self.place(p);
            let kind = self.t.kind(&p.kind);
            self.line(format!("call void @cbl_half_compared(ptr %ctx, i32 {kind}, ptr {}, i64 {})", x.ptr, x.len));
        }
    }

    fn condition(&mut self, c: &Condition, yes: &str, no: &str) {
        self.before_condition(c);
        let holds = match c {
            Condition::Always(b) => {
                self.line(format!("br label %{}", if *b { yes } else { no }));
                return;
            }
            Condition::Observed { decision, index, inner, .. } => {
                // Coverage (C2, MC/DC): what the simple condition gave, for the decision.
                if *decision == usize::MAX {
                    return self.condition(inner, yes, no);
                }
                let (t, f) = (self.label(), self.label());
                let program = self.program;
                self.condition(inner, &t, &f);
                self.start(&t);
                self.line(format!("call void @cbl_observe(ptr %ctx, i32 {program}, i32 {decision}, i32 {index}, i1 true)"));
                self.line(format!("br label %{yes}"));
                self.start(&f);
                self.line(format!("call void @cbl_observe(ptr %ctx, i32 {program}, i32 {decision}, i32 {index}, i1 false)"));
                self.line(format!("br label %{no}"));
                return;
            }
            Condition::Not(c) => return self.condition(c, no, yes),
            Condition::And(a, b) => {
                let middle = self.label();
                self.condition(a, &middle, no);
                self.start(&middle);
                return self.condition(b, yes, no);
            }
            Condition::Or(a, b) => {
                let middle = self.label();
                self.condition(a, yes, &middle);
                self.start(&middle);
                return self.condition(b, yes, no);
            }
            Condition::Numbers(a, relation, b) => {
                if let Some(holds) = self.inline_comparison(a, *relation, b) {
                    self.line(format!("br i1 {holds}, label %{yes}, label %{no}"));
                    return;
                }
                let order = match arithmetic::ordered_with(self.rules(), a, b) {
                    Ordered::Floating => {
                        let exact = cobaltite_native::EXACT;
                        let (x, y) = (self.expression(a, exact, None), self.expression(b, exact, None));
                        let first = matches!(a, Expression::Number(_));
                        self.call("i32", "cbl_order_floating", &format!("ptr %ctx, i32 {x}, i32 {y}, i1 {first}"))
                    }
                    Ordered::With(n) => {
                        let (x, y) = (self.expression(a, numbers(n), None), self.expression(b, numbers(n), None));
                        self.call("i32", "cbl_order", &format!("ptr %ctx, i32 {x}, i32 {y}"))
                    }
                    Ordered::Evaluated => {
                        let (x, y) = (self.evaluate(a), self.evaluate(b));
                        self.call("i32", "cbl_order", &format!("ptr %ctx, i32 {x}, i32 {y}"))
                    }
                };
                self.halves_compared(a, b);
                self.relation(&order, *relation)
            }
            Condition::Texts(a, relation, b) => {
                let program = self.program;
                let (sides, code) = (self.sides(a, b), relation_code(*relation));
                let order = self.call("i32", "cbl_compare", &format!("ptr %ctx, i32 {program}, {sides}, i32 {code}"));
                self.relation(&order, *relation)
            }
            // [MF] DBSPACE"MIXED" (HRCDRHCDIR2J): the DBCS space as a number of two bytes, the first one high.
            Condition::MixedTexts(a, relation, b, mixed) => {
                let (at, ai, ap, al, _) = self.source(a);
                let (bt, bi, bp, bl, _) = self.source(b);
                let program = self.program;
                let space = u16::from_be_bytes(mixed.space);
                let defined = u8::from(mixed.defined);
                let code = relation_code(*relation);
                let order = self.call(
                    "i32",
                    "cbl_compare_mixed",
                    &format!("ptr %ctx, i32 {program}, i32 {at}, i32 {ai}, ptr {ap}, i64 {al}, i32 {bt}, i32 {bi}, ptr {bp}, i64 {bl}, i32 {space}, i32 {defined}, i32 {code}"),
                );
                self.relation(&order, *relation)
            }
            // [MF] A THRU in the order of NATIVE"EBCDIC". The DBCS space as for the comparison before.
            Condition::MayBeBetween { low, high } => {
                let program = self.program;
                let mut half = |(subject, bound, mixed): &Half| {
                    let space = mixed.map_or(0, |m| u16::from_be_bytes(m.space));
                    format!("{}, i32 {space}", self.sides(subject, bound))
                };
                let low = half(low);
                let high = match high {
                    Some(high) => format!("i32 1, {}", half(high)),
                    None => "i32 0, i32 0, i32 0, ptr null, i64 0, i32 0, i32 0, ptr null, i64 0, i32 0, i32 0".to_string(),
                };
                self.call("i1", "cbl_may_be_between", &format!("ptr %ctx, i32 {program}, {low}, {high}"))
            }
            Condition::Class(p, class) => {
                let a = self.place(p);
                let kind = self.t.kind(&p.kind);
                let class = match class {
                    Class::Numeric => 0,
                    Class::Alphabetic => 1,
                    Class::AlphabeticLower => 2,
                    Class::AlphabeticUpper => 3,
                };
                self.call("i1", "cbl_class", &format!("ptr %ctx, i32 {kind}, ptr {}, i64 {}, i32 {class}", a.ptr, a.len))
            }
            Condition::AreaKept => self.call("i1", "cbl_area_kept", "ptr %ctx"),
            Condition::Failed | Condition::Succeeded => {
                let outcome = self.call("i32", "cbl_outcome", "ptr %ctx");
                let v = self.value();
                let wanted = if matches!(c, Condition::Failed) { 1 } else { 0 };
                self.line(format!("{v} = icmp eq i32 {outcome}, {wanted}"));
                v
            }
            Condition::Addresses(a, relation, b) => {
                let (a, b) = (self.address(a), self.address(b));
                let op = match relation {
                    Relation::Less => "ult",
                    Relation::LessOrEqual => "ule",
                    Relation::Equal => "eq",
                    Relation::NotEqual => "ne",
                    Relation::GreaterOrEqual => "uge",
                    Relation::Greater => "ugt",
                };
                let v = self.value();
                self.line(format!("{v} = icmp {op} i64 {a}, {b}"));
                v
            }
            Condition::Same(a, b) => {
                let x = self.place(a);
                let x_name = self.text(&a.name);
                let (y, y_len, y_name) = match b {
                    Some(b) => {
                        let y = self.place(b);
                        (y.ptr, y.len, self.text(&b.name))
                    }
                    None => ("null".to_string(), "0".to_string(), 0),
                };
                self.call("i1", "cbl_same", &format!("ptr %ctx, ptr {}, i64 {}, i32 {x_name}, ptr {y}, i64 {y_len}, i32 {y_name}", x.ptr, x.len))
            }
            Condition::Characters(p, all) => {
                let a = self.place(p);
                let class = self.t.constant(Constant::Text(all.to_vec()));
                self.call("i1", "cbl_characters", &format!("ptr %ctx, ptr {}, i64 {}, i32 {class}", a.ptr, a.len))
            }
            Condition::Like(a, b, how) => {
                let (at, ai, ap, al, _) = self.source(a);
                let (bt, bi, bp, bl, _) = self.source(b);
                let bits = how.left as u32 | (how.right as u32) << 1 | (how.any_case as u32) << 2 | (how.strip as u32) << 3;
                self.call("i1", "cbl_like", &format!("ptr %ctx, i32 {at}, i32 {ai}, ptr {ap}, i64 {al}, i32 {bt}, i32 {bi}, ptr {bp}, i64 {bl}, i32 {bits}"))
            }
            Condition::Switch(number, on) => {
                let is_on = self.call("i1", "cbl_switch", &format!("ptr %ctx, i32 {number}"));
                let v = self.value();
                self.line(format!("{v} = icmp eq i1 {is_on}, {on}"));
                v
            }
            Condition::Debugging => self.call("i1", "cbl_debugs", "ptr %perf"),
            Condition::Called => {
                let v = self.value();
                self.line(format!("{v} = xor i1 %main, true"));
                v
            }
            Condition::Omitted(_) => return self.unsupported("the omitted-argument condition (HRLHLHPDF60L)"),
            Condition::InstanceOf { .. } => return self.unsupported("the instance-of condition (HRLHLHPDF60M)"),
            Condition::Sql(outcome) => self.sql_ended(*outcome),
            Condition::Fail(text) => {
                self.fail(text);
                return;
            }
        };
        self.line(format!("br i1 {holds}, label %{yes}, label %{no}"));
    }

    /// The two operands of a comparison of characters as arguments, and the name of the number, which one of the two at most is.
    fn sides(&mut self, a: &Operand, b: &Operand) -> String {
        let (at, ai, ap, al, a_name) = self.source(a);
        let (bt, bi, bp, bl, b_name) = self.source(b);
        let name = if matches!(a, Operand::Item(p) if matches!(&*p.kind, Kind::Number(_))) { a_name } else { b_name };
        format!("i32 {at}, i32 {ai}, ptr {ap}, i64 {al}, i32 {bt}, i32 {bi}, ptr {bp}, i64 {bl}, i32 {name}")
    }

    fn relation(&mut self, order: &str, relation: Relation) -> String {
        let op = match relation {
            Relation::Less => "slt",
            Relation::LessOrEqual => "sle",
            Relation::Equal => "eq",
            Relation::NotEqual => "ne",
            Relation::GreaterOrEqual => "sge",
            Relation::Greater => "sgt",
        };
        let v = self.value();
        self.line(format!("{v} = icmp {op} i32 {order}, 0"));
        v
    }

    // -- operations ---------------------------------------------------------------

    /// `unchecked`: see [`Unchecked`]; [`Unchecked::CUT`] where it is not an arithmetic statement.
    fn store(&mut self, h: &str, to: &Place, rounded: bool, checked: bool, unchecked: Unchecked) {
        let a = self.place(to);
        let kind = self.t.kind(&to.kind);
        self.line(format!("call void @cbl_store(ptr %ctx, i32 {h}, i32 {kind}, ptr {}, i64 {}, i1 {rounded}, i1 {checked}, i32 {})", a.ptr, a.len, unchecked.bits()));
    }

    /// A statement starts to compute something in the runtime, with ON SIZE ERROR if `checked`.
    fn arithmetic(&mut self, checked: bool) {
        self.line(format!("call void @cbl_arithmetic(ptr %ctx, i1 {checked})"));
        self.in_arithmetic = true;
    }

    /// Computes, and goes on at `then` only if there was no size error.
    fn computed(&mut self, checked: bool) -> String {
        self.in_arithmetic = false;
        let program = self.program;
        let ok = self.call("i32", "cbl_computed", &format!("ptr %ctx, i32 {program}, i1 {checked}"));
        let (go, skip) = (self.label(), self.label());
        let b = self.value();
        self.line(format!("{b} = icmp ne i32 {ok}, 0"));
        self.line(format!("br i1 {b}, label %{go}, label %{skip}"));
        self.start(&go);
        skip
    }

    /// An operation; the copy BY CONTENT or BY VALUE of a whole formal parameter for a CALL, or for DELIMITED of a call
    /// prototype, is made only while the parameter is not omitted (HRLHLHPDF60L, general rule 1c), as `copies_omitted` of
    /// the interpreter.
    fn operation(&mut self, operation: &Operation) {
        let to = match operation {
            Operation::Move { from: Operand::Item(_), to } if to.len() == 1 => Some(&to[0]),
            Operation::String { into, .. } => Some(into),
            _ => None,
        };
        let copied = to.filter(|to| matches!(to.area, Area::Own)).and_then(|to| {
            self.programs[self.program].parameter_copies.iter().find(|(at, _)| *at == to.address).map(|&(_, n)| n)
        });
        let Some(n) = copied else { return self.operation_as_is(operation) };
        let mut present = self.parameter_if_present(n).2;
        // One which was omitted and which SET ADDRESS gave an address is copied, and refused at the CALL (`passed_on_argument`).
        if let Some(b) = self.programs[self.program].based.iter().position(|b| b.parameter == Some(n)) {
            let has = self.has_address(self.program, b);
            let either = self.value();
            self.line(format!("{either} = or i1 {present}, {has}"));
            present = either;
        }
        let (copy, after) = (self.label(), self.label());
        self.line(format!("br i1 {present}, label %{copy}, label %{after}"));
        self.start(&copy);
        self.operation_as_is(operation);
        self.line(format!("br label %{after}"));
        self.start(&after);
    }

    /// The formal parameter of this program which the argument of a CALL passes on whole, or is the copy of, by the rules
    /// which execute the omitted-argument condition, as `passes_omitted` of the interpreter: while it is omitted, the
    /// program which is called gets it omitted (HRLHLHPDF60L, general rule 1c).
    fn passed_on(&self, a: &cobaltite_ir::Argument) -> Option<usize> {
        let p = &self.programs[self.program];
        if a.is_copy {
            return p.parameter_copies.iter().find(|(at, _)| matches!(a.place.area, Area::Own) && *at == a.place.address).map(|&(_, n)| n);
        }
        if !matches!(a.passing, Passing::Reference) || a.place.address != 0 || a.place.part.is_some() || !a.place.subscripts.is_empty() {
            return None;
        }
        match a.place.area {
            Area::Parameter(n) => p.parameter_item(n).filter(|&i| a.place.item == Some(i)).map(|_| n),
            Area::Based(b) => p.based.get(b).filter(|b| a.place.item.is_some_and(|i| b.has(i))).and_then(|b| b.parameter).filter(|&n| p.parameter_item(n).is_some()),
            _ => None,
        }
    }

    /// Finds these places, and goes on with `then` only if each is there. The code is that of an operation if they always are.
    fn if_there(&mut self, places: &[&Place], then: impl FnOnce(&mut Self, Vec<Address>)) {
        if places.iter().all(|p| is_always_there(p)) {
            let found = places.iter().map(|p| self.place(p)).collect();
            return then(self, found);
        }
        // What is not there is left by a branch of the code, so the runtime is not asked, and subscripts are computed here.
        if places.iter().all(|p| self.found_in_code(p)) {
            let on = self.label();
            self.absent = Some(on.clone());
            let found = places.iter().map(|p| self.place(p)).collect();
            self.absent = None;
            then(self, found);
            self.line(format!("br label %{on}"));
            self.start(&on);
            return;
        }
        let (absent, there, on) = (self.label(), self.label(), self.label());
        self.line("call void @cbl_ask(ptr %ctx)");
        self.absent = Some(absent.clone());
        // The runtime looks for all numbers, as it notes which one is no occurrence.
        self.in_arithmetic = true;
        let found = places.iter().map(|p| self.place(p)).collect();
        self.in_arithmetic = false;
        self.absent = None;
        let is_there = self.call("zeroext i1", "cbl_asked", "ptr %ctx");
        self.line(format!("br i1 {is_there}, label %{there}, label %{on}"));
        self.start(&absent);
        self.call("zeroext i1", "cbl_asked", "ptr %ctx");
        self.line(format!("br label %{on}"));
        self.start(&there);
        then(self, found);
        self.line(format!("br label %{on}"));
        self.start(&on);
    }

    /// Asks the point URR061 if the two operands of a pair, which are at `a` and `b`, share a byte.
    fn shares(&mut self, statement: u32, p: &cobaltite_ir::shared::Pair, a: (&str, &str), b: &Address) {
        let names = (self.text(&p.a.name), self.text(&p.b.name));
        let allows = p.allows.code();
        self.line(format!(
            "call void @cbl_shares(ptr %ctx, i32 {allows}, i32 {statement}, i32 {}, ptr {}, i64 {}, i32 {}, ptr {}, i64 {})",
            names.0, a.0, a.1, names.1, b.ptr, b.len
        ));
    }

    /// Finds the first operand of a pair whose second one is found later.
    fn first_of_pair(&mut self, p: &Place) -> FirstOfPair {
        if is_always_there(p) {
            let a = self.place(p);
            return FirstOfPair::At(a.ptr, a.len);
        }
        let (ptr, len) = (self.alloca("ptr"), self.alloca("i64"));
        // Without bytes it shares none.
        self.line(format!("store ptr null, ptr {ptr}"));
        self.line(format!("store i64 0, ptr {len}"));
        self.if_there(&[p], |g, found| {
            g.line(format!("store ptr {}, ptr {ptr}", found[0].ptr));
            g.line(format!("store i64 {}, ptr {len}", found[0].len));
        });
        FirstOfPair::IfThere(ptr, len)
    }

    /// Before the receiver `n` of an operation is changed: the pairs which are asked then, as `shares_late` of the interpreter.
    fn shares_late(&mut self, late: &mut [LateShares], n: usize) {
        for (statement, p, first) in late {
            let when = p.late.expect("asked late");
            if when.first == Some(n) {
                *first = Some(self.first_of_pair(&p.a));
            }
            if when.second != n {
                continue;
            }
            match first.clone().expect("found before") {
                FirstOfPair::At(ptr, len) => self.if_there(&[&p.b], |g, b| g.shares(*statement, p, (&ptr, &len), &b[0])),
                FirstOfPair::IfThere(ptr, len) => {
                    let (at, size) = (self.value(), self.value());
                    self.line(format!("{at} = load ptr, ptr {ptr}"));
                    self.line(format!("{size} = load i64, ptr {len}"));
                    self.if_there(&[&p.b], |g, b| g.shares(*statement, p, (&at, &size), &b[0]));
                }
            }
        }
    }

    /// Whether a look stands between the receivers of this operation: then the runtime computes.
    fn has_turns(&self, operation: &Operation) -> bool {
        self.follows_not_known && cobaltite_ir::when::first_at_turn(operation) != usize::MAX
    }

    fn operation_as_is(&mut self, operation: &Operation) {
        let program = self.program;
        self.check_known_in(operation, Moment::Before);
        // MOVE of an item, or of a function which moves the characters of its argument.
        let moves_not_known = self.follows_not_known && !cobaltite_ir::unknown::moved_on(operation, &self.programs[program]).is_empty();
        match operation {
            Operation::Move { from, to } => {
                let (tag, id, ptr, len, name) = self.source(from);
                self.line(format!("call void @cbl_move_from(ptr %ctx, i32 {tag}, i32 {id}, ptr {ptr}, i64 {len}, i32 {name})"));
                if let Some((p, size)) = cobaltite_ir::held::copied_part(operation) {
                    let part = p.part.as_ref().expect("it is a part");
                    let start = self.evaluate(&part.start);
                    self.line(format!("call void @cbl_copy_fits(ptr %ctx, i32 {name}, i32 {start}, i64 {}, i64 {size})", part.width));
                }
                // [GC] run.zoned-moves, as the interpreter: the source may be rewritten where it is if no target can move it.
                let fixed = to.len() <= 1 || matches!(from, Operand::Item(p) if p.subscripts.is_empty() && p.slides.is_none() && p.cut.is_none() && p.part.is_none());
                self.line(format!("call void @cbl_move_rewrites(ptr %ctx, i1 {fixed})"));
                let carries = self.carry_take(operation, from, to, &ptr, &len);
                if moves_not_known {
                    self.line(match from {
                        Operand::Function(_) => format!("call void @cbl_not_known_take_result(ptr %ctx, i32 {id})"),
                        _ => format!("call void @cbl_not_known_take(ptr %ctx, ptr {ptr}, i64 {len})"),
                    });
                }
                let mut late = std::mem::take(&mut self.late_shares);
                let again = from.is_read_again(self.rules(), to);
                for (i, t) in to.iter().enumerate() {
                    self.look_at_turn(operation, i);
                    self.shares_late(&mut late, i);
                    if again && i > 0 {
                        // Where it is, and how long, are found again too.
                        let (tag, id, ptr, len, name) = self.source(from);
                        self.line(format!("call void @cbl_move_from(ptr %ctx, i32 {tag}, i32 {id}, ptr {ptr}, i64 {len}, i32 {name})"));
                        self.line(format!("call void @cbl_move_rewrites(ptr %ctx, i1 {fixed})"));
                        self.carry_take(operation, from, to, &ptr, &len);
                        if moves_not_known {
                            self.line(format!("call void @cbl_not_known_take(ptr %ctx, ptr {ptr}, i64 {len})"));
                        }
                    }
                    let a = self.place(t);
                    let kind = self.t.kind(&t.kind);
                    let to_name = self.text(&t.name);
                    match self.programs[program].byte_moves {
                        Some(by_bytes) if matches!(from, Operand::Item(_)) => {
                            self.line(format!("call void @cbl_move_to_mf(ptr %ctx, i32 {kind}, ptr {}, i64 {}, i1 {by_bytes}, i32 {to_name})", a.ptr, a.len))
                        }
                        _ if self.programs[program].fills_forward && matches!(from, Operand::Item(_)) => {
                            self.line(format!("call void @cbl_move_to_ibm(ptr %ctx, i32 {kind}, ptr {}, i64 {}, i32 {to_name})", a.ptr, a.len))
                        }
                        _ => self.line(format!("call void @cbl_move_to(ptr %ctx, i32 {kind}, ptr {}, i64 {}, i32 {to_name})", a.ptr, a.len)),
                    }
                    if carries {
                        self.carry_put(t, &a.ptr, &a.len);
                    }
                    if moves_not_known {
                        let is_number = matches!(from, Operand::Item(p) if cobaltite_ir::unknown::moves_number(&self.programs[program], p, t));
                        self.line(format!("call void @cbl_not_known_put(ptr %ctx, ptr {}, i64 {}, i1 {is_number})", a.ptr, a.len));
                    }
                }
            }
            Operation::Compute { value, stores, checked, continues, unchecked } if self.late_shares.is_empty() && !self.has_turns(operation) && self.inline_compute(value, stores, *checked, *continues, *unchecked) => {}
            Operation::Compute { value, stores, checked, continues, unchecked } => {
                let failed = self.call("i1", "cbl_compute_start", &format!("ptr %ctx, i1 {continues}"));
                let ty = numbers(arithmetic::computed_with(self.rules(), value, stores));
                self.arithmetic(*checked);
                let v = self.expression(value, ty, None);
                let end = self.computed(*checked);
                let mut late = std::mem::take(&mut self.late_shares);
                for (n, s) in stores.iter().enumerate() {
                    self.look_at_turn(operation, n);
                    self.shares_late(&mut late, n);
                    match &s.with {
                        None => self.store(&v, &s.to, s.rounded, *checked, s.unchecked(*unchecked)),
                        Some(e) => {
                            self.arithmetic(*checked);
                            let n = self.expression(e, ty, Some(&v));
                            let next = self.computed(*checked);
                            self.store(&n, &s.to, s.rounded, *checked, s.unchecked(*unchecked));
                            self.line(format!("br label %{next}"));
                            self.start(&next);
                        }
                    }
                }
                self.line(format!("br label %{end}"));
                self.start(&end);
                self.line(format!("call void @cbl_compute_end(ptr %ctx, i1 {failed})"));
            }
            Operation::Divide { dividend, divisor, quotient, remainder, of_stored, checked, unchecked } => {
                self.line("call void @cbl_succeed(ptr %ctx)");
                let mut late = std::mem::take(&mut self.late_shares);
                let kind = self.t.kind(&quotient.to.kind);
                match arithmetic::divided_with(self.rules()) {
                    Some(n) => {
                        let ty = numbers(n);
                        self.arithmetic(*checked);
                        let a = self.expression(dividend, ty, None);
                        let b = self.expression(divisor, ty, None);
                        let q = self.call("i32", "cbl_whole_quotient", &format!("ptr %ctx, i32 {a}, i32 {b}"));
                        let end = self.computed(*checked);
                        let r = self.call("i32", "cbl_remainder", &format!("ptr %ctx, i32 {a}, i32 {b}, i32 {q}, i32 {kind}, i1 {of_stored}"));
                        self.look_at_turn(operation, 0);
                        self.shares_late(&mut late, 0);
                        self.store(&q, &quotient.to, quotient.rounded, *checked, quotient.unchecked(*unchecked));
                        let puts = self.call("i1", "cbl_puts_remainder", &format!("ptr %ctx, i32 {program}"));
                        let put = self.label();
                        self.line(format!("br i1 {puts}, label %{put}, label %{end}"));
                        self.start(&put);
                        self.look_at_turn(operation, 1);
                        self.shares_late(&mut late, 1);
                        self.store(&r, remainder, false, *checked, *unchecked);
                        self.line(format!("br label %{end}"));
                        self.start(&end);
                    }
                    None => {
                        self.arithmetic(*checked);
                        let a = self.evaluate(dividend);
                        let b = self.evaluate(divisor);
                        let end = self.computed(*checked);
                        let (qs, rs) = (self.alloca("i32"), self.alloca("i32"));
                        let ok = self.call(
                            "i32",
                            "cbl_limited_division",
                            &format!("ptr %ctx, i32 {program}, i32 {a}, i32 {b}, i32 {kind}, i1 {}, i1 {checked}, ptr {qs}, ptr {rs}, i1 {of_stored}", quotient.rounded),
                        );
                        let (go, b2) = (self.label(), self.value());
                        self.line(format!("{b2} = icmp ne i32 {ok}, 0"));
                        self.line(format!("br i1 {b2}, label %{go}, label %{end}"));
                        self.start(&go);
                        let (q, r) = (self.value(), self.value());
                        self.line(format!("{q} = load i32, ptr {qs}"));
                        self.line(format!("{r} = load i32, ptr {rs}"));
                        self.look_at_turn(operation, 0);
                        self.shares_late(&mut late, 0);
                        self.store(&q, &quotient.to, quotient.rounded, *checked, quotient.unchecked(*unchecked));
                        let outcome = self.call("i32", "cbl_outcome", "ptr %ctx");
                        let (put, is_ok) = (self.label(), self.value());
                        self.line(format!("{is_ok} = icmp eq i32 {outcome}, 0"));
                        self.line(format!("br i1 {is_ok}, label %{put}, label %{end}"));
                        self.start(&put);
                        self.look_at_turn(operation, 1);
                        self.shares_late(&mut late, 1);
                        self.store(&r, remainder, false, *checked, *unchecked);
                        self.line(format!("br label %{end}"));
                        self.start(&end);
                    }
                }
            }
            Operation::Display { items, newline, to_errors, file } => {
                items.iter().for_each(|i| self.display(i));
                if let Some((file, width)) = file {
                    let Some((index, areas)) = self.file_areas(*file) else { return };
                    self.line(format!("call void @cbl_display_file(ptr %ctx, i32 {program}, i32 {index}, ptr {areas}, i1 {newline}, i64 {width})"));
                    return;
                }
                self.line(format!("call void @cbl_display_end(ptr %ctx, i32 {program}, i1 {newline}, i1 {to_errors})"));
            }
            Operation::Accept { to, from } => {
                let record = match from {
                    Input::Line => 0,
                    Input::Records => Input::RECORD,
                    Input::File(file) => {
                        let a = self.place(to);
                        let name = self.text(&to.name);
                        let Some((index, areas)) = self.file_areas(*file) else { return };
                        self.line(format!("call void @cbl_accept_file(ptr %ctx, i32 {program}, i32 {index}, ptr {areas}, ptr {}, i64 {}, i32 {name})", a.ptr, a.len));
                        return;
                    }
                    Input::EscapeKey => {
                        let a = self.place(to);
                        let kind = self.t.kind(&to.kind);
                        self.line(format!("call void @cbl_accept_escape_key(ptr %ctx, i32 {kind}, ptr {}, i64 {})", a.ptr, a.len));
                        return;
                    }
                    _ => {
                        let what = from.clock().expect("is the date or the time") as u32;
                        let a = self.place(to);
                        let kind = self.t.kind(&to.kind);
                        self.line(format!("call void @cbl_accept_clock(ptr %ctx, i32 {what}, i32 {kind}, ptr {}, i64 {})", a.ptr, a.len));
                        return;
                    }
                };
                let a = self.place(to);
                let kind = self.t.kind(&to.kind);
                let name = self.text(&to.name);
                self.line(format!("call void @cbl_accept(ptr %ctx, i32 {program}, i32 {kind}, ptr {}, i64 {}, i32 {name}, i64 {record})", a.ptr, a.len));
            }
            Operation::Fill { to, pieces } => {
                let a = self.place(to);
                self.fills(&a, &to.name, a.fixed, pieces);
                let Some(size) = a.fixed else {
                    for (offset, bytes) in pieces {
                        let from = self.bytes_global(bytes);
                        self.line(format!("call void @cbl_fill(ptr %ctx, ptr {}, i64 {}, i64 {offset}, ptr {from}, i64 {})", a.ptr, a.len, bytes.len()));
                    }
                    return;
                };
                for (offset, bytes) in pieces {
                    // There is less of a table with fewer occurrences.
                    let end = size.min(offset + bytes.len());
                    if *offset < end {
                        let from = self.bytes_global(&bytes[..end - offset]);
                        let at = self.value();
                        self.line(format!("{at} = getelementptr i8, ptr {}, i64 {offset}", a.ptr));
                        self.line(format!("call void @llvm.memcpy.p0.p0.i64(ptr {at}, ptr {from}, i64 {}, i1 false)", end - offset));
                        // INITIALIZE leaves FILLER as it was, so what was not known stays so. The marks of undefined bytes went in `fills`.
                        self.knows(&at, &(end - offset).to_string());
                    }
                }
            }
            Operation::Alter { paragraph, to } => {
                self.line(format!("store i32 {to}, ptr @alt{program}.{paragraph}"));
            }
            Operation::Shares { statement, pairs } => {
                let statement = self.text(statement);
                for p in pairs.iter() {
                    if let Some(late) = p.late {
                        let first = late.first.is_none().then(|| self.first_of_pair(&p.a));
                        self.late_shares.push((statement, p.clone(), first));
                        continue;
                    }
                    self.if_there(&[&p.a, &p.b], |g, found| g.shares(statement, p, (&found[0].ptr, &found[0].len), &found[1]));
                }
            }
            Operation::Fail(text) => {
                self.fail(text);
                let after = self.label();
                self.start(&after);
            }
            Operation::Count(probe) => self.line(format!("call void @cbl_count(ptr %ctx, i32 {program}, i32 {probe})")),
            Operation::SaveFrame(n) => self.line(format!("call void @cbl_save_frame(ptr %perf, ptr @m{program}, i32 {n})")),
            Operation::RestoreFrame(n) => self.line(format!("call void @cbl_restore_frame(ptr %perf, ptr @m{program}, i32 {n})")),
            Operation::ForgetException => {}
            Operation::FreeRecordLocks => self.line("call void @cbl_free_record_locks(ptr %ctx)"),
            Operation::Open { file, mode, no_rewind, locking, reversed } => {
                let Some((index, areas)) = self.file_areas(*file) else { return };
                let mode = match mode {
                    OpenMode::Input if *reversed => cobaltite_native::INPUT_REVERSED,
                    OpenMode::Input => cobaltite_native::INPUT,
                    OpenMode::Output => cobaltite_native::OUTPUT,
                    OpenMode::Both => cobaltite_native::BOTH,
                    OpenMode::Extend => cobaltite_native::EXTEND,
                };
                let locking = match locking {
                    None => 0,
                    Some(cobaltite_runtime::one_path::Locking::Exclusive) => 1,
                    Some(cobaltite_runtime::one_path::Locking::Records { is_manual }) => if *is_manual { 6 } else { 2 },
                    Some(cobaltite_runtime::one_path::Locking::NoOther) => 3,
                    Some(cobaltite_runtime::one_path::Locking::ReadOnly) => 4,
                    Some(cobaltite_runtime::one_path::Locking::AllOther) => 5,
                };
                let linage = self.programs[program].files[*file].linage.as_ref();
                let pending = self.call("i1", "cbl_open", &format!("ptr %ctx, i32 {index}, ptr {areas}, i32 {mode}, i1 {no_rewind}, i32 {locking}"));
                if let Some(l) = linage {
                    let (page, after) = (self.label(), self.label());
                    self.line(format!("br i1 {pending}, label %{page}, label %{after}"));
                    self.start(&page);
                    self.page(l);
                    self.line(format!("call void @cbl_open_page(ptr %ctx, i32 {index}, ptr {areas})"));
                    self.line(format!("br label %{after}"));
                    self.start(&after);
                }
            }
            Operation::Close { file, how } => {
                let Some((index, areas)) = self.file_areas(*file) else { return };
                let how = match how {
                    Closing::Simple => cobaltite_native::SIMPLE,
                    Closing::Lock => cobaltite_native::LOCK,
                    Closing::NoRewind => cobaltite_native::NO_REWIND,
                    Closing::Reel => cobaltite_native::REEL,
                };
                self.line(format!("call void @cbl_close(ptr %ctx, i32 {index}, ptr {areas}, i32 {how})"));
            }
            Operation::DeleteFile { file } => {
                let Some((index, areas)) = self.file_areas(*file) else { return };
                self.line(format!("call void @cbl_delete_file(ptr %ctx, i32 {index}, ptr {areas})"));
            }
            Operation::Read { file, by, handled, lock, is_named } => {
                let is_unnamed = !is_named && matches!(by, Reading::Key(_));
                let (by, key) = match by {
                    Reading::Next => (cobaltite_native::NEXT, 0),
                    Reading::Previous => (cobaltite_native::PREVIOUS, 0),
                    Reading::Key(k) => (cobaltite_native::BY_KEY, *k),
                };
                let Some((index, areas)) = self.file_areas(*file) else { return };
                let (lock, retries) = (lock.phrase as u32, lock.retries);
                self.unnamed_key(*file, &index, is_unnamed);
                self.line(format!("call void @cbl_read(ptr %ctx, i32 {index}, ptr {areas}, i32 {by}, i32 {key}, i1 {handled}, i32 {lock}, i1 {retries})"));
            }
            Operation::Write { file, record, advance, before, handled } => {
                let (kind, lines) = match advance {
                    None => (cobaltite_native::NO_ADVANCING, "0".to_string()),
                    Some(Advance::Page) => (cobaltite_native::PAGE, "0".to_string()),
                    Some(Advance::Lines(e)) => (cobaltite_native::LINES, self.evaluate(e)),
                };
                let Some(index) = self.file_index(*file) else { return };
                // As this program describes the file: another one can write an EXTERNAL file with ADVANCING.
                use cobaltite_ir::externals::PlainWrite;
                let own = &self.programs[program];
                let plain = match cobaltite_ir::externals::plain_write(own, &own.files[*file]) {
                    PlainWrite::Written => cobaltite_native::PLAIN_WRITTEN,
                    PlainWrite::Point => cobaltite_native::PLAIN_POINT,
                    PlainWrite::Refused => cobaltite_native::PLAIN_REFUSED,
                };
                self.line(format!("call void @cbl_write_begin(ptr %ctx, i32 {index}, i32 {kind}, i32 {lines}, i1 {before}, i32 {plain}, i32 {program})"));
                let own = &self.programs[program].files[*file];
                if let Some(l) = own.linage.as_ref() {
                    let turns = self.call("i1", "cbl_turns_page", &format!("ptr %ctx, i32 {index}"));
                    let (page, after) = (self.label(), self.label());
                    self.line(format!("br i1 {turns}, label %{page}, label %{after}"));
                    self.start(&page);
                    self.before_page(own);
                    self.page(l);
                    self.line(format!("br label %{after}"));
                    self.start(&after);
                }
                let a = self.place(record);
                let Some((index, areas)) = self.file_areas(*file) else { return };
                self.line(format!("call void @cbl_write(ptr %ctx, i32 {index}, ptr {areas}, ptr {}, i64 {}, i1 {handled})", a.ptr, a.len));
            }
            Operation::Rewrite { file, record, handled } => {
                let a = self.place(record);
                let Some((index, areas)) = self.file_areas(*file) else { return };
                self.line(format!("call void @cbl_rewrite(ptr %ctx, i32 {index}, ptr {areas}, ptr {}, i64 {}, i1 {handled})", a.ptr, a.len));
            }
            Operation::Delete { file, handled } => {
                let Some((index, areas)) = self.file_areas(*file) else { return };
                self.line(format!("call void @cbl_delete(ptr %ctx, i32 {index}, ptr {areas}, i1 {handled})"));
            }
            Operation::Start { file, key, length, size, relation, handled, is_named } => {
                let relation = match relation {
                    Start::Less => 0,
                    Start::LessOrEqual => 1,
                    Start::Equal => 2,
                    Start::GreaterOrEqual => 3,
                    Start::Greater => 4,
                };
                let size = size.as_ref().map(|s| self.evaluate(s));
                let Some((index, areas)) = self.file_areas(*file) else { return };
                let length = match size {
                    Some(size) => self.call("i64", "cbl_key_size", &format!("ptr %ctx, i32 {index}, i32 {key}, i32 {size}, i32 {program}")),
                    None => length.to_string(),
                };
                self.unnamed_key(*file, &index, !is_named);
                self.line(format!("call void @cbl_start_key(ptr %ctx, i32 {index}, ptr {areas}, i32 {key}, i64 {length}, i32 {relation}, i1 {handled})"));
            }
            Operation::Unlock { file, open_needed } => {
                let Some((index, areas)) = self.file_areas(*file) else { return };
                self.line(format!("call void @cbl_unlock(ptr %ctx, i32 {index}, ptr {areas}, i1 {open_needed})"));
            }
            Operation::String { items, into, pointer } => self.string(items, into, pointer.as_ref()),
            Operation::Unstring { from, delimiters, into, pointer, tally } => self.unstring(from, delimiters, into, pointer.as_ref(), tally.as_ref()),
            Operation::Tally { item, phrases } => {
                match item {
                    Operand::Item(p) => self.inspect_start(p),
                    o => {
                        let text = self.operand(o);
                        self.line(format!("call void @cbl_inspect_start_text(ptr %ctx, i1 {}, {text})", o.is_national()));
                    }
                }
                for (phrase, _) in phrases {
                    self.inspect_phrase(phrase);
                }
                self.line(format!("call void @cbl_inspect_search(ptr %ctx, i32 {program}, i1 false)"));
                for (n, (_, counter)) in phrases.iter().enumerate() {
                    let c = self.counter(Some(counter));
                    self.line(format!("call void @cbl_inspect_tallied(ptr %ctx, i32 {n}, {c})"));
                }
            }
            Operation::Replace { item, phrases } => {
                self.inspect_start(item);
                for (phrase, by) in phrases {
                    self.inspect_phrase(phrase);
                    self.inspect_operand(4, by);
                }
                self.line(format!("call void @cbl_inspect_search(ptr %ctx, i32 {program}, i1 true)"));
                let c = self.counter(Some(item));
                self.line(format!("call void @cbl_inspect_put(ptr %ctx, i1 false, {c})"));
            }
            Operation::Convert { item, from, to, region } => {
                self.inspect_start(item);
                self.inspect_operand(3, from);
                self.inspect_operand(5, to);
                self.inspect_region(region);
                let c = self.counter(Some(item));
                self.line(format!("call void @cbl_inspect_put(ptr %ctx, i1 true, {c})"));
            }
            Operation::Cancel { programs } => {
                for p in programs {
                    self.cancel(p);
                }
            }
            Operation::CheckOccurrences { cut, name } => {
                let name = self.text(name);
                self.left_out(std::slice::from_ref(cut), name);
            }
            Operation::Pause { text } => {
                // What DISPLAY would show of it, which the runtime shows.
                self.display(text);
                let program = self.program;
                self.line(format!("call void @cbl_pause(ptr %ctx, i32 {program})"));
            }
            // [MF] SWITCH-TYPE"1": with more than one program a switch which one sets is its own, which the
            // switches of the run here are not (HRCDRHCDIR6V).
            Operation::Switch { .. } if self.programs[self.program].own_switches && self.programs.len() > 1 => {
                self.refuse("SET of a switch where each program has switches of its own (SWITCH-TYPE\"1\" of Micro Focus) and the run has more than one program");
            }
            // [MF] SWITCH-TYPE"2": what a program changed is lost when it ends before another is called (HRCDRHCDIR6V), which
            // the interpreter refuses where a switch is read so; compiled code does not check it.
            Operation::Switch { .. } if self.programs[self.program].iso_switches && self.programs.len() > 1 => {
                self.refuse("SET of a switch where the programs share them as ISO 2002 has it (SWITCH-TYPE\"2\" of Micro Focus) and the run has more than one program: what a program changed is lost when it ends before another is called, which only the interpreter checks (HRCDRHCDIR6V)");
            }
            Operation::Switch { number, on } => self.line(format!("call void @cbl_set_switch(ptr %ctx, i32 {number}, i1 {on})")),
            Operation::SortBegin { file, after } => {
                let Some(f) = self.file_index(*file) else { return };
                let r = self.sort_return();
                self.line(format!("call void @cbl_sort_begin(ptr %ctx, ptr %perf, i32 {f}, i32 {after}, ptr {r})"));
            }
            Operation::SortUsing { file, from, merges } => {
                let Some(f) = self.file_index(*file) else { return };
                let Some((from, areas)) = self.file_areas(*from) else { return };
                let keys = merges.as_ref().map_or(-1, |k| self.sort_keys(k) as i64);
                let r = self.sort_return();
                self.line(format!("call void @cbl_sort_using(ptr %ctx, i32 {f}, i32 {from}, ptr {areas}, i32 {keys}, ptr {r})"));
            }
            Operation::SortRecords { file, keys } => {
                let Some(f) = self.file_index(*file) else { return };
                let keys = self.sort_keys(keys);
                self.line(format!("call void @cbl_sort_records(ptr %ctx, i32 {f}, i32 {keys})"));
            }
            Operation::SortGiving { file, to, is_merge } => {
                let Some(f) = self.file_index(*file) else { return };
                let Some((to, areas)) = self.file_areas(*to) else { return };
                let r = self.sort_return();
                self.line(format!("call void @cbl_sort_giving(ptr %ctx, i32 {f}, i32 {to}, ptr {areas}, ptr {r}, i1 {is_merge})"));
            }
            Operation::SortDeclared { file, is_merge } => {
                let Some((f, areas)) = self.file_areas(*file) else { return };
                self.line(format!("call void @cbl_sort_declared(ptr %ctx, i32 {f}, ptr {areas}, i1 {is_merge})"));
            }
            Operation::SortEnd { file } => {
                let Some(f) = self.file_index(*file) else { return };
                let r = self.sort_return();
                self.line(format!("call void @cbl_sort_end(ptr %ctx, i32 {f}, ptr {r})"));
            }
            Operation::SortTable { table, stride, keys } => {
                let a = self.place(table);
                let keys = self.sort_keys(keys);
                self.line(format!("call void @cbl_sort_table(ptr %ctx, ptr {}, i64 {}, i64 {stride}, i32 {keys})", a.ptr, a.len));
            }
            Operation::Release { file, record } => {
                let Some(f) = self.file_index(*file) else { return };
                let program = self.program;
                let place = if self.programs[program].rules.sorts_whole_area { &self.programs[program].files[*file].record } else { record };
                let Some(areas) = self.areas_with_length(*file) else { return };
                let a = self.place(place);
                self.line(format!("call void @cbl_release(ptr %ctx, i32 {f}, ptr {areas}, ptr {}, i64 {})", a.ptr, a.len));
            }
            Operation::Return { file } => {
                let Some(f) = self.file_index(*file) else { return };
                let program = self.program;
                let Some(areas) = self.areas_with_length(*file) else { return };
                let a = self.place(&self.programs[program].files[*file].record);
                self.line(format!("call void @cbl_return_record(ptr %ctx, i32 {f}, ptr {areas}, ptr {}, i64 {})", a.ptr, a.len));
            }
            Operation::Print { file, lines, text } => {
                let Some((index, areas)) = self.file_areas(*file) else { return };
                let h = self.evaluate(lines);
                let (ptr, len) = match text {
                    Some(t) => {
                        let a = self.place(t);
                        (a.ptr, a.len)
                    }
                    None => ("null".to_string(), "0".to_string()),
                };
                self.line(format!("call void @cbl_print(ptr %ctx, i32 {index}, ptr {areas}, i32 {h}, ptr {ptr}, i64 {len})"));
            }
            Operation::PrintPage { file, starts } => {
                let Some((index, areas)) = self.file_areas(*file) else { return };
                self.line(format!("call void @cbl_print_page(ptr %ctx, i32 {index}, ptr {areas}, i1 {starts})"));
            }
            Operation::Receive { cd, into, segment, waits } => {
                let area = self.cd_area(*cd);
                let a = self.place(into);
                self.line(format!("call void @cbl_receive(ptr %ctx, i32 {program}, i32 {cd}, ptr {area}, ptr {}, i64 {}, i1 {segment}, i1 {waits})", a.ptr, a.len));
            }
            Operation::MessageCount { cd } => {
                let area = self.cd_area(*cd);
                self.line(format!("call void @cbl_message_count(ptr %ctx, i32 {program}, i32 {cd}, ptr {area})"));
            }
            Operation::Send { cd, from, end, advance, before, replacing } => self.send(*cd, from.as_ref(), end, advance.as_ref(), *before, *replacing),
            Operation::Purge { cd } => {
                let area = self.cd_area(*cd);
                self.line(format!("call void @cbl_purge(ptr %ctx, i32 {program}, i32 {cd}, ptr {area})"));
            }
            Operation::SwitchPaths { cd, on, paths, key } => {
                let area = self.cd_area(*cd);
                let key = self.operand(key);
                self.line(format!("call void @cbl_outside_operand(ptr %ctx, {key})"));
                let paths = cobaltite_native::communication::PATHS.iter().position(|p| p == paths).expect("is one of them");
                self.line(format!("call void @cbl_switch_paths(ptr %ctx, i32 {program}, i32 {cd}, ptr {area}, i1 {on}, i32 {paths})"));
            }
            Operation::DisplayOnScreen(all) => self.screen(screens::OnScreen::Display(all)),
            Operation::AcceptOnScreen(form) => self.screen(screens::OnScreen::Accept(form)),
            Operation::CallForScreen(call) => self.screen(screens::OnScreen::Call(call)),
            Operation::Sql(s) => self.sql(s),
            Operation::Markup(m) => self.markup(m),
            Operation::Outside(what) => self.outside(what),
            Operation::Point { to, at } => {
                let mut late = std::mem::take(&mut self.late_shares);
                let address = self.address(at);
                for (n, p) in to.iter().enumerate() {
                    self.look_at_turn(operation, n);
                    self.shares_late(&mut late, n);
                    self.put_address(p, &address);
                }
                self.note_numbers(None);
            }
            Operation::PointBy { pointer, by } => {
                let mut late = std::mem::take(&mut self.late_shares);
                self.shares_late(&mut late, 0);
                let h = self.evaluate(by);
                let a = self.place(pointer);
                let address = self.call("i64", "cbl_get_address", &format!("ptr {}, i64 {}, i1 {}", a.ptr, a.len, is_little(pointer)));
                // For Micro Focus the pointer has to stay in its record, as in the interpreter.
                let moved = match self.rules().pointers {
                    cobaltite_ir::Pointers::MicroFocus => {
                        let name = self.text(&pointer.name);
                        self.call("i64", "cbl_moved_address_within", &format!("ptr %ctx, i64 {address}, i32 {h}, i32 {name}"))
                    }
                    _ => self.call("i64", "cbl_moved_address", &format!("ptr %ctx, i64 {address}, i32 {h}")),
                };
                self.put_address(pointer, &moved);
            }
            Operation::Allocate { size, first, pieces, to } => self.allocate(size, first.as_ref(), pieces, to),
            Operation::Free { pointer } => {
                let a = self.place(pointer);
                let name = self.text(&pointer.name);
                let program = self.program;
                self.line(format!("call void @cbl_free(ptr %ctx, i32 {program}, ptr {}, i64 {}, i1 {}, i32 {name})", a.ptr, a.len, is_little(pointer)));
            }
            Operation::SetObject { class: Some(c), returned: true, .. } if !self.programs.iter().any(|p| matches!(&p.unit, Unit::Class { name, .. } if name == c)) => {}
            // Where the CALL or INVOKE put it, as `check_returned` of the interpreter: a subscript can have changed since.
            // Nowhere if it is a parameter which was omitted, passed on as the first argument (call convention 1024): `place`
            // then ends the run.
            Operation::SetObject { to, class: Some(class), returned: true, .. } => {
                let (put, is_nowhere) = (self.value(), self.value());
                let (nowhere, somewhere) = (self.label(), self.label());
                self.line(format!("{put} = load ptr, ptr @returned_at"));
                self.line(format!("{is_nowhere} = icmp eq ptr {put}, null"));
                self.line(format!("br i1 {is_nowhere}, label %{nowhere}, label %{somewhere}"));
                self.start(&nowhere);
                let own = self.place(to).ptr;
                self.line(format!("store ptr {own}, ptr @returned_at"));
                self.line(format!("br label %{somewhere}"));
                self.start(&somewhere);
                let at = self.value();
                self.line(format!("{at} = load ptr, ptr @returned_at"));
                let (size, name, class) = (to.size, self.text(&to.name), self.text(class));
                self.line(format!("call void @cbl_set_object(ptr %ctx, ptr {at}, i64 {size}, i32 {name}, ptr {at}, i64 {size}, i32 {name}, i32 {class})"));
            }
            Operation::SetObject { to, from, class, .. } => {
                let a = self.place(to);
                let name = self.text(&to.name);
                let (b, b_len, b_name) = match from {
                    Some(from) => {
                        let b = self.place(from);
                        (b.ptr, b.len, self.text(&from.name))
                    }
                    None => ("null".to_string(), "0".to_string(), 0),
                };
                let class = class.as_ref().map_or(NONE, |c| self.text(c));
                self.line(format!("call void @cbl_set_object(ptr %ctx, ptr {}, i64 {}, i32 {name}, ptr {b}, i64 {b_len}, i32 {b_name}, i32 {class})", a.ptr, a.len));
            }
            Operation::SetClass { class, .. } if !self.programs.iter().any(|p| matches!(&p.unit, Unit::Class { name, .. } if name == class)) && !is_compiled_library(class) => {
                self.refuse(format_args!("the class object of {class}, a class of the class library"));
            }
            Operation::SetClass { to, class } => {
                let a = self.place(to);
                let class = self.text(class);
                self.line(format!("call void @cbl_set_class(ptr %ctx, ptr {}, i64 {}, i32 {class})", a.ptr, a.len));
            }
            #[allow(unreachable_patterns)]
            _ => self.refuse("this statement"),
        }
    }

    /// What DISPLAY shows of an operand, which is added to what it shows.
    fn display(&mut self, i: &Operand) {
        let program = self.program;
        match i {
            Operand::Item(p) => {
                let a = self.place(p);
                let kind = self.t.kind(&p.kind);
                let name = self.text(&p.name);
                self.line(format!("call void @cbl_display_item(ptr %ctx, i32 {program}, i32 {kind}, ptr {}, i64 {}, i32 {name})", a.ptr, a.len));
            }
            Operand::Function(f) => {
                let id = self.text_function(f);
                self.line(format!("call void @cbl_display_result(ptr %ctx, i32 {id})"));
            }
            other => {
                let (_, id, ..) = self.source(other);
                self.line(format!("call void @cbl_display_constant(ptr %ctx, i32 {id})"));
            }
        }
    }

    /// How DISPLAY shows the argument which a function of numbers stands for, for GnuCOBOL: as
    /// the interpreter's `shown_argument` has it.
    fn shown_argument(&mut self, f: &TextCall) -> String {
        self.line("call void @cbl_call_begin(ptr %ctx)");
        self.line("call void @cbl_shown_begin(ptr %ctx)");
        match f.numbers.first() {
            Some(Expression::Function(n)) if n.function == NumberFunction::Median => {
                let h = self.number_function(n, cobaltite_native::EXACT);
                self.line(format!("call void @cbl_call_number(ptr %ctx, i32 {h})"));
                self.line("call void @cbl_shown_again(ptr %ctx)");
                for g in &n.numbers {
                    match g {
                        Given::One(e) => {
                            let h = self.expression(e, cobaltite_native::EXACT, None);
                            self.line(format!("call void @cbl_call_number(ptr %ctx, i32 {h})"));
                        }
                        Given::Every(e) => {
                            let (a, all, name) = self.every(e);
                            let kind = self.t.kind(&e.place.kind);
                            self.line(format!(
                                "call void @cbl_every_numbers(ptr %ctx, i32 {}, i32 {kind}, ptr {}, i64 {}, i64 {}, i64 {all}, i32 {name})",
                                cobaltite_native::EXACT,
                                a.ptr,
                                a.len,
                                a.offset
                            ));
                        }
                    }
                }
            }
            Some(n) => {
                let h = self.evaluate(n);
                self.line(format!("call void @cbl_call_integer(ptr %ctx, i32 {h})"));
            }
            None => {}
        }
        self.line("call void @cbl_shown_again(ptr %ctx)");
        let program = self.program;
        for g in &f.arguments {
            match g {
                Given::One(o) => {
                    self.display(o);
                    self.line("call void @cbl_call_shown(ptr %ctx)");
                }
                Given::Every(e) => {
                    let (a, all, name) = self.every(e);
                    let kind = self.t.kind(&e.place.kind);
                    self.line(format!(
                        "call void @cbl_every_shown(ptr %ctx, i32 {program}, i32 {kind}, ptr {}, i64 {}, i64 {}, i64 {all}, i32 {name})",
                        a.ptr, a.len, a.offset
                    ));
                }
            }
        }
        let is_floating = matches!(f.arguments.first(), Some(Given::One(Operand::Item(p))) if p.is_float());
        self.call("i32", "cbl_shown_argument", &format!("ptr %ctx, i32 {program}, i1 {is_floating}"))
    }

    // -- intrinsic functions -----------------------------------------------------

    /// A function which gives a number, in an expression computed with `ty`: as the
    /// interpreter's `value_of` has it.
    fn number_function(&mut self, f: &NumberCall, ty: u32) -> String {
        if !self.rules().is_limited() {
            return self.number_call(f, ty);
        }
        // How it is computed does not depend on what it is used in.
        let with = if f.computes_float() { cobaltite_native::FLOAT } else { cobaltite_native::DECIMAL };
        let h = self.number_call(f, with);
        self.call("i32", "cbl_n_from", &format!("ptr %ctx, i32 {h}, i32 {ty}"))
    }

    /// The call itself, with its arguments in the order of `NumberCall::steps`.
    fn number_call(&mut self, f: &NumberCall, ty: u32) -> String {
        self.line("call void @cbl_call_begin(ptr %ctx)");
        for found in f.steps() {
            match found {
                Found::Texts => f.texts.iter().for_each(|t| self.call_text(t)),
                Found::Numbers => {
                    for n in &f.numbers {
                        match n {
                            Given::One(e) => {
                                let h = self.expression(e, ty, None);
                                self.line(format!("call void @cbl_call_number(ptr %ctx, i32 {h})"));
                            }
                            Given::Every(e) => {
                                let (a, all, name) = self.every(e);
                                let kind = self.t.kind(&e.place.kind);
                                self.line(format!(
                                    "call void @cbl_every_numbers(ptr %ctx, i32 {ty}, i32 {kind}, ptr {}, i64 {}, i64 {}, i64 {all}, i32 {name})",
                                    a.ptr, a.len, a.offset
                                ));
                            }
                        }
                    }
                }
                Found::Text => {
                    let o = self.operand(f.text.as_ref().expect("has a text"));
                    self.line(format!("call void @cbl_call_text(ptr %ctx, i32 1, {o})"));
                }
                Found::Currency => {
                    f.texts.iter().for_each(|t| self.call_text(t));
                    self.line(format!("call void @cbl_call_currency(ptr %ctx, i32 {})", self.program));
                }
            }
        }
        let call = self.t.meta.calls.len();
        self.t.meta.calls.push(CallMeta::Number { function: f.function, form: f.form, texts_are_national: f.texts_are_national() });
        let program = self.program;
        self.call("i32", "cbl_number_function", &format!("ptr %ctx, i32 {program}, i32 {call}, i32 {ty}"))
    }

    /// A function which gives characters: the index of what it gave, as the interpreter's
    /// `text_function` has it.
    fn text_function(&mut self, f: &TextCall) -> String {
        let id = match f.function {
            TextFunction::ShownArgument | TextFunction::ShownAbsolute => self.shown_argument(f),
            TextFunction::ExceptionStatus | TextFunction::ExceptionFile => {
                self.refuse("EXCEPTION-STATUS and EXCEPTION-FILE");
                return "0".into();
            }
            TextFunction::AsStored => {
                let [Given::One(Operand::Item(p))] = f.arguments.as_slice() else { unreachable!("is for an item") };
                let a = self.place(p);
                let kind = self.t.kind(&p.kind);
                return self.call("i32", "cbl_as_stored", &format!("ptr %ctx, i32 {kind}, ptr {}, i64 {}", a.ptr, a.len));
            }
            _ => {
                if let Some(p) = cobaltite_ir::unknown::moved_by_function(f).filter(|_| self.follows_not_known) {
                    let (a, name) = (self.place(p), self.text(&p.name));
                    self.line(format!("call void @cbl_not_known_argument(ptr %ctx, ptr {}, i64 {}, i32 {name})", a.ptr, a.len));
                }
                self.line("call void @cbl_call_begin(ptr %ctx)");
                let mut inner = None;
                if f.function == TextFunction::ShownNumber {
                    let number = &f.numbers[0];
                    let h = self.expression(number, cobaltite_native::EXACT, None);
                    self.line(format!("call void @cbl_call_number(ptr %ctx, i32 {h})"));
                    if let Expression::Function(n) = number {
                        inner = Some(n.function);
                    }
                } else {
                    f.arguments.iter().for_each(|a| self.call_text(a));
                    match (f.function, &f.numbers[..]) {
                        (TextFunction::Character, [n]) => {
                            let h = self.evaluate(n);
                            self.line(format!("call void @cbl_call_integer(ptr %ctx, i32 {h})"));
                        }
                        (TextFunction::BooleanOfInteger { .. }, [value, positions]) => {
                            for e in [value, positions] {
                                let h = self.evaluate(e);
                                self.line(format!("call void @cbl_call_integer(ptr %ctx, i32 {h})"));
                            }
                        }
                        (TextFunction::Formatted(_), [day, seconds, offset]) => {
                            let s = self.expression(seconds, cobaltite_native::EXACT, None);
                            self.line(format!("call void @cbl_call_seconds(ptr %ctx, i32 {s})"));
                            for e in [day, offset] {
                                let h = self.evaluate(e);
                                self.line(format!("call void @cbl_call_integer(ptr %ctx, i32 {h})"));
                            }
                        }
                        _ => {}
                    }
                }
                let call = self.t.meta.calls.len();
                self.t.meta.calls.push(CallMeta::Text { function: f.function, is_national: f.is_national, inner });
                let program = self.program;
                self.call("i32", "cbl_text_function", &format!("ptr %ctx, i32 {program}, i32 {call}"))
            }
        };
        if let Some(part) = &f.part {
            let start = self.evaluate(&part.start);
            let length = match &part.length {
                Some(l) => self.evaluate(l),
                None => "0".to_string(),
            };
            let name = self.text("the result of the function");
            self.line(format!("call void @cbl_result_part(ptr %ctx, i32 {id}, i32 {start}, i32 {length}, i64 {}, i1 {}, i32 {name})", part.width, part.may_be_empty));
        }
        id
    }

    /// An argument which is characters, or all which the subscript ALL stands for.
    fn call_text(&mut self, g: &Given<Operand>) {
        match g {
            Given::One(o) => {
                let o = self.operand(o);
                self.line(format!("call void @cbl_call_text(ptr %ctx, i32 0, {o})"));
            }
            Given::Every(e) => {
                let (a, all, name) = self.every(e);
                self.line(format!("call void @cbl_every_texts(ptr %ctx, ptr {}, i64 {}, i64 {}, i64 {all}, i32 {name})", a.ptr, a.len, a.offset));
            }
        }
    }

    /// What the subscript ALL stands for, as the interpreter's `each` finds it: the counts of
    /// the tables, then the first place. Also the bytes of its area if it is a parameter, or
    /// else -1, and its name.
    fn every(&mut self, e: &cobaltite_ir::Every) -> (Address, String, u32) {
        let name = self.text(&e.place.name);
        self.line("call void @cbl_every_begin(ptr %ctx)");
        for t in &e.tables {
            let h = self.evaluate(&t.count);
            self.line(format!("call void @cbl_every_table(ptr %ctx, i32 {h}, i64 {}, i64 {}, i1 zeroext {}, i64 {}, i32 {name})", t.least, t.max, t.is_point, t.stride));
        }
        let a = self.place(&e.place);
        let all = a.known.clone().unwrap_or_else(|| "-1".into());
        (a, all, name)
    }

    // -- STRING, UNSTRING and INSPECT ---------------------------------------------

    /// The arguments for an item which counts, or for none: its description, bytes, length and
    /// name. It is found here, when the statement comes to it, as the interpreter does.
    fn counter(&mut self, p: Option<&Place>) -> String {
        let Some(p) = p else { return format!("i32 {}, ptr null, i64 0, i32 0", NONE as i32) };
        let a = self.place(p);
        let kind = self.t.kind(&p.kind);
        let name = self.text(&p.name);
        format!("i32 {kind}, ptr {}, i64 {}, i32 {name}", a.ptr, a.len)
    }

    /// The command line and the environment.
    fn outside(&mut self, what: &cobaltite_ir::Outside) {
        use cobaltite_ir::Outside;
        use cobaltite_native::outside as o;
        let program = self.program;
        if let Outside::ChooseArgument(n) = what {
            let h = self.evaluate(n);
            self.line(format!("call void @cbl_choose_argument(ptr %ctx, i32 {program}, i32 {h})"));
            return;
        }
        let (code, operands): (u32, Vec<&Operand>) = match what {
            Outside::CountArguments(_) => (o::COUNT_ARGUMENTS, vec![]),
            Outside::NextArgument(_) => (o::NEXT_ARGUMENT, vec![]),
            Outside::Line(_) => (o::LINE, vec![]),
            Outside::Value(_) => (o::VALUE, vec![]),
            Outside::Variable { name, .. } => (o::VARIABLE, vec![name]),
            Outside::SetLine(line) => (o::SET_LINE, vec![line]),
            Outside::Name(name) => (o::NAME, vec![name]),
            Outside::SetValue(value) => (o::SET_VALUE, vec![value]),
            Outside::SetVariable { name, value } => (o::SET_VARIABLE, vec![name, value]),
            Outside::ChooseArgument(_) => unreachable!("is above"),
        };
        for operand in operands {
            let operand = self.operand(operand);
            self.line(format!("call void @cbl_outside_operand(ptr %ctx, {operand})"));
        }
        let to = self.counter(what.to());
        self.line(format!("call void @cbl_outside(ptr %ctx, i32 {program}, i32 {code}, {to})"));
    }

    /// The area of a CD of the program.
    fn cd_area(&mut self, cd: usize) -> String {
        let area = self.programs[self.program].communications[cd].area.clone();
        self.place(&area).ptr
    }

    /// The CDs with INITIAL of the program `id`, which is made anew; `started` for the one
    /// which the run starts with. Its values are named after `prefix`.
    fn initial_cds(&self, id: usize, started: bool, prefix: &str) -> String {
        let mut out = String::new();
        for (cd, c) in self.programs[id].communications.iter().enumerate().filter(|(_, c)| c.is_initial) {
            let _ = writeln!(out, "  {prefix}.{cd} = getelementptr i8, ptr @m{id}, i64 {}", c.area.address);
            let _ = writeln!(out, "  call void @cbl_initial_cd(ptr %ctx, i32 {id}, i32 {cd}, ptr {prefix}.{cd}, i1 {started})");
        }
        out
    }

    fn send(&mut self, cd: usize, from: Option<&Place>, end: &cobaltite_ir::Ending, advance: Option<&cobaltite_ir::Advance>, before: bool, replaces: bool) {
        use cobaltite_ir::{Advance, Ending};
        use cobaltite_native::communication as c;
        let program = self.program;
        let area = self.cd_area(cd);
        let (from, from_length) = match from {
            Some(p) => {
                let a = self.place(p);
                (a.ptr, a.len)
            }
            None => ("null".to_string(), "0".to_string()),
        };
        let (code, item) = match end {
            Ending::Nothing => (c::END_NOTHING, "null".to_string()),
            Ending::Segment => (c::END_SEGMENT, "null".to_string()),
            Ending::Message => (c::END_MESSAGE, "null".to_string()),
            Ending::Group => (c::END_GROUP, "null".to_string()),
            Ending::Item(p) => (c::END_ITEM, self.place(p).ptr),
        };
        // The number of lines is not evaluated when they do not count, as in the interpreter.
        if let (Some(Advance::Lines(n)), false) = (advance, code == c::END_NOTHING) {
            let (count, then) = (self.label(), self.label());
            if code == c::END_ITEM {
                let advances = self.call("i1", "cbl_send_advances", &format!("ptr {item}"));
                self.line(format!("br i1 {advances}, label %{count}, label %{then}"));
            } else {
                self.line(format!("br label %{count}"));
            }
            self.start(&count);
            let h = self.evaluate(n);
            self.line(format!("call void @cbl_send_lines(ptr %ctx, i32 {h})"));
            self.line(format!("br label %{then}"));
            self.start(&then);
        }
        let page = matches!(advance, Some(Advance::Page));
        self.line(format!(
            "call void @cbl_send(ptr %ctx, i32 {program}, i32 {cd}, ptr {area}, ptr {from}, i64 {from_length}, i32 {code}, ptr {item}, i1 {page}, i1 {before}, i1 {replaces})"
        ));
    }

    /// The arguments for an operand: its tag, index, bytes and length.
    fn operand(&mut self, o: &Operand) -> String {
        let (tag, id, ptr, len, _) = self.source(o);
        format!("i32 {tag}, i32 {id}, ptr {ptr}, i64 {len}")
    }

    fn string(&mut self, items: &[(Operand, Option<Operand>)], into: &Place, pointer: Option<&Place>) {
        let a = self.place(into);
        let national = into.kind.is_wide();
        let p = self.counter(pointer);
        let go = self.call("i1", "cbl_string_start", &format!("ptr %ctx, i1 {national}, i64 {}, {p}", a.len));
        let (body, last, end) = (self.label(), self.label(), self.label());
        self.line(format!("br i1 {go}, label %{body}, label %{end}"));
        self.start(&body);
        // The functions first, if they are evaluated once before anything is changed (`run.string-subscripts`).
        let once = self.rules().evaluates_string_once;
        let is_first = |o: &Operand| once && matches!(o, Operand::Function(_));
        let mut first = Vec::new();
        for (item, delimiter) in items {
            let until = delimiter.as_ref().filter(|d| is_first(d)).map(|d| self.operand(d));
            first.push((is_first(item).then(|| self.source(item)), until));
        }
        for ((item, delimiter), (found, until)) in items.iter().zip(first) {
            let (tag, id, ptr, len, name) = found.unwrap_or_else(|| self.source(item));
            let one_by_one = matches!(item, Operand::Item(_)) && cobaltite_ir::shared::goes_one_by_one(&self.programs[self.program], item, into);
            let delimiter = match delimiter {
                Some(d) => until.unwrap_or_else(|| self.operand(d)),
                None => format!("i32 {}, i32 0, ptr null, i64 0", NONE as i32),
            };
            let fits = self.call("i1", "cbl_string_item", &format!("ptr %ctx, i32 {tag}, i32 {id}, ptr {ptr}, i64 {len}, {delimiter}, ptr {}, i64 {}, i32 {name}, i1 {one_by_one}", a.ptr, a.len));
            let next = self.label();
            self.line(format!("br i1 {fits}, label %{next}, label %{last}"));
            self.start(&next);
        }
        self.line(format!("br label %{last}"));
        self.start(&last);
        if pointer.is_some() {
            let p = self.counter(pointer);
            self.line(format!("call void @cbl_string_pointer(ptr %ctx, {p})"));
        }
        self.line(format!("br label %{end}"));
        self.start(&end);
    }

    fn unstring(&mut self, from: &Operand, delimiters: &[(Operand, bool)], into: &[cobaltite_ir::Field], pointer: Option<&Place>, tally: Option<&Place>) {
        let national = match from {
            Operand::Item(p) => p.kind.is_wide(),
            other => other.is_national(),
        };
        let again = self.programs[self.program].unstring_reads_again && matches!(from, Operand::Item(_));
        let (tag, id, ptr, len, name) = self.source(from);
        let from = format!("i32 {tag}, i32 {id}, ptr {ptr}, i64 {len}");
        let p = self.counter(pointer);
        let go = self.call("i1", "cbl_unstring_start", &format!("ptr %ctx, i1 {national}, {from}, {p}, i32 {name}"));
        let (body, last, end) = (self.label(), self.label(), self.label());
        self.line(format!("br i1 {go}, label %{body}, label %{end}"));
        self.start(&body);
        // Where they are is found once.
        let delimiters: Vec<_> = delimiters.iter().map(|(d, all)| (self.operand(d), all)).collect();
        for (d, all) in &delimiters {
            self.line(format!("call void @cbl_unstring_delimiter(ptr %ctx, {d}, i1 {all})"));
        }
        for field in into {
            let more = self.call("i1", "cbl_unstring_more", "ptr %ctx");
            let next = self.label();
            self.line(format!("br i1 {more}, label %{next}, label %{last}"));
            self.start(&next);
            if again {
                self.line(format!("call void @cbl_unstring_again(ptr %ctx, {from})"));
                for (d, all) in &delimiters {
                    self.line(format!("call void @cbl_unstring_delimiter(ptr %ctx, {d}, i1 {all})"));
                }
            }
            // All three are found before the piece is moved, as the interpreter does.
            let targets = [(0, Some(&field.to)), (1, field.delimiter.as_ref()), (2, field.count.as_ref())];
            let targets: Vec<_> = targets.into_iter().filter(|(_, p)| p.is_some()).map(|(what, p)| (what, self.counter(p))).collect();
            for (what, c) in targets {
                self.line(format!("call void @cbl_unstring_field(ptr %ctx, i32 {what}, {c})"));
            }
        }
        self.line(format!("br label %{last}"));
        self.start(&last);
        self.line("call void @cbl_unstring_end(ptr %ctx)");
        for (what, p) in [(0, pointer), (1, tally)] {
            if p.is_some() {
                let c = self.counter(p);
                self.line(format!("call void @cbl_unstring_count(ptr %ctx, i32 {what}, {c})"));
            }
        }
        self.line(format!("br label %{end}"));
        self.start(&end);
    }

    fn inspect_start(&mut self, item: &Place) {
        let a = self.place(item);
        let (kind, name) = (self.t.kind(&item.kind), self.text(&item.name));
        self.line(format!("call void @cbl_inspect_start(ptr %ctx, i32 {kind}, ptr {}, i64 {}, i32 {name})", a.ptr, a.len));
    }

    /// See `cbl_inspect_operand`.
    fn inspect_operand(&mut self, what: u32, o: &Operand) {
        let o = self.operand(o);
        self.line(format!("call void @cbl_inspect_operand(ptr %ctx, i32 {what}, {o})"));
    }

    fn inspect_region(&mut self, region: &cobaltite_ir::Region) {
        if let Some(b) = &region.before {
            self.inspect_operand(1, b);
        }
        if let Some(a) = &region.after {
            self.inspect_operand(2, a);
        }
    }

    fn inspect_phrase(&mut self, phrase: &cobaltite_ir::Phrase) {
        if let Some(p) = &phrase.pattern {
            self.inspect_operand(0, p);
        }
        self.inspect_region(&phrase.region);
        let search = match phrase.search {
            Search::Characters => 0,
            Search::All => 1,
            Search::Leading => 2,
            Search::First => 3,
            Search::Trailing => 4,
        };
        self.line(format!("call void @cbl_inspect_phrase(ptr %ctx, i32 {search})"));
    }

    /// Those of a work file of SORT with RECORD VARYING DEPENDING ON, or null for one without it. `None`: it is refused.
    fn areas_with_length(&mut self, file: FileId) -> Option<String> {
        match self.programs[self.program].files[file].length {
            Some(_) => self.file_areas(file).map(|(_, areas)| areas),
            None => Some("null".into()),
        }
    }

    /// [MF] Before a READ by a key or a START: with NOKEYCHECK one which has no KEY is another case than one which names the record key.
    fn unnamed_key(&mut self, file: FileId, index: &str, is_unnamed: bool) {
        let checks = self.programs[self.program].files[file].keyed.as_ref().is_none_or(|k| k.checks_keys);
        if is_unnamed && !checks {
            self.line(format!("call void @cbl_unnamed_key(ptr %ctx, i32 {index})"));
        }
    }

    /// The index of a file and the areas which the runtime gets with each operation.
    fn file_areas(&mut self, file: FileId) -> Option<(String, String)> {
        let programs = self.programs;
        let index = self.file_index(file)?;
        let f = &programs[self.program].files[file];
        let program = &programs[self.program];
        let mut fields = Vec::new();
        let reach = |fields: &mut Vec<(&str, String)>, [wrong, name, last, all]: [String; 4]| fields.extend([("i32", wrong), ("i32", name), ("i64", last), ("i64", all)]);
        let mut locates = false;
        match &f.assigned {
            Operand::Text(t) => {
                let g = self.bytes_global(t);
                fields.extend([("ptr", g), ("i64", t.len().to_string())]);
                reach(&mut fields, zero());
            }
            Operand::Item(p) => {
                let (ptr, len, why) = self.reached(program, p, cobaltite_native::ASSIGNED, &mut locates);
                fields.extend([("ptr", ptr), ("i64", len)]);
                reach(&mut fields, why);
            }
            _ => {
                self.refuse("what this file is assigned to");
                return None;
            }
        }
        let (status, why) = match &f.status {
            Some(p) => {
                let (ptr, _, why) = self.reached(program, p, cobaltite_native::STATUS, &mut locates);
                (ptr, why)
            }
            None => ("null".into(), zero()),
        };
        fields.push(("ptr", status));
        reach(&mut fields, why);
        let (record, _, why) = self.reached(program, &f.record, cobaltite_native::RECORD, &mut locates);
        fields.push(("ptr", record));
        reach(&mut fields, why);
        let number = f.keyed.as_ref().and_then(|k| k.number.as_ref());
        let counter = f.linage.as_ref().map(|l| &l.counter);
        let items = [(cobaltite_native::NUMBER, number), (cobaltite_native::LENGTH, f.length.as_ref()), (cobaltite_native::LENGTH_READ, f.length_read.as_ref()), (cobaltite_native::RECORD_WORD, f.record_word.as_ref()), (cobaltite_native::COUNTER, counter)];
        for (which, item) in items {
            let (ptr, len, kind, name, why) = match item {
                Some(p) => {
                    let (ptr, len, why) = self.reached(program, p, which, &mut locates);
                    (ptr, len, self.t.kind(&p.kind), self.text(&p.name), why)
                }
                None => ("null".to_string(), "0".to_string(), 0, 0, zero()),
            };
            fields.extend([("ptr", ptr), ("i64", len), ("i32", kind.to_string()), ("i32", name.to_string())]);
            reach(&mut fields, why);
        }
        let declaratives = self.declaratives.get(&(self.program, file)).copied().unwrap_or(0);
        fields.push(("i32", declaratives.to_string()));
        // What finds the others, with what this call of the program has.
        let (locate, env) = match locates {
            true => {
                self.locators.insert(file);
                let env = self.call_env();
                (format!("@loc{}.{file}", self.program), env)
            }
            false => ("null".to_string(), "null".to_string()),
        };
        fields.extend([("ptr", locate), ("ptr", env)]);
        let ty = format!("{{ {} }}", fields.iter().map(|f| f.0).collect::<Vec<_>>().join(", "));
        let areas = self.alloca(&ty);
        for (i, (field_ty, v)) in fields.into_iter().enumerate() {
            let field = self.value();
            self.line(format!("{field} = getelementptr {ty}, ptr {areas}, i32 0, i32 {i}"));
            self.line(format!("store {field_ty} {v}, ptr {field}"));
        }
        Some((index, areas))
    }

    /// An item of a file, `which` of `cobaltite_native::ASSIGNED` and so on: where it is and how
    /// long, and the fields of `Reach`. For one in a parameter this is null if the program was
    /// not called with it or it is not all in what it was called with, and `Reach` tells which,
    /// for the runtime to end the run when it uses the item, as the interpreter finds where it is
    /// only then. One which is not always at the same place is found only then as well, by the
    /// locator of the file: then `locates` becomes true.
    fn reached(&mut self, program: &Program, p: &Place, which: u32, locates: &mut bool) -> (String, String, [String; 4]) {
        if is_located(program, p, which) {
            *locates = true;
            let why = [cobaltite_native::LOCATED.to_string(), which.to_string(), "0".to_string(), "0".to_string()];
            return ("null".to_string(), "0".to_string(), why);
        }
        match p.area {
            Area::Parameter(n) => {
                let (ptr, why) = self.reached_parameter(p, n);
                (ptr, p.size.to_string(), why)
            }
            _ => {
                let a = self.place(p);
                (a.ptr, a.len, zero())
            }
        }
    }

    /// An item in parameter `n`, see [`Gen::reached`].
    fn reached_parameter(&mut self, p: &Place, n: usize) -> (String, [String; 4]) {
        let (ptr, len, present) = self.parameter_if_present(n);
        let end = p.address + p.size;
        let fits = self.value();
        self.line(format!("{fits} = icmp ule i64 {end}, {len}"));
        let ok = self.value();
        self.line(format!("{ok} = and i1 {present}, {fits}"));
        let at = self.value();
        self.line(format!("{at} = getelementptr i8, ptr {ptr}, i64 {}", p.address));
        let status = self.value();
        self.line(format!("{status} = select i1 {ok}, ptr {at}, ptr null"));
        let missing = self.text(self.programs[self.program].parameter_name(n));
        let beyond = self.text(&p.name);
        let (why, wrong, name) = (self.value(), self.value(), self.value());
        self.line(format!("{why} = select i1 {present}, i32 2, i32 1"));
        self.line(format!("{wrong} = select i1 {ok}, i32 0, i32 {why}"));
        self.line(format!("{name} = select i1 {present}, i32 {beyond}, i32 {missing}"));
        (status, [wrong, name, end.to_string(), len])
    }

    /// The number of a file among the connectors of the runtime, or a refusal.
    fn file_index(&mut self, file: FileId) -> Option<String> {
        let number = self.file_number(file);
        if number.is_none() {
            self.refuse("this file");
        }
        number
    }

    /// The number of a file among the connectors of the runtime, which all statements ask here: its place in
    /// [`cobaltite_native::Meta::files`], or, for an internal file of an OBJECT or CLASS-OBJECT paragraph, what the runtime tells
    /// for the current object, as each has its own (`opclap` of Server Express 4.0 SP2). That holds until the next INVOKE, so
    /// each operation asks anew.
    fn file_number(&mut self, file: FileId) -> Option<String> {
        let index = *self.files.get(&(self.program, file))?;
        let f = &self.programs[self.program].files[file];
        match f.outer.map(|(up, _)| self.outer(up)).filter(|&unit| self.is_object_data(unit) && f.external.is_none()) {
            Some(unit) => Some(self.call("i32", "cbl_object_file", &format!("ptr %ctx, i32 {unit}, i32 {index}"))),
            None => Some(index.to_string()),
        }
    }

    /// The keys of a SORT, in [`cobaltite_native::Meta::sort_keys`].
    fn sort_keys(&mut self, keys: &[cobaltite_ir::SortKey]) -> u32 {
        self.t.meta.sort_keys.push(keys.to_vec());
        self.t.meta.sort_keys.len() as u32 - 1
    }

    /// SORT-RETURN as a [`cobaltite_native::Item`], with a null pointer if the program does not
    /// have it.
    fn sort_return(&mut self) -> String {
        let programs = self.programs;
        let (ptr, len, kind, name) = match &programs[self.program].sort_return {
            Some(p) => {
                let a = self.place(p);
                (a.ptr, a.len, self.t.kind(&p.kind), self.text(&p.name))
            }
            None => ("null".to_string(), "0".to_string(), 0, 0),
        };
        let ty = "{ ptr, i64, i32, i32, i32, i32, i64, i64 }";
        let item = self.alloca(ty);
        let [wrong, missing, last, all] = zero();
        let fields = [("ptr", ptr), ("i64", len), ("i32", kind.to_string()), ("i32", name.to_string()), ("i32", wrong), ("i32", missing), ("i64", last), ("i64", all)];
        for (i, (field_ty, v)) in fields.into_iter().enumerate() {
            let field = self.value();
            self.line(format!("{field} = getelementptr {ty}, ptr {item}, i32 0, i32 {i}"));
            self.line(format!("store {field_ty} {v}, ptr {field}"));
        }
        item
    }

    /// What LINAGE has now, for the OPEN or WRITE which follows, in the order of the interpreter.
    fn page(&mut self, l: &cobaltite_ir::Linage) {
        let lines = self.evaluate(&l.lines);
        let footing = match &l.footing {
            Some(e) => self.evaluate(e),
            None => "0".to_string(),
        };
        let top = self.evaluate(&l.top);
        let bottom = self.evaluate(&l.bottom);
        self.line(format!("call void @cbl_page(ptr %ctx, i32 {lines}, i32 {footing}, i32 {top}, i32 {bottom})"));
    }

    // -- the end of a block -------------------------------------------------------

    fn end(&mut self, at: BlockId, end: &End, altered: &HashMap<usize, BTreeSet<BlockId>>) {
        let program = self.program;
        match end {
            End::Jump(b) => {
                let b = self.to(*b);
                self.line(format!("br label %{b}"));
            }
            End::Branch { condition, yes, no } => {
                let (yes, no) = (self.to(*yes), self.to(*no));
                match decision_of(condition) {
                    Some(d) => {
                        // Coverage (C2, MC/DC): the outcome, with what its simple conditions gave.
                        let (t, f) = (self.label(), self.label());
                        self.condition(condition, &t, &f);
                        self.start(&t);
                        self.line(format!("call void @cbl_decide(ptr %ctx, i32 {program}, i32 {d}, i1 true)"));
                        self.line(format!("br label %{yes}"));
                        self.start(&f);
                        self.line(format!("call void @cbl_decide(ptr %ctx, i32 {program}, i32 {d}, i1 false)"));
                        self.line(format!("br label %{no}"));
                    }
                    None => self.condition(condition, &yes, &no),
                }
            }
            End::Altered { paragraph, otherwise } => {
                let v = self.value();
                self.line(format!("{v} = load i32, ptr @alt{program}.{paragraph}"));
                let cases: String = altered[paragraph].iter().map(|t| format!(" i32 {t}, label %{}", self.to(*t))).collect();
                let otherwise = self.to(*otherwise);
                self.line(format!("switch i32 {v}, label %{otherwise} [{cases} ]"));
            }
            End::Switch { on, targets, otherwise } => {
                let h = self.evaluate(on);
                let n = self.call("i64", "cbl_target", &format!("ptr %ctx, i32 {h}, i64 {}", targets.len()));
                let cases: String = targets.iter().enumerate().map(|(i, t)| format!(" i64 {i}, label %{}", self.to(*t))).collect();
                let otherwise = self.to(*otherwise);
                self.line(format!("switch i64 {n}, label %{otherwise} [{cases} ]"));
            }
            End::Perform { first, last, then, again } => {
                let perform = if *again { "cbl_perform_again" } else { "cbl_perform" };
                self.line(format!("call void @{perform}(ptr %perf, i32 {at}, i32 {last}, i32 {then})"));
                let first = self.to(*first);
                self.line(format!("br label %{first}"));
            }
            End::Return { procedure, next } => {
                // All go to one switch, as a switch for each would grow with the square of the
                // paragraphs. Going back from a PERFORM does not renew a segment, going on does.
                let into = self.to(*next);
                if into == format!("b{next}") {
                    let t = self.call("i32", "cbl_return", &format!("ptr %perf, i32 {procedure}, i32 {next}"));
                    self.line(format!("store i32 {t}, ptr %back"));
                    self.line("br label %returned");
                } else {
                    let t = self.call("i32", "cbl_return", &format!("ptr %perf, i32 {procedure}, i32 -1"));
                    let is_on = self.value();
                    self.line(format!("{is_on} = icmp eq i32 {t}, -1"));
                    let back = self.label();
                    self.line(format!("br i1 {is_on}, label %{into}, label %{back}"));
                    self.start(&back);
                    self.line(format!("store i32 {t}, ptr %back"));
                    self.line("br label %returned");
                }
            }
            End::Call { program: called, arguments, returning, convention, then, otherwise, letters } => {
                self.call_program(called, arguments, returning.as_ref(), *convention, *then, *otherwise, letters.as_deref())
            }
            End::Chain { program, arguments, moves, otherwise } => self.chain_program(program, (arguments, moves), *otherwise),
            End::Activate { function, arguments, result, then } => self.activate(function, arguments, result, *then),
            End::Leave { or, given } => {
                if let Some(or) = or {
                    let leave = self.label();
                    let or = self.to(*or);
                    // The runner called a test suite, which `main` does here.
                    let goes_on = if self.programs[program].is_suite { "false" } else { "%main" };
                    self.line(format!("br i1 {goes_on}, label %{or}, label %{leave}"));
                    self.start(&leave);
                    // EXIT PROGRAM with RM, see `Program::exit_closes_files` in cobaltite-ir.
                    if self.programs[program].exit_closes_files {
                        self.line(format!("call void @cbl_close_files(ptr %ctx, i32 {program})"));
                    }
                }
                // What is in the system area, for the program which called this one or for @main.
                // GIVING filled it; else it gets RETURN-CODE as COMP-5 of its size (HRLHLHPDF907).
                let programs = self.programs;
                if has_area(&programs[program]) {
                    match given {
                        Some(area) => {
                            let a = self.place(area);
                            self.line(format!("call void @llvm.memmove.p0.p0.i64(ptr @sa{program}, ptr {}, i64 {}, i1 false)", a.ptr, area.size));
                            self.passes_status(&a.ptr, area.size, &format!("@sa{program}"), area.size);
                        }
                        // Refused with @sa if its size is not known.
                        None => {
                            if let Some(area) = area_of(&programs[program]) {
                                self.check_known(&[&programs[program].return_code]);
                                let (tag, id, ptr, len, name) = self.source(&Operand::Item(programs[program].return_code.clone()));
                                self.line(format!("call void @cbl_move_from(ptr %ctx, i32 {tag}, i32 {id}, ptr {ptr}, i64 {len}, i32 {name})"));
                                let kind = self.t.kind(&area.kind);
                                let to_name = self.text(&programs[program].return_code.name);
                                self.line(format!("call void @cbl_move_to(ptr %ctx, i32 {kind}, ptr @sa{program}, i64 {}, i32 {to_name})", area.size));
                                self.passes_status(&ptr, programs[program].return_code.size, &format!("@sa{program}"), area.size);
                            }
                        }
                    }
                } else if given.is_none() && programs[program].returning.is_none() {
                    // Without a system area the program gives back RETURN-CODE itself, in every dialect: it is read here, where the program
                    // leaves, before it returns (not behind `has_area`; a first program whose EXIT PROGRAM goes on does not reach this).
                    self.check_known(&[&programs[program].return_code]);
                }
                if gives(&programs[program]) {
                    self.line(format!("store i32 {}, ptr @sak{program}", if given.is_some() { at + 1 } else { 0 }));
                }
                self.leave_function();
            }
            End::Stop { given } => {
                // The system gets the area as COMP-5 of its size.
                let rc = match given {
                    Some(area) => match cobaltite_ir::system_area(&self.programs[program]) {
                        Ok((_, number)) => Place { kind: std::rc::Rc::new(Kind::Number(number)), ..area.clone() },
                        Err(text) => return self.unsupported(&text),
                    },
                    None => self.programs[program].return_code.clone(),
                };
                let a = self.place(&rc);
                let kind = self.t.kind(&rc.kind);
                if self.starts {
                    // If a task comes after this one, the programs leave, and it starts.
                    self.line(format!("call void @cbl_stop_task(ptr %ctx, i32 {kind}, ptr {}, i64 {})", a.ptr, a.len));
                    self.leave_function();
                } else {
                    self.line(format!("call void @cbl_stop(ptr %ctx, i32 {kind}, ptr {}, i64 {})", a.ptr, a.len));
                    self.line("unreachable");
                }
            }
            End::Debug { first, last, then, subscripts } => {
                // Before the subscripts are put in, as the interpreter keeps the conditions
                // before it does that.
                self.line(format!("call void @cbl_debug(ptr %perf, i32 {at}, i32 {last}, i32 {then})"));
                for (to, n) in subscripts {
                    let store = Store { to: to.clone(), rounded: false, with: None, asks_sign_of_zero: false };
                    let ty = numbers(arithmetic::computed_with(self.rules(), n, std::slice::from_ref(&store)));
                    self.arithmetic(false);
                    let v = self.expression(n, ty, None);
                    let skip = self.computed(false);
                    self.store(&v, &store.to, false, false, Unchecked::CUT);
                    self.line(format!("br label %{skip}"));
                    self.start(&skip);
                }
                let first = self.to(*first);
                self.line(format!("br label %{first}"));
            }
            End::Declare { file, then, otherwise } => {
                let declaratives = &self.programs[program].files[*file].declaratives;
                let d = self.call("i32", "cbl_declared", "ptr %ctx");
                let labels: Vec<String> = declaratives.iter().map(|_| self.label()).collect();
                let cases: String = labels.iter().enumerate().map(|(i, l)| format!(" i32 {i}, label %{l}")).collect();
                let otherwise = self.to(*otherwise);
                self.line(format!("switch i32 {d}, label %{otherwise} [{cases} ]"));
                for (declarative, label) in declaratives.iter().zip(labels) {
                    let (first, last) = (declarative.first, declarative.last);
                    let owner = self.outer(declarative.outer);
                    self.start(&label);
                    let again = self.call("i1", "cbl_performing", &format!("ptr %ctx, i32 {owner}, i32 {last}"));
                    let (fails, goes) = (self.label(), self.label());
                    self.line(format!("br i1 {again}, label %{fails}, label %{goes}"));
                    self.start(&fails);
                    let name = &self.programs[owner].procedures[last];
                    self.fail(&format!("the declarative {name} is needed again before it has come to its end"));
                    self.start(&goes);
                    if declarative.outer == 0 {
                        self.line(format!("call void @cbl_perform_declarative(ptr %perf, i32 {at}, i32 {last}, i32 {then})"));
                        let first = self.to(first);
                        self.line(format!("br label %{first}"));
                        continue;
                    }
                    // The function of the program around this one performs it, with what that
                    // program was called with, as the interpreter's frame for it has.
                    let k = self.outer_declaratives[owner].iter().position(|&d| d == (first, last)).expect("is found before");
                    let (args, lens, count) = (self.alloca("ptr"), self.alloca("ptr"), self.alloca("i64"));
                    self.line(format!("call void @cbl_frame(ptr %ctx, i32 {owner}, ptr {args}, ptr {lens}, ptr {count})"));
                    let (a, l, c) = (self.value(), self.value(), self.value());
                    self.line(format!("{a} = load ptr, ptr {args}"));
                    self.line(format!("{l} = load ptr, ptr {lens}"));
                    self.line(format!("{c} = load i64, ptr {count}"));
                    self.line(format!("call void @cbl_caller(ptr %ctx, i32 {})", self.program));
                    self.line(format!("call void @p{owner}(ptr %ctx, ptr {a}, ptr {l}, i64 {c}, i1 false, i32 {k})"));
                    self.line("call void @cbl_caller_back(ptr %ctx)");
                    self.leaves_if_unwinding(None);
                    let then = self.to(*then);
                    self.line(format!("br label %{then}"));
                }
            }
            End::StopSort { file, implied, next } => {
                let Some(f) = self.file_index(*file) else { return self.line("unreachable") };
                let r = self.sort_return();
                let after = self.call("i32", "cbl_stop_sort", &format!("ptr %ctx, ptr %perf, i32 {f}, ptr {r}, i1 {implied}"));
                // Where the SORTs of the file go on after them; ending one does not renew a segment.
                let afters: BTreeSet<BlockId> = self.programs[program]
                    .blocks
                    .iter()
                    .flat_map(|b| &b.operations)
                    .filter_map(|(o, _)| match o {
                        Operation::SortBegin { file: g, after } if g == file => Some(*after),
                        _ => None,
                    })
                    .collect();
                let cases: String = afters.iter().map(|a| format!(" i32 {a}, label %b{a}")).collect();
                let next = self.to(*next);
                self.line(format!("switch i32 {after}, label %{next} [{cases} ]"));
            }
            End::XmlEvent(p) => self.xml_event(at, p),
            End::Cics { command, then } => self.cics(command, *then),
            End::Dli { command, then } => self.dli(command, *then),
            End::Invoke(invoke) => self.invoke(invoke),
        }
    }

    /// The program whose memory has a place, and where it is there, if that is always the same:
    /// not what each call has of its own.
    fn fixed(&self, program: usize, p: &Place) -> Option<(usize, usize)> {
        if !p.subscripts.is_empty() || p.part.is_some() || p.cut.is_some() || p.slides.is_some() {
            return None;
        }
        let of = match p.area {
            Area::Own => program,
            Area::Outer(up) => (0..up).fold(program, |i, _| self.programs[i].parent.expect("there are as many")),
            _ => return None,
        };
        (!self.programs[of].is_local(p.address) && !self.is_object_data(of)).then_some((of, p.address))
    }

    /// The label to go to the block `to` from the one whose end is emitted: one which first
    /// resets what ALTER did in its independent segment, if it comes from another one, as the
    /// interpreter's renew_segment does.
    fn to(&mut self, to: BlockId) -> String {
        let segment = self.programs[self.program].blocks[to].segment;
        match segment {
            Some(s) if segment != self.segment && self.altered_in.contains_key(&s) => {
                self.entries.insert((self.segment, to));
                entry_label(self.segment, to)
            }
            _ => format!("b{to}"),
        }
    }

    fn unsupported(&mut self, what: &str) {
        self.refuse(what);
        self.line("unreachable");
    }

    /// `convention`: [MF] see `cobaltite_ir::returning_first`.
    #[allow(clippy::too_many_arguments, reason = "they are the parts of the statement")]
    fn call_program(&mut self, called: &Operand, arguments: &[cobaltite_ir::Argument], returning: Option<&Returning>, convention: Convention, then: BlockId, otherwise: Option<BlockId>, letters: Option<&cobaltite_ir::CallLetters>) {
        let programs = self.programs;
        let program = self.program;
        if programs.iter().any(|p| p.calls_statically != programs[0].calls_statically) {
            self.refuse("programs which are compiled with different rules for CALL");
        }
        match called {
            Operand::Text(bytes) => {
                let (name, source) = match self.literal_name(bytes) {
                    Ok(found) => found,
                    Err(text) => return self.fail(&text),
                };
                let is_dynamic = !programs[program].calls_statically;
                let in_capitals = letters.and_then(|l| l.name_in_capitals.as_ref());
                let wanted = Wanted { name: &name, in_capitals, by: By::Call, is_dynamic };
                let prototype = letters.and_then(|l| l.prototype.as_ref());
                let found = cobaltite_ir::programs::findings(programs, program, &wanted);
                let call = Named { arguments, returning, convention, then, otherwise };
                if let ([one], None) = (&found[..], prototype) {
                    return self.call_finding(one, &name, source, &call, None);
                }
                // [MF] The readings of a name without quotation marks do not agree: which one counts, the run tells (UCA082).
                let which = self.t.meta.letters.len();
                self.t.meta.letters.push(LettersMeta {
                    is_dynamic,
                    by: By::Call,
                    has_phrase: otherwise.is_some(),
                    in_capitals: in_capitals.cloned(),
                    prototype: prototype.map(|p| (p.counts, p.name.clone(), p.in_capitals.clone())),
                });
                let (g, length) = self.name_global(source);
                let reading = self.call("i32", "cbl_letters", &format!("ptr %ctx, i32 {program}, ptr {g}, i64 {length}, i32 {which}"));
                let (written, capitals) = (self.label(), self.label());
                self.line(format!("switch i32 {reading}, label %{written} [ i32 2, label %{capitals} ]"));
                for (label, reading) in [(written, letters::Reading::AsWritten), (capitals, letters::Reading::InCapitals)] {
                    self.start(&label);
                    let finding = letters::find_by(programs, &programs[program].rules, program, &wanted, reading, Way::First);
                    let own = wanted.name_by(reading);
                    let source = if own == name { source.to_vec() } else { own.as_bytes().to_vec() };
                    self.call_finding(&finding, own, &source, &call, prototype.map(|_| (&*g, &*length, which)));
                }
            }
            Operand::Item(p) if matches!(&*p.kind, cobaltite_runtime::Kind::Text) => {
                // As the interpreter: the program is found when the CALL is executed.
                let name = self.place(p);
                let id = self.value();
                let what = self.text(&format!("the name of the program in {}", p.name));
                self.line(format!("{id} = call i32 @cbl_find_program(ptr %ctx, i32 {program}, ptr {}, i64 {}, i1 true, i1 false, i32 {what}, i1 {})", name.ptr, name.len, otherwise.is_some()));
                let none = self.label();
                let cases: Vec<(usize, String)> = (0..programs.len()).map(|i| (i, self.label())).collect();
                let all: String = cases.iter().map(|(i, l)| format!(" i32 {i}, label %{l}")).collect();
                self.line(format!("switch i32 {id}, label %{none} [{all} ]"));
                for (i, label) in cases {
                    self.start(&label);
                    self.loaded_as(i, true);
                    self.call_found(i, true, true, false, arguments, returning, convention, then);
                }
                self.start(&none);
                self.call_entry_named(&name.ptr, &name.len, arguments, returning, convention, then);
                // Its byte can be the number of a routine as well, as X"91" is the letter j of EBCDIC.
                let (at, length) = if programs[program].ebcdic {
                    let (to, to_len) = (self.alloca("ptr"), self.alloca("i64"));
                    self.line(format!("call void @cbl_number_for_letter(ptr %ctx, i32 {program}, ptr {}, i64 {}, ptr {to}, ptr {to_len})", name.ptr, name.len));
                    let (at, length) = (self.value(), self.value());
                    self.line(format!("{at} = load ptr, ptr {to}"));
                    self.line(format!("{length} = load i64, ptr {to_len}"));
                    (at, length)
                } else {
                    (name.ptr.clone(), name.len.clone())
                };
                self.extension(&at, &length, true, arguments, returning, then);
                self.called_by_file(&at, &length, None, arguments, returning, convention, then);
                if convention.returning_is_first {
                    self.line(format!("call void @cbl_with_1024(ptr %ctx, ptr {at}, i64 {length})"));
                }
                self.described(&at, &length, None, arguments, returning, then);
                match otherwise {
                    Some(o) => {
                        let o = self.to(o);
                        self.line(format!("br label %{o}"))
                    }
                    None => {
                        self.line(format!("call void @cbl_no_program(ptr %ctx, ptr {at}, i64 {length})"));
                        self.line("unreachable");
                    }
                }
            }
            Operand::Item(p) if matches!(&*p.kind, cobaltite_runtime::Kind::Pointer(_)) => {
                // As the interpreter's `callable`: the program which the pointer has the address
                // of, or one which is only described.
                let at = self.place(p);
                let name = self.text(&p.name);
                let (called, called_len) = (self.alloca("ptr"), self.alloca("i64"));
                let id = self.call("i32", "cbl_called", &format!("ptr %ctx, ptr {}, i64 {}, i1 {}, i32 {name}, ptr {called}, ptr {called_len}", at.ptr, at.len, is_little(p)));
                let none = self.label();
                let cases: Vec<(usize, String)> = (0..programs.len()).map(|i| (i, self.label())).collect();
                // [MF] The entry points of ENTRY statements have the numbers after the programs.
                let points: Vec<_> = cobaltite_runtime::programs::entry_points(programs).into_iter().map(|e| (e, self.label())).collect();
                let labels = cases.iter().map(|c| &c.1).chain(points.iter().map(|p| &p.1));
                let all: String = labels.enumerate().map(|(i, l)| format!(" i32 {i}, label %{l}")).collect();
                self.line(format!("switch i32 {id}, label %{none} [{all} ]"));
                for (i, label) in cases {
                    self.start(&label);
                    self.loaded_as(i, false);
                    self.call_found(i, true, false, false, arguments, returning, convention, then);
                }
                for ((i, k), label) in points {
                    self.start(&label);
                    self.call_entry(i, k, false, arguments, returning, convention, &format!("b{then}"));
                }
                self.start(&none);
                let (name, length) = (self.value(), self.value());
                self.line(format!("{name} = load ptr, ptr {called}"));
                self.line(format!("{length} = load i64, ptr {called_len}"));
                self.call_entry_named(&name, &length, arguments, returning, convention, then);
                if convention.returning_is_first {
                    self.line(format!("call void @cbl_with_1024(ptr %ctx, ptr {name}, i64 {length})"));
                }
                // Its name is in the encoding of the source, as one in an item.
                self.extension(&name, &length, true, arguments, returning, then);
                self.described(&name, &length, None, arguments, returning, then);
                match otherwise {
                    Some(o) => {
                        let o = self.to(o);
                        self.line(format!("br label %{o}"))
                    }
                    None => {
                        self.line(format!("call void @cbl_no_program(ptr %ctx, ptr {name}, i64 {length})"));
                        self.line("unreachable");
                    }
                }
            }
            _ => self.unsupported("CALL of a program whose name is in an item which is not alphanumeric"),
        }
    }

    /// [MF] CHAIN of program `program` with the values of `arguments`: the target is found, the values are moved into the
    /// storage of the new run unit, all programs are cancelled and `main` starts the target (design/calls.md, "CHAIN and the
    /// CHAINING header").
    fn chain_program(&mut self, program: &Operand, using: ChainUsing, otherwise: Option<BlockId>) {
        let programs = self.programs;
        let caller = self.program;
        self.line("call void @cbl_chain_unit_check(ptr %ctx)");
        match program {
            Operand::Text(bytes) => {
                let (name, source) = match self.literal_name(bytes) {
                    Ok(found) => found,
                    Err(text) => return self.fail(&text),
                };
                let is_dynamic = !programs[caller].calls_statically;
                let wanted = Wanted { name: &name, in_capitals: None, by: By::Chain, is_dynamic };
                let found = cobaltite_ir::programs::findings(programs, caller, &wanted);
                if let [one] = &found[..] {
                    return self.chain_finding(one, &name, source, using, otherwise);
                }
                // [MF] The readings of a name without quotation marks do not agree: which one counts, the run tells (UCA082).
                let which = self.t.meta.letters.len();
                self.t.meta.letters.push(LettersMeta {
                    is_dynamic,
                    by: By::Chain,
                    has_phrase: otherwise.is_some(),
                    in_capitals: None,
                    prototype: None,
                });
                let (g, length) = self.name_global(source);
                let reading = self.call("i32", "cbl_letters", &format!("ptr %ctx, i32 {caller}, ptr {g}, i64 {length}, i32 {which}"));
                let (written, capitals) = (self.label(), self.label());
                self.line(format!("switch i32 {reading}, label %{written} [ i32 2, label %{capitals} ]"));
                for (label, reading) in [(written, letters::Reading::AsWritten), (capitals, letters::Reading::InCapitals)] {
                    self.start(&label);
                    let finding = letters::find_by(programs, &programs[caller].rules, caller, &wanted, reading, Way::First);
                    let own = wanted.name_by(reading);
                    let source = if own == name { source.to_vec() } else { own.as_bytes().to_vec() };
                    self.chain_finding(&finding, own, &source, using, otherwise);
                }
            }
            Operand::Item(p) if matches!(&*p.kind, Kind::Text) => {
                // As the interpreter: the target is found when the CHAIN is executed.
                let name = self.place(p);
                let id = self.call(
                    "i32",
                    "cbl_chain_item",
                    &format!("ptr %ctx, i32 {caller}, ptr {}, i64 {}, i1 true, i1 {}", name.ptr, name.len, otherwise.is_some()),
                );
                let none = self.label();
                let cases: Vec<(usize, String)> = (0..programs.len()).map(|i| (i, self.label())).collect();
                let all: String = cases.iter().map(|(i, l)| format!(" i32 {i}, label %{l}")).collect();
                self.line(format!("switch i32 {id}, label %{none} [{all} ]"));
                for (i, label) in cases {
                    self.start(&label);
                    self.line(format!("call void @cbl_chain_target(ptr %ctx, i32 {caller}, i32 {i}, i64 0)"));
                    self.chain_to(i, using);
                }
                self.start(&none);
                match otherwise {
                    Some(o) => {
                        let o = self.to(o);
                        self.line(format!("br label %{o}"));
                    }
                    None => {
                        self.line(format!("call void @cbl_no_chain_program(ptr %ctx, i32 {caller}, ptr {}, i64 {})", name.ptr, name.len));
                        self.line("unreachable");
                    }
                }
            }
            _ => self.unsupported("CHAIN of a program whose name is in an item which is not alphanumeric"),
        }
    }

    /// What `main` does for a CHAIN whose name finds `finding`.
    fn chain_finding(&mut self, finding: &Finding, name: &str, source: &[u8], using: ChainUsing, otherwise: Option<BlockId>) {
        match *finding {
            Finding::Program(id) => self.chain_to(id, using),
            Finding::Entry(id, _) => {
                let text = cobaltite_runtime::statements::chain_entry(name, &self.programs[id].name);
                self.fail(&text);
            }
            Finding::SeveralEntries => self.fail(&several_entries(name)),
            Finding::SeveralPrograms => self.fail(&several_programs(name)),
            Finding::Nothing => {
                let caller = self.program;
                let (g, length) = self.name_global(source);
                self.line(format!("call void @cbl_chain_no_program_check(ptr %ctx, i32 {caller}, ptr {g}, i64 {length})"));
                match otherwise {
                    Some(o) => {
                        let o = self.to(o);
                        self.line(format!("br label %{o}"));
                    }
                    None => {
                        self.line(format!("call void @cbl_no_chain_program(ptr %ctx, i32 {caller}, ptr {g}, i64 {length})"));
                        self.line("unreachable");
                    }
                }
            }
        }
    }

    /// A CHAIN which passes control to program `id` of `self.programs`: the checks of the target, the values moved into its
    /// globals `@chainarg`, the cancel-all of `cbl_chain` and the end of this program.
    fn chain_to(&mut self, id: usize, (arguments, moves): ChainUsing) {
        let programs = self.programs;
        let values = match cobaltite_ir::chains::values(programs, self.program, id, arguments, moves) {
            Ok(values) => values,
            Err(text) => return self.fail(&text),
        };
        let target = &programs[id];
        let mut sizes = Vec::new();
        // Every value is made before the first one is written: an operand can be a parameter of a CHAIN before, whose storage is used again.
        for (i, (a, value)) in arguments.iter().zip(&values).enumerate() {
            for (condition, text) in &value.stops {
                let (stop, on) = (self.label(), self.label());
                self.condition(condition, &stop, &on);
                self.start(&stop);
                self.fail(text);
                self.start(&on);
            }
            let from = Place { kind: value.from.clone(), ..a.place.clone() };
            let (tag, kind, ptr, len, name) = self.source(&Operand::Item(from));
            let parameter = self.text(target.parameter_name(i));
            self.line(format!("call void @cbl_move_from(ptr %ctx, i32 {tag}, i32 {kind}, ptr {ptr}, i64 {len}, i32 {name})"));
            if let Some((number, size)) = &value.through {
                let kind = self.t.kind(number);
                self.line(format!("call void @llvm.memset.p0.i64(ptr @chaincut{id}.{i}, i8 0, i64 {size}, i1 false)"));
                self.line(format!("call void @cbl_move_to(ptr %ctx, i32 {kind}, ptr @chaincut{id}.{i}, i64 {size}, i32 {parameter})"));
                self.line(format!("call void @cbl_move_from(ptr %ctx, i32 {tag}, i32 {kind}, ptr @chaincut{id}.{i}, i64 {size}, i32 {parameter})"));
            }
            let (kind, size) = (self.t.kind(&value.to), self.storage_of(value, &len));
            self.line(format!("call void @llvm.memset.p0.i64(ptr @chainnew{id}.{i}, i8 0, i64 {size}, i1 false)"));
            self.line(format!("call void @cbl_move_to(ptr %ctx, i32 {kind}, ptr @chainnew{id}.{i}, i64 {size}, i32 {parameter})"));
            sizes.push(size);
        }
        let text = self.t.kind(&std::rc::Rc::new(cobaltite_runtime::Kind::Text));
        for (i, a) in arguments.iter().enumerate() {
            let (name, size) = (self.text(&a.place.name), &sizes[i]);
            if target.is_under_longer_record(i) {
                self.line(format!("store i64 {size}, ptr getelementptr inbounds ([{} x i64], ptr @chainlens{id}, i64 0, i64 {i})", target.parameters.len()));
            }
            let tag = cobaltite_native::ITEM;
            self.line(format!("call void @cbl_move_from(ptr %ctx, i32 {tag}, i32 {text}, ptr @chainnew{id}.{i}, i64 {size}, i32 {name})"));
            self.line(format!("call void @cbl_move_to(ptr %ctx, i32 {text}, ptr @chainarg{id}.{i}, i64 {size}, i32 {name})"));
        }
        if arguments.is_empty() {
            self.line(format!("call void @cbl_chain(ptr %ctx, i32 {id}, i64 0, ptr null, ptr null)"));
        } else {
            self.line(format!("call void @cbl_chain(ptr %ctx, i32 {id}, i64 {}, ptr @chainptrs{id}, ptr @chainlens{id})", arguments.len()));
        }
        self.leave_function();
    }

    /// The bytes of `cobaltite_ir::moved::Value::storage` for an operand of `len` bytes, which only the run can know.
    fn storage_of(&mut self, value: &cobaltite_ir::moved::Value, len: &str) -> String {
        let Some(most) = value.most else { return value.size.to_string() };
        if let Ok(passed) = len.parse() {
            return value.storage(passed).to_string();
        }
        let mut size = len.to_string();
        for (is, bound) in [("ugt", value.size), ("ult", most)] {
            let (stays, bounded) = (self.value(), self.value());
            self.line(format!("{stays} = icmp {is} i64 {size}, {bound}"));
            self.line(format!("{bounded} = select i1 {stays}, i64 {size}, i64 {bound}"));
            size = bounded;
        }
        size
    }

    /// A CALL by a literal with the name `name`, `source` in the bytes of the source, which finds this. `letters`: [MF] the name and the number of
    /// a CALL whose call prototype counts by one reading alone.
    fn call_finding(&mut self, finding: &Finding, name: &str, source: &[u8], call: &Named, letters: Option<(&str, &str, usize)>) {
        let is_dynamic = !self.programs[self.program].calls_statically;
        let Named { arguments, returning, convention, then, otherwise } = *call;
        let program = self.program;
        if let (Some((g, length, which)), true) = (letters, matches!(finding, Finding::Nothing | Finding::Program(_) | Finding::Entry(..))) {
            let is_found = *finding != Finding::Nothing;
            self.line(format!("call void @cbl_counts_prototype(ptr %ctx, i32 {program}, ptr {g}, i64 {length}, i32 {which}, i1 {is_found})"));
        }
        match *finding {
            Finding::Program(id) => {
                self.loaded_as(id, true);
                self.call_found(id, is_dynamic, true, true, arguments, returning, convention, then)
            }
            // [MF] As the interpreter: an entry point, before what else a name which no program has can be.
            Finding::Entry(id, k) => self.call_entry(id, k, true, arguments, returning, convention, &format!("b{then}")),
            Finding::SeveralPrograms => self.fail(&several_programs(name)),
            Finding::SeveralEntries => self.fail(&several_entries(name)),
            Finding::Nothing => {
                // The characters of the name for the class extension, its bytes in the encoding of the source for the rest, as of a name in
                // an item.
                let literal = self.bytes_global(name.as_bytes());
                self.extension(&literal, &name.len().to_string(), false, arguments, returning, then);
                let (g, length) = self.name_global(source);
                self.called_by_file(&g, &length, Some(name), arguments, returning, convention, then);
                self.described(&g, &length, Some(name), arguments, returning, then);
                match otherwise {
                    Some(o) => {
                        let o = self.to(o);
                        self.line(format!("br label %{o}"))
                    }
                    None => self.run_time_error(&cobaltite_runtime::statements::no_program(name)),
                }
            }
        }
    }

    /// [MF] Before a CALL of a program which is not there looks further: a CALL of a class
    /// extension registers its methods, as in the interpreter's `call`, and goes on at `then`.
    /// Only for a run with class extensions.
    fn extension(&mut self, name: &str, len: &str, is_item: bool, arguments: &[cobaltite_ir::Argument], returning: Option<&Returning>, then: BlockId) {
        if !self.programs.iter().any(|p| matches!(p.unit, Unit::Class { extends: Some(_), .. })) {
            return;
        }
        let is_given = !arguments.is_empty() || returning.is_some();
        let is_it = self.call("i1", "cbl_extension", &format!("ptr %ctx, ptr {name}, i64 {len}, i1 {is_item}, i1 {is_given}"));
        let other = self.label();
        self.line(format!("br i1 {is_it}, label %b{then}, label %{other}"));
        self.start(&other);
    }

    /// [MF] Notes that a program is there by its own name, or by the one which it has already if a pointer calls it (`cbl_loaded_as`).
    fn loaded_as(&mut self, id: usize, by_name: bool) {
        if self.programs[id].ranked_file().is_some() {
            self.line(format!("call void @cbl_loaded_as(ptr %ctx, i32 {}, i32 {id}, i1 {by_name})", self.program));
        }
    }

    /// [MF] A CALL of a name which nothing else has: the program whose file has it, before anything looks at the arguments. The code after this is for
    /// the name which no file has. `literal`: the name, if it is not in an item.
    #[allow(clippy::too_many_arguments, reason = "they are the parts of the statement")]
    fn called_by_file(&mut self, name: &str, length: &str, literal: Option<&str>, arguments: &[cobaltite_ir::Argument], returning: Option<&Returning>, convention: Convention, then: BlockId) {
        let programs = self.programs;
        let can_be = |file: &str| literal.is_none_or(|l| l.to_uppercase() == file.to_uppercase());
        let cases: Vec<usize> = (0..programs.len()).filter(|&i| programs[i].file_name.as_deref().is_some_and(can_be)).collect();
        if cases.is_empty() {
            return;
        }
        let is_dynamic = literal.is_none() || !programs[self.program].calls_statically;
        let id = self.call("i32", "cbl_find_by_file", &format!("ptr %ctx, i32 {}, ptr {name}, i64 {length}, i1 {is_dynamic}", self.program));
        let none = self.label();
        let cases: Vec<(usize, String)> = cases.into_iter().map(|i| (i, self.label())).collect();
        let all: String = cases.iter().map(|(i, l)| format!(" i32 {i}, label %{l}")).collect();
        self.line(format!("switch i32 {id}, label %{none} [{all} ]"));
        for (i, label) in cases {
            self.start(&label);
            self.call_found(i, is_dynamic, true, literal.is_some(), arguments, returning, convention, then);
        }
        self.start(&none);
    }

    /// [MF] After a CANCEL which found the program `id`, negative for none: that whose file has the name.
    fn cancelled_by_file(&mut self, name: &str, length: &str, id: &str) {
        if self.programs.iter().any(|p| p.file_name.is_some()) {
            self.line(format!("call void @cbl_cancel_by_file(ptr %ctx, i32 {}, ptr {name}, i64 {length}, i32 {id})", self.program));
        }
    }

    /// CANCEL of the program which a name stands for, if there is one.
    fn cancel(&mut self, name: &Operand) {
        let program = self.program;
        match name {
            Operand::Text(bytes) => {
                let found = self.literal_name(bytes).map(|(name, source)| {
                    let wanted = Wanted { name: &name, in_capitals: None, by: By::Cancel, is_dynamic: true };
                    (cobaltite_ir::programs::findings(self.programs, program, &wanted), name, source)
                });
                match found.as_ref().map(|(found, name, source)| (&found[..], name, source)) {
                    Ok(([Finding::Program(id)], ..)) => self.line(format!("call void @cbl_cancel(ptr %ctx, i32 {program}, i32 {id})")),
                    Ok(([Finding::Nothing], _, source)) => {
                        let (g, length) = self.name_global(source);
                        self.cancelled_by_file(&g, &length, "-1");
                    }
                    Ok(([Finding::SeveralPrograms | Finding::SeveralEntries | Finding::Entry(..)], name, _)) => {
                        // The run ends there; what comes after it in the block is never reached.
                        let i = self.text(&several_programs(name));
                        self.line(format!("call void @cbl_fail(ptr %ctx, i32 {i})"));
                    }
                    // [MF] The readings of a name without quotation marks do not agree (UCA082): as a name in an item.
                    Ok((_, _, source)) => {
                        let (g, length) = self.name_global(source);
                        let what = self.text("the name of the program");
                        let id = self.call("i32", "cbl_find_program", &format!("ptr %ctx, i32 {program}, ptr {g}, i64 {length}, i1 true, i1 true, i32 {what}, i1 false"));
                        self.line(format!("call void @cbl_cancel(ptr %ctx, i32 {program}, i32 {id})"));
                        self.cancelled_by_file(&g, &length, &id);
                    }
                    Err(text) => {
                        let i = self.text(text);
                        self.line(format!("call void @cbl_fail(ptr %ctx, i32 {i})"));
                    }
                }
            }
            Operand::Item(p) if matches!(&*p.kind, cobaltite_runtime::Kind::Text) => {
                let name = self.place(p);
                let id = self.value();
                let what = self.text(&format!("the name of the program in {}", p.name));
                self.line(format!("{id} = call i32 @cbl_find_program(ptr %ctx, i32 {program}, ptr {}, i64 {}, i1 true, i1 true, i32 {what}, i1 false)", name.ptr, name.len));
                self.line(format!("call void @cbl_cancel(ptr %ctx, i32 {program}, i32 {id})"));
                self.cancelled_by_file(&name.ptr, &name.len, &id);
            }
            _ => self.refuse("CANCEL of a program whose name is in an item which is not alphanumeric"),
        }
    }

    /// Before a routine of the run-time system does anything: an item after RETURNING of its CALL, for which it has no
    /// value, ends the run, or keeps its value with a warning (`cbl_returning_from`).
    fn returning_from(&mut self, name: &str, length: &str, returning: Option<&Returning>) {
        if let Some(Returning::Item(to)) = returning {
            let item = self.text(&to.name);
            self.line(format!("call void @cbl_returning_from(ptr %ctx, ptr {name}, i64 {length}, i32 {item})"));
            if self.checks_returned && matches!(&*to.kind, Kind::Object) {
                let at = self.place(to).ptr;
                self.returned_to(to, &at);
            }
        }
    }

    /// [MF] The CALL or INVOKE put what came back into `to`, which is at `ptr`: noted for the check of the object, just
    /// before the statement goes on, as the program which was called can have made calls of its own.
    fn returned_to(&mut self, to: &Place, ptr: &str) {
        if self.checks_returned && matches!(&*to.kind, Kind::Object) {
            self.line(format!("store ptr {ptr}, ptr @returned_at"));
        }
    }

    /// A CALL of a program which is not there, whose name is at `name`: if the description of
    /// the input tells what it does, it does that and goes on to `then`, as the interpreter's
    /// `call_described`; else the code after this is for the program which is not there. Before
    /// that, it can be a call of DL/I; `literal` is the name if it is not in an item.
    fn described(&mut self, name: &str, length: &str, literal: Option<&str>, arguments: &[cobaltite_ir::Argument], returning: Option<&Returning>, then: BlockId) {
        self.check_behind_answered(name, length, arguments);
        // What is not of the run uses its arguments, as the interpreter's `call` has it.
        self.check_known_given(name, length, literal, arguments);
        self.library_call(name, length, literal, arguments, returning, then);
        self.unit_call(name, length, literal, arguments, returning, then);
        if literal.is_none_or(|n| cobaltite_native::dli::is_dli_call(n).is_some()) {
            self.dli_call(name, length, arguments, returning, then);
        }
        let programs = self.programs;
        let program = self.program;
        if programs[program].oracle.is_some() {
            self.oracle_call(name, length, arguments, returning, then);
        }
        self.opentp1_call(name, length, literal, arguments, returning, then);
        self.mq_call(name, length, literal, arguments, returning, then);
        let (yes, no) = (self.label(), self.label());
        let (how, item) = match returning {
            None => (cobaltite_native::RETURNS_NONE, None),
            Some(Returning::Nothing) => (cobaltite_native::RETURNS_NOTHING, None),
            Some(Returning::Item(to)) => (cobaltite_native::RETURNS_ITEM, Some(to)),
        };
        let item_name = item.map_or(0, |to| self.text(&to.name));
        let is = self.call("i1", "cbl_described", &format!("ptr %ctx, i32 {program}, ptr {name}, i64 {length}, i32 {how}, i32 {item_name}"));
        self.line(format!("br i1 {is}, label %{yes}, label %{no}"));
        self.start(&yes);
        // It reads none of its arguments, so it needs no field of the EIB which it gets, as in the interpreter.
        // As the interpreter, it can only set what it gets BY REFERENCE.
        let reached: Vec<_> = arguments.iter().filter(|a| matches!(a.passing, Passing::Reference)).collect();
        let count = reached.len();
        let (ptrs, lens) = (self.alloca(&format!("[{} x ptr]", count.max(1))), self.alloca(&format!("[{} x i64]", count.max(1))));
        for (i, a) in reached.into_iter().enumerate() {
            let (ptr, len, _) = self.argument_range(a);
            let (ps, ls) = (self.value(), self.value());
            self.line(format!("{ps} = getelementptr [{} x ptr], ptr {ptrs}, i64 0, i64 {i}", count.max(1)));
            self.line(format!("store ptr {ptr}, ptr {ps}"));
            self.line(format!("{ls} = getelementptr [{} x i64], ptr {lens}, i64 0, i64 {i}", count.max(1)));
            self.line(format!("store i64 {len}, ptr {ls}"));
        }
        let code = &programs[program].return_code;
        let Some((of, at)) = self.fixed(program, code) else {
            self.refuse("a RETURN-CODE which is not at a fixed place");
            return;
        };
        let rc = self.value();
        self.line(format!("{rc} = getelementptr i8, ptr @m{of}, i64 {at}"));
        let kind = self.t.kind(&code.kind);
        // What it sets can be a subscript of the item after RETURNING, which is found with those of before or of after.
        let held = self.held_subscripts(returning);
        self.wants_part_in_area(returning, &held);
        self.line(format!(
            "call void @cbl_described_call(ptr %ctx, i32 {program}, ptr {ptrs}, ptr {lens}, i64 {count}, ptr %args, ptr %lens, i64 %count, ptr {rc}, i64 {}, i32 {kind})",
            code.size
        ));
        if let Some(to) = item {
            let (a, kind) = (self.place_held(to, held), self.t.kind(&to.kind));
            self.line(format!("call void @cbl_described_given(ptr %ctx, ptr {}, i64 {}, i32 {kind}, i32 {item_name})", a.ptr, a.len));
            self.returned_to(to, &a.ptr);
        }
        self.line(format!("br label %b{then}"));
        self.start(&no);
    }

    /// Program `id` starts: as at first if it is made anew, an INITIAL program which came back,
    /// one in it, one which was cancelled, or one which a link level of CICS uses again; and
    /// with what each call has of its own as at first.
    pub(super) fn enter_program(&mut self, id: usize) {
        let programs = self.programs;
        let callee = &programs[id];
        let has_initial_cds = callee.communications.iter().any(|c| c.is_initial);
        let is_new = has_initial_cds.then(|| self.call("i1", "cbl_is_new", &format!("ptr %ctx, i32 {id}")));
        let renews = self.value();
        self.line(format!("{renews} = call i1 @cbl_enter(ptr %ctx, i32 {id})"));
        // [MF] Each INVOKE of a method begins with the GO TOs as written, as the interpreter's `enter` and `activate` (T1351).
        if matches!(callee.unit, Unit::Method(_)) {
            for paragraph in self.alters[id].clone() {
                self.line(format!("store i32 -1, ptr @alt{id}.{paragraph}"));
            }
        }
        if self.renewed[id] || self.cancels || self.levels {
            let (fresh, on) = (self.label(), self.label());
            self.line(format!("br i1 {renews}, label %{fresh}, label %{on}"));
            self.start(&fresh);
            self.line(format!("call void @llvm.memcpy.p0.p0.i64(ptr @m{id}, ptr @first{id}, i64 {}, i1 false)", callee.memory.len()));
            for paragraph in self.alters[id].clone() {
                self.line(format!("store i32 -1, ptr @alt{id}.{paragraph}"));
            }
            self.line(format!("br label %{on}"));
            self.start(&on);
        }
        // LOCAL-STORAGE and the like, as at first.
        if !callee.local.is_empty() {
            self.call("ptr", "cbl_activation", &format!("ptr %ctx, i32 {id}, ptr @m{id}, ptr @first{id}"));
            if !callee.unset.is_empty() {
                self.line(format!("call void @again{id}()"));
            }
        }
        if let Some(is_new) = is_new {
            let (fresh, on) = (self.label(), self.label());
            self.line(format!("br i1 {is_new}, label %{fresh}, label %{on}"));
            self.start(&fresh);
            let prefix = self.value();
            let initial = self.initial_cds(id, false, &prefix);
            self.body.push_str(&initial);
            self.line(format!("br label %{on}"));
            self.start(&on);
        }
    }

    /// The function of the program comes back to what called it.
    pub(super) fn leave_function(&mut self) {
        let program = self.program;
        if !self.outer_declaratives[program].is_empty() || self.frames {
            self.line(format!("call void @cbl_frame_leave(ptr %ctx, i32 {program}, i32 %declarative)"));
        }
        self.line("call void @cbl_performs_end(ptr %perf)");
        self.line("ret void");
    }

    /// After a program which was called came back, or a declarative of one around this one: if
    /// XCTL, RETURN or an abend of CICS makes the programs leave, this one leaves too, or goes to
    /// its label of HANDLE ABEND. For a program which was called, `called` has it and the copies
    /// which it was called with.
    fn leaves_if_unwinding(&mut self, called: Option<(usize, &[Place])>) {
        if !self.unwinds {
            return;
        }
        let next = self.call("i32", "cbl_unwinding", "ptr %ctx");
        let is_on = self.value();
        self.line(format!("{is_on} = icmp eq i32 {next}, {}", cobaltite_native::cics::GOES_ON));
        let (leaves, on) = (self.label(), self.label());
        self.line(format!("br i1 {is_on}, label %{on}, label %{leaves}"));
        self.start(&leaves);
        if let Some((id, copies)) = called {
            self.line(format!("call void @cbl_came_back(ptr %ctx, i32 {id})"));
            if !self.programs[id].unset.is_empty() {
                self.line(format!("call void @again{id}()"));
            }
            for p in copies {
                let at = self.place(p);
                self.line(format!("call void @cbl_forget_copy(ptr %ctx, ptr {}, i64 {})", at.ptr, at.len));
            }
        }
        self.goes_to(&next, None);
        self.start(&on);
    }

    /// The CALL of program `id`, which was found by its name or through a pointer (`by_name` is
    /// false then), and on to `then`.
    /// [MF] INVOKE: the runtime finds the method by its name, as the interpreter's
    /// `invoke_by_name`, and does what the class library does; the method is called here as a
    /// program is, of those which can have the name.
    fn invoke(&mut self, invoke: &cobaltite_ir::Invoke) {
        let programs = self.programs;
        let (Some(arguments), Some(method)) = (&invoke.cobol, &invoke.method) else {
            return self.unsupported("object-oriented COBOL of IBM");
        };
        let is_class = |name: &str| programs.iter().any(|p| matches!(&p.unit, Unit::Class { name: n, .. } if n == name));
        // Where the item after RETURNING is, and how many bytes it has: found once, before the INVOKE is executed the first time, as the
        // methods which run before it is executed again can change its subscripts (`Frame::invoke_held` of the interpreter).
        let (given, given_len, given_all, shape, given_name) = match &invoke.returning {
            Returning::Item(to) => {
                let a = self.place(to);
                let all = self.storage_from(to, &a);
                (a.ptr, a.len, all, cobaltite_runtime::objects::shape_of(&to.kind), self.text(&to.name))
            }
            _ => ("null".to_string(), "0".to_string(), None, 0, 0),
        };
        // Where the INVOKE is executed again after the PROCEDURE DIVISION of a class, and after each method which the runtime asks.
        let again = self.label();
        self.line(format!("br label %{again}"));
        self.start(&again);
        // The method which was executed left its own position.
        let position = self.position.clone();
        let position = self.t.position(&position, &self.sources[self.program]);
        self.line(format!("call void @cbl_at(ptr %ctx, i32 {position})"));
        let (kind, target, target_len, target_name) = match &invoke.target {
            Invoked::Class(c) if !is_class(c) && !is_compiled_library(c) => return self.unsupported(&format!("INVOKE of {c}, a class of the class library")),
            Invoked::Object(p) => {
                let a = self.place(p);
                (cobaltite_native::objects::TO_OBJECT, a.ptr, a.len, self.text(&p.name))
            }
            Invoked::Class(c) => (cobaltite_native::objects::TO_CLASS, "null".to_string(), "0".to_string(), self.text(c)),
            // [MF] The item is the first argument (opfwin).
            Invoked::Data => (cobaltite_native::objects::TO_DATA, "null".to_string(), "0".to_string(), self.text(&arguments[0].place.name)),
            // With SELF, which "raiseException" passes to the exception handler.
            Invoked::Super => {
                let Unit::Method(cobaltite_ir::Method { myself: Some(myself), .. }) = &programs[self.program].unit else { unreachable!("SUPER is in a method, which has SELF") };
                let a = self.place(myself);
                (cobaltite_native::objects::TO_SUPER, a.ptr, a.len, self.text(&myself.name))
            }
        };
        // The name of the method as the program has it, in the encoding of the source or national,
        // for the runtime, and the text which tells where it is if its bytes are no characters.
        let (name, name_len, is_national, known, what) = match method {
            Operand::Text(bytes) => match self.programs[self.program].name_of_bytes(bytes) {
                Ok(characters) => (self.bytes_global(bytes), bytes.len().to_string(), false, Some(characters), String::new()),
                Err(e) => {
                    return self.fail(&format!("not supported: the name of the method: {e}, the encoding in which the source is read"));
                }
            },
            Operand::National(bytes) => match cobaltite_runtime::characters_of_national(bytes) {
                Ok(characters) => (self.bytes_global(bytes), bytes.len().to_string(), true, Some(String::from_utf8(characters).expect("national characters are made UTF-8")), String::new()),
                Err(fault) => return self.fail(&fault.to_string()),
            },
            Operand::Item(p) => {
                let a = self.place(p);
                (a.ptr, a.len, p.kind.is_national(), None, format!("the name of the method in {}", p.name))
            }
            _ => return self.unsupported("the name of a method which is neither a literal nor an item"),
        };
        let what = self.text(&what);
        let known = known.map(|k| k.trim_end_matches(' ').to_string());
        // As the interpreter, before the method is looked for.
        self.eib_outside(true, &name, &name_len, is_national, arguments);
        // What the methods of the class library get.
        let count = arguments.len();
        let all = self.alloca(&format!("[{} x {{ ptr, i64, i32, i32, i32 }}]", count.max(1)));
        for (i, a) in arguments.iter().enumerate() {
            let (ptr, len) = match a.passing {
                Passing::Omitted => ("null".to_string(), "0".to_string()),
                _ => {
                    let at = self.place(&a.place);
                    (at.ptr, at.len)
                }
            };
            let name = self.text(&a.place.name);
            let shape = cobaltite_runtime::objects::shape_of(&a.place.kind);
            let passing = match a.passing {
                Passing::Omitted => cobaltite_native::objects::OMITTED,
                Passing::Value(_) => cobaltite_native::objects::BY_VALUE,
                Passing::Reference if a.is_copy => cobaltite_native::objects::BY_CONTENT,
                Passing::Reference => cobaltite_native::objects::BY_REFERENCE,
            };
            for (field, value) in [("ptr", ptr), ("i64", len), ("i32", name.to_string()), ("i32", shape.to_string()), ("i32", passing.to_string())].into_iter().enumerate() {
                let at = self.value();
                self.line(format!("{at} = getelementptr [{} x {{ ptr, i64, i32, i32, i32 }}], ptr {all}, i64 0, i64 {i}, i32 {field}", count.max(1)));
                self.line(format!("store {} {}, ptr {at}", value.0, value.1));
            }
        }
        // Where the arguments are which a method written in COBOL gets, found before cbl_invoke
        // makes its object the current one: an item of the data of the current object is that of
        // the object which invokes, as in the interpreter.
        let addressed: Vec<(String, String)> = arguments
            .iter()
            .map(|a| match a.passing {
                Passing::Omitted => ("null".to_string(), "0".to_string()),
                _ => {
                    let (p, l, _) = self.argument(a);
                    (p, l)
                }
            })
            .collect();
        let program = self.program;
        let found = self.call(
            "i32",
            "cbl_invoke",
            &format!(
                "ptr %ctx, i32 {program}, i32 {kind}, ptr {target}, i64 {target_len}, i32 {target_name}, ptr {name}, i64 {name_len}, i1 {is_national}, i32 {what}, ptr {all}, i64 {count}, ptr {given}, i64 {given_len}, i32 {shape}, i32 {given_name}"
            ),
        );
        // The methods which can have the name, and "doesNotUnderstand", which gets no arguments.
        let is_method = |p: &Program, name: &str| match &p.unit {
            Unit::Method(m) => p.rules.objects == Objects::MicroFocus && m.name.eq_ignore_ascii_case(name),
            _ => false,
        };
        let mut cases: Vec<(usize, usize, bool)> = Vec::new();
        for (id, p) in programs.iter().enumerate() {
            let is_named = match &known {
                Some(k) => is_method(p, k),
                None => matches!(&p.unit, Unit::Method(m) if !m.is_class_initialization()) && p.rules.objects == Objects::MicroFocus,
            };
            if is_named {
                cases.push((id, id, true));
            }
            if is_method(p, "doesNotUnderstand") && p.parameters.is_empty() && p.returning.is_none() {
                cases.push((id + programs.len(), id, false));
            }
        }
        // The classes with a PROCEDURE DIVISION of their own.
        let classes: Vec<usize> = (0..programs.len()).filter(|&k| matches!(programs[k].unit, Unit::Class { initializes: true, .. })).collect();
        // The methods and programs which "invoke" of a Callback or entryCallback, or an exception
        // handler, calls with the addresses which the runtime gives, also for the exceptions which
        // "CompatibilityError" and "malloc" of Base raise.
        let is_left = |k: &str| ["invoke", "raiseException", "raiseExceptionWithTextCollection", "CompatibilityError", "malloc"].iter().any(|m| m.eq_ignore_ascii_case(k));
        let lefts: Vec<usize> = match known.as_deref().is_none_or(is_left) {
            true => (0..programs.len())
                .filter(|&id| match &programs[id].unit {
                    Unit::Method(_) => programs[id].rules.objects == Objects::MicroFocus,
                    Unit::Program => true,
                    _ => false,
                })
                .collect(),
            false => Vec::new(),
        };
        let labels: Vec<String> = cases.iter().map(|_| self.label()).collect();
        let initializing: Vec<String> = classes.iter().map(|_| self.label()).collect();
        let calling: Vec<String> = lefts.iter().map(|_| self.label()).collect();
        // The methods which a SortedCollection asks whether an element comes before another, also
        // one which "asSortedCollection" and the like make, and the copy of "copyWith".
        let is_sorting = |k: &str| ["add", "addAll", "copyWith", "reSort", "setSortMethod", "withAll", "withAllandSortMethod", "asSortedCollection", "asDefaultSortedCollection", "asSortedCollectionWithSort"].iter().any(|m| m.eq_ignore_ascii_case(k));
        let sorters: Vec<usize> = match known.as_deref().is_none_or(is_sorting) {
            true => (0..programs.len()).filter(|&id| matches!(programs[id].unit, Unit::Method(_)) && programs[id].rules.objects == Objects::MicroFocus).collect(),
            false => Vec::new(),
        };
        let sorting: Vec<String> = sorters.iter().map(|_| self.label()).collect();
        // The methods "finalize" which a collection sends to the elements which
        // "removeFirstandFinalize" or "removeLastandFinalize" removed, or which
        // "deepFinalizeWithDepth" destroys.
        let is_finalizing = |k: &str| ["removeFirstandFinalize", "removeLastandFinalize", "deepFinalizeWithDepth"].iter().any(|m| m.eq_ignore_ascii_case(k));
        let finalizers: Vec<usize> = match known.as_deref().is_none_or(is_finalizing) {
            true => (0..programs.len()).filter(|&id| is_method(&programs[id], "finalize")).collect(),
            false => Vec::new(),
        };
        let finalizing: Vec<String> = finalizers.iter().map(|_| self.label()).collect();
        // The methods which "signal" of a component invokes, see `cobaltite_native::objects::SIGNAL_CALL`.
        let signallers: Vec<usize> = match known.as_deref().is_none_or(|k| k.eq_ignore_ascii_case("signal")) {
            true => (0..programs.len()).filter(|&id| matches!(programs[id].unit, Unit::Method(_)) && programs[id].rules.objects == Objects::MicroFocus).collect(),
            false => Vec::new(),
        };
        let signalling: Vec<String> = signallers.iter().map(|_| self.label()).collect();
        // The methods of the Callbacks of iterator methods, see `cobaltite_native::objects::ITERATE_CALL`.
        let iterators: Vec<usize> = match known.as_deref().is_none_or(|k| cobaltite_runtime::objects::ITERATORS.iter().any(|m| m.eq_ignore_ascii_case(k))) {
            true => (0..programs.len()).filter(|&id| matches!(programs[id].unit, Unit::Method(_)) && programs[id].rules.objects == Objects::MicroFocus).collect(),
            false => Vec::new(),
        };
        let iterating: Vec<String> = iterators.iter().map(|_| self.label()).collect();
        // The methods which a method of the class library asks, see `cobaltite_native::objects::ASK_CALL`.
        let askers: Vec<usize> = match known.as_deref().is_none_or(|k| cobaltite_runtime::objects::ASKING.iter().any(|m| m.eq_ignore_ascii_case(k))) {
            true => (0..programs.len()).filter(|&id| matches!(programs[id].unit, Unit::Method(_)) && programs[id].rules.objects == Objects::MicroFocus).collect(),
            false => Vec::new(),
        };
        let asking: Vec<String> = askers.iter().map(|_| self.label()).collect();
        let done = self.label();
        let mut arms: String = cases.iter().zip(&labels).map(|((n, _, _), l)| format!(" i32 {n}, label %{l}")).collect();
        arms.extend(classes.iter().zip(&initializing).map(|(k, l)| format!(" i32 {}, label %{l}", 2 * programs.len() + k)));
        arms.extend(lefts.iter().zip(&calling).map(|(id, l)| format!(" i32 {}, label %{l}", cobaltite_native::objects::LEFT_CALL * programs.len() + id)));
        arms.extend(sorters.iter().zip(&sorting).map(|(id, l)| format!(" i32 {}, label %{l}", cobaltite_native::objects::SORT_CALL * programs.len() + id)));
        arms.extend(finalizers.iter().zip(&finalizing).map(|(id, l)| format!(" i32 {}, label %{l}", cobaltite_native::objects::FINALIZE_CALL * programs.len() + id)));
        arms.extend(signallers.iter().zip(&signalling).map(|(id, l)| format!(" i32 {}, label %{l}", cobaltite_native::objects::SIGNAL_CALL * programs.len() + id)));
        arms.extend(iterators.iter().zip(&iterating).map(|(id, l)| format!(" i32 {}, label %{l}", cobaltite_native::objects::ITERATE_CALL * programs.len() + id)));
        arms.extend(askers.iter().zip(&asking).map(|(id, l)| format!(" i32 {}, label %{l}", cobaltite_native::objects::ASK_CALL * programs.len() + id)));
        self.line(format!("switch i32 {found}, label %{done} [{arms} ]"));
        for (&id, label) in finalizers.iter().zip(&finalizing) {
            self.start(label);
            self.call_found_to(id, false, false, CallArguments::Arguments(&[]), Some(&Returning::Nothing), &again);
        }
        for (&id, label) in signallers.iter().zip(&signalling) {
            self.start(label);
            self.call_found_to(id, false, false, CallArguments::Left, Some(&Returning::Nothing), &again);
        }
        for (&id, label) in iterators.iter().zip(&iterating) {
            self.start(label);
            self.call_found_to(id, false, false, CallArguments::Iterate, Some(&Returning::Nothing), &again);
        }
        for (&id, label) in askers.iter().zip(&asking) {
            self.start(label);
            self.call_found_to(id, false, false, CallArguments::Ask, Some(&Returning::Nothing), &again);
        }
        for (&id, label) in sorters.iter().zip(&sorting) {
            self.start(label);
            self.call_found_to(id, false, false, CallArguments::Sort, Some(&Returning::Nothing), &again);
        }
        for (&id, label) in lefts.iter().zip(&calling) {
            self.start(label);
            let is_program = matches!(programs[id].unit, Unit::Program);
            if is_program && programs[id].cics.is_some() {
                self.fail(&format!("not supported in a compiled program yet: \"invoke\" of an entryCallback for {}, a program for CICS", programs[id].name));
                continue;
            }
            if let (true, Err(text)) = (is_program, cobaltite_ir::check_called_by_system(&programs[id], "\"invoke\" of an entryCallback", &programs[self.program].unspecified)) {
                self.fail(&text);
                continue;
            }
            self.returning_at = Some((given.clone(), given_len.clone(), given_all.clone()));
            self.call_found_to(id, is_program, is_program, CallArguments::Left, Some(&invoke.returning), &format!("b{}", invoke.then));
        }
        for (&k, label) in classes.iter().zip(&initializing) {
            self.start(label);
            self.call_found_to(cobaltite_ir::class_initialization(programs, k), false, false, CallArguments::Arguments(&[]), Some(&Returning::Nothing), &again);
        }
        for ((_, id, with_arguments), label) in cases.iter().zip(&labels) {
            self.start(label);
            let passed = match with_arguments {
                true => CallArguments::Addressed(arguments, &addressed),
                false => CallArguments::Arguments(&[]),
            };
            self.returning_at = Some((given.clone(), given_len.clone(), given_all.clone()));
            self.call_found_to(*id, false, false, passed, Some(&invoke.returning), &format!("b{}", invoke.then));
        }
        // The runtime did it all.
        self.start(&done);
        if let Returning::Item(to) = &invoke.returning {
            self.gets_value(&given, &given_len);
            self.returned_to(to, &given);
        }
        self.line(format!("br label %b{}", invoke.then));
    }

    /// `is_literal`: the CALL names the program by a literal, so that it is this one when it is executed.
    #[allow(clippy::too_many_arguments)]
    fn call_found(&mut self, id: usize, is_dynamic: bool, by_name: bool, is_literal: bool, arguments: &[cobaltite_ir::Argument], returning: Option<&Returning>, convention: Convention, then: BlockId) {
        let with_first = match self.returning_first(id, self.programs[id].has_giving, is_literal, convention, arguments, returning) {
            Ok(all) => all,
            Err(text) => return self.fail(&text),
        };
        let (arguments, returning) = match &with_first {
            Some(all) => (all.arguments.as_slice(), all.returning(returning)),
            None => (arguments, returning),
        };
        self.calls_literal = is_literal;
        self.call_found_to(id, is_dynamic, by_name, CallArguments::Arguments(arguments), returning, &format!("b{then}"));
    }

    /// [MF] The arguments of a CALL with the call convention 1024, as the interpreter has them, or why the CALL ends the
    /// run. If a level accepts the point UCA018, whose warning compiled programs cannot give, a CALL by a literal is not
    /// compiled, and one of a name in an item or of a pointer ends the run where it calls the program.
    fn returning_first(&mut self, id: usize, gives: bool, is_literal: bool, convention: Convention, arguments: &[cobaltite_ir::Argument], returning: Option<&Returning>) -> Result<Option<cobaltite_ir::ReturningFirst>, String> {
        let programs = self.programs;
        let all = cobaltite_ir::returning_first(&programs[id], gives, convention, arguments, returning, &programs[self.program].unspecified)?;
        if all.as_ref().is_some_and(|a| a.notice.is_some()) {
            let what = format!(
                "a CALL of {} with the call convention 1024 where only one of the two has RETURNING (HHMXCHMIXL19): UCA018 is accepted, which compiled programs do not follow yet, as they cannot give its warning",
                programs[id].name
            );
            match is_literal {
                true => self.refuse(what),
                false => return Err(format!("not supported in a compiled program yet: {what}")),
            }
        }
        Ok(all)
    }

    /// [MF] Enters a function of the user as a called program, as the interpreter's `activate`: what ALTER changed in it is as at first
    /// (HRLHLHCPRO01U955), and `result` has no value until the function gives it one. Its ranges of PERFORM are those of the call.
    fn activate(&mut self, function: &str, arguments: &[cobaltite_ir::Argument], result: &Place, then: BlockId) {
        let programs = self.programs;
        let id = cobaltite_ir::programs::function_named(programs, self.program, function).expect("the function is in the source, or it is refused");
        for paragraph in self.alters[id].clone() {
            self.line(format!("store i32 -1, ptr @alt{id}.{paragraph}"));
        }
        let at = self.place(result);
        let text = self.text(&cobaltite_ir::undefined::no_value_text(&programs[id]));
        self.line(format!("call void @cbl_no_value(ptr %ctx, ptr {}, i64 {}, i32 {text})", at.ptr, at.len));
        let returning = Returning::Item(result.clone());
        // The function is fixed by `function_named` at compile time: a literal reference, as a CALL by a literal.
        self.calls_literal = true;
        self.call_found_to(id, false, false, CallArguments::Arguments(arguments), Some(&returning), &format!("b{then}"));
    }

    /// The same, going on at the label `then`, with the arguments of the program, or with the
    /// addresses which the runtime gives.
    fn call_found_to(&mut self, id: usize, is_dynamic: bool, by_name: bool, given: CallArguments, returning: Option<&Returning>, then: &str) {
        let programs = self.programs;
        let program = self.program;
        let callee = &programs[id];
        let by_value = self.rules().by_value;
        let returning_at = self.returning_at.take();
        let entry = self.entry_called.take();
        let is_literal = std::mem::take(&mut self.calls_literal);
        if by_name {
            self.line(format!("call void @cbl_calls(ptr %ctx, i32 {id}, i1 {is_dynamic})"));
        }
        // What the method gives back to a SortedCollection the runtime checks.
        let is_sort = matches!(given, CallArguments::Sort);
        // What it gives back to an iterator method the runtime takes as it is, as it checked it.
        // What it gives back to a method of the class library which asked it, too.
        let answer_to = match given {
            CallArguments::Iterate => Some("cbl_iterate_answer"),
            CallArguments::Ask => Some("cbl_ask_answer"),
            _ => None,
        };
        let is_iterate = answer_to.is_some() && callee.returning.is_some();
        // [MF] Where a part of the item after RETURNING starts, and its length if no number tells it, count as before the call, and the
        // length has to be right (HRLHLHPDF804), as in the interpreter's `call` and `check_returning`.
        let mut held: Option<Vec<String>> = None;
        // The size which such a part then has.
        let mut known: Option<usize> = None;
        if let Some(Returning::Item(to)) = returning.filter(|_| cobaltite_ir::holds_returning_subscripts(self.rules())) {
            if to.part.is_some() && returning_at.is_none() {
                let all = self.held_subscripts(returning);
                self.wants_part_in_area(returning, &all);
                held = Some(all);
            }
            if let (None, Ok(Some(size))) = (to.known_size(), cobaltite_ir::given_size(by_value, callee)) {
                let len = match &returning_at {
                    Some((_, len, _)) => len.clone(),
                    None => held.as_ref().expect("it is a part")[to.subscripts.len() + 1].clone(),
                };
                self.wants_length(&len, size, false, &cobaltite_ir::not_of_size(by_value, callee, to, cobaltite_native::NUMBER_MARK));
                known = Some(size);
            }
        }
        let checked = if is_sort || answer_to.is_some() { Ok(()) } else { cobaltite_ir::check_returning(by_value, callee, returning, known).and_then(|_| cobaltite_ir::check_return_codes(&programs[program], callee, returning)) };
        if let Err(text) = checked {
            return self.fail(&text);
        }
        // RM/COBOL: the item of GIVING is one more argument, and nothing is given back.
        let giving;
        let (given, returning) = match (by_value, given) {
            (cobaltite_ir::ByValue::GivingByReference, CallArguments::Arguments(arguments)) => {
                match cobaltite_ir::with_giving(by_value, callee, arguments, returning) {
                    Ok(all) => {
                        giving = all;
                        (CallArguments::Arguments(&giving), None)
                    }
                    Err(text) => return self.fail(&text),
                }
            }
            (_, given) => (given, returning),
        };
        // [MF] The item of RETURNING of the program is that of the CALL or INVOKE, which it gets as one more parameter: see
        // `cobaltite_ir::Program::returning_storage`. Nothing is given back then.
        let shared = match returning {
            Some(Returning::Item(to)) if callee.returning_storage.is_some() => Some((callee.parameters.len(), to)),
            _ => None,
        };
        let room = shared.map_or(1, |(n, _)| n + 1);
        // By the numbers of the parameters, as the interpreter's `arguments_for`: a method has them in their order.
        let taken = match &given {
            CallArguments::Arguments(arguments) => match cobaltite_ir::taken(&programs[program], callee, entry, arguments) {
                Ok(taken) => taken,
                Err(text) => return self.fail(&text),
            },
            _ => None,
        };
        let passed = match (&given, &taken) {
            (CallArguments::Arguments(all), _) => *all,
            _ => &[][..],
        };
        let given = match &taken {
            Some(t) => CallArguments::Arguments(&t.arguments),
            None => given,
        };
        let values = taken.as_ref().map_or(callee.by_value.as_slice(), |t| t.by_value.as_slice());
        let (arguments, addressed, count, ptrs, lens) = match given {
            CallArguments::Arguments(arguments) => {
                let arguments = self.cics_called(id, entry.is_some(), arguments);
                let count = arguments.len();
                let (ptrs, lens) = (self.alloca(&format!("[{} x ptr]", count.max(room))), self.alloca(&format!("[{} x i64]", count.max(room))));
                self.leaves_out(&ptrs, count..room - 1);
                (arguments, None, count.to_string(), ptrs, lens)
            }
            // A method, which is not a program for CICS.
            CallArguments::Addressed(arguments, addressed) => {
                let count = arguments.len();
                let (ptrs, lens) = (self.alloca(&format!("[{} x ptr]", count.max(room))), self.alloca(&format!("[{} x i64]", count.max(room))));
                self.leaves_out(&ptrs, count..room - 1);
                (arguments, Some(addressed), count.to_string(), ptrs, lens)
            }
            CallArguments::Left | CallArguments::Sort | CallArguments::Iterate | CallArguments::Ask => {
                let n = cobaltite_native::objects::LEFT_ARGUMENTS.max(room);
                let (ptrs, lens) = (self.alloca(&format!("[{n} x ptr]")), self.alloca(&format!("[{n} x i64]")));
                self.leaves_out(&ptrs, 0..room - 1);
                let count = self.call("i64", "cbl_left_arguments", &format!("ptr %ctx, ptr {ptrs}, ptr {lens}"));
                (&[][..], None, count, ptrs, lens)
            }
        };
        // [MF] With the call convention 1024 the item of RETURNING of the CALL is the first argument, and nothing is given
        // back (`cobaltite_ir::ReturningFirst`).
        let is_first = callee.returning_is_first && callee.has_giving && matches!(returning, Some(Returning::Nothing));
        // The item, where it is, and how many bytes it has now: with OCCURS DEPENDING ON not all.
        let mut settled: Option<(&Place, String, String)> = None;
        let mut places = Vec::new();
        let mut own_lengths: Vec<(usize, String)> = Vec::new();
        for (i, a) in arguments.iter().enumerate() {
            let omitted_value = cobaltite_ir::omitted_value(values, i, a);
            let given = omitted_value.as_ref().unwrap_or(a);
            let (ptr, mut len, own) = match (&given.passing, addressed.filter(|_| omitted_value.is_none())) {
                (Passing::Omitted, _) => ("null".to_string(), "0".to_string(), "0".to_string()),
                (_, Some(addressed)) => {
                    let (p, l) = addressed[i].clone();
                    (p, l, "0".to_string())
                }
                (_, None) => self.argument(given),
            };
            match cobaltite_ir::passed(by_value, callee, values, i, given, !matches!(given.passing, Passing::Omitted)) {
                Ok(cobaltite_ir::Passed::AsIs) => {}
                Ok(cobaltite_ir::Passed::Value { size, reverses }) => {
                    if reverses {
                        self.line(format!("call void @cbl_reverse(ptr {ptr}, i64 {size})"));
                    }
                    len = size.to_string();
                }
                Err(text) => return self.fail(&text),
            }
            if let Some(entry) = callee.any_length_parameter(i) {
                let own = if matches!(given.passing, Passing::Omitted) {
                    "0".to_string()
                } else {
                    match &given.length {
                        cobaltite_ir::ArgumentLength::OfPlace => own,
                        cobaltite_ir::ArgumentLength::Of(place) => {
                            let at = self.place(place);
                            at.len
                        }
                        cobaltite_ir::ArgumentLength::NotTold(_) => "0".to_string(),
                    }
                };
                own_lengths.push((entry.count, own));
            }
            let (ps, ls) = (self.value(), self.value());
            self.line(format!("{ps} = getelementptr ptr, ptr {ptrs}, i64 {i}"));
            self.line(format!("store ptr {ptr}, ptr {ps}"));
            self.line(format!("{ls} = getelementptr i64, ptr {lens}, i64 {i}"));
            self.line(format!("store i64 {len}, ptr {ls}"));
            if is_first && i == 0 {
                settled = Some((&a.place, ptr.clone(), a.place.size.to_string()));
            }
            places.push((ptr, len));
        }
        for ask in taken.iter().flat_map(|t| &t.asks) {
            if !self.asks_for_storages(ask, passed, &callee.name, is_literal, matches!(callee.unit, Unit::Function)) {
                return;
            }
        }
        // What it reads of the EIB which it may get as an argument has to be known.
        if addressed.is_none() && callee.eib_parameters.iter().any(|f| !matches!(f, Some(b) if b.is_empty())) {
            self.line(format!("call void @cbl_eib_arguments(ptr %ctx, i32 {id}, ptr {ptrs}, i64 {count})"));
        }
        // Not of a method, whose arguments were looked at before with their whole records.
        if addressed.is_none() {
            self.check_behind(id, arguments, &places);
        }
        // After the arguments, as the interpreter's `enter_program_at`.
        match callee.unit {
            Unit::Function => self.line(format!("call void @cbl_activates(ptr %ctx, i32 {id}, i32 {program})")),
            _ => self.line(format!("call void @cbl_called_again(ptr %ctx, i32 {id})")),
        }
        let (count, returning) = match shared {
            Some((n, to)) => {
                // "For an operand that is described as a variable-occurrence data item, the maximum length is used"
                // (HRLHLHPDF620S007).
                let size = known.unwrap_or_else(|| cobaltite_ir::returned_size(to)).to_string();
                // [MF] A part of the item of the header can go beyond it, to the end of the storage there, as in the interpreter's
                // `place_returning`.
                let (ptr, len) = match (returning_at, held.take()) {
                    (Some((ptr, _, all)), _) => (ptr, all.unwrap_or(size)),
                    (None, held) => {
                        let address = self.place_held(&Place { cut: None, ..to.clone() }, held.unwrap_or_default());
                        let all = self.storage_from(to, &address);
                        (address.ptr, all.unwrap_or(size))
                    }
                };
                // What the program gives back is known, as it checks it before. The marks of undefined bytes go behind the CALL, in `gets_value`.
                self.knows(&ptr, &to.size.to_string());
                let (ps, ls) = (self.value(), self.value());
                self.line(format!("{ps} = getelementptr ptr, ptr {ptrs}, i64 {n}"));
                self.line(format!("store ptr {ptr}, ptr {ps}"));
                self.line(format!("{ls} = getelementptr i64, ptr {lens}, i64 {n}"));
                self.line(format!("store i64 {len}, ptr {ls}"));
                settled = Some((to, ptr, to.size.to_string()));
                let count = if callee.entry_parameters.is_empty() { n + 1 } else { arguments.len().max(n + 1) };
                (count.to_string(), Some(&Returning::Nothing))
            }
            None => {
                if held.is_none() {
                    held = Some(self.held_subscripts(returning));
                }
                (count, returning)
            }
        };
        self.enter_program(id);
        let little = callee.rules.is_little_endian;
        for (count, own) in own_lengths {
            self.line(format!("call void @cbl_any_length(ptr %ctx, i32 {id}, ptr @m{id}, i64 {count}, i1 {little}, i64 {own})"));
        }
        self.line(format!("call void @cbl_caller(ptr %ctx, i32 {program})"));
        // [MF] Only a program which keeps links asks which arguments are copies.
        if callee.keeps_links().is_some() && arguments.iter().any(|a| a.is_copy) {
            let n = arguments.len().max(1);
            let mask = self.alloca(&format!("[{n} x i8]"));
            for (i, a) in arguments.iter().enumerate() {
                let at = self.value();
                self.line(format!("{at} = getelementptr i8, ptr {mask}, i64 {i}"));
                self.line(format!("store i8 {}, ptr {at}", if a.is_copy { 1 } else { 0 }));
            }
            self.line(format!("call void @cbl_call_copies(ptr %ctx, ptr {mask}, i64 {})", arguments.len()));
        }
        let declarative = entry.map_or(-1, entries::entering_value);
        self.line(format!("call void @p{id}(ptr %ctx, ptr {ptrs}, ptr {lens}, i64 {count}, i1 false, i32 {declarative})"));
        self.line("call void @cbl_caller_back(ptr %ctx)");
        if matches!(callee.unit, Unit::Method(_)) {
            self.line("call void @cbl_method_back(ptr %ctx)");
        }
        // What it gives back is not taken then.
        let copied = if taken.is_some() { passed } else { arguments };
        let copies: Vec<Place> = copied.iter().filter(|a| a.is_copy && self.pointers).map(|a| a.place.clone()).collect();
        self.leaves_if_unwinding(Some((id, &copies)));
        // As the interpreter's `leave`: what it gives back is taken before the storage of the call
        // is gone, and then put where it goes.
        let given = callee.returning.as_ref().unwrap_or(&callee.return_code);
        // For Micro Focus a program without RETURNING gives the bytes of its system area, which
        // is its RETURN-CODE, as they are (HRLHLHPDF804), as in the interpreter.
        let is_area = callee.rules.by_value == cobaltite_ir::ByValue::SystemArea && callee.returning.is_none();
        if (matches!(returning, Some(Returning::Item(_))) || is_sort || is_iterate) && (!is_area || is_iterate) {
            // [MF] Of what the class library calls: in its own data.
            let own = match given.area {
                Area::Parameter(_) => callee.returning_storage,
                _ => None,
            };
            let base = match (given.area, self.fixed(id, given)) {
                _ if own.is_some() => Some(self.call("ptr", "cbl_local", &format!("ptr %ctx, i32 {id}, ptr @m{id}"))),
                // The item after RETURNING, of level 01 or 77.
                (Area::Own, _) if callee.is_local(given.address) && is_plain(given) => {
                    Some(self.call("ptr", "cbl_local", &format!("ptr %ctx, i32 {id}, ptr @m{id}")))
                }
                (_, Some((of, _))) => Some(format!("@m{of}")),
                _ => None,
            };
            match base {
                Some(base) => {
                    let source = self.value();
                    self.line(format!("{source} = getelementptr i8, ptr {base}, i64 {}", own.unwrap_or(given.address)));
                    if let (true, Some(answer_to)) = (is_iterate, answer_to) {
                        self.line(format!("call void @{answer_to}(ptr %ctx, ptr {source}, i64 {})", given.size));
                    }
                    let (kind, name) = (self.t.kind(&given.kind), self.text(&given.name));
                    self.line(format!("call void @cbl_move_from(ptr %ctx, i32 {}, i32 {kind}, ptr {source}, i64 {}, i32 {name})", cobaltite_native::ITEM, given.size));
                    // As a number, which the runtime takes as the interpreter's `integer` does.
                    if is_sort {
                        let answer = self.alloca("i64");
                        let number = Kind::Number(cobaltite_runtime::Number { repr: cobaltite_runtime::Repr::WholeBinary, digits: 18, scale: 0, signed: true, signs: cobaltite_runtime::Signs::Ascii });
                        let kind = self.t.kind(&number);
                        let unnamed = self.text("");
                        self.line(format!("call void @cbl_move_to(ptr %ctx, i32 {kind}, ptr {answer}, i64 8, i32 {unnamed})"));
                        self.line(format!("call void @cbl_sort_answer(ptr %ctx, ptr {answer})"));
                    }
                }
                None => self.refuse("what a program gives back which is not at a fixed place"),
            }
        }
        self.line(format!("call void @cbl_came_back(ptr %ctx, i32 {id})"));
        if !self.programs[id].unset.is_empty() {
            self.line(format!("call void @again{id}()"));
        }
        // The copies BY CONTENT and BY VALUE are not there for pointers any more.
        let pointers = self.pointers;
        for a in copied.iter().filter(|a| a.is_copy && pointers) {
            let at = self.place(&a.place);
            self.line(format!("call void @cbl_forget_copy(ptr %ctx, ptr {}, i64 {})", at.ptr, at.len));
        }
        if let (Some(Returning::Item(to)), true) = (returning, is_area) {
            if !self.check_given_type(id, to) {
                return;
            }
        }
        match returning {
            // The bytes of the system area, which has the size of `to`, as check_returning wants.
            // RETURN-CODE is COMP, and gets it as without GIVING, by a MOVE.
            Some(Returning::Item(to)) if is_area && cobaltite_ir::is_register_code(to) => {
                let Some(area) = area_of(callee) else { return };
                if callee.follows_statuses {
                    let name = self.text("RETURN-CODE");
                    self.line(format!("call void @cbl_used(ptr %ctx, ptr @sa{id}, i64 {}, i32 {name}, i32 {id})", area.size));
                }
                let a = self.place(to);
                let (kind, name) = (self.t.kind(&area.kind), self.text(&area.name));
                self.line(format!("call void @cbl_move_from(ptr %ctx, i32 {}, i32 {kind}, ptr @sa{id}, i64 {}, i32 {name})", cobaltite_native::ITEM, area.size));
                let kind = self.t.kind(&to.kind);
                let to_name = self.text(&to.name);
                self.line(format!("call void @cbl_move_to(ptr %ctx, i32 {kind}, ptr {}, i64 {}, i32 {to_name})", a.ptr, a.len));
                settled = Some((to, a.ptr, a.len));
            }
            Some(Returning::Item(to)) if is_area => {
                if callee.follows_statuses {
                    let name = self.text("RETURN-CODE");
                    self.line(format!("call void @cbl_used(ptr %ctx, ptr @sa{id}, i64 {}, i32 {name}, i32 {id})", known.unwrap_or_else(|| cobaltite_ir::returned_size(to))));
                }
                let a = self.place_held(to, held.unwrap_or_default());
                self.line(format!("call void @llvm.memmove.p0.p0.i64(ptr {}, ptr @sa{id}, i64 {}, i1 false)", a.ptr, known.unwrap_or_else(|| cobaltite_ir::returned_size(to))));
                // The marks of undefined bytes go in `gets_value` below.
                self.knows(&a.ptr, &a.len);
                settled = Some((to, a.ptr, a.len));
            }
            Some(Returning::Item(to)) => {
                let a = self.place_held(to, held.unwrap_or_default());
                let kind = self.t.kind(&to.kind);
                let to_name = self.text(&to.name);
                self.line(format!("call void @cbl_move_to(ptr %ctx, i32 {kind}, ptr {}, i64 {}, i32 {to_name})", a.ptr, a.len));
                self.knows(&a.ptr, &a.len);
                settled = Some((to, a.ptr, a.len));
            }
            Some(Returning::Nothing) => {}
            // RETURN-CODE gets the system area as a MOVE of COMP-5 of its size (HRLHLHPDF804).
            None if is_area => match (area_of(callee), self.fixed(program, &programs[program].return_code)) {
                (Some(area), Some((to_of, to))) => {
                    let at = self.value();
                    self.line(format!("{at} = getelementptr i8, ptr @m{to_of}, i64 {to}"));
                    self.moves_area_from(id, program, &area);
                    let return_code = &programs[program].return_code;
                    let kind = self.t.kind(&return_code.kind);
                    let to_name = self.text(&return_code.name);
                    self.line(format!("call void @cbl_move_to(ptr %ctx, i32 {kind}, ptr {at}, i64 {}, i32 {to_name})", return_code.size));
                    self.passes_status(&format!("@sa{id}"), area.size, &at, return_code.size);
                    self.gives_code();
                }
                // Refused with @sa.
                (None, _) => {}
                (_, None) => self.refuse("a RETURN-CODE which is not at a fixed place"),
            },
            // Its RETURN-CODE is that of the program which called it: the same bytes, or by a MOVE where the two are described otherwise, as in
            // two dialects.
            None => match (self.return_code_at(id), self.fixed(program, &programs[program].return_code)) {
                (Some(source), Some((to_of, to))) => {
                    let at = self.value();
                    self.line(format!("{at} = getelementptr i8, ptr @m{to_of}, i64 {to}"));
                    let (from, to) = (&callee.return_code, &programs[program].return_code);
                    if cobaltite_ir::is_same_number(from, to) {
                        self.line(format!("call void @llvm.memmove.p0.p0.i64(ptr {at}, ptr {source}, i64 {}, i1 false)", from.size));
                        self.knows(&at, &from.size.to_string());
                        if callee.returning.is_none() {
                            self.passes_status(&source, from.size, &at, from.size);
                        }
                    } else {
                        let (kind, name) = (self.t.kind(&from.kind), self.text(&from.name));
                        self.line(format!("call void @cbl_move_from(ptr %ctx, i32 {}, i32 {kind}, ptr {source}, i64 {}, i32 {name})", cobaltite_native::ITEM, from.size));
                        let (kind, name) = (self.t.kind(&to.kind), self.text(&to.name));
                        self.line(format!("call void @cbl_move_to(ptr %ctx, i32 {kind}, ptr {at}, i64 {}, i32 {name})", to.size));
                    }
                    self.gives_code();
                }
                _ => self.refuse("a RETURN-CODE which is not at a fixed place"),
            },
        }
        self.line(format!("call void @cbl_leave(ptr %ctx, i32 {id})"));
        if matches!(callee.unit, Unit::Function) {
            self.code_of_function(id);
        }
        if let Some((to, ptr, len)) = settled {
            self.returned_to(to, &ptr);
            // [MF] The result of a function of the user keeps the marks of what the function gave no value.
            let is_function = matches!(callee.unit, Unit::Function);
            if !is_function && self.program_tracks() && cobaltite_ir::undefined::is_watched(&programs[program], to) {
                self.line(format!("call void @cbl_defines(ptr %ctx, ptr {ptr}, i64 {len})"));
            }
        }
        self.line(format!("br label %{then}"));
    }

    /// Those of the arguments in `ptrs` which the call does not have, as those which were OMITTED.
    fn leaves_out(&mut self, ptrs: &str, those: std::ops::Range<usize>) {
        for i in those {
            let at = self.value();
            self.line(format!("{at} = getelementptr ptr, ptr {ptrs}, i64 {i}"));
            self.line(format!("store ptr null, ptr {at}"));
        }
    }

    /// [MF] RETURN-CODE after a CALL without GIVING of program `id` gets what a MOVE of what that program gave back makes of it, by the
    /// description of the item after GIVING of its GOBACK or EXIT PROGRAM, which `@sak` tells, as the interpreter's `leave` does
    /// (HRLHLHPDF804, and "according to the rules of the MOVE statement" of HRLHLHPDF907). `area` is its RETURN-CODE in the system area, which is COMP-5.
    /// A shorter alphanumeric item ends the program `program`, which called, there: the point UCA050.
    fn moves_area_from(&mut self, id: usize, program: usize, area: &Place) {
        let programs = self.programs;
        let callee = &programs[id];
        let from = |e: &mut Self, given: &Place| {
            let (kind, name) = (e.t.kind(&given.kind), e.text(&given.name));
            e.line(format!("call void @cbl_move_from(ptr %ctx, i32 {}, i32 {kind}, ptr @sa{id}, i64 {}, i32 {name})", cobaltite_native::ITEM, area.size));
        };
        let own = self.t.kind(&area.kind);
        let mut cases: Vec<(usize, &Place, String)> = Vec::new();
        for (b, block) in callee.blocks.iter().enumerate() {
            if let End::Leave { given: Some(given), .. } = &block.end {
                if self.t.kind(&given.kind) != own {
                    cases.push((b + 1, given, self.label()));
                }
            }
        }
        if cases.is_empty() {
            return from(self, area);
        }
        let (kind, other, on) = (self.value(), self.label(), self.label());
        self.line(format!("{kind} = load i32, ptr @sak{id}"));
        let arms: String = cases.iter().map(|(n, _, l)| format!(" i32 {n}, label %{l}")).collect();
        self.line(format!("switch i32 {kind}, label %{other} [{arms} ]"));
        for (_, given, label) in &cases {
            self.start(label);
            if let Some(text) = cobaltite_ir::refused_return_code(callee, given, &programs[program].unspecified) {
                self.fail(&text);
                continue;
            }
            from(self, given);
            self.line(format!("br label %{on}"));
        }
        self.start(&other);
        from(self, area);
        self.line(format!("br label %{on}"));
        self.start(&on);
    }

    /// As the interpreter's `leave`: the item `to` after GIVING of a CALL of program `id` needs
    /// the type and usage of what that program gave back, which `@sak` tells. False if it can
    /// never have them: then the code after this is not reached.
    fn check_given_type(&mut self, id: usize, to: &Place) -> bool {
        let programs = self.programs;
        let callee = &programs[id];
        let wrong = |area: &Place| cobaltite_ir::refused_given(callee, area, to);
        // Without GIVING the area has the RETURN-CODE as COMP-5. Its size is not known if that
        // of addresses is not, which is refused with @sa.
        let Some(code) = area_of(callee) else { return true };
        if !gives(callee) {
            return match wrong(&code) {
                Some(text) => {
                    self.fail(&text);
                    false
                }
                None => true,
            };
        }
        let leaves = callee.blocks.iter().enumerate().filter_map(|(b, block)| match &block.end {
            End::Leave { given: Some(area), .. } => Some((b + 1, area)),
            _ => None,
        });
        let cases: Vec<(usize, String)> = [(0, &code)].into_iter().chain(leaves).filter_map(|(n, area)| Some((n, wrong(area)?))).collect();
        if cases.is_empty() {
            return true;
        }
        let kind = self.value();
        self.line(format!("{kind} = load i32, ptr @sak{id}"));
        let on = self.label();
        let labels: Vec<String> = cases.iter().map(|_| self.label()).collect();
        let arms: String = cases.iter().zip(&labels).map(|((n, _), l)| format!(" i32 {n}, label %{l}")).collect();
        self.line(format!("switch i32 {kind}, label %{on} [{arms} ]"));
        for ((_, text), label) in cases.iter().zip(&labels) {
            self.start(label);
            self.fail(text);
        }
        self.start(&on);
        true
    }

    /// [MF] A RETURN-CODE went from `from` to `to`, with what a routine for byte-stream files did not tell of it (UCA051, UCA053).
    fn passes_status(&mut self, from: &str, from_len: usize, to: &str, to_len: usize) {
        if self.programs[self.program].follows_statuses {
            self.line(format!("call void @cbl_passes(ptr %ctx, ptr {from}, i64 {from_len}, ptr {to}, i64 {to_len})"));
        }
    }

    /// [MF] A program which came back gave RETURN-CODE of this unit a code: a function of the user has it from what it called.
    fn gives_code(&mut self) {
        let program = self.program;
        if matches!(self.programs[program].unit, Unit::Function) {
            self.line(format!("call void @cbl_code_given(ptr %ctx, i32 {program})"));
        }
    }

    /// [MF] The function of the user `id` came back: whether its RETURN-CODE and that of this unit are the same is asked if something it called
    /// gave it one, see `Marks::code_of_function`.
    fn code_of_function(&mut self, id: usize) {
        let programs = self.programs;
        let program = self.program;
        // Where no RETURN-CODE is followed no function has a CALL.
        if !programs[program].follows_statuses {
            return;
        }
        let (Some(code), Some(own)) = (self.return_code_at(id), self.return_code_at(program)) else {
            return self.refuse("a RETURN-CODE which is not at a fixed place");
        };
        let (of, to) = (&programs[id].return_code, &programs[program].return_code);
        let (code_kind, own_kind) = (self.t.kind(&of.kind), self.t.kind(&to.kind));
        self.line(format!("call void @cbl_code_of_function(ptr %ctx, i32 {id}, ptr {code}, i64 {}, i32 {code_kind}, i32 {program}, ptr {own}, i64 {}, i32 {own_kind})", of.size, to.size));
    }

    /// Where the RETURN-CODE of a program is, which it gives back if it has no system area.
    /// `None` if that is not at a fixed place.
    fn return_code_at(&mut self, id: usize) -> Option<String> {
        let programs = self.programs;
        let (of, from) = self.fixed(id, &programs[id].return_code)?;
        let source = self.value();
        self.line(format!("{source} = getelementptr i8, ptr @m{of}, i64 {from}"));
        Some(source)
    }

    /// What a program which is called gets for an argument BY REFERENCE: the address of the
    /// item, and how many bytes it can use from there, up to the end of its record.
    fn argument(&mut self, a: &cobaltite_ir::Argument) -> (String, String, String) {
        // A program for CICS can pass on a COMMAREA which is not there, as the interpreter's
        // `is_missing`; for GnuCOBOL what has no address is the same as nothing.
        let is_for_cics = self.programs[self.program].cics.is_some() && a.place.part.is_none();
        // [MF] [GC] A formal parameter passed on while it is omitted, see `passed_on`; [GC] the point UCA001, refused
        // where the CALL passes it, as in the interpreter (`passes_on`).
        let passed_on = self.passed_on(a).filter(|_| !is_for_cics);
        let mut refused = None;
        if passed_on.is_some() && self.programs[self.program].gnucobol_omitted {
            use cobaltite_rules::unspecified::{registry, Decision};
            let place = format!(
                "{} is a formal parameter which is omitted, passed on BY REFERENCE in a CALL, which no document of GnuCOBOL tells; \
                 cobc 3.2 passes it on as omitted (measured 2026-12-25)",
                a.place.name
            );
            match registry().decide("UCA001", &self.programs[self.program].unspecified) {
                Decision::Refuse(r) => refused = Some(r.with(&place)),
                Decision::Accept { .. } => {
                    self.refuse(format!(
                        "{place}: UCA001 is accepted, which compiled programs do not follow yet, as they cannot give its warning"
                    ));
                }
            }
        }
        if let Some(n) = passed_on {
            return self.passed_on_argument(a, n, refused);
        }
        // [GC] The address of an item later in the record is not null for cobc.
        let is_first = self.rules().has_gnucobol_pointers() && a.place.address == 0;
        let present = match a.place.area {
            Area::Parameter(n) if is_for_cics || is_first => Some(self.parameter_if_present(n).2),
            Area::Based(n) if is_for_cics || is_first => Some(self.has_address(self.program, n)),
            Area::OuterBased(up, n) if is_for_cics || is_first => Some(self.has_address(self.outer(up), n)),
            _ => None,
        };
        let Some(present) = present else { return self.argument_range(a) };
        let (have, none, join) = (self.label(), self.label(), self.label());
        self.line(format!("br i1 {present}, label %{have}, label %{none}"));
        if let Some(text) = refused {
            self.start(&none);
            self.fail(&text);
            self.start(&have);
            return self.argument_range(a);
        }
        self.start(&have);
        let (ptr, len, own) = self.argument_range(a);
        let from = self.label();
        self.line(format!("br label %{from}"));
        self.start(&from);
        self.line(format!("br label %{join}"));
        self.start(&none);
        self.line(format!("br label %{join}"));
        self.start(&join);
        let (p, l, o) = (self.value(), self.value(), self.value());
        self.line(format!("{p} = phi ptr [ {ptr}, %{from} ], [ null, %{none} ]"));
        self.line(format!("{l} = phi i64 [ {len}, %{from} ], [ 0, %{none} ]"));
        self.line(format!("{o} = phi i64 [ {own}, %{from} ], [ 0, %{none} ]"));
        (p, l, o)
    }

    /// The argument which passes on the formal parameter `n` of this program, or is the copy of it, as `passes_omitted` of
    /// the interpreter: as it is while it has storage, its address now if ADDRESS OF it is used, which SET ADDRESS can
    /// change; omitted, as null, while it was omitted and has no address; [GC] with `refused`, UCA001 ends the run there
    /// instead. A null address which SET ADDRESS gave a parameter which was there: [GC] null; [MF] as it is, which ends the
    /// run as the record has no address. [MF] One which was omitted and which SET ADDRESS gave an address: refused there,
    /// as HRLHLHPDF60L tells only of its condition.
    fn passed_on_argument(&mut self, a: &cobaltite_ir::Argument, n: usize, refused: Option<String>) -> (String, String, String) {
        let program = self.program;
        let is_gnucobol = self.programs[program].gnucobol_omitted;
        let based = self.programs[program].based.iter().position(|b| b.parameter == Some(n));
        let present = self.parameter_if_present(n).2;
        let has = based.map(|b| self.has_address(program, b));
        let mut ends: Vec<(String, String, String, String)> = Vec::new();
        let join = self.label();
        let (have, none) = (self.label(), self.label());
        self.line(format!("br i1 {}, label %{have}, label %{none}", has.as_deref().unwrap_or(present.as_str())));
        self.start(&have);
        if has.is_some() && !is_gnucobol {
            let (ok, bad) = (self.label(), self.label());
            self.line(format!("br i1 {present}, label %{ok}, label %{bad}"));
            self.start(&bad);
            let name = self.programs[program].parameter_name(n).to_string();
            self.fail(&format!(
                "not supported: {name}, a formal parameter which was omitted and then given an address by SET ADDRESS, passed on in a CALL, \
                 as HRLHLHPDF60L (general rule 1c) tells only of its omitted-argument condition, not of what the program which is called \
                 then gets"
            ));
            self.start(&ok);
        }
        let (ptr, len, own) = self.argument_range(a);
        let from = self.label();
        self.line(format!("br label %{from}"));
        self.start(&from);
        self.line(format!("br label %{join}"));
        ends.push((ptr, len, own, from));
        self.start(&none);
        if has.is_some() {
            // It has no address now: it was there, and SET ADDRESS made it null, or it was omitted.
            let (was, omitted) = (self.label(), self.label());
            self.line(format!("br i1 {present}, label %{was}, label %{omitted}"));
            self.start(&was);
            if is_gnucobol {
                self.line(format!("br label %{join}"));
                ends.push(("null".into(), "0".into(), "0".into(), was));
            } else {
                let (ptr, len, own) = self.argument_range(a);
                let from = self.label();
                self.line(format!("br label %{from}"));
                self.start(&from);
                self.line(format!("br label %{join}"));
                ends.push((ptr, len, own, from));
            }
            self.start(&omitted);
        }
        let last = self.label();
        self.line(format!("br label %{last}"));
        self.start(&last);
        match refused {
            Some(text) => self.fail(&text),
            None => {
                self.line(format!("br label %{join}"));
                ends.push(("null".into(), "0".into(), "0".into(), last));
            }
        }
        self.start(&join);
        let (p, l, o) = (self.value(), self.value(), self.value());
        let ptrs: Vec<String> = ends.iter().map(|(p, _, _, b)| format!("[ {p}, %{b} ]")).collect();
        let lens: Vec<String> = ends.iter().map(|(_, l, _, b)| format!("[ {l}, %{b} ]")).collect();
        let owns: Vec<String> = ends.iter().map(|(_, _, o, b)| format!("[ {o}, %{b} ]")).collect();
        self.line(format!("{p} = phi ptr {}", ptrs.join(", ")));
        self.line(format!("{l} = phi i64 {}", lens.join(", ")));
        self.line(format!("{o} = phi i64 {}", owns.join(", ")));
        (p, l, o)
    }

    /// How many bytes there are from the item `to` after RETURNING on, which is at `address`, to the end of its record, or of the storage
    /// at an address. `None` if the item alone counts.
    fn storage_from(&mut self, to: &Place, address: &Address) -> Option<String> {
        let caller = if let Area::Outer(up) = to.area { self.outer(up) } else { self.program };
        let end = cobaltite_ir::end_of_returned(&self.programs[caller], to).map(|n| n.to_string()).or_else(|| address.known.clone())?;
        let v = self.value();
        self.line(format!("{v} = sub i64 {end}, {}", address.offset));
        Some(v)
    }

    fn argument_range(&mut self, a: &cobaltite_ir::Argument) -> (String, String, String) {
        let address = self.place(&a.place);
        let own = address.len.clone();
        let len = match (a.end, &address.known) {
            (Some(end), _) => {
                let v = self.value();
                self.line(format!("{v} = sub i64 {end}, {}", address.offset));
                v
            }
            (None, Some(all)) => {
                let v = self.value();
                self.line(format!("{v} = sub i64 {all}, {}", address.offset));
                v
            }
            (None, None) => address.len.clone(),
        };
        (address.ptr, len, own)
    }

    // -- the whole module -------------------------------------------------------

    pub fn finish(&mut self) -> String {
        self.t.meta.version = VERSION;
        self.t.meta.follows_not_known = self.follows_not_known;
        self.t.meta.pointer_size = cobaltite_ir::pointer_size(self.programs.iter()) as u32;
        let programs = self.programs;
        // The first program which ends with GIVING gives the system area to the system
        // (HRLHLHPDF908), as COMP-5 of its size, as RETURN-CODE would get it.
        let (area, rc) = match area_of(&programs[0]).filter(|_| gives(&programs[0])) {
            Some(given) => ("@sa0", Place { address: 0, ..given }),
            None => ("@m0", programs[0].return_code.clone()),
        };
        let kind = self.t.kind(&rc.kind);
        // [MF] With CHAIN the run ends with the RETURN-CODE or system area of the last main program.
        let stop_areas: Vec<(String, u64, u32, u64)> = if self.has_chain {
            (0..programs.len())
                .map(|id| {
                    let (global, area) = match area_of(&programs[id]).filter(|_| gives(&programs[id])) {
                        Some(given) => (format!("@sa{id}"), Place { address: 0, ..given }),
                        None => (format!("@m{id}"), programs[id].return_code.clone()),
                    };
                    let kind = self.t.kind(&area.kind);
                    (global, area.address as u64, kind, area.size as u64)
                })
                .collect()
        } else {
            Vec::new()
        };
        let meta = postcard::to_allocvec(&self.t.meta).expect("can be written");
        let mut out = String::new();
        let _ = writeln!(out, "; Compiled by cobaltite from COBOL. The runtime is cobaltite-native.\n");
        out.push_str(DECLARATIONS);
        out.push_str(undefined::DECLARATIONS);
        out.push_str(sql::DECLARATIONS);
        out.push_str(cics::DECLARATIONS);
        out.push_str(dli::DECLARATIONS);
        out.push_str(screens::DECLARATIONS);
        out.push_str(markup::DECLARATIONS);
        out.push_str(mq::DECLARATIONS);
        out.push_str(opentp1::DECLARATIONS);
        out.push_str(library::DECLARATIONS);
        out.push_str(inline::DECLARATIONS);
        out.push('\n');
        let _ = writeln!(out, "@meta = private unnamed_addr constant [{} x i8] {}", meta.len(), llvm_bytes(&meta));
        if self.checks_returned {
            out.push_str("@returned_at = internal global ptr null\n");
        }
        out.push_str(&self.globals);
        let memories: Vec<String> = (0..programs.len()).map(|i| format!("ptr @m{i}")).collect();
        let _ = writeln!(out, "@memories = private unnamed_addr constant [{} x ptr] [{}]", programs.len(), memories.join(", "));
        let externals = match self.external_count {
            0 => "null".to_string(),
            n => {
                let all: Vec<String> = (0..n).map(|g| format!("ptr @x{g}")).collect();
                let _ = writeln!(out, "@externals = private unnamed_addr constant [{n} x ptr] [{}]", all.join(", "));
                "@externals".to_string()
            }
        };
        // With LINK or XCTL the runtime keeps where ALTER made the GO TOs of each program go, and
        // the program at link level 0 can be another one.
        let (mut alters, mut levels) = (String::new(), String::new());
        // The table of `cbl_alters` is needed where a program has ALTER and is recursive, or a method, for the calls which
        // come before it came back, and not only with links of CICS (T1351).
        let any_altered = programs.iter().enumerate().any(|(i, p)| p.is_recursive && !self.alters[i].is_empty());
        if self.levels || any_altered {
            let tables: Vec<String> = (0..programs.len())
                .map(|i| {
                    if self.alters[i].is_empty() {
                        return "ptr null".to_string();
                    }
                    let all: Vec<String> = self.alters[i].iter().map(|p| format!("ptr @alt{i}.{p}")).collect();
                    let _ = writeln!(out, "@alts{i} = private unnamed_addr constant [{} x ptr] [{}]", all.len(), all.join(", "));
                    format!("ptr @alts{i}")
                })
                .collect();
            let _ = writeln!(out, "@alters = private unnamed_addr constant [{} x ptr] [{}]", programs.len(), tables.join(", "));
            alters = "  call void @cbl_alters(ptr %ctx, ptr @alters)\n".to_string();
            if self.levels {
                levels = self.main_levels();
            }
        }
        out.push('\n');
        out.push_str(&self.functions);
        let unit_levels = if self.levels { self.main_levels() } else { String::new() };
        for id in (0..self.programs.len()).filter(|&i| !self.programs[i].unset.is_empty()).collect::<Vec<_>>() {
            let flags = self.flags_of(id);
            out.push_str(&flags);
        }
        out.push_str(&self.unit_enter(unit_levels));
        if self.has_chain {
            let main = self.chain_main(meta.len(), self.external_count, area, rc.address, rc.size, kind, &alters, &stop_areas);
            out.push_str(&main);
        } else {
            let _ = writeln!(
                out,
                "define i32 @main(i32 %argc, ptr %argv) {{\n  %ctx = call ptr @cbl_start(ptr @meta, i64 {})\n  call void @cbl_memories(ptr %ctx, ptr @memories, ptr {externals}, i64 {})\n{alters}{}  %rc = getelementptr i8, ptr {area}, i64 {}\n  call void @cbl_unit_test(ptr %ctx, ptr @unit_enter, i32 {kind}, ptr %rc, i64 {})\n  %n = call i64 @cbl_parameters(ptr %ctx)\n  %pa = call ptr @cbl_parameter_addresses(ptr %ctx)\n  %pl = call ptr @cbl_parameter_lengths(ptr %ctx)\n  call void @p0(ptr %ctx, ptr %pa, ptr %pl, i64 %n, i1 true, i32 -1)\n{levels}  call void @cbl_stop(ptr %ctx, i32 {kind}, ptr %rc, i64 {})\n  unreachable\n}}",
                meta.len(),
                self.external_count,
                self.initial_cds(0, true, "%cd"),
                rc.address,
                rc.size,
                rc.size
            );
        }
        out
    }

    /// [MF] `main` for a run with CHAIN: the first program runs, then the loop which starts each program that CHAIN makes
    /// the main program of a new run unit, and at the end the RETURN-CODE or system area of the last one.
    #[allow(clippy::too_many_arguments)]
    fn chain_main(&mut self, meta_len: usize, external_count: usize, area0: &str, rc_address: usize, rc_size: usize, kind0: u32, alters: &str, stop_areas: &[(String, u64, u32, u64)]) -> String {
        let programs = self.programs;
        self.body.clear();
        self.allocas.clear();
        self.next = 0;
        let initial_cds = self.initial_cds(0, true, "%cd");
        let ca = self.alloca("ptr");
        let cl = self.alloca("ptr");
        self.start("dispatch");
        let k = self.call("i32", "cbl_chain_main", "ptr %ctx");
        let cases: String = (0..programs.len()).map(|i| format!(" i32 {i}, label %m{i}")).collect();
        self.line(format!("switch i32 {k}, label %end [{cases} ]"));
        let saved_program = self.program;
        for id in 0..programs.len() {
            self.start(&format!("m{id}"));
            self.program = id;
            self.enter_program(id);
            let c = self.call("i64", "cbl_chain_arguments", &format!("ptr %ctx, ptr {ca}, ptr {cl}"));
            let a = self.value();
            self.line(format!("{a} = load ptr, ptr {ca}"));
            let l = self.value();
            self.line(format!("{l} = load ptr, ptr {cl}"));
            self.line(format!("call void @p{id}(ptr %ctx, ptr {a}, ptr {l}, i64 {c}, i1 true, i32 -1)"));
            self.line(format!("call void @cbl_came_back(ptr %ctx, i32 {id})"));
            if !self.programs[id].unset.is_empty() {
                self.line(format!("call void @again{id}()"));
            }
            self.line("br label %dispatch");
        }
        self.program = saved_program;
        self.start("end");
        let last = self.call("i32", "cbl_chain_last", "ptr %ctx");
        let stop_cases: String = (0..programs.len()).map(|i| format!(" i32 {i}, label %stop{i}")).collect();
        self.line(format!("switch i32 {last}, label %bad [{stop_cases} ]"));
        for (id, (global, address, kind, size)) in stop_areas.iter().enumerate() {
            self.start(&format!("stop{id}"));
            let ptr = if global.starts_with("@sa") {
                global.clone()
            } else if *address == 0 {
                global.clone()
            } else {
                let v = self.value();
                self.line(format!("{v} = getelementptr i8, ptr {global}, i64 {address}"));
                v
            };
            self.line(format!("call void @cbl_stop(ptr %ctx, i32 {kind}, ptr {ptr}, i64 {size})"));
            self.line("unreachable");
        }
        self.start("bad");
        self.line("unreachable");
        let body = std::mem::take(&mut self.body);
        let allocas = std::mem::take(&mut self.allocas);
        format!(
            "define i32 @main(i32 %argc, ptr %argv) {{\n{allocas}  %ctx = call ptr @cbl_start(ptr @meta, i64 {meta_len})\n  call void @cbl_memories(ptr %ctx, ptr @memories, ptr {externals}, i64 {external_count})\n{alters}{initial_cds}  %rc = getelementptr i8, ptr {area0}, i64 {rc_address}\n  call void @cbl_unit_test(ptr %ctx, ptr @unit_enter, i32 {kind0}, ptr %rc, i64 {rc_size})\n  %n = call i64 @cbl_parameters(ptr %ctx)\n  %pa = call ptr @cbl_parameter_addresses(ptr %ctx)\n  %pl = call ptr @cbl_parameter_lengths(ptr %ctx)\n  call void @p0(ptr %ctx, ptr %pa, ptr %pl, i64 %n, i1 true, i32 -1)\n  call void @cbl_came_back(ptr %ctx, i32 0)\n  br label %dispatch\n{body}}}\n",
            externals = if self.external_count == 0 { "null".to_string() } else { "@externals".to_string() },
        )
    }
}

/// [MF] A file which another program opens, through EXTERNAL or GLOBAL, is opened for the check of the file handler
/// configuration file when the run starts (`Shape::refused_by_handler` of cobaltite-runtime), as `cobaltite run` has it.
/// An EXTERNAL file counts as without IDXFORMAT if one of the programs which describe it does not have it: no page
/// tells which program's directive it is opened with (HRCDRHCDIR3N, HRLHLHPDF409).
fn opened(meta: &mut FileMeta, f: &cobaltite_ir::File) {
    meta.shape.is_opened |= f.is_opened;
    if let (Some(k), Some(theirs)) = (meta.shape.keyed.as_mut(), f.keyed.as_ref()) {
        k.is_opened |= theirs.is_opened;
        k.index_format_directive = k.index_format_directive.min(theirs.against_handler);
        k.key_check_of_handler = k.key_check_of_handler.max(theirs.key_check_of_handler);
    }
}

/// How a mode of OPEN is told to the runtime.
fn mode_number(mode: OpenMode) -> u8 {
    match mode {
        OpenMode::Input => cobaltite_native::INPUT as u8,
        OpenMode::Output => cobaltite_native::OUTPUT as u8,
        OpenMode::Both => cobaltite_native::BOTH as u8,
        OpenMode::Extend => cobaltite_native::EXTEND as u8,
    }
}

/// Whether a program has a system area of Micro Focus, `@sa`: it has no RETURNING in its header
/// (HRLHLHPDF804). Its RETURN-CODE goes there when it comes back without GIVING.
fn has_area(program: &Program) -> bool {
    program.rules.by_value == cobaltite_ir::ByValue::SystemArea && program.returning.is_none()
}

/// The system area of a program as COMP-5 of its size, as it is with the RETURN-CODE of the
/// program. `None` if its size is not known.
fn area_of(program: &Program) -> Option<Place> {
    let (size, number) = cobaltite_ir::system_area(program).ok()?;
    Some(Place { kind: std::rc::Rc::new(cobaltite_runtime::Kind::Number(number)), size, ..program.return_code.clone() })
}

/// Whether GIVING of GOBACK or EXIT PROGRAM can put something else than RETURN-CODE into the
/// system area of a program. Then it is kept in `@sa`, wherever the program leaves.
fn gives(program: &Program) -> bool {
    program.blocks.iter().any(|b| matches!(b.end, End::Leave { given: Some(_), .. }))
}

/// Whether a place of `program` is always at the same address, as the areas of files have to be
/// for now: not what each call has of its own.
fn is_fixed(program: &Program, p: &Place) -> bool {
    matches!(p.area, Area::Own | Area::Outer(_) | Area::External(_)) && is_plain(p) && !(p.area == Area::Own && program.is_local(p.address))
}

/// Whether the runtime can be given a place with each statement on a file: it is at a fixed
/// place, or in a parameter at the same offset each time.
fn is_reached(program: &Program, p: &Place) -> bool {
    is_fixed(program, p) || (matches!(p.area, Area::Parameter(_)) && is_plain(p))
}

/// Whether the item `which` of a file is found only when the runtime uses it, by the locator of
/// the file: as it is not reached, or, for the record area, not at a fixed place.
fn is_located(program: &Program, p: &Place, which: u32) -> bool {
    match which {
        cobaltite_native::RECORD => !is_fixed(program, p),
        _ => !is_reached(program, p),
    }
}

/// The fields of `Reach` for an item which can be used.
fn zero() -> [String; 4] {
    ["0".to_string(), "0".to_string(), "0".to_string(), "0".to_string()]
}

/// Whether the first byte of a pointer is the last one of its address.
fn is_little(pointer: &Place) -> bool {
    match &*pointer.kind {
        cobaltite_runtime::Kind::Pointer(p) => p.is_little,
        _ => unreachable!("it is a pointer"),
    }
}

/// Whether a place is at the same offset of its area each time.
fn is_plain(p: &Place) -> bool {
    p.subscripts.is_empty() && p.part.is_none() && p.cut.is_none() && p.slides.is_none()
}

/// The paragraphs of a program whose GO TO ALTER can change, in order.
fn altered_paragraphs(p: &Program) -> Vec<usize> {
    let mut all = BTreeSet::new();
    for b in &p.blocks {
        for (o, _) in &b.operations {
            if let Operation::Alter { paragraph, .. } = o {
                all.insert(*paragraph);
            }
        }
        if let End::Altered { paragraph, .. } = b.end {
            all.insert(paragraph);
        }
    }
    all.into_iter().collect()
}

/// Whether program `i` is `outer`, or in it.
fn is_within(programs: &[Program], i: usize, outer: usize) -> bool {
    std::iter::successors(Some(i), |&p| programs[p].parent).any(|p| p == outer)
}

/// What a program is of object-oriented COBOL, for the runtime.
fn unit_meta(p: &Program) -> UnitMeta {
    match &p.unit {
        Unit::Program => UnitMeta::Program,
        Unit::Function => UnitMeta::Function,
        Unit::Class { name, parent, word, extends, initializes, with_data, is_abstract, .. } => {
            UnitMeta::Class { name: name.clone(), parent: parent.clone(), word: word.clone(), extends: extends.clone(), initializes: *initializes, with_data: *with_data, is_abstract: *is_abstract }
        }
        Unit::Factory => UnitMeta::Factory,
        Unit::Object => UnitMeta::Object,
        Unit::Method(m) => UnitMeta::Method {
            name: m.name.clone(),
            is_factory: m.is_factory,
            returns: p.returning.is_some(),
            has_parameters: !p.parameters.is_empty(),
            given: p.returning.as_ref().map(|g| (g.name.clone(), g.size as u64, matches!(&*g.kind, Kind::Number(_)))),
            gives_object: p.returning.as_ref().is_some_and(|g| matches!(&*g.kind, Kind::Object)),
        },
    }
}


/// What a program which is called gets: the arguments of the CALL or INVOKE, or the addresses
/// which the runtime gives, for the method of a Callback, the program of an entryCallback and
/// an exception handler, see `cobaltite_native::objects::LEFT_CALL`.
#[derive(Clone, Copy)]
enum CallArguments<'x> {
    Arguments(&'x [cobaltite_ir::Argument]),
    /// The arguments of an INVOKE, with where each is, which the INVOKE found before the object
    /// of the method became the current one.
    Addressed(&'x [cobaltite_ir::Argument], &'x [(String, String)]),
    Left,
    /// The same for the method of a SortedCollection, see `cobaltite_native::objects::SORT_CALL`,
    /// whose answer goes to the runtime.
    Sort,
    /// The same for the method of the Callback of an iterator method, see
    /// `cobaltite_native::objects::ITERATE_CALL`, whose answer goes to the runtime as it is.
    Iterate,
    /// The same for a method which a method of the class library asks, see
    /// `cobaltite_native::objects::ASK_CALL`.
    Ask,
}

/// [MF] Whether a compiled program executes the methods of this class of the class library, or
/// the runtime refuses it as the interpreter does (ThreadedCallback, and DBCSCharacterArray by the
/// rule run.dbcs-environment).
fn is_compiled_library(class: &str) -> bool {
    use cobaltite_runtime::objects::{library_class, refused_class, DBCS_ARRAY};
    library_class(class).is_some() || refused_class(class).is_some() || class == DBCS_ARRAY
}

/// Coverage (C2, MC/DC): the decision whose simple conditions a branch condition has, the first
/// [`Condition::Observed`] in it which was numbered.
fn decision_of(c: &Condition) -> Option<usize> {
    match c {
        Condition::Observed { decision, .. } if *decision != usize::MAX => Some(*decision),
        Condition::Observed { .. } => None,
        Condition::Not(a) => decision_of(a),
        Condition::And(a, b) | Condition::Or(a, b) => decision_of(a).or_else(|| decision_of(b)),
        _ => None,
    }
}

/// The code of a relation for `cbl_compare` and `cbl_compare_mixed`, as `relation_holds` of cobaltite-runtime has it.
fn relation_code(relation: Relation) -> u32 {
    match relation {
        Relation::Less => 0,
        Relation::LessOrEqual => 1,
        Relation::Equal => 2,
        Relation::NotEqual => 3,
        Relation::GreaterOrEqual => 4,
        Relation::Greater => 5,
    }
}
