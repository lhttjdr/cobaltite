import java.math.BigDecimal;
import java.math.BigInteger;
import java.math.MathContext;
import java.math.RoundingMode;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.function.IntFunction;

/**
 * JSON GENERATE, XML GENERATE and JSON PARSE: the rules of `cobaltite_description::markup` in Java, for the classes
 * which are made of COBOL. XML PARSE is not here: the translation refuses it.
 *
 * <p>Each method has the name of the Rust function in lowerCamelCase, or a comment which names it, and its place in the
 * same order, so that a difference is easy to find; the texts of errors are those of the Rust. The tests of the
 * interpreter run in Java as well and compare both (crates/cobaltite-java/tests/markup.rs).
 *
 * <p>A statement is a constant of its class, which {@link #generateOf} or {@link #parseOf} reads from the JSON which
 * serde makes of it. What executes it gets the storage of its items, and what finds the numbers of occurrences and the
 * names of a namespace when they are used.
 */
final class CobolMarkup {

    private CobolMarkup() {
    }

    /** `Problem::Text`: why the run ends. */
    private static IllegalStateException wrong(String text) {
        return new IllegalStateException(text);
    }

    private static IllegalStateException unsupported(String text) {
        return wrong("not supported: " + text);
    }

    // -- the statements (cobaltite_runtime::markup) --------------------------------------------------------------

    /** An item: where it is in the group or table of its statement, and what it is. */
    private static final class Item {
        final String name;
        final CobolDescription.Kind kind;
        /** Of an edited item: `Editing::symbol_codes`, its digits and scale, and BLANK WHEN ZERO. */
        final String codes;
        final boolean isNumericEdited;
        final int digits;
        final int scale;
        final boolean blankWhenZero;
        /** Where its first occurrence is, and how far apart those of each table around it are. */
        final int offset;
        /** Which of the items outside the group it is, -1 for one in it. */
        final int outside;
        final int[] strides;
        final int size;

        Item(Map<String, Object> o) {
            name = (String) o.get("name");
            kind = CobolSql.kindOf(o.get("kind"));
            codes = (String) o.get("codes");
            Map<String, Object> edited = codes == null ? null : CobolSql.object(CobolSql.content(o.get("kind")));
            isNumericEdited = edited != null && CobolSql.bool(edited.get("is_numeric"));
            digits = edited == null ? 0 : (int) CobolSql.integer(edited.get("digits"));
            scale = edited == null ? 0 : (int) CobolSql.integer(edited.get("scale"));
            blankWhenZero = edited != null && CobolSql.bool(edited.get("blank_when_zero"));
            outside = o.get("outside") == null ? -1 : (int) CobolSql.integer(o.get("outside"));
            offset = (int) CobolSql.integer(o.get("offset"));
            strides = CobolSql.list(o.get("strides")).stream().mapToInt(s -> (int) CobolSql.integer(s)).toArray();
            size = (int) CobolSql.integer(o.get("size"));
        }

        static Item of(Object o) {
            return o == null ? null : new Item(CobolSql.object(o));
        }

        /** The storage of an occurrence, with how many occurrences are before it for each table it is in. */
        Cobol.Area in(Cobol.Area root, List<Integer> numbers) {
            int at = offset;
            for (int i = 0; i < strides.length; i++) {
                at += strides[i] * numbers.get(i);
            }
            return root.within(at, size);
        }

        /** `is_numeric` */
        boolean isNumeric() {
            return kind.is == CobolDescription.Kind.Is.NUMBER || kind.is == CobolDescription.Kind.Is.FLOATING || isNumericEdited;
        }

        boolean isEdited() {
            return codes != null;
        }

        /** `Editing::places` */
        int places() {
            int count = 0;
            for (int i = 0; i < codes.length(); i += hasMark(codes.charAt(i)) ? 2 : 1) {
                count += codes.charAt(i) == 'I' ? 0 : 1;
            }
            return count;
        }

        private static boolean hasMark(char tag) {
            return "ZFLI.".indexOf(tag) >= 0;
        }

        /** `Editing::edit_text` and `Editing::edit_national`: `width` bytes for each character. */
        byte[] edited(byte[] text, int width) {
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            int next = 0;
            for (int i = 0; i < codes.length(); i += hasMark(codes.charAt(i)) ? 2 : 1) {
                boolean isInserted = codes.charAt(i) == 'I';
                if (!isInserted && next + width <= text.length) {
                    out.write(text, next, width);
                    next += width;
                    continue;
                }
                if (width == 2) {
                    out.write(0);
                }
                out.write(isInserted ? codes.charAt(i + 1) : ' ');
            }
            return out.toByteArray();
        }

        /** `Editing::edit_number`: all of its characters. */
        byte[] edited(BigDecimal number) {
            String text = Cobol.pad(Cobol.edit(number, codes, digits, scale, blankWhenZero), kind.isNational() ? size / 2 : size);
            byte[] narrow = text.getBytes(StandardCharsets.ISO_8859_1);
            return kind.isNational() ? CobolDescription.widen(narrow) : narrow;
        }
    }

    /** `Figurative`: which one, and what is repeated of the last three. */
    private static final class Figurative {
        final String is;
        final byte[] repeated;

        Figurative(Object o) {
            is = CobolSql.variant(o);
            Object c = CobolSql.content(o);
            if (c == null) {
                repeated = null;
                return;
            }
            List<Object> all = is.equals("Character") ? List.of(c) : CobolSql.list(c);
            repeated = new byte[all.size()];
            for (int i = 0; i < repeated.length; i++) {
                repeated[i] = (byte) CobolSql.integer(all.get(i));
            }
        }

        static List<Figurative> all(Object o) {
            List<Figurative> out = new ArrayList<>();
            CobolSql.list(o).forEach(f -> out.add(new Figurative(f)));
            return out;
        }

        boolean isZero() {
            return is.equals("Zero");
        }

        /** `figurative_bytes` */
        byte[] bytes(int length) {
            return cycled(switch (is) {
                case "Zero" -> new byte[] {'0'};
                case "Space" -> new byte[] {' '};
                case "HighValue" -> new byte[] {(byte) 0xFF};
                case "LowValue" -> new byte[] {0};
                case "Quote" -> new byte[] {'"'};
                default -> repeated;
            }, length);
        }

        /** `national_figurative` */
        byte[] national(int length) {
            return cycled(switch (is) {
                case "HighValue" -> new byte[] {(byte) 0xFF, (byte) 0xFF};
                case "AllNational" -> repeated;
                case "Character", "All" -> CobolDescription.national(repeated);
                default -> CobolDescription.widen(bytes(1));
            }, length);
        }

        private static byte[] cycled(byte[] one, int length) {
            byte[] out = new byte[one.length == 0 ? 0 : length];
            for (int i = 0; i < out.length; i++) {
                out[i] = one[i % one.length];
            }
            return out;
        }
    }

    /** `Flag`: the values of an item with one character. */
    private static final class Flag {
        final List<int[]> yes = new ArrayList<>();
        final Integer no;

        Flag(Object o) {
            Map<String, Object> flag = CobolSql.object(o);
            for (Object range : CobolSql.list(flag.get("yes"))) {
                List<Object> ends = CobolSql.list(range);
                yes.add(new int[] {(int) CobolSql.integer(ends.get(0)), (int) CobolSql.integer(ends.get(1))});
            }
            no = flag.get("no") == null ? null : Integer.valueOf((int) CobolSql.integer(flag.get("no")));
        }

        /** `has` */
        boolean has(byte value) {
            int v = value & 0xFF;
            return yes.stream().anyMatch(r -> r[0] <= v && v <= r[1]);
        }

        byte value(boolean isYes) {
            return (byte) (isYes ? yes.get(0)[0] : (int) no);
        }
    }

    /** `Indicator`: an item which tells whether another one is null. */
    private static final class Indicator {
        final Item place;
        final Flag flag;

        Indicator(Map<String, Object> o) {
            place = Item.of(o.get("place"));
            flag = new Flag(o.get("flag"));
        }
    }

    /** How many occurrences a table has: always as many, or what the statement finds by a number. */
    private static final class Table {
        final BigDecimal count;
        final int which;
        final BigInteger min;
        final BigInteger max;

        Table(Map<String, Object> o) {
            count = (BigDecimal) o.get("count");
            which = (int) CobolSql.integer(o.get("which"));
            min = ((BigDecimal) o.get("min")).toBigIntegerExact();
            max = ((BigDecimal) o.get("max")).toBigIntegerExact();
        }
    }

    private enum Role {
        ELEMENT, ATTRIBUTE, CONTENT
    }

    /** `Element`: an item of what is generated or parsed. */
    private static final class Element {
        final String name;
        final boolean isExact;
        final Item place;
        final boolean isAlphabetic;
        final Table occurs;
        /** Null for an elementary item. */
        final List<Element> items;
        final Role role;
        final boolean isSuppressed;
        final List<Figurative> unless;
        final Flag bool;
        /** `nulls` */
        final List<Figurative> nothing;
        final List<Indicator> indicators = new ArrayList<>();
        /** `indicator_names`, in lower case. */
        final List<String> indicatorNames = new ArrayList<>();
        final boolean ignoresNull;

