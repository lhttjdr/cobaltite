//! DBMS_LOB: the subprograms of the package of the PL/SQL Packages and Types Reference 23 ("PTR"),
//! chapter DBMS_LOB, which work on the internal LOBs of a block: temporary BLOBs, CLOBs and
//! NCLOBs. What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4; the
//! cases are in crates/cobaltite-plsql/tests/cases/dbms_lob.toml (docs/evidence/plsql.md, "PL/SQL:
//! DBMS_LOB on Oracle Database Free 23.26").

use super::*;

/// A procedure of DBMS_LOB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Procedure {
    CreateTemporary,
    FreeTemporary,
    Open,
    Close,
    Read,
    Write,
    WriteAppend,
    Append,
    Erase,
    Trim,
    Copy,
}

/// A function of DBMS_LOB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Function {
    IsOpen,
    GetLength,
    Substr,
    Instr,
    Compare,
}

/// What a name in DBMS_LOB is.
pub(super) enum Named<'n> {
    Procedure(Procedure),
    Function(Function),
    Package,
    Unknown(&'n Name),
    NotYet(&'static str),
}

/// The part of a name after DBMS_LOB or SYS.DBMS_LOB, unless a declaration hides it.
fn of_package<'n>(m: &Machine, name: &'n [Name]) -> Option<&'n [Name]> {
    if m.find(&name[..1]).is_some() {
        return None;
    }
    match name {
        [p, rest @ ..] if p.text == "DBMS_LOB" => Some(rest),
        [s, p, rest @ ..] if s.text == "SYS" && p.text == "DBMS_LOB" => Some(rest),
        _ => None,
    }
}

fn procedure_named(s: &str) -> Option<Procedure> {
    Some(match s {
        "CREATETEMPORARY" => Procedure::CreateTemporary,
        "FREETEMPORARY" => Procedure::FreeTemporary,
        "OPEN" => Procedure::Open,
        "CLOSE" => Procedure::Close,
        "READ" => Procedure::Read,
        "WRITE" => Procedure::Write,
        "WRITEAPPEND" => Procedure::WriteAppend,
        "APPEND" => Procedure::Append,
        "ERASE" => Procedure::Erase,
        "TRIM" => Procedure::Trim,
        "COPY" => Procedure::Copy,
        _ => return None,
    })
}

fn function_named(s: &str) -> Option<Function> {
    Some(match s {
        "ISOPEN" => Function::IsOpen,
        "GETLENGTH" => Function::GetLength,
        "SUBSTR" => Function::Substr,
        "INSTR" => Function::Instr,
        "COMPARE" => Function::Compare,
        _ => return None,
    })
}

/// The other subprograms of DBMS_LOB (PL/SQL Packages and Types Reference 19, DBMS_LOB, "Summary of DBMS_LOB Subprograms"), which the
/// package has, so that a call is no PLS-00302.
const NOT_DONE: &[&str] = &[
    "CLOB2FILE", "CONVERTTOBLOB", "CONVERTTOCLOB", "COPY_DBFS_LINK", "COPY_FROM_DBFS_LINK", "DBFS_LINK_GENERATE_PATH", "FILECLOSE", "FILECLOSEALL",
    "FILEEXISTS", "FILEGETNAME", "FILEISOPEN", "FILEOPEN", "FRAGMENT_DELETE", "FRAGMENT_INSERT", "FRAGMENT_MOVE", "FRAGMENT_REPLACE", "GETCHUNKSIZE",
    "GETCONTENTTYPE", "GETOPTIONS", "GET_DBFS_LINK", "GET_DBFS_LINK_STATE", "GET_STORAGE_LIMIT", "ISREMOTE", "ISSECUREFILE", "ISTEMPORARY",
    "LOADBLOBFROMFILE", "LOADCLOBFROMFILE", "LOADFROMFILE", "MOVE_TO_DBFS_LINK", "SETCONTENTTYPE", "SETOPTIONS", "SET_DBFS_LINK",
];

pub(super) fn named<'n>(m: &Machine, name: &'n [Name]) -> Option<Named<'n>> {
    Some(match of_package(m, name)? {
        [] => Named::Package,
        [one] => {
            if let Some(p) = procedure_named(&one.text) {
                Named::Procedure(p)
            } else if let Some(f) = function_named(&one.text) {
                Named::Function(f)
            } else if NOT_DONE.contains(&one.text.as_str()) {
                Named::NotYet("a subprogram of DBMS_LOB which this interpreter does not have")
            } else {
                Named::Unknown(one)
            }
        }
        _ => Named::NotYet("a name of three parts after DBMS_LOB"),
    })
}

pub(super) fn is_procedure(m: &Machine, name: &[Name]) -> bool {
    matches!(named(m, name), Some(Named::Procedure(_)))
}

pub(super) fn function(m: &Machine, name: &[Name]) -> Option<Function> {
    match named(m, name)? {
        Named::Function(f) => Some(f),
        _ => None,
    }
}

/// The constant of DBMS_LOB which this name is (PTR 23, DBMS_LOB Constants).
pub(super) fn constant(m: &Machine, name: &[Name]) -> Option<Value> {
    let [one] = of_package(m, name)? else { return None };
    let small = |n: i32| Some(Value::Integer(n, false));
    match one.text.as_str() {
        "FILE_READONLY" | "LOB_READONLY" => small(0),
        "LOB_READWRITE" => small(1),
        "SESSION" => small(10),
        "CALL" => small(12),
        "LOBMAXSIZE" => Number::parse("18446744073709551615").map(Value::Number),
        _ => None,
    }
}

/// Whether a name is of DBMS_LOB: a subprogram, a constant or the package.
pub(super) fn known(m: &Machine, name: &[Name]) -> bool {
    named(m, name).is_some() || constant(m, name).is_some()
}

