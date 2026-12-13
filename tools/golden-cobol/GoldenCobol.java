import java.io.FileInputStream;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.io.Reader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

import koopa.cobol.sources.CompilerDirectives;
import koopa.cobol.sources.ContinuationOfLines;
import koopa.cobol.sources.InlineComments;
import koopa.cobol.sources.LOCCount;
import koopa.cobol.sources.ProgramArea;
import koopa.cobol.sources.Replacing;
import koopa.cobol.sources.SourceFormat;
import koopa.core.data.Data;
import koopa.core.data.Token;
import koopa.core.sources.LineSplitter;
import koopa.core.sources.Source;
import koopa.core.sources.TokenSeparator;
import koopa.core.trees.Tree;
import koopa.core.util.TabStops;

/**
 * Golden output generator for the cobaltite-cobol Rust port.
 * <p>
 * Usage: GoldenCobol FILE FORMAT STAGE [TABLENGTH [TABSTOPS]]
 * <p>
 * Builds the non-preprocessing pipeline of CobolTokens:
 * LineSplitter, CompilerDirectives, ProgramArea, TokenSeparator,
 * InlineComments, ContinuationOfLines, followed by Replacing and LOCCount,
 * and prints the data coming out of the requested STAGE (directives, area,
 * separator, inline, continuation, all). Files are read as ISO-8859-1. Token
 * tags are printed sorted; control characters in text are escaped.
 */
public class GoldenCobol {
	public static void main(String[] args) throws Exception {
		final String file = args[0];
		final SourceFormat format = SourceFormat.valueOf(args[1]);
		final String stage = args[2];
		final int tabLength = args.length > 3 ? Integer.parseInt(args[3]) : 1;
		final TabStops tabStops = new TabStops();
		if (args.length > 4)
			tabStops.fromString(args[4]);

		final Reader reader = new InputStreamReader(new FileInputStream(file),
				StandardCharsets.ISO_8859_1);

		Source s = new LineSplitter((String) null, reader);
		s = new CompilerDirectives(s, format);
		if (!stage.equals("directives")) {
			s = new ProgramArea(s, tabLength, tabStops);
			if (!stage.equals("area")) {
				s = new TokenSeparator(s);
				if (!stage.equals("separator")) {
					s = new InlineComments(s);
					if (!stage.equals("inline")) {
						s = new ContinuationOfLines(s);
						if (stage.equals("all")) {
							s = new Replacing(s);
							s = new LOCCount(s);
						}
					}
				}
			}
		}

		final PrintStream out = new PrintStream(System.out, true, "UTF-8");
		Data d;
		while ((d = s.next()) != null)
			out.println(format(d));

		if (stage.equals("all"))
			out.println(s.getSource(LOCCount.class).toString());
	}

	static String format(Data d) {
		if (d instanceof Tree)
			return format((Tree) d);
		if (!(d instanceof Token))
			return d.toString();
		final Token t = (Token) d;
		final StringBuilder b = new StringBuilder();
		b.append(t.isReplacement() ? '{' : '[');
		b.append(t.getStart()).append('|').append(escape(t.getText()))
				.append('|').append(t.getEnd());
		b.append(t.isReplacement() ? '}' : ']');
		final List<String> tags = new ArrayList<>();
		for (Object tag : t.getTags())
			tags.add(tag.toString());
		Collections.sort(tags);
		for (String tag : tags)
			b.append(" @").append(tag);
		return b.toString();
	}

	/** Directives come as trees: "name(", the children, and ")". */
	static String format(Tree tree) {
		if (tree.isToken())
			return format(tree.getData());
		final StringBuilder b = new StringBuilder();
		b.append(tree.getName()).append('(');
		for (int i = 0; i < tree.getChildCount(); i++)
			b.append('\n').append(format(tree.getChild(i)));
		return b.append("\n)").toString();
	}

	static String escape(String s) {
		return s.replace("\\", "\\\\").replace("\r", "\\r").replace("\n", "\\n")
				.replace("\t", "\\t");
	}
}
