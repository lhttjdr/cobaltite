//! The options of the translator of CICS: `CBL XOPTS(...)` and the compiler option `CICS('...')` of IBM, from
//! "Translator options" in the CICS TS 5.3 Application Programming Guide (SC34-7401-00, pp. 79-80 and 86-96), and
//! the directive `CICSECM(...)` of Enterprise Developer 11.0 (HRCDRHCDIR9K, its options HRCORHCPRE01 to
//! HRCORHCPRE07). What LINKAGE and NOLINKAGE do to a program is in cobaltite-interp/tests/cics_options.rs.

use cobaltite_rules::options::{Line, Place, Settings};
use cobaltite_rules::{Dialect, Rules};

fn ibm(line: &str) -> (Vec<String>, Settings) {
    let mut s = Settings::new(Rules::of(Dialect::Ibm));
    let out = s.apply(&Line::Process(line.into()), Place::BeforeAll);
    (out, s)
}

fn mf(line: &str, place: Place) -> (Vec<String>, Settings) {
    let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
    let out = s.apply(&Line::Set(line.into()), place);
    (out, s)
}

#[track_caller]
fn ibm_refused(line: &str, why: &str) {
    let (out, _) = ibm(line);
    assert_eq!(out, [format!("not supported: the option {line}, {why}")]);
}

#[track_caller]
fn mf_refused(line: &str, why: &str) {
    let (out, _) = mf(line, Place::Outside);
    assert_eq!(out, [format!("not supported: the option {line}, {why}")]);
}

/// LINKAGE is the default (p. 89), NOLINKAGE turns it off (p. 91), the last one counts (p. 96). XOPTS of the
/// separate translator and CICS('...') of the integrated one (pp. 79-80, 95) take the same options, also with
/// commas and abbreviations (LIN, p. 89).
#[test]
fn linkage_of_cics_ts_apg_pages_89_91_96() {
    assert!(Settings::new(Rules::of(Dialect::Ibm)).cics_linkage);
    for line in ["XOPTS(NOLINKAGE)", "XOPTS(SP NOLINKAGE)", "CICS('NOLINKAGE')", "CICS('COBOL3,NOLINKAGE')", "RENT XOPTS(LINKAGE NOLINKAGE)"] {
        let (out, s) = ibm(line);
        assert_eq!((out.as_slice(), s.cics_linkage), (&[][..], false), "{line}");
    }
    for line in ["XOPTS(LINKAGE)", "XOPTS(NOLINKAGE LIN)", "XOPTS(NOLINKAGE,LINKAGE)", "XOPTS", "CICS", "XOPTS(SP)"] {
        let (out, s) = ibm(line);
        assert_eq!((out.as_slice(), s.cics_linkage), (&[][..], true), "{line}");
    }
    // Each card is taken in turn, so a later one counts.
    let mut s = Settings::new(Rules::of(Dialect::Ibm));
    assert!(s.apply(&Line::Process("XOPTS(NOLINKAGE)".into()), Place::BeforeAll).is_empty());
    assert!(s.apply(&Line::Process("XOPTS(LINKAGE)".into()), Place::BeforeAll).is_empty());
    assert!(s.cics_linkage);
}

/// DLI lets the translator take EXEC DLI, "You must specify it with the XOPTS option" (p. 87); EXEC DLI is executed
/// here with or without it. The options for the listing, the messages, EDF and the code which the translator makes
/// change nothing here (pp. 86-94); SP and FEPI only let it take commands which are refused here in any case
/// (pp. 88, 94); LENGTH is the default (p. 89).
#[test]
fn options_without_effect_cics_ts_apg_pages_86_to_94() {
    for line in [
        "XOPTS(DLI)",
        "CICS('DLI')",
        "XOPTS(QUOTE SPACE(2))",
        "RENT XOPTS(QUOTE SPACE(2))",
        "XOPTS(APOST CBLCARD NOCBLCARD CICS COBOL2 CO2 COBOL3 CO3 DEBUG NODEBUG EDF NOEDF FLAG(W) F(I) LINECOUNT(50) LC(60))",
        "XOPTS(NATLANG(EN) NUM NONUM OPTIONS OP NOOPTIONS NOP SEQ NOSEQ SOURCE S NOSOURCE SPIE NOSPIE VBREF NOVBREF XREF NOXREF Q)",
        "XOPTS(SP FEPI NOFEPI NOCPSM LENGTH)",
        "CICS('COBOL3,SP')",
    ] {
        let (out, s) = ibm(line);
        assert_eq!((out.as_slice(), s.cics_linkage), (&[][..], true), "{line}");
    }
}

/// OPT and NOOPT, which the guide of CICS TS 5.3 does not have, are on p. 15 of the CICS/MVS 2.1.2 Application
/// Programmer's Reference (SC33-0512-1, 1991): OPT only makes the translator put SERVICE RELOAD statements for the
/// optimization of the compiler, which changes nothing here.
#[test]
fn opt_cics_mvs_sc33_0512_page_15() {
    for line in ["XOPTS(OPT)", "XOPTS(NOOPT)", "CICS('COBOL3,OPT')", "XOPTS(OPT NOLINKAGE)"] {
        let (out, s) = ibm(line);
        assert_eq!((out.as_slice(), s.cics_linkage), (&[][..], !line.contains("NOLINKAGE")), "{line}");
    }
}