/// The family of the value of a function of DBMS_LOB.
pub(super) fn family(m: &Machine, name: &[Name]) -> Option<Family> {
    Some(match function(m, name)? {
        Function::Substr => Family::Text,
        _ => Family::Number,
    })
}

impl Procedure {
    pub(super) fn name(self) -> &'static str {
        match self {
            Procedure::CreateTemporary => "CREATETEMPORARY",
            Procedure::FreeTemporary => "FREETEMPORARY",
            Procedure::Open => "OPEN",
            Procedure::Close => "CLOSE",
            Procedure::Read => "READ",
            Procedure::Write => "WRITE",
            Procedure::WriteAppend => "WRITEAPPEND",
            Procedure::Append => "APPEND",
            Procedure::Erase => "ERASE",
            Procedure::Trim => "TRIM",
            Procedure::Copy => "COPY",
        }
    }

    fn arity(self) -> (usize, usize) {
        match self {
            Procedure::CreateTemporary => (2, 3),
            Procedure::FreeTemporary | Procedure::Close => (1, 1),
            Procedure::Open | Procedure::Trim | Procedure::Append => (2, 2),
            Procedure::WriteAppend => (3, 3),
            Procedure::Read | Procedure::Write => (4, 4),
            Procedure::Erase => (2, 3),
            Procedure::Copy => (3, 5),
        }
    }

    /// The parameters which are IN OUT or OUT: they must be variables.
    pub(super) fn targets(self) -> &'static [usize] {
        match self {
            Procedure::Read => &[1, 3],
            Procedure::Erase => &[0, 1],
            _ => &[0],
        }
    }
}

