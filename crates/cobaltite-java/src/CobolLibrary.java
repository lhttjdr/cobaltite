import java.math.BigDecimal;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * The routines of the run-time libraries of the compilers which Cobaltite does not have: the rules of
 * `cobaltite_rules::libraries` in Java, for a name in an item, which is only known when the program runs. The lists are
 * put in from there when a program is translated (`library` of lib.rs); the texts are those of `refused` there with
 * `Way::Java`, which apps/cobaltite-cli/tests/library_routines_java.rs compares. And the routines of Micro Focus which are
 * executed, for a CALL by a literal: the rules of `cobaltite_runtime::library` (`call_library` of library.rs).
 */
final class CobolLibrary {

    /** A line for each routine: its name, a tab, and what it is. */
    private static final Map<String, String> LISTS = Map.of("mf-library", """
@mf-library@""", "gc-library", """
@gc-library@""", "ibm-library", """
@ibm-library@""");

    /** The same for those which are executed. */
    private static final Map<String, String> EXECUTED = Map.of("mf-library", """
@mf-library-executed@""");

    private static final Map<String, Map<String, String>> READ = new HashMap<>();

    private CobolLibrary() {
    }

    private static synchronized Map<String, String> of(String library) {
        return READ.computeIfAbsent(library, l -> {
            Map<String, String> all = new HashMap<>();
            String lines = LISTS.getOrDefault(l, "") + EXECUTED.getOrDefault(l, "");
            lines.lines().filter(line -> !line.isBlank()).forEach(line -> {
                String[] cells = line.split("\t", 2);
                all.put(hasCase(l) ? cells[0] : cells[0].toUpperCase(Locale.ROOT), cells[1]);
            });
            return all;
        });
    }

    /** cobc finds its routines only in capitals. */
    private static boolean hasCase(String library) {
        return library.equals("gc-library");
    }

    /** What a routine is, or null for a name which can be a program that is missing: `what` of the Rust. */
    private static String what(String library, String name) {
        String found = of(library).get(hasCase(library) ? name : name.toUpperCase(Locale.ROOT));
        if (found == null && library.equals("mf-library") && isNumber(name)) {
            return "a routine called by number which no page of Micro Focus lists";
        }
        return found;
    }

    private static boolean isExecuted(String library, String name) {
        return EXECUTED.getOrDefault(library, "").lines().anyMatch(line -> line.split("\t", 2)[0].equalsIgnoreCase(name));
    }

    /** Whether a name is that of a routine, executed or not, of the library or of the run-time system: `by_file` of cobaltite-runtime. */
    static boolean isRoutine(String library, String name) {
        String key = hasCase(library) ? name : name.toUpperCase(Locale.ROOT);
        return of(library).containsKey(key) || RUN_TIME_SYSTEM.contains(name.toUpperCase(Locale.ROOT));
    }

    /** The same, as the test which `Cobol.LoadedAs.isFile` takes, without a lambda at the call in a generated program. */
    static java.util.function.Predicate<String> routine(String library) {
        return name -> isRoutine(library, name);
    }

    private static boolean isNumber(String name) {
        return name.length() == 5 && name.startsWith("X\"") && name.endsWith("\"");
    }

    /**
     * The name of a program in an item, as {@link Cobol#programName}, but `X"91"` for the number of a routine: one byte from
     * X"80" on which is on the list, whatever character it is, or which is no character. `called_name` of the Rust.
     */
    static String programName(String library, String chars, String item, String... encoding) {
        String inside = Cobol.trimmedName(chars);
        if (inside.length() != 1 || inside.charAt(0) < 0x80) {
            return Cobol.programName(chars, item, encoding);
        }
        String number = String.format("X\"%02X\"", (int) inside.charAt(0));
        if (of(library).containsKey(number)) {
            return number;
        }
        try {
            return Cobol.programName(chars, item, encoding);
        } catch (IllegalStateException e) {
            // No character of the encoding.
            return number;
        }
    }

    /** The routines of the run-time system, which no pointer can call: `routines` of `cobaltite_description::services`. */
    private static final java.util.Set<String> RUN_TIME_SYSTEM = java.util.Set.of("""
@run-time-system@""".split("\n"));

