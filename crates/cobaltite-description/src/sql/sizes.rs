//! The sizes with which the texts of a program are bound, which the database path (oracle.rs) and
//! the interpreter of PL/SQL (interpreted.rs) share, so that a value which a block gives a bind
//! variable has the same room in both (T0570). Java has the same numbers (`CobolDatabase`).

use super::database::{Bind, Chars, TableKind};

/// The characters of a text bind variable. The client sizes a VARCHAR2 in characters of up to 4
/// bytes, and PL/SQL takes a bind of more than 32767 bytes as a LONG, into which a DATE is
/// PLS-00382 (measured on Oracle Free 23.26.4: 8191 takes one, 8192 not). It takes 4 x 8191 =
/// 32764 bytes, and a longer value is ORA-06502. A value longer than its host variable is dealt
/// with when it is given back (`Executing::fitted`; Pro*COBOL Programmer's Guide 26, 6.1.3.2).
pub(super) const TEXT_BIND: u32 = 8191;

/// The most bytes of a buffer of ODPI-C which is not dynamic (`DPI_MAX_BASIC_BUFFER_SIZE` of
/// ODPI-C, which vendor/oracle/src/sql_value.rs names too): for a larger VARCHAR2 or NVARCHAR2 it
/// binds a dynamic buffer, which takes a value of any length, and the database a LONG.
pub(super) const DPI_MAX_BASIC_BUFFER_SIZE: u32 = 32767;

/// The characters of the VARCHAR2 (or, with `widest` 4, NVARCHAR2) with which a text of `bytes` bytes
/// goes, in a set whose characters have up to `widest` bytes, in which the client sizes its buffer
/// (T0551). The size of a bind is the program's: the OCI Programmer's Guide leaves it open (19c,
/// GUID-2A4C92CD), and Pro*COBOL reads the length field of a VARCHAR "and uses that many
/// characters of the string field" (Pro*COBOL Programmer's Guide 10.2, 4-21). So a text has as many bytes as it needs:
/// - `TEXT_BIND` (8191) characters where its bytes fit them: the bind whose sizes and cuts were
///   measured (`client_bind`, `text_bind`, T0455, T0506), which stays that of every shorter text;
/// - else the most characters within the 32767 bytes of a buffer which is not dynamic, which a block
///   of PL/SQL takes as a VARCHAR2 (32767 in US7ASCII, 16383 in JA16SJIS, 10922 in UTF8; in AL32UTF8
///   these are the 8191 of the first);
/// - else as many characters as its bytes need: more than 32767 bytes, a dynamic buffer of ODPI-C,
///   which the database takes as a LONG, with its own limits, such as ORA-01461 for a column which
///   is no LONG or CLOB.
///
/// ODPI-C refused a longer value than the buffer with DPI-1019, which run refused before T0551
/// (T0533); it is no longer reached.
pub(super) fn text_chars(bytes: usize, widest: u32) -> u32 {
    let widest = widest.max(1);
    if bytes as u64 <= u64::from(TEXT_BIND * widest) {
        return TEXT_BIND;
    }
    let most = DPI_MAX_BASIC_BUFFER_SIZE / widest;
    if bytes as u64 <= u64::from(most * widest) {
        return most;
    }
    u32::try_from(bytes.div_ceil(widest as usize)).unwrap_or(u32::MAX / widest)
}

/// The bytes of the VARCHAR2 with which the text `b` goes into a block of PL/SQL or CALL, which may
/// give it a longer value than the one which goes in, up to the declared length of the host variable
/// (Pro*COBOL Programmer's Guide 10.2, VARCHAR2 on 4-7 and 4-8; T0571): "Oracle returns the number of bytes
/// specified for the output host variable" (Pro*COBOL Developer's Guide 26, 4.1.2.20). So for the larger of the
/// value and that length (`Bind::declared`):
/// - `TEXT_BIND` (8191) characters where it fits them, as `text_chars`;
/// - else `DPI_MAX_BASIC_BUFFER_SIZE` (32767) bytes, the most of a VARCHAR2 of PL/SQL and of a buffer which is not
///   dynamic, in a bind whose size counts bytes (`Statement::bind_varchar2_bytes`), as the size of a bind does in OCI
///   (`value_sz` of OCIBindByName, OCI Programmer's Guide 19c). A size in characters has only 32764 of them in
///   AL32UTF8 and 32766 in JA16SJIS (T0908);
/// - else, only for a longer value and not for the declared length, a LONG of as many characters as it needs.
///
/// A statement of SQL gives no value back and has the bind of the value (`Oracle::bound`).
pub(super) fn given_bytes(b: &Bind, widest: u32) -> u32 {
    let widest = widest.max(1);
    let needed = b.value.as_ref().map_or(0, |v| v.0.len()).max(b.declared.min(DPI_MAX_BASIC_BUFFER_SIZE) as usize);
    if needed > (TEXT_BIND * widest) as usize && needed <= DPI_MAX_BASIC_BUFFER_SIZE as usize {
        return DPI_MAX_BASIC_BUFFER_SIZE;
    }
    text_chars(needed, widest) * widest
}

