//! What each option does at each release, compared with what it did before: the proof that the rules about versions
//! mean the same after they moved from code into data (docs/execution/semantic-rules.md), and that no later change
//! alters another option without notice.
//!
//! - The options are the lines of `tests/options_dump/*.txt`, each at every place where it can be, at every release and
//!   level: alone (the column `alone`), with the other levels of the policy for unspecified behaviour and with each
//!   platform (`under`, see [`CONDITIONS`]), and after others which change what it means (`after`, see [`AFTER`]).
//! - `tests/options_dump/hashes.tsv` has a hash of each: of the refusals, the warnings and the parts of [`Settings`] and
//!   [`Rules`] which it changes, each with its name. What they are before any option is in the rows `(none)`, one for
//!   each part. The name of the release is not in it, so that a release can get another name.
//! - A new field of [`Settings`], [`Rules`] or what they consist of must be named in [`write_settings`] or
//!   [`write_rules`], or this does not compile. It adds a row `(none)`, and changes only the hashes of the options which
//!   set it. One which changes nothing a program does, such as where a value is from, goes after `without` there.
//!   Written as a whole, so that a field more in them does change the hashes of those which set them: the options of
//!   OpenESQL and of COBSQL, the login of SQL and the policy.
//! - After a change which is meant: `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options::dump`
//!   writes the hashes anew, and the diff of the file names what changed.
//! - `COBALTITE_OPTIONS_DUMP=<file>` writes the text behind the hashes of the lines which differ, or of those which
//!   have the text of `COBALTITE_OPTIONS_DUMP_OF` in them, to compare it with that of another revision.
//! - Those after others are only compared with `COBALTITE_GOLDEN=full`, as they are many.
//!
//! What is left out, as every option with all of it would be too many:
//! - the policy and the platform at another place than the first of the family, together, or after other options;
//! - the single points of the policy, and its parts by class: each level is given to all points at once;
//! - after others: from outside the source and before all alone, after one other option, not after two;
//! - for GnuCOBOL and the standard, of CBL and PROCESS, and for IBM and the standard, of `$SET`: only the options of
//!   `gc.txt`, as there the code does not look at the option, but for SOURCEFORMAT;
//! - Fujitsu and Hitachi, for which no option is taken; what depends on the version of Fujitsu has a test of its own below.

use std::collections::BTreeMap;
use std::env;
use std::fmt::{self, Write};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use super::*;
use crate::unspecified::{Level, Policy};
// Not by its own name, which would hide the trait.
use crate::Sync as Boundaries;
use crate::{Dialect, Provided, Run, Storage};

/// Without a version, each product, and each level.
const MF: &[&str] = &[
    "MF", "MF:LEVEL-1", "MF:LEVEL-2", "MF:LEVEL-3", "MF:LEVEL-4", "MF:LEVEL-5", "MF:LEVEL-6", "MF:LEVEL-7", "MF:LEVEL-8", "MF:LEVEL-9", "MF:COBOL-3.2", "MF:OC-4.1", "MF:NE-3.0", "MF:NE-3.1",
    "MF:SX-2.0", "MF:SX-2.2", "MF:NE-4.0", "MF:SX-4.0-SP1", "MF:SX-4.0-SP2", "MF:NE-5.0", "MF:SX-5.0", "MF:NE-5.1", "MF:LEVEL-13", "MF:LEVEL-14", "MF:LEVEL-15",
    "MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-6.0", "MF:VC-7.0",
    "MF:VC-8.0", "MF:VC-9.0", "MF:VC-10.0", "MF:VC-11.0", "MF:VC-12.0", "MF:LEVEL-10", "MF:LEVEL-11", "MF:LEVEL-12", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-18", "MF:LEVEL-19", "MF:LEVEL-20",
    "MF:LEVEL-21", "MF:LEVEL-22", "MF:LEVEL-23", "MF:LEVEL-24",
];
const IBM: &[&str] = &["IBM", "IBM:4.2", "IBM:5.1", "IBM:5.2", "IBM:6.1", "IBM:6.2", "IBM:6.3", "IBM:6.4"];
const GC: &[&str] = &["GC"];
const ISO: &[&str] = &["ISO:1985", "ISO:2002", "ISO:2014", "ISO:2023"];

/// [MF] The dialects of DIALECT, with names which only some releases have, and one which none has.
const DIALECTS: &[&str] = &[
    "ACU", "ANS85", "BS2000", "BS2000-OFFLOAD", "COBOL370", "COBOL371", "COBOL372", "COB370", "COB371", "COB372", "DOSVS", "ENTCOBOL",
    "ISO2002", "MF", "MVS", "OS390", "OSVS", "RM", "ROCKET", "SAA1", "SAA2", "VSC21", "VSC22", "VSC23", "VSC24", "NOSUCH",
];
/// [MF] Names for which only the grammars have a list (`only-grammars` in `directive-sets/MF.toml`). No option is dumped after them.
const DIALECTS_OF_GRAMMARS: &[&str] = &["ISO2000"];
/// [MF] What a directive is given after, besides DIALECT with each of [`DIALECTS`].
const AFTER: &[&str] = &["P64", "IBMCOMP", "ACU", "RM", "NCHAR", "INTLEVEL\"4\""];

