//! The rules of RM/COBOL 12, each by the page of its Language Reference Manual, second edition
//! ("LRM"), or its User's Guide, second edition ("UG"), which tells it. What they do not tell
//! stays unknown, and the comments of rules/RM-run.toml and rules/RM.toml say why.

use cobaltite_rules::{
    AdvancingNames, AssignDevices, Boundaries, ByValue, Comp, Comp1, Dialect, DivisionByZero, EmbeddedSign, Evidence, FirstValue, ImplicitItems, InvalidZoned, MissingForUpdate, Objects,
    Recursion, ReturnCode, Rules, SameArea, Screens, Surroundings, UsageSize, ZonedMoves,
};

fn rm() -> std::sync::Arc<Rules> {
    Rules::of(Dialect::Rm)
}

/// How data are stored (UG Appendix C, pp. 451-474).
#[test]
fn storage() {
    let s = &rm().storage;
    // A pointer has 24 bytes (LRM p. 145; UG p. 474), an index data item 4 (UG p. 168).
    assert_eq!(s.address, Some(24));
    assert_eq!(s.index, Some(4));
    // COMP is a digit in each byte (UG pp. 461-462); COMP-1 is COMP-4 of two bytes (UG pp. 168, 463).
    assert_eq!(s.comp, Some(Comp::Decimal));
    assert_eq!(s.comp_1, Some(Comp1::TwoByteBinary));
    // COMP-6 has two digits in each byte and no sign (LRM p. 144; UG p. 472).
    assert_eq!(s.usage("COMP-6"), Some(&UsageSize::TwoDigitsPerByte));
    assert_eq!(s.usage("COMPUTATIONAL-6"), Some(&UsageSize::TwoDigitsPerByte));
    // The signs in a digit of Table 42 (UG p. 458; LRM p. 138, Table 13).
    assert_eq!(s.embedded_sign, Some(EmbeddedSign::Ebcdic));
    // SYNCHRONIZED puts an item of any usage on an even byte and pads an odd length (LRM pp. 139-140), so the
    // rules for each usage do not count.
    assert_eq!(s.sync.boundaries, Some(Boundaries::Even));
    let missing = rm().missing();
    assert!(!missing.iter().any(|k| k.starts_with("storage.sync.") || *k == "storage.placing"), "{missing:?}");
}

/// The device names of ASSIGN (LRM p. 79), the data-names which are assumed (LRM pp. 69, 70, 78, 79, 81, 83, 88, 105, 107,
/// 120), the key names qualified by the file (LRM pp. 86, 380, 416) and STOP RUN with a number (LRM p. 424).
#[test]
fn names_and_types() {
    let r = rm();
    assert_eq!((r.assign_devices, r.implicit_items), (Some(AssignDevices::Rm), Some(ImplicitItems::Assumed)));
    assert_eq!((r.keys_qualified_by_file, r.stop_run_number), (Some(true), Some(true)));
    for key in ["names.assign-devices", "names.implicit-items", "names.keys-qualified-by-file", "types.stop-run-number"] {
        assert_eq!(r.known.get(key).and_then(|k| k.evidence), Some(Evidence::Manual), "{key}");
    }
}