/// The characters of an element of a host table of VARCHAR2 in a block (`table_size`), where its elements
/// need no more: 32000 bytes in AL32UTF8, 8000 in US7ASCII.
pub(super) const TABLE_TEXT: u32 = 8000;

/// Those of a host table which goes as a table of CHAR and is no CHARF (`TableKind::Char`).
pub(super) const TABLE_CHAR: u32 = 2000;

/// The bytes with which the elements of a host table of `kind` go into a block of PL/SQL (T0569), 0 for a
/// NUMBER. The size of a bind is the program's (OCI Programmer's Guide 19c, GUID-2A4C92CD). So for VARCHAR2 and CHAR
/// `TABLE_TEXT` or `TABLE_CHAR` characters of a set whose characters have up to `widest` bytes where the longest element and the `declared` bytes of one, up to
/// which the block can give it a value (Pro*COBOL Programmer's Guide 10.2, VARCHAR2 on 4-7 and 4-8, as
/// `given_bytes`), fit them; else the 32767 bytes of a buffer which is not dynamic, in a bind whose size counts
/// bytes (`Statement::bind_varchar2_array_bytes`, T0908). ODPI-C has no dynamic buffer for an array, and an element of a PL/SQL table of VARCHAR2 or CHAR
/// has at most 32767 bytes (PL/SQL Language Reference 19, "VARCHAR2 Data Type"): a longer one is `Err`, the
/// element (from 0), its bytes, and the most there are.
pub(super) fn table_size(kind: TableKind, elements: &[Option<Chars>], declared: u32, widest: u32) -> Result<u32, (usize, usize, u32)> {
    let widest = widest.max(1);
    let default = match kind {
        TableKind::Number => return Ok(0),
        TableKind::Charf(n) if n > DPI_MAX_BASIC_BUFFER_SIZE => return Err((0, n as usize, DPI_MAX_BASIC_BUFFER_SIZE)),
        TableKind::Charf(n) => return Ok(n),
        TableKind::Char => TABLE_CHAR,
        TableKind::Varchar2 => TABLE_TEXT,
        // Two hexadecimal characters for each byte. As a RAW which is no table (`bind_one`), by the most of a
        // RAW of PL/SQL, 32767 bytes (PL/SQL Language Reference 19, Table 3-1), so that a longer value than the
        // element comes back whole and is refused (T0656).
        TableKind::Raw => {
            let bytes = |e: &Option<Chars>| e.as_ref().map_or(0, |c| c.0.len() / 2);
            return match elements.iter().position(|e| bytes(e) > DPI_MAX_BASIC_BUFFER_SIZE as usize) {
                Some(i) => Err((i, bytes(&elements[i]), DPI_MAX_BASIC_BUFFER_SIZE)),
                None => Ok(DPI_MAX_BASIC_BUFFER_SIZE),
            };
        }
    };
    let most = DPI_MAX_BASIC_BUFFER_SIZE;
    let bytes = |e: &Option<Chars>| e.as_ref().map_or(0, |c| c.0.len());
    if let Some(i) = elements.iter().position(|e| bytes(e) > most as usize) {
        return Err((i, bytes(&elements[i]), most));
    }
    let longest = elements.iter().map(bytes).max().unwrap_or(0).max(declared.min(most) as usize);
    Ok(if longest <= (default * widest) as usize { default * widest } else { most })
}

/// The bytes of a CHARF element up to which Oracle Database Free 23.26.4 gave PL/SQL its LENGTH right with NLS_LANG in another set than the
/// database (`short_char`).
#[cfg(any(test, feature = "oracle"))]
const CHARF_MEASURED: usize = 8001;

