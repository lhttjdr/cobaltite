import java.io.IOException;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.math.RoundingMode;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.IdentityHashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.TreeMap;

/**
 * The SQL part of a description of the input, as `cobaltite_description` has it (lib.rs), for {@link CobolSql}: the
 * answers, `other-sql`, `error-maps`, `not-found` and `environment`, and where files are (`files`, `other-files`, for
 * Cobol.describedFile), read from the TOML file which the system property cobaltite.input names. What it has of other
 * parts is refused, as a program in Java does not take it. With it the
 * parts of given.rs which EXEC SQL uses, and the codecs of the kinds of items of cobaltite_runtime which they need.
 *
 * <p>The methods have the names of the Rust ones in lowerCamelCase, each with a comment which names it, in the same
 * order, so that a difference is easy to find. Its texts are those of the Rust, byte for byte.
 */
final class CobolDescription {

    private CobolDescription() {
    }

    // -- the description (lib.rs) --------------------------------------------------------------------------

    /** `Description`, its SQL part. */
    static final class Description {
        String name;
        /** The environment variables: null for one which is not set. A TreeMap, as the BTreeMap of the Rust. */
        final TreeMap<String, String> environment = new TreeMap<>();
        final List<Answer> sql = new ArrayList<>();
        Ending otherSql;
        final TreeMap<String, List<MapRecord>> errorMaps = new TreeMap<>();
        Integer notFound;
        /** The files of the BFILEs of Pro*COBOL (13-6, 13-12). */
        final List<Bfile> bfiles = new ArrayList<>();
        /** `[database]`: the database which executes the statements of Pro*COBOL, through JDBC; null without one. */
        Database database;
        /** `parm`: the command line of the one parameter of the first program, or null. */
        String parm;
        /** The parameters of the first program (`[[parameters]]`). */
        final List<Parameter> parameters = new ArrayList<>();
        /**
         * `files`: where each file is, by the name to which it is assigned, from the folder of the description. A TreeMap,
         * as the BTreeMap of the Rust, which `Description::file` goes through in this order.
         */
        final TreeMap<String, String> files = new TreeMap<>();
        /** `other-files = "environment"`: files which are not in `files` are found as without a description. */
        boolean hasOtherFiles;
        /**
         * `now` stopped at a moment (`Clock::Stopped`): the date and time which the program gets, a fixed clock; null
         * for `now = "computer"` and without `now`.
         */
        java.time.Clock now;
        /** `now = "computer"` (`Clock::Computer`): the time of the computer, as without a description. */
        boolean nowOfComputer;
        /** The file which was read, from whose folder the paths of `files` are. */
        String file;
    }

    /**
     * `time` of cobaltite-description: the moment of `now = 2024-12-31T08:30:00+01:00`, which needs a date, a time and
     * the difference to Greenwich, in hundredths of a second, as `Now` has it; a leap second is the second before it,
     * as there. Null if it is not such a moment.
     */
    private static java.time.Clock stoppedAt(String text) {
        String t = text.replaceFirst("^(\\d{4}-\\d{2}-\\d{2})[Tt ]", "$1T").replaceFirst("(T\\d{2}:\\d{2}):60", "$1:59");
        if (t.endsWith("z")) {
            t = t.substring(0, t.length() - 1) + "Z";
        }
        try {
            java.time.OffsetDateTime at = java.time.OffsetDateTime.parse(t);
            at = at.withNano(at.getNano() / 10_000_000 * 10_000_000);
            return java.time.Clock.fixed(at.toInstant(), at.getOffset());
        } catch (java.time.format.DateTimeParseException e) {
            return null;
        }
    }

    /** `Parameter`: a parameter of the first program, which the description fills. */
    static final class Parameter {
        String name;
        /** For all of it. */
        Value value;
        /** For items in it. */
        final List<Pair<ItemName, Value>> values = new ArrayList<>();
        /** What is in the rest of it. */
        Rest rest;
    }

    /** `Rest`: what is in the rest of a parameter. */
    enum Rest {
        SPACES, LOW_VALUES, INITIALIZED, UNKNOWN
    }

    /** `parameter`: one table of `[[parameters]]`. */
    private static Parameter parameter(TomlTable t) {
        Parameter p = new Parameter();
        Object span = t;
        for (Map.Entry<String, Object> e : t.map.entrySet()) {
            String key = e.getKey();
            Object item = e.getValue();
            switch (key) {
                case "name" -> p.name = text("the name of a parameter", item).toUpperCase(Locale.ROOT);
                case "value" -> p.value = valueOf(key, item);
                case "values" -> p.values.addAll(items(key, item));
                case "rest" -> {
                    String rest = text(key, item);
                    switch (rest) {
                        case "spaces" -> p.rest = Rest.SPACES;
                        case "low-values" -> p.rest = Rest.LOW_VALUES;
                        case "initialized" -> p.rest = Rest.INITIALIZED;
                        case "unknown" -> p.rest = Rest.UNKNOWN;
                        default -> throw problem("rest must be one of \"spaces\", \"low-values\", \"initialized\" and \"unknown\", not \"" + rest + "\"", item);
                    }
                }
                default -> throw unknown(key, "a parameter", item);
            }
        }
        if (p.name == null) {
            throw problem("a parameter must have a name", span);
        }
        if (p.value != null && (!p.values.isEmpty() || p.rest != null)) {
            throw problem(p.name + " has a value for all of it, so it cannot have values or rest", span);
        }
        return p;
    }

    /**
     * `Database`: `version`, the major version of `kind = "oracle:23"`, which CONNECT checks; `connect`, a connect string, such as
     * `//localhost:1521/FREEPDB1`, null without one; `plsql`, what executes the blocks of PL/SQL: "database", "interpreter" or "mock";
     * `session`, `[database.session]`, the values of the session functions of the interpreter of PL/SQL without a database, null without it.
     */
    record Database(Integer version, String connect, String plsql, Session session) {
        /** `Plsql::Mock` and the rest. */
        boolean mock() {
            return plsql.equals("mock");
        }
    }

    /**
     * `SessionValues`: `user`, USER; `uid`, UID; `userenv`, SYS_CONTEXT('USERENV', parameter) for each parameter, its name in upper case, a null value for NULL.
     */
    record Session(String user, Integer uid, Map<String, String> userenv) {
    }

    /** `cobaltite_plsql::USERENV`: the parameters of USERENV which SYS_CONTEXT takes (SQL Language Reference 23, Table 18). */
    static final List<String> USERENV = List.of(
            "ACTION", "AUDITED_CURSORID", "AUTHENTICATED_IDENTITY", "AUTHENTICATION_DATA", "AUTHENTICATION_METHOD",
            "BG_JOB_ID", "CDB_DOMAIN", "CDB_NAME", "CLIENT_IDENTIFIER", "CLIENT_INFO", "CLIENT_PROGRAM_NAME",
            "CLOUD_MIGRATION_MODE", "CLOUD_SERVICE", "CON_ID", "CON_NAME", "CURRENT_BIND", "CURRENT_EDITION_ID",
            "CURRENT_EDITION_NAME", "CURRENT_SCHEMA", "CURRENT_SCHEMAID", "CURRENT_SQL", "CURRENT_SQL1", "CURRENT_SQL2",
            "CURRENT_SQL3", "CURRENT_SQL4", "CURRENT_SQL5", "CURRENT_SQL6", "CURRENT_SQL7", "CURRENT_SQL_LENGTH",
            "CURRENT_USER", "CURRENT_USERID", "DATABASE_ROLE", "DB_DOMAIN", "DB_NAME", "DB_SUPPLEMENTAL_LOG_LEVEL",
            "DB_UNIQUE_NAME", "DBLINK_INFO", "DRAIN_STATUS", "ENTRYID", "ENTERPRISE_IDENTITY", "FG_JOB_ID",
            "GLOBAL_CONTEXT_MEMORY", "GLOBAL_UID", "HOST", "IDENTIFICATION_TYPE", "INSTANCE", "INSTANCE_NAME",
            "IP_ADDRESS", "IS_APPLY_SERVER", "IS_APPLICATION_PDB", "IS_APPLICATION_ROOT", "IS_DG_ROLLING_UPGRADE",
            "ISDBA", "LANG", "LANGUAGE", "LDAP_SERVER_TYPE", "MODULE", "MULTIFACTOR_AUTHENTICATION_METHODS",
            "NETWORK_PROTOCOL", "NLS_CALENDAR", "NLS_CURRENCY", "NLS_DATE_FORMAT", "NLS_DATE_LANGUAGE", "NLS_SORT",
            "NLS_TERRITORY", "ORACLE_HOME", "OS_USER", "PID", "PLATFORM_SLASH", "POLICY_INVOKER",
            "PROXY_ENTERPRISE_IDENTITY", "PROXY_USER", "PROXY_USERID", "RESET_STATE", "SCHEDULER_JOB", "SERVER_HOST",
            "SERVICE_NAME", "SERVICE_TAG", "SESSION_DEFAULT_COLLATION", "SESSION_EDITION_ID", "SESSION_EDITION_NAME",
            "SESSION_USER", "SESSION_USERID", "SESSIONID", "SID", "STANDBY_MAX_DATA_DELAY", "STATEMENTID", "TERMINAL",
            "TLS_CIPHERSUITE", "TLS_VERSION", "UNIFIED_AUDIT_SESSIONID");

    /** `INTERPRETED`: the major versions of Oracle which the interpreter of PL/SQL is for: 19, 21, 23 and 26. */
    static final List<Integer> INTERPRETED = List.of(19, 21, 23, 26);

    /**
     * `Value`: what is put into an item. `chars` are the bytes of a text of CHAR data which the database gave in the character set
     * of NLS_LANG, as they are (Rust's `Value::Chars`): a database of that set keeps the bytes (Database Globalization Support Guide
     * 19, GUID-372A5104), and the JDBC driver gives them by `getBytes` (docs/evidence/sql.md#jdbc-bytes). They are not the bytes of a
     * RAW, which are `bytes`.
     */
    static final class Value {
        final String text;
        final BigDecimal number;
        /**
         * `Value::Long`: a NUMBER of Oracle which is not among the numbers of a description for COBOL items, with all its digits, up to 40;
         * `number` is null then.
         */
        BigDecimal longNumber;
        final byte[] bytes;
        final byte[] chars;
        /**
         * Whether `text` is a text of CHAR data which the JDBC driver gave only as characters, also where the connection keeps the
         * bytes of texts: a CLOB, whose bytes `getBytes` does not give (CobolDatabase.cell). They are known only where one code is
         * read as its characters.
         */
        final boolean charData;
        /**
         * Whether `text` is one which the database holds as characters, not as bytes of the character set of NLS_LANG: a CLOB, NCHAR,
         * NVARCHAR2, NCLOB, or a text which Oracle makes, where the connection does not keep bytes (CobolDatabase.cell). Oracle gives
         * the one code of each character in that set, as the runtime does, so a character of more than one code is not refused.
         */
        final boolean held;
        /**
         * Whether `text` is CHAR data (CHAR, VARCHAR2, LONG, CLOB) which OCI gives in the character set of NLS_LANG, where Rust has
         * `Value::Chars`: a PIC N host variable takes it only where that set lacks no character of the database
         * (`Executing::national_received`, CobolSql.nationalReceived).
         */
        boolean nlsData;

        /** This value, as CHAR data in the set of NLS_LANG (`nlsData`). */
        Value inNlsLang() {
            nlsData = true;
            return this;
        }

        private Value(String text, BigDecimal number, byte[] bytes, byte[] chars) {
            this(text, number, bytes, chars, false);
        }

        private Value(String text, BigDecimal number, byte[] bytes, byte[] chars, boolean charData) {
            this(text, number, bytes, chars, charData, false);
        }

        private Value(String text, BigDecimal number, byte[] bytes, byte[] chars, boolean charData, boolean held) {
            this.held = held;
            this.text = text;
            this.number = number;
            this.bytes = bytes;
            this.chars = chars;
            this.charData = charData;
        }

        static Value text(String t) {
            return new Value(t, null, null, null);
        }

        /** A text of CHAR data which came as characters where the bytes would be wanted (`charData`). */
        static Value charDataText(String t) {
            return new Value(t, null, null, null, true);
        }

        /** A text which the database holds as characters (`held`). */
        static Value heldText(String t) {
            return new Value(t, null, null, null, false, true);
        }

        static Value number(BigDecimal n) {
            return new Value(null, n, null, null);
        }

        /** `Value::Long` */
        static Value longNumber(BigDecimal n) {
            Value v = new Value(null, null, null, null);
            v.longNumber = n;
            return v;
        }

        static Value bytes(byte[] b) {
            return new Value(null, null, b, null);
        }

        /** `Value::Chars` */
        static Value chars(byte[] c) {
            return new Value(null, null, null, c);
        }

        boolean isText() {
            return text != null;
        }

        boolean isNumber() {
            return number != null;
        }

        boolean isLong() {
            return longNumber != null;
        }

        boolean isBytes() {
            return bytes != null;
        }

        boolean isChars() {
            return chars != null;
        }

        /** `Chars::ascii`: the text of `chars`, if they are ASCII, which are the same bytes in every character set of the client. */
        String ascii() {
            for (byte b : chars) {
                if (b < 0) {
                    return null;
                }
            }
            return new String(chars, StandardCharsets.US_ASCII);
        }

        /** As `{value:?}` writes it. */
        String debug() {
            if (text != null) {
                return "Text(" + CobolSql.debug(text) + ")";
            }
            if (number != null) {
                return "Number(Decimal { value: " + number.unscaledValue() + ", scale: " + number.scale() + " })";
            }
            if (chars != null) {
                String a = ascii();
                StringBuilder hex = new StringBuilder();
                for (byte b : chars) {
                    hex.append(String.format(java.util.Locale.ROOT, "%02X", b & 0xFF));
                }
                return "Chars(" + (a != null ? CobolSql.debug(a) : "X'" + hex + "'") + ")";
            }
            StringBuilder out = new StringBuilder("Bytes([");
            for (int i = 0; i < bytes.length; i++) {
                out.append(i == 0 ? "" : ", ").append(bytes[i] & 0xFF);
            }
            return out.append("])").toString();
        }
    }

