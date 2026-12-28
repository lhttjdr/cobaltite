//! Part of `options.rs`: the options of OpenESQL of Micro Focus (docs/execution/semantic-rules.md).

#[allow(unused_imports)]
use super::*;

/// What the options of the SQL directive of Micro Focus (OpenESQL) change in what a program gets, from
/// their pages in Visual COBOL 11.0 (HRDBRHSQLO03 and those after it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OpenEsqlOptions {
    /// CHECKSINGLETON (`Some(true)`) or NOCHECKSINGLETON: what a SELECT INTO with more than one row
    /// gives (HRDBRHSQLO0B). `None`: neither, the default.
    pub check_singleton: Option<bool>,
    /// ANSI92ENTRY (HRDBRHSQLO05).
    pub ansi92_entry: bool,
    /// CLOSE_ON_COMMIT=YES, the default: COMMIT closes the cursors which are not WITH HOLD (GUID-A6D23CA1).
    pub close_on_commit: bool,
    /// CLOSE_ON_ROLLBACK=YES, the default: ROLLBACK closes all cursors (GUID-773F494B).
    pub close_on_rollback: bool,
    /// CHECKDUPCURSOR: OPEN of an open cursor gives -19516 and 24000; NOCHECKDUPCURSOR, the default,
    /// closes it and opens it again (HRDBRHSQLO0A).
    pub check_dup_cursor: bool,
    /// ALLOWNULLCHAR: a PIC X host variable is sent whole; NOALLOWNULLCHAR, the default, cuts it at
    /// its first NUL (HRDBRHSQLO04).
    pub allow_null_char: bool,
    /// CURSORCASE: the names of cursors are told apart by case; NOCURSORCASE, the default, does not
    /// (HRDBRHSQLO0F).
    pub cursor_case: bool,
    /// PICXBINDING (GUID-B62C5427, ski1742952487030 of Visual COBOL 12.0): the spaces at the end of what a PIC X
    /// host variable sends to a database through ODBC, and its length; the answers do not tell them apart, but
    /// ALLOWNULLCHAR goes only with DEFAULT.
    #[serde(default)]
    pub picx_binding: PicxBinding,
    /// BEHAVIOR=ANSI: a cursor which is neither FOR UPDATE nor FOR READ ONLY is updatable; with OPTIMIZED and
    /// MAINFRAME, the default, it is read only (HRDBRHSQLO08, GUID-F656FCDD, GUID-0B03FC41).
    pub ansi_behavior: bool,
    /// BEHAVIOR=UNOPTIMIZED: CLOSE_ON_COMMIT and CLOSE_ON_ROLLBACK are ignored and the cursors stay open after
    /// COMMIT and ROLLBACK (GUID-A6D23CA1, GUID-773F494B); a cursor which is not declared read only is updatable
    /// and scrolls (HRDBRHSQLO08, GUID-643BE97C).
    pub unoptimized: bool,
    /// AUTOCOMMIT, also set by ESQLVERSION=2.0: each statement is committed after it (HRDBRHSQLO06,
    /// HRDBRHSQLO0K).
    pub autocommit: bool,
    /// TRANSACTION=AUTO: the same for the statements of an OpenESQL connection (GUID-89019343).
    pub transaction_auto: bool,
    /// ESQLVERSION=2.0 was given, which set AUTOCOMMIT and CURSORCASE (HRDBRHSQLO0K).
    pub esql_version_2: bool,
    /// BEHAVIOR and TARGETDB are given, after which the primitive directives may come (RHDBRHSQLO09F008).
    pub behavior_given: bool,
    pub target_given: bool,
    /// TARGETDB is DB2 or ORACLE (MSSQLSERVER is refused), which BEHAVIOR needs before it (COBES0201, GUID-34A47026).
    #[serde(default)]
    pub target_allows_behavior: bool,
    /// TARGETDB=ORACLE, with which UPD_CURSOR=DYNAMIC is an error (COBES0208, GUID-BE5DA735).
    #[serde(default)]
    pub target_oracle: bool,
    /// TARGETDB=POSTGRESQL, with which no page gives a statement prefix for DIALECT=NONE (ogr1742952786371,
    /// pul1742952785439 of Enterprise Developer 12.0).
    #[serde(default)]
    pub target_postgresql: bool,
    /// UPD_CURSOR=DYNAMIC, as long as BEHAVIOR has not set the primitive directives again.
    #[serde(default)]
    pub upd_cursor_dynamic: bool,
    /// DEF_CURSOR=UPD (`Some(true)`) or RO, instead of what BEHAVIOR has (BKDBDBESQL08F001).
    pub def_cursor_updates: Option<bool>,
    /// Whether the database cursor of RO_CURSOR and UPD_CURSOR scrolls, instead of what BEHAVIOR has:
    /// FORWARD for read only cursors, KEYSET or DYNAMIC for updatable ones (BKDBDBESQL08F004,
    /// BKDBDBESQL08F006).
    pub ro_cursor_scrolls: Option<bool>,
    pub upd_cursor_scrolls: Option<bool>,
    /// The type of database cursor which RO_CURSOR and UPD_CURSOR name, "standard ODBC types"
    /// (BKDBDBESQL08F004, BKDBDBESQL08F006), which a database through ODBC asks the driver for; `None`
    /// is what the tables of BEHAVIOR have (HRDBRHSQLO08).
    #[serde(default)]
    pub ro_cursor_type: Option<CursorType>,
    #[serde(default)]
    pub upd_cursor_type: Option<CursorType>,
    /// UPD_CONCURRENCY, "standard ODBC types" (BKDBDBESQL08F005); `None` is LOCK, the default in both tables
    /// of BEHAVIOR (HRDBRHSQLO08).
    #[serde(default)]
    pub upd_concurrency: Option<Concurrency>,
    /// DATE and DATEDELIM: how a date of the database is put into a PIC X host variable, and, with
    /// DETECTDATE, found in one which is sent (GUID-33CA5D04, GUID-E47A78EC).
    pub date: DateFormat,
    pub date_delimiter: Option<char>,
    /// TIME and TIMEDELIM, as DATE and DATEDELIM (GUID-CEFF4D8D, GUID-B051F24F).
    pub time: TimeFormat,
    pub time_delimiter: Option<char>,
    /// TSTAMPSEP: between the date and the time of a timestamp; a space by default (GUID-297498B4).
    pub timestamp_separator: char,
    /// DETECTDATE, CLIENT or PICX: a date, a time or a timestamp in a PIC X host variable which is sent is
    /// sent as ISO 8601 has it (HRDBRHSQLO0J).
    pub detect_date: bool,
    /// DETECTDATE=SERVER: as CLIENT, but only for the parameters which the database has for a date, a time or a timestamp, for which
    /// OpenESQL "Issues SQLDescribeParam calls to the DBMS" (xcz1742952523748 of Visual COBOL 12.0). With it `detect_date` is set.
    #[serde(default)]
    pub detect_by_server: bool,
    /// TESTSQLSTATE: WHENEVER goes by the class of SQLSTATE, not by SQLCODE (GUID-299C4668).
    pub test_sqlstate: bool,
    /// PICXBINARY: a PIC X host variable gets the bytes of a binary column as they are (GUID-4C913416).
    pub picx_binary: bool,
    /// GEN-HV-FROM-GROUP: a group of groups after INTO of FETCH or a singleton SELECT is its elementary items
    /// (GUID-244188B3).
    pub gen_hv_from_group: bool,
    /// INIT: the connection at the start of the program, with DB and PASS ([`SqlLogin`]) (ibk1742952485065 of Visual
    /// COBOL 12.0, HRDBRHSQLO0P). INIT=PROT and INIT=P make "exit handling code only", which rolls back when the program
    /// ends abnormally, as a run here does anyway.
    #[serde(default)]
    pub init: bool,
    /// GEN-SQLCA: the program has the SQLCA of EXEC SQL INCLUDE SQLCA without the statement (GUID-F3AFCCF2),
    /// if it declares none of SQLCA, SQLCODE and SQLSTATE itself.
    pub gen_sqlca: bool,
    /// What DESCRIBE puts as the SQLTYPE of a date, a time and a timestamp: `Some(true)` the types of
    /// characters, by DESCRIBEDTCHAR or BEHAVIOR=OPTIMIZED or MAINFRAME given, `Some(false)` the records, by
    /// DESCRIBEDTREC or another BEHAVIOR given (GUID-158F8CE2, GUID-D9FDAD96, HRDBRHESQL0C); `None` when neither
    /// is given, where the pages disagree (USQ075).
    #[serde(default)]
    pub describe_dt_char: Option<bool>,
    /// DESCRIBEDTCHAR or DESCRIBEDTREC was given, which BEHAVIOR then does not change.
    #[serde(default)]
    pub describe_dt_given: bool,
    /// DESCRIBEVARCHAR49: DESCRIBE puts the SQLTYPE of a VARCHAR host variable with level 49 items for a
    /// VARCHAR column; DESCRIBEVARCHARPICX, the default, that of PIC X (GUID-AE7E4012, GUID-56744C9F).
    #[serde(default)]
    pub describe_varchar49: bool,
}

