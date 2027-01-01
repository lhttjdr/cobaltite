//! `cobaltite`: parse COBOL to XML, query parse trees with XPath, and gather
//! parse statistics. See `cobaltite help`.

mod analyze;
mod analyze_output;
mod unit_file;
mod compile;
mod coverage;
mod coverage_java;
mod coverage_report;
mod jacoco_lines;
mod detect;
mod flow_trace;
mod index_cache;
mod java;
mod json;
mod lint;
mod mcs;
mod probe;
mod project;
mod reading;
mod refusals;
mod rules;
mod run;
mod schema;
mod sql;
mod targets;
mod terminal;
mod unit_test;
mod with_data;

use cobaltite_parser::Platforms;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use cobaltite_cli::{files, report, semantic};
use cobaltite_core::grammar::Grammars;
use cobaltite_copybooks::{DialogSystem, Precompiler};
use cobaltite_parser::{CobolParser, CodeTarget, Dialect, ParseResults, ParserConfig, SourceFormat, TabStops, Words};
use cobaltite_rules::Rules;
use cobaltite_semantics::ids;

const USAGE: &str = "\
Usage: cobaltite <command> [options] <arguments>

Commands:
  parse <source>... [-o <target>]  Parse COBOL files or folders to XML (like
                                   Java's ToXml). Without -o, a single file's
                                   XML goes to standard output.
  query <xpath> <source>...        Parse, then evaluate an XPath expression
                                   on each syntax tree.
  batch <source>...                Parse, and print statistics per file as
                                   tab separated values.
  layout <source>...               Print the offset and length of every data
                                   item. ~ marks offsets which vary with
                                   an OCCURS DEPENDING ON, ? what cannot
                                   be told, and ! what depends on rules which
                                   are only assumed.
  flow <source>...                 Print what each section and paragraph
                                   performs, goes to and falls through to.
  uses <source>...                 Print the lines where each data item is
                                   given a value, and where that is used.
  check <source>...                Report names which are not defined or
                                   ambiguous, wrong data descriptions, code
                                   which is never executed, values which are
                                   never used, items without a value, and
                                   items and constants of the wrong type or
                                   length for what is done with them;
                                   also calls between the given files with
                                   arguments which do not fit.
                                   Uncertain ones may be due to missing
                                   copybooks or unsupported syntax.
                                   With --json --for run,compile,java (or some
                                   of them) also everything which these
                                   commands refuse, without executing anything
                                   (docs/using/json.md).
  lint <source>...                 Report what check reports, and what is legal
                                   but doubtful, each with the ID of its rule
                                   (docs/using/lint.md). --rule <id>=<severity> sets
                                   one to error, warning, info or off; comments
                                   cobaltite-lint: allow ... turn rules off in
                                   the sources. --list-rules lists the rules.
  format <source>...               Lay out the sources, without changing what
                                   they say (docs/using/formatter.md). Files which
                                   cannot be parsed, or whose text the parser
                                   did not understand, are left as they are.
                                   With --project, each file is read with the
                                   settings of the project for it (dialect,
                                   format, encoding, SQL), never preprocessed.
  unknown <source>...              List the text which the parser had to skip
                                   because the grammar does not know it, and
                                   how much of the sources that is.
  dialects <source>...             List the syntax which not all dialects have,
                                   and tell how much of it each lacks.
  detect <source>...               Tell for which compiler the sources were
                                   written, for which versions, by which
                                   standard, and what tells it. A folder gets
                                   one answer. The format of each file is found
                                   out, unless one is given.
  run <source>...                  Execute the first program, which can call the
                                   others. Files are found by environment
                                   variables with the name after ASSIGN, with or
                                   without DD_ before it, or else by that name.
                                   Indexed files are kept in a format of
                                   Cobaltite's own (docs/using/indexed-files.md).
                                   ACCEPT reads the standard input. With --input
                                   all this comes from a file, and what
                                   EXEC SQL gives. The rules are
                                   those of --dialect, which can be IBM, MF, GC,
                                   ISO:1985 for the standard, or RM, HITACHI or
                                   HITACHI64, of which only some rules are known,
                                   except that characters are not EBCDIC.
                                   Whatever is not supported is reported, and
                                   nothing is executed then. Gives the
                                   RETURN-CODE.
  ir <source>...                   Print the operations which run executes.
  test [-<runner option>]... <source>...
                                   Run the test cases of the Micro Focus Unit
                                   Testing Framework in the first program: its
                                   entry points MFUT_, with MFUS_ and MFUE_.
                                   Takes -testcase:, -verbose:, -report:,
                                   -reportfile:, -outdir:, -junit-packname: and
                                   -ignore-return-code: of mfurun. Without
                                   --project it adds --dialect MF and
                                   --preprocess. With --compiled it compiles
                                   the suite, as compile does, and runs each
                                   test case as a process of its own; with
                                   --java it translates the suite to Java and
                                   runs each test case in a JVM of its own.
                                   With --json the outcome is one JSON
                                   document (docs/using/json.md).
                                   See docs/execution/mfunit.md.
  compile <source>... -o <program>
                                   Compile programs to a native program, with
                                   clang of LLVM, which is found as --clang or
                                   COBALTITE_CLANG tell, or on the PATH. It
                                   does what run does, with less: whatever is
                                   not supported yet is reported, and nothing
                                   is written then. See docs/translation/native.md.
  mcs --config <file.toml>         Exchange messages between programs which run at
                                   the same time. mcs send and mcs receive are
                                   terminals for it; mcs help tells more.
  sql <source>...                  Print the SQL which the programs put
                                   together, and the tables in it. Executes the
                                   first program as run does, once for each
                                   --input, without showing what it displays.
                                   This does not find what other inputs lead to.
                                   With -o <file.json> it also writes the SQL
                                   which was found to a file, for programs.
  coverage merge|report|dump|jacoco ...
                                   Add up, report and dump the counts of run --coverage
                                   or COBALTITE_COVERAGE: text, LCOV, JaCoCo
                                   XML, Cobertura and HTML; jacoco maps the
                                   JaCoCo report of the Java translation to
                                   the COBOL, with --record <file> also what
                                   was not executed.
                                   See docs/execution/coverage.md.
  java <source>... [-o <folder>]   Translate programs to Java which is meant to
                                   be read and maintained. Writes a class for
                                   each, and the classes which they need, such
                                   as Cobol and CobolFile;
                                   without -o, the classes go to standard
                                   output. Notes tell where to look, such as
                                   where digits can get lost. Programs with
                                   something which is not supported are
                                   reported, and not translated. There is less
                                   than for run: see
                                   docs/dialects/compatibility/README.md.
                                   Programs which call each other have to be
                                   given together.
                                   With --classes, javac compiles them to class
                                   files in <folder> too, each with an SMAP of
                                   JSR-45 which maps its lines to COBOL, for JaCoCo
                                   and debuggers.
  probe -o <folder>                Write programs which find the storage rules of
                                   a compiler: compile each with it, execute
                                   it, and keep what it displays. Some may not
                                   compile, if the compiler lacks what they use.
  probe <output>...                Make a rule file from what the programs
                                   displayed, with what is different from
                                   --dialect or --rules. Use -o <file.toml> to
                                   write it to a file.
  export -o <folder>               Write what the index of the project of
                                   --project (or of the current folder) knows
                                   as CSV files: calls.csv, call-graph.csv,
                                   external.csv, missing-copybooks.csv and
                                   copybooks.csv. It is the index of the
                                   desktop application.
  find callers <program>           Print as CSV the calls to a program, those
  find callees <program>           of a program, the shortest chain of calls
  find path <program> <program>    from one to another, the programs which
  find table <table> [<operation>] use a table in EXEC SQL, with SELECT,
  find copies <copybook>           INSERT and so on, where a copybook is
  find copybooks <program>         copied, the copybooks of a program, or the
  find unresolved                  calls whose programs are not all known, in
                                   the project of --project. OUTER/INNER is
                                   the program INNER in OUTER: all programs
                                   around it are named.
  analyze -o <folder>              Write the graph of the programs of the
                                   project of --project (or of the current
                                   folder), control flow and data flow, as JSON
                                   lines for a graph database: one file for each
                                   source in units, all in graph.ndjson,
                                   schema.sql and manifest.json. With --base
                                   <manifest> only what differs from that base.
                                   The folder is absent, empty or an earlier
                                   output of analyze; any other is refused.
                                   See docs/ai/graph-export/README.md.
  analyze --base <manifest> -o <folder> [--whole-callers] [--apply-sql]
                                   Write an upper layer: changes.json,
                                   delete.jsonl, upsert.jsonl, manifest.json
                                   and, with --apply-sql, apply.sql.
  analyze --units-plain            Write units/ as plain JSON lines, not binary.
  analyze --compress gzip          Write graph.ndjson.gz, which ArcadeDB imports
                                   with IMPORT DATABASE (the default).
  analyze --stats                  Print the lines and bytes of the graph by vertex
                                   and edge type, largest first.
  analyze --level control          All but the reaching definitions (Definitions,
                                   DEFINES_INTO, REACHES); statements, blocks, data flow
                                   otherwise, for a repository scan.
  analyze --program <name>         Write the base layer of one program only: the unit of
                                   its source file at the full level, the shared
                                   vertices it uses and its calls within the unit.
  analyze --level summary          Write only programs, copybooks, files, tables,
                                   columns, sections, paragraphs and calls, not
                                   each statement or its data flow (default: full).
  analyze --compress none          Write graph.ndjson and upsert.jsonl plain, not
                                   gzip (gzip is the default; ArcadeDB imports it).
  rules [<source>...]              Show the rules of --dialect or --rules: the
                                   value of each, how it is known, and the file
                                   it is from. With --sql oracle also the
                                   options of Pro*COBOL in force, with the file
                                   and line or the option each is from, and the
                                   EXEC ORACLE OPTION of the sources. With
                                   --project only these options, for each source.
  rules --why <key>                Where the value of a rule is from: the file,
                                   the line, the release from which on it holds,
                                   its evidence, and what it is in place of. The
                                   key is a rule, a section of rules (storage)
                                   or a directive of Micro Focus (CHECKDIV).
  help                             Show this text.

Options for layout, flow, uses, check, lint and analyze:
  -j, --jobs <n>                   Files looked at together, each on a thread
                                   of its own (default: one for each CPU). The
                                   output is the same with any number.

Options for check, lint, format, run, test, ir, sql, java, compile, export, find, analyze and rules:
  --project <folder>               Read the sources as the cobaltite.toml in the
                                   folder says, also where it has other settings
                                   for some of the files. Without one, settings
                                   are found by a look at the files. Not together
                                   with the options which tell the same.

Options for check, run, test, ir, java and compile:
  --unspecified <level>|<key>=<level>
                                   What to do where no manual settles what a
                                   program does: refuse (the default), measured
                                   or unguaranteed; for all points, or for a
                                   code, prefix, name or class. Wins over the
                                   [unspecified] of a project. Can be given
                                   more than once
                                   (docs/unspecified-behaviour.md).

Options for export and find:
  --index <file>                   Where the index is kept between runs, so that
                                   only what changed is indexed again; by
                                   default .cobaltite/index.json in the project.
  --no-cache                       Index all files, and keep nothing.

Options for all commands:
  --format <format>                Source format: FIXED (default), FREE,
                                   VARIABLE or TANDEM (HP NonStop). Also
                                   --fixed-format, --free-format,
                                   --variable-format.
  --preprocess                     Expand COPY, REPLACE and EXEC SQL INCLUDE.
                                   Copybooks of CICS, IBM MQ, Language
                                   Environment and OpenTP1 which are not found
                                   are replaced by built-in ones.
  -I, --copybook-path <folder>     Where to look for copybooks (repeatable).
  --cobcpy <folders>               The value of COBCPY, folders parted as in PATH
                                   (repeatable): Micro Focus and GnuCOBOL look
                                   in them after the copybook paths. COBCPY of
                                   the environment is not read. A line
                                   `set COBCPY=...` in cobopt or COBOPT of Micro
                                   Focus on UNIX counts in place of these, with a
                                   warning.
  --sql <precompiler>              The SQL precompiler of the sources: none (the
                                   default), oracle, db2, hirdb or openesql, as
                                   `sql` in a cobaltite.toml. Its SQLCA and the
                                   like are then built in as well. oracle:8.0.5
                                   and the like choose a version of Pro*COBOL,
                                   whose later SQL --strict reports: 1.8, 8.0.5,
                                   8.1.5 to 8.1.7, 9.0, 9.2, 10.1 to 12.2, 18 to
                                   21, 23 and 26 (the default); `pro-cobol` in a
                                   cobaltite.toml.
  --precompiler-option <option>    An option of Pro*COBOL, as on its command line:
                                   MODE=ANSI, END_OF_FETCH=100. Only with --sql
                                   oracle. Repeatable; with --project these come
                                   after its precompiler-options. CONFIG=<file>
                                   reads a configuration file of Pro*COBOL; the
                                   system one, precomp/admin/pcbcfg.cfg below
                                   ORACLE_HOME, is read before it if it is there.
                                   The command rules lists what is in force.
  --dialog-system <mode>           Whose DS-CNTRL.MF of Micro Focus to use if there is
                                   none: graphical, character, or by-names (the
                                   default), which is by the names in the program.
  --transaction <id>=<program>     The program which a transaction of CICS starts,
                                   so that it is checked what it gets
                                   (repeatable).
  -D, --define <name>[=<value>]    Define a variable for conditional compilation,
                                   i.e. >>IF and $IF (repeatable).
  --tab-length <n>                 Distance between tab stops (default 8). With
                                   --dialect MF that of SOURCETABSTOP; another
                                   one, and --tab-stops, are refused.
  --tab-stops <csv>                Tab stops, as the number of columns before
                                   each, e.g. 7,11,15 to go to columns 8, 12
                                   and 16. --tab-length applies after the last.
  --encoding <name>                Encoding of the sources, e.g. GBK, Shift_JIS
                                   or windows-1252 (default UTF-8, or what
                                   COBALTITE_ENCODING says). Alphanumeric
                                   literals have the bytes which they have
                                   there.
  --word-length <n>                Maximum length of a COBOL word for the parser
                                   (default and 0: none, as the dialect has its
                                   own, which is checked after parsing).
  --grammars <folder>              Load grammar files (Cobol.kg, ...) from the
                                   folder instead of the built-in ones.
  -r, --recursive                  Also look in subfolders of folders.

  --dialect <name>                 The compiler: IBM (Enterprise COBOL, the
                                   default), MF (Micro Focus), FUJITSU,
                                   FUJITSU64 (NetCOBOL), HITACHI, HITACHI64
                                   (COBOL2002), GC (GnuCOBOL, 64-bit) or RM
                                   (RM/COBOL). Layout and check follow its
                                   storage rules. ISO:1985 is the COBOL 85
                                   standard, with the storage of GnuCOBOL. Also,
                                   but not for layout, ILE, ACU (ACUCOBOL-GT),
                                   TANDEM (HP NonStop) and ISO.
                                   Some have versions, the latest being the
                                   default: ISO:1985, :2002, :2014, :2023,
                                   IBM:4.2 to IBM:6.4, FUJITSU:10.2 to FUJITSU:13,
                                   the products of Micro Focus, MF:COBOL-3.2 to
                                   MF:VC-12.0, and the levels of its MFLEVEL,
                                   MF:LEVEL-1 to MF:LEVEL-24.
                                   A version has the storage rules of its
                                   dialect only where its storage pages were
                                   read (MF:VC-2.1 to MF:VC-2.3-U2, MF:VC-8.0
                                   to MF:VC-12.0, IBM:6.4, FUJITSU:10.2);
                                   others need --rules, and check warns.
                                   The message for an unknown name lists them.
  --rules <names>                  Rules to use instead of those of the
                                   dialect, separated by commas: rule files
                                   (.toml), or built-in ones such as GC and
                                   GC+MF. Later ones win.
  --strict                         Warn about syntax which the dialect does not
                                   have, and names which are its reserved
                                   words, as far as known. For check these are
                                   problems.
  --json                           For check, lint, run, test and rules: the outcome as one JSON
                                   document on standard output (docs/using/json.md).
  --directives <text>              Directives of Micro Focus, as after $SET,
                                   which come before the $SET of the source and
                                   after cobol.dir of the current folder or of
                                   COBDIR (in its etc or itself, by version).
                                   Files which DIRECTIVES and USE name are read.
                                   Can be given more than once.

Options for parse:
  -o, --output <path>              Output file, or folder for many files.
  --positions                      Add position attributes (Java's
                                   koopa.xml.include_positioning).
  --invalid                        Also write XML for files which fail.

Options for query:
  --java-compat                    Evaluate like the Java implementation
                                   (Jaxen), quirks included. Default is
                                   standard XPath 1.0.
  --count                          Only print the number of matches per file.

Options for format:
  --check                          Change no file; list those which would
                                   change, and fail if there are any.
  --renumber[=STEP]                Number the lines which have numbers
                                  000010, 000020, ... (STEP is 10 by
                                  default). Lines without numbers stay
                                  without.
  --indent N                       Columns of one level of nesting of
                                  statements (default 3).
  --one-statement-per-line         Each statement on a line of its own
                                  (the default).
  --no-one-statement-per-line      Keep the statements on the lines of the
                                  source.
  --case upper|lower|keep         Reserved words in upper or lower case, or
                                  as written (default keep). User-defined
                                  names are never changed.
  --width N                        Right margin of free format, in columns
                                   (none by default).
Options for compile and test --compiled:
  --clang <file>                   The clang to use.
  --native-lib <file>              The runtime of compiled programs, which is
                                   by default next to cobaltite.
  --emit-llvm                      Only write the LLVM IR, to <program>.ll.
  --optimize <level>               For clang: 0, 1, 2, 3, s, z or fast (default 2).

Options for run, sql and lint:
  --input <file.toml>              A description of what the program gets: ACCEPT,
                                   files, parameters, date and time, what SQL
                                   gives, and what programs do which are not
                                   there. What it does not tell is an error when
                                   it is needed. See docs/using/input/README.md. Repeatable
                                   for sql, which needs at least one.
                                   For lint, where [database] connect is for
                                   lint.sql.host-length, with COBALTITE_DATABASE_USER
                                   and COBALTITE_DATABASE_PASSWORD in the environment.
  --switches <0s and 1s>           For run, compile and java: what UPSI-0 (or
                                   SWITCH-0) and those after it are at first,
                                   such as 101. Without it they are off.
  -- <arguments>                   For run: what comes after this is what the
                                   program is called with, for ACCEPT from
                                   ARGUMENT-VALUE and COMMAND-LINE.
  --mcs <address or file.toml>     For run: the message control system for the
                                   communication module (CD, RECEIVE, SEND): the
                                   address of one which runs, such as
                                   127.0.0.1:7585, or what queues, terminals and
                                   destinations there are for this run only. With
                                   --input this can be in that file, which can
                                   also have the messages. See
                                   docs/execution/communication.md.
  --started-by <names>             With --mcs: the queue with the message which
                                   the program was started for, such as
                                   ORDERS/EAST, for a CD with INITIAL.
  --started-by-terminal <name>     The same for a CD with INITIAL I-O.
  --debugging                      For run: the switch for USE FOR DEBUGGING is
                                   on, as with COB_SET_DEBUG=1 for GnuCOBOL and
                                   the run-time option DEBUG for IBM.
  --coverage[=<file>]              For run: count which statements, procedures
                                   and branches are executed, and add the counts
                                   to the file (cobaltite-coverage.json if not
                                   given), as the agent of JaCoCo does.
                                   For test: the same for each test case, in a
                                   session of its name.
                                   For compile: put the counts into the program,
                                   which COBALTITE_COVERAGE makes write them.
                                   See docs/execution/coverage.md.
  --all                            For sql: also print every SQL statement which
                                   was executed, with the values of its host
                                   variables. For detect: everything which
                                   was found.

Options for batch:
  --expected <tsv>                 Compare with expected statistics (as made
                                   by tools/golden-parser) and report
                                   differences.
  --no-hash                        Skip the XML hash column (faster).

Exit status: 0 if all files parsed, 1 if some failed (or check found certain
problems), 2 for bad usage, 3 for I/O errors.
";

struct Options {
    words: cobaltite_grammars::words::CobolWords,
    config: ParserConfig,
    /// Whether the format was given.
    has_format: bool,
    /// The tab length of --tab-length if it was given, told apart from the default.
    tab_length_given: Option<i32>,
    /// Whether --tab-stops was given.
    tab_stops_given: bool,
    grammars: Option<PathBuf>,
    recursive: bool,
    output: Option<PathBuf>,
    positions: bool,
    invalid: bool,
    java_compat: bool,
    count: bool,
    /// For format: change nothing.
    check: bool,
    /// For format: the step of --renumber, if it was given.
    renumber: Option<u32>,
    /// For format: the columns of one level of nesting of statements.
    indent: i32,
    /// For format: each statement on a line of its own.
    one_statement_per_line: bool,
    /// For format: the case of reserved words.
    case: cobaltite_cli::format::LetterCase,
    /// For format: the right margin of free format.
    width: Option<i32>,
    expected: Option<PathBuf>,
    hash: bool,
    /// The names of these rules.
    extends: Vec<String>,
    /// Of the compiler, or of the nearest one if its own are not known.
    rules: Arc<Rules>,
    /// Whether these are those of the compiler itself.
    storage_known: bool,
    /// For the syntax.
    syntax: Dialect,
    /// The directives of Micro Focus from outside the sources, which `syntax` has taken.
    directives: Arc<cobaltite_semantics::Directives>,
    strict: bool,
    sql: Option<Precompiler>,
    /// The version of Pro*COBOL of `--sql oracle:8.0.5`.
    pro_cobol: Option<String>,
    /// What --sql gave, as it was written, if it was given.
    sql_given: Option<String>,
    /// The last option which tells how to read the sources ([`READING`]).
    reading: Option<String>,
    /// Those given with --precompiler-option, after those of PREPROCESS(cobsql).
    precompiler_options: Vec<String>,
    /// How many of them are of PREPROCESS(cobsql).
    cobsql_options: usize,
    /// Without --project: those which Pro*COBOL takes by level, the lowest first, with those of its configuration
    /// files, and where each is from.
    option_sources: Vec<Vec<(String, cobaltite_rules::oracle_config::Source)>>,
    /// What they and the defaults of Pro*COBOL say.
    oracle: cobaltite_rules::oracle::OracleOptions,
    dialog_system: DialogSystem,
    transactions: HashMap<String, String>,
    /// Descriptions of what a program gets.
    inputs: Vec<PathBuf>,
    /// What UPSI-0 and those after it are at first.
    switches: Option<Vec<bool>>,
    /// What comes after `--`: for the program which is executed.
    arguments: Vec<String>,
    /// The message control system, and what the program was started for.
    mcs: Option<String>,
    started: Option<cobaltite_mcs::Started>,
    /// The switch for USE FOR DEBUGGING.
    debugging: bool,
    /// For run: where the counts of coverage go, with --coverage.
    coverage: Option<PathBuf>,
    /// For java: also compile the classes with javac, with the COBOL lines in them (SMAP of JSR-45).
    classes: bool,
    /// Print all statements, or all that was found.
    all: bool,
    /// The folder of the project whose settings are for the sources.
    project: Option<PathBuf>,
    /// For lint: those of --rule, as <id>=<severity>, and whether --list-rules was given.
    lint_rules: Vec<String>,
    list_rules: bool,
    /// For rules: the rule, the section or the directive of --why.
    why: Option<String>,
    /// For check: the commands of --for, whose refusals it tells too.
    asked: Vec<refusals::Command>,
    /// Those of --unspecified, after those of the project (docs/unspecified-behaviour.md).
    unspecified: cobaltite_rules::unspecified::Policy,
    /// The arguments of --unspecified as they were given, which a project takes for the points met while
    /// the lines are read (ParserSettings::unspecified_command).
    unspecified_arguments: Vec<String>,
    /// For export and find: where the index is kept between runs, and whether it is.
    index: Option<PathBuf>,
    no_cache: bool,
    /// For layout, flow, uses, check, lint and analyze: how many files are looked at together;
    /// `None` for one for each CPU.
    jobs: Option<usize>,
    /// For analyze: the manifest of the base layer, to write an upper layer.
    base: Option<PathBuf>,
    /// For analyze with --base: write each unit with a changed link whole (--whole-callers).
    whole_callers: bool,
    /// For analyze: write units as plain JSON lines, not binary (--units-plain).
    units_plain: bool,
    /// For analyze: compress graph.ndjson with this (--compress gzip).
    compress: Option<String>,
    /// For analyze: print the lines and bytes of the graph by vertex and edge type (--stats).
    stats: bool,
    /// For analyze: how much of the graph is written: full (the default), control or summary (--level).
    level: Option<String>,
    /// For analyze: write only the unit of this program (--program).
    program: Option<String>,
    /// For analyze with --base: also write apply.sql, the ArcadeDB script for the layer (--apply-sql).
    apply_sql: bool,
    /// For compile: clang, the runtime, and whether only the LLVM IR is written.
    clang: Option<PathBuf>,
    native_lib: Option<PathBuf>,
    emit_llvm: bool,
    /// For compile: the level of optimization of clang, as `--optimize 0` (-O0). 2 if not given.
    optimize: Option<String>,
    /// For check, lint, run and test: the output as JSON (docs/using/json.md).
    json: bool,
    args: Vec<String>,
}

/// The options which a project has settings for.
const READING: &[&str] = &[
    "--format", "--free-format", "--variable-format", "--fixed-format", "--preprocess", "-I", "--copybook-path", "--cobcpy", "--sql", "--dialog-system",
    "--transaction", "-D", "--define", "--tab-length", "-tab-length", "--tab-stops", "-tab-stops", "--encoding",
    "--word-length", "--grammars", "--dialect", "--rules", "--strict", "--directives",
];

/// `own`: the releases which the files of --rules add.
fn unknown_dialect(v: &str, own: &[String]) -> String {
    if let Some(now) = Dialect::renamed(v) {
        return format!("Unknown dialect: {v}. It is now called {now}.");
    }
    let known = cobaltite_parser::DIALECTS.iter().flat_map(|d| d.all_versions()).map(|d| d.full_name());
    let known: Vec<String> = known.chain(own.iter().cloned()).collect();
    format!("Unknown dialect: {v} (use {}).", known.join(", "))
}

/// The storage rules of `--dialect`: `v` is the name, in capitals, and `syntax` what it stands for.
fn storage_of(v: &str, syntax: &Dialect) -> Result<Option<cobaltite_semantics::Dialect>, String> {
    Ok(match v {
        "IBM" => Some(cobaltite_semantics::Dialect::Ibm),
        "MF" => Some(cobaltite_semantics::Dialect::MicroFocus),
        "FUJITSU" => Some(cobaltite_semantics::Dialect::Fujitsu),
        "FUJITSU64" => Some(cobaltite_semantics::Dialect::Fujitsu64),
        "HITACHI" => Some(cobaltite_semantics::Dialect::Hitachi),
        "HITACHI64" => Some(cobaltite_semantics::Dialect::Hitachi64),
        "GC" => Some(cobaltite_semantics::Dialect::GnuCobol),
        "ISO:1985" => Some(cobaltite_semantics::Dialect::Iso1985),
        "RM" => Some(cobaltite_semantics::Dialect::Rm),
        other if other.ends_with("64") => return Err(format!("Unknown dialect: {v}.")),
        // A version, as MF:VC-2.3-U2, has the storage rules of its dialect only where they are known to hold
        // there (cobaltite_rules::storage_checked: the pages were read); Rules::with_syntax then gives what
        // differs at that version. Any other version, and ISO after 1985, has none: --rules gives them.
        _ if !cobaltite_rules::storage_checked(&syntax.full_name()) => None,
        _ => match syntax.name {
            "IBM" => Some(cobaltite_semantics::Dialect::Ibm),
            "MF" => Some(cobaltite_semantics::Dialect::MicroFocus),
            "FUJITSU" => Some(cobaltite_semantics::Dialect::Fujitsu),
            _ => None,
        },
    })
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut o = Options {
        config: ParserConfig::default(),
        has_format: false,
        tab_length_given: None,
        tab_stops_given: false,
        grammars: None,
        recursive: false,
        output: None,
        positions: false,
        invalid: false,
        java_compat: false,
        count: false,
        check: false,
        renumber: None,
        indent: 3,
        one_statement_per_line: true,
        case: cobaltite_cli::format::LetterCase::Keep,
        width: None,
        expected: None,
        hash: true,
        extends: Vec::new(),
        rules: Rules::of(Default::default()),
        storage_known: true,
        syntax: Dialect::from_name("IBM").expect("a known dialect"),
        directives: Arc::default(),
        strict: false,
        sql: None,
        pro_cobol: None,
        sql_given: None,
        reading: None,
        precompiler_options: Vec::new(),
        cobsql_options: 0,
        option_sources: Vec::new(),
        oracle: Default::default(),
        dialog_system: DialogSystem::ByNames,
        transactions: HashMap::new(),
        inputs: Vec::new(),
        switches: None,
        arguments: Vec::new(),
        mcs: None,
        started: None,
        debugging: false,
        coverage: None,
        classes: false,
        all: false,
        project: None,
        lint_rules: Vec::new(),
        list_rules: false,
        why: None,
        asked: Vec::new(),
        unspecified: Default::default(),
        unspecified_arguments: Vec::new(),
        index: None,
        no_cache: false,
        jobs: None,
        base: None,
        whole_callers: false,
        units_plain: false,
        compress: None,
        stats: false,
        level: None,
        program: None,
        apply_sql: false,
        clang: None,
        native_lib: None,
        emit_llvm: false,
        optimize: None,
        json: false,
        words: Default::default(),
        args: Vec::new(),
    };
    let mut storage = Some(cobaltite_semantics::Dialect::default());
    let (mut rules, mut has_syntax): (Vec<String>, bool) = (Vec::new(), false);
    // --dialect as given: Dialect has the latest version where it names none.
    let mut named_dialect = String::new();
    let mut unlisted: Vec<String> = Vec::new();
    let mut directives: Vec<String> = Vec::new();
    // What --project tells as well.
    let mut reading: Option<&str> = None;
    let mut i = 0;
    let value = |i: &mut usize, name: &str| -> Result<String, String> {
        *i += 1;
        args.get(*i).cloned().ok_or_else(|| format!("Missing value for {}.", name))
    };
    while i < args.len() {
        let a = args[i].as_str();
        if READING.contains(&a) {
            reading = Some(a);
        }
        o.has_format |= a.starts_with("--") && a.ends_with("-format");
        match a {
            "--format" => {
                let v = value(&mut i, a)?;
                o.config.format = SourceFormat::from_name(&v.to_uppercase())
                    .ok_or_else(|| format!("Unknown source format: {} (use FIXED, FREE, VARIABLE or TANDEM).", v))?;
            }
            "--free-format" => o.config.format = SourceFormat::FREE,
            "--variable-format" => o.config.format = SourceFormat::VARIABLE,
            "--fixed-format" => o.config.format = SourceFormat::FIXED,
            "--preprocess" => o.config.preprocessing = true,
            "-I" | "--copybook-path" => o.config.copybook_paths.push(PathBuf::from(value(&mut i, a)?)),
            // As COBCPY would be: folders parted by the separator of PATH, an empty one the current folder.
            "--cobcpy" => o.config.cobcpy.extend(std::env::split_paths(&value(&mut i, a)?)),
            "--sql" => {
                let given = value(&mut i, a)?.to_lowercase();
                // A version of Pro*COBOL after the name: oracle:8.0.5.
                let (name, version) = match given.split_once(':') {
                    Some(("oracle", v)) => ("oracle", Some(v.to_string())),
                    Some((other, _)) => return Err(format!("Only oracle has versions: {other}.")),
                    None => (given.as_str(), None),
                };
                o.pro_cobol = version;
                o.sql_given = Some(given.clone());
                o.sql = match name {
                    "none" => None,
                    "oracle" => Some(Precompiler::Oracle),
                    "db2" => Some(Precompiler::Db2),
                    "hirdb" => Some(Precompiler::HiRdb),
                    "openesql" => Some(Precompiler::OpenEsql),
                    other => return Err(format!("Unknown SQL precompiler: {other} (use none, oracle, db2, hirdb or openesql).")),
                };
            }
            "--precompiler-option" => o.precompiler_options.push(value(&mut i, a)?),
            "--dialog-system" => {
                o.dialog_system = match value(&mut i, a)?.to_lowercase().as_str() {
                    "by-names" => DialogSystem::ByNames,
                    "graphical" => DialogSystem::Graphical,
                    "character" => DialogSystem::Character,
                    other => return Err(format!("Unknown mode of Dialog System: {other} (use by-names, graphical or character).")),
                };
            }
            "--transaction" => {
                let v = value(&mut i, a)?;
                let (id, program) = v.split_once('=').ok_or_else(|| format!("Expected <id>=<program> instead of {v}."))?;
                o.transactions.insert(id.trim().to_uppercase(), program.trim().to_uppercase());
            }
            "--tab-length" | "-tab-length" => {
                let v = value(&mut i, a)?;
                o.config.tab_length = v
                    .parse::<i32>()
                    .ok()
                    .filter(|n| *n > 0)
                    .ok_or_else(|| "Tab length must be a positive number.".to_string())?;
                o.tab_length_given = Some(o.config.tab_length);
            }
            "--tab-stops" | "-tab-stops" => {
                o.config.tab_stops = TabStops::from_csv(&value(&mut i, a)?)?;
                o.tab_stops_given = true;
            }
            "-D" | "--define" => o.config.defines.push(value(&mut i, a)?),
            "--encoding" => cobaltite_core::util::set_source_encoding(Some(&value(&mut i, a)?))?,
            "--word-length" => {
                let v = value(&mut i, a)?;
                let n: i32 = v.parse().map_err(|_| "Word length must be a number.".to_string())?;
                o.words.max_length = if n <= 0 { -1 } else { n };
            }
            "--grammars" => o.grammars = Some(PathBuf::from(value(&mut i, a)?)),
            "-r" | "--recursive" => o.recursive = true,
            "-o" | "--output" => o.output = Some(PathBuf::from(value(&mut i, a)?)),
            "--positions" => o.positions = true,
            "--invalid" => o.invalid = true,
            "--java-compat" => o.java_compat = true,
            "--count" => o.count = true,
            "--check" => o.check = true,
            "--renumber" => o.renumber = Some(10),
            "--indent" => {
                let v = value(&mut i, a)?;
                let n: i32 = v.parse().map_err(|_| format!("The indent must be a number from 0 to 40, not {}.", v))?;
                if !(0..=40).contains(&n) {
                    return Err(format!("The indent must be a number from 0 to 40, not {}.", v));
                }
                o.indent = n;
            }
            "--one-statement-per-line" => o.one_statement_per_line = true,
            "--width" => {
                let v = value(&mut i, a)?;
                let n: i32 = v.parse().map_err(|_| format!("The width must be a number from 20 to 255, not {}.", v))?;
                if !(20..=255).contains(&n) {
                    return Err(format!("The width must be a number from 20 to 255, not {}.", v));
                }
                o.width = Some(n);
            }
            "--case" => {
                let v = value(&mut i, a)?;
                o.case = match v.to_ascii_lowercase().as_str() {
                    "upper" => cobaltite_cli::format::LetterCase::Upper,
                    "lower" => cobaltite_cli::format::LetterCase::Lower,
                    "keep" => cobaltite_cli::format::LetterCase::Keep,
                    _ => return Err(format!("Unknown case: {} (use upper, lower or keep).", v)),
                };
            }
            "--no-one-statement-per-line" => o.one_statement_per_line = false,
            a if a.starts_with("--renumber=") => {
                let v = &a["--renumber=".len()..];
                let n: u32 = v.parse().map_err(|_| format!("The step of --renumber must be a number from 1 to 999999, not {}.", v))?;
                if n == 0 || n > 999_999 {
                    return Err(format!("The step of --renumber must be a number from 1 to 999999, not {}.", v));
                }
                o.renumber = Some(n);
            }
            "--expected" => o.expected = Some(PathBuf::from(value(&mut i, a)?)),
            "--dialect" => {
                let v = value(&mut i, a)?;
                let v = v.to_uppercase();
                has_syntax = true;
                named_dialect = v.clone();
                match Dialect::from_name(v.strip_suffix("64").unwrap_or(&v)) {
                    Some(syntax) => (o.syntax, storage) = (syntax, storage_of(&v, &syntax)?),
                    // A release which a file of --rules adds, or a patch which is not listed: known when all options are read.
                    None if v.contains(':') && Dialect::renamed(&v).is_none() => unlisted.push(v),
                    None => return Err(unknown_dialect(&v, &[])),
                }
            }
            "--input" => o.inputs.push(PathBuf::from(value(&mut i, a)?)),
            "--" => {
                o.arguments = args[i + 1..].to_vec();
                break;
            }
            "--switches" => {
                let switches = cobaltite_interp::description::switches(&value(&mut i, a)?);
                o.switches = Some(switches.map_err(|e| format!("{a}: {e}"))?);
            }
            "--mcs" => o.mcs = Some(value(&mut i, a)?),
            "--started-by" => {
                let names = value(&mut i, a)?;
                o.started = Some(cobaltite_mcs::Started::Queue(run::names(&names).map_err(|e| format!("{a}: {e}"))?));
            }
            "--started-by-terminal" => o.started = Some(cobaltite_mcs::Started::Terminal(value(&mut i, a)?)),
            "--debugging" => o.debugging = true,
            "--coverage" => o.coverage = Some(PathBuf::from(coverage::COVERAGE_FILE)),
            "--classes" => o.classes = true,
            c if c.starts_with("--coverage=") => o.coverage = Some(PathBuf::from(&c["--coverage=".len()..])),
            "--all" => o.all = true,
            "--rule" => o.lint_rules.push(value(&mut i, a)?),
            "--list-rules" => o.list_rules = true,
            "--why" => o.why = Some(value(&mut i, a)?),
            "--unspecified" => {
                let v = value(&mut i, a)?;
                o.unspecified.take(&v).map_err(|e| format!("--unspecified {v}: {e}"))?;
                o.unspecified_arguments.push(v);
            }
            "--json" => o.json = true,
            "--for" => o.asked = refusals::commands(&value(&mut i, a)?)?,
            "--clang" => o.clang = Some(PathBuf::from(value(&mut i, a)?)),
            "--native-lib" => o.native_lib = Some(PathBuf::from(value(&mut i, a)?)),
            "--emit-llvm" => o.emit_llvm = true,
            "--optimize" => {
                let level = value(&mut i, a)?.to_string();
                if !matches!(level.as_str(), "0" | "1" | "2" | "3" | "s" | "z" | "fast") {
                    return Err(format!("--optimize takes 0, 1, 2, 3, s, z or fast, not {level}"));
                }
                o.optimize = Some(level);
            }
            "--project" => o.project = Some(PathBuf::from(value(&mut i, a)?)),
            "--base" => o.base = Some(PathBuf::from(value(&mut i, a)?)),
            "--whole-callers" => o.whole_callers = true,
            "--units-plain" => o.units_plain = true,
            "--compress" => o.compress = Some(value(&mut i, a)?),
            "--stats" => o.stats = true,
            "--level" => o.level = Some(value(&mut i, a)?),
            "--program" => o.program = Some(value(&mut i, a)?),
            "--apply-sql" => o.apply_sql = true,
            "--index" => o.index = Some(PathBuf::from(value(&mut i, a)?)),
            "--no-cache" => o.no_cache = true,
            "-j" | "--jobs" => {
                let v = value(&mut i, a)?;
                o.jobs = Some(v.parse().ok().filter(|&n: &usize| n > 0).ok_or_else(|| format!("--jobs takes a number of files, at least 1: {v}"))?);
            }
            "--rules" => rules.extend(value(&mut i, a)?.split(',').map(|r| r.trim().to_string())),
            "--strict" => o.strict = true,
            "--directives" => directives.push(value(&mut i, a)?),
            "--no-hash" => o.hash = false,
            _ if a.starts_with('-') && a.len() > 1 => return Err(format!("Unknown option: {}", a)),
            _ => o.args.push(a.to_string()),
        }
        i += 1;
    }
    if let Some(a) = reading.filter(|_| o.project.is_some()) {
        // Where the project has it, when the name of the option does not tell.
        let setting = match a {
            "--grammars" => ": the grammar folder of a project is `grammars` in its [parser]",
            "--word-length" => ": the word length of a project is `word-length` in its [parser]",
            _ => "",
        };
        return Err(format!("{a} cannot be used together with --project, which tells how to read the sources{setting}."));
    }
    o.reading = reading.map(str::to_string);
    let given = match rules.is_empty() {
        true => None,
        false => Some(Rules::load(&rules, Path::new("")).map_err(|e| e.to_string())?),
    };
    // The name of the release as a rule file has it.
    let mut own_release = None;
    for v in &unlisted {
        let built_in = Rules::default();
        let known = given.as_ref().unwrap_or(&built_in);
        let named = known.named_release(v).ok_or_else(|| unknown_dialect(v, &known.own_releases()))?;
        if *v == named_dialect {
            o.syntax = Dialect::from_name(&named.syntax).ok_or_else(|| unknown_dialect(v, &[]))?;
            storage = storage_of(&named.syntax, &o.syntax)?;
            own_release = named.own.map(|_| v.clone());
            if let Some(text) = named.warning {
                reading::tell_setting(ids::DIALECT_PATCH, &text);
            }
        }
    }
    o.storage_known = storage.is_some();
    o.rules = Rules::of(storage.unwrap_or(match o.syntax.name {
        // The nearest: these have COMP-X and the like. A version of Micro Focus or Fujitsu whose storage pages
        // were not read (cobaltite_rules::storage_checked) has the built-in rules of its dialect for check, which
        // warns (unchecked_storage), as layout and run refuse it.
        "ACU" | "MF" => cobaltite_semantics::Dialect::MicroFocus,
        "FUJITSU" => cobaltite_semantics::Dialect::Fujitsu,
        _ => cobaltite_semantics::Dialect::Ibm,
    }));
    if !o.storage_known {
        Arc::make_mut(&mut o.rules).stands_in_for = Some(o.syntax.name.to_string());
    }
    o.extends = vec![o.rules.name.clone()];
    if let Some(all) = given {
        if let Some(s) = all.syntax.as_ref().filter(|_| !has_syntax) {
            o.syntax = Dialect::from_name(s).ok_or_else(|| format!("{}: unknown syntax {s}", all.name))?;
            own_release = all.own_release.as_ref().and_then(|_| all.full_release());
            if let Some(text) = all.syntax_warning() {
                reading::tell_setting(ids::DIALECT_PATCH, &text);
            }
        }
        o.rules = Arc::new(all);
        o.extends = rules;
        o.storage_known = true;
    }
    // Pro*COBOL: the version of --sql oracle:8.0.5, the latest without one (crate::pro_cobol).
    let pro_cobol = (o.sql == Some(Precompiler::Oracle)).then(|| o.pro_cobol.as_deref().unwrap_or(cobaltite_grammars::pro_cobol::LATEST));
    // Where the files of directives are depends on the version, and none is not the latest there, as in a project.
    let rules_of_files = o.rules.with_syntax(&named_dialect);
    // The version of --dialect, as MF:LEVEL-12, counts for the options in the source and the functions, and first of all for the words,
    // which can differ by release.
    o.rules = o.rules.with_syntax(&own_release.unwrap_or_else(|| o.syntax.full_name()));
    o.syntax = o.syntax.with_rules(&o.rules)?.with_pro_cobol(pro_cobol)?.with_open_esql(o.sql == Some(Precompiler::OpenEsql)).with_db2(o.sql == Some(Precompiler::Db2));
    if o.syntax.name == "MF" && o.project.is_none() {
        let current = std::env::current_dir().map_err(|e| e.to_string())?;
        let cobdir = std::env::var_os("COBDIR").map(PathBuf::from);
        o.directives = Arc::new(directives_of_inputs(&o, |compiled| cobaltite_semantics::Directives::gather_for(&current, cobdir.as_deref(), &rules_of_files, compiled, &directives))?);
        o.syntax = o.syntax.with_outside(&o.directives)?;
        if let Some(text) = o.syntax.cobcpy_instead(&o.config.cobcpy, "--cobcpy") {
            reading::tell_setting(ids::DIALECT_COBCPY, &text);
        }
        // SOURCEFORMAT of these is the format of the sources (HRCDRHCDIR63); --format, which Micro
        // Focus does not have, may not say another.
        if let Some(format) = o.syntax.source_format() {
            if o.has_format && format != o.config.format {
                return Err(format!(
                    "--format {} and SOURCEFORMAT\"{}\" of the directives from outside the source disagree.",
                    o.config.format.name(),
                    format.name()
                ));
            }
            o.config.format = format;
            o.has_format = true;
        }
        // PREPROCESS(cobsql) makes the precompiler of Oracle, Pro*COBOL, run (qfm1742952511753), which has to
        // be known before the sources are parsed, with the options which it passes to Pro*COBOL.
        if let Some(cobsql) = cobsql_of_inputs(&o)? {
            if let Some(given) = o.sql_given.as_deref().filter(|_| o.sql != Some(Precompiler::Oracle)) {
                return Err(format!("--sql {given} and PREPROCESS(cobsql), with which the precompiler of Oracle, Pro*COBOL, runs (qfm1742952511753), disagree."));
            }
            if let Some(why) = cobaltite_rules::cobsql::named_twice(&cobsql.precompiler_options, &[o.precompiler_options.as_slice()]) {
                return Err(format!("{why}: --precompiler-option and PREPROCESS(cobsql)."));
            }
            o.sql = Some(Precompiler::Oracle);
            // No option is in both, so their order does not count.
            o.cobsql_options = cobsql.precompiler_options.len();
            o.precompiler_options.splice(0..0, cobsql.precompiler_options);
            o.syntax = o.syntax.with_pro_cobol(Some(o.pro_cobol.as_deref().unwrap_or(cobaltite_grammars::pro_cobol::LATEST)))?;
        }
    } else if !directives.is_empty() {
        return Err("--directives is only for Micro Focus.".into());
    }
    // With --project neither --dialect nor --tab-length nor --tab-stops can be given (READING): the
    // project tells them, and refuses its own `tab-length` and `tab-stops` with the dialect mf
    // (cobaltite_project::Project::settings_for), with its SOURCETABSTOP, which is not gathered here.
    if o.project.is_none() {
        if let Some(problem) = micro_focus_tabs_problem(o.syntax, o.tab_length_given, o.tab_stops_given) {
            return Err(problem);
        }
    }
    if o.project.is_none() {
        if o.sql != Some(Precompiler::Oracle) && !o.precompiler_options.is_empty() {
            return Err("--precompiler-option is only for --sql oracle.".into());
        }
        // With those of the configuration files of Pro*COBOL below them (cobaltite_rules::oracle_config).
        let levels = match o.syntax.pro_cobol.and_then(cobaltite_rules::oracle::release_of).filter(|_| o.sql == Some(Precompiler::Oracle)) {
            Some(release) => {
                let current = std::env::current_dir().map_err(|e| e.to_string())?;
                // The unit tests do not depend on an Oracle of the machine; tests/input.rs has that.
                let oracle_home = std::env::var_os("ORACLE_HOME").filter(|_| !cfg!(test)).map(PathBuf::from);
                let encoding = cobaltite_core::util::source_encoding();
                use cobaltite_rules::oracle_config::{with_sources, Source};
                let source = |i: usize| if i < o.cobsql_options { Source::Cobsql } else { Source::CommandLine };
                let given = o.precompiler_options.iter().enumerate().map(|(i, option)| (option.clone(), source(i))).collect();
                o.option_sources = with_sources(vec![given], release, &current, oracle_home.as_deref(), encoding.as_deref())?;
                o.option_sources.iter().map(|level| level.iter().map(|(option, _)| option.clone()).collect()).collect()
            }
            None => vec![o.precompiler_options.clone()],
        };
        let levels: Vec<&[String]> = levels.iter().map(Vec::as_slice).collect();
        o.oracle = cobaltite_rules::oracle::OracleOptions::of(&levels)?;
        // SQLCHECK and COMMON_PARSER count for strict mode too (crate::pro_cobol::Options).
        o.syntax = o.syntax.with_pro_cobol_options(&levels)?;
        // The release counts for what runs too, as in a project (cobaltite_backend::session::oracle):
        // the options it does not have, and CWH_SQL99, which only 11.2 and later have.
        if let Some((version, release)) = o.syntax.pro_cobol.and_then(|v| Some((v, cobaltite_rules::oracle::release_of(v)?))) {
            o.oracle = o.oracle.for_release(&levels, release)?.of_version(version);
        }
        // DEFINE= of Pro*COBOL defines a symbol of its conditional precompilation (14-14).
        o.config.symbols.extend(cobaltite_rules::oracle::define_symbols(&levels));
        // INCLUDE= of Pro*COBOL gives folders for EXEC SQL INCLUDE only (19c, 14.7.24, GUID-FEDE115B).
        let include = cobaltite_rules::oracle::include_folders(&levels);
        o.config.sql_include_folders = include.into_iter().map(|l| l.into_iter().map(PathBuf::from).collect()).collect();
    }
    // FORMAT=VARIABLE of Pro*COBOL is the format VARIABLE where no other is given (26, GUID-B054DAC4);
    // another one, and FORMAT=ANSI with another one than FIXED, refuse the lines when they are executed
    // (cobaltite_rules::oracle::input_line_problem).
    if o.project.is_none() && o.syntax.pro_cobol.is_some() && o.syntax.pro_cobol_options.input.variable && !o.has_format {
        o.config.format = SourceFormat::VARIABLE;
        o.has_format = true;
    }
    // The policy for behaviour no manual settles goes with the rules to every place which asks
    // (cobaltite_rules::unspecified); with --project the rules of each file have that of the project.
    o.rules = with_unspecified(o.rules.clone(), &o);
    // And to the points met while the lines are read (Dialect::with_unspecified); with --project the
    // session gives each file that of the project and of --unspecified (ParserSettings::unspecified_command).
    o.syntax = o.syntax.with_unspecified(&o.rules.unspecified);
    Ok(o)
}

/// The rules with --unspecified, which wins over the policy of the project which they carry
/// (cobaltite_project::rules_of).
pub(crate) fn with_unspecified(mut rules: Arc<Rules>, o: &Options) -> Arc<Rules> {
    if o.unspecified != Default::default() {
        Arc::make_mut(&mut rules).unspecified.merge(&o.unspecified);
    }
    rules
}

/// What a command reads the sources for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Purpose {
    /// To show them as they are written, as `parse`, `query` and `format`: debugging lines are comments.
    Text,
    /// To tell something of the programs, see [`ParserConfig::debugging_mode`].
    Analysis,
    /// For programs which are to be executed, see [`ParserConfig::executing`].
    Execution,
}

