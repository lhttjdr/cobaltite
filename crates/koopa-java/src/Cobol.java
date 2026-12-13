import java.math.BigDecimal;
import java.math.BigInteger;
import java.math.RoundingMode;
import java.util.function.Supplier;

/**
 * What COBOL does differently from Java, for programs which were made from COBOL.
 *
 * <p>Text has no spaces at its end in Java. In COBOL it fills its field with them; methods which need to know get the
 * size of the field.
 */
final class Cobol {

    private Cobol() {
    }

    /** Ends the program from anywhere in it. */
    static final class StopRun extends RuntimeException {
        private static final long serialVersionUID = 1L;

        StopRun() {
            super("STOP RUN", null, false, false);
        }
    }

    // -- text ---------------------------------------------------------------

    /** With spaces up to the size of the field. */
    static String pad(String text, int size) {
        return text.length() >= size ? text : text + " ".repeat(size - text.length());
    }

    /** Without the spaces at the end. Other white space is kept. */
    static String strip(String text) {
        int end = text.length();
        while (end > 0 && text.charAt(end - 1) == ' ') {
            end--;
        }
        return text.substring(0, end);
    }

    /** What fits into a shorter field. */
    static String left(String text, int size) {
        return text.length() <= size ? text : strip(text.substring(0, size));
    }

    /** For a field with JUSTIFIED RIGHT. */
    static String right(String text, int size) {
        return strip(text.length() >= size ? text.substring(text.length() - size) : " ".repeat(size - text.length()) + text);
    }

    /** The part of a field of this size which starts at a position, counted from 1. */
    static String part(String text, int size, int start, int length) {
        checkPart(size, start, length);
        return strip(pad(text, size).substring(start - 1, start - 1 + length));
    }

    /** The field with another text in this part. */
    static String replace(String text, int size, int start, int length, String part) {
        checkPart(size, start, length);
        String all = pad(text, size);
        return strip(all.substring(0, start - 1) + pad(left(part, length), length) + all.substring(start - 1 + length));
    }

    private static void checkPart(int size, int start, int length) {
        if (start < 1 || length < 1 || start - 1 + length > size) {
            throw new IndexOutOfBoundsException("(" + start + ":" + length + ") is not within " + size + " characters");
        }
    }

    /** The order of two texts, as if the shorter one had spaces after it. */
    static int compare(String a, String b) {
        for (int i = 0; i < Math.max(a.length(), b.length()); i++) {
            int order = Character.compare(i < a.length() ? a.charAt(i) : ' ', i < b.length() ? b.charAt(i) : ' ');
            if (order != 0) {
                return order;
            }
        }
        return 0;
    }

    static boolean isNumeric(String field) {
        return field.chars().allMatch(c -> c >= '0' && c <= '9');
    }

