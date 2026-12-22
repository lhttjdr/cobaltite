// Rust-oracle - Rust binding for Oracle database
//
// URL: https://github.com/kubo/rust-oracle
//
//-----------------------------------------------------------------------------
// Added to rust-oracle for Cobaltite (see README.cobaltite.md), under the same
// terms as the rest of the crate:
//
// (i)  the Universal Permissive License v 1.0 or at your option, any
//      later version (http://oss.oracle.com/licenses/upl); and/or
//
// (ii) the Apache License v 2.0. (http://www.apache.org/licenses/LICENSE-2.0)
//-----------------------------------------------------------------------------

//! The text of CHAR data as bytes in the encoding of the connection.

use crate::sql_type::FromSql;
use crate::sql_type::OracleType;
use crate::sql_type::ToSql;
use crate::sql_type::ToSqlNull;
use crate::Connection;
use crate::Result;
use crate::SqlValue;
use std::fmt;

/// The text of a CHAR, VARCHAR2, LONG or CLOB value as bytes in the encoding of the connection
/// (see [`Connector::encoding`](crate::Connector::encoding)), which ODPI-C passes as they are,
/// where `String` and `&str` take UTF-8. For NCHAR, NVARCHAR2 and NCLOB values the bytes are in
/// the encoding of NCHAR data ([`Connector::nencoding`](crate::Connector::nencoding)).
///
/// Bound without a type it is a VARCHAR2 of its length in bytes; bind it as `(&bytes,
/// &OracleType::Char(n))` and the like for another type. Fetched from a NUMBER it has the digits
/// which ODPI-C gives; from the types which this crate converts itself (DATE, TIMESTAMP,
/// INTERVAL, BOOLEAN, ROWID and numbers fetched as Rust numbers) the ASCII of their `String`.
///
/// Added for Cobaltite: with the encoding of NLS_LANG, as OCI has it for Pro*COBOL, the bytes
/// of a host variable reach a database of the same character set as they are, and those of the
/// database come back as they are (Database Globalization Support Guide 19, "Should the
/// NLS_LANG Setting Match the Database Character Set?", GUID-372A5104).
#[derive(Clone, PartialEq, Eq, Hash, Default)]
pub struct CharBytes(Vec<u8>);

impl CharBytes {
    /// The bytes `bytes`, which must be a text of the encoding of the connection.
    pub fn new(bytes: Vec<u8>) -> CharBytes {
        CharBytes(bytes)
    }

    /// The bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// The bytes, taken out.
    pub fn into_vec(self) -> Vec<u8> {
        self.0
    }

    /// The number of bytes.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<Vec<u8>> for CharBytes {
    fn from(bytes: Vec<u8>) -> CharBytes {
        CharBytes(bytes)
    }
}

impl From<&[u8]> for CharBytes {
    fn from(bytes: &[u8]) -> CharBytes {
        CharBytes(bytes.to_vec())
    }
}

impl AsRef<[u8]> for CharBytes {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

/// ASCII as it is, other bytes as `\xHH`, as they are no text of a known encoding.
impl fmt::Debug for CharBytes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "CharBytes(\"")?;
        for &b in &self.0 {
            if b.is_ascii_graphic() || b == b' ' {
                if b == b'"' || b == b'\\' {
                    write!(f, "\\")?;
                }
                write!(f, "{}", b as char)?;
            } else {
                write!(f, "\\x{:02X}", b)?;
            }
        }
        write!(f, "\")")
    }
}

impl FromSql for CharBytes {
    fn from_sql(val: &SqlValue) -> Result<CharBytes> {
        Ok(CharBytes(val.to_char_bytes()?))
    }
}

impl ToSqlNull for CharBytes {
    fn oratype_for_null(_conn: &Connection) -> Result<OracleType> {
        Ok(OracleType::Varchar2(0))
    }
}

