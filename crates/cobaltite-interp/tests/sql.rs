//! EXEC SQL in the interpreter. The tests are in `sql/cases.rs`, which the translation to Java
//! runs as well (crates/cobaltite-java/tests/sql.rs).

/// Every program of `sql/cases.rs` is run by it: here only with the interpreter.
fn ran(models: &[cobaltite_semantics::Model], utf8: bool, description: Option<&str>) -> (String, Result<i32, String>, Option<cobaltite_interp::Described>) {
    interpreted(models, utf8, description)
}

include!("sql/cases.rs");

/// UCA040 with `unguaranteed`: the routine of SQLLIB does its work, and the item after RETURNING keeps its value, with the
/// warning (HRLHLHPDF804; Pro*COBOL Programmer's Guide 10.2, A-2). That of Java is in sql.rs of cobaltite-java.
#[test]
fn returning_of_a_call_of_sqllib_accepted_uca040_hrlhlhpdf804_a_2() {
    let source = sqllib_returning("\"SQLPRC\" USING LEN PRECISION SCALE RETURNING R");
    let (out, result, _) = with_unspecified("UCA040=unguaranteed", || outcome_with("", &source, Some(OracleOptions::default())));
    assert_eq!((out.as_str(), result), ("start\n+000000007 0007\n", Ok(0)));
    let reached: Vec<(String, u64)> = cobaltite_interp::reached().reached.into_iter().map(|r| (r.notice.code, r.count)).collect();
    assert_eq!(reached, [("UCA040".to_string(), 1)]);
}