/// Of a host table of `kind` which goes as a PL/SQL table of CHAR with NLS_LANG `client` in another set than the database: the first element (from 0) which
/// PL/SQL may have with too small a LENGTH, its bytes, and the most which come right. No page tells it, as a CHAR of PL/SQL has up to 32767
/// bytes (PL/SQL Language Reference 19, "CHAR Data Type"); measured on Oracle Database Free 23.26.4 (docs/evidence/sql.md, plsql-char-tables-in-another-set):
/// - CHARZ and LONG (`TableKind::Char`): beyond `TABLE_CHAR` characters of the widest of NLS_LANG, but for ASCII characters in JA16SJIS;
/// - CHARF: right up to 8001 bytes, and short at 32767 but with NLS_LANG in JA16SJIS.
#[cfg(any(test, feature = "oracle"))]
pub(super) fn short_char(kind: TableKind, elements: &[Option<Chars>], client: &str) -> Option<(usize, usize, usize)> {
    let most = match kind {
        TableKind::Char => (TABLE_CHAR * widest(client).max(1)) as usize,
        TableKind::Charf(_) if !client.eq_ignore_ascii_case("JA16SJIS") => CHARF_MEASURED,
        _ => return None,
    };
    // ASCII characters alone came right with NLS_LANG in JA16SJIS up to 8001 bytes; half-width katakana did not.
    let right = |c: &Chars| c.0.len() <= most || client.eq_ignore_ascii_case("JA16SJIS") && c.0.is_ascii() && c.0.len() <= CHARF_MEASURED;
    elements.iter().enumerate().find_map(|(i, e)| e.as_ref().filter(|c| !right(c)).map(|c| (i, c.0.len(), most)))
}

/// The refusal of `short_char`, before the block is executed, for the element `j` (from 1) of the host table of the bind variable `i` (from 1).
#[cfg(feature = "oracle")]
pub(super) fn short_char_text(i: usize, j: usize, bytes: usize, most: usize, client: &str, database: &str) -> String {
    format!(
        "not supported with a database yet: the element {j} of the host table of the bind variable {i} of a block of PL/SQL has {bytes} bytes and goes as a CHAR, \
         with NLS_LANG in {client} and the database in {database}: of more than {most} bytes Oracle may give the block too small a LENGTH there; set NLS_LANG to the \
         character set of the database, or let the host table go as VARCHAR2, with PICX=VARCHAR2 or EXEC SQL VAR"
    )
}

/// The refusal of `table_size` for the element `j` (from 1) of the host table of the bind variable `i` (from 1),
/// before the block is executed. ODPI-C refused it with DPI-1019 before T0569. Java says the same
/// (`CobolDatabase.longElement`).
pub(super) fn long_element(kind: TableKind, i: usize, j: usize, bytes: usize, most: u32) -> String {
    if kind == TableKind::Raw {
        return format!(
            "not supported with a database yet: the element {j} of the host table of the bind variable {i} of a block of PL/SQL has {bytes} bytes, more \
             than the {most} of a RAW of PL/SQL (PL/SQL Language Reference 19, Table 3-1)"
        );
    }
    format!(
        "not supported with a database yet: the element {j} of the host table of the bind variable {i} of a block of PL/SQL has {bytes} bytes, more \
         than the {most} of an element of a PL/SQL table of VARCHAR2 or CHAR (PL/SQL Language Reference 19, \"VARCHAR2 Data Type\")"
    )
}

/// The bytes of the bind of the client for a text bind variable: 8191 characters of NLS_LANG
/// `client` ([`text_bind`]); `None` for a set which is not measured. Also for what the database
/// path checks after a block (oracle.rs, `Oracle::cut_given`, USQ056).
pub(super) fn client_bind(client: &str) -> Option<u32> {
    Some(match client.trim().to_ascii_uppercase().as_str() {
        "AL32UTF8" => 32764,
        "UTF8" | "JA16EUC" | "JA16EUCTILDE" => 24573,
        "JA16SJIS" | "JA16SJISTILDE" => 16382,
        "US7ASCII" => 8191,
        _ => return None,
    })
}

