//! [`Database`] by Oracle Database, through ODPI-C (the `oracle` crate). It needs the Oracle
//! client libraries, such as Instant Client, when it connects.

use std::collections::HashMap;

use oracle::sql_type::{Bfile, Blob, CharBytes, Clob, Lob, Nclob, OracleType, RefCursor, Timestamp, ToSql};
use oracle::{Connection, Connector, ErrorKind, FetchMode, ResultSet, Row, SqlValue, Statement, StatementBuilder};

use cobaltite_plsql_base::Zoned;

use super::database::{national_chars, national_refused, national_text, raw_bytes, Answered, Bind, BindKind, Bound, Chars, ColumnType, Columns, LobData, LobDone, LobInto, LobKind, LobOp, LobType, Database, Described, Failed, Fetched, Returning, Scroll, SessionNls, TableKind};
use super::nls::Charset;
use super::sizes::{client_bind, given_bytes, long_element, plsql_bytes, short_char, short_char_text, table_size, text_chars, widest, DPI_MAX_BASIC_BUFFER_SIZE, TABLE_TEXT, TEXT_BIND};
use crate::{Cell, Value};

pub struct Oracle {
    /// `connect` of `[database]`, where CONNECT without USING connects.
    connect: String,
    /// The major version of `kind = "oracle:23"`, which the server has to have.
    version: Option<u16>,
    /// The connections, each a session of its own, by their names (see [`Database::at`]).
    connections: HashMap<String, Connection>,
    /// That of the statements now.
    current: String,
    /// The open cursors.
    cursors: HashMap<String, OpenCursor>,
    /// The ROWID which the last statement gave (see [`Database::last_rowid`]).
    rowid: Option<String>,
    /// The LOB of each locator of the program which has one, by its handle, with the name of the
    /// connection where it was got.
    lobs: HashMap<u64, (String, LobRef)>,
    /// The locators of ALLOCATE before the connection where they are: their empty LOBs are made
    /// when it connects (13-5).
    pending: Vec<(u64, LobKind)>,
    /// The language and territory which each session gets after CONNECT, see [`SessionNls`];
    /// `None` for those of the instance.
    nls: Option<SessionNls>,
    /// The character set of the database of each connection, by its name.
    charsets: HashMap<String, String>,
    /// The character set of NLS_LANG, in which it connects, with its name, see [`Codec`].
    client: Option<String>,
    codec: Codec,
    /// The warnings of the database since [`Database::warnings`] took the last.
    warnings: Vec<i32>,
    /// Whether the last statement of `execute` ended with ORA-24344, for [`Database::compiled_with_errors`].
    compiled_with_errors: bool,
    /// What [`Oracle::cut_given`] found after the last block, for [`Database::text_maybe_cut`].
    maybe_cut: Option<(usize, u32)>,
    /// What [`Oracle::national_given`] found after the last block, for [`Database::national_maybe_cut`].
    national_cut: Option<(usize, u32)>,
}

/// An open cursor.
struct OpenCursor {
    /// The name of the connection where it was opened.
    at: String,
    rows: ResultSet<'static, Row>,
    /// The columns which go into PIC N host variables (`for_rows_into`).
    nationals: Vec<bool>,
    /// Those which OPEN defined as RAW, for RAW host variables (`for_rows_into`); `None` for a
    /// cursor variable, whose first FETCH defines them ([`Database::nationals`]).
    defined_raws: Option<Vec<bool>>,
    /// The RAW and LONG RAW columns which OPEN defined as texts, as hexadecimal characters, and
    /// which a FETCH now puts into items of a RAW type of a descriptor ([`Database::nationals`]):
    /// their bytes again (`row_cells`).
    hexed: Vec<bool>,
}

impl Oracle {
    pub fn new(connect: String, version: Option<u16>) -> Oracle {
        Oracle {
            connect,
            version,
            connections: HashMap::new(),
            current: String::new(),
            cursors: HashMap::new(),
            rowid: None,
            lobs: HashMap::new(),
            pending: Vec::new(),
            nls: None,
            charsets: HashMap::new(),
            client: None,
            codec: Codec(None),
            warnings: Vec::new(),
            compiled_with_errors: false,
            maybe_cut: None,
            national_cut: None,
        }
    }

    /// With the sessions in the language and territory of `nls`, or of the instance with `None`.
    pub fn with_nls(mut self, nls: Option<SessionNls>) -> Oracle {
        self.nls = nls;
        self
    }

    /// Connected in the character set of NLS_LANG `client`, with its name, as OCI is for
    /// Pro*COBOL; `None` in UTF-8, see [`Codec`].
    pub(crate) fn with_client(mut self, client: Option<(String, Charset)>) -> Oracle {
        self.codec = Codec(client.as_ref().map(|(_, c)| *c));
        self.client = client.map(|(name, _)| name);
        self
    }

    /// [`Database::open`], and with `datetimes` [`Database::open_of_block`].
    #[allow(clippy::too_many_arguments)]
    fn opened(&mut self, cursor: &str, text: &Chars, binds: &[Bind], ahead: u32, scrollable: bool, locators: &[bool], nationals: &[bool], raws: &[bool], datetimes: bool) -> Answered<Vec<Option<Zoned>>> {
        let fail = self.codec.failer();
        let sql = text.0.clone();
        let c = self.connection()?;
        let mut builder = c.statement_bytes(&sql);
        for_rows_into(&mut builder, ahead, locators.to_vec(), nationals.to_vec(), raws.to_vec());
        if datetimes {
            let others = column_define(Vec::new(), Vec::new(), Vec::new());
            builder.define(move |i, t| match t {
                OracleType::Date | OracleType::Timestamp(_) => None,
                _ => others(i, t),
            });
        }
        if scrollable {
            builder.scrollable();
        }
        let statement = builder.build().map_err(fail)?;
        let values = binds.iter().map(|b| self.bound(b)).collect::<Answered<Vec<Sent>>>()?;
        let params: Vec<&dyn ToSql> = values.iter().map(|s| s as &dyn ToSql).collect();
        let rows = statement.into_result_set(&params).map_err(fail)?;
        self.cursors.insert(cursor.to_string(), OpenCursor { at: self.current.clone(), rows, nationals: nationals.to_vec(), defined_raws: Some(raws.to_vec()), hexed: Vec::new() });
        if !datetimes {
            return Ok(Vec::new());
        }
        let info = self.cursors[cursor].rows.column_info();
        Ok(info
            .iter()
            .map(|c| match c.oracle_type() {
                OracleType::TimestampTZ(_) => Some(Zoned::Zone),
                OracleType::TimestampLTZ(_) => Some(Zoned::Local),
                _ => None,
            })
            .collect())
    }

    fn connection(&self) -> Answered<&Connection> {
        // As the database says when a statement is executed without a connection.
        self.connections.get(&self.current).ok_or_else(|| Failed::Database { code: 1012, message: "ORA-01012: not logged on".into(), offset: None })
    }

    /// Binds `b` at `at`. In a block of PL/SQL (`plsql`) a CHARF host variable is a CHAR of its
    /// bytes, with its trailing blanks: "Oracle reads the number of bytes specified for the input
    /// host variable" (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3; T0387). What the
    /// block gives it comes back blank-padded to them, and a longer value is USQ051
    /// (`to_database::executed_block`).
    fn bind_one(&self, statement: &mut Statement, at: usize, b: &Bind, plsql: bool) -> Answered<()> {
        let fail = self.codec.failer();
        match b.kind {
            BindKind::Char(n) if plsql => statement.bind_char_bytes(at, b.value.as_ref().map(|c| c.0.as_slice()), n).map_err(fail),
            // A text by the declared length of its host variable too (`given_bytes`, T0571), one of 32767 bytes
            // in a bind whose size counts bytes, so that the last of them is not lost (T0908).
            BindKind::Text if plsql => {
                let (bytes, widest) = (given_bytes(b, self.widest()), self.widest());
                if bytes == DPI_MAX_BASIC_BUFFER_SIZE {
                    return statement.bind_varchar2_bytes(at, b.value.as_ref().map(|c| c.0.as_slice()), bytes).map_err(fail);
                }
                let sent = Sent { value: SentValue::Chars(b.value.as_ref().map(|c| c.0.clone())), oratype: OracleType::Varchar2(bytes / widest) };
                statement.bind(at, &sent).map_err(fail)
            }
            // A RAW by the most of a RAW of PL/SQL, 32767 bytes, as texts have at least 8191 characters: a value
            // which the block gives and which is longer than the host variable comes back whole, so that it is
            // refused (`Executing::fitted_bytes`) and not ORA-06502 of the size of the bind, which is the
            // program's (OCI Programmer's Guide 19c, GUID-2A4C92CD; T0526).
            BindKind::Raw if plsql => {
                let mut sent = self.bound(b)?;
                if let OracleType::Raw(size) = &mut sent.oratype {
                    *size = (*size).max(DPI_MAX_BASIC_BUFFER_SIZE);
                }
                statement.bind(at, &sent).map_err(fail)
            }
            _ => {
                let sent = self.bound(b)?;
                statement.bind(at, &sent).map_err(fail)
            }
        }
    }

    /// The value of a bind variable. A locator of a LOB is the LOB of the database which it
    /// holds, or NULL of its type when it holds none (Pro*COBOL Programmer's Guide 10.2, 13-5,
    /// 13-8).
    fn bound(&self, b: &Bind) -> Answered<Sent> {
        let refused = |what: &str| {
            let shown = b.value.as_ref().map_or(String::new(), |c| c.ascii().map_or_else(|| format!("{c:?}"), str::to_string));
            Failed::Refused(format!("{shown} is no {what} for the database"))
        };
        // The values of the other kinds are ASCII texts (`Bind`).
        let ascii = |what: &str| -> Answered<Option<&str>> {
            match &b.value {
                None => Ok(None),
                Some(c) => c.ascii().map(Some).ok_or_else(|| refused(what)),
            }
        };
        Ok(match b.kind {
            // A text as its bytes, in the character set of the connection (see [`Codec`]), in a
            // VARCHAR2 sized to them (`text_chars`, T0551).
            BindKind::Text => {
                let chars = text_chars(b.value.as_ref().map_or(0, |c| c.0.len()), self.widest());
                Sent { value: SentValue::Chars(b.value.as_ref().map(|c| c.0.clone())), oratype: OracleType::Varchar2(chars) }
            }
            // CHARF, as a CHAR of the size of its host variable, with its trailing blanks, which the
            // database compares blank-padded with a CHAR (Pro*COBOL Programmer's Guide 10.2, 4-23). In
            // a block of PL/SQL it is a CHAR of the bytes of the host variable (`bind_one`).
            BindKind::Char(n) => Sent { value: SentValue::Chars(b.value.as_ref().map(|c| c.0.clone())), oratype: OracleType::Char(n) },
            // A national text, of a PIC N host variable, as an NVARCHAR2, which the database
            // converts to its national character set (Pro*COBOL Developer's Guide 26, 14.8.5). Its
            // characters go in the national encoding of the connection, UTF-8, which has each of
            // them, from the AL16UTF16 of the host variable.
            BindKind::National => {
                let value = b.value.as_ref().map(national_text).transpose().map_err(Failed::Refused)?;
                // Sized to its bytes of UTF-8, up to 4 a character (`text_chars`, T0551).
                let chars = text_chars(value.as_ref().map_or(0, String::len), NATIONAL_WIDEST);
                Sent { value: SentValue::Text(value), oratype: OracleType::NVarchar2(chars) }
            }
            BindKind::Number => Sent { value: SentValue::Text(ascii("NUMBER")?.map(str::to_string)), oratype: OracleType::Number(0, 0) },
            BindKind::Date => {
                let value = match ascii("DATE")? {
                    None => None,
                    Some(t) => Some(timestamp_of(t).ok_or_else(|| refused("DATE"))?),
                };
                Sent { value: SentValue::Date(value), oratype: OracleType::Date }
            }
            BindKind::Boolean => {
                let value = match ascii("BOOLEAN")? {
                    None => None,
                    Some("TRUE") => Some(true),
                    Some("FALSE") => Some(false),
                    Some(_) => return Err(refused("BOOLEAN")),
                };
                Sent { value: SentValue::Boolean(value), oratype: OracleType::Boolean }
            }
            BindKind::Raw => {
                let value = match ascii("RAW")? {
                    None => None,
                    Some(t) => Some(raw_bytes(t).ok_or_else(|| refused("RAW"))?),
                };
                let size = value.as_ref().map_or(1, |bytes| bytes.len().max(1)) as u32;
                Sent { value: SentValue::Raw(value), oratype: OracleType::Raw(size) }
            }
            BindKind::Zoned(_) => return Err(Failed::Refused("internal error: a bind variable of the kind of a column with a time zone".into())),
            BindKind::Locator(kind) => {
                let handle: u64 = ascii("locator of a LOB")?.and_then(|v| v.parse().ok()).ok_or_else(|| refused("locator of a LOB"))?;
                match self.lobs.get(&handle) {
                    Some((_, lob)) => Sent { value: SentValue::Lob(lob.clone()), oratype: lob_oratype(lob.kind()) },
                    None => Sent { value: SentValue::Null, oratype: lob_oratype(lob_kind_of(kind)) },
                }
            }
        })
    }

    /// After a block of PL/SQL (or CALL) `text`, with the values which it gave back to `binds` (`None` for a
    /// bind variable which is no scalar): where NLS_LANG is not the database character set, the first text
    /// bind variable which the block may give a value (`given_values`) and whose value may be one cut to the
    /// bind of the client, for [`Database::text_maybe_cut`] (USQ056). Oracle Database Free 23.26.4 cuts a
    /// longer value to the whole characters within the bytes of that bind, 8191 characters of NLS_LANG
    /// ([`client_bind`]), without an error (T0455, `the_size_of_a_text_bind_in_each_character_set_t0455`),
    /// and no manual tells it (OCI Programmer's Guide 19c, GUID-2A4C92CD). A cut leaves the value longer
    /// than the bytes of the bind less those of one character of NLS_LANG at most (the character which did
    /// not fit), so a shorter value was not cut; one so long may be a value of the block itself, which
    /// Cobaltite cannot tell from a cut one, and is the point.
    /// `sizes`: the bytes of the bind of the client of each of `binds` as it was sent
    /// ([`Oracle::sizes`]); a bind of more than 32767 bytes, a dynamic one of ODPI-C, which grows to
    /// what the block gives, is not cut by the client.
    fn cut_given<'b>(&mut self, text: &Chars, binds: impl Iterator<Item = Option<&'b Bind>>, sizes: &[u32]) {
        self.maybe_cut = None;
        if !self.charsets_differ() {
            return;
        }
        // NLS_LANG has one of the sets of `client_bind` (`Charset::of_nls_lang` refuses AL16UTF16, the
        // only other one of `Charset`).
        let widest = self.widest() as usize;
        let given = super::to_database::given_values(&super::database::Texts(self.codec.0).shown(text));
        for (i, b) in binds.enumerate() {
            let Some(b) = b.filter(|b| b.kind == BindKind::Text && given.get(i).copied().unwrap_or(true)) else { continue };
            let bind = sizes.get(i).copied().unwrap_or(0);
            if bind > DPI_MAX_BASIC_BUFFER_SIZE {
                continue;
            }
            let Some(long) = b.value.as_ref().map(|v| v.0.len()).filter(|&n| n + widest > bind as usize) else { continue };
            self.maybe_cut = Some((long, bind));
            return;
        }
    }

    /// The bytes of the widest character of NLS_LANG ([`widest`]).
    fn widest(&self) -> u32 {
        widest(self.client.as_deref().unwrap_or("AL32UTF8"))
    }

    /// The bytes of the buffer of the client of each of `binds` (`None` for one which is no scalar), as
    /// `bind_one` sizes it, for a text (`BindKind::Text`) in NLS_LANG, in a block of PL/SQL or CALL
    /// (`plsql`) by its declared length too (`given_bytes`), else as `bound` does (`text_chars`), and
    /// for a national text in UTF-8; 0 for the others. Taken before the block runs, as what it gives
    /// back replaces the values.
    fn sizes<'b>(&self, binds: impl Iterator<Item = Option<&'b Bind>>, plsql: bool) -> Vec<u32> {
        let widest = self.widest();
        binds
            .map(|b| match b {
                Some(b) if b.kind == BindKind::Text && plsql => given_bytes(b, widest),
                Some(b) if b.kind == BindKind::Text => text_chars(b.value.as_ref().map_or(0, |v| v.0.len()), widest) * widest,
                Some(b) if b.kind == BindKind::National => {
                    let bytes = b.value.as_ref().and_then(|v| national_text(v).ok()).map_or(0, |t| t.len());
                    text_chars(bytes, NATIONAL_WIDEST) * NATIONAL_WIDEST
                }
                _ => 0,
            })
            .collect()
    }

    /// A failure of `execute` of a block of PL/SQL or CALL: DPI-1037 with ORA-01406 of ODPI-C, where
    /// the block gave a text bind variable more bytes than PL/SQL has for the bind of the client
    /// ([`plsql_bytes`]; NLS_LANG in another set than the database, measured on Oracle Database Free
    /// 23.26.4, T0506), is refused as such; the others as `Codec::fail`.
    /// `texts`: the bytes of the smallest bind of the client of a text bind variable of the block
    /// ([`Oracle::sizes`]), where it has one and no CHARF one, which could give ORA-01406 too; otherwise
    /// (`None`) the failure is that of ODPI-C as it is.
    fn failed_block(&self, e: oracle::Error, texts: Option<u32>) -> Failed {
        let given_too_long = texts.is_some() && e.dpi_code() == Some(1037) && e.to_string().contains("error 1406");
        let set = self.client.as_deref().unwrap_or("AL32UTF8");
        let client = texts.unwrap_or(0);
        match (given_too_long, self.charset().and_then(|database| plsql_bytes(client, set, &database))) {
            (true, Some((plsql, _))) => {
                let client = client.max(client_bind(set).unwrap_or(client));
                Failed::Refused(given_too_long_text(plsql, client / self.widest(), set))
            }
            _ => self.codec.fail(e),
        }
    }

    /// As [`Oracle::cut_given`] for the elements of the host tables of VARCHAR2 of a block (`execute_block`),
    /// bound as a PL/SQL table of VARCHAR2(8000), 8000 characters of NLS_LANG, or of 32767 bytes where the
    /// elements need them (`table_size`, T0569): where NLS_LANG is not the
    /// database character set, Oracle Database Free 23.26.4 gives a longer value back cut to the whole
    /// characters within 8000 times the widest character of NLS_LANG (8000 bytes in US7ASCII, 16000 in
    /// JA16SJIS, 24000 in UTF8, 32000 in AL32UTF8) without an error, as it does a text (T0535,
    /// `host_tables_and_national_binds_in_each_character_set_t0535`); in the same set it does not cut. The
    /// first element which may be a cut one is kept for USQ056, unless a scalar already is. `tables`: the
    /// bytes of an element of each host table as it was bound (`table_size`), 0 for another bind variable.
    fn cut_given_elements(&mut self, text: &Chars, binds: &[Bound], tables: &[u32]) {
        if self.maybe_cut.is_some() || !self.charsets_differ() {
            return;
        }
        let widest = (client_bind(self.client.as_deref().unwrap_or("AL32UTF8")).unwrap_or(0) / TEXT_BIND) as usize;
        let given = super::to_database::given_values(&super::database::Texts(self.codec.0).shown(text));
        for (i, b) in binds.iter().enumerate() {
            let Bound::Table { kind: TableKind::Varchar2, elements, .. } = b else { continue };
            if !given.get(i).copied().unwrap_or(true) {
                continue;
            }
            let bind = tables.get(i).map_or(TABLE_TEXT as usize * widest, |&n| n as usize);
            if let Some(long) = elements.iter().flatten().map(|e| e.0.len()).find(|&n| widest > 0 && n + widest > bind) {
                self.maybe_cut = Some((long, bind as u32));
                return;
            }
        }
    }

    /// After a block of PL/SQL (or CALL) `text`, with the values which it gave back to `binds` (`None` for
    /// one which is no scalar): the first national bind variable (PIC N, an NVARCHAR2 of 8191 characters,
    /// `bound`) which the block may give a value (`given_values`) and whose value, in the UTF-8 in which
    /// the client has it, may be one cut, for [`Database::national_maybe_cut`] (USQ068). Oracle Database
    /// Free 23.26.4 gives a longer value back cut to whole characters without an error, in every
    /// character set of NLS_LANG and of the database (T0535, `host_tables_and_national_binds_in_each_character_set_t0535`:
    /// 10922 characters U+30A2, 32766 bytes of UTF-8, came back as 10921, 32763 bytes; with NLS_LANG in
    /// US7ASCII and no NLS_NCHAR 16383 came back as 10922, but with NLS_NCHAR in AL16UTF16, as run
    /// connects for PIC N, 16383 came back as 10921 in AL32UTF8, US7ASCII, UTF8 and JA16SJIS,
    /// `a_national_bind_cut_usq068_with_the_database_t0535`), while 16383 characters of ASCII come back whole and 16384 are
    /// ORA-06502. A cut value was within 4 bytes (the widest character of UTF-8) of the 32764 bytes of
    /// the bind (8191 x 4) or above them, so a value of fewer than `NATIONAL_BIND` - 3 bytes was not cut.
    /// `sizes` as for [`Oracle::cut_given`]: a national bind of more than 32767 bytes, a dynamic one of
    /// ODPI-C, is not cut by the client (T0551).
    fn national_given<'b>(&mut self, text: &Chars, binds: impl Iterator<Item = Option<&'b Bind>>, sizes: &[u32]) {
        self.national_cut = None;
        let given = super::to_database::given_values(&super::database::Texts(self.codec.0).shown(text));
        for (i, b) in binds.enumerate() {
            let Some(b) = b.filter(|b| b.kind == BindKind::National && given.get(i).copied().unwrap_or(true)) else { continue };
            if sizes.get(i).is_some_and(|&n| n > DPI_MAX_BASIC_BUFFER_SIZE) {
                continue;
            }
            // A value which is no AL16UTF16 counts as one which may be cut.
            let Some(long) = b.value.as_ref().map(|v| national_text(v).map_or(usize::MAX, |t| t.len())).filter(|&n| n > NATIONAL_BIND as usize - 4) else { continue };
            self.national_cut = Some((long, NATIONAL_BIND));
            return;
        }
    }

    fn cursor(&mut self, cursor: &str) -> Answered<&mut OpenCursor> {
        match self.cursors.get_mut(cursor) {
            Some(c) => Ok(c),
            None => Err(Failed::Database { code: 1001, message: "ORA-01001: invalid cursor".into(), offset: None }),
        }
    }

    /// Keeps the warning of the last call to the connection `at`, if it had one, for [`Database::warnings`].
    fn keep_warning(&mut self, at: &str) {
        if let Some(d) = self.connections.get(at).and_then(Connection::last_warning).as_ref().and_then(oracle::Error::db_error) {
            self.warnings.push(d.code());
        }
    }

    /// Those of the connection now, which end with it.
    fn forget_cursors(&mut self) {
        let current = &self.current;
        self.cursors.retain(|_, c| c.at != *current);
        self.lobs.retain(|_, (at, _)| at != current);
    }
}

/// How texts go to the database and come from it. With `Some`, the connection is in the
/// character set of NLS_LANG, as OCI connects for Pro*COBOL (Pro*COBOL Programmer's Guide 12.2,
/// 4-33): the SQL, the values of CHAR data, the names of columns and the messages of errors are
/// its bytes, which the database converts where its own character set is another, and keeps as
/// they are where it is the same (Database Globalization Support Guide 19, "Should the NLS_LANG
/// Setting Match the Database Character Set?", GUID-372A5104). With `None` the connection is in
/// UTF-8, the default of ODPI-C. The texts of [`Database`] are those bytes ([`Chars`]), which go
/// and come as they are, and so are the cells of CHAR data (`Value::Chars`); NCHAR data comes in
/// UTF-8, as characters, and so does CHAR data of a connection in UTF-8 (`Value::Text`).
#[derive(Clone, Copy)]
struct Codec(Option<Charset>);

impl Codec {
    /// The failure of the database, with its message in the character set of the connection, as
    /// it is, without the blanks at its end; those of ODPI-C, DPI-, are not of the database.
    fn fail(self, e: oracle::Error) -> Failed {
        match e.db_error().filter(|_| e.kind() == ErrorKind::OciError) {
            Some(d) => Failed::Database { code: d.code(), message: Chars(super::nls::trim_end_in(self.0, d.message_bytes()).to_vec()), offset: Some(super::database::Offset { at: d.offset(), text: None }) },
            None => Failed::Refused(format!("the Oracle client failed: {e}")),
        }
    }

    fn failer(self) -> impl Fn(oracle::Error) -> Failed + Copy {
        move |e| self.fail(e)
    }
}

/// The bytes of the bind of the client for a national text, an NVARCHAR2 of `TEXT_BIND` characters in
/// the UTF-8 of the connection, up to 4 bytes each (`national_given`, USQ068).
const NATIONAL_BIND: u32 = 4 * TEXT_BIND;

/// The bytes of a character of UTF-8 at most, in which the client sizes the buffer of an NVARCHAR2
/// (`NATIONAL_BIND`).
const NATIONAL_WIDEST: u32 = 4;

/// The refusal of `Oracle::failed_block` (T0533): a block or CALL gave a text bind variable more than the
/// `plsql` bytes which PL/SQL has for the bind of the client, a VARCHAR2 of `chars` characters in
/// NLS_LANG `set`. Java says the same (`CobolDatabase.givenTooLongText`).
fn given_too_long_text(plsql: u32, chars: u32, set: &str) -> String {
    format!(
        "not supported with a database yet: the block or CALL gave a text bind variable a value of more than the {plsql} bytes which \
         PL/SQL has for the bind with which Cobaltite sends a text, a VARCHAR2 of {chars} characters of {set}, at a database in another \
         character set, which the Oracle client does not give back (DPI-1037 with ORA-01406); the OCI Programmer's Guide leaves the \
         size of a bind open (19c, GUID-2A4C92CD)"
    )
}

/// A bind variable as the database takes it, of the type which a block of PL/SQL can also give
/// back: a text, a NUMBER made from it, a DATE or a BOOLEAN (`BindKind`), or a LOB of the
/// database, or NULL of the type of a locator which has no LOB.
struct Sent {
    value: SentValue,
    oratype: OracleType,
}

enum SentValue {
    Text(Option<String>),
    /// A text in the character set of the connection (see [`Codec`]).
    Chars(Option<Vec<u8>>),
    Date(Option<Timestamp>),
    Boolean(Option<bool>),
    /// The bytes of a RAW, which `Bind` has as hexadecimal characters.
    Raw(Option<Vec<u8>>),
    Lob(LobRef),
    Null,
}

impl ToSql for Sent {
    fn oratype(&self, _conn: &Connection) -> oracle::Result<OracleType> {
        Ok(self.oratype.clone())
    }

    fn to_sql(&self, val: &mut SqlValue) -> oracle::Result<()> {
        match &self.value {
            SentValue::Text(v) => v.as_deref().to_sql(val),
            SentValue::Chars(v) => match v {
                Some(bytes) => CharBytes::new(bytes.clone()).to_sql(val),
                None => val.set_null(),
            },
            SentValue::Date(v) => v.to_sql(val),
            SentValue::Boolean(v) => v.to_sql(val),
            SentValue::Raw(v) => match v {
                Some(bytes) => (bytes, &self.oratype).to_sql(val),
                None => val.set_null(),
            },
            SentValue::Lob(l) => l.to_sql(val),
            SentValue::Null => val.set_null(),
        }
    }
}

/// A LOB of the database as a bind variable, and its type.
impl ToSql for LobRef {
    fn oratype(&self, _conn: &Connection) -> oracle::Result<OracleType> {
        Ok(lob_oratype(self.kind()))
    }

    fn to_sql(&self, val: &mut SqlValue) -> oracle::Result<()> {
        match self {
            LobRef::Blob(l) => l.to_sql(val),
            LobRef::Clob(l) => l.to_sql(val),
            LobRef::Nclob(l) => l.to_sql(val),
            LobRef::Bfile(l) => l.to_sql(val),
        }
    }
}

/// The type of a bind variable of a LOB.
fn lob_oratype(kind: LobKind) -> OracleType {
    match kind {
        LobKind::Blob => OracleType::BLOB,
        LobKind::Clob => OracleType::CLOB,
        LobKind::Nclob => OracleType::NCLOB,
        LobKind::Bfile => OracleType::BFILE,
    }
}

/// The type of a LOB of `LobType`, as a bind variable's.
fn lob_kind_of(kind: LobType) -> LobKind {
    match kind {
        LobType::Blob => LobKind::Blob,
        LobType::Clob => LobKind::Clob,
        LobType::Nclob => LobKind::Nclob,
        LobType::Bfile => LobKind::Bfile,
    }
}

/// A DATE as `Bind` has it, `YYYY-MM-DD HH:MI:SS` with `-` before a year BC.
fn timestamp_of(text: &str) -> Option<Timestamp> {
    let (sign, rest) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text),
    };
    let (date, time) = rest.split_once(' ')?;
    let mut d = date.split('-').map(|p| p.parse::<u32>().ok());
    let (y, m, day) = (d.next()??, d.next()??, d.next()??);
    let mut t = time.split(':').map(|p| p.parse::<u32>().ok());
    let (h, mi, s) = (t.next()??, t.next()??, t.next()??);
    if d.next().is_some() || t.next().is_some() {
        return None;
    }
    Timestamp::new(sign * i32::try_from(y).ok()?, m, day, h, mi, s, 0).ok()
}