    /** [MF] Ends the run at ADDRESS OF PROGRAM of one of them (HRLHLHCLANU045F012): `no_address` of the Rust. */
    static void refuseAddress(String name) {
        if (RUN_TIME_SYSTEM.contains(name.toUpperCase(Locale.ROOT))) {
            throw new IllegalStateException("not supported: ADDRESS OF PROGRAM \"" + name + "\"@no-pointer@@no-address@");
        }
    }

    /**
     * [MF] SET ... TO ENTRY of a name in an item which no program and no entry point has: the address for a routine of the run-time
     * system, whose CALL tells that (`no_call` of the Rust), or that of the error procedure (HRLHLHPDFC03).
     */
    static long addressOfEntry(String name) {
        return RUN_TIME_SYSTEM.contains(name.toUpperCase(Locale.ROOT))
            ? Cobol.Addresses.ofRoutine("@no-call@\"" + name + "\"@no-pointer@")
            : Cobol.Addresses.ofMissing(name);
    }

    /** Ends the run if the name, which no program has, is that of a routine of the library. */
    static void refuse(String library, String name, String statement, String... given) {
        String what = what(library, name);
        if (what == null) {
            return;
        }
        boolean isNumber = isNumber(name);
        if (isExecuted(library, name)) {
            String shown = isNumber ? name : '"' + name + '"';
            String also = isNumber
                ? ". Nothing takes its place in Java; cobaltite run and compiled programs take an answer of [[calls]]"
                : ". A given program of that name takes its place; the answers of [[calls]] are not for Java";
            throw new IllegalStateException("not supported: " + statement + ' ' + shown + ", " + what + ", which Cobaltite "
                + (statement.equals("CALL")
                    ? "executes in Java only for a CALL with its name in a literal"
                    : "executes only for a CALL of its name. So there is no address to give") + also);
        }
        StringBuilder text = new StringBuilder("not supported: ").append(statement).append(' ');
        text.append(isNumber ? name : '"' + name + '"').append(", ").append(what).append(", which Cobaltite does not have. ");
        if (List.of(given).contains(name)) {
            text.append("cobc 3.2 takes its own routine, not the given program of that name. ");
        }
        text.append("It is not known whether the system of the program has it, so ");
        // SET ... TO ENTRY has no ON EXCEPTION.
        text.append(statement.equals("CALL") ? "ON EXCEPTION is not taken. " : "there is no address to give. ");
        text.append(!isNumber && !library.equals("gc-library")
            ? "A given program of that name takes its place; the answers of [[calls]] are not for Java"
            : "Nothing takes its place in Java; cobaltite run and compiled programs take an answer of [[calls]]");
        throw new IllegalStateException(text.toString());
    }

    // -- the routines which are executed ----------------------------------------------------------------------------------

    private static IllegalStateException refusal(String name, String page, String what) {
        return new IllegalStateException("not supported: CALL " + name + ' ' + what + " (" + page + ")");
    }

    /** "Unable to allocate memory" and "Contradictory flags specification" (prcblr of Server Express 2.0). */
    private static final int NO_MEMORY = 157;
    private static final int CONTRADICTORY = 181;

    /** A parameter without a sign, passed BY VALUE in so many bytes: a negative number is a large one (HRLHLHPDF804). */
    private static java.math.BigInteger unsigned(Object number, int bytes) {
        return new BigDecimal(number.toString()).toBigInteger().and(java.math.BigInteger.ONE.shiftLeft(8 * bytes).subtract(java.math.BigInteger.ONE));
    }

