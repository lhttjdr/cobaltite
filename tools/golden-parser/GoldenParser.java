import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintStream;
import java.io.Writer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.regex.Pattern;

import koopa.cobol.CobolFiles;
import koopa.cobol.parser.CobolParser;
import koopa.cobol.parser.ParseResults;
import koopa.cobol.projects.StandardCobolProject;
import koopa.cobol.sources.CopyInclude;
import koopa.cobol.sources.Replace;
import koopa.cobol.sources.SourceFormat;
import koopa.core.data.Position;
import koopa.core.data.Token;
import koopa.core.data.tags.AreaTag;
import koopa.core.data.tags.IslandTag;
import koopa.core.data.tags.SyntacticTag;
import koopa.core.parsers.Messages;
import koopa.core.parsers.Parse;
import koopa.core.targets.TokenTracker;
import koopa.core.trees.KoopaTreeBuilder;
import koopa.core.trees.Tree;
import koopa.core.trees.XMLSerializer;
import koopa.core.util.Tuple;

/**
 * Golden output generator for the cobaltite-parser Rust port.
 * <p>
 * Usage: GoldenParser [options] OUT.tsv FILE_OR_FOLDER...
 * <p>
 * Options: --free | --variable (default FIXED), --preprocess, -I PATH
 * (copybook path), --full DIR (also write the normalised XML of every file
 * to DIR), --only-cbl (folders: only *.CBL files, as in
 * Cobol85PreprocessingTest).
 * <p>
 * Must run with -Dkoopa.xml.include_positioning=true. For every file one TSV
 * line is written (see HEADER). The XML is normalised before hashing: the
 * folder part of file="..." and replaced-file="..." attributes is dropped,
 * so the hashes do not depend on where the files live.
 */
public class GoldenParser {

	static final String HEADER = "file\tvalid\ttokens\tland\twater\terrors\twarnings\tdirectives"
			+ "\tfinal\tlines\tcode\tcomments\txml_sha256\tmessages";

	static final Pattern FILE_ATTR = Pattern.compile("((?:replaced-)?file)=\"[^\"]*[\\\\/]");

	public static void main(String[] args) throws Exception {
		SourceFormat format = SourceFormat.FIXED;
		boolean preprocess = false;
		boolean onlyCbl = false;
		File full = null;
		List<String> copybookPaths = new ArrayList<>();
		List<String> rest = new ArrayList<>();
		for (int i = 0; i < args.length; i++) {
			switch (args[i]) {
			case "--free": format = SourceFormat.FREE; break;
			case "--variable": format = SourceFormat.VARIABLE; break;
			case "--preprocess": preprocess = true; break;
			case "--only-cbl": onlyCbl = true; break;
			case "-I": copybookPaths.add(args[++i]); break;
			case "--full": full = new File(args[++i]); break;
			default: rest.add(args[i]);
			}
		}

		final StandardCobolProject project = new StandardCobolProject();
		project.setDefaultFormat(format);
		project.setDefaultPreprocessing(preprocess);
		for (String p : copybookPaths)
			project.addCopybookPath(new File(p));

		final CobolParser parser = new CobolParser();
		parser.setProject(project);
		parser.setBuildTrees(true);
		parser.setKeepingTrackOfTokens(true);

		List<File> files = new ArrayList<>();
		for (String a : rest.subList(1, rest.size())) {
			File f = new File(a);
			if (f.isDirectory()) {
				File[] list = onlyCbl
						? f.listFiles((d, n) -> n.toUpperCase().endsWith(".CBL"))
						: f.listFiles(CobolFiles.getFilenameFilter());
				Arrays.sort(list);
				files.addAll(Arrays.asList(list));
			} else
				files.add(f);
		}

		if (full != null)
			full.mkdirs();

		long total = 0;
		try (PrintStream out = new PrintStream(new FileOutputStream(rest.get(0)), true, "UTF-8")) {
			out.println(HEADER);
			for (File f : files) {
				final long start = System.nanoTime();
				final ParseResults results = parser.parse(f);
				total += System.nanoTime() - start;
				out.println(line(results, full));
			}
		}
		System.err.println("Parsed " + files.size() + " files in " + (total / 1000000) + " ms");
	}

	static String line(ParseResults results, File full) throws Exception {
		final Parse parse = results.getParse();
		final Messages messages = parse.getMessages();
		final TokenTracker tracker = parse.getTarget(TokenTracker.class);

		int tokens = 0, land = 0, water = 0;
		for (Token t : tracker.getTokens()) {
			if (!t.hasTag(AreaTag.PROGRAM_TEXT_AREA) || t.hasTag(AreaTag.COMMENT))
				continue;
			if (t.hasTag(SyntacticTag.SEPARATOR) && t.getText().trim().length() == 0)
				continue;
			tokens += 1;
			if (t.hasTag(IslandTag.LAND))
				land += 1;
			else if (t.hasTag(IslandTag.WATER))
				water += 1;
		}

		int directives = 0;
		final CopyInclude copyInclude = parse.getSource(CopyInclude.class);
		if (copyInclude != null)
			directives += copyInclude.getHandledDirectives().size();
		final Replace replace = parse.getSource(Replace.class);
		if (replace != null)
			directives += replace.getHandledDirectives().size();

		final Position fp = parse.getFinalPosition();

		final Tree tree = parse.getTarget(KoopaTreeBuilder.class).getTree();
		String hash = "-";
		if (tree != null) {
			String xml = FILE_ATTR.matcher(XMLSerializer.serialize(tree)).replaceAll("$1=\"");
			hash = sha256(xml);
			if (full != null) {
				try (Writer w = new OutputStreamWriter(
						new FileOutputStream(new File(full, results.getFile().getName() + ".xml")),
						StandardCharsets.UTF_8)) {
					w.write(xml);
				}
			}
		}

		StringBuilder msgs = new StringBuilder();
		for (Tuple<Token, String> e : messages.getErrors())
			msgs.append("E@").append(at(e.getFirst())).append(' ').append(e.getSecond()).append(" | ");
		for (Tuple<Token, String> w : messages.getWarnings())
			msgs.append("W@").append(at(w.getFirst())).append(' ').append(w.getSecond()).append(" | ");

		return String.join("\t", results.getFile().getName(), //
				Boolean.toString(results.isValidInput()), //
				Integer.toString(tokens), Integer.toString(land), Integer.toString(water), //
				Integer.toString(messages.getErrorCount()), Integer.toString(messages.getWarningCount()), //
				Integer.toString(directives), //
				fp.getLinenumber() + ":" + fp.getPositionInLine(), //
				Integer.toString(results.getNumberOfLines()), //
				Integer.toString(results.getNumberOfLinesWithCode()), //
				Integer.toString(results.getNumberOfLinesWithComments()), //
				hash, //
				msgs.toString().replace('\t', ' ').replace('\n', ' ').replace('\r', ' '));
	}

	static String at(Token t) {
		if (t == null)
			return "-";
		return t.getStart().getLinenumber() + ":" + t.getStart().getPositionInLine();
	}

	static String sha256(String s) throws Exception {
		MessageDigest md = MessageDigest.getInstance("SHA-256");
		byte[] d = md.digest(s.getBytes(StandardCharsets.UTF_8));
		StringBuilder sb = new StringBuilder();
		for (byte b : d)
			sb.append(String.format("%02x", b));
		return sb.toString();
	}
}
