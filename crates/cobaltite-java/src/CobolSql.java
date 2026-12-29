import java.io.IOException;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.IdentityHashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Objects;

/**
 * EXEC SQL: the rules of `cobaltite_description::sql` (crates/cobaltite-description/src/sql.rs, with given.rs and the
 * parts of sql/ which it needs) in Java, for the classes which are made of COBOL. There is no database: the description
 * of the input which the system property cobaltite.input names has the answers ({@link CobolDescription}).
 *
 * <p>Each method has the name of the Rust function in lowerCamelCase, a comment which names it, and its place in the
 * same order, so that a difference is easy to find; the texts of errors are those of the Rust, byte for byte. The tests
 * of the interpreter run in Java as well and compare both (crates/cobaltite-java/tests/sql.rs). What is not here yet
 * ends the run with a text which starts with "not supported in Java yet: ".
 *
 * <p>A statement is a constant of its class, which {@link #statement} reads from the JSON which serde makes of it;
 * {@link #execute} gets a function which gives the {@link Cobol.Area} of each of its places when it is used. A record
 * of what each statement had is written where cobaltite.sql.record says, as `Seen` of the Rust.
 */
final class CobolSql {

    private CobolSql() {
    }

    /** `Wrong::Text`: why the run ends. */
    static final class Wrong extends RuntimeException {
        private static final long serialVersionUID = 1L;

        Wrong(String text) {
            super(text, null, false, false);
        }
    }

    /** Rows for a statement without INTO. Line 0 is an answer of a database, not of the description. */
    private static Wrong noPlaceForRows(int line, Sql s) {
        String from = line == 0 ? "the database" : "the answer in line " + line + " of the description of the input";
        return wrong(from + " has rows, but this statement does not get any: " + shortly(s.text));
    }

    private static Wrong wrong(String text) {
        return new Wrong(text);
    }

    /** `Decision::noted`: the notice of an accepted point is recorded, and told when the run ends ({@link Cobol#noted}). */
    static void noted(Unspecified.Decision d) {
        Cobol.noted(d.text);
    }

    /** `NO_TRACE` of sql.rs: SET TRACELEVEL 1 to 6 of OpenESQL. */
    private static final String NO_TRACE = "SET TRACELEVEL of OpenESQL writes no trace file: Cobaltite does not write its traces (dkf1742952517148 of Visual COBOL 12.0)";

    private static boolean warnedOfTraces;

    /** `warn(NO_TRACE)`: told once on standard error when the run ends, as `cobaltite run` and a compiled program tell it. */
    private static synchronized void warnOfTraces() {
        if (!warnedOfTraces) {
            warnedOfTraces = true;
            Runtime.getRuntime().addShutdownHook(new Thread(() -> System.err.println("warning: " + NO_TRACE)));
        }
    }

    /** `asks_for_traces`: SET TRACELEVEL with a level which writes to a trace file (dkf1742952517148 of Visual COBOL 12.0). */
    private static boolean asksForTraces(String text) {
        List<String> w = CobolDescription.words(text);
        return w.size() == 3 && w.get(0).equals("SET") && w.get(1).equals("TRACELEVEL") && List.of("1", "2", "3", "4", "5", "6").contains(w.get(2));
    }

    // -- text as the Rust has it -------------------------------------------------------------------------------

    /** `char::is_whitespace`: the White_Space property. */
    static boolean isWhitespace(int c) {
        return c >= 0x09 && c <= 0x0D || c == 0x20 || c == 0x85 || c == 0xA0 || c == 0x1680 || c >= 0x2000 && c <= 0x200A || c == 0x2028
                || c == 0x2029 || c == 0x202F || c == 0x205F || c == 0x3000;
    }

    /** `char::is_alphanumeric` */
    static boolean isAlphanumeric(int c) {
        int type = Character.getType(c);
        return Character.isAlphabetic(c) || type == Character.DECIMAL_DIGIT_NUMBER || type == Character.LETTER_NUMBER || type == Character.OTHER_NUMBER;
    }

    /** `str::trim` */
    static String trim(String text) {
        return trimEnd(trimStart(text));
    }

    /** `str::trim_start` */
    static String trimStart(String text) {
        int i = 0;
        while (i < text.length() && isWhitespace(text.codePointAt(i))) {
            i += Character.charCount(text.codePointAt(i));
        }
        return text.substring(i);
    }

    /** `str::trim_end` */
    static String trimEnd(String text) {
        int end = text.length();
        while (end > 0 && isWhitespace(text.codePointBefore(end))) {
            end -= Character.charCount(text.codePointBefore(end));
        }
        return text.substring(0, end);
    }

    /** `trim_end_matches(' ')` */
    static String trimSpaces(String text) {
        int end = text.length();
        while (end > 0 && text.charAt(end - 1) == ' ') {
            end--;
        }
        return text.substring(0, end);
    }

    /** `trim_start_matches(':')` */
    private static String withoutColons(String text) {
        int i = 0;
        while (i < text.length() && text.charAt(i) == ':') {
            i++;
        }
        return text.substring(i);
    }

    /** `eq_ignore_ascii_case` */
    private static boolean sameIgnoringCase(String a, String b) {
        return asciiUpper(a).equals(asciiUpper(b));
    }

    /** `to_ascii_uppercase` */
    static String asciiUpper(String text) {
        StringBuilder out = new StringBuilder(text.length());
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            out.append(c >= 'a' && c <= 'z' ? (char) (c - 32) : c);
        }
        return out.toString();
    }

    /** `{text:?}`: {@link Cobol#debug}. */
    static String debug(String text) {
        return Cobol.debug(text);
    }

    /** `{c:?}` of a character. */
    static String debugChar(int c) {
        if (c == '\'') {
            return "'\\''";
        }
        if (c == '"') {
            return "'\"'";
        }
        String inner = debug(new String(Character.toChars(c)));
        return "'" + inner.substring(1, inner.length() - 1) + "'";
    }

    /** UTF-8 as it is, or null if it is not valid. */
    static String strictUtf8(byte[] bytes) {
        try {
            return StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT)
                    .decode(java.nio.ByteBuffer.wrap(bytes)).toString();
        } catch (CharacterCodingException e) {
            return null;
        }
    }

    /** `String::from_utf8_lossy` */
    static String lossy(byte[] bytes) {
        return new String(bytes, StandardCharsets.UTF_8);
    }

    private static boolean isAscii(byte[] bytes) {
        for (byte b : bytes) {
            if (b < 0) {
                return false;
            }
        }
        return true;
    }

    private static int codePoints(String text) {
        return text.codePointCount(0, text.length());
    }

    private static int utf8Length(String text) {
        return text.getBytes(StandardCharsets.UTF_8).length;
    }

    // -- JSON -------------------------------------------------------------------------------------------------

    /** Reads the JSON which serde_json writes: objects, arrays, texts, numbers (as BigDecimal), true, false and null. */
    static final class Json {
        private final String s;
        private int at;

        private Json(String s) {
            this.s = s;
        }

        static Object read(String text) {
            // The generated literal has the bytes of the JSON, as UTF-8, one Java character for each: the JSON is decoded as
            // UTF-8, as serde_json writes what is not ASCII as UTF-8.
            byte[] bytes = new byte[text.length()];
            for (int i = 0; i < bytes.length; i++) {
                bytes[i] = (byte) text.charAt(i);
            }
            String decoded = lossy(bytes);
            Json j = new Json(decoded);
            Object v = j.value();
            j.spaces();
            if (j.at != decoded.length()) {
                throw new IllegalArgumentException("more after the JSON at " + j.at);
            }
            return v;
        }

        private void spaces() {
            while (at < s.length() && Character.isWhitespace(s.charAt(at))) {
                at++;
            }
        }

        private Object value() {
            spaces();
            char c = s.charAt(at);
            switch (c) {
                case '{' -> {
                    at++;
                    LinkedHashMap<String, Object> map = new LinkedHashMap<>();
                    spaces();
                    if (s.charAt(at) == '}') {
                        at++;
                        return map;
                    }
                    while (true) {
                        spaces();
                        String key = text();
                        spaces();
                        expect(':');
                        map.put(key, value());
                        spaces();
                        if (s.charAt(at) == ',') {
                            at++;
                        } else {
                            expect('}');
                            return map;
                        }
                    }
                }
                case '[' -> {
                    at++;
                    List<Object> list = new ArrayList<>();
                    spaces();
                    if (s.charAt(at) == ']') {
                        at++;
                        return list;
                    }
                    while (true) {
                        list.add(value());
                        spaces();
                        if (s.charAt(at) == ',') {
                            at++;
                        } else {
                            expect(']');
                            return list;
                        }
                    }
                }
                case '"' -> {
                    return text();
                }
                default -> {
                    if (s.startsWith("true", at)) {
                        at += 4;
                        return Boolean.TRUE;
                    }
                    if (s.startsWith("false", at)) {
                        at += 5;
                        return Boolean.FALSE;
                    }
                    if (s.startsWith("null", at)) {
                        at += 4;
                        return null;
                    }
                    int start = at;
                    while (at < s.length() && "+-.eE0123456789".indexOf(s.charAt(at)) >= 0) {
                        at++;
                    }
                    return new BigDecimal(s.substring(start, at));
                }
            }
        }

        private void expect(char c) {
            if (s.charAt(at) != c) {
                throw new IllegalArgumentException("expected " + c + " at " + at);
            }
            at++;
        }

        private String text() {
            expect('"');
            StringBuilder out = new StringBuilder();
            while (true) {
                char c = s.charAt(at++);
                if (c == '"') {
                    return out.toString();
                }
                if (c != '\\') {
                    out.append(c);
                    continue;
                }
                char e = s.charAt(at++);
                switch (e) {
                    case 'n' -> out.append('\n');
                    case 't' -> out.append('\t');
                    case 'r' -> out.append('\r');
                    case 'b' -> out.append('\b');
                    case 'f' -> out.append('\f');
                    case 'u' -> {
                        out.append((char) Integer.parseInt(s.substring(at, at + 4), 16));
                        at += 4;
                    }
                    default -> out.append(e);
                }
            }
        }

        /** A text as JSON. */
        static String quoted(String text) {
            if (text == null) {
                return "null";
            }
            StringBuilder out = new StringBuilder("\"");
            for (int i = 0; i < text.length(); i++) {
                char c = text.charAt(i);
                switch (c) {
                    case '"' -> out.append("\\\"");
                    case '\\' -> out.append("\\\\");
                    case '\n' -> out.append("\\n");
                    case '\r' -> out.append("\\r");
                    case '\t' -> out.append("\\t");
                    default -> {
                        if (c < 0x20) {
                            out.append(String.format(Locale.ROOT, "\\u%04x", (int) c));
                        } else {
                            out.append(c);
                        }
                    }
                }
            }
            return out.append('"').toString();
        }
    }

    @SuppressWarnings("unchecked")
    static Map<String, Object> object(Object o) {
        return (Map<String, Object>) o;
    }

    @SuppressWarnings("unchecked")
    static List<Object> list(Object o) {
        return (List<Object>) o;
    }

    static long integer(Object o) {
        return ((BigDecimal) o).longValueExact();
    }

    private static Long optionalInteger(Object o) {
        return o == null ? null : integer(o);
    }

    static boolean bool(Object o) {
        return (Boolean) o;
    }

    /** Which variant an enum of serde is, and what it has: a text for a unit variant, else an object of one key. */
    static String variant(Object o) {
        return o instanceof String s ? s : object(o).keySet().iterator().next();
    }

    static Object content(Object o) {
        return o instanceof String ? null : object(o).values().iterator().next();
    }

    // -- the statement (cobaltite_runtime::sql) ------------------------------------------------------------------

    /** A place in storage: the number which the class gives it, in this occurrence of its innermost table (0 for as it is written). */
    static final class Place {
        final int which;
        final long occurrence;
        final String name;
        final CobolDescription.Kind kind;
        /**
         * A place at an address, which `Memory::at_address` gives: its storage, the first one of `count` places `stride`
         * bytes apart if it is a table (`Memory::table`). Null for the places of the class.
         */
        final Cobol.Area direct;
        final int stride;
        final long count;

        Place(int which, long occurrence, String name, CobolDescription.Kind kind) {
            this(which, occurrence, name, kind, null, 0, 0);
        }

        private Place(int which, long occurrence, String name, CobolDescription.Kind kind, Cobol.Area direct, int stride, long count) {
            this.which = which;
            this.occurrence = occurrence;
            this.name = name;
            this.kind = kind;
            this.direct = direct;
            this.stride = stride;
            this.count = count;
        }

        /** A place at an address. */
        static Place at(Cobol.Area area, String name, CobolDescription.Kind kind) {
            return new Place(-1, 0, name, kind, area, 0, 0);
        }

        /** The first of `count` places at an address. */
        static Place table(Cobol.Area first, String name, CobolDescription.Kind kind, int stride, long count) {
            return new Place(-1, 0, name, kind, first, stride, count);
        }

        /** `Occurrence::occurrence` */
        Place occurrence(long n) {
            // One at an address which is no table: a scalar beside a table is the same in each row.
            if (direct != null && count == 0) {
                return this;
            }
            return new Place(which, n, name, kind, direct, stride, count);
        }
    }

    /** `HostValue` */
    static final class HostValue {
        final Place item;
        final Place length;
        final Place text;

        HostValue(Place item, Place length, Place text) {
            this.item = item;
            this.length = length;
            this.text = text;
        }

        boolean isItem() {
            return item != null;
        }

        /** The place of the item, or of the text of a VARCHAR. */
        Place place() {
            return item != null ? item : text;
        }

        HostValue occurrence(long n) {
            return item != null ? new HostValue(item.occurrence(n), null, null) : new HostValue(null, length.occurrence(n), text.occurrence(n));
        }
    }

    /** `ExternalType`, with its code, name and what it is. */
    enum ExternalType {
        BOOLEAN(null, "BOOLEAN"),
        CHAR(96, "CHAR"),
        CHAR_F(96, "CHARF"),
        CHAR_Z(97, "CHARZ"),
        DATE(12, "DATE"),
        DECIMAL(7, "DECIMAL"),
        DISPLAY(91, "DISPLAY"),
        DISPLAY_TRAILING(152, "DISPLAY TRAILING"),
        FLOAT(4, "FLOAT"),
        INTEGER(3, "INTEGER"),
        LONG(8, "LONG"),
        LONG_RAW(24, "LONG RAW"),
        LONG_VARCHAR(94, "LONG VARCHAR"),
        LONG_VARRAW(95, "LONG VARRAW"),
        NUMBER(2, "NUMBER"),
        OVERPUNCH_LEADING(172, "OVERPUNCH LEADING"),
        OVERPUNCH_TRAILING(154, "OVERPUNCH TRAILING"),
        RAW(23, "RAW"),
        ROWID(11, "ROWID"),
        STRING(5, "STRING"),
        UNSIGNED(68, "UNSIGNED"),
        UNSIGNED_DISPLAY(153, "UNSIGNED DISPLAY"),
        VARCHAR(9, "VARCHAR"),
        VARCHAR2(1, "VARCHAR2"),
        VARNUM(6, "VARNUM"),
        VARRAW(15, "VARRAW");

        final Integer code;
        final String written;

        ExternalType(Integer code, String written) {
            this.code = code;
            this.written = written;
        }

        static ExternalType of(String serde) {
            return switch (serde) {
                case "CharF" -> CHAR_F;
                case "CharZ" -> CHAR_Z;
                case "DisplayTrailing" -> DISPLAY_TRAILING;
                case "LongRaw" -> LONG_RAW;
                case "LongVarchar" -> LONG_VARCHAR;
                case "LongVarraw" -> LONG_VARRAW;
                case "OverpunchLeading" -> OVERPUNCH_LEADING;
                case "OverpunchTrailing" -> OVERPUNCH_TRAILING;
                case "UnsignedDisplay" -> UNSIGNED_DISPLAY;
                case "Varchar2" -> VARCHAR2;
                default -> valueOf(serde.toUpperCase(Locale.ROOT));
            };
        }

        /** `ExternalType::varying`: the bytes of the length field. */
        Integer varying() {
            return switch (this) {
                case VARCHAR, VARRAW -> 2;
                case LONG_VARCHAR, LONG_VARRAW -> 4;
                default -> null;
            };
        }

        /** `ExternalType::is_text` */
        boolean isText() {
            return this == CHAR || this == CHAR_F || this == CHAR_Z || this == LONG || this == LONG_VARCHAR || this == STRING || this == VARCHAR || this == VARCHAR2;
        }

        /** `ExternalType::is_raw` */
        boolean isRaw() {
            return this == RAW || this == LONG_RAW || this == VARRAW || this == LONG_VARRAW;
        }
    }

    /** `External`: what EXEC SQL VAR gives a host variable. */
    static final class External {
        ExternalType kind;
        Long length;
        Long precision;
        Long scale;
        Long convBuffer;
        /** `little_prefix`: the length field of VARCHAR, VARRAW, LONG VARCHAR and LONG VARRAW has its lowest byte first, on a little-endian machine (EXEC SQL VAR and the buffers of Method 4; Pro*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C). */
        boolean littlePrefix;
    }

    /** `ArrayLen` */
    static final class ArrayLen {
        Place dimension;
        boolean execute;
    }

    /** `HandleKind`, by its name in serde: Context, Cursor, Rowid, Blob, Clob, Nclob, Bfile. */
    private static boolean isLob(String kind) {
        return kind != null && (kind.equals("Blob") || kind.equals("Clob") || kind.equals("Nclob") || kind.equals("Bfile"));
    }

    /** `Host`: a host variable. */
    static final class Host {
        String name;
        HostValue value;
        Place indicator;
        Long occurs;
        External external;
        ArrayLen arraylen;
        String handle;
        boolean binary;
        /** `SqlForm::kind`, by its name in serde: CharVarying, LongVarchar, Datetime, DateRecord, TimeRecord, TimestampRecord, TimestampOffsetRecord; or null. */
        String form;
        /** `SqlForm::is_little` */
        boolean formIsLittle;

        /** `SqlFormKind::is_record` */
        boolean isRecord() {
            return form != null && form.endsWith("Record");
        }

        /** `Host::occurrence` */
        Host occurrence(long n) {
            Host h = new Host();
            h.name = name + "(" + n + ")";
            h.value = value.occurrence(n);
            h.indicator = indicator == null ? null : indicator.occurrence(n);
            h.occurs = null;
            h.external = external;
            h.arraylen = null;
            h.handle = handle;
            h.binary = binary;
            h.form = form;
            h.formIsLittle = formIsLittle;
            return h;
        }

        Host copy() {
            Host h = new Host();
            h.name = name;
            h.value = value;
            h.indicator = indicator;
            h.occurs = occurs;
            h.external = external;
            h.arraylen = arraylen;
            h.handle = handle;
            h.binary = binary;
            h.form = form;
            h.formIsLittle = formIsLittle;
            return h;
        }
    }

    /** `SqlText`: a literal, or a host variable. */
    static final class SqlText {
        String literal;
        Host host;
    }

    /** `SqlNumber` */
    static final class SqlNumber {
        Long constant;
        Host host;
    }

    /** `SqlRows` */
    static final class SqlRows {
        Long most;
        SqlNumber wanted;
    }

    /** `FetchFrom`: Next, Prior, First, Last, Current, Before, After, Absolute or Relative. */
    static final class FetchFrom {
        String kind;
        SqlNumber number;
    }

    /** `SqlAction`: which it is, by its name in serde, and what it has. */
    static final class Action {
        String kind;
        String name;
        SqlText from;
        int cursor = -1;
        FetchFrom fetchFrom;
        boolean isRowset;
        Host host;
        String handleKind;
        Object raw;
        /** Of AllocateDescriptor, DeallocateDescriptor, SetDescriptor and GetDescriptor. */
        AnsiDescriptor descriptor;
        long most;
        SqlNumber array;
        AnsiSet set;
        AnsiGet get;
        /** Of Lob. */
        LobStatement lob;
        /** Of Describe: DESCRIBE BIND VARIABLES FOR of OpenESQL. */
        boolean bind;

        boolean is(String k) {
            return kind.equals(k);
        }
    }

    /** `Descriptor`: an SQLDA of Db2. */
    static final class Descriptor {
        Place id;
        Place length;
        Place room;
        Place count;
        Place kind;
        Place size;
        HostValue name;
        Place[] data;
        Place codes;
        boolean binaryFloats;
    }

    /** `OracleSqlda`: the SQLDA of Oracle dynamic SQL Method 4. */
    static final class OracleSqlda {
        Place room;
        Place found;
        long dimension;
        Place value;
        Place fmt;
        Place vlen;
        Place fmtLen;
        Place kind;
        Place indicator;
        Place name;
        Place nameMax;
        Place nameLen;
        Place indicatorName;
        Place indicatorNameMax;
        Place indicatorNameLen;
        /** `is_little`: the buffers of INTEGER (3) and the indicators are in the order of the bytes of the machine, with the lowest byte first if true (Pro*COBOL Programmer's Guide 10.2, 11-3; 26, GUID-55C667BD). */
        boolean isLittle;
        /** `binary_floats`: COMP-1 and COMP-2 of the program are binary floating point, not hexadecimal: what a buffer of FLOAT (4) is (Pro*COBOL Programmer's Guide 10.2, 11-14). */
        boolean binaryFloats;
    }

    /** One host variable of `LobStatement`, with its `LobRole`. */
    record LobHost(String role, Host host) {
    }

    /** `LobStatement`: the verb (with `write` of Open, `append` and `piece` of Write), its host variables, and the attributes of DESCRIBE. */
    static final class LobStatement {
        String verb;
        boolean write;
        boolean append;
        String piece;
        final List<LobHost> hosts = new ArrayList<>();
        final List<String> attributes = new ArrayList<>();
    }

    /** `AnsiDescriptor`: a descriptor of ANSI dynamic SQL of Pro*COBOL, by its scope and its name. */
    static final class AnsiDescriptor {
        boolean global;
        SqlText name;
        /** `is_little`: the machine has the lowest byte first (run.byte-order); SQLLIB reads the length field of the DATA of TYPE 9, 15, 94 and 95 in the order of the machine (Pro*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C). */
        boolean isLittle;
    }

    /** One item of `AnsiSet::Value`: the item, whether it is REF, and its host variable. */
    record AnsiSetItem(String item, boolean isRef, Host host) {
    }

    /** `AnsiSet`: COUNT (`count`), or the items of one VALUE. */
    static final class AnsiSet {
        SqlNumber count;
        SqlNumber number;
        SqlNumber array;
        List<AnsiSetItem> items;
    }

    /** One item of `AnsiGet::Value`. */
    record AnsiGetItem(String item, Host host) {
    }

    /** `AnsiGet`: COUNT (`count`), or the items of one VALUE. */
    static final class AnsiGet {
        Host count;
        SqlNumber number;
        SqlNumber array;
        List<AnsiGetItem> items;
    }

    /** `OracleOptions` */
    static final class OracleOptions {
        String mode = "Oracle";
        boolean typeCodeAnsi;
        /** Charf or Varchar2 */
        String picx = "Charf";
        boolean closeOnCommit;
        /** `OracleOptions::close_on_commit_open`: MODE=ANSI14 without CLOSE_ON_COMMIT, of which the pages disagree (USQ080). */
        boolean closeOnCommitOpen;
        int endOfFetch = 1403;
        boolean unsafeNull;
        String dbms = "Native";
        boolean selectError = true;
        boolean oraca;
        /** `OracleOptions::release_cursor` and `prepared_once`: RELEASE_CURSOR=YES, and a version whose guide lets a statement be executed again all the same. */
        boolean releaseCursor;
        boolean preparedOnce;
        /** CWH_SQL99: ROLLBACK closes cursors WITH HOLD, from 11.2 on by default */
        boolean cwhSql99 = true;
        /** `OracleOptions::prefetch` and `memforprefetch`, as given; null without them. */
        Long prefetch;
        Long memforprefetch;
        int release = 2600;
    }

    /** `OpenEsqlOptions` */
    static final class OpenEsqlOptions {
        Boolean checkSingleton;
        boolean ansi92Entry;
        boolean closeOnCommit = true;
        boolean closeOnRollback = true;
        boolean checkDupCursor;
        boolean allowNullChar;
        String date = "Iso";
        Character dateDelimiter;
        String time = "Odbc";
        Character timeDelimiter;
        char timestampSeparator = ' ';
        boolean detectDate;
        /** DETECTDATE=SERVER, with which `detectDate` is set too. */
        boolean detectByServer;
        boolean testSqlstate;
        boolean picxBinary;
        /** BEHAVIOR=UNOPTIMIZED */
        boolean unoptimized;
        boolean autocommit;
        boolean transactionAuto;

        /** `OpenEsqlOptions::commits_each` */
        boolean commitsEach() {
            return autocommit || transactionAuto;
        }

        /** The same options, apart. */
        OpenEsqlOptions copy() {
            OpenEsqlOptions o = new OpenEsqlOptions();
            o.checkSingleton = checkSingleton;
            o.ansi92Entry = ansi92Entry;
            o.closeOnCommit = closeOnCommit;
            o.closeOnRollback = closeOnRollback;
            o.checkDupCursor = checkDupCursor;
            o.allowNullChar = allowNullChar;
            o.date = date;
            o.dateDelimiter = dateDelimiter;
            o.time = time;
            o.timeDelimiter = timeDelimiter;
            o.timestampSeparator = timestampSeparator;
            o.detectDate = detectDate;
            o.detectByServer = detectByServer;
            o.testSqlstate = testSqlstate;
            o.picxBinary = picxBinary;
            o.unoptimized = unoptimized;
            o.autocommit = autocommit;
            o.transactionAuto = transactionAuto;
            return o;
        }

        /** Whether the options of dates and times are the same. */
        boolean sameDates(OpenEsqlOptions o) {
            return date.equals(o.date) && time.equals(o.time) && Objects.equals(dateDelimiter, o.dateDelimiter) && Objects.equals(timeDelimiter, o.timeDelimiter)
                    && timestampSeparator == o.timestampSeparator && detectDate == o.detectDate && detectByServer == o.detectByServer;
        }
    }

    /**
     * `date_options::DateOptions`: what SET OPTION DATE, TIME, DATEDELIM, TIMEDELIM, TSTAMPSEP and DETECTDATE of OpenESQL set instead of
     * the directives of the same names (SET OPTION, zao1742952516965 of Visual COBOL 12.0), by the name of the option: `Iso`, `Usa` or
     * `Eur`, `Odbc`, `Dots` or `Usa`, the character, `true` or `false`.
     */
    static final class DateOptions {
        final Map<String, String> set = new HashMap<>();

        /** `DateOptions::over`: the options of the directives with what is set in place of theirs. */
        OpenEsqlOptions over(OpenEsqlOptions directives) {
            OpenEsqlOptions o = directives.copy();
            for (Map.Entry<String, String> e : set.entrySet()) {
                String v = e.getValue();
                switch (e.getKey()) {
                    case "DATE" -> o.date = v;
                    case "TIME" -> o.time = v;
                    case "DATEDELIM" -> o.dateDelimiter = v.charAt(0);
                    case "TIMEDELIM" -> o.timeDelimiter = v.charAt(0);
                    case "TSTAMPSEP" -> o.timestampSeparator = v.charAt(0);
                    default -> {
                        o.detectDate = v.equals("true");
                        o.detectByServer = false;
                    }
                }
            }
            return o;
        }
    }

    /**
     * `Codes` of cobaltite-runtime: the codes of some characters of the text of a statement (`Sql::codes`), for each of them one
     * code, the bytes which the text has for it, which Pro*COBOL sends (Pro*COBOL Programmer's Guide 12.2, 4-33; GUID-372A5104).
     */
    static final class Codes {
        final List<Integer> chars = new ArrayList<>();
        final List<byte[]> codes = new ArrayList<>();

        boolean isEmpty() {
            return chars.isEmpty();
        }

        /** `Codes::of`: the code of `c`, if it has one here. */
        byte[] of(int c) {
            int i = chars.indexOf(c);
            return i < 0 ? null : codes.get(i);
        }

        /** `Codes::add`: null if it is added, or `c` has this code already; else the code which it has, as a text has one code for each character. */
        byte[] add(int c, byte[] code) {
            byte[] had = of(c);
            if (had == null) {
                chars.add(c);
                codes.add(code.clone());
                return null;
            }
            return Arrays.equals(had, code) ? null : had;
        }

        /** An empty code for `c`, which a text has at two codes (`decode_coded`, `statement_chars`). */
        void clear(int c) {
            int i = chars.indexOf(c);
            if (i < 0) {
                chars.add(c);
                codes.add(new byte[0]);
            } else {
                codes.set(i, new byte[0]);
            }
        }

        /** Without the empty codes (`statement_text`). */
        void dropEmpty() {
            for (int i = chars.size() - 1; i >= 0; i--) {
                if (codes.get(i).length == 0) {
                    chars.remove(i);
                    codes.remove(i);
                }
            }
        }
    }

    /** `Sql`: an EXEC SQL statement. */
    static final class Sql {
        String text;
        Action action;
        List<Host> uses;
        List<Host> into;
        SqlRows rows;
        Descriptor describes;
        Descriptor through;
        boolean throughIsInto;
        SqlText at;
        OracleOptions oracle;
        OpenEsqlOptions openEsql;
        String errorMap;
        AnsiDescriptor describesAnsi;
        boolean describesAnsiIsInput;
        AnsiDescriptor usingAnsi;
        AnsiDescriptor intoAnsi;
        OracleSqlda describesOracle;
        boolean describesOracleIsBind;
        OracleSqlda usingOracle;
        OracleSqlda intoOracle;
        Host context;
        String sourceFile;
        int sourceLine;
        boolean hasSource;
        String refusedByDatabase;
        /** `for_the_database`: why only the database of [database] decides whether it is executed. */
        String forTheDatabase;
        String encoding;
        /** `bytes_not_known`: why the bytes which the source has for its text are not known. */
        String bytesNotKnown;
        /** `codes`: the characters of its text which the source has at a code other than the one of the character set, with that code (`Sql::codes`). */
        Codes codes = new Codes();
        /** `unspecified`: the levels other than refuse of the points of EXEC SQL of behaviour no manual settles (`Sql::unspecified`), code and level. */
        Map<String, String> unspecified = new HashMap<>();

        Sql copy() {
            Sql s = new Sql();
            s.text = text;
            s.action = action;
            s.uses = uses;
            s.into = into;
            s.rows = rows;
            s.describes = describes;
            s.through = through;
            s.throughIsInto = throughIsInto;
            s.at = at;
            s.oracle = oracle;
            s.openEsql = openEsql;
            s.errorMap = errorMap;
            s.describesAnsi = describesAnsi;
            s.describesAnsiIsInput = describesAnsiIsInput;
            s.usingAnsi = usingAnsi;
            s.intoAnsi = intoAnsi;
            s.describesOracle = describesOracle;
            s.describesOracleIsBind = describesOracleIsBind;
            s.usingOracle = usingOracle;
            s.intoOracle = intoOracle;
            s.context = context;
            s.sourceFile = sourceFile;
            s.sourceLine = sourceLine;
            s.hasSource = hasSource;
            s.refusedByDatabase = refusedByDatabase;
            s.forTheDatabase = forTheDatabase;
            s.encoding = encoding;
            s.bytesNotKnown = bytesNotKnown;
            s.codes = codes;
            s.unspecified = unspecified;
            return s;
        }
    }

    /** `Query`: a text with its host variables, or the name of a prepared statement. */
    static final class Query {
        String text;
        List<Host> uses;
        String prepared;
    }

    /** `Cursor`: DECLARE CURSOR. */
    static final class Cursor {
        String name;
        Query query;
        boolean holds;
        boolean scrolls;
        Boolean countsRows;
        boolean hasRowsets;
        boolean isForeign;
        SqlText at;
        boolean currentOf;
        /** `Cursor::locators`: for each column, whether a FETCH of the program puts it into a locator of a LOB (G 13-5). */
        List<Boolean> locators = new ArrayList<>();
        /** `Cursor::nationals`: for each column, whether a FETCH of the program puts it into a PIC N host variable (14.8.5). */
        List<Boolean> nationals = new ArrayList<>();
        /** `Cursor::raws`: for each column, whether a FETCH of the program puts it into a host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW (Table 4-9 on 4-31). */
        List<Boolean> raws = new ArrayList<>();
        /** `Cursor::row_fetches` and `table_fetches`: whether a FETCH of the program is for one row, and whether one is for host tables. */
        boolean rowFetches;
        boolean tableFetches;
    }

    /** `OracaArea` */
    static final class OracaArea {
        Place flag;
        Place textLength;
        Place text;
        Place fileLength;
        Place file;
        Place line;
        List<Place> statistics;
    }

    /** `SqlArea`: the SQL communications area of a program. */
    static final class SqlArea {
        Place code;
        Place state;
        Place count;
        Place total;
        /** SQLERRD(1), (2), (4) and (6) of Pro*COBOL, reserved for future use (Programmer's Guide 19 and 23, 8.3.4.5): `reserved`. */
        List<Place> reserved = new ArrayList<>();
        /** SQLERRD(5) of Pro*COBOL, the offset of a parse error (Programmer's Guide 19, 8.3.3.4, p. 8-7): `offset`. */
        Place offset;
        Place messageLength;
        Place message;
        Place warnings;
        Place longMessage;
        OracaArea oraca;
    }

    /** `AreasUse` */
    static final class AreasUse {
        boolean state;
        boolean count;
        boolean message;
        boolean passes;
        boolean whole;
        boolean total;
        boolean first;
        boolean reserved;
        boolean offset;
        boolean warnings;
        boolean oracaText;
        boolean oracaStatistics;
    }

    /** `Outcome` of WHENEVER: `SqlOutcome`. */
    enum Outcome {
        NOT_FOUND,
        ERROR,
        WARNING
    }

    /**
     * What a statement is executed in, `Program` of the Rust, with the statement: as the class has it, a constant for
     * each EXEC SQL.
     */
    static final class Statement {
        int source;
        Sql statement;
        Cursor cursor;
        List<String> declared;
        SqlArea area;
        AreasUse uses;
        List<Place> places;
    }

    /** Reads a statement, which the class has as the JSON of `sql.rs` of cobaltite-java. */
    static Statement statement(String json) {
        Map<String, Object> o = object(Json.read(json));
        Statement out = new Statement();
        out.places = new ArrayList<>();
        int i = 0;
        for (Object p : list(o.get("places"))) {
            Map<String, Object> m = object(p);
            out.places.add(new Place(i++, 0, (String) m.get("name"), kindOf(m.get("kind"))));
        }
        Decoder d = new Decoder(out.places);
        out.source = (int) integer(o.get("source"));
        out.statement = d.sql(object(o.get("statement")));
        out.cursor = o.get("cursor") == null ? null : d.cursor(object(o.get("cursor")));
        if (o.get("declared") != null) {
            out.declared = new ArrayList<>();
            for (Object n : list(o.get("declared"))) {
                out.declared.add((String) n);
            }
        }
        out.area = d.area(object(o.get("area")));
        Map<String, Object> u = object(o.get("uses"));
        out.uses = new AreasUse();
        out.uses.state = bool(u.get("state"));
        out.uses.count = bool(u.get("count"));
        out.uses.message = bool(u.get("message"));
        out.uses.passes = bool(u.get("passes"));
        out.uses.whole = bool(u.get("whole"));
        out.uses.total = bool(u.get("total"));
        out.uses.first = bool(u.get("first"));
        out.uses.reserved = bool(u.get("reserved"));
        out.uses.offset = bool(u.get("offset"));
        out.uses.warnings = bool(u.get("warnings"));
        out.uses.oracaText = bool(u.get("oraca_text"));
        out.uses.oracaStatistics = bool(u.get("oraca_statistics"));
        return out;
    }

    /** `Kind` from its JSON. */
    static CobolDescription.Kind kindOf(Object o) {
        String v = variant(o);
        CobolDescription.Kind.Is is = switch (v) {
            case "Text" -> CobolDescription.Kind.Is.TEXT;
            case "RightText" -> CobolDescription.Kind.Is.RIGHT_TEXT;
            case "Number" -> CobolDescription.Kind.Is.NUMBER;
            case "Floating" -> CobolDescription.Kind.Is.FLOATING;
            case "Edited" -> CobolDescription.Kind.Is.EDITED;
            case "National" -> CobolDescription.Kind.Is.NATIONAL;
            case "RightNational" -> CobolDescription.Kind.Is.RIGHT_NATIONAL;
            case "NationalEdited" -> CobolDescription.Kind.Is.NATIONAL_EDITED;
            case "Dbcs" -> CobolDescription.Kind.Is.DBCS;
            case "Pointer" -> CobolDescription.Kind.Is.POINTER;
            default -> CobolDescription.Kind.Is.OBJECT;
        };
        Object c = content(o);
        CobolDescription.NumberKind number = null;
        if (is == CobolDescription.Kind.Is.NUMBER) {
            Map<String, Object> n = object(c);
            Object repr = n.get("repr");
            String r = variant(repr);
            String place = null;
            boolean little = false;
            if (r.equals("Zoned") || r.equals("National")) {
                place = (String) content(repr);
            } else if (content(repr) != null) {
                little = bool(object(content(repr)).get("is_little"));
            }
            number = new CobolDescription.NumberKind(r, place, little, (int) integer(n.get("digits")), (int) integer(n.get("scale")), bool(n.get("signed")),
                    n.get("signs") == null ? "Ascii" : (String) n.get("signs"));
        }
        String floating = is == CobolDescription.Kind.Is.FLOATING ? (String) c : null;
        boolean little = is == CobolDescription.Kind.Is.POINTER && bool(object(c).get("is_little"));
        return new CobolDescription.Kind(is, number, floating, little);
    }

    /** Makes the records of a statement of its JSON, with the places which it has. */
    private static final class Decoder {
        private final List<Place> places;

        Decoder(List<Place> places) {
            this.places = places;
        }

        Place place(Object o) {
            return o == null ? null : places.get((int) integer(o));
        }

        HostValue hostValue(Object o) {
            if (variant(o).equals("Item")) {
                return new HostValue(place(content(o)), null, null);
            }
            Map<String, Object> v = object(content(o));
            return new HostValue(null, place(v.get("length")), place(v.get("text")));
        }

        Host host(Object o) {
            if (o == null) {
                return null;
            }
            Map<String, Object> m = object(o);
            Host h = new Host();
            h.name = (String) m.get("name");
            h.value = hostValue(m.get("value"));
            h.indicator = place(m.get("indicator"));
            h.occurs = optionalInteger(m.get("occurs"));
            if (m.get("external") != null) {
                Map<String, Object> e = object(m.get("external"));
                External x = new External();
                x.kind = ExternalType.of((String) e.get("kind"));
                x.length = optionalInteger(e.get("length"));
                x.precision = optionalInteger(e.get("precision"));
                x.scale = optionalInteger(e.get("scale"));
                x.convBuffer = optionalInteger(e.get("conv_buffer"));
                x.littlePrefix = bool(e.get("little_prefix"));
                h.external = x;
            }
            if (m.get("arraylen") != null) {
                Map<String, Object> a = object(m.get("arraylen"));
                ArrayLen x = new ArrayLen();
                x.dimension = place(a.get("dimension"));
                x.execute = bool(a.get("execute"));
                h.arraylen = x;
            }
            h.handle = (String) m.get("handle");
            h.binary = m.get("binary") != null && bool(m.get("binary"));
            if (m.get("form") != null) {
                Map<String, Object> f = object(m.get("form"));
                h.form = (String) f.get("kind");
                h.formIsLittle = bool(f.get("is_little"));
            }
            return h;
        }

        List<Host> hosts(Object o) {
            List<Host> out = new ArrayList<>();
            for (Object h : list(o)) {
                out.add(host(h));
            }
            return out;
        }

        SqlText text(Object o) {
            if (o == null) {
                return null;
            }
            SqlText t = new SqlText();
            if (variant(o).equals("Literal")) {
                t.literal = (String) content(o);
            } else {
                t.host = host(content(o));
            }
            return t;
        }

        SqlNumber number(Object o) {
            if (o == null) {
                return null;
            }
            SqlNumber n = new SqlNumber();
            if (variant(o).equals("Constant")) {
                n.constant = integer(content(o));
            } else {
                n.host = host(content(o));
            }
            return n;
        }

        OracleSqlda oracleSqlda(Object o) {
            Map<String, Object> m = object(o);
            OracleSqlda d = new OracleSqlda();
            d.room = place(m.get("room"));
            d.found = place(m.get("found"));
            d.dimension = integer(m.get("dimension"));
            d.value = place(m.get("value"));
            d.fmt = place(m.get("fmt"));
            d.vlen = place(m.get("vlen"));
            d.fmtLen = place(m.get("fmt_len"));
            d.kind = place(m.get("kind"));
            d.indicator = place(m.get("indicator"));
            d.name = place(m.get("name"));
            d.nameMax = place(m.get("name_max"));
            d.nameLen = place(m.get("name_len"));
            d.indicatorName = place(m.get("indicator_name"));
            d.indicatorNameMax = place(m.get("indicator_name_max"));
            d.indicatorNameLen = place(m.get("indicator_name_len"));
            d.isLittle = bool(m.get("is_little"));
            d.binaryFloats = bool(m.get("binary_floats"));
            return d;
        }

        AnsiDescriptor ansiDescriptor(Object o) {
            Map<String, Object> m = object(o);
            AnsiDescriptor d = new AnsiDescriptor();
            d.global = bool(m.get("global"));
            d.name = text(m.get("name"));
            d.isLittle = bool(m.get("is_little"));
            return d;
        }

        AnsiSet ansiSet(Object o) {
            AnsiSet a = new AnsiSet();
            if (variant(o).equals("Count")) {
                a.count = number(content(o));
                return a;
            }
            Map<String, Object> m = object(content(o));
            a.number = number(m.get("number"));
            a.array = number(m.get("array"));
            a.items = new ArrayList<>();
            for (Object i : list(m.get("items"))) {
                List<Object> t = list(i);
                a.items.add(new AnsiSetItem((String) t.get(0), bool(t.get(1)), host(t.get(2))));
            }
            return a;
        }

        AnsiGet ansiGet(Object o) {
            AnsiGet a = new AnsiGet();
            if (variant(o).equals("Count")) {
                a.count = host(content(o));
                return a;
            }
            Map<String, Object> m = object(content(o));
            a.number = number(m.get("number"));
            a.array = number(m.get("array"));
            a.items = new ArrayList<>();
            for (Object i : list(m.get("items"))) {
                List<Object> t = list(i);
                a.items.add(new AnsiGetItem((String) t.get(0), host(t.get(1))));
            }
            return a;
        }

        LobStatement lobStatement(Map<String, Object> m) {
            LobStatement l = new LobStatement();
            Object verb = m.get("verb");
            l.verb = variant(verb);
            if (content(verb) != null) {
                Map<String, Object> v = object(content(verb));
                l.write = v.get("write") != null && bool(v.get("write"));
                l.append = v.get("append") != null && bool(v.get("append"));
                l.piece = (String) v.get("piece");
            }
            for (Object h : list(m.get("hosts"))) {
                List<Object> t = list(h);
                l.hosts.add(new LobHost((String) t.get(0), host(t.get(1))));
            }
            for (Object x : list(m.get("attributes"))) {
                l.attributes.add((String) x);
            }
            return l;
        }

        Descriptor descriptor(Object o) {
            Map<String, Object> m = object(o);
            Descriptor d = new Descriptor();
            d.id = place(m.get("id"));
            d.length = place(m.get("length"));
            d.room = place(m.get("room"));
            d.count = place(m.get("count"));
            d.kind = place(m.get("kind"));
            d.size = place(m.get("size"));
            d.name = hostValue(m.get("name"));
            if (m.get("data") != null) {
                List<Object> data = list(m.get("data"));
                d.data = new Place[] {place(data.get(0)), place(data.get(1))};
            }
            d.codes = place(m.get("codes"));
            d.binaryFloats = bool(m.get("binary_floats"));
            return d;
        }

        Action action(Object o) {
            Action a = new Action();
            a.kind = variant(o);
            a.raw = content(o);
            if (a.raw instanceof Map<?, ?>) {
                Map<String, Object> m = object(a.raw);
                if (m.containsKey("name") && m.get("name") instanceof String n) {
                    a.name = n;
                }
                if (m.containsKey("from")) {
                    if (a.kind.equals("Fetch")) {
                        Object f = m.get("from");
                        a.fetchFrom = new FetchFrom();
                        a.fetchFrom.kind = variant(f);
                        a.fetchFrom.number = content(f) == null ? null : number(content(f));
                    } else {
                        a.from = text(m.get("from"));
                    }
                }
                if (m.get("cursor") != null) {
                    a.cursor = (int) integer(m.get("cursor"));
                }
                if (m.get("is_rowset") != null) {
                    a.isRowset = bool(m.get("is_rowset"));
                }
                if (m.get("host") != null) {
                    a.host = host(m.get("host"));
                }
                if (m.get("kind") instanceof String k) {
                    a.handleKind = k;
                }
                switch (a.kind) {
                    case "AllocateDescriptor" -> {
                        a.descriptor = ansiDescriptor(m.get("name"));
                        a.most = integer(m.get("most"));
                        a.array = number(m.get("array"));
                    }
                    case "DeallocateDescriptor" -> a.descriptor = ansiDescriptor(m.get("name"));
                    case "Describe" -> a.bind = m.get("bind") != null && bool(m.get("bind"));
                    case "Lob" -> a.lob = lobStatement(m);
                    case "SetDescriptor" -> {
                        a.descriptor = ansiDescriptor(m.get("name"));
                        a.set = ansiSet(m.get("set"));
                    }
                    case "GetDescriptor" -> {
                        a.descriptor = ansiDescriptor(m.get("name"));
                        a.get = ansiGet(m.get("get"));
                    }
                    default -> {
                    }
                }
            }
            return a;
        }

        Sql sql(Map<String, Object> m) {
            Sql s = new Sql();
            s.text = (String) m.get("text");
            s.action = action(m.get("action"));
            s.uses = hosts(m.get("uses"));
            s.into = hosts(m.get("into"));
            if (m.get("rows") != null) {
                Map<String, Object> r = object(m.get("rows"));
                s.rows = new SqlRows();
                s.rows.most = optionalInteger(r.get("most"));
                s.rows.wanted = number(r.get("wanted"));
            }
            s.describes = m.get("describes") == null ? null : descriptor(m.get("describes"));
            if (m.get("through") != null) {
                List<Object> t = list(m.get("through"));
                s.through = descriptor(t.get(0));
                s.throughIsInto = bool(t.get(1));
            }
            s.at = text(m.get("at"));
            if (m.get("oracle") != null) {
                Map<String, Object> o = object(m.get("oracle"));
                OracleOptions x = new OracleOptions();
                x.mode = (String) o.get("mode");
                x.typeCodeAnsi = bool(o.get("type_code_ansi"));
                x.picx = (String) o.get("picx");
                x.closeOnCommit = bool(o.get("close_on_commit"));
                x.closeOnCommitOpen = o.get("close_on_commit_open") != null && bool(o.get("close_on_commit_open"));
                x.endOfFetch = (int) integer(o.get("end_of_fetch"));
                x.unsafeNull = bool(o.get("unsafe_null"));
                x.dbms = (String) o.get("dbms");
                x.selectError = bool(o.get("select_error"));
                x.oraca = bool(o.get("oraca"));
                x.releaseCursor = o.get("release_cursor") != null && bool(o.get("release_cursor"));
                x.preparedOnce = o.get("prepared_once") != null && bool(o.get("prepared_once"));
                x.cwhSql99 = o.get("cwh_sql99") == null || bool(o.get("cwh_sql99"));
                x.prefetch = o.get("prefetch") == null ? null : (Long) integer(o.get("prefetch"));
                x.memforprefetch = o.get("memforprefetch") == null ? null : (Long) integer(o.get("memforprefetch"));
                x.release = (int) integer(o.get("release"));
                s.oracle = x;
            }
            if (m.get("open_esql") != null) {
                Map<String, Object> o = object(m.get("open_esql"));
                OpenEsqlOptions x = new OpenEsqlOptions();
                x.checkSingleton = (Boolean) o.get("check_singleton");
                x.ansi92Entry = bool(o.get("ansi92_entry"));
                x.closeOnCommit = bool(o.get("close_on_commit"));
                x.closeOnRollback = bool(o.get("close_on_rollback"));
                x.checkDupCursor = bool(o.get("check_dup_cursor"));
                x.allowNullChar = bool(o.get("allow_null_char"));
                x.date = (String) o.get("date");
                x.dateDelimiter = o.get("date_delimiter") == null ? null : ((String) o.get("date_delimiter")).charAt(0);
                x.time = (String) o.get("time");
                x.timeDelimiter = o.get("time_delimiter") == null ? null : ((String) o.get("time_delimiter")).charAt(0);
                x.timestampSeparator = ((String) o.get("timestamp_separator")).charAt(0);
                x.detectDate = bool(o.get("detect_date"));
                x.detectByServer = bool(o.get("detect_by_server"));
                x.testSqlstate = bool(o.get("test_sqlstate"));
                x.picxBinary = bool(o.get("picx_binary"));
                x.unoptimized = bool(o.get("unoptimized"));
                x.autocommit = bool(o.get("autocommit"));
                x.transactionAuto = bool(o.get("transaction_auto"));
                s.openEsql = x;
            }
            s.errorMap = (String) m.get("error_map");
            if (m.get("describes_ansi") != null) {
                s.describesAnsi = ansiDescriptor(list(m.get("describes_ansi")).get(0));
                s.describesAnsiIsInput = bool(list(m.get("describes_ansi")).get(1));
            }
            s.usingAnsi = m.get("using_ansi") == null ? null : ansiDescriptor(m.get("using_ansi"));
            s.intoAnsi = m.get("into_ansi") == null ? null : ansiDescriptor(m.get("into_ansi"));
            if (m.get("describes_oracle") != null) {
                s.describesOracle = oracleSqlda(list(m.get("describes_oracle")).get(0));
                s.describesOracleIsBind = bool(list(m.get("describes_oracle")).get(1));
            }
            s.usingOracle = m.get("using_oracle") == null ? null : oracleSqlda(m.get("using_oracle"));
            s.intoOracle = m.get("into_oracle") == null ? null : oracleSqlda(m.get("into_oracle"));
            s.context = host(m.get("context"));
            if (m.get("source") != null) {
                List<Object> f = list(m.get("source"));
                s.sourceFile = (String) f.get(0);
                s.sourceLine = (int) integer(f.get(1));
                s.hasSource = true;
            }
            s.refusedByDatabase = (String) m.get("refused_by_database");
            s.forTheDatabase = (String) m.get("for_the_database");
            s.encoding = (String) m.get("encoding");
            s.bytesNotKnown = (String) m.get("bytes_not_known");
            for (Object one : m.get("codes") == null ? List.of() : list(m.get("codes"))) {
                List<Object> pair = list(one);
                List<Object> code = list(pair.get(1));
                byte[] bytes = new byte[code.size()];
                for (int i = 0; i < bytes.length; i++) {
                    bytes[i] = (byte) integer(code.get(i));
                }
                s.codes.add(((String) pair.get(0)).codePointAt(0), bytes);
            }
            for (Object one : m.get("unspecified") == null ? List.of() : list(m.get("unspecified"))) {
                List<Object> pair = list(one);
                s.unspecified.put((String) pair.get(0), (String) pair.get(1));
            }
            return s;
        }

        Cursor cursor(Map<String, Object> m) {
            Cursor c = new Cursor();
            c.name = (String) m.get("name");
            Object q = m.get("query");
            c.query = new Query();
            if (variant(q).equals("Text")) {
                Map<String, Object> t = object(content(q));
                c.query.text = (String) t.get("text");
                c.query.uses = hosts(t.get("uses"));
            } else {
                c.query.prepared = (String) content(q);
            }
            c.holds = bool(m.get("holds"));
            c.scrolls = bool(m.get("scrolls"));
            c.countsRows = (Boolean) m.get("counts_rows");
            c.hasRowsets = bool(m.get("has_rowsets"));
            c.isForeign = bool(m.get("is_foreign"));
            c.at = text(m.get("at"));
            c.currentOf = bool(m.get("current_of"));
            c.rowFetches = m.get("row_fetches") != null && bool(m.get("row_fetches"));
            c.tableFetches = m.get("table_fetches") != null && bool(m.get("table_fetches"));
            if (m.get("locators") != null) {
                for (Object o : list(m.get("locators"))) {
                    c.locators.add(Boolean.TRUE.equals(o));
                }
            }
            if (m.get("nationals") != null) {
                for (Object o : list(m.get("nationals"))) {
                    c.nationals.add(Boolean.TRUE.equals(o));
                }
            }
            if (m.get("raws") != null) {
                for (Object o : list(m.get("raws"))) {
                    c.raws.add(Boolean.TRUE.equals(o));
                }
            }
            return c;
        }

        SqlArea area(Map<String, Object> m) {
            SqlArea a = new SqlArea();
            a.code = place(m.get("code"));
            a.state = place(m.get("state"));
            a.count = place(m.get("count"));
            a.total = place(m.get("total"));
            if (m.get("reserved") != null) {
                for (Object p : list(m.get("reserved"))) {
                    a.reserved.add(place(p));
                }
            }
            a.offset = place(m.get("offset"));
            if (m.get("message") != null) {
                List<Object> pair = list(m.get("message"));
                a.messageLength = place(pair.get(0));
                a.message = place(pair.get(1));
            }
            a.warnings = place(m.get("warnings"));
            a.longMessage = place(m.get("long_message"));
            if (m.get("oraca") != null) {
                Map<String, Object> o = object(m.get("oraca"));
                OracaArea x = new OracaArea();
                x.flag = place(o.get("flag"));
                x.textLength = place(list(o.get("text")).get(0));
                x.text = place(list(o.get("text")).get(1));
                x.fileLength = place(list(o.get("file")).get(0));
                x.file = place(list(o.get("file")).get(1));
                x.line = place(o.get("line"));
                x.statistics = new ArrayList<>();
                for (Object p : list(o.get("statistics"))) {
                    x.statistics.add(place(p));
                }
                a.oraca = x;
            }
            return a;
        }
    }

    // -- storage ------------------------------------------------------------------------------------------------

    /** What the class gives for a place of a statement: its area, in an occurrence of its innermost table, 0 for as it is written. */
    interface Places {
        Cobol.Area at(int which, long occurrence);
    }

    /** `Memory`: the storage of the program, the areas of the class, read and set as they are now. */
    static final class Memory {
        private final Places places;

        Memory(Places places) {
            this.places = places;
        }

        String name(Place p) {
            return p.name;
        }

        CobolDescription.Kind kind(Place p) {
            return p.kind;
        }

        private Cobol.Area area(Place p) {
            if (p.direct != null) {
                if (!p.direct.isThere()) {
                    throw wrong(p.name + " is used, but its address is not that of any storage, or of storage which is gone");
                }
                return p.occurrence == 0 ? p.direct : occurrence(p.direct, p.occurrence, p.stride, p.count, p.name);
            }
            return places.at(p.which, p.occurrence);
        }

        /** `Executing::lasting_host`: the host variable where it is now, for later statements. */
        Host kept(Host h) {
            Host k = h.copy();
            k.value = h.value.isItem() ? new HostValue(lasting(h.value.item, h.occurs), null, null) : new HostValue(null, lasting(h.value.length, h.occurs), lasting(h.value.text, h.occurs));
            k.indicator = h.indicator == null ? null : lasting(h.indicator, h.occurs);
            return k;
        }

        /**
         * `Memory::lasting`: "Reference semantics uses the addresses of your host variables" (Pro*COBOL Programmer's Guide 10.2, 10-6), so the place
         * is where it is at the SET DESCRIPTOR, whatever a later CALL has as its argument.
         */
        private Place lasting(Place p, Long occurs) {
            if (p.direct != null) {
                return p;
            }
            if (occurs == null || p.occurrence != 0) {
                return Place.at(area(p).now(), p.name, p.kind);
            }
            // A table, whose elements are one after the other.
            Cobol.Area first = area(p.occurrence(1)).now();
            int stride = occurs > 1 ? Cobol.Area.distance(first, area(p.occurrence(2)).now()) : first.size();
            return Place.table(first, p.name, p.kind, stride, occurs);
        }

        /** `Memory::is_there`: whether the storage of a place which `kept` gave is still there. */
        private boolean isThere(Place p) {
            return p == null || p.direct == null || p.direct.isThere();
        }

        /** The same of a host variable. */
        boolean isThere(Host h) {
            return h.value.isItem() ? isThere(h.value.item) : isThere(h.value.length) && isThere(h.value.text);
        }

        /** `Memory::at_address`: the place with so many bytes at the address which the pointer at `pointer` has. */
        Place atAddress(Place pointer, int size, CobolDescription.Kind kind, String name) {
            byte[] bytes = bytes(pointer);
            long address = 0;
            for (int i = 0; i < bytes.length; i++) {
                int b = bytes[pointer.kind.isLittle ? bytes.length - 1 - i : i] & 0xFF;
                address = address << 8 | b;
            }
            return atNumberAddress(address, size, kind, name);
        }

        /** `Memory::at_number_address`: as `place_at` of the interpreter, with the messages of `storage_at`. */
        Place atNumberAddress(long address, int size, CobolDescription.Kind kind, String name) {
            if (address == 0) {
                throw wrong(name + " is used, but it has no address");
            }
            Cobol.Addresses.Piece piece = Cobol.Addresses.at(address);
            if (piece == null) {
                throw wrong(name + " is used, but its address is not that of any storage, or of storage which is gone");
            }
            int offset = (int) (address - piece.first());
            int there = piece.size() - offset;
            if (there < size) {
                throw wrong(name + " has " + size + " bytes, but there are only " + there + " from its address on");
            }
            return Place.at(piece.root().part(piece.start() + offset + 1, size), name, kind);
        }

        /** `Memory::part_of` */
        Place partOf(Place p, int offset, int size, CobolDescription.Kind kind) {
            return Place.at(area(p).part(offset + 1, size), p.name, kind);
        }

        /** `Memory::table` */
        Place table(Place p, long count, int size, CobolDescription.Kind kind) {
            return Place.table(area(p).part(1, size), p.name, kind, size, count);
        }

        /** `Memory::bytes` */
        byte[] bytes(Place p) {
            Cobol.Area a = area(p);
            String why = Cobol.unknownWhy(a);
            if (why != null) {
                throw wrong(Cobol.unknownText(p.name, why));
            }
            // What SQL reads of storage, as an input host variable, must not be undefined (`undefined::forgotten`).
            Cobol.used(a, p.name);
            return bytesOf(a.text());
        }

        /** `Memory::size`: how many bytes the place has, without reading them. */
        int size(Place p) {
            // Also of one which SET DESCRIPTOR kept and whose storage is gone: DATA without REF has its values.
            return p.direct != null ? p.direct.size() : area(p).size();
        }

        /** `Memory::bytes_part`: `length` bytes from `offset` on, read and checked as `bytes` checks them. */
        byte[] bytesPart(Place p, int offset, int length) {
            if (offset + length > size(p)) {
                throw wrong(p.name + " has " + size(p) + " bytes, not " + (offset + length));
            }
            // None, as of a VARCHAR or VARRAW whose length field is 0: an area of no byte is no part of it (`Cobol.checkPart`).
            if (length == 0) {
                return new byte[0];
            }
            return bytes(partOf(p, offset, length, p.kind));
        }

        /** `Memory::bytes_mut_part`: only these bytes are put there, and only they are known and no longer undefined. */
        void writePart(Place p, int offset, byte[] bytes) {
            if (offset + bytes.length > size(p)) {
                throw wrong(p.name + " has " + size(p) + " bytes, not " + (offset + bytes.length));
            }
            if (bytes.length == 0) {
                return;
            }
            write(partOf(p, offset, bytes.length, p.kind), bytes);
        }

        /** What `Memory::text_bytes` checks: bytes which READ left undefined are not read. */
        void checkUsed(Place p) {
            Cobol.used(area(p), p.name);
        }

        private static byte[] bytesOf(String text) {
            byte[] out = new byte[text.length()];
            for (int i = 0; i < out.length; i++) {
                out[i] = (byte) text.charAt(i);
            }
            return out;
        }

        /** The ranges of the bytes of a place which are not known, from its start, as `Memory::text_bytes` gives them. */
        List<int[]> unknownRanges(Place p) {
            return Cobol.unknownRanges(area(p));
        }

        /** The bytes of a place, also those which are not known. */
        byte[] rawBytes(Place p) {
            return bytesOf(area(p).rawText());
        }

        /** What `Memory::bytes_mut` changes: what is put there is known, also where it was not. */
        void write(Place p, byte[] bytes) {
            Cobol.Area a = area(p);
            Cobol.defines(a);
            char[] chars = new char[bytes.length];
            for (int i = 0; i < bytes.length; i++) {
                chars[i] = (char) (bytes[i] & 0xFF);
            }
            a.set(new String(chars));
        }

        /** `Memory::not_known` */
        void notKnown(Place p, String why) {
            Cobol.unknownMark(area(p), why, p.name);
        }

        /** `Memory::not_known_part` and `Memory::mark_not_known_part`: `offset` counts from 0, that of a part from 1. */
        void notKnownPart(Place p, int offset, int length, String why) {
            Cobol.unknownMark(area(p).part(offset + 1, length), why, p.name);
        }

        /** `Memory::hexadecimal` */
        BigDecimal hexadecimal(Place p) {
            String why = Cobol.unknownWhy(area(p));
            if (why != null) {
                throw wrong(Cobol.unknownText(p.name, why));
            }
            Cobol.used(area(p), p.name);
            // `Machine::evaluate` of the item: by the rules of IBM, the only ones with which Java has hexadecimal
            // floating point (rules.rs, has_hexadecimal_floats), it is computed in floating point with 18 digits.
            String text = area(p).text();
            HexFloat f = kind(p).floating.equals("HexadecimalShort") ? HexFloat.fromComp1(text) : HexFloat.fromComp2(text);
            return f.decimal();
        }
    }

    /** A place which an EXEC SQL statement has and Java has no storage for, as RETURN-CODE of a cursor of another program: never used, and a use is refused. */
    static Cobol.Area unavailable(String name) {
        throw new IllegalStateException("not supported in Java: EXEC SQL with " + name);
    }

    /** The default of the switch which gives the area of a place: there is none of that number. */
    static Cobol.Area noPlace(int which) {
        throw new IllegalArgumentException("no place " + which);
    }

    // -- the routines of SQLLIB ---------------------------------------------------------------------------------

    /** The arguments of a CALL of a routine of SQLLIB, as the places of a statement. */
    static final class Routine {
        List<Place> places;
    }

    /** A `Routine` from its JSON, which the translation makes. */
    static Routine routine(String json) {
        Map<String, Object> o = object(Json.read(json));
        Routine out = new Routine();
        out.places = new ArrayList<>();
        int i = 0;
        for (Object p : list(o.get("places"))) {
            Map<String, Object> m = object(p);
            out.places.add(new Place(i++, 0, (String) m.get("name"), kindOf(m.get("kind"))));
        }
        return out;
    }

    /**
     * `call_oracle` of the interpreter (cobaltite-interp/src/sql.rs): CALL of a routine of the SQLLIB of Pro*COBOL,
     * SQLADR, SQLPRC, SQLPR2 and SQLNUL (Pro*COBOL Programmer's Guide 11-10, 11-14, 11-15), SQLGLM and SQLGLS (8-9,
     * 8-16), and SQLROWIDGET (10.2, 4-27). `address` is that of the first argument, for SQLADR.
     */
    static void sqllib(String routine, Routine r, long address, Places places) {
        int count = routine.equals("SQLADR") || routine.equals("SQLROWIDGET") ? 2 : 3;
        List<Place> args = r.places;
        if (args.size() != count) {
            throw wrong("CALL \"" + routine + "\" needs " + count + " arguments, not " + args.size());
        }
        CobolDescription.Description description = CobolDescription.given() ? CobolDescription.description() : new CobolDescription.Description();
        Executing x = new Executing(new Memory(places), description, SESSION, given == null ? new int[description.sql.size()] : given, null);
        switch (routine) {
            // "A call to SQLADR stores the address of BUFFER in ADDRESS."
            case "SQLADR" -> x.sqllibPut(args.get(1), BigInteger.valueOf(address));
            // "SQLROWIDGET enables you to retrieve the ROWID of the last row inserted, updated, or selected. SQLROWIDGET
            // requires a context or NULL and a ROWID as its arguments" (Pro*COBOL Programmer's Guide 10.2, 4-27).
            case "SQLROWIDGET" -> SESSION.rowidGet(x.sqllibContext(args.get(0)), x.sqllibHandle(args.get(1), "the universal ROWID"));
            // "VALUE-TYPE ... TYPE-CODE: ... with the high-order bit cleared. NULL-STATUS: ... 1 means that the column allows NULLs."
            case "SQLNUL" -> {
                int bits = x.sqllibArgument(args.get(0), "VALUE-TYPE").intValue() & 0xFFFF;
                x.sqllibPut(args.get(1), BigInteger.valueOf(bits & 0x7FFF));
                x.sqllibPut(args.get(2), BigInteger.valueOf((bits & 0x8000) != 0 ? 1 : 0));
            }
            // "LENGTH: ... The scale and precision of the value are stored in the low and next-higher bytes." For the
            // datatypes of Table 11-4 on 11-15, whose scale is -127, SQLPRC gives zero and SQLPR2 what the table has.
            case "SQLPRC", "SQLPR2" -> {
                BigInteger len = x.sqllibArgument(args.get(0), "LENGTH");
                long precision = len.shiftRight(8).and(BigInteger.valueOf(0xFF)).longValue();
                long scale = (byte) len.and(BigInteger.valueOf(0xFF)).intValue();
                boolean floating = scale == -127;
                if (routine.equals("SQLPRC") && floating) {
                    precision = 0;
                    scale = 0;
                }
                x.sqllibPut(args.get(1), BigInteger.valueOf(precision));
                x.sqllibPut(args.get(2), BigInteger.valueOf(scale));
            }
            default -> {
                if (SESSION.unknown != null) {
                    throw wrong("CALL \"" + routine + "\" gives what is not known, as it comes from " + SESSION.unknown);
                }
                if (routine.equals("SQLGLM")) {
                    // "MSG-TEXT ... blank-pads to the end of this field", MSG-LENGTH "the actual length" (8-9, 8-10).
                    BigInteger max = x.sqllibArgument(args.get(1), "MAX-SIZE");
                    int size = x.m.rawBytes(args.get(0)).length;
                    String message = SESSION.lastMessage == null ? "" : SESSION.lastMessage;
                    int limit = max.signum() < 0 ? 0 : (int) Math.min(Math.min(max.min(BigInteger.valueOf(Integer.MAX_VALUE)).longValue(), size), 512);
                    // In bytes of the character set of NLS_LANG, as SQLERRMC (`message_start` of sql.rs).
                    CobolDescription.Kind.Is is = args.get(0).kind.is;
                    if (is != CobolDescription.Kind.Is.TEXT && is != CobolDescription.Kind.Is.RIGHT_TEXT) {
                        throw wrong("CALL \"SQLGLM\": " + x.m.name(args.get(0)) + " is not PIC X");
                    }
                    byte[] bytes = x.messageStart(message, limit);
                    x.giveBytes(args.get(0), bytes, message);
                    x.sqllibPut(args.get(2), BigInteger.valueOf(bytes.length));
                } else {
                    // "SQLSTM ... blank padded ... STMLEN returns the actual number of bytes ... SQLFC ... the SQL function
                    // code" (8-16, 8-17).
                    BigInteger in = x.sqllibArgument(args.get(1), "STMLEN");
                    int size = x.m.rawBytes(args.get(0)).length;
                    CobolDescription.Kind.Is is = args.get(0).kind.is;
                    boolean valid = (is == CobolDescription.Kind.Is.TEXT || is == CobolDescription.Kind.Is.RIGHT_TEXT) && in.signum() >= 0
                            && in.compareTo(BigInteger.valueOf(size)) <= 0;
                    if (is != CobolDescription.Kind.Is.TEXT && is != CobolDescription.Kind.Is.RIGHT_TEXT) {
                        throw wrong("CALL \"SQLGLS\": " + x.m.name(args.get(0)) + " is not PIC X");
                    }
                    // The bytes which Pro*COBOL has for the text, with the codes of the source (`statement_start_in` of sql.rs).
                    String text = "";
                    byte[] bytes = new byte[0];
                    int code = 0;
                    if (valid && SESSION.lastStatement != null) {
                        text = SESSION.lastStatement;
                        bytes = x.statementStart(text, SESSION.lastStatementCodes, SESSION.lastStatementNotKnown, in.intValue());
                        code = SESSION.lastStatementCode;
                    }
                    x.giveBytes(args.get(0), bytes, text);
                    x.sqllibPut(args.get(1), BigInteger.valueOf(bytes.length));
                    x.sqllibPut(args.get(2), BigInteger.valueOf(code));
                }
            }
        }
    }

    /** A subscript of a host table: the area of `first`, the first occurrence, in occurrence `n`, checked as the interpreter checks it. */
    static Cobol.Area occurrence(Cobol.Area first, long n, long stride, long max, String name) {
        if (n < 1 || n > max) {
            throw wrong("a subscript of " + name + " is " + n + ", and has to be from 1 to " + max);
        }
        return first.shifted((int) ((n - 1) * stride));
    }

    // -- the run ------------------------------------------------------------------------------------------------

    /** `Seen`: what a statement which was executed had, for those who look at the statements. */
    static final class Seen {
        String dynamic;
        String executes;
        List<CobolDescription.Pair<String, String>> values = new ArrayList<>();
        Integer code;
        boolean partial;
    }

    /** The one session of the run, and how often each answer of the description was given. */
    private static final Session SESSION = new Session();
    private static int[] given;

    /** Whether the record of the statements was started. */
    private static boolean recording;

    /**
     * Whether the program calls `"SQLROWIDGET"` (Pro*COBOL Programmer's Guide 10.2, 4-27), which the generated `main` sets: only
     * then does the JDBC driver ask for the ROWID of the rows which INSERT ... VALUES and UPDATE changed (CobolDatabase.java).
     */
    static boolean rowidUsed;

    /** The run of a program with EXEC SQL needs a description of the input, as `cobaltite_native` `Ctx::needs_description`. */
    static void needsDescription() {
        if (!CobolDescription.given()) {
            throw wrong("EXEC SQL is only executed with a description of the input, which has what it gives");
        }
    }

    /** A parameter of the first program, which {@link #parameters} fills: its name and its area. */
    static final class Parameter {
        final String name;
        final Cobol.Area area;
        /** [MF] Not in the LINKAGE SECTION: the program starts with a MOVE to it (HRLHLHDPF602). */
        final boolean isCopied;

        Parameter(String name, Cobol.Area area, boolean isCopied) {
            this.name = name;
            this.area = area;
            this.isCopied = isCopied;
        }
    }

    /**
     * An item of the first program, as `given::Item` has it: the parameter it is in (-1 for none), its name and the
     * groups it is in (the innermost first, in capitals), where it is in its area and its size (of the first
     * occurrence), its kind, the tables it is in (the bytes of an occurrence and how many there are, from the
     * outermost), whether it is a group or redefines something, the record whose pointer gives its address if it is
     * BASED, and what ZERO puts into it for `rest = "initialized"` (null if it is no number, floating point or
     * numeric-edited item).
     */
    static final class Item {
        final int parameter;
        final String name;
        final String[] groups;
        final int offset, size;
        private final String kindJson;
        private CobolDescription.Kind kind;
        final int[] tables;
        final boolean isGroup, redefines;
        final String based, zero;

        Item(int parameter, String name, String[] groups, int offset, int size, String kind, int[] tables, boolean isGroup, boolean redefines, String based,
                String zero) {
            this.parameter = parameter;
            this.name = name;
            this.groups = groups;
            this.offset = offset;
            this.size = size;
            this.kindJson = kind;
            this.tables = tables;
            this.isGroup = isGroup;
            this.redefines = redefines;
            this.based = based;
            this.zero = zero;
        }

        /** One which is not in a parameter: the description can name it, which is refused. */
        Item(String name, String[] groups, int[] tables, String based) {
            this(-1, name, groups, 0, 0, null, tables, false, false, based, null);
        }

        CobolDescription.Kind kind() {
            if (kind == null) {
                kind = kindOf(Json.read(kindJson));
            }
            return kind;
        }
    }

    /**
     * Fills the parameters of the first program as the description of the input tells
     * (`given.rs`): `parm`, or `parameters` with `value`, `values` and `rest`. A parameter which
     * the description does not have is not known when the statements of SQL are recorded, and one
     * whose `rest` is `unknown` has the bytes which `values` does not tell not known, as the
     * characters of `Cobol.unknownChar`. The texts go in as the bytes of their characters in the
     * encoding of the source, `encoding`: the decoder of `Cobol.nameOf` ("" for one it has not)
     * and the name under which it was given, see {@link #textBytes}. `items` are those of the
     * program, which the description names.
     */
    static void parameters(String program, String[] encoding, Parameter[] parameters, Item... items) {
        if (!CobolDescription.given()) {
            // The others are looked at where a statement uses them (`Cobol.given`), after what it evaluates before them.
            for (Parameter p : parameters) {
                if (p.isCopied) {
                    Cobol.calledWithout(p.area, p.name);
                }
            }
            return;
        }
        CobolDescription.Description description = CobolDescription.description();
        if (description.parm != null) {
            if (parameters.length != 1) {
                throw wrong("there is a `parm` in the description of the input, but " + program + " has " + parameters.length + " parameters, not one");
            }
            byte[] text = textBytes("`parm`", description.parm, encoding);
            // Its length has to fit into a halfword, in the bytes of the encoding (`given::given`).
            if (text.length > Short.MAX_VALUE) {
                throw wrong("parm is too long: it has " + text.length + " bytes in " + encoding[1] + ", and its length has to fit into a halfword");
            }
            char[] all = new char[2 + text.length];
            all[0] = (char) ((text.length >> 8) & 0xFF);
            all[1] = (char) (text.length & 0xFF);
            for (int i = 0; i < text.length; i++) {
                all[2 + i] = (char) (text[i] & 0xFF);
            }
            Cobol.Area area = parameters[0].area;
            int room = Math.min(all.length, Cobol.sizeOf(area));
            Cobol.stored(area);
            area.put(1, room, new String(all, 0, room));
            // The interpreter calls the program with these bytes only, and a place which goes beyond them ends the run
            // where it is used, read or written (`beyond_parameter`): `Cobol.reach` checks it before each statement.
            Cobol.calledWith(area, all.length);
            return;
        }
        List<CobolDescription.Parameter> given = description.parameters;
        if (given.size() > parameters.length) {
            throw wrong("the parameters in the description of the input are not those of " + program + " in their order: " + parameterNames(parameters));
        }
        for (int i = 0; i < given.size(); i++) {
            if (!given.get(i).name.equalsIgnoreCase(parameters[i].name)) {
                throw wrong("the parameters in the description of the input are not those of " + program + " in their order: " + parameterNames(parameters));
            }
        }
        for (int i = 0; i < given.size(); i++) {
            fillParameter(i, parameters, given.get(i), items, program, encoding);
        }
        // To find the statements of SQL, a parameter which the description does not have is there, as long as its
        // record, but what is in it is not known. Else the program is called without it, and using it ends the run
        // (`missing_parameter`, which `Cobol.reach` tells).
        boolean recording = System.getProperty("cobaltite.sql.record") != null;
        for (int i = given.size(); i < parameters.length; i++) {
            Parameter p = parameters[i];
            Item record = record(items, i);
            // The interpreter stops at the first one without a record: those after it are not there either.
            recording &= record != null;
            if (!recording) {
                Cobol.calledWithout(p.area, p.name);
                continue;
            }
            String why = "the parameter " + p.name + ", which the description of the input does not have";
            Cobol.stored(p.area);
            fillUnknown(p.area, 0, Math.min(record.size, Cobol.sizeOf(p.area)), why);
            Cobol.calledWith(p.area, record.size);
        }
    }

    /** `given::parameter_record`: the record of parameter `number`, or null. */
    private static Item record(Item[] items, int number) {
        for (Item d : items) {
            if (d.parameter == number && d.groups.length == 0 && !d.redefines) {
                return d;
            }
        }
        return null;
    }

    /** The items which the methods of a program give, together. */
    static Item[] items(Item[]... parts) {
        List<Item> all = new ArrayList<>();
        for (Item[] part : parts) {
            all.addAll(java.util.Arrays.asList(part));
        }
        return all.toArray(new Item[0]);
    }

    private static String parameterNames(Parameter[] parameters) {
        if (parameters.length == 0) {
            return "none";
        }
        StringBuilder out = new StringBuilder();
        for (Parameter p : parameters) {
            if (out.length() > 0) {
                out.append(", ");
            }
            out.append(p.name);
        }
        return out.toString();
    }

    /**
     * `given::fill_parameter`: fills parameter `number`, which was low values, as `given` tells. Its bytes are
     * changed as in the Rust, and put into its area at the end.
     */
    private static void fillParameter(int number, Parameter[] parameters, CobolDescription.Parameter given, Item[] items, String program, String[] encoding) {
        Parameter p = parameters[number];
        Item record = record(items, number);
        if (record == null) {
            throw wrong("not supported: a value for the parameter " + given.name);
        }
        // The interpreter calls the program with the bytes of the record, which a REDEFINES after it can pass:
        // what goes beyond them is not there (`Cobol.reach`).
        byte[] bytes = new byte[Math.min(record.size, Cobol.sizeOf(p.area))];
        Cobol.stored(p.area);
        Cobol.calledWith(p.area, record.size);
        if (given.value != null) {
            give(given.name, record.kind(), bytes, given.value, encoding);
            put(p.area, 0, bytes);
            return;
        }
        if (given.rest == CobolDescription.Rest.SPACES || given.rest == CobolDescription.Rest.INITIALIZED) {
            java.util.Arrays.fill(bytes, (byte) ' ');
            // A pointer or an object reference holds no characters: with either it is NULL.
            for (Item d : items) {
                if (d.parameter == number && !d.isGroup && !d.redefines
                        && (d.kind().is == CobolDescription.Kind.Is.POINTER || d.kind().is == CobolDescription.Kind.Is.OBJECT)) {
                    for (int at : places(d)) {
                        java.util.Arrays.fill(bytes, at, at + d.size, (byte) 0);
                    }
                }
            }
        }
        if (given.rest == CobolDescription.Rest.INITIALIZED) {
            for (Item d : items) {
                if (d.parameter == number && d.zero != null) {
                    for (int at : places(d)) {
                        for (int i = 0; i < d.size; i++) {
                            bytes[at + i] = (byte) d.zero.charAt(i);
                        }
                    }
                }
            }
        }
        boolean[] told = new boolean[bytes.length];
        if (given.rest != null && given.rest != CobolDescription.Rest.UNKNOWN) {
            java.util.Arrays.fill(told, true);
        }
        for (CobolDescription.Pair<CobolDescription.ItemName, CobolDescription.Value> v : given.values) {
            CobolDescription.ItemName name = v.first;
            Item d = find(items, name, program, parameters, number);
            int start = d.offset;
            for (int t = 0; t < d.tables.length; t += 2) {
                start += (int) (name.subscripts.get(t / 2) - 1) * d.tables[t];
            }
            if (d.parameter != number || start + d.size > bytes.length) {
                throw wrong("in the description of the input, " + name.text + " is not in the parameter " + given.name);
            }
            java.util.Arrays.fill(told, start, start + d.size, true);
            byte[] target = java.util.Arrays.copyOfRange(bytes, start, start + d.size);
            give(name.text, d.kind(), target, v.second, encoding);
            System.arraycopy(target, 0, bytes, start, d.size);
        }
        put(p.area, 0, bytes);
        if (given.rest == CobolDescription.Rest.UNKNOWN) {
            String why = "the parameter " + p.name + ", of which the description of the input does not tell all";
            int i = 0;
            while (i < told.length) {
                if (told[i]) {
                    i++;
                    continue;
                }
                int j = i + 1;
                while (j < told.length && !told[j]) {
                    j++;
                }
                fillUnknown(p.area, i, j - i, why);
                i = j;
            }
            return;
        }
        for (int i = 0; i < told.length; i++) {
            if (!told[i]) {
                throw wrong("the description of the input does not tell what is in " + given.name + " from byte " + (i + 1) + " on: it needs more values, or `rest`");
            }
        }
    }

    /** Where each occurrence of an item is in its area. */
    private static int[] places(Item d) {
        int[] places = {d.offset};
        for (int t = 0; t < d.tables.length; t += 2) {
            int stride = d.tables[t];
            int max = d.tables[t + 1];
            int[] more = new int[places.length * max];
            for (int i = 0; i < places.length; i++) {
                for (int n = 0; n < max; n++) {
                    more[i * max + n] = places[i] + n * stride;
                }
            }
            places = more;
        }
        return places;
    }

    private static void put(Cobol.Area area, int offset, byte[] bytes) {
        char[] chars = new char[bytes.length];
        for (int i = 0; i < bytes.length; i++) {
            chars[i] = (char) (bytes[i] & 0xFF);
        }
        area.put(offset + 1, bytes.length, new String(chars));
    }

    /**
     * `given::find`: the item which `name` stands for, of all items of the program: its name, and its groups in their
     * order, the innermost first, with the subscripts which its tables need. Its area has to be there, as the
     * interpreter's `area_of` finds it while parameter `number` is filled: a parameter after it, or a record which a
     * pointer gives an address, has none yet (`missing_parameter`, `storage_at`).
     */
    private static Item find(Item[] items, CobolDescription.ItemName name, String program, Parameter[] parameters, int number) {
        Item found = null;
        for (Item d : items) {
            if (!d.name.equals(name.name)) {
                continue;
            }
            int at = 0;
            boolean all = true;
            for (String g : name.groups) {
                while (at < d.groups.length && !d.groups[at].equals(g)) {
                    at++;
                }
                if (at == d.groups.length) {
                    all = false;
                    break;
                }
                at++;
            }
            if (!all) {
                continue;
            }
            if (found != null) {
                throw wrong("in the description of the input, " + name.text + " can be several items: name a group with OF");
            }
            found = d;
        }
        if (found == null) {
            throw wrong("in the description of the input, " + name.text + " is not an item of " + program + ", or one which is not supported");
        }
        int tables = found.tables.length / 2;
        if (tables != name.subscripts.size()) {
            throw wrong("in the description of the input, " + name.text + " needs " + tables + " subscripts, not " + name.subscripts.size());
        }
        if (found.parameter > number || found.parameter < 0 && found.based != null) {
            throw wrong(found.based != null ? found.based + " is used, but it has no address" : parameters[found.parameter].name + " is used, but the program was called without it");
        }
        for (int t = 0; t < tables; t++) {
            long n = name.subscripts.get(t);
            int max = found.tables[2 * t + 1];
            if (n < 1 || n > max) {
                throw wrong("in the description of the input, a subscript of " + name.text + " has to be from 1 to " + max);
            }
        }
        return found;
    }

    /**
     * `given::give_in`: puts a value into an item, `target`, which has its bytes. A text which is not national goes in
     * as the bytes of its characters in the encoding of the source; the rest is `given::give`, which
     * {@link CobolDescription#give} is.
     */
    private static void give(String name, CobolDescription.Kind kind, byte[] target, CobolDescription.Value value, String[] encoding) {
        CobolDescription.Kind.Is is = kind.is;
        boolean numeric = is == CobolDescription.Kind.Is.NUMBER || is == CobolDescription.Kind.Is.FLOATING || is == CobolDescription.Kind.Is.POINTER
                || is == CobolDescription.Kind.Is.OBJECT;
        if (value.isText() && !kind.isNational() && !numeric && !"UTF-8".equals(encoding[0]) && !CobolDescription.isAscii(value.text)) {
            byte[] bytes = textBytes(name, value.text, encoding);
            if (bytes.length > target.length) {
                throw wrong("in the description of the input, " + debug(value.text) + " is too long for " + name + ", which has " + target.length + " bytes, and it has "
                        + bytes.length + " in " + encoding[1]);
            }
            CobolDescription.giveTextBytes(name, kind, target, bytes, value.text);
            return;
        }
        CobolDescription.give(name, kind, target, value);
    }

    /**
     * `given::text_bytes`: the bytes of a text of the description which goes into the data of the program, those of
     * its characters in the encoding of the source, as a literal of the program has them. `encoding` is the decoder of
     * `Cobol.nameOf` ("" for one which it has not) and the name under which the encoding was given (`given` names it
     * so). `what` names the text: a character which the encoding has no code for, or more than one (U+7E8A is X'ED40' and
     * X'FA5C' of Shift_JIS), is refused naming it, as `cobaltite_core::util::encode_with` refuses it: first one of
     * more than one code (or U+FFFD), then one of none. The codes are those which decode to the character: U+00A5,
     * U+203E and U+2212, which the WHATWG encoder writes as X'5C', X'7E' and the code of U+FF0D, have none (T0313).
     */
    static byte[] textBytes(String what, String text, String[] encoding) {
        String decoder = encoding[0];
        if (text.chars().allMatch(c -> c < 0x80) || decoder.equals("UTF-8")) {
            return text.getBytes(StandardCharsets.UTF_8);
        }
        int[] chars = text.codePoints().toArray();
        byte[][] codes = new byte[chars.length][];
        switch (decoder) {
            case "ISO-8859-1", "US-ASCII" -> {
                int top = decoder.equals("US-ASCII") ? 0x7F : 0xFF;
                for (int i = 0; i < chars.length; i++) {
                    if (chars[i] > top) {
                        throw noCode(what, text, chars[i], encoding);
                    }
                    codes[i] = new byte[] {(byte) chars[i]};
                }
            }
            case "Shift_JIS", "EUC-JP" -> {
                Map<Integer, List<byte[]>> all = sourceCodes(decoder);
                for (int c : chars) {
                    List<byte[]> some = all.get(c);
                    if (c == 0xFFFD || some != null && some.size() > 1) {
                        throw noCode(what, text, c, encoding);
                    }
                }
                boolean gaiji = false;
                for (int i = 0; i < chars.length; i++) {
                    List<byte[]> some = all.get(chars[i]);
                    // One of three bytes (JIS X 0212) is none which the encoder writes.
                    codes[i] = some != null && some.get(0).length < 3 ? some.get(0) : null;
                    gaiji |= decoder.equals("Shift_JIS") && chars[i] >= 0xE000 && chars[i] <= 0xE757;
                }
                // Which character `encode_with` names: with a user-defined character the first without a code; else
                // the first which the encoder cannot write, and only then the first which it writes as another one.
                int named = -1;
                for (int i = 0; i < chars.length && named < 0; i++) {
                    boolean another = chars[i] == 0xA5 || chars[i] == 0x203E || chars[i] == 0x2212;
                    if (codes[i] == null && (gaiji || !another)) {
                        named = chars[i];
                    }
                }
                for (int i = 0; i < chars.length && named < 0; i++) {
                    if (codes[i] == null) {
                        named = chars[i];
                    }
                }
                if (named >= 0) {
                    throw noCode(what, text, named, encoding);
                }
            }
            default -> throw wrong("not supported in Java: the text " + debug(text) + " for " + what + " in the description of the input, as the source is read in "
                    + encoding[1] + ": Java makes the bytes of texts of the description only in UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII");
        }
        java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
        for (byte[] code : codes) {
            out.write(code, 0, code.length);
        }
        return out.toByteArray();
    }

    private static Wrong noCode(String what, String text, int c, String[] encoding) {
        return wrong("in the description of the input, not supported: " + debug(text) + " for " + what + " has " + debugChar(c) + ", for which " + encoding[1]
                + ", the encoding in which the source of the program is read, has no code, or more than one");
    }

    private static final Map<String, Map<Integer, List<byte[]>>> SOURCE_CODES = new HashMap<>();

    /**
     * Each character of Shift_JIS or EUC-JP with its codes, as `Cobol.nameOf` reads them, which `ambiguous` of
     * cobaltite-core counts: one byte, two after a byte of X'80' or more, and in EUC-JP three after X'8F' (JIS X 0212,
     * which encoding_rs decodes and never encodes: a character which has only such a code has none for {@link #textBytes}).
     */
    private static synchronized Map<Integer, List<byte[]>> sourceCodes(String decoder) {
        Map<Integer, List<byte[]>> found = SOURCE_CODES.get(decoder);
        if (found != null) {
            return found;
        }
        Map<Integer, List<byte[]>> codes = new HashMap<>();
        java.util.function.Consumer<char[]> count = chars -> {
            String text;
            try {
                text = Cobol.nameOf(new String(chars), decoder, decoder, "");
            } catch (IllegalStateException e) {
                return;
            }
            if (!text.isEmpty() && text.codePointCount(0, text.length()) == 1) {
                byte[] code = new byte[chars.length];
                for (int i = 0; i < chars.length; i++) {
                    code[i] = (byte) chars[i];
                }
                codes.computeIfAbsent(text.codePointAt(0), k -> new ArrayList<>()).add(code);
            }
        };
        for (int a = 0; a < 256; a++) {
            count.accept(new char[] {(char) a});
        }
        for (int a = 0x80; a < 256; a++) {
            for (int b = 0; b < 256; b++) {
                count.accept(new char[] {(char) a, (char) b});
            }
        }
        if (decoder.equals("EUC-JP")) {
            for (int b = 0xA1; b <= 0xFE; b++) {
                for (int c = 0xA1; c <= 0xFE; c++) {
                    count.accept(new char[] {(char) 0x8F, (char) b, (char) c});
                }
            }
        }
        SOURCE_CODES.put(decoder, codes);
        return codes;
    }

    private static void fill(Cobol.Area area, int offset, int size, char c) {
        if (size > 0) {
            area.put(offset + 1, size, String.valueOf(c).repeat(size));
        }
    }

    private static void fillUnknown(Cobol.Area area, int offset, int size, String why) {
        if (size > 0) {
            area.put(offset + 1, size, String.valueOf(Cobol.unknownChar(why)).repeat(size));
        }
    }

    /** `Session::ended_if_known`, for WHENEVER. */
    static boolean ended(Outcome outcome) {
        String why = SESSION.unknown != null ? SESSION.unknown : outcome == Outcome.WARNING && SESSION.outcome == null ? SESSION.cutByBlock != null ? SESSION.cutByBlock : SESSION.flagsNotKnown : null;
        if (why != null) {
            throw wrong("WHENEVER looks at how the last SQL statement ended, which is not known, as it is " + why);
        }
        return SESSION.ended(outcome);
    }

    /** `execute`: executes a statement. */
    static void execute(Statement program, Places places) {
        needsDescription();
        CobolDescription.Description description = CobolDescription.description();
        if (given == null) {
            given = new int[description.sql.size()];
        }
        Sql s = program.statement;
        Executing x = new Executing(new Memory(places), description, SESSION, given, program);
        // What SET OPTION set of dates and times stands in place of the directives of the source file.
        x.directives = s.openEsql;
        if (s.openEsql != null && !SESSION.runDates.set.isEmpty()) {
            OpenEsqlOptions own = SESSION.sourceDates.getOrDefault(program.source, new DateOptions()).over(s.openEsql);
            OpenEsqlOptions run = SESSION.runDates.over(s.openEsql);
            x.runDates = run.sameDates(own) ? null : run;
            s = s.copy();
            s.openEsql = own;
        }
        x.cutsAtNull = s.openEsql != null && !s.openEsql.allowNullChar;
        x.dates = s.openEsql;
        x.detectsDates = s.openEsql != null && s.openEsql.detectDate ? s.openEsql : null;
        x.refusesBytes = s.openEsql != null && !s.openEsql.picxBinary;
        x.keepsBlanks = s.oracle != null && s.oracle.picx.equals("Charf");
        x.encoding = s.encoding;
        x.oracle = s.oracle != null;
        try {
            x.inContext(s);
            x.oraca(s);
        } finally {
            SESSION.executed = true;
            if (x.seen != null) {
                record(withoutPassword(s.text), x.seen);
            }
        }
    }

    /** Writes what a statement had where cobaltite.sql.record says, one JSON array a line. */
    private static void record(String text, Seen seen) {
        String file = System.getProperty("cobaltite.sql.record");
        if (file == null) {
            return;
        }
        StringBuilder line = new StringBuilder("[").append(Json.quoted(text)).append(',').append(Json.quoted(seen.dynamic == null ? null : withoutPassword(seen.dynamic))).append(',')
                .append(Json.quoted(seen.executes == null ? null : withoutPassword(seen.executes))).append(",[");
        for (int i = 0; i < seen.values.size(); i++) {
            CobolDescription.Pair<String, String> v = seen.values.get(i);
            line.append(i == 0 ? "" : ",").append('[').append(Json.quoted(v.first)).append(',').append(Json.quoted(v.second)).append(']');
        }
        line.append("],").append(seen.code == null ? "null" : seen.code.toString()).append(',').append(seen.partial).append("]\n");
        try {
            if (recording) {
                Files.writeString(Path.of(file), line, StandardCharsets.UTF_8, StandardOpenOption.APPEND);
            } else {
                Files.writeString(Path.of(file), line, StandardCharsets.UTF_8);
                recording = true;
            }
        } catch (IOException e) {
            throw new java.io.UncheckedIOException(e);
        }
    }

    // -- the session (sql.rs) -------------------------------------------------------------------------------

    /** What `Session::last_rowids` has for a runtime context: the ROWID, or null and why it is not known. */
    record LastRowid(String rowid, String why) {
    }

    /** A prepared statement or an open cursor, by its source and name. */
    record Key(int source, String name) {
    }

    /** What `Session::prepared` keeps of a prepared statement: its text, the codes of its characters (`Sql::codes`) and why the bytes of some of them are not known (`LastStatement::not_known`). */
    record Prepared(String text, Codes codes, String notKnown) {
    }

    /** The key of a descriptor of ANSI dynamic SQL: its scope (null for GLOBAL) and its name. */
    record AnsiKey(Integer source, String name) {
    }

    /** `AnsiArea`: a descriptor of ANSI dynamic SQL, which the session keeps (Pro*COBOL Programmer's Guide 10.2, chapter 10). */
    static final class AnsiArea {
        /** WITH MAX of ALLOCATE DESCRIPTOR. */
        long most;
        /** The array size of FOR n of ALLOCATE DESCRIPTOR, if it had one. */
        Long array;
        /** COUNT */
        long count;
        List<AnsiEntry> items = new ArrayList<>();
        /** After a DESCRIBE which ended with SQL-02149: no page says what it left in the descriptor. */
        boolean unsure;
    }

    /** `AnsiData`: a copy of the values of the host variable when it was set (`values`), or the host variable itself (REF, `values` null). */
    record AnsiData(Host host, List<String> values) {
    }

    /** `AnsiNumber`: the values (`values`), or the host variable itself (REF, `ref`). */
    record AnsiNumber(List<Long> values, Host ref) {
    }

    /** `METHOD_4_INDICATOR`: the bytes of an indicator at SELDI or BNDDI of Method 4, and from one row to the next (Pro*COBOL Programmer's Guide 10.2, 5-3, 11-4, 11-8; Pro*C/C++ 19c, 15.6.19). */
    static final int METHOD_4_INDICATOR = 2;

    /** `indicated_length`: what an indicator, a 2-byte integer, shows of a value cut from `length`, -2 if it is too large (10.2, 4-19, 5-3). */
    static long indicatedLength(long length) {
        return length > Short.MAX_VALUE ? -2 : length;
    }

    /** `AnsiFetched`: what a FETCH put into an item; `isNull` for NULL. */
    record AnsiFetched(boolean isNull, CobolDescription.Value value, long indicator, Long returnedLength) {
        static final AnsiFetched NULL = new AnsiFetched(true, null, 0, null);
    }

    /** `AnsiEntry` */
    static final class AnsiEntry {
        Integer kind;
        Long length;
        Long octetLength;
        Long precision;
        Long scale;
        Long nullable;
        String name;
        String characterSet;
        Long national;
        Long internalLength;
        AnsiData data;
        AnsiNumber indicator;
        Host returnedLength;
        /** What a FETCH put there, which GET DESCRIPTOR gets: one for each row. */
        List<AnsiFetched> fetched = new ArrayList<>();

        /** `AnsiEntry::is_in_characters`: whether the value which a FETCH keeps in the item counts in characters (10.2, 10-12, 10-13). */
        boolean isInCharacters() {
            return national != null && national == 2 && data == null;
        }

        /** `AnsiEntry::elements` */
        Long elements(String item) {
            switch (item) {
                case "Data":
                    if (data == null) {
                        return null;
                    }
                    return data.values() != null ? Long.valueOf(data.values().size()) : data.host().occurs;
                case "Indicator":
                    if (indicator == null) {
                        return null;
                    }
                    return indicator.values() != null ? Long.valueOf(indicator.values().size()) : indicator.ref().occurs;
                case "ReturnedLength":
                    return returnedLength == null ? null : returnedLength.occurs;
                default:
                    return null;
            }
        }

        /** `AnsiEntry::fits`: whether what varies from row to row has `n` elements, as a statement with FOR n wants (10-7). */
        void fits(long n, String what) {
            for (String item : new String[] {"Data", "Indicator", "ReturnedLength"}) {
                Long size = elements(item);
                if (size != null && size != n) {
                    throw wrong("not supported: " + what + ", as its " + ansiItemName(item) + " has " + size + " elements, but there are " + n + ": the manual says that the sizes must be the same (Pro*COBOL Programmer's Guide 10.2, 10-7)");
                }
            }
        }
    }

    /** `ansi_put`: what a FETCH puts into the row `i` of an item, or into its only row. */
    static void ansiPut(AnsiEntry entry, AnsiFetched fetched, int i, boolean isArray) {
        if (isArray) {
            while (entry.fetched.size() <= i) {
                entry.fetched.add(AnsiFetched.NULL);
            }
            entry.fetched.set(i, fetched);
        } else {
            entry.fetched = new ArrayList<>(List.of(fetched));
        }
    }

    /** `ansi_place`: the place of the element `at` of a host variable for a number. */
    static Place ansiPlace(Host h, long at) {
        HostValue v = h.occurrence(at).value;
        return v.isItem() ? v.item : v.length;
    }

    static CobolDescription.Value ansiNumber(long n) {
        return CobolDescription.Value.number(BigDecimal.valueOf(n));
    }

    static Wrong ansiNotSet(String what) {
        return wrong("not supported: " + what + ", which is not set");
    }

    /** `ansi_item_name`: the name of an item of a descriptor, as the manual writes it. */
    static String ansiItemName(String item) {
        return switch (item) {
            case "Type" -> "TYPE";
            case "Length" -> "LENGTH";
            case "OctetLength" -> "OCTET_LENGTH";
            case "ReturnedLength" -> "RETURNED_LENGTH";
            case "ReturnedOctetLength" -> "RETURNED_OCTET_LENGTH";
            case "Precision" -> "PRECISION";
            case "Scale" -> "SCALE";
            case "Nullable" -> "NULLABLE";
            case "Indicator" -> "INDICATOR";
            case "Data" -> "DATA";
            case "Name" -> "NAME";
            case "CharacterSetName" -> "CHARACTER_SET_NAME";
            case "NationalCharacter" -> "NATIONAL_CHARACTER";
            case "InternalLength" -> "INTERNAL_LENGTH";
            default -> throw new IllegalStateException(item);
        };
    }

    /** `Session`: what the statements of all programs have left behind. */
    static final class Session {
        HashMap<Key, Prepared> prepared = new HashMap<>();
        /** `Session::prepared_at` and `freed`: the database of AT (null for the default one) of each prepared statement, and those which RELEASE freed (`frees`). */
        HashMap<Key, String> preparedAt = new HashMap<>();
        HashSet<Key> freed = new HashSet<>();
        /** `Session::unparsed` and `defined`: the statements whose last PREPARE ended with an error, and those whose PREPARE executed a data definition statement, with whether an EXECUTE followed (`notParsed`). */
        HashSet<Key> unparsed = new HashSet<>();
        HashMap<Key, Defined> defined = new HashMap<>();
        HashMap<Key, Ended> ended = new HashMap<>();
        /** `Session::released`: the prepared statements which were executed with RELEASE_CURSOR=YES after their PREPARE. */
        HashSet<Key> released = new HashSet<>();
        HashMap<Key, Open> open = new HashMap<>();
        /** `Session::source_dates` and `run_dates`: what SET OPTION set of dates and times in each source file, and last in any of them. */
        final HashMap<Integer, DateOptions> sourceDates = new HashMap<>();
        final DateOptions runDates = new DateOptions();
        /** `Session::closed`: the cursors which CLOSE closed and which were not opened again, with the database of AT of each (null for the default one). */
        HashMap<Key, String> closed = new HashMap<>();
        /** The descriptors of ANSI dynamic SQL of Pro*COBOL, by their scope (null for GLOBAL) and name. */
        HashMap<AnsiKey, AnsiArea> descriptors = new HashMap<>();
        Outcome outcome;
        String unknown;
        /** `Session::cut_by_block`: why it is not known whether the last statement ended with a warning. */
        String cutByBlock;
        /** `Session::flags_not_known`: why it is not known which flags of SQLWARN the last statement of Pro*COBOL set, the point USQ115 ({@code flagsInDoubt}). */
        String flagsNotKnown;
        final HashMap<Long, String> handles = new HashMap<>();
        final HashMap<Long, Locator> locators = new HashMap<>();
        /** `Session::files_opened`, `files_unknown`, `files_released`: by `Executing.fileSession`. */
        final HashSet<String> filesOpened = new HashSet<>();
        final HashSet<String> filesUnknown = new HashSet<>();
        final HashSet<String> filesReleased = new HashSet<>();
        final List<Lob> lobs = new ArrayList<>();
        /** A ROWID: null for one which is not initialized. */
        final HashMap<Long, String> rowids = new HashMap<>();
        /** `Session::last_rowids`: by the handle of the runtime context, 0 for the default one. */
        final HashMap<Long, LastRowid> lastRowids = new HashMap<>();
        final HashMap<Long, Open> variables = new HashMap<>();
        /** With a database: the ROWID of the row which each cursor of CURRENT OF fetched last, in the runtime context which is used. */
        HashMap<Key, String> currentRows = new HashMap<>();
        /** `Session::ahead_doubt`: with a database, why it is not known how many rows the OPEN of a cursor fetches ahead (USQ121), in the runtime context which is used. */
        HashMap<Key, String> aheadDoubt = new HashMap<>();
        /** `Session::ahead_failed`: how the OPEN of a cursor ({@code cursorName}) ended which fetched rows ahead and is not open for it. */
        final HashMap<String, String> aheadFailed = new HashMap<>();
        /** The database of [database], once a statement is for it. */
        CobolDatabase.Database database;
        /** `Session::transactions`: how many transactions have ended, by their session (`Executing.fileSession`). */
        final HashMap<String, Long> transactions = new HashMap<>();
        /** `Session::locks_maybe`: the databases whose transaction ran a statement which may have locked rows (T0508). */
        final HashSet<String> locksMaybe = new HashSet<>(); // by `Executing.fileSession`
        /** `Session::autocommit`: what SET AUTOCOMMIT set last, by the database (null for the default one). */
        final HashMap<String, Boolean> autocommit = new HashMap<>();
        /** `Session::begun`: the databases where BEGIN TRANSACTION started a transaction in autocommit mode. */
        final java.util.HashSet<String> begun = new java.util.HashSet<>();
        /** `Session::connection`: the current connection of OpenESQL (null for the one without a name), if it is known. */
        String connection;
        boolean connectionKnown = true;
        /** `Session::connections`: OpenESQL, the connections which are left. */
        Connections connections = new Connections();
        long lastHandle;
        final HashMap<Long, Contexted> contexts = new HashMap<>();
        boolean threads;
        String lastMessage;
        String lastStatement;
        /** `LastStatement::codes` and `not_known` of sql.rs. */
        Codes lastStatementCodes = new Codes();
        String lastStatementNotKnown;
        int lastStatementCode;
        boolean executed;

        /**
         * `Session::rowid_get`: CALL "SQLROWIDGET" USING context rowid puts into `rowid` the ROWID of the last row inserted,
         * updated or selected in the runtime context `context` (0, no handle, is the default one in `lastRowids`); both "must be declared and
         * allocated before the call" (Pro*COBOL Programmer's Guide 10.2, 4-27).
         */
        void rowidGet(long context, long rowid) {
            String page = "Pro*COBOL Programmer's Guide 10.2, 4-27";
            if (!"Context".equals(handles.get(context))) {
                throw wrong("not supported: CALL \"SQLROWIDGET\" with a runtime context which is not allocated: the manual says that it has to be, but not what happens then (" + page + ")");
            }
            if (!"Rowid".equals(handles.get(rowid))) {
                throw wrong("not supported: CALL \"SQLROWIDGET\" with a universal ROWID which is not allocated: the manual says that it has to be, but not what happens then (" + page + ")");
            }
            LastRowid last = lastRowids.get(context);
            if (last == null) {
                throw wrong("not supported: CALL \"SQLROWIDGET\" before any row was inserted, updated or selected in the runtime context: the manual does not say what it gives then (" + page + ")");
            }
            if (last.rowid() == null) {
                throw wrong("not supported: CALL \"SQLROWIDGET\" after " + last.why() + ": the manual does not say which ROWID it gives then (" + page + ")");
            }
            rowids.put(rowid, last.rowid());
        }

        /** `Session::swap_context` */
        void swapContext(Contexted other) {
            HashMap<Key, Prepared> p = prepared;
            prepared = other.prepared;
            other.prepared = p;
            HashMap<Key, String> pa = preparedAt;
            preparedAt = other.preparedAt;
            other.preparedAt = pa;
            HashSet<Key> fr = freed;
            freed = other.freed;
            other.freed = fr;
            HashSet<Key> re = released;
            released = other.released;
            other.released = re;
            HashSet<Key> un = unparsed;
            unparsed = other.unparsed;
            other.unparsed = un;
            HashMap<Key, Defined> de = defined;
            defined = other.defined;
            other.defined = de;
            HashMap<Key, Ended> en = ended;
            ended = other.ended;
            other.ended = en;
            HashMap<Key, Open> o = open;
            open = other.open;
            other.open = o;
            HashMap<Key, String> cl = closed;
            closed = other.closed;
            other.closed = cl;
            HashMap<AnsiKey, AnsiArea> d = descriptors;
            descriptors = other.descriptors;
            other.descriptors = d;
            HashMap<Key, String> cr = currentRows;
            currentRows = other.currentRows;
            other.currentRows = cr;
            HashMap<Key, String> ah = aheadDoubt;
            aheadDoubt = other.aheadDoubt;
            other.aheadDoubt = ah;
        }

        /** `Session::closes_cursors` */
        void closesCursors(String by, boolean all, OracleOptions oracle, OpenEsqlOptions openEsql, boolean forOne, String database) {
            // OpenESQL: AT names the connection, which may be the current one as well (COMMIT, vky1742952484548 of Visual COBOL 12.0).
            String here = openEsql == null ? null : connectionAt(database);
            for (Open open : this.open.values()) {
                boolean closes;
                // Only CLOSE_ON_COMMIT closes it, and the pages disagree whether that is YES (USQ080).
                boolean unsettled = false;
                if (oracle == null && openEsql != null) {
                    OpenEsqlOptions o = openEsql;
                    boolean byOption = o.unoptimized ? false : all ? o.closeOnRollback : o.closeOnCommit && !open.holds;
                    closes = byOption || o.ansi92Entry && !open.holds;
                } else if (oracle == null) {
                    closes = all || !open.holds;
                } else {
                    boolean certain = open.forUpdate || all && open.holds && oracle.cwhSql99;
                    unsettled = !certain && oracle.closeOnCommitOpen && Executing.closedByOptions(by);
                    closes = certain || oracle.closeOnCommit && (all || !open.holds);
                }
                boolean isThere = openEsql != null ? mayBe(here, open.connection) : !forOne || java.util.Objects.equals(database, open.database);
                if (closes && isThere) {
                    open.closed |= openEsql != null && here != KNOWN_NOT && java.util.Objects.equals(here, open.connection);
                    // Pro*COBOL: a statement which closes it as the options have it replaces one which only may have closed it
                    // (REQUEST BEGIN or END), and one which closes it for certain one of which the pages disagree, as
                    // `closes_cursors` of sql.rs does (T0559, T0575).
                    boolean replaces = oracle != null && Executing.closedByOptions(by) && open.endedBy != null && !open.endedBy.equals(Executing.RELEASED)
                            && (!Executing.closedByOptions(open.endedBy) || open.unsettled && !unsettled);
                    if (open.endedBy == null || replaces) {
                        open.endedBy = by;
                        open.unsettled = unsettled;
                    }
                }
            }
            for (Open open : variables.values()) {
                if (!forOne || java.util.Objects.equals(database, open.database)) {
                    if (open.endedBy == null) {
                        open.endedBy = by;
                    }
                }
            }
        }

        /**
         * After a statement of Pro*COBOL which {@code isKnown} to have ended the transaction at {@code database}, or may have: for the cursors
         * FOR UPDATE with SCROLL ({@code scrolledAfterEnd}). The database is asked for the others.
         */
        void scrolledMayHaveEnded(String database, String by, boolean isKnown) {
            for (Open open : this.open.values()) {
                if (open.forUpdate && open.scrolls && open.endedBy == null && java.util.Objects.equals(database, open.database)) {
                    if (isKnown) {
                        open.endedInBlock = true;
                    } else if (open.mayHaveEnded == null) {
                        open.mayHaveEnded = by;
                    }
                }
            }
        }

        /** `Session::connection_at`: the connection of a statement with this AT (null: without), or the current one; KNOWN_NOT when it is not known. */
        String connectionAt(String at) {
            if (at != null) {
                String name = connectionName(at);
                return name.equals("DEFAULT") ? null : name;
            }
            return connections.currentGone ? KNOWN_NOT : connections.current;
        }

        /** `Session::connection_ends`: `name` is KNOWN_NOT when it is not known which one ends. */
        void connectionEnds(String name, String by) {
            for (Open open : this.open.values()) {
                if (mayBe(name, open.connection)) {
                    open.endedBy = by;
                    open.closed |= name != KNOWN_NOT && java.util.Objects.equals(name, open.connection);
                }
            }
            if (mayBe(name, connectionAt(null))) {
                connections.currentGone = true;
            }
            for (Map.Entry<Key, String> e : connections.prepared.entrySet()) {
                if (mayBe(name, e.getValue())) {
                    connections.unprepared.put(e.getKey(), by);
                }
            }
            if (name == KNOWN_NOT) {
                connections.others = true;
            } else {
                connections.names.remove(name);
                connections.gone.add(name);
            }
            if (connections.names.isEmpty() && !connections.others) {
                noConnectionLeft();
            }
        }

        /** `Session::no_connection_left` */
        void noConnectionLeft() {
            Connections old = connections;
            connections = new Connections();
            connections.none = true;
            connections.prepared.putAll(old.prepared);
            connections.unprepared.putAll(old.unprepared);
        }

        /** `Session::ended` */
        boolean ended(Outcome outcome) {
            return this.outcome == outcome;
        }
    }

    /** `Contexted`: what a runtime context of Pro*COBOL has of a session. */
    static final class Contexted {
        HashMap<Key, Prepared> prepared = new HashMap<>();
        HashMap<Key, String> preparedAt = new HashMap<>();
        HashSet<Key> freed = new HashSet<>();
        HashSet<Key> unparsed = new HashSet<>();
        HashMap<Key, Defined> defined = new HashMap<>();
        HashMap<Key, Ended> ended = new HashMap<>();
        /** `Session::released`: the prepared statements which were executed with RELEASE_CURSOR=YES after their PREPARE. */
        HashSet<Key> released = new HashSet<>();
        HashMap<Key, Open> open = new HashMap<>();
        HashMap<Key, String> closed = new HashMap<>();
        HashMap<AnsiKey, AnsiArea> descriptors = new HashMap<>();
        HashMap<Key, String> currentRows = new HashMap<>();
        HashMap<Key, String> aheadDoubt = new HashMap<>();
    }

    /** `Open`: a cursor which is open. */
    static final class Open {
        String text;
        /** `Open::releases`: opened with RELEASE_CURSOR=YES, so CLOSE releases its prepared statement. */
        boolean releases;
        /** `Open::statement`: the name of its prepared statement, null for none. */
        String statement;
        List<List<CobolDescription.Cell>> rows;
        List<At> at;
        long size;
        int fetched;
        boolean holds;
        boolean forUpdate;
        String endedBy;
        /** Of a cursor FOR UPDATE with SCROLL: the statement after which only the database knows whether its transaction goes on ({@code scrolledAfterEnd}). */
        String mayHaveEnded;
        /** And whether a block ended it, whose text shows that. */
        boolean endedInBlock;
        /** Declared with SCROLL. */
        boolean scrolls;
        /** `Open::closed`: OpenESQL, {@code endedBy} closed it for certain. */
        boolean closed;
        /** `Open::unsettled`: whether {@code endedBy} closed it is the point USQ080 ({@code commitSettled}). */
        boolean unsettled;
        /** `Open::stopped`: its last FETCH ended at a row whose number the host variable cannot hold ({@code afterAStop}). */
        boolean stopped;
        ArrayDeque<List<List<CobolDescription.Cell>>> resultSets = new ArrayDeque<>();
        String database;
        /** `Open::connection`: OpenESQL, its connection, or KNOWN_NOT. */
        String connection = KNOWN_NOT;
        /** `Open::nationals`: of a cursor variable with a database, the host variables of its first FETCH which are PIC N; null before it. */
        List<Boolean> nationals;
        /** And those of its first FETCH which are of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW, whose RAW columns it defined as bytes. */
        List<Boolean> raws;
        /** `Open::executed`: its statement is no query, which OPEN executed ({@code executedByOpen}). */
        boolean executed;
        /** `Open::stale`: its statement was prepared again after the OPEN, so its rows are not those of the cursor any more ({@code notClosed}). */
        boolean stale;
    }

    /** `Defined`: what followed the PREPARE which executed a data definition statement ({@code notParsed}). */
    private static final class Defined {
        boolean executed;
    }

    /** `Ended`: what ended a transaction at the connection of a prepared statement after its PREPARE, and whether a program with MODE=ANSI did it. */
    private record Ended(String by, boolean ansi) {
    }

    /** `At`: the rows which a cursor is on, from 1 on. */
    record At(long first, long last) {
        static At row(long n) {
            return new At(n, n);
        }
    }

    /** `Start`: FetchFrom with the numbers. */
    record Start(String kind, long n) {
    }

    enum Found {
        ALL,
        NOT_ALL,
        NOT_ALL_BEFORE
    }

    /** What `fetched` gives. */
    record Fetched(At rows, Found found, List<At> to) {
    }

    /** `fetched`: what a FETCH gets, and where the cursor is then; throws the text of why it is not supported. */
    static Fetched fetched(At at, Start start, Long size, long total) throws CobolDescription.Why {
        At before = At.row(0);
        At after = At.row(total + 1);
        boolean isOff = at.first() < 1 || at.first() > total;
        long n = size == null ? 1 : size;
        long from;
        switch (start.kind()) {
            case "Before" -> {
                return new Fetched(new At(1, 0), Found.ALL, List.of(before));
            }
            case "After" -> {
                return new Fetched(new At(1, 0), Found.ALL, List.of(after));
            }
            case "Next" -> {
                long last = size != null ? at.last() : at.first();
                if (last >= total) {
                    return none(List.of(at, after));
                }
                from = last + 1;
            }
            case "Prior" -> {
                if (at.first() <= 1) {
                    return none(List.of(at, before));
                }
                long first = at.first() - n;
                At rows = new At(Math.max(first, 1), at.first() - 1);
                return new Fetched(rows, first < 1 ? Found.NOT_ALL_BEFORE : Found.ALL, List.of(rows));
            }
            case "First", "Last" -> {
                if (total == 0) {
                    return none(List.of(at, before, after));
                }
                if (start.kind().equals("First")) {
                    from = 1;
                } else {
                    long first = total + 1 - n;
                    At rows = new At(Math.max(first, 1), total);
                    return new Fetched(rows, first < 1 ? Found.NOT_ALL : Found.ALL, List.of(rows));
                }
            }
            case "Current" -> {
                if (isOff) {
                    return none(List.of(at));
                }
                from = at.first();
            }
            case "Absolute" -> {
                long k = start.n();
                if (k == 0 && size != null) {
                    throw new CobolDescription.Why("a rowset cannot start at row 0");
                }
                if (k >= 0) {
                    from = k;
                } else if (size != null && total + 1 + k < 1) {
                    throw new CobolDescription.Why("a rowset cannot start before the first row");
                } else {
                    from = total + 1 + k;
                }
            }
            default -> {
                long k = start.n();
                if (k == 0 && isOff) {
                    return none(List.of(at));
                }
                if (isOff && (at.first() < 1) == (k < 0)) {
                    return none(List.of(at));
                }
                from = at.first() + k;
            }
        }
        if (from < 1) {
            return none(List.of(before));
        }
        if (from > total) {
            return none(List.of(after));
        }
        long last = from + n - 1;
        At rows = new At(from, Math.min(last, total));
        return new Fetched(rows, last > total ? Found.NOT_ALL : Found.ALL, List.of(rows));
    }

    private static Fetched none(List<At> to) {
        return new Fetched(new At(1, 0), Found.NOT_ALL, to);
    }

    /** `Result2`: the rows which are put into host variables, and how the statement ended. */
    static final class Result2 {
        List<List<CobolDescription.Cell>> rows = new ArrayList<>();
        CobolDescription.Ending ending = new CobolDescription.Ending();
        Integer count;
        boolean hasTotal;
        Long total;
        String totalWhy;
        List<CobolDescription.Column> columns;
        boolean isOther;
    }

    /**
     * `block_ends_transaction`: whether the words of a block of PL/SQL show that it ends the transaction: COMMIT or ROLLBACK, but not FORCE or
     * TO a savepoint, or a text after EXECUTE IMMEDIATE which does it or defines data. An autonomous part does not count (`autonomousParts`).
     */
    static boolean blockEndsTransaction(List<String> words) {
        int from = !words.isEmpty() && words.get(0).equals("EXECUTE") ? 1 : 0;
        if (words.size() <= from || !words.get(from).equals("BEGIN") && !words.get(from).equals("DECLARE")) {
            return false;
        }
        List<int[]> autonomous = autonomousParts(words, from);
        for (int i = from; i < words.size(); i++) {
            int at = i;
            if (autonomous.stream().anyMatch(part -> part[0] <= at && at < part[1])) {
                continue;
            }
            String word = words.get(i);
            String before = i == 0 ? "" : words.get(i - 1);
            if ((word.equals("COMMIT") || word.equals("ROLLBACK")) && !before.equals(".") && !before.equals(":")) {
                boolean ends = true;
                for (int j = i; j < words.size() && !words.get(j).equals(";"); j++) {
                    ends &= !words.get(j).equals("FORCE") && !words.get(j).equals("TO");
                }
                if (ends) {
                    return true;
                }
            } else if (word.equals("IMMEDIATE") && i > from && before.equals("EXECUTE") && i + 1 < words.size() && words.get(i + 1).startsWith("'")) {
                String literal = words.get(i + 1);
                int end = literal.length();
                while (end > 1 && literal.charAt(end - 1) == '\'') {
                    end--;
                }
                List<String> text = CobolDescription.words(literal.substring(1, end));
                String first = text.isEmpty() ? "" : text.get(0);
                if (definition(text) != null || blockEndsTransaction(text)
                        || (first.equals("COMMIT") || first.equals("ROLLBACK")) && !text.contains("SAVEPOINT") && !text.contains("TO") && !text.contains("FORCE")) {
                    return true;
                }
            }
        }
        return false;
    }

    /** A unit of `autonomous_parts`: a block or a subprogram, where it starts, and how many BEGIN, IF, CASE and LOOP are open; 0 in the declarations. */
    private static final class PlsqlUnit {
        final int start;
        boolean autonomous;
        int depth;

        PlsqlUnit(int start, int depth) {
            this.start = start;
            this.depth = depth;
        }
    }

    /**
     * `autonomous_parts`: the parts of a block of PL/SQL, from their first word to behind their last, which have PRAGMA
     * AUTONOMOUS_TRANSACTION: the block itself, or a subprogram which is declared in it. Their COMMIT and ROLLBACK end only their own
     * transaction (PL/SQL Language Reference 19, chapter 6, Example 6-45).
     */
    static List<int[]> autonomousParts(List<String> words, int from) {
        java.util.function.IntFunction<String> word = n -> n < words.size() ? words.get(n) : "";
        List<int[]> parts = new ArrayList<>();
        java.util.ArrayDeque<PlsqlUnit> units = new java.util.ArrayDeque<>();
        for (int i = from; i < words.size(); i++) {
            String w = words.get(i);
            String before = i > from ? words.get(i - 1) : "";
            boolean isName = before.equals(".") || before.equals(":");
            boolean starts = i == from || List.of(";", "DECLARE", "IS", "AS", "BEGIN", "THEN", "ELSE", "LOOP", ">").contains(before);
            PlsqlUnit unit = units.peekLast();
            if (w.equals("DECLARE") && starts) {
                units.addLast(new PlsqlUnit(i, 0));
            } else if (unit == null) {
                if (w.equals("BEGIN")) {
                    units.addLast(new PlsqlUnit(i, 1));
                }
            } else if (unit.depth == 0) {
                if (!starts) {
                    continue;
                }
                if (w.equals("BEGIN")) {
                    unit.depth = 1;
                } else if (w.equals("PRAGMA")) {
                    unit.autonomous |= word.apply(i + 1).equals("AUTONOMOUS_TRANSACTION");
                } else if (w.equals("PROCEDURE") || w.equals("FUNCTION")) {
                    // Its heading, up to IS or AS outside of parentheses; one which ends before has its body later.
                    int end = i;
                    int open = 0;
                    while (end < words.size() && !(open == 0 && List.of("IS", "AS", ";").contains(words.get(end)))) {
                        if (words.get(end).equals("(")) {
                            open++;
                        } else if (words.get(end).equals(")")) {
                            open = Math.max(0, open - 1);
                        }
                        end++;
                    }
                    if (List.of("IS", "AS").contains(word.apply(end))) {
                        units.addLast(new PlsqlUnit(i, 0));
                    }
                    i = end;
                }
            } else if (!isName && List.of("BEGIN", "IF", "CASE", "LOOP").contains(w)) {
                unit.depth++;
            } else if (!isName && w.equals("END")) {
                if (List.of("IF", "CASE", "LOOP").contains(word.apply(i + 1))) {
                    i++;
                }
                unit.depth--;
                if (unit.depth == 0) {
                    if (unit.autonomous) {
                        parts.add(new int[] {unit.start, i + 1});
                    }
                    units.removeLast();
                }
            }
        }
        return parts;
    }

    /** `is_plsql_block`: whether a text of dynamic SQL is a block of PL/SQL. */
    static boolean isPlsqlBlock(String text) {
        List<String> words = CobolDescription.words(text);
        String first = words.isEmpty() ? null : words.get(0);
        if ("BEGIN".equals(first) || "DECLARE".equals(first)) {
            return true;
        }
        if ("EXECUTE".equals(first)) {
            String second = words.size() > 1 ? words.get(1) : null;
            return "BEGIN".equals(second) || "DECLARE".equals(second);
        }
        return false;
    }

    /** `is_stored_ddl`: whether a text is CREATE or DROP of a stored PROCEDURE, FUNCTION or PACKAGE, which the interpreter of PL/SQL keeps of its session. */
    static boolean isStoredDdl(String text) {
        List<String> w = CobolDescription.words(text);
        String first = w.isEmpty() ? null : w.get(0);
        if ("CREATE".equals(first)) {
            int i = 1;
            if (w.size() > i + 1 && "OR".equals(w.get(i)) && "REPLACE".equals(w.get(i + 1))) {
                i += 2;
            }
            if (w.size() > i && ("EDITIONABLE".equals(w.get(i)) || "NONEDITIONABLE".equals(w.get(i)))) {
                i += 1;
            }
            String k = w.size() > i ? w.get(i) : null;
            return "PROCEDURE".equals(k) || "FUNCTION".equals(k) || "PACKAGE".equals(k);
        }
        if ("DROP".equals(first)) {
            int i = 1;
            if (w.size() > i && "PUBLIC".equals(w.get(i))) {
                i += 1;
            }
            String k = w.size() > i ? w.get(i) : null;
            return "PROCEDURE".equals(k) || "FUNCTION".equals(k) || "PACKAGE".equals(k);
        }
        return false;
    }

    /**
     * `without_decimals`: a NUMBER without the digits after the point for which a numeric host variable has no room (Pro*COBOL Programmer's
     * Guide 10.2, 4-5; for DISPLAY design/probes/procobol-sqlca/oci-4.txt): cut, or for an item of `roundsDecimals` rounded, where a number
     * below one unit of the last place becomes 0, but from 0.9995 units 1 (oci-13.txt).
     */
    static BigDecimal withoutDecimals(BigDecimal n, CobolDescription.NumberKind k) {
        if (k.scale < 0 || n.scale() <= k.scale) {
            return n;
        }
        if (!roundsDecimals(k)) {
            return n.setScale(k.scale, java.math.RoundingMode.DOWN);
        }
        BigDecimal rounded = n.setScale(k.scale, java.math.RoundingMode.HALF_UP);
        boolean isUnit = rounded.unscaledValue().abs().equals(BigInteger.ONE);
        // It takes three digits after the unit, and rounds there.
        if (isUnit && n.setScale(k.scale + 3, java.math.RoundingMode.HALF_UP).unscaledValue().abs().compareTo(BigInteger.valueOf(1000)) < 0) {
            return BigDecimal.valueOf(0, k.scale);
        }
        return rounded;
    }

    /**
     * `rounds_decimals`: whether the client of Oracle rounds a NUMBER for an item of this kind, and does not cut it: a DISPLAY item but for one
     * with its sign before the digits (Table 4-6 of the Pro*COBOL Programmer's Guide 10.2, 4-12; design/probes/procobol-sqlca/oci-13.txt).
     */
    static boolean roundsDecimals(CobolDescription.NumberKind k) {
        return k.repr.equals("Zoned") && !(k.signed && k.place.equals("Leading"));
    }

    /** `is_number_type` */
    static boolean isNumberType(ExternalType kind) {
        return switch (kind) {
            case INTEGER, UNSIGNED, DECIMAL, DISPLAY, DISPLAY_TRAILING, OVERPUNCH_LEADING, OVERPUNCH_TRAILING, UNSIGNED_DISPLAY -> true;
            default -> false;
        };
    }

    /** `long_not_yet`: why a NUMBER of 39 or 40 digits does not go into a host variable of this kind yet, or null. */
    static String longNotYet(CobolDescription.Kind kind, External external) {
        // The binary one is made from the first 9 of its digits of base 100 (`Cobol.asOracle`).
        if (kind.isHexadecimal() && (external == null || external.kind == ExternalType.FLOAT)) {
            return "which is hexadecimal floating point and is made from all its digits (Pro*COBOL Programmer's Guide 10.2, 4-5)";
        }
        if (external != null && (external.kind == ExternalType.NUMBER || external.kind == ExternalType.VARNUM)) {
            return "which is " + external.kind.written + " and gets its digits of base 100 (Pro*COBOL Programmer's Guide 8.0.5, 4-13, 4-19)";
        }
        if (external == null ? kind.isText() : external.kind.isText()) {
            return "which gets it as characters (Pro*COBOL Programmer's Guide 10.2, 4-8)";
        }
        return null;
    }

    /** `number_as_characters` */
    static String numberAsCharacters(BigDecimal n, int room) throws CobolDescription.Why {
        String text = CobolDescription.written(n);
        if (text.contains(".")) {
            int end = text.length();
            while (end > 0 && text.charAt(end - 1) == '0') {
                end--;
            }
            while (end > 0 && text.charAt(end - 1) == '.') {
                end--;
            }
            text = text.substring(0, end);
        }
        int sign = n.signum() < 0 ? 1 : 0;
        String magnitude = text.substring(sign);
        if (magnitude.startsWith("0.")) {
            magnitude = magnitude.substring(1);
            text = (sign == 1 ? "-" : "") + magnitude;
        }
        if (text.length() <= room) {
            return text;
        }
        int whole = magnitude.split("\\.", -1)[0].length();
        if (whole + sign <= room) {
            throw new CobolDescription.Why("the guides tell that the length decides the precision, but not whether the digits after the point which do not fit are rounded or cut");
        }
        int exponent = whole - 1;
        if (exponent > 99) {
            throw new CobolDescription.Why("the guides do not show an exponent of three digits");
        }
        int after = room - (sign + 5);
        if (room < sign + 5 || after < 1) {
            throw new CobolDescription.Why("it is too short even for the form of the example, d.dEdd, and the guides do not show a shorter one");
        }
        StringBuilder digits = new StringBuilder();
        for (char c : magnitude.toCharArray()) {
            if (c >= '0' && c <= '9') {
                digits.append(c);
            }
        }
        if (digits.length() > 1 + after && digits.charAt(1 + after) >= '5') {
            throw new CobolDescription.Why("the guides do not show whether the digits left out are rounded or cut");
        }
        StringBuilder mantissa = new StringBuilder(digits.substring(Math.min(1, digits.length()), Math.min(1 + after, digits.length())));
        while (mantissa.length() < after) {
            mantissa.append('0');
        }
        return (sign == 1 ? "-" : "") + digits.charAt(0) + "." + mantissa + "E" + String.format(Locale.ROOT, "%02d", exponent);
    }

    /** `oracle_number_bytes`: a number in the internal format of Oracle. */
    static byte[] oracleNumberBytes(BigDecimal n) throws CobolDescription.Why {
        if (n.signum() == 0) {
            return new byte[] {(byte) 128};
        }
        String magnitude = n.unscaledValue().abs().toString();
        long point = magnitude.length() - (long) n.scale();
        StringBuilder digits = new StringBuilder(magnitude);
        if (Math.floorMod(point, 2) == 1) {
            digits.insert(0, '0');
            point += 1;
        }
        if (digits.length() % 2 == 1) {
            digits.append('0');
        }
        List<Integer> pairs = new ArrayList<>();
        for (int i = 0; i < digits.length(); i += 2) {
            pairs.add((digits.charAt(i) - '0') * 10 + digits.charAt(i + 1) - '0');
        }
        long exponent = Math.floorDiv(point, 2) - 1;
        if (point / 2 != Math.floorDiv(point, 2)) {
            exponent = point / 2 - 1;
        }
        while (!pairs.isEmpty() && pairs.get(0) == 0) {
            pairs.remove(0);
            exponent -= 1;
        }
        while (!pairs.isEmpty() && pairs.get(pairs.size() - 1) == 0) {
            pairs.remove(pairs.size() - 1);
        }
        if (pairs.size() > 20) {
            throw new CobolDescription.Why(CobolDescription.written(n) + " has more digits than the 20 base-100 digits of a NUMBER of Oracle");
        }
        if (exponent < -65 || exponent > 62) {
            throw new CobolDescription.Why(CobolDescription.written(n) + " is out of the range of a NUMBER of Oracle");
        }
        java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
        if (n.signum() < 0) {
            out.write((int) (62 - exponent));
            for (int d : pairs) {
                out.write(101 - d);
            }
            if (pairs.size() < 20) {
                out.write(102);
            }
        } else {
            out.write((int) (193 + exponent));
            for (int d : pairs) {
                out.write(d + 1);
            }
        }
        return out.toByteArray();
    }

    private static String shown(byte[] bytes) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < bytes.length; i++) {
            out.append(i == 0 ? "" : ", ").append(bytes[i] & 0xFF);
        }
        return out.toString();
    }

    /** `oracle_number_of`: the number of the bytes of the internal format of Oracle. */
    static BigDecimal oracleNumberOf(byte[] bytes) throws CobolDescription.Why {
        if (bytes.length == 0) {
            throw new CobolDescription.Why("there are no bytes of a NUMBER of Oracle");
        }
        int first = bytes[0] & 0xFF;
        if (first == 128) {
            return BigDecimal.ZERO;
        }
        boolean negative = (first & 0x80) == 0;
        List<Integer> digits = new ArrayList<>();
        long exponent;
        String bad = "the bytes " + shown(bytes) + " are not a NUMBER of Oracle";
        if (negative) {
            int end = bytes.length;
            for (int i = 1; i < bytes.length; i++) {
                if ((bytes[i] & 0xFF) == 102) {
                    end = i;
                    break;
                }
            }
            for (int i = 1; i < end; i++) {
                int b = bytes[i] & 0xFF;
                if (b < 2 || b > 101) {
                    throw new CobolDescription.Why(bad);
                }
                digits.add(101 - b);
            }
            exponent = 62 - first;
        } else {
            for (int i = 1; i < bytes.length; i++) {
                int b = bytes[i] & 0xFF;
                if (b < 1 || b > 100) {
                    throw new CobolDescription.Why(bad);
                }
                digits.add(b - 1);
            }
            exponent = first - 193;
        }
        if (digits.isEmpty() || digits.size() > 20) {
            throw new CobolDescription.Why(bad);
        }
        BigInteger value = BigInteger.ZERO;
        for (int d : digits) {
            value = value.multiply(BigInteger.valueOf(100)).add(BigInteger.valueOf(d));
        }
        long scale = 2 * (digits.size() - 1 - exponent);
        while (scale < 0) {
            value = value.multiply(BigInteger.TEN);
            scale += 1;
        }
        if (value.bitLength() >= 127) {
            throw new CobolDescription.Why("the NUMBER of Oracle of the bytes " + shown(bytes) + " is too large");
        }
        BigInteger v = negative ? value.negate() : value;
        int s = (int) scale;
        while (s > 0 && v.mod(BigInteger.TEN).signum() == 0) {
            v = v.divide(BigInteger.TEN);
            s -= 1;
        }
        return new BigDecimal(v, s);
    }

    /** `oracle_date_bytes`: a date in the 7 bytes of the DATE of Oracle. */
    static byte[] oracleDateBytes(String text) throws CobolDescription.Why {
        String bad = debug(text) + " is not a date, which is YYYY-MM-DD or YYYY-MM-DD HH:MI:SS";
        String t = trim(text);
        int space = t.indexOf(' ');
        String date = space < 0 ? t : t.substring(0, space);
        String time = space < 0 ? "00:00:00" : t.substring(space + 1);
        boolean negative = date.startsWith("-");
        if (negative) {
            date = date.substring(1);
        }
        long[] d = numbers(date, 3);
        long[] h = numbers(trim(time), 3);
        if (d == null || h == null) {
            throw new CobolDescription.Why(bad);
        }
        long year = negative ? -d[0] : d[0];
        boolean fits = year >= -4712 && year <= 9999 && year != 0 && d[1] >= 1 && d[1] <= 12 && d[2] >= 1 && d[2] <= 31;
        if (!fits || h[0] < 0 || h[0] >= 24 || h[1] < 0 || h[1] >= 60 || h[2] < 0 || h[2] >= 60) {
            throw new CobolDescription.Why(bad);
        }
        long century;
        long y;
        if (year < 0) {
            century = 100 - Math.abs(year) / 100;
            y = 100 - Math.abs(year) % 100;
        } else {
            century = 100 + year / 100;
            y = 100 + year % 100;
        }
        return new byte[] {(byte) century, (byte) y, (byte) d[1], (byte) d[2], (byte) (h[0] + 1), (byte) (h[1] + 1), (byte) (h[2] + 1)};
    }

    private static long[] numbers(String t, int n) {
        String[] parts = t.split("[-:]", -1);
        if (parts.length != n) {
            return null;
        }
        long[] out = new long[n];
        for (int i = 0; i < n; i++) {
            try {
                String p = parts[i].startsWith("+") ? parts[i].substring(1) : parts[i];
                if (p.isEmpty() || !p.chars().allMatch(c -> c >= '0' && c <= '9')) {
                    return null;
                }
                out[i] = Long.parseLong(p);
            } catch (NumberFormatException e) {
                return null;
            }
        }
        return out;
    }

    /** `oracle_date_of`: the text of the 7 bytes of a DATE of Oracle. */
    static String oracleDateOf(byte[] bytes) throws CobolDescription.Why {
        if (bytes.length != 7) {
            throw new CobolDescription.Why("a DATE of Oracle has 7 bytes, not " + bytes.length);
        }
        int c = bytes[0] & 0xFF;
        int y = bytes[1] & 0xFF;
        int month = bytes[2] & 0xFF;
        int day = bytes[3] & 0xFF;
        int hour = bytes[4] & 0xFF;
        int minute = bytes[5] & 0xFF;
        int second = bytes[6] & 0xFF;
        long year = c < 100 ? -((100 - c) * 100L + (100 - y)) : (c - 100) * 100L + (y - 100);
        boolean fits = year >= -4712 && year <= 9999 && year != 0 && month >= 1 && month <= 12 && day >= 1 && day <= 31;
        if (!fits || hour < 1 || hour > 24 || minute < 1 || minute > 60 || second < 1 || second > 60) {
            throw new CobolDescription.Why("the bytes " + shown(bytes) + " are not a DATE of Oracle");
        }
        return String.format(Locale.ROOT, "%s%04d-%02d-%02d %02d:%02d:%02d", year < 0 ? "-" : "", Math.abs(year), month, day, hour - 1, minute - 1, second - 1);
    }

    /** `method4_type`: not in Java yet, see `oracle_values`. */

    /** `prefix_bytes`: the start of a text with at most `size` bytes, cut at a character. */
    static String prefixBytes(String text, int size) {
        int used = 0;
        int i = 0;
        while (i < text.length()) {
            int c = text.codePointAt(i);
            int n = new String(Character.toChars(c)).getBytes(StandardCharsets.UTF_8).length;
            if (used + n > size) {
                break;
            }
            used += n;
            i += Character.charCount(c);
        }
        return text.substring(0, i);
    }

    /** `sql_function_code`: of Table 8-8 of the Pro*COBOL Programmer's Guide 10.2. */
    static int sqlFunctionCode(String text) {
        List<String> w = CobolDescription.words(text);
        java.util.function.IntFunction<String> at = i -> i < w.size() ? w.get(i) : "";
        java.util.function.IntFunction<String> word = i -> {
            int j = i;
            while (List.of("OR", "REPLACE", "PUBLIC", "UNIQUE", "GLOBAL", "TEMPORARY", "LOCAL").contains(at.apply(j)) && !at.apply(j + 1).isEmpty()) {
                j += 1;
            }
            return at.apply(j);
        };
        java.util.function.BiFunction<String, int[], Integer> find = (name, from) -> {
            for (int i : from) {
                if (at.apply(i).equals(name)) {
                    return i;
                }
            }
            return 1;
        };
        switch (at.apply(0)) {
            case "SELECT", "WITH":
                return 4;
            case "INSERT":
                return 3;
            case "UPDATE":
                return 5;
            case "DELETE":
                return 9;
            case "COMMIT", "ROLLBACK", "CONNECT", "FETCH", "RELEASE":
                return 0;
            case "SAVEPOINT":
                return 56;
            case "GRANT":
                return 28;
            case "REVOKE":
                return 29;
            case "COMMENT":
                return 38;
            case "AUDIT":
                return 39;
            case "NOAUDIT":
                return 40;
            case "RENAME":
                return 37;
            case "LOCK":
                return 35;
            case "EXPLAIN":
                return 27;
            case "ANALYZE":
                return switch (at.apply(1)) {
                    case "TABLE" -> 62;
                    case "INDEX" -> 63;
                    case "CLUSTER" -> 64;
                    default -> 0;
                };
            case "TRUNCATE":
                return at.apply(1).equals("CLUSTER") ? 86 : 85;
            case "SET":
                return switch (at.apply(1)) {
                    case "ROLE" -> 2;
                    case "TRANSACTION" -> 33;
                    case "CONSTRAINTS" -> 90;
                    default -> 0;
                };
            case "EXECUTE", "BEGIN", "DECLARE", "CALL":
                return 34;
            case "CREATE":
                return switch (word.apply(1)) {
                    case "TABLE" -> 1;
                    case "CLUSTER" -> 18;
                    case "VIEW" -> 10;
                    case "ROLE" -> 12;
                    case "SEQUENCE" -> 13;
                    case "SCHEMA" -> 17;
                    case "USER" -> 19;
                    case "INDEX" -> 20;
                    case "PROCEDURE" -> 24;
                    case "SYNONYM" -> 30;
                    case "DATABASE" -> 44;
                    case "TABLESPACE" -> 49;
                    case "TRIGGER" -> 59;
                    case "PROFILE" -> 65;
                    case "TYPE" -> at.apply(find.apply("TYPE", new int[] {1, 2, 3}) + 1).equals("BODY") ? 81 : 77;
                    case "FUNCTION" -> 91;
                    case "PACKAGE" -> at.apply(find.apply("PACKAGE", new int[] {1, 2, 3}) + 1).equals("BODY") ? 97 : 94;
                    case "LIBRARY" -> 84;
                    case "BITMAPFILE" -> 87;
                    case "DIRECTORY" -> 157;
                    case "JAVA" -> 160;
                    case "OPERATOR" -> 163;
                    case "INDEXTYPE" -> 164;
                    case "SUMMARY" -> 171;
                    case "DIMENSION" -> 174;
                    case "CONTEXT" -> 177;
                    case "OUTLINE" -> 180;
                    default -> 0;
                };
            case "ALTER":
                return switch (at.apply(1)) {
                    case "SEQUENCE" -> 14;
                    case "PROCEDURE" -> 25;
                    case "TABLE" -> 26;
                    case "INDEX" -> 41;
                    case "DATABASE" -> 45;
                    case "TABLESPACE" -> 50;
                    case "SESSION" -> 52;
                    case "USER" -> 53;
                    case "TRACING" -> 58;
                    case "TRIGGER" -> 60;
                    case "PROFILE" -> 67;
                    case "ROLE" -> 79;
                    case "TYPE" -> at.apply(find.apply("TYPE", new int[] {1, 2}) + 1).equals("BODY") ? 82 : 80;
                    case "VIEW" -> 88;
                    case "FUNCTION" -> 92;
                    case "PACKAGE" -> at.apply(find.apply("PACKAGE", new int[] {1, 2}) + 1).equals("BODY") ? 98 : 95;
                    case "JAVA" -> 161;
                    case "INDEXTYPE" -> 166;
                    case "SUMMARY" -> 172;
                    case "DIMENSION" -> 175;
                    case "OPERATOR" -> 183;
                    case "OUTLINE" -> 179;
                    default -> 0;
                };
            case "DROP":
                return switch (word.apply(1)) {
                    case "ROLE" -> 6;
                    case "VIEW" -> 7;
                    case "TABLE" -> 8;
                    case "USER" -> 11;
                    case "SEQUENCE" -> 16;
                    case "INDEX" -> 21;
                    case "CLUSTER" -> 22;
                    case "PROCEDURE" -> 68;
                    case "PROFILE" -> 66;
                    case "SYNONYM" -> 31;
                    case "DATABASE" -> 43;
                    case "TABLESPACE" -> 51;
                    case "TRIGGER" -> 61;
                    case "TYPE" -> at.apply(find.apply("TYPE", new int[] {1, 2, 3}) + 1).equals("BODY") ? 83 : 78;
                    case "FUNCTION" -> 93;
                    case "PACKAGE" -> at.apply(find.apply("PACKAGE", new int[] {1, 2, 3}) + 1).equals("BODY") ? 99 : 96;
                    case "LIBRARY" -> 84;
                    case "BITMAPFILE" -> 89;
                    case "DIRECTORY" -> 158;
                    case "JAVA" -> 162;
                    case "INDEXTYPE" -> 165;
                    case "OPERATOR" -> 167;
                    case "SUMMARY" -> 173;
                    case "DIMENSION" -> 176;
                    case "CONTEXT" -> 178;
                    case "OUTLINE" -> 181;
                    default -> 0;
                };
            default:
                return 0;
        }
    }

    /** `decimal_at_scale`: `n` with this scale, rounded half away from zero; null if it does not fit an i128. */
    static BigDecimal decimalAtScale(BigDecimal n, int scale) {
        BigDecimal out = n.setScale(scale, java.math.RoundingMode.HALF_UP);
        return out.unscaledValue().bitLength() < 128 ? out : null;
    }

    /** `signed_prefix`: the signed number in a length field, the high-order byte first, or the lowest first if `little`. */
    static long signedPrefix(byte[] bytes, int from, int to, boolean little) {
        long n = 0;
        for (int i = from; i < to; i++) {
            n = n << 8 | (bytes[little ? from + to - 1 - i : i] & 0xFF);
        }
        int bits = (to - from) * 8;
        if (bits < 64 && (n & 1L << bits - 1) != 0) {
            n -= 1L << bits;
        }
        return n;
    }

    /** `write_prefix` */
    static void writePrefix(long n, byte[] bytes, int length, boolean little) {
        long rest = n;
        for (int i = length - 1; i >= 0; i--) {
            bytes[little ? length - 1 - i : i] = (byte) rest;
            rest >>= 8;
        }
    }

    /** `Executing::connection_key` when the current connection is not known. */
    static final String KNOWN_NOT = new String("not known");

    /** `may_be` of connections.rs: whether two connections are the same, or may be, as one of them is not known. */
    static boolean mayBe(String a, String b) {
        return a == KNOWN_NOT || b == KNOWN_NOT || java.util.Objects.equals(a, b);
    }

    /** `Connections` of connections.rs: the connections of a run, as far as its statements tell them; null is the one without a name. */
    static final class Connections {
        final HashSet<String> names = new HashSet<>();
        /** Those which ended and which no CONNECT made again. */
        final HashSet<String> gone = new HashSet<>();
        /** There may be others: a statement succeeded before any CONNECT, or the value of a host variable is not known. */
        boolean others;
        /** The last one is gone. */
        boolean none;
        /** The current one is gone while others are left, or may be. */
        boolean currentGone;
        /** The one which the last CONNECT or SET CONNECTION made the current one, or KNOWN_NOT. */
        String current;
        /** The connection of each prepared statement of OpenESQL, and those whose connection ended, with what ended it. */
        final HashMap<Key, String> prepared = new HashMap<>();
        final HashMap<Key, String> unprepared = new HashMap<>();

        void begins(String name) {
            if (name == KNOWN_NOT) {
                gone.clear();
                others = true;
            } else {
                gone.remove(name);
                names.add(name);
            }
            none = false;
        }

        /** `Connections::is_missing`: whether there is certainly no connection of this name. */
        boolean isMissing(String name) {
            return none || gone.contains(name) || !others && !names.isEmpty() && !names.contains(name);
        }
    }

    /** `with_values` of connections.rs: the words of a statement with the values of its host variables, so that they name the connections. */
    static List<String> withValues(List<String> what, List<CobolDescription.Pair<String, String>> values) {
        if (what.stream().filter(":"::equals).count() != values.size()) {
            return what;
        }
        List<String> out = new ArrayList<>();
        int next = 0;
        for (int i = 0; i < what.size(); i++) {
            CobolDescription.Pair<String, String> host = what.get(i).equals(":") ? values.get(next++) : null;
            if (host == null || host.second == null) {
                out.add(what.get(i));
                continue;
            }
            // The words of the name of the host variable, which `words` may have split at a hyphen or a period.
            String rest = (host.first.startsWith(":") ? host.first.substring(1) : host.first).toUpperCase(Locale.ROOT);
            while (i + 1 < what.size() && !rest.isEmpty() && rest.startsWith(what.get(i + 1).toUpperCase(Locale.ROOT))) {
                rest = rest.substring(what.get(++i).length());
            }
            String value = connectionName(host.second);
            out.add(value.equals("DEFAULT") ? value : "'" + value + "'");
        }
        return out;
    }

    /** `needs_connection` of to_odbc.rs */
    static boolean needsConnection(String text) {
        List<String> w = CobolDescription.words(text);
        String first = w.isEmpty() ? "" : w.get(0);
        String second = w.size() > 1 ? w.get(1) : "";
        String third = w.size() > 2 ? w.get(2) : "";
        if (first.equals("CONNECT")) {
            return second.equals("RESET");
        }
        if (first.equals("SET") && second.equals(":")) {
            return !withoutConnection(text, w);
        }
        return !(first.equals("SET") && List.of("CONNECTION", "OPTION", "TRACELEVEL").contains(second)
                || first.equals("GET") && (second.equals("HENV") || second.equals("DIAGNOSTICS") || second.equals("CURRENT") && third.equals("DIAGNOSTICS"))
                || first.equals("BIND") && second.equals("CONNECTION"));
    }

    /** `without_connection` of to_odbc.rs for SET of a host variable: to CURRENT CONNECTION, CURRENT DATABASE or OPTION. */
    private static boolean withoutConnection(String text, List<String> w) {
        String target = text.stripLeading().substring(3).stripLeading();
        int i = target.startsWith(":") ? 1 : 0;
        while (i < target.length()) {
            int c = target.codePointAt(i);
            if (!Character.isLetterOrDigit(c) && "-_.:".indexOf(c) < 0) {
                break;
            }
            i += Character.charCount(c);
        }
        List<String> value = CobolDescription.words(target.substring(i));
        while (!value.isEmpty() && value.get(0).equals("=")) {
            value = value.subList(1, value.size());
        }
        int equals = w.subList(2, w.size()).indexOf("=");
        return isOwn(value) || equals >= 0 && isOwn(w.subList(equals + 3, w.size()));
    }

    private static boolean isOwn(List<String> value) {
        return value.equals(List.of("CURRENT", "CONNECTION")) || value.equals(List.of("CURRENT", "DATABASE")) || value.size() > 1 && value.get(0).equals("OPTION");
    }

    /** `not_allowed` of odbc.rs: what a text of dynamic SQL has which the pages say it cannot have, for the point USQ064. */
    static List<String> notAllowed(String text, boolean immediate) {
        List<String> w = CobolDescription.words(text);
        String first = w.isEmpty() ? "" : w.get(0);
        List<String> out = new ArrayList<>();
        if (w.contains("INTO") && (first.equals("SELECT") || first.equals("WITH") && !w.contains("INSERT") && !w.contains("MERGE"))) {
            out.add("SELECT INTO");
        }
        for (int i = 1; i < w.size(); i++) {
            if (w.get(i - 1).equals(":") && !w.get(i).isEmpty() && Character.isAlphabetic(w.get(i).codePointAt(0)) && (i < 2 || !w.get(i - 2).equals(":"))) {
                out.add("a host variable");
                break;
            }
        }
        if (!immediate && hasComment(text)) {
            out.add("a comment");
        }
        if (immediate && w.contains("?")) {
            out.add("a parameter marker");
        }
        return out;
    }

    /** `has_comment` of odbc.rs */
    private static boolean hasComment(String text) {
        char quote = 0;
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            char next = i + 1 < text.length() ? text.charAt(i + 1) : 0;
            if (quote != 0) {
                quote = c == quote ? 0 : quote;
            } else if (c == '\'' || c == '"') {
                quote = c;
            } else if (c == '-' && next == '-' || c == '/' && next == '*') {
                return true;
            }
        }
        return false;
    }

    /**
     * `Change`: CONNECT, SET CONNECTION or DISCONNECT of OpenESQL. `kind` is Connect, ConnectAt (without AS, with AT), Set, Current, All or Named; `name` upper case,
     * null for the connection without a name; `host` when a host variable names it.
     */
    record ConnectionChange(String kind, String name, boolean host) {}

    /** `connection_name` */
    static String connectionName(String name) {
        String t = name.trim();
        int a = 0;
        int b = t.length();
        while (a < b && (t.charAt(a) == '\'' || t.charAt(a) == '"')) {
            a++;
        }
        while (b > a && (t.charAt(b - 1) == '\'' || t.charAt(b - 1) == '"')) {
            b--;
        }
        return t.substring(a, b).trim().toUpperCase(Locale.ROOT);
    }

    /** `connection_change` */
    static ConnectionChange connectionChange(List<String> w) {
        String first = w.isEmpty() ? "" : w.get(0);
        if (first.equals("CONNECT") && w.size() > 1 && w.get(1).equals("RESET")) {
            return disconnect(w, 2);
        }
        if (first.equals("CONNECT")) {
            int i = w.indexOf("AS");
            if (i < 0 && w.contains("AT")) {
                return new ConnectionChange("ConnectAt", null, false);
            }
            return named("Connect", i < 0 ? null : w, i + 1);
        }
        if (first.equals("SET") && w.size() > 1 && w.get(1).equals("CONNECTION")) {
            return named("Set", w, 2);
        }
        if (first.equals("DISCONNECT")) {
            return disconnect(w, 1);
        }
        return null;
    }

    private static ConnectionChange disconnect(List<String> w, int i) {
        String target = w.size() > i ? w.get(i) : null;
        if (target == null || target.equals("CURRENT")) {
            return new ConnectionChange("Current", null, false);
        }
        if (target.equals("ALL")) {
            return new ConnectionChange("All", null, false);
        }
        return named("Named", w, i);
    }

    private static ConnectionChange named(String kind, List<String> w, int i) {
        String word = w == null || i >= w.size() ? null : w.get(i);
        if (":".equals(word)) {
            return new ConnectionChange(kind, null, true);
        }
        if (word == null || word.equals("DEFAULT")) {
            return new ConnectionChange(kind, null, false);
        }
        return new ConnectionChange(kind, connectionName(word), false);
    }

    /**
     * `rows_of_insert`: how many rows one execution of an INSERT adds, one for each parenthesis after VALUES, or after SET, which has one row
     * without them (insert_values_clause and insert_set_clause of INSERT, SQL Language Reference 23ai, chapter 18); null for one with a query.
     */
    static Integer rowsOfInsert(List<String> words) {
        if (words.isEmpty() || !words.get(0).equals("INSERT") || words.contains("SELECT")) {
            return null;
        }
        int depth = 0;
        int clause = -1;
        for (int i = 0; i < words.size() && clause < 0; i++) {
            String w = words.get(i);
            depth += w.equals("(") ? 1 : w.equals(")") ? -1 : 0;
            if (depth == 0 && (w.equals("VALUES") || w.equals("SET")) && !words.get(i - 1).equals(":")) {
                clause = i;
            }
        }
        if (clause < 0) {
            return null;
        }
        int rows = 0;
        int at = clause + 1;
        while (at < words.size() && words.get(at).equals("(")) {
            depth = 0;
            do {
                depth += words.get(at).equals("(") ? 1 : words.get(at).equals(")") ? -1 : 0;
                at++;
            } while (depth > 0 && at < words.size());
            rows++;
            if (at >= words.size() || !words.get(at).equals(",")) {
                break;
            }
            at++;
        }
        return Math.max(rows, 1);
    }

    /** `without_count`: what comes after `FOR :N`. */
    static List<String> withoutCount(List<String> words) {
        List<String> starts = List.of("INSERT", "UPDATE", "DELETE", "FETCH", "EXECUTE", "OPEN");
        if (words.isEmpty() || !words.get(0).equals("FOR")) {
            return words;
        }
        for (int i = 2; i < words.size(); i++) {
            boolean joinsBefore = words.get(i - 1).equals("-") || words.get(i - 1).equals(":");
            boolean joinsAfter = i + 1 < words.size() && (words.get(i + 1).equals("-") || words.get(i + 1).equals(":"));
            if (starts.contains(words.get(i)) && !joinsBefore && !joinsAfter) {
                return words.subList(i, words.size());
            }
        }
        return words;
    }

    /** `raw_text`: the bytes of a RAW host variable as the answers compare them: the text of UTF-8 which they are,
     * else each byte B as U+100000 + B, of the private use plane 16, which no text of the answers has. */
    static String rawText(byte[] bytes) {
        String text = strictUtf8(bytes);
        if (text != null) {
            return text;
        }
        StringBuilder out = new StringBuilder();
        for (byte b : bytes) {
            out.appendCodePoint(0x100000 + (b & 0xFF));
        }
        return out.toString();
    }

    /** `shown_raw`: a value as a message shows it, the bytes of `rawText` as X'..'. */
    static String shownRaw(String value) {
        if (value.isEmpty() || !value.codePoints().allMatch(c -> c >= 0x100000 && c <= 0x1000FF)) {
            return value;
        }
        StringBuilder out = new StringBuilder("X'");
        value.codePoints().forEach(c -> out.append(String.format(Locale.ROOT, "%02X", c - 0x100000)));
        return out.append("'").toString();
    }

    /** `is_value`: whether this is what an answer is for. */
    static boolean isValue(CobolDescription.Cell wanted, String value) {
        switch (wanted.is) {
            case NULL:
                return value == null;
            case VALUE:
                if (value == null) {
                    return false;
                }
                if (wanted.value.isLong()) {
                    throw new IllegalStateException("there are none in what an answer is for");
                }
                if (wanted.value.isNumber()) {
                    BigDecimal v = CobolDescription.parseDecimal(trim(value));
                    return v != null && v.compareTo(wanted.value.number) == 0;
                }
                if (wanted.value.isText()) {
                    return trimSpaces(wanted.value.text).equals(trimSpaces(value));
                }
                // `{ hex = "..." }`, for RAW: the same bytes.
                return rawText(wanted.value.bytes).equals(value);
            case DATETIME:
                return value != null && wanted.datetime.iso().equals(trimSpaces(value));
            default:
                return value != null && Boolean.valueOf(wanted.truth).equals(booleanOf(value));
        }
    }

    /** `boolean_of`: TRUE or FALSE of a text, as the database takes it. */
    static Boolean booleanOf(String text) {
        String t = trim(text).toLowerCase(Locale.ROOT);
        switch (t) {
            case "true", "yes", "on", "1", "t", "y":
                return true;
            case "false", "no", "off", "0", "f", "n":
                return false;
            default:
                BigDecimal d = CobolDescription.parseDecimal(t);
                return d == null ? null : d.signum() != 0;
        }
    }

    /**
     * `cobaltite_core::util::DoubleByteCode::of`: "ShiftJis" or "Euc" for a label of Shift_JIS or EUC-JP of the Encoding Standard (and
     * cp932, ms932, windows-932), null for any other or none.
     */
    static String doubleByteCode(String encoding) {
        if (encoding == null) {
            return null;
        }
        String n = encoding.trim().toLowerCase(java.util.Locale.ROOT);
        String windows = n.replace('_', '-');
        if (windows.equals("cp932") || windows.equals("ms932") || windows.equals("windows-932")) {
            return "ShiftJis";
        }
        return switch (n) {
            case "csshiftjis", "ms932", "ms_kanji", "shift-jis", "shift_jis", "sjis", "windows-31j", "x-sjis" -> "ShiftJis";
            case "cseucpkdfmtjapanese", "euc-jp", "x-euc-jp" -> "Euc";
            default -> null;
        };
    }

    /** `Part` of cobaltite_core::password: the password itself, the user, which can have it after `.` or `/`, or any other. */
    private enum SecretPart { PASSWORD, LOGIN, OTHER }

    /** `Kind` of cobaltite_core::password: a literal without its quotes, a word, a host variable, or `.` and `/`. */
    private enum ConnectKind { QUOTED, WORD, HOST, SEPARATOR }

    /** A token of a CONNECT: where it is and what it is. */
    private record ConnectToken(int start, int end, ConnectKind kind) {
    }

    /** A value of a CONNECT: where it is, and how it can hold a password. */
    private record ConnectPart(int start, int end, SecretPart part, ConnectKind kind) {
    }

    /** `word_end` of cobaltite_core::password. */
    private static int connectWordEnd(String text, int at) {
        int end = at;
        while (end < text.length() && !isBlank(text.charAt(end)) && ",;'\"/.:".indexOf(text.charAt(end)) < 0) {
            end += 1;
        }
        return end;
    }

    /** `host_word_end`: that in the name of a host variable, which `||` or the parenthesis around it can follow without a space. */
    private static int hostWordEnd(String text, int at) {
        int limit = connectWordEnd(text, at);
        int depth = 0;
        for (int end = at; end < limit; end++) {
            char c = text.charAt(end);
            depth += c == '(' ? 1 : c == ')' ? -1 : 0;
            if (c == '|' || depth < 0) {
                return end;
            }
        }
        return limit;
    }

    private static int afterBlanks(String text, int at) {
        int end = at;
        while (end < text.length() && isBlank(text.charAt(end))) {
            end += 1;
        }
        return end;
    }

    /** `tokens` of cobaltite_core::password. */
    private static List<ConnectToken> connectTokens(String text) {
        List<ConnectToken> found = new ArrayList<>();
        int at = 0;
        while (at < text.length()) {
            char c = text.charAt(at);
            if (isBlank(c) || c == ',' || c == ';') {
                at += 1;
            } else if (text.startsWith("/*", at)) {
                int end = text.indexOf("*/", at);
                at = end < 0 ? text.length() : end + 2;
            } else if (text.startsWith("--", at)) {
                int end = text.indexOf('\n', at);
                at = end < 0 ? text.length() : end;
            } else if (c == '\'' || c == '"') {
                // N'...' and the like: the prefix is no word of its own.
                if (!found.isEmpty()) {
                    ConnectToken last = found.get(found.size() - 1);
                    if (last.kind() == ConnectKind.WORD && last.end() == at
                            && List.of("N", "X", "NX", "G", "GX", "U", "UX", "E").contains(text.substring(last.start(), last.end()).toUpperCase(Locale.ROOT))) {
                        found.remove(found.size() - 1);
                    }
                }
                int end = text.indexOf(c, at + 1);
                while (end >= 0 && end + 1 < text.length() && text.charAt(end + 1) == c) {
                    end = text.indexOf(c, end + 2);
                }
                found.add(new ConnectToken(at + 1, end < 0 ? text.length() : end, ConnectKind.QUOTED));
                at = end < 0 ? text.length() : end + 1;
            } else if (c == '[') {
                int end = text.indexOf(']', at);
                found.add(new ConnectToken(at + 1, end < 0 ? text.length() : end, ConnectKind.QUOTED));
                at = end < 0 ? text.length() : end + 1;
            } else if (c == '.' || c == '/') {
                found.add(new ConnectToken(at, at + 1, ConnectKind.SEPARATOR));
                at += 1;
            } else if (c == ':') {
                // `:STRUCT.FIELD` is one host variable; a dot before another colon or a quote is a separator.
                int end = hostWordEnd(text, afterBlanks(text, at + 1));
                while (true) {
                    int dot = afterBlanks(text, end);
                    if (!text.startsWith(".", dot)) {
                        break;
                    }
                    int name = afterBlanks(text, dot + 1);
                    if (hostWordEnd(text, name) == name) {
                        break;
                    }
                    end = hostWordEnd(text, name);
                }
                found.add(new ConnectToken(at, end, ConnectKind.HOST));
                // The indicator, `:I` or `INDICATOR :I`.
                int after = afterBlanks(text, end);
                if (text.substring(after, connectWordEnd(text, after)).equalsIgnoreCase("INDICATOR")) {
                    after = afterBlanks(text, connectWordEnd(text, after));
                }
                at = text.startsWith(":", after) ? hostWordEnd(text, afterBlanks(text, after + 1)) : end;
            } else {
                int end = connectWordEnd(text, at);
                if (text.substring(at, end).equalsIgnoreCase("END-EXEC")) {
                    break;
                }
                found.add(new ConnectToken(at, end, ConnectKind.WORD));
                at = end;
            }
        }
        return found;
    }

    private static final List<String> SECRET_WORDS = List.of("IDENTIFIED", "SECRET", "CRYPT");

    private static boolean hasAny(String text, List<String> words) {
        String upper = text.toUpperCase(Locale.ROOT);
        return words.stream().anyMatch(upper::contains);
    }

    /** `parts` of cobaltite_core::password: the values of a CONNECT, or those of another statement. */
    private static List<ConnectPart> secretParts(String text) {
        List<ConnectPart> parts = connectParts(text);
        return parts != null ? parts : Secrets.of(text);
    }

    /** `can_hold_statements`: whether a literal of the statement can have a statement in it, not one of a query or of a change of rows. */
    private static boolean canHoldStatements(String text) {
        List<ConnectToken> all = connectTokens(text);
        int at = 0;
        if (List.of("EXEC", "EXECUTE").contains(tokenWord(text, all, 0)) && tokenWord(text, all, 1).equals("SQL")) {
            at = 2;
        }
        while (List.of("AT", "FOR").contains(tokenWord(text, all, at))) {
            at += 2;
        }
        return !List.of("SELECT", "INSERT", "UPDATE", "DELETE", "MERGE", "WITH", "VALUES", "FETCH").contains(tokenWord(text, all, at));
    }

    /** The word of a token in upper case, "" for what is none. */
    private static String tokenWord(String text, List<ConnectToken> all, int i) {
        if (i < 0 || i >= all.size() || all.get(i).kind() != ConnectKind.WORD) {
            return "";
        }
        return text.substring(all.get(i).start(), all.get(i).end()).toUpperCase(Locale.ROOT);
    }

    /** `Secrets` of cobaltite_core::password: finds the passwords of the statements of Oracle, also of one in a literal. */
    private static final class Secrets {
        private enum State { OTHER, IDENTIFIED, EXPECTED, AFTER }

        private State state = State.OTHER;
        private boolean opensLiterals;
        private boolean isList;
        private boolean isKeyManagement;
        private boolean isPluggable;
        private final List<ConnectPart> out = new ArrayList<>();

        static List<ConnectPart> of(String text) {
            if (!hasAny(text, SECRET_WORDS)) {
                return List.of();
            }
            Secrets s = new Secrets();
            List<ConnectToken> all = connectTokens(text);
            s.isList = !all.isEmpty() && text.substring(all.get(0).start(), all.get(0).end()).equalsIgnoreCase("IDENTIFIED");
            s.opensLiterals = canHoldStatements(text);
            int[] places = new int[text.length() + 1];
            for (int i = 0; i < places.length; i++) {
                places[i] = i;
            }
            s.read(text, places, true);
            return s.out;
        }

        /** `calls_with_value`: whether the word `i`, after a literal, begins the name of a function of a block whose first argument is a host variable or a literal. */
        private static boolean callsWithValue(String text, List<ConnectToken> all, int i) {
            if (all.subList(0, i).stream().noneMatch(t -> t.kind() == ConnectKind.QUOTED)) {
                return false;
            }
            int at = i;
            while (text.charAt(all.get(at).end() - 1) != '(') {
                ConnectToken next = at + 1 < all.size() ? all.get(at + 1) : null;
                boolean goesOn = next != null && (next.kind() == ConnectKind.WORD || next.kind() == ConnectKind.SEPARATOR)
                    && (next.start() == all.get(at).end() || text.charAt(next.start()) == '(');
                if (!goesOn) {
                    return false;
                }
                at += 1;
            }
            return at + 1 < all.size() && (all.get(at + 1).kind() == ConnectKind.HOST || all.get(at + 1).kind() == ConnectKind.QUOTED);
        }

        private void read(String text, int[] places, boolean isOuter) {
            List<ConnectToken> all = connectTokens(text);
            int end = 0;
            for (int i = 0; i < all.size(); i++) {
                ConnectToken token = all.get(i);
                if (token.start() < end) {
                    continue;
                }
                boolean hasComma = text.substring(end, token.start()).contains(",");
                String next = tokenWord(text, all, i + 1);
                if (state == State.AFTER && hasComma && isList && !next.equals("IDENTIFIED")) {
                    state = State.EXPECTED;
                }
                end = token.end();
                switch (token.kind()) {
                    case WORD -> {
                        String word = tokenWord(text, all, i);
                        boolean joins = word.contains("||") || word.startsWith("CHR(") || word.startsWith(")");
                        if (state == State.EXPECTED) {
                            boolean isNextQuoted = i + 1 < all.size() && all.get(i + 1).kind() == ConnectKind.QUOTED;
                            if (joins || word.equals("VALUES") && isNextQuoted || isOuter && callsWithValue(text, all, i)) {
                                continue;
                            }
                            if (word.equals("EXTERNAL") && next.equals("STORE") || word.equals("FOR") && next.equals("CLIENT")) {
                                state = State.OTHER;
                                continue;
                            }
                            int stop = token.start();
                            while (stop < text.length() && !isBlank(text.charAt(stop)) && ",;)'\"".indexOf(text.charAt(stop)) < 0) {
                                stop += 1;
                            }
                            int comment = text.indexOf("/*", token.start());
                            end = comment >= 0 && comment < stop ? comment : stop;
                            found(token.start(), end, token.kind(), places);
                            continue;
                        }
                        if (joins) {
                            continue;
                        }
                        String before = tokenWord(text, all, i - 1);
                        isList |= word.equals("GRANT");
                        isKeyManagement |= word.equals("ADMINISTER");
                        isPluggable |= word.equals("PLUGGABLE");
                        boolean isExpected = switch (word) {
                            case "BY" -> state == State.IDENTIFIED;
                            case "REPLACE" -> state == State.AFTER;
                            case "SET" -> state == State.AFTER && isKeyManagement;
                            case "SECRET" -> isKeyManagement;
                            case "USING" -> isKeyManagement && before.equals("MIGRATE") || isPluggable && (before.equals("ENCRYPT") || before.equals("DECRYPT"));
                            default -> false;
                        };
                        state = isExpected ? State.EXPECTED : word.equals("IDENTIFIED") ? State.IDENTIFIED : State.OTHER;
                    }
                    case QUOTED -> {
                        String content = text.substring(token.start(), token.end());
                        if (content.chars().allMatch(c -> c == '"' || isBlank((char) c))) {
                            continue;
                        }
                        if (state == State.EXPECTED) {
                            found(token.start(), token.end(), token.kind(), places);
                        } else if (opensLiterals) {
                            char quote = text.charAt(token.start() - 1);
                            StringBuilder inner = new StringBuilder();
                            int[] innerPlaces = new int[content.length() + 1];
                            boolean isSecond = false;
                            for (int at = 0; at < content.length(); at++) {
                                char c = content.charAt(at);
                                isSecond = c == quote && !isSecond && at > 0 && content.charAt(at - 1) == quote;
                                if (!isSecond) {
                                    innerPlaces[inner.length()] = places[token.start() + at];
                                    inner.append(c);
                                }
                            }
                            innerPlaces[inner.length()] = places[token.end()];
                            read(inner.toString(), innerPlaces, false);
                        } else {
                            state = State.OTHER;
                        }
                    }
                    case HOST -> {
                        if (state == State.EXPECTED && isOuter) {
                            found(token.start(), token.end(), token.kind(), places);
                        } else {
                            state = State.OTHER;
                        }
                    }
                    case SEPARATOR -> {
                    }
                }
            }
        }

        private void found(int start, int end, ConnectKind kind, int[] places) {
            out.add(new ConnectPart(places[start], places[end], SecretPart.PASSWORD, kind));
            state = State.AFTER;
        }
    }

    /** `of_connect` of cobaltite_core::password: the values of a CONNECT by the rules of the grammar; null for another statement. */
    private static List<ConnectPart> connectParts(String text) {
        if (!hasAny(text, List.of("CONNECT"))) {
            return null;
        }
        List<ConnectToken> all = connectTokens(text);
        // The words in upper case, "" for what is none, with some after the last.
        List<String> w = new ArrayList<>();
        for (ConnectToken t : all) {
            w.add(t.kind() == ConnectKind.WORD ? text.substring(t.start(), t.end()).toUpperCase(Locale.ROOT) : "");
        }
        for (int i = 0; i < 8; i++) {
            w.add("");
        }
        int at = 0;
        if ((w.get(0).equals("EXEC") || w.get(0).equals("EXECUTE")) && w.get(1).equals("SQL")) {
            at = w.get(2).equals("AT") ? 4 : 2;
        }
        if (!w.get(at).equals("CONNECT") || w.get(at + 1).equals("CURRENT") && w.get(at + 3).equals("TO")) {
            return null;
        }
        at += 1;
        List<ConnectPart> out = new ArrayList<>();
        boolean isTo = w.get(at).equals("TO") || w.get(at).equals("USER") && isConnectValue(all, at + 1);
        boolean hasPassword = false;
        SecretPart first = null;
        if (w.get(at).equals("TO")) {
            at += 1;
            first = List.of("AS", "USER").contains(w.get(at)) ? null : SecretPart.OTHER;
        } else if (List.of("RESET", "DSN", "USING").contains(w.get(at))) {
            at += 1;
            first = SecretPart.OTHER;
        } else if (at < all.size() && !isConnectValue(all, at)) {
            // `CONNECT /`: the user of the operating system.
            at += 1;
        } else if (!isTo && !List.of("AS", "WITH").contains(w.get(at))) {
            first = SecretPart.LOGIN;
        }
        if (first != null && isConnectValue(all, at)) {
            out.add(new ConnectPart(all.get(at).start(), all.get(at).end(), first, all.get(at).kind()));
            at += 1;
        }
        while (at < all.size()) {
            String word = w.get(at);
            String next = w.get(at + 1);
            int words = 1;
            SecretPart part = null;
            if (all.get(at).kind() == ConnectKind.SEPARATOR) {
                part = SecretPart.PASSWORD;
            } else if (word.equals("IDENTIFIED")) {
                words = next.equals("BY") ? 2 : 1;
                part = SecretPart.PASSWORD;
            } else if (word.equals("USING")) {
                part = isTo ? SecretPart.PASSWORD : SecretPart.OTHER;
            } else if (isTo && word.equals("USER")) {
                part = List.of("WITH", "RETURNING", "IDENTIFIED", "USING").contains(next) ? null : SecretPart.LOGIN;
            } else if (List.of("AS", "AT", "RETURNING", "IN").contains(word)) {
                part = SecretPart.OTHER;
            } else if (word.equals("ALTER") && next.equals("AUTHORIZATION")) {
                words = 2;
                part = SecretPart.PASSWORD;
            } else if (word.equals("WITH")) {
                words = next.equals("NO") ? 2 : 1;
            } else if (!word.equals("PROMPT") && !word.equals("MODE")) {
                // What none of the rules takes counts as a password.
                words = 0;
                part = SecretPart.PASSWORD;
            }
            hasPassword |= words > 0 && part == SecretPart.PASSWORD && !word.equals("ALTER") && isConnectValue(all, at + words);
            at += words;
            if (part != null && isConnectValue(all, at)) {
                out.add(new ConnectPart(all.get(at).start(), all.get(at).end(), part, all.get(at).kind()));
                at += 1;
            }
        }
        if (hasPassword) {
            out.replaceAll(p -> p.part() == SecretPart.LOGIN ? new ConnectPart(p.start(), p.end(), SecretPart.OTHER, p.kind()) : p);
        }
        return out;
    }

    private static boolean isConnectValue(List<ConnectToken> all, int at) {
        return at < all.size() && all.get(at).kind() != ConnectKind.SEPARATOR;
    }

    private static boolean isBlank(char c) {
        return Character.isWhitespace(c) || Character.isSpaceChar(c);
    }

    /** `in_connection`: where the passwords of a connection string are, as start and end. */
    private static List<int[]> inConnection(String connection) {
        List<int[]> out = new ArrayList<>();
        int at = 0;
        while (at < connection.length()) {
            int equals = connection.indexOf('=', at);
            if (equals < 0) {
                break;
            }
            int semicolon = connection.lastIndexOf(';', equals);
            if (semicolon >= at) {
                at = semicolon + 1;
                continue;
            }
            String key = connection.substring(at, equals).toUpperCase(Locale.ROOT);
            int start = equals + 1;
            int value = start;
            while (value < connection.length() && isBlank(connection.charAt(value))) {
                value += 1;
            }
            int end;
            if (connection.startsWith("{", value)) {
                end = connection.indexOf('}', value + 1);
                while (end >= 0 && connection.startsWith("}", end + 1)) {
                    end = connection.indexOf('}', end + 2);
                }
                end = end < 0 ? connection.length() : end + 1;
            } else {
                end = connection.indexOf(';', start);
                end = end < 0 ? connection.length() : end;
            }
            boolean isSecret = key.contains("PWD") || key.contains("PASSW") || connection.substring(start, end).toUpperCase(Locale.ROOT).contains("PASSWORD=");
            if (isSecret && value < end) {
                out.add(new int[] {start, end});
            }
            int next = connection.indexOf(';', end);
            at = next < 0 ? connection.length() : next + 1;
        }
        return out;
    }

    /** `in_part` and `hidden`: the text of a part with `***` for each password in it. */
    private static String hidden(String value, SecretPart part) {
        List<int[]> places = List.of();
        if (part == SecretPart.PASSWORD) {
            places = List.<int[]>of(new int[] {0, value.length()});
        } else {
            int first = 0;
            while (first < value.length() && "./=".indexOf(value.charAt(first)) < 0) {
                first += 1;
            }
            // `user.password` or `user/password`; in a connection string an `=` comes before both.
            boolean isLogin = part == SecretPart.LOGIN && first < value.length() && value.charAt(first) != '=';
            places = isLogin ? List.<int[]>of(new int[] {first + 1, value.length()}) : inConnection(value);
        }
        StringBuilder out = new StringBuilder();
        int from = 0;
        for (int[] p : places) {
            boolean isEmpty = value.substring(p[0], p[1]).chars().allMatch(c -> isBlank((char) c));
            out.append(value, from, p[0]).append(isEmpty ? value.substring(p[0], p[1]) : "***");
            from = p[1];
        }
        return out.append(value, from, value.length()).toString();
    }

    /** `cobaltite_core::password::in_statement`: the text of a statement with `***` for each password in it. */
    static String withoutPassword(String text) {
        StringBuilder out = new StringBuilder();
        int from = 0;
        for (ConnectPart p : secretParts(text)) {
            String value = text.substring(p.start(), p.end());
            out.append(text, from, p.start()).append(p.kind() == ConnectKind.HOST ? value : hidden(value, p.part()));
            from = p.end();
        }
        return out.append(text, from, text.length()).toString();
    }

    /** `cobaltite_core::password::in_values`: the values of the host variables of a statement, with `***` for each password in them. */
    static List<CobolDescription.Pair<String, String>> withoutPasswords(String text, List<CobolDescription.Pair<String, String>> values) {
        List<ConnectPart> parts = secretParts(text);
        boolean holdsStatements = values.stream().anyMatch(v -> v.second != null && hasAny(v.second, SECRET_WORDS)) && canHoldStatements(text);
        List<CobolDescription.Pair<String, String>> out = new ArrayList<>();
        for (CobolDescription.Pair<String, String> v : values) {
            String value = v.second;
            for (ConnectPart p : parts) {
                String host = text.substring(p.start(), p.end());
                if (value != null && p.kind() == ConnectKind.HOST && isSameName(bareName(host), bareName(v.first))) {
                    value = hidden(value, p.part());
                }
            }
            if (value != null && holdsStatements) {
                value = withoutPassword(value);
            }
            out.add(new CobolDescription.Pair<>(v.first, value));
        }
        return out;
    }

    /** `in_used_values`: `***` for the value of a host variable which USING gives for a place-holder in the place of a password. */
    static List<CobolDescription.Pair<String, String>> withoutUsedPasswords(String text, List<String> placeHolders, List<Host> hosts, List<CobolDescription.Pair<String, String>> values) {
        List<String> secret = new ArrayList<>();
        for (ConnectPart p : secretParts(text)) {
            if (p.kind() == ConnectKind.HOST) {
                secret.add(bareName(text.substring(p.start(), p.end())));
            }
        }
        List<String> hiddenHosts = new ArrayList<>();
        for (int i = 0; i < placeHolders.size() && i < hosts.size(); i++) {
            if (secret.contains(bareName(placeHolders.get(i)))) {
                hiddenHosts.add(bareName(hosts.get(i).name));
            }
        }
        List<CobolDescription.Pair<String, String>> out = new ArrayList<>();
        for (CobolDescription.Pair<String, String> v : values) {
            boolean isHidden = v.second != null && hiddenHosts.stream().anyMatch(h -> isSameName(h, bareName(v.first)));
            out.add(isHidden ? new CobolDescription.Pair<>(v.first, hidden(v.second, SecretPart.PASSWORD)) : v);
        }
        return out;
    }

    /** The name of a host variable in upper case, without its colon and its indicator. */
    private static String bareName(String host) {
        String name = host.replaceFirst("^:+", "");
        int colon = name.indexOf(':');
        return (colon < 0 ? name : name.substring(0, colon)).replaceAll("\\s", "").toUpperCase(Locale.ROOT);
    }

    /** Whether two names are of the same host variable, one of which may be without the group it is in. */
    private static boolean isSameName(String a, String b) {
        return a.equals(b) || a.endsWith("." + b) || b.endsWith("." + a);
    }

    /** `short`: the start of a text, for messages, with `***` for a password in it. */
    static String shortly(String whole) {
        String text = withoutPassword(whole);
        if (codePoints(text) <= 100) {
            return text;
        }
        return text.substring(0, text.offsetByCodePoints(0, 100)) + "...";
    }

    /** `fetched_null`: the text of ORA-01405 of a release, or (as a Why) why it is not known. */
    static String fetchedNull(int release) throws CobolDescription.Why {
        if (release >= 800 && release <= 1999) {
            return "ORA-01405: fetched column value is NULL";
        }
        if (release >= 2600) {
            return "ORA-01405: The fetched column returned a NULL value.";
        }
        if (release >= 2000 && release <= 2099) {
            throw new CobolDescription.Why("is not known: there is no Error Messages manual of 20, and those of 19 and 21 do not agree");
        }
        if (release >= 2100 && release <= 2199) {
            throw new CobolDescription.Why("is not known: the Error Messages manual of 21 (72-59) has \"The fetched column returned a NULL value.\", its page of error help for 21c \"fetched column value is NULL\"");
        }
        if (release >= 2200 && release <= 2599) {
            throw new CobolDescription.Why("is not known: there is no Error Messages manual of 23, and that of 21 does not agree with its page of error help");
        }
        throw new CobolDescription.Why("is not known: the oldest Error Messages manual here is that of 8.0.5");
    }

    /** `DEFINITIONS`: the first words of the data definition statements, which commit before and after themselves. */
    private static final List<String> DEFINITIONS = List.of("ALTER", "ANALYZE", "ASSOCIATE", "AUDIT", "COMMENT", "CREATE", "DISASSOCIATE", "DROP",
            "FLASHBACK", "GRANT", "NOAUDIT", "PURGE", "RENAME", "REVOKE", "TRUNCATE");

    /**
     * `definition`: the first word of the data definition statement of these words, which commits; null for any other statement, as ALTER
     * SESSION and ALTER SYSTEM (SQL Language Reference 19, chapter 10), and CREATE PRIVATE TEMPORARY TABLE but with ON COMMIT PRESERVE
     * DEFINITION (chapter 15, CREATE TABLE), and DROP TABLE and TRUNCATE TABLE of a private temporary table (`privateTemporary`).
     */
    static String definition(List<String> words) {
        if (words.isEmpty() || !DEFINITIONS.contains(words.get(0))) {
            return null;
        }
        String of = words.get(0);
        String next = words.size() > 1 ? words.get(1) : "";
        if (of.equals("ALTER") && (next.equals("SESSION") || next.equals("SYSTEM"))) {
            return null;
        }
        if (of.equals("CREATE") && next.equals("PRIVATE") && java.util.Collections.indexOfSubList(words, List.of("PRESERVE", "DEFINITION")) < 0) {
            return null;
        }
        if ((of.equals("DROP") || of.equals("TRUNCATE")) && next.equals("TABLE") && privateTemporary(words.subList(2, words.size()))) {
            return null;
        }
        return of;
    }

    /**
     * `private_temporary`: whether the words after DROP TABLE or TRUNCATE TABLE name a private temporary table, whose name begins with
     * `ORA$PTT_`, the default of PRIVATE_TEMP_TABLE_PREFIX: they do not commit (SQL Language Reference 19 and 23, DROP TABLE and TRUNCATE
     * TABLE). With another prefix the name does not tell it, and the statement counts as one which commits.
     */
    private static boolean privateTemporary(List<String> words) {
        List<String> w = words;
        if (w.size() > 2 && w.get(0).equals("IF") && w.get(1).equals("EXISTS")) {
            w = w.subList(2, w.size());
        }
        if (w.size() > 1 && w.get(1).equals(".")) {
            w = w.subList(2, w.size());
        }
        return !w.isEmpty() && w.get(0).replaceFirst("^\"+", "").startsWith("ORA$PTT_");
    }

    /** `CHARSET_PAGES` */
    private static final String CHARSET_PAGES = "Pro*COBOL Programmer's Guide 12.2, 4-33, 4-34";

    /** `SAME_CHARSET` of sql.rs: why bytes of the client which would change on the way to the database, or from it, are refused. */
    private static final String SAME_CHARSET = "the character set of NLS_LANG is that of the database, so Oracle converts nothing and keeps the bytes as they "
            + "are (Database Globalization Support Guide 19, \"Should the NLS_LANG Setting Match the Database Character Set?\", GUID-372A5104), "
            + "while Cobaltite sends and gets characters, which the database converts";

    /**
     * `nls::code_at`: the length of the code at `at` of the bytes of a text in the character set `set` (null: UTF-8), which is not
     * past their end.
     */
    static int codeAt(Charset set, byte[] bytes, int at) {
        int b = bytes[at] & 0xFF;
        int n;
        if (set == Charset.SHIFT_JIS || set == Charset.SHIFT_JIS_TILDE || set == Charset.EUC || set == Charset.EUC_TILDE) {
            n = set.codeLength(bytes, at);
        } else if (set == Charset.US_ASCII) {
            n = 1;
        } else if (set == Charset.AL16UTF16) {
            n = b >= 0xD8 && b <= 0xDB ? 4 : 2;
        } else {
            n = b >= 0xF0 && b <= 0xF7 ? 4 : b >= 0xE0 && b <= 0xEF ? 3 : b >= 0xC0 && b <= 0xDF ? 2 : 1;
        }
        return Math.min(n, bytes.length - at);
    }

    /** `nls::Charset`: a character set of the client of Oracle. */
    enum Charset {
        US_ASCII,
        AL32UTF8,
        UTF8,
        SHIFT_JIS,
        SHIFT_JIS_TILDE,
        EUC,
        EUC_TILDE,
        AL16UTF16;

        /** `Charset::of` */
        static Charset of(String name) throws CobolDescription.Why {
            String n = asciiUpper(trim(name));
            return switch (n) {
                case "US7ASCII" -> US_ASCII;
                case "AL32UTF8" -> AL32UTF8;
                case "UTF8" -> UTF8;
                case "JA16SJIS" -> SHIFT_JIS;
                case "JA16SJISTILDE" -> SHIFT_JIS_TILDE;
                case "JA16EUC" -> EUC;
                case "JA16EUCTILDE" -> EUC_TILDE;
                case "AL16UTF16" -> AL16UTF16;
                default -> throw new CobolDescription.Why("not supported: the character set " + n + "; those which are are US7ASCII, AL32UTF8, UTF8, JA16SJIS, JA16SJISTILDE, "
                        + "JA16EUC, JA16EUCTILDE and, for NLS_NCHAR, AL16UTF16");
            };
        }

        /** `Charset::of_nls_lang`: the name and the set. */
        static CobolDescription.Pair<String, Charset> ofNlsLang(String value) throws CobolDescription.Why {
            int dot = value.lastIndexOf('.');
            if (dot < 0 || trim(value.substring(dot + 1)).isEmpty()) {
                throw new CobolDescription.Why("not supported: NLS_LANG = " + debug(value) + " without a character set, which is then the default one of the language, which is not "
                        + "known here: NLS_LANG has to be language_territory.charset, such as JAPANESE_JAPAN.JA16SJIS");
            }
            String name = value.substring(dot + 1);
            Charset charset = of(name);
            if (charset == AL16UTF16) {
                throw new CobolDescription.Why("NLS_LANG cannot have AL16UTF16, which is for NLS_NCHAR (Pro*COBOL Programmer's Guide 12.2, 4-31)");
            }
            return new CobolDescription.Pair<>(asciiUpper(trim(name)), charset);
        }

        private boolean isJapanese() {
            return this == SHIFT_JIS || this == SHIFT_JIS_TILDE || this == EUC || this == EUC_TILDE;
        }

        /** `Charset::decode`: the characters of the bytes of a host variable, where it is not known whether blanks at their end go with them. */
        String decode(byte[] bytes) throws CobolDescription.Why {
            return decodeAs(bytes, false);
        }

        /** `Charset::decode_sent`: the characters of bytes which go to the database as they are, blanks at their end too (T0453). */
        String decodeSent(byte[] bytes) throws CobolDescription.Why {
            return decodeAs(bytes, true);
        }

        /** `Charset::decode_as`. */
        String decodeAs(byte[] bytes, boolean sent) throws CobolDescription.Why {
            if (this == SHIFT_JIS || this == SHIFT_JIS_TILDE) {
                return decodeSjis(this == SHIFT_JIS_TILDE, bytes, sent);
            }
            if (this == EUC || this == EUC_TILDE) {
                return decodeEuc(this == EUC_TILDE, bytes);
            }
            if (this == AL16UTF16) {
                if (bytes.length % 2 != 0) {
                    throw new CobolDescription.Why(no(Arrays.copyOfRange(bytes, bytes.length - 1, bytes.length)));
                }
                byte[] utf8 = CobolDescription.charactersOfNational(bytes);
                if (utf8 == null) {
                    throw new CobolDescription.Why("it has a surrogate without its other half");
                }
                return new String(utf8, StandardCharsets.UTF_8);
            }
            StringBuilder out = new StringBuilder();
            int at = 0;
            while (at < bytes.length) {
                int b = bytes[at] & 0xFF;
                if (b < 0x80) {
                    out.append((char) b);
                    at += 1;
                    continue;
                }
                int n;
                if (this == US_ASCII) {
                    throw new CobolDescription.Why(no(Arrays.copyOfRange(bytes, at, at + 1)));
                } else if (b >= 0xC2 && b <= 0xDF) {
                    n = 2;
                } else if (b >= 0xE0 && b <= 0xEF) {
                    n = 3;
                } else if (b >= 0xF0 && b <= 0xF4 && this == AL32UTF8) {
                    n = 4;
                } else {
                    throw new CobolDescription.Why(no(Arrays.copyOfRange(bytes, at, at + 1)));
                }
                String s = at + n <= bytes.length ? strictUtf8(Arrays.copyOfRange(bytes, at, at + n)) : null;
                if (s == null) {
                    throw new CobolDescription.Why(no(Arrays.copyOfRange(bytes, at, Math.min(at + n, bytes.length))));
                }
                out.append(s);
                at += n;
            }
            return out.toString();
        }

        /** `Charset::encode`: the bytes of a text in this set; the character which it does not have as the Why. */
        byte[] encode(String text) throws CobolDescription.Why {
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            for (int i = 0; i < text.length(); ) {
                int c = text.codePointAt(i);
                i += Character.charCount(c);
                out.writeBytes(encodeChar(c));
            }
            return out.toByteArray();
        }

        /** `Charset::encode_char`; the Why has the character as its text. */
        byte[] encodeChar(int c) throws CobolDescription.Why {
            String one = new String(Character.toChars(c));
            if (this == AL16UTF16) {
                return one.getBytes(StandardCharsets.UTF_16BE);
            }
            if (c < 0x80) {
                return new byte[] {(byte) c};
            }
            if (this == US_ASCII) {
                throw new CobolDescription.Why(one);
            }
            if (this == UTF8 && c > 0xFFFF) {
                throw new CobolDescription.Why(one);
            }
            if (this == AL32UTF8 || this == UTF8) {
                return one.getBytes(StandardCharsets.UTF_8);
            }
            if (this == SHIFT_JIS || this == SHIFT_JIS_TILDE) {
                return encodeSjis(c);
            }
            return encodeEuc(this == EUC_TILDE, c);
        }

        private static String no(byte[] bytes) {
            return "the bytes X'" + hex(bytes) + "' are no character of it";
        }

        /** `ORACLE_FREE` of nls.rs: where Oracle Free 23.26.4 shows the mappings of the Japanese sets. */
        private static final String ORACLE_FREE = "Oracle AI Database 26ai Free 23.26.4.0.0";
        private static final byte[] REPLACEMENT_SJIS = {(byte) 0x81, 0x48};
        private static final byte[] REPLACEMENT_EUC = {(byte) 0xA1, (byte) 0xA9};

        /** `ONE_WAY_SJIS` of nls.rs: a character and the code of another one like it. */
        private static final int[][] ONE_WAY_SJIS = {
            {0x00A1, 0x21}, {0x00A2, 0x8191}, {0x00A3, 0x8192}, {0x00A6, 0x7C}, {0x00A9, 0x63}, {0x00AA, 0x61}, {0x00AB, 0x81E1},
            {0x00AC, 0x81CA}, {0x00AD, 0x2D}, {0x00AE, 0x52}, {0x00AF, 0x8150}, {0x00B2, 0x32}, {0x00B3, 0x33}, {0x00B5, 0x83CA},
            {0x00B7, 0x8145}, {0x00B8, 0x8143}, {0x00B9, 0x31}, {0x00BA, 0x6F}, {0x00BB, 0x81E2}, {0x00C0, 0x41}, {0x00C1, 0x41},
            {0x00C2, 0x41}, {0x00C3, 0x41}, {0x00C4, 0x41}, {0x00C5, 0x41}, {0x00C6, 0x41}, {0x00C7, 0x43}, {0x00C8, 0x45},
            {0x00C9, 0x45}, {0x00CA, 0x45}, {0x00CB, 0x45}, {0x00CC, 0x49}, {0x00CD, 0x49}, {0x00CE, 0x49}, {0x00CF, 0x49},
            {0x00D0, 0x44}, {0x00D1, 0x4E}, {0x00D2, 0x4F}, {0x00D3, 0x4F}, {0x00D4, 0x4F}, {0x00D5, 0x4F}, {0x00D6, 0x4F},
            {0x00D8, 0x4F}, {0x00D9, 0x55}, {0x00DA, 0x55}, {0x00DB, 0x55}, {0x00DC, 0x55}, {0x00DD, 0x59}, {0x00DE, 0x54},
            {0x00DF, 0x73}, {0x00E0, 0x61}, {0x00E1, 0x61}, {0x00E2, 0x61}, {0x00E3, 0x61}, {0x00E4, 0x61}, {0x00E5, 0x61},
            {0x00E6, 0x61}, {0x00E7, 0x63}, {0x00E8, 0x65}, {0x00E9, 0x65}, {0x00EB, 0x65}, {0x00EC, 0x69}, {0x00ED, 0x69},
            {0x00EE, 0x69}, {0x00EF, 0x69}, {0x00F0, 0x64}, {0x00F1, 0x6E}, {0x00F2, 0x6F}, {0x00F3, 0x6F}, {0x00F4, 0x6F},
            {0x00F5, 0x6F}, {0x00F6, 0x6F}, {0x00F8, 0x6F}, {0x00F9, 0x75}, {0x00FA, 0x75}, {0x00FB, 0x75}, {0x00FC, 0x75},
            {0x00FD, 0x79}, {0x00FE, 0x74}, {0x00FF, 0x79}, {0x2014, 0x815C}, {0x2016, 0x8161}, {0x301C, 0x8160}, {0x3094, 0x8394},
            {0x4D65, 0x8D56},
        };

        /** `ONE_WAY_EUC` of nls.rs. */
        private static final int[][] ONE_WAY_EUC = {
            {0x00A2, 0xA1F1}, {0x00A3, 0xA1F2}, {0x00A5, 0x5C}, {0x00AC, 0xA2CC}, {0x0303, 0x8FA2B7}, {0x0304, 0x8FA2B4}, {0x0306, 0x8FA2AF},
            {0x0307, 0x8FA2B2}, {0x030A, 0x8FA2B6}, {0x030B, 0x8FA2B3}, {0x030C, 0x8FA2B0}, {0x030D, 0x8FA2B8}, {0x0327, 0x8FA2B1},
            {0x0328, 0x8FA2B5}, {0x0344, 0x8FA2B9}, {0x2014, 0xA1BD}, {0x2225, 0xA1C2}, {0x301C, 0xA1C1}, {0xFF0D, 0xA1DD},
        };

        /** `TO_GARBLED_SJIS` of nls.rs. */
        private static final int[] TO_GARBLED_SJIS = {0x00EA, 0x0110, 0x2054, 0x4632, 0x4953, 0x4F20, 0x5554, 0x6C78, 0x7332, 0x800F, 0x8083};

        /**
         * `not_known` of nls.rs: bytes of JA16EUC which are no character and not one code of it, for which what Oracle does was not
         * measured: Oracle does not document the layout of its character sets (Database Globalization Support Guide 19, "Character
         * Sets", GUID-344E34CA), and the measurement of JA16SJIS (`sjisLeadWithoutTrail`) was made at a database of that set.
         */
        private static String notKnown(byte[] bytes) {
            return "the bytes X'" + hex(bytes) + "' are no character of it, and it is not known what Oracle takes for them: Oracle does not document the layout of"
                    + " its character sets (Database Globalization Support Guide 19, GUID-344E34CA), and " + ORACLE_FREE + " was measured for JA16SJIS only";
        }

        /**
         * `sjis_lead_without_trail` of nls.rs: how Oracle converts a first byte of JA16SJIS where it cannot start a character, measured
         * through OCI with NLS_LANG in JA16SJIS and a database in AL32UTF8 for each of the 55 first bytes (tests/oracle `sjislead`,
         * `sjiscut`, T0335), and through the conversion of the server to UTF-8 for JDBC (Database Globalization Support Guide 19,
         * Table 7-6, GUID-B53EF51C): before a byte which cannot follow it both bytes are one U+FFFD (2 is given); at the end of the
         * text it is dropped (-1); before blanks at the end U+FFFD with the first blank where they go (`sent`, T0453; `withoutBlanks` takes them
         * away first where they do not, T0342); alone, and before blanks which are not known to go, refused, as `run` does (T0335).
         */
        private static int sjisLeadWithoutTrail(byte[] bytes, int at, boolean sent) throws CobolDescription.Why {
            int lead = bytes[at] & 0xFF;
            if (at + 1 >= bytes.length) {
                if (at == 0) {
                    throw new CobolDescription.Why("the byte X'" + String.format(Locale.ROOT, "%02X", lead) + "' is a first byte of a character alone, which Oracle converts to no character, so that the text is NULL ("
                            + ORACLE_FREE + "), while a database in this character set keeps it as it is (Database Globalization Support Guide 19, GUID-372A5104)");
                }
                return -1;
            }
            boolean blanks = true;
            for (int k = at + 1; k < bytes.length; k++) {
                blanks &= bytes[k] == ' ';
            }
            if (blanks && !sent) {
                throw new CobolDescription.Why("the bytes X'" + hex(Arrays.copyOfRange(bytes, at, bytes.length)) + "' are a first byte of a character before blanks at the end, which Oracle converts with the first blank to U+FFFD,"
                        + " but drops where the blanks are taken away first, as Pro*COBOL does with PIC X (PICX=VARCHAR2, Pro*COBOL Programmer's Guide"
                        + " 10.2, 14-25) (" + ORACLE_FREE + "), while it is not known whether the blanks of this text go with it");
            }
            return 2;
        }

        /**
         * `sjis_unit` of nls.rs: the length of what Oracle converts as one at `at` of `bytes` of JA16SJIS: a first byte and the next
         * one, whatever it is (`sjisLeadWithoutTrail`), and one byte otherwise.
         */
        private static int sjisUnit(byte[] bytes, int at) {
            int b = bytes[at] & 0xFF;
            if (b <= 0x80 || b >= 0xA0 && b <= 0xDF || b >= 0xFD || b == 0x85 || b == 0x86 || b == 0xEB || b == 0xEC || b == 0xEF) {
                return 1;
            }
            return Math.min(2, bytes.length - at);
        }

        private static String garbled(byte[] bytes) {
            return "the bytes X'" + hex(bytes) + "' are no character of it, and " + ORACLE_FREE
                    + " gives characters for them which are no mapping of Shift-JIS (X'EAA5' to X'EAFC'), so they are not supported";
        }

        /** `decode_sjis` of nls.rs: JA16SJIS, or JA16SJISTILDE with `tilde`. */
        private static String decodeSjis(boolean tilde, byte[] bytes, boolean sent) throws CobolDescription.Why {
            StringBuilder out = new StringBuilder();
            int at = 0;
            while (at < bytes.length) {
                int b = bytes[at] & 0xFF;
                if (b <= 0x7F) {
                    out.append((char) b);
                } else if (b >= 0xA1 && b <= 0xDF) {
                    out.append((char) (0xFF61 + b - 0xA1));
                } else if (b == 0x80 || b == 0xA0 || b >= 0x85 && b <= 0x86 || b == 0xEB || b == 0xEC || b == 0xEF || b >= 0xFD) {
                    out.append('\uFFFD');
                } else {
                    int t = at + 1 < bytes.length ? bytes[at + 1] & 0xFF : -1;
                    if (!(t >= 0x40 && t <= 0x7E || t >= 0x80 && t <= 0xFC)) {
                        int n = sjisLeadWithoutTrail(bytes, at, sent);
                        if (n < 0) {
                            // Dropped at the end.
                            break;
                        }
                        out.append('\uFFFD');
                        at += n;
                        continue;
                    }
                    byte[] pair = {(byte) b, (byte) t};
                    int code = b << 8 | t;
                    if (code >= 0xEAA5 && code <= 0xEAFC) {
                        throw new CobolDescription.Why(garbled(pair));
                    }
                    int c;
                    if (b == 0x81 && t == 0x60 && !tilde) {
                        c = 0x301C;
                    } else {
                        String s = decodeStrict("windows-31j", pair);
                        c = s != null && s.codePointCount(0, s.length()) == 1 ? s.codePointAt(0) : -1;
                    }
                    out.append(c >= 0 ? (char) c : '\uFFFD');
                    at += 1;
                }
                at += 1;
            }
            return out.toString();
        }

        /** `decode_euc` of nls.rs: JA16EUC, or JA16EUCTILDE with `tilde`. */
        private static String decodeEuc(boolean tilde, byte[] bytes) throws CobolDescription.Why {
            StringBuilder out = new StringBuilder();
            int at = 0;
            while (at < bytes.length) {
                int b = bytes[at] & 0xFF;
                int n;
                if (b <= 0x7F) {
                    out.append((char) b);
                    n = 1;
                } else if (b == 0x8E) {
                    int k = at + 1 < bytes.length ? bytes[at + 1] & 0xFF : -1;
                    if (k < 0xA1 || k > 0xDF) {
                        throw new CobolDescription.Why(notKnown(Arrays.copyOfRange(bytes, at, Math.min(at + 2, bytes.length))));
                    }
                    out.append((char) (0xFF61 + k - 0xA1));
                    n = 2;
                } else if (b == 0x8F || b >= 0xA1 && b <= 0xFE) {
                    n = b == 0x8F ? 3 : 2;
                    byte[] code = Arrays.copyOfRange(bytes, at, Math.min(at + n, bytes.length));
                    boolean ok = code.length == n;
                    for (int k = n - 2; ok && k < n; k++) {
                        int t = code[k] & 0xFF;
                        ok = t >= 0xA1 && t <= 0xFE;
                    }
                    if (!ok) {
                        throw new CobolDescription.Why(notKnown(code));
                    }
                    int c = eucChar(tilde, code);
                    out.append(c >= 0 ? (char) c : '\uFFFD');
                } else {
                    throw new CobolDescription.Why(notKnown(new byte[] {(byte) b}));
                }
                at += n;
            }
            return out.toString();
        }

        /** `euc_char` of nls.rs: the character of a code of JA16EUC of two or three bytes, if it has one; -1 if none. */
        private static int eucChar(boolean tilde, byte[] code) {
            int b0 = code[0] & 0xFF, b1 = code[1] & 0xFF;
            if (b0 == 0xA1 && b1 == 0xC1) {
                return tilde ? 0xFF5E : 0x301C;
            }
            if (b0 == 0xA1 && b1 == 0xC2) {
                return 0x2016;
            }
            if (b0 == 0xA1 && b1 == 0xDD) {
                return 0x2212;
            }
            if (b0 == 0xAD || b0 >= 0xF9 && b0 <= 0xFC) {
                return -1;
            }
            String s = decodeStrict("EUC-JP", code);
            return s != null && s.codePointCount(0, s.length()) == 1 ? s.codePointAt(0) : -1;
        }

        /** The text of bytes in a set of the JDK which is one character or none (null). */
        private static String decodeStrict(String name, byte[] bytes) {
            try {
                java.nio.charset.CharsetDecoder d = java.nio.charset.Charset.forName(name).newDecoder()
                        .onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                        .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT);
                return d.decode(java.nio.ByteBuffer.wrap(bytes)).toString();
            } catch (java.nio.charset.CharacterCodingException e) {
                return null;
            }
        }

        /** `encode_sjis` of nls.rs. Throws with the character as its text when it goes to no code. */
        private static byte[] encodeSjis(int c) throws CobolDescription.Why {
            for (int g : TO_GARBLED_SJIS) {
                if (g == c) {
                    throw new CobolDescription.Why(new String(Character.toChars(c)));
                }
            }
            if (c >= 0xE000 && c <= 0xE757) {
                int row = (c - 0xE000) / 188, cell = (c - 0xE000) % 188;
                int trail = 0x40 + cell + (cell >= 0x3F ? 1 : 0);
                return new byte[] {(byte) (0xF0 + row), (byte) trail};
            }
            if (c != 0x80 && c != 0x203E) {
                byte[] bytes = encodeStrict("windows-31j", new String(Character.toChars(c)));
                if (bytes != null) {
                    return bytes;
                }
            }
            byte[] one = oneWay(ONE_WAY_SJIS, c);
            return one != null ? one : REPLACEMENT_SJIS.clone();
        }

        private static byte[] encodeStrict(String name, String text) {
            try {
                java.nio.charset.CharsetEncoder e = java.nio.charset.Charset.forName(name).newEncoder()
                        .onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                        .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT);
                java.nio.ByteBuffer b = e.encode(java.nio.CharBuffer.wrap(text));
                byte[] out = new byte[b.remaining()];
                b.get(out);
                return out;
            } catch (java.nio.charset.CharacterCodingException e) {
                return null;
            }
        }

        /** `one_way` of nls.rs: the code of a character which Oracle puts as another one like it. */
        private static byte[] oneWay(int[][] table, int c) {
            for (int[] pair : table) {
                if (pair[0] == c) {
                    int code = pair[1];
                    byte[] out = code <= 0xFF ? new byte[] {(byte) code} : code <= 0xFFFF ? new byte[] {(byte) (code >> 8), (byte) code} : new byte[] {(byte) (code >> 16), (byte) (code >> 8), (byte) code};
                    return out;
                }
            }
            return null;
        }

        /** The codes of each character of JA16EUC, for tilde false and true, as `euc_codes` of nls.rs; made when first used. */
        private static final class EucTables {
            static final java.util.List<java.util.Map<Integer, byte[]>> CODES = eucCodes();
        }

        private static java.util.List<java.util.Map<Integer, byte[]>> eucCodes() {
            java.util.Map<Integer, byte[]> normal = new java.util.HashMap<>();
            java.util.Map<Integer, byte[]> waved = new java.util.HashMap<>();
            for (int ti = 0; ti < 2; ti++) {
                boolean tilde = ti == 1;
                java.util.Map<Integer, byte[]> codes = ti == 0 ? normal : waved;
                for (int k = 0xA1; k <= 0xDF; k++) {
                    codes.put(0xFF61 + k - 0xA1, new byte[] {(byte) 0x8E, (byte) k});
                }
                for (int prefix = 0; prefix < 2; prefix++) {
                    for (int first = 0xA1; first <= 0xFE; first++) {
                        for (int second = 0xA1; second <= 0xFE; second++) {
                            byte[] code = prefix == 0 ? new byte[] {(byte) first, (byte) second} : new byte[] {(byte) 0x8F, (byte) first, (byte) second};
                            int c = eucChar(tilde, code);
                            if (c >= 0 && !codes.containsKey(c)) {
                                codes.put(c, code);
                            }
                        }
                    }
                }
            }
            return java.util.List.of(normal, waved);
        }

        /** `encode_euc` of nls.rs. */
        private static byte[] encodeEuc(boolean tilde, int c) {
            byte[] code = EucTables.CODES.get(tilde ? 1 : 0).get(c);
            if (code != null) {
                return code.clone();
            }
            byte[] one = oneWay(ONE_WAY_EUC, c);
            return one != null ? one : REPLACEMENT_EUC.clone();
        }

        /** `Charset::code_length`: how many bytes the code at the start of `bytes` has, at least 1. */
        int codeLength(byte[] bytes, int at) {
            int b = bytes[at] & 0xFF;
            int t1 = at + 1 < bytes.length ? bytes[at + 1] & 0xFF : -1;
            int t2 = at + 2 < bytes.length ? bytes[at + 2] & 0xFF : -1;
            if (b <= 0x7F) {
                return 1;
            }
            if (this == SHIFT_JIS || this == SHIFT_JIS_TILDE) {
                if (b >= 0xA1 && b <= 0xDF || b == 0x80 || b == 0xA0 || b >= 0xFD || b == 0x85 || b == 0x86 || b == 0xEB || b == 0xEC || b == 0xEF) {
                    return 1;
                }
                return t1 >= 0x40 && t1 <= 0x7E || t1 >= 0x80 && t1 <= 0xFC ? 2 : 1;
            }
            if (this == EUC || this == EUC_TILDE) {
                if (b == 0x8E) {
                    return t1 >= 0xA1 && t1 <= 0xDF ? 2 : 1;
                }
                if (b == 0x8F) {
                    return t1 >= 0xA1 && t1 <= 0xFE && t2 >= 0xA1 && t2 <= 0xFE ? 3 : 1;
                }
                if (b >= 0xA1 && b <= 0xFE) {
                    return t1 >= 0xA1 && t1 <= 0xFE ? 2 : 1;
                }
            }
            return 1;
        }

        /** What `Charset::decode_coded` gives: the characters, the codes, and why the text has a character at two codes (null if not). */
        record Coded(String text, Codes codes, String two) {
        }

        /**
         * `Charset::decode_coded`: the characters of the bytes of the text of a statement in `what`, and the code of each character
         * which does not come back from it as it is; bytes which are no character are refused. A character at two codes has an
         * empty code, and `two` tells it (GUID-372A5104). `name` is that of the set, as NLS_LANG has it.
         */
        Coded decodeCoded(byte[] bytes, String what, String name) throws CobolDescription.Why {
            String notOf = what + " has a text which is not of " + name + ", the character set of NLS_LANG: ";
            Codes codes = new Codes();
            if (!isJapanese()) {
                // Each character of UTF-8, ASCII and UTF-16 has one code.
                try {
                    return new Coded(decode(bytes), codes, null);
                } catch (CobolDescription.Why why) {
                    throw new CobolDescription.Why(notOf + why.getMessage());
                }
            }
            Codes seen = new Codes();
            String two = null;
            StringBuilder out = new StringBuilder();
            int at = 0;
            while (at < bytes.length) {
                byte[] code = Arrays.copyOfRange(bytes, at, at + codeLength(bytes, at));
                String text;
                try {
                    text = decode(code);
                } catch (CobolDescription.Why why) {
                    throw new CobolDescription.Why(notOf + why.getMessage());
                }
                if (text.isEmpty() || text.codePointCount(0, text.length()) != 1 || text.codePointAt(0) == 0xFFFD) {
                    throw new CobolDescription.Why(notOf + no(code));
                }
                int c = text.codePointAt(0);
                // The code of each character beyond ASCII, so that one at two codes is seen, whichever comes first; only those
                // which do not come back from the character are kept.
                byte[] had = c < 0x80 ? null : seen.add(c, code);
                if (had == null) {
                    byte[] back;
                    try {
                        back = encodeChar(c);
                    } catch (CobolDescription.Why why) {
                        back = null;
                    }
                    if (!Arrays.equals(back, code)) {
                        codes.add(c, code);
                    }
                } else {
                    if (two == null) {
                        two = twoCodes(c, had, code, what);
                    }
                    codes.clear(c);
                }
                out.appendCodePoint(c);
                at += code.length;
            }
            return new Coded(out.toString(), codes, two);
        }

        /** `Charset::is_code_of`: whether `code` is a code of `c` in this set. */
        boolean isCodeOf(byte[] code, int c) {
            if (c == 0xFFFD) {
                return false;
            }
            try {
                String text = decode(code);
                return !text.isEmpty() && text.codePointCount(0, text.length()) == 1 && text.codePointAt(0) == c;
            } catch (CobolDescription.Why why) {
                return false;
            }
        }

        /** `nls::two_codes`: why a text with the codes `had` and `code` for `c` is refused. */
        static String twoCodes(int c, byte[] had, byte[] code, String what) {
            return "not supported: " + what + " has the character " + new String(Character.toChars(c)) + " (U+" + String.format(Locale.ROOT, "%04X", c)
                    + ") both as X'" + hex(had) + "' and as X'" + hex(code) + "', and a text goes to the database with one code for each character";
        }

        /** What `Charset::first_changed` gives: the code, the character, and what that becomes (null if it is refused). */
        record Changed(byte[] code, int ch, byte[] back) {
        }

        /**
         * `Charset::first_changed`: the first code of `bytes` which does not come back as it is from the character which this
         * set reads it as; null if all do, or if the bytes are no text of the set (Globalization Support Guide 19, GUID-372A5104).
         * A first byte of JA16SJIS which Oracle drops at the end of the text (`sjisLeadWithoutTrail`) does not come back either: it
         * is given with the code before it, which the set reads as the character before it (X'4182' as A, which comes back as X'41').
         */
        Changed firstChanged(byte[] bytes) {
            String text;
            try {
                text = decodeSent(bytes);
            } catch (CobolDescription.Why why) {
                return null;
            }
            int at = 0;
            int lastAt = -1;
            int lastChar = 0;
            byte[] lastBack = null;
            for (int i = 0; i < text.length(); ) {
                int c = text.codePointAt(i);
                i += Character.charCount(c);
                byte[] back;
                try {
                    back = encodeChar(c);
                } catch (CobolDescription.Why why) {
                    back = null;
                }
                if (back != null && at + back.length <= bytes.length && Arrays.equals(Arrays.copyOfRange(bytes, at, at + back.length), back)) {
                    lastAt = at;
                    lastChar = c;
                    lastBack = back;
                    at += back.length;
                    continue;
                }
                // The code of the character: what Shift-JIS converts as one, or the shortest bytes from here which are read as it
                // alone.
                int n = 1;
                if (this == SHIFT_JIS || this == SHIFT_JIS_TILDE) {
                    return new Changed(Arrays.copyOfRange(bytes, at, at + sjisUnit(bytes, at)), c, back);
                }
                for (int k = 1; k <= Math.min(4, bytes.length - at); k++) {
                    try {
                        String one = decode(Arrays.copyOfRange(bytes, at, at + k));
                        if (one.codePointCount(0, one.length()) == 1 && one.codePointAt(0) == c) {
                            n = k;
                            break;
                        }
                    } catch (CobolDescription.Why why) {
                        // Not yet a whole code.
                    }
                }
                return new Changed(Arrays.copyOfRange(bytes, at, at + n), c, back);
            }
            // `decode` refuses a first byte alone, so that there is a character before a dropped one.
            if (lastAt < 0 || at >= bytes.length) {
                return null;
            }
            return new Changed(Arrays.copyOfRange(bytes, lastAt, bytes.length), lastChar, lastBack);
        }

        /** The tables of `Charset::several_codes`, by the ordinal of the set, made when first wanted. */
        private static final Map<Charset, Map<Integer, List<byte[]>>> SEVERAL = new java.util.concurrent.ConcurrentHashMap<>();

        /** `Charset::several_codes`: the codes which this set reads as `c`, if it has more than one; empty otherwise. */
        List<byte[]> severalCodes(int c) {
            if (!isJapanese()) {
                return List.of();
            }
            return SEVERAL.computeIfAbsent(this, Charset::duplicates).getOrDefault(c, List.of());
        }

        /** `Charset::duplicates` */
        private static Map<Integer, List<byte[]>> duplicates(Charset set) {
            List<byte[]> codes = new ArrayList<>();
            for (int b = 0x80; b <= 0xFF; b++) {
                codes.add(new byte[] {(byte) b});
            }
            if (set == SHIFT_JIS || set == SHIFT_JIS_TILDE) {
                for (int lead = 0x81; lead <= 0xFC; lead++) {
                    if (lead > 0x9F && lead < 0xE0) {
                        continue;
                    }
                    for (int t = 0x40; t <= 0xFC; t++) {
                        if (t != 0x7F) {
                            codes.add(new byte[] {(byte) lead, (byte) t});
                        }
                    }
                }
            } else {
                for (int k = 0xA1; k <= 0xDF; k++) {
                    codes.add(new byte[] {(byte) 0x8E, (byte) k});
                }
                for (int a = 0xA1; a <= 0xFE; a++) {
                    for (int b = 0xA1; b <= 0xFE; b++) {
                        codes.add(new byte[] {(byte) a, (byte) b});
                        codes.add(new byte[] {(byte) 0x8F, (byte) a, (byte) b});
                    }
                }
            }
            Map<Integer, List<byte[]>> all = new HashMap<>();
            for (byte[] code : codes) {
                String text;
                try {
                    text = set.decode(code);
                } catch (CobolDescription.Why why) {
                    continue;
                }
                if (text.codePointCount(0, text.length()) == 1 && text.codePointAt(0) != 0xFFFD) {
                    all.computeIfAbsent(text.codePointAt(0), k -> new ArrayList<>()).add(code);
                }
            }
            all.values().removeIf(list -> list.size() < 2);
            return all;
        }
    }

    private static String hex(byte[] bytes) {
        StringBuilder out = new StringBuilder();
        for (byte b : bytes) {
            out.append(String.format(Locale.ROOT, "%02X", b & 0xFF));
        }
        return out.toString();
    }

    /** `outside::is_same_variable`: the names of variables are the same in any case on Windows. */
    static boolean isSameVariable(String a, String b) {
        boolean windows = System.getProperty("os.name", "").startsWith("Windows");
        return windows ? a.toUpperCase(Locale.ROOT).equals(b.toUpperCase(Locale.ROOT)) : a.equals(b);
    }

    // -- the LOBs of Pro*COBOL (sql/lob.rs), as far as other statements have them ------------------------

    /** `lob::Locator` */
    static final class Locator {
        String kind;
        Integer lob;
        String[] file;
        boolean isOpen;
        boolean buffering;
        boolean unflushed;
        /** The session of the database in which a statement gave it its LOB or file, null for none (`fileSession`): it is for no other (13-3, 13-7). */
        String of;
        /** The session of the database in which that was written (`fileSession`): its COMMIT needs the FLUSH (13-7). */
        String writtenIn;
        /** A READ by polling goes on from this offset. */
        Long reading;
        /** A WRITE by polling: where the next piece goes, what was written and what was wanted. */
        long[] writing;
        /** With a database: it has a LOB of the database, which keeps it by the handle. */
        boolean database;

        Locator(String kind, Integer lob) {
            this.kind = kind;
            this.lob = lob;
        }
    }

    /** `lob::Lob` */
    static final class Lob {
        List<Integer> units;
        /** Allocated, Temporary or Table. */
        String origin;
        /** Of a table: the session of the database in which it was got (`fileSession`). */
        String session;
        long ended;
        boolean locked;
        Boolean open;
        /** The session in which it was opened: its COMMIT needs the CLOSE, and its ROLLBACK discards the LOB (13-9). */
        String openedIn;
        boolean freed;
    }

    /** `lob::kind_name` */
    private static String kindName(String kind) {
        return switch (kind) {
            case "Blob" -> "BLOB";
            case "Clob" -> "CLOB";
            case "Nclob" -> "NCLOB";
            case "Bfile" -> "BFILE";
            case "Rowid" -> "ROWID";
            case "Cursor" -> "cursor variable";
            default -> "runtime context";
        };
    }

    /** `lob::units_of` */
    private static List<Integer> unitsOf(String kind, CobolDescription.Value value) {
        List<Integer> out = new ArrayList<>();
        if (kind.equals("Blob") && value.isBytes()) {
            for (byte b : value.bytes) {
                out.add(b & 0xFF);
            }
            return out;
        }
        if (kind.equals("Blob") && value.isText()) {
            for (byte b : value.text.getBytes(StandardCharsets.UTF_8)) {
                out.add(b & 0xFF);
            }
            return out;
        }
        if (value.isText()) {
            value.text.codePoints().forEach(out::add);
            return out;
        }
        return null;
    }

    // -- executing a statement (`Executing` of sql.rs) ---------------------------------------------------------

    /** `Executing`: what a statement is executed with. */
    static final class Executing {
        final Memory m;
        final CobolDescription.Description description;
        final Session session;
        final int[] given;
        final Statement program;
        Seen seen;
        /** AT as it is written, and the name of the database. */
        String[] at;
        /** The handle of the runtime context of the statement, 0 for the default one (`Executing::context`). */
        long context;
        boolean truncated;
        /** `Executing::null_of_open_esql`: FETCH of OpenESQL got a NULL for a host variable without an indicator. */
        boolean nullOfOpenEsql;
        /** `Executing::code_told`: an answer of the description tells the SQLCODE of the statement. */
        boolean codeTold;
        /** `Executing::by_database`: the values of the statement come from the database, not from an answer of the description. */
        boolean byDatabase;
        String parsed;
        boolean cutsAtNull;
        OpenEsqlOptions detectsDates;
        /** `Executing::dates`: those of the statement, for the host variables of SQL TYPE IS DATE, TIME and TIMESTAMP. */
        OpenEsqlOptions dates;
        /** `Executing::directives` and `run_dates`: the options without what SET OPTION set, and those with what it set last in any source file, where they differ from those of this one (USQ098). */
        OpenEsqlOptions directives;
        OpenEsqlOptions runDates;
        boolean refusesBytes;
        /** `Executing::keeps_blanks`: Pro*COBOL with PICX=CHARF, the default, sends a PIC X with its trailing blanks (4-23, 14-25). */
        boolean keepsBlanks;
        String encoding;
        boolean oracle;
        /** `Executing::changed`: why the bytes of a host variable would not reach the database as they are, if they would not. */
        String changed;
        /** The texts of `chars` which are not ASCII, each with the bytes which it is of (`Bind.sent`), by identity. */
        final IdentityHashMap<String, byte[]> sentBytes = new IdentityHashMap<>();
        /**
         * The texts of `chars` whose bytes would not come back from their characters, each with why (`changed`), in the order in
         * which they were read, so that a refusal names the first, as `changed` of Rust does; matched by identity.
         */
        final List<CobolDescription.Pair<String, String>> changedAt = new ArrayList<>();

        /**
         * `Executing::decide` and `refused_at`: the text of a place which refuses at the point {@code code} of behaviour no manual
         * settles (docs/unspecified-behaviour.md), with what the registry adds, at the level which the policy of the source file
         * of the statement gives it (`Sql::unspecified`; refuse if it is not there), for the points whose place takes no value: one which got a value before its place
         * can take it is refused with a defect of Cobaltite. USQ006 to USQ008 take theirs (`measuredLob`).
         */
        String refusedAt(String code, String place) {
            String level = program.statement.unspecified.getOrDefault(code, "refuse");
            if (!level.equals("refuse") && !level.equals("measured") && !level.equals("unguaranteed")) {
                return place + " (" + code + ": the statement carries the level \"" + level + "\", which is not a level of the policy, which is a defect of Cobaltite)";
            }
            Unspecified.Decision d = Unspecified.decide(code, level);
            if (d.accepted) {
                return place + " (" + code + ": the value " + d.value + " cannot be taken here yet, which is a defect of Cobaltite)";
            }
            return place + " (" + d.text + ")";
        }

        /**
         * `Executing::measured_lob`: the decision at the point {@code code} of a LOB statement which the database answers (USQ006 to USQ008,
         * USQ060 to USQ062): the decision which accepts the value measured on Oracle Database Free, which has to be {@code value}, for the
         * caller to note when the statement takes that value, or the refusal at {@code place}. {@code message} is the text of the error which the database gave, if any, measured with NLS_LANG
         * in AMERICAN: with another language of NLS_LANG its text is not known, and the place refuses at every level.
         */
        Unspecified.Decision measuredLob(String code, Unspecified.Decision d, String place, String value, String message) {
            if (d == null) {
                throw wrong(refusedAt(code, place));
            }
            if (!d.accepted) {
                throw wrong(place + " (" + d.text + ")");
            }
            if (!d.value.equals(value)) {
                throw wrong(place + " (" + code + ": the value " + d.value + " cannot be taken here, which is a defect of Cobaltite)");
            }
            if (message != null) {
                CobolDatabase.SessionNls nls = CobolDatabase.sessionNls(description);
                if (nls != null && !nls.language().equals("AMERICAN")) {
                    String version = d.version == null ? "" : " " + d.version;
                    throw wrong(place + " (" + code + ": Oracle Database Free" + version + " gave \"" + message + "\" with NLS_LANG in AMERICAN; its text in "
                            + nls.language() + ", which NLS_LANG asks for, was not measured)");
                }
            }
            return d;
        }

        /** `to_database::charf_given` with host tables: whether the block `t` may give one of `given` which is CHARF a value; no other statement does. */
        private static boolean charfGiven(String t, List<CobolDatabase.Bound> given) {
            for (int i = 0; i < given.size(); i++) {
                CobolDatabase.Bound b = given.get(i);
                if ((b.is.equals("One") ? b.one.kind.equals("Char") : b.is.equals("Table") && b.charf) && CobolDatabase.isPlsql(t) && CobolDatabase.mayGive(t, i + 1)) {
                    return true;
                }
            }
            return false;
        }

        /** `charfGiven` for a block or CALL without host tables. */
        private static boolean charfGivenOnes(String t, List<CobolDatabase.Bind> given) {
            List<CobolDatabase.Bound> bounds = new ArrayList<>();
            for (CobolDatabase.Bind b : given) {
                bounds.add(CobolDatabase.Bound.one(b));
            }
            return charfGiven(t, bounds);
        }

        /**
         * `to_database::usq051_before`: with NLS_LANG in another character set than the database, a block which may give a CHARF host variable or
         * host table (`charf`) a value is the point USQ051 before it runs, as a longer value comes back cut without a sign of it.
         */
        private void usq051Before(CobolDatabase.Database db, boolean charf, String text) {
            if (!charf || !db.charsetsDiffer()) {
                return;
            }
            longerCharf("not supported: a CHARF host variable or host table in a block of PL/SQL, with NLS_LANG in another character set than the"
                    + " database: Oracle Database Free 23.26.4 gives back a value which the block gives it and which is longer than its bytes cut to"
                    + " them, with the indicator 0, and Cobaltite cannot tell whether that happened; " + USQ051_WHY + ": " + shortly(text));
        }

        /**
         * `to_database::usq051_after`: a block with such a host variable or host table (`charf`) which ended with the ORA-06502 of a buffer
         * too small (`tooSmall`) is the point USQ051; another error is that of the block.
         */
        private void usq051After(CobolDatabase.Failed f, boolean charf, String text) {
            if (!charf || f.code == null || f.code != 6502) {
                return;
            }
            Boolean small = tooSmall(f.getMessage());
            if (Boolean.FALSE.equals(small)) {
                return;
            }
            String which = small != null ? "a buffer or host bind array too small, which Oracle Database Free 23.26.4 gives"
                    : "in a language whose texts of ORA-06502 Cobaltite does not know (it knows those of English and Japanese), so that it"
                            + " cannot tell whether it is that of a buffer or host bind array too small, which Oracle Database Free 23.26.4 gives";
            longerCharf("not supported: the block of PL/SQL with a CHARF host variable or host table ended with ORA-06502 of " + which + ", with NLS_LANG in"
                    + " the character set of the database, when the block gives one of them a value longer than its bytes, and for a host table also"
                    + " with a shorter value when the database shares a cursor of the block which a larger bind parsed first; Cobaltite cannot tell"
                    + " it from a variable of the block itself too small; " + USQ051_WHY + ": " + shortly(text));
        }

        /** `to_database::longer_charf`: the decision at USQ051, the refusal at `place` or the notice. */
        private void longerCharf(String place) {
            Unspecified.Decision d = decide("USQ051");
            if (d == null || !d.accepted) {
                throw wrong(refusedAt("USQ051", place));
            }
            noted(d);
        }

        /** `to_database::too_small`: whether the text of an ORA-06502 is that of a buffer or host bind array too small; null in a language which is not known. */
        static Boolean tooSmall(String message) {
            for (String t : List.of("character string buffer too small", "host bind array too small", "\u6587\u5b57\u5217\u30d0\u30c3\u30d5\u30a1\u304c\u5c0f\u3055\u3059\u304e\u307e\u3059",
                    "\u30db\u30b9\u30c8\u30fb\u30d0\u30a4\u30f3\u30c9\u914d\u5217\u304c\u5c0f\u3055\u904e\u304e\u307e\u3059")) {
                if (message.contains(t)) {
                    return true;
                }
            }
            for (String t : List.of("numeric or value error", "value or conversion error", "\u6570\u5024\u307e\u305f\u306f\u5024\u306e\u30a8\u30e9\u30fc",
                    "\u5024\u307e\u305f\u306f\u5909\u63db\u30a8\u30e9\u30fc")) {
                if (message.contains(t)) {
                    return false;
                }
            }
            return null;
        }

        private static final String USQ051_WHY = "the Pro*COBOL Programmer's Guide (19c, 6.1.3.2 GUID-EDB24807, 6.5.2 GUID-DB2A26EF) says a longer value is cut with"
                + " no exception and the indicator gets its length, and the OCI Programmer's Guide (19c, GUID-2A4C92CD) does not tell"
                + " how large PL/SQL makes the bind";

        /**
         * `to_database::usq056_after` with the database: after a block or CALL `text`, a value of a text bind variable which may be one
         * cut to the bind of the client (`Database.textMaybeCut`, `CobolDatabase.Jdbc.cutGiven`) is the point USQ056, refused by
         * default before any host variable gets a value, and with `measured` the value which OCI gives, with the notice.
         */
        private void usq056After(CobolDatabase.Database db, String text) {
            int[] m = db.textMaybeCut();
            if (m == null) {
                return;
            }
            String place = "not supported: a block of PL/SQL gave a text bind variable a value which came back with " + m[0] + " bytes, with NLS_LANG in"
                    + " another character set than the database: Oracle Database Free 23.26.4 gives a value longer than the " + m[1] + " bytes of the"
                    + " bind of the client back cut to the whole characters within them, without an error, so that this value may be one cut,"
                    + " and no manual tells how large that bind is (OCI Programmer's Guide 19c, GUID-2A4C92CD): " + shortly(text);
            Unspecified.Decision d = decide("USQ056");
            if (d == null || !d.accepted) {
                throw wrong(refusedAt("USQ056", place));
            }
            noted(d);
        }

        /**
         * `to_database::usq068_after` with the database: after a block or CALL `text`, a value of a national bind variable which may be
         * one cut to the bind of the client (`Database.nationalMaybeCut`, `CobolDatabase.Jdbc.nationalGiven`) is the point USQ068, refused
         * by default before any host variable gets a value, and with `measured` the value which OCI gives, with the notice.
         */
        private void usq068After(CobolDatabase.Database db, String text) {
            int[] m = db.nationalMaybeCut();
            if (m == null) {
                return;
            }
            String place = "not supported: a block of PL/SQL gave a national bind variable a value which came back with more than " + (m[1] - 4) + " bytes of UTF-8:"
                    + " Oracle Database Free 23.26.4 gives a value longer than the " + m[1] + " bytes of the bind of the client back cut to whole"
                    + " characters, without an error, in every character set, so that this value may be one cut, and no manual tells how large"
                    + " that bind is (OCI Programmer's Guide 19c, GUID-2A4C92CD): " + shortly(text);
            Unspecified.Decision d = decide("USQ068");
            if (d == null || !d.accepted) {
                throw wrong(refusedAt("USQ068", place));
            }
            if (m.length > 2 && m[2] == 0) {
                throw wrong(nationalCutUnknown(text));
            }
            noted(d);
        }

        /**
         * Where USQ068 accepts a national value which may be cut but NLS_LANG is not one of `CobolDatabase.NATIONAL_CUT_SETS`: the JDBC
         * driver gives Java the whole value, and how OCI cuts it in that set is not measured (T0535), so Java refuses it after the block,
         * before any host variable gets a value, where run takes what OCI gave.
         */
        private static String nationalCutUnknown(String text) {
            return "not supported in Java yet: a block of PL/SQL gave a national bind variable a value of more than "
                    + (CobolDatabase.NATIONAL_BIND - 4) + " bytes of UTF-8, which OCI gives back cut, and Java cuts it as OCI does only with"
                    + " NLS_LANG in AL32UTF8, US7ASCII, UTF8 or JA16SJIS (measured on Oracle Database Free 23.26.4; OCI Programmer's Guide 19c,"
                    + " GUID-2A4C92CD leaves the size of the bind open): " + shortly(text);
        }

        /**
         * `Executing::decide`: the decision at the point {@code code} at the level which the statement carries, or null for one which is no
         * level of the policy, which {@code measuredLob} refuses as {@code refusedAt} does. Callers give the literal code, which the
         * registry test finds.
         */
        private Unspecified.Decision decide(String code) {
            String level = program.statement.unspecified.getOrDefault(code, "refuse");
            if (!level.equals("refuse") && !level.equals("measured") && !level.equals("unguaranteed")) {
                return null;
            }
            return Unspecified.decide(code, level);
        }

        /** `oracle_ending` of lob.rs: the ending of the error ORA-{@code code} of the database, with its SQLSTATE as with a database. */
        private static Result2 oracleEnding(int code, String message) {
            Result2 r = new Result2();
            r.ending.code = -code;
            r.ending.state = CobolDatabase.stateOfOra(code);
            r.ending.message = message;
            return r;
        }

        /** `LOB_OPENED` of lob.rs: the text of ORA-22293 (USQ007, measured with NLS_LANG in AMERICAN, T0380). */
        private static final String LOB_OPENED = "ORA-22293: LOB already opened in the same transaction";

        /** `NONE_OPEN` of lob.rs: the text of ORA-22289 for DBMS_LOB.FILECLOSEALL with no BFILE open (measured with NLS_LANG in AMERICAN, T0380). */
        private static final String NONE_OPEN = "ORA-22289: cannot perform FILECLOSEALL operation on an unopened file or LOB";

        /** `NO_AMOUNT` of lob.rs: the text of ORA-21560 for DBMS_LOB.LOADFROMFILE and COPY of an amount of 0 (measured with NLS_LANG in AMERICAN, T0380, T0481). */
        private static final String NO_AMOUNT = "ORA-21560: argument at position 3 is null, invalid, or out of range";

        /** `OFFSET_BEYOND` of lob.rs: the text of ORA-22994 (Database Error Messages 19, 84-38; measured with NLS_LANG in AMERICAN, T0524). */
        private static final String OFFSET_BEYOND = "ORA-22994: source offset is beyond the end of the source LOB";

        /** `NO_TRANSACTION` of lob.rs: the text of ORA-22292 (Database Error Messages 19, 84-11; measured with NLS_LANG in AMERICAN, T0523). */
        private static final String NO_TRANSACTION = "ORA-22292: cannot open a LOB in read/write mode without a transaction";

        /** `READ_ONLY_WRITTEN` and `NOT_LOCKED` of lob.rs: the texts of ORA-22294 and ORA-22920 (USQ060, USQ061, measured with NLS_LANG in AMERICAN, T0508). */
        private static final String READ_ONLY_WRITTEN = "ORA-22294: cannot update a LOB opened in read-only mode";
        private static final String NOT_LOCKED = "ORA-22920: row containing the LOB value is not locked prior to update";
        /** `TEMPORARY_READ_ONLY` of lob.rs: the text of ORA-24823 (USQ062, measured with NLS_LANG in AMERICAN, T0508). */
        private static final String TEMPORARY_READ_ONLY = "ORA-24823: The write operation is not allowed for read-only LOB";

        /** What `Executing::open_file` gives: the content of the file, and the ending of ORA-22289 if the locator did not open it (USQ008). */
        record OpenedFile(byte[] content, Result2 unopened, Unspecified.Decision notice) {
        }

        Executing(Memory m, CobolDescription.Description description, Session session, int[] given, Statement program) {
            this.m = m;
            this.description = description;
            this.session = session;
            this.given = given;
            this.program = program;
        }

        /** `Executing::variable`: null if the description does not have it, {null} if it is not set there. */
        String[] variable(String name) {
            for (Map.Entry<String, String> e : description.environment.entrySet()) {
                if (isSameVariable(e.getKey(), name)) {
                    return new String[] {e.getValue()};
                }
            }
            return null;
        }

        /** `Executing::client_charset`: null if the description does not tell it. */
        CobolDescription.Pair<String, Charset> clientCharset(boolean national) {
            try {
                if (national) {
                    String[] v = variable("NLS_NCHAR");
                    if (v == null) {
                        return null;
                    }
                    if (v[0] != null) {
                        return new CobolDescription.Pair<>(asciiUpper(trim(v[0])), Charset.of(v[0]));
                    }
                }
                String[] v = variable("NLS_LANG");
                if (v == null) {
                    return null;
                }
                if (v[0] != null) {
                    return Charset.ofNlsLang(v[0]);
                }
                return new CobolDescription.Pair<>("US7ASCII", Charset.US_ASCII);
            } catch (CobolDescription.Why why) {
                throw wrong(why.getMessage());
            }
        }

        /** `Executing::not_told` */
        Wrong notTold(boolean national, String name) {
            String variable = national ? "NLS_NCHAR" : "NLS_LANG";
            String example = national ? "AL16UTF16" : "JAPANESE_JAPAN.JA16SJIS";
            return wrong("the description of the input does not tell " + variable + ", the character set in which Pro*COBOL takes the text of host "
                    + "variables (" + CHARSET_PAGES + "), and " + name + " has characters other than ASCII: give it in `environment`, such as "
                    + "`environment = { " + variable + " = \"" + example + "\" }`, or `" + variable + " = false` for one which is not set; NLS_LANG is then "
                    + "AMERICAN_AMERICA.US7ASCII (Database Globalization Support Guide 19, 23, \"Choosing a Locale with the NLS_LANG "
                    + "Environment Variable\"), and NLS_NCHAR that of NLS_LANG");
        }

        /**
         * The codes of the characters of the text of the statement which is executed (`Sql::codes`, those of a text of dynamic SQL
         * or of the prepared statement), which go with it to a database (`codes` of `Executing::execute`).
         */
        Codes textCodes = new Codes();
        /** Why the bytes of some characters of that text are not known (`not_known` of `Executing::execute`), which CALL "SQLGLS" gives. */
        String textNotKnown;

        /** `Executing::chars`: the characters of a host variable of PIC X. */
        String chars(byte[] bytes, String name) {
            return charsAs(bytes, name, false);
        }

        /** `Executing::chars_sent`: as `chars`, for the bytes which go to the database, blanks at their end too (T0453). */
        String charsSent(byte[] bytes, String name) {
            return charsAs(bytes, name, true);
        }

        /** `Executing::chars_as`. */
        String charsAs(byte[] bytes, String name, boolean sent) {
            if (!oracle) {
                onlyAscii(bytes, name);
                return lossy(bytes);
            }
            CobolDescription.Pair<String, Charset> c = clientCharset(false);
            if (c != null) {
                String text;
                try {
                    text = c.second.decodeAs(bytes, sent);
                } catch (CobolDescription.Why why) {
                    throw wrong(name + " has a text which is not of " + c.first + ", the character set of NLS_LANG: " + why.getMessage());
                }
                if (!isAscii(bytes)) {
                    sentBytes.put(text, bytes.clone());
                    Charset.Changed ch = c.second.firstChanged(bytes);
                    if (ch != null) {
                        String back = ch.back() == null ? "nothing, as it is refused" : "X'" + hex(ch.back()) + "'";
                        String why = "not supported: the bytes X'" + hex(ch.code()) + "' in " + name + ", which " + c.first + " reads as U+"
                                + String.format(Locale.ROOT, "%04X", ch.ch()) + ", which Cobaltite sends, and which the database stores as " + back + ": "
                                + SAME_CHARSET;
                        changedAt.add(new CobolDescription.Pair<>(text, why));
                        if (changed == null) {
                            changed = why;
                        }
                    }
                }
                return text;
            }
            if (isAscii(bytes)) {
                return lossy(bytes);
            }
            throw notTold(false, name);
        }

        /**
         * The texts of `sentChars` whose bytes are no characters of the set of NLS_LANG, each with why `chars` would refuse them, in
         * the order in which they were read, matched by identity: they go to the database only as the bytes of their host variables
         * (`asTheyAre`).
         */
        final List<CobolDescription.Pair<String, String>> notCharsAt = new ArrayList<>();

        /**
         * `Executing::sent_text`: the characters of the bytes of a host variable which go to the database as they are, where it takes
         * them so (`exact`): the characters which the database reads them as (`decodeSent`, X'4182' of JA16SJIS as A), as in Rust;
         * bytes which `decodeSent` refuses are only shown, each code which is no character of the set of NLS_LANG as U+FFFD (`shown`,
         * Rust's `decode_shown`), and kept with why they would be refused (`notCharsAt`), as Rust sends them as they are
         * (GUID-372A5104); otherwise as `charsSent`, as the bytes are those which go (T0453, T0454).
         */
        String sentChars(byte[] bytes, String name) {
            if (!sendsSomeBytes() || isAscii(bytes)) {
                return charsSent(bytes, name);
            }
            CobolDescription.Pair<String, Charset> c = clientCharset(false);
            if (c == null) {
                throw notTold(false, name);
            }
            try {
                c.second.decodeSent(bytes);
            } catch (CobolDescription.Why why) {
                String text = shown(bytes);
                sentBytes.put(text, bytes.clone());
                notCharsAt.add(new CobolDescription.Pair<>(text, name + " has a text which is not of " + c.first + ", the character set of NLS_LANG: "
                        + why.getMessage()));
                return text;
            }
            return charsSent(bytes, name);
        }

        /** `b` with the bytes of its text (`Bind.sent`), where `chars` read it from bytes which are not ASCII. */
        CobolDatabase.Bind sent(CobolDatabase.Bind b) {
            if (b.value != null && (b.kind.equals("Text") || b.kind.equals("Char"))) {
                b.sent = sentBytes.get(b.value);
            }
            return b;
        }

        /**
         * `without_blanks` of sql.rs: the bytes of a host variable of characters without the blanks at their end, which Pro*COBOL takes
         * away from what it sends as VARCHAR2, a PIC X with PICX=VARCHAR2 (Pro*COBOL Programmer's Guide 10.2, 4-23, 14-25): from the
         * bytes, before their characters are read, so that a first byte of JA16SJIS before the blanks is at the end, where Oracle drops
         * it (X'82A08220' is U+3042, `sjisLeadWithoutTrail`, T0342). The blank is X'20' in each character set of NLS_LANG which is taken,
         * and no byte of a code of more bytes in them.
         */
        static byte[] withoutBlanks(byte[] bytes) {
            int end = bytes.length;
            while (end > 0 && bytes[end - 1] == ' ') {
                end--;
            }
            return end == bytes.length ? bytes : Arrays.copyOf(bytes, end);
        }

        /** `Executing::same_charset`: whether the database of the connection now has `set`, the character set of the client. */
        boolean sameCharset(String set) {
            String db = session.database == null ? null : session.database.charset();
            return db != null && db.equalsIgnoreCase(set);
        }

        /**
         * `Executing::source_bytes_kept`: refuses a statement of Pro*COBOL whose bytes in the source are not known (`bytes_not_known`),
         * at a database which has the character set of the client, which keeps the bytes of the source that Pro*COBOL sends (GUID-372A5104).
         */
        void sourceBytesKept(Sql s) {
            if (s.bytesNotKnown == null || s.oracle == null || session.database == null || session.database.charset() == null) {
                return;
            }
            CobolDescription.Pair<String, Charset> c = clientCharset(false);
            if (c == null) {
                throw notTold(false, "the text of the statement");
            }
            if (sameCharset(c.first)) {
                throw wrong("not supported: " + shortly(s.text) + ", as " + s.bytesNotKnown + ", and Pro*COBOL sends the bytes of the source: " + SAME_CHARSET);
            }
        }

        /**
         * `Executing::text_in_nls_lang`: refuses a statement of Pro*COBOL whose text from the source, which goes to the database, has a
         * character other than ASCII, where NLS_LANG is UTF8 or AL32UTF8 (Pro*COBOL Programmer's Guide 19, 4.9, GUID-E8EED541) or a set
         * whose bytes are not those of the source (docs/evidence/sql.md, procobol-sql-text-not-nls), or is not told: Pro*COBOL sends the bytes
         * of the source, which Oracle takes as those of NLS_LANG (Database Globalization Support Guide 19, GUID-50BE1BB8, GUID-302CBDBC).
         */
        void textInNlsLang(Sql s) {
            if (s.oracle == null) {
                return;
            }
            String text;
            String what = "its text";
            switch (s.action.kind) {
                case "Execute", "Call" -> text = CobolDatabase.bound(s.text).first;
                case "Open" -> {
                    Query q = cursor().query;
                    if (q.text == null) {
                        return;
                    }
                    text = CobolDatabase.bound(q.text).first;
                    what = "the query of the cursor " + cursor().name;
                }
                case "Prepare", "ExecuteImmediate" -> {
                    if (s.action.from == null || s.action.from.literal == null) {
                        return;
                    }
                    text = s.action.from.literal;
                }
                default -> {
                    return;
                }
            }
            int c = text.codePoints().filter(x -> x >= 0x80).findFirst().orElse(-1);
            if (c < 0) {
                return;
            }
            CobolDescription.Pair<String, Charset> set = clientCharset(false);
            if (set == null) {
                throw notTold(false, what);
            }
            String source = s.encoding != null ? s.encoding : "UTF-8";
            String has = what + " has the character " + new String(Character.toChars(c)) + " (U+" + String.format("%04X", c) + ") from the source, which is in "
                    + source + ", and NLS_LANG has " + set.first;
            if (set.second == Charset.AL32UTF8 || set.second == Charset.UTF8) {
                throw wrong("not supported: " + shortly(s.text) + ", as " + has + ": Pro*COBOL does not support source code written with Unicode, and with "
                        + "UTF8 the source has to have only ASCII (Pro*COBOL Programmer's Guide 19, 4.9, GUID-E8EED541); it sends the text in the bytes of the "
                        + "source, which Oracle takes as those of NLS_LANG (Database Globalization Support Guide 19, GUID-302CBDBC, GUID-50BE1BB8)");
            }
            String family = doubleByteCode(s.encoding);
            boolean same = "ShiftJis".equals(family) && (set.second == Charset.SHIFT_JIS || set.second == Charset.SHIFT_JIS_TILDE)
                    || "Euc".equals(family) && (set.second == Charset.EUC || set.second == Charset.EUC_TILDE);
            if (!same) {
                throw wrong("not supported: " + shortly(s.text) + ", as " + has + ": Pro*COBOL does not convert the text, but sends the bytes of the source, "
                        + "which Oracle takes as those of NLS_LANG (Database Globalization Support Guide 19, GUID-50BE1BB8), and no page tells what becomes of "
                        + "characters other than ASCII then (docs/evidence/sql.md, procobol-sql-text-not-nls)");
            }
        }

        /**
         * The codes of the text of a statement at a database (`codes`, see `textCodes`). Each has to be one of its character in the
         * set of NLS_LANG, in which the text is sent (`nls::encode_coded`), as the Rust runtime refuses it otherwise. Pro*COBOL sends
         * them (Pro*COBOL Programmer's Guide 12.2, 4-33), and JDBC takes the text as characters: a database of another character set
         * converts each code to its character, as from the characters, but one of the set of NLS_LANG keeps the code as it is
         * (GUID-372A5104), which JDBC does not send, so it is refused there (as `Executing::codes_kept` refuses it for the
         * interpreter of PL/SQL; the bytes through JDBC are T0271 S4b).
         */
        void codesKept(Sql s, Codes codes) {
            if (codes.isEmpty()) {
                return;
            }
            CobolDescription.Pair<String, Charset> c = clientCharset(false);
            for (int i = 0; i < codes.chars.size(); i++) {
                int ch = codes.chars.get(i);
                byte[] code = codes.codes.get(i);
                boolean fits;
                String name;
                if (c != null) {
                    fits = c.second.isCodeOf(code, ch);
                    name = c.first;
                } else {
                    String one = strictUtf8(code);
                    fits = one != null && one.codePointCount(0, one.length()) == 1 && one.codePointAt(0) == ch;
                    name = "AL32UTF8";
                }
                if (!fits) {
                    throw wrong("not supported: the code X'" + hex(code) + "' of the character " + new String(Character.toChars(ch)) + " (U+"
                            + String.format(Locale.ROOT, "%04X", ch) + ") in the text of the statement, which is not one of it in " + name
                            + ", the character set of NLS_LANG, in which the text is sent");
                }
            }
            if (c != null && sameCharset(c.first)) {
                int ch = codes.chars.get(0);
                throw wrong("not supported in Java: " + shortly(s.text) + ", whose text has the character " + new String(Character.toChars(ch)) + " (U+"
                        + String.format(Locale.ROOT, "%04X", ch) + ") as X'" + hex(codes.codes.get(0)) + "', which Pro*COBOL sends, while JDBC takes "
                        + "the characters of the text: " + SAME_CHARSET);
            }
        }

        /** `Executing::keeps_bytes`: whether the database keeps the bytes of the text of a statement as they are, as it has the character set of NLS_LANG. */
        boolean keepsBytes() {
            if (session.database == null || session.database.charset() == null) {
                return false;
            }
            CobolDescription.Pair<String, Charset> c = clientCharset(false);
            if (c == null) {
                throw notTold(false, "the text of the statement");
            }
            return sameCharset(c.first);
        }

        /**
         * `Executing::statement_text`: the text of a statement of dynamic SQL, with the codes of its characters put into `codes`, and
         * why the bytes of some of them are not known into `textNotKnown`.
         */
        String statementText(Sql s, SqlText from, Codes codes) {
            if (from.literal != null) {
                codes.chars.addAll(s.codes.chars);
                codes.codes.addAll(s.codes.codes);
                textNotKnown = s.bytesNotKnown;
                return from.literal;
            }
            String text = trimEnd(partialText(from.host.value, codes));
            // A character with two codes goes as the character (see `statementChars`), so that which bytes the text has for it is
            // not kept.
            textNotKnown = null;
            for (int i = 0; i < codes.chars.size() && textNotKnown == null; i++) {
                if (codes.codes.get(i).length == 0) {
                    int c = codes.chars.get(i);
                    textNotKnown = from.host.name + " has the character " + new String(Character.toChars(c)) + " (U+"
                            + String.format(Locale.ROOT, "%04X", c) + ") at more than one code";
                }
            }
            codes.dropEmpty();
            return text;
        }

        /**
         * `Executing::statement_chars`: the characters of bytes of the text of a statement of dynamic SQL, in the character set of
         * NLS_LANG for Pro*COBOL (Pro*COBOL Programmer's Guide 12.2, 4-33), with the code of each character which does not come back
         * from it as it is put into `codes` (`Charset::decode_coded`). Bytes which are no character are refused; two codes of one
         * character only at a database which keeps them apart, one of the set of NLS_LANG (GUID-372A5104).
         */
        String statementChars(byte[] bytes, String name, Codes codes) {
            CobolDescription.Pair<String, Charset> c = oracle ? clientCharset(false) : null;
            if (c == null) {
                return chars(bytes, name);
            }
            Charset.Coded got;
            try {
                got = c.second.decodeCoded(bytes, name, c.first);
            } catch (CobolDescription.Why why) {
                throw wrong(why.getMessage());
            }
            String two = got.two();
            for (int i = 0; i < got.codes().chars.size(); i++) {
                int ch = got.codes().chars.get(i);
                byte[] code = got.codes().codes.get(i);
                byte[] had = codes.add(ch, code);
                if (had != null) {
                    if (had.length > 0 && code.length > 0 && two == null) {
                        two = Charset.twoCodes(ch, had, code, name);
                    }
                    codes.clear(ch);
                }
            }
            if (two != null && keepsBytes()) {
                throw wrong(two + ": " + SAME_CHARSET);
            }
            return got.text();
        }

        /** `Executing::as_they_are` */
        void asTheyAre() {
            asTheyAre(java.util.Collections.emptySet());
        }

        /**
         * `Executing::as_they_are`; `asBytes` are the texts which go to the database as the bytes of their host variables
         * (`Bind.sent`), which a database of the character set of NLS_LANG keeps as they are, so that they are not refused.
         */
        void asTheyAre(java.util.Set<String> asBytes) {
            // Bytes which are no characters go only as they are, wherever the database is.
            List<CobolDescription.Pair<String, String>> notChars = new ArrayList<>(notCharsAt);
            notCharsAt.clear();
            for (CobolDescription.Pair<String, String> e : notChars) {
                if (!asBytes.contains(e.first)) {
                    throw wrong(e.second);
                }
            }
            String why = changed;
            changed = null;
            List<CobolDescription.Pair<String, String>> all = new ArrayList<>(changedAt);
            changedAt.clear();
            if (why == null) {
                return;
            }
            CobolDescription.Pair<String, Charset> c = clientCharset(false);
            if (c != null && sameCharset(c.first)) {
                if (all.isEmpty()) {
                    throw wrong(why);
                }
                for (CobolDescription.Pair<String, String> e : all) {
                    if (!asBytes.contains(e.first)) {
                        throw wrong(e.second);
                    }
                }
            }
        }

        /**
         * `Executing::exact`: Pro*COBOL at a database whose texts of CHAR data come as their bytes (`Value.chars`), and to which the
         * bytes of host variables go as they are: in Java a connection to a database of the character set of NLS_LANG
         * (`CobolDatabase.Database.carriesBytes`), which keeps them (GUID-372A5104). Not so for the answers of the description.
         */
        boolean exact() {
            return oracle && session.database != null && session.database.carriesBytes();
        }

        /**
         * Whether bytes of host variables can go to the database as they are (`Database.sendsSomeBytes`): where `exact`, and in Java
         * also at a database in JA16SJIS, as RAWs in UTL_RAW.CAST_TO_VARCHAR2 (T0350), where Rust's `exact` holds too.
         */
        boolean sendsSomeBytes() {
            return oracle && session.database != null && session.database.sendsSomeBytes();
        }

        /**
         * `Executing::fetched_text`: refuses a text which the database gives for a host variable, if it has the character set of the
         * client. Not where its texts of CHAR data come as bytes (`exact`), as in Rust: the texts then are those of national data, which
         * Pro*COBOL gets in the character set of NLS_NCHAR (4-33), and those which Oracle makes, such as a DATE in the format of the session. But a CLOB which
         * the JDBC driver gave only as characters (`Value.charData`) is refused there where its bytes are not known. Nor, where the
         * connection does not keep bytes (a database in JA16SJIS), a text which the database holds as characters (`Value.held`: a
         * CLOB, national data, a text which Oracle makes), of which Oracle gives the one code of each character, as `run` gets
         * X'81E0' for a CLOB which has U+2252 (T0293).
         */
        void fetchedText(CobolDescription.Value value, String name) {
            if (value.held || exact() && !value.charData) {
                return;
            }
            charactersOfTheDatabase(value.text, name);
        }

        /**
         * Refuses a text of CHAR data which the database gave as characters, if it has the character set of the client: Oracle gives the
         * bytes which it has as they are, and from the characters these are known only where one code is read as them (GUID-372A5104).
         * For `fetchedText`, and for the elements of host tables which a block gives back, which the JDBC driver gives as characters
         * also where the connection keeps the bytes.
         */
        void charactersOfTheDatabase(String text, String name) {
            if (!oracle || CobolDescription.isAscii(text)) {
                return;
            }
            CobolDescription.Pair<String, Charset> c = clientCharset(false);
            if (c == null || !sameCharset(c.first)) {
                return;
            }
            for (int i = 0; i < text.length(); ) {
                int ch = text.codePointAt(i);
                i += Character.charCount(ch);
                if (ch < 0x80) {
                    continue;
                }
                List<byte[]> codes = c.second.severalCodes(ch);
                if (ch == 0xFFFD || !codes.isEmpty()) {
                    String which;
                    if (codes.isEmpty()) {
                        which = "bytes which are no character of it, which Cobaltite gets as U+FFFD";
                    } else {
                        List<String> all = new ArrayList<>();
                        for (byte[] b : codes) {
                            all.add("X'" + hex(b) + "'");
                        }
                        which = "U+" + String.format(Locale.ROOT, "%04X", ch) + ", which it has at " + String.join(", ", all) + ", and Cobaltite gets only the character";
                    }
                    throw wrong("not supported: what the database has for " + name + ": " + which + ", so that the bytes are not known: " + SAME_CHARSET);
                }
            }
        }

        /**
         * `Executing::chars_got`: the characters of a text of CHAR data which the database gave as the bytes of NLS_LANG (`Value.chars`),
         * for a host variable which takes characters: a number, PIC N, or an external datatype of its own format. Strictly: bytes which
         * are no character of the set, or a code which is not the only one of its character, are refused, as the character which a PIC
         * N host variable would hold is not known then, while Pro*COBOL takes national data in the character set of NLS_NCHAR
         * (Pro*COBOL Programmer's Guide 12.2, 4-33, 4-34).
         */
        String charsGot(byte[] chars, String name) {
            String ascii = CobolDescription.Value.chars(chars).ascii();
            if (ascii != null) {
                return ascii;
            }
            CobolDescription.Pair<String, Charset> set = clientCharset(false);
            if (set == null) {
                // Only a connection in the character set of NLS_LANG gives bytes (`exact`).
                throw new IllegalStateException("internal error: bytes of a text of the database without NLS_LANG");
            }
            String text;
            try {
                text = set.second.decode(chars);
            } catch (CobolDescription.Why why) {
                throw notReceived(set.first, "X'" + hex(chars) + "'", name);
            }
            Charset.Changed changed = set.second.firstChanged(chars);
            if (changed != null) {
                throw notReceived(set.first, "X'" + hex(changed.code()) + "'", name);
            }
            boolean replacesNoCharacter = set.second == Charset.SHIFT_JIS || set.second == Charset.SHIFT_JIS_TILDE || set.second == Charset.EUC
                    || set.second == Charset.EUC_TILDE;
            if (text.indexOf('\uFFFD') >= 0 && replacesNoCharacter) {
                throw notReceived(set.first, "in X'" + hex(chars) + "'", name);
            }
            return text;
        }

        /** `text_received`: why the bytes `what` of a text of the database are refused for `name`. */
        private Wrong notReceived(String set, String what, String name) {
            return wrong("not supported: the bytes " + what + " which the database gives for " + name + ", which are no character of " + set
                    + ", the character set of NLS_LANG, or one which has other bytes, so that the character is not known (" + CHARSET_PAGES + ")");
        }

        /**
         * `Executing::as_received`: a value which the database gave, for a host variable which does not take the bytes of a text as they
         * are (see `charsGot`): `Value.chars` becomes a text; any other value stays.
         */
        CobolDescription.Value asReceived(Host h, CobolDescription.Value value) {
            if ((value.isText() && value.nlsData || value.isChars()) && isNational(h)) {
                nationalReceived(h.name);
            }
            if (!value.isChars() || takesBytes(h)) {
                return value;
            }
            return CobolDescription.Value.text(charsGot(value.chars, h.name));
        }

        /**
         * `Executing::takes_bytes`: whether a host variable takes the bytes of a text as they are: PIC X and VARCHAR, and the external
         * datatypes of characters and RAW (Pro*COBOL Programmer's Guide 10.2, 4-4 to 4-8).
         */
        boolean takesBytes(Host h) {
            if (h.external != null) {
                return h.external.kind.isText() || h.external.kind.isRaw();
            }
            CobolDescription.Kind kind = m.kind(h.value.place());
            return !kind.isNational() && kind.is != CobolDescription.Kind.Is.NUMBER && kind.is != CobolDescription.Kind.Is.FLOATING
                    && kind.is != CobolDescription.Kind.Is.POINTER;
        }

        /**
         * `Executing::shown`: the characters of a text of the database as its bytes, as they are shown in messages: U+FFFD for a code
         * which is no character of NLS_LANG (`Texts::shown`).
         */
        String shown(byte[] chars) {
            String ascii = CobolDescription.Value.chars(chars).ascii();
            if (ascii != null) {
                return ascii;
            }
            CobolDescription.Pair<String, Charset> set;
            try {
                set = clientCharset(false);
            } catch (Wrong why) {
                set = null;
            }
            if (set == null) {
                return new String(chars, StandardCharsets.UTF_8);
            }
            StringBuilder out = new StringBuilder();
            for (int at = 0; at < chars.length; ) {
                int n = codeAt(set.second, chars, at);
                try {
                    out.append(set.second.decode(Arrays.copyOfRange(chars, at, at + n)));
                } catch (CobolDescription.Why why) {
                    out.append('\uFFFD');
                }
                at += n;
            }
            return out.toString();
        }

        /** `nls::fitting`: how many of the bytes of a text of the database fit into `room`, cut before a code, never inside one (4-19). */
        int fitting(byte[] chars, int room) {
            Charset set = null;
            if (CobolDescription.Value.chars(chars).ascii() == null) {
                CobolDescription.Pair<String, Charset> c = clientCharset(false);
                set = c == null ? null : c.second;
            }
            int at = 0;
            while (at < chars.length) {
                int n = codeAt(set, chars, at);
                if (at + n > room) {
                    break;
                }
                at += n;
            }
            return at;
        }

        /** `Executing::host_bytes`: the bytes of a text for a host variable of PIC X. */
        byte[] hostBytes(String text, String name) {
            byte[] utf8 = text.getBytes(StandardCharsets.UTF_8);
            if (!oracle) {
                onlyAscii(utf8, name);
                return utf8;
            }
            CobolDescription.Pair<String, Charset> c = clientCharset(false);
            if (c != null) {
                try {
                    return c.second.encode(text);
                } catch (CobolDescription.Why why) {
                    int ch = why.getMessage().codePointAt(0);
                    boolean sjis = c.second == Charset.SHIFT_JIS || c.second == Charset.SHIFT_JIS_TILDE;
                    String more = sjis ? ", or which Oracle AI Database 26ai Free 23.26.4.0.0 puts as bytes which are no character of it (X'EAA5' to X'EAFC')" : "";
                    throw wrong("not supported: the character " + new String(Character.toChars(ch)) + " (U+" + String.format(Locale.ROOT, "%04X", ch) + ") for " + name
                            + ", which " + c.first + ", the character set of NLS_LANG, does not have" + more);
                }
            }
            if (isAscii(utf8)) {
                return utf8;
            }
            throw notTold(false, name);
        }

        /** `Executing::cut_text`: as much of a text as fits into `size` bytes, and how many it has. */
        CobolDescription.Pair<String, Integer> cutText(String text, int size, String name) {
            int length = hostBytes(text, name).length;
            int used = 0;
            StringBuilder cut = new StringBuilder();
            for (int i = 0; i < text.length(); ) {
                int c = text.codePointAt(i);
                i += Character.charCount(c);
                int n = c < 0x80 ? 1 : hostBytes(new String(Character.toChars(c)), name).length;
                if (used + n > size) {
                    break;
                }
                used += n;
                cut.appendCodePoint(c);
            }
            return new CobolDescription.Pair<>(cut.toString(), length);
        }

        /** `Executing::national_charset` */
        void nationalCharset(boolean isAscii, String name) {
            if (!oracle) {
                return;
            }
            CobolDescription.Pair<String, Charset> c = clientCharset(true);
            if (c != null && c.second == Charset.AL16UTF16) {
                return;
            }
            if (c != null) {
                throw wrong("not supported: the text of " + name + ", a PIC N host variable, which holds national characters in UTF-16 here (AL16UTF16), "
                        + "while the character set of NLS_NCHAR, or of NLS_LANG without it, is " + c.first + " (" + CHARSET_PAGES + ")");
            }
            if (isAscii) {
                return;
            }
            throw notTold(true, name);
        }

        /** `Executing::only_ascii` */
        void onlyAscii(byte[] bytes, String name) {
            if (encoding != null && !isAscii(bytes)) {
                throw wrong("not supported: characters other than ASCII in " + name + ", as the source is in " + encoding
                        + ", and the code page in which the database client takes the text of host variables is not known");
            }
        }

        /** `Executing::in_context` */
        void inContext(Sql s) {
            if (s.context == null) {
                sql(s);
                return;
            }
            Host h = s.context;
            long handle = handleOf(h);
            if (!"Context".equals(session.handles.get(handle))) {
                String text = shortly(s.text);
                throw wrong("not supported: " + text + ", as the runtime context in " + h.name
                        + " of CONTEXT USE is not allocated: the manual says that it has to be, but not what happens then (Pro*COBOL Programmer's Guide 10.2, 12-6, E-15)");
            }
            Contexted state = session.contexts.remove(handle);
            if (state == null) {
                state = new Contexted();
            }
            session.swapContext(state);
            context = handle;
            try {
                sql(s);
            } finally {
                context = 0;
                session.swapContext(state);
                session.contexts.put(handle, state);
            }
        }

        /** `Executing::handle_of`: the handle in a host variable of a handle. */
        long handleOf(Host h) {
            return handleIn(h.value.item);
        }

        /** `handle_in`: the handle in an item, a number for SQL-CONTEXT, else an address. */
        long handleIn(Place p) {
            CobolDescription.Kind kind = m.kind(p);
            if (kind.is == CobolDescription.Kind.Is.NUMBER) {
                BigInteger n = CobolDescription.toInteger(number(p));
                return n == null || n.signum() < 0 || n.bitLength() > 64 ? 0 : n.longValue();
            }
            if (kind.is == CobolDescription.Kind.Is.POINTER) {
                byte[] bytes = m.bytes(p);
                long out = 0;
                int n = Math.min(bytes.length, 8);
                for (int i = 0; i < n; i++) {
                    int b = kind.isLittle ? bytes[i] & 0xFF : bytes[bytes.length - 1 - i] & 0xFF;
                    out |= (long) b << 8 * i;
                }
                return out;
            }
            throw new IllegalStateException("a handle is a number or a pointer");
        }

        /** `Executing::put_handle` */
        void putHandle(Host h, long handle) {
            Place p = h.value.item;
            CobolDescription.Kind kind = m.kind(p);
            CobolDescription.Value value;
            if (kind.is == CobolDescription.Kind.Is.NUMBER) {
                value = CobolDescription.Value.number(new BigDecimal(new BigInteger(Long.toUnsignedString(handle))));
            } else if (kind.is == CobolDescription.Kind.Is.POINTER) {
                int size = Math.min(m.size(p), 8);
                byte[] bytes = new byte[size];
                for (int i = 0; i < size; i++) {
                    byte b = (byte) (handle >>> 8 * i);
                    bytes[kind.isLittle ? i : size - 1 - i] = b;
                }
                value = CobolDescription.Value.bytes(bytes);
            } else {
                throw new IllegalStateException("a handle is a number or a pointer");
            }
            setPlace(p, value);
        }

        /** `Executing::handle_statement`: ALLOCATE, FREE, CONTEXT ALLOCATE, CONTEXT FREE and ENABLE THREADS. */
        Result2 handleStatement(Sql s) {
            String text = shortly(s.text);
            switch (s.action.kind) {
                case "EnableThreads" -> {
                    if (session.threads) {
                        throw wrong("not supported: " + text + " for the second time: the manual says that it is executed only once, and that more than one is an error, but not which (Pro*COBOL Programmer's Guide 10.2, 12-6, E-27)");
                    }
                    if (session.executed) {
                        throw wrong("not supported: " + text + " after another executable SQL statement: the manual says that it must be before all others, but not what happens else (Pro*COBOL Programmer's Guide 10.2, 12-6, E-27)");
                    }
                    session.threads = true;
                }
                case "Allocate" -> {
                    for (Host h : eachOf(s, s.action.host)) {
                        session.lastHandle += 1;
                        long handle = session.lastHandle;
                        session.handles.put(handle, s.action.handleKind);
                        allocated(handle, s.action.handleKind);
                        putHandle(h, handle);
                        // With a database an internal LOB of ALLOCATE is empty there (13-5): it has an LOB of the database,
                        // which is of no table.
                        String allocated = s.action.handleKind;
                        if (lobsOnDatabase() && isLob(allocated) && !allocated.equals("Bfile")) {
                            if (session.database == null) {
                                session.database = CobolDatabase.open(description);
                            }
                            CobolDatabase.LobOp op = new CobolDatabase.LobOp("Initialize");
                            op.handle = handle;
                            op.lobKind = allocated;
                            LobResult r = onDatabase(s, op);
                            if (r.ending != null) {
                                Result2 failed = new Result2();
                                failed.ending = r.ending;
                                return failed;
                            }
                            setHeld(handle, true);
                        }
                    }
                }
                case "Free" -> {
                    String kind = s.action.handleKind;
                    for (Host h : eachOf(s, s.action.host)) {
                        long handle = handleOf(h);
                        if (!kind.equals(session.handles.get(handle))) {
                            String pages = kind.equals("Context") ? "E-15" : "E-37";
                            throw wrong("not supported: " + text + ", as " + h.name + " is not allocated: the manual says that it has to be, but not what happens then (Pro*COBOL Programmer's Guide 10.2, " + pages + ")");
                        }
                        session.handles.remove(handle);
                        session.locators.remove(handle);
                        session.rowids.remove(handle);
                        session.variables.remove(handle);
                        // And the cursor of the database which a block opened for it.
                        if (session.database != null) {
                            try {
                                session.database.close(CobolDatabase.variableCursor(handle));
                            } catch (CobolDatabase.Failed f) {
                                // As `let _ = db.close(..)`.
                            }
                            // And the LOB of the database of a locator.
                            try {
                                CobolDatabase.LobOp forget = new CobolDatabase.LobOp("Forget");
                                forget.handle = handle;
                                session.database.lob(forget);
                            } catch (CobolDatabase.Failed f) {
                                // As `let _ = db.lob(..)`.
                            }
                        }
                        if (kind.equals("Context")) {
                            session.contexts.remove(handle);
                            session.lastRowids.remove(handle);
                            putHandle(h, 0);
                        }
                    }
                }
                default -> throw new IllegalStateException("it is a statement of a handle");
            }
            return new Result2();
        }

        /** `Executing::sql` */
        void sql(Sql s0) {
            Result2 local = switch (s0.action.kind) {
                case "AllocateDescriptor", "DeallocateDescriptor", "SetDescriptor", "GetDescriptor" -> ansiStatement(s0);
                case "Allocate", "Free", "EnableThreads" -> handleStatement(s0);
                // A statement of LOBs reads or changes a LOB, so it needs a session (`loggedOff`).
                case "Lob" -> {
                    // Each takes AT (10.2, E-42 to E-50), whose database its session and its BFILEs are of.
                    takeAt(s0, s0.at);
                    Result2 off = loggedOff(s0, this.at == null ? null : this.at[1]);
                    yield off != null ? off : lobStatement(s0);
                }
                default -> null;
            };
            if (local != null) {
                endedHere(s0, local);
                return;
            }
            Sql s = s0;
            if (s0.through != null) {
                String arrays;
                if (s0.action.is("Fetch") && s0.action.isRowset) {
                    arrays = "All";
                } else if (s0.action.is("Fetch")) {
                    arrays = "First";
                } else if (s0.action.is("ExecutePrepared") && s0.rows != null) {
                    arrays = "Counted";
                } else {
                    arrays = "None";
                }
                List<Host> hosts = inSqlda(s0.through, arrays);
                Long most = null;
                for (Host h : hosts) {
                    if (h.occurs != null) {
                        most = most == null ? h.occurs : Math.min(most, h.occurs);
                    }
                }
                SqlRows rows = s0.rows;
                if (most != null) {
                    rows = new SqlRows();
                    rows.most = most;
                    rows.wanted = s0.rows == null ? null : s0.rows.wanted;
                }
                s = s0.copy();
                if (s0.throughIsInto) {
                    s.into = hosts;
                } else {
                    List<Host> all = new ArrayList<>(s0.uses);
                    all.addAll(hosts);
                    s.uses = all;
                }
                s.rows = rows;
                s.through = null;
            }
            Result2 none = noneProcessed(s);
            if (none != null) {
                endedHere(s, none);
                return;
            }
            CobolDescription.Description description = this.description;
            // The codes of the characters of the text which it sends (`Sql::codes`): a text of dynamic SQL has its own.
            textCodes = s.codes;
            textNotKnown = s.bytesNotKnown;
            String dynamic = null;
            if (s.action.is("Prepare") || s.action.is("ExecuteImmediate")) {
                textCodes = new Codes();
                dynamic = statementText(s, s.action.from, textCodes);
            }
            // An answer cannot stand for SET OPTION, which sets what the statements after it go by.
            if (dynamic != null && s.openEsql != null) {
                List<String> w = CobolDescription.words(dynamic);
                if (w.size() >= 2 && w.get(0).equals("SET") && w.get(1).equals("OPTION")) {
                    throw wrong("not supported yet: " + (s.action.is("Prepare") ? "PREPARE" : "EXECUTE IMMEDIATE")
                            + " of SET OPTION, which is done only as a static statement (SET OPTION, zao1742952516965 of Visual COBOL 12.0): " + shortly(s.text));
                }
            }
            Long used;
            if (s.rows == null || s.action.is("Fetch")) {
                used = null;
            } else if (!s.into.isEmpty()) {
                used = null;
            } else {
                used = rowCount(s, null);
            }
            List<CobolDescription.Pair<String, String>> values = hostValues(s.uses, used);
            String other = null;
            switch (s.action.kind) {
                case "ExecuteImmediate" -> other = dynamic;
                case "Prepare" -> {
                    // PREPARE of Pro*COBOL parses the text at the database, or executes a data definition statement.
                    if (s.describes != null || dynamic != null && parsesAtPrepare(s, dynamic)) {
                        other = dynamic;
                    }
                }
                case "ExecutePrepared", "Describe" -> {
                    if (!unconnected(s.action.name)) {
                        if (isUnparsed(s, s.action.name)) {
                            break;
                        }
                        Prepared p = prepared(s.action.name);
                        other = p.text();
                        textCodes = p.codes();
                        textNotKnown = p.notKnown();
                    }
                }
                case "Open" -> {
                    List<Host> own = s.uses;
                    if (s.rows != null && s.rows.wanted != null && s.rows.wanted.host != null && !s.uses.isEmpty()) {
                        own = s.uses.subList(0, s.uses.size() - 1);
                    }
                    Query q = cursor().query;
                    if (q.prepared != null && (unconnected(q.prepared) || isUnparsed(s, q.prepared))) {
                        // -19701 (`withoutAnAnswer`), or `notParsed`
                    } else if (q.prepared != null) {
                        Prepared p = prepared(q.prepared);
                        other = p.text();
                        textCodes = p.codes();
                        textNotKnown = p.notKnown();
                    } else if (own.isEmpty()) {
                        List<Host> read = q.uses;
                        // The result of a stored procedure of OpenESQL, which only comes back, is not read.
                        String result = s.openEsql != null && isOpenEsqlCall(q.text) ? resultOfCall(q.text) : null;
                        if (result != null) {
                            read = q.uses.stream().filter(h -> !sameIgnoringCase(withoutColons(h.name), result)).toList();
                        }
                        values.addAll(hostValues(read, null));
                        other = q.text;
                    } else {
                        String name = cursor().name;
                        List<String> declared = program.declared;
                        if (declared == null) {
                            throw wrong("the declaration of the cursor " + name + " is not found");
                        }
                        if (declared.size() != own.size()) {
                            throw wrong("not supported: OPEN " + name + " with " + own.size() + " host variables in USING, but its query has " + declared.size());
                        }
                        java.util.Iterator<CobolDescription.Pair<String, String>> givenValues = values.iterator();
                        List<CobolDescription.Pair<String, String>> renamed = new ArrayList<>();
                        all:
                        for (int k = 0; k < declared.size(); k++) {
                            String declaredName = declared.get(k);
                            Host h = own.get(k);
                            long count = h.occurs != null ? (used == null ? 1 : used) : 1;
                            for (long i = 1; i <= count; i++) {
                                if (!givenValues.hasNext()) {
                                    break;
                                }
                                CobolDescription.Pair<String, String> v = givenValues.next();
                                String n = h.occurs != null ? declaredName + "(" + i + ")" : declaredName;
                                renamed.add(new CobolDescription.Pair<>(n, v.second));
                            }
                            if (false) {
                                break all;
                            }
                        }
                        givenValues.forEachRemaining(renamed::add);
                        values = renamed;
                        other = q.text;
                    }
                }
                default -> {
                }
            }
            CobolDescription.Pair<String, String> atValue = takeAt(s, s.action.is("Open") ? cursor().at : s.at);
            if (atValue != null) {
                values.add(atValue);
            }
            // After RELEASE only CONNECT begins a session again (`loggedOff`). FETCH, CLOSE and GET NEXT RESULT SET have no AT:
            // they are at the database of their cursor, which OPEN took (3-5).
            String sessionAt = s.action.is("Fetch") || s.action.is("Close") || s.action.is("NextResultSet") ? cursorDatabase() : this.at == null ? null : this.at[1];
            List<String> leading = CobolDescription.words(s.text);
            if (leading.isEmpty() || !leading.get(0).equals("CONNECT")) {
                Result2 off = loggedOff(s, sessionAt);
                if (off != null) {
                    prepareFailed(s);
                    endedHere(s, off);
                    return;
                }
            }
            notFreed(s);
            Result2 closedHere = notClosed(s);
            if (closedHere != null) {
                endedHere(s, closedHere);
                return;
            }
            // OPEN of a statement which is no query executes it, as EXECUTE does.
            Sql executed = executedByOpen(s, other);
            boolean opens = executed != null;
            if (opens) {
                s = executed;
            }
            Result2 notParsed = notParsed(s);
            if (notParsed != null) {
                if (opens && notParsed.ending.code >= 0) {
                    openedByExecution(s);
                }
                endedHere(s, notParsed);
                return;
            }
            Result2 noQuery = executesQuery(s, other);
            if (noQuery != null) {
                endedHere(s, noQuery);
                return;
            }
            Result2 noDescriptor = noDescriptor(s);
            if (noDescriptor != null) {
                if (opens || s.action.is("Open")) {
                    openFailed();
                }
                endedHere(s, noDescriptor);
                return;
            }
            // What the database does not parse at PREPARE needs a connection too (3-1).
            if (s.oracle != null && s.action.is("Prepare") && other == null && notConnected()) {
                prepareFailed(s);
                endedHere(s, settled(-1012, CobolDatabase.stateOfOra(1012), NOT_LOGGED_ON));
                return;
            }
            // Whether this PREPARE executes a data definition statement.
            boolean defines = s.action.is("Prepare") && s.oracle != null && other != null && definesAtPrepare(other);
            Long forRows = s.rows != null && s.rows.wanted != null ? sqlNumber(s.rows.wanted) : null;
            List<String> inputs = binds(other == null ? "" : other).first;
            boolean isDynamic = s.action.is("ExecutePrepared") || s.action.is("Open") && cursor().query.prepared != null;
            if (s.usingAnsi != null) {
                if (s.action.is("Open") && cursor().query.prepared == null) {
                    throw wrong("not supported: " + shortly(s.text) + ", as its cursor is not declared for a prepared statement (Pro*COBOL Programmer's Guide 10.2, 10-18)");
                }
                values = ansiValues(s, other == null ? "" : other, inputs, forRows);
            } else if (s.usingOracle != null) {
                if (s.action.is("Open") && cursor().query.prepared == null) {
                    throw wrong("not supported: " + shortly(s.text) + ", as its cursor is not declared for a prepared statement (Pro*COBOL Programmer's Guide 11-22)");
                }
                values = oracleValues(s, other == null ? "" : other, used);
            } else if (s.oracle != null && isDynamic && !inputs.isEmpty() && s.uses.isEmpty()) {
                throw wrong(refusedAt("USQ123", "not supported: " + shortly(s.text) + ", as the statement has bind variables but no USING: the manual says that this is an error at runtime, but not which (Pro*COBOL Programmer's Guide 10.2, 10-18)"));
            }
            if (s.oracle != null && isDynamic) {
                returningInto(s, other == null ? "" : other, forRows);
                // "Each place-holder ... must correspond to a host variable in the USING clause" (9-11), also where the answers tell what
                // the statement gives. Of a text known in part it is not known (`notKnown`).
                // With a descriptor or an SQLDA, whose items are counted before, a host variable is only that of FOR.
                if (s.usingAnsi == null && s.usingOracle == null && !s.uses.isEmpty() && other != null && other.indexOf('\uFFFC') < 0) {
                    List<String> names = CobolDatabase.boundDynamic(other).second;
                    if (names.size() != s.uses.size()) {
                        throw wrong(refusedAt("USQ123", notOneForOne(other, names, s.uses, shortly(s.text))));
                    }
                }
            }
            String executes = switch (s.action.kind) {
                case "ExecuteImmediate", "ExecutePrepared" -> other;
                case "Fetch" -> {
                    Open o = session.open.get(cursorKey());
                    yield o == null ? null : o.text;
                }
                default -> null;
            };
            boolean partial = other != null && other.indexOf('\uFFFC') >= 0;
            seen = new Seen();
            seen.dynamic = dynamic;
            seen.executes = executes;
            seen.values = withoutPasswords(s.text, values);
            if (s.oracle != null && !partial && !s.uses.isEmpty() && other != null) {
                seen.values = withoutUsedPasswords(other, CobolDatabase.boundDynamic(other).second, s.uses, seen.values);
            }
            seen.partial = partial;
            if (partial) {
                // What it does is not known: it may lock rows (`copiedInto`, T0508).
                if (s.oracle != null) {
                    lockMayBeHeld();
                }
                session.cutByBlock = null;
                session.flagsNotKnown = null;
                notKnown(s, other);
                return;
            }
            session.unknown = null;
            session.cutByBlock = null;
            session.flagsNotKnown = null;
            sourceBytesKept(s);
            textInNlsLang(s);
            if (s.oracle != null) {
                locatorsOfSession(s, other, used);
                boolean dynamicText = defines || s.action.is("ExecuteImmediate") || s.action.is("ExecutePrepared");
                List<String> w = CobolDescription.words(!dynamicText ? s.text : other == null ? "" : other);
                boolean commits = !w.isEmpty() && w.get(0).equals("COMMIT") && !w.contains("FORCE") || definition(w) != null;
                if (commits) {
                    beforeCommit(s);
                }
            }
            // Only the database tells whether it executes this; an answer cannot stand for it.
            if (s.forTheDatabase != null && !toTheDatabase(s, other)) {
                throw wrong("not supported without a database: " + shortly(s.text) + ", as " + s.forTheDatabase
                        + ", of which the manual tells nothing, so only the database of [database] decides");
            }
            if (s.openEsql != null) {
                String why = autocommitRefused(s.text);
                if (why != null) {
                    throw wrong("not supported: " + shortly(s.text) + ", " + why);
                }
            }
            String[] setting = dateSetting(s);
            preparing = s.action.is("Prepare") ? dynamic : null;
            Result2 result = answered(s, other, values);
            byDatabase = result.ending.fromDatabase;
            if (s.refusedByDatabase != null && result.ending.code >= 0) {
                int code = result.ending.code;
                String from = "SQL Language Reference 23, CREATE VIEW and DELETE";
                throw wrong("the answer gives SQLCODE " + code + ", but the database refuses this statement, as " + s.refusedByDatabase + " (" + from + "), so it has to be an error: " + shortly(s.text));
            }
            if (s.oracle != null && result.ending.message == null && result.ending.code == notFound(description, s)) {
                result.ending.message = "ORA-01403: no data found";
            }
            if (result.ending.message != null) {
                session.lastMessage = result.ending.message;
            }
            String parsed = switch (s.action.kind) {
                case "Prepare", "ExecuteImmediate" -> dynamic != null ? dynamic : other != null ? other : s.text;
                case "ExecutePrepared", "Describe", "Open" -> other != null ? other : s.text;
                default -> s.text;
            };
            session.lastStatement = parsed;
            session.lastStatementCode = sqlFunctionCode(parsed);
            session.lastStatementCodes = textCodes;
            session.lastStatementNotKnown = textNotKnown;
            this.parsed = parsed;
            truncated = false;
            if (!s.into.isEmpty()) {
                boolean isTable = s.into.stream().anyMatch(h -> h.occurs != null);
                // A row which has another number of columns than there are host variables: "The number of items returned is the lesser of the
                // two", with SQLWARN3 (Pro*COBOL Programmer's Guide 10.2, 8-9).
                boolean isWider = false;
                for (List<CobolDescription.Cell> r : result.rows) {
                    isWider |= r.size() > s.into.size();
                }
                if (s.oracle != null && isWider && !result.ending.warnings.contains(3)) {
                    result.ending.warnings.add(3);
                }
                // What is refused in any row is refused before a host variable gets anything, up to where Pro*COBOL stops.
                int put = ALL_PUT;
                for (int k = 0; k < result.rows.size() && put == ALL_PUT; k++) {
                    put = putRow(s, isTable ? Long.valueOf(k + 1) : null, result.rows.get(k), true);
                }
                put = ALL_PUT;
                noNumber = null;
                int at = 0;
                while (at < result.rows.size() && put == ALL_PUT) {
                    put = putRow(s, isTable ? Long.valueOf(at + 1) : null, result.rows.get(at), false);
                    at++;
                }
                if (nullOfOpenEsql) {
                    nullOfOpenEsql = false;
                    result = nullFetched(s, result);
                } else if (put == NULL_PUT) {
                    List<Integer> warnings = result.ending.warnings;
                    result = nullWithoutIndicator(s);
                    result.ending.warnings = warnings;
                } else if (put != ALL_PUT) {
                    // "Processing stops at the row that caused the error, so SQLERRD(3) gives the number of rows processed successfully" (7-6):
                    // with those of the FETCHes before, a running total (8-6). For others than host tables it is undefined after an error
                    // (8-9), the point USQ118 (`oracleCount`).
                    Result2 r = new Result2();
                    r.count = result.count == null || !isTable ? null : Integer.valueOf(result.count - (result.rows.size() - (at - 1)));
                    r.ending = put == NO_NUMBER ? noNumber : tooLarge(put);
                    r.ending.warnings = result.ending.warnings;
                    r.ending.fromDatabase = result.ending.fromDatabase;
                    result = r;
                    stoppedAtARow(s);
                }
            }
            if (s.intoAnsi != null && s.oracle != null) {
                if (!ansiPutRows(s, result.rows, forRows)) {
                    result = nullWithoutIndicator(s);
                }
            }
            if (s.intoOracle != null) {
                boolean isTable = s.rows != null;
                boolean isNull = false;
                // As for host variables: first what is refused in any row.
                for (boolean isCheck : new boolean[] {true, false}) {
                    for (int i = 0; i < result.rows.size(); i++) {
                        if (!oraclePutRow(s, isTable ? Long.valueOf(i + 1) : null, result.rows.get(i), isCheck)) {
                            isNull = true;
                            break;
                        }
                    }
                }
                if (isNull) {
                    result = nullWithoutIndicator(s);
                }
            }
            int code = result.ending.code;
            if (setting != null && code >= 0) {
                session.sourceDates.computeIfAbsent(program.source, k -> new DateOptions()).set.put(setting[0], setting[1]);
                session.runDates.set.put(setting[0], setting[1]);
            }
            if (s.openEsql != null && code >= 0 && asksForTraces(s.text)) {
                warnOfTraces();
            }
            List<String> what0 = s.action.is("Prepare") || s.action.is("Describe") ? CobolDescription.words(s.text) : CobolDescription.words(other != null ? other : s.text);
            List<String> what = withoutCount(what0);
            Integer ofInsert = rowsOfInsert(what);
            if (used != null && code == 0 && ofInsert != null) {
                if (result.isOther || result.ending.rows == null) {
                    result.ending.rows = (int) (long) used * ofInsert;
                }
            }
            // The ROWID of the last row which it inserted, updated or selected, in its runtime context, which CALL
            // "SQLROWIDGET" gives (4-27). That of a statement which found no row, or ended with an error, the manual does
            // not tell.
            if (s.oracle != null) {
                String verb = what.isEmpty() ? "" : what.get(0);
                boolean ofRows = s.action.is("Fetch") || s.action.is("FetchVariable") || List.of("INSERT", "UPDATE", "DELETE", "MERGE", "SELECT").contains(verb);
                if (ofRows || result.ending.rowid != null) {
                    String text = shortly(s.text);
                    LastRowid last;
                    if (code < 0) {
                        last = new LastRowid(null, text + ", which ended with an error");
                    } else if (code == notFound(description, s)) {
                        last = new LastRowid(null, text + ", which found no row");
                    } else if (result.ending.rowid != null) {
                        last = new LastRowid(result.ending.rowid, null);
                    } else if (description.database != null && description.database.connect() != null) {
                        // ODPI-C gives the ROWID of the last row which INSERT, UPDATE or DELETE changed (OCI_ATTR_ROWID). The JDBC
                        // driver gives it only for INSERT ... VALUES and UPDATE (CobolDatabase.wantsGeneratedKeys), not for DELETE,
                        // INSERT ... SELECT, RETURNING or a block of PL/SQL; then there is none, as with a database which gave none.
                        last = new LastRowid(null, text + ", for which the database gave no ROWID, as the JDBC driver gives the ROWID only after INSERT ... VALUES and UPDATE");
                    } else if (description.database != null) {
                        last = new LastRowid(null, text + ", for which the database gave no ROWID");
                    } else {
                        last = new LastRowid(null, text + ", whose answer in the description of the input has no `rowid`");
                    }
                    session.lastRowids.put(context, last);
                }
            }
            if (s.describes != null && code >= 0) {
                if (result.columns == null) {
                    throw wrong("the description of the input needs an answer with `columns` for " + shortly(s.text));
                }
                describe(s.describes, result.columns);
            }
            if (s.describesAnsi != null && code >= 0) {
                Result2 error = ansiDescribe(s, s.describesAnsi, s.describesAnsiIsInput, other == null ? "" : other, result.columns);
                if (error != null) {
                    result = error;
                }
            }
            if (s.describesOracle != null && code >= 0) {
                oracleDescribe(s, other == null ? "" : other, result.columns);
            }
            mapErrors(s, result.ending);
            List<FlagsInDoubt> doubts = flagsInDoubt(s, result.ending);
            tell(result, what, s, doubts);
            boolean warned = s.oracle != null && (truncated || !result.ending.warnings.isEmpty());
            session.outcome = outcome(description, s, result.ending, warned);
            if (s.action.is("Prepare") && s.oracle != null && code < 0) {
                prepareFailed(s);
            } else if (s.action.is("Prepare")) {
                Key key = new Key(program.source, s.action.name);
                session.freed.remove(key);
                session.unparsed.remove(key);
                session.defined.remove(key);
                session.ended.remove(key);
                session.released.remove(key);
                if (defines) {
                    session.defined.put(key, new Defined());
                }
                if (s.oracle != null) {
                    preparedAgain(s.action.name);
                }
                if (dynamic != null && code >= 0) {
                    session.preparedAt.put(key, this.at == null ? null : this.at[1]);
                    session.prepared.put(key, new Prepared(dynamic, textCodes, textNotKnown));
                } else {
                    session.preparedAt.remove(key);
                    session.prepared.remove(key);
                }
            }
            // A statement which may have locked rows (T0508; `copiedInto`).
            if (s.oracle != null && !cannotLock(what)) {
                lockMayBeHeld();
            }
            String first = what.isEmpty() ? "" : what.get(0);
            String definition = s.oracle != null ? definition(defines ? CobolDescription.words(other) : what) : null;
            String endedBy;
            if (s.oracle != null && code == -2091) {
                // "transaction rolled back" (Database Error Messages 19, 73-63).
                endedBy = "ROLLBACK";
            } else if (definition != null) {
                endedBy = definition;
            } else if (code < 0) {
                endedBy = null;
            } else if (first.equals("COMMIT") && !what.contains("FORCE")) {
                endedBy = "COMMIT";
            } else if (first.equals("ROLLBACK") && !what.contains("SAVEPOINT") && !what.contains("TO") && !what.contains("FORCE")) {
                endedBy = "ROLLBACK";
            } else {
                endedBy = null;
            }
            if (endedBy != null) {
                String database = this.at == null ? null : this.at[1];
                session.closesCursors(endedBy, endedBy.equals("ROLLBACK"), s.oracle, s.openEsql, true, database);
                transactionEnded(database, endedBy.equals("ROLLBACK"));
            }
            if (s.oracle != null && endedBy == null) {
                String database = this.at == null ? null : this.at[1];
                if (code != -6550 && blockEndsTransaction(what)) {
                    session.scrolledMayHaveEnded(database, "a block of PL/SQL with COMMIT, ROLLBACK or a data definition statement in its text", true);
                } else if (List.of("BEGIN", "DECLARE", "CALL").contains(first) || first.equals("EXECUTE") && what.size() > 1 && List.of("BEGIN", "DECLARE").contains(what.get(1))
                        || first.equals("ROLLBACK") && !what.contains("FORCE")) {
                    session.scrolledMayHaveEnded(database, shortly(s.text), false);
                }
            }
            if (s.oracle != null) {
                String by;
                if (code == -2091) {
                    by = "the rollback of ORA-02091";
                } else if (endedBy != null) {
                    by = endedBy;
                } else if (code != -6550 && blockEndsTransaction(what)) {
                    by = "a block of PL/SQL with COMMIT, ROLLBACK or a data definition statement in its text";
                } else if (code >= 0 && first.equals("REQUEST") && what.contains("END")) {
                    by = "REQUEST END";
                } else {
                    by = null;
                }
                if (by != null) {
                    statementsEnded(this.at == null ? null : this.at[1], by, s.oracle.mode.equals("Ansi"), s.action.is("Prepare") ? new Key(program.source, s.action.name) : null);
                }
            }
            if (s.openEsql != null) {
                if (code >= 0) {
                    connectionsAfter(s, what, values);
                }
                autocommits(s.openEsql, what, code, endedBy != null);
            }
            if (s.oracle != null && first.equals("REQUEST") && code >= 0) {
                String by = what.contains("BEGIN") ? "REQUEST BEGIN" : "REQUEST END";
                if (lobIsOpen()) {
                    String why = "which may roll back the transaction or replace the connection (Pro*COBOL Programmer's Guide 26, 5.10), and ROLLBACK discards an open LOB (10.2, 13-9), but whether that happens only the database knows";
                    throw wrong("not supported: " + by + " while a LOB is open, " + why);
                }
                String database = this.at == null ? null : this.at[1];
                OracleOptions oracle = by.equals("REQUEST BEGIN") ? null : s.oracle;
                session.closesCursors(by, true, oracle, null, true, database);
                transactionEnded(database, false);
                // REQUEST BEGIN replaces the connection only when it cannot be used (26, 5.10); else the transaction goes on, with the
                // rows it locked: whether one is locked only the database knows (T0523). REQUEST END rolls it back.
                if (by.equals("REQUEST BEGIN")) {
                    lockMayBeHeld();
                }
            }
            // A session of the database begins with CONNECT and ends with COMMIT or ROLLBACK ... RELEASE; REQUEST BEGIN may
            // replace it (26, 5.10): what FILE CLOSE ALL depends on (`sessionChanged`).
            if (s.oracle != null && code >= 0) {
                String database = this.at == null ? null : this.at[1];
                if (first.equals("CONNECT")) {
                    sessionChanged(database, "Began");
                } else if ((first.equals("COMMIT") || first.equals("ROLLBACK")) && what.contains("RELEASE")) {
                    frees(database);
                    sessionChanged(database, "Ended");
                } else if (first.equals("REQUEST") && what.contains("BEGIN")) {
                    sessionChanged(database, "Maybe");
                }
            }
            if (opens && code >= 0) {
                openedByExecution(s);
            }
            // Executed with RELEASE_CURSOR=YES: "the parsed statement lost" (Pro*COBOL Programmer's Guide 10.2, C-8), whether it ended well or
            // not. That of a cursor is lost with its CLOSE, or with an OPEN which ended with an error, after which none is open. A data
            // definition statement is executed by PREPARE (USQ122).
            String ran = s.action.is("ExecutePrepared") && (!opens || code < 0) ? s.action.name : s.action.is("Open") && code < 0 ? cursor().query.prepared : null;
            if (ran != null && code != -1012 && releases(s)) {
                Key ranAs = new Key(program.source, ran);
                if (!session.defined.containsKey(ranAs)) {
                    session.released.add(ranAs);
                }
            }
            if (s.oracle != null && code < 0 && (opens || s.action.is("Open"))) {
                openFailed();
            }
            if (seen != null) {
                seen.code = code;
            }
        }

        /**
         * `Executing::executed_by_open`: OPEN of a cursor of a prepared statement which is no query, as the EXECUTE of that statement:
         * "With non-queries, OPENing the cursor executes the dynamic SQL statement" (Pro*COBOL Programmer's Guide 10.2, 11-22); null for a
         * query.
         */
        private Sql executedByOpen(Sql s, String other) {
            if (s.oracle == null || !s.action.is("Open") || other == null || cursor().query.prepared == null) {
                return null;
            }
            // Of a text known only in part OPEN tells that (`notKnown`): it may be a query.
            if (CobolDescription.words(other).isEmpty() || isQuery(other) || other.indexOf('\uFFFC') >= 0) {
                return null;
            }
            Sql e = s.copy();
            e.action = new Action();
            e.action.kind = "ExecutePrepared";
            e.action.name = cursor().query.prepared;
            e.at = cursor().at;
            return e;
        }

        /** `Executing::opened_by_execution`: the cursor is open after `executed_by_open`, and has no rows. */
        private void openedByExecution(Sql s) {
            Key key = cursorKey();
            if (session.database != null) {
                try {
                    session.database.close(cursorName(context, key));
                } catch (CobolDatabase.Failed f) {
                    // As `let _ = db.close(..)`.
                }
            }
            Open open = new Open();
            open.statement = cursor().query.prepared;
            open.rows = List.of();
            open.at = new ArrayList<>(List.of(At.row(0)));
            open.size = 1;
            open.holds = cursor().holds;
            open.database = this.at == null ? null : this.at[1];
            open.executed = true;
            open.releases = releases(s);
            session.closed.remove(key);
            session.open.put(key, open);
        }

        /**
         * `Executing::take_at`: {@code this.at} of the database of AT {@code at}, if any: its name as it is written, or the characters of
         * its host variable, whose name and value are given back for the values of the statement (null otherwise).
         */
        CobolDescription.Pair<String, String> takeAt(Sql s, SqlText at) {
            if (at == null) {
                this.at = null;
                return null;
            }
            if (at.literal != null) {
                this.at = new String[] {"AT " + at.literal, at.literal};
                return null;
            }
            String name = hostValue(at.host);
            if (name == null) {
                throw wrong("the database of AT " + at.host.name + " is NULL: " + shortly(s.text));
            }
            String named = trim(name).toUpperCase(Locale.ROOT);
            // An empty name is the default connection (Pro*COBOL Programmer's Guide 10.2, E-56).
            this.at = s.oracle != null && named.isEmpty() ? null : new String[] {"AT " + at.host.name, named};
            return new CobolDescription.Pair<>(at.host.name, name);
        }

        /** `Executing::cursor_database`: the database of the cursor of FETCH, CLOSE or GET NEXT RESULT SET, null for the default one. */
        String cursorDatabase() {
            Open o = session.open.get(cursorKey());
            if (o != null) {
                return o.database;
            }
            SqlText at = cursor().at;
            return at != null && at.literal != null ? at.literal : null;
        }

        /**
         * `Executing::date_setting` and `date_options::asked`: the option and the value which SET OPTION of dates and times of OpenESQL sets
         * when it ends well (SET OPTION, zao1742952516965 of Visual COBOL 12.0), or null for another statement. Refused before anything of
         * it runs: the points USQ099, DEFAULT where the directive gave another format than its default, and USQ100, TIME EXTERNAL; and
         * what the pages do not have.
         */
        private String[] dateSetting(Sql s) {
            if (directives == null || !s.action.is("Execute")) {
                return null;
            }
            List<String> w = CobolDescription.words(s.text);
            if (w.size() < 3 || !w.get(0).equals("SET") || !w.get(1).equals("OPTION")
                    || !List.of("DATE", "TIME", "DATEDELIM", "TIMEDELIM", "TSTAMPSEP", "DETECTDATE").contains(w.get(2))) {
                return null;
            }
            String page = "zao1742952516965 of Visual COBOL 12.0";
            String name = w.get(2);
            String text = shortly(s.text);
            int from = 3;
            while (from < w.size() && w.get(from).equals("=")) {
                from++;
            }
            if (from < w.size() && w.get(from).equals(":")) {
                throw wrong("not supported: SET OPTION " + name + " with a host variable, which its page has for APPLICATION, HOST, LOGINTIME and QUERYTIME (" + page + "): " + text);
            }
            String one = from + 1 == w.size() ? w.get(from) : "";
            String value;
            if (name.equals("DATE") || name.equals("TIME")) {
                boolean date = name.equals("DATE");
                switch (one) {
                    case "ODBC", "JIS" -> value = date ? "Iso" : "Odbc";
                    case "ISO" -> value = date ? "Iso" : "Dots";
                    case "EUR" -> value = date ? "Eur" : "Dots";
                    case "USA" -> value = "Usa";
                    case "DEFAULT" -> {
                        value = date ? directives.date : directives.time;
                        if (!value.equals(date ? "Iso" : "Odbc")) {
                            Unspecified.Decision d = decide("USQ099");
                            if (d == null || !d.accepted) {
                                throw wrong(refusedAt("USQ099", "not supported: SET OPTION " + name + " DEFAULT where the directive " + name
                                        + " gives another format than its default ODBC, as no page says whether DEFAULT is that of the directive or ODBC (" + page + "; "
                                        + (date ? "DATE, gxg1742952483267" : "TIME, lnr1742952483182") + "): " + text));
                            }
                            noted(d);
                        }
                    }
                    case "EXTERNAL" -> {
                        if (date) {
                            throw wrong("not supported: SET OPTION DATE EXTERNAL, the format of NLS_DATE_FORMAT and NLS_TIMESTAMP_FORMAT of Oracle (DATE, gxg1742952483267 of Visual COBOL 12.0), which is no database of OpenESQL here: " + text);
                        }
                        throw wrong(refusedAt("USQ100", "not supported: SET OPTION TIME EXTERNAL, which the page of SET OPTION draws (" + page
                                + ") and that of TIME does not have (lnr1742952483182), so no page says which format it is: " + text));
                    }
                    default -> throw wrong("not supported: SET OPTION " + name + " with a value which its page does not have (" + page + "): " + text);
                }
            } else if (name.equals("DETECTDATE")) {
                switch (one) {
                    case "CLIENT" -> value = "true";
                    case "OFF" -> value = "false";
                    case "SERVER" -> throw wrong("not supported: SET OPTION DETECTDATE SERVER with the answers of a description, as it asks the database which host variables are for columns of dates and times (DETECTDATE, xcz1742952523748 of Visual COBOL 12.0), which they do not tell: " + text);
                    default -> throw wrong("not supported: SET OPTION " + name + " with a value which its page does not have (" + page + "): " + text);
                }
            } else {
                value = character(s.text, w.subList(from, w.size()));
                if (value == null) {
                    throw wrong("not supported: SET OPTION " + name + " with other than one character, which its page has (" + page + "): " + text);
                }
            }
            return new String[] {name, value};
        }

        /** `date_options::character`: the one character of a literal, or the one as the statement writes it; null if it is not one. */
        private static String character(String text, List<String> value) {
            String word = String.join("", value);
            if (word.startsWith("'") || word.startsWith("\"")) {
                // `words` ends a literal at each of its quotes, so a doubled quote is between two words which stand together.
                String q = word.substring(0, 1);
                if (!text.contains(word)) {
                    return null;
                }
                List<String> parts = new ArrayList<>();
                for (String w : value) {
                    if (w.length() < 2 || !w.startsWith(q) || !w.endsWith(q)) {
                        return null;
                    }
                    parts.add(w.substring(1, w.length() - 1));
                }
                String inner = String.join(q, parts);
                return inner.length() == 1 ? inner : null;
            }
            if (word.length() != 1) {
                return null;
            }
            for (int i = text.length() - 1; i >= 0; i--) {
                if (text.substring(i, i + 1).equalsIgnoreCase(word)) {
                    return text.substring(i, i + 1);
                }
            }
            return null;
        }

        /** `Executing::dates_of_the_source`: a date, a time or a timestamp which SET OPTION of another source file would make another, the point USQ098. */
        private void datesOfTheSource(String name, String what) {
            Unspecified.Decision d = decide("USQ098");
            if (d == null || !d.accepted) {
                throw wrong(refusedAt("USQ098", "not supported: a date, a time or a timestamp " + what + " " + (name.startsWith(":") ? name.substring(1) : name)
                        + ", for which SET OPTION in another source file of the run unit set another DATE, TIME, DATEDELIM, TIMEDELIM, TSTAMPSEP or DETECTDATE than there is in this one,"
                        + " as no page says whether SET OPTION is for its source file, as the directives are, or for the run unit (SET OPTION, zao1742952516965 of Visual COBOL 12.0)"));
            }
            noted(d);
        }

        /** What a date is shown as, or why it is not, for a comparison of the two. */
        private static String shownOrWhy(CobolDescription.Datetime d, OpenEsqlOptions o) {
            try {
                return shownDatetime(d, o);
            } catch (CobolDescription.Why why) {
                return "why " + why.getMessage();
            }
        }

        /**
         * `Executing::none_processed`: OpenESQL with FOR :host_integer of 0 or less, for which no rows are processed (BKDBDBHOSTU002 of
         * Visual COBOL 11.0), so nothing is executed; which SQLCODE it gives no page says, the point USQ103. Null where there are rows to
         * process, and for a FETCH of a cursor which is not open.
         */
        private Result2 noneProcessed(Sql s) {
            if (s.openEsql == null || s.rows == null || s.rows.wanted == null) {
                return null;
            }
            if (s.action.is("Fetch")) {
                Open o = session.open.get(cursorKey());
                if (o == null || o.endedBy != null) {
                    return null;
                }
            }
            long n = sqlNumber(s.rows.wanted);
            if (n > 0) {
                return null;
            }
            Unspecified.Decision d = decide("USQ103");
            if (d == null || !d.accepted) {
                throw wrong(refusedAt("USQ103", "not supported: FOR with the value " + n + ", with which no rows are processed (BKDBDBHOSTU002 of Visual COBOL 11.0), as no page of OpenESQL gives the SQLCODE of a statement which processes none for that: "
                        + shortly(s.text)));
            }
            noted(d);
            Result2 r = new Result2();
            r.ending.code = 100;
            r.ending.state = "02000";
            r.ending.rows = 0;
            r.count = 0;
            return r;
        }

        /**
         * `Executing::ended_here`: the end of a statement which got {@code result} without the answers and the database: one which only
         * changes a descriptor of ANSI dynamic SQL or a handle, a statement of LOBs, or one after RELEASE ({@code loggedOff}).
         */
        void endedHere(Sql s, Result2 result) {
            List<String> what = CobolDescription.words(s.text);
            seen = new Seen();
            session.unknown = null;
            session.cutByBlock = null;
            session.flagsNotKnown = null;
            mapErrors(s, result.ending);
            tell(result, what, s, List.of());
            session.outcome = outcome(description, s, result.ending, false);
        }

        /** `NOT_LOGGED_ON` of sql.rs: the text of ORA-01012 in Oracle Database Error Messages 8.0.5 (15-73), 19 and 21 (72-15). */
        private static final String NOT_LOGGED_ON = "ORA-01012: not logged on";

        /**
         * `Executing::logged_off`: Pro*COBOL, a statement at the database {@code at} (AT, null for the default one) of the runtime context,
         * after COMMIT or ROLLBACK ... RELEASE logged off that database (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12) and before CONNECT:
         * a program must log on before it queries or changes data (3-1), but no page says what such a statement gives, so it is the point
         * USQ067, refused before anything is sent; with unguaranteed it ends with ORA-01012 and executes nothing (with NLS_LANG in
         * AMERICAN only). Null when the session is there. CONNECT, ALLOCATE, FREE, CONTEXT ALLOCATE and FREE, ENABLE THREADS and the
         * statements of descriptors of ANSI dynamic SQL do not ask (Table E-2; before CONNECT in the examples of 12-8, and ENABLE THREADS is the first executable statement, 12-6).
         */
        Result2 loggedOff(Sql s, String at) {
            if (s.oracle == null || !session.filesReleased.contains(fileSession(at))) {
                return null;
            }
            String place = "not supported: " + shortly(s.text) + ", as COMMIT or ROLLBACK ... RELEASE logged off the database (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12) and no CONNECT followed: a program must log on before it queries or changes data (3-1), but no page says what a statement gives then";
            Unspecified.Decision d = decide("USQ067");
            if (d == null || !d.accepted || !d.value.equals("ora-01012")) {
                throw wrong(refusedAtDecided("USQ067", d, place));
            }
            CobolDatabase.SessionNls nls = CobolDatabase.sessionNls(description);
            if (nls != null && !nls.language().equals("AMERICAN")) {
                throw wrong(place + " (USQ067: the text of ORA-01012 is that of the Error Messages manual, \"" + NOT_LOGGED_ON + "\"; its text in " + nls.language()
                        + ", which NLS_LANG asks for, is not known)");
            }
            noted(d);
            session.lastMessage = NOT_LOGGED_ON;
            return oracleEnding(1012, NOT_LOGGED_ON);
        }

        /** `RELEASED` of sql.rs: how {@code Open.endedBy} tells a cursor which COMMIT or ROLLBACK ... RELEASE freed. */
        private static final String RELEASED = "RELEASE";

        /**
         * `Executing::frees`: COMMIT or ROLLBACK ... RELEASE of the database {@code database} (null for the default one) in the runtime context
         * in use logs off the database and frees its cursors (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12), and with Method 2 a statement has to
         * be prepared again after the program logs off and reconnects (9-10): the cursors open at it are marked as freed by RELEASE, and the
         * statements prepared at it as freed, until OPEN or PREPARE again ({@code notFreed}).
         */
        void frees(String database) {
            // A cursor which CLOSE closed is no more known to the session either (`notClosed`).
            session.closed.values().removeIf(at -> java.util.Objects.equals(at, database));
            for (Map.Entry<Key, Open> e : session.open.entrySet()) {
                if (java.util.Objects.equals(e.getValue().database, database)) {
                    e.getValue().endedBy = RELEASED;
                    e.getValue().unsettled = false;
                    session.currentRows.remove(e.getKey());
                }
            }
            for (Map.Entry<Key, String> e : session.preparedAt.entrySet()) {
                if (java.util.Objects.equals(e.getValue(), database)) {
                    session.freed.add(e.getKey());
                }
            }
        }

        /**
         * `Executing::not_freed`: refuses FETCH and CLOSE of a cursor which RELEASE freed, and EXECUTE and DESCRIBE of a
         * statement which it freed and OPEN of a cursor for it, until OPEN or PREPARE again: no page says what they give then.
         */
        void notFreed(Sql s) {
            String what = null;
            if (s.action.is("Fetch") || s.action.is("Close")) {
                Open o = session.open.get(cursorKey());
                if (o != null && RELEASED.equals(o.endedBy)) {
                    what = "the cursor " + cursor().name + " was open";
                }
            } else if (s.action.is("ExecutePrepared") || s.action.is("Describe")) {
                what = freedStatement(s.action.name);
            } else if (s.action.is("Open") && cursor().query.prepared != null) {
                what = freedStatement(cursor().query.prepared);
            }
            if (what != null) {
                throw wrong("not supported: " + shortly(s.text) + ", as " + what
                        + " before COMMIT or ROLLBACK ... RELEASE, which frees the cursors and the prepared statements of the database (Pro*COBOL Programmer's Guide 10.2, 3-11; a statement must be prepared again after the program logs on again, 9-10), but no page says what a statement of them gives then");
            }
        }

        /** `INVALID_CURSOR` of sql.rs: the text of ORA-01001 in Oracle Database Error Messages 19 (72-13) and 21 (72-14). */
        private static final String INVALID_CURSOR = "ORA-01001: invalid cursor";

        /** `CLOSED_AGAIN` of sql.rs: the text of SQL-02114 in Oracle Database Error Messages 19 (154-2) and 21 (158-2). */
        private static final String CLOSED_AGAIN = "SQL-02114: Invalid SQL Cursor usage: trying to CLOSE a CLOSEd cursor";

        /** `OPENED_AGAIN` of sql.rs: the text of SQL-02117 in Oracle Database Error Messages 19 (154-3) and 21 (158-3). */
        private static final String OPENED_AGAIN = "SQL-02117: Invalid SQL Cursor usage: trying to OPEN an OPENed cursor";

        /** `OPEN_ELSEWHERE` of sql.rs: the text of SQL-02122 in Oracle Database Error Messages 10.2 (58-3) and 19 (154-3). */
        private static final String OPEN_ELSEWHERE = "SQL-02122: Invalid OPEN or PREPARE for this database connection";

        /** `NOT_PARSED` of sql.rs: the text of ORA-01003 in Oracle Database Error Messages 19 (72-14). */
        private static final String NOT_PARSED = "ORA-01003: no statement parsed";

        /**
         * `closed_by_options` of sql.rs: whether {@code by} closed a cursor as the options of the precompiler have it (COMMIT, ROLLBACK, a
         * data definition statement; 3-11, 3-12, 14-11), not REQUEST BEGIN or END, SYNCPOINT, the commit of autocommit mode or RELEASE.
         */
        private static boolean closedByOptions(String by) {
            return !(by.startsWith("REQUEST ") || by.startsWith("SYNCPOINT") || by.equals("the commit of autocommit mode") || by.equals(RELEASED));
        }

        /**
         * `Executing::not_closed`: Pro*COBOL, FETCH or CLOSE of a cursor which is not open in the runtime context. A CLOSE of one which
         * CLOSE, COMMIT or ROLLBACK closed is settled and executes nothing: SQL-02114 with MODE=ANSI or ANSI14, 0 with MODE=ORACLE or
         * ANSI13 (Oracle Database Error Messages 19, 154-2; Pro*COBOL Programmer's Guide 10.2, 14-22; Precompilers 1.8, Table 6-4).
         * A FETCH of a cursor which is not open, and a CLOSE of one never opened, are the point USQ077, refused before anything goes
         * to the answers or the database (5-11, E-10); with unguaranteed they go on as before. A CLOSE of a cursor never opened with
         * MODE=ANSI or ANSI14 is refused at every level. Not the point: a cursor which RELEASE freed ({@code notFreed}) and a FETCH
         * of a cursor FOR UPDATE which COMMIT or ROLLBACK closed, which is ORA-01002 (3-16). Null when the statement goes on.
         * The settled CLOSE of a cursor which COMMIT or ROLLBACK closed closes the statement of the database too ({@code closedSettled});
         * an OPEN of an open cursor is {@code openedAgain}'s.
         */
        Result2 notClosed(Sql s) {
            if (s.oracle != null) {
                commitSettled(s);
                afterAStop(s);
            }
            if (s.oracle != null && s.action.is("Open")) {
                return openedAgain(s);
            }
            boolean isFetch = s.action.is("Fetch");
            // CURRENT OF is the row which the last FETCH got, of the statement before (`preparedAgain`).
            WordAt[] current = s.oracle != null && s.action.is("Execute") ? currentOf(s.text) : null;
            if (current != null) {
                String name = current[2].word();
                for (Map.Entry<Key, Open> e : session.open.entrySet()) {
                    if (e.getKey().source() == program.source && isCursor(e.getKey().name(), name) && e.getValue().endedBy == null && e.getValue().stale) {
                        throw wrong(staleCursor(shortly(s.text), name, "CURRENT OF"));
                    }
                }
            }
            if (s.oracle == null || !isFetch && !s.action.is("Close")) {
                return null;
            }
            Key key = cursorKey();
            Open o = session.open.get(key);
            // An OPEN which ended with the error of a row fetched ahead (PREFETCH): a program which does not test it comes here.
            String how = session.aheadFailed.get(cursorName(context, key));
            String failed = how == null ? null : "the cursor " + key.name() + " is not open: " + how;
            String ended;
            if (failed == null && o != null && o.endedBy == null && o.executed && isFetch) {
                throw wrong("not supported: " + shortly(s.text) + ", as OPEN executed the statement of the cursor " + key.name()
                        + ", which is no query (Pro*COBOL Programmer's Guide 10.2, 11-22): FETCH returns the rows of a query (11-27), and no page says what it gives here");
            }
            if (failed == null && o != null && o.stale && isFetch && (o.endedBy == null || !o.endedBy.equals(RELEASED) && !closedByOptions(o.endedBy))) {
                throw wrong(staleCursor(shortly(s.text), key.name(), "a FETCH"));
            }
            if (isFetch && failed != null) {
                ended = null;
            } else if (o == null) {
                ended = session.closed.containsKey(key) ? "CLOSE closed the cursor " + key.name() : null;
            } else if (o.endedBy == null || !closedByOptions(o.endedBy) || o.forUpdate && isFetch) {
                return null;
            } else {
                ended = o.endedBy + " closed the cursor " + key.name() + " as the options of the precompiler have it (3-11, 3-12, 14-11)";
            }
            boolean strict = s.oracle.mode.equals("Ansi") || s.oracle.mode.equals("Ansi14");
            if (!isFetch && ended != null) {
                closedSettled(key);
                if (!strict) {
                    return new Result2();
                }
                Result2 r = new Result2();
                r.ending.code = -2114;
                r.ending.state = "24000";
                r.ending.message = CLOSED_AGAIN;
                session.lastMessage = CLOSED_AGAIN;
                return r;
            }
            String why = ended != null ? ended : failed != null ? failed : "the cursor " + key.name() + " is not open: it was not opened, or its OPEN failed";
            String place = "not supported: " + shortly(s.text) + ", as " + why
                    + ": a program cannot fetch from a closed cursor (Pro*COBOL Programmer's Guide 10.2, 5-11, E-10), and no page says what such a statement gives";
            if (!isFetch && strict) {
                throw wrong(place + "; with MODE=ANSI and ANSI14 a CLOSE of a closed cursor is SQL-02114 (Database Error Messages 19, 154-2), but whether one never opened is closed no page says");
            }
            Unspecified.Decision d = decide("USQ077");
            if (d == null || !d.accepted || !d.value.equals("ora-01001")) {
                throw wrong(refusedAtDecided("USQ077", d, place));
            }
            if (isFetch && toTheDatabase(s, null)) {
                CobolDatabase.SessionNls nls = CobolDatabase.sessionNls(description);
                if (nls != null && !nls.language().equals("AMERICAN")) {
                    throw wrong(place + " (USQ077: the text of ORA-01001 is that of the Error Messages manual, \"" + INVALID_CURSOR + "\"; its text in " + nls.language()
                            + ", which NLS_LANG asks for, is not known)");
                }
            }
            noted(d);
            return null;
        }

        /**
         * `Executing::commit_settled`: OPEN, FETCH or CLOSE of a cursor which was open at a COMMIT or ROLLBACK with MODE=ANSI14 (or ISO14)
         * and no CLOSE_ON_COMMIT. The pages disagree whether that closed it (Pro*COBOL Developer's Guide 26, 3.6 LNPCB-GUID-F6D78EC6
         * and 3.7 LNPCB-GUID-C323E4D2, against Table 14-1 LNPCB-GUID-B8F5D2F9 and 14.8.6 LNPCB-GUID-839B1E64): the point USQ080,
         * refused before anything goes to the answers or the database; with unguaranteed it is closed, as with MODE=ANSI.
         */
        private void commitSettled(Sql s) {
            if (!s.action.is("Open") && !s.action.is("Fetch") && !s.action.is("Close")) {
                return;
            }
            Key key = cursorKey();
            Open open = session.open.get(key);
            if (open == null || !open.unsettled) {
                return;
            }
            Unspecified.Decision d = decide("USQ080");
            if (d == null || !d.accepted || !d.value.equals("closed")) {
                throw wrong(refusedAtDecided("USQ080", d, "not supported: " + shortly(s.text) + ", as the pages disagree whether " + open.endedBy + " closed the cursor " + key.name()
                        + " with MODE=ANSI14 (or ISO14) and no CLOSE_ON_COMMIT: COMMIT and ROLLBACK close all explicit cursors (Pro*COBOL Developer's Guide 26, 3.6, 3.7), but CLOSE_ON_COMMIT is NO, which keeps them open (Table 14-1, 14.8.6); CLOSE_ON_COMMIT=YES or NO settles it"));
            }
            noted(d);
            open.unsettled = false;
        }

        /** `cursor_name` of to_database.rs: the name of the cursor of the database of a declared cursor in the runtime context. */
        static String cursorName(long context, Key key) {
            return (context == 0 ? "" : Long.toUnsignedString(context)) + " " + key.source() + " " + key.name();
        }

        /**
         * `Executing::closed_settled`: the settled CLOSE of a cursor which COMMIT or ROLLBACK closed closes it as a CLOSE does: the
         * statement of the cursor of the database is closed, and the cursor is one which CLOSE closed.
         */
        private void closedSettled(Key key) {
            Open open = noLongerOpen(key);
            if (open == null) {
                return;
            }
            session.currentRows.remove(key);
            session.closed.put(key, open.database);
            if (session.database != null) {
                try {
                    session.database.close(cursorName(context, key));
                } catch (CobolDatabase.Failed f) {
                    // As `let _ = db.close(..)`.
                }
            }
        }

        /**
         * `Executing::opened_again`: Pro*COBOL, OPEN of a cursor which is open in the runtime context. With MODE=ORACLE it opens it
         * again (Pro*COBOL Programmer's Guide 10.2, 14-22; Precompilers 1.8, Table 6-4): null. With MODE=ANSI, ANSI14 or ANSI13 it is
         * SQL-02117, SQLSTATE 24000, and nothing goes to the answers or the database (Oracle Database Error Messages 19, 154-3; 21,
         * 158-3; Table 8-4 on 8-24); the cursor stays open where it was. A cursor which REQUEST BEGIN or END may have closed is
         * refused there at every level. At another connection than the one where it is open it is SQL-02122 with MODE=ORACLE
         * (`openedElsewhere`), and refused with the others.
         */
        private Result2 openedAgain(Sql s) {
            Key key = cursorKey();
            Open o = session.open.get(key);
            if (o == null) {
                return null;
            }
            boolean elsewhere = isElsewhere(o);
            if (s.oracle.mode.equals("Oracle")) {
                return elsewhere ? openedElsewhere(s, key) : null;
            }
            if (o.endedBy == null && elsewhere) {
                throw wrong("not supported: " + shortly(s.text) + ", as the cursor " + key.name()
                        + " is open at another connection: with MODE=ANSI, ANSI14 and ANSI13 both SQL-02117, of an OPEN of an open cursor, and SQL-02122, of an OPEN at another connection, are for it (Database Error Messages 19, 154-3), and no page says which it is");
            }
            if (o.endedBy == null) {
                Result2 r = new Result2();
                r.ending.code = -2117;
                r.ending.state = "24000";
                r.ending.message = OPENED_AGAIN;
                session.lastMessage = OPENED_AGAIN;
                return r;
            }
            if (!o.endedBy.equals(RELEASED) && !closedByOptions(o.endedBy)) {
                throw wrong("not supported: " + shortly(s.text) + ", as " + o.endedBy + " may have closed the cursor " + key.name()
                        + ": with MODE=ANSI, ANSI14 and ANSI13 an OPEN of an open cursor is SQL-02117 (Database Error Messages 19, 154-3), but whether the cursor is still open no page says");
            }
            return null;
        }

        /** `Executing::is_elsewhere`: whether a cursor is at another connection than that of AT of the statement. */
        private boolean isElsewhere(Open open) {
            String at = this.at == null ? null : this.at[1];
            return open.database == null || at == null ? open.database != at : !sameIgnoringCase(open.database, at);
        }

        /**
         * `Executing::opened_elsewhere`: OPEN of the cursor `key`, which was opened at another connection, or PREPARE of its statement
         * there: SQL-02122 (Database Error Messages 10.2, 58-3; 19, 154-3), SQLSTATE 82117 (Pro*COBOL Programmer's Guide 10.2, Table 8-4 on
         * 8-27); null where the cursor is closed; refused where it may be.
         */
        private Result2 openedElsewhere(Sql s, Key key) {
            Open o = session.open.get(key);
            if (o == null) {
                return null;
            }
            if (o.endedBy == null) {
                return settled(-2122, "82117", OPEN_ELSEWHERE);
            }
            if (!o.endedBy.equals(RELEASED) && (o.unsettled || !closedByOptions(o.endedBy))) {
                throw wrong("not supported: " + shortly(s.text) + ", as " + o.endedBy + " may have closed the cursor " + key.name()
                        + ", which was opened at another connection: while it is open this is SQL-02122 (Database Error Messages 19, 154-3), but whether it still is no page says");
            }
            return null;
        }

        /** An error which needs neither the answers nor the database. */
        private Result2 settled(int code, String state, String message) {
            Result2 r = new Result2();
            r.ending.code = code;
            r.ending.state = state;
            r.ending.message = message;
            session.lastMessage = message;
            return r;
        }

        /**
         * `Executing::parses_at_prepare`: whether PREPARE of `text` with Pro*COBOL goes to the database, which parses it (Pro*COBOL Programmer's
         * Guide 10.2, 9-14, E-55): with `connect`, but not the blocks and stored subprograms of `plsql = "mock"` and `"interpreter"`, nor a
         * text known only in part.
         */
        private boolean parsesAtPrepare(Sql s, String text) {
            CobolDescription.Database d = description.database;
            if (s.oracle == null || d == null || d.connect() == null || text.indexOf('\uFFFC') >= 0) {
                return false;
            }
            if (d.plsql().equals("database")) {
                return true;
            }
            boolean call = !d.mock() && CobolDescription.words(text).stream().findFirst().map("CALL"::equals).orElse(false);
            return !isPlsqlBlock(text) && !isStoredDdl(text) && !call;
        }

        /** `defines_at_prepare`: whether PREPARE of a text executes it, a data definition statement without place-holders (Precompilers 1.8, ch. 10; 9-4). */
        private static boolean definesAtPrepare(String text) {
            List<String> w = CobolDescription.words(text);
            if (w.isEmpty() || !DEFINITIONS.contains(w.get(0)) || w.get(0).equals("ALTER") && w.size() > 1 && List.of("SESSION", "SYSTEM").contains(w.get(1))) {
                return false;
            }
            try {
                return CobolDatabase.boundDynamic(text).second.isEmpty();
            } catch (CobolSql.Wrong e) {
                return false;
            }
        }

        /** `Executing::is_unparsed`: whether the last PREPARE of the statement `name` of Pro*COBOL ended with an error. */
        private boolean isUnparsed(Sql s, String name) {
            return s.oracle != null && session.unparsed.contains(new Key(program.source, name));
        }

        /** `is_query`: whether the text of a statement of dynamic SQL is a query. */
        private static boolean isQuery(String text) {
            List<String> words = CobolDescription.words(text);
            return !words.isEmpty() && List.of("SELECT", "WITH", "(").contains(words.get(0));
        }

        /**
         * `Executing::executes_query`: EXECUTE or EXECUTE IMMEDIATE of a query, which the guides forbid (Pro*COBOL Programmer's Guide 10.2, 9-3,
         * 9-6, 9-10): ORA-01012 without a connection, else the point USQ133; for host tables and FOR no level accepts it, and INTO DESCRIPTOR
         * has a refusal of its own (`returningInto`).
         */
        private Result2 executesQuery(Sql s, String other) {
            if (s.oracle == null || !(s.action.is("ExecuteImmediate") || s.action.is("ExecutePrepared")) || s.intoAnsi != null || other == null || !isQuery(other)) {
                return null;
            }
            if (notConnected()) {
                return settled(-1012, CobolDatabase.stateOfOra(1012), NOT_LOGGED_ON);
            }
            String place = "not supported: " + shortly(s.text) + ", as it executes a query, which EXECUTE and EXECUTE IMMEDIATE must not"
                    + " (Pro*COBOL Programmer's Guide 10.2, 9-3, 9-6, 9-10), and no page says what this gives; use a cursor for the prepared statement";
            if (s.rows != null) {
                throw wrong(place + "; with FOR or host tables no level of USQ133 accepts it");
            }
            Unspecified.Decision d = decide("USQ133");
            if (d == null || !d.accepted || !d.value.equals("discarded")) {
                throw wrong(refusedAtDecided("USQ133", d, place));
            }
            noted(d);
            return null;
        }

        /**
         * `Executing::not_parsed`: what a PREPARE before the statement, or an open cursor for the statement of a PREPARE, already settles.
         * - EXECUTE, DESCRIBE and OPEN of a statement whose PREPARE ended with an error: ORA-01003 (Database Error Messages 19, 72-14), SQLSTATE
         *   24000 (Pro*COBOL Programmer's Guide 10.2, Table 8-4); without a connection ORA-01012.
         * - EXECUTE of a data definition statement, which PREPARE executed at the same connection: 0, and nothing is executed; another one
         *   is the point USQ122, and so is the first after the end of a transaction with MODE=ANSI (9-10). At another connection it is refused, as nothing executed it there (3-6).
         * - EXECUTE, DESCRIBE and OPEN of any other statement at another connection than that of its PREPARE: ORA-01012 without a connection there, else the point USQ126.
         * - Those of a statement which is no query after the end of a transaction with MODE=ANSI (`endedWithAnsi`): the point USQ127.
         * - Those of a statement which was executed with RELEASE_CURSOR=YES after its PREPARE, or whose cursor, opened with it, was closed or may
         *   have been: the point USQ129 (9-4, C-8).
         * - PREPARE of the statement of a cursor which is open at another connection: `openedElsewhere`.
         */
        private Result2 notParsed(Sql s) {
            if (s.oracle == null) {
                return null;
            }
            String name;
            switch (s.action.kind) {
                case "Prepare" -> {
                    List<Key> keys = new ArrayList<>();
                    for (java.util.Map.Entry<Key, Open> e : session.open.entrySet()) {
                        if (e.getKey().source() == program.source && s.action.name.equals(e.getValue().statement) && isElsewhere(e.getValue())) {
                            keys.add(e.getKey());
                        }
                    }
                    keys.sort(java.util.Comparator.comparing(Key::name));
                    for (Key key : keys) {
                        Result2 r = openedElsewhere(s, key);
                        if (r != null) {
                            return r;
                        }
                    }
                    return null;
                }
                case "ExecutePrepared", "Describe" -> name = s.action.name;
                case "Open" -> name = cursor().query.prepared;
                default -> name = null;
            }
            if (name == null) {
                return null;
            }
            Key key = new Key(program.source, name);
            if (session.unparsed.contains(key)) {
                if (s.action.is("Open")) {
                    openFailed();
                }
                return notConnected() ? settled(-1012, CobolDatabase.stateOfOra(1012), NOT_LOGGED_ON) : settled(-1003, CobolDatabase.stateOfOra(1003), NOT_PARSED);
            }
            String at = this.at == null ? null : this.at[1];
            String prepared = session.preparedAt.get(key);
            boolean isHere = !session.preparedAt.containsKey(key) || sameConnection(prepared, at);
            if (!isHere && notConnected()) {
                if (s.action.is("Open")) {
                    openFailed();
                }
                return settled(-1012, CobolDatabase.stateOfOra(1012), NOT_LOGGED_ON);
            }
            Defined defined = session.defined.get(key);
            boolean executes = s.action.is("ExecutePrepared");
            String ended = endedWithAnsi(s, key);
            if (defined == null) {
                if (!isHere) {
                    Unspecified.Decision d = decide("USQ126");
                    if (d == null || !d.accepted || !d.value.equals("there")) {
                        throw wrong(refusedAtDecided("USQ126", d, "not supported: " + shortly(s.text) + ", as the statement " + key.name() + " was prepared at " + namedConnection(prepared) + " and AT names " + namedConnection(at)
                                + " now (Pro*COBOL Programmer's Guide 10.2, 3-6, 9-21), and no page says what this gives; prepare it again at this connection"));
                    }
                    noted(d);
                }
                Prepared p = session.prepared.get(key);
                if (ended != null && !(p != null && isQuery(p.text()))) {
                    Unspecified.Decision d = decide("USQ127");
                    if (d == null || !d.accepted || !d.value.equals("executed")) {
                        throw wrong(refusedAtDecided("USQ127", d, "not supported: " + shortly(s.text) + ", as " + ended + " ended the transaction after the PREPARE of " + key.name()
                                + ": only without MODE=ANSI \"you need not re-prepare the SQL statement after a COMMIT or ROLLBACK\" (Pro*COBOL Programmer's Guide 10.2, 9-10), and no page says what this gives with it; prepare the statement again after each COMMIT or ROLLBACK"));
                    }
                    noted(d);
                }
                boolean released = session.released.contains(key);
                for (Map.Entry<Key, Open> e : session.open.entrySet()) {
                    Open o = e.getValue();
                    released |= e.getKey().source() == key.source() && o.releases && !o.stale && o.endedBy != null && key.name().equals(o.statement);
                }
                if (released) {
                    Unspecified.Decision d = decide("USQ129");
                    if (d == null || !d.accepted || !d.value.equals("executed")) {
                        throw wrong(refusedAtDecided("USQ129", d, "not supported: " + shortly(s.text) + ", as the statement " + key.name()
                                + " was executed after its PREPARE with RELEASE_CURSOR=YES, with which \"the statement has to be prepared again before each execution\" (Pro*COBOL Programmer's Guide 10.2, 9-4), and no page says what this gives without it; prepare the statement again, or leave out RELEASE_CURSOR=YES"));
                    }
                    noted(d);
                }
                return null;
            }
            if (isHere && !executes) {
                return null;
            }
            if (!isHere) {
                throw wrong("not supported: " + shortly(s.text) + ", as PREPARE executed the data definition statement " + key.name()
                        + " (Pro*COBOL Programmer's Guide 10.2, 9-4) at another connection: AT names this one now (3-6), where nothing executed it, and no page says what this gives; prepare it at this connection to execute it here");
            }
            if (defined.executed || ended != null) {
                String why = defined.executed
                        ? "an EXECUTE or OPEN of it followed already: no page says whether another one executes it again"
                        : ended + " ended the transaction, after which MODE=ANSI needs another PREPARE (9-10): no page says whether EXECUTE without it executes the statement again";
                Unspecified.Decision d = decide("USQ122");
                if (d == null || !d.accepted || !d.value.equals("nothing")) {
                    throw wrong(refusedAtDecided("USQ122", d, "not supported: " + shortly(s.text) + ", as PREPARE executed the data definition statement " + key.name()
                            + " (Pro*COBOL Programmer's Guide 10.2, 9-4) and " + why + "; prepare it again, or use EXECUTE IMMEDIATE, to execute it again"));
                }
                noted(d);
            }
            defined.executed = true;
            return new Result2();
        }

        /**
         * `Executing::prepare_failed`: what the session knows of the statement of a PREPARE which ended with an error: nothing is parsed
         * (`notParsed`), also where an earlier PREPARE of it was good. Of another statement nothing.
         */
        private void prepareFailed(Sql s) {
            if (s.oracle == null || !s.action.is("Prepare")) {
                return;
            }
            Key key = new Key(program.source, s.action.name);
            session.freed.remove(key);
            session.defined.remove(key);
            session.ended.remove(key);
            session.released.remove(key);
            session.preparedAt.remove(key);
            session.prepared.remove(key);
            session.unparsed.add(key);
            preparedAgain(s.action.name);
        }

        /** `Executing::prepared_again`: the open cursors for the statement `name`, which a PREPARE replaced (Pro*COBOL Programmer's Guide 10.2, C-6). */
        private void preparedAgain(String name) {
            for (java.util.Map.Entry<Key, Open> e : session.open.entrySet()) {
                if (e.getKey().source() == program.source && name.equals(e.getValue().statement)) {
                    e.getValue().stale = true;
                }
            }
        }

        /**
         * `no_longer_open`: takes a cursor out of the open ones, whatever closed it. Opened with RELEASE_CURSOR=YES, its prepared statement is
         * released with it, unless another PREPARE replaced it since (USQ129). Every removal of an open cursor goes through this.
         */
        private Open noLongerOpen(Key key) {
            Open open = session.open.remove(key);
            if (open != null && open.releases && !open.stale && open.statement != null) {
                session.released.add(new Key(key.source(), open.statement));
            }
            return open;
        }

        /**
         * `Executing::open_failed`: after an OPEN which ended with an error, where the cursor was open before: it gave no rows, and those of the
         * OPEN before it are not its, so the cursor is one whose OPEN failed, as where it was not open before (USQ077). Opened before with
         * RELEASE_CURSOR=YES, its statement was executed and is no more held by an open cursor (USQ129).
         */
        private void openFailed() {
            Key key = cursorKey();
            noLongerOpen(key);
            session.currentRows.remove(key);
        }

        /** `stale_cursor` */
        private static String staleCursor(String statement, String cursor, String what) {
            return "not supported: " + statement + ", as the statement of the cursor " + cursor
                    + " was prepared again after the cursor was opened: the program has to open the cursor again (Pro*COBOL Programmer's Guide 10.2, C-6), and no page says what "
                    + what + " before that gives";
        }

        /**
         * A FETCH from a cursor FOR UPDATE with SCROLL after its transaction ended is ORA-01002 (Pro*COBOL Programmer's Guide 10.2, 3-16). The JDBC
         * driver keeps the rows of such a cursor itself, and gives them still, where the client of `run` asks the database; before the first row
         * neither does (design/probes/procobol-sqlca/oci-12.txt, jdbc-12.txt). Where only the database knows whether it ended, the FETCH is refused.
         */
        private static void scrolledAfterEnd(Open open, CobolDatabase.Scroll to, boolean isRow, String text) throws CobolDatabase.Failed {
            if (!open.forUpdate || !isRow && to.to().equals("Prior")) {
                return;
            }
            if (open.endedBy != null || open.endedInBlock) {
                throw CobolDatabase.Failed.database(1002, "ORA-01002: fetch out of sequence");
            }
            if (open.mayHaveEnded != null) {
                throw wrong("not supported in Java: " + text + " after " + open.mayHaveEnded + ", with a cursor FOR UPDATE and SCROLL: if that ended the transaction,"
                        + " the FETCH is ORA-01002 (Pro*COBOL Programmer's Guide 10.2, 3-16), but the JDBC driver keeps the rows and does not ask the database");
            }
        }

        /** `Session::statements_ended`: after {@code by} ended a transaction at {@code database}, but not for {@code own}, whose PREPARE did it (Pro*COBOL Programmer's Guide 10.2, 9-10). */
        private void statementsEnded(String database, String by, boolean ansi, Key own) {
            for (Map.Entry<Key, String> e : session.preparedAt.entrySet()) {
                if (!e.getKey().equals(own) && sameConnection(e.getValue(), database)) {
                    Ended before = session.ended.get(e.getKey());
                    session.ended.put(e.getKey(), new Ended(by, ansi || before != null && before.ansi()));
                }
            }
        }

        /** `Executing::releases`: whether RELEASE_CURSOR=YES holds for the statement, in a version which wants another PREPARE then. */
        private static boolean releases(Sql s) {
            return s.oracle != null && s.oracle.releaseCursor && !s.oracle.preparedOnce;
        }

        /** `Executing::ended_with_ansi`: what ended a transaction after the PREPARE of {@code key}, if this program or the one which ended it has MODE=ANSI. */
        private String endedWithAnsi(Sql s, Key key) {
            Ended e = s.oracle.release >= 801 ? session.ended.get(key) : null;
            return e != null && (e.ansi() || s.oracle.mode.equals("Ansi")) ? e.by() : null;
        }

        /** `same_connection`: null is the default one. */
        private static boolean sameConnection(String a, String b) {
            return a == null || b == null ? a == b : sameIgnoringCase(a, b);
        }

        private static String namedConnection(String at) {
            return at == null ? "the default connection" : "the connection " + at;
        }

        /** `Executing::freed_statement` */
        private String freedStatement(String name) {
            return session.freed.contains(new Key(program.source, name)) ? "the statement " + name + " was prepared" : null;
        }

        /** `refused_at` of a decision which is not taken here: refused, no level of the policy (null), or another value. */
        private String refusedAtDecided(String code, Unspecified.Decision d, String place) {
            if (d == null) {
                return refusedAt(code, place);
            }
            if (d.accepted) {
                return place + " (" + code + ": the value " + d.value + " cannot be taken here yet, which is a defect of Cobaltite)";
            }
            return place + " (" + d.text + ")";
        }

        /** `Executing::oraca`: Pro*COBOL with ORACA=YES, what the ORACA has after the statement. */
        void oraca(Sql s) {
            OracaArea area = program.area.oraca;
            if (area == null || s.oracle == null || !s.oracle.oraca) {
                return;
            }
            List<String> w = CobolDescription.words(s.text);
            String first = w.isEmpty() ? "" : w.get(0);
            boolean endsTransaction = first.equals("COMMIT") || first.equals("ROLLBACK");
            if (endsTransaction) {
                String why = "the statistics of the cursor cache in the ORACA, which COMMIT and ROLLBACK set from what SQLLIB did (Pro*COBOL Programmer's Guide 10.2, 8-20)";
                areaNotKnown(area.statistics, why);
            }
            if (endsTransaction || first.equals("CONNECT") || s.action.is("Fetch")) {
                return;
            }
            BigDecimal flag = number(area.flag);
            boolean error = session.outcome == Outcome.ERROR;
            boolean warning = session.outcome == Outcome.WARNING;
            BigInteger f = CobolDescription.toInteger(flag);
            boolean saved;
            if (f != null && f.equals(BigInteger.ZERO)) {
                return;
            } else if (f != null && f.equals(BigInteger.ONE)) {
                saved = error;
            } else if (f != null && f.equals(BigInteger.TWO)) {
                saved = error || warning;
            } else if (f != null && f.equals(BigInteger.valueOf(3))) {
                saved = true;
            } else {
                throw wrong("ORASTXTF is " + (f == null ? "not a whole number" : f.toString()) + ", and the Pro*COBOL Programmer's Guide 10.2 only tells what 0 to 3 do (8-19)");
            }
            List<Place> places = List.of(area.textLength, area.text, area.fileLength, area.file, area.line);
            if (session.unknown != null) {
                areaNotKnown(places, "the ORACA after " + session.unknown);
                return;
            }
            String warned = session.cutByBlock != null ? session.cutByBlock : session.flagsNotKnown;
            if (warned != null && !saved && f.equals(BigInteger.TWO)) {
                areaNotKnown(places, "the ORACA after " + warned);
                return;
            }
            if (!saved) {
                return;
            }
            boolean parses = (s.action.is("Execute") || s.action.is("Call") || s.action.is("Prepare") || s.action.is("ExecuteImmediate") || s.action.is("ExecutePrepared")
                    || s.action.is("Open")) && !first.equals("REQUEST");
            String text = this.parsed;
            if (text == null || !parses) {
                String why = refusedAt("USQ028", "the ORACA after " + shortly(s.text) + ", as the Pro*COBOL Programmer's Guide 10.2 does not say whether Oracle parses it, and so whether its text is saved (8-20)");
                areaNotKnown(places, why);
                return;
            }
            if (!s.hasSource) {
                throw new IllegalStateException("a statement with ORACA=YES has its source");
            }
            // ORASTXTC: the bytes which CALL "SQLGLS" gives, at most 70, cut before a character; ORASTXTL: the bytes of the whole text
            // (Pro*COBOL Programmer's Guide 19, 8.4.5.8, 8-22; `Executing::oraca` of sql.rs).
            String gives = "ORASTXTC of the ORACA holds";
            int size = Math.min(m.rawBytes(area.text).length, 70);
            byte[] bytes = null;
            try {
                bytes = statementBytes(text, session.lastStatementCodes, session.lastStatementNotKnown, size, gives);
            } catch (Wrong why) {
                areaNotKnown(List.of(area.textLength, area.text), why.getMessage());
            }
            if (bytes != null) {
                giveBytes(area.text, bytes, text);
                byte[] all = null;
                try {
                    all = statementBytes(text, session.lastStatementCodes, session.lastStatementNotKnown, Integer.MAX_VALUE, "ORASTXTL of the ORACA counts");
                } catch (Wrong why) {
                    areaNotKnown(List.of(area.textLength), why.getMessage());
                }
                if (all != null) {
                    setPlace(area.textLength, whole(all.length));
                }
            }
            // ORASFNMC: the bytes of the name of the file in the encoding of the source, at most 70, cut before a character; ORASFNML:
            // their number (19, 8.4.5.9, 8-23; `file_name_bytes` of sql.rs, T0319).
            byte[] name = null;
            try {
                name = fileNameBytes(s.sourceFile, s.encoding, Math.min(m.rawBytes(area.file).length, 70));
            } catch (Wrong why) {
                areaNotKnown(List.of(area.fileLength, area.file), why.getMessage());
            }
            if (name != null) {
                if (isAsciiBytes(name)) {
                    setPlace(area.file, CobolDescription.Value.text(new String(name, StandardCharsets.US_ASCII)));
                } else {
                    giveBytes(area.file, name, s.sourceFile);
                }
                setPlace(area.fileLength, whole(name.length));
            }
            setPlace(area.line, whole(s.sourceLine));
        }

        /** Whether all of these bytes are of ASCII. */
        private static boolean isAsciiBytes(byte[] bytes) {
            for (byte b : bytes) {
                if (b < 0) {
                    return false;
                }
            }
            return true;
        }

        /**
         * `file_name_bytes` of sql.rs: the bytes of the name of the file which has the statement, at most `limit`, cut before a
         * character, which ORASFNMC of the ORACA holds (Pro*COBOL Programmer's Guide 19, 8.4.5.9, 8-23): those of its characters in
         * `encoding`, the encoding of the source (null: UTF-8), as a literal has them (`Cobol.bytesIn`). A character which goes into
         * the field with no code there, or more than one, or U+FFFD, makes them not known.
         */
        static byte[] fileNameBytes(String file, String encoding, int limit) {
            String label = encoding == null || encoding.trim().isEmpty() ? "UTF-8" : encoding;
            String decoder = nameDecoder(encoding);
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            for (int i = 0; i < file.length(); ) {
                if (out.size() >= limit) {
                    break;
                }
                int ch = file.codePointAt(i);
                i += Character.charCount(ch);
                byte[] code;
                if (ch < 0x80) {
                    code = new byte[] {(byte) ch};
                } else if (ch == 0xFFFD) {
                    throw wrong("ORASFNMC of the ORACA holds what is not known: the bytes of the name of the file " + file
                            + ", which has a character which Cobaltite does not know (U+FFFD)");
                } else if (decoder == null) {
                    throw wrong("not supported in Java: the bytes of the name of the file " + file + " for ORASFNMC of the ORACA in " + label
                            + ", the encoding of the source: Cobol.bytesIn has only UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII");
                } else {
                    String one = new String(Character.toChars(ch));
                    try {
                        code = Cobol.bytesIn(one, "ORASFNMC", decoder, label).getBytes(StandardCharsets.ISO_8859_1);
                    } catch (IllegalStateException e) {
                        code = null;
                    }
                    // ISO-8859-1 and US-ASCII give the characters themselves: one above X'FF', or above X'7F' in US-ASCII, has no code.
                    if (code != null && (decoder.equals("ISO-8859-1") && ch > 0xFF || decoder.equals("US-ASCII"))) {
                        code = null;
                    }
                    if (code == null) {
                        throw wrong("ORASFNMC of the ORACA holds what is not known: the bytes of the name of the file " + file + ", as " + label
                                + ", the encoding of the source, has no code for its character " + one + " (U+" + String.format(Locale.ROOT, "%04X", ch)
                                + "), or more than one");
                    }
                }
                if (out.size() + code.length > limit) {
                    break;
                }
                out.writeBytes(code);
            }
            return out.toByteArray();
        }

        /**
         * `decoder` of encoded.rs (cobaltite-java): the decoder of `Cobol.bytesIn` for the encoding of the source, as cobaltite-core
         * names it; null for one which it has none for.
         */
        static String nameDecoder(String encoding) {
            if (encoding == null || encoding.trim().isEmpty()) {
                return "UTF-8";
            }
            String name = encoding.trim().toLowerCase(Locale.ROOT).replace('_', '-');
            return switch (name) {
                case "csshiftjis", "ms932", "ms-kanji", "shift-jis", "sjis", "windows-31j", "x-sjis", "cp932", "windows-932" -> "Shift_JIS";
                case "cseucpkdfmtjapanese", "euc-jp", "x-euc-jp" -> "EUC-JP";
                case "unicode-1-1-utf-8", "unicode11utf8", "unicode20utf8", "utf-8", "utf8", "x-unicode20utf8" -> "UTF-8";
                case "iso-8859-1", "iso8859-1", "latin1", "l1", "8859-1", "iso-latin-1", "cp819" -> "ISO-8859-1";
                case "us-ascii", "ascii", "646", "iso646-us" -> "US-ASCII";
                default -> null;
            };
        }

        /** `Executing::sqlca_not_known`: a field of the SQLCA whose contents are not known after the statement. */
        void sqlcaNotKnown(Place p, boolean looks, String why) {
            if (looks || program.uses.whole || program.uses.passes) {
                areaNotKnown(List.of(p), why);
            }
        }

        /** `Executing::area_not_known`: fields of the SQLCA or the ORACA whose contents are not known; the program ends where it looks at one. */
        void areaNotKnown(List<Place> places, String why) {
            for (Place p : places) {
                m.notKnown(p, why);
            }
        }

        /** `Executing::cursor`: the cursor of an OPEN, FETCH or CLOSE. */
        Cursor cursor() {
            if (program.cursor == null) {
                throw new IllegalStateException("the statement is for a cursor");
            }
            return program.cursor;
        }

        /** `Executing::unconnected`: whether a statement is not prepared while no connection is left, which is then -19701. */
        private boolean unconnected(String name) {
            return session.connections.none && !session.prepared.containsKey(new Key(program.source, name));
        }

        /** `Executing::prepared`: the text of a prepared statement, with its codes. */
        Prepared prepared(String name) {
            Prepared p = session.prepared.get(new Key(program.source, name));
            if (p == null) {
                throw wrong("the statement " + name + " is not prepared");
            }
            return p;
        }

        /** `Executing::cursor_key` */
        Key cursorKey() {
            return new Key(program.source, cursor().name);
        }

        /** `Executing::number` */
        BigDecimal number(Place p) {
            byte[] bytes = m.bytes(p);
            CobolDescription.Kind kind = m.kind(p);
            if (kind.is != CobolDescription.Kind.Is.NUMBER) {
                throw new IllegalStateException("it is a number");
            }
            try {
                return kind.number.get(bytes);
            } catch (CobolDescription.Fault f) {
                throw wrong(notANumber(m.name(p), bytes));
            }
        }

        /** `oracle_argument` of the interpreter: the integer in an argument of a routine of SQLLIB. */
        BigInteger sqllibArgument(Place p, String what) {
            BigInteger n = m.kind(p).is == CobolDescription.Kind.Is.NUMBER ? CobolDescription.toInteger(number(p)) : null;
            if (n == null) {
                throw wrong(what + " " + m.name(p) + " is not an integer");
            }
            return n;
        }

        /** `handle_in`: the handle in an argument of CALL "SQLROWIDGET", a number for SQL-CONTEXT, an address for SQL-ROWID. */
        long sqllibHandle(Place p, String what) {
            CobolDescription.Kind.Is is = m.kind(p).is;
            if (is == CobolDescription.Kind.Is.NUMBER) {
                BigInteger n = sqllibArgument(p, what);
                // One which is no handle is none which was allocated.
                return n.signum() < 0 || n.bitLength() > 63 ? -1 : n.longValue();
            }
            if (is == CobolDescription.Kind.Is.POINTER) {
                return handleIn(p);
            }
            throw wrong("CALL \"SQLROWIDGET\": " + what + " is not a handle of SQL-CONTEXT or SQL-ROWID (Pro*COBOL Programmer's Guide 10.2, 4-27)");
        }

        /** `context_in`: the runtime context of CALL "SQLROWIDGET", in an item of SQL-CONTEXT passed BY REFERENCE or BY CONTENT (the default one, a null address or 0 BY VALUE, is refused before, in the translation). */
        long sqllibContext(Place p) {
            if (m.kind(p).is != CobolDescription.Kind.Is.NUMBER) {
                throw wrong("not supported: CALL \"SQLROWIDGET\" with other than an item of SQL-CONTEXT for the runtime context, or a null address or 0 BY VALUE for the default one (Pro*COBOL Programmer's Guide 10.2, 4-27)");
            }
            return sqllibHandle(p, "the runtime context");
        }

        /** `oracle_put` of the interpreter: puts an integer into an argument of a routine of SQLLIB. */
        void sqllibPut(Place p, BigInteger n) {
            give(m.name(p), p, CobolDescription.Value.number(new BigDecimal(n)));
        }

        /**
         * `statement_start_in` of sql.rs: the start of the text of the last statement with at most `limit` bytes, which CALL "SQLGLS"
         * puts into SQLSTM (Pro*COBOL Programmer's Guide 10.2, 8-16, 8-17): the bytes which Pro*COBOL has for it, in the character set
         * of NLS_LANG (12.2, 4-33; GUID-50BE1BB8) with the codes of the source (`LastStatement::codes`, GUID-372A5104), cut before a
         * character.
         */
        byte[] statementStart(String text, Codes codes, String notKnown, int limit) {
            return statementBytes(text, codes, notKnown, limit, "CALL \"SQLGLS\" gives");
        }

        /**
         * `statement_bytes_in` of sql.rs: the bytes of `statementStart`, which ORASTXTC of the ORACA holds too (Pro*COBOL Programmer's
         * Guide 19, 8.4.5.8, 8-22). `gives` names in the messages what has them.
         */
        byte[] statementBytes(String text, Codes codes, String notKnown, int limit, String gives) {
            if (CobolDescription.isAscii(text)) {
                byte[] all = text.getBytes(StandardCharsets.US_ASCII);
                return Arrays.copyOf(all, Math.min(all.length, limit));
            }
            CobolDescription.Pair<String, Charset> c = clientCharset(false);
            if (c == null) {
                throw wrong("the description of the input does not tell NLS_LANG, the character set of the bytes of the text of a statement ("
                        + CHARSET_PAGES + "), and the text which " + gives + " has characters other than ASCII: " + shortly(text));
            }
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            for (int i = 0; i < text.length(); ) {
                int ch = text.codePointAt(i);
                i += Character.charCount(ch);
                byte[] code = codes.of(ch);
                if (code == null) {
                    try {
                        code = c.second.encodeChar(ch);
                    } catch (CobolDescription.Why why) {
                        throw wrong("not supported: the character " + new String(Character.toChars(ch)) + " (U+" + String.format(Locale.ROOT, "%04X", ch)
                                + ") in the text which " + gives + ", which " + c.first + ", the character set of NLS_LANG, does not have");
                    }
                }
                if (out.size() + code.length > limit) {
                    break;
                }
                // Where the bytes of some characters are not known, those of a character which the set has at more than one code and
                // which has no code here; the bytes before it are known.
                if (notKnown != null && codes.of(ch) == null && !c.second.severalCodes(ch).isEmpty()) {
                    throw wrong(gives + " what is not known: the bytes of the text of " + shortly(text) + ", which Pro*COBOL has, as " + notKnown);
                }
                out.writeBytes(code);
            }
            return out.toByteArray();
        }

        /**
         * `message_start` of sql.rs: the start of the message of an error of Pro*COBOL with at most `limit` bytes in the character set
         * of the client, that of NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33), cut before a character: what SQLERRMC gets, with
         * SQLERRML its length (19, 8.3.4.4, 8-11), and MSG-TEXT of CALL "SQLGLM", with MSG-LENGTH (10.2, 8-9, 8-10).
         */
        byte[] messageStart(String message, int limit) {
            // Only a message which is not ASCII needs the character set.
            CobolDescription.Pair<String, Charset> c = CobolDescription.isAscii(message) ? null : clientCharset(false);
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            for (int i = 0; i < message.length(); ) {
                int ch = message.codePointAt(i);
                i += Character.charCount(ch);
                byte[] code;
                if (ch < 0x80) {
                    code = new byte[] {(byte) ch};
                } else if (c != null) {
                    try {
                        code = c.second.encodeChar(ch);
                    } catch (CobolDescription.Why why) {
                        throw wrong("not supported: the character " + new String(Character.toChars(ch)) + " (U+" + String.format(Locale.ROOT, "%04X", ch)
                                + ") in the message of an error, which " + c.first + ", the character set of NLS_LANG, does not have");
                    }
                } else {
                    throw wrong("the description of the input does not tell NLS_LANG, the character set in which Pro*COBOL gives the text of host "
                            + "variables and of messages (" + CHARSET_PAGES + "), and the message of an error has characters other than ASCII: " + message);
                }
                if (out.size() + code.length > limit) {
                    break;
                }
                // The message of a database of the character set of NLS_LANG has its bytes, which Pro*COBOL gives as they are
                // (GUID-372A5104), while the JDBC driver gives it as characters (SQLException.getMessage): a character which is
                // stored is refused where its bytes are not known from it.
                if (ch >= 0x80) {
                    charactersOfTheDatabase(new String(Character.toChars(ch)), "the message of the error");
                }
                out.writeBytes(code);
            }
            return out.toByteArray();
        }

        /** Puts the bytes of a text in the character set of the client into a place of PIC X, blank-padded. */
        void giveBytes(Place p, byte[] bytes, String text) {
            byte[] target = m.rawBytes(p);
            CobolDescription.giveTextBytes(m.name(p), m.kind(p), target, bytes, text);
            m.write(p, target);
        }

        /** `Executing::sql_number`: an integer in an SQL statement. */
        long sqlNumber(SqlNumber n) {
            if (n.constant != null) {
                return n.constant;
            }
            BigInteger v = CobolDescription.toInteger(number(n.host.value.item));
            if (v == null || v.bitLength() >= 64) {
                throw wrong(n.host.name + " is too large");
            }
            return v.longValue();
        }

        /** `Executing::arraylen_most` */
        Long arraylenMost(Sql s) {
            Long most = null;
            List<Host> all = new ArrayList<>(s.uses);
            all.addAll(s.into);
            for (Host h : all) {
                if (h.occurs == null || h.arraylen == null) {
                    continue;
                }
                BigInteger v = CobolDescription.toInteger(number(h.arraylen.dimension));
                if (v == null || v.signum() < 0 || v.bitLength() > 64) {
                    throw wrong("the dimension " + m.name(h.arraylen.dimension) + " of ARRAYLEN is not a whole number");
                }
                long n = v.longValue();
                if (n == 0) {
                    throw wrong("the dimension " + m.name(h.arraylen.dimension) + " of ARRAYLEN is 0, but it has to be at least 1");
                }
                n = Math.min(n, h.occurs);
                most = most == null ? n : Math.min(most, n);
            }
            return most;
        }

        /** `Executing::row_count`: for how many rows a statement is. */
        long rowCount(Sql s, Long otherwise) {
            SqlRows rows = s.rows;
            if (rows == null) {
                return otherwise == null ? 1 : otherwise;
            }
            Long dimension = arraylenMost(s);
            String text = shortly(s.text);
            long n;
            if (rows.wanted != null) {
                long k = sqlNumber(rows.wanted);
                // OpenESQL: FOR :host_integer is "the maximum number of host array elements processed" (INSERT HRDBRHESQL0K,
                // SELECT INTO HRDBRHESQL0T, FETCH HRDBRHESQL0I of Visual COBOL 11.0), so a larger one is the size of the tables, in
                // each statement with FOR: the smallest of the dimensions and FOR (the page of host arrays, BKDBDBHOSTU002).
                if (rows.most != null && s.openEsql != null) {
                    k = Math.min(k, rows.most);
                }
                if (k > 0 && rows.most != null && k > rows.most) {
                    throw wrong("there are " + k + " rows, but a table only has " + rows.most + ": " + text);
                }
                n = dimension != null ? Math.min(k, dimension) : k;
            } else if (otherwise != null) {
                n = dimension == null ? otherwise : Math.min(otherwise, dimension);
            } else {
                long most = rows.most;
                n = dimension == null ? most : Math.min(most, dimension);
            }
            if (n < 1 || n > 32767) {
                throw wrong("the number of rows is " + n + ", and has to be from 1 to 32767: " + text);
            }
            if (rows.most != null && n > rows.most) {
                throw wrong("there are " + n + " rows, but a table only has " + rows.most + ": " + text);
            }
            return n;
        }

        // -- answers ------------------------------------------------------------------------------------------

        private Result2 only(CobolDescription.Ending ending) {
            Result2 r = new Result2();
            r.ending = ending.copy();
            return r;
        }

        private Result2 forOthers() {
            Result2 r = new Result2();
            r.ending = description.otherSql == null ? new CobolDescription.Ending() : description.otherSql.copy();
            r.isOther = true;
            return r;
        }

        private static List<List<List<CobolDescription.Cell>>> allRows(CobolDescription.Answer a) {
            List<List<List<CobolDescription.Cell>>> all = new ArrayList<>();
            if (a.rows != null) {
                all.add(a.rows);
            }
            all.addAll(a.resultSets);
            for (CobolDescription.Pair<CobolDescription.ItemName, List<List<CobolDescription.Cell>>> o : a.opens) {
                all.add(o.second);
            }
            return all;
        }

        private static boolean hasCell(CobolDescription.Answer a, CobolDescription.Cell.Is is) {
            for (List<List<CobolDescription.Cell>> rows : allRows(a)) {
                for (List<CobolDescription.Cell> row : rows) {
                    for (CobolDescription.Cell c : row) {
                        if (c.is == is) {
                            return true;
                        }
                    }
                }
            }
            return false;
        }

        /** `closed_with_connection` of connections.rs */
        private static final List<String> CLOSED_WITH_CONNECTION = List.of("DISCONNECT", "CONNECT RESET", "COMMIT RELEASE", "ROLLBACK RELEASE", "RESET CONNECTION", "SYNCPOINT");

        /** `closed_with_connection` of connections.rs */
        private static String closedWithConnection(String cursor, String by, String text, boolean fetches) {
            String tells = fetches ? "the pages of OpenESQL tell what a FETCH of a closed cursor gives only with ANSI92ENTRY (pih1742952490398)"
                    : "a cursor \"must be declared and opened before it can be closed\" (CLOSE, upl1742952514415), and no page tells what a CLOSE gives else";
            return by + " closed the cursor " + cursor + ", or may have where it is not known which connection it ends, and " + tells + ": the description of the input needs an answer for " + text;
        }

        /**
         * `Executing::connections_after`: after a statement of OpenESQL which succeeded, the connections which it begins or ends, and the
         * cursors which it closes with them (DISCONNECT, COMMIT and ROLLBACK with RELEASE, RESET CONNECTION, SYNCPOINT).
         */
        private void connectionsAfter(Sql s, List<String> written, List<CobolDescription.Pair<String, String>> values) {
            connectionsChanged(s, withValues(written, values));
            if (s.action.is("Prepare")) {
                Key key = new Key(program.source, s.action.name);
                session.connections.unprepared.remove(key);
                session.connections.prepared.put(key, session.connectionAt(this.at == null ? null : this.at[1]));
            }
        }

        private void connectionsChanged(Sql s, List<String> what) {
            String first = what.isEmpty() ? "" : what.get(0);
            String at = this.at == null ? null : this.at[1];
            if (first.equals("RESET") && what.size() > 1 && what.get(1).equals("CONNECTION") || first.equals("SYNCPOINT")) {
                for (Open open : session.open.values()) {
                    if (!(first.equals("SYNCPOINT") && open.holds)) {
                        open.endedBy = first.equals("SYNCPOINT") ? "SYNCPOINT" : "RESET CONNECTION";
                        open.closed = true;
                    }
                }
                return;
            }
            if ((first.equals("COMMIT") || first.equals("ROLLBACK")) && what.get(what.size() - 1).equals("RELEASE")) {
                session.connectionEnds(session.connectionAt(at), first + " RELEASE");
                return;
            }
            ConnectionChange change = connectionChange(what);
            if (change == null) {
                // One is there which no CONNECT of the run made.
                if (session.connections.names.isEmpty() && !session.connections.none && needsConnection(s.text)) {
                    session.connections.others = true;
                }
                return;
            }
            String by = first.equals("CONNECT") ? "CONNECT RESET" : "DISCONNECT";
            switch (change.kind) {
                case "Connect", "Set" -> {
                    String name = change.host ? KNOWN_NOT : change.name;
                    // SET CONNECTION chooses one of the connections and makes none: a connection which ended stays so.
                    if (change.kind.equals("Set") && (session.connections.none || !change.host && session.connections.isMissing(name))) {
                        return;
                    }
                    session.connections.begins(name);
                    session.connections.current = name;
                    session.connections.currentGone = false;
                }
                case "ConnectAt" -> session.connections.begins(at == null ? KNOWN_NOT : session.connectionAt(at));
                case "All" -> {
                    session.connectionEnds(KNOWN_NOT, by);
                    for (Open open : session.open.values()) {
                        open.closed = true;
                    }
                    session.noConnectionLeft();
                }
                case "Current" -> session.connectionEnds(session.connectionAt(null), by);
                case "Named" -> session.connectionEnds(change.host ? KNOWN_NOT : change.name, by);
                default -> throw new IllegalStateException(change.kind);
            }
        }

        /** `Executing::without_its_connection`: -19701, -19702, or the points USQ072 and USQ130 for a statement whose connection is not there; null else. */
        private CobolDescription.Answer withoutItsConnection(Sql s, List<CobolDescription.Pair<String, String>> values) {
            Connections connections = session.connections;
            boolean executes = s.action.is("Execute");
            List<String> what = withValues(CobolDescription.words(s.text), values);
            ConnectionChange change = executes ? connectionChange(what) : null;
            if (change != null && change.kind.equals("Set") && !change.host) {
                return connections.isMissing(change.name) ? noConnectionOfTheName(s, change.name, "SET CONNECTION to") : null;
            }
            boolean needs = !executes || needsConnection(s.text);
            if (connections.none && needs) {
                boolean ends = !what.isEmpty() && (what.get(0).equals("DISCONNECT") || what.get(0).equals("CONNECT"));
                return noConnection(s, ends ? -19702 : -19701, ends ? "Attempt to close non-existent connection" : "NULL connection name");
            }
            // A FETCH or CLOSE goes to the connection of its cursor, which tells itself whether that ended.
            if (s.action.is("Fetch") || s.action.is("Close") || s.action.is("NextResultSet") || s.action.is("FetchVariable") || s.action.is("CloseVariable")) {
                return null;
            }
            if (change != null) {
                if (change.kind.equals("Named") && !change.host && connections.isMissing(change.name)) {
                    return noConnection(s, -19702, "Attempt to close non-existent connection");
                }
                if (change.kind.equals("Current") && connections.currentGone) {
                    throw noCurrent(s);
                }
                return null;
            }
            if (this.at != null) {
                String name = session.connectionAt(this.at[1]);
                return connections.isMissing(name) ? noConnectionOfTheName(s, name, "a statement AT") : null;
            }
            if (connections.currentGone && needs) {
                throw noCurrent(s);
            }
            return null;
        }

        /** The point USQ130 (`no_current` of to_odbc.rs). */
        private Wrong noCurrent(Sql s) {
            return wrong(refusedAtDecided("USQ130", decide("USQ130"), "not supported: a statement after the current connection ended while others are open, or may be, as no page says which connection is then current, "
                    + "and -19701 is for no connection or \"after all connections have been disconnected\" (hqm1742952528237): " + shortly(s.text)));
        }

        /** The point USQ072 (`no_connection_of_the_name` of to_odbc.rs); accepted, -19701. */
        private CobolDescription.Answer noConnectionOfTheName(Sql s, String name, String by) {
            Unspecified.Decision d = decide("USQ072");
            if (d == null || !d.accepted) {
                throw wrong(refusedAtDecided("USQ072", d, "not supported: " + by + " " + (name == null ? "DEFAULT" : name) + ", which is no connection, as -19701 and -19702 are both for a program which "
                        + "\"refers to a connection which does not exist\", each with the text \"Connection name not found\", and no page says which one comes (SQLCODE Values, hqm1742952528237): " + shortly(s.text)));
            }
            noted(d);
            return noConnection(s, -19701, "Connection name not found");
        }

        private CobolDescription.Answer noConnection(Sql s, int code, String message) {
            if (program.uses.state) {
                throw wrong((session.connections.none ? "no connection is left" : "there is no such connection") + ", so SQLCODE is " + code
                        + ", for which the page gives no SQLSTATE (SQLCODE Values of the messages of Visual COBOL 12.0), and the program uses SQLSTATE: "
                        + "the description of the input needs an answer with `sqlcode` and `sqlstate` for " + shortly(s.text));
            }
            return ownCode(s, code, message);
        }

        /** `Executing::by_its_connection`: of a statement whose answer tells no SQLCODE of its own; and the point USQ131. */
        private CobolDescription.Answer byItsConnection(Sql s, List<CobolDescription.Pair<String, String>> values) {
            boolean ofCursor = s.action.is("Open") || s.action.is("Fetch") || s.action.is("Close") || s.action.is("NextResultSet");
            if (!ofCursor && description.otherSql != null && description.otherSql.code < 0) {
                return null;
            }
            CobolDescription.Answer own = withoutItsConnection(s, values);
            if (own != null) {
                return own;
            }
            String name = s.action.is("ExecutePrepared") || s.action.is("Describe") ? s.action.name : s.action.is("Open") ? cursor().query.prepared : null;
            String by = name == null ? null : session.connections.unprepared.get(new Key(program.source, name));
            if (by != null) {
                throw wrong(refusedAtDecided("USQ131", decide("USQ131"), "not supported: " + shortly(s.text) + ", as " + by + " ended the connection of the statement " + name
                        + " after its PREPARE, and no page of OpenESQL says whether it is still prepared or what this gives; prepare it again after CONNECT"));
            }
            return null;
        }

        /** `Executing::without_an_answer`: the point USQ064 for dynamic SQL which the pages do not allow, where `other-sql` would say that it succeeded. */
        private void withoutAnAnswer(Sql s, String other) {
            boolean ofCursor = s.action.is("Open") || s.action.is("Fetch") || s.action.is("Close") || s.action.is("NextResultSet");
            boolean others = !ofCursor && description.otherSql != null;
            if (others && description.otherSql.code < 0) {
                return;
            }
            String text = s.action.is("Prepare") ? preparing : other;
            if (others && text != null) {
                if (s.action.is("Prepare") || s.action.is("ExecuteImmediate")) {
                    textAllowed(s, text, s.action.is("ExecuteImmediate"));
                } else if (s.action.is("ExecutePrepared")) {
                    markersMatch(s, text);
                }
            }
        }

        /** `Executing::own_code` of to_odbc.rs: a code of OpenESQL itself, whose text is the point USQ059. */
        private CobolDescription.Answer ownCode(Sql s, int code, String message) {
            AreasUse uses = program.uses;
            CobolDescription.Answer a = new CobolDescription.Answer();
            a.statement = List.of();
            a.tellsCode = true;
            a.ending.code = code;
            a.ending.message = message;
            a.ending.fromDatabase = true;
            if (uses.message || uses.passes || uses.whole) {
                String texts = code == -19701 ? "\"NULL connection name\" or \"Connection name not found\"" : "\"Connection name not found\" or \"Attempt to close non-existent connection\"";
                String place = "not supported: SQLERRMC after SQLCODE " + code + ", for which the page gives two texts, " + texts
                        + ", and not which one comes when (hqm1742952528237 of the messages of Visual COBOL 12.0): " + shortly(s.text);
                Unspecified.Decision d = decide("USQ059");
                if (d != null && d.accepted) {
                    noted(d);
                } else {
                    a.ending.messageNotKnown = refusedAtDecided("USQ059", d, place);
                }
            }
            return a;
        }

        /** `Executing::text_allowed` of to_odbc.rs: the point USQ064 for a text of PREPARE or EXECUTE IMMEDIATE. */
        private void textAllowed(Sql s, String dynamic, boolean immediate) {
            List<String> found = notAllowed(dynamic, immediate);
            if (found.isEmpty()) {
                return;
            }
            String says = immediate ? "EXECUTE IMMEDIATE \"cannot contain input parameter markers or host variables\"" : "the text of PREPARE \"cannot contain host variables or comments\"";
            String page = immediate ? "ezh1742952515167 and jmt1742952515913 of Visual COBOL 12.0, HRDBRHESQL0H and HRDBRHESQL0M of 11.0" : "jmt1742952515913 of Visual COBOL 12.0, HRDBRHESQL0M of 11.0";
            dynamicPoint("not supported: " + (immediate ? "EXECUTE IMMEDIATE" : "PREPARE") + " of a text with " + String.join(" and ", found) + ", as " + says + " and singleton SELECT statements \"are not allowed in dynamic SQL statements\" (" + page + "), and no page says what happens then: the SQLCODE list has -19199, \"ESQL Keyword(s) detected in PREPARE/EXECUTE IMMEDIATE statement\", but lists no keywords (hqm1742952528237): " + shortly(s.text));
        }

        /** `Executing::markers_match` of to_odbc.rs: the point USQ064 for EXECUTE. */
        private void markersMatch(Sql s, String dynamic) {
            long markers = CobolDescription.words(dynamic).stream().filter(w -> w.equals("?")).count();
            boolean forHost = s.rows != null && s.rows.wanted != null && s.rows.wanted.host != null;
            int hosts = s.uses.size() - (forHost && !s.uses.isEmpty() ? 1 : 0);
            if (markers == hosts) {
                return;
            }
            dynamicPoint("not supported: EXECUTE with " + hosts + " host variables in USING for a prepared statement with " + markers + " parameter markers, as the page says that their numbers must match (xhp1742952515067 of Visual COBOL 12.0, HRDBRHESQL0G of 11.0), and no page says what happens then: the SQLCODE list has -19313, \"Too few host variables\", but not when it comes (hqm1742952528237): " + shortly(s.text));
        }

        private void dynamicPoint(String place) {
            Unspecified.Decision d = decide("USQ064");
            if (d == null || !d.accepted) {
                throw wrong(refusedAtDecided("USQ064", d, place));
            }
            noted(d);
        }

        /** The text of the PREPARE which is executed, for `withoutAnAnswer`. */
        private String preparing;

        /** `Executing::answered` */
        Result2 answered(Sql s, String other, List<CobolDescription.Pair<String, String>> values) {
            CobolDescription.Description description = this.description;
            // OPEN of an open cursor of OpenESQL: with ANSI92ENTRY -19516 and 07005 (pih1742952490398 of Visual COBOL 12.0), without it by
            // CHECKDUPCURSOR -19516 and 24000 (ssm1742952490517); its text is "Cursor is duplicated" (hqm1742952528237).
            if (s.action.is("Open") && s.openEsql != null && (s.openEsql.checkDupCursor || s.openEsql.ansi92Entry)) {
                Open o = session.open.get(cursorKey());
                if (o != null && o.endedBy == null) {
                    Result2 r = new Result2();
                    r.ending.code = -19516;
                    r.ending.state = s.openEsql.ansi92Entry ? "07005" : "24000";
                    r.ending.message = "Cursor is duplicated";
                    return r;
                }
            }
            // "You cannot use the CURRENT OF clause with a cursor declared with a join", as its ROWID is not of one
            // table (Pro*COBOL Programmer's Guide 10.2, 5-12).
            if (s.action.is("Open") && s.oracle != null && cursor().currentOf && other != null) {
                String why = ofOneTable(other);
                if (why != null) {
                    throw wrong(why + ": " + shortly(s.text));
                }
            }
            // Some databases open it again: so does Pro*COBOL with MODE=ORACLE, while with the other modes the OPEN ended
            // with SQL-02117 already ({@code openedAgain}). OpenESQL closes it and opens it again (NOCHECKDUPCURSOR, ssm1742952490517
            // of Visual COBOL 12.0), or gave an error above. Refused before the database runs the query, as `answered` of sql.rs does.
            if (s.action.is("Open")) {
                Key key = cursorKey();
                boolean opensAgain = s.oracle != null || s.openEsql != null;
                Open was = session.open.get(key);
                if (was != null && was.endedBy == null && !opensAgain) {
                    throw wrong("the cursor " + key.name() + " is open already, and what happens then is not supported");
                }
            }
            // DESCRIBE BIND VARIABLES FOR of OpenESQL describes the input parameters (HRDBRHESQL0C of Visual COBOL 11.0), while the
            // answers of a description of the input describe columns: only a database through ODBC runs it, which Java refuses
            // before the program runs (T0514), as `execute` of cobaltite-description does.
            if (s.action.is("Describe") && s.action.bind) {
                throw wrong("not supported without a database through ODBC: DESCRIBE BIND VARIABLES FOR, as it describes the input parameters (HRDBRHESQL0C), "
                        + "and the answers of a description of the input describe columns: " + shortly(s.text));
            }
            CobolDescription.Answer answer = null;
            Wrong error = null;
            warningsNotTold = false;
            blockCompiled = false;
            codeTold = false;
            if (!toTheDatabase(s, other)) {
                try {
                    answer = answer(s, other, values);
                } catch (Wrong e) {
                    error = e;
                }
                // An answer which tells the SQLCODE decides; one of rows, and `other-sql`, are for a statement which has its connection.
                if (s.openEsql != null && (answer == null || !answer.tellsCode)) {
                    CobolDescription.Answer own = byItsConnection(s, values);
                    if (own != null) {
                        answer = own;
                        error = null;
                    } else if (answer == null) {
                        withoutAnAnswer(s, other);
                    }
                }
                codeTold = answer != null && answer.tellsCode;
            } else {
                // With a database what it refuses is refused.
                // Those of a statement of the runtime itself are not of this one.
                if (session.database != null) {
                    session.database.warnings();
                }
                answer = fromDatabase(s, other, values);
                List<Integer> warnings = session.database == null ? List.of() : session.database.warnings();
                // The client of Oracle hides ORA-24347 behind the end of the rows, ORA-01403 (design/probes/procobol-sqlca).
                if (answer.ending.code == 0) {
                    answer.ending.warnings.addAll(flagsOf(warnings));
                    // One which `compiled` did not take is of a block.
                    blockCompiled = warnings.contains(24344) && !answer.ending.warnings.contains(5);
                    String query = s.action.is("FetchVariable") ? null : other != null ? other : s.action.is("Fetch") ? program.cursor.query.text : s.text;
                    warningsNotTold = warnings.contains(CobolDatabase.NOT_TOLD) && (query == null || hasGroupFunction(CobolDescription.words(query)));
                }
                // `to_database.rs` `finish`: the ROWID of the last row which the statement inserted, updated or deleted, for
                // CALL "SQLROWIDGET".
                answer.ending.rowid = session.database.lastRowid();
            }
            if (answer != null) {
                CobolDescription.Answer a = answer;
                if (s.openEsql == null && hasCell(a, CobolDescription.Cell.Is.DATETIME)) {
                    throw wrong("the answer in line " + a.line + " of the description of the input has a date, a time or a timestamp, which are for OpenESQL: " + shortly(s.text));
                }
                if (hasCell(a, CobolDescription.Cell.Is.BOOLEAN)) {
                    if (s.oracle == null) {
                        throw wrong("the answer in line " + a.line + " of the description of the input has true or false, which are for the BOOLEAN of Pro*COBOL: " + shortly(s.text));
                    }
                    if (s.intoAnsi != null || s.intoOracle != null) {
                        String why = "as the Pro*COBOL Programmer's Guide 23 tells BOOLEAN of descriptors for C only (9.18)";
                        throw wrong("not supported: the answer in line " + a.line + " of the description of the input has true or false for a descriptor, " + why + ": " + shortly(s.text));
                    }
                }
                // "Processing stops at the row that caused the error" (Pro*COBOL Programmer's Guide 10.2, 7-6, 8-8): the rows before it.
                boolean hasTables = s.oracle != null && s.into.stream().anyMatch(h -> h.occurs != null) && !s.action.is("Open");
                if (a.line != 0 && a.ending.code < 0 && a.rows != null && !hasTables) {
                    throw wrong("the answer in line " + a.line + " of the description of the input has rows and an error, which only SELECT INTO and FETCH of "
                            + "Pro*COBOL into host tables have, the rows before the error (Programmer's Guide 10.2, 7-6, 8-8): " + shortly(s.text));
                }
            }
            boolean dynamicBlock = (s.action.is("ExecutePrepared") || s.action.is("ExecuteImmediate")) && other != null && isPlsqlBlock(other);
            if (answer != null) {
                CobolDescription.Answer a = answer;
                // CLOSE of the cursor of a stored procedure of OpenESQL gives what comes back (HRDBRHESQL0L of Visual COBOL 11.0).
                boolean closesCall = s.action.is("Close") && s.openEsql != null && cursor().query.text != null && isOpenEsqlCall(cursor().query.text);
                if (!a.sets.isEmpty() && !s.action.is("Call") && !dynamicBlock && !closesCall) {
                    throw wrong("the answer in line " + a.line + " of the description of the input has `sets`, which is only for CALL: " + shortly(s.text));
                }
                if (!a.opens.isEmpty() && !s.action.is("Call")) {
                    throw wrong("the answer in line " + a.line + " of the description of the input has `opens`, which is only for a block of PL/SQL or CALL, as cursor variables are not supported in dynamic SQL (Pro*COBOL Programmer's Guide 10.2, 6-27): " + shortly(s.text));
                }
            }
            if (s.describes != null || s.describesAnsi != null || s.describesOracle != null) {
                if (answer != null) {
                    Result2 r = only(answer.ending);
                    r.columns = answer.columns;
                    return r;
                }
                if (s.describesAnsi != null && s.describesAnsiIsInput && description.otherSql != null) {
                    return forOthers();
                }
                if (s.describesOracle != null && s.describesOracleIsBind && description.otherSql != null) {
                    return forOthers();
                }
                throw error;
            }
            switch (s.action.kind) {
                case "Open": {
                    Key key = cursorKey();
                    Open was = session.open.get(key);
                    CobolDescription.Answer a = required(answer, error);
                    if (a.ending.code < 0) {
                        return only(a.ending);
                    }
                    if (a.rows == null) {
                        throw lacks(a, "rows", "a cursor is opened");
                    }
                    Cursor c = cursor();
                    String text = c.query.prepared != null ? other : null;
                    boolean forUpdate = s.oracle != null && (c.currentOf || other != null && CobolDatabase.isForUpdate(other));
                    String database = this.at == null ? null : this.at[1];
                    Open open = new Open();
                    open.text = text;
                    open.statement = c.query.prepared;
                    open.rows = a.rows;
                    open.at = new ArrayList<>(List.of(At.row(0)));
                    open.size = 1;
                    open.fetched = 0;
                    open.holds = c.holds;
                    open.forUpdate = forUpdate;
                    open.scrolls = c.scrolls;
                    open.endedBy = null;
                    open.database = database;
                    open.connection = session.connectionAt(database);
                    open.resultSets = new ArrayDeque<>(a.resultSets);
                    open.releases = releases(s);
                    session.closed.remove(key);
                    session.open.put(key, open);
                    return only(a.ending);
                }
                case "Fetch": {
                    Key key = cursorKey();
                    String name = key.name();
                    boolean isRowset = s.action.isRowset;
                    boolean isTable = s.into.stream().anyMatch(h -> h.occurs != null) || s.intoAnsi != null || s.intoOracle != null && s.rows != null;
                    Long size;
                    if (!isRowset) {
                        size = null;
                    } else {
                        Open o = session.open.get(key);
                        size = o == null ? 1 : o.size;
                    }
                    Long n = isRowset || isTable ? Long.valueOf(rowCount(s, size)) : null;
                    FetchFrom from = s.action.fetchFrom;
                    Start start = switch (from.kind) {
                        case "Absolute", "Relative" -> new Start(from.kind, sqlNumber(from.number));
                        default -> new Start(from.kind, 0);
                    };
                    Cursor c = cursor();
                    // `may_count`: SQLERRD(1) and SQLERRD(2) as the rows of the cursor are of Db2 (Pro*COBOL: USQ057).
                    boolean mayCount = c.scrolls && !Boolean.FALSE.equals(c.countsRows) && s.oracle == null && s.openEsql == null;
                    boolean scrolls = c.scrolls;
                    if (answer != null) {
                        CobolDescription.Answer a = answer;
                        // OpenESQL: some rows, but fewer than the elements of the tables, of which no page gives the SQLCODE (the
                        // point USQ089): the answer has to tell it.
                        if (n != null && s.openEsql != null && !a.tellsCode) {
                            int given = a.rows == null ? 0 : a.rows.size();
                            if (given >= 1 && given < n) {
                                throw lacks(a, "sqlcode", "there are less rows than in the tables, and no page of OpenESQL gives the SQLCODE then (USQ089)");
                            }
                        }
                        Result2 result;
                        if (s.into.isEmpty() && s.intoAnsi == null && s.intoOracle == null) {
                            if (a.rows != null) {
                                throw noPlaceForRows(a.line, s);
                            }
                            result = only(a.ending);
                        } else if (n == null) {
                            result = singleRow(s, a, description);
                        } else {
                            result = severalRows(s, a, (int) (long) n, description);
                        }
                        if (scrolls && s.oracle != null && a.line == 0) {
                            // Where the database says that the cursor is; after a FETCH beyond its rows not known (`beyondRows`).
                            Open o = session.open.get(key);
                            if (o != null && a.ending.rows != null) {
                                o.at = new ArrayList<>(List.of(At.row(a.ending.rows)));
                            } else if (o != null && result.ending.code == notFound(description, s)) {
                                o.at.clear();
                            }
                        }
                        // An error at a row of host tables: the rows before it count (7-6), those of the database or of an answer which has
                        // them and no `row-count`.
                        boolean stopped = result.ending.code < 0 && s.oracle != null && n != null && !scrolls && hasRowsBefore(a);
                        // OpenESQL keeps the count of `severalRows`, "the number of rows actually fetched" by this FETCH (FETCH,
                        // HRDBRHESQL0I of Visual COBOL 11.0).
                        if ((n != null || s.oracle != null) && s.openEsql == null && (!s.into.isEmpty() || s.intoAnsi != null || s.intoOracle != null) && !isRowset
                                && (result.ending.code >= 0 || s.oracle != null && result.count != null)) {
                            Open open = session.open.get(key);
                            // A scrollable cursor of Pro*COBOL: the largest number of a row which it processed (Pro*C/C++
                            // Programmer's Guide 19c, 8.4.4); the answer tells the number of the row where it is now.
                            Integer at = scrolls && s.oracle != null ? a.ending.rows : null;
                            int all;
                            if (open == null) {
                                all = result.rows.size();
                            } else {
                                if (at != null) {
                                    open.fetched = Math.max(open.fetched, at);
                                } else {
                                    open.fetched += result.rows.size();
                                }
                                all = open.fetched;
                            }
                            result.count = all;
                            if (at != null || stopped) {
                                // It is where the cursor is, or the rows of this FETCH alone, not SQLERRD(3).
                                result.ending.rows = null;
                            }
                        }
                        if (mayCount) {
                            result.hasTotal = true;
                            result.totalWhy = "whether Db2 tells the rows of the cursor " + name + " in SQLERRD(1) and SQLERRD(2) after this FETCH is not known, as it has its own answer in the description of the input: " + shortly(s.text);
                        }
                        return result;
                    }
                    Boolean countsRows = c.countsRows;
                    Open open = session.open.get(key);
                    if (s.openEsql != null && s.openEsql.ansi92Entry && (open == null || open.closed)) {
                        return notOpen(s);
                    }
                    if (open == null) {
                        throw wrong("the cursor " + name + " is not open, and the description of the input has no answer for " + s.text);
                    }
                    if (s.openEsql != null && open.endedBy != null && CLOSED_WITH_CONNECTION.contains(open.endedBy)) {
                        throw wrong(closedWithConnection(name, open.endedBy, s.text, true));
                    }
                    if (open.endedBy != null) {
                        throw wrong("whether the cursor " + name + " is still open after " + open.endedBy + " depends on the database: the description of the input needs an answer for " + s.text);
                    }
                    // A scrollable cursor of Pro*COBOL (Programmer's Guide 23, 5.6.1.3), by OCI: rows are numbered from 1,
                    // CURRENT is RELATIVE 0, and a FETCH which does not get its row is NOT FOUND (OCI Programmer's Guide 19c,
                    // OCIStmtFetch2). SQLERRD(3) is the largest number of a row which it processed (Pro*C/C++ Programmer's Guide
                    // 19c, 8.4.4). Where it is after a FETCH beyond its rows, none of them tells.
                    if (s.oracle != null && scrolls) {
                        if (n != null) {
                            throw wrong("not supported yet: host tables with a scrollable cursor of Pro*COBOL: " + shortly(s.text));
                        }
                        Long here = open.at.isEmpty() ? null : open.at.get(0).last();
                        long rowsThere = open.rows.size();
                        long row;
                        switch (start.kind()) {
                            case "First" -> row = 1;
                            case "Last" -> row = rowsThere;
                            case "Absolute" -> row = start.n();
                            case "Before", "After" -> throw wrong("not supported: FETCH BEFORE and AFTER, which are of Db2 and not of Pro*COBOL (Programmer's Guide 23, 5.6.1.3): " + shortly(s.text));
                            default -> {
                                if (here == null) {
                                    throw wrong(beyondRows(name) + ": the description of the input needs an answer for " + shortly(s.text));
                                }
                                row = switch (start.kind()) {
                                    case "Next" -> here + 1;
                                    case "Prior" -> here - 1;
                                    case "Current" -> here;
                                    default -> here + start.n();
                                };
                            }
                        }
                        Result2 r = new Result2();
                        if (row >= 1 && row <= rowsThere) {
                            open.at.clear();
                            open.at.add(At.row(row));
                            open.fetched = (int) Math.max(open.fetched, row);
                            r.rows = new ArrayList<>(List.of(open.rows.get((int) row - 1)));
                        } else {
                            open.at.clear();
                            r.ending.code = notFound(description, s);
                        }
                        r.count = open.fetched;
                        return r;
                    }
                    long total = open.rows.size();
                    List<Fetched> all = new ArrayList<>();
                    try {
                        for (At at : open.at) {
                            all.add(fetched(at, start, n, total));
                        }
                    } catch (CobolDescription.Why why) {
                        throw wrong("not supported: " + why.getMessage() + ": " + shortly(s.text));
                    }
                    At rows = all.get(0).rows();
                    Found found = all.get(0).found();
                    for (Fetched x : all) {
                        if (!x.rows().equals(rows) || x.found() != found) {
                            throw wrong("where the cursor " + name + " is after a FETCH beyond its rows is not certain: the description of the input needs an answer for " + shortly(s.text));
                        }
                    }
                    // OpenESQL: "If there are no more rows to fetch SQLCODE is set to 100" (FETCH, HRDBRHESQL0I of Visual COBOL
                    // 11.0, wyi1742952484157 of 12.0); of a FETCH into tables which gets some rows, but fewer than their elements,
                    // no page gives the SQLCODE: the point USQ089, before the host variables get anything.
                    long gets = Math.max(rows.last() - rows.first() + 1, 0);
                    if (n != null && s.openEsql != null && found == Found.NOT_ALL && gets >= 1 && gets < n) {
                        throw wrong(refusedAt("USQ089", "not supported: a FETCH into host tables of " + n + " elements which gets fewer rows, " + gets
                            + ", as the page of FETCH of OpenESQL gives 100 when there are no more rows to fetch, but no page gives the SQLCODE of one which gets some, but fewer (FETCH, HRDBRHESQL0I of Visual COBOL 11.0); an answer in the description of the input can give it with its sqlcode: "
                            + shortly(s.text)));
                    }
                    open.at.clear();
                    for (Fetched x : all) {
                        for (At at : x.to()) {
                            At here = isRowset ? at : At.row(at.last());
                            if (!open.at.contains(here)) {
                                open.at.add(here);
                            }
                        }
                    }
                    if (!start.kind().equals("Before") && !start.kind().equals("After")) {
                        open.size = n != null && isRowset ? n : 1;
                    }
                    List<List<CobolDescription.Cell>> got = new ArrayList<>(open.rows.subList((int) rows.first() - 1, (int) rows.last()));
                    open.fetched += got.size();
                    CobolDescription.Ending ending = new CobolDescription.Ending();
                    if (found == Found.NOT_ALL) {
                        ending.code = notFound(description, s);
                    } else if (found == Found.NOT_ALL_BEFORE) {
                        ending.code = 20237;
                        ending.state = "02504";
                    }
                    Integer count;
                    if (s.openEsql != null) {
                        count = got.size();
                    } else if (n != null && isRowset) {
                        count = got.size();
                    } else if (n != null || s.oracle != null) {
                        count = open.fetched;
                    } else {
                        count = null;
                    }
                    boolean after = open.at.equals(List.of(At.row(total + 1)));
                    boolean isLast = start.kind().equals("Last") && found == Found.ALL;
                    boolean onLast = open.at.stream().anyMatch(at -> at.last() >= total);
                    Result2 r = new Result2();
                    r.rows = got;
                    r.ending = ending;
                    r.count = count;
                    if (Boolean.TRUE.equals(countsRows) && (after || isLast)) {
                        r.hasTotal = true;
                        r.total = total;
                    } else if (Boolean.TRUE.equals(countsRows) && onLast) {
                        r.hasTotal = true;
                        r.totalWhy = "whether Db2 tells the rows of the cursor " + name + " in SQLERRD(1) and SQLERRD(2) when a FETCH other than LAST ends on the last row is not clear: " + shortly(s.text);
                    } else if (countsRows == null && (after || isLast || onLast)) {
                        r.hasTotal = true;
                        r.totalWhy = refusedAt("USQ029", "whether Db2 tells the rows of the cursor " + name + " in SQLERRD(1) and SQLERRD(2) is not known, as it is neither INSENSITIVE nor SENSITIVE STATIC: " + shortly(s.text));
                    }
                    return r;
                }
                case "FetchVariable":
                    return fetchVariable(s, s.action.host, answer, error);
                case "CloseVariable": {
                    long handle = cursorHandle(s, s.action.host);
                    Open open = session.variables.remove(handle);
                    if (answer != null) {
                        return only(answer.ending);
                    }
                    if (open != null && open.endedBy == null) {
                        return new Result2();
                    }
                    if (description.otherSql != null) {
                        return forOthers();
                    }
                    throw error;
                }
                case "NextResultSet": {
                    if (answer != null) {
                        if (answer.rows != null) {
                            throw wrong("the answer in line " + answer.line + " of the description of the input has rows, but the result sets of a cursor are in `result-sets` of the answer of its OPEN");
                        }
                        if (answer.ending.code < 0) {
                            return only(answer.ending);
                        }
                    }
                    Key key = cursorKey();
                    Open open = session.open.get(key);
                    if (open == null || open.endedBy != null) {
                        throw wrong("the cursor " + key.name() + " is not open, and what GET NEXT RESULT SET does then is not supported");
                    }
                    List<List<CobolDescription.Cell>> rows = open.resultSets.pollFirst();
                    if (rows != null) {
                        open.rows = rows;
                        open.at = new ArrayList<>(List.of(At.row(0)));
                        open.size = 1;
                        open.fetched = 0;
                        return new Result2();
                    }
                    Result2 r = new Result2();
                    r.ending.code = notFound(description, s);
                    r.ending.state = "02000";
                    return r;
                }
                case "Close": {
                    if (answer != null && !answer.sets.isEmpty()) {
                        Sql ofCall = s.copy();
                        ofCall.uses = cursor().query.uses;
                        if (!setByCall(ofCall, answer)) {
                            return nullWithoutIndicator(s);
                        }
                    }
                    Key closeKey = cursorKey();
                    Open ended = session.open.get(closeKey);
                    if (answer == null && s.openEsql != null && ended != null && ended.endedBy != null && CLOSED_WITH_CONNECTION.contains(ended.endedBy)) {
                        throw wrong(closedWithConnection(closeKey.name(), ended.endedBy, s.text, false));
                    }
                    Open open = noLongerOpen(closeKey);
                    Result2 closing;
                    if (answer != null) {
                        closing = only(answer.ending);
                    } else if (open != null && open.endedBy == null) {
                        closing = new Result2();
                    } else if (description.otherSql != null) {
                        closing = forOthers();
                    } else {
                        throw error;
                    }
                    // Pro*COBOL: a cursor which CLOSE closed, whose CLOSE again is settled (`notClosed`).
                    if (open != null && s.oracle != null && closing.ending.code >= 0) {
                        session.closed.put(closeKey, open.database);
                    }
                    return closing;
                }
                default:
                    break;
            }
            if (s.action.is("Call") && (!s.uses.isEmpty() || !s.into.isEmpty())) {
                CobolDescription.Answer a = required(answer, error);
                if (a.rows != null && s.into.isEmpty()) {
                    throw wrong("the answer in line " + a.line + " of the description of the input has rows, but CALL needs `sets`");
                }
                if (!a.sets.isEmpty() && !setByCall(s, a)) {
                    return nullWithoutIndicator(s);
                }
                openVariables(s, a);
                if (s.into.isEmpty()) {
                    return only(a.ending);
                }
                return returned(s, a, description);
            }
            if ((s.action.is("ExecutePrepared") || s.action.is("ExecuteImmediate")) && dynamicBlock) {
                CobolDescription.Answer a = required(answer, error);
                if (a.rows != null) {
                    throw wrong("the answer in line " + a.line + " of the description of the input has rows, but a block of PL/SQL gives its values back with `sets`: " + shortly(s.text));
                }
                if (!a.sets.isEmpty() && !setByDynamicCall(s, other == null ? "" : other, a)) {
                    return nullWithoutIndicator(s);
                }
                return only(a.ending);
            }
            if (s.into.stream().anyMatch(h -> h.occurs != null)) {
                CobolDescription.Answer a = required(answer, error);
                int n = (int) rowCount(s, null);
                int gotRows = a.rows == null ? n : a.rows.size();
                if (gotRows >= 1 && gotRows < n && !a.tellsCode) {
                    throw lacks(a, "sqlcode", "there are less rows than in the tables");
                }
                Result2 result = severalRows(s, a, n, description);
                // The rows of an answer before its error (7-6).
                if (s.oracle != null && result.ending.code < 0 && hasRowsBefore(a)) {
                    result.ending.rows = result.rows.size();
                }
                return result;
            }
            // The row of RETURNING goes into the INTO descriptor of EXECUTE and OPEN (10-17, 10-18).
            if (!s.into.isEmpty() || s.intoAnsi != null) {
                Result2 r = singleRow(s, required(answer, error), description);
                Integer count = s.oracle != null && r.ending.code >= 0 ? Integer.valueOf(r.rows.size()) : null;
                if (r.count == null) {
                    r.count = count;
                }
                return r;
            }
            if (answer != null && answer.rows != null) {
                if (s.action.is("ExecuteImmediate") && s.openEsql != null) {
                    return rowsDiscarded(answer);
                }
                throw noPlaceForRows(answer.line, s);
            }
            if (answer != null) {
                return only(answer.ending);
            }
            if (description.otherSql != null) {
                return forOthers();
            }
            throw error;
        }

        /** `not_open` of open_esql_errors.rs: FETCH of a cursor of OpenESQL which is not open, with ANSI92ENTRY. */
        private static Result2 notOpen(Sql s) {
            Result2 r = new Result2();
            r.ending.code = -19519;
            r.ending.state = "24000";
            r.ending.messageNotKnown = "SQLERRMC after SQLCODE -19519, for which no page of OpenESQL gives a text (hqm1742952528237 of the messages of Visual COBOL 12.0): " + shortly(s.text);
            return r;
        }

        /** `rows_discarded` of open_esql_errors.rs: EXECUTE IMMEDIATE of OpenESQL whose answer has rows (ezh1742952515167 of Visual COBOL 12.0). */
        private Result2 rowsDiscarded(CobolDescription.Answer a) {
            Result2 r = only(a.ending);
            if (!a.tellsCode && !a.rows.isEmpty()) {
                r.ending.code = 1;
            }
            return r;
        }

        /** `Executing::null_fetched`: after a FETCH of OpenESQL which got a NULL for a host variable without an indicator (wyi1742952484157 of Visual COBOL 12.0). */
        private Result2 nullFetched(Sql s, Result2 result) {
            CobolDescription.Ending ending = result.ending;
            if (s.openEsql.ansi92Entry && ending.code == 0 && !codeTold) {
                String why = " after SQLCODE -19425, a NULL without an indicator, for which no page of OpenESQL gives it (wyi1742952484157, hqm1742952528237 of Visual COBOL 12.0): " + shortly(s.text);
                Result2 r = new Result2();
                r.ending.code = -19425;
                r.ending.state = "22002";
                r.ending.warnings.add(2);
                r.ending.rowsNotKnown = "SQLERRD(3)" + why;
                r.ending.messageNotKnown = "SQLERRMC" + why;
                return r;
            }
            if (ending.state == null) {
                ending.state = "22002";
            }
            if (!ending.warnings.contains(2)) {
                ending.warnings.add(2);
            }
            return result;
        }

        private static CobolDescription.Answer required(CobolDescription.Answer answer, Wrong error) {
            if (answer == null) {
                throw error;
            }
            return answer;
        }

        // -- the database of [database] (`to_database.rs`) -------------------------------------------------------------

        /** `SELECTED`: the name of the cursor of a SELECT INTO, which is not one of the program. */
        static final String SELECTED = "SELECT INTO";
        /** That of a query which EXECUTE or EXECUTE IMMEDIATE executes. */
        static final String EXECUTED_QUERY = "EXECUTE of a query";

        /** The refusal of `from_database`. */
        private static Wrong refuseWithDatabase(String why, String text) {
            return wrong("not supported with a database yet: " + why + ": " + text);
        }

        /** `raws_differ` of to_database.rs: why a FETCH is refused which puts the column `n` into `name` otherwise than another FETCH of the same cursor. */
        static String rawsDiffer(String name, int n, boolean raw, String of, String defined) {
            String raws = "host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW";
            String self = raw ? "which is no " + raws : "a " + raws;
            String other = raw ? "one" : "a host variable of another kind";
            String comes = raw ? "as its bytes" : "as hexadecimal characters";
            String takes = raw ? "hexadecimal characters" : "its bytes";
            return name + ", " + self + ", gets the column " + n + " of " + of + " into " + other + ", so that a RAW column is " + defined + " to come " + comes
                    + ", where " + name + " takes " + takes + " (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31)";
        }

        private static boolean isVariable(Host h) {
            return "Cursor".equals(h.handle);
        }

        private static List<Host> usesAndInto(Sql s) {
            List<Host> all = new ArrayList<>(s.uses);
            all.addAll(s.into);
            return all;
        }

        private static boolean isDml(String t) {
            List<String> w = CobolDescription.words(t);
            return !w.isEmpty() && List.of("INSERT", "UPDATE", "DELETE", "MERGE").contains(w.get(0));
        }

        private static String afterFirstSpace(String text) {
            int sp = text.indexOf(' ');
            return sp < 0 ? "" : text.substring(sp + 1);
        }

        /** `Executing::connection_key`: the connection of AT, or the current one; KNOWN_NOT when it is not known. */
        String connectionKey() {
            if (this.at != null) {
                return connectionName(this.at[1]);
            }
            return session.connectionKnown ? session.connection : KNOWN_NOT;
        }

        /** `Executing::commits_each`: OpenESQL, whether a statement is committed after it (HRDBRHSQLO06, GUID-89019343). */
        boolean commitsEach(OpenEsqlOptions o) {
            String key = connectionKey();
            if (key == KNOWN_NOT) {
                return o.commitsEach();
            }
            Boolean set = session.autocommit.get(key);
            return !session.begun.contains(key) && (set != null ? set : o.commitsEach());
        }

        /** `Executing::autocommit_refused` */
        String autocommitRefused(String text) {
            List<String> w = CobolDescription.words(text);
            String first = w.isEmpty() ? "" : w.get(0);
            String second = w.size() > 1 ? w.get(1) : "";
            boolean sets = first.equals("SET") && second.equals("AUTOCOMMIT") || first.equals("BEGIN") && (second.equals("TRAN") || second.equals("TRANSACTION"));
            if (sets && !session.connectionKnown) {
                return "as the current connection was chosen by a host variable, whose autocommit mode is not followed here (SET AUTOCOMMIT, HRDBRHSQLO06)";
            }
            ConnectionChange change = connectionChange(w);
            boolean byHost = change != null && change.host;
            if (byHost && !(session.autocommit.isEmpty() && session.begun.isEmpty())) {
                return "as it names a connection by a host variable after SET AUTOCOMMIT or BEGIN TRANSACTION gave a connection its own autocommit mode, which is then not followed here (SET AUTOCOMMIT, HRDBRHSQLO06)";
            }
            return null;
        }

        /**
         * `Executing::autocommits`: OpenESQL after a statement. SET AUTOCOMMIT sets the autocommit mode of the connection; in it
         * BEGIN TRANSACTION starts a transaction which the next COMMIT or ROLLBACK ends; CONNECT starts a connection with the mode
         * of the directives and DISCONNECT ends one; each other statement is committed after it, and whether that closes the open
         * cursors no page tells (HRDBRHSQLO06, GUID-89019343).
         */
        void autocommits(OpenEsqlOptions o, List<String> what, int code, boolean ends) {
            ConnectionChange change = code >= 0 ? connectionChange(what) : null;
            if (change != null) {
                switch (change.kind) {
                    case "Connect" -> {
                        if (!change.host) {
                            session.autocommit.remove(change.name);
                            session.begun.remove(change.name);
                        }
                        session.connectionKnown = !change.host;
                        session.connection = change.host ? null : change.name;
                    }
                    case "ConnectAt" -> {
                        if (this.at != null) {
                            String key = connectionName(this.at[1]);
                            session.autocommit.remove(key);
                            session.begun.remove(key);
                        }
                    }
                    case "Set" -> {
                        session.connectionKnown = !change.host;
                        session.connection = change.host ? null : change.name;
                    }
                    case "All" -> {
                        session.autocommit.clear();
                        session.begun.clear();
                        session.connectionKnown = true;
                        session.connection = null;
                    }
                    case "Current" -> {
                        if (session.connectionKnown) {
                            session.autocommit.remove(session.connection);
                            session.begun.remove(session.connection);
                        }
                    }
                    case "Named" -> {
                        if (!change.host) {
                            session.autocommit.remove(change.name);
                            session.begun.remove(change.name);
                        }
                    }
                    default -> throw new IllegalStateException(change.kind);
                }
                return;
            }
            String first = what.isEmpty() ? "" : what.get(0);
            String second = what.size() > 1 ? what.get(1) : "";
            String key = connectionKey();
            if (first.equals("SET") && second.equals("AUTOCOMMIT")) {
                if (key != KNOWN_NOT && code >= 0) {
                    session.autocommit.put(key, what.stream().skip(2).anyMatch(w -> w.endsWith("ON")));
                }
                return;
            }
            if (ends) {
                if (key != KNOWN_NOT) {
                    session.begun.remove(key);
                }
                return;
            }
            boolean commits = commitsEach(o);
            if (first.equals("BEGIN") && (second.equals("TRAN") || second.equals("TRANSACTION"))) {
                if (key != KNOWN_NOT && commits && code >= 0) {
                    session.begun.add(key);
                }
                return;
            }
            // All open cursors are marked, also those WITH HOLD and those which CLOSE_ON_COMMIT=NO or UNOPTIMIZED keep open
            // after COMMIT (see Executing::autocommits): a mark only asks for the answer of the next FETCH.
            if (commits) {
                for (Open open : session.open.values()) {
                    if (open.endedBy == null) {
                        open.endedBy = "the commit of autocommit mode";
                    }
                }
            }
        }

        /**
         * `Executing::to_the_database`: whether the database of `[database]` executes a statement, and not the answers of the
         * description (docs/using/input/databases.md, "A database for Pro*COBOL"): with `connect` each statement but the blocks of PL/SQL of
         * `plsql = "mock"`; without it only the blocks of `plsql = "interpreter"`.
         */
        boolean toTheDatabase(Sql s, String other) {
            CobolDescription.Database d = description.database;
            if (d == null) {
                return false;
            }
            // CALL of SQL, and CREATE or DROP of stored subprograms and packages, are the interpreter's when it has the
            // blocks: with plsql = "interpreter" it keeps them (Executing::to_the_database of cobaltite-description).
            boolean block = switch (s.action.kind) {
                case "Call" -> isPlsqlBlock(s.text) || CobolDescription.words(s.text).stream().findFirst().map("CALL"::equals).orElse(false);
                case "ExecutePrepared", "ExecuteImmediate" -> other != null && (isPlsqlBlock(other) || isStoredDdl(other));
                case "Execute" -> isStoredDdl(s.text);
                default -> false;
            };
            return block ? !d.mock() : d.connect() != null;
        }

        /** `Executing::not_connected`: whether the program is not logged on to the database of the statement; false too where the answers stand for it. */
        private boolean notConnected() {
            CobolDescription.Database d = description.database;
            if (d == null || d.connect() == null) {
                return false;
            }
            if (session.database == null) {
                session.database = CobolDatabase.open(description);
            }
            session.database.at((context == 0 ? "" : Long.toUnsignedString(context)) + "@" + (this.at == null ? "" : this.at[1]));
            try {
                session.database.connected();
                return false;
            } catch (CobolDatabase.Failed f) {
                if (f.code == null) {
                    throw wrong(f.getMessage());
                }
                return true;
            }
        }

        /** `Executing::from_database`: what the database of [database] gives to a statement. */
        CobolDescription.Answer fromDatabase(Sql s, String other, List<CobolDescription.Pair<String, String>> allValues) {
            String text = shortly(s.text);
            if (s.oracle == null) {
                throw refuseWithDatabase("a database is only for Pro*COBOL", text);
            }
            // The host variable of AT has the name of the connection, and is no bind variable: the value which it has is last.
            SqlText atHost = s.action.is("Open") ? (program.cursor == null ? null : program.cursor.at) : s.at;
            List<CobolDescription.Pair<String, String>> values = atHost != null && atHost.host != null ? allValues.subList(0, Math.max(allValues.size() - 1, 0)) : allValues;
            if (s.describes != null || s.through != null) {
                throw refuseWithDatabase("an SQLDA of Db2", text);
            }
            boolean byDescriptor = s.describesAnsi != null || s.usingAnsi != null || s.intoAnsi != null || s.describesOracle != null || s.usingOracle != null || s.intoOracle != null;
            // FOR n with a descriptor of ANSI dynamic SQL or an SQLDA: n elements of each value, for a batch of rows of EXECUTE and FETCH
            // (Pro*COBOL Programmer's Guide 10.2, "Using Tables for Bulk Operations", 10-7; "Using Host Tables with Method 4", 11-33).
            Integer descriptorN = byDescriptor && s.rows != null ? (Integer) (int) rowCount(s, null) : null;
            // The INTO descriptor of EXECUTE is for RETURNING (10-17; `returningInto`).
            boolean isReturning = s.intoAnsi != null && s.action.is("ExecutePrepared");
            if ((s.intoAnsi != null || s.intoOracle != null) && !s.action.is("Fetch") && !isReturning) {
                throw refuseWithDatabase("INTO a descriptor or an SQLDA other than that of FETCH and of RETURNING", text);
            }
            if (s.describesAnsi != null && !s.describesAnsiIsInput && s.oracle.typeCodeAnsi) {
                throw refuseWithDatabase("DESCRIBE OUTPUT with TYPE_CODE=ANSI, as no guide tells which ANSI code a NUMBER, a CHAR or a DATE column gets (Pro*COBOL Programmer's Guide 10.2, 10-3, 10-9, 10-12)", text);
            }
            List<Host> both = usesAndInto(s);
            if (both.stream().anyMatch(h -> h.handle != null && !isVariable(h) && !h.handle.equals("Rowid") && !isLob(h.handle))) {
                throw refuseWithDatabase("runtime contexts", text);
            }
            if (both.stream().anyMatch(h -> isLobHost(h) && h.occurs != null)) {
                throw refuseWithDatabase("host tables of locators of LOBs", text);
            }
            boolean callOrVariable = s.action.is("Call") || s.action.is("FetchVariable") || s.action.is("CloseVariable");
            if (both.stream().anyMatch(CobolSql.Executing::isVariable) && !callOrVariable) {
                throw wrong("not supported: a cursor variable other than in a block of PL/SQL, CALL, FETCH and CLOSE, as only a block or a procedure opens one and \"cursor variables are not supported in dynamic SQL\" (Pro*COBOL Programmer's Guide 10.2, 6-23, 6-27): " + text);
            }
            if (s.into.stream().anyMatch(CobolSql.Executing::isVariable)) {
                throw refuseWithDatabase("CALL ... INTO a cursor variable", text);
            }
            Map<String, String> variables = new HashMap<>();
            if (s.action.is("Call")) {
                for (Host h : s.uses) {
                    if (!isVariable(h)) {
                        continue;
                    }
                    long handle = cursorHandle(s, h);
                    Open o = session.variables.get(handle);
                    if (o != null && o.endedBy == null) {
                        throw refuseWithDatabase("a block given the cursor variable " + h.name + ", which is open, as it would be passed IN as well (G 6-23)", text);
                    }
                    variables.put(h.name, CobolDatabase.variableCursor(handle));
                }
            }
            String variable = s.action.is("FetchVariable") || s.action.is("CloseVariable") ? CobolDatabase.variableCursor(cursorHandle(s, s.action.host)) : null;
            // `defines` of to_database.rs: the first FETCH of a cursor variable defines the columns which it puts into PIC N in the
            // national character set (`Database.nationals`, 14.8.5); a later one which puts a column otherwise is refused before it
            // fetches: into a host variable which takes the bytes of NLS_LANG one which is national now, and into PIC N one which is
            // not, whose CHAR data comes through OCI in the set of NLS_LANG, where that lacks characters of the database (the JDBC
            // driver has not that set, but the Java runtime refuses the same).
            // The same for those which it puts into RAW host variables (`isRaw`), whose RAW columns it defines as bytes: a later
            // FETCH which puts a column otherwise is refused, either way (Table 4-9 on 4-31).
            Long definesHandle = null;
            List<Boolean> definesNationals = null;
            List<Boolean> definesRaws = null;
            if (s.action.is("FetchVariable")) {
                long handle = cursorHandle(s, s.action.host);
                List<Boolean> nationals = new ArrayList<>();
                List<Boolean> raws = new ArrayList<>();
                for (Host h : s.into) {
                    nationals.add(isNational(h));
                    raws.add(isRaw(h));
                }
                Open o = session.variables.get(handle);
                if (o != null && o.nationals == null) {
                    definesHandle = handle;
                    definesNationals = nationals;
                    definesRaws = raws;
                } else if (o != null) {
                    for (int i = 0; i < s.into.size(); i++) {
                        Host h = s.into.get(i);
                        boolean raw = i < o.raws.size() && o.raws.get(i);
                        if (raw != raws.get(i)) {
                            throw refuseWithDatabase(rawsDiffer(h.name, i + 1, raw, "a cursor variable which its first FETCH puts", "defined"), text);
                        }
                        boolean national = i < o.nationals.size() && o.nationals.get(i);
                        if (national && !nationals.get(i) && takesBytes(h)) {
                            throw refuseWithDatabase(h.name + ", which takes the bytes of the character set of NLS_LANG, gets the column " + (i + 1)
                                    + " of a cursor variable which its first FETCH puts into a PIC N host variable, so that it is defined in the national"
                                    + " character set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5)", text);
                        }
                        String why = !national && nationals.get(i) && clientCharset(false) != null ? nationalLossless(h.name) : null;
                        if (why != null) {
                            throw wrong(why + ": " + text);
                        }
                    }
                }
            }
            boolean fetchesTables = (s.action.is("Fetch") && !s.action.isRowset || s.action.is("FetchVariable")) && s.uses.stream().allMatch(h -> h.occurs == null)
                    && !s.into.isEmpty() && s.into.stream().allMatch(h -> h.occurs != null);
            boolean hasTables = descriptorN == null && s.rows != null || both.stream().anyMatch(h -> h.occurs != null);
            List<String> textWords = CobolDescription.words(s.text);
            // A locator of a LOB is a LOB of the database which the statements of LOBs work on (G 13-5, 13-8): SELECT INTO
            // and FETCH get them, a statement sends them as the locators which they are, and RETURNING ... INTO gets them.
            boolean returnsInto = s.action.is("Execute") && !s.into.isEmpty() && textWords.stream().anyMatch(w -> w.equals("RETURNING") || w.equals("RETURN"));
            boolean putsOne = (s.action.is("Execute") && (!textWords.isEmpty() && textWords.get(0).equals("SELECT") || returnsInto)
                    || s.action.is("Fetch") && !s.action.isRowset)
                    && s.rows == null && s.into.stream().allMatch(h -> h.occurs == null);
            if (s.into.stream().anyMatch(this::isLobHost) && !putsOne) {
                throw refuseWithDatabase("locators of LOBs into which other than SELECT INTO, FETCH or RETURNING without host tables puts them", text);
            }
            // The handle of each locator of INTO, and its kind; null for the others.
            List<CobolDatabase.LocatorSlot> lobInto = new ArrayList<>();
            if (s.into.stream().anyMatch(this::isLobHost)) {
                for (Host h : s.into) {
                    lobInto.add(h.handle != null && isLob(h.handle) ? new CobolDatabase.LocatorSlot(handleOf(h), h.handle) : null);
                }
            }
            boolean selectsTables = s.action.is("Execute") && !s.into.isEmpty() && s.into.stream().allMatch(h -> h.occurs != null)
                    && s.uses.stream().allMatch(h -> h.occurs == null) && !textWords.isEmpty() && textWords.get(0).equals("SELECT");
            boolean changesTables = s.into.isEmpty() && (s.action.is("Execute") ? isDml(withoutFor(s.text)) : s.action.is("ExecutePrepared") && other != null && isDml(other));
            // FOR n of a descriptor is for EXECUTE, OPEN and FETCH (10-7, 11-33): what n values for each bind variable of a query mean, no
            // guide tells, as FOR in a SELECT is not allowed because "its meaning is unclear" (7-13) (`to_database.rs`).
            if (descriptorN != null && descriptorN > 1) {
                boolean scrolling = program.cursor != null && program.cursor.scrolls;
                if (s.action.is("Open")) {
                    throw refuseWithDatabase("FOR " + descriptorN + " OPEN with a descriptor or an SQLDA, which gives each bind variable of the query " + descriptorN
                            + " values: what the query does with them no guide tells, as FOR in a SELECT is not allowed because \"its meaning is unclear\" (Pro*COBOL Programmer's Guide 10.2, 7-13, 10-7)", text);
                }
                if (s.action.is("Fetch") && scrolling) {
                    throw refuseWithDatabase("FOR with a descriptor or an SQLDA in a FETCH of a scrollable cursor", text);
                }
                if (!(s.action.is("ExecutePrepared") && changesTables || s.action.is("Fetch"))) {
                    throw refuseWithDatabase("FOR with a descriptor or an SQLDA for a statement other than EXECUTE of INSERT, UPDATE, DELETE or MERGE, OPEN or FETCH", text);
                }
            }
            String callText = !s.action.is("Call") ? null : !textWords.isEmpty() && textWords.get(0).equals("EXECUTE") ? afterFirstSpace(s.text) : s.text;
            boolean dynamicBlock = s.action.is("ExecuteImmediate") || s.action.is("ExecutePrepared");
            boolean block = callText != null && isPlsqlBlock(callText) || dynamicBlock && other != null && isPlsqlBlock(other);
            // Dynamic SQL binds host tables to PL/SQL tables only with ARRAYLEN ... EXECUTE; without it "the PL/SQL block will be executed
            // multiple times" (6-13): once for each element, as many times as the smallest table has, or ARRAYLEN says.
            boolean repeated = block && hasTables && dynamicBlock && s.uses.stream().anyMatch(h -> h.occurs != null && !(h.arraylen != null && h.arraylen.execute));
            boolean blockTables = block && hasTables && !repeated;
            if (hasTables && !fetchesTables && !selectsTables && !changesTables && !blockTables && !repeated) {
                throw refuseWithDatabase("host tables other than those of FETCH, SELECT INTO, INSERT, UPDATE, DELETE, MERGE and blocks of PL/SQL", text);
            }
            // With FOR n of a descriptor, n rows, from the n elements of each value (10-7, 11-33).
            Integer tableRows = changesTables && hasTables ? (Integer) (int) rowCount(s, null) : changesTables && descriptorN != null && descriptorN > 1 ? descriptorN : null;
            Integer selectRows = selectsTables ? (int) rowCount(s, null) : null;
            Integer blockRows = blockTables ? (int) rowCount(s, null) : null;
            // How many times a block of dynamic SQL without ARRAYLEN ... EXECUTE is executed (6-13).
            Integer repeatedRows = repeated ? (int) rowCount(s, null) : null;
            // A host table of DATE or BOOLEAN in a block of PL/SQL would be bound to a PL/SQL table of characters.
            if (blockTables && both.stream().anyMatch(h -> h.occurs != null && h.external != null && (h.external.kind == ExternalType.DATE || h.external.kind == ExternalType.BOOLEAN))) {
                throw refuseWithDatabase("a host table of EXEC SQL VAR DATE or BOOLEAN in a block of PL/SQL", text);
            }
            // As `to_database.rs`: Table 6-1 has a PL/SQL table of RAW for host tables of RAW, VARRAW and LONG VARRAW (T0656).
            if (blockTables && both.stream().anyMatch(h -> h.occurs != null && h.external != null && h.external.kind == ExternalType.LONG_RAW)) {
                throw refuseWithDatabase("a host table of EXEC SQL VAR LONG RAW in a block of PL/SQL, as Table 6-1 of the Pro*COBOL Programmer's Guide 10.2 (6-11) has host tables"
                        + " of RAW, VARRAW and LONG VARRAW, but none of LONG RAW", text);
            }
            if (session.database == null) {
                // Only statements of `[database]` come here (`toTheDatabase`).
                session.database = CobolDatabase.open(description);
            }
            List<Host> hosts = s.action.is("Open") && program.cursor != null && program.cursor.query.prepared == null && s.uses.isEmpty() ? program.cursor.query.uses : s.uses;
            Integer tableN = tableRows != null ? tableRows : repeatedRows != null ? repeatedRows : blockRows;
            List<SentAs> kindsGiven = s.usingAnsi != null ? ansiKinds(s.oracle, s.usingAnsi) : s.usingOracle != null ? oracleKinds(s.usingOracle) : null;
            if (kindsGiven != null && block) {
                throw refuseWithDatabase("a block of PL/SQL with a descriptor or an SQLDA", text);
            }
            List<List<CobolDatabase.Bind>> columns = new ArrayList<>();
            if (kindsGiven != null) {
                // With FOR n, n values of each item, one after the other: the n elements of a column, as those of a host table.
                int n = descriptorN == null ? 1 : descriptorN;
                if (kindsGiven.size() * n != values.size()) {
                    throw refuseWithDatabase("a descriptor whose items are not one for one with their values", text);
                }
                for (int i = 0; i < kindsGiven.size(); i++) {
                    List<CobolDatabase.Bind> column = new ArrayList<>();
                    for (int j = 0; j < n; j++) {
                        CobolDatabase.Bind bind = sent(new CobolDatabase.Bind(values.get(i * n + j).second, kindsGiven.get(i).kind()));
                        bind.size = kindsGiven.get(i).size();
                        column.add(bind);
                    }
                    columns.add(column);
                }
            } else {
                int total = 0;
                for (Host h : hosts) {
                    total += tableN != null && h.occurs != null ? tableN : 1;
                }
                if (total != values.size()) {
                    throw refuseWithDatabase("host variables which are not one for one with their values", text);
                }
                int at = 0;
                for (Host h : hosts) {
                    int k = tableN != null && h.occurs != null ? tableN : 1;
                    // A locator of a LOB is sent as the locator which it is: the handle of its LOB of the database, which
                    // the database keeps (13-5, 13-8).
                    if (isLobHost(h)) {
                        List<CobolDatabase.Bind> column = new ArrayList<>();
                        column.add(new CobolDatabase.Bind(Long.toUnsignedString(handleOf(h)), h.handle));
                        columns.add(column);
                        at += k;
                        continue;
                    }
                    // EXEC SQL VAR DATE and BOOLEAN are sent as such: the text of `hostValue` (`to_database.rs`). A PIC N item, which
                    // has no VAR (4-34), is a national text, NULL too.
                    boolean national = h.external == null && h.value.isItem() && m.kind(h.value.item).isNational();
                    String kind;
                    // A PIC X item with PICX=CHARF, and EXEC SQL VAR CHARF, are a CHAR (`charSize`).
                    // EXEC SQL VAR RAW, LONG RAW, VARRAW and LONG VARRAW are sent as a RAW of their bytes (Table 4-9 on 4-31; 23, 4.1.2.15).
                    int charSize = national ? 0 : charSize(h);
                    if (national) {
                        kind = "National";
                    } else if (h.external != null && h.external.kind.isRaw()) {
                        kind = "Raw";
                    } else if (charSize > 0) {
                        kind = "Char";
                    } else if (h.external != null && h.external.kind == ExternalType.DATE) {
                        kind = "Date";
                    } else if (h.external != null && h.external.kind == ExternalType.BOOLEAN) {
                        kind = "Boolean";
                    } else if (h.external != null && (h.external.kind == ExternalType.NUMBER || h.external.kind == ExternalType.VARNUM)) {
                        kind = "Number";
                    } else {
                        kind = CobolDatabase.Bind.ofNumber(isNumber(h));
                    }
                    List<CobolDatabase.Bind> column = new ArrayList<>();
                    for (int j = 0; j < k; j++) {
                        String v = values.get(at + j).second;
                        String value = v;
                        if (h.external != null && v != null && h.external.kind.isRaw()) {
                            Host one = k > 1 ? h.occurrence(j + 1) : h;
                            CobolDescription.Pair<byte[], Integer> external = externalData(one, h.external);
                            byte[] data = external.first;
                            StringBuilder hex = new StringBuilder();
                            for (byte b : data) {
                                hex.append(String.format(Locale.ROOT, "%02X", b & 0xFF));
                            }
                            CobolDatabase.Bind sentRaw = new CobolDatabase.Bind(hex.toString(), kind);
                            // The most of its data, where it has a length field (`shortRaw`).
                            boolean varying = !h.value.isItem() || h.external.kind.varying() != null;
                            sentRaw.size = varying ? external.second : 0;
                            column.add(sentRaw);
                            continue;
                        }
                        CobolDatabase.Bind bind = sent(new CobolDatabase.Bind(value, kind));
                        // A VARCHAR has the length which its length field has before the block (6-1, 6-2, 6-8).
                        boolean varchar = !h.value.isItem() || h.external != null && h.external.kind.varying() != null;
                        bind.size = kind.equals("Text") && !varchar ? declared(h) : charSize;
                        column.add(bind);
                    }
                    columns.add(column);
                    at += k;
                }
            }
            List<CobolDatabase.Bind> binds = new ArrayList<>();
            for (List<CobolDatabase.Bind> c : columns) {
                binds.add(c.get(0).copy());
            }
            boolean varchar2 = s.oracle.picx.equals("Varchar2");
            List<String> kinds = new ArrayList<>();
            for (Host h : hosts) {
                // Table 6-1 (Pro*COBOL Programmer's Guide 10.2, 6-11), as `to_database.rs`: STRING, VARCHAR and LONG VARCHAR are a table of VARCHAR2 whatever PICX is.
                boolean asVarchar2 = h.external == null ? !h.value.isItem()
                        : h.external.kind == ExternalType.STRING || h.external.kind == ExternalType.VARCHAR || h.external.kind == ExternalType.LONG_VARCHAR;
                kinds.add(h.external != null && h.external.kind.isRaw() ? "Raw" : isNumber(h) ? "Number"
                        : varchar2 || asVarchar2 || h.external != null && h.external.kind == ExternalType.VARCHAR2 ? "Varchar2" : "Char");
            }
            // A host table of PIC N, whose elements are national texts (26, 14.8.5): a PL/SQL table of them is not bound yet (`to_database.rs`).
            if (blockRows != null) {
                for (int i = 0; i < hosts.size() && i < columns.size(); i++) {
                    if (hosts.get(i).occurs != null && columns.get(i).stream().anyMatch(b -> b.kind.equals("National"))) {
                        throw refuseWithDatabase("a host table of PIC N in a block of PL/SQL, whose elements go as national texts (Pro*COBOL Developer's Guide 26, 14.8.5), as a PL/SQL table of them is not bound yet", text);
                    }
                }
            }
            List<List<CobolDatabase.Bind>> rowsOfBinds = new ArrayList<>();
            Integer manyRows = tableRows != null ? tableRows : repeatedRows;
            if (manyRows != null) {
                for (int r = 0; r < manyRows; r++) {
                    List<CobolDatabase.Bind> row = new ArrayList<>();
                    for (List<CobolDatabase.Bind> c : columns) {
                        row.add(c.get(c.size() == 1 ? 0 : r).copy());
                    }
                    rowsOfBinds.add(row);
                }
            }
            boolean isDynamic = dynamicBlock || s.action.is("Open") && program.cursor != null && program.cursor.query.prepared != null;
            List<String> w = textWords;
            String first = w.isEmpty() ? "" : w.get(0);
            // The connection: the default one, or that of the name of AT, in the runtime context of CONTEXT USE (3-3 to 3-6, 12-7).
            String named = null;
            if (this.at != null) {
                named = this.at[1].toUpperCase(Locale.ROOT);
            } else if (first.equals("CONNECT")) {
                String[] connectAt = connectAt(s.text);
                if (connectAt != null && connectAt[0].equals("Literal")) {
                    named = connectAt[1].toUpperCase(Locale.ROOT);
                } else if (connectAt != null) {
                    String name = connectAt[1];
                    int i = indexOfHost(hosts, name);
                    String v = i < 0 ? null : binds.get(i).value;
                    if (v == null) {
                        throw wrong("the database of AT :" + name + " is NULL: " + text);
                    }
                    named = v.strip().toUpperCase(Locale.ROOT);
                }
            }
            String context = this.context == 0 ? "" : Long.toUnsignedString(this.context);
            String connection = context + "@" + (named == null ? "" : named);
            Key key = s.action.is("Open") || s.action.is("Fetch") || s.action.is("Close") ? cursorKey() : null;
            String cursor = key == null ? null : context + " " + key.source() + " " + key.name();
            Open open = key == null ? null : session.open.get(key);
            boolean isOpen = open != null && open.endedBy == null;
            boolean selectError = s.oracle.selectError;
            boolean lost = isOpen && open.at != null && open.at.isEmpty();
            long offset = s.action.is("Fetch") && (s.action.fetchFrom.kind.equals("Absolute") || s.action.fetchFrom.kind.equals("Relative")) ? sqlNumber(s.action.fetchFrom.number) : 0;
            Cursor declared = program.cursor;
            // The value which CALL ... INTO gets: a RAW for a RAW host variable, as its bytes (Table 4-9 on 4-31).
            boolean returnsRaw = !s.into.isEmpty() && s.into.get(0).external != null && s.into.get(0).external.kind.isRaw();
            String returnsKind = returnsRaw ? "Raw" : CobolDatabase.Bind.ofNumber(!s.into.isEmpty() && isNumber(s.into.get(0)));
            // A cursor FOR UPDATE which COMMIT or ROLLBACK closed: the database tells what its FETCH is, "a Fetch out of Sequence error"
            // (3-16), as no row of it is fetched ahead (`rowsAhead`).
            boolean endedForUpdate = open != null && open.endedBy != null && open.forUpdate && !session.aheadFailed.containsKey(cursor);
            int source = program.source;
            int nothingFound = notFound(description, s);
            String mode = s.oracle.mode;
            List<Boolean> intoNumbers = new ArrayList<>();
            for (Host h : s.into) {
                intoNumbers.add(isNumber(h));
            }
            // `into_nationals`: the PIC N host variables of INTO, which get the texts of the database in the national character set
            // (Pro*COBOL Developer's Guide 26, 14.8.5; Programmer's Guide 12.2, 4-34).
            List<Boolean> intoNationals = new ArrayList<>();
            for (Host h : s.into) {
                intoNationals.add(isNational(h));
            }
            // `into_raws`: the host variables of INTO of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW and LONG VARRAW, which get a RAW column as
            // its bytes (`isRaw`).
            List<Boolean> intoRaws = new ArrayList<>();
            for (Host h : s.into) {
                intoRaws.add(isRaw(h));
            }
            // `Returning`: a locator of a LOB gets the LOB of the row for its handle (G 10.2, 13-5, 13-8).
            List<CobolDatabase.Returning> intoReturns = new ArrayList<>();
            for (int k = 0; k < intoNumbers.size(); k++) {
                Host h = s.into.get(k);
                if (isLobHost(h)) {
                    intoReturns.add(new CobolDatabase.Returning(h.handle, handleOf(h)));
                } else {
                    intoReturns.add(new CobolDatabase.Returning(intoRaws.get(k) ? "Raw" : intoNumbers.get(k) ? "Number" : intoNationals.get(k) ? "National" : "Text"));
                }
            }
            // FOR n FETCH into a descriptor or an SQLDA gets n rows (10-7, 11-33).
            Integer fetchesN = s.action.is("Fetch") ? descriptorN : null;
            int rowsWanted = fetchesN != null ? fetchesN : fetchesTables ? (int) rowCount(s, null) : 1;
            boolean intoAnsi = s.intoAnsi != null;
            // The items of a descriptor of FETCH ... INTO which get a RAW column as its bytes (`ansiRaws`), and so the buffers of an
            // SQLDA of Method 4 (`oracleRaws`).
            List<Boolean> ansiRaws = !s.action.is("Fetch") ? List.of() : s.intoAnsi != null ? ansiRaws(s.oracle, s.intoAnsi) : s.intoOracle != null ? oracleRaws(s.intoOracle) : List.of();
            // What the items of the INTO descriptor of RETURNING get, as the host variables of a static one.
            List<CobolDatabase.Returning> returned = isReturning ? ansiReturned(s.oracle, s.intoAnsi) : List.of();
            CobolDatabase.Database db = session.database;
            db.at(connection);
            // Bytes which would not reach a database of the character set of the client as they are (GUID-372A5104), now that it is
            // known which database that is.
            // The texts which go as the bytes of their host variables: those of each bind variable, which JDBC binds one at a time,
            // except in a block of PL/SQL, whose host tables go as characters; and only where they go so (`Database.sendsBytes`): where
            // the driver keeps them (`exact`), and at a database in JA16SJIS, whose bytes it converts through their characters
            // (CobolDatabase.DRIVER_KEEPS), as RAWs in UTL_RAW.CAST_TO_VARCHAR2, of up to 2000 bytes (T0350), but not in CALL, whose
            // parameters may give values back, which a RAW in a function does not take: there `asTheyAre` refuses them.
            java.util.Set<String> asBytes = java.util.Collections.newSetFromMap(new IdentityHashMap<>());
            boolean calls = callText != null || dynamicBlock && other != null && CobolDatabase.isPlsql(other);
            if (!block && (exact() || sendsSomeBytes() && !calls)) {
                for (List<CobolDatabase.Bind> c : columns) {
                    for (CobolDatabase.Bind b : c) {
                        if (b.sent != null && db.sendsBytes(b)) {
                            asBytes.add(b.value);
                        }
                    }
                }
            }
            if (block && blockRows != null && sendsSomeBytes() && !exact() && kindsGiven == null) {
                // At a database in JA16SJIS a host table of VARCHAR2 goes into a block as the bytes of its elements, in hexadecimal
                // characters (CobolDatabase.wrapped, "TextTable", T0358).
                for (int i = 0; i < hosts.size() && i < columns.size(); i++) {
                    if (hosts.get(i).occurs != null && kinds.get(i).equals("Varchar2")) {
                        for (CobolDatabase.Bind b : columns.get(i)) {
                            if (b.sent != null) {
                                asBytes.add(b.value);
                            }
                        }
                    }
                }
            }
            if (block && sendsSomeBytes()) {
                // A CHARF which ends with an incomplete character: the block has its bytes in a parameter IN CHAR, or
                // `CobolDatabase.executeBlock` refuses it before the block runs.
                for (List<CobolDatabase.Bind> c : columns) {
                    for (CobolDatabase.Bind b : c) {
                        if (b.kind.equals("Char") && CobolDatabase.endsIncomplete(b.sent, db.charset())) {
                            asBytes.add(b.value);
                        }
                    }
                }
            }
            asTheyAre(asBytes);
            codesKept(s, textCodes);
            db.codes(textCodes);
            try {
                switch (s.action.kind) {
                    case "Execute" -> {
                        if (first.equals("CONNECT")) {
                            if (w.contains("ALTER")) {
                                throw refuseWithDatabase("ALTER AUTHORIZATION", text);
                            }
                            String user;
                            String password;
                            if (w.contains("IDENTIFIED")) {
                                user = connectText(binds, 0);
                                password = connectText(binds, 1);
                            } else {
                                // USERNAME/PASSWORD in one host variable (Pro*COBOL Programmer's Guide 10.2, 3-2).
                                String both2 = connectText(binds, 0);
                                int slash = both2.indexOf('/');
                                user = slash < 0 ? both2 : both2.substring(0, slash);
                                password = slash < 0 ? "" : both2.substring(slash + 1);
                            }
                            String using = w.contains("USING") ? connectText(binds, Math.max(binds.size() - 1, 0)) : null;
                            db.connect(user, password, using);
                            return done(null);
                        }
                        if (first.equals("COMMIT") || first.equals("ROLLBACK")) {
                            if (w.contains("TO") || w.contains("FORCE") || w.contains("COMMENT")) {
                                // ROLLBACK TO SAVEPOINT, COMMIT COMMENT, and COMMIT and ROLLBACK FORCE, which the database executes as they are
                                // (G E-11, E-56); RELEASE only after COMMENT, and then it disconnects after the commit.
                                String t = s.text.stripTrailing();
                                boolean release = w.contains("RELEASE") && t.length() >= 7 && t.substring(t.length() - 7).equalsIgnoreCase("RELEASE");
                                if (release) {
                                    t = t.substring(0, t.length() - 7).stripTrailing();
                                }
                                CobolDescription.Pair<String, List<Integer>> b = toBind(t, isDynamic, binds, hosts);
                                db.execute(b.first, new ArrayList<>());
                                if (release) {
                                    db.disconnect();
                                }
                                return done(null);
                            }
                            if (first.equals("COMMIT")) {
                                db.commit();
                            } else {
                                db.rollback();
                            }
                            if (w.contains("RELEASE")) {
                                db.disconnect();
                            }
                            return done(null);
                        }
                        if (!s.into.isEmpty()) {
                            if (w.contains("RETURNING") || w.contains("RETURN")) {
                                // INSERT, UPDATE or DELETE with RETURNING ... INTO (G 5-7).
                                CobolDescription.Pair<String, List<Integer>> b = toBind(s.text, isDynamic, binds, hosts);
                                List<String> marks = new ArrayList<>();
                                for (int k = 1; k <= intoNumbers.size(); k++) {
                                    marks.add(":" + (b.second.size() + k));
                                }
                                String t = b.first.stripTrailing() + " INTO " + String.join(", ", marks);
                                return returnedRow(db, t, chosen(binds, b.second), intoReturns, first, nothingFound, mode, text);
                            }
                            CobolDescription.Pair<String, List<Integer>> b = toBind(s.text, isDynamic, binds, hosts);
                            // As many rows as it can take, a row or as many as the smallest table has (7-5), and one more, to
                            // tell whether there are too many. A column of locators of LOBs is fetched as locators, and each
                            // row which a locator takes keeps its LOB for it.
                            int most = selectRows != null ? selectRows : 1;
                            List<Boolean> locators = new ArrayList<>();
                            for (CobolDatabase.LocatorSlot slot : lobInto) {
                                locators.add(slot != null);
                            }
                            List<List<CobolDescription.Cell>> rows = null;
                            CobolDatabase.Failed failed = null;
                            try {
                                db.open(SELECTED, b.first, chosen(binds, b.second), 0, false, locators, intoNationals, intoRaws);
                                columnsOf(db, SELECTED, s);
                                rows = db.fetch(SELECTED, most + 1, lobInto);
                            } catch (CobolDatabase.Failed f) {
                                failed = f;
                            }
                            try {
                                db.close(SELECTED);
                            } catch (CobolDatabase.Failed f) {
                                // As `let _ = db.close(SELECTED)`.
                            }
                            if (failed != null && selectRows != null) {
                                return stoppedAt(failed, most, text);
                            }
                            if (failed != null) {
                                throw failed;
                            }
                            int n = rows.size();
                            if (n == 0 && selectRows == null) {
                                return ofDatabase(rows, new ArrayList<>(), new CobolDescription.Ending());
                            }
                            if (n == 0) {
                                return ofDatabase(rows, new ArrayList<>(), ending(nothingFound, null, null, null));
                            }
                            if (n <= most && (n == most || selectRows == null)) {
                                return ofDatabase(rows, new ArrayList<>(), new CobolDescription.Ending());
                            }
                            if (n < most) {
                                throw wrong(fewerRows(n, most) + ": " + text);
                            }
                            if (!selectError) {
                                return ofDatabase(new ArrayList<>(rows.subList(0, most)), new ArrayList<>(), new CobolDescription.Ending());
                            }
                            // SQL-02112 (Table 8-4): no host variable gets a value, and no locator a LOB.
                            for (CobolDatabase.LocatorSlot slot : lobInto) {
                                if (slot != null) {
                                    CobolDatabase.LobOp forget = new CobolDatabase.LobOp("Forget");
                                    forget.handle = slot.handle();
                                    db.lob(forget);
                                }
                            }
                            return ofDatabase(null, new ArrayList<>(), ending(-2112, "21000", null, null));
                        }
                        CobolDescription.Pair<String, List<Integer>> b = toBind(withoutFor(s.text), isDynamic, binds, hosts);
                        String t = b.first;
                        List<CobolDatabase.Bind> given = chosen(binds, b.second);
                        if (tableRows != null) {
                            // "You cannot use host tables with the CURRENT OF clause" (7-5).
                            if (currentOf(t) != null) {
                                throw wrong("not allowed: host tables with CURRENT OF (Pro*COBOL Programmer's Guide 10.2, 7-5): " + text);
                            }
                            List<String> tw = CobolDescription.words(t);
                            return many(db, t, chosenRows(rowsOfBinds, b.second), tw.isEmpty() ? "" : tw.get(0), nothingFound, mode);
                        }
                        WordAt[] current = currentOf(t);
                        if (current != null) {
                            String name = current[2].word();
                            String rowid = null;
                            for (Map.Entry<Key, Open> e : session.open.entrySet()) {
                                if (e.getKey().source() == source && isCursor(e.getKey().name(), name) && e.getValue().endedBy == null) {
                                    rowid = session.currentRows.get(e.getKey());
                                    break;
                                }
                            }
                            if (rowid == null) {
                                return ofDatabase(null, new ArrayList<>(), ending(-2118, "24000", "SQL-02118: Invalid row for a WHERE CURRENT OF operation", null));
                            }
                            t = t.substring(0, current[0].start()) + "ROWID = CHARTOROWID(:" + (given.size() + 1) + ")" + t.substring(current[2].end());
                            given.add(new CobolDatabase.Bind(rowid, "Text"));
                        }
                        boolean changes = List.of("INSERT", "UPDATE", "DELETE", "MERGE").contains(first);
                        long n = db.execute(t, given);
                        return changes ? changed(first, n, nothingFound, mode) : compiled(db, !isDynamic && CobolDatabase.makesSubprogram(t), text);
                    }
                    case "Call" -> {
                        CobolDescription.Pair<String, List<String>> bound = CobolDatabase.bound(callText);
                        String t = bound.first;
                        if (s.into.size() > 1) {
                            throw refuseWithDatabase("CALL ... INTO with more than one host variable", text);
                        }
                        Host returns = s.into.isEmpty() ? null : s.into.get(0);
                        List<Integer> places = new ArrayList<>();
                        for (String n : bound.second) {
                            int i = indexOfHost(hosts, n);
                            if (i >= 0) {
                                places.add(i);
                            } else if (returns != null && sameHost(returns, n)) {
                                places.add(null);
                            } else {
                                throw wrong("not supported with a database yet: host variables which are not those of the statement: " + text);
                            }
                        }
                        // `bound` takes INTO away, as that of a query; here it is one more bind variable.
                        if (returns != null) {
                            t = t.stripTrailing() + " INTO :" + (places.size() + 1);
                            places.add(null);
                        }
                        if (blockRows != null || !variables.isEmpty()) {
                            // A block with host tables or cursor variables (G 6-10 to 6-13, 6-23).
                            List<CobolDatabase.Bound> given = new ArrayList<>();
                            for (Integer p : places) {
                                if (p == null) {
                                    given.add(CobolDatabase.Bound.one(new CobolDatabase.Bind(null, returnsKind)));
                                } else if (variables.containsKey(hosts.get(p).name)) {
                                    given.add(CobolDatabase.Bound.cursor(variables.get(hosts.get(p).name)));
                                } else if (hosts.get(p).occurs != null) {
                                    given.add(CobolDatabase.Bound.table(kinds.get(p), columns.get(p)));
                                } else {
                                    given.add(CobolDatabase.Bound.one(binds.get(p).copy()));
                                }
                            }
                            boolean[] reads = CobolDatabase.tableReads(db, t, given, List.of());
                            boolean charf = charfGiven(t, given);
                            usq051Before(db, charf, text);
                            try {
                                db.executeBlock(t, given);
                            } catch (CobolDatabase.Failed f) {
                                usq051After(f, charf, text);
                                throw f;
                            }
                            usq056After(db, text);
                            usq068After(db, text);
                            tableTexts(places, given, hosts);
                            List<CobolDescription.Pair<CobolDescription.ItemName, CobolDescription.Value>> sets = tableSets(t, reads, places, columns, given, hosts, text);
                            List<List<CobolDescription.Cell>> row = null;
                            int at = places.indexOf(null);
                            if (at >= 0) {
                                CobolDatabase.Bound r = given.get(at);
                                if (!r.is.equals("One")) {
                                    throw refuseWithDatabase("CALL ... INTO which returns a host table", text);
                                }
                                row = oneCell(r.one);
                            }
                            CobolDescription.Answer a = ofDatabase(row, sets, new CobolDescription.Ending());
                            // Its cursor variables are open, as `open_variables` takes them, with the rows in the database.
                            for (Integer p : places) {
                                if (p != null && variables.containsKey(hosts.get(p).name)) {
                                    a.opens.add(new CobolDescription.Pair<>(itemName(hosts.get(p).name), new ArrayList<>()));
                                }
                            }
                            return a;
                        }
                        List<CobolDatabase.Bind> given = new ArrayList<>();
                        for (Integer p : places) {
                            given.add(p == null ? new CobolDatabase.Bind(null, returnsKind) : binds.get(p).copy());
                        }
                        boolean[] reads = CobolDatabase.rawReads(db, t, given, List.of());
                        boolean charf = charfGivenOnes(t, given);
                        usq051Before(db, charf, text);
                        try {
                            db.execute(t, given);
                        } catch (CobolDatabase.Failed f) {
                            usq051After(f, charf, text);
                            throw f;
                        }
                        usq056After(db, text);
                        usq068After(db, text);
                        List<Integer> at = new ArrayList<>();
                        List<CobolDatabase.Bind> back = new ArrayList<>();
                        for (int i = 0; i < places.size(); i++) {
                            if (places.get(i) != null) {
                                at.add(places.get(i));
                                back.add(given.get(i));
                            }
                        }
                        int r = places.indexOf(null);
                        return ofDatabase(r < 0 ? null : oneCell(given.get(r)), sets(t, reads, at, binds, back, hosts, text), new CobolDescription.Ending());
                    }
                    // `other`: the text which the database parses, or executes as a data definition statement (`parsesAtPrepare`,
                    // `definesAtPrepare`); any other text waits for EXECUTE.
                    case "Prepare" -> {
                        if (other == null) {
                            return done(null);
                        }
                        if (definesAtPrepare(other)) {
                            db.execute(CobolDatabase.boundDynamic(other).first, new ArrayList<>());
                            return compiled(db, false, text);
                        }
                        db.parse(CobolDatabase.parsedDynamic(other));
                        return done(null);
                    }
                    case "ExecuteImmediate", "ExecutePrepared" -> {
                        CobolDescription.Pair<String, List<Integer>> b = toBind(other == null ? "" : other, isDynamic, binds, hosts);
                        String t = b.first;
                        if (isPlsqlBlock(t)) {
                            refuseTwoPlaces(t, ofUsing(b.second, hosts), text);
                        }
                        if (isReturning) {
                            List<String> marks = new ArrayList<>();
                            for (int k = 1; k <= returned.size(); k++) {
                                marks.add(":" + (b.second.size() + k));
                            }
                            List<String> tw = CobolDescription.words(t);
                            return returnedRow(db, t.stripTrailing() + " INTO " + String.join(", ", marks), chosen(binds, b.second), returned, tw.isEmpty() ? "" : tw.get(0), nothingFound, mode, text);
                        }
                        if (tableRows != null) {
                            List<String> tw = CobolDescription.words(t);
                            return many(db, t, chosenRows(rowsOfBinds, b.second), tw.isEmpty() ? "" : tw.get(0), nothingFound, mode);
                        }
                        if (repeatedRows != null) {
                            // Once for each element (6-13), each time with its elements; all host variables are tables, as the IR
                            // refuses scalars with them (7-10). What a time gives back goes to its elements. An error stops it there,
                            // with the elements of the times before set, as "processing stops at the row that caused the error" (7-6).
                            List<CobolDescription.Pair<CobolDescription.ItemName, CobolDescription.Value>> back = new ArrayList<>();
                            CobolDescription.Ending ending = new CobolDescription.Ending();
                            List<List<CobolDatabase.Bind>> times = chosenRows(rowsOfBinds, b.second);
                            // Asked once for all the times, where one of them has a short RAW.
                            List<CobolDatabase.Bind> asked = new ArrayList<>();
                            for (int k = 0; k < b.second.size() && !times.isEmpty(); k++) {
                                CobolDatabase.Bind one = times.get(0).get(k);
                                for (List<CobolDatabase.Bind> time : times) {
                                    one = CobolDatabase.asksParameter(one) ? one : time.get(k);
                                }
                                asked.add(one);
                            }
                            boolean[] reads = CobolDatabase.rawReads(db, t, asked, ofUsing(b.second, hosts));
                            for (int r = 0; r < times.size(); r++) {
                                List<CobolDatabase.Bind> given = times.get(r);
                                List<CobolDatabase.Bind> before = new ArrayList<>();
                                for (CobolDatabase.Bind one : given) {
                                    before.add(one.copy());
                                }
                                boolean charf = charfGivenOnes(t, given);
                                usq051Before(db, charf, text);
                                try {
                                    db.execute(t, given);
                                } catch (CobolDatabase.Failed f) {
                                    if (f.code == null) {
                                        throw f;
                                    }
                                    usq051After(f, charf, text);
                                    ending = failedEnding(f);
                                    break;
                                }
                                usq056After(db, text);
                                usq068After(db, text);
                                for (int k = 0; k < b.second.size(); k++) {
                                    CobolDatabase.Bind after = given.get(k);
                                    if (!isTaken(k, b.second, before, given, CobolDatabase.surelyGiven(t), reads, hosts, text) || rawKept(reads, k, before.get(k).value, after)) {
                                        continue;
                                    }
                                    back.add(new CobolDescription.Pair<>(itemNameAt(hosts.get(b.second.get(k)).name, r + 1), after.value == null ? null : valueOf(after)));
                                }
                            }
                            return ofDatabase(null, back, ending);
                        }
                        if (blockRows != null) {
                            // The host variables of USING, one for each bind variable of the block (G 6-10 to 6-13, 9-21).
                            List<Integer> places = new ArrayList<>(b.second);
                            List<CobolDatabase.Bound> given = new ArrayList<>();
                            for (int i : b.second) {
                                given.add(hosts.get(i).occurs != null ? CobolDatabase.Bound.table(kinds.get(i), columns.get(i)) : CobolDatabase.Bound.one(binds.get(i).copy()));
                            }
                            boolean[] reads = CobolDatabase.tableReads(db, t, given, ofUsing(b.second, hosts));
                            boolean charf = charfGiven(t, given);
                            usq051Before(db, charf, text);
                            try {
                                db.executeBlock(t, given);
                            } catch (CobolDatabase.Failed f) {
                                usq051After(f, charf, text);
                                throw f;
                            }
                            usq056After(db, text);
                            usq068After(db, text);
                            tableTexts(places, given, hosts);
                            return ofDatabase(null, tableSets(t, reads, places, columns, given, hosts, text), new CobolDescription.Ending());
                        }
                        List<CobolDatabase.Bind> given = chosen(binds, b.second);
                        boolean[] reads = isPlsqlBlock(t) ? CobolDatabase.rawReads(db, t, given, ofUsing(b.second, hosts)) : new boolean[0];
                        boolean charf = charfGivenOnes(t, given);
                        usq051Before(db, charf, text);
                        long n;
                        try {
                            if (s.oracle != null && isQuery(t)) {
                                // USQ133 (`executesQuery`): executed, and none of its rows is fetched.
                                db.open(EXECUTED_QUERY, t, given, 0, false, List.of(), List.of(), List.of());
                                db.close(EXECUTED_QUERY);
                                n = 0;
                            } else {
                                n = db.execute(t, given);
                            }
                        } catch (CobolDatabase.Failed f) {
                            usq051After(f, charf, text);
                            throw f;
                        }
                        usq056After(db, text);
                        usq068After(db, text);
                        if (!isPlsqlBlock(t)) {
                            List<String> tw = CobolDescription.words(t);
                            String f = tw.isEmpty() ? "" : tw.get(0);
                            return List.of("INSERT", "UPDATE", "DELETE", "MERGE").contains(f) ? changed(f, n, nothingFound, mode) : compiled(db, false, text);
                        }
                        return ofDatabase(null, sets(t, reads, b.second, binds, given, hosts, text), new CobolDescription.Ending());
                    }
                    case "Open" -> {
                        Cursor c = declared;
                        CobolDescription.Pair<String, List<Integer>> b = toBind(other == null ? "" : other, isDynamic, binds, hosts);
                        String t = b.first;
                        // CURRENT OF makes Pro*COBOL add FOR UPDATE (3-16); each row brings its ROWID, which the FETCH keeps.
                        if (c.currentOf) {
                            t = withRowid(t, text);
                        }
                        try {
                            db.close(cursor);
                        } catch (CobolDatabase.Failed f) {
                            // As `let _ = db.close(&cursor)`.
                        }
                        session.currentRows.remove(key);
                        session.aheadDoubt.remove(key);
                        // None of a cursor FOR UPDATE (3-16): `rows_ahead` of to_database.rs.
                        long ahead = CobolDatabase.isForUpdate(t) ? 0 : rowsAhead(s.oracle);
                        String doubt = aheadDoubt(c, s.oracle, ahead);
                        if (doubt != null) {
                            session.aheadDoubt.put(key, doubt);
                        }
                        boolean none = doubt != null || c.tableFetches && !c.rowFetches;
                        session.aheadFailed.remove(cursor);
                        try {
                            db.open(cursor, t, chosen(binds, b.second), none ? 0 : (int) ahead, c.scrolls, c.locators, c.nationals, c.raws);
                        } catch (CobolDatabase.Failed f) {
                            // An error of a row fetched ahead is one of a text which the database takes, and not of those of the execution itself.
                            if (!none && ahead > 0 && f.code != null && !NOT_OF_A_ROW.contains(f.code) && takesText(db, t)) {
                                session.aheadFailed.put(cursor, "its OPEN, which fetches rows ahead and has their errors, ended with ORA-" + String.format("%05d", Math.abs(f.code))
                                        + " (PREFETCH=" + ahead + ", 14-26; test SQLCODE after OPEN, or set PREFETCH=0)");
                                // One which was open is no more: the OPEN closed it first.
                                if (isOpen) {
                                    noLongerOpen(key);
                                }
                            }
                            throw f;
                        }
                        return ofDatabase(new ArrayList<>(), new ArrayList<>(), new CobolDescription.Ending());
                    }
                    case "Fetch" -> {
                        String kind = s.action.fetchFrom.kind;
                        CobolDatabase.Scroll to = null;
                        if (declared != null && declared.scrolls) {
                            to = switch (kind) {
                                case "Next", "Prior", "First", "Last", "Current" -> new CobolDatabase.Scroll(kind, 0);
                                case "Absolute", "Relative" -> new CobolDatabase.Scroll(kind, offset);
                                default -> throw wrong("not supported: FETCH BEFORE and AFTER, which are of Db2 and not of Pro*COBOL (Programmer's Guide 23, 5.6.1.3): " + text);
                            };
                        }
                        if (lost && to != null && List.of("Next", "Prior", "Current", "Relative").contains(to.to())) {
                            throw wrong(beyondRows(key.name()) + ": " + text);
                        }
                        // OPEN got each column which a FETCH puts into PIC N in the national character set (`Cursor::nationals`): a host
                        // variable which takes the bytes of NLS_LANG is refused for it, before anything is fetched (`to_database.rs`).
                        if (declared != null) {
                            // So does a FETCH into a descriptor or an SQLDA, as `to_database.rs`.
                            if ((s.intoAnsi != null || s.intoOracle != null) && declared.nationals.contains(Boolean.TRUE)) {
                                throw refuseWithDatabase("FETCH into a descriptor or an SQLDA from a cursor which another FETCH puts into a PIC N host variable, so that OPEN gets those columns in the national character set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5)", text);
                            }
                            // And each column which a FETCH puts into a RAW host variable, which OPEN gets as bytes (`Cursor::raws`).
                            if ((s.intoAnsi != null || s.intoOracle != null) && declared.raws.contains(Boolean.TRUE)) {
                                throw refuseWithDatabase("FETCH into a descriptor or an SQLDA from a cursor which another FETCH puts into a host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW, so that OPEN gets a RAW column as its bytes (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31)", text);
                            }
                            for (int i = 0; i < s.into.size(); i++) {
                                Host h = s.into.get(i);
                                if (i < declared.raws.size() && declared.raws.get(i) && !intoRaws.get(i)) {
                                    throw refuseWithDatabase(rawsDiffer(h.name, i + 1, true, "a cursor which another FETCH puts", "opened"), text);
                                }
                                if (i < declared.nationals.size() && declared.nationals.get(i) && !intoNationals.get(i) && takesBytes(h)) {
                                    throw refuseWithDatabase(h.name + ", which takes the bytes of the character set of NLS_LANG, gets the column " + (i + 1)
                                            + " of a cursor which another FETCH puts into a PIC N host variable, so that OPEN gets it in the national character set"
                                            + " (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5)", text);
                                }
                            }
                        }
                        // Items of a RAW type of a descriptor get a RAW column as its bytes, as `to_database.rs` tells the database before
                        // each FETCH whose items differ from the last (Table 4-9 on 4-31; TYPE 15, 23, 24 and 95, Table 10-3 on 10-9).
                        // Every FETCH of the cursor, so that one into host variables or an SQLDA (`ansiRaws` empty) gets the hexadecimal characters again.
                        if (isOpen) {
                            List<Boolean> asked = open.nationals != null && open.raws != null ? open.raws : List.of();
                            if (!ansiRaws.equals(asked) && (ansiRaws.contains(Boolean.TRUE) || asked.contains(Boolean.TRUE))) {
                                List<Boolean> nationals = declared != null ? declared.nationals : List.of();
                                db.nationals(cursor, nationals, ansiRaws);
                                open.nationals = nationals;
                                open.raws = ansiRaws;
                            }
                        }
                        Long position = null;
                        List<List<CobolDescription.Cell>> rows;
                        if (!isOpen && !endedForUpdate) {
                            // The point USQ077, which only unguaranteed lets come here ({@code notClosed}): its ORA-01001 is
                            // Cobaltite's, not the database's, which is not asked.
                            try {
                                db.close(cursor);
                            } catch (CobolDatabase.Failed f) {
                                // As `let _ = db.close(&cursor)`.
                            }
                            throw CobolDatabase.Failed.database(1001, INVALID_CURSOR);
                        }
                        // The database tells first that a cursor FOR UPDATE has ended.
                        CobolDatabase.Failed wrongColumn = endedForUpdate ? null : wrongColumn(db, cursor, s);
                        if (wrongColumn != null) {
                            if (fetchesTables || fetchesN != null) {
                                return stoppedAt(wrongColumn, rowsWanted, text);
                            }
                            throw wrongColumn;
                        }
                        if (to != null) {
                            CobolDatabase.Scrolled got;
                            try {
                                got = db.scroll(cursor, to, lobInto);
                            } catch (CobolDatabase.Failed f) {
                                aheadSettled(session.aheadDoubt.get(key), f, text);
                                throw f;
                            }
                            scrolledAfterEnd(open, to, got != null, text);
                            rows = new ArrayList<>();
                            if (got != null) {
                                position = got.at();
                                rows.add(new ArrayList<>(got.row()));
                            }
                        } else {
                            try {
                                rows = db.fetch(cursor, rowsWanted, lobInto);
                            } catch (CobolDatabase.Failed f) {
                                aheadSettled(session.aheadDoubt.get(key), f, text);
                                if (fetchesTables || fetchesN != null) {
                                    CobolDescription.Answer stopped = stoppedAt(f, rowsWanted, text);
                                    if (declared != null && declared.currentOf) {
                                        takeRowids(session.currentRows, key, stopped.rows);
                                    }
                                    return stopped;
                                }
                                throw f;
                            }
                        }
                        if (declared != null && declared.currentOf) {
                            takeRowids(session.currentRows, key, rows);
                        }
                        Integer at = position != null && position <= Integer.MAX_VALUE ? (int) (long) position : null;
                        boolean ended = (fetchesTables || fetchesN != null) && rows.size() < rowsWanted || intoAnsi && rows.isEmpty();
                        return ofDatabase(rows, new ArrayList<>(), ending(ended ? nothingFound : 0, null, null, at));
                    }
                    case "Close" -> {
                        session.currentRows.remove(key);
                        db.close(cursor);
                        return done(null);
                    }
                    case "Describe" -> {
                        // DESCRIBE INPUT and DESCRIBE BIND VARIABLES tell what the text of the statement has, which needs no database.
                        if (s.describesAnsi != null && s.describesAnsiIsInput || s.describesOracle != null && s.describesOracleIsBind) {
                            return done(null);
                        }
                        String t = CobolDatabase.bound(other == null ? "" : other).first;
                        List<CobolDatabase.Described> described = db.describe(t);
                        List<CobolDescription.Column> cols = new ArrayList<>();
                        for (CobolDatabase.Described d : described) {
                            // The name, which DESCRIBE puts into the SQLDA or the descriptor, comes from the JDBC driver as characters,
                            // while Pro*COBOL gets the bytes which the database has (GUID-372A5104): refused where they are not known.
                            charactersOfTheDatabase(d.name(), "the name of the column " + (cols.size() + 1));
                            long length = switch (d.code()) {
                                case 1, 2, 23, 96 -> d.size();
                                // A DATE is "fixed at 7 bytes" (Pro*COBOL Programmer's Guide 10.2, Table 4-1 on 4-2).
                                case 12 -> 7;
                                default -> throw refuseWithDatabase("DESCRIBE of the column " + d.name() + " of the internal datatype " + d.code()
                                        + ", whose length no guide tells (Pro*COBOL Programmer's Guide 10.2, 10-12, 11-6, 4-2)", text);
                            };
                            // INTERNAL_LENGTH: that of a NUMBER has its precision and scale in its two low bytes (10-13, 11-7).
                            long internalLength = d.code() == 2 && d.precision() != null && d.scale() != null ? (d.precision() & 0xFF) << 8 | d.scale() & 0xFF : length;
                            CobolDescription.OracleColumn o = new CobolDescription.OracleColumn();
                            o.kind = d.code();
                            o.length = length;
                            o.precision = d.precision();
                            o.scale = d.scale();
                            o.nullable = d.nullable() ? 1L : 0L;
                            o.octetLength = length;
                            o.internalLength = internalLength;
                            o.characterSet = null;
                            o.national = d.code() == 1 || d.code() == 96 ? 1L : 0L;
                            CobolDescription.Column column = new CobolDescription.Column();
                            column.name = d.name();
                            column.kind = 0;
                            column.length = 0;
                            column.ccsid = null;
                            column.oracle = o;
                            cols.add(column);
                        }
                        CobolDescription.Answer a = ofDatabase(null, new ArrayList<>(), new CobolDescription.Ending());
                        a.columns = cols;
                        return a;
                    }
                    // FETCH of a cursor variable gets its rows "as you would from a static cursor" (G 6-25).
                    case "FetchVariable" -> {
                        // The first FETCH defines the columns into PIC N and into RAW host variables (`definesNationals`, `definesRaws`).
                        if (definesNationals != null) {
                            if (definesNationals.contains(Boolean.TRUE) || definesRaws.contains(Boolean.TRUE)) {
                                db.nationals(variable, definesNationals, definesRaws);
                            }
                            session.variables.get(definesHandle).nationals = definesNationals;
                            session.variables.get(definesHandle).raws = definesRaws;
                        }
                        List<List<CobolDescription.Cell>> rows;
                        try {
                            CobolDatabase.Failed wrongColumn = wrongColumn(db, variable, s);
                            if (wrongColumn != null) {
                                throw wrongColumn;
                            }
                            rows = db.fetch(variable, rowsWanted, new ArrayList<>());
                        } catch (CobolDatabase.Failed f) {
                            if (fetchesTables) {
                                return stoppedAt(f, rowsWanted, text);
                            }
                            throw f;
                        }
                        int code = fetchesTables && rows.size() < rowsWanted ? nothingFound : 0;
                        return ofDatabase(rows, new ArrayList<>(), ending(code, null, null, null));
                    }
                    case "CloseVariable" -> {
                        db.close(variable);
                        return done(null);
                    }
                    default -> throw refuseWithDatabase("this statement", text);
                }
            } catch (CobolDatabase.Failed f) {
                return finish(f, text);
            }
        }

        /** `finish`: an error of the database is its SQLCODE, SQLSTATE and message; one which is not supported stops the run. */
        private static CobolDescription.Answer finish(CobolDatabase.Failed f, String text) {
            if (f.code == null) {
                throw wrong(f.getMessage() + ": " + text);
            }
            return ofDatabase(null, new ArrayList<>(), failedEnding(f));
        }

        /** `rowid_of`: the ROWID behind the columns of a cursor of CURRENT OF, also as CHAR data, which is ASCII. */
        private static String rowidOf(CobolDescription.Cell cell) {
            if (cell.is != CobolDescription.Cell.Is.VALUE) {
                return null;
            }
            return cell.value.isText() ? cell.value.text : cell.value.isChars() ? cell.value.ascii() : null;
        }

        /**
         * `take_rowids`: takes the ROWID behind the columns, which is none of them, from each row of a FETCH of a cursor of CURRENT OF, and
         * keeps that of the last: CURRENT OF is "the latest row returned by a FETCH" (Pro*COBOL Programmer's Guide 10.2, 7-13). Without a
         * row there is none.
         */
        private static void takeRowids(Map<Key, String> currentRows, Key cursor, List<List<CobolDescription.Cell>> rows) {
            currentRows.remove(cursor);
            for (List<CobolDescription.Cell> row : rows) {
                String rowid = row.isEmpty() ? null : rowidOf(row.remove(row.size() - 1));
                if (rowid != null) {
                    currentRows.put(cursor, rowid);
                } else {
                    currentRows.remove(cursor);
                }
            }
        }

        /**
         * `stopped_at`: FETCH or SELECT INTO with host tables which an error stopped after some rows: they are returned, and SQLERRD(3)
         * has them (Pro*COBOL Programmer's Guide 10.2, 7-6, 8-9). For FETCH the fetches before are added by the caller.
         */
        private static CobolDescription.Answer stoppedAt(CobolDatabase.Failed f, int most, String text) {
            CobolDescription.Answer a = finish(f, text);
            a.rows = new ArrayList<>(f.rowsBefore.subList(0, Math.min(most, f.rowsBefore.size())));
            a.ending.rows = a.rows.size();
            return a;
        }

        /** `many`: INSERT, UPDATE, DELETE or MERGE with host tables, executed once for all `rows` (G 7-9 to 7-12, 7-6). */
        private static CobolDescription.Answer many(CobolDatabase.Database db, String t, List<List<CobolDatabase.Bind>> rows, String first, int notFound, String mode)
                throws CobolDatabase.Failed {
            CobolDatabase.Many m = db.executeMany(t, rows);
            if (m.failed() == null) {
                return changed(first, m.rows(), notFound, mode);
            }
            if (m.failed().code == null) {
                throw m.failed();
            }
            int code = m.failed().code;
            Integer rowsDone = m.rows() <= Integer.MAX_VALUE ? (int) m.rows() : null;
            return ofDatabase(null, new ArrayList<>(), ending(-code, CobolDatabase.stateOfOra(code), m.failed().getMessage(), rowsDone));
        }

        /** `Answer::of_database` */
        static CobolDescription.Answer ofDatabase(List<List<CobolDescription.Cell>> rows, List<CobolDescription.Pair<CobolDescription.ItemName, CobolDescription.Value>> sets,
                CobolDescription.Ending ending) {
            CobolDescription.Answer a = new CobolDescription.Answer();
            a.statement = new ArrayList<>();
            a.line = 0;
            a.rows = rows;
            a.tellsCode = true;
            a.sets = sets;
            a.ending = ending;
            a.ending.fromDatabase = true;
            return a;
        }

        /**
         * `Back::ending`: the ending of an error of the database, with the offset of its parse error where it is known in which text
         * (SQLERRD(5), `parseOffset`); where the Java runtime sent the database another text than Cobaltite's own, its offset is not
         * known here (`offsetRewritten`).
         */
        private static CobolDescription.Ending failedEnding(CobolDatabase.Failed f) {
            CobolDescription.Ending e = ending(-f.code, CobolDatabase.stateOfOra(f.code), f.getMessage(), null);
            if (f.offset != null && f.parsed != null) {
                e.offset = f.offset;
                e.offsetIn = f.parsed;
            }
            e.offsetRewritten = f.rewritten;
            return e;
        }

        private static CobolDescription.Ending ending(int code, String state, String message, Integer rows) {
            CobolDescription.Ending e = new CobolDescription.Ending();
            e.code = code;
            e.state = state;
            e.message = message;
            e.rows = rows;
            return e;
        }

        /** `done`: it ended well, with the rows which it changed, for SQLERRD(3). */
        private static CobolDescription.Answer done(Long rows) {
            Integer n = rows == null ? null : (int) Math.min(rows, Integer.MAX_VALUE);
            return ofDatabase(null, new ArrayList<>(), ending(0, null, null, n));
        }

        /**
         * `compiled`: the answer to a statement `text` which may have made a unit of PL/SQL: where that does not compile, SQLWARN5 and
         * SQLSTATE 01000 (Pro*COBOL Programmer's Guide 10.2, 6-16, 8-8, 8-9, Table 8-4). `settled`: it is a static CREATE of a procedure,
         * function, package or package body, which 8-9 names; for any other statement the flag is the point USQ120.
         */
        private CobolDescription.Answer compiled(CobolDatabase.Database db, boolean settled, String text) {
            CobolDescription.Answer a = done(null);
            if (db.compiledWithErrors()) {
                if (!settled) {
                    Unspecified.Decision d = decide("USQ120");
                    if (d == null || !d.accepted) {
                        throw wrong(refusedAt("USQ120", "not supported: the database executed and committed this statement with the warning ORA-24344, \"success with"
                                + " compilation error\", and no manual tells what SQLWARN and SQLSTATE have then: SQLWARN5 is for a static EXEC SQL CREATE of"
                                + " a PROCEDURE, FUNCTION, PACKAGE or PACKAGE BODY (Pro*COBOL Programmer's Guide 10.2, 8-9): " + shortly(text)));
                    }
                    noted(d);
                }
                a.ending.warnings.add(5);
                a.ending.state = "01000";
            }
            return a;
        }

        /** `changed`: UPDATE and DELETE of no rows are NOT FOUND (8-7, 8-15); INSERT of no rows is +100 with MODE=ANSI (8-7). */
        private static CobolDescription.Answer changed(String first, long n, int notFound, String mode) {
            CobolDescription.Answer a = done(n);
            if (n == 0) {
                if (first.equals("UPDATE") || first.equals("DELETE")) {
                    a.ending.code = notFound;
                } else if (first.equals("INSERT") && mode != null && !mode.equals("Oracle")) {
                    a.ending.code = 100;
                }
            }
            return a;
        }

        /**
         * The user, the password or the database of CONNECT: the characters of the host variable without the trailing blanks, which a
         * PIC X has with PICX=CHARF, the default (3-2; `value` of CONNECT in `to_database.rs`).
         */
        private static String connectText(List<CobolDatabase.Bind> binds, int i) {
            return i < binds.size() && binds.get(i).value != null ? trimSpaces(binds.get(i).value) : "";
        }

        private static List<CobolDatabase.Bind> chosen(List<CobolDatabase.Bind> binds, List<Integer> at) {
            List<CobolDatabase.Bind> out = new ArrayList<>();
            for (int i : at) {
                out.add(binds.get(i).copy());
            }
            return out;
        }

        private static List<List<CobolDatabase.Bind>> chosenRows(List<List<CobolDatabase.Bind>> rows, List<Integer> at) {
            List<List<CobolDatabase.Bind>> out = new ArrayList<>();
            for (List<CobolDatabase.Bind> r : rows) {
                out.add(chosen(r, at));
            }
            return out;
        }

        private static List<List<CobolDescription.Cell>> oneCell(CobolDatabase.Bind b) {
            CobolDescription.Cell c = b.value == null ? CobolDescription.Cell.NULL : CobolDescription.Cell.value(valueOf(b));
            List<List<CobolDescription.Cell>> rows = new ArrayList<>();
            rows.add(new ArrayList<>(List.of(c)));
            return rows;
        }

        static boolean asciiEqualsIgnoreCase(String a, String b) {
            if (a.length() != b.length()) {
                return false;
            }
            for (int i = 0; i < a.length(); i++) {
                char x = a.charAt(i);
                char y = b.charAt(i);
                if (x != y && !(x < 0x80 && y < 0x80 && Character.toUpperCase(x) == Character.toUpperCase(y))) {
                    return false;
                }
            }
            return true;
        }

        private static String withoutColons(String name) {
            int i = 0;
            while (i < name.length() && name.charAt(i) == ':') {
                i++;
            }
            return name.substring(i);
        }

        private static boolean sameHost(Host h, String n) {
            return asciiEqualsIgnoreCase(withoutColons(h.name), n);
        }

        private static int indexOfHost(List<Host> hosts, String n) {
            for (int i = 0; i < hosts.size(); i++) {
                if (sameHost(hosts.get(i), n)) {
                    return i;
                }
            }
            return -1;
        }

        /** The text for the database, and for each of its bind variables which host variable (or value of USING) it is. */
        private CobolDescription.Pair<String, List<Integer>> toBind(String text, boolean isDynamic, List<CobolDatabase.Bind> binds, List<Host> hosts) {
            CobolDescription.Pair<String, List<String>> b = isDynamic ? CobolDatabase.boundDynamic(text) : CobolDatabase.bound(text);
            List<Integer> at = new ArrayList<>();
            if (isDynamic) {
                if (b.second.size() != binds.size()) {
                    throw wrong(refusedAt("USQ123", notOneForOne(text, b.second, hosts, text)));
                }
                for (int i = 0; i < b.second.size(); i++) {
                    at.add(i);
                }
            } else {
                for (String n : b.second) {
                    int i = indexOfHost(hosts, n);
                    if (i < 0) {
                        throw wrong("not supported with a database yet: host variables which are not those of the statement: " + text);
                    }
                    at.add(i);
                }
            }
            return new CobolDescription.Pair<>(b.first, at);
        }

        /** `not_one_for_one`: why the place-holders `names` of the statement `prepared`, one for each appearance, and the host variables of USING are not one for one (USQ123). */
        private static String notOneForOne(String prepared, List<String> names, List<Host> hosts, String text) {
            List<String> distinct = names.stream().distinct().toList();
            List<String> again = distinct.stream().filter(n -> java.util.Collections.frequency(names, n) > 1).toList();
            if (again.isEmpty() || distinct.size() != hosts.size()) {
                return "not supported: bind variables which are not one for one with the host variables of USING, for which the manual does not tell what happens (Pro*COBOL Programmer's Guide 10.2, 9-11): " + text;
            }
            List<String> words = CobolDescription.words(prepared);
            boolean isBlock = isPlsqlBlock(prepared) || !words.isEmpty() && words.get(0).equals("CALL");
            String t = isBlock ? CobolDatabase.boundDynamic(prepared).first : "";
            List<String> several = again.stream().filter(n -> isBlock && CobolDatabase.mayBeGiven(t, names, n) > 1).map(n -> ":" + n).toList();
            String write = several.isEmpty()
                    ? "write USING " + String.join(", ", names.stream().map(n -> hosts.get(distinct.indexOf(n)).name).toList())
                    : "give a host variable for each appearance, and a different one for each to which the block gives, or as an argument of a call may give, a value, as for " + String.join(", ", several);
            return "not supported: the place-holder " + String.join(", ", again.stream().map(n -> ":" + n + " appears " + java.util.Collections.frequency(names, n) + " times").toList())
                    + ", and each appearance must correspond to a host variable of USING, which has " + hosts.size()
                    + " (Pro*COBOL Programmer's Guide 10.2, 9-11, 9-22): " + write + "; no page says what happens otherwise: " + text;
        }

        private static CobolDescription.ItemName itemName(String host) {
            String text = withoutColons(host);
            return new CobolDescription.ItemName(text, text.toUpperCase(Locale.ROOT), new ArrayList<>(), new ArrayList<>());
        }

        private static CobolDescription.ItemName itemNameAt(String host, long n) {
            CobolDescription.ItemName one = itemName(host);
            return new CobolDescription.ItemName(one.text + "(" + n + ")", one.name, one.groups, new ArrayList<>(List.of(n)));
        }

        /**
         * `raw_kept`: whether the bind variable `k` (from 0) of a block of PL/SQL or CALL is a RAW which the block only reads (`reads`, of
         * `CobolDatabase.rawReads`) and which came back as it was sent (`before`): its host variable gets nothing, so that the rest of a
         * VARRAW stays as it was (T0526). One of no bytes is NULL for PL/SQL, and may come back as either: the JDBC driver gives NULL. So too any other one
         * which was sent as NULL: nothing is returned for it, so that it does not fill a VARCHAR2 with blanks (`nullInto`).
         */
        private static boolean rawKept(boolean[] reads, int k, String before, CobolDatabase.Bind after) {
            String sent = before == null ? "" : before;
            return (after.kind.equals("Raw") || after.value == null || after.value.isEmpty()) && sent.equals(after.value == null ? "" : after.value) && k < reads.length && reads[k];
        }

        /** The host variable of each bind variable, of which USING can have one more than once. */
        private static List<String> ofUsing(List<Integer> at, List<Host> hosts) {
            return at.stream().map(i -> hosts.get(i).name).toList();
        }

        /**
         * `refuse_two_places`: before a block of dynamic SQL `t` runs, refuses, by the point USQ125, one whose text gives a host variable of USING a
         * value at two place-holders, so that the database does nothing. Where the policy accepts the point, `isTaken` takes a value after the block.
         */
        private void refuseTwoPlaces(String t, List<String> hosts, String text) {
            boolean[] surely = CobolDatabase.surelyGiven(t);
            for (int k = 0; k < hosts.size() && k < surely.length; k++) {
                for (int j = 0; j < k; j++) {
                    if (!surely[k] || !surely[j] || !asciiEqualsIgnoreCase(hosts.get(j), hosts.get(k))) {
                        continue;
                    }
                    Unspecified.Decision d = decide("USQ125");
                    if (d != null && d.accepted) {
                        return;
                    }
                    throw wrong(refusedAtDecided("USQ125", d, "not supported: the block gives " + hosts.get(k) + " a value at more than one place-holder, as USING has it for each of them (Pro*COBOL Programmer's Guide 10.2, 9-22), and no page says which value it keeps: give each of them its own host variable; the block was not executed: " + text));
                }
            }
        }

        /**
         * `is_taken` and `one_value`: whether the host variable of the bind variable `k` takes the value which that came back with. USING may give
         * it for more than one place-holder of a block of dynamic SQL ("each appearance must correspond to a host variable", Pro*COBOL
         * Programmer's Guide 10.2, 9-22, 6-14). One which the block only reads (`reads`) gives none; where one is left, or all have one value, the
         * host variable takes it. Else no page says which one it keeps: the point USQ125, asked once for the host variable, which takes the
         * last one in the text of those which the block surely gives a value (`surely`) or which came back with another one than was `sent`.
         */
        private boolean isTaken(int k, List<Integer> at, List<CobolDatabase.Bind> sent, List<CobolDatabase.Bind> given, boolean[] surely, boolean[] reads, List<Host> hosts, String text) {
            String host = hosts.get(at.get(k)).name;
            boolean asked = true;
            List<Integer> own = new ArrayList<>();
            for (int j = 0; j < at.size(); j++) {
                if (at.get(j) == null || sent.get(j) == null || !asciiEqualsIgnoreCase(hosts.get(at.get(j)).name, host)) {
                    continue;
                }
                asked &= j >= k;
                if (j >= reads.length || !reads[j]) {
                    own.add(j);
                }
            }
            // The block only reads each of them.
            if (own.isEmpty()) {
                return true;
            }
            int last = own.get(0);
            boolean one = true;
            boolean unchanged = false;
            for (int j : own) {
                one &= sameValue(given.get(own.get(0)), given.get(j));
                if (j < surely.length && surely[j] || !sameValue(sent.get(j), given.get(j))) {
                    last = j;
                } else {
                    unchanged = true;
                }
            }
            if (one) {
                return own.contains(k);
            }
            if (asked) {
                Unspecified.Decision d = decide("USQ125");
                if (d == null || !d.accepted) {
                    throw wrong(refusedAtDecided("USQ125", d, "not supported: the block gave " + host + (unchanged
                            ? " a value at one place-holder, and may have given it that which came back as it was sent at another" : " two values") + ", as USING has it for more than one place-holder (Pro*COBOL Programmer's Guide 10.2, 9-22), and no page says which one it keeps: give each of them its own host variable; the block was executed: what it committed stays in the database, and its other changes are rolled back, as the program ends here without COMMIT: " + text));
                }
                noted(d);
            }
            return k == last;
        }

        /** `is_taken` for the element `n` (from 0) of a bind variable of a block with host tables. */
        private boolean isTableTaken(int k, int n, List<Integer> places, List<List<CobolDatabase.Bind>> columns, List<CobolDatabase.Bound> given, boolean[] surely, boolean[] reads, List<Host> hosts, String text) {
            List<CobolDatabase.Bind> sent = new ArrayList<>();
            List<CobolDatabase.Bind> after = new ArrayList<>();
            for (int j = 0; j < places.size(); j++) {
                Integer p = places.get(j);
                CobolDatabase.Bound b = given.get(j);
                boolean one = p != null && b.is.equals("One") && n == 0;
                boolean table = p != null && b.is.equals("Table") && n < b.elements.size();
                CobolDatabase.Bind before = (one || table) && n < columns.get(p).size() ? columns.get(p).get(n) : null;
                CobolDatabase.Bind a = before == null ? null : one ? b.one : new CobolDatabase.Bind(b.elements.get(n), before.kind);
                if (table && a != null && b.got != null) {
                    a.got = b.got.get(n);
                }
                sent.add(before);
                after.add(a);
            }
            return sent.get(k) == null || isTaken(k, places, sent, after, surely, reads, hosts, text);
        }

        /** `same_value`: whether two values of the same host variable are one: numbers by what they are, those of a CHAR without the blanks at their end. */
        private static boolean sameValue(CobolDatabase.Bind a, CobolDatabase.Bind b) {
            String x = a.value == null ? "" : a.value;
            String y = b.value == null ? "" : b.value;
            if (x.isEmpty() || y.isEmpty()) {
                return x.isEmpty() && y.isEmpty();
            }
            if (a.isNumber()) {
                BigDecimal m = CobolDatabase.oracleNumber(x);
                BigDecimal n = CobolDatabase.oracleNumber(y);
                return x.equals(y) || m != null && n != null && m.compareTo(n) == 0;
            }
            if (a.kind.equals("Raw") || a.kind.equals("National")) {
                return x.equals(y);
            }
            if (a.got != null || b.got != null) {
                // The bytes of the character set of the connection, which `sent` has only where they are not ASCII.
                x = new String(bytesOf(a), StandardCharsets.ISO_8859_1);
                y = new String(bytesOf(b), StandardCharsets.ISO_8859_1);
            }
            return a.kind.equals("Char") ? withoutBlanks(x).equals(withoutBlanks(y)) : x.equals(y);
        }

        private static byte[] bytesOf(CobolDatabase.Bind b) {
            return b.got != null ? b.got : b.sent != null ? b.sent : b.value.getBytes(StandardCharsets.UTF_8);
        }

        private static String withoutBlanks(String s) {
            int end = s.length();
            while (end > 0 && s.charAt(end - 1) == ' ') {
                end -= 1;
            }
            return s.substring(0, end);
        }

        /** `returned_row`: INSERT, UPDATE or DELETE with RETURNING ... INTO, whose text ends with the bind variables of INTO: the row which it returned, and how it ended. */
        private CobolDescription.Answer returnedRow(CobolDatabase.Database db, String t, List<CobolDatabase.Bind> binds, List<CobolDatabase.Returning> returning, String first,
                int nothingFound, String mode, String text) throws CobolDatabase.Failed {
            CobolDatabase.Returned r = db.returning(t, binds, returning);
            CobolDescription.Ending ending = changed(first, r.count(), nothingFound, mode).ending;
            if (r.rows().isEmpty() && ending.code != 0) {
                return ofDatabase(null, new ArrayList<>(), ending);
            }
            if (r.rows().size() == 1) {
                List<CobolDescription.Cell> row = new ArrayList<>();
                List<String> one = r.rows().get(0);
                List<byte[]> oneChars = r.chars().get(0);
                for (int k = 0; k < one.size(); k++) {
                    CobolDatabase.Returning kind = returning.get(k);
                    row.add(one.get(k) == null ? CobolDescription.Cell.NULL
                            : CobolDescription.Cell.value(kind.isNumber() ? valueOf(one.get(k), true)
                                    : kind.isNational() ? CobolDescription.Value.text(one.get(k))
                                    : kind.isRaw() ? CobolDescription.Value.bytes(oneChars.get(k))
                                    : kind.isText() ? (oneChars.get(k) != null ? CobolDescription.Value.chars(oneChars.get(k)) : valueOf(one.get(k), false))
                                    : CobolDescription.Value.text("")));
                }
                List<List<CobolDescription.Cell>> rows = new ArrayList<>();
                rows.add(row);
                return ofDatabase(rows, new ArrayList<>(), ending);
            }
            if (r.rows().isEmpty()) {
                // No row without NOT FOUND: only MERGE does that (USQ013 retired), whose RETURNING the grammar does not take.
                throw wrong("RETURNING returned no row and the statement did not end with NOT FOUND, which only MERGE does, whose RETURNING Cobaltite does not take: a defect of Cobaltite: " + text);
            }
            throw wrong(RETURNING_ROWS + ": " + text);
        }

        /** `is_cursor`: whether CURRENT OF `name` is of the cursor which goes by `key`: "only the first 31 characters are significant" (Pro*COBOL Programmer's Guide 10.2, 5-9). */
        static boolean isCursor(String key, String name) {
            return asciiEqualsIgnoreCase(key, name)
                    || key.codePointCount(0, key.length()) == 31 && name.codePointCount(0, name.length()) > 31 && asciiEqualsIgnoreCase(key, name.substring(0, name.offsetByCodePoints(0, 31)));
        }

        /** `scalars`: those of `given`, null for a host table and a cursor variable. */
        private static List<CobolDatabase.Bind> scalars(List<CobolDatabase.Bound> given) {
            List<CobolDatabase.Bind> out = new ArrayList<>();
            for (CobolDatabase.Bound b : given) {
                out.add(b.is.equals("One") ? b.one : null);
            }
            return out;
        }

        /** What a block of PL/SQL gave back, for the host variables: NULL is null (6-2, 14-30). */
        private List<CobolDescription.Pair<CobolDescription.ItemName, CobolDescription.Value>> sets(String t, boolean[] reads, List<Integer> at, List<CobolDatabase.Bind> binds,
                List<CobolDatabase.Bind> given, List<Host> hosts, String text) {
            List<CobolDescription.Pair<CobolDescription.ItemName, CobolDescription.Value>> out = new ArrayList<>();
            List<CobolDatabase.Bind> sent = at.stream().map(binds::get).toList();
            boolean[] surely = CobolDatabase.surelyGiven(t);
            for (int k = 0; k < at.size(); k++) {
                Host h = hosts.get(at.get(k));
                // A locator of a LOB is no item of the program which a value goes into: the statements of LOBs work on its LOB.
                if (h.handle != null && isLob(h.handle)) {
                    continue;
                }
                CobolDatabase.Bind after = given.get(k);
                if (!isTaken(k, at, sent, given, surely, reads, hosts, text) || rawKept(reads, k, binds.get(at.get(k)).value, after)) {
                    continue;
                }
                out.add(new CobolDescription.Pair<>(itemName(h.name), after.value == null ? null : valueOf(after)));
            }
            return out;
        }

        /**
         * Refuses, where the connection keeps the bytes of texts (`exact`), an element of a host table of characters which a block gave
         * back and whose bytes are not known: the JDBC driver gives the elements of a PL/SQL table as characters (getPlsqlIndexTable),
         * while Oracle gives the bytes which the database has (GUID-372A5104). Elsewhere `setHost` refuses them (`fetchedText`). Not
         * a table whose bytes the block gave (`Bound.got`, at a database in JA16SJIS, T0358).
         */
        void tableTexts(List<Integer> places, List<CobolDatabase.Bound> given, List<Host> hosts) {
            if (!exact()) {
                return;
            }
            for (int k = 0; k < places.size(); k++) {
                Integer p = places.get(k);
                CobolDatabase.Bound b = given.get(k);
                if (p == null || !b.is.equals("Table") || b.kind.equals("Number") || b.got != null) {
                    continue;
                }
                for (int j = 0; j < b.elements.size(); j++) {
                    if (b.elements.get(j) != null) {
                        charactersOfTheDatabase(b.elements.get(j), itemNameAt(hosts.get(p).name, j + 1).text);
                    }
                }
            }
        }

        /** `table_sets`: one item for a scalar, and for a host table an item for each element which its PL/SQL table has after the block. */
        private List<CobolDescription.Pair<CobolDescription.ItemName, CobolDescription.Value>> tableSets(String t, boolean[] reads, List<Integer> places,
                List<List<CobolDatabase.Bind>> columns, List<CobolDatabase.Bound> given, List<Host> hosts, String text) {
            List<CobolDescription.Pair<CobolDescription.ItemName, CobolDescription.Value>> out = new ArrayList<>();
            boolean[] surely = CobolDatabase.surelyGiven(t);
            for (int k = 0; k < places.size(); k++) {
                Integer p = places.get(k);
                if (p == null) {
                    continue;
                }
                String host = hosts.get(p).name;
                CobolDatabase.Bound b = given.get(k);
                switch (b.is) {
                    case "Cursor" -> {
                    }
                    case "One" -> {
                        if (isTableTaken(k, 0, places, columns, given, surely, reads, hosts, text) && !rawKept(reads, k, columns.get(p).get(0).value, b.one)) {
                            out.add(new CobolDescription.Pair<>(itemName(host), b.one.value == null ? null : valueOf(b.one)));
                        }
                    }
                    default -> {
                        for (int j = 0; j < b.elements.size(); j++) {
                            if (!isTableTaken(k, j, places, columns, given, surely, reads, hosts, text)) {
                                continue;
                            }
                            String e = b.elements.get(j);
                            // An element of a RAW: the bytes which the block gave (`Bound.got`), as the hexadecimal characters of a `Bind` of the kind "Raw" (T0656).
                            if (b.kind.equals("Raw")) {
                                String hex = e == null || b.got == null ? e : java.util.HexFormat.of().withUpperCase().formatHex(b.got.get(j));
                                CobolDatabase.Bind after = new CobolDatabase.Bind(hex, "Raw");
                                if (j >= columns.get(p).size() || !rawKept(reads, k, columns.get(p).get(j).value, after)) {
                                    out.add(new CobolDescription.Pair<>(itemNameAt(host, j + 1), e == null ? null : valueOf(after)));
                                }
                                continue;
                            }
                            if (e == null && j < columns.get(p).size() && rawKept(reads, k, columns.get(p).get(j).value, new CobolDatabase.Bind(null, "Text"))) {
                                continue;
                            }
                            // The bytes which the database has, where the block gave them (`Bound.got`), as `valueOf` of a `Bind`.
                            CobolDescription.Value v = e == null ? null : b.got != null ? CobolDescription.Value.chars(b.got.get(j)) : valueOf(e, b.kind.equals("Number"));
                            out.add(new CobolDescription.Pair<>(itemNameAt(host, j + 1), v));
                        }
                    }
                }
            }
            return out;
        }

        /** What a block gave back in a bind variable: the bytes of a text where the connection keeps them (`Bind.got`), else `valueOf`. */
        private static CobolDescription.Value valueOf(CobolDatabase.Bind b) {
            // A RAW is its bytes, from the hexadecimal characters of the bind, as `Back::value` (Table 4-9 on 4-31; T0526).
            if (b.kind.equals("Raw")) {
                return CobolDescription.Value.bytes(java.util.HexFormat.of().parseHex(b.value));
            }
            return b.got != null ? CobolDescription.Value.chars(b.got) : valueOf(b.value, b.isNumber());
        }

        /** `value_of` of to_database.rs */
        private static CobolDescription.Value valueOf(String text, boolean number) {
            if (!number) {
                return CobolDescription.Value.text(text);
            }
            CobolDescription.Value d = CobolDatabase.oracleValue(text);
            if (d == null) {
                throw wrong("the number " + text + " which a block of PL/SQL gave back is no NUMBER of Oracle (SQL Language Reference 23, 2-12)");
            }
            return d;
        }

        /** What a value of a descriptor or an SQLDA is sent as: the kind of its `Bind`, and the bytes of a "Char" (`BindKind::Char`), also where it is NULL, else 0. */
        record SentAs(String kind, int size) {
        }

        /** `Executing::ansi_kinds`: for each item of a descriptor of USING, what its value is sent as (`sentKind`). */
        List<SentAs> ansiKinds(OracleOptions o, AnsiDescriptor d) {
            AnsiKey key = ansiKey(d);
            AnsiArea area = session.descriptors.get(key);
            if (area == null) {
                throw wrong("the descriptor " + key.name() + " is not allocated");
            }
            List<SentAs> out = new ArrayList<>();
            for (int i = 0; i < area.items.size(); i++) {
                AnsiEntry entry = area.items.get(i);
                String what = "the DATA of VALUE " + (i + 1) + " of the descriptor " + key.name();
                if (entry.data == null) {
                    throw ansiNotSet(what);
                }
                Host host = ansiTyped(o, entry.kind, entry.data.host(), d.isLittle);
                long[] external = ansiExternal(o, what, host.occurrence(1), entry);
                out.add(sentKind((int) external[0], external[1], what));
            }
            return out;
        }

        /** `Executing::ansi_returned`: for each item of the INTO descriptor of RETURNING, whose REF DATA is a host variable, what it gets, as INTO of a static RETURNING has it. */
        List<CobolDatabase.Returning> ansiReturned(OracleOptions o, AnsiDescriptor d) {
            AnsiKey key = ansiKey(d);
            AnsiArea area = ansiArea(key);
            List<CobolDatabase.Returning> out = new ArrayList<>();
            for (int i = 0; i < area.items.size(); i++) {
                AnsiEntry entry = area.items.get(i);
                String what = "the DATA of VALUE " + (i + 1) + " of the descriptor " + key.name();
                if (entry.data == null) {
                    throw ansiNotSet(what);
                }
                Host host = ansiTyped(o, entry.kind, entry.data.host(), d.isLittle);
                long code = ansiExternal(o, what, host.occurrence(1), entry)[0];
                boolean raw = code == 15 || code == 23 || code == 24 || code == 95;
                out.add(new CobolDatabase.Returning(raw ? "Raw" : isNumber(host) ? "Number" : isNational(host) ? "National" : "Text"));
            }
            return out;
        }

        /**
         * `Executing::ansi_raws`: for each item of the descriptor of FETCH ... INTO which has DATA, whether its external datatype is VARRAW
         * (15), RAW (23), LONG RAW (24) or LONG VARRAW (95); for one without DATA, whether its TYPE is one of them (`isRawType`, 10-12).
         */
        List<Boolean> ansiRaws(OracleOptions o, AnsiDescriptor d) {
            AnsiKey key = ansiKey(d);
            AnsiArea area = session.descriptors.get(key);
            if (area == null) {
                return List.of();
            }
            OracleOptions options = o == null ? new OracleOptions() : o;
            List<Boolean> out = new ArrayList<>();
            for (int i = 0; i < area.items.size(); i++) {
                AnsiEntry entry = area.items.get(i);
                if (entry.data == null) {
                    out.add(entry.kind != null && isRawType(options, entry.kind));
                    continue;
                }
                String what = "the DATA of VALUE " + (i + 1) + " of the descriptor " + key.name();
                Host host = ansiTyped(o, entry.kind, entry.data.host(), d.isLittle);
                long code = ansiExternal(o, what, host.occurrence(1), entry)[0];
                out.add(code == 15 || code == 23 || code == 24 || code == 95);
            }
            return out;
        }

        /** `is_raw_type` of sql.rs: whether the TYPE `c` of an ANSI item is VARRAW, RAW, LONG RAW or LONG VARRAW, negative with TYPE_CODE=ANSI (10-3, 11-12). */
        static boolean isRawType(OracleOptions o, int c) {
            long code = o.typeCodeAnsi ? -(long) c : c;
            return code == 15 || code == 23 || code == 24 || code == 95;
        }

        /** `Executing::oracle_raws`: for each buffer of the SQLDA of FETCH ... USING DESCRIPTOR, whether SELDVTYP is VARRAW, RAW, LONG RAW or LONG VARRAW (11-12). */
        List<Boolean> oracleRaws(OracleSqlda d) {
            List<Boolean> out = new ArrayList<>();
            long room = sqldaRoom(d);
            for (long j = 1; j <= room; j++) {
                int code = sqldaValue(d.kind.occurrence(j)).and(BigInteger.valueOf(0x7FFF)).intValue();
                out.add(code == 15 || code == 23 || code == 24 || code == 95);
            }
            return out;
        }

        /** `Executing::oracle_kinds`: the same for the bind variables of an SQLDA of Method 4, by BNDDVTYP. */
        List<SentAs> oracleKinds(OracleSqlda d) {
            List<SentAs> out = new ArrayList<>();
            long room = sqldaRoom(d);
            for (long j = 1; j <= room; j++) {
                int code = sqldaValue(d.kind.occurrence(j)).and(BigInteger.valueOf(0x7FFF)).intValue();
                // BNDDVLN: the length of the buffer of the value (11-6).
                out.add(sentKind(code, sqldaNumber(d.vlen.occurrence(j)), "the bind variable " + j + " of the SQLDA, of BNDDVTYP(" + j + ")"));
            }
            return out;
        }

        /** `sent_kind`: what a value of an external datatype is sent as, whose buffer has `length` bytes (Table 11-2 on 11-12). */
        private static SentAs sentKind(int code, long length, String what) {
            return switch (code) {
                case 2, 3, 4, 6, 7, 91 -> new SentAs("Number", 0);
                case 1, 5, 8, 9, 94, 97, 11 -> new SentAs("Text", 0);
                // CHARF (96) with its trailing blanks, as a CHAR, as a PIC X with PICX=CHARF goes (4-23, T0352).
                case 96 -> new SentAs("Char", (int) Math.min(Math.max(length, 1), Integer.MAX_VALUE));
                case 12 -> new SentAs("Date", 0);
                case 15, 23, 24, 95 -> new SentAs("Raw", 0);
                default -> throw wrong("not supported with a database yet: " + what + ", of the external datatype " + code + ", which is sent as its bytes");
            };
        }

        /** `Executing::is_number` of to_database.rs */
        /**
         * `Executing::national_received`: refuses CHAR data which comes in the set of NLS_LANG (`Value.nlsData`, or bytes) for the PIC N
         * host variable `name`, where that set lacks characters of the database: a descriptor of ANSI dynamic SQL (14.8.5).
         */
        void nationalReceived(String name) {
            String why = clientCharset(false) != null ? nationalLossless(name) : null;
            if (why != null) {
                throw wrong(why);
            }
        }

        /** `is_raw` of to_database.rs: a host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW, which gets a RAW column as its bytes (Table 4-9 on 4-31). */
        boolean isRaw(Host h) {
            return h.handle == null && h.external != null && h.external.kind.isRaw();
        }

        /** `Executing::is_national`: a PIC N host variable, without VAR (4-34), which is no handle. */
        boolean isNational(Host h) {
            return h.handle == null && h.external == null && h.value.isItem() && m.kind(h.value.item).isNational();
        }

        /**
         * `Executing::national_lossless`: null where the character set of NLS_LANG has every character of the database (a set of Unicode,
         * or that of the database), else why a PIC N host variable `name` cannot get CHAR data in it.
         */
        String nationalLossless(String name) {
            CobolDescription.Pair<String, Charset> client = clientCharset(false);
            boolean lossless = client != null && (client.second == Charset.AL32UTF8 || client.second == Charset.UTF8 || sameCharset(client.first));
            if (lossless) {
                return null;
            }
            String set = client == null ? "US7ASCII" : client.first;
            String database = session.database == null || session.database.charset() == null ? "not known" : session.database.charset();
            return "not supported with a database yet: CHAR data for " + name + ", a PIC N host variable, which Pro*COBOL gets in the national"
                    + " character set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5), but which comes here from a cursor"
                    + " variable or into a descriptor in " + set + ", the character set of NLS_LANG, to which Oracle converts it from " + database
                    + ", the character set of the database, with another character for one which " + set + " lacks; TO_NCHAR makes it national";
        }

        boolean isNumber(Host h) {
            if (h.handle != null || !h.value.isItem()) {
                return false;
            }
            CobolDescription.Kind k = m.kind(h.value.item);
            return k.is == CobolDescription.Kind.Is.NUMBER || k.is == CobolDescription.Kind.Is.FLOATING;
        }

        /**
         * `Executing::char_kind`: the size of the CHAR which Pro*COBOL sends a host variable as ("Char"), or 0: a PIC X item with
         * PICX=CHARF, the default, and one of EXEC SQL VAR ... IS CHARF or CHAR (CHARF then) (4-23, 14-25, 4-34 to 4-37), the elements of a host table too.
         */
        int charSize(Host h) {
            if (h.handle != null || !h.value.isItem() || !m.kind(h.value.item).isText()) {
                return 0;
            }
            boolean charf = h.external == null || h.external.kind == ExternalType.CHAR ? keepsBlanks : h.external.kind == ExternalType.CHAR_F;
            return charf ? Math.max(m.size(h.value.item), 1) : 0;
        }

        /** `Executing::declared` (T0571): the declared length in bytes of the text of a host variable, of a VARCHAR that of its string field (4-21). */
        int declared(Host h) {
            return m.size(h.value.isItem() ? h.value.item : h.value.text);
        }

        /** `Executing::answer`: the next answer for a statement. */
        CobolDescription.Answer answer(Sql s, String other, List<CobolDescription.Pair<String, String>> values) {
            return findAnswer(description, given, s, at == null ? null : at[0], other, values);
        }

        // -- host variables -------------------------------------------------------------------------------

        /** `Executing::put_boolean`: TRUE or FALSE of a BOOLEAN column into a host variable. */
        void putBoolean(Sql s, Host h, boolean b) {
            if (s.oracle == null) {
                throw wrong("the description of the input has true or false for " + h.name + ", which are for the BOOLEAN of Pro*COBOL: " + shortly(s.text));
            }
            if (h.external != null && h.external.kind != ExternalType.BOOLEAN) {
                String why = "as the Pro*COBOL Programmer's Guide 23 tells what a PIC X and a PIC 9 get from a BOOLEAN (5.4), and not what other external datatypes do";
                throw wrong("not supported: true or false of the description of the input for " + h.name + ", which is VAR " + h.external.kind.written + ", " + why + ": " + shortly(s.text));
            }
            Host plain = h.copy();
            plain.external = null;
            Place place = h.value.place();
            boolean varying = !h.value.isItem();
            CobolDescription.Kind kind = m.kind(place);
            if (kind.is == CobolDescription.Kind.Is.NUMBER && !varying) {
                setHost(plain, whole(b ? 1 : 0));
            } else if (kind.isText()) {
                String word = b ? "TRUE" : "FALSE";
                int size = m.size(place);
                if (size < word.length()) {
                    throw wrong(h.name + " has " + size + " bytes, too few for " + word + ": a CAST of BOOLEAN to CHAR(n) or VARCHAR(n) is an error then (SQL Language "
                            + "Reference 23, Boolean Data Type), whose number the manuals do not give; the description of the input can give it as "
                            + "`sqlcode`: " + shortly(s.text));
                }
                String text = varying ? word : Cobol.pad(word, size);
                setHost(plain, CobolDescription.Value.text(text));
            } else {
                String why = "as the Pro*COBOL Programmer's Guide 23 tells what a PIC X and a PIC 9 get from a BOOLEAN (5.4), and not what others do";
                throw wrong("not supported: true or false of the description of the input for " + h.name + ", which is neither, " + why + ": " + shortly(s.text));
            }
        }

        /** `Executing::boolean_in`: what a host variable of VAR ... IS BOOLEAN gives the database. */
        String booleanIn(Host h) {
            boolean truth;
            if (h.value.isItem() && m.kind(h.value.item).is == CobolDescription.Kind.Is.NUMBER) {
                BigDecimal n = number(h.value.item);
                BigInteger i = CobolDescription.toInteger(n);
                if (i == null) {
                    String why = "and a BOOLEAN takes TRUE, true, FALSE, false or an integer (Pro*COBOL Programmer's Guide 23, 4.1.2.24)";
                    throw wrong(h.name + " has " + CobolDescription.written(n) + ", which is not an integer, " + why);
                }
                truth = i.signum() != 0;
            } else {
                String text = trimSpaces(hostText(h.value));
                switch (text) {
                    case "TRUE", "true" -> truth = true;
                    case "FALSE", "false" -> truth = false;
                    default -> {
                        BigInteger i = parseI128(text);
                        if (i == null) {
                            String why = "the values of a BOOLEAN (Pro*COBOL Programmer's Guide 23, 4.1.2.24)";
                            throw wrong(h.name + " has " + debug(text) + ", which is not TRUE, true, FALSE, false or an integer, " + why);
                        }
                        truth = i.signum() != 0;
                    }
                }
            }
            return truth ? "TRUE" : "FALSE";
        }

        /**
         * `Executing::descriptor_value`: the value of a host variable of a descriptor or of the SQLDA of Method 4 whose
         * TYPE gives it an external datatype, for a bind variable: what `hostValue` gives, except RAW, LONG RAW, VARRAW
         * and LONG VARRAW, which are their bytes as hexadecimal characters (Pro*COBOL Programmer's Guide 10.2, 4-6 to
         * 4-8, Table 11-2 on 11-12).
         */
        String descriptorValue(Host h) {
            if (h.external != null && h.external.kind.isRaw()) {
                if (h.indicator != null && number(h.indicator).signum() < 0) {
                    return null;
                }
                byte[] data = externalData(h, h.external).first;
                StringBuilder hex = new StringBuilder();
                for (byte b : data) {
                    hex.append(String.format(Locale.ROOT, "%02X", b & 0xFF));
                }
                return hex.toString();
            }
            return hostValue(h);
        }

        /** `Executing::data_bytes`: all bytes of an item, or as many of the data as the length item tells. */
        byte[] dataBytes(Host h) {
            if (h.value.isItem()) {
                return m.bytes(h.value.item);
            }
            int size = m.size(h.value.text);
            BigInteger k = CobolDescription.toInteger(number(h.value.length));
            if (k == null || k.signum() < 0 || k.compareTo(BigInteger.valueOf(size)) > 0) {
                throw wrong("the length of " + (h.name.startsWith(":") ? h.name.substring(1) : h.name) + " is not from 0 to " + size);
            }
            return m.bytesPart(h.value.text, 0, k.intValue());
        }

        /**
         * `Executing::host_value`: what is in a host variable, as a text; null for NULL. The elements of a host table go as a host
         * variable of their kind does: a PIC X with its trailing blanks with PICX=CHARF (14-25; T0352).
         */
        String hostValue(Host h) {
            String[] handle = handleValue(h);
            if (handle != null) {
                return handle[0];
            }
            if (h.indicator != null && number(h.indicator).signum() < 0) {
                return null;
            }
            if (h.external != null && h.external.kind == ExternalType.BOOLEAN) {
                return booleanIn(h);
            }
            // SQL TYPE IS BINARY(n), VARBINARY(n) and LONG-VARBINARY(n) go as their bytes, which the answers compare as those of RAW
            // (`host_value`; tkm1742952540666, tvg1742952540748 of Visual COBOL 12.0).
            if (h.binary && h.external == null) {
                return rawText(dataBytes(h));
            }
            // SQL TYPE IS DATE-RECORD and the other records, CHAR-VARYING(n) and DATE, TIME and TIMESTAMP, as `host_value`.
            if (h.isRecord()) {
                try {
                    return recordSent(h.form, h.formIsLittle, m.bytes(h.value.item));
                } catch (CobolDescription.Why why) {
                    throw wrong(withoutColon(h.name) + " cannot be sent, as " + why.getMessage());
                }
            }
            if ("CharVarying".equals(h.form) && withoutBlanks(m.bytes(h.value.item)).length == 0) {
                return " ";
            }
            if ("Datetime".equals(h.form)) {
                return datetimeText(h.value.item);
            }
            if (h.external != null) {
                External e = h.external;
                switch (e.kind) {
                    case DECIMAL, DISPLAY, DISPLAY_TRAILING, UNSIGNED, UNSIGNED_DISPLAY, OVERPUNCH_LEADING, OVERPUNCH_TRAILING, INTEGER, FLOAT -> {
                        if (h.value.isItem()) {
                            Place p = h.value.item;
                            CobolDescription.Kind k = m.kind(p);
                            if (k.is == CobolDescription.Kind.Is.NUMBER) {
                                return CobolDescription.written(numberSent(p, e.kind == ExternalType.UNSIGNED));
                            }
                            if (k.isHexadecimal()) {
                                return CobolDescription.written(m.hexadecimal(p));
                            }
                            if (k.is == CobolDescription.Kind.Is.FLOATING) {
                                return binaryFloating(p);
                            }
                        }
                    }
                    default -> {
                    }
                }
                byte[] data = externalData(h, e).first;
                String name = m.name(h.value.place());
                String internal = null;
                try {
                    switch (e.kind) {
                        case NUMBER -> internal = CobolDescription.written(oracleNumberOf(data));
                        case VARNUM -> {
                            int n = data.length == 0 ? 0 : data[0] & 0xFF;
                            int most = Math.max(data.length - 1, 0);
                            if (n == 0 || n > most) {
                                throw wrong("the length byte of the VARNUM " + name + " is " + n + ", which is not from 1 to " + most);
                            }
                            internal = CobolDescription.written(oracleNumberOf(Arrays.copyOfRange(data, 1, n + 1)));
                        }
                        case DATE -> internal = oracleDateOf(data);
                        default -> {
                        }
                    }
                } catch (CobolDescription.Why why) {
                    throw wrong(name + ": " + why.getMessage());
                }
                if (internal != null) {
                    return internal;
                }
                return switch (e.kind) {
                    // LONG keeps its blanks too (design/probes/procobol-sqlca/oci-14.txt).
                    case CHAR_F, LONG -> sentChars(data, name);
                    // CHARF or VARCHAR2 by PICX (4-4).
                    case CHAR -> sentChars(keepsBlanks ? data : withoutBlanks(data), name);
                    case VARCHAR2, VARCHAR, LONG_VARCHAR -> sentChars(withoutBlanks(data), name);
                    case STRING, CHAR_Z -> {
                        int end = data.length;
                        for (int i = 0; i < data.length; i++) {
                            if (data[i] == 0) {
                                end = i;
                                break;
                            }
                        }
                        byte[] cut = Arrays.copyOfRange(data, 0, end);
                        yield sentChars(e.kind == ExternalType.STRING ? withoutBlanks(cut) : cut, name);
                    }
                    // `host_value`: the bytes, which the answers of the description compare as bytes (`rawText`); with a
                    // database it gets their hexadecimal digits.
                    case RAW, LONG_RAW, VARRAW, LONG_VARRAW -> {
                        String text = strictUtf8(data);
                        if (text != null) {
                            yield text;
                        }
                        if (description.database != null && description.database.connect() != null) {
                            yield hex(data);
                        }
                        yield rawText(data);
                    }
                    // The text of the ROWID, which a statement puts there filled with spaces, in ASCII (`host_value`).
                    case ROWID -> {
                        if (!isAscii(data)) {
                            throw wrong("not supported: " + name + " of ROWID has the bytes X'" + hex(data)
                                    + "', which no ROWID has: it is the text which a statement put into it, in ASCII");
                        }
                        yield trimSpaces(new String(data, StandardCharsets.US_ASCII));
                    }
                    default -> sentChars(withoutBlanks(data), name);
                };
            }
            if (!h.value.isItem()) {
                return hostText(h.value, true);
            }
            Place p = h.value.item;
            CobolDescription.Kind k = m.kind(p);
            if (k.is == CobolDescription.Kind.Is.NUMBER) {
                return CobolDescription.written(numberSent(p, false));
            }
            if (k.isHexadecimal()) {
                return CobolDescription.written(m.hexadecimal(p));
            }
            if (k.is == CobolDescription.Kind.Is.FLOATING) {
                return binaryFloating(p);
            }
            if (k.isText() && (cutsAtNull || detectsDates != null || runDates != null && runDates.detectDate)) {
                byte[] bytes = m.bytes(p);
                int end = bytes.length;
                if (cutsAtNull) {
                    for (int i = 0; i < bytes.length; i++) {
                        if (bytes[i] == 0) {
                            end = i;
                            break;
                        }
                    }
                }
                String text = sentChars(withoutBlanks(Arrays.copyOfRange(bytes, 0, end)), m.name(p));
                String d = detectsDates == null ? null : detected(text, detectsDates);
                // Whether the database decides if it is sent so (DETECTDATE=SERVER), where that makes a difference.
                boolean byServer = d != null && detectsDates.detectByServer && !d.equals(text);
                if (runDates != null) {
                    String r = runDates.detectDate ? detected(text, runDates) : null;
                    if (!Objects.equals(d, r) || byServer != (r != null && runDates.detectByServer && !r.equals(text))) {
                        datesOfTheSource(m.name(p), "which may be in");
                    }
                }
                if (byServer) {
                    throw wrong("not supported: " + m.name(p) + " with DETECTDATE=SERVER and the answers of a description, as it has the form of a date, a time or a timestamp,"
                            + " and OpenESQL asks the database whether it is for a column of one (DETECTDATE, xcz1742952523748 of Visual COBOL 12.0), which they do not tell");
                }
                return d != null ? d : text;
            }
            return hostText(h.value, true);
        }

        private static String withoutColon(String name) {
            return name.startsWith(":") ? name.substring(1) : name;
        }

        /** `Executing::datetime_text`: a host variable of SQL TYPE IS DATE, TIME, TIMESTAMP or TIMESTAMP-OFFSET, without DETECTDATE. */
        private String datetimeText(Place p) {
            byte[] bytes = m.bytes(p);
            int end = bytes.length;
            for (int i = 0; cutsAtNull && i < end; i++) {
                if (bytes[i] == 0) {
                    end = i;
                }
            }
            String text = sentChars(withoutBlanks(Arrays.copyOfRange(bytes, 0, end)), m.name(p));
            OpenEsqlOptions o = dates;
            String date = o == null ? null : detected(text, o);
            if (runDates != null && !Objects.equals(date, detected(text, runDates))) {
                datesOfTheSource(m.name(p), "which may be in");
            }
            return date != null ? date : text;
        }

        /** `Executing::set_record`: puts the text of a date, a time or a timestamp in ISO 8601 into a record. */
        private void setRecord(Host h, CobolDescription.Value value) {
            String name = withoutColon(h.name);
            if (!value.isText() && !value.isChars()) {
                throw wrong("not supported: a value which is no date or time for " + name
                        + ", a record of a date or a time (SQL Data Types, uie1742952528511 of Visual COBOL 12.0)");
            }
            String text = value.isText() ? value.text : lossy(value.chars);
            RecordReceived got = recordReceived(h.form, h.formIsLittle, text);
            if (got == null) {
                throw wrong("not supported: " + debug(text) + " for " + name
                        + ", as no page says what a record gets for a value which is not of its type (SQL Data Types, uie1742952528511 of Visual COBOL 12.0)");
            }
            if (got.losesFraction) {
                throw wrong("not supported: " + text + " for " + name
                        + ", as a TIME-RECORD has no item for the fraction of a second, and no page says what becomes of one (guj1742952543923 of Visual COBOL 12.0)");
            }
            if (got.hasNegativeMinutes) {
                Unspecified.Decision d = decide("USQ136");
                if (d == null || !d.accepted) {
                    throw wrong(refusedAt("USQ136", "not supported: " + text + " for " + name
                            + ", as no page says whether the minutes of an offset before UTC are negative in the item -TZ-MIN (iht1742952544101 of Visual COBOL 12.0)"));
                }
                // They have the sign of the hour already.
                noted(d);
            }
            if (got.hasFraction) {
                Unspecified.Decision d = decide("USQ135");
                if (d == null || !d.accepted) {
                    throw wrong(refusedAt("USQ135", "not supported: " + text + " for " + name
                            + ", as its fraction is \"right justified when returned\", and no page says of how many digits (rkz1742952528124 of Visual COBOL 12.0)"));
                }
                noted(d);
            }
            m.writePart(h.value.item, 0, got.bytes);
        }

        /**
         * What `host_value` sends of a host variable of COMP-1 or COMP-2 in binary floating point: what DISPLAY shows
         * of it (`display_as(Style::Readable, ..)`, which is `Floating::display`), such as {@code -0.75} or
         * {@code 1.5E-16}.
         */
        String binaryFloating(Place p) {
            byte[] bytes = m.bytes(p);
            StringBuilder text = new StringBuilder();
            for (byte b : bytes) {
                text.append((char) (b & 0xFF));
            }
            boolean isShort = m.kind(p).floating.equals("Short");
            double value = isShort ? Cobol.fromComp1(text.toString()) : Cobol.fromComp2(text.toString());
            if (!Double.isFinite(value)) {
                // `Fault::NotNumeric` of `Floating::get`.
                throw wrong("this is not a valid number");
            }
            if (isOracle()) {
                return Cobol.with15Digits(value);
            }
            return (isShort ? Cobol.show((float) value) : Cobol.show(value)).trim();
        }

        /** `Executing::external_data`: the bytes which a host variable sends, and how many there are with the length field. */
        CobolDescription.Pair<byte[], Integer> externalData(Host h, External e) {
            if (!h.value.isItem()) {
                int size = m.size(h.value.text);
                BigInteger n = CobolDescription.toInteger(number(h.value.length));
                if (n == null || n.signum() < 0 || n.compareTo(BigInteger.valueOf(size)) > 0) {
                    throw wrong("the length of " + m.name(h.value.text) + " is not from 0 to " + size);
                }
                // Only the bytes which are sent are read, and checked.
                return new CobolDescription.Pair<>(m.bytesPart(h.value.text, 0, n.intValue()), size);
            }
            Place p = h.value.item;
            int size = m.size(p);
            Integer k = e.kind.varying();
            if (k == null) {
                return new CobolDescription.Pair<>(m.bytes(p), size);
            }
            if (size < k) {
                throw wrong(m.name(p) + " has " + size + " bytes, but " + e.kind.written + " needs a " + k + "-byte length field");
            }
            long n = signedPrefix(m.bytesPart(p, 0, k), 0, k, e.littlePrefix);
            int cap = size - k;
            if (n < 0 || n > cap) {
                throw wrong("the length field of " + m.name(p) + " is " + n + ", which is not from 0 to " + cap);
            }
            // A length of 0 is the empty value, as in Rust; a reference modification of no characters is not one.
            return new CobolDescription.Pair<>(n == 0 ? new byte[0] : m.bytesPart(p, k, (int) n), cap);
        }

        /** `Executing::host_values`: `rows`, how many of the tables are used. */
        List<CobolDescription.Pair<String, String>> hostValues(List<Host> all, Long rows) {
            List<CobolDescription.Pair<String, String>> out = new ArrayList<>();
            for (Host h : all) {
                if (rows == null || h.occurs == null) {
                    out.add(new CobolDescription.Pair<>(h.name, hostValue(h)));
                } else {
                    for (long i = 1; i <= rows; i++) {
                        Host one = h.occurrence(i);
                        out.add(new CobolDescription.Pair<>(one.name, hostValue(one)));
                    }
                }
            }
            return out;
        }

        /** `Executing::host_text`: the characters; spaces at the end of an item of fixed length do not count. */
        String hostText(HostValue value) {
            return hostText(value, false);
        }

        /**
         * `host_text`, or with `sent` `host_sent`: the characters of a bind variable which goes to the database as the bytes of its host
         * variable (`sentChars`).
         */
        String hostText(HostValue value, boolean sent) {
            // PIC N: a bind variable, a national text, as the precompiler refuses it where no bind takes it (`host_text`).
            if (value.isItem() && m.kind(value.item).isNational()) {
                Place p = value.item;
                byte[] text = CobolDescription.charactersOfNational(m.bytes(p));
                if (text == null) {
                    throw wrong(m.name(p) + " has no national characters");
                }
                nationalCharset(isAscii(text), m.name(p));
                // "If a string consists only of double-byte spaces", one is sent (Pro*COBOL Programmer's Guide 10.2, 4-30).
                String shown = trimSpaces(lossy(text));
                return shown.isEmpty() && isOracle() && text.length > 0 ? " " : shown;
            }
            if (value.isItem()) {
                // A bind of PICX=CHARF keeps the trailing blanks, VARCHAR2 strips them (PICX, 4-23, 14-25; `host_sent`).
                byte[] bytes = sent && keepsBlanks ? m.bytes(value.item) : withoutBlanks(m.bytes(value.item));
                return sent ? sentChars(bytes, m.name(value.item)) : chars(bytes, m.name(value.item));
            }
            BigDecimal n = number(value.length);
            int size = m.size(value.text);
            BigInteger k = CobolDescription.toInteger(n);
            if (k == null || k.signum() < 0 || k.compareTo(BigInteger.valueOf(size)) > 0) {
                throw wrong("the length of " + m.name(value.text) + " is not from 0 to " + size);
            }
            // Only the characters as far as its length goes are read, and checked.
            byte[] part = m.bytesPart(value.text, 0, k.intValue());
            return sent ? sentChars(part, m.name(value.text)) : chars(part, m.name(value.text));
        }

        /** `Executing::dynamic_text` */
        String dynamicText(SqlText from) {
            if (from.literal != null) {
                return from.literal;
            }
            return trimEnd(partialText(from.host.value));
        }

        /** `Executing::partial_text`: as host_text, with PART for each part which is not known. */
        String partialText(HostValue value) {
            return partialText(value, null);
        }

        /** As `partialText`; with `codes` as the text of a statement (`statementChars`). */
        String partialText(HostValue value, Codes codes) {
            byte[] bytes;
            List<int[]> unknown;
            Integer n = null;
            if (value.isItem()) {
                m.checkUsed(value.item);
                bytes = m.rawBytes(value.item);
                unknown = m.unknownRanges(value.item);
            } else {
                BigDecimal length = number(value.length);
                m.checkUsed(value.text);
                bytes = m.rawBytes(value.text);
                unknown = m.unknownRanges(value.text);
                BigInteger k = CobolDescription.toInteger(length);
                if (k == null || k.signum() < 0 || k.compareTo(BigInteger.valueOf(bytes.length)) > 0) {
                    throw wrong("the length of " + m.name(value.text) + " is not from 0 to " + bytes.length);
                }
                n = k.intValue();
            }
            byte[] used = Arrays.copyOfRange(bytes, 0, n == null ? bytes.length : n);
            String name = m.name(value.place());
            StringBuilder out = new StringBuilder();
            int at = 0;
            for (int[] r : unknown) {
                if (r[0] >= used.length) {
                    continue;
                }
                if (r[0] > at) {
                    out.append(codes == null ? chars(Arrays.copyOfRange(used, at, r[0]), name) : statementChars(Arrays.copyOfRange(used, at, r[0]), name, codes));
                }
                out.append('\uFFFC');
                at = Math.min(r[1], used.length);
            }
            if (at < used.length) {
                out.append(codes == null ? chars(Arrays.copyOfRange(used, at, used.length), name) : statementChars(Arrays.copyOfRange(used, at, used.length), name, codes));
            }
            String text = out.toString();
            return n != null ? text : trimSpaces(text);
        }

        /** `Executing::not_known`: after a statement of which only part of the text is known. */
        void notKnown(Sql s, String text) {
            if (s.action.is("Open") || s.action.is("Describe") || s.describes != null || s.describesAnsi != null || s.describesOracle != null || s.usingOracle != null || s.intoOracle != null) {
                throw wrong("not supported: " + shortly(s.text) + ", as only part of the text of the statement is known: " + withoutPassword(text));
            }
            String why = "an SQL statement of which only part of the text is known: " + shortly(s.text);
            SqlArea area = program.area;
            for (Place p : Arrays.asList(area.code, area.state, area.count, area.total, area.offset, area.warnings, area.messageLength, area.message)) {
                if (p != null) {
                    m.notKnown(p, why);
                }
            }
            // SQLERRD(1), (2), (4) and (6) of Pro*COBOL: 0 where USQ057 is accepted, as in `tell`.
            if (program.uses.reserved) {
                for (Place p : area.reserved) {
                    setPlace(p, whole(0));
                }
            }
            for (Host h0 : s.into) {
                long count = h0.occurs == null ? 1 : h0.occurs;
                for (long n = 1; n <= count; n++) {
                    Host h = h0.occurs != null ? h0.occurrence(n) : h0;
                    if (h.value.isItem()) {
                        m.notKnown(h.value.item, why);
                    } else {
                        m.notKnown(h.value.length, why);
                        m.notKnown(h.value.text, why);
                    }
                    if (h.indicator != null) {
                        m.notKnown(h.indicator, why);
                    }
                }
            }
            session.outcome = null;
            session.unknown = why;
        }

        /** `Executing::describe`: what DESCRIBE puts into an SQLDA of Db2. */
        void describe(Descriptor d, List<CobolDescription.Column> columns) {
            BigInteger r = CobolDescription.toInteger(number(d.room));
            long room = r == null ? -1 : r.longValue();
            if (room < 0) {
                throw wrong("SQLN is " + room + ", but it has to tell how many SQLVAR there are");
            }
            setPlace(d.id, CobolDescription.Value.text("SQLDA"));
            setPlace(d.length, whole(room * 44 + 16));
            setPlace(d.count, whole(columns.size()));
            if (columns.size() > room) {
                return;
            }
            for (int i = 0; i < columns.size(); i++) {
                CobolDescription.Column c = columns.get(i);
                long n = i + 1;
                setPlace(d.kind.occurrence(n), whole(c.kind));
                // DECIMAL of an answer has its `length` as [precision, scale], that is precision * 256 + scale: "the first byte
                // contains the precision, and the second the scale" (HRDBRHESQL18; SQLLEN in the SQL Reference of Db2 for z/OS),
                // whatever the order of the bytes of SQLLEN, BINARY or COMP-5.
                if ((c.kind & ~1L) == 484) {
                    Place size = d.size.occurrence(n);
                    if (m.size(size) != 2) {
                        throw wrong("SQLLEN has " + m.size(size) + " bytes, but DESCRIBE puts the precision and the scale of " + c.name + " into its first two");
                    }
                    m.write(size, new byte[] {(byte) (c.length >> 8), (byte) (c.length & 0xFF)});
                } else {
                    setPlace(d.size.occurrence(n), whole(c.length));
                }
                HostValue name = d.name.occurrence(n);
                int space = m.size(name.text);
                String cut = prefixBytes(c.name, space);
                setPlace(name.length, whole(utf8Length(cut)));
                setPlace(name.text, CobolDescription.Value.text(cut));
                if (c.ccsid != null) {
                    if (d.codes == null) {
                        throw wrong("the SQLDA has no SQLDATA, where DESCRIBE puts the CCSID of " + c.name);
                    }
                    Place codes = d.codes.occurrence(n);
                    int size = m.size(codes);
                    if (size != 4) {
                        throw wrong("SQLDATA has " + size + " bytes, but DESCRIBE puts 4 there");
                    }
                    m.write(codes, new byte[] {0, 0, (byte) (c.ccsid >> 8), (byte) (int) c.ccsid});
                }
            }
        }

        // -- the SQLDA of Oracle dynamic SQL Method 4 ----------------------------------------------------------

        /** `Executing::sqlda_value`: a number of the SQLDA of Oracle dynamic SQL Method 4, as an integer. */
        BigInteger sqldaValue(Place p) {
            BigInteger n = CobolDescription.toInteger(number(p));
            if (n == null) {
                throw wrong(m.name(p) + " is not an integer");
            }
            return n;
        }

        /** `Executing::sqlda_number`: the same, as the long which users of it want. */
        long sqldaNumber(Place p) {
            BigInteger n = sqldaValue(p);
            if (n.compareTo(BigInteger.valueOf(Long.MIN_VALUE)) < 0 || n.compareTo(BigInteger.valueOf(Long.MAX_VALUE)) > 0) {
                throw wrong(m.name(p) + " is too large");
            }
            return n.longValue();
        }

        /** `Executing::sqlda_room`: SQLDNUM, which has to be from 0 to the occurrences of the table of the SQLDA (Pro*COBOL Programmer's Guide 11-5). */
        long sqldaRoom(OracleSqlda d) {
            long room = sqldaNumber(d.room);
            if (room < 0 || room > d.dimension) {
                throw wrong("SQLDNUM is " + room + ", but it has to be from 0 to " + d.dimension + ", the number of occurrences of the table of the SQLDA (Pro*COBOL Programmer's Guide 11-5)");
            }
            return room;
        }

        /** `Executing::sqlda_put_name`: the name of the `j`th item into the buffer whose address is in `address`, which has `max` bytes, and its length (11-6, 11-9, 11-10). */
        void sqldaPutName(Place address, Place max, Place length, long j, String name, String what) {
            long most = sqldaNumber(max.occurrence(j));
            long addr = sqldaNumber(address.occurrence(j));
            if (most < 0) {
                throw wrong(what + ": the length of its buffer is " + most);
            }
            // In the character set of NLS_LANG, as the text of host variables (4-33).
            byte[] bytes0 = hostBytes(name, what);
            if (bytes0.length > most) {
                throw wrong(refusedAt("USQ030", "not supported: " + what + " is " + bytes0.length + " bytes, but its buffer has " + most + ": the manual does not tell what DESCRIBE puts there when the name is longer (Pro*COBOL Programmer's Guide 11-9)"));
            }
            if (addr == 0) {
                throw wrong(what + ": the address of its buffer is 0, and CALL \"SQLADR\" has not set it (Pro*COBOL Programmer's Guide 11-10)");
            }
            Place p = m.atNumberAddress(addr, (int) most, textKind(), what);
            m.writePart(p, 0, bytes0);
            setPlace(length.occurrence(j), whole(bytes0.length));
        }

        /** `Executing::method4_format`: the precision and scale of the conversion format string of item `j` of the SQLDA `d` of Method 4, "PP.+SS or PP.-SS", if SELDFMTL(j) or BNDDFMTL(j) is not zero (11-7, 11-8). Null if none. */
        int[] method4Format(OracleSqlda d, long j, String prefix, int code) {
            if (code != 7) {
                return null;
            }
            long n = sqldaNumber(d.fmtLen.occurrence(j));
            if (n == 0) {
                return null;
            }
            String what = "the conversion format of " + prefix + "DFMT(" + j + ")";
            long at = sqldaNumber(d.fmt.occurrence(j));
            if (at <= 0) {
                throw wrong(what + " has no address: CALL \"SQLADR\" has to set it (Pro*COBOL Programmer's Guide 11-7)");
            }
            if (n > Integer.MAX_VALUE) {
                throw wrong(prefix + "DFMTL(" + j + ") is " + n);
            }
            Place p = m.atNumberAddress(at, (int) n, textKind(), what);
            String text = lossy(m.bytes(p)).trim();
            int dot = text.indexOf('.');
            int[] parsed = null;
            if (dot > 0 && dot + 1 < text.length()) {
                char sign = text.charAt(dot + 1);
                if (sign == '+' || sign == '-') {
                    try {
                        long pres = Long.parseLong(text.substring(0, dot));
                        long sc = Long.parseLong(text.substring(dot + 2));
                        if (pres >= 0 && pres <= 0xFFFFFFFFL && sc >= Integer.MIN_VALUE && sc <= Integer.MAX_VALUE && !(sign == '-' && sc == Integer.MIN_VALUE)) {
                            parsed = new int[] {(int) pres, (int) (sign == '-' ? -sc : sc)};
                        }
                    } catch (NumberFormatException e) {
                        parsed = null;
                    }
                }
            }
            if (parsed == null) {
                throw wrong(what + " is " + debug(text) + ", which is not PP.+SS or PP.-SS (Pro*COBOL Programmer's Guide 11-7)");
            }
            return parsed;
        }

        /** `method4_type` of sql.rs: the external datatype of a buffer of Oracle dynamic SQL Method 4, with the kind of its `len` bytes (Table 11-2 on 11-12). */
        static CobolDescription.Pair<External, CobolDescription.Kind> method4Type(int code, int len, String field, int[] format, boolean isLittle, boolean binaryFloats) {
            switch (code) {
                case 7 -> {
                    if (format == null) {
                        throw wrong("not supported: the external datatype 7 (DECIMAL) in " + field + " without a conversion format string, which gives its precision and scale (Pro*COBOL Programmer's Guide 11-7, 11-8)");
                    }
                    int precision = format[0];
                    int scale = format[1];
                    if (scale < 0 || scale > precision || precision < 1 || precision > 38) {
                        throw wrong(String.format(Locale.ROOT, "not supported: the format %02d.%+03d of %s, which is no PIC S9(n)V9(m) COMP-3 (Pro*COBOL Programmer's Guide 11-7, 11-12)", precision, scale, field));
                    }
                    if (len != precision / 2 + 1) {
                        throw wrong(field + ": a packed decimal of " + precision + " digits has " + (precision / 2 + 1) + " bytes, not " + len);
                    }
                    External e = new External();
                    e.kind = ExternalType.DECIMAL;
                    e.precision = (long) precision;
                    e.scale = (long) scale;
                    CobolDescription.Kind k = new CobolDescription.Kind(CobolDescription.Kind.Is.NUMBER,
                            new CobolDescription.NumberKind("Packed", null, false, precision, scale, true, "Ascii"), null, false);
                    return new CobolDescription.Pair<>(e, k);
                }
                case 2 -> {
                    return textExternal(ExternalType.NUMBER, isLittle);
                }
                case 6 -> {
                    return textExternal(ExternalType.VARNUM, isLittle);
                }
                case 9 -> {
                    return textExternal(ExternalType.VARCHAR, isLittle);
                }
                case 11 -> {
                    return textExternal(ExternalType.ROWID, isLittle);
                }
                case 12 -> {
                    return textExternal(ExternalType.DATE, isLittle);
                }
                case 15 -> {
                    return textExternal(ExternalType.VARRAW, isLittle);
                }
                case 23 -> {
                    return textExternal(ExternalType.RAW, isLittle);
                }
                case 24 -> {
                    return textExternal(ExternalType.LONG_RAW, isLittle);
                }
                case 94 -> {
                    return textExternal(ExternalType.LONG_VARCHAR, isLittle);
                }
                case 95 -> {
                    return textExternal(ExternalType.LONG_VARRAW, isLittle);
                }
                case 4 -> {
                    String floating;
                    if (len == 4) {
                        floating = binaryFloats ? "Short" : "HexadecimalShort";
                    } else if (len == 8) {
                        floating = binaryFloats ? "Long" : "HexadecimalLong";
                    } else {
                        throw wrong("not supported: " + field + " is " + len + " for the external datatype 4 (FLOAT), which is COMP-1 or COMP-2: 4 or 8 bytes (Pro*COBOL Programmer's Guide 11-12)");
                    }
                    External e = new External();
                    e.kind = ExternalType.FLOAT;
                    return new CobolDescription.Pair<>(e, new CobolDescription.Kind(CobolDescription.Kind.Is.FLOATING, null, floating, false));
                }
                case 5, 97 -> throw wrong("not supported: the external datatype " + code + " in " + field + ", which is \"for use in an EXEC SQL VAR statement only\" (Pro*COBOL Programmer's Guide, Table 11-2 on 11-12)");
                case 68 -> throw wrong("not supported: the external datatype 68 (UNSIGNED) in " + field + ", which Table 11-2 on 11-12 has as \"not supported\"");
                case 91 -> throw wrong("not supported: the external datatype 91 (DISPLAY) in " + field + ": its scale is not in the SQLDA of Method 4, whose conversion format strings are only for packed decimals (Pro*COBOL Programmer's Guide 11-7, 11-12)");
                default -> throw wrong("not supported: the external datatype " + code + " in " + field + " (Pro*COBOL Programmer's Guide, Table 11-2 on 11-12)");
            }
        }

        private static CobolDescription.Pair<External, CobolDescription.Kind> textExternal(ExternalType kind, boolean isLittle) {
            External e = new External();
            e.kind = kind;
            e.littlePrefix = isLittle;
            return new CobolDescription.Pair<>(e, textKind());
        }

        /** `oracle_binds` of sql.rs: the placeholders of a dynamic SQL statement for Oracle dynamic SQL Method 4, with the name of their indicator if any (Pro*COBOL Programmer's Guide 11-9); and whether it has RETURNING ... INTO, which Method 4 does not support (11-1). */
        static CobolDescription.Pair<List<CobolDescription.Pair<String, String>>, Boolean> oracleBinds(String text) {
            char[] b = text.toCharArray();
            // The characters which `quoteEnd` looks at are ASCII, so that chars do as code points.
            int[] units = text.chars().toArray();
            List<CobolDatabase.RowPattern> patterns = CobolDatabase.rowPatterns(units);
            List<CobolDescription.Pair<String, String>> inputs = new ArrayList<>();
            boolean strange = false;
            boolean returning = false;
            int depth = 0;
            int i = 0;
            while (i < b.length) {
                char c = b[i];
                if (c == '\'' || c == '"') {
                    i = CobolDatabase.quoteEnd(units, i);
                } else if (c == '-' && i + 1 < b.length && b[i + 1] == '-') {
                    while (i < b.length && b[i] != '\n') {
                        i++;
                    }
                } else if (c == '/' && i + 1 < b.length && b[i + 1] == '*') {
                    i += 2;
                    while (i + 1 < b.length && !(b[i] == '*' && b[i + 1] == '/')) {
                        i++;
                    }
                    i += 2;
                } else if (c == '(') {
                    depth++;
                    i++;
                } else if (c == ')') {
                    depth = Math.max(0, depth - 1);
                    i++;
                } else if (c == ':' && i + 1 < b.length && oracleIsNameStart(b[i + 1])) {
                    CobolDescription.Pair<String, Integer> n = oracleNameFrom(b, i + 1);
                    String name = n.first;
                    int end = n.second;
                    if (returning) {
                        strange = true;
                    } else {
                        // An indicator right after the name, without a space, is not another placeholder.
                        String indicator = null;
                        if (end < b.length && b[end] == ':' && end + 1 < b.length && oracleIsNameStart(b[end + 1])) {
                            CobolDescription.Pair<String, Integer> ind = oracleNameFrom(b, end + 1);
                            indicator = ind.first;
                            end = ind.second;
                        }
                        inputs.add(new CobolDescription.Pair<>(name, indicator));
                    }
                    i = end;
                } else if (c == '?' && CobolDatabase.inPattern(patterns, i)) {
                    i++;
                } else if (c == '?') {
                    if (returning) {
                        strange = true;
                    } else {
                        inputs.add(new CobolDescription.Pair<>("?", null));
                    }
                    i++;
                } else if (c < 128 && (Character.isLetter(c) || c == '_')) {
                    int end = i;
                    while (end < b.length && b[end] < 128 && (Character.isLetterOrDigit(b[end]) || b[end] == '_')) {
                        end++;
                    }
                    String word = new String(b, i, end - i).toUpperCase(Locale.ROOT);
                    if (depth == 0 && (word.equals("RETURNING") || word.equals("RETURN"))) {
                        returning = true;
                    }
                    i = end;
                } else {
                    i++;
                }
            }
            return new CobolDescription.Pair<>(inputs, strange);
        }

        private static boolean oracleIsNameStart(char c) {
            return c < 128 && (Character.isLetter(c) || c == '_' || c == '$' || c == '#');
        }

        private static boolean oracleIsWord(char c) {
            return c < 128 && (Character.isLetterOrDigit(c) || c == '_' || c == '$' || c == '#' || c == '-');
        }

        private static CobolDescription.Pair<String, Integer> oracleNameFrom(char[] b, int from) {
            int end = from;
            while (end < b.length && oracleIsWord(b[end])) {
                end++;
            }
            String name = new String(b, from, end - from);
            int len = name.length();
            while (len > 0 && name.charAt(len - 1) == '-') {
                len--;
            }
            return new CobolDescription.Pair<>(name.substring(0, len), end);
        }

        /** `Executing::oracle_describe`: what DESCRIBE puts into the SQLDA of Oracle dynamic SQL Method 4 (Pro*COBOL Programmer's Guide 11-4 to 11-10, 11-19 to 11-27). */
        void oracleDescribe(Sql s, String text, List<CobolDescription.Column> columns) {
            OracleSqlda d = s.describesOracle;
            long room = sqldaRoom(d);
            if (s.describesOracleIsBind) {
                CobolDescription.Pair<List<CobolDescription.Pair<String, String>>, Boolean> b = oracleBinds(text);
                List<CobolDescription.Pair<String, String>> names = b.first;
                if (b.second) {
                    throw wrong("not supported: DESCRIBE BIND VARIABLES FOR " + shortly(text) + ": Oracle dynamic SQL Method 4 does not support DML RETURNING (Pro*COBOL Programmer's Guide 11-1)");
                }
                long found = names.size();
                setPlace(d.found, whole(found > room ? -found : found));
                for (int i = 0; i < names.size() && i < room; i++) {
                    long j = i + 1;
                    CobolDescription.Pair<String, String> name = names.get(i);
                    sqldaPutName(d.name, d.nameMax, d.nameLen, j, name.first, "the name of a bind variable");
                    // "DESCRIBE BIND VARIABLES sets the table of datatype codes to zeros" (11-11).
                    setPlace(d.kind.occurrence(j), whole(0));
                    if (d.indicatorName != null && d.indicatorNameMax != null && d.indicatorNameLen != null) {
                        if (name.second != null) {
                            sqldaPutName(d.indicatorName, d.indicatorNameMax, d.indicatorNameLen, j, name.second, "the name of an indicator variable");
                        } else {
                            setPlace(d.indicatorNameLen.occurrence(j), whole(0));
                        }
                    }
                }
                // After the variables found, as far as SQLDNUM: the type and the lengths of the names are 0 (11-11, Figure 11-5 on 11-23).
                for (long j = found + 1; j <= room; j++) {
                    setPlace(d.kind.occurrence(j), whole(0));
                    setPlace(d.nameLen.occurrence(j), whole(0));
                    if (d.indicatorNameLen != null) {
                        setPlace(d.indicatorNameLen.occurrence(j), whole(0));
                    }
                }
                return;
            }
            if (columns == null) {
                throw wrong("the description of the input needs an answer with `columns` for " + shortly(s.text));
            }
            int found = columns.size();
            setPlace(d.found, whole(found > room ? -found : found));
            for (int i = 0; i < columns.size() && i < room; i++) {
                long j = i + 1;
                CobolDescription.Column c = columns.get(i);
                CobolDescription.OracleColumn o = c.oracle;
                if (o == null) {
                    throw wrong("the description of the input needs `oracle-type` and `oracle-length` for the column " + c.name + " of " + shortly(s.text)
                            + ", which DESCRIBE SELECT LIST puts into the SQLDA (Pro*COBOL Programmer's Guide 11-11, Table 11-1)");
                }
                if (o.nullable == null) {
                    throw wrong("the description of the input needs `nullable` for the column " + c.name + " of " + shortly(s.text)
                            + ", which DESCRIBE SELECT LIST puts in the high bit of SELDVTYP (Pro*COBOL Programmer's Guide 11-15)");
                }
                sqldaPutName(d.name, d.nameMax, d.nameLen, j, c.name, "the name of a select-list item");
                int code = o.kind & 0x7FFF;
                int typed = o.nullable != 0 ? code | 0x8000 : code;
                setPlace(d.kind.occurrence(j), whole((short) typed));
                long length;
                if (o.kind == 2) {
                    if (o.precision == null || o.scale == null) {
                        throw wrong("the description of the input needs `precision` and `scale` for the NUMBER column " + c.name + " of " + shortly(s.text)
                                + ", which DESCRIBE SELECT LIST puts into SELDVLN for SQLPRC (Pro*COBOL Programmer's Guide 11-7, 11-14)");
                    }
                    length = ((o.precision & 0xFF) << 8) | (o.scale & 0xFF);
                } else {
                    length = o.length;
                }
                setPlace(d.vlen.occurrence(j), whole(length));
            }
        }

        /** `Executing::oracle_values`: the bind values which the SQLDA `d` addresses, for OPEN or EXECUTE of the prepared statement `text` (Pro*COBOL Programmer's Guide 11-6, 11-7, 11-11 to 11-13). */
        List<CobolDescription.Pair<String, String>> oracleValues(Sql s, String text, Long rows) {
            OracleSqlda d = s.usingOracle;
            long room = sqldaRoom(d);
            CobolDescription.Pair<List<CobolDescription.Pair<String, String>>, Boolean> b = oracleBinds(text);
            List<CobolDescription.Pair<String, String>> names = b.first;
            if (b.second) {
                throw wrong("not supported: " + shortly(text) + " has RETURNING ... INTO: Oracle dynamic SQL Method 4 does not support DML RETURNING (Pro*COBOL Programmer's Guide 11-1)");
            }
            if (names.size() != room) {
                throw wrong(refusedAt("USQ031", "not supported: " + shortly(text) + " has " + names.size() + " bind variables, but SQLDNUM is " + room
                        + ": the manual does not tell what happens then (Pro*COBOL Programmer's Guide 11-5, 11-6)"));
            }
            long elements = rows == null ? 1 : rows;
            List<CobolDescription.Pair<String, String>> out = new ArrayList<>();
            for (long j = 1; j <= room; j++) {
                String name = names.get((int) (j - 1)).first;
                int code = (int) (sqldaValue(d.kind.occurrence(j)).longValue() & 0x7FFF);
                long len = sqldaNumber(d.vlen.occurrence(j));
                if (len < 0) {
                    throw wrong("BNDDVLN(" + j + ") is " + len);
                }
                long addr = sqldaNumber(d.value.occurrence(j));
                long indAddr = sqldaNumber(d.indicator.occurrence(j));
                for (long n = 1; n <= elements; n++) {
                    String shown = rows != null ? ":" + name + "(" + n + ")" : ":" + name;
                    long at = addr + (n - 1) * len;
                    long indAt = indAddr == 0 ? 0 : indAddr + (n - 1) * METHOD_4_INDICATOR;
                    boolean isNull = false;
                    if (indAt != 0) {
                        Place p = m.atNumberAddress(indAt, METHOD_4_INDICATOR, machineBinary(4, d.isLittle), "the indicator of a bind variable");
                        isNull = sqldaValue(p).compareTo(BigInteger.valueOf(-1)) == 0;
                    }
                    String value;
                    if (isNull) {
                        value = null;
                    } else {
                        String what = "the data buffer of the bind variable " + name;
                        if (at <= 0) {
                            throw wrong(what + " has no address in BNDDV(" + j + "): CALL \"SQLADR\" has to set it (Pro*COBOL Programmer's Guide 11-6)");
                        }
                        value = switch (code) {
                            // The external datatypes which are characters: VARCHAR2 (1), LONG (8) and CHARF (96) (Table 11-2 on 11-12):
                            // VARCHAR2 strips the trailing blanks, LONG and CHARF keep them (4-23), as with EXEC SQL VAR (`oracle_values`).
                            case 1, 8, 96 -> {
                                Place p = m.atNumberAddress(at, (int) len, textKind(), what);
                                byte[] data = m.bytes(p);
                                yield sentChars(code == 1 ? withoutBlanks(data) : data, m.name(p));
                            }
                            case 3 -> {
                                int size = (int) len;
                                int digits;
                                switch (size) {
                                    case 2 -> digits = 4;
                                    case 4 -> digits = 9;
                                    case 8 -> digits = 18;
                                    default -> throw wrong("not supported: BNDDVLN(" + j + ") is " + len + " for the external datatype 3 (INTEGER), which has to be the size of PIC S9(n) COMP: 2, 4 or 8 bytes (Pro*COBOL Programmer's Guide 11-12)");
                                }
                                Place p = m.atNumberAddress(at, size, machineBinary(digits, d.isLittle), what);
                                yield CobolDescription.written(number(p));
                            }
                            default -> {
                                CobolDescription.Pair<External, CobolDescription.Kind> t = method4Type(code, (int) len, "BNDDVTYP(" + j + ")", method4Format(d, j, "BND", code), d.isLittle, d.binaryFloats);
                                Place p = m.atNumberAddress(at, (int) len, t.second, what);
                                Host h = new Host();
                                h.name = name;
                                h.value = new HostValue(p, null, null);
                                h.external = t.first;
                                String v = descriptorValue(h);
                                yield v == null ? "" : v;
                            }
                        };
                    }
                    out.add(new CobolDescription.Pair<>(shown, value));
                }
            }
            return out;
        }

        /** `Executing::oracle_put_row`: puts a row into the buffers which the SQLDA `d` of Oracle dynamic SQL Method 4 addresses, for FETCH (Pro*COBOL Programmer's Guide 11-6 to 11-9, 11-27, 11-28). `isCheck`: only refuses, see `putRow`. */
        boolean oraclePutRow(Sql s, Long occurrence, List<CobolDescription.Cell> row, boolean isCheck) {
            OracleSqlda d = s.intoOracle;
            long room = sqldaRoom(d);
            if (row.size() != room) {
                throw wrong("a row of " + giver() + " has " + row.size() + " values, but SQLDNUM is " + room + ": " + shortly(s.text));
            }
            long nRow = occurrence == null ? 1 : occurrence;
            for (long j = 1; j <= room; j++) {
                CobolDescription.Cell cell = row.get((int) (j - 1));
                String what = "select-list item " + j;
                int bits = sqldaValue(d.kind.occurrence(j)).intValue() & 0xFFFF;
                if ((bits & 0x8000) != 0) {
                    throw wrong("not supported: SELDVTYP(" + j + ") has the high-order bit of the NULL status set, which SQLNUL has to clear before a FETCH (Pro*COBOL Programmer's Guide 11-8, 11-15)");
                }
                int code = bits & 0x7FFF;
                long len = sqldaNumber(d.vlen.occurrence(j));
                if (len < 0) {
                    throw wrong("SELDVLN(" + j + ") is " + len);
                }
                long addr = sqldaNumber(d.value.occurrence(j));
                long indAddr = sqldaNumber(d.indicator.occurrence(j));
                long at = addr + (nRow - 1) * len;
                long indAt = indAddr == 0 ? 0 : indAddr + (nRow - 1) * METHOD_4_INDICATOR;
                BigInteger truncated = null;
                if (cell.is == CobolDescription.Cell.Is.VALUE) {
                    CobolDescription.Value value = cell.value;
                    String given = isCheck ? shownNumber(value) : null;
                    if (at <= 0) {
                        throw wrong(what + " has no address in SELDV(" + j + "): CALL \"SQLADR\" has to set it (Pro*COBOL Programmer's Guide 11-6)");
                    }
                    // `oracle_put_row`: the others have their kind from `method4Type`.
                    if (code == 1 || code == 8 || code == 96) {
                        value = numberFor(what, textKind(), null, value);
                    } else if (code == 3) {
                        value = numberFor(what, machineBinary(18, d.isLittle), null, value);
                    }
                    switch (code) {
                        // The external datatypes which are characters: VARCHAR2 (1), LONG (8) and CHARF (96). "Oracle, using the lengths stored
                        // in SELDVLN, left-justifies CHAR or VARCHAR2 data, and right-justifies NUMBER data" (11-28).
                        case 1, 8, 96 -> {
                            int size = (int) len;
                            byte[] tail;
                            int length;
                            boolean right;
                            if (value.isChars()) {
                                // A text of the database as its bytes, cut before a character (4-19).
                                tail = Arrays.copyOf(value.chars, fitting(value.chars, size));
                                length = value.chars.length;
                                right = false;
                            } else if (value.isText() || value.isNumber()) {
                                String text = value.isText() ? value.text : CobolDescription.written(value.number);
                                right = value.isNumber();
                                if (value.isText()) {
                                    fetchedText(value, what);
                                } else if (text.length() > size) {
                                    // A number is not cut: it is written shorter, as for a host variable of characters (4-8).
                                    try {
                                        text = numberAsCharacters(value.number, size);
                                    } catch (CobolDescription.Why why) {
                                        throw wrong("not supported: the number " + text + " for " + what + ", whose buffer has room for " + size + " characters (SELDVLN(" + j + ")), as " + why.getMessage()
                                                + " (Pro*COBOL Programmer's Guide 12.2, 4-8, which only shows 123456789 as 1.2E08 in 6): " + shortly(s.text));
                                    }
                                }
                                // In the character set of the client.
                                CobolDescription.Pair<String, Integer> cut = cutText(text, size, what);
                                tail = hostBytes(cut.first, what);
                                length = cut.second;
                            } else {
                                throw wrong("not supported: bytes for " + what + ", which is of the external datatype " + code + " (Pro*COBOL Programmer's Guide 11-12)");
                            }
                            // Cut as a column into any host variable is: with SQLWARN1 and SQLSTATE 01004 (8-8, 8-9), and with the same
                            // refusals where there is no indicator, here no address in SELDI (4-20, 5-5; 7-4).
                            if (length > size) {
                                if (s.oracle != null) {
                                    String shown = value.isChars() ? shown(value.chars) : value.text;
                                    cutRefused(s, "the buffer of " + what + " (SELDV(" + j + "), SELDI(" + j + "))", indAt != 0, s.oracle, shown, size, "bytes", occurrence != null, false);
                                }
                                truncated = BigInteger.valueOf(length);
                                this.truncated |= !isCheck;
                            }
                            byte[] bytes = new byte[size];
                            Arrays.fill(bytes, (byte) ' ');
                            if (right) {
                                System.arraycopy(tail, 0, bytes, size - tail.length, tail.length);
                            } else {
                                System.arraycopy(tail, 0, bytes, 0, tail.length);
                            }
                            Place p = m.atNumberAddress(at, size, textKind(), what);
                            if (!isCheck) {
                                m.write(p, bytes);
                            }
                        }
                        case 3 -> {
                            int size = (int) len;
                            int digits;
                            switch (size) {
                                case 2 -> digits = 4;
                                case 4 -> digits = 9;
                                case 8 -> digits = 18;
                                default -> throw wrong("not supported: SELDVLN(" + j + ") is " + len + " for the external datatype 3 (INTEGER), which has to be the size of PIC S9(n) COMP: 2, 4 or 8 bytes (Pro*COBOL Programmer's Guide 11-12)");
                            }
                            Place p = m.atNumberAddress(at, size, machineBinary(digits, d.isLittle), what);
                            giveAs(what, p, value, false, given);
                        }
                        default -> {
                            CobolDescription.Pair<External, CobolDescription.Kind> t = method4Type(code, (int) len, "SELDVTYP(" + j + ")", method4Format(d, j, "SEL", code), d.isLittle, d.binaryFloats);
                            Place p = m.atNumberAddress(at, (int) len, t.second, what);
                            setExternalHost(what, p, t.first, value, given);
                            if (isCheck && t.first.kind == ExternalType.DECIMAL && t.first.scale != null) {
                                decimalOfSqlda(s, what, value, (int) (long) t.first.scale, given);
                            }
                        }
                    }
                }
                if (indAt != 0) {
                    // A VARCHAR2 is filled with blanks (`nullInto`).
                    if (cell.is == CobolDescription.Cell.Is.NULL && code == 1 && !isCheck && at != 0) {
                        byte[] blanks = new byte[(int) len];
                        Arrays.fill(blanks, (byte) ' ');
                        m.write(m.atNumberAddress(at, (int) len, textKind(), what), blanks);
                    }
                    // Inferred from 5-3: the length, in bytes for these buffers, and -2 above 32767; 11-8 has only "a positive integer".
                    long v = cell.is == CobolDescription.Cell.Is.NULL ? -1 : truncated == null ? 0 : indicatedLength(truncated.longValue());
                    Place p = m.atNumberAddress(indAt, METHOD_4_INDICATOR, machineBinary(4, d.isLittle), "the indicator of " + what);
                    if (!isCheck) {
                        setPlace(p, whole(v));
                    }
                } else if (cell.is == CobolDescription.Cell.Is.NULL) {
                    return false;
                }
            }
            return true;
        }

        /**
         * `Executing::decimal_of_sqlda`: the point USQ128, a number for the item `what` of an SQLDA of Method 4 which is DECIMAL (7) and whose
         * format has a smaller `scale` than the number: rounded there (Pro*COBOL Programmer's Guide 10.2, 11-14, 11-7) or cut (4-5).
         */
        private void decimalOfSqlda(Sql s, String what, CobolDescription.Value value, int scale, String given) {
            BigDecimal n = value.isLong() ? value.longNumber : value.isNumber() ? value.number : null;
            if (n == null || n.stripTrailingZeros().scale() <= scale) {
                return;
            }
            String place = "not supported: the number " + given + " for " + what + ", a DECIMAL whose format has " + scale + " decimals: the Pro*COBOL Programmer's Guide 10.2 "
                    + "says that the scale tells where a number is rounded (11-14, 11-7), but also that a DECIMAL is truncated (4-5), and no page "
                    + "tells which of them holds here; round it in the query, as ROUND(X, " + scale + "): " + shortly(s.text);
            Unspecified.Decision d = decide("USQ128");
            if (d == null || !d.accepted) {
                throw wrong(refusedAt("USQ128", place));
            }
            noted(d);
        }

        /** `changes_rows`: whether a statement with INTO is an INSERT, UPDATE or DELETE with RETURNING, perhaps after `FOR :n`, and no query. */
        private static boolean changesRows(String text) {
            return Arrays.stream(text.strip().split("\\s+")).limit(3).anyMatch(w -> w.equalsIgnoreCase("INSERT") || w.equalsIgnoreCase("UPDATE") || w.equalsIgnoreCase("DELETE"));
        }

        /** `shown_number`: a number as Oracle gave it, for the messages about it, and nothing for any other value. */
        private static String shownNumber(CobolDescription.Value value) {
            if (value.isLong()) {
                return CobolDescription.written(value.longNumber);
            }
            if (!value.isNumber()) {
                return "";
            }
            String text = CobolDescription.written(value.number);
            return text.contains(".") ? text.replaceAll("\\.?0*$", "") : text;
        }

        /**
         * `Executing::in_sqlda`: the host variables which an SQLDA of Db2 describes for OPEN, EXECUTE or FETCH, at the
         * addresses in SQLDATA and SQLIND ("Field descriptions of an occurrence of a base SQLVAR" in the SQL Reference of
         * Db2 for z/OS). `arrays` is None, First, All or Counted, as `Arrays`.
         */
        List<Host> inSqlda(Descriptor d, String arrays) {
            BigInteger r = CobolDescription.toInteger(number(d.room));
            BigInteger c = CobolDescription.toInteger(number(d.count));
            long room = r == null ? -1 : r.longValue();
            long count = c == null ? -1 : c.longValue();
            if (count < 0 || count > room) {
                throw wrong("SQLD is " + count + ", but it has to be from 0 to SQLN, which is " + room);
            }
            // SQLD has one more, for the number of rows (EXECUTE).
            if (arrays.equals("Counted")) {
                if (count < 1) {
                    throw wrong("SQLD is 0, but with FOR n ROWS the last SQLVAR is for the number of rows");
                }
                int[] f = flag(d, count);
                if (f == null || f[0] != 0x0002) {
                    throw wrong("SQLVAR(" + count + ") is for the number of rows of FOR n ROWS, so its SQLNAME has to have the flag X'0002'");
                }
            }
            long values = arrays.equals("Counted") ? count - 1 : count;
            Place data = d.data[0];
            Place indicators = d.data[1];
            List<Host> out = new ArrayList<>();
            for (long n = 1; n <= values; n++) {
                String name = "SQLVAR(" + n + ")";
                BigInteger t = CobolDescription.toInteger(number(d.kind.occurrence(n)));
                BigInteger l = CobolDescription.toInteger(number(d.size.occurrence(n)));
                long sqltype = t == null ? -1 : t.longValue();
                long length = l == null ? -1 : l.longValue();
                // For DECIMAL "the first byte contains the precision, and the second the scale" (HRDBRHESQL18 of OpenESQL;
                // SQLLEN in the SQL Reference of Db2 for z/OS), whatever the order of the bytes of the number, which differs
                // between BINARY and COMP-5.
                byte[] lengthBytes = m.bytes(d.size.occurrence(n));
                int precision = lengthBytes.length == 2 ? lengthBytes[0] & 0xFF : (int) (length >> 8);
                int scale = lengthBytes.length == 2 ? lengthBytes[1] & 0xFF : (int) (length & 0xFF);
                CobolDescription.Kind kind;
                int size;
                boolean varying = false;
                long code = sqltype & ~1L;
                if (code == 452 && length > 0) {
                    kind = textKind();
                    size = (int) length;
                } else if (code == 448 && length >= 1 && length <= 255 || code == 456 && length > 255) {
                    kind = textKind();
                    size = (int) length;
                    varying = true;
                } else if (code == 500) {
                    kind = wholeBinary(4);
                    size = 2;
                } else if (code == 496) {
                    kind = wholeBinary(9);
                    size = 4;
                } else if (code == 492) {
                    kind = wholeBinary(18);
                    size = 8;
                } else if (code == 484 || code == 504) {
                    if (precision < 1 || precision > 31 || scale > precision) {
                        throw wrong("SQLLEN of " + name + " has the precision " + precision + " and the scale " + scale);
                    }
                    String repr = code == 484 ? "Packed" : "Zoned";
                    String place = code == 484 ? null : "Leading";
                    kind = new CobolDescription.Kind(CobolDescription.Kind.Is.NUMBER, new CobolDescription.NumberKind(repr, place, false, precision, scale, true, "Ascii"), null, false);
                    size = code == 484 ? precision / 2 + 1 : precision + 1;
                } else if (code == 480 && (length == 4 || length == 8)) {
                    String floating = d.binaryFloats ? (length == 4 ? "Short" : "Long") : (length == 4 ? "HexadecimalShort" : "HexadecimalLong");
                    kind = new CobolDescription.Kind(CobolDescription.Kind.Is.FLOATING, null, floating, false);
                    size = (int) length;
                } else if (code == 452 || code == 448 || code == 456 || code == 480) {
                    throw wrong("SQLLEN of " + name + " is " + length);
                } else {
                    throw wrong("not supported: SQLTYPE " + code + " in " + name);
                }
                int[] f = flag(d, n);
                Long elements;
                if (f == null || f[0] == 0x0000) {
                    if (arrays.equals("All")) {
                        throw wrong(name + " is not a host-variable array, which a FETCH of a rowset needs: the flag in its SQLNAME is not X'0001'");
                    }
                    elements = null;
                } else if (f[0] == 0x0001) {
                    if (f[1] < 1) {
                        throw wrong(name + " is a host-variable array of " + f[1] + " elements, but it needs at least 1");
                    }
                    if (arrays.equals("None")) {
                        throw wrong(name + " is a host-variable array, which only a FETCH, or an EXECUTE with FOR n ROWS, can have");
                    }
                    elements = arrays.equals("First") ? null : Long.valueOf(f[1]);
                } else {
                    throw wrong(String.format(Locale.ROOT, "not supported: the flag X'%04X' in the SQLNAME of %s", f[0], name));
                }
                Place pointer = data.occurrence(n);
                HostValue value;
                if (!varying) {
                    value = new HostValue(sqldaPlace(pointer, size, kind, name, elements), null, null);
                } else {
                    Place all = sqldaPlace(pointer, size + 2, textKind(), name, elements);
                    value = new HostValue(null, m.partOf(all, 0, 2, wholeBinary(4)), m.partOf(all, 2, size, textKind()));
                }
                Place indicator = sqltype % 2 == 0 ? null : sqldaPlace(indicators.occurrence(n), 2, wholeBinary(4), "the indicator of " + name, elements);
                Host h = new Host();
                h.name = name;
                h.value = value;
                h.indicator = indicator;
                h.occurs = elements;
                out.add(h);
            }
            return out;
        }

        /** The first element of an SQLVAR, at the address of `pointer`, and those after it. */
        private Place sqldaPlace(Place pointer, int size, CobolDescription.Kind kind, String name, Long elements) {
            if (elements == null) {
                return m.atAddress(pointer, size, kind, name);
            }
            Place all = m.atAddress(pointer, size * (int) (long) elements, textKind(), name);
            return m.table(all, elements, size, kind);
        }

        /** `Executing::flag`: the flag in bytes 5 and 6 of the SQLNAME of SQLVAR `n`, and the number in bytes 7 and 8. */
        int[] flag(Descriptor d, long n) {
            HostValue v = d.name.occurrence(n);
            byte[] bytes = m.bytes(v.text);
            BigInteger length = CobolDescription.toInteger(number(v.length));
            if (length == null || length.intValue() != 8 || length.bitLength() > 31 || bytes.length < 8 || bytes[0] != 0 || bytes[1] != 0) {
                return null;
            }
            return new int[] {(bytes[4] & 0xFF) << 8 | bytes[5] & 0xFF, (short) ((bytes[6] & 0xFF) << 8 | bytes[7] & 0xFF)};
        }

        private static CobolDescription.Kind textKind() {
            return new CobolDescription.Kind(CobolDescription.Kind.Is.TEXT, null, null, false);
        }

        /** `Repr::Native`: a buffer of INTEGER (3) or an indicator of the SQLDA of Method 4, in the order of the bytes of the machine (`OracleSqlda::is_little`). */
        private static CobolDescription.Kind machineBinary(int digits, boolean isLittle) {
            return new CobolDescription.Kind(CobolDescription.Kind.Is.NUMBER, new CobolDescription.NumberKind("Native", null, isLittle, digits, 0, true, "Ascii"), null, false);
        }

        private static CobolDescription.Kind wholeBinary(int digits) {
            return new CobolDescription.Kind(CobolDescription.Kind.Is.NUMBER, new CobolDescription.NumberKind("WholeBinary", null, false, digits, 0, true, "Ascii"), null, false);
        }

        /** `Put::All` of `putRow`. */
        private static final int ALL_PUT = 0;
        /** `Put::Null`: a NULL for a host variable without an indicator, ORA-01405. */
        private static final int NULL_PUT = 1405;
        /** `Put::NoNumber`: `noNumber` says how the statement ends, ORA-03400. */
        private static final int NO_NUMBER = -1;
        /** How a statement ends whose numeric host variable got a text which is no number (`textAsNumber`). */
        private CobolDescription.Ending noNumber;
        /** The decimal character of the session, for the texts of the rows of the statement, once one of them needed it. */
        private String decimalOfRows;

        /**
         * `Executing::put_row`: puts a row into the host variables; `ALL_PUT`, or the error of Oracle where Pro*COBOL stops: `NULL_PUT`, or 1455 or
         * 1457 for a number which its host variable cannot hold (`tooLargeFor`). The host variables before it have their values.
         * `isCheck`: puts nothing, and only refuses what putting the row would refuse, so that a statement does so for all its rows before a
         * host variable gets anything. For another database than Oracle that is a NUMBER which only Oracle has.
         */
        int putRow(Sql s, Long occurrence, List<CobolDescription.Cell> row, boolean isCheck) {
            if (s.oracle != null && row.size() < s.into.size()) {
                String from = session.database != null ? "the query" : "a row in the description of the input";
                throw wrong(refusedAt("USQ116", "not supported: " + from + " has " + row.size() + " columns, but there are " + s.into.size()
                        + " host variables: the Pro*COBOL Programmer's Guide 10.2 says that the lesser number of items is returned, with SQLWARN3 (8-9), but its "
                        + "sample program 8 that this is an error (9-17), and Oracle Database Free 23.26.4 gives ORA-01007 to a program which defines more: " + shortly(s.text)));
            }
            // More columns than host variables: the first ones, with SQLWARN3 (8-9), see where it is called.
            if (row.size() != s.into.size() && s.oracle == null) {
                throw wrong("a row of " + giver() + " has " + row.size() + " values, but there are " + s.into.size() + " host variables: " + shortly(s.text));
            }
            if (isCheck && !isOracle()) {
                for (int k = 0; k < Math.min(row.size(), s.into.size()); k++) {
                    if (row.get(k).is == CobolDescription.Cell.Is.VALUE && row.get(k).value.isLong()) {
                        hostNumber(s.into.get(k), row.get(k).value);
                    }
                }
                return ALL_PUT;
            }
            for (int k = 0; k < Math.min(row.size(), s.into.size()); k++) {
                Host h0 = s.into.get(k);
                CobolDescription.Cell cell = row.get(k);
                Host h = occurrence == null ? h0 : h0.occurrence(occurrence);
                cell = textAsNumber(s, h, cell);
                if (cell == null) {
                    return NO_NUMBER;
                }
                boolean isHandle = h.handle != null && (isLob(h.handle) || h.handle.equals("Rowid"));
                boolean isOther = cell.is == CobolDescription.Cell.Is.DATETIME || cell.is == CobolDescription.Cell.Is.BOOLEAN;
                boolean isUnsafe = cell.is == CobolDescription.Cell.Is.NULL && h.indicator == null && s.oracle != null && s.oracle.unsafeNull;
                if (isCheck ? isHandle || isOther || isUnsafe : putHandleValue(s, h, cell)) {
                    continue;
                }
                long indicated;
                switch (cell.is) {
                    case NULL -> {
                        if (h.indicator == null && s.oracle != null && s.oracle.unsafeNull) {
                            String why = "a NULL, which Pro*COBOL leaves as it is with UNSAFE_NULL=YES (Pro*COBOL Programmer's Guide 10.2, 5-4)";
                            if (h.value.isItem()) {
                                m.notKnown(h.value.item, why);
                            } else {
                                m.notKnown(h.value.length, why);
                                m.notKnown(h.value.text, why);
                            }
                            indicated = 0;
                        } else if (h.indicator == null && s.oracle != null) {
                            return NULL_PUT;
                        } else if (h.indicator == null && s.openEsql != null && s.action.is("Fetch")) {
                            // SQLCODE, SQLSTATE and SQLWARN2 tell of it (nullFetched), not what the host variable then has; with the error
                            // of ANSI92ENTRY "no further columns are processed" (wyi1742952484157 of Visual COBOL 12.0).
                            String why = "a NULL without an indicator, after which the page of FETCH of OpenESQL does not tell what the host variable has (wyi1742952484157)";
                            if (h.value.isItem()) {
                                m.notKnown(h.value.item, why);
                            } else {
                                m.notKnown(h.value.length, why);
                                m.notKnown(h.value.text, why);
                            }
                            nullOfOpenEsql = true;
                            if (s.openEsql.ansi92Entry && !codeTold) {
                                return NULL_PUT;
                            }
                            indicated = 0;
                        } else if (h.indicator == null) {
                            throw wrong("the description of the input has NULL for " + h.name + ", which has no indicator");
                        } else {
                            if (!isCheck) {
                                nullInto(h);
                            }
                            indicated = -1;
                        }
                    }
                    case DATETIME -> {
                        OpenEsqlOptions o = s.openEsql;
                        if (o == null) {
                            throw wrong("the description of the input has { date }, { time } or { timestamp } for " + h.name + ", which are for OpenESQL: " + shortly(s.text));
                        }
                        // A record gets its items from that text (`set_record`).
                        if (h.isRecord()) {
                            setHost(h, CobolDescription.Value.text(cell.datetime.iso()));
                            indicated = 0;
                            break;
                        }
                        boolean isPicx = h.external == null && h.value.isItem() && m.kind(h.value.item).isText();
                        if (!isPicx) {
                            throw wrong("not supported: " + cell.datetime.iso() + " as { date }, { time } or { timestamp } of the description of the input, as the pages of OpenESQL tell what PIC X host variables get, but " + h.name + " is not one: " + shortly(s.text));
                        }
                        if (runDates != null && !shownOrWhy(cell.datetime, runDates).equals(shownOrWhy(cell.datetime, o))) {
                            datesOfTheSource(h.name, "for");
                        }
                        String text;
                        try {
                            text = shownDatetime(cell.datetime, o);
                        } catch (CobolDescription.Why why) {
                            throw wrong(why.getMessage());
                        }
                        setHost(h, CobolDescription.Value.text(text));
                        indicated = 0;
                    }
                    case BOOLEAN -> {
                        putBoolean(s, h, cell.truth);
                        indicated = 0;
                    }
                    default -> {
                        CobolDescription.Value v = asCharacters(s, h, asReceived(h, cell.value));
                        CobolDescription.Pair<CobolDescription.Value, Long> cut = fitted(s, h, v, occurrence != null, false);
                        if (cut != null) {
                            indicated = cutIndicated(s, h, cut.second, isCheck);
                            putHost(h, cut.first, isCheck ? "" : null);
                            truncated |= !isCheck;
                        } else {
                            String shown = isCheck ? shownNumber(cell.value) : null;
                            int code = s.oracle != null && v.isNumber() ? tooLargeFor(s, h, v.number, shown) : ALL_PUT;
                            if (code != ALL_PUT) {
                                return code;
                            }
                            putHost(h, v, shown);
                            indicated = 0;
                        }
                    }
                }
                if (h.indicator != null) {
                    giveAs(m.name(h.indicator), h.indicator, whole(indicated), false, isCheck ? Long.toString(indicated) : null);
                }
            }
            return ALL_PUT;
        }

        /**
         * `column_type`: the name of a type of a column in the text of ORA-00932, which Oracle does not convert to a number, as measured
         * (design/probes/procobol-sqlca/oci-10.txt, "C16", oci-17.txt and oci-18.txt); empty for a type which may be converted; `?` and a name for one of
         * which it is not known. ODPI-C has one type for ROWID and UROWID, which that text names DTYRID and ROWID.
         */
        private static String noNumberType(String column) {
            // TIMESTAMP(6) and INTERVAL DAY(2) TO SECOND(6) come with their digits from some releases of the driver.
            String type = column.replaceAll("\\([0-9]+\\)", "");
            return switch (type) {
                case "CHAR", "VARCHAR2", "NCHAR", "NVARCHAR2", "NUMBER", "FLOAT", "BINARY_FLOAT", "BINARY_DOUBLE", "BOOLEAN" -> "";
                case "DATE", "CLOB", "BLOB", "BFILE", "TIMESTAMP", "TIMESTAMP WITH TIME ZONE", "TIMESTAMP WITH LOCAL TIME ZONE" -> type;
                case "NCLOB" -> "CLOB";
                case "RAW" -> "BINARY";
                case "INTERVALDS", "INTERVAL DAY TO SECOND" -> "INTERVAL DAY TO SECOND";
                case "INTERVALYM", "INTERVAL YEAR TO MONTH" -> "INTERVAL YEAR TO MONTH";
                case "ROWID", "UROWID" -> "?ROWID or UROWID";
                case "LONG", "LONG RAW" -> "?" + type;
                default -> "?JSON, XMLTYPE, VECTOR, REF CURSOR or of an object";
            };
        }

        /**
         * `column_of_no_number`: the message of ORA-00932 for a column of the type `column` for the numeric host variable `name`; null for a
         * type which may be converted; a refusal for one of which it is not known.
         */
        static String columnOfNoNumber(java.util.function.IntSupplier release, String column, String name, String statement) {
            String of = noNumberType(column);
            if (of.isEmpty()) {
                return null;
            }
            if (of.charAt(0) == '?') {
                throw wrong("not supported yet: a column of the type " + of.substring(1) + " into " + name + ", which is a number: what Oracle gives for it is"
                        + " not known here; TO_NUMBER in the query makes a text a number: " + statement);
            }
            measuredRelease(release.getAsInt(), "a column of the type " + of, name, statement);
            return "ORA-00932: expression is of data type " + of + ", which is incompatible with expected data type NUMBER";
        }

        /**
         * `columns_of`: ORA-00932 for a column of the open cursor `cursor` of a type which Oracle does not convert to a number, for a numeric host
         * variable (Pro*COBOL Programmer's Guide 10.2, 4-31). It comes before the rows, as the server has it, so no host variable gets anything
         * (design/probes/procobol-sqlca/oci-17.txt).
         */
        private void columnsOf(CobolDatabase.Database db, String cursor, Sql s) throws CobolDatabase.Failed {
            if (s.into.stream().noneMatch(h -> takesTextNumber(s, h))) {
                return;
            }
            List<String> types = db.columnTypes(cursor);
            for (int k = 0; types != null && k < Math.min(types.size(), s.into.size()); k++) {
                Host h = s.into.get(k);
                String message = takesTextNumber(s, h) ? columnOfNoNumber(this::releaseOfRows, types.get(k), h.name, shortly(s.text)) : null;
                if (message != null) {
                    throw CobolDatabase.Failed.database(932, message);
                }
            }
        }

        /** `columnsOf` for a FETCH: its error, or null. The cursor stays at its row (design/probes/procobol-sqlca/oci-18.txt). */
        private CobolDatabase.Failed wrongColumn(CobolDatabase.Database db, String cursor, Sql s) {
            try {
                columnsOf(db, cursor, s);
                return null;
            } catch (CobolDatabase.Failed f) {
                return f;
            }
        }

        /**
         * `number_of_text`: the text of a column of characters as a number; `Value.text("")` for one which is none, null where it is not known.
         * A text which came as bytes has a character for each byte: one which is not ASCII is in no number.
         */
        private static CobolDescription.Value numberOfText(String text, String decimal) {
            boolean hasOtherControl = false;
            for (char c : text.toCharArray()) {
                if (isOfNumbers(c) || decimal.indexOf(c) >= 0) {
                    continue;
                }
                // Oracle leaves out a tab and a line feed, and not X'00' and X'0D'. The others were not measured.
                if (c == 0 || c == '\r' || c >= ' ' && c != 0x7F) {
                    return CobolDescription.Value.text("");
                }
                hasOtherControl = true;
            }
            if (hasOtherControl) {
                return null;
            }
            String t = text.replaceAll("^[ \t\n]+|[ \t\n]+\\z", "").replace(decimal, ".");
            // A tab or a line feed inside was not measured; a blank there makes it none.
            if (t.indexOf('\t') >= 0 || t.indexOf('\n') >= 0) {
                return null;
            }
            // As '5-', '1E', '1.2.3', '+-5' and '1 2'.
            if (!t.matches("[+-]?([0-9]+\\.?[0-9]*|\\.[0-9]+)([Ee][+-]?[0-9]+)?")) {
                return CobolDescription.Value.text("");
            }
            // One which no NUMBER holds goes into COMP-2 for some numbers, by no rule which is known.
            return CobolDatabase.isInRange(t) ? CobolDatabase.oracleValue(t) : null;
        }

        private static boolean isOfNumbers(char c) {
            return "0123456789+-Ee \t\n".indexOf(c) >= 0;
        }

        /**
         * `number_of_column`: the text of a cell for the numeric host variable `name` as a cell with its number, or, as the second one, how the
         * statement ends. The error is that of Oracle Database Free 23.26.4 (design/probes/procobol-sqlca/oci-10.txt), and is refused for an
         * older release, where it is not known. `shown`: the text for messages.
         */
        static CobolDescription.Pair<CobolDescription.Cell, CobolDescription.Ending> numberOfColumn(CobolDescription.Cell cell, String shown,
                java.util.function.IntSupplier release, java.util.function.Supplier<String> decimal, String name, String statement) {
            if (!List.of("CHAR", "VARCHAR2", "NCHAR", "NVARCHAR2").contains(cell.column)) {
                throw wrong("not supported yet: a column of the type BINARY_FLOAT or BINARY_DOUBLE into " + name + ", which is a number: by which rule"
                        + " Oracle converts it is not known; TO_NUMBER in the query makes it one: " + statement);
            }
            CobolDescription.Value v = cell.value;
            String text = v.isText() ? v.text : new String(v.chars, java.nio.charset.StandardCharsets.ISO_8859_1);
            // The decimal character is asked for only where the text has a character which it can be.
            boolean canHaveOne = text.chars().anyMatch(c -> c < 0x80 && !isOfNumbers((char) c));
            CobolDescription.Value number = numberOfText(text, canHaveOne ? decimal.get() : ".");
            if (number == null) {
                throw wrong("not supported yet: the text \"" + shown + "\" into " + name + ", which is a number: the Pro*COBOL Programmer's Guide 10.2 does not tell"
                        + " what becomes of one beyond the range of a NUMBER, or with such a control character (4-31), and by which rule Oracle converts it is not known: "
                        + statement);
            }
            if (number.isText()) {
                measuredRelease(release.getAsInt(), "the text \"" + shown + "\"", name, statement);
                CobolDescription.Ending e = ending(-3400, CobolDatabase.stateOfOra(3400), null, null);
                e.messageNotKnown = "not supported yet: SQLERRMC after ORA-03400, as the text of ORA-03400 names the external datatype of the host variable, and"
                        + " which name each has in it was measured for the client only (design/probes/procobol-sqlca/oci-17.txt)";
                return new CobolDescription.Pair<>(null, e);
            }
            return new CobolDescription.Pair<>(CobolDescription.Cell.value(number), null);
        }

        /** Refuses `what` for `name` from a release of Oracle whose error was not measured, as the closure `measured` of `number_of_column`. */
        private static void measuredRelease(int release, String what, String name, String statement) {
            if (release < 23) {
                throw wrong("not supported yet: " + what + " into " + name + ", which is a number, from Oracle Database " + release + ": the Pro*COBOL Programmer's"
                        + " Guide 10.2 says that it cannot be converted (4-31), but not which error it is, which is known for Oracle Database 23 only: "
                        + statement);
            }
        }

        /** `Executing::takes_text_number`: whether a text of a query goes into the host variable `h` as a number (10.2, 4-31). */
        private boolean takesTextNumber(Sql s, Host h) {
            if (s.oracle == null || h.handle != null || !h.value.isItem()) {
                return false;
            }
            CobolDescription.Kind kind = m.kind(h.value.item);
            return kind.is == CobolDescription.Kind.Is.NUMBER ? h.external == null || isNumberType(h.external.kind)
                    : kind.is == CobolDescription.Kind.Is.FLOATING && !kind.isHexadecimal() && (h.external == null || h.external.kind == ExternalType.FLOAT);
        }

        /**
         * `Executing::text_as_number`: the cell with the number which Oracle makes of a text for a numeric host variable; null where the
         * statement ends (`noNumber`), with ORA-03400 for a text which is none. A column of a type which is not converted ended the statement
         * before (`columnsOf`). Any other cell stays, also a text of a description, whose type is not known: it is refused where it is put.
         */
        private CobolDescription.Cell textAsNumber(Sql s, Host h, CobolDescription.Cell cell) {
            if (session.database == null || cell.is != CobolDescription.Cell.Is.VALUE || cell.column == null || !takesTextNumber(s, h)) {
                return cell;
            }
            CobolDescription.Value v = cell.value;
            if (!v.isText() && !v.isChars()) {
                return cell;
            }
            CobolDescription.Pair<CobolDescription.Cell, CobolDescription.Ending> of = numberOfColumn(cell, v.isText() ? v.text : shown(v.chars), this::releaseOfRows,
                    this::decimalOfRows, h.name, shortly(s.text));
            noNumber = of.second;
            return of.first;
        }

        private int releaseOfRows() {
            try {
                return session.database.release();
            } catch (CobolDatabase.Failed e) {
                throw wrong("internal error: the database does not tell its release: " + e.getMessage());
            }
        }

        private String decimalOfRows() {
            if (decimalOfRows == null) {
                try {
                    String c = session.database.decimalCharacter();
                    decimalOfRows = c == null ? "." : c;
                } catch (CobolDatabase.Failed e) {
                    throw wrong("internal error: the database does not tell NLS_NUMERIC_CHARACTERS: " + e.getMessage());
                }
            }
            return decimalOfRows;
        }

        /**
         * `Executing::too_large_for`: the error of Oracle for the number `n` of a column which the host variable `h` cannot hold, "you cannot
         * convert" it (Pro*COBOL Programmer's Guide 10.2, 4-31): 1455 for an INTEGER, 1457 for a DECIMAL or DISPLAY (design/probes/procobol-sqlca),
         * 24353 and 24355 (a number below 0 without a sign) for a DISPLAY of `roundsDecimals`, 1426 for COMP-1, and `ALL_PUT` for one which it can
         * hold. An INTEGER gets the low-order bytes of the number, where a doubleword holds it. `check`: see `giveAs`.
         */
        private int tooLargeFor(Sql s, Host h, BigDecimal n, String check) {
            if (!h.value.isItem()) {
                return ALL_PUT;
            }
            Place p = h.value.item;
            CobolDescription.Kind kind = m.kind(p);
            if (kind.is == CobolDescription.Kind.Is.FLOATING && !kind.isHexadecimal() && (h.external == null || h.external.kind == ExternalType.FLOAT)) {
                // Beyond the largest one, or below the smallest one with all its digits; COMP-2 holds each NUMBER.
                double value = Math.abs(Cobol.asOracle(n));
                return kind.floating.equals("Long") || n.signum() == 0 || value >= Float.MIN_NORMAL && value <= Float.MAX_VALUE ? ALL_PUT : 1426;
            }
            if (kind.is != CobolDescription.Kind.Is.NUMBER) {
                return ALL_PUT;
            }
            CobolDescription.NumberKind k = kind.number;
            // The datatype of EXEC SQL VAR, with the scale which it has (4-35), as `setExternalHost` puts it.
            if (h.external != null) {
                if (!isNumberType(h.external.kind)) {
                    return ALL_PUT;
                }
                BigDecimal rounded = h.external.scale == null ? null : decimalAtScale(n, h.external.scale.intValue());
                if (rounded != null) {
                    n = rounded;
                }
                if (h.external.kind == ExternalType.UNSIGNED && k.signed) {
                    k = new CobolDescription.NumberKind(k.repr, k.place, k.isLittle, k.digits, k.scale, false, k.signs);
                }
            }
            int size = m.size(p);
            boolean binary = k.repr.equals("Binary") || k.holdsBytes();
            BigDecimal whole = withoutDecimals(n, k);
            if (roundsDecimals(k)) {
                byte[] bytes = new byte[size];
                int digits = size - (k.signed && k.place.equals("Trailing") ? 1 : 0);
                int code;
                if (!k.put(bytes, whole.abs(), true)) {
                    // Colons where only the rounding makes the number too long, and nothing where it is so without it.
                    boolean onlyRounded = k.put(bytes, n.setScale(Math.min(n.scale(), k.scale), java.math.RoundingMode.DOWN).abs(), true);
                    Arrays.fill(bytes, 0, digits, (byte) ':');
                    digits = onlyRounded ? digits : 0;
                    code = 24353;
                } else if (!k.signed && n.signum() < 0) {
                    if (changesRows(s.text)) {
                        // Measured for a query only.
                        needsASign(h.name, p);
                    }
                    code = 24355;
                } else {
                    return ALL_PUT;
                }
                if (check == null && digits > 0) {
                    byte[] target = m.rawBytes(p);
                    System.arraycopy(bytes, 0, target, 0, digits);
                    m.write(p, target);
                }
                return code;
            }
            if (!k.signed && n.signum() < 0 && !binary && whole.signum() != 0) {
                throw wrong("not supported: " + (check != null ? check : CobolDescription.written(n)) + " into " + h.name + ", which has no sign: the Pro*COBOL Programmer's Guide 10.2 lists the "
                        + "datatype of such an item (4-12), and no page gives it a number below 0; declare it with a sign: " + shortly(s.text));
            }
            if (!binary) {
                return k.put(new byte[size], whole, true) ? ALL_PUT : 1457;
            }
            if (k.scale != 0 || size != 2 && size != 4 && size != 8 || !k.signed && n.signum() < 0) {
                return ALL_PUT;
            }
            CobolDescription.NumberKind held = new CobolDescription.NumberKind("WholeBinary", k.place, k.isLittle, k.digits, k.scale, k.signed, k.signs);
            if (held.put(new byte[size], whole, true)) {
                return ALL_PUT;
            }
            BigInteger v = whole.toBigInteger();
            if (check == null && (k.signed ? v.bitLength() <= 63 : v.bitLength() <= 64)) {
                boolean little = k.isLittle && !k.repr.equals("Binary") && !k.repr.equals("WholeBinary");
                byte[] target = m.rawBytes(p);
                for (int i = 0; i < size; i++) {
                    target[little ? i : size - 1 - i] = v.shiftRight(8 * i).byteValue();
                }
                m.write(p, target);
            }
            return 1455;
        }

        /** `too_large`: how a statement ends whose host variable cannot hold a number, with the error `code` of Oracle. */
        private static CobolDescription.Ending tooLarge(int code) {
            String text = switch (code) {
                case 1426 -> "numeric overflow";
                case 1455 -> "converting column overflows integer datatype";
                case 1457 -> "converting column overflows decimal datatype";
                case 24353 -> "user buffer too small to accommodate COBOL display type";
                case 24355 -> "attempt to store a negative number in an Unsigned Display type.";
                default -> throw new IllegalStateException("no error of a number");
            };
            return ending(-code, CobolDatabase.stateOfOra(code), (code < 10000 ? "ORA-0" : "ORA-") + code + ": " + text, null);
        }

        /** The open cursor from which the FETCH `s` gets its rows, or null. */
        private Open fetchedFrom(Sql s) {
            return s.action.is("Fetch") ? session.open.get(cursorKey()) : s.action.is("FetchVariable") ? session.variables.get(cursorHandle(s, s.action.host)) : null;
        }

        /** `Executing::stopped_at_a_row` */
        private void stoppedAtARow(Sql s) {
            Open open = fetchedFrom(s);
            if (open != null) {
                open.stopped = true;
            }
        }

        /**
         * `Executing::after_a_stop`: the point USQ117, a FETCH of a cursor whose last FETCH ended with ORA-01455, ORA-01457 or ORA-03400. The Pro*COBOL
         * Programmer's Guide tells only that "processing stops at the row that caused the error" (10.2, 7-6).
         */
        private void afterAStop(Sql s) {
            Open open = fetchedFrom(s);
            if (open != null && open.stopped) {
                throw wrong(refusedAt("USQ117", "not supported: a FETCH after one which ended at a row whose number its host variable cannot hold or whose text is no number for it, as no "
                        + "page tells which row it gets: \"processing stops at the row that caused the error\" (Pro*COBOL Programmer's Guide 10.2, 7-6); "
                        + "CLOSE and OPEN the cursor again: " + shortly(s.text)));
            }
        }

        /** `OracleOptions::rows_ahead`: how many rows an OPEN fetches ahead (PREFETCH, 10.2, 14-26; MEMFORPREFETCH, 26, 14.8.49); -1 where it is not known. */
        private static long rowsAhead(OracleOptions o) {
            if (o == null) {
                return 1;
            }
            if (o.release < 801 || o.prefetch != null && o.prefetch == 0 || o.prefetch == null && o.memforprefetch != null && o.memforprefetch == 0) {
                return 0;
            }
            if (o.memforprefetch != null && o.memforprefetch != 0) {
                return -1;
            }
            return o.prefetch == null ? 1 : o.prefetch;
        }

        /** `rows_ahead` of to_database.rs: why it is not known how many rows the OPEN of the cursor fetches ahead, or null. */
        private static String aheadDoubt(Cursor c, OracleOptions o, long ahead) {
            if (ahead == 0 || c.tableFetches && !c.rowFetches) {
                return null;
            }
            if (ahead < 0) {
                return "MEMFORPREFETCH=" + o.memforprefetch + ", of which no page tells how many rows it fetches ahead";
            }
            if (c.scrolls) {
                return "PREFETCH=" + ahead + " for a scrollable cursor, of whose rows ahead no page tells which row's error comes when";
            }
            if (c.tableFetches) {
                return "PREFETCH=" + ahead + " for a cursor which both FETCH statements for one row and FETCH statements for host tables take rows from";
            }
            return c.rowFetches ? null : "PREFETCH=" + ahead + " for a cursor which no FETCH of this program takes rows from";
        }

        /** `NOT_OF_A_ROW` of to_database.rs: errors of the execution of a query which are not of a row that it fetches ahead. */
        private static final List<Integer> NOT_OF_A_ROW = List.of(54, 60, 1000, 1013, 1461, 4021, 4068, 30006);

        /** Whether the database takes the text of the query `text`, which it only describes. */
        private static boolean takesText(CobolDatabase.Database db, String text) {
            try {
                db.describe(text);
                return true;
            } catch (CobolDatabase.Failed f) {
                return f.code == null;
            }
        }

        /** `ahead_settled`: an error of a row at a FETCH whose rows ahead are not known could have come earlier: the point USQ121; ORA-24390 is of the FETCH itself. */
        private void aheadSettled(String doubt, CobolDatabase.Failed f, String text) {
            if (doubt == null || f.code == null || f.code == 1002 || f.code == 24390) {
                return;
            }
            Unspecified.Decision d = decide("USQ121");
            if (d == null || !d.accepted) {
                throw wrong(refusedAt("USQ121", "not supported: the database gave the error ORA-" + String.format("%05d", Math.abs(f.code)) + " for a row of this FETCH, and no manual tells at which statement the"
                        + " program gets it, as the rows are fetched ahead: " + doubt + " (Pro*COBOL Programmer's Guide 10.2, 5-13, 14-26). PREFETCH=0 fetches each row when it is wanted: "
                        + shortly(text)));
            }
            noted(d);
        }

        /** `flags_of`: the flags of SQLWARN for the warnings which the database gave with a statement (Pro*COBOL Programmer's Guide 10.2, 8-9). */
        private static List<Integer> flagsOf(List<Integer> warnings) {
            return warnings.contains(24347) ? List.of(2) : List.of();
        }

        /** `has_where`: whether an UPDATE or DELETE has a WHERE of its own, outside parentheses. */
        private static boolean hasWhere(List<String> words) {
            int depth = 0;
            for (int i = 0; i < words.size(); i++) {
                String w = words.get(i);
                depth += w.equals("(") ? 1 : w.equals(")") ? -1 : 0;
                if (depth == 0 && w.equals("WHERE") && !(i > 0 && (words.get(i - 1).equals(":") || words.get(i - 1).equals(".")))) {
                    return true;
                }
            }
            return false;
        }

        /**
         * `GROUP_FUNCTIONS`: the aggregate functions of the SQL Language Reference, 10.2 to 26 ("Aggregate Functions"), but GROUPING and
         * GROUPING_ID, which with COUNT(*) do not ignore NULLs (26, chapter 7; 10.2, 5-8), and GROUP_ID, which has no argument.
         */
        private static final java.util.Set<String> GROUP_FUNCTIONS = java.util.Set.of(
            "ANY_VALUE", "APPROX_COUNT", "APPROX_COUNT_DISTINCT", "APPROX_COUNT_DISTINCT_AGG", "APPROX_COUNT_DISTINCT_DETAIL",
            "APPROX_MEDIAN", "APPROX_PERCENTILE", "APPROX_PERCENTILE_AGG", "APPROX_PERCENTILE_DETAIL", "APPROX_RANK", "APPROX_SUM", "AVG",
            "BIT_AND_AGG", "BIT_OR_AGG", "BIT_XOR_AGG", "BOOLEAN_AND_AGG", "BOOLEAN_OR_AGG", "CHECKSUM", "COLLECT", "CORR", "CORR_K",
            "CORR_S", "COUNT", "COVAR_POP", "COVAR_SAMP", "CUME_DIST", "DENSE_RANK", "EVERY", "JSON_ARRAYAGG", "JSON_OBJECTAGG",
            "KURTOSIS_POP", "KURTOSIS_SAMP", "LISTAGG", "MAX", "MEDIAN", "MIN", "PERCENTILE_CONT", "PERCENTILE_DISC", "PERCENT_RANK",
            "RANK", "REGR_AVGX", "REGR_AVGY", "REGR_COUNT", "REGR_INTERCEPT", "REGR_R2", "REGR_SLOPE", "REGR_SXX", "REGR_SXY", "REGR_SYY",
            "SKEWNESS_POP", "SKEWNESS_SAMP", "STATS_BINOMIAL_TEST", "STATS_CROSSTAB", "STATS_F_TEST", "STATS_KS_TEST", "STATS_MODE",
            "STATS_MW_TEST", "STATS_ONE_WAY_ANOVA", "STATS_T_TEST_INDEP", "STATS_T_TEST_INDEPU", "STATS_T_TEST_ONE", "STATS_T_TEST_PAIRED",
            "STATS_WSR_TEST", "STDDEV", "STDDEV_POP", "STDDEV_SAMP", "SUM", "SYS_OP_ZONE_ID", "SYS_XMLAGG", "VARIANCE", "VAR_POP",
            "VAR_SAMP", "XMLAGG");

        private static String word(List<String> words, int i) {
            return i >= 0 && i < words.size() ? words.get(i) : "";
        }

        /** The word after the parenthesis which closes that at `i`. */
        private static int afterParenthesis(List<String> words, int i) {
            int depth = 0;
            while (i < words.size()) {
                String w = words.get(i++);
                depth += w.equals("(") ? 1 : w.equals(")") ? -1 : 0;
                if (depth == 0) {
                    break;
                }
            }
            return i;
        }

        /** `creates_with_rows`: CREATE TABLE ... AS SELECT, or a CREATE MATERIALIZED VIEW which executes its query, as it is neither BUILD DEFERRED nor ON PREBUILT TABLE. */
        private static boolean createsWithRows(List<String> words) {
            List<String> head = words.subList(0, Math.min(4, words.size()));
            boolean deferred = java.util.Collections.indexOfSubList(words, List.of("BUILD", "DEFERRED")) >= 0
                    || java.util.Collections.indexOfSubList(words, List.of("PREBUILT", "TABLE")) >= 0;
            return word(words, 0).equals("CREATE") && (head.contains("TABLE") || head.contains("MATERIALIZED") && !deferred) && words.contains("SELECT");
        }

        /**
         * `has_group_function`: whether a statement has a group function which leaves out NULLs. One with OVER is an analytic function
         * ("Analytic Functions", SQL Language Reference 10.2, 5-10); a name after a dot is one of a schema or a package.
         */
        private static boolean hasGroupFunction(List<String> words) {
            for (int i = 0; i < words.size(); i++) {
                if (!GROUP_FUNCTIONS.contains(word(words, i)) || !word(words, i + 1).equals("(") || List.of(".", ":", "INTO").contains(word(words, i - 1))
                        || word(words, i).equals("COUNT") && word(words, i + 2).equals("*")) {
                    continue;
                }
                int next = afterParenthesis(words, i + 1);
                while (true) {
                    String w = word(words, next);
                    String then = word(words, next + 1);
                    if ((w.equals("FILTER") || w.equals("KEEP")) && then.equals("(")) {
                        next = afterParenthesis(words, next + 1);
                    } else if (w.equals("WITHIN") && then.equals("GROUP")) {
                        next = afterParenthesis(words, next + 2);
                    } else if ((w.equals("IGNORE") || w.equals("RESPECT")) && then.equals("NULLS")) {
                        next += 2;
                    } else {
                        break;
                    }
                }
                if (!word(words, next).equals("OVER")) {
                    return true;
                }
            }
            return false;
        }

        /** Whether the rows of this statement came through DBMS_SQL, which tells of no warning (`CobolDatabase.NOT_TOLD`), and its query has a group function. */
        private boolean warningsNotTold;

        /** `Executing::block_compiled`: a block compiled an object with errors, ORA-24344. */
        private boolean blockCompiled;

        /** `FlagsInDoubt`: flags of SQLWARN which are not known after a statement, and SQLSTATE with them if `state`. */
        private record FlagsInDoubt(List<Integer> flags, boolean state, String why) {
        }

        /**
         * `Executing::flags_in_doubt`: the point USQ115, which flags of SQLWARN after the statement are not known, each with why; nothing
         * where the point is accepted, with no flag. Those which the release 8.0 has otherwise are put into `ending` or taken from it.
         */
        private List<FlagsInDoubt> flagsInDoubt(Sql s, CobolDescription.Ending ending) {
            List<FlagsInDoubt> out = new ArrayList<>();
            if (s.oracle == null || ending.code != 0) {
                return out;
            }
            if (warningsNotTold) {
                inDoubt(out, List.of(2), false, "SQLWARN after rows of a query with a group function which the Java runtime gets through DBMS_SQL, which does not tell of NULLs"
                        + " which the function left out, SQLWARN2 (Pro*COBOL Programmer's Guide 10.2, 8-9): " + shortly(s.text));
            }
            boolean is80 = s.oracle.release < 801;
            List<Integer> notInUse = new ArrayList<>();
            for (int n : ending.warnings) {
                if (is80 && ending.fromDatabase && (n == 2 || n == 5)) {
                    notInUse.add(n);
                }
            }
            if (!notInUse.isEmpty()) {
                // The warning itself is one: Table 8-4 has its SQLSTATE.
                if (notInUse.contains(2) && ending.state == null) {
                    ending.state = "01003";
                }
                ending.warnings.removeAll(notInUse);
                inDoubt(out, notInUse, false, "SQLWARN after a warning of the database with the release 8.0, whose guide says that SQLWARN2 and SQLWARN5 are not in use (8.0.5, 9-20) "
                        + "and what sets them (9-25): " + shortly(s.text));
            }
            if (blockCompiled) {
                inDoubt(out, List.of(5), true, "SQLWARN and SQLSTATE after a block which compiled an object with errors, as the Pro*COBOL Programmer's Guide 10.2 has SQLWARN5 for CREATE of a"
                        + " procedure, function, package or package body, and only SQLCODE and SQLERRM to rely on after a block (8-9): " + shortly(s.text));
            }
            List<String> own = withoutCount(CobolDescription.words(this.parsed == null ? s.text : this.parsed));
            String first = word(own, 0);
            boolean executes = s.action.is("Execute") || s.action.is("ExecuteImmediate");
            if ((executes || s.action.is("Prepare")) && (first.equals("UPDATE") || first.equals("DELETE")) && !hasWhere(own) && !ending.warnings.contains(4)) {
                if (is80) {
                    ending.warnings.add(4);
                } else {
                    inDoubt(out, List.of(4, 5), false, "SQLWARN after " + first + " without WHERE, as the Pro*COBOL Programmer's Guide 10.2 tells of a warning in \"SQLWARN(5)\" (5-8, E-66), and that "
                            + "SQLWARN4 is no longer in use and SQLWARN5 is for CREATE (8-9): " + shortly(s.text));
                }
            }
            // PREPARE executes a data definition statement at the database, and EXECUTE after it nothing (9-4), as in `oracleCount`.
            boolean runs = executes
                    || s.action.is("Prepare") && seen != null && seen.dynamic != null && parsesAtPrepare(s, seen.dynamic) && definesAtPrepare(seen.dynamic)
                    || s.action.is("ExecutePrepared") && (seen != null && seen.executes != null || !session.defined.containsKey(new Key(program.source, s.action.name)));
            if (runs && (List.of("INSERT", "UPDATE", "DELETE", "MERGE").contains(first) || createsWithRows(own))
                    && hasGroupFunction(own) && !ending.warnings.contains(2)) {
                inDoubt(out, List.of(2), false, "SQLWARN after " + first + " with a group function, as SQLWARN2 is for NULLs which it left out (Pro*COBOL Programmer's Guide 10.2, 8-9), which "
                        + "the client of Oracle tells only of a query: " + shortly(s.text));
            }
            return out;
        }

        /** The flags which are in doubt, unless USQ115 is accepted, which is noted if the program looks at them. */
        private void inDoubt(List<FlagsInDoubt> out, List<Integer> flags, boolean state, String text) {
            Unspecified.Decision d = decide("USQ115");
            if (d != null && d.accepted) {
                if (program.uses.warnings || state && program.uses.state) {
                    noted(d);
                }
                return;
            }
            out.add(new FlagsInDoubt(flags, state, refusedAt("USQ115", text)));
        }

        /** `Executing::oracle`: it is a statement of Pro*COBOL; a routine of SQLLIB, such as SQLADR, has none. */
        boolean isOracle() {
            return program != null && program.statement.oracle != null;
        }

        /**
         * `Executing::number_sent`: the number of a host variable which is sent. Of Pro*COBOL one without a sign has the numbers of an
         * unsigned integer in 2 and 4 bytes only (readme of Pro*COBOL 8.0.5, w28.htm): a larger number in 8 bytes is refused.
         */
        BigDecimal numberSent(Place p, boolean isUnsigned) {
            BigDecimal n = number(p);
            CobolDescription.NumberKind k = m.kind(p).number;
            int size = m.size(p);
            if (isOracle() && !isUnsigned && !k.signed && (k.repr.equals("Binary") || k.holdsBytes()) && size != 2 && size != 4) {
                CobolDescription.NumberKind signed = new CobolDescription.NumberKind("WholeBinary", k.place, k.isLittle, k.digits, k.scale, true, k.signs);
                if (!signed.put(new byte[size], n, true)) {
                    throw wrong("not supported: " + CobolDescription.written(n) + " from " + m.name(p) + ", which has no sign and " + size + " bytes: Pro*COBOL has an "
                            + "unsigned integer of 2 or 4 bytes only (readme of Pro*COBOL 8.0.5, w28.htm), and INTEGER is \"a signed, 2-byte, 4-byte, or "
                            + "8-byte binary number\" (Pro*COBOL Programmer's Guide 10.2, 4-5), so that no page tells which number Oracle gets");
                }
            }
            return n;
        }

        /**
         * `Executing::oracle_integer`: the host variable, indicator or length field `name` of Pro*COBOL, a binary number of `size` bytes,
         * gets the number `n` of Oracle: as which kind of number it is stored, null for its own. Without a sign it takes no number below 0,
         * and up to 65535 in 2 bytes and 4294967295 in 4 (readme of Pro*COBOL 8.0.5, w28.htm); in 8 bytes up to the most of a signed one
         * (Pro*COBOL Programmer's Guide 10.2, 4-5), but for `EXEC SQL VAR ... IS UNSIGNED`; beyond its PICTURE but within its bytes, an item cut to its PICTURE is the point USQ097 (4-5, 4-31, 9-2).
         * `given`: the number as Oracle gave it, before its decimals were cut, which the messages name; null: `n`.
         */
        CobolDescription.NumberKind oracleInteger(String name, CobolDescription.NumberKind k, int size, BigDecimal n, boolean isUnsigned, String given) {
            if (!k.repr.equals("Binary") && !k.holdsBytes()) {
                return null;
            }
            String shown = given != null ? given : CobolDescription.written(n);
            CobolDescription.NumberKind byBytes = new CobolDescription.NumberKind("WholeBinary", k.place, k.isLittle, k.digits, k.scale, k.signed, k.signs);
            CobolDescription.NumberKind signed = new CobolDescription.NumberKind("WholeBinary", k.place, k.isLittle, k.digits, k.scale, true, k.signs);
            boolean held = byBytes.put(new byte[size], n, true);
            if (!k.signed && n.signum() < 0) {
                throw wrong("not supported: " + shown + " into " + name + ", which has no sign: Pro*COBOL treats such an item as "
                        + "\"a 2 or 4 byte unsigned integer\" (readme of Pro*COBOL 8.0.5, w28.htm), and no page gives it a number below 0; declare it "
                        + "with a sign");
            }
            if (!k.signed && !isUnsigned && size != 2 && size != 4 && held && !signed.put(new byte[size], n, true)) {
                throw wrong("not supported: " + shown + " into " + name + ", which has no sign and " + size + " bytes: Pro*COBOL has an "
                        + "unsigned integer of 2 or 4 bytes only (readme of Pro*COBOL 8.0.5, w28.htm), and INTEGER is \"a signed, 2-byte, 4-byte, or "
                        + "8-byte binary number\" (Pro*COBOL Programmer's Guide 10.2, 4-5), so that no page gives it a number above the most of a signed one");
            }
            if (!k.repr.equals("Binary") || k.put(new byte[size], n, true) || !held) {
                return null;
            }
            String place = "not supported: " + shown + " into " + name + ", whose " + size + " bytes hold it but whose PICTURE is too short "
                    + "for it: Oracle puts an integer at the address of the item (Pro*COBOL Programmer's Guide 10.2, 4-5, 4-31, 9-2), but COBOL cuts such "
                    + "an item to its PICTURE, and no page tells what the program then finds in it; COMP-5 takes it";
            Unspecified.Decision d = decide("USQ097");
            if (d == null || !d.accepted) {
                throw wrong(refusedAt("USQ097", place));
            }
            noted(d);
            return byBytes;
        }

        /**
         * `Executing::cut_indicated`: what the indicator of `h` gets for a value cut from `length`, that length or -2 where a 2-byte
         * integer does not hold it (Pro*COBOL Programmer's Guide 10.2, 4-19, 5-3), put before the host variable gets the value; `isCheck`: only looked at.
         */
        long cutIndicated(Sql s, Host h, long length, boolean isCheck) {
            if (h.indicator != null) {
                putCutLength(s, h.indicator, h.name, length, isCheck);
            }
            return indicatedLength(length);
        }

        /** `Executing::put_cut_length`: puts what `indicatedLength` makes of `length` into the indicator `i` of `of`. */
        void putCutLength(Sql s, Place i, String of, long length, boolean isCheck) {
            try {
                giveAs(m.name(i), i, whole(indicatedLength(length)), false, isCheck ? Long.toString(indicatedLength(length)) : null);
            } catch (Wrong why) {
                if (why.getMessage().contains("does not fit into")) {
                    throw wrong("not supported: the indicator " + m.name(i) + " of " + of + " gets " + length + ", the length of the value which is cut for it, which a "
                            + "2-byte integer holds but its PICTURE does not: the Pro*COBOL Programmer's Guide 10.2 tells that the indicator, "
                            + "a PIC S9(4) COMP, gets the length, -2 only where it is too large for it (4-19, 5-3), not what such a PICTURE "
                            + "shows then: " + shortly(s.text));
                }
                throw why;
            }
        }

        /** `Executing::fitted`: for Pro*COBOL, a text longer than its host variable: as much as fits, and how long it is. */
        CobolDescription.Pair<CobolDescription.Value, Long> fitted(Sql s, Host h, CobolDescription.Value value, boolean isTable, boolean fromBlock) {
            if (value.isBytes()) {
                return fittedBytes(s, h, value.bytes, isTable, fromBlock);
            }
            if (!value.isText() && !value.isChars()) {
                return null;
            }
            // A text of the database as its bytes (`Value.chars`) is cut by them, before a character; its characters are for the messages.
            byte[] chars = value.isChars() ? value.chars : null;
            String t = chars != null ? shown(chars) : value.text;
            if (h.external != null && (h.external.kind == ExternalType.DATE || h.external.kind == ExternalType.NUMBER || h.external.kind == ExternalType.VARNUM)) {
                return null;
            }
            Place place = h.value.place();
            CobolDescription.Kind kind = m.kind(place);
            boolean isExternalText = h.external != null && (h.external.kind.isText() || h.external.kind.isRaw());
            OracleOptions o = s.oracle;
            if (o == null) {
                return null;
            }
            if (!isExternalText && (kind.is == CobolDescription.Kind.Is.NUMBER || kind.is == CobolDescription.Kind.Is.FLOATING)) {
                return null;
            }
            boolean national = !isExternalText && kind.isNational();
            int size;
            if (national) {
                size = m.size(place) / 2;
            } else if (h.value.isItem() && h.external != null && h.external.kind.varying() != null) {
                size = Math.max(m.size(place) - h.external.kind.varying(), 0);
            } else if (h.value.isItem() && h.external != null && (h.external.kind == ExternalType.STRING || h.external.kind == ExternalType.CHAR_Z)) {
                size = Math.max(m.size(place) - 1, 0);
            } else {
                size = m.size(place);
            }
            boolean asItIs = CobolDescription.isAscii(t) || h.external != null && h.external.kind.isRaw();
            int length = chars != null ? chars.length : national ? t.length() : asItIs ? utf8Length(t) : hostBytes(t, h.name).length;
            String unit = national ? "characters" : "bytes";
            if (length <= size) {
                if (fromBlock || s.action.kind.equals("Call")) {
                    shortLengthField(s, h, length, unit);
                }
                return null;
            }
            // A block cuts a text (`giveBack`); of a RAW the guides do not tell that.
            if (fromBlock && !(h.external != null && h.external.kind.isRaw())) {
                paddedToTheBind(s, h, t, length, size);
            } else {
                cutRefused(s, h.name, h.indicator != null, o, t, size, unit, isTable, fromBlock);
            }
            if (chars != null) {
                return new CobolDescription.Pair<>(CobolDescription.Value.chars(Arrays.copyOf(chars, fitting(chars, size))), (long) length);
            }
            String cut;
            if (national) {
                StringBuilder b = new StringBuilder();
                int n = 0;
                for (int i = 0; i < t.length(); ) {
                    int c = t.codePointAt(i);
                    n += Character.charCount(c);
                    if (n > size) {
                        break;
                    }
                    b.appendCodePoint(c);
                    i += Character.charCount(c);
                }
                cut = b.toString();
            } else if (!asItIs) {
                cut = cutText(t, size, h.name).first;
            } else {
                cut = prefixBytes(t, size);
            }
            return new CobolDescription.Pair<>(CobolDescription.Value.text(cut), (long) length);
        }

        /**
         * `Executing::padded_to_the_bind`: no indicator gets the length of a text of which only blanks are cut and which is as long as the
         * shortest bind of a text, as a parameter OUT CHAR pads its value to the bind.
         */
        void paddedToTheBind(Sql s, Host h, String t, int length, int size) {
            int shortestBind = 8191;
            int text = t.length();
            while (text > 0 && t.charAt(text - 1) == ' ') {
                text--;
            }
            if (h.indicator == null || length < shortestBind || length - Math.min(t.length() - text, length) > size) {
                return;
            }
            throw wrong("not supported: the block or CALL gives " + h.name + ", which has " + size + ", a text of " + length + " with only blanks after what fits, and its indicator "
                    + "the length of the text (Pro*COBOL Programmer's Guide 26, 6.1.3.2), but Cobaltite binds a text with " + shortestBind + " characters or "
                    + "more, to which PL/SQL pads a CHAR, so that this length is not that of Oracle's own bind. Leave out the indicator, or give the host variable a "
                    + "CHAR variable of the length wanted: " + shortly(s.text));
        }

        /** `Executing::fitted_bytes`: for Pro*COBOL, the bytes of a RAW which are more than its host variable of RAW, VARRAW, LONG RAW
         *  or LONG VARRAW holds (a group too): as many as fit, and how many there are, which the indicator gets (Pro*COBOL
         *  Programmer's Guide 10.2, Table 4-9 on 4-31, 4-18, 4-19; 7-4 for DBMS=V7 and V8). */
        CobolDescription.Pair<CobolDescription.Value, Long> fittedBytes(Sql s, Host h, byte[] b, boolean isTable, boolean fromBlock) {
            OracleOptions o = s.oracle;
            if (o == null || h.external == null || !h.external.kind.isRaw()) {
                return null;
            }
            Integer prefix = h.external.kind.varying();
            int size = h.value.isItem() ? Math.max(m.size(h.value.place()) - (prefix == null ? 0 : prefix), 0) : m.size(h.value.text);
            if (b.length <= size) {
                if (fromBlock || s.action.kind.equals("Call")) {
                    shortLengthField(s, h, b.length, "bytes");
                    // USQ070 and USQ078, which `setHost` has too: here before any host variable of the block gets a value.
                    if (prefix == null && h.value.isItem()) {
                        if (b.length < size) {
                            throw rawShorter(h.name, b.length, size, h.external);
                        }
                    } else {
                        varrawRest(h.name, h.value.isItem() ? h.value.place() : h.value.text, h.value.isItem() ? prefix : 0, size, b.length, h.external);
                    }
                }
                return null;
            }
            cutRefused(s, h.name, h.indicator != null, o, lossy(b), size, "bytes", isTable, fromBlock);
            return new CobolDescription.Pair<>(CobolDescription.Value.bytes(Arrays.copyOf(b, size)), (long) b.length);
        }

        /**
         * `Executing::short_length_field`, the point USQ096: a block of PL/SQL or CALL (INTO too) gave a host variable with a length
         * field a value which its declared length holds, but longer than the length field was before it, which the program has to set to
         * the maximum (Pro*COBOL Programmer's Guide 19c, 6.1.2, GUID-9F511045; 6.4.3, GUID-823348E3; 10.2, 6-1, 6-8, 6-16); no page
         * tells what happens where it did not. `unguaranteed` takes the value whole.
         */
        void shortLengthField(Sql s, Host h, int length, String unit) {
            BigInteger before;
            if (!h.value.isItem()) {
                before = CobolDescription.toInteger(number(h.value.length));
            } else {
                Integer k = h.external == null ? null : h.external.kind.varying();
                before = k == null ? null : BigInteger.valueOf(signedPrefix(m.bytesPart(h.value.item, 0, k), 0, k, h.external.littlePrefix));
            }
            if (before == null || before.compareTo(BigInteger.valueOf(length)) >= 0) {
                return;
            }
            String place = "not supported: the block or CALL gave " + h.name + ", whose length field was " + before + " before it, a value of " + length + " " + unit
                    + ": \"For output variables, set the length field to the maximum length allowed by the string field\" (Pro*COBOL Programmer's Guide 19c, 6.1.2"
                    + " GUID-9F511045, 6.4.3 GUID-823348E3; 10.2, 6-1, 6-8; for CALL 6-16), and no page tells what a longer value than that becomes."
                    + " Move the declared length to the length field before the statement: " + shortly(s.text);
            Unspecified.Decision d = decide("USQ096");
            if (d == null || !d.accepted) {
                throw wrong(refusedAt("USQ096", place));
            }
            noted(d);
        }

        /** `Executing::giver`: what gives the values of the statement, for the messages about them. */
        private String giver() {
            return byDatabase ? "the database" : "the description of the input";
        }

        /** `Executing::cut_refused`: where a value longer than its host variable, or its buffer of Method 4, is refused instead of cut. */
        void cutRefused(Sql s, String name, boolean hasIndicator, OracleOptions o, String t, int size, String unit, boolean isTable, boolean fromBlock) {
            // Of a RAW: the guides tell only of a "truncated string value" that a block cuts it (Pro*COBOL Programmer's Guide 26, 6.1.3.2
            // and 6.5.2; the same in 8.0.5, 10.2, 12.2 and 19).
            if (fromBlock) {
                throw wrong("not supported: the block gives " + debug(t) + " to " + name + ", which has " + size + " " + unit + ": the Pro*COBOL Programmer's Guide (26, 6.1.3.2 "
                        + "and 6.5.2; 8.0.5, 10.2, 12.2, 19) tells of a text that it is cut with no exception and that the indicator gets its length, "
                        + "but not of a RAW: " + shortly(s.text));
            }
            if (!hasIndicator && isTable && !o.dbms.equals("Native") && o.release < 801) {
                throw wrong("not supported: " + giver() + " has " + debug(t) + " for " + name + ", which has " + size + " " + unit + " and no indicator: with DBMS=V7 or V8 and the release 8.0 "
                        + "it stops a host table without an indicator table with ORA-01406 (Pro*COBOL Programmer's Guide 8.0.5, 10-6), which is not "
                        + "done yet; from 8.1 on a truncation is no error (10.2, 7-4): " + shortly(s.text));
            }
            if (!hasIndicator && o.dbms.equals("Native") && o.mode.equals("Oracle")) {
                throw wrong("not supported: " + giver() + " has " + debug(t) + " for " + name + ", which has " + size + " " + unit + " and no indicator: the "
                        + "Pro*COBOL Programmer's Guide says on page 4-20 that this is an error with MODE=ORACLE, on 5-5 that it is not: " + shortly(s.text));
            }
        }

        /** `Executing::null_without_indicator`: Pro*COBOL stops at a NULL for a host variable without an indicator, with ORA-01405. */
        Result2 nullWithoutIndicator(Sql s) {
            String start = "not supported: a NULL for a host variable without an indicator ends with ORA-01405, and the program uses";
            String end = shortly(s.text);
            String rows = refusedAt("USQ032", start + " SQLERRD, whose third element is undefined after a statement which failed, and for host tables the number of rows processed successfully, which the manual does not tell of the row with the NULL (Pro*COBOL Programmer's Guide 10.2, 8-9): " + end);
            String message;
            String messageNotKnown = null;
            try {
                message = fetchedNull(s.oracle == null ? new OracleOptions().release : s.oracle.release);
            } catch (CobolDescription.Why why) {
                messageNotKnown = refusedAt("USQ017", start + " SQLERRM, whose text " + why.getMessage() + ": " + end);
                message = null;
            }
            Result2 r = new Result2();
            r.ending.code = -1405;
            r.ending.state = "22002";
            r.ending.message = message;
            r.ending.messageNotKnown = messageNotKnown;
            r.ending.rowsNotKnown = rows;
            // An error of SQLLIB, for which there is no offset of a parse error: `parseOffset` as for one of the database.
            r.ending.fromDatabase = true;
            return r;
        }

        /** `Executing::set_place` */
        void setPlace(Place p, CobolDescription.Value value) {
            give(m.name(p), p, value);
        }

        /** `Executing::give`: puts a value into a place, with the name for messages. */
        void give(String name, Place p, CobolDescription.Value value) {
            giveAs(name, p, value, false, null);
        }

        /** `Executing::give_as`: `give`, with `isUnsigned` for a host variable of `EXEC SQL VAR ... IS UNSIGNED` (`oracleInteger`). `check`: null, or nothing is put into the place, only what would be refused is, and it has the number as it was given, for the messages. */
        void giveAs(String name, Place p, CobolDescription.Value value, boolean isUnsigned, String check) {
            CobolDescription.Kind kind = m.kind(p);
            // The text is put at the left, with blanks behind it, whatever the item is (Pro*COBOL Programmer's Guide 10.2, 4-4, 4-24).
            if (isOracle() && (kind.is == CobolDescription.Kind.Is.RIGHT_TEXT || kind.is == CobolDescription.Kind.Is.RIGHT_NATIONAL)) {
                boolean isNational = kind.is == CobolDescription.Kind.Is.RIGHT_NATIONAL;
                kind = new CobolDescription.Kind(isNational ? CobolDescription.Kind.Is.NATIONAL : CobolDescription.Kind.Is.TEXT, null, null, false);
            }
            if (value.isLong()) {
                giveAs(name, p, numberFor(name, kind, null, value), isUnsigned, check);
                return;
            }
            // A text of the database goes into a character item as its bytes, which have to fit (see `fitted`); into others as its
            // characters.
            if (value.isChars()) {
                if (!kind.isNational() && kind.is != CobolDescription.Kind.Is.NUMBER && kind.is != CobolDescription.Kind.Is.FLOATING
                        && kind.is != CobolDescription.Kind.Is.POINTER) {
                    byte[] target = m.rawBytes(p);
                    CobolDescription.giveTextBytes(name, kind, target, value.chars, shown(value.chars));
                    if (check == null) {
                        m.write(p, target);
                    }
                    return;
                }
                if (kind.isNational()) {
                    nationalReceived(name);
                }
                giveAs(name, p, CobolDescription.Value.text(charsGot(value.chars, name)), false, check);
                return;
            }
            if (value.isText() && value.nlsData && kind.isNational()) {
                nationalReceived(name);
            }
            if (value.isText() && !CobolDescription.isAscii(value.text) && !kind.isNational() && kind.is != CobolDescription.Kind.Is.NUMBER
                    && kind.is != CobolDescription.Kind.Is.FLOATING && kind.is != CobolDescription.Kind.Is.POINTER) {
                byte[] bytes = hostBytes(value.text, name);
                // `bytes_mut`: what is put there is known, also where it was not.
                byte[] target = m.rawBytes(p);
                CobolDescription.giveTextBytes(name, kind, target, bytes, value.text);
                if (check == null) {
                    m.write(p, target);
                }
                return;
            }
            if (isOracle() && value.isNumber() && kind.is == CobolDescription.Kind.Is.NUMBER) {
                CobolDescription.NumberKind whole = oracleInteger(name, kind.number, m.size(p), value.number, isUnsigned, check);
                if (whole != null) {
                    kind = new CobolDescription.Kind(CobolDescription.Kind.Is.NUMBER, whole, null, false);
                }
            }
            // `bytes_mut`: what is put there is known, also where it was not.
            byte[] target = m.rawBytes(p);
            try {
                if (isOracle() && value.isNumber() && kind.is == CobolDescription.Kind.Is.FLOATING && !kind.isHexadecimal()) {
                    try {
                        double number = Cobol.asOracle(value.number);
                        String bytes = kind.floating.equals("Short") ? Cobol.comp1((float) Cobol.finite((float) number)) : Cobol.comp2(Cobol.finite(number));
                        target = bytes.getBytes(StandardCharsets.ISO_8859_1);
                    } catch (ArithmeticException e) {
                        throw new CobolDescription.Fault(e.getMessage());
                    }
                } else {
                    CobolDescription.give(name, kind, target, value);
                }
            } catch (CobolDescription.Fault f) {
                throw wrong(f.getMessage());
            }
            if (check == null) {
                m.write(p, target);
            }
        }

        /**
         * `Executing::number_for`: a NUMBER as the item `name` of this kind and external datatype takes it: without the decimals which a numeric
         * item has no room for, and one of 39 or 40 digits cut to its first 38, or refused where all its digits are needed; any other value is
         * as it is.
         */
        CobolDescription.Value numberFor(String name, CobolDescription.Kind kind, External external, CobolDescription.Value value) {
            BigDecimal n;
            if (value.isLong()) {
                n = value.longNumber;
                if (!isOracle()) {
                    throw wrong("in the description of the input, " + CobolDescription.written(n) + " for " + name + ": " + CobolDescription.TOO_MANY_DIGITS);
                }
                if (n.precision() > 38) {
                    String why = longNotYet(kind, external);
                    if (why != null) {
                        throw wrong("not supported yet: the number " + CobolDescription.written(n) + " of " + n.precision() + " digits into " + name + ", " + why);
                    }
                    // Cut, not rounded, as the first 38 digits which Rust keeps.
                    n = n.round(new java.math.MathContext(38, java.math.RoundingMode.DOWN));
                }
            } else if (value.isNumber() && isOracle()) {
                n = value.number;
            } else {
                return value;
            }
            boolean cuts = kind.is == CobolDescription.Kind.Is.NUMBER && (external == null || external.scale == null && isNumberType(external.kind));
            return CobolDescription.Value.number(cuts ? withoutDecimals(n, kind.number) : n);
        }

        /** `Executing::host_number`: `numberFor` of a host variable. */
        CobolDescription.Value hostNumber(Host h, CobolDescription.Value value) {
            return numberFor(h.name, m.kind(h.value.place()), h.external, value);
        }

        /** `Executing::as_characters`: Pro*COBOL, a NUMBER for a character host variable is converted to its characters. */
        CobolDescription.Value asCharacters(Sql s, Host h, CobolDescription.Value given) {
            CobolDescription.Value value = hostNumber(h, given);
            if (!value.isNumber()) {
                return value;
            }
            BigDecimal n = value.number;
            if (s.oracle == null) {
                return value;
            }
            int room;
            if (h.value.isItem() && h.external == null && m.kind(h.value.item).isText()) {
                room = m.size(h.value.item);
            } else if (!h.value.isItem() && h.external == null) {
                room = m.size(h.value.text);
            } else if (h.value.isItem() && h.external != null && h.external.kind.isText() && h.external.kind != ExternalType.CHAR_Z && h.external.kind != ExternalType.STRING) {
                Integer v = h.external.kind.varying();
                room = Math.max(m.size(h.value.item) - (v == null ? 0 : v), 0);
            } else if (given.isLong()) {
                // Its first 38 digits; a numeric item keeps the sign of a number whose digits it cuts (`putHost`).
                return CobolDescription.Value.number(given.longNumber.round(new java.math.MathContext(38, java.math.RoundingMode.DOWN)));
            } else {
                return given;
            }
            try {
                return CobolDescription.Value.text(numberAsCharacters(n, room));
            } catch (CobolDescription.Why why) {
                throw wrong("not supported: the number " + CobolDescription.written(n) + " of the description of the input into " + h.name + ", which has room for " + room + " characters, as "
                        + why.getMessage() + " (Pro*COBOL Programmer's Guide 12.2, 4-8, which only shows 123456789 as 1.2E08 in 6; the same in the Precompilers "
                        + "1.8 guide and the guides of 8.0.5 to 26): " + shortly(s.text));
            }
        }

        /** `Executing::set_host` */
        void setHost(Host h, CobolDescription.Value given) {
            putHost(h, given, null);
        }

        /**
         * `Executing::keep_sign`: a number below 0 which left 0 in the DISPLAY item `p` with a sign leaves it negative, as -000
         * (design/probes/procobol-sqlca/oci-9.txt, oci-13.txt).
         */
        private void keepSign(Place p, String check) {
            CobolDescription.Kind kind = m.kind(p);
            if (kind.is != CobolDescription.Kind.Is.NUMBER || !kind.number.repr.equals("Zoned")) {
                return;
            }
            if (check == null && number(p).signum() == 0) {
                byte[] target = m.rawBytes(p);
                kind.number.putNegativeZero(target);
                m.write(p, target);
            }
        }

        /** `Executing::needs_a_sign`: ORA-24355, where `tooLargeFor` has not ended the statement. */
        private void needsASign(String name, Place p) {
            CobolDescription.Kind kind = m.kind(p);
            if (kind.is == CobolDescription.Kind.Is.NUMBER && kind.number.repr.equals("Zoned") && !kind.number.signed) {
                throw wrong("not supported: a number below 0 into " + name + ", which has no sign: Oracle ends the statement with ORA-24355, \"attempt to store a "
                        + "negative number in an Unsigned Display type\", which is done here for a query only; declare it with a sign");
            }
        }

        /**
         * `Executing::null_into`: a NULL with an indicator fills a VARCHAR2 with blanks, "If a NULL is returned, Oracle9i fills the host
         * variable with blanks" (Pro*COBOL Programmer's Guide 10.2, 4-8), and a CHARF keeps what it has (4-4); a PIC X and CHAR by PICX.
         */
        private void nullInto(Host h) {
            if (!isOracle() || !h.value.isItem() || h.handle != null || !m.kind(h.value.item).isText()) {
                return;
            }
            boolean fills = h.external == null || h.external.kind == ExternalType.CHAR ? !keepsBlanks : h.external.kind == ExternalType.VARCHAR2;
            if (fills) {
                byte[] blanks = m.rawBytes(h.value.item);
                Arrays.fill(blanks, (byte) ' ');
                m.write(h.value.item, blanks);
            }
        }

        /** `Executing::put_host`: `setHost`; `check`: see `giveAs`. */
        void putHost(Host h, CobolDescription.Value given, String check) {
            if (h.isRecord()) {
                setRecord(h, given);
                return;
            }
            // The length fields have a length, not the number of `check`.
            java.util.function.IntFunction<String> lengthCheck = n -> check == null ? null : Integer.toString(n);
            boolean isNegative = given.isNumber() && given.number.signum() < 0 || given.isLong() && given.longNumber.signum() < 0;
            CobolDescription.Value value = hostNumber(h, given);
            if (value.isText()) {
                Place place = h.value.place();
                // A PIC N host variable holds the characters, which the database gives it in the national character set (14.8.5): no
                // bytes of NLS_LANG have to be known for it, as `set_host`.
                if (m.kind(place).isNational() && h.external == null) {
                    nationalCharset(CobolDescription.isAscii(value.text), h.name);
                } else {
                    fetchedText(value, h.name);
                    if (m.kind(place).isNational()) {
                        nationalCharset(CobolDescription.isAscii(value.text), h.name);
                    }
                }
            }
            if (h.value.isItem()) {
                Place p = h.value.item;
                if (h.external != null) {
                    boolean keepsSign = isNegative && isNumberType(h.external.kind);
                    if (keepsSign) {
                        needsASign(h.name, p);
                    }
                    setExternalHost(h.name, p, h.external, value, check);
                    if (keepsSign) {
                        keepSign(p, check);
                    }
                    return;
                }
                boolean isText = m.kind(p).isText();
                if (value.isBytes() && refusesBytes && isText && !h.binary) {
                    String why = "as without PICXBINARY its page (GUID-4C913416) does not tell what a PIC X host variable gets from a binary column";
                    throw wrong(refusedAt("USQ033", "not supported: bytes of the description of the input for " + h.name + ", which is not SQL TYPE IS BINARY, " + why));
                }
                if (isNegative && isOracle()) {
                    needsASign(h.name, p);
                }
                giveAs(h.name, p, value, false, check);
                if (isNegative && isOracle()) {
                    keepSign(p, check);
                }
                return;
            }
            // A group of EXEC SQL VAR ... IS VARRAW or LONG VARRAW gets the bytes of a RAW, or those of a text as they are, and their
            // number in its length item; the rest of the data is the point USQ078, as `set_host` (Pro*COBOL Programmer's Guide 10.2,
            // 4-6, 4-7, 4-8; 23, 4.1.2.22; Table 4-9 on 4-31).
            if (h.external != null && h.external.kind.isRaw()) {
                byte[] data;
                if (value.isBytes()) {
                    data = value.bytes;
                } else if (value.isChars()) {
                    data = value.chars;
                } else if (value.isText()) {
                    data = value.text.getBytes(StandardCharsets.UTF_8);
                } else {
                    throw wrong("in the description of the input, " + h.name + " needs a text");
                }
                int cap = m.size(h.value.text);
                if (data.length > cap) {
                    throw wrong(debug(lossy(data)) + " is too long for " + h.name + ", which has " + cap + " bytes of " + h.external.kind.written);
                }
                if (check == null) {
                    varrawRest(h.name, h.value.text, 0, cap, data.length, h.external);
                }
                if (check == null && data.length > 0) {
                    m.writePart(h.value.text, 0, data);
                }
                giveAs(lengthFieldOf(h.name), h.value.length, whole(data.length), false, lengthCheck.apply(data.length));
                return;
            }
            // SQL TYPE IS VARBINARY(n) and LONG-VARBINARY(n) of OpenESQL get the bytes as they are, the rest of the data x"00", and
            // their number in the length item, as `set_host` (Variable-length Binary Strings, tvg1742952540748 of Visual COBOL 12.0,
            // GUID-F8175EF7 of 11.0). So does a group of two items at level 49 which gets a binary column (varbin-field3).
            if ((h.binary || directives != null && h.form == null && value.isBytes()) && h.external == null) {
                byte[] data;
                if (value.isBytes()) {
                    data = value.bytes;
                } else if (value.isChars()) {
                    data = value.chars;
                } else if (value.isText()) {
                    data = hostBytes(value.text, h.name);
                } else {
                    throw wrong("in the description of the input, " + h.name + " needs bytes or a text");
                }
                int cap = m.size(h.value.text);
                if (data.length > cap) {
                    throw wrong("the " + data.length + " bytes for " + h.name + " are more than the " + cap + " of its data");
                }
                if (check == null) {
                    m.writePart(h.value.text, 0, java.util.Arrays.copyOf(data, cap));
                }
                giveAs(m.name(h.value.length), h.value.length, whole(data.length), false, lengthCheck.apply(data.length));
                return;
            }
            if (!value.isText() && !value.isChars()) {
                throw wrong("in the description of the input, " + h.name + " needs a text");
            }
            giveAs(h.name, h.value.text, value, false, check);
            int n = value.isChars() ? value.chars.length : hostBytes(value.text, h.name).length;
            giveAs(lengthFieldOf(h.name), h.value.length, whole(n), false, lengthCheck.apply(n));
        }

        /** `length_field_of`: a length field in messages; its place has the name of the group. */
        static String lengthFieldOf(String name) {
            return "the length field of " + name;
        }

        /** `Executing::raw_shorter`: the point USQ070, fewer bytes than a fixed RAW or LONG RAW host variable holds. */
        Wrong rawShorter(String name, int n, int size, External e) {
            return wrong(refusedAt("USQ070", "not supported: " + n + " bytes for " + name + ", which has " + size + " bytes of " + e.kind.written
                    + ", as the Pro*COBOL Programmer's Guide (10.2, 4-6, Table 4-9 on 4-31, 4-18, 4-19) does not tell what the rest of it gets"));
        }

        /**
         * `Executing::varraw_rest`: the point USQ078, the rest of the data of a VARRAW or LONG VARRAW (`p`, its data at `offset`, of
         * `cap` bytes) after the `n` bytes it got, which no page tells (Pro*COBOL Programmer's Guide 10.2, 4-8, 4-18, 4-19; 23, 4.1.2.22,
         * 4.6.4.2): not known. The interpreter marks those bytes, so that a program which uses them ends there; Java checks marks
         * by whole fields (`Cobol.Area.text`, ledger T0326), so that a reference to the bytes it got, such as RG-ARR(1:RG-LEN), would
         * end the program too: it refuses the statement, as a compiled program does, before the host variable gets anything.
         */
        void varrawRest(String name, Place p, int offset, int cap, int n, External e) {
            if (n >= cap) {
                return;
            }
            String place = "the " + (cap - n) + " bytes of the data of " + name + " after the " + n + " which its " + e.kind.written
                    + " got, as the Pro*COBOL Programmer's Guide (10.2, 4-8, 4-18, 4-19; 23, 4.1.2.22, 4.6.4.2) does not tell what they get";
            throw wrong("not supported in Java: " + p.name + " would not be known, as it comes from " + refusedAt("USQ078", place));
        }

        /** `Executing::set_external_host`: into a host variable which EXEC SQL VAR gave an external datatype. */
        void setExternalHost(String name, Place p, External e, CobolDescription.Value given, String check) {
            // A text of the database of a character type (`Value.chars`) is its bytes; for NUMBER, VARNUM and DATE, which have their own
            // format, its characters.
            CobolDescription.Value value = numberFor(name, m.kind(p), e, given);
            if (given.isChars() && (e.kind == ExternalType.NUMBER || e.kind == ExternalType.VARNUM || e.kind == ExternalType.DATE)) {
                value = CobolDescription.Value.text(charsGot(given.chars, name));
            }
            byte[] textData = null;
            if (value.isChars()) {
                textData = value.chars;
            } else if (value.isText() && !e.kind.isRaw()) {
                textData = hostBytes(value.text, name);
            } else if (value.isText()) {
                textData = value.text.getBytes(StandardCharsets.UTF_8);
            }
            final byte[] text = textData;
            java.util.function.Function<CobolDescription.Value, byte[]> dataOf = v -> {
                if (v.isText() || v.isChars()) {
                    return text == null ? new byte[0] : text;
                }
                if (v.isBytes()) {
                    return v.bytes;
                }
                throw wrong("in the description of the input, " + name + " needs a text, not a number");
            };
            Integer prefix = e.kind.varying();
            if (prefix != null) {
                int size = m.size(p);
                if (size < prefix) {
                    throw wrong(name + " has " + size + " bytes, but " + e.kind.written + " needs at least " + (prefix + 1) + " with its length field");
                }
                int cap = size - prefix;
                byte[] data = dataOf.apply(value);
                if (data.length > cap) {
                    throw wrong(debug(lossy(data)) + " is too long for " + name + ", which has " + cap + " bytes of " + e.kind.written);
                }
                if (check != null) {
                    return;
                }
                // VARRAW and LONG VARRAW: the rest of the data after the bytes it got is the point USQ078.
                if (e.kind.isRaw()) {
                    varrawRest(name, p, prefix, cap, data.length, e);
                    byte[] known = new byte[prefix + data.length];
                    writePrefix(data.length, known, prefix, e.littlePrefix);
                    System.arraycopy(data, 0, known, prefix, data.length);
                    m.writePart(p, 0, known);
                    return;
                }
                byte fill = (byte) ' ';
                byte[] bytes = m.rawBytes(p);
                writePrefix(data.length, bytes, prefix, e.littlePrefix);
                System.arraycopy(data, 0, bytes, prefix, data.length);
                Arrays.fill(bytes, prefix + data.length, bytes.length, fill);
                m.write(p, bytes);
                return;
            }
            if (e.kind == ExternalType.STRING || e.kind == ExternalType.CHAR_Z) {
                int size = m.size(p);
                if (size == 0) {
                    throw wrong(name + " has no byte for the LOW-VALUE which " + e.kind.written + " adds");
                }
                int cap = size - 1;
                byte[] data = dataOf.apply(value);
                if (data.length > cap) {
                    throw wrong(debug(lossy(data)) + " is too long for " + name + ", which has " + cap + " bytes and one for LOW-VALUE");
                }
                if (check != null) {
                    return;
                }
                byte[] bytes = m.rawBytes(p);
                // "A NULL terminator is placed after the last character returned" (Oracle Call Interface Programmer's Guide 19, STRING), and the
                // rest stays as it was (design/probes/procobol-sqlca/oci-10.txt).
                System.arraycopy(data, 0, bytes, 0, data.length);
                bytes[data.length] = 0;
                m.write(p, bytes);
                return;
            }
            if ((e.kind == ExternalType.NUMBER || e.kind == ExternalType.VARNUM || e.kind == ExternalType.DATE) && !value.isBytes()) {
                byte[] data;
                try {
                    if (e.kind == ExternalType.DATE && value.isText()) {
                        data = oracleDateBytes(value.text);
                    } else if (e.kind == ExternalType.DATE) {
                        throw new CobolDescription.Why("a DATE needs a text, YYYY-MM-DD or YYYY-MM-DD HH:MI:SS");
                    } else if (value.isNumber()) {
                        data = oracleNumberBytes(value.number);
                    } else {
                        BigDecimal n = CobolDescription.parseDecimal(trim(value.text));
                        if (n == null) {
                            throw new CobolDescription.Why(debug(value.text) + " is not a number");
                        }
                        data = oracleNumberBytes(n);
                    }
                } catch (CobolDescription.Why why) {
                    throw wrong(name + ": " + why.getMessage());
                }
                if (e.kind == ExternalType.VARNUM) {
                    byte[] with = new byte[data.length + 1];
                    with[0] = (byte) data.length;
                    System.arraycopy(data, 0, with, 1, data.length);
                    data = with;
                }
                int size = m.size(p);
                if (data.length > size) {
                    throw wrong(name + " has " + size + " bytes, but the " + e.kind.written + " needs " + data.length);
                }
                if (e.kind == ExternalType.DATE && size != 7) {
                    throw wrong(name + " has " + size + " bytes, but a DATE has 7");
                }
                // Only the bytes of the number are put there; the rest is left as it was, with its marks.
                if (check == null) {
                    m.writePart(p, 0, data);
                }
                return;
            }
            if (e.kind.isText() || e.kind.isRaw() || e.kind == ExternalType.DATE || e.kind == ExternalType.NUMBER || e.kind == ExternalType.ROWID || e.kind == ExternalType.VARNUM) {
                byte[] bytes = m.rawBytes(p);
                int size = bytes.length;
                if (value.isBytes()) {
                    // Fewer bytes than a fixed RAW or LONG RAW holds: no page tells what the rest of it gets (`set_external_host`).
                    if (value.bytes.length < size && e.kind.isRaw()) {
                        throw rawShorter(name, value.bytes.length, size, e);
                    }
                    if (value.bytes.length != size) {
                        throw wrong(name + " has " + size + " bytes, not " + value.bytes.length);
                    }
                    if (check == null) {
                        m.write(p, value.bytes.clone());
                    }
                } else if (value.isText() || value.isChars()) {
                    byte[] data = text == null ? new byte[0] : text;
                    if (data.length > size) {
                        throw wrong(debug(value.isChars() ? shown(value.chars) : value.text) + " is too long for " + name + ", which has " + size + " bytes");
                    }
                    // A text or a column of characters of fewer bytes than a fixed RAW or LONG RAW: USQ070 too.
                    if (data.length < size && e.kind.isRaw()) {
                        throw rawShorter(name, data.length, size, e);
                    }
                    Arrays.fill(bytes, e.kind.isRaw() ? 0 : (byte) ' ');
                    System.arraycopy(data, 0, bytes, 0, data.length);
                    if (check == null) {
                        m.write(p, bytes);
                    }
                } else {
                    throw wrong(name + " needs a text, not a number");
                }
                return;
            }
            if (e.scale != null && value.isNumber()) {
                BigDecimal rounded = decimalAtScale(value.number, (int) (long) e.scale);
                if (rounded != null) {
                    giveAs(name, p, CobolDescription.Value.number(rounded), e.kind == ExternalType.UNSIGNED, check);
                    return;
                }
            }
            giveAs(name, p, value, e.kind == ExternalType.UNSIGNED, check);
        }

        /** `is_open_esql_call`: whether the query of a cursor of OpenESQL is a call of a stored procedure. */
        static boolean isOpenEsqlCall(String query) {
            String t = query.stripLeading();
            List<String> w = CobolDescription.words(t);
            return t.startsWith(":") || !w.isEmpty() && (w.get(0).equals("CALL") || w.get(0).equals("EXECSP"));
        }

        /** `result_of_call`: the name of the host variable which gets the result of such a call, or null. */
        static String resultOfCall(String query) {
            String t = query.stripLeading();
            if (t.regionMatches(true, 0, "EXECSP", 0, 6)) {
                t = t.substring(6).stripLeading();
            }
            if (!t.startsWith(":")) {
                return null;
            }
            int end = 1;
            while (end < t.length() && (Character.isLetterOrDigit(t.charAt(end)) || t.charAt(end) == '-' || t.charAt(end) == '_')) {
                end++;
            }
            return t.substring(1, end);
        }

        /** `Executing::set_by_call`: what a stored procedure sets. `false` if a NULL ends it with ORA-01405, see `give_back`. */
        boolean setByCall(Sql s, CobolDescription.Answer a) {
            // A CALL of OpenESQL with tables is for each of their rows (BKDBDBESQLS017 of Visual COBOL 11.0); a block of PL/SQL
            // of Pro*COBOL binds host tables to PL/SQL tables, also OUT and IN OUT (Pro*COBOL Programmer's Guide 10.2, 6-10
            // to 6-12, sample 9 on 6-18): so an answer sets their elements, as "NAMES(2)".
            boolean openEsql = s.openEsql != null;
            Long rows = s.rows != null && (openEsql || s.oracle != null) ? Long.valueOf(rowCount(s, null)) : null;
            List<CobolDescription.Pair<Host, CobolDescription.Value>> given = new ArrayList<>();
            java.util.Map<Host, java.util.TreeSet<Long>> elements = new java.util.IdentityHashMap<>();
            for (CobolDescription.Pair<CobolDescription.ItemName, CobolDescription.Value> set : a.sets) {
                CobolDescription.ItemName item = set.first;
                CobolDescription.Value value = set.second;
                Host element = null;
                for (Host h : s.uses) {
                    if (h.occurs != null && sameIgnoringCase(withoutColons(h.name), item.name) && item.groups.isEmpty()) {
                        element = h;
                        break;
                    }
                }
                if (rows != null && item.subscripts.size() == 1 && element != null) {
                    long i = item.subscripts.get(0);
                    if (i == 0 || i > rows) {
                        String what = openEsql ? "as the CALL is for the rows 1 to " + rows
                                : "as " + rows + " elements of the host table are passed to the block (Pro*COBOL Programmer's Guide 10.2, 6-11, 6-12)";
                        throw wrong("this cannot set " + item.text + ", " + what + ": " + shortly(s.text));
                    }
                    elements.computeIfAbsent(element, x -> new java.util.TreeSet<>()).add(i);
                    given.add(new CobolDescription.Pair<>(element.occurrence(i), value));
                    continue;
                }
                Host h = null;
                for (Host x : s.uses) {
                    if (sameIgnoringCase(withoutColons(x.name), withoutColons(item.text))) {
                        h = x;
                        break;
                    }
                }
                if (h == null) {
                    throw wrong("this cannot set " + item.text + ", as it is not one of its host variables: " + shortly(s.text));
                }
                if (h.occurs != null) {
                    String why = "an answer sets the elements of a host table of a block, as \"NAMES(1)\" (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-12), not the table itself";
                    throw wrong("not supported: an answer which sets the host table " + item.text + ", as " + why + ": " + shortly(s.text));
                }
                given.add(new CobolDescription.Pair<>(h, value));
            }
            if (s.oracle != null) {
                elementsBefore(s, elements, k -> CobolDatabase.onlyGiven(s.text, s.uses.get(k).name), given);
            }
            roundedByBlock(s.text, given);
            return giveBack(s, given);
        }

        /**
         * `Executing::elements_before`: into `given`, the elements of host tables which come back NULL with those which an answer of a block
         * of PL/SQL sets (`set`): where the block only gives the elements of a table values (`onlyGiven`), each before the last which gets
         * one (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13; measured on Oracle Database Free 23.26.4, T0656).
         */
        private static void elementsBefore(Sql s, java.util.Map<Host, java.util.TreeSet<Long>> set, java.util.function.IntPredicate onlyGiven,
                List<CobolDescription.Pair<Host, CobolDescription.Value>> given) {
            for (int k = 0; k < s.uses.size(); k++) {
                java.util.TreeSet<Long> of = set.get(s.uses.get(k));
                if (of == null || !onlyGiven.test(k)) {
                    continue;
                }
                for (long i = 1; i < of.last(); i++) {
                    if (!of.contains(i)) {
                        given.add(new CobolDescription.Pair<>(s.uses.get(k).occurrence(i), null));
                    }
                }
            }
        }

        /** `Executing::set_by_dynamic_call`: what a block of PL/SQL of dynamic SQL gives back through USING. `false` as with `setByCall`. */
        boolean setByDynamicCall(Sql s, String text, CobolDescription.Answer a) {
            List<String> inputs = binds(text).first;
            // A block with host tables, of ARRAYLEN ... EXECUTE (Pro*COBOL Programmer's Guide 10.2, 6-13): its answer sets the elements.
            Long rows = s.rows != null && s.oracle != null ? Long.valueOf(rowCount(s, null)) : null;
            List<CobolDescription.Pair<Host, CobolDescription.Value>> given = new ArrayList<>();
            java.util.Map<Host, java.util.TreeSet<Long>> elements = new java.util.IdentityHashMap<>();
            for (CobolDescription.Pair<CobolDescription.ItemName, CobolDescription.Value> set : a.sets) {
                CobolDescription.ItemName item = set.first;
                CobolDescription.Value value = set.second;
                Host element = null;
                for (Host x : s.uses) {
                    if (x.occurs != null && sameIgnoringCase(withoutColons(x.name), item.name) && item.groups.isEmpty()) {
                        element = x;
                        break;
                    }
                }
                if (rows != null && item.subscripts.size() == 1 && element != null) {
                    long i = item.subscripts.get(0);
                    if (i == 0 || i > rows) {
                        throw wrong("this cannot set " + item.text + ", as " + rows + " elements of the host table are passed to the block (Pro*COBOL Programmer's Guide 10.2, 6-11, 6-13): " + shortly(s.text));
                    }
                    elements.computeIfAbsent(element, x -> new java.util.TreeSet<>()).add(i);
                    given.add(new CobolDescription.Pair<>(element.occurrence(i), value));
                    continue;
                }
                String wanted = withoutColons(item.text);
                Host h = null;
                for (Host x : s.uses) {
                    if (sameIgnoringCase(withoutColons(x.name), wanted)) {
                        h = x;
                        break;
                    }
                }
                if (h == null) {
                    for (int i = 0; i < inputs.size(); i++) {
                        if (inputs.get(i) != null && sameIgnoringCase(inputs.get(i), wanted)) {
                            h = i < s.uses.size() ? s.uses.get(i) : null;
                            break;
                        }
                    }
                }
                if (h == null) {
                    throw wrong("this cannot set " + item.text + ", as it is not one of its host variables: " + shortly(s.text));
                }
                if (h.occurs != null) {
                    String why = "an answer sets the elements of a host table of a block, as \"INTTAB(1)\" (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13), not the table itself";
                    throw wrong("not supported: an answer which sets the host table " + item.text + ", as " + why + ": " + shortly(s.text));
                }
                given.add(new CobolDescription.Pair<>(h, value));
            }
            // The bind variables of the block, one for each appearance, are the host variables of USING in their order (9-22).
            List<String> names = CobolDatabase.boundDynamic(text).second;
            elementsBefore(s, elements, k -> k < names.size() && CobolDatabase.onlyGiven(text, names.get(k)), given);
            roundedByBlock(text, given);
            return giveBack(s, given);
        }

        /**
         * `Executing::rounded_by_block`: the numbers which a block of PL/SQL, `text`, gives to host variables of DECIMAL or DISPLAY, rounded at
         * their scale, as in the block they are a NUMBER(p,s) (PL/SQL User's Guide 10.2, 3-3; design/probes/procobol-sqlca/oci-11.txt).
         * An INTEGER is cut, and so is each number of CALL.
         */
        private void roundedByBlock(String text, List<CobolDescription.Pair<Host, CobolDescription.Value>> given) {
            List<String> w = CobolDescription.words(text);
            if (!isOracle() || !w.isEmpty() && w.get(0).equals("CALL")) {
                return;
            }
            for (int i = 0; i < given.size(); i++) {
                Host h = given.get(i).first;
                CobolDescription.Value value = given.get(i).second;
                if (value == null || !h.value.isItem() || m.kind(h.value.item).is != CobolDescription.Kind.Is.NUMBER) {
                    continue;
                }
                CobolDescription.NumberKind k = m.kind(h.value.item).number;
                if (k.repr.equals("Binary") || k.holdsBytes() || h.external != null && (h.external.scale != null || !isNumberType(h.external.kind))) {
                    continue;
                }
                BigDecimal n = value.isLong() ? value.longNumber : value.isNumber() ? value.number : null;
                BigDecimal rounded = n == null || k.scale < 0 || n.scale() <= k.scale ? null : decimalAtScale(n, k.scale);
                if (rounded != null) {
                    given.set(i, new CobolDescription.Pair<>(h, CobolDescription.Value.number(rounded)));
                }
            }
        }

        /**
         * `Executing::give_back`: what a CALL or a block of PL/SQL gives back, into its host variables, and 0 into their indicators;
         * a NULL leaves the host variable and sets its indicator to -1 (Pro*COBOL Programmer's Guide 10.2, 6-2). Without an indicator
         * it is ORA-01405 (14-30): `false`, and the others are not known. A longer text than the host variable is cut, and the indicator gets
         * its length (26, 6.1.3.2); whether that is a warning is not known (`Session.cutByBlock`).
         */
        boolean giveBack(Sql s, List<CobolDescription.Pair<Host, CobolDescription.Value>> given) {
            boolean anyNull = false;
            boolean bareNull = false;
            for (CobolDescription.Pair<Host, CobolDescription.Value> g : given) {
                anyNull |= g.second == null;
                bareNull |= g.second == null && g.first.indicator == null;
            }
            if (anyNull && s.oracle == null) {
                throw wrong("not supported: { null = true } in `sets`, which is for Pro*COBOL (Pro*COBOL Programmer's Guide 10.2, 6-2): " + shortly(s.text));
            }
            if (bareNull) {
                String why = refusedAt("USQ034", "what the other host variables of a block get when a NULL for one without an indicator ends it with ORA-01405, which the manual does not tell (Pro*COBOL Programmer's Guide 10.2, 14-30)");
                for (CobolDescription.Pair<Host, CobolDescription.Value> g : given) {
                    if (g.second == null) {
                        continue;
                    }
                    Host h = g.first;
                    if (h.value.isItem()) {
                        m.notKnown(h.value.item, why);
                    } else {
                        m.notKnown(h.value.length, why);
                        m.notKnown(h.value.text, why);
                    }
                }
                return false;
            }
            // What is refused is refused before any of them gets a value, and with the length fields as they were before the statement.
            List<CobolDescription.Pair<CobolDescription.Value, Long>> cuts = new ArrayList<>();
            for (CobolDescription.Pair<Host, CobolDescription.Value> g : given) {
                if (s.oracle == null || g.first.handle != null || g.second == null) {
                    cuts.add(null);
                    continue;
                }
                CobolDescription.Value got = asReceived(g.first, g.second);
                CobolDescription.Pair<CobolDescription.Value, Long> cut = fitted(s, g.first, got, false, true);
                if (cut != null) {
                    cutIndicated(s, g.first, cut.second, true);
                }
                putHost(g.first, cut != null ? cut.first : got, shownNumber(g.second));
                cuts.add(cut);
            }
            for (int n = 0; n < given.size(); n++) {
                Host h = given.get(n).first;
                CobolDescription.Value value = given.get(n).second;
                CobolDescription.Pair<CobolDescription.Value, Long> cut = cuts.get(n);
                if (value == null) {
                    if (putHandleValue(s, h, CobolDescription.Cell.NULL)) {
                        continue;
                    }
                    nullInto(h);
                    setPlace(h.indicator, whole(-1));
                    continue;
                }
                if (putHandleValue(s, h, CobolDescription.Cell.value(value))) {
                    continue;
                }
                if (cut != null) {
                    cutIndicated(s, h, cut.second, false);
                    setHost(h, cut.first);
                    session.cutByBlock = "a block or CALL which gave " + h.name + " a longer text than it holds: the Pro*COBOL Programmer's Guide (26, 6.1.3.2 and 6.5.2; 8.0.5, "
                            + "10.2, 12.2, 19) tells that it is cut with no exception and that the indicator gets its length, but not whether SQLWARN and "
                            + "SQLSTATE 01004 tell it: " + shortly(s.text);
                    continue;
                }
                value = asReceived(h, value);
                setHost(h, value);
                if (h.indicator != null) {
                    setPlace(h.indicator, whole(0));
                }
            }
            return true;
        }


        // -- the communications area ------------------------------------------------------------------------

        /** `Executing::map_errors`: ERRORMAP of OpenESQL. */
        void mapErrors(Sql s, CobolDescription.Ending ending) {
            if (s.errorMap == null) {
                return;
            }
            List<CobolDescription.MapRecord> records = description.errorMaps.get(s.errorMap);
            if (records == null) {
                throw wrong("the description of the input has no error map " + s.errorMap + ", which ERRORMAP names, in `error-maps`");
            }
            String state;
            if (ending.state != null) {
                state = ending.state;
            } else if (ending.code == 0) {
                state = "00000";
            } else if (ending.code == notFound(description, s)) {
                state = "02000";
            } else {
                state = null;
            }
            if (ending.code == 0 && "00000".equals(state)) {
                return;
            }
            for (CobolDescription.MapRecord r : records) {
                if (r.isFor(ending.code, state, ending.message)) {
                    ending.code = r.newCode;
                    ending.state = r.newState;
                    switch (r.message) {
                        case KEPT -> {
                        }
                        case CLEARED -> {
                            ending.message = "";
                            ending.messageNotKnown = null;
                        }
                        default -> {
                            ending.message = r.messageText;
                            ending.messageNotKnown = null;
                        }
                    }
                    return;
                }
            }
        }

        /** Why SQLERRD(3) is not known after the statement (`Rows::Unknown`), for `tell`. */
        private String unknownRows;

        /**
         * `Executing::oracle_count`: SQLERRD(3) of Pro*COBOL after a statement which does not tell it otherwise (Pro*COBOL
         * Programmer's Guide 10.2, 8-9), or null, with `unknownRows` where it is not known; the points USQ118 (after a statement
         * which failed) and USQ119 (after CALL, CREATE MATERIALIZED VIEW ... AS SELECT and EXPLAIN PLAN). After CREATE TABLE ... AS
         * SELECT it has the rows processed (README of Pro*COBOL 10.1 and 11.1, bug 414298), which only an answer tells.
         */
        Long oracleCount(Result2 result, Sql s) {
            unknownRows = null;
            if (s.oracle == null || result.count != null) {
                return null;
            }
            String text = shortly(s.text);
            // PREPARE executes a data definition statement at the database (9-4): its rows are those of that statement.
            String atPrepare = s.action.is("Prepare") && seen != null && seen.dynamic != null && parsesAtPrepare(s, seen.dynamic) && definesAtPrepare(seen.dynamic) ? seen.dynamic : null;
            if (result.ending.code >= 0 && List.of("Call", "Execute", "Prepare", "ExecuteImmediate", "ExecutePrepared").contains(s.action.kind)) {
                String whole = s.action.is("Call") || s.action.is("Execute") ? s.text : s.action.is("Prepare") ? atPrepare : seen == null ? null : seen.executes;
                if (whole != null && createsAsQuery(CobolDescription.words(whole), "TABLE")) {
                    if (result.ending.rows != null) {
                        return (long) result.ending.rows;
                    }
                    unknownRows = (result.ending.fromDatabase ? "the library of the database, which does not tell" : "the description of the input, which has no `row-count`,")
                            + " the rows which a CREATE TABLE ... AS SELECT processed (README of Pro*COBOL 10.1 and 11.1, bug 414298), for " + text;
                    return null;
                }
            }
            if (result.ending.rows != null) {
                return result.ending.code < 0 ? (long) result.ending.rows : null;
            }
            // What a prepared statement or EXECUTE IMMEDIATE executes, not `EXECUTE S USING ...`.
            boolean isDynamic = s.action.is("ExecuteImmediate") || s.action.is("ExecutePrepared");
            boolean isBlock = isPlsqlBlock(isDynamic && seen != null && seen.executes != null ? seen.executes : s.text);
            if (result.ending.code < 0) {
                boolean hasTables = s.rows != null || s.uses.stream().anyMatch(h -> h.occurs != null) || s.into.stream().anyMatch(h -> h.occurs != null);
                if (hasTables && !isBlock && !result.ending.fromDatabase) {
                    unknownRows = "the description of the input, which has no `row-count`, the rows before that of the error (Pro*COBOL Programmer's Guide 10.2, 7-6, 8-9), for " + text;
                    return null;
                }
                return rowsAt("USQ118", "not supported: the program looks at SQLERRD(3) after " + text + ", which failed with SQLCODE " + result.ending.code
                        + ", after which the guide calls it undefined (Pro*COBOL Programmer's Guide 10.2, 8-9)");
            }
            String executed;
            switch (s.action.kind) {
                case "Open", "Close":
                    return 0L;
                case "Prepare":
                    if (atPrepare == null) {
                        return 0L;
                    }
                    executed = atPrepare;
                    break;
                case "Call", "Execute":
                    if (s.action.is("Call") && isBlock) {
                        return 1L;
                    }
                    executed = s.text;
                    break;
                case "ExecuteImmediate", "ExecutePrepared":
                    if (seen == null || seen.executes == null) {
                        // PREPARE executed it, so this executes nothing (`notParsed`).
                        return s.action.is("ExecutePrepared") && session.defined.containsKey(new Key(program.source, s.action.name)) ? 0L : null;
                    }
                    executed = seen.executes;
                    break;
                default:
                    return null;
            }
            List<String> w = CobolDescription.words(executed);
            String first = w.isEmpty() ? "" : w.get(0);
            if (executed != s.text && (first.equals("BEGIN") || first.equals("DECLARE"))) {
                return 1L;
            }
            if (processesRowsNotTold(w)) {
                return rowsAt("USQ119", "not supported: the program looks at SQLERRD(3) after " + text + ", of which the guide does not say which rows count as"
                        + " processed (Pro*COBOL Programmer's Guide 10.2, 8-9)");
            }
            return List.of("CONNECT", "COMMIT", "ROLLBACK", "SAVEPOINT", "CREATE", "ALTER", "DROP", "TRUNCATE", "GRANT", "REVOKE", "COMMENT", "RENAME",
                    "ANALYZE", "AUDIT", "NOAUDIT", "ASSOCIATE", "DISASSOCIATE", "FLASHBACK", "PURGE", "LOCK", "SET").contains(first) ? 0L : null;
        }

        /** `processes_rows_not_told`: CALL, CREATE of a materialized view AS a query, EXPLAIN PLAN. */
        private static boolean processesRowsNotTold(List<String> w) {
            String first = w.isEmpty() ? "" : w.get(0);
            return first.equals("CALL") || first.equals("EXPLAIN") || createsAsQuery(w, "MATERIALIZED");
        }

        /** `creates_as_query`: CREATE of this kind of object, by the first word which names a kind, AS a query. */
        private static boolean createsAsQuery(List<String> w, String kind) {
            if (w.isEmpty() || !w.get(0).equals("CREATE")) {
                return false;
            }
            List<String> objects = List.of("TABLE", "MATERIALIZED", "VIEW", "PROCEDURE", "FUNCTION", "PACKAGE", "TRIGGER", "TYPE", "INDEX");
            String object = w.stream().filter(objects::contains).findFirst().orElse("");
            if (!object.equals(kind)) {
                return false;
            }
            for (int i = 0; i + 1 < w.size(); i++) {
                if (w.get(i).equals("AS") && List.of("SELECT", "WITH", "(").contains(w.get(i + 1))) {
                    return true;
                }
            }
            return false;
        }

        /** `Executing::rows_at`: SQLERRD(3) at a point whose accepted value is 0, or null (with `unknownRows`) where it is refused. */
        private Long rowsAt(String code, String place) {
            Unspecified.Decision d = decide(code);
            if (d == null) {
                throw wrong(refusedAt(code, place));
            }
            if (!d.accepted) {
                unknownRows = place + " (" + d.text + ")";
                return null;
            }
            // Accepted where the program does not look at it: nothing to warn about.
            if (program.uses.count || program.uses.passes || program.uses.whole) {
                noted(d);
            }
            return 0L;
        }

        /**
         * `Executing::parse_offset`: SQLERRD(5) of Pro*COBOL after the statement, if it is known (Pro*COBOL Programmer's Guide 19, 8.3.3.4
         * "Parse Error Offset", p. 8-7 and 8-8), or null where it is left as it is; the point USQ076 where the program looks at it and
         * the guides leave it open.
         */
        Long parseOffset(CobolDescription.Ending ending, Sql s) {
            boolean reads = program.uses.offset;
            boolean passes = program.uses.passes || program.uses.whole;
            String text = shortly(s.text);
            String page = "Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7";
            List<String> w = CobolDescription.words(s.text);
            String first = w.isEmpty() ? "" : w.get(0);
            boolean parses = (s.action.is("Execute") || s.action.is("Call") || s.action.is("Prepare") || s.action.is("ExecuteImmediate")
                    || s.action.is("ExecutePrepared") || s.action.is("Open")) && !List.of("CONNECT", "COMMIT", "ROLLBACK", "REQUEST").contains(first);
            if (ending.offset != null && ending.offsetIn == null) {
                // `parse-offset` of an answer, in the statement itself.
                if (ending.code >= 0 && ending.offset != 0) {
                    throw wrong("the answer gives parse-offset " + ending.offset + ", but the statement ends without an error, after which SQLERRD(5) is 0 (" + page + "): " + text);
                }
                return (long) ending.offset;
            }
            if (ending.offset != null) {
                int n = ending.offset;
                String sent = ending.offsetIn;
                String statement = parsed == null ? "" : parsed;
                boolean ascii = sent.chars().allMatch(c -> c < 0x80);
                if (sent.equals(statement) && ascii || n == 0 && !sent.isEmpty() && !statement.isEmpty() && sent.codePointAt(0) == statement.codePointAt(0)
                        || n == 0 && sent.isEmpty() && statement.isEmpty()) {
                    return (long) n;
                }
                return offsetPoint(reads || passes, "not supported: the program looks at SQLERRD(5) after " + text + ", which failed with a parse error at the offset " + n
                        + " of the text which Cobaltite gave the database, " + shortly(sent) + ", which is not the statement as the program has it, while the"
                        + " guide counts the offset in the SQL statement (" + page + ") and no guide tells the text which Pro*COBOL gives Oracle", n);
            }
            if (!parses) {
                return offsetPoint(reads || passes, "not supported: the program looks at SQLERRD(5) after " + text + ", of which the guide does not say whether Oracle parses"
                        + " it (\"Statements parsed by Pro*COBOL, such as CONNECT, FETCH, and COMMIT\", 10.2, 8-20), and so whether Oracle"
                        + " sets SQLERRD(5) (" + page + ")", 0);
            }
            if (ending.code >= 0) {
                return 0L;
            }
            if (ending.fromDatabase && ending.offsetRewritten != null && (reads || passes)) {
                return offsetUnknown("not supported in Java yet: the program looks at SQLERRD(5) after " + text + ", which failed with an error of the database, whose"
                        + " offset counts in the text which the Java runtime sent, which is not Cobaltite's own, as " + ending.offsetRewritten);
            }
            if (ending.fromDatabase) {
                return offsetPoint(reads || passes, "not supported: the program looks at SQLERRD(5) after " + text + ", which failed with an error for which the database gave"
                        + " no offset of a parse error (one of SQLLIB, of host tables or of the interpreter of PL/SQL), so that what Oracle"
                        + " stores there is not known (" + page + ")", 0);
            }
            // An answer without `parse-offset`: a defect of the description where the program looks at SQLERRD(5).
            String why = "the program uses SQLERRD(5), so the description of the input needs `parse-offset` for " + text + ", which ended with the SQLCODE " + ending.code + " (" + page + ")";
            if (reads) {
                throw wrong(why);
            }
            return offsetUnknown(why);
        }

        /** The decision at the point USQ076 (`parse_offset`): `value` where it is accepted, null (with `unknownOffset`) where it is refused. */
        private Long offsetPoint(boolean reads, String place, long value) {
            Unspecified.Decision d = decide("USQ076");
            if (d == null) {
                throw wrong(refusedAt("USQ076", place));
            }
            if (!d.accepted) {
                return offsetUnknown(place + " (" + d.text + ")");
            }
            // Accepted where the program does not look at it: nothing to warn about.
            if (reads) {
                noted(d);
            }
            return value;
        }

        /** Why SQLERRD(5) is not known after the statement (`Offset::Unknown`), for `tell`. */
        private String unknownOffset;

        private Long offsetUnknown(String why) {
            unknownOffset = why;
            return null;
        }

        /** `Executing::tell`: tells the program how a statement ended. `what` is its text. */
        void tell(Result2 result, List<String> what, Sql s, List<FlagsInDoubt> doubts) {
            CobolDescription.Ending ending = result.ending;
            SqlArea area = program.area;
            AreasUse uses = program.uses;
            boolean isNotFound = ending.code == notFound(description, s);
            if (area.code != null) {
                setPlace(area.code, whole(ending.code));
            }
            String cutByBlock = ending.code == 0 ? session.cutByBlock : null;
            // WHENEVER SQLWARNING acts whatever they are where another flag is set.
            boolean isWarned = truncated || !ending.warnings.isEmpty();
            session.flagsNotKnown = doubts.isEmpty() || isWarned ? null : doubts.get(0).why();
            String stateInDoubt = ending.state != null ? null : doubts.stream().filter(FlagsInDoubt::state).map(FlagsInDoubt::why).findFirst().orElse(null);
            if (area.state != null && cutByBlock != null && ending.state == null) {
                sqlcaNotKnown(area.state, uses.state, cutByBlock);
            } else if (area.state != null && stateInDoubt != null) {
                sqlcaNotKnown(area.state, uses.state, stateInDoubt);
            } else if (area.state != null) {
                String state;
                if (ending.state != null) {
                    state = ending.state;
                } else if (ending.code == 0 && truncated && s.oracle != null) {
                    state = "01004";
                } else if (ending.code == 0 && s.oracle != null && ending.warnings.contains(2)) {
                    // "Null value eliminated in set function", of the same table.
                    state = "01003";
                } else if (ending.code == 0 && s.oracle != null && !ending.warnings.isEmpty()) {
                    // The class "warning" of the same table, for the others.
                    state = "01000";
                } else if (ending.code == 0) {
                    state = "00000";
                } else if (isNotFound) {
                    state = "02000";
                } else {
                    state = null;
                }
                if (state != null) {
                    setPlace(area.state, CobolDescription.Value.text(state));
                } else if (uses.state) {
                    throw wrong("the program uses SQLSTATE, so the description of the input needs `sqlstate` with the SQLCODE " + ending.code + " for " + shortly(s.text));
                } else {
                    String text = shortly(s.text);
                    sqlcaNotKnown(area.state, false, ending.fromDatabase
                            ? "SQLSTATE after " + text + ", which ended with SQLCODE " + ending.code + ", for which the pages of OpenESQL give no SQLSTATE"
                            : "the description of the input, which has no `sqlstate` with the SQLCODE " + ending.code + " for " + text);
                }
            }
            boolean changesRows = !what.isEmpty() && List.of("INSERT", "UPDATE", "DELETE", "MERGE").contains(what.get(0));
            Long oracleCount = oracleCount(result, s);
            if (area.count != null && ending.rowsNotKnown != null) {
                sqlcaNotKnown(area.count, uses.count, ending.rowsNotKnown);
            } else if (area.count != null && tooManyForTables(s, ending)) {
                String why = "SQLERRD(3) after SQL-02112 of SELECT INTO host tables, which the manuals do not tell: after an error it is \"undefined\", but for one \"during a table operation\" it has the rows processed before the row of the error, and they do not tell whether SQL-02112 is such an error, nor at which row (Pro*COBOL Programmer's Guide 23, 7-6, 8-9; Programmer's Guide to the Oracle Precompilers 1.8, chapter 8, \"SQLERRD\"): " + shortly(s.text);
                sqlcaNotKnown(area.count, uses.count, refusedAt("USQ035", why));
            } else if (area.count != null && result.count != null) {
                long n = ending.rows != null ? ending.rows : result.count;
                setPlace(area.count, whole(n));
            } else if (area.count != null && oracleCount != null) {
                setPlace(area.count, whole(oracleCount));
            } else if (area.count != null && unknownRows != null) {
                sqlcaNotKnown(area.count, uses.count, unknownRows);
            } else if (area.count != null && changesRows && !s.action.is("Open")) {
                Integer count = ending.rows != null ? ending.rows : ending.code < 0 || isNotFound ? Integer.valueOf(0) : null;
                if (count != null) {
                    setPlace(area.count, whole(count));
                } else if (uses.count) {
                    throw wrong("the program uses SQLERRD, so the description of the input needs `row-count` for " + shortly(s.text));
                } else {
                    sqlcaNotKnown(area.count, false, "the description of the input, which has no `row-count` for " + shortly(s.text));
                }
            }
            if (result.hasTotal && result.total != null && uses.first) {
                String text = "the program looks at SQLERRD(1), and whether it has the rows of the result table or the high-order part of their number is not clear";
                throw wrong(text + ": " + shortly(s.text));
            } else if (result.hasTotal && result.total != null) {
                if (area.total != null) {
                    setPlace(area.total, whole(result.total));
                }
            } else if (result.hasTotal && uses.total) {
                throw wrong("the program looks at SQLERRD(1) or SQLERRD(2), and " + result.totalWhy);
            }
            // SQLERRD(1), (2), (4) and (6) of Pro*COBOL, "reserved for future use" (Programmer's Guide 19 and 23, 8.3.4.5, p. 8-9): a
            // program looks at them only where the point USQ057 is accepted, with 0 in them.
            if (uses.reserved) {
                for (Place p : area.reserved) {
                    setPlace(p, whole(0));
                }
            }
            if (area.offset != null) {
                unknownOffset = null;
                Long n = parseOffset(ending, s);
                if (n != null) {
                    setPlace(area.offset, whole(n));
                } else {
                    sqlcaNotKnown(area.offset, uses.offset, unknownOffset);
                }
            }
            if (area.message != null && ending.messageNotKnown != null) {
                sqlcaNotKnown(area.messageLength, uses.message, ending.messageNotKnown);
                sqlcaNotKnown(area.message, uses.message, ending.messageNotKnown);
            } else if (area.message != null) {
                String message = ending.message == null ? "" : ending.message;
                // Its size only: what is in it may not be known, and is replaced.
                int size = m.rawBytes(area.message).length;
                // SQLERRMC has the start of the message, and SQLERRML its length, in bytes of the character set of the client, that of
                // NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33), cut before a character (19, 8.3.4.4, 8-11).
                if (oracle) {
                    byte[] bytes = messageStart(message, size);
                    giveBytes(area.message, bytes, message);
                    setPlace(area.messageLength, whole(bytes.length));
                } else {
                    String stored = prefixBytes(message, size);
                    setPlace(area.message, CobolDescription.Value.text(stored));
                    setPlace(area.messageLength, whole(utf8Length(stored)));
                }
            }
            if (area.longMessage != null && ending.message == null && ending.messageNotKnown != null) {
                sqlcaNotKnown(area.longMessage, true, ending.messageNotKnown);
            } else if (area.longMessage != null && ending.code != 0) {
                setPlace(area.longMessage, CobolDescription.Value.text(ending.message == null ? "" : ending.message));
            }
            if (!ending.warnings.isEmpty() && s.oracle == null && s.openEsql == null) {
                throw wrong("`sqlwarn` in the description of the input is for Pro*COBOL and OpenESQL, whose flags it sets: " + shortly(s.text));
            }
            // SQLWARN5 is a flag of Pro*COBOL (8-9), and reserved in the SQLCA of OpenESQL (iaf1742952518103).
            if (ending.warnings.contains(5) && s.oracle == null) {
                throw wrong("`sqlwarn` in the description of the input has 5, which is for Pro*COBOL only: SQLWARN5 of OpenESQL is reserved (iaf1742952518103): "
                        + shortly(s.text));
            }
            if (area.warnings != null && cutByBlock != null) {
                sqlcaNotKnown(area.warnings, uses.warnings, cutByBlock);
            } else if (area.warnings != null) {
                int size = m.rawBytes(area.warnings).length;
                char[] flags = "        ".toCharArray();
                if (truncated) {
                    flags[1] = 'W';
                }
                for (int n : ending.warnings) {
                    flags[n] = 'W';
                }
                for (int i = 1; i < 8; i++) {
                    if (flags[i] == 'W') {
                        flags[0] = 'W';
                    }
                }
                for (int n : ending.warnings) {
                    if (n >= size) {
                        throw wrong("the answer sets SQLWARN" + n + ", but the SQLWARN of the program has only " + size + " flags");
                    }
                }
                String text = new String(flags, 0, Math.min(size, 8));
                setPlace(area.warnings, CobolDescription.Value.text(trimEnd(text)));
                // Those in doubt, and SQLWARN0, which any of them would set: the first says why, as for WHENEVER SQLWARNING.
                for (FlagsInDoubt d : uses.warnings || uses.whole || uses.passes ? doubts : List.<FlagsInDoubt>of()) {
                    List<Integer> marked = new ArrayList<>(d.flags());
                    if (!isWarned && d == doubts.get(0)) {
                        marked.add(0);
                    }
                    for (int n : marked) {
                        if (n < size && !ending.warnings.contains(n)) {
                            m.notKnownPart(area.warnings, n, 1, d.why());
                        }
                    }
                }
            }
        }

        // -- the statements of ANSI dynamic SQL of Pro*COBOL (sql.rs, ansi_*) ---------------------------------------

        /** `Executing::ansi_key`: the key of a descriptor in the session, by its scope and its name. */
        AnsiKey ansiKey(AnsiDescriptor d) {
            String name = dynamicText(d.name);
            if (name.indexOf('\uFFFC') >= 0) {
                throw wrong("not supported: the name of a descriptor is not known: " + name);
            }
            return new AnsiKey(d.global ? null : program.source, name);
        }

        /** `Executing::ansi_area`: the descriptor in the session. */
        AnsiArea ansiArea(AnsiKey key) {
            AnsiArea area = session.descriptors.get(key);
            if (area == null) {
                throw wrong("the descriptor " + key.name() + " is not allocated");
            }
            return area;
        }

        /** `Executing::ansi_array`: whether the descriptor was allocated for that many elements (10-7). */
        void ansiArray(AnsiArea area, long a, String what) {
            if (area.array == null) {
                throw wrong("not supported: " + what + " with FOR " + a + ", as the descriptor was allocated without FOR (Pro*COBOL Programmer's Guide 10.2, 10-7)");
            }
            if (a < 1 || a > area.array) {
                throw wrong("not supported: " + what + " with FOR " + a + ", as the descriptor was allocated for " + area.array + " (Pro*COBOL Programmer's Guide 10.2, 10-7)");
            }
        }

        /** `Executing::ansi_host_number` */
        long ansiHostNumber(Host h) {
            SqlNumber n = new SqlNumber();
            n.host = h;
            return sqlNumber(n);
        }

        /** `Executing::no_descriptor`: SQL-02145 when a descriptor of USING, INTO or DESCRIBE is not allocated, before the database is asked; null when all are. */
        Result2 noDescriptor(Sql s) {
            List<AnsiDescriptor> all = new ArrayList<>();
            for (AnsiDescriptor d : new AnsiDescriptor[] {s.usingAnsi, s.intoAnsi, s.describesAnsi}) {
                if (d != null) {
                    all.add(d);
                }
            }
            for (AnsiDescriptor d : all) {
                AnsiKey key = ansiKey(d);
                AnsiArea area = session.descriptors.get(key);
                if (area == null) {
                    return settled(-2145, null, NOT_ALLOCATED);
                }
                if (area.unsure && s.describesAnsi == null) {
                    throw wrong(afterTooFew(shortly(s.text), key.name()));
                }
                if (s.describesAnsi == null) {
                    ansiStorage(area, shortly(s.text), key.name());
                }
            }
            return null;
        }

        /** `Executing::ansi_storage`: refuses a statement whose descriptor has REF of a host variable whose storage is gone, before it does anything. */
        void ansiStorage(AnsiArea area, String statement, String name) {
            for (int i = 0; i < area.items.size(); i++) {
                AnsiEntry entry = area.items.get(i);
                Host data = entry.data == null || entry.data.values() != null ? null : entry.data.host();
                Host indicator = entry.indicator == null ? null : entry.indicator.ref();
                Host[] hosts = {data, indicator, entry.returnedLength};
                String[] items = {"DATA", "INDICATOR", "RETURNED_LENGTH"};
                for (int j = 0; j < hosts.length; j++) {
                    if (hosts[j] != null && !m.isThere(hosts[j])) {
                        throw wrong("not supported: " + statement + ", as SET DESCRIPTOR " + name + " VALUE " + (i + 1) + " REF " + items[j] + " kept the address of " + hosts[j].name
                                + ", whose storage is gone (CANCEL, or the end of the call which it was of): the FETCH or EXECUTE uses the address of the host variable"
                                + " (Pro*COBOL Programmer's Guide 10.2, 10-6), and no page says what one which leads nowhere gives");
                    }
                }
            }
        }

        /** `after_too_few`: the next use of a descriptor after SQL-02149. */
        static String afterTooFew(String statement, String name) {
            return "not supported: " + statement + ", as the last DESCRIBE into the descriptor " + name
                    + " ended with SQL-02149 (Database Error Messages 19, 154-7), and no page says what is in it then: deallocate it and allocate it WITH MAX of more items";
        }

        /**
         * `Executing::returning_into`: EXECUTE, and OPEN which executes, of a prepared statement: the items of the INTO descriptor are the host
         * variables of RETURNING, one for one (Pro*COBOL Programmer's Guide 10.2, 10-17, 10-18), and need REF DATA (10-14).
         */
        void returningInto(Sql s, String text, Long rows) {
            // What it is is not known of a text known in part.
            if (text.indexOf('\uFFFC') >= 0) {
                return;
            }
            List<String> w = CobolDescription.words(text);
            boolean changes = !w.isEmpty() && List.of("INSERT", "UPDATE", "DELETE", "MERGE").contains(w.get(0));
            List<String> outputs = changes ? bindsOf(text).outputs() : List.of();
            String what = shortly(s.text);
            if (s.intoAnsi == null) {
                if (outputs.isEmpty()) {
                    return;
                }
                throw wrong("not supported: " + what + ", as its statement has RETURNING ... INTO, whose host variables only the INTO descriptor of ANSI dynamic SQL gets (Pro*COBOL Programmer's Guide 10.2, 10-17, 10-18), and no page says what USING does with them: "
                        + shortly(text));
            }
            if (outputs.isEmpty()) {
                throw wrong("not supported: " + what + ", as INTO DESCRIPTOR is for the host variables of RETURNING of INSERT, UPDATE and DELETE (Pro*COBOL Programmer's Guide 10.2, 10-17, 10-18), and the statement has none: " + shortly(text));
            }
            if (rows != null) {
                throw wrong("not supported yet: " + what + ", as RETURNING into a descriptor is done for one row only, without FOR");
            }
            AnsiKey key = ansiKey(s.intoAnsi);
            AnsiArea area = ansiArea(key);
            if (outputs.size() != area.count) {
                throw wrong(refusedAt("USQ041", "not supported: " + shortly(text) + " has " + outputs.size() + " host variables in RETURNING, but the descriptor " + key.name() + " has COUNT " + area.count
                        + ": the manual does not tell what happens then (Pro*COBOL Programmer's Guide 10.2, 10-18)"));
            }
            for (int i = 0; i < area.items.size(); i++) {
                AnsiData data = area.items.get(i).data;
                if (data == null || data.values() != null) {
                    throw wrong("not supported: " + what + ", as VALUE " + (i + 1) + " of the descriptor " + key.name()
                            + " has no REF DATA, which RETURNING requires (Pro*COBOL Programmer's Guide 10.2, 10-14): no page says what it gives without it");
                }
                if (data.host().handle != null) {
                    throw wrong("not supported yet: " + what + ", as VALUE " + (i + 1) + " of the descriptor " + key.name() + " has REF DATA of " + data.host().name
                            + ", which is no host variable of characters or a number");
                }
            }
        }

        /** `Executing::ansi_statement`: ALLOCATE, DEALLOCATE, SET and GET DESCRIPTOR. */
        Result2 ansiStatement(Sql s) {
            Result2 ok = new Result2();
            Action a = s.action;
            AnsiKey key = ansiKey(a.descriptor);
            switch (a.kind) {
                case "AllocateDescriptor" -> {
                    // "A runtime error is generated if the descriptor has been previously allocated, but not deallocated" (10-10).
                    if (session.descriptors.containsKey(key)) {
                        return settled(-2146, null, "SQL-02146: Attempt to allocate an existing descriptor");
                    }
                    Long array = a.array == null ? null : sqlNumber(a.array);
                    if (array != null && array < 1) {
                        throw wrong("not supported: ALLOCATE DESCRIPTOR " + key.name() + " with FOR Some(" + array + "), which has to be at least 1");
                    }
                    AnsiArea area = new AnsiArea();
                    area.most = a.most;
                    area.array = array;
                    session.descriptors.put(key, area);
                    return ok;
                }
                case "DeallocateDescriptor" -> {
                    if (session.descriptors.remove(key) == null) {
                        return settled(-2145, null, NOT_ALLOCATED);
                    }
                    return ok;
                }
                case "SetDescriptor", "GetDescriptor" -> {
                    AnsiArea area = session.descriptors.get(key);
                    if (area == null) {
                        return settled(-2145, null, NOT_ALLOCATED);
                    }
                    if (area.unsure) {
                        throw wrong(afterTooFew(shortly(s.text), key.name()));
                    }
                    if (a.kind.equals("SetDescriptor")) {
                        Result2 error = ansiSet(s.oracle == null ? new OracleOptions() : s.oracle, key, area, a.set, a.descriptor.isLittle);
                        return error == null ? ok : error;
                    }
                    return ansiGet(s, key, ansiArea(key), a.get, a.descriptor.isLittle);
                }
                default -> throw new IllegalStateException("it is a statement of a descriptor");
            }
        }

        /** `Executing::ansi_set`: what SET DESCRIPTOR sets; the error it ends with, and then it sets nothing, or null. */
        Result2 ansiSet(OracleOptions o, AnsiKey key, AnsiArea area, AnsiSet set, boolean isLittle) {
            if (set.count != null) {
                long n = sqlNumber(set.count);
                // Database Error Messages 19, 154-7
                if (n < 1 || n > area.most) {
                    return settled(-2148, null, "SQL-02148: ANSI Dynamic count value out of range");
                }
                area.count = n;
                while (area.items.size() > n) {
                    area.items.remove(area.items.size() - 1);
                }
                while (area.items.size() < n) {
                    area.items.add(new AnsiEntry());
                }
                return null;
            }
            long n = sqlNumber(set.number);
            if (n < 1 || n > area.most) {
                return settled(-2147, null, VALUE_RANGE);
            }
            if (n > area.count) {
                throw wrong(refusedAt("USQ037", "not supported: SET DESCRIPTOR " + key.name() + " VALUE " + n + ", as the manual does not tell what happens when it is above COUNT " + area.count + " (Pro*COBOL Programmer's Guide 10.2, 10-11)"));
            }
            Long array = set.array == null ? null : sqlNumber(set.array);
            String what = "SET DESCRIPTOR " + key.name() + " VALUE " + n;
            if (array != null) {
                ansiArray(area, array, what);
            }
            long count = array == null ? 1 : array;
            for (AnsiSetItem i : set.items) {
                if (i.item().equals("Length") && ansiHostNumber(i.host()) == 0) {
                    return settled(-2150, null, "SQL-02150: Encountered zero length in ANSI dynamic SET statement");
                }
            }
            AnsiEntry entry = area.items.get((int) (n - 1));
            for (AnsiSetItem i : set.items) {
                Host host = i.host();
                switch (i.item()) {
                    case "Type" -> entry.kind = (int) ansiHostNumber(host);
                    case "Length" -> entry.length = ansiHostNumber(host);
                    case "Precision" -> entry.precision = ansiHostNumber(host);
                    case "Scale" -> entry.scale = ansiHostNumber(host);
                    case "NationalCharacter" -> entry.national = ansiHostNumber(host);
                    case "CharacterSetName" -> entry.characterSet = hostText(host.value);
                    case "Data" -> {
                        if (i.isRef()) {
                            entry.data = new AnsiData(m.kept(host), null);
                        } else {
                            // The values are taken as TYPE says, if it is set before DATA.
                            Host typed = ansiTyped(o, entry.kind, host, isLittle);
                            List<String> values = new ArrayList<>();
                            for (long at = 1; at <= count; at++) {
                                values.add(descriptorValue(ansiSent(o, entry.kind, typed).occurrence(at)));
                            }
                            entry.data = new AnsiData(m.kept(typed), values);
                        }
                    }
                    case "Indicator" -> {
                        if (i.isRef()) {
                            entry.indicator = new AnsiNumber(null, m.kept(host));
                        } else {
                            List<Long> values = new ArrayList<>();
                            for (long at = 1; at <= count; at++) {
                                values.add(ansiHostNumber(host.occurrence(at)));
                            }
                            entry.indicator = new AnsiNumber(values, null);
                        }
                    }
                    case "ReturnedLength" -> entry.returnedLength = m.kept(host);
                    default -> throw new IllegalStateException("the IR leaves out what cannot be set");
                }
            }
            return null;
        }

        /** `Executing::ansi_get`: what GET DESCRIPTOR gets, and how the statement ends. */
        Result2 ansiGet(Sql s, AnsiKey key, AnsiArea area, AnsiGet get, boolean isLittle) {
            OracleOptions o = s.oracle == null ? new OracleOptions() : s.oracle;
            Result2 ok = new Result2();
            if (get.count != null) {
                setHost(get.count, ansiNumber(area.count));
                return ok;
            }
            long n = sqlNumber(get.number);
            if (n < 1) {
                return settled(-2147, null, VALUE_RANGE);
            }
            // As `ansi_get`: one above WITH MAX is SQL-02147 too (Database Error Messages 19, 154-7), and "no data found", as it is above
            // COUNT (10-11): no page says which of them GET gives.
            if (n > area.most) {
                Unspecified.Decision d = decide("USQ124");
                if (d == null || !d.accepted || !d.value.equals("no-data-found")) {
                    throw wrong(refusedAtDecided("USQ124", d, "not supported: GET DESCRIPTOR " + key.name() + " VALUE " + n + ", above its WITH MAX " + area.most
                            + ": that is SQL-02147 by the Database Error Messages 19, 154-7, and \"no data found\" by the Pro*COBOL Programmer's Guide 10.2, 10-11,"
                            + " as it is above COUNT too, and no page says which"));
                }
                noted(d);
            }
            // "If item_number is greater than COUNT, the 'no data found' condition is returned" (10-11).
            if (n > area.count) {
                Result2 r = new Result2();
                r.ending.code = notFound(description, s);
                r.ending.state = "02000";
                return r;
            }
            Long array = get.array == null ? null : sqlNumber(get.array);
            if (array != null) {
                ansiArray(area, array, "GET DESCRIPTOR " + key.name() + " VALUE " + n);
            }
            long count = array == null ? 1 : array;
            AnsiEntry entry = area.items.get((int) (n - 1));
            boolean asksIndicator = get.items.stream().anyMatch(i -> i.item().equals("Indicator"));
            // As `ansi_get`: an item without DATA keeps the value of its TYPE, which is to be "the external type of your host variable"
            // (10-12); a RAW type into another host variable, or another TYPE into one of EXEC SQL VAR ... IS RAW and the like, is not told.
            if (entry.data == null && !entry.fetched.isEmpty()) {
                for (AnsiGetItem i : get.items) {
                    if (!i.item().equals("Data")) {
                        continue;
                    }
                    Host host = i.host();
                    boolean itemRaw = entry.kind != null && isRawType(o, entry.kind);
                    boolean hostRaw = host.handle == null && host.external != null && host.external.kind.isRaw();
                    if (itemRaw != hostRaw) {
                        String kind = itemRaw ? "a RAW type" : "no RAW type";
                        String takes = itemRaw ? "is no host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW" : "is a host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW";
                        throw wrong(refusedAt("USQ071", "not supported: GET DESCRIPTOR " + key.name() + " VALUE " + n + " DATA into " + host.name + ", as the item has TYPE "
                                + (entry.kind == null ? 0 : entry.kind) + ", " + kind + ", and " + host.name + " " + takes + ": the manual says that the TYPE is to be"
                                + " the external type of the host variable, but not what GET DESCRIPTOR gives otherwise (Pro*COBOL Programmer's Guide 10.2, 10-12; Table 4-9 on 4-31)"));
                    }
                }
            }
            // As `ansi_get`: RETURNED_OCTET_LENGTH is "in bytes" (10-12), but not of which character set for a value which counts in characters.
            boolean hasLength = entry.fetched.stream().limit(count).anyMatch(f -> !f.isNull() && f.returnedLength() != null);
            if (entry.isInCharacters() && hasLength && get.items.stream().anyMatch(i -> i.item().equals("ReturnedOctetLength"))) {
                throw wrong(refusedAt("USQ093", "not supported: GET DESCRIPTOR " + key.name() + " VALUE " + n + " RETURNED_OCTET_LENGTH, as the item has NATIONAL_CHARACTER 2 and no DATA: the manual says that it is the "
                        + "length in bytes (Pro*COBOL Programmer's Guide 10.2, 10-12), but not in which character set, which depends on the host variable, PIC X or PIC N "
                        + "(Pro*COBOL Developer's Guide 26, 4.10.7)"));
            }
            for (AnsiGetItem i : get.items) {
                String item = i.item();
                Host host = i.host();
                String what = ansiItemName(item) + " of VALUE " + n + " of the descriptor " + key.name();
                entry.fits(array == null ? 1 : array, what);
                for (long at = 1; at <= count; at++) {
                    Host h = host.occurs != null ? host.occurrence(at) : host;
                    String name = count > 1 ? "GET DESCRIPTOR " + key.name() + " VALUE " + n + " " + ansiItemName(item) + " of the element " + at : "GET DESCRIPTOR " + key.name() + " VALUE " + n + " " + ansiItemName(item);
                    AnsiFetched fetched = at - 1 < entry.fetched.size() ? entry.fetched.get((int) (at - 1)) : null;
                    Result2 r = ansiGetItem(s, o, entry, item, h, fetched, asksIndicator, name, isLittle);
                    if (r != null) {
                        return r;
                    }
                }
            }
            return ok;
        }

        /** `Executing::ansi_get_item`: what GET DESCRIPTOR gets for one element of an item. Not null if the statement ends so. */
        Result2 ansiGetItem(Sql s, OracleOptions o, AnsiEntry entry, String item, Host host, AnsiFetched fetched, boolean asksIndicator, String what, boolean isLittle) {
            switch (item) {
                case "Type", "Length", "OctetLength", "Precision", "Scale", "Nullable", "NationalCharacter", "InternalLength" -> {
                    Long v = switch (item) {
                        case "Type" -> entry.kind == null ? null : Long.valueOf(entry.kind);
                        case "Length" -> entry.length;
                        case "OctetLength" -> entry.octetLength;
                        case "Precision" -> entry.precision;
                        case "Scale" -> entry.scale;
                        case "Nullable" -> entry.nullable;
                        case "NationalCharacter" -> entry.national;
                        default -> entry.internalLength;
                    };
                    if (v == null) {
                        throw ansiNotSet(what);
                    }
                    setHost(host, ansiNumber(v));
                }
                case "Name", "CharacterSetName" -> {
                    String v = item.equals("Name") ? entry.name : entry.characterSet;
                    if (v == null) {
                        throw ansiNotSet(what);
                    }
                    setHost(host, CobolDescription.Value.text(v));
                }
                case "Indicator" -> {
                    long v;
                    if (fetched != null && fetched.isNull()) {
                        v = -1;
                    } else if (fetched != null) {
                        v = fetched.indicator();
                    } else if (entry.indicator == null) {
                        throw ansiNotSet(what);
                    } else if (entry.indicator.values() != null) {
                        v = entry.indicator.values().isEmpty() ? 0 : entry.indicator.values().get(0);
                    } else {
                        BigInteger k = CobolDescription.toInteger(number(ansiPlace(entry.indicator.ref(), 1)));
                        v = k == null || k.bitLength() >= 64 ? 0 : k.longValue();
                    }
                    setHost(host, ansiNumber(v));
                }
                case "Data" -> {
                    if (fetched == null) {
                        throw wrong("not supported: " + what + " before a FETCH");
                    }
                    if (fetched.isNull()) {
                        // "If data = NULL, but the indicator was not requested, an error is generated at runtime" (10-12).
                        if (!asksIndicator) {
                            return nullWithoutIndicator(s);
                        }
                    } else {
                        if (entry.data != null && entry.data.values() == null) {
                            throw wrong("not supported: " + what + ", as the item has REF DATA, which has the value in its host variable already (Pro*COBOL Programmer's Guide 10.2, 10-6)");
                        }
                        if (entry.data == null) {
                            // The value which the FETCH kept in the item, by its TYPE and LENGTH, goes into the host
                            // variable of GET as into any host variable (10-4, 10-12), cut with SQLWARN1 if it does not
                            // fit (Sample Program 12, 10-24, 10-25).
                            CobolDescription.Value v = asCharacters(s, host, asReceived(host, fetched.value()));
                            CobolDescription.Pair<CobolDescription.Value, Long> f = fitted(s, host, v, false, false);
                            if (f != null) {
                                setHost(host, f.first);
                                truncated = true;
                            } else {
                                setHost(host, v);
                            }
                            return null;
                        }
                        Host typed = ansiTyped(o, entry.kind, host, isLittle);
                        ansiExternal(o, what, typed, entry);
                        setHost(typed, asReceived(typed, fetched.value()));
                    }
                }
                case "ReturnedLength", "ReturnedOctetLength" -> {
                    if (fetched == null || fetched.isNull()) {
                        throw wrong("not supported: " + what + " before a FETCH");
                    }
                    if (fetched.returnedLength() == null) {
                        throw wrong(refusedAt("USQ038", "not supported: " + what + ", as it is undefined for fixed-length character types, and not told for others (Pro*COBOL Programmer's Guide 10.2, 10-12, 10-19)"));
                    }
                    setHost(host, ansiNumber(fetched.returnedLength()));
                }
                default -> throw new IllegalStateException(item);
            }
            return null;
        }

        /**
         * `Executing::ansi_typed`: the host variable of the DATA of an item, with the external datatype which its TYPE
         * gives it, where that has a format of bytes which PIC X(n) can hold (Pro*COBOL Programmer's Guide 10.2, 4-6 to
         * 4-8, Table 11-2 on 11-12). Others are as they were. `isLittle`: the order of the bytes of the machine
         * (`AnsiDescriptor::is_little`), in which SQLLIB reads the length field of 9, 15, 94 and 95 (19c, F.1.2,
         * GUID-5EBBE48C).
         */
        Host ansiTyped(OracleOptions o, Integer kind, Host host, boolean isLittle) {
            if (!host.value.isItem() || host.external != null || m.kind(host.value.item).is != CobolDescription.Kind.Is.TEXT) {
                return host;
            }
            // With TYPE_CODE=ANSI an Oracle type is the negative of its code (10-3).
            Integer code = kind == null ? null : o.typeCodeAnsi ? -kind : kind;
            if (code == null) {
                return host;
            }
            ExternalType external = switch (code) {
                // NUMBER (2) is PIC X(n) in Table 11-2 on 11-12: its bytes are the internal format of Oracle (4-7).
                case 2 -> ExternalType.NUMBER;
                case 9 -> ExternalType.VARCHAR;
                case 11 -> ExternalType.ROWID;
                case 12 -> ExternalType.DATE;
                case 15 -> ExternalType.VARRAW;
                case 23 -> ExternalType.RAW;
                case 24 -> ExternalType.LONG_RAW;
                case 94 -> ExternalType.LONG_VARCHAR;
                case 95 -> ExternalType.LONG_VARRAW;
                default -> null;
            };
            if (external == null) {
                return host;
            }
            // The length field of 9, 15, 94 and 95 in the order of the bytes of the machine (19c, F.1.2, GUID-5EBBE48C).
            boolean littlePrefix = external.varying() != null && isLittle;
            Host h = host.copy();
            h.external = new External();
            h.external.kind = external;
            h.external.littlePrefix = littlePrefix;
            return h;
        }

        /**
         * `Executing::ansi_sent`: the host variable of a descriptor as its value is sent: `ansiTyped`, and a PIC X whose TYPE makes it
         * VARCHAR2 (1), LONG (8) or CHARF (96), as `ansiExternal` reads TYPE, as that external datatype, so that VARCHAR2 strips the
         * trailing blanks and LONG and CHARF keep them whatever PICX says (4-23, Table 10-1 on 10-3, Table 11-2 on 11-12; T0352).
         */
        Host ansiSent(OracleOptions o, Integer kind, Host host) {
            if (!host.value.isItem() || host.external != null || !m.kind(host.value.item).isText() || kind == null) {
                return host;
            }
            Integer code;
            if (o.typeCodeAnsi && kind > 0) {
                // CHARACTER (1) of ANSI is VARCHAR2 (1) of Oracle (`ansiExternal`).
                code = kind == 1 ? 1 : null;
            } else {
                code = o.typeCodeAnsi ? -kind : kind;
            }
            ExternalType external = code == null ? null : switch (code) {
                case 1 -> ExternalType.VARCHAR2;
                case 8 -> ExternalType.LONG;
                case 96 -> ExternalType.CHAR_F;
                default -> null;
            };
            if (external == null) {
                return host;
            }
            Host h = host.copy();
            h.external = new External();
            h.external.kind = external;
            return h;
        }

        /**
         * `Executing::ansi_external`: the TYPE and the LENGTH of an item, which must be those of the host variable of
         * its data, as Table 11-2 on page 11-12 and the datatypes of chapter 4 have them.
         */
        long[] ansiExternal(OracleOptions o, String what, Host host, AnsiEntry entry) {
            if (host.external != null) {
                return ansiExternalVar(o, what, host, host.external, entry);
            }
            if (!host.value.isItem()) {
                throw wrong("not supported: " + what + ", as it is a VARCHAR, which is not supported");
            }
            Place p = host.value.item;
            int size = m.size(p);
            CobolDescription.Kind k = m.kind(p);
            boolean isText = k.isText();
            boolean isBinary = false;
            boolean isPacked = false;
            boolean isFloating = k.is == CobolDescription.Kind.Is.FLOATING;
            boolean isDisplay = false;
            if (k.is == CobolDescription.Kind.Is.NUMBER) {
                String r = k.number.repr;
                isBinary = (r.equals("Binary") || r.equals("WholeBinary") || r.equals("Native") || r.equals("Wrapped")) && k.number.scale == 0 && (size == 2 || size == 4 || size == 8);
                isPacked = r.equals("Packed");
                isDisplay = r.equals("Zoned") && "Leading".equals(k.number.place);
            }
            String no = "not supported: " + what + ", as ";
            long code;
            if (entry.kind == null) {
                if (o.typeCodeAnsi) {
                    throw wrong(no + "TYPE is not set, which TYPE_CODE=ANSI needs (Pro*COBOL Programmer's Guide 10.2, 10-3)");
                }
                if (isText) {
                    // PICX=VARCHAR2 makes PIC X VARCHAR2 (1), as it was before Pro*COBOL 8.0 (4-23, 14-25).
                    code = o.picx.equals("Varchar2") ? 1 : 96;
                } else if (isBinary) {
                    code = 3;
                } else if (isPacked) {
                    code = 7;
                } else if (isFloating) {
                    code = 4;
                } else if (isDisplay) {
                    code = 91;
                } else {
                    throw wrong(no + "TYPE is not set, and it cannot be derived from the host variable");
                }
            } else if (o.typeCodeAnsi && entry.kind > 0) {
                int c = entry.kind;
                if (c == 1 && isText) {
                    code = 1;
                } else if (c == 4 && isBinary) {
                    code = 3;
                } else if (c == 3 && isPacked) {
                    code = 7;
                } else if (c == 6 && isFloating) {
                    code = 4;
                } else if (c == 2 || c == 5 || c == 7 || c == 8 || c == 9 || c == 12) {
                    throw wrong(refusedAt("USQ039", no + "the manual does not say which COBOL datatype the ANSI type " + c + " of Table 10-1 on page 10-3 is for"));
                } else {
                    throw wrong(no + switch (c) {
                        case 1 -> "CHARACTER (1) is for a character string";
                        case 4 -> "INTEGER (4) is for a binary integer of 2, 4 or 8 bytes";
                        case 3 -> "DECIMAL (3) is for COMP-3";
                        case 6 -> "FLOAT (6) is for COMP-1 or COMP-2";
                        default -> c + " is not a type code of Table 10-1 on page 10-3";
                    });
                }
            } else {
                int c = entry.kind;
                c = o.typeCodeAnsi ? c == Integer.MIN_VALUE ? 0 : -c : c;
                // VARCHAR2 (1) for a PIC X(n) with any MODE: Table 11-2 on 11-12 tells which COBOL datatype goes with a
                // code, not which codes may be set (10-12); Sample Program 12 sets 1 for a PIC X(80) (10-22 to 10-25).
                boolean textCode = c == 1 || c == 8 || c == 11 || c == 96;
                if (textCode && isText) {
                    code = c;
                } else if (c == 3 && isBinary) {
                    code = 3;
                } else if (c == 7 && isPacked) {
                    code = 7;
                } else if (c == 4 && isFloating) {
                    code = 4;
                } else if (c == 91 && isDisplay) {
                    code = 91;
                } else {
                    throw wrong(no + switch (c) {
                        case 1, 8, 11, 96 -> "the Oracle type " + c + " is for PIC X(n) (Table 11-2 on page 11-12)";
                        case 3 -> "INTEGER (3) is for PIC S9(n) COMP or COMP-5, of 2, 4 or 8 bytes";
                        case 7 -> "DECIMAL (7) is for COMP-3";
                        case 4 -> "FLOAT (4) is for COMP-1 or COMP-2";
                        case 91 -> "DISPLAY (91) is for a number with a sign of its own before it";
                        case 2 -> "NUMBER (2) is for PIC X(n), which holds its bytes (Table 11-2 on page 11-12, 4-7)";
                        case 5, 97 -> "the Oracle type " + c + " is for an EXEC SQL VAR statement only (Table 11-2 on page 11-12)";
                        case 9, 15, 23, 24, 94, 95 -> "the Oracle type " + c + " is for the bytes of PIC X(n) (4-6 to 4-8)";
                        case 6, 12 -> "the Oracle type " + c + " has the internal format of Oracle, which no COBOL datatype has (Table 4-3 on 4-4)";
                        case 68 -> "UNSIGNED (68) is not supported (Table 11-2 on page 11-12)";
                        default -> c + " is not a type code of Table 11-2 on page 11-12";
                    });
                }
            }
            long length;
            if (entry.length != null) {
                if (entry.length != size) {
                    throw wrong(no + "LENGTH is " + entry.length + ", but the host variable has " + size + " bytes");
                }
                length = size;
            } else if (o.typeCodeAnsi) {
                throw wrong(no + "LENGTH is not set, which TYPE_CODE=ANSI needs (Pro*COBOL Programmer's Guide 10.2, 10-3)");
            } else {
                length = size;
            }
            return new long[] {code, length};
        }

        /** `Executing::ansi_external_var`: the TYPE and LENGTH of a host variable which EXEC SQL VAR gave an external datatype (4-34 to 4-36, Table 11-2 on 11-12). */
        long[] ansiExternalVar(OracleOptions o, String what, Host host, External e, AnsiEntry entry) {
            String no = "not supported: " + what + ", as ";
            long size = host.value.isItem() ? m.size(host.value.item) : m.size(host.value.length) + m.size(host.value.text);
            long prefix = host.value.isItem() ? e.kind.varying() == null ? 0 : e.kind.varying() : m.size(host.value.length);
            long effective = e.kind.varying() != null ? e.length == null ? size : e.length + prefix : e.length == null ? size : e.length;
            long code;
            if (entry.kind == null) {
                if (o.typeCodeAnsi) {
                    throw wrong(no + "TYPE is not set, which TYPE_CODE=ANSI needs (Pro*COBOL Programmer's Guide 10.2, 10-3)");
                }
                if (e.kind.code == null) {
                    throw wrong(no + "Table 4-2 gives VAR " + e.kind.written + " no code (Pro*COBOL Programmer's Guide 23)");
                }
                code = e.kind.code;
            } else if (o.typeCodeAnsi && entry.kind > 0) {
                int c = entry.kind;
                if (c == 1 && (e.kind.isText() || e.kind.isRaw())) {
                    code = 1;
                } else if (c == 4 && (e.kind == ExternalType.INTEGER || e.kind == ExternalType.UNSIGNED)) {
                    code = 3;
                } else if (c == 3 && e.kind == ExternalType.DECIMAL) {
                    code = 7;
                } else if (c == 6 && e.kind == ExternalType.FLOAT) {
                    code = 4;
                } else if (c == 2 || c == 5 || c == 7 || c == 8 || c == 9 || c == 12) {
                    throw wrong(refusedAt("USQ039", no + "the manual does not say which COBOL datatype the ANSI type " + c + " of Table 10-1 on page 10-3 is for"));
                } else {
                    throw wrong(no + switch (c) {
                        case 1 -> "CHARACTER (1) is for a character string, not for VAR " + e.kind.written;
                        case 4 -> "INTEGER (4) is for a binary integer, not for VAR " + e.kind.written;
                        case 3 -> "DECIMAL (3) is for COMP-3, not for VAR " + e.kind.written;
                        case 6 -> "FLOAT (6) is for COMP-1 or COMP-2, not for VAR " + e.kind.written;
                        default -> c + " is not a type code of Table 10-1 on page 10-3";
                    });
                }
            } else {
                int c = entry.kind;
                c = o.typeCodeAnsi ? c == Integer.MIN_VALUE ? 0 : -c : c;
                boolean compatible = e.kind.code != null && e.kind.code == c || (c == 1 || c == 8 || c == 11 || c == 96) && e.kind.isText();
                if (!compatible) {
                    throw wrong(no + "TYPE is " + c + ", which is not the external datatype " + e.kind.written + " of VAR");
                }
                code = c;
            }
            long length;
            if (entry.length != null) {
                if (entry.length != effective) {
                    throw wrong(no + "LENGTH is " + entry.length + ", but the host variable has " + effective + " bytes");
                }
                length = effective;
            } else if (o.typeCodeAnsi) {
                throw wrong(no + "LENGTH is not set, which TYPE_CODE=ANSI needs (Pro*COBOL Programmer's Guide 10.2, 10-3)");
            } else {
                length = effective;
            }
            return new long[] {code, length};
        }

        /** `Executing::ansi_values`: the values of the items of the USING descriptor, for the bind variables of a statement, by their names; null for NULL. */
        List<CobolDescription.Pair<String, String>> ansiValues(Sql s, String text, List<String> names, Long rows) {
            OracleOptions o = s.oracle == null ? new OracleOptions() : s.oracle;
            AnsiKey key = ansiKey(s.usingAnsi);
            AnsiArea area = ansiArea(key);
            if (names.size() != area.count) {
                throw wrong(refusedAt("USQ041", "not supported: " + shortly(text) + " has " + names.size() + " bind variables, but the descriptor " + key.name() + " has COUNT " + area.count + ": the manual does not tell what happens then (Pro*COBOL Programmer's Guide 10.2, 10-18)"));
            }
            List<CobolDescription.Pair<String, String>> out = new ArrayList<>();
            for (int i = 0; i < names.size(); i++) {
                AnsiEntry entry = area.items.get(i);
                String name = names.get(i);
                String what = "the DATA of VALUE " + (i + 1) + " of the descriptor " + key.name();
                if (entry.data == null) {
                    throw ansiNotSet(what);
                }
                Host host = ansiTyped(o, entry.kind, entry.data.host(), s.usingAnsi.isLittle);
                ansiExternal(o, what, host.occurrence(1), entry);
                long count;
                if (rows != null) {
                    ansiArray(area, rows, what);
                    entry.fits(rows, what);
                    count = rows;
                } else {
                    entry.fits(1, what);
                    count = 1;
                }
                for (long at = 1; at <= count; at++) {
                    String value;
                    if (entry.data.values() != null) {
                        value = at - 1 < entry.data.values().size() ? entry.data.values().get((int) (at - 1)) : null;
                    } else {
                        value = descriptorValue(ansiSent(o, entry.kind, host).occurrence(at));
                    }
                    boolean isNull;
                    if (entry.indicator == null) {
                        isNull = false;
                    } else if (entry.indicator.values() != null) {
                        isNull = at - 1 < entry.indicator.values().size() && entry.indicator.values().get((int) (at - 1)) < 0;
                    } else {
                        isNull = number(ansiPlace(entry.indicator.ref(), at)).signum() < 0;
                    }
                    String n;
                    if (name != null) {
                        n = count == 1 ? name : name + "(" + at + ")";
                    } else {
                        n = count == 1 ? "?" + (i + 1) : "?" + (i + 1) + "(" + at + ")";
                    }
                    out.add(new CobolDescription.Pair<>(n, isNull ? null : value));
                }
            }
            return out;
        }

        /** `Executing::national_fitting`: as much of a text as has `room` characters of UTF-16, and how many it has; null for no text. */
        CobolDescription.Pair<CobolDescription.Value, Integer> nationalFitting(CobolDescription.Value v, long room) {
            if (v.isText()) {
                String t = v.text;
                int end = (int) Math.min(room, t.length());
                if (end > 0 && end < t.length() && Character.isHighSurrogate(t.charAt(end - 1)) && Character.isLowSurrogate(t.charAt(end))) {
                    end--;
                }
                // Still CHAR data in the set of NLS_LANG, where it was (`Value.nlsData`).
                CobolDescription.Value cut = CobolDescription.Value.text(t.substring(0, end));
                return new CobolDescription.Pair<>(v.nlsData ? cut.inNlsLang() : cut, t.length());
            }
            if (!v.isChars()) {
                return null;
            }
            // The bytes of the character set of the client: only a code of four bytes is a surrogate pair.
            CobolDescription.Pair<String, Charset> c = CobolDescription.Value.chars(v.chars).ascii() == null ? clientCharset(false) : null;
            Charset set = c == null ? null : c.second;
            int end = 0;
            int length = 0;
            boolean fits = true;
            for (int at = 0; at < v.chars.length; ) {
                int n = codeAt(set, v.chars, at);
                at += n;
                length += n == 4 ? 2 : 1;
                fits = fits && length <= room;
                if (fits) {
                    end = at;
                }
            }
            return new CobolDescription.Pair<>(CobolDescription.Value.chars(Arrays.copyOf(v.chars, end)), length);
        }

        /** What {@code ansiLengths} finds: whether the item has a RAW type, the value cut to its LENGTH, and its characters before, for one counted in characters, the length of the value or null, and RETURNED_LENGTH, where it is told. */
        private record AnsiLengths(boolean isRaw, CobolDescription.Pair<CobolDescription.Value, Integer> national, Long text, Long returned) {
        }

        /**
         * `Executing::ansi_lengths`: LENGTH, and so the cut, the indicator and RETURNED_LENGTH, are "in characters for NCHAR, and otherwise in
         * bytes" (10-12): those of the character set of the client, but for a RAW type, whose text is taken as it is (`fitted`).
         */
        private AnsiLengths ansiLengths(AnsiEntry entry, CobolDescription.Value v, long code, long length, String of) {
            boolean isRaw = code == 15 || code == 23 || code == 24 || code == 95;
            CobolDescription.Pair<CobolDescription.Value, Integer> national = entry.isInCharacters() && !isRaw ? nationalFitting(v, length) : null;
            Long text = null;
            if (national != null) {
                text = (long) national.second;
            } else if (v.isText()) {
                byte[] utf8 = v.text.getBytes(StandardCharsets.UTF_8);
                text = (long) (isRaw || isAscii(utf8) ? utf8.length : hostBytes(v.text, of).length);
            } else if (v.isChars()) {
                // A text of the database as its bytes.
                text = (long) v.chars.length;
            } else if (v.isBytes() && isRaw) {
                // The bytes of a RAW for an item of a RAW type (`ansiRaws`), whose LENGTH is that of its data in bytes (10-12).
                text = (long) v.bytes.length;
            }
            // "It is undefined for fixed-length character types" (10-12, 10-19).
            Long returned = (code == 1 || code == 8) && text != null && text <= length ? text : null;
            return new AnsiLengths(isRaw, national, text, returned);
        }

        /** `Executing::ansi_put_rows`: puts rows into the items of the INTO descriptor. False if a NULL has no indicator, as for a host variable. */
        boolean ansiPutRows(Sql s, List<List<CobolDescription.Cell>> rows, Long array) {
            OracleOptions o = s.oracle == null ? new OracleOptions() : s.oracle;
            AnsiKey key = ansiKey(s.intoAnsi);
            AnsiArea area = ansiArea(key);
            if (array != null) {
                ansiArray(area, array, "the descriptor " + key.name());
                if (rows.size() > array) {
                    throw wrong("not supported: " + rows.size() + " rows for the descriptor " + key.name() + ", which has FOR " + array + ": " + shortly(s.text));
                }
            }
            // What the data of each item is for, which does not change from row to row.
            List<long[]> kinds = new ArrayList<>();
            for (int j = 0; j < area.items.size(); j++) {
                AnsiEntry entry = area.items.get(j);
                String what = "the DATA of VALUE " + (j + 1) + " of the descriptor " + key.name();
                if (entry.data == null) {
                    // Without DATA the value stays in the item, by its TYPE and LENGTH, set or from DESCRIBE OUTPUT, for
                    // GET DESCRIPTOR (Pro*COBOL Programmer's Guide 10.2, 10-4, 10-5); Sample Program 12 sets only TYPE and
                    // LENGTH before its FETCH (10-24).
                    if (entry.kind == null || entry.length == null) {
                        throw wrong("not supported: " + what + ", as neither DATA nor TYPE and LENGTH are set, which the FETCH needs (Pro*COBOL Programmer's Guide 10.2, 10-4)");
                    }
                    // The Oracle code, for RETURNED_LENGTH: with TYPE_CODE=ANSI the negative of one, and CHARACTER VARYING (12) is VARCHAR2 (10-3).
                    int c = entry.kind;
                    long code = !o.typeCodeAnsi ? c : c == 12 ? 1 : c < 0 ? -(long) c : 96;
                    long l = entry.length;
                    kinds.add(new long[] {code, l < 0 ? 0 : l});
                    entry.fits(array == null ? 1 : array, what);
                    continue;
                }
                Host host = ansiTyped(o, entry.kind, entry.data.host(), s.intoAnsi.isLittle);
                kinds.add(ansiExternal(o, what, host.occurrence(1), entry));
                entry.fits(array == null ? 1 : array, what);
            }
            // As for host variables: first what is refused for REF DATA in any row, up to a NULL which ends the FETCH.
            rows:
            for (int i = 0; i < rows.size(); i++) {
                List<CobolDescription.Cell> row = rows.get(i);
                if (row.size() != area.count) {
                    throw wrong("a row of " + giver() + " has " + row.size() + " values, but the descriptor " + key.name() + " has COUNT " + area.count + ": " + shortly(s.text));
                }
                for (int j = 0; j < Math.min(row.size(), area.items.size()); j++) {
                    AnsiEntry entry = area.items.get(j);
                    CobolDescription.Cell cell = row.get(j);
                    if (cell.is == CobolDescription.Cell.Is.VALUE && entry.returnedLength != null) {
                        String of = "VALUE " + (j + 1) + " of the descriptor " + key.name();
                        if (ansiLengths(entry, cell.value, kinds.get(j)[0], kinds.get(j)[1], of).returned == null) {
                            throw wrong(refusedAt("USQ038", "not supported: RETURNED_LENGTH of " + of + ", as it is undefined for fixed-length character types, and not told for others (Pro*COBOL Programmer's Guide 10.2, 10-12, 10-19)"));
                        }
                    }
                    if (cell.is == CobolDescription.Cell.Is.NULL && entry.indicator == null && entry.data != null && entry.data.values() == null && !o.unsafeNull) {
                        break rows;
                    }
                    if (cell.is == CobolDescription.Cell.Is.VALUE && entry.data != null && entry.data.values() == null) {
                        Host h = ansiTyped(o, entry.kind, entry.data.host(), s.intoAnsi.isLittle).occurrence(array != null ? i + 1 : 1);
                        // REF INDICATOR is the indicator of the host variable of REF DATA (10-6, 10-7).
                        if (entry.indicator != null && entry.indicator.ref() != null) {
                            h.indicator = ansiPlace(entry.indicator.ref(), array != null ? i + 1 : 1);
                        }
                        CobolDescription.Value got = asReceived(h, cell.value);
                        CobolDescription.Pair<CobolDescription.Value, Long> cut = fitted(s, h, got, array != null, false);
                        putHost(h, cut != null ? cut.first : got, shownNumber(cell.value));
                    }
                }
            }
            for (int i = 0; i < rows.size(); i++) {
                List<CobolDescription.Cell> row = rows.get(i);
                long at = array != null ? i + 1 : 1;
                for (int j = 0; j < row.size(); j++) {
                    AnsiEntry entry = area.items.get(j);
                    CobolDescription.Cell cell = row.get(j);
                    long code = kinds.get(j)[0];
                    long length = kinds.get(j)[1];
                    if (cell.is == CobolDescription.Cell.Is.NULL && entry.indicator == null && entry.data != null && entry.data.values() == null) {
                        // REF DATA is the host variable itself (10-6): as for one without an indicator. Any other item keeps the
                        // NULL, and only GET of its DATA without INDICATOR is the error (10-12, 10-13).
                        if (!o.unsafeNull) {
                            return false;
                        }
                        Place p = ansiPlace(entry.data.host(), at);
                        m.notKnown(p, "a NULL, which Pro*COBOL leaves as it is with UNSAFE_NULL=YES (Pro*COBOL Programmer's Guide 10.2, 5-4)");
                        ansiPut(entry, AnsiFetched.NULL, i, array != null);
                        continue;
                    }
                    switch (cell.is) {
                        case DATETIME -> throw new IllegalStateException("answers with dates are refused without OpenESQL");
                        case BOOLEAN -> throw new IllegalStateException("answers with true or false are refused for descriptors");
                        case NULL -> {
                            if (entry.data != null && entry.data.values() == null) {
                                nullInto(ansiTyped(o, entry.kind, entry.data.host(), s.intoAnsi.isLittle).occurrence(at));
                            }
                            ansiPut(entry, AnsiFetched.NULL, i, array != null);
                            if (entry.indicator != null && entry.indicator.ref() != null) {
                                setPlace(ansiPlace(entry.indicator.ref(), at), ansiNumber(-1));
                            }
                        }
                        default -> {
                            CobolDescription.Value v = cell.value;
                            String text = v.isText() ? v.text : null;
                            String of = "VALUE " + (j + 1) + " of the descriptor " + key.name();
                            AnsiLengths lengths = ansiLengths(entry, v, code, length, of);
                            boolean isRawType = lengths.isRaw;
                            boolean isRawBytes = v.isBytes() && isRawType;
                            CobolDescription.Pair<CobolDescription.Value, Integer> national = lengths.national;
                            long textLength = lengths.text == null ? 0 : lengths.text;
                            boolean isCut = textLength > length;
                            Long returnedLength = lengths.returned;
                            // Refused above where there is none.
                            if (entry.returnedLength != null) {
                                setPlace(ansiPlace(entry.returnedLength, at), ansiNumber(returnedLength));
                            }
                            if (entry.data != null && entry.data.values() == null) {
                                Host h = ansiTyped(o, entry.kind, entry.data.host(), s.intoAnsi.isLittle).occurrence(at);
                                // REF INDICATOR is the indicator of the host variable of REF DATA (10-6, 10-7).
                                if (entry.indicator != null && entry.indicator.ref() != null) {
                                    h.indicator = ansiPlace(entry.indicator.ref(), at);
                                }
                                CobolDescription.Value got = asReceived(h, v);
                                long indicated;
                                CobolDescription.Pair<CobolDescription.Value, Long> f = fitted(s, h, got, array != null, false);
                                if (f != null) {
                                    indicated = cutIndicated(s, h, f.second, false);
                                    setHost(h, f.first);
                                    truncated = true;
                                } else {
                                    setHost(h, got);
                                    indicated = 0;
                                }
                                if (h.indicator != null) {
                                    setPlace(h.indicator, ansiNumber(indicated));
                                }
                                ansiPut(entry, new AnsiFetched(false, got, indicated, returnedLength), i, array != null);
                            } else {
                                // The value is kept for GET DESCRIPTOR, cut to the length of the item.
                                CobolDescription.Value value = v;
                                if (isCut && national != null) {
                                    truncated = true;
                                    value = national.first;
                                } else if (isCut && v.isChars()) {
                                    truncated = true;
                                    value = CobolDescription.Value.chars(Arrays.copyOf(v.chars, fitting(v.chars, (int) length)));
                                } else if (isCut && isRawBytes) {
                                    truncated = true;
                                    value = CobolDescription.Value.bytes(Arrays.copyOf(v.bytes, (int) length));
                                } else if (isCut && !isRawType) {
                                    truncated = true;
                                    String cut = cutText(text, (int) length, of).first;
                                    // Still CHAR data in the set of NLS_LANG, where it was (`Value.nlsData`).
                                    value = v.nlsData ? CobolDescription.Value.text(cut).inNlsLang() : CobolDescription.Value.text(cut);
                                } else if (isCut) {
                                    int end = 0;
                                    int bytes = 0;
                                    for (int k = 0; k < text.length(); ) {
                                        int cp = text.codePointAt(k);
                                        int n = new String(Character.toChars(cp)).getBytes(StandardCharsets.UTF_8).length;
                                        if (bytes + n > length) {
                                            break;
                                        }
                                        bytes += n;
                                        k += Character.charCount(cp);
                                        end = k;
                                    }
                                    truncated = true;
                                    // Still CHAR data in the set of NLS_LANG, where it was (`Value.nlsData`).
                                    value = v.nlsData ? CobolDescription.Value.text(text.substring(0, end)).inNlsLang() : CobolDescription.Value.text(text.substring(0, end));
                                }
                                long cutFrom = isCut ? textLength : 0;
                                if (entry.indicator != null && entry.indicator.ref() != null) {
                                    putCutLength(s, ansiPlace(entry.indicator.ref(), at), of, cutFrom, false);
                                }
                                ansiPut(entry, new AnsiFetched(false, value, indicatedLength(cutFrom), returnedLength), i, array != null);
                            }
                        }
                    }
                }
            }
            return true;
        }

        /** `Executing::ansi_describe`: what DESCRIBE INPUT | OUTPUT puts into a descriptor (Pro*COBOL Programmer's Guide 10.2, 10-15, 10-16); the error it ends with, or null. */
        Result2 ansiDescribe(Sql s, AnsiDescriptor d, boolean isInput, String text, List<CobolDescription.Column> columns) {
            AnsiKey key = ansiKey(d);
            AnsiArea area = ansiArea(key);
            List<AnsiEntry> items = new ArrayList<>();
            if (isInput) {
                // "Only COUNT and NAME are implemented for bind variables in this version" (10-16).
                Binds b = bindsOf(text);
                if (!b.outputs().isEmpty() || b.strange()) {
                    throw wrong(refusedAt("USQ043", "not supported: DESCRIBE INPUT of " + shortly(text) + ", which has RETURNING ... INTO: the manual does not say whether its bind variables are those of the input descriptor (Pro*COBOL Programmer's Guide 10.2, 10-15)"));
                }
                for (String name : b.inputs()) {
                    AnsiEntry e = new AnsiEntry();
                    e.name = name;
                    items.add(e);
                }
            } else {
                if (columns == null) {
                    throw wrong("the description of the input needs an answer with `columns` for " + shortly(s.text));
                }
                for (CobolDescription.Column c : columns) {
                    CobolDescription.OracleColumn o = c.oracle;
                    if (o == null) {
                        throw wrong("the description of the input needs `oracle-type` and `oracle-length` for the column " + c.name + " of " + shortly(s.text));
                    }
                    // "The default size is set at 128" (10-20).
                    int end = 0;
                    int bytes = 0;
                    for (int k = 0; k < c.name.length(); ) {
                        int cp = c.name.codePointAt(k);
                        bytes += new String(Character.toChars(cp)).getBytes(StandardCharsets.UTF_8).length;
                        if (bytes > 128) {
                            break;
                        }
                        k += Character.charCount(cp);
                        end = k;
                    }
                    AnsiEntry e = new AnsiEntry();
                    e.kind = o.kind;
                    e.length = o.length;
                    e.octetLength = o.octetLength;
                    e.precision = o.precision;
                    e.scale = o.scale;
                    e.nullable = o.nullable;
                    e.name = c.name.substring(0, end);
                    e.characterSet = o.characterSet;
                    e.national = o.national;
                    e.internalLength = o.internalLength;
                    items.add(e);
                }
            }
            if (items.size() > area.most) {
                // SQL-02149 is of "more output items (or columns)" (Database Error Messages 19, 154-7), not of DESCRIBE INPUT.
                if (!isInput) {
                    area.unsure = true;
                    return settled(-2149, null, "SQL-02149: ANSI Dynamic insufficient item descriptor areas");
                }
                throw wrong("not supported: " + items.size() + " items for the descriptor " + key.name() + ", which has WITH MAX " + area.most + " (Pro*COBOL Programmer's Guide 10.2, 10-10)");
            }
            area.count = items.size();
            area.items = items;
            area.unsure = false;
            return null;
        }

        // -- the LOBs of Pro*COBOL (sql/lob.rs) -----------------------------------------------------------------

        /** `Executing::each_of`: the host variables of a handle which a statement is for. */
        List<Host> eachOf(Sql s, Host host) {
            if (host.occurs == null) {
                return List.of(host);
            }
            List<Host> out = new ArrayList<>();
            long n = rowCount(s, null);
            for (long i = 1; i <= n; i++) {
                out.add(host.occurrence(i));
            }
            return out;
        }

        /** `Executing::allocated`: what a new handle of ALLOCATE has. */
        void allocated(long handle, String kind) {
            switch (kind) {
                case "Blob", "Clob", "Nclob" -> {
                    // With a database it has no LOB until a statement gives it one.
                    if (lobsOnDatabase()) {
                        session.locators.put(handle, new Locator(kind, null));
                        return;
                    }
                    Lob lob = new Lob();
                    lob.units = new ArrayList<>();
                    lob.origin = "Allocated";
                    session.lobs.add(lob);
                    session.locators.put(handle, new Locator(kind, session.lobs.size() - 1));
                }
                case "Bfile" -> session.locators.put(handle, new Locator(kind, null));
                case "Rowid" -> session.rowids.put(handle, null);
                default -> {
                }
            }
        }

        /** `Executing::lob_error`: refuses what the manual calls an error without telling which. */
        Wrong lobError(Sql s, String why, String pages) {
            return wrong("not supported: " + shortly(s.text) + ", as " + why + ": the manual says that this is an error, but not which (Pro*COBOL Programmer's Guide 10.2, " + pages + ")");
        }

        /** `Executing::allocated_handle` */
        long allocatedHandle(Sql s, Host h, String kind) {
            long handle = handleOf(h);
            if (!kind.equals(session.handles.get(handle))) {
                throw wrong("not supported: " + shortly(s.text) + ", as " + h.name + " is not allocated: the manual says that it has to be, but not what happens then (Pro*COBOL Programmer's Guide 10.2, 13-5, E-7)");
            }
            return handle;
        }

        /** `Executing::handle_value`: what the database gets for a host variable of a LOB or a ROWID; null for other handles. */
        String[] handleValue(Host h) {
            String kind = h.handle;
            if (kind == null) {
                return null;
            }
            long handle = handleOf(h);
            Wrong notAllocated = wrong(h.name + " is not allocated, so it has no value");
            switch (kind) {
                case "Rowid" -> {
                    if (!session.rowids.containsKey(handle)) {
                        throw notAllocated;
                    }
                    return new String[] {session.rowids.get(handle)};
                }
                case "Blob", "Clob", "Nclob", "Bfile" -> {
                    Locator locator = session.locators.get(handle);
                    if (locator == null || !locator.kind.equals(kind)) {
                        throw notAllocated;
                    }
                    if (kind.equals("Bfile")) {
                        return new String[] {locator.file == null ? null : locator.file[0] + "/" + locator.file[1]};
                    }
                    if (locator.lob == null) {
                        return new String[] {null};
                    }
                    Lob lob = session.lobs.get(locator.lob);
                    if (lob.freed) {
                        throw wrong("the temporary LOB of " + h.name + " was freed, so it has no value");
                    }
                    if (locator.unflushed) {
                        throw wrong("not supported: " + h.name + " was written through the LOB Buffering Subsystem and not flushed: the manual says that a statement other than ASSIGN, READ and WRITE is an error then, but not which (Pro*COBOL Programmer's Guide 10.2, 13-7)");
                    }
                    if (kind.equals("Blob")) {
                        byte[] bytes = new byte[lob.units.size()];
                        for (int i = 0; i < bytes.length; i++) {
                            bytes[i] = (byte) (int) lob.units.get(i);
                        }
                        return new String[] {hex(bytes)};
                    }
                    StringBuilder text = new StringBuilder();
                    for (int u : lob.units) {
                        if (Character.isValidCodePoint(u) && !(u >= 0xD800 && u <= 0xDFFF)) {
                            text.appendCodePoint(u);
                        }
                    }
                    return new String[] {text.toString()};
                }
                default -> {
                    return null;
                }
            }
        }

        /** `Executing::put_handle_value`: what a row has into a host variable of a LOB or a ROWID; false if it is not one. */
        boolean putHandleValue(Sql s, Host h, CobolDescription.Cell cell) {
            String kind = h.handle;
            if (kind == null || !(isLob(kind) || kind.equals("Rowid"))) {
                return false;
            }
            long handle = allocatedHandle(s, h, kind);
            Locator locator = session.locators.get(handle);
            if (locator != null) {
                List<String> w = CobolDescription.words(s.text);
                boolean isSelect = !w.isEmpty() && w.get(0).equals("SELECT");
                if (locator.buffering && isSelect || locator.unflushed) {
                    throw lobError(s, "buffering is enabled for " + h.name + ", which it sets", "13-7");
                }
            }
            // With a database the LOB is that which the database keeps for the handle (`CobolDatabase.Database.fetch`).
            if (!kind.equals("Rowid") && lobsOnDatabase()) {
                Locator held = new Locator(kind, null);
                held.database = cell.is != CobolDescription.Cell.Is.NULL;
                held.of = held.database ? sessionOfStatement() : null;
                session.locators.put(handle, held);
                if (h.indicator != null) {
                    setPlace(h.indicator, whole(cell.is == CobolDescription.Cell.Is.NULL ? -1 : 0));
                }
                return true;
            }
            CobolDescription.Value value;
            switch (cell.is) {
                case NULL -> value = null;
                case VALUE -> value = cell.value;
                case DATETIME -> throw new IllegalStateException("answers with dates are refused without OpenESQL");
                default -> throw wrong("in the description of the input, " + h.name + " is a locator, which true or false is not for");
            }
            if (kind.equals("Rowid")) {
                String rowid;
                if (value == null) {
                    rowid = null;
                } else if (value.isText()) {
                    rowid = value.text;
                } else if (value.isChars()) {
                    // A ROWID which the database gave as CHAR data is ASCII (SQL Language Reference 23, "ROWID Pseudocolumn").
                    rowid = value.ascii();
                    if (rowid == null) {
                        throw wrong("not supported: the ROWID " + value.debug().substring("Chars(".length(), value.debug().length() - 1) + " for " + h.name + ", which is not ASCII");
                    }
                } else {
                    throw wrong("in the description of the input, the ROWID for " + h.name + " needs a text");
                }
                session.rowids.put(handle, rowid);
            } else if (kind.equals("Bfile")) {
                String[] file;
                if (value == null) {
                    file = null;
                } else if (value.isText() && value.text.indexOf('/') >= 0) {
                    int slash = value.text.indexOf('/');
                    file = new String[] {value.text.substring(0, slash), value.text.substring(slash + 1)};
                } else {
                    throw wrong("in the description of the input, the BFILE for " + h.name + " needs a text \"directory/filename\"");
                }
                Locator l = new Locator(kind, null);
                l.file = file;
                l.of = file != null ? sessionOfStatement() : null;
                session.locators.put(handle, l);
            } else {
                Integer lob;
                if (value == null) {
                    lob = null;
                } else {
                    List<Integer> units = unitsOf(kind, value);
                    if (units == null) {
                        String what = kind.equals("Blob") ? "a text or bytes" : "a text";
                        throw wrong("in the description of the input, the " + kindName(kind) + " for " + h.name + " needs " + what);
                    }
                    List<String> w = CobolDescription.words(s.text);
                    boolean locked = CobolDatabase.isForUpdate(s.text) || !w.isEmpty() && (w.get(0).equals("INSERT") || w.get(0).equals("UPDATE"));
                    Lob l = new Lob();
                    l.units = units;
                    l.origin = "Table";
                    l.session = sessionOfStatement();
                    l.ended = session.transactions.getOrDefault(l.session, 0L);
                    l.locked = locked;
                    session.lobs.add(l);
                    lob = session.lobs.size() - 1;
                }
                Locator l = new Locator(kind, lob);
                l.of = lob != null ? sessionOfStatement() : null;
                session.locators.put(handle, l);
            }
            if (h.indicator != null) {
                setPlace(h.indicator, whole(value != null ? 0 : -1));
            }
            return true;
        }

        /** `Executing::before_commit`: all LOBs of the session must be closed, and what was written through the buffers flushed. */
        void beforeCommit(Sql s) {
            if (lobIsOpen()) {
                throw lobError(s, "a LOB is open", "13-9");
            }
            String of = sessionOfStatement();
            if (session.locators.values().stream().anyMatch(l -> l.unflushed && of.equals(l.writtenIn))) {
                throw lobError(s, "a LOB was written through the LOB Buffering Subsystem and not flushed", "13-7");
            }
        }

        /** `Executing::lob_is_open`: in the session of the statement. */
        boolean lobIsOpen() {
            String of = sessionOfStatement();
            return session.lobs.stream().anyMatch(l -> l.open != null && of.equals(l.openedIn));
        }

        /** `Executing::transaction_ended` */
        void transactionEnded(String database, boolean rollsBack) {
            String of = fileSession(database);
            session.locksMaybe.remove(of);
            session.transactions.merge(of, 1L, Long::sum);
            if (rollsBack) {
                for (Lob lob : session.lobs) {
                    if (of.equals(lob.openedIn)) {
                        lob.open = null;
                    }
                }
            }
        }

        /** `Executing::lock_may_be_held`: a statement of the session of the statement may have locked rows (T0508). */
        void lockMayBeHeld() {
            session.locksMaybe.add(sessionOfStatement());
        }

        /** `Executing::file_session`: the session of the database of the statement, by its runtime context and AT. */
        String fileSession(String database) {
            // AT takes a name in upper and lower case as the same (`sameConnection`).
            return context + (database == null ? "" : "\u0000" + database.toUpperCase(java.util.Locale.ROOT));
        }

        /**
         * `Executing::locator_of_session`: refuses a locator which a statement in another session of the database got (Pro*COBOL Programmer's
         * Guide 10.2, 13-3, 13-7). What ALLOCATE alone gave is of no session.
         */
        void locatorOfSession(Sql s, Host h) {
            if (h.handle == null || !isLob(h.handle)) {
                return;
            }
            Locator x;
            try {
                x = session.locators.get(handleOf(h));
            } catch (Wrong e) {
                return;
            }
            String here = sessionOfStatement();
            if (x == null || x.of == null || x.of.equals(here)) {
                return;
            }
            String there = connectionOf(x.of);
            String now = connectionOf(here);
            if (!x.of.split("\u0000", 2)[0].equals(here.split("\u0000", 2)[0])) {
                there += " of another runtime context";
                now += " of this one";
            }
            throw wrong("not supported: " + shortly(s.text) + ", as " + h.name + " has a locator which was got at " + there + ", and the statement is at " + now
                    + ": a locator is not for another session, and LOBs of another connection are not supported (Pro*COBOL Programmer's Guide 10.2, 13-3, 13-7)");
        }

        private static String connectionOf(String session) {
            int name = session.indexOf('\u0000');
            return name < 0 ? "the default connection" : "the connection " + session.substring(name + 1);
        }

        /**
         * `Executing::locators_of_session`: the same for the host variables which a statement reads. A block of PL/SQL and CALL may set each of
         * theirs, so they are not looked at.
         */
        void locatorsOfSession(Sql s, String text, Long rows) {
            if (setsItsHosts(s.text) || text != null && setsItsHosts(text) || s.action.is("Call")) {
                return;
            }
            int read = text != null && !s.uses.isEmpty() ? Math.min(binds(text).first.size(), s.uses.size()) : s.uses.size();
            List<Host> all = new ArrayList<>(s.uses.subList(0, read));
            if (s.action.is("Open") && s.uses.isEmpty() && cursor().query.prepared == null) {
                all.addAll(cursor().query.uses);
            }
            for (Host h : all) {
                if (h.handle == null || h.occurs == null) {
                    locatorOfSession(s, h);
                    continue;
                }
                for (long n = 1; n <= (rows == null ? h.occurs : Math.min(rows, h.occurs)); n++) {
                    locatorOfSession(s, h.occurrence(n));
                }
            }
        }

        private static boolean setsItsHosts(String text) {
            List<String> w = CobolDescription.words(text);
            return isPlsqlBlock(text) || !w.isEmpty() && w.get(0).equals("CALL");
        }

        /** `Executing::session_of_lob`: of a table that in which the LOB was got, else that of the statement. */
        String sessionOfLob(int i) {
            Lob lob = session.lobs.get(i);
            return lob.origin.equals("Table") ? lob.session : sessionOfStatement();
        }

        /** `Executing::session_of_statement` */
        String sessionOfStatement() {
            return fileSession(this.at == null ? null : this.at[1]);
        }

        /**
         * `Executing::session_changed`: a session of the database began ({@code Began}, CONNECT), ended ({@code Ended}, COMMIT or
         * ROLLBACK ... RELEASE) or may have been replaced ({@code Maybe}, REQUEST BEGIN): FILE CLOSE ALL gives ORA-22289 only in a
         * session in which no BFILE was opened (measured, T0471); after RELEASE until CONNECT each statement which needs a session is USQ067 (`loggedOff`).
         */
        void sessionChanged(String database, String change) {
            String key = fileSession(database);
            boolean opened = session.filesOpened.remove(key);
            switch (change) {
                case "Began" -> {
                    session.filesUnknown.remove(key);
                    session.filesReleased.remove(key);
                }
                case "Ended" -> {
                    session.filesUnknown.remove(key);
                    session.filesReleased.add(key);
                }
                default -> {
                    if (opened) {
                        session.filesUnknown.add(key);
                    }
                }
            }
        }

        // -- the statements of LOBs (sql/lob.rs) ---------------------------------------------------------------

        /** The most LOBs which may be open at once (13-14). */
        static final int OPEN_LOBS = 32;
        /** The most BFILEs: the default of SESSION_MAX_OPEN_FILES. */
        static final int OPEN_FILES = 10;
        /** The longest alias of a DIRECTORY and FILENAME (13-13). */
        static final int ALIAS = 30;
        static final int FILENAME = 255;
        /** Amounts and offsets are from 0 to 4 gigabytes (13-7). */
        static final long MOST = 4L * 1024 * 1024 * 1024;

        /** `filler`: what fills a gap in a LOB, and what ERASE writes: zero bytes or spaces (13-10, 13-12). */
        static int filler(String kind) {
            return kind.equals("Blob") ? 0 : ' ';
        }

        /** `write_at`: writes `units` at the offset `at` (from 1), with fillers before them if it is after the end. */
        static void writeAt(List<Integer> data, long at, List<Integer> units, int fill) {
            int start = (int) (at - 1);
            while (data.size() < start + units.size()) {
                data.add(fill);
            }
            for (int i = 0; i < units.size(); i++) {
                data.set(start + i, units.get(i));
            }
        }

        static Host role(LobStatement l, String role) {
            for (LobHost h : l.hosts) {
                if (h.role().equals(role)) {
                    return h.host();
                }
            }
            return null;
        }

        /** `Executing::lob_number`: an amount, an offset or a length: from 0 to 4 gigabytes (13-7). */
        long lobNumber(Sql s, Host h) {
            BigInteger n = CobolDescription.toInteger(number(h.value.item));
            if (n == null || n.signum() < 0 || n.compareTo(BigInteger.valueOf(MOST)) > 0) {
                throw lobError(s, h.name + " is not from 0 to 4 gigabytes", "13-7");
            }
            return n.longValue();
        }

        /** `Executing::offset`: an offset, 1 if it is not given (13-8). */
        long offset(Sql s, Host h) {
            if (h == null) {
                return 1;
            }
            long n = lobNumber(s, h);
            if (n == 0) {
                throw lobError(s, "the offset " + h.name + " is 0, and the first position is 1", "13-10, 13-15");
            }
            return n;
        }

        void putNumber(Host h, long n) {
            setPlace(h.value.item, whole(n));
        }

        /** `Executing::locator`: the handle of a locator, which must be allocated. */
        long locator(Sql s, Host h) {
            return allocatedHandle(s, h, h.handle);
        }

        /** `Executing::internal`: the LOB of a locator of an internal LOB, which must be initialized and valid. */
        int internal(Sql s, Host h, String what) {
            long handle = locator(s, h);
            if (h.handle.equals("Bfile")) {
                throw lobError(s, h.name + " is a BFILE, which " + what + " is not for", "13-8 to 13-17");
            }
            Integer i = session.locators.get(handle).lob;
            if (i == null) {
                throw lobError(s, "the LOB of " + h.name + " is not initialized", "13-10, 13-15");
            }
            Lob lob = session.lobs.get(i);
            if (lob.freed) {
                throw lobError(s, "the temporary LOB of " + h.name + " was freed", "13-13");
            }
            if (lob.origin.equals("Table") && session.transactions.getOrDefault(lob.session, 0L) != lob.ended) {
                throw wrong("not supported: " + shortly(s.text) + ", as the LOB of " + h.name + " is of a table, and the transaction in which it was got ended: the manual says that its locator is then not for it, but not what happens (Pro*COBOL Programmer's Guide 10.2, 13-3)");
            }
            return i;
        }

        /**
         * `Executing::changed_by_none`: the target of COPY or LOAD of an amount of 0, which the database refuses with ORA-21560 before it
         * looks at the lock of the row or at a LOB opened READ ONLY (DBMS_LOB GUID-092C14BA, GUID-25F5EE35; measured, T0481). What
         * ALLOCATE made empty is still refused (USQ004).
         */
        int changedByNone(Sql s, Host h, String what) {
            int i = internal(s, h, what);
            if (session.lobs.get(i).origin.equals("Allocated")) {
                throw wrong(refusedAt("USQ004", "not supported: " + shortly(s.text) + ", as the LOB of " + h.name + " is the empty one which ALLOCATE gave, which is of no table: the manual does not say whether it can be changed (Pro*COBOL Programmer's Guide 10.2, 13-5)"));
            }
            return i;
        }

        /** `Executing::changed`: the same, for a statement which changes the LOB (13-5, 13-14). */
        int changed(Sql s, Host h, String what) {
            int i = changedByNone(s, h, what);
            Lob lob = session.lobs.get(i);
            if (lob.origin.equals("Table") && !lob.locked) {
                throw wrong("not supported: " + shortly(s.text) + ", as the row of the LOB of " + h.name + " is not locked, which the statement which got it does by FOR UPDATE: the manual says that it must be, but not what happens else (Pro*COBOL Programmer's Guide 10.2, 13-5)");
            }
            if (Boolean.FALSE.equals(lob.open)) {
                throw lobError(s, "the LOB of " + h.name + " is open READ ONLY", "13-15");
            }
            return i;
        }

        /**
         * `Executing::copied_into`: the target {@code i} of COPY or LOAD of more than 0, after {@code changedByNone} (T0508). A LOB of a table
         * opened READ ONLY is the point USQ060 (ORA-22294 measured), one whose row is not locked USQ061 (ORA-22920), the mode first; a
         * temporary LOB opened READ ONLY is USQ062 (ORA-24823); a row which another statement of the session's transaction may have locked is refused at every level.
         * Null: nothing stops it.
         */
        Result2 copiedInto(Sql s, Host h, int i) {
            Result2 temporary = temporaryReadOnly(s, h, i);
            if (temporary != null) {
                return temporary;
            }
            Lob lob = session.lobs.get(i);
            boolean readOnly = Boolean.FALSE.equals(lob.open);
            boolean unlocked = lob.origin.equals("Table") && !lob.locked;
            if (!readOnly && !unlocked) {
                return null;
            }
            String why = readOnly ? "the LOB of " + h.name + " is open READ ONLY" : "the row of the LOB of " + h.name + " is not locked";
            if (!readOnly && session.locksMaybe.contains(lob.session)) {
                throw wrong("not supported: " + shortly(s.text) + ", as " + why + " by the statement which got it, but another statement of the transaction may have locked it, and the database looks at the lock of the row when the LOB is written, whichever statement took it (measured on Oracle Database Free 23.26.4): whether it is locked only the database knows");
            }
            if (readOnly) {
                String place = "not supported: " + shortly(s.text) + ", as " + why + ": the manual says that this is an error, but not which (Pro*COBOL Programmer's Guide 10.2, 13-15)";
                noted(measuredLob("USQ060", decide("USQ060"), place, "ora-22294", READ_ONLY_WRITTEN));
                return oracleEnding(22294, READ_ONLY_WRITTEN);
            }
            String place = "not supported: " + shortly(s.text) + ", as " + why + ", which the statement which got it does by FOR UPDATE: the manual says that it must be, but not what happens else (Pro*COBOL Programmer's Guide 10.2, 13-5)";
            noted(measuredLob("USQ061", decide("USQ061"), place, "ora-22920", NOT_LOCKED));
            return oracleEnding(22920, NOT_LOCKED);
        }

        /** `lob::cannot_lock`: a statement, by its words, which cannot lock rows (T0508). */
        static boolean cannotLock(List<String> what) {
            if (what.isEmpty()) {
                return false;
            }
            boolean forUpdate = false;
            for (int k = 0; k + 1 < what.size(); k++) {
                forUpdate |= what.get(k).equals("FOR") && what.get(k + 1).equals("UPDATE");
            }
            return switch (what.get(0)) {
                case "SELECT" -> !forUpdate;
                case "FETCH", "CLOSE", "LOB", "ALLOCATE", "FREE", "CONNECT", "COMMIT", "ROLLBACK", "SAVEPOINT", "DESCRIBE", "PREPARE" -> true;
                default -> false;
            };
        }

        /**
         * `Executing::opened_without_transaction`: OPEN READ WRITE of the LOB {@code i} of a table whose row the statement which got it did not
         * lock: ORA-22292 when no statement since the transaction ended may lock rows (Database Error Messages 19, 84-11; measured, T0523), else
         * refused at every level. Null: nothing stops it.
         */
        Result2 openedWithoutTransaction(Sql s, Host h, int i) {
            Lob lob = session.lobs.get(i);
            if (!lob.origin.equals("Table") || lob.locked) {
                return null;
            }
            if (session.locksMaybe.contains(lob.session)) {
                throw wrong("not supported: " + shortly(s.text) + ", as the row of the LOB of " + h.name + " is not locked by the statement which got it, and the database opens a LOB READ WRITE only in a transaction which changed or locked a row (Database Error Messages 19, 84-11; measured on Oracle Database Free 23.26.4): another statement of the transaction may have, but whether it did only the database knows");
            }
            return documentedBy(s, 22292, NO_TRANSACTION, "Database Error Messages 19, 84-11");
        }

        /** `Executing::temporary_read_only`: a temporary LOB opened READ ONLY, into which COPY or LOAD writes, the point USQ062 (13-15; ORA-24823 measured, T0508). */
        Result2 temporaryReadOnly(Sql s, Host h, int i) {
            Lob lob = session.lobs.get(i);
            if (!Boolean.FALSE.equals(lob.open) || !lob.origin.equals("Temporary")) {
                return null;
            }
            String place = "not supported: " + shortly(s.text) + ", as the temporary LOB of " + h.name + " is open READ ONLY: the manual says that this is an error, but not which (Pro*COBOL Programmer's Guide 10.2, 13-15)";
            noted(measuredLob("USQ062", decide("USQ062"), place, "ora-24823", TEMPORARY_READ_ONLY));
            return oracleEnding(24823, TEMPORARY_READ_ONLY);
        }

        /** `Executing::not_buffered`: only ASSIGN, READ and WRITE work with a locator for which buffering is enabled (13-7). */
        void notBuffered(Sql s, Host h, long handle) {
            Integer lob = session.locators.get(handle).lob;
            boolean other = lob != null && session.locators.values().stream().anyMatch(l -> l.buffering && java.util.Objects.equals(l.lob, lob));
            if (session.locators.get(handle).buffering || other) {
                throw lobError(s, "buffering is enabled for " + h.name + " or for its LOB", "13-7");
            }
        }

        /** `Executing::file`: the file of an initialized BFILE, and the BFILE of the description if it is there. */
        CobolDescription.Bfile file(Sql s, Host h, long handle, String[] names) {
            String[] f = session.locators.get(handle).file;
            if (f == null) {
                throw lobError(s, "the BFILE of " + h.name + " is not initialized", "13-14, 13-15");
            }
            names[0] = f[0];
            names[1] = f[1];
            for (CobolDescription.Bfile b : description.bfiles) {
                if (b.directory().equals(f[0]) && b.filename().equals(f[1])) {
                    return b;
                }
            }
            return null;
        }

        /** `Executing::buffer_room`: the length of the buffer of READ and WRITE in bytes (13-16). */
        int bufferRoom(Sql s, LobStatement l, Host buffer) {
            int room;
            if (!buffer.value.isItem()) {
                room = m.size(buffer.value.text);
            } else {
                int size = m.size(buffer.value.item);
                Integer k = buffer.external == null ? null : buffer.external.kind.varying();
                room = size - Math.min(k == null ? 0 : k, size);
            }
            Host h = role(l, "Length");
            if (h == null) {
                return room;
            }
            long n = lobNumber(s, h);
            if (n > room) {
                throw wrong("not supported: " + shortly(s.text) + ", as WITH LENGTH " + h.name + " is " + n + ", but " + buffer.name + " has " + room + " bytes");
            }
            return (int) n;
        }

        /** `Executing::buffer_data`: the data in the buffer of WRITE. */
        List<Integer> bufferData(Sql s, LobStatement l, Host buffer, String kind) {
            boolean given = role(l, "Length") != null;
            int room = bufferRoom(s, l, buffer);
            byte[] bytes;
            if (!buffer.value.isItem()) {
                // `buffer_bytes`: the bytes of the VARCHAR as far as its length, as they are (12.2, 4-33), after
                // `hostText` has checked them; not its characters encoded again.
                if (given) {
                    bytes = m.bytesPart(buffer.value.text, 0, room);
                } else {
                    hostText(buffer.value, true);
                    bytes = m.bytesPart(buffer.value.text, 0, CobolDescription.toInteger(number(buffer.value.length)).intValue());
                }
            } else if (buffer.external != null) {
                Integer v = buffer.external.kind.varying();
                int k = v == null ? 0 : v;
                bytes = given || k == 0 ? m.bytesPart(buffer.value.item, k, room) : externalData(buffer, buffer.external).first;
            } else {
                bytes = m.bytesPart(buffer.value.item, 0, room);
            }
            List<Integer> out = new ArrayList<>();
            if (kind.equals("Blob")) {
                for (byte b : bytes) {
                    out.add(b & 0xFF);
                }
                return out;
            }
            // In the character set of the client (Pro*COBOL Programmer's Guide 12.2, 4-33). Pro*COBOL sends the bytes of a CLOB as they
            // are, also those which are no character of the set (as `buffer_data` of Rust does where they go as they are, `exact`), but the
            // JDBC driver takes a CLOB only as characters.
            if (kind.equals("Clob") && exact() && !isAscii(bytes)) {
                CobolDescription.Pair<String, Charset> c = clientCharset(false);
                try {
                    c.second.decodeSent(bytes);
                } catch (CobolDescription.Why why) {
                    throw wrong("not supported in Java: " + shortly(s.text) + ", as " + buffer.name + " has bytes which are no character of " + c.first
                            + " (" + why.getMessage() + "), which Pro*COBOL sends to the CLOB as they are, which the JDBC driver takes only as characters "
                            + "(Clob.setString; JDBC Developer's Guide 19, 4.4.3, GUID-CFA6BCB6)");
                }
            }
            charsSent(bytes, buffer.name).codePoints().forEach(out::add);
            return out;
        }

        /** `Executing::put_buffer`: puts what READ read into the buffer. */
        void putBuffer(Host buffer, byte[] data, boolean isText) {
            int n = data.length;
            if (!buffer.value.isItem()) {
                m.writePart(buffer.value.text, 0, Arrays.copyOf(data, n));
                setPlace(buffer.value.length, whole(n));
                return;
            }
            Place p = buffer.value.item;
            Integer v = buffer.external == null ? null : buffer.external.kind.varying();
            int k = v == null ? 0 : v;
            byte[] bytes = m.rawBytes(p);
            if (k > 0) {
                writePrefix(n, bytes, k, buffer.external != null && buffer.external.littlePrefix);
            }
            System.arraycopy(data, 0, bytes, k, n);
            if (isText && k == 0) {
                Arrays.fill(bytes, k + n, bytes.length, (byte) ' ');
            }
            // Only what is put there is known: the rest of the buffer of a BLOB stays as it is.
            m.writePart(p, 0, isText && k == 0 ? bytes : Arrays.copyOf(bytes, k + n));
        }

        /** `Executing::lob_statement`: the statements of LOBs (13-8 to 13-19). */
        Result2 lobStatement(Sql s) {
            LobStatement l = s.action.lob;
            Host source = role(l, "Source");
            Host target = role(l, "Target");
            // Locators of different databases cannot be mixed (13-7).
            List<String> databases = new ArrayList<>();
            for (Host h : new Host[] {source, target}) {
                if (h == null) {
                    continue;
                }
                long handle;
                try {
                    handle = handleOf(h);
                } catch (Wrong e) {
                    continue;
                }
                Locator x = session.locators.get(handle);
                if (x != null && x.of != null) {
                    databases.add(x.of);
                }
            }
            for (int i = 1; i < databases.size(); i++) {
                if (!java.util.Objects.equals(databases.get(i - 1), databases.get(i))) {
                    throw lobError(s, "its locators are of different databases", "13-7");
                }
            }
            // Those which the statement does not set.
            boolean sets = l.verb.equals("CreateTemporary") || l.verb.equals("FileSet");
            if (source != null && !sets) {
                locatorOfSession(s, source);
            }
            if (target != null && !sets && !l.verb.equals("Assign")) {
                locatorOfSession(s, target);
            }
            if (lobsOnDatabase()) {
                return lobOnDatabase(s, l);
            }
            Result2 result = new Result2();
            // Only ASSIGN, READ and WRITE work with buffering, and those for buffering.
            boolean withBuffering = switch (l.verb) {
                case "Assign", "Read", "Write", "EnableBuffering", "DisableBuffering", "FlushBuffer" -> true;
                default -> false;
            };
            if (!withBuffering && !l.verb.equals("Describe")) {
                for (Host h : new Host[] {source, target}) {
                    if (h != null) {
                        notBuffered(s, h, locator(s, h));
                    }
                }
            }
            switch (l.verb) {
                case "Append" -> {
                    sameKind(s, source, target, "13-8");
                    int from = internal(s, source, "APPEND");
                    int to = changed(s, target, "APPEND");
                    session.lobs.get(to).units.addAll(new ArrayList<>(session.lobs.get(from).units));
                }
                case "Assign" -> {
                    sameKind(s, source, target, "13-9");
                    long from = locator(s, source);
                    long to = locator(s, target);
                    String kind = target.handle;
                    if (session.locators.get(from).unflushed) {
                        throw lobError(s, source.name + " was written through the LOB Buffering Subsystem and not flushed", "13-7, 13-9");
                    }
                    if (!kind.equals("Bfile")) {
                        internal(s, source, "ASSIGN");
                    }
                    // Both refer to the same LOB, or file; a BFILE is open only by the locator which opened it (13-9, 13-14).
                    Locator x = new Locator(kind, session.locators.get(from).lob);
                    x.file = session.locators.get(from).file;
                    x.of = session.locators.get(from).of;
                    x.buffering = session.locators.get(to).buffering;
                    session.locators.put(to, x);
                }
                case "Close" -> {
                    long handle = locator(s, source);
                    if (source.handle.equals("Bfile")) {
                        CobolDescription.Bfile found = file(s, source, handle, new String[2]);
                        // No error if the BFILE exists but is not open (13-9).
                        if (!session.locators.get(handle).isOpen && found == null) {
                            throw lobError(s, "the BFILE of " + source.name + " is not open, and is not in `bfiles` of the description of the input", "13-9");
                        }
                        session.locators.get(handle).isOpen = false;
                    } else {
                        int i = internal(s, source, "CLOSE");
                        if (session.lobs.get(i).open == null) {
                            throw lobError(s, "the LOB of " + source.name + " is not open", "13-9");
                        }
                        session.lobs.get(i).open = null;
                    }
                }
                case "Copy" -> {
                    sameKind(s, source, target, "13-10");
                    long amount = lobNumber(s, role(l, "Amount"));
                    long fromAt = offset(s, role(l, "SourceAt"));
                    long toAt = offset(s, role(l, "TargetAt"));
                    int from = internal(s, source, "COPY");
                    // An amount of 0: DBMS_LOB.COPY, the equivalent of COPY (13-4, Table 13-1), raises INVALID_ARGVAL, ORA-21560, for an
                    // amount below 1 (PL/SQL Packages and Types Reference 19, DBMS_LOB, GUID-092C14BA, GUID-4D20E628), and did so on Oracle
                    // Database Free 23.26.4, also into a row not locked or a LOB opened READ ONLY (T0481).
                    if (amount == 0) {
                        changedByNone(s, target, "COPY");
                        return documentedError(s, 21560, NO_AMOUNT);
                    }
                    long toHandle = locator(s, target);
                    int to = changedByNone(s, target, "COPY");
                    // It stops at the end of the source without an error (13-10).
                    List<Integer> all = session.lobs.get(from).units;
                    int start = (int) Math.min(fromAt - 1, all.size());
                    int end = (int) Math.min(start + amount, all.size());
                    // Into a LOB opened READ ONLY or a row not locked (USQ060, USQ061, measured).
                    Result2 stopped = copiedInto(s, target, to);
                    if (stopped != null) {
                        return stopped;
                    }
                    // From an offset after the end of the source: ORA-22994 (Database Error Messages 19, 84-38), after the mode and the lock; the
                    // offset 1 of an empty source copies nothing and writes no fillers (measured, T0524).
                    if (fromAt > Math.max(all.size(), 1)) {
                        return documentedBy(s, 22994, OFFSET_BEYOND, "Database Error Messages 19, 84-38");
                    }
                    List<Integer> units = new ArrayList<>(all.subList(start, end));
                    if (!units.isEmpty()) {
                        writeAt(session.lobs.get(to).units, toAt, units, filler(session.locators.get(toHandle).kind));
                    }
                }
                case "CreateTemporary" -> {
                    long handle = locator(s, source);
                    String kind = source.handle;
                    if (kind.equals("Bfile")) {
                        throw lobError(s, source.name + " is a BFILE, and a temporary LOB is a BLOB, CLOB or NCLOB", "13-10");
                    }
                    Lob lob = new Lob();
                    lob.units = new ArrayList<>();
                    lob.origin = "Temporary";
                    session.lobs.add(lob);
                    boolean buffering = session.locators.get(handle).buffering;
                    Locator x = new Locator(kind, session.lobs.size() - 1);
                    x.buffering = buffering;
                    x.of = sessionOfStatement();
                    session.locators.put(handle, x);
                }
                case "Describe" -> result = lobDescribe(s, l);
                case "DisableBuffering", "EnableBuffering" -> {
                    boolean enable = l.verb.equals("EnableBuffering");
                    internal(s, source, enable ? "ENABLE BUFFERING" : "DISABLE BUFFERING");
                    Locator x = session.locators.get(locator(s, source));
                    if (!enable && x.unflushed) {
                        throw wrong(refusedAt("USQ005", "not supported: " + shortly(s.text) + ", as what was written through the buffers of " + source.name + " is not flushed, which DISABLE BUFFERING does not do: the manual does not say what becomes of it (Pro*COBOL Programmer's Guide 10.2, 13-11)"));
                    }
                    x.buffering = enable;
                }
                case "Erase" -> {
                    Host amountHost = role(l, "Amount");
                    long amount = lobNumber(s, amountHost);
                    long at = offset(s, role(l, "SourceAt"));
                    int i = changed(s, source, "ERASE");
                    int fill = filler(session.locators.get(locator(s, source)).kind);
                    List<Integer> units = session.lobs.get(i).units;
                    int start = (int) Math.min(at - 1, units.size());
                    int end = (int) Math.min(start + amount, units.size());
                    for (int k = start; k < end; k++) {
                        units.set(k, fill);
                    }
                    putNumber(amountHost, end - start);
                }
                case "FileCloseAll" -> {
                    // DBMS_LOB.FILECLOSEALL, its equivalent (13-4, Table 13-1), raises UNOPENED_FILE, ORA-22289, when "No file has been opened in the session"
                    // (PL/SQL Packages and Types Reference 19, DBMS_LOB, GUID-027FBE8C, GUID-35960696; measured on Oracle Database Free 23.26.4).
                    String key = fileSession(this.at == null ? null : this.at[1]);
                    // After RELEASE and before CONNECT no statement of LOBs comes here (USQ067, `loggedOff`).
                    if (session.filesUnknown.contains(key)) {
                        throw wrong("not supported: " + shortly(s.text) + ", as REQUEST BEGIN may have replaced the connection (Pro*COBOL Programmer's Guide 26, 5.10) in whose session a BFILE was opened, and the database gives ORA-22289 for FILE CLOSE ALL only in a session in which none was (PL/SQL Packages and Types Reference 19, DBMS_LOB), but whether that happened only the database knows");
                    }
                    if (!session.filesOpened.contains(key)) {
                        return documentedError(s, 22289, NONE_OPEN);
                    }
                    for (Locator x : session.locators.values()) {
                        x.isOpen = false;
                    }
                }
                case "FileSet" -> {
                    long handle = locator(s, target);
                    if (!target.handle.equals("Bfile")) {
                        throw lobError(s, target.name + " is not a BFILE", "13-13");
                    }
                    String alias = hostText(role(l, "Directory").value);
                    String filename = hostText(role(l, "Filename").value);
                    if (alias.getBytes(StandardCharsets.UTF_8).length > ALIAS || filename.getBytes(StandardCharsets.UTF_8).length > FILENAME) {
                        throw lobError(s, "the alias of the DIRECTORY is longer than 30 bytes, or the FILENAME longer than 255", "13-13");
                    }
                    Locator x = new Locator("Bfile", null);
                    x.file = new String[] {alias, filename};
                    x.of = sessionOfStatement();
                    session.locators.put(handle, x);
                }
                case "FlushBuffer" -> {
                    internal(s, source, "FLUSH BUFFER");
                    Locator x = session.locators.get(locator(s, source));
                    if (!x.buffering) {
                        throw lobError(s, "buffering is not enabled for " + source.name, "13-13");
                    }
                    x.unflushed = false;
                }
                case "FreeTemporary" -> {
                    int i = internal(s, source, "FREE TEMPORARY");
                    if (!session.lobs.get(i).origin.equals("Temporary")) {
                        throw lobError(s, "the LOB of " + source.name + " is not temporary", "13-13");
                    }
                    session.lobs.get(i).freed = true;
                    session.lobs.get(i).open = null;
                    // The locator is not initialized then (13-13).
                    session.locators.get(locator(s, source)).lob = null;
                    session.locators.get(locator(s, source)).of = null;
                }
                case "Load" -> {
                    long amount = lobNumber(s, role(l, "Amount"));
                    long fromAt = offset(s, role(l, "SourceAt"));
                    long toAt = offset(s, role(l, "TargetAt"));
                    long handle = locator(s, source);
                    if (!source.handle.equals("Bfile")) {
                        throw lobError(s, source.name + " is not a BFILE", "13-7, 13-14");
                    }
                    // An amount of 0: DBMS_LOB.LOADFROMFILE, the equivalent of LOAD (13-4, Table 13-1), raises INVALID_ARGVAL, ORA-21560, for an
                    // amount below 1 (PL/SQL Packages and Types Reference 19, DBMS_LOB, GUID-25F5EE35, GUID-4D20E628), and did so on Oracle
                    // Database Free 23.26.4 with the BFILE opened or not: before ORA-22289 of one which is not open, also of a file which
                    // does not exist, and into a row not locked or a LOB opened READ ONLY (T0481).
                    if (amount == 0) {
                        file(s, source, handle, new String[2]);
                        changedByNone(s, target, "LOAD");
                        return documentedError(s, 21560, NO_AMOUNT);
                    }
                    OpenedFile opened = openFile(s, source, handle, "LOAD", "LOADFROMFILE");
                    byte[] content = opened.content();
                    long toHandle = locator(s, target);
                    int to = changedByNone(s, target, "LOAD");
                    // No conversion of characters (13-14); it stops at the end of the file.
                    int start = (int) Math.min(fromAt - 1, content.length);
                    int end = (int) Math.min(start + amount, content.length);
                    byte[] bytes = Arrays.copyOfRange(content, start, end);
                    // A temporary LOB opened READ ONLY: ORA-24823 before ORA-22289 (USQ062, measured, T0508).
                    Result2 temporary = temporaryReadOnly(s, target, to);
                    if (temporary != null) {
                        return temporary;
                    }
                    // A BFILE which its locator did not open (USQ008, measured): ORA-22289, also when nothing is left to load, and before a
                    // LOB opened READ ONLY or a row not locked (measured, T0508).
                    if (opened.unopened() != null) {
                        noted(opened.notice());
                        return opened.unopened();
                    }
                    // From an offset after the end of the file, also the offset 1 of an empty one: ORA-22994 (Database Error Messages 19, 84-38),
                    // before the mode and the lock (measured, T0508, T0524).
                    if (fromAt > content.length) {
                        return documentedBy(s, 22994, OFFSET_BEYOND, "Database Error Messages 19, 84-38");
                    }
                    // Into a LOB opened READ ONLY or a row not locked (USQ060, USQ061, measured).
                    Result2 stopped = copiedInto(s, target, to);
                    if (stopped != null) {
                        return stopped;
                    }
                    String toKind = session.locators.get(toHandle).kind;
                    List<Integer> units = new ArrayList<>();
                    if (toKind.equals("Blob")) {
                        for (byte b : bytes) {
                            units.add(b & 0xFF);
                        }
                    } else {
                        // The bytes as AL16UTF16, pairs of bytes, big-endian, as the database took them
                        // (measured; see docs/using/input/README.md); a byte left over is dropped.
                        int n = bytes.length - bytes.length % 2;
                        new String(bytes, 0, n, StandardCharsets.UTF_16BE).codePoints().forEach(units::add);
                    }
                    writeAt(session.lobs.get(to).units, toAt, units, filler(toKind));
                }
                case "Open" -> {
                    long handle = locator(s, source);
                    if (source.handle.equals("Bfile")) {
                        if (l.write) {
                            throw lobError(s, "a BFILE cannot be written, so it cannot be opened READ WRITE", "13-14");
                        }
                        String[] names = new String[2];
                        CobolDescription.Bfile found = file(s, source, handle, names);
                        if (found == null) {
                            throw wrong("not supported: " + shortly(s.text) + ", as the file " + names[1] + " of the DIRECTORY " + names[0] + " is not in `bfiles` of the description of the input: the manual says that the database tells it, but not how (Pro*COBOL Programmer's Guide 10.2, 13-6, 13-15)");
                        }
                        if (session.locators.get(handle).isOpen) {
                            // USQ006, measured: no error; the BFILE stays open by its locator, as one of SESSION_MAX_OPEN_FILES, and one CLOSE closes it.
                            noted(measuredLob("USQ006", decide("USQ006"), "not supported: " + shortly(s.text) + ", as " + source.name + " opened its BFILE already: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-14)", "no-error", null));
                            return result;
                        }
                        if (session.locators.values().stream().filter(x -> x.isOpen).count() >= OPEN_FILES) {
                            throw wrong("not supported: " + shortly(s.text) + ", as " + OPEN_FILES + " BFILEs are open, which is as many as the database allows by default with SESSION_MAX_OPEN_FILES");
                        }
                        session.locators.get(handle).isOpen = true;
                        // A BFILE was opened in this session (FILE CLOSE ALL).
                        String key = fileSession(this.at == null ? null : this.at[1]);
                        session.filesUnknown.remove(key);
                        session.filesOpened.add(key);
                    } else {
                        int i = internal(s, source, "OPEN");
                        if (l.write) {
                            Result2 ended = openedWithoutTransaction(s, source, i);
                            if (ended != null) {
                                return ended;
                            }
                        }
                        if (session.lobs.get(i).open != null) {
                            // USQ007, measured: ORA-22293, whatever the two modes; the LOB stays open as it was.
                            noted(measuredLob("USQ007", decide("USQ007"), "not supported: " + shortly(s.text) + ", as the LOB of " + source.name + " is open already: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-14)", "ora-22293", LOB_OPENED));
                            return oracleEnding(22293, LOB_OPENED);
                        }
                        if (session.lobs.stream().filter(x -> x.open != null).count() >= OPEN_LOBS) {
                            throw lobError(s, "32 LOBs are open, and that is the most", "13-14");
                        }
                        session.lobs.get(i).open = l.write;
                        session.lobs.get(i).openedIn = sessionOfLob(i);
                    }
                }
                case "Read" -> result = lobRead(s, l);
                case "Trim" -> {
                    long length = lobNumber(s, role(l, "Length"));
                    int i = changed(s, source, "TRIM");
                    List<Integer> units = session.lobs.get(i).units;
                    int now = units.size();
                    if (length > now) {
                        throw lobError(s, "the new length is " + length + ", more than the " + now + " of the LOB", "13-17");
                    }
                    units.subList((int) length, now).clear();
                }
                case "Write" -> lobWrite(s, l);
                default -> throw new IllegalStateException(l.verb);
            }
            return result;
        }

        /** `Executing::same_kind`: APPEND, ASSIGN and COPY are for LOBs of one type (13-8 to 13-10). */
        void sameKind(Sql s, Host a, Host b, String pages) {
            if (!a.handle.equals(b.handle)) {
                throw lobError(s, a.name + " is a " + kindName(a.handle) + ", but " + b.name + " is a " + kindName(b.handle), pages);
            }
        }

        /**
         * `Executing::open_file`: the content of the file of a BFILE, which must be in the description, and which READ reads only when
         * the locator opened it (13-15, 13-16). One which it did not open is the point USQ008: refused by default; with the value
         * measured on Oracle Database Free, the ending of ORA-22289 for the {@code operation} of DBMS_LOB which the database names.
         */
        OpenedFile openFile(Sql s, Host h, long handle, String what, String operation) {
            String[] names = new String[2];
            CobolDescription.Bfile found = file(s, h, handle, names);
            Result2 unopened = null;
            Unspecified.Decision notice = null;
            if (!session.locators.get(handle).isOpen) {
                String text = "not supported: " + shortly(s.text) + ", as " + h.name + " did not open its BFILE: the manual says that a BFILE which READ reads must be, and does not say it of " + what + " (Pro*COBOL Programmer's Guide 10.2, 13-14, 13-16)";
                String message = "ORA-22289: cannot perform " + operation + " operation on an unopened file or LOB";
                notice = measuredLob("USQ008", decide("USQ008"), text, "ora-22289", message);
                unopened = oracleEnding(22289, message);
            }
            if (found == null) {
                throw wrong("the file " + names[1] + " of the DIRECTORY " + names[0] + " is not in `bfiles` of the description of the input");
            }
            return new OpenedFile(found.content(), unopened, notice);
        }

        /** `Executing::lob_read`: READ, in one piece, or by polling (13-15). */
        Result2 lobRead(Sql s, LobStatement l) {
            Host src = role(l, "Source");
            Host buffer = role(l, "Buffer");
            Host amountHost = role(l, "Amount");
            long amount = lobNumber(s, amountHost);
            long at = offset(s, role(l, "SourceAt"));
            int room = bufferRoom(s, l, buffer);
            long handle = locator(s, src);
            String kind = src.handle;
            List<Integer> units;
            OpenedFile opened = null;
            if (kind.equals("Bfile")) {
                units = new ArrayList<>();
                opened = openFile(s, src, handle, "READ", "FILEREAD");
                for (byte b : opened.content()) {
                    units.add(b & 0xFF);
                }
            } else {
                units = new ArrayList<>(session.lobs.get(internal(s, src, "READ")).units);
            }
            Long reading = session.locators.get(handle).reading;
            boolean polling = reading != null || amount == 0 || amount > room;
            long start = reading != null ? reading : at;
            long left = Math.max(units.size() - (start - 1), 0);
            // As many as fit into the buffer, a character of a CLOB in its bytes of UTF-8.
            long wanted = polling ? left : Math.min(left, amount);
            // A BFILE which its locator did not open (USQ008, measured): ORA-22289, also beyond its end; the amount and the buffer
            // stay as they are.
            if (opened != null && opened.unopened() != null) {
                noted(opened.notice());
                return opened.unopened();
            }
            int taken = 0;
            java.io.ByteArrayOutputStream data = new java.io.ByteArrayOutputStream();
            for (long k = start - 1; k < units.size() && k < start - 1 + wanted; k++) {
                int u = units.get((int) k);
                if (kind.equals("Blob") || kind.equals("Bfile")) {
                    if (data.size() == room) {
                        break;
                    }
                    data.write(u);
                } else {
                    int c = Character.isValidCodePoint(u) && !(u >= 0xD800 && u <= 0xDFFF) ? u : 0xFFFD;
                    byte[] b = c < 0x80 ? new byte[] {(byte) c} : hostBytes(new String(Character.toChars(c)), buffer.name);
                    if (data.size() + b.length > room) {
                        break;
                    }
                    data.write(b, 0, b.length);
                }
                taken += 1;
            }
            if (taken == 0 && wanted > 0) {
                throw wrong("not supported: " + shortly(s.text) + ", as " + buffer.name + " has no room for a character");
            }
            boolean atEnd = taken == left;
            session.locators.get(handle).reading = polling && !atEnd ? Long.valueOf(start + taken) : null;
            boolean isText = kind.equals("Clob") || kind.equals("Nclob");
            if (taken > 0) {
                putBuffer(buffer, data.toByteArray(), isText);
            }
            putNumber(amountHost, taken);
            // The end is NOT FOUND when polling, or when there was nothing to read (13-15).
            if (left == 0 || polling && atEnd) {
                Result2 r = new Result2();
                r.ending.code = notFound(description, s);
                r.ending.message = "ORA-01403: no data found";
                return r;
            }
            return new Result2();
        }

        /** `Executing::lob_write`: WRITE, in one piece, or by polling with FIRST, NEXT and LAST (13-17). */
        void lobWrite(Sql s, LobStatement l) {
            Host dst = role(l, "Target");
            Host buffer = role(l, "Buffer");
            Host amountHost = role(l, "Amount");
            long amount = lobNumber(s, amountHost);
            Host givenAt = role(l, "TargetAt");
            long handle = locator(s, dst);
            String kind = dst.handle;
            if (kind.equals("Bfile")) {
                throw lobError(s, "a BFILE cannot be written", "13-14");
            }
            int i = changed(s, dst, "WRITE");
            List<Integer> data = bufferData(s, l, buffer, kind);
            long length = session.lobs.get(i).units.size();
            long[] writing = session.locators.get(handle).writing;
            String piece = l.piece;
            boolean oneOrFirst = piece.equals("One") || piece.equals("First");
            long at;
            if (oneOrFirst && writing != null) {
                throw wrong(refusedAt("USQ001", "not supported: " + shortly(s.text) + ", as a WRITE by polling is not ended by LAST: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-17)"));
            } else if (!oneOrFirst && writing == null) {
                throw wrong(refusedAt("USQ002", "not supported: " + shortly(s.text) + ", as there is no WRITE FIRST before it: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-17)"));
            } else if (!oneOrFirst && givenAt != null) {
                throw wrong(refusedAt("USQ003", "not supported: " + shortly(s.text) + ", as it has an offset, which the manual does not have for NEXT and LAST, whose data follow those of the WRITE before (Pro*COBOL Programmer's Guide 10.2, 13-20)"));
            } else if (writing != null) {
                at = writing[0];
            } else if (l.append) {
                at = length + 1;
            } else {
                at = offset(s, givenAt);
            }
            List<Integer> units;
            if (piece.equals("One")) {
                if (data.size() < amount) {
                    throw lobError(s, "the buffer has " + data.size() + " units, less than the amount " + amount, "13-17");
                }
                units = data.subList(0, (int) amount);
            } else {
                units = data;
            }
            boolean buffering = session.locators.get(handle).buffering;
            // Through the buffers only at the end, or before it (13-7).
            if (buffering && at > length + 1) {
                throw lobError(s, "with buffering it writes after the end of the LOB, which would need fillers", "13-7");
            }
            writeAt(session.lobs.get(i).units, at, units, filler(kind));
            long n = units.size();
            Locator x = session.locators.get(handle);
            if (buffering) {
                x.unflushed = true;
                x.writtenIn = sessionOfLob(i);
            }
            switch (piece) {
                case "One" -> putNumber(amountHost, n);
                case "First" -> x.writing = new long[] {at + n, n, amount};
                case "Next" -> x.writing = new long[] {at + n, (writing == null ? 0 : writing[1]) + n, writing == null ? 0 : writing[2]};
                default -> {
                    x.writing = null;
                    long written = (writing == null ? 0 : writing[1]) + n;
                    long wantedAll = writing == null ? 0 : writing[2];
                    putNumber(amountHost, written);
                    if (written < wantedAll) {
                        throw lobError(s, "it wrote " + written + " in all, less than the amount " + wantedAll + " of WRITE FIRST", "13-17");
                    }
                }
            }
        }

        /** `Executing::lob_describe`: each attribute into its host variable; SQLERRD(3) tells how many (13-18, 13-19). */
        Result2 lobDescribe(Sql s, LobStatement l) {
            Host src = role(l, "Source");
            long handle = locator(s, src);
            String kind = src.handle;
            List<Host> into = new ArrayList<>();
            for (LobHost h : l.hosts) {
                if (h.role().equals("Into")) {
                    into.add(h.host());
                }
            }
            boolean isFile = kind.equals("Bfile");
            for (int k = 0; k < Math.min(l.attributes.size(), into.size()); k++) {
                String attribute = l.attributes.get(k);
                Host h = into.get(k);
                String name = switch (attribute) {
                    case "ChunkSize" -> "CHUNKSIZE";
                    case "Directory" -> "DIRECTORY";
                    case "FileExists" -> "FILEEXISTS";
                    case "FileName" -> "FILENAME";
                    case "IsOpen" -> "ISOPEN";
                    case "IsTemporary" -> "ISTEMPORARY";
                    default -> "LENGTH";
                };
                boolean forFiles = attribute.equals("Directory") || attribute.equals("FileExists") || attribute.equals("FileName");
                boolean forInternal = attribute.equals("ChunkSize") || attribute.equals("IsTemporary");
                if (forFiles && !isFile || forInternal && isFile) {
                    String what = isFile ? "BLOBs, CLOBs and NCLOBs" : "BFILEs";
                    throw lobError(s, name + " is only for " + what + ", and " + src.name + " is a " + kindName(kind), "Table 13-3");
                }
                CobolDescription.Value value;
                switch (attribute) {
                    case "ChunkSize" -> throw wrong("not supported: " + shortly(s.text) + ", as CHUNKSIZE is what the database chooses (Pro*COBOL Programmer's Guide 10.2, Table 13-3)");
                    case "Directory", "FileName" -> {
                        String[] names = new String[2];
                        file(s, src, handle, names);
                        value = CobolDescription.Value.text(attribute.equals("Directory") ? names[0] : names[1]);
                    }
                    case "FileExists" -> value = whole(file(s, src, handle, new String[2]) != null ? 1 : 0);
                    case "IsOpen" -> {
                        if (isFile) {
                            value = whole(session.locators.get(handle).isOpen ? 1 : 0);
                        } else {
                            value = whole(session.lobs.get(internal(s, src, "DESCRIBE")).open != null ? 1 : 0);
                        }
                    }
                    case "IsTemporary" -> value = whole(session.lobs.get(internal(s, src, "DESCRIBE")).origin.equals("Temporary") ? 1 : 0);
                    default -> {
                        if (isFile) {
                            String[] names = new String[2];
                            CobolDescription.Bfile found = file(s, src, handle, names);
                            if (found == null) {
                                throw wrong("the file " + names[1] + " of the DIRECTORY " + names[0] + " is not in `bfiles` of the description of the input");
                            }
                            value = whole(found.content().length);
                        } else {
                            notBuffered(s, src, handle);
                            value = whole(session.lobs.get(internal(s, src, "DESCRIBE")).units.size());
                        }
                    }
                }
                // A text which is cut: the indicator has its length (13-19).
                long indicated = 0;
                if (value.isText()) {
                    String t = value.text;
                    int room = h.value.isItem() ? m.size(h.value.item) : m.size(h.value.text);
                    byte[] utf8 = t.getBytes(StandardCharsets.UTF_8);
                    if (utf8.length > room) {
                        indicated = utf8.length;
                        int end = 0;
                        int bytes = 0;
                        for (int c = 0; c < t.length(); ) {
                            int cp = t.codePointAt(c);
                            bytes += new String(Character.toChars(cp)).getBytes(StandardCharsets.UTF_8).length;
                            if (bytes > room) {
                                break;
                            }
                            c += Character.charCount(cp);
                            end = c;
                        }
                        setHost(h, CobolDescription.Value.text(t.substring(0, end)));
                        truncated = true;
                    } else {
                        setHost(h, value);
                    }
                } else {
                    setHost(h, value);
                }
                if (h.indicator != null) {
                    setPlace(h.indicator, whole(indicated));
                }
            }
            Result2 r = new Result2();
            r.count = l.attributes.size();
            return r;
        }

        // -- the statements of LOBs with a database (sql/lob/database.rs) ----------------------------------------

        /** `Executing::lobs_on_database`: whether the LOBs are those of the database of `[database]`. */
        boolean lobsOnDatabase() {
            return description.database != null && description.database.connect() != null;
        }

        /** Whether `h` is a host variable of a locator of a LOB. */
        boolean isLobHost(Host h) {
            return h.handle != null && isLob(h.handle);
        }

        /** `Executing::held`: the handle of a locator which has a LOB of the database. */
        long held(Sql s, Host h) {
            long handle = locator(s, h);
            Locator x = session.locators.get(handle);
            if (x == null || !x.database) {
                throw wrong("not supported with a database: " + shortly(s.text) + ", as " + h.name
                        + " has no LOB, as no statement gave it a LOB of the database: ALLOCATE gives none, and FREE TEMPORARY takes it (Pro*COBOL Programmer's Guide 10.2, 13-5, 13-13)");
            }
            return handle;
        }

        void setHeld(long handle, boolean held) {
            Locator x = session.locators.get(handle);
            if (x != null) {
                x.database = held;
            }
        }

        /** What `on_database` gives: the value of the database, or the ending of an error of the database. */
        private record LobResult(CobolDatabase.LobDone done, CobolDescription.Ending ending) {
        }

        private static Result2 lobEnding(CobolDescription.Ending ending) {
            Result2 r = new Result2();
            r.ending = ending;
            return r;
        }

        private static CobolDatabase.LobOp handleOp(String op, long handle) {
            CobolDatabase.LobOp x = new CobolDatabase.LobOp(op);
            x.handle = handle;
            return x;
        }

        /** `Executing::on_database`: `op` on the database; an error of the database is the ending of the statement. */
        private LobResult onDatabase(Sql s, CobolDatabase.LobOp op) {
            // A text for a LOB, as for a statement (GUID-372A5104).
            asTheyAre();
            if (session.database == null) {
                throw wrong("not supported with a database: " + shortly(s.text) + " before CONNECT");
            }
            try {
                return new LobResult(session.database.lob(op), null);
            } catch (CobolDatabase.Failed f) {
                if (f.code == null) {
                    throw wrong("not supported with a database yet: " + f.getMessage() + ": " + shortly(s.text));
                }
                return new LobResult(null, ending(-f.code, CobolDatabase.stateOfOra(f.code), f.getMessage(), null));
            }
        }

        /** Executes `op` and applies what becomes of the locator which it changes, if any. */
        private Result2 lobDone(Sql s, CobolDatabase.LobOp op, long heldHandle, boolean heldAfter) {
            LobResult r = onDatabase(s, op);
            if (r.ending != null) {
                return lobEnding(r.ending);
            }
            if (heldHandle >= 0) {
                setHeld(heldHandle, heldAfter);
                session.locators.get(heldHandle).of = heldAfter ? sessionOfStatement() : null;
            }
            return new Result2();
        }

        /** `Executing::lob_on_database`: the statements of LOBs (13-8 to 13-19), with a database. */
        Result2 lobOnDatabase(Sql s, LobStatement l) {
            Host source = role(l, "Source");
            Host target = role(l, "Target");
            switch (l.verb) {
                case "Append" -> {
                    sameKind(s, source, target, "13-8");
                    long from = held(s, source);
                    long to = held(s, target);
                    CobolDatabase.LobOp op = new CobolDatabase.LobOp("Append");
                    op.from = from;
                    op.to = to;
                    return lobDone(s, op, -1, false);
                }
                case "Assign" -> {
                    sameKind(s, source, target, "13-9");
                    long from = held(s, source);
                    long to = locator(s, target);
                    CobolDatabase.LobOp op = new CobolDatabase.LobOp("Assign");
                    op.from = from;
                    op.to = to;
                    op.lobKind = source.handle;
                    return lobDone(s, op, to, true);
                }
                case "Close" -> {
                    return lobDone(s, handleOp("Close", held(s, source)), -1, false);
                }
                case "Copy", "Load" -> {
                    long amount = lobNumber(s, role(l, "Amount"));
                    long fromAt = offset(s, role(l, "SourceAt"));
                    long toAt = offset(s, role(l, "TargetAt"));
                    long from = held(s, source);
                    long to = held(s, target);
                    CobolDatabase.LobOp op = new CobolDatabase.LobOp(l.verb.equals("Copy") ? "Copy" : "Load");
                    op.from = from;
                    op.to = to;
                    op.amount = amount;
                    op.fromAt = fromAt;
                    op.toAt = toAt;
                    if (l.verb.equals("Copy")) {
                        sameKind(s, source, target, "13-10");
                    } else {
                        if (!source.handle.equals("Bfile")) {
                            throw lobError(s, source.name + " is not a BFILE", "13-7, 13-14");
                        }
                        if (target.handle.equals("Bfile")) {
                            throw lobError(s, "a BFILE cannot be written", "13-14");
                        }
                        // An amount of 0 goes to the database too, which gives ORA-21560 for it (`documentedError`).
                    }
                    return lobDone(s, op, -1, false);
                }
                case "CreateTemporary" -> {
                    long handle = locator(s, source);
                    if (source.handle.equals("Bfile")) {
                        throw lobError(s, source.name + " is a BFILE, and a temporary LOB is a BLOB, CLOB or NCLOB", "13-10");
                    }
                    CobolDatabase.LobOp op = new CobolDatabase.LobOp("CreateTemporary");
                    op.handle = handle;
                    op.lobKind = source.handle;
                    return lobDone(s, op, handle, true);
                }
                case "Describe" -> {
                    return lobDescribeOnDatabase(s, l);
                }
                case "DisableBuffering", "EnableBuffering", "FlushBuffer" -> throw wrong("not supported with a database: " + shortly(s.text)
                        + ", as it is of the LOB Buffering Subsystem (Pro*COBOL Programmer's Guide 10.2, 13-7), which the JDBC driver, through which the database is reached, does not have");
                case "Erase" -> {
                    Host amountHost = role(l, "Amount");
                    long amount = lobNumber(s, amountHost);
                    long at = offset(s, role(l, "SourceAt"));
                    CobolDatabase.LobOp op = handleOp("Erase", held(s, source));
                    op.amount = amount;
                    op.at = at;
                    LobResult r = onDatabase(s, op);
                    if (r.ending != null) {
                        return lobEnding(r.ending);
                    }
                    putNumber(amountHost, r.done.count);
                    return new Result2();
                }
                case "FileCloseAll" -> {
                    return lobDone(s, new CobolDatabase.LobOp("FileCloseAll"), -1, false);
                }
                case "FileSet" -> {
                    Host file = target;
                    long handle = locator(s, file);
                    if (!file.handle.equals("Bfile")) {
                        throw lobError(s, file.name + " is not a BFILE", "13-13");
                    }
                    String directory = hostText(role(l, "Directory").value);
                    String filename = hostText(role(l, "Filename").value);
                    if (directory.getBytes(StandardCharsets.UTF_8).length > ALIAS || filename.getBytes(StandardCharsets.UTF_8).length > FILENAME) {
                        throw lobError(s, "the alias of the DIRECTORY is longer than 30 bytes, or the FILENAME longer than 255", "13-13");
                    }
                    CobolDatabase.LobOp op = new CobolDatabase.LobOp("FileSet");
                    op.handle = handle;
                    op.directory = directory;
                    op.filename = filename;
                    return lobDone(s, op, handle, true);
                }
                case "FreeTemporary" -> {
                    long handle = held(s, source);
                    // The locator is not initialized then (13-13).
                    return lobDone(s, handleOp("FreeTemporary", handle), handle, false);
                }
                case "Open" -> {
                    long handle = held(s, source);
                    if (source.handle.equals("Bfile") && l.write) {
                        throw lobError(s, "a BFILE cannot be written, so it cannot be opened READ WRITE", "13-14");
                    }
                    CobolDatabase.LobOp op = new CobolDatabase.LobOp("Open");
                    op.handle = handle;
                    op.flag = l.write;
                    return lobDone(s, op, -1, false);
                }
                case "Read" -> {
                    return lobReadOnDatabase(s, l);
                }
                case "Trim" -> {
                    long length = lobNumber(s, role(l, "Length"));
                    CobolDatabase.LobOp op = handleOp("Trim", held(s, source));
                    op.length = length;
                    return lobDone(s, op, -1, false);
                }
                case "Write" -> {
                    return lobWriteOnDatabase(s, l, l.append, l.piece);
                }
                default -> throw new IllegalStateException(l.verb);
            }
        }

        /**
         * `Executing::documented_error`: the ending of an error which DBMS_LOB documents for the equivalent of a statement (Pro*COBOL
         * Programmer's Guide 10.2, 13-4: the statements of LOBs are "a functional equivalent to the PL/SQL interface", Table 13-1;
         * PL/SQL Packages and Types Reference 19, DBMS_LOB), with the {@code message} which Oracle Database Free 23.26.4 gave with
         * NLS_LANG in AMERICAN. With another language of NLS_LANG its text is not known, and the statement is refused before it is done.
         */
        private Result2 documentedError(Sql s, int code, String message) {
            return documentedBy(s, code, message, "PL/SQL Packages and Types Reference 19, DBMS_LOB; Pro*COBOL Programmer's Guide 10.2, 13-4");
        }

        /** `Executing::documented_by`: the same for an error which the pages {@code documents} give for the statement. */
        private Result2 documentedBy(Sql s, int code, String message, String documents) {
            CobolDatabase.SessionNls nls = CobolDatabase.sessionNls(description);
            if (nls != null && !nls.language().equals("AMERICAN")) {
                throw wrong("not supported: " + shortly(s.text) + ", as the database gives ORA-" + code + " for it (" + documents + "): Oracle Database Free 23.26.4 gave \"" + message
                        + "\" with NLS_LANG in AMERICAN; its text in " + nls.language() + ", which NLS_LANG asks for, was not measured");
            }
            return oracleEnding(code, message);
        }

        /** `Executing::lob_read_on_database`: READ, as with the answers, of the LOB of the database. */
        private Result2 lobReadOnDatabase(Sql s, LobStatement l) {
            Host src = role(l, "Source");
            Host buffer = role(l, "Buffer");
            Host amountHost = role(l, "Amount");
            long amount = lobNumber(s, amountHost);
            long at = offset(s, role(l, "SourceAt"));
            int room = bufferRoom(s, l, buffer);
            long handle = held(s, src);
            String kind = src.handle;
            LobResult len = onDatabase(s, handleOp("Length", handle));
            if (len.ending != null) {
                return lobEnding(len.ending);
            }
            long length = len.done.count;
            Long reading = session.locators.get(handle).reading;
            boolean polling = reading != null || amount == 0 || amount > room;
            long start = reading != null ? reading : at;
            long left = Math.max(length - (start - 1), 0);
            long wanted = polling ? left : Math.min(left, amount);
            long asked = Math.min(wanted, room);
            // Nothing left of a BFILE which its locator did not open: the database still gives ORA-22289 (USQ008, measured on Oracle
            // Database Free 23.26.4: DBMS_LOB.READ beyond the end of an unopened BFILE), so it is asked for one byte, which it refuses.
            boolean unopened = false;
            if (asked == 0 && kind.equals("Bfile")) {
                LobResult open = onDatabase(s, handleOp("IsOpen", handle));
                if (open.ending != null) {
                    return lobEnding(open.ending);
                }
                unopened = !open.done.flag;
            }
            byte[] bytes = new byte[0];
            long taken = 0;
            if (asked > 0 || unopened) {
                CobolDatabase.LobOp op = handleOp("Read", handle);
                op.at = start;
                op.amount = Math.max(asked, 1);
                LobResult r = onDatabase(s, op);
                if (r.ending != null) {
                    return lobEnding(r.ending);
                }
                CobolDatabase.LobDone d = r.done;
                if (d.bytes != null) {
                    int n = Math.min(d.bytes.length, room);
                    bytes = Arrays.copyOf(d.bytes, n);
                    taken = n;
                } else {
                    String t = d.text == null ? "" : d.text;
                    if (kind.equals("Clob") && exact()) {
                        // ODPI-C reads the bytes of a CLOB in the set of NLS_LANG, the JDBC driver only its characters: refused
                        // where the bytes are not known (GUID-372A5104), as the CLOB of a row (`fetchedText`).
                        charactersOfTheDatabase(t, buffer.name);
                    }
                    java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
                    for (int k = 0; k < t.length(); ) {
                        int cp = t.codePointAt(k);
                        k += Character.charCount(cp);
                        byte[] b = cp < 0x80 ? new byte[] {(byte) cp} : hostBytes(new String(Character.toChars(cp)), buffer.name);
                        if (out.size() + b.length > room) {
                            break;
                        }
                        out.write(b, 0, b.length);
                        taken += 1;
                    }
                    bytes = out.toByteArray();
                }
            }
            if (taken == 0 && wanted > 0) {
                throw wrong("not supported: " + shortly(s.text) + ", as " + buffer.name + " has no room for a character");
            }
            boolean atEnd = taken == left;
            Locator locator = session.locators.get(handle);
            locator.reading = polling && !atEnd ? Long.valueOf(start + taken) : null;
            if (taken > 0) {
                putBuffer(buffer, bytes, kind.equals("Clob") || kind.equals("Nclob"));
            }
            putNumber(amountHost, taken);
            // The end is NOT FOUND when polling, or when there was nothing to read (13-15).
            if (left == 0 || polling && atEnd) {
                return lobEnding(ending(notFound(description, s), null, "ORA-01403: no data found", null));
            }
            return new Result2();
        }

        /** `Executing::lob_write_on_database`: WRITE, as with the answers, into the LOB of the database. */
        private Result2 lobWriteOnDatabase(Sql s, LobStatement l, boolean append, String piece) {
            Host dst = role(l, "Target");
            Host buffer = role(l, "Buffer");
            Host amountHost = role(l, "Amount");
            long amount = lobNumber(s, amountHost);
            Host givenAt = role(l, "TargetAt");
            long handle = held(s, dst);
            String kind = dst.handle;
            if (kind.equals("Bfile")) {
                throw lobError(s, "a BFILE cannot be written", "13-14");
            }
            List<Integer> data = bufferData(s, l, buffer, kind);
            long[] writing = session.locators.get(handle).writing;
            boolean oneOrFirst = piece.equals("One") || piece.equals("First");
            long at;
            if (oneOrFirst && writing != null) {
                throw wrong(refusedAt("USQ001", "not supported: " + shortly(s.text) + ", as a WRITE by polling is not ended by LAST: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-17)"));
            } else if (!oneOrFirst && writing == null) {
                throw wrong(refusedAt("USQ002", "not supported: " + shortly(s.text) + ", as there is no WRITE FIRST before it: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-17)"));
            } else if (!oneOrFirst && givenAt != null) {
                throw wrong(refusedAt("USQ003", "not supported: " + shortly(s.text) + ", as it has an offset, which the manual does not have for NEXT and LAST, whose data follow those of the WRITE before (Pro*COBOL Programmer's Guide 10.2, 13-20)"));
            } else if (writing != null) {
                at = writing[0];
            } else if (append) {
                LobResult len = onDatabase(s, handleOp("Length", handle));
                if (len.ending != null) {
                    return lobEnding(len.ending);
                }
                at = len.done.count + 1;
            } else {
                at = offset(s, givenAt);
            }
            if (piece.equals("One") && data.size() < amount) {
                throw lobError(s, "the buffer has " + data.size() + " units, less than the amount " + amount, "13-17");
            }
            List<Integer> units = piece.equals("One") ? new ArrayList<>(data.subList(0, (int) amount)) : data;
            CobolDatabase.LobOp op = new CobolDatabase.LobOp("Write");
            // For the log of the database, which writes the text of an NCLOB as it is (`database::Logged`).
            op.lobKind = kind;
            op.handle = handle;
            op.at = at;
            if (kind.equals("Blob")) {
                byte[] b = new byte[units.size()];
                for (int i = 0; i < b.length; i++) {
                    b[i] = (byte) (int) units.get(i);
                }
                op.bytes = b;
                op.flag = false;
            } else {
                StringBuilder t = new StringBuilder();
                for (int u : units) {
                    t.appendCodePoint(Character.isValidCodePoint(u) && !(u >= 0xD800 && u <= 0xDFFF) ? u : 0xFFFD);
                }
                op.text = t.toString();
                op.flag = true;
            }
            LobResult r = onDatabase(s, op);
            if (r.ending != null) {
                return lobEnding(r.ending);
            }
            long n = units.size();
            Locator locator = session.locators.get(handle);
            switch (piece) {
                case "One" -> putNumber(amountHost, n);
                case "First" -> locator.writing = new long[] {at + n, n, amount};
                case "Next" -> locator.writing = new long[] {at + n, (writing == null ? 0 : writing[1]) + n, writing == null ? 0 : writing[2]};
                default -> {
                    locator.writing = null;
                    long written = (writing == null ? 0 : writing[1]) + n;
                    long wantedAll = writing == null ? 0 : writing[2];
                    putNumber(amountHost, written);
                    if (written < wantedAll) {
                        throw lobError(s, "it wrote " + written + " in all, less than the amount " + wantedAll + " of WRITE FIRST", "13-17");
                    }
                }
            }
            return new Result2();
        }

        /** `Executing::lob_describe_on_database`: DESCRIBE, as with the answers, of the LOB of the database. */
        private Result2 lobDescribeOnDatabase(Sql s, LobStatement l) {
            Host src = role(l, "Source");
            long handle = held(s, src);
            String kind = src.handle;
            List<Host> into = new ArrayList<>();
            for (LobHost h : l.hosts) {
                if (h.role().equals("Into")) {
                    into.add(h.host());
                }
            }
            boolean isFile = kind.equals("Bfile");
            int n = Math.min(l.attributes.size(), into.size());
            for (int k = 0; k < n; k++) {
                String attribute = l.attributes.get(k);
                Host h = into.get(k);
                String name = switch (attribute) {
                    case "ChunkSize" -> "CHUNKSIZE";
                    case "Directory" -> "DIRECTORY";
                    case "FileExists" -> "FILEEXISTS";
                    case "FileName" -> "FILENAME";
                    case "IsOpen" -> "ISOPEN";
                    case "IsTemporary" -> "ISTEMPORARY";
                    default -> "LENGTH";
                };
                boolean forFiles = attribute.equals("Directory") || attribute.equals("FileExists") || attribute.equals("FileName");
                boolean forInternal = attribute.equals("ChunkSize") || attribute.equals("IsTemporary");
                if (forFiles && !isFile || forInternal && isFile) {
                    String what = isFile ? "BLOBs, CLOBs and NCLOBs" : "BFILEs";
                    throw lobError(s, name + " is only for " + what + ", and " + src.name + " is a " + kindName(kind), "Table 13-3");
                }
                CobolDatabase.LobOp op = switch (attribute) {
                    case "ChunkSize" -> handleOp("ChunkSize", handle);
                    case "Directory", "FileName" -> handleOp("FileName", handle);
                    case "FileExists" -> handleOp("FileExists", handle);
                    case "IsOpen" -> handleOp("IsOpen", handle);
                    case "IsTemporary" -> handleOp("IsTemporary", handle);
                    default -> handleOp("Length", handle);
                };
                LobResult r = onDatabase(s, op);
                if (r.ending != null) {
                    return lobEnding(r.ending);
                }
                CobolDatabase.LobDone d = r.done;
                CobolDescription.Value value = switch (d.kind) {
                    case "Count" -> whole(d.count);
                    case "Flag" -> whole(d.flag ? 1 : 0);
                    case "Names" -> CobolDescription.Value.text(attribute.equals("Directory") ? d.directory : d.filename);
                    default -> throw new IllegalStateException(d.kind);
                };
                putAttribute(h, value);
            }
            Result2 r = new Result2();
            r.count = l.attributes.size();
            return r;
        }

        /** `Executing::put_attribute`: an attribute into its host variable, cut to it with the indicator its length (13-19). */
        private void putAttribute(Host h, CobolDescription.Value value) {
            long indicated = 0;
            if (value.isText()) {
                String t = value.text;
                int room = h.value.isItem() ? m.size(h.value.item) : m.size(h.value.text);
                byte[] utf8 = t.getBytes(StandardCharsets.UTF_8);
                if (utf8.length > room) {
                    indicated = utf8.length;
                    int end = 0;
                    int bytes = 0;
                    for (int c = 0; c < t.length(); ) {
                        int cp = t.codePointAt(c);
                        bytes += new String(Character.toChars(cp)).getBytes(StandardCharsets.UTF_8).length;
                        if (bytes > room) {
                            break;
                        }
                        c += Character.charCount(cp);
                        end = c;
                    }
                    setHost(h, CobolDescription.Value.text(t.substring(0, end)));
                    truncated = true;
                } else {
                    setHost(h, value);
                }
            } else {
                setHost(h, value);
            }
            if (h.indicator != null) {
                setPlace(h.indicator, whole(indicated));
            }
        }

        // -- the cursor variables of Pro*COBOL (sql/variables.rs) ---------------------------------------------

        /** `Executing::cursor_handle`: the handle of a cursor variable, which must be allocated. */
        long cursorHandle(Sql s, Host h) {
            long handle = handleOf(h);
            if (!"Cursor".equals(session.handles.get(handle))) {
                throw wrong("not supported: " + shortly(s.text) + ", as the cursor variable " + h.name + " is not allocated: the manual says that it has to be, but not what happens then (Pro*COBOL Programmer's Guide 10.2, 6-23, 6-25)");
            }
            return handle;
        }

        /** `Executing::open_variables`: opens the cursor variables which the answer names in `opens`. */
        void openVariables(Sql s, CobolDescription.Answer a) {
            for (CobolDescription.Pair<CobolDescription.ItemName, List<List<CobolDescription.Cell>>> o : a.opens) {
                CobolDescription.ItemName item = o.first;
                Host h = null;
                for (Host x : s.uses) {
                    if (sameIgnoringCase(withoutColons(x.name), withoutColons(item.text))) {
                        h = x;
                        break;
                    }
                }
                if (h == null) {
                    throw wrong("this cannot open " + item.text + ", as it is not one of its host variables: " + shortly(s.text));
                }
                if (!"Cursor".equals(h.handle)) {
                    throw wrong("the answer in line " + a.line + " of the description of the input opens " + h.name + ", which is not a cursor variable, of SQL-CURSOR");
                }
                long handle = cursorHandle(s, h);
                Open open = new Open();
                open.rows = o.second;
                open.at = new ArrayList<>(List.of(At.row(0)));
                open.size = 1;
                open.holds = true;
                open.database = this.at == null ? null : this.at[1];
                session.variables.put(handle, open);
            }
        }

        /** `Executing::fetch_variable`: FETCH of a cursor variable. */
        Result2 fetchVariable(Sql s, Host host, CobolDescription.Answer answer, Wrong error) {
            long handle = cursorHandle(s, host);
            boolean isTable = s.into.stream().anyMatch(h -> h.occurs != null);
            Integer n = isTable ? Integer.valueOf((int) rowCount(s, null)) : null;
            if (answer != null) {
                Result2 result = n == null ? singleRow(s, answer, description) : severalRows(s, answer, n, description);
                // An error at a row of host tables: the rows before it count (7-6).
                boolean stopped = result.ending.code < 0 && n != null && hasRowsBefore(answer);
                if (stopped) {
                    result.ending.rows = null;
                }
                if (result.ending.code >= 0 || result.count != null) {
                    Open open = session.variables.get(handle);
                    if (open == null) {
                        result.count = result.rows.size();
                    } else {
                        open.fetched += result.rows.size();
                        result.count = open.fetched;
                    }
                }
                return result;
            }
            Open open = session.variables.get(handle);
            if (open == null) {
                throw wrong("not supported: " + shortly(s.text) + ", as the cursor variable " + host.name + " is not open: the manual says that it cannot be fetched from then, but not what happens (Pro*COBOL Programmer's Guide 10.2, 6-25), and the description of the input has no answer for it");
            }
            if (open.endedBy != null) {
                throw wrong("whether the cursor variable " + host.name + " is still open after " + open.endedBy + " depends on the database: the description of the input needs an answer for " + s.text);
            }
            int wanted = n == null ? 1 : n;
            int start = Math.min(open.fetched, open.rows.size());
            int end = Math.min(start + wanted, open.rows.size());
            List<List<CobolDescription.Cell>> rows = new ArrayList<>(open.rows.subList(start, end));
            open.fetched = start + rows.size();
            Result2 r = new Result2();
            if (rows.size() < wanted) {
                r.ending.code = notFound(description, s);
            }
            r.rows = rows;
            r.count = open.fetched;
            return r;
        }
    }

    private static CobolDescription.Value whole(long n) {
        return CobolDescription.Value.number(BigDecimal.valueOf(n));
    }

    private static BigInteger parseI128(String text) {
        if (!text.matches("[+-]?[0-9]+")) {
            return null;
        }
        BigInteger n = new BigInteger(text.startsWith("+") ? text.substring(1) : text);
        return n.bitLength() < 128 ? n : null;
    }

    /** `statements::not_a_number` */
    static String notANumber(String name, byte[] bytes) {
        StringBuilder hex = new StringBuilder();
        for (int i = 0; i < Math.min(bytes.length, 40); i++) {
            hex.append(String.format(Locale.ROOT, "%02X", bytes[i] & 0xFF));
        }
        String error = Cobol.stopsWith163 ? " (error 163, COBRT163: the characters of a numeric item do not agree with its picture)" : "";
        return name + " does not have a valid number in it, but X\"" + hex + "\"" + error;
    }

    /** `lacks` */
    static Wrong lacks(CobolDescription.Answer a, String what, String when) {
        return wrong("the answer in line " + a.line + " of the description of the input needs `" + what + "`, as " + when);
    }

    /** `has_rows_before`: whether the rows of an answer with an error for host tables are those before it, which SQLERRD(3) counts. */
    static boolean hasRowsBefore(CobolDescription.Answer a) {
        return a.line == 0 ? a.ending.rows != null : a.rows != null && a.ending.rows == null;
    }

    /** `several_rows`: for a statement which has INTO with tables, for `n` rows. */
    static Result2 severalRows(Sql s, CobolDescription.Answer a, int n, CobolDescription.Description description) {
        CobolDescription.Ending ending = a.ending.copy();
        List<List<CobolDescription.Cell>> rows;
        if (a.rows == null) {
            if (ending.code < 0 || ending.code == notFound(description, s)) {
                rows = List.of();
            } else {
                throw lacks(a, "rows", "this statement gets rows");
            }
        } else if (a.rows.size() > n) {
            List<List<CobolDescription.Cell>> first = selectedAnyway(s, a, n);
            if (first != null) {
                Result2 r = new Result2();
                r.rows = new ArrayList<>(first);
                r.ending = ending;
                r.count = ending.code >= 0 ? r.rows.size() : null;
                return r;
            }
            throw wrong("the answer in line " + a.line + " of the description of the input has " + a.rows.size() + " rows, but this statement gets " + n + ": " + shortly(s.text));
        } else {
            rows = a.rows;
        }
        if (rows.size() < n && !a.tellsCode) {
            ending.code = notFound(description, s);
        }
        Result2 r = new Result2();
        r.rows = new ArrayList<>(rows);
        r.ending = ending;
        // Pro*COBOL: those before the row of an error are "the number of rows processed successfully" (Programmer's Guide 10.2, 7-6).
        r.count = ending.code >= 0 || s.oracle != null && a.rows != null ? rows.size() : null;
        return r;
    }

    /** `single_row`: for a statement which has INTO. */
    /** A word of `wordsAt`: where it starts and ends, and the word in upper case. */
    record WordAt(int start, int end, String word) {}

    /** `words_at` of to_database.rs: the words of a text outside quotes and parentheses, and the commas outside parentheses. */
    static CobolDescription.Pair<List<WordAt>, List<Integer>> wordsAt(String text) {
        List<WordAt> words = new ArrayList<>();
        List<Integer> commas = new ArrayList<>();
        int depth = 0;
        char quote = 0;
        int start = -1;
        for (int i = 0; i <= text.length(); i++) {
            char c = i < text.length() ? text.charAt(i) : ' ';
            if (quote != 0) {
                if (c == quote) {
                    quote = 0;
                }
                continue;
            }
            if (Character.isLetterOrDigit(c) || c == '_' || c == '$' || c == '#') {
                if (start < 0) {
                    start = i;
                }
                continue;
            }
            if (start >= 0) {
                if (depth == 0) {
                    words.add(new WordAt(start, i, text.substring(start, i).toUpperCase(Locale.ROOT)));
                }
                start = -1;
            }
            switch (c) {
                case '\'', '"' -> quote = c;
                case '(' -> depth++;
                case ')' -> depth = Math.max(0, depth - 1);
                case ',' -> {
                    if (depth == 0) {
                        commas.add(i);
                    }
                }
                default -> {
                }
            }
        }
        return new CobolDescription.Pair<>(words, commas);
    }

    /** `of_one_table` of to_database.rs: null if the query of a cursor of CURRENT OF is of one table, else why not. */
    static String ofOneTable(String query) {
        CobolDescription.Pair<List<WordAt>, List<Integer>> all = wordsAt(query);
        List<WordAt> words = all.first;
        List<String> ends = List.of("WHERE", "GROUP", "ORDER", "FOR", "CONNECT", "START", "HAVING", "MODEL", "WINDOW", "FETCH", "OFFSET");
        int from = -1;
        for (int i = 0; i < words.size(); i++) {
            if (words.get(i).word().equals("FROM")) {
                from = i;
                break;
            }
        }
        if (from < 0) {
            return null;
        }
        int end = query.length();
        for (int i = from + 1; i < words.size(); i++) {
            if (ends.contains(words.get(i).word())) {
                end = words.get(i).start();
                break;
            }
        }
        int at = words.get(from).start();
        boolean several = false;
        for (int c : all.second) {
            several |= c > at && c < end;
        }
        for (WordAt w : words) {
            several |= List.of("JOIN", "UNION", "INTERSECT", "MINUS", "EXCEPT").contains(w.word());
        }
        return several ? "not allowed: CURRENT OF a cursor of more than one table, as its ROWID is not of one table (Pro*COBOL Programmer's Guide 10.2, 5-12)" : null;
    }

    /** `without_for` of to_database.rs: the text of a statement without `FOR :n` or `FOR n` before it (G 7-12). */
    static String withoutFor(String text) {
        String t = text.stripLeading();
        if (t.length() < 3 || !t.substring(0, 3).equalsIgnoreCase("FOR")) {
            return text;
        }
        String rest = t.substring(3);
        if (rest.isEmpty() || !Character.isWhitespace(rest.codePointAt(0))) {
            return text;
        }
        rest = rest.stripLeading();
        int end = rest.length();
        for (int i = rest.isEmpty() ? 0 : Character.charCount(rest.codePointAt(0)); i < rest.length(); ) {
            int c = rest.codePointAt(i);
            if (!(Character.isLetterOrDigit(c) || c == '-' || c == '_' || c == '$' || c == '#')) {
                end = i;
                break;
            }
            i += Character.charCount(c);
        }
        if (rest.startsWith(":") || !rest.isEmpty() && rest.charAt(0) >= '0' && rest.charAt(0) <= '9') {
            return rest.substring(end).stripLeading();
        }
        return text;
    }

    /** `current_of`: where `CURRENT OF name` is in a text: the words CURRENT, OF and the name; null without it. */
    static WordAt[] currentOf(String text) {
        List<WordAt> words = wordsAt(text).first;
        for (int i = 0; i + 2 < words.size(); i++) {
            if (words.get(i).word().equals("CURRENT") && words.get(i + 1).word().equals("OF")) {
                return new WordAt[] {words.get(i), words.get(i + 1), words.get(i + 2)};
            }
        }
        return null;
    }

    /** `with_rowid`: the query of a cursor of CURRENT OF, with FOR UPDATE (G 3-16), and the ROWID of each row as its last column. */
    static String withRowid(String query, String text) {
        String why = ofOneTable(query);
        if (why != null) {
            throw wrong(why + ": " + text);
        }
        List<WordAt> words = wordsAt(query).first;
        WordAt from = null;
        for (WordAt w : words) {
            if (w.word().equals("FROM")) {
                from = w;
                break;
            }
        }
        if (from == null) {
            throw wrong("not supported with a database yet: CURRENT OF a cursor whose query has no FROM: " + text);
        }
        boolean forUpdate = false;
        for (int i = 0; i + 1 < words.size(); i++) {
            forUpdate |= words.get(i).word().equals("FOR") && words.get(i + 1).word().equals("UPDATE");
        }
        return query.substring(0, from.start()).stripTrailing() + ", ROWIDTOCHAR(ROWID) " + query.substring(from.start()).stripTrailing() + (forUpdate ? "" : " FOR UPDATE");
    }

    /** `connect_at`: AT of CONNECT after the user: {"Literal" or "Host", the name}; null without it (G 3-4, 3-5, E-12). */
    static String[] connectAt(String text) {
        int[] chars = text.codePoints().toArray();
        int i = 0;
        while (i < chars.length) {
            int c = chars[i];
            if (c == '\'' || c == '"') {
                i += 1;
                while (i < chars.length && chars[i] != c) {
                    i += 1;
                }
                i += 1;
            } else if (isAtName(c) || c == ':') {
                int start = i;
                i += 1;
                while (i < chars.length && isAtName(chars[i])) {
                    i += 1;
                }
                String word = new String(chars, start, i - start);
                if (!word.equalsIgnoreCase("AT") || word.codePoints().anyMatch(x -> x >= 0x80)) {
                    continue;
                }
                while (i < chars.length && Character.isWhitespace(chars[i])) {
                    i += 1;
                }
                boolean host = i < chars.length && chars[i] == ':';
                int from = host ? i + 1 : i;
                int end = from;
                while (end < chars.length && isAtName(chars[end])) {
                    end += 1;
                }
                return new String[] {host ? "Host" : "Literal", new String(chars, from, end - from)};
            } else {
                i += 1;
            }
        }
        return null;
    }

    private static boolean isAtName(int c) {
        return Character.isLetterOrDigit(c) || c == '_' || c == '-' || c == '$' || c == '#';
    }

    /** `fewer_rows` of to_database.rs */
    static String fewerRows(int n, int most) {
        return "not supported: SELECT INTO host tables of " + most + " rows which finds " + n + ", as no guide tells what Pro*COBOL gives then "
                + "(Pro*COBOL Programmer's Guide 8.1.5 to 26, \"Selecting into Tables\", 10.2, 7-5; Pro*C/C++ Programmer's Guide "
                + "19c, 8.4; OCI Programmer's Guide 19c, OCIStmtExecute)";
    }

    /** The texts of SQL-02145 and SQL-02147 (Database Error Messages 19, 154-7). */
    static final String NOT_ALLOCATED = "SQL-02145: Invalid dynamic descriptor";
    static final String VALUE_RANGE = "SQL-02147: ANSI Dynamic occurrence value out of range";

    /** `RETURNING_ROWS` */
    static final String RETURNING_ROWS = "not supported: RETURNING of more than one row into host variables which are not tables, as no Pro*COBOL Programmer's Guide (8.1.5 to 26; 10.2, 5-7, E-24, E-42, E-65) tells what they get then";

    /** `beyond_rows` */
    static String beyondRows(String name) {
        return "not supported: where the cursor " + name + " is after a FETCH beyond its rows, which no guide tells (OCI Programmer's Guide 19c, OCIStmtFetch2; Pro*C/C++ Programmer's Guide 19c, 6.6.1.3; Pro*COBOL Programmer's Guide 23, 5.6.1.3)";
    }

    static Result2 singleRow(Sql s, CobolDescription.Answer a, CobolDescription.Description description) {
        CobolDescription.Ending ending = a.ending.copy();
        Result2 r = new Result2();
        if (a.rows != null && a.rows.isEmpty() && ending.code == 0) {
            ending.code = notFound(description, s);
            r.ending = ending;
            return r;
        }
        if (a.rows == null) {
            if (ending.code < 0 || ending.code == notFound(description, s)) {
                r.ending = ending;
                return r;
            }
            throw lacks(a, "rows", "this statement gets a row");
        }
        if (a.rows.size() == 1) {
            r.rows = new ArrayList<>(List.of(a.rows.get(0)));
            r.ending = ending;
            return r;
        }
        List<String> w = CobolDescription.words(s.text);
        if (a.rows.size() > 1 && !a.tellsCode && !w.isEmpty() && w.get(0).equals("SELECT") && s.openEsql != null) {
            OpenEsqlOptions o = s.openEsql;
            if (o.checkSingleton == null && !o.ansi92Entry) {
                ending.code = 1;
                ending.state = "21000";
                ending.warnings = new ArrayList<>(List.of(4));
            } else if (Boolean.FALSE.equals(o.checkSingleton)) {
                ending.code = 0;
                ending.state = "00000";
                ending.warnings = new ArrayList<>();
            } else {
                boolean checks = Boolean.TRUE.equals(o.checkSingleton);
                int code = checks ? -811 : -1;
                String by = checks ? "CHECKSINGLETON" : "ANSI92ENTRY";
                throw wrong("not supported: the answer in line " + a.line + " of the description of the input has " + a.rows.size() + " rows for a SELECT INTO, which "
                        + "with " + by + " gives " + code + ", 21000 and SQLWARN4, but the pages of OpenESQL do not tell what the host variables get "
                        + "then; give the answer with its sqlcode: " + shortly(s.text));
            }
            r.rows = new ArrayList<>(List.of(a.rows.get(0)));
            r.ending = ending;
            return r;
        }
        // RETURNING ... INTO of more rows than one, with the answers as with a database.
        if (a.rows.size() > 1 && s.oracle != null && !w.isEmpty() && List.of("INSERT", "UPDATE", "DELETE").contains(w.get(0))) {
            throw wrong(RETURNING_ROWS + ": " + shortly(s.text));
        }
        List<List<CobolDescription.Cell>> first = selectedAnyway(s, a, 1);
        if (first != null) {
            r.rows = new ArrayList<>(first);
            r.ending = ending;
            return r;
        }
        throw wrong("the answer in line " + a.line + " of the description of the input has " + a.rows.size() + " rows, but this statement gets one: " + shortly(s.text));
    }

    /** `selected_anyway`: with SELECT_ERROR=NO, the first rows of a SELECT ... INTO with ORDER BY; null if that is not so. */
    static List<List<CobolDescription.Cell>> selectedAnyway(Sql s, CobolDescription.Answer a, int n) {
        if (a.rows == null) {
            return null;
        }
        List<String> all = CobolDescription.words(s.text);
        boolean isSelect = !all.isEmpty() && (all.get(0).equals("SELECT") || all.get(0).equals("WITH"));
        if (s.oracle == null || s.oracle.selectError || !isSelect || a.rows.size() <= n) {
            return null;
        }
        boolean orderBy = false;
        for (int i = 0; i + 1 < all.size(); i++) {
            if (all.get(i).equals("ORDER") && all.get(i + 1).equals("BY")) {
                orderBy = true;
            }
        }
        if (!orderBy) {
            throw wrong("not supported: the answer in line " + a.line + " of the description of the input has " + a.rows.size() + " rows, but this statement gets " + n + ": with "
                    + "SELECT_ERROR=NO and without ORDER BY a random row is selected (Pro*COBOL Programmer's Guide 10.2, 14-27), so give the "
                    + "rows which it gets: " + shortly(s.text));
        }
        return a.rows.subList(0, n);
    }

    /** `returned`: for a CALL ... INTO, the value which the function returns. */
    static Result2 returned(Sql s, CobolDescription.Answer a, CobolDescription.Description description) {
        CobolDescription.Ending ending = a.ending.copy();
        Result2 r = new Result2();
        r.ending = ending;
        if (a.rows != null && a.rows.size() == 1) {
            r.rows = new ArrayList<>(List.of(a.rows.get(0)));
            return r;
        }
        if (a.rows != null && a.rows.isEmpty()) {
            return r;
        }
        if (a.rows == null) {
            if (ending.code < 0 || ending.code == notFound(description, s)) {
                return r;
            }
            throw lacks(a, "rows", "this statement gets a row");
        }
        throw wrong("the answer in line " + a.line + " of the description of the input has " + a.rows.size() + " rows, but this statement gets one: " + shortly(s.text));
    }

    /** `find_answer`: the next answer for a statement, by its text or by the one which it executes, and by its host variables. */
    static CobolDescription.Answer findAnswer(CobolDescription.Description description, int[] given, Sql s, String at, String other,
            List<CobolDescription.Pair<String, String>> values) {
        List<String> atWords = at == null ? List.of() : CobolDescription.words(at);
        java.util.function.Function<List<String>, List<String>> withAt = w -> {
            List<String> all = new ArrayList<>(atWords);
            all.addAll(w);
            return all;
        };
        List<String> written = CobolDescription.words(s.text);
        List<String> own = withAt.apply(written);
        List<String> uncounted = withAt.apply(withoutCount(written));
        List<String> otherWords = other == null ? null : withAt.apply(CobolDescription.words(other));
        String ownText = withoutPassword(s.text);
        String shown = at == null ? ownText : at + " " + ownText;
        String sText = shortly(shown);
        boolean describes = s.describes != null || s.describesAnsi != null && !s.describesAnsiIsInput || s.describesOracle != null && !s.describesOracleIsBind;
        int otherValues = 0;
        List<Integer> found = new ArrayList<>();
        for (int i = 0; i < description.sql.size(); i++) {
            CobolDescription.Answer a = description.sql.get(i);
            boolean isOwn = a.fits(own) || a.fits(uncounted);
            boolean isOther = otherWords != null && a.fits(otherWords);
            boolean fits;
            if (describes == (a.columns != null)) {
                fits = isOwn || isOther;
            } else if (describes) {
                fits = isOwn && a.rows == null;
            } else {
                fits = false;
            }
            if (!fits) {
                continue;
            }
            boolean isIt = true;
            for (CobolDescription.Pair<String, CobolDescription.Cell> w : a.with) {
                String name = w.first;
                CobolDescription.Pair<String, String> value = null;
                for (CobolDescription.Pair<String, String> v : values) {
                    if (sameIgnoringCase(withoutColons(v.first), name)) {
                        value = v;
                        break;
                    }
                }
                if (value == null) {
                    throw wrong("the answer in line " + a.line + " of the description of the input has " + name + " in `with`, which this does not use: " + sText);
                }
                isIt &= isValue(w.second, value.second);
            }
            if (isIt) {
                found.add(i);
            } else {
                otherValues += 1;
            }
        }
        for (int i : found) {
            if (description.sql.get(i).repeats || given[i] == 0) {
                given[i] += 1;
                return description.sql.get(i);
            }
        }
        String text;
        if (found.isEmpty() && otherValues > 0) {
            List<String> parts = new ArrayList<>();
            for (CobolDescription.Pair<String, String> v : withoutPasswords(s.text, values)) {
                parts.add(v.first + " = " + (v.second == null ? "NULL" : shownRaw(v.second)));
            }
            text = "the description of the input has no answer with " + String.join(", ", parts) + " for " + sText;
        } else if (found.isEmpty()) {
            text = "the description of the input has no answer for " + sText;
        } else {
            text = "the description of the input has an answer for this " + found.size() + " times, but not once more: " + sText;
        }
        if (other != null) {
            text += ", which is " + shortly(other);
        }
        throw wrong(text);
    }

    /** `too_many_for_tables`: SQL-02112 of SELECT INTO host tables of Pro*COBOL, after which what SQLERRD(3) has is not known. */
    static boolean tooManyForTables(Sql s, CobolDescription.Ending ending) {
        return s.oracle != null && ending.code == -2112 && !s.action.is("Fetch") && s.into.stream().anyMatch(h -> h.occurs != null);
    }

    /** `not_found`: the SQLCODE at the end of the rows. */
    static int notFound(CobolDescription.Description description, Sql s) {
        if (description.notFound != null) {
            return description.notFound;
        }
        return s.oracle == null ? 100 : s.oracle.endOfFetch;
    }

    /** `outcome`: which condition of WHENEVER the SQLCODE is; null for none. */
    static Outcome outcome(CobolDescription.Description description, Sql s, CobolDescription.Ending ending, boolean warned) {
        int code = ending.code;
        if (s.openEsql != null && s.openEsql.testSqlstate) {
            String state;
            if (ending.state != null) {
                state = ending.state;
            } else if (code == 0) {
                state = "00000";
            } else if (code == notFound(description, s)) {
                state = "02000";
            } else {
                throw wrong("with TESTSQLSTATE WHENEVER looks at SQLSTATE, which the answer with SQLCODE " + code + " does not give: add `sqlstate`");
            }
            String c = state.substring(0, Math.min(2, state.length()));
            return switch (c) {
                case "00" -> null;
                case "01" -> Outcome.WARNING;
                case "02" -> Outcome.NOT_FOUND;
                default -> Outcome.ERROR;
            };
        }
        if (code == 0) {
            return warned ? Outcome.WARNING : null;
        }
        if (code == notFound(description, s)) {
            return Outcome.NOT_FOUND;
        }
        if (code < 0) {
            return Outcome.ERROR;
        }
        if (code == 1) {
            return Outcome.WARNING;
        }
        return s.openEsql != null ? null : Outcome.WARNING;
    }

    /**
     * `binds`: the bind variables of the text of a statement, those after RETURNING ... INTO, and whether there is
     * one between RETURNING and INTO. A question mark has no name (null).
     */
    static CobolDescription.Pair<List<String>, List<String>> binds(String text) {
        Binds b = bindsOf(text);
        return new CobolDescription.Pair<>(b.inputs, b.outputs);
    }

    /** What `binds` gives: the inputs, the outputs, and `strange`, whether a bind variable is between RETURNING and INTO. */
    record Binds(List<String> inputs, List<String> outputs, boolean strange) {
    }

    static Binds bindsOf(String text) {
        if (CobolDatabase.makesTrigger(text)) {
            return new Binds(new ArrayList<>(), new ArrayList<>(), false);
        }
        int[] b = text.codePoints().toArray();
        List<CobolDatabase.RowPattern> patterns = CobolDatabase.rowPatterns(b);
        List<String> inputs = new ArrayList<>();
        List<String> outputs = new ArrayList<>();
        boolean strange = false;
        boolean returning = false;
        boolean into = false;
        int depth = 0;
        int i = 0;
        while (i < b.length) {
            int c = b[i];
            if (c == '\'' || c == '"') {
                i = CobolDatabase.quoteEnd(b, i);
            } else if (c == '-' && i + 1 < b.length && b[i + 1] == '-') {
                while (i < b.length && b[i] != '\n') {
                    i += 1;
                }
            } else if (c == '/' && i + 1 < b.length && b[i + 1] == '*') {
                i += 2;
                while (i + 1 < b.length && !(b[i] == '*' && b[i + 1] == '/')) {
                    i += 1;
                }
                i += 2;
            } else if (c == '(') {
                depth += 1;
                i += 1;
            } else if (c == ')') {
                depth = Math.max(depth - 1, 0);
                i += 1;
            } else if (c == ':' && i + 1 < b.length && (isAsciiAlphabetic(b[i + 1]) || b[i + 1] == '_' || b[i + 1] == '$' || b[i + 1] == '#')) {
                int end = i + 1;
                while (end < b.length && (isAsciiAlphanumeric(b[end]) || b[end] == '_' || b[end] == '$' || b[end] == '#' || b[end] == '-')) {
                    end += 1;
                }
                String name = new String(b, i + 1, end - i - 1);
                while (name.endsWith("-")) {
                    name = name.substring(0, name.length() - 1);
                }
                if (into) {
                    outputs.add(name);
                } else if (returning) {
                    strange = true;
                } else {
                    inputs.add(name);
                }
                i = end;
            } else if (c == '?' && CobolDatabase.inPattern(patterns, i)) {
                i += 1;
            } else if (c == '?') {
                if (into) {
                    outputs.add(null);
                } else if (returning) {
                    strange = true;
                } else {
                    inputs.add(null);
                }
                i += 1;
            } else if (isAsciiAlphabetic(c) || c == '_') {
                int end = i;
                while (end < b.length && (isAsciiAlphanumeric(b[end]) || b[end] == '_')) {
                    end += 1;
                }
                String word = new String(b, i, end - i).toUpperCase(Locale.ROOT);
                if (depth == 0 && (word.equals("RETURNING") || word.equals("RETURN"))) {
                    returning = true;
                }
                if (depth == 0 && returning && word.equals("INTO")) {
                    into = true;
                }
                i = end;
            } else {
                i += 1;
            }
        }
        return new Binds(inputs, outputs, strange);
    }

    private static boolean isAsciiAlphabetic(int c) {
        return c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z';
    }

    private static boolean isAsciiAlphanumeric(int c) {
        return isAsciiAlphabetic(c) || c >= '0' && c <= '9';
    }

    // -- dates and times of OpenESQL (sql/datetime.rs) --------------------------------------------------------

    private static char dateDelimiter(OpenEsqlOptions o) {
        if (o.dateDelimiter != null) {
            return o.dateDelimiter;
        }
        return switch (o.date) {
            case "Usa" -> '/';
            case "Eur" -> '.';
            default -> '-';
        };
    }

    private static char timeDelimiter(OpenEsqlOptions o) {
        if (o.timeDelimiter != null) {
            return o.timeDelimiter;
        }
        return o.time.equals("Dots") ? '.' : ':';
    }

    /** `datetime::shown`: what a PIC X host variable gets for a value of the database. */
    static String shownDatetime(CobolDescription.Datetime d, OpenEsqlOptions o) throws CobolDescription.Why {
        String fraction = d.fraction == null ? "" : "." + d.fraction;
        if (d.date != null && d.time != null && o.timestampSeparator == '-') {
            return String.format(Locale.ROOT, "%04d-%02d-%02d-%02d.%02d.%02d", d.date[0], d.date[1], d.date[2], d.time[0], d.time[1], d.time[2]) + fraction;
        }
        if (d.date != null && d.time != null) {
            return String.format(Locale.ROOT, "%04d-%02d-%02d", d.date[0], d.date[1], d.date[2]) + o.timestampSeparator
                    + String.format(Locale.ROOT, "%02d:%02d:%02d", d.time[0], d.time[1], d.time[2]) + fraction;
        }
        if (d.date != null) {
            char c = dateDelimiter(o);
            int y = d.date[0];
            int m = d.date[1];
            int day = d.date[2];
            return switch (o.date) {
                case "Usa" -> String.format(Locale.ROOT, "%02d%c%02d%c%04d", m, c, day, c, y);
                case "Eur" -> String.format(Locale.ROOT, "%02d%c%02d%c%04d", day, c, m, c, y);
                default -> String.format(Locale.ROOT, "%04d%c%02d%c%02d", y, c, m, c, day);
            };
        }
        char c = timeDelimiter(o);
        int h = d.time[0];
        int min = d.time[1];
        int sec = d.time[2];
        if (!o.time.equals("Usa")) {
            return String.format(Locale.ROOT, "%02d%c%02d%c%02d", h, c, min, c, sec);
        }
        if (h == 0) {
            throw new CobolDescription.Why(String.format(Locale.ROOT, "not supported: the time %02d:%02d:%02d with TIME=USA, as its page has 00:00 AM as a special case, but does "
                    + "not tell whether a time before 1 AM is put as 12 or as 00 (GUID-CEFF4D8D)", h, min, sec));
        }
        int hour = h == 12 ? 12 : h >= 13 ? h - 12 : h;
        String half = h >= 12 ? "PM" : "AM";
        return String.format(Locale.ROOT, "%02d%c%02d %s", hour, c, min, half);
    }

    // -- the records of dates and times of OpenESQL (sql/records.rs) --------------------------------------------

    /** `records::sent`: what the record holds, as text; the fraction is "passed left justified" (rkz1742952528124). */
    static String recordSent(String kind, boolean isLittle, byte[] bytes) throws CobolDescription.Why {
        boolean isStamp = kind.startsWith("Timestamp");
        int at = 0;
        List<String> out = new ArrayList<>();
        if (!kind.equals("TimeRecord")) {
            String text = String.format(Locale.ROOT, "%04d-%02d-%02d", (short) numberAt(bytes, 0, 2, isLittle), numberAt(bytes, 2, 2, isLittle), numberAt(bytes, 4, 2, isLittle));
            at = 6;
            if (CobolDescription.Datetime.dateOf(text) == null) {
                throw new CobolDescription.Why("it holds the date " + text + ", which there is not");
            }
            out.add(text);
        }
        if (!kind.equals("DateRecord")) {
            String text = String.format(Locale.ROOT, "%02d:%02d:%02d", numberAt(bytes, at, 2, isLittle), numberAt(bytes, at + 2, 2, isLittle), numberAt(bytes, at + 4, 2, isLittle));
            at += 6;
            if (CobolDescription.Datetime.timeOf(text) == null) {
                throw new CobolDescription.Why("it holds the time " + text + ", which there is not");
            }
            if (isStamp) {
                long n = numberAt(bytes, at, 4, isLittle);
                at += 4;
                if (n > 999_999_999) {
                    throw new CobolDescription.Why("it holds the fraction " + n + ", which has more than 9 digits");
                }
                if (n > 0) {
                    text += "." + String.format(Locale.ROOT, "%09d", n).replaceAll("0+$", "");
                }
            }
            out.add(text);
        }
        if (kind.equals("TimestampOffsetRecord")) {
            int h = (short) numberAt(bytes, at, 2, isLittle);
            int m = (short) numberAt(bytes, at + 2, 2, isLittle);
            if (h < -14 || h > 14 || m < -59 || m > 59 || h * m < 0) {
                throw new CobolDescription.Why("it holds the offset of " + h + " hours and " + m + " minutes, which are not of one sign, from -14 to 14 and from -59 to 59");
            }
            out.add((h < 0 || m < 0 ? "-" : "+") + String.format(Locale.ROOT, "%02d:%02d", Math.abs(h), Math.abs(m)));
        }
        return String.join(" ", out);
    }

    /** The binary number of `size` bytes at `at`, without a sign. */
    private static long numberAt(byte[] bytes, int at, int size, boolean isLittle) {
        long n = 0;
        for (int i = 0; i < size; i++) {
            n = n << 8 | bytes[isLittle ? at + size - 1 - i : at + i] & 0xFF;
        }
        return n;
    }

    /** `records::Received` */
    static final class RecordReceived {
        byte[] bytes = new byte[0];
        boolean hasFraction;
        boolean hasNegativeMinutes;
        boolean losesFraction;

        void put(long n, int size, boolean isLittle) {
            byte[] all = Arrays.copyOf(bytes, bytes.length + size);
            for (int i = 0; i < size; i++) {
                all[bytes.length + (isLittle ? i : size - 1 - i)] = (byte) (n >> 8 * i);
            }
            bytes = all;
        }
    }

    /** `records::received`: the items of the record for a text of its form, or null for another text. */
    static RecordReceived recordReceived(String kind, boolean isLittle, String given) {
        boolean isStamp = kind.startsWith("Timestamp");
        int end = given.length();
        while (end > 0 && given.charAt(end - 1) == ' ') {
            end -= 1;
        }
        String[] words = given.substring(0, end).split(" ", -1);
        int wanted = kind.equals("TimestampOffsetRecord") ? 3 : isStamp ? 2 : 1;
        if (words.length != wanted) {
            return null;
        }
        int at = 0;
        RecordReceived out = new RecordReceived();
        if (!kind.equals("TimeRecord")) {
            int[] date = CobolDescription.Datetime.dateOf(words[at++]);
            if (date == null) {
                return null;
            }
            for (int n : date) {
                out.put(n, 2, isLittle);
            }
        }
        if (!kind.equals("DateRecord")) {
            String word = words[at++];
            int dot = word.indexOf('.');
            String digits = dot < 0 ? "0" : word.substring(dot + 1);
            if (digits.isEmpty() || digits.length() > 9 || !digits.chars().allMatch(c -> c >= '0' && c <= '9')) {
                return null;
            }
            int[] time = CobolDescription.Datetime.timeOf(dot < 0 ? word : word.substring(0, dot));
            if (time == null) {
                return null;
            }
            for (int n : time) {
                out.put(n, 2, isLittle);
            }
            long fraction = Long.parseLong(digits);
            if (isStamp) {
                out.put(fraction, 4, isLittle);
                out.hasFraction = fraction != 0;
            } else {
                out.losesFraction = fraction != 0;
            }
        }
        if (at < words.length) {
            String zone = words[at];
            if (!zone.startsWith("+") && !zone.startsWith("-")) {
                return null;
            }
            int[] offset = CobolDescription.Datetime.timeOf(zone.substring(1) + ":00");
            if (offset == null || offset[0] > 14) {
                return null;
            }
            int sign = zone.startsWith("-") ? -1 : 1;
            out.put(sign * offset[0], 2, isLittle);
            out.put(sign * offset[1], 2, isLittle);
            out.hasNegativeMinutes = sign < 0 && offset[1] != 0;
        }
        return out;
    }

    /** `datetime::detected`: with DETECTDATE, a date, time or timestamp in a PIC X host variable as ISO 8601 has it; null if none. */
    static String detected(String text, OpenEsqlOptions o) {
        CobolDescription.Datetime d = timestamp(text, o);
        if (d == null) {
            d = dateIn(text, o);
        }
        if (d == null) {
            d = timeIn(text, o);
        }
        return d == null ? null : d.iso();
    }

    /** `datetime::three` */
    private static int[] three(String text, char c, int[] widths) {
        String[] parts = text.split(java.util.regex.Pattern.quote(String.valueOf(c)), -1);
        if (parts.length != 3) {
            return null;
        }
        int[] out = new int[3];
        for (int i = 0; i < 3; i++) {
            if (parts[i].length() != widths[i]) {
                return null;
            }
            Integer n = CobolDescription.number(parts[i]);
            if (n == null) {
                return null;
            }
            out[i] = n;
        }
        return out;
    }

    private static int[] validDate(int y, int m, int d) {
        return m >= 1 && m <= 12 && d >= 1 && d <= CobolDescription.daysIn(y, m) ? new int[] {y, m, d} : null;
    }

    private static int[] validTime(int h, int m, int s) {
        return h < 24 && m < 60 && s < 60 ? new int[] {h, m, s} : null;
    }

    /** `datetime::date` */
    private static CobolDescription.Datetime dateIn(String text, OpenEsqlOptions o) {
        char c = dateDelimiter(o);
        int[] date;
        switch (o.date) {
            case "Usa" -> {
                int[] t = three(text, c, new int[] {2, 2, 4});
                date = t == null ? null : validDate(t[2], t[0], t[1]);
            }
            case "Eur" -> {
                int[] t = three(text, c, new int[] {2, 2, 4});
                date = t == null ? null : validDate(t[2], t[1], t[0]);
            }
            default -> {
                int[] t = three(text, c, new int[] {4, 2, 2});
                date = t == null ? null : validDate(t[0], t[1], t[2]);
            }
        }
        return date == null ? null : new CobolDescription.Datetime(date, null, null);
    }

    /** `datetime::time` */
    private static CobolDescription.Datetime timeIn(String text, OpenEsqlOptions o) {
        char c = timeDelimiter(o);
        int[] time;
        if (o.time.equals("Usa")) {
            time = usaTime(text, c);
        } else {
            int[] t = three(text, c, new int[] {2, 2, 2});
            time = t == null ? null : validTime(t[0], t[1], t[2]);
        }
        return time == null ? null : new CobolDescription.Datetime(null, time, null);
    }

    /** `datetime::usa_time` */
    private static int[] usaTime(String text, char c) {
        int space = text.lastIndexOf(' ');
        if (space < 0) {
            return null;
        }
        String clock = text.substring(0, space);
        String half = asciiUpper(text.substring(space + 1));
        boolean pm;
        if (half.equals("AM")) {
            pm = false;
        } else if (half.equals("PM")) {
            pm = true;
        } else {
            return null;
        }
        int at = clock.indexOf(c);
        Integer h;
        Integer m;
        if (at >= 0) {
            String hh = clock.substring(0, at);
            String mm = clock.substring(at + 1);
            if (hh.length() < 1 || hh.length() > 2 || mm.length() != 2) {
                return null;
            }
            h = CobolDescription.number(hh);
            m = CobolDescription.number(mm);
        } else if (clock.length() >= 1 && clock.length() <= 2) {
            h = CobolDescription.number(clock);
            m = 0;
        } else {
            return null;
        }
        if (h == null || m == null) {
            return null;
        }
        int hour;
        if (h == 0 && !pm && m == 0) {
            hour = 0;
        } else if (h == 12 && !pm) {
            hour = 0;
        } else if (h == 12) {
            hour = 12;
        } else if (h >= 1 && h <= 11 && !pm) {
            hour = h;
        } else if (h >= 1 && h <= 11) {
            hour = h + 12;
        } else {
            return null;
        }
        return validTime(hour, m, 0);
    }

    /** `datetime::timestamp` */
    private static CobolDescription.Datetime timestamp(String text, OpenEsqlOptions o) {
        byte[] bytes = text.getBytes(StandardCharsets.UTF_8);
        if (bytes.length < 21 || (bytes[10] & 0xC0) == 0x80 || (bytes[11] & 0xC0) == 0x80) {
            return null;
        }
        String date = new String(bytes, 0, 10, StandardCharsets.UTF_8);
        String afterDate = new String(bytes, 10, bytes.length - 10, StandardCharsets.UTF_8);
        int separator = afterDate.codePointAt(0);
        byte[] restBytes = Arrays.copyOfRange(bytes, 11, bytes.length);
        if (!isAscii(restBytes) || restBytes.length <= 8 || restBytes[8] != '.') {
            return null;
        }
        String rest = new String(restBytes, StandardCharsets.US_ASCII);
        String time = rest.substring(0, 8);
        String fraction = rest.substring(9);
        if (fraction.isEmpty() || fraction.length() > 9 || !fraction.chars().allMatch(ch -> ch >= '0' && ch <= '9')) {
            return null;
        }
        char delimiter = time.charAt(2);
        boolean allowed;
        if (o.timestampSeparator == '-') {
            allowed = separator == '-' && delimiter == '.' || (separator == ' ' || separator == 'T') && (delimiter == '.' || delimiter == ':');
        } else {
            allowed = separator == o.timestampSeparator && delimiter == ':';
        }
        if (!allowed) {
            return null;
        }
        int[] d = three(date, '-', new int[] {4, 2, 2});
        int[] dv = d == null ? null : validDate(d[0], d[1], d[2]);
        int[] t = three(time, delimiter, new int[] {2, 2, 2});
        int[] tv = t == null ? null : validTime(t[0], t[1], t[2]);
        if (dv == null || tv == null) {
            return null;
        }
        return new CobolDescription.Datetime(dv, tv, fraction);
    }
}