fn make_parser(o: &Options, keep_tokens: bool) -> Result<CobolParser, String> {
    parser_for(o, keep_tokens, Purpose::Text, CodeTarget::Native)
}

fn analysing_parser(o: &Options) -> Result<CobolParser, String> {
    parser_for(o, false, Purpose::Analysis, CodeTarget::Native)
}

/// For programs which are to be executed, or compiled to `target`, see [`ParserConfig::executing`]
/// and [`ParserConfig::target`].
fn executing_parser(o: &Options, target: CodeTarget) -> Result<CobolParser, String> {
    parser_for(o, false, Purpose::Execution, target)
}

fn parser_for(o: &Options, keep_tokens: bool, purpose: Purpose, target: CodeTarget) -> Result<CobolParser, String> {
    let grammars = grammars_for(o)?;
    CobolParser::with_grammars(config_for(o, keep_tokens, purpose, target), grammars).map_err(|e| e.to_string())
}

/// Why --tab-length or --tab-stops cannot be taken: Micro Focus has no tab length of a project,
/// only SOURCETABSTOP, from outside the source (cobol.dir, cobopt and COBOPT, --directives) or
/// "8", the default of the command line (HRCDRHCDIRCE). A tab is read by it for every command,
/// so a --tab-length which differs from it, and any --tab-stops, would have no effect, and are
/// refused rather than ignored. One which is the same, such as 8 where no SOURCETABSTOP is given, is taken.
fn micro_focus_tabs_problem(syntax: Dialect, tab_length: Option<i32>, tab_stops: bool) -> Option<String> {
    if syntax.name != "MF" {
        return None;
    }
    let (every, stops) = match syntax.characters().tabs {
        cobaltite_cobol::sources::Tabs::Stops(n) => (i32::try_from(n).unwrap_or(i32::MAX), format!("every {n} columns")),
        cobaltite_cobol::sources::Tabs::OneColumn => (1, "none, with NO-SOURCETABSTOP".to_string()),
        cobaltite_cobol::sources::Tabs::AsTheProject | cobaltite_cobol::sources::Tabs::PaddedAsTheProject => return None,
    };
    let given = match (tab_length.filter(|n| *n != every), tab_stops) {
        (None, false) => return None,
        (Some(n), false) => format!("--tab-length {n}"),
        (None, true) => "--tab-stops".to_string(),
        (Some(n), true) => format!("--tab-length {n} and --tab-stops"),
    };
    Some(format!(
        "{given}: the tab stops of Micro Focus are those of SOURCETABSTOP (HRCDRHCDIRCE), here {stops}; \
         give SOURCETABSTOP\"n\" with --directives, in cobol.dir or in COBOPT instead."
    ))
}