/// A DATE of the database as `Bind` has it ([`timestamp_of`]).
fn date_text(t: Timestamp) -> Chars {
    let sign = if t.year() < 0 { "-" } else { "" };
    Chars::utf8(format!("{sign}{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.year().abs(), t.month(), t.day(), t.hour(), t.minute(), t.second()))
}

/// What a block of PL/SQL gave back to the bind variable `i` (from 1), as `Bind` has it.
fn given_back(codec: Codec, statement: &Statement, i: usize, b: &Bind) -> Answered<Option<Chars>> {
    let fail = codec.failer();
    match b.kind {
        BindKind::Date => {
            let t: Option<Timestamp> = statement.bind_value(i).map_err(fail)?;
            Ok(t.map(date_text))
        }
        // A locator is a LOB of the database, which a block leaves as it was: its handle stays.
        // The last is no kind of a bind variable (`Oracle::bound` refuses it).
        BindKind::Locator(_) | BindKind::Zoned(_) => Ok(b.value.clone()),
        // A RAW which a block gave back, as hexadecimal characters.
        BindKind::Raw => {
            let v: Option<Vec<u8>> = statement.bind_value(i).map_err(fail)?;
            Ok(v.map(|bytes| Chars::utf8(bytes.iter().map(|b| format!("{b:02X}")).collect::<String>())))
        }
        // A text in the character set of the connection, as it is.
        BindKind::Text | BindKind::Char(_) => Ok(statement.bind_value::<_, Option<CharBytes>>(i).map_err(fail)?.map(|b| Chars(b.into_vec()))),
        // A national text in the UTF-8 of the connection, as the AL16UTF16 of a PIC N host variable.
        BindKind::National => Ok(statement.bind_value::<_, Option<String>>(i).map_err(fail)?.map(|t| national_chars(&t))),
        _ => Ok(statement.bind_value::<_, Option<String>>(i).map_err(fail)?.map(Chars::utf8)),
    }
}

/// How the rows of a cursor are fetched: of a query, and of a cursor variable which a block opens,
/// which takes them from the statement of the block.
fn for_rows(builder: &mut StatementBuilder) {
    for_rows_into(builder, 0, Vec::new(), Vec::new(), Vec::new());
}

/// The same, with `ahead` rows fetched by the execution and with each batch after it, as PREFETCH of Pro*COBOL
/// has it, and with the columns which go into locators of LOBs, `true` from the first: those are
/// fetched as LOBs. And those which go into PIC N host variables, `true` from the first: those are
/// fetched in the national character set (`national_define`). And those which go into host
/// variables of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW, `true` from the first:
/// a RAW or LONG RAW column of those is fetched as it is, as its bytes.
fn for_rows_into(builder: &mut StatementBuilder, ahead: u32, locators: Vec<bool>, nationals: Vec<bool>, raws: Vec<bool>) {
    if locators.contains(&true) {
        builder.lob_locator();
    }
    // One row at a time; OCI fetches `ahead` rows before they are wanted, and no memory limits them.
    builder.prefetch_rows(ahead).fetch_array_size(1);
    // A date, a time, an interval, RAW or a BLOB into a character host variable: Oracle
    // converts it to characters, a DATE and the others with the NLS formats of the session
    // (Pro*COBOL Programmer's Guide 10.2, 4-36, "Explicit Control Over DATE String Format";
    // 23, 4.12), RAW and LONG RAW as hexadecimal characters (23, 4.13.5). Defining the columns
    // as texts makes the database do that conversion; a BLOB has none to characters (SQL
    // Language Reference 23, Table 2-9), so the database refuses it. LONG RAW is defined as
    // LONG, whose buffer grows with it, as it can be longer than a VARCHAR2. Into a RAW host
    // variable RAW and LONG RAW come with no conversion (10.2, Table 4-9 on 4-31; 23, 4.1.2.15,
    // 4.1.2.22): they stay as they are.
    builder.define(column_define(locators, nationals, raws));
}

/// The function which chooses how each column is defined, for `for_rows_into` and for a cursor
/// variable at its first FETCH (`Database::nationals`): see there.
fn column_define(locators: Vec<bool>, nationals: Vec<bool>, raws: Vec<bool>) -> impl Fn(u32, &OracleType) -> Option<OracleType> + Send + Sync + 'static {
    move |i, t| match t {
        _ if locators.get(i as usize - 1) == Some(&true) => None,
        OracleType::Raw(_) | OracleType::LongRaw if raws.get(i as usize - 1) == Some(&true) => None,
        _ if nationals.get(i as usize - 1) == Some(&true) => national_define(t),
        OracleType::Date
        | OracleType::Timestamp(_)
        | OracleType::TimestampTZ(_)
        | OracleType::TimestampLTZ(_)
        | OracleType::IntervalDS(..)
        | OracleType::IntervalYM(_)
        | OracleType::BLOB
        | OracleType::Raw(_) => Some(OracleType::Varchar2(4000)),
        // A BINARY_FLOAT or a BINARY_DOUBLE into a character host variable is converted by the
        // database, as SELECT of one into a VARCHAR2 does (measured on Oracle Database Free
        // 23.26.4: 1.5f is '1.5E+000', 0.1d '1.0000000000000001E-001', NaN 'Nan', infinity 'Inf');
        // the 17 digits of a BINARY_DOUBLE and 9 of a BINARY_FLOAT give the value back exactly.
        OracleType::BinaryFloat | OracleType::BinaryDouble => Some(OracleType::Varchar2(4000)),
        OracleType::LongRaw => Some(OracleType::Long),
        _ => None,
    }
}

/// What a column of the type `t` of a query is for a numeric host variable. The names are those which Oracle Database Free 23.26.4 has in
/// the text of ORA-00932 (design/probes/procobol-sqlca/oci-10.txt, "C16", oci-17.txt and oci-18.txt); one which was not measured is
/// [`ColumnType::Unknown`]. So are ROWID and UROWID: the text has DTYRID for the one and ROWID for the other, and ODPI-C has one type for both.
fn column_type(t: &OracleType) -> ColumnType {
    match t {
        OracleType::Char(_) | OracleType::Varchar2(_) | OracleType::NChar(_) | OracleType::NVarchar2(_) => ColumnType::Text,
        OracleType::Date => ColumnType::NoNumber("DATE"),
        OracleType::Timestamp(_) => ColumnType::NoNumber("TIMESTAMP"),
        OracleType::TimestampTZ(_) => ColumnType::NoNumber("TIMESTAMP WITH TIME ZONE"),
        OracleType::TimestampLTZ(_) => ColumnType::NoNumber("TIMESTAMP WITH LOCAL TIME ZONE"),
        OracleType::IntervalDS(..) => ColumnType::NoNumber("INTERVAL DAY TO SECOND"),
        OracleType::IntervalYM(_) => ColumnType::NoNumber("INTERVAL YEAR TO MONTH"),
        OracleType::Raw(_) => ColumnType::NoNumber("BINARY"),
        OracleType::CLOB | OracleType::NCLOB => ColumnType::NoNumber("CLOB"),
        OracleType::BLOB => ColumnType::NoNumber("BLOB"),
        OracleType::BFILE => ColumnType::NoNumber("BFILE"),
        OracleType::Rowid => ColumnType::Unknown("ROWID or UROWID"),
        OracleType::Long => ColumnType::Unknown("LONG"),
        OracleType::LongRaw => ColumnType::Unknown("LONG RAW"),
        OracleType::Number(..) | OracleType::Float(_) | OracleType::Int64 | OracleType::UInt64 | OracleType::BinaryFloat | OracleType::BinaryDouble | OracleType::Boolean => ColumnType::Other,
        _ => ColumnType::Unknown("JSON, XMLTYPE, VECTOR, REF CURSOR or of an object"),
    }
}

/// How a column which goes into a PIC N host variable is fetched. Pro*COBOL defines the PIC N buffer
/// in the national character set with CHARSET_PICN=NCHAR_CHARSET, the default (Pro*COBOL
/// Developer's Guide 26, 14.8.5; Programmer's Guide 12.2, 4.9.6.2 on 4-34), so Oracle converts
/// CHAR data to it, and not to the character set of NLS_LANG, which would put its replacement
/// character for one which it lacks (é is `e` in JA16SJIS, see `nls`). Defining the column as an
/// NVARCHAR2 makes the database do that conversion; it comes as characters (`Value::Text`). Its
/// size in characters is that of the column in bytes, which has no more characters, up to the 8191
/// of a text bind (`TEXT_BIND`). What is defined as a text for a character host variable
/// (`for_rows_into`) is defined as an NVARCHAR2 as well. A LONG and a CLOB stay as they are, in
/// the character set of NLS_LANG, and `row_cells` refuses them; so does a LONG RAW, which is
/// defined as a LONG for characters.
fn national_define(t: &OracleType) -> Option<OracleType> {
    match *t {
        OracleType::Varchar2(n) | OracleType::Char(n) => Some(OracleType::NVarchar2(n.clamp(1, TEXT_BIND))),
        OracleType::Date
        | OracleType::Timestamp(_)
        | OracleType::TimestampTZ(_)
        | OracleType::TimestampLTZ(_)
        | OracleType::IntervalDS(..)
        | OracleType::IntervalYM(_)
        | OracleType::Raw(_)
        | OracleType::BinaryFloat
        | OracleType::BinaryDouble => Some(OracleType::NVarchar2(4000)),
        // A BLOB has no conversion to characters, which the database refuses, as for PIC X.
        OracleType::BLOB => Some(OracleType::Varchar2(4000)),
        OracleType::LongRaw => Some(OracleType::Long),
        _ => None,
    }
}

/// The cells of the row `r` (from 0) of a statement: the columns of `into` which are locators of
/// LOBs get the LOBs of the row (an empty text, or NULL), which go to `kept` with the handle of the
/// locator of that row, for the caller to keep; a row beyond the handles keeps none. A LONG or a
/// CLOB which goes into PIC N (`nationals`) is refused: it is not defined in the national character
/// set (`national_define`), and comes in that of NLS_LANG. A RAW column of `hexed` gives its bytes, from
/// the hexadecimal characters which it was defined to come as (`OpenCursor::hexed`).
fn row_cells(codec: Codec, row: &Row, r: usize, into: &[Option<LobInto>], nationals: &[bool], hexed: &[bool], kept: &mut Vec<(u64, Option<LobRef>)>) -> Answered<Vec<Cell>> {
    let mut cells = Vec::new();
    for i in 0..row.sql_values().len() {
        if nationals.get(i) == Some(&true) {
            let t = row.sql_values()[i].oracle_type().map_err(codec.failer())?;
            if matches!(t, OracleType::Long | OracleType::CLOB) {
                return Err(Failed::Refused(national_refused(i + 1)));
            }
        }
        match into.get(i).and_then(|o| o.as_ref()) {
            None if hexed.get(i) == Some(&true) => cells.push(match cell(codec, row, i)? {
                Cell::Value(Value::Chars(c)) => Cell::Value(Value::Bytes(c.ascii().and_then(raw_bytes).ok_or_else(|| Failed::Refused(format!("internal error: the RAW of the column {} came as {c:?}, which is not hexadecimal (row_cells)", i + 1)))?)),
                Cell::Value(Value::Text(t)) => Cell::Value(Value::Bytes(raw_bytes(&t).ok_or_else(|| Failed::Refused(format!("internal error: the RAW of the column {} came as {t:?}, which is not hexadecimal (row_cells)", i + 1)))?)),
                other => other,
            }),
            None => cells.push(cell(codec, row, i)?),
            Some(LobInto { handles, kind }) => {
                let lob = LobRef::of_column(codec, row, i, *kind)?;
                cells.push(if lob.is_some() { Cell::Value(Value::Text(String::new())) } else { Cell::Null });
                if let Some(&handle) = handles.get(r) {
                    kept.push((handle, lob));
                }
            }
        }
    }
    Ok(cells)
}

fn cell(codec: Codec, row: &Row, i: usize) -> Answered<Cell> {
    let fail = codec.failer();
    let v = &row.sql_values()[i];
    if v.is_null().map_err(fail)? {
        return Ok(Cell::Null);
    }
    let t = v.oracle_type().map_err(fail)?.clone();
    match t {
        OracleType::Number(..) | OracleType::Float(_) | OracleType::Int64 => {
            let text: String = v.get().map_err(fail)?;
            match super::database::oracle_value(&text) {
                Some(v) => Ok(Cell::Value(v)),
                None => Err(Failed::Refused(format!("the number {text} of the column {} of a row is no NUMBER of Oracle (SQL Language Reference 23, 2-12)", i + 1))),
            }
        }
        OracleType::BinaryFloat | OracleType::BinaryDouble => Ok(Cell::Value(Value::Text(v.get().map_err(fail)?))),
        // A CLOB and an NCLOB come whole, as the crate fetches them as LONG: their text, which is cut
        // to its host variable as any text is (4-19). Those of CHAR data are the bytes of the
        // character set of NLS_LANG, as they are (`Codec`), those of NCHAR data characters, which
        // come in UTF-8. A connection in UTF-8, without NLS_LANG or with one which is not
        // supported, gives CHAR data as characters too, which the program then takes as texts of
        // its own: one which is not ASCII is refused without NLS_LANG (`Executing::host_bytes`).
        OracleType::Varchar2(_) | OracleType::Char(_) | OracleType::Long | OracleType::CLOB => {
            let bytes = v.get::<CharBytes>().map_err(fail)?.into_vec();
            match codec.0 {
                Some(_) => Ok(Cell::Value(Value::Chars(Chars(bytes)))),
                None => String::from_utf8(bytes).map(|t| Cell::Value(Value::Text(t))).map_err(|e| Failed::Refused(format!("the Oracle client gave a text which is not UTF-8: {e}"))),
            }
        }
        // A ROWID is the text of base 64 of its bytes (SQL Language Reference 23, "ROWID
        // Pseudocolumn"), or of `*` and base 64 for a universal ROWID: ASCII.
        OracleType::Rowid => {
            let bytes = v.get::<CharBytes>().map_err(fail)?.into_vec();
            match String::from_utf8(bytes) {
                Ok(text) if text.is_ascii() => Ok(Cell::Value(Value::Text(text))),
                Ok(text) => Err(Failed::Refused(format!("the ROWID {text:?} of the column {} of a row is not ASCII", i + 1))),
                Err(e) => Err(Failed::Refused(format!("the ROWID X'{}' of the column {} of a row is not ASCII", super::nls::hex(e.as_bytes()), i + 1))),
            }
        }
        OracleType::NVarchar2(_) | OracleType::NChar(_) | OracleType::NCLOB => Ok(Cell::Value(Value::Text(v.get().map_err(fail)?))),
        // TRUE or FALSE of Oracle 23, which a PIC 9 or a PIC X host variable gets (Pro*COBOL
        // Programmer's Guide 23, 5.4).
        OracleType::Boolean => Ok(Cell::Boolean(v.get().map_err(fail)?)),
        // A RAW or LONG RAW into a RAW host variable, which is not converted (`column_define`):
        // its bytes (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31; 23, 4.1.2.15).
        OracleType::Raw(_) | OracleType::LongRaw => Ok(Cell::Value(Value::Bytes(v.get::<Vec<u8>>().map_err(fail)?))),
        // Those of a statement of a block, which the interpreter takes as they are (`Database::open_of_block`).
        OracleType::Date | OracleType::Timestamp(_) => {
            let t: Timestamp = v.get().map_err(fail)?;
            if t.year() < 1 {
                return Err(Failed::Refused(format!("not supported yet in PL/SQL: the date before the year 1 of the column {} of a row", i + 1)));
            }
            // As many digits as the column has, which TO_CHAR gives by default.
            let fraction = match v.oracle_type().map_err(fail)? {
                OracleType::Timestamp(n) => Some(format!("{:09}", t.nanosecond())[..usize::from(*n).min(9)].to_string()),
                _ => None,
            };
            Ok(Cell::Datetime(crate::Datetime { date: Some((t.year() as u32, t.month(), t.day())), time: Some((t.hour(), t.minute(), t.second())), fraction }))
        }
        // Dates, times, intervals and BLOB are defined as texts (`column_define`), and so are RAW
        // and LONG RAW columns which go into no RAW host variable, so that the database converts
        // them as it does for a character host variable (the hexadecimal characters of a RAW,
        // Table 4-9 note 3); these are the rest.
        other => Err(Failed::Refused(format!("not supported with a database yet: the column {} of the type {other}; TO_CHAR makes it a text", i + 1))),
    }
}

impl Database for Oracle {
    fn at(&mut self, connection: &str) {
        connection.clone_into(&mut self.current);
        self.rowid = None;
    }

    fn connect(&mut self, user: &str, password: &str, using: Option<&str>) -> Answered<()> {
        // USING of the program before connect of [database].
        let at = using.unwrap_or(&self.connect).to_string();
        let fail = self.codec.failer();
        self.forget_cursors();
        let mut connector = Connector::new(user, password, &at);
        // In the character set of NLS_LANG, as OCI connects for Pro*COBOL (see `Codec`); the user
        // name and the password are in it too (ODPI-C, dpiCommonCreateParams), which the crate
        // takes as UTF-8, so only ASCII.
        if let Some(name) = &self.client {
            if !(user.is_ascii() && password.is_ascii()) {
                return Err(Failed::Refused(format!("not supported: a user name or a password which is not ASCII, with NLS_LANG of {name}")));
            }
            connector.encoding(name).map_err(fail)?;
        }
        // Without the statement cache of ODPI-C: a text which is prepared once with and once without
        // locators of LOBs (`for_rows_into`) would get the statement of the other, whose CLOB is
        // defined otherwise, and the server answers ORA-03106 (measured on Oracle Database Free
        // 23.26.4; vendor/oracle/README.cobaltite.md).
        connector.stmt_cache_size(0);
        let c = connector.connect().map_err(fail)?;
        if let Some(version) = self.version {
            let (server, _) = c.server_version().map_err(fail)?;
            if server.major() != i32::from(version) {
                let major = server.major();
                return Err(Failed::Refused(format!(
                    "the database at {at} is Oracle Database {server}, of major version {major}, but kind of [database] is \"oracle:{version}\""
                )));
            }
        }
        // The language and territory of NLS_LANG of the description, or else of the instance, not
        // those of the environment of the process, which OCI took; and the character set of the
        // database, in one round trip (`session_block`).
        let charset: String = {
            let mut s = c.statement(&super::database::session_block(self.nls.as_ref())).build().map_err(fail)?;
            s.bind(1, &OracleType::Varchar2(128)).map_err(fail)?;
            s.execute(&[]).map_err(fail)?;
            s.bind_value(1).map_err(fail)?
        };
        self.charsets.insert(self.current.clone(), charset);
        self.connections.insert(self.current.clone(), c);
        // The empty LOBs of ALLOCATE which came before the connection (13-5).
        let pending = std::mem::take(&mut self.pending);
        for (handle, kind) in pending {
            self.create_empty(handle, kind)?;
        }
        Ok(())
    }

    fn compiles_blocks(&self) -> bool {
        true
    }

    fn compiled_with_errors(&mut self) -> bool {
        std::mem::take(&mut self.compiled_with_errors)
    }

    fn execute(&mut self, text: &Chars, binds: &mut [Bind]) -> Answered<u64> {
        self.compiled_with_errors = false;
        self.maybe_cut = None;
        self.national_cut = None;
        // Only a block or CALL looks at them.
        let sizes = self.sizes(binds.iter().map(Some), true);
        let fail = self.codec.failer();
        let sql = text.0.clone();
        let c = self.connection()?;
        let mut statement = c.statement_bytes(&sql).build().map_err(fail)?;
        let (plsql, ddl) = (statement.is_plsql(), statement.is_ddl());
        for (i, b) in binds.iter().enumerate() {
            self.bind_one(&mut statement, i + 1, b, plsql)?;
        }
        if let Err(e) = statement.execute(&[]) {
            let charf = binds.iter().any(|b| matches!(b.kind, BindKind::Char(_)));
            let texts = binds.iter().zip(&sizes).filter(|(b, _)| b.kind == BindKind::Text && !charf).map(|(_, &n)| n).min();
            return Err(if plsql { self.failed_block(e, texts) } else { fail(e) });
        }
        if plsql {
            for (i, b) in binds.iter_mut().enumerate() {
                b.value = given_back(self.codec, &statement, i + 1, b)?;
            }
        }
        let n = statement.row_count().map_err(fail)?;
        let rowid = statement.last_row_id().map_err(fail)?;
        drop(statement);
        self.rowid = rowid;
        let before = self.warnings.len();
        self.keep_warning(&self.current.clone());
        // Success with information of OCI (Database Error Messages 19, ORA-24344), of this statement and not of one before it.
        self.compiled_with_errors = ddl && self.warnings[before..].contains(&24344);
        if plsql {
            self.cut_given(text, binds.iter().map(Some), &sizes);
            self.national_given(text, binds.iter().map(Some), &sizes);
        }
        Ok(n)
    }

    fn execute_block(&mut self, text: &Chars, binds: &mut [Bound]) -> Answered<u64> {
        self.maybe_cut = None;
        self.national_cut = None;
        let sizes = self.sizes(binds.iter().map(|b| match b {
            Bound::One(b) => Some(b),
            Bound::Table { .. } | Bound::Cursor(_) => None,
        }), true);
        let widest = self.widest();
        let mut tables = Vec::with_capacity(binds.len());
        for (i, b) in binds.iter().enumerate() {
            tables.push(match b {
                Bound::Table { kind, elements, declared } => {
                    table_size(*kind, elements, *declared, widest).map_err(|(j, bytes, most)| Failed::Refused(long_element(*kind, i + 1, j + 1, bytes, most)))?
                }
                Bound::One(_) | Bound::Cursor(_) => 0,
            });
        }
        if self.charsets_differ() {
            let client = self.client.as_deref().unwrap_or("AL32UTF8");
            let shown = super::database::Texts(self.codec.0).shown(text);
            for (i, b) in binds.iter().enumerate() {
                let Bound::Table { kind, elements, .. } = b else { continue };
                // One of which the block only gives the elements a value does not read them.
                if let Some((j, bytes, most)) = short_char(*kind, elements, client).filter(|_| !super::to_database::only_given(&shown, &(i + 1).to_string())) {
                    return Err(Failed::Refused(short_char_text(i + 1, j + 1, bytes, most, client, &self.charset().unwrap_or_default())));
                }
            }
        }
        let fail = self.codec.failer();
        let sql = text.0.clone();
        let c = self.connection()?;
        // A cursor variable which it opens takes how its rows are fetched from the statement.
        let mut builder = c.statement_bytes(&sql);
        for_rows(&mut builder);
        let mut statement = builder.build().map_err(fail)?;
        for (i, b) in binds.iter().enumerate() {
            match b {
                Bound::One(b) => {
                    self.bind_one(&mut statement, i + 1, b, true)?;
                }
                Bound::Cursor(_) => statement.bind(i + 1, &OracleType::RefCursor).map_err(fail)?,
                Bound::Table { kind, elements, .. } => {
                    // In the character set of the connection, as texts are (`Codec`).
                    let values: Vec<Option<&[u8]>> = elements.iter().map(|e| e.as_ref().map(|c| c.0.as_slice())).collect();
                    // CHARF as SQLT_AFC with `value_sz` of the bytes of an element and `maxarr_len`
                    // of the elements passed (Pro*COBOL Programmer's Guide 19c, 4.1.2.2
                    // GUID-C6E97CC3, 6.6 GUID-F737A34F, 6.6.1 GUID-FD098D13; T0387). The others
                    // with sizes of at most the 32767 bytes of a variable which is not a dynamic bind
                    // (`table_size`), which count bytes too (T0908).
                    match kind {
                        TableKind::Charf(n) => statement.bind_char_array_bytes(i + 1, &values, *n).map_err(fail)?,
                        TableKind::Number => statement.bind_array_bytes(i + 1, &values, &OracleType::Number(0, 0)).map_err(fail)?,
                        TableKind::Char => statement.bind_char_array_bytes(i + 1, &values, tables[i]).map_err(fail)?,
                        TableKind::Varchar2 => statement.bind_varchar2_array_bytes(i + 1, &values, tables[i]).map_err(fail)?,
                        // The bytes, which Oracle takes with no conversion (Table 4-9 on 4-31).
                        TableKind::Raw => {
                            let raws: Vec<Option<Vec<u8>>> = elements
                                .iter()
                                .map(|e| e.as_ref().map(|c| c.ascii().and_then(raw_bytes).ok_or_else(|| Failed::Refused(format!("{c:?} is no RAW for the database")))).transpose())
                                .collect::<Answered<_>>()?;
                            let raws: Vec<Option<&[u8]>> = raws.iter().map(Option::as_deref).collect();
                            statement.bind_array_bytes(i + 1, &raws, &OracleType::Raw(tables[i])).map_err(fail)?
                        }
                    }
                }
            }
        }
        if let Err(e) = statement.execute(&[]) {
            let ones = || binds.iter().filter_map(|b| if let Bound::One(b) = b { Some(b) } else { None });
            let charf = binds.iter().any(|b| matches!(b, Bound::Table { kind: TableKind::Charf(_), .. }));
            let charf = charf || ones().any(|b| matches!(b.kind, BindKind::Char(_)));
            let texts = binds.iter().zip(&sizes).filter(|(b, _)| matches!(b, Bound::One(b) if b.kind == BindKind::Text) && !charf).map(|(_, &n)| n).min();
            return Err(self.failed_block(e, texts));
        }
        let mut opened = Vec::new();
        for (i, b) in binds.iter_mut().enumerate() {
            match b {
                Bound::One(b) => b.value = given_back(self.codec, &statement, i + 1, b)?,
                Bound::Table { kind, elements, .. } => {
                    let got = statement.array_value_bytes(i + 1).map_err(fail)?;
                    let chars = |bytes: Vec<u8>| match kind {
                        TableKind::Raw => Chars::utf8(bytes.iter().map(|b| format!("{b:02X}")).collect::<String>()),
                        _ => Chars(bytes),
                    };
                    *elements = got.into_iter().map(|e| e.map(&chars)).collect();
                }
                // One which the block did not open is NULL, and a FETCH from it gets what the
                // database says of a cursor which is not open.
                Bound::Cursor(name) => {
                    if let Some(cursor) = statement.bind_value::<_, Option<RefCursor>>(i + 1).map_err(fail)? {
                        opened.push((name.clone(), cursor.into_result_set()));
                    }
                }
            }
        }
        let n = statement.row_count().map_err(fail)?;
        let rowid = statement.last_row_id().map_err(fail)?;
        drop(statement);
        self.rowid = rowid;
        self.keep_warning(&self.current.clone());
        self.cut_given(text, binds.iter().map(|b| match b {
            Bound::One(b) => Some(b),
            Bound::Table { .. } | Bound::Cursor(_) => None,
        }), &sizes);
        self.cut_given_elements(text, binds, &tables);
        self.national_given(text, binds.iter().map(|b| match b {
            Bound::One(b) => Some(b),
            Bound::Table { .. } | Bound::Cursor(_) => None,
        }), &sizes);
        for (name, rows) in opened {
            self.cursors.insert(name, OpenCursor { at: self.current.clone(), rows, nationals: Vec::new(), defined_raws: None, hexed: Vec::new() });
        }
        Ok(n)
    }

    fn execute_many(&mut self, text: &Chars, rows: &[Vec<Bind>]) -> (u64, Answered<()>) {
        let fail = self.codec.failer();
        let sql = text.0.clone();
        let c = match self.connection() {
            Ok(c) => c,
            Err(e) => return (0, Err(e)),
        };
        // One more than the rows, so that appending the last does not execute it already.
        let mut batch = match c.batch_bytes(&sql, rows.len() + 1).build() {
            Ok(b) => b,
            Err(e) => return (0, Err(fail(e))),
        };
        // Each column of texts with the type of its longest value (`text_chars`, T0551), set before the
        // first row: otherwise the batch takes the type of the first row as `po2` of its size, and on
        // DPI-1019 of a longer one grows it only to the type of that value (vendor/oracle/src/batch.rs,
        // `BindType::new`, `bind_internal`).
        let sizes: Vec<Vec<u32>> = rows.iter().map(|row| self.sizes(row.iter().map(Some), false)).collect();
        let widest = self.widest();
        for (j, first) in rows.first().into_iter().flatten().enumerate() {
            if !rows.iter().all(|row| row.get(j).is_some_and(|b| b.kind == first.kind)) {
                continue;
            }
            let most = || sizes.iter().filter_map(|s| s.get(j).copied()).max().unwrap_or(0);
            let oratype = match first.kind {
                BindKind::Text => OracleType::Varchar2(most() / widest),
                BindKind::National => OracleType::NVarchar2(most() / NATIONAL_WIDEST),
                // Of its size, as `bound` binds it outside a batch, not `po2` of it, from which an
                // expression could be one of more than 4000 bytes only in a batch (T0623).
                BindKind::Char(n) => OracleType::Char(n),
                _ => continue,
            };
            if let Err(e) = batch.set_type(j + 1, &oratype) {
                return (0, Err(fail(e)));
            }
        }
        for row in rows {
            let values = match row.iter().map(|b| self.bound(b)).collect::<Answered<Vec<Sent>>>() {
                Ok(v) => v,
                Err(e) => return (0, Err(e)),
            };
            let params: Vec<&dyn ToSql> = values.iter().map(|s| s as &dyn ToSql).collect();
            if let Err(e) = batch.append_row(&params) {
                return (0, Err(fail(e)));
            }
        }
        let done = batch.execute().map_err(fail);
        match batch.row_count() {
            Ok(n) => (n, done),
            Err(e) => (0, done.and(Err(fail(e)))),
        }
    }

    fn returning(&mut self, text: &Chars, binds: &[Bind], into: &[Returning]) -> Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        let fail = self.codec.failer();
        let sql = text.0.clone();
        let c = self.connection()?;
        let mut statement = c.statement_bytes(&sql).build().map_err(fail)?;
        for (i, b) in binds.iter().enumerate() {
            let sent = self.bound(b)?;
            statement.bind(i + 1, &sent).map_err(fail)?;
        }
        for (j, r) in into.iter().enumerate() {
            let t = match r {
                Returning::Number => OracleType::Number(0, 0),
                Returning::Text => OracleType::Varchar2(32767),
                // In the national character set, as a PIC N host variable has it (14.8.5).
                Returning::National => OracleType::NVarchar2(TEXT_BIND),
                Returning::Boolean => OracleType::Boolean,
                Returning::Date => OracleType::Date,
                // A RAW host variable: a RAW, whose bytes come with no conversion (Table 4-9 on
                // 4-31), of the size of the text above.
                Returning::Raw => OracleType::Raw(32767),
                Returning::Lob(_, kind) => lob_oratype(*kind),
            };
            statement.bind(binds.len() + j + 1, &t).map_err(fail)?;
        }
        statement.execute(&[]).map_err(fail)?;
        // What each bind variable of INTO got, a value for each row: for a locator of a LOB the
        // LOB of the row, which the database keeps for its handle.
        enum Column {
            Text(Vec<Option<Chars>>),
            Lob(Vec<Option<LobRef>>, u64),
        }
        let mut columns = Vec::new();
        let mut n = 0;
        for (j, r) in into.iter().enumerate() {
            let i = binds.len() + j + 1;
            let column = match r {
                Returning::Lob(handle, kind) => {
                    let lobs: Vec<Option<LobRef>> = match kind {
                        LobKind::Blob => statement.returned_values::<_, Option<Blob>>(i).map_err(fail)?.into_iter().map(|l| l.map(LobRef::Blob)).collect(),
                        LobKind::Clob => statement.returned_values::<_, Option<Clob>>(i).map_err(fail)?.into_iter().map(|l| l.map(LobRef::Clob)).collect(),
                        LobKind::Nclob => statement.returned_values::<_, Option<Nclob>>(i).map_err(fail)?.into_iter().map(|l| l.map(LobRef::Nclob)).collect(),
                        LobKind::Bfile => statement.returned_values::<_, Option<Bfile>>(i).map_err(fail)?.into_iter().map(|l| l.map(LobRef::Bfile)).collect(),
                    };
                    Column::Lob(lobs, *handle)
                }
                Returning::Date => Column::Text(statement.returned_values::<_, Option<Timestamp>>(i).map_err(fail)?.into_iter().map(|t| t.map(date_text)).collect()),
                Returning::Boolean => Column::Text(
                    statement.returned_values::<_, Option<bool>>(i).map_err(fail)?.into_iter().map(|b| b.map(|x| Chars::utf8(if x { "TRUE" } else { "FALSE" }))).collect(),
                ),
                Returning::Number => Column::Text(statement.returned_values::<_, Option<String>>(i).map_err(fail)?.into_iter().map(|v| v.map(Chars::utf8)).collect()),
                // In the character set of the connection, as it is (`Codec`).
                Returning::Text => Column::Text(statement.returned_values::<_, Option<CharBytes>>(i).map_err(fail)?.into_iter().map(|b| b.map(|b| Chars(b.into_vec()))).collect()),
                // The bytes of a RAW as they are, for a RAW host variable.
                Returning::Raw => Column::Text(statement.returned_values::<_, Option<Vec<u8>>>(i).map_err(fail)?.into_iter().map(|b| b.map(Chars)).collect()),
                // Characters in the UTF-8 of the connection, as the AL16UTF16 of a PIC N host variable.
                Returning::National => Column::Text(statement.returned_values::<_, Option<String>>(i).map_err(fail)?.into_iter().map(|t| t.map(|t| national_chars(&t))).collect()),
            };
            n = n.max(match &column {
                Column::Text(c) => c.len(),
                Column::Lob(c, _) => c.len(),
            });
            columns.push(column);
        }
        let count = statement.row_count().map_err(fail)?;
        let rowid = statement.last_row_id().map_err(fail)?;
        drop(statement);
        self.rowid = rowid;
        let at = self.current.clone();
        let mut rows = Vec::with_capacity(n);
        for r in 0..n {
            let mut row = Vec::with_capacity(columns.len());
            for col in &columns {
                match col {
                    Column::Text(c) => row.push(c[r].clone()),
                    Column::Lob(lobs, handle) => match &lobs[r] {
                        Some(lob) => {
                            self.lobs.insert(*handle, (at.clone(), lob.clone()));
                            row.push(Some(Chars::default()));
                        }
                        None => {
                            self.lobs.remove(handle);
                            row.push(None);
                        }
                    },
                }
            }
            rows.push(row);
        }
        Ok((count, rows))
    }

    /// As [`Oracle::returning`], with what a block of PL/SQL does when RETURNING INTO a scalar
    /// gets more rows than `kept` (1 for a statement of its own, 0 for the later iterations of
    /// a FORALL): ORA-01422 "DML Returning: Too many rows", and the statement's changes undone
    /// (measured on Oracle Free 23.26.4).
    fn returning_plsql(&mut self, text: &Chars, binds: &[Bind], into: &[Returning], kept: u64) -> Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        let fail = self.codec.failer();
        self.connection()?.execute("SAVEPOINT CB_PLSQL_RETURNING", &[]).map_err(fail)?;
        let (count, rows) = self.returning(text, binds, into)?;
        if count.max(rows.len() as u64) > kept {
            self.connection()?.execute("ROLLBACK TO CB_PLSQL_RETURNING", &[]).map_err(fail)?;
        }
        Ok((count, rows))
    }

    /// As [`Oracle::returning`], with what a block of PL/SQL does when RETURNING BULK COLLECT
    /// INTO gets more rows than its varray holds: ORA-22165, which the caller raises, and the
    /// statement's changes undone (measured on Oracle Free 23.26.4: a DELETE of two rows into
    /// VARRAY(1) leaves both rows).
    fn returning_plsql_bulk(&mut self, text: &Chars, binds: &[Bind], into: &[Returning], held: Option<u64>) -> Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        let Some(held) = held else { return self.returning(text, binds, into) };
        let fail = self.codec.failer();
        self.connection()?.execute("SAVEPOINT CB_PLSQL_RETURNING", &[]).map_err(fail)?;
        let (count, rows) = self.returning(text, binds, into)?;
        if count.max(rows.len() as u64) > held {
            self.connection()?.execute("ROLLBACK TO CB_PLSQL_RETURNING", &[]).map_err(fail)?;
        }
        Ok((count, rows))
    }

    fn open(&mut self, cursor: &str, text: &Chars, binds: &[Bind], ahead: u32, scrollable: bool, locators: &[bool], nationals: &[bool], raws: &[bool]) -> Answered<()> {
        self.opened(cursor, text, binds, ahead, scrollable, locators, nationals, raws, false).map(|_| ())
    }

    fn open_of_block(&mut self, cursor: &str, text: &Chars, binds: &[Bind]) -> Answered<Vec<Option<Zoned>>> {
        self.opened(cursor, text, binds, 0, false, &[], &[], &[], true)
    }

    fn nationals(&mut self, cursor: &str, nationals: &[bool], raws: &[bool]) -> Answered<()> {
        let fail = self.codec.failer();
        let Some(open) = self.cursors.get_mut(cursor) else { return Ok(()) };
        // A cursor which OPEN defined: the RAW columns which it defined as texts and which a FETCH
        // into a descriptor now puts into items of a RAW type come as their hexadecimal characters,
        // which are the bytes again (Table 4-9 on 4-31, note 3), without defining them again after
        // OPEN.
        if let Some(defined) = &open.defined_raws {
            if nationals != open.nationals.as_slice() {
                return Err(Failed::Refused("internal error: the columns into PIC N of a cursor which OPEN defined changed (Oracle::nationals)".into()));
            }
            let info = open.rows.column_info();
            open.hexed = (0..info.len())
                .map(|i| raws.get(i) == Some(&true) && defined.get(i) != Some(&true) && matches!(info[i].oracle_type(), OracleType::Raw(_) | OracleType::LongRaw))
                .collect();
            return Ok(());
        }
        // As the block defined them (`for_rows`), with those into PIC N in the national character set,
        // and the RAW columns into RAW host variables as RAW.
        open.rows.define(column_define(Vec::new(), nationals.to_vec(), raws.to_vec())).map_err(fail)?;
        open.nationals = nationals.to_vec();
        open.defined_raws = Some(raws.to_vec());
        Ok(())
    }

    fn columns(&mut self, cursor: &str, decimal: bool) -> Answered<Option<Columns>> {
        let fail = self.codec.failer();
        let Some(open) = self.cursors.get(cursor) else { return Ok(None) };
        // The types of the query, not those which its columns are defined as.
        let types = open.rows.column_info().iter().map(|c| column_type(c.oracle_type())).collect();
        let c = self.connections.get(&open.at).ok_or_else(|| Failed::Refused("internal error: the connection of an open cursor is not there (Oracle::columns)".into()))?;
        let (server, _) = c.server_version().map_err(fail)?;
        let decimal = if decimal {
            let characters: String = c.query_row_as("SELECT VALUE FROM NLS_SESSION_PARAMETERS WHERE PARAMETER = 'NLS_NUMERIC_CHARACTERS'", &[]).map_err(fail)?;
            characters.chars().next()
        } else {
            None
        };
        Ok(Some(Columns { release: server.major(), decimal, types }))
    }

    fn parse(&mut self, text: &Chars) -> Answered<()> {
        let fail = self.codec.failer();
        let sql = text.0.clone();
        let c = self.connection()?;
        let mut statement = c.statement_bytes(&sql).build().map_err(fail)?;
        statement.parse_only().map_err(fail)
    }

    fn connected(&mut self) -> Answered<()> {
        self.connection().map(|_| ())
    }

    fn describe(&mut self, text: &Chars) -> Answered<Vec<Described>> {
        let fail = self.codec.failer();
        let sql = text.0.clone();
        let c = self.connection()?;
        let mut statement = c.statement_bytes(&sql).build().map_err(fail)?;
        // No select list, so no items (Pro*COBOL Programmer's Guide 10.2, 11-25); OCI only describes a query (ORA-24333).
        if !statement.is_query() {
            return Ok(Vec::new());
        }
        let columns = statement.describe_only().map_err(fail)?;
        let mut out = Vec::new();
        for (i, column) in columns.iter().enumerate() {
            let t = column.oracle_type();
            // The codes of Table 11-1 (Pro*COBOL Programmer's Guide 10.2, 11-11; the same in the
            // guides of 10.2 to 26), and the size which OCI gives: in bytes for strings and raws, and
            // 22 for a NUMBER (OCI Developer's Guide 19c, Table 8-13, OCI_ATTR_DATA_SIZE).
            let (code, size, precision, scale, national) = match *t {
                OracleType::Varchar2(n) => (1, n as i64, None, None, false),
                OracleType::Number(p, s) => (2, 22, Some(p as i64), Some(s as i64), false),
                OracleType::Long => (8, 0, None, None, false),
                OracleType::Rowid => (11, 0, None, None, false),
                OracleType::Date => (12, 0, None, None, false),
                OracleType::Raw(n) => (23, n as i64, None, None, false),
                OracleType::LongRaw => (24, 0, None, None, false),
                OracleType::Char(n) => (96, n as i64, None, None, false),
                // DBMS_SQL.DESCRIBE_COLUMNS: BINARY_FLOAT is 100 and BINARY_DOUBLE 101, with 4 and
                // 8 bytes (measured on Oracle Database Free 23.26.4).
                OracleType::BinaryFloat => (100, 4, None, None, false),
                OracleType::BinaryDouble => (101, 8, None, None, false),
                // NCHAR and NVARCHAR2 are SQLT_AFC (96) and SQLT_CHR (1) in OCI with the national
                // character set, and have their LENGTH in characters (Pro*COBOL Programmer's Guide
                // 10.2, Table 10-4 on 10-12, 10-13, Table 11-1 on 11-11): NATIONAL_CHARACTER is 2.
                OracleType::NChar(n) => (96, n as i64, None, None, true),
                OracleType::NVarchar2(n) => (1, n as i64, None, None, true),
                OracleType::IntervalYM(p) => (182, 0, Some(p as i64), Some(0), false),
                OracleType::IntervalDS(d, f) => (183, 0, Some(d as i64), Some(f as i64), false),
                // TIMESTAMP is 180 and BOOLEAN 252 (measured on Oracle Free 23.26.4); the
                // fractional precision of a TIMESTAMP is in `precision`, and the size in bytes
                // of the column, which only `col_maxlen` gives, is not told by the guides here
                // for LATEST OCI attributes.
                OracleType::Timestamp(n) => (180, 0, Some(i64::from(n)), None, false),
                OracleType::Boolean => (252, 0, None, None, false),
                // A FLOAT is a NUMBER whose scale is -127 (Table 8-13), for which SQLPRC and SQLPR2
                // give different precisions (Pro*COBOL Programmer's Guide 10.2, 11-14, Table 11-4).
                OracleType::Float(_) => {
                    return Err(Failed::Refused(format!("not supported with a database yet: DESCRIBE of the column {} of the type FLOAT, whose precision SQLPRC and SQLPR2 give differently (Pro*COBOL Programmer's Guide 10.2, 11-14)", i + 1)));
                }
                _ => {
                    return Err(Failed::Refused(format!("not supported: DESCRIBE of the column {} of the type {t}, which is not one of the internal datatypes of Table 11-1 (Pro*COBOL Programmer's Guide 10.2, 11-11; the same in the guides of 10.2 to 26)", i + 1)));
                }
            };
            let octets = national.then_some(i64::from(column.size_in_bytes()));
            // The name in the character set of the connection, as it is (`Codec`).
            let name = Chars(column.name_bytes().to_vec());
            out.push(Described { name, code, size, precision, scale, nullable: column.nullable(), national, octets });
        }
        Ok(out)
    }

    fn scroll(&mut self, cursor: &str, to: Scroll, into: &[Option<LobInto>]) -> Answered<Option<(Vec<Cell>, u64)>> {
        let at = self.current.clone();
        let (codec, fail) = (self.codec, self.codec.failer());
        let mut kept = Vec::new();
        let offset = |n: i64| i32::try_from(n).map_err(|_| Failed::Refused(format!("not supported: the row {n}, beyond those which OCI can number")));
        // CURRENT is RELATIVE 0 (OCI Programmer's Guide 19c, OCIStmtFetch2).
        let mode = match to {
            Scroll::Next => FetchMode::Next,
            Scroll::Prior => FetchMode::Prior,
            Scroll::First => FetchMode::First,
            Scroll::Last => FetchMode::Last,
            Scroll::Current => FetchMode::Relative(0),
            Scroll::Absolute(n) => FetchMode::Absolute(offset(n)?),
            Scroll::Relative(n) => FetchMode::Relative(offset(n)?),
        };
        let got = {
            let OpenCursor { rows, nationals, hexed, .. } = self.cursor(cursor)?;
            match rows.scroll(mode) {
                None => Ok(None),
                // Beyond the rows OCI gives OER(1403), "not all rows requested ... could be fetched"
                // (OCIStmtFetch2), which ODPI-C makes its DPI-1027.
                Some(Err(e)) if e.kind() == ErrorKind::DpiError && e.db_error().is_some_and(|d| d.message().starts_with("DPI-1027")) => Ok(None),
                Some(Err(e)) => Err(fail(e)),
                Some(Ok(row)) => {
                    let cells = row_cells(codec, &row, 0, into, nationals, hexed, &mut kept)?;
                    Ok(Some((cells, rows.row_count().map_err(fail)?)))
                }
            }
        }?;
        self.keep_warning(&at);
        self.keep_lobs(&at, kept);
        Ok(got)
    }

    fn fetch(&mut self, cursor: &str, n: usize, into: &[Option<LobInto>]) -> Fetched {
        let at = self.current.clone();
        let (codec, fail) = (self.codec, self.codec.failer());
        let mut out = Vec::new();
        let mut kept = Vec::new();
        let mut ended = Ok(());
        while out.len() < n {
            let OpenCursor { rows, nationals, hexed, .. } = match self.cursor(cursor) {
                Ok(open) => open,
                Err(e) => return (out, Err(e)),
            };
            let got = match rows.next() {
                None => break,
                Some(row) => row.map_err(fail).and_then(|row| row_cells(codec, &row, out.len(), into, nationals, hexed, &mut kept)),
            };
            match got {
                Ok(cells) => out.push(cells),
                Err(e) => {
                    ended = Err(e);
                    break;
                }
            }
            self.keep_warning(&at);
        }
        self.keep_lobs(&at, kept);
        (out, ended)
    }

    fn warnings(&mut self) -> Vec<i32> {
        std::mem::take(&mut self.warnings)
    }

    fn close(&mut self, cursor: &str) -> Answered<()> {
        self.cursors.remove(cursor);
        Ok(())
    }

    fn commit(&mut self) -> Answered<()> {
        self.connection()?.commit().map_err(self.codec.failer())
    }

    fn rollback(&mut self) -> Answered<()> {
        self.connection()?.rollback().map_err(self.codec.failer())
    }

    fn disconnect(&mut self) -> Answered<()> {
        self.forget_cursors();
        match self.connections.remove(&self.current) {
            Some(c) => c.close().map_err(self.codec.failer()),
            None => Ok(()),
        }
    }

    fn last_rowid(&self) -> Option<String> {
        self.rowid.clone()
    }

    fn charset(&self) -> Option<String> {
        self.charsets.get(&self.current).filter(|_| self.connections.contains_key(&self.current)).cloned()
    }

    fn carries_bytes(&self) -> bool {
        self.codec.0.is_some()
    }

    /// Without NLS_LANG it connects in UTF-8 (`Codec`), the AL32UTF8 of OCI.
    fn charsets_differ(&self) -> bool {
        let client = self.client.as_deref().unwrap_or("AL32UTF8");
        self.charset().is_some_and(|database| !database.eq_ignore_ascii_case(client))
    }

    fn text_maybe_cut(&mut self) -> Option<(usize, u32)> {
        self.maybe_cut.take()
    }

    fn national_maybe_cut(&mut self) -> Option<(usize, u32)> {
        self.national_cut.take()
    }

    fn lob(&mut self, op: LobOp) -> Answered<LobDone> {
        let (codec, fail) = (self.codec, self.codec.failer());
        match op {
            LobOp::Forget(handle) => {
                self.lobs.remove(&handle);
                self.pending.retain(|(h, _)| *h != handle);
                Ok(LobDone::Nothing)
            }
            LobOp::Initialize(handle, kind) => {
                self.lobs.remove(&handle);
                if self.connections.contains_key(&self.current) {
                    self.create_empty(handle, kind)?;
                } else {
                    // Before the connection: the empty LOB is made when it is there.
                    self.pending.push((handle, kind));
                }
                Ok(LobDone::Nothing)
            }
            LobOp::Assign { from, to, kind } => {
                // As PL/SQL assigns a locator: a temporary LOB is copied (13-9).
                self.lob_block("BEGIN :1 := :2; END;", &[(to, kind), (from, kind)], &[], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::CreateTemporary(handle, kind) => {
                self.lobs.remove(&handle);
                self.lob_block("BEGIN DBMS_LOB.CREATETEMPORARY(:1, TRUE); END;", &[(handle, kind)], &[], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::FreeTemporary(handle) => {
                let kind = self.kind_of(handle)?;
                self.lob_block("BEGIN DBMS_LOB.FREETEMPORARY(:1); END;", &[(handle, kind)], &[], |_| Ok(()))?;
                // The locator is not initialized then (13-13).
                self.lobs.remove(&handle);
                Ok(LobDone::Nothing)
            }
            LobOp::Length(handle) => Ok(LobDone::Count(self.held(handle)?.size().map_err(fail)?)),
            LobOp::ChunkSize(handle) => Ok(LobDone::Count(self.held(handle)?.chunk_size().map_err(fail)? as u64)),
            LobOp::IsOpen(handle) => self.lob_flag("DBMS_LOB.ISOPEN", handle),
            LobOp::IsTemporary(handle) => self.lob_flag("DBMS_LOB.ISTEMPORARY", handle),
            LobOp::FileExists(handle) => self.lob_flag("DBMS_LOB.FILEEXISTS", handle),
            LobOp::FileName(handle) => match self.held(handle)? {
                LobRef::Bfile(f) => {
                    let (d, n) = f.directory_and_file_name().map_err(fail)?;
                    Ok(LobDone::Names(d, n))
                }
                _ => Err(Failed::Refused("DIRECTORY and FILENAME of a LOB which is not a BFILE".into())),
            },
            LobOp::Read { handle, at, amount } => {
                let kind = self.kind_of(handle)?;
                let text = matches!(kind, LobKind::Clob | LobKind::Nclob);
                // DBMS_LOB.READ gives at most 32767 bytes, a character up to 4.
                let piece: u64 = if text { 8191 } else { 32767 };
                // A CLOB in the character set of the connection, an NCLOB in UTF-8 (`Codec`).
                let (mut chars, mut clob, mut bytes) = (String::new(), Vec::new(), Vec::new());
                let mut done = 0;
                while done < amount {
                    let want = piece.min(amount - done);
                    let buffer = match kind {
                        LobKind::Clob => OracleType::Varchar2(32767),
                        LobKind::Nclob => OracleType::NVarchar2(32767),
                        _ => OracleType::Raw(32767),
                    };
                    let more: [&dyn ToSql; 3] = [&(&want, &OracleType::Number(0, 0)), &(&(at + done), &OracleType::Number(0, 0)), &buffer];
                    let got = self.lob_block("BEGIN DBMS_LOB.READ(:1, :2, :3, :4); END;", &[(handle, kind)], &more, |s| {
                        let n: u64 = s.bind_value(2)?;
                        if kind == LobKind::Clob {
                            clob.extend(s.bind_value::<_, Option<CharBytes>>(4)?.map(CharBytes::into_vec).unwrap_or_default());
                        } else if text {
                            chars.push_str(&s.bind_value::<_, Option<String>>(4)?.unwrap_or_default());
                        } else {
                            bytes.extend(s.bind_value::<_, Option<Vec<u8>>>(4)?.unwrap_or_default());
                        }
                        Ok(n)
                    })?;
                    done += got;
                    if got < want {
                        break;
                    }
                }
                Ok(LobDone::Data(match kind {
                    LobKind::Clob => LobData::Chars(Chars(clob)),
                    _ if text => LobData::National(chars),
                    _ => LobData::Bytes(bytes),
                }))
            }
            LobOp::Write { handle, at, data } => {
                let kind = self.kind_of(handle)?;
                // DBMS_LOB.WRITE takes at most 32767 bytes.
                let pieces: Vec<(u64, Box<dyn ToSql>)> = match data {
                    // A CLOB as the bytes of the character set of the connection, in pieces of
                    // 8191 codes, each a character as the set reads it (`nls::code_at`); an NCLOB
                    // in UTF-8, in pieces of 8191 characters (`Codec`).
                    LobData::Chars(c) => {
                        let mut pieces = Vec::new();
                        let mut rest = &c.0[..];
                        while !rest.is_empty() {
                            let n = super::nls::bytes_of_chars(codec.0, rest, 8191);
                            let (mut count, mut at) = (0u64, 0);
                            while at < n {
                                at += super::nls::code_at(codec.0, &rest[at..]);
                                count += 1;
                            }
                            let piece: Box<dyn ToSql> = Box::new(TypedBytes(CharBytes::new(rest[..n].to_vec()), OracleType::Varchar2(32767)));
                            pieces.push((count, piece));
                            rest = &rest[n..];
                        }
                        pieces
                    }
                    LobData::National(t) => {
                        let chars: Vec<char> = t.chars().collect();
                        chars.chunks(8191).map(|c| (c.len() as u64, Box::new(Typed(c.iter().collect::<String>(), OracleType::NVarchar2(32767))) as Box<dyn ToSql>)).collect()
                    }
                    LobData::Bytes(b) => b.chunks(32767).map(|c| (c.len() as u64, Box::new(c.to_vec()) as Box<dyn ToSql>)).collect(),
                };
                let mut written = 0;
                for (n, piece) in &pieces {
                    let number = |v: &u64| -> Box<dyn ToSql> { Box::new(*v) };
                    match at {
                        Some(at) => {
                            let (count, offset) = (number(n), number(&(at + written)));
                            let more: [&dyn ToSql; 3] = [count.as_ref(), offset.as_ref(), piece.as_ref()];
                            self.lob_block("BEGIN DBMS_LOB.WRITE(:1, :2, :3, :4); END;", &[(handle, kind)], &more, |_| Ok(()))?;
                        }
                        None => {
                            let count = number(n);
                            let more: [&dyn ToSql; 2] = [count.as_ref(), piece.as_ref()];
                            self.lob_block("BEGIN DBMS_LOB.WRITEAPPEND(:1, :2, :3); END;", &[(handle, kind)], &more, |_| Ok(()))?;
                        }
                    }
                    written += n;
                }
                Ok(LobDone::Count(written))
            }
            LobOp::Trim { handle, length } => {
                let kind = self.kind_of(handle)?;
                self.lob_block("BEGIN DBMS_LOB.TRIM(:1, :2); END;", &[(handle, kind)], &[&length], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::Open { handle, write } => {
                let kind = self.kind_of(handle)?;
                let text = if write { "BEGIN DBMS_LOB.OPEN(:1, DBMS_LOB.LOB_READWRITE); END;" } else { "BEGIN DBMS_LOB.OPEN(:1, DBMS_LOB.LOB_READONLY); END;" };
                self.lob_block(text, &[(handle, kind)], &[], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::Close(handle) => {
                let kind = self.kind_of(handle)?;
                self.lob_block("BEGIN DBMS_LOB.CLOSE(:1); END;", &[(handle, kind)], &[], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::Append { from, to } => {
                let kind = self.kind_of(to)?;
                self.lob_block("BEGIN DBMS_LOB.APPEND(:1, :2); END;", &[(to, kind), (from, self.kind_of(from)?)], &[], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::Copy { from, to, amount, from_at, to_at } | LobOp::Load { from, to, amount, from_at, to_at } => {
                let load = matches!(op, LobOp::Load { .. });
                // An amount of 0 is sent as it is, before the length of the source is asked (of a
                // file which does not exist that fails): LOADFROMFILE and COPY give ORA-21560 for it,
                // of a BFILE opened or not or of no file, into a row not locked or a LOB opened READ
                // ONLY (PL/SQL Packages and Types Reference 19, DBMS_LOB, GUID-25F5EE35, GUID-092C14BA;
                // measured on Oracle Database Free 23.26.4, T0471, T0481), the equivalents (13-4).
                // COPY goes as it is: DBMS_LOB.COPY stops at the end of the source without an error, as COPY
                // does (13-10; DBMS_LOB, COPY GUID-092C14BA: "It is not an error to specify an amount that
                // exceeds the length of the data in the source LOB"), gives ORA-22994 from an offset after it
                // (Database Error Messages 19, 84-38), and copies nothing from the offset 1 of an empty source
                // (measured on Oracle Database Free 23.26.4, T0524). LOADFROMFILE gives ORA-22993 for more than is
                // left of the file, where LOAD stops without an error (13-14), so it gets what is left; with
                // nothing left, from an offset after the end of the file, it gets the amount asked, and gives
                // ORA-24823, ORA-22289 (USQ008) or ORA-22994, in that order (measured, T0508, T0524).
                let mut amount = amount;
                if load && amount != 0 {
                    let left = self.held(from)?.size().map_err(fail)?.saturating_sub(from_at - 1);
                    if left > 0 {
                        amount = amount.min(left);
                    }
                }
                let text = if load { "BEGIN DBMS_LOB.LOADFROMFILE(:1, :2, :3, :4, :5); END;" } else { "BEGIN DBMS_LOB.COPY(:1, :2, :3, :4, :5); END;" };
                let lobs = [(to, self.kind_of(to)?), (from, self.kind_of(from)?)];
                self.lob_block(text, &lobs, &[&amount, &to_at, &from_at], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::Erase { handle, amount, at } => {
                let kind = self.kind_of(handle)?;
                let n = self.lob_block("BEGIN DBMS_LOB.ERASE(:1, :2, :3); END;", &[(handle, kind)], &[&(&amount, &OracleType::Number(0, 0)), &at], |s| s.bind_value::<_, u64>(2))?;
                Ok(LobDone::Count(n))
            }
            LobOp::FileSet { handle, directory, filename } => {
                self.lobs.remove(&handle);
                self.lob_block("BEGIN :1 := BFILENAME(:2, :3); END;", &[(handle, LobKind::Bfile)], &[&directory, &filename], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::FileCloseAll => {
                self.connection()?.execute("BEGIN DBMS_LOB.FILECLOSEALL; END;", &[]).map_err(fail)?;
                Ok(LobDone::Nothing)
            }
        }
    }
}

/// A text bound as the type which it has here.
struct Typed(String, OracleType);

impl ToSql for Typed {
    fn oratype(&self, _conn: &Connection) -> oracle::Result<OracleType> {
        Ok(self.1.clone())
    }

    fn to_sql(&self, val: &mut SqlValue) -> oracle::Result<()> {
        self.0.to_sql(val)
    }
}

/// A text in the character set of the connection, bound as the type which it has here.
struct TypedBytes(CharBytes, OracleType);

impl ToSql for TypedBytes {
    fn oratype(&self, _conn: &Connection) -> oracle::Result<OracleType> {
        Ok(self.1.clone())
    }

    fn to_sql(&self, val: &mut SqlValue) -> oracle::Result<()> {
        self.0.to_sql(val)
    }
}

/// The LOB of a locator, which the database gave. A copy is another handle of the same LOB (the
/// crate adds a reference to it).
#[derive(Clone)]
enum LobRef {
    Blob(Blob),
    Clob(Clob),
    Nclob(Nclob),
    Bfile(Bfile),
}

impl LobRef {
    fn kind(&self) -> LobKind {
        match self {
            LobRef::Blob(_) => LobKind::Blob,
            LobRef::Clob(_) => LobKind::Clob,
            LobRef::Nclob(_) => LobKind::Nclob,
            LobRef::Bfile(_) => LobKind::Bfile,
        }
    }

    fn size(&self) -> oracle::Result<u64> {
        match self {
            LobRef::Blob(l) => l.size(),
            LobRef::Clob(l) => l.size(),
            LobRef::Nclob(l) => l.size(),
            LobRef::Bfile(l) => l.size(),
        }
    }

    fn chunk_size(&self) -> oracle::Result<usize> {
        match self {
            LobRef::Blob(l) => l.chunk_size(),
            LobRef::Clob(l) => l.chunk_size(),
            LobRef::Nclob(l) => l.chunk_size(),
            LobRef::Bfile(l) => l.chunk_size(),
        }
    }

    fn of_column(codec: Codec, row: &Row, i: usize, kind: LobKind) -> Answered<Option<LobRef>> {
        let fail = codec.failer();
        let got = match kind {
            LobKind::Blob => row.get::<_, Option<Blob>>(i).map(|l| l.map(LobRef::Blob)),
            LobKind::Clob => row.get::<_, Option<Clob>>(i).map(|l| l.map(LobRef::Clob)),
            LobKind::Nclob => row.get::<_, Option<Nclob>>(i).map(|l| l.map(LobRef::Nclob)),
            LobKind::Bfile => row.get::<_, Option<Bfile>>(i).map(|l| l.map(LobRef::Bfile)),
        };
        got.map_err(fail)
    }

    /// Binds the LOB, or a NULL of its type, to the bind variable `i` (from 1).
    fn bind(statement: &mut Statement, i: usize, kind: LobKind, lob: Option<&LobRef>) -> oracle::Result<()> {
        match lob {
            Some(LobRef::Blob(l)) => statement.bind(i, l),
            Some(LobRef::Clob(l)) => statement.bind(i, l),
            Some(LobRef::Nclob(l)) => statement.bind(i, l),
            Some(LobRef::Bfile(l)) => statement.bind(i, l),
            None => statement.bind(
                i,
                &match kind {
                    LobKind::Blob => OracleType::BLOB,
                    LobKind::Clob => OracleType::CLOB,
                    LobKind::Nclob => OracleType::NCLOB,
                    LobKind::Bfile => OracleType::BFILE,
                },
            ),
        }
    }

    /// What the bind variable `i` has after a block of PL/SQL.
    fn back(statement: &Statement, i: usize, kind: LobKind) -> oracle::Result<Option<LobRef>> {
        Ok(match kind {
            LobKind::Blob => statement.bind_value::<_, Option<Blob>>(i)?.map(LobRef::Blob),
            LobKind::Clob => statement.bind_value::<_, Option<Clob>>(i)?.map(LobRef::Clob),
            LobKind::Nclob => statement.bind_value::<_, Option<Nclob>>(i)?.map(LobRef::Nclob),
            LobKind::Bfile => statement.bind_value::<_, Option<Bfile>>(i)?.map(LobRef::Bfile),
        })
    }
}

impl Oracle {
    /// Keeps the LOB, or its absence, for each handle of a row which the database gave on the
    /// connection `at`: a NULL takes the LOB away from its locator.
    fn keep_lobs(&mut self, at: &str, kept: Vec<(u64, Option<LobRef>)>) {
        for (handle, lob) in kept {
            self.pending.retain(|(h, _)| *h != handle);
            match lob {
                Some(lob) => self.lobs.insert(handle, (at.to_string(), lob)),
                None => self.lobs.remove(&handle),
            };
        }
    }

    /// Makes the empty LOB which ALLOCATE gives (Pro*COBOL Programmer's Guide 10.2, 13-5): an
    /// empty locator, which is of no table. An NCLOB is the CAST of EMPTY_CLOB(): TO_NCLOB of it
    /// makes a temporary LOB, which ISTEMPORARY would report as one (measured).
    fn create_empty(&mut self, handle: u64, kind: LobKind) -> Answered<()> {
        let text = match kind {
            LobKind::Blob => "BEGIN :1 := EMPTY_BLOB(); END;",
            LobKind::Clob => "BEGIN :1 := EMPTY_CLOB(); END;",
            LobKind::Nclob => "BEGIN :1 := CAST(EMPTY_CLOB() AS NCLOB); END;",
            LobKind::Bfile => return Err(Failed::Refused("a BFILE has no empty LOB: ALLOCATE gives it none, as the LOB FILE SET does".into())),
        };
        self.lob_block(text, &[(handle, kind)], &[], |_| Ok(()))?;
        Ok(())
    }

    /// The LOB of a locator, which must have one.
    fn held(&self, handle: u64) -> Answered<&LobRef> {
        match self.lobs.get(&handle) {
            Some((_, lob)) => Ok(lob),
            None => Err(Failed::Refused("a locator of a LOB which has none of the database".into())),
        }
    }

    fn kind_of(&self, handle: u64) -> Answered<LobKind> {
        Ok(self.held(handle)?.kind())
    }

    /// A function of DBMS_LOB which gives 1 for true.
    fn lob_flag(&mut self, function: &str, handle: u64) -> Answered<LobDone> {
        let kind = self.kind_of(handle)?;
        let text = format!("BEGIN IF {function}(:1) = 1 THEN :2 := 1; ELSE :2 := 0; END IF; END;");
        let n = self.lob_block(&text, &[(handle, kind)], &[&OracleType::Number(0, 0)], |s| s.bind_value::<_, i64>(2))?;
        Ok(LobDone::Flag(n == 1))
    }

    /// A block of PL/SQL with the LOBs of `lobs` as its first bind variables, IN OUT, and then
    /// `more`, on the connection where the first was got, or the current one. Each locator
    /// gets what its bind variable has after it; `after` takes the other values. ODPI-C binds by
    /// position in the order in which the names first appear in `text`, so they appear there in
    /// the order of the bind variables.
    fn lob_block<T>(&mut self, text: &str, lobs: &[(u64, LobKind)], more: &[&dyn ToSql], after: impl FnOnce(&Statement) -> oracle::Result<T>) -> Answered<T> {
        let at = lobs.iter().find_map(|(h, _)| self.lobs.get(h).map(|(at, _)| at.clone())).unwrap_or_else(|| self.current.clone());
        let fail = self.codec.failer();
        let Some(c) = self.connections.get(&at) else {
            return Err(Failed::Database { code: 1012, message: "ORA-01012: not logged on".into(), offset: None });
        };
        let mut statement = c.statement(text).build().map_err(fail)?;
        for (i, (handle, kind)) in lobs.iter().enumerate() {
            LobRef::bind(&mut statement, i + 1, *kind, self.lobs.get(handle).map(|(_, l)| l)).map_err(fail)?;
        }
        for (j, value) in more.iter().enumerate() {
            statement.bind(lobs.len() + j + 1, *value).map_err(fail)?;
        }
        statement.execute(&[]).map_err(fail)?;
        let got = after(&statement).map_err(fail)?;
        let back = lobs.iter().enumerate().map(|(i, (_, kind))| LobRef::back(&statement, i + 1, *kind)).collect::<oracle::Result<Vec<_>>>().map_err(fail)?;
        drop(statement);
        for ((handle, _), lob) in lobs.iter().zip(back) {
            match lob {
                Some(lob) => self.lobs.insert(*handle, (at.clone(), lob)),
                None => self.lobs.remove(handle),
            };
        }
        Ok(got)
    }
}

/// The cases of PL/SQL of crates/cobaltite-plsql/tests/cases, run by Oracle Database: what a case
/// expects is what Oracle does, so that the interpreter, which runs the same cases, does that.
/// Cases which the interpreter refuses are not for Oracle.
#[cfg(test)]
mod plsql_cases {
    use std::fs;
    use std::path::Path;

    use cobaltite_plsql::cases::{check, read, setup, Expect};

    use super::super::interpreted::Interpreted;
    use super::*;

    /// A block of a case, with the binds of cobaltite-plsql-base, by a database of a connection
    /// in UTF-8, whose texts are their bytes in UTF-8 (`Chars`).
    fn in_utf8(db: &mut dyn Database, block: &str, binds: &mut [cobaltite_plsql_base::Bind]) -> cobaltite_plsql_base::Answered<u64> {
        let text = |c: Chars| String::from_utf8(c.0).expect("UTF-8");
        let mut sent: Vec<Bind> = binds.iter().map(|b| Bind { value: b.value.as_deref().map(Chars::utf8), kind: b.kind, declared: 0 }).collect();
        let done = db.execute(&Chars::utf8(block), &mut sent);
        for (b, s) in binds.iter_mut().zip(sent) {
            b.value = s.value.map(text);
        }
        done.map_err(|f| match f {
            Failed::Database { code, message, .. } => cobaltite_plsql_base::Failed::Database { code, message: text(message) },
            Failed::Refused(why) => cobaltite_plsql_base::Failed::Refused(why),
        })
    }

    /// Each case by Oracle Database; those with `database = true` by the interpreter as well,
    /// whose SQL goes to a connection of its own, after `setup` of their file made the tables.
    /// `COBALTITE_ORACLE_VERSION` is the major version of the database, 23 if not set, for the
    /// cases of another release; with `COBALTITE_ORACLE_PROBE` set, only the cases which Oracle
    /// runs are run, without the tables and the interpreter, to see what another release gives.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn cases_of_plsql_by_oracle() {
        let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
        let version: u16 = std::env::var("COBALTITE_ORACLE_VERSION").ok().and_then(|v| v.parse().ok()).unwrap_or(23);
        let mut db = Oracle::new(at.clone(), Some(version));
        db.connect("COBALTITE", "COBALTITE", None).unwrap();
        let mut second = Oracle::new(at, Some(version));
        second.connect("COBALTITE", "COBALTITE", None).unwrap();
        let mut interpreter = Interpreted::new(Some(Box::new(second)), version);
        // What variables of INTO have where the pages call them undefined: as Oracle leaves them (UPL002).
        interpreter.undefined_into(super::super::decide_at("UPL002", &[("UPL002".to_string(), "measured".to_string())]));
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cobaltite-plsql/tests/cases");
        let mut files: Vec<_> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect();
        files.sort();
        let mut wrong = Vec::new();
        let mut count = 0;
        let probe = std::env::var("COBALTITE_ORACLE_PROBE").is_ok();
        for file in &files {
            let source = fs::read_to_string(file).unwrap();
            let (before, after) = setup(&source).unwrap();
            if !probe {
                for s in &before {
                    db.execute(&Chars::utf8(s.as_str()), &mut []).unwrap_or_else(|e| panic!("{}: {s}: {e:?}", file.display()));
                }
                db.commit().unwrap();
            }
            let shown = file.file_name().unwrap().to_string_lossy().to_string();
            for case in read(&source).unwrap() {
                if case.database {
                    if probe {
                        continue;
                    }
                    count += 1;
                    let mut binds = case.binds.clone();
                    let result = in_utf8(&mut interpreter, &case.block, &mut binds);
                    if let Err(why) = check(&case, &result, &binds) {
                        wrong.push(format!("the interpreter: {shown} / {} ({}): {why}", case.name, case.manual));
                    }
                    interpreter.rollback().unwrap();
                }
                if !case.oracle || matches!(case.expect, Expect::Refused(_)) {
                    continue;
                }
                count += 1;
                let mut binds = case.binds.clone();
                let result = in_utf8(&mut db, &case.block, &mut binds);
                if let Err(why) = check(&case, &result, &binds) {
                    wrong.push(format!("Oracle: {shown} / {} ({}): {why}", case.name, case.manual));
                }
                db.rollback().unwrap();
            }
            if !probe {
                for s in &after {
                    db.execute(&Chars::utf8(s.as_str()), &mut []).unwrap_or_else(|e| panic!("{}: {s}: {e:?}", file.display()));
                }
            }
        }
        assert!(wrong.is_empty(), "{} of {count} runs are not as the cases say:\n{}", wrong.len(), wrong.join("\n\n"));
    }

    /// The cases of `cobaltite-plsql/tests/cases-ja16sjis` by Oracle Database in JA16SJIS
    /// (`COBALTITE_ORACLE_JA16SJIS`, tools/oracle-db.sh), and by the interpreter beside it, which
    /// takes the database character set from its connection and counts the bytes of CHAR and
    /// VARCHAR2 in it (PL/SQL Language Reference 23, 3-1, 4-23; T0455). Both connect without
    /// NLS_LANG, in UTF-8, through which the texts of the binds go. Oracle does not run the cases
    /// which the interpreter refuses.
    #[test]
    #[ignore = "needs an Oracle database in JA16SJIS: set COBALTITE_ORACLE_JA16SJIS, see tools/oracle-db.sh"]
    fn cases_of_plsql_in_ja16sjis_by_oracle() {
        let Ok(at) = std::env::var("COBALTITE_ORACLE_JA16SJIS") else {
            eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh");
            return;
        };
        let mut db = Oracle::new(at.clone(), Some(23));
        db.connect("COBALTITE", "COBALTITE", None).unwrap();
        let mut second = Oracle::new(at, Some(23));
        second.connect("COBALTITE", "COBALTITE", None).unwrap();
        let mut interpreter = Interpreted::new(Some(Box::new(second)), 23);
        interpreter.undefined_into(super::super::decide_at("UPL002", &[("UPL002".to_string(), "measured".to_string())]));
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cobaltite-plsql/tests/cases-ja16sjis");
        let mut files: Vec<_> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect();
        files.sort();
        let (mut wrong, mut count) = (Vec::new(), 0);
        for file in &files {
            let shown = file.file_name().unwrap().to_string_lossy().to_string();
            for case in read(&fs::read_to_string(file).unwrap()).unwrap() {
                count += 1;
                let mut binds = case.binds.clone();
                let result = in_utf8(&mut interpreter, &case.block, &mut binds);
                if let Err(why) = check(&case, &result, &binds) {
                    wrong.push(format!("the interpreter: {shown} / {} ({}): {why}", case.name, case.manual));
                }
                interpreter.rollback().unwrap();
                if !case.oracle || matches!(case.expect, Expect::Refused(_)) {
                    continue;
                }
                count += 1;
                let mut binds = case.binds.clone();
                let result = in_utf8(&mut db, &case.block, &mut binds);
                if let Err(why) = check(&case, &result, &binds) {
                    wrong.push(format!("Oracle: {shown} / {} ({}): {why}", case.name, case.manual));
                }
                db.rollback().unwrap();
            }
        }
        assert!(count > 0, "no cases in {}", folder.display());
        assert!(wrong.is_empty(), "{} of {count} runs are not as the cases say:\n{}", wrong.len(), wrong.join("\n\n"));
    }

    /// SYSDATE and SYSTIMESTAMP of the interpreter are the time and the offset of the system of the database, and CURRENT_DATE and
    /// CURRENT_TIMESTAMP that instant in the time zone of the session (SQL Language Reference 19, ch. 7): between what Oracle gives before and
    /// after.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn the_time_of_the_interpreter_is_that_of_the_database() {
        for db_env in ["COBALTITE_ORACLE", "COBALTITE_ORACLE_JA16SJIS"] {
            let Ok(at) = std::env::var(db_env) else {
                eprintln!("Skipped: {db_env} is not set, see tools/oracle-db.sh");
                continue;
            };
            let open = || {
                let mut db = Oracle::new(at.clone(), Some(23));
                db.connect("COBALTITE", "COBALTITE", None).unwrap();
                db.execute(&Chars::utf8("ALTER SESSION SET TIME_ZONE = '-03:30'"), &mut []).unwrap();
                db
            };
            let mut oracle = open();
            let mut interpreter = Interpreted::new(Some(Box::new(open())), 23);
            let block = "BEGIN :1 := TO_CHAR(SYSTIMESTAMP, 'YYYY-MM-DD HH24:MI:SS TZH:TZM'); :2 := TO_CHAR(SYSDATE, 'YYYY-MM-DD HH24:MI:SS'); \
                         :3 := TO_CHAR(CURRENT_TIMESTAMP, 'YYYY-MM-DD HH24:MI:SS TZH:TZM'); :4 := TO_CHAR(CURRENT_DATE, 'YYYY-MM-DD HH24:MI:SS'); END;";
            let times = |db: &mut dyn Database| {
                let mut binds = vec![cobaltite_plsql_base::Bind { value: None, kind: cobaltite_plsql_base::BindKind::Text }; 4];
                in_utf8(db, block, &mut binds).unwrap();
                binds.into_iter().map(|b| b.value.unwrap()).collect::<Vec<String>>()
            };
            let (before, here, after) = (times(&mut oracle), times(&mut interpreter), times(&mut oracle));
            for i in 0..4 {
                assert!(before[i] <= here[i] && here[i] <= after[i], "{db_env} {i}: {before:?} {here:?} {after:?}");
            }
            assert_eq!(here[0][20..], before[0][20..], "{db_env}");
            assert_eq!(&here[2][20..], "-03:30", "{db_env}");
        }
    }

    /// UPL001: the length of a parameter OUT or IN OUT of CHAR or NCHAR whose argument is a text of another type, which no manual tells
    /// (docs/evidence/plsql.md, plsql-char-parameters): that of the argument, by Oracle Database Free 23.26.4 in AL32UTF8 and in JA16SJIS, and the same by the
    /// interpreter with `measured`.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn the_length_of_a_char_parameter_out_upl001() {
        let levels = [("UPL001".to_string(), "measured".to_string())];
        let mut wrong: Vec<String> = Vec::new();
        for db_env in ["COBALTITE_ORACLE", "COBALTITE_ORACLE_JA16SJIS"] {
            let Ok(at) = std::env::var(db_env) else {
                eprintln!("Skipped: {db_env} is not set, see tools/oracle-db.sh");
                continue;
            };
            let open = || {
                let mut db = Oracle::new(at.clone(), Some(23));
                db.connect("COBALTITE", "COBALTITE", None).unwrap();
                db
            };
            let mut oracle = open();
            let mut interpreter = Interpreted::new(Some(Box::new(open())), 23);
            // The interpreter counts by the character set of the database, which CONNECT tells it.
            interpreter.connect("COBALTITE", "COBALTITE", None).unwrap();
            interpreter.out_char(super::super::decide_at("UPL001", &levels));
            for (kind, mode, ty, value, as_char) in [
                ("CHAR", "OUT", "VARCHAR2(10)", "'AB'", "0 10 10"),
                ("CHAR", "IN OUT", "VARCHAR2(10)", "'AB'", "10 10 10"),
                ("CHAR", "OUT", "VARCHAR2(32767)", "'AB'", "0 32767 32767"),
                ("CHAR", "OUT", "NVARCHAR2(7)", "'AB'", "0 7 14"),
                ("CHAR", "OUT", "NCHAR(5)", "'AB'", "0 5 10"),
                ("CHAR", "OUT", "VARCHAR2(10)", "'\u{3042}'", ""),
                ("CHAR", "OUT", "VARCHAR2(10 CHAR)", "'\u{3042}'", ""),
                ("NCHAR", "OUT", "VARCHAR2(10)", "'AB'", "0 10 10"),
                ("NCHAR", "OUT", "NVARCHAR2(7)", "'AB'", "0 7 14"),
                ("NCHAR", "OUT", "CHAR(5)", "'AB'", "0 5 5"),
            ] {
                let block = format!(
                    "DECLARE V {ty}; A NUMBER; B NUMBER; PROCEDURE P(X {mode} {kind}) IS BEGIN A := NVL(LENGTH(X), 0); X := {value}; B := LENGTH(X); END; \
                     BEGIN V := 'abc'; P(V); :1 := A || ' ' || B || ' ' || LENGTHB(V); END;"
                );
                let shown = [&mut oracle as &mut dyn Database, &mut interpreter as &mut dyn Database].map(|db| {
                    let mut binds = [Bind { value: None, kind: BindKind::Text, declared: 0 }];
                    match db.execute(&Chars::utf8(&block), &mut binds) {
                        Ok(_) => binds[0].value.as_ref().map(|c| String::from_utf8_lossy(&c.0).into_owned()).unwrap_or_default(),
                        Err(e) => format!("{e:?}"),
                    }
                });
                assert_eq!(shown[0], shown[1], "{db_env}: {block}");
                assert!(as_char.is_empty() || shown[0] == as_char, "{db_env}: {block}: {shown:?}");
            }
            // Through a parameter without a length, and a value longer than the argument, which is ORA-06502 in the subprogram.
            for argument in ["VARCHAR2(10)", "VARCHAR2(10 CHAR)", "CHAR(10)", "NVARCHAR2(7)"] {
                for between in ["VARCHAR2", "CHAR", "NVARCHAR2"] {
                    for (kind, mode) in [("CHAR", "OUT"), ("CHAR", "IN OUT"), ("NCHAR", "OUT"), ("NCHAR", "IN OUT")] {
                        for value in ["'q'", "'abcdefghijk'", "'\u{3042}'"] {
                            let block = format!(
                                "DECLARE V {argument} := 'abc'; A VARCHAR2(200); PROCEDURE P(X {mode} {kind}) IS BEGIN X := {value}; A := LENGTH(X) || ' ' || LENGTHB(X); \
                                 EXCEPTION WHEN VALUE_ERROR THEN A := 'in P'; X := 'z'; END; PROCEDURE O(Y {mode} {between}) IS BEGIN P(Y); A := A || ' ' || LENGTH(Y); \
                                 EXCEPTION WHEN VALUE_ERROR THEN A := A || ' in O'; Y := 'y'; END; BEGIN O(V); :1 := A || ' ' || LENGTH(V) || ' ' || LENGTHB(V) || V; \
                                 EXCEPTION WHEN VALUE_ERROR THEN :1 := A || ' after'; END;"
                            );
                            let shown = [&mut oracle as &mut dyn Database, &mut interpreter as &mut dyn Database].map(|db| {
                                let mut binds = [Bind { value: None, kind: BindKind::Text, declared: 0 }];
                                match db.execute(&Chars::utf8(&block), &mut binds) {
                                    Ok(_) => binds[0].value.as_ref().map(|c| String::from_utf8_lossy(&c.0).into_owned()).unwrap_or_default(),
                                    Err(e) => format!("{e:?}"),
                                }
                            });
                            if shown[0] != shown[1] {
                                wrong.push(format!("{db_env}: {block}\n  Oracle {}\n  here   {}", shown[0], shown[1]));
                            }
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// How large a text bind variable is for PL/SQL, by Oracle Database Free 23.26.4 and by the
    /// interpreter beside it, for each NLS_LANG at a database in AL32UTF8 and one in JA16SJIS: the
    /// bytes of the value which a block gives it, or the ORA code. The database path binds it as a
    /// VARCHAR2 of `TEXT_BIND` characters, a size which the OCI guide leaves open (OCI
    /// Programmer's Guide 19c, GUID-2A4C92CD); the interpreter gives PL/SQL the bytes measured here
    /// (`interpreted.rs`, `text_bind`), and cuts a value as Oracle does without an error, which no
    /// manual tells, and tells the cut (`Database::text_cut`, where USQ056 decides).
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn the_size_of_a_text_bind_in_each_character_set_t0455() {
        let clients = [
            None,
            Some(Charset::UsAscii),
            Some(Charset::Utf8),
            Some(Charset::ShiftJis { tilde: false }),
            Some(Charset::ShiftJis { tilde: true }),
            Some(Charset::Euc { tilde: false }),
            Some(Charset::Euc { tilde: true }),
        ];
        let mut blocks: Vec<String> = [8191, 8192, 16382, 16383, 24573, 24574, 32764, 32765, 32767].iter().map(|n| format!("BEGIN :1 := RPAD('a', {n}); END;")).collect();
        blocks.extend([8191, 8192, 10922, 10923, 16382, 16383].iter().map(|n| format!("DECLARE V VARCHAR2(32767); BEGIN FOR I IN 1..{n} LOOP V := V || '\u{30A2}'; END LOOP; :1 := V; END;")));
        let (mut rows, mut wrong, mut cuts) = (Vec::new(), Vec::new(), 0);
        for db_env in ["COBALTITE_ORACLE", "COBALTITE_ORACLE_JA16SJIS"] {
            let Ok(at) = std::env::var(db_env) else {
                eprintln!("Skipped: {db_env} is not set, see tools/oracle-db.sh");
                continue;
            };
            for client in clients {
                let open = |client: Option<Charset>| {
                    let mut db = Oracle::new(at.clone(), Some(23)).with_client(client.map(|c| (c.name().to_string(), c)));
                    db.connect("COBALTITE", "COBALTITE", None).unwrap();
                    db
                };
                let mut oracle = open(client);
                let mut interpreter = Interpreted::new(Some(Box::new(open(None))), 23).with_client(client);
                for block in &blocks {
                    let Ok(text) = client.map_or_else(|| Ok(Chars::utf8(block)), |c| c.encode(block).map(Chars)) else { continue };
                    let mut shown = Vec::new();
                    for db in [&mut oracle as &mut dyn Database, &mut interpreter as &mut dyn Database] {
                        let mut binds = [Bind { value: None, kind: BindKind::Text, declared: 0 }];
                        shown.push(match db.execute(&text, &mut binds) {
                            Ok(_) => format!("ok {}", binds[0].value.as_ref().map_or(0, |c| c.0.len())),
                            Err(Failed::Database { code, .. }) => format!("ORA-{code:05}"),
                            Err(Failed::Refused(m)) => format!("refused {m}"),
                        });
                        db.rollback().unwrap();
                    }
                    let (o, i) = (&shown[0], &shown[1]);
                    let cut = interpreter.text_cut().is_some();
                    cuts += usize::from(cut);
                    // The database path (T0506, USQ056): each value which Oracle cut, as the interpreter does, may be a cut one
                    // (`cut_given`), and one which may be a cut one came back with more than the bytes of the bind less one character.
                    let maybe = oracle.text_maybe_cut();
                    if cut && maybe.is_none() || maybe.is_some_and(|(n, bind)| n as u32 + bind / TEXT_BIND <= bind || o != &format!("ok {n}")) {
                        wrong.push(format!("{db_env} NLS_LANG {} | {} | Oracle {o}, cut by the interpreter {cut}, may be cut {maybe:?}", client.map_or("AL32UTF8", |c| c.name()), &block[..block.len().min(60)]));
                    }
                    let as_oracle = o == i;
                    let row = format!("{db_env} NLS_LANG {} | {} | Oracle {o} | interpreter {}", client.map_or("AL32UTF8", |c| c.name()), &block[..block.len().min(60)], &i[..i.len().min(160)]);
                    if !as_oracle {
                        wrong.push(row.clone());
                    }
                    rows.push(row);
                }
            }
        }
        eprintln!("{}", rows.join("\n"));
        assert!(wrong.is_empty(), "the interpreter is not as Oracle:\n{}", wrong.join("\n"));
        assert!(rows.is_empty() || cuts > 0, "no value was cut");
    }

    /// The two databases of the tests of T0570, each in a thread of its own, with its name in `db_env`.
    fn at_both_databases(test: impl Fn(&str, &str) -> Vec<String> + Sync) {
        let wrong: Vec<String> = std::thread::scope(|scope| {
            let threads: Vec<_> = ["COBALTITE_ORACLE", "COBALTITE_ORACLE_JA16SJIS"]
                .into_iter()
                .filter_map(|db_env| match std::env::var(db_env) {
                    Ok(at) => Some((db_env, at)),
                    Err(_) => {
                        eprintln!("Skipped: {db_env} is not set, see tools/oracle-db.sh");
                        None
                    }
                })
                .map(|(db_env, at)| (db_env, scope.spawn({
                    let test = &test;
                    move || test(db_env, &at)
                })))
                .collect();
            threads.into_iter().flat_map(|(db_env, t)| t.join().unwrap().into_iter().map(move |w| format!("{db_env} {w}"))).collect()
        });
        assert!(wrong.is_empty(), "{} not as expected:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// Oracle and the interpreter beside it, with NLS_LANG in `client`, which run `block` with the bind variable `:1` and the
    /// number `:2`: "ok", the bytes which `:1` gets and `:2`, or the error.
    struct Both(Oracle, Interpreted, Option<Charset>);

    impl Both {
        fn new(at: &str, client: Option<Charset>) -> Both {
            let open = |client: Option<Charset>| {
                let mut db = Oracle::new(at.to_string(), Some(23)).with_client(client.map(|c| (c.name().to_string(), c)));
                db.connect("COBALTITE", "COBALTITE", None).unwrap();
                db
            };
            // The database of the interpreter is connected to in UTF-8, as `database::open` does.
            Both(open(client), Interpreted::new(Some(Box::new(open(None))), 23).with_client(client), client)
        }

        fn run(&mut self, block: &str, one: &Bound) -> [String; 2] {
            let text = self.2.map_or_else(|| Chars::utf8(block), |c| Chars(c.encode(block).unwrap()));
            [&mut self.0 as &mut dyn Database, &mut self.1 as &mut dyn Database].map(|db| {
                let mut binds = [one.clone(), Bound::One(Bind { value: None, kind: BindKind::Number, declared: 0 })];
                let done = if let [Bound::One(a), Bound::One(b)] = &binds {
                    let mut ones = [a.clone(), b.clone()];
                    let done = db.execute(&text, &mut ones);
                    binds = ones.map(Bound::One);
                    done
                } else {
                    db.execute_block(&text, &mut binds)
                };
                db.rollback().unwrap();
                let bytes = match &binds[0] {
                    Bound::One(b) => b.value.as_ref().map_or(0, |v| v.0.len()),
                    Bound::Table { elements, .. } => elements[0].as_ref().map_or(0, |v| v.0.len()),
                    _ => unreachable!(),
                };
                let Bound::One(two) = &binds[1] else { unreachable!() };
                match done {
                    Ok(_) => format!("ok {bytes} {}", two.value.as_ref().map_or("NULL", |c| c.ascii().unwrap())),
                    Err(Failed::Database { code, .. }) => format!("ORA-{code:05}"),
                    Err(Failed::Refused(m)) => format!("refused {m}"),
                }
            })
        }
    }

    /// Oracle, and the interpreter beside it with a connection of its own, which execute the same statements of a session. A `$` in a
    /// name is `O` for the one and `I` for the other, so that each has its own table and units.
    struct Sessions(Oracle, Interpreted);

    impl Sessions {
        fn new(at: &str) -> Sessions {
            let open = || {
                let mut db = Oracle::new(at.to_string(), Some(23));
                db.connect("COBALTITE", "COBALTITE", None).unwrap();
                db
            };
            let mut interpreter = Interpreted::new(Some(Box::new(open())), 23);
            // What a CALL gives which NO_DATA_FOUND ends: as Oracle has it (UPL003).
            interpreter.call_not_found(super::super::decide_at("UPL003", &[("UPL003".to_string(), "measured".to_string())]));
            Sessions(open(), interpreter)
        }

        /// What each step gives, `ok` with the text of the bind variable `:1` if it has one, or its error without the Help line; of a query
        /// its rows. The interpreter has no name of a unit in the lines of ORA-06512, which is taken away. The steps `COMMIT` and `ROLLBACK` are those of the program.
        fn run(&mut self, steps: &[&str]) -> [Vec<String>; 2] {
            fn one(db: &mut dyn Database, own: &str, step: &str) -> String {
                let text = step.replace("P7$", &format!("P7{own}"));
                let shown = |f: Failed| match f {
                    Failed::Database { message, .. } => String::from_utf8(message.0).unwrap().lines().filter(|l| !l.starts_with("Help: ")).collect::<Vec<_>>().join(" | "),
                    Failed::Refused(why) => format!("refused {why}"),
                };
                let given = match step {
                    "COMMIT" => db.commit().map(|()| "ok".into()),
                    "ROLLBACK" => db.rollback().map(|()| "ok".into()),
                    _ if step.starts_with("SELECT") => db.open("Q", &Chars::utf8(&text), &[], 0, false, &[], &[], &[]).and_then(|()| {
                        let rows = super::super::database::all_rows(db.fetch("Q", 100, &[]))?;
                        db.close("Q")?;
                        Ok(format!("{rows:?}"))
                    }),
                    _ => {
                        let mut binds = vec![Bind { value: None, kind: BindKind::Text, declared: 0 }];
                        binds.truncate(usize::from(step.contains(":1")));
                        db.execute(&Chars::utf8(&text), &mut binds).map(|_| {
                            let errors = if db.compiled_with_errors() { " with errors" } else { "" };
                            let value = binds.first().map_or(String::new(), |b| format!(" {}", b.value.as_ref().map_or("NULL".into(), |c| String::from_utf8_lossy(&c.0).into_owned())));
                            format!("ok{errors}{value}")
                        })
                    }
                };
                given.unwrap_or_else(shown).replace(&format!("P7{own}"), "P7$").replace("at \"COBALTITE.CBL_P7$A\", line", "at line")
            }
            [steps.iter().map(|s| one(&mut self.0, "O", s)).collect(), steps.iter().map(|s| one(&mut self.1, "I", s)).collect()]
        }
    }

    /// The steps of each case give the same with `plsql = "interpreter"` and `connect` as in the database, but for those of `refused`: there
    /// the interpreter refuses the step with the text given.
    fn as_the_database(cases: &[(&str, &[&str])], refused: &[(&str, usize, &str)]) {
        // The tests use the same names of tables and units.
        static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        at_both_databases(|_, at| {
            let mut wrong = Vec::new();
            for (name, steps) in cases {
                let mut both = Sessions::new(at);
                let units = ["DROP TABLE IF EXISTS CBL_P7$", "CREATE TABLE CBL_P7$ (N NUMBER, D DATE)"];
                assert_eq!(both.run(&units), [["ok", "ok"], ["ok", "ok"]], "{name}");
                let [oracle, interpreter] = both.run(steps);
                for (i, step) in steps.iter().enumerate() {
                    let right = match refused.iter().find(|r| r.0 == *name && r.1 == i) {
                        Some(r) => interpreter[i].starts_with("refused ") && interpreter[i].contains(r.2) && !oracle[i].starts_with("refused"),
                        None => oracle[i] == interpreter[i],
                    };
                    if !right {
                        wrong.push(format!("{name} | {step}\n    Oracle      {}\n    interpreter {}", oracle[i], interpreter[i]));
                    }
                }
                let _ = both.run(&["ROLLBACK", "DROP PROCEDURE CBL_P7$A", "DROP FUNCTION CBL_P7$F", "DROP PACKAGE CBL_P7$K", "DROP TABLE CBL_P7$"]);
            }
            wrong
        });
    }

    const COUNT: &str = "SELECT LISTAGG(N, ' ') WITHIN GROUP (ORDER BY N) FROM CBL_P7$";

    /// A block which fails leaves nothing of what it changed since its last COMMIT or ROLLBACK, as a statement of the database, also one of
    /// EXECUTE IMMEDIATE and one of a CALL; the savepoints of the program and of the block are those which the database has then. A
    /// refused block leaves nothing either.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn a_block_which_fails_leaves_nothing_as_in_the_database() {
        const FIRST: &str = "INSERT INTO CBL_P7$ (N) VALUES (1)";
        let cases: &[(&str, &[&str])] = &[
            ("unhandled", &[FIRST, "BEGIN INSERT INTO CBL_P7$ (N) VALUES (2); RAISE_APPLICATION_ERROR(-20001, 'S'); END;", COUNT, "COMMIT", COUNT]),
            ("handled", &[FIRST, "BEGIN INSERT INTO CBL_P7$ (N) VALUES (2); RAISE_APPLICATION_ERROR(-20001, 'S'); EXCEPTION WHEN OTHERS THEN NULL; END;", COUNT]),
            ("commit", &[FIRST, "BEGIN INSERT INTO CBL_P7$ (N) VALUES (2); COMMIT; INSERT INTO CBL_P7$ (N) VALUES (3); RAISE NO_DATA_FOUND; END;", COUNT, "ROLLBACK", COUNT]),
            ("commit work", &[FIRST, "BEGIN COMMIT WORK; INSERT INTO CBL_P7$ (N) VALUES (3); RAISE NO_DATA_FOUND; END;", COUNT, "ROLLBACK", COUNT]),
            ("rollback", &[FIRST, "BEGIN INSERT INTO CBL_P7$ (N) VALUES (2); ROLLBACK; INSERT INTO CBL_P7$ (N) VALUES (3); RAISE NO_DATA_FOUND; END;", COUNT]),
            ("savepoint of the block", &[FIRST, "BEGIN SAVEPOINT A; INSERT INTO CBL_P7$ (N) VALUES (2); ROLLBACK TO A; INSERT INTO CBL_P7$ (N) VALUES (3); RAISE NO_DATA_FOUND; END;", COUNT, "ROLLBACK TO A", COUNT]),
            ("savepoint of the program", &[FIRST, "SAVEPOINT S", "INSERT INTO CBL_P7$ (N) VALUES (2)", "BEGIN INSERT INTO CBL_P7$ (N) VALUES (3); RAISE NO_DATA_FOUND; END;", COUNT, "ROLLBACK TO S", COUNT]),
            ("back to the program's", &[FIRST, "SAVEPOINT S", "INSERT INTO CBL_P7$ (N) VALUES (2)", "BEGIN INSERT INTO CBL_P7$ (N) VALUES (3); ROLLBACK TO SAVEPOINT S; INSERT INTO CBL_P7$ (N) VALUES (4); RAISE NO_DATA_FOUND; END;", COUNT]),
            ("a name of the program again", &[FIRST, "SAVEPOINT A", "INSERT INTO CBL_P7$ (N) VALUES (2)", "BEGIN INSERT INTO CBL_P7$ (N) VALUES (3); SAVEPOINT A; INSERT INTO CBL_P7$ (N) VALUES (4); RAISE NO_DATA_FOUND; END;", COUNT, "ROLLBACK TO A", COUNT]),
            ("set transaction after a block", &["BEGIN NULL; END;", "SET TRANSACTION READ ONLY", "BEGIN INSERT INTO CBL_P7$ (N) VALUES (3); END;", "ROLLBACK"]),
            ("set transaction in a block", &["BEGIN SET TRANSACTION READ ONLY; RAISE NO_DATA_FOUND; END;", FIRST, COUNT]),
            (
                "nested",
                &[
                    FIRST,
                    "BEGIN INSERT INTO CBL_P7$ (N) VALUES (2); BEGIN EXECUTE IMMEDIATE 'BEGIN INSERT INTO CBL_P7$ (N) VALUES (3); RAISE NO_DATA_FOUND; END;'; EXCEPTION WHEN OTHERS THEN NULL; END; INSERT INTO CBL_P7$ (N) VALUES (4); END;",
                    COUNT,
                    "ROLLBACK",
                    COUNT,
                ],
            ),
            (
                "nested with a commit",
                &[
                    FIRST,
                    "BEGIN INSERT INTO CBL_P7$ (N) VALUES (2); BEGIN EXECUTE IMMEDIATE 'BEGIN INSERT INTO CBL_P7$ (N) VALUES (3); COMMIT; INSERT INTO CBL_P7$ (N) VALUES (5); RAISE NO_DATA_FOUND; END;'; EXCEPTION WHEN OTHERS THEN NULL; END; INSERT INTO CBL_P7$ (N) VALUES (4); RAISE NO_DATA_FOUND; END;",
                    COUNT,
                    "ROLLBACK",
                    COUNT,
                ],
            ),
            ("a subprogram of the block", &[FIRST, "DECLARE PROCEDURE P IS BEGIN INSERT INTO CBL_P7$ (N) VALUES (3); RAISE NO_DATA_FOUND; END; BEGIN P; EXCEPTION WHEN OTHERS THEN NULL; END;", COUNT]),
            (
                "forall",
                &[
                    FIRST,
                    "DECLARE TYPE T IS TABLE OF NUMBER INDEX BY PLS_INTEGER; X T; BEGIN X(1) := 5; X(3) := 7; FORALL I IN 1..3 INSERT INTO CBL_P7$ (N) VALUES (X(I)); END;",
                    COUNT,
                    "DECLARE TYPE T IS TABLE OF NUMBER INDEX BY PLS_INTEGER; X T; BEGIN X(1) := 5; X(3) := 7; FORALL I IN 1..3 INSERT INTO CBL_P7$ (N) VALUES (X(I)); EXCEPTION WHEN OTHERS THEN NULL; END;",
                    COUNT,
                ],
            ),
            ("call", &[FIRST, "CREATE PROCEDURE CBL_P7$A IS BEGIN INSERT INTO CBL_P7$ (N) VALUES (2); RAISE NO_DATA_FOUND; END;", "INSERT INTO CBL_P7$ (N) VALUES (3)", "CALL CBL_P7$A()", COUNT, "ROLLBACK", COUNT]),
            (
                "call with values",
                &[
                    FIRST,
                    "CREATE PROCEDURE CBL_P7$A(X OUT VARCHAR2) IS N NUMBER; BEGIN INSERT INTO CBL_P7$ (N) VALUES (2); X := 'set'; SELECT N INTO N FROM CBL_P7$ WHERE N = 99; END;",
                    "CALL CBL_P7$A(:1)",
                    COUNT,
                    "BEGIN CBL_P7$A(:1); END;",
                    "CREATE FUNCTION CBL_P7$F RETURN VARCHAR2 IS E EXCEPTION; PRAGMA EXCEPTION_INIT(E, 100); BEGIN INSERT INTO CBL_P7$ (N) VALUES (3); RAISE E; END;",
                    "CALL CBL_P7$F() INTO :1",
                    COUNT,
                    "CREATE OR REPLACE PROCEDURE CBL_P7$A(X OUT VARCHAR2) IS BEGIN INSERT INTO CBL_P7$ (N) VALUES (4); X := 'set'; RAISE_APPLICATION_ERROR(-20001, 'S'); END;",
                    "CALL CBL_P7$A(:1)",
                    COUNT,
                ],
            ),
            ("a NULL variable in USING IN OUT", &["DECLARE V VARCHAR2(99) := :1; BEGIN EXECUTE IMMEDIATE 'BEGIN :A := NVL(:A, ''none'') || ''!''; END;' USING IN OUT V; :1 := V; END;"]),
            ("definition in a block", &[FIRST, "BEGIN INSERT INTO CBL_P7$ (N) VALUES (2); EXECUTE IMMEDIATE 'COMMENT ON TABLE CBL_P7$ IS ''X'''; INSERT INTO CBL_P7$ (N) VALUES (3); RAISE NO_DATA_FOUND; END;", COUNT, "ROLLBACK", COUNT]),
            (
                "definition which fails in a block",
                &[
                    FIRST,
                    "BEGIN INSERT INTO CBL_P7$ (N) VALUES (2); BEGIN EXECUTE IMMEDIATE 'DROP TABLE CBL_P7$NONE'; EXCEPTION WHEN OTHERS THEN NULL; END; INSERT INTO CBL_P7$ (N) VALUES (3); RAISE NO_DATA_FOUND; END;",
                    COUNT,
                    "ROLLBACK",
                    COUNT,
                ],
            ),
            (
                "commit which fails",
                &[
                    "ALTER TABLE CBL_P7$ ADD CONSTRAINT CBL_P7$U UNIQUE (N) DEFERRABLE INITIALLY DEFERRED",
                    FIRST,
                    "BEGIN INSERT INTO CBL_P7$ (N) VALUES (1); COMMIT; END;",
                    COUNT,
                    "ROLLBACK",
                    COUNT,
                    FIRST,
                    "BEGIN INSERT INTO CBL_P7$ (N) VALUES (1); BEGIN COMMIT; EXCEPTION WHEN OTHERS THEN NULL; END; INSERT INTO CBL_P7$ (N) VALUES (5); RAISE_APPLICATION_ERROR(-20001, 'S'); END;",
                    COUNT,
                    FIRST,
                    "BEGIN INSERT INTO CBL_P7$ (N) VALUES (1); BEGIN COMMIT; EXCEPTION WHEN OTHERS THEN NULL; END; INSERT INTO CBL_P7$ (N) VALUES (5); END;",
                    COUNT,
                ],
            ),
            // The interpreter does not see the COMMIT in a procedure of the database.
            (
                "commit in the database",
                &[
                    FIRST,
                    "BEGIN EXECUTE IMMEDIATE 'CREATE OR REPLACE PROCEDURE CBL_P7$C IS BEGIN COMMIT; END;'; INSERT INTO CBL_P7$ (N) VALUES (2); EXECUTE IMMEDIATE 'CALL CBL_P7$C()'; INSERT INTO CBL_P7$ (N) VALUES (3); RAISE_APPLICATION_ERROR(-20001, 'S'); END;",
                    "BEGIN EXECUTE IMMEDIATE 'DROP PROCEDURE CBL_P7$C'; END;",
                ],
            ),
            ("refused", &[FIRST, "DECLARE V VARCHAR2(99); BEGIN INSERT INTO CBL_P7$ (N) VALUES (2); V := SQLERRM(-99999); RAISE NO_DATA_FOUND; END;", COUNT]),
        ];
        as_the_database(cases, &[("refused", 1, "not supported yet in PL/SQL"), ("commit in the database", 1, "what it changed in the database could not be undone: ORA-01086")]);
    }

    /// UPL005: what the program gets of a host variable, or an element of a host table, which a block has in USING IN OUT of EXECUTE IMMEDIATE
    /// (PL/SQL Language Reference 23, ch. 14, "EXECUTE IMMEDIATE Statement"): with `measured` the interpreter gives what the database gives. That is
    /// the old value until a statement gives the variable one elsewhere; a branch which is not taken, a statement which ends with an error and a
    /// SELECT INTO of no row or too many give none. The same holds for a bind variable of a block of EXECUTE IMMEDIATE, whose argument is a variable of
    /// the block around it. By default both are refused, and nothing else.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn a_host_variable_in_using_in_out_upl005() {
        const GIVEN: &str = "EXECUTE IMMEDIATE 'BEGIN :A := NVL(:A, ''none'') || ''!''; END;' USING IN OUT";
        const NESTED: &str = "EXECUTE IMMEDIATE 'BEGIN EXECUTE IMMEDIATE ''BEGIN :B := NVL(:B, ''''none'''') || ''''!''''; END;'' USING IN OUT :A; END;' USING";
        const NESTED_OUT: &str = "EXECUTE IMMEDIATE 'BEGIN EXECUTE IMMEDIATE ''BEGIN :B := ''''o''''; END;'' USING OUT :A; END;' USING";
        const OF_X: &str = "DECLARE PROCEDURE P(X IN OUT VARCHAR2) IS BEGIN X := X || '?'; END; PROCEDURE Q(X IN OUT VARCHAR2) IS BEGIN X := 'q'; RAISE NO_DATA_FOUND; END; PROCEDURE R(X VARCHAR2) IS BEGIN NULL; END;";
        let own = [
            format!("BEGIN {GIVEN} :1; END;"),
            format!("BEGIN {GIVEN} :1; {GIVEN} :1; END;"),
            format!("BEGIN {GIVEN} :1; :1 := 'after'; END;"),
            format!("BEGIN {GIVEN} :1; :1 := :1 || '?'; END;"),
            format!("BEGIN {GIVEN} :1; :1 := NULL; END;"),
            format!("BEGIN :1 := 'before'; {GIVEN} :1; END;"),
            format!("BEGIN :1 := :1; {GIVEN} :1; END;"),
            // A branch, a loop or a handler which is not taken, and one which is.
            format!("BEGIN IF 1 = 0 THEN :1 := 'never'; END IF; {GIVEN} :1; END;"),
            format!("DECLARE N NUMBER := 1; BEGIN IF N = 0 THEN :1 := 'never'; END IF; {GIVEN} :1; END;"),
            format!("DECLARE N NUMBER := 1; BEGIN {GIVEN} :1; IF N = 0 THEN :1 := 'never'; END IF; END;"),
            format!("DECLARE N NUMBER := 1; BEGIN IF N = 1 THEN :1 := 'taken'; END IF; {GIVEN} :1; END;"),
            format!("DECLARE N NUMBER := 1; BEGIN WHILE N = 0 LOOP :1 := 'never'; END LOOP; {GIVEN} :1; END;"),
            format!("BEGIN FOR I IN 1..2 LOOP IF I = 2 THEN :1 := :1 || I; END IF; {GIVEN} :1; END LOOP; END;"),
            format!("BEGIN {GIVEN} :1; EXCEPTION WHEN OTHERS THEN :1 := 'never'; END;"),
            // A statement which ends with an error.
            format!("DECLARE N NUMBER := 0; BEGIN BEGIN :1 := 'x' || 1 / N; EXCEPTION WHEN OTHERS THEN NULL; END; {GIVEN} :1; END;"),
            format!("BEGIN BEGIN EXECUTE IMMEDIATE 'BEGIN :A := ''z''; RAISE NO_DATA_FOUND; END;' USING IN OUT :1; EXCEPTION WHEN OTHERS THEN NULL; END; END;"),
            // SELECT INTO and FETCH.
            format!("BEGIN SELECT 'n' INTO :1 FROM DUAL; {GIVEN} :1; END;"),
            format!("BEGIN BEGIN SELECT 'n' INTO :1 FROM DUAL WHERE 1 = 0; EXCEPTION WHEN NO_DATA_FOUND THEN NULL; END; {GIVEN} :1; END;"),
            format!("BEGIN BEGIN SELECT 'n' INTO :1 FROM DUAL CONNECT BY LEVEL < 4; EXCEPTION WHEN TOO_MANY_ROWS THEN NULL; END; {GIVEN} :1; END;"),
            format!("BEGIN {GIVEN} :1; BEGIN SELECT 'n' INTO :1 FROM DUAL CONNECT BY LEVEL < 4; EXCEPTION WHEN TOO_MANY_ROWS THEN NULL; END; END;"),
            format!("DECLARE CURSOR C IS SELECT 'n' FROM DUAL WHERE 1 = 0; BEGIN {GIVEN} :1; OPEN C; FETCH C INTO :1; CLOSE C; END;"),
            format!("BEGIN EXECUTE IMMEDIATE 'SELECT ''d'' FROM DUAL' INTO :1; {GIVEN} :1; END;"),
            // An argument of a procedure, IN OUT, which it raises out of, and IN; and USING OUT.
            format!("{OF_X} BEGIN {GIVEN} :1; P(:1); END;"),
            format!("{OF_X} BEGIN IF 1 = 0 THEN P(:1); END IF; {GIVEN} :1; END;"),
            format!("{OF_X} BEGIN {GIVEN} :1; BEGIN Q(:1); EXCEPTION WHEN OTHERS THEN NULL; END; END;"),
            format!("{OF_X} BEGIN {GIVEN} :1; R(:1); END;"),
            format!("BEGIN {GIVEN} :1; EXECUTE IMMEDIATE 'BEGIN :A := ''o''; END;' USING OUT :1; END;"),
        ];
        // The block, and whether it, or the text of its EXECUTE IMMEDIATE, has a bind variable in USING IN OUT.
        let mut one: Vec<(String, bool)> = Vec::new();
        for block in own {
            let text = block.replace(":1", ":Q").replace('\'', "''");
            one.push((format!("DECLARE V VARCHAR2(99) := :1; BEGIN EXECUTE IMMEDIATE '{text}' USING IN OUT V; :1 := V; END;"), true));
            one.push((block, true));
        }
        one.push((format!("DECLARE V VARCHAR2(99) := :1; BEGIN {GIVEN} V; :1 := V; END;"), false));
        // Of the modes of USING around it: ORA-06536 and ORA-06537 are found before the text is looked at.
        for (nested, mode, refused) in [(NESTED, "OUT", false), (NESTED, "IN", false), (NESTED_OUT, "IN OUT", false), (NESTED_OUT, "OUT", false), (NESTED_OUT, "IN", false)] {
            one.push((format!("DECLARE V VARCHAR2(99) := :1; BEGIN {nested} {mode} V; :1 := V; END;"), refused));
        }
        one.push((format!("BEGIN {NESTED_OUT} OUT :1; END;"), false));
        let table = [format!("BEGIN {GIVEN} :1(2); END;"), format!("BEGIN {GIVEN} :1(2); :1(3) := 'after'; END;"), format!("BEGIN {GIVEN} :1(2); :1(2) := :1(2) || '?'; END;")];
        at_both_databases(|_, at| {
            let open = || {
                let mut db = Oracle::new(at.to_string(), Some(23));
                db.connect("COBALTITE", "COBALTITE", None).unwrap();
                db
            };
            let given = |db: &mut dyn Database, block: &str, one: &Bound| {
                let mut binds = [one.clone()];
                match db.execute_block(&Chars::utf8(block), &mut binds) {
                    Ok(_) => format!("{:?}", binds[0]),
                    Err(Failed::Database { message, .. }) => String::from_utf8_lossy(&message.0).lines().next().unwrap_or_default().to_string(),
                    Err(Failed::Refused(why)) => format!("refused {why}"),
                }
            };
            let mut wrong = Vec::new();
            for level in ["measured", "refuse"] {
                let mut oracle = open();
                let mut interpreter = Interpreted::new(Some(Box::new(open())), 23);
                interpreter.using_in_out(super::super::decide_at("UPL005", &[("UPL005".to_string(), level.to_string())]));
                // What a variable of INTO has after TOO_MANY_ROWS, as Oracle leaves it.
                interpreter.undefined_into(super::super::decide_at("UPL002", &[("UPL002".to_string(), "measured".to_string())]));
                let ones = one.iter().flat_map(|(block, own)| [Some("abc"), None].map(|v| (block, *own, Bound::One(Bind { value: v.map(Chars::utf8), kind: BindKind::Text, declared: 0 }))));
                let elements = ["a", "b", "c"].map(|e| Some(Chars::utf8(e))).to_vec();
                let tables = table.iter().map(|block| (block, false, Bound::Table { kind: TableKind::Varchar2, elements: elements.clone(), declared: 0 }));
                for (block, own, bind) in ones.chain(tables) {
                    let [a, b] = [given(&mut oracle, block, &bind), given(&mut interpreter, block, &bind)];
                    let right = if own && level == "refuse" { b.starts_with("refused ") && b.contains(cobaltite_plsql::USING_IN_OUT) } else { a == b };
                    if !right {
                        wrong.push(format!("{level} | {block} | {bind:?}\n    Oracle      {a}\n    interpreter {b}"));
                    }
                }
            }
            wrong
        });
    }

    /// CREATE and DROP of a procedure, function or package commit what was before them, also where they fail or the unit does not compile
    /// (SQL Language Reference 19, COMMIT: "even if the statement results in an error"), but not without a name. A unit which does not
    /// compile is there: CREATE gives a warning, and a use of it the error of the database.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn create_and_drop_of_units_commit_as_in_the_database() {
        const FIRST: &str = "INSERT INTO CBL_P7$ (N) VALUES (1)";
        const SECOND: &str = "INSERT INTO CBL_P7$ (N) VALUES (2)";
        const GOOD: &str = "CREATE OR REPLACE PROCEDURE CBL_P7$A IS BEGIN NULL; END;";
        const BAD: &str = "CREATE OR REPLACE PROCEDURE CBL_P7$A IS BEGIN NOWHERE; END;";
        let cases: &[(&str, &[&str])] = &[
            ("create and drop", &[FIRST, GOOD, "ROLLBACK", COUNT, SECOND, "DROP PROCEDURE CBL_P7$A", "ROLLBACK", COUNT]),
            ("a name twice", &[GOOD, FIRST, "CREATE PROCEDURE CBL_P7$A IS BEGIN NULL; END;", "ROLLBACK", COUNT]),
            ("a name of another kind", &[GOOD, FIRST, "CREATE OR REPLACE FUNCTION CBL_P7$A RETURN NUMBER IS BEGIN RETURN 1; END;", "ROLLBACK", COUNT, "BEGIN CBL_P7$A; END;"]),
            ("no name", &[FIRST, "CREATE PROCEDURE IS BEGIN NULL; END;", "ROLLBACK", COUNT]),
            ("no such unit", &[FIRST, "DROP PROCEDURE CBL_P7$A", "ROLLBACK", COUNT, SECOND, "DROP PACKAGE CBL_P7$K", "ROLLBACK", COUNT]),
            ("does not compile", &[FIRST, BAD, "ROLLBACK", COUNT, "CALL CBL_P7$A()", "BEGIN CBL_P7$A; END;", "BEGIN\n  NULL;\n  CBL_P7$A(1); END;", GOOD, "CALL CBL_P7$A()", "BEGIN CBL_P7$A; END;"]),
            ("does not compile after a good one", &[GOOD, BAD, "CALL CBL_P7$A()", "CREATE PROCEDURE CBL_P7$A IS BEGIN NULL; END;", "DROP PROCEDURE CBL_P7$A", "DROP PROCEDURE CBL_P7$A", "CALL CBL_P7$A()"]),
            ("no syntax of PL/SQL", &["CREATE PROCEDURE CBL_P7$A IS BEGIN X = 1; END;", "CREATE OR REPLACE PROCEDURE CBL_P7$A BEGIN NULL; END;", "CREATE OR REPLACE PROCEDURE CBL_P7$A IS BEGIN NULL; END", "CREATE OR REPLACE PROCEDURE CBL_P7$A IS BEGIN X := 'a; END;", "CALL CBL_P7$A()"]),
            ("function", &["CREATE FUNCTION CBL_P7$F RETURN NUMBER IS BEGIN RETURN NOWHERE; END;", "DECLARE X NUMBER; BEGIN X := CBL_P7$F; END;", "DROP PROCEDURE CBL_P7$F", "DROP FUNCTION CBL_P7$F"]),
            (
                "package",
                &[
                    "CREATE PACKAGE CBL_P7$K IS X NUMBER := NOWHERE; PROCEDURE P; END;",
                    "CALL CBL_P7$K.P()",
                    "BEGIN CBL_P7$K.P; END;",
                    "CREATE OR REPLACE PACKAGE CBL_P7$K IS PROCEDURE P; END;",
                    "BEGIN CBL_P7$K.P; END;",
                    "CREATE PACKAGE BODY CBL_P7$K IS PROCEDURE P IS BEGIN NOWHERE; END; END;",
                    "BEGIN CBL_P7$K.P; END;",
                    "CREATE PACKAGE BODY CBL_P7$K IS PROCEDURE P IS BEGIN NULL; END; END;",
                    "CREATE OR REPLACE PACKAGE BODY CBL_P7$K IS PROCEDURE P IS BEGIN NULL; END; END;",
                    "CALL CBL_P7$K.P()",
                    "DROP PACKAGE BODY CBL_P7$K",
                    "DROP PACKAGE BODY CBL_P7$K",
                    "DROP PACKAGE CBL_P7$K",
                    "DROP PACKAGE CBL_P7$K",
                ],
            ),
            ("CALL by EXECUTE IMMEDIATE", &[GOOD, "BEGIN EXECUTE IMMEDIATE 'CALL CBL_P7$A()'; END;"]),
            ("one name, one procedure", &["CREATE PROCEDURE CBL_P7$A(X NUMBER) IS BEGIN NULL; END;", "CREATE OR REPLACE PROCEDURE CBL_P7$A(X NUMBER, Y NUMBER) IS BEGIN NULL; END;", "CALL CBL_P7$A(1, 2)", "BEGIN CBL_P7$A(1); END;"]),
        ];
        as_the_database(cases, &[("CALL by EXECUTE IMMEDIATE", 1, "EXECUTE IMMEDIATE of CALL of CBL_P7$A"), ("no syntax of PL/SQL", 1, "this form of subprogram declaration"), ("package", 4, "of a package whose body is missing or has errors"), ("package", 6, "of a package whose body is missing or has errors")]);
    }

    /// The conversions go by the formats, characters and first day of the week of the session, those of its territory and of ALTER SESSION, of
    /// the program or of EXECUTE IMMEDIATE in a block (Database Globalization Support Guide 19, chapter 3; SQL Language Reference 19, ALTER
    /// SESSION), and by its time zone, also in the block after an EXECUTE IMMEDIATE and in a stored unit.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn conversions_by_the_formats_of_the_session_as_in_the_database() {
        const ALL: &[&str] = &[
            "DECLARE D DATE := TO_DATE('1955-01-31 13:14:15', 'YYYY-MM-DD HH24:MI:SS'); BEGIN :1 := D || ' ' || TO_CHAR(D) || ' ' || TO_CHAR(D, 'D') || ' ' || TO_CHAR(TRUNC(D, 'DAY'), 'YYYY-MM-DD'); END;",
            "BEGIN :1 := TIMESTAMP '2024-01-31 13:02:03.4' || ' ' || TIMESTAMP '2024-01-31 13:02:03.4 +09:00'; END;",
            "BEGIN :1 := 1.5 || ' ' || TO_CHAR(1234.5, '9G999D99') || ' ' || TO_CHAR(1234.5, 'FML9999') || ' ' || 1.5d || ' ' || TO_CHAR(1.5, 'TM9') || TO_CHAR(1234.5, '9,999.9') || TO_NUMBER('1,234.5', '9,999.9'); END;",
            "DECLARE N NUMBER; BEGIN N := '1,5'; :1 := N * 2; END;",
            "DECLARE N NUMBER; BEGIN N := '1.5'; :1 := N * 2; END;",
            "DECLARE N BINARY_DOUBLE; BEGIN N := '1,5'; :1 := N * 2; END;",
            "DECLARE D DATE; BEGIN D := '24-01-31'; :1 := TO_CHAR(D, 'YYYY-MM-DD'); END;",
            "DECLARE D DATE; BEGIN D := '31.01.24'; :1 := TO_CHAR(D, 'YYYY-MM-DD'); END;",
            "DECLARE D DATE; BEGIN SELECT TO_DATE('1955-01-31 13:14:15', 'YYYY-MM-DD HH24:MI:SS') INTO D FROM DUAL; :1 := TO_CHAR(D, 'YYYY-MM-DD HH24:MI:SS'); END;",
            "DECLARE D DATE; T TIMESTAMP; S VARCHAR2(99); U VARCHAR2(99); CURSOR C IS SELECT TO_DATE('1925-01-31 13:14:15', 'YYYY-MM-DD HH24:MI:SS'), CAST(TIMESTAMP '1925-01-31 13:14:15.678' AS TIMESTAMP(3)), DATE '1925-01-31', CAST(TIMESTAMP '1925-01-31 13:14:15.678' AS TIMESTAMP(3)) FROM DUAL; BEGIN OPEN C; FETCH C INTO D, T, S, U; CLOSE C; :1 := TO_CHAR(D, 'YYYY-MM-DD HH24:MI:SS') || TO_CHAR(T, 'YYYY-MM-DD HH24:MI:SS.FF') || S || U; END;",
            "DECLARE TYPE T IS TABLE OF DATE; X T; TYPE U IS TABLE OF VARCHAR2(99); Y U; BEGIN SELECT DATE '1925-01-31' + 0.5, DATE '1925-01-31' BULK COLLECT INTO X, Y FROM DUAL; :1 := TO_CHAR(X(1), 'YYYY-MM-DD HH24:MI:SS') || Y(1); END;",
            "DECLARE D DATE; S VARCHAR2(99); BEGIN INSERT INTO CBL_P7$ (N, D) VALUES (1, DATE '1925-01-31' + 0.5) RETURNING D, D INTO D, S; :1 := TO_CHAR(D, 'YYYY-MM-DD HH24:MI:SS') || S; END;",
            "DECLARE D DATE; BEGIN EXECUTE IMMEDIATE 'INSERT INTO CBL_P7$ (N, D) VALUES (1, DATE ''1925-01-31'' + 0.5) RETURNING D INTO :X' RETURNING INTO D; :1 := TO_CHAR(D, 'YYYY-MM-DD HH24:MI:SS'); END;",
            "DECLARE D DATE; BEGIN EXECUTE IMMEDIATE 'INSERT INTO CBL_P7$ (N, D) VALUES (1, DATE ''1925-01-31'' + 0.5) RETURNING D INTO :X' USING OUT D; :1 := TO_CHAR(D, 'YYYY-MM-DD HH24:MI:SS'); END;",
            "DECLARE T TIMESTAMP; D DATE; BEGIN SELECT DATE '1925-01-31' + 0.5, TIMESTAMP '1925-01-31 13:14:15.9' INTO T, D FROM DUAL; :1 := TO_CHAR(T, 'YYYY-MM-DD HH24:MI:SS.FF') || TO_CHAR(D, 'YYYY-MM-DD HH24:MI:SS'); END;",
            "DECLARE D BINARY_DOUBLE := 1.5; N NUMBER; BEGIN SELECT COUNT(*) INTO N FROM DUAL WHERE D = 1.5; :1 := N; END;",
        ];
        let after = |first: &'static [&'static str]| -> Vec<&'static str> { first.iter().chain(ALL).copied().collect() };
        // Their texts in the default formats have a year of two digits: refused but for the time of now, a VARCHAR2 and NULL.
        const ZONED: &[&str] = &[
            "DECLARE T TIMESTAMP WITH TIME ZONE; BEGIN SELECT TIMESTAMP '1924-03-05 01:02:03.456 +05:30' INTO T FROM DUAL; :1 := TO_CHAR(T, 'YYYY-MM-DD HH24:MI:SS.FF TZH:TZM'); END;",
            "DECLARE T TIMESTAMP WITH LOCAL TIME ZONE; BEGIN SELECT CAST(TIMESTAMP '1924-03-05 01:02:03.456 +05:30' AS TIMESTAMP WITH LOCAL TIME ZONE) INTO T FROM DUAL; :1 := TO_CHAR(T, 'YYYY-MM-DD HH24:MI:SS.FF'); END;",
            "DECLARE D DATE; CURSOR C IS SELECT TIMESTAMP '1924-03-05 01:02:03.456 +05:30' FROM DUAL; BEGIN OPEN C; FETCH C INTO D; CLOSE C; :1 := TO_CHAR(D, 'YYYY-MM-DD HH24:MI:SS'); END;",
            "DECLARE T TIMESTAMP; BEGIN EXECUTE IMMEDIATE 'SELECT TIMESTAMP ''1924-03-05 01:02:03.456 +05:30'' FROM DUAL' INTO T; :1 := TO_CHAR(T, 'YYYY-MM-DD HH24:MI:SS.FF'); END;",
            "DECLARE TYPE L IS TABLE OF DATE; X L; BEGIN SELECT TIMESTAMP '1924-03-05 01:02:03.456 +05:30' BULK COLLECT INTO X FROM DUAL; :1 := TO_CHAR(X(1), 'YYYY-MM-DD HH24:MI:SS'); END;",
            "DECLARE T TIMESTAMP; BEGIN INSERT INTO CBL_P7$ (N, D) VALUES (1, DATE '1925-01-31' + 0.5) RETURNING D INTO T; :1 := TO_CHAR(T, 'YYYY-MM-DD HH24:MI:SS'); END;",
            "DECLARE T TIMESTAMP; BEGIN EXECUTE IMMEDIATE 'INSERT INTO CBL_P7$ (N, D) VALUES (1, DATE ''1925-01-31'' + 0.5) RETURNING D INTO :X' RETURNING INTO T; :1 := TO_CHAR(T, 'YYYY-MM-DD HH24:MI:SS'); END;",
            "DECLARE T TIMESTAMP WITH TIME ZONE; BEGIN SELECT SYSTIMESTAMP INTO T FROM DUAL; :1 := TO_CHAR(T, 'YYYY-MM-DD'); END;",
            "DECLARE V VARCHAR2(99); BEGIN SELECT TIMESTAMP '1924-03-05 01:02:03.456 +05:30' INTO V FROM DUAL; :1 := V; END;",
            "DECLARE T TIMESTAMP WITH TIME ZONE; BEGIN SELECT CAST(NULL AS TIMESTAMP WITH TIME ZONE) INTO T FROM DUAL; :1 := NVL(TO_CHAR(T), 'none'); END;",
        ];
        let whole: Vec<&str> = ["ALTER SESSION SET NLS_DATE_FORMAT = 'SYYYY-MM-DD HH24:MI:SS' NLS_TIMESTAMP_FORMAT = 'SYYYY-MM-DD HH24:MI:SS.FF' NLS_TIMESTAMP_TZ_FORMAT = 'SYYYY-MM-DD HH24:MI:SS.FF TZR'"]
            .iter()
            .chain(ZONED)
            .copied()
            .collect();
        const IN_WHOLE: &str = "does not tell the year with its century";
        let (japan, germany, france, kingdom, own) = (
            after(&["BEGIN NULL; END;", "ALTER SESSION SET NLS_TERRITORY = JAPAN"]),
            after(&["ALTER SESSION SET NLS_TERRITORY = GERMANY"]),
            after(&["BEGIN EXECUTE IMMEDIATE 'ALTER SESSION SET NLS_TERRITORY = FRANCE'; END;"]),
            after(&["ALTER SESSION SET NLS_TERRITORY = 'UNITED KINGDOM'"]),
            after(&["ALTER SESSION SET NLS_DATE_FORMAT = 'YYYY/MM/DD HH24:MI:SS'"]),
        );
        let cases: &[(&str, &[&str])] = &[
            ("AMERICA", ALL),
            ("JAPAN", &japan),
            ("GERMANY", &germany),
            ("FRANCE", &france),
            ("UNITED KINGDOM", &kingdom),
            ("own format", &own),
            ("in the same block", &["DECLARE D DATE := DATE '2024-01-31'; S VARCHAR2(99); BEGIN S := D; EXECUTE IMMEDIATE 'ALTER SESSION SET NLS_DATE_FORMAT = ''YYYY.MM.DD'''; :1 := S || ' ' || D; END;"]),
            ("after a comment", &["/* of the program */ ALTER /* x */ SESSION SET NLS_DATE_FORMAT = 'YYYY.MM.DD'", "BEGIN :1 := DATE '2024-01-31'; END;", "BEGIN EXECUTE IMMEDIATE '-- of the block\n ALTER SESSION SET NLS_DATE_FORMAT = ''DD.MM.YYYY'''; :1 := DATE '2024-01-31'; END;", "BEGIN :1 := DATE '2024-01-31'; END;"]),
            ("DBMS_SESSION", &["BEGIN EXECUTE IMMEDIATE 'CALL DBMS_SESSION.SET_NLS(''NLS_DATE_FORMAT'', ''''''YYYY.MM.DD'''''')'; :1 := DATE '2024-01-31'; END;", "BEGIN :1 := DATE '2024-01-31'; END;"]),
            ("a setting which is wrong", &["BEGIN EXECUTE IMMEDIATE 'ALTER SESSION SET NLS_TERRITORY = NOWHERE'; END;", "BEGIN BEGIN EXECUTE IMMEDIATE 'ALTER SESSION SET NLS_TERRITORY = NOWHERE'; EXCEPTION WHEN OTHERS THEN NULL; END; :1 := DATE '2024-01-31'; END;"]),
            ("columns with a time zone", ZONED),
            ("columns with a time zone, in whole formats", &whole),
            ("language", &["ALTER SESSION SET NLS_DATE_LANGUAGE = JAPANESE", "BEGIN :1 := TO_CHAR(DATE '2024-01-31', 'YYYY-MM-DD'); END;", "BEGIN :1 := TO_CHAR(DATE '2024-01-31', 'MON'); END;"]),
            ("comparison", &["ALTER SESSION SET NLS_COMP = LINGUISTIC NLS_SORT = BINARY_CI", "BEGIN IF 'a' = 'A' THEN :1 := 'same'; END IF; END;"]),
            ("calendar", &["ALTER SESSION SET NLS_CALENDAR = 'Japanese Imperial'", "BEGIN :1 := 'x'; END;"]),
            ("before the year 1", &["DECLARE D DATE; BEGIN SELECT TO_DATE('-0044-03-15', 'SYYYY-MM-DD') INTO D FROM DUAL; :1 := TO_CHAR(D, 'SYYYY-MM-DD'); END;"]),
            (
                "without the era",
                &[
                    "ALTER SESSION SET NLS_TIMESTAMP_TZ_FORMAT = 'YYYY-MM-DD HH24:MI:SS.FF TZR'",
                    "DECLARE T TIMESTAMP WITH TIME ZONE; BEGIN SELECT FROM_TZ(TO_TIMESTAMP('-0044-03-15', 'SYYYY-MM-DD'), '+01:00') INTO T FROM DUAL; :1 := TO_CHAR(T, 'SYYYY-MM-DD'); END;",
                    "ALTER SESSION SET NLS_TIMESTAMP_TZ_FORMAT = 'SYYYY-MM-DD HH24:MI:SS.FF TZR'",
                    "DECLARE T TIMESTAMP WITH TIME ZONE; BEGIN SELECT FROM_TZ(TO_TIMESTAMP('-0044-03-15', 'SYYYY-MM-DD'), '+01:00') INTO T FROM DUAL; :1 := TO_CHAR(T, 'SYYYY-MM-DD'); END;",
                    "BEGIN :1 := TO_CHAR(DATE '2024-01-31', 'SYYYY-MM-DD') || TO_CHAR(DATE '0044-01-31', 'FMSYYYY') || TO_CHAR(DATE '0044-01-31', '\"x\"SYYYY'); END;",
                    "BEGIN :1 := TO_CHAR(TO_DATE('2024-01-31', 'SYYYY-MM-DD') + 1, 'YYYY-MM-DD') || TO_CHAR(TO_DATE('+2024/01/31', 'SYYYY/MM/DD'), 'YYYY') || TO_CHAR(TO_DATE(' 0044-01', 'SYYYY-MM'), 'YYYY') || TO_CHAR(DATE '0044-01-31', 'FMYYYY') || '/' || TO_CHAR(DATE '0044-01-31', 'FMRRRR') || '/' || TO_CHAR(DATE '2004-01-31', 'FMYY') || '/' || TO_CHAR(DATE '2004-01-31', 'FMRR'); END;",
                    "BEGIN :1 := TO_CHAR(TO_DATE('0000-01-31', 'SYYYY-MM-DD')); END;",
                ],
            ),
            (
                "the clock and other rows",
                &[
                    "DECLARE T TIMESTAMP WITH TIME ZONE; CURSOR C IS SELECT SYSTIMESTAMP FROM DUAL UNION ALL SELECT TIMESTAMP '1924-03-05 01:02:03.456 +05:30' FROM DUAL; BEGIN OPEN C; FETCH C INTO T; FETCH C INTO T; CLOSE C; :1 := TO_CHAR(T, 'YYYY-MM-DD'); END;",
                    "DECLARE T TIMESTAMP WITH TIME ZONE; BEGIN SELECT SYSTIMESTAMP INTO T FROM (SELECT 1 A FROM DUAL UNION SELECT 1 FROM DUAL); :1 := TO_CHAR(T, 'YYYY-MM-DD'); END;",
                ],
            ),
            ("lengths", &["ALTER SESSION SET NLS_LENGTH_SEMANTICS = CHAR", "DECLARE V VARCHAR2(1); BEGIN V := UNISTR('\\3042'); :1 := V; END;", "BEGIN :1 := 'x'; END;"]),
            (
                "time zone",
                &[
                    "ALTER SESSION SET TIME_ZONE = '+09:00'",
                    "BEGIN EXECUTE IMMEDIATE 'BEGIN NULL; END;'; :1 := SESSIONTIMEZONE; END;",
                    "CREATE FUNCTION CBL_P7$F RETURN VARCHAR2 IS BEGIN RETURN SESSIONTIMEZONE; END;",
                    "BEGIN :1 := CBL_P7$F; END;",
                    "BEGIN EXECUTE IMMEDIATE 'ALTER SESSION SET TIME_ZONE = ''-05:00'''; :1 := CBL_P7$F; END;",
                    "BEGIN :1 := CBL_P7$F; END;",
                ],
            ),
        ];
        as_the_database(
            cases,
            &[
                ("language", 2, "in the date language JAPANESE"),
                ("comparison", 1, "the linguistic sort BINARY_CI"),
                ("calendar", 1, "the calendar Japanese Imperial"),
                ("before the year 1", 0, "the date before the year 1 of the column 1"),
                ("without the era", 1, IN_WHOLE),
                ("without the era", 3, "a year before the year 1"),
                ("the clock and other rows", 0, IN_WHOLE),
                ("lengths", 1, "NLS_LENGTH_SEMANTICS = CHAR"),
                ("columns with a time zone", 0, IN_WHOLE),
                ("columns with a time zone", 1, "NLS_TIMESTAMP_FORMAT = 'DD-MON-RR HH.MI.SSXFF AM'"),
                ("columns with a time zone", 2, IN_WHOLE),
                ("columns with a time zone", 3, IN_WHOLE),
                ("columns with a time zone", 4, IN_WHOLE),
                ("columns with a time zone", 5, "RETURNING INTO a TIMESTAMP variable"),
                ("columns with a time zone", 6, "RETURNING INTO a TIMESTAMP variable"),
            ],
        );
    }

    /// UPL004: what a conversion without a format gives in each territory which the interpreter has without a database, at `measured`, is what
    /// Oracle gives after ALTER SESSION SET NLS_TERRITORY (Database Globalization Support Guide 19, "NLS_TERRITORY").
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn the_territories_of_nls_lang_upl004() {
        at_both_databases(|db_env, at| {
            let mut oracle = Oracle::new(at.to_string(), Some(23));
            oracle.connect("COBALTITE", "COBALTITE", None).unwrap();
            let mut wrong = Vec::new();
            let mut connected = Sessions::new(at);
            for territory in ["AMERICA", "JAPAN", "CHINA", "UNITED KINGDOM", "GERMANY", "FRANCE"] {
                let nls = super::super::database::SessionNls { language: "AMERICAN".into(), territory: territory.into() };
                let mut interpreter = Interpreted::new(None, 23).with_session(Ok(nls));
                interpreter.territory_formats(super::super::decide_at("UPL004", &[("UPL004".to_string(), "measured".to_string())]));
                oracle.execute(&Chars::utf8(&format!("ALTER SESSION SET NLS_LANGUAGE = AMERICAN NLS_TERRITORY = '{territory}'")), &mut []).unwrap();
                for expression in [
                    "DATE '1999-01-31'",
                    "TIMESTAMP '2024-01-31 13:02:03.25'",
                    "TIMESTAMP '2024-01-31 13:02:03.25 +05:30'",
                    "TO_CHAR(TO_DATE(TO_CHAR(DATE '2024-01-31')), 'YYYY-MM-DD')",
                    "1.5",
                    "1.5d",
                    "TO_CHAR(1234.5, '9G999D9')",
                    "TO_CHAR(TO_NUMBER('1' || SUBSTR(TO_CHAR(0.5), 1, 1) || '5') * 2)",
                    "TO_CHAR(5, 'L9')",
                    "TO_CHAR(DATE '2024-01-07', 'D') || TO_CHAR(DATE '2024-01-08', 'D')",
                ] {
                    let block = Chars::utf8(&format!("BEGIN :1 := {expression}; END;"));
                    let [theirs, ours] = [&mut oracle as &mut dyn Database, &mut interpreter as &mut dyn Database].map(|db| {
                        let mut binds = [Bind { value: None, kind: BindKind::Text, declared: 0 }];
                        db.execute(&block, &mut binds).map(|_| binds[0].value.as_ref().map(|c| String::from_utf8_lossy(&c.0).into_owned()))
                    });
                    // Without a database the character set is AL32UTF8: JA16SJIS has other currency symbols, and fewer bytes in them.
                    let of_the_set = expression.contains("'L9'") && db_env == "COBALTITE_ORACLE_JA16SJIS";
                    if theirs.is_err() || theirs != ours && !of_the_set {
                        wrong.push(format!("{territory} {expression}\n    Oracle      {theirs:?}\n    interpreter {ours:?}"));
                    }
                }
            }
            oracle.disconnect().unwrap();
            // With the database: its symbols, in a field of bytes of its set.
            for territory in ["JAPAN", "CHINA", "UNITED KINGDOM", "GERMANY"] {
                let set = format!("ALTER SESSION SET NLS_TERRITORY = '{territory}'");
                let [theirs, ours] = connected.run(&[&set, "BEGIN :1 := '[' || TO_CHAR(5, 'L9') || ']'; END;"]);
                if theirs != ours || !theirs[1].contains("5]") {
                    wrong.push(format!("{territory} L9 connected\n    Oracle      {theirs:?}\n    interpreter {ours:?}"));
                }
            }
            wrong
        });
    }

    /// The formats are those of each connection, a new CONNECT has those of a new session; and a date goes into a text of a program with
    /// NLS_LANG in US7ASCII as the database path gives it.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn each_connection_has_its_own_formats_as_in_the_database() {
        fn shown(db: &mut dyn Database) -> String {
            let mut binds = [Bind { value: None, kind: BindKind::Text, declared: 0 }];
            db.execute(&Chars::utf8("BEGIN :1 := DATE '2024-01-31'; END;"), &mut binds).unwrap();
            binds[0].value.as_ref().unwrap().ascii().unwrap().to_string()
        }
        at_both_databases(|_, at| {
            let mut both = Sessions::new(at);
            let given = [&mut both.0 as &mut dyn Database, &mut both.1 as &mut dyn Database].map(|db| {
                let mut all = vec![shown(db)];
                db.at("OTHER");
                db.connect("COBALTITE", "COBALTITE", None).unwrap();
                db.execute(&Chars::utf8("ALTER SESSION SET NLS_DATE_FORMAT = 'YYYY.MM.DD'"), &mut []).unwrap();
                all.push(shown(db));
                db.at("");
                all.push(shown(db));
                db.at("OTHER");
                all.push(shown(db));
                db.connect("COBALTITE", "COBALTITE", None).unwrap();
                all.push(shown(db));
                all
            });
            let expected = ["31-JAN-24", "2024.01.31", "31-JAN-24", "2024.01.31", "31-JAN-24"].map(String::from).to_vec();
            let mut wrong = Vec::new();
            if given != [expected.clone(), expected] {
                wrong.push(format!("{given:?}"));
            }
            let sysdate = Both::new(at, Some(Charset::UsAscii)).run("BEGIN :1 := SYSDATE; :2 := LENGTH(:1); END;", &Bound::One(Bind { value: None, kind: BindKind::Text, declared: 0 }));
            if sysdate != ["ok 9 9", "ok 9 9"] {
                wrong.push(format!("SYSDATE: {sysdate:?}"));
            }
            wrong
        });
    }

    /// What only the database has: the interpreter, which has only the units of the program's own CREATE, refuses its use with its name; one
    /// which is nowhere has the errors of the database.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn units_which_only_the_database_has_are_refused_by_name() {
        at_both_databases(|_, at| {
            let mut both = Sessions::new(at);
            let mut wrong = Vec::new();
            for unit in [
                "CREATE OR REPLACE PROCEDURE CBL_P7DA IS BEGIN NULL; END;",
                "CREATE OR REPLACE FUNCTION CBL_P7DF(X NUMBER) RETURN NUMBER IS BEGIN RETURN X; END;",
                "CREATE OR REPLACE PACKAGE CBL_P7DK IS PROCEDURE P; END;",
            ] {
                both.0.execute(&Chars::utf8(unit), &mut []).unwrap();
            }
            for (step, name) in [
                ("CALL CBL_P7DA()", "CBL_P7DA"),
                ("BEGIN CBL_P7DA; END;", "CBL_P7DA"),
                ("DECLARE N NUMBER; BEGIN N := CBL_P7DF(1); END;", "CBL_P7DF"),
                ("BEGIN CBL_P7DK.P; END;", "CBL_P7DK.P"),
                ("CREATE PROCEDURE CBL_P7IA IS BEGIN CBL_P7DA; END;", "CBL_P7DA"),
                ("DROP PROCEDURE CBL_P7DA", "CBL_P7DA"),
                ("CREATE OR REPLACE PROCEDURE CBL_P7DA IS BEGIN NULL; END;", "CBL_P7DA"),
                ("CREATE OR REPLACE PACKAGE CBL_P7DK IS PROCEDURE P; END;", "CBL_P7DK"),
                ("CREATE OR REPLACE PACKAGE BODY CBL_P7DK IS PROCEDURE P IS BEGIN NULL; END; END;", "CBL_P7DK"),
            ] {
                // Not in the database too, where the DROP would do it.
                match both.1.execute(&Chars::utf8(step), &mut []) {
                    Err(Failed::Refused(why)) if why.contains(&format!("{name}, which the database has")) && why.contains("plsql = \"database\"") => {}
                    other => wrong.push(format!("{step}: {other:?}")),
                }
            }
            let _ = both.0.execute(&Chars::utf8("DROP TABLE IF EXISTS CBL_P7DT"), &mut []);
            both.0.execute(&Chars::utf8("CREATE TABLE CBL_P7DT (N NUMBER)"), &mut []).unwrap();
            for step in [
                "CALL CBL_P7NONE()",
                "BEGIN CBL_P7NONE; END;",
                "BEGIN CBL_P7NONE.X; END;",
                "DROP PROCEDURE CBL_P7NONE",
                // A name of the schema, also of a table: ORA-00955 for both.
                "CREATE PROCEDURE CBL_P7DA IS BEGIN NULL; END;",
                "CREATE PROCEDURE CBL_P7DA IS BEGIN NOWHERE; END;",
                "CREATE OR REPLACE FUNCTION CBL_P7DA RETURN NUMBER IS BEGIN RETURN 1; END;",
                "CREATE OR REPLACE PROCEDURE CBL_P7DT IS BEGIN NULL; END;",
            ] {
                let [oracle, interpreter] = both.run(&[step]);
                if oracle != interpreter {
                    wrong.push(format!("{step}: Oracle {oracle:?}, interpreter {interpreter:?}"));
                }
            }
            for unit in ["TABLE CBL_P7DT", "FUNCTION CBL_P7DF", "PACKAGE CBL_P7DK", "PROCEDURE CBL_P7DA"] {
                let _ = both.0.execute(&Chars::utf8(&format!("DROP {unit}")), &mut []);
            }
            wrong
        });
    }

    /// T0570: the interpreter gives each text of a block the size which the database path gives it, by its value and the
    /// declared length of its host variable (Pro*COBOL Programmer's Guide 10.2, VARCHAR2 on 4-8), and the elements
    /// of a host table by the longest of them (6-10 to 6-13). For each NLS_LANG the bytes which PL/SQL has for it at
    /// a database in AL32UTF8 and in JA16SJIS: Oracle Database Free 23.26.4 and the interpreter beside it both take a value
    /// of so many, cut to the bytes of the client, let the block read it whole and give a shorter one (26, 6.1.3.2), and
    /// both raise ORA-06502 for one byte or one U+30A2 (X'8341' of JA16SJIS) more. A PIC X(32767) has all its bytes in each
    /// set (T0908). The size of a bind is the program's (OCI Programmer's Guide 19c, GUID-2A4C92CD).
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn the_sizes_of_binds_by_the_interpreter_as_by_the_database_t0570() {
        let sjis = Some(Charset::ShiftJis { tilde: false });
        let (utf8, euc, tilde) = (Some(Charset::Utf8), Some(Charset::Euc { tilde: false }), Some(Charset::Euc { tilde: true }));
        let ascii = Some(Charset::UsAscii);
        let (text, table, char) = (None, Some(TableKind::Varchar2), Some(TableKind::Char));
        // The kind, NLS_LANG, the declared length, the bytes of the client, those of PL/SQL at AL32UTF8 and at JA16SJIS.
        let mut rows = vec![
            (text, None, 0, 32764, 32764, 32767),
            (text, None, 32764, 32764, 32764, 32767),
            (text, None, 32765, 32767, 32767, 32767),
            (text, None, 32767, 32767, 32767, 32767),
            (text, ascii, 0, 8191, 24573, 16382),
            (text, ascii, 9000, 32767, 32767, 32767),
            (text, sjis, 0, 16382, 32767, 16382),
            (text, sjis, 16382, 16382, 32767, 16382),
            (text, sjis, 16383, 32767, 32767, 32767),
            (text, sjis, 32767, 32767, 32767, 32767),
            (table, None, 0, 32000, 32000, 32767),
            (table, None, 32767, 32767, 32767, 32767),
            (table, ascii, 0, 8000, 24000, 16000),
            (table, ascii, 9000, 32767, 32767, 32767),
            (table, sjis, 0, 16000, 32767, 16000),
            (table, sjis, 32767, 32767, 32767, 32767),
            (char, None, 0, 8000, 8000, 16000),
            (char, None, 9000, 32767, 32767, 32767),
            (char, ascii, 0, 2000, 6000, 4000),
            (char, ascii, 9000, 32767, 32767, 32767),
            (char, sjis, 0, 4000, 12000, 4000),
            (char, sjis, 9000, 32767, 32767, 32767),
        ];
        for set in [utf8, euc, tilde] {
            rows.extend([(text, set, 24573, 24573, 32767, 32767), (text, set, 24574, 32767, 32767, 32767), (table, set, 0, 24000, 32767, 32767)]);
        }
        at_both_databases(|db_env, at| {
            let at_utf8 = db_env == "COBALTITE_ORACLE";
            let mut db = Oracle::new(at.to_string(), Some(23));
            db.connect("COBALTITE", "COBALTITE", None).unwrap();
            for ddl in ["DROP TABLE IF EXISTS CBL_T0570I", "CREATE TABLE CBL_T0570I (V VARCHAR2(4000), C CLOB)"] {
                db.execute(&Chars::utf8(ddl), &mut []).unwrap();
            }
            let mut wrong = Vec::new();
            for client in [None, ascii, sjis, utf8, euc, tilde] {
                let set = client.map_or("AL32UTF8", |c| c.name());
                let mut both = Both::new(at, client);
                // The bytes of U+30A2 in the database and in NLS_LANG, which US7ASCII does not have.
                let kana = if at_utf8 { 3 } else { 2 };
                let sent = if client.is_none() || client == utf8 { 3 } else { 2 };
                for &(kind, _, declared, bytes, in_utf8, in_sjis) in rows.iter().filter(|r| r.1 == client) {
                    let most: usize = if at_utf8 { in_utf8 } else { in_sjis };
                    let padded = kind == char;
                    let one = match kind {
                        None => Bound::One(Bind { value: Some(Chars::utf8("a")), kind: BindKind::Text, declared }),
                        Some(kind) => Bound::Table { kind, elements: vec![Some(Chars::utf8("a")), None], declared },
                    };
                    // A block, and what it gives.
                    let mut cases = vec![(format!(":1 := RPAD('a', {most}, 'b'); :2 := LENGTHB(:1);"), format!("ok {} {most}", most.min(bytes)))];
                    let shorter = if padded { most.min(bytes) } else { 1 };
                    cases.push((format!(":1 := RPAD('a', {most}, 'b'); :2 := LENGTHB(:1); :1 := 'x';"), format!("ok {shorter} {most}")));
                    if !padded {
                        cases.push((format!(":1 := UPPER(:1) || RPAD('b', {}, 'b'); :2 := LENGTHB(:1);", most - 1), format!("ok {} {most}", most.min(bytes))));
                    }
                    if most < 32767 {
                        cases.push((format!(":1 := RPAD('a', {}, 'b'); :2 := 1;", most + 1), "ORA-06502".into()));
                    }
                    if client != ascii && !padded {
                        let n = most / kana;
                        let block = |n: usize| format!(":1 := REPLACE(RPAD('a', {n}, 'a'), 'a', '\u{30A2}'); :2 := LENGTHB(:1);");
                        cases.push((block(n), format!("ok {} {}", (n * sent).min(bytes / sent * sent), n * kana)));
                        if (n + 1) * kana <= 32767 {
                            cases.push((block(n + 1), "ORA-06502".into()));
                        }
                    }
                    for (block, expected) in cases {
                        let block = if kind.is_some() { block.replace(":1", ":1(1)") } else { block };
                        // A text of its own for each size, as Oracle shares the cursor of a block, with the sizes of its binds (T0387).
                        let [oracle, interpreter] = both.run(&format!("BEGIN /* {set} {declared} */ {block} END;"), &one);
                        if [&oracle, &interpreter] != [&expected; 2] {
                            wrong.push(format!("{set} {kind:?} declared {declared} | {block} | expected {expected} | Oracle {oracle} | interpreter {interpreter:.200}"));
                        }
                    }
                }
                // Statements of SQL in the block with such a value.
                let one = Bound::One(Bind { value: Some(Chars::utf8("a")), kind: BindKind::Text, declared: 32000 });
                for (block, expected) in [
                    (":1 := RPAD('a', 4000, 'b'); SELECT LENGTH(:1) INTO :2 FROM DUAL;", "ok 4000 4000"),
                    (":1 := RPAD('a', 32000, 'b'); SELECT LENGTH(:1) INTO :2 FROM DUAL;", "ok 32000 32000"),
                    // A VARCHAR2(4000) column takes 4000 bytes, a CLOB all.
                    (":1 := RPAD('a', 4000, 'b'); INSERT INTO CBL_T0570I (V) VALUES (:1) RETURNING LENGTH(V) INTO :2;", "ok 4000 4000"),
                    (":1 := RPAD('a', 4001, 'b'); INSERT INTO CBL_T0570I (V) VALUES (:1); :2 := SQL%ROWCOUNT;", "ORA-12899"),
                    (":1 := RPAD('a', 32000, 'b'); INSERT INTO CBL_T0570I (C) VALUES (:1); SELECT DBMS_LOB.GETLENGTH(C) INTO :2 FROM CBL_T0570I;", "ok 32000 32000"),
                    ("DECLARE N NUMBER; BEGIN :1 := RPAD('a', 32000, 'b'); SELECT COUNT(*) INTO N FROM DUAL WHERE :1 LIKE 'ab%'; :2 := N; END;", "ok 32000 1"),
                ] {
                    let [oracle, interpreter] = both.run(&format!("BEGIN /* {set} */ {block} END;"), &one);
                    if [oracle.as_str(), interpreter.as_str()] != [expected; 2] {
                        wrong.push(format!("{set} | {block} | expected {expected} | Oracle {oracle} | interpreter {interpreter:.200}"));
                    }
                }
            }
            db.execute(&Chars::utf8("DROP TABLE CBL_T0570I"), &mut []).unwrap();
            wrong
        });
    }

    /// T0570: a text of more than 32767 bytes, in each NLS_LANG, and a RAW of more, is a LONG for Oracle (the size
    /// of a bind is the program's: OCI Programmer's Guide 19c, GUID-2A4C92CD): PL/SQL has no LENGTHB for it (ORA-22998 on Oracle
    /// Database Free 23.26.4), but runs a block which only asks whether it is NULL. The interpreter has no LONG and refuses each such
    /// block, from the same length on; one byte less runs in both.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn a_long_is_refused_from_the_length_at_which_oracle_has_one_t0570() {
        at_both_databases(|_, at| {
            let mut wrong = Vec::new();
            let most = 32767;
            for client in [None, Some(Charset::UsAscii), Some(Charset::ShiftJis { tilde: false }), Some(Charset::Utf8), Some(Charset::Euc { tilde: false })] {
                let set = client.map_or("AL32UTF8", |c| c.name());
                let mut both = Both::new(at, client);
                for (kind, name) in [(BindKind::Text, "text"), (BindKind::Raw, "RAW")] {
                    for n in [most, most + 1] {
                        let value = if kind == BindKind::Raw { b"61".repeat(n) } else { vec![b'a'; n] };
                        let one = Bound::One(Bind { value: Some(Chars(value)), kind, declared: 0 });
                        let length = if kind == BindKind::Raw { "UTL_RAW.LENGTH" } else { "LENGTHB" };
                        for block in ["IF :1 IS NULL THEN :2 := 1; ELSE :2 := 2; END IF;".to_string(), format!("IF {length}(:1) > 1 THEN :2 := {length}(:1); END IF;")] {
                            let [oracle, interpreter] = both.run(&format!("BEGIN /* {set} {n} */ {block} END;"), &one);
                            let reads = block.starts_with("IF :1");
                            let ok = if n == most {
                                let two = if reads { 2 } else { n };
                                oracle.starts_with("ok ") && oracle.ends_with(&format!(" {two}")) && interpreter == oracle
                            } else {
                                let oracle_as = match kind {
                                    _ if reads => oracle.starts_with("ok ") && oracle.ends_with(" 2"),
                                    BindKind::Raw => oracle == "ORA-06502",
                                    _ => oracle == "ORA-22998",
                                };
                                oracle_as && interpreter.starts_with(&format!("refused not supported yet in PL/SQL: the value of the {name} bind variable 1 of a block of PL/SQL or CALL has {n} bytes"))
                            };
                            if !ok {
                                wrong.push(format!("{set} {name} {n} | {block} | Oracle {oracle} | interpreter {interpreter:.200}"));
                            }
                        }
                    }
                }
            }
            wrong
        });
    }

    /// T0570: a block which EXECUTE IMMEDIATE runs with `USING OUT` or `IN OUT` (PL/SQL Language Reference 23, ch. 14, "EXECUTE
    /// IMMEDIATE Statement") has for a text the length of the variable, for a parameter that of its argument, and for a
    /// CHAR or NCHAR which is only OUT 2000 bytes or 1000 characters: a longer value is ORA-06502 in the inner block, also where a
    /// shorter one follows. No page tells it; Oracle Database Free 23.26.4 and the interpreter do the same.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn the_binds_of_a_block_of_execute_immediate_have_the_length_of_their_variables_t0570() {
        at_both_databases(|db_env, at| {
            let bytes = if db_env == "COBALTITE_ORACLE" { 3 } else { 2 };
            let mut wrong = Vec::new();
            let mut both = Both::new(at, None);
            // The declaration and the variable, the most letters of OUT and of IN OUT, and the most U+30A2 of IN OUT.
            for (declared, target, out, in_out, kana) in [
                ("V VARCHAR2(20)", "V", 20, 20, 20 / bytes),
                ("V VARCHAR2(20 CHAR)", "V", 20, 20, 20),
                ("V VARCHAR2(4000)", "V", 4000, 4000, 4000 / bytes),
                ("V VARCHAR2(32767)", "V", 32767, 32767, 32767 / bytes),
                ("V CHAR(20)", "V", 2000, 20, 20 / bytes),
                ("V CHAR(3000)", "V", 2000, 3000, 3000 / bytes),
                ("V NCHAR(20)", "V", 1000, 20, 20),
                ("V NCHAR(1500)", "V", 1000, 1500, 1500),
                ("V NVARCHAR2(20)", "V", 20, 20, 20),
                ("V CLOB", "V", 32767, 32767, 32767 / bytes),
                ("TYPE R IS RECORD (F VARCHAR2(20)); V R", "V.F", 20, 20, 20 / bytes),
                ("V RAW(20)", "V", 20, 20, 0),
                ("V RAW(32767)", "V", 32767, 32767, 0),
                ("TYPE R IS RECORD (F RAW(20)); V R", "V.F", 20, 20, 0),
            ] {
                let raw = declared.contains("RAW");
                // A text, or a RAW, of `n` bytes.
                let of = |n: usize| if raw { format!("UTL_RAW.CAST_TO_RAW(RPAD(''x'', {n}))") } else { format!("RPAD(''x'', {n})") };
                let mut cases = Vec::new();
                for (mode, most) in [("OUT", out), ("IN OUT", in_out)] {
                    cases.extend([(mode, of(most), "ok 1 1")]);
                    if most < 32767 {
                        cases.push((mode, of(most + 1), "ORA-06502"));
                    }
                }
                for (n, expected) in [(kana, "ok 1 1"), (kana + 1, "ORA-06502")] {
                    if !raw && n * bytes <= 32767 {
                        cases.push(("IN OUT", format!("REPLACE(RPAD(''x'', {n}, ''x''), ''x'', ''\u{30A2}'')"), expected));
                    }
                }
                for (mode, value, expected) in cases {
                    let inner = format!("EXECUTE IMMEDIATE 'BEGIN :a := {value}; :a := {}; END;' USING {mode} ", if raw { "HEXTORAW(''61'')" } else { "''y''" });
                    let mut blocks = vec![format!("DECLARE {declared}; BEGIN :1 := 'q'; {inner}{target}; :2 := 1; END;")];
                    if declared.starts_with("V VARCHAR2") || declared.starts_with("V RAW") {
                        let of_type = if raw { "RAW" } else { "VARCHAR2" };
                        blocks.push(format!("DECLARE {declared}; PROCEDURE P(X IN OUT {of_type}) IS BEGIN {inner}X; END; BEGIN :1 := 'q'; P(V); :2 := 1; END;"));
                    }
                    for block in blocks {
                        let [oracle, interpreter] = both.run(&block, &Bound::One(Bind { value: None, kind: BindKind::Text, declared: 0 }));
                        if [oracle.as_str(), interpreter.as_str()] != [expected; 2] {
                            wrong.push(format!("{block} | expected {expected} | Oracle {oracle} | interpreter {interpreter:.200}"));
                        }
                    }
                }
            }
            // A bind variable of the outer block, with the bytes of its own.
            for (client, declared, most) in [(None, 0, if bytes == 3 { 32764 } else { 32767 }), (Some(Charset::UsAscii), 0, if bytes == 3 { 24573 } else { 16382 }), (Some(Charset::UsAscii), 9000, 32767)] {
                let mut both = Both::new(at, client);
                // A host variable in USING IN OUT keeps its value, as Oracle has it: `a`, of one byte as `y`.
                both.1.using_in_out(super::super::decide_at("UPL005", &[("UPL005".to_string(), "measured".to_string())]));
                for mode in ["OUT", "IN OUT"] {
                    for (n, expected) in [(most, "ok 1 1"), (most + 1, "ORA-06502")] {
                        if n <= 32767 {
                            let block = format!("BEGIN /* {declared} */ EXECUTE IMMEDIATE 'BEGIN :a := RPAD(''x'', {n}); :a := ''y''; END;' USING {mode} :1; :2 := 1; END;");
                            let [oracle, interpreter] = both.run(&block, &Bound::One(Bind { value: Some(Chars::utf8("a")), kind: BindKind::Text, declared }));
                            if [oracle.as_str(), interpreter.as_str()] != [expected; 2] {
                                wrong.push(format!("{client:?} {block} | expected {expected} | Oracle {oracle} | interpreter {interpreter:.200}"));
                            }
                        }
                    }
                }
            }
            wrong
        });
    }

    /// A text of at most 32767 bytes in NLS_LANG which has more in the set of the database, half-width katakana of JA16SJIS
    /// (one byte, three in AL32UTF8), as a bind variable or an element of a host table (Pro*COBOL Programmer's Guide 10.2, 6-10):
    /// 10922 of them (32766 bytes) run in both; 10923 (32769, more than a VARCHAR2 of PL/SQL has: PL/SQL Language
    /// Reference 19, "VARCHAR2 Data Type") Oracle Database Free 23.26.4 refuses with ORA-01460, and the interpreter before the block.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn a_text_which_grows_over_32767_bytes_in_the_set_of_the_database_t0570() {
        let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
        let mut both = Both::new(&at, Some(Charset::ShiftJis { tilde: false }));
        let mut wrong = Vec::new();
        for n in [10922, 10923] {
            let value = || Some(Chars(vec![0xB1; n]));
            let table = |kind| Bound::Table { kind, elements: vec![Some(Chars::utf8("a")), value()], declared: n as u32 };
            for (name, one) in [
                ("text", Bound::One(Bind { value: value(), kind: BindKind::Text, declared: n as u32 })),
                ("CHARF", Bound::One(Bind { value: value(), kind: BindKind::Char(n as u32), declared: n as u32 })),
                ("table", table(TableKind::Varchar2)),
                ("table of CHAR", table(TableKind::Char)),
                ("table of CHARF", table(TableKind::Charf(n as u32))),
            ] {
                let of = if matches!(one, Bound::One(_)) { ":1" } else { ":1(2)" };
                // An expression which only reads `:1`, the first bind variable of the block.
                let [oracle, interpreter] = both.run(&format!("DECLARE /* {name} {n} */ N NUMBER; BEGIN N := LENGTH({of}); :2 := N; END;"), &one);
                // Oracle gives another length for an element of a table of CHAR with more than 2000 characters in another set, so it is refused (`short_char`).
                let ok = if name == "table of CHAR" {
                    oracle.starts_with("refused ") && oracle.contains(&format!("has {n} bytes and goes as a CHAR, with NLS_LANG in JA16SJIS"))
                } else if n == 10922 {
                    oracle.starts_with("ok ") && oracle.ends_with(" 10922") && interpreter == oracle
                } else {
                    oracle == "ORA-01460" && interpreter.starts_with("refused ") && interpreter.contains("32769 bytes in the character set of the database, AL32UTF8")
                };
                if !ok {
                    wrong.push(format!("{name} {n} | Oracle {oracle} | interpreter {interpreter:.300}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// T0497: n of LPAD and RPAD is the length of the result as displayed on a terminal, which in
    /// some multibyte character sets differs from the number of characters (SQL Language
    /// Reference 23, ch. 7, LPAD, RPAD). Oracle Database Free 23.26.4 has a display length of 2
    /// for CJK characters, in AL32UTF8 as in JA16SJIS, and of 1 or 2 for others by the character
    /// set, which no manual gives; the interpreter refuses each of these blocks.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn lpad_and_rpad_count_the_display_length_sql_lr_23_ch_7_t0497() {
        // The block, then what Oracle gives in AL32UTF8 and in JA16SJIS.
        let cases = [
            ("BEGIN :1 := LPAD('\u{65E5}\u{672C}', 5, '*'); END;", "*\u{65E5}\u{672C}", "*\u{65E5}\u{672C}"),
            ("BEGIN :1 := LPAD('\u{65E5}\u{672C}', 3); END;", " \u{65E5}", " \u{65E5}"),
            ("BEGIN :1 := RPAD('\u{65E5}\u{672C}', 3, '*'); END;", "\u{65E5} ", "\u{65E5} "),
            ("BEGIN :1 := RPAD('a', 3, '\u{30A2}'); END;", "a\u{30A2}", "a\u{30A2}"),
            ("BEGIN :1 := LPAD('a', 4, '\u{30A2}'); END;", " \u{30A2}a", " \u{30A2}a"),
            ("BEGIN :1 := LPAD('\u{0391}', 3, '*'); END;", "**\u{0391}", "*\u{0391}"),
            ("BEGIN :1 := LPAD('\u{0416}', 3, '*'); END;", "**\u{0416}", "*\u{0416}"),
            ("BEGIN :1 := LPAD('\u{FF71}', 3, '*'); END;", "**\u{FF71}", "**\u{FF71}"),
            ("DECLARE x NVARCHAR2(10) := '\u{65E5}\u{672C}'; BEGIN :1 := LPAD(x, 5, '*'); END;", "*\u{65E5}\u{672C}", "*\u{65E5}\u{672C}"),
        ];
        let mut wrong = Vec::new();
        let mut runs = 0;
        for (db_env, column) in [("COBALTITE_ORACLE", 0), ("COBALTITE_ORACLE_JA16SJIS", 1)] {
            let Ok(at) = std::env::var(db_env) else {
                eprintln!("Skipped: {db_env} is not set, see tools/oracle-db.sh");
                continue;
            };
            let open = || {
                let mut db = Oracle::new(at.clone(), Some(23));
                db.connect("COBALTITE", "COBALTITE", None).unwrap();
                db
            };
            let mut oracle = open();
            let mut interpreter = Interpreted::new(Some(Box::new(open())), 23);
            for (block, utf8, sjis) in cases {
                runs += 1;
                let expected = if column == 0 { utf8 } else { sjis };
                let mut binds = [cobaltite_plsql_base::Bind { value: None, kind: BindKind::Text }];
                match in_utf8(&mut oracle, block, &mut binds) {
                    Ok(_) if binds[0].value.as_deref() == Some(expected) => {}
                    other => wrong.push(format!("{db_env} Oracle: {block}: {other:?} {:?}, expected {expected:?}", binds[0].value)),
                }
                oracle.rollback().unwrap();
                let mut binds = [cobaltite_plsql_base::Bind { value: None, kind: BindKind::Text }];
                match in_utf8(&mut interpreter, block, &mut binds) {
                    Err(cobaltite_plsql_base::Failed::Refused(m)) if m.contains(" with characters other than ASCII: n is the length of the result as displayed on a terminal") => {}
                    other => wrong.push(format!("{db_env} the interpreter: {block}: {other:?}, expected a refusal")),
                }
                interpreter.rollback().unwrap();
            }
        }
        assert!(wrong.is_empty(), "{} of {runs} blocks are not as measured:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// T0535 (measuring): what a block gives an element of a host table of VARCHAR2 (bound as a PL/SQL table
    /// of VARCHAR2(8000), `execute_block`) and a national bind (NVARCHAR2(8191)), with NLS_LANG in each set,
    /// at a database in AL32UTF8 and in JA16SJIS; the OCI guide leaves the sizes open (OCI Programmer's
    /// Guide 19c, GUID-2A4C92CD). Writes the table to t0535-measured.txt of the temporary folder, checks
    /// two of its values (US7ASCII at AL32UTF8: an element of 16000 bytes comes back as 8000; 10922
    /// characters U+30A2 of a national bind come back as 10921), and checks that each value which came
    /// back shorter than the block made it is seen as one which may be cut: by `cut_given_elements`
    /// (USQ056) and by `national_given` (USQ068).
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, see tools/oracle-test.sh"]
    fn host_tables_and_national_binds_in_each_character_set_t0535() {
        let clients = [None, Some(Charset::UsAscii), Some(Charset::Utf8), Some(Charset::ShiftJis { tilde: false })];
        let mut tables: Vec<String> = [3999, 4000, 4001, 7999, 8000, 8001, 16000, 16001, 24000, 32767].iter().map(|n| format!("BEGIN :1(1) := RPAD('a', {n}); END;")).collect();
        tables.extend([2666, 2667, 4000, 4001, 5461, 8000, 8001].iter().map(|n| format!("DECLARE V VARCHAR2(32767); BEGIN FOR I IN 1..{n} LOOP V := V || '\u{30A2}'; END LOOP; :1(1) := V; END;")));
        let mut nationals: Vec<String> = [4000, 8191, 8192, 16383, 16384, 32767].iter().map(|n| format!("BEGIN :1 := RPAD(N'a', {n}); END;")).collect();
        nationals.extend([8191, 8192, 10922, 10923, 16383, 16384].iter().map(|n| format!("DECLARE V NVARCHAR2(32767); BEGIN FOR I IN 1..{n} LOOP V := V || UNISTR('\\30A2'); END LOOP; :1 := V; END;")));
        let shown = |r: Answered<u64>, len: Option<usize>| match r {
            Ok(_) => format!("ok {}", len.unwrap_or(0)),
            Err(Failed::Database { code, .. }) => format!("ORA-{code:05}"),
            Err(Failed::Refused(m)) => format!("refused {}", &m[..m.len().min(120)]),
        };
        // The bytes which the block makes, in NLS_LANG `set` (for a table) or in AL16UTF16 (national).
        let made = |block: &str, set: &str, national: bool| -> usize {
            // The count of a loop, after "1..", else the length of RPAD.
            let from = block.find("1..").map_or(0, |i| i + 3);
            let n: usize = block[from..].split(|c: char| !c.is_ascii_digit()).filter(|w| !w.is_empty()).map(|w| w.parse().unwrap()).find(|&n| n > 100).unwrap();
            let wide = block.contains("LOOP");
            match (national, wide) {
                (true, _) => 2 * n,
                (false, false) => n,
                (false, true) => n * if set.starts_with("JA16SJIS") { 2 } else { 3 },
            }
        };
        let (mut rows, mut wrong) = (Vec::new(), Vec::new());
        for db_env in ["COBALTITE_ORACLE", "COBALTITE_ORACLE_JA16SJIS"] {
            let Ok(at) = std::env::var(db_env) else {
                eprintln!("Skipped: {db_env} is not set, see tools/oracle-db.sh");
                continue;
            };
            for client in clients {
                let mut db = Oracle::new(at.clone(), Some(23)).with_client(client.map(|c| (c.name().to_string(), c)));
                db.connect("COBALTITE", "COBALTITE", None).unwrap();
                let set = client.map_or("AL32UTF8", |c| c.name());
                for block in &tables {
                    let Ok(text) = client.map_or_else(|| Ok(Chars::utf8(block)), |c| c.encode(block).map(Chars)) else { continue };
                    let mut binds = [Bound::Table { kind: TableKind::Varchar2, elements: vec![None, None], declared: 0 }];
                    let r = db.execute_block(&text, &mut binds);
                    let len = match &binds[0] {
                        Bound::Table { elements, .. } => elements[0].as_ref().map(|c| c.0.len()),
                        _ => None,
                    };
                    let row = format!("T0535 {db_env} NLS_LANG {set} | table | {} | {}", &block[..block.len().min(70)], shown(r, len));
                    let maybe = db.text_maybe_cut();
                    if len.is_some_and(|n| n < made(block, set, false)) && maybe.is_none() {
                        wrong.push(format!("cut but not seen: {row}"));
                    }
                    rows.push(row);
                    let _ = db.rollback();
                }
                for block in &nationals {
                    let Ok(text) = client.map_or_else(|| Ok(Chars::utf8(block)), |c| c.encode(block).map(Chars)) else { continue };
                    let mut binds = [Bind { value: None, kind: BindKind::National, declared: 0 }];
                    let r = db.execute(&text, &mut binds);
                    let len = binds[0].value.as_ref().map(|c| c.0.len());
                    let row = format!("T0535 {db_env} NLS_LANG {set} | national | {} | {}", &block[..block.len().min(70)], shown(r, len));
                    let maybe = db.national_maybe_cut();
                    if len.is_some_and(|n| n < made(block, set, true)) && maybe.is_none() {
                        wrong.push(format!("cut but not seen: {row}"));
                    }
                    rows.push(row);
                    let _ = db.rollback();
                }
            }
        }
        let _ = fs::write(std::env::temp_dir().join("t0535-measured.txt"), rows.join("\n"));
        if !rows.is_empty() {
            for fact in ["T0535 COBALTITE_ORACLE NLS_LANG US7ASCII | table | BEGIN :1(1) := RPAD('a', 16000); END; | ok 8000", "T0535 COBALTITE_ORACLE NLS_LANG AL32UTF8 | national | DECLARE V NVARCHAR2(32767); BEGIN FOR I IN 1..10922 LOOP V := V || UNI | ok 21842"] {
                if !rows.iter().any(|r| r == fact) {
                    wrong.push(format!("not measured so: {fact}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// CONNECT checks the major version of `kind = "oracle:V"` against that of the server, and
    /// refuses another (docs/using/input/databases.md, "A database for Pro*COBOL"): measured with Oracle AI Database
    /// 26ai Free, release 23.26, of major version 23; with `kind = "oracle"` there is no check.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn the_version_of_kind_is_that_of_the_server() {
        let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
        let e = Oracle::new(at.clone(), Some(19)).connect("COBALTITE", "COBALTITE", None).unwrap_err();
        assert!(matches!(&e, Failed::Refused(m) if m.contains(", of major version 23, but kind of [database] is \"oracle:19\"")), "{e:?}");
        Oracle::new(at.clone(), Some(23)).connect("COBALTITE", "COBALTITE", None).unwrap();
        Oracle::new(at.clone(), None).connect("COBALTITE", "COBALTITE", None).unwrap();
        // USING of the program before connect: a connect string which is nowhere is not tried.
        Oracle::new("//nowhere.invalid:1521/X".into(), Some(23)).connect("COBALTITE", "COBALTITE", Some(&at)).unwrap();
    }
}

/// Connected in the character set of NLS_LANG, as OCI is for Pro*COBOL (Globalization Support
/// Guide 19, GUID-372A5104): here JA16SJIS to the AL32UTF8 database of tools/oracle-db.sh, so
/// that the database converts. The database of the same character set, which converts nothing,
/// is that of tests/oracle-sjis.
#[cfg(test)]
mod in_the_character_set_of_nls_lang {
    use super::*;

    fn sjis() -> Oracle {
        let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
        let mut db = Oracle::new(at, Some(23)).with_client(Some(("JA16SJIS".into(), Charset::ShiftJis { tilde: false })));
        db.connect("COBALTITE", "COBALTITE", None).unwrap();
        db
    }

    /// The bytes of a text in JA16SJIS.
    fn sjis_of(t: &str) -> Chars {
        Chars(Charset::ShiftJis { tilde: false }.encode(t).unwrap())
    }

    /// X'8790' of the NEC row 13, which Oracle reads as U+2252, whose code is X'81E0'.
    const NEC_8790: &[u8] = &[0x87, 0x90];

    fn text(v: Chars) -> Bind {
        Bind { value: Some(v), kind: BindKind::Text, declared: 0 }
    }

    /// The user name and the password are in the encoding of the connection too (ODPI-C,
    /// dpiCommonCreateParams), which the crate takes as UTF-8: one which is not ASCII is refused
    /// before it connects, here to no database.
    #[test]
    fn a_user_name_or_password_which_is_not_ascii_dpi_common_create_params() {
        let sjis = || Oracle::new("//nowhere.invalid:1521/X".into(), None).with_client(Some(("JA16SJIS".into(), Charset::ShiftJis { tilde: false })));
        for (user, password) in [("\u{3042}", "P"), ("U", "\u{3042}")] {
            let e = sjis().connect(user, password, None).unwrap_err();
            assert!(matches!(&e, Failed::Refused(m) if m == "not supported: a user name or a password which is not ASCII, with NLS_LANG of JA16SJIS"), "{e:?}");
        }
    }

    /// How OCI binds a CHAR, as a CHARF `PIC X` goes (`BindKind::Char`; Pro*COBOL Programmer's
    /// Guide 10.2, 4-23, 14-25), into a block of PL/SQL and into SQL, measured on Oracle Database
    /// Free 23.26.4 (T0352): in a block it compares blank-padded and keeps the length it is
    /// bound with, as the CHAR(2000) of a host table did before T0387 (tests/oracle `hosttab`); a text which the
    /// block gives it is padded to the size of the bind, so neither a CHAR of the size of the host
    /// variable nor a larger one gives back the length of the text, which the guide gives the
    /// indicator of a cut value (6.1.3.2). This measured the CHAR of `OracleType::Char`, whose size counts characters; since T0387 a block binds CHARF as a CHAR of its bytes (`bind_one`, the manual's binding), and a longer value is USQ051. In SQL
    /// a CHAR of more than 2000 bytes, the most of a CHAR column (SQL Language Reference 23, "CHAR
    /// Data Type"), is taken.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn a_char_bind_in_a_block_and_in_sql_t0352() {
        let db = sjis();
        let c = db.connection().unwrap();
        let char_of = |bytes: &[u8], n: u32| Sent { value: SentValue::Chars(Some(bytes.to_vec())), oratype: OracleType::Char(n) };
        // :C the CHAR, :R a number which the block gives back; the text which comes back in :C.
        let block = |n: u32, body: &str| -> Result<(Option<i64>, Option<Vec<u8>>), String> {
            let text = format!("BEGIN {body} END;").into_bytes();
            let mut s = c.statement_bytes(&text).build().map_err(|e| e.to_string())?;
            s.bind("C", &char_of(b"AB   ", n)).map_err(|e| e.to_string())?;
            s.bind("R", &OracleType::Int64).map_err(|e| e.to_string())?;
            s.execute(&[]).map_err(|e| e.to_string())?;
            let r = s.bind_value::<_, Option<i64>>("R").map_err(|e| e.to_string())?;
            let back = s.bind_value::<_, Option<CharBytes>>("C").map_err(|e| e.to_string())?;
            Ok((r, back.map(CharBytes::into_vec)))
        };
        let same = Some(b"AB   ".to_vec());
        assert_eq!(block(5, ":R := CASE WHEN :C = 'AB' THEN 1 ELSE 0 END;"), Ok((Some(1), same.clone())));
        assert_eq!(block(TEXT_BIND, ":R := CASE WHEN :C = 'AB' THEN 1 ELSE 0 END;"), Ok((Some(1), same.clone())));
        assert_eq!(block(TEXT_BIND, ":R := LENGTH(:C);"), Ok((Some(5), same.clone())));
        // Given a longer text, a CHAR of 5 characters raises no ORA-06502 but gives it back padded
        // to its buffer, 10 bytes of the client in JA16SJIS; one of 8191 characters pads it to the
        // 32767 bytes of PL/SQL, so LENGTH is no longer that of the text.
        assert_eq!(block(5, ":C := 'ABCDEFGH'; :R := 8;"), Ok((Some(8), Some(b"ABCDEFGH  ".to_vec()))));
        let padded = block(TEXT_BIND, ":C := 'ABCDEFGH'; :R := LENGTH(:C);").map(|(r, b)| (r, b.map(|b| b.len())));
        assert_eq!(padded, Ok((Some(32767), Some(16382))));
        // In SQL: 2500 bytes.
        let big = char_of(&[b'A'; 2500], 2500);
        let mut s = c.statement_bytes(b"SELECT LENGTH(:C) FROM DUAL").build().unwrap();
        let length = s.query_row_as::<i64>(&[&big as &dyn ToSql]).map_err(|e| e.to_string());
        assert_eq!(length, Ok(2500));
    }

    /// A host table of CHARF in a block, bound as SQLT_AFC with `value_sz` of the bytes of an element
    /// and `maxarr_len` of the elements (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.6
    /// GUID-F737A34F, 6.6.1 GUID-FD098D13; `Statement::bind_char_array_bytes`, T0387), measured on
    /// Oracle Database Free 23.26.4 with the AL32UTF8 database of tools/oracle-db.sh, as ledger
    /// T0384-afc.c does with raw OCI. In the character set of the database PL/SQL sees 4 bytes and a
    /// longer value ends with ORA-06502. With the client in JA16SJIS it sees 12 (4 times the 3 bytes
    /// of a character of AL32UTF8), and a longer value comes back cut to 4 bytes. In both a shorter
    /// value comes back padded to 4, and an element compares blank-padded (USQ051). A CHARF host variable
    /// (`Statement::bind_char_bytes`) does the same.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn a_charf_table_in_a_block_is_bound_by_its_bytes_guid_f737a34f() {
        let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
        let mut utf8 = Oracle::new(at.clone(), Some(23));
        utf8.connect("COBALTITE", "COBALTITE", None).unwrap();
        for (db, seen, same) in [(utf8, 4, true), (sjis(), 12, false)] {
            // Oracle shares the cursor of a block between sessions, with the size of each bind which the
            // session that parsed it gave PL/SQL: one of the other character set would get ORA-06502
            // "host bind array too small" for a table (measured, T0387), so the texts differ.
            let apart = if same { "" } else { "NULL;" };
            assert_eq!(db.charsets_differ(), !same);
            let c = db.connection().unwrap();
            // :T the table of 3 elements of 4 bytes, :L a number which the block gives back.
            let block = |body: &str| -> Result<(Option<i64>, Vec<Option<Vec<u8>>>), String> {
                let text = format!("BEGIN {body} {apart} END;").into_bytes();
                let mut s = c.statement_bytes(&text).build().map_err(|e| e.to_string())?;
                let values: [Option<&[u8]>; 3] = [Some(&b"AB  "[..]), Some(&b"CDEF"[..]), Some(&b"XY  "[..])];
                s.bind_char_array_bytes("T", &values, 4).map_err(|e| e.to_string())?;
                s.bind("L", &OracleType::Int64).map_err(|e| e.to_string())?;
                s.execute(&[]).map_err(|e| e.to_string())?;
                let l = s.bind_value::<_, Option<i64>>("L").map_err(|e| e.to_string())?;
                Ok((l, s.array_value_bytes("T").map_err(|e| e.to_string())?))
            };
            let elements = |e: &[&[u8; 4]]| e.iter().map(|e| Some(e.to_vec())).collect::<Vec<_>>();
            assert_eq!(block(":T(3) := 'Z'; :L := LENGTH(:T(3));"), Ok((Some(seen), elements(&[b"AB  ", b"CDEF", b"Z   "]))));
            assert_eq!(block(":L := LENGTH(:T(1));"), Ok((Some(4), elements(&[b"AB  ", b"CDEF", b"XY  "]))));
            assert_eq!(block(":L := CASE WHEN :T(1) = 'AB' THEN 1 ELSE 0 END;"), Ok((Some(1), elements(&[b"AB  ", b"CDEF", b"XY  "]))));
            let longer = block(":T(3) := 'ABCDEF'; :L := 0;");
            if same {
                assert!(longer.as_ref().is_err_and(|e| e.contains("ORA-06502")), "{longer:?}");
            } else {
                // A block which only gives an element a value has the table as OUT: the others come
                // back NULL (ODPI-C gives OCI's ORA-01405 of them as NULL; T0008).
                assert_eq!(longer, Ok((Some(0), vec![None, None, Some(b"ABCD".to_vec())])));
            }
            // A CHARF host variable alike (`Statement::bind_char_bytes`).
            let scalar = |body: &str| -> Result<(Option<i64>, Option<Vec<u8>>), String> {
                let text = format!("BEGIN {body} {apart} END;").into_bytes();
                let mut s = c.statement_bytes(&text).build().map_err(|e| e.to_string())?;
                s.bind_char_bytes("C", Some(&b"AB  "[..]), 4).map_err(|e| e.to_string())?;
                s.bind("L", &OracleType::Int64).map_err(|e| e.to_string())?;
                s.execute(&[]).map_err(|e| e.to_string())?;
                let l = s.bind_value::<_, Option<i64>>("L").map_err(|e| e.to_string())?;
                Ok((l, s.bind_value::<_, Option<CharBytes>>("C").map_err(|e| e.to_string())?.map(CharBytes::into_vec)))
            };
            assert_eq!(scalar(":C := 'Q'; :L := LENGTH(:C);"), Ok((Some(seen), Some(b"Q   ".to_vec()))));
            assert_eq!(scalar(":L := CASE WHEN :C = 'AB' THEN 1 ELSE 0 END;"), Ok((Some(1), Some(b"AB  ".to_vec()))));
            let longer = scalar(":C := 'ABCDEF'; :L := 0;");
            if same {
                assert!(longer.as_ref().is_err_and(|e| e.contains("ORA-06502")), "{longer:?}");
            } else {
                assert_eq!(longer, Ok((Some(0), Some(b"ABCD".to_vec()))));
            }
        }
        // A text first parsed by a session in JA16SJIS, then executed by one in AL32UTF8: the table,
        // bound by 4 bytes, gets ORA-06502 "host bind array too small" for a shorter value, as the
        // cursor keeps the size which the first session gave PL/SQL (12 bytes). The value is no
        // longer than the element, yet it is the ORA-06502 of USQ051 (`usq051_after`).
        let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let text = format!("BEGIN :T(1) := 'Z'; /* T0387 {unique} */ END;").into_bytes();
        let run = |db: &Oracle| -> Result<(), String> {
            let c = db.connection().unwrap();
            let mut s = c.statement_bytes(&text).build().map_err(|e| e.to_string())?;
            s.bind_char_array_bytes("T", &[Some(&b"AB  "[..]), Some(&b"CDEF"[..])], 4).map_err(|e| e.to_string())?;
            s.execute(&[]).map_err(|e| e.to_string())
        };
        assert_eq!(run(&sjis()), Ok(()));
        let mut utf8 = Oracle::new(at, Some(23));
        utf8.connect("COBALTITE", "COBALTITE", None).unwrap();
        let shared = run(&utf8);
        assert!(shared.as_ref().is_err_and(|e| e.contains("ORA-06502") && e.contains("host bind array too small")), "{shared:?}");
    }

    /// Bind variables, the text of statements, the names of columns and the messages of errors
    /// are bytes of JA16SJIS: X'8790' of the NEC row 13 reaches the database as it is,
    /// which converts it to U+2252, and that comes back as X'81E0'.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn texts_go_as_bytes_guid_372a5104() {
        let mut db = sjis();
        assert!(db.carries_bytes());
        let mut binds = [Bind { value: None, kind: BindKind::Text, declared: 0 }, text(Chars([sjis_of("\u{3042}").0, NEC_8790.to_vec()].concat()))];
        db.execute(&sjis_of("BEGIN :1 := ASCIISTR(:2) || '\u{3044}'; END;"), &mut binds).unwrap();
        assert_eq!(binds[0].value, Some(sjis_of("\\3042\\2252\u{3044}")));
        let mut binds = [Bind { value: None, kind: BindKind::Text, declared: 0 }];
        db.execute(&sjis_of("BEGIN :1 := UNISTR('\\2252\\3042'); END;"), &mut binds).unwrap();
        assert_eq!(binds[0].value, Some(sjis_of("\u{2252}\u{3042}")));
        let e = db.execute(&sjis_of("BEGIN RAISE_APPLICATION_ERROR(-20001, UNISTR('\\3042')); END;"), &mut []).unwrap_err();
        assert!(matches!(&e, Failed::Database { code: 20001, message, .. } if message.0.starts_with(&sjis_of("ORA-20001: \u{3042}").0)), "{e:?}");
        let described = db.describe(&sjis_of("SELECT 1 AS \"\u{3042}\" FROM DUAL")).unwrap();
        assert_eq!(described[0].name, sjis_of("\u{3042}"));
        db.open("C1", &sjis_of("SELECT TO_CHAR(UNISTR('\\3042')), :1 FROM DUAL"), &[text(Chars(NEC_8790.to_vec()))], 0, false, &[], &[], &[]).unwrap();
        let rows = super::super::database::all_rows(db.fetch("C1", 1, &[])).unwrap();
        // The cells of CHAR data are the bytes of JA16SJIS too (T0271 S2b).
        assert!(matches!(&rows[0][0], Cell::Value(Value::Chars(c)) if *c == sjis_of("\u{3042}")), "{:?}", rows[0]);
        assert!(matches!(&rows[0][1], Cell::Value(Value::Chars(c)) if *c == sjis_of("\u{2252}")), "{:?}", rows[0]);
        db.disconnect().unwrap();
    }

    /// A national text, of a PIC N host variable, goes as an NVARCHAR2, which the database
    /// converts to its national character set, with CHARSET_PICN=NCHAR_CHARSET, the default (Pro*COBOL
    /// Developer's Guide 26, 14.8.5; Programmer's Guide 12.2, 4.9.6.2 on 4-34): with the connection
    /// in JA16SJIS, é, which JA16SJIS does not have, and U+1F600 reach the database as they are, and
    /// what a block gives back to it comes back as its AL16UTF16. Half of a surrogate pair alone is
    /// refused.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn pic_n_goes_as_nvarchar2_14_8_5() {
        let mut db = sjis();
        let national = |t: &str| Bind { value: Some(national_chars(t)), kind: BindKind::National, declared: 0 };
        let mut binds = [Bind { value: None, kind: BindKind::Text, declared: 0 }, national("\u{3042}\u{E9}\u{1F600}")];
        db.execute(&Chars::from("BEGIN :1 := ASCIISTR(:2); :2 := UNISTR('\\00E9\\D83D\\DE00x'); END;"), &mut binds).unwrap();
        assert_eq!(binds[0].value, Some(Chars::from("\\3042\\00E9\\D83D\\DE00")));
        assert_eq!(binds[1], national("\u{E9}\u{1F600}x"));
        db.open("C2", &Chars::from("SELECT ASCIISTR(:1), DUMP(:2, 1016) FROM DUAL"), &[national("\u{E9}"), national("\u{E9}")], 0, false, &[], &[], &[]).unwrap();
        let rows = super::super::database::all_rows(db.fetch("C2", 1, &[])).unwrap();
        db.close("C2").unwrap();
        assert!(matches!(&rows[0][0], Cell::Value(Value::Chars(c)) if c.ascii() == Some("\\00E9")), "{:?}", rows[0]);
        // Typ=1 is NVARCHAR2 too; the national character set of the database of the tests is AL16UTF16.
        assert!(matches!(&rows[0][1], Cell::Value(Value::Chars(c)) if c.ascii().is_some_and(|t| t.starts_with("Typ=1 Len=2 CharacterSet=AL16UTF16: 0,e9"))), "{:?}", rows[0]);
        let e = db.execute(&Chars::from("BEGIN NULL; END;"), &mut [Bind { value: Some(Chars(vec![0xD8, 0x3D])), kind: BindKind::National, declared: 0 }]).unwrap_err();
        assert!(matches!(&e, Failed::Refused(why) if why.contains("half of a surrogate pair alone")), "{e:?}");
        db.disconnect().unwrap();
    }

    /// A column which goes into PIC N is fetched in the national character set (CHARSET_PICN=
    /// NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5; Programmer's Guide 12.2, 4.9.6.2 on
    /// 4-34): é of a VARCHAR2 comes whole, while in JA16SJIS, the set of NLS_LANG, Oracle makes it
    /// `e`; U+1F600 likewise, which JA16SJIS has as X'8148'. A DATE and a CHAR are texts too; a
    /// NUMBER stays a number.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn pic_n_is_fetched_in_the_national_character_set_14_8_5() {
        let mut db = sjis();
        let text = "SELECT TO_CHAR(UNISTR('\\00E9\\D83D\\DE00')), TO_CHAR(UNISTR('\\00E9')), CAST('AB' AS CHAR(3)), DATE '2026-12-23', 12 FROM DUAL";
        db.open("C4", &Chars::utf8(text), &[], 0, false, &[], &[true, false, true, true, true], &[]).unwrap();
        let rows = super::super::database::all_rows(db.fetch("C4", 1, &[])).unwrap();
        db.close("C4").unwrap();
        assert!(matches!(&rows[0][0], Cell::Value(Value::Text(t)) if t == "\u{E9}\u{1F600}"), "{:?}", rows[0]);
        assert!(matches!(&rows[0][1], Cell::Value(Value::Chars(c)) if c.0 == b"e"), "{:?}", rows[0]);
        assert!(matches!(&rows[0][2], Cell::Value(Value::Text(t)) if t == "AB "), "{:?}", rows[0]);
        assert!(matches!(&rows[0][3], Cell::Value(Value::Text(_))), "{:?}", rows[0]);
        assert!(matches!(&rows[0][4], Cell::Value(Value::Number(_))), "{:?}", rows[0]);
        db.disconnect().unwrap();
    }

    /// A RAW column which goes into a RAW host variable comes as its bytes, with no conversion;
    /// into another one as hexadecimal characters (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on
    /// 4-31, note 3; 23, 4.1.2.15). A RAW bind variable goes as a RAW: DUMP tells type 23.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn raw_columns_into_raw_host_variables_are_bytes_table_4_9() {
        let mut db = sjis();
        let raw = Bind { value: Some(Chars::from("01FF")), kind: BindKind::Raw, declared: 0 };
        db.open("C5", &Chars::from("SELECT HEXTORAW('01FF'), HEXTORAW('01FF'), DUMP(:1) FROM DUAL"), &[raw], 0, false, &[], &[], &[true, false, false]).unwrap();
        let rows = super::super::database::all_rows(db.fetch("C5", 1, &[])).unwrap();
        db.close("C5").unwrap();
        assert!(matches!(&rows[0][0], Cell::Value(Value::Bytes(b)) if b == &[0x01, 0xFF]), "{:?}", rows[0]);
        assert!(matches!(&rows[0][1], Cell::Value(Value::Chars(c)) if c.0 == b"01FF"), "{:?}", rows[0]);
        assert!(matches!(&rows[0][2], Cell::Value(Value::Chars(c)) if c.0 == b"Typ=23 Len=2: 1,255"), "{:?}", rows[0]);
        db.disconnect().unwrap();
    }

    /// T0526: what a RAW bind variable of a block of PL/SQL gets back (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on
    /// 4-31; the size of a bind is the program's, OCI Programmer's Guide 19c, GUID-2A4C92CD). `bind_one` binds it with
    /// 32767 bytes, so a value of up to them comes back whole, a longer one than was sent too, and NULL. A bind of
    /// just the 4 bytes of the host variable gives ORA-06502 for 5 (Oracle Database Free 23.26.4), which contradicts
    /// "PL/SQL does not raise an exception" (Programmer's Guide 26, 6.1.3.2), so the runtime does not use that size.
    ///
    /// The second part has what a block reads back of a longer value than the host variable has, which it gives the
    /// bind variable and then replaces by one which fits, with a bind of the size of the item and with that of the
    /// runtime, for a RAW and a text: with the bind of the runtime the block reads all its bytes. With a bind of fewer bytes it is
    /// ORA-06502 for a RAW, and for a text where NLS_LANG is the set of the database; with NLS_LANG in JA16SJIS PL/SQL
    /// has more room for the text (USQ056) and reads one byte more. Pro*COBOL does not raise it (Release Notes 12.1, "Bugs Fixed in
    /// Pro*COBOL Release 12.1", 9905110), so the binds are larger than the item (`a_longer_value_read_back_in_a_block_6_1_3_2`).
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn a_raw_bind_of_a_block_t0526() {
        let mut db = sjis();
        {
            let c = db.connection().unwrap();
            for (size, gives) in [(4, "3132"), (4, "31323334"), (4, "3132333435"), (32767, "3132333435")] {
                let mut statement = c.statement(&format!("BEGIN :1 := HEXTORAW('{gives}'); END;")).build().unwrap();
                statement.bind(1, &OracleType::Raw(size)).unwrap();
                let done = statement.execute(&[]);
                if size == 4 && gives.len() == 10 {
                    assert!(done.as_ref().is_err_and(|e| e.to_string().contains("ORA-06502")), "RAW({size}) := {gives}: {done:?}");
                    continue;
                }
                done.unwrap();
                let got: Option<Vec<u8>> = statement.bind_value(1).unwrap();
                assert_eq!(got.map(|b| b.iter().map(|b| format!("{b:02X}")).collect::<String>()).as_deref(), Some(gives), "RAW({size})");
            }
        }
        let mut utf8 = Oracle::new(std::env::var("COBALTITE_ORACLE").unwrap(), Some(23));
        utf8.connect("COBALTITE", "COBALTITE", None).unwrap();
        for (db, same) in [(&db, false), (&utf8, true)] {
            let c = db.connection().unwrap();
            let raws = "BEGIN :1 := HEXTORAW('3132333435'); :2 := UTL_RAW.LENGTH(:1); :1 := HEXTORAW('31323334'); END;";
            // One byte more than the bind of 4 characters has: 4 bytes each in AL32UTF8, 2 in JA16SJIS.
            let n = if same { 17 } else { 9 };
            let texts = &format!("BEGIN :1 := RPAD('a', {n}, 'b'); :2 := LENGTHB(:1); :1 := 'abcd'; END;");
            for (block, size, whole) in [
                (raws, OracleType::Raw(4), false),
                (raws, OracleType::Raw(32767), true),
                (texts, OracleType::Varchar2(4), !same),
                (texts, OracleType::Varchar2(TEXT_BIND), true),
            ] {
                // Texts of their own, as Oracle shares the cursor of a block, with the sizes of its binds, between sessions (T0387).
                let block = block.replace("BEGIN", if same { "BEGIN" } else { "BEGIN NULL;" });
                let mut statement = c.statement(&block).build().unwrap();
                statement.bind(1, &size).unwrap();
                statement.bind(2, &OracleType::Number(0, 0)).unwrap();
                let done = statement.execute(&[]);
                if whole {
                    done.unwrap();
                    assert_eq!(statement.bind_value::<_, Option<i64>>(2).unwrap(), Some(if block.contains("RAW") { 5 } else { n }), "{size:?} {same}");
                } else {
                    assert!(done.as_ref().is_err_and(|e| e.to_string().contains("ORA-06502")), "{size:?} {same}: {done:?}");
                }
            }
        }
        for (kind, block) in [
            (BindKind::Raw, "BEGIN :1 := HEXTORAW('3132333435'); :2 := UTL_RAW.LENGTH(:1); :1 := HEXTORAW('31323334'); END;"),
            (BindKind::Text, "BEGIN :1 := '12345'; :2 := LENGTHB(:1); :1 := '31323334'; END;"),
        ] {
            let mut binds = [Bind { value: Some(Chars::from("31323334")), kind, declared: 4 }, Bind { value: None, kind: BindKind::Number, declared: 0 }];
            db.execute(&Chars::from(block), &mut binds).unwrap_or_else(|e| panic!("{block}: {e:?}"));
            assert_eq!(binds.map(|b| b.value.and_then(|c| c.ascii().map(String::from))), [Some("31323334".to_string()), Some("5".to_string())], "{block}");
        }
        let raw = |hex: Option<String>| Bind { value: hex.map(|h| Chars::from(h.as_str())), kind: BindKind::Raw, declared: 0 };
        let long = "61".repeat(32767);
        for (sent, block, expected) in [
            (Some("0102ABFF".to_string()), "BEGIN :1 := UTL_RAW.REVERSE(:1); END;", Some("FFAB0201".to_string())),
            (Some("01".to_string()), "BEGIN :1 := HEXTORAW('82A0FF00'); END;", Some("82A0FF00".to_string())),
            (None, "BEGIN :1 := UTL_RAW.COPIES(HEXTORAW('61'), 32767); END;", Some(long.clone())),
            (Some(long.clone()), "BEGIN IF UTL_RAW.LENGTH(:1) = 32767 THEN :1 := HEXTORAW('00'); END IF; END;", Some("00".to_string())),
            (Some("01".to_string()), "BEGIN :1 := NULL; END;", None),
            (Some("0102".to_string()), "BEGIN IF :1 IS NULL THEN NULL; END IF; END;", Some("0102".to_string())),
        ] {
            let mut binds = [raw(sent)];
            db.execute(&Chars::from(block), &mut binds).unwrap_or_else(|e| panic!("{block}: {e:?}"));
            assert_eq!(binds[0].value.as_ref().and_then(|c| c.ascii().map(String::from)), expected, "{block}");
        }
        db.disconnect().unwrap();
    }

    /// A character which JA16SJIS does not have, of the private use planes 15 and 16, an emoji,
    /// or Thai of the BMP, goes to its replacement character X'8148' (Globalization Support Guide
    /// 19, GUID-372A5104: the database converts to the set of the client), measured on Oracle AI
    /// Database 26ai Free 23.26.4 both by UTL_I18N.STRING_TO_RAW and by the connection in
    /// JA16SJIS, and that is what Cobaltite's table gives (docs/evidence/sql.md, T0289).
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104() {
        let mut db = sjis();
        let cases = [("\\DBC0\\DC41", "\u{100041}"), ("\\DB80\\DC00", "\u{F0000}"), ("\\D83D\\DE00", "\u{1F600}"), ("\\0E01", "\u{0E01}"), ("\\3042", "\u{3042}")];
        for (unistr, ch) in cases {
            let text = format!("SELECT RAWTOHEX(UTL_I18N.STRING_TO_RAW(UNISTR('{unistr}'), 'JA16SJIS')), TO_CHAR(UNISTR('{unistr}')) FROM DUAL");
            db.open("C3", &Chars::utf8(&text), &[], 0, false, &[], &[], &[]).unwrap();
            let rows = super::super::database::all_rows(db.fetch("C3", 1, &[])).unwrap();
            db.close("C3").unwrap();
            let ours = Charset::ShiftJis { tilde: false }.encode(ch).unwrap();
            let hex: String = ours.iter().map(|b| format!("{b:02X}")).collect();
            assert!(matches!(&rows[0][0], Cell::Value(Value::Chars(c)) if c.0 == hex.as_bytes()), "{unistr}: {:?}", rows[0]);
            assert!(matches!(&rows[0][1], Cell::Value(Value::Chars(c)) if c.0 == ours), "{unistr}: {:?}", rows[0]);
            assert_eq!(ours == b"\x81\x48", ch != "\u{3042}", "{unistr}");
        }
        db.disconnect().unwrap();
    }

    /// A CLOB through its locator in JA16SJIS; and the same text of a query with and without
    /// locators of LOBs, which the statement cache of ODPI-C would give the same statement, which
    /// the server answers with ORA-03106 (measured on Oracle Database Free 23.26.4).
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn clobs_and_the_statement_cache() {
        let mut db = sjis();
        db.lob(LobOp::CreateTemporary(1, LobKind::Clob)).unwrap();
        db.lob(LobOp::Write { handle: 1, at: None, data: LobData::Chars(Chars([sjis_of("\u{3042}").0, NEC_8790.to_vec(), b"A".to_vec()].concat())) }).unwrap();
        assert!(matches!(db.lob(LobOp::Length(1)).unwrap(), LobDone::Count(3)));
        match db.lob(LobOp::Read { handle: 1, at: 1, amount: 10 }).unwrap() {
            LobDone::Data(LobData::Chars(t)) => assert_eq!(t, sjis_of("\u{3042}\u{2252}A")),
            _ => panic!("no text"),
        }
        let query = Chars::utf8("SELECT TO_CLOB(UNISTR('\\3042')) FROM DUAL");
        for locators in [false, true, false] {
            db.open("C2", &query, &[], 0, false, &[locators], &[], &[]).unwrap();
            let into = [locators.then(|| LobInto { handles: vec![2], kind: LobKind::Clob })];
            let rows = super::super::database::all_rows(db.fetch("C2", 1, &into)).unwrap();
            match locators {
                true => assert!(matches!(&rows[0][0], Cell::Value(Value::Text(t)) if t.is_empty()), "{locators}: {:?}", rows[0]),
                false => assert!(matches!(&rows[0][0], Cell::Value(Value::Chars(c)) if *c == sjis_of("\u{3042}")), "{locators}: {:?}", rows[0]),
            }
            db.close("C2").unwrap();
        }
        match db.lob(LobOp::Read { handle: 2, at: 1, amount: 10 }).unwrap() {
            LobDone::Data(LobData::Chars(t)) => assert_eq!(t, sjis_of("\u{3042}")),
            _ => panic!("no text"),
        }
        db.disconnect().unwrap();
    }
}

#[cfg(test)]
mod sized_binds {
    use super::*;

    /// T0551: a text bind is sized to its value, as the OCI Programmer's Guide 19c leaves the size of a
    /// bind to the program (GUID-2A4C92CD): 8191 characters where its bytes fit them, else the most
    /// within the 32767 bytes of a buffer of ODPI-C which is not dynamic, else as many as its bytes need
    /// (a dynamic buffer). Java has the same numbers (`CobolDatabase.textChars`, crates/cobaltite-java
    /// tests/sql.rs `a_text_bind_where_nls_lang_is_another_set_guid_2a4c92cd`); what Oracle does with
    /// them, cli tests/oracle.rs `a_text_bind_sized_to_its_value_guid_2a4c92cd`.
    #[test]
    fn a_text_bind_is_sized_to_its_value_guid_2a4c92cd() {
        let sized: Vec<u32> = [(8191, 1), (8192, 1), (32767, 1), (32768, 1), (32764, 4), (32765, 4), (16383, 2), (32767, 2), (24574, 3), (32767, 3), (40000, 1), (0, 4)]
            .iter()
            .map(|&(bytes, widest)| text_chars(bytes, widest))
            .collect();
        assert_eq!(sized, [8191, 32767, 32767, 32768, 8191, 8192, 16383, 16384, 10922, 10923, 40000, 8191]);
    }

    /// T0571: in a block of PL/SQL or CALL a text bind has the declared length of its host variable
    /// (Pro*COBOL Programmer's Guide 10.2, VARCHAR2 on 4-8) where that is more than its value, but not more than the
    /// 32767 bytes of a buffer which is not dynamic, so that a short value is never a LONG. Those are bytes, "the number of
    /// bytes specified for the output host variable" (Pro*COBOL Developer's Guide 26, 4.1.2.20; T0908). Java has
    /// the same numbers (`CobolDatabase.givenBytes`, crates/cobaltite-java tests/sql.rs
    /// `a_text_bind_where_nls_lang_is_another_set_guid_2a4c92cd`).
    #[test]
    fn a_text_bind_of_a_block_has_the_declared_length_4_8() {
        let sized: Vec<u32> = [(1, 100, 1), (1, 8191, 1), (1, 8192, 1), (1, 40000, 1), (40000, 40000, 1), (1, 16382, 2), (1, 16383, 2), (1, 40000, 2), (32767, 40000, 2), (1, 40000, 3), (1, 32764, 4), (1, 32765, 4), (32767, 0, 4), (40000, 0, 4), (9000, 0, 1)]
            .iter()
            .map(|&(value, declared, widest)| given_bytes(&Bind { value: Some(Chars(vec![b'a'; value])), kind: BindKind::Text, declared }, widest))
            .collect();
        assert_eq!(sized, [8191, 8191, 32767, 32767, 40000, 16382, 32767, 32767, 32767, 32767, 32764, 32767, 32767, 40000, 32767]);
        assert_eq!(given_bytes(&Bind { value: None, kind: BindKind::Text, declared: 9000 }, 1), 32767);
    }

    /// T0569: the elements of a host table in a block (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13) are bound by
    /// the longest of them and by their declared length (VARCHAR2 on 4-8), as the size of a bind is the program's
    /// (OCI Programmer's Guide 19c, GUID-2A4C92CD): 8000 characters (2000 for CHAR) where they fit, else
    /// 32767 bytes, the most of a VARCHAR2 of PL/SQL; a longer element is refused, by its place. Java has the
    /// same numbers (`CobolDatabase.tableBytes`, crates/cobaltite-java tests/sql.rs
    /// `a_text_bind_where_nls_lang_is_another_set_guid_2a4c92cd`); at a database, cli tests/oracle.rs
    /// `an_element_of_a_host_table_sized_to_it_t0569`.
    #[test]
    fn an_element_of_a_host_table_is_sized_to_the_longest_t0569() {
        let size = |kind, bytes: usize, declared, widest| table_size(kind, &[None, Some(Chars(vec![b'a'; bytes])), Some(Chars(vec![b'b']))], declared, widest);
        let sized: Vec<u32> = [(8000, 0, 1), (8001, 0, 1), (1, 8000, 1), (1, 8001, 1), (1, 40000, 1), (16000, 0, 2), (16001, 0, 2), (32766, 0, 2), (24001, 0, 3), (32000, 0, 4), (32001, 0, 4), (1, 40000, 4), (32767, 0, 2), (32767, 0, 4)]
            .iter()
            .map(|&(bytes, declared, widest)| size(TableKind::Varchar2, bytes, declared, widest).unwrap())
            .collect();
        assert_eq!(sized, [8000, 32767, 8000, 32767, 32767, 16000, 32767, 32767, 32767, 32000, 32767, 32767, 32767, 32767]);
        assert_eq!(size(TableKind::Varchar2, 32768, 0, 2), Err((1, 32768, 32767)));
        assert_eq!(size(TableKind::Varchar2, 32768, 0, 4), Err((1, 32768, 32767)));
        assert_eq!([size(TableKind::Char, 2000, 0, 1), size(TableKind::Char, 2001, 0, 1), size(TableKind::Number, 3, 0, 1)], [Ok(2000), Ok(32767), Ok(0)]);
        assert_eq!([size(TableKind::Charf(32767), 1, 0, 4), size(TableKind::Charf(32768), 1, 0, 4)], [Ok(32767), Err((0, 32768, 32767))]);
    }

    /// T0656: the elements of a host table of RAW (Pro*COBOL Programmer's Guide 10.2, 6-11, Table 6-1), which are two hexadecimal
    /// characters for each byte here, are bound with the most of a RAW of PL/SQL (PL/SQL Language Reference 19, Table 3-1), whatever
    /// NLS_LANG is; a longer one is refused by its place, as in Java (`CobolDatabase.longRawElement`, the same text in
    /// crates/cobaltite-java tests/sql.rs `raw_route_host_tables_of_blocks_t0358`).
    #[test]
    fn an_element_of_a_raw_host_table_t0656() {
        let size = |bytes: usize, widest| table_size(TableKind::Raw, &[None, Some(Chars(b"61".repeat(bytes)))], 0, widest);
        assert_eq!([size(0, 1), size(4, 4), size(32767, 4), size(32768, 4)], [Ok(32767), Ok(32767), Ok(32767), Err((1, 32768, 32767))]);
        assert_eq!(
            long_element(TableKind::Raw, 2, 1, 32768, 32767),
            "not supported with a database yet: the element 1 of the host table of the bind variable 2 of a block of PL/SQL has 32768 bytes, more than the 32767 of a \
             RAW of PL/SQL (PL/SQL Language Reference 19, Table 3-1)"
        );
    }
}