/// The levels of the policy and the platforms besides those of the column `alone`, which are `refuse` and none.
const CONDITIONS: [(Level, Option<Platform>); 4] =
    [(Level::Measured, None), (Level::Unguaranteed, None), (Level::Refuse, Some(Platform::Windows)), (Level::Refuse, Some(Platform::Unix))];

/// Where an option is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    Source(Place),
    /// [MF] In `cobol.dir`.
    CobolDir,
    /// Those which count for the whole file wherever they are ([`Settings::apply_to_file`]).
    ToFile,
}

struct Family {
    /// The first column of the hashes: with a space for the lines which are not the usual ones of the compiler.
    name: &'static str,
    dialect: Dialect,
    syntaxes: &'static [&'static str],
    options: &'static str,
    line: fn(String) -> Line,
    places: &'static [At],
}

const PLACES: &[At] = &[At::Source(Place::BeforeAll), At::Source(Place::BetweenPrograms), At::Source(Place::InProgram), At::Source(Place::Outside)];
const PLACES_OF_GC: &[At] =
    &[At::Source(Place::BeforeAll), At::Source(Place::BetweenPrograms), At::Source(Place::InProgram), At::Source(Place::Outside), At::ToFile];
const PLACES_OF_MF: &[At] = &[
    At::Source(Place::Outside),
    At::Source(Place::BeforeAll),
    At::Source(Place::BetweenPrograms),
    At::Source(Place::InProgram),
    At::CobolDir,
    At::ToFile,
];
const PLACES_AFTER_OTHERS: [Place; 2] = [Place::Outside, Place::BeforeAll];

const OF_MF: &str = include_str!("../../tests/options_dump/mf.txt");
const OF_IBM: &str = include_str!("../../tests/options_dump/ibm.txt");
const OF_GC: &str = include_str!("../../tests/options_dump/gc.txt");
const OTHERS: &str = include_str!("../../tests/options_dump/other.txt");

const FAMILIES: &[Family] = &[
    Family { name: "mf", dialect: Dialect::MicroFocus, syntaxes: MF, options: OF_MF, line: Line::Set, places: PLACES_OF_MF },
    Family { name: "mf process", dialect: Dialect::MicroFocus, syntaxes: MF, options: OF_GC, line: Line::Process, places: PLACES },
    Family { name: "mf other", dialect: Dialect::MicroFocus, syntaxes: MF, options: OTHERS, line: Line::Other, places: PLACES },
    Family { name: "ibm", dialect: Dialect::Ibm, syntaxes: IBM, options: OF_IBM, line: Line::Process, places: PLACES },
    Family { name: "ibm set", dialect: Dialect::Ibm, syntaxes: IBM, options: OF_GC, line: Line::Set, places: PLACES },
    Family { name: "ibm other", dialect: Dialect::Ibm, syntaxes: IBM, options: OTHERS, line: Line::Other, places: PLACES },
    Family { name: "gc", dialect: Dialect::GnuCobol, syntaxes: GC, options: OF_GC, line: Line::Set, places: PLACES_OF_GC },
    Family { name: "gc process", dialect: Dialect::GnuCobol, syntaxes: GC, options: OF_GC, line: Line::Process, places: PLACES },
    Family { name: "gc other", dialect: Dialect::GnuCobol, syntaxes: GC, options: OTHERS, line: Line::Other, places: PLACES },
    Family { name: "iso", dialect: Dialect::Iso1985, syntaxes: ISO, options: OF_GC, line: Line::Set, places: PLACES },
    Family { name: "iso process", dialect: Dialect::Iso1985, syntaxes: ISO, options: OF_GC, line: Line::Process, places: PLACES },
    Family { name: "iso other", dialect: Dialect::Iso1985, syntaxes: ISO, options: OTHERS, line: Line::Other, places: PLACES },
];

/// Takes text, and keeps its hash (FNV-1a, which is the same everywhere), and the text itself if it is wanted.
struct Out {
    hash: u64,
    text: Option<String>,
}

impl Out {
    fn new(keeps_text: bool) -> Out {
        Out { hash: 0xcbf2_9ce4_8422_2325, text: keeps_text.then(String::new) }
    }
}

impl Write for Out {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            self.hash = (self.hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        if let Some(text) = &mut self.text {
            text.push_str(s);
        }
        Ok(())
    }
}