/// The configuration of a parser of `o`, with the options of the command.
fn config_for(o: &Options, keep_tokens: bool, purpose: Purpose, target: CodeTarget) -> ParserConfig {
    let mut config = o.config.clone();
    config.executing = purpose == Purpose::Execution;
    config.debugging_mode = purpose != Purpose::Text;
    // `check` and `lint`, which tell the refusals of a program too, ask for it themselves.
    config.platforms = if purpose == Purpose::Execution { Platforms::One } else { Platforms::All };
    config.target = target;
    config.keep_tokens = keep_tokens;
    config.strict = o.strict.then_some(o.syntax);
    config.dialect = Some(o.syntax);
    if config.preprocessing {
        // After those which were given, so these win.
        config.copybook_paths.extend(cobaltite_copybooks::folders(o.sql, o.dialog_system));
    }
    config
}

/// The grammars of `o`, which every parser of a scan can share.
fn grammars_for(o: &Options) -> Result<Arc<Grammars>, String> {
    let sources = match &o.grammars {
        None => cobaltite_grammars::GrammarSources::default(),
        Some(dir) => cobaltite_grammars::GrammarSources::from_dir(dir).map_err(|e| e.to_string())?,
    };
    let (grammars, _) =
        cobaltite_grammars::build_grammars_from(&sources, o.words.clone()).map_err(|e| e.to_string())?;
    Ok(Arc::new(grammars))
}