/// The bytes which the database path makes PL/SQL give a text bind variable, a VARCHAR2 of
/// `TEXT_BIND` (8191) characters of the client (sql/oracle.rs), and where NLS_LANG (`client`) is
/// not the database character set, the bytes in NLS_LANG to which Oracle cuts a value which the
/// block gives it. The OCI guide leaves the size open (OCI Programmer's Guide 19c, GUID-2A4C92CD);
/// measured on Oracle Database Free 23.26.4 at a database in AL32UTF8 and one in JA16SJIS, with
/// NLS_LANG in each set of [`Charset`] (`the_size_of_a_text_bind_in_each_character_set_t0455`,
/// sql/oracle.rs):
/// - The client binds 8191 characters of its set: 32764 bytes in AL32UTF8, 24573 in UTF8, JA16EUC
///   and JA16EUCTILDE, 16382 in JA16SJIS and JA16SJISTILDE, 8191 in US7ASCII.
/// - NLS_LANG in the database character set: PL/SQL has those bytes (32764 in AL32UTF8, 16382 in
///   JA16SJIS), and a longer value is ORA-06502, as `RPAD('a', 16383)` in JA16SJIS.
/// - NLS_LANG in another set: PL/SQL has those bytes times 3 at a database in AL32UTF8, times 2 at
///   one in JA16SJIS, at most 32767 (24573 for US7ASCII at AL32UTF8, 16382 for US7ASCII and 32764
///   for JA16SJISTILDE at JA16SJIS, else 32767); a longer value is ORA-06502, and a value longer
///   than the bind of the client comes back cut to it without an error (`RPAD('a', 8192)` gives
///   8191 bytes in US7ASCII).
///
/// `None` for a database in another set, which is not measured.
pub(super) fn text_bind(client: &str, database: &str) -> Option<(u32, Option<u32>)> {
    plsql_bytes(client_bind(client)?, client, database)
}

/// As [`text_bind`] for a text whose bind of the client has `client` bytes ([`given_bytes`], T0551), or an
/// element of a host table of VARCHAR2 or CHAR ([`table_size`], T0569): the bytes which PL/SQL has for it,
/// those of the client where NLS_LANG (`set`) is the database character set, and else those times 3 at a
/// database in AL32UTF8 and times 2 at one in JA16SJIS, at most 32767; and, in another set, the bytes of the
/// client, to which Oracle cuts a value which the block gives it. `None` for a set which is not measured.
pub(super) fn plsql_bytes(client: u32, set: &str, database: &str) -> Option<(u32, Option<u32>)> {
    client_bind(set)?;
    let times: u32 = match database.trim().to_ascii_uppercase().as_str() {
        "AL32UTF8" => 3,
        "JA16SJIS" => 2,
        _ => return None,
    };
    if set.trim().eq_ignore_ascii_case(database.trim()) {
        Some((client, None))
    } else {
        Some((client.saturating_mul(times).min(DPI_MAX_BASIC_BUFFER_SIZE), Some(client)))
    }
}

/// The bytes of the widest character of NLS_LANG `set`, in which the client sizes the buffer of a
/// VARCHAR2 ([`client_bind`] / `TEXT_BIND`: 4 in AL32UTF8, 3 in UTF8 and JA16EUC, 2 in JA16SJIS, 1 in
/// US7ASCII); 1 for a set which is not measured, so that a bind of as many characters as the bytes
/// of its value has room for them.
pub(super) fn widest(set: &str) -> u32 {
    client_bind(set).map_or(1, |b| b / TEXT_BIND)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Elements of a PL/SQL table of CHAR whose LENGTH comes short with NLS_LANG in another set than the database, as measured on Oracle Database Free
    /// 23.26.4; Pro*COBOL Programmer's Guide 10.2, 6-11, Table 6-1, has CHARZ, LONG and CHARF as tables of CHAR.
    #[test]
    fn an_element_of_a_table_of_char_whose_length_comes_short_6_11() {
        let of = |kind, bytes: usize, client: &str| short_char(kind, &[None, Some(Chars(vec![b'a'; bytes]))], client);
        for (client, most) in [("US7ASCII", 2000), ("JA16SJIS", 8001), ("UTF8", 6000), ("AL32UTF8", 8000)] {
            assert_eq!(of(TableKind::Char, most, client), None, "{client}");
            let told = if client == "JA16SJIS" { 4000 } else { most };
            assert_eq!(of(TableKind::Char, most + 1, client), Some((1, most + 1, told)), "{client}");
        }
        let katakana = |n: usize| short_char(TableKind::Char, &[Some(Chars(vec![0xB1; n]))], "JA16SJIS");
        assert_eq!([katakana(4000), katakana(4001)], [None, Some((0, 4001, 4000))]);
        assert_eq!([of(TableKind::Charf(8001), 8001, "US7ASCII"), of(TableKind::Charf(8002), 8002, "JA16SJIS"), of(TableKind::Varchar2, 32767, "US7ASCII")], [None; 3]);
        assert_eq!(of(TableKind::Charf(8002), 8002, "AL32UTF8"), Some((1, 8002, 8001)));
    }
}