/// Writes the fields of `$after` which are not as in `$before`, or all without it, each on a line of its own after
/// `$name`. All fields of the type are named, or it does not compile; those after `without` are left out.
macro_rules! write_parts {
    ($out:expr, $name:expr, $type:ident, $before:expr, $after:expr; $($field:ident)* $(; without $($left:ident)*)?) => {{
        let name: &str = $name;
        let before: Option<&$type> = $before;
        let $type { $($field,)* $($($left: _,)*)? } = $after;
        $(
            if before.is_none_or(|b| b.$field != *$field) {
                writeln!($out, "    {name}{}: {:?}", stringify!($field), $field).unwrap();
            }
        )*
    }};
}

/// The entries which are not as before, and those which are gone.
fn write_map<V: fmt::Debug + PartialEq>(out: &mut Out, name: &str, before: Option<&BTreeMap<String, V>>, after: &BTreeMap<String, V>) {
    for (key, value) in after {
        if before.and_then(|b| b.get(key)) != Some(value) {
            writeln!(out, "    {name}{key}: {value:?}").unwrap();
        }
    }
    write_gone(out, name, before, after);
}

fn write_gone<V>(out: &mut Out, name: &str, before: Option<&BTreeMap<String, V>>, after: &BTreeMap<String, V>) {
    for key in before.into_iter().flat_map(|b| b.keys()).filter(|key| !after.contains_key(*key)) {
        writeln!(out, "    {name}{key}: gone").unwrap();
    }
}

/// The parts of the settings which are not as before, or all of them.
fn write_settings(out: &mut Out, before: Option<&Settings>, after: &Settings) {
    write_parts!(
        out, "", Settings, before, after;
        return_code_unknown address_untold return_code_untold is_initial currency n_is_dbcs dbcs dbcs_space dbcs_space_given dbcs_space_mixed dbcs_sosi dbcs_check
        nchar dbcs_given completes_qualifiers is_dynamic removes_signs has_control_byte checks_varying
        allows_empty_parts checks_part_ends checks_bounds cuts_subscripts init_pointers_given fast_init object_working_storage parameter_types
        class_object_paragraph native_ebcdic ms open_esql error_map sql_login accept_refresh flag flag_as flag_std
        flag_cd zero_length_false rounds_after_floating rounds_with_floating_receiver call_names_cut
        comma_in_subscripts comma_in_xml comma_in_json return_code_comp5 no_mf given_mf_level folds_call_names folds_to_lower names_before_folding
        clears_after_write acu mf_dialect displays_on_crt de_edit_ignores_picture host_num_move host_num_compare spaces_zero constants_in_normal_order binary_literals_are_boolean current_date synchronizes_groups perform_depth
        sticky_perform area_check keeps_links keeps_all_links identifier_length ignores_cancel maps_names executable_has_program_id program_id_comment executable_files
        byte_mode_move length_from_catalog record_words synchronizes_up_to native_floats converts_file_status hostfd indd outdd links_untold display_sign mainframe_words traces ignores_exec source_encoding
        runtime_encoding source_unknown tab_stop report_line rm sign_before_rm shown_before_dialect sequential_lines
        sequential_advancing names_printer_files printer_file print_extension exit_program_goes_back restricts_go_to
        next_sentence_continues own_switches iso_switches checks_keys key_check_given shares_files locks_files write_locks writes_through
        detects_locks retries_locks retries_unless_rm sees_record_locks index_format file_type
        comp_overflow_undefined alphabet_start symbol_start old_blank_line external_indexes init_by_type osvs
        rm_file_errors sign_discard command_line_linkage checks_parameter_count default_returning_first passes_returning
        preserves_case preserve_case_given cics_linkage cics_default_length cics_ecm_function declare_in_local_storage display_at
        cobsql prexml initial_given literal_value_size prototypes_are_no_programs prototype
        ; without rules flags
    );
    write_parts!(
        out, "flags.", Flags, before.map(|b| &b.flags), &after.flags;
        alter bwz_star io_conv qual qual_proc rewrite_ls term_page rw_hard_page
    );
    if before.is_none_or(|b| !Arc::ptr_eq(&b.rules, &after.rules)) {
        write_rules(out, before.map(|b| &*b.rules), &after.rules);
    }
}

