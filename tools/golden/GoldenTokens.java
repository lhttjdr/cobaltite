import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

import koopa.core.data.*;
import koopa.core.data.markers.*;
import koopa.core.sources.*;
import koopa.core.trees.*;
import koopa.core.util.LineEndings;

/**
 * Golden-output generator for the Rust port of koopa.core.sources and
 * XMLSerializer. See tools/golden/README in regen.sh for usage.
 *
 * Usage: java -cp "koopa.jar;lib/*" GoldenTokens.java MODE INPUT RESOURCE
 *
 * MODE is one of: basic, lines, lines-nonsticky, bash, xml.
 * Input files are always read as UTF-8. Output is written as UTF-8 to stdout.
 * Each token is printed on its own line in a stable format (tags sorted,
 * ranges spelled out, control and non-ASCII chars escaped); the Rust side
 * (crates/cobaltite-core/tests/golden.rs) prints the exact same format.
 */
public class GoldenTokens {
	public static void main(String[] args) throws Exception {
		String mode = args[0];
		String input = args[1];
		String resource = args[2];
		Reader reader = new InputStreamReader(new FileInputStream(input),
				StandardCharsets.UTF_8);
		PrintStream out = new PrintStream(new FileOutputStream(FileDescriptor.out), true, "UTF-8");

		Source source;
		switch (mode) {
		case "basic":
			source = BasicTokens.getNewSource(resource, reader);
			break;
		case "lines":
			source = new LineSplitter(resource, reader);
			break;
		case "lines-nonsticky":
			LineEndings.setSticky(false);
			source = new LineSplitter(resource, reader);
			break;
		case "bash":
			source = new BashStyleComments(BasicTokens.getNewSource(resource, reader));
			break;
		case "xml":
			out.print(xml(resource, reader));
			return;
		default:
			throw new IllegalArgumentException(mode);
		}

		Data d;
		while ((d = source.next()) != null)
			out.print(dump((Token) d) + "\n");
	}

	static String xml(String resource, Reader reader) throws IOException {
		// Root holds one "line" node per line; COMMENT tokens come from '#'.
		Source source = new BashStyleComments(BasicTokens.getNewSource(resource, reader));
		Tree root = new Tree(Start.on("test", "root"));
		LinkedList<Data> line;
		while ((line = Sources.getLine(source)) != null) {
			Tree node = new Tree(Start.on("test", "line"));
			for (Data d : line)
				node.addChild(new Tree(d));
			root.addChild(node);
		}
		root.addChild(new Tree(Start.on("test", "empty")));
		Tree water = new Tree(InWater.getInstance());
		water.addChild(new Tree(new Token("hidden", new Position(resource, 1, 1, 1), new Position(resource, 6, 1, 6))));
		root.addChild(water);

		// A node made of tokens replacing something in another resource.
		Replaced replaced = new Replaced(new Position(resource, 3, 1, 3), new Position(resource, 9, 1, 9), null);
		Source copy = new AsReplacing(BasicTokens.getNewSource("COPYBOOK.cpy",
				new StringReader("COPIED ]]> TEXT")), replaced);
		Tree copied = new Tree(Start.on("test", "copied"));
		Data d;
		while ((d = copy.next()) != null)
			copied.addChild(new Tree(d));
		root.addChild(copied);

		// A node spanning both resources.
		Tree mixed = new Tree(Start.on("test", "mixed"));
		mixed.addChild(new Tree(new Token("A", new Position(resource, 1, 1, 1), new Position(resource, 1, 1, 1))));
		mixed.addChild(new Tree(new Token("B", new Position("COPYBOOK.cpy", 4, 1, 4), new Position("COPYBOOK.cpy", 4, 1, 4)).asReplacing(replaced)));
		root.addChild(mixed);

		return XMLSerializer.serialize(root);
	}

	static String dump(Token t) {
		StringBuilder sb = new StringBuilder();
		sb.append(t.isReplacement() ? "{" : "[");
		sb.append(t.getStart()).append("|").append(t.getText()).append("|").append(t.getEnd());
		sb.append(t.isReplacement() ? "}" : "]");
		List<String> tags = new ArrayList<>();
		for (Object tag : t.getTags())
			tags.add(tag.toString());
		Collections.sort(tags);
		for (String tag : tags)
			sb.append(" @").append(tag);
		sb.append(" ranges=");
		boolean first = true;
		for (Range r : t.getRanges()) {
			if (!first)
				sb.append(";");
			first = false;
			sb.append(pos(r.getStart())).append("-").append(pos(r.getEnd()));
		}
		return escape(sb.toString());
	}

	static String pos(Position p) {
		return p.getPositionInFile() + ":" + p.getLinenumber() + ":" + p.getPositionInLine();
	}

	static String escape(String s) {
		StringBuilder sb = new StringBuilder();
		for (char c : s.toCharArray()) {
			if (c == '\r') sb.append("\\r");
			else if (c == '\n') sb.append("\\n");
			else if (c == '\t') sb.append("\\t");
			else if (c == '\\') sb.append("\\\\");
			else if (c < 0x20 || c > 0x7e) sb.append(String.format("\\u%04X", (int) c));
			else sb.append(c);
		}
		return sb.toString();
	}
}