fn parser_with(o: &Options, config: ParserConfig) -> Result<CobolParser, String> {
    CobolParser::with_grammars(config, grammars_for(o)?).map_err(|e| e.to_string())
}

fn inputs(o: &Options, skip: usize) -> Result<Vec<PathBuf>, ExitCode> {
    let given: Vec<PathBuf> = o.args.iter().skip(skip).map(PathBuf::from).collect();
    if given.is_empty() {
        eprintln!("No source files given.\n\n{}", USAGE);
        return Err(ExitCode::from(2));
    }
    for g in &given {
        if !g.exists() {
            eprintln!("No such file or folder: {}", g.display());
            return Err(ExitCode::from(3));
        }
    }
    files::expand(&given, o.recursive).map_err(|e| {
        eprintln!("{}", e);
        ExitCode::from(3)
    })
}

/// The directives from outside the sources given. They are taken once for all of them, but `directives.mf` has them by the name
/// of the source (chw1776857187575), so where that gives the sources different ones, that is an error.
fn directives_of_inputs(
    o: &Options,
    gather: impl Fn(cobaltite_rules::directives::Compiled) -> Result<cobaltite_semantics::Directives, String>,
) -> Result<cobaltite_semantics::Directives, String> {
    use cobaltite_rules::directives::Compiled;
    let given: Vec<PathBuf> = o.args.iter().map(PathBuf::from).filter(|p| p.exists()).collect();
    let files = files::expand(&given, o.recursive).unwrap_or_default();
    let Some(first) = files.first() else { return gather(Compiled::Nothing) };
    let found = gather(Compiled::Source(first))?;
    let current = std::env::current_dir().map_err(|e| e.to_string())?;
    if !cobaltite_rules::directives::has_common_directives_around(&current, Some(&found)) {
        return Ok(found);
    }
    for other in &files[1..] {
        if gather(Compiled::Source(other))? != found {
            return Err(format!(
                "directives.mf gives {} other directives than {}: they are taken once for all the sources given, so give them separately or in a project.",
                other.display(),
                first.display()
            ));
        }
    }
    Ok(found)
}

