---
id: T0965
title: Micro Focus - valid literals and operators which are refused
short: MF 有效的字面量和运算符被拒绝
state: merged
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0965-t0974
branch: t0965-t0974
depends: []
claims: [Cobol.kg, crates/cobaltite-ir]
progress: 100
batch: 294
---

## Brief

Control literal `c"\n…"` (8kfo6_Dgq24rHRNIhKKfRg, 12.0); SUPPRESS WHEN ALL (fhmisc, SE 4.0 SP2); EXIT PROGRAM RETURNING a pointer (HRLHLHEXAM04); EXHIBIT NAMED (HRLHLHPDF906); `< >` with a space (fhfsha). TIME-OUT AFTER is in screens.md as not yet. Split it if one of them is large. PIC 999v999 shown as `000.010` (127OAG…): look for a second example before anything is changed. Evidence and program of each: /home/demo/.cobaltite/patches/examples/micro-focus.tsv and the task file of T0950. Try each on the newest build first (T0950 used an older one).

## Log

- 2026-12-29 06:55 Written, not compiled, not committed; waits for a machine. Case table design/cases/mf-literals.tsv (MFL-001 to 026).
- X"0": HRLHLHCLANU014F001 itself allows an odd number for MF ("may be odd", box MF); message 1080 gives the zero before the digits. The warning is DAT012 of check and lint, not of run. DIALECT"ACU": zero after the digits (BKRFRFSTRCRF2.1.2.2).
- o"52": refused; the pages on literals have none, only those on managed COBOL. The web was not searched (no browser in this session).
- To run: core; parser (micro_focus, diagrams); semantics; interp; ir; lint; cli compile, lint; java micro_focus; rules (design_cases, every_form, manual_pages, docs_contents); golden full; NIST; diagram overview; precheck.
- 2026-12-29 09:03 Review 1 done, not compiled. UDT062 (escape sequence with CHARSET"EBCDIC"), UDT063 (c""), UDT064 (o"52"), refused at every level; `check` gives UDT064 with the pages; `without_literals` skips an escaped character; CURRENCY SIGN takes a control literal, as the page allows it; one octal record, and a record for the two other points (local pages only, the web was not searched for them). Rows MFL-027 to 030. Patch: ~/.cobaltite/patches/batch294/t0965.patch on 6392beb6e; precheck.py text: nothing found.
- To run besides the list above: java unspecified (the rows of Unspecified.java were made by a script), rules unspecified, interp currency_signs, semantics rm_dialect_tests.
- 2026-12-29 10:02 Compiled and tested on a pool machine; new rule types.odd-hexadecimal-digits (MF) instead of a question for the dialect. Commit f01c9be8a in t0965-t0974 on 6392beb6e. golden full, core, parser, semantics, interp, ir, lint, rules; java markup, micro_focus, unspecified; cli compile, lint: pass; precheck of 6413924f5 against 6392beb6e: ok (NIST not run).
- 2026-12-29 12:48 PM: closed, in main with f01c9be8a.

## Time

- 2026-12-29 06:47 → 2026-12-29 06:55 grammar-engineer/runtime-engineer
- 2026-12-29 08:53 → 2026-12-29 09:03 runtime-engineer (T0974 in it)
- 2026-12-29 09:26 → 2026-12-29 10:02 runtime-engineer (with the other tasks of the tree)

## Result

Control literals, odd hexadecimal digits, `< >` for Micro Focus; `o"52"` refused with its pages (UDT064). Commit f01c9be8a, tested.

Affected: a program with a data item `O` right before a literal, `DISPLAY O"52"`, ran (shown with a build of 2026-12-29: 252) and is refused now; docs/using/literals.md (en, zh, ja) with a tested example. New remark DAT012 of check and lint at `X"0"`. All the other forms were refused before.

## Notes for others