/// The same of the rules, without the name of the release.
fn write_rules(out: &mut Out, before: Option<&Rules>, after: &Rules) {
    write_parts!(
        out, "rules.", Rules, before, after;
        name platform name_length assign_to_items assign_defines_items assign_devices implicit_items keys_qualified_by_file rename_records reserved_words
        warns_after_constant_conditions add_to_types micro_focus_types compute_addresses numeric_arguments
        null_arguments moves comparisons move_decimal_literals move_spaces_to_edited comp_5_characters numbers_for_edited moved_edited_values texts_as_integers
        string_computational constant_logic constant_powers_and_bits hp_octal_literals odd_hexadecimal_digits empty_literal_is_space stop_run_number computed_subscripts sort_table_by_indexes restricts_sort_places sort_registers composite_subscripts
        initialize_phrases inspect_trailing constant_signs_are_numbers sort_by_ebcdic_alphabet functions_by_repository optional_procedure_division programs_named_by_file table_values texts_in_binary_groups renames_of_renames unbounded_receiver has_occurs_unbounded byte_length_takes_unbounded length_of_element_alone unspecified
        ; without syntax own_release read_as stands_in_for layers storage words provided run known
    );
    write_parts!(
        out, "rules.storage.", Storage, before.map(|b| &b.storage), &after.storage;
        placing after_variable_table picture_from_value address index procedure_pointer bit comp_1 comp_2 comp
        signed_binary unsigned_binary given_binary_bytes group_binary_bytes embedded_sign ebcdic default_sign signed_native
        unsigned_native native_characters comp_x_digits comp_x_characters empty_groups
        ; without usages sync
    );
    write_map(out, "rules.storage.usages.", before.map(|b| &b.storage.usages), &after.storage.usages);
    write_parts!(
        out, "rules.storage.sync.", Boundaries, before.map(|b| &b.storage.sync), &after.storage.sync;
        boundaries inherited groups_unchanged binary comp_x address index procedure_pointer float double characters
        other
        ; without usages
    );
    write_map(out, "rules.storage.sync.usages.", before.map(|b| &b.storage.sync.usages), &after.storage.sync.usages);
    write_map(out, "rules.words.", before.map(|b| &b.words), &after.words);
    write_parts!(
        out, "rules.provided.", Provided, before.map(|b| &b.provided), &after.provided;
        registers file_registers devices call_conventions alphabets intrinsics
    );
    write_parts!(
        out, "rules.run.", Run, before.map(|b| &b.run), &after.run;
        precision division_by_zero remainder first_value separate_signs_are_zero max_digits
        return_code cuts_binaries wraps_binaries cuts_comp_5_moves has_big_endian_binaries decimal_size_errors binary_size_errors
        bytes_size_errors not_alone_size_errors literal_sums_apart renames_move_as_groups renews_segments invalid_zoned zoned_moves sign_of_zero length_digits
        has_binary_floats rounds_moved_floats shown shows_native_integers only_moves_fill_groups shows_stop_text display_has_exceptions markup_is_gnucobol all_suppressed_is_null
        quote_is_apostrophe has_lilian_dates screens surroundings program_names inspects_by_phrase evaluates_string_once
        sets_varying_to_index occurs_count negates_relations sets_like_value performs_left initialize_depending accepts_numbers externals_can_be_shorter external_records_have_case by_value is_little_endian pointers objects
        dbcs_environment recursion finds_like_gnucobol inherits_collation numbers_by_collation numval_f_sign
        fractional_position unstring_items numval_comma
        string_operands debugs_by_cause
        debugs_all has_communication assigns_to_items reads_configuration variable_contents record_header
        rest_of_area writes_without_line lines_of_micro_focus missing_for_update cuts_lengths has_gnucobol_statuses
        closed_files_have_modes finds_files_before_modes external_files_have_case cancel_closes_externals same_area
        advancing_names pages_have_whole_lines record_lengths cuts_directive_records into_with_varying reports sorts_without_files shares_sort_return
        sorts_whole_area sort_sets_status returns_after_end sorts_tables_by_collation
    );
    for (key, known) in &after.known {
        let of_key = format!("rules.known.{key}.");
        write_parts!(
            out, &of_key, Known, before.and_then(|b| b.known.get(key)), known;
            value file evidence
        );
    }
    write_gone(out, "rules.known.", before.map(|b| &b.known), &after.known);
}

fn write_effect(out: &mut Out, before: &Settings, line: Line, at: At) {
    let mut s = before.clone();
    let (refused, told) = match (at, &line) {
        (At::CobolDir, Line::Set(text)) => {
            let own = vec![true; settings(text).map_or(0, |all| all.len())];
            s.apply_cobol_dir(text, &own)
        }
        (At::Source(place), _) => s.apply_in_source(&line, place),
        (At::ToFile, _) => {
            // What it refuses is told by the others.
            s.apply_to_file(&line);
            (Vec::new(), Vec::new())
        }
        (At::CobolDir, _) => unreachable!("cobol.dir has directives of $SET"),
    };
    writeln!(out, "    refused {refused:?}, told {told:?}").unwrap();
    write_settings(out, Some(before), &s);
}

