# Cases that were missed before

Every line comes from a review return. Go through the common part and the part of your area when you write the case table; each line is a row, or "does not apply" with a reason. The PM adds a line for every new kind of miss.

## Common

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

## Files and locks

- Two descriptions (SELECT) of one file in one program; opened and closed in both orders; the INPUT one closed last.
- Two runs: reader and writer, two writers; the second run starts before or after the open; a run that is killed; a full disk; a lock file that cannot be made.
- The order in which locks are taken (no two orders), and what a failure in the middle leaves behind.
- Sequential, relative and indexed; fixed and variable; COMMIT, ROLLBACK, UNLOCK, STOP RUN, CANCEL.

## SQL and PL/SQL

- Both character sets of the database; optimizer levels when a conversion is concerned.
- Each error number measured for the form itself, not for its neighbour. "Measured" names the probe and its line.
- IN, OUT, IN OUT; arrays; indicators; the refusal names the argument that is wrong, not the first one of its type.
- SQLCA under its own name and as a copied or renamed item.

## Rules, directives, grammar

- `X` and `NOX`; without a value, with `()`, with `""`; as `$SET`, on the command line and in a directive file.
- A rule file is read by the program before the review: a file that does not parse is no work done.
- Which other rules use the grammar rule, and who reads the changed node: names, uses, flow, IR, Java, native, graph, lint, strict mode.

## Tools and tests

- The tool reports failure for a missing file, an empty output, a crashed program and a tree that is not the tested one.
- A test fails without the fix: it was run once against the old code.
