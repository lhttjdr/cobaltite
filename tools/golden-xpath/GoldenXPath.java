import java.io.File;
import java.io.IOException;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.io.Writer;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.List;

import koopa.cobol.parser.CobolParser;
import koopa.cobol.parser.ParseResults;
import koopa.cobol.projects.StandardCobolProject;
import koopa.core.data.Data;
import koopa.core.data.Token;
import koopa.core.data.markers.InWater;
import koopa.core.data.markers.Start;
import koopa.core.trees.KoopaTreeBuilder;
import koopa.core.trees.Tree;
import koopa.core.trees.XMLSerializer;
import koopa.core.trees.jaxen.KoopaXPath;
import koopa.core.trees.jaxen.TreeAttribute;

/**
 * Generates golden XPath results for the Rust port of Koopa's Jaxen support.
 *
 * Usage: java -cp koopa.jar;lib/*;. GoldenXPath sample.cbl expressions.txt outdir
 *
 * Writes outdir/sample.xml (XMLSerializer), outdir/sample.tree (a lossless
 * line based dump including water, tags and line numbers) and
 * outdir/sample.golden (the result of every expression).
 */
public class GoldenXPath {

	public static void main(String[] args) throws IOException {
		final File source = new File(args[0]);
		final List<String> expressions = Files.readAllLines(new File(args[1]).toPath(), StandardCharsets.UTF_8);
		final File out = new File(args[2]);
		out.mkdirs();

		final CobolParser parser = new CobolParser();
		parser.setProject(new StandardCobolProject());
		parser.setBuildTrees(true);
		final ParseResults results = parser.parse(source);
		if (!results.isValidInput())
			System.err.println("Warning: input is not valid.");

		final Tree tree = results.getParse().getTarget(KoopaTreeBuilder.class).getTree();

		XMLSerializer.serialize(tree, new File(out, "sample.xml"));

		try (PrintWriter w = writer(new File(out, "sample.tree"))) {
			dump(w, tree, "");
		}

		try (PrintWriter w = writer(new File(out, "sample.golden"))) {
			for (String expr : expressions) {
				if (expr.isEmpty())
					continue;
				w.println("=== " + expr);
				try {
					Object result = new KoopaXPath(expr).evaluate(tree);
					print(w, result);
				} catch (Throwable t) {
					w.println("error " + t.getClass().getSimpleName());
				}
			}
		}
	}

	private static PrintWriter writer(File file) throws IOException {
		Writer w = new OutputStreamWriter(Files.newOutputStream(file.toPath()), StandardCharsets.UTF_8);
		return new PrintWriter(w);
	}

	private static void dump(PrintWriter w, Tree tree, String dent) {
		final Data data = tree.getData();
		if (data instanceof Start) {
			Start s = (Start) data;
			w.println(dent + "N " + tree.getLine() + " " + s.getNamespace() + " " + s.getName());
		} else if (data instanceof InWater) {
			w.println(dent + "W " + tree.getLine());
		} else if (data instanceof Token) {
			Token t = (Token) data;
			StringBuilder tags = new StringBuilder();
			for (Object tag : t.getTags()) {
				if (tags.length() > 0)
					tags.append(',');
				tags.append(tag);
			}
			if (tags.length() == 0)
				tags.append('-');
			w.println(dent + "T " + t.getStart().getLinenumber() + " " + tags + " " + escape(t.getText()));
		} else {
			w.println(dent + "? " + escape(String.valueOf(data)));
		}
		for (Tree child : tree.getChildren())
			dump(w, child, dent + "  ");
	}

	private static String escape(String s) {
		if (s == null)
			return "\\0";
		StringBuilder b = new StringBuilder();
		for (char c : s.toCharArray()) {
			switch (c) {
			case '\\': b.append("\\\\"); break;
			case '\n': b.append("\\n"); break;
			case '\r': b.append("\\r"); break;
			case '\t': b.append("\\t"); break;
			default: b.append(c);
			}
		}
		return b.toString();
	}

	private static String path(Tree tree) {
		if (tree.getParent() == null)
			return "/";
		StringBuilder b = new StringBuilder();
		while (tree.getParent() != null) {
			b.insert(0, "/" + tree.getChildIndex());
			tree = tree.getParent();
		}
		return b.toString();
	}

	private static void print(PrintWriter w, Object result) {
		if (result == null) {
			w.println("null");
		} else if (result instanceof List<?>) {
			List<?> list = (List<?>) result;
			if (list.size() == 1 && list.get(0) == null) {
				// Jaxen hands back a null String (e.g. string() of an element)
				// wrapped in a list.
				w.println("null-string");
				return;
			}
			w.println("nodeset " + list.size());
			for (Object o : list)
				w.println("  " + node(o));
		} else if (result instanceof String) {
			w.println("string " + escape((String) result));
		} else if (result instanceof Number) {
			w.println("number " + ((Number) result).doubleValue());
		} else if (result instanceof Boolean) {
			w.println("boolean " + result);
		} else {
			w.println("other " + result.getClass().getName() + " " + escape(result.toString()));
		}
	}

	private static String node(Object o) {
		if (o == null) {
			return "null";
		} else if (o instanceof TreeAttribute) {
			TreeAttribute a = (TreeAttribute) o;
			return "A " + path(a.getTree()) + " " + a.getName() + "=" + escape(a.getValue());
		} else if (o instanceof Tree) {
			Tree t = (Tree) o;
			Data d = t.getData();
			if (d instanceof Token)
				return "T " + path(t) + " " + escape(((Token) d).getText());
			else if (d instanceof Start)
				return "E " + path(t) + " " + ((Start) d).getName();
			else if (d instanceof InWater)
				return "E " + path(t) + " water";
			else
				return "? " + path(t);
		} else if (o instanceof String) {
			return "S " + escape((String) o);
		} else if (o instanceof Number) {
			return "D " + ((Number) o).doubleValue();
		} else if (o instanceof Boolean) {
			return "B " + o;
		} else {
			return "O " + o.getClass().getName();
		}
	}
}
