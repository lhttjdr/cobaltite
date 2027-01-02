# Cases that were missed before

Questions that reviews ask again and again, by dimension. Go through the common part and the part of your area when you write the case table: each row answers a question, or says "does not apply" with the reason. Single cases stay in `returns.tsv` and in the task logs.

## Common

### Whole program and output
- Does each row fail if the statement did nothing or only part of it? Start every receiver with another value than the expected one, and show every byte and receiver the row is about.
- Is main's result beside each row? Run every program a row says goes on, warns or stops with main's binary; a difference is in the guide or a fault.
- Does every dimension the row touches get an answer: each dialect and release (the first with the feature and the one before), fixed and free format, each section (WORKING-STORAGE, LINKAGE, FILE, REPORT, SCREEN, contained program, method, DECLARE), each form of the statement and its neighbours (WRITE beside WRITE FROM; IN, BETWEEN, CASE, LIKE; GIVING and RETURNING), each operand kind (plain, qualified, subscripted, reference-modified, group, table, level 78/66/88, figurative constant, LINKAGE, REDEFINES, hidden item, special register, item named twice)?
- Does each form that only receives or only sends count as such, an implicit MOVE (WRITE/REWRITE/RELEASE FROM, READ/RETURN INTO) give the bytes of the written MOVE, and a clause that acts once for the whole statement written at a later entry?
- Do all ways give the same: run, compiled and Java for output, messages, exit status and files; check, lint, graph, formatter and desktop wordings where they read it? Each yes in a row has a call of that way in its test; a no says why, with the words of its refusal; a Java local or lambda (loop item final, PERFORM VARYING) is tried in the source it writes.
- Does a valid program that looks like the refused one run, also with the statement never reached? An item or level 88 declared and never used is not a reason to drop its check.
- Name every program that ran on main and stops now, in the report and the guide, with a remedy tried; give main's old result and the new one in both directions.