/// A type of database cursor of OpenESQL, of RO_CURSOR and UPD_CURSOR (BKDBDBESQL08F004, BKDBDBESQL08F006) and of
/// DECLARE CURSOR (vrs1742952484075 of Visual COBOL 12.0): SCROLL is "a scroll option, other than FORWARD, that is
/// supported by the driver"; FF and IC_FH of SQL Server only go forward.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CursorType {
    Scroll,
    Forward,
    Dynamic,
    Keyset,
    Static,
    FastForward,
    Firehose,
}

/// The type of a value of RO_CURSOR or UPD_CURSOR, which the caller has matched.
pub(crate) fn cursor_type(value: &str) -> CursorType {
    match value {
        "SCROLL" => CursorType::Scroll,
        "DYNAMIC" => CursorType::Dynamic,
        "KEYSET" => CursorType::Keyset,
        "STATIC" => CursorType::Static,
        "FF" => CursorType::FastForward,
        "IC_FH" => CursorType::Firehose,
        _ => CursorType::Forward,
    }
}

impl CursorType {
    /// Whether the database cursor scrolls.
    pub fn scrolls(self) -> bool {
        matches!(self, CursorType::Scroll | CursorType::Dynamic | CursorType::Keyset | CursorType::Static)
    }
}

/// A concurrency of OpenESQL, of UPD_CONCURRENCY (BKDBDBESQL08F005) and of DECLARE CURSOR (vrs1742952484075 of
/// Visual COBOL 12.0): OPTIMISTIC "selects an optimistic concurrency mode (OPTCC or OPTCCVAL) that is supported by
/// the driver"; LOCKCC is LOCK.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Concurrency {
    Lock,
    Optimistic,
    OptCc,
    OptCcVal,
}

/// PICXBINDING of OpenESQL: how a PIC X(n) host variable goes to the DBMS (ski1742952487030 of Visual COBOL
/// 12.0, GUID-B62C5427 of 11.0).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PicxBinding {
    /// DEFAULT: without the spaces at the end, one space for one of only spaces, as fixed-length data for
    /// all DBMSs but SQL Server, which depends on the locale.
    #[default]
    Default,
    /// PAD or FIXED: with the spaces at the end, as fixed-length data.
    Pad,
    /// TRIM or VARIABLE: without the spaces at the end, one space for one of only spaces, as variable-length
    /// data.
    Trim,
    /// TRIMALL: without the spaces at the end, an empty string for one of only spaces, as variable-length data.
    TrimAll,
}

/// DATE of OpenESQL: ODBC, ISO and JIS are yyyy-mm-dd, USA mm/dd/yyyy, EUR dd.mm.yyyy (GUID-33CA5D04).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DateFormat {
    #[default]
    Iso,
    Usa,
    Eur,
}

/// TIME of OpenESQL: ODBC and JIS are hh:mm:ss, ISO and EUR hh.mm.ss, USA hh:mm AM or PM (GUID-CEFF4D8D).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TimeFormat {
    #[default]
    Odbc,
    Dots,
    Usa,
}

