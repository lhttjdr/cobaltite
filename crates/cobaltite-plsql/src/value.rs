//! Values and the types of PL/SQL which these units have: NUMBER, VARCHAR2, BOOLEAN (LR 23, ch.
//! 4, "PL/SQL Data Types"), and the integer types PLS_INTEGER, BINARY_INTEGER, SIMPLE_INTEGER and
//! the subtypes NATURAL, NATURALN, POSITIVE, POSITIVEN and SIGNTYPE ("PLS_INTEGER and
//! BINARY_INTEGER Data Types"). The others, and the conversions between families, are of later
//! units. Records and collections are those of LR 23, ch. 6 ("PL/SQL Collections and Records").

use std::collections::BTreeMap;
use std::rc::Rc;

use cobaltite_plsql_base::LobType;

use crate::datetime::DateTime;
use crate::zones::Zone;
use crate::number::Number;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Number(Number),
    /// PLS_INTEGER and its subtypes; `true` for SIMPLE_INTEGER, whose arithmetic wraps around
    /// instead of raising an error (measured: 2147483647 + 1 is -2147483648).
    Integer(i32, bool),
    /// A VARCHAR2 value (also the value of a text literal). The empty text "" is the literal '',
    /// which is NULL everywhere but in a CHAR, where it is padded with blanks (measured: CHAR(5) := ''
    /// is five spaces, while CHAR(5) := NULL is NULL).
    Text(String),
    /// A CHAR value, blank-padded to its length ("How Blank-Padding Works", LR 23, 4-24).
    Char(String),
    /// A BINARY_FLOAT: IEEE 754 single precision (LR 23, ch. 3, "BINARY_FLOAT and BINARY_DOUBLE
    /// Data Types").
    Float(f32),
    /// A BINARY_DOUBLE: IEEE 754 double precision.
    Double(f64),
    /// An NVARCHAR2 value: text in the national character set, AL16UTF16 on Oracle Database
    /// Free 23.26.4 (measured).
    NText(String),
    /// An NCHAR value, blank-padded to its length, in the national character set.
    NChar(String),
    Boolean(bool),
    /// A DATE, without a fraction of a second.
    Date(DateTime),
    /// A TIMESTAMP, WITH TIME ZONE or WITH LOCAL TIME ZONE.
    Timestamp(Stamp),
    /// An INTERVAL YEAR TO MONTH: months.
    YearMonth(i64),
    /// An INTERVAL DAY TO SECOND: nanoseconds.
    DaySecond(i128),
    /// A record: the values of its fields, in the order of its type. A record is never NULL:
    /// NULL assigned to it makes each field NULL (LR 23, ch. 6, "Assigning NULL to a Record
    /// Variable").
    Record(Vec<Value>),
    /// A collection which exists; a null varray or nested table is [`Value::Null`] (LR 23, ch. 6,
    /// "Collection Types", Uninitialized Status).
    Collection(Collection),
    /// An open cursor variable: the identity of its cursor in the interpreter. One which is not
    /// open is [`Value::Null`] (LR 23, ch. 7, "Cursor Variables").
    Cursor(u64),
    /// A locator of a LOB which holds its whole value here: BLOB bytes or CLOB and NCLOB
    /// characters. An uninitialized locator is [`Value::Null`].
    Lob(Lob),
    /// What a variable of INTO has where the pages call its value undefined: after a FETCH or SELECT which raised an exception,
    /// and after a DML statement of no row (LR 23, 7-2). With what Oracle Database Free leaves there. A part of a record or a
    /// collection can be so. `Machine::look` takes it away before anything reads the variable.
    Undefined(Box<Value>),
}

/// A value of TIMESTAMP, of TIMESTAMP WITH TIME ZONE or of TIMESTAMP WITH LOCAL TIME ZONE: the
/// time of the wall clock of its zone, or for WITH LOCAL TIME ZONE the instant in UTC; and the
/// digits of the fraction which its default format writes, the precision of the variable which
/// holds it, or 9 for one which no variable holds (measured on Oracle Database Free 23.26.4: a
/// TIMESTAMP(3) variable is written with 3 digits, a TIMESTAMP literal and a sum with 9).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamp {
    pub at: DateTime,
    pub zone: Zone,
    pub digits: u32,
}