/// PREPROCESS(cobsql) in the directives from outside the sources and at the start of the sources given
/// (cobaltite_rules::cobsql::leading_sets). The precompiler is chosen once for all of them, so they all have
/// to have it, with the same options for Pro*COBOL, or none does. Folders are looked into as the commands do. The
/// files of --input are descriptions of the input, not sources.
fn cobsql_of_inputs(o: &Options) -> Result<Option<cobaltite_rules::cobsql::Cobsql>, String> {
    use cobaltite_rules::cobsql::{of_source, Layout};
    use std::io::Read;
    let layout = if o.config.format == SourceFormat::FREE {
        Layout::Free
    } else if o.config.format == SourceFormat::VARIABLE {
        Layout::Variable
    } else {
        Layout::Fixed
    };
    let given: Vec<PathBuf> = o.args.iter().map(PathBuf::from).filter(|p| p.exists()).collect();
    let files = files::expand(&given, o.recursive).unwrap_or_default();
    let outside = &o.directives.outside;
    if files.is_empty() {
        return of_source(outside, b"", layout);
    }
    let mut found = Vec::new();
    for file in &files {
        // The directives are at the start; 64 KiB of it are more than enough.
        let mut head = Vec::new();
        let _ = std::fs::File::open(file).and_then(|f| f.take(64 * 1024).read_to_end(&mut head));
        found.push((file, of_source(outside, &head, layout).map_err(|why| format!("{}: {why}", file.display()))?));
    }
    let (with, without): (Vec<_>, Vec<_>) = found.into_iter().partition(|(_, c)| c.is_some());
    let Some((first, cobsql)) = with.first() else { return Ok(None) };
    if let Some((other, _)) = without.first() {
        return Err(format!(
            "PREPROCESS(cobsql) is in {} but not in {}: the precompiler is chosen once for all the sources given, so give them separately or in a project.",
            first.display(),
            other.display()
        ));
    }
    let options = |c: &Option<cobaltite_rules::cobsql::Cobsql>| c.as_ref().map(|c| c.precompiler_options.clone());
    if let Some((other, _)) = with.iter().find(|(_, c)| options(c) != options(cobsql)) {
        return Err(format!(
            "PREPROCESS(cobsql) passes other options to Pro*COBOL in {} than in {}: they are taken once for all the sources given, so give them separately or in a project.",
            other.display(),
            first.display()
        ));
    }
    Ok(cobsql.clone())
}

/// The line endings of a file parsed by parse, query and batch, which USR001 (Micro Focus) or USR002 decides (T0411,
/// T0429), told on standard error as check tells them; `false` if refused, when nothing else of the file is told
/// (neither its messages nor its tree, its hits or its row). Read under GC, it gets the warning at a lone CR.
fn line_endings_taken(o: &Options, file: &Path, results: &ParseResults) -> bool {
    let terminal = results.tree.as_ref().is_some_and(|t| cobaltite_semantics::names_terminal_format(t, &o.directives));
    let found = cobaltite_ir::line_endings::line_endings(&results.source_bytes, &o.rules, terminal);
    let place = |p: &cobaltite_ir::Position| format!("{}:{}:{}", p.file.as_deref().map_or_else(|| file.display().to_string(), run::from_here), p.line, p.column);
    for e in &found.refused {
        eprintln!("{}: {}", place(&e.position), e.text);
    }
    if !found.refused.is_empty() {
        return false;
    }
    // Internal error, not a branch: these commands take neither --unspecified nor a project (both refused in main), and
    // no rule file sets the policy, so USR001 and USR002 have their default level, refuse, and none is accepted here.
    assert!(found.accepted.is_empty(), "internal error: a point of the line endings was accepted without a policy which accepts it");
    // GC reads such a file as GnuCOBOL 3.2 does: the warning at a lone CR with text after it.
    for w in &found.warnings {
        eprintln!("{}: warning: {}", place(&w.position), w.text);
    }
    true
}

fn report_messages(file: &Path, results: &ParseResults) {
    eprint!("{}", messages(file, results));
}

