//! The points of EXEC SQL in the registry of behaviour no manual settles (`unspecified/sql.toml`,
//! docs/unspecified-behaviour.md, "Points of EXEC SQL"). Each place which asks for one has its
//! test in crates/cobaltite-interp/tests/sql/cases.rs (interpreter and Java) or in the tests of
//! cobaltite-ir; this file pins what the registry says of them.

use cobaltite_rules::unspecified::{registry, Decision, Level, Policy, Why};

fn sql_points() -> Vec<&'static cobaltite_rules::unspecified::Point> {
    registry().points().filter(|p| p.code.starts_with("USQ")).collect()
}

fn policy(argument: &str) -> Policy {
    let mut p = Policy::default();
    p.take(argument).unwrap();
    p
}

/// The 96 points, with their scopes: SQL for what the precompiler or SQLLIB decides, ORACLE for what
/// the database answers, MF for OpenESQL of Micro Focus, IBM for Db2. Only the fifteen of ORACLE can be
/// measured, on Oracle Database Free (Pro*COBOL Programmer's Guide 10.2, 13-14, 13-16: LOB OPEN of a
/// LOB or BFILE open already, a BFILE read without OPEN; 19c, 6.1.3.2 GUID-EDB24807: a longer value
/// for a CHARF host variable or element in a block, USQ051; OCI Programmer's Guide 19c, GUID-2A4C92CD:
/// a text bind cut to the bind of the client, USQ056, and a national one, USQ068; Pro*COBOL 10.2, 13-5, 13-15:
/// COPY or LOAD into a LOB opened READ ONLY or a row not locked, USQ060, USQ061; a temporary LOB opened READ ONLY, USQ062;
/// 10.2, 8-9: the warning of the compilation at other statements than CREATE of a subprogram or package, USQ120; 9-4: a data definition
/// statement which PREPARE executed, executed again, USQ122).
#[test]
fn sql_points_and_their_scopes() {
    let codes: Vec<(&str, &str)> = sql_points().iter().map(|p| (p.code.as_str(), p.scope.as_str())).collect();
    let of = |scope: &str| codes.iter().filter(|(_, s)| *s == scope).map(|(c, _)| *c).collect::<Vec<_>>();
    assert_eq!(codes.len(), 110);
    assert_eq!(of("ORACLE"), ["USQ006", "USQ007", "USQ008", "USQ051", "USQ056", "USQ060", "USQ061", "USQ062", "USQ068", "USQ120", "USQ122", "USQ126", "USQ127", "USQ129", "USQ133", "USQ134", "USQ137", "USQ138", "USQ139", "USQ140", "USQ141"]);
    assert_eq!(of("MF"), ["USQ033", "USQ044", "USQ046", "USQ047", "USQ055", "USQ058", "USQ059", "USQ063", "USQ064", "USQ065", "USQ072", "USQ074", "USQ075", "USQ079", "USQ081", "USQ082", "USQ083", "USQ084", "USQ086", "USQ087", "USQ088", "USQ089", "USQ090", "USQ091", "USQ092", "USQ094", "USQ098", "USQ099", "USQ100", "USQ101", "USQ102", "USQ103", "USQ110", "USQ111", "USQ112", "USQ113", "USQ114", "USQ130", "USQ131", "USQ135", "USQ136", "USQ143"]);
    assert_eq!(of("IBM"), ["USQ029"]);
    assert_eq!(of("SQL").len(), 46);
    assert_eq!(of("SQL").last(), Some(&"USQ161"));
    // USQ085 is settled by the pages (SELECT INTO host tables of OpenESQL with more rows than the elements it is for).
    assert!(registry().retired.contains_key("USQ085"));
    // RETURNING of no row: no place reaches it (Oracle Database Free 23ai, docs/unspecified-behaviour.md).
    assert!(registry().retired.contains_key("USQ013"));
    // RETURNING with INTO DESCRIPTOR is executed (Pro*COBOL Programmer's Guide 10.2, 10-18).
    assert!(registry().retired.contains_key("USQ027"));
    // A name longer than its buffer: the URLs of the point USQ160 cover the length of a cut name.
    assert!(registry().retired.contains_key("USQ030"));
    assert_eq!(registry().retired_names["unspecified.sql.describe-name-too-long"], "USQ030");
    for p in sql_points() {
        // Each names its search record in docs/evidence/sql.md; USQ052 to USQ055 and USQ058 have their own sections there.
        let record = if p.code == "USQ052" {
            "docs/evidence/sql.md, procobol-tab-in-sql-text"
        } else if p.code == "USQ053" || p.code == "USQ054" {
            "docs/evidence/sql.md, procobol-var-length-field-byte-order"
        } else if p.code == "USQ055" || p.code == "USQ058" {
            "docs/evidence/sql.md, changes without COMMIT at DISCONNECT, CONNECT RESET and the end of a run"
        } else if p.code == "USQ160" || p.code == "USQ161" {
            "docs/evidence/sql.md, Pro*COBOL: the name cut of Method 4 and DESCRIBE above WITH MAX"
        } else {
            "docs/evidence/sql.md, points of EXEC SQL"
        };
        assert!(p.searched.contains(record), "{}: {}", p.code, p.searched);
        let measurable = p.allowed_sources() == ["oracle-free"];
        assert_eq!(measurable, p.scope == "ORACLE", "{}", p.code);
    }
}

/// No point of EXEC SQL but USQ006 to USQ008, USQ051, USQ052, USQ054, USQ055 to USQ059, USQ060 to USQ062, USQ063, USQ064, USQ067, USQ068, USQ072, USQ074, USQ075, USQ076, USQ077, USQ079, USQ080, USQ094 to USQ099, USQ101, USQ103, USQ113, USQ115, USQ118 to USQ122, USQ124 to USQ129, USQ133, USQ134 and USQ135 to USQ145 (below) has values yet, so no level accepts one:
/// refuse is the default, measured has no source (SQL, MF, IBM) or no measured value (ORACLE), and
/// unguaranteed no choice.
#[test]
fn sql_points_are_refused_at_every_level() {
    for p in sql_points().into_iter().filter(|p| !["USQ006", "USQ007", "USQ008", "USQ051", "USQ052", "USQ054", "USQ055", "USQ056", "USQ057", "USQ058", "USQ059", "USQ060", "USQ061", "USQ062", "USQ063", "USQ064", "USQ067", "USQ068", "USQ072", "USQ074", "USQ075", "USQ076", "USQ077", "USQ079", "USQ080", "USQ086", "USQ094", "USQ095", "USQ096", "USQ097", "USQ098", "USQ099", "USQ101", "USQ103", "USQ113", "USQ115", "USQ118", "USQ119", "USQ120", "USQ121", "USQ122", "USQ124", "USQ125", "USQ126", "USQ127", "USQ128", "USQ129", "USQ133", "USQ134", "USQ135", "USQ136", "USQ137", "USQ138", "USQ139", "USQ140", "USQ141", "USQ142", "USQ143", "USQ144", "USQ145", "USQ160", "USQ161"].contains(&p.code.as_str())) {
        assert!(p.values.is_empty() && p.levels().is_empty(), "{}", p.code);
        let why = |argument: Option<&str>| match registry().decide(&p.code, &argument.map(policy).unwrap_or_default()) {
            Decision::Refuse(r) => {
                assert!(r.text.starts_with(&format!("{} {}, {}: ", p.code, p.name, p.class)), "{}", r.text);
                assert!(r.text.ends_with("; no level accepts it"), "{}", r.text);
                r.why
            }
            Decision::Accept { .. } => panic!("{} is accepted", p.code),
        };
        assert_eq!(why(None), Why::Refused, "{}", p.code);
        let measured = if p.scope == "ORACLE" { Why::NotMeasured } else { Why::NoSource };
        assert_eq!(why(Some("USQ=measured")), measured, "{}", p.code);
        assert_eq!(why(Some(Level::Unguaranteed.name())), Why::NoChoice, "{}", p.code);
    }
}

/// USQ006 to USQ008: LOB OPEN of a BFILE or a LOB which is open already, and READ or LOAD FROM FILE of
/// a BFILE which its locator did not open, which the Pro*COBOL Programmer's Guide 10.2 (13-14, 13-16)
/// does not settle. Refused by default; `measured` takes what Oracle Database Free 23.26.4 does (no
/// error, ORA-22293, ORA-22289), with a notice which names it; `unguaranteed` has no choice. The places
/// are tested in crates/cobaltite-interp/tests/sql/cases.rs (`lob_points_no_manual_settles`, interpreter
/// and Java) and apps/cobaltite-cli/tests/oracle.rs (`lob_points_measured_usq006_usq007_usq008`).
/// The same for USQ060 to USQ062 (T0508): COPY or LOAD FROM FILE of more than 0 into a LOB opened READ
/// ONLY or a row not locked (13-5, 13-15), ORA-22294 and ORA-22920 (`lob_read_only_and_unlocked` in
/// cases.rs, `lob_points_measured_usq060_usq061` in oracle.rs).
#[test]
fn lob_points_measured_on_oracle_free_13_14_13_16() {
    for (code, value) in [("USQ006", "no-error"), ("USQ007", "ora-22293"), ("USQ008", "ora-22289"), ("USQ060", "ora-22294"), ("USQ061", "ora-22920"), ("USQ062", "ora-24823")] {
        match registry().decide(code, &Policy::default()) {
            Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
            d => panic!("{code} is accepted by default: {d:?}"),
        }
        match registry().decide(code, &policy(&format!("{code}=measured"))) {
            Decision::Accept { value: v, notice } => {
                assert_eq!(v, value);
                assert!(notice.text.ends_with(&format!(": the value {value} measured on Oracle Database Free 23.26.4 is used")), "{}", notice.text);
            }
            d => panic!("{code} is not accepted at measured: {d:?}"),
        }
        match registry().decide(code, &policy("USQ=unguaranteed")) {
            Decision::Refuse(r) => assert_eq!(r.why, Why::NoChoice, "{}", r.text),
            d => panic!("{code} is accepted at unguaranteed: {d:?}"),
        }
    }
}