    static boolean isAlphabetic(String field) {
        return field.chars().allMatch(c -> c == ' ' || (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z'));
    }

    static boolean isUpperCase(String field) {
        return field.chars().allMatch(c -> c == ' ' || (c >= 'A' && c <= 'Z'));
    }

    static boolean isLowerCase(String field) {
        return field.chars().allMatch(c -> c == ' ' || (c >= 'a' && c <= 'z'));
    }

    // -- numbers ------------------------------------------------------------

    /** Whether there are no more digits than this before the decimal point. */
    static boolean fits(long value, int digits) {
        return digits > 18 || Math.abs(value) < BigInteger.TEN.pow(digits).longValue();
    }

    static boolean fits(BigDecimal value, int digits) {
        return value.abs().compareTo(BigDecimal.TEN.pow(digits)) < 0;
    }

    /** Only the last digits before the decimal point, and the first ones after it, as they fit into a field. */
    static BigDecimal truncate(BigDecimal value, int digits, int decimals) {
        return value.setScale(decimals, RoundingMode.DOWN).remainder(BigDecimal.TEN.pow(digits));
    }

    /** The digits of an integer, without its sign. */
    static String digits(long value, int count) {
        String all = Long.toString(value).replace("-", "");
        return all.length() >= count ? all.substring(all.length() - count) : "0".repeat(count - all.length()) + all;
    }

    /** The number in a field with text. Spaces count as zeros, also those at the end. */
    static BigDecimal number(String field) {
        StringBuilder digits = new StringBuilder("0");
        for (char c : field.substring(Math.max(0, field.length() - 31)).toCharArray()) {
            if ((c & 15) > 9) {
                throw new NumberFormatException("'" + field + "' is not a number");
            }
            digits.append(c & 15);
        }
        return new BigDecimal(digits.toString());
    }

    /** As DISPLAY shows a number with a picture such as S9(5)V99. */
    static String show(long value, String picture) {
        return show(BigDecimal.valueOf(value), picture);
    }

    static String show(BigDecimal value, String picture) {
        boolean isSigned = picture.startsWith("S");
        String all = expand(isSigned ? picture.substring(1) : picture);
        int point = all.indexOf('V');
        int decimals = point < 0 ? 0 : all.length() - point - 1;
        int count = point < 0 ? all.length() : all.length() - 1;
        BigInteger unscaled = value.setScale(decimals, RoundingMode.DOWN).unscaledValue();
        String digits = unscaled.abs().toString();
        digits = "0".repeat(Math.max(0, count - digits.length())) + digits;
        String sign = !isSigned ? "" : unscaled.signum() < 0 ? "-" : "+";
        int before = digits.length() - decimals;
        return sign + digits.substring(0, before) + (decimals > 0 ? "." + digits.substring(before) : "");
    }

    // -- edited fields ------------------------------------------------------

    /** Text with the spaces, zeros and slashes of a picture such as XXBXX in it. */
    static String editText(String text, String picture) {
        StringBuilder out = new StringBuilder();
        int next = 0;
        for (char c : expand(picture).toCharArray()) {
            switch (c) {
                case 'B' -> out.append(' ');
                case '0', '/' -> out.append(c);
                default -> {
                    out.append(next < text.length() ? text.charAt(next) : ' ');
                    next++;
                }
            }
        }
        return strip(out.toString());
    }

    static String edit(long value, String picture) {
        return edit(BigDecimal.valueOf(value), picture);
    }

    static String edit(BigDecimal value, String picture) {
        return edit(value, picture, false, false);
    }

    static String edit(long value, String picture, boolean commaIsPoint, boolean blankWhenZero) {
        return edit(BigDecimal.valueOf(value), picture, commaIsPoint, blankWhenZero);
    }

    /** A number in a picture such as ZZ,ZZ9.99-. */
    static String edit(BigDecimal value, String picture, boolean commaIsPoint, boolean blankWhenZero) {
        char point = commaIsPoint ? ',' : '.';
        char comma = commaIsPoint ? '.' : ',';
        // CR and DB as one character each, which is doubled in the end.
        String all = expand(picture).replace("CR", "c").replace("DB", "d");

        // The first of several signs only makes room for the others.
        char floating = 0;
        for (char c : all.toCharArray()) {
            if ("9ZB0/VcdP*".indexOf(c) < 0 && c != point && c != comma && all.indexOf(c) != all.lastIndexOf(c)) {
                floating = c;
            }
        }
        int count = 0;
        int decimals = 0;
        boolean isAfterPoint = false;
        boolean hasFloated = false;
        for (char c : all.toCharArray()) {
            if (c == point || c == 'V') {
                isAfterPoint = true;
            } else if (c == '9' || c == 'Z' || c == '*' || (c == floating && hasFloated)) {
                count++;
                decimals += isAfterPoint ? 1 : 0;
            } else if (c == floating) {
                hasFloated = true;
            }
        }

        BigInteger number = value.setScale(decimals, RoundingMode.DOWN).unscaledValue().abs().mod(BigInteger.TEN.pow(count));
        boolean isZero = number.signum() == 0;
        boolean isNegative = value.signum() < 0 && !isZero;
        char fill = all.indexOf('*') >= 0 ? '*' : ' ';
        boolean suppresses = all.indexOf('Z') >= 0 || all.indexOf('*') >= 0 || floating != 0;
        if (isZero && (blankWhenZero || (suppresses && all.indexOf('9') < 0))) {
            StringBuilder blank = new StringBuilder();
            for (char c : all.toCharArray()) {
                boolean showsPoint = c == point && fill == '*' && !blankWhenZero;
                String one = showsPoint ? String.valueOf(c) : String.valueOf(blankWhenZero ? ' ' : fill);
                blank.append(c == 'V' ? "" : c == 'c' || c == 'd' ? one + one : one);
            }
            return strip(blank.toString());
        }

        String digits = count == 0 ? "" : number.toString();
        digits = "0".repeat(Math.max(0, count - digits.length())) + digits;
        StringBuilder out = new StringBuilder();
        int next = 0;
        boolean isLeading = false;
        boolean hasStarted = false;
        boolean isInString = false;
        boolean floats = false;
        for (char c : all.toCharArray()) {
            boolean isSuppressing = c == 'Z' || c == '*' || (c == floating && c != 0);
            if (c == floating && !isInString) {
                isInString = true;
                floats = true;
                isLeading = !hasStarted;
                out.append(fill);
                continue;
            }
            if (isSuppressing && !isInString) {
                isInString = true;
                isLeading = !hasStarted;
            }
            if (isSuppressing && isLeading && digits.charAt(next) == '0') {
                out.append(fill);
                next++;
                continue;
            }
            if (isSuppressing || c == '9' || c == point || c == 'V') {
                if (isLeading && floats) {
                    out.setCharAt(out.length() - 1, sign(floating, isNegative));
                }
                isLeading = false;
                hasStarted = true;
            }
            if (isSuppressing || c == '9') {
                out.append(digits.charAt(next++));
            } else if (c == point) {
                out.append(c);
            } else if (c == comma || c == 'B' || c == '0' || c == '/') {
                out.append(isLeading ? fill : c == 'B' ? ' ' : c);
            } else if (c == 'c' || c == 'd') {
                out.append(!isNegative ? "  " : c == 'c' ? "CR" : "DB");
            } else if (c != 'V') {
                out.append(sign(c, isNegative));
            }
        }
        return strip(out.toString());
    }

    private static char sign(char symbol, boolean isNegative) {
        return symbol == '+' && isNegative ? '-' : symbol == '-' && !isNegative ? ' ' : symbol;
    }

    /** 9(3) as 999. */
    private static String expand(String picture) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < picture.length(); i++) {
            char c = picture.charAt(i);
            if (c == '(') {
                int end = picture.indexOf(')', i);
                int times = Integer.parseInt(picture.substring(i + 1, end));
                out.append(String.valueOf(out.charAt(out.length() - 1)).repeat(times - 1));
                i = end;
            } else {
                out.append(c);
            }
        }
        return out.toString();
    }

    // -- tables -------------------------------------------------------------

    /** Puts a new object into each place of an array. */
    static <T> T[] table(T[] array, Supplier<T> make) {
        for (int i = 0; i < array.length; i++) {
            array[i] = make.get();
        }
        return array;
    }
}