impl Stamp {
    /// A TIMESTAMP which no variable holds.
    pub fn plain(at: DateTime) -> Stamp {
        Stamp { at, zone: Zone::None, digits: 9 }
    }
}

/// The value of a locator of an internal LOB, and whether it is open, temporary and still valid.
/// PL/SQL copies it when one locator is assigned to another (measured on Oracle Database Free
/// 23.26.4: the copy has the openness of the source at the assignment, and changes after the
/// assignment do not show in the other).
#[derive(Clone, Debug, PartialEq)]
pub struct Lob {
    pub kind: LobType,
    /// Bytes of a BLOB (0 to 255), characters of a CLOB or an NCLOB.
    pub units: Vec<u32>,
    /// OPEN: `Some(true)` for READ WRITE, `Some(false)` for READ ONLY, `None` for closed.
    pub open: Option<bool>,
    pub temp: bool,
    /// FREETEMPORARY freed it: its locator is invalid.
    pub valid: bool,
}

/// The elements of a collection.
#[derive(Clone, Debug, PartialEq)]
pub enum Collection {
    /// A varray or a nested table: the elements 1 to its internal size; `None` is one which
    /// DELETE took away and whose place it keeps (LR 23, ch. 6, "DELETE Collection Method").
    Array(Vec<Option<Value>>),
    /// An associative array indexed by PLS_INTEGER, in the order of its indexes.
    ByInteger(BTreeMap<i32, Value>),
    /// An associative array indexed by string, in the order of the bytes of its keys: NLS_SORT
    /// BINARY, that of NLS_LANGUAGE AMERICAN (LR 23, ch. 6, "Associative Arrays"; measured: ' ' <
    /// 'A' < 'a' < 'b', and '10' < '5').
    ByText(BTreeMap<String, Value>),
}

/// A RECORD type (LR 23, ch. 6, "RECORD Types"; ch. 14, "Record Variable Declaration"). Each
/// definition is a type of its own, which no other is, even with the same fields ("Assigning One
/// Record Variable to Another"): `id` tells them apart.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordType {
    pub id: u32,
    pub name: String,
    pub fields: Vec<Field>,
}

/// A field of a RECORD type, with its initial value, which is NULL if it has none.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub name: String,
    pub data_type: Type,
    pub not_null: bool,
    pub value: Option<crate::ast::Expr>,
}

/// What a collection type is (LR 23, ch. 14, "Collection Variable Declaration").
#[derive(Clone, Debug, PartialEq)]
pub enum CollectionKind {
    /// An associative array, by PLS_INTEGER or by a VARCHAR2 of at most `Some(size)` bytes.
    Associative { by_text: Option<u32> },
    /// A varray of at most this many elements.
    Varray { limit: u32 },
    NestedTable,
}

/// A collection type: `id` tells apart two of the same elements ("Data Type Compatibility").
#[derive(Clone, Debug, PartialEq)]
pub struct CollectionType {
    pub id: u32,
    pub name: String,
    pub kind: CollectionKind,
    pub element: Type,
    /// NOT NULL of the elements.
    pub not_null: bool,
    /// Where TABLE or VARRAY of its definition is (the default for a type which Oracle defines):
    /// errors of the type itself are there (measured on Oracle Free 23.26.4: PLS-00667 and
    /// PLS-00707 of FORALL ... VALUES OF).
    pub defined: crate::ast::Pos,
}

