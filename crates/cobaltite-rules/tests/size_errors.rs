//! What a target of an arithmetic statement without ON SIZE ERROR gets after a size error, by dialect:
//! `run.size-error-decimal`, `-binary`, `-bytes` and `run.not-on-size-error-alone`, each from its source.

use cobaltite_rules::{Dialect, Evidence, NotAlone, Rules, SizeErrors};

fn values(rules: &Rules) -> [SizeErrors; 3] {
    let run = &rules.run;
    [run.decimal_size_errors, run.binary_size_errors, run.bytes_size_errors].map(|v| v.expect("set"))
}

fn evidence(rules: &Rules, key: &str) -> Option<Evidence> {
    rules.known.get(key).and_then(|k| k.evidence)
}

/// [MF] "When a size error condition occurs, the value of those resultant-identifier(s) affected is undefined"
/// (yaGIFm~isanvDJYFRzN45g of Visual COBOL 11.0, HRLHLHPDF60TU902), and the page is "ON SIZE ERROR Phrase Not
/// Specified", so NOT ON SIZE ERROR alone is the same.
#[test]
fn micro_focus_undefined_yagifm() {
    let mf = Rules::of(Dialect::MicroFocus);
    assert_eq!(values(&mf), [SizeErrors::Undefined; 3]);
    assert_eq!(mf.run.not_alone_size_errors, Some(NotAlone::NoPhrase));
    assert_eq!(evidence(&mf, "run.not-on-size-error-alone"), Some(Evidence::Manual));
}

/// [MF] The truncation table (e_tGrNvvqQi1SuyfwFUsHw, HRLHLHCLANU940) of Net Express 3.0 to 4.0 gives 7 for NOTRUNC
/// "ADD 250", the byte which fits; from Net Express 5.0 on "undefined results". The page names NOTRUNC COMP only:
/// COMP-5 and COMP-X stay undefined (`notrunc-cut`).
#[test]
fn net_express_keeps_bytes_e_tgrnvvqqi1suyfwfushw() {
    let at = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax).run.bytes_size_errors;
    for old in ["MF:NE-3.0", "MF:NE-3.1", "MF:NE-4.0"] {
        assert_eq!(at(old), Some(SizeErrors::NotruncCut), "{old}");
    }
    for later in ["MF:NE-5.0", "MF:SX-4.0-SP2", "MF:VC-11.0", "MF:LEVEL-12"] {
        assert_eq!(at(later), Some(SizeErrors::Undefined), "{later}");
    }
}

/// [IBM] "If the ON SIZE ERROR phrase is not specified and a size error condition occurs, truncation rules apply"
/// (SIZE ERROR phrases, Enterprise COBOL 6.4 Language Reference, p. 296): for statements with no SIZE ERROR phrase.
#[test]
fn ibm_truncation_rules_apply_p296() {
    let ibm = Rules::of(Dialect::Ibm);
    assert_eq!(values(&ibm), [SizeErrors::Cut; 3]);
    for key in ["run.size-error-decimal", "run.size-error-binary", "run.size-error-bytes"] {
        assert_eq!(evidence(&ibm, key), Some(Evidence::Manual), "{key}");
    }
}

/// [IBM] NOT ON SIZE ERROR alone keeps the targets: IBM COBOL/370 V1R1 was certified with no nonconformities
/// (NISTIR 5510 2.7.1 COBOL/370 NIST-94/1081, p. 2-8) against CCVS85 4.2, whose NC170A MPY-TEST-F2-23 expects the
/// targets unchanged; such a statement is not imperative (Enterprise COBOL 6.4 Language Reference, p. 290).
#[test]
fn ibm_not_on_size_error_alone_keeps_nistir_5510() {
    let ibm = Rules::of(Dialect::Ibm);
    assert_eq!(ibm.run.not_alone_size_errors, Some(NotAlone::Keep));
    assert_eq!(evidence(&ibm, "run.not-on-size-error-alone"), Some(Evidence::Manual));
}

/// [RM] "The values of resultant identifiers for which a size error condition exists are undefined" (LRM p. 202),
/// but COMPUTE without the SIZE ERROR phrase places 32767 into PIC S9(4) BINARY(2), where MOVE gives 2767
/// (LRM pp. 19-20): a binary item keeps what its bytes hold.
#[test]
fn rm_cobol_undefined_p202_binary_bytes_pp19_20() {
    let rm = Rules::of(Dialect::Rm);
    assert_eq!(values(&rm), [SizeErrors::Undefined, SizeErrors::Bytes, SizeErrors::Undefined]);
    assert_eq!(rm.run.not_alone_size_errors, Some(NotAlone::NoPhrase));
    assert_eq!(evidence(&rm, "run.size-error-binary"), Some(Evidence::Manual));
}

/// [GC] Measured with cobc 3.2 (-std=default, mf and ibm, 2026-12-22): PIC 99 VALUE 13 plus 150 gives 63 in DISPLAY,
/// COMP-3, COMP and Z9, COMP-5 163, and 13 plus 250 in COMP-5 7; with NOT ON SIZE ERROR alone DISPLAY and COMP-3 stay
/// 13 and the phrase is skipped.
#[test]
fn gnucobol_cut_measured_with_cobc() {
    for dialect in [Dialect::GnuCobol] {
        let gc = Rules::of(dialect);
        assert_eq!(values(&gc), [SizeErrors::Cut; 3]);
        assert_eq!(gc.run.not_alone_size_errors, Some(NotAlone::Keep));
    }
    for std in ["GC+MF", "GC+IBM"] {
        let rules = Rules::load(&["GC".into(), std.into()], std::path::Path::new("")).unwrap();
        assert_eq!(values(&rules), [SizeErrors::Cut; 3], "{std}");
        assert_eq!(evidence(&rules, "run.size-error-decimal"), Some(Evidence::Measured), "{std}");
    }
}

/// [ISO] "If the ON SIZE ERROR phrase is not specified and a size error condition exists ... the values of the
/// affected resultant identifiers are undefined ... and the NOT ON SIZE ERROR phrase, if specified, is ignored"
/// (ANSI X3.23-1985, VI-68). With NOT ON SIZE ERROR alone the targets stay unchanged (`keep`): NIST NC170A
/// MPY-TEST-F2-23 expects it, and ISO/IEC FCD 1989:2001 Annex D.1 item 17 (p. 824) says most implementors did so.
#[test]
fn cobol_85_undefined_vi_68() {
    let iso = Rules::of(Dialect::Iso1985);
    assert_eq!(values(&iso), [SizeErrors::Undefined; 3]);
    assert_eq!(iso.run.not_alone_size_errors, Some(NotAlone::Keep));
    assert_eq!(evidence(&iso, "run.not-on-size-error-alone"), Some(Evidence::Manual));
    assert_eq!(evidence(&iso, "run.size-error-decimal"), Some(Evidence::Manual));
}