/// What an option is compared at: the settings of each release, and those after other options.
struct Releases {
    plain: Vec<(&'static str, Settings)>,
    /// Each release with each of [`CONDITIONS`].
    under: Vec<(String, Settings)>,
    after: Vec<(String, Place, Settings)>,
}

impl Releases {
    fn new(family: &Family, with_after: bool) -> Releases {
        let rules = Rules::of(family.dialect);
        let new = |syntax: &str| Settings::new(rules.with_syntax(syntax));
        let mut under = Vec::new();
        for syntax in family.syntaxes {
            for (level, platform) in CONDITIONS {
                let given = Rules { unspecified: Policy::all(level), platform, ..Rules::clone(&rules.with_syntax(syntax)) };
                under.push((format!("{syntax}, {level:?}, {platform:?}"), Settings::new(Arc::new(given))));
            }
        }
        let mut after = Vec::new();
        if with_after && family.name == "mf" {
            let others: Vec<String> = AFTER.iter().map(|a| a.to_string()).chain(DIALECTS.iter().map(|d| format!("DIALECT\"{d}\""))).collect();
            for syntax in family.syntaxes {
                for (other, place) in others.iter().flat_map(|o| PLACES_AFTER_OTHERS.map(|p| (o, p))) {
                    let mut s = new(syntax);
                    // Whether it is refused is in its own line.
                    s.apply(&(family.line)(other.clone()), place);
                    after.push((format!("{syntax} after {other}"), place, s));
                }
            }
        }
        Releases { plain: family.syntaxes.iter().map(|s| (*s, new(s))).collect(), under, after }
    }
}

/// A line of the hashes.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    family: &'static str,
    option: String,
    alone: String,
    under: String,
    /// `None` if it was not asked for.
    after: Option<String>,
}

/// A row, and the text behind it if it is wanted.
fn row(family: &Family, releases: &Releases, option: &str, with_after: bool, keeps_text: bool) -> (Row, String) {
    let mut alone = Out::new(keeps_text);
    for (syntax, before) in &releases.plain {
        for at in family.places {
            // The name is for the reader alone.
            if let Some(text) = &mut alone.text {
                text.push_str(&format!("{} {option}: {syntax}, {at:?}\n", family.name));
            }
            write_effect(&mut alone, before, (family.line)(option.to_string()), *at);
        }
    }
    let mut under = Out::new(keeps_text);
    for (name, before) in &releases.under {
        if let Some(text) = &mut under.text {
            text.push_str(&format!("{} {option}: {name}, {:?}\n", family.name, family.places[0]));
        }
        write_effect(&mut under, before, (family.line)(option.to_string()), family.places[0]);
    }
    let mut after = Out::new(keeps_text);
    for (name, place, before) in &releases.after {
        if let Some(text) = &mut after.text {
            text.push_str(&format!("{} {option}: {name}, {place:?}\n", family.name));
        }
        write_effect(&mut after, before, (family.line)(option.to_string()), At::Source(*place));
    }
    let hash = |out: &Out| format!("{:016x}", out.hash);
    let row = Row {
        family: family.name,
        option: option.to_string(),
        alone: hash(&alone),
        under: hash(&under),
        after: with_after.then(|| if releases.after.is_empty() { "-".to_string() } else { hash(&after) }),
    };
    (row, [alone, under, after].into_iter().filter_map(|out| out.text).collect())
}

/// The settings without any option, and what depends on them, with a row for each part; and [MF] what each dialect of
/// DIALECT sets, for the settings and for the grammars.
fn rows_of_releases(family: &Family, releases: &Releases, with_after: bool) -> Vec<(Row, String)> {
    // By the name of the part: alone, and what is not the same under each of the conditions.
    let mut parts: BTreeMap<String, [Out; 2]> = BTreeMap::new();
    let mut add = |column: usize, at: &str, number: usize, found: Out| {
        for line in found.text.unwrap_or_default().lines() {
            let (name, value) = line.trim_start().split_once(": ").expect("a line has a name and a value");
            let out = &mut parts.entry(name.to_string()).or_insert_with(|| [Out::new(true), Out::new(true)])[column];
            if let Some(text) = &mut out.text {
                text.push_str(&format!("{} without options, {name}: {at}\n", family.name));
            }
            // The number, as a part which one release has and another has not is not the same the other way round.
            writeln!(out, "    {number} {value}").unwrap();
        }
    };
    for (i, (syntax, s)) in releases.plain.iter().enumerate() {
        let mut out = Out::new(true);
        write_settings(&mut out, None, s);
        writeln!(out, "    working_storage_of_objects(): {:?}", s.working_storage_of_objects()).unwrap();
        writeln!(out, "    passes_over_rejected_in_cobol_dir(): {}", passes_over_rejected_in_cobol_dir(&s.rules)).unwrap();
        writeln!(out, "    storage_checked(): {}", crate::storage_checked(syntax)).unwrap();
        for (level, platform) in Level::ALL.into_iter().flat_map(|l| [None, Some(Platform::Windows), Some(Platform::Unix)].map(|p| (l, p))) {
            let rules = Arc::new(Rules { unspecified: Policy::all(level), platform, ..Rules::clone(&s.rules) });
            // Not the text of a refusal, as it has the name of the release.
            let found = Settings { rules, ..s.clone() }.dbcs_level_noticed().ok();
            let found = found.map(|(dbcs, notice)| (dbcs, notice.map(|n| (n.code, n.name, n.class, n.level, n.source, n.value, n.text))));
            writeln!(out, "    dbcs_level_noticed() {level:?} {platform:?}: {found:?}").unwrap();
        }
        add(0, syntax, i, out);
    }
    for (i, (name, s)) in releases.under.iter().enumerate() {
        let mut out = Out::new(true);
        write_settings(&mut out, Some(&releases.plain[i / CONDITIONS.len()].1), s);
        add(1, name, i, out);
    }
    let after = with_after.then(|| "-".to_string());
    let hash = |out: &Out| if out.text.as_deref() == Some("") { "-".to_string() } else { format!("{:016x}", out.hash) };
    let mut all = Vec::new();
    for (name, [alone, under]) in parts {
        let row = Row { family: family.name, option: format!("(none) {name}"), alone: hash(&alone), under: hash(&under), after: after.clone() };
        all.push((row, [alone, under].into_iter().filter_map(|out| out.text).collect()));
    }
    if family.name == "mf" {
        for dialect in DIALECTS.iter().chain(DIALECTS_OF_GRAMMARS) {
            let mut out = Out::new(true);
            for (syntax, s) in &releases.plain {
                if let Some(text) = &mut out.text {
                    text.push_str(&format!("{} list of {dialect}: {syntax}\n", family.name));
                }
                writeln!(out, "    {:?}", micro_focus_dialect_of(dialect, &s.rules)).unwrap();
                writeln!(out, "    {:?}", old_dialect_list(micro_focus_dialect_name(dialect), &s.rules)).unwrap();
            }
            let row = Row { family: family.name, option: format!("(list of {dialect})"), alone: hash(&out), under: "-".to_string(), after: after.clone() };
            all.push((row, out.text.unwrap_or_default()));
            // What the grammars read of it, which is not the same before level 16.
            let mut out = Out::new(true);
            for (syntax, _) in &releases.plain {
                if let Some(text) = &mut out.text {
                    text.push_str(&format!("{} list of {dialect} for the grammars: {syntax}\n", family.name));
                }
                writeln!(out, "    {:?}", micro_focus_dialect_at(dialect, syntax.strip_prefix("MF:"))).unwrap();
            }
            let row = Row { family: family.name, option: format!("(list of {dialect} for the grammars)"), alone: hash(&out), under: "-".to_string(), after: after.clone() };
            all.push((row, out.text.unwrap_or_default()));
        }
    }
    all
}

