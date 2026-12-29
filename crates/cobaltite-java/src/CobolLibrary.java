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

    /** A point which no manual settles: `-` and the refusal, or `+` and the warning. */
    private static void point(String decision) {
        if (decision.startsWith("-")) {
            throw new IllegalStateException(decision.substring(1));
        }
        Cobol.noted(decision.substring(1));
    }

    /** `checked_sizes` of the Rust, for the length: a long, or a BigDecimal of an item which can have more. */
    private static int checked(String name, String page, Number length, Cobol.Area a, String parameter) {
        BigDecimal n = new BigDecimal(length.toString());
        if (n.signum() < 0) {
            throw refusal(name, page, "with the length " + n.toPlainString() + ", and no page tells what a negative one does");
        }
        int room = a.room();
        if (n.compareTo(BigDecimal.valueOf(room)) > 0) {
            throw refusal(name, page, "with the length " + n.toPlainString() + ", more than the " + room + " bytes from the start of " + parameter
                + " to the end of the storage which it is in, and what is behind that storage is not used yet");
        }
        return n.intValueExact();
    }

    /** CBL_TOUPPER and CBL_TOLOWER: `leads` are the bytes which begin a character of two, or null if no encoding tells them (HRCLRHCALL53, HRCLRHCALL52). */
    static void inCase(String name, String page, boolean isUpper, Cobol.Area string, Number length, String leads, String inside) {
        int size = checked(name, page, length, string, "string");
        if (size == 0) {
            return;
        }
        Cobol.Area area = string.reaching(size);
        char[] bytes = area.text().toCharArray();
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
        area.put(1, size, new String(bytes));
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
    static void not(String name, String page, Cobol.Area target, Number length) {
        int size = checked(name, page, length, target, "target");
        if (size == 0) {
            return;
        }
        Cobol.Area area = target.reaching(size);
        char[] bytes = area.text().toCharArray();
        for (int i = 0; i < size; i++) {
            bytes[i] ^= 0xFF;
        }
        area.put(1, size, new String(bytes));
    }

    /** Two places which share only some of their bytes are a point (UCA044). */
    private static void checkOverlap(Cobol.Area first, Cobol.Area second, String overlap) {
        if (Cobol.Area.overlap(first, second) && (first.size() != second.size() || Cobol.Area.distance(first, second) != 0)) {
            point(overlap);
        }
    }

    /** The routines with a source and a target, by their truth tables (HRCLRHCALL0E). */
    static void logic(String name, String page, String does, Cobol.Area source, Cobol.Area target, Number length, String overlap) {
        int size = checked(name, page, length, source, "source");
        checked(name, page, length, target, "target");
        if (size == 0) {
            return;
        }
        Cobol.Area first = source.reaching(size);
        Cobol.Area second = target.reaching(size);
        checkOverlap(first, second, overlap);
        String from = first.text();
        char[] bytes = second.text().toCharArray();
        // From the left, on what is there then: of a target which begins in the source, the source has the new bytes.
        Integer distance = Cobol.Area.distance(first, second);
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
        second.put(1, size, new String(bytes));
    }

    /** X"F4": the lowest bit of each of eight bytes, the first of which becomes bit 7 (HRCLRHCALL74). */
    static void pack(Cobol.Area whole, Cobol.Area array, String noByte, String noArray, String overlap) {
        Cobol.Area one = first(whole, 1, noByte);
        Cobol.Area eight = first(array, 8, noArray);
        checkOverlap(one, eight, overlap);
        int packed = 0;
        for (char b : eight.text().toCharArray()) {
            packed = packed << 1 | b & 1;
        }
        one.put(1, 1, String.valueOf((char) packed));
    }

    /** X"F5": the other way (HRCLRHCALL75). */
    static void unpack(Cobol.Area whole, Cobol.Area array, String noByte, String noArray, String overlap) {
        Cobol.Area one = first(whole, 1, noByte);
        Cobol.Area eight = first(array, 8, noArray);
        checkOverlap(one, eight, overlap);
        char packed = one.text().charAt(0);
        StringBuilder bits = new StringBuilder();
        for (int i = 7; i >= 0; i--) {
            bits.append((char) (packed >> i & 1));
        }
        eight.put(1, 8, bits.toString());
    }

    private static Cobol.Area first(Cobol.Area a, int size, String shorter) {
        if (a.size() < size) {
            throw new IllegalStateException(shorter);
        }
        return a.reaching(size);
    }
}
