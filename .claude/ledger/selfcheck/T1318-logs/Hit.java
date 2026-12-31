public class Hit {
    static String trimmedEnd(String c) { int to = c.length(); while (to > 0 && (c.charAt(to - 1) == ' ' || c.charAt(to - 1) == '\0')) to--; return c.substring(0, to); }
    static String cutAsWritten(String name) { int s = name.indexOf(' '), n = name.indexOf('\0'); int at = s < 0 ? n : n < 0 ? s : Math.min(s, n); return at < 0 ? name : name.substring(0, at); }
    public static void main(String[] a) {
        String set = "a \0b"; int n = 0, bad = 0;
        for (int len = 0; len <= 7; len++) for (int k = 0; k < Math.pow(4, len); k++) { StringBuilder s = new StringBuilder(); for (int i = 0, x = k; i < len; i++, x /= 4) s.append(set.charAt(x % 4)); n++; if (!cutAsWritten(trimmedEnd(s.toString())).equals(cutAsWritten(s.toString()))) bad++; }
        System.out.println(n + " names of up to 7 characters a, b, space and x\"00\": cutAsWritten behind trimmedEnd differs from cutAsWritten alone in " + bad);
    }
}