impl OpenEsqlOptions {
    /// Whether a cursor scrolls which is not declared SCROLL, KEYSET, DYNAMIC, STATIC or FORWARD: `updates`
    /// is whether it is FOR UPDATE, FOR READ ONLY or neither.
    pub fn cursor_scrolls(&self, updates: Option<bool>) -> bool {
        // UNOPTIMIZED: all but what is declared read only scrolls (GUID-643BE97C); whether a cursor FOR READ
        // ONLY does, no page tells, so it does not here, and a FETCH which scrolls it is refused.
        if self.unoptimized {
            return updates != Some(false);
        }
        if self.cursor_updates(updates) {
            self.upd_cursor_scrolls.unwrap_or(true)
        } else {
            self.ro_cursor_scrolls.unwrap_or(false)
        }
    }

    /// Whether a cursor is updatable: FOR UPDATE (`Some(true)`), FOR READ ONLY, or neither, which DEF_CURSOR
    /// decides, and without it BEHAVIOR: updatable with ANSI, read only with OPTIMIZED and MAINFRAME
    /// (HRDBRHSQLO08, BKDBDBESQL08F001). Not for UNOPTIMIZED.
    pub fn cursor_updates(&self, updates: Option<bool>) -> bool {
        updates.unwrap_or(self.def_cursor_updates.unwrap_or(self.ansi_behavior))
    }

    /// Whether each statement is committed after it, as long as the program does not change it with SET
    /// AUTOCOMMIT or start a transaction with BEGIN TRANSACTION (HRDBRHSQLO06, GUID-89019343).
    pub fn commits_each(&self) -> bool {
        self.autocommit || self.transaction_auto
    }
}

impl Default for OpenEsqlOptions {
    fn default() -> Self {
        OpenEsqlOptions { check_singleton: None, ansi92_entry: false, close_on_commit: true, close_on_rollback: true, check_dup_cursor: false, allow_null_char: false, cursor_case: false, picx_binding: PicxBinding::Default, ansi_behavior: false, unoptimized: false, autocommit: false, transaction_auto: false, esql_version_2: false, behavior_given: false, target_given: false, target_allows_behavior: false, target_oracle: false, target_postgresql: false, upd_cursor_dynamic: false, def_cursor_updates: None, ro_cursor_scrolls: None, upd_cursor_scrolls: None, ro_cursor_type: None, upd_cursor_type: None, upd_concurrency: None, date: DateFormat::Iso, date_delimiter: None, time: TimeFormat::Odbc, time_delimiter: None, timestamp_separator: ' ', detect_date: false, detect_by_server: false, test_sqlstate: false, picx_binary: false, gen_hv_from_group: false, gen_sqlca: false, init: false, describe_dt_char: None, describe_dt_given: false, describe_varchar49: false }
    }
}

/// An option of the SQL directive of Micro Focus which changes what a program gets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SqlOption {
    /// ERRORMAP, which `Settings::error_map` has.
    ErrorMap(String),
    CheckSingleton(Option<bool>),
    Ansi92Entry(bool),
    CloseOnCommit(bool),
    CloseOnRollback(bool),
    CheckDupCursor(bool),
    AllowNullChar(bool),
    CursorCase(bool),
    PicxBinding(PicxBinding),
    /// BEHAVIOR, ANSI or not; it sets the primitive directives to its own.
    Behavior(bool),
    /// BEHAVIOR=UNOPTIMIZED, which has no primitive directives of its own (HRDBRHSQLO08).
    Unoptimized,
    Autocommit(bool),
    TransactionAuto(bool),
    /// ESQLVERSION, 2.0 or another.
    EsqlVersion2(bool),
    /// TARGETDB with its value, or NOTARGETDB (`None`).
    TargetDb(Option<&'static str>),
    /// A primitive directive of BEHAVIOR, which comes after it and TARGETDB.
    Primitive(Primitive),
    Date(DateFormat),
    DateDelimiter(char),
    Time(TimeFormat),
    TimeDelimiter(char),
    TimestampSeparator(char),
    DetectDate(bool),
    DetectDateByServer,
    TestSqlstate(bool),
    PicxBinary(bool),
    GenHvFromGroup(bool),
    /// INIT, or (`false`) INIT=PROT, INIT=P or NOINIT, which make no connection.
    Init(bool),
    /// DB, which `Settings::sql_login` has; `None` for NODB.
    Db(Option<String>),
    /// PASS, the same; `None` for NOPASS.
    Pass(Option<String>),
    GenSqlca(bool),
    /// DESCRIBEDTCHAR (`true`) or DESCRIBEDTREC: the SQLTYPE which DESCRIBE puts for a date, a time or a
    /// timestamp (GUID-158F8CE2, GUID-D9FDAD96).
    DescribeDtChar(bool),
    /// DESCRIBEVARCHAR49 (`true`) or DESCRIBEVARCHARPICX (GUID-AE7E4012, GUID-56744C9F).
    DescribeVarchar49(bool),
    /// One which changes nothing here.
    None,
}

/// What a primitive directive of BEHAVIOR changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Primitive {
    DefCursorUpdates(bool),
    RoCursor(CursorType),
    UpdCursor(CursorType),
    UpdConcurrency(Concurrency),
    /// Prefetching and isolation, which the answers do not tell apart.
    Other,
}

