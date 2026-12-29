---
id: T0758
title: Pro*COBOL Java - an EXEC SQL statement longer than 65535 bytes of UTF-8 makes a Java literal that does not compile
short: 超长 SQL 的 Java 翻译
state: blocked
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0758-t1087
branch: t0758-t1087
size: S
estimate_h: 0.5
actual_min: 0
progress: 70
depends: [T0725]
---

## Brief

Found by reading in T0725 (tasks/T0725-java-json-xml-statements.md), not tested. T0725 split long literals for JSON and XML; do the same for SQL and PL/SQL text. First prove it with a test (a long PL/SQL block with kanji). Check other long literals too (VALUE, DISPLAY).

## Cases

| # | situation | expected | row |
|---|---|---|---|
| 1 | block of PL/SQL with kanji, over 65535 bytes | as a short one | PST-175 |
| 2 | query of ASCII over 65535 bytes | as a short one | PST-175 |
| 3 | DISPLAY of many literals, with an item between two long parts; VALUE ALL of 70000 and MOVE ALL, bytes over X"80" | as run | test texts_longer_than_a_constant_of_java |
| 4 | backslash and u in a literal of a statement (found by reading: the comment above the constant had it, which javac reads as a character) | as run | PST-176 |
| 5 | JSON and XML statements | as before, by the same function | records_with_many_items |

- 2026-12-29 11:21: pages looked up in the Programmer's Guide 10.2 PDF: 6-6 (EXECUTE ... END-EXEC) and 5-6 (selecting rows), test renamed `..._6_6`; the query has OR instead of an IN list of 9000.

## Time

- 2026-12-29 11:11 → 2026-12-29 11:13 runtime-engineer (code only)

## Log

- 2026-12-26 20:23 pm: created from the report of T0725.
- 2026-12-29 11:13 runtime-engineer: `quoted` and `quoted_text` make `String.join` of constants of at most 8000 bytes (encoded.rs, `Literals`), so every long text is covered; `case` labels stay literals, as a long one is no `case`. Uncommitted on 0657ed1d4, never compiled. To run: `-p cobaltite-java --test sql --test programs --test markup`, then the java suite, `-p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`, precheck 0657ed1d4. The proof that main fails: the new tests on main's code (stash the four files in src).

- 2026-12-29 11:38: review 1 worked in: the test expects `+0007`. DISPLAY, STRING and texts with repeated parts go through `concatenated` (encoded.rs): over 30000 characters of code they are `String.join` of groups, so that no recipe of javac passes 65535; test `literals_with_items_between_them_longer_than_a_constant_of_java`, row SRL-008. Now in the tree koopa-rs-t0758-t1087 (branch t0758-t1087); the commands of the run are in T1087's file.

## Review 1 (RETURN)

T0758: **RETURN** (one test that will be red; the code itself is fine). T1087: **PASS**, with notes.

Read only: neither tree was compiled and none of its tests ran. I ran small trials with the old main binary (without these changes) and with cobc 3.2. I found no compile error in either diff.

T0758 (/home/demo/Workspaces/koopa-rs-t0758-long-sql)

**Holds up**
1. `crates/cobaltite-java/tests/sql.rs`, `statements_longer_than_a_constant_of_java_6_6`: the first assertion expects `"00007\n"`, but it has to be `"+0007\n"`.
   - `N` is `PIC S9(4) COMP`, and `model_with` in the included `cases.rs` sets `Shown::Readable`.
   - The same helper with Pro*COBOL gives `"+0003\n"` for `I`, which has the same picture (`crates/cobaltite-interp/tests/sql/cases.rs:1162-1163`).
   - The test stops there, so its second half, the long query, is not reached. PST-175 names this test.

**Checked, nothing found**
- `Literals`: sizes, surrogate pairs kept together, and `\\` before `u`.
- `case` labels: `statements.rs:1594` falls back to IF for a `String.join`. Those in `calls.rs:402` and `objects.rs:731` are names, which are short.
- `\u` in the comment above a statement, and comments of the source (`comments.rs` already replaces it).
- The answer key `EXECUTE DECLARE ...`, and docs in en, zh and ja.

**Notes**
- `DISPLAY` or `STRING` with items between many long literals: my understanding is that javac puts all constants of one `+` into one recipe. Pieces of 8000 with items between them could then still pass 65535. This is a doubt, and only for very long statements.
- PST-175 and PST-176 say "not looked at" for compiled.

T1087 (/home/demo/Workspaces/koopa-rs-t1087-program-id)

**Nothing holds up**
- **Pages:** HRLHLHPDFX02 (ED 2.1 en) says "The content of the literal must follow the rules for formation of program-names". HRLHLHPDF902 gives entry names the same rules. Both support refusing `c"SUB\n"` and `x"00"`.
- **Effect told:** programs with those names ran before (tried with the old binary). `docs/using/calls.md` says so in en, zh and ja, with what to do.
- **Tests at the place:** PROGRAM-ID and ENTRY each have one for a control character and one for no character.
- **Look-alikes:** plain words such as `XSUB` or `CUST` are not taken as literals.
- **Expected output:** CALLS-381 and CALLS-384 give the expected output with the old binary when the prefixes are removed.

**Notes**
1. **Row numbers clash, to settle before the join.** CALLS-378 to 388 are also used, for other cases, in the worktrees of T0960, T0941, T0885 and T0886. They are free in batch294, which goes from 377 to 401. GRF-087/088 and PST-175/176 are free in batch294 and in all `koopa-rs-t*` worktrees.
2. **GC and IBM: run and graph now differ for `PROGRAM-ID. X"535542"`.**
   - The run takes the name SUB (`ir/entries.rs`, through `self.literal`). cobc 3.2 also calls it by `CALL "SUB"` (measured).
   - `characters_of` in `semantics/calls.rs` takes `X` only where the dialect has a library, so `Program::name`, graph and index keep `X"535542"`.
   - The graph was already like that; what is new is that the run finds the program. `design/calls.md` says both have the same name, which is true only for MF.
   - Either extend `characters_of` for GC or limit that sentence. There is no row for `X"…"` in GC; CALLS-388 covers only `Z`.
3. **GC and IBM: the new refusals cite Micro Focus pages.** cobc 3.2 also refuses `x"00"` ("name cannot be empty"), so the result is right for GC, but the source named is not.
4. **`docs/using/calls.md` names only the MF pages.** The changed names in GC and IBM (`Z"SUB"`, `X"535542"`) are not mentioned.

Proposed line for `cases.md`: "A new expected output in a test with a shared helper: compare it with an existing test of the same item and helper (sign, digits, `Shown::Readable`)."