/// USQ051: a value longer than an element of a host table of CHARF, which a block gives it (Pro*COBOL
/// Programmer's Guide 19c, 6.1.3.2 GUID-EDB24807; OCI Programmer's Guide 19c, GUID-2A4C92CD). Refused
/// by default; `measured` takes what Oracle Database Free 23.26.4 does, "oracle", with a notice which
/// names it; `unguaranteed` has no choice. The places are tested in apps/cobaltite-cli/tests/oracle.rs
/// (`a_longer_value_for_a_charf_table_in_a_block_usq051`) and oracle_sjis.rs.
#[test]
fn a_longer_value_for_a_charf_table_in_a_block_guid_edb24807() {
    match registry().decide("USQ051", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ051 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ051", &policy("USQ051=measured")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "oracle");
            assert!(notice.text.contains("Oracle Database Free") && notice.text.contains("23.26.4"), "{}", notice.text);
        }
        d => panic!("USQ051 is not accepted at measured: {d:?}"),
    }
    match registry().decide("USQ051", &policy("USQ051=unguaranteed")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoChoice, "{}", r.text),
        d => panic!("USQ051 is accepted at unguaranteed: {d:?}"),
    }
}

/// USQ120: the warning of the compilation, ORA-24344, at another statement than the static CREATE of a procedure, function, package or
/// package body, for which SQLWARN5 is (Pro*COBOL Programmer's Guide 10.2, 8-9). Refused by default; `measured` sets the flag, as at
/// those, with a notice which names the database; `unguaranteed` has no choice. The places are tested in
/// apps/cobaltite-cli/tests/oracle.rs (`the_units_of_plsql_which_a_program_makes_6_15_8_9`).
#[test]
fn the_warning_of_the_compilation_at_other_statements_8_9() {
    match registry().decide("USQ120", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ120 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ120", &policy("USQ120=measured")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "sqlwarn5");
            assert!(notice.text.contains("Oracle Database Free") && notice.text.contains("23.26.4"), "{}", notice.text);
        }
        d => panic!("USQ120 is not accepted at measured: {d:?}"),
    }
    match registry().decide("USQ120", &policy("USQ120=unguaranteed")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoChoice, "{}", r.text),
        d => panic!("USQ120 is accepted at unguaranteed: {d:?}"),
    }
}

/// USQ122: a second EXECUTE of a data definition statement which PREPARE executed (Pro*COBOL Programmer's Guide 10.2, 9-4), or the first
/// one after COMMIT or ROLLBACK with MODE=ANSI (9-10). Refused by default; `measured` does nothing, with a notice which names the database; `unguaranteed` has no choice. The place is tested in
/// apps/cobaltite-cli/tests/oracle.rs (`statements_of_pro_cobol`, PST-187, PST-201, PST-210 and PST-220).
#[test]
fn a_data_definition_statement_executed_again_9_4() {
    for (policy, why) in [(Policy::default(), Why::Refused), (policy("USQ122=unguaranteed"), Why::NoChoice)] {
        match registry().decide("USQ122", &policy) {
            Decision::Refuse(r) => assert_eq!(r.why, why, "{}", r.text),
            d => panic!("USQ122 is accepted: {d:?}"),
        }
    }
    match registry().decide("USQ122", &policy("USQ122=measured")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "nothing");
            assert!(notice.text.contains("Oracle Database Free") && notice.text.contains("23.26.4"), "{}", notice.text);
        }
        d => panic!("USQ122 is not accepted at measured: {d:?}"),
    }
}

/// USQ126: a statement of Pro*COBOL at another connection than that of its PREPARE (Pro*COBOL Programmer's Guide 10.2, 3-6, 9-21),
/// USQ127: one executed after COMMIT with MODE=ANSI without another PREPARE (9-10), USQ129: one executed again with
/// RELEASE_CURSOR=YES (9-4, C-8), USQ133: EXECUTE of a query (9-3, 9-6),
/// and USQ134: EXECUTE with tables and single items in USING (9-11, E-30). Refused by default and with `measured`, as what the
/// database does tells nothing of SQLLIB; `unguaranteed` runs it with a warning. The places are tested in
/// apps/cobaltite-cli/tests/oracle.rs (`statements_of_pro_cobol`, PST-280 on) and crates/cobaltite-interp/tests/sql/cases.rs.
#[test]
fn a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10() {
    for (code, wanted) in [("USQ126", "there"), ("USQ127", "executed"), ("USQ129", "executed"), ("USQ133", "discarded"), ("USQ134", "first-elements")] {
        for (policy, why) in [(Policy::default(), Why::Refused), (policy(&format!("{code}=measured")), Why::NotMeasured)] {
            match registry().decide(code, &policy) {
                Decision::Refuse(r) => {
                    assert_eq!(r.why, why, "{}", r.text);
                    assert!(r.text.ends_with(&format!("--unspecified {code}=<level> accepts it with unguaranteed")), "{}", r.text);
                }
                d => panic!("{code} is accepted: {d:?}"),
            }
        }
        match registry().decide(code, &policy(&format!("{code}=unguaranteed"))) {
            Decision::Accept { value, notice } => {
                assert_eq!(value, wanted);
                assert!(notice.text.contains("which no manual guarantees"), "{}", notice.text);
            }
            d => panic!("{code} is not accepted at unguaranteed: {d:?}"),
        }
    }
}

/// USQ144, COBSQL and an item with a number of bytes, as COMP (4) (fcx1742952535182, wsr1742952511382), and USQ145, such an item at the start of a
/// buffer of CALL "SQLADR" (19c, F.1.2, GUID-5EBBE48C). Refused by default and with `measured`, as the precompiler decides; `unguaranteed` leaves
/// the item as it is. The places are tested in apps/cobaltite-cli/tests/usage_bytes.rs.
#[test]
fn items_with_a_number_of_bytes_wsr1742952511382_guid_5ebbe48c() {
    for (code, wanted) in [("USQ144", "big-endian"), ("USQ145", "machine-order")] {
        for (policy, why) in [(Policy::default(), Why::Refused), (policy(&format!("{code}=measured")), Why::NoSource)] {
            match registry().decide(code, &policy) {
                Decision::Refuse(r) => assert_eq!(r.why, why, "{}", r.text),
                d => panic!("{code} is accepted: {d:?}"),
            }
        }
        match registry().decide(code, &policy(&format!("{code}=unguaranteed"))) {
            Decision::Accept { value, .. } => assert_eq!(value, wanted),
            d => panic!("{code}: {d:?}"),
        }
    }
}

/// Pro*COBOL: USQ137, a group in INTO of RETURNING, in VALUES of MERGE and in a block (Programmer's Guide 10.2, 4-17; PCB-00204), USQ138,
/// the SQLCA of a statement whose FOR is 0 (7-13), USQ139, one table of indicators for a table of groups (7-16), and USQ140, an entry which
/// goes on in a COPY without a definition (26, 2.2.8, GUID-0499C071), and USQ141, COMP5=YES for a binary item with such an entry (A96113-04, 2-2). Refused by default and with
/// `measured`, as SQLLIB or the precompiler decides; `unguaranteed` goes on with a warning. The places are tested in
/// crates/cobaltite-interp/tests/sql/cases.rs (`groups_outside_select_and_insert_usq137`, `for_of_zero_in_pro_cobol_usq138`,
/// `one_indicator_table_for_a_table_of_groups_usq139`); those of USQ140 and USQ141 in the rows PHC- of apps/cobaltite-cli/tests/source_cases.rs.
#[test]
fn groups_and_for_of_pro_cobol_4_17_7_13_7_16() {
    for (code, wanted, says) in [("USQ137", "items", "the group stands for its items"), ("USQ138", "success-of-no-rows", "SQLSTATE 00000"), ("USQ139", "each-column", "all are sent as NULL"), ("USQ140", "whole-entry", "as the compiler sees it"), ("USQ141", "comp-5", "the USAGE stands in the text")] {
        for (policy, why) in [(Policy::default(), Why::Refused), (policy(&format!("{code}=measured")), Why::NotMeasured)] {
            match registry().decide(code, &policy) {
                Decision::Refuse(r) => {
                    assert_eq!(r.why, why, "{}", r.text);
                    assert!(r.text.ends_with(&format!("--unspecified {code}=<level> accepts it with unguaranteed")), "{}", r.text);
                }
                d => panic!("{code} is accepted: {d:?}"),
            }
        }
        match registry().decide(code, &policy(&format!("{code}=unguaranteed"))) {
            Decision::Accept { value, notice } => {
                assert_eq!(value, wanted);
                assert!(notice.text.contains("which no manual guarantees") && notice.text.contains(says), "{}", notice.text);
            }
            d => panic!("{code} is not accepted at unguaranteed: {d:?}"),
        }
    }
}