    /**
     * CBL_ALLOC_MEM (HRCLRHCALL1B), as `cobaltite_runtime::memory`: the status and the address. `owner`: the class of the program which calls; `points`: UCA070, UCA069, UCA071 and UCA072.
     */
    static long[] allocate(Object size, int sizeBytes, Object flags, int flagBytes, String owner, String... points) {
        java.math.BigInteger bytes = unsigned(size, sizeBytes);
        long bits = unsigned(flags, flagBytes).longValue();
        // "Bit 1 and bit 2 or bit 3 are mutually exclusive".
        if ((bits & 0b10) != 0 && (bits & 0b1100) != 0) {
            return new long[] {CONTRADICTORY, 0};
        }
        if ((bits & ~0b1101L) != 0) {
            point(points[0]);
        }
        if (bytes.signum() == 0) {
            point(points[1]);
            bytes = java.math.BigInteger.ONE;
        }
        boolean isShared = (bits & 1) != 0;
        if (isShared && bytes.add(java.math.BigInteger.valueOf(Cobol.Addresses.shared())).compareTo(java.math.BigInteger.valueOf(64000)) > 0) {
            point(points[2]);
        }
        long address = Cobol.Addresses.allocate(new BigDecimal(bytes));
        if (address == 0) {
            return new long[] {NO_MEMORY, 0};
        }
        Cobol.Addresses.isOfRoutine(address, (bits & 0b101) != 0 ? null : owner, isShared);
        if (points[3].startsWith("-")) {
            Cobol.notKnown(Cobol.Addresses.block(address), points[3].substring(1));
        } else {
            point(points[3]);
        }
        return new long[] {0, address};
    }

    /**
     * The pointer after a status which is not 0, with `address` in it before: NULL stays so, and else what it has is not known
     * (UCA073). `refusal` is that of the CALL, for ADDRESS OF a record, which has no `area`.
     */
    static void leaves(Cobol.Area area, long address, String point, String refusal) {
        if (address == 0) {
            return;
        }
        if (!point.startsWith("-")) {
            point(point);
        } else if (area == null) {
            throw new IllegalStateException(refusal);
        } else {
            Cobol.notKnown(area, point.substring(1));
        }
    }

    /**
     * CBL_FREE_MEM (HRCLRHCALL27): `points` are UCA075 and UCA076. `ofStatus`: the item after RETURNING, or null; in the memory it has no
     * place, which `refusal` tells, and nothing is freed.
     */
    static void free(long address, Cobol.Area ofStatus, String refusal, String... points) {
        if (address == 0) {
            point(points[0]);
        } else if (Cobol.Addresses.isOfRoutine(address)) {
            if (ofStatus != null && Cobol.Area.overlap(ofStatus, Cobol.Addresses.block(address))) {
                throw new IllegalStateException(refusal);
            }
            Cobol.Addresses.release(address);
        } else {
            point(points[1]);
        }
    }

    /** A point which no manual settles: `-` and the refusal, or `+` and the warning. */
    private static void point(String decision) {
        if (decision.startsWith("-")) {
            throw new IllegalStateException(decision.substring(1));
        }
        Cobol.noted(decision.substring(1));
    }

    /** Where a text in an argument ends: `End` of `cobaltite_runtime::library`. A name ends at a space outside quotation marks, or at x"00". */
    enum End {
        NAME, NULL, SPACE;

        /**
         * How many of these characters the text has, with the one which ends it, or -1 if they do not tell it. A quotation mark is only
         * looked at with what is behind it, as two together are one. None of these is the second byte of a character in the encodings
         * which Java reads names in.
         */
        private int within(CharSequence seen, boolean isAll) {
            boolean isQuoted = false;
            for (int i = 0; i < seen.length(); i++) {
                char c = seen.charAt(i);
                if (this == NAME && c == '"') {
                    if (isQuoted && i + 1 == seen.length() && !isAll) {
                        return -1;
                    }
                    if (isQuoted && i + 1 < seen.length() && seen.charAt(i + 1) == '"') {
                        i++;
                    } else {
                        isQuoted = !isQuoted;
                    }
                } else if (c == 0 && this != SPACE || c == ' ' && this != NULL && !isQuoted) {
                    return i + 1;
                }
            }
            return -1;
        }
    }

    /**
     * The arguments of a routine but the numbers BY VALUE, with the names of their items. The routines read them only by this, so that
     * exactly what they ask for has to be known and not undefined (design/mf-library-memory.md, "The bytes which a routine uses").
     */
    static final class Arguments {
        /** What was asked for, each as "which from count", if somebody wants to know. */
        static java.util.List<String> asked;

        private final Cobol.Area[] areas;
        private final String[] names;

        Arguments(Cobol.Area[] areas, String... names) {
            this.areas = areas;
            this.names = names;
        }

        int count() {
            return areas.length;
        }

        String name(int which) {
            return names[which];
        }