/// The errors, warnings and problems of preprocessing of a file, a line for each.
fn messages(file: &Path, results: &ParseResults) -> String {
    let file = file.display();
    let errors = results.errors.iter().map(|e| format!("{file}: error: {e}
"));
    let warnings = results.warnings.iter().map(|w| format!("{file}: warning: {w}
"));
    errors.chain(warnings).chain(results.preprocessing_problems.iter().map(|p| format!("{file}: preprocessing: {p}
"))).collect()
}

/// The messages of the parser for --json. Those of --strict which check counts are errors.
fn json_messages(paths: &json::Paths, file: &Path, results: &ParseResults, strict: &[(cobaltite_core::data::TokenRef, String)]) -> Vec<serde_json::Value> {
    let at = |m: &cobaltite_parser::Message| m.token.as_ref().map_or_else(|| paths.file(file), |t| paths.token(file, t));
    let text = cobaltite_parser::Message::full_text;
    let counted = |m: &cobaltite_parser::Message| {
        m.token.as_ref().is_some_and(|t| strict.iter().any(|(s, text)| std::rc::Rc::ptr_eq(s, t) && *text == m.text))
    };
    let errors = results.errors.iter().map(|m| match cobaltite_parser::bad_bytes::is_message(&m.text) {
        true => json::diagnostic("error", "encoding", ids::ENCODING_BYTES, &text(m), at(m)),
        false => json::diagnostic("error", "syntax", ids::SYNTAX_ERROR, &text(m), at(m)),
    });
    let warnings = results.warnings.iter().map(|m| match counted(m) {
        _ if cobaltite_parser::bad_bytes::is_message(&m.text) => json::diagnostic("warning", "encoding", ids::ENCODING_BYTES, &text(m), at(m)),
        true => json::diagnostic("error", "dialect", ids::DIALECT_STRICT, &text(m), at(m)),
        false => json::diagnostic("warning", "syntax", ids::SYNTAX_WARNING, &text(m), at(m)),
    });
    let preprocessing = results.preprocessing_problems.iter().map(|p| json::diagnostic("warning", "preprocessing", ids::PREPROCESSING, p, paths.file(file)));
    errors.chain(warnings).chain(preprocessing).collect()
}

/// Parsing recurses deeply, such as for a long chain of ELSE IF, and the stack of the first
/// thread is small on Windows.
const STACK_SIZE: usize = 64 * 1024 * 1024;

fn main() -> ExitCode {
    let thread = std::thread::Builder::new().stack_size(STACK_SIZE).spawn(start);
    match thread.map(|t| t.join()) {
        Ok(Ok(code)) => match run::ended() {
            Some(number) => std::process::exit(number),
            None => code,
        },
        // It was told on the way.
        Ok(Err(_)) => ExitCode::from(101),
        Err(e) => {
            eprintln!("The program could not start: {e}");
            ExitCode::from(3)
        }
    }
}

fn start() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first() else {
        eprint!("{}", USAGE);
        return ExitCode::from(2);
    };
    if matches!(command.as_str(), "help" | "-h" | "--help") {
        print!("{}", USAGE);
        return ExitCode::SUCCESS;
    }
    // COBALTITE_ENCODING with a label which is no encoding is refused as --encoding is, never read as UTF-8.
    if let Err(e) = cobaltite_core::util::environment_encoding() {
        eprintln!("{e}");
        return ExitCode::from(2);
    }
    if command == "mcs" {
        return mcs::cmd_mcs(&args[1..]);
    }
    if command == "test" {
        return unit_test::cmd_test(&args[1..]);
    }
    if command == "coverage" {
        return coverage_report::cmd_coverage(&args[1..]);
    }
    let o = match parse_args(&args[1..]) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{}\n\n{}", e, USAGE);
            return ExitCode::from(2);
        }
    };
    if o.project.is_some() && !matches!(command.as_str(), "check" | "lint" | "format" | "run" | "ir" | "sql" | "java" | "compile" | "export" | "find" | "analyze" | "rules") {
        eprintln!("--project is only for check, lint, format, run, test, ir, sql, java, compile, export, find, analyze and rules.");
        return ExitCode::from(2);
    }
    if (!o.lint_rules.is_empty() || o.list_rules) && command != "lint" {
        eprintln!("--rule and --list-rules are only for lint.");
        return ExitCode::from(2);
    }
    if o.unspecified != Default::default() && !matches!(command.as_str(), "check" | "run" | "test" | "ir" | "java" | "compile") {
        eprintln!("--unspecified is only for check, run, test, ir, java and compile.");
        return ExitCode::from(2);
    }
    if o.why.is_some() && command != "rules" {
        eprintln!("--why is only for rules.");
        return ExitCode::from(json::exit::USAGE);
    }
    if o.json && !matches!(command.as_str(), "check" | "lint" | "run" | "rules") {
        eprintln!("--json is only for check, lint, run, test and rules.");
        return ExitCode::from(json::exit::USAGE);
    }
    if !o.asked.is_empty() && !(command == "check" && o.json) {
        eprintln!("--for is only for check --json.");
        return ExitCode::from(json::exit::USAGE);
    }
    // These read a project, also without --project, and would leave out what else is given without a word.
    if matches!(command.as_str(), "export" | "find" | "analyze") {
        if let Some(a) = &o.reading {
            eprintln!("{a} is not for {command}, which reads the sources as the cobaltite.toml of the project tells: give it there, and the folder with --project (the current one by default).");
            return ExitCode::from(2);
        }
        if let Some(source) = o.args.first().filter(|_| command != "find") {
            eprintln!("{command} takes no sources, but the folder of a project with --project (the current one by default): {source}.");
            return ExitCode::from(2);
        }
    }
    if (o.index.is_some() || o.no_cache) && !matches!(command.as_str(), "export" | "find") {
        eprintln!("--index and --no-cache are only for export and find.");
        return ExitCode::from(2);
    }
    match command.as_str() {
        "parse" => cmd_parse(&o),
        "query" => cmd_query(&o),
        "batch" => cmd_batch(&o),
        "layout" => cmd_semantic(&o, Show::Layout),
        "flow" => cmd_semantic(&o, Show::Flow),
        "uses" => cmd_semantic(&o, Show::Uses),
        "check" => cmd_semantic(&o, Show::Problems),
        "lint" if o.list_rules => {
            print!("{}", lint::rules());
            ExitCode::SUCCESS
        }
        "lint" => cmd_semantic(&o, Show::Lint),
        "format" => cmd_format(&o),
        "unknown" => cmd_unknown(&o),
        "dialects" => cmd_dialects(&o),
        "detect" => detect::cmd_detect(&o),
        "run" => run::cmd_run(&o),
        "ir" => run::cmd_ir(&o),
        "sql" => sql::cmd_sql(&o),
        "java" => java::cmd_java(&o),
        "compile" => compile::cmd_compile(&o),
        "probe" => probe::cmd_probe(&o),
        "rules" => rules::cmd_rules(&o),
        "export" => project::cmd_export(&o),
        "analyze" => analyze::cmd_analyze(&o),
        "find" => project::cmd_find(&o),
        _ => {
            eprintln!("Unknown command: {}\n\n{}", command, USAGE);
            ExitCode::from(2)
        }
    }
}

/// `ToXml`: the target of a file is `<target>.xml` (replacing any
/// extension), or `<folder>/<name>.xml` when the target is a folder.
fn xml_target(source: &Path, target: &Path, into_folder: bool) -> PathBuf {
    let base = if into_folder { target.join(source.file_name().unwrap_or_default()) } else { target.to_path_buf() };
    base.with_extension("xml")
}

fn cmd_parse(o: &Options) -> ExitCode {
    let files = match inputs(o, 0) {
        Ok(f) => f,
        Err(code) => return code,
    };
    let parser = match make_parser(o, false) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::from(2);
        }
    };
    let many = files.len() > 1 || o.args.iter().any(|a| Path::new(a).is_dir());
    let into_folder = many || o.output.as_ref().map(|t| t.is_dir()).unwrap_or(false);
    if many && o.output.is_none() {
        eprintln!("Use -o <folder> when parsing more than one file.");
        return ExitCode::from(2);
    }

    if let Some(target) = &o.output {
        if let Err(e) = targets::checked(
            &files.iter().map(|f| (xml_target(f, target, into_folder), targets::Made::Shape("<?xml version='1.0' encoding='UTF-8'?>\n<koopa>".into(), ""))).collect::<Vec<_>>(),
            &files,
        ) {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    }

    let mut failed = 0;
    for file in &files {
        let results = match parser.parse_file(file) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: {}", file.display(), e);
                return ExitCode::from(3);
            }
        };
        if !line_endings_taken(o, file, &results) {
            failed += 1;
            continue;
        }
        report_messages(file, &results);
        if !results.valid {
            eprintln!("Could not parse {}", file.display());
            failed += 1;
            if !o.invalid {
                continue;
            }
        }
        let xml = results.to_xml(o.positions);
        match &o.output {
            None => {
                if std::io::stdout().write_all(xml.as_bytes()).is_err() {
                    return ExitCode::from(3);
                }
            }
            Some(target) => {
                let target = xml_target(file, target, into_folder);
                if let Some(parent) = target.parent().filter(|p| !p.as_os_str().is_empty()) {
                    if let Err(e) = std::fs::create_dir_all(parent) {
                        eprintln!("{}: {}", parent.display(), e);
                        return ExitCode::from(3);
                    }
                }
                if let Err(e) = targets::write(&target, xml.as_bytes()) {
                    eprintln!("{}: {}", target.display(), e);
                    return ExitCode::from(3);
                }
                if many {
                    eprintln!("{} -> {}", file.display(), target.display());
                }
            }
        }
    }
    if failed > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn cmd_query(o: &Options) -> ExitCode {
    let Some(expr) = o.args.first() else {
        eprintln!("No XPath expression given.\n\n{}", USAGE);
        return ExitCode::from(2);
    };
    let mode = if o.java_compat { cobaltite_xpath::Mode::Java } else { cobaltite_xpath::Mode::Standard };
    let xpath = match cobaltite_xpath::compile_with(expr, mode) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::from(2);
        }
    };
    let files = match inputs(o, 1) {
        Ok(f) => f,
        Err(code) => return code,
    };
    let parser = match make_parser(o, false) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::from(2);
        }
    };

    let mut failed = 0;
    let mut out = std::io::stdout().lock();
    for file in &files {
        let results = match parser.parse_file(file) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: {}", file.display(), e);
                return ExitCode::from(3);
            }
        };
        if !line_endings_taken(o, file, &results) {
            failed += 1;
            continue;
        }
        if !results.valid {
            report_messages(file, &results);
            eprintln!("Could not parse {}", file.display());
            failed += 1;
            continue;
        }
        let Some(tree) = &results.tree else { continue };
        let value = match xpath.evaluate(tree) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{}: {}", file.display(), e);
                failed += 1;
                continue;
            }
        };
        let name = file.display();
        let written = match &value {
            cobaltite_xpath::Value::NodeSet(nodes) if o.count => writeln!(out, "{}\t{}", name, nodes.len()),
            cobaltite_xpath::Value::NodeSet(nodes) => {
                let mut r = Ok(());
                for n in nodes {
                    let line = n.owner_tree().line();
                    let what = match n {
                        cobaltite_xpath::Node::Tree(t) => match t.name() {
                            Some(e) => e.to_string(),
                            None if n.kind() == cobaltite_xpath::NodeKind::Comment => "#comment".to_string(),
                            None => "#text".to_string(),
                        },
                        cobaltite_xpath::Node::Attribute(a) => format!("@{}", a.name()),
                    };
                    let text = match n {
                        cobaltite_xpath::Node::Attribute(a) => a.value().to_string(),
                        cobaltite_xpath::Node::Tree(t) => one_line(&t.all_text()),
                    };
                    r = r.and(writeln!(out, "{}:{}\t{}\t{}", name, line, what, text));
                }
                r
            }
            other => writeln!(out, "{}\t{}", name, other.to_xpath_string_with(mode).unwrap_or_else(|| "null".into())),
        };
        if written.is_err() {
            return ExitCode::from(3);
        }
    }
    if failed > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// What to show of the semantic model.
#[derive(Clone, Copy, PartialEq)]
enum Show {
    Layout,
    Flow,
    Uses,
    Problems,
    Lint,
}

/// Why the rules of `--dialect` are not there, and what gives them: a dialect without storage rules of its own,
/// as ISO:2002, ILE or ACU, takes those of --rules; none are made up for it.
fn storage_unknown(o: &Options) -> String {
    cobaltite_rules::storage_unknown(&o.syntax.full_title(), &o.syntax.full_name(), "--rules")
}

/// Why the storage rules of `--dialect` are not known at its version, where it is a version of a dialect with built-in
/// ones (MF:LEVEL-12, IBM:6.2): check warns and goes on with those (T0415). None for other dialects, which have no versions
/// of storage rules to check, and with --rules.
fn unchecked_storage(o: &Options) -> Option<String> {
    let versioned = o.syntax.version.is_some() && matches!(o.syntax.name, "MF" | "IBM" | "FUJITSU");
    (o.project.is_none() && !o.storage_known && versioned).then(|| storage_unknown(o))
}

