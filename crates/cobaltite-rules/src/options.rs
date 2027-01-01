//! Options of compilers which are in the source: `CBL` and `PROCESS` of IBM, `$SET`
//! of Micro Focus, and the same and `>>SET` in GnuCOBOL.
//!
//! One which changes what a program does changes the [`Rules`] for it. Those which
//! only are for the listing, the speed or how a program is linked have no effect. All
//! others are refused, so that none is ignored silently.

#[allow(unused_imports)]
pub(crate) use std::sync::Arc;

#[allow(unused_imports)]
pub(crate) use toml_edit::Value;

#[allow(unused_imports)]
pub(crate) use crate::{directive_files, directive_sets};
#[allow(unused_imports)]
pub(crate) use crate::directive_files::{InSource, Outcome, SettingValue};
#[allow(unused_imports)]
pub(crate) use crate::{file, releases};
#[allow(unused_imports)]
pub(crate) use crate::{Evidence, Known, Platform, ProgramNames, Rules};

mod gnucobol;
mod ibm;
mod in_effect;
mod mf;
mod openesql;
mod reading;
mod settings;

#[allow(unused_imports)]
pub(crate) use gnucobol::{ASSIGN_DYNAMIC, ASSIGN_EXTERNAL, GNUCOBOL_ASSIGN_DYNAMIC, GNUCOBOL_ASSIGN_EXTERNAL, GNUCOBOL_CALLFH, GNUCOBOL_REMOVE, gnucobol, only};
#[allow(unused_imports)]
pub(crate) use ibm::{CICS_NO_FORMS, CICS_WITHOUT_EFFECT, IBM_WITHOUT_EFFECT, NUMCHECK_BINARY, NUMCHECK_ZONED, cics_ecm, cics_translator, ibm, ibm_currency, is_ibm_currency_refused, is_picture_symbol, numcheck_ends, other, without_no, zero_lengths};
#[allow(unused_imports)]
pub(crate) use mf::{ALPHASTART_ABOVE_255, CHECKREFMOD_UNTOLD, MF_11_WITHOUT_BOOK_NE_3, MAINFRAME_DIALECT_BEFORE_16, MAINFRAME_WORDS, OOCTRL_MINUS_F, OOCTRL_PLUS_G, RETURN_CODE_8_BEFORE_16, SYMBSTART_ABOVE_255, binary_sizes, by_code, byte_text, case_is_default, checkrefmod_refused, copy_path_without_effect, counts_by_place, default_form, dialect_book, eight_byte_procedure_pointers, has_long_binaries, has_value, in_source_of, intlevel, intlevel_counts, is_built_in, is_mainframe_dialect, is_long_intlevel, is_mixed, is_net_express_3, late_initial, not_in_source, level_of_micro_focus, micro_focus, micro_focus_dialect, micro_focus_dialect_name, micro_focus_dialect_of, missing_at_level, object_controls, old_dialect_list, only_up_to_level_12, outcome_effect, page_of, p64, p64_by_platform, p64_return_code, p64_unknown_why, product_before, prototype_check, release_of_micro_focus, retries_unless_rm, rule, rules, sees_record_locks, set_by, setting_effect, value_missing_at_level, value_untold_at_level, without_hyphens};
#[allow(unused_imports)]
pub(crate) use openesql::{ESQLVERSION_TAKEN_BACK, cursor_type, open_esql, written_delimiter, written_value};
#[allow(unused_imports)]
pub(crate) use reading::{APOSTROPHES, CALL_CONVENTION_1024_CAME_WITH_2_1, CALL_CONVENTION_NOT_DONE, CALL_CONVENTION_NUMBER, CALL_CONVENTION_RESERVED, PASSES_OVER, Reader, Setting, by_process, by_set, closing, definition_of_micro_focus, has_blank_value, in_parentheses_together, is_for_clauses_after, is_for_file, parts, preprocessor, refused, settings, source_format, unsettled, unsettled_why, written_parameter};
#[allow(unused_imports)]
pub(crate) use settings::{CicsEcm, Effect, Family};

#[allow(unused_imports)]
pub use in_effect::{binlit_of, is_set, named_values};
pub use mf::{StatementFile, ANS74, COMP5_PORTABLE, IDXFORMAT_2, ISO2002, ODOOSVS, dbspace_at_first, dbspace_by, dbspace_by_mf_alone, has_convspace, mapped_name, mf_alone, micro_focus_dialect_at, cuts_long_words};
#[allow(unused_imports)]
pub use openesql::{Concurrency, CursorType, DateFormat, OpenEsqlOptions, PicxBinding, Primitive, SqlOption, TimeFormat};
#[allow(unused_imports)]
pub use reading::{call_convention_of_micro_focus, is_gnucobol, is_micro_focus, names_repository, names_terminal_format, passes_over_rejected_in_cobol_dir};
#[allow(unused_imports)]
pub use settings::{CicsUnsupported, CurrentDate, DisplaySign, Encoding, Flag, Flags, Line, Overlapping, Place, PrototypeCheck, PrototypeLevel, PrototypeSeverity, Settings, SqlLogin};

#[allow(unused_imports)]
#[cfg(test)]
pub(crate) use mf::{knows_code, knows_setting};
pub(crate) use self::settings::Effect::Refused;

#[cfg(test)]
mod dump;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AfterTable, Comp1, DefaultSign, Dialect, MissingForUpdate, Precision, ProgramNames, Shown};

    /// The text of `[why]` of directives/MF.toml with this key.
    fn why(key: &str) -> &'static str {
        directive_files::micro_focus().why(key).unwrap_or_else(|| panic!("[why] has no {key}"))
    }

    fn refusals(dialect: Dialect, line: Line, place: Place) -> Vec<String> {
        Settings::new(Rules::of(dialect)).apply(&line, place)
    }

    /// `why`, the text of a refused directive which is the point `code` of the registry, with what the registry adds at the
    /// default level (ledger T0361).
    fn point(code: &str, why: &str) -> String {
        unsettled_why(crate::unspecified::registry().decide(code, &crate::unspecified::Policy::default()), why)
    }

    fn with(dialect: Dialect, line: Line) -> Settings {
        let mut s = Settings::new(Rules::of(dialect));
        assert_eq!(s.apply(&line, Place::BeforeAll), [""; 0], "{line:?}");
        s
    }

    fn cbl(text: &str) -> Settings {
        with(Dialect::Ibm, Line::Process(text.into()))
    }

    fn set(dialect: Dialect, text: &str) -> Settings {
        with(dialect, Line::Set(text.into()))
    }

    /// INIT of OpenESQL connects at the start with DB and PASS, which are kept in the case they are written in (ibk1742952485065,
    /// njx1742952484881, kwt1742952485167 of Visual COBOL 12.0); the last of each counts, DB= is not that of TARGETDB=, and
    /// INIT=PROT makes no connection, "exit handling code only".
    #[test]
    fn init_db_and_pass_of_open_esql_ibk1742952485065_njx1742952484881_kwt1742952485167() {
        let given = |text: &str| {
            let s = set(Dialect::MicroFocus, text);
            (s.open_esql.unwrap().init, s.sql_login.source, s.sql_login.login)
        };
        let some = |v: &str| Some(v.to_string());
        assert_eq!(given("SQL(TARGETDB=DB2 DB=MyDsn PASS=Me.Secret INIT)"), (true, some("MyDsn"), some("Me.Secret")));
        assert_eq!(given("SQL(DB=A DB=b INIT NODB PASS=X NOPASS)"), (true, None, None));
        assert_eq!(given("SQL(DB=A DB=b INIT NOINIT)"), (false, some("b"), None));
        for value in ["PROT", "P"] {
            assert_eq!(given(&format!("SQL(INIT={value} DB=D)")), (false, some("D"), None));
        }
        let refused = refusals(Dialect::MicroFocus, Line::Set("SQL(INIT=Z)".into()), Place::BeforeAll);
        assert!(refused[0].contains("with a value of INIT other than PROT or P (HRDBRHSQLO0P)"), "{refused:?}");
        // What is refused is shown without the password.
        let refused = refusals(Dialect::MicroFocus, Line::Set("SQL(INIT DB=D PASS=Me.Secret NIST)".into()), Place::BeforeAll);
        assert!(refused[0].contains("PASS=*** NIST)") && !refused[0].contains("Secret"), "{refused:?}");
    }

    #[test]
    fn reads_options() {
        let all = settings("TRUNC(BIN),ARITH (EXTEND) SQL('VERSION(AUTO), X') NOLIST A\"b c\"'d' .").unwrap();
        let all: Vec<(&str, Vec<&str>)> = all.iter().map(|s| (s.name.as_str(), s.arguments.iter().map(String::as_str).collect())).collect();
        let wanted: [(&str, Vec<&str>); 5] =
            [("TRUNC", vec!["BIN"]), ("ARITH", vec!["EXTEND"]), ("SQL", vec!["VERSION(AUTO), X"]), ("NOLIST", vec![]), ("A", vec!["B C", "D"])];
        assert_eq!(all, wanted);
        assert_eq!(settings("LIST TRUNC(BIN").unwrap_err(), "(BIN");
        assert_eq!(settings("LIST = 5").unwrap_err(), "= 5");
    }

    #[test]
    fn ibm_options() {
        let s = cbl("LIST,MAP NOOPT TRUNC(BIN) ARITH(EXTEND) APOST DS(S) INTDATE(LILIAN)");
        let run = s.rules.run;
        assert_eq!((run.cuts_binaries, run.precision, run.max_digits), (Some(false), Some(Precision::Limited31), Some(31)));
        assert_eq!((run.quote_is_apostrophe, run.shown, run.has_lilian_dates), (Some(true), Some(Shown::SignInFront), Some(true)));
        assert_eq!(s.rules.known["run.binary"].file, "TRUNC(BIN)");
        // The last one wins.
        assert_eq!(cbl("TRUNC(BIN) TRUNC(STD)").rules.run.cuts_binaries, Some(true));
        assert_eq!(cbl("LP(64)").rules.storage.address, Some(8));
        assert!(cbl("INITIAL").is_initial && !cbl("INITIAL NOINITIAL").is_initial);
        assert_eq!(cbl("CURR(\"F\")").currency, Some('F'));
        assert_eq!(cbl("NSYMBOL(DBCS)").n_is_dbcs, Some(true));
        assert_eq!(Settings::new(Rules::of(Dialect::Ibm)).n_is_dbcs, None);
        // As Micro Focus has it without the directive.
        assert_eq!(Settings::new(Rules::of(Dialect::MicroFocus)).n_is_dbcs, Some(true));
        assert_eq!(set(Dialect::MicroFocus, "NSYMBOL\"NATIONAL\"").n_is_dbcs, Some(false));
        assert_eq!(cbl("QUA(E)").rules, Rules::of(Dialect::Ibm));
        let plain = Settings::new(Rules::of(Dialect::Ibm));
        assert!(!plain.completes_qualifiers && cbl("QUA(E)").completes_qualifiers && !cbl("QUALIFY(EXTEND) QUALIFY(COMPAT)").completes_qualifiers);
        assert!(plain.calls_statically() && !cbl("DYNAM").calls_statically() && cbl("DYN NODYN").calls_statically());
        assert!(!Settings::new(Rules::of(Dialect::GnuCobol)).calls_statically());
        let names = |option: &str| cbl(option).rules.run.program_names;
        assert_eq!(Rules::of(Dialect::Ibm).run.program_names, Some(ProgramNames::IbmCompat));
        assert_eq!([names("PGMN(LU)"), names("PGMNAME(MIXED)")], [Some(ProgramNames::IbmLongUpper), Some(ProgramNames::IbmLongMixed)]);
        cbl("CICS SQL CICS('COBOL3,SP') SQL('VERSION(AUTO) NOXREF') NUMCHECK(ZON) SSRANGE NOSSR XREF(FULL) BLOCK0 NOWORD DEFINE(A=1)");
        let plain = cbl("LIST");
        assert!(plain.removes_signs && !plain.has_control_byte && plain.checks_varying == Some(false));
        let changed = cbl("NOZWB NOADV VLR(C)");
        assert!(!changed.removes_signs && changed.has_control_byte && changed.checks_varying == Some(true));
        let back = cbl("NOZWB ZWB NOADV ADV VLR(COMPAT) VLR(S)");
        assert!(back.removes_signs && !back.has_control_byte && back.checks_varying == Some(false));
        // "SSRANGE" in the Programming Guide of 6.4: NOZLEN is the default.
        assert!(cbl("SSRANGE(ZLEN,MSG)").allows_empty_parts && cbl("SSR(NOZLEN,ZLEN)").allows_empty_parts);
        assert!(!cbl("SSRANGE").allows_empty_parts && !cbl("SSR(ZLEN) SSR(NOZLEN)").allows_empty_parts && !cbl("SSR(ZLEN) NOSSR").allows_empty_parts);
        // "NUMCHECK" there: a type of data is checked when it is given, or no type, or with more
        // than one given when nothing is told of it; one alone is the only one.
        cbl("NUMCHECK NC(BIN) NC(ZON) NC(ABD,NOBIN) NC(BIN,ABD,MSG) NC(ZON,PAC,NOBIN,ABD,MSG) NONUMCHECK");
        for wrong in ["NUMCHECK(ABD)", "NC(BIN(NOTRUNCBIN),ABD)", "NUMCHECK(ZON,PAC,ABD)", "NC(MSG,ABD)"] {
            let all = refusals(Dialect::Ibm, Line::Process(wrong.into()), Place::BeforeAll);
            assert_eq!(all, [format!("not supported: the option {wrong}, {}", point("UDI009", NUMCHECK_BINARY))]);
            assert!(all[0].contains("SC27-8714-03, pp. 388-392") && all[0].contains("GC27-8715-03, pp. xl, 172"), "{all:?}");
        }
        for wrong in ["NUMCHECK(ZON,ABD)", "NC(PAC,ABD)", "NC(ZON(LAX),PAC,NOBIN,ABD)", "NC(NOZON,BIN,ABD,NOBIN)"] {
            let all = refusals(Dialect::Ibm, Line::Process(wrong.into()), Place::BeforeAll);
            assert_eq!(all, [format!("not supported: the option {wrong}, {NUMCHECK_ZONED}")]);
            assert!(all[0].contains("ends the program here where its value is read") && all[0].contains("SC27-8714-03, pp. 388-390"), "{all:?}");
        }
        for wrong in ["EXIT(INEXIT(A))", "TRUNC", "TRUNC(X)", "WORD(ABCD)", "SQL('DEC(31)')"] {
            let all = refusals(Dialect::Ibm, Line::Process(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
        assert_eq!(refusals(Dialect::Ibm, Line::Process("LIST,FOO(1)".into()), Place::BeforeAll), ["there is no option FOO(1)"]);
        // SRCFORMAT "cannot be specified in a PROCESS (or CBL) statement" (COBOL for Linux on x86 1.2,
        // SC28-3118-01, p. 284), and its EXTEND, the extended source format of 252 columns (SC28-3117-01,
        // p. 45), is not read: refused, not taken as the fixed format.
        for (option, extended) in [("SRCFORMAT(EXTEND)", true), ("SF(E)", true), ("SRCFORMAT(COMPAT)", false), ("SF(C)", false)] {
            let all = refusals(Dialect::Ibm, Line::Process(option.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {option}, which cannot be in a PROCESS or CBL statement")), "{all:?}");
            assert!(all[0].contains("SC28-3118-01, p. 284") && all[0].contains("SC28-3117-01, p. 45") == extended, "{all:?}");
        }
        let set = refusals(Dialect::Ibm, Line::Set("TRUNC".into()), Place::BeforeAll);
        assert_eq!(set, ["not supported: the option TRUNC, as the compiler has no SET directive"]);
        assert_eq!(refusals(Dialect::Ibm, Line::Other("PROPAGATE".into()), Place::InProgram), ["not supported: the directive PROPAGATE"]);
    }

    /// Enterprise COBOL 6.4 Programming Guide, SC27-8714-03: MDECK "cannot" be in a PROCESS or CBL statement
    /// (p. 386); NOJAVAIOP is the default of JAVAIOP (p. 379); the literal of CURRENCY is one character which
    /// is not a digit, one of A, B, C, D, E, G, N, P, R, S, U, V, X, Z, the space or * + - / , . ; ( ) " = (p. 358).
    #[test]
    fn ibm_mdeck_javaiop_currency_sc27_8714_03_pages_358_379_386() {
        for option in ["MDECK", "MD", "MDECK(NOCOMPILE)", "MD(C)"] {
            let all = refusals(Dialect::Ibm, Line::Process(option.into()), Place::BeforeAll);
            assert_eq!(all, [format!("not supported: the option {option}, which cannot be in a PROCESS or CBL statement (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 386)")]);
        }
        assert_eq!(cbl("NOMDECK NOMD").rules, Rules::of(Dialect::Ibm));
        assert_eq!(cbl("NOJAVAIOP NOJIOP").rules, Rules::of(Dialect::Ibm));
        for option in ["JAVAIOP(JAVA64)", "JIOP(OUTPATH('/u/x'))"] {
            let all = refusals(Dialect::Ibm, Line::Process(option.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {option}")), "{all:?}");
        }
        for sign in ["#", "F", "L", "W", "@"] {
            assert_eq!(cbl(&format!("CURRENCY('{sign}')")).currency, sign.chars().next(), "{sign}");
        }
        for sign in ["A", "a", "B", "C", "D", "E", "G", "N", "P", "R", "S", "U", "V", "X", "Z", "0", "9", " ", "*", "+", "-", "/", ",", ".", ";", "(", ")", "\"", "="] {
            let option = if sign == "\"" { "CURRENCY('\"')".to_string() } else { format!("CURRENCY('{sign}')") };
            let all = refusals(Dialect::Ibm, Line::Process(option.clone()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {option}, as the literal must not be")), "{sign}: {all:?}");
            assert!(all[0].ends_with("(Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)"), "{all:?}");
        }
    }

    /// Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358: CURRENCY(literal), where the literal is "a valid
    /// COBOL alphanumeric literal (optionally a hexadecimal literal) that represents a single character", delimited
    /// "with either quotation marks or apostrophes", and not "a figurative constant", "a null-terminated literal", "a
    /// DBCS literal" or "a national literal". The case of the literal is kept; the bytes of a hexadecimal literal are
    /// a character in the encoding of the source (UTF-8 here), as for the CURRENCY SIGN clause.
    #[test]
    fn ibm_currency_literal_case_quotes_hex_sc27_8714_03_p358() {
        let refused = |option: &str| refusals(Dialect::Ibm, Line::Process(option.into()), Place::BeforeAll);
        // The case counts.
        assert_eq!(cbl("CURRENCY('f')").currency, Some('f'));
        assert_eq!(cbl("CURR(\"l\")").currency, Some('l'));
        assert_eq!(cbl("CURRENCY('F')").currency, Some('F'));
        assert_eq!(cbl("curr('w')").currency, Some('w'));
        // Spaces inside the parentheses, and an apostrophe written twice.
        assert_eq!(cbl("CURRENCY( '#' )").currency, Some('#'));
        assert_eq!(cbl("CURRENCY('''')").currency, Some('\''));
        // Hexadecimal literals.
        assert_eq!(cbl("CURRENCY(X'24')").currency, Some('$'));
        assert_eq!(cbl("CURRENCY(x\"40\")").currency, Some('@'));
        assert_eq!(cbl("CURRENCY(X'C2A3')").currency, Some('£'));
        assert_eq!(cbl("CURRENCY(X'66')").currency, Some('f'));
        assert_eq!(cbl("NOCURRENCY CURRENCY('f') NOCURR").currency, None);
        let form = "as its literal must be one alphanumeric or hexadecimal literal in quotation marks or apostrophes, not a \
                    figurative constant, a null-terminated, DBCS or national literal, which represents a single character \
                    (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)";
        for option in ["CURRENCY(F)", "CURR(L)", "CURRENCY(QUOTE)", "CURRENCY(SPACE)", "CURRENCY(Z'F')", "CURRENCY(G'F')", "CURRENCY(N'F')", "CURRENCY(NX'0046')", "CURRENCY('FF')", "CURRENCY('')", "CURRENCY", "CURRENCY('F')('L')", "CURRENCY(X'4')", "CURRENCY(X'GG')", "CURRENCY(X'+4')", "CURRENCY(X'-1')"] {
            assert_eq!(refused(option), [format!("not supported: the option {option}, {form}")], "{option}");
        }
        let hex = "as the bytes of its hexadecimal literal are not one character in the encoding of the source \
                   (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)";
        for option in ["CURRENCY(X'FF')", "CURRENCY(X'4142')", "CURRENCY(X'')"] {
            assert_eq!(refused(option), [format!("not supported: the option {option}, {hex}")], "{option}");
        }
        // A hexadecimal literal for a character of the list is refused as that character is.
        for option in ["CURRENCY(X'31')", "CURRENCY(X'45')", "CURRENCY(X'65')", "CURRENCY(X'20')", "CURRENCY(X'2A')", "CURRENCY(x'3d')"] {
            let all = refused(option);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {option}, as the literal must not be")), "{all:?}");
        }
    }

    #[test]
    fn micro_focus_run_time_directives() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        assert!(!set("NOTRUNC").exit_program_goes_back);
        assert!(set("EXITPROGRAM\"GOBACK\"").exit_program_goes_back);
        assert!(!set("EXIT-PROGRAM\"GOBACK\" EXITPROGRAM\"ANSI\"").exit_program_goes_back);
        // Nothing changes. Some are Initial, and only before the first line of COBOL code (HRCDRHCDIR0X), see
        // `micro_focus_late_initial_directives_t0217`.
        let none = "GNTLITLINKSTD NOGNTLITLINKSTD FCDALIGN NOFCDALIGN EBC-COL-SEQ\"1\" SORTTYPE\"DFSORT\" METHODDEFAULT\"reference\" \
                    NOCHECKREFMOD NOMAINFRAME-FLOATING-POINT NOFCDCAT PROTOTYPE\"RELAXED OPTIONAL WARNING\" DISPLAY-PICU\"UTF8\" \
                    AUTOLOCK WRITE-LOCK FILESHARE WRITETHRU NOWRITETHROUGH NOFILESHARE NOWRITELOCK";
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set(none.into()), Place::BeforeAll), [""; 0]);
        // HRCDRHCDIR7D: in any $SET, for the files after it.
        let through = |text: &str| set(text).writes_through;
        assert_eq!((through("WRITETHRU"), through("WRITETHROUGH"), through("NOWRITETHRU")), (true, true, false));
        assert_eq!((through("WRITETHRU NOWRITETHROUGH"), through("FILESHARE")), (false, false));
        for place in [Place::BetweenPrograms, Place::InProgram] {
            assert_eq!(refusals(Dialect::MicroFocus, Line::Set("WRITETHROUGH NOWRITETHRU".into()), place), [""; 0]);
        }
        assert_eq!(set("NOP64").rules.run, set("RTNCODE-SIZE\"4\"").rules.run);
        // P64 (HRCDRHCDIR92): addresses of 8 bytes, and RTNCODE-SIZE"8", which HRCDRHCDIR5S has on UNIX alone:
        // without the platform, and on Windows, RETURN-CODE is not known.
        let p64 = set("P64");
        assert_eq!((p64.rules.storage.address, p64.rules.storage.procedure_pointer, p64.rules.run.return_code), (Some(8), Some(8), None));
        assert_eq!(set("P64 NOP64").rules.storage.address, Some(4));
        // The settings at a level of Micro Focus (`None`: the last) on a platform.
        let settings_at = |syntax: Option<&str>, platform: Option<Platform>, text: &str| {
            let of = Rules::of(Dialect::MicroFocus);
            let chosen: Arc<Rules> = syntax.map_or(of.clone(), |syntax| of.with_syntax(syntax));
            let mut rules = Rules::clone(&chosen);
            rules.platform = platform;
            let mut s = Settings::new(Arc::new(rules));
            let refused = s.apply(&Line::Set(text.into()), Place::BeforeAll);
            (s, refused)
        };
        let at = |syntax: Option<&str>, platform: Option<Platform>, text: &str| {
            let (s, refused) = settings_at(syntax, platform, text);
            assert_eq!(refused, [""; 0], "{text}");
            s.rules.run.return_code
        };
        let on = |platform: Option<Platform>, text: &str| at(None, platform, text);
        // Why RETURN-CODE is not known: P64, the two pages, and how to tell the platform.
        let why = |syntax: Option<&str>, platform: Option<Platform>| settings_at(syntax, platform, "P64").0.return_code_unknown.unwrap_or_default();
        assert!(why(None, None).contains("HRCDRHCDIR92") && why(None, None).contains("HRCDRHCDIR5S"), "{}", why(None, None));
        assert!(why(None, None).contains(Platform::HOW_TO_SET), "{}", why(None, None));
        assert!(why(None, Some(Platform::Windows)).contains("disagree on Windows"), "{}", why(None, Some(Platform::Windows)));
        assert_eq!(why(None, Some(Platform::Unix)), "");
        assert_eq!(settings_at(None, None, "P64 RTNCODE-SIZE\"4\"").0.return_code_unknown, None);
        // Levels 16 to 19 (Enterprise Developer 2.1 to 4.0, Visual COBOL 3.0 and 4.0): P64 sets RTNCODE-SIZE"8" on any
        // platform (HRCDRHCDIR92, HRCDRHCDIR5S of those versions). Up to level 15 the books here give S9(16) COMP or
        // nothing (cyadir of Server Express 2.0, 2.2 SP1 and 4.0 SP2; Object COBOL 4.1, Server Express 1.0).
        for version in ["MF:LEVEL-16", "MF:LEVEL-18", "MF:LEVEL-19"] {
            for platform in [None, Some(Platform::Windows), Some(Platform::Unix)] {
                assert_eq!(at(Some(version), platform, "P64"), Some(crate::ReturnCode::Integer18), "{version} {platform:?}");
                assert_eq!(at(Some(version), platform, "RTNCODE-SIZE\"8\""), Some(crate::ReturnCode::Integer18), "{version}");
            }
        }
        for version in ["MF:LEVEL-12", "MF:LEVEL-15"] {
            assert_eq!(at(Some(version), Some(Platform::Unix), "P64"), None, "{version}");
            assert!(why(Some(version), Some(Platform::Unix)).contains("S9(16) COMP"), "{version}");
            let (_, refused) = settings_at(Some(version), Some(Platform::Unix), "RTNCODE-SIZE\"8\"");
            assert!(refused.len() == 1 && refused[0].contains("cyadir of Server Express 2.0"), "{version}: {refused:?}");
        }
        assert_eq!(at(Some("MF:LEVEL-20"), Some(Platform::Windows), "P64"), None);
        assert_eq!(at(Some("MF:LEVEL-20"), Some(Platform::Unix), "P64"), Some(crate::ReturnCode::Integer18));
        let (eight, four, two) = (Some(crate::ReturnCode::Integer18), Some(crate::ReturnCode::Integer9), Some(crate::ReturnCode::Binary4));
        assert_eq!(on(Some(Platform::Unix), "P64"), eight);
        assert_eq!(on(Some(Platform::Windows), "P64"), None);
        assert_eq!(on(None, "P64"), None);
        // "At once": a later RTNCODE-SIZE or NOP64 wins, and P64 wins over an earlier one.
        assert_eq!(on(Some(Platform::Unix), "RTNCODE-SIZE\"2\" P64"), eight);
        assert_eq!(on(Some(Platform::Unix), "P64 RTNCODE-SIZE\"2\""), two);
        assert_eq!(on(Some(Platform::Unix), "P64 NOP64"), four);
        assert_eq!(on(Some(Platform::Windows), "P64 RTNCODE-SIZE\"4\""), four);
        // RTNCODE-SIZE"8" itself is S9(18) COMP on either platform (HRCDRHCDIR5S); XOPEN sets "4" again (HRCDRHCDIR7E).
        for platform in [None, Some(Platform::Windows), Some(Platform::Unix)] {
            assert_eq!(on(platform, "RTNCODE-SIZE\"8\""), eight);
            assert_eq!(on(platform, "RTNCODE-SIZE\"8\" XOPEN"), four);
        }
        // THREAD-POINTER holds a thread handle, which the library routines take as a cblt-pointer (mtcblr of
        // Server Express 2.2; BKMTMTWRITS014 of Visual COBOL 8.0 passes one BY VALUE): as long as an address.
        let tp = |text: &str| set(text).rules.storage.usage("THREAD-POINTER").cloned();
        assert_eq!(tp(""), Some(crate::UsageSize::Bytes(4)));
        assert_eq!(tp("P64"), Some(crate::UsageSize::Bytes(8)));
        assert_eq!(tp("P64 NOP64"), Some(crate::UsageSize::Bytes(4)));
        assert_eq!(tp("COBOL370 P64"), Some(crate::UsageSize::Bytes(8)));
        // PROCEDURE-POINTER: 8 bytes with COBOL370 (HRLHLHPDF40Q; lhclan of Server Express 4.0 SP2) or P64
        // (HRLHLHCLANU945 of 8.0 to 11.0), and "with a mainframe dialect" (the same), which it does not name.
        let pp = |text: &str| set(text).rules.storage.procedure_pointer;
        assert_eq!(pp(""), Some(4));
        assert_eq!(pp("COBOL370"), Some(8));
        assert_eq!(pp("COBOL370 NOCOBOL370"), Some(4));
        assert_eq!(pp("P64 NOP64"), Some(4));
        assert_eq!(pp("COBOL370 P64 NOP64"), Some(8));
        assert_eq!(pp("P64 COBOL370 NOCOBOL370"), Some(8));
        assert_eq!(pp("COBOL370\"2\""), Some(8));
        // "With a mainframe dialect", which HRLHLHCLANU945 of 8.0 to 11.0 does not name, it has 8 bytes,
        // and before only with COBOL370 (lhclan of Server Express 4.0 SP2, HRLHLHCLANU945 of Enterprise
        // Developer 2.1 to 7.0). Taken as the dialects of IBM from COBOL/370 on, as VS COBOL II differs from
        // COBOL/370 only in the 4 bytes of its PROCEDURE-POINTER (HRLHLHNOTN of 2.1 to 11.0): ENTCOBOL, MVS
        // and OS390, which set NOCOBOL370, from 8.0 (level 22) on; COBOL370 to COBOL372 by their COBOL370.
        for dialect in ["ENTCOBOL", "MVS", "OS390"] {
            assert!(eight_byte_procedure_pointers(dialect, None) && eight_byte_procedure_pointers(dialect, Some(22)), "{dialect}");
            assert!(!eight_byte_procedure_pointers(dialect, Some(21)), "{dialect}");
        }
        for dialect in ["OSVS", "DOSVS", "VSC21", "VSC22", "VSC23", "VSC24", "COBOL370", "MF", "ANS85", "ACU"] {
            assert!(!eight_byte_procedure_pointers(dialect, None), "{dialect}");
        }
        // The pages of storage (HRLHLHCLANU903 to HRLHLHCLANU950) of 2.2 Update 1, 2.2 Update 2 and 2.3 are those of
        // 2.1, with "COBOL370 directive" in HRLHLHCLANU945, and their USAGE and SYNCHRONIZED (HRLHLHPDF40L to
        // HRLHLHPDF40Q) those of 2.2 (compared on 2026-12-18); those of 12.0 are those of 11.0, with "a mainframe
        // dialect or P64 directive" in HRLHLHCLANU945 (reference/micro-focus/visual-cobol-12.0-en).
        let level_of = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax).level_of_micro_focus().and_then(|l| u8::try_from(l).ok());
        for version in ["MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3"] {
            assert!(!eight_byte_procedure_pointers("ENTCOBOL", level_of(version)), "{version}");
        }
        assert!(eight_byte_procedure_pointers("ENTCOBOL", level_of("MF:VC-12.0")));
        assert_eq!(level_of("MF:VC-12.0"), level_of("MF:VC-11.0"));
        assert_eq!(micro_focus_dialect_name("rocket"), "MF");
        assert_eq!(micro_focus_dialect_name("entcobol"), "ENTCOBOL");
        // As the dialects set it; those which are refused for other directives of their lists have none, BS2000 too, whose size is
        // not decided.
        for (dialect, latest, before_8) in [("VSC23", 4, 4), ("VSC24", 4, 4), ("COBOL370", 8, 8), ("COBOL371", 8, 8), ("COBOL372", 8, 8), ("ENTCOBOL", 8, 4), ("OS390", 8, 4)] {
            assert_eq!(pp(&format!("DIALECT\"{dialect}\"")), Some(latest), "{dialect}");
            let mut old = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax("MF:VC-7.0"));
            assert_eq!(old.apply(&Line::Set(format!("DIALECT\"{dialect}\"")), Place::BeforeAll), [""; 0], "{dialect}");
            assert_eq!(old.rules.storage.procedure_pointer, Some(before_8), "{dialect}");
        }
        for dialect in ["OSVS", "DOSVS", "VSC21", "VSC22", "MVS", "BS2000"] {
            let all = refusals(Dialect::MicroFocus, Line::Set(format!("DIALECT\"{dialect}\"")), Place::BeforeAll);
            assert!(!all.is_empty(), "{dialect}");
        }
        assert_eq!(pp("DIALECT\"MF\""), Some(4));
        for wrong in ["EBC-COL-SEQ\"2\"", "SORTTYPE\"SYNCSORT\"", "METHODDEFAULT\"value\"", "CHECKREFMOD", "MAINFRAME-FLOATING-POINT", "FCDCAT", "PROTOTYPE\"LAX\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
    }

    /// PROTOTYPE (HRCDRHCDIR7K): a level, REQUIRED or OPTIONAL, and a severity; the default is "RELAXED OPTIONAL ERROR", and
    /// "$SET: 任意". The pages of 2.1 to 5.0 have the level alone; the others came with 6.0 (level 21).
    #[test]
    fn micro_focus_prototype_hrcdrhcdir7k() {
        use PrototypeLevel::*;
        use PrototypeSeverity::*;
        let check = |text: &str| set(Dialect::MicroFocus, text).prototype;
        let of = |level, is_required, severity| PrototypeCheck { level, is_required, severity };
        assert_eq!(Settings::new(Rules::of(Dialect::MicroFocus)).prototype, of(Relaxed, false, Error));
        for (value, expected) in [
            ("RELAXED OPTIONAL ERROR", of(Relaxed, false, Error)),
            ("NORMAL", of(Normal, false, Error)),
            ("STRICT", of(Strict, false, Error)),
            ("REQUIRED", of(Relaxed, true, Error)),
            ("required severe", of(Relaxed, true, Severe)),
            ("INFO STRICT REQUIRED", of(Strict, true, Info)),
            ("NORMAL WARNING", of(Normal, false, Warning)),
        ] {
            assert_eq!(check(&format!("PROTOTYPE\"{value}\"")), expected, "{value}");
        }
        assert_eq!(check("PROTOTYPE(REQUIRED)"), of(Relaxed, true, Error));
        let spaced = refusals(Dialect::MicroFocus, Line::Set("PROTOTYPE(REQUIRED SEVERE)".into()), Place::BeforeAll);
        assert_eq!(spaced, ["not supported: the option PROTOTYPE(REQUIRED SEVERE), as a parameter in parentheses cannot have spaces (HHBUCHCOMP08 of Visual COBOL 11.0)"]);
        // Each directive tells all of it.
        assert_eq!(check("PROTOTYPE\"STRICT\" PROTOTYPE\"REQUIRED\""), of(Relaxed, true, Error));
        let mf = |text: &str, place: Place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        assert_eq!(mf("PROTOTYPE\"STRICT\"", Place::BetweenPrograms), [""; 0]);
        for value in ["LAX", "RELAXED STRICT", "NORMAL NORMAL", "OPTIONAL REQUIRED", "ERROR SEVERE"] {
            let expected = format!("not supported: the option PROTOTYPE\"{value}\", which takes one of RELAXED, NORMAL and STRICT, one of OPTIONAL and REQUIRED, and one of INFO, WARNING, ERROR and SEVERE (HRCDRHCDIR7K)");
            assert_eq!(mf(&format!("PROTOTYPE\"{value}\""), Place::BeforeAll), [expected]);
        }
        assert_eq!(mf("PROTOTYPE\"\"", Place::BeforeAll), ["not supported: the option PROTOTYPE\"\", without a value, which its page does not have (HRCDRHCDIR7K)"]);
        let at = |syntax: &str, value: &str| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax)).apply(&Line::Set(format!("PROTOTYPE\"{value}\"")), Place::BeforeAll);
        for syntax in ["MF:VC-2.1", "MF:VC-5.0"] {
            assert_eq!(at(syntax, "STRICT"), [""; 0], "{syntax}");
            for value in ["REQUIRED", "RELAXED OPTIONAL", "RELAXED ERROR"] {
                let refused = at(syntax, value);
                assert!(refused.len() == 1 && refused[0].contains("came with Visual COBOL and Enterprise Developer 6.0 (level 21)"), "{syntax} {value}: {refused:?}");
            }
        }
        assert_eq!(at("MF:VC-6.0", "STRICT REQUIRED SEVERE"), [""; 0]);
    }

    /// TRUNCINC is "$SET: Initial" (BRiMJM_KwBhc0QKOTiep9A of Visual COBOL 12.0; "$SET: 最初の行" in
    /// HRCDRHCDIRCC of 11.0): "only allowed on a $SET statement before the first line of COBOL code"
    /// (lEF4ca4sYyeWktZC6C4gow). Later it is refused, though it changes no setting of the options.
    #[test]
    fn truncinc_only_before_the_first_line_bri_mjm() {
        let late = "not before the first line of COBOL code (BRiMJM_KwBhc0QKOTiep9A; Initial: lEF4ca4sYyeWktZC6C4gow)";
        for text in ["TRUNCINC\"12\"", "NOTRUNCINC", "TRUNCINC\"255\""] {
            assert_eq!(refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll), [""; 0], "{text}");
            assert_eq!(refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::Outside), [""; 0], "{text}");
            for place in [Place::BetweenPrograms, Place::InProgram] {
                let refused = refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
                assert!(refused.len() == 1 && refused[0].contains(late), "{text} {place:?}: {refused:?}");
            }
        }
        // The value is still checked first.
        let refused = refusals(Dialect::MicroFocus, Line::Set("TRUNCINC\"7\"".into()), Place::InProgram);
        assert!(refused.len() == 1 && refused[0].contains("8 to 255"), "{refused:?}");
    }

    #[test]
    fn micro_focus_options() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        // CURRENT-DATE (HRCDRHCDIR2C), in upper or lower case; Server Express 2.0 to 5.1 have years of four digits (cyadir), up
        // to 2.2 by default and alone; from 4.0 on the online help has "MMDDYY" as the default (rhcdirb7).
        let form = |syntax: &str, line: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let refused = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (settings.current_date, refused)
        };
        for (line, wanted) in [("NOSPZERO", CurrentDate::MonthFirst), ("CURRENT-DATE\"MMDDYY\"", CurrentDate::MonthFirst), ("current-date\"ddmmyy\"", CurrentDate::DayFirst)] {
            for syntax in ["MF:VC-2.1", "MF:VC-12.0", "MF:OC-4.1", "MF:SX-4.0-SP2", "MF:SX-5.0"] {
                assert_eq!(form(syntax, line), (wanted, vec![]), "{syntax} {line}");
            }
        }
        for syntax in ["MF:SX-2.0", "MF:SX-2.2"] {
            assert_eq!(form(syntax, "NOSPZERO"), (CurrentDate::MonthFirstLongYear, vec![]), "{syntax}");
        }
        for syntax in ["MF:SX-2.0", "MF:SX-2.2", "MF:SX-4.0-SP2", "MF:SX-5.0"] {
            assert_eq!(form(syntax, "CURRENT-DATE\"DDMMYYYY\""), (CurrentDate::DayFirstLongYear, vec![]), "{syntax}");
        }
        for syntax in ["MF:VC-2.1", "MF:VC-12.0", "MF:OC-4.1"] {
            assert!(form(syntax, "CURRENT-DATE\"DDMMYYYY\"").1[0].contains("only Server Express 2.0 to 5.1 have years of four digits (cyadir)"), "{syntax}");
        }
        // MFSYNC aligns COMP, COMP-5 and COMP-X items with SYNC by their size, up to its value; without one it is "4", and
        // NOMFSYNC is the default (HRCDRHCDIR83). NOIBMCOMP, the default too, does not change it.
        for (text, most) in [("", 0), ("MFSYNC", 4), ("MFSYNC\"8\"", 8), ("SYNC\"2\"", 2), ("MFSYNC\"4\" NOMFSYNC", 0), ("MFSYNC\"2\" NOIBMCOMP", 2)] {
            assert_eq!(set(text).synchronizes_up_to, most, "{text}");
        }
        // COMP-6 (HRCDRHCDIR21): "2" is the default; "1" is binary, as COMP.
        let comp_6 = |text: &str| set(text).rules.storage.usage("COMPUTATIONAL-6").cloned();
        for (text, size) in [
            ("", Some(crate::UsageSize::PackedBySign)),
            ("COMP-6\"3\" COMP-6\"2\"", Some(crate::UsageSize::PackedBySign)),
            ("COMP-6\"3\"", Some(crate::UsageSize::TwoDigitsPerByte)),
            ("COMP-6\"1\"", Some(crate::UsageSize::AsComp)),
        ] {
            assert_eq!(comp_6(text), size, "{text}");
        }
        // ACUSYNC pads groups as ACUCOBOL-GT does (GUID-363C40C7), see `layout.rs` of cobaltite-semantics.
        assert!(set("ACUSYNC").synchronizes_groups && !set("").synchronizes_groups);
        assert_eq!(Rules::of(Dialect::MicroFocus).storage.sync.groups_unchanged, Some(true));
        // ACU sets others (GUID-338E190E), and so does DIALECT"ACU". What NOACU sets
        // back after it is not told.
        for text in ["ACU", "DIALECT\"ACU\""] {
            let s = set(text);
            assert!(s.acu && s.displays_on_crt, "{text}");
            assert_eq!(s.rules.storage.embedded_sign, set("SIGN\"ACU\"").rules.storage.embedded_sign, "{text}");
        }
        assert!(!set("NOACU").acu);
        let refused = refusals(Dialect::MicroFocus, Line::Set("ACU NOACU".into()), Place::BeforeAll);
        assert_eq!(refused, [format!("not supported: the option NOACU, {}", point("UDI004", "after ACU, as its page does not tell which directives it sets back"))]);
        // PREPROCESS"window1" with its own directives up to ENDP (HRCDRHCDIR56, BKUIUIWNSYS002).
        let window1 = |text: &str, place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        assert_eq!(window1("PREPROCESS\"window1\" COLOR NOERRQ ENDP NOSEG", Place::BeforeAll), [""; 0]);
        assert_eq!(window1("P(WINDOW1) ENDP NOPREPROCESS", Place::BeforeAll), [""; 0]);
        // AUTOCLOSE: told by its page (BKUIUIWNSYS004), not done yet; a limit of Cobaltite, not a point (UDI060 retired).
        assert_eq!(window1("PREPROCESS\"window1\" AUTOCLOSE ENDP", Place::BeforeAll), ["not supported: the option AUTOCLOSE of \"window1\", as Cobaltite does not yet end the window subsystem at EXIT PROGRAM, which it asks for, so that the next window statement starts it again and shows the background screen and its contents again (BKUIUIWNSYS004)"]);
        assert_eq!(window1("PREPROCESS\"window1\" FOO", Place::BeforeAll).len(), 1);
        // PREPROCESS(cobsql) is read by crate::cobsql (qfm1742952511753), see tests/cobsql.rs.
        assert_eq!(window1("PREPROCESS\"cobsql\" ENDP", Place::BeforeAll), [""; 0]);
        assert_eq!(window1("PREPROCESS\"cobsql\" ENDP", Place::InProgram).len(), 1);
        assert_eq!(window1("PREPROCESS\"window1\"", Place::InProgram).len(), 1);
        // PREPROCESS(PREXML), the XML syntax (BKDIDIXMLOS002); WARN and O of its examples (BKDIDIXMLEIDBC,
        // BKDIDIXMLES007) are not told: the point UDI066, each option on its own (ledger T0496).
        assert_eq!(window1("PREPROCESS(PREXML) ENDP", Place::BeforeAll), [""; 0]);
        let prexml = window1("PREPROCESS(PREXML) WARN ENDP", Place::BeforeAll);
        let why = point("UDI066", "as its examples have it (BKDIDIXMLEIDBC, BKDIDIXMLES007), but no page tells what it does");
        assert_eq!(prexml, [format!("not supported: the option WARN of PREXML, {why}")]);
        assert_eq!(window1("PREPROCESS(PREXML) O(foo.pp) WARN ENDP", Place::BeforeAll).len(), 2);
        // PREPROCESS(BASIS), the BASIS mechanism (HRLHLHCOMP0C; VXx5lDb2L5_aJr7hhpO9UQ of Visual COBOL 12.0), which the
        // preprocessing of the parser does (T0484): from outside the source, without options of its own; in a $SET it
        // cannot be, as BASIS is the first line (HRLHLHCOMP0D).
        assert_eq!(window1("P(BASIS) ENDP", Place::Outside), [""; 0]);
        assert_eq!(window1("PREPROCESS(BASIS)", Place::Outside), [""; 0]);
        let basis = window1("P(BASIS) FOO ENDP", Place::Outside);
        assert!(basis.len() == 1 && basis[0].contains("the option FOO of BASIS"), "{basis:?}");
        for place in [Place::BeforeAll, Place::InProgram] {
            let basis = window1("P(BASIS) ENDP", place);
            assert!(basis.len() == 1 && basis[0].contains("in a $SET") && basis[0].contains("HRLHLHCOMP0D"), "{basis:?}");
        }
        // LIBRARIAN and PANVALET, at both levels (HRCDRHCDIR8W, 93): CopyInclude of the parser includes or
        // ignores -INC and ++INCLUDE; so do TRUNCINC (HRCDRHCDIRCC) and INC-FORMAT (GUID-EDF17D22) count there.
        for text in ["LIBRARIAN", "LIBRARIAN\"1\"", "PANVALET\"2\"", "TRUNCINC\"12\"", "INC-FORMAT\"MAINFRAME\""] {
            assert_eq!(window1(text, Place::BeforeAll), [""; 0], "{text}");
        }
        // TRUNCINC takes 8 to 255 characters (HRCDRHCDIRCC); another value is refused, not ignored.
        for text in ["TRUNCINC\"7\"", "TRUNCINC\"256\"", "TRUNCINC\"X\""] {
            let refused = window1(text, Place::BeforeAll);
            assert!(refused.len() == 1 && refused[0].contains("8 to 255"), "{text}: {refused:?}");
        }
        let s = set("NOTRUNC COMP-5\"1\" CASE defaultbyte(0) RECMODE\"OS390\" ODOSLIDE ibmcomp");
        let run = s.rules.run;
        assert_eq!((run.cuts_binaries, run.wraps_binaries, run.program_names), (Some(false), Some(false), Some(ProgramNames::OuterCase)));
        assert_eq!(s.rules.storage.after_variable_table, Some(AfterTable::Moves));
        assert_eq!(s.rules.storage.signed_binary.as_ref().unwrap().get(1), Some(2));
        assert_eq!(set("CURRENCY-SIGN\"70\"").currency, Some('F'));
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        assert!(plain.initializes_pointers() && plain.fast_init && !Settings::new(Rules::of(Dialect::Ibm)).fast_init);
        let off = set("NOINITPTR NOFASTINIT");
        assert!(!off.initializes_pointers() && !off.fast_init);
        let on = set("NOINITPTR NOFASTINIT INITPTR FASTINIT");
        assert!(on.initializes_pointers() && on.fast_init);
        // What is after CONSTANT is its name and value, not options.
        assert_eq!(set("CONSTANT(MS(1)) NOTRUNC").rules.run.cuts_binaries, Some(false));
        assert_eq!(set("CONSTANT MS(1) CONSTANT FOO \"X\" NOTRUNC").rules.run.cuts_binaries, Some(false));
        // Nothing changes; most are Initial, only before the first line of COBOL code (HRCDRHCDIR0X), as DIALECT"MF" is
        // (HRCDRHCDIR2P), see `micro_focus_dialects` and `micro_focus_late_initial_directives_t0217`.
        let defaults = Line::Set("NOIBMCOMP TRUNC\"ANSI\" COMP-5\"2\" NOMS CHARSET\"ASCII\" WARNING\"3\" NOLIST INITPTR".into());
        assert_eq!(refusals(Dialect::MicroFocus, defaults, Place::BeforeAll), [""; 0]);
        let defaults = Line::Set("TERMPAGE LITVAL-SIZE\"4\" COMP\"BINARY\" NOCOMP NATIVE\"ASCII\" NOOLDBLANKLINE".into());
        assert_eq!(refusals(Dialect::MicroFocus, defaults, Place::BeforeAll), [""; 0]);
        for wrong in ["NOCSI", "LITVAL-SIZE\"5\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
        // OOCTRL: its defaults and the options which change nothing here (HRCDRHCDIR4U); W changes
        // the program, so it is before the first one.
        let defaults = Line::Set("OOCTRL(+A+F-G+L-P+Q+W) OOCTRL(-A-L-Q) ooctrl(+f)".into());
        assert_eq!(refusals(Dialect::MicroFocus, defaults, Place::BeforeAll), [""; 0]);
        assert_eq!(set("NOTRUNC").object_working_storage, None);
        assert_eq!(set("OOCTRL(+W)").object_working_storage, Some(true));
        assert_eq!(set("OOCTRL(+W) OOCTRL(+A-W)").object_working_storage, Some(false));
        // P: the types of parameters for COM, and 31 parameters at most (optrbl of Server Express
        // 4.0 SP2, HRCDRHCDIR4U).
        assert!(!set("NOTRUNC").parameter_types);
        assert!(set("OOCTRL(+P)").parameter_types);
        assert!(!set("OOCTRL(+P) OOCTRL(-P)").parameter_types);
        assert_eq!(set("OOCTRL(+P) OOCTRL(-W)").object_working_storage, Some(false));
        assert_eq!(set("OOCTRL(+W) OOCTRL(+P)").object_working_storage, Some(true));
        // OOCTRL N: 17.4 "Class-body", formats 1 (+N) and 2 (-N), of lrooxt in Object COBOL 4.1.
        assert_eq!(set("OOCTRL(-N)").class_object_paragraph, Some(false));
        assert_eq!(set("OOCTRL(+N)").class_object_paragraph, Some(true));
        assert_eq!(set("OOCTRL(+N-N)").class_object_paragraph, Some(false));
        assert_eq!(set("OOCTRL(+W)").class_object_paragraph, None);
        for (wrong, why) in [
            // The points UDI063 and UDI064 (ledger T0496), with what the registry adds.
            ("OOCTRL(-F)", &point("UDI063", OOCTRL_MINUS_F)[..]),
            ("OOCTRL(+G)", &point("UDI064", OOCTRL_PLUS_G)[..]),
            ("OOCTRL(+P-F)", &point("UDI063", OOCTRL_MINUS_F)[..]),
            ("OOCTRL(+X)", "as the page has no such option"),
            ("OOCTRL(F)", "as its options are each + or - and a letter"),
        ] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert_eq!(all, [format!("not supported: the option {wrong}, {why}")]);
        }
        for wrong in ["COMS85", "FDCLEAR\"2\"", "COMP\"1\"", "FOO", "SSRANGE\"4\"", "TRUNC\"X\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
        // Up to level 12 COMS85 adds to the communication module (atcomm of Server Express 4.0 SP2).
        // The lists of the directives of 2.1 to 4.0 have it too (HRCDRHCDIR22), where it changes nothing: a program with the
        // module is refused (COBCH1895), see `run.communication`. From 5.0 on there is no such directive.
        for (syntax, why) in [("MF:LEVEL-12", None), ("MF:LEVEL-1", None), ("MF:LEVEL-13", None), ("MF:LEVEL-15", None), ("MF:VC-2.1", None), ("MF:VC-2.3-U2", None), ("MF:VC-4.0", None), ("MF:LEVEL-19", None), ("MF:VC-5.0", Some("no directive")), ("MF", Some("from level 13 on (COBCH1895)"))] {
            let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
            rules.syntax = Some(syntax.into());
            let all = Settings::new(rules.into()).apply(&Line::Set("COMS85 NOCOMS85".into()), Place::BeforeAll);
            match why {
                None => assert!(all.is_empty(), "{syntax}: {all:?}"),
                Some(why) => assert!(!all.is_empty() && all.iter().all(|r| r.contains(why)), "{syntax}: {all:?}"),
            }
        }
        // MS, IBM-MS and PC1 set DEFAULTBYTE"0" and ACCEPTREFRESH, which NOMS leaves.
        for text in ["MS", "MS\"2\"", "MS\"1\"", "PC1", "IBM-MS"] {
            let s = set(text);
            assert!(s.ms && s.accept_refresh, "{text}");
            assert_eq!(s.rules.run.first_value, set("DEFAULTBYTE\"0\"").rules.run.first_value, "{text}");
        }
        assert!(!set("MS NOMS").ms && set("MS NOMS").accept_refresh);
        assert!(!set("ACCEPTREFRESH NOACCEPTREFRESH").accept_refresh);
        let storage = |text: &str| set(text).rules.storage.clone();
        let plain = storage("SIGN\"ASCII\"");
        assert_eq!((plain.embedded_sign, plain.default_sign), (Some(crate::EmbeddedSign::Ascii), Some(DefaultSign { leading: false, separate: false })));
        let ibm = storage("SIGN\"EBCDIC\" SIGN\"LEADING-SEPARATE\"");
        assert_eq!((ibm.embedded_sign, ibm.default_sign), (Some(crate::EmbeddedSign::Ebcdic), Some(DefaultSign { leading: true, separate: true })));
        assert_eq!(storage("SIGN\"IBM\" SIGN\"separate\"").default_sign, Some(DefaultSign { leading: false, separate: true }));
        // CHARSET"ASCII" sets SIGN"ASCII" again.
        assert_eq!(storage("SIGN\"EBCDIC\" CHARSET\"ASCII\"").embedded_sign, Some(crate::EmbeddedSign::Ascii));
        for (value, signs) in [("acu", crate::EmbeddedSign::Acu), ("mbp", crate::EmbeddedSign::Mbp), ("realia", crate::EmbeddedSign::Realia), ("ncr", crate::EmbeddedSign::Ncr), ("vax", crate::EmbeddedSign::Vax)] {
            assert_eq!(storage(&format!("SIGN\"{value}\"")).embedded_sign, Some(signs), "{value}");
        }
        // CHARSET"EBCDIC" is taken; NATIVE"EBCDIC" too, also without it, and CHARSET"ASCII"
        // sets NATIVE"ASCII" at once (HRCDRHCDIR4I).
        assert_eq!((storage("CHARSET\"EBCDIC\"").ebcdic, storage("CHARSET\"ASCII\"").ebcdic), (Some(true), Some(false)));
        assert!(set("NATIVE\"EBCDIC\"").native_ebcdic && !set("NATIVE\"EBCDIC\" CHARSET\"ASCII\"").native_ebcdic);
        // Group 2 of the directives of the dialects of the mainframe.
        let host = set("NODYNAM MAPNAME BYTE-MODE-MOVE HOSTCONTZERO RDW ZWB SYSPUNCH\"80\"");
        assert!(host.ignores_cancel && host.maps_names && host.byte_mode_move && host.length_from_catalog && host.record_words);
        assert_eq!(host.moves_overlapping(), Some(true));
        let back = set("NODYNAM MAPNAME BYTE-MODE-MOVE HOSTCONTZERO RDW DYNAM NOMAPNAME NOBYTEMODEMOVE NOHOSTCONTZERO NORDW NOZWB");
        assert!(!back.ignores_cancel && !back.maps_names && !back.byte_mode_move && !back.length_from_catalog && !back.record_words);
        assert_eq!((back.moves_overlapping(), Settings::new(Rules::of(Dialect::Ibm)).moves_overlapping()), (Some(false), None));
        // HOSTFD is taken (HRCDRHCDIR8S): what it does with a record area outside OPEN is UFI039 and UFI040.
        for (line, taken) in [("HOSTFD", true), ("NOHOSTFD", false), ("HOSTFD DIALECT\"MF\"", true), ("HOSTFD NOHOSTFD", false)] {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus));
            assert_eq!(settings.apply(&Line::Set(line.into()), Place::BeforeAll), Vec::<String>::new(), "{line}");
            assert_eq!(settings.hostfd, taken, "{line}");
            assert_eq!(set(line).hostfd, taken, "{line}");
        }
        for wrong in ["INDD\"SYSIN 0 R\"", "OUTDD\"SYSOUT 121 X\"", "SYSPUNCH\"0\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
        // Group 3.
        let host = set("ARITHMETIC\"VSC2\" TRACE REPORTLINE\"132\" NOSEG RECMODE\"OSVS\" OSVS DOSVS MVS OS390 ENTCOBOL COBOL370\"1\" VSC2\"2\" DBCS\"2\" DBCSSOSI\"14\" \"15\"");
        assert!(host.has_host_arithmetic() && !host.ignores_trace() && host.longest_report_line() == Some(132));
        assert_eq!((host.rules.run.precision, host.rules.run.renews_segments, host.rules.run.record_lengths), (Some(crate::Precision::Limited), Some(false), Some(crate::RecordLengths::ByRecords)));
        assert_eq!(set("ARITHMETIC\"OS390\"").rules.run.precision, Some(crate::Precision::Limited31));
        // Appendix D of GC26-3857-3 (pp. 419-421), to which HRLHLPDF603S005 points.
        let osvs = set("ARITHMETIC\"OSVS\"");
        assert!(osvs.has_host_arithmetic() && osvs.rules.run.precision == Some(crate::Precision::OsVs) && osvs.rules.run.max_digits == Some(18));
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        assert!(!plain.has_host_arithmetic() && plain.ignores_trace() && plain.longest_report_line() == Some(256));
        assert!(Settings::new(Rules::of(Dialect::Ibm)).ignores_trace() && Settings::new(Rules::of(Dialect::Ibm)).longest_report_line().is_none());
        assert!(set("RTNCODE-TYPE\"COMP5\"").return_code_comp5 && !set("RTNCODETYPE\"COMP5\" RTNCODETYPE\"COMP\"").return_code_comp5);
        assert_eq!((plain.comma_in_xml, plain.comma_in_json), (true, false));
        assert_eq!((set("DPCINDATA\"JSON\"").comma_in_xml, set("DPCINDATA\"JSON\"").comma_in_json), (false, true));
        assert_eq!((set("DPC-IN-DATA\"ALL\"").comma_in_xml, set("NODPCINDATA").comma_in_xml), (true, false));
        for wrong in ["BS2000", "SWITCHTYPE\"3\"", "RTNCODETYPE\"COMP6\"", "DPCINDATA\"XYZ\"", "REPORTLINE\"0\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
        assert_eq!(mapped_name("1ST-PROGRAM"), "AST0PROG");
        assert_eq!((mapped_name("0AB"), mapped_name("9-Z"), mapped_name("PROG")), ("JAB".into(), "I0Z".into(), "PROG".into()));
    }

    /// How Micro Focus writes directives (HRCDRHCDIR0X, HHBUCHCOMP08, HRCDRHCDIR24 and GUID-57C303C9 of
    /// Visual COBOL 11.0): parentheses as quotes, without spaces in them, a slash before a name, no
    /// period at the end, and CONSTANT and DEFINE with a name and a value.
    #[test]
    fn micro_focus_forms() {
        let set = |text: &str| with(Dialect::MicroFocus, Line::Set(text.into()));
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        assert_eq!(set("CHARSET(EBCDIC)").rules.storage.ebcdic, set("CHARSET\"EBCDIC\"").rules.storage.ebcdic);
        assert!(set("CHARSET(EBCDIC)").rules.storage.ebcdic == Some(true));
        assert!(set("DPC-IN-DATA(ALL)").comma_in_json && set("/DPC-IN-DATA\"ALL\" /NOTRUNC").comma_in_json);
        let all = settings("/NOTRUNC COPYEXT(CPY,CBL) X\"a b\"").unwrap();
        assert_eq!((all[0].name.as_str(), all[0].slashed, all[1].whole.as_slice(), all[1].arguments.len()), ("NOTRUNC", true, &["CPY,CBL".to_string()][..], 2));
        assert_eq!((all[2].whole.as_slice(), all[2].spaced), (&["A B".to_string()][..], false));
        assert!(refused("CHARSET( EBCDIC X )")[0].contains("cannot have spaces"), "{:?}", refused("CHARSET( EBCDIC X )"));
        assert!(refused("NOTRUNC.")[0].contains("ends with a period"));
        assert_eq!(refusals(Dialect::Ibm, Line::Process("NOTRUNC /ARITH(EXTEND)".into()), Place::BeforeAll), ["not understood as options: /ARITH(EXTEND)"]);
        assert!(refused("CONSTANT SIGN 5 NOTRUNC")[0].ends_with("as the value has to be in parentheses or quotes"));
        for good in ["CONSTANT A (5)", "CONSTANT A \"x y\"", "CONSTANT A(0)", "CONSTANT EXP_DATE (2024)", "CONSTANT(A \"B\")", "CONSTANT(A(5))", "CONSTANT (A \"x y\")", "CONSTANT(A(5)) NOTRUNC", "/CONSTANT(EXP_DATE (2024))", "DEFINE X (TRUE)", "DEFINE X (false)", "DEFINE X (-3)", "DEFINE X \"a\""] {
            assert_eq!(refused(good), [""; 0], "{good}");
        }
        for (wrong, why) in [
            ("CONSTANT A 5", "the value has to be in parentheses or quotes"),
            ("CONSTANT A (1.5)", "0 or a positive integer"),
            ("CONSTANT A (-1)", "0 or a positive integer"),
            ("CONSTANT(A 5)", "the value has to be in parentheses or quotes"),
            ("CONSTANT(A)", "the value has to be in parentheses or quotes"),
            ("CONSTANT(A(1.5))", "0 or a positive integer"),
            ("CONSTANT(A(5) B(6))", "the name in the parentheses"),
            ("DEFINE(A \"B\")", "the name in the parentheses"),
            ("DEFINE(A(5))", "the name in the parentheses"),
            ("DEFINE X (1.5)", "an integer, TRUE or FALSE"),
            ("DEFINE", "without a name"),
        ] {
            let all = refused(wrong);
            assert!(all.len() == 1 && all[0].contains(why), "{wrong}: {all:?}");
        }
        assert_eq!(set("DEFAULTBYTE\"64\"").rules.run.first_value, Some(crate::FirstValue::Byte(64)));
        // FOLD-CALL-NAME"LOWER" with NOCASE, in any order.
        for text in ["FOLDCALLNAME\"LOWER\"", "CASE NOCASE FOLDCALLNAME\"LOWER\"", "NOCASE FOLD-CALL-NAME\"LOWER\""] {
            assert_eq!(set(text).rules.run.program_names, Some(ProgramNames::LowerCase), "{text}");
        }
        for text in ["FOLDCALLNAME\"LOWER\" NOFOLDCALLNAME", "FOLDCALLNAME\"LOWER\" FOLDCALLNAME\"UPPER\""] {
            assert_eq!(set(text).rules.run.program_names, Some(ProgramNames::AnyCase), "{text}");
        }
        // With CASE, in any order too: all names are folded but that of SET ... TO ENTRY (HRCDRHCDIR3F of Visual COBOL 11.0).
        for (text, names) in [
            ("CASE", ProgramNames::OuterCase),
            ("FOLDCALLNAME\"LOWER\" CASE", ProgramNames::LowerCaseButSet),
            ("CASE FOLDCALLNAME\"LOWER\"", ProgramNames::LowerCaseButSet),
            ("CASE FOLDCALLNAME\"LOWER\" FOLDCALLNAME\"UPPER\"", ProgramNames::UpperCaseButSet),
            ("CASE FOLDCALLNAME\"UPPER\" NOFOLDCALLNAME", ProgramNames::OuterCase),
            ("CASE FOLDCALLNAME\"LOWER\" NOCASE", ProgramNames::LowerCase),
            ("CASE FOLDCALLNAME\"UPPER\" NOCASE", ProgramNames::AnyCase),
            ("FOLDCALLNAME\"LOWER\" CASE NOCASE NOFOLDCALLNAME", ProgramNames::AnyCase),
            ("FOLDCALLNAME\"LOWER\" CASE NOFOLDCALLNAME", ProgramNames::OuterCase),
            // DIALECT"ENTCOBOL" sets FOLD-CALL-NAME"UPPER".
            ("CASE DIALECT\"ENTCOBOL\"", ProgramNames::UpperCaseButSet),
        ] {
            assert_eq!(set(text).rules.run.program_names, Some(names), "{text}");
        }
        assert_eq!(set("DEFAULTBYTE\"32\"").rules.run.first_value, Some(crate::FirstValue::Byte(32)));
        // What follows still counts.
        assert!(refused("CONSTANT A 5 NOTRUNC").len() == 1 && set("CONSTANT A (5) NOTRUNC").rules.run.cuts_binaries == Some(false));
        for (wrong, why) in [("SEQUENTIAL\"ANSI\"", "HRCDRHCDIR5X"), ("DEFAULTBYTE\"255\"", "from 0 to 254"), ("DECLARE\"3\"", "1 or 2")] {
            assert!(refused(wrong)[0].contains(why), "{wrong}: {:?}", refused(wrong));
        }
    }

    /// MF"n", MFLEVEL"n" and LANGLEVEL"n" (HRCDRHCDIR4E): the levels from 1 to that of the release. Up to 10 data names are cut
    /// to 30 characters; 7 sets DBCS"2", those above it DBCS"3" and DBSPACE. Up to 7 NODBSPACE is the default (HRCDRHCDIR2J).
    #[test]
    fn micro_focus_levels_hrcdrhcdir4e_hrcdrhcdir2j() {
        let applied = |syntax: &str, line: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let out = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (settings, out)
        };
        for name in ["MF", "MFLEVEL", "LANGLEVEL"] {
            for level in 1..=24 {
                let (s, out) = applied("MF", &format!("NOMF {name}\"{level}\""));
                assert_eq!(out, Vec::<String>::new(), "{name} {level}");
                let dbcs = match level {
                    1..=6 => None,
                    7 => Some(2),
                    _ => Some(3),
                };
                assert_eq!((s.no_mf, s.cuts_data_names(), s.dbcs, s.dbcs_space), (false, level <= 10, dbcs, level > 7), "{name} {level}");
            }
            // From 15 on nothing else changes: the words are those of the grammars. From 11 on INITIALIZE leaves pointers (HRLHLHPDF90B).
            assert!(applied("MF", &format!("{name}\"15\"")).0.does_same(&Settings::new(Rules::of(Dialect::MicroFocus).with_syntax("MF"))), "{name}");
            let refused = |syntax: &str, value: &str| {
                let expected = format!("not supported: the option {name}\"{value}\", as its value is a level from 1 to that of the release, 24 at most (HRCDRHCDIR4E)");
                let (s, out) = applied(syntax, &format!("{name}\"{value}\""));
                assert_eq!(out, [expected], "{syntax} {name} {value}");
                assert!(s.does_same(&Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax))), "{syntax} {name} {value}");
            };
            for value in ["0", "25", "256", "+7", "X"] {
                refused("MF", value);
            }
        }
        // At the levels 10 and 11 the last is 10, as 11 needs EARLY-RELEASE (cyadir), but in the list of DIALECT"MF".
        for syntax in ["MF:OC-4.1", "MF:LEVEL-11", "MF:SX-2.0", "MF:SX-2.2"] {
            let expected = "not supported: the option MF\"11\", as it cannot be set unless EARLY-RELEASE has been, which is not supported, and the default is \"10\" (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1)";
            assert_eq!(applied(syntax, "MF\"11\"").1, [expected], "{syntax}");
        }
        for syntax in ["MF:NE-3.0", "MF:NE-3.1"] {
            let expected = "not supported: the option MF\"11\", as it needs EARLY-RELEASE in the books of the other products of level 11 (cyadir of Server Express 1.0 to 2.2 SP1), and no book of the directives of Net Express 3.0 or 3.1 was found which would tell whether it does here";
            assert_eq!(applied(syntax, "MF\"11\"").1, [expected], "{syntax}");
        }
        // The products of level 11 cut no names: their page of MF does not say so (cyadir), and a word may have 31 characters
        // (lrclan). Those of level 12 do (rhcdir4e); those up to level 10 have words of 30 characters at most (lrclan of OC4.1).
        for (syntax, only_30, cuts) in [
            ("MF:LEVEL-9", true, false), ("MF:COBOL-3.2", true, false), ("MF:OC-4.1", true, false), ("MF:SX-2.0", false, false), ("MF:NE-3.1", false, false),
            ("MF:SX-2.2", false, false), ("MF:SX-5.0", false, true), ("MF:VC-2.1", false, true), ("MF", false, true),
        ] {
            let level = if syntax == "MF:LEVEL-9" { 9 } else { 10 };
            let settings = applied(syntax, &format!("MF\"{level}\"")).0;
            assert_eq!((settings.allows_only_30_characters(), settings.cuts_data_names()), (only_30, cuts), "{syntax}");
        }
        // Only the products of the levels 1 and 2 have ALPHABETIC without lower case (compatibility-guide-90); with the directive
        // in a later one ANS85 tells it (HRCDRHCDIR18, cyadir).
        for (syntax, line, upper) in [("MF:LEVEL-1", "", true), ("MF:LEVEL-2", "", true), ("MF:LEVEL-3", "", false), ("MF", "MF\"1\"", false), ("MF:OC-4.1", "MF\"2\"", false)] {
            assert_eq!(applied(syntax, line).0.alphabetic_is_upper_case(), upper, "{syntax} {line}");
        }
        // DIALECT with MF, MF"11" or NOMF in its list takes the place of a level before it (HRCDRHCDIRB7, HRCDRHCDIRB0, cyadir).
        for (syntax, dialect) in [("MF", "MF"), ("MF", "ANS85"), ("MF:SX-2.0", "MF"), ("MF:SX-2.2", "MF"), ("MF:SX-5.0", "MF"), ("MF:VC-2.1", "MF")] {
            let (s, out) = applied(syntax, &format!("MF\"9\" DIALECT\"{dialect}\""));
            assert_eq!((out, s.given_mf_level), (Vec::<String>::new(), None), "{syntax} {dialect}");
        }
        // By the release: its own level is the last.
        for (syntax, own) in [("MF:OC-4.1", 10), ("MF:SX-2.2", 10), ("MF:SX-4.0-SP2", 12), ("MF:VC-2.3", 18), ("MF:VC-4.0", 19), ("MF:VC-10.0", 23), ("MF:VC-12.0", 24)] {
            assert_eq!(applied(syntax, &format!("MF\"{own}\"")).1, Vec::<String>::new(), "{syntax}");
            assert_eq!(applied(syntax, &format!("MF\"{}\"", own + 1)).1.len(), 1, "{syntax}");
        }
        // The last one counts.
        let of = |line: &str| {
            let s = applied("MF", line).0;
            (s.cuts_data_names(), s.dbcs_space)
        };
        assert_eq!(of("MF\"9\" MF\"12\""), (false, true));
        // NODBSPACE is only the default up to 7: a directive which tells DBSPACE counts, before or after.
        for line in ["DBSPACE MF\"6\"", "MF\"6\" DBSPACE", "MF\"8\" MF\"6\"", "DBCS\"2\" MF\"7\""] {
            assert_eq!(of(line), (true, true), "{line}");
        }
        assert_eq!(of("NODBSPACE LANGLEVEL\"8\""), (true, true));
    }

    /// MF without a level: "sets MF"10"" with the products of the levels 10 and 11 (cyadir of Object COBOL 4.1 and Server Express
    /// 1.0 to 2.2 SP1). With the others, whose page HRCDRHCDIR4E does not tell it, the point UDI070 where it could change something.
    #[test]
    fn micro_focus_without_a_level_cyadir_hrcdrhcdir4e() {
        let applied = |syntax: &str, level: &str, line: &str| {
            let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
            rules.unspecified.take(level).unwrap();
            let mut settings = Settings::new(Arc::new(rules));
            let out = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (out, (settings.given_mf_level, settings.dbcs, settings.dbcs_space, settings.no_mf))
        };
        for name in ["MF", "MFLEVEL", "LANGLEVEL"] {
            // LANGLEVEL is a directive from 2.1 on only.
            let is_there = |syntax: &str| name != "LANGLEVEL" || Rules::of(Dialect::MicroFocus).with_syntax(syntax).mf_level().is_none_or(|l| l >= 16);
            assert_eq!(applied("MF:OC-4.1", "refuse", name).0.is_empty(), name != "LANGLEVEL", "{name}");
            for syntax in ["MF:OC-4.1", "MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-10", "MF:LEVEL-11"].into_iter().filter(|s| is_there(s)) {
                for before in ["", "MF\"7\" ", "NODBCS NODBSPACE ", "NOMF "] {
                    assert_eq!(applied(syntax, "refuse", &format!("{before}{name}")), (vec![], (Some(10), Some(3), true, false)), "{syntax} {before}{name}");
                }
            }
            // Nothing which it could change was given.
            for before in ["", "NOMF ", "DBCS\"3\" ", "MF\"24\" "] {
                let (out, (.., no_mf)) = applied("MF", "refuse", &format!("{before}{name}"));
                assert_eq!((out, no_mf), (vec![], false), "{before}{name}");
            }
            for (syntax, own) in [("MF", 24), ("MF:NE-3.0", 11), ("MF:NE-3.1", 11), ("MF:SX-4.0-SP2", 12), ("MF:LEVEL-14", 14), ("MF:VC-2.3", 18), ("MF:VC-11.0", 24)].into_iter().filter(|(s, _)| is_there(s)) {
                for before in ["MF\"9\"", "DBCS\"2\"", "NODBCS", "NODBSPACE"] {
                    let line = format!("{before} {name}");
                    let start = format!("not supported: the option {name}, after a level, DBCS or DBSPACE which it could change, as no page tells what it sets without a level (HRCDRHCDIR4E) (UDI070 unspecified.directives.mf-without-level, unknown: ");
                    for level in ["refuse", "measured"] {
                        let (out, _) = applied(syntax, level, &line);
                        assert!(matches!(out.as_slice(), [one] if one.starts_with(&start)), "{syntax} {level} {line}: {out:?}");
                    }
                    crate::unspecified::take_reached();
                    assert_eq!(applied(syntax, "UDI070=unguaranteed", &line), (vec![], (Some(own), Some(3), true, false)), "{syntax} {line}");
                    let noticed: Vec<String> = crate::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect();
                    assert_eq!(noticed, ["UDI070"], "{syntax} {line}");
                }
            }
        }
    }

    /// The reading of the source and the settings agree on what MF without a level does to DBSPACE (cyadir, HRCDRHCDIR2J).
    #[test]
    fn micro_focus_without_a_level_dbspace_cyadir_hrcdrhcdir2j() {
        for (version, level) in [("OC-4.1", (10, true)), ("SX-2.2", (10, true)), ("LEVEL-11", (10, true)), ("NE-3.1", (11, false)), ("SX-5.0", (12, false)), ("LEVEL-7", (7, false))] {
            assert_eq!(mf_alone(Some(version)), level, "{version}");
        }
        assert_eq!(mf_alone(None), (24, false));
        for syntax in ["MF", "MF:SX-2.2", "MF:LEVEL-7", "MF:LEVEL-8", "MF:LEVEL-9", "MF:VC-2.1"] {
            let version = syntax.strip_prefix("MF:");
            for before in ["", "NODBSPACE", "DBSPACE", "MF\"7\"", "MF\"6\" DBSPACE"] {
                let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
                rules.unspecified.take("UDI070=unguaranteed").unwrap();
                let mut settings = Settings::new(Arc::new(rules));
                assert_eq!(settings.apply(&Line::Set(before.into()), Place::BeforeAll), Vec::<String>::new(), "{syntax} {before}");
                let (is_on, is_given) = (settings.dbcs_space, settings.dbcs_space_given);
                let read = dbspace_by_mf_alone(version, is_on, is_given).map_or((is_on, is_given), |on| (on, true));
                assert_eq!(settings.apply(&Line::Set("MF".into()), Place::BeforeAll), Vec::<String>::new(), "{syntax} {before}");
                assert_eq!((settings.dbcs_space, settings.dbcs_space_given), read, "{syntax} {before}");
            }
        }
    }

    /// DBSPACE by the level of the product. Level 8 starts with NODBSPACE, and DBCS"2", SAA, VSC2 above 1 and COBOL370 set it with each product (help of Microsoft
    /// COBOL 5.0); level 9 starts with DBSPACE (changes.1 of COBOL 3.2), and SAA, VSC2 and COBOL370 set it (system-reference-2-35 of
    /// B2433-90046). MF"n" does not touch it in both. From level 10 on MF"n" does (cyadir of Object COBOL 4.1, HRCDRHCDIR2J).
    #[test]
    fn micro_focus_dbspace_by_product_dbspace_8_9_changes_1_system_reference_2_35_cyadir() {
        let of = |syntax: &str, line: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            assert_eq!(settings.apply(&Line::Set(line.into()), Place::BeforeAll), Vec::<String>::new(), "{syntax} {line}");
            settings.dbcs_space
        };
        for (syntax, on) in [("MF:LEVEL-7", false), ("MF:LEVEL-8", false), ("MF:LEVEL-9", true), ("MF:COBOL-3.2", true), ("MF:OC-4.1", true), ("MF:LEVEL-11", true), ("MF", true)] {
            assert_eq!(of(syntax, ""), on, "{syntax}");
            assert!(of(syntax, "NODBSPACE DBSPACE") && !of(syntax, "DBSPACE NODBSPACE"), "{syntax}");
        }
        for name in ["MF", "MFLEVEL"] {
            for level in 1..=8 {
                assert!(!of("MF:LEVEL-8", &format!("{name}\"{level}\"")), "{name} {level}");
                assert!(of("MF:LEVEL-8", &format!("DBSPACE {name}\"{level}\"")), "{name} {level}");
                assert!(of("MF:LEVEL-9", &format!("{name}\"{level}\"")) && !of("MF:LEVEL-9", &format!("NODBSPACE {name}\"{level}\"")), "{name} {level}");
            }
            assert!(!of("MF:LEVEL-9", &format!("NODBSPACE {name}\"9\"")) && of("MF:OC-4.1", &format!("NODBSPACE {name}\"8\"")), "{name}");
            assert!(!of("MF:OC-4.1", &format!("{name}\"7\"")), "{name}");
            // Without a level it sets nothing that could change: not the point UDI070.
            for syntax in ["MF:LEVEL-8", "MF:LEVEL-9"] {
                assert!(!of(syntax, &format!("NODBSPACE {name}")) && of(syntax, &format!("DBSPACE {name}")), "{syntax} {name}");
            }
        }
        // VSC2 and COBOL370 by their pages: the helps of Microsoft COBOL 4.5 and 5.0, system-reference-2-33 and 2-44, cyadir, HRCDRHCDIR76 and HRCDRHCDIR8L.
        for syntax in ["MF:LEVEL-7", "MF:LEVEL-8", "MF:LEVEL-9", "MF:OC-4.1", "MF:SX-2.2", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-11.0", "MF"] {
            let level = Rules::of(Dialect::MicroFocus).with_syntax(syntax).mf_level().unwrap_or(24);
            let has = |line: &str| match line {
                "SAA\"1\"" | "SAA\"2\"" | "VSC2\"4\"" => level > 7,
                "COBOL370\"2\"" => level > 9,
                _ => true,
            };
            let all = ["DBCS\"2\"", "SAA", "SAA\"1\"", "SAA\"2\"", "VSC2\"2\"", "VSC2\"3\"", "VSC2\"4\"", "VSC2", "COBOL370", "COBOL370\"1\"", "COBOL370\"2\""];
            for line in all.into_iter().filter(|l| has(l)) {
                assert!(of(syntax, &format!("NODBSPACE {line}")) && !of(syntax, &format!("{line} NODBSPACE")), "{syntax} {line}");
            }
            for line in ["DBCS\"3\"", "VSC2\"1\"", "XOPEN", "NODBCS", "NOVSC2"] {
                assert!(!of(syntax, &format!("NODBSPACE {line}")), "{syntax} {line}");
            }
        }
    }

    /// Each directive which sets DBCS or DBSPACE, by product, behind NODBCS NODBSPACE, before them, and beside DBCS"3" (HRCDRHCDIR2I, 2J, 4E, 4J, 76, 7E, 8L, 8V, 8Y,
    /// 91, 97 and 9D; cyadir; system-reference-2-33 to 2-45; the helps of Microsoft COBOL 4.5 and 5.0).
    #[test]
    fn micro_focus_what_sets_dbcs_and_dbspace_hrcdrhcdir2i_hrcdrhcdir76_hrcdrhcdir9d_hrcdrhcdir91_hrcdrhcdir8y() {
        const BOTH_2: (Option<u8>, bool) = (Some(2), true);
        const BOTH_3: (Option<u8>, bool) = (Some(3), true);
        const NOTHING: (Option<u8>, bool) = (Some(0), false);
        let of = |syntax: &str, line: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            assert_eq!(settings.apply(&Line::Set(line.into()), Place::BeforeAll), Vec::<String>::new(), "{syntax} {line}");
            (settings.dbcs, settings.dbcs_space)
        };
        for syntax in ["MF:LEVEL-7", "MF:LEVEL-8", "MF:LEVEL-9", "MF:OC-4.1", "MF:SX-2.2", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-4.0", "MF:VC-11.0", "MF"] {
            let level = Rules::of(Dialect::MicroFocus).with_syntax(syntax).mf_level().unwrap_or(24);
            let mut lines = vec![
                ("SAA", BOTH_2), ("VSC2", BOTH_2), ("VSC2\"3\"", BOTH_2), ("VSC2\"1\"", NOTHING), ("NOVSC2", NOTHING),
                ("VSC2\"2\"", (Some(if level < 9 { 1 } else { 2 }), true)), ("COBOL370", BOTH_3), ("COBOL370\"1\"", BOTH_3),
                ("XOPEN", (Some(3), false)), ("XOPEN\"4\"", (Some(3), false)), ("XOPEN\"3\"", NOTHING), ("NCHAR", (Some(0), true)), ("JAPANESE\"2\"", (Some(0), true)),
                ("DBCS\"1\"", (Some(1), false)), ("DBCS\"2\"", BOTH_2), ("DBCS\"3\"", (Some(3), false)), ("MF\"6\"", NOTHING), ("MF\"7\"", (Some(2), false)),
            ];
            if level > 7 {
                lines.extend([("MF\"8\"", (Some(3), level > 9)), ("SAA\"1\"", BOTH_2), ("VSC2\"4\"", BOTH_2)]);
            }
            if level > 9 {
                lines.push(("COBOL370\"2\"", BOTH_3));
            }
            if level > 11 {
                lines.extend([("ENTCOBOL", BOTH_3), ("OS390", BOTH_3), ("MVS", BOTH_3), ("NOENTCOBOL", NOTHING), ("NOOS390", NOTHING), ("NOMVS", NOTHING)]);
            }
            for (line, expected) in lines {
                assert_eq!(of(syntax, &format!("NODBCS NODBSPACE {line}")), expected, "{syntax} {line}");
                assert_eq!(of(syntax, &format!("{line} NODBCS NODBSPACE")), NOTHING, "{syntax} {line}");
                // The last one counts for each of the two by itself.
                if !line.starts_with("NCHAR") && !line.starts_with("JAPANESE") {
                    assert_eq!(of(syntax, &format!("NODBSPACE {line} DBCS\"3\"")), (Some(3), expected.1), "{syntax} {line}");
                }
            }
        }
        // They do not count as DBCS given, which excludes NCHAR (HRCDRHCDIR4J).
        assert_eq!(of("MF", "ENTCOBOL NCHAR"), BOTH_3);
    }

    /// A directive or a value which the book of the product does not have is refused, with what to write: ENTCOBOL, OS390 and MVS before level 12 (cyadir),
    /// COBOL370"2" before level 10 (system-reference-2-33; help of Microsoft COBOL 5.0), VSC2"4" and SAA with a value before level 8 (help of Microsoft COBOL 4.5).
    #[test]
    fn micro_focus_directives_which_a_book_does_not_have_cyadir_system_reference_2_33() {
        let refused = |syntax: &str, form: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            settings.apply(&Line::Set(form.into()), Place::BeforeAll)
        };
        let products = [("MF:LEVEL-6", 6), ("MF:LEVEL-7", 7), ("MF:LEVEL-8", 8), ("MF:LEVEL-9", 9), ("MF:COBOL-3.2", 10), ("MF:OC-4.1", 10), ("MF:NE-3.0", 11), ("MF:SX-2.2", 11), ("MF:SX-4.0-SP1", 12), ("MF:SX-4.0-SP2", 12), ("MF:LEVEL-14", 14), ("MF:VC-2.1", 16), ("MF", 24)];
        for (form, first, write) in [
            ("ENTCOBOL", 12, "leave it out"), ("OS390", 12, "leave it out"), ("MVS", 12, "leave it out"), ("NOENTCOBOL", 12, "leave it out"), ("NOOS390", 12, "leave it out"), ("NOMVS", 12, "leave it out"),
            ("COBOL370\"2\"", 10, "write COBOL370"), ("VSC2\"4\"", 8, "write VSC2\"3\""), ("SAA\"1\"", 8, "write SAA"), ("SAA\"2\"", 8, "write SAA"),
            ("COBOL370", 0, ""), ("COBOL370\"1\"", 0, ""), ("VSC2", 0, ""), ("VSC2\"3\"", 0, ""), ("SAA", 0, ""),
        ] {
            for (syntax, level) in products {
                let out = refused(syntax, form);
                assert_eq!(out.is_empty(), level >= first, "{syntax} {form}: {out:?}");
                let start = format!("not supported: the option {form}, which came with level {first}: ");
                assert!(out.iter().all(|t| t.starts_with(&start) && t.ends_with(&format!("so {write}"))), "{syntax} {form}: {out:?}");
            }
        }
    }

    /// CONVSPACE came with level 9 (system-reference-2-34 of B2433-90046; the list of directives of the help of Microsoft COBOL 5.0 has none): refused before.
    #[test]
    fn micro_focus_convspace_from_level_9_system_reference_2_34() {
        for syntax in ["MF:LEVEL-1", "MF:LEVEL-7", "MF:LEVEL-8", "MF:LEVEL-9", "MF:COBOL-3.2", "MF:OC-4.1", "MF:NE-3.0", "MF:SX-4.0-SP2", "MF:LEVEL-14", "MF:VC-2.1", "MF"] {
            let is_there = !["MF:LEVEL-1", "MF:LEVEL-7", "MF:LEVEL-8"].contains(&syntax);
            for form in ["CONVSPACE", "NOCONVSPACE"] {
                let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
                let out = settings.apply(&Line::Set(form.into()), Place::BeforeAll);
                assert_eq!(out.is_empty(), is_there, "{syntax} {form}: {out:?}");
                assert!(out.iter().all(|t| t.starts_with(&format!("not supported: the option {form}, which came with level 9: ")) && t.ends_with("so leave it out")), "{syntax} {form}: {out:?}");
            }
        }
    }

    /// INITIALIZE where the books do not tell whether it sets pointers and object references: UDI071 at level 14, where lhpdf90b of
    /// REUZE Developer 6.0d and HRLHLHPDF90B of Studio Enterprise Edition 6.0 do not agree; UDI072 for object references up to
    /// level 11 (lrpdf9).
    #[test]
    fn micro_focus_initialize_asks_udi071_udi072_lhpdf90b_lrpdf9() {
        for (syntax, pointers, objects, code) in [
            ("MF:LEVEL-14", true, false, Some("UDI071")), ("MF:LEVEL-14", false, true, Some("UDI071")), ("MF:LEVEL-13", true, false, Some("UDI071")), ("MF:LEVEL-14", false, false, None),
            ("MF:SX-2.2", false, true, Some("UDI072")), ("MF:OC-4.1", true, true, Some("UDI072")), ("MF:NE-3.0", false, true, Some("UDI072")), ("MF:SX-2.2", true, false, None),
            ("MF:SX-5.0", true, true, None), ("MF:LEVEL-15", true, true, None), ("MF", true, true, None),
        ] {
            let asked = |level: &str| {
                let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
                rules.unspecified.take(level).unwrap();
                Settings::new(Arc::new(rules)).initialize_asks("A", pointers, objects)
            };
            for level in ["refuse", "measured"] {
                match (asked(level), code) {
                    (Ok(()), None) => {}
                    (Err(why), Some(code)) if why.starts_with("not supported: INITIALIZE of A, ") && why.contains(&format!("({code} ")) => {}
                    (other, _) => panic!("{syntax} {level}: {other:?}"),
                }
            }
            crate::unspecified::take_reached();
            assert_eq!(asked("unguaranteed"), Ok(()), "{syntax}");
            let noticed: Vec<String> = crate::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect();
            assert_eq!(noticed, code.map(String::from).into_iter().collect::<Vec<_>>(), "{syntax}");
        }
    }

    /// Whether INITIALIZE sets pointers: from MF15 on unless NOINITPTR is given, below it only with INITPTR (HRLHLHPDF90B,
    /// GUID-71314EC2); always with those of level 12 (lhpdf90b), and at 14 once UDI071 is accepted; never up to level 11 (lrpdf9).
    #[test]
    fn micro_focus_pointers_by_level_hrlhlhpdf90b_guid_71314ec2() {
        for (syntax, line, sets) in [
            ("MF", "", true), ("MF", "MF\"15\"", true), ("MF", "MF\"14\"", false), ("MF", "NOMF", false), ("MF", "DIALECT\"ANS85\"", false),
            ("MF", "MF\"14\" DIALECT\"MF\"", true), ("MF", "MF\"14\" INITPTR", true), ("MF", "INITPTR MF\"14\"", true), ("MF", "NOINITPTR MF\"15\"", false),
            ("MF:LEVEL-15", "", true), ("MF:LEVEL-15", "MF\"14\"", false), ("MF:VC-2.1", "MF\"14\"", false), ("MF:VC-2.3", "", true),
            ("MF:LEVEL-14", "", true), ("MF:SX-4.0-SP2", "MF\"9\"", true), ("MF:NE-5.1", "NOMF", true),
            ("MF:SX-2.2", "", false), ("MF:NE-3.0", "", false), ("MF:OC-4.1", "", false),
        ] {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            assert_eq!(settings.apply(&Line::Set(line.into()), Place::BeforeAll), Vec::<String>::new(), "{syntax} {line}");
            assert_eq!(settings.initializes_pointers(), sets, "{syntax} {line}");
        }
    }

    /// The names of 11.0 ("What was new in 11.0", page 28 of the Cumulative Changes of 12.0) do what
    /// the old names do. SIGN"MF" is SIGN"ASCII" (HRCDRHCDIR61 of Visual COBOL 11.0).
    #[test]
    fn micro_focus_names_of_11() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        let renamed = "ARITHMETIC\"ROCKET\" PERFORM-TYPE\"ROCKET\" SIGN\"ROCKET\" SIGN\"MF\" NOSYNC LANGLEVEL NOALTCOMMENT ALTCOMMENT";
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set(renamed.into()), Place::BeforeAll), [""; 0]);
        assert_eq!(set("ARITHMETIC\"ROCKET\"").rules.run, set("ARITHMETIC\"MF\"").rules.run);
        assert_eq!(set("FLAG\"ROCKET\"").flag, set("FLAG\"MF\"").flag);
        assert_eq!(set("NOLANGLEVEL").no_mf, set("NOMF").no_mf);
        assert!(set("NOLANGLEVEL LANGLEVEL").does_same(&plain));
        // As with "MF": FP-ROUNDING and COPYSEARCH have no such value (HRCDRHCDIR8R, GUID-FBE3DF53).
        assert_eq!(set("SYNC\"8\"").rules.storage, set("MFSYNC\"8\"").rules.storage);
        for wrong in ["FP-ROUNDING\"ROCKET\"", "COPYSEARCH\"ROCKET\"", "CHECKDIV\"ILZERO\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
    }

    /// FLAG with FLAGAS"S" or "E" is known for the dialects with icons on the boxes of the Language
    /// Reference (HRLHLHNOTN), for ANS74, and for OSVS, DOSVS and VSC2; not for SAA, MVS and the others.
    #[test]
    fn micro_focus_flags_as_errors() {
        for known in ["OSVS", "DOSVS", "VSC2", "ANS74", "ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF", "ROCKET"] {
            let line = format!("FLAG\"{known}\" FLAGAS\"S\"");
            assert_eq!(refusals(Dialect::MicroFocus, Line::Set(line.as_str().into()), Place::BeforeAll), [""; 0], "{line}");
        }
        for unknown in ["SAA", "MVS", "XOPEN", "BS2000"] {
            let line = format!("FLAG\"{unknown}\" FLAGAS\"E\"");
            let all = refusals(Dialect::MicroFocus, Line::Set(line.as_str().into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].ends_with(&point("UDI003", &format!("as what {unknown} lacks is not known"))), "{all:?}");
        }
        // FLAGSTD flags what is not of the levels and modules of the standard of 1985 which it
        // names (HRCDRHCDIR3E), by the marks of the grammars; a string the page does not allow is
        // refused.
        for line in [r#"FLAGSTD"H X""#, r#"FLAGSTD"H M""#, r#"FLAGSTD"R""#, r#"FLAGSTD"H D1 D2""#] {
            let all = refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].contains("as its string is not one subset"), "{line}: {all:?}");
        }
        for line in [r#"FLAGSTD"H""#, r#"FLAGSTD"H C2 D2 S2 R O" FLAGAS"S""#, r#"FLAGSTD"I C1 D1 S1" FLAGAS"S""#, r#"FLAGSTD"M C2 D2 S2 R" FLAGAS"S""#, r#"FLAGAS"E" FLAGSTD"M""#, r#"FLAGSTD"M" FLAGAS"W""#, r#"FLAGSTD"M" NOFLAGSTD FLAGAS"S""#, r#"DIALECT"ANS85""#] {
            let all = refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::BeforeAll);
            assert!(!all.iter().any(|r| r.contains("FLAGSTD")), "{line}: {all:?}");
        }
        // "FLAG and FLAGSTD provide similar functionality and thus only one can be used" (HRCDRHCDIR3E): refused where both hold
        // after the whole line, in any order, and their flags are errors.
        let both = |line: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus));
            assert_eq!(settings.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{line}");
            settings.flags_by_both()
        };
        for (line, flag, severity) in [
            (r#"DIALECT"ANS85" FLAG"ANS85" FLAGAS"S""#, "ANS85", 'S'),
            (r#"FLAGAS"E" FLAGSTD"H" FLAG"OSVS""#, "OSVS", 'E'),
            (r#"FLAG"OSVS" FLAGAS"S" FLAGSTD"H" FLAGSTD"M""#, "OSVS", 'S'),
            (r#"FLAGSTD"H" NOFLAGSTD FLAG"OSVS" FLAGAS"S" FLAGSTD"M""#, "OSVS", 'S'),
        ] {
            let why = format!("not supported: FLAG\"{flag}\" with FLAGSTD and FLAGAS\"{severity}\", as only one of FLAG and FLAGSTD can be used (HRCDRHCDIR3E): give NOFLAG or NOFLAGSTD");
            assert_eq!(both(line), Some(why), "{line}");
        }
        // The one is ended by NO, also after the pair, by DIALECT"MF" (HRCDRHCDIRB7), and FLAGSTD by the list of a dialect which sets FLAG (HRCDRHCDIRBA).
        for line in [r#"FLAG"OSVS" FLAGSTD"H""#, r#"FLAG"OSVS" FLAGSTD"H" FLAGAS"W""#, r#"FLAG"OSVS" NOFLAG FLAGSTD"H" FLAGAS"S""#, r#"DIALECT"ANS85" NOFLAGSTD FLAG"ANS85" FLAGAS"S""#, r#"DIALECT"ANS85" DIALECT"MF" FLAG"ANS85" FLAGAS"S""#, r#"DIALECT"ANS85" FLAG"ANS85" FLAGAS"S" NOFLAGSTD"#, r#"FLAG"OSVS" FLAGAS"S" FLAGSTD"H" NOFLAG"#, r#"FLAG"OSVS" FLAGAS"S" FLAGSTD"H" NOFLAGAS"#] {
            assert_eq!(both(line), None, "{line}");
        }
        // By the list of a dialect which is itself refused here.
        let mut settings = Settings::new(Rules::of(Dialect::MicroFocus));
        settings.apply(&Line::Set(r#"FLAGAS"S" FLAGSTD"H" DIALECT"OSVS""#.into()), Place::BeforeAll);
        assert_eq!(settings.flags_by_both(), None);
    }

    /// The directives which the books of a level do not have (see directives/MF.toml) are refused when they are
    /// given, but not when DIALECT sets them.
    #[test]
    fn micro_focus_levels() {
        let at = |level: &str, line: &str| {
            let rules = Rules::of(Dialect::MicroFocus).with_syntax(level);
            Settings::new(rules).apply(&Line::Set(line.into()), Place::BeforeAll)
        };
        // DPC-IN-DATA is in the contents from Visual COBOL 6.0 (level 21) on.
        assert!(at("MF:LEVEL-20", "DPC-IN-DATA\"ALL\"")[0].ends_with("the contents of Visual COBOL and Enterprise Developer 5.0 do not have it"));
        assert_eq!(at("MF:LEVEL-21", "DPC-IN-DATA\"ALL\""), [""; 0]);
        assert_eq!(at("MF", "NODPC-IN-DATA"), [""; 0]);
        // INITPTR is in the contents of 5.0 and in the list of the directives of Enterprise Developer 2.1
        // (HRCDRHCDIR0W), but in no book up to level 12, and so not taken to be there for 13 to 15.
        assert!(at("MF:LEVEL-12", "NOINITPTR")[0].contains("no directive up to level 12"));
        assert!(at("MF:LEVEL-15", "INITPTR")[0].contains("levels 13 to 15"));
        for level in ["MF:LEVEL-16", "MF:LEVEL-19", "MF:LEVEL-20"] {
            assert_eq!(at(level, "NOINITPTR"), [""; 0], "{level}");
        }
        // By the lists of the directives (HRCDRHCDIR0W) and the pages of the directives of each product of levels
        // 16 to 19 on amc.rocketsoftware.co.jp (2026-12-17), each first at the level after the one refused:
        // ILPARAMS from 2.2 Update 1 (17), EOF-1A from 2.3 (18), DISPSIGN and ILSMARTTRIM from 4.0 (19), as the
        // lists of changes have them too (Cumulative Changes 12.0, pp. 85, 78 and 63); TRUNCALLNAME of the books up
        // to level 12 is in the lists of 2.1 to 2.3, not in those of 3.0 and 4.0.
        for (line, refused, from) in [
            ("ILPARAMS\"X\"", "MF:LEVEL-16", "MF:LEVEL-17"),
            ("EOF-1A", "MF:LEVEL-17", "MF:LEVEL-18"),
            ("DISPSIGN\"SEP\"", "MF:LEVEL-18", "MF:LEVEL-19"),
            ("ILSMARTTRIM", "MF:LEVEL-18", "MF:LEVEL-19"),
        ] {
            assert!(at(refused, line)[0].contains(&format!("no directive of level {}", &refused["MF:LEVEL-".len()..])), "{line}: {:?}", at(refused, line));
            assert_eq!(at(from, line), at("MF", line), "{line}");
        }
        // ACU is in no book up to level 12, and so not taken to be there for 13 to 15, though 2.1 has it.
        assert!(at("MF:LEVEL-15", "ACU")[0].contains("levels 13 to 15"));
        assert_eq!(at("MF:LEVEL-16", "ACU"), at("MF", "ACU"));
        assert_eq!(at("MF:LEVEL-18", "TRUNCALLNAME\"6\""), [""; 0]);
        assert!(at("MF:LEVEL-19", "TRUNCALLNAME\"6\"")[0].contains("of level 19: the lists of the directives (HRCDRHCDIR0W) of Visual COBOL"));
        // NATIONAL, which allows numbers and edited items with USAGE NATIONAL, came with 2.3 Update 2, of level 18
        // (Cumulative Changes 12.0, p. 72), with COMMAND-LINE-LINKAGE and EBC-COL-SEQ: known there, although the list
        // of 2.3 does not have them, and from there answered as at the last level (where national items are refused,
        // whatever it says). The products of level 18 before 2.3 Update 2 do not have them (HRCDRHCDIR0W of ED22U2,
        // ED23 and ED23U1; that of VC23U2 has them); level 18 alone stands for 2.3 Update 2.
        for line in ["NATIONAL\"2\"", "COMMAND-LINE-LINKAGE", "EBC-COL-SEQ"] {
            for level in ["MF:LEVEL-12", "MF:LEVEL-17", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1"] {
                assert!(at(level, line)[0].contains("2.3 Update 2"), "{line} {level}");
            }
            for level in ["MF:LEVEL-18", "MF:VC-2.3-U2", "MF:LEVEL-19", "MF:LEVEL-20"] {
                assert_eq!(at(level, line), at("MF", line), "{line} {level}");
            }
        }
        // NOTRUNC is in all of them; MF is an older name of LANGLEVEL, which HRCDRHCDIR4E still allows.
        for level in ["MF:LEVEL-10", "MF:LEVEL-15", "MF:LEVEL-22"] {
            assert_eq!(at(level, "NOTRUNC"), [""; 0], "{level}");
        }
        for name in ["MF", "MFLEVEL", "TRUNC"] {
            assert!(releases::micro_focus().versions().iter().all(|r| directive_files::micro_focus().has(name, r) == Some(true)), "{name}");
        }
        // Up to level 10 there is no DIALECT (cyadir of Object COBOL 4.1); before level 16 MF and ANS85 set the lists of the
        // books of their products (T0420, see micro_focus_dialects_before_16_rhcdirb7_rhcdirb0).
        for level in ["MF:LEVEL-10", "MF:OC-4.1", "MF:COBOL-3.2", "MF:LEVEL-5"] {
            for line in ["DIALECT\"MF\"", "DIALECT\"ANS85\"", "DIALECT\"OSVS\""] {
                assert_eq!(at(level, line), [format!("not supported: the option {line}, {}", why("dialect-came-with-level-11"))], "{line} {level}");
            }
            // The spaces come first (HHBUCHCOMP08), as at the levels which have DIALECT.
            for level in [level, "MF"] {
                assert!(at(level, "DIALECT(MF X)")[0].ends_with("as a parameter in parentheses cannot have spaces (HHBUCHCOMP08 of Visual COBOL 11.0)"), "{level}");
            }
        }
        for level in ["MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-15"] {
            assert_eq!(at(level, "DIALECT\"MF\""), [""; 0], "{level}");
        }
    }

    /// The directives which only the books up to level 12 have (cyadir of Object COBOL 4.1, OC, and Server Express
    /// 1.0 to 4.0 SP2, SE), each by its entry there; from level 13 on, see micro_focus_levels.
    #[test]
    fn micro_focus_directives_up_to_level_12() {
        let at = |level: &str, line: &str| {
            let rules = Rules::of(Dialect::MicroFocus).with_syntax(level);
            Settings::new(rules).apply(&Line::Set(line.into()), Place::BeforeAll)
        };
        let none = "64KPARA NO64KSECT ASMLIST NOASSUME BROWSE CHECKSTACK CHIP\"16\" NODATALIT DEFFILE\"x.def\" DEFFILETYPE\"NT\" NODLL \
                    FAULTFIND FIXING\"20\" FLAGCHIP GNTANLZ\"TICK\" GNTLEVEL\"1\" INCLUDEFILLER NOKEEPINT LINKCOUNT\"100\" NOLINKLIB \
                    MASM MFOO NOMFSCCS MODEL\"LARGE\" NESTCALL NONESTLOCALSTORAGE OPTSPEED OPTSIZE PARAS NOPROTMODE NOPUBLICENTRY \
                    REALOVL REGPARM\"IN\" SEGCROSS SEGSIZE\"4096\" SHOWSHUFFLE SIGNCOMPARE SMALLDD SOURCEEXT\"cob\" TABLESEGCROSS \
                    TARGET\"486\" TRICKLECHECK EXTINDEX NOEXTINDEX TRUNCALLNAME\"8\" NOTRUNCALLNAME NOBADSIGNS NOHOSTSIGNS NOCALLADIS \
                    NOCALLMAP NOCALLMCS NOCONVERTPTR NORDEFPTR NOOLDFILEIO NOEXPANDDATA NOOBJLITE NOISO2000 NOOLDSTRSUB NOSYSIN \
                    NOEARLYRELEASE";
        assert_eq!(at("MF:LEVEL-12", none), [""; 0]);
        let set_at = |level: &str, line: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(level));
            assert_eq!(s.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{line}");
            s
        };
        assert!(set_at("MF:LEVEL-12", "EXTINDEX").external_indexes && !set_at("MF:LEVEL-12", "EXTINDEX NOEXTINDEX").external_indexes);
        assert_eq!(set_at("MF:LEVEL-12", "TRUNCALLNAME\"6\"").call_names_cut, Some(6));
        for (line, why) in [
            ("ANALYZE", "does not let it be in $SET (cyadir of Object COBOL 4.1)"),
            ("NOCICS-CPY", "BLL cells of CICS"),
            ("CICSOPTIMIZE", "BLL cells of CICS"),
            ("EANIM\"2\"", "does not let it be in $SET"),
            ("EDITOR\"MF\"", "does not let it be in $SET"),
            ("GANIM", "does not let it be in $SET"),
            ("LOGICOPT", "does not let it be in $SET"),
            ("RNIM", "does not let it be in $SET"),
            ("NOSTRUCT", "does not let it be in $SET"),
            ("XNIM", "does not let it be in $SET"),
            ("BADSIGNS", "what a sign which is not valid gives"),
            ("HOSTSIGNS", "what a sign which is not valid gives"),
            ("CALLADIS\"H\"", "how the program which it names is called"),
            ("CALLMAP\"H\"", "how the program which it names is called"),
            ("CALLMCS", "how the program which it names is called"),
            ("CONVERTPTR", "redefines a POINTER"),
            ("RDEFPTR", "redefines a POINTER"),
            ("ENSUITE\"1\"", "for internal use"),
            ("OLDFILEIO", "for internal use"),
            ("EXPANDDATA", "IS INITIAL and CANCEL"),
            ("OBJLITE", "when CANCEL"),
            ("ISO2000", "which behaviours it changes"),
            ("OLDSTRSUB", "each subscript is evaluated"),
            ("SYSIN", "at the end of the file SYSIN, nor what becomes of a line of SYSOUT which no DISPLAY ended"),
            ("EARLY-RELEASE", "which syntax it adds"),
            ("TRUNCALLNAME\"0\"", ""),
        ] {
            let all = at("MF:LEVEL-12", line);
            assert!(all.len() == 1 && all[0].contains(why), "{line}: {all:?}");
        }
        // At the last level each of them is refused as the pages of Visual COBOL 11.0 do not have it, but COMS85.
        let old = "64KPARA 64KSECT ANALYZE ASMLIST ASSUME BADSIGNS BROWSE CALLADIS CALLMAP CALLMCS CHECKSTACK CHIP CICSCPY \
                   CICSOPT CICSOPTIMIZE CONVERTPTR DATALIT DEFFILE DEFFILETYPE DLL EANIM EARLYRELEASE EDITOR ENSUITE EXPANDDATA \
                   EXTINDEX FAULTFIND FIXING FLAGCD FLAGCHIP GANIM GNTANLZ GNTLEVEL HOSTSIGNS INCLUDEFILLER ISO2000 KEEPINT \
                   LINKCOUNT LINKLIB LOGICOPT MASM MFOO MFSCCS MODEL NESTCALL NESTLOCALSTORAGE OBJLITE OLDFILEIO OLDSTRSUB \
                   OPTSIZE OPTSPEED PARAS PROTMODE PUBLICENTRY RDEFPTR REALOVL REGPARM RNIM SEGCROSS SEGSIZE SHOWSHUFFLE \
                   SIGNCOMPARE SMALLDD SOURCEEXT STRUCT SYSIN TABLESEGCROSS TARGET TRICKLECHECK TRUNCALLNAME XNIM";
        let old: Vec<&str> = old.split(' ').filter(|n| !n.is_empty()).collect();
        assert_eq!(old.len() + 1, directive_files::micro_focus().names().filter(|n| only_up_to_level_12(n)).count());
        for name in old {
            for line in [name.to_string(), format!("NO{name}")] {
                let all = at("MF", &line);
                assert!(all.len() == 1 && all[0].contains("none of the 430 pages"), "{line}: {all:?}");
            }
        }
    }

    /// Each of the 18 `$SET` lines of the class-library sources of Personal COBOL for Windows 1.1 (1996), as they are
    /// there: MFOO (MF-OO, 0171 of the cyadir of Object COBOL 4.1), LINKCOUNT (0154; 0127 of Server Express 1.0; "not
    /// in this product" in mgdirs of Server Express 4.0 SP2), NOSMALLDD (0248, 16-bit only) and LOCALCOUNT
    /// (HRCDRHCDIR49). With the level of Object COBOL 4.1 they are taken without effect; at the last level MFOO,
    /// LINKCOUNT and SMALLDD are refused, as the pages of Visual COBOL 11.0 do not have them.
    #[test]
    fn personal_cobol_class_library_directives() {
        let lines = [
            "mfoo", "linkcount(150) mfoo", "localcount(200) linkcount(150) mfoo", "linkcount(200) mfoo localcount(200)",
            "mfoo localcount(100)", "localcount(150) linkcount(150) mfoo", "linkcount(150) mfoo localcount(150)",
            "nosmalldd mfoo linkcount(250)", "nosmalldd mfoo", "mfoo localcount(150)", "mfoo linkcount(255)",
            "mfoo linkcount(110)", "mfoo linkcount(100)", "localcount(250) linkcount(150) mfoo",
            "localcount(150) mfoo linkcount(200)", "localcount(150) linkcount(200) mfoo",
            "linkcount(150) mfoo localCount(200)", "linkcount(150) localcount(100) mfoo",
        ];
        let at = |level: &str, line: &str| {
            let rules = Rules::of(Dialect::MicroFocus).with_syntax(level);
            Settings::new(rules).apply(&Line::Set(line.into()), Place::BeforeAll)
        };
        for line in lines {
            assert_eq!(at("MF:OC-4.1", line), [""; 0], "{line}");
            let all = at("MF", line);
            let refused = line.split(' ').filter(|w| !w.to_ascii_uppercase().starts_with("LOCALCOUNT")).count();
            assert!(all.len() == refused && all.iter().all(|m| m.contains("none of the 430 pages")), "{line}: {all:?}");
        }
        assert_eq!(at("MF", "localcount(200)"), [""; 0]);
    }

    /// Directives for finding sources and copybooks, for warnings, and for precompilers and files
    /// which are not done here.
    #[test]
    fn micro_focus_sources_and_precompilers() {
        let none = "COPYSEARCH\"RM-EXPANDED\" OSEXT\"cob\" INC-FORMAT\"MAINFRAME\" NOPANVALET-INCLUDES-IN-COMMENTS SHOWPERFORMOVERLAP \
                    NODB2 NOEXECSQL-FLAG NOHOSTRW NOXMLGEN";
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set(none.into()), Place::BeforeAll), [""; 0]);
        for (line, why) in [
            ("DB2(DB=SAMPLE)", "DB2 LUW"),
            ("PCOMP\"prep\"", "precompile"),
            ("XMLGEN(WS)", "XML model"),
            ("HOSTRW", "ASA"),
            ("EXECSQL-FLAG\"PREPROCESSOR\"", "preprocessor or coprocessor"),
            ("ACUOPT(-Di)", "ACUCOBOL-GT"),
            ("INC-FORMAT\"OTHER\"", ""),
        ] {
            let all = refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].contains(why), "{line}: {all:?}");
        }
        // IGNOREEXEC, which the parser does for the statements after it, anywhere ("$SET: 任意", GUID-BD48A3B0; see
        // `Dialect::drop_ignored_exec`).
        assert!(with(Dialect::MicroFocus, Line::Set("IGNOREEXEC".into())).ignores_exec);
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set("IGNOREEXEC".into()), Place::InProgram), [""; 0]);
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set("NOIGNOREEXEC".into()), Place::InProgram), [""; 0]);
        // ALPHA-LIT-CONT, which the parser and the semantics do, and BINLIT, anywhere.
        for line in ["ALPHA-LIT-CONT\"CR\"", "ALPHA-LIT-CONT\"margin\"", "BINLIT\"BOOLEAN\"", "BINLIT(NUMERIC)"] {
            assert_eq!(refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::InProgram), [""; 0], "{line}");
        }
        for (line, are_boolean) in [("BINLIT\"BOOLEAN\"", Some(true)), ("BINLIT(NUMERIC)", Some(false)), ("NOSPZERO", None)] {
            assert_eq!(with(Dialect::MicroFocus, Line::Set(line.into())).binary_literals_are_boolean, are_boolean, "{line}");
        }
        assert!(!refusals(Dialect::MicroFocus, Line::Set("ALPHA-LIT-CONT\"LF\"".into()), Place::BeforeAll).is_empty());
        // RUNTIME-ENCODING has no UTF16 (GUID-12D27CD2), and is before the program; SOURCE-ENCODING is
        // only from outside the source (GUID-8D8BB85B).
        assert!(!refusals(Dialect::MicroFocus, Line::Set("RUNTIME-ENCODING\"UTF16\"".into()), Place::BeforeAll).is_empty());
        assert!(refusals(Dialect::MicroFocus, Line::Set("RUNTIME-ENCODING\"UTF8\"".into()), Place::InProgram)[0].contains("which is not before the first line of COBOL code (GUID-12D27CD2"));
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set("SOURCE-ENCODING\"UTF16\"".into()), Place::Outside), [""; 0]);
        assert!(refusals(Dialect::MicroFocus, Line::Set("SOURCE-ENCODING\"UTF8\"".into()), Place::BeforeAll)[0].contains("can only be given outside it"));
        // SOURCETABSTOP from 1 to 255, on the first line (HRCDRHCDIRCE).
        assert_eq!(with(Dialect::MicroFocus, Line::Set("NO-SOURCETABSTOP".into())).tab_stop, Some(None));
        assert_eq!(with(Dialect::MicroFocus, Line::Set("SOURCETABSTOP\"255\"".into())).tab_stop, Some(Some(255)));
        for line in ["SOURCETABSTOP\"0\"", "SOURCETABSTOP\"256\""] {
            assert!(!refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::BeforeAll).is_empty(), "{line}");
        }
        assert!(refusals(Dialect::MicroFocus, Line::Set("SOURCETABSTOP\"4\"".into()), Place::InProgram)[0].contains("which is not before the first line of COBOL code (HRCDRHCDIRCE"));
    }

    /// FLAGCD up to level 12 (cyadir of Object COBOL 4.1 and Server Express 1.0 to 4.0 SP2): with FLAG,
    /// as errors it is refused, as no page lists the directives in conflict; as flags it changes nothing.
    #[test]
    fn micro_focus_flags_of_conflicts() {
        let at = |level: &str, line: &str| {
            let rules = Rules::of(Dialect::MicroFocus).with_syntax(level);
            Settings::new(rules).apply(&Line::Set(line.into()), Place::BeforeAll)
        };
        for line in [r#"FLAG"VSC2" FLAGCD"S""#, r#"FLAGCD"e" FLAG"OSVS""#, r#"FLAGAS"S" FLAGCD FLAG"VSC2""#, r#"FLAG"VSC2" FLAGCD FLAGAS"E""#] {
            let all = at("MF:LEVEL-12", line);
            assert!(all.len() == 1 && all[0].ends_with("does not list which settings conflict with a dialect"), "{line}: {all:?}");
        }
        for line in [r#"FLAG"VSC2" FLAGCD"W""#, r#"FLAG"VSC2" FLAGCD"I""#, r#"FLAG"VSC2" FLAGCD"#, r#"FLAGCD"S""#, r#"FLAGCD"S" NOFLAGCD FLAG"VSC2""#, r#"FLAG"VSC2" FLAGCD FLAGAS"W""#] {
            assert_eq!(at("MF:LEVEL-10", line), [""; 0], "{line}");
        }
        assert_eq!(at("MF:LEVEL-12", r#"FLAGCD"X""#), ["not supported: the option FLAGCD\"X\""]);
        // The list of the directives of Enterprise Developer 2.1 and 2.2 (HRCDRHCDIR0W) has it, and those of 2.2
        // Update 1 to 4.0 do not; 13 to 15 are taken to have it, as 12 and 16 have it.
        for level in ["MF:LEVEL-13", "MF:LEVEL-16"] {
            assert_eq!(at(level, "FLAGCD"), [""; 0], "{level}");
        }
        for level in ["MF:LEVEL-17", "MF:LEVEL-19"] {
            assert!(at(level, "FLAGCD")[0].contains(&format!("no directive of level {}", &level["MF:LEVEL-".len()..])), "{level}");
        }
        assert!(at("MF:LEVEL-22", "NOFLAGCD")[0].contains("no directive of level 22"));
        for level in ["MF", "MF:LEVEL-24"] {
            assert!(at(level, "NOFLAGCD")[0].contains("430 pages"), "{level}");
        }
        assert_eq!(Rules::of(Dialect::MicroFocus).with_syntax("MF:LEVEL-12").syntax.as_deref(), Some("MF:LEVEL-12"));
        assert_eq!(Rules::of(Dialect::MicroFocus).with_syntax("IBM:6.2").syntax.as_deref(), Some("MF"));
        assert_eq!(Rules::of(Dialect::MicroFocus).with_syntax("MF").syntax.as_deref(), Some("MF"));
        // Products are their levels (HRCDRHCDIR4E of 2.2 Update 2 and 11.0; the highest level of
        // their tables of reserved words), for the directives as for the communication module.
        let level = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax).level_of_micro_focus();
        assert_eq!(level("MF:NE-4.0"), Some(12));
        assert_eq!(level("MF:SX-2.2"), Some(11));
        assert_eq!(level("MF:VC-2.2-U1"), Some(17));
        // 2.3 Update 1 and 2 add no level (HRCDRHCDIR4E of ED23U1 and VC23U2 end at 18, as that of ED23). Among the
        // products of one level, the parents in releases/MF.toml tell which came before; a level alone is none.
        for version in ["MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:vc-2.3-u1"] {
            assert_eq!(level(version), Some(18), "{version}");
        }
        assert!(crate::micro_focus_product_before("VC-2.3", "VC-2.3-U1") && crate::micro_focus_product_before("VC-2.2-U2", "VC-2.3-U2"));
        assert!(!crate::micro_focus_product_before("VC-2.3-U1", "VC-2.3-U1") && !crate::micro_focus_product_before("VC-2.3-U2", "VC-2.3-U1"));
        assert!(!crate::micro_focus_product_before("LEVEL-18", "VC-2.3-U2") && !crate::micro_focus_product_before("VC-2.2-U1", "VC-2.3-U1"));
        assert_eq!(level("MF:VC-9.0"), Some(22));
        assert_eq!(level("MF:VC-11.0"), Some(24));
        // 12.0 adds no level: its default is LANGLEVEL"24" ("24: Visual COBOL and Enterprise Developer 11.0 or
        // later", the page of LANGLEVEL of 12.0, ~E4ZeWhLTSvyOkPcN7EanA).
        assert_eq!(level("MF:VC-12.0"), Some(24));
        assert!(Rules::of(Dialect::MicroFocus).with_syntax("MF:NE-5.1").mf_has_communication());
        assert!(!Rules::of(Dialect::MicroFocus).with_syntax("MF:VC-2.1").mf_has_communication());
        assert_eq!(at("MF:NE-4.0", "FLAGCD"), at("MF:LEVEL-12", "FLAGCD"));
    }

    /// DBSPACE"MIXED" sets DBSPACE and its rules for SPACE; DBSPACE and NODBSPACE, the other forms of the directive,
    /// turn them off. A directive which sets DBSPACE after it is refused, as no page tells whether the rules stay, and
    /// so is CHARSET"EBCDIC" with it, in either order, which the page calls undefined (HRCDRHCDIR2J).
    #[test]
    fn micro_focus_dbspace_mixed_hrcdrhcdir2j() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        let of = |text: &str| { let s = set(text); (s.dbcs_space, s.dbcs_space_mixed) };
        assert_eq!(of(""), (true, false));
        assert_eq!(of("NODBSPACE DBSPACE\"MIXED\""), (true, true));
        assert_eq!(of("DBSPACE(MIXED)"), (true, true));
        assert_eq!(of("DBSPACE\"MIXED\" DBSPACE"), (true, false));
        assert_eq!(of("DBSPACE\"MIXED\" NODBSPACE"), (false, false));
        assert_eq!(of("NCHAR\"2\" DBSPACE\"MIXED\""), (true, true));
        assert_eq!(dbspace_by("DBSPACE", &["\"MIXED\""], false, None), Some(true));
        assert_eq!(dbspace_by("DBSPACE", &["mixed"], false, None), Some(true));
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        for (text, last) in [("DBSPACE\"MIXED\" NCHAR\"2\"", "NCHAR\"2\""), ("DBSPACE\"MIXED\" JAPANESE", "JAPANESE"), ("DBSPACE\"MIXED\" SAA", "SAA")] {
            let all = refused(text);
            let why = point("UDI065", "after DBSPACE\"MIXED\", as it sets DBSPACE, and no page tells whether the rules of MIXED for SPACE stay (HRCDRHCDIR2J)");
            assert_eq!(all, [format!("not supported: the option {last}, {why}")], "{text}");
        }
        for (text, last) in [("DBSPACE\"MIXED\" CHARSET\"EBCDIC\"", "CHARSET\"EBCDIC\""), ("CHARSET\"EBCDIC\" DBSPACE\"MIXED\"", "DBSPACE\"MIXED\"")] {
            let all = refused(text);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {last}, as with DBSPACE\"MIXED\" and CHARSET\"EBCDIC\"")), "{text}: {all:?}");
        }
        assert!(refused("DBSPACE\"MIXED\" CHARSET\"ASCII\"").is_empty());
    }

    /// The values and forms which the pages of Enterprise Developer 2.3 do not have and a later product brought
    /// (T0400, tools/mf-manuals/ja-23-directive-changes.tsv): NO-SOURCETABSTOP (HRCDRHCDIRCE), the SIGN values besides
    /// ASCII and EBCDIC (HRCDRHCDIR61), RECMODE"RMCOBOL" (HRCDRHCDIR5H), DIALECT"ACU" (HRCDRHCDIR2P) and NOPRINT-EXT
    /// (HRCDRHCDIR58) from 2.3 Update 1, COMP"opt" (HRCDRHCDIR1Z) from 2.3 Update 2, CHECKDIV"ACOS" and "ISO2002"
    /// (HRCDRHCDIR1U) from 4.0. Refused at the products before and the lower levels, from outside the source too; at the
    /// first product, at the level alone (its latest product) and at the last level as before. What DIALECT"ACU" sets
    /// (SIGN"ACU") is not checked.
    #[test]
    fn micro_focus_values_by_product_hrcdrhcdirce_61_1z_5h_1u_2p_58() {
        let refused = |syntax: &str, line: &str, place: Place| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            settings.apply(&Line::Set(line.into()), place)
        };
        let u1 = ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-4.0", "MF"];
        let before_u1 = ["MF:VC-2.3", "MF:VC-2.2-U2", "MF:VC-2.2-U1", "MF:VC-2.1", "MF:LEVEL-17", "MF:LEVEL-16"];
        for (line, page) in [
            ("NO-SOURCETABSTOP", "HRCDRHCDIRCE"),
            ("SIGN\"MF\"", "HRCDRHCDIR61"),
            ("SIGN\"IBM\"", "HRCDRHCDIR61"),
            ("SIGN\"ACU\"", "HRCDRHCDIR61"),
            ("SIGN\"MBP\"", "HRCDRHCDIR61"),
            ("SIGN\"NCR\"", "HRCDRHCDIR61"),
            ("SIGN\"REALIA\"", "HRCDRHCDIR61"),
            ("SIGN\"VAX\"", "HRCDRHCDIR61"),
            ("SIGN\"INCLUDED\"", "HRCDRHCDIR61"),
            ("SIGN\"TRAILING\"", "HRCDRHCDIR61"),
            ("SIGN\"SEPARATE\"", "HRCDRHCDIR61"),
            ("SIGN\"TRAILING-SEPARATE\"", "HRCDRHCDIR61"),
            ("SIGN\"LEADING\"", "HRCDRHCDIR61"),
            ("SIGN\"LEADING-SEPARATE\"", "HRCDRHCDIR61"),
            ("RECMODE\"RMCOBOL\"", "HRCDRHCDIR5H"),
            ("DIALECT\"ACU\"", "HRCDRHCDIR2P"),
            ("NOPRINT-EXT", "HRCDRHCDIR58"),
        ] {
            for syntax in before_u1 {
                for place in [Place::Outside, Place::BeforeAll] {
                    let all = refused(syntax, line, place);
                    let why = format!("not supported: the option {line}, which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of ");
                    assert!(all.len() == 1 && all[0].starts_with(&why) && all[0].contains(&format!("({page} of Enterprise Developer 2.3)")), "{line} {syntax}: {all:?}");
                }
            }
            for syntax in u1 {
                assert_eq!(refused(syntax, line, Place::BeforeAll), refused("MF", line, Place::BeforeAll), "{line} {syntax}");
            }
        }
        // The levels up to 12 have SIGN too, with ASCII and EBCDIC only (cyadir of Object COBOL 4.1 and Server Express 4.0 SP2).
        for syntax in ["MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:OC-4.1"] {
            assert!(refused(syntax, "SIGN\"LEADING\"", Place::BeforeAll)[0].contains("came with Visual COBOL and Enterprise Developer 2.3 Update 1"), "{syntax}");
        }
        for syntax in before_u1.iter().chain(&u1) {
            assert_eq!(refused(syntax, "SIGN\"ASCII\" SIGN\"EBCDIC\" SOURCETABSTOP\"4\" PRINT-EXT\"PRN\" RECMODE\"F\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
        // COMP"opt" from 2.3 Update 2; COMP and NOCOMP are on the page of 2.3.
        for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3", "MF:VC-2.1", "MF:LEVEL-17", "MF:LEVEL-12"] {
            for line in ["COMP\"BINARY\"", "COMP\"DISPLAY\"", "COMP\"PACKED\"", "COMP\"UNPACKED\""] {
                let all = refused(syntax, line, Place::BeforeAll);
                assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {line}, which came with Visual COBOL and Enterprise Developer 2.3 Update 2: the page of COMP of 2.3 and 2.3 Update 1 (HRCDRHCDIR1Z")), "{line} {syntax}: {all:?}");
            }
            assert_eq!(refused(syntax, "COMP NOCOMP", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
        for syntax in ["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-4.0", "MF"] {
            assert_eq!(refused(syntax, "COMP\"PACKED\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
            assert_eq!(refused(syntax, "COMP\"UNPACKED\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
        // CHECKDIV"ACOS" and "ISO2002" from 4.0; 3.0 is of the same level 19, which alone stands for 4.0.
        for syntax in ["MF:VC-3.0", "MF:VC-2.3-U2", "MF:VC-2.3", "MF:LEVEL-18", "MF:LEVEL-16", "MF:LEVEL-12"] {
            for line in ["CHECKDIV\"ACOS\"", "CHECKDIV\"ISO2002\""] {
                let all = refused(syntax, line, Place::BeforeAll);
                assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {line}, which came with Visual COBOL and Enterprise Developer 4.0: the page of CHECKDIV of 2.3 to 3.0 (HRCDRHCDIR1U")), "{line} {syntax}: {all:?}");
            }
            assert_eq!(refused(syntax, "CHECKDIV\"OSVS\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
        for syntax in ["MF:VC-4.0", "MF:LEVEL-19", "MF:VC-5.0", "MF"] {
            assert_eq!(refused(syntax, "CHECKDIV\"ACOS\" CHECKDIV\"ISO2002\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
        // The parameter ROCKET, the name of MF from 11.0 ("What was new in 11.0", p. 28 of the Cumulative Changes of
        // 12.0), is refused before 11.0, also at 2.3 where SIGN has only ASCII and EBCDIC (HRCDRHCDIR61).
        let rocket = "which came with Visual COBOL and Enterprise Developer 11.0, which renamed the parameter MF to ROCKET (\"What was new in 11.0\", p. 28 of the Cumulative Changes";
        for line in ["SIGN\"ROCKET\"", "DIALECT\"ROCKET\"", "ARITHMETIC\"ROCKET\"", "PERFORM-TYPE\"ROCKET\"", "FLAG\"ROCKET\""] {
            for syntax in ["MF:VC-10.0", "MF:LEVEL-23", "MF:VC-5.0", "MF:VC-4.0", "MF:VC-2.3-U1", "MF:VC-2.3", "MF:LEVEL-16"] {
                for place in [Place::Outside, Place::BeforeAll] {
                    let all = refused(syntax, line, place);
                    assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {line}, {rocket}")), "{line} {syntax}: {all:?}");
                }
            }
            for syntax in ["MF:VC-11.0", "MF:VC-12.0", "MF:LEVEL-24", "MF"] {
                assert_eq!(refused(syntax, line, Place::BeforeAll), Vec::<String>::new(), "{line} {syntax}");
            }
        }
        for syntax in ["MF:VC-10.0", "MF:VC-2.3-U1"] {
            assert_eq!(refused(syntax, "SIGN\"MF\" DIALECT\"MF\" ARITHMETIC\"MF\" PERFORM-TYPE\"MF\" FLAG\"MF\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
    }

    /// What DIALECT sets by the pages of each product (HRCDRHCDIRB0 to BC and GUID-890698BF of the Japanese Enterprise
    /// Developer 2.1 to 5.0; those of 6.0 to 10.0 are those of 11.0), T0401: the lists, and what differs through the
    /// settings: FASTINIT, which DIALECT"MF" sets only from 3.0 on (HRCDRHCDIRB7), COMS85, which DIALECT"ANS85" sets up to
    /// 4.0 (HRCDRHCDIRB0) and which changes nothing from level 13 on, COMP5-BYTE-ORDER"NATIVE" (HRCDRHCDIRCD), which DIALECT"MF"
    /// sets in 2.1 to 2.2 Update 1, DOSVS without a page in 2.1 and 2.2, and the names of COBOL/370 (HRCDRHCDIRB3, 5H, 53).
    #[test]
    fn micro_focus_dialect_sets_by_product_hrcdrhcdirb0_bc() {
        let rules = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax);
        let applied = |syntax: &str, line: &str, place: Place| {
            let mut settings = Settings::new(rules(syntax));
            let out = settings.apply(&Line::Set(line.into()), place);
            (settings, out)
        };
        let refused = |syntax: &str, line: &str| applied(syntax, line, Place::BeforeAll).1;
        let taken = |syntax: &str, line: &str| {
            let (settings, out) = applied(syntax, line, Place::BeforeAll);
            assert_eq!(out, Vec::<String>::new(), "{line} {syntax}");
            settings
        };
        let books = [
            ("MF:VC-2.1", "VC-2.1"),
            ("MF:LEVEL-16", "VC-2.1"),
            ("MF:VC-2.2-U1", "VC-2.2-U1"),
            ("MF:VC-2.2-U2", "VC-2.2-U2"),
            ("MF:VC-2.3", "VC-2.2-U2"),
            ("MF:VC-2.3-U1", "VC-2.3-U1"),
            ("MF:LEVEL-18", "VC-2.3-U1"),
            ("MF:VC-3.0", "VC-3.0"),
            ("MF:VC-4.0", "VC-4.0"),
            ("MF:LEVEL-19", "VC-4.0"),
            ("MF:VC-5.0", "VC-5.0"),
        ];
        for (syntax, book) in books {
            assert_eq!(dialect_book(&rules(syntax)), Some(book), "{syntax}");
        }
        for syntax in ["MF:VC-6.0", "MF:VC-10.0", "MF:LEVEL-24", "MF", "MF:LEVEL-12", "MF:LEVEL-15"] {
            assert_eq!(dialect_book(&rules(syntax)), None, "{syntax}");
        }
        // Each item which a change removes is in the last list but FCDCAT, which that list leaves out; no list loses an item
        // without the page saying so.
        let sets = directive_sets::micro_focus();
        let mut changed = 0;
        for dialect in sets.dialects() {
            let all: Vec<String> = settings(dialect.sets).unwrap().iter().map(|s| without_hyphens(&s.text)).collect();
            for book in ["VC-2.1", "VC-2.2-U1", "VC-2.2-U2", "VC-2.3-U1", "VC-3.0", "VC-4.0", "VC-5.0"] {
                let change = sets.changes(dialect.name, book);
                changed += usize::from(change != Default::default());
                for item in &change.remove {
                    assert!(*item == "FCDCAT" || all.iter().any(|i| i == item), "{} {book}: -{item}", dialect.name);
                }
                for item in change.remove.iter().chain(&change.add) {
                    assert!(settings(item).is_ok_and(|s| s.len() == 1), "{} {book}: {item}", dialect.name);
                }
            }
        }
        // 16 dialects in seven books, DOSVS in all but that of 2.1 and 2.2, and RM in that of 2.3 Update 1.
        assert_eq!(changed, 16 * 7 + 6 + 1);
        let list = |dialect: &str, syntax: &str| micro_focus_dialect_of(dialect, &rules(syntax)).unwrap().split_whitespace().map(String::from).collect::<Vec<_>>();
        for syntax in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
            let mf = list("MF", syntax);
            assert!(mf.contains(&"ALIGN\"8\"".into()) && !mf.iter().any(|i| i.contains("FASTINIT")) && mf.contains(&"NOEXTINDEX".into()), "{syntax}: {mf:?}");
            // The position of the item which takes another's place stays.
            assert_eq!(mf.iter().position(|i| i == "ALIGN\"8\""), Some(1), "{syntax}");
            assert!(list("ANS85", syntax).contains(&"COMS85".into()) && !list("ANS85", syntax).iter().any(|i| i.starts_with("TRUNCCALLNAME")), "{syntax}");
            assert!(list("COBOL370", syntax).contains(&"RECMODE\"COB370\"".into()) && list("COBOL370", syntax).contains(&"HOSTNUMMOVE\"2\"".into()), "{syntax}");
        }
        assert!(list("MF", "MF:VC-2.1").contains(&"COMP5BYTEORDER\"NATIVE\"".into()) && !list("MF", "MF:VC-2.2-U2").iter().any(|i| i.starts_with("COMP5BYTEORDER")));
        // The two slips of the pages are read as the directives of the next versions (HRCDRHCDIRB5, HRCDRHCDIRBC).
        for syntax in ["MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1"] {
            assert_eq!(list("ENTCOBOL", syntax).iter().filter(|i| i.contains("NSYMBOL")).collect::<Vec<_>>(), ["NSYMBOL\"NATIONAL\""], "{syntax}");
            for dialect in ["VSC23", "VSC24", "COBOL370"] {
                let found = list(dialect, syntax);
                assert_eq!(found.iter().filter(|i| i.starts_with("COPY") && i.contains("COMMENT")).collect::<Vec<_>>(), ["COPYLISTCOMMENT\"7\""], "{syntax} {dialect}");
            }
        }
        assert!(list("ENTCOBOL", "MF:VC-2.3-U1").contains(&"TRUNCCALLNAME\"8\"".into()));
        assert!(list("ANS85", "MF:VC-3.0").contains(&"TRUNCCALLNAME\"8\"".into()) && list("ANS85", "MF:VC-4.0").contains(&"COMS85".into()) && !list("ANS85", "MF:VC-5.0").contains(&"COMS85".into()));
        assert!(list("MF", "MF:VC-3.0").contains(&"FASTINIT".into()) && list("MF", "MF:VC-5.0").contains(&"NOFLAGCD".into()) && !list("MF", "MF").contains(&"NOFLAGCD".into()));
        assert_eq!(micro_focus_dialect_of("MF", &rules("MF:LEVEL-12")), micro_focus_dialect("MF"));

        // FASTINIT: DIALECT"MF" leaves it as it is in 2.1 to 2.3 Update 2, and sets it from 3.0 on.
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-18"] {
            assert!(!taken(syntax, "NOFASTINIT DIALECT\"MF\"").fast_init && taken(syntax, "FASTINIT DIALECT\"MF\"").fast_init, "{syntax}");
            // DIALECT"MF" sets the defaults again; COMP5-BYTE-ORDER"NATIVE" of 2.1 to 2.2 Update 1 is the default. RTNCODE-SIZE"4",
            // which is in its list, tells the size of RETURN-CODE.
            let told = |plain: Settings| Settings { return_code_untold: false, ..plain };
            assert!(taken(syntax, "DIALECT\"MF\"").does_same(&told(Settings::new(rules(syntax)))), "{syntax}");
        }
        for syntax in ["MF:VC-3.0", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-6.0", "MF"] {
            assert!(taken(syntax, "NOFASTINIT DIALECT\"MF\"").fast_init, "{syntax}");
        }
        // ANS85 sets COMS85 up to 4.0, which is taken: only a program with the communication module is refused (COBCH1895).
        // TRUNCCALLNAME"8" is in its list from 3.0 on.
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
            let settings = taken(syntax, "DIALECT\"ANS85\"");
            assert_eq!((settings.mf_dialect, settings.call_names_cut), ("ANS85", None), "{syntax}");
        }
        for syntax in ["MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19", "MF:VC-5.0", "MF:LEVEL-20", "MF"] {
            assert_eq!(taken(syntax, "DIALECT\"ANS85\"").call_names_cut, Some(8), "{syntax}");
        }
        // DOSVS has no page in 2.1 and 2.2; from 2.2 Update 1 on it is refused as it sets NOANS85, as at 11.0.
        let dosvs = format!("not supported: the option DIALECT\"DOSVS\", {}", "as the page of what it sets is not in the books of Enterprise Developer 2.1 and 2.2: their page of DIALECT (HRCDRHCDIR2P) links HRCDRHCDIRB4, which is not there, nor is GUID-890698BF, the page of DOSVS from 2.2 Update 1 on");
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:LEVEL-16"] {
            assert_eq!(refused(syntax, "DIALECT\"DOSVS\""), [dosvs.clone()], "{syntax}");
            assert_eq!(applied(syntax, "DIALECT\"DOSVS\"", Place::Outside).1, [dosvs.clone()], "{syntax}");
        }
        for syntax in ["MF:VC-2.2-U1", "MF:VC-2.3", "MF:VC-3.0"] {
            assert_eq!(refused(syntax, "DIALECT\"DOSVS\""), refused("MF", "DIALECT\"DOSVS\""), "{syntax}");
        }
        // COB370 to COB372, the names on their page in 2.1 to 2.3 Update 2, and COBOL370 to COBOL372, those of the list of
        // DIALECT there, give the same list, which is taken by either name.
        for syntax in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-18"] {
            for (old, new) in [("COB370", "COBOL370"), ("COB371", "COBOL371"), ("COB372", "COBOL372")] {
                let made = [old, new].map(|d| {
                    let (made, out) = applied(syntax, &format!("DIALECT\"{d}\""), Place::BeforeAll);
                    assert_eq!(out, [""; 0], "{syntax} {d}");
                    made
                });
                assert!(made[0].does_same(&made[1]) && made[0].mf_dialect == new, "{syntax} {old}");
                let called = sets.called(&old.to_lowercase(), release_of_micro_focus(&rules(syntax)));
                assert_eq!(called.map(|d| d.name), Some(new));
            }
        }
        for syntax in ["MF:VC-3.0", "MF:LEVEL-19", "MF:VC-5.0", "MF", "MF:LEVEL-12"] {
            for old in ["COB370", "COB371", "COB372"] {
                for place in [Place::BeforeAll, Place::Outside] {
                    let line = format!("DIALECT\"{old}\"");
                    assert_eq!(applied(syntax, &line, place).1, [format!("not supported: the option {line}, {}", why("dialect-cob370-of-2.1-to-2.3-u2"))], "{syntax} {place:?}");
                }
            }
            let wanted: Vec<String> = (syntax == "MF:LEVEL-12").then(|| format!("not supported: the option DIALECT\"COBOL370\", {MAINFRAME_DIALECT_BEFORE_16}")).into_iter().collect();
            assert_eq!(refused(syntax, "DIALECT\"COBOL370\""), wanted, "{syntax}");
        }
        // RECMODE: COB370 up to 2.3, COBOL370 from 2.3 Update 1 (HRCDRHCDIR5H); COB370 from level 12 on (rhcdir5h of Server
        // Express 4.0 SP2 and 5.1, REUZE Developer 6.0d; levels 13 to 15 as 12 and 16), up to level 11 neither (F, V and OSVS in
        // cyadir of Object COBOL 4.1, Server Express 2.0 and 2.2 SP1; T0420).
        let records = |s: &Settings| s.rules.run.record_lengths.clone();
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-13", "MF:LEVEL-15"] {
            assert_eq!(records(&taken(syntax, "RECMODE\"COB370\"")), records(&taken("MF", "RECMODE\"COBOL370\"")), "{syntax}");
            for place in [Place::BeforeAll, Place::Outside] {
                let all = applied(syntax, "RECMODE\"COBOL370\"", place).1;
                assert_eq!(all, [format!("not supported: the option RECMODE\"COBOL370\", {}", why("recmode-cobol370-came-with-2.3-u1"))], "{syntax}");
            }
        }
        for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF", "MF:LEVEL-11", "MF:SX-2.2", "MF:LEVEL-10"] {
            for place in [Place::BeforeAll, Place::Outside] {
                assert_eq!(applied(syntax, "RECMODE\"COB370\"", place).1, [format!("not supported: the option RECMODE\"COB370\", {}", why("recmode-cob370-up-to-2.3"))], "{syntax}");
            }
        }
        assert_eq!(refused("MF:LEVEL-12", "RECMODE\"COBOL370\""), [format!("not supported: the option RECMODE\"COBOL370\", {}", why("recmode-cobol370-came-with-2.3-u1"))]);
        // PERFORM-TYPE: COB370 up to 4.0, COBOL370 from 3.0 (HRCDRHCDIR53, 3.0 in English), OS390 from level 12, whose
        // DIALECT"OS390" sets it (rhcdirb9 of REUZE Developer 6.0d, HRCDRHCDIRB9).
        for syntax in ["MF:VC-2.1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-13", "MF:LEVEL-15"] {
            assert_eq!(taken(syntax, "PERFORM-TYPE\"COB370\"").perform_depth, taken("MF", "PERFORM-TYPE\"COBOL370\"").perform_depth, "{syntax}");
        }
        for (line, reason, before, from) in [
            (
                "PERFORM-TYPE\"COBOL370\"",
                "perform-type-cobol370-came-with-3.0",
                &["MF:LEVEL-11", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-15", "MF:VC-2.1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18"][..],
                &["MF:VC-3.0", "MF:LEVEL-19", "MF:VC-4.0", "MF:VC-5.0", "MF"][..],
            ),
            (
                "PERFORM-TYPE\"OS390\"",
                "perform-type-os390-came-with-level-12",
                &["MF:LEVEL-11", "MF:SX-2.2", "MF:LEVEL-10", "MF:OC-4.1"][..],
                &["MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-13", "MF:LEVEL-15", "MF:VC-2.1", "MF:LEVEL-16", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-4.0", "MF:VC-5.0", "MF"][..],
            ),
        ] {
            for syntax in before {
                assert_eq!(refused(syntax, line), [format!("not supported: the option {line}, {}", why(reason))], "{syntax}");
            }
            for syntax in from {
                assert_eq!(taken(syntax, line).perform_depth, taken("MF", "PERFORM-TYPE\"OSVS\"").perform_depth, "{syntax} {line}");
            }
        }
        // DIALECT"RM" sets PERFORM-TYPE"RM" at once, and one after it wins (HRCDRHCDIR53 of 3.0, in English).
        for (line, same) in [("DIALECT\"RM\"", "PERFORM-TYPE\"RM\""), ("DIALECT\"RM\" PERFORM-TYPE\"OSVS\"", "PERFORM-TYPE\"OSVS\"")] {
            for syntax in ["MF:VC-3.0", "MF"] {
                assert_eq!(applied(syntax, line, Place::BeforeAll).0.perform_depth, taken("MF", same).perform_depth, "{syntax} {line}");
            }
        }
        for syntax in ["MF:VC-5.0", "MF:LEVEL-20", "MF", "MF:LEVEL-11", "MF:SX-2.0", "MF:OC-4.1"] {
            for place in [Place::BeforeAll, Place::Outside] {
                assert_eq!(applied(syntax, "PERFORM-TYPE\"COB370\"", place).1, [format!("not supported: the option PERFORM-TYPE\"COB370\", {}", why("perform-type-cob370-up-to-4.0"))], "{syntax}");
            }
        }
        for syntax in ["MF:VC-5.0", "MF"] {
            taken(syntax, "PERFORM-TYPE\"COBOL370\" PERFORM-TYPE\"OS390\"");
        }
        // COMP5-BYTE-ORDER is a directive of 2.1 to 2.2 Update 2 (HRCDRHCDIRCD), NATIVE its default; gone from 2.3 on.
        for syntax in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:LEVEL-16", "MF:LEVEL-17"] {
            assert!(taken(syntax, "COMP5-BYTE-ORDER\"NATIVE\"").does_same(&Settings::new(rules(syntax))), "{syntax}");
            assert_eq!(refused(syntax, "COMP5-BYTE-ORDER\"PORTABLE\""), [format!("not supported: the option COMP5-BYTE-ORDER\"PORTABLE\", {COMP5_PORTABLE}")], "{syntax}");
        }
        for syntax in ["MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
            for line in ["COMP5-BYTE-ORDER\"NATIVE\"", "COMP5-BYTE-ORDER\"PORTABLE\""] {
                assert_eq!(refused(syntax, line), [format!("not supported: the option {line}, {}", why("comp5-byte-order-gone-with-2.3"))], "{syntax}");
            }
        }
        for syntax in ["MF:LEVEL-19", "MF", "MF:LEVEL-12"] {
            let all = refused(syntax, "COMP5-BYTE-ORDER\"NATIVE\"");
            assert!(all.len() == 1 && all[0].starts_with("not supported: the option COMP5-BYTE-ORDER\"NATIVE\", "), "{syntax}: {all:?}");
        }
    }

    /// What DIALECT"MF" and DIALECT"ANS85" set before level 16 (T0420; docs/evidence/micro-focus.md): rhcdirb7 and rhcdirb0
    /// of the online help of Server Express 4.0 to 5.1 (amc.rocketsoftware.co.jp), Server Express 5.1 WrapPack 2 and Net
    /// Express 5.1 WrapPack 1 (docs.rocketsoftware.com), Net Express 5.0 (Wayback Machine) and REUZE Developer 6.0d, the same
    /// as HRCDRHCDIRB7 and HRCDRHCDIRB0 of 2.1; DIALECT in cyadir of Server Express 2.0 and 2.2 SP1; no DIALECT in cyadir of
    /// Object COBOL 4.1. Also RECMODE (rhcdir5h) and PERFORM-TYPE (rhcdir53), whose values of mainframe dialects came with
    /// level 12.
    #[test]
    fn micro_focus_dialects_before_16_rhcdirb7_rhcdirb0() {
        const WITHOUT_BOOK: &str = "as no book of the directives of Net Express 3.0 or 3.1 was found: none in reference/micro-focus, none among the 20 books of Net Express 3.0 J and the 16 of 4.0 J listed by support/manuals.asp of amc, and none by the searches with a browser of T0435 (Yahoo! JAPAN in English, Japanese and Chinese, the Wayback Machine, archive.org, docs.rocketsoftware.com); and the books of level 11 (cyadir of Server Express 2.0 and 2.2 SP1) differ in what it sets";
        let sets = directive_sets::micro_focus();
        let rules = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax);
        let applied = |syntax: &str, line: &str| {
            let mut settings = Settings::new(rules(syntax));
            let out = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (settings, out)
        };
        let sorted = |list: &str| {
            let mut all: Vec<String> = settings(list).unwrap().iter().map(|s| without_hyphens(&s.text)).collect();
            all.sort();
            all
        };
        let old = |book: &str, dialect: &str| sets.list(dialect, book).unwrap();
        let differ = |a: &str, b: &str| {
            let (a, b) = (sorted(a), sorted(b));
            (a.iter().filter(|i| !b.contains(i)).cloned().collect::<Vec<_>>(), b.iter().filter(|i| !a.contains(i)).cloned().collect::<Vec<_>>())
        };

        // The book of each product and level; a level alone stands for its latest product.
        let books = [
            ("MF:SX-2.0", "SX-2.0"),
            ("MF:SX-2.2", "SX-2.2"),
            ("MF:LEVEL-11", "SX-2.2"),
            ("MF:NE-4.0", "NE-4.0"),
            ("MF:SX-4.0-SP1", "SX-4.0-SP1"),
            ("MF:SX-4.0-SP2", "SX-4.0-SP1"),
            ("MF:NE-5.0", "NE-4.0"),
            ("MF:SX-5.0", "SX-4.0-SP1"),
            ("MF:NE-5.1", "NE-5.1"),
            ("MF:LEVEL-12", "NE-5.1"),
            ("MF:LEVEL-13", "NE-5.1"),
            ("MF:LEVEL-14", "NE-5.1"),
            ("MF:LEVEL-15", "NE-5.1"),
        ];
        for dialect in ["MF", "ANS85"] {
            for (syntax, book) in books {
                assert_eq!(old_dialect_list(dialect, &rules(syntax)), Some(Ok(old(book, dialect))), "{syntax}");
            }
            for syntax in ["MF:LEVEL-16", "MF:VC-2.1", "MF:LEVEL-18", "MF:VC-5.0", "MF"] {
                assert_eq!(old_dialect_list(dialect, &rules(syntax)), None, "{syntax}");
            }
            for syntax in ["MF:NE-3.0", "MF:NE-3.1"] {
                assert_eq!(old_dialect_list(dialect, &rules(syntax)), Some(Err(WITHOUT_BOOK)), "{syntax}");
            }
            for syntax in ["MF:OC-4.1", "MF:COBOL-3.2", "MF:LEVEL-10", "MF:LEVEL-1"] {
                assert_eq!(old_dialect_list(dialect, &rules(syntax)), Some(Err(why("dialect-came-with-level-11"))), "{syntax}");
            }
            assert_eq!(old("NE-4.0", dialect), old("SX-4.0-SP1", dialect));
        }
        // The others are only for the grammars.
        assert_eq!(old_dialect_list("OSVS", &rules("MF:SX-2.2")), None);
        assert!(sets.list("OSVS", "SX-2.2").is_none() && sets.list_for_grammars("OSVS", "SX-2.2").is_ok());

        // The lists against each other: 5.1 is 2.1 word for word (HRCDRHCDIRB7, B0); 4.0 to 5.0 have NOAMODE and lack
        // COMP5-BYTE-ORDER"NATIVE" and DPC-IN-SUBSCRIPT; Server Express 2.0 has NOAMODE, and NESTCALL in ANS85, besides 2.2 SP1.
        for dialect in ["MF", "ANS85"] {
            assert_eq!(sorted(old("NE-5.1", dialect)), sorted(micro_focus_dialect_of(dialect, &rules("MF:VC-2.1")).unwrap()), "{dialect}");
        }
        assert_eq!(differ(old("NE-4.0", "MF"), old("NE-5.1", "MF")), (vec!["NOAMODE".to_string()], vec!["COMP5BYTEORDER\"NATIVE\"".to_string()]));
        assert_eq!(differ(old("NE-4.0", "ANS85"), old("NE-5.1", "ANS85")), (vec!["NOAMODE".to_string()], vec!["DPCINSUBSCRIPT".to_string()]));
        assert_eq!(differ(old("SX-2.0", "MF"), old("SX-2.2", "MF")), (vec!["NOAMODE".to_string()], vec![]));
        assert_eq!(differ(old("SX-2.0", "ANS85"), old("SX-2.2", "ANS85")), (vec!["NESTCALL".to_string(), "NOAMODE".to_string()], vec![]));
        assert_eq!((settings(old("SX-2.2", "MF")).unwrap().len(), settings(old("SX-2.2", "ANS85")).unwrap().len()), (66, 77));
        assert_eq!((settings(old("NE-5.1", "MF")).unwrap().len(), settings(old("NE-5.1", "ANS85")).unwrap().len()), (104, 80));

        // Levels 12 to 15: DIALECT"MF" sets the defaults again, as at level 16; it has no FASTINIT.
        for syntax in ["MF:LEVEL-12", "MF:NE-5.1", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:NE-4.0", "MF:LEVEL-13", "MF:LEVEL-15"] {
            let (settings, out) = applied(syntax, "DIALECT\"MF\"");
            assert_eq!(out, Vec::<String>::new(), "{syntax}");
            assert!(settings.does_same(&Settings::new(rules(syntax))), "{syntax}");
            assert!(!settings.fast_init, "{syntax}");
        }
        // DIALECT"ANS85": taken at level 12, which has the communication module with COMS85 (atcomm of Server Express 4.0 SP2),
        // and from level 13 on, where a program with the module is refused (COBCH1895).
        for syntax in ["MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:LEVEL-13", "MF:LEVEL-15"] {
            let (settings, out) = applied(syntax, "DIALECT\"ANS85\"");
            assert_eq!(out, Vec::<String>::new(), "{syntax}");
            assert_eq!(settings.mf_dialect, "ANS85", "{syntax}");
        }
        // Level 11 (cyadir of Server Express 2.0 and 2.2 SP1): with DIALECT"MF" programs do the same as without it. NOAPOST in
        // its list is QUOTE, which is there too, so an APOST before it is undone and one after it counts. By itself NOAPOST is
        // no directive: the page of APOST has no NO form. MF"11" in the list is not the default, MF"10", but changes nothing
        // here (see `apply_in_source`). DIALECT"ANS85" sets CURRENT-DATE"MMDDYYYY", the default there, and
        // is refused for NODBCSOSSI, which no page of a directive has.
        for syntax in ["MF:LEVEL-11", "MF:SX-2.2", "MF:SX-2.0"] {
            for line in ["DIALECT\"MF\"", "APOST DIALECT\"MF\""] {
                let (settings, out) = applied(syntax, line);
                assert_eq!(out, Vec::<String>::new(), "{syntax}: {line}");
                assert!(settings.does_same(&Settings::new(rules(syntax))), "{syntax}: {line}");
                assert!(!settings.fast_init, "{syntax}: {line}");
            }
            let (settings, out) = applied(syntax, "DIALECT\"MF\" APOST");
            assert_eq!(out, Vec::<String>::new(), "{syntax}");
            assert!(settings.does_same(&applied(syntax, "APOST").0) && !settings.does_same(&Settings::new(rules(syntax))), "{syntax}");
            assert_eq!(applied(syntax, "NOAPOST").1, ["not supported: the option NOAPOST"], "{syntax}");
            let (settings, out) = applied(syntax, "DIALECT\"ANS85\"");
            assert_eq!((settings.current_date, out), (CurrentDate::MonthFirstLongYear, vec!["not supported: the option DIALECT\"ANS85\", as it sets NODBCSOSSI: not supported: the option NODBCSOSSI".to_string()]), "{syntax}");
        }
        for syntax in ["MF:NE-3.0", "MF:NE-3.1"] {
            for line in ["DIALECT\"MF\"", "DIALECT\"ANS85\""] {
                assert_eq!(applied(syntax, line).1, [format!("not supported: the option {line}, {WITHOUT_BOOK}")], "{syntax}");
            }
        }
        // Up to level 10 no DIALECT at all, from outside the source too.
        for syntax in ["MF:LEVEL-10", "MF:OC-4.1"] {
            let mut settings = Settings::new(rules(syntax));
            let out = settings.apply(&Line::Set("DIALECT\"ANS85\"".into()), Place::Outside);
            assert_eq!(out, [format!("not supported: the option DIALECT\"ANS85\", {}", why("dialect-came-with-level-11"))], "{syntax}");
        }
        // Those of the mainframe are refused there, whatever the lists of 2.1 and later set (rhcdirb3 to bc of REUZE Developer 6.0d).
        for syntax in ["MF:LEVEL-11", "MF:SX-2.2", "MF:NE-3.0", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:NE-5.1", "MF:LEVEL-13", "MF:LEVEL-15"] {
            for dialect in ["OSVS", "DOSVS", "VSC21", "VSC22", "VSC23", "VSC24", "COBOL370", "COBOL371", "COBOL372", "ENTCOBOL", "MVS", "OS390"] {
                let line = format!("DIALECT\"{dialect}\"");
                assert_eq!(applied(syntax, &line).1, [format!("not supported: the option {line}, {MAINFRAME_DIALECT_BEFORE_16}")], "{syntax}");
            }
        }

        // RECMODE and PERFORM-TYPE: the values of the mainframe dialects came with level 12 (rhcdir5h, rhcdir53 of Server
        // Express 4.0); up to level 11 the pages have F, V and OSVS, and MF, OSVS and RM. RECMODE"VSC23" is described there too,
        // under Comments of the RECMODE page of cyadir (Object COBOL 4.1, Server Express 2.0, 2.0.11 SP1, 2.2 SP1): taken.
        for syntax in ["MF:LEVEL-11", "MF:SX-2.2", "MF:LEVEL-10", "MF:OC-4.1"] {
            for value in ["ENTCOBOL", "MVS", "OS390", "VSC21", "VSC24"] {
                let line = format!("RECMODE\"{value}\"");
                assert_eq!(applied(syntax, &line).1, [format!("not supported: the option {line}, {}", why("recmode-came-with-level-12"))], "{syntax}");
            }
            for value in ["ENTCOBOL", "VSC2"] {
                let line = format!("PERFORM-TYPE\"{value}\"");
                assert_eq!(applied(syntax, &line).1, [format!("not supported: the option {line}, {}", why("perform-type-came-with-level-12"))], "{syntax}");
            }
            for line in ["RECMODE\"OSVS\"", "RECMODE\"VSC23\"", "PERFORM-TYPE\"OSVS\"", "PERFORM-TYPE\"RM\""] {
                assert_eq!(applied(syntax, line).1, Vec::<String>::new(), "{syntax} {line}");
            }
        }
        for syntax in ["MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-15"] {
            for line in ["RECMODE\"ENTCOBOL\"", "RECMODE\"VSC24\"", "PERFORM-TYPE\"ENTCOBOL\"", "PERFORM-TYPE\"VSC2\""] {
                assert_eq!(applied(syntax, line).1, Vec::<String>::new(), "{syntax} {line}");
            }
        }
    }

    /// The values which came with a later product are refused also in cobol.dir, where the compiler of 2.3 and before
    /// goes on without a directive it rejects (see `passes_over_rejected_in_cobol_dir`): such a directive is passed
    /// over, but a value is not, as no page tells what that compiler does with it. HRCDRHCDIRCE,
    /// HRCDRHCDIR61 of Enterprise Developer 2.3.
    #[test]
    fn micro_focus_values_by_product_in_cobol_dir_hrcdrhcdirce_61() {
        let at = |syntax: &str, text: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let own = vec![true; text.split_whitespace().count()];
            settings.apply_cobol_dir(text, &own)
        };
        for (text, why) in [
            ("NO-SOURCETABSTOP", "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of SOURCETABSTOP of 2.3 (HRCDRHCDIRCE"),
            ("SIGN\"LEADING\"", "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of SIGN of 2.3 (HRCDRHCDIR61"),
            ("SIGN\"ROCKET\"", "which came with Visual COBOL and Enterprise Developer 11.0"),
        ] {
            let (refused, passed) = at("MF:VC-2.3", text);
            assert!(refused.len() == 1 && refused[0].starts_with(&format!("not supported: the option {text}, {why}")), "{text}: {refused:?}");
            assert!(passed.is_empty(), "{text}: {passed:?}");
        }
        // A directive which 2.3 does not have is passed over there, as before.
        let (refused, passed) = at("MF:VC-2.3", "EBC-COL-SEQ");
        assert!(refused.is_empty() && passed.len() == 1 && passed[0].contains("is passed over"), "{refused:?} {passed:?}");
    }

    /// Where DBSPACE and NODBSPACE may be, by the page of each product (HRCDRHCDIR2J): "$SET: 任意" in 2.1, 2.2,
    /// 2.2 Update 1, 2.2 Update 2 and 2.3, so taken between programs and in a program, where they count for what is
    /// compiled after them (HHBUCHCOMP08; by statement in `dbspace_later_set_hhbuchcomp08` of micro_focus_dbcs.rs in
    /// cobaltite-interp); "初期" in 2.3 Update 1, 2.3 Update 2, 3.0 and
    /// 4.0 and "最初の行" from 5.0, Initial (HRCDRHCDIR0X), so refused after the first line of COBOL code. Level 18
    /// alone stands for 2.3 Update 2. The levels up to 15 are as 2.1 to 2.3: "$SET: Any" in cyadir of Object COBOL 4.1
    /// and Server Express 2.2 SP1, "$SET 任意の行" in that of Server Express 4.0 SP2. T0398, T0403.
    #[test]
    fn micro_focus_dbspace_set_anywhere_until_2_3_hrcdrhcdir2j() {
        let at = |syntax: &str, line: &str, place: Place| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let refused = settings.apply(&Line::Set(line.into()), place);
            (refused, settings.dbcs_space)
        };
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17", "MF:OC-4.1", "MF:SX-2.2", "MF:SX-4.0-SP2", "MF:LEVEL-10", "MF:LEVEL-12", "MF:LEVEL-14"] {
            // Between programs it is taken for the programs after it.
            assert_eq!(at(syntax, "NODBSPACE", Place::BetweenPrograms), (vec![], false), "{syntax}");
            assert_eq!(at(syntax, "NODBSPACE DBSPACE", Place::BetweenPrograms), (vec![], true), "{syntax}");
            // In a program too, for what is compiled after it (HHBUCHCOMP08).
            assert_eq!(at(syntax, "DBSPACE", Place::InProgram), (vec![], true), "{syntax}");
            assert_eq!(at(syntax, "NODBSPACE", Place::InProgram), (vec![], false), "{syntax}");
            assert_eq!(at(syntax, "NODBSPACE DBSPACE", Place::InProgram), (vec![], true), "{syntax}");
        }
        let initial = |text: &str, word: &str| {
            format!("not supported: the option {text}, which is not before the first line of COBOL code (HRCDRHCDIR2J: \"$SET: {word}\", Initial, HRCDRHCDIR0X)")
        };
        for (syntax, word) in [
            ("MF:VC-2.3-U1", "初期"),
            ("MF:VC-2.3-U2", "初期"),
            ("MF:LEVEL-18", "初期"),
            ("MF:VC-3.0", "初期"),
            ("MF:VC-4.0", "初期"),
            ("MF:VC-5.0", "最初の行"),
            ("MF", "最初の行"),
        ] {
            for place in [Place::BetweenPrograms, Place::InProgram] {
                for text in ["DBSPACE", "NODBSPACE"] {
                    assert_eq!(at(syntax, text, place).0, [initial(text, word)], "{syntax} {text} {place:?}");
                }
            }
            assert_eq!(at(syntax, "NODBSPACE", Place::BeforeAll), (vec![], false), "{syntax}");
        }
    }

    /// CHECKREFMOD stays refused, with the reason of the page of each product (GUID-874F9C72): that of Enterprise
    /// Developer 2.3 has no restriction but does not tell what a failed check does (so also the levels 16 and 17, and
    /// 2.2 to 2.2 Update 2); those of 2.3 Update 1 and Update 2 (and Visual COBOL 2.3 Update 2) and HRCDRHCDIR0D of 3.0,
    /// 4.0 and 5.0 support it only for managed COBOL, level 18 alone being 2.3 Update 2; HRCDRHCDIR0D of 6.0 to 10.0
    /// and the page of 11.0 only for JVM COBOL. NOCHECKREFMOD, the default, is taken there. HRCDRHCDIR0W of 2.1 does not
    /// list it, so before 2.2 both are refused as not there. T0398. Where the page of 2.3 leaves it open, it is the point
    /// UDI008 of the registry, refused at the default and at every other level of the policy (T0399).
    #[test]
    fn micro_focus_checkrefmod_reason_by_product_guid_874f9c72() {
        let at = |syntax: &str, text: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            settings.apply(&Line::Set(text.into()), Place::BeforeAll)
        };
        let untold = "as the page of CHECKREFMOD of 2.3 (GUID-874F9C72 of Enterprise Developer 2.3) turns on the check of the bounds of reference modification but does not tell what a failed check does";
        let managed = "which its page tells is supported only for managed COBOL (GUID-874F9C72 of Enterprise Developer 2.3 Update 1 and 2.3 Update 2; HRCDRHCDIR0D of 3.0, 4.0 and 5.0), which is not made here";
        let jvm = "which its page tells is supported only for JVM COBOL (HRCDRHCDIR0D of 6.0 to 10.0, GUID-874F9C72 of 11.0)";
        // Where the page of 2.3 leaves it open it is the point UDI008, which no level of the policy accepts.
        let untold_at = |syntax: &str, levels: &[&str]| {
            let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            for level in levels {
                rules.unspecified.take(level).unwrap();
            }
            Settings::new(Arc::new(rules)).apply(&Line::Set("CHECKREFMOD".into()), Place::BeforeAll)
        };
        for syntax in ["MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17"] {
            for (levels, then) in [
                (&[][..], "the manuals (searched: GUID-874F9C72 of Enterprise Developer 2.3"),
                (&["UDI008=unguaranteed"], "unguaranteed was asked, but no choice is recorded"),
                (&["unguaranteed"], "unguaranteed was asked, but no choice is recorded"),
                (&["unspecified.directives.checkrefmod-failure-2x=measured"], "measured was asked, but no source may be measured for MF"),
            ] {
                let all = untold_at(syntax, levels);
                let start = format!("not supported: the option CHECKREFMOD, {untold} (UDI008 unspecified.directives.checkrefmod-failure-2x, unknown: ");
                assert!(all.len() == 1 && all[0].starts_with(&start) && all[0].contains(then) && all[0].ends_with("; no level accepts it)"), "{syntax} {levels:?}: {all:?}");
            }
            assert_eq!(at(syntax, "NOCHECKREFMOD"), [""; 0], "{syntax}");
        }
        for (syntaxes, why) in [
            (&["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19", "MF:VC-5.0", "MF:LEVEL-20"][..], managed),
            (&["MF:VC-6.0", "MF:LEVEL-21", "MF:VC-10.0", "MF:VC-11.0", "MF"][..], jvm),
        ] {
            for syntax in syntaxes {
                assert_eq!(at(syntax, "CHECKREFMOD"), [format!("not supported: the option CHECKREFMOD, {why}")], "{syntax}");
                assert_eq!(at(syntax, "NOCHECKREFMOD"), [""; 0], "{syntax}");
            }
        }
        // HRCDRHCDIR0W of Enterprise Developer 2.1 does not list it; that of 2.2 does.
        let came = "which came with Visual COBOL and Enterprise Developer 2.2: the list of the directives of Enterprise Developer 2.1 (HRCDRHCDIR0W) does not have it, nor do the books of the levels before 16";
        for syntax in ["MF:VC-2.1", "MF:LEVEL-12", "MF:LEVEL-15"] {
            for text in ["CHECKREFMOD", "NOCHECKREFMOD"] {
                assert_eq!(at(syntax, text), [format!("not supported: the option {text}, {came}")], "{syntax} {text}");
            }
        }
    }

    /// NOBWZSTAR is the default up to level 11 (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1, system-reference-2-33 of
    /// COBOL for UNIX 5.0), BWZSTAR from level 12 on (rhcdir1l of Server Express 4.0 to 5.1, HRCDRHCDIR1L). Up to Object
    /// COBOL 4.1 BWZSTAR needs EARLY-RELEASE.
    #[test]
    fn default_of_bwz_star_by_release_hrcdrhcdir1l() {
        let of = |syntax: &str| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
        for (syntax, is_on, takes) in [
            ("MF:LEVEL-9", false, false),
            ("MF:COBOL-3.2", false, false),
            ("MF:OC-4.1", false, false),
            ("MF:NE-3.0", false, true),
            ("MF:NE-3.1", false, true),
            ("MF:SX-2.0", false, true),
            ("MF:SX-2.2", false, true),
            ("MF:LEVEL-11", false, true),
            ("MF:NE-4.0", true, true),
            ("MF:SX-4.0-SP1", true, true),
            ("MF:SX-5.0", true, true),
            ("MF:NE-5.1", true, true),
            ("MF:LEVEL-12", true, true),
            ("MF:LEVEL-14", true, true),
            ("MF:VC-2.1", true, true),
            ("MF:VC-11.0", true, true),
            ("MF:VC-12.0", true, true),
        ] {
            let mut settings = of(syntax);
            assert_eq!((settings.flags.bwz_star, settings.is_without_bwz_star_by_default()), (is_on, !is_on), "{syntax}");
            let told = settings.apply(&Line::Set("BWZSTAR".into()), Place::BeforeAll);
            assert_eq!((told.is_empty(), settings.flags.bwz_star), (takes, takes), "{syntax} {told:?}");
            assert!(takes || told[0].contains("BWZSTAR, as it needs EARLY-RELEASE, which is not supported"), "{syntax} {told:?}");
            assert_eq!(settings.apply(&Line::Set("NOBWZSTAR".into()), Place::BeforeAll), [""; 0], "{syntax}");
            assert!(!settings.flags.bwz_star, "{syntax}");
        }
        assert!(Settings::new(Rules::of(Dialect::MicroFocus)).flags.bwz_star && Settings::new(Rules::of(Dialect::Ibm)).flags.bwz_star);
    }

    /// The defaults by product (T0399), of the Japanese Enterprise Developer pages: NOPRESERVECASE in 2.1 to 2.3,
    /// PRESERVECASE with DIALECT"ENTCOBOL" there and from 2.3 Update 1 on (HRCDRHCDIRC9); NOFASTINIT in 2.1 to 2.3
    /// Update 2, FASTINIT from 3.0 (GUID-4ADDAE29), and none before level 16; SOURCE-ENCODING"OEM" in 2.1 to 2.3
    /// Update 1, "ANSI" from 2.3 Update 2 (GUID-8D8BB85B). Levels 16 and 17 are 2.2 and 2.2 Update 1, level 18 alone
    /// 2.3 Update 2. Through programs in cobaltite-interp/tests/micro_focus_defaults.rs.
    #[test]
    fn micro_focus_defaults_by_product_hrcdrhcdirc9_guid_4addae29_guid_8d8bb85b() {
        let of = |syntax: &str| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
        let defaults = |syntax: &str| {
            let s = of(syntax);
            (s.preserves_case, s.fast_init, s.source_encoding)
        };
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17"] {
            assert_eq!(defaults(syntax), (false, false, Encoding::Oem), "{syntax}");
        }
        assert_eq!(defaults("MF:VC-2.3-U1"), (true, false, Encoding::Oem));
        for syntax in ["MF:VC-2.3-U2", "MF:LEVEL-18"] {
            assert_eq!(defaults(syntax), (true, false, Encoding::Ansi), "{syntax}");
        }
        for syntax in ["MF:VC-3.0", "MF:LEVEL-19", "MF:VC-5.0", "MF:VC-11.0", "MF:VC-12.0", "MF"] {
            assert_eq!(defaults(syntax), (true, true, Encoding::Ansi), "{syntax}");
        }
        // Before level 16 there is no FASTINIT, PRESERVECASE nor SOURCE-ENCODING (directives/MF.toml): INITIALIZE as the Language
        // Reference has it, and the others as they were.
        for syntax in ["MF:LEVEL-12", "MF:LEVEL-15", "MF:SX-4.0-SP2", "MF:OC-4.1"] {
            assert_eq!(defaults(syntax), (true, false, Encoding::Ansi), "{syntax}");
        }
        // The other dialects are not touched.
        assert!(Settings::new(Rules::of(Dialect::Ibm)).preserves_case);
        // PRESERVECASE given is taken. With DIALECT"ENTCOBOL" it is the default there; what is given holds, before or after it.
        for syntax in ["MF:VC-2.3", "MF:VC-2.1", "MF:LEVEL-16"] {
            let mut settings = of(syntax);
            assert_eq!(settings.apply(&Line::Set("PRESERVECASE".into()), Place::BeforeAll), [""; 0], "{syntax}");
            assert!(settings.preserves_case, "{syntax}");
            for (line, keeps) in [
                ("DIALECT\"ENTCOBOL\"", true),
                ("DIALECT\"OS390\"", false),
                ("DIALECT\"ENTCOBOL\" DIALECT\"MF\"", false),
                ("DIALECT\"ENTCOBOL\" NOPRESERVECASE", false),
                ("NOPRESERVECASE DIALECT\"ENTCOBOL\"", false),
                ("PRESERVECASE DIALECT\"OS390\"", true),
            ] {
                let mut settings = of(syntax);
                assert_eq!(settings.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{syntax} {line}");
                assert_eq!(settings.preserves_case, keeps, "{syntax} {line}");
            }
        }
        // From outside, SOURCE-ENCODING"OEM" is no change there, and ANSI is one.
        let outside = |syntax: &str, text: &str| {
            let mut settings = of(syntax);
            assert_eq!(settings.apply(&Line::Set(text.into()), Place::Outside), [""; 0]);
            settings.source_encoding
        };
        assert_eq!(outside("MF:VC-2.3", "SOURCE-ENCODING\"ANSI\""), Encoding::Ansi);
        assert_eq!(outside("MF:VC-2.3-U2", "SOURCE-ENCODING\"OEM\""), Encoding::Oem);
    }

    /// ARITHMETIC: "$SET: No" in cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1, rhcdir1a of REUZE Developer 6.0d
    /// (level 14) and HRCDRHCDIR1A of Studio Enterprise Edition 6.0 SP1 (level 15), "$SET: 不可" on its page of
    /// Enterprise Developer 2.2 and 2.2 Update 1 (HRCDRHCDIR1A of ED22 and ED22U1; levels 16 and 17 alone), so a value which
    /// changes something is refused in any $SET there, and one which changes nothing is taken with a warning; "初期" in 2.1 and
    /// from 2.2 Update 2 on, so taken before the first program. From outside the source it is taken; a DIALECT which sets it
    /// is not refused for it. Level 13, of which no page is here, is as 12 and 14.
    #[test]
    fn micro_focus_arithmetic_not_in_set_cyadir_hrcdrhcdir1a() {
        let after = |syntax: &str, outside: &str, text: &str, place: Place| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            assert_eq!(settings.apply(&Line::Set(outside.into()), Place::Outside), [""; 0], "{syntax} {outside}");
            let before = settings.rules.run.precision;
            let given = settings.apply_in_source(&Line::Set(text.into()), place);
            (given, before == settings.rules.run.precision)
        };
        let page = "its page does not let it be in $SET (HRCDRHCDIR1A of Studio Enterprise Edition 6.0 SP1 and of Enterprise Developer 2.2 and 2.2 Update 1, rhcdir1a of REUZE Developer 6.0d, cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1)";
        let why = |text: &str| format!("not supported: the option {text}, in the source, as {page}, and it changes how arithmetic expressions are evaluated: give it outside the source, as with --directives");
        let warning = format!("the directive ARITHMETIC\"MF\" in the source is taken here, but {page}");
        let (osvs, mf) = ("ARITHMETIC\"OSVS\"", "ARITHMETIC\"MF\"");
        for syntax in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:LEVEL-10", "MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-11", "MF:NE-4.0", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:NE-5.1", "MF:LEVEL-12", "MF:LEVEL-13", "MF:LEVEL-14", "MF:LEVEL-15", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:LEVEL-16", "MF:LEVEL-17"] {
            for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(after(syntax, "", osvs, place), ((vec![why(osvs)], vec![]), true), "{syntax} {place:?}");
                assert_eq!(after(syntax, "", "ARITHMETIC(VSC2)", place), ((vec![why("ARITHMETIC(VSC2)")], vec![]), true), "{syntax} {place:?}");
                // The default changes nothing, unless another value was given outside.
                assert_eq!(after(syntax, "", mf, place), ((vec![], vec![warning.clone()]), true), "{syntax} {place:?}");
                assert_eq!(after(syntax, osvs, mf, place), ((vec![why(mf)], vec![]), true), "{syntax} {place:?}");
            }
            // A value which is on no page is refused as such.
            assert_eq!(after(syntax, "", "ARITHMETIC\"X\"", Place::BeforeAll), ((vec!["not supported: the option ARITHMETIC\"X\"".to_string()], vec![]), true), "{syntax}");
            assert_eq!(after(syntax, "", osvs, Place::Outside), ((vec![], vec![]), false), "{syntax}");
        }
        for syntax in ["MF:VC-2.2", "MF:VC-2.2-U1", "MF:LEVEL-16", "MF:LEVEL-17"] {
            assert_eq!(after(syntax, "", "DIALECT\"MF\"", Place::BeforeAll), ((vec![], vec![]), true), "{syntax}");
        }
        for syntax in ["MF:VC-2.1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF"] {
            assert_eq!(after(syntax, "", osvs, Place::BeforeAll), ((vec![], vec![]), false), "{syntax}");
            assert_eq!(after(syntax, "", mf, Place::BeforeAll), ((vec![], vec![]), true), "{syntax}");
        }
    }

    /// INTLEVEL"4" is "support of numbers with many digits, enables PIC beyond 9(18)", and "2" the default (HRCDRHCDIR3T of
    /// Enterprise Developer 2.1 to 2.2 Update 1), as is "5", which P64 sets ("INTLEVEL"4" or above", cyadir of Server Express
    /// 4.0 SP2 to 5.1): 38 digits or sixteen x's in place of 18 or eight (HRLHLHCLANU943), with the
    /// sizes of HRLHLHCLANU935, also with IBMCOMP before or after it. From 2.2 Update 2 on every value is ignored, and there are 38.
    #[test]
    fn micro_focus_intlevel_hrcdrhcdir3t_hrlhlhclanu943() {
        let run = |syntax: &str, text: &str, place: Place| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let refused = settings.apply(&Line::Set(text.into()), place);
            (refused, settings.rules.storage.clone())
        };
        // S9(19) and 9(19) COMP, S9(1) COMP-5, 9(38) COMP-X, X(16) COMP-X and COMP-5.
        let sizes = |s: &crate::Storage| {
            let of = |sizes: &Option<crate::Sizes>, n: u64| sizes.as_ref().unwrap().get(n);
            [
                of(&s.signed_binary, 19), of(&s.unsigned_binary, 19), of(&s.signed_native, 1),
                of(&s.comp_x_digits, 38), of(&s.comp_x_characters, 16), of(&s.native_characters, 16),
            ]
        };
        let short = |one: u64| [None, None, Some(one), None, None, None];
        let long = [Some(9), Some(8), Some(1), Some(16), Some(16), Some(16)];
        let long_words = [Some(16), Some(8), Some(2), Some(16), Some(16), Some(16)];
        for syntax in ["MF:SX-2.2", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:NE-5.1", "MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1"] {
            for (text, expected) in [
                ("", short(1)),
                ("INTLEVEL\"4\"", long),
                ("INTLEVEL\"4\" INTLEVEL\"2\"", short(1)),
                ("INTLEVEL\"2\"", short(1)),
                ("INTLEVEL\"5\"", long),
                ("INTLEVEL\"5\" INTLEVEL\"2\"", short(1)),
                ("NOINTLEVEL", short(1)),
                ("IBMCOMP", short(2)),
                ("IBMCOMP INTLEVEL\"4\"", long_words),
                ("INTLEVEL\"4\" IBMCOMP", long_words),
                ("INTLEVEL\"4\" IBMCOMP NOIBMCOMP", long),
                ("IBMCOMP NOIBMCOMP", short(1)),
            ] {
                let (refused, storage) = run(syntax, text, Place::Outside);
                assert_eq!((refused, sizes(&storage)), (Vec::<String>::new(), expected), "{syntax} {text}");
            }
        }
        for syntax in ["MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-11.0", "MF"] {
            for (text, expected) in [("", long), ("INTLEVEL\"2\"", long), ("INTLEVEL\"4\"", long), ("IBMCOMP", long_words), ("IBMCOMP NOIBMCOMP", long)] {
                let (refused, storage) = run(syntax, text, Place::BeforeAll);
                assert_eq!((refused, sizes(&storage)), (Vec::<String>::new(), expected), "{syntax} {text}");
            }
        }
        // P64 sets INTLEVEL"5" "at once", also in $SET, where it may be.
        for syntax in ["MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1"] {
            for place in [Place::Outside, Place::BeforeAll] {
                for (text, expected) in [("P64", long), ("IBMCOMP P64", long_words), ("COBOL370 P64", long), ("P64 INTLEVEL\"2\"", short(1))] {
                    let (refused, storage) = run(syntax, text, place);
                    assert_eq!((refused, sizes(&storage)), (Vec::<String>::new(), expected), "{syntax} {text} {place:?}");
                }
            }
        }
    }

    /// P64 and INTLEVEL tell how many digits there are (HRCDRHCDIR3T, HRCDRHCDIR92), not the bytes of fewer: sizes of a rule file
    /// which are not those of the pages stay, and the others change. IBMCOMP and NOIBMCOMP tell the bytes (HRCDRHCDIR3M,
    /// HRLHLHCLANU935) and, as any option, count before the files (docs/using/rule-files.md).
    #[test]
    fn sizes_of_a_rule_file_with_p64_intlevel_and_ibmcomp_hrcdrhcdir3t_hrcdrhcdir3m() {
        let own = crate::Sizes::Table(vec![(4, 2), (9, 4), (18, 8)], None);
        let after = |text: &str| {
            let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus).with_syntax("MF:SX-5.0"));
            rules.storage.signed_binary = Some(own.clone());
            let mut settings = Settings::new(Arc::new(rules));
            assert!(settings.apply(&Line::Set(text.into()), Place::Outside).is_empty(), "{text}");
            settings.rules.storage.clone()
        };
        for text in ["", "P64", "INTLEVEL\"4\"", "INTLEVEL\"4\" INTLEVEL\"2\"", "NOP64", "P64 NOP64"] {
            let s = after(text);
            assert_eq!(s.signed_binary.as_ref(), Some(&own), "{text}");
            // S9(5) COMP-5 and 9(5) COMP have the bytes of the pages, and 19 digits where the directive gives them.
            let has_long = text.contains("P64") && text != "NOP64" || text == "INTLEVEL\"4\"";
            let unsigned = s.unsigned_binary.unwrap();
            assert_eq!((s.signed_native.unwrap().get(5), unsigned.get(5), unsigned.get(19)), (Some(3), Some(3), has_long.then_some(8)), "{text}");
        }
        for (text, bytes) in [("IBMCOMP", [Some(2), Some(4), None]), ("NOIBMCOMP", [Some(1), Some(3), None]), ("P64 IBMCOMP", [Some(2), Some(4), Some(16)])] {
            let s = after(text).signed_binary.unwrap();
            assert_eq!([1, 5, 19].map(|n| s.get(n)), bytes, "{text}");
        }
        // In the word-storage mode the sizes of the pages are those of words, so these are changed.
        let s = after("IBMCOMP P64").signed_binary.unwrap();
        assert_eq!([5, 19].map(|n| s.get(n)), [Some(4), Some(16)]);
    }

    /// "$SET: No" of INTLEVEL (cyadir of Server Express 1.0 to 5.1, HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.3 Update 2), at
    /// each level from 11 to 17: a value of 4 or above, which gives numbers of more digits, is refused; a lower one and
    /// NOINTLEVEL are taken with a warning, and outside the source without one. From 2.2 Update 2 to 2.3 Update 2, whose
    /// page has every value but "7" ignored, all of them are taken with a warning. The page of 3.0 has no "$SET".
    #[test]
    fn micro_focus_intlevel_not_in_set_hrcdrhcdir3t() {
        let run = |syntax: &str, text: &str, place: Place| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let (refused, warnings) = settings.apply_in_source(&Line::Set(text.into()), place);
            (refused, warnings, settings.rules.storage.comp_x_digits.as_ref().unwrap().get(38))
        };
        let none = Vec::<String>::new;
        let page = "its page does not let it be in $SET (HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.2 Update 1, cyadir of Server Express 1.0 to 5.1)";
        for syntax in ["MF:SX-2.2", "MF:NE-4.0", "MF:NE-5.1", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:LEVEL-11", "MF:LEVEL-12", "MF:LEVEL-16", "MF:LEVEL-17"] {
            for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                for text in ["INTLEVEL\"4\"", "INTLEVEL\"5\"", "INTLEVEL(4)", "INT-LEVEL\"4\""] {
                    let why = format!("not supported: the option {text}, in the source, as {page}, and it changes how many digits numbers can have: give it outside the source, as with --directives");
                    assert_eq!(run(syntax, text, place), (vec![why], none(), None), "{syntax} {text} {place:?}");
                }
                for text in ["INTLEVEL\"2\"", "NOINTLEVEL", "INT-LEVEL\"2\"", "NOINT-LEVEL"] {
                    let warning = format!("the directive {text} in the source is taken here, but {page}");
                    assert_eq!(run(syntax, text, place), (none(), vec![warning], None), "{syntax} {text} {place:?}");
                }
            }
            for text in ["INTLEVEL\"2\"", "NOINTLEVEL"] {
                assert_eq!(run(syntax, text, Place::Outside), (none(), none(), None), "{syntax} {text}");
            }
        }
        let page = "its page does not let it be in $SET, and has every value but \"7\" ignored (HRCDRHCDIR3T of Enterprise Developer 2.2 Update 2 to 2.3 Update 2 and of Visual COBOL 2.3 Update 2)";
        for text in ["INTLEVEL\"2\"", "INTLEVEL\"4\"", "INTLEVEL\"7\"", "INT-LEVEL\"4\"", "NOINTLEVEL"] {
            for syntax in ["MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
                for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                    let warning = format!("the directive {text} in the source is taken here, but {page}");
                    assert_eq!(run(syntax, text, place), (none(), vec![warning], Some(16)), "{syntax} {text} {place:?}");
                }
                assert_eq!(run(syntax, text, Place::Outside), (none(), none(), Some(16)), "{syntax} {text}");
            }
            assert_eq!(run("MF:VC-3.0", text, Place::BeforeAll), (none(), none(), Some(16)), "{text}");
        }
    }

    /// HOST-NUMMOVE and HOST-NUMCOMPARE "2" are the form without a value, whose page tells from Server Express 4.0 SP2 on in the
    /// same words what "2" did before (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1; HRCDRHCDIR8U, HRCDRHCDIR8T);
    /// "1" differs only for characters which are no valid number, and there the program stops. Any other value is refused.
    #[test]
    fn micro_focus_host_numbers_with_a_value_hrcdrhcdir8t_8u_cyadir() {
        let at = |syntax: &str, line: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let refused = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (refused, settings.host_num_move, settings.host_num_compare)
        };
        for syntax in ["MF:OC-4.1", "MF:SX-1.0", "MF:SX-2.2", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-5.0", "MF:VC-12.0", "MF"] {
            for (name, both) in [("HOST-NUMMOVE", (true, false)), ("HOST-NUMCOMPARE", (false, true))] {
                let bare = name.replace('-', "");
                assert_eq!(at(syntax, name), (vec![], both.0, both.1), "{syntax} {name}");
                for value in ["1", "2"] {
                    for form in [format!("{name}\"{value}\""), format!("{bare}({value})"), format!("NO{name} {name}\"{value}\"")] {
                        assert_eq!(at(syntax, &form), (vec![], both.0, both.1), "{syntax} {form}");
                    }
                    let form = format!("{name}\"{value}\" NO{name}");
                    assert_eq!(at(syntax, &form), (vec![], false, false), "{syntax} {form}");
                }
                assert_eq!(at(syntax, &format!("{name}\"3\"")).0, [format!("not supported: the option {name}\"3\"")], "{syntax}");
            }
        }
    }

    /// ARITHMETIC in `$SET` where its page does not let it be there (cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1,
    /// HRCDRHCDIR1A of 2.2 and 2.2 Update 1), with and without a hyphen in its name, before the first program and after it: a
    /// value which changes something is refused, the default is taken with a warning.
    #[test]
    fn micro_focus_arithmetic_not_in_set_with_a_hyphen_cyadir_hrcdrhcdir1a() {
        for syntax in ["MF:OC-4.1", "MF:SX-4.0-SP2", "MF:LEVEL-15", "MF:VC-2.2", "MF:VC-2.2-U1"] {
            for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                for name in ["ARITHMETIC", "ARITH-METIC"] {
                    let run = |value: &str| {
                        let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
                        settings.apply_in_source(&Line::Set(format!("{name}\"{value}\"")), place)
                    };
                    let (refused, warnings) = run("OSVS");
                    assert!(warnings.is_empty(), "{syntax} {name} {place:?}: {warnings:?}");
                    assert_eq!(refused.len(), 1, "{syntax} {name} {place:?}: {refused:?}");
                    let why = format!("not supported: the option {name}\"OSVS\", in the source, as its page does not let it be in $SET");
                    assert!(refused[0].starts_with(&why), "{syntax} {place:?}: {refused:?}");
                    let (refused, warnings) = run("MF");
                    assert!(refused.is_empty(), "{syntax} {name} {place:?}: {refused:?}");
                    assert_eq!(warnings.len(), 1, "{syntax} {name} {place:?}: {warnings:?}");
                    let warning = format!("the directive {name}\"MF\" in the source is taken here, but its page does not let it be in $SET");
                    assert!(warnings[0].starts_with(&warning), "{syntax} {place:?}: {warnings:?}");
                }
            }
        }
    }

    /// DBSPACE"MIXED" came with 2.3 Update 1: the page of DBSPACE of Enterprise Developer 2.3 has only DBSPACE and
    /// NODBSPACE, that of 2.3 Update 1 has MIXED (HRCDRHCDIR2J of ED23 and ED23U1), and so has that of 2.3 Update 2
    /// (VC23U2). Refused before, also at the levels below 18; level 18 alone stands for 2.3 Update 2.
    #[test]
    fn micro_focus_dbspace_mixed_from_2_3_update_1_hrcdrhcdir2j() {
        let at = |syntax: &str, line: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let refused = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (refused, settings.dbcs_space_mixed)
        };
        let why = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of DBSPACE of 2.3 (HRCDRHCDIR2J of Enterprise Developer 2.3)";
        for syntax in ["MF:VC-2.3", "MF:VC-2.2-U2", "MF:VC-2.1", "MF:LEVEL-17", "MF:LEVEL-16"] {
            for line in ["DBSPACE\"MIXED\"", "DBSPACE(MIXED)"] {
                let (refused, mixed) = at(syntax, line);
                assert!(refused.len() == 1 && refused[0].starts_with(&format!("not supported: the option {line}, {why}")), "{syntax} {line}: {refused:?}");
                assert!(!mixed, "{syntax} {line}");
            }
            // DBSPACE and NODBSPACE are on every page.
            assert_eq!(at(syntax, "NODBSPACE DBSPACE").0, [""; 0], "{syntax}");
        }
        for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19", "MF"] {
            assert_eq!(at(syntax, "DBSPACE\"MIXED\""), (vec![], true), "{syntax}");
        }
    }

    /// The level of DBCS and DBSPACE, given or set by other directives "immediately" (HRCDRHCDIR2I,
    /// HRCDRHCDIR2J, HRCDRHCDIR7E), and the default by the platform (HRCDRHCDIR2I, HRCDRHCDIR2P, HRCDRHCDIRB7).
    #[test]
    fn micro_focus_dbcs_levels() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        let of = |text: &str| { let s = set(text); (s.dbcs, s.dbcs_space) };
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        assert_eq!((plain.dbcs, plain.dbcs_space), (None, true));
        assert_eq!(of("NODBCS"), (Some(0), true));
        // NCHAR"2", NCHAR and JAPANESE set NCHAR and DBSPACE (HRCDRHCDIR4J, HRCDRHCDIR8V, HRCDRHCDIR2J).
        for nchar in ["NCHAR\"2\"", "NCHAR", "JAPANESE", "JAPANESE\"2\""] {
            let s = set(&format!("NODBSPACE {nchar}"));
            assert!(s.nchar && s.dbcs_space, "{nchar}");
        }
        assert!(!set("NCHAR NONCHAR").nchar && !plain.nchar);
        // NODBSPACE after NCHAR"2" sets x"2020" again, by the order of the directives (HRCDRHCDIR2J).
        assert!(!set("NCHAR\"2\" NODBSPACE").dbcs_space);
        // "NCHAR and DBCS are mutually exclusive directives" (HRCDRHCDIR4J), in either order; NODBCS is not DBCS.
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        let exclusive = |last: &str| vec![format!("not supported: the option {last}, as NCHAR and DBCS exclude each other (HRCDRHCDIR4J)")];
        for (text, last) in [("DBCS\"3\" NCHAR", "NCHAR"), ("NCHAR\"2\" DBCS\"3\"", "DBCS\"3\""), ("JAPANESE DBCS\"2\"", "DBCS\"2\""), ("DBCS\"1\" JAPANESE\"2\"", "JAPANESE\"2\"")] {
            assert_eq!(refused(text), exclusive(last), "{text}");
        }
        assert!(refused("DBCS\"3\" NODBCS NCHAR").is_empty() && refused("NCHAR NONCHAR DBCS\"3\"").is_empty());
        assert!(set("DBCS\"3\" NODBCS NCHAR").nchar);
        assert_eq!(of("DBCS\"1\""), (Some(1), true));
        assert_eq!(of("NODBSPACE DBCS\"2\""), (Some(2), true));
        assert_eq!(of("DBCS\"3\" NODBSPACE"), (Some(3), false));
        assert_eq!(of("NODBSPACE DBCS\"3\""), (Some(3), false));
        for two in ["SAA", "VSC2\"2\"", "VSC2\"3\""] {
            assert_eq!(of(&format!("NODBSPACE {two}")), (Some(2), true), "{two}");
        }
        assert_eq!(of("NODBSPACE COBOL370").0, Some(3));
        assert_eq!(of("NODBSPACE COBOL370").1, true);
        assert_eq!(of("XOPEN").0, Some(3));
        assert_eq!(of("XOPEN\"4\"").0, Some(3));
        assert!(set("DBCSSOSI").dbcs_sosi && !set("DBCSSOSI NODBCSSOSI").dbcs_sosi);
        // DBCHECK is the default (HRCDRHCDIR2H).
        assert!(plain.dbcs_check && !set("NODBCHECK").dbcs_check && set("NODBCHECK DBCHECK").dbcs_check);
        let on = |platform: Option<Platform>, text: &str| {
            let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus));
            rules.platform = platform;
            let mut s = Settings::new(Arc::new(rules));
            if !text.is_empty() {
                assert_eq!(s.apply(&Line::Set(text.into()), Place::BeforeAll), [""; 0]);
            }
            s.dbcs_level()
        };
        assert_eq!(on(Some(Platform::Windows), ""), Ok(3));
        assert!(on(Some(Platform::Unix), "").unwrap_err().contains("HRCDRHCDIRB7"));
        assert!(on(None, "").unwrap_err().contains("do not tell the platform"));
        assert_eq!(on(Some(Platform::Unix), "NODBCS"), Ok(0));
        assert_eq!(on(None, "DBCS\"2\""), Ok(2));
        // The pages of DBCS of 2.1 to 4.0 give NODBCS with no platform (HRCDRHCDIR2I of ED21 to VC40, among them ED23,
        // ED23U1 and VC23U2), while DIALECT"MF" sets DBCS"3" (HRCDRHCDIR2P, HRCDRHCDIRB7 of the same books): not known
        // on any platform. DBCS"3" on Windows came with 5.0.
        let of_version = |syntax: &str, platform: Option<Platform>, text: &str| {
            let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            rules.platform = platform;
            let mut s = Settings::new(Arc::new(rules));
            if !text.is_empty() {
                assert_eq!(s.apply(&Line::Set(text.into()), Place::BeforeAll), [""; 0]);
            }
            s.dbcs_level()
        };
        for syntax in ["MF:VC-2.1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-4.0"] {
            for platform in [Some(Platform::Windows), Some(Platform::Unix), None] {
                let why = of_version(syntax, platform, "").unwrap_err();
                assert!(why.contains(&format!("the page of DBCS of {} gives NODBCS as the default on every platform (HRCDRHCDIR2I)", &syntax[3..])) && why.contains("HRCDRHCDIRB7"), "{syntax} {platform:?}: {why}");
                // The point UDI007 of the registry, refused at the default level, with how to accept it.
                assert!(why.contains("(UDI007 unspecified.directives.dbcs-default-2x, unknown: ") && why.contains("--unspecified UDI007=<level> accepts it with unguaranteed"), "{syntax}: {why}");
            }
            assert_eq!(of_version(syntax, Some(Platform::Windows), "NODBCS"), Ok(0), "{syntax}");
            assert_eq!(of_version(syntax, Some(Platform::Unix), "DBCS\"3\""), Ok(3), "{syntax}");
        }
        // The levels 16 to 19 alone stand for the latest of their products.
        for level in ["16", "18", "19"] {
            let why = of_version(&format!("MF:LEVEL-{level}"), Some(Platform::Windows), "").unwrap_err();
            assert!(why.contains(&format!("the page of DBCS of level {level} gives NODBCS")), "{level}: {why}");
        }
        // Before 2.1 the page has the platform of its product: rhcdir2i gives DBCS"3" for Net Express 5.1 WrapPack 1 (level
        // 12) and REUZE Developer 6.0d (level 14), both for Windows, and NODBCS for Server Express 4.0 to 5.1 WrapPack 2,
        // for UNIX, where DIALECT"MF" (rhcdirb7) contradicts it as later.
        // So there the point UDI007 is on UNIX only.
        for syntax in ["MF", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-14", "MF:LEVEL-15", "MF:VC-5.0", "MF:LEVEL-20", "MF:VC-11.0"] {
            assert_eq!(of_version(syntax, Some(Platform::Windows), ""), Ok(3), "{syntax}");
            let why = of_version(syntax, Some(Platform::Unix), "").unwrap_err();
            assert!(why.contains("on UNIX the page of DBCS gives NODBCS as the default (HRCDRHCDIR2I)") && why.contains("give DBCS or NODBCS in the program, DBCS\"3\" if it is to have PIC N"), "{syntax}: {why}");
            assert!(why.contains("(UDI007 unspecified.directives.dbcs-default-2x, unknown: ") && why.contains("--unspecified UDI007=<level> accepts it with unguaranteed"), "{syntax}: {why}");
            assert_eq!(of_version(syntax, Some(Platform::Unix), "NODBCS"), Ok(0), "{syntax}");
            assert_eq!(of_version(syntax, Some(Platform::Unix), "DBCS\"3\""), Ok(3), "{syntax}");
        }
        // Level 11: the page of DBCS and DIALECT"ANS85", the default dialect, which has NOMF too, both give NODBCS (cyadir of
        // Server Express 1.0 to 2.2 SP1, DBCS and DIALECT).
        for syntax in ["MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-11"] {
            assert_eq!(of_version(syntax, Some(Platform::Unix), ""), Ok(0), "{syntax}");
            assert_eq!(of_version(syntax, Some(Platform::Unix), "DBCS\"3\""), Ok(3), "{syntax}");
        }
        // Levels 8 to 10: no DIALECT, and the default of MF, MF"9" (System Reference Volume 2, B2433-90046) and MF"10" (cyadir
        // of Object COBOL 4.1), sets DBCS"3" against the page of DBCS, "Environment: All": UDI007 on every platform. Level 11 on
        // Windows has the defaults of Object COBOL 4.0, and NODIALECT (mcdire of Net Express 3.0 and 3.1): UDI007 too.
        let every = [Some(Platform::Windows), Some(Platform::Unix), None];
        let old = ["MF:LEVEL-8", "MF:LEVEL-9", "MF:LEVEL-10", "MF:COBOL-3.2", "MF:OC-4.1"].into_iter().flat_map(|s| every.map(|p| (s, p)));
        for (syntax, platform) in old.chain(["MF:LEVEL-11", "MF:NE-3.0", "MF:NE-3.1"].map(|s| (s, Some(Platform::Windows)))) {
            let why = of_version(syntax, platform, "").unwrap_err();
            assert!(why.contains("gives NODBCS as the default on every platform, but the default of MF, above 7, sets DBCS\"3\" (") && why.contains("give DBCS or NODBCS in the program, DBCS\"3\" if"), "{syntax} {platform:?}: {why}");
            assert!(why.contains("(UDI007 unspecified.directives.dbcs-default-2x, unknown: ") && !why.contains("DIALECT\"MF\", the default dialect, sets DBCS\"3\" (HRCDRHCDIR2P"), "{syntax} {platform:?}: {why}");
            assert_eq!(why.contains("(mcdire), and the page of DBCS of level 10"), ["MF:LEVEL-11", "MF:NE-3.0", "MF:NE-3.1"].contains(&syntax), "{syntax}: {why}");
            assert_eq!(of_version(syntax, platform, "NODBCS"), Ok(0), "{syntax} {platform:?}");
            assert_eq!(of_version(syntax, platform, "DBCS\"3\""), Ok(3), "{syntax} {platform:?}");
        }
        // Level 11 without a platform: DBCS"3" is the default on neither, so the platform alone does not help.
        for syntax in ["MF:LEVEL-11", "MF:SX-2.2", "MF:NE-3.1"] {
            let why = of_version(syntax, None, "").unwrap_err();
            assert!(why.contains("at level 11 NODBCS is the default on UNIX") && why.contains("do not tell the platform: give DBCS\"3\" in the program") && !why.contains("DBCS\"3\" on Windows"), "{syntax}: {why}");
            assert_eq!(of_version(syntax, None, "DBCS\"3\""), Ok(3), "{syntax}");
        }
        // Up to level 7 DBCS"3" would be wrong, as MF"7" sets DBCS"2" by the same pages, and nothing below it sets DBCS.
        for (syntax, platform) in ["MF:LEVEL-1", "MF:LEVEL-5", "MF:LEVEL-7"].into_iter().flat_map(|s| every.map(|p| (s, p))) {
            let why = of_version(syntax, platform, "").unwrap_err();
            assert!(why.contains("MF\"7\" set DBCS\"2\"") && why.contains("give DBCS or NODBCS in the program, DBCS\"3\" if it is to have PIC N, PIC G and DBCS literals") && !why.contains("UDI007"), "{syntax} {platform:?}: {why}");
            assert_eq!(of_version(syntax, platform, "NODBCS"), Ok(0), "{syntax} {platform:?}");
            assert_eq!(of_version(syntax, platform, "DBCS\"3\""), Ok(3), "{syntax} {platform:?}");
        }
        // unguaranteed takes DBCS"3", what DIALECT"MF" sets, with the warning of UDI007; measured stays refused, as no
        // source may be measured for Micro Focus; a level given is not the point.
        let with_policy = |syntax: &str, levels: &[&str], text: &str| {
            let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            rules.platform = Some(Platform::Unix);
            for level in levels {
                rules.unspecified.take(level).unwrap();
            }
            let mut s = Settings::new(Arc::new(rules));
            if !text.is_empty() {
                assert_eq!(s.apply(&Line::Set(text.into()), Place::BeforeAll), [""; 0]);
            }
            s.dbcs_level_noticed()
        };
        for levels in [&["UDI007=unguaranteed"][..], &["unguaranteed"], &["UDI=unguaranteed"]] {
            for syntax in ["MF:LEVEL-9", "MF:COBOL-3.2", "MF:OC-4.1", "MF:VC-2.3", "MF:LEVEL-12", "MF:LEVEL-14", "MF:VC-5.0", "MF:VC-11.0", "MF"] {
                let (level, notice) = with_policy(syntax, levels, "").unwrap();
                let notice = notice.unwrap();
                assert_eq!((level, notice.code.as_str(), notice.value.as_str()), (3, "UDI007", "3"), "{syntax} {levels:?}");
                assert!(notice.text.contains("3 is used, which no manual guarantees"), "{}", notice.text);
            }
            assert_eq!(with_policy("MF:SX-2.2", levels, ""), Ok((0, None)), "{levels:?}");
            assert!(with_policy("MF:LEVEL-7", levels, "").is_err(), "{levels:?}");
        }
        for syntax in ["MF:COBOL-3.2", "MF:VC-2.3-U2", "MF:LEVEL-12", "MF:VC-5.0"] {
            let why = with_policy(syntax, &["UDI007=measured"], "").unwrap_err();
            assert!(why.contains("measured was asked, but no source may be measured for MF"), "{syntax}: {why}");
        }
        assert_eq!(with_policy("MF:LEVEL-12", &["UDI007=unguaranteed"], "NODBCS"), Ok((0, None)));
        assert_eq!(with_policy("MF:LEVEL-12", &["UDI007=unguaranteed"], "DBCS\"3\""), Ok((3, None)));
        assert_eq!(with_policy("MF:VC-2.3", &["UDI007=unguaranteed"], "NODBCS"), Ok((0, None)));
        assert_eq!(with_policy("MF:VC-5.0", &["UDI007=unguaranteed"], "DBCS\"2\""), Ok((2, None)));
    }

    #[test]
    fn micro_focus_dialects() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        // RTNCODE-SIZE"4", in the list of DIALECT"MF" (HRCDRHCDIRB7), tells the size of RETURN-CODE.
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        let told = Settings { return_code_untold: false, ..plain.clone() };
        let ans85 = set("DIALECT\"ANS85\"");
        assert!(ans85.zero_length_false && ans85.comma_in_subscripts && ans85.no_mf && ans85.folds_call_names && !ans85.fast_init);
        assert_eq!(ans85.call_names_cut, Some(8));
        assert_eq!(ans85.rules.run.missing_for_update, Some(MissingForUpdate::Error));
        // DIALECT"MF" sets the defaults again (HRCDRHCDIR2P), but its page has neither
        // NOTRUNCCALLNAME nor NODPCINSUBSCRIPT.
        let back = set("DIALECT\"ANS85\" DIALECT\"MF\"");
        assert_eq!((back.call_names_cut, back.comma_in_subscripts), (Some(8), true));
        assert!(Settings { call_names_cut: None, comma_in_subscripts: false, ..back }.does_same(&told));
        assert!(set("DIALECT\"mf\"").does_same(&told));
        // Its name since Visual COBOL 11.0.
        assert!(set("DIALECT\"ROCKET\"").does_same(&told));
        assert!(set("DIALECT\"ANS85\" DIALECT\"ROCKET\"").does_same(&set("DIALECT\"ANS85\" DIALECT\"MF\"")));
        // What is set after it counts.
        assert_eq!(set("DIALECT\"ANS85\" TRUNCCALLNAME\"10\"").call_names_cut, Some(10));
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        let iso = refused("DIALECT\"ISO2002\"");
        assert_eq!(iso, [format!("not supported: the option DIALECT\"ISO2002\", as it sets NOANS85: not supported: the option NOANS85, {ANS74}")]);
        assert_eq!(refused("ANS85\"SYNTAX\""), [format!("not supported: the option ANS85\"SYNTAX\", {ANS74}")]);
        // RM and RM"ANSI" set their directives and take a sign of their own (HRCDRHCDIR5R), which NORM
        // gives back; DISPLAY"CRT" stays, as NORM does not set it.
        let rm = set("RM");
        assert_eq!((rm.rm, rm.sequential_lines, rm.displays_on_crt, rm.rules.storage.index), (Some(false), true, true, Some(2)));
        assert_eq!(rm.rules.storage.default_sign, Some(DefaultSign { leading: false, separate: true }));
        let ansi = set("RM\"ANSI\"");
        assert_eq!((ansi.rm, ansi.sequential_lines, ansi.displays_on_crt, ansi.rules.storage.index), (Some(true), false, false, Some(2)));
        assert_eq!(ansi.rules.storage.default_sign, Some(DefaultSign { leading: false, separate: false }));
        assert_eq!(set("SIGN\"LEADING\" RM NORM").rules.storage.default_sign, Some(DefaultSign { leading: true, separate: false }));
        assert!(Settings { displays_on_crt: false, ..set("RM NORM") }.does_same(&plain));
        assert!(set("RM\"ANSI\" NORM").does_same(&plain));
        assert_eq!(refused("RM\"BEEP\"").len(), 1);
        // COPYEXT counts in the parser, up to 25 extensions of up to 10 characters (HRCDRHCDIR27).
        assert!(set("COPYEXT\"cbl,CPY,\"").does_same(&plain) && set("COPYEXT(CPY)").does_same(&plain));
        assert_eq!(refused("COPYEXT\"ABCDEFGHIJK\"").len(), 1);
        assert_eq!(refused(&format!("COPYEXT\"{}\"", ["A"; 26].join(","))).len(), 1);
        assert_eq!(refused(&format!("COPYEXT\"{}\"", ["A"; 25].join(","))).len(), 0);
        assert_eq!(refused("ISO2002\"1\"").len(), 1);
        // NORM sets TRUNC"ANSI" and OPTIONAL-FILE again (HRCDRHCDIR5R), but not in the list of
        // DIALECT"ANS85", which has NOOPTIONAL-FILE before it.
        let norm = set("NOTRUNC NOOPTIONAL-FILE NORM");
        assert_eq!(norm.rules.run.cuts_binaries, plain.rules.run.cuts_binaries);
        assert_eq!(norm.rules.run.missing_for_update, Some(MissingForUpdate::Created));
        assert!(set("NORM").does_same(&plain));
        // SAA sets DBCS"2" and DBSPACE "immediately" (HRCDRHCDIR2I, HRCDRHCDIR2J), and NOSAA does not set
        // them back.
        assert_eq!((set("SAA").dbcs, set("SAA\"1\" NOSAA").dbcs), (Some(2), Some(2)));
        assert!(Settings { dbcs: None, ..set("SAA") }.does_same(&plain));
        assert!(Settings { dbcs: None, ..set("SAA\"1\" NOSAA") }.does_same(&plain));
        // Taken since every directive of its list is; cobaltite-ir refuses to run a program with it.
        assert_eq!(refused("DIALECT\"RM\""), [""; 0]);
        // The dialects which set CHARSET"EBCDIC" are refused by the first directive of theirs which is.
        assert_eq!(refused("DIALECT\"OSVS\""), [format!("not supported: the option DIALECT\"OSVS\", as it sets NOANS85: not supported: the option NOANS85, {ANS74}")]);
        let mvs = refused("DIALECT\"MVS\"");
        assert!(mvs.len() == 1 && mvs[0].starts_with("not supported: the option DIALECT\"MVS\", as it sets FLAGAS\"S\": "), "{mvs:?}");
        assert!(mvs[0].ends_with(&point("UDI003", "as what MVS lacks is not known")), "{mvs:?}");
        // From the lists of Server Express 2.0: both set COMS85 and ODOOSVS, which are refused.
        assert_eq!(refused("DIALECT\"SAA1\""), [format!("not supported: the option DIALECT\"SAA1\", as it sets NOANS85: not supported: the option NOANS85, {ANS74}")]);
        let saa2 = refused("DIALECT\"SAA2\"");
        assert!(saa2.len() == 1 && saa2[0].starts_with("not supported: the option DIALECT\"SAA2\", as it sets "), "{saa2:?}");
        // A dialect which is refused changes nothing.
        let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
        s.apply(&Line::Set("DIALECT\"BS2000-OFFLOAD\"".into()), Place::BeforeAll);
        assert_eq!(s, plain);
        let late = refusals(Dialect::MicroFocus, Line::Set("DIALECT\"ANS85\"".into()), Place::BetweenPrograms);
        assert_eq!(late, ["not supported: the option DIALECT\"ANS85\", which is not before the first line of COBOL code (HRCDRHCDIR2P)"]);
        // "$SET: Initial" (HRCDRHCDIR2P): only before the first line of COBOL code, so also where
        // it changes no setting, as it sets the format; DIALECT"MF" sets SOURCEFORMAT"FIXED".
        for place in [Place::BetweenPrograms, Place::InProgram] {
            let late = refusals(Dialect::MicroFocus, Line::Set("DIALECT\"MF\"".into()), place);
            assert_eq!(late, ["not supported: the option DIALECT\"MF\", which is not before the first line of COBOL code (HRCDRHCDIR2P)"], "{place:?}");
        }
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set("DIALECT\"MF\"".into()), Place::BeforeAll), [""; 0]);
        // Each list is directives, and each dialect is known once.
        let sets = directive_sets::micro_focus();
        for dialect in sets.dialects() {
            assert!(settings(dialect.sets).is_ok_and(|all| !all.is_empty()), "{}", dialect.name);
        }
        for dialect in ["BS2000", "BS2000-OFFLOAD", "ISO2000", "VSC24", "VSC23", "VSC22", "VSC21", "OSVS", "DOSVS", "COBOL370"] {
            assert!(settings(sets.list_for_grammars(dialect, "SX-2.2").unwrap()).is_ok_and(|all| all.len() >= 40), "{dialect}");
        }
        for directive in ["ACU", "NORM", "RM", "RM\"ANSI\"", "MS"] {
            assert!(settings(sets.of_directive(directive)).is_ok_and(|all| all.len() >= 2), "{directive}");
        }
    }

    /// Which list each dialect has by the version, for the grammars: the books are those of the settings from level 16 on
    /// (HRCDRHCDIRB0 to BC) and for MF and ANS85 before it (rhcdirb7, rhcdirb0, cyadir); the others have cyadir of Server
    /// Express 2.2 SP1 at level 11 and the pages of Enterprise Developer 2.1 (rhcdirb0 to bc of REUZE Developer 6.0d) from 12 on.
    #[test]
    fn micro_focus_dialects_for_the_grammars_hrcdrhcdir2p() {
        let has = |dialect: &str, version: Option<&str>, item: &str| {
            micro_focus_dialect_at(dialect, version).unwrap_or_else(|| panic!("{dialect} {version:?}")).split_whitespace().any(|i| i == item)
        };
        // COMS85 up to 4.0.
        for (version, coms85) in [(Some("LEVEL-11"), true), (Some("LEVEL-12"), true), (Some("LEVEL-14"), true), (Some("LEVEL-16"), true), (Some("LEVEL-19"), true), (Some("LEVEL-20"), false), (Some("LEVEL-24"), false), (None, false)] {
            for dialect in ["ANS85", "COBOL370", "VSC23"] {
                assert_eq!(has(dialect, version, "COMS85"), coms85, "{dialect} {version:?}");
            }
        }
        for dialect in ["ENTCOBOL", "MVS", "OS390"] {
            assert!(has(dialect, Some("LEVEL-12"), "COMS85") && !has(dialect, Some("LEVEL-20"), "COMS85"), "{dialect}");
        }
        // NOFLAGSTD and NOPROGID-COMMENT, but for the dialects of a mainframe of IBM in cyadir.
        for dialect in ["OSVS", "DOSVS", "VSC21", "VSC24", "COBOL370"] {
            for item in ["NOFLAGSTD", "NOPROGIDCOMMENT"] {
                assert!(!has(dialect, Some("SX-2.0"), item) && !has(dialect, Some("LEVEL-11"), item), "{dialect} {item}");
                assert!(has(dialect, Some("LEVEL-12"), item) && has(dialect, Some("LEVEL-16"), item) && has(dialect, None, item), "{dialect} {item}");
            }
        }
        for dialect in ["BS2000", "BS2000-OFFLOAD", "bs2000offload"] {
            assert!(has(dialect, Some("LEVEL-11"), "ISO2000") && has(dialect, Some("LEVEL-12"), "ISO2002"), "{dialect}");
        }
        // The names: COB370 on the page of 2.1 to 2.3 Update 2 (HRCDRHCDIRB3), ISO2000 of cyadir, ROCKET.
        assert_eq!(micro_focus_dialect_at("cob371", Some("LEVEL-18")), micro_focus_dialect_at("COBOL371", Some("LEVEL-18")));
        assert!(micro_focus_dialect_at("COB371", Some("LEVEL-19")).is_none() && micro_focus_dialect_at("COB371", Some("LEVEL-11")).is_none());
        assert!(has("ISO2000", Some("LEVEL-11"), "ISO2000") && micro_focus_dialect_at("ISO2000", Some("LEVEL-12")).is_none() && micro_focus_dialect_at("ISO2000", None).is_none());
        for version in [Some("LEVEL-11"), Some("LEVEL-12"), Some("LEVEL-20"), None] {
            assert_eq!(micro_focus_dialect_at("Rocket", version), micro_focus_dialect_at("MF", version), "{version:?}");
            assert!(micro_focus_dialect_at("OTHER", version).is_none());
        }
        assert_eq!(micro_focus_dialect_at("MF", None), micro_focus_dialect("MF"));
        assert_eq!(micro_focus_dialect_at("ANS85", Some("NE-3.0")), micro_focus_dialect_at("ANS85", Some("LEVEL-11")));
        assert_ne!(micro_focus_dialect_at("ANS85", Some("SX-2.0")), micro_focus_dialect_at("ANS85", Some("LEVEL-11")));
    }

    /// The directives in the source which change what a program does and stay refused, each with why; what was
    /// searched for each is in docs/dialects/compatibility/options.md ("Options in the source").
    #[test]
    fn micro_focus_directives_which_stay_refused() {
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        let not = |text: &str, why: &str| vec![format!("not supported: the option {text}, {why}")];
        // FDCLEAR (HRCDRHCDIR35 of Visual COBOL 11.0; cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1
        // have no numbers).
        assert_eq!(refused("FDCLEAR\"2\""), not("FDCLEAR\"2\"", &point("UDI017", "as the manual does not tell whether the first OPEN is that of the file or of the run (HRCDRHCDIR35)")));
        assert_eq!(refused("FDCLEAR\"3\""), not("FDCLEAR\"3\"", &point("UDI018", "as the manual does not tell which files are print files (HRCDRHCDIR35; no page of Server Express 4.0 SP2, Net Express 5.0, Enterprise Developer 2.1 or Visual COBOL 11.0 defines them)")));
        // RM"BEEP" (HRCDRHCDIR5R of Visual COBOL 8.0 and 11.0): it stops the beep of ACCEPT under RM"ANSI".
        assert_eq!(refused("RM\"BEEP\""), not("RM\"BEEP\"", &point("UDI019", "as its page does not tell whether it sets RM\"ANSI\" as well")));
        // NOANS85 and ANS85"SYNTAX" (HRCDRHCDIR18; fhmisc of Server Express 2.0 and Object COBOL 4.1.20).
        assert_eq!(refused("NOANS85"), not("NOANS85", ANS74));
        assert_eq!(refused("ANS85\"SYNTAX\""), not("ANS85\"SYNTAX\"", ANS74));
        // ISO2002 (HRCDRHCDIR3V of Visual COBOL 8.0 and 11.0), with or without a level.
        assert_eq!(refused("ISO2002"), not("ISO2002", ISO2002));
        assert_eq!(refused("ISO2002\"1\""), not("ISO2002\"1\"", ISO2002));
        // ODOOSVS (HRCDRHCDIR8Z; cyadir of Object COBOL 4.1 and Server Express 2.0; lhpdf40f of Server Express 5.1).
        assert_eq!(refused("ODOOSVS"), not("ODOOSVS", &point("UDI014", ODOOSVS)));
    }

    /// The directives of the alphabetical list of Visual COBOL 11.0 (HRCDRHCDIR0W) which no other test here has: each
    /// is taken, as it changes nothing here or is done, or refused with why, by its page.
    #[test]
    fn micro_focus_rest_of_the_list() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        let plain = set("");
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        // Done here: OLDNEXTSENTENCE (HRCDRHCDIR4Q), ALPHASTART (HRCDRHCDIR15), OLDBLANKLINE (HRCDRHCDIR4O); what they
        // do is in the tests of cobaltite-interp.
        assert!(set("OLDNEXTSENTENCE").next_sentence_continues && !set("OLDNEXTSENTENCE NOOLDNEXTSENTENCE").next_sentence_continues);
        // PROGID-COMMENT (HRCDRHCDIR94): the text behind the program name is a comment of its own.
        assert!(!plain.program_id_comment && set("PROGID-COMMENT").program_id_comment && !set("PROGID-COMMENT NOPROGID-COMMENT").program_id_comment);
        // PROGID-INT-NAME (HRCDRHCDIR9H): the executable file has the name in PROGRAM-ID, not that of the source.
        assert!(!plain.executable_has_program_id && set("PROGID-INT-NAME").executable_has_program_id && !set("NOPROGID-INT-NAME").executable_has_program_id);
        // GNT, INT and OBJ (HRCDRHCDIR3R): the name of the executable file, each with its own directive.
        assert_eq!(set("INT\"OTHER\"").executable_files, [("INT".to_string(), "OTHER".to_string())]);
        assert_eq!(set("GNT\"lib/OTHER.gnt\"").executable_files, [("GNT".to_string(), "lib/OTHER.gnt".to_string())]);
        assert_eq!(set("OBJ\"lib/\"").executable_files, [("OBJ".to_string(), "lib/".to_string())]);
        assert!(set("NOINT").executable_files.is_empty() && set("INT\"OTHER\" NOINT").executable_files.is_empty());
        assert_eq!((set("ALPHASTART\"0\"").alphabet_start, set("ALPHASTART\"0\" ALPHASTART\"1\"").alphabet_start), (0, 1));
        assert!(set("OLDBLANKLINE").old_blank_line && !set("OLDBLANKLINE NOOLDBLANKLINE").old_blank_line);
        // HRCDRHCDIR15: "integer: the number to be used", any integer; above 255 a limit of Cobaltite; not a number refused.
        assert_eq!(plain.alphabet_start, 1);
        assert_eq!((set("ALPHASTART\"2\"").alphabet_start, set("ALPHASTART\"255\"").alphabet_start), (2, 255));
        assert_eq!(refused("ALPHASTART\"256\""), [format!("not supported: the option ALPHASTART\"256\", {ALPHASTART_ABOVE_255}")]);
        for text in ["ALPHASTART\"A\"", "ALPHASTART\"-1\"", "ALPHASTART\"\"", "ALPHASTART"] {
            assert_eq!(refused(text), [format!("not supported: the option {text}, as its value is a number (HRCDRHCDIR15)")]);
        }
        // "$SET: 最初の行" (HRCDRHCDIR15): not in a program.
        let in_program = refusals(Dialect::MicroFocus, Line::Set("ALPHASTART\"2\"".into()), Place::InProgram);
        assert!(in_program[0].starts_with("not supported: the option ALPHASTART\"2\", which is not before"), "{in_program:?}");
        // Taken without effect: the defaults, what is for the object code or the compiler, and what only counts for
        // what is refused in any case, or for .NET and JVM code, as the NO forms.
        for none in [
            "CALLSORT\"EXTSM\"", "CURRENT-DATE\"MMDDYY\"", "DE-EDIT\"2\"", "SYMBSTART\"1\"", "DATACOMPRESS\"0\"", "NODATACOMPRESS",
            "KEYCOMPRESS\"0\"", "NOKEYCOMPRESS", "LINKALIAS\"ALL\"", "LITVAL-SIZE\"4\"", "LOCKTYPE\"0\"",
            "NONUMPROC", "FASTLINK", "FIXOPT", "JAVA-CALLABLE", "INTLEVEL\"2\"", "NOINTLEVEL",
            "LOCALCOUNT\"5\"", "TRUNCINC\"12\"", "NOTRUNCINC", "NOPRINT-EXT", "DISPSIGN\"SEP\"", "NLS-CURRENCY-LENGTH\"3\"",
            "DATA\"24\"", "SHARE-OUTDD", "OLDSTRMIX", "NOILGEN", "NOILVERIFY", "NOJVMGEN", "NOMANAGED-FNC-PARAM-BY",
        ] {
            assert!(refused(none).is_empty() && set(none).does_same(&plain), "{none}: {:?}", refused(none));
        }
        let managed = "as it is for programs compiled to .NET or JVM code, which this is not";
        let nchar = "as NCHAR\"1\" is for compatibility with earlier Nihongo products, whose rules no page here describes beyond the expansion of spaces (HRCDRHCDIR4J)";
        for (wrong, why) in [
            ("ILGEN", managed),
            ("ILEXPONENTIATION\"FLOAT\"", managed),
            ("ILUSING\"java.util\"", managed),
            ("JVMGEN\"SUB\"", managed),
            ("MANAGED-FNC-PARAM-BY\"REFERENCE\"", managed),
            ("WB", "as its page does not let it be set in the source"),
            ("LNKALIGN", "as its page does not let it be set in the source"),
            // USE, DIRECTIVES and DIR read a file of directives (HRCDRHCDIR74, HRCDRHCDIR2R), and no folder is known here.
            ("USE\"my.dir\"", "as no folder is known here in which to look for its file of directives (HRCDRHCDIR74, 2R)"),
            ("DIRECTIVES\"my.dir\"", "as no folder is known here in which to look for its file of directives (HRCDRHCDIR74, 2R)"),
            ("DIR\"my.dir\"", "as no folder is known here in which to look for its file of directives (HRCDRHCDIR74, 2R)"),
            ("CALLSORT\"MYSORT\"", "as SORT and MERGE are done here, not by a program of the user (HRCDRHCDIR1P)"),
            ("DATACOMPRESS\"1\"", "as files are not compressed here (HRCDRHCDIR2E, 40)"),
            ("KEYCOMPRESS\"7\"", "as files are not compressed here (HRCDRHCDIR2E, 40)"),
            ("IDXFORMAT", "as its value is an integer from 0 to 255 (HRCDRHCDIR3N)"),
            ("IDXFORMAT\"256\"", "as its value is an integer from 0 to 255 (HRCDRHCDIR3N)"),
            ("IDXFORMAT\"+3\"", "as its value is an integer from 0 to 255 (HRCDRHCDIR3N)"),
            ("IDXFORMAT\"2\"", IDXFORMAT_2),
            ("IXNUMKEY", "as the keys of indexed files are in the order of their characters here (HRCDRHCDIR3W, 3X)"),
            ("IXNLSKEY", "as the keys of indexed files are in the order of their characters here (HRCDRHCDIR3W, 3X)"),
            ("LOCKTYPE\"2\"", "as locks are only those of the run here, not of other programs or in a file (HRCDRHCDIR4A)"),
            ("FCDREG", "as the FCD and the key definition block of a file are not kept here (HRCDRHCDIR34)"),
            ("ACTUAL-PARAMS\"P1\"", "as parameterized classes are not supported here (HRCDRHCDIR11)"),
            ("NCHAR\"1\"", nchar),
            ("JAPANESE\"1\"", nchar),
            ("NCHAR\"3\"", "as its value is 1 or 2 (HRCDRHCDIR4J)"),
            ("SYMBSTART\"256\"", SYMBSTART_ABOVE_255),
            ("SYMBSTART\"A\"", "as its value is a number (HRCDRHCDIR6W)"),
            ("SYMBSTART\"\"", "as its value is a number (HRCDRHCDIR6W)"),
            ("SYMBSTART", "as its value is a number (HRCDRHCDIR6W)"),
            ("PERFORM-TYPE\"MVS\"", "as no page tells what it does (HRCDRHCDIRB8, HRCDRHCDIR53)"),
            ("DBCS", "as its page does not tell which level DBCS without a number is (HRCDRHCDIR2I)"),
            ("CALL-RECOVERY\"2\"", "as recovering after an ABEND under a handler of CICS is not done here (HRCDRHCDIR1M)"),
            ("DATA-CONTEXT", "as a program called again at a deeper link level of CICS does not get data of its own here (HRCDRHCDIR2D)"),
            ("CMPR2", "as its page does not tell what VS COBOL II release 2 does otherwise (HRCDRHCDIR8K)"),
            ("CURRENT-DATE", "as its value is DDMMYY or MMDDYY (HRCDRHCDIR2C)"),
            ("CURRENT-DATE\"YYMMDD\"", "as its value is DDMMYY or MMDDYY (HRCDRHCDIR2C)"),
            ("DE-EDIT", "as its value is \"1\" or \"2\" (HRCDRHCDIR2K)"),
            ("DE-EDIT\"3\"", "as its value is \"1\" or \"2\" (HRCDRHCDIR2K)"),
            ("DEFAULTCALLS\"8\"", CALL_CONVENTION_NOT_DONE),
            ("FASTCALL", "as its page does not tell what EXIT PROGRAM does in the program which runs first (HRCDRHCDIR30)"),
            ("INITCALL\"MOD1\"", "as its page does not tell whether the module is called at each entry or at the first (HRCDRHCDIR3Q)"),
            ("INITIAL\"2\"", "as with INITIAL\"2\" the items without VALUE are undefined (GUID-757FB533)"),
            ("LINKALIAS\"NONE\"", "as its page does not tell what happens when what it lets the compiler assume is wrong (HRCDRHCDIR0Z)"),
            ("LITVAL-SIZE\"5\"", "as its value is a number of bytes up to 4 (HRCDRHCDIR47)"),
            ("NLS", "as programs do not take the locale here (HRCDRHCDIR4L)"),
            ("NUMPROC\"ACOS\"", "as its page only tells that it is partly as AS/400 or ACOS COBOL (GUID-BF6AE898)"),
            ("NUMPROC\"AS400\"", "as its page only tells that it is partly as AS/400 or ACOS COBOL (GUID-BF6AE898)"),
            ("OLDREADINTO", "as the record area after a READ which fails is not told (HRCDRHCDIR4R)"),
            ("PROTECT-LINKAGE", "as the positions of a parameter which the caller does not pass are undefined (HRCDRHCDIR5A)"),
            ("SIGN-FIXUP", "as its page only tells that it is partly as NUMPROC(NOPFD) of the mainframe (HRCDRHCDIR98)"),
        ] {
            // The points of the registry of behaviour no manual settles (ledger T0361), with what it adds.
            let codes = [("CMPR2", "UDI032"), ("FASTCALL", "UDI034"), ("INITCALL\"MOD1\"", "UDI035"), ("INITIAL\"2\"", "UDI036"), ("LINKALIAS\"NONE\"", "UDI037"), ("OLDREADINTO", "UDI039"), ("PROTECT-LINKAGE", "UDI040")];
            // And those of ledger T0496.
            let codes = [&codes[..], &[("PERFORM-TYPE\"MVS\"", "UDI061"), ("DBCS", "UDI062"), ("NUMPROC\"ACOS\"", "UDI067"), ("NUMPROC\"AS400\"", "UDI067"), ("SIGN-FIXUP", "UDI068")]].concat();
            let why = codes.iter().find(|(w, _)| *w == wrong).map_or(why.to_string(), |(_, code)| point(code, why));
            assert_eq!(refused(wrong), [format!("not supported: the option {wrong}, {why}")], "{wrong}");
        }
    }

    /// DE-EDIT is "1" or "2", the default, anywhere in the source (HRCDRHCDIR2K); the last one counts for what is after it.
    #[test]
    fn de_edit_hrcdrhcdir2k() {
        let ignores = |lines: &[&str]| {
            let mut settings = Settings::new(Arc::new((*Rules::of(Dialect::MicroFocus)).clone()));
            for line in lines {
                assert_eq!(settings.apply(&Line::Set(line.to_string()), Place::InProgram), Vec::<String>::new(), "{line}");
            }
            settings.de_edit_ignores_picture
        };
        assert_eq!([&[][..], &["DE-EDIT\"1\""], &["DE-EDIT\"2\""], &["DE-EDIT\"1\"", "DE-EDIT\"2\""]].map(ignores), [false, true, false, false]);
    }

    /// The values of FP-ROUNDING by release: HRCDRHCDIR8R of Enterprise Developer 2.1, 2.2 and 2.2 Update 1 has COB370 and not
    /// ISO2002, that of 2.2 Update 2 to 4.0 has both, and from 5.0 on COB370 is COBOL370. Up to level 11 cyadir has VSC2 and
    /// OSVS on the page of the directive (Object COBOL 4.1, Server Express 1.0 to 2.2 SP1), and from level 11 on COB370 in the list
    /// of the dialect COBOL370 (cyadir of Server Express 2.0, 2.0.11 SP1 and 4.0 SP2, mcdire of Net Express 3.0).
    #[test]
    fn fp_rounding_by_release_hrcdrhcdir8r() {
        let old = ["VSC2", "OSVS"];
        let level_11 = ["VSC2", "OSVS", "COB370"];
        let level_12 = ["VSC2", "OSVS", "ENTCOBOL", "MVS", "OS390", "COB370"];
        let with_iso = ["VSC2", "OSVS", "ENTCOBOL", "MVS", "OS390", "COB370", "ISO2002"];
        let now = ["VSC2", "OSVS", "ENTCOBOL", "MVS", "OS390", "COBOL370", "ISO2002"];
        for (release, has) in [
            ("OC-4.1", &old[..]),
            ("LEVEL-10", &old),
            ("LEVEL-11", &level_11),
            ("SX-2.0", &level_11),
            ("SX-2.2", &level_11),
            ("NE-3.0", &level_11),
            ("SX-4.0-SP2", &level_12),
            ("LEVEL-12", &level_12),
            ("VC-2.1", &level_12),
            ("VC-2.2", &level_12),
            ("VC-2.2-U1", &level_12),
            ("VC-2.2-U2", &with_iso),
            ("VC-4.0", &with_iso),
            ("VC-5.0", &now),
            ("VC-11.0", &now),
        ] {
            for value in ["VSC2", "OSVS", "ENTCOBOL", "MVS", "OS390", "COB370", "COBOL370", "ISO2002"] {
                let line = format!("FP-ROUNDING\"{value}\"");
                let mut settings = Settings::new(Arc::new((*Rules::of(Dialect::MicroFocus).with_syntax(&format!("MF:{release}"))).clone()));
                let out = settings.apply(&Line::Set(line.clone()), Place::BeforeAll);
                if has.contains(&value) {
                    assert_eq!(out, Vec::<String>::new(), "{release} {line}");
                    // By the page all but ISO2002 round after a floating-point sender, and all but it and OSVS with such a receiver.
                    assert_eq!((settings.rounds_after_floating, settings.rounds_with_floating_receiver), (value != "ISO2002", !["ISO2002", "OSVS"].contains(&value)), "{release} {line}");
                } else {
                    assert!(matches!(out.as_slice(), [one] if one.starts_with(&format!("not supported: the option {line}, which "))), "{release} {line}: {out:?}");
                }
            }
        }
    }

    /// Values by product: SSRANGE"3" came with 3.0 (Cumulative Changes of 12.0, HRCDRHCDIR6Q); whether SSRANGE"2" is there before
    /// 3.0 is the point UDI073, and COMP-6"3" before 2.2 Update 2 (the list of ACU, GUID-338E190E; HRCDRHCDIR21) the point UDI074. DEFAULTBYTE"255" cannot be
    /// used (HRCDRHCDIR2L from 5.0 on), and PROTECT-LINKAGE is not supported on UNIX (HRCDRHCDIR5A from 5.0 on).
    #[test]
    fn values_by_product_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hrcdrhcdir2l_hrcdrhcdir5a() {
        let applied = |syntax: &str, platform: Option<Platform>, line: &str| {
            let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
            rules.platform = platform;
            let mut settings = Settings::new(Arc::new(rules));
            let out = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (settings, out)
        };
        let refused = |syntax: &str, line: &str, why: &str| {
            assert_eq!(applied(syntax, None, line).1, [format!("not supported: the option {line}, {why}")], "{syntax} {line}");
        };
        let taken = |syntax: &str, line: &str| {
            let (settings, out) = applied(syntax, None, line);
            assert_eq!(out, Vec::<String>::new(), "{syntax} {line}");
            settings
        };
        // A point: refused with its code at the levels refuse and measured, taken with a warning at unguaranteed.
        let untold = |syntax: &str, line: &str, why: &str, code: &str| {
            use crate::unspecified::{take_reached, Level, Policy};
            for level in Level::ALL {
                take_reached();
                let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
                rules.unspecified = Policy::all(level);
                let out = Settings::new(Arc::new(rules)).apply(&Line::Set(line.into()), Place::BeforeAll);
                let reached: Vec<String> = take_reached().into_iter().map(|(n, _)| n.code).collect();
                if level == Level::Unguaranteed {
                    assert_eq!((out, reached), (Vec::new(), vec![code.to_string()]), "{syntax} {line}");
                } else {
                    let start = format!("not supported: the option {line}, {why} ({code} unspecified.directives.");
                    assert!(matches!(out.as_slice(), [one] if one.starts_with(&start)) && reached.is_empty(), "{syntax} {line} {level:?}: {out:?}");
                }
            }
        };
        for syntax in ["MF:SX-2.0", "MF:LEVEL-12", "MF:LEVEL-15", "MF:VC-2.1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
            refused(syntax, "SSRANGE\"3\"", why("ssrange-3-came-with-3.0"));
            untold(syntax, "SSRANGE\"2\"", why("ssrange-2-untold"), "UDI073");
            // Without a number it is "1" there, which does not check the end of a part.
            for line in ["SSRANGE", "SSRANGE\"1\"", "NOSSRANGE"] {
                let settings = taken(syntax, line);
                assert!(!settings.allows_empty_parts && !settings.checks_part_ends, "{syntax} {line}");
            }
        }
        for syntax in ["MF:VC-3.0", "MF:LEVEL-19", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-11.0", "MF"] {
            assert!(taken(syntax, "SSRANGE\"3\"").allows_empty_parts && !taken(syntax, "SSRANGE\"2\"").allows_empty_parts, "{syntax}");
            for (line, checks) in [("SSRANGE", true), ("SSRANGE\"2\"", true), ("SSRANGE\"3\"", true), ("SSRANGE\"1\"", false), ("NOSSRANGE", false)] {
                let settings = taken(syntax, line);
                assert_eq!((settings.checks_part_ends, settings.lets_parts_leave_linkage()), (checks, !checks), "{syntax} {line}");
            }
        }
        for syntax in ["MF:OC-4.1", "MF:LEVEL-12", "MF:VC-2.1", "MF:VC-2.2-U1", "MF:LEVEL-17"] {
            untold(syntax, "COMP-6\"3\"", why("comp-6-3-untold"), "UDI074");
            taken(syntax, "COMP-6\"1\" COMP-6\"2\"");
        }
        for syntax in ["MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-18", "MF:VC-4.0", "MF:VC-5.0", "MF"] {
            taken(syntax, "COMP-6\"3\"");
        }
        for syntax in ["MF:LEVEL-12", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-4.0"] {
            refused(syntax, "DEFAULTBYTE\"255\"", "as 255 cannot be used (HRCDRHCDIR2L of 5.0 to 11.0; the page of 2.1 to 4.0 and those before it give no range of values)");
        }
        for syntax in ["MF:VC-5.0", "MF:VC-11.0", "MF"] {
            refused(syntax, "DEFAULTBYTE\"255\"", "as its value has to be a number from 0 to 254, and 255 cannot be used (HRCDRHCDIR2L)");
        }
        for syntax in ["MF:VC-2.1", "MF"] {
            refused(syntax, "DEFAULTBYTE\"256\"", "as its value has to be a number from 0 to 254, and 255 cannot be used (HRCDRHCDIR2L)");
            assert_eq!(taken(syntax, "DEFAULTBYTE\"254\"").rules.run.first_value, Some(crate::FirstValue::Byte(254)), "{syntax}");
        }
        let on_unix = ["not supported: the option PROTECT-LINKAGE, as it is not supported on UNIX (the note of HRCDRHCDIR5A from 5.0 on)"];
        for syntax in ["MF:VC-5.0", "MF:VC-11.0", "MF"] {
            assert_eq!(applied(syntax, Some(Platform::Unix), "PROTECT-LINKAGE").1, on_unix, "{syntax}");
        }
        for (syntax, platform) in [("MF:VC-2.3-U2", Some(Platform::Unix)), ("MF:VC-4.0", Some(Platform::Unix)), ("MF:VC-5.0", Some(Platform::Windows)), ("MF", Some(Platform::Windows)), ("MF", None)] {
            let out = applied(syntax, platform, "PROTECT-LINKAGE").1;
            assert!(matches!(out.as_slice(), [one] if one.contains("as the positions of a parameter which the caller does not pass are undefined (HRCDRHCDIR5A) (UDI040 ")), "{syntax} {platform:?}: {out:?}");
        }
        assert_eq!(applied("MF", Some(Platform::Unix), "NOPROTECT-LINKAGE").1, [""; 0]);
    }

    /// "FILETYPE"integer" sets IDXFORMAT"integer" immediately" and "DIALECT"RM" sets FILETYPE"21" immediately" (HRCDRHCDIR37 of Visual
    /// COBOL 11.0, nip1742952235334 of 12.0): a later IDXFORMAT changes only the format of indexed files. "$SET: 任意". The
    /// page has 21 from Enterprise Developer 2.2 Update 2 on; before, 12 to 255 are reserved (HRCDRHCDIR37 of 2.1 to 2.2
    /// Update 1; 15 to 255 in cyadir of Server Express 2.0).
    #[test]
    fn filetype_sets_idxformat_hrcdrhcdir37_nip1742952235334() {
        let formats = |text: &str| {
            let s = set(Dialect::MicroFocus, text);
            (s.file_type, s.index_format)
        };
        for (text, expected) in [
            ("", (0, None)),
            ("FILETYPE\"0\"", (0, Some(0))),
            ("FILETYPE\"21\"", (21, Some(21))),
            ("FILETYPE\"21\" IDXFORMAT\"0\"", (21, Some(0))),
            ("IDXFORMAT\"0\" FILETYPE\"21\"", (21, Some(21))),
            ("FILETYPE\"21\" FILETYPE\"0\"", (0, Some(0))),
            ("IDXFORMAT\"21\"", (0, Some(21))),
            ("DIALECT\"RM\"", (21, Some(21))),
            ("DIALECT\"RM\" FILETYPE\"0\"", (0, Some(0))),
        ] {
            assert_eq!(formats(text), expected, "{text}");
        }
        for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms] {
            assert_eq!(refusals(Dialect::MicroFocus, Line::Set("FILETYPE\"21\"".into()), place), [""; 0], "{place:?}");
        }
        // "$SET: 任意": for the SELECT clauses after it, as IDXFORMAT (`is_for_clauses_after`).
        let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
        assert_eq!(s.apply(&Line::Set("FILETYPE\"21\"".into()), Place::InProgram), [""; 0]);
        assert_eq!((s.file_type, s.index_format), (21, Some(21)));
        let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
        assert_eq!(s.apply(&Line::Set("IDXFORMAT\"21\"".into()), Place::BeforeAll), [""; 0]);
        assert_eq!(s.apply(&Line::Set("FILETYPE\"0\"".into()), Place::InProgram), [""; 0]);
        assert_eq!((s.file_type, s.index_format), (0, Some(0)));
        let at = |syntax: &str| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax)).apply(&Line::Set("FILETYPE\"21\"".into()), Place::BeforeAll);
        for syntax in ["MF:SX-2.0", "MF:SX-4.0-SP2", "MF:LEVEL-15", "MF:VC-2.1", "MF:VC-2.2-U1", "MF:LEVEL-17"] {
            assert_eq!(at(syntax), [format!("not supported: the option FILETYPE\"21\", {}", why("filetype-21-came-with-2.2-u2"))], "{syntax}");
        }
        for syntax in ["MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-18", "MF:VC-2.3-U2", "MF:VC-12.0"] {
            assert_eq!(at(syntax), [""; 0], "{syntax}");
        }
    }

    /// DIRECTIVES-IN-COMMENTS and its default NODIRECTIVES-IN-COMMENTS (HRCDRHCDIR2S of Visual COBOL 8.0 and 11.0) change
    /// no setting: the source is read so (`Dialect::directives_in_comments_after` in cobaltite-grammars, tested in
    /// cobaltite-parser). "$SET: 任意": also in a program, and from outside the source.
    #[test]
    fn directives_in_comments_hrcdrhcdir2s() {
        let plain = set(Dialect::MicroFocus, "");
        for text in ["DIRECTIVES-IN-COMMENTS", "NODIRECTIVES-IN-COMMENTS", "DIRECTIVESINCOMMENTS", "/DIRECTIVES-IN-COMMENTS"] {
            for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(refusals(Dialect::MicroFocus, Line::Set(text.into()), place), [""; 0], "{text} {place:?}");
            }
            assert!(set(Dialect::MicroFocus, text).does_same(&plain), "{text}");
        }
    }

    /// HOSTARITHMETIC (HRCDRHCDIR8C of Visual COBOL 8.0 and 11.0; cyadir of Server Express 4.0 SP2) sets
    /// run.size-error-decimal to "host-arithmetic" (see `host_arithmetic_hrcdrhcdir8c` in the tests of cobaltite-interp),
    /// and NOHOSTARITHMETIC, the default, back to "undefined" (yaGIFm~isanvDJYFRzN45g). Its "$SET: 可能" counts for the
    /// whole program: here for the whole source, the last one counting (`is_for_file`). Plain TRUNC sets run.size-error-binary to "cut",
    /// TRUNC"ANSI" back to "undefined" (HRCDRHCDIR73). NATIVE-FLOATING-POINT (HRCDRHCDIRBD; default
    /// NONATIVE-FLOATING-POINT, also in the English pages of Server Express 5.1 WrapPack 2 and Net Express 5.1 WrapPack
    /// 1) makes COMP-1 and COMP-2 IEEE whatever MAINFRAME_FLOATING_POINT says (HCOMCMFLTPS002, HCOMCMFLTPS007), and its
    /// "$SET: Initial" keeps it before the first program; NONATIVE-FLOATING-POINT sets it back.
    #[test]
    fn host_arithmetic_and_native_floating_point_hrcdrhcdir8c_hrcdrhcdirbd() {
        use crate::SizeErrors;
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        assert!(!plain.native_floats);
        assert_eq!(plain.rules.run.decimal_size_errors, Some(SizeErrors::Undefined));
        assert_eq!(plain.rules.run.binary_size_errors, Some(SizeErrors::Undefined));
        assert_eq!(plain.rules.run.bytes_size_errors, Some(SizeErrors::Undefined));
        let file = |text: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
            s.apply_to_file(&Line::Set(text.into()));
            s
        };
        let outside = |text: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
            assert_eq!(s.apply(&Line::Set(text.into()), Place::Outside), [""; 0]);
            s
        };
        assert_eq!(file("HOSTARITHMETIC").rules.run.decimal_size_errors, Some(SizeErrors::HostArithmetic));
        assert_eq!(outside("HOSTARITHMETIC").rules.run.decimal_size_errors, Some(SizeErrors::HostArithmetic));
        assert!(file("HOSTARITHMETIC NOHOSTARITHMETIC").does_same(&plain));
        assert!(file("NOHOSTARITHMETIC").does_same(&plain));
        // Anywhere in the source: taken by apply_to_file for all of it, so that in its place it changes nothing.
        for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
            for text in ["HOSTARITHMETIC", "NOHOSTARITHMETIC"] {
                let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
                assert_eq!(s.apply(&Line::Set(text.into()), place), [""; 0], "{text} {place:?}");
                assert!(s.does_same(&plain), "{text} {place:?}");
            }
        }
        assert_eq!(set(Dialect::MicroFocus, "TRUNC").rules.run.binary_size_errors, Some(SizeErrors::Cut));
        assert_eq!(set(Dialect::MicroFocus, "TRUNC TRUNC\"ANSI\"").rules.run.binary_size_errors, Some(SizeErrors::Undefined));
        assert!(set(Dialect::MicroFocus, "TRUNC TRUNC\"ANSI\"").does_same(&plain));
        assert_eq!(set(Dialect::MicroFocus, "NOTRUNC").rules.run.bytes_size_errors, Some(SizeErrors::Undefined));
        assert!(set(Dialect::MicroFocus, "NATIVE-FLOATING-POINT").native_floats);
        assert!(set(Dialect::MicroFocus, "NATIVEFLOATINGPOINT").native_floats);
        assert!(!set(Dialect::MicroFocus, "NATIVE-FLOATING-POINT NONATIVE-FLOATING-POINT").native_floats);
        assert!(!set(Dialect::MicroFocus, "NONATIVE-FLOATING-POINT").native_floats);
        let late = refusals(Dialect::MicroFocus, Line::Set("NATIVE-FLOATING-POINT".into()), Place::BetweenPrograms);
        assert_eq!(late, ["not supported: the option NATIVE-FLOATING-POINT, which is not before the first line of COBOL code (HRCDRHCDIRBD: \"$SET: 最初の行\", Initial, HRCDRHCDIR0X)"]);
        assert_eq!(
            refusals(Dialect::MicroFocus, Line::Set("NATIVE-FLOATING-POINT\"1\"".into()), Place::BeforeAll),
            ["not supported: the option NATIVE-FLOATING-POINT\"1\""]
        );
    }

    /// COBFSTATCONV and NOCOBFSTATCONV, the default, are taken (HRCDRHCDIR1W; cyadir of Object COBOL 4.1): the last one
    /// counts, only before the first line of COBOL code, and DIALECT"MF" sets NOCOBFSTATCONV (HRCDRHCDIRB7).
    #[test]
    fn file_status_conversion_hrcdrhcdir1w() {
        let applied = |syntax: &str, line: &str, place: Place| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let errors = s.apply(&Line::Set(line.into()), place);
            (errors, s.converts_file_status)
        };
        let fine = |converts: bool| (Vec::<String>::new(), converts);
        for syntax in ["MF", "MF:VC-2.3", "MF:VC-12.0", "MF:LEVEL-12", "MF:OC-4.1"] {
            for place in [Place::BeforeAll, Place::Outside] {
                assert_eq!(applied(syntax, "COBFSTATCONV", place), fine(true), "{syntax}");
                assert_eq!(applied(syntax, "NOCOBFSTATCONV", place), fine(false), "{syntax}");
                assert_eq!(applied(syntax, "COBFSTATCONV NOCOBFSTATCONV", place), fine(false), "{syntax}");
                assert_eq!(applied(syntax, "NOCOBFSTATCONV COBFSTATCONV", place), fine(true), "{syntax}");
            }
        }
        assert_eq!(applied("MF", "COBFSTATCONV DIALECT\"MF\"", Place::BeforeAll), fine(false));
        let (late, converts) = applied("MF", "COBFSTATCONV", Place::BetweenPrograms);
        assert!(late.len() == 1 && late[0].starts_with("not supported: the option COBFSTATCONV, which is not before the first line of COBOL code (HRCDRHCDIR1W") && !converts, "{late:?}");
        let (valued, converts) = applied("MF", "COBFSTATCONV\"X\"", Place::BeforeAll);
        assert_eq!((valued, converts), (vec!["not supported: the option COBFSTATCONV\"X\"".to_string()], false));
    }

    /// HOSTFD and NOHOSTFD, the default, are taken (HRCDRHCDIR8S): the last one counts, only before the first line of
    /// COBOL code, and a value is refused.
    #[test]
    fn record_areas_while_open_hrcdrhcdir8s() {
        let applied = |syntax: &str, line: &str, place: Place| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let errors = s.apply(&Line::Set(line.into()), place);
            (errors, s.hostfd)
        };
        let fine = |hostfd: bool| (Vec::<String>::new(), hostfd);
        for syntax in ["MF", "MF:VC-2.3", "MF:VC-3.0", "MF:VC-12.0", "MF:LEVEL-12", "MF:OC-4.1"] {
            for place in [Place::BeforeAll, Place::Outside] {
                assert_eq!(applied(syntax, "HOSTFD", place), fine(true), "{syntax}");
                assert_eq!(applied(syntax, "NOHOSTFD", place), fine(false), "{syntax}");
                assert_eq!(applied(syntax, "HOSTFD NOHOSTFD", place), fine(false), "{syntax}");
                assert_eq!(applied(syntax, "NOHOSTFD HOSTFD", place), fine(true), "{syntax}");
            }
        }
        // DIALECT"MF" does not set it (HRCDRHCDIRB7).
        assert_eq!(applied("MF", "HOSTFD DIALECT\"MF\"", Place::BeforeAll), fine(true));
        let (late, hostfd) = applied("MF", "HOSTFD", Place::BetweenPrograms);
        assert!(late.len() == 1 && late[0].starts_with("not supported: the option HOSTFD, which is not before the first line of COBOL code (HRCDRHCDIR8S") && !hostfd, "{late:?}");
        let (valued, hostfd) = applied("MF", "HOSTFD\"X\"", Place::BeforeAll);
        assert_eq!((valued, hostfd), (vec!["not supported: the option HOSTFD\"X\"".to_string()], false));
    }

    /// A dialect is taken only when every directive of its page is (HRCDRHCDIR2P): these are all the
    /// directives which keep each refused, set one after the other as the page has them (HRCDRHCDIRB0 to BC,
    /// GUID-890698BF for DOSVS; cyadir of Server Express 2.0 for SAA1 and SAA2). Why each is refused is in
    /// docs/dialects/compatibility/README.md. ACU, ANS85, MF, RM and the dialects of the mainframe from VS COBOL II release 3
    /// on, but for MVS, have none.
    #[test]
    fn micro_focus_dialects_and_what_keeps_them_refused() {
        let osvs = ["NOANS85", "ODOOSVS"];
        let vsc2 = ["NOANS85"];
        let mvs = ["FLAGAS\"S\"", "NOFLAGSTD", "PERFORMTYPE\"MVS\""];
        // SWITCHTYPE"2", which BS2000-OFFLOAD sets, is taken since T0216 (HRCDRHCDIR6V).
        let bs2000 = |switches: Option<&'static str>| [&["NOANS85", "BS2000", "FLAGAS\"S\"", "NOFLAGSTD", "ISO2002"][..], switches.as_slice()].concat();
        let saa = ["NOCOBOLDIR", "COMS85", "FLAGCD\"W\"", "NESTCALL", "ODOOSVS"];
        let wanted: &[(&str, Vec<&str>)] = &[
            ("ANS85", vec![]),
            ("BS2000-OFFLOAD", bs2000(None)),
            ("ISO2002", vec!["NOANS85", "ISO2002"]),
            ("MF", vec![]),
            ("ACU", vec![]),
            ("OSVS", osvs.to_vec()),
            ("DOSVS", osvs.to_vec()),
            ("VSC21", vsc2.to_vec()),
            ("VSC22", vsc2.to_vec()),
            ("VSC23", vec![]),
            ("VSC24", vec![]),
            ("COBOL370", vec![]),
            ("COBOL371", vec![]),
            ("COBOL372", vec![]),
            ("ENTCOBOL", vec![]),
            ("MVS", mvs.to_vec()),
            ("OS390", vec![]),
            ("BS2000", bs2000(Some("SWITCHTYPE\"3\""))),
            ("SAA1", [&["NOANS85"][..], &saa].concat()),
            ("SAA2", saa.to_vec()),
            // What keeps a program with it from running is told by cobaltite-ir.
            ("RM", vec![]),
        ];
        assert_eq!(wanted.iter().map(|(d, _)| *d).collect::<Vec<_>>(), directive_sets::micro_focus().dialects().iter().map(|d| d.name).collect::<Vec<_>>());
        for (of_file, (dialect, refused)) in directive_sets::micro_focus().dialects().iter().zip(wanted) {
            let (mut parts, mut part, mut quoted) = (Vec::new(), String::new(), false);
            for c in of_file.sets.chars() {
                quoted ^= c == '"';
                if c.is_whitespace() && !quoted {
                    parts.extend((!part.is_empty()).then(|| std::mem::take(&mut part)));
                } else {
                    part.push(c);
                }
            }
            parts.extend((!part.is_empty()).then_some(part));
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
            let found: Vec<String> = parts.into_iter().filter(|p| !s.apply(&Line::Set(p.clone()), Place::BeforeAll).is_empty()).collect();
            assert_eq!(found, *refused, "{dialect}");
            let all = refusals(Dialect::MicroFocus, Line::Set(format!("DIALECT\"{dialect}\"")), Place::BeforeAll);
            assert_eq!(all.is_empty(), refused.is_empty(), "{dialect}: {all:?}");
        }
    }

    /// The same by product, for the dialects of the mainframe which are taken: no directive of their lists is refused alone
    /// (HRCDRHCDIRB3, B5, B9, BC of 2.1 to 5.0), but STICKY-LINKAGE without a value.
    #[test]
    fn no_directive_of_mainframe_dialects_is_refused_by_product_hrcdrhcdirb3_b5_b9_bc() {
        let keeps = |dialect: &str, syntax: &str| {
            let rules = Rules::of(Dialect::MicroFocus).with_syntax(syntax);
            let list = micro_focus_dialect_of(dialect, &rules).unwrap();
            let mut s = Settings::new(rules);
            let mut found = Vec::new();
            for each in settings(list).unwrap() {
                // As a list of DIALECT is taken.
                let effect = match by_set(Family::MicroFocus)(&each, &s.rules) {
                    Effect::MfAlone => Effect::NoMf(false),
                    Effect::Dialect(..) | Effect::Acu(_) | Effect::Rm(_) => Effect::None,
                    effect => effect,
                };
                if s.take(&each, effect, Family::MicroFocus, Place::BeforeAll).is_err() {
                    found.push(each.name.clone());
                }
            }
            found.sort();
            found
        };
        for dialect in ["VSC23", "VSC24", "COBOL370", "COBOL371", "COBOL372", "ENTCOBOL", "OS390"] {
            for (syntaxes, more) in [
                // STICKY-LINKAGE without a value, where its page asks for one (HRCDRHCDIR6S).
                (&["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1"][..], (!matches!(dialect, "ENTCOBOL" | "OS390")).then_some("STICKYLINKAGE")),
                (&["MF:VC-2.2-U2", "MF:VC-2.3"], None),
                (&["MF:VC-2.3-U1", "MF:VC-2.3-U2"], None),
                (&["MF:VC-3.0", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-6.0", "MF"], None),
            ] {
                let wanted: Vec<&str> = more.into_iter().collect();
                for syntax in syntaxes {
                    assert_eq!(keeps(dialect, syntax), wanted, "{dialect} {syntax}");
                }
            }
        }
    }

    /// The dialects of the mainframe which are taken, by product and from each place, with what they set of INDD, OUTDD and
    /// STICKY-LINKAGE (HRCDRHCDIRB3, B5, B9, BC): what comes after DIALECT counts, what comes before is set again.
    #[test]
    fn mainframe_dialects_and_directives_around_them_hrcdrhcdirb3_b5_b9_bc() {
        let applied = |syntax: &str, line: &str, place: Place| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            assert_eq!(s.apply(&Line::Set(line.into()), place), [""; 0], "{syntax} {line} {place:?}");
            s
        };
        let files = |s: &Settings| (s.indd.clone(), s.outdd.clone());
        let given = |indd: &str, outdd: &str| (Some(indd.to_string()), Some(outdd.to_string()));
        let plain = given("INDD", "OUTDD");
        let sized = given("INDD\"SYSIN 80 R\"", "OUTDD\"SYSOUT 121 R\"");
        for dialect in ["VSC23", "VSC24", "COBOL370", "COBOL371", "COBOL372", "ENTCOBOL", "OS390"] {
            let line = format!("DIALECT\"{dialect}\"");
            for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-6.0", "MF:VC-12.0", "MF"] {
                let is_first = matches!(syntax, "MF:VC-2.1" | "MF:VC-2.2" | "MF:VC-2.2-U1");
                let wanted = if is_first { &plain } else { &sized };
                let untold = is_first && !matches!(dialect, "ENTCOBOL" | "OS390");
                for place in [Place::BeforeAll, Place::Outside] {
                    let s = applied(syntax, &line, place);
                    assert_eq!((&files(&s), s.mf_dialect), (wanted, dialect), "{syntax} {place:?}");
                    assert_eq!((s.keeps_links, s.links_untold), (Some(true), untold), "{syntax} {dialect}");
                    for after in ["STICKY-LINKAGE\"1\"", "STICKY-LINKAGE\"2\"", "NOSTICKY-LINKAGE"] {
                        assert!(!applied(syntax, &format!("{line} {after}"), place).links_untold, "{syntax} {dialect} {after}");
                        assert_eq!(applied(syntax, &format!("{after} {line}"), place).links_untold, untold, "{syntax} {dialect} {after}");
                    }
                    assert_eq!(files(&applied(syntax, &format!("{line} NOINDD NOOUTDD"), place)), (None, None), "{syntax}");
                    assert_eq!(&files(&applied(syntax, &format!("NOINDD NOOUTDD {line}"), place)), wanted, "{syntax}");
                    assert_eq!(files(&applied(syntax, &format!("{line} INDD\"A\" OUTDD\"B 10 L\""), place)), given("INDD\"A\"", "OUTDD\"B 10 L\""), "{syntax}");
                }
            }
        }
        // DIALECT"MF" sets NOINDD and NOOUTDD (HRCDRHCDIRB7).
        assert_eq!(files(&applied("MF", "DIALECT\"ENTCOBOL\" DIALECT\"MF\"", Place::BeforeAll)), (None, None));
    }

    /// INDD (HRCDRHCDIR3O) and OUTDD (HRCDRHCDIR4Z): the name of the file, the size of its records and L or R. Up to level 12
    /// also A or E (cyadir of Server Express 2.0). From level 14 to 2.2 Update 1 the page of INDD has only the name.
    #[test]
    fn values_of_indd_and_outdd_hrcdrhcdir3o_hrcdrhcdir4z() {
        for syntax in ["MF:LEVEL-14", "MF:LEVEL-15", "MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3"] {
            for (line, always) in [("INDD", true), ("INDD\"F\"", true), ("OUTDD\"F 80 L\"", true), ("INDD\"F 80\"", false), ("INDD\"F 80 L\"", false)] {
                let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
                let out = s.apply(&Line::Set(line.into()), Place::BeforeAll);
                let why = format!("not supported: the option {line}, as up to 2.2 Update 1 its value is only the name of the file (HRCDRHCDIR3O)");
                let is_taken = always || matches!(syntax, "MF:VC-2.2-U2" | "MF:VC-2.3");
                assert_eq!(out, if is_taken { vec![] } else { vec![why] }, "{syntax} {line}");
            }
        }
        for name in ["INDD", "OUTDD"] {
            for value in ["", "\"F\"", "\"F 80\"", "\"F 80 L\"", "\"F 80 r\""] {
                assert_eq!(refusals(Dialect::MicroFocus, Line::Set(format!("{name}{value}")), Place::BeforeAll), [""; 0], "{name}{value}");
            }
            let why = "as its value is the name of a file, then the size of its records, a number, and then L or R (HRCDRHCDIR3O, HRCDRHCDIR4Z)";
            for value in ["\"F 0\"", "\"F X\"", "\"F 80 X\"", "\"F 80 L A\"", "\"F 80 L A B\""] {
                let line = format!("{name}{value}");
                assert_eq!(refusals(Dialect::MicroFocus, Line::Set(line.clone()), Place::BeforeAll), [format!("not supported: the option {line}, {why}")]);
            }
            for (value, is_right) in [("\"F 80 L A\"", true), ("\"F 80 L e\"", true), ("\"F 80 L X\"", false), ("\"F 80 L A B\"", false)] {
                for syntax in ["MF:LEVEL-12", "MF:SX-2.2"] {
                    let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
                    assert_eq!(s.apply(&Line::Set(format!("{name}{value}")), Place::BeforeAll).is_empty(), is_right, "{syntax} {name}{value}");
                }
            }
        }
    }

    /// INDD and OUTDD came with Object COBOL 4.1 (cyadir): the list of the directives of COBOL 3.2 has only SYSIN (system-reference-2-30 and
    /// system-reference-2-44 of COBOL for UNIX, MPE/iX 5.0). So the only release which cuts longer records is that whose page says so.
    #[test]
    fn indd_and_outdd_came_with_object_cobol_4_1_cyadir_system_reference_2_44() {
        let why = why("indd-came-with-object-cobol-4.1");
        for syntax in ["MF:LEVEL-1", "MF:LEVEL-5", "MF:LEVEL-9", "MF:COBOL-3.2", "MF:OC-4.1", "MF:LEVEL-10", "MF:NE-3.0", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF"] {
            let is_before = matches!(syntax, "MF:LEVEL-1" | "MF:LEVEL-5" | "MF:LEVEL-9" | "MF:COBOL-3.2");
            for line in ["INDD", "INDD\"F\"", "NOINDD", "OUTDD", "OUTDD\"F\"", "NOOUTDD"] {
                let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
                let out = s.apply(&Line::Set(line.into()), Place::BeforeAll);
                assert_eq!(out, if is_before { vec![format!("not supported: the option {line}, {why}")] } else { vec![] }, "{syntax} {line}");
            }
            let rules = Rules::of(Dialect::MicroFocus).with_syntax(syntax);
            assert_eq!(rules.run.cuts_directive_records, Some(matches!(syntax, "MF:OC-4.1" | "MF:LEVEL-10")), "{syntax}");
        }
    }

    /// What INDD and OUTDD tell of their file (HRCDRHCDIR3O, 4Z), and A or E up to level 12 (cyadir).
    #[test]
    fn files_of_indd_and_outdd_hrcdrhcdir3o_hrcdrhcdir4z() {
        let at = |syntax: &str, directive: &str| {
            let f = StatementFile::of(directive, "SYSIN", &Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            (f.name, f.size, f.is_lines, f.characters)
        };
        let of = |directive: &str| at("MF", directive);
        for plain in ["INDD", "INDD\"\"", "INDD()"] {
            assert_eq!(of(plain), ("SYSIN".into(), None, true, None), "{plain}");
        }
        assert_eq!(of("INDD\"in/Cards.txt\""), ("in/Cards.txt".into(), None, true, None));
        assert_eq!(of("INDD(CARDS 72)"), ("CARDS".into(), Some(72), true, None));
        assert_eq!(of("INDD\"SYSIN 80 R\""), ("SYSIN".into(), Some(80), false, None));
        assert_eq!(at("MF:LEVEL-12", "INDD 'SYSIN 80 l e'"), ("SYSIN".into(), Some(80), true, Some('E')));
        assert_eq!(at("MF:LEVEL-12", "INDD"), ("SYSIN".into(), None, true, Some('A')));
    }

    /// DISPSIGN (GUID-D16C5A95) counts with the dialects of the IBM mainframe only, wherever it stands, and is there from 4.0 on
    /// (Cumulative Changes from Server Express to Visual COBOL 12.0, p. 63); its values are COMPAT, the default, and SEP.
    #[test]
    fn dispsign_guid_d16c5a95() {
        use crate::run::Shown::*;
        let applied = |syntax: &str, line: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let out = s.apply(&Line::Set(line.into()), Place::BeforeAll);
            (s.rules.run.shown, out)
        };
        let fine = |shown| (Some(shown), Vec::<String>::new());
        for syntax in ["MF:VC-4.0", "MF:LEVEL-19", "MF:VC-5.0", "MF:VC-11.0", "MF"] {
            for (line, shown) in [
                ("DISPSIGN\"COMPAT\"", MicroFocus),
                ("DISPSIGN\"SEP\"", MicroFocus),
                ("DIALECT\"ANS85\" DISPSIGN\"SEP\"", MicroFocus),
                ("DIALECT\"ENTCOBOL\"", MicroFocusCompat),
                ("DIALECT\"VSC23\"", MicroFocusCompat),
                ("DIALECT\"OS390\" DISPSIGN\"COMPAT\"", MicroFocusCompat),
                ("DIALECT\"COBOL370\" DISPSIGN\"SEP\"", MicroFocusSep),
                ("DISPSIGN\"SEP\" DIALECT\"ENTCOBOL\"", MicroFocusSep),
                ("DISPSIGN\"SEP\" DIALECT\"ENTCOBOL\" DISPSIGN\"COMPAT\"", MicroFocusCompat),
                ("DISPSIGN\"SEP\" DIALECT\"ENTCOBOL\" DIALECT\"MF\"", MicroFocus),
            ] {
                assert_eq!(applied(syntax, line), fine(shown), "{syntax} {line}");
            }
            for value in ["", "\"ALL\"", "\"X\"", "\"1\""] {
                assert!(!applied(syntax, &format!("DISPSIGN{value}")).1.is_empty(), "{syntax} {value}");
            }
        }
        for (syntax, shown) in [("MF:VC-2.1", MicroFocusComp3Compat), ("MF:VC-2.3-U2", MicroFocusComp3Compat), ("MF:VC-3.0", MicroFocusAsStored)] {
            assert_eq!(applied(syntax, "DIALECT\"ENTCOBOL\""), fine(shown), "{syntax}");
            assert_eq!(applied(syntax, "DISPSIGN\"SEP\"").1.len(), 1, "{syntax}");
        }
        assert!(applied("MF:VC-3.0", "DISPSIGN\"SEP\"").1[0].contains("which came with 4.0"));
        // "ROCKET" came with 11.0 (gwe1742953112886; release notes of 11.0): the sign by the data definition, wherever DIALECT stands.
        for syntax in ["MF:VC-4.0", "MF:VC-10.0"] {
            assert!(applied(syntax, "DISPSIGN\"ROCKET\"").1[0].contains("which came with Visual COBOL and Enterprise Developer 11.0"), "{syntax}");
        }
        for syntax in ["MF:VC-11.0", "MF:VC-12.0", "MF"] {
            for (line, shown) in [
                ("DISPSIGN\"ROCKET\"", MicroFocus),
                ("DISPSIGN\"ROCKET\" DIALECT\"ENTCOBOL\"", MicroFocus),
                ("DIALECT\"ENTCOBOL\" DISPSIGN\"SEP\" DISPSIGN\"ROCKET\"", MicroFocus),
                ("DIALECT\"ENTCOBOL\" DISPSIGN\"ROCKET\" DISPSIGN\"SEP\"", MicroFocusSep),
                ("DIALECT\"ENTCOBOL\" DISPSIGN\"ROCKET\" DISPSIGN\"COMPAT\"", MicroFocusCompat),
            ] {
                assert_eq!(applied(syntax, line), fine(shown), "{syntax} {line}");
            }
        }
    }

    /// The directives with the name of a compiler of the mainframe, without DIALECT (HRCDRHCDIR76, 4Y, 8N, 8L, 9D, 8Y, 91): COMP-3 with a sign is
    /// the point UDT078 there (KB 2315), in each release. The NO form takes its own back, DOSVS sets OSVS too, and DIALECT ends them all.
    #[test]
    fn directives_of_the_mainframe_and_signs_kb_2315_hrcdrhcdir76_hrcdrhcdir4y_hrcdrhcdir8n() {
        use crate::run::Shown::*;
        let shown_with = |syntax: &str, own: crate::run::Shown, line: &str| {
            let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            rules.run.shown = Some(own);
            let mut s = Settings::new(rules.into());
            assert_eq!(s.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{syntax} {line}");
            s.rules.run.shown.unwrap()
        };
        for (syntax, dialect) in [("MF:VC-2.2", MicroFocusComp3Compat), ("MF:VC-3.0", MicroFocusAsStored), ("MF:VC-12.0", MicroFocusCompat)] {
            for word in MAINFRAME_WORDS {
                assert_eq!(shown_with(syntax, MicroFocus, word), MicroFocusComp3Compat, "{syntax} {word}");
                assert_eq!(shown_with(syntax, MicroFocus, &format!("{word} NO{word} NOOSVS")), MicroFocus, "{syntax} {word}");
                assert_eq!(shown_with(syntax, MicroFocus, &format!("{word} DIALECT\"MF\"")), MicroFocus, "{syntax} {word}");
                // Another value of a rule file stays.
                assert_eq!(shown_with(syntax, MicroFocusSep, word), MicroFocusSep, "{syntax} {word}");
                // The dialect counts, and the value from before holds again after it.
                assert_eq!(shown_with(syntax, MicroFocus, &format!("{word} DIALECT\"ENTCOBOL\"")), dialect, "{syntax} {word}");
                assert_eq!(shown_with(syntax, MicroFocus, &format!("{word} DIALECT\"ENTCOBOL\" DIALECT\"MF\"")), MicroFocus, "{syntax} {word}");
            }
            for (line, shown) in [
                ("VSC2\"3\"", MicroFocusComp3Compat),
                ("VSC2\"4\"", MicroFocusComp3Compat),
                ("COBOL370\"2\"", MicroFocusComp3Compat),
                ("NOVSC2", MicroFocus),
                ("VSC2 COBOL370 NOVSC2", MicroFocusComp3Compat),
                ("DOSVS NODOSVS", MicroFocusComp3Compat),
                ("DOSVS NOOSVS", MicroFocusComp3Compat),
                ("DOSVS OSVS", MicroFocusComp3Compat),
                ("DOSVS OSVS NOOSVS", MicroFocus),
                ("OSVS DOSVS NOOSVS", MicroFocusComp3Compat),
                ("DIALECT\"ENTCOBOL\" DIALECT\"MF\" VSC2", MicroFocusComp3Compat),
            ] {
                assert_eq!(shown_with(syntax, MicroFocus, line), shown, "{syntax} {line}");
            }
        }
        // `$IF` knows the same of these words (options/in_effect.rs): what each one sets of the others.
        // NOMVS first, as DIALECT"MF" does not list it, so that its default is not known there.
        for given in MAINFRAME_WORDS {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
            assert_eq!(s.apply(&Line::Set(format!("DOSVS {given}")), Place::BeforeAll), [""; 0], "{given}");
            for asked in MAINFRAME_WORDS {
                assert_eq!(is_set(&["NOMVS".into(), format!("DOSVS {given}")], asked, None), Ok(s.mainframe_words.contains(asked)), "DOSVS {given}: {asked}");
            }
        }
        // Where the value is from: the directive, and it is assumed.
        let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
        assert_eq!(s.apply(&Line::Set("VSC2".into()), Place::BeforeAll), [""; 0]);
        let known = &s.rules.known["run.display-numbers"];
        assert_eq!((known.file.as_str(), known.evidence), ("VSC2", Some(Evidence::Assumed)));
    }

    /// What a rule file has for `run.display-numbers` and `run.program-names` holds after a directive which has nothing to do with
    /// them; DIALECT and DISPSIGN (GUID-D16C5A95), and FOLD-CALL-NAME (HRCDRHCDIR38), change them, and the file's holds again after.
    #[test]
    fn rules_of_a_file_hold_after_other_directives_guid_d16c5a95() {
        use crate::run::Shown::*;
        let applied = |line: &str| {
            let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus));
            (rules.run.shown, rules.run.program_names) = (Some(MicroFocusSep), Some(ProgramNames::LowerCase));
            let mut s = Settings::new(rules.into());
            assert_eq!(s.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{line}");
            (s.rules.run.shown.unwrap(), s.rules.run.program_names.unwrap())
        };
        for (line, shown) in [
            ("TRUNC", MicroFocusSep),
            ("DISPSIGN\"COMPAT\"", MicroFocusSep),
            ("NOTRUNC BOUND", MicroFocusSep),
            ("DIALECT\"ENTCOBOL\"", MicroFocusCompat),
            ("DIALECT\"ENTCOBOL\" TRUNC", MicroFocusCompat),
            ("DIALECT\"ENTCOBOL\" DIALECT\"MF\"", MicroFocusSep),
        ] {
            assert_eq!(applied(line).0, shown, "{line}");
        }
        assert_eq!(applied("TRUNC").1, ProgramNames::LowerCase);
        // Also the names of programs, with FOLD-CALL-NAME (HRCDRHCDIR3F): "LOWER" is what the file has, and what goes with it is not the file's.
        for line in ["FOLD-CALL-NAME\"UPPER\"", "FOLD-CALL-NAME\"LOWER\"", "FOLD-CALL-NAME\"LOWER\" FOLD-CALL-NAME\"UPPER\"", "FOLD-CALL-NAME\"LOWER\" NOFOLD-CALL-NAME"] {
            assert_eq!(applied(line).1, ProgramNames::LowerCase, "{line}");
        }
        // "same-case" of a file counts as CASE where FOLD-CALL-NAME is given, and holds again without it.
        let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus));
        rules.run.program_names = Some(ProgramNames::SameCase);
        let mut s = Settings::new(rules.into());
        for (line, names) in [("TRUNC", ProgramNames::SameCase), ("FOLD-CALL-NAME\"UPPER\"", ProgramNames::UpperCaseButSet), ("NOFOLD-CALL-NAME", ProgramNames::SameCase)] {
            assert_eq!(s.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{line}");
            assert_eq!(s.rules.run.program_names, Some(names), "{line}");
        }
        // FOLD-CALL-NAME from outside the source, and CASE and NOCASE in it: what is known of the rule names the directive which gave the value.
        let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
        for (line, names) in [("FOLD-CALL-NAME\"LOWER\"", ProgramNames::LowerCase), ("CASE", ProgramNames::LowerCaseButSet), ("NOCASE", ProgramNames::LowerCase), ("CASE", ProgramNames::LowerCaseButSet), ("NOFOLD-CALL-NAME", ProgramNames::OuterCase)] {
            assert_eq!(s.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{line}");
            assert_eq!((s.rules.run.program_names, s.rules.known["run.program-names"].file.as_str()), (Some(names), line));
        }
        // A folded value of a rule file stays with FOLD-CALL-NAME, and CASE and NOCASE take its place.
        let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus));
        rules.run.program_names = Some(ProgramNames::LowerCase);
        let mut s = Settings::new(rules.into());
        for (line, names) in [("FOLD-CALL-NAME\"UPPER\"", ProgramNames::LowerCase), ("CASE", ProgramNames::UpperCaseButSet), ("NOFOLD-CALL-NAME", ProgramNames::OuterCase), ("NOCASE", ProgramNames::AnyCase)] {
            assert_eq!(s.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{line}");
            assert_eq!(s.rules.run.program_names, Some(names), "{line}");
        }
        let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
        assert_eq!(s.apply(&Line::Set("FOLD-CALL-NAME\"LOWER\"".into()), Place::BeforeAll), [""; 0]);
        assert_eq!(s.rules.run.program_names, Some(ProgramNames::LowerCase));
        assert_eq!(s.apply(&Line::Set("FOLD-CALL-NAME\"UPPER\"".into()), Place::BeforeAll), [""; 0]);
        assert_eq!(s.rules.run.program_names, Some(ProgramNames::AnyCase));
    }

    /// Where `run.display-numbers` is from after a dialect of the mainframe is gone: the place which had it before, not DIALECT"MF".
    #[test]
    fn origin_of_the_signs_after_a_dialect_guid_d16c5a95() {
        let known = |s: &Settings| s.rules.known.get("run.display-numbers").cloned();
        let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
        let before = known(&s);
        assert!(before.is_some());
        assert_eq!(s.apply(&Line::Set("DIALECT\"ENTCOBOL\"".into()), Place::BeforeAll), [""; 0]);
        assert!(known(&s).is_some_and(|k| k.file.contains("DIALECT") && k.value.contains("compat")), "{:?}", known(&s));
        assert_eq!(s.apply(&Line::Set("DIALECT\"MF\"".into()), Place::BeforeAll), [""; 0]);
        assert_eq!(known(&s), before);
    }

    /// DEFAULTCALLS (HRCDRHCDIR2M) by the bits of the call convention (HHMXCHMIXL19, rmz1742952253454): each bit alone and
    /// with 1024, what is no number of 16 bits, and 1024 before level 16, where the bit is reserved (prenvi of Server
    /// Express 2.0).
    #[test]
    fn default_calls_hrcdrhcdir2m_hhmxchmixl19() {
        let applied = |syntax: &str, line: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let errors = s.apply(&Line::Set(line.into()), Place::Outside);
            (errors, s.default_returning_first)
        };
        let fine = |first: Option<bool>| (Vec::<String>::new(), first);
        for syntax in ["MF", "MF:VC-2.1", "MF:VC-2.3-U1", "MF:LEVEL-16", "MF:LEVEL-19", "MF:VC-12.0"] {
            assert_eq!(applied(syntax, "DEFAULTCALLS\"1024\""), fine(Some(true)), "{syntax}");
            assert_eq!(applied(syntax, "DEFAULTCALLS(1024)"), fine(Some(true)), "{syntax}");
        }
        assert_eq!(applied("MF", "NOTRUNC"), fine(Some(false)));
        assert_eq!(applied("MF", "DEFAULTCALLS"), fine(None));
        assert_eq!(applied("MF", "DEFAULTCALLS\"1024\" DEFAULTCALLS\"0\""), fine(Some(false)));
        assert_eq!(applied("MF", "DEFAULTCALLS\"1024\" NODEFAULTCALLS"), fine(Some(false)));
        let refused = |syntax: &str, value: &str, why: &str| {
            let (errors, first) = applied(syntax, &format!("DEFAULTCALLS\"{value}\""));
            assert_eq!((errors, first), (vec![format!("not supported: the option DEFAULTCALLS\"{value}\", {why}")], Some(false)), "{syntax}");
        };
        for bit in (0..16).filter(|b| *b != 10) {
            let why = if [4, 5, 7, 11, 12, 13, 14, 15].contains(&bit) { CALL_CONVENTION_RESERVED } else { CALL_CONVENTION_NOT_DONE };
            refused("MF", &(1u32 << bit).to_string(), why);
            refused("MF", &((1u32 << bit) + 1024).to_string(), why);
        }
        refused("MF", "65535", CALL_CONVENTION_RESERVED);
        refused("MF", "65536", CALL_CONVENTION_NUMBER);
        refused("MF", "RM", CALL_CONVENTION_NUMBER);
        for syntax in ["MF:SX-2.0", "MF:OC-4.1", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-15"] {
            refused(syntax, "1024", CALL_CONVENTION_1024_CAME_WITH_2_1);
            assert_eq!(applied(syntax, "DEFAULTCALLS\"0\""), fine(Some(false)), "{syntax}");
        }
    }

    /// DIALECT"RM" in 2.3 Update 1, refused by COMP"UNPACKED", which is before them in the list and came with 2.3 Update 2.
    const RM_BY_UNPACKED: &str = "not supported: the option DIALECT\"RM\", as it sets COMP\"UNPACKED\": not supported: the option COMP\"UNPACKED\", which came with Visual COBOL and Enterprise Developer 2.3 Update 2";

    /// DIALECT"RM" by version (T0594; docs/evidence/micro-focus.md#mf-dialect-rm-bs2000): none before Enterprise Developer
    /// and Visual COBOL 2.3 Update 1, nor in Server Express and Net Express (HRCDRHCDIR2P of 2.1 to 2.3; cyadir and rhcdir2p);
    /// 26 directives with ALIGN"4" and without NOFASTINIT in 2.3 Update 1 and 2 (GUID-FFB75D4D of ED 2.3 Update 1), 27 with
    /// ALIGN"4 FIXED" and NOFASTINIT from 3.0 on (GUID-FFB75D4D of 3.0 to 11.0, byc1742952256386 of 12.0). From 2.3 Update 2
    /// on all of the list is taken (that a program with it does not run is tested in cobaltite-interp:
    /// `dialect_rm_by_version_guid_ffb75d4d_sjz1742952238557`); RM"ANSI" set by it does not set what RM"ANSI" given directly sets
    /// (HRCDRHCDIR5R, GUID-FFB75D4D).
    #[test]
    fn micro_focus_dialect_rm_by_version() {
        let rules = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax);
        let applied = |syntax: &str, line: &str, place: Place| Settings::new(rules(syntax)).apply(&Line::Set(line.into()), place);
        let before = format!("not supported: the option DIALECT\"RM\", {}", why("dialect-rm-came-with-2.3-u1"));
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-11", "MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:NE-5.1", "MF:LEVEL-15"] {
            for place in [Place::BeforeAll, Place::Outside] {
                assert_eq!(applied(syntax, "DIALECT\"RM\"", place), [before.clone()], "{syntax} {place:?}");
            }
            assert_eq!(applied(syntax, "DIALECT\"rm\"", Place::BeforeAll), [before.replace("\"RM\"", "\"rm\"")], "{syntax}");
        }
        // Up to level 10 there is no DIALECT at all.
        for syntax in ["MF:LEVEL-10", "MF:OC-4.1"] {
            assert_eq!(applied(syntax, "DIALECT\"RM\"", Place::BeforeAll), [format!("not supported: the option DIALECT\"RM\", {}", why("dialect-came-with-level-11"))], "{syntax}");
        }
        let list = |syntax: &str| -> Vec<String> { settings(micro_focus_dialect_of("RM", &rules(syntax)).unwrap()).unwrap().into_iter().map(|s| s.text).collect() };
        for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
            let all = list(syntax);
            assert_eq!((all.len(), all[0].as_str()), (26, "ALIGN\"4\""), "{syntax}: {all:?}");
            assert!(!all.iter().any(|i| i.contains("FASTINIT")), "{syntax}: {all:?}");
            assert_eq!(all[1..], list("MF")[1..].iter().filter(|i| *i != "NOFASTINIT").cloned().collect::<Vec<_>>()[..], "{syntax}");
        }
        for syntax in ["MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19", "MF:VC-5.0", "MF:LEVEL-20", "MF:VC-6.0", "MF:VC-11.0", "MF:VC-12.0", "MF"] {
            let all = list(syntax);
            assert_eq!((all.len(), all[0].as_str(), all[11].as_str()), (27, "ALIGN\"4 FIXED\"", "NOFASTINIT"), "{syntax}: {all:?}");
            assert!(all.contains(&"RM\"ANSI\"".to_string()) && all.contains(&"DEFAULTCALLS\"1024\"".to_string()), "{syntax}");
        }
        // From 2.3 Update 2 on its whole list is taken; in 2.3 Update 1 COMP"UNPACKED" of it is refused.
        for place in [Place::BeforeAll, Place::Outside] {
            for syntax in ["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-5.0", "MF:VC-11.0", "MF"] {
                assert_eq!(applied(syntax, "DIALECT\"RM\"", place), [""; 0], "{syntax} {place:?}");
            }
            let all = applied("MF:VC-2.3-U1", "DIALECT\"RM\"", place);
            assert!(all.len() == 1 && all[0].starts_with(RM_BY_UNPACKED), "{place:?}: {all:?}");
        }
        // A refused dialect changes nothing.
        let mut s = Settings::new(rules("MF:VC-2.3-U1"));
        s.apply(&Line::Set("DIALECT\"RM\"".into()), Place::BeforeAll);
        assert_eq!(s, Settings::new(rules("MF:VC-2.3-U1")));
        // RM"ANSI" in the list is only itself: not COMP-6"1", OLDINDEX, ALIGN"2 FIXED" and
        // the rest which RM"ANSI" given directly sets (HRCDRHCDIR5R). The index items keep their size (NOOLDINDEX), and
        // DISPLAY"CRT" of the list, which RM"ANSI" does not set, stays.
        for syntax in ["MF:VC-2.3-U2", "MF"] {
            let mut s = Settings::new(rules(syntax));
            assert_eq!(s.apply(&Line::Set("DIALECT\"RM\"".into()), Place::BeforeAll), [""; 0], "{syntax}");
            let plain = Settings::new(rules(syntax));
            let mut ansi = Settings::new(rules(syntax));
            assert_eq!(ansi.apply(&Line::Set("RM\"ANSI\"".into()), Place::BeforeAll), [""; 0], "{syntax}");
            assert_eq!((s.rm, s.displays_on_crt, s.sequential_lines, s.mf_dialect), (Some(true), true, false, "RM"), "{syntax}");
            // "DIALECT"RM" sets FILETYPE"21" immediately" (HRCDRHCDIR37, nip1742952235334).
            assert_eq!((s.file_type, s.index_format), (21, Some(21)), "{syntax}");
            // DEFAULTCALLS"1024" of the list (HRCDRHCDIR2M, T0595).
            assert_eq!((s.default_returning_first, plain.default_returning_first), (Some(true), Some(false)), "{syntax}");
            // "DIALECT"RM" sets ASSIGN-PRINTER"" immediately" (HRCDRHCDIR1E; sej1742953123279).
            assert!(s.names_printer_files && !plain.names_printer_files && s.print_extension.is_none(), "{syntax}");
            assert_eq!(s.rules.storage.index, plain.rules.storage.index, "{syntax}");
            // COMP"UNPACKED" of the list (T0603), with COMP2"DECIMAL" of it, which COMP-2 items keep apart.
            assert_eq!((s.rules.storage.comp, s.rules.storage.comp_2), (Some(crate::Comp::Unpacked), Some(crate::Comp2::Decimal)), "{syntax}");
            assert_ne!(s.rules.storage.index, ansi.rules.storage.index, "{syntax}");
            // IBMCOMP of the list sets only words as those of RM/COBOL (GUID-FFB75D4D, byc1742952256386): BINARY (n) is not
            // raised and SYNCHRONIZED is that of RM/COBOL (sjz1742952238557). The rule file with which programs are tested
            // has the same.
            let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/cobaltite-cli/tests/compile/rules/dialect-rm-storage-mf.toml");
            let tested = Rules::load(&[file.to_string()], std::path::Path::new("")).unwrap().storage;
            let words = |s: &crate::Storage| {
                let binaries = [&s.signed_binary, &s.unsigned_binary, &s.signed_native, &s.unsigned_native].map(Clone::clone);
                (binaries, s.given_binary_bytes, s.group_binary_bytes, s.sync.clone())
            };
            assert_eq!(words(&s.rules.storage), words(&tested), "{syntax}");
            assert_eq!((tested.given_binary_bytes, tested.sync.boundaries), (Some(crate::GivenBytes::Exact), Some(crate::Boundaries::Even)));
            assert_eq!([4, 5, 9, 10, 18, 19, 30, 31].map(|n| tested.signed_binary.as_ref().unwrap().get(n)), [Some(2), Some(4), Some(4), Some(8), Some(8), Some(16), Some(16), None]);
            // What only the dialect does beside its list is in rules (sjz1742952238557; rdi1742952335634, sxw1742952255288,
            // xha1742952401834; the number of bytes of a group, HRLHLHDRMF01U909 against HRLHLHPDF40Q), and another dialect takes them
            // back; DIALECT"ACU" has the one for keys.
            let of_dialect = |s: &Settings| (s.rules.assign_devices, s.rules.implicit_items, s.rules.keys_qualified_by_file, s.rules.storage.empty_groups, s.rules.storage.group_binary_bytes);
            let none = (Some(crate::AssignDevices::None), Some(crate::ImplicitItems::None), Some(false), Some(false), Some(crate::GroupBytes::BinaryItems));
            assert_eq!(of_dialect(&plain), none, "{syntax}");
            assert_eq!(of_dialect(&s), (Some(crate::AssignDevices::RmAndPrinters), Some(crate::ImplicitItems::AssumedWithMessage), Some(true), Some(true), Some(crate::GroupBytes::ItemsWithoutUsage)), "{syntax}");
            for (after, expected) in [("DIALECT\"MF\"", none), ("DIALECT\"ACU\"", (none.0, none.1, Some(true), none.3, none.4))] {
                let mut s = s.clone();
                assert_eq!(s.apply(&Line::Set(after.into()), Place::BeforeAll), [""; 0], "{syntax} {after}");
                assert_eq!(of_dialect(&s), expected, "{syntax} {after}");
            }
            // DIALECT"ACU" alone, and DIALECT"MF" after it.
            let mut acu = plain.clone();
            assert_eq!(acu.apply(&Line::Set("DIALECT\"ACU\"".into()), Place::BeforeAll), [""; 0], "{syntax}");
            assert_eq!(of_dialect(&acu), (none.0, none.1, Some(true), none.3, none.4), "{syntax}");
            assert_eq!(acu.apply(&Line::Set("DIALECT\"MF\"".into()), Place::BeforeAll), [""; 0], "{syntax}");
            assert_eq!(of_dialect(&acu), none, "{syntax}");
            // IBMCOMP and NOIBMCOMP given afterwards are those of any other program (HRCDRHCDIR3M, HRLHLHPDF40Q). MFSYNC
            // leaves the even bytes; what both do to an item is refused by its layout, as no page tells it (HRCDRHCDIR83).
            for (after, expected) in [
                ("IBMCOMP", (Some(crate::GivenBytes::NextWord), Some(crate::Boundaries::ByUsage))),
                ("NOIBMCOMP", (Some(crate::GivenBytes::Exact), Some(crate::Boundaries::ByUsage))),
                ("MFSYNC", (Some(crate::GivenBytes::Exact), Some(crate::Boundaries::Even))),
            ] {
                let mut s = s.clone();
                assert_eq!(s.apply(&Line::Set(after.into()), Place::BeforeAll), [""; 0], "{syntax} {after}");
                assert_eq!((s.rules.storage.given_binary_bytes, s.rules.storage.sync.boundaries), expected, "{syntax} {after}");
                // To which items the number of a group goes is not theirs (HRLHLHDRMF01U909).
                assert_eq!(s.rules.storage.group_binary_bytes, Some(crate::GroupBytes::ItemsWithoutUsage), "{syntax} {after}");
            }
        }
    }

    #[test]
    fn micro_focus_ans85_directives() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        assert!(set("ZEROLENGTHFALSE").zero_length_false && !set("ZERO-LENGTH-FALSE NOZEROLENGTHFALSE").zero_length_false);
        assert_eq!(set("TRUNCCALLNAME\"8\"").call_names_cut, Some(8));
        assert_eq!(set("TRUNCCALLNAME\"8\" NOTRUNCCALLNAME").call_names_cut, None);
        assert_eq!(refused("TRUNCCALLNAME\"0\""), ["not supported: the option TRUNCCALLNAME\"0\", as its value is a length of at least 1 (HRCDRHCDIR99)"]);
        assert!(set("DPC-IN-SUBSCRIPT").comma_in_subscripts && !set("DPCINSUBSCRIPT NODPCINSUBSCRIPT").comma_in_subscripts);
        assert!(set("NOMF").no_mf && !set("NOMF MF").no_mf);
        assert!(set("FOLD-CALL-NAME\"UPPER\"").folds_call_names);
        assert!(set("FOLDCALLNAME\"LOWER\"").folds_to_lower && !set("FOLDCALLNAME\"LOWER\" FOLDCALLNAME\"UPPER\"").folds_to_lower);
        // With CASE all names but that of SET ... TO ENTRY are folded, in either order (HRCDRHCDIR3F).
        for text in ["FOLDCALLNAME\"UPPER\" CASE", "CASE FOLDCALLNAME\"UPPER\""] {
            assert_eq!(set(text).rules.run.program_names, Some(ProgramNames::UpperCaseButSet), "{text}");
        }
        // These can be between programs (their pages: "$SET" is "任意").
        let anywhere = refusals(Dialect::MicroFocus, Line::Set("ZERO-LENGTH-FALSE NOMFCOMMENT MFCOMMENT".into()), Place::BetweenPrograms);
        assert_eq!(anywhere, [""; 0]);
        let late = refusals(Dialect::MicroFocus, Line::Set("TRUNCCALLNAME\"8\"".into()), Place::BetweenPrograms);
        assert_eq!(late, ["not supported: the option TRUNCCALLNAME\"8\", which is not before the first line of COBOL code (HRCDRHCDIR99: \"$SET: 最初の行\", Initial, HRCDRHCDIR0X)"]);
    }

    #[test]
    fn places() {
        let late = |text: &str, place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        assert_eq!(late("NOTRUNC", Place::BetweenPrograms), ["not supported: the option NOTRUNC, which is not before the first line of COBOL code (HRCDRHCDIR73: \"$SET: 最初の行\", Initial, HRCDRHCDIR0X)"]);
        assert_eq!(late("APOST", Place::BetweenPrograms), [""; 0]);
        // "$SET: 任意" (HRCDRHCDIR19, 5E, 8R, 7G, 1D, 35, 3N): for what comes after them.
        for text in ["APOST", "FP-ROUNDING\"VSC2\"", "ZEROLENGTHFALSE", "ASSIGN\"EXTERNAL\"", "FDCLEAR", "IDXFORMAT\"3\""] {
            assert_eq!(late(text, Place::InProgram), [""; 0], "{text}");
        }
        let late = refusals(Dialect::Ibm, Line::Process("DEFINE(A)".into()), Place::BetweenPrograms);
        assert_eq!(late, ["not supported: the option DEFINE(A), which is not before the first program"]);
        // For the ASSIGN clauses after it.
        let mut s = Settings::new(Rules::of(Dialect::GnuCobol));
        assert_eq!(s.apply(&Line::Set("ASSIGN\"EXTERNAL\"".into()), Place::InProgram), [""; 0]);
        assert_eq!((s.rules.assign_to_items, s.rules.assign_defines_items), (Some(false), Some(false)));
    }

    #[test]
    fn gnucobol_options() {
        let s = set(Dialect::GnuCobol, "ASSIGN\"EXTERNAL\" TRUNC FOO");
        assert_eq!((s.rules.assign_to_items, s.rules.run.assigns_to_items), (Some(false), Some(false)));
        assert_eq!(set(Dialect::GnuCobol, "ODO-SLIDE").rules.storage.after_variable_table, Some(AfterTable::MovesAsGnuCobol));
        assert_eq!(set(Dialect::GnuCobol, "NOODOSLIDE NOTRUNC IBMCOMP").rules, Rules::of(Dialect::GnuCobol));
        with(Dialect::GnuCobol, Line::Process("TRUNC(BIN)".into()));
        with(Dialect::GnuCobol, Line::Other("PROPAGATE".into()));
        let all = refusals(Dialect::GnuCobol, Line::Set("COMP1\"XYZ\" ASSIGN\"IBM\" REMOVE\"A\"".into()), Place::BeforeAll);
        assert_eq!(all.len(), 3);
        // COMP1 counts for the whole file, so apply leaves it to apply_to_file.
        let line = Line::Set("COMP1\"BINARY\" ODOSLIDE".into());
        let mut s = Settings::new(Rules::of(Dialect::GnuCobol));
        assert_eq!(s.apply(&line, Place::BeforeAll), [""; 0]);
        assert_eq!(s.rules.storage.comp_1, None);
        s.apply_to_file(&line);
        assert_eq!(s.rules.storage.comp_1, Some(Comp1::BinaryShort));
        assert_eq!(s.rules.storage.after_variable_table, Some(AfterTable::MovesAsGnuCobol));
        s.apply_to_file(&Line::Set("COMP1\"FLOAT\"".into()));
        assert_eq!(s.rules.storage.comp_1, Some(Comp1::Float));
        // The parser does what changes the reserved words.
        let words = refusals(Dialect::GnuCobol, Line::Set("ADDSYN \"DISPLAY\" = \"FOO\" ADDRSV \"HELLO\"".into()), Place::BeforeAll);
        assert_eq!(words, [""; 0]);
        // There is nothing to tell for the others.
        assert_eq!(refusals(Dialect::Fujitsu, Line::Set("FOO".into()), Place::InProgram), [""; 0]);
    }

    /// Measured with cobc 3.2: CALLFH alone and CALLFH"EXTFH" give the code of no CALLFH; another name, also
    /// "extfh", is a handler which each file statement calls ("-fcallfh=name" in the GnuCOBOL 3.2 manual tells
    /// no more). Any REMOVE aborts cobc.
    #[test]
    fn gnucobol_callfh_and_remove() {
        let set = |text: &str| refusals(Dialect::GnuCobol, Line::Set(text.into()), Place::BeforeAll);
        for same in ["CALLFH", "CALLFH\"EXTFH\"", "CALLFH(EXTFH)", "CALL-FH \"EXTFH\"", "NOCALLFH"] {
            assert_eq!(set(same), [""; 0], "{same}");
        }
        for handler in ["CALLFH\"MYFH\"", "CALLFH\"extfh\"", "CALLFH(ExtFH)"] {
            let all = set(handler);
            assert!(all.len() == 1 && all[0].ends_with(GNUCOBOL_CALLFH), "{handler}: {all:?}");
        }
        for remove in ["REMOVE\"TITLE\"", "REMOVE (ZZZQ)"] {
            let all = set(remove);
            assert!(all.len() == 1 && all[0].ends_with(GNUCOBOL_REMOVE), "{remove}: {all:?}");
        }
    }

    /// ODOOSVS is refused, and so are the dialects which set it; NOODOOSVS changes nothing.
    #[test]
    fn odo_of_os_vs() {
        let all = refusals(Dialect::MicroFocus, Line::Set("ODOOSVS".into()), Place::BeforeAll);
        assert_eq!(all, [format!("not supported: the option ODOOSVS, {}", point("UDI014", ODOOSVS))]);
        let all = refusals(Dialect::MicroFocus, Line::Set("ODOOSVS NOODOOSVS".into()), Place::BeforeAll);
        assert_eq!(all.len(), 1, "{all:?}");
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set("NOODOOSVS".into()), Place::BeforeAll), [""; 0]);
    }

    /// The directives whose pages docs/dialects/compatibility/README.md cites: what each does here, or why it is refused.
    #[test]
    fn micro_focus_directive_pages() {
        let mf = |line: &str| refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::BeforeAll);
        let set = |line: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
            assert_eq!(s.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{line}");
            s
        };
        let refused = |line: &str, why: &str| {
            let all = mf(line);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {line}")) && all[0].contains(why), "{line}: {all:?}");
        };
        // HRCDRHCDIR1E: ASSIGN-PRINTER with its empty value or the name of a file; its default changes nothing.
        refused("ASSIGN-PRINTER", "as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)");
        // The name keeps its case, and may have a path and an extension; the last of the forms counts.
        let file = |line: &str| {
            let s = set(line);
            (s.names_printer_files, s.printer_file)
        };
        for (line, name) in [
            ("ASSIGN-PRINTER\"Out.prt\"", "Out.prt"),
            ("ASSIGN-PRINTER(Out.prt)", "Out.prt"),
            ("assignprinter \"/var/spool/My File(1).prt\"", "/var/spool/My File(1).prt"),
            ("ASSIGN-PRINTER() ASSIGN-PRINTER\"b\"", "b"),
            ("ASSIGN-PRINTER\"a\" PRINT-EXT\"PRN\" ASSIGN-PRINTER\"b\"", "b"),
        ] {
            assert_eq!(file(line), (false, Some(name.to_string())), "{line}");
        }
        assert_eq!(file("ASSIGN-PRINTER\"a\" ASSIGN-PRINTER()"), (true, None));
        assert_eq!(file("ASSIGN-PRINTER\"a\" NOASSIGN-PRINTER"), (false, None));
        assert!(!set("NOASSIGN-PRINTER").names_printer_files && !set("ASSIGN-PRINTER() NOASSIGN-PRINTER").names_printer_files);
        assert!(set("ASSIGN-PRINTER()").names_printer_files && set("ASSIGN-PRINTER\"\"").names_printer_files && set("assignprinter ()").names_printer_files);
        // HRCDRHCDIR58: PRINT-EXT, whose value keeps its case; NOPRINT-EXT is the default.
        let extension = |line: &str| set(line).print_extension;
        assert_eq!((extension("PRINT-EXT\"Lst\"").as_deref(), extension("PRINT-EXT(PRN)").as_deref()), (Some("Lst"), Some("PRN")));
        assert_eq!((extension("PRINT-EXT\"Lst\" NOPRINT-EXT"), extension("NOPRINT-EXT")), (None, None));
        refused("ASSIGN-PRINTER(\"\")", "as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)");
        refused("ASSIGN-PRINTER(\" \")", "as a parameter in parentheses cannot have spaces (HHBUCHCOMP08");
        refused("ASSIGN-PRINTER\" \"", "as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)");
        for none in ["PRINT-EXT\"\"", "PRINT-EXT\" \"", "PRINT-EXT(\"\")"] {
            refused(none, "as its value is an extension (HRCDRHCDIR58)");
        }
        // Both pages: "$SET: Any", so also between programs and in one.
        for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
            assert_eq!(s.apply(&Line::Set("ASSIGN-PRINTER() PRINT-EXT\"PRN\"".into()), place), [""; 0], "{place:?}");
            assert!(s.names_printer_files && s.print_extension.as_deref() == Some("PRN"), "{place:?}");
        }
        // The spelling by version: `()` in all, `""` from 2.3 Update 1 on (HRCDRHCDIR1E of 2.1 to 12.0; cyadir).
        let given = |syntax: &str, line: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let all = s.apply(&Line::Set(line.into()), Place::BeforeAll);
            (all, s.names_printer_files)
        };
        for syntax in ["MF:OC-4.1", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:NE-5.1", "MF:VC-2.1", "MF:VC-2.3"] {
            assert_eq!(given(syntax, "ASSIGN-PRINTER()"), (vec![], true), "{syntax}");
            let why = format!("not supported: the option ASSIGN-PRINTER\"\", {}", why("assign-printer-quotes-came-with-2.3-u1"));
            assert_eq!(given(syntax, "ASSIGN-PRINTER\"\""), (vec![why], false), "{syntax}");
        }
        for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-11.0", "MF:VC-12.0", "MF"] {
            for line in ["ASSIGN-PRINTER()", "ASSIGN-PRINTER\"\""] {
                assert_eq!(given(syntax, line), (vec![], true), "{syntax} {line}");
            }
        }
        // HRCDRHCDIR37: FILETYPE, of which only the default and "21", the files of RM/COBOL, are taken; neither its "11", the mainframe
        // print files, nor ASSIGN-PRINTER (HRCDRHCDIR1E) tell which files FDCLEAR"3" clears.
        for other in ["FILETYPE\"11\"", "FILETYPE\"3\"", "FILETYPE\"8\"", "FILETYPE\"021\"", "FILETYPE\"22\""] {
            refused(other, "as files are not written in other formats than the default here (HRCDRHCDIR37)");
        }
        assert_eq!(mf("FILETYPE\"0\""), [""; 0]);
        refused("FDCLEAR\"3\"", "which files are print files");
        // HRCDRHCDIR2O: DG has no parameter; what it changes (HRLHLHDDGI01) is not done here.
        refused("DG", "Data General Interactive COBOL 1.3");
        refused("DG\"1\"", "as it has no parameter (HRCDRHCDIR2O)");
        assert_eq!(mf("NODG"), [""; 0]);
        // HRCDRHCDIR64: SPZERO, not a default, and NOSPZERO; "$SET: Any", so also in a program and between programs,
        // where each statement after it has the setting (see `spzero_*` in micro_focus.rs of cobaltite-interp).
        assert!(set("SPZERO").spaces_zero && !set("SPZERO NOSPZERO").spaces_zero && !set("NOSPZERO").spaces_zero);
        assert!(!Settings::new(Rules::of(Dialect::MicroFocus)).spaces_zero);
        for place in [Place::InProgram, Place::BetweenPrograms] {
            // OLDNEXTSENTENCE as well (HRCDRHCDIR4Q), see `Program::settings_at` of cobaltite-semantics.
            for line in ["SPZERO", "NOSPZERO", "SPZERO NOSPZERO", "OLDNEXTSENTENCE", "NOOLDNEXTSENTENCE", "OLD-NEXT-SENTENCE"] {
                assert_eq!(refusals(Dialect::MicroFocus, Line::Set(line.into()), place), [""; 0], "{line} {place:?}");
            }
        }
        // cgrmsc of Server Express 4.0 SP2: RM does not set SPZERO (DG/UX changes.html: that setting "has been
        // overridden"); every DIALECT sets NOSPZERO (HRCDRHCDIRB0 to BC, GUID-890698BF).
        assert!(!set("RM").spaces_zero && !set("RM\"ANSI\"").spaces_zero && set("SPZERO RM").spaces_zero);
        assert!(!set("SPZERO DIALECT\"MF\"").spaces_zero);
        // HRCDRHCDIR73: the page of TRUNC has neither ACU nor CHECKDIV"ILZERO", which only the notes and the page (Z6vC1BSsRIsd7rmAXRBZ4A) of
        // 12.0 tell; TRUNC"ACU" is what DIALECT"ACU" sets (GUID-04C1CFF2).
        let acu = set("TRUNC\"ACU\"");
        assert_eq!(acu.rules.run.cuts_comp_5_moves, Some(true));
        refused("CHECKDIV\"ILZERO\"", "for JVM COBOL only (Z6vC1BSsRIsd7rmAXRBZ4A)");
        refused("TRUNC\"XYZ\"", "");
        // HRCDRHCDIR7E: XOPEN, at its levels 3 and 4 and without one, sets RTNCODE-SIZE"4" at once.
        for line in ["XOPEN", "XOPEN\"3\"", "XOPEN\"4\"", "RTNCODE-SIZE\"2\" XOPEN"] {
            assert_eq!(set(line).rules.run.return_code, Some(crate::ReturnCode::Integer9), "{line}");
        }
        assert_eq!(set("XOPEN RTNCODE-SIZE\"2\"").rules.run.return_code, Some(crate::ReturnCode::Binary4));
        assert_eq!(set("NOXOPEN").rules.run.return_code, Settings::new(Rules::of(Dialect::MicroFocus)).rules.run.return_code);
        refused("XOPEN\"5\"", "as its level is 3 or 4 (HRCDRHCDIR7E)");
        // HRCDRHCDIR8B: the byte order of national items, which are refused for Micro Focus.
        assert_eq!(mf("UNICODE\"PORTABLE\" UNICODE\"NATIVE\""), [""; 0]);
        refused("UNICODE\"UTF8\"", "");
        // HRLHLHDPF602: the item of RETURNING in a header has the storage of that of the CALL, only told by Micro Focus.
        for (dialect, passes) in [(Dialect::MicroFocus, true), (Dialect::Ibm, false), (Dialect::GnuCobol, false), (Dialect::Fujitsu, false)] {
            assert_eq!(Settings::new(Rules::of(dialect)).passes_returning, passes);
        }
        // HRCDRHCDIR6V: SWITCH-TYPE"1", the default, gives each program its own switches; with "2" all share them (T0216).
        assert!(set("SWITCH-TYPE\"1\"").own_switches && !Settings::new(Rules::of(Dialect::Ibm)).own_switches);
        let iso = set("SWITCH-TYPE\"2\"");
        assert!(iso.iso_switches && !iso.own_switches);
        assert!(set("SWITCH-TYPE\"2\" SWITCH-TYPE\"1\"").own_switches && !set("SWITCH-TYPE\"2\" SWITCH-TYPE\"1\"").iso_switches);
        // The NO forms (HRCDRHCDIR16, 1L, 3U, 5B, 5C, 5Q, 6Y): on by default, off by their NO forms.
        let flags = set("NOALTER NOBWZSTAR NOIOCONV NOQUAL NOQUALPROC NOTERMPAGE").flags;
        assert!(!flags.alter && !flags.bwz_star && !flags.io_conv && !flags.qual && !flags.qual_proc && !flags.term_page && flags.rewrite_ls);
        assert_eq!(set("NOALTER ALTER").flags, Flags::default());
        let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
        assert_eq!(s.apply(&Line::Set("NOREWRITE-LS".into()), Place::Outside), [""; 0]);
        assert!(!s.flags.rewrite_ls);
        refused("NOREWRITE-LS", "as its page does not let it be in $SET (HRCDRHCDIR5Q)");
        refused("NOCOBOLDIR", "as its page does not let it be in $SET (HRCDRHCDIR1Y)");
        for (line, why) in [
            ("NOCANCEL", "reserved for the internal use of Micro Focus, in source code which Micro Focus provides (HRCDRHCDIRCF)"),
            ("NOCSI", "(HRCDRHCDIR2A, 32, 8P)"),
            ("NOFASTSORT", "(HRCDRHCDIR2A, 32, 8P)"),
            ("NOFCD3", "(HRCDRHCDIR2A, 32, 8P)"),
        ] {
            refused(line, why);
        }
        // HRCDRHCDIR1Q, 26: what these NO forms do is done here already; 2N is below.
        set("NOCANCELLBR NODETECT-LOCK NOCONVSPACE");
        // HRCDRHCDIR8Q: FLAGMIG gives warnings only.
        assert_eq!(mf("FLAGMIG NOFLAGMIG"), [""; 0]);
        // HRCDRHCDIR94: PROGID-COMMENT, a comment entry after the program name, which the grammar does.
        assert_eq!(mf("PROGID-COMMENT NOPROGID-COMMENT"), [""; 0]);
        refused("PROGID-COMMENT\"1\"", "");
    }

    /// The values which the audits of the directives of Micro Focus (T0198, T0199) found refused for no reason that
    /// holds, and the reasons which named no page (T0204).
    #[test]
    fn micro_focus_directives_of_the_audits_t0204() {
        let mf = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        let not = |text: &str, why: &str| vec![format!("not supported: the option {text}, {why}")];
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        // GUID-757FB533: INITIAL"1" is the default; with INIT-BY-TYPE it is an error of the syntax checker, in either order.
        assert!(set(Dialect::MicroFocus, "INITIAL\"1\"").initial_given);
        let pair = "with INIT-BY-TYPE, as its page makes the two together an error (GUID-757FB533)";
        assert_eq!(mf("INIT-BY-TYPE INITIAL\"1\""), not("INITIAL\"1\"", pair));
        let pair = "with INITIAL, as the page of INITIAL makes the two together an error (GUID-757FB533)";
        assert_eq!(mf("INITIAL\"1\" INIT-BY-TYPE"), not("INIT-BY-TYPE", pair));
        assert_eq!(mf("INITIAL"), ["not supported: the option INITIAL"]);
        // HRCDRHCDIR6Q: SSRANGE"3" lets a reference modification have the length 0 at run time, as SSRANGE(ZLEN).
        assert!(set(Dialect::MicroFocus, "SSRANGE\"3\"").allows_empty_parts);
        // HRCDRHCDIR1H, HRCDRHCDIR1I, HRCDRHCDIR8E, HRCDRHCDIR6Q: BOUND and BOUNDOPT are the defaults; CHECK and SSRANGE set BOUND.
        for (given, bounds, digits) in [
            ("ADV", true, true),
            ("NOBOUND", false, true),
            ("NOBOUND NOBOUNDOPT", false, false),
            ("NOBOUND BOUND", true, true),
            ("NOBOUNDOPT BOUNDOPT", true, true),
            ("NOCHECK", false, true),
            ("NOCHECK CHECK", true, true),
            ("NOBOUND SSRANGE", true, true),
            ("NOBOUND SSRANGE\"3\"", true, true),
            ("NOBOUND NOSSRANGE", false, true),
            ("DIALECT\"ENTCOBOL\"", false, true),
            ("DIALECT\"ENTCOBOL\" BOUND", true, true),
        ] {
            let s = set(Dialect::MicroFocus, given);
            assert_eq!((s.checks_bounds, s.cuts_subscripts), (bounds, digits), "{given}");
        }
        for other in ["SSRANGE", "SSRANGE\"1\"", "SSRANGE\"2\"", "NOSSRANGE", "SSRANGE\"3\" SSRANGE\"2\"", "SSRANGE\"3\" NOSSRANGE"] {
            assert!(!set(Dialect::MicroFocus, other).allows_empty_parts, "{other}");
        }
        // The last one counts for the end of a part of an item of LINKAGE too; only Micro Focus lets it be behind the item.
        for (given, checks) in [("SSRANGE\"1\" SSRANGE\"2\"", true), ("SSRANGE\"2\" SSRANGE\"1\"", false), ("SSRANGE\"3\" NOSSRANGE", false), ("SSRANGE\"2\" NOBOUND", true)] {
            assert_eq!(set(Dialect::MicroFocus, given).checks_part_ends, checks, "{given}");
        }
        assert!(plain.lets_parts_leave_linkage() && !Settings::new(Rules::of(Dialect::Ibm)).lets_parts_leave_linkage());
        // HRCDRHCDIR1Z: COMP"DISPLAY", and COMP"BINARY", the default, which gives COMP back.
        assert_eq!(set(Dialect::MicroFocus, "COMP\"DISPLAY\"").rules.storage.comp, Some(crate::Comp::Display));
        assert_eq!(set(Dialect::MicroFocus, "COMP\"DISPLAY\" COMP\"BINARY\"").rules.storage.comp, Some(crate::Comp::Binary));
        assert!(set(Dialect::MicroFocus, "COMP\"BINARY\"").does_same(&plain));
        // COMP"PACKED" (T0205): signed COMP items are COMP-3, unsigned ones are refused by cobaltite-semantics.
        assert_eq!(set(Dialect::MicroFocus, "COMP\"PACKED\"").rules.storage.comp, Some(crate::Comp::Packed));
        assert_eq!(set(Dialect::MicroFocus, "COMP\"PACKED\" COMP\"BINARY\"").rules.storage.comp, Some(crate::Comp::Binary));
        // COMP"UNPACKED" (T0603): COMP items have the bytes of RM/COBOL 12, a digit a byte and a sign byte
        // (zms1742952256573, ldo1742952238637, BKCGCGRMDF; RM/COBOL User's Guide 12, Appendix C); COMP"BINARY" gives
        // the binary item back. The bytes themselves: `comp_unpacked_*` in micro_focus_defaults.rs of cobaltite-interp.
        assert_eq!(mf("COMP\"UNPACKED\""), [""; 0]);
        assert_eq!(set(Dialect::MicroFocus, "COMP\"UNPACKED\"").rules.storage.comp, Some(crate::Comp::Unpacked));
        assert_eq!(set(Dialect::MicroFocus, "COMP\"UNPACKED\" COMP\"BINARY\"").rules.storage.comp, Some(crate::Comp::Binary));
        assert!(!set(Dialect::MicroFocus, "COMP COMP\"UNPACKED\"").comp_overflow_is_undefined());
        // HRCDRHCDIR47: LITVAL-SIZE up to 4, the default; not with addresses of 8 bytes (HRLHLHPDF804).
        assert_eq!(set(Dialect::MicroFocus, "LITVAL-SIZE\"2\"").literal_value_size, Some(2));
        assert_eq!(set(Dialect::MicroFocus, "LITVAL-SIZE\"2\" LITVAL-SIZE\"4\"").literal_value_size, Some(4));
        assert_eq!(set(Dialect::MicroFocus, "TERMPAGE").literal_value_size, None);
        // "$SET: 任意", but the settings of a program are those before it here.
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set("LITVAL-SIZE\"1\"".into()), Place::BetweenPrograms), [""; 0]);
        let p64 = "with addresses of 8 bytes, as its page does not tell whether it or the system area of 8 bytes counts then (HRCDRHCDIR47, HRLHLHPDF804)";
        assert_eq!(mf("P64 LITVAL-SIZE\"3\""), not("LITVAL-SIZE\"3\"", &point("UDI038", p64)));
        assert_eq!(mf("P64 LITVAL-SIZE\"4\""), not("LITVAL-SIZE\"4\"", &point("UDI038", p64)));
        // HRCDRHCDIR2B: no symbol of PICTURE (the CURRENCY SIGN clause, UzGKIpm87v9hkZzljl_NVA), no code of the ANSI
        // code page. "92" is the backslash, the yen sign of Shift-JIS, which a cobol.dir of a user sets.
        assert_eq!(set(Dialect::MicroFocus, "CURRENCY-SIGN\"92\"").currency, Some('\\'));
        for symbol in ["57", "48", "65", "66", "67", "68", "69", "71", "76", "78", "80", "82", "83", "86", "88", "90", "122", "120", "43", "45", "44", "46", "42", "47", "59", "40", "41", "34", "61"] {
            let text = format!("CURRENCY-SIGN\"{symbol}\"");
            assert_eq!(mf(&text), not(&text, "as it is a symbol of PICTURE, which its page does not allow (HRCDRHCDIR2B, UzGKIpm87v9hkZzljl_NVA)"), "{symbol}");
        }
        // The same page: "no lower-case alphabetic characters" for some dialects; a lower-case symbol is taken as upper case.
        for lower in ["102", "104", "105", "106", "107", "109", "111", "113", "116", "117", "119", "121"] {
            let text = format!("CURRENCY-SIGN\"{lower}\"");
            let why = "as it is a lower-case letter, of which its page does not tell whether it is allowed (HRCDRHCDIR2B, UzGKIpm87v9hkZzljl_NVA)";
            assert_eq!(mf(&text), not(&text, &point("UDI015", why)), "{lower}");
        }
        for other in ["36", "92", "35", "64", "38", "70", "126"] {
            assert_eq!(mf(&format!("CURRENCY-SIGN\"{other}\"")), [""; 0], "{other}");
        }
        assert_eq!(mf("CURRENCY-SIGN\"163\""), not("CURRENCY-SIGN\"163\"", "as a code from 128 on is a character of the ANSI code page, which is not known here (HRCDRHCDIR2B)"));
        assert_eq!(mf("CURRENCY-SIGN\"32\""), not("CURRENCY-SIGN\"32\"", "as it is the space or a control character, not a character of a picture (HRCDRHCDIR2B)"));
        assert_eq!(mf("CURRENCY-SIGN\"X\""), ["not supported: the option CURRENCY-SIGN\"X\""]);
        // HRCDRHCDIR2H: DBCHECK and NODBCHECK are "Initial" (lEF4ca4sYyeWktZC6C4gow): before the first line of COBOL code.
        let late = "which is not before the first line of COBOL code (HRCDRHCDIR2H; Initial: lEF4ca4sYyeWktZC6C4gow)";
        for text in ["DBCHECK", "NODBCHECK"] {
            assert_eq!(mf(text), [""; 0], "{text}");
            for place in [Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(refusals(Dialect::MicroFocus, Line::Set(text.into()), place), not(text, late), "{text} {place:?}");
            }
        }
        // The tools of cyadir of Object COBOL 4.1: from outside the source only, up to level 12.
        let at_12 = |line: &str, place: Place| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax("MF:LEVEL-12")).apply(&Line::Set(line.into()), place);
        for tool in ["ANALYZE", "NOANALYZE", "EANIM", "GANIM", "RNIM", "XNIM", "STRUCT", "EDITOR\"MF\"", "LOGICOPT"] {
            assert_eq!(at_12(tool, Place::Outside), [""; 0], "{tool}");
            assert_eq!(at_12(tool, Place::BeforeAll), not(tool, "in the source, as its page does not let it be in $SET (cyadir of Object COBOL 4.1)"), "{tool}");
        }
        for cics in ["CICSCPY", "CICSOPT", "NOCICSOPTIMIZE"] {
            assert!(at_12(cics, Place::Outside)[0].contains("BLL cells of CICS"), "{cics}");
        }
        // Reasons with their pages.
        for (text, why) in [
            ("BS2000", "(lhdsni01 of Server Express 4.0 SP2 and Net Express 5.0, which leaves the rest to the manual of Siemens BS2000 COBOL) is not supported here (HRCDRHCDIR1K)"),
            ("SWITCH-TYPE\"3\"", "as it needs the add-on of BS2000 for the run-time system (HRCDRHCDIR6V)"),
            ("CHECKDIV\"ILZERO\"", "which the page of CHECKDIV of Visual COBOL 12.0 tells for JVM COBOL only (Z6vC1BSsRIsd7rmAXRBZ4A)"),
            ("DEFAULTBYTE\"255\"", "as its value has to be a number from 0 to 254, and 255 cannot be used (HRCDRHCDIR2L)"),
            ("TRUNCCALLNAME\"0\"", "as its value is a length of at least 1 (HRCDRHCDIR99)"),
            ("TRUNCCOPY\"7\"", "as its value is a number of characters from 8 to 255 (HRCDRHCDIR9A)"),
            ("COPYEXT\"a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s,t,u,v,w,x,y,z\"", "as it lists up to 25 extensions of up to 10 characters (HRCDRHCDIR27)"),
        ] {
            let all = mf(text);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {text}, ")) && all[0].ends_with(why), "{text}: {all:?}");
        }
    }

    /// Directives which are accepted, and whose undefined cases are refused when they happen (T0205).
    #[test]
    fn micro_focus_run_time_refusals_t0205() {
        use crate::DivisionByZero;
        let division = |text: &str| set(Dialect::MicroFocus, text).rules.run.division_by_zero;
        // Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0 (HRCDRHCDIR1U of 11.0): CHECKDIV, "ANSI" (the default) and "ISO2002"
        // go on "with an undefined result", NOCHECKDIV "the behavior is undefined"; the mainframe values give error 048,
        // ACOS the dividend.
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        assert_eq!(plain.rules.run.division_by_zero, Some(DivisionByZero::Undefined));
        for text in ["CHECKDIV", "CHECKDIV\"ANSI\"", "CHECKDIV\"ISO2002\"", "NOCHECKDIV", "CHECKDIV\"OSVS\" NOCHECKDIV"] {
            assert_eq!(division(text), Some(DivisionByZero::Undefined), "{text}");
        }
        for text in ["CHECKDIV\"COBOL370\"", "CHECKDIV\"ENTCOBOL\"", "CHECKDIV\"MVS\"", "CHECKDIV\"OS390\"", "CHECKDIV\"OSVS\"", "CHECKDIV\"VSC2\""] {
            assert_eq!(division(text), Some(DivisionByZero::Error), "{text}");
        }
        assert_eq!(division("CHECKDIV\"ACOS\""), Some(DivisionByZero::Dividend));
        // HRCDRHCDIR6W: SYMBSTART"1" (the default), "0" or another integer, "the number to use" (cyadir of Object
        // COBOL 4.1 the same); "$SET: 最初の行".
        let mf = |text: &str, place: Place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        assert_eq!(plain.symbol_start, 1);
        assert_eq!((set(Dialect::MicroFocus, "SYMBSTART\"0\"").symbol_start, set(Dialect::MicroFocus, "SYMBSTART\"0\" SYMBSTART\"1\"").symbol_start), (0, 1));
        assert!(mf("SYMBSTART\"0\"", Place::InProgram)[0].starts_with("not supported: the option SYMBSTART\"0\", which is not before"));
        assert_eq!((set(Dialect::MicroFocus, "SYMBSTART\"2\"").symbol_start, set(Dialect::MicroFocus, "SYMBSTART\"255\"").symbol_start), (2, 255));
        assert_eq!(mf("SYMBSTART\"256\"", Place::BeforeAll), [format!("not supported: the option SYMBSTART\"256\", {SYMBSTART_ABOVE_255}")]);
        // HRCDRHCDIR51: PARAMCOUNTCHECK is the default; with NOPARAMCOUNTCHECK cobaltite-interp refuses a call with fewer
        // arguments and a main program with a LINKAGE SECTION when they happen.
        assert!(plain.checks_parameter_count);
        assert!(!set(Dialect::MicroFocus, "NOPARAMCOUNTCHECK").checks_parameter_count);
        assert!(set(Dialect::MicroFocus, "NOPARAMCOUNTCHECK PARAMCOUNTCHECK").checks_parameter_count);
        // HRCDRHCDIRC9: PRESERVECASE (the default) or NOPRESERVECASE, "$SET: どこでも可": also between programs.
        assert!(plain.preserves_case && !set(Dialect::MicroFocus, "NOPRESERVECASE").preserves_case);
        assert!(set(Dialect::MicroFocus, "NOPRESERVECASE PRESERVECASE").preserves_case);
        assert_eq!(mf("NOPRESERVECASE", Place::BetweenPrograms), [""; 0]);
        // HRCDRHCDIR47: LITVAL-SIZE also in a program ("$SET: 任意").
        assert_eq!(mf("LITVAL-SIZE\"2\"", Place::InProgram), [""; 0]);
        assert_eq!(mf("LITVAL-SIZE\"2\"", Place::BetweenPrograms), [""; 0]);
    }

    /// Directives whose pages of Visual COBOL 11.0 have "$SET: 任意" or "どこでも可": within a program they count for what is compiled after
    /// them (HHBUCHCOMP08 of Enterprise Developer 2.3), which the cases MDR-465 to MDR-504 run, or are refused with the page.
    #[test]
    fn micro_focus_directives_anywhere_hrcdrhcdir0x_hhbuchcomp08() {
        let mf = |text: &str, place: Place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        for text in [
            "EXITPROGRAM\"GOBACK\"", "RESTRICT-GOTO", "DECLARE\"1\"", "NOBWZSTAR", "NOIOCONV", "NOQUAL", "NOQUALPROC", "RETRYLOCK", "OLDBLANKLINE", "OLDNEXTSENTENCE", "AREACHECK", "RDW",
            "DBCSSOSI", "HOST-NUMCOMPARE", "HOST-NUMMOVE", "NOPRESERVECASE", "INTDATE\"LILIAN\"", "LITVAL-SIZE\"2\"", "PROTOTYPE\"STRICT\"", "SWITCH-TYPE\"2\"", "NOKEYCHECK",
        ] {
            for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(mf(text, place), [""; 0], "{text} {place:?}");
            }
        }
        for (text, page) in [
            ("NOCASE", "HRCDRHCDIR1R"), ("CASE", "HRCDRHCDIR1R"), ("FLAG\"ANS85\"", "HRCDRHCDIR39"), ("FLAGAS\"S\"", "HRCDRHCDIR3A"), ("SAA", "HRCDRHCDIR97"), ("P64", "HRCDRHCDIR92"),
            ("OOCTRL\"+W\"", "HRCDRHCDIR4U"),
        ] {
            let late = mf(text, Place::InProgram);
            let is_told = late.iter().any(|l| l.ends_with(&format!("which is not before a program: its page lets it be in any $SET ({page}), but only one before a program is done here")));
            // One of CASE and NOCASE is the default.
            assert!(is_told || text.ends_with("CASE") && late.is_empty(), "{text}: {late:?}");
        }
    }

    /// The run-time directives of Micro Focus of T0216, each taken with what its page defines, and refused where it
    /// happens for what the page leaves open (cobaltite-interp, cobaltite-runtime).
    #[test]
    fn micro_focus_run_time_directives_t0216() {
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        let mf = |text: &str, place: Place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        // HRCDRHCDIR1Z: NOCOMP is the default; COMP without a value counts while COMP items are binary ("COMP は無効" with
        // COMP"DISPLAY", "PACKED", "UNPACKED"); "$SET: 最初の行".
        assert!(!plain.comp_overflow_undefined && !plain.comp_overflow_is_undefined());
        assert!(set(Dialect::MicroFocus, "COMP").comp_overflow_is_undefined());
        assert!(set(Dialect::MicroFocus, "COMP COMP\"BINARY\"").comp_overflow_is_undefined());
        assert!(!set(Dialect::MicroFocus, "COMP NOCOMP").comp_overflow_undefined);
        assert!(!set(Dialect::MicroFocus, "COMP COMP\"PACKED\"").comp_overflow_is_undefined());
        assert!(!set(Dialect::MicroFocus, "COMP\"DISPLAY\" COMP").comp_overflow_is_undefined());
        assert!(mf("COMP", Place::InProgram)[0].starts_with("not supported: the option COMP, which is not before"));
        // HRCDRHCDIR3Z: KEYCHECK is the default; "$SET: 任意", so also between programs.
        assert!(plain.checks_keys && !set(Dialect::MicroFocus, "NOKEYCHECK").checks_keys);
        assert!(set(Dialect::MicroFocus, "NOKEYCHECK KEYCHECK").checks_keys);
        // HRCDRHCDIR1F and HRCDRHCDIR36: AUTOLOCK, and FILESHARE, which is AUTOLOCK and WRITELOCK, share the files.
        assert!(!plain.shares_files && !set(Dialect::MicroFocus, "WRITELOCK").shares_files);
        assert!(set(Dialect::MicroFocus, "AUTOLOCK").shares_files && set(Dialect::MicroFocus, "FILESHARE").shares_files);
        assert!(!set(Dialect::MicroFocus, "AUTOLOCK NOAUTOLOCK").shares_files && !set(Dialect::MicroFocus, "FILESHARE NOFILESHARE").shares_files);
        // HRCDRHCDIR7C, HRCDRHCDIR36, HRCDRHCDIR2N and HRCDRHCDIR5P: the locks for records.
        let locks = |text: &str| {
            let s = set(Dialect::MicroFocus, text);
            (s.write_locks, s.detects_locks, s.retries_locks)
        };
        assert_eq!((plain.write_locks, plain.detects_locks, plain.retries_locks), (false, true, false));
        assert_eq!((locks("WRITELOCK"), locks("FILESHARE"), locks("AUTOLOCK")), ((true, true, false), (true, true, false), (false, true, false)));
        assert_eq!((locks("WRITELOCK NOWRITELOCK"), locks("WRITELOCK NOFILESHARE")), ((false, true, false), (false, true, false)));
        assert_eq!((locks("NODETECTLOCK"), locks("RETRYLOCK"), locks("RETRYLOCK NORETRYLOCK")), ((false, false, false), (false, true, true), (false, true, false)));
        assert_eq!((locks("RM\"ANSI\"").2, locks("RM\"ANSI\" NORM").2), (true, false));
        // For which files, by FILE STATUS and a USE which names the file: HRCDRHCDIR5P of 2.3 Update 1 and later, and the page before that.
        let repeats = |syntax: &str, text: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            assert_eq!(s.apply(&Line::Set(text.into()), Place::BeforeAll), [""; 0], "{syntax} {text}");
            [(false, false), (false, true), (true, false), (true, true)].map(|(status, declared)| s.repeats_reads(status, declared))
        };
        for syntax in ["MF", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-12.0"] {
            assert_eq!((repeats(syntax, "RETRYLOCK"), repeats(syntax, "RM\"ANSI\"")), ([true; 4], [true, true, true, false]), "{syntax}");
        }
        for syntax in ["MF:SX-5.0", "MF:LEVEL-15", "MF:LEVEL-16", "MF:LEVEL-17", "MF:VC-2.1", "MF:VC-2.2-U2", "MF:VC-2.3"] {
            assert_eq!((repeats(syntax, "RETRYLOCK"), repeats(syntax, "RM\"ANSI\"")), ([false, false, true, false], [false, false, true, false]), "{syntax}");
        }
        assert_eq!(repeats("MF", "NORETRYLOCK"), [false; 4]);
        assert_eq!(mf("NOKEYCHECK", Place::BetweenPrograms), [""; 0]);
        // HRCDRHCDIR3N (Visual COBOL 2.3 Update 2): IDXFORMAT is taken with any format, also in a program without
        // indexed files; the OPEN of an indexed file with one other than 0 and 8 is refused by cobaltite-ir. A given "0"
        // is kept, as it wins over the file handler configuration file (HRFLRHEXFH15); "$SET: 任意".
        assert_eq!(plain.index_format, None);
        for (text, format) in [("IDXFORMAT\"0\"", 0), ("IDXFORMAT\"3\"", 3), ("IDXFORMAT\"8\"", 8), ("IDXFORMAT\"21\"", 21), ("IDXFORMAT\"255\"", 255)] {
            assert_eq!(set(Dialect::MicroFocus, text).index_format, Some(format), "{text}");
            assert_eq!(mf(text, Place::BetweenPrograms), [""; 0], "{text}");
        }
        assert_eq!(set(Dialect::MicroFocus, "IDXFORMAT\"3\" IDXFORMAT\"0\"").index_format, Some(0));
        // In a program it is for the SELECT clauses after it.
        assert_eq!(mf("IDXFORMAT\"3\"", Place::InProgram), [""; 0]);
        // HRCDRHCDIR6V: SWITCH-TYPE"2", the switches of ISO 2002, shared by the run unit; "$SET: 任意".
        assert!(plain.own_switches && !plain.iso_switches);
        let iso = set(Dialect::MicroFocus, "SWITCH-TYPE\"2\"");
        assert!(iso.iso_switches && !iso.own_switches);
        assert_eq!(mf("SWITCH-TYPE\"2\"", Place::BetweenPrograms), [""; 0]);
        assert!(mf("SWITCH-TYPE\"3\"", Place::BeforeAll)[0].ends_with("(HRCDRHCDIR6V)"));
        // HRCDRHCDIR6S: STICKY-LINKAGE"2" keeps all links; "1" and NOSTICKY-LINKAGE give it up; "$SET: 最初の行".
        let sticky = set(Dialect::MicroFocus, "STICKY-LINKAGE\"2\"");
        assert_eq!((sticky.keeps_links, sticky.keeps_all_links), (Some(true), true));
        let one = set(Dialect::MicroFocus, "STICKY-LINKAGE\"2\" STICKY-LINKAGE\"1\"");
        assert_eq!((one.keeps_links, one.keeps_all_links), (Some(true), false));
        let none = set(Dialect::MicroFocus, "STICKY-LINKAGE\"2\" NOSTICKY-LINKAGE");
        assert_eq!((none.keeps_links, none.keeps_all_links), (Some(false), false));
        assert!(mf("STICKY-LINKAGE\"2\"", Place::InProgram)[0].starts_with("not supported: the option STICKY-LINKAGE\"2\", which is not before"));
    }

    /// The directives of T0216's successor, T0217. RWHARDPAGE (HRCDRHCDIR5T): a form feed after the last line of a page
    /// of a report, off by default. The Initial directives, whose pages have "$SET: 最初の行" or "初期" (HRCDRHCDIR0X:
    /// only in a $SET before the first line of COBOL code), are refused after it also where they change nothing: their
    /// default (TERMPAGE, HRCDRHCDIR6Y; TRUNC"ANSI", HRCDRHCDIR73), their NO form (NOALTER, HRCDRHCDIR16) and their
    /// hyphenated names (NO-SOURCETABSTOP, HRCDRHCDIRCE). Those with "$SET: 任意" stay allowed anywhere (KEYCHECK,
    /// HRCDRHCDIR3Z).
    #[test]
    fn micro_focus_late_initial_directives_t0217() {
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        let mf = |text: &str, place: Place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        assert!(!plain.flags.rw_hard_page && set(Dialect::MicroFocus, "RWHARDPAGE").flags.rw_hard_page);
        assert!(!set(Dialect::MicroFocus, "RWHARDPAGE NORWHARDPAGE").flags.rw_hard_page);
        assert_eq!(mf("RWHARDPAGE NORWHARDPAGE", Place::BeforeAll), [""; 0]);
        for (text, page) in [
            ("TERMPAGE", "HRCDRHCDIR6Y"),
            ("TRUNC\"ANSI\"", "HRCDRHCDIR73"),
            ("ALTER", "HRCDRHCDIR16"),
            ("NOALTER", "HRCDRHCDIR16"),
            ("MF", "HRCDRHCDIR4E"),
            ("MF\"24\"", "HRCDRHCDIR4E"),
            ("MFLEVEL\"12\"", "HRCDRHCDIR4E"),
            ("LANGLEVEL\"12\"", "HRCDRHCDIR4E"),
            ("NOMF", "HRCDRHCDIR4E"),
            ("NORWHARDPAGE", "HRCDRHCDIR5T"),
            ("NO-SOURCETABSTOP", "HRCDRHCDIRCE"),
            ("CHARSET\"ASCII\"", "HRCDRHCDIR1T"),
            ("BELL", "HRCDRHCDIR1G"),
            ("NOREENTRANT", "HRCDRHCDIR5I"),
            ("IDENTIFIERLEN\"30\"", "GUID-E0DE015B"),
        ] {
            assert_eq!(mf(text, Place::BeforeAll), [""; 0], "{text}");
            // Each page in its own words.
            let word = if matches!(page, "HRCDRHCDIR1G" | "HRCDRHCDIR5I") { "初期" } else { "最初の行" };
            let expected = format!(
                "not supported: the option {text}, which is not before the first line of COBOL code ({page}: \"$SET: {word}\", Initial, HRCDRHCDIR0X)"
            );
            for place in [Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(mf(text, place), [expected.clone()], "{text} {place:?}");
            }
        }
        assert_eq!(mf("NOKEYCHECK KEYCHECK", Place::BetweenPrograms), [""; 0]);
        assert_eq!(mf("KEYCHECK", Place::InProgram), [""; 0]);
        // At the default MF (VC-12.0): 28 directives have "初期", the others "最初の行" when they have a place, and 23 cannot be
        // in $SET (27 "初期" at VC-11.0, as SYNC came with 12.0).
        let of = |release: &str, is: fn(InSource) -> bool| -> Vec<&str> {
            let rules = Rules::of(Dialect::MicroFocus).with_syntax(&format!("MF:{release}"));
            let mut all: Vec<&str> = directive_files::micro_focus().names().filter(|n| is(in_source_of(n, &[], false, &rules))).collect();
            all.sort();
            all
        };
        assert_eq!(of("VC-12.0", |p| matches!(p, InSource::Initial(_))), ["AUTOLOCK", "BELL", "CALL-RECOVERY", "CALLMCS", "CHECKDIV", "COLLECTION", "COMP5-BYTE-ORDER", "COMS85", "DATAMAP", "DB2", "DIALECT", "DISPSIGN", "EBC-COL-SEQ", "FASTINIT", "GNTLITLINKSTD", "HOSTSIGNS", "IBMCOMP", "ILSMARTRESTRICT", "ILSTRINGLOAD", "JVMDECIMAL", "NATIONAL", "NLS-CURRENCY-LENGTH", "NUMPROC", "RECMODE", "REENTRANT", "RTNCODE-TYPE", "SYNC", "TRUNCALLNAME"]);
        assert_eq!(of("VC-11.0", |p| matches!(p, InSource::Initial(_))).len(), 27);
        assert_eq!(of("VC-12.0", |p| matches!(p, InSource::FirstLine(_))).len(), 163);
        assert_eq!(of("VC-12.0", |p| matches!(p, InSource::Never(_))).len(), 23);
    }

    /// A directive whose page lets it be only before the first line of code, with the word and the page.
    const FIRST: [(&str, &str, &str); 52] = [
            ("ACU", "最初の行", "GUID-338E190E"), ("ACUOPT", "最初の行", "GUID-3597A3CB"), ("ACUSYNC", "最初の行", "GUID-363C40C7"),
            ("ACUUNDERSCORE", "最初の行", "GUID-EBF6F038"), ("CALLMCS", "初期", "HRCDRHCDIR1O"), ("CHECKREFMOD", "最初の行", "GUID-874F9C72"),
            ("COLLECTION", "初期", "GUID-05F16B25"), ("COMMAND-LINE-LINKAGE", "最初の行", "GUID-5C6BEF2F"), ("COMP1", "最初の行", "GUID-45C29E5B"),
            ("COMP2", "最初の行", "GUID-01D331BD"), ("COMP5-BYTE-ORDER", "初期", "HRCDRHCDIRCD"), ("COMS85", "初期", "HRCDRHCDIR22"),
            ("COPYSEARCH", "最初の行", "GUID-FBE3DF53"), ("DISPLAYAT", "最初の行", "GUID-3EEF8A6D"), ("DPC-IN-DATA", "最初の行", "GUID-CBAA6E54"),
            ("EBC-COL-SEQ", "初期", "GUID-AFB39961"), ("FASTINIT", "初期", "GUID-4ADDAE29"), ("GNTLITLINKSTD", "初期", "GUID-941DC9BB"),
            ("HOSTRW", "最初の行", "GUID-AD0BD38F"), ("HOSTSIGNS", "初期", "HRCDRHCDIR3K"), ("ILCLR", "最初の行", "GUID-31B345A6"),
            ("ILCUTPREFIX", "最初の行", "GUID-C3288F92"), ("ILOPTIMIZEDATA", "最初の行", "GUID-E7281B1E"),
            ("ILSMARTLINKAGE", "最初の行", "GUID-220FB407"), ("ILSMARTRESTRICT", "初期", "GUID-29164C36"),
            ("ILSMARTSERIAL", "最初の行", "GUID-6D647352"), ("ILSTRINGLOAD", "初期", "GUID-9EC23537"),
            ("INIT-BY-TYPE", "最初の行", "GUID-FC6FFD2F"), ("INITIAL", "最初の行", "GUID-757FB533"), ("INITPTR", "最初の行", "GUID-71314EC2"),
            ("JAVA-CALLABLE", "最初の行", "GUID-33E808B1"), ("JAVAGENPROGS", "最初の行", "GUID-3AE8EA6C"),
            ("JAVAGENSTRG", "最初の行", "GUID-5CF2C49C"), ("JAVAOUTPUTPATH", "最初の行", "GUID-800119FA"),
            ("JAVAPACKAGENAME", "最初の行", "GUID-9068EB4A"), ("JVMCLASSPATH", "最初の行", "GUID-1DEEB8CC"),
            ("JVMDECIMAL", "初期", "GUID-49876D96"), ("JVMTARGET", "最初の行", "GUID-8161C854"),
            ("MAINFRAME-FLOATING-POINT", "最初の行", "GUID-1A961A27"), ("MANAGED-FNC-PARAM-BY", "最初の行", "GUID-3D585817"),
            ("METHODDEFAULT", "最初の行", "GUID-DEF6AB39"), ("NATIONAL", "初期", "GUID-485FD903"),
            ("NLS-CURRENCY-LENGTH", "初期", "GUID-6508FD4C"), ("NUMPROC", "初期", "GUID-BF6AE898"),
            ("RMFILEERRORS", "最初の行", "GUID-E8684D0C"), ("RTNCODE-TYPE", "初期", "GUID-A34A0AD2"),
            ("RUNTIME-ENCODING", "最初の行", "GUID-12D27CD2"), ("SIGNDISCARD", "最初の行", "GUID-FC4EC52A"),
            ("SORTTYPE", "最初の行", "GUID-F509BF2B"), ("SYNC", "初期", "ucu1742953136427"), ("TRUNCALLNAME", "初期", "HRCDRHCDIR99"),
            ("XMLPARSE", "最初の行", "GUID-958A71F1"),
    ];

    /// A directive whose page does not let it be in `$SET`, with the page.
    const NEVER: [(&str, &str); 23] = [
            ("COBIDY", "HRCDRHCDIR1X"), ("CONFIRM", "HRCDRHCDIR23"), ("COPYLBR", "HRCDRHCDIR28"), ("DATE", "HRCDRHCDIR2G"),
            ("DOTNET", "HRCDRHCDIRCR"), ("ECHOALL", "HRCDRHCDIR2V"), ("ERRLIST", "HRCDRHCDIR2Y"), ("FCD3", "HRCDRHCDIR8P"),
            ("FLAGSINEDIT", "HRCDRHCDIR3D"), ("IDYSRCPATH", "HRCDRHCDIRCB"), ("ILGEN", "HRCDRHCDIRBL"),
            ("ILINCREMENTALBUILD", "GUID-26225580"), ("INT", "HRCDRHCDIR3R"), ("JVMGEN", "GUID-A042F670"),
            ("LNKALIGN", "HRCDRHCDIR48"), ("PREPLIST", "HRCDRHCDIR55"), ("PROFILE", "HRCDRHCDIR59"), ("REFNO", "HRCDRHCDIR5K"),
            ("TIME", "HRCDRHCDIR70"), ("VERBOSE", "HRCDRHCDIR75"), ("WB", "HRCDRHCDIR78"), ("WB2", "HRCDRHCDIR79"),
            ("WB3", "HRCDRHCDIR7A"),
    ];

    /// The forms of a directive which are tried: those which the table names, and it alone, with NO, "1", "x" and what a function reads.
    fn forms_of(name: &str) -> Vec<String> {
        let table = directive_files::micro_focus();
        let bare = name.replace('-', "");
        let of_table = table.forms_and_defaults().into_iter().filter_map(|f| {
            let rest = f.strip_prefix(&format!("NO{bare}")).map(|r| format!("NO{name}{r}")).or_else(|| f.strip_prefix(&bare).map(|r| format!("{name}{r}")))?;
            (rest == name || rest == format!("NO{name}") || rest.starts_with(&format!("{name}\""))).then_some(rest)
        });
        let more = [name.to_string(), format!("NO{name}"), format!("{name}\"1\""), format!("{name}\"x\""), format!("{name}\"1 7\""), format!("{name}\"REFERENCE\"")];
        of_table.chain(more).collect::<std::collections::BTreeSet<_>>().into_iter().collect()
    }

    /// The settings of a release, and those after a directive at a place, or `None` if it is refused there.
    fn at_release(release: &str, text: &str, place: Place) -> (Settings, Option<Settings>) {
        let plain = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(&format!("MF:{release}")));
        let mut s = plain.clone();
        let is_taken = s.apply(&Line::Set(text.into()), place).is_empty();
        (plain, is_taken.then_some(s))
    }

    /// Each form which is taken before the first line of code is refused behind it, between two programs too and also where it changes
    /// nothing, with the page of the directive and its word (HRCDRHCDIR0X, HHBUCHCOMP08 of Enterprise Developer 2.3), at each release
    /// from which the entry holds. In no release before that it is told so (SYNC, ucu1742953136427; JVMTARGET, GUID-8161C854).
    #[test]
    fn micro_focus_first_line_directives_behind_the_first_line_hrcdrhcdir0x() {
        let mut taken = std::collections::BTreeSet::new();
        for release in releases::micro_focus().versions() {
            for (name, word, page) in FIRST {
                let since = match name {
                    "SYNC" => "VC-12.0",
                    "ILSTRINGLOAD" | "JAVAGENPROGS" | "JAVAGENSTRG" | "JAVAOUTPUTPATH" | "JAVAPACKAGENAME" | "JVMCLASSPATH" | "JVMTARGET" => "VC-11.0",
                    "NLS-CURRENCY-LENGTH" => "VC-2.3",
                    _ => "LEVEL-1",
                };
                let holds = releases::micro_focus().versions().iter().position(|r| *r == since) <= releases::micro_focus().versions().iter().position(|r| r == release);
                for text in forms_of(name) {
                    if at_release(release, &text, Place::BeforeAll).1.is_none() {
                        continue;
                    }
                    taken.insert(name);
                    let told = format!("not supported: the option {text}, which is not before the first line of COBOL code ({page}: \"$SET: {word}\", Initial, HRCDRHCDIR0X)");
                    for place in [Place::BetweenPrograms, Place::InProgram] {
                        let mut s = at_release(release, "", place).0;
                        let refused = s.apply(&Line::Set(text.clone()), place);
                        match holds {
                            true => assert_eq!(refused, [told.clone()], "{release} {text} {place:?}"),
                            false => assert!(!refused.contains(&told), "{release} {text} {place:?}"),
                        }
                    }
                }
            }
        }
        // Of the others every form is refused in all places.
        let none: Vec<&str> = FIRST.iter().map(|f| f.0).filter(|n| !taken.contains(n)).collect();
        assert_eq!(none, ["ACUOPT", "JAVAGENPROGS", "JAVAGENSTRG", "JAVAOUTPUTPATH", "JAVAPACKAGENAME", "NATIONAL"]);
    }

    /// The forms which change nothing and so ran behind the first line of code: the guide has each of them, in its three languages, with the
    /// releases (docs/using/directives.md, "Directives in the middle of a program").
    #[test]
    fn the_guide_names_every_late_form_which_changes_nothing_hrcdrhcdir0x() {
        // By the last release where the form runs so.
        let mut last = std::collections::BTreeMap::new();
        for release in releases::micro_focus().versions() {
            for (name, ..) in FIRST {
                for text in forms_of(name) {
                    let (plain, after) = at_release(release, &text, Place::BeforeAll);
                    let is_late = matches!(in_source_of(name, &[], false, &plain.rules), InSource::Initial(_) | InSource::FirstLine(_));
                    if is_late && after.is_some_and(|a| a.does_same(&plain)) {
                        last.insert(text, *release);
                    }
                }
            }
        }
        let of = |is: &dyn Fn(&str, &str) -> bool| -> std::collections::BTreeSet<String> {
            // Every value of COLLECTION and of NLS-CURRENCY-LENGTH is one form.
            let shown = |text: &String| {
                if text.starts_with("COLLECTION\"") {
                    "COLLECTION\"…\"".to_string()
                } else if text.starts_with("NLS-CURRENCY-LENGTH\"") {
                    "NLS-CURRENCY-LENGTH\"…\"".to_string()
                } else {
                    text.clone()
                }
            };
            last.iter().filter(|(text, release)| is(text, release)).map(|(text, _)| shown(text)).collect()
        };
        let by_edition = |text: &str| ["NOILSTRINGLOAD", "NOJVMCLASSPATH", "NOJVMTARGET", "NOSYNC"].contains(&text);
        let expected = [
            of(&|text, release| release == "VC-12.0" && !by_edition(text)),
            of(&|text, release| release == "VC-12.0" && by_edition(text)),
            of(&|_, release| release == "VC-4.0"),
            of(&|_, release| release == "VC-2.3-U2"),
            of(&|_, release| release == "VC-2.2-U2"),
        ];
        assert_eq!(expected.iter().map(|e| e.len()).sum::<usize>(), of(&|_, _| true).len(), "{last:?}");
        for page in [include_str!("../../../docs/using/directives.md"), include_str!("../../../docs/zh/using/directives.md"), include_str!("../../../docs/ja/using/directives.md")] {
            let page = page.replace('\r', "");
            let list = page.split("\n\n").find(|p| p.starts_with("- `NOACU`")).expect("the list of the forms");
            let found: Vec<std::collections::BTreeSet<String>> = list.lines().map(|l| l.split('`').skip(1).step_by(2).map(String::from).collect()).collect();
            assert_eq!(found, expected);
        }
    }

    /// A directive whose page does not let it be in `$SET` (HRCDRHCDIR0X, the key): one which changes nothing is taken in each place of the
    /// source, with one warning which names its page and what to do, and a form which is refused has its own words there too. From outside the source
    /// and in `cobol.dir` there is no warning (HRCDRHCDIR01), nor for what a DIALECT sets (HRCDRHCDIR2P).
    #[test]
    fn micro_focus_directives_which_cannot_be_in_set_hrcdrhcdir0x() {
        let mut taken = std::collections::BTreeSet::new();
        for release in releases::micro_focus().versions() {
            for (name, page) in NEVER {
                for text in forms_of(name) {
                    let given = |place: Place| at_release(release, "", place).0.apply_in_source(&Line::Set(text.clone()), place);
                    let outside = given(Place::Outside);
                    assert!(outside.1.is_empty(), "{release} {text}: {outside:?}");
                    let warnings = match outside.0.is_empty() {
                        true => vec![format!("the directive {text} in the source is taken here, but its page does not let it be in $SET ({page}): leave it out, or give it with --directives")],
                        false => Vec::new(),
                    };
                    for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                        assert_eq!(given(place), (outside.0.clone(), warnings.clone()), "{release} {text} {place:?}");
                    }
                    if outside.0.is_empty() {
                        taken.insert(name);
                        let of_cobol_dir = at_release(release, "", Place::Outside).0.apply_cobol_dir(&text, &[true]);
                        assert_eq!(of_cobol_dir, (vec![], vec![]), "{release} {text}");
                    }
                }
            }
        }
        assert_eq!(taken.len(), NEVER.len(), "{taken:?}");
        for dialect in ["DIALECT\"ACU\"", "DIALECT\"RM\""] {
            let given = Settings::new(Rules::of(Dialect::MicroFocus)).apply_in_source(&Line::Set(dialect.into()), Place::BeforeAll);
            assert_eq!(given, (vec![], vec![]), "{dialect}");
        }
    }

    /// JVMCLASSPATH by release (GUID-1DEEB8CC): its form with a value is refused by itself; NOJVMCLASSPATH cannot be in `$SET` up to
    /// 10.0 (the pages of 2.3 to 2.3 Update 2 say so; ours before 11.0), where it is taken with PRT003, and stands first from 11.0
    /// and 12.0, where it is refused behind the first line of code. Row MDR-615.
    #[test]
    fn jvm_classpath_by_release_guid_1deeb8cc() {
        let run = |release: &str, text: &str, place: Place| {
            Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(&format!("MF:{release}"))).apply_in_source(&Line::Set(text.into()), place)
        };
        let page = "its page does not let it be in $SET (GUID-1DEEB8CC)";
        let never = format!("the directive NOJVMCLASSPATH in the source is taken here, but {page}: leave it out, or give it with --directives");
        let late = "not supported: the option NOJVMCLASSPATH, which is not before the first line of COBOL code (GUID-1DEEB8CC: \"$SET: 最初の行\", Initial, HRCDRHCDIR0X)";
        let refused_form = ["not supported: the option JVMCLASSPATH\"dir\", as it is for programs compiled to .NET or JVM code, which this is not".to_string()];
        for release in ["VC-2.1", "VC-2.2", "VC-2.3", "VC-2.3-U1", "VC-2.3-U2", "VC-3.0", "VC-4.0", "VC-5.0", "VC-6.0", "VC-7.0", "VC-8.0", "VC-9.0", "VC-10.0"] {
            for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                let warnings = if place == Place::Outside { vec![] } else { vec![never.clone()] };
                assert_eq!(run(release, "NOJVMCLASSPATH", place), (vec![], warnings), "{release} {place:?}");
                assert_eq!(run(release, "JVMCLASSPATH\"dir\"", place).0, refused_form, "{release} {place:?}");
            }
        }
        for release in ["VC-11.0", "VC-12.0"] {
            for place in [Place::Outside, Place::BeforeAll] {
                assert_eq!(run(release, "NOJVMCLASSPATH", place), (vec![], vec![]), "{release} {place:?}");
            }
            for place in [Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(run(release, "NOJVMCLASSPATH", place), (vec![late.to_string()], vec![]), "{release} {place:?}");
            }
            assert_eq!(run(release, "JVMCLASSPATH\"dir\"", Place::BeforeAll).0, refused_form, "{release}");
        }
    }

    /// DOTNET, ILGEN and JVMGEN cannot be in `$SET` (HRCDRHCDIRCR, HRCDRHCDIRBL, GUID-A042F670): their NO form changes nothing and
    /// is taken with PRT003, and their other form is refused by itself. JVMGEN at 12.0 has no page content here: ours, never by
    /// the entry. Row MDR-616.
    #[test]
    fn dotnet_ilgen_jvmgen_never_hrcdrhcdircr_hrcdrhcdirbl_guid_a042f670() {
        let run = |release: &str, text: &str, place: Place| {
            Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(&format!("MF:{release}"))).apply_in_source(&Line::Set(text.into()), place)
        };
        for (name, no, page) in [("DOTNET", "NODOTNET", "HRCDRHCDIRCR"), ("ILGEN", "NOILGEN", "HRCDRHCDIRBL"), ("JVMGEN", "NOJVMGEN", "GUID-A042F670")] {
            let warning = format!("the directive {no} in the source is taken here, but its page does not let it be in $SET ({page}): leave it out, or give it with --directives");
            let why = "as it is for programs compiled to .NET or JVM code, which this is not";
            let refused = format!("not supported: the option {name}, {why}");
            let refused_one = format!("not supported: the option {name}\"1\", {why}");
            for release in ["VC-2.1", "VC-2.3", "VC-2.3-U2", "VC-11.0", "VC-12.0"] {
                for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                    let warnings = if place == Place::Outside { vec![] } else { vec![warning.clone()] };
                    assert_eq!(run(release, no, place), (vec![], warnings), "{release} {no} {place:?}");
                    assert_eq!(run(release, name, place), (vec![refused.clone()], vec![]), "{release} {name} {place:?}");
                    assert_eq!(run(release, &format!("{name}\"1\""), place), (vec![refused_one.clone()], vec![]), "{release} {name} {place:?}");
                }
            }
        }
    }

    /// LIST and PRINT by form (HRCDRHCDIR43, HRCDRHCDIR57): plain forms may stand anywhere; LIST"filename", LIST(), PRINT"filename"
    /// and PRINT() cannot be in `$SET`, and are taken with PRT003 in the source and without a word outside. Row MDR-618.
    #[test]
    fn list_and_print_forms_in_set_hrcdrhcdir43_hrcdrhcdir57() {
        let parsed = settings("LIST() LIST PRINT() PRINT\"a\" LIST(\"a\")").unwrap();
        assert_eq!(parsed.iter().map(|s| s.parenthesized).collect::<Vec<_>>(), [true, false, true, false, true]);
        let run = |release: &str, text: &str, place: Place| {
            Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(&format!("MF:{release}"))).apply_in_source(&Line::Set(text.into()), place)
        };
        for release in ["VC-2.1", "VC-2.3", "VC-11.0", "VC-12.0"] {
            for text in ["LIST", "NOLIST", "PRINT", "NOPRINT"] {
                for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                    assert_eq!(run(release, text, place), (vec![], vec![]), "{release} {text} {place:?}");
                }
            }
            for (text, page) in [
                ("LIST\"a.lst\"", "HRCDRHCDIR43"),
                ("LIST()", "HRCDRHCDIR43"),
                ("LIST(a.lst)", "HRCDRHCDIR43"),
                ("PRINT\"a.lst\"", "HRCDRHCDIR57"),
                ("PRINT()", "HRCDRHCDIR57"),
                ("PRINT(a.lst)", "HRCDRHCDIR57"),
            ] {
                let warning = format!("the directive {text} in the source is taken here, but its page does not let it be in $SET ({page}): leave it out, or give it with --directives");
                assert_eq!(run(release, text, Place::Outside), (vec![], vec![]), "{release} {text}");
                for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                    assert_eq!(run(release, text, place), (vec![], vec![warning.clone()]), "{release} {text} {place:?}");
                }
            }
        }
    }

    /// NLS-CURRENCY-LENGTH (GUID-6508FD4C): its page says "$SET: 初期" from 2.3 on; before 2.3, ours, taken as today. Its value
    /// form changes nothing and is refused behind the first line of code, and its form without a value is refused everywhere. Row
    /// MDR-619.
    #[test]
    fn nls_currency_length_initial_since_2_3_guid_6508fd4c() {
        let run = |release: &str, text: &str, place: Place| {
            Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(&format!("MF:{release}"))).apply_in_source(&Line::Set(text.into()), place)
        };
        let no_value = vec!["not supported: the option NLS-CURRENCY-LENGTH".to_string()];
        for release in ["VC-2.1", "VC-2.2", "VC-2.3", "VC-11.0", "VC-12.0"] {
            for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(run(release, "NLS-CURRENCY-LENGTH", place), (no_value.clone(), vec![]), "{release} {place:?}");
            }
        }
        for release in ["VC-2.1", "VC-2.2"] {
            for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(run(release, "NLS-CURRENCY-LENGTH\"3\"", place), (vec![], vec![]), "{release} {place:?}");
            }
        }
        let late = "not supported: the option NLS-CURRENCY-LENGTH\"3\", which is not before the first line of COBOL code (GUID-6508FD4C: \"$SET: 初期\", Initial, HRCDRHCDIR0X)";
        for release in ["VC-2.3", "VC-2.3-U1", "VC-2.3-U2", "VC-11.0", "VC-12.0"] {
            for place in [Place::Outside, Place::BeforeAll] {
                assert_eq!(run(release, "NLS-CURRENCY-LENGTH\"3\"", place), (vec![], vec![]), "{release} {place:?}");
            }
            for place in [Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(run(release, "NLS-CURRENCY-LENGTH\"3\"", place), (vec![late.to_string()], vec![]), "{release} {place:?}");
            }
        }
    }

    /// [MF] REMAINDER can be anywhere (HRCDRHCDIR96), but in Server Express only before the first line of code (cyadir of 1.0 to 5.1, "$SET:
    /// Initial"); level 11 stands for 2.2. The books of Net Express have no page of it.
    #[test]
    fn micro_focus_remainder_of_server_express_is_first_cyadir_hrcdrhcdir96() {
        let is_first = |syntax: &str| {
            let refused = [Place::BetweenPrograms, Place::InProgram].map(|p| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax)).apply(&Line::Set("REMAINDER\"1\"".into()), p));
            assert_eq!(refused[0], refused[1], "{syntax}");
            assert!(refused[0].is_empty() || refused[0] == ["not supported: the option REMAINDER\"1\", which is not before the first line of COBOL code (cyadir of Server Express 1.0 to 5.1: \"$SET: Initial\")"], "{refused:?}");
            !refused[0].is_empty()
        };
        for syntax in ["MF:SX-2.0", "MF:SX-2.2", "MF:SX-4.0-SP1", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:LEVEL-11"] {
            assert!(is_first(syntax), "{syntax}");
        }
        for syntax in ["MF", "MF:NE-3.0", "MF:NE-5.1", "MF:LEVEL-12", "MF:LEVEL-13", "MF:VC-2.1", "MF:VC-2.3", "MF:VC-12.0"] {
            assert!(!is_first(syntax), "{syntax}");
        }
    }

    /// CASE is the default of run.program-names on UNIX from level 16 and with MF alone (HRCDRHCDIR1R; docs/evidence/micro-focus.md#mf-case-default):
    /// a written CASE or NOCASE, FOLD-CALL-NAME and DIALECT behave as with CASE written, and a late directive compares with the default
    /// (MDR-639, MDR-641, MDR-642, CALLS-1781, CALLS-1782).
    #[test]
    fn case_is_default_on_unix_hrcdrhcdir1r() {
        let at = |syntax: Option<&str>, platform: Option<Platform>| {
            let of = Rules::of(Dialect::MicroFocus);
            let chosen: Arc<Rules> = syntax.map_or(of.clone(), |syntax| of.with_syntax(syntax));
            let mut rules = Rules::clone(&chosen);
            rules.platform = platform;
            Settings::new(Arc::new(rules))
        };
        let names = |s: &Settings| s.rules.run.program_names;
        // Level 16 on UNIX, and MF alone: CASE. Up to level 15, on Windows and without a platform: NOCASE.
        for syntax in [Some("MF:VC-2.1"), Some("MF:VC-2.2-U1"), Some("MF:VC-2.2-U2"), Some("MF:LEVEL-24"), None] {
            assert_eq!(names(&at(syntax, Some(Platform::Unix))), Some(ProgramNames::OuterCase), "{syntax:?}");
            assert!(!at(syntax, Some(Platform::Unix)).rules.assumed().any(|k| k == "run.program-names"), "{syntax:?}");
        }
        for syntax in [Some("MF:OC-4.1"), Some("MF:LEVEL-12"), Some("MF:LEVEL-15")] {
            assert_eq!(names(&at(syntax, Some(Platform::Unix))), Some(ProgramNames::AnyCase), "{syntax:?}");
        }
        for syntax in [Some("MF:VC-2.1"), Some("MF:LEVEL-24"), None] {
            assert_eq!(names(&at(syntax, Some(Platform::Windows))), Some(ProgramNames::AnyCase), "{syntax:?}");
            assert_eq!(names(&at(syntax, None)), Some(ProgramNames::AnyCase), "{syntax:?}");
        }
        // A written CASE changes nothing; NOCASE before the program wins; a late CASE is accepted and a late NOCASE refused.
        let unix = at(Some("MF:VC-2.1"), Some(Platform::Unix));
        let mut same = unix.clone();
        assert_eq!(same.apply(&Line::Set("CASE".into()), Place::BeforeAll), [""; 0]);
        assert!(same.does_same(&unix));
        let mut nocase = unix.clone();
        assert_eq!(nocase.apply(&Line::Set("NOCASE".into()), Place::BeforeAll), [""; 0]);
        assert_eq!(names(&nocase), Some(ProgramNames::AnyCase));
        let mut late = unix.clone();
        assert_eq!(late.apply(&Line::Set("CASE".into()), Place::InProgram), [""; 0]);
        assert!(late.does_same(&unix));
        let mut refused = unix.clone();
        let expected = "not supported: the option NOCASE, which is not before a program: its page lets it be in any $SET (HRCDRHCDIR1R), but only one before a program is done here";
        assert_eq!(refused.apply(&Line::Set("NOCASE".into()), Place::InProgram), [expected]);
        assert!(refused.does_same(&unix));
        // FOLD-CALL-NAME"UPPER" and "LOWER" over the default, NOFOLDCALLNAME back; DIALECT ENTCOBOL, ANS85 and MF.
        let mut folded = unix.clone();
        assert_eq!(folded.apply(&Line::Set("FOLDCALLNAME\"UPPER\"".into()), Place::BeforeAll), [""; 0]);
        assert_eq!(names(&folded), Some(ProgramNames::UpperCaseButSet));
        assert_eq!(folded.apply(&Line::Set("NOFOLDCALLNAME".into()), Place::BeforeAll), [""; 0]);
        assert_eq!(names(&folded), Some(ProgramNames::OuterCase));
        assert_eq!(folded.apply(&Line::Set("FOLDCALLNAME\"LOWER\"".into()), Place::BeforeAll), [""; 0]);
        assert_eq!(names(&folded), Some(ProgramNames::LowerCaseButSet));
        assert_eq!(folded.apply(&Line::Set("NOFOLDCALLNAME".into()), Place::BeforeAll), [""; 0]);
        assert_eq!(names(&folded), Some(ProgramNames::OuterCase));
        for (dialect, expected) in [("ENTCOBOL", ProgramNames::UpperCaseButSet), ("ANS85", ProgramNames::UpperCaseButSet), ("MF", ProgramNames::OuterCase)] {
            let mut s = unix.clone();
            assert_eq!(s.apply(&Line::Set(format!("DIALECT\"{dialect}\"")), Place::BeforeAll), [""; 0], "{dialect}");
            assert_eq!(names(&s), Some(expected), "{dialect}");
        }
    }
}
