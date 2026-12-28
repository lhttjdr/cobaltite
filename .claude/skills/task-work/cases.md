# Cases that were missed before

Every line comes from a review return. Go through the common part and the part of your area when you write the case table; each line is a row, or "does not apply" with a reason. The PM adds a line for every new kind of miss.

## Common

- A test that skips when a file is missing cannot be the only test of a row.
- "As today" is not an expected result: write the status or the message.
- A list of phrases that hold statements: each exception in it is tried with a jump as its only way out.
- A count with limits: one below the minimum as well as one above the maximum.
- A register expected to be 0 or spaces after a statement gets another value before it.
- A row that stops has words of its message (`told`); without them a syntax error passes as the refusal.
- A row 'the example of the page runs': go through every line of the example, not only the statement of the row, and compare the program text in other editions.
- A registered point that every execution of a statement meets (first execution, a message) makes the other rows of that statement unreachable at the default level: settle it, or name the level in those rows.
- A condition that leaves out one kind of item (`cut`, `slides`, `part`) needs a row with that kind and the property the rule is about, together.
- When an item is found before or after a statement, try each thing its place depends on by itself: subscript, address of a LINKAGE item, OCCURS DEPENDING ON, reference modification. The page may name only some of them.
- a match on the kinds of storage with a catch-all: try a GLOBAL item of LINKAGE with SET ADDRESS
- a check on RETURN-CODE widened to places without an item: also index names and XML registers, each with a row and in the guide
- a refusal at a CALL is tried with CALL of a name in an item, where another visible program fits and is never called
- a rule that leaves out the called program itself is tried with a recursive one
- what is executed during a CALL is more than CALL and INVOKE: a USE GLOBAL declarative of a program around it, and what that calls
- a program called again before it came back: also when a contained program makes the outside call, when the item is read only there, and by INVOKE
- a pointer that a statement sets: also ADDRESS OF an item directly as the receiver (CICS SET, ADDRESS CWA)
- a row for something told as unknown: take every other statement out of its program: is it still told without the SET, the second name or the second CALL?
- a directive about when something is computed: the row needs a state where the value at the change and the value at the use differ
- a rule by release: the base value also holds for every release before the first page: is there a page for those, or are they refused?
- a directive which sets others (RM: DISPLAY CRT): can the program show its result at all, and does the page of the other one speak against it?
- a row which expects what is also the default passes when the directive is ignored: start from the opposite value
- a refused row: is the message about the subject of the row, or about a setting the program left out (DBCS level, encoding, screen)? give that setting and run it again
- one statement per refused row
- a message with the name of an item is tried where a hidden item takes its place (TRUNC"ACU")
- a refusal because a count or size is not known: does the result depend on it at all?
- a rule built in both check and the lowering is tried with each directive that switches it off in one of them (RM) and each form only one of them can read (level 78, hexadecimal, ALL, floating point)
- a sentence cited for a result: read the sentences before and after it on the page; one that limits it gets its own row
- "the run stops there" in a guide says for Java whether it is the run or the translation
- a message that gives a reason is tried on contained programs too: their rule has another page than that of separate programs
- a clash of names: also two copies of the same program with the same AS name, called by each of its names, reached and not reached
- a receiving item of a statement that fails (CALL RETURNING with ON EXCEPTION, SIZE ERROR, end of input) keeps its old value, and so its mark
- a called program can keep the address also by a directive (STICKY-LINKAGE) and when it is called again before it came back, not only by ADDRESS OF
- a mark a MOVE carries to a copy: the copy is used in every kind of statement which checks the original (files, ADVANCING, DEPENDING ON, key of another file), not only in DISPLAY
- a refusal is lifted: what else did it keep from running?
- a directive which counts from its place on is tried between the SELECT clauses, as on its page
- code which takes every option with a value as one kind (label, file, item) is tried with RESP and RESP2
- an analysis which relies on the resolver or the options is tried with each form check refuses: the graph still exports it and needs unknown
- a table of names taken from one manual: a name which no row has (older synonyms) must not count as impossible
- a check moved from the statement to the description is tried unused in each section (WORKING-STORAGE, LINKAGE, FILE, contained program) with the old binary
- a refused row whose program is the example of its page is a defect: compare it with the page's result; the cited page has the directive as its title, and the title of the case the value of its $SET
- words of an EXEC statement are taken from its text without comment lines (text_of), never from all_text
- a search for where control can go lists every jump: GO TO, ALTER, EXIT SECTION, EXEC, declaratives, falling through
- a correction which refuses more is tried on what worked before: programs which never reach the statement, and programs which use the class library for something else
- an address or storage which a statement outside the analysis sets (CICS, INVOKE, another file) is told at the reader too, not only at the caller
- a case row does not show storage whose contents the page calls unpredictable
- RETURN-CODE is changed also by a plain CALL, not only where the program names it
- A change of speed or structure: search the docs and pictures for the old number and the old statement.
- A guide page which gets another example: every test that reads its blocks (run, compiled, Java) is changed.
- A changed rule that makes one program come back can make another stop coming back: list both directions in the guide.
- A shortcut which leaves code out (never called, never used): who else can call it, such as the class library, an entry point, an item?
- What refuses the first program: also cobaltite test, in all three ways.
- A rule on items: also the special registers, in each size a directive gives them.
- A remedy in a message: write it in the most literal way for each refused form, and run it.
- A new 'not yet' or refusal in a rewritten branch: run its programs with the binary from before; did they run right?
- A help text or list of commands: check each name of it against the program, both ways.
- A refusal for a program that is called: a CALL by item or pointer has every visible program as a target; is a program refused for one that it never calls that way?
- What is carried from a called program to `main`: does the first program take part in it at all? It names nothing, calls with GIVING or RETURNING, or only INVOKEs.
- Read the lists of run-time errors and of compiler messages for control flow too, not only for files.
- A directive that "reverses" or "changes" a rule: read the directive's page as well as the statement's; if they disagree, the row is `unsettled`.
- A row is `ok` with `no` for a way only if the row or its design page says that this way refuses it as not yet, and why; a `no` without that reason is a defect. A row that shows several results: each needs its own page, or it is split.
- A rule that gives an item fewer digits than its bytes hold: a row with a value beyond those digits, in MOVE and in comparison.
- What a called program gives back is taken by a CALL with GIVING and by one without (RETURN-CODE).
- A numeric literal also as H"nn", and as a level 78 with that value.
- A rule that joins several places of a CALL: which value arrives only after the program ends (RETURN-CODE), and which places share a record but not the bytes (T(1) and T(2), two fields).
- The program is called by another one, or it is the first program of the run: is an operand read at all?
- The statement ends well, ends with a status or exception, or is not reached.
- Item: plain, qualified (`OF`), subscripted (constant and item, out of range), reference modified, group, level 78, figurative constant, in LINKAGE, in a REDEFINES.
- Neighbours under the same rule: the sister statement and the sister form (`WRITE` and `WRITE FROM`; `IN`, `BETWEEN`, `CASE`, `LIKE`; `ADDRESS OF` in a statement and in a condition; `GIVING` and `RETURNING`).
- NULL, empty, the longest value, one more than the longest, NaN and infinity.
- run, compiled, Java give the same output and stop at the same place; what one of them checks, the others check.
- A valid program that looks like the refused one (a user name that is also a system name; a stray value in a field that has no meaning).
- A program that runs on main today and would stop: named in the report and in the guide, with a remedy that was tried and does not drop another setting.
- Something that the run cannot know (platform, a setting of the user's system): is it told, or does the run go on in silence?
- Every version and product of a level, not only the newest; the first version that has the feature and the one before it.
- Kanji: Shift_JIS, EUC, UTF-8; characters against bytes.
- A command that removes or overwrites: what if the user names a folder or file that is not ours (the project, the base, a parent, through a link)? Only what we wrote ourselves is removed.
- A statement that does nothing in some situation (first program, not called): are all checks written before it (left out, unknown, undefined, HOSTFD) left out too, in Java as well?
- A case table with expected results: two rows with the same statement expect the same; a row marked `defect` fails today, and the test fails when it holds or when its program is missing. Every row has its program in the repository, and a test ties the ids of both, both ways.
- A page that says "undefined", or says nothing, cannot support an `ok` row: a registered point, `measured:` or `defect`. A Micro Focus page ID is given with its edition: the same ID is another page in another release.
- One item passed twice in a CALL (USING and RETURNING, USING A A): the parameters are one storage; what is written through one is read through the other.
- A rule on names: the page of the scope as well as that of the statement, with the exceptions (recursive, COMMON, external name).
- an analysis shared by run, check, graph and lint has a test at each output it changes, not only at the one the task is about
- a rule on a range of procedures is tried with a THRU whose last name is a section with paragraphs, and with the section alone

## Files and locks

- A new file header: a file cut inside it, and what the older version does with it in each organization.
- A program that copies a file to a new format: duplicates of two alternate keys, written in another order than the record key.
- a message that changes are lost: does another run which still holds the old file save them later?
- a status given before the file is opened (name not mapped, locked, already open): does the USE for the mode of that OPEN run?
- a USE procedure, by name and by mode: also for the files of SORT and MERGE (USING, GIVING), whose page says that it runs
- an EXTERNAL file is shared by programs of two dialects: both orders
- Text or records which wait in a buffer at an abnormal end: row and message.
- A file opened by a directive goes through every check and refusal that counts the files of the program (EXTERNAL, RM, CLOSE at EXIT PROGRAM).
- A setting which belongs to a statement: an EXTERNAL file opened in one program and closed in another, in both orders.
- A conversion program in the docs: try it on every form of the old file (alternate keys, order table, empty).
- Every option that names a file (--index, --coverage=), not only -o: is a file of the user there written over, and is it written before a later refusal?
- A check by content (length, checksum): what if the new content equals the old? Let the generator repeat values.
- A lock is given back by an explicit unlock, never only by closing the file: a process being started still holds it
- A statement that performs procedures and does I/O itself (SORT, MERGE): in which order do its own I/O, the USE procedure and the INPUT/OUTPUT PROCEDURE run, and does a write in each reach the next?
- "No page tells" for a status: read the list of run-time errors too (emrunt, COBRTnnn), and whether the error is fatal or recoverable in that edition.
- A conversion rule (INTO, FROM): fixed and VARYING records, the directive that turns it off, RETURN and RELEASE, each from its own page.
- A reader without a clause is not counted among the users of a file: what does the last CLOSE of another run do beside it? A description that changes its kind (INPUT, then I-O), and several record lengths in one run.
- What is read again once a lock is had: is every check made before it (size, number of blocks, key) made again with the new value?
- A change that lifts a refusal: every form that was refused before is a row.
- Two descriptions (SELECT) of one file in one program; opened and closed in both orders; the INPUT one closed last.
- Two runs: reader and writer, two writers; the second run starts before or after the open; a run that is killed; a full disk; a lock file that cannot be made.
- A third run that only reads and leaves while this run has closed one of its two descriptions: who removes a helper file, and does the next OPEN notice?
- Two descriptions with different record lengths or keys.
- Orders of several steps (open, close, change, end of a run) are generated by a test against a simple model, not listed by hand.
- The order in which locks are taken (no two orders), and what a failure in the middle leaves behind.
- Sequential, relative and indexed; fixed and variable; COMMIT, ROLLBACK, UNLOCK, STOP RUN, CANCEL.

## SQL and PL/SQL

- A statement that ends early (logged off, not connected): are the marks of the normal end set too?
- A decision by the first word of a text: try a text whose beginning is unknown (`cobaltite sql`).
- A row for DESCRIBE shows SQLCODE beside the count, and the count has another value before.
- A statement that now does nothing the second time: run it in a loop, and name that in the guide.
- A mark on a prepared statement or cursor (failed, executed, freed): try it with AT :host-variable changed between the two statements.
- direction of a host variable: also EXECUTE ... USING of a prepared PL/SQL block, where the text gives the direction or nobody knows it
- a new refusal is tried on the vendor's own example programs of the statement and its error handler before the review
- A measurement that depends on an option names the option's default.
- A release limit is tested with the numbers release_of gives, on both sides.
- A shared function changed for Oracle also serves ODBC (OpenESQL) and Db2: a case for what they send and accept
- Before a row says no page gives an error code: look the message up in every Database Error Messages book in reference/ (SQL-02nnn are in it)
- Two size checks one after the other (client set, database set): a value over both limits gets the message of the right one.
- Another page of the same guide (sample programs, tables of errors, readme) may contradict the page cited; flags of an array may be counted from 0 or from 1. SQLCODE and SQLSTATE are stated beside every warning.
- What the database writes into an item (FETCH, RETURNING, OUT) is not a MOVE: NULL, JUSTIFIED, STRING, floating point, extra decimals; and rows before a failed row of a host table are kept.
- A size limit in the bytes of the database set as well as of NLS_LANG (half-width katakana: 1 byte in Shift_JIS, 3 in UTF-8).
- A refusal or point for a scalar bind: is the host table of the same type under it too?
- Both character sets of the database; optimizer levels when a conversion is concerned.
- Each error number measured for the form itself, not for its neighbour. "Measured" names the probe and its line.
- IN, OUT, IN OUT; arrays; indicators; the refusal names the argument that is wrong, not the first one of its type.
- SQLCA under its own name and as a copied or renamed item.

## Rules, directives, grammar

- A page cited for one half of a rule: does another page of the same release say the opposite?
- "The manual does not tell" about one statement: read the page of the clause (OCCURS) and the Programming Guide too.
- a point is retired: its long name in a setting gets the same message as its code
- A page that speaks against the chosen result stays cited, with the reason why it does not decide.
- Who is affected: try the changed rule on group records and on several record descriptions before you write that nothing changes.
- A changed rule: run the old binary on each dialect and record kind, and list old and new results in the guide.
- A key with two spellings: both in the base part, both in one release, and one in each, with the value read at every release and by --why.
- Evidence that names one format (X(n)): what follows for the others (9(n), NOTRUNC) is a conclusion and a registered point.
- A rule from a sentence that only later editions have: a row at the last release without it.
- A name that does not resolve (its COPY is missing, or it is ambiguous) is told as unknown at every place that looks it up
- A syntax marked for one dialect only (%only) is also tried in strict mode of every other dialect that takes it; cobc measured, not assumed
- A rule for zoned items: also binary and packed items, which are converted to DISPLAY before they are shown or moved.
- A directive sets again what a user's rule file has set: does every directive do that, or only the one which means the rule?
- One folder or file given in two roles (copybook path and COBCPY or COPYPATH), spelled alike and differently.
- What is told of a value (evidence, warning, origin) belongs to the file and release that gave it: ask at a release before the user's `since`, and after a second file that extends a built-in one.
- `X` and `NOX`; without a value, with `()`, with `""`; as `$SET`, on the command line and in a directive file.
- A rule file is read by the program before the review: a file that does not parse is no work done.
- Which other rules use the grammar rule, and who reads the changed node: names, uses, flow, IR, Java, native, graph, lint, strict mode.

## Tools and tests

- A stand-in program in a script test that ignores a call: is the failure of that call still tested?
- A comparison that leaves cases out: each reason needs a list, and a crash, a time-out or a refusal is never one of them.
- A script that judges results: feed it a missing result, an empty one, and one with 0 tests; each must be red.
- A line of known differences: which valid edge of the same shape would it also cover? Take that edge out and see.
- A list of kinds in a match: go through every name which occurs in the data, not only those which the review named
- A comparison counts what it skips (no partner, no name, empty input); a mutation which removes the partner itself, not only the edge, must fail.
- A refusal row names words only its own message has; a way that refuses for another reason is `no`, not `yes`.
- A list of files that may be removed (journal, manifest): only names this run can write, exactly; a file of the user under such a name after an unfinished run; an edited list.
- A list that may only get shorter: what if a merge loses the answer, the thing behind a key changes, or the entry leaves with a row that shows nothing?
- A row whose page names an error number looks for the number, not for a word of the message.
- A list given by the user (suites, parts): empty, only blanks, other separators. A run that selects nothing fails.
- The tool reports failure for a missing file, an empty output, a crashed program and a tree that is not the tested one.
- A test fails without the fix: it was run once against the old code.
- a comparison that counts characters: every place that trims (end of a comment, end of an EXEC line) with U+3000 and a form feed