/// The family of a type, for whether a value fits it without a conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Number,
    Text,
    /// A RAW which no variable or conversion has fixed the type of: SYS_GUID (measured: a RAW
    /// goes into a VARCHAR2, a CHAR and a RAW of enough length, and into a NUMBER, a DATE, a
    /// BOOLEAN or a CLOB it is PLS-00382).
    Raw,
    Boolean,
    /// DATE and TIMESTAMP.
    Datetime,
    YearMonth,
    DaySecond,
    /// A cursor variable (REF CURSOR or SYS_REFCURSOR).
    Cursor,
    /// A LOB or BFILE locator, of its kind.
    Lob(LobType),
    /// A collection, of the type with this id: it fits only that type.
    Composite(u32),
    /// A record: its type and the shape of its fields. A record of a %ROWTYPE or of a cursor FOR
    /// loop (id in the high half) fits a record of the same shape, also one of a TYPE definition
    /// (measured on Oracle Database Free 23.26.4: LR 23, ch. 6, "Data Type Compatibility").
    Record { id: u32, shape: u64 },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    /// NUMBER with its precision and scale, if it has them; `whole` is the name of a type of whole numbers without a size, which only CAST tells
    /// apart (measured).
    Number { precision: Option<u32>, scale: Option<i32>, whole: Option<Whole> },
    /// PLS_INTEGER, BINARY_INTEGER, SIMPLE_INTEGER and their subtypes with a range: `wrap` for
    /// SIMPLE_INTEGER; `not_null` for SIMPLE_INTEGER and NATURALN and POSITIVEN; `binary` for the name BINARY_INTEGER, which is the same
    /// type but for CAST (measured).
    Integer { wrap: bool, min: i32, max: i32, not_null: bool, binary: bool },
    /// VARCHAR2 of at most this many bytes or characters.
    Varchar2 { size: u32, chars: bool },
    /// CHAR of this many bytes or characters; a variable holds it blank-padded.
    Char { size: u32, chars: bool },
    /// NVARCHAR2 of at most this many characters, in the national character set (measured:
    /// NVARCHAR2(5) takes 'ééé' but not 'abcdef', and LENGTHB('abc') is 6).
    Nvarchar2 { size: u32 },
    /// NCHAR of this many characters, blank-padded with spaces, in the national character set.
    Nchar { size: u32 },
    /// RAW of this many bytes; a value is its hexadecimal characters in upper case (measured:
    /// RAW(3) := 'A1B2C3' has length 6 and rawtohex A1B2C3; RAW(3) := 'ABC' is 0ABC).
    Raw { size: u32 },
    /// ROWID: a value is its characters, as a text; it is a type of its own, which RAW does not
    /// fit and which does not fit RAW (measured on Oracle Free 23.26.4: PLS-00382 for ROWID and
    /// RAW into one another, ORA-00932 for a ROWID column into a RAW field; a ROWID field of a
    /// cursor%ROWTYPE is compatible with a VARCHAR2 field and not with a RAW one).
    Rowid,
    Boolean,
    /// BINARY_FLOAT, and SIMPLE_FLOAT with `not_null` (LR 23, ch. 3, "Additional PL/SQL
    /// Subtypes of BINARY_FLOAT and BINARY_DOUBLE").
    BinaryFloat { not_null: bool },
    /// BINARY_DOUBLE, and SIMPLE_DOUBLE with `not_null`.
    BinaryDouble { not_null: bool },
    Date,
    /// TIMESTAMP with the digits of the fraction of its seconds, 6 if not given.
    Timestamp { precision: u32 },
    /// TIMESTAMP WITH TIME ZONE, with the digits of its fraction, 6 if not given.
    TimestampTz { precision: u32 },
    /// TIMESTAMP WITH LOCAL TIME ZONE, with the digits of its fraction, 6 if not given.
    TimestampLtz { precision: u32 },
    /// INTERVAL YEAR TO MONTH with the digits of its years, 2 if not given.
    YearMonth { precision: u32 },
    /// INTERVAL DAY TO SECOND with the digits of its days, 2 if not given, and of the fraction
    /// of its seconds, 6 if not given (SQL Language Reference 23, 2-20, 2-21).
    DaySecond { day: u32, fraction: u32 },
    Record(Rc<RecordType>),
    Collection(Rc<CollectionType>),
    /// A cursor variable (REF CURSOR or SYS_REFCURSOR), weak (`row` None) or strong (`row` its
    /// RETURN record type); `id` tells two strong cursor types apart, and is 0 for SYS_REFCURSOR.
    RefCursor { id: u32, row: Option<Rc<RecordType>> },
    /// A locator of a LOB or a BFILE.
    Lob(LobType),
}