/// The options of a list.
fn lines_of(list: &'static str) -> impl Iterator<Item = &'static str> {
    list.lines().filter(|l| !l.is_empty() && !l.starts_with('#'))
}

/// All rows, with the text of those for which `keeps_text` says so.
fn dump(with_after: bool, keeps_text: impl Fn(&str, &str) -> bool + Sync) -> Vec<(Row, String)> {
    let mut all = Vec::new();
    for family in FAMILIES {
        let releases = Releases::new(family, with_after);
        // The same for the other lines of a compiler.
        let of_releases = if family.name.contains(' ') { Vec::new() } else { rows_of_releases(family, &releases, with_after) };
        all.extend(of_releases.into_iter().map(|(row, text)| if keeps_text(family.name, &row.option) { (row, text) } else { (row, String::new()) }));
        let options: Vec<&str> = lines_of(family.options).collect();
        let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(option) = options.get(i) else { break };
                    let found = row(family, &releases, option, with_after, keeps_text(family.name, option));
                    done.lock().unwrap().push((i, found));
                });
            }
        });
        let mut done = done.into_inner().unwrap();
        done.sort_by_key(|(i, _)| *i);
        all.extend(done.into_iter().map(|(_, found)| found));
    }
    all
}

fn hashes() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/options_dump/hashes.tsv")
}

/// The effect of every option at every release is the one whose hash is in `hashes.tsv`.
#[test]
fn options_do_what_they_did() {
    let write = env::var_os("COBALTITE_WRITE_OPTIONS_DUMP").is_some();
    let full = write || env::var("COBALTITE_GOLDEN").is_ok_and(|v| v == "full");
    let of = env::var("COBALTITE_OPTIONS_DUMP_OF").ok();
    let text_to = env::var_os("COBALTITE_OPTIONS_DUMP");
    let is_asked = |option: &str| text_to.is_some() && of.as_deref().is_some_and(|of| option.contains(of));

    let mut found = dump(full, |_, option| is_asked(option));
    if write {
        let head = "# Hashes of what each option does at each release: written by the test of src/options/dump.rs, which says how: family, option, alone, under, after.\n";
        let line = |r: &Row| format!("{}\t{}\t{}\t{}\t{}\n", r.family, r.option, r.alone, r.under, r.after.as_deref().unwrap_or("-"));
        fs::write(hashes(), head.to_string() + &found.iter().map(|(r, _)| line(r)).collect::<String>()).unwrap();
    }
    let text = fs::read_to_string(hashes()).unwrap_or_else(|e| panic!("{}: {e}; COBALTITE_WRITE_OPTIONS_DUMP=1 writes it", hashes().display()));
    let expected: Vec<Vec<&str>> = text.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect()).collect();
    let is_as_expected = |r: &Row| expected.iter().any(|e| e[..4] == [r.family, r.option.as_str(), r.alone.as_str(), r.under.as_str()] && r.after.as_deref().is_none_or(|a| a == e[4]));
    let differ: Vec<String> = found.iter().map(|(r, _)| r).filter(|r| !is_as_expected(r)).map(|r| format!("{} {}", r.family, r.option)).collect();

    if let Some(file) = text_to {
        if of.is_none() {
            found = dump(full, |family, option| differ.contains(&format!("{family} {option}")));
        }
        fs::write(file, found.iter().map(|(_, text)| text.as_str()).collect::<String>()).unwrap();
    }
    assert!(differ.is_empty(), "{} options do something else than before, or are new: {differ:#?}", differ.len());
    assert_eq!(found.len(), expected.len(), "options which are no longer in the lists have hashes");
}