fn cmd_semantic(o: &Options, show: Show) -> ExitCode {
    if show == Show::Layout && o.project.is_none() && !o.storage_known {
        eprintln!("{}", storage_unknown(o));
        return ExitCode::from(2);
    }
    let files = match inputs(o, 0) {
        Ok(f) => f,
        Err(code) => return code,
    };
    // Told once, not for each file.
    if let Err(e) = lint::settings(&[], &[], &[], &o.lint_rules) {
        eprintln!("{e}");
        return ExitCode::from(2);
    }
    // Built once, for all threads.
    let shared = match reading::Shared::new(o, &files[0]) {
        Ok(s) => s,
        Err(reading::Failed(e, code)) => {
            eprintln!("{e}");
            return ExitCode::from(code);
        }
    };
    // Only these tell the refusal for the platform.
    let platforms = if matches!(show, Show::Problems | Show::Lint) { Platforms::One } else { Platforms::All };
    let config = ParserConfig { platforms, ..config_for(o, false, Purpose::Analysis, CodeTarget::Native) };
    // For --json.
    let paths = json::Paths::new(o.project.as_deref());
    let jobs = o.jobs.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get())).min(files.len()).max(1);
    let mut shown = Shown::default();
    let sources = with_data::Sources::new();
    let stopped = if jobs == 1 {
        let mut reading = match reading::Reading::shared(o, &shared, config.clone(), show == Show::Lint) {
            Ok(r) => r,
            Err(reading::Failed(e, code)) => {
                eprintln!("{e}");
                return ExitCode::from(code);
            }
        };
        let mut classes = with_data::Classes::new(o, &shared, &config, &files, &sources);
        files.iter().enumerate().find_map(|(i, file)| shown.show(semantic_of(o, &paths, &mut reading, file, show, &mut classes, i)))
    } else {
        semantic_on_threads(o, &shared, &config, &paths, &files, show, jobs, &sources, &mut shown)
    };
    if let Some(code) = stopped {
        return code;
    }
    // For lint: the findings between the files, and then the suppressions which turned off nothing.
    let mut between_lines = Vec::new();
    if show == Show::Lint {
        let names: Vec<PathBuf> = shown.linted.iter().map(|(f, _)| f.clone()).collect();
        let sources: Vec<&Path> = names.iter().map(PathBuf::as_path).collect();
        let mut found: Vec<lint::File> = shown.linted.drain(..).map(|(_, f)| f).collect();
        let (lines, certain, more) = lint::between(&sources, &mut found, &paths);
        shown.failed += certain;
        between_lines = lines;
        shown.diagnostics.extend(more);
    }
    let mut asked = None;
    if !o.asked.is_empty() {
        match refusals::add(o, &shared, &files, &mut shown.diagnostics) {
            Ok((document, failed)) => {
                shown.failed += failed;
                asked = Some(document);
            }
            Err(code) => return code,
        }
    }
    if o.json {
        if show != Show::Lint {
            for (k, of_file) in cobaltite_semantics::calls::link(&shown.placed_units).into_iter().enumerate() {
                for f in of_file {
                    shown.failed += usize::from(f.certainty == cobaltite_semantics::Certainty::Sure);
                    let mut found = semantic::json_finding(f.certainty, f.id, &f.text, f.place);
                    // With --for it has the severity of its rule, and makes the command fail as in lint.
                    if let Some(severity) = shown.library.get(k).copied().flatten().filter(|_| f.id == cobaltite_semantics::remarks::LIBRARY_ROUTINE) {
                        found["severity"] = severity.name().into();
                        shown.failed += usize::from(severity.fails());
                    }
                    shown.diagnostics.push(found);
                }
            }
        }
        shown.diagnostics.splice(0..0, reading::settings_diagnostics());
        let count = |s: &str| shown.diagnostics.iter().filter(|d| d["severity"] == s).count();
        let mut document = serde_json::json!({
            "version": json::VERSION,
            "command": if show == Show::Lint { "lint" } else { "check" },
            "files": files.iter().map(|f| paths.name(&f.to_string_lossy())).collect::<Vec<_>>(),
            "diagnostics": shown.diagnostics,
            "summary": { "errors": count("error"), "warnings": count("warning"), "infos": count("info") },
            "exit": if shown.failed > 0 { json::exit::FOUND } else { json::exit::SUCCESS },
        });
        if let Some(asked) = asked {
            document["for"] = asked;
        }
        if json::print(&document).is_err() {
            return ExitCode::from(json::exit::IO);
        }
        return ExitCode::from(if shown.failed > 0 { json::exit::FOUND } else { json::exit::SUCCESS });
    }
    let (lines, certain) = if show == Show::Lint { (between_lines, 0) } else { semantic::call_problems(&shown.units) };
    shown.failed += certain;
    let mut out = std::io::stdout().lock();
    for l in lines {
        if writeln!(out, "{l}").is_err() {
            return ExitCode::from(3);
        }
    }
    if shown.failed > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS }
}

/// What [`cmd_semantic`] finds in one file.
#[derive(Default)]
struct Semantic {
    /// For standard error, and for standard output.
    errors: String,
    text: String,
    /// For --json: its diagnostics, and its units with places as `json::Paths` gives them.
    diagnostics: Vec<serde_json::Value>,
    placed_units: Vec<cobaltite_semantics::calls::Unit<serde_json::Value>>,
    /// With `--for`: the severity of the rule for CALLs of routines which Cobaltite does not have.
    library: Option<cobaltite_lint::Severity>,
    /// The problems which are sure, and the files which could not be parsed.
    failed: usize,
    /// For the calls between the programs of all files, with `check`.
    units: Option<Vec<cobaltite_semantics::calls::Unit<String>>>,
    /// For `lint`: what was found in the file, with the file.
    lint: Option<(PathBuf, lint::File)>,
    /// The file could not be read, which ends the command with this code after what came before.
    stop: Option<ExitCode>,
}

/// What [`cmd_semantic`] showed so far, file after file in the order they were given.
#[derive(Default)]
struct Shown {
    failed: usize,
    units: Vec<Vec<cobaltite_semantics::calls::Unit<String>>>,
    diagnostics: Vec<serde_json::Value>,
    placed_units: Vec<Vec<cobaltite_semantics::calls::Unit<serde_json::Value>>>,
    /// That of each of these.
    library: Vec<Option<cobaltite_lint::Severity>>,
    /// For `lint`: what was found in each file which was read, with the file.
    linted: Vec<(PathBuf, lint::File)>,
}

impl Shown {
    /// Shows what was found in the next file; `Some` when the command ends with that code.
    fn show(&mut self, found: Semantic) -> Option<ExitCode> {
        eprint!("{}", found.errors);
        if std::io::stdout().lock().write_all(found.text.as_bytes()).is_err() {
            return Some(ExitCode::from(3));
        }
        self.failed += found.failed;
        self.units.extend(found.units);
        self.diagnostics.extend(found.diagnostics);
        if !found.placed_units.is_empty() {
            self.placed_units.push(found.placed_units);
            self.library.push(found.library);
        }
        if let Some(l) = found.lint {
            self.linted.push(l);
        }
        found.stop
    }
}

/// [`cmd_semantic`] with `jobs` threads, each with its own way of reading the files, which take
/// them one after the other; what each finds is shown in the order of the files. The grammars are
/// shared by all of them. The trees of the classes which others get data of cannot leave their thread, so each has its own.
#[allow(clippy::too_many_arguments)]
fn semantic_on_threads(o: &Options, shared: &reading::Shared, config: &ParserConfig, paths: &json::Paths, files: &[PathBuf], show: Show, jobs: usize, sources: &with_data::Sources, shown: &mut Shown) -> Option<ExitCode> {
    let start = || {
        let reading = reading::Reading::shared(o, shared, config.clone(), show == Show::Lint).map_err(|reading::Failed(e, code)| (e, code));
        reading.map(|r| (r, with_data::Classes::new(o, shared, config, files, sources)))
    };
    cobaltite_cli::scan::on_threads(
        jobs,
        files.len(),
        start,
        |(reading, classes), i| semantic_of(o, paths, reading, &files[i], show, classes, i),
        |_, found| {
            let found = found.unwrap_or_else(|(e, code)| Semantic { errors: format!("{e}\n"), stop: Some(ExitCode::from(code)), ..Default::default() });
            shown.show(found)
        },
    )
}

/// Parses and analyzes one file for [`cmd_semantic`]. `classes`: where the classes are whose data it gets by WITH DATA, with
/// the `number` of the file.
fn semantic_of(o: &Options, paths: &json::Paths, reading: &mut reading::Reading, file: &Path, show: Show, classes: &mut with_data::Classes, number: usize) -> Semantic {
    let mut found = Semantic::default();
    let mut read = match reading.read(o, file) {
        Ok(r) => r,
        Err(reading::Failed(e, code)) => {
            found.errors = format!("{e}\n");
            found.stop = Some(ExitCode::from(code));
            return found;
        }
    };
    // Mixed line endings, which USR001 (Micro Focus) or USR002 decides (T0411), for every command which reads with
    // this (check, lint, flow, uses, layout): refused, the refusal is all that is told of the file, as nothing of a
    // reading which is refused may be; accepted, the warning of the point; and one at a lone CR with text after it.
    let endings = {
        let terminal = read.results.tree.as_ref().is_some_and(|t| cobaltite_semantics::names_terminal_format(t, &read.semantics.directives));
        cobaltite_ir::line_endings::line_endings(&read.semantics.source_bytes, &read.semantics.rules, terminal)
    };
    let place = |p: &cobaltite_ir::Position| format!("{}:{}:{}", p.file.as_deref().map_or_else(|| file.display().to_string(), run::from_here), p.line, p.column);
    if !endings.refused.is_empty() {
        for e in &endings.refused {
            found.failed += 1;
            match e.code().and_then(|code| cobaltite_cli::unspecified::refusal_of(code, &read.semantics.rules.unspecified)) {
                Some((point, level)) if o.json => found.diagnostics.push(cobaltite_cli::unspecified::refused(point, level, &e.text, json::ir_position(paths, file, &e.position))),
                _ => found.errors.push_str(&format!("{}: {}\n", place(&e.position), e.text)),
            }
        }
        // Those of its lines are not left for the next file.
        cobaltite_rules::unspecified::take_reached();
        return found;
    }
    let mut told_endings = Vec::new();
    let mut endings_text = String::new();
    for (notice, at) in &endings.accepted {
        match o.json {
            true => told_endings.push(cobaltite_cli::unspecified::noticed(notice, json::ir_position(paths, file, at))),
            false => endings_text.push_str(&format!("{}: warning: {}\n", place(at), notice.text)),
        }
    }
    for w in &endings.warnings {
        match o.json {
            true => told_endings.push(json::diagnostic("warning", "source", ids::SOURCE_LONE_CR, &w.text, json::ir_position(paths, file, &w.position))),
            false => endings_text.push_str(&format!("{}: warning: {}\n", place(&w.position), w.text)),
        }
    }
    // A copybook which cannot be read alone is no fault (HRLHLHCOMP02), so the one error, that of the parser, is information. With
    // --for the files are the sources of the commands, which refuse it.
    let is_part = read.results.is_only_part && read.is_copybook && matches!(show, Show::Problems | Show::Lint) && o.asked.is_empty();
    let part = if is_part { std::mem::take(&mut read.results.errors) } else { Vec::new() };
    let results = &read.results;
    // What --strict finds, which check and lint count as problems.
    let strict = match &results.tree {
        Some(t) if read.strict && results.valid && matches!(show, Show::Problems | Show::Lint) => read.syntax.check(&results.dialect_uses, Some(t), &[]),
        _ => Vec::new(),
    };
    if o.json {
        found.diagnostics = json_messages(paths, file, results, &strict);
    } else {
        found.errors = messages(file, results);
    }
    found.diagnostics.extend(told_endings);
    found.errors.push_str(&endings_text);
    // The points of behaviour no manual settles which were accepted: warnings of the file
    // (docs/using/json.md, "Behaviour no manual settles").
    let tell_noticed = |found: &mut Semantic| {
        for (notice, _) in cobaltite_rules::unspecified::take_reached() {
            match (show, o.json) {
                (Show::Problems, true) => found.diagnostics.push(cobaltite_cli::unspecified::noticed(&notice, paths.file(file))),
                (Show::Problems, false) => found.errors.push_str(&format!("{}: warning: {}\n", file.display(), notice.text)),
                _ => {}
            }
        }
    };
    let tree = match &results.tree {
        Some(t) if results.valid => t,
        _ if is_part => {
            // The text output tells what is to be corrected.
            for m in part.iter().filter(|_| o.json) {
                let at = m.token.as_ref().map_or_else(|| paths.file(file), |t| paths.token(file, t));
                found.diagnostics.push(json::diagnostic("info", "syntax", ids::SYNTAX_COPYBOOK_PART, &cobaltite_semantics::source_units::copybook_part(&m.full_text()), at));
            }
            tell_noticed(&mut found);
            return found;
        }
        _ => {
            if o.json {
                found.diagnostics.push(json::diagnostic("error", "syntax", ids::SYNTAX_UNPARSABLE, &format!("Could not parse {}", file.display()), paths.file(file)));
            } else {
                found.errors.push_str(&format!("Could not parse {}\n", file.display()));
            }
            tell_noticed(&mut found);
            found.failed = 1;
            return found;
        }
    };
    // [MF OO COBOL] The data of a class of another source, by WITH DATA (HRLHLHOOXT02).
    let inherited = cobaltite_semantics::inherited::needs_earlier(tree).then(|| classes.inherit(number, tree));
    let policy = read.semantics.rules.unspecified.clone();
    let mut model = cobaltite_semantics::analyze(tree, read.semantics);
    if let Some(inherited) = &inherited {
        inherited.tell(&mut model);
        // The others do not show the problems, but what they show lacks that data.
        if !matches!(show, Show::Problems | Show::Lint) {
            for lack in inherited.lacks() {
                found.errors.push_str(&format!("{}\n", semantic::issue_line(&semantic::place(file, &lack.node), lack.certainty, lack.id, &lack.text)));
            }
        }
    }
    // Nor text which was not read, behind a comment-entry.
    if !matches!(show, Show::Problems | Show::Lint) {
        for (certainty, id, node, text) in semantic::issues(&model).filter(|(_, id, _, _)| *id == ids::SYNTAX_TEXT_BEHIND_COMMENT) {
            found.errors.push_str(&format!("{}\n", semantic::issue_line(&semantic::place(file, node), certainty, id, text)));
        }
    }
    // Storage rules which are not known to hold at the version of the dialect: told once a file (T0415).
    if let Some(why) = read.storage.as_deref().filter(|_| matches!(show, Show::Problems)) {
        let text = cobaltite_rules::storage_unchecked(why);
        if o.json {
            found.diagnostics.push(json::diagnostic("warning", "uncertain", ids::DIALECT_STORAGE, &text, paths.file(file)));
        } else {
            found.errors.push_str(&format!("{}: warning: {text}\n", file.display()));
        }
    }
    // A source without any program, which `run` refuses; with --for the commands which were asked about tell it. A copybook is none.
    if model.programs.is_empty() && !read.is_copybook && o.asked.is_empty() {
        let text = cobaltite_semantics::source_units::NO_PROGRAM_CHECKED;
        if o.json {
            found.diagnostics.push(json::diagnostic("warning", "uncertain", ids::PROGRAM_NONE, text, paths.file(file)));
        } else {
            found.errors.push_str(&format!("{}: warning: {text}\n", file.display()));
        }
    }
    tell_noticed(&mut found);
    let each = |f: fn(&cobaltite_semantics::Program) -> String| model.programs.iter().map(f).collect::<Vec<_>>().join("\n");
    found.text = match show {
        Show::Layout => each(semantic::layout),
        Show::Flow => each(semantic::flow),
        Show::Uses => each(semantic::uses),
        Show::Problems => {
            let (lines, certain) = semantic::problems(file, &model);
            found.failed += certain;
            // Those of --strict were reported above.
            found.failed += strict.len();
            if o.json {
                found.diagnostics.extend(semantic::issues(&model).map(|(certainty, id, node, text)| match semantic::refused_point(certainty, text, &policy) {
                    // The refusal of a point no manual settles: an error of kind `unspecified`, its code as the ID, as `run` gives it.
                    Some((point, level)) => cobaltite_cli::unspecified::refused(point, level, text, paths.node(file, node)),
                    None => semantic::json_finding(certainty, id, text, paths.node(file, node)),
                }));
                found.placed_units = semantic::units_at(&model, &|n| paths.node(file, n));
                if !o.asked.is_empty() {
                    found.library = Some(semantic::library_severity(tree, &model, &mut found.placed_units, &read.lint));
                }
                String::new()
            } else {
                found.units = Some(semantic::units(file, &model));
                lines.iter().map(|l| format!("{l}\n")).collect()
            }
        }
        Show::Lint => {
            let mut linted = match lint::file(file, tree, &model, inherited.map(|i| i.copied).unwrap_or_default(), read.lint, paths, reading.schema()) {
                Ok(f) => f,
                Err(e) => {
                    found.errors.push_str(&format!("{e}\n"));
                    found.stop = Some(ExitCode::from(3));
                    return found;
                }
            };
            found.failed += std::mem::take(&mut linted.failing);
            found.failed += strict.len();
            found.diagnostics.extend(std::mem::take(&mut linted.diagnostics));
            let text = if o.json { String::new() } else { linted.lines.iter().map(|l| format!("{l}\n")).collect() };
            found.lint = Some((file.to_path_buf(), linted));
            text
        }
    };
    found
}