/// SYSEIB (p. 94), EXCI (p. 88) and CPSM (p. 87) change what a program does, or which commands it has, in ways which
/// are not done here.
#[test]
fn refused_options_cics_ts_apg_pages_87_88_94() {
    let page = |p: &str| format!("(CICS TS 5.3 Application Programming Guide SC34-7401-00, {p})");
    ibm_refused("XOPTS(SYSEIB)", &format!("as with SYSEIB the commands do not update the EIB of the program and act as with NOHANDLE, which is not done here {}", page("p. 94")));
    ibm_refused("CICS('SYSEIB')", &format!("as with SYSEIB the commands do not update the EIB of the program and act as with NOHANDLE, which is not done here {}", page("p. 94")));
    ibm_refused("XOPTS(EXCI)", &format!("as the commands of the External CICS Interface, for batch programs, are not executed here {}", page("p. 88")));
    ibm_refused("XOPTS(CPSM)", &format!("as EXEC CPSM is not executed here {}", page("p. 87")));
    // For other languages (GRAPHIC, MARGINS, LEASM, PROLOG), or DBCS, which changes how the source is read.
    for other in ["XOPTS(GRAPHIC)", "XOPTS(MARGINS(1,72))", "XOPTS(LEASM)", "XOPTS(NOPROLOG)", "XOPTS(DBCS)", "XOPTS(GDS)", "XOPTS(NOSUCH)"] {
        ibm_refused(other, &format!("as it is no option of the translator for COBOL which is taken here {}", page("pp. 86-94")));
    }
}

/// LENGTH, the default, makes a length for a command which leaves out LENGTH (p. 89); NOLENGTH does not (p. 91); the
/// last one counts (p. 96). What NOLENGTH does to the commands is in cobaltite-interp/tests/cics_options.rs.
#[test]
fn length_and_nolength_cics_ts_apg_pages_89_91_96() {
    assert!(Settings::new(Rules::of(Dialect::Ibm)).cics_default_length);
    for line in ["XOPTS(NOLENGTH)", "CICS('NOLENGTH')", "XOPTS(LENGTH NOLENGTH)", "CICS('COBOL3,NOLENGTH,NOLINKAGE')"] {
        let (out, s) = ibm(line);
        assert_eq!((out.as_slice(), s.cics_default_length), (&[][..], false), "{line}");
        assert_eq!(s.cics_linkage, !line.contains("NOLINKAGE"), "{line}");
    }
    for line in ["XOPTS(LENGTH)", "XOPTS(NOLENGTH,LENGTH)", "XOPTS", "XOPTS(NOLINKAGE)"] {
        let (out, s) = ibm(line);
        assert_eq!((out.as_slice(), s.cics_default_length), (&[][..], true), "{line}");
    }
    let mut s = Settings::new(Rules::of(Dialect::Ibm));
    assert!(s.apply(&Line::Process("XOPTS(NOLENGTH)".into()), Place::BeforeAll).is_empty());
    assert!(s.apply(&Line::Process("XOPTS(NOLINKAGE)".into()), Place::BeforeAll).is_empty());
    assert!(!s.cics_default_length && !s.cics_linkage);
    assert!(s.apply(&Line::Process("XOPTS(LENGTH)".into()), Place::BeforeAll).is_empty());
    assert!(s.cics_default_length);
}

/// CICSECM: "$SET: なし", so only from outside the source; NOCICSECM is the default (HRCDRHCDIR9K).
/// LINKAGE=NO and LINKAGE=YES, the default, also as LINK, N and Y (HRCORHCPRE04).
#[test]
fn cicsecm_linkage_hrcdrhcdir9k_hrcorhcpre04() {
    assert!(Settings::new(Rules::of(Dialect::MicroFocus)).cics_linkage);
    for line in ["CICSECM(LINKAGE=NO)", "CICSECM\"LINKAGE=NO\"", "/CICSECM(LINK=N)", "CICSECM(LINKAGE=YES,LINKAGE=NO)"] {
        let (out, s) = mf(line, Place::Outside);
        assert_eq!((out.as_slice(), s.cics_linkage), (&[][..], false), "{line}");
    }
    for line in ["CICSECM", "CICSECM(LINKAGE=YES)", "CICSECM(LINK=Y)", "CICSECM(LINKAGE=NO,LINKAGE=Y)", "NOCICSECM"] {
        let (out, s) = mf(line, Place::Outside);
        assert_eq!((out.as_slice(), s.cics_linkage), (&[][..], true), "{line}");
    }
    // NOCICSECM, the default, after CICSECM(LINKAGE=NO), as from cobol.dir and then the command line: LINKAGE again.
    let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
    assert!(s.apply(&Line::Set("CICSECM(LINKAGE=NO)".into()), Place::Outside).is_empty());
    assert!(!s.cics_linkage);
    assert!(s.apply(&Line::Set("NOCICSECM".into()), Place::Outside).is_empty());
    assert!(s.cics_linkage);
    for line in ["CICSECM", "CICSECM(LINKAGE=NO)", "NOCICSECM"] {
        let (out, s) = mf(line, Place::BeforeAll);
        assert_eq!(out, [format!("not supported: the option {line}, in the source, as its page does not let it be in $SET (HRCDRHCDIR9K)")]);
        assert!(s.cics_linkage, "{line}");
    }
}

