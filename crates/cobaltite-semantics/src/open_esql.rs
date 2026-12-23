//! [MF] What GEN-SQLCA of OpenESQL adds to a program: "an SQLCA equivalent to coding an EXEC SQL INCLUDE
//! SQLCA statement" (GUID-F3AFCCF2 of Enterprise Developer 7.0 to 12.0), for which there is no statement
//! to write. Its layout is that of the SQLCA data structure (HRDBRHESQL15 of Visual COBOL 11.0), the same
//! as the copybook which EXEC SQL INCLUDE SQLCA brings.
//!
//! Where the program declares SQLCODE or SQLSTATE itself at level 01 or 77, those names stand for its
//! items, which get the values of the SQLCA's fields after each statement, while the SQLCA keeps them
//! under other names (BKDBDBESQLS015; GUID-F3AFCCF2 calls it equivalent to STDSQL(YES) of Db2, Db2 12 SQL
//! Reference SC27-8859-02, "SQL standard language", p. 334-335): name resolution leaves the names to the
//! program's items, and the lowering copies the values, with the pictures of Db2 (SC27-8845-02, p.
//! 323-324). The lowering refuses GEN-SQLCA where a program declares SQLCA itself, SQLCODE or SQLSTATE in
//! a group or with another picture, or any other name of the SQLCA (SQLERRD, SQLWARN0, ..., also by EXEC
//! SQL INCLUDE SQLCA), which name resolution would otherwise leave to the program's own item, a field of
//! the SQLCA whose name the program's own item has, and where it is nested or has programs in it, which
//! OpenESQL does not support (COBES0004).

/// A starting value: text, or a binary number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    Text(&'static str),
    Number(i64),
}

/// One item of the SQLCA.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub name: &'static str,
    /// The group it is in; `None` for the SQLCA itself.
    pub parent: Option<&'static str>,
    /// Upper case; empty for a group.
    pub picture: &'static str,
    /// The bytes of one occurrence; 0 for a group.
    pub size: usize,
    /// How often it occurs: 6 for SQLERRD.
    pub times: usize,
    /// Binary (COMP-5, signed), and not text.
    pub binary: bool,
    /// It redefines the item before it.
    pub redefines: bool,
    pub value: Option<Value>,
}

const fn group(name: &'static str, parent: Option<&'static str>) -> Field {
    Field { name, parent, picture: "", size: 0, times: 1, binary: false, redefines: false, value: None }
}

const fn text(name: &'static str, parent: &'static str, picture: &'static str, size: usize) -> Field {
    Field { name, parent: Some(parent), picture, size, times: 1, binary: false, redefines: false, value: None }
}

const fn binary(name: &'static str, picture: &'static str, size: usize, times: usize, value: Option<Value>) -> Field {
    Field { name, parent: Some("SQLCA"), picture, size, times, binary: true, redefines: false, value }
}

/// In the order of the copybook of HRDBRHESQL15: 136 bytes, as SQLCABC says.
pub const SQLCA: &[Field] = &[
    group("SQLCA", None),
    Field { value: Some(Value::Text("SQLCA   ")), ..text("SQLCAID", "SQLCA", "PIC X(8)", 8) },
    binary("SQLCABC", "PIC S9(9) COMP-5", 4, 1, Some(Value::Number(136))),
    binary("SQLCODE", "PIC S9(9) COMP-5", 4, 1, Some(Value::Number(0))),
    group("SQLERRM", Some("SQLCA")),
    Field { parent: Some("SQLERRM"), ..binary("SQLERRML", "PIC S9(4) COMP-5", 2, 1, None) },
    text("SQLERRMC", "SQLERRM", "PIC X(70)", 70),
    text("SQLERRP", "SQLCA", "PIC X(8)", 8),
    binary("SQLERRD", "PIC S9(9) COMP-5 OCCURS 6", 4, 6, Some(Value::Number(0))),
    group("SQLWARN", Some("SQLCA")),
    text("SQLWARN0", "SQLWARN", "PIC X", 1),
    text("SQLWARN1", "SQLWARN", "PIC X", 1),
    text("SQLWARN2", "SQLWARN", "PIC X", 1),
    text("SQLWARN3", "SQLWARN", "PIC X", 1),
    text("SQLWARN4", "SQLWARN", "PIC X", 1),
    text("SQLWARN5", "SQLWARN", "PIC X", 1),
    text("SQLWARN6", "SQLWARN", "PIC X", 1),
    text("SQLWARN7", "SQLWARN", "PIC X", 1),
    group("SQLEXT", Some("SQLCA")),
    text("SQLWARN8", "SQLEXT", "PIC X", 1),
    text("SQLWARN9", "SQLEXT", "PIC X", 1),
    text("SQLWARN10", "SQLEXT", "PIC X", 1),
    Field { redefines: true, ..text("SQLWARNA", "SQLEXT", "PIC X REDEFINES SQLWARN10", 1) },
    text("SQLSTATE", "SQLCA", "PIC X(5)", 5),
];

/// The item of this name, upper case.
pub fn field(name: &str) -> Option<&'static Field> {
    SQLCA.iter().find(|f| f.name == name)
}

/// Whether `name` with these qualifiers, from the innermost, names an item of the SQLCA: each qualifier
/// is a group around it, further out than the one before.
pub fn names_one(name: &str, qualifiers: &[String]) -> bool {
    let Some(f) = field(name) else { return false };
    let mut around = std::iter::successors(f.parent, |p| field(p).and_then(|f| f.parent));
    qualifiers.iter().all(|q| around.any(|p| p == q))
}