impl ToSql for CharBytes {
    fn oratype(&self, _conn: &Connection) -> Result<OracleType> {
        Ok(OracleType::Varchar2(self.0.len() as u32))
    }
    fn to_sql(&self, val: &mut SqlValue) -> Result<()> {
        val.set_char_bytes(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Connector;
    use crate::DbError;

    #[test]
    /// The bytes stay as they are (Database Globalization Support Guide 19, GUID-372A5104).
    fn char_bytes_hold_their_bytes_guid_372a5104() {
        let b = CharBytes::new(vec![0x82, 0xA0, b'A']);
        assert_eq!(b.as_bytes(), &[0x82, 0xA0, b'A']);
        assert_eq!(b.len(), 3);
        assert!(!b.is_empty());
        assert_eq!(CharBytes::from(&[0x81u8, 0xE0][..]), CharBytes::from(vec![0x81, 0xE0]));
        assert_eq!(format!("{:?}", CharBytes::new(b"a\"\\ \x87\x90".to_vec())), r#"CharBytes("a\"\\ \x87\x90")"#);
        assert_eq!(b.into_vec(), vec![0x82, 0xA0, b'A']);
        assert!(CharBytes::default().is_empty());
    }

    #[test]
    /// ODPI-C takes the encoding "as a null-terminated ASCII string" (dpiCommonCreateParams.encoding).
    fn the_name_of_an_encoding_has_no_nul_and_is_not_empty_dpi_common_create_params() {
        let mut c = Connector::new("u", "p", "db");
        assert!(c.encoding("JA16SJIS").is_ok());
        assert!(c.nencoding("AL16UTF16").is_ok());
        assert!(c.encoding("").is_err());
        assert!(c.encoding("JA16\0SJIS").is_err());
        assert!(c.nencoding("").is_err());
    }

    #[test]
    /// dpiErrorInfo.message is "a byte string in the encoding specified by" dpiErrorInfo.encoding.
    fn a_db_error_made_here_has_the_utf8_of_its_message_dpi_error_info() {
        let e = DbError::new(20001, 0, "ORA-20001: ≒", "fn", "action");
        assert_eq!(e.message_bytes(), "ORA-20001: ≒".as_bytes());
    }

    /// A connection in JA16SJIS to the database of the tests, which has AL32UTF8
    /// (tools/oracle-db.sh): Oracle converts between the two, so the bytes which the connection
    /// sends and gets are those of JA16SJIS, not UTF-8. This tests the encoding of the
    /// connection (ODPI-C, dpiCommonCreateParams.encoding); the case of GUID-372A5104, a
    /// database with the character set of the connection, where nothing is converted, needs a
    /// database of JA16SJIS (T0253), and so does X'8790' of the NEC row 13.
    fn ja16sjis() -> Connection {
        let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
        Connector::new("COBALTITE", "COBALTITE", at).encoding("JA16SJIS").unwrap().connect().unwrap()
    }

    fn hex_of_database(conn: &Connection, value: &dyn ToSql) -> String {
        conn.query_row_as::<String>("SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(:1)) FROM DUAL", &[value]).unwrap()
    }

    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn char_bytes_with_a_ja16sjis_connection_dpi_common_create_params() {
        let conn = ja16sjis();
        let (encoding, nencoding) = conn.encodings().unwrap();
        assert!(!encoding.eq_ignore_ascii_case("UTF-8"), "{}", encoding);
        assert!(nencoding.eq_ignore_ascii_case("UTF-8"), "{}", nencoding);
        // Fetched: U+3042 and U+2252 as JA16SJIS has them. UNISTR gives the national character set
        // (SQL Language Reference, UNISTR), which is in the encoding of NCHAR data, so TO_CHAR.
        let got: CharBytes = conn.query_row_as("SELECT TO_CHAR(UNISTR('\\3042\\2252')) FROM DUAL", &[]).unwrap();
        assert_eq!(got.as_bytes(), &[0x82, 0xA0, 0x81, 0xE0]);
        let got: CharBytes = conn.query_row_as("SELECT CAST(UNISTR('\\3042') AS CHAR(4)) FROM DUAL", &[]).unwrap();
        // CHAR(4 BYTE) pads U+3042, 3 bytes in AL32UTF8, with one blank.
        assert_eq!(got.as_bytes(), &[0x82, 0xA0, b' ']);
        // A NUMBER gives its digits.
        let got: CharBytes = conn.query_row_as("SELECT 12.5 FROM DUAL", &[]).unwrap();
        assert_eq!(got.as_bytes(), b"12.5");
        // Bound: the bytes of JA16SJIS reach the database of AL32UTF8 as their characters.
        assert_eq!(hex_of_database(&conn, &CharBytes::new(vec![0x82, 0xA0])), "E38182");
        assert_eq!(hex_of_database(&conn, &CharBytes::new(vec![0x81, 0xE0])), "E28992");
        let typed = CharBytes::new(vec![0x82, 0xA0]);
        assert_eq!(hex_of_database(&conn, &(&typed, &OracleType::Varchar2(10))), "E38182");
        // NULL.
        let none: Option<CharBytes> = conn.query_row_as("SELECT CAST(NULL AS VARCHAR2(1)) FROM DUAL", &[]).unwrap();
        assert_eq!(none, None);
        let null: Option<String> = conn.query_row_as("SELECT :1 FROM DUAL", &[&None::<CharBytes>]).unwrap();
        assert_eq!(null, None);
        // ASCII is the same in both.
        let s: CharBytes = conn.query_row_as("SELECT 'A' FROM DUAL", &[]).unwrap();
        assert_eq!(s.as_bytes(), b"A");
    }

    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn statements_column_names_errors_and_bind_names_dpi_conn_prepare_stmt() {
        let conn = ja16sjis();
        // The SQL as bytes of JA16SJIS: a literal and a quoted name with U+3042 (X'82A0').
        let mut stmt = conn.statement_bytes(b"SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW('\x82\xA0')) AS \"\x82\xA0\" FROM DUAL").build().unwrap();
        let mut rows = stmt.query(&[]).unwrap();
        assert_eq!(rows.column_info()[0].name_bytes(), &[0x82, 0xA0]);
        let row = rows.next().unwrap().unwrap();
        assert_eq!(row.get::<_, String>(0).unwrap(), "E38182");
        // The message of an OCI error is in the encoding of the connection (dpiErrorInfo).
        let mut stmt = conn.statement_bytes(b"BEGIN RAISE_APPLICATION_ERROR(-20001, '\x82\xA0'); END;").build().unwrap();
        let e = stmt.execute(&[]).unwrap_err();
        let d = e.db_error().expect("an error of the database");
        assert!(d.message_bytes().starts_with(b"ORA-20001: \x82\xA0"), "{:?}", CharBytes::from(d.message_bytes()));
        // A batch from bytes.
        let mut batch = conn.batch_bytes(b"BEGIN IF :1 <> '\x82\xA0' THEN RAISE_APPLICATION_ERROR(-20002, 'not the same'); END IF; END;", 2).build().unwrap();
        batch.append_row(&[&CharBytes::new(vec![0x82, 0xA0])]).unwrap();
        batch.execute().unwrap();
        // A bind name which is not ASCII is refused, as names go as UTF-8; ASCII ones are bound.
        let mut stmt = conn.statement("SELECT :A || :B FROM DUAL").build().unwrap();
        let e = stmt.bind("\u{3042}", &CharBytes::new(vec![b'X'])).unwrap_err();
        assert!(e.to_string().contains("not ASCII"), "{}", e);
        stmt.bind("B", &CharBytes::new(vec![b'Y'])).unwrap();
        stmt.bind(1, &CharBytes::new(vec![b'X'])).unwrap();
        assert_eq!(stmt.query_row_as::<CharBytes>(&[]).unwrap().as_bytes(), b"XY");
    }

    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn clob_values_as_bytes_dpi_lob_read_bytes() {
        let conn = ja16sjis();
        // Without lob_locator a CLOB is fetched as LONG, through dpiData_getBytes.
        let got: CharBytes = conn.query_row_as("SELECT TO_CLOB(UNISTR('\\3042\\2252')) FROM DUAL", &[]).unwrap();
        assert_eq!(got.as_bytes(), &[0x82, 0xA0, 0x81, 0xE0]);
        // With lob_locator through dpiLob_readBytes, in pieces of 8192 characters. Another text than
        // that of the query above: ODPI-C would take that statement from its cache, which has the
        // column defined as LONG, and the server answers ORA-03106 (measured on Oracle Free 23.26.4).
        let mut stmt = conn.statement("SELECT TO_CLOB(UNISTR('\\3042\\2252')) AS C FROM DUAL").lob_locator().build().unwrap();
        assert_eq!(stmt.query_row_as::<CharBytes>(&[]).unwrap().as_bytes(), &[0x82, 0xA0, 0x81, 0xE0]);
        let mut stmt = conn
            .statement("SELECT REPLACE(TO_CLOB(RPAD('x', 3000, 'x')) || RPAD('x', 3000, 'x') || RPAD('x', 3001, 'x'), 'x', UNISTR('\\3042')) FROM DUAL")
            .lob_locator()
            .build()
            .unwrap();
        let got: CharBytes = stmt.query_row_as(&[]).unwrap();
        assert_eq!(got.len(), 2 * 9001);
        assert!(got.as_bytes().chunks(2).all(|c| c == [0x82, 0xA0]));
    }

    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn lob_locators_as_bytes_dpi_lob_read_bytes() {
        use crate::sql_type::{Clob, Lob, Nclob};
        let conn = ja16sjis();
        // A locator of a temporary CLOB: offsets and amounts in characters, values in bytes.
        let mut lob = Clob::new(&conn).unwrap();
        assert_eq!(lob.append_bytes(&[0x82, 0xA0, 0x81, 0xE0, b'A']).unwrap(), 3);
        assert_eq!(lob.size().unwrap(), 3);
        assert_eq!(lob.read_bytes_at(1, 10).unwrap(), (vec![0x82, 0xA0, 0x81, 0xE0, b'A'], 3));
        assert_eq!(lob.read_bytes_at(2, 1).unwrap(), (vec![0x81, 0xE0], 1));
        assert_eq!(lob.read_bytes_at(4, 1).unwrap(), (vec![], 0));
        assert!(lob.read_bytes_at(0, 1).is_err());
        lob.write_bytes_at(3, &[0x82, 0xA0]).unwrap();
        assert_eq!(lob.read_bytes_at(1, 3).unwrap(), (vec![0x82, 0xA0, 0x81, 0xE0, 0x82, 0xA0], 3));
        // Bound, the database has the characters.
        let hex: String = conn.query_row_as("SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(TO_CHAR(:1))) FROM DUAL", &[&lob]).unwrap();
        assert_eq!(hex, "E38182E28992E38182");
        // A locator which a query gives.
        let mut stmt = conn.statement("SELECT TO_CLOB(UNISTR('\\3042\\2252')) FROM DUAL").lob_locator().build().unwrap();
        let fetched: Clob = stmt.query_row_as(&[]).unwrap();
        assert_eq!(fetched.read_bytes_at(1, 2).unwrap(), (vec![0x82, 0xA0, 0x81, 0xE0], 2));
        // An NCLOB in the encoding of NCHAR data, UTF-8 by default.
        let mut n = Nclob::new(&conn).unwrap();
        assert_eq!(n.append_bytes("\u{3042}".as_bytes()).unwrap(), 1);
        assert_eq!(n.read_bytes_at(1, 1).unwrap(), ("\u{3042}".as_bytes().to_vec(), 1));
    }
}