impl OpenEsqlOptions {
    pub(crate) fn take(&mut self, option: SqlOption) -> Result<(), &'static str> {
        match option {
            // "DB2、ORACLE、または MSSQLSERVER の TARGETDB 指令が先にないと BEHAVIOR 指令は無効です" (COBES0201).
            SqlOption::Behavior(_) | SqlOption::Unoptimized if !self.target_allows_behavior => {
                return Err("as BEHAVIOR needs TARGETDB of DB2, ORACLE or MSSQLSERVER before it (COBES0201, GUID-34A47026)");
            }
            SqlOption::Behavior(ansi) => {
                self.ansi_behavior = ansi;
                // BEHAVIOR=OPTIMIZED (and MAINFRAME, which is the same) sets DESCRIBEDTCHAR (GUID-158F8CE2); the
                // others leave DESCRIBEDTREC, the default (GUID-D9FDAD96).
                // An explicit DESCRIBEDTCHAR or DESCRIBEDTREC wins, before or after: DESCRIBEDTREC "overrides"
                // BEHAVIOR=OPTIMIZED (GUID-D9FDAD96), and only OPTIMIZED sets DESCRIBEDTCHAR.
                if !self.describe_dt_given {
                    self.describe_dt_char = Some(!ansi);
                }
                self.unoptimized = false;
                self.behavior_given = true;
                (self.def_cursor_updates, self.ro_cursor_scrolls, self.upd_cursor_scrolls) = (None, None, None);
                (self.ro_cursor_type, self.upd_cursor_type, self.upd_concurrency) = (None, None, None);
                self.upd_cursor_dynamic = false;
            }
            SqlOption::Unoptimized => {
                (self.ansi_behavior, self.unoptimized, self.behavior_given) = (false, true, true);
                if !self.describe_dt_given {
                    self.describe_dt_char = Some(false);
                }
                (self.def_cursor_updates, self.ro_cursor_scrolls, self.upd_cursor_scrolls) = (None, None, None);
                (self.ro_cursor_type, self.upd_cursor_type, self.upd_concurrency) = (None, None, None);
                self.upd_cursor_dynamic = false;
            }
            SqlOption::Autocommit(commits) => self.autocommit = commits,
            SqlOption::TransactionAuto(commits) => self.transaction_auto = commits,
            // HRDBRHSQLO0K tells what each value sets: 2.0 AUTOCOMMIT and CURSORCASE, 1.0 nothing, 3.0 only the
            // defaults of SET CONCURRENCY and SET SCROLLOPTION, 3.1 longer messages. That another value after 2.0
            // takes back what 2.0 set, or keeps it, the page does not tell.
            SqlOption::EsqlVersion2(true) => (self.autocommit, self.cursor_case, self.esql_version_2) = (true, true, true),
            SqlOption::EsqlVersion2(false) if self.esql_version_2 => {
                return Err(ESQLVERSION_TAKEN_BACK);
            }
            SqlOption::EsqlVersion2(false) => {}
            // The tables of HRDBRHSQLO08 have the primitive directives of OPTIMIZED, ANSI, MAINFRAME, CICS and JCL,
            // but not of UNOPTIMIZED, so what one of them changes then is not known.
            SqlOption::Primitive(_) if self.unoptimized => {
                return Err("as the tables of the primitive directives of BEHAVIOR (HRDBRHSQLO08) have no column for BEHAVIOR=UNOPTIMIZED");
            }
            // "TARGETDB 指令を ORACLE に指定した場合、UPD_CURSOR 指令は DYNAMIC に指定できません" (COBES0208).
            SqlOption::TargetDb(Some("ORACLE")) if self.upd_cursor_dynamic => {
                return Err("as UPD_CURSOR=DYNAMIC cannot be given with TARGETDB=ORACLE (COBES0208, GUID-BE5DA735)");
            }
            SqlOption::TargetDb(target) => {
                self.target_given = target.is_some();
                self.target_allows_behavior = matches!(target, Some("DB2" | "ORACLE"));
                self.target_oracle = target == Some("ORACLE");
                self.target_postgresql = target == Some("POSTGRESQL");
            }
            SqlOption::Primitive(Primitive::UpdCursor(CursorType::Dynamic)) if self.target_oracle && self.behavior_given => {
                return Err("as UPD_CURSOR=DYNAMIC cannot be given with TARGETDB=ORACLE (COBES0208, GUID-BE5DA735)");
            }
            SqlOption::Date(format) => self.date = format,
            SqlOption::DateDelimiter(c) => self.date_delimiter = Some(c),
            SqlOption::Time(format) => self.time = format,
            SqlOption::TimeDelimiter(c) => self.time_delimiter = Some(c),
            SqlOption::TimestampSeparator(c) => self.timestamp_separator = c,
            SqlOption::DetectDate(detects) => (self.detect_date, self.detect_by_server) = (detects, false),
            SqlOption::DetectDateByServer => (self.detect_date, self.detect_by_server) = (true, true),
            SqlOption::TestSqlstate(tests) => self.test_sqlstate = tests,
            SqlOption::PicxBinary(is) => self.picx_binary = is,
            SqlOption::GenHvFromGroup(is) => self.gen_hv_from_group = is,
            SqlOption::Init(init) => self.init = init,
            SqlOption::GenSqlca(is) => self.gen_sqlca = is,
            SqlOption::DescribeDtChar(is) => (self.describe_dt_char, self.describe_dt_given) = (Some(is), true),
            SqlOption::DescribeVarchar49(is) => self.describe_varchar49 = is,
            SqlOption::Primitive(_) if !(self.behavior_given && self.target_given) => {
                return Err("as a primitive directive of BEHAVIOR only works after BEHAVIOR and TARGETDB (RHDBRHSQLO09F008, BKDBDBESQL08F002)");
            }
            SqlOption::Primitive(p) => match p {
                Primitive::DefCursorUpdates(updates) => self.def_cursor_updates = Some(updates),
                Primitive::RoCursor(t) => (self.ro_cursor_scrolls, self.ro_cursor_type) = (Some(t.scrolls()), Some(t)),
                Primitive::UpdCursor(t) => (self.upd_cursor_scrolls, self.upd_cursor_dynamic, self.upd_cursor_type) = (Some(t.scrolls()), t == CursorType::Dynamic, Some(t)),
                Primitive::UpdConcurrency(c) => self.upd_concurrency = Some(c),
                Primitive::Other => {}
            },
            SqlOption::CheckSingleton(checks) => self.check_singleton = checks,
            SqlOption::Ansi92Entry(is) => self.ansi92_entry = is,
            SqlOption::CloseOnCommit(closes) => self.close_on_commit = closes,
            SqlOption::CloseOnRollback(closes) => self.close_on_rollback = closes,
            SqlOption::CheckDupCursor(checks) => self.check_dup_cursor = checks,
            SqlOption::AllowNullChar(allows) => self.allow_null_char = allows,
            SqlOption::CursorCase(cased) => self.cursor_case = cased,
            SqlOption::PicxBinding(b) => self.picx_binding = b,
            SqlOption::None | SqlOption::ErrorMap(_) | SqlOption::Db(_) | SqlOption::Pass(_) => {}
        }
        Ok(())
    }
}

/// [MF] Why another value of ESQLVERSION after ESQLVERSION=2.0 is refused: the point UDI010 of the registry.
pub(crate) const ESQLVERSION_TAKEN_BACK: &str =
    "as ESQLVERSION=2.0 before it set AUTOCOMMIT and CURSORCASE, and its page (HRDBRHSQLO0K) does not tell whether another value takes them back";