## Notes for others (pm, 2026-12-29 05:39)
Second round of T0950: all rows in ~/.cobaltite/patches/examples/micro-focus.tsv (column 7 = expected result); list of the 12.0 pages in visual-cobol-12.0-pages.lst beside it. Pages cited by a test must be mirrored to reference/ first. Added: JSON with items after OCCURS DEPENDING ON; x"0" with warning 1080; EXHIBIT NAMED qualified; CURRENCY SIGN with PICTURE SYMBOL Q; JSON WITH DETAIL; ASSIGN TO DISK FROM data-name.

## Split (pm, 2026-12-29 06:47)
T0965 keeps literals and operators: c"\n…", x"0" with warning 1080, `< >`, o"52". Statements: T0988. JSON after OCCURS DEPENDING ON: T0989. SUPPRESS WHEN ALL: T0990. TIME-OUT AFTER: T0991.
- 2026-12-29 07:05 pm: web searched for o"52": no page of native COBOL has it; the refusal stands (docs/evidence/micro-focus.md, 45f639019, now in batch 293).

## Review 1 (RETURN)

First review by reading only: nothing compiled or run. For both tasks I read the whole diff and the untracked files. The Result of both task files is empty, so "Affected" is still to be written there.

**T0974 (`#` in JSON and XML names): PASS, on condition that it compiles and its tests run.**
- The rule is as on the three 11.0 pages. It sits at one place (`element` in markup.rs), so run, compiled programs and Java get the same name; Java also includes the same test file.
- A NAME literal with `#` in XML was refused before this change, so that is no new effect. UXJ013 for a name with xml has its level test in unspecified.rs. The guide has old, new and remedy in en, zh and ja, with a test.
- Minor 1: design/json-xml-names.md should link the record `#mf-hash-in-names` of batch293 (docs/evidence/micro-focus.md). It says a name begins with **one** `#`, so no page has `##a`; the decision "one goes" is our reading and should say so.
- Minor 2: the same record takes `#1st` as a valid name, while the design says it is not read as one name. The PM should make that a task if none has it.

**T0965 (literals, `< >`): RETURN, 4 points.** Files are in /home/demo/Workspaces/koopa-rs-t0965-mf-literals.
1. **`check` gives a wrong reason for `o"52"`.** The grammar now makes it an `octalLiteral` for MF, but crates/cobaltite-semantics/src/resolve.rs:402 was not changed. MF has no `hp-octal-literals`, so `check` says "uncertain: ... as the rules do not tell whether there are such literals", under the ID for HP COBOL, without the page. The test covers only the lowering, and both messages contain its text "not supported: the octal literal". Correct resolve.rs, test `check`, and compare the page ID in the message.
2. **Refusals which no page settles are neither registered nor in the inventory:** an escape sequence with CHARSET"EBCDIC" and the empty `c""` (operands.rs:567). MFL-011 and 012 say themselves that the page is silent. design.md wants a point, tested at the default and at another level. docs/unspecified-inventory.tsv is unchanged; `o"52"` needs a row there too.
3. **An escaped delimiter is not known to `without_literals`** (crates/cobaltite-semantics/src/constant_expressions.rs:489). In `VALUE c"\"W1\""` the literal ends for it at the first `\"`, so W1 counts as a name. If W1 is a level 78 constant without a known value (UDT047, 048, 059), the valid item is refused. Needs the rule of the token split, and a row.
4. **The octal search is recorded twice.** batch293 already has `#mf-octal-literals`; this branch adds `#mf-octal-literal`. Drop the new section and point the design and the three compatibility pages to the one in batch293. That record also has `O#52` of the ACUCOBOL-GT syntax.

Agreed: Table 1 of the control literals, the zero before the digits (message 1080, Japanese emsynt) and after them with ACU, `< >` as in fhfsha, DAT012 (free in main and batch293), and the docs in three languages.
Minor: the docs say a control literal goes "wherever an alphanumeric literal can be", but CURRENCY SIGN IS `c"x"` is refused (`currency_literal`, build.rs:2462). Correct the sentence or the code.

Not checked: syntax diagrams and golden effects of the grammar change, `every_form`, MFL-020 against its ACU page.
