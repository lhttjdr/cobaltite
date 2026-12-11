import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;

/**
 * Writes the golden input files (UTF-8, exact line endings) to the directory
 * given as first argument.
 */
public class MakeInputs {
	public static void main(String[] args) throws Exception {
		Path out = Paths.get(args[0]);
		Files.createDirectories(out);

		Map<String, String> cases = new LinkedHashMap<>();
		cases.put("mixed_crlf.txt", "IDENTIFICATION DIVISION.\r\n"
				+ "  MOVE \"abc\"-\r\n"
				+ "   'x''y' TO B-1.\n"
				+ "\tDISPLAY 'unterminated\rX123ABC\r\n"
				+ "\r\n"
				+ "END");
		cases.put("lf.txt", "a\nb\n\nc");
		cases.put("cr.txt", "a\rb\r\r\nc\n\n");
		cases.put("trailing_cr.txt", "abc\r\ndef\r");
		cases.put("trailing_cr_only.txt", "abc\r");
		cases.put("quotes.txt", "\"abc\"- next\n"
				+ "\"abc\"-x\n"
				+ "\"abc\"-\n"
				+ "\"abc\"-\tz\n"
				+ "'a''b' 'c'\n"
				+ "\"abc\"x\n"
				+ "\"\"\n"
				+ "\"\n"
				+ "'abc\"\n"
				+ "X\"q\"Y'r'-'s'\n"
				+ "\"a\"\"\"\n");
		cases.put("fullwidth.txt",
				"全角　スペース ＡＢＣ１２３"
						+ " x²½ Ⅻ ① 〇 Ⓐ é ٣٤ ߁ ꘠"
						+ " ʰͅั\n"
						+ "WORD-WITH-DASHES- -LEAD 12AB 3.14 a_b $%&()\n");
		cases.put("tabs.txt", "\t\t  \tA\t B\n \t\n");
		cases.put("bash.txt", "# comment here\nword # trailing -- dashes\n#\nx\n  #notalone\n");
		cases.put("empty.txt", "");
		cases.put("xml.txt", "MOVE A TO B.\n# a -- comment ---\nDISPLAY \"]]>\" ']]]]>'.\n");

		for (Map.Entry<String, String> e : cases.entrySet())
			Files.write(out.resolve(e.getKey()), e.getValue().getBytes(StandardCharsets.UTF_8));
	}
}