/// EXECDLI lets the preprocessor take EXEC DLI (GUID-32A6B455), which is executed here with or without it; EXCI=NO
/// is the default (HRCORHCPRE07); HIDE and SEVERITY only change messages (HRCORHCPRE03, HRCORHCPRE06), and what the
/// preprocessor rejects is refused here in any case.
#[test]
fn cicsecm_options_without_effect_guid_32a6b455_hrcorhcpre03_06_07() {
    for line in ["CICSECM(EXECDLI)", "CICSECM(EXCI=NO)", "CICSECM(HIDE=1000)", "CICSECM(SEVERITY=1000W)", "CICSECM(EXECDLI,LINKAGE=YES,HIDE=1999,SEVERITY=1500S)"] {
        let (out, s) = mf(line, Place::Outside);
        assert_eq!((out.as_slice(), s.cics_linkage), (&[][..], true), "{line}");
    }
}

/// FUNCTION=ABEND|NOOP (HRCORHCPRE02) is taken, the last one counts, and NOCICSECM brings back its default, none.
/// OPTION=ABEND|NOOP|IGNORE (HRCORHCPRE05) is taken and changes nothing here: the options which the preprocessor does
/// not support are refused in any case (COBEC1213E). What they do to the commands is in
/// cobaltite-interp/tests/cics_options.rs.
#[test]
fn cicsecm_function_and_option_hrcorhcpre02_05() {
    use cobaltite_rules::options::CicsUnsupported::{Abend, Noop};
    assert_eq!(Settings::new(Rules::of(Dialect::MicroFocus)).cics_ecm_function, None);
    for (line, function) in [
        ("CICSECM(FUNCTION=ABEND)", Some(Abend)),
        ("CICSECM(FUNCTION=NOOP)", Some(Noop)),
        ("CICSECM(OPTION=ABEND)", None),
        ("CICSECM(OPTION=NOOP)", None),
        ("CICSECM(OPTION=IGNORE)", None),
        ("CICSECM(FUNCTION=ABEND,FUNCTION=NOOP,OPTION=IGNORE,LINKAGE=NO)", Some(Noop)),
    ] {
        let (out, s) = mf(line, Place::Outside);
        assert_eq!((out.as_slice(), s.cics_ecm_function), (&[][..], function), "{line}");
        assert_eq!(s.cics_linkage, !line.contains("LINKAGE=NO"), "{line}");
    }
    // A later CICSECM keeps what it does not give; NOCICSECM, the default (HRCDRHCDIR9K), takes it back.
    let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
    assert!(s.apply(&Line::Set("CICSECM(FUNCTION=NOOP)".into()), Place::Outside).is_empty());
    assert!(s.apply(&Line::Set("CICSECM(OPTION=ABEND)".into()), Place::Outside).is_empty());
    assert_eq!(s.cics_ecm_function, Some(Noop));
    assert!(s.apply(&Line::Set("NOCICSECM".into()), Place::Outside).is_empty());
    assert_eq!((s.cics_ecm_function, s.cics_linkage), (None, true));
    let (out, s) = mf("CICSECM(FUNCTION=NOOP)", Place::BeforeAll);
    assert_eq!(out, ["not supported: the option CICSECM(FUNCTION=NOOP), in the source, as its page does not let it be in $SET (HRCDRHCDIR9K)"]);
    assert_eq!(s.cics_ecm_function, None);
}

/// EXCI=YES (HRCORHCPRE07) is refused, and what the pages do not have: FUNCTION has no IGNORE (HRCORHCPRE02).
#[test]
fn cicsecm_refused_hrcorhcpre01_02_07() {
    mf_refused("CICSECM(EXCI=YES)", "with EXCI=YES, as the commands of the External CICS Interface, for programs which call CICS from outside, are not executed here (HRCORHCPRE07)");
    for wrong in ["CICSECM(LINKAGE=MAYBE)", "CICSECM(HIDE=999)", "CICSECM(HIDE=2000)", "CICSECM(SEVERITY=1000X)", "CICSECM(SYSEIB)", "CICSECM(FUNCTION=IGNORE)", "CICSECM(OPTION=YES)"] {
        mf_refused(wrong, "as its pages have no such option or setting (HRCORHCPRE01 to HRCORHCPRE07)");
    }
}