/// The rules for executing programs which the manuals tell.
#[test]
fn run_rules_from_the_manuals() {
    let r = &rm().run;
    assert_eq!(r.max_digits, Some(30)); // UG p. 455
    assert_eq!(r.division_by_zero, Some(DivisionByZero::Undefined)); // LRM p. 202
    assert_eq!(r.invalid_zoned, Some(InvalidZoned::Error)); // LRM p. 203, Incompatible Data
    assert_eq!(r.zoned_moves, Some(ZonedMoves::ByValue)); // LRM p. 203, by invalid-zoned
    assert_eq!(r.return_code, Some(ReturnCode::Binary4)); // LRM p. 21; index data items, LRM p. 407 and UG p. 168
    assert_eq!(r.first_value, Some(FirstValue::Spaces)); // UG pp. 205, 367
    assert_eq!(r.length_digits, Some(None)); // LRM pp. 17, 149
    assert_eq!(r.cuts_binaries, Some(true)); // LRM p. 143
    assert_eq!(r.has_communication, Some(true)); // LRM pp. 151-152
    assert_eq!(r.remainder, Some(cobaltite_rules::Remainder::StoredQuotient)); // LRM p. 316
    assert_eq!(r.separate_signs_are_zero, Some(false)); // UG p. 367
    assert_eq!(r.cuts_comp_5_moves, Some(true)); // LRM pp. 143-144
    assert_eq!(r.shows_native_integers, Some(false)); // LRM p. 306
    assert_eq!(r.is_little_endian, Some(true)); // LRM p. 144, on Intel machines
    assert_eq!(r.renews_segments, Some(true)); // LRM p. 196
    assert_eq!(r.only_moves_fill_groups, Some(false)); // LRM p. 121, rule 2; p. 335
    assert_eq!(r.quote_is_apostrophe, Some(false)); // LRM p. 25
    assert_eq!(r.inspects_by_phrase, Some(false)); // LRM p. 340
    assert_eq!(r.sets_varying_to_index, Some(false)); // LRM p. 398, rule 8b
    assert_eq!(r.occurs_count, Some(cobaltite_rules::OccursCount::InRangeOrEnds)); // LRM p. 121; UG, error 102
    assert_eq!(r.initialize_depending, Some(cobaltite_rules::InitializeDepending::AsReceiver)); // LRM p. 335, rule 7
    assert_eq!(r.display_has_exceptions, Some(false)); // LRM pp. 279, 301, 303, 312
    assert_eq!(r.by_value, Some(ByValue::GivingByReference)); // LRM pp. 190-191, 279, 281, 283
    assert_eq!(r.variable_contents, Some(cobaltite_rules::VariableContents::Path)); // UG pp. 24-25, 68-70
    assert_eq!(r.surroundings, Some(Surroundings::None)); // LRM pp. 251-252, 301
    assert_eq!(r.externals_can_be_shorter, Some(false)); // LRM p. 118
    assert_eq!(r.external_records_have_case, Some(false)); // LRM pp. 8, 118
    assert_eq!(r.inherits_collation, Some(true)); // LRM pp. 61-62
    assert_eq!(r.recursion, Some(Recursion::None)); // LRM pp. 280, 443-447
    assert_eq!(r.finds_like_gnucobol, Some(false)); // LRM pp. 41, 280
    assert_eq!(r.objects, Some(Objects::None)); // LRM pp. 443-447
    assert_eq!(r.screens, Some(Screens::None)); // LRM pp. 111, 255-276, 303-314: those of RM/COBOL
    // Files.
    assert_eq!(r.closed_files_have_modes, Some(false)); // LRM p. 199, rules 2 to 5
    assert_eq!(r.finds_files_before_modes, Some(false)); // LRM p. 200
    assert_eq!(r.writes_without_line, Some(false)); // LRM p. 439
    assert_eq!(r.advancing_names, Some(AdvancingNames::ByName)); // UG p. 251
    assert_eq!(r.missing_for_update, Some(MissingForUpdate::Error)); // LRM p. 359; UG p. 168
    assert_eq!(r.cuts_lengths, Some(false)); // UG p. 427
    assert_eq!(r.external_files_have_case, Some(false)); // LRM pp. 8, 100
    assert_eq!(r.cancel_closes_externals, Some(false)); // LRM p. 287
    assert_eq!(r.same_area, Some(SameArea::Storage)); // LRM p. 90
    assert_eq!(r.pages_have_whole_lines, Some(false)); // LRM pp. 103, 439
    // SORT.
    assert_eq!(r.sorts_without_files, Some(false)); // LRM pp. 359, 413
    assert_eq!(r.sorts_whole_area, Some(false)); // LRM p. 106
    assert_eq!(r.sort_sets_status, Some(true)); // LRM pp. 199, 413-414
    assert_eq!(r.returns_after_end, Some(false)); // UG p. 441; LRM p. 391
}

/// Those which the manuals do not tell, or which no value of the rule fits: the comments of
/// rules/RM-run.toml have the pages, and docs/evidence/README.md#rm-run-rules what was searched. None of them
/// is needed by every program, so programs run, and what depends on one is refused where it is.
#[test]
fn run_rules_not_told() {
    let missing = rm().run.complete().unwrap_err();
    let expected = [
        "run.arithmetic",
        "run.comp-5",
        "run.floating-point",
        "run.moved-floats",
        "run.display-numbers",
        "run.json-and-xml",
        "run.json-all-suppressed",
        "run.integer-dates",
        "run.program-names",
        "run.accept",
        "run.pointers",
        "run.dbcs-environment",
        "run.ord-and-char",
        "run.numval-f-sign",
        "run.string-subscripts",
        "run.debug-item",
        "run.debug-subjects",
        "run.files.assigned-name",
        "run.files.length-of-record",
        "run.files.rest-of-area",
        "run.files.line-sequential",
        "run.files.status",
        "run.files.record-contains",
        "run.files.into-with-varying",
        "run.files.longer-in-indd-outdd",
        "run.reports",
        "run.sort.sort-return",
        "run.sort.tables",
    ];
    let mut sorted = missing.clone();
    sorted.sort_unstable();
    let mut wanted = expected.to_vec();
    wanted.sort_unstable();
    assert_eq!(sorted, wanted);
    let unknown = rm().for_programs().expect("no rule which all programs need is missing").unknown;
    assert_eq!(unknown, missing);
    // Each value which a manual tells is marked so.
    for key in ["run.division-by-zero", "run.invalid-zoned", "run.zoned-moves", "run.return-code", "run.data-without-value", "run.length-digits"] {
        assert_eq!(rm().known.get(key).and_then(|k| k.evidence), Some(Evidence::Manual), "{key}");
    }
}
