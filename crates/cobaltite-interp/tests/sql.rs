//! EXEC SQL in the interpreter. The tests are in `sql/cases.rs`, which the translation to Java
//! runs as well (crates/cobaltite-java/tests/sql.rs).

/// Every program of `sql/cases.rs` is run by it: here only with the interpreter.
fn ran(models: &[cobaltite_semantics::Model], utf8: bool, description: Option<&str>) -> (String, Result<i32, String>, Option<cobaltite_interp::Described>) {
    interpreted(models, utf8, description)
}

include!("sql/cases.rs");