/// The words in quotes in a function of options.rs which can be an option or a value of one, but for the names of
/// releases and the codes of points of the policy.
fn words_of(function: &str) -> Vec<String> {
    let code = [
        include_str!("../options.rs"),
        include_str!("reading.rs"),
        include_str!("settings.rs"),
        include_str!("mf.rs"),
        include_str!("ibm.rs"),
        include_str!("gnucobol.rs"),
        include_str!("openesql.rs"),
    ]
    .join("\n")
    .replace("\r\n", "\n");
    let start = code.find(function).unwrap_or_else(|| panic!("options has no `{function}`: name here what took its place"));
    let end = start + code[start..].find("\n}\n").expect("the function ends");
    let mut words = Vec::new();
    for line in code[start..end].lines().filter(|l| !l.trim_start().starts_with("//")) {
        let line = line.replace("'\"'", "").replace("\\\"", "");
        words.extend(line.split('"').skip(1).step_by(2).map(str::to_string));
    }
    let is_code = |w: &str| w.get(..3).is_some_and(|area| ["UDI", "USR"].contains(&area)) && w[3..].starts_with(|c: char| c.is_ascii_digit());
    words.retain(|w| {
        w.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '@' | '-'))
            && w.contains(|c: char| c.is_ascii_uppercase())
            && crate::micro_focus_level(w).is_none()
            && !is_code(w)
    });
    words
}

/// The lists of options have each once, and
/// - every option and value which the functions name that tell what an option does ([`words_of`]);
/// - every option of directives/MF.toml, alone, with NO and with a value, and each value, form with NO, plain form and default
///   which that file names, so that none can leave them unseen;
/// - what [`AFTER`] and [`DIALECTS`] name, whose own effect no other row tells.
#[test]
fn lists_of_options_are_whole() {
    let mut missing = Vec::new();
    for (name, list) in [("mf", OF_MF), ("ibm", OF_IBM), ("gc", OF_GC), ("other", OTHERS)] {
        let options: Vec<&str> = lines_of(list).collect();
        let once: std::collections::BTreeSet<&str> = options.iter().copied().collect();
        assert_eq!(once.len(), options.len(), "{name}");
    }
    for (function, list, start) in [
        ("fn open_esql(", OF_MF, "SQL("),
        ("fn cics_ecm(", OF_MF, "CICSECM("),
        ("fn ibm(", OF_IBM, ""),
        ("fn cics_translator(", OF_IBM, "CICS("),
        ("fn gnucobol(", OF_GC, ""),
        ("fn other(", OTHERS, ""),
    ] {
        // The names of Micro Focus are compared without hyphens.
        let text: String = lines_of(list).filter(|l| l.starts_with(start)).map(|l| l.to_uppercase().replace('-', "") + "\n").collect();
        let words = words_of(function);
        assert!(!words.is_empty(), "{function}");
        missing.extend(words.into_iter().filter(|w| !text.contains(&w.replace('-', ""))).map(|w| format!("{function}: {w}")));
    }

    let without_hyphens = |line: &str| {
        let end = line.find(['"', '(', ' ']).unwrap_or(line.len());
        line[..end].replace('-', "") + &line[end..]
    };
    let with_no = |name: &str| name.strip_prefix("NO").map_or_else(|| format!("NO{name}"), str::to_string);
    let of_mf: std::collections::BTreeSet<String> = lines_of(OF_MF).map(without_hyphens).collect();
    let of_the_file = directive_files::micro_focus().names().map(|name| name.replace('-', ""));
    let mut wanted: Vec<String> = Vec::new();
    for name in of_the_file {
        wanted.extend([name.clone(), with_no(&name)]);
        if !name.starts_with("NO") {
            wanted.push(format!("{name}\"1\""));
        }
    }
    wanted.extend(directive_files::micro_focus().forms_and_defaults());
    wanted.extend(directive_sets::micro_focus().dialects().iter().map(|d| d.name).chain(DIALECTS.iter().chain(DIALECTS_OF_GRAMMARS).copied()).map(|d| format!("DIALECT\"{d}\"")));
    wanted.extend(AFTER.iter().map(|a| a.to_string()));
    missing.extend(wanted.into_iter().filter(|w| !of_mf.contains(w)).map(|w| format!("mf.txt: {w}")));
    missing.extend(directive_sets::micro_focus().dialects().iter().filter(|d| !DIALECTS.contains(&d.name)).map(|d| format!("DIALECTS: {}", d.name)));
    let of_lists = directive_sets::micro_focus().names_of_lists();
    missing.extend(of_lists.filter(|d| !DIALECTS.iter().chain(DIALECTS_OF_GRAMMARS).any(|known| known == d)).map(|d| format!("DIALECTS_OF_GRAMMARS: {d}")));

    let of_ibm: std::collections::BTreeSet<&str> = lines_of(OF_IBM).collect();
    let of_ibm_wanted = IBM_WITHOUT_EFFECT.iter().flat_map(|name| [name.to_string(), format!("NO{name}"), format!("{name}(1)")]);
    let of_cics = CICS_WITHOUT_EFFECT.iter().chain(CICS_NO_FORMS).flat_map(|word| [format!("CICS('{word}')"), format!("XOPTS({word})")]);
    missing.extend(of_ibm_wanted.chain(of_cics).filter(|w| !of_ibm.contains(w.as_str())).map(|w| format!("ibm.txt: {w}")));
    assert!(missing.is_empty(), "options which the code has and the lists in tests/options_dump do not: {missing:#?}");

    // A name of a release which there is not would be the last one, silently.
    for syntax in &MF[1..] {
        assert!(Rules::of(Dialect::MicroFocus).with_syntax(syntax).level_of_micro_focus().is_some(), "{syntax}");
    }
}