/// USQ068: a value which a block gives a national bind variable (PIC N), longer than the bind of the client,
/// in any character set (OCI Programmer's Guide 19c, GUID-2A4C92CD; T0535). Refused by default; `measured`
/// takes what Oracle Database Free 23.26.4 does, "oracle" (the value cut without an error), with a notice
/// which names it; `unguaranteed` has no choice. The place is tested in apps/cobaltite-cli/tests/oracle.rs
/// (`a_national_bind_cut_usq068_with_the_database_t0535`).
#[test]
fn a_national_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd() {
    match registry().decide("USQ068", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ068 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ068", &policy("USQ068=measured")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "oracle");
            assert!(notice.text.contains("Oracle Database Free") && notice.text.contains("23.26.4"), "{}", notice.text);
        }
        d => panic!("USQ068 is not accepted at measured: {d:?}"),
    }
    match registry().decide("USQ068", &policy("USQ068=unguaranteed")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoChoice, "{}", r.text),
        d => panic!("USQ068 is accepted at unguaranteed: {d:?}"),
    }
}

/// UPL001: the length of a parameter OUT or IN OUT of CHAR of a subprogram of PL/SQL whose argument is a text of another type (PL/SQL Language
/// Reference 19, ch. 13, "Formal Parameter Declaration"; docs/evidence/plsql.md, plsql-char-parameters). Refused by default; `measured` takes what
/// Oracle Database Free 23.26.4 does, that of the argument, with a notice which names it; `unguaranteed` has no choice. The place is
/// tested in crates/cobaltite-interp/tests/sql/cases.rs (`a_char_out_parameter_of_another_type_in_the_guide`).
#[test]
fn the_length_of_a_char_parameter_out() {
    match registry().decide("UPL001", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("UPL001 is accepted by default: {d:?}"),
    }
    match registry().decide("UPL001", &policy("UPL001=measured")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "of-argument");
            assert!(notice.text.contains("Oracle Database Free") && notice.text.contains("23.26.4"), "{}", notice.text);
        }
        d => panic!("UPL001 is not accepted at measured: {d:?}"),
    }
    match registry().decide("UPL001", &policy("UPL001=unguaranteed")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoChoice, "{}", r.text),
        d => panic!("UPL001 is accepted at unguaranteed: {d:?}"),
    }
}

/// UPL002: a variable of INTO after a SELECT or FETCH which raised an exception, or a DML statement of no row (PL/SQL Language Reference 23, 7-2, which calls
/// it undefined). Refused by default; `measured` takes what Oracle Database Free 23.26.4 leaves there; `unguaranteed` has no choice. The places are
/// tested in crates/cobaltite-plsql/tests/sessions.rs and crates/cobaltite-interp/tests/sql/cases.rs.
#[test]
fn variables_of_into_undefined_7_2_upl002() {
    match registry().decide("UPL002", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("UPL002 is accepted by default: {d:?}"),
    }
    match registry().decide("UPL002", &policy("UPL002=measured")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "as-left");
            assert!(notice.text.contains("Oracle Database Free") && notice.text.contains("23.26.4"), "{}", notice.text);
        }
        d => panic!("UPL002 is not accepted at measured: {d:?}"),
    }
    match registry().decide("UPL002", &policy("UPL002=unguaranteed")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoChoice, "{}", r.text),
        d => panic!("UPL002 is accepted at unguaranteed: {d:?}"),
    }
}

/// UPL003: a CALL whose subprogram ends with a NO_DATA_FOUND which no handler took (SQL Language Reference 19, CALL; PL/SQL Language Reference 19, 11.8).
/// Refused by default; `measured` takes it as no error, as Oracle Database Free 23.26.4 does; `unguaranteed` has no choice. The place is tested in
/// crates/cobaltite-interp/tests/sql/cases.rs.
#[test]
fn a_call_which_no_data_found_ends_upl003() {
    match registry().decide("UPL003", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("UPL003 is accepted by default: {d:?}"),
    }
    match registry().decide("UPL003", &policy("UPL003=measured")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "no-error");
            assert!(notice.text.contains("Oracle Database Free") && notice.text.contains("23.26.4"), "{}", notice.text);
        }
        d => panic!("UPL003 is not accepted at measured: {d:?}"),
    }
    match registry().decide("UPL003", &policy("UPL003=unguaranteed")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoChoice, "{}", r.text),
        d => panic!("UPL003 is accepted at unguaranteed: {d:?}"),
    }
}

/// UPL004: the default formats and characters of a territory which no manual gives (Database Globalization Support Guide 19, chapter 3; 2 Day
/// Developer's Guide 19, "About the NLS_TERRITORY Parameter"). Refused by default; `measured` takes those of Oracle Database Free 23.26.4;
/// `unguaranteed` has no choice. The place is tested in crates/cobaltite-interp/tests/sql/cases.rs.
#[test]
fn the_formats_of_a_territory_upl004() {
    match registry().decide("UPL004", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("UPL004 is accepted by default: {d:?}"),
    }
    match registry().decide("UPL004", &policy("UPL004=measured")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "of-territory");
            assert!(notice.text.contains("Oracle Database Free") && notice.text.contains("23.26.4"), "{}", notice.text);
        }
        d => panic!("UPL004 is not accepted at measured: {d:?}"),
    }
    match registry().decide("UPL004", &policy("UPL004=unguaranteed")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoChoice, "{}", r.text),
        d => panic!("UPL004 is accepted at unguaranteed: {d:?}"),
    }
}

/// UPL005: a host variable in USING IN OUT of EXECUTE IMMEDIATE (PL/SQL Language Reference 23, chapter 14, EXECUTE IMMEDIATE Statement). Refused by
/// default; `measured` leaves it the old value, as Oracle Database Free 23.26.4 does; `unguaranteed` gives it the new one of the manual. The place is
/// tested in crates/cobaltite-interp/tests/sql/cases.rs.
#[test]
fn a_host_variable_in_using_in_out_upl005() {
    match registry().decide("UPL005", &Policy::default()) {
        Decision::Refuse(r) => assert!(r.why == Why::Refused && r.text.ends_with("accepts it with measured or unguaranteed"), "{}", r.text),
        d => panic!("UPL005 is accepted by default: {d:?}"),
    }
    match registry().decide("UPL005", &policy("UPL005=measured")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "old");
            assert!(notice.text.contains("Oracle Database Free") && notice.text.contains("23.26.4"), "{}", notice.text);
        }
        d => panic!("UPL005 is not accepted at measured: {d:?}"),
    }
    match registry().decide("UPL005", &policy("UPL005=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "new");
            assert!(notice.text.contains("new is used, which no manual guarantees") && notice.text.contains("EXECUTE IMMEDIATE Statement"), "{}", notice.text);
        }
        d => panic!("UPL005 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ056: a value which a block gives a text bind variable, longer than the bind of the client, with
/// NLS_LANG in another character set than the database (OCI Programmer's Guide 19c, GUID-2A4C92CD).
/// Refused by default; `measured` takes what Oracle Database Free 23.26.4 does, "oracle" (the value
/// cut without an error), with a notice which names it; `unguaranteed` has no choice. The place is
/// tested in crates/cobaltite-interp/tests/sql/cases.rs (`a_text_bind_cut_usq056`) and
/// apps/cobaltite-cli/tests/oracle.rs (`a_text_bind_cut_by_the_interpreter_usq056`).
#[test]
fn a_text_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd() {
    match registry().decide("USQ056", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ056 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ056", &policy("USQ056=measured")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "oracle");
            assert!(notice.text.contains("Oracle Database Free") && notice.text.contains("23.26.4"), "{}", notice.text);
        }
        d => panic!("USQ056 is not accepted at measured: {d:?}"),
    }
    match registry().decide("USQ056", &policy("USQ056=unguaranteed")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoChoice, "{}", r.text),
        d => panic!("USQ056 is accepted at unguaranteed: {d:?}"),
    }
}