/// The types of whole numbers which are a NUMBER: INTEGER and INT; SMALLINT; DECIMAL, DEC and NUMERIC without a size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whole {
    Integer,
    Smallint,
    Decimal,
}

impl Type {
    /// NUMBER without a precision.
    pub const NUMBER: Type = Type::Number { precision: None, scale: None, whole: None };

    pub fn family(&self) -> Family {
        match self {
            Type::Number { .. } | Type::Integer { .. } | Type::BinaryFloat { .. } | Type::BinaryDouble { .. } => Family::Number,
            Type::Varchar2 { .. } | Type::Char { .. } | Type::Raw { .. } | Type::Rowid | Type::Nvarchar2 { .. } | Type::Nchar { .. } => Family::Text,
            Type::Boolean => Family::Boolean,
            Type::Date | Type::Timestamp { .. } | Type::TimestampTz { .. } | Type::TimestampLtz { .. } => Family::Datetime,
            Type::YearMonth { .. } => Family::YearMonth,
            Type::DaySecond { .. } => Family::DaySecond,
            Type::RefCursor { .. } => Family::Cursor,
            Type::Lob(k) => Family::Lob(*k),
            Type::Record(r) => Family::Record { id: r.id, shape: r.shape() },
            Type::Collection(c) => Family::Composite(c.id),
        }
    }

    /// NOT NULL by its type, as SIMPLE_INTEGER, NATURALN and POSITIVEN are.
    pub fn not_null(&self) -> bool {
        matches!(self, Type::Integer { not_null: true, .. } | Type::BinaryFloat { not_null: true } | Type::BinaryDouble { not_null: true })
    }

    /// What of the type tells a compatible record field: its kind, without a length or a
    /// precision (measured: table columns of different lengths and NUMBER precisions are
    /// compatible, and CHAR and VARCHAR2 too).
    pub fn shape_tag(&self) -> String {
        match self {
            Type::Number { .. } | Type::Integer { .. } => "N".into(),
            Type::Varchar2 { .. } | Type::Char { .. } | Type::Rowid => "T".into(),
            // NCHAR and NVARCHAR2 fields are compatible with each other, and not with CHAR or
            // VARCHAR2 fields (measured on Oracle Free 23.26.4: PLS-00382 both ways).
            Type::Nvarchar2 { .. } | Type::Nchar { .. } => "NT".into(),
            Type::Raw { .. } => "R".into(),
            // Not measured against NUMBER fields, so fields of their own kinds.
            Type::BinaryFloat { .. } => "BF".into(),
            Type::BinaryDouble { .. } => "BD".into(),
            Type::Boolean => "B".into(),
            Type::Date | Type::Timestamp { .. } => "D".into(),
            // Not measured against TIMESTAMP fields, so fields of their own kinds.
            Type::TimestampTz { .. } => "DZ".into(),
            Type::TimestampLtz { .. } => "DL".into(),
            Type::YearMonth { .. } => "YM".into(),
            Type::DaySecond { .. } => "DS".into(),
            Type::Record(r) => format!("R{:x}", r.shape()),
            Type::Collection(c) => format!("C{:x}", c.id),
            Type::RefCursor { .. } => "CUR".into(),
            // Not measured between LOB kinds in records, so each kind a field of its own kind.
            Type::Lob(k) => format!("L{k:?}"),
        }
    }
}

/// An identity of the shape of a record, the kinds of its fields in order.
pub fn shape_hash(shape: &str) -> u64 {
    let mut h: u64 = 14_695_981_039_346_656_037;
    for b in shape.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(1_099_511_628_211);
    }
    h
}