/// The SQL directive of Micro Focus, whose options are those of OpenESQL (HRDBRHSQLO03 of Visual COBOL
/// 11.0). Those which only trace, tune what is fetched or cached, pool connections or check at compile
/// time change nothing here; THREAD neither, as there is one thread. The others are refused.
pub(crate) fn open_esql(s: &Setting, given: &Rules) -> Effect {
    let mut options = Vec::new();
    let mut delimiters = std::collections::HashMap::new();
    for word in s.arguments.iter().flat_map(|a| parts(a)).filter(|w| !w.is_empty()) {
        let upper = word.to_ascii_uppercase();
        let (name, value) = match upper.split_once('=') {
            Some((name, value)) => (name.trim().to_string(), Some(value.trim().to_string())),
            None => (upper.clone(), None),
        };
        // OPTION=X is X, which it is only kept for (GUID-B3314EA8).
        let (name, value) = match value {
            Some(v) if name == "OPTION" && v == "OPTIMIZESPCURSORS" => {
                return Refused("with OPTION=OPTIMIZESPCURSORS, as its page (GUID-B3314EA8) only names it, and no other page has it")
            }
            Some(v)
                if name == "OPTION"
                    && ["IGNORESCHEMAERRORS", "NOIGNORESCHEMAERRORS", "SPDISPLAY", "NOSPDISPLAY", "DESCRIBEVARCHARPICX", "DESCRIBEVARCHAR49", "DESCRIBEDTREC", "DESCRIBEDTCHAR"]
                    .contains(&v.as_str()) =>
            {
                (v, None)
            }
            value => (name, value),
        };
        // Which `NAME=` of the directive as it is written this is.
        let mut nth = || {
            let seen = delimiters.entry(name.clone()).or_insert(0usize);
            *seen += 1;
            *seen
        };
        // One character, which may be a space, in its case as it is written.
        let mut delimiter = || match written_delimiter(&s.text, &name, nth()) {
            Some(c) => Ok(c),
            None => Err("with a delimiter which is not one character (GUID-E47A78EC, GUID-B051F24F, GUID-297498B4)"),
        };
        let option = match (name.as_str(), value.as_deref()) {
            ("DBMAN", Some("ODBC")) => SqlOption::None,
            ("DBMAN", Some("JDBC")) => return Refused("with DBMAN=JDBC, which is for JVM COBOL (HRDBRHSQLO0H)"),
            ("CHECKSINGLETON", None) => SqlOption::CheckSingleton(Some(true)),
            ("NOCHECKSINGLETON", None) => SqlOption::CheckSingleton(Some(false)),
            ("ANSI92ENTRY", None) => SqlOption::Ansi92Entry(true),
            ("NOANSI92ENTRY", None) => SqlOption::Ansi92Entry(false),
            ("CLOSE_ON_COMMIT", Some("YES")) => SqlOption::CloseOnCommit(true),
            ("CLOSE_ON_COMMIT", Some("NO")) => SqlOption::CloseOnCommit(false),
            ("CLOSE_ON_ROLLBACK", Some("YES")) => SqlOption::CloseOnRollback(true),
            ("CLOSE_ON_ROLLBACK", Some("NO")) => SqlOption::CloseOnRollback(false),
            ("CHECKDUPCURSOR", None) => SqlOption::CheckDupCursor(true),
            ("NOCHECKDUPCURSOR", None) => SqlOption::CheckDupCursor(false),
            ("ALLOWNULLCHAR", None) => SqlOption::AllowNullChar(true),
            ("NOALLOWNULLCHAR", None) => SqlOption::AllowNullChar(false),
            ("CURSORCASE", None) => SqlOption::CursorCase(true),
            ("NOCURSORCASE", None) => SqlOption::CursorCase(false),
            // What a PIC X host variable sends differs only in the spaces at its end, and in an empty
            // text or one space for one of only spaces, which the answers do not tell apart; that Oracle
            // keeps an empty text as NULL is what the database does (GUID-B62C5427).
            ("PICXBINDING", Some("DEFAULT")) => SqlOption::PicxBinding(PicxBinding::Default),
            ("PICXBINDING", Some("PAD" | "FIXED")) => SqlOption::PicxBinding(PicxBinding::Pad),
            ("PICXBINDING", Some("TRIM" | "VARIABLE")) => SqlOption::PicxBinding(PicxBinding::Trim),
            ("PICXBINDING", Some("TRIMALL")) => SqlOption::PicxBinding(PicxBinding::TrimAll),
            // TARGETDB only keeps or removes a FOR READ ONLY which OpenESQL itself adds, and is not in the
            // text which the answers are for (HRDBRHSQLO12).
            ("TARGETDB", Some("MSSQLSERVER")) => {
                return Refused("with TARGETDB=MSSQLSERVER, as then AUTOFETCH is on with BEHAVIOR=OPTIMIZED, the default, and its page (HRDBRHSQLO07) tells that an error of OPEN is put off to the next FETCH once only on UNIX and once without that")
            }
            ("TARGETDB", Some("PGSQL" | "PGSQLAWS")) => {
                return Refused("with TARGETDB=PGSQL or PGSQLAWS, which Visual COBOL 12.0 adds (qqt1742952490982), as the rules of OpenESQL here follow Visual COBOL 11.0 (HRDBRHSQLO12), which does not have them")
            }
            ("TARGETDB", Some(target @ ("ORACLE" | "INFORMIX" | "SYBASE" | "DB2" | "ORACLE7" | "POSTGRESQL"))) => {
                SqlOption::TargetDb(["ORACLE", "INFORMIX", "SYBASE", "DB2", "ORACLE7", "POSTGRESQL"].into_iter().find(|t| *t == target))
            }
            ("NOTARGETDB", None) => SqlOption::TargetDb(None),
            // MAINFRAME is OPTIMIZED (HRDBRHSQLO08). UNOPTIMIZED brings back what earlier products did: a cursor
            // which is not declared read only scrolls and is updatable (HRDBRHSQLO08, GUID-643BE97C), and the
            // cursors stay open after COMMIT and ROLLBACK, whatever CLOSE_ON_COMMIT and CLOSE_ON_ROLLBACK say
            // (GUID-A6D23CA1, GUID-773F494B, GUID-F83D3B45).
            ("BEHAVIOR", Some("OPTIMIZED" | "MAINFRAME")) => SqlOption::Behavior(false),
            ("BEHAVIOR", Some("ANSI")) => SqlOption::Behavior(true),
            ("BEHAVIOR", Some("UNOPTIMIZED")) => SqlOption::Unoptimized,
            ("DEF_CURSOR", Some("RO")) => SqlOption::Primitive(Primitive::DefCursorUpdates(false)),
            ("DEF_CURSOR", Some("UPD")) => SqlOption::Primitive(Primitive::DefCursorUpdates(true)),
            // FF and IC_FH of SQL Server and FORWARD only go forward (BKDBDBESQL08F004, BKDBDBESQL08F006).
            ("RO_CURSOR", Some(t @ ("SCROLL" | "FORWARD" | "DYNAMIC" | "KEYSET" | "STATIC" | "FF" | "IC_FH"))) => SqlOption::Primitive(Primitive::RoCursor(cursor_type(t))),
            ("UPD_CURSOR", Some(t @ ("SCROLL" | "FORWARD" | "DYNAMIC" | "KEYSET" | "STATIC"))) => SqlOption::Primitive(Primitive::UpdCursor(cursor_type(t))),
            // How many rows are fetched at once and the isolation: the answers have the rows (BKDBDBESQL08F002,
            // BKDBDBESQL08F003, GUID-C30B590B; ISOLATION is in the tables of HRDBRHSQLO08, with the values of
            // IC_FH_ISOLATION). The concurrency goes to a database through ODBC (BKDBDBESQL08F005).
            ("PF_RO_CURSOR" | "PF_UPD_CURSOR", Some(_)) => SqlOption::Primitive(Primitive::Other),
            ("UPD_CONCURRENCY", Some("LOCK")) => SqlOption::Primitive(Primitive::UpdConcurrency(Concurrency::Lock)),
            ("UPD_CONCURRENCY", Some("OPTIMISTIC")) => SqlOption::Primitive(Primitive::UpdConcurrency(Concurrency::Optimistic)),
            ("UPD_CONCURRENCY", Some("OPTCC")) => SqlOption::Primitive(Primitive::UpdConcurrency(Concurrency::OptCc)),
            ("UPD_CONCURRENCY", Some("OPTCCVAL")) => SqlOption::Primitive(Primitive::UpdConcurrency(Concurrency::OptCcVal)),
            ("IC_FH_ISOLATION" | "ISOLATION", Some("UR" | "CR" | "RR" | "SZ")) => SqlOption::Primitive(Primitive::Other),
            // The name of the file of the map, without .emap, as it is written (GUID-E6B632EE).
            ("ERRORMAP", Some(_)) => {
                match written_value(&s.text, &name, nth()) {
                    Some(map) => SqlOption::ErrorMap(map),
                    None => return Refused("with ERRORMAP without the name of a map (GUID-E6B632EE)"),
                }
            }
            ("DATE", Some("ODBC" | "ISO" | "JIS")) => SqlOption::Date(DateFormat::Iso),
            ("DATE", Some("USA")) => SqlOption::Date(DateFormat::Usa),
            ("DATE", Some("EUR")) => SqlOption::Date(DateFormat::Eur),
            ("TIME", Some("ODBC" | "JIS")) => SqlOption::Time(TimeFormat::Odbc),
            ("TIME", Some("ISO" | "EUR")) => SqlOption::Time(TimeFormat::Dots),
            ("TIME", Some("USA")) => SqlOption::Time(TimeFormat::Usa),
            ("DATEDELIM", Some(_)) => match delimiter() { Ok(c) => SqlOption::DateDelimiter(c), Err(why) => return Refused(why) },
            ("TIMEDELIM", Some(_)) => match delimiter() { Ok(c) => SqlOption::TimeDelimiter(c), Err(why) => return Refused(why) },
            ("TSTAMPSEP", Some(_)) => match delimiter() { Ok(c) => SqlOption::TimestampSeparator(c), Err(why) => return Refused(why) },
            ("DETECTDATE", None | Some("CLIENT" | "PICX")) => SqlOption::DetectDate(true),
            ("NODETECTDATE", None) => SqlOption::DetectDate(false),
            // Only for SQLTYPE host variables, whose dates no longer depend on it since Visual COBOL 2.3.
            ("DETECTDATE", Some("SQLTYPE")) => SqlOption::DetectDate(false),
            // It asks the database which host variables are for columns of dates and times (xcz1742952523748, HRDBRHSQLO0J).
            ("DETECTDATE", Some("SERVER")) => SqlOption::DetectDateByServer,
            // It only works with TARGETDB=MSSQLSERVER, which is refused (HRDBRHSQLO07).
            ("AUTOFETCH" | "NOAUTOFETCH", None) => SqlOption::None,
            // The decimal point of the text which a number becomes for ODBC: the answers compare numbers by
            // their values (HRDBRHSQLO0I).
            ("DECDEL", Some("PERIOD" | "COMMA" | "LOCAL")) | ("NODECDEL", None) => SqlOption::None,
            // It only keeps the precompiler from taking an SQLDA as a host variable; the items of an SQLDA are
            // read as they are declared, COMP-5 or COMP (GUID-80529280).
            ("USER-SQLDA", Some("NONE" | "ANSI" | "MAINFRAME")) => SqlOption::None,
            ("NONIST", None) | ("NOODBCV3", None) => SqlOption::None,
            // They only decide whether the precompiler reports COBES0125 and COBES0112, which it may give
            // wrongly for an indicator table with a host variable which is not a table (GUID-3970CF2B,
            // GUID-5C18BD3D, HRDBRHSQLE0L).
            ("ARRAYCHECK" | "NOARRAYCHECK", None) => SqlOption::None,
            ("NIST", None) => {
                return Refused("with NIST, as its page (HRDBRHSQLO0R) tells only that OpenESQL then keeps to the NIST interpretation of ANSI 92 entry level, as does Server Express 4.0 SP2, and a search (2026-12-17) found no more in the pages of Visual COBOL 2.3 to 5.0")
            }
            ("ODBCV3", None) => {
                return Refused("with ODBCV3, as its page (HRDBRHSQLO0U) tells that SQLCODE and SQLSTATE may then differ, but not which: OpenESQL itself gives 02000, 21000 and 24000, and the page of ANSI92ENTRY (HRDBRHSQLO05) has ODBCV3 change one 24000 to 07005")
            }
            // NOAUTOCOMMIT is the default; with AUTOCOMMIT each statement is committed after it, until SET
            // AUTOCOMMIT OFF or BEGIN TRANSACTION (HRDBRHSQLO06). Whether that commit closes the cursors which are
            // open, no page tells: the run time then needs an answer for each FETCH of them.
            ("NOAUTOCOMMIT", None) => SqlOption::Autocommit(false),
            ("AUTOCOMMIT", None) => SqlOption::Autocommit(true),
            ("STMTCACHE" | "PREFETCH" | "CONNECTIONPOOL" | "ODBCTRACE" | "TRACELEVEL", Some(_)) => SqlOption::None,
            // The data source and the login of INIT, and of CHECK at compile time, as they are written (njx1742952484881,
            // kwt1742952485167 of Visual COBOL 12.0).
            ("DB", Some(_)) => SqlOption::Db(written_value(&s.text, &name, nth())),
            ("PASS", Some(_)) => SqlOption::Pass(written_value(&s.text, &name, nth())),
            ("NODB", None) => SqlOption::Db(None),
            ("NOPASS", None) => SqlOption::Pass(None),
            ("THREAD", Some("SHARE" | "ISOLATE")) => SqlOption::None,
            ("CTRACE" | "NOCTRACE" | "HSFTRACE" | "NOHSFTRACE" | "SMFTRACE" | "NOSMFTRACE" | "FIPSFLAG" | "NOFIPSFLAG" | "CHECK" | "NOCHECK", None) => {
                SqlOption::None
            }
            // SQL Server only: the statements become stored procedures at compile time, which do the same
            // (GUID-1C2B755B, GUID-ABD2838D).
            ("ACCESS" | "BIND", Some(_)) => SqlOption::None,
            // Which SELECT statements the precompiler takes, or passes on to the server as they are; the answers
            // are for the text as it is written (GUID-800C6712).
            ("ALLOWSERVERSELECT" | "NOALLOWSERVERSELECT", None) => SqlOption::None,
            ("CONCAT", Some("33")) | ("NOT", Some("172")) => SqlOption::None,
            ("CONCAT" | "NOT", Some(_)) => {
                return unsettled(crate::unspecified::registry().decide("UDI011", &given.unspecified), "with CONCAT or NOT other than the default, as their pages (HRDBRHSQLO0C, HRDBRHSQLO0S) do not tell what the character then becomes in the statement, and that of CONCAT gives 33, which is !, for |")
            }
            // What DESCRIBE puts as SQLTYPE for columns of dates, times and VARCHAR: `type` of `columns` in an
            // answer is the SQLTYPE itself (GUID-158F8CE2, GUID-D9FDAD96, GUID-AE7E4012, GUID-56744C9F).
            ("DESCRIBEDTCHAR", None) => SqlOption::DescribeDtChar(true),
            ("DESCRIBEDTREC", None) => SqlOption::DescribeDtChar(false),
            ("DESCRIBEVARCHAR49", None) => SqlOption::DescribeVarchar49(true),
            ("DESCRIBEVARCHARPICX", None) => SqlOption::DescribeVarchar49(false),
            // 1.0 and 3.0, the default, have the same defaults of SET CONCURRENCY and SET SCROLLOPTION, which only
            // 2.0 changes (HRDBRHESQL0V, HRDBRHESQL0Y); 3.1 only gives longer messages, which the answers have.
            // 2.0 also sets AUTOCOMMIT and CURSORCASE (HRDBRHSQLO0K). Its KEYSET of SET SCROLLOPTION only works
            // with BEHAVIOR=UNOPTIMIZED (HRDBRHESQL0Y), where DYNAMIC, the default otherwise, scrolls as well, and
            // its OPTCC of SET CONCURRENCY only tells how rows are locked, which the answers do not tell apart.
            ("ESQLVERSION", Some("1.0" | "3.0" | "3.1")) => SqlOption::EsqlVersion2(false),
            ("ESQLVERSION", Some("2.0")) => SqlOption::EsqlVersion2(true),
            // How the code which the precompiler makes calls, where it puts its items, and whether it makes them
            // (GUID-0891C8D3, GUID-8D21CEC7, HRDBRHSQLO0O, HRDBRHSQLO16, HRDBRHSQLO0X, GUID-5F42D98C).
            ("GEN-CC2" | "NOGEN-CC2" | "GEN-CLASS-VAR" | "NOGEN-CLASS-VAR" | "JIT" | "NOJIT" | "PRE" | "NOPRE" | "OPTPER" | "NOOPTPER", None) => SqlOption::None,
            ("IGNORE-NESTED", _) | ("NOIGNORE-NESTED" | "NOIGNORENESTED", None) => SqlOption::None,
            // A group of groups after INTO of FETCH or a singleton SELECT is its elementary items, and else the
            // error COBES0103 (GUID-244188B3).
            ("GEN-HV-FROM-GROUP", None) => SqlOption::GenHvFromGroup(true),
            ("NOGEN-HV-FROM-GROUP", None) => SqlOption::GenHvFromGroup(false),
            ("NOGEN-INIT-FLAG", None) => SqlOption::None,
            ("GEN-INIT-FLAG", None) => {
                return Refused("with GEN-INIT-FLAG, as its page (HRDBRHSQLO0N) tells neither the picture nor the values of SQL-INIT-FLAG, and no other page has it")
            }
            // The SQLCA of EXEC SQL INCLUDE SQLCA without the statement (GUID-F3AFCCF2). Where the program declares
            // SQLCA, SQLCODE or SQLSTATE itself, the lowering refuses it (see `cobaltite_semantics::open_esql`).
            ("GEN-SQLCA", None) => SqlOption::GenSqlca(true),
            ("NOGEN-SQLCA", None) => SqlOption::GenSqlca(false),
            // With CHECK, at compile time (GUID-5F8603A6).
            ("IGNORESCHEMAERRORS" | "NOIGNORESCHEMAERRORS", None) => SqlOption::None,
            // PROT only makes the code which protects the database when the program ends abnormally (HRDBRHSQLO0P):
            // what no COMMIT ended is then rolled back, with INIT=PROT or without it.
            ("NOINIT", None) | ("INIT", Some("PROT" | "P")) => SqlOption::Init(false),
            // The connection at the start; one which fails gives SQLCODE -1, "Autoconnect failure" (hqm1742952528237).
            ("INIT", None) => SqlOption::Init(true),
            // The Comments of the OpenESQL page name INIT=S and INIT=X, but they are values of the INIT of the Db2
            // preprocessor, shared and exclusive mode (pev1742952501134); the OpenESQL syntax has neither.
            ("INIT", Some("S" | "X")) => {
                return Refused("with INIT=S or INIT=X, which are values of the INIT of the Db2 preprocessor (pev1742952501134), not of OpenESQL, whose INIT takes only PROT or P (HRDBRHSQLO0P)")
            }
            ("INIT", Some(_)) => return Refused("with a value of INIT other than PROT or P (HRDBRHSQLO0P)"),
            ("JNDI" | "JNDIENC", Some(_)) => return Refused("with JNDI or JNDIENC, which are only for DBMAN=JDBC (GUID-32A34C25), which is refused"),
            // How SQL Server sends result sets, and ODBC array binding (HRDBRHSQLO17, HRDBRHSQLO0V, HRDBRHSQLO10).
            ("MARS" | "NOMARS" | "PARAMARRAY" | "NOPARAMARRAY" | "RESULTARRAY" | "NORESULTARRAY", None) => SqlOption::None,
            ("ODBCVER", Some("20")) => SqlOption::None,
            ("ODBCVER", Some("30" | "38")) => {
                return Refused("with ODBCVER=30 or 38, as its page (GUID-0D50DB78) tells that SQLCODE and SQLSTATE may then differ, but not which, as for ODBCV3, which is ODBCVER=38")
            }
            // Memory and locks (GUID-9800783A).
            ("OPTIMIZECURSORS", Some("YES")) => SqlOption::None,
            ("OPTIMIZECURSORS", Some("NO")) => {
                return Refused("with OPTIMIZECURSORS=NO, as its page (GUID-9800783A) tells only that it does what Visual COBOL did before 3.0")
            }
            ("PICXBINARY", None) => SqlOption::PicxBinary(true),
            ("NOPICXBINARY", None) => SqlOption::PicxBinary(false),
            // The names of host variables in the messages of the database, which the answers have (GUID-A06C691A).
            ("QUALFIX" | "NOQUALFIX", None) => SqlOption::None,
            // The SQL statements do not change RETURN-CODE (GUID-9EF40673).
            ("SAVE-RETURN-CODE", None) => SqlOption::None,
            ("NOSAVE-RETURN-CODE", None) => {
                return unsettled(crate::unspecified::registry().decide("UDI013", &given.unspecified), "with NOSAVE-RETURN-CODE, as its page (GUID-9EF40673) does not tell what RETURN-CODE then gets")
            }
            ("NOSPDISPLAY", None) => SqlOption::None,
            ("SPDISPLAY", None) => {
                return Refused("with SPDISPLAY, as it writes the information messages of SQL Server to the console (GUID-542FD1FD), which the answers do not have")
            }
            ("TESTSQLSTATE", None) => SqlOption::TestSqlstate(true),
            ("NOTESTSQLSTATE", None) => SqlOption::TestSqlstate(false),
            // LOCAL, the default, and AUTO, which commits each statement of an OpenESQL connection as AUTOCOMMIT
            // does, until SET AUTOCOMMIT OFF or BEGIN TRANSACTION (GUID-89019343).
            ("TRANSACTION", Some("LOCAL")) => SqlOption::TransactionAuto(false),
            ("TRANSACTION", Some("AUTO")) => SqlOption::TransactionAuto(true),
            ("TRANSACTION", Some("GLOBAL" | "MIXED")) => {
                return Refused("with TRANSACTION=GLOBAL or MIXED, as a distributed transaction manager, such as a Java application server, then manages the transactions (GUID-89019343)")
            }
            // The cursor library of ODBC does what the driver cannot; the answers have the rows and what UPDATE
            // and DELETE do (HRDBRHSQLO15).
            ("USECURLIB", Some("YES" | "NO" | "IFNEEDED")) | ("NOUSECURLIB", None) => SqlOption::None,
            // Whether PostgreSQL and MySQL take an updatable SELECT without the column which positioned UPDATE
            // and DELETE need: what the database does (GUID-DC52546D).
            ("WHERECURRENT" | "NOWHERECURRENT", None) => SqlOption::None,
            ("XAID", Some(_)) => {
                return Refused("with XAID, which uses the connection of an XAR of an Enterprise Server region for each statement (GUID-61CB4D2C), which there is not here")
            }
            _ => return Refused("with an option which OpenESQL does not have (HRDBRHSQLO03)"),
        };
        options.push(option);
    }
    Effect::OpenEsql(Some(options))
}