### Page and evidence
- Is every page opened before it is cited, in the edition and product named, with the syntax and general rules of the statement's own page and the sentences before and after read?
- Does the sentence quoted give the result, not a condition or an exception; does each symbol, condition and form of it get a row or "does not apply", in each dialect; is the quoted sentence whole?
- Do two pages that disagree (another release, another dialect's manual, another section of the guide, a message page beside a clause page, a page that allows the header but another section limits its use) become an unsettled point, or say why one does not decide? A page that says undefined or nothing cannot support an ok row.
- Before "no page tells": search other editions, general text, examples and sample programs, the programming guide, message books, run-time errors, release notes, the line without its punctuation and in the other language; record the search in `docs/evidence/README.md`.
- Is a rule from one vendor's page checked in the manual of each dialect it reaches ("the others do not have", a shared icon as OSVS/DOSVS), with a cell of its own in each dialect's table, and measured with cobc where a dialect differs?
- Is a "measured" value checked by a script over every line of the probe files (statement, CALL, block), named with its probe and default, for the form itself and not its neighbour; does a published run name the program and the variable whose line is printed?
- Is "as today" replaced by the status or message, and is every sentence about old behaviour run on main's binary?
- Is a table note answered by the row that takes a value from the table; is a value computed from the page's rule compared with the neighbouring rows of that rule?

### The reader and shared code
- List every place that answers the same question or reads the same value (semantics, ir, interp, llvm/native, java, check, lint, graph, formatter): for each, old and new result or why both are the same. When run refuses the program, check, lint and graph read it all the same and need their own answer.
- A shared predicate, helper, function or list changed (also one storage answered in semantics and in lowering): list every caller (`git grep`), and for each a row on the old binary in each dialect; a helper added to a common function passes every argument (size, figurative constants), tried on an unrelated program.
- A new field in Options, Source, a summary or a unit entry: who builds it with Default, compares or hashes the whole structure, keeps it for a reused or base unit, or raises FORMAT for a new shape?
- A question asked before a statement or at run time: what is its answer where the statement is never reached, does not parse, is refused earlier, or has no place yet (subscript 0, no value, no address)? A walk that finds no answer does not say "all known"; a message kept back because another line tells it needs that line for each kind of entry.
- An operation added to the IR or a value to a list: what else asks for the old operation or reads the list by `is_some` or length? A new severity or status: what counts a list without asking the severity (`.length`, `problemsOf`)?
- A match by ancestor, node name, section, size or position: does it also match the node itself, a sibling clause, a group, a level 01 record, a REDEFINES, a table? Which nodes of EXEC SQL and CICS have the same name? A copy sent instead of the original: rules that write to it or read its place still see it.
- A message with several causes: one test for each cause, and take the other cause out of the program to see whether it is still refused; an error made silent because another check tells it: try a mistake in a data entry and in a statement and compare the status. A reason "only vendor X does this" is measured with cobc first.
- A value that is None, so "unknown": list every reason for None (missing COPY, ambiguous, no PROGRAM-ID, not placed) and give each its row; a row for something told as unknown: take every other statement out, is it still told without the second name or second CALL?
- A rule taken from one dialect's page and applied to others: read each dialect's own manual. A default "else true" over DIALECTS names each dialect under it, with its page or "no page"; a registered point read in check, lint or graph is tried also at `unguaranteed`.

### Order and checks before a statement
- Two errors in one statement: which does run find first? Test one pair in each order; a check before a statement must not overtake an earlier error and must use the old value of an item the statement changes (MOVE 1 TO I E(I), ADD 1 TO I T(I) with I = 0). A check that lists every statement needing only an address, a maximum length or a count (`CALL BY REFERENCE`, `ADDRESS OF`, `INTO`/`FROM`) gets a wrong value before that the statement or the called program corrects.
- A sender or receiver read again in the loop (PERFORM VARYING, SEARCH VARYING) or after a store in the statement (STRING, UNSTRING, INSPECT), also as a function argument the loop changes: same value? Pieces of a group set one after the other with an item between; a value held once and moved on as bytes keeps the kind of the first receiver; an earlier conditional write reaches a later read.
- A receiving item of a failed statement (CALL RETURNING with ON EXCEPTION, SIZE ERROR, end of input, invalid key) keeps its old value and mark; a register expected to be 0 or spaces gets another value before; a check by mnemonic or key names the same rule as a written MOVE.
- Which error of a second try is given (also a second start in the same process after a refusal, with another program); what is read or written before a statement that does nothing (first program, not called, branch not taken); are the checks before such a statement left out too, in Java as well?
- Both events of "changed between x and y" in one statement, in each order; a mark, lock or flag taken away where the statement stores, not where the item was; a program called again before it came back, also through a contained program or INVOKE; what is left after a failure in the middle.
- A first program or a caller order: what refuses the first program, also in `cobaltite test` in all three ways; same programs in the other order, contained and separate, called by another and as the first; a CALL by item or pointer has every visible program as target, so no program is refused for a call it never makes that way; what is carried from a called program to `main`, by GIVING, RETURNING and RETURN-CODE.
- An action outside the analysis changes storage or executes code (CICS, INVOKE, another file, class library, callback, entryCallback, test runner, USE GLOBAL declarative, a pointer moved within a record): is it told at the reader too, and are the items the analysis calls "never called" or "never used" tried? A question kept is not a stop: run the program where the answer is yes.

### Direction of change and valid look-alikes
- What ran on main and stops now: each kind of program, the level or policy that lets the user keep it (`unguaranteed` where the pages tell what the call does), its guide page and a remedy tried; a refusal lifted: every form refused before runs and is a row; a check moved from statement to description is tried unused in each section with the old binary.
- A rule made wider or narrower (an equality, a kind of operand, a catch-all arm becomes unknown, a parameter copy becomes the storage of its argument): list every caller, neighbour, kind and dialect in both directions; a new refusal of shared code: which valid shapes ran before?
- A crash turned into a refusal, or a refusal into a warning: which dialect, which filter, `--for` or JSON path passes only errors, which code relied on the stop, what does the program print now?
- Valid look-alikes: a user name that is a system name, a reserved word only of another dialect, a figurative constant or level 78 where a number is expected (also into COMP, COMP-1, POINTER), a LINKAGE item or a REDEFINES chosen by a subscript, a group the size of a number, a recursive program, an item the statement never reads, an unrelated program, a table of one entry or the same name in another program or under another OF.
- Does a refusal ask only what is certain (shared storage at run time, two ordinary LINKAGE items, an item named twice, a short record into a group or X, COMP beside DISPLAY, where all readings agree), so that ordinary programs run?
- Limits: one below the minimum and one above the maximum, both sides of a release or size limit, 0, empty, longest, one more, NaN, infinity, negative, unbounded where no OCCURS, a table with a very large maximum, an address or number held in a loop, a size check before a copy (largest size or the length now, both sides of the limit).

### Refusals and remedies
- Every refusal has a test that drives a program to the refusing place and compares the words (not a registry or table test), at the default and at a non-default level or point, in each dialect it covers; a registered point every execution meets is settled or the other rows name their level.
- A refusal stops before anything runs or prints, at the earliest error; one statement per refused row; the test names words only its own message has, so a syntax error or another rule's message cannot pass; a refusal with two causes is read once for each; a refused row's message is about its subject, not a setting the program left out (DBCS, encoding, screen) — give the setting and run it again.
- A remedy in a message or the guide is tried exactly as written, for each form refused (name, number, item), in run, compiled and Java, in the plain program and the case beside it, with the largest and a negative value, and with a second item that has the same fault; a remedy is in each dialect and does not spoil a right result elsewhere.
- A remedy that names a library routine, a COBOL clause or another form: does Cobaltite run it, and does the page of that clause in each dialect allow it? A refusal of a library routine limited to some systems: can ON EXCEPTION be the right branch?
- A refusal replaced, widened or removed: search its words in all tests, rows and docs; run every kind of unit it covered; name each changed old result in the list of programs that change; what else did the refusal keep from running? A row "ok, no" names the refusal of that way with its words, and says why it is not yet done.
- A refusal where no level accepts it: the guide says the program ran before and what it gave; a refused row whose program is the example of its page is a defect.

### Directives, rules and what varies
- A rule read in the parser by `--dialect` and in semantics by `--rules`: try `--rules` of another dialect; a rule built in both check and the lowering: try each directive that switches it off in one and each form only one reads (level 78, hexadecimal, ALL, floating point); a row that expects the default passes when the directive is ignored: start from the opposite value.
- A rule changed for one dialect in shared code, or a syntax marked `%only`: run the program in every other dialect, in strict mode of each that takes it, on each dialect's old binary, and in its own manual; old and new in the guide; a note on mainframe dialects names a directive and not DIALECT: try the program of the note itself.
- A directive the guide tells people to write, in its X and NOX form, without a value, with `()` or `""`, as `$SET`, on the command line and in a directive file, between the SELECT clauses where its page says; a directive that sets others: try the program of its page, whether the program can show its result, and what the other page says against it.
- A rule file of the user without `extends` and without the new key still runs the programs that do not need it; a new key gets a row for a file that does not extend the dialect and for `unknown`; each version's default is checked in `MF-run.toml` and the releases.
- A rule that depends on a release: the first release named and the one before it, each earlier base value, and a release before the first page; a rule whose sentence only later editions have; a section that vanished in another edition is found by searching the tables.
- A rule or message that changes with the platform: list what changes silently for those who have set it, not only what is refused; a default of the platform is a way to write a directive; a row with rules for Windows as well as UNIX.

### Guide, tables and messages
- Does the guide give the rule (kinds as examples, never a list that reads as complete), the message, what is affected, the setting and a tested example, in en, zh and ja; does a "told in the guide" row name its page and example; does a message say which programs stop, reached or not?
- Search every guide page, compatibility row, case row, message, help text, command and its list, JSON id, formatter and desktop wordings (zh.ts, ja.ts) for what tells the state before the change ("not yet", "once", the old number, the old statement, the retired name) and correct it.
- Is every sentence of the guide, design and comment about what code does backed by a test or `file:line` (a sentence that a function does not do something by its body and a trial); does a changed support show in the compatibility table (dialect, version, way) and its version list; is a new example's test blocks (run, compiled, Java) updated?

## Files and locks

### Two descriptions, two runs
- Two descriptions of one file in one program (same FD, different record lengths, keys, kinds): every open and close order, a change by each, the reader closed last; an EXTERNAL file shared by two programs of two dialects, both orders; a description that changes kind (INPUT, then I-O) or lacks the clause the program records (NOKEYCHECK, EXTERNAL).
- Two runs (reader and writer, two writers, a third reader while one description is closed): the second starts before or after the open, a run killed, full disk, a lock file that cannot be made; who removes a helper file and does the next OPEN see it?
- A conversion program or format change in the docs: every form of the old file (alternate keys, order table, empty, rewrites), and the file that is there made by the old description.

### Side files, locks, abnormal ends
- Side files and journals (changes of a killed run, unreadable side file): each reader and writer of that state, each routine that copies, renames, deletes or reads the file by its bytes.
- Lock order and release: an explicit unlock, never only by closing; a lock strengthened then an OPEN that fails; a stale lock of a process still starting; a file newly entered in a shared list in every version.
- An abnormal end (killed, I/O error, full disk, STOP RUN, CANCEL, COMMIT, ROLLBACK): records or text waiting in a buffer, is the complete copy kept, what status? A check by content (length, checksum) where new equals old, and a generator that repeats values.

### What a statement leaves
- A file statement that fails (invalid key, end of input, no lock, unreadable): does the record area, a register (LINAGE-COUNTER, FILE STATUS, RETURN-CODE) or a flag keep its old value, and does each effect hold on the failing path too?
- A status given before the OPEN (name not mapped, locked, already open, unreadable): does the USE for the mode run; a USE procedure by name and by mode also for SORT and MERGE files, and in which order with the procedure's own I/O?
- A reader without a clause is not counted among the users of a file: what does the last CLOSE of another run do beside it?
- SORT, MERGE, INPUT PROCEDURE and OUTPUT PROCEDURE: each alone and with RECORD VARYING, LINAGE, RELATIVE KEY; a procedure left by GO TO or GOBACK, then another SORT.
- A register that exists once per file (LINAGE-COUNTER): two files, one passed and one rewritten; two files sharing a record description.
- Storage shared between records and files (SAME RECORD AREA, SAME AREA, REDEFINES at level 01, records of one FD): each organization, and where the rule depends on the format.
- A name of a file with a separator at its end, a link to a folder, a device name such as /dev/stdout, in Java and on the system; bytes that depend on the platform: does the page settle them for Windows as well as UNIX?
- Orders of steps (open, close, change, end of a run) generated by a test against a simple model, not listed by hand; sequential, relative and indexed; fixed and variable; and every form refused before a refusal is lifted.

## SQL and PL/SQL

### Names, host variables, types
- A rule for every name below EXEC SQL: a name that is no host variable, the parameters of WHENEVER ... DO CALL USING, a descriptor without a colon, a host variable in a nested EXECUTE IMMEDIATE or prepared PL/SQL block, a name put together or replaced in Shift_JIS and under each NLS_LANG (source, another, untold).
- A host variable with IN, OUT, IN OUT; host tables and arrays; indicators; SQLCA under its own name and as a copied or renamed item; the refusal names the argument that is wrong, not the first of its type; an argument taken by position is given back by position (the same item twice in USING with two indicators).
- What the database writes into an item (FETCH, RETURNING, OUT) is not a MOVE: NULL, JUSTIFIED, STRING, floating point, extra decimals; rows before a failed row of a host table are kept.
- A rule for an item of a row: with an item before it and in the second row; a scalar bind beside its host table of the same type; a descriptor, SQLDA or indicator has its row and its told line, with a database and with answers.
- Oracle numbers: 20 base-100 digits aligned at the point, odd count before the point, NUMBER and VARNUM both ways; two size checks one after the other (client, database); sizes in bytes of the database set and of NLS_LANG (half-width katakana: 1 byte in Shift_JIS, 3 in UTF-8).

### Cursors, transactions, states
- A cursor state or mark (option, statement, connection, failed, executed, freed, stale, AT :host changed between statements, rows held): every place that reads, removes or tests that state (FETCH, CLOSE, CURRENT OF, DESCRIBE, an OPEN that fails, COMMIT or ROLLBACK with rows left).
- The query of a cursor that OPEN sends takes each correction of the statement text; a statement that executes through another (OPEN of a non-query, EXECUTE IMMEDIATE, prepared text) takes the same rules and its error path counts too.
- What ends a transaction has one rule for all its forms (COMMIT, ROLLBACK, RELEASE, DDL, a block, a stored procedure, an error that rolls back, REQUEST END); a COMMIT in PL/SQL and in an autonomous block; a COMMIT that fails (deferred constraint) ends it too.
- What has to be declared first: declaration in a copybook, in an earlier and a later program, in a nested program; a name put together or replaced.
- An error that moves to an earlier statement, or an exception decided by a state left behind (SQL%ROWCOUNT, the last code): a program that runs a statement before it.
- Each statement that names a connection, or ends early (logged off, not connected): live, ended and unknown name, with and without another connection left; are the marks of the normal end set too?

### Text, formats, measurement
- A decision by the first word of a text (block or table operation): a statement behind it, INSERT ... EXEC, within DECLARE CURSOR, a text whose beginning is unknown; a scan of a select list also looks for UNION, INTERSECT, MINUS and WITH.
- The session formats changed by a comment before ALTER SESSION, EXECUTE IMMEDIATE or a database procedure; both character sets of the database; optimizer levels where a conversion is concerned.
- A shared function changed for Oracle also serves ODBC (OpenESQL) and Db2: what they send and accept; a rule moved from the statement to the look searches every early refusal by `uses.<field>`, also the ODBC and database files.
- A new error of a FETCH: message, guide line, test, what the next FETCH does; "measured" names the probe and its line, checked against every line of the probe file; each error number is measured for the form itself and looked up in every Database Error Messages book in `reference/` before "no page gives an error code"; a new refusal is tried on the vendor's example programs and their error handler.
- A message with two texts (the statement and what it executes) masks and cuts each; a message with one text for a database and one for answers needs a test for each; SQLCODE and SQLSTATE beside every warning; DESCRIBE shows SQLCODE beside the count, with another value before.
- A value that now comes back meets every point about returned values; a refusal tries the forms our own messages and guide tell to write; a release limit is tested with the numbers `release_of` gives, on both sides; a rule on the characters of a text also gets bytes that are not ASCII.

## Rules, directives, grammar

### Words, tokens, format
- A new keyword or word in a grammar place: an item with that name alone, after NOT, qualified, with a reference modification, in a dialect that does not reserve it, and every alternative of `sourceUnit`; a guard (`%not`) added: which words does the helper take where they are ordinary names?
- A word looked for beside a node or among tokens: a comment line, a line number, a break, a literal with an escaped delimiter, a PICTURE symbol or reserved word, a word in the other meaning of a character (`:`, `:=`, `..`), forms without quotes; words with `_`, `#` or a digit first; a name cut at a digit.
- A token or field moved (a node becomes another; a fact read from the token, not its file or place): search every maker and reader of node and token, one level deeper too; a new kind of node: every sister list and end/start test; a unit found by its name: a contained unit with the same name, end markers in pairs.
- Text that is not COBOL or not read: comment-entry, NOTE, D line, columns 73-80, EXEC...END-EXEC (read through `text_of`, not `all_text`), COPY/REPLACE text, text left by REPLACE, skipped text (USE FOR DEBUGGING without the mode, IGNOREEXEC). Does a COPY, REPLACE, directive or word there still count, does a match before the place or a replacement that creates it count, and does each place that scans text split it as the lexer does?
- Format and columns: tabs (one character in IBM and GC, columns elsewhere), fixed and free, a line cut at column 72, no encoding set and data in another encoding, Shift_JIS, EUC, UTF-8, characters against bytes, U+3000 and form feed at a trim, `--preprocess`, a message naming columns also in free format.
- A rule by the place or extent in the source: text from a copybook inside the statement, a copybook copied twice where the first does not run and the second does, text between two programs with and without END PROGRAM, text before PROGRAM-ID and before a header (each section and paragraph of each division).

### Directives and rule files
- A directive that reverses or changes a rule: read both pages (statement and directive); disagreement is unsettled. A directive given without its value, in each release; a directive that counts from its place on between SELECT clauses; a directive about when something is computed needs a state where the value at change and use differ; a directive valid anywhere: every page with the same `$SET` line.
- A rule by the value of a rule file (`ByValue`, a byte, a number): which rule files extend it (ISO1985, GC+ layers), each a row and a place in the guide; a third value besides default and zero; a rule file that does not parse is no work done.
- A rule that depends on a release or version: the page of the first release named and the one before it, earlier base values, a release before the first page, a rule whose sentence only later editions have (row at the last release without it); a form added for one level read in the levels beside it.
- `%only` and `%except` warn only with `--strict`: a form a level does not have needs a refusal in lowering with a row; a syntax marked `%only` is tried in strict mode of every other dialect that takes it.

### Names, items, numbers
- A name and its scope: the page of the scope as well as that of the statement, with exceptions (recursive, COMMON, external name, contained, nested class or method, ENTRY); a name looked up around a statement also from the OBJECT method to CLASS-OBJECT and from a property; a name in an item, with another directive in the caller; a name that gets qualifiers: every option which counts or compares them.
- A rule on items: special registers in each size a directive gives them (RETURN-CODE, LINAGE-COUNTER, JSON-CODE, an index, XML registers); a constant of level 78; a literal H"nn"; a group, table, OCCURS DEPENDING ON count inside or outside; an item described by another (RENAMES, REDEFINES, LIKE, SAME AS, TYPE); a chain followed to its end (also into programs around); a start value for storage (object references, pointers, indexes, SQL handles).
- Numbers and pictures: a rule for numbers with decimals also integers whose quotient has decimals, a result rounded to an integer only in the message, a value below zero; each intermediate number (quotient, product, difference, a computed operand); edited items (alphanumeric, numeric, national; valid and invalid contents); a value beyond the digits the item holds in MOVE and comparison; zoned items, binary, packed, COMP-5(n), BINARY(n), COMP-X(n), signed COMP-6, NUMERIC SIGN IS LEADING; odd bytes of a number in SORT and MERGE keys.
- A function: a floating-point result (MAX, MIN, SUM, RANGE, REM, NUMVAL-F) follows the floating-point rounding rule wherever an integer is wanted; a function, subscript or LENGTH OF inside an operand is found by the walk.
- A rule on a function result (cut, rounding, digits): every place in Java that builds the result apart from `number_of_numbers` (`of_integers` for FRACTION-PART/SIGN/dates, `of_every` for ALL, `numbers.rs::exact` for arguments of approximate functions), and each way that refuses the function today (COMBINED-DATETIME in Java; SUM/RANGE ALL when largest*count >= 10^38).

### Matching, analysis, copies
- Matching by name, text or size: a name taken from a table of names (a synonym no row has is not impossible); a rule for a family (all binary usages, all statements) is run with each member; a phrase with several words in its diagram (BLANK LINE, NO BLANK LINE, BLANK SCREEN); a thing recognised by size, section or position: which other item has the same?
- A table of routines or functions asked by an analysis: under which condition each runs (dialect, Pro*COBOL, directive), and the name in an item instead of a literal.
- A rule with an exemption ("implicit", "in a file", only for X; a phrase around a name such as `converting`, `indicating`): each other statement and identifier that falls under its condition, the narrowest form and the program just outside of it.
- A walk over definitions, uses or names: one `seen` for the whole walk, a cycle and a long chain; every name that can occur in the data; a walk that looks at a place asks for its items (subscript, reference modification, OCCURS DEPENDING ON); a branch of a match or a `None` arm is a line of the table; the item which the name with qualifiers means, not every item of that name.
- A rule with a list of phrases that hold statements: each exception with a jump as its only way out; where control can go lists every jump (GO TO, ALTER, EXIT SECTION, EXEC, declaratives, falling through); a range THRU whose last name is a section with paragraphs, and the section alone; a rule on an exit or handler: LABEL and PROGRAM each, also from inside the exit.
- A rule copied into Java (pure Java, no JNI): ids, registry, `differences.tsv` and case files carry their own copy and change with the Rust one; a check added to a helper lists every phrase that calls it; an argument without BY (default from the page, header of the called method); a routine interface (name in an item, lower case, trailing spaces, RETURNING given, RETURN-CODE before and after, too few, too many, short parameters); an item after RETURNING has two forms in Micro Focus, try each statement on both.

## Tools and tests

### Rows and tests
- Is each row tested in every way it claims (run, compiled, Java, check, lint, graph): a call of that way in its test for each statement of the row; a "no, not yet" names its refusal words, compared, so a crash cannot pass; a skipped test (missing file, missing compiler) is not the only test of a row; the marks of a case are compared with its row by a script.
- Does the test fail without the fix (run once against old code)? Each row's program is in the repository and tied to its row both ways; two rows with the same statement expect the same; a defect row holds today's output byte for byte and goes red for a crash too; a row does not show storage whose contents the page calls unpredictable.
- Does the test go red for one word too many (a false warning, a second time), not only for a missing one? A row that says "nothing is told" or "told once" proves it.
- Did the tests run at the scope the change needs: the changed cases, file or table, `COBALTITE_THREE_WAYS` for a new source, the whole `three_ways` binary when a corpus or count changed, golden full and NIST full for grammar, preprocessor or core; does the log show the counts, no `Skipped`, no `error:|overflow|signal`?

### Corpora, scripts, comparisons
- A test file with new programs adds them to every corpus (`three_ways`, analysis tests, any dialect); a program under tests/compile also runs `flow_trace`; a new `java`/`javac` runs `unit_test every_jvm`; `Changed-results` names its test, not a dialect; `results.tsv` is replaced only by a batch.
- A script or tool that judges results: feed it a missing result, an empty one, one with 0 tests, a crash, a time-out, a refusal, a tree not tested; each must be red or a no. A comparison counts what it skips; a mutation that removes the partner itself must fail; a tool reports failure for a missing file, an empty output, a crashed program.
- A check that compares with a recorded list or a line of known differences: who may change the list, what is missing or varies; the next valid edge of the same shape is tried; a list that may only get shorter.
- A list joined by name and scope with another list, or put into another order (arguments by position: DFHEIBLK, DFHCOMMAREA, RETURNING, OMITTED): who else counts it by position? Who reads it by `is_some` or length?
- A stage that counts words before COPY or REPLACE sees the rest of the COPY line twice or text inside pseudo-text and REPLACE: what does it count there?
- A command or tool that removes or overwrites (`--index`, `--coverage=`, journal, manifest, a benchmark, the formatter): only names this run can write; a file of the user under such a name; nothing written before a later refusal; a bug fixed in it: what does it write now?
- A help text, list of commands or options, message or format number: check each against the program both ways; search the tests for a raised format number; run `design_cases` after a row or its words change; a panic with an index: compute the number from the source before correcting.
- A check that walks all tokens of a program (comment entries, AUTHOR and the text after PROGRAM-ID, embedded languages, pictures, literals, COPY/REPLACE text): each has a valid look-alike that still runs.
- A test for Windows: does its helper set platform = unix? Is there a row for Windows rules as well as UNIX, and what a READ gives under each reading?

### Controls, batches, whole runs
- A rule that excuses a difference (a commit can switch it off: marker, hand-written line, the tool's own advice): a control where the real loss is still found; each exemption tried as a branch would use it.
- A stand-in program in a script test that ignores a call: is the failure of that call still tested? A selection by key tried with a second item behind the first and a new phrase whose last word is old.
- Two tasks of a batch touch one rule or file: compare their rows for the same program and the same tables before the join. A red test "of the base" is red on main or only on a join tree with an earlier state; a "not supported" example is not what another task of the batch implements.
- A design in several commits: each row's program runs at that commit and is still green after the last; a patch stack becomes several commits, each compiles with its tests alone.
- A "whole" run samples: `three_ways`, golden and NIST take a sample unless `COBALTITE_GOLDEN=full`; grep for `Skipped` and the per-dialect counts in the log; a red test after a merge runs the whole file `tests/three_ways.rs` without `--exact`.