/// `cobaltite format`: see [`cobaltite_cli::format`].
fn cmd_format(o: &Options) -> ExitCode {
    let files = match inputs(o, 0) {
        Ok(f) => f,
        Err(code) => return code,
    };
    if o.config.preprocessing {
        eprintln!("format does not preprocess: what COPY brings in is not changed.");
        return ExitCode::from(2);
    }
    // With --project, the settings of the project for each file (dialect, format, encoding, SQL),
    // as check and lint read it, but never preprocessed; else those of the command line.
    let mut project = None;
    let mut parser = None;
    match &o.project {
        Some(folder) => match cobaltite_project::Project::open(folder) {
            Ok(p) => project = Some((p, cobaltite_backend::session::Session::default())),
            Err(e) => {
                eprintln!("{}: {e}", folder.join(cobaltite_project::FILE_NAME).display());
                return ExitCode::from(2);
            }
        },
        None => match make_parser(o, false) {
            Ok(p) => parser = Some(p),
            Err(e) => {
                eprintln!("{}", e);
                return ExitCode::from(2);
            }
        },
    }
    let encoding = cobaltite_core::util::source_encoding();
    let style = cobaltite_cli::format::Style {
        renumber: o.renumber,
        indent: o.indent,
        one_statement_per_line: o.one_statement_per_line,
        case: o.case,
        width: o.width,
    };
    // `parts`: copybooks which cannot be read alone, which is no fault.
    let (mut refused, mut parts, mut changed) = (0, 0, 0);
    for file in &files {
        let bytes = match std::fs::read(file) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("{}: {}", file.display(), e);
                return ExitCode::from(3);
            }
        };
        let is_copybook;
        let formatted = match (&mut project, &parser) {
            (Some((project, session)), _) => {
                let full = run::full_name(file);
                let mut settings = project.settings_with(Path::new(&*full), &o.precompiler_options);
                // As run and check read it (Dialect::with_unspecified); format takes no --unspecified, so this
                // is empty, and as it executes nothing it refuses no point either.
                settings.unspecified_command = o.unspecified_arguments.clone();
                reading::tell_encoding(project, Path::new(&*full));
                reading::tell_settings(&settings);
                is_copybook = cobaltite_backend::session::is_copybook_of(Path::new(&*full), &settings);
                match session.formatting(&full, &settings) {
                    Ok(f) => {
                        let encoding = Some(f.encoding.as_str()).filter(|e| !e.trim().is_empty());
                        cobaltite_cli::format::format_bytes_told(&f.parser, Some(file), &bytes, encoding, f.cuts_ctrl_z, &style)
                    }
                    Err(e) => {
                        eprintln!("{}: {}", file.display(), e.message);
                        return ExitCode::from(2);
                    }
                }
            }
            (None, Some(parser)) => {
                is_copybook = reading::is_copybook(o, file);
                cobaltite_cli::format::format_bytes_told(parser, Some(file), &bytes, encoding.as_deref(), !o.syntax.keeps_ctrl_z(), &style)
            }
            (None, None) => unreachable!("a parser or a project"),
        };
        let (out, told) = match formatted {
            Ok(formatted) => formatted,
            Err(cobaltite_cli::format::Refusal::OnlyPart(why)) if is_copybook => {
                eprintln!("{}: not formatted, as {}", file.display(), cobaltite_semantics::source_units::copybook_part(&why));
                parts += 1;
                continue;
            }
            Err(why) => {
                eprintln!("{}: {}", file.display(), why);
                refused += 1;
                continue;
            }
        };
        if out == bytes {
            continue;
        }
        changed += 1;
        if let Some(told) = told {
            eprintln!("{}: {told}", file.display());
        }
        if o.check {
            println!("{}", file.display());
        } else if let Err(e) = targets::write(file, &out) {
            eprintln!("{}: {}", file.display(), e);
            return ExitCode::from(3);
        }
    }
    let verb = if o.check { "would be changed" } else { "changed" };
    eprintln!("{} files, {} {}, {} not formatted", files.len(), changed, verb, refused + parts);
    if refused > 0 || (o.check && changed > 0) { ExitCode::from(1) } else { ExitCode::SUCCESS }
}

fn cmd_unknown(o: &Options) -> ExitCode {
    let files = match inputs(o, 0) {
        Ok(f) => f,
        Err(code) => return code,
    };
    let parser = match analysing_parser(o) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::from(2);
        }
    };
    let (mut failed, mut parts, mut places, mut skipped, mut words) = (0, 0, 0, 0, 0);
    let mut out = std::io::stdout().lock();
    for file in &files {
        let mut results = match parser.parse_file(file) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: {}", file.display(), e);
                return ExitCode::from(3);
            }
        };
        if !line_endings_taken(o, file, &results) {
            failed += 1;
            continue;
        }
        if reading::is_part(o, file, &results) {
            for m in std::mem::take(&mut results.errors) {
                eprintln!("{}: {}", file.display(), cobaltite_semantics::source_units::copybook_part(&m.to_string()));
            }
            report_messages(file, &results);
            parts += 1;
            continue;
        }
        let tree = match &results.tree {
            Some(t) if results.valid => t,
            _ => {
                report_messages(file, &results);
                eprintln!("Could not parse {}", file.display());
                failed += 1;
                continue;
            }
        };
        words += cobaltite_semantics::word_count(tree);
        for node in cobaltite_semantics::not_understood(tree) {
            places += 1;
            skipped += node.word_count();
            if writeln!(out, "{}", semantic::unknown(file, &node)).is_err() {
                return ExitCode::from(3);
            }
        }
    }
    eprintln!(
        "{} files, {} failed to parse{}; {} of {} words not understood ({:.3}%), in {} places",
        files.len(),
        failed,
        if parts > 0 { format!(", {parts} copybooks which cannot be read alone") } else { String::new() },
        skipped,
        words,
        if words == 0 { 0.0 } else { 100.0 * skipped as f64 / words as f64 },
        places
    );
    if failed > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS }
}

fn cmd_dialects(o: &Options) -> ExitCode {
    let files = match inputs(o, 0) {
        Ok(f) => f,
        Err(code) => return code,
    };
    let parser = match make_parser(o, false) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::from(2);
        }
    };
    let mut failed = 0;
    let dialects: Vec<Dialect> = cobaltite_parser::DIALECTS.iter().flat_map(|d| d.all_versions()).collect();
    let mut lacking = vec![0; dialects.len()];
    let mut out = std::io::stdout().lock();
    for file in &files {
        let results = match parser.parse_file(file) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: {}", file.display(), e);
                return ExitCode::from(3);
            }
        };
        if !line_endings_taken(o, file, &results) {
            failed += 1;
            continue;
        }
        if !results.valid {
            report_messages(file, &results);
            eprintln!("Could not parse {}", file.display());
            failed += 1;
            continue;
        }
        let words = results.tree.as_ref().map(Words::new).unwrap_or_default();
        for u in &results.dialect_uses {
            if writeln!(out, "{}", semantic::dialect_use(file, u, &words)).is_err() {
                return ExitCode::from(3);
            }
        }
        for (d, n) in dialects.iter().zip(&mut lacking) {
            *n += d.objections(&results.dialect_uses).len();
        }
    }
    eprintln!("{} files, {} failed to parse. Places with syntax which the dialect does not have:", files.len(), failed);
    for (d, n) in dialects.iter().zip(&lacking) {
        eprintln!("{:>8}  {:<13} {}", n, d.full_name(), d.full_title());
    }
    if failed > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS }
}

fn load_expected(path: &Path) -> Result<HashMap<String, String>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    Ok(text
        .lines()
        .skip(1)
        .filter(|l| !l.is_empty())
        .map(|l| (l.split('\t').next().unwrap_or("").to_string(), l.to_string()))
        .collect())
}

fn cmd_batch(o: &Options) -> ExitCode {
    let files = match inputs(o, 0) {
        Ok(f) => f,
        Err(code) => return code,
    };
    let parser = match make_parser(o, true) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::from(2);
        }
    };
    let expected = match o.expected.as_deref().map(load_expected).transpose() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::from(3);
        }
    };

    let start = Instant::now();
    let mut parse_time = Duration::ZERO;
    let (mut failed, mut matching, mut differing, mut unknown, mut refused) = (0, 0, 0, 0, 0);
    let mut out = std::io::stdout().lock();
    if expected.is_none() && writeln!(out, "{}", report::HEADER).is_err() {
        return ExitCode::from(3);
    }
    for file in &files {
        let results = match parser.parse_file(file) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: {}", file.display(), e);
                return ExitCode::from(3);
            }
        };
        parse_time += results.time;
        // Refused, it has no row to compare: it fails the run with or without --expected.
        if !line_endings_taken(o, file, &results) {
            failed += 1;
            refused += 1;
            continue;
        }
        if !results.valid {
            failed += 1;
        }
        let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let hash = if o.hash { report::xml_hash(&results) } else { "-".to_string() };
        let row = report::row(&name, &results, &hash);
        let written = match &expected {
            None => writeln!(out, "{}", row),
            Some(expected) => match expected.get(&name) {
                None => {
                    unknown += 1;
                    writeln!(out, "? {}", name)
                }
                Some(want) => {
                    let diffs = report::compare_rows(want, &row, o.hash);
                    if diffs.is_empty() {
                        matching += 1;
                        Ok(())
                    } else {
                        differing += 1;
                        writeln!(out, "DIFF {}: {}", name, diffs.join("; "))
                    }
                }
            },
        };
        if written.is_err() {
            return ExitCode::from(3);
        }
    }
    eprintln!(
        "{} files, {} failed to parse; parsing took {} ms ({} ms in total)",
        files.len(),
        failed,
        parse_time.as_millis(),
        start.elapsed().as_millis()
    );
    if expected.is_some() {
        eprintln!("{} match, {} differ, {} not in the expected results", matching, differing, unknown);
        if differing > 0 || unknown > 0 || refused > 0 {
            return ExitCode::from(1);
        }
        return ExitCode::SUCCESS;
    }
    if failed > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