/// What is after the `n`th `NAME=` in a directive as it is written, up to a space, a comma or a parenthesis,
/// or in quotes.
pub(crate) fn written_value(text: &str, name: &str, n: usize) -> Option<String> {
    let upper = text.to_ascii_uppercase();
    let key = format!("{name}=");
    // Not DB= of TARGETDB=.
    let is_whole = |at: usize| !upper[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'));
    let at = upper.match_indices(&key).filter(|(at, _)| is_whole(*at)).nth(n - 1)?.0 + key.len();
    let rest = &text[at..];
    let value: String = match rest.chars().next()? {
        q @ ('\'' | '"') => rest[1..].split(q).next()?.to_string(),
        _ => rest.chars().take_while(|c| !c.is_whitespace() && !matches!(c, ',' | ')' | '\'' | '"')).collect(),
    };
    (!value.is_empty()).then_some(value)
}

/// The character after the `n`th `NAME=` in a directive as it is written, alone or in quotes.
pub(crate) fn written_delimiter(text: &str, name: &str, n: usize) -> Option<char> {
    let upper = text.to_ascii_uppercase();
    let key = format!("{name}=");
    let at = upper.match_indices(&key).nth(n - 1)?.0 + key.len();
    let mut chars = text[at..].chars();
    let first = chars.next()?;
    let c = match first {
        '\'' | '"' => {
            let c = chars.next()?;
            (chars.next()? == first).then_some(c)?
        }
        c => c,
    };
    chars.next().is_none_or(|a| a.is_whitespace() || a == ')' || a == ',' || a == '"' || a == '\'').then_some(c)
}