    /** `ItemName`: `NAME OF GROUP (1, 2)`. */
    static final class ItemName {
        final String text;
        final String name;
        final List<String> groups;
        final List<Long> subscripts;

        ItemName(String text, String name, List<String> groups, List<Long> subscripts) {
            this.text = text;
            this.name = name;
            this.groups = groups;
            this.subscripts = subscripts;
        }
    }

    /** A pair, as the tuples of the Rust. */
    static final class Pair<A, B> {
        final A first;
        final B second;

        Pair(A first, B second) {
            this.first = first;
            this.second = second;
        }
    }

    /** `Answer`: what an SQL statement gives. */
    static final class Answer {
        List<String> statement;
        List<Pair<String, Cell>> with = new ArrayList<>();
        int line;
        boolean repeats;
        /** null for None. */
        List<List<Cell>> rows;
        List<Column> columns;
        boolean tellsCode;
        List<Pair<ItemName, Value>> sets = new ArrayList<>();
        List<Pair<ItemName, List<List<Cell>>>> opens = new ArrayList<>();
        List<List<List<Cell>>> resultSets = new ArrayList<>();
        Ending ending = new Ending();

        /** `Answer::fits` */
        boolean fits(List<String> words) {
            return CobolDescription.fits(statement, words);
        }
    }

    /** `Column` */
    static final class Column {
        String name;
        int kind;
        int length;
        Integer ccsid;
        OracleColumn oracle;
    }

    /** `OracleColumn` */
    static final class OracleColumn {
        int kind;
        long length;
        Long precision;
        Long scale;
        Long nullable;
        Long octetLength;
        Long internalLength;
        String characterSet;
        Long national;
    }

    /** `Ending`: how an SQL statement ends. */
    static final class Ending {
        int code;
        String state;
        String message;
        Integer rows;
        /** `Ending::rowid` */
        String rowid;
        List<Integer> warnings = new ArrayList<>();
        /** `Ending::offset`: SQLERRD(5) of Pro*COBOL, the offset of a parse error, where it is known (Programmer's Guide 19, 8.3.3.4). */
        Integer offset;
        /** `Ending::offset_in`: the text of SQL which the database parsed, in which `offset` counts; null for an answer. */
        String offsetIn;
        /** `Ending::from_database`: what the database gave (`ofDatabase`), not an answer of the description. */
        boolean fromDatabase;
        /** `Ending::rows_not_known` and `Ending::message_not_known`: why SQLERRD(3), or the text of SQLERRMC, is not known (null: it is). */
        String rowsNotKnown;
        String messageNotKnown;
        /** Why the offset of the database is not known in the Java runtime, which sent the database another text (null: it is). */
        String offsetRewritten;

        Ending copy() {
            Ending e = new Ending();
            e.code = code;
            e.state = state;
            e.message = message;
            e.rows = rows;
            e.rowid = rowid;
            e.warnings = new ArrayList<>(warnings);
            e.offset = offset;
            e.offsetIn = offsetIn;
            e.fromDatabase = fromDatabase;
            e.rowsNotKnown = rowsNotKnown;
            e.messageNotKnown = messageNotKnown;
            e.offsetRewritten = offsetRewritten;
            return e;
        }

        /** `Ending::set`: gives whether it has such a key. */
        boolean set(String key, Object item) {
            switch (key) {
                case "sqlcode" -> code = integer(key, item);
                case "sqlstate" -> {
                    String state = text(key, item);
                    if (state.getBytes(StandardCharsets.UTF_8).length != 5) {
                        throw problem("sqlstate must have 5 characters", item);
                    }
                    this.state = state;
                }
                case "message" -> message = text(key, item);
                case "row-count" -> rows = integer(key, item);
                case "rowid" -> rowid = text(key, item);
                // SQLERRD(5) of Pro*COBOL, the offset of a parse error in the statement (Programmer's Guide 19, 8.3.3.4, p. 8-7).
                case "parse-offset" -> {
                    int n = integer(key, item);
                    if (n < 0) {
                        throw problem("parse-offset must be 0 or more, the position of a character in the statement", item);
                    }
                    offset = n;
                }
                case "sqlwarn" -> {
                    String wrong = "sqlwarn must be a list of the numbers 2 to 5 of SQLWARN2 to SQLWARN5: [2]";
                    if (!(item instanceof TomlArray all) || all.ofTables) {
                        throw problem(wrong, item);
                    }
                    for (Object n : all.items) {
                        if (n instanceof TomlInteger i && i.value.compareTo(BigInteger.TWO) >= 0 && i.value.compareTo(BigInteger.valueOf(5)) <= 0
                                && !warnings.contains(i.value.intValue())) {
                            warnings.add(i.value.intValue());
                        } else {
                            throw problem(wrong, item);
                        }
                    }
                    warnings.sort(null);
                }
                default -> {
                    return false;
                }
            }
            return true;
        }
    }

    /** `MapMessage` */
    enum MapMessage {
        KEPT,
        CLEARED,
        TEXT
    }

    /** `MapRecord`: a record of an error map of OpenESQL. */
    static final class MapRecord {
        Integer code;
        String state;
        String substring;
        int newCode;
        String newState;
        MapMessage message;
        String messageText;

        /** `MapRecord::of` */
        static MapRecord of(String text) throws Why {
            List<Pair<String, Boolean>> raw = mapFields(text);
            List<String> fields = new ArrayList<>();
            for (Pair<String, Boolean> f : raw) {
                fields.add(f.second ? f.first : f.first.strip());
            }
            if (fields.size() < 5 || fields.size() > 6) {
                throw new Why(CobolSql.debug(text) + " has " + fields.size() + " values, but a record has 5 or 6");
            }
            MapRecord r = new MapRecord();
            int oldCode = mapCode(fields.get(0), text);
            String oldState = mapState(fields.get(1), text);
            String substring = fields.get(2);
            if (substring.equals("~")) {
                throw new Why("~ in " + CobolSql.debug(text) + " is where the record has what the message has to have, and its page tells ~ only as what the message becomes (GUID-7736738D)");
            }
            r.substring = substring.isEmpty() ? null : substring;
            String m = fields.size() > 5 ? fields.get(5) : null;
            if (m == null || m.isEmpty()) {
                r.message = MapMessage.KEPT;
            } else if (m.equals("~")) {
                r.message = MapMessage.CLEARED;
            } else {
                r.message = MapMessage.TEXT;
                r.messageText = m;
            }
            r.code = oldCode != 0 ? oldCode : null;
            r.state = !oldState.equals("00000") ? oldState : null;
            r.newCode = mapCode(fields.get(3), text);
            r.newState = mapState(fields.get(4), text);
            return r;
        }

        private static int mapCode(String f, String text) throws Why {
            try {
                return Integer.parseInt(f.strip().startsWith("+") ? f.strip().substring(1) : f.strip());
            } catch (NumberFormatException e) {
                throw new Why(CobolSql.debug(f) + " in " + CobolSql.debug(text) + " is not an SQLCODE");
            }
        }

        private static String mapState(String f, String text) throws Why {
            String t = f.strip();
            if (t.codePointCount(0, t.length()) == 5) {
                return t;
            }
            throw new Why(CobolSql.debug(t) + " in " + CobolSql.debug(text) + " is not an SQLSTATE of 5 characters");
        }

        /** `MapRecord::is_for` */
        boolean isFor(int code, String state, String message) {
            return (this.code == null || this.code == code)
                    && (this.state == null || this.state.equals(state))
                    && (substring == null || message != null && message.contains(substring));
        }
    }

    /** `map_fields` */
    static List<Pair<String, Boolean>> mapFields(String text) throws Why {
        List<Pair<String, Boolean>> out = new ArrayList<>();
        StringBuilder field = new StringBuilder();
        Integer quote = null;
        boolean quoted = false;
        for (int i = 0; i < text.length(); ) {
            int c = text.codePointAt(i);
            i += Character.charCount(c);
            if (quote != null && c == quote) {
                quote = null;
            } else if (quote != null) {
                field.appendCodePoint(c);
            } else if ((c == '\'' || c == '"') && field.toString().strip().isEmpty() && !quoted) {
                field.setLength(0);
                quote = c;
                quoted = true;
            } else if (c == ',') {
                out.add(new Pair<>(field.toString(), quoted));
                field.setLength(0);
                quoted = false;
            } else if (quoted && CobolSql.isWhitespace(c)) {
                // nothing
            } else if (quoted) {
                throw new Why(CobolSql.debug(text) + " has " + CobolSql.debugChar(c) + " after a value in quotes");
            } else {
                field.appendCodePoint(c);
            }
        }
        if (quote != null) {
            throw new Why(CobolSql.debug(text) + " has a quote which is not closed");
        }
        out.add(new Pair<>(field.toString(), quoted));
        return out;
    }

    /** `Cell`: a value in a row. */
    static final class Cell {
        enum Is {
            NULL,
            VALUE,
            DATETIME,
            BOOLEAN
        }

        final Is is;
        final Value value;
        final Datetime datetime;
        final boolean truth;
        /** The type of the column of the query which the database gave it from, as the JDBC driver names it; null where it is not known. */
        final String column;

        private Cell(Is is, Value value, Datetime datetime, boolean truth) {
            this(is, value, datetime, truth, null);
        }

        private Cell(Is is, Value value, Datetime datetime, boolean truth, String column) {
            this.column = column;
            this.is = is;
            this.value = value;
            this.datetime = datetime;
            this.truth = truth;
        }

        static final Cell NULL = new Cell(Is.NULL, null, null, false);

        static Cell value(Value v) {
            return new Cell(Is.VALUE, v, null, false);
        }

        /** The same cell, of a column of the type `column`; a NULL stays without it. */
        Cell of(String column) {
            return is == Is.NULL ? this : new Cell(is, value, datetime, truth, column);
        }

        static Cell datetime(Datetime d) {
            return new Cell(Is.DATETIME, null, d, false);
        }

        static Cell bool(boolean b) {
            return new Cell(Is.BOOLEAN, null, null, b);
        }
    }

    /** `Datetime`: year, month and day; hour, minute and second; the digits of the fraction of a second. */
    static final class Datetime {
        final int[] date;
        final int[] time;
        final String fraction;

        Datetime(int[] date, int[] time, String fraction) {
            this.date = date;
            this.time = time;
            this.fraction = fraction;
        }

        /** `Datetime::iso` */
        String iso() {
            List<String> parts = new ArrayList<>();
            if (date != null) {
                parts.add(String.format(Locale.ROOT, "%04d-%02d-%02d", date[0], date[1], date[2]));
            }
            if (time != null) {
                parts.add(String.format(Locale.ROOT, "%02d:%02d:%02d", time[0], time[1], time[2]) + (fraction == null ? "" : "." + fraction));
            }
            return String.join(" ", parts);
        }

        /** `Datetime::date_of` */
        static int[] dateOf(String text) {
            if (text.length() != 10 || text.charAt(4) != '-' || text.charAt(7) != '-' || !isAscii(text)) {
                return null;
            }
            Integer y = number(text.substring(0, 4));
            Integer m = number(text.substring(5, 7));
            Integer d = number(text.substring(8, 10));
            if (y == null || m == null || d == null) {
                return null;
            }
            return m >= 1 && m <= 12 && d >= 1 && d <= daysIn(y, m) ? new int[] {y, m, d} : null;
        }

        /** `Datetime::time_of` */
        static int[] timeOf(String text) {
            if (text.length() != 8 || text.charAt(2) != ':' || text.charAt(5) != ':' || !isAscii(text)) {
                return null;
            }
            Integer h = number(text.substring(0, 2));
            Integer m = number(text.substring(3, 5));
            Integer s = number(text.substring(6, 8));
            if (h == null || m == null || s == null) {
                return null;
            }
            return h < 24 && m < 60 && s < 60 ? new int[] {h, m, s} : null;
        }

        /** `Datetime::of` */
        static Datetime of(String key, String text) {
            switch (key) {
                case "date" -> {
                    int[] d = dateOf(text);
                    return d == null ? null : new Datetime(d, null, null);
                }
                case "time" -> {
                    int[] t = timeOf(text);
                    return t == null ? null : new Datetime(null, t, null);
                }
                case "timestamp" -> {
                    int space = text.indexOf(' ');
                    if (space < 0) {
                        return null;
                    }
                    String date = text.substring(0, space);
                    String rest = text.substring(space + 1);
                    String time = rest;
                    String fraction = null;
                    int point = rest.indexOf('.');
                    if (point >= 0) {
                        String f = rest.substring(point + 1);
                        if (!f.isEmpty() && f.length() <= 9 && f.chars().allMatch(c -> c >= '0' && c <= '9')) {
                            time = rest.substring(0, point);
                            fraction = f;
                        } else {
                            return null;
                        }
                    }
                    int[] d = dateOf(date);
                    int[] t = timeOf(time);
                    return d == null || t == null ? null : new Datetime(d, t, fraction);
                }
                default -> {
                    return null;
                }
            }
        }
    }

    /** `number`: digits only. */
    static Integer number(String text) {
        if (text.isEmpty() || !text.chars().allMatch(c -> c >= '0' && c <= '9')) {
            return null;
        }
        try {
            return Integer.parseInt(text);
        } catch (NumberFormatException e) {
            return null;
        }
    }