        int size(int which) {
            return areas[which].size();
        }

        int room(int which) {
            return areas[which].room();
        }

        /** The storage of `count` bytes from `from` on, which counts from 0; they can go behind the item, as far as the storage goes. */
        private Cobol.Area part(int which, int from, int count) {
            Cobol.Area area = areas[which];
            return (from + count <= area.size() ? area : area.reaching(from + count)).part(from + 1, count);
        }

        String read(int which, int from, int count) {
            if (asked != null) {
                asked.add(which + " " + from + " " + count);
            }
            if (count == 0) {
                return "";
            }
            Cobol.Area part = part(which, from, count);
            String why = Cobol.unknownWhy(part);
            if (why != null) {
                throw new IllegalStateException(Cobol.unknownText(names[which], why));
            }
            Cobol.used(part, names[which]);
            return part.text();
        }

        /** A text which starts at `from`, with the character which ends it, or its `most` characters if none does: `text_up_to` of the Rust. */
        String text(int which, int from, int most, End end) {
            StringBuilder seen = new StringBuilder();
            while (true) {
                if (seen.length() < most) {
                    Cobol.Area rest = part(which, from + seen.length(), most - seen.length());
                    seen.append(rest.rawText(), 0, Cobol.knownUpTo(rest));
                }
                boolean isAll = seen.length() == most;
                int count = end.within(seen, isAll);
                if (count >= 0 || isAll) {
                    return read(which, from, count >= 0 ? count : most);
                }
                // Refused here, unless a level takes what is there.
                seen.append(read(which, from + seen.length(), 1));
            }
        }

        /** What is there before and behind them stays, also not known. */
        void put(int which, int from, String bytes) {
            if (!bytes.isEmpty()) {
                part(which, from, bytes.length()).set(bytes);
            }
        }

        /** The same for bytes which the routine has read there: only what it changed is stored. */
        void putBack(int which, int from, String bytes) {
            Cobol.Before before = bytes.isEmpty() ? null : Cobol.before(part(which, from, bytes.length()));
            put(which, from, bytes);
            Cobol.putBack(before);
        }

        /** Two places which share only some of their bytes are a point (UCA044). How far the second is behind the first, or null. */
        private Integer apart(int first, int second, String overlap) {
            Cobol.Area a = areas[first];
            Cobol.Area b = areas[second];
            if (Cobol.Area.overlap(a, b) && (a.size() != b.size() || Cobol.Area.distance(a, b) != 0)) {
                point(overlap);
            }
            return Cobol.Area.distance(a, b);
        }

        /** The same arguments, each of so many bytes. */
        private Arguments of(int... sizes) {
            Cobol.Area[] all = new Cobol.Area[areas.length];
            for (int i = 0; i < all.length; i++) {
                all[i] = sizes[i] <= areas[i].size() ? areas[i].part(1, sizes[i]) : areas[i].reaching(sizes[i]);
            }
            return new Arguments(all, names);
        }
    }

    /** `checked_sizes` of the Rust, for the length: a long, or a BigDecimal of an item which can have more. */
    private static int checked(String name, String page, Number length, Arguments at, int which, String parameter) {
        BigDecimal n = new BigDecimal(length.toString());
        if (n.signum() < 0) {
            throw refusal(name, page, "with the length " + n.toPlainString() + ", and no page tells what a negative one does");
        }
        int room = at.room(which);
        if (n.compareTo(BigDecimal.valueOf(room)) > 0) {
            throw refusal(name, page, "with the length " + n.toPlainString() + ", more than the " + room + " bytes from the start of " + parameter
                + " to the end of the storage which it is in, and what is behind that storage is not used yet");
        }
        return n.intValueExact();
    }

