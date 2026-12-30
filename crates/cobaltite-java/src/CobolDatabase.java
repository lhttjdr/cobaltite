import java.io.FileOutputStream;
import java.io.IOException;
import java.io.OutputStreamWriter;
import java.io.Writer;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.nio.charset.StandardCharsets;
import java.sql.Blob;
import java.sql.CallableStatement;
import java.sql.Clob;
import java.sql.Connection;
import java.sql.NClob;
import java.sql.DatabaseMetaData;
import java.sql.DriverManager;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.ResultSetMetaData;
import java.sql.SQLException;
import java.sql.Statement;
import java.sql.Timestamp;
import java.sql.Types;
import java.util.Locale;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * The database of `[database]` of the description of the input, which executes the statements of Pro*COBOL in place of the
 * answers: `sql/database.rs` of cobaltite-description, and in place of its ODPI-C (`sql/oracle.rs`) the JDBC of Java with the
 * Oracle JDBC driver, which has to be on the class path when the program runs; it is not needed to compile it, as only
 * java.sql is used, and the methods of the driver which java.sql does not have are found when they are wanted.
 */
final class CobolDatabase {
    private CobolDatabase() {
    }

    /** `Failed`: an error of the database, with its code and message, or one which stops the run (`code` null). */
    static final class Failed extends Exception {
        private static final long serialVersionUID = 1L;
        final Integer code;
        /** `Offset::at`: the offset of the parse error which the database gave (`getErrorPosition` of oracle.jdbc.OracleDatabaseException), or null. */
        Integer offset;
        /** `Offset::text`: the text of SQL which Cobaltite gave the database, in which `offset` counts, or null where it is not known. */
        String parsed;
        /** Why `offset` counts in another text than Cobaltite's own, which the Java runtime sent instead (a wrapping), or null. */
        String rewritten;
        /** The rows which a FETCH got before the row of this failure (`Fetched` of database.rs); empty for the others. */
        transient List<List<CobolDescription.Cell>> rowsBefore = List.of();

        Failed(Integer code, String message) {
            super(message, null, false, false);
            this.code = code;
        }

        /** `InText::failed`: this failure of the statement whose text was `text`, as Cobaltite gave it, and which the driver sent as it is. */
        Failed in(String text) {
            if (!forDriver(text).equals(text)) {
                return rewritten("the pattern of its MATCH_RECOGNIZE went in {\\ ... \\} (CobolDatabase.forDriver)");
            }
            if (offset != null) {
                parsed = text;
            }
            return this;
        }

        /** This failure of a statement which the Java runtime sent in another text than `in` would have, `why`: its offset is not known. */
        Failed rewritten(String why) {
            if (code != null) {
                offset = null;
                rewritten = why;
            }
            return this;
        }

        static Failed database(int code, String message) {
            return new Failed(code, message);
        }

        static Failed refused(String why) {
            return new Failed(null, why);
        }
    }

    /**
     * `Bind`: the value of a bind variable, null for NULL; `kind` what the database takes it as: "Text" (a VARCHAR2), "Char" (a fixed CHAR
     * with its trailing blanks, CHARF of a PIC X with PICX=CHARF, Pro*COBOL Programmer's Guide 10.2, 4-23, 14-25), "National"
     * (an NVARCHAR2, of a PIC N host variable, with CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5), "Number"
     * (a NUMBER), "Date" (a DATE, as `YYYY-MM-DD HH:MI:SS` with `-` before a year BC), "Boolean" (a BOOLEAN, as TRUE or FALSE)
     * or "Raw" (a RAW, as the hexadecimal characters of its bytes), as `BindKind` of cobaltite-plsql-base; or a locator of a LOB,
     * "Blob", "Clob", "Nclob" or "Bfile", with the handle of its LOB as `value`.
     */
    static final class Bind {
        String value;
        final String kind;
        /**
         * The bytes of a text in the character set of NLS_LANG, as the host variable has them, where they are not ASCII (Rust's
         * `Chars` of the `Bind`); null for the others. A database of that character set gets them as they are (`setChars`); the
         * log writes them.
         */
        byte[] sent;
        /**
         * The bytes of a text which a block of PL/SQL gives back, as the database has them, where the connection keeps them
         * (`carriesBytes`, Rust's `Chars` of the `Bind`); null for the others.
         */
        byte[] got;
        /**
         * The bytes of the host variable of a "Char" (n of Rust's `BindKind::Char`) or a "Text" (`Bind::declared`, T0571), also where it is
         * NULL; 0 where only the value tells them.
         */
        int size;

        Bind(String value, String kind) {
            this.value = value;
            this.kind = kind;
        }

        /** `BindKind::of_number`. */
        static String ofNumber(boolean number) {
            return number ? "Number" : "Text";
        }

        boolean isNumber() {
            return kind.equals("Number");
        }

        Bind copy() {
            Bind b = new Bind(value, kind);
            b.sent = sent;
            b.got = got;
            b.size = size;
            return b;
        }
    }

    /** Whether `kind` of a `Bind` is a locator of a LOB: Blob, Clob, Nclob or Bfile. */
    static boolean isLocator(String kind) {
        return kind != null && (kind.equals("Blob") || kind.equals("Clob") || kind.equals("Nclob") || kind.equals("Bfile"));
    }

    /** Whether `kind` of a `Bind` is a text of characters of NLS_LANG: Text, or Char of a CHARF host variable. */
    static boolean isText(String kind) {
        return kind != null && (kind.equals("Text") || kind.equals("Char"));
    }

    /** The JDBC type of a LOB: `Types.BLOB`, `Types.CLOB`, `Types.NCLOB`, or Oracle's BFILE (`OracleTypes.BFILE`, -13). */
    static int lobType(String kind) {
        return switch (kind) {
            case "Blob" -> Types.BLOB;
            case "Clob" -> Types.CLOB;
            case "Nclob" -> Types.NCLOB;
            default -> BFILE;
        };
    }

    /** `OracleTypes.BFILE`, which java.sql.Types does not have. */
    static final int BFILE = -13;

    /** `Bound`: a bind variable of a block of PL/SQL: one host variable, a host table, or a cursor variable. */
    static final class Bound {
        /** One, Table or Cursor. */
        final String is;
        final Bind one;
        /** Number, Char, Varchar2 or Raw (its elements the hexadecimal characters of their bytes, T0656). */
        final String kind;
        List<String> elements;
        /** For each element of a host table of texts, the bytes of its host variable where they are not ASCII (`Bind.sent`), else null. */
        final List<byte[]> sent;
        /**
         * For each element of a host table of texts which a block gave back, the bytes which the database has, null for NULL, where
         * the block gave them as bytes (`wrapped`, "TextTable"); else null, and `elements` has the characters.
         */
        List<byte[]> got;
        /** The bytes of an element of a host table of texts which are no VARCHAR (`Bound::Table`'s `declared`, T0569), else 0. */
        int declared;
        /** Whether it is a host table of CHARF (`TableKind::Charf`), whose elements are each a CHAR of `declared` bytes; not one of CHARZ or LONG. */
        boolean charf;
        final String cursor;

        private Bound(String is, Bind one, String kind, List<String> elements, List<byte[]> sent, String cursor) {
            this.is = is;
            this.one = one;
            this.kind = kind;
            this.elements = elements;
            this.sent = sent;
            this.cursor = cursor;
        }

        static Bound one(Bind b) {
            return new Bound("One", b, null, null, null, null);
        }

        /** A host table of `kind` with its elements as `column` has them: the texts and the bytes of each (`Bind.sent`). */
        static Bound table(String kind, List<Bind> column) {
            List<String> elements = new ArrayList<>();
            List<byte[]> sent = new ArrayList<>();
            for (Bind b : column) {
                elements.add(b.value);
                sent.add(b.sent);
            }
            Bound b = new Bound("Table", null, kind, elements, sent, null);
            b.declared = column.isEmpty() ? 0 : column.get(0).size;
            b.charf = kind.equals("Char") && !column.isEmpty() && column.get(0).kind.equals("Char");
            return b;
        }

        static Bound cursor(String name) {
            return new Bound("Cursor", null, null, null, null, name);
        }

        /** One of its own as it was before the block. */
        Bound copy() {
            Bound b = new Bound(is, one == null ? null : one.copy(), kind, elements == null ? null : new ArrayList<>(elements), sent, cursor);
            b.declared = declared;
            b.charf = charf;
            return b;
        }
    }

    /** `Described`: a column of the select list of a query. */
    record Described(String name, int code, long size, Long precision, Long scale, boolean nullable) {
    }

    /** `Scroll`: where a FETCH moves a scrollable cursor: Next, Prior, First, Last, Current, Absolute or Relative. */
    record Scroll(String to, long n) {
    }

    /** A row, and its number in the rows of a scrollable cursor. */
    record Scrolled(List<CobolDescription.Cell> row, long at) {
    }

    /** INSERT, UPDATE or DELETE with RETURNING: the rows which it changed, and what it returned for each. */
    /** `chars`: for each value of `rows` which is a text of CHAR data, its bytes where the connection keeps them (`Value.chars`), else null. */
    record Returned(long count, List<List<String>> rows, List<List<byte[]>> chars) {
    }

    /**
     * `Returning`: what RETURNING ... INTO gets: "Number", "Text", "National" (a PIC N host variable, in the national character set:
     * Pro*COBOL Developer's Guide 26, 14.8.5), "Raw" (a host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW,
     * which gets a RAW as its bytes: Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31), or a locator of a LOB by its type
     * ("Blob", "Clob", "Nclob" or "Bfile"), with the handle of the locator which gets the LOB of the row.
     */
    record Returning(String kind, long handle) {
        Returning(String kind) {
            this(kind, 0L);
        }

        boolean isNumber() {
            return kind.equals("Number");
        }

        boolean isText() {
            return kind.equals("Text");
        }

        boolean isNational() {
            return kind.equals("National");
        }

        boolean isRaw() {
            return kind.equals("Raw");
        }
    }

    /** The locator of a column of INTO, by the handle of its locator and the kind of its LOB (`lob_kind` of to_database.rs). */
    record LocatorSlot(long handle, String kind) {
    }

    /**
     * `LobOp`: a statement of LOBs for the LOBs of the database: its `op` (the name of the variant of `LobOp` in oracle.rs), its
     * handles and numbers, and the rest which each kind has.
     */
    static final class LobOp {
        final String op;
        long handle;
        long from;
        long to;
        /** Write: null for APPEND (at the end). */
        Long at;
        long amount;
        long length;
        long fromAt;
        long toAt;
        /** Open: READ WRITE; Write: the data is Text rather than Bytes. */
        boolean flag;
        /** Initialize, CreateTemporary and Assign: Blob, Clob, Nclob or Bfile. */
        String lobKind;
        String directory;
        String filename;
        /** Write: the bytes, or the characters in `text`. */
        byte[] bytes;
        String text;

        LobOp(String op) {
            this.op = op;
        }
    }

    /** What a [`LobOp`] gives: `LobDone` of database.rs. */
    static final class LobDone {
        /** Nothing, Count, Flag, Data (bytes or text) or Names. */
        final String kind;
        final long count;
        final boolean flag;
        final byte[] bytes;
        final String text;
        final String directory;
        final String filename;

        private LobDone(String kind, long count, boolean flag, byte[] bytes, String text, String directory, String filename) {
            this.kind = kind;
            this.count = count;
            this.flag = flag;
            this.bytes = bytes;
            this.text = text;
            this.directory = directory;
            this.filename = filename;
        }

        static LobDone nothing() {
            return new LobDone("Nothing", 0, false, null, null, null, null);
        }

        static LobDone count(long n) {
            return new LobDone("Count", n, false, null, null, null, null);
        }

        static LobDone flag(boolean b) {
            return new LobDone("Flag", 0, b, null, null, null, null);
        }

        static LobDone bytes(byte[] b) {
            return new LobDone("Bytes", 0, false, b, null, null, null);
        }

        static LobDone text(String t) {
            return new LobDone("Text", 0, false, null, t, null, null);
        }

        static LobDone names(String directory, String filename) {
            return new LobDone("Names", 0, false, null, null, directory, filename);
        }
    }

    /** A LOB of the database which a locator holds: its object (oracle.sql.BLOB, CLOB, NCLOB or BFILE), its kind and connection. */
    record LobRef(String connection, Object lob, String kind) {
    }

    /** A locator of ALLOCATE before the connection where it is: its empty LOB is made when it connects. */
    record LobPending(long handle, String kind) {
    }

    /** A LOB of a row for the locator `handle`, or its absence (null) which takes the LOB away. */
    record LobKeep(long handle, String kind, Object lob) {
    }

    /** A LOB bind variable of a block of PL/SQL: the handle of its locator and the kind of its LOB. */
    record LobArg(long handle, String kind) {
    }

    /** Of `Database.warnings`: the rows came through DBMS_SQL (`Dbms`), which tells of no warning. */
    static final int NOT_TOLD = 0;

    /** `Database` */
    interface Database {
        void at(String connection);

        void connect(String user, String password, String using) throws Failed;

        long execute(String text, List<Bind> binds) throws Failed;

        /**
         * `Database::compiled_with_errors`: whether the last statement of `execute` made a unit of PL/SQL which does not compile, which the
         * database keeps as invalid with a warning, ORA-24344 of OCI (Database Error Messages 19). Taken.
         */
        default boolean compiledWithErrors() {
            return false;
        }

        long executeBlock(String text, List<Bound> binds) throws Failed;

        /** The rows which it processed, and the error which stopped it, null if none. */
        Many executeMany(String text, List<List<Bind>> rows);

        Returned returning(String text, List<Bind> binds, List<Returning> into) throws Failed;

        /**
         * `Database::open`: `locators` for each column of the query, whether it goes into a locator of a LOB; `nationals`, whether it
         * goes into a PIC N host variable, which gets it in the national character set (Pro*COBOL Developer's Guide 26, 14.8.5); `raws`,
         * whether it goes into a host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW, which gets a RAW column as its bytes
         * (Programmer's Guide 10.2, Table 4-9 on 4-31). `ahead`: the rows which it fetches with the execution, and with each FETCH which
         * finds none of them left (PREFETCH).
         */
        void open(String cursor, String text, List<Bind> binds, int ahead, boolean scrollable, List<Boolean> locators, List<Boolean> nationals, List<Boolean> raws) throws Failed;

        /**
         * `Database::nationals`: defines the columns of the cursor variable `cursor`, from which nothing has been fetched, which go into
         * PIC N host variables in the national character set (14.8.5), and those into RAW host variables as bytes; nothing for one which is
         * not open.
         */
        void nationals(String cursor, List<Boolean> nationals, List<Boolean> raws) throws Failed;

        List<Described> describe(String text) throws Failed;

        /** `Database::parse`: has the database parse a statement without executing it (PREPARE, Pro*COBOL Programmer's Guide 10.2, 9-14). */
        void parse(String text) throws Failed;

        /** `Database::connected`: ORA-01012 without a session at the connection in use. */
        void connected() throws Failed;

        /** `Database::scroll`: `into` for each column which goes into a locator of a LOB, null for the others. */
        Scrolled scroll(String cursor, Scroll to, List<LocatorSlot> into) throws Failed;

        /** `Database::fetch`: one which fails tells the rows before the failure (`Failed.rowsBefore`). */
        List<List<CobolDescription.Cell>> fetch(String cursor, int n, List<LocatorSlot> into) throws Failed;

        /**
         * `Database::warnings`: the numbers of the warnings which the database gave since this was asked last, 24344 or 24347; `NOT_TOLD`
         * where the driver does not tell whether there was one.
         */
        List<Integer> warnings();

        /** `Columns::types`: the names of the types of the columns of an open cursor; null where its FETCH has an error to tell, or is not known. */
        List<String> columnTypes(String cursor) throws Failed;

        /** `Columns::release`: the major version of the server. */
        int release() throws Failed;

        /** `Columns::decimal`: the decimal character of the session, the first of NLS_NUMERIC_CHARACTERS. */
        String decimalCharacter() throws Failed;

        /** `Database::lob`: a statement of LOBs. */
        LobDone lob(LobOp op) throws Failed;

        void close(String cursor) throws Failed;

        void commit() throws Failed;

        void rollback() throws Failed;

        void disconnect() throws Failed;

        /**
         * `InText::can_ask`: whether the user of the connection in use can have the database compile a block (`compiledOnly`), for which it needs
         * the right to execute DBMS_SQL; null where that was not asked yet (`CobolDatabase.canAsk`), and always for a database which keeps no answer.
         */
        default Boolean canAsk() {
            return null;
        }

        /** Keeps the answer of `CobolDatabase.canAsk` for the connection in use. */
        default void canAsk(boolean can) {
        }

        /** The ROWID of the last row which the last statement inserted, updated or deleted: `Database::last_rowid`. */
        String lastRowid();

        /** `Database::charset`: the character set of the database of the connection now; null without one. */
        default String charset() {
            return null;
        }

        /**
         * `Database::carries_bytes`: whether the texts of CHAR data come as the bytes of the character set of NLS_LANG
         * (`Value.chars`), as the connection now is to a database of that set, which keeps them as they are (GUID-372A5104).
         */
        default boolean carriesBytes() {
            return false;
        }

        /** `Database::charsets_differ`: whether NLS_LANG is not the character set of the database of the connection now. */
        default boolean charsetsDiffer() {
            return false;
        }

        /**
         * `Database::text_maybe_cut`: after a block or CALL, where NLS_LANG is not the database character set, the bytes of a value
         * of a text bind variable which may be one cut to the bind of the client, and the bytes of that bind (`Jdbc.cutGiven`); taken.
         * Null for the others.
         */
        default int[] textMaybeCut() {
            return null;
        }

        /**
         * `Database::national_maybe_cut` (USQ068): after a block or CALL, in any character set, the bytes in UTF-8 of a value of a national
         * bind variable which may be one cut to the bind of the client, and the bytes of that bind (`Jdbc.nationalGiven`); taken. Null
         * for the others.
         */
        default int[] nationalMaybeCut() {
            return null;
        }

        /**
         * Whether the bytes of host variables can go to the database as they are now (`carriesBytes`, or as RAWs in
         * UTL_RAW.CAST_TO_VARCHAR2 at a database in JA16SJIS, `Jdbc.sendsBytes`), so that bytes which are no character are kept
         * until it is known which bind variables go so (`CobolSql.sentChars`).
         */
        default boolean sendsSomeBytes() {
            return carriesBytes();
        }

        /** Whether the text of `b` goes to the database as the bytes of its host variable (`Bind.sent`), so that it is not refused. */
        default boolean sendsBytes(Bind b) {
            return carriesBytes() && b.sent != null;
        }

        /** The codes of the text of the statement which comes next (`Sql::codes`), for the log, which writes the text with them. */
        default void codes(CobolSql.Codes codes) {
        }
    }

    /** What `execute_many` gives. */
    record Many(long rows, Failed failed) {
    }

    /**
     * `database::open`: the database of `[database]`, before CONNECT. The interpreter of PL/SQL is not in Java (T0007). With the
     * system property cobaltite.database.log, each thing which is asked of the database is written into that file, as the Rust
     * does with the environment variable COBALTITE_DATABASE_LOG, so that a test sees that both send the same.
     */
    static Database open(CobolDescription.Description description) {
        CobolDescription.Database d = description.database;
        if (d.plsql().equals("interpreter")) {
            throw new CobolSql.Wrong("not supported in Java yet: plsql = \"interpreter\" of [database], as the interpreter of PL/SQL is not in the Java runtime");
        }
        // Only statements of `[database]` come here (`toTheDatabase`): with connect, as the blocks of plsql = "mock" are answered.
        SessionNls nls = sessionNls(description);
        // As the Rust built without its cargo feature "oracle": without the driver there is no database.
        try {
            Class.forName("oracle.jdbc.OracleDriver");
        } catch (ClassNotFoundException e) {
            throw new CobolSql.Wrong(WITHOUT_DRIVER);
        }
        Database database = new Jdbc(d.connect(), d.version(), CobolSql.rowidUsed, nls, textsCharsetName(description));
        String log = System.getProperty("cobaltite.database.log");
        return log == null ? database : new Logged(database, log, textsCharset(description));
    }

    /**
     * `database::Texts::of`: the character set of NLS_LANG of the description, in which the texts of the program go to the database;
     * null for UTF-8, where it tells none or one which is not supported.
     */
    static CobolSql.Charset textsCharset(CobolDescription.Description description) {
        for (Map.Entry<String, String> e : description.environment.entrySet()) {
            if (CobolSql.isSameVariable(e.getKey(), "NLS_LANG")) {
                if (e.getValue() == null) {
                    return CobolSql.Charset.US_ASCII;
                }
                try {
                    return CobolSql.Charset.ofNlsLang(e.getValue()).second;
                } catch (CobolDescription.Why why) {
                    return null;
                }
            }
        }
        return null;
    }

    /** The name of the character set of NLS_LANG of the description, as `textsCharset`; null where that is null. */
    static String textsCharsetName(CobolDescription.Description description) {
        for (Map.Entry<String, String> e : description.environment.entrySet()) {
            if (CobolSql.isSameVariable(e.getKey(), "NLS_LANG")) {
                if (e.getValue() == null) {
                    return "US7ASCII";
                }
                try {
                    return CobolSql.Charset.ofNlsLang(e.getValue()).first;
                } catch (CobolDescription.Why why) {
                    return null;
                }
            }
        }
        return null;
    }

    /** Why there is no database without the Oracle JDBC driver. */
    static final String WITHOUT_DRIVER = "not supported: the description of the input has connect of [database], but the Oracle JDBC driver (oracle.jdbc.OracleDriver, as in ojdbc11) is not on the class path";

    /** `SessionNls` of database.rs: the language and territory of each session, from NLS_LANG of the description of the input. */
    record SessionNls(String language, String territory) {
    }

    /** `NLS_LANG_PAGE` of database.rs. */
    private static final String NLS_LANG_PAGE = "Database Globalization Support Guide 19, \"Choosing a Locale with the NLS_LANG Environment Variable\", GUID-86A29834";

    /**
     * `session_nls` of database.rs; null for the values of the instance. The JDBC driver takes the locale of the JVM, not NLS_LANG
     * (Database Installation Guide 19, GUID-78A71337), so the session is set as OCI would set it (GUID-1344B558, GUID-86A29834).
     */
    static SessionNls sessionNls(CobolDescription.Description description) {
        String value = null;
        for (Map.Entry<String, String> e : description.environment.entrySet()) {
            if (CobolSql.isSameVariable(e.getKey(), "NLS_LANG")) {
                value = e.getValue();
                break;
            }
        }
        if (value == null) {
            return null;
        }
        int dot = value.lastIndexOf('.');
        String locale = CobolSql.trim(dot < 0 ? value : value.substring(0, dot));
        if (locale.isEmpty()) {
            return new SessionNls("AMERICAN", "AMERICA");
        }
        String withoutTerritory = "not supported: NLS_LANG = " + CobolSql.debug(value) + " without a territory, which is then \"derived from the language value\" ("
                + NLS_LANG_PAGE + "), but no guide says which territory that is: NLS_LANG has to be language_territory.charset, such as JAPANESE_JAPAN.JA16SJIS";
        int under = locale.indexOf('_');
        if (under < 0) {
            throw new CobolSql.Wrong(withoutTerritory);
        }
        String language = CobolSql.trim(locale.substring(0, under));
        String territory = CobolSql.trim(locale.substring(under + 1));
        if (territory.isEmpty()) {
            throw new CobolSql.Wrong(withoutTerritory);
        }
        if (language.isEmpty()) {
            language = "AMERICAN";
        }
        if (!oracleName(language) || !oracleName(territory)) {
            throw new CobolSql.Wrong("NLS_LANG = " + CobolSql.debug(value) + " has no language and territory of Oracle, whose names have letters and blanks only (Database "
                    + "Globalization Support Guide 19, Tables A-1 and A-3), as language_territory.charset (" + NLS_LANG_PAGE + ")");
        }
        return new SessionNls(CobolSql.asciiUpper(language), CobolSql.asciiUpper(territory));
    }

    /** The names of Oracle: letters and blanks, and digits and hyphens are taken too (`session_nls`). */
    private static boolean oracleName(String s) {
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            if (!(c >= 'A' && c <= 'Z' || c >= 'a' && c <= 'z' || c >= '0' && c <= '9' || c == ' ' || c == '-')) {
                return false;
            }
        }
        return true;
    }

    /** `session_block` of database.rs: the language and territory, or those of the instance, and the character set of the database. */
    static String sessionBlock(SessionNls nls) {
        String set = nls != null ? "L := '" + nls.language() + "'; T := '" + nls.territory() + "';"
                : "SELECT MAX(DECODE(PARAMETER, 'NLS_LANGUAGE', VALUE)), MAX(DECODE(PARAMETER, 'NLS_TERRITORY', VALUE)) INTO L, T FROM NLS_INSTANCE_PARAMETERS;";
        return "DECLARE L VARCHAR2(128); T VARCHAR2(128); BEGIN " + set + " EXECUTE IMMEDIATE 'ALTER SESSION SET NLS_LANGUAGE = ''' || L || ''' NLS_TERRITORY = ''' || T "
                + "|| ''''; SELECT VALUE INTO :CS FROM NLS_DATABASE_PARAMETERS WHERE PARAMETER = 'NLS_CHARACTERSET'; END;";
    }

    /** `variable_cursor`: the name of the cursor of the database of the cursor variable of a handle, unique in the run. */
    static String variableCursor(long handle) {
        return "cursor variable " + Long.toUnsignedString(handle);
    }

    // -- the text for the database (`database::bound`) ---------------------------------------------------------------

    /** `bound`: the text of a statement for the database, and the names of the host variables of its bind variables. */
    static CobolDescription.Pair<String, List<String>> bound(String text) {
        return boundText(text, CobolSql.isPlsqlBlock(text) || endsWithSemicolon(text), false, false);
    }

    /**
     * `bound_dynamic`: as `bound` for the text of dynamic SQL, which goes as the program has it: that of a stored unit keeps its end, and
     * the names after the colons of a trigger, `:NEW.A` or `:OLD.A`, are no bind variables but its rows (PL/SQL Language Reference 19,
     * ch. 10, "Correlation Names and Pseudorecords"). Also in a block each appearance of a place-holder is a bind variable of its own
     * (Pro*COBOL Programmer's Guide 10.2, 9-22). INTO of a CALL is part of the statement, and its host variable one of USING (6-16, 9-22);
     * that of a query is left out.
     */
    static CobolDescription.Pair<String, List<String>> boundDynamic(String text) {
        if (makesTrigger(text)) {
            return new CobolDescription.Pair<>(text, new ArrayList<>());
        }
        return boundText(text, CobolSql.isPlsqlBlock(text), CobolSql.isCall(text), true);
    }

    /** {@link #boundDynamic} for PREPARE, which only parses the text: the INTO of RETURNING stays, without which it is ORA-00925. */
    static String parsedDynamic(String text) {
        if (makesTrigger(text)) {
            return text;
        }
        List<String> words = CobolDescription.words(text);
        boolean query = words.isEmpty() || words.get(0).equals("SELECT") || words.get(0).equals("WITH");
        return boundText(text, CobolSql.isPlsqlBlock(text), !query, true).first;
    }

    /** `makes_trigger`: whether the text of a dynamic statement creates a trigger, whose `:NEW` and `:OLD` are no bind variables. */
    static boolean makesTrigger(String text) {
        return "Trigger".equals(storedUnit(CobolDescription.words(text)));
    }

    private static CobolDescription.Pair<String, List<String>> boundText(String text, boolean block, boolean intoStays, boolean each) {
        int[] chars = text.codePoints().toArray();
        StringBuilder out = new StringBuilder(text.length());
        int i = 0;
        int depth = 0;
        List<String> names = new ArrayList<>();
        while (i < chars.length) {
            int c = chars[i];
            if (c == '\'' || c == '"') {
                int j = quoteEnd(chars, i);
                append(out, chars, i, j);
                i = j;
            } else if (c == '(') {
                depth += 1;
                out.appendCodePoint(c);
                i += 1;
            } else if (c == ')') {
                depth = Math.max(depth - 1, 0);
                out.appendCodePoint(c);
                i += 1;
            } else if (c == ':' && i + 1 < chars.length && isName(chars[i + 1]) && chars[i + 1] != '-') {
                int end = name(chars, i + 1);
                String name = upper(new String(chars, i + 1, end - i - 1));
                int n = block && !each ? names.indexOf(name) + 1 : 0;
                if (n == 0) {
                    names.add(name);
                    n = names.size();
                }
                out.append(':').append(n);
                i = host(chars, i, each);
                // A range: Oracle takes `:1..:2` for no range (PLS-00103), but `:1 ..:2`.
                if (i + 1 < chars.length && chars[i] == '.' && chars[i + 1] == '.') {
                    out.append(' ');
                }
            } else if (!block && !intoStays && depth == 0 && isWord(chars, i, "INTO")) {
                int j = i + 4;
                int hosts = 0;
                while (true) {
                    while (j < chars.length && (Character.isWhitespace(chars[j]) || chars[j] == ',')) {
                        j += 1;
                    }
                    if (j >= chars.length || chars[j] != ':') {
                        break;
                    }
                    j = host(chars, j, each);
                    hosts += 1;
                }
                if (hosts == 0) {
                    out.append("INTO");
                    i += 4;
                } else {
                    i = j;
                    out.append(' ');
                }
            } else {
                boolean wordStart = i == 0 || !isName(chars[i - 1]);
                if (wordStart && isName(c)) {
                    int end = i;
                    while (end < chars.length && isName(chars[end])) {
                        end += 1;
                    }
                    append(out, chars, i, end);
                    i = end;
                } else {
                    out.appendCodePoint(c);
                    i += 1;
                }
            }
        }
        if (block && !out.toString().stripTrailing().endsWith(";")) {
            out.append(';');
        }
        return new CobolDescription.Pair<>(out.toString(), names);
    }

    private static void append(StringBuilder out, int[] chars, int from, int to) {
        for (int k = from; k < to; k++) {
            out.appendCodePoint(chars[k]);
        }
    }

    /** The upper case of Rust's `to_uppercase`, which is that of Unicode without a locale. */
    private static String upper(String s) {
        return s.toUpperCase(java.util.Locale.ROOT);
    }

    private static boolean isName(int c) {
        return c < 0x80 && (Character.isLetterOrDigit(c) || c == '-' || c == '_' || c == '$' || c == '#') || c >= 0x80;
    }

    /** A host variable, with its indicator: where it ends. */
    private static int host(int[] chars, int i, boolean each) {
        i = name(chars, i + 1);
        // :X:I, or :X INDICATOR :I (Pro*COBOL Programmer's Guide 10.2, 4-19).
        if (i < chars.length && chars[i] == ':' && i + 1 < chars.length && isName(chars[i + 1])) {
            return name(chars, i + 1);
        }
        int j = i;
        while (j < chars.length && Character.isWhitespace(chars[j])) {
            j += 1;
        }
        // :X :I, of a static statement: the indicator is "prefixed with a colon and appended to its associated host variable" (2-5), and the
        // parts of a statement can have blanks between them. In the text of dynamic SQL each is a place-holder.
        if (!each && j + 1 < chars.length && chars[j] == ':' && isName(chars[j + 1]) && chars[j + 1] != '-') {
            return name(chars, j + 1);
        }
        int end = j;
        while (end < chars.length && isName(chars[end])) {
            end += 1;
        }
        String word = new String(chars, j, end - j);
        if (word.equalsIgnoreCase("INDICATOR") && asciiEquals(word, "INDICATOR")) {
            int k = end;
            while (k < chars.length && Character.isWhitespace(chars[k])) {
                k += 1;
            }
            if (k < chars.length && chars[k] == ':') {
                return name(chars, k + 1);
            }
        }
        return i;
    }

    private static boolean asciiEquals(String a, String b) {
        if (a.length() != b.length()) {
            return false;
        }
        for (int k = 0; k < a.length(); k++) {
            char x = a.charAt(k);
            char y = b.charAt(k);
            if (x != y && !(x < 0x80 && y < 0x80 && Character.toUpperCase(x) == Character.toUpperCase(y))) {
                return false;
            }
        }
        return true;
    }

    /**
     * `host_name_end`: where the name of a host variable, qualified or not, ends which begins at `start`, after its colon. The two dots of a range do not
     * belong to it, as in `FORALL i IN :lower..:upper` (PL/SQL Language Reference 19, Example 12-28), nor a hyphen at the end, the sign in `:A-:B`.
     */
    private static int name(int[] chars, int start) {
        int i = start;
        while (i < chars.length && (isName(chars[i]) || chars[i] == '.' && i + 1 < chars.length && isName(chars[i + 1]) && chars[i + 1] != '-')) {
            i += 1;
        }
        while (i > start && chars[i - 1] == '-') {
            i -= 1;
        }
        return i;
    }

    /**
     * `stored_unit`: the unit of PL/SQL which `CREATE [OR REPLACE] [EDITIONABLE | NONEDITIONABLE]` makes: "Subprogram" for a PROCEDURE,
     * FUNCTION, PACKAGE or PACKAGE BODY, "Trigger", "Type" or "TypeBody"; null for any other text.
     */
    private static String storedUnit(List<String> w) {
        if (w.isEmpty() || !w.get(0).equals("CREATE")) {
            return null;
        }
        int i = 1;
        if (w.size() > i + 1 && w.get(i).equals("OR") && w.get(i + 1).equals("REPLACE")) {
            i += 2;
        }
        if (w.size() > i && (w.get(i).equals("EDITIONABLE") || w.get(i).equals("NONEDITIONABLE"))) {
            i += 1;
        }
        if (w.size() <= i) {
            return null;
        }
        return switch (w.get(i)) {
            case "PROCEDURE", "FUNCTION", "PACKAGE" -> "Subprogram";
            case "TRIGGER" -> "Trigger";
            case "TYPE" -> w.size() > i + 1 && w.get(i + 1).equals("BODY") ? "TypeBody" : "Type";
            default -> null;
        };
    }

    /**
     * `ends_with_semicolon`: whether the text of a static statement creates a unit of PL/SQL which ends with the semicolon of its last
     * END (Pro*COBOL Programmer's Guide 10.2, 6-15, 6-16), which the grammar leaves outside the statement. Without it Oracle Database Free
     * 23.26.4 makes an invalid unit, but not of a TYPE, and it takes a trigger whose body is CALL only without it.
     */
    static boolean endsWithSemicolon(String text) {
        List<String> w = CobolDescription.words(text);
        String unit = storedUnit(w);
        if (unit == null || unit.equals("Type")) {
            return false;
        }
        if (unit.equals("Trigger")) {
            // `trigger_block`: a block or a compound trigger, not CALL, by the words after the ON of its event, outside of parentheses.
            int depth = 0;
            boolean on = false;
            for (int k = 0; k < w.size(); k++) {
                String one = w.get(k);
                if (one.equals("(")) {
                    depth++;
                } else if (one.equals(")")) {
                    depth = Math.max(depth - 1, 0);
                } else if (depth == 0 && one.equals("ON")) {
                    on = true;
                } else if (depth == 0 && on && (one.equals("BEGIN") || one.equals("DECLARE")
                        || one.equals("COMPOUND") && k + 1 < w.size() && w.get(k + 1).equals("TRIGGER"))) {
                    return true;
                }
            }
            return false;
        }
        return true;
    }

    /** `makes_subprogram`: whether `text` creates a procedure, function, package or package body, which SQLWARN5 is for (10.2, 8-9). */
    static boolean makesSubprogram(String text) {
        return "Subprogram".equals(storedUnit(CobolDescription.words(text)));
    }

    /** `is_word` */
    private static boolean isWord(int[] chars, int i, String word) {
        int n = word.length();
        if (i > 0 && wordChar(chars[i - 1]) || chars.length < i + n) {
            return false;
        }
        for (int k = 0; k < n; k++) {
            int c = chars[i + k];
            if (c >= 0x80 || Character.toUpperCase(c) != word.charAt(k)) {
                return false;
            }
        }
        return i + n >= chars.length || !wordChar(chars[i + n]);
    }

    private static boolean wordChar(int c) {
        return c < 0x80 && (Character.isLetterOrDigit(c) || c == '-' || c == '_');
    }

    // -- numbers and states ---------------------------------------------------------------------------------------------

    /** `oracle_value`: a NUMBER of Oracle as the client gives it as a text, with all its digits; null if it is no such number. */
    static CobolDescription.Value oracleValue(String text) {
        BigDecimal n = oracleNumber(text);
        if (n != null) {
            return CobolDescription.Value.number(n);
        }
        n = longNumber(text);
        return n == null ? null : CobolDescription.Value.longNumber(n);
    }

    /**
     * `long_number`: a NUMBER of Oracle with all its digits: up to 20 digits of base 100, which are pairs of decimal digits from the point
     * to both sides, so 39 or 40 decimal digits (SQL Language Reference 10.2, 2-10), from 1.0 x 10^-130 to below 1.0 x 10^126; null for 0, and
     * if it is no such number.
     */
    static BigDecimal longNumber(String text) {
        BigDecimal n;
        try {
            n = new BigDecimal(text.strip()).stripTrailingZeros();
        } catch (ArithmeticException | NumberFormatException e) {
            return null;
        }
        // Where the point is, from the left of the digits; the first digit is alone in its pair where a pair ends at an odd place.
        long point = (long) n.precision() - n.scale();
        long alone = Math.floorMod(point, 2L);
        return n.signum() == 0 || point < -129 || point > 126 || n.precision() + alone > 40 ? null : n;
    }

    /** `is_in_range`: whether a number written as a text is 0 or from 1.0 x 10^-130 to below 1.0 x 10^126 without its sign (23, 2-12). */
    static boolean isInRange(String text) {
        BigDecimal n;
        try {
            n = new BigDecimal(text);
        } catch (NumberFormatException e) {
            return false;
        }
        long point = (long) n.precision() - n.scale();
        return n.signum() == 0 || point >= -129 && point <= 126;
    }

    /** `oracle_number`: a NUMBER of Oracle of up to 38 digits as the client gives it as a text; null if it is no such number. */
    static BigDecimal oracleNumber(String text) {
        String t = text.strip();
        boolean negative = false;
        if (t.startsWith("-")) {
            negative = true;
            t = t.substring(1);
        } else if (t.startsWith("+")) {
            t = t.substring(1);
        }
        String mantissa = t;
        long exponent = 0;
        int e = Math.max(t.indexOf('E'), t.indexOf('e'));
        if (e >= 0) {
            mantissa = t.substring(0, e);
            String x = t.substring(e + 1);
            if (!x.matches("[+-]?[0-9]+")) {
                return null;
            }
            try {
                exponent = Integer.parseInt(x.startsWith("+") ? x.substring(1) : x);
            } catch (NumberFormatException ex) {
                return null;
            }
        }
        int point = mantissa.indexOf('.');
        String before = point < 0 ? mantissa : mantissa.substring(0, point);
        String after = point < 0 ? "" : mantissa.substring(point + 1);
        if (before.isEmpty() && after.isEmpty() || !(before + after).matches("[0-9]*")) {
            return null;
        }
        String digits = (before + after).replaceFirst("^0+", "");
        long scale = after.length() - exponent;
        if (digits.isEmpty()) {
            return BigDecimal.ZERO;
        }
        while (digits.length() > 38 && digits.endsWith("0")) {
            digits = digits.substring(0, digits.length() - 1);
            scale -= 1;
        }
        if (digits.length() > 38) {
            return null;
        }
        if (scale < 0 && digits.length() - scale <= 38) {
            digits = digits + "0".repeat((int) -scale);
            scale = 0;
        }
        if (scale < Integer.MIN_VALUE || scale > Integer.MAX_VALUE) {
            return null;
        }
        BigInteger value = new BigInteger(digits);
        return new BigDecimal(negative ? value.negate() : value, (int) scale);
    }

    private static final int[][] SINGLE = {{0, 0}, {1095, 2000}, {1403, 2000}, {1427, 21000}, {1401, 22001}, {1406, 22001}, {1405, 22002},
        {1426, 22003}, {1438, 22003}, {1455, 22003}, {1457, 22003}, {1476, 22012}, {911, 22019}, {1425, 22019}, {1411, 22022},
        {1025, 22023}, {1488, 22023}, {1424, 22025}, {1400, 23000}, {1, 23000}, {1410, 24000}, {8006, 24000}, {22, 42000},
        {251, 42000}, {1031, 42000}, {1402, 44000}};

    private static final Object[][] RANGES = {{1479, 1480, "22024"}, {1001, 1003, "24000"}, {2091, 2092, "40000"}, {2290, 2299, "23000"},
        {1490, 1493, "42000"}, {2420, 2424, "42000"}, {4000, 4019, "22023"}, {3000, 3099, "0A000"}, {1800, 1899, "22008"},
        {900, 999, "42000"}, {1700, 1799, "42000"}, {1900, 2099, "42000"}, {2140, 2289, "42000"}, {2450, 2499, "42000"},
        {3276, 3299, "42000"}, {4040, 4059, "42000"}, {4070, 4099, "42000"}, {370, 429, "60000"}, {600, 899, "60000"},
        {6430, 6449, "60000"}, {7200, 7999, "60000"}, {9700, 9999, "60000"}, {18, 35, "61000"}, {50, 68, "61000"},
        {2376, 2399, "61000"}, {4020, 4039, "61000"}, {100, 120, "62000"}, {440, 569, "62000"}, {150, 159, "63000"},
        {2700, 2899, "63000"}, {3100, 3199, "63000"}, {6200, 6249, "63000"}, {200, 369, "64000"}, {1100, 1250, "64000"},
        {6500, 6599, "65000"}, {6000, 6149, "66000"}, {6250, 6429, "66000"}, {6600, 6999, "66000"}, {12100, 12299, "66000"},
        {12500, 12599, "66000"}, {430, 439, "67000"}, {570, 599, "69000"}, {7000, 7199, "69000"}, {1000, 1099, "72000"},
        {1401, 1489, "72000"}, {1495, 1499, "72000"}, {1500, 1699, "72000"}, {2400, 2419, "72000"}, {2425, 2449, "72000"},
        {4060, 4069, "72000"}, {8000, 8190, "72000"}, {12000, 12019, "72000"}, {12300, 12499, "72000"}, {12700, 21999, "72000"},
        {10000, 10999, "90000"}};

    /** `state_of_ora`: the SQLSTATE of an error of the database, by Table 8-4 of the Pro*COBOL Programmer's Guide. */
    static String stateOfOra(int code) {
        for (int[] s : SINGLE) {
            if (s[0] == code) {
                return String.format(java.util.Locale.ROOT, "%05d", s[1]);
            }
        }
        String state = "99999";
        int width = Integer.MAX_VALUE;
        for (Object[] r : RANGES) {
            int from = (Integer) r[0];
            int to = (Integer) r[1];
            if (from <= code && code <= to && to - from < width) {
                width = to - from;
                state = (String) r[2];
            }
        }
        return state;
    }

    // -- JDBC (in place of `oracle.rs`) ----------------------------------------------------------------------------------

    /** The characters of a text bind variable, as `TEXT_BIND` of oracle.rs. */
    static final int TEXT_BIND = 8191;

    /** The bytes of UTF-8 of the bind of the client for a national text, as `NATIONAL_BIND` of oracle.rs: 8191 characters of 4 bytes. */
    static final int NATIONAL_BIND = 4 * TEXT_BIND;

    /**
     * The sets of NLS_LANG in which run (with NLS_NCHAR in AL16UTF16, which a PIC N host variable needs) got a national value longer than
     * `NATIONAL_BIND` bytes of UTF-8 back cut to the whole characters within them, as `Jdbc.nationalGiven` cuts it: 16383 characters
     * U+30A2 came back as 10921 from Oracle Database Free 23.26.4 (T0535, `a_national_bind_cut_usq068_with_the_database_t0535`). Other
     * sets are not measured.
     */
    static final java.util.Set<String> NATIONAL_CUT_SETS = java.util.Set.of("AL32UTF8", "US7ASCII", "UTF8", "JA16SJIS");

    /**
     * The characters of the local variable of a national text in a wrapped block: the 32767 bytes of an NVARCHAR2 of PL/SQL in
     * AL16UTF16, which run has through OCI (16383 characters of ASCII come back whole, 16384 are ORA-06502; Oracle Database Free
     * 23.26.4, T0535).
     */
    static final int NATIONAL_LOCAL = 16383;

    /** The characters of an element of a host table of VARCHAR2 in a block, as `TABLE_TEXT` of oracle.rs. */
    static final int TABLE_TEXT = 8000;

    /** `client_bind` of interpreted.rs: the bytes of the bind of the client for a text, 8191 characters of NLS_LANG `client` (null: AL32UTF8). */
    static int clientBind(String client) {
        return switch (CobolSql.asciiUpper(client == null ? "AL32UTF8" : client.trim())) {
            case "AL32UTF8" -> 32764;
            case "UTF8", "JA16EUC", "JA16EUCTILDE" -> 24573;
            case "JA16SJIS", "JA16SJISTILDE" -> 16382;
            case "US7ASCII" -> 8191;
            // NLS_LANG has one of the sets above (`Charset::of_nls_lang` refuses AL16UTF16); were it another, every value would count as cut.
            default -> 0;
        };
    }

    /** `NATIONAL_WIDEST` of oracle.rs: the bytes of a character of UTF-8 at most, in which the client sizes the buffer of an NVARCHAR2. */
    static final int NATIONAL_WIDEST = 4;

    /** `DPI_MAX_BASIC_BUFFER_SIZE` of oracle.rs: the most bytes of a buffer of ODPI-C which is not dynamic. */
    static final int DPI_MAX_BASIC_BUFFER_SIZE = 32767;

    /**
     * `text_chars` of oracle.rs (T0551): the characters of the VARCHAR2 (NVARCHAR2 with `widest` 4) with which run sends a text of
     * `bytes` bytes, in a set whose characters have up to `widest` bytes: `TEXT_BIND` where they fit them, else the most within the
     * 32767 bytes of a buffer which is not dynamic, else as many as they need (a dynamic buffer, a LONG for the database).
     */
    static int textChars(long bytes, int widest) {
        widest = Math.max(widest, 1);
        if (bytes <= (long) TEXT_BIND * widest) {
            return TEXT_BIND;
        }
        int most = DPI_MAX_BASIC_BUFFER_SIZE / widest;
        if (bytes <= (long) most * widest) {
            return most;
        }
        return (int) Math.min((bytes + widest - 1) / widest, Integer.MAX_VALUE / widest);
    }

    /**
     * `given_bytes` of sizes.rs (T0571, T0908): the bytes of the bind of a text in a block of PL/SQL or CALL, by the larger of its `bytes`
     * and the `declared` length of its host variable (Pro*COBOL Programmer's Guide 10.2, VARCHAR2 on 4-7 and 4-8), of which no more
     * counts than the 32767 bytes of a buffer which is not dynamic: `TEXT_BIND` characters where it fits them, else those 32767 bytes, else
     * a LONG of as many characters as it needs.
     */
    static int givenBytes(long bytes, long declared, int widest) {
        widest = Math.max(widest, 1);
        long needed = Math.max(bytes, Math.min(declared, DPI_MAX_BASIC_BUFFER_SIZE));
        if (needed > (long) TEXT_BIND * widest && needed <= DPI_MAX_BASIC_BUFFER_SIZE) {
            return DPI_MAX_BASIC_BUFFER_SIZE;
        }
        return textChars(needed, widest) * widest;
    }

    /**
     * `table_size` of sizes.rs (T0569, T0908) for a host table of VARCHAR2 in a block whose longest element has `longest` bytes and whose
     * elements have the `declared` length: the bytes of an element, those of `TABLE_TEXT` characters, or where they are too few 32767;
     * 0 where the longest element has more than these.
     */
    static int tableBytes(long longest, long declared, int widest) {
        widest = Math.max(widest, 1);
        int most = DPI_MAX_BASIC_BUFFER_SIZE;
        if (longest > most) {
            return 0;
        }
        return Math.max(longest, Math.min(declared, most)) <= (long) TABLE_TEXT * widest ? TABLE_TEXT * widest : most;
    }

    /** `long_element` of oracle.rs (T0569): the refusal of the element `j` of the host table of the bind variable `i` (both from 1). */
    static String longElement(int i, int j, long bytes, int most) {
        return "not supported with a database yet: the element " + j + " of the host table of the bind variable " + i + " of a block of PL/SQL has " + bytes
                + " bytes, more than the " + most + " of an element of a PL/SQL table of VARCHAR2 or CHAR"
                + " (PL/SQL Language Reference 19, \"VARCHAR2 Data Type\")";
    }

    /** The most bytes of an element of a PL/SQL table which the runtime asks of the JDBC driver (`setPlsqlIndexTable`, T0569). */
    static final int DRIVER_ELEMENT = 32766;

    /** What the error -20999 of a wrapped block says, before the number of the bind variable, where an element is longer than `DRIVER_ELEMENT`. */
    static final String OVER_DRIVER = "COBALTITE_OVER_DRIVER ";

    /**
     * T0908: the refusal of a block which gave an element of the host table of a bind variable more bytes than the driver gives back, by the
     * `message` of the error with which its wrapping ended (`OVER_DRIVER`), so that nothing of it since its last COMMIT is done; null for another error.
     */
    static String givenOverDriver(int code, String message) {
        int at = code == 20999 && message != null ? message.indexOf("ORA-20999: " + OVER_DRIVER) : -1;
        if (at < 0) {
            return null;
        }
        String k = message.substring(at + ("ORA-20999: " + OVER_DRIVER).length()).split("\\D", 2)[0];
        return "not supported in Java yet: a block of PL/SQL gave an element of the host table of the bind variable " + k + " more than the " + DRIVER_ELEMENT
                + " bytes with which the runtime gets an element of a PL/SQL table from the JDBC driver; what the block did since its last COMMIT is taken back";
    }

    /**
     * `given_too_long_text` of oracle.rs (T0533): the refusal of a value which a block or CALL gave a text bind variable, of more than the
     * `plsql` bytes which PL/SQL has for the bind of the client, a VARCHAR2 of `chars` characters in NLS_LANG `set` (`Jdbc.cutGiven`).
     */
    static String givenTooLongText(int plsql, int chars, String set) {
        return "not supported with a database yet: the block or CALL gave a text bind variable a value of more than the " + plsql + " bytes which"
                + " PL/SQL has for the bind with which Cobaltite sends a text, a VARCHAR2 of " + chars + " characters of " + set + ", at a database in another"
                + " character set, which the Oracle client does not give back (DPI-1037 with ORA-01406); the OCI Programmer's Guide leaves the"
                + " size of a bind open (19c, GUID-2A4C92CD)";
    }

    /**
     * T0605: the refusal of the national bind variable `at` (from 1) whose value has `units` UTF-16 code units, more than the 16383 of
     * the 32767 bytes of a VARCHAR2 in AL16UTF16. run sends it as an NVARCHAR2 (`Oracle::bound`), which Oracle Database Free 23.26.4
     * refuses with ORA-01460 in a query or block and ORA-01461 in an INSERT, whether it shares the cursor or not; the JDBC driver sends
     * the setNString as a LONG, whose INSERT into a LONG column gave a row on a first parse and ORA-01401 on a cursor which Oracle
     * shared with a shorter value, and ORA-06502 in a block (`a_shared_cursor_with_binds_of_other_lengths_t0605` of cli tests/oracle.rs).
     */
    static String nationalOverUtf16(int at, int units) {
        return "not supported in Java yet: the value of the national bind variable " + at + " has " + units + " UTF-16 code units, more than"
                + " the 16383 of 32767 bytes of AL16UTF16, which run sends as an NVARCHAR2 that Oracle refuses (ORA-01460 or ORA-01461), while"
                + " the JDBC driver sends it as a LONG, whose result depends on whether Oracle shares the cursor of the statement (T0605)";
    }

    /**
     * T0605: the refusal of the CHARF bind variable `at` (from 1) of a block or CALL whose value has `bytes` bytes, more than the 32767
     * of a VARCHAR2 of PL/SQL. run sends it as a LONG, of which PL/SQL gives the LENGTH, and ORA-22998 for the LENGTHB; the local
     * VARCHAR2 of the block of Java (`wrapped`) would give ORA-06502 (`a_text_in_the_set_of_the_database_t0605` of cli tests/oracle.rs).
     */
    static String charfOverPlsql(int at, long bytes) {
        return "not supported in Java yet: the value of the CHARF bind variable " + at + " of a block of PL/SQL or CALL has " + bytes + " bytes, more than"
                + " the 32767 of a VARCHAR2 of PL/SQL, so that run sends it as a LONG, while Java has the text of a block in a local VARCHAR2 of at"
                + " most 32767 bytes (T0605)";
    }

    /**
     * T0605: the refusal of the text bind variable `at` (from 1) whose bind in run has at most 32767 bytes, but whose value has `bytes`
     * bytes, more than those, in the character set `set` of the database, such as 10926 half-width Katakana of JA16SJIS, 32778 bytes of
     * AL32UTF8. Oracle refuses the bind of run everywhere (ORA-01460 in a query or block, ORA-01461 in an INSERT), but takes that of
     * the JDBC driver into a LONG or CLOB column, and a block of Java, which has the text in a local variable (`wrapped`), ends with
     * ORA-06502 (`a_text_in_the_set_of_the_database_t0605` of cli tests/oracle.rs).
     */
    static String convertedOver(int at, long bytes, String set) {
        return "not supported in Java yet: the value of the text bind variable " + at + " has " + bytes + " bytes in the character set of the"
                + " database, " + set + ", more than 32767, for which Oracle refuses the bind of run (ORA-01460 or ORA-01461), while it takes that of the"
                + " JDBC driver into a LONG or CLOB column and gives ORA-06502 for it in a block (T0605)";
    }

    /**
     * `text_bind` of interpreted.rs, where NLS_LANG `client` (null: AL32UTF8) is not the set `database`: the bytes which PL/SQL has for
     * a text bind variable of OCI, measured on Oracle Database Free 23.26.4 at a database in AL32UTF8 and in JA16SJIS; null for a
     * database in another set, which is not measured.
     */
    static Integer textBind(String client, String database) {
        int times = timesIn(database);
        return times == 0 || clientBind(client) == 0 ? null : Math.min(clientBind(client) * times, 32767);
    }

    /** The bytes which Oracle has in the set `database` for each byte of a bind of the client in another set (`textBind`); 0 for one which is not measured. */
    private static int timesIn(String database) {
        return switch (CobolSql.asciiUpper(database == null ? "" : database.trim())) {
            case "AL32UTF8" -> 3;
            case "JA16SJIS" -> 2;
            default -> 0;
        };
    }

    /** The most bytes of a VARCHAR2 of SQL with MAX_STRING_SIZE=STANDARD (SQL Language Reference 23, "Data Types"). */
    private static final int SQL_TEXT = 4000;

    /** The bytes which `Jdbc.sizeBinds` gives a text bind variable: those of TEXT_BIND characters of AL32UTF8, as run has. */
    private static final int CLIENT_BIND = 32764;

    /** `is_for_update` of sql.rs: whether the query `text` has a FOR UPDATE clause (Pro*COBOL Programmer's Guide 10.2, 3-15). */
    static boolean isForUpdate(String text) {
        List<String> w = CobolDescription.words(text);
        for (int i = 0; i + 1 < w.size(); i++) {
            if (w.get(i).equals("FOR") && w.get(i + 1).equals("UPDATE")) {
                return true;
            }
        }
        return false;
    }

    /** `OracleTypes.FIXED_CHAR`, which java.sql.Types does not have. */
    private static final int FIXED_CHAR = 999;

    /**
     * A statement of SQL as it goes to the driver (`Jdbc.sent`): its text, which bind variables of the statement go as RAWs (`asBytes`),
     * the bytes of the CHAR to which each is cast, or 0, and which of those are in an NVL with an empty text of a longer bind (`wide`).
     */
    record Sent(String text, boolean[] bytes, int[] fixed, boolean[] wide) {
        /** Whether the bind variable `i` (from 0) has an empty text beside it, of a bind variable of its own (`asBytes`). */
        boolean empty(int i) {
            return bytes[i] && fixed[i] == 0 || wide[i];
        }

        /** The place (from 1) of the bind variable `i` (from 0) in the text, or of the one after the last. */
        int place(int i) {
            int place = i + 1;
            for (int k = 0; k < i; k++) {
                place += empty(k) ? 1 : 0;
            }
            return place;
        }
    }

    /**
     * `Oracle::cut_given`: whether a text which a block gave back may be one cut to the bind of the client (`clientBind`): with more
     * bytes in NLS_LANG `client` (null: AL32UTF8) than that bind less those of the widest character of the set. A character which the
     * set does not have counts with one byte, that of the replacement character which Oracle gives for it ("?").
     */
    static boolean mayBeCut(String value, String client) {
        return mayBeCut(value, client, clientBind(client));
    }

    /** `mayBeCut` for a bind of the client of `bind` bytes, as run sized it (`Jdbc.sizes`, T0551). */
    static boolean mayBeCut(String value, String client, int bind) {
        int widest = clientBind(client) / TEXT_BIND;
        return bytesIn(value, client, 1) + widest > bind;
    }

    /** What OCI gives back of `value` in the bind of the client of `bind` bytes in `client` (null: AL32UTF8): its whole characters within them. */
    static String cutTo(String value, String client, int bind) {
        long n = 0;
        int i = 0;
        while (i < value.length()) {
            int c = value.codePointAt(i);
            long more = bytesIn(new String(Character.toChars(c)), client, 1);
            if (n + more > bind) {
                break;
            }
            n += more;
            i += Character.charCount(c);
        }
        return value.substring(0, i);
    }

    /** The bytes of `value` in the set `set` (null: AL32UTF8); a character which it does not have with the 4 bytes of the widest. */
    static long bytesIn(String value, String set) {
        return bytesIn(value, set, 4);
    }

    private static long bytesIn(String value, String set, int missing) {
        if (set == null || set.trim().equalsIgnoreCase("AL32UTF8")) {
            return value.getBytes(java.nio.charset.StandardCharsets.UTF_8).length;
        }
        CobolSql.Charset charset;
        try {
            charset = CobolSql.Charset.of(set);
        } catch (CobolDescription.Why w) {
            return (long) value.codePointCount(0, value.length()) * missing;
        }
        long n = 0;
        for (int i = 0; i < value.length(); ) {
            int c = value.codePointAt(i);
            i += Character.charCount(c);
            try {
                n += charset.encodeChar(c).length;
            } catch (CobolDescription.Why w) {
                n += missing;
            }
        }
        return n;
    }

    /**
     * An open cursor: its statement and rows, and the connection where it was opened; `nationals`, the columns which it gets in the
     * national character set (`forRows`); `raw`, how the query was wrapped for the bytes of its CHAR data, or null; `variable`, a
     * cursor variable which a block opened, whose columns are not defined (`convertedCell`); `dbms`, a cursor of DBMS_SQL whose rows
     * come by blocks of PL/SQL (`Dbms`), for which `rows` and `statement` are null.
     */
    /** `hexed`: as `OpenCursor::hexed` of oracle.rs, the RAW columns which OPEN defined as texts and which a FETCH into a descriptor now puts into items of a RAW type. */
    private record Open(String connection, Statement statement, ResultSet rows, List<Boolean> nationals, List<Boolean> raws, Raw raw, boolean variable, Dbms dbms, List<Boolean> hexed) {
        Open(String connection, Statement statement, ResultSet rows, List<Boolean> nationals, List<Boolean> raws, Raw raw, boolean variable, Dbms dbms) {
            this(connection, statement, rows, nationals, raws, raw, variable, dbms, List.of());
        }
    }

    /**
     * A cursor of DBMS_SQL on the connection `c`, of the number `number`, whose columns have the types `types` of DESCRIBE_COLUMNS
     * (1 VARCHAR2, 2 NUMBER, 8 LONG, 96 CHAR): the rows of a query with a LONG column, or of a cursor variable, at a connection of
     * `RAW_ROUTE` (JA16SJIS), where the JDBC driver gives CHAR data only as characters, from which the server has dropped a first
     * byte of a code at the end (GUID-B53EF51C), and no wrap of SQL reaches them: a LONG is in no function of SQL, and the query of a
     * cursor variable is in the block which opened it. PL/SQL has the bytes, and gives each text as UTL_RAW.CAST_TO_RAW of it
     * (`dbmsFetched`, T0357). `done` after FETCH_ROWS found no row, after which DBMS_SQL would raise ORA-01002 (measured with
     * Oracle Free 23.26.4), where a ResultSet of JDBC only has no more rows.
     */
    static final class Dbms {
        final Connection c;
        final long number;
        final int[] types;
        boolean done;

        Dbms(Connection c, long number, int[] types) {
            this.c = c;
            this.number = number;
            this.types = types;
        }
    }

    /** `Oracle` of oracle.rs, by JDBC. */
    static final class Jdbc implements Database {
        private final String connect;
        /** The major version of `kind = "oracle:23"`, which the server has to have; null for `kind = "oracle"`. */
        private final Integer version;
        private final Map<String, Connection> connections = new HashMap<>();
        private String current = "";
        /** The answers of `CobolDatabase.canAsk`, by the names of the connections. */
        private final Map<String, Boolean> canAsk = new HashMap<>();
        private final Map<String, Open> cursors = new HashMap<>();
        /** Whether the program calls SQLROWIDGET: only then are the ROWIDs of INSERT ... VALUES and UPDATE asked for. */
        private final boolean rowidUsed;
        /** The ROWID of the last row which the last INSERT, UPDATE or DELETE gave, as OCI_ATTR_ROWID; null if none. */
        private String rowid;
        /** The LOB of each locator of the program which has one, by its handle, with the connection where it was got. */
        private final Map<Long, LobRef> heldLobs = new HashMap<>();
        /** The locators of ALLOCATE before the connection where they are: their empty LOBs are made when it connects. */
        private final List<LobPending> pendingLobs = new ArrayList<>();

        /** The language and territory which each session gets after CONNECT: `SessionNls`. */
        private final SessionNls nls;
        /** The character set of the database of each connection, by its name. */
        private final Map<String, String> charsets = new HashMap<>();

        /** The character set of NLS_LANG, in which the texts of the program are (`textsCharsetName`); null for none. */
        private final String clientSet;

        Jdbc(String connect, Integer version, boolean rowidUsed, SessionNls nls, String clientSet) {
            this.clientSet = clientSet;
            this.nls = nls;
            this.connect = connect;
            this.version = version;
            this.rowidUsed = rowidUsed;
        }

        @Override
        public String lastRowid() {
            return rowid;
        }

        @Override
        public Boolean canAsk() {
            return canAsk.get(current);
        }

        @Override
        public void canAsk(boolean can) {
            canAsk.put(current, can);
        }

        @Override
        public String charset() {
            return connections.containsKey(current) ? charsets.get(current) : null;
        }

        @Override
        public boolean carriesBytes() {
            Connection c = connections.get(current);
            try {
                Integer set = c == null ? null : bytesKept(c);
                return set != null && set >= 0;
            } catch (SQLException e) {
                throw new IllegalStateException("internal error: the connection does not tell what it wraps: " + e.getMessage());
            }
        }

        /** `Database::charsets_differ` of oracle.rs: NLS_LANG (AL32UTF8 without it) is not the character set of the database now. */
        @Override
        public boolean charsetsDiffer() {
            String database = charset();
            return database != null && !database.equalsIgnoreCase(clientSet == null ? "AL32UTF8" : clientSet.trim());
        }

        /**
         * The type of the local variable of a text in a block (`wrapped`): a VARCHAR2 of the bytes which PL/SQL has for the text bind
         * variable of OCI, so that a longer value ends with ORA-06502 where it does through OCI: where NLS_LANG is not the character set
         * of the database those of `textBind`, and where it is, the bytes of the bind of the client (`clientBind`: 32764 in AL32UTF8,
         * 16382 in JA16SJIS; `text_bind` of interpreted.rs, measured on Oracle Database Free 23.26.4, T0455, T0534). Null for a database
         * in a set which is not measured: a VARCHAR2 of TEXT_BIND characters.
         */
        private String textType() {
            Integer bytes = textBind(clientSet, charset());
            if (bytes != null && !charsetsDiffer()) {
                bytes = clientBind(clientSet);
            }
            return bytes == null ? null : " VARCHAR2(" + bytes + " BYTE)";
        }

        /**
         * `textType` for the text bind variable `k` (from 1) as `sized` has its bind (T0551): one of more bytes than that of `TEXT_BIND`
         * characters has the bytes which PL/SQL has for it (`plsqlBytes`). A CHARF has that of `charfBytes`.
         */
        private String textType(int k) {
            int client = k - 1 < sized.length ? sized[k - 1] : 0;
            if (client <= clientBind(clientSet)) {
                return textType();
            }
            Integer bytes = plsqlBytes(client);
            return bytes == null ? null : " VARCHAR2(" + bytes + " BYTE)";
        }

        /**
         * The bytes which PL/SQL has for a text bind variable whose bind of the client has `client` bytes, as `Oracle::failed_block` has
         * them (T0551): those of `textBind` for the bind of `TEXT_BIND` characters; for a larger one the same where NLS_LANG is the
         * database character set, and else the same times the bytes of the client, at most 32767; null for a database in a set which
         * is not measured.
         */
        private Integer plsqlBytes(int client) {
            Integer plsql = textBind(clientSet, charset());
            int standard = clientBind(clientSet);
            if (plsql == null || client <= standard) {
                return plsql == null ? null : charsetsDiffer() ? plsql : (Integer) standard;
            }
            if (!charsetsDiffer()) {
                return client;
            }
            if (plsql >= DPI_MAX_BASIC_BUFFER_SIZE) {
                return DPI_MAX_BASIC_BUFFER_SIZE;
            }
            return (int) Math.min((long) client * (plsql / Math.max(standard, 1)), DPI_MAX_BASIC_BUFFER_SIZE);
        }

        /** `Oracle::widest`: the bytes of the widest character of NLS_LANG; 1 for a set which is not measured. */
        private int widest() {
            int bind = clientBind(clientSet);
            return bind == 0 ? 1 : bind / TEXT_BIND;
        }

        /**
         * T0551: refuses, before anything is sent, a bind variable among `binds` (null for one which is no scalar) whose value run sends
         * as a LONG, in a dynamic buffer of ODPI-C of more than 32767 bytes (`textChars`), where Java cannot do what run does, measured on
         * Oracle Database Free 23.26.4 (cli tests/oracle.rs, `a_text_bind_sized_to_its_value_guid_2a4c92cd`): a national text of more
         * than the `NATIONAL_BIND` bytes of UTF-8, which the JDBC driver sends as an NCLOB (INSERT ... LENGTH(:1) of 33000 characters:
         * ORA-01461 through OCI, a row by JDBC), and, in a block of PL/SQL or CALL (`plsql`), a text of more than 32767 bytes, which
         * Java has in a local VARCHAR2 of the wrapped block (`wrapped`), at most 32767 bytes (ORA-06502), while PL/SQL takes the LONG
         * of OCI as it is. T0605: also a national text of more than 16383 UTF-16 code units (`nationalOverUtf16`), a CHARF of more than
         * 32767 bytes in a block or CALL (`charfOverPlsql`), and a text which grows over 32767 bytes in the set of the database
         * (`convertedOver`).
         */
        private void sendable(List<Bind> binds, boolean plsql) throws Failed {
            int widest = widest();
            for (int i = 0; i < binds.size(); i++) {
                Bind b = binds.get(i);
                if (b == null || b.value == null) {
                    continue;
                }
                if (b.kind.equals("National") && bytesIn(b.value, null) > NATIONAL_BIND) {
                    throw Failed.refused("not supported in Java yet: the value of the national bind variable " + (i + 1) + " has " + bytesIn(b.value, null)
                            + " bytes of UTF-8, more than the " + NATIONAL_BIND + " of an NVARCHAR2 of " + TEXT_BIND + " characters, so that run sends"
                            + " it as a LONG (T0551), which the JDBC driver sends as an NCLOB");
                }
                // More than the 32767 bytes of a VARCHAR2 in AL16UTF16 (T0605).
                if (b.kind.equals("National") && 2L * b.value.length() > DPI_MAX_BASIC_BUFFER_SIZE) {
                    throw Failed.refused(nationalOverUtf16(i + 1, b.value.length()));
                }
                long n = b.sent != null ? b.sent.length : bytesIn(b.value, clientSet, 1);
                if (plsql && b.kind.equals("Text") && n > DPI_MAX_BASIC_BUFFER_SIZE) {
                    throw Failed.refused("not supported in Java yet: the value of the text bind variable " + (i + 1) + " of a block of PL/SQL or CALL has "
                            + n + " bytes, more than the " + DPI_MAX_BASIC_BUFFER_SIZE + " of a VARCHAR2 of PL/SQL, so that run sends it as a LONG"
                            + " (T0551), while Java has the text of a block in a local VARCHAR2 of at most 32767 bytes and binds that of a CALL as a VARCHAR2");
                }
                // Its value is two hexadecimal characters for each byte (T0526).
                if (plsql && b.kind.equals("Raw") && b.value.length() / 2 > DPI_MAX_BASIC_BUFFER_SIZE) {
                    throw Failed.refused("not supported in Java yet: the value of the RAW bind variable " + (i + 1) + " of a block of PL/SQL or CALL has "
                            + b.value.length() / 2 + " bytes, more than the " + DPI_MAX_BASIC_BUFFER_SIZE + " of a RAW of PL/SQL, so that run sends it as a"
                            + " LONG RAW, while Java has it in a local RAW of at most 32767 bytes (T0526)");
                }
                if (plsql && b.kind.equals("Char") && n > DPI_MAX_BASIC_BUFFER_SIZE) {
                    throw Failed.refused(charfOverPlsql(i + 1, n));
                }
                if (isText(b.kind) && charsetsDiffer()) {
                    // The bytes of the bind of run (`Oracle::bound`, `Oracle::bind_one`): more than 32767 go as a LONG, which SQL takes as
                    // it takes that of the JDBC driver.
                    long bind = b.kind.equals("Text") ? plsql ? n : (long) textChars(n, widest) * widest : plsql ? n : n * widest;
                    long there = bind > DPI_MAX_BASIC_BUFFER_SIZE ? 0 : bytesIn(b.value, charset(), 1);
                    if (there > DPI_MAX_BASIC_BUFFER_SIZE) {
                        throw Failed.refused(convertedOver(i + 1, there, charset()));
                    }
                }
            }
        }

        /** The bytes of an element of each host table of texts of the block now (`tableSizes`), 0 for the others. */
        private int[] tabled = new int[0];

        /** The bytes of the element `e` of the host table `b` as OCI sends it. */
        private long elementBytes(Bound b, int e) {
            String value = b.elements.get(e);
            byte[] sent = b.sent == null ? null : b.sent.get(e);
            return value == null ? 0 : sent != null ? sent.length : bytesIn(value, clientSet, 1);
        }

        /**
         * T0569: the bytes with which run binds an element of each host table of VARCHAR2 among `binds` (`tableBytes`), 0 for the others.
         * Refused before anything is sent: an element which run refuses too (`longElement`), and one of more bytes than the runtime asks
         * of the driver, outside of `RAW_ROUTE`, where the elements go as hexadecimal characters.
         */
        private int[] tableSizes(List<Bound> binds) throws Failed {
            int widest = widest();
            int[] s = new int[binds.size()];
            for (int i = 0; i < s.length; i++) {
                Bound b = binds.get(i);
                if (b.is.equals("Table") && b.kind.equals("Raw")) {
                    // Two hexadecimal characters for each byte; its local table has the 32767 bytes of the bind of run (`wrapped`, T0656).
                    for (int e = 0; e < b.elements.size(); e++) {
                        int n = b.elements.get(e) == null ? 0 : b.elements.get(e).length() / 2;
                        if (n > DPI_MAX_BASIC_BUFFER_SIZE) {
                            throw Failed.refused(longRawElement(i + 1, e + 1, n));
                        }
                    }
                    continue;
                }
                if (b.is.equals("Table") && b.charf) {
                    // The bytes of the element, not characters, as `table_size` has them.
                    if (b.declared > DPI_MAX_BASIC_BUFFER_SIZE) {
                        throw Failed.refused(longElement(i + 1, 1, b.declared, DPI_MAX_BASIC_BUFFER_SIZE));
                    }
                    if (b.declared > DRIVER_ELEMENT && !rawRoute()) {
                        throw Failed.refused(overDriverElement(i + 1, 1, b.declared));
                    }
                    s[i] = b.declared;
                    continue;
                }
                if (!b.is.equals("Table") || !b.kind.equals("Varchar2")) {
                    continue;
                }
                long longest = 0;
                for (int e = 0; e < b.elements.size(); e++) {
                    long n = elementBytes(b, e);
                    if (tableBytes(n, 0, widest) == 0) {
                        throw Failed.refused(longElement(i + 1, e + 1, n, DPI_MAX_BASIC_BUFFER_SIZE));
                    }
                    if (n > DRIVER_ELEMENT && !rawRoute()) {
                        throw Failed.refused(overDriverElement(i + 1, e + 1, n));
                    }
                    longest = Math.max(longest, n);
                }
                s[i] = tableBytes(longest, b.declared, widest);
            }
            return s;
        }

        /** The refusal of the element `e` of the host table of the bind variable `k` (both from 1), of more bytes than the driver is asked for. */
        private static String overDriverElement(int k, int e, long bytes) {
            return "not supported in Java yet: the element " + e + " of the host table of the bind variable " + k
                    + " of a block of PL/SQL has " + bytes + " bytes, more than the " + DRIVER_ELEMENT + " with which the runtime binds an element"
                    + " of a PL/SQL table through the JDBC driver (T0569)";
        }

        /**
         * The bytes of an element of the local table of a block (`wrapped`, "PlainTable") for the host table of VARCHAR2 of the bind variable
         * `i` (from 0): those of the bind of run in the character set of the database; 0 for a set which is not measured (`timesIn`).
         */
        private int localElement(int i) {
            return charsetsDiffer() ? Math.min(tabled[i] * timesIn(charset()), DPI_MAX_BASIC_BUFFER_SIZE) : tabled[i];
        }

        /**
         * The size of an element of the host table which is the bind variable `i` (from 0) for the driver: the bytes of the bind of run, of
         * which the driver gets at most `DRIVER_ELEMENT`. A table of short elements has as many: a value which the block gives and which
         * is longer than the host variable is refused as in run, and is not ORA-06502 (T0569).
         */
        private int driverElement(int i) {
            return Math.min(tabled[i], DRIVER_ELEMENT);
        }

        /** What `sizes` found for the bind variables of the statement now. */
        private int[] sized = new int[0];

        /**
         * The bytes of the local CHAR of a block for the CHARF host variable, or each element of the CHARF host table, of the bind variable `k` (from
         * 1): those of the host variable, `size`, as Pro*COBOL and run bind it (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.6
         * GUID-F737A34F). Where NLS_LANG is not the character set of the database, those of its value in that set: one of a variable
         * which the block only reads; PL/SQL does not tell the size which a bind to which it may give a value has there.
         */
        private int charfBytes(int k, List<String> values, int size, Gives gives, boolean table) throws Failed {
            if (!charsetsDiffer()) {
                return Math.min(size, DPI_MAX_BASIC_BUFFER_SIZE);
            }
            String what = "not supported in Java yet: the CHARF host " + (table ? "table" : "variable") + " of the bind variable " + k + " of a block of PL/SQL";
            if (gives != Gives.NOT) {
                throw Failed.refused(what + ", to which the block may give a value, with NLS_LANG in another character set than the database: run binds"
                        + " it as a CHAR of its bytes (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3), and gets a longer value cut to them,"
                        + " while Java has it in a CHAR of the character set of the database");
            }
            long bytes = -1;
            for (String value : values) {
                if (value == null) {
                    continue;
                }
                long there = bytesIn(value, charset(), 1);
                if (there > DPI_MAX_BASIC_BUFFER_SIZE) {
                    throw Failed.refused(convertedOver(k, there, charset()));
                }
                if (bytes >= 0 && there != bytes) {
                    throw Failed.refused(what + ", whose elements have different numbers of bytes in the character set of the database, " + bytes + " and "
                            + there + ": the block has them in a table of CHAR of one size, which would add blanks to the shorter ones");
                }
                bytes = there;
            }
            return bytes < 0 ? Math.min(size, DPI_MAX_BASIC_BUFFER_SIZE) : (int) Math.max(bytes, 1);
        }

        /** The bytes of the bind of the client of the bind variable `i` (from 0) of the statement now (`sized`). */
        private int bindOf(int i) {
            return i < sized.length && sized[i] > 0 ? sized[i] : clientBind(clientSet);
        }

        /**
         * `Oracle::sizes` (T0551): the bytes of the bind of the client which run gives each of `binds` (null for one which is no scalar),
         * sized to its value and the declared length of its host variable (`givenBytes`, T0571), as only blocks and CALL look at them:
         * for a text in NLS_LANG, for a national text in UTF-8 to its value (`textChars`), 0 for the others. Taken before the
         * statement runs, as what a block gives back replaces the values. Nothing is refused any more where run refused a text longer
         * than 8191 characters before T0551 (T0533).
         */
        private int[] sizes(List<Bind> binds) {
            int widest = widest();
            int[] s = new int[binds.size()];
            for (int i = 0; i < s.length; i++) {
                Bind b = binds.get(i);
                if (b != null && b.kind.equals("Text")) {
                    long n = b.value == null ? 0 : b.sent != null ? b.sent.length : bytesIn(b.value, clientSet, 1);
                    s[i] = givenBytes(n, b.size, widest);
                } else if (b != null && b.kind.equals("National")) {
                    s[i] = textChars(b.value == null ? 0 : bytesIn(b.value, null), NATIONAL_WIDEST) * NATIONAL_WIDEST;
                }
            }
            return s;
        }

        /**
         * T0626: whether run binds `b` to a block as a text of more than 4000 bytes in the set of the database, so that an expression of a
         * statement of SQL inside the block can have up to 32767 (`widened`): each text and national text (`sizes`), and a CHARF, which
         * has the bytes of its host variable there (`Oracle::bind_one`), each times those which the set of the database has for one of
         * NLS_LANG (`timesIn`). A CHARF for a set which is not measured has the bind of its value, as before.
         */
        private boolean longInBlock(Bound b) {
            if (!b.is.equals("One")) {
                return false;
            }
            return switch (b.one.kind) {
                case "Text", "National" -> true;
                case "Char" -> charSize(List.of(List.of(b.one)), 0) * (charsetsDiffer() ? timesIn(charset()) : 1) > SQL_TEXT;
                default -> false;
            };
        }

        /** The name of the set of NLS_LANG, as run shows it: AL32UTF8 without NLS_LANG. */
        private String setName() {
            return clientSet == null ? "AL32UTF8" : clientSet.trim();
        }

        /** What `cutGiven` found after the last block or CALL, for `textMaybeCut`. */
        private int[] maybeCut;

        /**
         * `Oracle::cut_given_elements` (T0535): after a block `text` with host tables, where NLS_LANG is not the database character set,
         * an element of a host table of VARCHAR2 which the block may give values (`givenValues`) and which is so long that OCI would
         * give it back cut, or may have, becomes what OCI gives: cut to the whole characters within 8000 times the widest character
         * of NLS_LANG (`TABLE_TEXT`, the PL/SQL table of VARCHAR2(8000) of run, or the 32767 bytes of `tabled`, T0569; measured on
         * Oracle Database Free 23.26.4), and the
         * first is kept for `textMaybeCut`, where USQ056 decides, unless a scalar already is.
         */
        private void cutGivenElements(String text, List<Bound> binds) {
            if (maybeCut != null || !charsetsDiffer()) {
                return;
            }
            int widest = clientBind(clientSet) / TEXT_BIND;
            boolean[] given = givenValues(text);
            for (int i = 0; i < binds.size() && widest > 0; i++) {
                Bound b = binds.get(i);
                if (!b.is.equals("Table") || !b.kind.equals("Varchar2") || b.elements == null || (i < given.length && !given[i])) {
                    continue;
                }
                int bind = tabled[i];
                for (int k = 0; k < b.elements.size(); k++) {
                    String e = b.elements.get(k);
                    if (e != null && bytesIn(e, clientSet, 1) + widest > bind) {
                        String cut = cutTo(e, clientSet, bind);
                        b.elements.set(k, cut);
                        if (maybeCut == null) {
                            maybeCut = new int[] {(int) bytesIn(cut, clientSet, 1), bind};
                        }
                    }
                }
            }
        }

        @Override
        public int[] textMaybeCut() {
            int[] m = maybeCut;
            maybeCut = null;
            return m;
        }

        /** What `nationalGiven` found after the last block or CALL, for `nationalMaybeCut`. */
        private int[] nationalCut;

        @Override
        public int[] nationalMaybeCut() {
            int[] m = nationalCut;
            nationalCut = null;
            return m;
        }

        /**
         * `Oracle::national_given` (USQ068, T0535): after a block or CALL `text` with the values which it gave back to `binds` (null for
         * one which is no scalar), in any character set, a value of a national bind variable which the block may give one
         * (`givenValues`) and which is so long in UTF-8 that OCI would give it back cut, or may have, becomes what OCI gives: cut to the
         * whole characters within the `NATIONAL_BIND` bytes of UTF-8 of the bind of the client (`cutTo`), and the first is kept for
         * `nationalMaybeCut`, where USQ068 decides (`CobolSql.Executing.usq068After`), as run does. That is what OCI gave only with
         * NLS_LANG in `NATIONAL_CUT_SETS`; in another set, not measured, the third number is 0, and Java refuses a value which USQ068
         * would accept (`nationalCutUnknown`).
         */
        private void nationalGiven(String text, List<Bind> binds) {
            nationalCut = null;
            boolean[] given = givenValues(text);
            for (int i = 0; i < binds.size(); i++) {
                Bind b = binds.get(i);
                if (b == null || !b.kind.equals("National") || b.value == null || (i < given.length && !given[i])) {
                    continue;
                }
                // A dynamic buffer of ODPI-C, of more than 32767 bytes, is not cut (`Oracle::national_given`, T0551).
                if (bindOf(i) <= DPI_MAX_BASIC_BUFFER_SIZE && bytesIn(b.value, null) > NATIONAL_BIND - 4) {
                    b.value = cutTo(b.value, null, NATIONAL_BIND);
                    if (nationalCut == null) {
                        nationalCut = new int[] {(int) bytesIn(b.value, null), NATIONAL_BIND, NATIONAL_CUT_SETS.contains(setName()) ? 1 : 0};
                    }
                }
            }
        }

        /**
         * `Oracle::cut_given`, after a block or CALL `text` with the values which it gave back to `binds` (null for one which is no
         * scalar): where NLS_LANG is not the database character set, a value of a text bind variable which the block may give one
         * (`givenValues`) and which is so long that OCI would give it back cut, or may have (`mayBeCut`), becomes what OCI gives:
         * cut to the whole characters within the bind of the client (`cutTo`), and the first is kept for `textMaybeCut`, where
         * USQ056 decides (`CobolSql.Executing.usq056After`), as run does. One longer than the bytes which PL/SQL has for the bind
         * of OCI (`textBind`), which OCI does not give back (DPI-1037 with ORA-01406, which run refuses), can come only from a CALL
         * (a block has its local variable of those bytes, `textType`): refused too.
         */
        private void cutGiven(String text, List<Bind> binds) throws Failed {
            maybeCut = null;
            if (!charsetsDiffer()) {
                return;
            }
            boolean[] given = givenValues(text);
            // The bind of each as run sized it (`sized`, T0551); run's refusal names the smallest of the text bind variables (`Oracle::failed_block`).
            int least = Integer.MAX_VALUE;
            for (int i = 0; i < binds.size(); i++) {
                if (binds.get(i) != null && binds.get(i).kind.equals("Text")) {
                    least = Math.min(least, bindOf(i));
                }
            }
            for (int i = 0; i < binds.size(); i++) {
                Bind b = binds.get(i);
                if (b == null || !b.kind.equals("Text") || b.value == null || (i < given.length && !given[i])) {
                    continue;
                }
                int bind = bindOf(i);
                Integer plsql = plsqlBytes(bind);
                if (plsql != null && bytesIn(b.value, charset()) > plsql) {
                    // As run, where ODPI-C fails with DPI-1037 and ORA-01406 (`Oracle::failed_block`), while the JDBC driver gives the whole value.
                    Integer named = plsqlBytes(least);
                    throw Failed.refused(givenTooLongText(named == null ? plsql : named, Math.max(least, clientBind(clientSet)) / widest(), setName()));
                }
                // A dynamic buffer of ODPI-C, of more than 32767 bytes, grows to what the block gives (`Oracle::cut_given`).
                if (bind <= DPI_MAX_BASIC_BUFFER_SIZE && mayBeCut(b.value, clientSet, bind)) {
                    b.value = cutTo(b.value, clientSet, bind);
                    if (maybeCut == null) {
                        maybeCut = new int[] {(int) bytesIn(b.value, clientSet, 1), bind};
                    }
                }
            }
        }

        /** Whether the connection now is to a database of the set of NLS_LANG whose bytes the driver converts (`RAW_ROUTE`). */
        private boolean rawRoute() {
            Connection c = connections.get(current);
            synchronized (RAW_ROUTE) {
                return c != null && RAW_ROUTE.containsKey(c);
            }
        }

        @Override
        public boolean sendsSomeBytes() {
            return carriesBytes() || rawRoute();
        }

        /**
         * Where the driver keeps the bytes (`carriesBytes`), each text with its bytes; at a database of the set of NLS_LANG whose bytes
         * the driver converts (JA16SJIS, `RAW_ROUTE`), a text of a VARCHAR2 bind variable of up to the 2000 bytes of a RAW, which goes
         * as a RAW of its bytes in `UTL_RAW.CAST_TO_VARCHAR2(:n)` (`asBytes`, T0350): the function gives the bytes as they are
         * (PL/SQL Packages and Types Reference 19, UTL_RAW.CAST_TO_VARCHAR2), as OCI sends them where NLS_LANG has the set of the
         * database (GUID-372A5104).
         */
        @Override
        public boolean sendsBytes(Bind b) {
            if (b.sent == null) {
                return false;
            }
            return carriesBytes() || rawRoute() && isText(b) && b.sent.length <= RAW_MOST;
        }

        /** `bytesSent` of the rows at this connection: with the set of NLS_LANG where it is one whose bytes the driver converts. */
        private boolean[] bytesSent(List<List<Bind>> rows) throws Failed {
            return CobolDatabase.bytesSent(rows, carriesBytes() || !rawRoute() ? null : clientSet);
        }

        /**
         * A statement of SQL as it goes at this connection for `rows` of bind variables: `asBytes` with the RAWs of `bytesSent` and the
         * CHARs of `fixedChars`, where the bytes of a CHARF go as they are (`carriesBytes`), and of `narrowChars`.
         */
        private Sent sent(String text, List<List<Bind>> rows) throws Failed {
            boolean[] bytes = bytesSent(rows);
            int[] fixed = fixedChars(rows, bytes, carriesBytes());
            narrowChars(rows, bytes, fixed);
            boolean[] wide = wideChars(text, rows, fixed);
            return new Sent(asBytes(text, bytes, fixed, wide), bytes, fixed, wide);
        }

        /**
         * T0626: which CHARF bind variables of `text` go in a CAST to a CHAR (`fixed`), a bind of at most 2000 bytes, where run binds one
         * of more than 4000 (`charBytes`): 1001 to 2000 bytes which are no text of AL32UTF8, with NLS_LANG and the database in that
         * set; and are in an expression which makes a longer text (`inText`), whose limit Oracle takes from the bind (`sizeBinds`).
         * They go in an NVL with an empty text of such a bind (`asBytes`), which gives a VARCHAR2 ("NVL", SQL Language Reference 23),
         * as `||` with a VARCHAR2 and those functions do. Refused where the text is not itself an operand of them, or where the longer
         * text is compared, which run does with the blanks of a CHAR.
         */
        private boolean[] wideChars(String text, List<List<Bind>> rows, int[] fixed) throws Failed {
            boolean[] wide = new boolean[fixed.length];
            for (int i = 0; i < fixed.length; i++) {
                if (fixed[i] == 0 || charBytes(charSize(rows, i)) <= SQL_TEXT) {
                    continue;
                }
                InText in = inText(text, i + 1);
                switch (in.how) {
                    case NOT -> {
                    }
                    case OPERAND -> wide[i] = true;
                    case WITHIN, OTHER -> throw Failed.refused("not supported in Java yet: the CHARF of the bind variable " + (i + 1) + ", whose " + fixed[i]
                            + " bytes are no text of AL32UTF8 and so go in a CAST to a CHAR, inside an expression which makes a longer text (|| or a"
                            + " function such as RPAD) other than as its operand, or compared with it: Oracle sizes that text by the bind, which is"
                            + " one of more than 4000 bytes in run (T0626)" + (in.form == null ? "" : "; here in " + in.form) + ". Run the program with `cobaltite run`");
                }
            }
            return wide;
        }

        /**
         * The bytes which Oracle has for the CHAR of a CHARF host variable of `size` bytes, as run binds it in SQL
         * (`oracle::bound`, OracleType::Char): its characters of the widest of NLS_LANG, each times the bytes which the set of the
         * database has for one of NLS_LANG (`textBind`), measured on Oracle Database Free 23.26.4 by the lengths from which the bind is
         * one of more than 4000 bytes (`the_declared_size_of_a_text_bind_t0623` of cli tests/oracle.rs); -1 for a set which is not
         * measured.
         */
        private long charBytes(long size) {
            int times = charsetsDiffer() ? timesIn(charset()) : 1;
            return times == 0 || clientBind(clientSet) == 0 ? -1 : size * widest() * times;
        }

        /** The largest size of the CHARF bind variable `i` (from 0) of `rows` (`Bind.size`), or 0 if it is none in one of them. */
        private long charSize(List<List<Bind>> rows, int i) {
            long size = 0;
            for (List<Bind> row : rows) {
                Bind b = row.get(i);
                if (!b.kind.equals("Char")) {
                    return 0;
                }
                size = Math.max(size, b.size > 0 ? b.size : b.value == null ? 1 : b.sent != null ? b.sent.length : bytesIn(b.value, clientSet, 1));
            }
            return size;
        }

        /**
         * T0623: puts into `fixed` the bytes of the CHAR to which a CHARF is cast where run binds one of at most 4000 bytes
         * (`charBytes`) but the driver, which counts 4 bytes for a character at a database in AL32UTF8, one of more, such as 1001 to 1333
         * bytes with NLS_LANG in US7ASCII: so an expression has the limit of 4000 bytes in both.
         */
        private void narrowChars(List<List<Bind>> rows, boolean[] bytes, int[] fixed) {
            for (int i = 0; i < fixed.length; i++) {
                long size = charSize(rows, i);
                long run = size == 0 ? -1 : charBytes(size);
                if (bytes[i] || fixed[i] > 0 || run < 0 || run > SQL_TEXT || !"AL32UTF8".equalsIgnoreCase(charset())) {
                    continue;
                }
                long most = 0;
                boolean wide = false;
                // The CAST would pad a shorter row with blanks, which run does not store: rows of other lengths stay as they are.
                boolean same = true;
                for (List<Bind> row : rows) {
                    String value = row.get(i).value;
                    if (value != null) {
                        long there = bytesIn(value, charset());
                        same &= most == 0 || there == most;
                        most = Math.max(most, there);
                        wide |= value.length() * 4L > SQL_TEXT;
                    }
                }
                if (wide && same && most <= CHAR_MOST) {
                    fixed[i] = (int) most;
                }
            }
        }

        /**
         * T0623: tells the driver the size of the text bind variables of `sent`, a statement of SQL, before their values, as run binds
         * them. Oracle takes the size of a bind, not its value, for the type of an expression with it: with a bind of more than 4000
         * bytes `:1 || :2` and REPLACE(:1, ...) give up to 32767 bytes, else 4000, and the longer result is ORA-01489 for `||` and cut by
         * a function without an error (measured on Oracle Database Free 23.26.4, MAX_STRING_SIZE=STANDARD). run binds a text as a
         * VARCHAR2 of at least TEXT_BIND characters (`Oracle::bound`), as the size of a bind is left to the program (OCI Programmer's
         * Guide 19c, GUID-2A4C92CD), but the driver one of at most 4000 bytes for a value of up to 1000 to 2000 characters. So
         * those get `CLIENT_BIND` bytes by OraclePreparedStatement.defineParameterTypeBytes, and a longer value the bind which the
         * driver gives it, of more than 4000 bytes too. A CHARF is one of more than 4000 bytes only where that of run is (`charBytes`).
         */
        private void sizeBinds(PreparedStatement statement, Sent sent, List<List<Bind>> rows) throws SQLException, Failed {
            int n = rows.isEmpty() ? 0 : rows.get(0).size();
            for (int i = 0; i < n; i++) {
                String kind = null;
                int longest = 0;
                for (List<Bind> row : rows) {
                    Bind b = row.get(i);
                    kind = kind == null || kind.equals(b.kind) ? b.kind : "";
                    longest = Math.max(longest, b.value == null ? 0 : b.value.length());
                }
                if (sent.empty(i)) {
                    sized(statement, sent.place(i) + 1, Types.VARCHAR);
                } else if (sent.bytes[i] || sent.fixed[i] > 0 || longest > SQL_TEXT) {
                    continue;
                } else if ("Text".equals(kind) || "National".equals(kind)) {
                    sized(statement, sent.place(i), Types.VARCHAR);
                } else if ("Char".equals(kind) && charBytes(charSize(rows, i)) > SQL_TEXT) {
                    sized(statement, sent.place(i), FIXED_CHAR);
                }
            }
        }

        /** Whether one of `binds` of `sent` goes in a bind of more than 4000 bytes (`sizeBinds`), so that an expression with it can be longer than the driver describes it. */
        private boolean longBind(Sent sent, List<Bind> binds) {
            for (int i = 0; i < binds.size(); i++) {
                String kind = binds.get(i).kind;
                if (kind.equals("Text") || kind.equals("National") || kind.equals("Char") && (sent.fixed[i] == 0 || sent.wide[i]) && charBytes(charSize(List.of(binds), i)) > SQL_TEXT) {
                    return true;
                }
            }
            return false;
        }

        private static void sized(PreparedStatement statement, int place, int type) throws SQLException, Failed {
            oracle(statement, "defineParameterTypeBytes", new Class<?>[] {int.class, int.class, int.class}, place, type, CLIENT_BIND);
        }

        /** Binds `row` to the statement of `sent`, after `sizeBinds`. */
        private void bindRow(PreparedStatement statement, Sent sent, List<Bind> row) throws SQLException, Failed {
            for (int i = 0; i < row.size(); i++) {
                int place = sent.place(i);
                if (sent.bytes[i]) {
                    bind(statement, place, row.get(i), heldLobs, clientSet);
                } else {
                    bind(statement, place, i + 1, row.get(i), heldLobs, false);
                }
                if (sent.empty(i)) {
                    statement.setNull(place + 1, Types.VARCHAR);
                }
            }
        }

        /**
         * Whether the statement can be run with Statement.RETURN_GENERATED_KEYS, whose driver asks the server for ROWID with
         * DML returning (Oracle JDBC Developer's Guide 19c, "Retrieval of Auto-Generated Keys", 3-4 to 3-6). Measured with
         * ojdbc11 23.26.4.0.0 on Oracle Database Free 23.26.4: INSERT ... VALUES gives the ROWID (and each row's with a batch),
         * UPDATE gives the ROWID of each row updated, in the order processed, and neither DELETE (no keys) nor INSERT ... SELECT
         * and INSERT ALL (ORA-03048 and ORA-03049, as the driver appends RETURNING ROWID). So only INSERT ... VALUES and UPDATE
         * without a RETURNING clause of their own.
         */
        private static boolean wantsGeneratedKeys(String text) {
            List<String> words = new ArrayList<>();
            int depth = 0;
            int i = 0;
            int n = text.length();
            while (i < n) {
                char c = text.charAt(i);
                if (c == '\'') {
                    i++;
                    while (i < n) {
                        if (text.charAt(i) == '\'') {
                            if (i + 1 < n && text.charAt(i + 1) == '\'') {
                                i += 2;
                                continue;
                            }
                            i++;
                            break;
                        }
                        i++;
                    }
                    continue;
                }
                if (c == '-' && i + 1 < n && text.charAt(i + 1) == '-') {
                    while (i < n && text.charAt(i) != '\n') {
                        i++;
                    }
                    continue;
                }
                if (c == '/' && i + 1 < n && text.charAt(i + 1) == '*') {
                    i += 2;
                    while (i + 1 < n && !(text.charAt(i) == '*' && text.charAt(i + 1) == '/')) {
                        i++;
                    }
                    i += 2;
                    continue;
                }
                if (c == '(') {
                    depth++;
                } else if (c == ')') {
                    depth = Math.max(0, depth - 1);
                } else if (Character.isLetter(c) || c == '_') {
                    int j = i;
                    while (j < n && (Character.isLetterOrDigit(text.charAt(j)) || text.charAt(j) == '_' || text.charAt(j) == '$' || text.charAt(j) == '#')) {
                        j++;
                    }
                    if (depth == 0) {
                        words.add(text.substring(i, j).toUpperCase(Locale.ROOT));
                    }
                    i = j;
                    continue;
                }
                i++;
            }
            if (words.isEmpty() || words.contains("RETURNING")) {
                return false;
            }
            String first = words.get(0);
            if (first.equals("INSERT")) {
                if (words.size() > 1 && (words.get(1).equals("ALL") || words.get(1).equals("FIRST"))) {
                    return false;
                }
                return words.contains("VALUES");
            }
            return first.equals("UPDATE");
        }

        /** The last ROWID which Statement.RETURN_GENERATED_KEYS gave, null if none. */
        private static String lastGeneratedKey(Statement statement) throws SQLException {
            String last = null;
            try (ResultSet keys = statement.getGeneratedKeys()) {
                if (keys != null) {
                    while (keys.next()) {
                        last = keys.getString(1);
                    }
                }
            }
            return last;
        }

        private Connection connection() throws Failed {
            Connection c = connections.get(current);
            if (c == null) {
                // As the database says when a statement is executed without a connection.
                throw Failed.database(1012, "ORA-01012: not logged on");
            }
            return c;
        }

        private Open cursor(String name) throws Failed {
            Open o = cursors.get(name);
            if (o == null) {
                throw Failed.database(1001, "ORA-01001: invalid cursor");
            }
            return o;
        }

        /** Those of the connection now, which end with it. */
        private void forgetCursors() {
            atFetch.values().removeIf(f -> f.connection().equals(current));
            cursors.entrySet().removeIf(e -> {
                if (e.getValue().connection.equals(current)) {
                    quietly(e.getValue());
                    return true;
                }
                return false;
            });
            aheads.keySet().retainAll(cursors.keySet());
            heldLobs.entrySet().removeIf(e -> e.getValue().connection.equals(current));
        }

        /**
         * Ends `was`, which another cursor of its name replaced: a cursor of DBMS_SQL is closed, rows are closed, and their statement
         * where no cursor which is kept has it, as `close` does (a block may give several cursor variables of one statement).
         */
        private void forget(Open was) {
            if (was.dbms != null) {
                dbmsClosed(was.dbms);
                return;
            }
            try {
                was.rows.close();
            } catch (SQLException e) {
                // Closed already.
            }
            if (cursors.values().stream().noneMatch(x -> x.statement == was.statement)) {
                quietly(was);
            }
        }

        private static void quietly(Open o) {
            if (o.dbms != null) {
                dbmsClosed(o.dbms);
                return;
            }
            try {
                o.statement.close();
            } catch (SQLException e) {
                // It ends with its connection.
            }
        }

        /**
         * CONNECT checks the major version of `kind = "oracle:V"` against that of the server, as oracle.rs does; the connection is
         * closed and not kept when it is another one. The version, as ODPI-C writes it, is the first of five numbers in the
         * product version which the driver gives, such as "Release 23.26.0.0.0".
         */
        private void checkVersion(Connection c, String at) throws Failed {
            int major;
            String server;
            try {
                DatabaseMetaData m = c.getMetaData();
                major = m.getDatabaseMajorVersion();
                java.util.regex.Matcher five = java.util.regex.Pattern.compile("\\d+(\\.\\d+){4}").matcher(m.getDatabaseProductVersion());
                server = five.find() ? five.group() : major + "." + m.getDatabaseMinorVersion();
            } catch (SQLException e) {
                throw failed(e);
            }
            if (major != version) {
                try {
                    c.close();
                } catch (SQLException e) {
                    // It is not kept.
                }
                throw Failed.refused("the database at " + at + " is Oracle Database " + server + ", of major version " + major
                        + ", but kind of [database] is \"oracle:" + version + "\"");
            }
        }

        @Override
        public void at(String connection) {
            current = connection;
            rowid = null;
        }

        @Override
        public void connect(String user, String password, String using) throws Failed {
            // USING of the program before connect of [database].
            String at = using != null ? using : connect;
            forgetCursors();
            // Another user may have other rights.
            canAsk.remove(current);
            Connection c;
            try {
                c = DriverManager.getConnection("jdbc:oracle:thin:@" + at, user, password);
                c.setAutoCommit(false);
            } catch (SQLException e) {
                if (e.getErrorCode() == 17056) {
                    throw Failed.refused(withoutOrai18n(e.getMessage().strip(), LOGGED_ON.get()));
                }
                throw failed(e);
            }
            LOGGED_ON.set(true);
            if (version != null) {
                checkVersion(c, at);
            }
            // The language and territory of NLS_LANG of the description, or else of the instance, not those of the locale of the JVM,
            // which the driver took; and the character set of the database, in one round trip (`session_block`).
            String charset;
            try (CallableStatement s = c.prepareCall(sessionBlock(nls))) {
                s.registerOutParameter(1, Types.VARCHAR);
                s.execute();
                charset = s.getString(1);
            } catch (SQLException e) {
                try {
                    c.close();
                } catch (SQLException ignored) {
                    // It is gone already.
                }
                throw failed(e);
            }
            charsets.put(current, charset);
            // A database of the character set of NLS_LANG keeps the bytes of the texts as they are (GUID-372A5104), and the driver
            // sends those of an oracle.sql.CHAR in the set of the database as they are, and gives those of a column by getBytes, but
            // only where it is measured to do so (`DRIVER_KEEPS`, docs/evidence/sql.md#jdbc-bytes). At another database of that set,
            // such as one in JA16SJIS, the texts go as characters, and CobolSql refuses those whose bytes would change; CHAR and VARCHAR2
            // columns of queries come as their bytes from the server (`Raw`).
            if (clientSet != null && charset != null && clientSet.equalsIgnoreCase(charset) && DRIVER_KEEPS.contains(CobolSql.asciiUpper(charset))) {
                try (PreparedStatement s = c.prepareStatement("SELECT NLS_CHARSET_ID(?) FROM DUAL")) {
                    s.setString(1, charset);
                    try (ResultSet r = s.executeQuery()) {
                        r.next();
                        synchronized (BYTES_KEPT) {
                            BYTES_KEPT.put(c, r.getInt(1));
                        }
                    }
                } catch (SQLException e) {
                    try {
                        c.close();
                    } catch (SQLException ignored) {
                        // It is gone already.
                    }
                    throw failed(e);
                }
            } else {
                // Another set: the texts go as characters, which the database converts; or the set of NLS_LANG, whose bytes the
                // driver converts through their characters (`DRIVER_KEEPS`).
                synchronized (BYTES_KEPT) {
                    BYTES_KEPT.put(c, -1);
                }
                // At a database of the set of NLS_LANG, whose bytes the driver converts (JA16SJIS), the server gives the bytes of CHAR
                // and VARCHAR2 columns by UTL_RAW.CAST_TO_RAW (`Raw`, T0334).
                if (clientSet != null && charset != null && clientSet.equalsIgnoreCase(charset)) {
                    synchronized (RAW_ROUTE) {
                        RAW_ROUTE.put(c, true);
                    }
                }
            }
            // The one which it replaces ends, and its transaction is rolled back, as ODPI-C does when it closes one.
            Connection was = connections.put(current, c);
            if (was != null) {
                try {
                    was.rollback();
                    was.close();
                } catch (SQLException e) {
                    // It is gone already.
                }
            }
            // The empty LOBs of ALLOCATE which came before the connection (Pro*COBOL Programmer's Guide 10.2, 13-5).
            List<LobPending> waiting = new ArrayList<>(pendingLobs);
            pendingLobs.clear();
            for (LobPending p : waiting) {
                createEmpty(p.handle, p.kind);
            }
        }

        /** What `warnings` gives next. */
        private final List<Integer> warnings = new ArrayList<>();

        @Override
        public List<String> columnTypes(String cursor) throws Failed {
            Open open = cursors.get(cursor);
            if (open == null || atFetch.containsKey(cursor)) {
                return null;
            }
            List<String> types = new ArrayList<>();
            if (open.dbms != null) {
                for (int type : open.dbms.types) {
                    types.add(type == 8 ? "LONG" : type == 2 ? "NUMBER" : type == 96 ? "CHAR" : "VARCHAR2");
                }
                return types;
            }
            try {
                ResultSetMetaData m = open.rows.getMetaData();
                int n = open.raw == null ? m.getColumnCount() : open.raw.at().length;
                for (int k = 0; k < n; k++) {
                    // `raw` wraps columns of CHAR and VARCHAR2 only.
                    types.add(open.raw == null ? m.getColumnTypeName(k + 1) : open.raw.pieces()[k] != 0 ? "VARCHAR2" : m.getColumnTypeName(open.raw.at()[k]));
                }
            } catch (SQLException e) {
                throw failed(e);
            }
            return types;
        }

        @Override
        public int release() throws Failed {
            try {
                return connection().getMetaData().getDatabaseMajorVersion();
            } catch (SQLException e) {
                throw failed(e);
            }
        }

        @Override
        public String decimalCharacter() throws Failed {
            try (Statement s = connection().createStatement();
                    ResultSet r = s.executeQuery("SELECT VALUE FROM NLS_SESSION_PARAMETERS WHERE PARAMETER = 'NLS_NUMERIC_CHARACTERS'")) {
                return r.next() ? r.getString(1).substring(0, 1) : null;
            } catch (SQLException e) {
                throw failed(e);
            }
        }

        @Override
        public List<Integer> warnings() {
            List<Integer> all = List.copyOf(warnings);
            warnings.clear();
            return all;
        }

        /**
         * Keeps `code` as a warning if the driver has one for `statement`: it gives ORA-17110, "execution completed with warning", for each,
         * without the number of the database (measured with ojdbc11 23.26.4, design/probes/procobol-sqlca). It stays with the statement until it
         * is cleared.
         */
        private void keepWarning(Statement statement, int code) throws SQLException {
            if (statement != null && statement.getWarnings() != null) {
                warnings.add(code);
                statement.clearWarnings();
            }
        }

        /**
         * Whether `statement` of `text` ended with the warning of a compilation. The driver has one for all, ORA-17110 "Execution completed with
         * warning": for ORA-24344 of OCI, and for ORA-24347, NULLs in an aggregate function, of CREATE TABLE ... AS SELECT (Database
         * Error Messages 19). CREATE MATERIALIZED VIEW, whose query is executed too, ends without a warning for such NULLs (measured on
         * Oracle Database Free 23.26.4: docs/evidence/sql.md, procobol-units-of-plsql).
         */
        private static boolean compilationWarning(Statement statement, String text) throws SQLException {
            boolean table = createsTable(text);
            for (java.sql.SQLWarning w = statement.getWarnings(); w != null; w = w.getNextWarning()) {
                if (w.getErrorCode() == 17110 && !table || w.getErrorCode() == 24344) {
                    return true;
                }
            }
            return false;
        }

        private static boolean createsTable(String text) {
            List<String> words = CobolDescription.words(text);
            return !words.isEmpty() && words.get(0).equals("CREATE") && words.subList(0, Math.min(4, words.size())).contains("TABLE");
        }

        /** Whether the last statement of `execute` ended with a warning of the compilation (`compiledWithErrors`). */
        private boolean compiledWithErrors;

        @Override
        public boolean compiledWithErrors() {
            boolean with = compiledWithErrors;
            compiledWithErrors = false;
            return with;
        }

        @Override
        public long execute(String text, List<Bind> binds) throws Failed {
            compiledWithErrors = false;
            maybeCut = null;
            sendable(binds, isBlock(text) || isPlsql(text));
            sized = sizes(binds);
            if (isBlock(text)) {
                List<Bound> bounds = new ArrayList<>();
                for (Bind b : binds) {
                    bounds.add(Bound.one(b));
                }
                return executeBlock(text, bounds);
            }
            Connection c = connection();
            boolean plsql = isPlsql(text);
            if (plsql && rawRoute()) {
                for (int i = 0; i < binds.size(); i++) {
                    if (isText(binds.get(i).kind)) {
                        throw Failed.refused(charsOnly("the bind variable " + (i + 1) + " of CALL, which gives back a text", "CALL binds the variables"
                                + " of the routine as they are, so that no function can be put round them, as in a block (CobolDatabase.wrapped)"));
                    }
                }
            }
            // After the refusals of the RAW route, which come first.
            ParameterMode[] modes = plsql ? parametersOfCall(text, binds, binds.stream().map(b -> b.kind).toList()) : new ParameterMode[0];
            if (!plsql && binds.isEmpty() && storedUnit(CobolDescription.words(text)) != null) {
                // As a statement which is not prepared, in which the driver looks for no bind variables, such as `:NEW` of a trigger, nor for
                // its escapes in braces.
                try (Statement statement = c.createStatement()) {
                    statement.setEscapeProcessing(false);
                    statement.execute(text);
                    compiledWithErrors = compilationWarning(statement, text);
                    rowid = null;
                    return 0;
                } catch (SQLException e) {
                    throw failed(e).in(text);
                }
            }
            boolean keys = rowidUsed && !plsql && wantsGeneratedKeys(text);
            // In a block or CALL, whose parameters may give values back, the texts go as characters: CobolSql sends none there as a
            // RAW (`calls` of `fromDatabase`), and has refused those whose bytes characters would not keep (`asTheyAre`, T0350).
            Sent sql = plsql ? null : sent(text, List.of(binds));
            String sent = plsql ? text : sql.text;
            try (PreparedStatement statement = plsql ? c.prepareCall(forDriver(sent))
                    : keys ? c.prepareStatement(forDriver(sent), Statement.RETURN_GENERATED_KEYS) : c.prepareStatement(forDriver(sent))) {
                if (!plsql) {
                    sizeBinds(statement, sql, List.of(binds));
                    bindRow(statement, sql, binds);
                }
                for (int i = 0; plsql && i < binds.size(); i++) {
                    bind(statement, i + 1, binds.get(i), heldLobs, true);
                    // A locator of a LOB is IN only and keeps its handle, as `oracle::given_back` has it; a parameter IN keeps its value.
                    if (!isLocator(binds.get(i).kind) && modes[i] != ParameterMode.IN) {
                        ((CallableStatement) statement).registerOutParameter(i + 1, sqlType(binds.get(i).kind));
                    }
                }
                statement.execute();
                // For INSERT, UPDATE, DELETE, MERGE and CREATE TABLE ... AS SELECT the driver tells of ORA-24347, which the client of Oracle does
                // not (design/probes/procobol-sqlca): the point USQ115 of CobolSql.
                if (plsql) {
                    refuseRanAllTheSame(modes);
                    CallableStatement call = (CallableStatement) statement;
                    for (int i = 0; i < binds.size(); i++) {
                        if (modes[i] == ParameterMode.IN) {
                            asSent(binds.get(i));
                            continue;
                        }
                        binds.get(i).value = givenBack(call, i + 1, binds.get(i));
                        binds.get(i).got = gotBytes(call, i + 1, binds.get(i));
                    }
                    cutGiven(text, binds);
                    nationalGiven(text, binds);
                    rowid = null;
                } else {
                    // As OCI's last_row_id: after INSERT or UPDATE the ROWID of the last row, after anything else none.
                    rowid = keys ? lastGeneratedKey(statement) : null;
                }
                // ALTER ... COMPILE.
                compiledWithErrors = !plsql && compilationWarning(statement, text);
                return Math.max(statement.getUpdateCount(), 0);
            } catch (SQLException e) {
                throw sent.equals(text) ? failed(e).in(text) : failed(e).rewritten("its bind variables went as bytes (Jdbc.sent)");
            }
        }

        /**
         * T0662: an empty text which a block only reads stays empty, as through OCI, where nothing comes back for it. The block has it in a
         * variable of its own (`wrapped`), and "PL/SQL treats any zero-length string as a NULL value" (PL/SQL Language Reference 19, 3), so
         * that it came back as NULL. One which the block gives a value is NULL in both. For an argument of a call the database tells whether
         * the parameter is IN (`readsEmpty`, `told`); refused where it does not tell. For an element of a host table see below. A RAW of no bytes too, where
         * `rawReads` could not ask before the block. `before`: what `binds` had before the block; `uses` and `in`: what `directions` found, and
         * `gives` by them; `local`: the host tables which the block has as local tables.
         */
        private void keepEmpty(String text, List<Bound> binds, List<CobolDescription.Pair<String, List<String>>> before,
                java.util.Map<String, List<Use>> uses, Gives[] gives, Boolean[] in, java.util.Set<Integer> local) throws Failed {
            // As the texts which the block gave back (`Bind.got`).
            byte[] got = rawRoute() || carriesBytes() ? new byte[0] : null;
            for (int k = 0; k < binds.size() && k < gives.length; k++) {
                Bound b = binds.get(k);
                List<String> elements = before.get(k).second;
                boolean argument = b.is.equals("Table") && gives[k] == Gives.PERHAPS && byElement(text, k + 1);
                // The driver gives an element back as NULL only where run does too: for OUT those up to the last which gets a value, for IN OUT an
                // empty one. A local table (`wrapped`) comes back whole, so that there the parameter counts.
                Named named = named(text, k + 1, valueRead(gives, before));
                if (b.is.equals("Table") && !b.kind.equals("Number") && (gives[k] == Gives.NOT || argument && local.contains(k + 1))) {
                    for (int j = 0; j < b.elements.size() && j < elements.size(); j++) {
                        if (b.elements.get(j) == null && "".equals(elements.get(j))) {
                            if (argument) {
                                // NULL with OUT and IN OUT up to the last which gets a value. One after it stays with OUT, but comes back NULL
                                // with IN OUT (Oracle Database Free 23.26.4). So only one which is not after an element of a call that surely ran
                                // is known, and none where compiling the block does not tell whether the parameter is IN (`in` is null).
                                if (in[k] != null && named.sure().nextSetBit(j + 1) >= 0) {
                                    continue;
                                }
                                throw Failed.refused(emptyArgument("the element " + (j + 1) + " of the host table of the bind variable " + (k + 1)));
                            }
                            b.elements.set(j, "");
                            if (b.got != null) {
                                b.got.set(j, new byte[0]);
                            }
                        }
                    }
                }
                if (!b.is.equals("One") || !b.one.kind.equals("Text") && !b.one.kind.equals("National") && !b.one.kind.equals("Raw") || b.one.value != null || !"".equals(before.get(k).first)
                        || gives[k] == Gives.SURELY) {
                    continue;
                }
                Boolean reads = gives[k] == Gives.NOT ? Boolean.TRUE : readsEmpty(text, binds, k);
                if (reads == null) {
                    List<Use> of = uses.get(String.valueOf(k + 1));
                    told(text, pieces(text), k + 1, of);
                    reads = of.stream().anyMatch(u -> u.gives == Gives.SURELY) ? Boolean.FALSE : of.stream().allMatch(u -> u.gives == Gives.NOT) ? Boolean.TRUE : null;
                }
                if (reads == null) {
                    throw Failed.refused(emptyArgument("the bind variable " + (k + 1)));
                }
                if (reads) {
                    b.one.value = "";
                    b.one.got = b.one.kind.equals("Text") ? got : null;
                }
            }
        }

        /**
         * T0656: a host table of `local` (a local table, `wrapped`) of which the block only has elements as arguments of a call, `P(:k(i))`: where
         * the parameter is OUT, Oracle takes the table for OUT, and the elements before the last which gets a value come back NULL, those
         * which it did not change too; where it is IN OUT they stay. Where neither the data dictionary nor the text of the block tells which
         * (`directions`), an element which is as before is not known. Not where no element which has a value is as before.
         * Those from the last which the block names (`named`) stay in each case where they have a value, so that only the ones before it are looked at,
         * and not those which the calls surely had: each of them has what its call gave it. `before`: as for `keepEmpty`; `hexIn`: the elements
         * which went as hexadecimal characters.
         */
        private void refuseTableArguments(String text, List<Bound> binds, java.util.Set<Integer> local, Map<Integer, String[][]> hexIn,
                List<CobolDescription.Pair<String, List<String>>> before, java.util.Map<String, List<Use>> uses, Gives[] gives) throws Failed {
            for (int k : local) {
                Bound b = binds.get(k - 1);
                if (tableUse(uses, k) != TableUse.ARGUMENT) {
                    continue;
                }
                Named named = named(text, k, valueRead(gives, before));
                int last = named.last();
                String[][] hex = hexIn.get(k);
                List<String> elements = before.get(k - 1).second;
                for (int j = 0; j < b.elements.size() && j < elements.size() && j < last - 1; j++) {
                    if (named.sure().get(j + 1) || !(hex == null ? asBefore(elements.get(j), b.elements.get(j), b.kind.equals("Number")) : asBefore(hex, j, b.got.get(j)))) {
                        continue;
                    }
                    throw Failed.refused("not supported in Java: what the block of PL/SQL leaves in the element " + (j + 1) + " of the host table of the bind variable " + k
                            + ", whose elements it has only as arguments of a call: with an OUT parameter Oracle gives NULL for each element before the last which"
                            + " gets a value, with an IN OUT parameter they stay, and neither compiling the block nor the data dictionary tells which of the two it is;"
                            + " refused after the block ran (T0656)");
                }
            }
        }

        /** Whether an element which had the value `was` still has it, `is`; not for one without a value. */
        private static boolean asBefore(String was, String is, boolean number) throws Failed {
            return was != null && !was.isEmpty() && is != null && (number ? number(was).compareTo(number(is)) == 0 : was.equals(is));
        }

        /** `asBefore` for the element `j` (from 0) which went as the hexadecimal characters `hex` (`tableHex`) and came back as `is`. */
        private static boolean asBefore(String[][] hex, int j, byte[] is) {
            StringBuilder was = new StringBuilder();
            for (String[] part : hex) {
                was.append(part[j] == null ? "" : part[j]);
            }
            return was.length() > 0 && is != null && java.util.HexFormat.of().withUpperCase().formatHex(is).contentEquals(was);
        }

        /**
         * What the places of the host tables of the block `text` which are arguments of calls do (`Gives.PERHAPS` in `uses`), before the block:
         * the mode of the parameter by the text of the block or the data dictionary (`told`); for elements, where that does not tell, whether
         * the database compiles the block with expressions in their places, which only IN parameters take (`onlyIn`). What stays PERHAPS is
         * not known; `in` gets FALSE for a host table where it is OUT or IN OUT. The same for a CHARF host variable which a CHAR of the block would
         * change (`incomplete`). The data dictionary is asked once for all of them, and not kept for the next execution, as a routine can be
         * replaced while the program runs. Not in the log of the database, as run asks nothing.
         */
        private void directions(String text, List<Bound> binds, java.util.Map<String, List<Use>> uses, Boolean[] in) throws Failed {
            List<Piece> pieces = pieces(text);
            modes.clear();
            java.util.Set<Argument> asked = new java.util.LinkedHashSet<>();
            for (int i = 0; i < binds.size(); i++) {
                if (binds.get(i).is.equals("Table") || incomplete(binds.get(i))) {
                    asks(text, pieces, i + 1, uses, asked);
                }
            }
            if (!asked.isEmpty()) {
                // Those which `keepEmpty` may ask for after the block, in the same question.
                for (int i = 0; i < binds.size(); i++) {
                    if (binds.get(i).is.equals("One") && "".equals(binds.get(i).one.value)) {
                        asks(text, pieces, i + 1, uses, asked);
                    }
                }
                storedModes(List.copyOf(asked));
            }
            for (int i = 0; i < binds.size(); i++) {
                List<Use> of = uses.get(String.valueOf(i + 1));
                if (of == null || !binds.get(i).is.equals("Table") && !incomplete(binds.get(i))) {
                    continue;
                }
                told(text, pieces, i + 1, of);
                if (binds.get(i).is.equals("One")) {
                    if (givesOf(uses, i + 1) == Gives.PERHAPS && Boolean.TRUE.equals(readsEmpty(text, binds, i))) {
                        of.replaceAll(u -> u.gives == Gives.PERHAPS ? new Use(Gives.NOT, true) : u);
                    }
                    continue;
                }
                if (of.stream().anyMatch(u -> u.gives == Gives.PERHAPS) && !asWhole(pieces, i + 1)) {
                    in[i] = onlyIn(text, binds, i + 1, of);
                    if (Boolean.TRUE.equals(in[i])) {
                        of.replaceAll(u -> u.gives == Gives.PERHAPS ? new Use(Gives.NOT, true) : u);
                    }
                }
            }
        }

        /** The modes which the data dictionary has told for the block now, by their arguments, null for one which it does not tell (`storedModes`). */
        private final Map<Argument, String> modes = new HashMap<>();

        /** Puts into `asked` the arguments of calls which the bind variable `k` (from 1) is in the block `text` and whose modes the block itself does not tell. */
        private static void asks(String text, List<Piece> pieces, int k, java.util.Map<String, List<Use>> uses, java.util.Set<Argument> asked) {
            List<Use> of = uses.getOrDefault(String.valueOf(k), List.of());
            int place = 0;
            for (int p = 0; p < pieces.size(); p++) {
                if (!isPlace(pieces, p, k)) {
                    continue;
                }
                Argument a = of.get(place++).gives == Gives.PERHAPS ? argument(text, pieces, p) : null;
                if (a != null && modeInBlock(text, pieces, a) == null) {
                    asked.add(a);
                }
            }
        }

        /** Whether `b` is a CHARF host variable whose value ends with an incomplete character of the database, which a CHAR variable of the block loses (`endsIncomplete`). */
        private boolean incomplete(Bound b) {
            return b.is.equals("One") && b.one.kind.equals("Char") && !charsetsDiffer() && endsIncomplete(b.one.sent, charset());
        }

        /** Puts into `of`, the places of the bind variable `k` (from 1), what the mode of its parameter tells for each which is an argument of a call. */
        private void told(String text, List<Piece> pieces, int k, List<Use> of) throws Failed {
            int place = 0;
            for (int p = 0; p < pieces.size(); p++) {
                if (!isPlace(pieces, p, k)) {
                    continue;
                }
                Argument a = of.get(place).gives == Gives.PERHAPS ? argument(text, pieces, p) : null;
                String mode = a == null ? null : mode(text, pieces, a);
                if (mode != null) {
                    of.set(place, mode.equals("IN") ? new Use(Gives.NOT, true) : new Use(Gives.SURELY, !mode.equals("OUT")));
                }
                place += 1;
            }
        }

        /**
         * The mode of the parameter of the argument `a`, IN, OUT or IN/OUT: of a subprogram which the block declares by its text (`declaredMode`),
         * of a stored one by the data dictionary (`storedModes`); null where it is not known. A subprogram of an inner block and a stored one of the same
         * name have to agree, as the scopes of inner blocks are not looked at.
         */
        private String mode(String text, List<Piece> pieces, Argument a) throws Failed {
            String here = modeInBlock(text, pieces, a);
            if (here != null) {
                return here.isEmpty() ? null : here;
            }
            if (!modes.containsKey(a)) {
                storedModes(List.of(a));
            }
            String declared = a.routine().size() == 1 ? declaredMode(text, pieces, a) : null;
            String stored = modes.get(a);
            return declared == null ? stored : stored == null || stored.equals(declared) ? declared : null;
        }

        /** The mode of the parameter of the argument `a` where the block tells it itself, an empty text where nothing can tell it, null where the data dictionary has to be asked. */
        private static String modeInBlock(String text, List<Piece> pieces, Argument a) {
            String declared = a.routine().size() == 1 ? declaredMode(text, pieces, a) : null;
            if (declared == null) {
                return namesOther(text, pieces, a.routine().get(0)) ? "" : null;
            }
            return declared.isEmpty() || declaresForAll(text, pieces, a.routine().get(0)) ? declared : null;
        }

        /**
         * Puts into `modes` the mode of the parameter of each of `asked`, of stored subprograms: DBMS_UTILITY.NAME_RESOLVE (PL/SQL Packages and Types Reference 19) resolves its name
         * as PL/SQL does (context 1), "including synonym translation", to a procedure (7), a function (8) or a package (9), and
         * ALL_ARGUMENTS.IN_OUT (Database Reference 19, 2.72, GUID-1F535054-CABC-4321-AA2F-151DA726A2D7) has the mode. Null for a
         * remote one, for overloaded ones whose parameters at that position or of that name have different modes, and where the
         * database does not know it.
         */
        private void storedModes(List<Argument> asked) throws Failed {
            for (Argument a : asked) {
                modes.put(a, null);
            }
            try (CallableStatement statement = connection().prepareCall(storedModesBlock(asked.size()))) {
                int at = 1;
                for (Argument a : asked) {
                    StringBuilder name = new StringBuilder();
                    for (String part : a.routine()) {
                        name.append(name.length() == 0 ? "" : ".").append('"').append(part).append('"');
                    }
                    statement.registerOutParameter(at, Types.VARCHAR);
                    statement.setString(at + 1, name.toString());
                    // By name no position: 0 is that of the value of a function.
                    statement.setInt(at + 2, a.name() == null ? a.position() : -1);
                    statement.setString(at + 3, a.name());
                    at += 4;
                }
                statement.execute();
                at = 1;
                for (Argument a : asked) {
                    modes.put(a, statement.getString(at));
                    at += 4;
                }
            } catch (SQLException e) {
                // Not known.
            }
        }

        /** Whether the elements of the host table `k` (from 1), at the places `uses` of the block `text`, are only arguments of IN parameters: as `readsEmpty`, null where compiling does not tell. */
        private Boolean onlyIn(String text, List<Bound> binds, int k, List<Use> uses) throws Failed {
            String element = switch (binds.get(k - 1).kind) {
                case "Raw" -> "HEXTORAW('00')";
                // Of the type of the element: 0 is a PLS_INTEGER, for which PL/SQL can choose another overloaded subprogram ("Overloaded Subprograms",
                // PL/SQL Language Reference 19, 8).
                case "Number" -> "TO_NUMBER('0')";
                default -> "'A'";
            };
            String asked = compiledOnly(withElements(text, k, uses, element), compiledKinds(binds), -1, "");
            if (asked == null) {
                return null;
            }
            try (CallableStatement statement = connection().prepareCall(asked)) {
                statement.execute();
                return Boolean.TRUE;
            } catch (SQLException e) {
                // Any other error than PLS-00363 does not tell, as of another host table which is there as a whole (T0686).
                return e.getMessage() != null && e.getMessage().contains("PLS-00363") ? Boolean.FALSE : null;
            }
        }

        /** The kinds of `binds` for `compiledOnly`. */
        private static List<String> compiledKinds(List<Bound> binds) {
            List<String> kinds = new ArrayList<>();
            for (Bound b : binds) {
                kinds.add(b.is.equals("Table") ? "Table of " + b.kind : b.is.equals("Cursor") ? "Cursor" : b.one.kind);
            }
            return kinds;
        }

        /** The refusal of the host table of the bind variable `k` which the block `text` has as a whole, as an argument whose mode is not known (`directions`), before the block. */
        private static String unknownMode(String text, int k) {
            List<Piece> pieces = pieces(text);
            Argument a = null;
            for (int p = 0; p < pieces.size() && a == null; p++) {
                a = isPlace(pieces, p, k) ? argument(text, pieces, p) : null;
            }
            String argument = a == null ? "an argument of a call" : "the argument " + (a.name() == null ? String.valueOf(a.position()) : a.name()) + " of " + String.join(".", a.routine());
            // By its elements only at a database in a set which is not measured (`localElement`).
            boolean whole = asWhole(pieces, k);
            return "not supported in Java: the host table of the bind variable " + k + (whole ? " as a whole, " : ", ") + argument + ", in a block of PL/SQL, where neither the block nor the"
                    + " data dictionary tells whether the parameter is IN, OUT or IN OUT, as for overloaded subprograms whose modes differ, for one of a"
                    + " database link and for one which the user cannot see: the JDBC driver cannot give a host table back which the block only reads"
                    + (whole ? ". Copy the elements, :" + k + "(i), in the block into a table of the type of the parameter and pass that" : "");
        }

        /** The refusal of a CHARF host variable, or the element `e` (from 1) of a host table, of the bind variable `k`, for which `endsIncomplete` tells. */
        private static String incompleteCharf(int k, int e, byte[] bytes) {
            return "not supported in Java yet: " + (e == 0 ? "the CHARF host variable" : "the element " + e + " of the CHARF host table") + " of the bind variable " + k
                    + " of a block of PL/SQL" + (e == 0 ? ", to which the block may give a value," : "") + " ends with X'" + String.format("%02X", bytes[bytes.length - 1] & 0xFF)
                    + "', an incomplete character: run sends its bytes as a CHAR (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3), but Java has it in a"
                    + " CHAR variable of the block, from which Oracle drops such a character";
        }

        /** The refusal of the element `e` (from 1) of the host table of the bind variable `k`, NULL after a block with an exception handler. */
        private static String nullGiven(int k, int e) {
            return "not supported in Java: the element " + e + " of the host table of the bind variable " + k + ", which is NULL after a block of PL/SQL"
                    + " with an exception handler: a value which is too long for it (ORA-06502) leaves NULL in the table which Java has in the block, but the"
                    + " host variable as it was in run, and Java cannot tell that from NULL which the block gives it; refused after the block ran";
        }

        /** The refusal of `keepEmpty` for `what`. */
        private static String emptyArgument(String what) {
            return "not supported in Java: what the block of PL/SQL leaves in " + what + ", an empty value which is an argument of a call, as it comes back"
                    + " as NULL both when the routine only reads it, as an IN parameter, whose value stays, and when it sets NULL, and compiling the block"
                    + " does not tell which; refused after the block ran (T0662)";
        }

        /** Whether the block `text` has an element of the host table of the bind variable `k` (from 1), `:k(i)`. */
        private static boolean byElement(String text, int k) {
            List<Piece> pieces = pieces(text);
            for (int p = 0; p + 1 < pieces.size(); p++) {
                if (pieces.get(p).is().equals(":" + k) && pieces.get(p + 1).is().equals("(")) {
                    return true;
                }
            }
            return false;
        }

        /** For `named`: the value before the block of each scalar bind variable (from 1) which the block only reads (`gives`), else null. */
        private static java.util.function.IntFunction<String> valueRead(Gives[] gives, List<CobolDescription.Pair<String, List<String>>> before) {
            return n -> n <= gives.length && n <= before.size() && gives[n - 1] == Gives.NOT ? before.get(n - 1).first : null;
        }

        /**
         * Whether the block `text` only reads its bind variable `k` (from 0), an argument of a call: the database compiles it, without executing
         * it, with an expression in the place of the variable (`compiledOnly`), which no OUT or IN OUT parameter takes (PLS-00363). Null
         * where that does not tell, as where the block has a host table as a whole, whose type is not that of the parameter. Not in the log of the
         * database, as run asks nothing.
         */
        private Boolean readsEmpty(String text, List<Bound> binds, int k) throws Failed {
            List<String> kinds = compiledKinds(binds);
            try {
                return switch (toldOfExpression(this::compile, compiledOnly(text, kinds, k, kinds.get(k).equals("Raw") ? "HEXTORAW('00')" : "''"))) {
                    case FITS -> Boolean.TRUE;
                    case IS_ASSIGNED -> Boolean.FALSE;
                    case SQL_ONLY, NOT_COMPILED, NOT_ASKED -> null;
                };
            } catch (Failed f) {
                // The block has run: what else the database tells is no error of the program.
                return null;
            }
        }

        /** Executes a question of `compiledOnly`; not in the log of the database, as run asks nothing. */
        private void compile(String question) throws Failed {
            try (CallableStatement statement = connection().prepareCall(question)) {
                statement.execute();
            } catch (SQLException e) {
                throw failed(e);
            }
        }

        /**
         * What the parameters of the CALL `text` are, before it runs: of each of `binds` which has a value or is a CHARF ("Char"), and by the text
         * alone of the others, null where that does not tell. Through OCI a bind variable which the routine does not set keeps what was sent;
         * the driver gives NULL for it, as for one which the routine sets to NULL. So one of a parameter IN is not registered as an OUT parameter,
         * and one of which the database does not tell the parameter is refused, as is a CHARF which gets a value (`refuseCharfGiven`). First one question for all of them, which is enough where each is IN. `binds`: null for a cursor variable;
         * `kinds`: those of `compiledKinds`.
         */
        private ParameterMode[] parametersOfCall(String text, List<Bind> binds, List<String> kinds) throws Failed {
            Gives[] gives = gives(text);
            ParameterMode[] modes = new ParameterMode[binds.size()];
            java.util.Set<Integer> asked = new java.util.LinkedHashSet<>();
            for (int k = 0; k < modes.length; k++) {
                Bind b = binds.get(k);
                Gives of = k < gives.length ? gives[k] : Gives.PERHAPS;
                modes[k] = of == Gives.NOT ? ParameterMode.IN : of == Gives.SURELY ? ParameterMode.GIVES : null;
                if (modes[k] == null && b != null && !isLocator(b.kind) && (b.value != null || b.kind.equals("Char"))) {
                    asked.add(k);
                }
            }
            boolean all = asked.size() > 1
                    && toldOfExpression(this::compile, compiledOnly(text, kinds, k -> asked.contains(k) ? expressionOf(kinds.get(k)) : null)) == Expression.FITS;
            for (int k : asked) {
                modes[k] = all ? ParameterMode.IN : modeOf(this, this::compile, text, gives, kinds, k);
                if (modes[k] == ParameterMode.NOT_COMPILED) {
                    // Nor for the others.
                    asked.forEach(j -> modes[j] = ParameterMode.NOT_COMPILED);
                    break;
                }
            }
            refuseCharfGiven(kinds, modes);
            for (int k : asked) {
                if (modes[k] == ParameterMode.UNKNOWN) {
                    throw Failed.refused("not supported in Java: whether CALL gives the bind variable " + (k + 1) + " a value, which the database does not tell,"
                            + " as where the user may not call DBMS_SQL: " + WRITE_BLOCK);
                }
                if (modes[k] == ParameterMode.UNKNOWN_SQL_ONLY) {
                    throw Failed.refused("not supported in Java: whether CALL gives the bind variable " + (k + 1) + " a value, which the database does not tell,"
                            + " as its text has a function which only SQL has, as DECODE: " + WRITE_CASE);
                }
            }
            return modes;
        }

        /** A CALL which has run although the database told that it does not compile (`ParameterMode.NOT_COMPILED`): what it gave cannot be told. */
        private static void refuseRanAllTheSame(ParameterMode[] modes) throws Failed {
            if (java.util.Arrays.asList(modes).contains(ParameterMode.NOT_COMPILED)) {
                throw Failed.refused(ranAllTheSame(WRITE_BLOCK));
            }
        }

        /** What a bind variable of a parameter IN has after the CALL: its value, and at a connection which keeps bytes those which were sent (`Bind.got`). */
        private void asSent(Bind b) {
            b.got = b.value == null || !isText(b.kind) || !carriesBytes() ? null : b.sent != null ? b.sent : b.value.getBytes(StandardCharsets.US_ASCII);
        }

        /**
         * Whether the block `text` has the host table of texts or numbers of the bind variable `i` (from 0) as a local table (`wrapped`, "PlainTable",
         * "CharPlain"), not as the bind variable of the driver: one of CHARF, as the driver binds no table of CHAR; one at more than one
         * place, for which the driver has ORA-17041; and one which the block reads, or of which it is not known (`directions`), as the driver does not give
         * back a table which is only read, and gives other characters then. One whose only place gets a value stays with the driver, but not where
         * the elements can have more bytes than the driver gives back, which the end of the wrapped block tells (`OVER_DRIVER`, T0908); as do
         * a table as a whole, which has to be of the type of a parameter, but not as a target of INTO, and one at a database in a set which is not
         * measured (`localElement`).
         */
        private boolean asLocal(String text, List<Bound> binds, int i, java.util.Map<String, List<Use>> uses, Boolean in) {
            Bound b = binds.get(i);
            List<Piece> pieces = pieces(text);
            if (asWhole(pieces, i + 1) && (b.charf || passedWhole(pieces, i + 1)) || b.kind.equals("Char") && !b.charf || b.kind.equals("Varchar2") && localElement(i) == 0) {
                return false;
            }
            long places = pieces.stream().filter(p -> p.is.equals(":" + (i + 1))).count();
            TableUse use = tableUse(uses, i + 1);
            boolean isLong = b.kind.equals("Varchar2") && tabled[i] > DRIVER_ELEMENT && !asWhole(pieces, i + 1);
            return b.charf || places > 1 || isLong || use == TableUse.READ || use == TableUse.ARGUMENT && !Boolean.FALSE.equals(in);
        }

        /** Gives the driver the elements of the host table `b` of texts or numbers as a PL/SQL table, each of at most `size` bytes. */
        private static void tableIn(CallableStatement statement, int at, Bound b, int size) throws SQLException, Failed {
            Object values;
            if (b.kind.equals("Number")) {
                BigDecimal[] numbers = new BigDecimal[b.elements.size()];
                for (int k = 0; k < numbers.length; k++) {
                    numbers[k] = b.elements.get(k) == null ? null : number(b.elements.get(k));
                }
                values = numbers;
            } else {
                values = b.elements.toArray(new String[0]);
            }
            int n = b.elements.size();
            oracle(statement, "setPlsqlIndexTable", new Class<?>[] {int.class, Object.class, int.class, int.class, int.class, int.class},
                    at, values, n, n, b.kind.equals("Number") ? Types.NUMERIC : Types.VARCHAR, size);
        }

        /** Tells the driver that the PL/SQL table of the host table `b` comes back, as `tableIn`. */
        private static void tableOut(CallableStatement statement, int at, Bound b, int size) throws SQLException, Failed {
            oracle(statement, "registerIndexTableOutParameter", new Class<?>[] {int.class, int.class, int.class, int.class},
                    at, b.elements.size(), b.kind.equals("Number") ? Types.NUMERIC : Types.VARCHAR, size);
        }

        /** The elements of a PL/SQL table which came back (`tableOut`). */
        private static List<String> tableBack(CallableStatement statement, int at) throws SQLException, Failed {
            List<String> elements = new ArrayList<>();
            for (Object e : (Object[]) oracle(statement, "getPlsqlIndexTable", new Class<?>[] {int.class}, at)) {
                elements.add(e == null ? null : e instanceof BigDecimal d ? numberText(d) : e.toString());
            }
            return elements;
        }

        /** Puts into `Bound.got` of a host table of texts which did not come back, as the block only reads it, the bytes of its host variables. */
        private static void asSent(Bound b) {
            if (b.kind.equals("Number")) {
                return;
            }
            List<byte[]> bytes = new ArrayList<>();
            for (int j = 0; j < b.elements.size(); j++) {
                // A text without bytes of its own is ASCII (`Bound.sent`).
                String e = b.elements.get(j);
                byte[] own = b.sent == null ? null : b.sent.get(j);
                bytes.add(e == null ? null : own != null ? own : e.getBytes(StandardCharsets.US_ASCII));
            }
            b.got = bytes;
        }

        @Override
        public long executeBlock(String text, List<Bound> binds) throws Failed {
            maybeCut = null;
            sendable(binds.stream().map(b -> b.is.equals("One") ? b.one : null).toList(), true);
            sized = sizes(binds.stream().map(b -> b.is.equals("One") ? b.one : null).toList());
            tabled = tableSizes(binds);
            // What each bind variable has before the block, for `keepEmpty`: the value of a scalar, or the elements of a host table.
            List<CobolDescription.Pair<String, List<String>>> before = new ArrayList<>();
            for (Bound b : binds) {
                before.add(new CobolDescription.Pair<>(b.is.equals("One") ? b.one.value : null, b.is.equals("Table") ? b.elements : null));
            }
            Connection c = connection();
            // The places of the bind variables, with what the parameters of calls do with the host tables among them (`directions`).
            java.util.Map<String, List<Use>> uses = new java.util.HashMap<>();
            gives(text, uses);
            Boolean[] in = new Boolean[binds.size()];
            if (isBlock(text)) {
                directions(text, binds, uses, in);
            }
            Gives[] gives = new Gives[binds.size()];
            for (int i = 0; i < gives.length; i++) {
                gives[i] = givesOf(uses, i + 1);
            }
            // The host tables which the block has as local tables, and for the driver the bytes of an element of each host table.
            java.util.Set<Integer> local = new java.util.TreeSet<>();
            int[] elementSizes = new int[binds.size()];
            // A block is wrapped (`wrapped`); CALL is as it is, each bind variable in and out.
            List<Slot> plan = new ArrayList<>();
            String sent = text;
            Wrapped columns = null;
            if (isBlock(text)) {
                List<String> kinds = new ArrayList<>();
                String[] types = new String[binds.size()];
                InBlock[] longs = new InBlock[binds.size()];
                // The CHARF host variables which are parameters of the block (`wrapped`).
                java.util.Set<Integer> parameters = new java.util.HashSet<>();
                for (int i = 0; i < types.length; i++) {
                    Bound b = binds.get(i);
                    longs[i] = longInBlock(b) ? InBlock.TEXT : InBlock.SHORT;
                    if (b.is.equals("One")) {
                        // CHARF ("Char") is a CHAR of the bytes of its host variable, with its blanks, as ODPI-C binds it there (`Oracle::bind_one`).
                        if (b.one.kind.equals("Char")) {
                            int size = (int) Math.min(charSize(List.of(List.of(b.one)), 0), Integer.MAX_VALUE);
                            // One which the block only reads is a VARCHAR2 of all its bytes, from which the block has it as a parameter IN CHAR.
                            boolean incomplete = incomplete(b);
                            if (incomplete && gives[i] != Gives.NOT) {
                                throw Failed.refused(incompleteCharf(i + 1, 0, b.one.sent));
                            }
                            if (incomplete) {
                                parameters.add(i + 1);
                            }
                            int bytes = charfBytes(i + 1, java.util.Collections.singletonList(b.one.value), size, gives[i], false);
                            types[i] = (incomplete ? " VARCHAR2(" : " CHAR(") + bytes + " BYTE)";
                            if (longs[i] == InBlock.TEXT) {
                                // A CHAR has all its bytes, as the blanks are among them, but not while it is NULL.
                                boolean own = b.one.value != null && gives[i] == Gives.NOT && (incomplete ? b.one.sent.length : bytes) > SQL_TEXT;
                                longs[i] = own ? InBlock.OWN : InBlock.CHAR;
                            }
                        }
                        kinds.add(b.one.kind.equals("Char") ? "Text" : b.one.kind);
                        continue;
                    }
                    // A cursor variable at a connection of RAW_ROUTE becomes a cursor of DBMS_SQL in the block (`dbmsConverted`, T0357).
                    if (b.is.equals("Cursor")) {
                        kinds.add(rawRoute() ? "Cursor" : "Kept");
                        continue;
                    }
                    elementSizes[i] = b.kind.equals("Number") ? 22 : driverElement(i);
                    // A host table of texts at a connection of RAW_ROUTE, or of RAW, is a local table whose elements go in and out as
                    // hexadecimal characters (T0358).
                    String kind = b.kind.equals("Raw") ? "RawTable" : rawRoute() && b.kind.equals("Varchar2") ? "TextTable" : rawRoute() && b.charf ? "CharTable"
                            : asLocal(text, binds, i, uses, in[i]) ? b.charf ? "CharPlain" : "PlainTable" : "Kept";
                    if (kind.equals("CharTable") || kind.equals("CharPlain")) {
                        int size = charfBytes(i + 1, b.elements, b.declared, gives[i], true);
                        for (int e = 0; e < b.sent.size() && !charsetsDiffer() && tableUse(uses, i + 1) != TableUse.GIVEN; e++) {
                            if (endsIncomplete(b.sent.get(e), charset())) {
                                throw Failed.refused(incompleteCharf(i + 1, e + 1, b.sent.get(e)));
                            }
                        }
                        if (size > DRIVER_ELEMENT && !rawRoute()) {
                            throw Failed.refused(overDriverElement(i + 1, 1, size));
                        }
                        elementSizes[i] = Math.max(size, Math.min(b.declared, DRIVER_ELEMENT));
                        types[i] = " CHAR(" + size + " BYTE)";
                    } else if (kind.equals("PlainTable")) {
                        types[i] = b.kind.equals("Number") ? " NUMBER" : " VARCHAR2(" + localElement(i) + " BYTE)";
                    }
                    if (!kind.equals("Kept")) {
                        local.add(i + 1);
                    }
                    kinds.add(kind);
                }
                Wrapped w = wrapped(text, kinds, rawRoute(), k -> types[k - 1] != null ? types[k - 1] : textType(k), k -> longs[k - 1], k -> tabled[k - 1],
                        k -> types[k - 1], parameters::contains, uses);
                sent = w.text();
                plan = w.slots();
                columns = w;
            } else {
                for (int i = 0; i < binds.size(); i++) {
                    if (binds.get(i).is.equals("Table") && binds.get(i).kind.equals("Raw")) {
                        // Not reached: CALL with a host table is refused before (`CobolSql`, "host tables other than those of ...").
                        throw new IllegalStateException("internal error: a host table of RAW in a CALL, the bind variable " + (i + 1));
                    }
                    plan.add(new Slot(i + 1, binds.get(i).is.equals("One") ? "InOut" : "Kept"));
                }
            }
            // Of a CALL, which has its cursor variables here (`execute` has the others).
            ParameterMode[] modes = new ParameterMode[binds.size()];
            boolean raw = rawRoute();
            if (raw) {
                for (int i = 0; i < binds.size(); i++) {
                    Bound b = binds.get(i);
                    if (b.is.equals("One") && isText(b.one.kind) && !isBlock(text)) {
                        throw Failed.refused(charsOnly("the bind variable " + (i + 1) + " of CALL, which gives back a text", "CALL binds the variables"
                                + " of the routine as they are, so that no function can be put round them, as in a block (CobolDatabase.wrapped)"));
                    }
                    if (b.is.equals("Table") && !b.kind.equals("Number") && !isBlock(text)) {
                        throw Failed.refused(charsOnly("the host table of the bind variable " + (i + 1) + " of CALL, whose elements it gives back",
                                "the driver gives the elements of a PL/SQL table only as characters (getPlsqlIndexTable), and CALL binds the"
                                        + " variables of the routine as they are, so that no function can be put round them, as in a block (CobolDatabase.wrapped)"));
                    }
                }
            }
            // The hexadecimal characters of the bytes of the elements of each host table of the kind "TextTable", "CharTable" or "RawTable" (`wrapped`).
            // After the refusals of `wrapped` and of the RAW route, which come first as before; before anything runs.
            if (!isBlock(text)) {
                modes = parametersOfCall(text, binds.stream().map(b -> b.is.equals("One") ? b.one : null).toList(), compiledKinds(binds));
            }
            Map<Integer, String[][]> hexIn = new java.util.HashMap<>();
            for (Slot slot : plan) {
                if (slot.how().equals("TableIn")) {
                    hexIn.put(slot.k(), tableHex(binds.get(slot.k() - 1), slot.k(), clientSet));
                }
            }
            CallableStatement statement;
            try {
                statement = c.prepareCall(forDriver(sent));
            } catch (SQLException e) {
                throw sent.equals(text) ? failed(e, columns).in(text) : failed(e, columns).rewritten("a block goes wrapped (wrapped)");
            }
            boolean kept = false;
            // The cursors of DBMS_SQL which the block made, closed again where the block is not done (`dbmsConverted`).
            List<CobolDescription.Pair<String, Dbms>> converted = new ArrayList<>();
            boolean registered = false;
            try {
                for (int p = 0; p < plan.size(); p++) {
                    // Before any value, as in `sizeBinds`.
                    Slot slot = plan.get(p);
                    String value = slot.how().equals("Direct") ? binds.get(slot.k() - 1).one.value : null;
                    if (slot.how().equals("Empty") || slot.how().equals("Direct") && (value == null || value.length() <= SQL_TEXT)) {
                        sized(statement, p + 1, Types.VARCHAR);
                    }
                }
                for (int p = 0; p < plan.size(); p++) {
                    int at = p + 1;
                    Slot slot = plan.get(p);
                    Bound b = binds.get(slot.k() - 1);
                    switch (slot.how()) {
                        case "In" -> bind(statement, at, b.one, heldLobs, true);
                        // A CHARF as the fixed CHAR of a statement of SQL, which is compared blank-padded.
                        case "Direct" -> bind(statement, at, b.one, heldLobs, !b.one.kind.equals("Char"));
                        case "InBytes" -> statement.setBytes(at, b.one.sent);
                        // The empty text of a bind of more than 4000 bytes in a statement of SQL of the block (`widened`).
                        case "Empty" -> bind(statement, at, new Bind(null, b.one.kind.equals("National") ? "National" : "Text"), heldLobs, true);
                        // A text as the RAW of `wrapped` at a connection of RAW_ROUTE.
                        case "Out" -> statement.registerOutParameter(at, raw && isText(b.one.kind) ? Types.VARBINARY : sqlType(b.one.kind));
                        case "CursorNumber", "NullGiven" -> statement.registerOutParameter(at, Types.NUMERIC);
                        case "CursorTypes" -> statement.registerOutParameter(at, Types.VARCHAR);
                        case "CursorRows" -> statement.registerOutParameter(at, Types.REF_CURSOR);
                        // A host table which the block has as a local table, as the driver binds it.
                        case "PlainIn" -> tableIn(statement, at, b, elementSizes[slot.k() - 1]);
                        case "PlainOut" -> tableOut(statement, at, b, elementSizes[slot.k() - 1]);
                        // A host table of "TextTable", "CharTable" or "RawTable": the hexadecimal characters of the bytes of its elements, in and out (`wrapped`).
                        case "TableIn", "TableInRest", "TableInLast" -> {
                            String[] hex = hexIn.get(slot.k())[slot.how().equals("TableIn") ? 0 : slot.how().equals("TableInRest") ? 1 : 2];
                            oracle(statement, "setPlsqlIndexTable", new Class<?>[] {int.class, Object.class, int.class, int.class, int.class, int.class},
                                    at, hex, hex.length, hex.length, Types.VARCHAR, TABLE_HEX_MOST);
                        }
                        case "TableOut", "TableOutRest", "TableOutLast" -> {
                            int n = b.elements.size();
                            oracle(statement, "registerIndexTableOutParameter", new Class<?>[] {int.class, int.class, int.class, int.class},
                                    at, n, Types.VARCHAR, TABLE_HEX_MOST);
                        }
                        case "InOut" -> {
                            bind(statement, at, b.one, heldLobs, true);
                            if (!isLocator(b.one.kind) && modes[slot.k() - 1] != ParameterMode.IN) {
                                statement.registerOutParameter(at, sqlType(b.one.kind));
                            }
                        }
                        default -> {
                            if (b.is.equals("Cursor")) {
                                statement.registerOutParameter(at, Types.REF_CURSOR);
                                continue;
                            }
                            if (b.kind.equals("Char")) {
                                throw Failed.refused(b.charf
                                        ? "not supported in Java: a host table of CHARF as a whole, as an argument of a routine, which Oracle maps only to a PL/SQL"
                                                + " table of CHAR (Pro*COBOL Programmer's Guide 10.2, 6-11, Table 6-1), but which the JDBC driver"
                                                + " binds so that Oracle takes it for a table of VARCHAR2 too"
                                        : "not supported in Java: a host table of EXEC SQL VAR CHARZ or LONG in a block of PL/SQL, which run binds as a PL/SQL"
                                                + " table of CHAR, but which the JDBC driver binds so that Oracle takes it for a table of VARCHAR2");
                            }
                            if (gives[slot.k() - 1] == Gives.PERHAPS && !Boolean.FALSE.equals(in[slot.k() - 1])) {
                                throw Failed.refused(unknownMode(text, slot.k()));
                            }
                            tableIn(statement, at, b, elementSizes[slot.k() - 1]);
                            // One which the block only reads is IN: the driver does not give it back.
                            if (gives[slot.k() - 1] != Gives.NOT) {
                                tableOut(statement, at, b, elementSizes[slot.k() - 1]);
                            }
                        }
                    }
                }
                try {
                    statement.execute();
                } catch (SQLException e) {
                    String over = givenOverDriver(e.getErrorCode(), e.getMessage());
                    if (over != null) {
                        throw Failed.refused(over);
                    }
                    // A CREATE of dynamic SQL in the block which does not compile: a success with a warning in OCI, an exception of the driver.
                    if (e.getErrorCode() != 24344) {
                        throw e;
                    }
                    for (Gives g : gives) {
                        if (g != Gives.NOT) {
                            throw Failed.refused("not supported in Java: a block which gives values back and in which a CREATE does not compile (ORA-24344), as the JDBC "
                                    + "driver then gives no values");
                        }
                    }
                    warnings.add(24344);
                    rowid = null;
                    return Math.max(statement.getUpdateCount(), 0);
                }
                refuseRanAllTheSame(modes);
                List<CobolDescription.Pair<String, ResultSet>> opened = new ArrayList<>();
                BigDecimal dbmsNumber = null;
                String dbmsTypes = null;
                for (int p = 0; p < plan.size(); p++) {
                    int at = p + 1;
                    Slot slot = plan.get(p);
                    Bound b = binds.get(slot.k() - 1);
                    switch (slot.how()) {
                        case "In", "InBytes", "TableIn", "TableInRest", "TableInLast", "PlainIn", "Empty", "Direct" -> {
                        }
                        case "NullGiven" -> {
                            if (statement.getInt(at) > 0) {
                                throw Failed.refused(nullGiven(slot.k(), statement.getInt(at)));
                            }
                        }
                        case "PlainOut" -> b.elements = tableBack(statement, at);
                        case "TableOut" -> {
                            // The bytes which PL/SQL has (`wrapped`); a text only tells NULL from a value (`Bound.got`).
                            List<String> elements = new ArrayList<>();
                            List<byte[]> bytes = new ArrayList<>();
                            for (Object e : (Object[]) oracle(statement, "getPlsqlIndexTable", new Class<?>[] {int.class}, at)) {
                                byte[] one = e == null ? null : java.util.HexFormat.of().parseHex(e.toString());
                                elements.add(one == null ? null : "");
                                bytes.add(one);
                            }
                            b.elements = elements;
                            b.got = bytes;
                        }
                        // The bytes after the first of `TABLE_HEX_MOST` hexadecimal characters of each element, after "TableOut" of the same table, and then the byte 32767.
                        case "TableOutRest", "TableOutLast" -> {
                            Object[] rest = (Object[]) oracle(statement, "getPlsqlIndexTable", new Class<?>[] {int.class}, at);
                            for (int e = 0; e < rest.length && e < b.got.size(); e++) {
                                if (rest[e] != null && b.got.get(e) != null) {
                                    byte[] more = java.util.HexFormat.of().parseHex(rest[e].toString());
                                    byte[] whole = java.util.Arrays.copyOf(b.got.get(e), b.got.get(e).length + more.length);
                                    System.arraycopy(more, 0, whole, whole.length - more.length, more.length);
                                    b.got.set(e, whole);
                                }
                            }
                        }
                        // A cursor variable of `dbmsConverted`: a cursor of DBMS_SQL and its types, or else a REF CURSOR, in this order.
                        case "CursorNumber" -> dbmsNumber = statement.getBigDecimal(at);
                        case "CursorTypes" -> dbmsTypes = statement.getString(at);
                        case "CursorRows" -> {
                            if (dbmsNumber != null) {
                                converted.add(new CobolDescription.Pair<>(b.cursor, new Dbms(c, dbmsNumber.longValueExact(), dbmsTypes(dbmsTypes))));
                            } else {
                                // One which the block did not open is NULL, as below.
                                ResultSet rows = statement.getObject(at, ResultSet.class);
                                if (rows != null) {
                                    oneByOne(rows);
                                    opened.add(new CobolDescription.Pair<>(b.cursor, rows));
                                }
                            }
                            dbmsNumber = null;
                            dbmsTypes = null;
                        }
                        case "Out" -> {
                            if (raw && isText(b.one.kind)) {
                                // The bytes which PL/SQL has (`wrapped`); the text only tells NULL from a value (`Value.chars`).
                                byte[] got = statement.getBytes(at);
                                b.one.value = got == null ? null : "";
                                b.one.got = got;
                            } else {
                                b.one.value = givenBack(statement, at, b.one);
                                b.one.got = gotBytes(statement, at, b.one);
                            }
                        }
                        case "InOut" -> {
                            if (modes[slot.k() - 1] == ParameterMode.IN) {
                                asSent(b.one);
                            } else {
                                b.one.value = givenBack(statement, at, b.one);
                                b.one.got = gotBytes(statement, at, b.one);
                            }
                        }
                        default -> {
                            if (b.is.equals("Cursor")) {
                                // One which the block did not open is NULL, and a FETCH from it gets what the database says of a
                                // cursor which is not open.
                                ResultSet rows = statement.getObject(at, ResultSet.class);
                                if (rows != null) {
                                    oneByOne(rows);
                                    opened.add(new CobolDescription.Pair<>(b.cursor, rows));
                                }
                                continue;
                            }
                            if (gives[slot.k() - 1] == Gives.NOT) {
                                continue;
                            }
                            b.elements = tableBack(statement, at);
                        }
                    }
                }
                List<Bind> ones = new ArrayList<>();
                for (Bound b : binds) {
                    ones.add(b.is.equals("One") ? b.one : null);
                }
                for (int i = 0; i < gives.length; i++) {
                    // The bytes of the host variables which stay as they are, where the connection has bytes (`Bound.got`).
                    if (gives[i] == Gives.NOT && binds.get(i).is.equals("Table") && binds.get(i).got == null && carriesBytes()) {
                        asSent(binds.get(i));
                    }
                }
                // For a CALL `parametersOfCall` has told it.
                if (isBlock(text)) {
                    keepEmpty(text, binds, before, uses, gives, in, local);
                }
                refuseTableArguments(text, binds, local, hexIn, before, uses, gives);
                cutGiven(text, ones);
                cutGivenElements(text, binds);
                nationalGiven(text, ones);
                long n = Math.max(statement.getUpdateCount(), 0);
                // None after a block of PL/SQL or a CALL, as OCI_ATTR_ROWID measured with Oracle Database Free 23.
                rowid = null;
                for (CobolDescription.Pair<String, Dbms> o : converted) {
                    Open was = cursors.put(o.first, new Open(current, null, null, List.of(), List.of(), null, true, o.second));
                    if (was != null) {
                        forget(was);
                    }
                }
                for (CobolDescription.Pair<String, ResultSet> o : opened) {
                    Open was = cursors.put(o.first, new Open(current, statement, o.second, List.of(), List.of(), null, true, null));
                    // Its rows go; its statement only where no other cursor variable, of the same earlier block, still has it
                    // (`forget`, as `close` does, T0358).
                    if (was != null) {
                        forget(was);
                    }
                    kept = true;
                }
                registered = true;
                return n;
            } catch (SQLException e) {
                throw sent.equals(text) ? failed(e, columns).in(text) : failed(e, columns).rewritten("a block goes wrapped (wrapped)");
            } finally {
                if (!registered) {
                    for (CobolDescription.Pair<String, Dbms> o : converted) {
                        dbmsClosed(o.second);
                    }
                }
                if (!kept) {
                    try {
                        statement.close();
                    } catch (SQLException e) {
                        // Nothing is left of it.
                    }
                }
            }
        }

        @Override
        public Many executeMany(String text, List<List<Bind>> rows) {
            Connection c;
            try {
                // Each row before any is sent.
                for (List<Bind> row : rows) {
                    sendable(row, false);
                }
                c = connection();
            } catch (Failed f) {
                return new Many(0, f);
            }
            Sent sent;
            try {
                sent = sent(text, rows);
            } catch (Failed f) {
                return new Many(0, f);
            }
            try (PreparedStatement statement = c.prepareStatement(forDriver(sent.text))) {
                sizeBinds(statement, sent, rows);
                for (List<Bind> row : rows) {
                    bindRow(statement, sent, row);
                    statement.addBatch();
                }
                try {
                    return new Many(rowsOf(statement.executeLargeBatch()), null);
                } catch (java.sql.BatchUpdateException e) {
                    return new Many(rowsOf(e.getLargeUpdateCounts()), failed(e));
                }
            } catch (SQLException e) {
                return new Many(0, failed(e));
            } catch (Failed f) {
                return new Many(0, f);
            }
        }

        /** The rows which a batch changed, from the counts of its rows. */
        private static long rowsOf(long[] counts) throws Failed {
            long n = 0;
            for (long k : counts) {
                if (k == Statement.SUCCESS_NO_INFO) {
                    throw Failed.refused("not supported in Java: the JDBC driver does not tell how many rows INSERT, UPDATE, DELETE or MERGE with host tables changed (Statement.SUCCESS_NO_INFO), which SQLERRD(3) has");
                }
                if (k > 0) {
                    n += k;
                }
            }
            return n;
        }

        @Override
        public Returned returning(String text, List<Bind> binds, List<Returning> into) throws Failed {
            sendable(binds, false);
            Connection c = connection();
            Sent sql = sent(text, List.of(binds));
            String sent = sql.text;
            // At a database of the set of NLS_LANG whose bytes the driver converts (JA16SJIS), each text comes as the pieces of DUMP
            // of the bytes which the database has (`returnedRaw`), as the driver gives it only as characters.
            boolean dumped = false;
            for (Returning r : into) {
                dumped |= r.isText() && rawRoute();
            }
            if (dumped) {
                sent = returnedRaw(sent, binds.size(), into);
            }
            // The column of the returned rows, from 1, where each of INTO starts.
            int[] column = new int[into.size()];
            try (PreparedStatement statement = c.prepareStatement(forDriver(sent))) {
                sizeBinds(statement, sql, List.of(binds));
                bindRow(statement, sql, binds);
                int first = sql.place(binds.size());
                int place = first;
                for (int j = 0; j < into.size(); j++) {
                    Returning r = into.get(j);
                    column[j] = place - first + 1;
                    if (r.isNumber()) {
                        oracle(statement, "registerReturnParameter", new Class<?>[] {int.class, int.class}, place, Types.NUMERIC);
                    } else if (r.isText() && dumped) {
                        for (int p = 0; p < RETURNED_PIECES; p++) {
                            oracle(statement, "registerReturnParameter", new Class<?>[] {int.class, int.class, int.class}, place + p, Types.VARCHAR, 4000);
                        }
                        place += RETURNED_PIECES - 1;
                    } else if (r.isText()) {
                        oracle(statement, "registerReturnParameter", new Class<?>[] {int.class, int.class, int.class}, place, Types.VARCHAR, 32767);
                    } else if (r.isRaw()) {
                        // A RAW, whose bytes come with no conversion (Table 4-9 on 4-31), as `oracle::returning` takes it.
                        oracle(statement, "registerReturnParameter", new Class<?>[] {int.class, int.class, int.class}, place, Types.VARBINARY, 32767);
                    } else if (r.isNational()) {
                        // In the national character set, as a PIC N host variable has it (14.8.5), as `oracle::returning` takes an
                        // NVARCHAR2: a VARCHAR of the national form of use (the driver refuses NVARCHAR here with ORA-17068, measured
                        // with ojdbc11 23.26.4).
                        oracle(statement, "setFormOfUse", new Class<?>[] {int.class, short.class}, place, (short) 2);
                        oracle(statement, "registerReturnParameter", new Class<?>[] {int.class, int.class, int.class}, place, Types.VARCHAR, 32767);
                    } else {
                        // A locator of a LOB: the LOB of each row, which the database keeps for its handle (Pro*COBOL
                        // Programmer's Guide 10.2, 13-5, 13-8).
                        oracle(statement, "registerReturnParameter", new Class<?>[] {int.class, int.class}, place, lobType(r.kind()));
                    }
                    place++;
                }
                long count = statement.executeLargeUpdate();
                List<List<String>> rows = new ArrayList<>();
                List<List<byte[]>> chars = new ArrayList<>();
                String at = current;
                // A text of the database as its bytes where the connection keeps them (`carriesBytes`), as `cell`.
                boolean kept = carriesBytes();
                try (ResultSet returned = (ResultSet) oracle(statement, "getReturnResultSet", new Class<?>[] {})) {
                    while (returned.next()) {
                        List<String> row = new ArrayList<>();
                        List<byte[]> rowChars = new ArrayList<>();
                        for (int j = 0; j < into.size(); j++) {
                            Returning r = into.get(j);
                            if (r.isNumber()) {
                                row.add(numberText(returned.getBigDecimal(column[j])));
                                rowChars.add(null);
                            } else if (r.isText() && dumped) {
                                byte[] b = dumpedBytes(returned, column[j], RETURNED_PIECES, true);
                                // The text only tells NULL from a value; the bytes are the value (`Value.chars`).
                                row.add(b == null ? null : "");
                                rowChars.add(b);
                            } else if (r.isText()) {
                                row.add(returned.getString(column[j]));
                                rowChars.add(kept ? returned.getBytes(column[j]) : null);
                            } else if (r.isRaw()) {
                                // The bytes of the RAW as they are; the text only tells NULL from a value.
                                byte[] b = returned.getBytes(column[j]);
                                row.add(b == null ? null : "");
                                rowChars.add(b);
                            } else if (r.isNational()) {
                                row.add(returned.getNString(column[j]));
                                rowChars.add(null);
                            } else {
                                rowChars.add(null);
                                Object lob = lobOf(returned, column[j], r.kind());
                                if (lob == null) {
                                    heldLobs.remove(r.handle());
                                    row.add(null);
                                } else {
                                    heldLobs.put(r.handle(), new LobRef(at, lob, r.kind()));
                                    row.add("");
                                }
                            }
                        }
                        rows.add(row);
                        chars.add(rowChars);
                    }
                }
                // The driver cannot ask for the ROWID with DML returning of its own in the same statement (JDBC
                // Developer's Guide 23, 4.6.4): none here, so a SQLROWIDGET after RETURNING is refused.
                rowid = null;
                return new Returned(count, rows, chars);
            } catch (SQLException e) {
                throw sent.equals(text) ? failed(e).in(text) : failed(e).rewritten("its bind variables went as bytes, or its texts come back as pieces of DUMP (Jdbc.sent, returnedRaw)");
            }
        }

        @Override
        public void open(String cursor, String text, List<Bind> binds, int ahead, boolean scrollable, List<Boolean> locators, List<Boolean> nationals, List<Boolean> raws) throws Failed {
            sendable(binds, false);
            atFetch.remove(cursor);
            aheads.remove(cursor);
            Connection c = connection();
            PreparedStatement statement = null;
            int taken = 0;
            // The text which went to the driver, in which the offset of a parse error counts (`Failed.in`).
            String went = null;
            try {
                // The text of the query itself goes to the log (`Logged`), as ODPI-C sends it; here it may be wrapped (`raw`).
                Sent sql = sent(text, List.of(binds));
                String asBytes = sql.text;
                went = asBytes;
                if (!scrollable && withLong(c, asBytes, locators)) {
                    openedByDbms(c, cursor, sql, binds, nationals, raws);
                    return;
                }
                Raw raw = raw(c, asBytes, nationals, locators, longBind(sql, binds));
                String sent = raw == null ? asBytes : raw.text();
                went = sent;
                statement = scrollable ? c.prepareStatement(forDriver(sent), ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY) : c.prepareStatement(forDriver(sent));
                forRows(statement, nationals, raws, raw);
                taken = ahead == 0 || hasLong(statement.getMetaData()) ? 0 : ahead;
                if (!scrollable && isForUpdate(text)) {
                    // The text is parsed: its errors are those of the query (`forRows`).
                    openedForUpdate(c, cursor, sent, sql, binds, nationals, raws, raw);
                    return;
                }
                sizeBinds(statement, sql, List.of(binds));
                bindRow(statement, sql, binds);
                ResultSet rows = statement.executeQuery();
                Open made = new Open(current, statement, rows, List.copyOf(nationals), List.copyOf(raws), raw, false, null);
                if (taken > 0) {
                    Ahead a = new Ahead(taken);
                    a.fill(made, taken);
                    aheads.put(cursor, a);
                }
                Open was = cursors.put(cursor, made);
                if (was != null) {
                    quietly(was);
                }
                statement = null;
            } catch (SQLException e) {
                Failed f = text.equals(went) ? failed(e).in(text) : failed(e).rewritten("its bind variables went as bytes, or its RAW columns as hexadecimal characters (Jdbc.sent, raw)");
                // With rows fetched ahead the execution fetches the first ones, and has the error of any of them.
                if (taken > 0 || !failsAtFetch(c, text, binds, e)) {
                    throw f;
                }
                Open was = cursors.remove(cursor);
                if (was != null) {
                    forget(was);
                }
                atFetch.put(cursor, new AtFetch(current, f));
            } finally {
                if (statement != null) {
                    try {
                        statement.close();
                    } catch (SQLException e) {
                        // Nothing is left of it.
                    }
                }
            }
        }

        /** The cursors of which rows are fetched ahead, by their name. */
        private final java.util.Map<String, Ahead> aheads = new java.util.HashMap<>();

        /** Whether a column of a query is a LONG or a LOB, with which no rows are fetched ahead (Pro*COBOL Programmer's Guide 10.2, 14-26). */
        private static boolean hasLong(ResultSetMetaData m) throws SQLException {
            for (int i = 1; m != null && i <= m.getColumnCount(); i++) {
                if (List.of("LONG", "LONG RAW", "CLOB", "NCLOB", "BLOB", "BFILE").contains(m.getColumnTypeName(i))) {
                    return true;
                }
            }
            return false;
        }

        /** Has the driver get the rows of a cursor variable one by one: without the size of the statement too it gets more after the first ones. */
        private static void oneByOne(ResultSet rows) throws SQLException {
            rows.setFetchSize(1);
            if (rows.getStatement() != null) {
                rows.getStatement().setFetchSize(1);
            }
        }

        /**
         * The rows of a cursor which are fetched ahead, PREFETCH: `rows` of them with the execution, and one more than that with each FETCH
         * which finds none left. An error of any row of a batch is that of the statement which fetches the batch, whose rows are lost, and
         * a warning of one comes with the first FETCH from it: as the client of Oracle does it (design/probes/procobol-sqlca). The driver
         * gets the rows one by one, as it loses the warnings of a batch which reaches the end.
         */
        private static final class Ahead {
            final int rows;
            private final java.util.ArrayDeque<Object> held = new java.util.ArrayDeque<>();
            private boolean warned;
            private boolean ended;

            Ahead(int rows) {
                this.rows = rows;
            }

            /** A row, whose RAW columns are hexadecimal characters in `plain` and bytes in `hexed`. */
            private record Two(List<CobolDescription.Cell> plain, List<CobolDescription.Cell> hexed) {
            }

            private void fill(Open open, int n) throws SQLException {
                List<Boolean> raw = new ArrayList<>();
                ResultSetMetaData m = open.rows.getMetaData();
                int columns = open.raw == null ? m.getColumnCount() : open.raw.at().length;
                for (int k = 0; k < columns; k++) {
                    raw.add(m.getColumnTypeName(open.raw == null ? k + 1 : open.raw.at()[k]).equals("RAW"));
                }
                while (held.size() < n && !ended) {
                    if (!open.rows.next()) {
                        ended = true;
                        break;
                    }
                    Statement statement = open.rows.getStatement();
                    if (statement != null && statement.getWarnings() != null) {
                        warned = true;
                        statement.clearWarnings();
                    }
                    try {
                        List<CobolDescription.Cell> plain = row(open.rows, null, open.nationals, open.raws, List.of(), open.raw, false, new ArrayList<>(), 0);
                        held.add(new Two(plain, raw.contains(Boolean.TRUE) ? row(open.rows, null, open.nationals, open.raws, raw, open.raw, false, new ArrayList<>(), 0) : plain));
                    } catch (Failed refused) {
                        // It is refused when the program fetches the row.
                        held.add(refused);
                    }
                }
            }

            /** The next row, or null after the last one. */
            List<CobolDescription.Cell> next(Open open, List<Integer> warnings) throws SQLException, Failed {
                if (held.isEmpty()) {
                    fill(open, rows + 1);
                }
                Object next = held.poll();
                if (next == null) {
                    return null;
                }
                if (warned) {
                    warnings.add(24347);
                    warned = false;
                }
                if (next instanceof Failed f) {
                    throw f;
                }
                Two two = (Two) next;
                List<CobolDescription.Cell> out = new ArrayList<>(two.plain());
                for (int k = 0; k < out.size() && k < open.hexed.size(); k++) {
                    if (Boolean.TRUE.equals(open.hexed.get(k))) {
                        out.set(k, two.hexed().get(k));
                    }
                }
                return out;
            }
        }

        /** The cursors whose first FETCH ends with an error (`failsAtFetch`), by their name; those of the next FETCH end with ORA-01002. */
        private final java.util.Map<String, AtFetch> atFetch = new java.util.HashMap<>();

        /** What the next FETCH ends with, on the connection `connection`. */
        private record AtFetch(String connection, Failed failed) {}

        /** What a FETCH of a cursor of `atFetch` ends with; nothing for the others. */
        private void failsNow(String cursor) throws Failed {
            AtFetch f = atFetch.get(cursor);
            if (f != null) {
                atFetch.put(cursor, new AtFetch(f.connection(), Failed.database(1002, "ORA-01002: fetch out of sequence")));
                throw f.failed();
            }
        }

        /** The errors which OCI has when it executes a query, not when it evaluates a row: locks, limits of the session, and an interrupt. */
        private static final List<Integer> AT_EXECUTE = List.of(54, 60, 1000, 1013, 4021, 4068, 30006);

        /**
         * Whether the query `text`, whose executeQuery ended with `e`, fails only when a row is fetched. executeQuery fetches the first row as well,
         * while an OPEN of Pro*COBOL only "identifies the active set" and FETCH retrieves the rows (Programmer's Guide 10.2, 5-9, 5-10), and
         * OCI without rows fetched ahead has the error of the first row with the first fetch (design/probes/procobol-sqlca). A block opens it as a
         * REF CURSOR, without a fetch: ORA-06550 is an error of its text. PL/SQL evaluates an expression of bind variables only at the OPEN, so
         * that another error there is one of the evaluation too, but for `AT_EXECUTE`.
         */
        private boolean failsAtFetch(Connection c, String text, List<Bind> binds, SQLException e) {
            if (e.getErrorCode() <= 0 || e.getErrorCode() >= 17000 && e.getErrorCode() < 18000 || AT_EXECUTE.contains(e.getErrorCode())) {
                return false;
            }
            try {
                Sent sent = sent(text, List.of(binds));
                String block = "DECLARE COBALTITE_Q SYS_REFCURSOR; BEGIN OPEN COBALTITE_Q FOR " + sent.text.stripTrailing() + "\n; CLOSE COBALTITE_Q; END;";
                try (CallableStatement statement = c.prepareCall(forDriver(block))) {
                    sizeBinds(statement, sent, List.of(binds));
                    bindRow(statement, sent, binds);
                    statement.execute();
                    return true;
                }
            } catch (SQLException again) {
                return again.getErrorCode() == e.getErrorCode();
            } catch (Failed refused) {
                return false;
            }
        }

        /**
         * Opens the query `query` with a FOR UPDATE clause as a REF CURSOR of a block, whose binds are those of `sql`: executeQuery
         * fetches the first row, which the program would get after the transaction ended, where "a Fetch out of Sequence error" is
         * due (Pro*COBOL Programmer's Guide 10.2, 3-16), while a REF CURSOR has no row before the first FETCH and then one at a time
         * (design/probes/procobol-sqlca). The query is dynamic SQL in the block, so that its errors have their own numbers and not
         * ORA-06550; it goes as literals, after which the place of the cursor is that behind the bind variables.
         */
        private void openedForUpdate(Connection c, String cursor, String query, Sent sql, List<Bind> binds, List<Boolean> nationals, List<Boolean> raws, Raw raw) throws Failed {
            int places = sql.place(binds.size()) - 1;
            StringBuilder block = new StringBuilder("DECLARE COBALTITE_Q SYS_REFCURSOR; BEGIN OPEN COBALTITE_Q FOR ");
            block.append(literals(query));
            for (int i = 1; i <= places; i++) {
                block.append(i == 1 ? " USING :" : ", :").append(i);
            }
            block.append("; :").append(places + 1).append(" := COBALTITE_Q; END;");
            CallableStatement statement = null;
            try {
                statement = c.prepareCall(block.toString());
                sizeBinds(statement, sql, List.of(binds));
                bindRow(statement, sql, binds);
                statement.registerOutParameter(places + 1, Types.REF_CURSOR);
                statement.execute();
                ResultSet rows = statement.getObject(places + 1, ResultSet.class);
                oneByOne(rows);
                Open was = cursors.put(cursor, new Open(current, statement, rows, List.copyOf(nationals), List.copyOf(raws), raw, true, null));
                statement = null;
                if (was != null) {
                    forget(was);
                }
            } catch (SQLException e) {
                throw failed(withoutBlockLines(e)).rewritten("a query FOR UPDATE opens as a REF CURSOR in a block (openedForUpdate)");
            } finally {
                if (statement != null) {
                    try {
                        statement.close();
                    } catch (SQLException e) {
                        // Nothing is left of it.
                    }
                }
            }
        }

        /**
         * Opens the query `sent` with a LONG column (`withLong`) as a cursor of DBMS_SQL (`Dbms`): a block opens it as a REF CURSOR,
         * with the bind variables of the query, which PL/SQL binds as those of the block, and makes it a cursor of DBMS_SQL
         * (`dbmsConverted`). Where that block makes it a REF CURSOR again, its rows come as those of a cursor variable.
         */
        private void openedByDbms(Connection c, String cursor, Sent sent, List<Bind> binds, List<Boolean> nationals, List<Boolean> raws) throws Failed {
            // The semicolon on a line of its own, after a comment with -- at the end of the query.
            String block = "DECLARE COBALTITE_Q SYS_REFCURSOR; BEGIN OPEN COBALTITE_Q FOR " + sent.text.stripTrailing() + "\n; " + dbmsConverted("COBALTITE_Q", "1") + " END;";
            CallableStatement statement = null;
            try {
                statement = c.prepareCall(forDriver(block));
                sizeBinds(statement, sent, List.of(binds));
                bindRow(statement, sent, binds);
                int at = sent.place(binds.size());
                statement.registerOutParameter(at, Types.NUMERIC);
                statement.registerOutParameter(at + 1, Types.VARCHAR);
                statement.registerOutParameter(at + 2, Types.REF_CURSOR);
                statement.execute();
                BigDecimal number = statement.getBigDecimal(at);
                Open made;
                if (number != null) {
                    long n = number.longValueExact();
                    int[] types;
                    try {
                        types = dbmsTypes(statement.getString(at + 1));
                    } catch (SQLException | RuntimeException e) {
                        // Not left open in the session where it is not kept.
                        dbmsClosed(new Dbms(c, n, new int[0]));
                        throw e;
                    }
                    made = new Open(current, null, null, List.copyOf(nationals), List.copyOf(raws), null, false, new Dbms(c, n, types));
                } else {
                    ResultSet rows = statement.getObject(at + 2, ResultSet.class);
                    oneByOne(rows);
                    made = new Open(current, statement, rows, List.copyOf(nationals), List.copyOf(raws), null, true, null);
                    statement = null;
                }
                Open was = cursors.put(cursor, made);
                if (was != null) {
                    forget(was);
                }
            } catch (SQLException e) {
                // The block is the runtime's own: its lines (ORA-06512) are not in the message of OCI, which runs the query.
                throw failed(withoutBlockLines(e)).rewritten("a query with a LONG column opens as a cursor of DBMS_SQL in a block (openedByDbms)");
            } finally {
                if (statement != null) {
                    try {
                        statement.close();
                    } catch (SQLException e) {
                        // Nothing is left of it.
                    }
                }
            }
        }

        @Override
        public void nationals(String cursor, List<Boolean> nationals, List<Boolean> raws) throws Failed {
            Open open = cursors.get(cursor);
            if (open == null) {
                return;
            }
            // A cursor which OPEN defined: the RAW columns which it defined as texts and which a FETCH into a descriptor now puts into
            // items of a RAW type come as their bytes again (`row`), as `oracle::nationals` (Table 4-9 on 4-31, note 3). A cursor of
            // DBMS_SQL (`dbms`) has no RAW column, as `withLong` takes only `DBMS_TYPES`, so `dbmsRow` needs no `hexed` (T0525).
            if (!open.variable()) {
                if (!nationals.equals(open.nationals())) {
                    throw new IllegalStateException("internal error: the columns into PIC N of a cursor which OPEN defined changed (CobolDatabase.nationals)");
                }
                List<Boolean> hexed = new ArrayList<>();
                for (int k = 0; k < raws.size(); k++) {
                    hexed.add(Boolean.TRUE.equals(raws.get(k)) && !(k < open.raws().size() && Boolean.TRUE.equals(open.raws().get(k))));
                }
                cursors.put(cursor, new Open(open.connection(), open.statement(), open.rows(), open.nationals(), open.raws(), open.raw(), false, open.dbms(), List.copyOf(hexed)));
                return;
            }
            // oracle.rs defines the columns here (`column_define`); the JDBC driver does not define those of a cursor variable again
            // (ORA-17028), so `convertedCell` converts what the definition would.
            cursors.put(cursor, new Open(open.connection(), open.statement(), open.rows(), List.copyOf(nationals), List.copyOf(raws), open.raw(), open.variable(), open.dbms()));
        }

        /**
         * JDBC has no parse alone, as OCI_PARSE_ONLY of `oracle::parse`: DBMS_SQL.PARSE does the same (PL/SQL Packages and Types Reference 19,
         * DBMS_SQL). The text goes as it is, so its offset is that of the database.
         */
        @Override
        public void parse(String text) throws Failed {
            Connection c = connection();
            String block = "DECLARE COBALTITE_C INTEGER; BEGIN COBALTITE_C := DBMS_SQL.OPEN_CURSOR; BEGIN DBMS_SQL.PARSE(COBALTITE_C, ?, DBMS_SQL.NATIVE);"
                    + " EXCEPTION WHEN OTHERS THEN ? := SQLCODE; ? := DBMS_SQL.LAST_ERROR_POSITION; ? := DBMS_UTILITY.FORMAT_ERROR_STACK; END;"
                    + " DBMS_SQL.CLOSE_CURSOR(COBALTITE_C); END;";
            java.sql.Clob clob = null;
            try (CallableStatement statement = c.prepareCall(block)) {
                // PL/SQL takes a text of up to 32767 bytes as VARCHAR2.
                if (text.getBytes(StandardCharsets.UTF_8).length <= 32000) {
                    statement.setString(1, text);
                } else {
                    clob = c.createClob();
                    clob.setString(1, text);
                    statement.setClob(1, clob);
                }
                statement.registerOutParameter(2, Types.NUMERIC);
                statement.registerOutParameter(3, Types.NUMERIC);
                statement.registerOutParameter(4, Types.VARCHAR);
                statement.execute();
                BigDecimal code = statement.getBigDecimal(2);
                if (code != null) {
                    BigDecimal at = statement.getBigDecimal(3);
                    Failed f = failed(withoutBlockLines(new SQLException(statement.getString(4), null, -code.intValue())));
                    if (f.code != null && at != null) {
                        f.offset = at.intValue();
                        f.parsed = text;
                    }
                    throw f;
                }
            } catch (SQLException e) {
                if (e.getErrorCode() == 6550) {
                    throw Failed.refused("PREPARE needs the privilege EXECUTE on DBMS_SQL and DBMS_UTILITY in Java, which the user of the connection does not have: "
                            + failed(e).getMessage());
                }
                throw failed(e);
            } finally {
                if (clob != null) {
                    try {
                        clob.free();
                    } catch (SQLException e) {
                        // Nothing is left of it.
                    }
                }
            }
        }

        @Override
        public void connected() throws Failed {
            connection();
        }

        @Override
        public List<Described> describe(String text) throws Failed {
            Connection c = connection();
            try (PreparedStatement statement = c.prepareStatement(forDriver(text))) {
                ResultSetMetaData m = statement.getMetaData();
                List<Described> out = new ArrayList<>();
                int n = m == null ? 0 : m.getColumnCount();
                for (int i = 1; i <= n; i++) {
                    String type = m.getColumnTypeName(i);
                    long p = m.getPrecision(i);
                    long s = m.getScale(i);
                    int code;
                    long size = 0;
                    Long precision = null;
                    Long scale = null;
                    switch (type) {
                        case "VARCHAR2" -> {
                            code = 1;
                            size = p;
                        }
                        case "NUMBER" -> {
                            // A FLOAT is a NUMBER whose scale is -127 (OCI Developer's Guide 19c, Table 8-13).
                            if (s == -127 && p != 0) {
                                throw Failed.refused("not supported with a database yet: DESCRIBE of the column " + i
                                        + " of the type FLOAT, whose precision SQLPRC and SQLPR2 give differently (Pro*COBOL Programmer's Guide 10.2, 11-14)");
                            }
                            code = 2;
                            size = 22;
                            precision = p;
                            scale = s;
                        }
                        case "LONG" -> code = 8;
                        case "ROWID" -> code = 11;
                        case "DATE" -> code = 12;
                        case "RAW" -> {
                            code = 23;
                            size = p;
                        }
                        case "LONG RAW" -> code = 24;
                        case "CHAR" -> {
                            code = 96;
                            size = p;
                        }
                        case "NCHAR", "NVARCHAR2" -> throw Failed.refused("not supported in Java: DESCRIBE of the column " + i + " of the type " + type
                                + ", whose OCTET_LENGTH in bytes (Pro*COBOL Programmer's Guide 10.2, 10-12, 10-13) the JDBC driver does not give, as OCI does (OCI_ATTR_DATA_SIZE)");
                        default -> throw Failed.refused("not supported: DESCRIBE of the column " + i + " of the type " + type
                                + ", which is not one of the internal datatypes of Table 11-1 (Pro*COBOL Programmer's Guide 10.2, 11-11; the same in the guides of 10.2 to 26)");
                    }
                    boolean nullable = m.isNullable(i) != ResultSetMetaData.columnNoNulls;
                    out.add(new Described(m.getColumnName(i), code, size, precision, scale, nullable));
                }
                return out;
            } catch (SQLException e) {
                throw failed(e).in(text);
            }
        }

        @Override
        public Scrolled scroll(String cursor, Scroll to, List<LocatorSlot> into) throws Failed {
            failsNow(cursor);
            Open open = cursor(cursor);
            if (open.dbms != null) {
                // `open` makes none of a scrollable cursor, and a cursor variable is not scrollable.
                throw new IllegalStateException("internal error: a scrollable cursor of DBMS_SQL (CobolDatabase.scroll)");
            }
            ResultSet rows = open.rows;
            String at = current;
            try {
                boolean on = switch (to.to()) {
                    case "Next" -> rows.next();
                    case "Prior" -> rows.previous();
                    case "First" -> rows.first();
                    case "Last" -> rows.last();
                    case "Current" -> rows.relative(0);
                    // OCI has no row before the first: ABSOLUTE 0 and below are none (OCIStmtFetch2, OCI_FETCH_ABSOLUTE),
                    // where JDBC counts a negative one from the last row (ResultSet.absolute).
                    case "Absolute" -> to.n() >= 1 && rows.absolute(offset(to.n()));
                    default -> rows.relative(offset(to.n()));
                };
                if (!on) {
                    return null;
                }
                List<LobKeep> kept = new ArrayList<>();
                Scrolled got = new Scrolled(row(rows, into, open.nationals, open.raws, open.hexed, open.raw, open.variable, kept, 0), rows.getRow());
                keepLobs(at, kept);
                return got;
            } catch (SQLException e) {
                throw failed(e);
            }
        }

        private static int offset(long n) throws Failed {
            if (n < Integer.MIN_VALUE || n > Integer.MAX_VALUE) {
                throw Failed.refused("not supported: the row " + n + ", beyond those which OCI can number");
            }
            return (int) n;
        }

        @Override
        public List<List<CobolDescription.Cell>> fetch(String cursor, int n, List<LocatorSlot> into) throws Failed {
            failsNow(cursor);
            Open open = cursor(cursor);
            if (open.dbms != null) {
                List<List<CobolDescription.Cell>> out = new ArrayList<>();
                try {
                    while (out.size() < n) {
                        List<CobolDescription.Cell> row = dbmsRow(open.dbms, open.nationals);
                        if (row == null) {
                            break;
                        }
                        out.add(row);
                    }
                } catch (SQLException e) {
                    Failed f = failed(withoutBlockLines(e));
                    f.rowsBefore = out;
                    throw f;
                }
                warnings.add(NOT_TOLD);
                return out;
            }
            ResultSet rows = open.rows;
            String at = current;
            List<List<CobolDescription.Cell>> out = new ArrayList<>();
            List<LobKeep> kept = new ArrayList<>();
            Ahead ahead = aheads.get(cursor);
            if (ahead != null) {
                try {
                    while (out.size() < n) {
                        List<CobolDescription.Cell> row = ahead.next(open, warnings);
                        if (row == null) {
                            break;
                        }
                        out.add(row);
                    }
                    return out;
                } catch (SQLException e) {
                    Failed f = failed(e);
                    f.rowsBefore = out;
                    atFetch.put(cursor, new AtFetch(current, Failed.database(1002, "ORA-01002: fetch out of sequence")));
                    throw f;
                }
            }
            try {
                while (out.size() < n && rows.next()) {
                    keepWarning(rows.getStatement(), 24347);
                    out.add(row(rows, into, open.nationals, open.raws, open.hexed, open.raw, open.variable, kept, out.size()));
                }
            } catch (SQLException e) {
                Failed f = failed(e);
                f.rowsBefore = out;
                keepLobs(at, kept);
                throw f;
            } catch (Failed f) {
                f.rowsBefore = out;
                keepLobs(at, kept);
                throw f;
            }
            keepLobs(at, kept);
            return out;
        }

        /** Keeps the LOB, or its absence, for each handle of a row which the database gave on the connection `at`. */
        private void keepLobs(String at, List<LobKeep> kept) {
            for (LobKeep k : kept) {
                pendingLobs.removeIf(p -> p.handle == k.handle);
                if (k.lob == null) {
                    heldLobs.remove(k.handle);
                } else {
                    heldLobs.put(k.handle, new LobRef(at, k.lob, k.kind));
                }
            }
        }


        @Override
        public void close(String cursor) {
            atFetch.remove(cursor);
            aheads.remove(cursor);
            Open o = cursors.remove(cursor);
            if (o != null && o.dbms != null) {
                dbmsClosed(o.dbms);
            } else if (o != null) {
                try {
                    o.rows.close();
                } catch (SQLException e) {
                    // Closed already.
                }
                if (cursors.values().stream().noneMatch(x -> x.statement == o.statement)) {
                    quietly(o);
                }
            }
        }

        @Override
        public void commit() throws Failed {
            try {
                connection().commit();
            } catch (SQLException e) {
                throw failed(e);
            }
        }

        @Override
        public void rollback() throws Failed {
            try {
                connection().rollback();
            } catch (SQLException e) {
                throw failed(e);
            }
        }

        @Override
        public void disconnect() throws Failed {
            forgetCursors();
            Connection c = connections.remove(current);
            if (c != null) {
                try {
                    c.close();
                } catch (SQLException e) {
                    throw failed(e);
                }
            }
        }

        // -- the statements of LOBs: `Oracle::lob` of oracle.rs -----------------------------------------------------------

        /** The connection where the LOB of the first locator of `lobs` which has one was got, or the current one. */
        private String lobAt(List<LobArg> lobs) {
            for (LobArg a : lobs) {
                LobRef r = heldLobs.get(a.handle);
                if (r != null) {
                    return r.connection;
                }
            }
            return current;
        }

        /** `Oracle::held`: the LOB of a locator, which must have one. */
        private LobRef heldRef(long handle) throws Failed {
            LobRef r = heldLobs.get(handle);
            if (r == null) {
                throw Failed.refused("a locator of a LOB which has none of the database");
            }
            return r;
        }

        private String kindOf(long handle) throws Failed {
            return heldRef(handle).kind;
        }

        /**
         * A block of PL/SQL with LOB bind variables as its first bind variables, on the connection where their LOBs are or the
         * current one. Each which is `out` is registered as OUT and bound IN OUT, and after the block its locator gets the LOB
         * which the bind variable has then (or loses it); one which is not stays as it was. Measured with ojdbc11
         * 23.26.4.0.0: a temporary LOB bound IN only to DBMS_LOB.WRITE fails with ORA-22922, and one bound IN OUT works.
         */
        private final class LobCall implements AutoCloseable {
            final CallableStatement cs;
            private final List<LobArg> args;
            private final boolean[] out;
            private final String at;

            LobCall(String text, List<LobArg> lobs, boolean[] outs) throws SQLException, Failed {
                this.at = lobAt(lobs);
                Connection c = connections.get(at);
                if (c == null) {
                    throw Failed.database(1012, "ORA-01012: not logged on");
                }
                this.args = lobs;
                this.out = outs;
                this.cs = c.prepareCall(text);
                for (int i = 0; i < lobs.size(); i++) {
                    LobArg a = lobs.get(i);
                    if (outs[i]) {
                        cs.registerOutParameter(i + 1, lobType(a.kind));
                    }
                    LobRef r = heldLobs.get(a.handle);
                    if (r == null) {
                        cs.setNull(i + 1, lobType(a.kind));
                    } else {
                        setLob(cs, i + 1, r.lob, r.kind);
                    }
                }
            }

            /** Executes it, and keeps each LOB which it gives back for its locator, or its absence. */
            void run() throws SQLException, Failed {
                cs.execute();
                for (int i = 0; i < args.size(); i++) {
                    if (!out[i]) {
                        continue;
                    }
                    LobArg a = args.get(i);
                    Object lob = typedLob(cs.getObject(i + 1), a.kind);
                    if (lob == null) {
                        heldLobs.remove(a.handle);
                    } else {
                        heldLobs.put(a.handle, new LobRef(at, lob, a.kind));
                    }
                }
            }

            @Override
            public void close() {
                try {
                    cs.close();
                } catch (SQLException e) {
                    // Nothing is left of it.
                }
            }
        }

        private LobCall lobCall(String text, List<LobArg> lobs) throws SQLException, Failed {
            boolean[] out = new boolean[lobs.size()];
            java.util.Arrays.fill(out, true);
            return new LobCall(text, lobs, out);
        }

        /** A block whose LOB bind variables are IN only, which does not change them. */
        private LobCall lobIn(String text, List<LobArg> lobs) throws SQLException, Failed {
            return new LobCall(text, lobs, new boolean[lobs.size()]);
        }

        /** The empty LOB which ALLOCATE gives (Pro*COBOL Programmer's Guide 10.2, 13-5), which is of no table. */
        private void createEmpty(long handle, String kind) throws Failed {
            String text = switch (kind) {
                case "Blob" -> "BEGIN :1 := EMPTY_BLOB(); END;";
                case "Clob" -> "BEGIN :1 := EMPTY_CLOB(); END;";
                case "Nclob" -> "BEGIN :1 := CAST(EMPTY_CLOB() AS NCLOB); END;";
                default -> throw Failed.refused("a BFILE has no empty LOB: ALLOCATE gives it none, as the LOB FILE SET does");
            };
            try (LobCall call = lobCall(text, List.of(new LobArg(handle, kind)))) {
                call.run();
            } catch (SQLException e) {
                throw failed(e);
            }
        }

        /** `Oracle::lob`: a statement of LOBs, by DBMS_LOB and the LOB locators of the JDBC driver. */
        @Override
        public LobDone lob(LobOp op) throws Failed {
            try {
                switch (op.op) {
                    case "Forget" -> {
                        heldLobs.remove(op.handle);
                        pendingLobs.removeIf(p -> p.handle == op.handle);
                        return LobDone.nothing();
                    }
                    case "Initialize" -> {
                        heldLobs.remove(op.handle);
                        if (connections.containsKey(current)) {
                            createEmpty(op.handle, op.lobKind);
                        } else {
                            // Before the connection: the empty LOB is made when it is there.
                            pendingLobs.add(new LobPending(op.handle, op.lobKind));
                        }
                        return LobDone.nothing();
                    }
                    case "Assign" -> {
                        // As PL/SQL assigns a locator: a temporary LOB is copied (13-9). The source is IN, which is not
                        // given back: measured with ojdbc11 23.26.4.0.0, getObject of an IN LOB parameter which is temporary
                        // fails in the driver (ArrayIndexOutOfBoundsException).
                        List<LobArg> lobs = List.of(new LobArg(op.to, op.lobKind), new LobArg(op.from, op.lobKind));
                        try (LobCall call = new LobCall("BEGIN :1 := :2; END;", lobs, new boolean[] {true, false})) {
                            call.run();
                        }
                        return LobDone.nothing();
                    }
                    case "CreateTemporary" -> {
                        heldLobs.remove(op.handle);
                        try (LobCall call = lobCall("BEGIN DBMS_LOB.CREATETEMPORARY(:1, TRUE); END;", List.of(new LobArg(op.handle, op.lobKind)))) {
                            call.run();
                        }
                        return LobDone.nothing();
                    }
                    case "FreeTemporary" -> {
                        String kind = kindOf(op.handle);
                        try (LobCall call = lobCall("BEGIN DBMS_LOB.FREETEMPORARY(:1); END;", List.of(new LobArg(op.handle, kind)))) {
                            call.run();
                        }
                        // The locator is not initialized then (13-13).
                        heldLobs.remove(op.handle);
                        return LobDone.nothing();
                    }
                    case "Length", "ChunkSize" -> {
                        String kind = kindOf(op.handle);
                        if (op.op.equals("ChunkSize") && kind.equals("Bfile")) {
                            // OCI and DBMS_LOB.GETCHUNKSIZE have no chunk size of a BFILE (PLS-00306), and the JDBC driver has
                            // no method for it.
                            throw Failed.refused("CHUNKSIZE of a BFILE");
                        }
                        String function = op.op.equals("Length") ? "GETLENGTH" : "GETCHUNKSIZE";
                        try (LobCall call = lobIn("DECLARE v NUMBER; BEGIN v := DBMS_LOB." + function + "(:1); :2 := v; END;", List.of(new LobArg(op.handle, kind)))) {
                            call.cs.registerOutParameter(2, Types.NUMERIC);
                            call.cs.execute();
                            return LobDone.count(call.cs.getBigDecimal(2).longValue());
                        }
                    }
                    case "IsOpen", "IsTemporary", "FileExists" -> {
                        String kind = kindOf(op.handle);
                        String function = switch (op.op) {
                            case "IsOpen" -> "DBMS_LOB.ISOPEN";
                            case "IsTemporary" -> "DBMS_LOB.ISTEMPORARY";
                            default -> "DBMS_LOB.FILEEXISTS";
                        };
                        try (LobCall call = lobIn("DECLARE v NUMBER; BEGIN IF " + function + "(:1) = 1 THEN v := 1; ELSE v := 0; END IF; :2 := v; END;", List.of(new LobArg(op.handle, kind)))) {
                            call.cs.registerOutParameter(2, Types.NUMERIC);
                            call.cs.execute();
                            return LobDone.flag(call.cs.getBigDecimal(2).longValue() == 1);
                        }
                    }
                    case "FileName" -> {
                        LobRef r = heldRef(op.handle);
                        if (!r.kind.equals("Bfile")) {
                            throw Failed.refused("DIRECTORY and FILENAME of a LOB which is not a BFILE");
                        }
                        return LobDone.names((String) invoke(r.lob, "getDirAlias"), (String) invoke(r.lob, "getName"));
                    }
                    case "Read" -> {
                        return readLob(op);
                    }
                    case "Write" -> {
                        return writeLob(op);
                    }
                    case "Trim" -> {
                        String kind = kindOf(op.handle);
                        try (LobCall call = lobCall("BEGIN DBMS_LOB.TRIM(:1, :2); END;", List.of(new LobArg(op.handle, kind)))) {
                            call.cs.setBigDecimal(2, BigDecimal.valueOf(op.length));
                            call.run();
                        }
                        return LobDone.nothing();
                    }
                    case "Open" -> {
                        String kind = kindOf(op.handle);
                        String text = op.flag ? "BEGIN DBMS_LOB.OPEN(:1, DBMS_LOB.LOB_READWRITE); END;" : "BEGIN DBMS_LOB.OPEN(:1, DBMS_LOB.LOB_READONLY); END;";
                        try (LobCall call = lobCall(text, List.of(new LobArg(op.handle, kind)))) {
                            call.run();
                        }
                        return LobDone.nothing();
                    }
                    case "Close" -> {
                        String kind = kindOf(op.handle);
                        try (LobCall call = lobCall("BEGIN DBMS_LOB.CLOSE(:1); END;", List.of(new LobArg(op.handle, kind)))) {
                            call.run();
                        }
                        return LobDone.nothing();
                    }
                    case "Append" -> {
                        List<LobArg> lobs = List.of(new LobArg(op.to, kindOf(op.to)), new LobArg(op.from, kindOf(op.from)));
                        try (LobCall call = new LobCall("BEGIN DBMS_LOB.APPEND(:1, :2); END;", lobs, new boolean[] {true, false})) {
                            call.run();
                        }
                        return LobDone.nothing();
                    }
                    case "Copy", "Load" -> {
                        boolean load = op.op.equals("Load");
                        // An amount of 0 is sent as it is, before the length of the source is asked (of a file which does not exist that
                        // fails): LOADFROMFILE and COPY give ORA-21560 for it, of a BFILE opened or not or of no file, into a row not locked
                        // or a LOB opened READ ONLY (PL/SQL Packages and Types Reference 19, DBMS_LOB, GUID-25F5EE35, GUID-092C14BA;
                        // measured on Oracle Database Free 23.26.4, T0471, T0481), the equivalents (13-4), as oracle.rs does.
                        // COPY goes as it is: DBMS_LOB.COPY stops at the end of the source without an error, gives ORA-22994 from an offset
                        // after it and copies nothing from the offset 1 of an empty source (T0524). LOADFROMFILE gets what is left of the file,
                        // or with nothing left the amount asked, and gives ORA-24823, ORA-22289 or ORA-22994 (T0508, T0524), as oracle.rs does.
                        long amount = op.amount;
                        if (load && amount != 0) {
                            LobOp len = new LobOp("Length");
                            len.handle = op.from;
                            long left = Math.max(lob(len).count - (op.fromAt - 1), 0);
                            if (left > 0) {
                                amount = Math.min(op.amount, left);
                            }
                        }
                        String text = load ? "BEGIN DBMS_LOB.LOADFROMFILE(:1, :2, :3, :4, :5); END;" : "BEGIN DBMS_LOB.COPY(:1, :2, :3, :4, :5); END;";
                        List<LobArg> lobs = List.of(new LobArg(op.to, kindOf(op.to)), new LobArg(op.from, kindOf(op.from)));
                        // The source of both, and the BFILE of LOADFROMFILE, is IN, which is not given back.
                        boolean[] out = new boolean[] {true, false};
                        try (LobCall call = new LobCall(text, lobs, out)) {
                            call.cs.setBigDecimal(3, BigDecimal.valueOf(amount));
                            call.cs.setBigDecimal(4, BigDecimal.valueOf(op.toAt));
                            call.cs.setBigDecimal(5, BigDecimal.valueOf(op.fromAt));
                            call.run();
                        }
                        return LobDone.nothing();
                    }
                    case "Erase" -> {
                        String kind = kindOf(op.handle);
                        try (LobCall call = lobCall("BEGIN DBMS_LOB.ERASE(:1, :2, :3); END;", List.of(new LobArg(op.handle, kind)))) {
                            call.cs.registerOutParameter(2, Types.NUMERIC);
                            call.cs.setBigDecimal(2, BigDecimal.valueOf(op.amount));
                            call.cs.setBigDecimal(3, BigDecimal.valueOf(op.at));
                            call.run();
                            return LobDone.count(call.cs.getBigDecimal(2).longValue());
                        }
                    }
                    case "FileSet" -> {
                        heldLobs.remove(op.handle);
                        try (LobCall call = lobCall("BEGIN :1 := BFILENAME(:2, :3); END;", List.of(new LobArg(op.handle, "Bfile")))) {
                            call.cs.setString(2, op.directory);
                            call.cs.setString(3, op.filename);
                            call.run();
                        }
                        return LobDone.nothing();
                    }
                    case "FileCloseAll" -> {
                        try (CallableStatement cs = connection().prepareCall("BEGIN DBMS_LOB.FILECLOSEALL; END;")) {
                            cs.execute();
                        }
                        return LobDone.nothing();
                    }
                    default -> throw new IllegalStateException(op.op);
                }
            } catch (SQLException e) {
                throw failed(e);
            }
        }

        /** `LobOp::Read`: DBMS_LOB.READ, at most 32767 bytes or 8191 characters at once. */
        private LobDone readLob(LobOp op) throws SQLException, Failed {
            String kind = kindOf(op.handle);
            boolean text = kind.equals("Clob") || kind.equals("Nclob");
            long piece = text ? 8191 : 32767;
            StringBuilder chars = new StringBuilder();
            java.io.ByteArrayOutputStream bytes = new java.io.ByteArrayOutputStream();
            long done = 0;
            while (done < op.amount) {
                long want = Math.min(piece, op.amount - done);
                String buffer = kind.equals("Clob") ? "VARCHAR2(32767)" : kind.equals("Nclob") ? "NVARCHAR2(32767)" : "RAW(32767)";
                int bufferType = kind.equals("Clob") ? Types.VARCHAR : kind.equals("Nclob") ? Types.NVARCHAR : Types.VARBINARY;
                // The JDBC driver binds by the order in which the bind variables first appear in the block: :1 first.
                String lobType = kind.equals("Clob") ? "CLOB" : kind.equals("Nclob") ? "NCLOB" : kind.equals("Blob") ? "BLOB" : "BFILE";
                String block = "DECLARE l " + lobType + " := :1; n NUMBER; o NUMBER; b " + buffer
                        + "; BEGIN n := :2; o := :3; DBMS_LOB.READ(l, n, o, b); :4 := n; :5 := b; END;";
                try (LobCall call = lobIn(block, List.of(new LobArg(op.handle, kind)))) {
                    call.cs.setBigDecimal(2, BigDecimal.valueOf(want));
                    call.cs.setBigDecimal(3, BigDecimal.valueOf(op.at + done));
                    call.cs.registerOutParameter(4, Types.NUMERIC);
                    call.cs.registerOutParameter(5, bufferType);
                    call.cs.execute();
                    long got = call.cs.getBigDecimal(4).longValue();
                    if (kind.equals("Nclob")) {
                        chars.append(call.cs.getNString(5));
                    } else if (text) {
                        chars.append(call.cs.getString(5));
                    } else {
                        byte[] b = call.cs.getBytes(5);
                        if (b != null) {
                            bytes.write(b, 0, b.length);
                        }
                    }
                    done += got;
                    if (got < want) {
                        break;
                    }
                }
            }
            return text ? LobDone.text(chars.toString()) : LobDone.bytes(bytes.toByteArray());
        }

        /** `LobOp::Write`: DBMS_LOB.WRITE at the offset, or WRITEAPPEND, at most 32767 bytes or 8191 characters at once. */
        private LobDone writeLob(LobOp op) throws SQLException, Failed {
            String kind = kindOf(op.handle);
            List<Object[]> pieces = new ArrayList<>();
            if (op.flag) {
                String t = op.text == null ? "" : op.text;
                int[] cps = t.codePoints().toArray();
                for (int at = 0; at < cps.length; at += 8191) {
                    int end = Math.min(at + 8191, cps.length);
                    pieces.add(new Object[] {Long.valueOf(end - at), new String(cps, at, end - at)});
                }
            } else {
                byte[] b = op.bytes == null ? new byte[0] : op.bytes;
                for (int at = 0; at < b.length; at += 32767) {
                    int end = Math.min(at + 32767, b.length);
                    pieces.add(new Object[] {Long.valueOf(end - at), java.util.Arrays.copyOfRange(b, at, end)});
                }
            }
            long written = 0;
            for (Object[] piece : pieces) {
                long n = (Long) piece[0];
                boolean append = op.at == null;
                String block = append ? "BEGIN DBMS_LOB.WRITEAPPEND(:1, :2, :3); END;" : "BEGIN DBMS_LOB.WRITE(:1, :2, :3, :4); END;";
                try (LobCall call = lobCall(block, List.of(new LobArg(op.handle, kind)))) {
                    call.cs.setBigDecimal(2, BigDecimal.valueOf(n));
                    int at = 3;
                    if (!append) {
                        call.cs.setBigDecimal(3, BigDecimal.valueOf(op.at + written));
                        at = 4;
                    }
                    if (piece[1] instanceof byte[] b) {
                        call.cs.setBytes(at, b);
                    } else if (kind.equals("Nclob")) {
                        call.cs.setNString(at, (String) piece[1]);
                    } else {
                        call.cs.setString(at, (String) piece[1]);
                    }
                    call.run();
                }
                written += n;
            }
            return LobDone.count(written);
        }

        /** A method of a LOB object of the driver, such as getDirAlias of oracle.sql.BFILE. */
        private static Object invoke(Object target, String method) throws Failed {
            try {
                return target.getClass().getMethod(method).invoke(target);
            } catch (InvocationTargetException e) {
                if (e.getCause() instanceof SQLException s) {
                    throw failed(s);
                }
                throw Failed.refused("the Oracle JDBC driver failed: " + e.getCause());
            } catch (ReflectiveOperationException e) {
                throw Failed.refused("not supported: this Oracle JDBC driver has no " + method + " (" + e.getMessage() + ")");
            }
        }
    }

    /**
     * A bind variable of a wrapped block, in the order of the text: of the name `k` (from 1), In, Out, Kept, Empty (`widened`) or Direct (`direct`), or of a
     * host table of the kind "TextTable" TableIn and TableOut, and TableInRest and TableOutRest for one of long elements (T0569) and for each
     * of the kinds "RawTable" and "CharTable", with TableInLast and TableOutLast for a byte 32767 (T0656); of the kind "PlainTable" or "CharPlain"
     * PlainIn and PlainOut. One whose elements the block only gives values has none of those which go in, and a plain one which it only
     * reads none which comes back.
     */
    record Slot(int k, String how) {
    }

    /**
     * A block as JDBC gets it: its text, its bind variables in order, the length of the declarations which go before it on its first line,
     * and each place where a mark of a bind variable became a longer text (`widened`): its line and column (from 1) in the text of the
     * block, the length of the mark, that of what is there and of the mark in it, and the text of the block; `called`: whether the block is
     * the body of a local procedure (`returnsItself`, `isParameter`).
     */
    record Wrapped(String text, List<Slot> slots, int prefix, List<int[]> inserted, String block, boolean called) {
        /**
         * The column which run gives for an error in a statement of SQL of the block, that of Oracle for the text which was sent being `column`.
         * PL/SQL has each bind variable of such a statement as `:B1 `, numbered in the statement, and counts the column in that text (measured on
         * Oracle Database Free 23.26.4, `the_column_of_an_error_in_sql_of_a_block_t0626`): those of run are the marks of the block, those
         * of Java the ones which stay marks (`Kept`, `Empty`). An error is at the beginning of a word.
         */
        int sqlColumn(int line, int column) {
            int start = 0;
            for (int l = 1; l < line; l++) {
                start = block.indexOf('\n', start) + 1;
            }
            int end = block.indexOf('\n', start) < 0 ? block.length() : block.indexOf('\n', start);
            boolean sql = false;
            int grown = line == 1 ? prefix : 0;
            int widerSent = 0;
            int widerHere = 0;
            int sentMarks = 0;
            List<String> marks = new ArrayList<>();
            for (Piece p : pieces(block)) {
                if (p.from >= end) {
                    break;
                }
                int at = p.from - start + 1;
                if (at >= 1 && sql && at + grown + widerSent == column) {
                    return at + widerHere;
                }
                if (p.is.equals(";")) {
                    sql = false;
                } else if (!sql && SQL_STARTS.contains(p.is)) {
                    sql = true;
                    widerSent = 0;
                    widerHere = 0;
                    sentMarks = 0;
                    marks.clear();
                } else if (at >= 1 && p.is.length() > 1 && p.is.charAt(0) == ':' && Character.isDigit(p.is.charAt(1))) {
                    int k = Integer.parseInt(p.is.substring(1));
                    int mark = slots.contains(new Slot(k, "Kept")) ? p.is.length() : 0;
                    for (int[] one : inserted) {
                        if (one[0] == line && one[1] == at) {
                            grown += one[3] - one[2];
                            mark = one[4];
                        }
                    }
                    if (sql) {
                        if (mark > 0) {
                            widerSent += (":B" + ++sentMarks + " ").length() - mark;
                        }
                        if (!marks.contains(p.is)) {
                            marks.add(p.is);
                        }
                        widerHere += (":B" + (marks.indexOf(p.is) + 1) + " ").length() - p.is.length();
                    }
                }
            }
            return column(line, column);
        }

        /** The column (from 1) in the text of the block of the column `column` of the line `line` of the text which was sent. */
        int column(int line, int column) {
            int at = line == 1 ? Math.max(column - prefix, 1) : column;
            int more = 0;
            for (int[] one : inserted) {
                if (one[0] != line || at < one[1] + more) {
                    continue;
                }
                if (at < one[1] + more + one[3]) {
                    return one[1];
                }
                more += one[3] - one[2];
            }
            return at - more;
        }
    }

    /** A word (in upper case), a bind variable `:n`, `||`, `:=` or another sign of a text of `bound`, and where it is. */
    record Piece(String is, int from, int to) {
    }

    /** The pieces of a text of `bound`, without its comments and what is in quotes, which is one piece. */
    static List<Piece> pieces(String text) {
        List<Piece> out = new ArrayList<>();
        // The characters which `quoteEnd` looks at are ASCII, so that chars do as code points.
        int[] chars = text.chars().toArray();
        int i = 0;
        while (i < text.length()) {
            char c = text.charAt(i);
            int j = i + 1;
            if (Character.isWhitespace(c)) {
                i = j;
                continue;
            }
            if (text.startsWith("--", i)) {
                int end = text.indexOf('\n', i);
                i = end < 0 ? text.length() : end;
                continue;
            }
            if (text.startsWith("/*", i)) {
                int end = text.indexOf("*/", i + 2);
                i = end < 0 ? text.length() : end + 2;
                continue;
            }
            if (c == '\'' || c == '"') {
                j = quoteEnd(chars, i);
                out.add(new Piece("" + c, i, j));
            } else if (text.startsWith("||", i) || text.startsWith(":=", i)) {
                j = i + 2;
                out.add(new Piece(text.substring(i, j), i, j));
            } else if (c == ':' && j < text.length() && text.charAt(j) >= '0' && text.charAt(j) <= '9') {
                while (j < text.length() && text.charAt(j) >= '0' && text.charAt(j) <= '9') {
                    j++;
                }
                out.add(new Piece(text.substring(i, j), i, j));
            } else if (Character.isLetterOrDigit(c) || c == '_') {
                while (j < text.length() && (Character.isLetterOrDigit(text.charAt(j)) || "_$#".indexOf(text.charAt(j)) >= 0)) {
                    j++;
                }
                out.add(new Piece(text.substring(i, j).toUpperCase(java.util.Locale.ROOT), i, j));
            } else {
                out.add(new Piece("" + c, i, j));
            }
            i = j;
        }
        return out;
    }

    /**
     * The elements with which a block has a host table (`named`): the largest subscript, the most of an int where one is not known; and those
     * which are surely an argument of a call when the block ends well.
     */
    record Named(int last, java.util.BitSet sure) {
    }

    /** What may keep a statement of a loop, or one after it, from running although the block ends well. */
    private static final java.util.Set<String> LEAVING = java.util.Set.of("EXIT", "CONTINUE", "GOTO", "RETURN", "EXCEPTION");

    /**
     * The elements of the host table of the bind variable `k` (from 1) which the block `text` names, by a number, `:k(2)`, or by the index of a
     * loop, `FOR J IN 1 .. 3 LOOP P(:k(J)); END LOOP`, whose bounds are numbers or a bind variable which the block only reads, whose value
     * before the block `valueOf` gives (T0686). Such a loop counts only where it surely runs over all of them: it is a statement right in
     * the block or an inner one without handlers, the call one right in the loop, and nothing (`LEAVING`) can leave them. Any other subscript,
     * and the table as a whole, is not known.
     */
    static Named named(String text, int k, java.util.function.IntFunction<String> valueOf) {
        List<Piece> pieces = pieces(text);
        // For each piece the BEGIN, IF, CASE or LOOP which it is right in, by its piece, or -1.
        int[] in = new int[pieces.size()];
        // The BEGINs of blocks which have a handler, and of subprograms, which run only when they are called.
        java.util.BitSet handled = new java.util.BitSet();
        java.util.BitSet bodies = new java.util.BitSet();
        // Subprograms whose BEGIN is still to come, by how many constructs are open around them.
        java.util.Map<Integer, Integer> coming = new java.util.HashMap<>();
        boolean header = false;
        boolean leaves = false;
        java.util.ArrayDeque<Integer> open = new java.util.ArrayDeque<>();
        for (int p = 0; p < in.length; p++) {
            in[p] = open.isEmpty() ? -1 : open.peek();
            switch (pieces.get(p).is) {
                case "PROCEDURE", "FUNCTION" -> header = true;
                case ";" -> header = false;
                case "IS", "AS" -> {
                    if (header) {
                        coming.merge(open.size(), 1, Integer::sum);
                    }
                    header = false;
                }
                case "BEGIN" -> {
                    if (coming.getOrDefault(open.size(), 0) > 0) {
                        coming.merge(open.size(), -1, Integer::sum);
                        bodies.set(p);
                    }
                    open.push(p);
                }
                case "IF", "CASE", "LOOP" -> open.push(p);
                case "EXCEPTION" -> {
                    if (in[p] >= 0) {
                        handled.set(in[p]);
                    }
                }
                case "GOTO" -> leaves = true;
                case "RETURN" -> leaves |= p + 1 < in.length && pieces.get(p + 1).is.equals(";");
                case "END" -> {
                    Integer closed = open.poll();
                    // END IF, END CASE and END LOOP begin nothing. A LOOP after the END of a CASE expression does, WHILE X = CASE ... END LOOP.
                    if (closed != null && p + 1 < in.length && !pieces.get(closed).is.equals("BEGIN") && pieces.get(closed).is.equals(pieces.get(p + 1).is)) {
                        p += 1;
                        in[p] = open.isEmpty() ? -1 : open.peek();
                    }
                }
                default -> {
                }
            }
        }
        // The BEGINs of the block and of inner blocks whose statements surely all run when the block ends well.
        java.util.BitSet straight = new java.util.BitSet();
        for (int p = 0; p < in.length && !leaves; p++) {
            if (pieces.get(p).is.equals("BEGIN") && !handled.get(p) && !bodies.get(p) && (in[p] < 0 || straight.get(in[p]))) {
                straight.set(p);
            }
        }
        int last = 0;
        java.util.BitSet sure = new java.util.BitSet();
        for (int p = 0; p < in.length; p++) {
            if (!pieces.get(p).is.equals(":" + k)) {
                continue;
            }
            if (p + 3 >= in.length || !pieces.get(p + 1).is.equals("(") || !pieces.get(p + 3).is.equals(")")) {
                return new Named(Integer.MAX_VALUE, sure);
            }
            String subscript = pieces.get(p + 2).is;
            boolean call = in[p] >= 0 && callArgument(pieces, p);
            if (subscript.matches("[0-9]{1,9}")) {
                int n = Integer.parseInt(subscript);
                last = Math.max(last, n);
                if (call && straight.get(in[p])) {
                    sure.set(n);
                }
                continue;
            }
            int[] range = call && pieces.get(in[p]).is.equals("LOOP") && in[in[p]] >= 0 && straight.get(in[in[p]]) ? range(pieces, in[p], subscript, valueOf) : null;
            for (int q = range == null ? in.length : in[p] + 1; q < in.length && !(pieces.get(q).is.equals("END") && in[q] == in[p]); q++) {
                if (LEAVING.contains(pieces.get(q).is)) {
                    range = null;
                    break;
                }
            }
            if (range == null) {
                return new Named(Integer.MAX_VALUE, sure);
            }
            last = Math.max(last, range[1]);
            sure.set(range[0], range[1] + 1);
        }
        return new Named(last, sure);
    }

    /** The bounds of the loop `FOR index IN a .. b LOOP` whose LOOP is the piece `loop`, null for another loop, one which does not run, or bounds which are not known. */
    private static int[] range(List<Piece> pieces, int loop, String index, java.util.function.IntFunction<String> valueOf) {
        if (loop < 7 || !pieces.get(loop - 7).is.equals("FOR") || !pieces.get(loop - 6).is.equals(index) || !pieces.get(loop - 5).is.equals("IN")
                || !pieces.get(loop - 3).is.equals(".") || !pieces.get(loop - 2).is.equals(".")) {
            return null;
        }
        int[] range = new int[2];
        for (int i = 0; i < 2; i++) {
            String is = pieces.get(loop - (i == 0 ? 4 : 1)).is;
            if (is.matches(":[0-9]{1,9}")) {
                is = valueOf.apply(Integer.parseInt(is.substring(1)));
            }
            if (is == null || !is.matches("[0-9]{1,5}")) {
                return null;
            }
            range[i] = Integer.parseInt(is);
        }
        return range[0] <= range[1] ? range : null;
    }

    /** Whether the piece `p` is an argument of its own of a statement which is a call, `P(1, :k(J));`. */
    private static boolean callArgument(List<Piece> pieces, int p) {
        String before = p == 0 ? "" : pieces.get(p - 1).is;
        if (!before.equals("(") && !before.equals(",")) {
            return false;
        }
        int depth = 0;
        int q = p - 1;
        for (; q >= 0 && !(depth == 0 && pieces.get(q).is.equals("(")); q--) {
            depth += pieces.get(q).is.equals(")") ? 1 : pieces.get(q).is.equals("(") ? -1 : 0;
        }
        // The name before the parenthesis, with those before its dots, and what ends the statement before it.
        String name = q > 0 ? pieces.get(q - 1).is : "";
        for (q -= 2; q >= 1 && (pieces.get(q).is.equals(".") || pieces.get(q).is.equals("@")); q -= 2) {
            name = pieces.get(q - 1).is;
        }
        return q >= 0 && !NO_CALL.contains(name) && java.util.Set.of(";", "BEGIN", "LOOP").contains(pieces.get(q).is);
    }

    /** The functions of SQL whose text can be longer than the one it is made from, so that its limit matters (SQL Language Reference 23, "Character Functions Returning Character Values"; LISTAGG, SYS_CONNECT_BY_PATH). */
    private static final java.util.Set<String> LENGTHENING = java.util.Set.of(
            "ASCIISTR", "CONCAT", "CONVERT", "DECOMPOSE", "LISTAGG", "LPAD", "REGEXP_REPLACE", "REPLACE", "RPAD", "SYS_CONNECT_BY_PATH", "TO_MULTI_BYTE",
            "TO_NCHAR", "TRANSLATE");

    /** Functions of SQL which keep the number of characters, a few of which can have more bytes than before. */
    private static final java.util.Set<String> OF_CASE = java.util.Set.of(
            "COMPOSE", "INITCAP", "LOWER", "NLS_INITCAP", "NLS_LOWER", "NLS_UPPER", "UPPER");

    /**
     * The functions through which a CHARF which run binds as one of more than 4000 bytes may go in a statement which makes a longer text (`inText`):
     * those which give a VARCHAR2 for a CHAR too (SQL Language Reference 23, "Character Functions Returning Character Values", "NVL"), those which
     * keep its type, and those which give no text. Each is in `a_charf_in_a_block_which_makes_a_longer_text_is_compared_blank_padded` of
     * cobaltite-cli, which compares Java with run at a database; add none without a case there. CONCAT is `||`.
     */
    private static final java.util.Set<String> OF_VARCHAR2 = java.util.Set.of(
            "ASCIISTR", "CONVERT", "LPAD", "LTRIM", "NVL", "REGEXP_REPLACE", "REGEXP_SUBSTR", "REPLACE", "RPAD", "RTRIM", "SUBSTR", "SUBSTRB", "TRANSLATE", "TRIM");
    private static final java.util.Set<String> KEEPING = java.util.Set.of("INITCAP", "LOWER", "UPPER");
    private static final java.util.Set<String> OF_NO_TEXT = java.util.Set.of("COUNT", "INSTR", "LENGTH", "LENGTHB");

    /** The words before a parenthesis which only groups, or has a list. */
    private static final java.util.Set<String> GROUPING = java.util.Set.of(
            "AND", "BY", "CASE", "DISTINCT", "ELSE", "HAVING", "NOT", "ON", "OR", "RETURNING", "SELECT", "SET", "THEN", "WHEN", "WHERE");

    /** What compares its operands. */
    private static final java.util.Set<String> COMPARING = java.util.Set.of("=", "<", ">", "!", "^", "LIKE", "IN", "BETWEEN");

    /** What ends an operand of `||` or an expression, beside `COMPARING`, a comma and a semicolon. */
    private static final java.util.Set<String> ENDING = java.util.Set.of(
            ",", ";", "AND", "BY", "CONNECT", "DISTINCT", "EXCEPT", "FROM", "GROUP", "HAVING", "INTERSECT", "INTO", "IS", "MINUS", "NOT", "ON", "OR",
            "ORDER", "RETURNING", "SELECT", "SET", "START", "UNION", "UNIQUE", "USING", "VALUES", "WHEN", "WHERE");

    /** Whether the pieces `from` to `to` have `||` or a function of `LENGTHENING`, or with `ofCase` one of `OF_CASE`. */
    private static boolean lengthening(List<Piece> all, int from, int to, boolean ofCase) {
        for (int i = from; i < to; i++) {
            String is = all.get(i).is;
            if (is.equals("||") || (LENGTHENING.contains(is) || ofCase && OF_CASE.contains(is)) && i + 1 < to && all.get(i + 1).is.equals("(")) {
                return true;
            }
        }
        return false;
    }

    /**
     * T0626: whether the piece `at` is in the delimiter of LISTAGG or the character of SYS_CONNECT_BY_PATH, an argument after a comma (SQL
     * Language Reference 23, "LISTAGG", "SYS_CONNECT_BY_PATH ( column , char )"). The size of a bind there makes no text longer, as LISTAGG
     * has the limit of MAX_STRING_SIZE, and an NVL in its place would no longer be the one bind which run has.
     */
    private static boolean delimiter(List<Piece> all, int at) {
        boolean comma = false;
        int depth = 0;
        for (int i = at - 1; i >= 0 && !all.get(i).is.equals(";"); i--) {
            String is = all.get(i).is;
            if (is.equals(")")) {
                depth++;
            } else if (is.equals("(") && depth > 0) {
                depth--;
            } else if (is.equals("(")) {
                String before = i > 0 ? all.get(i - 1).is : "";
                if (comma && (before.equals("LISTAGG") || before.equals("SYS_CONNECT_BY_PATH"))) {
                    return true;
                }
                comma = false;
            } else if (is.equals(",") && depth == 0) {
                comma = true;
            }
        }
        return false;
    }

    /**
     * How a bind variable is in a statement of SQL which makes a longer text (`inText`): not in such a text, as an operand of it, inside of an
     * operand, or in a form of which it is not known that Java gives what run gives.
     */
    enum Lengthens {
        NOT, OPERAND, WITHIN, OTHER
    }

    /** What `inText` finds, and the name of the form for OTHER. */
    record InText(Lengthens how, String form) {
        static InText other(String form) {
            return new InText(Lengthens.OTHER, form);
        }
    }

    /** Whether the piece `at` compares: one of `COMPARING`, but not the `=` of an assignment in SET, nor `=>` of an argument by its name. */
    private static boolean compares(List<Piece> all, int at) {
        String is = all.get(at).is;
        if (!COMPARING.contains(is) || is.equals(">") && at > 0 && all.get(at - 1).is.equals("=") || is.equals("=") && at + 1 < all.size() && all.get(at + 1).is.equals(">")) {
            return false;
        }
        if (!is.equals("=") || at > 0 && List.of("<", ">", "!", "^").contains(all.get(at - 1).is)) {
            return true;
        }
        int depth = 0;
        for (int i = at - 1; i >= 0; i--) {
            String one = all.get(i).is;
            if (one.equals(")")) {
                depth++;
            } else if (one.equals("(")) {
                if (depth == 0) {
                    return true;
                }
                depth--;
            } else if (depth == 0 && one.equals("SET")) {
                return false;
            } else if (depth == 0 && !one.equals(",") && ENDING.contains(one)) {
                return true;
            }
        }
        return true;
    }

    /** Whether the AND at `at` is that of BETWEEN. */
    private static boolean ofBetween(List<Piece> all, int at) {
        int depth = 0;
        for (int i = at - 1; i >= 0; i--) {
            String is = all.get(i).is;
            if (is.equals(")")) {
                depth++;
            } else if (is.equals("(") && --depth < 0) {
                return false;
            } else if (depth == 0 && is.equals("BETWEEN")) {
                return true;
            } else if (depth == 0 && ENDING.contains(is)) {
                return false;
            }
        }
        return false;
    }

    /** The CASE to which the THEN or ELSE at `at` belongs, and its END; null for a THEN of MERGE. */
    private static int[] caseOf(List<Piece> all, int at) {
        int from = at - 1;
        for (int inner = 0; from >= 0; from--) {
            String is = all.get(from).is;
            if (is.equals("END")) {
                inner++;
            } else if (is.equals("CASE") && inner-- == 0) {
                break;
            }
        }
        int to = at + 1;
        for (int inner = 0; to < all.size(); to++) {
            String is = all.get(to).is;
            if (is.equals("CASE")) {
                inner++;
            } else if (is.equals("END") && inner-- == 0) {
                break;
            }
        }
        return from < 0 || to == all.size() ? null : new int[] {from, to};
    }

    /** What is around an operand in a CASE. */
    private static final java.util.Set<String> OF_CASE_EXPRESSION = java.util.Set.of("CASE", "THEN", "ELSE", "END");

    /** `inText` for the bind variable `:n` of the statement of SQL `text`. */
    static InText inText(String text, int n) {
        List<Piece> all = pieces(text);
        int at = 0;
        while (at < all.size() && !all.get(at).is.equals(":" + n)) {
            at++;
        }
        return at == all.size() ? new InText(Lengthens.NOT, null) : inText(all, at, false);
    }

    /**
     * T0626: whether the value of the bind variable which is the piece `at` of the statement of SQL `all` goes into a text which `||` or a function
     * of `LENGTHENING` makes: OPERAND where it is itself an operand of `||` or an argument of a function of `OF_VARCHAR2` there, so that an NVL
     * can stand in its place; WITHIN where it is in a CASE or a function of `KEEPING` there, with `ofCase` also in such a function alone, whose
     * text can have more bytes; NOT where it goes into none, which is compared, or is a value of the statement, as the CHAR which it is.
     *
     * Only the forms are taken which are listed here and checked at a database (`OF_VARCHAR2`); each other one is OTHER, with its name, not
     * taken for one of these: a longer text which is itself compared, as whether as a CHAR depends on how Oracle types it; a value which goes out of
     * a subquery, wherever that is (FROM, USING of MERGE, LATERAL, APPLY, WITH), as its column may be compared or made longer elsewhere, also by
     * JOIN ... USING and NATURAL JOIN, which have no sign for it; every other function; and COLLATE. A value of a query whose rows are compared, by a set
     * operator, DISTINCT, GROUP BY or ORDER BY, is taken: these do not pad with blanks (measured, the test of `OF_VARCHAR2`).
     */
    static InText inText(List<Piece> all, int at, boolean ofCase) {
        if (!lengthening(all, 0, all.size(), ofCase) || delimiter(all, at)) {
            return new InText(Lengthens.NOT, null);
        }
        boolean operand = at > 0 && all.get(at - 1).is.equals("||") || at + 1 < all.size() && all.get(at + 1).is.equals("||");
        boolean longer = false;
        // Whether the text of `||` is what is there, as itself, in a CASE or in a function of `KEEPING`.
        boolean itself = false;
        // Whether it went through a function of `KEEPING`.
        boolean kept = false;
        InText compared = InText.other("a longer text which is itself compared");
        int from = at;
        int to = at;
        boolean ended = false;
        for (boolean first = true; !ended; first = false) {
            int a = from - 1;
            for (int depth = 0; a >= 0; a--) {
                String is = all.get(a).is;
                if (is.equals(")")) {
                    depth++;
                } else if (is.equals("(")) {
                    if (depth == 0) {
                        break;
                    }
                    depth--;
                } else if (depth == 0 && is.equals("||")) {
                    longer = true;
                    itself = true;
                } else if (depth == 0 && (ENDING.contains(is) || COMPARING.contains(is) || OF_CASE_EXPRESSION.contains(is))) {
                    break;
                }
            }
            int b = to + 1;
            for (int depth = 0; b < all.size(); b++) {
                String is = all.get(b).is;
                if (is.equals("(")) {
                    depth++;
                } else if (is.equals(")")) {
                    if (depth == 0) {
                        break;
                    }
                    depth--;
                } else if (depth == 0 && is.equals("||")) {
                    longer = true;
                    itself = true;
                } else if (depth == 0 && is.equals("COLLATE")) {
                    return InText.other("an expression with COLLATE");
                } else if (depth == 0 && (ENDING.contains(is) || COMPARING.contains(is) || OF_CASE_EXPRESSION.contains(is))) {
                    break;
                }
            }
            String left = a >= 0 ? all.get(a).is : "";
            String right = b < all.size() ? all.get(b).is : "";
            // Also the operands of a simple CASE, `CASE left WHEN right THEN`, and the last one of BETWEEN.
            if (a >= 0 && compares(all, a) || b < all.size() && compares(all, b) || left.equals("CASE") && right.equals("WHEN")
                    || left.equals("WHEN") && right.equals("THEN") || left.equals("AND") && ofBetween(all, a)) {
                if (itself) {
                    return compared;
                }
                // The value goes no further, and what `KEEPING` made of it neither.
                kept = false;
                break;
            }
            if (right.equals("IS")) {
                break;
            }
            int[] whole = left.equals("THEN") || left.equals("ELSE") ? caseOf(all, a) : null;
            if (whole != null) {
                // The CASE has the value.
                from = whole[0];
                to = whole[1];
                continue;
            }
            // The parentheses around it.
            int open = from - 1;
            for (int depth = 0; open >= 0 && !(depth == 0 && all.get(open).is.equals("(")); open--) {
                depth += all.get(open).is.equals(")") ? 1 : all.get(open).is.equals("(") ? -1 : 0;
            }
            if (open < 0) {
                // A value of the statement itself.
                break;
            }
            int close = to + 1;
            for (int depth = 0; close < all.size() && !(depth == 0 && all.get(close).is.equals(")")); close++) {
                depth += all.get(close).is.equals("(") ? 1 : all.get(close).is.equals(")") ? -1 : 0;
            }
            String before = open > 0 ? all.get(open - 1).is : "";
            operand |= first && (OF_VARCHAR2.contains(before) || before.equals("CONCAT"));
            if (all.get(open + 1).is.equals("SELECT") || all.get(open + 1).is.equals("WITH")) {
                return InText.other("a subquery which gives it on");
            } else if (open > 0 && compares(all, open - 1)) {
                if (itself) {
                    return compared;
                }
                kept = false;
                ended = true;
            } else if (open > 1 && all.get(open - 2).is.equals(".")) {
                // One of a package or a schema, whatever its name, not that of SQL.
                return InText.other("a function with a dot in its name");
            } else if (OF_NO_TEXT.contains(before)) {
                kept = false;
                ended = true;
            } else if (before.equals("DUMP") && !longer && !kept) {
                ended = true;
            } else if (before.equals("CONCAT")) {
                longer = true;
                itself = true;
            } else if (OF_VARCHAR2.contains(before)) {
                longer |= LENGTHENING.contains(before);
                itself = false;
            } else if (KEEPING.contains(before)) {
                kept = true;
            } else if (before.equals("VALUES")) {
                if (all.subList(0, open).stream().mapToInt(p -> p.is.equals("(") ? 1 : p.is.equals(")") ? -1 : 0).sum() > 0) {
                    return InText.other("VALUES in FROM");
                }
                ended = true;
            } else if (!before.isEmpty() && (Character.isLetter(before.charAt(0)) || before.equals("\"")) && !GROUPING.contains(before)) {
                return InText.other(before.equals("\"") ? "a function with its name in quotes" : before + "( )");
            }
            from = open;
            to = Math.min(close, all.size() - 1);
        }
        return new InText(!longer && !(ofCase && kept) ? Lengthens.NOT : operand ? Lengthens.OPERAND : Lengthens.WITHIN, null);
    }

    private static final java.util.Set<String> SQL_STARTS = java.util.Set.of("DELETE", "INSERT", "MERGE", "SELECT", "UPDATE", "WITH");

    /** What ends the targets of INTO in a statement of SQL. */
    private static final java.util.Set<String> AFTER_TARGETS = java.util.Set.of("FROM", "SELECT", "SET", "USING", "VALUES", "WHERE", "WITH");

    /**
     * T0626: where in the block of PL/SQL `text` a text bind variable `:k` which run binds as one of more than 4000 bytes (`longs`) is a
     * value in a statement of SQL which makes a longer text (`lengthening`). Oracle takes the limit of that text, 32767 or 4000 bytes, from
     * the size of the bind (`Jdbc.sizeBinds`), and PL/SQL binds the local variable of `wrapped` to the statement by its value, not by its
     * declared size (measured on Oracle Database Free 23.26.4, T0623): so `wrapped` puts it in an NVL with an empty text of a bind of the
     * client of more than 4000 bytes there, whose size the statement gets, as it gets that of the bind of run. Not a target of INTO, and
     * nothing outside of a statement of SQL, where PL/SQL has 32767 bytes for each text. Refused: such a bind variable in GROUP BY which
     * is in the statement elsewhere too, as each NVL has a bind of its own and is another expression (ORA-00979), the driver binding none twice.
     *
     * An NVL is a VARCHAR2, so a CHARF (`InBlock.CHAR`, `OWN`) is in one only in a longer text (`inText`), not where the value is itself compared: run
     * binds it as a CHAR, which a CHAR is compared with blank-padded ("Blank-Padded and Nonpadded Comparison Semantics"), and so is the local
     * variable (measured on Oracle Database Free 23.26.4). Refused: every form of the statement which `inText` does not know.
     */
    static java.util.Set<Integer> widened(String text, java.util.function.IntFunction<InBlock> longs) throws Failed {
        java.util.Set<Integer> out = new java.util.HashSet<>();
        List<Piece> all = pieces(text);
        int i = 0;
        while (i < all.size()) {
            if (!SQL_STARTS.contains(all.get(i).is) || i > 0 && all.get(i - 1).is.equals(".")) {
                i++;
                continue;
            }
            // To the semicolon, or the parenthesis around the query of a FOR loop.
            int end = i;
            for (int depth = 0; end < all.size() && !all.get(end).is.equals(";"); end++) {
                if (all.get(end).is.equals("(")) {
                    depth++;
                } else if (all.get(end).is.equals(")") && --depth < 0) {
                    break;
                }
            }
            if (lengthening(all, i, end, true)) {
                List<Piece> statement = all.subList(i, end);
                boolean distinct = false;
                for (Piece one : all.subList(i, end)) {
                    distinct |= one.is.equals("DISTINCT") || one.is.equals("UNIQUE");
                }
                boolean target = false;
                int depth = 0;
                // The depth of the GROUP BY clause now, or of ORDER BY with DISTINCT, or -1.
                int group = -1;
                // The places of each which go in an NVL, and how many it has.
                java.util.Map<Integer, List<Integer>> places = new java.util.TreeMap<>();
                java.util.Map<Integer, Integer> count = new java.util.HashMap<>();
                java.util.Set<Integer> grouped = new java.util.TreeSet<>();
                for (int j = i; j < end; j++) {
                    String is = all.get(j).is;
                    if (is.equals("(")) {
                        depth++;
                    } else if (is.equals(")")) {
                        depth--;
                        group = depth < group ? -1 : group;
                    } else if (is.equals("INTO")) {
                        target = true;
                    } else if (AFTER_TARGETS.contains(is)) {
                        target = false;
                    } else if ((is.equals("GROUP") || distinct && is.equals("ORDER")) && j + 1 < end && all.get(j + 1).is.equals("BY")) {
                        group = depth;
                    } else if (depth == group && (is.equals("HAVING") || is.equals("ORDER") || is.equals("UNION") || is.equals("INTERSECT") || is.equals("MINUS") || is.equals("EXCEPT"))) {
                        group = -1;
                    } else if (is.length() > 1 && is.charAt(0) == ':' && Character.isDigit(is.charAt(1)) && !target) {
                        int k = Integer.parseInt(is.substring(1));
                        InBlock as = longs.apply(k);
                        if (as == InBlock.SHORT || j + 1 < all.size() && all.get(j + 1).is.equals(":=") || delimiter(all, j)) {
                            continue;
                        }
                        List<Integer> there = places.computeIfAbsent(k, x -> new ArrayList<>());
                        count.merge(k, 1, Integer::sum);
                        if (as == InBlock.TEXT || inNvl(statement, j - i, k)) {
                            there.add(all.get(j).from);
                        }
                        if (group >= 0) {
                            grouped.add(k);
                        }
                    }
                }
                for (Map.Entry<Integer, List<Integer>> one : places.entrySet()) {
                    if (!grouped.contains(one.getKey()) || count.get(one.getKey()) == 1 || one.getValue().isEmpty()) {
                        out.addAll(one.getValue());
                    } else if (lengthening(all, i, end, false)) {
                        throw Failed.refused("not supported in Java yet: the bind variable " + one.getKey() + " in GROUP BY, or in ORDER BY with DISTINCT, and"
                                + " elsewhere in a statement of SQL of a block of PL/SQL which makes a longer text (|| or a function such as RPAD): Oracle sizes that text by the bind,"
                                + " and the JDBC driver needs another bind for each place, with which the expressions would not be the same (ORA-00979, T0626)");
                    }
                }
            }
            i = Math.max(end, i + 1);
        }
        return out;
    }

    /**
     * What the size of a bind variable of a block is for a statement of SQL in it: at most 4000 bytes in run, or no text (SHORT); more in run, which
     * the local variable of `wrapped` has to be made (TEXT, and CHAR for a CHARF); or a CHARF whose value has more there too, as it is not NULL and
     * the block gives it none (OWN).
     */
    enum InBlock {
        SHORT, TEXT, CHAR, OWN
    }

    /** Whether the CHARF bind variable `k`, the piece `at` of the statement of SQL `all` in a block, goes in an NVL (`widened`). */
    private static boolean inNvl(List<Piece> all, int at, int k) throws Failed {
        InText in = inText(all, at, true);
        if (in.how == Lengthens.OTHER) {
            throw Failed.refused("not supported in Java yet: the CHARF of the bind variable " + k + ", which run binds as one of more than 4000 bytes, in a statement of SQL"
                    + " of a block of PL/SQL which has || or a function such as RPAD or UPPER, here in " + in.form + ": it is not known that Java, whose block has the value in a"
                    + " variable of its own, gives the same there. If the host variable has more than 4000 bytes, give its value to a variable which the block"
                    + " declares, as long as the host variable, such as V CHAR(5000) := :A for a PIC X(5000), and use that in the statement. Else run the program"
                    + " with `cobaltite run`, or with NLS_LANG in the character set of the database");
        }
        return in.how != Lengthens.NOT;
    }

    /**
     * T0626: where in the block of PL/SQL `text` a text bind variable `:k` which run binds as one of more than 4000 bytes (`longs`) goes into a
     * dynamic statement by USING of EXECUTE IMMEDIATE or OPEN, which may make a longer text with it. The statement gets the size of the bind of
     * run (9000 bytes of RPAD, measured on Oracle Database Free 23.26.4), but that of the value of a local variable (4000), and also of an NVL,
     * an expression of PL/SQL. So `wrapped` has a bind of the client there, with its value and size. Not where the text of the statement is
     * a literal which makes no longer text. Refused: one to which the block may give a value. A CHARF which has more than 4000 bytes in the
     * local variable (`InBlock.OWN`) stays that, a CHAR.
     */
    static java.util.Set<Integer> direct(String text, java.util.function.IntFunction<InBlock> longs) throws Failed {
        java.util.Set<Integer> out = new java.util.HashSet<>();
        java.util.Map<String, List<Use>> uses = new java.util.HashMap<>();
        gives(text, uses);
        List<Piece> all = pieces(text);
        for (int i = 0; i + 2 < all.size(); i++) {
            int query;
            if (all.get(i).is.equals("EXECUTE") && all.get(i + 1).is.equals("IMMEDIATE")) {
                query = i + 2;
            } else if (all.get(i).is.equals("OPEN") && i + 3 < all.size() && all.get(i + 2).is.equals("FOR") && !SQL_STARTS.contains(all.get(i + 3).is) && !all.get(i + 3).is.equals("(")) {
                query = i + 3;
            } else {
                continue;
            }
            int using = query;
            int depth = 0;
            for (; using < all.size() && !all.get(using).is.equals(";") && !(depth == 0 && all.get(using).is.equals("USING")); using++) {
                depth += all.get(using).is.equals("(") ? 1 : all.get(using).is.equals(")") ? -1 : 0;
            }
            if (using == all.size() || all.get(using).is.equals(";")) {
                continue;
            }
            String after = all.get(query + 1).is;
            if (all.get(query).is.equals("'") && (after.equals("INTO") || after.equals("BULK") || after.equals("USING"))) {
                List<Piece> dynamic = pieces(text.substring(all.get(query).from + 1, all.get(query).to - 1).replace("''", "'"));
                if (!dynamic.isEmpty() && SQL_STARTS.contains(dynamic.get(0).is) && !lengthening(dynamic, 0, dynamic.size(), true)) {
                    continue;
                }
            }
            for (int j = using + 1; j < all.size() && !all.get(j - 1).is.equals(";"); j++) {
                String is = all.get(j).is;
                String before = all.get(j - 1).is;
                boolean begins = before.equals("USING") || before.equals(",") || before.equals("IN") && (all.get(j - 2).is.equals("USING") || all.get(j - 2).is.equals(","));
                String next = j + 1 < all.size() ? all.get(j + 1).is : ";";
                boolean ends = next.equals(",") || next.equals(";") || next.equals("RETURNING") || next.equals("RETURN");
                if (!begins || !ends || is.length() < 2 || is.charAt(0) != ':' || !Character.isDigit(is.charAt(1)) || longs.apply(Integer.parseInt(is.substring(1))) == InBlock.SHORT) {
                    continue;
                }
                if (uses.get(is.substring(1)).stream().anyMatch(u -> u.gives != Gives.NOT)) {
                    throw Failed.refused("not supported in Java yet: the bind variable " + is.substring(1) + " in USING of a dynamic statement in a block of PL/SQL which may give it"
                            + " a value, where the statement may make a longer text with it (|| or a function such as RPAD): Oracle sizes that text by the bind, and the block"
                            + " has the value in a variable of its own, whose size does not go to the statement (T0626)");
                }
                if (longs.apply(Integer.parseInt(is.substring(1))) != InBlock.OWN) {
                    out.add(all.get(j).from);
                }
            }
        }
        return out;
    }

    /**
     * A block of PL/SQL as JDBC can bind it, with each host variable one variable of PL/SQL, as ODPI-C binds it by its name.
     * The thin JDBC driver binds by the places of the bind variables, and cannot bind one which is more than once in a block
     * (ORA-17041 by places, ORA-17135 by names with setXXXAtName, ORA-01006 for each place: measured with ojdbc11 23.26.4 and
     * Oracle Free 23.26.4); and it gives NULL back for one which the block does not change, where ODPI-C keeps its value.
     * So each host variable of `kinds` "Number" or "Text" is a local variable of a block around it, of the type which ODPI-C
     * binds it as (a NUMBER, or a VARCHAR2 of TEXT_BIND characters), which gets its value before the block and gives it back
     * after it; one of "Kept" (a host table or a cursor variable) stays a bind variable. The local variable has a name as long
     * as `:k`, of a letter which no name of the block begins with followed by digits, so that the lines of the block keep their
     * columns; and the declarations are on its first line, so that it keeps its line numbers: only the columns of its first
     * line are more by the length of the declarations. When the block ends with an error nothing is given back, as with
     * ODPI-C, which gives the values of the bind variables only after the block ended well. With `raw`, at a connection of
     * `RAW_ROUTE` (JA16SJIS), a text goes back as `UTL_RAW.CAST_TO_RAW(Qk)`, the bytes which PL/SQL has, "not modified in any way"
     * (PL/SQL Packages and Types Reference 19, UTL_RAW, GUID-E837A246), as the driver gives a text only as characters, from which a
     * first byte of JA16SJIS at the end has gone (GUID-B53EF51C, T0353); and a cursor variable of the kind "Cursor" is a local
     * REF CURSOR, which after the block becomes a cursor of DBMS_SQL (`dbmsConverted`, T0357).
     */
    static Wrapped wrapped(String text, List<String> kinds, boolean raw) throws Failed {
        return wrapped(text, kinds, raw, k -> null);
    }

    /**
     * `wrapped`, with the local variable of the text bind variable k of the type `textType(k)`, such as " VARCHAR2(24573 BYTE)", where
     * NLS_LANG is not the database character set or the bind is larger (`Jdbc.textType`); null for a VARCHAR2 of TEXT_BIND characters.
     */
    static Wrapped wrapped(String text, List<String> kinds, boolean raw, java.util.function.IntFunction<String> textType) throws Failed {
        return wrapped(text, kinds, raw, textType, k -> false);
    }

    /** `wrapped`, with the text bind variables of `isLong` as `NVL(Qk, :ej)` where `widened` tells, `:ej` an empty text (the slot Empty). */
    static Wrapped wrapped(String text, List<String> kinds, boolean raw, java.util.function.IntFunction<String> textType,
            java.util.function.IntPredicate isLong) throws Failed {
        return wrapped(text, kinds, raw, textType, isLong, k -> TEXT_TABLE);
    }

    /** `wrapped`, with `tableBytes(k)` bytes for an element of the host table of the bind variable k of the kind "TextTable" (T0569). */
    static Wrapped wrapped(String text, List<String> kinds, boolean raw, java.util.function.IntFunction<String> textType,
            java.util.function.IntPredicate isLong, java.util.function.IntUnaryOperator tableBytes) throws Failed {
        java.util.Map<String, List<Use>> uses = new java.util.HashMap<>();
        gives(text, uses);
        return wrapped(text, kinds, raw, textType, k -> isLong.test(k) ? InBlock.TEXT : InBlock.SHORT, tableBytes, k -> null, k -> false, uses);
    }

    /** `wrapped` with the size of each bind variable for a statement of SQL, `longs`, for a test. */
    static Wrapped wrappedLongs(String text, List<String> kinds, java.util.function.IntFunction<String> textType, java.util.function.IntFunction<InBlock> longs) throws Failed {
        java.util.Map<String, List<Use>> uses = new java.util.HashMap<>();
        gives(text, uses);
        return wrapped(text, kinds, false, textType, longs, k -> TEXT_TABLE, k -> null, k -> false, uses);
    }

    /** `wrapped` with the elements of the local tables of the types `elementType(k)`, such as " CHAR(4 BYTE)", for a test. */
    static Wrapped wrappedTables(String text, List<String> kinds, boolean raw, java.util.function.IntUnaryOperator tableBytes,
            java.util.function.IntFunction<String> elementType) throws Failed {
        java.util.Map<String, List<Use>> uses = new java.util.HashMap<>();
        gives(text, uses);
        return wrapped(text, kinds, raw, k -> null, k -> InBlock.SHORT, tableBytes, elementType, k -> false, uses);
    }

    /** `wrapped` with the text bind variables of `isParameter` as parameters IN CHAR, for a test. */
    static Wrapped wrappedParameters(String text, List<String> kinds, boolean raw, java.util.function.IntFunction<String> textType,
            java.util.function.IntPredicate isParameter) throws Failed {
        java.util.Map<String, List<Use>> uses = new java.util.HashMap<>();
        gives(text, uses);
        return wrapped(text, kinds, raw, textType, k -> InBlock.SHORT, k -> TEXT_TABLE, k -> null, isParameter, uses);
    }

    /**
     * `wrapped`, with host tables which are local tables of elements of the type `elementType(k)`: of the kind "PlainTable" (texts and numbers),
     * whose elements the driver gives and gets as they are, "CharPlain" (CHARF) through a table of VARCHAR2, as the driver binds no table of
     * CHAR, and "CharTable" (CHARF at a connection of `RAW_ROUTE`, of `tableBytes(k)` bytes) as hexadecimal characters. A text bind variable of
     * `isParameter`, which the block only reads, is for the block a parameter IN CHAR of the local procedure which it becomes then: a CHAR which
     * keeps an incomplete character at the end of its value (`endsIncomplete`), as no CHAR variable does. `uses`: the places of the bind
     * variables, with what is known of the parameters of calls (`Jdbc.directions`).
     */
    private static Wrapped wrapped(String text, List<String> kinds, boolean raw, java.util.function.IntFunction<String> textType,
            java.util.function.IntFunction<InBlock> longs, java.util.function.IntUnaryOperator tableBytes, java.util.function.IntFunction<String> elementType,
            java.util.function.IntPredicate isParameter, java.util.Map<String, List<Use>> uses) throws Failed {
        java.util.Set<Integer> wide = widened(text, longs);
        java.util.Set<Integer> direct = direct(text, longs);
        List<int[]> inserted = new ArrayList<>();
        int line = 1;
        int lineStart = 0;
        char letter = 0;
        for (char c : "QZXJKVWYBCDFGHLMNPRST".toCharArray()) {
            java.util.regex.Pattern used = java.util.regex.Pattern.compile("(?<![A-Za-z0-9_$#])[" + c + Character.toLowerCase(c) + "][0-9]+(?![A-Za-z0-9_$#])");
            if (!used.matcher(text).find()) {
                letter = c;
                break;
            }
        }
        if (letter == 0) {
            throw Failed.refused("not supported in Java: a block of PL/SQL which has names of a letter and digits of all letters, as JDBC needs one for its own variables");
        }
        StringBuilder body = new StringBuilder();
        // As in `pieces`.
        int[] units = text.chars().toArray();
        int[] pragma = ownAutonomousPragma(pieces(text));
        List<Slot> kept = new ArrayList<>();
        java.util.Set<Integer> keptNames = new java.util.HashSet<>();
        int i = 0;
        while (i < text.length()) {
            char c = text.charAt(i);
            if (pragma != null && i == pragma[0]) {
                // Blanks, so that the lines and columns behind it stay.
                body.append(text.substring(i, pragma[1]).replaceAll("[^\n]", " "));
                i = pragma[1];
                continue;
            }
            if (c == '\'' || c == '"') {
                int j = quoteEnd(units, i);
                body.append(text, i, j);
                i = j;
            } else if (c == ':' && i + 1 < text.length() && Character.isDigit(text.charAt(i + 1))) {
                int j = i + 1;
                while (j < text.length() && text.charAt(j) >= '0' && text.charAt(j) <= '9') {
                    j += 1;
                }
                int k = Integer.parseInt(text.substring(i + 1, j));
                if (HEX_TABLES.contains(kinds.get(k - 1))) {
                    int next = j;
                    while (next < text.length() && Character.isWhitespace(text.charAt(next))) {
                        next += 1;
                    }
                    boolean whole = next >= text.length() || text.charAt(next) != '(' && text.charAt(next) != '.';
                    if (whole && kinds.get(k - 1).equals("RawTable")) {
                        throw Failed.refused(wholeRawTable(k));
                    }
                    if (whole) {
                        throw Failed.refused("not supported in Java: the host table of the bind variable " + k + " in a block of PL/SQL other than"
                                + " by its elements, :" + k + "(i), or its methods, :" + k + ".COUNT, at a database of the character set of NLS_LANG"
                                + " whose bytes the JDBC driver converts, where the block has it as a local table of its own, so that its texts can"
                                + " go in and out as bytes (T0358), which is not of the type of a parameter of a routine");
                    }
                }
                if (kinds.get(k - 1).equals("Kept")) {
                    if (!keptNames.add(k)) {
                        throw Failed.refused("not supported in Java: a block of PL/SQL with a host table or a cursor variable more than once, which the JDBC driver cannot bind (ORA-17041)");
                    }
                    kept.add(new Slot(k, "Kept"));
                    body.append(text, i, j);
                } else if (wide.contains(i) || direct.contains(i)) {
                    for (int from = text.indexOf('\n', lineStart); from >= 0 && from < i; from = text.indexOf('\n', lineStart)) {
                        line++;
                        lineStart = from + 1;
                    }
                    kept.add(new Slot(k, wide.contains(i) ? "Empty" : "Direct"));
                    String mark = (wide.contains(i) ? ":e" : ":d") + kept.size();
                    String there = wide.contains(i) ? "NVL(" + letter + k + ", " + mark + ")" : mark;
                    inserted.add(new int[] {line, i - lineStart + 1, j - i, there.length(), mark.length()});
                    body.append(there);
                } else {
                    body.append(letter).append(text, i + 1, j);
                }
                i = j;
            } else {
                body.append(c);
                i += 1;
            }
        }
        StringBuilder out = new StringBuilder(pragma != null ? "DECLARE PRAGMA AUTONOMOUS_TRANSACTION; " : "DECLARE ");
        List<Slot> slots = new ArrayList<>();
        StringBuilder back = new StringBuilder();
        // The statements after BEGIN, before the block, and their bind variables (`TableIn`).
        StringBuilder first = new StringBuilder();
        List<Slot> firstSlots = new ArrayList<>();
        if (kinds.contains("TextTable")) {
            // The bytes of TEXT_TABLE, as run binds the elements (`oracle::table_size`): more characters of one byte are taken too.
            out.append("TYPE COBALTITE_TT IS TABLE OF VARCHAR2(").append(TEXT_TABLE).append(" BYTE) INDEX BY BINARY_INTEGER; ");
        }
        if (kinds.contains("RawTable")) {
            // A RAW of the most bytes of PL/SQL, as run binds the elements (T0656).
            out.append("TYPE COBALTITE_RT IS TABLE OF RAW(").append(DPI_MAX_BASIC_BUFFER_SIZE).append(") INDEX BY BINARY_INTEGER; ");
        }
        // A table whose elements the block only gives values is OUT for Oracle (`TableUse`): none go in, and those before the last which it gives
        // one come back NULL, those after it not at all (T0656).
        if (kinds.stream().anyMatch(HEX_TABLES::contains)) {
            // A hexadecimal text of the most bytes of a VARCHAR2 of PL/SQL.
            out.append("TYPE COBALTITE_HT IS TABLE OF VARCHAR2(").append(TABLE_HEX_MOST).append(") INDEX BY BINARY_INTEGER; ");
        }
        // The host tables of more bytes than the driver gives back.
        java.util.Set<Integer> overDriver = new java.util.TreeSet<>();
        for (int k = 1; k <= kinds.size(); k++) {
            if (kinds.get(k - 1).equals("PlainTable") && tableBytes.applyAsInt(k) > DRIVER_ELEMENT && givesOf(uses, k) != Gives.NOT) {
                overDriver.add(k);
            }
        }
        if (!overDriver.isEmpty() || kinds.contains("CharPlain") || kinds.stream().anyMatch(HEX_TABLES::contains)) {
            out.append("COBALTITE_HI PLS_INTEGER; ");
        }
        // Not `E EXCEPTION;`, the declaration of one (PL/SQL Language Reference 19, "Exception Handler", "Exception Declaration").
        List<Piece> words = pieces(text);
        boolean handled = false;
        for (int p = 0; p + 1 < words.size(); p++) {
            handled |= words.get(p).is.equals("EXCEPTION") && !words.get(p + 1).is.equals(";");
        }
        java.util.Map<Integer, Slot> firstOut = new java.util.HashMap<>();
        for (int k = 1; k <= kinds.size(); k++) {
            String kind = kinds.get(k - 1);
            boolean in = tableUse(uses, k) != TableUse.GIVEN;
            if (!in && (HEX_TABLES.contains(kind) || PLAIN_TABLES.contains(kind))) {
                String local = letter + "" + k;
                // A value which is too long for an element leaves a new element NULL, where a handler goes on; an element of NUMBER is not made then.
                boolean doubtful = handled && !" NUMBER".equals(elementType.apply(k));
                if (doubtful) {
                    out.append("COBALTITE_N").append(k).append(" PLS_INTEGER := 0; ");
                    firstOut.put(k, new Slot(k, "NullGiven"));
                }
                back.append(" IF ").append(local).append(".COUNT > 0 THEN FOR COBALTITE_HJ IN 1 .. ").append(local).append(".LAST LOOP IF NOT ").append(local)
                        .append(".EXISTS(COBALTITE_HJ) THEN ").append(local).append("(COBALTITE_HJ) := NULL; ");
                if (doubtful) {
                    back.append("ELSIF ").append(local).append("(COBALTITE_HJ) IS NULL THEN COBALTITE_N").append(k).append(" := COBALTITE_HJ; ");
                }
                back.append("END IF; END LOOP; END IF;");
                if (doubtful) {
                    back.append(" :n").append(k).append(" := COBALTITE_N").append(k).append(';');
                }
            }
            if (kind.equals("RawTable")) {
                // A host table of RAW, which the driver binds no PL/SQL table for: "the values can be only numeric or string" (JDBC Java API
                // Reference 19, OraclePreparedStatement.setPlsqlIndexTable). So a local table of RAW, whose elements go in and come back as those of "TextTable"
                // of more than 16383 bytes do, as an element which the block gives may have 32767, one byte more than two of these tables take (T0656).
                out.append(letter).append(k).append(" COBALTITE_RT; ");
                hexTable(out, first, firstSlots, back, k, letter + "" + k, "", "", "UTL_RAW.LENGTH(", true, in);
                continue;
            }
            if (PLAIN_TABLES.contains(kind) || kind.equals("CharTable")) {
                String local = letter + "" + k;
                String type = elementType.apply(k);
                out.append("TYPE COBALTITE_T").append(k).append(" IS TABLE OF").append(type).append(" INDEX BY BINARY_INTEGER; ")
                        .append(local).append(" COBALTITE_T").append(k).append("; ");
                if (kind.equals("CharTable")) {
                    hexTable(out, first, firstSlots, back, k, local, "UTL_RAW.CAST_TO_VARCHAR2(", "UTL_RAW.CAST_TO_RAW(", "LENGTHB(",
                            tableBytes.applyAsInt(k) > TABLE_HEX_MOST, in);
                    continue;
                }
                // What the driver binds: the table itself, or for CHARF one of VARCHAR2 of the same bytes, copied element by element.
                String bound = local;
                if (kind.equals("CharPlain")) {
                    bound = "COBALTITE_H" + k;
                    out.append("TYPE COBALTITE_V").append(k).append(" IS TABLE OF").append(type.replace(" CHAR(", " VARCHAR2(")).append(" INDEX BY BINARY_INTEGER; ")
                            .append(bound).append(" COBALTITE_V").append(k).append("; ");
                }
                if (in) {
                    first.append(bound).append(" := :h").append(k).append("; ").append(bound.equals(local) ? "" : copied(bound, local));
                    firstSlots.add(new Slot(k, "PlainIn"));
                }
                if (overDriver.contains(k)) {
                    // Run gets this byte too (T0908). An error here takes back what the block did, and becomes the refusal of `givenOverDriver`.
                    back.append(" COBALTITE_HI := ").append(local).append(".FIRST; WHILE COBALTITE_HI IS NOT NULL LOOP IF LENGTHB(").append(local)
                            .append("(COBALTITE_HI)) > ").append(DRIVER_ELEMENT).append(" THEN RAISE_APPLICATION_ERROR(-20999, '").append(OVER_DRIVER).append(k)
                            .append("'); END IF; COBALTITE_HI := ").append(local).append(".NEXT(COBALTITE_HI); END LOOP;");
                }
                if (givesOf(uses, k) != Gives.NOT) {
                    back.append(bound.equals(local) ? "" : " " + bound + ".DELETE; " + copied(local, bound).stripTrailing()).append(" :g").append(k).append(" := ").append(bound).append(';');
                }
                continue;
            }
            if (kind.equals("TextTable")) {
                // A host table of texts at a connection of RAW_ROUTE: a local table, whose elements come from the bytes of a table of their
                // hexadecimal characters, `:h<k>`, and go back into one, `:g<k>`, as each other in the same places; the hexadecimal
                // characters are ASCII, which the driver converts as they are (T0358).
                String local = letter + "" + k;
                String hex = "COBALTITE_H" + k;
                int size = tableBytes.applyAsInt(k);
                if (size > TEXT_TABLE) {
                    // Elements of more than the 16383 bytes whose hexadecimal characters a VARCHAR2 of PL/SQL takes, up to 32767 (T0569): the
                    // bytes after them go in a second table, `:r<k>`, and come back in one, `:s<k>`, in the same places. UTL_RAW.CONCAT
                    // and SUBSTR (PL/SQL Packages and Types Reference 19, GUID-D193E419, GUID-B10F57A2) take RAWs of up to 32767 bytes.
                    out.append("TYPE COBALTITE_T").append(k).append(" IS TABLE OF VARCHAR2(").append(size).append(" BYTE) INDEX BY BINARY_INTEGER; ")
                            .append(local).append(" COBALTITE_T").append(k).append("; ");
                    hexTable(out, first, firstSlots, back, k, local, "UTL_RAW.CAST_TO_VARCHAR2(", "UTL_RAW.CAST_TO_RAW(", "LENGTHB(", size > TABLE_HEX_MOST, in);
                    continue;
                }
                out.append(local).append(" COBALTITE_TT; ").append(hex).append(" COBALTITE_HT; ");
                if (in) {
                    first.append(hex).append(" := :h").append(k).append("; COBALTITE_HI := ").append(hex).append(".FIRST; WHILE COBALTITE_HI IS NOT NULL LOOP ")
                            .append(local).append("(COBALTITE_HI) := UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW(").append(hex).append("(COBALTITE_HI))); COBALTITE_HI := ")
                            .append(hex).append(".NEXT(COBALTITE_HI); END LOOP; ");
                    firstSlots.add(new Slot(k, "TableIn"));
                }
                back.append(' ').append(hex).append(".DELETE; COBALTITE_HI := ").append(local).append(".FIRST; WHILE COBALTITE_HI IS NOT NULL LOOP ")
                        .append(hex).append("(COBALTITE_HI) := RAWTOHEX(UTL_RAW.CAST_TO_RAW(").append(local).append("(COBALTITE_HI))); COBALTITE_HI := ")
                        .append(local).append(".NEXT(COBALTITE_HI); END LOOP; :g").append(k).append(" := ").append(hex).append(';');
                continue;
            }
            if (kind.equals("Cursor")) {
                // A cursor variable at a connection of RAW_ROUTE: a local REF CURSOR, made a cursor of DBMS_SQL after the block (`dbmsConverted`).
                out.append(letter).append(k).append(" SYS_REFCURSOR; ");
                back.append(' ').append(dbmsConverted(letter + "" + k, "" + k));
                continue;
            }
            if (kind.equals("Kept")) {
                continue;
            }
            String type = switch (kind) {
                case "Number" -> " NUMBER";
                case "Date" -> " DATE";
                case "Boolean" -> " BOOLEAN";
                case "National" -> " NVARCHAR2(" + NATIONAL_LOCAL + ")";
                // The most of a RAW of PL/SQL, as run binds it (`Oracle::bind_one`, T0526).
                case "Raw" -> " RAW(" + DPI_MAX_BASIC_BUFFER_SIZE + ")";
                default -> textType.apply(k) != null ? textType.apply(k) : " VARCHAR2(" + TEXT_BIND + " CHAR)";
            };
            // At a connection of RAW_ROUTE the driver would lose an incomplete character of a text, so the parameter gets its bytes.
            boolean bytes = raw && isParameter.test(k);
            out.append(letter).append(k).append(type).append(bytes ? " := UTL_RAW.CAST_TO_VARCHAR2(:i" : " := :i").append(k).append(bytes ? "); " : "; ");
            slots.add(new Slot(k, bytes ? "InBytes" : "In"));
            if (!isLocator(kind)) {
                // A locator of a LOB stays what it was, as `oracle::given_back` has it: no value comes back for it.
                back.append(" :o").append(k).append(" := ").append(raw && isText(kind) ? "UTL_RAW.CAST_TO_RAW(" + letter + k + ")" : letter + "" + k).append(';');
            }
        }
        // "In an anonymous block, the RETURN statement exits its own block and all enclosing blocks" (PL/SQL Language Reference 19, "RETURN
        // Statement in Anonymous Block"), so that nothing would come back after it: a block which has one is the body of a procedure,
        // which it leaves. So is one with a parameter of `isParameter`, which has the name of the local variable whose value it gets and hides it.
        // Not each block, as FORMAT_CALL_STACK tells the call.
        StringBuilder formal = new StringBuilder();
        StringBuilder actual = new StringBuilder();
        for (int k = 1; k <= kinds.size(); k++) {
            if (isParameter.test(k)) {
                formal.append(formal.isEmpty() ? "(" : ", ").append(letter).append(k).append(" IN CHAR");
                actual.append(actual.isEmpty() ? "(" : ", ").append(letter).append(k);
            }
        }
        if (!formal.isEmpty()) {
            formal.append(')');
            actual.append(')');
        }
        boolean called = !formal.isEmpty() || returnsItself(pieces(text));
        out.append(called ? "PROCEDURE COBALTITE_RB" + formal + " IS BEGIN " : "BEGIN ").append(first);
        int prefix = out.length();
        out.append(body);
        slots.addAll(firstSlots);
        slots.addAll(kept);
        for (int k = 1; k <= kinds.size(); k++) {
            String kind = kinds.get(k - 1);
            if (firstOut.containsKey(k)) {
                slots.add(firstOut.get(k));
            }
            if (HEX_TABLES.contains(kind)) {
                slots.add(new Slot(k, "TableOut"));
                if (!kind.equals("TextTable") || tableBytes.applyAsInt(k) > TEXT_TABLE) {
                    slots.add(new Slot(k, "TableOutRest"));
                }
                if (kind.equals("RawTable") || tableBytes.applyAsInt(k) > TABLE_HEX_MOST) {
                    slots.add(new Slot(k, "TableOutLast"));
                }
            } else if (PLAIN_TABLES.contains(kind)) {
                if (givesOf(uses, k) != Gives.NOT) {
                    slots.add(new Slot(k, "PlainOut"));
                }
            } else if (kind.equals("Cursor")) {
                slots.add(new Slot(k, "CursorNumber"));
                slots.add(new Slot(k, "CursorTypes"));
                slots.add(new Slot(k, "CursorRows"));
            } else if (!kind.equals("Kept") && !isLocator(kind)) {
                slots.add(new Slot(k, "Out"));
            }
        }
        out.append(called ? " END; BEGIN COBALTITE_RB" + actual + ";" : "").append(back).append(" END;");
        return new Wrapped(out.toString(), slots, prefix, inserted, text, called);
    }

    /**
     * Where PRAGMA AUTONOMOUS_TRANSACTION with its semicolon is in the declarations of the block of `pieces` itself, not in a subprogram
     * declared there; null without one. Of the blocks only a "schema-level (not nested) anonymous PL/SQL block" may have it (PL/SQL Language
     * Reference 19, "AUTONOMOUS_TRANSACTION Pragma"), so that the block around the program's gets it in its place (`wrapped`).
     */
    static int[] ownAutonomousPragma(List<Piece> pieces) {
        int p = 0;
        while (p < pieces.size() && !pieces.get(p).is.equals("DECLARE") && !pieces.get(p).is.equals("BEGIN")) {
            p += 1;
        }
        while (p + 2 < pieces.size() && !pieces.get(p).is.equals("BEGIN")) {
            if (isSubprogram(pieces, p)) {
                p = afterSubprogram(pieces, p);
            } else if (pieces.get(p).is.equals("PRAGMA") && pieces.get(p + 1).is.equals("AUTONOMOUS_TRANSACTION") && pieces.get(p + 2).is.equals(";")) {
                return new int[] {pieces.get(p).from, pieces.get(p + 2).to};
            } else {
                p += 1;
            }
        }
        return null;
    }

    /** Whether the block of `pieces` has a RETURN statement of its own, not one of a subprogram which it declares. */
    static boolean returnsItself(List<Piece> pieces) {
        for (int p = 0; p + 1 < pieces.size();) {
            if (isSubprogram(pieces, p)) {
                p = afterSubprogram(pieces, p);
            } else if (pieces.get(p).is.equals("RETURN") && pieces.get(p + 1).is.equals(";")) {
                return true;
            } else {
                p += 1;
            }
        }
        return false;
    }

    private static boolean isSubprogram(List<Piece> pieces, int p) {
        return pieces.get(p).is.equals("PROCEDURE") || pieces.get(p).is.equals("FUNCTION");
    }

    /** The piece after the declaration or definition of the subprogram at the piece `p` (PL/SQL Language Reference 19, 14, "Function Declaration and Definition"). */
    private static int afterSubprogram(List<Piece> pieces, int p) {
        int depth = 0;
        for (; p < pieces.size(); p++) {
            String is = pieces.get(p).is;
            if (depth == 0 && (is.equals(";") || is.equals("IS") || is.equals("AS"))) {
                break;
            }
            depth += is.equals("(") ? 1 : is.equals(")") ? -1 : 0;
        }
        if (p >= pieces.size() || pieces.get(p).is.equals(";")) {
            return p + 1;
        }
        p += 1;
        while (p < pieces.size() && !pieces.get(p).is.equals("BEGIN")) {
            p = isSubprogram(pieces, p) ? afterSubprogram(pieces, p) : p + 1;
        }
        // Each END ends a block, an IF, a LOOP or a CASE.
        for (; p < pieces.size(); p++) {
            String is = pieces.get(p).is;
            if (is.equals("END")) {
                depth -= 1;
                if (depth == 0) {
                    break;
                }
            } else if ((is.equals("BEGIN") || is.equals("IF") || is.equals("LOOP") || is.equals("CASE")) && !pieces.get(p - 1).is.equals("END")) {
                depth += 1;
            }
        }
        while (p < pieces.size() && !pieces.get(p).is.equals(";")) {
            p += 1;
        }
        return p + 1;
    }

    /** Whether the block of `pieces` declares a subprogram `name` in its first declarative part, so that all of the block is in its scope. */
    static boolean declaresForAll(String text, List<Piece> pieces, String name) {
        if (pieces.isEmpty() || !pieces.get(0).is.equals("DECLARE")) {
            return false;
        }
        for (int p = 1; p + 1 < pieces.size() && !pieces.get(p).is.equals("BEGIN");) {
            if (!isSubprogram(pieces, p)) {
                p += 1;
            } else if (name.equals(nameOf(text, pieces.get(p + 1)))) {
                return true;
            } else {
                p = afterSubprogram(pieces, p);
            }
        }
        return false;
    }

    /** The kinds of `wrapped` of host tables whose elements go in and come back as hexadecimal characters. */
    private static final java.util.Set<String> HEX_TABLES = java.util.Set.of("TextTable", "CharTable", "RawTable");

    /** Those of host tables which are local tables whose elements go in and come back as the driver binds them. */
    private static final java.util.Set<String> PLAIN_TABLES = java.util.Set.of("PlainTable", "CharPlain");

    /** For `wrapped`: each element of the table `from` into `to`, at the same place. */
    private static String copied(String from, String to) {
        return "COBALTITE_HI := " + from + ".FIRST; WHILE COBALTITE_HI IS NOT NULL LOOP " + to + "(COBALTITE_HI) := " + from + "(COBALTITE_HI); COBALTITE_HI := "
                + from + ".NEXT(COBALTITE_HI); END LOOP; ";
    }

    /**
     * For `wrapped`: the elements of the local table `local` of the host table k from the bytes of two tables of hexadecimal characters,
     * `:h<k>` of the first 16383 bytes (`TABLE_HEX_MOST`) and `:r<k>` of the others (T0569), and back into `:g<k>` and `:s<k>`, in the same
     * places; with `third` the byte 32767 of an element in a third table, `:t<k>` and `:u<k>`. Without `in`
     * nothing goes in (`TableUse`). `toElement` and `toRaw` are functions which make an element of a RAW and a RAW of an element, or empty for a table of
     * RAW (T0656); `lengthOf` gives its bytes, each with its open parenthesis.
     */
    private static void hexTable(StringBuilder out, StringBuilder first, List<Slot> firstSlots, StringBuilder back, int k, String local, String toElement,
            String toRaw, String lengthOf, boolean third, boolean in) {
        String hex = "COBALTITE_H" + k;
        String rest = "COBALTITE_R" + k;
        String last = "COBALTITE_L" + k;
        String half = String.valueOf(TABLE_HEX_MOST / 2);
        out.append(hex).append(" COBALTITE_HT; ").append(rest).append(" COBALTITE_HT; ").append(third ? last + " COBALTITE_HT; " : "");
        if (in) {
            first.append(hex).append(" := :h").append(k).append("; ").append(rest).append(" := :r").append(k).append("; ")
                    .append(third ? last + " := :t" + k + "; " : "").append("COBALTITE_HI := ").append(hex)
                    .append(".FIRST; WHILE COBALTITE_HI IS NOT NULL LOOP ").append(local).append("(COBALTITE_HI) := ").append(toElement).append("UTL_RAW.CONCAT(HEXTORAW(")
                    .append(hex).append("(COBALTITE_HI)), HEXTORAW(").append(rest).append("(COBALTITE_HI))")
                    .append(third ? ", HEXTORAW(" + last + "(COBALTITE_HI))" : "").append(")").append(toElement.isEmpty() ? "" : ")")
                    .append("; COBALTITE_HI := ").append(hex).append(".NEXT(COBALTITE_HI); END LOOP; ");
            firstSlots.add(new Slot(k, "TableIn"));
            firstSlots.add(new Slot(k, "TableInRest"));
            if (third) {
                firstSlots.add(new Slot(k, "TableInLast"));
            }
        }
        String bytes = toRaw + local + "(COBALTITE_HI)" + (toRaw.isEmpty() ? "" : ")");
        String length = lengthOf + local + "(COBALTITE_HI))";
        back.append(' ').append(hex).append(".DELETE; ").append(rest).append(".DELETE; ").append(third ? last + ".DELETE; " : "").append("COBALTITE_HI := ").append(local)
                .append(".FIRST; WHILE COBALTITE_HI IS NOT NULL LOOP ").append(third ? last + "(COBALTITE_HI) := NULL; IF " + length + " > " + TABLE_HEX_MOST + " THEN " + last
                        + "(COBALTITE_HI) := RAWTOHEX(UTL_RAW.SUBSTR(" + bytes + ", " + (TABLE_HEX_MOST + 1) + ")); END IF; " : "")
                .append(rest).append("(COBALTITE_HI) := NULL; IF ").append(length).append(" > ").append(half).append(" THEN ").append(hex).append("(COBALTITE_HI) := RAWTOHEX(UTL_RAW.SUBSTR(").append(bytes)
                .append(", 1, ").append(half).append(")); ").append(rest).append("(COBALTITE_HI) := RAWTOHEX(UTL_RAW.SUBSTR(").append(bytes).append(", ")
                .append(TABLE_HEX_MOST / 2 + 1).append(third ? ", LEAST(" + half + ", " + length + " - " + half + ")" : "").append(")); ELSE ").append(hex).append("(COBALTITE_HI) := RAWTOHEX(").append(bytes)
                .append("); END IF; COBALTITE_HI := ").append(local).append(".NEXT(COBALTITE_HI); END LOOP; :g").append(k).append(" := ").append(hex)
                .append("; :s").append(k).append(" := ").append(rest).append(third ? "; :u" + k + " := " + last : "").append(';');
    }

    /**
     * The refusal of a host table of RAW (T0656) which a block has as a whole, as the argument of a routine; run binds it as a PL/SQL table of
     * RAW. "The database only exports a limited form of this to the client where [...] the values can be only numeric or string" (JDBC Java
     * API Reference 19, OraclePreparedStatement.setPlsqlIndexTable).
     */
    private static String wholeRawTable(int k) {
        return "not supported in Java: the host table of EXEC SQL VAR RAW, VARRAW or LONG VARRAW of the bind variable " + k + " in a block of PL/SQL"
                + " other than by its elements, :" + k + "(i), or its methods, :" + k + ".COUNT, as the values of a PL/SQL table which the JDBC driver binds"
                + " can be only numbers or texts (JDBC Java API Reference 19, setPlsqlIndexTable), so that the block has it as a local table of its"
                + " own (T0656), which is not of the type of a parameter of a routine";
    }

    /** `long_element` of oracle.rs for an element of a host table of RAW (T0656), the same words. */
    static String longRawElement(int i, int j, int bytes) {
        return "not supported with a database yet: the element " + j + " of the host table of the bind variable " + i + " of a block of PL/SQL has " + bytes
                + " bytes, more than the " + DPI_MAX_BASIC_BUFFER_SIZE + " of a RAW of PL/SQL (PL/SQL Language Reference 19, Table 3-1)";
    }

    /**
     * A block of PL/SQL, put after another, which makes the open REF CURSOR `ref` a cursor of DBMS_SQL (TO_CURSOR_NUMBER, PL/SQL
     * Packages and Types Reference 19, DBMS_SQL, GUID-C105E213), at a connection of `RAW_ROUTE` (`Dbms`). It reads the types of its
     * columns (DESCRIBE_COLUMNS2, GUID-D78D23FA, for names of up to 32767 bytes; with a name of more than 32, as of an
     * expression, DESCRIBE_COLUMNS, GUID-E7924792, is ORA-06502, T0623): where one is CHAR data of the character set of the database (VARCHAR2 1, LONG 8,
     * CHAR 96, of col_charsetform 1, not NCHAR or NVARCHAR2) and each other a NUMBER (2), it defines them (DEFINE_COLUMN,
     * GUID-7D8E4D94), each text, a LONG too, as a VARCHAR2 of 32767 bytes, the most of a VARCHAR2 of PL/SQL, and gives the number in
     * `:n<s>` and the types in `:t<s>` as `1,2,`; else it makes it a REF CURSOR again (TO_REFCURSOR, GUID-6006977D: "OPENed, PARSEd,
     * and EXECUTEd", which TO_CURSOR_NUMBER gives, "in the same way as a DBMS_SQL cursor that has already been executed"; measured
     * after DESCRIBE_COLUMNS with Oracle Free 23.26.4), given in `:r<s>`, whose rows come as those of other cursor variables. One which
     * is not open stays so, in `:r<s>`. Each mark is in the text once, as the JDBC driver binds by places (`wrapped`). An error after
     * TO_CURSOR_NUMBER closes the cursor again (CLOSE_CURSOR) before it is raised, so that none is left in the session. A LONG is not
     * defined by DEFINE_COLUMN_LONG: COLUMN_VALUE_LONG then gave no bytes of the first of two rows, whose second LONG was NULL, when
     * FETCH_ROWS ran in another call than the definition (measured with Oracle Free 23.26.4, T0357), as each FETCH of the program is.
     */
    static String dbmsConverted(String ref, String s) {
        return "DECLARE COBALTITE_N INTEGER; COBALTITE_T VARCHAR2(4000); COBALTITE_R SYS_REFCURSOR; COBALTITE_C INTEGER; COBALTITE_D DBMS_SQL.DESC_TAB2;"
                + " COBALTITE_V VARCHAR2(32767); COBALTITE_M NUMBER; COBALTITE_OK BOOLEAN := FALSE; COBALTITE_BAD BOOLEAN := FALSE;"
                + " BEGIN IF " + ref + "%ISOPEN THEN COBALTITE_N := DBMS_SQL.TO_CURSOR_NUMBER(" + ref + ");"
                + " DBMS_SQL.DESCRIBE_COLUMNS2(COBALTITE_N, COBALTITE_C, COBALTITE_D);"
                + " FOR COBALTITE_J IN 1 .. COBALTITE_C LOOP COBALTITE_T := COBALTITE_T || COBALTITE_D(COBALTITE_J).col_type || ',';"
                + " IF COBALTITE_D(COBALTITE_J).col_type IN (1, 8, 96) AND COBALTITE_D(COBALTITE_J).col_charsetform = 1 THEN COBALTITE_OK := TRUE;"
                + " ELSIF COBALTITE_D(COBALTITE_J).col_type <> 2 THEN COBALTITE_BAD := TRUE; END IF; END LOOP;"
                + " IF COBALTITE_OK AND NOT COBALTITE_BAD THEN FOR COBALTITE_J IN 1 .. COBALTITE_C LOOP"
                + " IF COBALTITE_D(COBALTITE_J).col_type = 2 THEN DBMS_SQL.DEFINE_COLUMN(COBALTITE_N, COBALTITE_J, COBALTITE_M);"
                + " ELSE DBMS_SQL.DEFINE_COLUMN(COBALTITE_N, COBALTITE_J, COBALTITE_V, 32767); END IF; END LOOP;"
                + " ELSE COBALTITE_R := DBMS_SQL.TO_REFCURSOR(COBALTITE_N); COBALTITE_N := NULL; COBALTITE_T := NULL; END IF;"
                + " ELSE COBALTITE_R := " + ref + "; END IF;"
                + " :n" + s + " := COBALTITE_N; :t" + s + " := COBALTITE_T; :r" + s + " := COBALTITE_R;"
                + " EXCEPTION WHEN OTHERS THEN IF COBALTITE_N IS NOT NULL THEN IF DBMS_SQL.IS_OPEN(COBALTITE_N) THEN DBMS_SQL.CLOSE_CURSOR(COBALTITE_N); END IF; END IF; RAISE; END;";
    }

    /** The types of the columns of a query which a cursor of DBMS_SQL takes (`dbmsConverted`), as the JDBC driver names them. */
    private static final java.util.Set<String> DBMS_TYPES = java.util.Set.of("CHAR", "VARCHAR2", "LONG", "NUMBER", "FLOAT");

    /**
     * Whether the query `text` goes by a cursor of DBMS_SQL (`Dbms`) at a connection of `RAW_ROUTE`: one of its columns is a LONG,
     * whose bytes no wrap of SQL gives (`raw`), and each column is of `DBMS_TYPES`, none into a locator. Another one keeps the way
     * of `raw`, where a LONG which is not NULL is refused (`cell`).
     */
    private static boolean withLong(Connection c, String text, List<Boolean> locators) throws SQLException {
        if (!rawRouted(c) || locators.contains(Boolean.TRUE)) {
            return false;
        }
        // A query with plsql_declarations: `openedByDbms` opens it in a block of the runtime's own, whose ORA-06512 lines `withoutBlockLines`
        // does not tell from those of its functions, which name no unit either (T0358). It keeps the way of `raw`, which refuses it where it
        // has CHAR data, and `cell` a LONG which is not NULL.
        List<CobolSql.WordAt> words = CobolSql.wordsAt(withoutComments(text)).first;
        if (words.size() > 1 && words.get(0).word().equals("WITH") && (words.get(1).word().equals("FUNCTION") || words.get(1).word().equals("PROCEDURE"))) {
            return false;
        }
        boolean any = false;
        try (PreparedStatement described = c.prepareStatement(forDriver(text))) {
            ResultSetMetaData m = described.getMetaData();
            int n = m == null ? 0 : m.getColumnCount();
            for (int k = 1; k <= n; k++) {
                String type = m.getColumnTypeName(k);
                if (!DBMS_TYPES.contains(type)) {
                    return false;
                }
                any |= type.equals("LONG");
            }
        }
        return any;
    }

    /** The most bytes of a text of `dbmsConverted`, a VARCHAR2 of PL/SQL, of 32767 bytes (PL/SQL Language Reference 19, VARCHAR2). */
    static final int DBMS_TEXT_MOST = 32767;

    /** The types of `dbmsConverted` (`1,8,`), as DESCRIBE_COLUMNS gives them. */
    static int[] dbmsTypes(String t) {
        String[] parts = t == null ? new String[0] : t.split(",");
        int[] types = new int[parts.length];
        for (int j = 0; j < parts.length; j++) {
            types[j] = Integer.parseInt(parts[j].trim());
        }
        return types;
    }

    /**
     * The block which fetches the next row of a cursor of `Dbms` (FETCH_ROWS) and gives its cells: `:1` the number of the cursor, `:2`
     * 1 for a row and 0 for none, then for each column, in order, a text as UTL_RAW.CAST_TO_RAW of it, the bytes which PL/SQL has,
     * "not modified in any way" (UTL_RAW, GUID-E837A246), or into PIC N (`nationals`) as TO_NCHAR of it, as the database converts a
     * column defined for one (`forRows`); a LONG so too, also into PIC N (refused in `dbmsRow`), with the column_error and the
     * actual_length "before any truncation" of COLUMN_VALUE (GUID-4BD2A96C), for `dbmsRow` to refuse one above 32767 bytes; a NUMBER as
     * it is.
     */
    static String dbmsFetched(int[] types, List<Boolean> nationals) {
        StringBuilder b = new StringBuilder("DECLARE COBALTITE_N INTEGER := :1; COBALTITE_F INTEGER; COBALTITE_V VARCHAR2(32767); COBALTITE_M NUMBER;"
                + " COBALTITE_E NUMBER; COBALTITE_A INTEGER; BEGIN COBALTITE_F := DBMS_SQL.FETCH_ROWS(COBALTITE_N); :2 := COBALTITE_F; IF COBALTITE_F > 0 THEN");
        for (int j = 1; j <= types.length; j++) {
            boolean national = j - 1 < nationals.size() && Boolean.TRUE.equals(nationals.get(j - 1));
            switch (types[j - 1]) {
                case 2 -> b.append(" DBMS_SQL.COLUMN_VALUE(COBALTITE_N, ").append(j).append(", COBALTITE_M); :c").append(j).append(" := COBALTITE_M;");
                case 8 -> b.append(" DBMS_SQL.COLUMN_VALUE(COBALTITE_N, ").append(j).append(", COBALTITE_V, COBALTITE_E, COBALTITE_A); :c")
                        .append(j).append(" := UTL_RAW.CAST_TO_RAW(COBALTITE_V); :e").append(j).append(" := COBALTITE_E; :a").append(j).append(" := COBALTITE_A;");
                default -> b.append(" DBMS_SQL.COLUMN_VALUE(COBALTITE_N, ").append(j).append(", COBALTITE_V); :c").append(j).append(" := ")
                        .append(national ? "TO_NCHAR(COBALTITE_V)" : "UTL_RAW.CAST_TO_RAW(COBALTITE_V)").append(';');
            }
        }
        return b.append(" END IF; END;").toString();
    }

    /**
     * The next row of `d`, as `row` gives those of a ResultSet; null where there is none. A LONG into PIC N is refused where there is
     * a row, as in `row` and in oracle.rs (`nationalRefused`); with no row the FETCH finds nothing, as there. A LONG whose
     * actual_length (COLUMN_VALUE, GUID-4BD2A96C) is above the 32767 bytes of its definition, or whose column_error is ORA-01406, is
     * refused before any of its bytes are taken; a LONG of 40000 bytes gave ORA-01406 with an actual_length of 32767 (measured with
     * Oracle Free 23.26.4, `longbig-4182`), so the message then says "more than 32767" (T0358).
     */
    private static List<CobolDescription.Cell> dbmsRow(Dbms d, List<Boolean> nationals) throws SQLException, Failed {
        if (d.done) {
            return null;
        }
        List<CobolDescription.Cell> out = new ArrayList<>();
        try (CallableStatement s = d.c.prepareCall(dbmsFetched(d.types, nationals))) {
            s.setLong(1, d.number);
            s.registerOutParameter(2, Types.INTEGER);
            int at = 3;
            int[] first = new int[d.types.length];
            for (int j = 0; j < d.types.length; j++) {
                boolean national = j < nationals.size() && Boolean.TRUE.equals(nationals.get(j));
                first[j] = at;
                // A LONG comes as a RAW also into PIC N, which is refused below (`dbmsFetched`).
                s.registerOutParameter(at, d.types[j] == 2 ? Types.NUMERIC : national && d.types[j] != 8 ? Types.NVARCHAR : Types.VARBINARY);
                at += 1;
                if (d.types[j] == 8) {
                    // column_error and actual_length.
                    s.registerOutParameter(at, Types.NUMERIC);
                    s.registerOutParameter(at + 1, Types.NUMERIC);
                    at += 2;
                }
            }
            s.execute();
            if (s.getInt(2) == 0) {
                d.done = true;
                return null;
            }
            for (int j = 0; j < d.types.length; j++) {
                if (d.types[j] == 8 && j < nationals.size() && Boolean.TRUE.equals(nationals.get(j))) {
                    throw Failed.refused(nationalRefused(j + 1));
                }
            }
            for (int j = 0; j < d.types.length; j++) {
                boolean national = j < nationals.size() && Boolean.TRUE.equals(nationals.get(j));
                if (d.types[j] == 2) {
                    String text = numberText(s.getBigDecimal(first[j]));
                    if (text == null) {
                        out.add(CobolDescription.Cell.NULL);
                        continue;
                    }
                    CobolDescription.Value n = oracleValue(text);
                    if (n == null) {
                        throw Failed.refused("the number " + text + " of the column " + (j + 1) + " of a row is no NUMBER of Oracle (SQL Language Reference 23, 2-12)");
                    }
                    out.add(CobolDescription.Cell.value(n));
                } else if (d.types[j] == 8) {
                    BigDecimal error = s.getBigDecimal(first[j] + 1);
                    BigDecimal actual = s.getBigDecimal(first[j] + 2);
                    if (error != null && error.intValue() == 1406 || actual != null && actual.compareTo(BigDecimal.valueOf(DBMS_TEXT_MOST)) > 0) {
                        throw Failed.refused(charsOnly("a LONG column " + (j + 1) + " of " + (actual == null || actual.compareTo(BigDecimal.valueOf(DBMS_TEXT_MOST)) <= 0 ? "more than " + DBMS_TEXT_MOST : actual.toPlainString())
                                + " bytes", "the runtime reads a LONG through DBMS_SQL as a VARCHAR2 of PL/SQL, of at most " + DBMS_TEXT_MOST + " bytes (PL/SQL"
                                + " Packages and Types Reference 19, DBMS_SQL, COLUMN_VALUE, GUID-4BD2A96C), as COLUMN_VALUE_LONG lost bytes when it was"
                                + " measured (T0357)"));
                    }
                    byte[] b = s.getBytes(first[j]);
                    out.add(b == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(CobolDescription.Value.chars(b)));
                } else if (national) {
                    String t = s.getNString(first[j]);
                    out.add(t == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(CobolDescription.Value.text(t)));
                } else {
                    byte[] b = s.getBytes(first[j]);
                    out.add(b == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(CobolDescription.Value.chars(b)).of("VARCHAR2"));
                }
            }
        }
        return out;
    }

    /** Closes the cursor of DBMS_SQL of `d` (CLOSE_CURSOR); one whose connection has ended has ended with it. */
    private static void dbmsClosed(Dbms d) {
        try (CallableStatement s = d.c.prepareCall("DECLARE COBALTITE_N INTEGER := :1; BEGIN DBMS_SQL.CLOSE_CURSOR(COBALTITE_N); END;")) {
            s.setLong(1, d.number);
            s.execute();
        } catch (SQLException e) {
            // It ends with its connection.
        }
    }

    /** Whether a text is a block of PL/SQL, which [`wrapped`] takes. */
    private static boolean isBlock(String text) {
        List<String> w = CobolDescription.words(text);
        return !w.isEmpty() && (w.get(0).equals("BEGIN") || w.get(0).equals("DECLARE"));
    }

    /** Whether the database takes a text as PL/SQL, whose bind variables give values back: a block, or CALL. */
    static boolean isPlsql(String text) {
        List<String> w = CobolDescription.words(text);
        return !w.isEmpty() && (w.get(0).equals("BEGIN") || w.get(0).equals("DECLARE") || w.get(0).equals("CALL"));
    }

    /**
     * Refuses a CHARF host variable ("Char" of `kinds`) of a CALL to which it gives a value, or may give one (`modes`). `run` binds it
     * as a CHAR of its bytes, as Pro*COBOL does (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F; T0387),
     * which pads a shorter value to them and makes a longer one the point USQ051; the JDBC driver has no CHAR bind of a size in bytes,
     * so Java would give back another value. A block has it in a variable of its own, a CHAR of these bytes (`wrapped`), CALL binds it as it
     * is. Not yet; before anything is executed.
     */
    static void refuseCharfGiven(List<String> kinds, ParameterMode[] modes) throws Failed {
        for (int i = 0; i < kinds.size(); i++) {
            if (kinds.get(i).equals("Char") && (modes[i] == ParameterMode.GIVES || modes[i] == ParameterMode.UNKNOWN || modes[i] == ParameterMode.UNKNOWN_SQL_ONLY)) {
                throw Failed.refused("not supported in Java yet: the CHARF host variable of the bind variable " + (i + 1) + ", to which"
                        + " CALL may give a value, which Pro*COBOL binds as a CHAR of its bytes (Pro*COBOL Programmer's Guide 19c,"
                        + " 4.1.2.2 GUID-C6E97CC3), as run does (T0387), but for which the JDBC driver has no CHAR bind of a size in bytes; "
                        + (modes[i] == ParameterMode.UNKNOWN_SQL_ONLY ? WRITE_CASE + ", and " + WRITE_BLOCK : WRITE_BLOCK));
            }
        }
    }

    /** What to write in the place of a CALL which Java refuses. */
    static final String WRITE_BLOCK = "write the block BEGIN ...; END; in its place";
    /** What to write where the CALL has a function which only SQL has, as DECODE. */
    static final String WRITE_CASE = "write the function in PL/SQL, as CASE for DECODE";
    /** What to write in the place of a CALL with a descriptor which gives a value. */
    static final String NAME_IN_USING = "name the host variables in USING";
    /** The refusal of `rawReads` for a CALL with a function which only SQL has, before it runs. */
    static final String SQL_ONLY_READ = "not supported with a database yet: whether the CALL only reads a host variable, which the database does not tell, as its text has a function which only SQL has, as DECODE: " + WRITE_CASE;
    /** The refusal of `ranAllTheSame`, up to what to write. */
    static final String RAN_ALL_THE_SAME = "not supported: what the CALL gave its parameters, as the database compiled it when it ran, but not when it was asked: ";

    /**
     * `ran_all_the_same`: the refusal of a CALL which succeeded although the database told that it does not compile, as where its routine was
     * created between the two. "Oracle9i rolls back changes automatically if your program terminates abnormally" (Pro*COBOL Programmer's Guide 10.2, 3-14).
     */
    static String ranAllTheSame(String remedy) {
        return RAN_ALL_THE_SAME + remedy + "; the CALL was executed: what it committed stays in the database, and its other changes are rolled back, as the program ends here without COMMIT";
    }

    /** `ParameterMode`: what the parameter of a bind variable of a CALL is (`modeOf`): GIVES for OUT, IN OUT and the value of a function. */
    enum ParameterMode {
        IN, GIVES, UNKNOWN, UNKNOWN_SQL_ONLY, NOT_COMPILED
    }

    /** `Expression`: what the database tells of a block with an expression in the place of a bind variable (`compiledOnly`). */
    enum Expression {
        FITS, IS_ASSIGNED, SQL_ONLY, NOT_COMPILED, NOT_ASKED
    }

    /** Has the database execute a question, a block which only compiles another one (`compiledOnly`). */
    interface Question {
        void ask(String text) throws Failed;
    }

    /**
     * `told_of_expression`: PLS-00363 is "expression cannot be used as an assignment target", so that the bind variable gets a value; PLS-00204 is
     * "function or pseudo-column ... may be used inside a SQL statement only", so that the text has a function which only SQL has, as DECODE,
     * which a CALL of SQL takes, and the question, a block of PL/SQL, tells nothing of a parameter; another ORA-06550 is another error of the
     * compilation. Any other error is the program's. `question`: null where there is none.
     */
    static Expression toldOfExpression(Question asks, String question) throws Failed {
        if (question == null) {
            return Expression.NOT_ASKED;
        }
        try {
            asks.ask(question);
            return Expression.FITS;
        } catch (Failed f) {
            // `compiledSo` throws what is the program's.
            compiledSo(f);
            return f.code == null ? Expression.NOT_ASKED
                    : f.getMessage().contains("PLS-00363") ? Expression.IS_ASSIGNED
                    : f.getMessage().contains("PLS-00204") ? Expression.SQL_ONLY : Expression.NOT_COMPILED;
        }
    }

    /**
     * `mode_of`: what the parameter of the bind variable `k` (from 0) of the CALL `t` is: by its text (`gives`), and for an argument of a routine
     * by questions which have the database compile, and not execute, the block of the CALL. Where the first one does not compile for
     * another reason than an assignment target or a function which only SQL has, `canAsk` tells whether this user can ask at all. Then the
     * same question with a variable for each bind variable tells whether the CALL compiles: PLS-00363 can be of another argument too, as of the
     * literal in `CALL P(1, :A)`.
     */
    static ParameterMode modeOf(Database db, Question asks, String t, Gives[] gives, List<String> kinds, int k) throws Failed {
        if (k < gives.length && gives[k] != Gives.PERHAPS) {
            return gives[k] == Gives.NOT ? ParameterMode.IN : ParameterMode.GIVES;
        }
        Expression told = toldOfExpression(asks, compiledOnly(t, kinds, k));
        if (told == Expression.FITS) {
            return ParameterMode.IN;
        }
        if (told == Expression.SQL_ONLY) {
            return ParameterMode.UNKNOWN_SQL_ONLY;
        }
        if (told == Expression.NOT_ASKED || told == Expression.NOT_COMPILED && !canAsk(db, asks)) {
            return ParameterMode.UNKNOWN;
        }
        return switch (toldOfExpression(asks, compiledOnly(t, kinds, i -> null))) {
            case FITS, NOT_ASKED -> told == Expression.IS_ASSIGNED ? ParameterMode.GIVES : ParameterMode.UNKNOWN;
            case SQL_ONLY -> ParameterMode.UNKNOWN_SQL_ONLY;
            case IS_ASSIGNED, NOT_COMPILED -> ParameterMode.NOT_COMPILED;
        };
    }

    /** `InText::can_ask`: whether the user of the connection can have the database compile a block, asked with one which compiles, once for each connection. */
    private static boolean canAsk(Database db, Question asks) throws Failed {
        Boolean can = db.canAsk();
        if (can == null) {
            can = toldOfExpression(asks, compiling("BEGIN NULL; END;")) == Expression.FITS;
            db.canAsk(can);
        }
        return can;
    }

    /**
     * `only_read_by_call`: whether the CALL `t` with the bind variables `given` of a descriptor only reads them, before it runs: -1; else the
     * first one (from 0) which gets a value, or may get one; `CALL_NOT_COMPILED`; or `CALL_SQL_ONLY` where the question has PLS-00204. First by
     * its text, which needs no question.
     */
    static int onlyReadByCall(Database db, String t, List<Bind> given) throws Failed {
        Gives[] gives = gives(t);
        for (int k = 0; k < gives.length; k++) {
            if (gives[k] == Gives.SURELY) {
                return k;
            }
        }
        List<String> kinds = given.stream().map(b -> b.kind).toList();
        for (int k = 0; k < kinds.size(); k++) {
            ParameterMode mode = modeOf(db, question -> db.execute(question, new ArrayList<>()), t, gives, kinds, k);
            if (mode != ParameterMode.IN) {
                return mode == ParameterMode.NOT_COMPILED ? CALL_NOT_COMPILED : mode == ParameterMode.UNKNOWN_SQL_ONLY ? CALL_SQL_ONLY : k;
            }
        }
        return -1;
    }

    /** That of `onlyReadByCall` for a CALL which does not compile. */
    static final int CALL_NOT_COMPILED = -2;
    /** That of `onlyReadByCall` for a CALL whose question has PLS-00204: a function which only SQL has. */
    static final int CALL_SQL_ONLY = -3;

    private static final java.util.Set<String> READ_ONLY = java.util.Set.of(
            "ABS", "ASCII", "ASCIISTR", "AVG", "CAST", "CEIL", "CHR", "COALESCE", "CONCAT", "CONVERT", "COUNT", "DECODE", "DUMP", "FLOOR",
            "GREATEST", "HEXTORAW", "INITCAP", "INSTR", "INSTRB", "LEAST", "LENGTH", "LENGTHB", "LISTAGG", "LOWER", "LPAD", "LTRIM", "MAX", "MIN",
            "MOD", "NULLIF", "NVL", "NVL2", "POWER", "RAWTOHEX", "REGEXP_INSTR", "REGEXP_LIKE", "REGEXP_REPLACE", "REGEXP_SUBSTR",
            "REPLACE", "ROUND", "RPAD", "RTRIM", "SIGN", "SQRT", "SUBSTR", "SUBSTRB", "SUM", "SYS_CONNECT_BY_PATH", "TO_CHAR", "TO_DATE", "TO_MULTI_BYTE",
            "TO_NCHAR", "TO_NUMBER", "TO_SINGLE_BYTE", "TO_TIMESTAMP", "TRANSLATE", "TRIM", "TRUNC", "UNISTR", "UPPER", "VSIZE",
            "UTL_RAW.BIT_AND", "UTL_RAW.BIT_COMPLEMENT", "UTL_RAW.BIT_OR", "UTL_RAW.BIT_XOR", "UTL_RAW.CAST_FROM_BINARY_DOUBLE",
            "UTL_RAW.CAST_FROM_BINARY_FLOAT", "UTL_RAW.CAST_FROM_BINARY_INTEGER", "UTL_RAW.CAST_FROM_NUMBER", "UTL_RAW.CAST_TO_BINARY_DOUBLE",
            "UTL_RAW.CAST_TO_BINARY_FLOAT", "UTL_RAW.CAST_TO_BINARY_INTEGER", "UTL_RAW.CAST_TO_NUMBER", "UTL_RAW.CAST_TO_NVARCHAR2",
            "UTL_RAW.CAST_TO_RAW", "UTL_RAW.CAST_TO_VARCHAR2", "UTL_RAW.COMPARE", "UTL_RAW.CONCAT", "UTL_RAW.CONVERT", "UTL_RAW.COPIES",
            "UTL_RAW.LENGTH", "UTL_RAW.OVERLAY", "UTL_RAW.REVERSE", "UTL_RAW.SUBSTR", "UTL_RAW.TRANSLATE", "UTL_RAW.TRANSLITERATE",
            "UTL_RAW.XRANGE");
    private static final java.util.Set<String> NO_CALL = java.util.Set.of(
            "ALL", "AND", "ANY", "BETWEEN", "BY", "CASE", "DEFAULT", "DISTINCT", "ELSE", "ELSIF", "EXISTS", "FROM", "HAVING", "IF", "IN", "LIKE", "NOT",
            "ON", "OR", "RETURN", "SELECT", "SOME", "TABLE", "THEN", "VALUES", "WHEN", "WHERE", "WHILE");
    /** More words after which an operand or a statement begins: USING after them is a name, not the clause of EXECUTE IMMEDIATE or OPEN. */
    private static final java.util.Set<String> BEFORE_OPERAND = java.util.Set.of(
            "BEGIN", "ESCAPE", "FOR", "IMMEDIATE", "IS", "LIMIT", "LOOP", "MOD", "OUT", "REM", "REVERSE");
    private static final java.util.Set<String> END_INTO = java.util.Set.of(
            "BEGIN", "ELSE", "END", "FROM", "GROUP", "HAVING", "LOOP", "ORDER", "RETURNING", "SELECT", "SET", "THEN", "USING", "VALUES", "WHEN",
            "WHERE");

    /**
     * A token of `gives`: a word, a quoted identifier, the dot or @ of a name of more pieces, a bind variable (with whether it is an indicator),
     * a text literal, `:=`, `(`, `)`, `;` or another.
     */
    private record Token(String is, String name, boolean indicator) {
    }

    /** The word at `p`, "" for what is none. */
    private static String word(List<Token> tokens, int p) {
        return p >= 0 && p < tokens.size() && tokens.get(p).is.equals("Word") ? tokens.get(p).name : "";
    }

    /** Whether the word at `p` is a piece of a longer name, such as "S".LENGTH or P@LINK, but not the first. */
    private static boolean isPiece(List<Token> tokens, int p) {
        String before = word(tokens, p - 1);
        return p > 0 && tokens.get(p - 1).is.equals("Joint") || before.endsWith(".") && !before.endsWith("..");
    }

    /**
     * Whether a statement of SQL or a query begins at `p`: SELECT, INSERT and UPDATE are reserved words; DELETE and MERGE are not, so only where a
     * statement surely begins. WITH begins no more than the SELECT after it does, and is also in TIMESTAMP WITH TIME ZONE.
     */
    private static boolean beginsSql(List<Token> tokens, int p) {
        boolean first = p == 0 || tokens.get(p - 1).is.equals("End") || java.util.Set.of("BEGIN", "THEN", "ELSE", "LOOP").contains(word(tokens, p - 1));
        return !isPiece(tokens, p) && switch (word(tokens, p)) {
            case "SELECT", "INSERT", "UPDATE" -> true;
            case "DELETE" -> first && word(tokens, p + 1).equals("FROM");
            case "MERGE" -> first && word(tokens, p + 1).equals("INTO");
            default -> false;
        };
    }

    /** Whether the USING at `p` is the clause of EXECUTE IMMEDIATE and OPEN, which comes after an operand, and not a call of a name. */
    private static boolean isUsing(List<Token> tokens, int p) {
        return p > 0 && switch (tokens.get(p - 1).is) {
            case "Bind", "Close", "Quoted", "Text" -> true;
            case "Word" -> !NO_CALL.contains(tokens.get(p - 1).name) && !BEFORE_OPERAND.contains(tokens.get(p - 1).name);
            default -> false;
        };
    }

    private static boolean isNameChar(int c) {
        return c < 128 ? Character.isLetterOrDigit(c) || c == '_' || c == '$' || c == '#' || c == '-' : true;
    }

    /** `short_raw`: whether `b` is a VARRAW or LONG VARRAW whose length field is less than the most of its data (`size`). */
    static boolean shortRaw(Bind b) {
        return b.kind.equals("Raw") && b.value != null && b.value.length() / 2 < b.size;
    }

    /** `asks_parameter`: whether it counts for `b`, as an argument of a call, if its parameter is IN: a short RAW, and a text sent as NULL. */
    static boolean asksParameter(Bind b) {
        return shortRaw(b) || b.kind.equals("Text") && b.value == null;
    }

    /**
     * `raw_reads`: for each bind variable (null for a host table and a cursor variable) of the block of PL/SQL or CALL `t`, whether the
     * block only reads it: by its text (`gives`), and for a short VARRAW which is an argument of a call by its parameter, IN or not, for
     * which `db` compiles `compiledOnly` before the block runs; so too for one whose host variable USING gives for another place-holder which
     * may get a value (`hosts`: the host variable of each, empty for a static block; `CobolSql.oneValue`). Where it does not compile, it
     * counts as one which gets a value (T0526); any other error of the database is one of the statement (`compiledSo`).
     */
    static boolean[] rawReads(Database db, String t, List<Bind> given, List<String> hosts) throws Failed {
        Gives[] gives = gives(t);
        List<String> kinds = new ArrayList<>();
        for (Bind b : given) {
            kinds.add(b == null ? null : b.kind);
        }
        boolean[] reads = new boolean[given.size()];
        for (int k = 0; k < reads.length; k++) {
            if (k >= gives.length || gives[k] == Gives.SURELY) {
                continue;
            }
            if (gives[k] == Gives.NOT) {
                reads[k] = true;
            } else if (given.get(k) != null && (asksParameter(given.get(k)) || givenAgain(gives, hosts, k)) && !kinds.contains(null)) {
                Expression told = toldOfExpression(question -> db.execute(question, new ArrayList<>()), compiledOnly(t, kinds, k));
                if (told == Expression.SQL_ONLY && CobolSql.isCall(t)) {
                    // The CALL of SQL takes a function which only SQL has, so that it runs; the question, a block of PL/SQL, tells nothing of
                    // the parameter. Refused before the CALL runs, as a NULL text or a short VARRAW may not be only read.
                    throw Failed.refused(SQL_ONLY_READ);
                }
                reads[k] = told == Expression.FITS;
            }
        }
        return reads;
    }

    /**
     * `compiled_so`: false for the failure `f` of a question which has the database compile a block, where it is ORA-06550, the error of a
     * text of PL/SQL which does not compile (Database Error Messages 19), or a refusal, which is not known. Any other error, such as a lost
     * connection, tells nothing of the parameter, and is the program's.
     */
    static boolean compiledSo(Failed f) throws Failed {
        if (f.code == null || f.code == 6550) {
            return false;
        }
        // It would count in the text of the question.
        f.offset = null;
        f.parsed = null;
        throw f;
    }

    /**
     * `table_reads`: `rawReads` for a block or CALL with host tables, whose types `compiledOnly` cannot declare, or cursor variables: the
     * database gets the same bind variables, with a block which does not execute `t` (`notReached`). It is asked for a host variable which
     * USING gives twice, and for a text or a host table of texts of which something was sent as NULL (`asksBound`). A host table is only read
     * where each of its places only reads it.
     */
    static boolean[] tableReads(Database db, String t, List<Bound> given, List<String> hosts) throws Failed {
        List<Bind> scalars = new ArrayList<>();
        for (Bound b : given) {
            scalars.add(b.one);
        }
        boolean[] reads = rawReads(db, t, scalars, hosts);
        Gives[] gives = gives(t);
        for (int k = 0; k < reads.length && k < gives.length; k++) {
            if (reads[k] || gives[k] != Gives.PERHAPS || !givenAgain(gives, hosts, k) && !asksBound(given.get(k))) {
                continue;
            }
            List<Boolean> cursors = given.stream().map(b -> b.is.equals("Cursor")).toList();
            try {
                db.executeBlock(withoutCursors(asBlock(t, given.size()), k, cursors), given.stream().filter(b -> !b.is.equals("Cursor")).map(Bound::copy).collect(java.util.stream.Collectors.toCollection(ArrayList::new)));
                reads[k] = true;
            } catch (Failed f) {
                reads[k] = compiledSo(f);
            }
        }
        return reads;
    }

    /** `asks_bound`: `asksParameter` for `b`, or whether it is a host table of VARCHAR2 with an element sent as NULL, which only what a block returns fills with blanks. */
    static boolean asksBound(Bound b) {
        return b.is.equals("One") ? asksParameter(b.one) : b.is.equals("Table") && b.kind.equals("Varchar2") && b.elements.contains(null);
    }

    /**
     * `without_cursors`: the question `notReached` for the bind variable `k` (from 0) without the cursor variables (`cursors`), which it would
     * take as opened by it: they are local variables, and the others have the numbers which are left.
     */
    static String withoutCursors(String t, int k, List<Boolean> cursors) {
        java.util.function.IntUnaryOperator number = i -> i - (int) cursors.stream().limit(i).filter(c -> c).count();
        StringBuilder declared = new StringBuilder();
        for (int i = 1; i <= cursors.size(); i++) {
            if (cursors.get(i - 1)) {
                declared.append(declared.length() == 0 ? "DECLARE " : "").append("COBALTITE_B").append(i).append(" SYS_REFCURSOR; ");
            }
        }
        String text = withBinds(t, i -> i > 0 && i <= cursors.size() && cursors.get(i - 1) ? "COBALTITE_B" + i : ":" + number.applyAsInt(i));
        return declared + notReached(text, number.applyAsInt(k + 1) - 1);
    }

    /** `as_block`: the CALL `t` with `n` bind variables as a statement of PL/SQL, `CALL f(...) INTO :n` as `executing` writes it; a block as it is. */
    static String asBlock(String t, int n) {
        if (!CobolSql.isCall(t)) {
            return t.stripTrailing();
        }
        String routine = uncommented(t).strip().substring(4).strip();
        while (routine.endsWith(";")) {
            routine = routine.substring(0, routine.length() - 1).stripTrailing();
        }
        // INTO as the program has it in dynamic SQL: in any case, and with any blanks.
        String target = ":" + n;
        String before = routine.endsWith(target) ? routine.substring(0, routine.length() - target.length()).stripTrailing() : "";
        int at = before.length() - 4;
        boolean into = at > 0 && before.regionMatches(true, at, "INTO", 0, 4) && (Character.isWhitespace(before.charAt(at - 1)) || before.charAt(at - 1) == ')');
        return into ? target + " := " + before.substring(0, at).stripTrailing() + ";" : routine + ";";
    }

    /** `without_comments`: `text` with one blank for each of its comments; not in quotes, those of q'[...]' too. */
    static String uncommented(String text) {
        int[] chars = text.chars().toArray();
        StringBuilder out = new StringBuilder();
        int i = 0;
        while (i < chars.length) {
            int end = i + 1;
            if (text.startsWith("--", i)) {
                end = text.indexOf('\n', i);
                end = end < 0 ? chars.length : end;
                out.append(' ');
            } else if (text.startsWith("/*", i)) {
                end = text.indexOf("*/", i + 2);
                end = end < 0 ? chars.length : end + 2;
                out.append(' ');
            } else {
                if (chars[i] == '\'' || chars[i] == '"') {
                    end = quoteEnd(chars, i);
                }
                out.append(text, i, end);
            }
            i = end;
        }
        return out.toString();
    }

    /** `in_parentheses`: `text` with each place of the bind variable `:n` as an expression: in parentheses, and in a CASE with its subscript if it has one, but not before a method. */
    private static String inParentheses(String text, int n) {
        List<Piece> pieces = pieces(text);
        // What goes before each character, and at the end.
        java.util.TreeMap<Integer, String> signs = new java.util.TreeMap<>();
        for (int p = 0; p < pieces.size(); p++) {
            if (!pieces.get(p).is.equals(":" + n)) {
                continue;
            }
            String next = p + 1 < pieces.size() ? pieces.get(p + 1).is : "";
            if (next.equals(".") && !(p + 2 < pieces.size() && pieces.get(p + 2).is.equals(".") && pieces.get(p + 2).from == pieces.get(p + 1).to)) {
                continue;
            }
            int to = pieces.get(p).to;
            boolean element = next.equals("(");
            if (element) {
                to = text.length();
                int depth = 0;
                for (int q = p + 1; q < pieces.size(); q++) {
                    depth += pieces.get(q).is.equals("(") ? 1 : pieces.get(q).is.equals(")") ? -1 : 0;
                    if (depth == 0) {
                        to = pieces.get(q).to;
                        break;
                    }
                }
            }
            signs.merge(pieces.get(p).from, element ? "(CASE WHEN 1 = 1 THEN " : "(", String::concat);
            signs.merge(to, element ? " END)" : ")", (was, close) -> close + was);
        }
        StringBuilder out = new StringBuilder();
        int from = 0;
        for (Map.Entry<Integer, String> sign : signs.entrySet()) {
            out.append(text, from, sign.getKey()).append(sign.getValue());
            from = sign.getKey();
        }
        return out.append(text, from, text.length()).toString();
    }

    /**
     * `not_reached`: the block `t` in a branch which is not taken, with the bind variable `k` (from 0) in parentheses: an expression, and the
     * actual parameter of OUT and IN OUT "must be a variable" (PL/SQL Language Reference 19, Table 8-2). An element of a host table is one only in a
     * CASE, as Oracle takes `(:1(2))` for IN OUT; a method such as `:1.COUNT` reads the table. It is nested, so without its autonomy (`notAutonomous`).
     */
    static String notReached(String t, int k) {
        return "BEGIN IF SYSDATE IS NULL THEN " + inParentheses(notAutonomous(t).stripTrailing(), k + 1) + "\nEND IF; END;";
    }

    /**
     * `not_autonomous`: the block `text` with blanks for each PRAGMA AUTONOMOUS_TRANSACTION, which a nested block cannot have, only a
     * "schema-level (not nested) anonymous PL/SQL block" and a subprogram (PL/SQL Language Reference 19, "AUTONOMOUS_TRANSACTION Pragma").
     */
    static String notAutonomous(String text) {
        StringBuilder out = new StringBuilder(text);
        List<Piece> pieces = pieces(text);
        for (int p = 0; p + 2 < pieces.size(); p++) {
            if (pieces.get(p).is.equals("PRAGMA") && pieces.get(p + 1).is.equals("AUTONOMOUS_TRANSACTION") && pieces.get(p + 2).is.equals(";")) {
                for (int i = pieces.get(p).from; i < pieces.get(p + 2).to; i++) {
                    // The lines stay.
                    out.setCharAt(i, text.charAt(i) == '\n' ? '\n' : ' ');
                }
            }
        }
        return out.toString();
    }

    /** `again` of `raw_reads`: whether the host variable of the bind variable `k` is that of another one too which may get a value. */
    private static boolean givenAgain(Gives[] gives, List<String> hosts, int k) {
        for (int j = 0; k < hosts.size() && j < hosts.size(); j++) {
            if (j != k && CobolSql.Executing.asciiEqualsIgnoreCase(hosts.get(j), hosts.get(k)) && j < gives.length && gives[j] != Gives.NOT) {
                return true;
            }
        }
        return false;
    }

    /**
     * `compiled_only`: a block of PL/SQL which has the database compile, but not execute, the block or CALL `t` with bind variables of
     * `kinds`, the one `k` (from 0) as an expression of its type and the others as local variables. The actual parameter of OUT and
     * IN OUT "must be a variable" (PL/SQL Language Reference 19, Table 8-2), PLS-00363, so that it compiles only where `t` just reads
     * `k`. DBMS_SQL.PARSE parses a statement, and runs only DDL statements (PL/SQL Packages and Types Reference 19, GUID-9723D6EA). Null
     * for a text longer than a literal of PL/SQL, 32767 bytes.
     */
    static String compiledOnly(String t, List<String> kinds, int k) {
        return compiledOnly(t, kinds, k, expressionOf(kinds.get(k)));
    }

    /** An expression of the type of a bind variable of `kind` for `compiledOnly`. */
    private static String expressionOf(String kind) {
        // No literal where another overloaded subprogram could take it (PL/SQL Language Reference 19, "Overloaded Subprograms").
        return switch (kind) {
            case "Number" -> "TO_NUMBER('0')";
            case "Text" -> "TO_CHAR(0)";
            case "Char" -> "'0'";
            case "National" -> "TO_NCHAR(0)";
            case "Date" -> "SYSDATE";
            case "Boolean" -> "TRUE";
            case "Blob" -> "EMPTY_BLOB()";
            case "Clob" -> "EMPTY_CLOB()";
            case "Nclob" -> "TO_NCLOB('0')";
            case "Bfile" -> "BFILENAME('0', '0')";
            default -> "HEXTORAW('00')";
        };
    }

    /** `compiledOnly` with `expression` in the place of the bind variable `k`; `kinds` can have "Cursor", a cursor variable (T0662). */
    static String compiledOnly(String block, List<String> kinds, int k, String expression) {
        return compiledOnly(block, kinds, i -> i == k ? expression : null);
    }

    /** `compiledOnly` with an expression of `expressions` in the place of each bind variable (from 0) for which it has one, the others as local variables. */
    static String compiledOnly(String block, List<String> kinds, java.util.function.IntFunction<String> expressions) {
        // Nested in a block with the local variables, so without its autonomy.
        String t = notAutonomous(block);
        StringBuilder declared = new StringBuilder();
        for (int i = 0; i < kinds.size(); i++) {
            if (expressions.apply(i) != null) {
                continue;
            }
            String type = switch (kinds.get(i)) {
                case "Number" -> "NUMBER";
                case "Text" -> "VARCHAR2(32767)";
                case "Char" -> "CHAR(2000)";
                case "National" -> "NVARCHAR2(2000)";
                case "Raw" -> "RAW(32767)";
                case "Cursor" -> "SYS_REFCURSOR";
                // A host table (`onlyIn`).
                case "Table of Number", "Table of Varchar2", "Table of Char", "Table of Raw" -> {
                    declared.append("TYPE COBALTITE_T").append(i + 1).append(" IS TABLE OF ").append(switch (kinds.get(i)) {
                        case "Table of Number" -> "NUMBER";
                        case "Table of Raw" -> "RAW(32767)";
                        case "Table of Char" -> "CHAR(2000)";
                        default -> "VARCHAR2(32767)";
                    }).append(" INDEX BY BINARY_INTEGER; ");
                    yield "COBALTITE_T" + (i + 1);
                }
                // DATE, BOOLEAN, and the types of LOBs.
                default -> kinds.get(i).toUpperCase(java.util.Locale.ROOT);
            };
            declared.append("COBALTITE_B").append(i + 1).append(' ').append(type).append("; ");
        }
        String body = withBinds(asBlock(t, kinds.size()), i -> i > 0 && i <= kinds.size() && expressions.apply(i - 1) != null ? expressions.apply(i - 1) : "COBALTITE_B" + i);
        String quoted = ((declared.length() == 0 ? "" : "DECLARE ") + declared + "BEGIN " + body + "\nEND;").replace("'", "''");
        if (quoted.getBytes(StandardCharsets.UTF_8).length > 32767) {
            return null;
        }
        return compiling(quoted);
    }

    /** `compiling`: the block which has the database compile the block `quoted`, a text of PL/SQL as a literal has it, and not execute it. */
    static String compiling(String quoted) {
        return "DECLARE C INTEGER := DBMS_SQL.OPEN_CURSOR; BEGIN DBMS_SQL.PARSE(C, '" + quoted + "', DBMS_SQL.NATIVE); DBMS_SQL.CLOSE_CURSOR(C);"
                + " EXCEPTION WHEN OTHERS THEN DBMS_SQL.CLOSE_CURSOR(C); RAISE; END;";
    }

    /** An argument of a call: the pieces of the name of the routine, as the data dictionary has them, and its position from 1 or, by named notation, its name. */
    record Argument(List<String> routine, int position, String name) {
    }

    /**
     * The block of `Jdbc.storedModes` for `n` arguments, each with four bind variables: the mode, the name of the routine, the position and the name of
     * the parameter. ALL_ARGUMENTS is asked by the names, as its OBJECT_ID is not the object number of NAME_RESOLVE for a public synonym of
     * SYS such as DBMS_OUTPUT (Oracle Database Free 23.26.4).
     */
    static String storedModesBlock(int n) {
        StringBuilder out = new StringBuilder("DECLARE FUNCTION M(N VARCHAR2, Q NUMBER, A VARCHAR2) RETURN VARCHAR2 IS S VARCHAR2(128); P VARCHAR2(128); R VARCHAR2(128);"
                + " L VARCHAR2(128); T NUMBER; O NUMBER; V VARCHAR2(9);"
                + " BEGIN DBMS_UTILITY.NAME_RESOLVE(N, 1, S, P, R, L, T, O); IF L IS NULL AND T IN (7, 8, 9) THEN"
                + " SELECT CASE WHEN COUNT(DISTINCT IN_OUT) = 1 THEN MIN(IN_OUT) END INTO V FROM ALL_ARGUMENTS"
                + " WHERE OWNER = S AND OBJECT_NAME = R AND (PACKAGE_NAME = P OR PACKAGE_NAME IS NULL AND P IS NULL)"
                + " AND DATA_LEVEL = 0 AND (POSITION = Q OR ARGUMENT_NAME = A); END IF; RETURN V;"
                // ORA-06564 and others: there is no such object, or not for this user.
                + " EXCEPTION WHEN OTHERS THEN RETURN NULL; END; BEGIN");
        for (int i = 0; i < n; i++) {
            out.append(" :").append(4 * i + 1).append(" := M(:").append(4 * i + 2).append(", :").append(4 * i + 3).append(", :").append(4 * i + 4).append(");");
        }
        return out.append(" END;").toString();
    }

    /** Whether the piece `p` is a place of the bind variable `k` (from 1) as `gives` counts them: not that of a method, `:k.COUNT`. */
    private static boolean isPlace(List<Piece> pieces, int p, int k) {
        return pieces.get(p).is.equals(":" + k) && !(p + 1 < pieces.size() && pieces.get(p + 1).is.equals("."));
    }

    /** Whether a block of `pieces` has the host table of the bind variable `k` (from 1) somewhere as a whole, not by an element or a method. */
    private static boolean asWhole(List<Piece> pieces, int k) {
        for (int p = 0; p < pieces.size(); p++) {
            if (isPlace(pieces, p, k) && !(p + 1 < pieces.size() && pieces.get(p + 1).is.equals("("))) {
                return true;
            }
        }
        return false;
    }

    /** `asWhole`, at a place other than as a target of INTO, such as FETCH ... BULK COLLECT INTO, which takes a table of any type. */
    private static boolean passedWhole(List<Piece> pieces, int k) {
        for (int p = 0; p < pieces.size(); p++) {
            if (isPlace(pieces, p, k) && !(p + 1 < pieces.size() && pieces.get(p + 1).is.equals("(")) && !isInto(pieces, p)) {
                return true;
            }
        }
        return false;
    }

    /** Whether the piece `p` is one of the targets after INTO, not in parentheses, as an argument is. */
    private static boolean isInto(List<Piece> pieces, int p) {
        int depth = 0;
        for (int q = p - 1; q >= 0; q--) {
            String is = pieces.get(q).is;
            depth += is.equals(")") ? 1 : is.equals("(") ? -1 : 0;
            if (depth < 0 || is.equals(";") || depth == 0 && is.equals("LIMIT")) {
                return false;
            }
            if (depth == 0 && is.equals("INTO")) {
                return true;
            }
        }
        return false;
    }

    /** The most which the places `uses` of the bind variable `k` (from 1) give it; a method of a host table which changes it, `:k.DELETE`, gives it too. */
    private static Gives givesOf(java.util.Map<String, List<Use>> uses, int k) {
        for (String name : uses.keySet()) {
            String method = name.startsWith(k + ".") ? name.substring(name.indexOf('.') + 1) : "";
            if (!method.isEmpty() && !java.util.Set.of("COUNT", "EXISTS", "FIRST", "LAST", "NEXT", "PRIOR").contains(method)) {
                return Gives.SURELY;
            }
        }
        Gives most = Gives.NOT;
        for (Use u : uses.getOrDefault(String.valueOf(k), List.of())) {
            most = most.compareTo(u.gives) >= 0 ? most : u.gives;
        }
        return most;
    }

    /** The name which a piece is, as the data dictionary has it: a word in upper case, a quoted identifier as it is; null for another piece. */
    private static String nameOf(String text, Piece p) {
        if (p.is.equals("\"")) {
            return text.substring(p.from + 1, p.to - 1);
        }
        return Character.isLetter(p.is.charAt(0)) ? p.is : null;
    }

    /**
     * The argument which the bind variable at the piece `p`, or its element, is as a whole, of the innermost call around it, by positional or
     * named notation (PL/SQL Language Reference 19, 8.7.5); null where it is only a part of an expression, and for a routine of a database
     * link or of a name of more than three pieces.
     */
    static Argument argument(String text, List<Piece> pieces, int p) {
        int after = p + 1;
        if (after < pieces.size() && pieces.get(after).is.equals("(")) {
            int depth = 0;
            do {
                depth += pieces.get(after).is.equals("(") ? 1 : pieces.get(after).is.equals(")") ? -1 : 0;
                after += 1;
            } while (depth > 0 && after < pieces.size());
        }
        if (after >= pieces.size() || !pieces.get(after).is.equals(",") && !pieces.get(after).is.equals(")")) {
            return null;
        }
        String name = null;
        int before = p - 1;
        if (before >= 2 && pieces.get(before).is.equals(">") && pieces.get(before - 1).is.equals("=")) {
            name = nameOf(text, pieces.get(before - 2));
            before -= 3;
            if (name == null) {
                return null;
            }
        }
        if (before < 0 || !pieces.get(before).is.equals("(") && !pieces.get(before).is.equals(",")) {
            return null;
        }
        int position = 1;
        int depth = 0;
        int open = before;
        for (; open >= 0 && !(depth == 0 && pieces.get(open).is.equals("(")); open--) {
            String is = pieces.get(open).is;
            depth += is.equals(")") ? 1 : is.equals("(") ? -1 : 0;
            position += depth == 0 && is.equals(",") ? 1 : 0;
        }
        List<String> routine = new ArrayList<>();
        for (int q = open - 1; q >= 0; q -= 2) {
            String part = nameOf(text, pieces.get(q));
            if (part == null) {
                return null;
            }
            routine.add(0, part);
            String joint = q > 0 ? pieces.get(q - 1).is : "";
            if (joint.equals("@") || joint.equals(":")) {
                return null;
            }
            if (!joint.equals(".")) {
                return routine.size() > 3 ? null : new Argument(routine, name == null ? position : 0, name);
            }
        }
        return null;
    }

    /**
     * The mode, IN, OUT or IN/OUT, of the parameter of the argument `a` by the declarations of subprograms of its name in the block of `pieces`
     * (PL/SQL Language Reference 19, "Formal Parameter Declaration": IN without a mode); null where there is none, and an empty text where they
     * do not have the parameter or do not agree.
     */
    static String declaredMode(String text, List<Piece> pieces, Argument a) {
        boolean found = false;
        String mode = null;
        for (int p = 0; p + 1 < pieces.size(); p++) {
            if (!pieces.get(p).is.equals("PROCEDURE") && !pieces.get(p).is.equals("FUNCTION") || !a.routine().get(0).equals(nameOf(text, pieces.get(p + 1)))) {
                continue;
            }
            found = true;
            if (p + 2 >= pieces.size() || !pieces.get(p + 2).is.equals("(")) {
                continue;
            }
            int position = 1;
            int depth = 0;
            for (int q = p + 2; q + 3 < pieces.size(); q++) {
                String is = pieces.get(q).is;
                boolean begins = depth == 0 || depth == 1 && is.equals(",");
                depth += is.equals("(") ? 1 : is.equals(")") ? -1 : 0;
                if (depth == 0) {
                    break;
                }
                if (!begins) {
                    continue;
                }
                if (a.name() == null ? position == a.position() : a.name().equals(nameOf(text, pieces.get(q + 1)))) {
                    String first = pieces.get(q + 2).is;
                    String its = first.equals("OUT") ? "OUT" : first.equals("IN") && pieces.get(q + 3).is.equals("OUT") ? "IN/OUT" : "IN";
                    if (mode != null && !mode.equals(its)) {
                        return "";
                    }
                    mode = its;
                }
                position += 1;
            }
        }
        return found ? mode == null ? "" : mode : null;
    }

    /**
     * Whether the block of `pieces` may have `name`, the first piece of the name of a routine, as the name of something of its own, such as a
     * record or a cursor: it has it somewhere other than before a parenthesis, a dot or an arrow of named notation, or after CURSOR.
     */
    static boolean namesOther(String text, List<Piece> pieces, String name) {
        for (int p = 0; p < pieces.size(); p++) {
            String before = p == 0 ? "" : pieces.get(p - 1).is;
            if (!name.equals(nameOf(text, pieces.get(p))) || before.equals(".") || before.equals("@")) {
                continue;
            }
            String after = p + 1 < pieces.size() ? pieces.get(p + 1).is : "";
            boolean arrow = after.equals("=") && p + 2 < pieces.size() && pieces.get(p + 2).is.equals(">");
            if (before.equals("CURSOR") || !after.equals("(") && !after.equals(".") && !after.equals("@") && !arrow) {
                return true;
            }
        }
        return false;
    }

    /** The block `text` with `expression` for each element, `:k(i)`, which is an argument of a call by `uses`, its places. */
    private static String withElements(String text, int k, List<Use> uses, String expression) {
        StringBuilder out = new StringBuilder();
        List<Piece> pieces = pieces(text);
        int from = 0;
        int place = 0;
        for (int p = 0; p < pieces.size(); p++) {
            if (!isPlace(pieces, p, k) || uses.get(place++).gives != Gives.PERHAPS || pieces.get(p).from < from) {
                continue;
            }
            int depth = 0;
            int q = p + 1;
            for (; q < pieces.size(); q++) {
                String is = pieces.get(q).is;
                depth += is.equals("(") ? 1 : is.equals(")") ? -1 : 0;
                if (depth == 0) {
                    break;
                }
            }
            out.append(text, from, pieces.get(p).from).append(expression);
            from = pieces.get(Math.min(q, pieces.size() - 1)).to;
        }
        return out.append(text, from, text.length()).toString();
    }

    /** `with_binds`: a text of `bound` with `of(n)` for each bind variable `:n` outside of quotes and comments. */
    private static String withBinds(String text, java.util.function.IntFunction<String> of) {
        StringBuilder out = new StringBuilder();
        int from = 0;
        for (Piece p : pieces(text)) {
            if (p.is.length() > 1 && p.is.charAt(0) == ':' && Character.isDigit(p.is.charAt(1))) {
                out.append(text, from, p.from).append(of.apply(Integer.parseInt(p.is.substring(1))));
                from = p.to;
            }
        }
        return out.append(text, from, text.length()).toString();
    }

    /** `Gives`: whether a block gives a bind variable a value, as its text tells (`gives`), from the least; PERHAPS is an argument of a call. */
    enum Gives {
        NOT, PERHAPS, SURELY
    }

    /** Whether the block or CALL `text` may give its bind variable `k` (from 1) a value (`givesOf`). */
    static boolean mayGive(String text, int k) {
        java.util.Map<String, List<Use>> uses = new java.util.HashMap<>();
        gives(text, uses);
        return givesOf(uses, k) != Gives.NOT;
    }

    /** For each bind variable of the block `text` whether `gives` tells for sure that the block gives it a value. */
    static boolean[] surelyGiven(String text) {
        Gives[] gives = gives(text);
        boolean[] given = new boolean[gives.length];
        for (int i = 0; i < given.length; i++) {
            given[i] = gives[i] == Gives.SURELY;
        }
        return given;
    }

    /** How many of the appearances of the place-holder `name`, of `names`, the block or CALL `text` of `boundDynamic` gives, or may give, a value. */
    static int mayBeGiven(String text, List<String> names, String name) {
        Gives[] gives = gives(text);
        int count = 0;
        for (int i = 0; i < gives.length && i < names.size(); i++) {
            count += names.get(i).equals(name) && gives[i] != Gives.NOT ? 1 : 0;
        }
        return count;
    }

    /** `given_values`: whether the block or CALL `text` may give each of its bind variables a value (`gives`). */
    static boolean[] givenValues(String text) {
        Gives[] gives = gives(text);
        boolean[] given = new boolean[gives.length];
        for (int i = 0; i < given.length; i++) {
            given[i] = gives[i] != Gives.NOT;
        }
        return given;
    }

    /**
     * `gives` of to_database.rs: for each bind variable of the block or CALL `text`, in the order of its first place, whether
     * it may give it a value: followed (after its indicator and a subscript) by `:=`, after INTO or OUT, or an argument of a call of
     * no function of SQL or UTL_RAW which only reads. Kept equal to the Rust one by `binds_a_block_may_give_values_in_java_guid_edb24807`
     * (tests/sql.rs).
     */
    private static Gives[] gives(String text) {
        return gives(text, new java.util.HashMap<>());
    }

    /** A place of a bind variable in a block: what it gives (`gives`), and whether the block reads the variable there, as USING IN OUT too. */
    private record Use(Gives gives, boolean reads) {
    }

    /**
     * How a block uses a host table (T0656), which Oracle takes for IN OUT if the block reads one of its elements anywhere, and for OUT if it
     * only gives them values (Oracle Database Free 23.26.4): READ, GIVEN, or ARGUMENT where only the parameter of a call would tell.
     */
    enum TableUse {
        READ, GIVEN, ARGUMENT
    }

    /** `TableUse` of the host table of the bind variable `k` (from 1), by its places `uses` (`gives`). */
    private static TableUse tableUse(java.util.Map<String, List<Use>> uses, int k) {
        return tableUse(uses, String.valueOf(k));
    }

    /** `only_given`: whether the block `text` only gives the elements of its host table `name` values, by :=, INTO or OUT, in each place. */
    static boolean onlyGiven(String text, String name) {
        java.util.Map<String, List<Use>> uses = new java.util.HashMap<>();
        gives(text, uses);
        return tableUse(uses, upper(name.startsWith(":") ? name.substring(1) : name)) == TableUse.GIVEN;
    }

    private static TableUse tableUse(java.util.Map<String, List<Use>> uses, String k) {
        List<Use> of = uses.getOrDefault(k, List.of());
        // A method, :k.COUNT, needs the elements too.
        if (of.isEmpty() || of.stream().anyMatch(Use::reads) || uses.keySet().stream().anyMatch(name -> name.startsWith(k + "."))) {
            return TableUse.READ;
        }
        return of.stream().allMatch(u -> u.gives == Gives.SURELY) ? TableUse.GIVEN : TableUse.ARGUMENT;
    }

    /** `gives`, with each place of each bind variable, by its name, into `uses`, in the order of the text. */
    private static Gives[] gives(String text, java.util.Map<String, List<Use>> uses) {
        int[] cs = text.codePoints().toArray();
        List<Token> tokens = new ArrayList<>();
        int i = 0;
        while (i < cs.length) {
            int c = cs[i];
            if (Character.isWhitespace(c)) {
                i += 1;
            } else if (c == '\'' || c == '"') {
                i = quoteEnd(cs, i);
                tokens.add(new Token(c == '"' ? "Quoted" : "Text", null, false));
            } else if (c == '.' && i + 1 < cs.length && cs[i + 1] == '.') {
                // The range of a loop, which joins no name.
                tokens.add(new Token("Other", null, false));
                i += 2;
            } else if (c == '.' || c == '@') {
                tokens.add(new Token("Joint", null, false));
                i += 1;
            } else if (c == '-' && i + 1 < cs.length && cs[i + 1] == '-') {
                while (i < cs.length && cs[i] != '\n') {
                    i += 1;
                }
            } else if (c == '/' && i + 1 < cs.length && cs[i + 1] == '*') {
                i += 2;
                while (i < cs.length && !(cs[i] == '*' && i + 1 < cs.length && cs[i + 1] == '/')) {
                    i += 1;
                }
                i += 2;
            } else if (c == ':' && i + 1 < cs.length && cs[i + 1] == '=') {
                tokens.add(new Token("Assign", null, false));
                i += 2;
            } else if (c == ':' && i + 1 < cs.length && isNameChar(cs[i + 1]) && cs[i + 1] != '-') {
                int n = tokens.size();
                // After another one, with a blank or none, or after INDICATOR after one, it is its indicator.
                boolean indicator = (n > 0 && tokens.get(n - 1).is.equals("Bind") && !tokens.get(n - 1).indicator)
                        || (n >= 2 && tokens.get(n - 1).is.equals("Word") && tokens.get(n - 1).name.equals("INDICATOR") && tokens.get(n - 2).is.equals("Bind"));
                int end = name(cs, i + 1);
                tokens.add(new Token("Bind", new String(cs, i + 1, end - i - 1).toUpperCase(java.util.Locale.ROOT), indicator));
                i = end;
            } else if (c == '(' || c == ')' || c == ';') {
                tokens.add(new Token(c == '(' ? "Open" : c == ')' ? "Close" : "End", null, false));
                i += 1;
            } else if (isNameChar(c) && c != '-') {
                int end = i;
                while (end < cs.length && (isNameChar(cs[end]) || cs[end] == '.')) {
                    end += 1;
                }
                // A hyphen at the end is the sign in `1-(:A)`, which is no call.
                while (cs[end - 1] == '-') {
                    end -= 1;
                }
                tokens.add(new Token("Word", new String(cs, i, end - i).toUpperCase(java.util.Locale.ROOT), false));
                i = end;
            } else {
                tokens.add(new Token("Other", null, false));
                i += 1;
            }
        }
        List<String> names = new ArrayList<>();
        List<Gives> given = new ArrayList<>();
        java.util.ArrayDeque<Boolean> calls = new java.util.ArrayDeque<>();
        boolean into = false;
        int intoDepth = 0;
        // In a statement of SQL or a query, how many parentheses are open around it, else -1: a function which SQL calls has no OUT parameter
        // (ORA-06572, Database Error Messages 19), so that only INTO gives a value there. But the text does not tell a function from a
        // collection of PL/SQL, whose index PL/SQL works out before (measured): a call in the parentheses of another name, ARR(F(:A)), counts as one
        // of PL/SQL.
        int sql = -1;
        // For each open parenthesis, whether it can be a call or the index of a collection.
        List<Boolean> holds = new ArrayList<>();
        for (int p = 0; p < tokens.size(); p++) {
            Token t = tokens.get(p);
            if (sql < 0 && beginsSql(tokens, p)) {
                sql = calls.size();
            }
            if (p > 0 && word(tokens, p).equals("SELECT") && tokens.get(p - 1).is.equals("Open")) {
                // The parentheses of a query are neither a call nor an index.
                calls.poll();
                calls.push(false);
                holds.set(holds.size() - 1, false);
            }
            switch (t.is) {
                case "Open" -> {
                    Token before = p > 0 ? tokens.get(p - 1) : null;
                    // The last piece of a name of more pieces is that of no function of SQL.
                    boolean joined = p > 0 && isPiece(tokens, p - 1);
                    boolean using = word(tokens, p - 1).equals("USING") && !joined;
                    calls.push(before != null && (before.is.equals("Quoted") || using && !isUsing(tokens, p - 1)
                            || before.is.equals("Word") && !using && (joined || !NO_CALL.contains(before.name) && !READ_ONLY.contains(before.name))));
                    holds.add(calls.peek() || before != null && (before.is.equals("Close") || before.is.equals("Bind")));
                }
                case "Close" -> {
                    calls.poll();
                    if (!holds.isEmpty()) {
                        holds.remove(holds.size() - 1);
                    }
                    if (calls.size() < sql) {
                        sql = -1;
                    }
                }
                case "End" -> {
                    into = false;
                    sql = -1;
                }
                case "Word" -> {
                    if (t.name.equals("INTO")) {
                        into = true;
                        intoDepth = calls.size();
                    } else if (END_INTO.contains(t.name)) {
                        into = false;
                    } else if (t.name.equals("LIMIT") && p > 0 && !tokens.get(p - 1).is.equals("Other") && !tokens.get(p - 1).is.equals("Text")
                            && !(tokens.get(p - 1).is.equals("Word") && tokens.get(p - 1).name.equals("INTO"))) {
                        // LIMIT of FETCH ... BULK COLLECT INTO (PL/SQL Language Reference 19, "FETCH Statement"), whose number the block reads. It is no
                        // reserved word, so a target can have the name, after INTO or a comma (T0686).
                        into = false;
                    }
                }
                case "Bind" -> {
                    if (t.indicator) {
                        break;
                    }
                    int q = p + 1;
                    if (q < tokens.size() && tokens.get(q).is.equals("Bind") && tokens.get(q).indicator) {
                        q += 1;
                    } else if (q + 1 < tokens.size() && tokens.get(q).is.equals("Word") && tokens.get(q).name.equals("INDICATOR") && tokens.get(q + 1).is.equals("Bind")) {
                        q += 2;
                    }
                    if (q < tokens.size() && tokens.get(q).is.equals("Open")) {
                        int depth = 0;
                        while (q < tokens.size()) {
                            Token u = tokens.get(q);
                            q += 1;
                            if (u.is.equals("Open")) {
                                depth += 1;
                            } else if (u.is.equals("Close")) {
                                if (depth == 1) {
                                    break;
                                }
                                depth -= 1;
                            }
                        }
                    }
                    boolean out = p > 0 && tokens.get(p - 1).is.equals("Word") && tokens.get(p - 1).name.equals("OUT");
                    boolean surely = (q < tokens.size() && tokens.get(q).is.equals("Assign")) || into || out;
                    boolean inPlsql = sql < 0 || holds.size() > sql && holds.subList(sql, holds.size() - 1).contains(true);
                    Gives gets = surely ? Gives.SURELY : inPlsql && Boolean.TRUE.equals(calls.peek()) ? Gives.PERHAPS : Gives.NOT;
                    // In the subscript of a variable of INTO, INTO :1(:2(1)), it is read.
                    boolean subscript = into && calls.size() > intoDepth;
                    boolean inOut = out && p > 1 && tokens.get(p - 2).is.equals("Word") && tokens.get(p - 2).name.equals("IN");
                    uses.computeIfAbsent(t.name, name -> new ArrayList<>()).add(new Use(gets, gets == Gives.NOT || inOut || subscript));
                    int at = names.indexOf(t.name);
                    if (at >= 0) {
                        given.set(at, given.get(at).compareTo(gets) >= 0 ? given.get(at) : gets);
                    } else {
                        names.add(t.name);
                        given.add(gets);
                    }
                }
                default -> {
                }
            }
        }
        return given.toArray(new Gives[0]);
    }

    /**
     * `for_rows`: how the rows of a cursor are fetched: one at a time; and DATE and RAW as texts which the database makes, with the
     * NLS formats of the session, as for a character host variable (Pro*COBOL Programmer's Guide 10.2, 4-36; 23, 4.12, 4.13.5),
     * LONG RAW as a LONG. JDBC has no way to tell that without the driver's defineColumnType, which needs the columns of the query,
     * which getMetaData describes before it is executed. The driver does not take it for TIMESTAMP and INTERVAL, which it formats
     * itself, nor for BLOB: `row` refuses those; nor for BINARY_FLOAT and BINARY_DOUBLE, which getString gives as 1.5 where
     * oracle.rs has 1.5E+000 (measured with ojdbc11 23.26.4, T0344): `convertedCell` converts those. With `raw` the columns of the
     * query are those of the wrapped one which `raw.at` tells, and those which come as bytes are not defined.
     */
    private static void forRows(PreparedStatement statement, List<Boolean> nationals, List<Boolean> raws, Raw raw) throws SQLException, Failed {
        statement.setFetchSize(1);
        ResultSetMetaData m = statement.getMetaData();
        int n = raw != null ? raw.at().length : m == null ? 0 : m.getColumnCount();
        for (int k = 1; k <= n; k++) {
            if (raw != null && raw.pieces()[k - 1] != 0) {
                continue;
            }
            int i = raw == null ? k : raw.at()[k - 1];
            String type = m.getColumnTypeName(i);
            boolean national = k - 1 < nationals.size() && Boolean.TRUE.equals(nationals.get(k - 1));
            boolean rawInto = k - 1 < raws.size() && Boolean.TRUE.equals(raws.get(k - 1));
            if (rawInto && (type.equals("RAW") || type.equals("LONG RAW"))) {
                // Into a RAW host variable: as it is, its bytes (`row`), as `oracle::column_define` (Table 4-9 on 4-31).
                continue;
            }
            if (national && (CHAR_DATA_DEFINED.contains(type) || type.equals("DATE") || type.equals("RAW"))) {
                // Into PIC N: in the national character set, as `oracle::national_define` (Pro*COBOL Developer's Guide 26, 14.8.5). The
                // size is in characters, those of a text bind (`TEXT_BIND`): getPrecision gives the characters of a column of CHAR
                // semantics, which a character beyond U+FFFF takes two of in UTF-16, so it would cut it where oracle.rs, which takes
                // the size in bytes, does not.
                oracle(statement, "defineColumnType", new Class<?>[] {int.class, int.class, int.class, short.class}, i, Types.NVARCHAR, type.equals("VARCHAR2") || type.equals("CHAR") ? TEXT_BIND : 4000, (short) 2);
            } else if (type.equals("DATE") || type.equals("RAW")) {
                oracle(statement, "defineColumnType", new Class<?>[] {int.class, int.class, int.class}, i, Types.VARCHAR, 4000);
            } else if (type.equals("LONG RAW")) {
                oracle(statement, "defineColumnType", new Class<?>[] {int.class, int.class}, i, Types.LONGVARCHAR);
            }
        }
    }

    /**
     * The connections to a database of the character set of NLS_LANG whose bytes the JDBC driver converts (not in `DRIVER_KEEPS`, so
     * JA16SJIS): the server gives the stored bytes of their CHAR and VARCHAR2 columns (`Raw`), which no way of the driver gives
     * (T0334, docs/evidence/sql.md#jdbc-stored-bytes-ja16sjis).
     */
    private static final Map<Connection, Boolean> RAW_ROUTE = new java.util.WeakHashMap<>();

    /** Whether `c` is a connection of `RAW_ROUTE`. */
    private static boolean rawRouted(Connection c) {
        synchronized (RAW_ROUTE) {
            return c != null && RAW_ROUTE.containsKey(c);
        }
    }

    /**
     * Why Java refuses `what`, a text which the JDBC driver gives only as characters at a connection of `RAW_ROUTE` (JA16SJIS), and
     * which no wrap of the runtime gives as bytes, `why`: the server converts it to UTF-8 for the driver, which drops a first byte
     * of JA16SJIS at the end of a text (Database Globalization Support Guide 19, Table 7-6, GUID-B53EF51C; measured, X'4182' comes
     * as A), and gives a character of two codes as the one character, so that the bytes which the database has are not known, which
     * Pro*COBOL gets where NLS_LANG has the set of the database (GUID-372A5104). Not refused where they could have been dropped
     * without a sign (T0353).
     */
    static String charsOnly(String what, String why) {
        return "not supported in Java: " + what + ", at a database of the character set of NLS_LANG whose bytes the JDBC driver converts (JA16SJIS):"
                + " the driver gives it only as characters, from which the server has dropped a first byte of a code at the end of the text"
                + " (Database Globalization Support Guide 19, GUID-B53EF51C), so that the bytes of the database are not known, and " + why;
    }

    /** The most bytes which UTL_RAW.CAST_TO_RAW gives in SQL: a RAW has at most 2000 (ORA-06502 above, measured in T0334). */
    private static final int RAW_MOST = 2000;

    /** The bytes of the widest character of JA16SJIS, the set of a connection of `RAW_ROUTE` and of its client. */
    static final int RAW_ROUTE_WIDEST = 2;

    /** The bytes of an element of a host table of texts in a block at a connection of `RAW_ROUTE`, as oracle.rs binds one which needs no more (`TABLE_TEXT`). */
    static final int TEXT_TABLE = TABLE_TEXT * RAW_ROUTE_WIDEST;

    /**
     * The most hexadecimal characters of an element of "TextTable" (`wrapped`): of a VARCHAR2 of PL/SQL, of at most 32767 bytes (PL/SQL
     * Language Reference 19, "VARCHAR2 Data Type"), two for each byte, so 16383 bytes of a text; the others go in a second table (T0569).
     */
    static final int TABLE_HEX_MOST = 32766;

    /**
     * The hexadecimal characters of the bytes of each element of the host table `b` of a block (`wrapped`, "TextTable"), null for NULL:
     * those of its host variable (`Bound.sent`), or for a text without them, as one of ASCII, its characters in `set`, the bytes which
     * OCI sends for them where NLS_LANG has that set (GUID-372A5104). First those of the first 16383 bytes (`TABLE_HEX_MOST`) of each,
     * then those of as many bytes after them and of the byte 32767, null where there are none; `Jdbc.tableSizes` refused more than 32767. Such a text was read from bytes of `set` (CobolSql `chars`), so that it has its characters; one which it has
     * not is an internal error.
     */
    static String[][] tableHex(Bound b, int place, String set) {
        String[] out = new String[b.elements.size()];
        String[] rest = new String[out.length];
        String[] last = new String[out.length];
        for (int j = 0; j < out.length; j++) {
            String value = b.elements.get(j);
            if (value == null) {
                continue;
            }
            // An element of a RAW has its hexadecimal characters already.
            byte[] bytes = b.kind.equals("Raw") ? java.util.HexFormat.of().parseHex(value) : b.sent == null ? null : b.sent.get(j);
            if (bytes == null) {
                try {
                    bytes = CobolSql.Charset.of(set).encode(value);
                } catch (CobolDescription.Why w) {
                    // Not reached: an element without the bytes of its host variable is a text read from bytes of `set`.
                    throw new IllegalStateException("internal error: the element " + (j + 1) + " of the host table of the bind variable " + place
                            + " has a character which " + set + " does not have (" + w.getMessage() + ")", w);
                }
            }
            String hex = java.util.HexFormat.of().withUpperCase().formatHex(bytes);
            out[j] = hex.substring(0, Math.min(hex.length(), TABLE_HEX_MOST));
            rest[j] = hex.length() > TABLE_HEX_MOST ? hex.substring(TABLE_HEX_MOST, Math.min(hex.length(), 2 * TABLE_HEX_MOST)) : null;
            last[j] = hex.length() > 2 * TABLE_HEX_MOST ? hex.substring(2 * TABLE_HEX_MOST) : null;
        }
        return new String[][] {out, rest, last};
    }

    /** The bytes which one DUMP takes: its text, three characters a byte, stays below the 3996 at which Oracle cuts it (T0334). */
    private static final int DUMP_PIECE = 1000;

    /**
     * The pieces of DUMP of each text of RETURNING (`returnedRaw`): 33 of 1000 bytes, for the 32767 bytes of a VARCHAR2 with
     * MAX_STRING_SIZE = EXTENDED, the longest text which TO_CHAR gives in SQL (SQL Language Reference 19, Data Types, VARCHAR2); a
     * longer one fails at the database. So each text fits, and nothing is refused after the statement ran (`dumpedBytes`).
     */
    static final int RETURNED_PIECES = 33;

    /**
     * The text of INSERT, UPDATE or DELETE with `RETURNING e1, ..., en INTO :b+1, ..., :b+n`, as `returning` gets it after the `b`
     * bind variables of the statement, with each expression `ei` of a text of INTO (`Returning.isText`) returned as the pieces of
     * `DUMP(TO_CHAR(ei), 16, start, 1000)` of `RETURNED_PIECES`, and the marks of INTO one for each, at a connection of `RAW_ROUTE`.
     * The returning_clause takes expressions (SQL Language Reference 19, INSERT, DELETE, UPDATE, returning_clause); TO_CHAR gives a
     * text of the database character set, as Oracle converts any value for a character host variable (CHAR data stays as it is, a
     * NUMBER or DATE as with the NLS formats of the session, national data into the set of the database), and DUMP gives its bytes
     * as the database has them (SQL Language Reference 19, DUMP, GUID-A05793C9), where the driver would give only characters, from
     * which a first byte of JA16SJIS at the end has gone (GUID-B53EF51C). The expressions are read without comments
     * (`withoutComments`), split at the commas outside parentheses and quotes (`CobolSql.wordsAt`); where they are not as many as
     * INTO has, it is refused.
     */
    static String returnedRaw(String text, int binds, List<Returning> into) throws Failed {
        StringBuilder marks = new StringBuilder(" INTO ");
        for (int j = 0; j < into.size(); j++) {
            marks.append(j == 0 ? "" : ", ").append(':').append(binds + j + 1);
        }
        if (!text.endsWith(marks.toString())) {
            throw new IllegalStateException("internal error: the text of RETURNING does not end with" + marks + " (CobolDatabase.returnedRaw)");
        }
        String head = withoutComments(text.substring(0, text.length() - marks.length()));
        CobolDescription.Pair<List<CobolSql.WordAt>, List<Integer>> all = CobolSql.wordsAt(head);
        int from = -1;
        for (CobolSql.WordAt w : all.first) {
            if (w.word().equals("RETURNING") || w.word().equals("RETURN")) {
                from = w.end();
            }
        }
        List<String> expressions = new ArrayList<>();
        if (from >= 0) {
            int start = from;
            for (int comma : all.second) {
                if (comma > from) {
                    expressions.add(head.substring(start, comma).strip());
                    start = comma + 1;
                }
            }
            expressions.add(head.substring(start).strip());
        }
        if (from < 0 || expressions.size() != into.size() || expressions.contains("")) {
            throw Failed.refused("not supported in Java: RETURNING whose expressions the runtime does not read as " + into.size() + ", as many as INTO has,"
                    + " at a database of the character set of NLS_LANG whose bytes the JDBC driver converts, where it gets each text as the bytes"
                    + " which DUMP gives of its expression (T0353)");
        }
        StringBuilder out = new StringBuilder(text.substring(0, from));
        StringBuilder in = new StringBuilder(" INTO ");
        int mark = binds + 1;
        for (int j = 0; j < into.size(); j++) {
            String e = expressions.get(j);
            String sep = j == 0 ? " " : ", ";
            if (into.get(j).isText()) {
                for (int p = 0; p < RETURNED_PIECES; p++) {
                    out.append(p == 0 ? sep : ", ").append("DUMP(TO_CHAR(").append(e).append("), 16, ").append(p * DUMP_PIECE + 1).append(", ").append(DUMP_PIECE).append(')');
                    in.append(mark == binds + 1 ? "" : ", ").append(':').append(mark++);
                }
            } else {
                out.append(sep).append(e);
                in.append(mark == binds + 1 ? "" : ", ").append(':').append(mark++);
            }
        }
        return out.append(in).toString();
    }

    /**
     * `text` as an expression of PL/SQL: a literal, or for a longer one, as a literal has at most 32767 bytes (PL/SQL Language Reference
     * 19, "Literals", Table C-1), a CLOB of several, which OPEN FOR takes too ("OPEN FOR Statement", dynamic_string).
     */
    static String literals(String text) {
        final int most = 8000;
        if (text.length() <= most) {
            return "'" + text.replace("'", "''") + "'";
        }
        StringBuilder out = new StringBuilder();
        for (int at = 0; at < text.length(); ) {
            int end = Math.min(at + most, text.length());
            if (end < text.length() && Character.isHighSurrogate(text.charAt(end - 1))) {
                end--;
            }
            out.append(at == 0 ? "" : " || ").append("TO_CLOB('").append(text.substring(at, end).replace("'", "''")).append("')");
            at = end;
        }
        return out.toString();
    }

    /** The name of the WITH which wraps a query (`raw`). */
    private static final String RAW_QUERY = "COBALTITE_RAW";

    /**
     * How a query was wrapped so that the server gives the bytes of its CHAR data (`raw`): the text which is prepared; for each column
     * of the query, from 0, the column of the rows where it starts, from 1, and how it comes: 0 as it is, -1 as a RAW of
     * UTL_RAW.CAST_TO_RAW, n > 0 as n texts of DUMP of 1000 bytes each.
     */
    record Raw(String text, int[] at, int[] pieces) {
    }

    /**
     * The query `text` wrapped so that each CHAR and VARCHAR2 column comes as the bytes which the database has, at a connection of
     * `RAW_ROUTE`; null at another one, or where no column is CHAR data which goes into characters (not a PIC N host variable, which
     * gets national characters, nor a locator). The text becomes
     * `WITH COBALTITE_RAW (C1, ..., Cn) AS (text) SELECT ... FROM COBALTITE_RAW [for_update_clause]`, whose column aliases name the
     * columns of the query (SQL Language Reference 19, SELECT, subquery_factoring_clause, GUID-CFA006CA), each CHAR and VARCHAR2 as
     * UTL_RAW.CAST_TO_RAW(Ci), which gives the data "not modified in any way" (PL/SQL Packages and Types Reference 19, UTL_RAW,
     * GUID-E837A246), or, where it can have more than the 2000 bytes of a RAW, as DUMP(Ci, 16, start, 1000) for each 1000 bytes
     * (SQL Language Reference 19, DUMP, GUID-A05793C9). The bind variables stay those of the text, in its order. The
     * for_update_clause follows the outer query, as Oracle refuses it inside (ORA-00907), with its OF as `forUpdate` makes it.
     * Comments stay in the text; the words are read without them (`withoutComments`). The rows come in the order of the query: the outer query has no join, set
     * operation or ORDER BY of its own; measured with Oracle AI Database Free 23.26.4 (T0334), which the SQL Language Reference
     * does not promise in words. LONG columns stay as they are (CAST_TO_RAW takes no LONG).
     *
     * With `longBind` (T0623) the statement has a bind of more than 4000 bytes, which the driver does not know when it describes the
     * query: where a bind variable is before the last FROM outside parentheses, in the columns, each VARCHAR2 is taken as one of 32767
     * bytes, but no more than Oracle has columns for (`MOST_COLUMNS`). A longer value of another query is refused (`dumpedBytes`).
     */
    private static Raw raw(Connection c, String text, List<Boolean> nationals, List<Boolean> locators, boolean longBind) throws SQLException, Failed {
        synchronized (RAW_ROUTE) {
            if (!RAW_ROUTE.containsKey(c)) {
                return null;
            }
        }
        int n;
        String[] types;
        long[] precisions;
        try (PreparedStatement described = c.prepareStatement(forDriver(text))) {
            ResultSetMetaData m = described.getMetaData();
            n = m == null ? 0 : m.getColumnCount();
            types = new String[n];
            precisions = new long[n];
            for (int k = 0; k < n; k++) {
                types[k] = m.getColumnTypeName(k + 1);
                precisions[k] = m.getPrecision(k + 1);
            }
        }
        // The words outside quotes, parentheses and comments, at their places in the text (`withoutComments`).
        String masked = withoutComments(text);
        List<CobolSql.WordAt> words = CobolSql.wordsAt(masked).first;
        boolean longer = longBind && n * RETURNED_PIECES <= MOST_COLUMNS && bindBeforeFrom(masked, words);
        int[] pieces = new int[n];
        boolean any = false;
        for (int k = 0; k < n; k++) {
            boolean national = k < nationals.size() && Boolean.TRUE.equals(nationals.get(k));
            boolean locator = k < locators.size() && Boolean.TRUE.equals(locators.get(k));
            if (CHAR_DATA_DEFINED.contains(types[k]) && !national && !locator) {
                long most = longer && !types[k].equals("CHAR") ? 32767 : rawMost(types[k], precisions[k]);
                pieces[k] = most <= RAW_MOST ? -1 : (int) ((most + DUMP_PIECE - 1) / DUMP_PIECE);
                any = true;
            }
        }
        if (!any) {
            return null;
        }
        if (words.size() > 1 && words.get(0).word().equals("WITH") && (words.get(1).word().equals("FUNCTION") || words.get(1).word().equals("PROCEDURE"))) {
            throw Failed.refused("not supported in Java: a query with functions or procedures of its WITH, at a database of the character set of NLS_LANG"
                    + " whose bytes the JDBC driver converts: the bytes of its CHAR data come only from the server, by a WITH around the query,"
                    + " in which Oracle takes no plsql_declarations (SQL Language Reference 19, SELECT, GUID-CFA006CA)");
        }
        int forAt = -1;
        for (int w = 0; w + 1 < words.size(); w++) {
            if (words.get(w).word().equals("FOR") && words.get(w + 1).word().equals("UPDATE")) {
                forAt = w;
            }
        }
        ForUpdate lock = forAt < 0 ? new ForUpdate(text, "", 0) : forUpdate(text, masked, words, forAt);
        StringBuilder sent = new StringBuilder("WITH ").append(RAW_QUERY).append(" (");
        for (int k = 0; k < n; k++) {
            sent.append(k == 0 ? "" : ", ").append('C').append(k + 1);
        }
        for (int k = 0; k < lock.extra(); k++) {
            sent.append(", K").append(k + 1);
        }
        // The parenthesis on a line of its own, after a comment with -- at the end of the query.
        sent.append(") AS (").append(lock.query().stripTrailing()).append("\n) SELECT ");
        int[] at = new int[n];
        int column = 1;
        for (int k = 0; k < n; k++) {
            at[k] = column;
            String name = "C" + (k + 1);
            String sep = k == 0 ? "" : ", ";
            if (pieces[k] < 0) {
                sent.append(sep).append("UTL_RAW.CAST_TO_RAW(").append(name).append(')');
                column += 1;
            } else if (pieces[k] > 0) {
                for (int j = 0; j < pieces[k]; j++) {
                    sent.append(j == 0 ? sep : ", ").append("DUMP(").append(name).append(", 16, ").append(j * DUMP_PIECE + 1).append(", ").append(DUMP_PIECE).append(')');
                }
                column += pieces[k];
            } else {
                sent.append(sep).append(name);
                column += 1;
            }
        }
        sent.append(" FROM ").append(RAW_QUERY);
        if (!lock.clause().isEmpty()) {
            sent.append(' ').append(lock.clause());
        }
        return new Raw(sent.toString(), at, pieces);
    }

    /**
     * The most bytes which a CHAR or VARCHAR2 column of the precision `p` can have: a character has at most 4 bytes in any character
     * set of a database (AL32UTF8, Database Globalization Support Guide 19, "Unicode Encodings"), a CHAR at most 2000 bytes, a
     * VARCHAR2 4000, or 32767 with MAX_STRING_SIZE = EXTENDED (SQL Language Reference 19, "Data Types", CHAR and VARCHAR2). The driver gives the
     * precision in characters for a column of CHAR semantics, so the bytes are not known from it alone; 0 where it does not tell.
     */
    private static long rawMost(String type, long p) {
        if (p <= 0) {
            // Not told: as many as the type can have, 32767 for a VARCHAR2 with MAX_STRING_SIZE = EXTENDED.
            return type.equals("CHAR") ? 2000 : 32767;
        }
        long most = type.equals("CHAR") ? 2000 : p > 4000 ? 32767 : 4000;
        return Math.min(p * 4, most);
    }

    /** The most columns of a query (ORA-01792, "maximum number of columns in a table or view is 1000"). */
    private static final int MOST_COLUMNS = 1000;

    /** Whether the query `masked`, without comments, has a bind variable (a colon before a digit, `bound`) before its last FROM of `words`, or anywhere without one. */
    private static boolean bindBeforeFrom(String masked, List<CobolSql.WordAt> words) {
        int end = masked.length();
        for (CobolSql.WordAt w : words) {
            if (w.word().equals("FROM")) {
                end = w.start();
            }
        }
        for (int i = 0; i + 1 < end; i++) {
            if (masked.charAt(i) == ':' && Character.isDigit(masked.charAt(i + 1))) {
                return true;
            }
        }
        return false;
    }

    /** How `forUpdate` moves a for_update_clause: the query to wrap, the clause of the outer query, and the columns added to the query (none). */
    private record ForUpdate(String query, String clause, int extra) {
    }

    /**
     * The for_update_clause of the query `text` from its word `forAt` (FOR), moved after the outer query of `raw`, where only the
     * columns of the WITH can be named (ORA-00904 for those of the tables, measured in T0337). The columns of OF tell only which
     * tables have their rows locked ("Use the OF ... column clause to lock the select rows only for a particular table or view in a
     * join", SQL Language Reference 19, SELECT, for_update_clause, GUID-CFA006CA), so of a query of one table OF is left away: FOR
     * UPDATE of the WITH locks the rows of that table (`raw-forupdate`, `raw-cursor`). A query of more than one table is refused:
     * which rows FOR UPDATE of a WITH of a join locks is not measured to be those which the query itself locks. `masked` is the text
     * with its comments as blanks (`withoutComments`), of which `words` are.
     */
    private static ForUpdate forUpdate(String text, String masked, List<CobolSql.WordAt> words, int forAt) throws Failed {
        int from = words.get(forAt).start();
        String query = text.substring(0, from);
        if (CobolSql.ofOneTable(masked.substring(0, from)) != null) {
            throw Failed.refused("not supported in Java: FOR UPDATE of a query of more than one table, at a database of the character set of NLS_LANG"
                    + " whose bytes the JDBC driver converts: the bytes of its CHAR data come only from the server, by a WITH around the query,"
                    + " and which rows FOR UPDATE of a WITH of a join locks is not known to be those which the query locks (SQL Language Reference 19,"
                    + " SELECT, for_update_clause, GUID-CFA006CA; T0337)");
        }
        if (forAt + 2 >= words.size() || !words.get(forAt + 2).word().equals("OF")) {
            return new ForUpdate(query, text.substring(from).strip(), 0);
        }
        String rest = "";
        for (int w = forAt + 3; w < words.size(); w++) {
            String word = words.get(w).word();
            if (word.equals("NOWAIT") || word.equals("WAIT") || word.equals("SKIP")) {
                rest = " " + text.substring(words.get(w).start()).strip();
                break;
            }
        }
        return new ForUpdate(query, "FOR UPDATE" + rest, 0);
    }

    /**
     * The text with each comment outside quotes, `--` to the end of the line and `/* ... * /`, as blanks of the same length, so that
     * the words of `CobolSql.wordsAt` are found at their places in the text, which keeps its comments and hints.
     */
    private static String withoutComments(String text) {
        StringBuilder out = new StringBuilder(text);
        char quote = 0;
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (quote != 0) {
                if (c == quote) {
                    quote = 0;
                }
            } else if (c == '\'' || c == '"') {
                quote = c;
            } else if (c == '-' && text.startsWith("--", i)) {
                for (; i < text.length() && text.charAt(i) != '\n'; i++) {
                    out.setCharAt(i, ' ');
                }
            } else if (c == '/' && text.startsWith("/*", i)) {
                int end = text.indexOf("*/", i + 2);
                end = end < 0 ? text.length() : end + 2;
                for (; i < end; i++) {
                    out.setCharAt(i, text.charAt(i) == '\n' ? '\n' : ' ');
                }
                i--;
            }
        }
        return out.toString();
    }

    /**
     * A cell of CHAR data which `raw` wrapped, from the column `at` of the rows: the bytes of a RAW of CAST_TO_RAW (`pieces` -1), or
     * those of the texts of DUMP, `Typ=1 Len=3000: 78,79,...` with hexadecimal bytes, of which the first tells the length; NULL for
     * the text NULL of DUMP, and a piece which starts after the end is null (measured in T0334). The bytes go on the path of those
     * of a connection which keeps them (`Value.chars`).
     */
    private static CobolDescription.Cell rawCell(ResultSet rows, int at, int pieces) throws SQLException, Failed {
        if (pieces < 0) {
            byte[] b = rows.getBytes(at);
            return b == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(CobolDescription.Value.chars(b));
        }
        byte[] b = dumpedBytes(rows, at, pieces, false);
        return b == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(CobolDescription.Value.chars(b));
    }

    /**
     * The bytes of the texts of DUMP in `pieces` columns of the rows from `at`, `Typ=1 Len=3000: 78,79,...` with hexadecimal bytes, of
     * which the first tells the length; null for the text NULL of DUMP, and a piece which starts after the end is null (measured in
     * T0334). `returning`: the pieces of RETURNING (`returnedRaw`), which take any text, so that a longer one is an internal error;
     * else the columns of a query (`rawCell`), where such a text is refused.
     */
    static byte[] dumpedBytes(ResultSet rows, int at, int pieces, boolean returning) throws SQLException, Failed {
        java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
        long length = -1;
        for (int j = 0; j < pieces; j++) {
            String d = rows.getString(at + j);
            if (d == null) {
                break;
            }
            if (d.equals("NULL") && j == 0) {
                return null;
            }
            java.util.regex.Matcher m = java.util.regex.Pattern.compile("^Typ=\\d+ Len=(\\d+): ([0-9a-f]{1,2}(?:,[0-9a-f]{1,2})*)$").matcher(d);
            if (!m.matches()) {
                throw new IllegalStateException("internal error: DUMP gave " + d + " for the column " + at + " (CobolDatabase.dumpedBytes)");
            }
            length = Long.parseLong(m.group(1));
            for (String x : m.group(2).split(",")) {
                out.write(Integer.parseInt(x, 16));
            }
        }
        if (out.size() != length && returning) {
            throw new IllegalStateException("internal error: RETURNING gave a text of " + length + " bytes, more than the " + out.size()
                    + " which its pieces of DUMP take (CobolDatabase.dumpedBytes)");
        }
        if (out.size() != length) {
            throw Failed.refused("not supported in Java: a text of " + length + " bytes, more than the " + out.size() + " which the pieces of DUMP took,"
                    + " as the JDBC driver did not tell how long the column can be (getPrecision), at a database of the character set of NLS_LANG"
                    + " whose bytes it converts, so that the bytes come only from the server (T0337)");
        }
        return out.toByteArray();
    }

    /**
     * A column which oracle.rs defines as a text (`column_define`, `national_define`) but the JDBC driver does not: any of a cursor
     * variable, whose columns it does not define again ("ORA-17028: Cannot do new defines until the current ResultSet is closed",
     * measured with ojdbc11 23.26.4), and BINARY_FLOAT and BINARY_DOUBLE of any query, whose define it ignores (getString gave 1.5
     * for 1.5E+000, T0344). The text which that definition would give, null where it is no such column. A DATE,
     * BINARY_FLOAT or BINARY_DOUBLE goes back to the database as it is (getOracleObject, setOracleObject), which converts it with
     * CAST, as it converts the column for a character host variable: a DATE with the NLS formats of the session (Pro*COBOL
     * Programmer's Guide 10.2, 4-36; 23, 4.12), a BINARY_FLOAT 1.5 as 1.5E+000; into PIC N to an NVARCHAR2, in the national
     * character set (Pro*COBOL Developer's Guide 26, 14.8.5). A RAW or LONG RAW is its bytes as hexadecimal characters, two a byte,
     * in capitals (Programmer's Guide 23, 4.13.5; SQL Language Reference 23, RAWTOHEX), which Java writes itself. The CAST is not
     * written into the log of the database: oracle.rs asks nothing of the kind.
     */
    private static CobolDescription.Cell convertedCell(ResultSet rows, int at, String type, boolean national) throws SQLException, Failed {
        if (type.equals("RAW") || type.equals("LONG RAW")) {
            byte[] b = rows.getBytes(at);
            if (b == null) {
                return CobolDescription.Cell.NULL;
            }
            StringBuilder hex = new StringBuilder(b.length * 2);
            for (byte x : b) {
                hex.append(HEX_DIGITS.charAt((x >> 4) & 0xF)).append(HEX_DIGITS.charAt(x & 0xF));
            }
            String t = hex.toString();
            return CobolDescription.Cell.value(national ? CobolDescription.Value.text(t) : CobolDescription.Value.heldText(t));
        }
        if (!(type.equals("DATE") || type.equals("BINARY_FLOAT") || type.equals("BINARY_DOUBLE"))) {
            return null;
        }
        Object datum;
        Class<?> datumClass;
        try {
            Class<?> of = Class.forName("oracle.jdbc.OracleResultSet");
            datum = of.getMethod("getOracleObject", int.class).invoke(rows.unwrap(of), at);
            datumClass = Class.forName("oracle.sql.Datum");
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof SQLException s) {
                throw s;
            }
            throw Failed.refused("the Oracle JDBC driver failed: " + e.getCause());
        } catch (ReflectiveOperationException e) {
            throw Failed.refused("not supported: this Oracle JDBC driver has no getOracleObject (" + e + ")");
        }
        if (datum == null) {
            return CobolDescription.Cell.NULL;
        }
        Statement of = rows.getStatement();
        if (of == null) {
            throw new IllegalStateException("internal error: the rows have no statement (CobolDatabase.convertedCell)");
        }
        PreparedStatement s = conversion(of.getConnection(), national);
        oracle(s, "setOracleObject", new Class<?>[] {int.class, datumClass}, 1, datum);
        try (ResultSet r = s.executeQuery()) {
            if (!r.next()) {
                throw new IllegalStateException("internal error: SELECT ... FROM DUAL gave no row (CobolDatabase.convertedCell)");
            }
            String t = national ? r.getNString(1) : r.getString(1);
            // CAST of a value which is not NULL is not NULL.
            return CobolDescription.Cell.value(national ? CobolDescription.Value.text(t) : CobolDescription.Value.heldText(t));
        }
    }

    /**
     * The statements of `convertedCell` of each connection, prepared once: `SELECT CAST(:1 AS VARCHAR2(4000)) FROM DUAL`, and with
     * NVARCHAR2(2000) for PIC N, the most characters which an NVARCHAR2 of SQL takes in AL16UTF16 (SQL Language Reference 23,
     * "NVARCHAR2 Data Type"); the texts of a DATE, BINARY_FLOAT or BINARY_DOUBLE are far shorter. They end with their connection.
     */
    private static final Map<Connection, PreparedStatement[]> CONVERSIONS = new java.util.WeakHashMap<>();

    private static PreparedStatement conversion(Connection c, boolean national) throws SQLException {
        synchronized (CONVERSIONS) {
            PreparedStatement[] two = CONVERSIONS.computeIfAbsent(c, k -> new PreparedStatement[2]);
            int k = national ? 1 : 0;
            if (two[k] == null || two[k].isClosed()) {
                two[k] = c.prepareStatement(national ? "SELECT CAST(:1 AS NVARCHAR2(2000)) FROM DUAL" : "SELECT CAST(:1 AS VARCHAR2(4000)) FROM DUAL");
            }
            return two[k];
        }
    }

    private static final String HEX_DIGITS = "0123456789ABCDEF";

    /**
     * `row_cells`: the cells of the row `r` of a statement. The columns of `into` which are locators of LOBs get the LOBs of
     * the row (an empty text, or NULL), which go to `kept` with the handle of the locator of that row, for the caller to keep;
     * a row beyond the handles keeps none (a locator has one handle, as Java refuses host tables of locators). `variable`: the
     * rows of a cursor variable, whose columns are not defined.
     */
    /** The bytes of the hexadecimal characters `h` of a RAW of the column `k`, as `raw_bytes` of oracle.rs. */
    private static byte[] hexBytes(String h, int k) {
        if (h.length() % 2 != 0 || !h.chars().allMatch(c -> Character.digit(c, 16) >= 0)) {
            throw new IllegalStateException("internal error: the RAW of the column " + k + " came as " + h + ", which is not hexadecimal (row)");
        }
        byte[] out = new byte[h.length() / 2];
        for (int j = 0; j < out.length; j++) {
            out[j] = (byte) Integer.parseInt(h.substring(2 * j, 2 * j + 2), 16);
        }
        return out;
    }

    private static List<CobolDescription.Cell> row(ResultSet rows, List<LocatorSlot> into, List<Boolean> nationals, List<Boolean> raws, List<Boolean> hexed, Raw raw, boolean variable, List<LobKeep> kept, int r) throws SQLException, Failed {
        ResultSetMetaData m = rows.getMetaData();
        List<CobolDescription.Cell> out = new ArrayList<>();
        int n = raw == null ? m.getColumnCount() : raw.at().length;
        for (int k = 1; k <= n; k++) {
            // The column k of the query is the column i of the rows, which may be wrapped (`Raw`).
            int i = raw == null ? k : raw.at()[k - 1];
            if (raw != null && raw.pieces()[k - 1] != 0) {
                // `raw` wraps columns of CHAR and VARCHAR2 only.
                out.add(rawCell(rows, i, raw.pieces()[k - 1]).of("VARCHAR2"));
                continue;
            }
            LocatorSlot slot = into != null && k - 1 < into.size() ? into.get(k - 1) : null;
            if (slot != null) {
                Object lob = lobOf(rows, i, slot.kind());
                if (r == 0) {
                    kept.add(new LobKeep(slot.handle(), slot.kind(), lob));
                }
                out.add(lob == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(CobolDescription.Value.text("")));
            } else {
                boolean national = k - 1 < nationals.size() && Boolean.TRUE.equals(nationals.get(k - 1));
                String type = m.getColumnTypeName(i);
                // One which OPEN defined as a text, for an item of a RAW type of a descriptor: the bytes of its hexadecimal characters, as
                // `oracle::row_cells`.
                if (k - 1 < hexed.size() && Boolean.TRUE.equals(hexed.get(k - 1)) && (type.equals("RAW") || type.equals("LONG RAW"))) {
                    String h = rows.getString(i);
                    out.add(h == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(CobolDescription.Value.bytes(hexBytes(h, k))));
                    continue;
                }
                // A RAW or LONG RAW into a RAW host variable, which `forRows` leaves as it is: its bytes, as `oracle::cell`
                // (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31; 23, 4.1.2.15). Of a cursor variable too, which has no defines.
                if (k - 1 < raws.size() && Boolean.TRUE.equals(raws.get(k - 1)) && (type.equals("RAW") || type.equals("LONG RAW"))) {
                    byte[] b = rows.getBytes(i);
                    out.add(b == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(CobolDescription.Value.bytes(b)));
                    continue;
                }
                // A LONG RAW too, which oracle.rs defines as a LONG for characters.
                if (national && (type.equals("CLOB") || type.equals("LONG") || type.equals("LONG RAW"))) {
                    throw Failed.refused(nationalRefused(k));
                }
                // A cursor variable has no defines (`convertedCell`).
                CobolDescription.Cell converted = variable ? convertedCell(rows, i, type, national) : null;
                out.add((converted != null ? converted : cell(rows, m, i, k, national)).of(type));
            }
        }
        return out;
    }

    /** `national_refused` of database.rs: why a LONG, LONG RAW or CLOB column `n` is refused for a PIC N host variable (14.8.5). */
    static String nationalRefused(int n) {
        return "not supported with a database yet: the column " + n + ", a LONG, a LONG RAW or a CLOB, into a PIC N host variable, which Pro*COBOL gets in the"
                + " national character set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5), while it comes in the character"
                + " set of NLS_LANG here; TO_NCHAR makes it national";
    }

    /** The types of CHAR data which a column into PIC N is defined as an NVARCHAR2 for, as `oracle::national_define`. */
    private static final java.util.Set<String> CHAR_DATA_DEFINED = java.util.Set.of("CHAR", "VARCHAR2");

    /**
     * The types of columns whose texts the database keeps in its own character set: CHAR, VARCHAR2 and LONG (SQL Language Reference
     * 23, "Character Data Types", "LONG Data Type"). Their bytes come as they are where the connection keeps them (`keptBytes`).
     */
    private static final java.util.Set<String> CHAR_DATA = java.util.Set.of("CHAR", "VARCHAR2", "LONG");

    /**
     * Whether the rows come from a connection to a database of the character set of NLS_LANG (`BYTES_KEPT`), whose texts of CHAR data
     * come as their bytes (`Value.chars`): `getBytes` gives them as the database has them (measured, docs/evidence/sql.md#jdbc-bytes).
     */
    private static boolean keptBytes(ResultSet rows) throws SQLException {
        Statement s = rows.getStatement();
        Integer set = s == null ? null : bytesKept(s.getConnection());
        if (set == null) {
            // Each connection of `connect` is in BYTES_KEPT; rows of another one would come as characters, also where the bytes count.
            throw new IllegalStateException("internal error: the rows do not come from a connection of CONNECT, so it is not known whether their texts come as bytes (CobolDatabase.keptBytes)");
        }
        return set >= 0;
    }

    /** The bytes of a text which a block gives back in the bind variable `at`, where the connection keeps them (`Bind.got`); null otherwise. */
    private static byte[] gotBytes(CallableStatement statement, int at, Bind b) throws SQLException {
        if (b.value == null || isLocator(b.kind) || !b.kind.equals("Text") && !b.kind.equals("Char")) {
            return null;
        }
        Integer set = bytesKept(statement.getConnection());
        if (set == null) {
            throw new IllegalStateException("internal error: the connection of the block is not one of CONNECT, so it is not known whether its texts come as bytes (CobolDatabase.gotBytes)");
        }
        return set >= 0 ? statement.getBytes(at) : null;
    }

    /** `cell`: a value of a column of a row; `national` for one which `forRows` defined in the national character set. */
    private static CobolDescription.Cell cell(ResultSet rows, ResultSetMetaData m, int at, int i, boolean national) throws SQLException, Failed {
        {
            String type = m.getColumnTypeName(at);
            CobolDescription.Cell cell;
            if (type.startsWith("TIMESTAMP") || type.startsWith("INTERVAL")) {
                // Pro*COBOL gets the characters which Oracle converts them to with the NLS formats of the session (Pro*COBOL
                // Programmer's Guide 10.2, 4-36; 23, 4.12), as ODPI-C has them; the JDBC driver does not define them as
                // texts for the database, and writes them itself (measured with ojdbc11 23.26.4: TIMESTAMP(3) as
                // 01.05.09.123000000 PM for 01.05.09.123 PM, INTERVAL YEAR TO MONTH as 2-3 for +02-03).
                throw Failed.refused("not supported in Java: the column " + i + " of the type " + type + " into characters, which Oracle converts with the NLS formats of the session (Pro*COBOL Programmer's Guide 23, 4.12), but the JDBC driver in its own way; TO_CHAR makes it a text");
            }
            if (type.equals("BLOB")) {
                // Oracle has no conversion of a BLOB to characters (SQL Language Reference 23, Table 2-9) and refuses it with
                // ORA-00932; the JDBC driver refuses it itself, with its own ORA-17004.
                throw Failed.refused("not supported in Java: the column " + i + " of the type BLOB into characters, which Oracle refuses with ORA-00932 (SQL Language Reference 23, Table 2-9) and the JDBC driver with its own error");
            }
            if (national && (CHAR_DATA_DEFINED.contains(type) || type.equals("DATE") || type.equals("RAW"))) {
                // Characters in the national character set (`forRows`), as ODPI-C gives an NVARCHAR2.
                String t = rows.getNString(at);
                return t == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(CobolDescription.Value.text(t));
            }
            if (type.equals("BINARY_FLOAT") || type.equals("BINARY_DOUBLE")) {
                // Not defined as texts by the driver (`forRows`): the database converts them (`convertedCell`).
                return convertedCell(rows, at, type, national);
            }
            switch (type) {
                // BINARY_FLOAT and BINARY_DOUBLE are converted above (`convertedCell`).
                case "NUMBER", "FLOAT" -> {
                    String text = numberText(rows.getBigDecimal(at));
                    if (text == null) {
                        cell = CobolDescription.Cell.NULL;
                    } else {
                        CobolDescription.Value d = oracleValue(text);
                        if (d == null) {
                            throw Failed.refused("the number " + text + " of the column " + i + " of a row is no NUMBER of Oracle (SQL Language Reference 23, 2-12)");
                        }
                        cell = CobolDescription.Cell.value(d);
                    }
                }
                case "BOOLEAN" -> {
                    boolean b = rows.getBoolean(at);
                    cell = rows.wasNull() ? CobolDescription.Cell.NULL : CobolDescription.Cell.bool(b);
                }
                default -> {
                    if (CHAR_DATA.contains(type) && keptBytes(rows)) {
                        // The bytes which the database has, in the character set of NLS_LANG (GUID-372A5104), as ODPI-C gives them.
                        byte[] b = rows.getBytes(at);
                        cell = b == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(CobolDescription.Value.chars(b));
                    } else if (CHAR_DATA.contains(type) && rawRouted(rows.getStatement().getConnection())) {
                        // Not wrapped by `raw` nor read by a cursor of DBMS_SQL (`Dbms`, T0357): a LONG, which neither
                        // UTL_RAW.CAST_TO_RAW nor DUMP takes (SQL Language Reference 19, Data Types, "LONG Data Type": no LONG in
                        // functions), of a scrollable cursor or a query with plsql_declarations (`withLong`), into a locator or beside
                        // a column of another type than `DBMS_TYPES`; or a column of a cursor variable beside such a column. A NULL
                        // loses nothing.
                        String t = rows.getString(at);
                        if (t != null) {
                            throw Failed.refused(type.equals("LONG")
                                    ? charsOnly("the LONG column " + i + " of a scrollable cursor, of a query with functions or procedures of its WITH,"
                                            + " or of a query with a locator or a column of another type than CHAR, VARCHAR2, LONG and NUMBER", "a LONG is in no function of SQL, such as UTL_RAW.CAST_TO_RAW and DUMP (SQL Language"
                                            + " Reference 19, Data Types, LONG Data Type), and the runtime reads it through DBMS_SQL only where the query has no other"
                                            + " columns and is not scrollable (PL/SQL Packages and Types Reference 19, DBMS_SQL, TO_CURSOR_NUMBER, GUID-C105E213)")
                                    : charsOnly("the column " + i + " of a cursor variable, of the type " + type + ", beside a column of another type than CHAR,"
                                            + " VARCHAR2, LONG and NUMBER", "its query is in the block which opened it, and the runtime reads such a cursor through"
                                            + " DBMS_SQL only where it has no other columns (PL/SQL Packages and Types Reference 19, DBMS_SQL, TO_CURSOR_NUMBER,"
                                            + " GUID-C105E213)"));
                        }
                        cell = CobolDescription.Cell.NULL;
                    } else if (type.equals("CLOB") && keptBytes(rows)) {
                        // A CLOB is CHAR data too, whose bytes ODPI-C gives in the set of NLS_LANG, but the JDBC driver only its
                        // characters (getString): the runtime refuses them where the bytes are not known (Value.charData).
                        String t = rows.getString(at);
                        cell = t == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(CobolDescription.Value.charDataText(t));
                    } else {
                        // Texts, and what is defined as a text (`forRows`): the database converts it as for a character host variable.
                        // Where the database holds characters, not bytes of NLS_LANG (a CLOB here, NCHAR, NVARCHAR2, NCLOB, and the
                        // texts which Oracle makes of a DATE, RAW, BINARY_FLOAT or BINARY_DOUBLE), Oracle gives the one code of each in the set of NLS_LANG, which
                        // the runtime gives too (`Value.held`); CHAR, VARCHAR2 and LONG hold the bytes, which are not known here.
                        String t = rows.getString(at);
                        // CHAR data, also of a CLOB, comes through OCI in the set of NLS_LANG (`Value.inNlsLang`), which a PIC N
                        // host variable takes only where that set lacks no character of the database (`national_received`).
                        cell = t == null ? CobolDescription.Cell.NULL
                                : CobolDescription.Cell.value(CHAR_DATA.contains(type) ? CobolDescription.Value.text(t).inNlsLang()
                                        : type.equals("CLOB") ? CobolDescription.Value.heldText(t).inNlsLang() : CobolDescription.Value.heldText(t));
                    }
                }
            }
            return cell;
        }
    }

    /** A NUMBER as a text, as `oracle_number` takes it; null for NULL. */
    private static String numberText(BigDecimal d) {
        return d == null ? null : d.toString();
    }

    private static BigDecimal number(String text) throws Failed {
        BigDecimal d = oracleNumber(text);
        if (d == null) {
            // What a block of PL/SQL gives back is read here too.
            d = longNumber(text);
        }
        if (d == null) {
            throw Failed.refused("the value " + text + " of a bind variable which is sent as a NUMBER is no NUMBER of Oracle (SQL Language Reference 23, 2-12)");
        }
        return d;
    }

    /** `bound`: the value of a bind variable, a text or a NUMBER. */
    /** The type of the JDBC driver of a `Bind.kind`: a NUMBER, a DATE, a BOOLEAN, a VARCHAR2 or a LOB. */
    private static int sqlType(String kind) {
        return switch (kind) {
            case "Number" -> Types.NUMERIC;
            case "Date" -> Types.DATE;
            case "Boolean" -> Types.BOOLEAN;
            case "Raw" -> Types.VARBINARY;
            case "National" -> Types.NVARCHAR;
            case "Blob" -> Types.BLOB;
            case "Clob" -> Types.CLOB;
            case "Nclob" -> Types.NCLOB;
            case "Bfile" -> BFILE;
            default -> Types.VARCHAR;
        };
    }

    /**
     * A DATE as `Bind` has it, `YYYY-MM-DD HH:MI:SS` with `-` before a year BC (as `oracle::timestamp_of`), as a Timestamp. The
     * driver takes no year BC from a Timestamp: refused.
     */
    private static Timestamp timestamp(String text) throws Failed {
        java.util.regex.Matcher m = java.util.regex.Pattern.compile("^(-?)(\\d{4,})-(\\d{2})-(\\d{2}) (\\d{2}):(\\d{2}):(\\d{2})$").matcher(text);
        if (!m.matches()) {
            throw Failed.refused(text + " is no DATE for the database");
        }
        if (m.group(1).equals("-")) {
            throw Failed.refused("not supported in Java: the DATE " + text + " before 1 AD, which the JDBC driver takes only as a java.sql.Timestamp, which has no year BC");
        }
        int year = Integer.parseInt(m.group(2));
        if (year > 9999) {
            throw Failed.refused(text + " is no DATE for the database");
        }
        return Timestamp.valueOf(String.format(Locale.ROOT, "%04d-%s-%s %s:%s:%s", year, m.group(3), m.group(4), m.group(5), m.group(6), m.group(7)));
    }

    /** A DATE which the database gives, as `Bind` has it: `YYYY-MM-DD HH:MI:SS`, null for NULL. */
    private static String dateText(Timestamp t) {
        java.time.LocalDateTime d = t.toLocalDateTime();
        return String.format(Locale.ROOT, "%04d-%02d-%02d %02d:%02d:%02d", d.getYear(), d.getMonthValue(), d.getDayOfMonth(), d.getHour(), d.getMinute(), d.getSecond());
    }

    /** What a bind variable gets back from the database, as `Bind` has it: null for NULL. `oracle::given_back`. */
    private static String givenBack(CallableStatement statement, int at, Bind b) throws SQLException, Failed {
        // A locator is a LOB of the database, which a block leaves as it was: its handle stays.
        if (isLocator(b.kind)) {
            return b.value;
        }
        if (b.kind.equals("Boolean")) {
            boolean v = statement.getBoolean(at);
            return statement.wasNull() ? null : v ? "TRUE" : "FALSE";
        }
        if (b.kind.equals("Date")) {
            Timestamp t = statement.getTimestamp(at);
            return t == null ? null : dateText(t);
        }
        if (b.kind.equals("Number")) {
            return numberText(statement.getBigDecimal(at));
        }
        if (b.kind.equals("Raw")) {
            // After a CALL the driver gives no bytes for NULL, as for an IN parameter (measured with ojdbc11 23.26.4, T0526).
            byte[] bytes = statement.getBytes(at);
            if (bytes == null || bytes.length == 0) {
                return null;
            }
            StringBuilder hex = new StringBuilder();
            for (byte x : bytes) {
                hex.append(String.format(Locale.ROOT, "%02X", x & 0xFF));
            }
            return hex.toString();
        }
        if (b.kind.equals("National")) {
            return statement.getNString(at);
        }
        return statement.getString(at);
    }

    /** The bytes which a RAW bind variable gives as hexadecimal characters; null for NULL. */
    private static byte[] rawBytes(String text) throws Failed {
        if (text.length() % 2 != 0) {
            throw Failed.refused(text + " is no RAW for the database");
        }
        byte[] out = new byte[text.length() / 2];
        for (int i = 0; i < out.length; i++) {
            try {
                out[i] = (byte) Integer.parseInt(text.substring(2 * i, 2 * i + 2), 16);
            } catch (NumberFormatException e) {
                throw Failed.refused(text + " is no RAW for the database");
            }
        }
        return out;
    }

    /**
     * `text` as the JDBC driver takes it: each `PATTERN (...)` of a MATCH_RECOGNIZE with a question mark or a brace in it goes in
     * an escape of its own with backslashes, as `?` is else a parameter and `{` the start of an escape of JDBC
     * ("MATCH_RECOGNIZE Clause", A.4.4 of the JDBC Developer's Guide 26, which tells of `?` only).
     */
    static String forDriver(String text) {
        if (!text.toUpperCase(Locale.ROOT).contains("MATCH_RECOGNIZE")) {
            return text;
        }
        int[] chars = text.codePoints().toArray();
        StringBuilder out = new StringBuilder();
        int written = 0;
        for (RowPattern p : rowPatterns(chars)) {
            if (p.special) {
                out.append(new String(chars, written, p.start - written)).append("{\\ ").append(new String(chars, p.start, p.end - p.start)).append("\\}");
                written = p.end;
            }
        }
        return written == 0 ? text : out.append(new String(chars, written, chars.length - written)).toString();
    }

    /** A `PATTERN (...)` of a MATCH_RECOGNIZE from `start` to before `end`; `special`: with a question mark or a brace in it. */
    record RowPattern(int start, int end, boolean special) {
    }

    /** Whether `i` is in one of `patterns`, where a question mark is a quantifier and no placeholder. */
    static boolean inPattern(List<RowPattern> patterns, int i) {
        for (RowPattern p : patterns) {
            if (i >= p.start && i < p.end) {
                return true;
            }
        }
        return false;
    }

    /**
     * `row_patterns` of sql/database.rs: each `PATTERN (...)` of a MATCH_RECOGNIZE in the text of a statement, where `?` is a quantifier
     * and no placeholder (row_pattern_quantifier::= of SELECT, SQL Language Reference 26, page 62 of chapter 19).
     */
    static List<RowPattern> rowPatterns(int[] chars) {
        List<RowPattern> out = new ArrayList<>();
        // The depths of the parentheses in which the PATTERN of a MATCH_RECOGNIZE is still to come.
        java.util.ArrayDeque<Integer> awaited = new java.util.ArrayDeque<>();
        int depth = 0;
        // Where the word PATTERN before the parenthesis is, that parenthesis, and whether the pattern has such a character.
        int pattern = -1;
        int opened = 0;
        boolean special = false;
        String last = "";
        int lastAt = 0;
        for (int i = 0; i < chars.length;) {
            int c = chars[i];
            if (c == '\'' || c == '"') {
                i = quoteEnd(chars, i);
                last = "";
                continue;
            }
            if (c == '-' && i + 1 < chars.length && chars[i + 1] == '-') {
                while (i < chars.length && chars[i] != '\n') {
                    i += 1;
                }
                continue;
            }
            if (c == '/' && i + 1 < chars.length && chars[i + 1] == '*') {
                i += 2;
                while (i + 1 < chars.length && !(chars[i] == '*' && chars[i + 1] == '/')) {
                    i += 1;
                }
                i = Math.min(i + 2, chars.length);
                continue;
            }
            if (Character.isLetter(c) || c == '_') {
                int end = i;
                while (end < chars.length && (Character.isLetterOrDigit(chars[end]) || chars[end] == '_' || chars[end] == '$' || chars[end] == '#')) {
                    end += 1;
                }
                last = new String(chars, i, end - i).toUpperCase(Locale.ROOT);
                lastAt = i;
                i = end;
                continue;
            }
            if (c == '(') {
                if (last.equals("MATCH_RECOGNIZE")) {
                    awaited.push(depth + 1);
                } else if (last.equals("PATTERN") && pattern < 0 && !awaited.isEmpty() && awaited.peek() == depth) {
                    awaited.pop();
                    pattern = lastAt;
                    opened = depth;
                    special = false;
                }
                depth += 1;
            } else if (c == ')') {
                depth = Math.max(depth - 1, 0);
                if (pattern >= 0 && depth == opened) {
                    out.add(new RowPattern(pattern, i + 1, special));
                    pattern = -1;
                }
            } else if (c == '?' || c == '{') {
                special |= pattern >= 0;
            }
            if (!Character.isWhitespace(c)) {
                last = "";
            }
            i += 1;
        }
        return out;
    }

    /**
     * Where the quoted text of `bound` which starts at `i` with ' or " ends: after its closing quote, a doubled quote being one of
     * its characters, or at the end of the text. `bound` and `asBytes` both read quotes by it, so that `asBytes` sees the marks
     * `:n` which `bound` wrote, and only those. Neither skips comments, as `database::bound` does not: a host variable in a comment
     * is a bind variable there too.
     */
    static int quoteEnd(int[] chars, int i) {
        int c = chars[i];
        int j = i + 1;
        int word = i;
        while (word > 0 && (Character.isLetterOrDigit(chars[word - 1]) || chars[word - 1] == '_' || chars[word - 1] == '$' || chars[word - 1] == '#')) {
            word -= 1;
        }
        boolean q = c == '\'' && (i - word == 1 || i - word == 2 && (chars[word] == 'n' || chars[word] == 'N')) && (chars[i - 1] == 'q' || chars[i - 1] == 'Q');
        if (q && j < chars.length) {
            // q'[it's]': up to its own delimiter and a quote.
            int close = switch (chars[j]) {
                case '[' -> ']';
                case '{' -> '}';
                case '<' -> '>';
                case '(' -> ')';
                default -> chars[j];
            };
            for (j += 1; j < chars.length; j++) {
                if (chars[j] == close && j + 1 < chars.length && chars[j + 1] == '\'') {
                    return j + 2;
                }
            }
            return chars.length;
        }
        while (j < chars.length) {
            if (chars[j] == c) {
                if (j + 1 < chars.length && chars[j + 1] == c) {
                    j += 2;
                    continue;
                }
                break;
            }
            j += 1;
        }
        return Math.min(j + 1, chars.length);
    }

    /**
     * The text of a statement of `bound` whose bind variables `:n` of `bytes` are each `NVL(UTL_RAW.CAST_TO_VARCHAR2(:n), :En)`, and
     * those with a size in `fixed` each `CAST(.. AS CHAR(k BYTE))` of the value (`fixedChars`); the text itself where none is.
     * `:En` is an empty text, bound as one of more than 4000 bytes (`Jdbc.sizeBinds`), which makes the expression one, as the bind of
     * run is, where the function alone gives a VARCHAR2 of 4000 bytes (T0623); `||` would do so
     * too, but drops a first byte of JA16SJIS at the end, X'82' of X'4182' (measured on Oracle Database Free 23.26.4). Outside quotes
     * (`quoteEnd`) each colon before a digit there is a mark of `bound`, which turns every colon before a character of a name into
     * one, or a mark which the runtime added after it (`CHARTOROWID(:n)`, `INTO :n`). Each such bind variable is in the text, or the
     * RAW would be taken as a VARCHAR2 of its hexadecimal digits.
     */
    static String asBytes(String text, boolean[] bytes) {
        return asBytes(text, bytes, new int[bytes.length]);
    }

    static String asBytes(String text, boolean[] bytes, int[] fixed) {
        return asBytes(text, bytes, fixed, new boolean[bytes.length]);
    }

    /** `asBytes`, with those of `fixed` which are `wide` (`Jdbc.wideChars`) in an NVL with an empty text `:En` too. */
    static String asBytes(String text, boolean[] bytes, int[] fixed, boolean[] wide) {
        boolean any = false;
        for (int k = 0; k < bytes.length; k++) {
            any |= bytes[k] || fixed[k] > 0;
        }
        if (!any) {
            return text;
        }
        boolean[] seen = new boolean[bytes.length];
        int[] chars = text.codePoints().toArray();
        StringBuilder out = new StringBuilder();
        int i = 0;
        while (i < chars.length) {
            int c = chars[i];
            if (c == '\'' || c == '"') {
                int j = quoteEnd(chars, i);
                append(out, chars, i, j);
                i = j;
            } else if (c == ':' && i + 1 < chars.length && chars[i + 1] >= '0' && chars[i + 1] <= '9') {
                int end = i + 1;
                while (end < chars.length && chars[end] >= '0' && chars[end] <= '9') {
                    end++;
                }
                String mark = new String(chars, i, end - i);
                int n = Integer.parseInt(mark.substring(1));
                if (n >= 1 && n <= bytes.length && (bytes[n - 1] || fixed[n - 1] > 0)) {
                    seen[n - 1] = true;
                    String value = bytes[n - 1] ? "UTL_RAW.CAST_TO_VARCHAR2(" + mark + ")" : mark;
                    if (fixed[n - 1] > 0) {
                        value = "CAST(" + value + " AS CHAR(" + fixed[n - 1] + " BYTE))";
                    }
                    out.append(fixed[n - 1] == 0 || wide[n - 1] ? "NVL(" + value + ", :E" + n + ")" : value);
                } else {
                    out.append(mark);
                }
                i = end;
            } else {
                out.appendCodePoint(c);
                i++;
            }
        }
        for (int k = 0; k < bytes.length; k++) {
            if ((bytes[k] || fixed[k] > 0) && !seen[k]) {
                throw new IllegalStateException("internal error: the bind variable :" + (k + 1) + " is not in the text of the statement (CobolDatabase.asBytes)");
            }
        }
        return out.toString();
    }

    /** Whether `b` is a text of characters: a VARCHAR2 ("Text") or a CHAR of CHARF ("Char"). */
    static boolean isText(Bind b) {
        return b.kind.equals("Text") || b.kind.equals("Char");
    }

    /**
     * The size in bytes of the CHAR which each CHARF bind variable ("Char"), by place, is cast to in the text of the statement, or 0:
     * one which goes as a RAW (`bytes`), and one whose bytes go as they are by setCHAR (`kept`, `setChars`), which the JDBC driver
     * binds as no fixed CHAR (setObject with OracleTypes.FIXED_CHAR and an oracle.sql.CHAR is ORA-17004, measured with
     * `samecharset-bytes`, T0352). So the database compares it blank-padded with a CHAR, as the CHAR which ODPI-C binds
     * (`oracle::bound`, OracleType::Char; Pro*COBOL Programmer's Guide 10.2, 4-23; SQL Language Reference 23, "Blank-Padded and
     * Nonpadded Comparison Semantics"). The size is that of the largest text of the place, which is the size of its host variable:
     * CHAR(k BYTE) keeps its bytes. Refused: more than the 2000 bytes of a CHAR of SQL (SQL Language Reference 23, "CHAR Data Type").
     */
    static int[] fixedChars(List<List<Bind>> rows, boolean[] bytes, boolean kept) throws Failed {
        int n = rows.isEmpty() ? 0 : rows.get(0).size();
        int[] out = new int[n];
        for (int i = 0; i < n; i++) {
            boolean cast = false;
            int most = 1;
            for (List<Bind> row : rows) {
                if (i >= row.size()) {
                    continue;
                }
                Bind b = row.get(i);
                if (!b.kind.equals("Char")) {
                    continue;
                }
                cast |= bytes[i] || kept && b.sent != null && !charactersKeep(b);
                if (bytes[i] && b.sent != null && endsInHalf(b.sent)) {
                    throw Failed.refused("not supported in Java: the CHARF of the bind variable " + (i + 1) + " ends with X'"
                            + String.format("%02X", b.sent[b.sent.length - 1] & 0xFF) + "', the first byte of a JA16SJIS character without its"
                            + " second; its bytes go as RAW and are cast to a CHAR to be compared blank-padded, and Oracle Free 23.26 drops"
                            + " such a byte in that cast, so the value stored would not be the bytes of the host variable (T0352)");
                }
                if (b.value != null) {
                    // A text without `sent` is ASCII, one byte for each character.
                    most = Math.max(most, b.sent != null ? b.sent.length : b.value.length());
                }
            }
            if (!cast) {
                continue;
            }
            if (most > CHAR_MOST) {
                throw Failed.refused("not supported in Java: the CHARF of the bind variable " + (i + 1) + ", which goes as the bytes of its host"
                        + " variable and so is cast to a CHAR to be compared blank-padded, has " + most + " bytes, more than the 2000 of a CHAR"
                        + " (SQL Language Reference 23, \"CHAR Data Type\"; T0352)");
            }
            out[i] = most;
        }
        return out;
    }

    /**
     * Whether the characters of the CHARF `b` are its bytes in AL32UTF8, the only set of `DRIVER_KEEPS`: then it goes as characters, by
     * setFixedCHAR, of any size, as a text of ASCII, and only other bytes by setCHAR in a CAST (T0623).
     */
    static boolean charactersKeep(Bind b) {
        return b.sent != null && b.value != null && java.util.Arrays.equals(b.value.getBytes(java.nio.charset.StandardCharsets.UTF_8), b.sent);
    }

    /**
     * Whether `bytes` in `set`, the character set of the database, end with a first byte of a character and not all of its others, which PL/SQL
     * drops from a value which it gives a CHAR variable (Oracle Database Free 23.26.4, AL32UTF8 and JA16SJIS).
     */
    static boolean endsIncomplete(byte[] bytes, String set) {
        if (bytes == null || set == null) {
            return false;
        }
        if (set.startsWith("JA16SJIS")) {
            int at = 0;
            while (at < bytes.length) {
                int b = bytes[at] & 0xFF;
                boolean first = b >= 0x81 && b <= 0x9F || b >= 0xE0 && b <= 0xFC;
                if (first && at + 1 == bytes.length) {
                    return true;
                }
                at += first ? 2 : 1;
            }
            return false;
        }
        if (!set.equals("AL32UTF8") && !set.equals("UTF8")) {
            return false;
        }
        int more = 0;
        while (more < 3 && more < bytes.length && (bytes[bytes.length - 1 - more] & 0xC0) == 0x80) {
            more += 1;
        }
        int b = more < bytes.length ? bytes[bytes.length - 1 - more] & 0xFF : 0;
        return more < (b >= 0xF0 && b <= 0xF7 ? 3 : b >= 0xE0 && b <= 0xEF ? 2 : b >= 0xC0 && b <= 0xDF ? 1 : 0);
    }

    /** Whether `bytes` end with the first byte of a two-byte JA16SJIS character and no second byte. */
    static boolean endsInHalf(byte[] bytes) {
        int at = 0;
        while (at < bytes.length) {
            int b = bytes[at] & 0xFF;
            boolean single = b <= 0x80 || b >= 0xA0 && b <= 0xDF || b >= 0xFD || b == 0x85 || b == 0x86 || b == 0xEB || b == 0xEC || b == 0xEF;
            if (!single && at + 1 == bytes.length) {
                return true;
            }
            at += single ? 1 : 2;
        }
        return false;
    }

    /** The most bytes of a CHAR of SQL (SQL Language Reference 23, "CHAR Data Type"). */
    private static final int CHAR_MOST = 2000;

    /**
     * The bind variables, by place, which go as RAWs in `UTL_RAW.CAST_TO_VARCHAR2` at a database in `set`, the character set of
     * NLS_LANG whose bytes the driver converts (`Jdbc.rawRoute`), or none where `set` is null: a place where a text of any row has
     * bytes of its host variable which a RAW takes (`Jdbc.sendsBytes`). Each text of such a place, of every row, goes so too, as the
     * statement has the function for all of them (`rawBytes`, which refuses what no RAW takes).
     */
    static boolean[] bytesSent(List<List<Bind>> rows, String set) throws Failed {
        int n = rows.isEmpty() ? 0 : rows.get(0).size();
        boolean[] out = new boolean[n];
        if (set == null) {
            return out;
        }
        for (List<Bind> row : rows) {
            for (int i = 0; i < row.size() && i < n; i++) {
                Bind b = row.get(i);
                out[i] |= b.sent != null && isText(b) && b.sent.length <= RAW_MOST;
            }
        }
        for (List<Bind> row : rows) {
            for (int i = 0; i < row.size() && i < n; i++) {
                if (out[i]) {
                    rawBytes(row.get(i), set, i + 1);
                }
            }
        }
        return out;
    }

    /**
     * The bytes of the RAW of the text of the bind variable `place` (`bytesSent`), null for NULL: those of its host variable
     * (`Bind.sent`), or for a text without them, as one of ASCII, its characters in `set`, the bytes which OCI sends for them where
     * NLS_LANG has that set (GUID-372A5104). Refused: no text, a character which `set` does not have, more than the 2000 bytes of
     * a RAW (`RAW_MOST`).
     */
    static byte[] rawBytes(Bind b, String set, int place) throws Failed {
        if (b.value == null) {
            return null;
        }
        String why = null;
        byte[] bytes = b.sent;
        if (!isText(b)) {
            why = "is no text but of the kind " + b.kind;
        } else if (bytes == null) {
            try {
                bytes = CobolSql.Charset.of(set).encode(b.value);
            } catch (CobolDescription.Why w) {
                why = "has a character which " + set + " does not have (" + w.getMessage() + ")";
            }
        }
        if (why == null && bytes.length > RAW_MOST) {
            why = "has " + bytes.length + " bytes, more than the 2000 of a RAW";
        }
        if (why != null) {
            throw Failed.refused("not supported in Java: the text of the bind variable " + place + ", which goes as a RAW in UTL_RAW.CAST_TO_VARCHAR2 at"
                    + " a database in the character set of NLS_LANG whose bytes the JDBC driver converts, as the text of another row of it does,"
                    + " but " + why + " (T0350)");
        }
        return bytes;
    }

    /**
     * Why Java refuses a connection which the driver failed with ORA-17056, a character set which it takes only with orai18n.jar:
     * after a logon of this JVM which worked (`second`), the second logon which ojdbc11 23.26.4 fails without orai18n.jar at a
     * database in JA16SJIS, as measured at Oracle Database Free (T4CTTIoauthenticate.setSessionFields, also with no SQL between
     * them; with orai18n.jar both work; T0337, T0350, tests/oracle-sjis/second-logon); otherwise a first logon, to a database whose
     * set needs orai18n.jar (JDBC Developer's Guide 19, "Globalization Support", GUID-CE02B998).
     */
    static String withoutOrai18n(String driver, boolean second) {
        String why = second
                ? "; a logon of this JVM worked before it, and ojdbc11 fails a second logon in the same JVM without orai18n.jar at a database in"
                        + " JA16SJIS, such as for AT a database"
                : "; it is the first logon of this JVM";
        return "not supported in Java without orai18n.jar: a connection to a database whose character set the Oracle JDBC driver takes only with"
                + " orai18n.jar (" + driver + ")" + why + ": put orai18n.jar of the version of ojdbc11 on the class path";
    }

    /** Whether a logon of this JVM worked (`withoutOrai18n`). */
    private static final java.util.concurrent.atomic.AtomicBoolean LOGGED_ON = new java.util.concurrent.atomic.AtomicBoolean();

    /** `bind`, or with `rawIn` the set of NLS_LANG, the bytes of a text as a RAW (`rawBytes`). */
    private static void bind(PreparedStatement statement, int i, Bind b, Map<Long, LobRef> heldLobs, String rawIn) throws SQLException, Failed {
        if (rawIn == null) {
            bind(statement, i, i, b, heldLobs, false);
        } else if (b.value == null) {
            statement.setNull(i, Types.VARBINARY);
        } else {
            statement.setBytes(i, rawBytes(b, rawIn, i));
        }
    }

    private static void bind(PreparedStatement statement, int i, Bind b, Map<Long, LobRef> heldLobs, boolean plsql) throws SQLException, Failed {
        bind(statement, i, i, b, heldLobs, plsql);
    }

    /** `named`: the bind variable (from 1) in the statement of the program, which is at the place `i` of the one which goes (`Sent`). */
    private static void bind(PreparedStatement statement, int i, int named, Bind b, Map<Long, LobRef> heldLobs, boolean plsql) throws SQLException, Failed {
        if (isLocator(b.kind)) {
            bindLocator(statement, i, b, heldLobs);
            return;
        }
        if (b.value == null && b.kind.equals("National")) {
            // NULL of the national character set, as run binds it: `'x' || :1` is national too (T0623).
            statement.setNString(i, null);
        } else if (b.value == null) {
            statement.setNull(i, sqlType(b.kind));
        } else {
            switch (b.kind) {
                case "Number" -> statement.setBigDecimal(i, number(b.value));
                case "Date" -> statement.setTimestamp(i, timestamp(b.value));
                case "Raw" -> statement.setBytes(i, rawBytes(b.value));
                // An NVARCHAR2, which the database converts to its national character set (14.8.5), as `oracle::bound`.
                case "National" -> statement.setNString(i, b.value);
                case "Boolean" -> {
                    if (b.value.equals("TRUE")) {
                        statement.setBoolean(i, true);
                    } else if (b.value.equals("FALSE")) {
                        statement.setBoolean(i, false);
                    } else {
                        throw Failed.refused(b.value + " is no BOOLEAN for the database");
                    }
                }
                default -> {
                    Integer set = b.sent == null ? null : bytesKept(statement.getConnection());
                    if (b.sent != null && set == null) {
                        // Each connection of `connect` is in BYTES_KEPT; CobolSql took this text out of its refusal (asTheyAre) as
                        // it goes as bytes, so it is never sent as characters instead.
                        throw new IllegalStateException("internal error: the connection of the statement is not one of CONNECT, so it is not known "
                                + "whether the bytes of the bind variable " + named + " go as they are (CobolDatabase.bytesKept)");
                    }
                    // "Char", CHARF: a fixed CHAR with its trailing blanks, which the database compares blank-padded, as ODPI-C binds
                    // it (`oracle::bound`, OracleType::Char; Pro*COBOL Programmer's Guide 10.2, 4-23): setFixedCHAR, but not for
                    // its bytes, where they go as they are, by setCHAR, which the driver takes as no fixed CHAR, so that the text of the
                    // statement casts it to one (`fixedChars`). In PL/SQL (`plsql`) as a text, as ODPI-C binds it there.
                    boolean fixed = b.kind.equals("Char") && !plsql;
                    if (set != null && set >= 0 && !(fixed && charactersKeep(b))) {
                        setChars(statement, i, b.sent, set);
                    } else if (fixed) {
                        if (b.value.length() > 32766) {
                            // The driver fails a fixed CHAR of more than 32766 characters: "ORA-17157: setString can only process
                            // strings of less than 32766 characters", measured with ojdbc11 at Oracle Database Free for setFixedCHAR
                            // at 32767 and 40000 characters in SQL, into a LONG or a CLOB and in a block, while setString and setCHAR
                            // bind 40000 (cli tests/oracle.rs, `the_text_binds_of_the_jdbc_driver_ora_17157`, T0551; T0544,
                            // tests/oracle/indminus2-long.cbl, where ODPI-C binds the CHARF to a LONG column). Refused before the
                            // statement goes, not as an error of the database.
                            throw Failed.refused("not supported in Java yet: the CHARF text of the bind variable " + named + " has " + b.value.length()
                                    + " characters, and the Oracle JDBC driver binds a fixed CHAR (setFixedCHAR) only of up to 32766 (ORA-17157)");
                        }
                        oracle(statement, "setFixedCHAR", new Class<?>[] {int.class, String.class}, i, b.value);
                    } else {
                        statement.setString(i, b.value);
                    }
                }
            }
        }
    }

    /**
     * The connections to a database of the character set of NLS_LANG, with the Oracle ID of that set (NLS_CHARSET_ID): their
     * texts are sent as the bytes of the host variables (`Bind.sent`).
     */
    private static final Map<Connection, Integer> BYTES_KEPT = new java.util.WeakHashMap<>();

    /**
     * The character sets of a database at which the Oracle JDBC driver is measured to keep the bytes of CHAR data: AL32UTF8
     * (`jdbc_keeps_the_bytes_of_the_set_of_the_database` of cobaltite-cli tests/oracle.rs). Not JA16SJIS, where `setCHAR` stores
     * X'8790' as X'81E0' and getBytes gives UTF-8 (`jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6` of tests/oracle_sjis.rs),
     * as the JDBC Developer's Guide 19 says that oracle.sql.CHAR "does not prevent conversions" (4.4.3, GUID-CFA6BCB6); no other set is
     * measured, so the driver is taken to convert there too.
     */
    static final java.util.Set<String> DRIVER_KEEPS = java.util.Set.of("AL32UTF8");

    /** The Oracle ID of the character set of the database of `c`, if it is that of NLS_LANG and the driver keeps its bytes (`DRIVER_KEEPS`); -1 for another set or one whose bytes the driver converts; null for a connection not made by `connect`. */
    private static Integer bytesKept(Connection c) throws SQLException {
        synchronized (BYTES_KEPT) {
            Integer set = BYTES_KEPT.get(c);
            if (set == null && c != null) {
                // A statement may give a wrapper of the connection.
                for (Map.Entry<Connection, Integer> e : BYTES_KEPT.entrySet()) {
                    if (c.isWrapperFor(e.getKey().getClass()) && c.unwrap(e.getKey().getClass()) == e.getKey()) {
                        return e.getValue();
                    }
                }
            }
            return set;
        }
    }

    /**
     * Binds `bytes` as an oracle.sql.CHAR in the character set `set` of the database, which the driver sends as they are
     * (JDBC Developer's Guide 19, 4.4.3, GUID-CFA6BCB6, says that CHAR does not prevent conversions; with the set of the database
     * there is none, as measured by `jdbc_keeps_the_bytes_of_the_set_of_the_database` of cobaltite-cli tests/oracle.rs).
     */
    private static void setChars(PreparedStatement statement, int i, byte[] bytes, int set) throws SQLException, Failed {
        try {
            Class<?> sets = Class.forName("oracle.sql.CharacterSet");
            Object charset = sets.getMethod("make", int.class).invoke(null, set);
            Class<?> chars = Class.forName("oracle.sql.CHAR");
            Object value = chars.getConstructor(byte[].class, sets).newInstance(bytes, charset);
            Class<?> cls = Class.forName("oracle.jdbc.OraclePreparedStatement");
            cls.getMethod("setCHAR", int.class, chars).invoke(statement.unwrap(cls), i, value);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof SQLException s) {
                throw s;
            }
            throw Failed.refused("the Oracle JDBC driver failed: " + e.getCause());
        } catch (ReflectiveOperationException e) {
            throw Failed.refused("not supported: this Oracle JDBC driver has no oracle.sql.CHAR with setCHAR (" + e.getMessage() + ")");
        }
    }

    /** The LOB of a column of a row, by the kind of its locator; null for NULL. */
    private static Object lobOf(ResultSet rows, int i, String kind) throws SQLException, Failed {
        Object lob;
        switch (kind) {
            case "Blob" -> lob = rows.getBlob(i);
            case "Clob" -> lob = rows.getClob(i);
            case "Nclob" -> lob = rows.getNClob(i);
            case "Bfile" -> lob = rows.getObject(i);
            default -> throw new IllegalStateException(kind);
        }
        if (lob == null || rows.wasNull()) {
            return null;
        }
        return typedLob(lob, kind);
    }

    /** `oracle::bound`: a locator of a LOB is the LOB of the database which it holds, or NULL of its type (G 10.2, 13-5, 13-8). */
    private static void bindLocator(PreparedStatement statement, int i, Bind b, Map<Long, LobRef> heldLobs) throws SQLException, Failed {
        Long handle = null;
        if (b.value != null) {
            try {
                handle = Long.parseUnsignedLong(b.value);
            } catch (NumberFormatException e) {
                handle = null;
            }
        }
        if (handle == null) {
            throw Failed.refused((b.value == null ? "" : b.value) + " is no locator of a LOB for the database");
        }
        LobRef r = heldLobs.get(handle);
        if (r == null) {
            statement.setNull(i, lobType(b.kind));
        } else {
            setLob(statement, i, r.lob, r.kind);
        }
    }

    /** Binds a LOB which the driver takes, or an oracle.sql.BFILE by the driver's own method. */
    static void setLob(PreparedStatement statement, int i, Object lob, String kind) throws SQLException, Failed {
        switch (kind) {
            case "Blob" -> statement.setBlob(i, (Blob) lob);
            case "Clob" -> statement.setClob(i, (Clob) lob);
            case "Nclob" -> statement.setNClob(i, (NClob) lob);
            default -> {
                try {
                    Class<?> cls = Class.forName("oracle.jdbc.OraclePreparedStatement");
                    cls.getMethod("setBfile", int.class, Class.forName("oracle.sql.BFILE")).invoke(statement.unwrap(cls), i, lob);
                } catch (InvocationTargetException e) {
                    if (e.getCause() instanceof SQLException s) {
                        throw s;
                    }
                    throw Failed.refused("the Oracle JDBC driver failed: " + e.getCause());
                } catch (ReflectiveOperationException e) {
                    throw Failed.refused("not supported: this Oracle JDBC driver has no setBfile (" + e.getMessage() + ")");
                }
            }
        }
    }

    /**
     * A LOB which the driver gave, of the kind which the locator has. Measured with ojdbc11 23.26.4.0.0: the NCLOB which
     * CAST(EMPTY_CLOB() AS NCLOB) gives an OUT parameter is an oracle.sql.CLOB, which oracle.sql.NCLOB(CLOB) wraps.
     */
    static Object typedLob(Object lob, String kind) throws Failed {
        if (lob == null) {
            return null;
        }
        if (kind.equals("Nclob") && lob.getClass().getName().equals("oracle.sql.CLOB")) {
            try {
                Class<?> clob = Class.forName("oracle.sql.CLOB");
                Class<?> nclob = Class.forName("oracle.sql.NCLOB");
                return nclob.getConstructor(clob).newInstance(lob);
            } catch (ReflectiveOperationException e) {
                throw Failed.refused("not supported: this Oracle JDBC driver has no oracle.sql.NCLOB(oracle.sql.CLOB) (" + e.getMessage() + ")");
            }
        }
        String want = switch (kind) {
            case "Blob" -> "oracle.sql.BLOB";
            case "Clob" -> "oracle.sql.CLOB";
            case "Nclob" -> "oracle.sql.NCLOB";
            default -> "oracle.sql.BFILE";
        };
        if (!lob.getClass().getName().equals(want)) {
            throw Failed.refused("the Oracle JDBC driver gave " + lob.getClass().getName() + " for the " + kind + " of a LOB, which is no " + want);
        }
        return lob;
    }

    /** A method of the Oracle JDBC driver which java.sql does not have, on what `statement` is of it. */
    private static Object oracle(Statement statement, String method, Class<?>[] types, Object... arguments) throws SQLException, Failed {
        try {
            Class<?> of = Class.forName(statement instanceof CallableStatement ? "oracle.jdbc.OracleCallableStatement" : "oracle.jdbc.OraclePreparedStatement");
            Object it = statement.unwrap(of);
            Method m = of.getMethod(method, types);
            return m.invoke(it, arguments);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof SQLException s) {
                throw s;
            }
            throw Failed.refused("the Oracle JDBC driver failed: " + e.getCause());
        } catch (ReflectiveOperationException e) {
            throw Failed.refused("not supported: this Oracle JDBC driver has no " + method + " (" + e + ")");
        }
    }

    /**
     * `e` without the lines of ORA-06512 which an error gets in a block of the runtime's own (`openedByDbms`, `dbmsRow`): those of
     * SYS.DBMS_SQL and of the anonymous block, which names no unit ("at "SYS.DBMS_SQL", line ...", "at line 1", in English or
     * another language of the session): OCI runs the query itself, and its message has no such lines (T0357). The lines of a stored
     * unit which the query calls, such as a function, stay, as OCI gives them too (`dbms-error-4182`). Those lines go from the
     * innermost call out, so the runtime's are the last: the lines without a unit at the end, then those of SYS.DBMS_SQL before them;
     * a line without a unit before these, of a function of the WITH of a query of a cursor variable which the program's block opened
     * by dynamic SQL, stays (T0358). `openedByDbms` takes no query with such functions (`withLong`).
     */
    static SQLException withoutBlockLines(SQLException e) {
        String message = e.getMessage();
        if (message == null || !message.contains("ORA-06512:")) {
            return e;
        }
        List<String> lines = new ArrayList<>(List.of(message.split("\n", -1)));
        // The last line of ORA-06512; after it the help of the message, such as a link to the page of the error.
        int last = lines.size() - 1;
        while (last >= 0 && !lines.get(last).startsWith("ORA-06512:")) {
            last--;
        }
        int end = last;
        while (end >= 0 && lines.get(end).startsWith("ORA-06512:") && lines.get(end).indexOf('"') < 0) {
            end--;
        }
        while (end >= 0 && lines.get(end).startsWith("ORA-06512:") && lines.get(end).contains("\"SYS.DBMS_SQL\"")) {
            end--;
        }
        List<String> kept = new ArrayList<>(lines.subList(0, end + 1));
        kept.addAll(lines.subList(last + 1, lines.size()));
        return new SQLException(String.join("\n", kept), e.getSQLState(), e.getErrorCode(), e);
    }

    /**
     * The offset of the parse error which the database gave with `e`, as `dpiErrorInfo.offset` of ODPI-C: getErrorPosition of
     * oracle.jdbc.OracleDatabaseException, the cause which the driver gives the SQLException (ojdbc11 23.26.4.0.0, by javap), found
     * by reflection, as the driver is only on the class path when the program runs; none without it. Where the driver rewrote the
     * text (isSqlRewritten), the offset counts in another text: `Failed.rewritten`.
     */
    static void position(Failed f, SQLException e) {
        for (Throwable t = e; t != null; t = t.getCause()) {
            if (t.getClass().getName().equals("oracle.jdbc.OracleDatabaseException")) {
                try {
                    Object at = t.getClass().getMethod("getErrorPosition").invoke(t);
                    f.offset = at instanceof Integer n && n >= 0 ? n : null;
                    if (Boolean.TRUE.equals(t.getClass().getMethod("isSqlRewritten").invoke(t))) {
                        f.rewritten("the driver rewrote it (isSqlRewritten of oracle.jdbc.OracleDatabaseException)");
                    }
                } catch (ReflectiveOperationException | RuntimeException x) {
                    // No offset.
                }
                return;
            }
            if (t.getCause() == t) {
                return;
            }
        }
    }

    /**
     * The message of an error of a block which `wrapped` has as a local procedure without its last line of ORA-06512, that of the call of the
     * procedure, which OCI does not have; the lines go from the innermost call out. As it is where it has only one, which is not of that call.
     */
    static String withoutCallLine(String message) {
        List<String> lines = new ArrayList<>(List.of(message.split("\n", -1)));
        int last = -1;
        int count = 0;
        for (int i = 0; i < lines.size(); i++) {
            if (lines.get(i).startsWith("ORA-06512:")) {
                last = i;
                count += 1;
            }
        }
        if (count > 1) {
            lines.remove(last);
        }
        return String.join("\n", lines);
    }

    /** `failed`: an error of the database, ORA-, or one of the driver, which is not of the database. */
    static Failed failed(SQLException e) {
        return failed(e, null);
    }

    /**
     * `failed`, for a block which went as `wrapped` (null: as it is): a column of ORA-06550 is that of the text of the block
     * (`Wrapped.column`), so that Java gives the same message as OCI, which executes the block as it is; and the line of ORA-06512 of the
     * call of its local procedure is taken away (`Wrapped.called`).
     */
    static Failed failed(SQLException e, Wrapped wrapped) {
        String message = e.getMessage() == null ? "" : e.getMessage().stripTrailing();
        if (wrapped != null) {
            java.util.regex.Matcher m = java.util.regex.Pattern.compile("ORA-06550: line (\\d+), column (\\d+):").matcher(message);
            StringBuilder out = new StringBuilder();
            while (m.find()) {
                int line = Integer.parseInt(m.group(1));
                int column = Integer.parseInt(m.group(2));
                // An error in a statement of SQL has "PL/SQL: ORA-" on the next line, one of PL/SQL itself "PLS-".
                boolean sql = message.startsWith("PL/SQL: ORA-", m.end() + 1);
                m.appendReplacement(out, "ORA-06550: line " + line + ", column " + (sql ? wrapped.sqlColumn(line, column) : wrapped.column(line, column)) + ":");
            }
            m.appendTail(out);
            message = wrapped.called() ? withoutCallLine(out.toString()) : out.toString();
        }
        // ORA-17000 to ORA-17999 are of the driver itself, as the DPI- errors of ODPI-C are (JDBC Developer's Guide 23,
        // "JDBC Error Messages"): not of the database.
        boolean ofTheDriver = e.getErrorCode() >= 17000 && e.getErrorCode() < 18000;
        if (e.getErrorCode() > 0 && message.startsWith("ORA-") && !ofTheDriver) {
            Failed f = Failed.database(e.getErrorCode(), message);
            position(f, e);
            return f;
        }
        return Failed.refused("the Oracle JDBC driver failed: " + message);
    }

    // -- the log of what is asked of the database ------------------------------------------------------------------------

    /** Each thing which is asked of `inner`, written as a line of JSON, as `database::Logged` of the Rust. */
    static final class Logged implements Database {
        private final Database inner;
        private final Writer out;
        /** The character set of the texts for the database (`textsCharset`), null for UTF-8. */
        private final CobolSql.Charset client;

        Logged(Database inner, String file, CobolSql.Charset client) {
            this.inner = inner;
            this.client = client;
            try {
                this.out = new OutputStreamWriter(new FileOutputStream(file, true), StandardCharsets.UTF_8);
            } catch (IOException e) {
                throw new CobolSql.Wrong("the log of the database " + file + ": " + e.getMessage());
            }
        }

        private void log(Object... items) {
            StringBuilder b = new StringBuilder();
            json(b, List.of(items));
            try {
                out.write(b.append('\n').toString());
                out.flush();
            } catch (IOException e) {
                throw new CobolSql.Wrong("the log of the database: " + e.getMessage());
            }
        }

        private List<Object> binds(List<Bind> binds) {
            List<Object> out = new ArrayList<>();
            for (Bind b : binds) {
                // A national text as the bytes of its AL16UTF16, always, as Rust's `bind_json`.
                Object value = b.kind.equals("National") && b.value != null ? List.of("bytes", hex(b.value.getBytes(StandardCharsets.UTF_16BE)))
                        : b.sent != null && b.value != null ? List.of("bytes", hex(b.sent)) : chars(b.value);
                out.add(List.of(value, b.kind));
            }
            return out;
        }

        /** The codes of the text of the statement now (`codes`), null for none. */
        private CobolSql.Codes codes;

        @Override
        public void codes(CobolSql.Codes codes) {
            this.codes = codes;
            inner.codes(codes);
        }

        /** The text of a statement as Rust logs its `Chars`: encoded in the set of the connection with the codes of the text (`codes`). */
        private Object text(String text) {
            if (text == null || codes == null || codes.isEmpty() || CobolDescription.isAscii(text)) {
                return chars(text);
            }
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            for (int i = 0; i < text.length(); ) {
                int c = text.codePointAt(i);
                i += Character.charCount(c);
                byte[] code = codes.of(c);
                if (code == null || code.length == 0) {
                    Object one = chars(new String(Character.toChars(c)));
                    code = one instanceof String s ? s.getBytes(StandardCharsets.US_ASCII) : unhex((String) ((List<?>) one).get(1));
                }
                out.writeBytes(code);
            }
            return List.of("bytes", hex(out.toByteArray()));
        }

        private static byte[] unhex(String hex) {
            byte[] out = new byte[hex.length() / 2];
            for (int i = 0; i < out.length; i++) {
                out[i] = (byte) Integer.parseInt(hex.substring(2 * i, 2 * i + 2), 16);
            }
            return out;
        }

        /**
         * A text for the database as Rust's `chars_json`: null as null, ASCII as a string, any other as ["bytes", hex] of its bytes in
         * the character set of the connection (`textsCharset`), which is what Rust's `Chars` has.
         */
        private Object chars(String text) {
            if (text == null) {
                return NULL;
            }
            if (CobolDescription.isAscii(text)) {
                return text;
            }
            byte[] bytes;
            if (client == null) {
                bytes = text.getBytes(StandardCharsets.UTF_8);
            } else {
                try {
                    bytes = client.encode(text);
                } catch (CobolDescription.Why why) {
                    // The log never decides whether a statement runs: a character which the set
                    // does not have is logged as the bytes of the text in UTF-8, in which JDBC
                    // takes it.
                    bytes = text.getBytes(StandardCharsets.UTF_8);
                }
            }
            return List.of("bytes", hex(bytes));
        }

        @Override
        public void at(String connection) {
            log("at", connection);
            inner.at(connection);
        }

        @Override
        public void connect(String user, String password, String using) throws Failed {
            log("connect", user, using == null ? NULL : using);
            inner.connect(user, password, using);
        }

        @Override
        public Boolean canAsk() {
            return inner.canAsk();
        }

        @Override
        public void canAsk(boolean can) {
            inner.canAsk(can);
        }

        @Override
        public boolean compiledWithErrors() {
            return inner.compiledWithErrors();
        }

        @Override
        public long execute(String text, List<Bind> binds) throws Failed {
            log("execute", text(text), binds(binds));
            return inner.execute(text, binds);
        }

        @Override
        public long executeBlock(String text, List<Bound> binds) throws Failed {
            List<Object> all = new ArrayList<>();
            for (Bound b : binds) {
                switch (b.is) {
                    case "One" -> all.add(binds(List.of(b.one)).get(0));
                    case "Cursor" -> all.add(List.of("cursor", b.cursor));
                    default -> {
                        // An element with the bytes of its host variable as those bytes, as `binds` (T0358).
                        List<Object> elements = new ArrayList<>();
                        for (int j = 0; j < b.elements.size(); j++) {
                            String e = b.elements.get(j);
                            byte[] sent = b.sent == null ? null : b.sent.get(j);
                            elements.add(sent != null && e != null ? List.of("bytes", hex(sent)) : chars(e));
                        }
                        all.add(List.of(b.kind, elements));
                    }
                }
            }
            log("execute_block", text(text), all);
            return inner.executeBlock(text, binds);
        }

        @Override
        public Many executeMany(String text, List<List<Bind>> rows) {
            List<Object> all = new ArrayList<>();
            for (List<Bind> row : rows) {
                all.add(binds(row));
            }
            log("execute_many", text(text), all);
            return inner.executeMany(text, rows);
        }

        @Override
        public Returned returning(String text, List<Bind> binds, List<Returning> into) throws Failed {
            // As Rust's Logged: a NUMBER as true, a text as false, a locator of a LOB by its type name.
            List<Object> kinds = new ArrayList<>();
            for (Returning r : into) {
                kinds.add(r.isNumber() ? Boolean.TRUE : r.isText() ? Boolean.FALSE : r.kind());
            }
            log("returning", text(text), binds(binds), kinds);
            return inner.returning(text, binds, into);
        }

        /** The locator of each column of INTO, as Rust's `locators_json`: `null`, or the kind of the LOB and its handles. */
        private static List<Object> slots(List<LocatorSlot> into) {
            List<Object> out = new ArrayList<>();
            for (LocatorSlot s : into) {
                out.add(s == null ? NULL : List.of(s.kind(), List.of(s.handle())));
            }
            return out;
        }

        @Override
        public void open(String cursor, String text, List<Bind> binds, int ahead, boolean scrollable, List<Boolean> locators, List<Boolean> nationals, List<Boolean> raws) throws Failed {
            List<Object> which = new ArrayList<>(locators);
            // The columns into PIC N, and then those into RAW host variables, only where there are some, as Rust's Logged.
            if (raws.contains(Boolean.TRUE)) {
                log("open", cursor, text(text), binds(binds), scrollable, which, new ArrayList<Object>(nationals), new ArrayList<Object>(raws));
            } else if (nationals.contains(Boolean.TRUE)) {
                log("open", cursor, text(text), binds(binds), scrollable, which, new ArrayList<Object>(nationals));
            } else {
                log("open", cursor, text(text), binds(binds), scrollable, which);
            }
            inner.open(cursor, text, binds, ahead, scrollable, locators, nationals, raws);
        }

        @Override
        public void nationals(String cursor, List<Boolean> nationals, List<Boolean> raws) throws Failed {
            if (raws.contains(Boolean.TRUE)) {
                log("nationals", cursor, new ArrayList<Object>(nationals), new ArrayList<Object>(raws));
            } else {
                log("nationals", cursor, new ArrayList<Object>(nationals));
            }
            inner.nationals(cursor, nationals, raws);
        }

        @Override
        public List<Described> describe(String text) throws Failed {
            log("describe", text(text));
            return inner.describe(text);
        }

        @Override
        public void parse(String text) throws Failed {
            log("parse", text(text));
            inner.parse(text);
        }

        // Nothing is asked of the database.
        @Override
        public void connected() throws Failed {
            inner.connected();
        }

        @Override
        public Scrolled scroll(String cursor, Scroll to, List<LocatorSlot> into) throws Failed {
            boolean numbered = to.to().equals("Absolute") || to.to().equals("Relative");
            log("scroll", cursor, numbered ? to.to() + " " + to.n() : to.to(), slots(into));
            return inner.scroll(cursor, to, into);
        }

        @Override
        public List<List<CobolDescription.Cell>> fetch(String cursor, int n, List<LocatorSlot> into) throws Failed {
            log("fetch", cursor, (long) n, slots(into));
            return inner.fetch(cursor, n, into);
        }

        // Not logged: they are no statements of the program.
        @Override
        public List<String> columnTypes(String cursor) throws Failed {
            return inner.columnTypes(cursor);
        }

        @Override
        public int release() throws Failed {
            return inner.release();
        }

        @Override
        public String decimalCharacter() throws Failed {
            return inner.decimalCharacter();
        }

        @Override
        public List<Integer> warnings() {
            return inner.warnings();
        }

        /** Bytes as hexadecimal, two digits for each, as Rust's `hex`. */
        private static String hex(byte[] bytes) {
            StringBuilder b = new StringBuilder();
            for (byte x : bytes) {
                b.append(String.format(Locale.ROOT, "%02X", x & 0xFF));
            }
            return b.toString();
        }

        @Override
        public LobDone lob(LobOp op) throws Failed {
            // As Rust's `Logged::lob`: `["lob", name, fields...]`.
            List<Object> items = new ArrayList<>();
            items.add("lob");
            items.add(op.op);
            switch (op.op) {
                case "Forget", "FreeTemporary", "Length", "ChunkSize", "IsOpen", "IsTemporary", "FileExists", "FileName", "Close" ->
                    items.add(op.handle);
                case "Initialize", "CreateTemporary" -> {
                    items.add(op.handle);
                    items.add(op.lobKind);
                }
                case "Assign", "Append" -> {
                    items.add(op.from);
                    items.add(op.to);
                    if (op.op.equals("Assign")) {
                        items.add(op.lobKind);
                    }
                }
                case "Read" -> {
                    items.add(op.handle);
                    items.add(op.at);
                    items.add(op.amount);
                }
                case "Write" -> {
                    items.add(op.handle);
                    items.add(op.at == null ? NULL : (Object) op.at);
                    // As Rust's: a CLOB as its `Chars`, an NCLOB as the text which goes in UTF-8.
                    Object text = "Nclob".equals(op.lobKind) ? (op.text == null ? "" : op.text) : chars(op.text == null ? "" : op.text);
                    items.add(List.of(op.flag ? "Text" : "Bytes", op.flag ? text : hex(op.bytes == null ? new byte[0] : op.bytes)));
                }
                case "Trim" -> {
                    items.add(op.handle);
                    items.add(op.length);
                }
                case "Open" -> {
                    items.add(op.handle);
                    items.add(op.flag);
                }
                case "Copy", "Load" -> {
                    items.add(op.from);
                    items.add(op.to);
                    items.add(op.amount);
                    items.add(op.fromAt);
                    items.add(op.toAt);
                }
                case "Erase" -> {
                    items.add(op.handle);
                    items.add(op.amount);
                    items.add(op.at);
                }
                case "FileSet" -> {
                    items.add(op.handle);
                    items.add(op.directory);
                    items.add(op.filename);
                }
                case "FileCloseAll" -> {
                }
                default -> throw new IllegalStateException(op.op);
            }
            log(items.toArray());
            return inner.lob(op);
        }

        @Override
        public void close(String cursor) throws Failed {
            log("close", cursor);
            inner.close(cursor);
        }

        @Override
        public void commit() throws Failed {
            log("commit");
            inner.commit();
        }

        @Override
        public void rollback() throws Failed {
            log("rollback");
            inner.rollback();
        }

        @Override
        public void disconnect() throws Failed {
            log("disconnect");
            inner.disconnect();
        }

        @Override
        public String lastRowid() {
            return inner.lastRowid();
        }

        @Override
        public String charset() {
            return inner.charset();
        }

        @Override
        public boolean carriesBytes() {
            return inner.carriesBytes();
        }

        @Override
        public boolean charsetsDiffer() {
            return inner.charsetsDiffer();
        }

        @Override
        public int[] textMaybeCut() {
            return inner.textMaybeCut();
        }

        @Override
        public int[] nationalMaybeCut() {
            return inner.nationalMaybeCut();
        }

        @Override
        public boolean sendsSomeBytes() {
            return inner.sendsSomeBytes();
        }

        @Override
        public boolean sendsBytes(Bind b) {
            return inner.sendsBytes(b);
        }
    }

    /** null in the JSON of the log. */
    private static final Object NULL = new Object();

    /** JSON as serde_json writes it, compact: what is not ASCII as it is, and controls as \\n or \\u00XX. */
    private static void json(StringBuilder b, Object v) {
        if (v == NULL) {
            b.append("null");
        } else if (v instanceof String s) {
            b.append('"');
            for (int i = 0; i < s.length(); i++) {
                char c = s.charAt(i);
                switch (c) {
                    case '"' -> b.append("\\\"");
                    case '\\' -> b.append("\\\\");
                    case '\n' -> b.append("\\n");
                    case '\r' -> b.append("\\r");
                    case '\t' -> b.append("\\t");
                    case '\b' -> b.append("\\b");
                    case '\f' -> b.append("\\f");
                    default -> {
                        if (c < 0x20) {
                            b.append(String.format(java.util.Locale.ROOT, "\\u%04x", (int) c));
                        } else {
                            b.append(c);
                        }
                    }
                }
            }
            b.append('"');
        } else if (v instanceof Boolean || v instanceof Long) {
            b.append(v);
        } else if (v instanceof List<?> l) {
            b.append('[');
            for (int i = 0; i < l.size(); i++) {
                if (i > 0) {
                    b.append(',');
                }
                json(b, l.get(i));
            }
            b.append(']');
        } else {
            throw new IllegalStateException("not for the log: " + v);
        }
    }
}
