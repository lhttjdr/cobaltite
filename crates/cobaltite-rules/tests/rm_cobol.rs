//! The rules of RM/COBOL 12, each by the page of its Language Reference Manual, second edition
//! ("LRM"), or its User's Guide, second edition ("UG"), which tells it. What they do not tell
//! stays unknown, and the comments of rules/RM-run.toml and rules/RM.toml say why.

use cobaltite_rules::{
    AdvancingNames, ByValue, Comp, Comp1, Dialect, EmbeddedSign, MissingForUpdate, Objects, Recursion, Rules, SameArea, Screens, Surroundings,
    UsageSize,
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
    // SYNCHRONIZED pads an item of any usage and an odd length to an even one (LRM pp. 139-140),
    // which the rules cannot say.
    let missing = rm().missing();
    assert!(missing.contains(&"storage.sync.characters") && missing.contains(&"storage.sync.binary"), "{missing:?}");
}

/// The rules for executing programs which the manuals tell.
#[test]
fn run_rules_from_the_manuals() {
    let r = &rm().run;
    assert_eq!(r.max_digits, Some(30)); // UG p. 455
    assert_eq!(r.cuts_binaries, Some(true)); // LRM p. 143
    assert_eq!(r.has_communication, Some(true)); // LRM pp. 151-152
    assert_eq!(r.remainder_of_stored_quotient, Some(true)); // LRM p. 316
    assert_eq!(r.separate_signs_are_zero, Some(false)); // UG p. 367
    assert_eq!(r.cuts_comp_5_moves, Some(true)); // LRM pp. 143-144
    assert_eq!(r.shows_native_integers, Some(false)); // LRM p. 306
    assert_eq!(r.is_little_endian, Some(true)); // LRM p. 144, on Intel machines
    assert_eq!(r.renews_segments, Some(true)); // LRM p. 196
    assert_eq!(r.only_moves_fill_groups, Some(false)); // LRM p. 121, rule 2; p. 335
    assert_eq!(r.quote_is_apostrophe, Some(false)); // LRM p. 25
    assert_eq!(r.inspects_by_phrase, Some(false)); // LRM p. 340
    assert_eq!(r.sets_varying_to_index, Some(false)); // LRM p. 398, rule 8b
    assert_eq!(r.display_has_exceptions, Some(false)); // LRM pp. 279, 301, 303, 312
    assert_eq!(r.by_value, Some(ByValue::GivingByReference)); // LRM pp. 190-191, 279, 281, 283
    assert_eq!(r.variable_contents, Some(cobaltite_rules::VariableContents::Path)); // UG pp. 24-25, 68-70
    assert_eq!(r.surroundings, Some(Surroundings::None)); // LRM pp. 251-252, 301
    assert_eq!(r.externals_can_be_shorter, Some(false)); // LRM p. 118
    assert_eq!(r.inherits_collation, Some(true)); // LRM pp. 61-62
    assert_eq!(r.recursion, Some(Recursion::None)); // LRM pp. 280, 443-447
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
/// rules/RM-run.toml have the pages. Programs are refused while one which all need is missing.
#[test]
fn run_rules_not_told() {
    let missing = rm().run.complete().unwrap_err();
    let expected = [
        "run.arithmetic",
        "run.division-by-zero",
        "run.data-without-value",
        "run.return-code",
        "run.comp-5",
        "run.invalid-zoned",
        "run.zoned-moves",
        "run.length-digits",
        "run.floating-point",
        "run.display-numbers",
        "run.integer-dates",
        "run.program-names",
        "run.accept",
        "run.pointers",
        "run.dbcs-environment",
        "run.ord-and-char",
        "run.numval-f-sign",
        "run.debug-item",
        "run.debug-subjects",
        "run.files.assigned-name",
        "run.files.length-of-record",
        "run.files.rest-of-area",
        "run.files.line-sequential",
        "run.files.status",
        "run.files.record-contains",
        "run.reports",
        "run.sort.sort-return",
        "run.sort.tables",
    ];
    let mut sorted = missing.clone();
    sorted.sort_unstable();
    let mut wanted = expected.to_vec();
    wanted.sort_unstable();
    assert_eq!(sorted, wanted);
}