        Element(Object json) {
            Map<String, Object> o = CobolSql.object(json);
            name = (String) o.get("name");
            isExact = CobolSql.bool(o.get("is_exact"));
            place = Item.of(o.get("place"));
            isAlphabetic = CobolSql.bool(o.get("is_alphabetic"));
            occurs = o.get("occurs") == null ? null : new Table(CobolSql.object(o.get("occurs")));
            items = o.get("items") == null ? null : new ArrayList<>();
            if (items != null) {
                CobolSql.list(o.get("items")).forEach(i -> items.add(new Element(i)));
            }
            role = Role.valueOf(((String) o.get("role")).toUpperCase(Locale.ROOT));
            isSuppressed = CobolSql.bool(o.get("is_suppressed"));
            unless = Figurative.all(o.get("unless"));
            bool = o.get("boolean") == null ? null : new Flag(o.get("boolean"));
            nothing = Figurative.all(o.get("nulls"));
            CobolSql.list(o.get("indicators")).forEach(i -> indicators.add(new Indicator(CobolSql.object(i))));
            CobolSql.list(o.get("indicator_names")).forEach(n -> indicatorNames.add(Filler.lower((String) n)));
            ignoresNull = CobolSql.bool(o.get("ignores_null"));
        }

        List<Element> itemsOrNone() {
            return items == null ? List.of() : items;
        }

        /** `suppresses` */
        boolean suppresses() {
            return isSuppressed || !unless.isEmpty() || itemsOrNone().stream().anyMatch(Element::suppresses);
        }

        /** `is_all_suppressed` */
        boolean isAllSuppressed() {
            return isSuppressed || items != null && items.stream().allMatch(Element::isAllSuppressed);
        }

        /** `has_indicator` */
        boolean hasIndicator() {
            return !indicators.isEmpty() || itemsOrNone().stream().anyMatch(Element::hasIndicator);
        }
    }

    /** `Unsettled`: the points of behaviour no manual settles, each with the text of its refusal. */
    private static final class Unsettled {
        private final List<Object> points;

        Unsettled(Object o) {
            points = CobolSql.list(o);
        }

        /** `Unsettled::refusal` */
        IllegalStateException refusal(String code, String place) {
            for (Object p : points) {
                List<Object> point = CobolSql.list(p);
                if (point.get(0).equals(code)) {
                    return unsupported(place + " (" + point.get(1) + ")");
                }
            }
            return unsupported(place + " (" + code + " was not decided when the statement was lowered, which is a defect of Cobaltite)");
        }
    }

    /** `Generate`: JSON GENERATE or XML GENERATE. */
    static final class Generate {
        private final boolean isGnucobol;
        private final boolean isXml;
        private final boolean hasDeclaration;
        private final Name namespace;
        private final Name prefix;
        /** `XmlForm::suppresses` */
        private final boolean leavesOut;
        private final Item into;
        private final Item count;
        private final Element from;
        private final boolean isOmitted;
        private final char point;
        private final boolean isMicroFocus;
        /** The name of the group, or of the item. */
        private final String group;
        private final Unsettled unsettled;

        private Generate(Map<String, Object> statement) {
            isGnucobol = CobolSql.bool(statement.get("is_gnucobol"));
            Map<String, Object> o = CobolSql.object(statement.get("statement"));
            isXml = o.get("xml") != null;
            Map<String, Object> xml = isXml ? CobolSql.object(o.get("xml")) : Map.of();
            hasDeclaration = isXml && CobolSql.bool(xml.get("has_declaration"));
            namespace = Name.of(xml.get("namespace"));
            prefix = Name.of(xml.get("prefix"));
            leavesOut = isXml && CobolSql.bool(xml.get("suppresses"));
            into = Item.of(o.get("into"));
            count = Item.of(o.get("count"));
            Map<String, Object> shape = CobolSql.object(o.get("from"));
            from = new Element(shape.get("element"));
            isOmitted = CobolSql.bool(shape.get("is_omitted"));
            group = Item.of(shape.get("place")).name;
            point = ((String) o.get("point")).charAt(0);
            isMicroFocus = CobolSql.bool(o.get("micro_focus"));
            unsettled = new Unsettled(o.get("unsettled"));
        }
    }

    /** The characters of a namespace or its prefix: a literal, or what the statement finds by a number. */
    private static final class Name {
        final String text;
        final int which;
        final boolean isNational;

        private Name(Map<String, Object> o) {
            text = (String) o.get("text");
            which = (int) CobolSql.integer(o.get("which"));
            isNational = CobolSql.bool(o.get("is_national"));
        }

        static Name of(Object o) {
            return o == null ? null : new Name(CobolSql.object(o));
        }
    }

    /** `ParseJson` */
    static final class Parse {
        private final Item text;
        private final Item place;
        private final Element into;
        private final boolean isOmitted;
        private final boolean isMicroFocus;
        /** `ParseJson::encoding`; null where characters other than ASCII are refused. */
        private final String encoding;
        /** `ParseJson::detail`: the line of the statement for WITH DETAIL, else 0, and whether its messages are written. */
        private final int detailLine;
        private final boolean isDetailWritten;
        /** `ParseJson::indicating`: `AtNull`, and what else the policy accepts. */
        private final String atNull;
        private final boolean fillsMissing;
        private final boolean passesNames;
        private final Unsettled unsettled;

        private Parse(Map<String, Object> o) {
            text = Item.of(o.get("text"));
            Map<String, Object> shape = CobolSql.object(o.get("into"));
            place = Item.of(shape.get("place"));
            into = new Element(shape.get("element"));
            isOmitted = CobolSql.bool(shape.get("is_omitted"));
            isMicroFocus = CobolSql.bool(o.get("micro_focus"));
            encoding = (String) o.get("encoding");
            Map<String, Object> detail = o.get("detail") == null ? null : CobolSql.object(o.get("detail"));
            detailLine = detail == null ? 0 : ((Number) detail.get("line")).intValue();
            Map<String, Object> indicating = CobolSql.object(o.get("indicating"));
            atNull = (String) indicating.get("at_null");
            fillsMissing = CobolSql.bool(indicating.get("fills_missing"));
            passesNames = CobolSql.bool(indicating.get("passes_names"));
            isDetailWritten = detail != null && CobolSql.bool(detail.get("is_written"));
            unsettled = new Unsettled(o.get("unsettled"));
        }
    }

    /**
     * JSON GENERATE or XML GENERATE, of the JSON which the translation makes of it (`markup.rs`): in pieces, as a constant
     * of Java has 65535 bytes at most.
     */
    static Generate generateOf(String... json) {
        return new Generate(CobolSql.object(CobolSql.Json.read(String.join("", json))));
    }

    /** JSON PARSE, of the JSON which the translation makes of it, in pieces. */
    static Parse parseOf(String... json) {
        return new Parse(CobolSql.object(CobolSql.Json.read(String.join("", json))));
    }

    // -- bytes ---------------------------------------------------------------------------------------------------

    /** `statements::occurrences`: how many occurrences the table at the end of `name` has, for its length. */
    static int occurrences(BigDecimal count, long max, String name) {
        BigInteger n = count.stripTrailingZeros().scale() > 0 ? BigInteger.ONE.negate() : count.toBigInteger();
        if (n.signum() < 0 || n.compareTo(BigInteger.valueOf(max)) > 0) {
            throw wrong("the number of occurrences in " + name + " is " + n + ", and has to be from 0 to " + max);
        }
        return n.intValueExact();
    }

    /** The bytes of `item`, which are in `area`: ends the run if some of them are not known, as the interpreter does. */
    private static byte[] bytes(Item item, Cobol.Area area) {
        String why = Cobol.unknownWhy(area);
        if (why != null) {
            throw wrong(Cobol.unknownText(item.name, why));
        }
        return bytes(area);
    }

    private static byte[] bytes(Cobol.Area area) {
        return area.text().getBytes(StandardCharsets.ISO_8859_1);
    }

    private static void put(Cobol.Area area, byte[] bytes) {
        if (bytes.length > 0) {
            area.put(1, bytes.length, new String(bytes, StandardCharsets.ISO_8859_1));
        }
    }

    private static byte[] charactersOfNational(byte[] bytes) {
        byte[] out = CobolDescription.charactersOfNational(bytes);
        if (out == null) {
            throw new CobolDescription.Fault(CobolDescription.NOT_CHARACTERS);
        }
        return out;
    }

    /** `Shared::document` */
    private static byte[] document(Item item, Cobol.Area area) {
        byte[] bytes = bytes(item, area);
        return item.kind.isNational() ? charactersOfNational(bytes) : bytes;
    }

    private static boolean isAscii(byte[] bytes) {
        for (byte b : bytes) {
            if (b < 0) {
                return false;
            }
        }
        return true;
    }

    private static byte[] ascii(String text) {
        return text.getBytes(StandardCharsets.UTF_8);
    }

    /** What is before the first X"00", as a string of C. */
    private static byte[] untilNul(byte[] text) {
        int end = 0;
        while (end < text.length && text[end] != 0) {
            end++;
        }
        return Arrays.copyOf(text, end);
    }

    /** `why_not_read` */
    private static IllegalStateException whyNotRead(CobolDescription.Fault fault, String name, byte[] bytes) {
        return wrong(fault.getMessage().equals(CobolDescription.NOT_NUMERIC) ? CobolSql.notANumber(name, bytes) : fault.getMessage());
    }

    /** `unused_room`: the place of UXJ031. */
    private static String unusedRoom(String item, String group) {
        return item + " in the room of " + group + " for occurrences which its table does not have now";
    }

    /** `is_in_unused_room`; Java has no items which move into that room. */
    private static boolean isInUnusedRoom(Element e, Cobol.Area root, Cobol.Area area, IntFunction<BigDecimal> counts) {
        if (e.occurs == null) {
            return e.itemsOrNone().stream().anyMatch(i -> isInUnusedRoom(i, root, area, counts));
        }
        BigInteger n = CobolDescription.toInteger(e.occurs.count != null ? e.occurs.count : counts.apply(e.occurs.which));
        if (n == null || n.compareTo(e.occurs.min) < 0 || n.compareTo(e.occurs.max) > 0) {
            return false;
        }
        int first = e.place.offset + n.intValueExact() * e.place.size;
        int size = (e.occurs.max.intValueExact() - n.intValueExact()) * e.place.size;
        int at = area.placeIn(root);
        return first <= at && at + area.size() <= first + size;
    }