    /** `days_in`: in the Gregorian calendar. */
    static int daysIn(int year, int month) {
        return switch (month) {
            case 2 -> year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) ? 29 : 28;
            case 4, 6, 9, 11 -> 30;
            default -> 31;
        };
    }

    /** `datetime_cell`: `{ date = "2026-12-17" }` and the like; null if it is not one of them. */
    private static Object datetimeCell(Object v) {
        if (!(v instanceof TomlTable t) || !t.inline || t.map.size() != 1) {
            return null;
        }
        Map.Entry<String, Object> e = t.map.entrySet().iterator().next();
        String key = e.getKey();
        if (!List.of("date", "time", "timestamp").contains(key)) {
            return null;
        }
        String example = switch (key) {
            case "date" -> "\"2026-12-17\"";
            case "time" -> "\"13:05:09\"";
            default -> "\"2026-12-17 13:05:09.123456\"";
        };
        Datetime d = e.getValue() instanceof String text ? Datetime.of(key, text) : null;
        if (d == null) {
            return key + " must be a text such as " + example;
        }
        return Cell.datetime(d);
    }

    /** `ANYTHING`: stands for any words in the statement of an answer. */
    static final String ANYTHING = "...";

    /** `words`: the words and signs of an SQL statement, those outside of quotes in upper case. */
    static List<String> words(String text) {
        List<String> out = new ArrayList<>();
        int at = 0;
        while (at < text.length()) {
            String rest = text.substring(at);
            int c = rest.codePointAt(0);
            int length;
            if (c == '"' || c == '\'') {
                int i = rest.indexOf(c, 1);
                length = i < 0 ? rest.length() : i + 1;
            } else if (c == '/' && rest.startsWith("/*")) {
                int i = rest.indexOf("*/", 2);
                length = i < 0 ? rest.length() : i + 2;
            } else if (c == '-' && rest.startsWith("--")) {
                int i = rest.indexOf('\n');
                length = i < 0 ? rest.length() : i;
            } else if (rest.startsWith(ANYTHING)) {
                length = ANYTHING.length();
            } else if (isWordChar(c)) {
                int i = 0;
                while (i < rest.length() && isWordChar(rest.codePointAt(i))) {
                    i += Character.charCount(rest.codePointAt(i));
                }
                length = i;
            } else {
                length = Character.charCount(c);
            }
            String word = rest.substring(0, length);
            if (CobolSql.isWhitespace(c) || c == '/' && word.startsWith("/*") || c == '-' && word.startsWith("--")) {
                // nothing
            } else if (c == '"' || c == '\'') {
                out.add(word);
            } else {
                out.add(word.toUpperCase(Locale.ROOT));
            }
            at += length;
        }
        if (!out.isEmpty() && out.get(out.size() - 1).equals(";")) {
            out.remove(out.size() - 1);
        }
        return out;
    }

    private static boolean isWordChar(int c) {
        return CobolSql.isAlphanumeric(c) || c == '_' || c == '#' || c == '$' || c == '@';
    }

    /** `fits`: whether a pattern, which can have `...` in it, is for these words. */
    static boolean fits(List<String> pattern, List<String> words) {
        int i = 0;
        int j = 0;
        int[] again = null;
        while (j < words.size()) {
            if (i < pattern.size() && pattern.get(i).equals(ANYTHING)) {
                again = new int[] {i, j};
                i += 1;
            } else if (i < pattern.size() && pattern.get(i).equals(words.get(j))) {
                i += 1;
                j += 1;
            } else if (again != null) {
                again = new int[] {again[0], again[1] + 1};
                i = again[0] + 1;
                j = again[1];
            } else {
                return false;
            }
        }
        for (; i < pattern.size(); i++) {
            if (!pattern.get(i).equals(ANYTHING)) {
                return false;
            }
        }
        return true;
    }

    /** The description which the run has, read once, from the file which cobaltite.input names. */
    private static Description loaded;

    /**
     * The file of the description of the input: the system property cobaltite.input, or else the environment
     * variable COBALTITE_INPUT, as a compiled program has it; null if there is none.
     */
    private static String path() {
        String path = System.getProperty("cobaltite.input");
        return path != null ? path : System.getenv("COBALTITE_INPUT");
    }

    /** Whether a run has a description. */
    static boolean given() {
        return path() != null;
    }

    /** The description of the run. */
    static Description description() {
        if (loaded == null) {
            String path = path();
            String text;
            try {
                text = Files.readString(Path.of(path), StandardCharsets.UTF_8);
            } catch (IOException e) {
                throw new CobolSql.Wrong(path + ": " + e.getMessage());
            }
            loaded = parse(text, path);
        }
        return loaded;
    }

    /**
     * Reads the description of the run, if one is given, and tells the runtime what it says outside of EXEC SQL:
     * that there is no operator for STOP with a literal, where the files are, and the environment variables. main of every translated program
     * does this before the program starts, so that what Java refuses of it is refused before anything is executed;
     * `Cobol.describe` does it when a program which runs without such a main first needs it.
     */
    static void describe() {
        if (given()) {
            Description d = description();
            Cobol.described(d.files, d.hasOtherFiles, d.now, d.nowOfComputer, d.environment);
        }
    }

    /** Why something of a description cannot be used, and the line, 0 if not known. */
    static final class Problem extends RuntimeException implements Cobol.Noted {
        private static final long serialVersionUID = 1L;
        final int line;

        Problem(String message, int line) {
            super(message, null, false, false);
            Cobol.Left.here();
            this.line = line;
        }
    }

    private static Problem problem(String message, Object item) {
        Integer line = item == null ? null : LINES.get(item);
        return new Problem(message, line == null ? 0 : line);
    }

    /** The line of each value of the TOML which is read, by its identity. */
    private static final IdentityHashMap<Object, Integer> LINES = new IdentityHashMap<>();

    /** `Description::parse`, of what Java takes. */
    static Description parse(String text, String file) {
        try {
            TomlTable document = new Toml(text).document();
            Object format = document.map.get("format");
            if (format == null) {
                throw new Problem("a description of the input must say which format it has: format = 1", 0);
            }
            if (!(format instanceof TomlInteger f) || f.value.compareTo(BigInteger.ONE) < 0) {
                throw problem("format must be 1", format);
            }
            if (f.value.compareTo(BigInteger.ONE) > 0) {
                throw problem("this file has format " + f.value + ", for which a newer version of Cobaltite is needed", format);
            }
            Description out = new Description();
            out.name = file;
            out.file = file;
            for (Map.Entry<String, Object> e : document.map.entrySet()) {
                if (!e.getKey().equals("format")) {
                    entry(out, e.getKey(), e.getValue());
                }
            }
            if (out.parm != null && !out.parameters.isEmpty()) {
                throw problem("parm and parameters cannot both be there: parm is what the program is called with", document.map.get("parm"));
            }
            // Without connect the answers stand for the database; with it they can stand only for the blocks of PL/SQL, of plsql = "mock".
            boolean answersAll = out.database != null && out.database.connect() != null && !out.database.mock();
            if (answersAll && (!out.sql.isEmpty() || out.otherSql != null)) {
                throw problem("database with connect cannot be there with sql or other-sql: the database answers every statement, and the interpreter of PL/SQL the blocks of plsql = \"interpreter\"", document.map.get("database"));
            }
            return out;
        } catch (Problem p) {
            throw new CobolSql.Wrong(p.line > 0 ? file + ", line " + p.line + ": " + p.getMessage() : file + ": " + p.getMessage());
        }
    }

    /** The keys of a description which are not of SQL, which a program in Java does not take. */
    private static final List<String> NOT_OF_SQL = List.of("accept", "keys", "arguments", "tick", "communication", "cics", "ims",
            "switches", "debugging", "calls");

    /** `Description::entry`, of what Java takes. */
    private static void entry(Description self, String key, Object item) {
        switch (key) {
            case "name" -> self.name = text(key, item);
            // Where the files are, by the name to which each is assigned, from the folder of the description, as
            // `Description::entry` reads them (docs/using/input/README.md, files); `Cobol.describedFile` finds them.
            case "files" -> {
                for (Map.Entry<String, Object> e : table(key, item).map.entrySet()) {
                    String path = text("files." + e.getKey(), e.getValue());
                    self.files.put(e.getKey(), Path.of(self.file).resolveSibling(path).toString());
                }
            }
            // Files which are not in `files` are found as without a description (docs/using/input/README.md,
            // other-files): the only value, as `Description::entry` takes it.
            // The date and time which the program gets (docs/using/input/README.md, now): stopped at a moment, or that of
            // the computer, as `Description::entry` reads it; `tick`, which lets it go on, is not taken yet.
            case "now" -> {
                if (item instanceof TomlDatetime t) {
                    self.now = stoppedAt(t.text);
                    if (self.now == null) {
                        throw problem("now must have a date, a time, and the difference to Greenwich: now = 2024-12-31T08:30:00+01:00", item);
                    }
                    self.nowOfComputer = false;
                } else if ("computer".equals(item instanceof String s ? s : null)) {
                    self.now = null;
                    self.nowOfComputer = true;
                } else {
                    throw problem("now must be a date and time, or \"computer\"", item);
                }
            }
            case "other-files" -> {
                if (!"environment".equals(item instanceof String s ? s : null)) {
                    throw problem("other-files must be \"environment\"", item);
                }
                self.hasOtherFiles = true;
            }
            case "environment" -> {
                for (Map.Entry<String, Object> e : table(key, item).map.entrySet()) {
                    String value = e.getValue() instanceof TomlBool b && !b.value ? null : text("environment." + e.getKey(), e.getValue());
                    self.environment.put(e.getKey(), value);
                }
            }
            case "sql" -> {
                for (TomlTable t : tables(key, item)) {
                    self.sql.add(answer(t));
                }
            }
            case "error-maps" -> {
                for (Map.Entry<String, Object> e : table(key, item).map.entrySet()) {
                    String name = e.getKey();
                    Object records = e.getValue();
                    String wrong = "the error map " + name + " must be a list of records, such as [\"1, 21000, , -811, 21000\"]";
                    if (!(records instanceof TomlArray all) || all.ofTables) {
                        throw problem(wrong, records);
                    }
                    List<MapRecord> read = new ArrayList<>();
                    for (Object r : all.items) {
                        if (!(r instanceof String t)) {
                            throw problem(wrong, records);
                        }
                        try {
                            read.add(MapRecord.of(t));
                        } catch (Why why) {
                            throw problem("in the error map " + name + ": " + why.getMessage(), records);
                        }
                    }
                    self.errorMaps.put(name, read);
                }
            }
            case "other-sql" -> {
                Ending ending = new Ending();
                boolean hasCode = false;
                for (Map.Entry<String, Object> e : table(key, item).map.entrySet()) {
                    hasCode |= e.getKey().equals("sqlcode");
                    if (!ending.set(e.getKey(), e.getValue())) {
                        throw unknown(e.getKey(), "other-sql", e.getValue());
                    }
                }
                if (!hasCode) {
                    throw problem("other-sql needs sqlcode", item);
                }
                self.otherSql = ending;
            }
            case "not-found" -> {
                int code = integer(key, item);
                self.notFound = code;
                if (code <= 0) {
                    throw problem("not-found must be more than zero", item);
                }
            }
            case "database" -> {
                String kind = null;
                Object kindItem = null;
                String connect = null;
                String plsql = null;
                Object plsqlItem = null;
                Session session = null;
                Object sessionItem = null;
                for (Map.Entry<String, Object> e : table(key, item).map.entrySet()) {
                    switch (e.getKey()) {
                        case "kind" -> {
                            kind = text(e.getKey(), e.getValue());
                            kindItem = e.getValue();
                        }
                        case "connect" -> connect = text(e.getKey(), e.getValue());
                        case "session" -> {
                            session = sessionValues(e.getValue());
                            sessionItem = e.getValue();
                        }
                        case "default" -> throw problem("database has no default: where CONNECT connects is connect", e.getValue());
                        case "plsql" -> {
                            String p = text(e.getKey(), e.getValue());
                            if (!List.of("database", "interpreter", "mock").contains(p)) {
                                throw problem("plsql " + p + " is not known: it can be \"database\", \"interpreter\" or \"mock\"", e.getValue());
                            }
                            plsql = p;
                            plsqlItem = e.getValue();
                        }
                        default -> throw unknown(e.getKey(), "database", e.getValue());
                    }
                }
                if (kind == null) {
                    throw problem("database needs kind, which can be \"oracle\" or \"oracle:\" and the major version, such as \"oracle:23\"", item);
                }
                Integer version = null;
                int colon = kind.indexOf(':');
                // The kinds of OpenESQL through ODBC (`Server` of lib.rs; input.md, "A database through ODBC"), which the
                // Java runtime does not have yet (T0063 split, part 2: JDBC).
                String server = colon < 0 ? kind : kind.substring(0, colon);
                if (List.of("sqlserver", "postgresql", "mysql", "db2").contains(server)) {
                    throw problem("the kind of database " + kind + ", OpenESQL through ODBC, is not in Java yet: the Java runtime runs Pro*COBOL with \"oracle\" and OpenESQL with the answers of a description", kindItem);
                }
                if (colon < 0 && !kind.equals("oracle") || colon >= 0 && !kind.substring(0, colon).equals("oracle")) {
                    throw problem("the kind of database " + kind + " is not known: it can be \"oracle\" or \"oracle:\" and the major version, such as \"oracle:23\"", kindItem);
                }
                if (colon >= 0) {
                    String text = kind.substring(colon + 1);
                    int v = -1;
                    // Only the digits of the number, as 23 and not 23.26 nor 023 (`u16` in Rust).
                    if (!text.isEmpty() && text.length() <= 5 && text.chars().allMatch(c -> c >= '0' && c <= '9')) {
                        v = Integer.parseInt(text);
                    }
                    if (v <= 0 || v > 65535 || !Integer.toString(v).equals(text)) {
                        throw problem("the kind of database " + kind + " is not known: the version after \"oracle:\" is the major version, such as 23", kindItem);
                    }
                    version = v;
                }
                String supported = INTERPRETED.stream().map(v -> "\"oracle:" + v + "\"").collect(java.util.stream.Collectors.joining(", "));
                if (plsql == null) {
                    plsql = connect != null ? "database" : "mock";
                } else if (plsql.equals("database") && connect == null) {
                    throw problem("plsql \"database\" needs connect: without it there is no database for the blocks of PL/SQL", plsqlItem);
                } else if (plsql.equals("interpreter") && version == null) {
                    throw problem("plsql \"interpreter\" needs the version of Oracle in kind, which can be " + supported, plsqlItem);
                } else if (plsql.equals("interpreter") && !INTERPRETED.contains(version)) {
                    throw problem("not supported: the interpreter of PL/SQL for Oracle Database " + version + "; it is for " + supported + " only", plsqlItem);
                }
                // [database.session]: the values of the session functions of the interpreter without a database. With connect the
                // database answers them; without plsql = "interpreter" the interpreter does not run the blocks of PL/SQL.
                if (session != null) {
                    if (connect != null) {
                        throw problem("database with connect cannot be there with session: the database answers the session functions then", sessionItem);
                    }
                    if (!plsql.equals("interpreter")) {
                        throw problem("session needs plsql = \"interpreter\": without it the description of the input answers the blocks of PL/SQL, not the interpreter", sessionItem);
                    }
                }
                self.database = new Database(version, connect, plsql, session);
            }
            case "bfiles" -> {
                self.bfiles.clear();
                for (TomlTable t : tables(key, item)) {
                    self.bfiles.add(bfile(t));
                }
            }
            case "parm" -> {
                String parm = text(key, item);
                // Its length has to fit into a halfword, in the bytes of the encoding of the source, which is not known here (see
                // `CobolSql.parameters`): a character has one byte at least in every encoding of a source, as `Description::parse`.
                if (parm.codePointCount(0, parm.length()) > Short.MAX_VALUE) {
                    throw problem("parm is too long", item);
                }
                self.parm = parm;
            }
            case "parameters" -> {
                self.parameters.clear();
                for (TomlTable t : tables(key, item)) {
                    self.parameters.add(parameter(t));
                }
            }
            // IBM MQ (docs/execution/communication.md, "IBM MQ: the mode \"ibm-mq\""): cobaltite run and compiled programs pass the calls to
            // the C client of IBM MQ; Java stays pure Java, without a client of its own, so it makes none.
            // Hitachi OpenTP1 (docs/using/input/README.md, "OpenTP1"): cobaltite run executes its programs, compiled programs the single-process
            // base; Java does not yet.
            case "opentp1" -> throw problem("opentp1 is not taken by a program translated to Java: the programs of OpenTP1 (CALL 'CBLDCRPC' and the others) "
                    + "are executed by cobaltite run and, for its single-process base, by compiled programs, not yet by Java; nothing was executed", item);
            case "mq" -> throw problem("mq is not taken by a program translated to Java: the calls of IBM MQ (CALL 'MQCONN' and the others) are made "
                    + "only by cobaltite run and by compiled programs, through the C client of IBM MQ, and Java has no client of IBM MQ; nothing was executed", item);
            default -> {
                if (NOT_OF_SQL.contains(key)) {
                    throw problem(key + " is not taken by a program translated to Java, which takes only what EXEC SQL needs of a description of the input, where files are and the time: "
                            + "name, environment, files, other-files, now, sql, other-sql, error-maps, not-found, bfiles and database", item);
                }
                throw problem(key + " is not something which a description of the input has", item);
            }
        }
    }

    /** `answer` */
    private static Answer answer(TomlTable table) {
        Answer a = new Answer();
        boolean hasCode = false;
        List<String> statement = null;
        for (Map.Entry<String, Object> e : table.map.entrySet()) {
            String key = e.getKey();
            Object item = e.getValue();
            hasCode |= key.equals("sqlcode");
            switch (key) {
                case "statement" -> statement = words(text(key, item));
                case "with" -> a.with = withOf(item);
                case "rows" -> a.rows = rowsOf(item);
                case "columns" -> {
                    a.columns = new ArrayList<>();
                    for (TomlTable t : tables(key, item)) {
                        a.columns.add(column(t));
                    }
                }
                case "opens" -> a.opens = opened(key, item);
                case "result-sets" -> {
                    String wrong = "result-sets must be a list of the rows of each result set after that of rows: [[[\"A\"]], []]";
                    if (!(item instanceof TomlArray all) || all.ofTables) {
                        throw problem(wrong, item);
                    }
                    for (Object set : all.items) {
                        try {
                            a.resultSets.add(rowsOf(set));
                        } catch (Problem p) {
                            throw TOO_MANY_DIGITS.equals(p.getMessage()) || TOO_MANY_FOR_ORACLE.equals(p.getMessage()) ? p : problem(wrong, item);
                        }
                    }
                }
                case "sets" -> a.sets = itemsOrNull(key, item);
                case "repeat" -> a.repeats = yesOrNo(key, item);
                default -> {
                    if (!a.ending.set(key, item)) {
                        throw unknown(key, "an answer of SQL", item);
                    }
                }
            }
        }
        if (statement == null || statement.isEmpty()) {
            throw new Problem("an answer of SQL must have a statement", table.line);
        }
        a.statement = statement;
        if (a.rows == null && a.columns == null && !hasCode) {
            throw new Problem("an answer of SQL must have rows or sqlcode", table.line);
        }
        if (a.columns != null && (a.rows != null || !a.sets.isEmpty() || a.ending.code < 0)) {
            throw new Problem("columns are only for DESCRIBE, which does not have rows or sets, nor an error", table.line);
        }
        // Rows before the error are of host tables of Pro*COBOL (`CobolSql.answered`).
        if (a.rows != null && a.rows.isEmpty() && a.ending.code < 0) {
            throw new Problem("there are no rows after an error, but sqlcode is negative", table.line);
        }
        if (!a.resultSets.isEmpty() && a.rows == null) {
            throw new Problem("result-sets are those after the first one, which rows has", table.line);
        }
        a.line = table.line;
        a.tellsCode = hasCode;
        return a;
    }

    /** `with_of`: `{ NAME = "A", N = 1, I = { null = true } }` */
    private static List<Pair<String, Cell>> withOf(Object item) {
        List<Pair<String, Cell>> out = new ArrayList<>();
        for (Map.Entry<String, Object> e : table("with", item).map.entrySet()) {
            String name = e.getKey();
            Cell cell = cellOf(e.getValue());
            if (cell == null) {
                throw problem(notAValue(e.getValue(), name + " must be a text, a number, true, false, a date, a time, a timestamp, bytes as { hex = \"00FF\" } or { null = true }"), e.getValue());
            }
            String n = name;
            while (n.startsWith(":")) {
                n = n.substring(1);
            }
            out.add(new Pair<>(n.replace(" ", "").toUpperCase(Locale.ROOT), cell));
        }
        return out;
    }

    /** `column` */
    private static Column column(TomlTable table) {
        String name = null;
        Integer kind = null;
        Integer length = null;
        Integer ccsid = null;
        Integer oKind = null;
        Long oLength = null;
        Long precision = null;
        Long scale = null;
        Long nullable = null;
        Long octetLength = null;
        Long internalLength = null;
        String characterSet = null;
        Long national = null;
        for (Map.Entry<String, Object> e : table.map.entrySet()) {
            String key = e.getKey();
            Object item = e.getValue();
            switch (key) {
                case "name" -> name = text(key, item);
                case "type" -> kind = integer(key, item);
                case "length" -> {
                    if (item instanceof TomlArray a && !a.ofTables) {
                        if (a.items.size() == 2 && a.items.get(0) instanceof TomlInteger p && a.items.get(1) instanceof TomlInteger s
                                && p.value.signum() >= 0 && p.value.intValue() <= 255 && p.value.bitLength() < 16
                                && s.value.signum() >= 0 && s.value.intValue() <= 255 && s.value.bitLength() < 16) {
                            length = p.value.intValue() * 256 + s.value.intValue();
                        } else {
                            throw problem("length must be an integer, or a precision and a scale: [7, 2]", item);
                        }
                    } else {
                        length = integer(key, item);
                    }
                }
                case "ccsid" -> {
                    if (item instanceof TomlInteger i && i.value.signum() >= 0 && i.value.compareTo(BigInteger.valueOf(65535)) <= 0) {
                        ccsid = i.value.intValue();
                    } else {
                        throw problem("ccsid must be an integer from 0 to 65535", item);
                    }
                }
                case "oracle-type" -> oKind = integer(key, item);
                case "oracle-length" -> oLength = longOf(key, item);
                case "precision" -> precision = longOf(key, item);
                case "scale" -> scale = longOf(key, item);
                case "nullable" -> nullable = longOf(key, item);
                case "octet-length" -> octetLength = longOf(key, item);
                case "internal-length" -> internalLength = longOf(key, item);
                case "character-set" -> characterSet = text(key, item);
                case "national-character" -> national = longOf(key, item);
                default -> throw unknown(key, "a column", item);
            }
        }
        boolean hasOracle = oKind != null || oLength != null || precision != null || scale != null || nullable != null || octetLength != null
                || internalLength != null || national != null || characterSet != null;
        Column c = new Column();
        if (!hasOracle) {
            if (name == null || kind == null || length == null) {
                throw new Problem("a column must have name, type and length, as Db2 has them in SQLNAME, SQLTYPE and SQLLEN", table.line);
            }
            if (kind >= 404 && kind <= 413) {
                throw new Problem("not supported: the type of a column is that of a LOB, which needs two variables in an SQLDA", table.line);
            }
            if (isString(kind) && ccsid == null) {
                throw new Problem("a column of the type " + kind + " needs ccsid, which DESCRIBE puts into SQLDATA; it is 65535 for FOR BIT DATA", table.line);
            }
            if (!isString(kind) && ccsid != null) {
                throw new Problem("ccsid is only for columns of character and graphic strings, not of the type " + kind, table.line);
            }
            c.name = name;
            c.kind = kind;
            c.length = length;
            c.ccsid = ccsid;
            return c;
        }
        if (name == null) {
            throw new Problem("a column must have name, oracle-type and oracle-length", table.line);
        }
        if (oKind == null || oLength == null) {
            throw new Problem("a column with oracle-type must have oracle-length as well", table.line);
        }
        if (kind != null || length != null || ccsid != null) {
            throw new Problem("a column has type, length and ccsid of Db2, or oracle-type and oracle-length of Pro*COBOL, not both", table.line);
        }
        OracleColumn o = new OracleColumn();
        o.kind = oKind;
        o.length = oLength;
        o.precision = precision;
        o.scale = scale;
        o.nullable = nullable;
        o.octetLength = octetLength;
        o.internalLength = internalLength;
        o.characterSet = characterSet;
        o.national = national;
        c.name = name;
        c.oracle = o;
        return c;
    }

    private static long longOf(String key, Object item) {
        if (item instanceof TomlInteger i && i.value.bitLength() < 64) {
            return i.value.longValue();
        }
        throw problem(key + " must be an integer", item);
    }

    /** `is_string` */
    static boolean isString(int kind) {
        int k = kind & ~1;
        return k == 448 || k == 452 || k == 454 || k == 456 || k == 464 || k == 468 || k == 472;
    }

    /** `cell_of`: `{ null = true }`, `true`, `false` or a value; null if it is none. */
    private static Cell cellOf(Object v) {
        if (v instanceof TomlBool b) {
            return Cell.bool(b.value);
        }
        if (v instanceof TomlTable t && t.inline && t.map.size() == 1 && t.map.containsKey("null")) {
            return t.map.get("null") instanceof TomlBool b && b.value ? Cell.NULL : null;
        }
        Object d = datetimeCell(v);
        if (d != null) {
            return d instanceof Cell c ? c : null;
        }
        Value value = valueIn(v);
        return value == null ? null : Cell.value(value);
    }

    /** `rows_of`: `[["A", 1], ["B", { null = true }]]` */
    private static List<List<Cell>> rowsOf(Object item) {
        String wrong = "rows must be a list of rows, which are lists of values: [[\"A\", 1], [\"B\", { null = true }]]";
        if (!(item instanceof TomlArray all) || all.ofTables) {
            throw problem(wrong, item);
        }
        List<List<Cell>> out = new ArrayList<>();
        for (Object r : all.items) {
            if (!(r instanceof TomlArray row) || row.ofTables) {
                throw problem(wrong, r);
            }
            List<Cell> cells = new ArrayList<>();
            for (Object v : row.items) {
                if (v instanceof TomlTable t && t.inline && t.map.size() == 1 && t.map.containsKey("null")) {
                    if (t.map.get("null") instanceof TomlBool b && b.value) {
                        cells.add(Cell.NULL);
                        continue;
                    }
                    throw problem(wrong, v);
                }
                Object d = datetimeCell(v);
                if (d instanceof Cell c) {
                    cells.add(c);
                    continue;
                }
                if (d instanceof String why) {
                    throw problem(why, v);
                }
                if (v instanceof TomlBool b) {
                    cells.add(Cell.bool(b.value));
                    continue;
                }
                Value value = givenByOracle(v);
                if (value == null) {
                    throw problem(notGiven(v, "a value must be a text, a number, true, false, { hex = \"00FF\" }, { date = \"2026-12-17\" }, { time = \"13:05:09\" }, "
                            + "{ timestamp = \"2026-12-17 13:05:09.123456\" } or { null = true }"), v);
                }
                cells.add(Cell.value(value));
            }
            out.add(cells);
        }
        return out;
    }

    /** `opened` */
    private static List<Pair<ItemName, List<List<Cell>>>> opened(String key, Object item) {
        List<Pair<ItemName, List<List<Cell>>>> out = new ArrayList<>();
        for (Map.Entry<String, Object> e : table(key, item).map.entrySet()) {
            ItemName name = itemName(e.getKey());
            if (name == null) {
                throw problem(e.getKey() + " is not the name of an item, such as A or \"A OF B\"", e.getValue());
            }
            out.add(new Pair<>(name, rowsOf(e.getValue())));
        }
        return out;
    }

    /** `items` */
    private static List<Pair<ItemName, Value>> items(String key, Object item) {
        List<Pair<ItemName, Value>> out = new ArrayList<>();
        for (Map.Entry<String, Object> e : table(key, item).map.entrySet()) {
            ItemName name = itemName(e.getKey());
            if (name == null) {
                throw problem(e.getKey() + " is not the name of an item, such as A, \"A OF B\" or \"A(1, 2)\"", e.getValue());
            }
            out.add(new Pair<>(name, valueOf(e.getKey(), e.getValue())));
        }
        return out;
    }

    /** `items_or_null`: as `items`, where an item can also get `{ null = true }`, which is null. */
    private static List<Pair<ItemName, Value>> itemsOrNull(String key, Object item) {
        List<Pair<ItemName, Value>> out = new ArrayList<>();
        for (Map.Entry<String, Object> e : table(key, item).map.entrySet()) {
            String name = e.getKey();
            Object value = e.getValue();
            ItemName nameOf = itemName(name);
            if (nameOf == null) {
                throw problem(name + " is not the name of an item, such as A, \"A OF B\" or \"A(1, 2)\"", value);
            }
            if (value instanceof TomlTable t && t.inline && t.map.size() == 1 && t.map.containsKey("null")) {
                if (t.map.get("null") instanceof TomlBool b && b.value) {
                    out.add(new Pair<>(nameOf, null));
                    continue;
                }
                throw problem(name + " can be { null = true }, but not { null = false }", value);
            }
            Value given = givenByOracle(value);
            if (given == null && value instanceof TomlFloat) {
                throw problem(notGiven(value, ""), value);
            }
            out.add(new Pair<>(nameOf, given != null ? given : valueOf(name, value)));
        }
        return out;
    }

    /** `item_name` */
    static ItemName itemName(String text) {
        String upper = text.toUpperCase(Locale.ROOT);
        String names = upper;
        String subscripts = "";
        int open = upper.indexOf('(');
        if (open >= 0) {
            names = upper.substring(0, open);
            String rest = CobolSql.trimEnd(upper.substring(open + 1));
            if (!rest.endsWith(")")) {
                return null;
            }
            subscripts = rest.substring(0, rest.length() - 1);
        }
        List<Long> numbers = new ArrayList<>();
        for (String s : subscripts.split("[, ]")) {
            if (s.isEmpty()) {
                continue;
            }
            try {
                if (!s.chars().allMatch(c -> c >= '0' && c <= '9') && !(s.startsWith("+") && s.length() > 1)) {
                    return null;
                }
                numbers.add(Long.parseUnsignedLong(s.startsWith("+") ? s.substring(1) : s));
            } catch (NumberFormatException e) {
                return null;
            }
        }
        List<String> words = new ArrayList<>();
        for (String w : names.strip().split("\\s+")) {
            if (!w.isEmpty()) {
                words.add(w);
            }
        }
        if (words.isEmpty()) {
            return null;
        }
        List<String> groups = new ArrayList<>();
        for (int i = 1; i < words.size(); i += 2) {
            if (!words.get(i).equals("OF") && !words.get(i).equals("IN")) {
                return null;
            }
            if (i + 1 >= words.size()) {
                return null;
            }
            groups.add(words.get(i + 1));
        }
        return new ItemName(text, words.get(0), groups, numbers);
    }

    /** `Bfile`: a file which `LOB FILE SET` and `BFILENAME` give (Pro*COBOL Programmer's Guide 10.2, 13-6, 13-12). */
    record Bfile(String directory, String filename, byte[] content) {
    }

    /** `bfile` */
    private static Bfile bfile(TomlTable table) {
        String directory = null;
        String filename = null;
        byte[] content = null;
        for (Map.Entry<String, Object> e : table.map.entrySet()) {
            String key = e.getKey();
            Object item = e.getValue();
            switch (key) {
                case "directory" -> directory = text(key, item);
                case "filename" -> filename = text(key, item);
                case "content" -> {
                    Value v = valueOf(key, item);
                    if (v.isText()) {
                        content = v.text.getBytes(StandardCharsets.UTF_8);
                    } else if (v.isBytes()) {
                        content = v.bytes;
                    } else {
                        throw problem("content must be a text, or bytes as { hex = \"00FF\" }", item);
                    }
                }
                default -> throw unknown(key, "a BFILE", item);
            }
        }
        if (directory == null || filename == null || content == null) {
            throw problem("a BFILE must have a directory, a filename and a content", table);
        }
        return new Bfile(directory, filename, content);
    }

    /**
     * `session_values`: `[database.session]`: USER in `user`, UID in `uid`, and SYS_CONTEXT('USERENV', parameter) in `userenv` for each parameter, `false` for NULL;
     * a parameter is one of USERENV, in upper or lower case.
     */
    private static Session sessionValues(Object item) {
        String user = null;
        Integer uid = null;
        Map<String, String> userenv = new LinkedHashMap<>();
        for (Map.Entry<String, Object> e : table("session", item).map.entrySet()) {
            String key = e.getKey();
            Object value = e.getValue();
            switch (key) {
                case "user" -> user = text("user", value);
                case "uid" -> uid = integer("uid", value);
                case "userenv" -> {
                    for (Map.Entry<String, Object> p : table("userenv", value).map.entrySet()) {
                        String name = p.getKey();
                        String upper = name.toUpperCase(Locale.ROOT);
                        if (!USERENV.contains(upper)) {
                            throw problem("'" + name + "' is not a parameter of USERENV: SYS_CONTEXT('USERENV', '" + name + "') raises ORA-02003", p.getValue());
                        }
                        if (userenv.containsKey(upper)) {
                            throw problem("userenv has " + upper + " more than once", p.getValue());
                        }
                        String v = p.getValue() instanceof TomlBool b && !b.value ? null : text("userenv." + name, p.getValue());
                        userenv.put(upper, v);
                    }
                }
                default -> throw unknown(key, "session", value);
            }
        }
        return new Session(user, uid, userenv);
    }

    private static Problem unknown(String key, String what, Object item) {
        return problem(key + " is not something which " + what + " has", item);
    }

    private static String text(String key, Object item) {
        if (item instanceof String s) {
            return s;
        }
        throw problem(key + " must be a text", item);
    }

    private static boolean yesOrNo(String key, Object item) {
        if (item instanceof TomlBool b) {
            return b.value;
        }
        throw problem(key + " must be true or false", item);
    }

    private static int integer(String key, Object item) {
        if (item instanceof TomlInteger i && i.value.bitLength() < 32) {
            return i.value.intValue();
        }
        throw problem(key + " must be an integer, and not too large", item);
    }

    private static TomlTable table(String key, Object item) {
        if (item instanceof TomlTable t) {
            return t;
        }
        throw problem(key + " must be a table", item);
    }

    /** `tables`: `[[key]]`, or a list of tables in braces. */
    private static List<TomlTable> tables(String key, Object item) {
        String wrong = key + " must be a list of tables: [[" + key + "]]";
        if (!(item instanceof TomlArray all)) {
            throw problem(wrong, item);
        }
        List<TomlTable> out = new ArrayList<>();
        for (Object v : all.items) {
            if (!(v instanceof TomlTable t) || !all.ofTables && !t.inline) {
                throw problem(wrong, v);
            }
            out.add(t);
        }
        return out;
    }

    /** `value_of` */
    private static Value valueOf(String key, Object item) {
        Value v = valueIn(item);
        if (v == null) {
            throw problem(notAValue(item, key + " must be a text, a number, or bytes as { hex = \"00FF\" }"), item);
        }
        return v;
    }

    /** `TOO_MANY_DIGITS` */
    static final String TOO_MANY_DIGITS = "a number can have 38 digits, those after the point included, and this one needs more";

    /** `TOO_MANY_FOR_ORACLE` */
    private static final String TOO_MANY_FOR_ORACLE = "a number can have 38 digits, those after the point included, or be a NUMBER of Oracle, which has 20 pairs of digits on both "
            + "sides of the point, 39 or 40 digits, from 1e-130 to below 1e126 (SQL Language Reference 10.2, 2-10), and this one is neither";

    /** `not_given`: why a value of `rows` and `sets` is none. One beyond a double is refused where Rust reads the TOML (`not_toml`). */
    private static String notGiven(Object value, String otherwise) {
        if (value instanceof TomlFloat f && f.isFinite()) {
            return Double.isInfinite(Double.parseDouble(f.text.replace("_", ""))) ? TOO_MANY_DIGITS : TOO_MANY_FOR_ORACLE;
        }
        return otherwise;
    }

    /** `given_by_oracle`: a value which a database gives, in `rows` and `sets`, also a NUMBER which only Oracle has (`Value.longNumber`). */
    private static Value givenByOracle(Object value) {
        Value v = valueIn(value);
        if (v == null && value instanceof TomlFloat f && f.isFinite()) {
            BigDecimal n = CobolDatabase.longNumber(f.text.replace("_", ""));
            return n == null ? null : Value.longNumber(n);
        }
        return v;
    }

    /** `not_a_value`: `otherwise`, but for a number with more digits than `Decimal` keeps. */
    private static String notAValue(Object value, String otherwise) {
        return value instanceof TomlFloat f && f.isFinite() ? TOO_MANY_DIGITS : otherwise;
    }

    /**
     * `exact`: a number with a point or an exponent as it is written, with all its digits, which a double does not keep, without zeros
     * at its end but for one after the point; null if `Decimal` has no room for it, and for `inf` and `nan`.
     */
    private static BigDecimal exact(String written) {
        // 0 with any exponent, for which BigDecimal may have no room.
        if (written.split("[eE]")[0].chars().allMatch(c -> "+-0._".indexOf(c) >= 0)) {
            return new BigDecimal(BigInteger.ZERO, 1);
        }
        BigDecimal n;
        try {
            n = new BigDecimal(written.replace("_", "")).stripTrailingZeros();
        } catch (ArithmeticException | NumberFormatException e) {
            // The scale has 32 bits: 1e99999999999, and 100e2147483647 without its zeros.
            return null;
        }
        long more = Math.max(1L - n.scale(), 0);
        if (Math.max(n.precision() + more, n.scale() + more + 1) > 38) {
            return null;
        }
        return more > 0 ? n.setScale(1) : n;
    }

    /** `value_in` */
    private static Value valueIn(Object value) {
        if (value instanceof String s) {
            return Value.text(s);
        }
        if (value instanceof TomlInteger i) {
            return Value.number(new BigDecimal(i.value));
        }
        if (value instanceof TomlFloat f) {
            BigDecimal n = exact(f.text);
            return n == null ? null : Value.number(n);
        }
        if (value instanceof TomlTable t && t.inline && t.map.size() == 1 && t.map.get("hex") instanceof String hex) {
            if (hex.isEmpty() || hex.length() % 2 != 0) {
                return null;
            }
            byte[] bytes = new byte[hex.length() / 2];
            for (int i = 0; i < hex.length(); i++) {
                int d = Character.digit(hex.charAt(i), 16);
                if (d < 0 || hex.charAt(i) > 0x7F) {
                    return null;
                }
                bytes[i / 2] |= (byte) (i % 2 == 0 ? d << 4 : d);
            }
            return Value.bytes(bytes);
        }
        return null;
    }

    // -- a small TOML reader, for what descriptions have ---------------------------------------------------

    /** A table, with the line where it starts. */
    static final class TomlTable {
        final LinkedHashMap<String, Object> map = new LinkedHashMap<>();
        final int line;
        final boolean inline;
        /** It has a header of its own, or it is inline. */
        boolean defined;

        TomlTable(int line, boolean inline) {
            this.line = line;
            this.inline = inline;
        }
    }

    static final class TomlArray {
        final List<Object> items = new ArrayList<>();
        final boolean ofTables;

        TomlArray(boolean ofTables) {
            this.ofTables = ofTables;
        }
    }

    static final class TomlInteger {
        final BigInteger value;

        TomlInteger(BigInteger value) {
            this.value = value;
        }
    }

    /** As it is written. */
    static final class TomlFloat {
        final String text;

        TomlFloat(String text) {
            this.text = text;
        }

        /** Neither `inf` nor `nan`. */
        boolean isFinite() {
            return !text.endsWith("inf") && !text.endsWith("nan");
        }
    }

    static final class TomlBool {
        final boolean value;

        TomlBool(boolean value) {
            this.value = value;
        }
    }

    static final class TomlDatetime {
        final String text;

        TomlDatetime(String text) {
            this.text = text;
        }
    }

    /** Reads a TOML document. */
    private static final class Toml {
        private final String s;
        private int at;
        private int line = 1;

        Toml(String text) {
            this.s = text;
        }

        private Problem wrong(String message) {
            return new Problem(message, line);
        }

        private boolean atEnd() {
            return at >= s.length();
        }

        private char peek() {
            return at < s.length() ? s.charAt(at) : '\0';
        }

        private void skipSpaces() {
            while (!atEnd() && (peek() == ' ' || peek() == '\t')) {
                at++;
            }
        }

        private void skipComment() {
            if (peek() == '#') {
                while (!atEnd() && peek() != '\n') {
                    at++;
                }
            }
        }

        /** Spaces, comments and line ends. */
        private void skipAll() {
            while (!atEnd()) {
                skipSpaces();
                skipComment();
                if (peek() == '\r' && at + 1 < s.length() && s.charAt(at + 1) == '\n') {
                    at++;
                }
                if (peek() == '\n') {
                    at++;
                    line++;
                } else {
                    return;
                }
            }
        }

        private void endOfLine() {
            skipSpaces();
            skipComment();
            if (peek() == '\r') {
                at++;
            }
            if (!atEnd() && peek() != '\n') {
                throw wrong("expected the end of the line after a value");
            }
        }

        TomlTable document() {
            TomlTable root = new TomlTable(1, false);
            root.defined = true;
            TomlTable current = root;
            while (true) {
                skipAll();
                if (atEnd()) {
                    return root;
                }
                if (peek() == '[') {
                    int start = line;
                    boolean ofTables = at + 1 < s.length() && s.charAt(at + 1) == '[';
                    at += ofTables ? 2 : 1;
                    List<String> path = keyPath();
                    skipSpaces();
                    if (!s.startsWith(ofTables ? "]]" : "]", at)) {
                        throw wrong("a header of a table must end with " + (ofTables ? "]]" : "]"));
                    }
                    at += ofTables ? 2 : 1;
                    endOfLine();
                    TomlTable parent = navigate(root, path.subList(0, path.size() - 1));
                    String last = path.get(path.size() - 1);
                    Object there = parent.map.get(last);
                    if (ofTables) {
                        TomlArray array;
                        if (there == null) {
                            array = new TomlArray(true);
                            parent.map.put(last, array);
                            LINES.put(array, start);
                        } else if (there instanceof TomlArray a && a.ofTables) {
                            array = a;
                        } else {
                            throw wrong(last + " is defined twice");
                        }
                        current = new TomlTable(start, false);
                        current.defined = true;
                        LINES.put(current, start);
                        array.items.add(current);
                    } else {
                        if (there == null) {
                            current = new TomlTable(start, false);
                            LINES.put(current, start);
                            parent.map.put(last, current);
                        } else if (there instanceof TomlTable t && !t.defined && !t.inline) {
                            current = t;
                        } else {
                            throw wrong(last + " is defined twice");
                        }
                        current.defined = true;
                    }
                    continue;
                }
                keyValue(current);
                endOfLine();
            }
        }

        /** The table of a path from a table, made where it is not there; that of the last of an array of tables. */
        private TomlTable navigate(TomlTable from, List<String> path) {
            TomlTable t = from;
            for (String key : path) {
                Object there = t.map.get(key);
                if (there == null) {
                    TomlTable made = new TomlTable(line, false);
                    LINES.put(made, line);
                    t.map.put(key, made);
                    t = made;
                } else if (there instanceof TomlTable inner && !inner.inline) {
                    t = inner;
                } else if (there instanceof TomlArray a && a.ofTables && !a.items.isEmpty()) {
                    t = (TomlTable) a.items.get(a.items.size() - 1);
                } else {
                    throw wrong(key + " is defined twice");
                }
            }
            return t;
        }

        private void keyValue(TomlTable into) {
            List<String> path = keyPath();
            skipSpaces();
            if (peek() != '=') {
                throw wrong("expected = after a key");
            }
            at++;
            skipSpaces();
            Object value = value();
            TomlTable t = into;
            for (String key : path.subList(0, path.size() - 1)) {
                Object there = t.map.get(key);
                if (there == null) {
                    TomlTable made = new TomlTable(line, into.inline);
                    LINES.put(made, line);
                    t.map.put(key, made);
                    t = made;
                } else if (there instanceof TomlTable inner && !inner.defined) {
                    t = inner;
                } else {
                    throw wrong(key + " is defined twice");
                }
            }
            String last = path.get(path.size() - 1);
            if (t.map.containsKey(last)) {
                throw wrong(last + " is defined twice");
            }
            t.map.put(last, value);
        }

        private List<String> keyPath() {
            List<String> path = new ArrayList<>();
            while (true) {
                skipSpaces();
                path.add(key());
                skipSpaces();
                if (peek() != '.') {
                    return path;
                }
                at++;
            }
        }

        private String key() {
            char c = peek();
            if (c == '"') {
                return basicString();
            }
            if (c == '\'') {
                return literalString();
            }
            int start = at;
            while (!atEnd() && (Character.isLetterOrDigit(peek()) && peek() < 0x80 || peek() == '_' || peek() == '-')) {
                at++;
            }
            if (start == at) {
                throw wrong("expected a key");
            }
            return s.substring(start, at);
        }

        private Object value() {
            int start = line;
            Object v = rawValue();
            LINES.put(v, start);
            return v;
        }

        private Object rawValue() {
            char c = peek();
            if (s.startsWith("\"\"\"", at)) {
                return multilineBasic();
            }
            if (s.startsWith("'''", at)) {
                return multilineLiteral();
            }
            if (c == '"') {
                return new String(basicString());
            }
            if (c == '\'') {
                return new String(literalString());
            }
            if (c == '[') {
                at++;
                TomlArray array = new TomlArray(false);
                while (true) {
                    skipAll();
                    if (peek() == ']') {
                        at++;
                        return array;
                    }
                    array.items.add(value());
                    skipAll();
                    if (peek() == ',') {
                        at++;
                    } else if (peek() == ']') {
                        at++;
                        return array;
                    } else {
                        throw wrong("expected , or ] in a list");
                    }
                }
            }
            if (c == '{') {
                at++;
                TomlTable table = new TomlTable(line, true);
                table.defined = true;
                skipSpaces();
                if (peek() == '}') {
                    at++;
                    return table;
                }
                while (true) {
                    skipSpaces();
                    keyValue(table);
                    skipSpaces();
                    if (peek() == ',') {
                        at++;
                    } else if (peek() == '}') {
                        at++;
                        return table;
                    } else {
                        throw wrong("expected , or } in an inline table");
                    }
                }
            }
            if (s.startsWith("true", at) && !wordGoesOn(at + 4)) {
                at += 4;
                return new TomlBool(true);
            }
            if (s.startsWith("false", at) && !wordGoesOn(at + 5)) {
                at += 5;
                return new TomlBool(false);
            }
            int begin = at;
            while (!atEnd() && (Character.isLetterOrDigit(peek()) && peek() < 0x80 || "+-._:".indexOf(peek()) >= 0
                    || peek() == ' ' && at + 1 < s.length() && Character.isDigit(s.charAt(at + 1)) && s.charAt(at - 1) != ',' && looksLikeDate(begin))) {
                at++;
            }
            String token = s.substring(begin, at);
            if (token.isEmpty()) {
                throw wrong("expected a value");
            }
            return number(token);
        }

        private boolean looksLikeDate(int begin) {
            return s.length() >= begin + 10 && s.charAt(begin + 4) == '-' && s.charAt(begin + 7) == '-';
        }

        private boolean wordGoesOn(int i) {
            return i < s.length() && (Character.isLetterOrDigit(s.charAt(i)) || s.charAt(i) == '_' || s.charAt(i) == '-');
        }

        /** An integer of TOML, which has 64 bits with its sign, as `not_toml` of `Description::parse` tells. */
        private TomlInteger integer(String token, BigInteger n) {
            if (n.bitLength() >= 64) {
                throw wrong(token + " is too large for an integer of TOML, which has 64 bits with its sign: write it in decimal with .0 at its end, which keeps all its digits");
            }
            return new TomlInteger(n);
        }

        private Object number(String token) {
            String t = token.replace("_", "");
            if (t.matches("[+-]?(0|[1-9][0-9]*)")) {
                return integer(token, new BigInteger(t.startsWith("+") ? t.substring(1) : t));
            }
            if (t.matches("0x[0-9A-Fa-f]+")) {
                return integer(token, new BigInteger(t.substring(2), 16));
            }
            if (t.matches("0o[0-7]+")) {
                return integer(token, new BigInteger(t.substring(2), 8));
            }
            if (t.matches("0b[01]+")) {
                return integer(token, new BigInteger(t.substring(2), 2));
            }
            if (t.matches("[+-]?(0|[1-9][0-9]*)(\\.[0-9]+)?([eE][+-]?[0-9]+)?") || t.matches("[+-]?(inf|nan)")) {
                return new TomlFloat(token);
            }
            if (t.matches("[0-9]{4}-[0-9]{2}-[0-9]{2}.*") || t.matches("[0-9]{2}:[0-9]{2}.*")) {
                return new TomlDatetime(token);
            }
            throw wrong("this is not a value: " + token);
        }

        private String basicString() {
            at++;
            StringBuilder out = new StringBuilder();
            while (true) {
                if (atEnd() || peek() == '\n') {
                    throw wrong("a text is not closed");
                }
                char c = s.charAt(at++);
                if (c == '"') {
                    return out.toString();
                }
                if (c == '\\') {
                    escape(out);
                } else {
                    out.append(c);
                }
            }
        }

        private void escape(StringBuilder out) {
            char e = s.charAt(at++);
            switch (e) {
                case 'b' -> out.append('\b');
                case 't' -> out.append('\t');
                case 'n' -> out.append('\n');
                case 'f' -> out.append('\f');
                case 'r' -> out.append('\r');
                case 'e' -> out.append('\u001B');
                case '"' -> out.append('"');
                case '\\' -> out.append('\\');
                case 'u', 'U' -> {
                    int n = e == 'u' ? 4 : 8;
                    out.appendCodePoint(Integer.parseInt(s.substring(at, at + n), 16));
                    at += n;
                }
                default -> throw wrong("an escape which TOML does not have: \\" + e);
            }
        }

        private String literalString() {
            at++;
            int end = s.indexOf('\'', at);
            int newline = s.indexOf('\n', at);
            if (end < 0 || newline >= 0 && newline < end) {
                throw wrong("a text is not closed");
            }
            String out = s.substring(at, end);
            at = end + 1;
            return out;
        }

        private String multilineBasic() {
            at += 3;
            if (s.startsWith("\r\n", at)) {
                at += 2;
                line++;
            } else if (peek() == '\n') {
                at++;
                line++;
            }
            StringBuilder out = new StringBuilder();
            while (true) {
                if (atEnd()) {
                    throw wrong("a text is not closed");
                }
                if (s.startsWith("\"\"\"", at)) {
                    at += 3;
                    while (peek() == '"') {
                        out.append('"');
                        at++;
                    }
                    return out.toString();
                }
                char c = s.charAt(at++);
                if (c == '\n') {
                    line++;
                }
                if (c == '\\') {
                    int i = at;
                    while (i < s.length() && (s.charAt(i) == ' ' || s.charAt(i) == '\t')) {
                        i++;
                    }
                    if (i < s.length() && (s.charAt(i) == '\n' || s.charAt(i) == '\r')) {
                        at = i;
                        while (!atEnd() && Character.isWhitespace(peek())) {
                            if (peek() == '\n') {
                                line++;
                            }
                            at++;
                        }
                    } else {
                        escape(out);
                    }
                } else {
                    out.append(c);
                }
            }
        }

        private String multilineLiteral() {
            at += 3;
            if (s.startsWith("\r\n", at)) {
                at += 2;
                line++;
            } else if (peek() == '\n') {
                at++;
                line++;
            }
            int end = s.indexOf("'''", at);
            if (end < 0) {
                throw wrong("a text is not closed");
            }
            while (end + 3 < s.length() && s.charAt(end + 3) == '\'') {
                end++;
            }
            String out = s.substring(at, end);
            line += (int) out.chars().filter(c -> c == '\n').count();
            at = end + 3;
            return out;
        }
    }

    // -- decimal numbers (cobaltite_runtime::Decimal) ------------------------------------------------------

    /** `Decimal::parse`: `-12.50`, with digits and at most one point. */
    static BigDecimal parseDecimal(String text) {
        boolean negative = text.startsWith("-");
        String digits = negative ? text.substring(1) : text.startsWith("+") ? text.substring(1) : text;
        int point = digits.indexOf('.');
        String before = point < 0 ? digits : digits.substring(0, point);
        String after = point < 0 ? "" : digits.substring(point + 1);
        String all = before + after;
        if (all.isEmpty() || all.length() > 38 || !all.chars().allMatch(c -> c >= '0' && c <= '9')) {
            return null;
        }
        BigInteger value = new BigInteger(all);
        return new BigDecimal(negative ? value.negate() : value, after.length());
    }

    /** `written` of cobaltite_runtime::calls: `-0.5`. */
    static String written(BigDecimal n) {
        return n.setScale(Math.max(n.scale(), 0)).toPlainString();
    }

    /** `Decimal::to_integer`: the integer it is, if it is one, as an i128. */
    static BigInteger toInteger(BigDecimal n) {
        BigInteger whole = n.setScale(0, RoundingMode.DOWN).unscaledValue();
        if (new BigDecimal(whole).compareTo(n) != 0 || whole.bitLength() >= 128) {
            return null;
        }
        return whole;
    }

    // -- the kinds of items (cobaltite_runtime::Kind) ------------------------------------------------------

    /** `Kind`, as far as EXEC SQL, JSON and XML need it: which it is, and the description of a number. */
    static final class Kind {
        enum Is {
            TEXT,
            RIGHT_TEXT,
            NUMBER,
            FLOATING,
            EDITED,
            NATIONAL,
            RIGHT_NATIONAL,
            NATIONAL_EDITED,
            DBCS,
            POINTER,
            OBJECT
        }

        final Is is;
        final NumberKind number;
        /** Of FLOATING: Short, Long, HexadecimalShort or HexadecimalLong. */
        final String floating;
        /** Of POINTER. */
        final boolean isLittle;

        Kind(Is is, NumberKind number, String floating, boolean isLittle) {
            this.is = is;
            this.number = number;
            this.floating = floating;
            this.isLittle = isLittle;
        }

        /** `Kind::is_national` */
        boolean isNational() {
            return switch (is) {
                case NATIONAL, RIGHT_NATIONAL, NATIONAL_EDITED -> true;
                case NUMBER -> number.repr.equals("National");
                default -> false;
            };
        }

        boolean isText() {
            return is == Is.TEXT || is == Is.RIGHT_TEXT;
        }

        boolean isHexadecimal() {
            return is == Is.FLOATING && floating.startsWith("Hexadecimal");
        }
    }

    /** The bytes of an item are not what its kind is: `Wrong::Fault` of the Rust, with the text of its `Fault`. */
    static final class Fault extends RuntimeException implements Cobol.Noted, Cobol.Marked {
        private static final long serialVersionUID = 1L;

        private boolean isRunTimeError;

        Fault(String text) {
            super(text, null, false, false);
            Cobol.Left.here();
        }

        @Override
        public void mark() {
            isRunTimeError = true;
        }

        @Override
        public boolean isMarked() {
            return isRunTimeError;
        }
    }

    static final String NOT_NUMERIC = "this is not a valid number";
    static final String NOT_CHARACTERS = "this cannot be converted from or to national characters, as it is not valid UTF-8 or UTF-16";

    /** `Number`: the description of a numeric item. */
    static final class NumberKind {
        /** Zoned, National, Packed, UnsignedPacked, Decimal, Binary, WholeBinary, Native, Integer or Wrapped. */
        final String repr;
        /** First, Last, Leading or Trailing, of Zoned and National. */
        final String place;
        /** Of Native, Integer and Wrapped. */
        final boolean isLittle;
        final int digits;
        final int scale;
        final boolean signed;
        final String signs;

        NumberKind(String repr, String place, boolean isLittle, int digits, int scale, boolean signed, String signs) {
            this.repr = repr;
            this.place = place;
            this.isLittle = isLittle;
            this.digits = digits;
            this.scale = scale;
            this.signed = signed;
            this.signs = signs;
        }

        /** `Number::holds_bytes` */
        boolean holdsBytes() {
            return repr.equals("WholeBinary") || repr.equals("Native") || repr.equals("Integer") || repr.equals("Wrapped");
        }

        private boolean isBinary() {
            return holdsBytes() || repr.equals("Binary");
        }

        private boolean isBigEndian() {
            return repr.equals("Binary") || repr.equals("WholeBinary") || isBinary() && !isLittle;
        }

        /** `Number::narrow`: for one with USAGE NATIONAL, the same with USAGE DISPLAY. */
        private NumberKind narrow() {
            return repr.equals("National") ? new NumberKind("Zoned", place, false, digits, scale, signed, signs) : null;
        }

        /** `Signs::in_positive_digits` */
        private boolean inPositiveDigits() {
            return signs.equals("Ebcdic") || signs.equals("Ncr") || signs.equals("Vax");
        }

        /** `Signs::packed` */
        private int packedSign(boolean negative) {
            if (!signed) {
                return signs.equals("Vax") ? 0xC : 0xF;
            }
            if (negative) {
                return 0xD;
            }
            return signs.equals("Ncr") ? 0xB : signs.equals("Acu") ? 0xF : 0xC;
        }

        /** `Signs::packed_negative` */
        private boolean packedNegative(int half) {
            return half == 0xD || half == 0xB && !signs.equals("Ncr");
        }

        /** `Signs::decimal` */
        private Integer decimalSign(boolean negative) {
            if (signs.equals("Vax")) {
                return null;
            }
            return negative ? 0x0D : signs.equals("Acu") ? 0x0B : 0x0C;
        }

        /** `Number::get` */
        BigDecimal get(byte[] bytes) {
            NumberKind n = narrow();
            if (n != null) {
                return n.get(narrowBytes(bytes));
            }
            BigInteger value;
            switch (repr) {
                case "Zoned" -> {
                    if (Cobol.readsLowBits) {
                        value = byLowBits(bytes);
                        break;
                    }
                    Integer separate = place.equals("Leading") && bytes.length > 0 ? Integer.valueOf(bytes[0] & 0xFF)
                            : place.equals("Trailing") && bytes.length > 0 ? Integer.valueOf(bytes[bytes.length - 1] & 0xFF) : null;
                    if (signed && separate != null && separate != '+' && separate != '-') {
                        throw Cobol.error(new Fault(NOT_NUMERIC));
                    }
                    Object[] z = zoned(bytes);
                    byte[] digits = (byte[]) z[0];
                    BigInteger big = BigInteger.ZERO;
                    for (byte d : digits) {
                        if (d < '0' || d > '9') {
                            throw Cobol.error(new Fault(NOT_NUMERIC));
                        }
                        big = big.multiply(BigInteger.TEN).add(BigInteger.valueOf(d - '0'));
                    }
                    value = (boolean) z[1] ? big.negate() : big;
                }
                case "Packed" -> {
                    if (bytes.length == 0) {
                        throw Cobol.error(new Fault(NOT_NUMERIC));
                    }
                    // The half byte which no digit uses is left out, or a point: see `Cobol.unusedHalf`.
                    int first = (bytes[0] & 0xFF) >> 4;
                    boolean hasUnused = digits % 2 == 0 && bytes.length == digits / 2 + 1 && first != 0;
                    BigInteger big = BigInteger.ZERO;
                    for (int i = 0; i < bytes.length; i++) {
                        int b = bytes[i] & 0xFF;
                        int[] halves = i < bytes.length - 1 ? new int[] {b >> 4, b & 15} : new int[] {b >> 4};
                        if (i == 0 && hasUnused) {
                            halves[0] = 0;
                        }
                        for (int h : halves) {
                            if (h > 9) {
                                throw Cobol.error(new Fault(NOT_NUMERIC));
                            }
                            big = big.multiply(BigInteger.TEN).add(BigInteger.valueOf(h));
                        }
                    }
                    int half = bytes[bytes.length - 1] & 15;
                    if (half <= 9 || hasUnused && !Cobol.leavesOutUnusedHalf && (first > 9 || digits == 38)) {
                        throw Cobol.error(new Fault(NOT_NUMERIC));
                    }
                    if (hasUnused && first <= 9) {
                        Cobol.unusedHalf(first, false);
                    }
                    value = signed && packedNegative(half) ? big.negate() : big;
                }
                case "UnsignedPacked" -> {
                    int[] halves = new int[bytes.length * 2];
                    for (int i = 0; i < bytes.length; i++) {
                        halves[2 * i] = (bytes[i] & 0xFF) >> 4;
                        halves[2 * i + 1] = bytes[i] & 15;
                    }
                    int unused = Math.max(halves.length - digits, 0);
                    for (int i = Cobol.leavesOutUnusedHalf ? unused : 0; i < halves.length; i++) {
                        if (halves[i] > 9) {
                            throw Cobol.error(new Fault(NOT_NUMERIC));
                        }
                    }
                    if (unused == 1 && halves[0] != 0 && halves[0] <= 9) {
                        Cobol.unusedHalf(halves[0], true);
                    }
                    BigInteger big = BigInteger.ZERO;
                    for (int i = unused; i < halves.length; i++) {
                        big = big.multiply(BigInteger.TEN).add(BigInteger.valueOf(halves[i]));
                    }
                    value = big;
                }
                case "Decimal" -> {
                    int end = signed && bytes.length > 0 ? bytes.length - 1 : bytes.length;
                    Integer sign = signed && bytes.length > 0 ? Integer.valueOf(bytes[bytes.length - 1] & 0xFF) : null;
                    BigInteger big = BigInteger.ZERO;
                    for (int i = 0; i < end; i++) {
                        int d = bytes[i] & 0xFF;
                        if (d > 9) {
                            throw Cobol.error(new Fault(NOT_NUMERIC));
                        }
                        big = big.multiply(BigInteger.TEN).add(BigInteger.valueOf(d));
                    }
                    value = sign != null && sign.equals(decimalSign(true)) ? big.negate() : big;
                }
                default -> {
                    byte[] be = new byte[bytes.length];
                    for (int i = 0; i < bytes.length; i++) {
                        be[i] = isBigEndian() ? bytes[i] : bytes[bytes.length - 1 - i];
                    }
                    value = bytes.length == 0 ? BigInteger.ZERO : signed ? new BigInteger(be) : new BigInteger(1, be);
                }
            }
            return new BigDecimal(value, scale);
        }

        /** `Number::characters`: its digits as characters, without the sign; those of a zoned number are as they are. */
        byte[] characters(byte[] bytes) {
            NumberKind n = narrow();
            if (n != null) {
                return n.characters(narrowBytes(bytes));
            }
            if (repr.equals("Zoned")) {
                return (byte[]) zoned(bytes)[0];
            }
            String shown = get(bytes).unscaledValue().abs().mod(BigInteger.TEN.pow(digits)).toString();
            return ("0".repeat(Math.max(digits - shown.length(), 0)) + shown).getBytes(StandardCharsets.ISO_8859_1);
        }

        /** `Number::is_valid`: whether the bytes are a number of this kind. */
        boolean isValid(byte[] bytes) {
            NumberKind narrow = narrow();
            if (narrow != null) {
                return narrow.isValid(narrowBytes(bytes));
            }
            int n = bytes.length;
            return switch (repr) {
                case "Zoned" -> {
                    boolean isValid = true;
                    for (int i = 0; i < n; i++) {
                        int b = bytes[i] & 0xFF;
                        boolean hasSign = signed && i == (place.equals("First") || place.equals("Leading") ? 0 : n - 1);
                        boolean isSeparate = place.equals("Leading") || place.equals("Trailing");
                        isValid &= !hasSign ? b >= '0' && b <= '9' : isSeparate ? b == '+' || b == '-' : isSignedDigit(b);
                    }
                    yield isValid;
                }
                case "Packed" -> hasDigits(bytes, 1) && packedValid(bytes[n - 1] & 15);
                case "UnsignedPacked" -> hasDigits(bytes, 0);
                case "Decimal" -> isNumber(bytes)
                        && (!signed || n > 0 && (Integer.valueOf(bytes[n - 1]).equals(decimalSign(true)) || Integer.valueOf(bytes[n - 1]).equals(decimalSign(false))));
                default -> true;
            };
        }

        /** Whether each half byte but the last `signs` is a digit, also the one which none of the digits uses. */
        private static boolean hasDigits(byte[] bytes, int signs) {
            for (int i = 0; i < 2 * bytes.length - signs; i++) {
                if (((bytes[i / 2] & 0xFF) >> (i % 2 == 0 ? 4 : 0) & 15) > 9) {
                    return false;
                }
            }
            return bytes.length > 0;
        }

        private boolean isNumber(byte[] bytes) {
            try {
                get(bytes);
                return true;
            } catch (Fault f) {
                return false;
            }
        }

        /** `Signs::packed_valid` */
        private boolean packedValid(int half) {
            if (signed) {
                return half == 0xC || half == 0xD || half == 0xF || half == 0xB && signs.equals("Ncr");
            }
            return half == 0xF || half == packedSign(false);
        }

        /** `Signs::is_signed_digit` */
        private boolean isSignedDigit(int b) {
            boolean isDigit = b >= '0' && b <= '9';
            boolean endsInDigit = (b & 0x0F) <= 9;
            int zone = b & 0xF0;
            return switch (signs) {
                case "Ebcdic", "Ncr", "Vax" -> b == '{' || b == '}' || b >= 'A' && b <= 'R';
                case "Acu" -> isDigit || b == '}' || b >= 'J' && b <= 'R';
                case "Mbp" -> isDigit || zone == 0x40 && endsInDigit;
                case "Realia" -> isDigit || zone == 0x20 && endsInDigit;
                default -> isDigit || zone == 0x70 && endsInDigit;
            };
        }

        /** `Number::by_low_bits` */
        private BigInteger byLowBits(byte[] bytes) {
            int n = bytes.length;
            byte[] digits;
            boolean negative;
            if (!signed || n == 0) {
                digits = bytes;
                negative = false;
            } else if (place.equals("Leading")) {
                digits = java.util.Arrays.copyOfRange(bytes, 1, n);
                negative = bytes[0] == '-';
            } else if (place.equals("Trailing")) {
                digits = java.util.Arrays.copyOfRange(bytes, 0, n - 1);
                negative = bytes[n - 1] == '-';
            } else {
                int at = place.equals("First") ? 0 : n - 1;
                int b = bytes[at] & 0xFF;
                int digit;
                if (signs.equals("Ascii")) {
                    digit = b;
                    negative = (b & 0xF0) == 0x70;
                } else {
                    int[] w = withoutSign(b);
                    digit = w[0];
                    negative = w[1] == 1;
                }
                digits = bytes.clone();
                digits[at] = (byte) digit;
            }
            BigInteger value = BigInteger.ZERO;
            for (byte d : digits) {
                value = value.multiply(BigInteger.TEN).add(BigInteger.valueOf(d & 0x0F));
            }
            return negative ? value.negate() : value;
        }

        /** `Number::zoned`: the digits, the one with the sign without it, and whether it is negative. */
        private Object[] zoned(byte[] bytes) {
            int n = bytes.length;
            if (!signed || n == 0) {
                return new Object[] {bytes, false};
            }
            int at;
            switch (place) {
                case "First" -> at = 0;
                case "Last" -> at = n - 1;
                case "Leading" -> {
                    return new Object[] {java.util.Arrays.copyOfRange(bytes, 1, n), bytes[0] == '-'};
                }
                default -> {
                    return new Object[] {java.util.Arrays.copyOfRange(bytes, 0, n - 1), bytes[n - 1] == '-'};
                }
            }
            int[] w = withoutSign(bytes[at] & 0xFF);
            byte[] digits = bytes.clone();
            digits[at] = (byte) w[0];
            return new Object[] {digits, w[1] == 1};
        }

        /** `Number::without_sign`: the digit, and 1 if negative. */
        private int[] withoutSign(int b) {
            boolean ibm = inPositiveDigits();
            boolean ibmNegative = ibm || signs.equals("Acu");
            int low = b & 0x0F;
            if (b == '{' && ibm) {
                return new int[] {'0', 0};
            }
            if (b >= 'A' && b <= 'I' && ibm) {
                return new int[] {b - 'A' + '1', 0};
            }
            if (b == '}' && ibmNegative) {
                return new int[] {'0', 1};
            }
            if (b >= 'J' && b <= 'R' && ibmNegative) {
                return new int[] {b - 'J' + '1', 1};
            }
            if (signs.equals("Mbp")) {
                return (b & 0xF0) == 0x40 && low <= 9 ? new int[] {'0' + low, 1} : new int[] {b, 0};
            }
            if (signs.equals("Realia") && (b & 0xF0) == 0x20 && low <= 9) {
                return new int[] {'0' + low, 1};
            }
            if ((b & 0xF0) == 0x70 && low <= 9) {
                return new int[] {b & ~0x40, 1};
            }
            return new int[] {b, 0};
        }

        /** `Number::with_sign` */
        private int withSign(int digit, boolean negative) {
            int d = digit - '0';
            if (!negative && inPositiveDigits()) {
                return "{ABCDEFGHI".charAt(d);
            }
            if (!negative) {
                return digit;
            }
            return switch (signs) {
                case "Ascii" -> digit | 0x40;
                case "Mbp" -> 0x40 | d;
                case "Realia" -> 0x20 | d;
                default -> "}JKLMNOPQR".charAt(d);
            };
        }

        /** What `Executing::keep_sign` puts: zeros with a negative sign, into a Zoned item with a sign. */
        void putNegativeZero(byte[] bytes) {
            java.util.Arrays.fill(bytes, (byte) '0');
            switch (place) {
                case "Leading" -> bytes[0] = '-';
                case "Trailing" -> bytes[bytes.length - 1] = '-';
                case "First" -> bytes[0] = (byte) withSign('0', true);
                default -> bytes[bytes.length - 1] = (byte) withSign('0', true);
            }
        }

        /** `Number::put`, not rounded: stores a number aligned by the decimal point; gives whether it fits. */
        boolean put(byte[] bytes, BigDecimal number, boolean checked) {
            BigInteger value = number.setScale(scale, RoundingMode.DOWN).unscaledValue();
            int bits = 8 * bytes.length;
            if (repr.equals("Wrapped")) {
                if (checked && value.abs().compareTo(BigInteger.TEN.pow(digits)) >= 0) {
                    return false;
                }
                write(bytes, value.remainder(BigInteger.ONE.shiftLeft(bits)));
                return true;
            }
            value = signed ? value : value.abs();
            BigInteger range;
            if (holdsBytes()) {
                range = BigInteger.ONE.shiftLeft(bits);
                BigInteger low = signed ? range.shiftRight(1).negate() : BigInteger.ZERO;
                BigInteger high = signed ? range.shiftRight(1) : range;
                if (value.compareTo(low) < 0 || value.compareTo(high) >= 0) {
                    if (checked) {
                        return false;
                    }
                    value = value.remainder(range);
                }
            } else {
                range = BigInteger.TEN.pow(digits);
                if (value.abs().compareTo(range) >= 0) {
                    if (checked) {
                        return false;
                    }
                    value = value.remainder(range);
                }
            }
            write(bytes, value);
            return true;
        }

        /** `Number::write` */
        private void write(byte[] bytes, BigInteger value) {
            NumberKind narrow = narrow();
            if (narrow != null) {
                byte[] all = new byte[bytes.length / 2];
                narrow.write(all, value);
                byte[] wide = widen(all);
                System.arraycopy(wide, 0, bytes, 0, bytes.length);
                return;
            }
            int n = bytes.length;
            boolean negative = value.signum() < 0;
            BigInteger rest = value.abs();
            switch (repr) {
                case "Packed" -> {
                    int sign = packedSign(negative);
                    for (int i = 0; i < n; i++) {
                        int low;
                        if (i == 0) {
                            low = sign;
                        } else {
                            low = rest.mod(BigInteger.TEN).intValue();
                            rest = rest.divide(BigInteger.TEN);
                        }
                        int high = rest.mod(BigInteger.TEN).intValue();
                        rest = rest.divide(BigInteger.TEN);
                        bytes[n - 1 - i] = (byte) (high << 4 | low);
                    }
                }
                case "UnsignedPacked" -> {
                    for (int i = n - 1; i >= 0; i--) {
                        int low = rest.mod(BigInteger.TEN).intValue();
                        int high = rest.divide(BigInteger.TEN).mod(BigInteger.TEN).intValue();
                        rest = rest.divide(BigInteger.valueOf(100));
                        bytes[i] = (byte) (high << 4 | low);
                    }
                }
                case "Decimal" -> {
                    int end = n;
                    if (signed && n > 0) {
                        bytes[n - 1] = (byte) (int) decimalSign(negative);
                        end = n - 1;
                    }
                    for (int i = end - 1; i >= 0; i--) {
                        bytes[i] = (byte) rest.mod(BigInteger.TEN).intValue();
                        rest = rest.divide(BigInteger.TEN);
                    }
                }
                case "Zoned" -> {
                    boolean separate = signed && (place.equals("Leading") || place.equals("Trailing"));
                    int from = 0;
                    int to = n;
                    if (separate && place.equals("Leading")) {
                        bytes[0] = (byte) (negative ? '-' : '+');
                        from = 1;
                    } else if (separate) {
                        bytes[n - 1] = (byte) (negative ? '-' : '+');
                        to = n - 1;
                    }
                    for (int i = to - 1; i >= from; i--) {
                        bytes[i] = (byte) ('0' + rest.mod(BigInteger.TEN).intValue());
                        rest = rest.divide(BigInteger.TEN);
                    }
                    if ((negative || signed && inPositiveDigits()) && !separate && to > from) {
                        int at = place.equals("First") ? from : to - 1;
                        bytes[at] = (byte) withSign(bytes[at] & 0xFF, negative);
                    }
                }
                default -> {
                    for (int i = 0; i < n; i++) {
                        byte b = value.shiftRight(8 * i).byteValue();
                        bytes[isBigEndian() ? n - 1 - i : i] = b;
                    }
                }
            }
        }
    }

    /** `narrow` of national.rs: those of ASCII with one byte, and 0xFF for all others. */
    static byte[] narrowBytes(byte[] bytes) {
        byte[] out = new byte[bytes.length / 2];
        for (int i = 0; i < out.length; i++) {
            int c = (bytes[2 * i] & 0xFF) << 8 | bytes[2 * i + 1] & 0xFF;
            out[i] = (byte) (c < 0x80 ? c : 0xFF);
        }
        return out;
    }

    /** `widen` of national.rs */
    static byte[] widen(byte[] text) {
        byte[] out = new byte[text.length * 2];
        for (int i = 0; i < text.length; i++) {
            out[2 * i + 1] = text[i];
        }
        return out;
    }

    /** `national` of national.rs: characters (UTF-8) as national ones, UTF-16 with the first byte first. */
    static byte[] national(byte[] text) {
        String t = CobolSql.strictUtf8(text);
        if (t == null) {
            throw new Fault(NOT_CHARACTERS);
        }
        return t.getBytes(StandardCharsets.UTF_16BE);
    }

    /** `characters_of_national`: national characters as UTF-8; null if they are none. */
    static byte[] charactersOfNational(byte[] bytes) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i + 1 < bytes.length; i += 2) {
            out.append((char) ((bytes[i] & 0xFF) << 8 | bytes[i + 1] & 0xFF));
        }
        String t = out.toString();
        for (int i = 0; i < t.length(); i++) {
            char c = t.charAt(i);
            if (Character.isHighSurrogate(c) && (i + 1 >= t.length() || !Character.isLowSurrogate(t.charAt(i + 1)))) {
                return null;
            }
            if (Character.isLowSurrogate(c) && (i == 0 || !Character.isHighSurrogate(t.charAt(i - 1)))) {
                return null;
            }
        }
        return t.getBytes(StandardCharsets.UTF_8);
    }

    /** `move_to` of a text (Source::Text, or Source::National for a national kind) to an item of characters. */
    static void moveText(Kind kind, byte[] target, byte[] text) {
        int n = Math.min(text.length, target.length);
        switch (kind.is) {
            case RIGHT_TEXT -> {
                int spaces = target.length - n;
                java.util.Arrays.fill(target, 0, spaces, (byte) ' ');
                System.arraycopy(text, text.length - n, target, spaces, n);
            }
            case NATIONAL -> {
                System.arraycopy(text, 0, target, 0, n);
                for (int i = n; i + 1 < target.length; i += 2) {
                    target[i] = 0;
                    target[i + 1] = ' ';
                }
            }
            case RIGHT_NATIONAL -> {
                int spaces = target.length - n;
                for (int i = 0; i + 1 < spaces; i += 2) {
                    target[i] = 0;
                    target[i + 1] = ' ';
                }
                System.arraycopy(text, text.length - n, target, spaces, n);
            }
            default -> {
                System.arraycopy(text, 0, target, 0, n);
                java.util.Arrays.fill(target, n, target.length, (byte) ' ');
            }
        }
    }

    // -- what a description puts into items (given.rs) -----------------------------------------------------

    private static CobolSql.Wrong wrong(String text) {
        return new CobolSql.Wrong("in the description of the input, " + text);
    }

    /** `give`: puts a value into an item, which is `target`. It has to fit as it is. */
    static void give(String name, Kind kind, byte[] target, Value value) {
        int size = target.length;
        if (value.isBytes()) {
            if (value.bytes.length == size) {
                System.arraycopy(value.bytes, 0, target, 0, size);
                return;
            }
            throw wrong(name + " has " + size + " bytes, not " + value.bytes.length);
        }
        if (kind.is == Kind.Is.POINTER) {
            throw wrong(name + " is a pointer, and cannot get a value");
        }
        if (kind.is == Kind.Is.OBJECT) {
            throw wrong(name + " is an object reference, and cannot get a value");
        }
        // The bytes of a text of a database go into a character item as they are (see `Value.chars`); the SQL of Pro*COBOL makes
        // characters of them for the others.
        if (value.isChars()) {
            if (!kind.isNational() && kind.is != Kind.Is.NUMBER && kind.is != Kind.Is.FLOATING) {
                giveTextBytes(name, kind, target, value.chars, new String(value.chars, StandardCharsets.UTF_8));
                return;
            }
            throw wrong(name + " does not take the bytes of a text of the database as they are");
        }
        if (value.isText()) {
            byte[] t = value.text.getBytes(StandardCharsets.UTF_8);
            if (kind.is == Kind.Is.NUMBER || kind.is == Kind.Is.FLOATING) {
                throw wrong(name + " needs a number, not a text");
            }
            if (t.length > size && !kind.isNational()) {
                throw wrong(CobolSql.debug(value.text) + " is too long for " + name + ", which has " + size + " bytes");
            }
            if (kind.isNational()) {
                byte[] wide = national(t);
                if (wide.length > size) {
                    throw wrong(value.debug() + " is too long for " + name + ", which has " + size / 2 + " characters");
                }
                moveText(kind.is == Kind.Is.RIGHT_NATIONAL ? kind : new Kind(Kind.Is.NATIONAL, null, null, false), target, wide);
                return;
            }
            moveText(kind.is == Kind.Is.RIGHT_TEXT ? kind : new Kind(Kind.Is.TEXT, null, null, false), target, t);
            return;
        }
        if (value.isLong()) {
            // The SQL of Pro*COBOL has made another value of it (`Executing.numberFor`).
            throw wrong(written(value.longNumber) + " for " + name + ": " + TOO_MANY_DIGITS);
        }
        BigDecimal n = value.number;
        if (kind.is == Kind.Is.NUMBER) {
            NumberKind k = kind.number;
            // COMP-5 and COMP-X of Micro Focus take whatever their bytes hold (HRLHLHCLANU943, gor1gbCfj_mv7KpGDb7mTQ): the 9s
            // only tell a size error, which this is not. Read back, a number beyond the bytes is another.
            if (!k.put(target, n, !k.repr.equals("Wrapped")) || k.get(target).compareTo(n) != 0) {
                throw wrong(written(n) + " does not fit into " + name);
            }
            return;
        }
        if (kind.is == Kind.Is.FLOATING) {
            System.arraycopy(floatingBytes(kind.floating, n), 0, target, 0, size);
            return;
        }
        throw wrong(name + " needs a text, not a number");
    }

    /**
     * `move_to(kind, target, Source::Literal(n, 1))`: `Floating::put`, which rounds towards zero for COMP-1 and COMP-2, and
     * gives the nearest number for the hexadecimal floating point of IBM; the nearest one for Micro Focus too.
     */
    static byte[] floatingBytes(String floating, BigDecimal n) {
        try {
            String text = switch (floating) {
                case "Short" -> Cobol.comp1(Cobol.nearestFloats ? Cobol.nearestFloat(n) : Cobol.toFloat(n));
                case "Long" -> Cobol.comp2(Cobol.nearestFloats ? Cobol.nearestDouble(n) : Cobol.toDouble(n));
                case "HexadecimalShort" -> HexFloat.shortOf(n).comp1();
                case "HexadecimalLong" -> HexFloat.of(n).comp2();
                default -> throw new IllegalStateException("it is floating point");
            };
            return text.getBytes(StandardCharsets.ISO_8859_1);
        } catch (ArithmeticException e) {
            throw new Fault(e.getMessage());
        }
    }

    /** `give_text_bytes`: as `give` does with a text, with its bytes in another character set than UTF-8. */
    static void giveTextBytes(String name, Kind kind, byte[] target, byte[] bytes, String text) {
        int size = target.length;
        if (bytes.length > size) {
            throw wrong(CobolSql.debug(text) + " is too long for " + name + ", which has " + size + " bytes");
        }
        moveText(kind.is == Kind.Is.RIGHT_TEXT ? kind : new Kind(Kind.Is.TEXT, null, null, false), target, bytes);
    }

    /** Why something cannot be done: the `Err(String)` of the Rust. */
    static final class Why extends Exception {
        private static final long serialVersionUID = 1L;

        Why(String text) {
            super(text, null, false, false);
        }
    }

    static boolean isAscii(String text) {
        return text.chars().allMatch(c -> c < 0x80);
    }
}