/// USQ052: a tab of EXEC SQL of Pro*COBOL in a literal, or with another stop than that of 8 columns of Micro Focus
/// (Pro*COBOL Programmer's Guide, Coding Areas GUID-776F3ADD, FORMAT GUID-B054DAC4; HRCDRHCDIRCE). Refused by default;
/// `measured` has no source (scope SQL); `unguaranteed` takes the tab stops of the compiler, with a notice. The place is
/// tested in apps/cobaltite-cli/tests/input.rs.
#[test]
fn a_tab_in_a_line_of_exec_sql_guid_776f3add() {
    match registry().decide("USQ052", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ052 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ052", &policy("USQ052=measured")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
        d => panic!("USQ052 is accepted at measured: {d:?}"),
    }
    match registry().decide("USQ052", &policy("USQ052=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "compiler-tab-stops");
            assert!(notice.text.contains("GUID-776F3ADD") && notice.text.contains("SOURCETABSTOP"), "{}", notice.text);
        }
        d => panic!("USQ052 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ054: a group host variable of EXEC SQL VAR ... IS VARCHAR and the like which is not a binary length item of
/// the bytes of the length field in the order of the machine followed by the text (Pro*COBOL Programmer's Guide
/// 19c, 4.1.2.11 GUID-98DB158D, 4.1.2.19 GUID-967EC0BE). Refused by default and at `measured` (no source for the
/// precompiler); `unguaranteed` takes the group as its bytes, with a notice. The places are tested in
/// crates/cobaltite-interp/tests/sql/cases.rs (`var_group_of_another_shape_usq054`, interpreter and Java).
#[test]
fn var_group_of_another_shape_guid_98db158d() {
    match registry().decide("USQ054", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ054 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ054", &policy("USQ054=measured")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
        d => panic!("USQ054 is accepted at measured: {d:?}"),
    }
    match registry().decide("USQ054", &policy("USQ054=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "raw-bytes");
            assert!(notice.text.contains("raw-bytes is used, which no manual guarantees"), "{}", notice.text);
        }
        d => panic!("USQ054 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ055: the end of a run of OpenESQL through ODBC with changes which no COMMIT or ROLLBACK ended,
/// which no page of OpenESQL settles (INIT ibk1742952485065 only for an abnormal end; Database
/// Connections nbj1742952474252). Refused by default; `measured` has no source (scope MF);
/// `unguaranteed` takes the rollback, with a notice. The place is tested with a database in
/// crates/cobaltite-interp/tests/sql/cases.rs.
#[test]
fn a_run_of_openesql_which_ends_in_a_transaction_ibk1742952485065() {
    match registry().decide("USQ055", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ055 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ055", &policy("USQ055=measured")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
        d => panic!("USQ055 is accepted at measured: {d:?}"),
    }
    match registry().decide("USQ055", &policy("USQ055=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "rollback");
            assert!(notice.text.contains("ibk1742952485065") && notice.text.contains("sbt1742952477048"), "{}", notice.text);
        }
        d => panic!("USQ055 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ058 and USQ059 of OpenESQL through ODBC: DISCONNECT or CONNECT RESET of a connection with
/// changes which no COMMIT or ROLLBACK ended, of which neither CONNECT (bcj1764777205979) nor
/// DISCONNECT (iij1742952484981) speaks, and the text of SQLERRMC after -19701 or -19702, for which
/// the page gives two each (hqm1742952528237). Refused by default; `measured` has no source (scope
/// MF); `unguaranteed` takes the rollback and the text of the case, with a notice. The places are
/// tested in crates/cobaltite-interp/tests/sql/cases.rs.
#[test]
fn connect_reset_and_connection_texts_of_openesql_bcj1764777205979_hqm1742952528237() {
    for (code, value, page) in [("USQ058", "rollback", "iij1742952484981"), ("USQ059", "by-statement", "hqm1742952528237")] {
        match registry().decide(code, &Policy::default()) {
            Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
            d => panic!("{code} is accepted by default: {d:?}"),
        }
        match registry().decide(code, &policy(&format!("{code}=measured"))) {
            Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
            d => panic!("{code} is accepted at measured: {d:?}"),
        }
        match registry().decide(code, &policy(&format!("{code}=unguaranteed"))) {
            Decision::Accept { value: v, notice } => {
                assert_eq!(v, value);
                assert!(notice.text.contains(page), "{}", notice.text);
                // Which changes are not saved without COMMIT, though not by which statement.
                assert!(code != "USQ058" || notice.text.contains("sbt1742952477048"), "{}", notice.text);
            }
            d => panic!("{code} is not accepted at unguaranteed: {d:?}"),
        }
    }
}

/// USQ063 and USQ064 of dynamic SQL of OpenESQL through ODBC (ledger T0510), and USQ074 and USQ075 of
/// DESCRIBE (ledger T0529: SQLTYPE and SQLLEN which HRDBRHESQL18 and BKDBDBDATAS022 leave open, and the
/// default of a date column, HRDBRHESQL0C, GUID-D9FDAD96, GUID-158F8CE2): EXECUTE of a prepared
/// statement which returns a result set, which the pages say cannot be executed so (EXECUTE,
/// xhp1742952515067), and a text or USING with what the pages say it cannot have (PREPARE,
/// jmt1742952515913). Refused by default; `measured` has no source (scope MF); `unguaranteed`
/// discards the result set as EXECUTE IMMEDIATE does (ezh1742952515167), and sends the text as it is
/// written, with a notice. The places are tested in crates/cobaltite-interp/tests/sql/cases.rs.
#[test]
fn dynamic_sql_of_openesql_xhp1742952515067_jmt1742952515913() {
    for (code, value, page) in [("USQ063", "discarded", "ezh1742952515167"), ("USQ064", "as-written", "the driver"), ("USQ074", "by-name", "ESQL-BIGINT 492"), ("USQ075", "records", "GUID-D9FDAD96")] {
        match registry().decide(code, &Policy::default()) {
            Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
            d => panic!("{code} is accepted by default: {d:?}"),
        }
        match registry().decide(code, &policy(&format!("{code}=measured"))) {
            Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
            d => panic!("{code} is accepted at measured: {d:?}"),
        }
        match registry().decide(code, &policy(&format!("{code}=unguaranteed"))) {
            Decision::Accept { value: v, notice } => {
                assert_eq!(v, value);
                assert!(notice.text.contains(page), "{}", notice.text);
            }
            d => panic!("{code} is not accepted at unguaranteed: {d:?}"),
        }
    }
}

/// USQ057: SQLERRD(1), (2), (4) and (6) of Pro*COBOL, of which every guide says "This field is reserved for future
/// use" (Pro*COBOL Programmer's Guide 19 and 23, 8.3.4.5, p. 8-9; ja GUID-FC85E714). Refused by default; `measured`
/// has no source (scope SQL: the precompiler is none, user 2026-12-25); `unguaranteed` takes 0, with a notice. The
/// places are tested in crates/cobaltite-interp/tests/sql/cases.rs (`sqlerrd_reserved_for_future_use_usq057`,
/// interpreter and Java).
#[test]
fn sqlerrd_reserved_for_future_use_guid_fc85e714() {
    match registry().decide("USQ057", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ057 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ057", &policy("USQ057=measured")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
        d => panic!("USQ057 is accepted at measured: {d:?}"),
    }
    match registry().decide("USQ057", &policy("USQ057=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "zero");
            assert!(notice.text.contains("8.3.4.5"), "{}", notice.text);
        }
        d => panic!("USQ057 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ118: SQLERRD(3) of Pro*COBOL after a statement which failed, which the guide calls undefined, and USQ119: after CALL,
/// CREATE MATERIALIZED VIEW ... AS SELECT and EXPLAIN PLAN, of whose rows it says nothing (Pro*COBOL Programmer's Guide 10.2, 8-9). Refused
/// by default and at `measured`, which has no source; `unguaranteed` takes 0. The places are tested in
/// crates/cobaltite-interp/tests/sql/cases.rs (`rows_processed_after_a_failure_are_undefined_8_9_usq118` and the next).
#[test]
fn sqlerrd3_not_known_usq118_usq119() {
    for code in ["USQ118", "USQ119"] {
        for (level, why) in [("refuse", Why::Refused), ("measured", Why::NoSource)] {
            match registry().decide(code, &policy(&format!("{code}={level}"))) {
                Decision::Refuse(r) => assert_eq!(r.why, why, "{}", r.text),
                d => panic!("{code} is accepted at {level}: {d:?}"),
            }
        }
        match registry().decide(code, &policy(&format!("{code}=unguaranteed"))) {
            Decision::Accept { value, .. } => assert_eq!(value, "zero"),
            d => panic!("{code} is not accepted at unguaranteed: {d:?}"),
        }
    }
}

/// USQ067 (ledger T0522): a statement which needs a session after COMMIT or ROLLBACK ... RELEASE, which logs off
/// (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12), and before CONNECT: a program must log on before it queries or
/// changes data (3-1), but no page says what such a statement gives. Refused by default; `measured` has no source
/// (scope SQL, SQLLIB); `unguaranteed` takes ORA-01012, whose cause in Oracle Database Error Messages (8.0.5 15-73,
/// 19 and 21 72-15) is a call without a logon, with a notice. The places are tested in
/// crates/cobaltite-interp/tests/sql/cases.rs (`statements_after_release_3_11_3_12`) and apps/cobaltite-cli/tests/oracle.rs.
#[test]
fn statement_after_release_3_1_3_11_3_12() {
    match registry().decide("USQ067", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ067 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ067", &policy("USQ067=measured")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
        d => panic!("USQ067 is accepted at measured: {d:?}"),
    }
    match registry().decide("USQ067", &policy("USQ067=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "ora-01012");
            assert!(notice.text.contains("ORA-01012 \"not logged on\""), "{}", notice.text);
        }
        d => panic!("USQ067 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ077 (ledger T0552): FETCH of a cursor of Pro*COBOL which is not open, and CLOSE of one never opened. A program
/// cannot fetch from a closed cursor (Pro*COBOL Programmer's Guide 10.2, 5-11, E-10), but no page says what such a FETCH
/// gives; SQL-02114 settles CLOSE of a closed cursor only (Error Messages 19, 154-2). Refused by default; `measured` has no
/// source (scope SQL, SQLLIB); `unguaranteed` takes ORA-01001 "invalid cursor" (Oracle Database Error Messages 19 72-13,
/// 21 72-14) for a FETCH with the database, with a notice. The places are tested in crates/cobaltite-interp/tests/sql/cases.rs
/// (`statements_on_a_closed_cursor_usq077_5_11_e_10`) and apps/cobaltite-cli/tests/oracle.rs.
#[test]
fn closed_cursor_statement_5_11_e_10() {
    match registry().decide("USQ077", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ077 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ077", &policy("USQ077=measured")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
        d => panic!("USQ077 is accepted at measured: {d:?}"),
    }
    match registry().decide("USQ077", &policy("USQ077=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "ora-01001");
            assert!(notice.text.contains("ORA-01001 \"invalid cursor\""), "{}", notice.text);
        }
        d => panic!("USQ077 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ124, GET DESCRIPTOR VALUE above WITH MAX: SQL-02147 (Database Error Messages 19, 154-7) or "no data found", as above COUNT (Pro*COBOL
/// Programmer's Guide 10.2, 10-11); USQ125, a host variable for two place-holders to which a block gives different values (9-22). Refused by
/// default; `measured` has no source (scope SQL, SQLLIB); `unguaranteed` takes a value with a notice. The places are tested in
/// crates/cobaltite-interp/tests/sql/cases.rs (`errors_of_descriptors_sql_02145_to_02150`) and by the programs PST-254, PST-262 to PST-267 and PST-272, PST-273, PST-275, PST-277, PST-278
/// of design/cases/procobol-statements.tsv.
#[test]
fn descriptor_above_max_10_11_and_host_variable_for_two_place_holders_9_22() {
    for (code, taken, says) in [("USQ124", "no-data-found", "SQL-02147"), ("USQ125", "last-written", "the last place-holder in the text")] {
        for (level, expected) in [("refuse", Why::Refused), ("measured", Why::NoSource)] {
            match registry().decide(code, &policy(&format!("{code}={level}"))) {
                Decision::Refuse(r) => assert_eq!(r.why, expected, "{}", r.text),
                d => panic!("{code} is accepted at {level}: {d:?}"),
            }
        }
        match registry().decide(code, &policy(&format!("{code}=unguaranteed"))) {
            Decision::Accept { value, notice } => assert!(value == taken && notice.text.contains(says), "{}", notice.text),
            d => panic!("{code} is not accepted at unguaranteed: {d:?}"),
        }
    }
}

/// USQ135, the digits of the fraction which a record of OpenESQL gets, "right justified when returned from a SELECT or FETCH statement"
/// (rkz1742952528124 of Visual COBOL 12.0): refused by default; `measured` has no source (scope MF); `unguaranteed` takes the digits which
/// the value has, with a notice. USQ136, the sign of -TZ-MIN (iht1742952544101): the same, with the sign of the hour.
/// The places are tested in crates/cobaltite-interp/tests/sql/cases.rs
/// (`fractions_and_offsets_of_records_usq135_usq136_rkz1742952528124_iht1742952544101`).
#[test]
fn fraction_and_offset_of_a_record_rkz1742952528124_iht1742952544101() {
    for (code, taken, says) in [("USQ135", "digits-of-the-value", "the digits which the value has"), ("USQ136", "sign-of-the-hour", "SQL_SS_TIMESTAMPOFFSET_STRUCT")] {
        for (level, expected) in [("refuse", Why::Refused), ("measured", Why::NoSource)] {
            match registry().decide(code, &policy(&format!("{code}={level}"))) {
                Decision::Refuse(r) => assert_eq!(r.why, expected, "{}", r.text),
                d => panic!("{code} is accepted at {level}: {d:?}"),
            }
        }
        match registry().decide(code, &policy(&format!("{code}=unguaranteed"))) {
            Decision::Accept { value, notice } => assert!(value == taken && notice.text.contains(says), "{}", notice.text),
            d => panic!("{code} is not accepted at unguaranteed: {d:?}"),
        }
    }
}

/// USQ091 and USQ092 of OpenESQL (ledger T0624): SET of a host variable to OPTION, of which the page (dvh1742952516867 of
/// Visual COBOL 12.0) does not say what the host variable gets, and GET DIAGNOSTICS where its page (ykl1742952515265) does
/// not say what it gives. They have no value, so every level refuses them. The places are tested in cobaltite-interp
/// (`set_host_variable_to_option_through_odbc_dvh1742952516867`,
/// `get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`,
/// `get_diagnostics_through_odbc_ykl1742952515265`).
#[test]
fn set_option_and_get_diagnostics_of_openesql_dvh1742952516867_ykl1742952515265() {
    for (code, page) in [("USQ091", "dvh1742952516867"), ("USQ092", "ykl1742952515265")] {
        for (argument, why) in [(None, Why::Refused), (Some("measured"), Why::NoSource), (Some("unguaranteed"), Why::NoChoice)] {
            let p = argument.map(|a| policy(&format!("{code}={a}"))).unwrap_or_default();
            match registry().decide(code, &p) {
                Decision::Refuse(r) => {
                    assert_eq!(r.why, why, "{code} {argument:?}: {}", r.text);
                    assert!(r.text.contains(page), "{}", r.text);
                }
                d => panic!("{code} is accepted at {argument:?}: {d:?}"),
            }
        }
    }
}

/// USQ094 of OpenESQL (ledger T0624): the message of GET DIAGNOSTICS for a statement which ended well, which its page
/// (ykl1742952515265 of Visual COBOL 12.0) reads in its example and does not give. Refused by default; `measured` has no source
/// (scope MF); `unguaranteed` takes spaces, with a notice. The place is tested in cobaltite-interp
/// (`get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`).
#[test]
fn message_of_get_diagnostics_after_success_ykl1742952515265() {
    for (policy, why) in [(Policy::default(), Why::Refused), (policy("USQ094=measured"), Why::NoSource)] {
        match registry().decide("USQ094", &policy) {
            Decision::Refuse(r) => {
                assert_eq!(r.why, why, "{}", r.text);
                assert!(r.text.contains("ykl1742952515265"), "{}", r.text);
            }
            d => panic!("USQ094 is accepted: {d:?}"),
        }
    }
    match registry().decide("USQ094", &policy("USQ094=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "spaces");
            assert!(notice.text.contains("rzl1742952189757"), "{}", notice.text);
        }
        d => panic!("USQ094 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ095 (ledger T0632): an indicator of Oracle dynamic SQL Method 4 which is a number but no 2-byte binary, as SEL-DI PIC
/// S9(9) COMP of the example "Declare the SQLDAs" (Pro*COBOL Programmer's Guide 10.2, 11-18), against 5-3 and Figure 11-1
/// (11-4). Refused by default; `measured` has no source, as SQLLIB reads and writes it (scope SQL); `unguaranteed` takes the
/// 2 bytes at the address, with a notice which tells what a NULL is then. The place is tested in cobaltite-interp
/// (`oracle_method_4_indicators_of_other_sizes_usq095_11_18`).
#[test]
fn method_4_indicators_which_are_not_2_bytes_11_18() {
    for (policy, why) in [(Policy::default(), Why::Refused), (policy("USQ095=measured"), Why::NoSource)] {
        match registry().decide("USQ095", &policy) {
            Decision::Refuse(r) => {
                assert_eq!(r.why, why, "{}", r.text);
                assert!(r.text.contains("11-18") && r.text.contains("5-3"), "{}", r.text);
            }
            d => panic!("USQ095 is accepted: {d:?}"),
        }
    }
    match registry().decide("USQ095", &policy("USQ095=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "two-bytes");
            assert!(notice.text.contains("a NULL is not -1 in the item"), "{}", notice.text);
        }
        d => panic!("USQ095 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ096 (ledger T0634): a block of PL/SQL or CALL gives a VARCHAR a value longer than its length field was before, within its
/// declared length: the program has to set the length field to the maximum (Pro*COBOL Programmer's Guide 19c, 6.1.2
/// GUID-9F511045, 6.4.3 GUID-823348E3), and no page tells what happens where it did not. Refused by default; `measured` has no
/// source, as SQLLIB decides what goes to the bind (scope SQL); `unguaranteed` takes the value whole, with a notice which
/// tells what Oracle may do instead. The places are tested in cobaltite-interp
/// (`a_varchar_of_a_block_with_a_short_length_field_usq096_6_1`).
#[test]
fn varchar_of_a_block_with_a_short_length_field_guid_9f511045() {
    for (policy, why) in [(Policy::default(), Why::Refused), (policy("USQ096=measured"), Why::NoSource)] {
        match registry().decide("USQ096", &policy) {
            Decision::Refuse(r) => {
                assert_eq!(r.why, why, "{}", r.text);
                assert!(r.text.contains("GUID-9F511045") && r.text.contains("GUID-823348E3"), "{}", r.text);
            }
            d => panic!("USQ096 is accepted: {d:?}"),
        }
    }
    match registry().decide("USQ096", &policy("USQ096=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "whole");
            assert!(notice.text.contains("Oracle may cut the value at the length field, or end the block with an error"), "{}", notice.text);
        }
        d => panic!("USQ096 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ097 (ledger T0648): Oracle puts a number into a COMP item of Pro*COBOL which its bytes hold but not its PICTURE. It writes an
/// integer at the address of the item (Pro*COBOL Programmer's Guide 10.2, 4-5, 4-31, 9-2), and TRUNC is about stores by COBOL
/// (HRCDRHCDIR73; e_tGrNvvqQi1SuyfwFUsHw), so that no page tells what the program finds. Refused by default; `measured` has no
/// source (scope SQL); `unguaranteed` stores it whole, with a notice. The places are tested in cobaltite-interp
/// (`numbers_beyond_the_picture_of_comp_usq097_4_5_4_31_9_2`).
#[test]
fn integer_beyond_the_picture_of_comp_4_5_4_31_9_2_hrcdrhcdir73() {
    for (policy, why) in [(Policy::default(), Why::Refused), (policy("USQ097=measured"), Why::NoSource)] {
        match registry().decide("USQ097", &policy) {
            Decision::Refuse(r) => {
                assert_eq!(r.why, why, "{}", r.text);
                assert!(r.text.contains("4-5") && r.text.contains("HRCDRHCDIR73"), "{}", r.text);
            }
            d => panic!("USQ097 is accepted: {d:?}"),
        }
    }
    match registry().decide("USQ097", &policy("USQ097=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "whole");
            assert!(notice.text.contains("a compiler may cut it to the PICTURE where the program uses it"), "{}", notice.text);
        }
        d => panic!("USQ097 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ079 of OpenESQL through ODBC (ledger T0545): which option SCROLL or OPTIMISTIC picks of several
/// which the driver supports, as DECLARE CURSOR (vrs1742952484075 of Visual COBOL 12.0) says only that
/// it is a supported one. Refused by default; `measured` has no source (scope MF); `unguaranteed` takes
/// the first of a fixed order, with a notice. The places are tested in cobaltite-interp
/// (`scrollable_cursors_through_odbc_wyi1742952484157`, SCROLL) and cobaltite-description
/// (`scroll_and_optimistic_options_through_odbc_vrs1742952484075`, OPTIMISTIC, of which psqlODBC has one).
#[test]
fn option_of_the_driver_of_openesql_vrs1742952484075() {
    for (policy, why) in [(Policy::default(), Why::Refused), (policy("USQ079=measured"), Why::NoSource)] {
        match registry().decide("USQ079", &policy) {
            Decision::Refuse(r) => {
                assert_eq!(r.why, why, "{}", r.text);
                assert!(r.text.contains("vrs1742952484075"), "{}", r.text);
            }
            d => panic!("USQ079 is accepted: {d:?}"),
        }
    }
    match registry().decide("USQ079", &policy("USQ079=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "first-supported");
            assert!(notice.text.contains("KEYSET, STATIC and DYNAMIC") && notice.text.contains("OPTCC and OPTCCVAL"), "{}", notice.text);
        }
        d => panic!("USQ079 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ080 (ledger T0575): whether COMMIT and ROLLBACK close a cursor of Pro*COBOL with MODE=ANSI14 and no CLOSE_ON_COMMIT.
/// Chapter 3 of the guide closes all explicit cursors (LNPCB-GUID-F6D78EC6, LNPCB-GUID-C323E4D2), Table 14-1
/// (LNPCB-GUID-B8F5D2F9) has CLOSE_ON_COMMIT=NO, which keeps them open (LNPCB-GUID-839B1E64). Refused by default;
/// `measured` has no source (scope SQL, SQLLIB); `unguaranteed` takes them as closed, with a notice. The places are tested
/// in crates/cobaltite-interp/tests/sql/cases.rs and apps/cobaltite-cli/tests/oracle.rs, both
/// `cursor_after_commit_with_mode_ansi14_usq080`.
#[test]
fn ansi14_close_on_commit_lnpcb_guid_f6d78ec6() {
    match registry().decide("USQ080", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ080 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ080", &policy("USQ080=measured")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
        d => panic!("USQ080 is accepted at measured: {d:?}"),
    }
    match registry().decide("USQ080", &policy("USQ080=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "closed");
            assert!(notice.text.contains("Table 14-1 and 14.8.6 have CLOSE_ON_COMMIT=NO"), "{}", notice.text);
        }
        d => panic!("USQ080 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ072 of OpenESQL through ODBC (ledger T0511): SET CONNECTION to a name of no connection, for
/// which the page gives both -19701 and -19702, each with "Connection name not found"
/// (hqm1742952528237; SET CONNECTION yfj1742952516683). Refused by default; `measured` has no source
/// (scope MF); `unguaranteed` takes -19701, with a notice. The place is tested in
/// crates/cobaltite-interp/tests/sql/cases.rs (`set_connection_through_odbc_yfj1742952516683`).
#[test]
fn set_connection_to_no_connection_of_openesql_yfj1742952516683() {
    match registry().decide("USQ072", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ072 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ072", &policy("USQ072=measured")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
        d => panic!("USQ072 is accepted at measured: {d:?}"),
    }
    match registry().decide("USQ072", &policy("USQ072=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "minus-19701");
            assert!(notice.text.contains("hqm1742952528237"), "{}", notice.text);
        }
        d => panic!("USQ072 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ076: SQLERRD(5) of Pro*COBOL, the offset of a parse error, "the character position in the SQL statement", 0 after a
/// statement without a parse error (Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7 and 8-8), where the guides leave
/// open which text the offset of the database counts in, and whether a statement which Oracle may not parse ("Statements
/// parsed by Pro*COBOL, such as CONNECT, FETCH, and COMMIT", 10.2, 8-20) sets it. Refused by default; `measured` has no
/// source (scope SQL); `unguaranteed` takes the offset of the database, and 0 where it gave none, with a notice. The
/// places are tested in crates/cobaltite-interp/tests/sql/cases.rs (`sqlerrd5_parse_error_offset_8_3_3_4_usq076`,
/// interpreter and Java) and apps/cobaltite-cli/tests/oracle.rs.
#[test]
fn parse_error_offset_8_3_3_4_usq076() {
    match registry().decide("USQ076", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ076 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ076", &policy("USQ076=measured")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
        d => panic!("USQ076 is accepted at measured: {d:?}"),
    }
    match registry().decide("USQ076", &policy("USQ076=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "database-or-zero");
            assert!(notice.text.contains("8.3.3.4"), "{}", notice.text);
        }
        d => panic!("USQ076 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ081 to USQ088 of OpenESQL through ODBC (ledger T0512): where OpenESQL cuts a value (the indicator, a character which
/// does not fit whole, SQLERRMC, another warning besides; The SQLCA Data Structure, iaf1742952518103 of Visual COBOL 12.0),
/// SELECT INTO host tables of more or fewer rows than they are for (SELECT INTO, HRDBRHESQL0T of 11.0), an error of the
/// driver for one set of the elements of host tables (PARAMARRAY, HRDBRHSQLO0V), and a double beyond COMP-1
/// (uie1742952528511). No value: refused at every level, `measured` with no source (scope MF), `unguaranteed` with no
/// choice. The places are tested in crates/cobaltite-interp/tests/sql/cases.rs (`host_tables_through_odbc_hrdbrhesql0k`,
/// `binary_columns_through_odbc_guid_54084bf1`, `floating_point_through_odbc_uie1742952528511`,
/// `texts_cut_through_odbc_iaf1742952518103`), at the default and at `unguaranteed`. So are USQ089, a FETCH into host
/// tables of fewer rows (ledger T0576), and USQ090, a host table in USING of OPEN (ホスト配列, BKDBDBHOSTU002 of Visual
/// COBOL 11.0; ledger T0580, `host_tables_in_open_of_open_esql_usq090`).
#[test]
fn openesql_cuts_and_host_tables_through_odbc_iaf1742952518103_hrdbrhesql0t() {
    for code in ["USQ081", "USQ082", "USQ083", "USQ084", "USQ087", "USQ088", "USQ089", "USQ090"] {
        for (argument, why) in [(None, Why::Refused), (Some("measured"), Why::NoSource), (Some("unguaranteed"), Why::NoChoice)] {
            let p = argument.map(|a| policy(&format!("{code}={a}"))).unwrap_or_default();
            match registry().decide(code, &p) {
                Decision::Refuse(r) => assert_eq!(r.why, why, "{code} {argument:?}: {}", r.text),
                d => panic!("{code} is accepted at {argument:?}: {d:?}"),
            }
        }
    }
    // USQ086, a SELECT INTO host tables which finds some rows fewer than the elements it is for: 0-00000 at unguaranteed;
    // refused at the default and at measured; and USQ085 is settled by the pages (retired).
    for (argument, why) in [(None, Why::Refused), (Some("measured"), Why::NoSource)] {
        let p = argument.map(|a| policy(&format!("USQ086={a}"))).unwrap_or_default();
        match registry().decide("USQ086", &p) {
            Decision::Refuse(r) => {
                assert_eq!(r.why, why, "USQ086 {argument:?}: {}", r.text);
                assert!(r.text.contains("HRDBRHESQL0T") && r.text.contains("hqm1742952528237"), "{}", r.text);
            }
            d => panic!("USQ086 is accepted at {argument:?}: {d:?}"),
        }
    }
    match registry().decide("USQ086", &policy("USQ086=unguaranteed")) {
        Decision::Accept { value, notice } => assert!(value == "0-00000" && notice.text.contains("which no manual guarantees"), "{value}: {}", notice.text),
        d => panic!("USQ086 at unguaranteed: {d:?}"),
    }
    assert!(registry().retired.get("USQ085").is_some_and(|why| why.contains("ahi1742952516498") && why.contains("HRDBRHESQL0T")));
}

/// The points of the rest of SET OPTION and GET DIAGNOSTICS of OpenESQL (ledger T0637) and of FOR (T0601): the scope of
/// SET OPTION of dates and times (USQ098) and its DEFAULT and TIME EXTERNAL (USQ099, USQ100; SET OPTION, zao1742952516965 of
/// Visual COBOL 12.0), ROW_NUMBER and COLUMN_NUMBER where there is none (USQ101; GET DIAGNOSTICS, ykl1742952515265),
/// APPLICATION or HOST which the connection string has too (USQ102; CONNECT, bcj1764777205979), and FOR of 0 or less, which
/// processes no rows (USQ103; ホスト配列, BKDBDBHOSTU002 of Visual COBOL 11.0). Refused by default; `measured` has no source
/// (scope MF); `unguaranteed` takes the value here, with a notice, or has no choice. The places are tested in
/// crates/cobaltite-interp/tests/sql/cases.rs (`set_option_in_another_source_file_zao1742952516965_usq098`,
/// `set_option_of_dates_refused_zao1742952516965_usq099_usq100`, `get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`,
/// `application_of_connect_through_odbc_zao1742952516965`, `for_of_zero_or_less_bkdbdbhostu002_usq103`).
#[test]
fn options_diagnostics_and_for_of_openesql_zao1742952516965_bkdbdbhostu002() {
    for (code, value, page) in [
        ("USQ098", Some("source-file"), "zao1742952516965"),
        ("USQ099", Some("directive"), "zao1742952516965"),
        ("USQ100", None, "lnr1742952483182"),
        ("USQ101", Some("odbc"), "ykl1742952515265"),
        ("USQ102", None, "bcj1764777205979"),
        ("USQ103", Some("100"), "BKDBDBHOSTU002"),
    ] {
        let at = |level: &str| registry().decide(code, &policy(&format!("{code}={level}")));
        for (decision, why) in [(registry().decide(code, &Policy::default()), Why::Refused), (at("measured"), Why::NoSource)] {
            match decision {
                Decision::Refuse(r) => {
                    assert_eq!(r.why, why, "{code}: {}", r.text);
                    assert!(r.text.contains(page), "{code}: {}", r.text);
                }
                d => panic!("{code} is accepted: {d:?}"),
            }
        }
        match (at("unguaranteed"), value) {
            (Decision::Accept { value, notice }, Some(expected)) => {
                assert_eq!(value, expected, "{code}");
                assert!(notice.text.contains("which no manual guarantees"), "{code}: {}", notice.text);
            }
            (Decision::Refuse(r), None) => assert_eq!(r.why, Why::NoChoice, "{code}: {}", r.text),
            (d, _) => panic!("{code} at unguaranteed: {d:?}"),
        }
    }
}

/// The point of a group of two items at level 49 whose bytes are no text (USQ110, ledger T0616), which the pages have for
/// VARCHAR and for VARBINARY (tvg1742952540748, xmk1742952487196 of Visual COBOL 12.0). No level accepts it: `measured` has no
/// source (scope MF), `unguaranteed` no choice. The place is tested in crates/cobaltite-interp/tests/sql/cases.rs
/// (`level_49_group_through_odbc_tvg1742952540748`).
#[test]
fn level_49_group_of_openesql_tvg1742952540748() {
    openesql_point_without_a_value("USQ110", "tvg1742952540748");
}

/// The point of text in such a group where the driver does not tell whether the parameter is a binary one, in dynamic SQL and with
/// ALLOWNULLCHAR (USQ113, ledger T0616; tvg1742952540748, xmk1742952487196 of Visual COBOL 12.0). Refused by default; `measured`
/// has no source (scope MF); `unguaranteed` sends it as VARCHAR, with a notice. The places are tested in
/// crates/cobaltite-interp/tests/sql/cases.rs (`level_49_text_of_unknown_type_through_odbc_usq113_xmk1742952487196`).
#[test]
fn level_49_text_of_unknown_type_of_openesql_xmk1742952487196() {
    let at = |level: &str| registry().decide("USQ113", &policy(&format!("USQ113={level}")));
    for (decision, why) in [(registry().decide("USQ113", &Policy::default()), Why::Refused), (at("measured"), Why::NoSource)] {
        match decision {
            Decision::Refuse(r) => assert!(r.why == why && r.text.contains("tvg1742952540748") && r.text.contains("xmk1742952487196"), "{}", r.text),
            d => panic!("USQ113 is accepted: {d:?}"),
        }
    }
    match at("unguaranteed") {
        Decision::Accept { value, notice } => assert!(value == "varchar" && notice.text.contains("which no manual guarantees"), "{value}: {}", notice.text),
        d => panic!("USQ113 at unguaranteed: {d:?}"),
    }
}

/// The points of T0513: INIT of a program which starts after a statement of EXEC SQL, or which has ENTRY (USQ111, INIT,
/// ibk1742952485065 of Visual COBOL 12.0), and a result set for a CALL without a cursor (USQ112, yiw1742952217328). No level
/// accepts them. The places are tested in crates/cobaltite-interp/tests/sql/cases.rs
/// (`init_in_a_later_program_usq111_ibk1742952485065`,
/// `result_sets_through_odbc_yiw1742952217328_qez1742952484255_hrdbrhesql0l`). UDI012 is retired, as a page settles it.
#[test]
fn init_and_result_sets_of_openesql_ibk1742952485065_yiw1742952217328() {
    openesql_point_without_a_value("USQ111", "ibk1742952485065");
    openesql_point_without_a_value("USQ112", "yiw1742952217328");
    assert!(registry().retired.get("UDI012").is_some_and(|why| why.contains("hqm1742952528237")));
}

/// The point of T0685: CLOSE of the cursor of a call of a function which gives other than one row for what comes back (USQ114, OPEN,
/// HRDBRHESQL0L of Visual COBOL 11.0). No level accepts it. The place is tested in crates/cobaltite-interp/tests/sql/cases.rs
/// (`close_of_a_call_with_other_than_one_row_through_odbc_usq114_hrdbrhesql0l`).
#[test]
fn close_of_a_call_of_openesql_hrdbrhesql0l() {
    openesql_point_without_a_value("USQ114", "HRDBRHESQL0L");
}

/// No level accepts `code` of OpenESQL, whose text names `page`.
fn openesql_point_without_a_value(code: &str, page: &str) {
    for (level, why) in [(None, Why::Refused), (Some("measured"), Why::NoSource), (Some("unguaranteed"), Why::NoChoice)] {
        let policy = level.map(|l| policy(&format!("{code}={l}"))).unwrap_or_default();
        match registry().decide(code, &policy) {
            Decision::Refuse(r) => assert!(r.why == why && r.text.contains(page), "{code} at {level:?}: {}", r.text),
            d => panic!("{code} is accepted at {level:?}: {d:?}"),
        }
    }
}

/// USQ121: at which statement a program of Pro*COBOL gets the error of a row, where how many rows its OPEN fetched ahead is not known
/// (Programmer's Guide 10.2, 5-13, 14-26; 26, 14.8.49). Refused by default and at `measured`; at the FETCH of the row at `unguaranteed`. The
/// place is tested in apps/cobaltite-cli/tests/oracle.rs (`rows_which_an_open_fetches_ahead_14_26_5_13_usq121`).
#[test]
fn the_error_of_a_row_fetched_ahead_5_13_14_26() {
    for (policy, why) in [(Policy::default(), Why::Refused), (policy("USQ121=measured"), Why::NoSource)] {
        match registry().decide("USQ121", &policy) {
            Decision::Refuse(r) => assert!(r.why == why && r.text.contains("fetched ahead"), "{}", r.text),
            d => panic!("USQ121 is accepted: {d:?}"),
        }
    }
    match registry().decide("USQ121", &policy("USQ121=unguaranteed")) {
        Decision::Accept { value, notice } => assert!(value == "at-the-fetch" && notice.text.contains("USQ121"), "{value}: {}", notice.text),
        d => panic!("USQ121 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ128: a DECIMAL of an SQLDA of Method 4 whose format has fewer decimals than the number. Page 11-14 of the Programmer's Guide 10.2,
/// to which 11-7 sends for the format, says that a scale rounds, 4-5 that a DECIMAL is truncated. Refused by default and at `measured`;
/// rounded at `unguaranteed`. The place is tested in crates/cobaltite-interp/tests/sql/cases.rs
/// (`a_decimal_of_an_sqlda_with_fewer_decimals_than_the_number_usq128_11_14_4_5`).
#[test]
fn a_decimal_of_an_sqlda_with_fewer_decimals_11_14_4_5() {
    for (policy, why) in [(Policy::default(), Why::Refused), (policy("USQ128=measured"), Why::NoSource)] {
        match registry().decide("USQ128", &policy) {
            Decision::Refuse(r) => assert!(r.why == why && r.text.contains("DECIMAL (7) of an SQLDA"), "{}", r.text),
            d => panic!("USQ128 is accepted: {d:?}"),
        }
    }
    match registry().decide("USQ128", &policy("USQ128=unguaranteed")) {
        Decision::Accept { value, notice } => assert!(value == "rounded" && notice.text.contains("USQ128"), "{value}: {}", notice.text),
        d => panic!("USQ128 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ142 and USQ143: the order of the bytes behind an SQLDA with little-endian rules, where no precompiler is told or it is that of
/// HiRDB, and the length item of level 49 with OpenESQL (xmk1742952487196 and cck1742952470485 of Visual COBOL 12.0). Refused by default
/// and at `measured`; COMP-5 at `unguaranteed`. The places are tested by OSD-017, OSD-018, OSD-037 and OSD-042 of
/// design/cases/openesql-sqlda.tsv.
#[test]
fn order_of_bytes_behind_an_sqlda_cck1742952470485_xmk1742952487196() {
    for (code, what) in [("USQ142", "behind an SQLDA of OPEN, EXECUTE and FETCH"), ("USQ143", "448 and 456")] {
        for (policy, why) in [(Policy::default(), Why::Refused), (policy(&format!("{code}=measured")), Why::NoSource)] {
            match registry().decide(code, &policy) {
                Decision::Refuse(r) => assert!(r.why == why && r.text.contains(what), "{}", r.text),
                d => panic!("{code} is accepted: {d:?}"),
            }
        }
        match registry().decide(code, &policy(&format!("{code}=unguaranteed"))) {
            Decision::Accept { value, notice } => assert!(value == "comp-5" && notice.text.contains(code), "{value}: {}", notice.text),
            d => panic!("{code} is not accepted at unguaranteed: {d:?}"),
        }
    }
}

/// USQ115: which flags of SQLWARN Pro*COBOL sets after an UPDATE or DELETE without WHERE, where 5-8, 9-10 and E-66 of the Programmer's
/// Guide 10.2 speak of a warning and 8-9 has no flag for it, and after a group function in a statement without rows. Refused by default and at
/// `measured`; no flag at `unguaranteed`. The place is tested in crates/cobaltite-interp/tests/sql/cases.rs
/// (`flags_of_sqlwarn_in_doubt_usq115_8_9_5_8`).
#[test]
fn flags_of_sqlwarn_in_doubt_8_9_5_8() {
    for (policy, why) in [(Policy::default(), Why::Refused), (policy("USQ115=measured"), Why::NoSource)] {
        match registry().decide("USQ115", &policy) {
            Decision::Refuse(r) => assert!(r.why == why && r.text.contains("SQLWARN"), "{}", r.text),
            d => panic!("USQ115 is accepted: {d:?}"),
        }
    }
    match registry().decide("USQ115", &policy("USQ115=unguaranteed")) {
        Decision::Accept { value, notice } => assert!(value == "blank" && notice.text.contains("USQ115"), "{value}: {}", notice.text),
        d => panic!("USQ115 is not accepted at unguaranteed: {d:?}"),
    }
}

/// Every point of the registry has a row in docs/unspecified-inventory.tsv, with the place which asks for it: under its
/// code, or under the one which was proposed for it, whose status names it, as "registered as UAR001"
/// (docs/unspecified-behaviour.md, "Inventory").
#[test]
fn every_point_has_a_row_in_the_inventory() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/unspecified-inventory.tsv");
    let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let rows: Vec<Vec<&str>> = text.lines().filter(|l| !l.starts_with('#')).skip(1).map(|l| l.split('\t').collect()).collect();
    for row in &rows {
        assert!(row.len() == 6 && !row[4].is_empty(), "{row:?}");
    }
    let is_of = |row: &[&str], code: &str| row[0] == code || row[3].split_once(" as ").is_some_and(|(_, to)| to.starts_with(code));
    let missing: Vec<&str> = registry().points().map(|p| p.code.as_str()).filter(|c| !rows.iter().any(|r| is_of(r, c))).collect();
    assert!(missing.is_empty(), "no row in {} for {missing:?}", file.display());
}

/// The rows of OpenTP1 in the inventory name each function which asks for the point, and no other: a line number would be wrong after the next change.
#[test]
fn the_inventory_names_the_functions_of_opentp1() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folder = "crates/cobaltite-description/src/opentp1";
    let mut files: Vec<String> = std::fs::read_dir(root.join(folder)).unwrap().map(|f| format!("{folder}/{}", f.unwrap().file_name().to_str().unwrap())).collect();
    files.push(format!("{folder}.rs"));
    let mut asked = std::collections::BTreeSet::new();
    for file in &files {
        let mut function = String::new();
        for line in std::fs::read_to_string(root.join(file)).unwrap().lines() {
            let start = line.trim_start();
            let start = start.strip_prefix("pub(super) ").or(start.strip_prefix("pub(crate) ")).or(start.strip_prefix("pub ")).unwrap_or(start);
            if let Some(name) = start.strip_prefix("fn ") {
                function = name.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            }
            for code in line.split("decide(\"").skip(1).map(|rest| &rest[..6]).filter(|c| c.starts_with("UTP")) {
                asked.insert((code.to_string(), format!("{file}:{function}")));
            }
        }
    }
    let text = std::fs::read_to_string(root.join("docs/unspecified-inventory.tsv")).unwrap();
    let rows = text.lines().map(|l| l.split('\t').collect::<Vec<_>>()).filter(|r| r[0].starts_with("UTP"));
    let told: std::collections::BTreeSet<_> = rows.flat_map(|r| r[4].split("; ").map(|place| (r[0].to_string(), place.to_string())).collect::<Vec<_>>()).collect();
    assert!(told.len() >= 40, "{told:?}");
    assert_eq!(told, asked);
}

/// USQ160: the value of CUR-VNAMEL (or BNDDI-CUR-VNAMEL) when the name was cut (Pro*C/C++ Programmer's Guide 19, 15.3.8, 15.3.9, 15.3.11 and 15.3.12; Pro*COBOL Programmer's Guide 10.2, 11-9, 11-10, 11-11). Refused by default; `measured`
/// has no source; `unguaranteed` takes `cut`, the complete characters of the stored cut name, with a notice which names its pages. The
/// places are tested in crates/cobaltite-interp/tests/sql/cases.rs (`describe_cut_name_usq160_11_9_11_10` and the others of that test).
#[test]
fn the_cut_name_length_usq160_15_3_8_15_3_9_11_10() {
    match registry().decide("USQ160", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ160 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ160", &policy("USQ160=measured")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
        d => panic!("USQ160 is accepted at measured: {d:?}"),
    }
    match registry().decide("USQ160", &policy("USQ160=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "cut");
            assert!(notice.text.contains("which no manual guarantees") && notice.text.contains("15.3.8") && notice.text.contains("15.3.9"), "{}", notice.text);
        }
        d => panic!("USQ160 is not accepted at unguaranteed: {d:?}"),
    }
}

/// USQ161: what DESCRIBE INPUT or DESCRIBE OUTPUT leaves in an ANSI descriptor when the statement has more items than WITH MAX (Pro*COBOL
/// Programmer's Guide 10.2, 10-22 to 10-23, Sample Program 12; Database Error Messages 19, 154-7, SQL-02149). Refused by default;
/// `measured` has no source; `unguaranteed` takes `minus-n` with a notice which names its pages.
#[test]
fn the_count_above_max_usq161_10_22_10_23_154_7() {
    match registry().decide("USQ161", &Policy::default()) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::Refused, "{}", r.text),
        d => panic!("USQ161 is accepted by default: {d:?}"),
    }
    match registry().decide("USQ161", &policy("USQ161=measured")) {
        Decision::Refuse(r) => assert_eq!(r.why, Why::NoSource, "{}", r.text),
        d => panic!("USQ161 is accepted at measured: {d:?}"),
    }
    match registry().decide("USQ161", &policy("USQ161=unguaranteed")) {
        Decision::Accept { value, notice } => {
            assert_eq!(value, "minus-n");
            assert!(notice.text.contains("which no manual guarantees") && notice.text.contains("SQL-02149"), "{}", notice.text);
        }
        d => panic!("USQ161 is not accepted at unguaranteed: {d:?}"),
    }
}