    /** `occurrences`: the number of occurrences of a table, which has to be one it can have. */
    private static int occurrences(String name, Table table, IntFunction<BigDecimal> counts) {
        BigInteger n = CobolDescription.toInteger(table.count != null ? table.count : counts.apply(table.which));
        if (n == null || n.compareTo(table.min) < 0 || n.compareTo(table.max) > 0) {
            throw wrong("the number of occurrences of " + name + " is " + (n == null ? "not an integer" : n) + ", and has to be from " + table.min + " to " + table.max);
        }
        return n.intValueExact();
    }

    // -- numbers (cobaltite_runtime: Number::generated, Floating::generated) ----------------------------------------

    /** `Number::generated`: at least one digit before the point, and all decimals. */
    private static String generated(CobolDescription.NumberKind n, byte[] bytes, char point) {
        BigInteger value = n.get(bytes).unscaledValue();
        if (n.repr.equals("Binary")) {
            value = value.remainder(BigInteger.TEN.pow(n.digits));
        }
        int decimals = Math.max(n.scale, 0);
        String shown = value.abs().toString();
        StringBuilder digits = new StringBuilder("0".repeat(Math.max(decimals + 1 - shown.length(), 0))).append(shown);
        if (value.signum() != 0) {
            digits.append("0".repeat(Math.max(-n.scale, 0)));
        }
        if (decimals > 0) {
            digits.insert(digits.length() - decimals, point);
        }
        return (value.signum() < 0 ? "-" : "") + digits;
    }

    /** `significant` of the number in an item in floating point: with so many digits, without zeros at the end. */
    private static BigDecimal significant(String floating, byte[] bytes, int digits) {
        String text = new String(bytes, StandardCharsets.ISO_8859_1);
        BigDecimal value;
        switch (floating) {
            case "HexadecimalShort" -> value = HexFloat.fromComp1(text).decimal(digits);
            case "HexadecimalLong" -> value = HexFloat.fromComp2(text).decimal(digits);
            default -> {
                double number = floating.equals("Short") ? Cobol.fromComp1(text) : Cobol.fromComp2(text);
                if (!Double.isFinite(number)) {
                    throw new CobolDescription.Fault(CobolDescription.NOT_NUMERIC);
                }
                value = new BigDecimal(number).round(new MathContext(digits, RoundingMode.HALF_UP));
            }
        }
        return value.signum() == 0 ? BigDecimal.ZERO : value.stripTrailingZeros();
    }

    /** `Floating::generated`: like `PIC -9.9(8)E+99` and `PIC -9.9(17)E+99`, without the space for a sign. */
    private static String generated(String floating, byte[] bytes) {
        int decimals = floating.endsWith("Short") ? 8 : 17;
        BigDecimal number = significant(floating, bytes, decimals + 1);
        String text = number.unscaledValue().abs().toString();
        int exponent = number.signum() == 0 ? 0 : text.length() - 1 - number.scale();
        String power = String.valueOf(Math.abs(exponent));
        return (number.signum() < 0 ? "-" : "") + text.charAt(0) + "." + text.substring(1) + "0".repeat(decimals - (text.length() - 1))
            + "E" + (exponent < 0 ? "-" : "+") + (power.length() < 2 ? "0" : "") + power;
    }

    // -- what an item is in the text --------------------------------------------------------------------------------

    /** `Node` */
    private interface Node {
    }

    private record NullNode() implements Node {
    }

    private record BooleanNode(boolean value) implements Node {
    }

    private record NumberNode(String digits) implements Node {
    }

    /** Without spaces at the end, and as it is in the memory. */
    private record TextNode(byte[] text, byte[] raw) implements Node {
    }

    private record Part(Element element, Node node) {
    }

    private record ObjectNode(List<Part> parts) implements Node {
    }

    private record ArrayNode(List<Node> nodes) implements Node {
    }

    /** Why there is no {@link Node}: SUPPRESS without WHEN, with WHEN, or a group of which nothing is left. */
    private enum Why {
        NEVER, NOT_NOW, NOTHING
    }

    /** `Found`: a node, or why there is none. */
    private record Found(Node node, Why why) {
        static Found of(Node node) {
            return new Found(node, null);
        }

        static Found none(Why why) {
            return new Found(null, why);
        }
    }

    /** `Maker`: what is looked at to make a text. */
    private static final class Maker {
        private final Generate g;
        private final Cobol.Order order;
        private final Cobol.Area root;
        private final IntFunction<BigDecimal> counts;
        /** As if there was no SUPPRESS. */
        private final boolean hasAll;

        Maker(Generate g, Cobol.Order order, Cobol.Area root, IntFunction<BigDecimal> counts, boolean hasAll) {
            this.g = g;
            this.order = order;
            this.root = root;
            this.counts = counts;
            this.hasAll = hasAll;
        }

        private byte[] bytes(Item item, List<Integer> numbers) {
            return CobolMarkup.bytes(item, item.in(root, numbers));
        }

        /** Whether an item has the value of a figurative constant. */
        private boolean is(Element e, List<Integer> numbers, Figurative f) {
            byte[] bytes = bytes(e.place, numbers);
            CobolDescription.Kind kind = e.place.kind;
            if (f.isZero() && kind.is == CobolDescription.Kind.Is.NUMBER) {
                try {
                    return kind.number.get(bytes).signum() == 0;
                } catch (CobolDescription.Fault fault) {
                    throw whyNotRead(fault, e.name, bytes);
                }
            }
            if (f.isZero() && kind.is == CobolDescription.Kind.Is.FLOATING) {
                return significant(kind.floating, bytes, 18).signum() == 0;
            }
            if (g.isGnucobol) {
                return Arrays.equals(bytes, f.bytes(bytes.length));
            }
            return isEqual(kind, bytes, f, order);
        }

        /** All occurrences of an item. `numbers` are for the tables around it. */
        Found found(Element e, List<Integer> numbers) {
            if (e.occurs == null) {
                return one(e, numbers);
            }
            // Also without occurrences.
            if (e.isSuppressed && !hasAll) {
                return Found.none(Why.NEVER);
            }
            int count = occurrences(e.name, e.occurs, counts);
            if (count == 0 && g.isMicroFocus && g.isXml && !hasAll) {
                // JSON has "{"table-name":[]}" (c5hUvFM3~REdTprn24lLIg of Visual COBOL 11.0, general rule 8).
                throw g.unsettled.refusal("UXJ002", e.name + " without occurrences, as the manuals of Micro Focus do not tell what XML has then");
            }
            List<Node> all = new ArrayList<>();
            int missing = 0;
            for (int i = 0; i < count; i++) {
                numbers.add(i);
                Found found = one(e, numbers);
                if (found.node != null) {
                    all.add(found.node);
                } else {
                    missing++;
                }
                numbers.remove(numbers.size() - 1);
            }
            if (missing > 0 && missing == count) {
                return Found.none(Why.NEVER);
            }
            if (missing > 0 && !g.isXml) {
                throw unsupported("an occurrence of " + e.name + " for which SUPPRESS leaves nothing, while there are others");
            }
            return Found.of(new ArrayNode(all));
        }

        private Found one(Element e, List<Integer> numbers) {
            if (!hasAll) {
                if (e.isSuppressed) {
                    return Found.none(Why.NEVER);
                }
                for (Figurative f : e.unless) {
                    if (is(e, numbers, f)) {
                        return Found.none(Why.NOT_NOW);
                    }
                }
            }
            // Each phrase for itself: null if one of them says so.
            for (Indicator i : e.indicators) {
                if (i.flag.has(bytes(i.place, numbers)[0])) {
                    return Found.of(new NullNode());
                }
            }
            for (Figurative f : e.nothing) {
                if (is(e, numbers, f)) {
                    return Found.of(new NullNode());
                }
            }
            if (e.bool != null) {
                return Found.of(new BooleanNode(e.bool.has(bytes(e.place, numbers)[0])));
            }
            if (e.items == null) {
                return Found.of(value(e, numbers));
            }
            List<Part> all = new ArrayList<>();
            boolean hasNever = false;
            boolean hasNotNow = false;
            boolean hasNothing = false;
            for (Element i : e.items) {
                Found found = found(i, numbers);
                if (found.node != null) {
                    if (!(g.isXml && found.node instanceof ArrayNode a && a.nodes.isEmpty())) {
                        all.add(new Part(i, found.node));
                    }
                    continue;
                }
                hasNever |= found.why == Why.NEVER;
                hasNotNow |= found.why == Why.NOT_NOW;
                hasNothing |= found.why == Why.NOTHING;
            }
            boolean isLeft;
            if (!all.isEmpty()) {
                isLeft = true;
            } else if (g.isGnucobol) {
                // A group which was left out does not count as suppressed there.
                isLeft = g.isXml ? hasNothing || !hasNotNow : hasNothing;
            } else {
                isLeft = g.isXml ? !g.leavesOut || hasAll : !(hasNever || hasNotNow || hasNothing);
            }
            return isLeft ? Found.of(new ObjectNode(all)) : Found.none(Why.NOTHING);
        }