/// Every setting and every code which a form of `directives/MF.toml` names is one which `options.rs` knows.
#[test]
fn settings_and_codes_of_the_file_are_known() {
    let settings = directive_files::micro_focus().setting_keys();
    assert!(!settings.is_empty());
    for key in settings {
        assert!(knows_setting(key), "{key}");
    }
    let codes = directive_files::micro_focus().codes();
    assert!(!codes.is_empty());
    for code in codes {
        assert!(knows_code(code), "{code}");
    }
}

/// [`storage_checked`](crate::storage_checked) at the releases of Fujitsu, which is no family above: of NetCOBOL only the
/// COBOL文法書 of V10.2 was read for them (B1WD-1361-03Z0, 1.3.5, 5.4.12 and 5.4.15).
#[test]
fn storage_of_fujitsu_is_checked_at_10_2_b1wd_1361_03z0() {
    for (syntax, is_checked) in [
        ("FUJITSU", true),
        ("FUJITSU:10.2", true),
        ("fujitsu:10.2", true),
        ("FUJITSU:10.4", false),
        ("FUJITSU:11", false),
        ("FUJITSU:11.1", false),
        ("FUJITSU:12", false),
        ("FUJITSU:13", false),
    ] {
        assert_eq!(crate::storage_checked(syntax), is_checked, "{syntax}");
    }
}

/// Only Micro Focus has prototypes which are no programs (HRLHLHPDF601), at every release.
#[test]
fn prototypes_are_no_programs_with_micro_focus_hrlhlhpdf601() {
    for family in FAMILIES {
        for syntax in family.syntaxes {
            let settings = Settings::new(Rules::of(family.dialect).with_syntax(syntax));
            assert_eq!(settings.prototypes_are_no_programs, family.dialect == Dialect::MicroFocus, "{syntax}");
        }
    }
}

/// Only Micro Focus has these locks for files and records (HRLHLHPDF209), at every release.
#[test]
fn locks_files_with_micro_focus_hrlhlhpdf209() {
    for family in FAMILIES {
        for syntax in family.syntaxes {
            let settings = Settings::new(Rules::of(family.dialect).with_syntax(syntax));
            assert_eq!(settings.locks_files, family.dialect == Dialect::MicroFocus, "{syntax}");
        }
    }
}

/// Whether files of one run unit see the locks of each other for records, the default of RUNITLOCKDETECT: ON from Server Express 5.0 on
/// (HRFLRHEXFH1W), OFF up to Server Express 4.0 SP2, and not known of Net Express 4.0 to 5.1.
#[test]
fn sees_record_locks_by_version_hrflrhexfh1w() {
    let sees = |syntax: &str| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax)).sees_record_locks;
    for syntax in ["MF", "MF:SX-5.0", "MF:LEVEL-13", "MF:LEVEL-15", "MF:LEVEL-16", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-11.0", "MF:VC-12.0"] {
        assert!(sees(syntax), "{syntax}");
    }
    for syntax in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:LEVEL-10", "MF:NE-3.0", "MF:NE-4.0", "MF:NE-5.1", "MF:SX-2.0", "MF:SX-4.0-SP1", "MF:SX-4.0-SP2", "MF:LEVEL-11", "MF:LEVEL-12"] {
        assert!(!sees(syntax), "{syntax}");
    }
    assert!(!Settings::new(Rules::of(Dialect::GnuCobol)).sees_record_locks);
}