impl Function {
    pub(super) fn name(self) -> &'static str {
        match self {
            Function::IsOpen => "ISOPEN",
            Function::GetLength => "GETLENGTH",
            Function::Substr => "SUBSTR",
            Function::Instr => "INSTR",
            Function::Compare => "COMPARE",
        }
    }

    fn arity(self) -> (usize, usize) {
        match self {
            Function::IsOpen | Function::GetLength => (1, 1),
            Function::Substr => (1, 3),
            Function::Instr => (2, 4),
            Function::Compare => (2, 5),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LobK {
    Blob,
    Clob,
    Bfile,
}

fn norm(kind: LobType) -> LobK {
    match kind {
        LobType::Blob => LobK::Blob,
        LobType::Clob | LobType::Nclob => LobK::Clob,
        LobType::Bfile => LobK::Bfile,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArgClass {
    LobK(LobK),
    Text,
    Null,
    Other,
}

/// What an argument is for a parameter of a LOB type. A text goes into a CLOB and a RAW into a BLOB (PL/SQL User's Guide 10.2, Table 3-1).
fn arg_class(m: &Machine, e: &Expr) -> ArgClass {
    if matches!(e.kind, ExprKind::Null) {
        return ArgClass::Null;
    }
    if let ExprKind::Text(t) = &e.kind {
        return if t.is_empty() { ArgClass::Null } else { ArgClass::Text };
    }
    match composite::type_of(m, e) {
        Some(Type::Lob(k)) => ArgClass::LobK(norm(k)),
        Some(Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. }) => ArgClass::Text,
        Some(Type::Raw { .. }) => ArgClass::LobK(LobK::Blob),
        Some(_) => ArgClass::Other,
        None if match_type_of_expr(m, e) == MatchType::Raw => ArgClass::LobK(LobK::Blob),
        None => match family_of(m, e) {
            None => ArgClass::Null,
            Some(Family::Text) => ArgClass::Text,
            Some(Family::Lob(k)) => ArgClass::LobK(norm(k)),
            _ => ArgClass::Other,
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BufferClass {
    /// They convert to one another.
    Raw,
    Text,
    /// Converts to a VARCHAR2 and not to a RAW: a CLOB, a number, a datetime, a ROWID.
    Characters,
    /// Converts to a RAW and not to a VARCHAR2: a BLOB.
    Bytes,
    Unknown,
    Other,
}

/// What an argument is for a buffer or a pattern, which is a VARCHAR2 for a CLOB and a RAW for a BLOB, by the implicit conversions of
/// PL/SQL (PL/SQL User's Guide 10.2, Table 3-1).
fn buffer_class(m: &Machine, e: &Expr) -> BufferClass {
    if matches!(e.kind, ExprKind::Null) || matches!(&e.kind, ExprKind::Text(t) if t.is_empty()) {
        return BufferClass::Unknown;
    }
    if matches!(e.kind, ExprKind::Text(_)) {
        return BufferClass::Text;
    }
    let of_family = |f: Family| match f {
        Family::Text => BufferClass::Text,
        Family::Raw => BufferClass::Raw,
        Family::Lob(LobType::Clob | LobType::Nclob) | Family::Number | Family::Datetime | Family::YearMonth | Family::DaySecond => BufferClass::Characters,
        Family::Lob(LobType::Blob) => BufferClass::Bytes,
        _ => BufferClass::Other,
    };
    match composite::type_of(m, e) {
        Some(Type::Raw { .. }) => BufferClass::Raw,
        Some(Type::Rowid) => BufferClass::Characters,
        Some(t) => of_family(t.family()),
        None => family_of(m, e).map_or(BufferClass::Unknown, of_family),
    }
}

/// Whether the buffer of READ is a variable whose conversion from the VARCHAR2 or RAW of the parameter is not done, as no page tells how long
/// the value of the parameter can be there.
pub(super) fn read_into_another_type(m: &Machine, args: &[Expr]) -> bool {
    args.get(3).and_then(|e| composite::type_of(m, e)).is_some_and(|t| !matches!(t, Type::Raw { .. } | Type::Varchar2 { .. } | Type::Char { .. }))
}

/// The kinds of LOB of the overloads of a subprogram, its LOB parameters (their index and
/// whether they are IN OUT) and where its buffer and pattern are (if it has one).
type Signature = (&'static [LobK], &'static [(usize, bool)], Option<(usize, Option<usize>)>);

fn signature_proc(p: Procedure) -> Signature {
    use LobK::*;
    match p {
        Procedure::CreateTemporary | Procedure::FreeTemporary | Procedure::Erase | Procedure::Trim | Procedure::Open | Procedure::Close => {
            (if p == Procedure::CreateTemporary || p == Procedure::FreeTemporary || p == Procedure::Erase || p == Procedure::Trim { &[Blob, Clob] } else { &[Blob, Clob, Bfile] }, &[(0, true)], None)
        }
        Procedure::Read => (&[Blob, Clob, Bfile], &[(0, false)], Some((3, None))),
        Procedure::Write => (&[Blob, Clob], &[(0, true)], Some((3, None))),
        Procedure::WriteAppend => (&[Blob, Clob], &[(0, true)], Some((2, None))),
        Procedure::Append | Procedure::Copy => (&[Blob, Clob], &[(0, true), (1, false)], None),
    }
}

fn signature_func(f: Function) -> Signature {
    use LobK::*;
    match f {
        Function::IsOpen | Function::GetLength | Function::Substr => (&[Blob, Clob, Bfile], &[(0, false)], None),
        Function::Instr => (&[Blob, Clob, Bfile], &[(0, false)], Some((1, Some(1)))),
        Function::Compare => (&[Blob, Clob, Bfile], &[(0, false), (1, false)], None),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wrong {
    Types,
    Ambiguous,
}

/// Chooses the overload of a subprogram for these arguments, and tells whether the arguments fit.
fn select(m: &Machine, least: usize, most: usize, kinds: &[LobK], lobs: &[(usize, bool)], buffer: Option<(usize, Option<usize>)>, args: &[Expr]) -> Result<LobK, Wrong> {
    if args.len() < least || args.len() > most {
        return Err(Wrong::Types);
    }
    let mut cands: Vec<LobK> = kinds.to_vec();
    for &(i, _) in lobs {
        match arg_class(m, &args[i]) {
            ArgClass::LobK(k) => cands.retain(|c| *c == k),
            ArgClass::Text => cands.retain(|c| *c == LobK::Clob),
            ArgClass::Null => {}
            ArgClass::Other => cands.clear(),
        }
    }
    if cands.len() > 1 {
        if let Some((idx, _)) = buffer {
            let b = buffer_class(m, &args[idx]);
            if matches!(b, BufferClass::Raw | BufferClass::Bytes) {
                let kept: Vec<LobK> = cands.iter().copied().filter(|k| matches!(k, LobK::Blob | LobK::Bfile)).collect();
                if !kept.is_empty() {
                    cands = kept;
                }
            } else if matches!(b, BufferClass::Text | BufferClass::Characters) {
                let kept: Vec<LobK> = cands.iter().copied().filter(|k| *k == LobK::Clob).collect();
                if !kept.is_empty() {
                    cands = kept;
                }
            }
        }
    }
    if cands.is_empty() {
        return Err(Wrong::Types);
    }
    if cands.len() > 1 {
        return Err(Wrong::Ambiguous);
    }
    Ok(cands[0])
}

/// The scalar (non-LOB) parameters of a subprogram: index and what it takes.
#[derive(Clone, Copy)]
enum Scalar {
    Number,
    Boolean,
    Buffer,
    Pattern,
}

fn scalar_fits(m: &Machine, e: &Expr, s: Scalar, kind: LobK) -> bool {
    match s {
        Scalar::Number => matches!(family_of(m, e), None | Some(Family::Number | Family::Text)),
        Scalar::Boolean => matches!(family_of(m, e), None | Some(Family::Boolean)),
        Scalar::Buffer | Scalar::Pattern => match buffer_class(m, e) {
            BufferClass::Raw | BufferClass::Text | BufferClass::Unknown => true,
            BufferClass::Characters => kind == LobK::Clob,
            BufferClass::Bytes => kind != LobK::Clob,
            BufferClass::Other => false,
        },
    }
}

fn scalar_args(p: Procedure) -> &'static [(usize, Scalar)] {
    use Procedure::*;
    match p {
        CreateTemporary => &[(1, Scalar::Boolean), (2, Scalar::Number)],
        FreeTemporary | Close => &[],
        Open => &[(1, Scalar::Number)],
        Read => &[(1, Scalar::Number), (2, Scalar::Number), (3, Scalar::Buffer)],
        Write => &[(1, Scalar::Number), (2, Scalar::Number), (3, Scalar::Buffer)],
        WriteAppend => &[(1, Scalar::Number), (2, Scalar::Buffer)],
        Append => &[],
        Erase => &[(1, Scalar::Number), (2, Scalar::Number)],
        Trim => &[(1, Scalar::Number)],
        Copy => &[(2, Scalar::Number), (3, Scalar::Number), (4, Scalar::Number)],
    }
}

fn scalar_args_function(f: Function) -> &'static [(usize, Scalar)] {
    use Function::*;
    match f {
        IsOpen | GetLength => &[],
        Substr => &[(1, Scalar::Number), (2, Scalar::Number)],
        Instr => &[(1, Scalar::Pattern), (2, Scalar::Number), (3, Scalar::Number)],
        Compare => &[(2, Scalar::Number), (3, Scalar::Number), (4, Scalar::Number)],
    }
}

fn wrong_of(name: &str, w: Wrong) -> (u32, String) {
    match w {
        Wrong::Types => (306, format!("wrong number or types of arguments in call to '{name}'")),
        Wrong::Ambiguous => (307, format!("too many declarations of '{name}' match this call")),
    }
}

pub(super) fn wrong_procedure(m: &Machine, p: Procedure, args: &[Expr]) -> Option<(u32, String)> {
    let (kinds, lobs, buffer) = signature_proc(p);
    let (least, most) = p.arity();
    let selected = select(m, least, most, kinds, lobs, buffer, args).map_err(|w| wrong_of(p.name(), w));
    let kind = match selected {
        Ok(k) => k,
        Err(e) => return Some(e),
    };
    if scalar_args(p).iter().any(|&(i, s)| i < args.len() && !scalar_fits(m, &args[i], s, kind)) {
        return Some(wrong_of(p.name(), Wrong::Types));
    }
    // Two LOB arguments of APPEND, COPY and COMPARE have the same kind.
    for &(i, _) in lobs {
        if let ArgClass::LobK(k) = arg_class(m, &args[i]) {
            if k != kind {
                return Some(wrong_of(p.name(), Wrong::Types));
            }
        }
    }
    None
}

pub(super) fn wrong_function(m: &Machine, f: Function, args: &[Expr]) -> Option<(u32, String)> {
    let (kinds, lobs, buffer) = signature_func(f);
    let (least, most) = f.arity();
    let selected = select(m, least, most, kinds, lobs, buffer, args).map_err(|w| wrong_of(f.name(), w));
    let kind = match selected {
        Ok(k) => k,
        Err(e) => return Some(e),
    };
    if scalar_args_function(f).iter().any(|&(i, s)| i < args.len() && !scalar_fits(m, &args[i], s, kind)) {
        return Some(wrong_of(f.name(), Wrong::Types));
    }
    for &(i, _) in lobs {
        if let ArgClass::LobK(k) = arg_class(m, &args[i]) {
            if k != kind {
                return Some(wrong_of(f.name(), Wrong::Types));
            }
        }
    }
    None
}

/// A variable of another type than a LOB for a parameter IN OUT of a LOB type, which Oracle takes and changes (measured) and this interpreter not yet.
pub(super) fn changes_no_lob(m: &Machine, p: Procedure, args: &[Expr]) -> Option<String> {
    let e = signature_proc(p).1.iter().filter(|(_, changed)| *changed).filter_map(|(i, _)| args.get(*i)).find(|e| composite::type_of(m, e).is_some_and(|t| !matches!(t, Type::Lob(_))))?;
    Some(format!("a variable of another type than a LOB for DBMS_LOB.{} (line {}, column {}), which changes it. Use a variable of CLOB or BLOB", p.name(), e.at.line, e.at.column))
}

// ---------------------------------------------------------------------------------------------
// Running

fn invalid_lob(at: Pos) -> Stop {
    value_error(Some("invalid LOB locator specified: ORA-22275"), at)
}

pub(super) fn freed_lob(at: Pos) -> Stop {
    raised(22275, "ORA-22275: invalid LOB locator specified", at)
}

fn bad_arg(position: usize, at: Pos) -> Stop {
    raised(21560, &format!("ORA-21560: argument at position {position} is null, invalid, or out of range"), at)
}

fn readonly(at: Pos) -> Stop {
    raised(24823, "ORA-24823: The write operation is not allowed for read-only LOB", at)
}

fn filler(kind: LobType) -> u32 {
    if kind == LobType::Blob { 0 } else { ' ' as u32 }
}

fn chars_units(s: &str) -> Vec<u32> {
    s.chars().map(u32::from).collect()
}

pub(super) fn units_text(units: &[u32]) -> String {
    units.iter().filter_map(|&u| char::from_u32(u)).collect()
}

fn units_hex(units: &[u32]) -> String {
    units.iter().map(|u| format!("{:02X}", *u as u8)).collect()
}

/// The bytes of hexadecimal characters, odd in front with a 0: the conversion of a VARCHAR2 to
/// a RAW (measured: RAW(3) := 'ABC' is 0ABC).
fn hex_units(s: &str) -> Option<Vec<u32>> {
    let upper = s.to_ascii_uppercase();
    if !upper.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let hex = if upper.len() % 2 == 1 { format!("0{upper}") } else { upper };
    Some((0..hex.len() / 2).map(|i| u32::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap_or(0)).collect())
}

/// The LOB which a procedure changes. "You cannot use the locator returned from this function as a parameter to the DBMS_LOB package" (SQL
/// Language Reference 19, ch. 7, EMPTY_BLOB, EMPTY_CLOB): that is ORA-22275, as of a freed LOB (measured: WRITEAPPEND, WRITE, TRIM, ERASE,
/// APPEND, COPY and OPEN with LOB_READWRITE). CLOSE, FREETEMPORARY and OPEN with another mode take it. Where the LOB is only read, it is one without characters or bytes (measured: APPEND, COPY, READ, GETLENGTH, INSTR, COMPARE).
fn require_lob(v: &Value, at: Pos) -> Done<Lob> {
    match v {
        Value::Null => Err(invalid_lob(at)),
        Value::Lob(l) if l.valid && !l.temp => Err(freed_lob(at)),
        Value::Lob(l) => {
            if l.valid {
                Ok(l.clone())
            } else {
                Err(freed_lob(at))
            }
        }
        _ => Err(invalid_lob(at)),
    }
}

fn input_lob(v: &Value, at: Pos) -> Done<Lob> {
    match v {
        Value::Null => Err(invalid_lob(at)),
        Value::Lob(l) => {
            if l.valid {
                Ok(l.clone())
            } else {
                Err(freed_lob(at))
            }
        }
        Value::Text(s) | Value::Char(s) | Value::NText(s) | Value::NChar(s) => Ok(Lob { kind: LobType::Clob, units: chars_units(s), open: None, temp: true, valid: true }),
        _ => Err(invalid_lob(at)),
    }
}

/// A function's LOB argument: NULL gives NULL to the caller.
fn function_lob(v: &Value, at: Pos) -> Done<Option<Lob>> {
    match v {
        Value::Null => Ok(None),
        Value::Lob(l) if l.valid => Ok(Some(l.clone())),
        Value::Lob(_) => Err(freed_lob(at)),
        Value::Text(s) | Value::Char(s) | Value::NText(s) | Value::NChar(s) => Ok(Some(Lob { kind: LobType::Clob, units: chars_units(s), open: None, temp: true, valid: true })),
        _ => Err(invalid_lob(at)),
    }
}

/// A number parameter, an INTEGER of PL/SQL (rounded, as an assignment to INTEGER).
fn integer_arg(v: &Value, at: Pos) -> Done<i64> {
    let n = match fitted(v.clone(), &Type::Number { precision: Some(38), scale: Some(0), whole: None }, false, at)? {
        Value::Number(n) => n,
        Value::Integer(i, _) => Number::from_i32(i),
        Value::Null => return Ok(0),
        _ => return Err(Stop::Refused("a value which is no integer in DBMS_LOB".into())),
    };
    n.as_integer().ok_or_else(|| not_yet("a number beyond the integers of this interpreter in DBMS_LOB"))
}

fn place_value(m: &mut Machine, e: &Expr) -> Done<Value> {
    let p = m.place(e)?;
    m.look(p)?;
    Ok(m.variable(p).value.clone())
}

fn set_place(m: &mut Machine, e: &Expr, v: Value, at: Pos) -> Done<()> {
    let p = m.place(e)?;
    let (ty, not_null) = {
        let var = m.variable(p);
        (var.data_type.clone(), var.not_null)
    };
    let v = fitted(v, &ty, not_null, at)?;
    m.variable_mut(p).value = v;
    Ok(())
}

fn set_lob_place(m: &mut Machine, e: &Expr, lob: Lob, at: Pos) -> Done<()> {
    let p = m.place(e)?;
    let ty = m.variable(p).data_type.clone();
    let kind = match ty {
        Type::Lob(k) => k,
        _ => return Err(invalid_lob(at)),
    };
    m.variable_mut(p).value = Value::Lob(Lob { kind, ..lob });
    Ok(())
}

fn check_writable(lob: &Lob, at: Pos) -> Done<()> {
    if lob.open == Some(false) {
        return Err(readonly(at));
    }
    Ok(())
}

fn capacity(m: &Machine, e: &Expr) -> Option<usize> {
    match composite::type_of(m, e) {
        Some(Type::Raw { size }) | Some(Type::Varchar2 { size, .. }) | Some(Type::Char { size, .. }) => Some(size as usize),
        _ => None,
    }
}

fn is_raw_buffer(m: &Machine, e: &Expr) -> bool {
    matches!(composite::type_of(m, e), Some(Type::Raw { .. }))
}

/// The value of a buffer or a pattern, a CLOB as a VARCHAR2 and a BLOB as a RAW.
fn buffer_argument(v: Value, at: Pos) -> Done<Value> {
    for_raw(for_varchar2(v, at)?, at)
}

/// The buffer as the units of the LOB: bytes of a BLOB, characters of a CLOB or NCLOB. A RAW
/// buffer of a character LOB is its hexadecimal characters; a text buffer of a BLOB is
/// hexadecimal characters of bytes (measured: a CLOB written with a RAW '41' gets '41'). A CLOB, a number
/// or a datetime is its text, and a BLOB its bytes ([`buffer_class`]).
fn buffer_units(v: &Value, kind: LobType, at: Pos) -> Done<Vec<u32>> {
    let v = buffer_argument(v.clone(), at)?;
    if v.is_null_like() {
        return Ok(Vec::new());
    }
    let s = as_text(&v, at)?;
    match kind {
        LobType::Blob => hex_units(&s).ok_or_else(|| value_error(Some("hex to raw conversion error"), at)),
        LobType::Clob | LobType::Nclob => Ok(chars_units(&s)),
        LobType::Bfile => Err(Stop::Refused("a BFILE in DBMS_LOB, which the interpreter does not have".into())),
    }
}

/// What a buffer variable receives from READ: a BLOB as its bytes (a RAW, or the hexadecimal
/// characters of a VARCHAR2); a CLOB or NCLOB as its characters (a RAW as their hexadecimal
/// characters).
fn buffer_value(m: &Machine, e: &Expr, units: &[u32], kind: LobType, at: Pos) -> Done<Value> {
    match kind {
        LobType::Blob => Ok(Value::text(units_hex(units))),
        LobType::Clob | LobType::Nclob => {
            let s = units_text(units);
            if is_raw_buffer(m, e) {
                let bytes = hex_units(&s).ok_or_else(|| value_error(Some("hex to raw conversion error"), at))?;
                Ok(Value::text(units_hex(&bytes)))
            } else {
                Ok(Value::text(s))
            }
        }
        LobType::Bfile => Err(Stop::Refused("a BFILE in DBMS_LOB, which the interpreter does not have".into())),
    }
}

impl Machine<'_> {
    /// The value of an argument for a parameter IN of a LOB type, as a LOB where the compilation knows that it is one: a RAW, which has the
    /// value of a text, and a `||` whose CLOB is NULL ([`arg_class`]).
    fn lob_argument(&mut self, e: &Expr, at: Pos) -> Done<Value> {
        let v = self.value(e)?;
        let text = v.text_of().is_some() && !v.is_null_like();
        match arg_class(self, e) {
            ArgClass::LobK(LobK::Blob) if text => fitted(v, &Type::Lob(LobType::Blob), false, at),
            ArgClass::LobK(LobK::Clob) if text => fitted(v, &Type::Lob(LobType::Clob), false, at),
            _ => Ok(v),
        }
    }

    pub(super) fn dbms_lob_procedure(&mut self, p: Procedure, args: &[Expr], at: Pos) -> Done<()> {
        match p {
            Procedure::CreateTemporary => {
                let cache = self.value(&args[1])?;
                if cache.is_null_like() {
                    return Err(value_error(None, at));
                }
                if !matches!(cache, Value::Boolean(_)) {
                    return Err(Stop::Refused("a cache of CREATETEMPORARY which is no BOOLEAN".into()));
                }
                let dur = match args.get(2) {
                    None => 10,
                    Some(e) => {
                        let v = self.value(e)?;
                        if v.is_null_like() {
                            return Err(value_error(None, at));
                        }
                        integer_arg(&v, at)?
                    }
                };
                if dur != 10 && dur != 12 {
                    return Err(bad_arg(3, at));
                }
                let target = self.place(&args[0])?;
                let kind = match self.variable(target).data_type {
                    Type::Lob(k) if k != LobType::Bfile => k,
                    _ => return Err(invalid_lob(at)),
                };
                let lob = Lob { kind, units: Vec::new(), open: None, temp: true, valid: true };
                self.variable_mut(target).value = Value::Lob(lob);
                Ok(())
            }
            Procedure::FreeTemporary => {
                let v = place_value(self, &args[0])?;
                if matches!(&v, Value::Lob(l) if !l.valid) {
                    return Ok(());
                }
                let mut lob = input_lob(&v, at)?;
                // The locator of EMPTY_CLOB() stays as it is: its length is 0 after it (measured).
                if !lob.temp {
                    return Ok(());
                }
                lob.valid = false;
                lob.open = None;
                set_lob_place(self, &args[0], lob, at)
            }
            Procedure::Open => {
                let mut lob = input_lob(&place_value(self, &args[0])?, at)?;
                let mode = self.value(&args[1])?;
                if mode.is_null_like() {
                    return Err(value_error(None, at));
                }
                let mode = integer_arg(&mode, at)?;
                // Measured: also where it is open already.
                if mode == 1 && !lob.temp {
                    return Err(freed_lob(at));
                }
                if lob.open.is_some() {
                    return Err(raised(22293, "ORA-22293: LOB already opened in the same transaction", at));
                }
                // Measured: only LOB_READWRITE (1) opens read-write; every other value opens
                // read-only, without an error.
                lob.open = Some(mode == 1);
                set_lob_place(self, &args[0], lob, at)
            }
            Procedure::Close => {
                let mut lob = input_lob(&place_value(self, &args[0])?, at)?;
                if lob.open.is_none() {
                    return Err(raised(22289, "ORA-22289: cannot perform  operation on an unopened file or LOB", at));
                }
                lob.open = None;
                set_lob_place(self, &args[0], lob, at)
            }
            Procedure::Read => {
                let lob = input_lob(&self.lob_argument(&args[0], at)?, at)?;
                let amount_v = place_value(self, &args[1])?;
                let offset_v = self.value(&args[2])?;
                if amount_v.is_null_like() || offset_v.is_null_like() {
                    return Err(value_error(None, at));
                }
                let amount = integer_arg(&amount_v, at)?;
                let offset = integer_arg(&offset_v, at)?;
                if amount < 1 || amount > 32767 {
                    return Err(bad_arg(2, at));
                }
                if offset < 1 {
                    return Err(bad_arg(3, at));
                }
                if offset as usize > lob.units.len() {
                    return Err(raised(1403, "ORA-01403: no data found", at));
                }
                let start = offset as usize - 1;
                let remaining = lob.units.len() - start;
                let n = (amount as usize).min(remaining);
                // Measured: an amount beyond the end of the LOB reads what is there if it fits
                // the buffer (amount 10, 5 left, VARCHAR2(5): 5); when it does not fit, an
                // amount past the end is ORA-21560, and one within the LOB is ORA-06502
                // "character string buffer too small".
                if lob.kind != LobType::Blob && !is_raw_buffer(self, &args[3]) && lob.units[start..start + n].iter().any(|u| *u > 0x7F) {
                    // The size of the buffer is in bytes of the database character set, the
                    // amount in characters: what Oracle raises where they differ was measured
                    // in AL32UTF8 only (T0455).
                    only_in_al32utf8("DBMS_LOB.READ of characters other than ASCII into a text buffer")?;
                }
                if let Some(cap) = capacity(self, &args[3]) {
                    if n > cap {
                        if amount as usize > remaining {
                            return Err(bad_arg(2, at));
                        }
                        return Err(value_error(Some("character string buffer too small"), at));
                    }
                }
                let read = &lob.units[start..start + n];
                let bv = buffer_value(self, &args[3], read, lob.kind, at)?;
                set_place(self, &args[3], bv, at)?;
                set_place(self, &args[1], Value::Number(Number::from_i32(n as i32)), at)
            }
            Procedure::Write => {
                let mut lob = input_lob(&place_value(self, &args[0])?, at)?;
                if lob.temp {
                    check_writable(&lob, at)?;
                }
                let amount_v = self.value(&args[1])?;
                let offset_v = self.value(&args[2])?;
                if amount_v.is_null_like() || offset_v.is_null_like() {
                    return Err(value_error(None, at));
                }
                let amount = integer_arg(&amount_v, at)?;
                let offset = integer_arg(&offset_v, at)?;
                let bv = self.value(&args[3])?;
                let units = buffer_units(&bv, lob.kind, at)?;
                if amount < 1 || amount > 32767 || amount as usize > units.len() {
                    return Err(bad_arg(2, at));
                }
                if offset < 1 {
                    return Err(bad_arg(3, at));
                }
                // The locator of EMPTY_CLOB(): after the amount (measured).
                if !lob.temp {
                    return Err(freed_lob(at));
                }
                let start = offset as usize - 1;
                let fill = filler(lob.kind);
                let slice = &units[..amount as usize];
                if lob.units.len() < start {
                    lob.units.resize(start, fill);
                }
                let end = start + slice.len();
                if lob.units.len() < end {
                    lob.units.resize(end, fill);
                }
                lob.units[start..end].copy_from_slice(slice);
                set_lob_place(self, &args[0], lob, at)
            }
            Procedure::WriteAppend => {
                let mut lob = require_lob(&place_value(self, &args[0])?, at)?;
                check_writable(&lob, at)?;
                let amount_v = self.value(&args[1])?;
                if amount_v.is_null_like() {
                    return Err(value_error(None, at));
                }
                let amount = integer_arg(&amount_v, at)?;
                let bv = self.value(&args[2])?;
                let units = buffer_units(&bv, lob.kind, at)?;
                if amount < 1 || amount > 32767 || amount as usize > units.len() {
                    return Err(bad_arg(2, at));
                }
                lob.units.extend_from_slice(&units[..amount as usize]);
                set_lob_place(self, &args[0], lob, at)
            }
            Procedure::Append => {
                let mut dest = require_lob(&place_value(self, &args[0])?, at)?;
                check_writable(&dest, at)?;
                let src = input_lob(&self.lob_argument(&args[1], at)?, at)?;
                if norm(dest.kind) != norm(src.kind) {
                    return Err(bad_arg(1, at));
                }
                dest.units.extend_from_slice(&src.units);
                set_lob_place(self, &args[0], dest, at)
            }
            Procedure::Erase => {
                let mut lob = require_lob(&place_value(self, &args[0])?, at)?;
                check_writable(&lob, at)?;
                let amount_v = place_value(self, &args[1])?;
                let offset_v = match args.get(2) {
                    None => Value::Number(Number::from_i32(1)),
                    Some(e) => self.value(e)?,
                };
                if amount_v.is_null_like() || offset_v.is_null_like() {
                    return Err(value_error(None, at));
                }
                let amount = integer_arg(&amount_v, at)?;
                let offset = integer_arg(&offset_v, at)?;
                if amount < 1 {
                    return Err(bad_arg(2, at));
                }
                if offset < 1 {
                    return Err(bad_arg(3, at));
                }
                let start = offset as usize - 1;
                if start >= lob.units.len() {
                    return Ok(());
                }
                let n = (amount as usize).min(lob.units.len() - start);
                let fill = filler(lob.kind);
                for u in &mut lob.units[start..start + n] {
                    *u = fill;
                }
                set_lob_place(self, &args[0], lob, at)?;
                set_place(self, &args[1], Value::Number(Number::from_i32(n as i32)), at)
            }
            Procedure::Trim => {
                let mut lob = require_lob(&place_value(self, &args[0])?, at)?;
                check_writable(&lob, at)?;
                let nv = self.value(&args[1])?;
                if nv.is_null_like() {
                    return Err(value_error(None, at));
                }
                let newlen = integer_arg(&nv, at)?;
                if newlen < 0 {
                    return Err(bad_arg(2, at));
                }
                if newlen as usize > lob.units.len() {
                    return Err(raised(22926, "ORA-22926: specified trim length is greater than current LOB value's length", at));
                }
                lob.units.truncate(newlen as usize);
                set_lob_place(self, &args[0], lob, at)
            }
            Procedure::Copy => {
                let mut dest = require_lob(&place_value(self, &args[0])?, at)?;
                check_writable(&dest, at)?;
                let src = input_lob(&self.lob_argument(&args[1], at)?, at)?;
                if norm(dest.kind) != norm(src.kind) {
                    return Err(bad_arg(1, at));
                }
                let num = |m: &mut Machine, i: usize, default: i64| -> Done<i64> {
                    match args.get(i) {
                        None => Ok(default),
                        Some(e) => {
                            let v = m.value(e)?;
                            if v.is_null_like() {
                                return Err(value_error(None, at));
                            }
                            integer_arg(&v, at)
                        }
                    }
                };
                let amount = num(self, 2, 0)?;
                let dest_offset = num(self, 3, 1)?;
                let src_offset = num(self, 4, 1)?;
                if amount < 1 {
                    return Err(bad_arg(3, at));
                }
                if dest_offset < 1 {
                    return Err(bad_arg(4, at));
                }
                if src_offset < 1 {
                    return Err(bad_arg(5, at));
                }
                let s = src_offset as usize - 1;
                if s >= src.units.len() {
                    return Ok(());
                }
                let n = (amount as usize).min(src.units.len() - s);
                let slice = src.units[s..s + n].to_vec();
                let start = dest_offset as usize - 1;
                let fill = filler(dest.kind);
                if dest.units.len() < start {
                    dest.units.resize(start, fill);
                }
                let end = start + slice.len();
                if dest.units.len() < end {
                    dest.units.resize(end, fill);
                }
                dest.units[start..end].copy_from_slice(&slice);
                set_lob_place(self, &args[0], dest, at)
            }
        }
    }

    pub(super) fn dbms_lob_function(&mut self, f: Function, args: &[Expr], at: Pos) -> Done<Value> {
        match f {
            Function::GetLength => {
                let v = self.lob_argument(&args[0], at)?;
                match function_lob(&v, at)? {
                    None => Ok(Value::Null),
                    Some(lob) => Ok(Value::Number(Number::from_i32(lob.units.len() as i32))),
                }
            }
            Function::IsOpen => {
                let v = self.lob_argument(&args[0], at)?;
                let lob = input_lob(&v, at)?;
                Ok(Value::Number(Number::from_i32(if lob.open.is_some() { 1 } else { 0 })))
            }
            Function::Substr => {
                let v = self.lob_argument(&args[0], at)?;
                let Some(lob) = function_lob(&v, at)? else { return Ok(Value::Null) };
                let amount = match args.get(1) {
                    None => 32767,
                    Some(e) => {
                        let x = self.value(e)?;
                        if x.is_null_like() {
                            return Ok(Value::Null);
                        }
                        integer_arg(&x, at)?
                    }
                };
                let offset = match args.get(2) {
                    None => 1,
                    Some(e) => {
                        let x = self.value(e)?;
                        if x.is_null_like() {
                            return Ok(Value::Null);
                        }
                        integer_arg(&x, at)?
                    }
                };
                if amount < 1 || amount > 32767 || offset < 1 || offset as usize > lob.units.len() {
                    return Ok(Value::Null);
                }
                let start = offset as usize - 1;
                let n = (amount as usize).min(lob.units.len() - start);
                if n == 0 {
                    return Ok(Value::Null);
                }
                let slice = &lob.units[start..start + n];
                Ok(match lob.kind {
                    LobType::Blob => Value::text(units_hex(slice)),
                    _ => Value::text(units_text(slice)),
                })
            }
            Function::Instr => {
                let v = self.lob_argument(&args[0], at)?;
                let Some(lob) = function_lob(&v, at)? else { return Ok(Value::Null) };
                let pv = buffer_argument(self.value(&args[1])?, at)?;
                if pv.is_null_like() {
                    return Ok(Value::Null);
                }
                let pattern_s = as_text(&pv, at)?;
                let pattern: Vec<u32> = if lob.kind == LobType::Blob {
                    match hex_units(&pattern_s) {
                        Some(b) => b,
                        None => return Ok(Value::Null),
                    }
                } else {
                    chars_units(&pattern_s)
                };
                if pattern.is_empty() {
                    return Ok(Value::Null);
                }
                let offset = match args.get(2) {
                    None => 1,
                    Some(e) => {
                        let x = self.value(e)?;
                        if x.is_null_like() {
                            return Ok(Value::Null);
                        }
                        integer_arg(&x, at)?
                    }
                };
                let nth = match args.get(3) {
                    None => 1,
                    Some(e) => {
                        let x = self.value(e)?;
                        if x.is_null_like() {
                            return Ok(Value::Null);
                        }
                        integer_arg(&x, at)?
                    }
                };
                if offset < 1 || nth < 1 {
                    return Ok(Value::Null);
                }
                let start = offset as usize - 1;
                let mut found = 0i64;
                let mut pos = start;
                let mut answer = 0i32;
                while pos + pattern.len() <= lob.units.len() {
                    if lob.units[pos..pos + pattern.len()] == pattern[..] {
                        found += 1;
                        if found == nth {
                            answer = pos as i32 + 1;
                            break;
                        }
                        pos += 1;
                    } else {
                        pos += 1;
                    }
                }
                Ok(Value::Number(Number::from_i32(answer)))
            }
            Function::Compare => {
                let v1 = self.lob_argument(&args[0], at)?;
                let v2 = self.lob_argument(&args[1], at)?;
                let (Some(a), Some(b)) = (function_lob(&v1, at)?, function_lob(&v2, at)?) else {
                    return Ok(Value::Null);
                };
                let amount = match args.get(2) {
                    None => None,
                    Some(e) => {
                        let x = self.value(e)?;
                        if x.is_null_like() {
                            return Ok(Value::Null);
                        }
                        let n = integer_arg(&x, at)?;
                        if n < 1 { return Ok(Value::Null); }
                        Some(n)
                    }
                };
                let offset = |m: &mut Machine, i: usize| -> Done<Option<i64>> {
                    match args.get(i) {
                        None => Ok(Some(1)),
                        Some(e) => {
                            let x = m.value(e)?;
                            if x.is_null_like() {
                                return Ok(None);
                            }
                            let n = integer_arg(&x, at)?;
                            Ok((n >= 1).then_some(n))
                        }
                    }
                };
                let Some(o1) = offset(self, 3)? else { return Ok(Value::Null) };
                let Some(o2) = offset(self, 4)? else { return Ok(Value::Null) };
                if norm(a.kind) != norm(b.kind) {
                    return Ok(Value::Null);
                }
                let (s1, s2) = (o1 as usize - 1, o2 as usize - 1);
                let u1 = a.units.get(s1..).unwrap_or(&[]);
                let u2 = b.units.get(s2..).unwrap_or(&[]);
                let limit = amount.unwrap_or(i64::MAX).min(u1.len().max(u2.len()) as i64) as usize;
                let mut result = 0i32;
                for i in 0..limit {
                    match (u1.get(i), u2.get(i)) {
                        (None, None) => break,
                        (None, Some(_)) => { result = -1; break; }
                        (Some(_), None) => { result = 1; break; }
                        (Some(x), Some(y)) if x < y => { result = -1; break; }
                        (Some(x), Some(y)) if x > y => { result = 1; break; }
                        _ => {}
                    }
                    if amount.is_some_and(|n| i + 1 >= n as usize) {
                        break;
                    }
                }
                Ok(Value::Number(Number::from_i32(result)))
            }
        }
    }
}