        private Node value(Element e, List<Integer> numbers) {
            byte[] bytes = bytes(e.place, numbers);
            CobolDescription.Kind kind = e.place.kind;
            if (kind.is == CobolDescription.Kind.Is.NUMBER) {
                if (g.isGnucobol && !kind.number.isValid(bytes)) {
                    throw wrong(CobolSql.notANumber(e.name, bytes));
                }
                if (g.isGnucobol && e.role == Role.ATTRIBUTE && kind.number.repr.equals("Zoned")) {
                    return new TextNode(bytes, bytes);
                }
                try {
                    return new NumberNode(generated(kind.number, bytes, g.point));
                } catch (CobolDescription.Fault fault) {
                    throw whyNotRead(fault, e.name, bytes);
                }
            }
            if (kind.is == CobolDescription.Kind.Is.FLOATING) {
                return new NumberNode(generated(kind.floating, bytes));
            }
            boolean isRight = kind.is == CobolDescription.Kind.Is.RIGHT_TEXT || kind.is == CobolDescription.Kind.Is.RIGHT_NATIONAL;
            byte[] characters = kind.isNational() ? charactersOfNational(bytes) : bytes;
            if (g.isMicroFocus && !isAscii(characters)) {
                // They are converted to UTF-8, but from which code page is not told.
                throw g.unsettled.refusal("UXJ025", "characters other than ASCII in " + e.name + " for JSON GENERATE of Micro Focus");
            }
            int first = 0;
            while (first < characters.length && characters[first] == ' ') {
                first++;
            }
            if (first == characters.length) {
                return new TextNode(Arrays.copyOf(characters, 1), characters);
            }
            int end = characters.length;
            while (characters[end - 1] == ' ') {
                end--;
            }
            byte[] text = isRight ? Arrays.copyOfRange(characters, first, characters.length) : Arrays.copyOf(characters, end);
            return new TextNode(text, characters);
        }
    }

    /** `compare` of an item with a figurative constant: whether they are equal. */
    private static boolean isEqual(CobolDescription.Kind kind, byte[] bytes, Figurative f, Cobol.Order order) {
        byte[] characters = bytes;
        if (kind.is == CobolDescription.Kind.Is.NUMBER) {
            // Its digits, without the sign.
            byte[] digits = kind.number.characters(bytes);
            characters = Arrays.copyOf(digits, digits.length + Math.max(-kind.number.scale, 0));
            Arrays.fill(characters, digits.length, characters.length, (byte) '0');
        }
        if (kind.isNational() || f.is.equals("AllNational")) {
            boolean isWide = kind.isNational() && kind.is != CobolDescription.Kind.Is.NUMBER;
            byte[] wide = isWide ? characters : CobolDescription.national(characters);
            return Arrays.equals(wide, f.national(wide.length));
        }
        String text = new String(characters, StandardCharsets.ISO_8859_1);
        return Cobol.compare(text, new String(f.bytes(characters.length), StandardCharsets.ISO_8859_1), order) == 0;
    }

    // -- JSON GENERATE ------------------------------------------------------------------------------------------------

    /** `quoted` of json.rs: a string, with the quotes. */
    private static String quoted(byte[] text, boolean isGnucobol) {
        // It is a string of C there.
        byte[] all = isGnucobol ? untilNul(text) : text;
        StringBuilder out = new StringBuilder("\"");
        for (int i = 0; i < all.length; i++) {
            int c = all[i] & 0xFF;
            switch (c) {
                case '"' -> out.append("\\\"");
                case '\\' -> out.append("\\\\");
                case '/' -> out.append(isGnucobol ? "\\/" : "/");
                case 0x08 -> out.append("\\b");
                case 0x09 -> out.append("\\t");
                case 0x0A -> out.append("\\n");
                case 0x0C -> out.append("\\f");
                case 0x0D -> out.append("\\r");
                default -> {
                    if (c < 0x20) {
                        out.append(String.format(Locale.ROOT, isGnucobol ? "\\u%04x" : "\\u%04X", c));
                    } else if (!isGnucobol && c == 0xC2 && i + 1 < all.length && (all[i + 1] & 0xFF) == 0x85) {
                        // U+0085
                        out.append("\\x");
                        i++;
                    } else {
                        out.append((char) c);
                    }
                }
            }
        }
        return out.append('"').toString();
    }

    /** `write_json`; each character is a byte. */
    private static void writeJson(Node node, boolean isGnucobol, StringBuilder out) {
        if (node instanceof NullNode) {
            out.append("null");
        } else if (node instanceof BooleanNode b) {
            out.append(b.value);
        } else if (node instanceof NumberNode n) {
            out.append(n.digits);
        } else if (node instanceof TextNode t) {
            out.append(quoted(t.text, isGnucobol));
        } else if (node instanceof ArrayNode a) {
            String before = "[";
            for (Node n : a.nodes) {
                out.append(before);
                writeJson(n, isGnucobol, out);
                before = ",";
            }
            out.append(a.nodes.isEmpty() ? "[]" : "]");
        } else if (node instanceof ObjectNode o) {
            String before = "{";
            for (Part p : o.parts) {
                out.append(before).append(quoted(ascii(p.element.name), isGnucobol)).append(':');
                writeJson(p.node, isGnucobol, out);
                before = ",";
            }
            out.append(o.parts.isEmpty() ? "{}" : "}");
        }
    }

    /** `json_text` */
    private static byte[] jsonText(Generate g, Found found) {
        StringBuilder out = new StringBuilder();
        if (found.node == null && g.isGnucobol) {
            return ascii("{}");
        }
        // What is left of the outermost group.
        Node node = found.node != null ? found.node : new ObjectNode(List.of());
        writeJson(g.isOmitted ? node : new ObjectNode(List.of(new Part(g.from, node))), g.isGnucobol, out);
        return out.toString().getBytes(StandardCharsets.ISO_8859_1);
    }

    // -- XML GENERATE -------------------------------------------------------------------------------------------------

    private static boolean isSpace(int c) {
        return c == ' ' || c == '\t' || c == '\n' || c == '\r';
    }

    private static boolean isLetter(int c) {
        return c >= 'A' && c <= 'Z' || c >= 'a' && c <= 'z';
    }

    private static boolean isDigit(int c) {
        return c >= '0' && c <= '9';
    }

    /** `has_illegal`: whether there is a control character which XML cannot have. */
    private static boolean hasIllegal(byte[] text) {
        for (byte b : text) {
            if (b >= 0 && b < 0x20 && !isSpace(b)) {
                return true;
            }
        }
        return false;
    }

    /** `escaped`: what XML GENERATE writes for the characters of an item; each character is a byte. */
    private static String escaped(byte[] text, boolean isAttribute, boolean isGnucobol) {
        StringBuilder out = new StringBuilder();
        for (byte b : text) {
            char c = (char) (b & 0xFF);
            switch (c) {
                case '&' -> out.append("&amp;");
                case '<' -> out.append("&lt;");
                case '>' -> out.append("&gt;");
                case '"' -> out.append("&quot;");
                case '\'' -> out.append(isGnucobol ? "'" : "&apos;");
                case '\r' -> out.append(isGnucobol ? "&#13;" : "\r");
                case '\t' -> out.append(isGnucobol && isAttribute ? "&#9;" : "\t");
                case '\n' -> out.append(isGnucobol && isAttribute ? "&#10;" : "\n");
                default -> out.append(c);
            }
        }
        String characters = isGnucobol ? null : CobolSql.strictUtf8(out.toString().getBytes(StandardCharsets.ISO_8859_1));
        if (characters == null) {
            return out.toString();
        }
        // IBM has references for what is beyond U+FFFF.
        StringBuilder references = new StringBuilder();
        characters.codePoints().forEach(c -> {
            if (c > 0xFFFF) {
                references.append("&#x").append(Integer.toHexString(c).toUpperCase(Locale.ROOT)).append(';');
            } else {
                references.appendCodePoint(c);
            }
        });
        return new String(references.toString().getBytes(StandardCharsets.UTF_8), StandardCharsets.ISO_8859_1);
    }

    /** `is_local_name`: whether it is a name without a colon; null if it has characters other than ASCII. */
    private static Boolean isLocalName(byte[] name) {
        boolean isName = name.length > 0;
        for (int i = 0; i < name.length; i++) {
            int c = name[i];
            if (c < 0) {
                return null;
            }
            isName &= isLetter(c) || c == '_' || i > 0 && (isDigit(c) || c == '-' || c == '.');
        }
        return isName;
    }