    /** CBL_TOUPPER and CBL_TOLOWER: `leads` are the bytes which begin a character of two, or null if no encoding tells them (HRCLRHCALL53, HRCLRHCALL52). */
    static void inCase(String name, String page, boolean isUpper, Arguments at, Number length, String leads, String inside) {
        int size = checked(name, page, length, at, 0, "string");
        char[] bytes = at.read(0, 0, size).toCharArray();
        boolean hasKept = false;
        boolean isUtf8 = leads == null && isUtf8(bytes);
        for (int i = 0; i < size; i++) {
            if (leads == null) {
                if (changes(bytes[i], isUpper)) {
                    if (!isUtf8 && i > 0 && bytes[i - 1] > 127) {
                        hasKept = true;
                    } else {
                        bytes[i] ^= 0x20;
                    }
                }
            } else if (leads.indexOf(bytes[i]) >= 0) {
                i++;
                hasKept |= i < size && changes(bytes[i], isUpper);
            } else if (changes(bytes[i], isUpper)) {
                bytes[i] ^= 0x20;
            }
        }
        if (hasKept) {
            point(inside);
        }
        at.putBack(0, 0, new String(bytes));
    }

    /** Whether they are UTF-8; the length can end within a character of it. */
    private static boolean isUtf8(char[] bytes) {
        java.nio.ByteBuffer in = java.nio.ByteBuffer.wrap(new String(bytes).getBytes(java.nio.charset.StandardCharsets.ISO_8859_1));
        return !java.nio.charset.StandardCharsets.UTF_8.newDecoder().decode(in, java.nio.CharBuffer.allocate(bytes.length), false).isError();
    }

    /** Only the letters of ASCII change, not a byte above 127 (BKPPPPLIBRS092). */
    private static boolean changes(char b, boolean isUpper) {
        return isUpper ? b >= 'a' && b <= 'z' : b >= 'A' && b <= 'Z';
    }

    /** CBL_NOT (HRCLRHCALL3F). */
    static void not(String name, String page, Arguments at, Number length) {
        int size = checked(name, page, length, at, 0, "target");
        char[] bytes = at.read(0, 0, size).toCharArray();
        for (int i = 0; i < size; i++) {
            bytes[i] ^= 0xFF;
        }
        at.putBack(0, 0, new String(bytes));
    }

    /** The routines with a source and a target, by their truth tables (HRCLRHCALL0E). */
    static void logic(String name, String page, String does, Arguments at, Number length, String overlap) {
        int size = checked(name, page, length, at, 0, "source");
        checked(name, page, length, at, 1, "target");
        Integer distance = size == 0 ? null : at.of(size, size).apart(0, 1, overlap);
        String from = at.read(0, 0, size);
        char[] bytes = at.read(1, 0, size).toCharArray();
        // From the left, on what is there then: of a target which begins in the source, the source has the new bytes.
        int behind = distance != null && distance > 0 ? distance : size;
        for (int i = 0; i < size; i++) {
            int s = i >= behind ? bytes[i - behind] : from.charAt(i);
            int t = bytes[i];
            bytes[i] = (char) (0xFF & switch (does) {
                case "And" -> s & t;
                case "Or" -> s | t;
                case "Xor" -> s ^ t;
                case "Eq" -> ~(s ^ t);
                case "Imp" -> ~s | t;
                default -> throw new IllegalStateException("no routine with a source and a target: " + does);
            });
        }
        at.putBack(1, 0, new String(bytes));
    }

    /** X"F4": the lowest bit of each of eight bytes, the first of which becomes bit 7 (HRCLRHCALL74). */
    static void pack(Arguments at, String noByte, String noArray, String overlap) {
        checkFirst(at, noByte, noArray);
        at.of(1, 8).apart(0, 1, overlap);
        int packed = 0;
        for (char b : at.read(1, 0, 8).toCharArray()) {
            packed = packed << 1 | b & 1;
        }
        at.put(0, 0, String.valueOf((char) packed));
    }

    /** X"F5": the other way (HRCLRHCALL75). */
    static void unpack(Arguments at, String noByte, String noArray, String overlap) {
        checkFirst(at, noByte, noArray);
        at.of(1, 8).apart(0, 1, overlap);
        char packed = at.read(0, 0, 1).charAt(0);
        StringBuilder bits = new StringBuilder();
        for (int i = 7; i >= 0; i--) {
            bits.append((char) (packed >> i & 1));
        }
        at.put(1, 0, bits.toString());
    }

    private static void checkFirst(Arguments at, String noByte, String noArray) {
        if (at.size(0) < 1) {
            throw new IllegalStateException(noByte);
        }
        if (at.size(1) < 8) {
            throw new IllegalStateException(noArray);
        }
    }
}