impl RecordType {
    pub fn shape(&self) -> u64 {
        let mut shape = String::new();
        for f in &self.fields {
            shape.push_str(&f.data_type.shape_tag());
            shape.push(';');
        }
        shape_hash(&shape)
    }
}

impl Value {
    pub fn family(&self) -> Option<Family> {
        match self {
            Value::Null => None,
            Value::Number(_) | Value::Integer(..) | Value::Float(_) | Value::Double(_) => Some(Family::Number),
            Value::Text(_) | Value::Char(_) | Value::NText(_) | Value::NChar(_) => Some(Family::Text),
            Value::Boolean(_) => Some(Family::Boolean),
            Value::Date(_) | Value::Timestamp(..) => Some(Family::Datetime),
            Value::YearMonth(_) => Some(Family::YearMonth),
            Value::DaySecond(_) => Some(Family::DaySecond),
            Value::Cursor(_) => Some(Family::Cursor),
            Value::Lob(l) => Some(Family::Lob(l.kind)),
            Value::Undefined(v) => v.family(),
            // Of the type of the variable which has it, which the value does not tell.
            Value::Record(_) | Value::Collection(_) => None,
        }
    }

    /// Whether it, or a part of it, is [`Value::Undefined`].
    pub(crate) fn has_undefined(&self) -> bool {
        match self {
            Value::Undefined(_) => true,
            Value::Record(fields) => fields.iter().any(Value::has_undefined),
            Value::Collection(Collection::Array(items)) => items.iter().flatten().any(Value::has_undefined),
            Value::Collection(Collection::ByInteger(items)) => items.values().any(Value::has_undefined),
            Value::Collection(Collection::ByText(items)) => items.values().any(Value::has_undefined),
            _ => false,
        }
    }

    /// Makes it undefined, a record field by field, as one of them can get a value alone.
    pub(crate) fn undefine(&mut self) {
        match self {
            Value::Undefined(_) => {}
            Value::Record(fields) => fields.iter_mut().for_each(Value::undefine),
            v => *v = Value::Undefined(Box::new(std::mem::replace(v, Value::Null))),
        }
    }

    /// Takes what was left as its value.
    pub(crate) fn define(&mut self) {
        match self {
            Value::Undefined(v) => {
                let mut left = std::mem::replace(&mut **v, Value::Null);
                left.define();
                *self = left;
            }
            Value::Record(fields) => fields.iter_mut().for_each(Value::define),
            Value::Collection(Collection::Array(items)) => items.iter_mut().flatten().for_each(Value::define),
            Value::Collection(Collection::ByInteger(items)) => items.values_mut().for_each(Value::define),
            Value::Collection(Collection::ByText(items)) => items.values_mut().for_each(Value::define),
            _ => {}
        }
    }

    /// NULL, or the empty literal '', which is NULL in every context but a CHAR.
    pub fn is_null_like(&self) -> bool {
        matches!(self, Value::Null) || matches!(self, Value::Text(s) | Value::Char(s) | Value::NText(s) | Value::NChar(s) if s.is_empty())
    }

    /// The text of a value which is of the TEXT family.
    pub fn text_of(&self) -> Option<&str> {
        match self {
            Value::Text(s) | Value::Char(s) | Value::NText(s) | Value::NChar(s) => Some(s),
            _ => None,
        }
    }

    pub fn text(s: String) -> Value {
        if s.is_empty() {
            Value::Null
        } else {
            Value::Text(s)
        }
    }

    /// An NVARCHAR2 value.
    pub fn ntext(s: String) -> Value {
        if s.is_empty() {
            Value::Null
        } else {
            Value::NText(s)
        }
    }

    /// Whether the text of the value is in the national character set (NVARCHAR2 or NCHAR).
    pub fn national(&self) -> bool {
        matches!(self, Value::NText(_) | Value::NChar(_))
    }
}