    /** `is_namespace`: whether GnuCOBOL takes a text for the URI of a namespace; null if this was not found out. */
    private static Boolean isNamespace(byte[] bytes) {
        String text = new String(bytes, StandardCharsets.ISO_8859_1);
        boolean isValid = !text.isEmpty();
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            isValid &= c == '%' ? isHexadecimal(text, i + 1) && isHexadecimal(text, i + 2) : isLetter(c) || isDigit(c) || "!#$()*+,-./:;=?@_~&".indexOf(c) >= 0;
        }
        if (!isValid) {
            // An apostrophe was not tried.
            return text.indexOf('\'') >= 0 ? null : Boolean.FALSE;
        }
        int end = 0;
        while (end < text.length() && "/?#".indexOf(text.charAt(end)) < 0) {
            end++;
        }
        int colon = text.substring(0, end).indexOf(':');
        String rest = text.substring(colon + 1);
        boolean hasPort = false;
        if (rest.startsWith("//")) {
            for (int i = 2; i < rest.length() && "/?#".indexOf(rest.charAt(i)) < 0; i++) {
                hasPort |= rest.charAt(i) == ':';
            }
        }
        boolean isUsual = (colon < 0 || isScheme(text.substring(0, colon))) && !hasPort && text.chars().filter(c -> c == '#').count() <= 1;
        return isUsual ? Boolean.TRUE : null;
    }

    private static boolean isHexadecimal(String text, int at) {
        return at < text.length() && Character.digit(text.charAt(at), 16) >= 0;
    }

    private static boolean isScheme(String text) {
        return !text.isEmpty() && isLetter(text.charAt(0)) && text.chars().allMatch(c -> isLetter(c) || isDigit(c) || "+-.".indexOf(c) >= 0);
    }

    /** `Writer`; each character is a byte. */
    private static final class Writer {
        private final Generate g;
        private final String prefix;
        /** For the first element. */
        private byte[] namespace;
        private final StringBuilder out = new StringBuilder();
        private boolean hadIllegal;

        Writer(Generate g, byte[] namespace, byte[] prefix) {
            this.g = g;
            this.namespace = namespace;
            this.prefix = new String(prefix, StandardCharsets.ISO_8859_1);
        }

        private static String nameOf(Element e) {
            return new String(ascii(e.name), StandardCharsets.ISO_8859_1);
        }

        /** The name, and the characters, which are hexadecimal if XML cannot have them. */
        private String[] characters(Element e, Node node) {
            String name = nameOf(e);
            if (node instanceof NumberNode n) {
                return new String[] {name, n.digits};
            }
            if (!(node instanceof TextNode t)) {
                throw new IllegalStateException("internal error: XML does not have these");
            }
            if (e.role == Role.CONTENT && g.isGnucobol) {
                return new String[] {name, escaped(untilNul(t.text), false, true)};
            }
            if (g.isMicroFocus && !isAscii(t.raw)) {
                // No page tells their code page.
                throw g.unsettled.refusal("UXJ025", "characters other than ASCII in " + e.name + " for XML GENERATE of Micro Focus");
            }
            if (hasIllegal(t.text) || !g.isGnucobol && hasNoCharacter(t.text)) {
                // Micro Focus writes the bytes as hexadecimal digits too, but does not tell whether they are upper or lower
                // case, nor what is done for attributes and content.
                boolean isDigits = true;
                StringBuilder digits = new StringBuilder();
                for (byte b : t.raw) {
                    isDigits &= (b >> 4 & 15) < 10 && (b & 15) < 10;
                    digits.append(String.format(Locale.ROOT, "%02x", b & 0xFF));
                }
                if (g.isMicroFocus && (!isDigits || e.role != Role.ELEMENT)) {
                    throw g.unsettled.refusal("UXJ003", "characters in " + e.name + " which XML cannot have, as the manuals of Micro Focus do not tell how they are written then");
                }
                if (!g.isGnucobol && !g.isMicroFocus) {
                    throw unsupported("characters in " + e.name + " which XML cannot have, for which IBM writes the bytes of its own code page");
                }
                hadIllegal = true;
                return new String[] {"hex." + name, digits.toString()};
            }
            return new String[] {name, escaped(t.text, e.role == Role.ATTRIBUTE, g.isGnucobol)};
        }

        /** U+FFFE and U+FFFF */
        private static boolean hasNoCharacter(byte[] text) {
            for (int i = 0; i + 2 < text.length; i++) {
                int last = text[i + 2] & 0xFF;
                if ((text[i] & 0xFF) == 0xEF && (text[i + 1] & 0xFF) == 0xBF && (last == 0xBE || last == 0xBF)) {
                    return true;
                }
            }
            return false;
        }

        void element(Element e, Node node) {
            if (node instanceof ArrayNode a) {
                a.nodes.forEach(n -> element(e, n));
                return;
            }
            List<Part> parts = node instanceof ObjectNode o ? o.parts : List.of();
            String[] written = node instanceof ObjectNode ? new String[] {nameOf(e), ""} : characters(e, node);
            if (e.role == Role.CONTENT) {
                out.append(written[1]);
                return;
            }
            String name = prefix.isEmpty() ? written[0] : prefix + ":" + written[0];
            out.append('<').append(name);
            for (Part p : parts) {
                if (p.element.role == Role.ATTRIBUTE) {
                    String[] attribute = characters(p.element, p.node);
                    out.append(' ').append(attribute[0]).append("=\"").append(attribute[1]).append('"');
                }
            }
            if (namespace != null) {
                out.append(" xmlns").append(prefix.isEmpty() ? "" : ":").append(prefix).append("=\"").append(escaped(namespace, true, g.isGnucobol)).append('"');
                namespace = null;
            }
            int start = out.length();
            out.append('>').append(written[1]);
            for (Part p : parts) {
                if (p.element.role != Role.ATTRIBUTE) {
                    element(p.element, p.node);
                }
            }
            boolean isEmpty = out.length() == start + 1;
            if (isEmpty && g.isMicroFocus) {
                throw g.unsettled.refusal("UXJ004", "the element " + e.name + " with nothing in it, as the manuals of Micro Focus do not tell how XML GENERATE writes it");
            }
            if (isEmpty && g.isGnucobol) {
                out.setLength(start);
                out.append("/>");
            } else {
                out.append("</").append(name).append('>');
            }
        }
    }

    // -- GENERATE -----------------------------------------------------------------------------------------------------

    /** `Generated`: the text, null if there is only a code. */
    private record Generated(byte[] bytes, Integer code) {
    }

    /**
     * JSON GENERATE and XML GENERATE: gives JSON-CODE or XML-CODE. `order` is the collating sequence of the program, or
     * null; `count` the item of COUNT, or null; `counts` finds the numbers of occurrences, and `names` the items with
     * the namespace and its prefix.
     */
    static int generate(Generate g, Cobol.Order order, Cobol.Area into, Cobol.Area from, Cobol.Area count, IntFunction<BigDecimal> counts,
            IntFunction<Cobol.Area> names) {
        try {
            return generated(g, order, into, from, count, counts, names);
        } catch (CobolDescription.Fault fault) {
            // It does not know where it happened.
            throw wrong(fault.getMessage());
        }
    }

    private static int generated(Generate g, Cobol.Order order, Cobol.Area into, Cobol.Area from, Cobol.Area count, IntFunction<BigDecimal> counts,
            IntFunction<Cobol.Area> names) {
        Item inRoom = null;
        for (Cobol.Area area : count == null ? List.of(into) : List.of(into, count)) {
            if (!Cobol.Area.overlap(area, from)) {
                continue;
            }
            if (!g.isMicroFocus || !isInUnusedRoom(g.from, from, area, counts)) {
                throw wrong(g.into.name + " overlaps another item of the same statement");
            }
            inRoom = inRoom != null ? inRoom : area == into ? g.into : g.count;
        }
        if (count != null && Cobol.Area.overlap(count, into)) {
            throw wrong(g.into.name + " overlaps another item of the same statement");
        }
        if (inRoom != null) {
            throw g.unsettled.refusal("UXJ031", unusedRoom(inRoom.name, g.group));
        }
        Generated text = generatedText(g, order, from, counts, names, false);
        if (text.bytes == null) {
            // Nothing was written.
            if (!g.isGnucobol) {
                putCount(g, count, 0);
            }
            return text.code;
        }
        int size = into.size();
        int length = text.bytes.length;
        if (!g.isGnucobol && g.from.suppresses()) {
            Generated all = generatedText(g, order, from, counts, names, true);
            if (all.bytes != null && all.bytes.length > size && length <= size) {
                throw wrong(g.into.name + " has to be large enough for what there would be without SUPPRESS");
            }
        }
        // With the byte which ends a string in C.
        int needed = length + (g.isGnucobol && g.isXml ? 1 : 0);
        boolean isShort = needed > size;
        byte[] written = Arrays.copyOf(text.bytes, g.isGnucobol ? size : Math.min(length, size));
        if (written.length > length) {
            Arrays.fill(written, length, written.length, (byte) ' ');
        }
        put(into, written);
        int counted = !isShort ? length : g.isGnucobol ? needed : size;
        // National ones are counted in positions.
        putCount(g, count, g.into.kind.isNational() ? counted / 2 : counted);
        if (isShort) {
            return g.isXml ? 400 : 1;
        }
        return text.code == null ? 0 : text.code;
    }

    private static void putCount(Generate g, Cobol.Area area, int count) {
        if (area != null) {
            byte[] bytes = new byte[area.size()];
            g.count.kind.number.put(bytes, BigDecimal.valueOf(count), false);
            put(area, bytes);
        }
    }

    /** `generated_text`: the text, or the code if there is none. `hasAll`: as if nothing was suppressed. */
    private static Generated generatedText(Generate g, Cobol.Order order, Cobol.Area from, IntFunction<BigDecimal> counts, IntFunction<Cobol.Area> names, boolean hasAll) {
        boolean isNational = g.into.kind.isNational();
        Found found = new Maker(g, order, from, counts, hasAll).found(g.from, new ArrayList<>());
        if (g.isMicroFocus && !g.isXml && found.node == null) {
            // {"identifier-2":{}} from 5.0 on, null in 3.0 and 4.0.
            throw unsupported("SUPPRESS which leaves nothing of " + g.from.name + ", as the manuals of Micro Focus do not agree on what JSON GENERATE writes then");
        }
        if (!g.isXml) {
            byte[] json = jsonText(g, found);
            return new Generated(isNational ? CobolDescription.national(json) : json, null);
        }
        byte[] namespace = nameIn(g.namespace, names);
        byte[] prefix = nameIn(g.prefix, names);
        int code = checkNamespace(g, namespace, prefix);
        if (code != 0) {
            return new Generated(null, code);
        }
        Writer w = new Writer(g, namespace.length == 0 ? null : namespace, prefix);
        if (g.hasDeclaration) {
            w.out.append(g.isGnucobol ? "<?xml version=\"1.0\"?>\n" : "<?xml version=\"1.0\" encoding=\"" + (isNational ? "UTF-16" : "UTF-8") + "\"?>");
        }
        if (found.node != null) {
            w.element(g.from, found.node);
        } else if (g.from.items != null) {
            w.element(g.from, new ObjectNode(List.of()));
        } else if (g.hasDeclaration) {
            // For GnuCOBOL: nothing but the declaration.
            throw unsupported("XML-DECLARATION, and SUPPRESS for the only item there is");
        }
        byte[] xml = w.out.toString().getBytes(StandardCharsets.ISO_8859_1);
        return new Generated(isNational ? CobolDescription.national(xml) : xml, w.hadIllegal && !g.isMicroFocus ? 417 : null);
    }

    private static byte[] nameIn(Name name, IntFunction<Cobol.Area> names) {
        if (name == null) {
            return new byte[0];
        }
        byte[] text = name.text != null ? name.text.getBytes(StandardCharsets.ISO_8859_1) : bytes(names.apply(name.which));
        text = name.isNational ? charactersOfNational(text) : text;
        int length = text.length;
        while (length > 0 && text[length - 1] == ' ') {
            length--;
        }
        return Arrays.copyOf(text, length);
    }

    /** `namespace`: the code if the namespace or its prefix is not valid, else 0. */
    private static int checkNamespace(Generate g, byte[] namespace, byte[] prefix) {
        if (namespace.length > 0) {
            Boolean isValid = g.isGnucobol ? isNamespace(namespace) : Boolean.valueOf(!hasIllegal(namespace));
            for (byte b : namespace) {
                if (!g.isGnucobol && (b < 0 || "&<>\"' ".indexOf(b) >= 0)) {
                    isValid = null;
                }
            }
            if (isValid == null) {
                throw unsupported("the namespace " + CobolSql.lossy(namespace));
            }
            if (!isValid) {
                return 416;
            }
        }
        if (prefix.length > 0) {
            Boolean isValid = isLocalName(prefix);
            if (isValid == null) {
                throw unsupported("a namespace prefix with characters other than ASCII");
            }
            if (!isValid) {
                return 419;
            }
            if (namespace.length == 0 && !g.isGnucobol) {
                throw unsupported("a prefix for a namespace which is not there");
            }
        }
        return 0;
    }

    // -- reading JSON (cobaltite_runtime::json) --------------------------------------------------------------------------

    /** `Json`: null is {@link #NULL}, and the others are Boolean, Digits, String, Values and Pairs. */
    private static final Object NULL = new Object();

    /** A number, as it is written. */
    private record Digits(String text) {
    }

    private record Values(List<Object> all) {
    }

    private record Pair(String name, Object value) {
    }

    private record Pairs(List<Pair> all) {
    }

    /** `JsonError`: 100 for what is not valid, 101 for nothing, 102 for more after the value, and 0 for too deep. */
    private static final class NotJson extends RuntimeException {
        private static final long serialVersionUID = 1L;

        final int code;

        NotJson(int code) {
            super("JSON-CODE " + code, null, false, false);
            this.code = code;
        }
    }

    private static final int TOO_DEEP = 0;
    private static final int INVALID = 100;
    private static final int EMPTY = 101;
    private static final int REST = 102;

    /** `Reader`: JSON by RFC 8259, with `x` after a backslash for the character U+0085, which JSON GENERATE of IBM writes. */
    private static final class Reader {
        private static final int MAX_DEPTH = 500;

        private final byte[] text;
        private int at;

        private Reader(byte[] text) {
            this.text = text;
        }

        /** `Json::parse` */
        static Object parse(byte[] text) {
            Reader r = new Reader(text);
            r.spaces();
            if (r.at == text.length) {
                throw new NotJson(EMPTY);
            }
            Object value = r.value(0);
            r.spaces();
            if (r.at < text.length) {
                throw new NotJson(REST);
            }
            return value;
        }

        /** `Json::invalid_at` */
        static int invalidAt(byte[] text) {
            Reader r = new Reader(text);
            try {
                r.value(0);
            } catch (NotJson e) {
                // It is where it stopped.
            }
            return Math.min(r.at, text.length);
        }

        /** `Json::place` */
        static int place(byte[] text, List<Integer> path) {
            Reader r = new Reader(text);
            r.spaces();
            for (int n : path) {
                r.goTo(n);
                r.spaces();
            }
            return r.at;
        }

        /** `Reader::go_to` */
        private void goTo(int n) {
            boolean isObject = peek() == '{';
            at++;
            for (int i = 0; i <= n; i++) {
                spaces();
                if (isObject) {
                    string();
                    spaces();
                    needs(":");
                }
                if (i < n) {
                    value(0);
                    spaces();
                    needs(",");
                }
            }
        }

        /** The next byte, or -1. */
        private int peek() {
            return at < text.length ? text[at] & 0xFF : -1;
        }

        private void spaces() {
            while (isSpace(peek())) {
                at++;
            }
        }

        private boolean takes(String what) {
            for (int i = 0; i < what.length(); i++) {
                if (at + i >= text.length || text[at + i] != what.charAt(i)) {
                    return false;
                }
            }
            at += what.length();
            return true;
        }

        private void needs(String what) {
            if (!takes(what)) {
                throw new NotJson(INVALID);
            }
        }

        private Object value(int depth) {
            if (depth > MAX_DEPTH) {
                throw new NotJson(TOO_DEEP);
            }
            spaces();
            int c = peek();
            if (c == '"') {
                return string();
            }
            if (c == '-' || isDigit(c)) {
                return number();
            }
            if (takes("[")) {
                List<Object> all = new ArrayList<>();
                spaces();
                if (takes("]")) {
                    return new Values(all);
                }
                while (true) {
                    all.add(value(depth + 1));
                    spaces();
                    if (takes("]")) {
                        return new Values(all);
                    }
                    needs(",");
                }
            }
            if (takes("{")) {
                List<Pair> all = new ArrayList<>();
                spaces();
                if (takes("}")) {
                    return new Pairs(all);
                }
                while (true) {
                    spaces();
                    String name = string();
                    spaces();
                    needs(":");
                    all.add(new Pair(name, value(depth + 1)));
                    spaces();
                    if (takes("}")) {
                        return new Pairs(all);
                    }
                    needs(",");
                }
            }
            if (takes("null")) {
                return NULL;
            }
            if (takes("true")) {
                return Boolean.TRUE;
            }
            if (takes("false")) {
                return Boolean.FALSE;
            }
            throw new NotJson(INVALID);
        }

        private void digits() {
            int start = at;
            while (isDigit(peek())) {
                at++;
            }
            if (at == start) {
                throw new NotJson(INVALID);
            }
        }

        private Digits number() {
            int start = at;
            takes("-");
            if (!takes("0")) {
                digits();
            }
            if (takes(".")) {
                digits();
            }
            if (takes("e") || takes("E")) {
                if (!takes("+")) {
                    takes("-");
                }
                digits();
            }
            // `01`, and `1x`
            int c = peek();
            if (isDigit(c) || isLetter(c) || c == '.') {
                throw new NotJson(INVALID);
            }
            return new Digits(new String(text, start, at - start, StandardCharsets.ISO_8859_1));
        }

        private String string() {
            needs("\"");
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            while (true) {
                int c = next();
                if (c == '"') {
                    String all = CobolSql.strictUtf8(out.toByteArray());
                    if (all == null) {
                        throw new NotJson(INVALID);
                    }
                    return all;
                }
                if (c < 0x20) {
                    throw new NotJson(INVALID);
                }
                if (c == '\\') {
                    byte[] character = Character.toString(escape()).getBytes(StandardCharsets.UTF_8);
                    out.write(character, 0, character.length);
                } else {
                    out.write(c);
                }
            }
        }

        private int next() {
            int c = peek();
            if (c < 0) {
                throw new NotJson(INVALID);
            }
            at++;
            return c;
        }

        /** `Reader::escaped`: the character which is written after a backslash. */
        private int escape() {
            int c = next();
            return switch (c) {
                case '"', '\\', '/' -> c;
                case 'b' -> 0x08;
                case 'f' -> 0x0C;
                case 'n' -> '\n';
                case 'r' -> '\r';
                case 't' -> '\t';
                case 'x' -> 0x85;
                case 'u' -> {
                    int first = unit();
                    if (first < 0xD800 || first > 0xDFFF) {
                        yield first;
                    }
                    // The second one of the pair has to follow.
                    if (first > 0xDBFF || !takes("\\u")) {
                        throw new NotJson(INVALID);
                    }
                    int second = unit();
                    if (second < 0xDC00 || second > 0xDFFF) {
                        throw new NotJson(INVALID);
                    }
                    yield Character.toCodePoint((char) first, (char) second);
                }
                default -> throw new NotJson(INVALID);
            };
        }

        /** Four hexadecimal digits. */
        private int unit() {
            int out = 0;
            for (int i = 0; i < 4; i++) {
                int c = next();
                int digit = c < 0x80 ? Character.digit(c, 16) : -1;
                if (digit < 0) {
                    throw new NotJson(INVALID);
                }
                out = out * 16 + digit;
            }
            return out;
        }
    }

    // -- JSON PARSE ---------------------------------------------------------------------------------------------------

    /** JSON-STATUS of the last JSON PARSE. */
    private static int status;

    static int status() {
        return status;
    }

    /** JSON-STATUS where no page tells what it has (`AtNull::AtUse`): no value of S9(9). */
    private static final int UNTOLD = Integer.MIN_VALUE;
    /** The refusal of the use of {@link #UNTOLD}. */
    private static IllegalStateException untold;

    /** JSON-STATUS as the program reads it. */
    static int told(int status) {
        if (status == UNTOLD) {
            throw unsupported(untold.getMessage().substring("not supported: ".length()));
        }
        return status;
    }

    /** JSON PARSE: gives JSON-CODE, and {@link #status} then JSON-STATUS. `counts` finds the numbers of occurrences. */
    static int parse(Parse p, Cobol.Area text, Cobol.Area into, IntFunction<BigDecimal> counts, IntFunction<Cobol.Area> outside) {
        try {
            return parsed(p, text, into, counts, outside);
        } catch (CobolDescription.Fault fault) {
            // It does not know where it happened.
            throw wrong(fault.getMessage());
        }
    }

    private static int parsed(Parse p, Cobol.Area text, Cobol.Area into, IntFunction<BigDecimal> counts, IntFunction<Cobol.Area> outside) {
        if (Cobol.Area.overlap(text, into)) {
            if (p.isMicroFocus && isInUnusedRoom(p.into, into, text, counts)) {
                throw p.unsettled.refusal("UXJ031", unusedRoom(p.text.name, p.place.name));
            }
            throw wrong(p.text.name + " overlaps " + p.place.name);
        }
        status = 0;
        byte[] document = document(p.text, text);
        Object json;
        try {
            json = Reader.parse(document);
        } catch (NotJson e) {
            if (e.code == TOO_DEEP) {
                throw unsupported("JSON with so many objects and arrays in each other");
            }
            if (e.code == REST && p.isMicroFocus) {
                throw p.unsettled.refusal("UXJ027", "JSON text with more after it, for which the manuals of Micro Focus have no code");
            }
            detail(p, document, List.of(new Reason(e.code, "", List.of())), e.code, 0);
            return e.code;
        }
        Filler filler = new Filler(p, into, counts, outside);
        int code = 0;
        try {
            filler.whole(json);
        } catch (NotFilled e) {
            code = e.code;
            filler.because(code, null);
        }
        if (code == 0 && !filler.hasMatches) {
            code = 106;
            filler.because(code, "");
        }
        detail(p, document, filler.reasons, code, filler.status);
        status = filler.status;
        if (filler.isUntold) {
            untold = p.unsettled.refusal(p.isMicroFocus ? "UXJ032" : "UXJ033", "JSON-STATUS after a JSON PARSE with a null for an item which has INDICATING");
            status = UNTOLD;
        }
        return code;
    }

    /** `Reason`: why JSON-STATUS or JSON-CODE has a code, for the messages of WITH DETAIL. */
    private record Reason(int code, String name, List<Integer> path) {
        String message(int line, byte[] text) {
            int at = 1 + (code == INVALID ? Reader.invalidAt(text) : Reader.place(text, path));
            String what = switch (code) {
                case 1 -> "no JSON name matched " + name + ".";
                case 2 -> "no data item matched JSON name " + name + ".";
                case 8 -> "JSON array " + name + " at offset " + at + " had fewer elements than matching table.";
                case 16 -> "JSON array " + name + " at offset " + at + " had more elements than matching table.";
                case 32 -> "data item matching JSON name " + name + " was unmodified because of value null at offset " + at + ".";
                case 64 -> "JSON array " + name + " included null at offset " + at + ", corresponding element unmodified.";
                case 128 -> "SIZE ERROR during assignment to numeric item from JSON name " + name + " at offset " + at + ".";
                case 256 -> "truncation during assignment from JSON name " + name + " at offset " + at + ".";
                case INVALID -> "JSON text invalid at offset " + at + ".";
                case EMPTY -> "JSON text zero-length or entirely whitespace.";
                case 104 -> "JSON name/value pair with name " + name + " at offset " + at + " was incompatible with matching data item.";
                case 105 -> "matching JSON name had value true or false at offset " + at + ".";
                case 106 -> "no JSON name matched any data item. Target was unmodified.";
                default -> throw new IllegalStateException("internal error: Micro Focus does not have the code " + code);
            };
            return "JSON PARSE on line " + line + ", " + what;
        }
    }

    /** WITH DETAIL: writes the messages, or ends the run if there are some and the policy does not accept them (UXJ030). */
    private static void detail(Parse p, byte[] text, List<Reason> reasons, int code, int status) {
        if (p.detailLine == 0 || reasons.isEmpty()) {
            return;
        }
        if (!p.isDetailWritten) {
            throw p.unsettled.refusal("UXJ030", "the messages of JSON PARSE WITH DETAIL on line " + p.detailLine + ", for JSON-CODE " + code + " and JSON-STATUS " + status);
        }
        for (Reason r : reasons) {
            Cobol.errPrintln(new String(r.message(p.detailLine, text).getBytes(StandardCharsets.UTF_8), StandardCharsets.ISO_8859_1));
        }
    }

    /** `Wrong::Code`: JSON-CODE, for text which is not for the items. */
    private static final class NotFilled extends RuntimeException {
        private static final long serialVersionUID = 1L;

        final int code;

        NotFilled(int code) {
            super("JSON-CODE " + code, null, false, false);
            this.code = code;
        }
    }

    /** `Filler`: puts the values of JSON PARSE into items. */
    private static final class Filler {
        private final Parse p;
        private final Cobol.Area root;
        private final IntFunction<BigDecimal> counts;
        private final IntFunction<Cobol.Area> outside;
        private final List<Integer> numbers = new ArrayList<>();
        /** `Filler::is_untold` */
        private boolean isUntold;
        /** JSON-STATUS */
        private int status;
        /** At least one item has a value. */
        private boolean hasMatches;
        /** Where it is in the text, see {@link Reader#place}. */
        private final List<Integer> path = new ArrayList<>();
        /** The name of the pair which it is in. */
        private String called;
        /** For WITH DETAIL. */
        private final List<Reason> reasons = new ArrayList<>();

        Filler(Parse p, Cobol.Area root, IntFunction<BigDecimal> counts, IntFunction<Cobol.Area> outside) {
            this.outside = outside;
            this.p = p;
            this.root = root;
            this.counts = counts;
        }

        /** `Filler::counts` */
        private void counts(int code, String name) {
            status |= code;
            because(code, name);
        }

        /** `Filler::because` */
        private void because(int code, String name) {
            if (p.isMicroFocus) {
                String of = name != null ? name : called != null ? called : "";
                reasons.add(new Reason(code, of, List.copyOf(path)));
            }
        }

        /** What JSON PARSE does with the text is not known. */
        private IllegalStateException unknown(String text) {
            return p.unsettled.refusal(p.isMicroFocus ? "UXJ024" : "UXJ006", text + ", as it is not known what JSON PARSE does then");
        }

        /** A code which only IBM has. */
        private RuntimeException ofIbm(int code, String what) {
            return p.isMicroFocus ? unknown(what + ", for which the manuals of Micro Focus have no code") : new NotFilled(code);
        }

        /** `Filler::refused`: a point which each of the two vendors has. */
        private IllegalStateException refused(String microFocus, String ibm, String place) {
            return p.unsettled.refusal(p.isMicroFocus ? microFocus : ibm, place);
        }

        /** `Filler::not_found`: there is no value for the item, so the indicators for it and for those in it say so. */
        private void notFound(Element e) {
            if (!e.hasIndicator()) {
                return;
            }
            if (e.occurs == null) {
                notFoundIn(e);
                return;
            }
            int count = occurrences(e.name, e.occurs, counts);
            for (int i = 0; i < count; i++) {
                numbers.add(i);
                notFoundIn(e);
                numbers.remove(numbers.size() - 1);
            }
        }

        /** The same for an occurrence. */
        private void notFoundIn(Element e) {
            indicate(e, false);
            e.itemsOrNone().forEach(this::notFound);
        }

        private void indicate(Element e, boolean isNull) {
            for (Indicator i : e.indicators) {
                Cobol.Area area = i.place.outside < 0 ? root : outside.apply(i.place.outside);
                put(i.place.in(area, numbers), new byte[] {i.flag.value(isNull)});
            }
        }

        void whole(Object json) {
            Element e = p.into;
            boolean isTable = e.occurs != null;
            if (p.isOmitted) {
                if (json instanceof Values && !isTable) {
                    // There is no OCCURS.
                    throw ofIbm(108, "JSON text which is an array");
                }
                if (!(isTable ? json instanceof Values : json instanceof Pairs)) {
                    throw unknown("JSON text which does not have what " + e.name + " is");
                }
                all(e, json);
                return;
            }
            if (json instanceof Values) {
                throw ofIbm(108, "JSON text which is an array");
            }
            if (!(json instanceof Pairs pairs)) {
                throw unknown("JSON text which is neither an object nor an array");
            }
            object(List.of(e), List.of(), pairs.all);
        }

        private static String lower(String text) {
            StringBuilder out = new StringBuilder(text);
            for (int i = 0; i < text.length(); i++) {
                char c = text.charAt(i);
                out.setCharAt(i, c >= 'A' && c <= 'Z' ? (char) (c + 32) : c);
            }
            return out.toString();
        }

        /** The item for a name, in upper or lower case if NAME OF does not give it; -1 if there is none. */
        private static int itemFor(List<Element> items, String name) {
            for (int i = 0; i < items.size(); i++) {
                Element e = items.get(i);
                if (e.isExact ? e.name.equals(name) : lower(e.name).equals(lower(name))) {
                    return i;
                }
            }
            return -1;
        }

        private void object(List<Element> items, List<String> indicatorNames, List<Pair> pairs) {
            Object[] had = new Object[items.size()];
            boolean[] suppressed = new boolean[items.size()];
            for (int at = 0; at < pairs.size(); at++) {
                Pair pair = pairs.get(at);
                int i = itemFor(items, pair.name);
                if (i < 0 && !p.passesNames && indicatorNames.contains(lower(pair.name))) {
                    throw refused("UXJ041", "UXJ042", pair.name + " in the text, which is the name of an item which tells whether another one is null");
                }
                if (i < 0) {
                    counts(2, pair.name);
                } else if (items.get(i).isSuppressed && p.isMicroFocus) {
                    // As if there was no such item (Appendix E of JSON PARSE).
                    counts(2, pair.name);
                    suppressed[i] = true;
                } else if (items.get(i).isSuppressed) {
                    hasMatches = true;
                } else if (had[i] == null) {
                    had[i] = pair.value;
                    String outer = called;
                    called = pair.name;
                    path.add(at);
                    // What is wrong in it keeps its place, for `because`.
                    all(items.get(i), pair.value);
                    path.remove(path.size() - 1);
                    called = outer;
                } else if (p.isMicroFocus) {
                    throw unknown(pair.name + " twice in an object");
                } else if (had[i].equals(pair.value)) {
                    status |= 4;
                } else if (had[i] instanceof Digits && pair.value instanceof Digits) {
                    throw unknown("two numbers for " + pair.name + " which are written differently");
                } else {
                    throw new NotFilled(103);
                }
            }
            for (int i = 0; i < had.length; i++) {
                Element e = items.get(i);
                if (had[i] != null || e.isAllSuppressed()) {
                    continue;
                }
                // "If no null value is found literal-3 is used".
                notFound(e);
                counts(1, e.name);
            }
            // Its example only has a name for the item which is suppressed.
            for (int i = 0; i < had.length; i++) {
                if (p.isMicroFocus && items.get(i).isSuppressed && !suppressed[i]) {
                    throw unknown("no name for " + items.get(i).name + ", which SUPPRESS has");
                }
            }
        }

        /** The value of an item, with all of its occurrences. */
        private void all(Element e, Object json) {
            if (e.occurs == null) {
                one(e, json, false);
                return;
            }
            if (json == NULL && e.ignoresNull && e.indicators.isEmpty() && e.nothing.isEmpty()) {
                // IGNORING: the table stays as it is.
                hasMatches = true;
                notFound(e);
                return;
            }
            if (!(json instanceof Values values)) {
                throw unknown("a value for the table " + e.name + " which is not an array");
            }
            int count = occurrences(e.name, e.occurs, counts);
            if (values.all.size() < count) {
                counts(8, null);
            } else if (values.all.size() > count) {
                counts(16, null);
            }
            hasMatches = true;
            for (int i = 0; i < Math.min(count, values.all.size()); i++) {
                numbers.add(i);
                path.add(i);
                one(e, values.all.get(i), true);
                path.remove(path.size() - 1);
                numbers.remove(numbers.size() - 1);
            }
            if (values.all.size() < count && e.hasIndicator()) {
                if (!p.fillsMissing) {
                    throw refused("UXJ034", "UXJ035", "an array for " + e.name + " with fewer values than the table has occurrences, for which there is INDICATING");
                }
                for (int i = values.all.size(); i < count; i++) {
                    numbers.add(i);
                    notFoundIn(e);
                    numbers.remove(numbers.size() - 1);
                }
            }
        }

        private void one(Element e, Object json, boolean isInTable) {
            Cobol.Area area = e.place.in(root, numbers);
            if (json == NULL) {
                hasMatches = true;
                if (!e.nothing.isEmpty()) {
                    // Before the indicators, one of which can be in it.
                    move(e.place, area, e.nothing.get(0));
                } else if (!e.indicators.isEmpty() && !p.atNull.equals("Counted")) {
                    if (p.atNull.equals("AtOnce")) {
                        throw refused("UXJ032", "UXJ033", "a null for " + e.name + ", which has INDICATING, where JSON-STATUS or a message of WITH DETAIL depends on it");
                    }
                    isUntold |= p.atNull.equals("AtUse");
                } else if (!e.indicators.isEmpty() || !e.ignoresNull) {
                    counts(isInTable ? 64 : 32, null);
                }
                // Nothing was found for the items in it.
                e.itemsOrNone().forEach(this::notFound);
                indicate(e, true);
                return;
            }
            indicate(e, false);
            if (e.items != null) {
                if (!(json instanceof Pairs pairs)) {
                    throw new NotFilled(104);
                }
                object(e.items, e.indicatorNames, pairs.all);
                return;
            }
            hasMatches = true;
            if (json instanceof Boolean b) {
                if (e.bool == null) {
                    throw new NotFilled(p.isMicroFocus ? 105 : 107);
                }
                put(area, new byte[] {e.bool.value(b)});
            } else if (json instanceof Digits n) {
                number(e, area, n.text);
            } else if (json instanceof String t) {
                text(e, area, t);
            } else {
                throw new NotFilled(104);
            }
        }

        private void number(Element e, Cobol.Area area, String text) {
            int at = Math.max(text.indexOf('e'), text.indexOf('E'));
            BigDecimal value = CobolDescription.parseDecimal(at < 0 ? text : text.substring(0, at));
            Integer exponent = exponent(at < 0 ? "0" : text.substring(at + 1));
            if (value == null || exponent == null) {
                throw tooManyDigits(text);
            }
            value = value.scaleByPowerOfTen(exponent);
            if (!e.place.isNumeric()) {
                if (p.isMicroFocus) {
                    throw unknown("a number for " + e.name + ", which is not numeric");
                }
                if (at >= 0 || text.indexOf('.') >= 0 || e.isAlphabetic) {
                    throw new NotFilled(104);
                }
                // As MOVE does it with an integer: without its sign.
                characters(e, area, text.startsWith("-") ? text.substring(1) : text);
                return;
            }
            numeric(e, area, value);
        }

        /** The power of ten of a number, if it is not beyond 400. */
        private static Integer exponent(String text) {
            BigInteger n = new BigInteger(text);
            return n.abs().compareTo(BigInteger.valueOf(400)) > 0 ? null : Integer.valueOf(n.intValueExact());
        }

        private static IllegalStateException tooManyDigits(String text) {
            return unsupported("the number " + text + " in JSON, as it has so many digits");
        }

        private void text(Element e, Cobol.Area area, String text) {
            if (!e.place.isNumeric()) {
                characters(e, area, text);
                return;
            }
            if (text.isEmpty() || !text.chars().allMatch(c -> isDigit(c))) {
                throw new NotFilled(104);
            }
            BigDecimal value = CobolDescription.parseDecimal(text);
            if (value == null) {
                throw tooManyDigits(text);
            }
            numeric(e, area, value);
        }

        private void numeric(Element e, Cobol.Area area, BigDecimal value) {
            if (!putNumber(e.place, area, value)) {
                counts(128, null);
            }
        }

        private void characters(Element e, Cobol.Area area, String text) {
            boolean isNational = e.place.kind.isNational();
            byte[] source = text.getBytes(StandardCharsets.UTF_8);
            if (!isAscii(source) && !isNational) {
                String place = "characters other than ASCII for " + e.name + " in JSON";
                if (p.encoding == null) {
                    throw p.isMicroFocus ? p.unsettled.refusal("UXJ029", place) : unsupported(place);
                }
                if (!p.encoding.equals("UTF-8")) {
                    throw unsupported(place + " in " + p.encoding + ", the encoding of the source: Java has only UTF-8 here yet");
                }
            }
            int width = isNational ? 2 : 1;
            source = isNational ? CobolDescription.national(source) : source;
            int room = e.place.isEdited() ? e.place.places() : area.size() / width;
            if (source.length / width > room) {
                counts(256, null);
            }
            moveText(e.place, area, source);
        }
    }

    // -- MOVE (cobaltite_runtime: move_to, put) --------------------------------------------------------------------------

    /** Puts a number into a numeric item, and gives whether it fits; if it does not, its last digits are there. */
    private static boolean putNumber(Item item, Cobol.Area area, BigDecimal value) {
        if (item.isNumericEdited) {
            put(area, item.edited(value));
            return value.setScale(item.scale, RoundingMode.DOWN).unscaledValue().abs().compareTo(BigInteger.TEN.pow(item.digits)) < 0;
        }
        byte[] bytes = new byte[area.size()];
        if (item.kind.is == CobolDescription.Kind.Is.FLOATING) {
            put(area, CobolDescription.floatingBytes(item.kind.floating, value));
            return true;
        }
        boolean isWhole = item.kind.number.put(bytes, value, true);
        if (!isWhole) {
            item.kind.number.put(bytes, value, false);
        }
        put(area, bytes);
        return isWhole;
    }

    /** `move_to` of characters, which are national ones for a national item. */
    private static void moveText(Item item, Cobol.Area area, byte[] source) {
        if (item.isEdited()) {
            put(area, item.edited(source, item.kind.isNational() ? 2 : 1));
            return;
        }
        byte[] bytes = new byte[area.size()];
        CobolDescription.moveText(item.kind, bytes, source);
        put(area, bytes);
    }

    /** `move_to` of a figurative constant. */
    private static void move(Item item, Cobol.Area area, Figurative f) {
        if (!item.isNumeric()) {
            moveText(item, area, item.kind.isNational() ? f.national(area.size()) : f.bytes(area.size()));
            return;
        }
        if (!f.isZero()) {
            throw new CobolDescription.Fault(CobolDescription.NOT_NUMERIC);
        }
        putNumber(item, area, BigDecimal.ZERO);
    }
}
