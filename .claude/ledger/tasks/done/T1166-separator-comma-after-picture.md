---
id: T1166
title: PICTURE followed by the separator comma or semicolon: the comma is taken into the picture
short: PIC 后的分隔逗号被当成图形
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-comma298
branch: comma298
depends: [T1157]
claims: []
progress: 100
batch: 297
commits: [5d44eeff6, 5c6f9e4da, 1a1d342a4, 89497fb48]
updated: 2026-12-30 05:28
---

## Brief

Tried on 2026-12-30 with the binary of 296 in MF, IBM, ISO:1985 and GC: `01 X PIC 99, VALUE 5.` refused (numeric-edited), in MF it runs as an edited item; `PIC S99, COMP` and `PIC X(3), VALUE "AB"` refused in all four; `PIC S99, VALUE 5` crashes in MF (moves.rs:227). With a semicolon it is right. A comma followed by a space is a separator (HRLHLHCLANU904), a comma inside the string belongs to the picture (`9,999`).

## Design

The rule, its steps, pages and limits: `design/data-descriptions.md`, "Where a PICTURE ends"; the formatter: `design/format-lint.md`, section 5. Cases: DAT-580 to 599 and 640 to 662, FML-120 to 123. T1157 is merged before this code: steps 3 and 7 change what it brought, so they are done on a tree which has it. Only on branch `t1166-comma`. Here is what the coder has to do besides.

### Code

1. `crates/cobaltite-core/src/decimal_comma.rs`: `enum PictureEnd` and the field `picture_end`; `crates/cobaltite-core/src/parse.rs`: `Parse::picture_end()` beside `sign_starts_literal()`; `crates/cobaltite-grammars/src/decimal_comma.rs`: set by the dialect. Both parsers (`cobaltite-parser/src/parser.rs`, `cobaltite-backend/src/parser.rs`) go through `decimal_comma_of`: nothing to do there.
2. `crates/cobaltite-grammars/src/base.rs`, `pictureString`: steps 1 to 4 of the page. Its comment cites HRLHLHCLANU904, Enterprise COBOL 6.4 LR p. 794 and the probe.
3. `crates/cobaltite-semantics/src/number_clauses.rs`: `without_comma` and its two calls go. `picture.rs` gets `string_of` and `is_before_a_space`, and the readers named in "A space before the period" call it.
4. `crates/cobaltite-semantics/src/build.rs`: `space_before_the_period`, called behind `blank_when_zero_with_star`.
5. The point `UDT076`: `crates/cobaltite-rules/unspecified/data.toml` with name `unspecified.data.space-before-period-of-picture`, class `unknown`, scope `ISO, HITACHI`, what `whether a comma or a period at the end of a picture belongs to it when spaces stand between it and the period of the entry`, searched `docs/evidence/README.md#picture-space-before-period` and the pages of the design, `values = ["symbol"]`, `[UDT076.unguaranteed]` with `value = "symbol"` and why `the list of changes of ISO/IEC FCD 1989:2001, item 101, allows the spaces`; `cobaltite-java/src/Unspecified.java`; `docs/unspecified-inventory.tsv`; `docs/unspecified-behaviour.md` in three languages; the entry in `docs/evidence/README.md`.
6. `apps/cobaltite-cli/src/format.rs`, `space_between` and its two callers (`reflow` and the layout of a sentence).
7. `design/data-descriptions.md`: the bullet "A comma at the end of the picture" of BLANK WHEN ZERO and the Known limit "A comma behind a picture, as in `PIC S99, COMP`" of T1157 go.
8. In ir only `Lowerer::picture` (`reports.rs`), which reports and screens use: it reads by `string_of`. No change in interp, llvm, java, lint or graph.

**The search for UDT076** (for the evidence entry): ISO/IEC FCD 1989:2001, the draft of 2009, the FCD of 2010, Enterprise COBOL 6.4 and 6.5, COBOL2002 拡張仕様編. The web, searched by the PM: IBM lists the space as implemented (rlstdim); an unofficial copy of a later standard has "immediately (without an intervening separator space)", as the FCD of 2010. Neither settles it.

### Tests

- `apps/cobaltite-cli/tests/data_cases.txt`: one program for each DAT row, in free format, `--- options --dialect ...` where the row names a dialect, `--format FIXED` for DAT-649 and 650 (the last `--format` counts; the function `graph` has to take it as it takes `--dialect`), `--encoding Shift_JIS` for DAT-646, `--preprocess` for DAT-656; `--- items` with the lengths for DAT-580 (A=2 B=2 C=3 D=4 E=3 F=2 H=1 I=2 J=4 K=4 L=2). The expected results were seen on main with semicolons in place of the commas (580 to 585, 587 to 590, 593), so a difference is a fault of the code. DAT-640 and 641 have a function of their own, `a_space_before_the_period_udt076`, with `--dialect ISO:2002 --rules ISO1985`, both levels, in the three ways, as `analyze` does not take the rules; DAT-642 is in `options.rs`. DAT-645 is `unsettled`: its test pins what is taken today. DAT-654 and 655 are `defect` without a test: they are the comma lost at the end of pseudo-text, a task of its own. DAT-591 and 592 were seen only in part (`9,999,;`, and `99..` with VALUE in front: 06, 03).
- `crates/cobaltite-parser/tests/dialects.rs`, `a_comma_ends_a_picture_hrlhlhclanu904`: source and text of the `pictureString`:
  - `PIC 99, VALUE 5` for no dialect, MF, IBM, ILE, GC, ISO:1985, RM, ACU, FUJITSU, HITACHI, TANDEM: `99`; the two tables of the page for no dialect, IBM, TANDEM and GC; step 2 (`99, .`, `99. .`, the period in the next line, a comment between) for each dialect: `99,` and `99.` for IBM, HITACHI, ISO:2002, ISO:2014, else `99`; `99;VALUE 5` for each: `99`; a tab; U+3000 for MF, IBM, GC;
  - fixed format: `PIC 9(1),` with the comma in column 72, with VALUE in the next line, and with text in columns 73 to 80: `9(1)`; the same with a continued line `-    999`: `9(1),999`;
  - `PIC 99,*> text`; `PIC, 99, VALUE 5`; `PIC X(5), VARYING` of Pro*COBOL (VARYING stays in the clause); `PIC L(10), DEPENDING ON N` (GC);
  - an entry of the File, Local-Storage, Linkage, Report and Screen Section (`PIC 99, FROM N`, `PIC X(3), USING X, HIGHLIGHT`), and of a prototype;
  - with preprocessing: `COPY` with `PIC :P:, :V:.` and `==:P:== BY ==99==`; `REPLACE ==99== BY ==9(3)==` with `PIC 99, VALUE 5`: `99`, `9(3)`. Not `BY ==99,==` with more text behind it: that gives `99` whether the comma is lost or not.
- `crates/cobaltite-semantics/tests/options.rs`: in `blank_when_zero_of_no_number_hrlhlhpdf404` `PIC S99, COMP` has no issue at all now, and `PIC S99,.` has order 0 (`the picture S99, of X has S`); UDT076 for ISO:2002 and HITACHI at both levels, DAT-658, 659 and 661 are in the function of DAT-640; `--, .` asks the point for ISO:2002; with place and whole words for the comma and the period, `9(N), .` with a constant N, in an item, a report and a screen entry; none for IBM, MF and ISO:1985.
- `apps/cobaltite-cli/tests/format.rs`: FML-120 to 123 in one test, for MF.
- The guide: `the_guide_on_other_results` (`arithmetic_cases.rs`) takes two blocks more behind `used` (`comma, parts`) and the lines `("MF", "PARTS", ...)`, IBM and GC. The page's other tests look for their programs by name or from the end, and stay.
- No existing test expects the old cut. Searched for a picture with a comma or period before a blank or semicolon: `testdata/koopa`, `../koopa/testsuite` (only a comment in OBIC2A.CBL), the tests of crates and apps (`issues.rs`, TAGGED.CPY, compares the text of the entry, which is the same). Java Koopa has the old cut (`CobolBaseGrammar.java`, `pictureString`), but none of its samples shows it: no line in a list of differences, none of `Changed-results`. Grammar change: golden full is for the batch.

### Who is affected

| Program | Before | Now |
| --- | --- | --- |
| a number VALUE behind the comma: MF | ran, the item edited and one byte longer (`05,`); with S a crash | the number |
| the same: IBM, GC, ISO:1985, RM | refused | runs |
| X, S or a USAGE of numbers with the comma | refused | runs |
| an edited picture, or 9 and V without a number VALUE, with the comma, every dialect | ran, one byte longer, with a comma at the end | the item without it; groups and records are shorter |
| `9,99,` with DECIMAL-POINT IS COMMA | refused | runs |
| GC: `99,, VALUE`, `9,999,, VALUE`, `99,; VALUE` | one or two commas too many, or refused | as cobc |
| `99.; VALUE "12."` | not understood | runs; GC as before |
| `PIC 99, VALUE "05,"` and a MOVE which counts on the edited item | ran | refused: a number needs a numeric VALUE |
| an edited item whose VALUE has the comma too: `PIC 9,999, VALUE "1,234,"`, MF, IBM, GC, ISO:1985 | ran | refused: the VALUE is longer than the item. Write `VALUE "1,234"` |
| IBM: `PIC 99. .` | the item without the period, 2 bytes | with it, 3 bytes and edited, so its group and record are one byte longer; `X(3). .`, `S99. .`, `9.99. .` stay |
| IBM, ISO from 2002 on, Hitachi: `PIC X(3), .`, `PIC S99, .` | refused, or one byte longer | run, without the comma |
| `PIC 99, .` (every dialect but IBM and the next row) | 3 bytes | 2 bytes; IBM stays at 3 |
| ISO from 2002 on, Hitachi: `PIC 99, .`, `PIC 99. .`, valid with the symbol | taken | `UDT076`, refused by default |
| GC: U+3000 behind the picture | taken as a space | refused, as by cobc |
| GC: `99., VALUE "12."` | ran | refused, as by cobc |

### Guide: `docs/using/other-results.md`, en, zh, ja

One row at the end of the table, and one section before "Numbers and names which the description does not tell". The two code blocks are the same in the three languages.

English, row:

`| All dialects: [a comma and a space behind a PICTURE](#a-comma-behind-a-picture), as in `+"`PIC 99, VALUE 5`"+` | The comma was a part of the picture: the item was edited and one byte longer, or the program was refused | The comma is a separator | Compile and translate again; write files again whose records have such an item |`

English, section:

## A comma behind a PICTURE

**A comma with a space or the end of the line behind it ends the picture and is no part of it.** So `PIC 99, VALUE 5` is a number of two digits. An earlier Cobaltite took the comma into the picture, so the item was edited and one byte longer, and so were its group and its record. The rule is that of every dialect (Micro Focus: HRLHLHCLANU904; Enterprise COBOL 6.4 Language Reference, p. 50).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PART.
          05 PART-COUNT PIC 99, VALUE 5.
          05 PART-PRICE PIC 9,999, VALUE "1,234".
          05 PART-SHELF PIC 99,.
       PROCEDURE DIVISION.
           MOVE 7 TO PART-SHELF.
           DISPLAY PART "/".
           GOBACK.
```

It shows this, where an earlier Cobaltite had `05,1,234 07,/` with Micro Focus and refused the program with the other dialects:

```text
051,23407,/
```

- **Files:** a record with such an item is shorter now. Write the file again, or describe the old one with the comma in the picture.
- **To keep the comma in the item,** put the clause at the end of the entry with the period right behind the comma, as `PART-SHELF` has it.
- **Refused now:**
  - `PIC 99, VALUE "05,"`, as `a number needs a numeric VALUE`. Write `VALUE 5`.
  - `PIC 9,999, VALUE "1,234,"`, as `the VALUE is longer than the item`. Write `VALUE "1,234"`.
- **A space between the comma and the period of the entry,** as in `PIC 99, .`: the comma is a separator. With IBM it belongs to the picture, and so does the first period of `PIC 99. .` (Language Reference, p. 794), if the picture is valid with it. So with IBM an item with `PIC 99. .` and its record are one byte longer now: write the file again, or take out one period. With ISO from 2002 on and Hitachi the program is refused (`UDT076`): write `PIC 99,.` or `PIC 99.`
- **Without a space,** as in `PIC 99,VALUE 5`, the comma is a part of the picture, and the program is refused.
- **GnuCOBOL** takes off up to two commas (`PIC 99,, VALUE 5`), as cobc 3.2 does, and refuses `PIC 99., VALUE "12."` and a double-byte space right behind a picture.

Chinese, row:

`| 所有方言：[PICTURE 后面跟着逗号和空格](#picture-后面的逗号)，例如 `+"`PIC 99, VALUE 5`"+` | 逗号被当成图形的一部分：该项成为编辑项并多出一个字节，或者程序被拒绝 | 逗号是分隔符 | 重新编译和翻译；记录中含有这种项的文件要重新写出 |`

Chinese, section:

## PICTURE 后面的逗号

**逗号后面是空格或行尾时，图形到逗号之前结束，逗号不属于图形。** 所以 `PIC 99, VALUE 5` 是两位数字。以前的 Cobaltite 把逗号算进图形，该项就成了编辑项，多出一个字节，它所在的组和记录也随之变长。这条规则适用于每种方言（Micro Focus：HRLHLHCLANU904；Enterprise COBOL 6.4 Language Reference，第 50 页）。

(program)

程序显示如下。以前的 Cobaltite 在 Micro Focus 下显示 `05,1,234 07,/`，在其他方言下拒绝该程序：

(result)

- **文件：** 含有这种项的记录现在变短了。请重新写出文件，或者在描述旧文件时把逗号写进图形。
- **要在项中保留逗号，** 请把该子句放在描述项的末尾，逗号后面紧跟句点，如 `PART-SHELF`。
- **现在会被拒绝：**
  - `PIC 99, VALUE "05,"`，消息是 `a number needs a numeric VALUE`。请写 `VALUE 5`。
  - `PIC 9,999, VALUE "1,234,"`，消息是 `the VALUE is longer than the item`。请写 `VALUE "1,234"`。
- **逗号与描述项末尾的句点之间有空格时，** 例如 `PIC 99, .`，逗号是分隔符。在 IBM 方言下它属于图形，`PIC 99. .` 的第一个句点也是如此（Language Reference，第 794 页），前提是图形带上该符号仍然有效。因此在 IBM 方言下，`PIC 99. .` 的项及其记录现在多一个字节：请重新写出文件，或者去掉一个句点。在 ISO 2002 及以后的标准和 Hitachi 方言下，程序被拒绝（`UDT076`）：请写 `PIC 99,.` 或 `PIC 99.`
- **没有空格时，** 例如 `PIC 99,VALUE 5`，逗号属于图形，程序被拒绝。
- **GnuCOBOL** 最多去掉两个逗号（`PIC 99,, VALUE 5`），与 cobc 3.2 相同，并拒绝 `PIC 99., VALUE "12."` 以及紧跟在图形后面的全角空格。

Japanese, row:

`| すべての方言：[PICTURE の後のコンマと空白](#picture-の後のコンマ)。例：`+"`PIC 99, VALUE 5`"+` | コンマが文字列の一部になり、項目は 1 バイト長い編集項目になるか、プログラムが拒否された | コンマは分離符 | コンパイルと変換をやり直す。この項目を含むレコードのファイルは書き直す |`

Japanese, section:

## PICTURE の後のコンマ

**後に空白か行の終わりが続くコンマは PICTURE 文字列を終わらせ、文字列には含まれません。** したがって `PIC 99, VALUE 5` は 2 桁の数字です。以前の Cobaltite はコンマを文字列に含めたため、項目は 1 バイト長い編集項目になり、その集団とレコードも長くなりました。この規則はどの方言でも同じです（Micro Focus：HRLHLHCLANU904、Enterprise COBOL 6.4 Language Reference、50 ページ）。

(program)

次のように表示します。以前の Cobaltite は Micro Focus では `05,1,234 07,/` と表示し、ほかの方言ではプログラムを拒否しました。

(result)

- **ファイル：** この項目を含むレコードは短くなりました。ファイルを書き直すか、古いファイルの記述ではコンマを文字列に含めてください。
- **項目にコンマを残すには、** `PART-SHELF` のように句を記述項の最後に置き、コンマの直後に終止符を書きます。
- **拒否されるもの：**
  - `PIC 99, VALUE "05,"`。メッセージは `a number needs a numeric VALUE` です。`VALUE 5` と書いてください。
  - `PIC 9,999, VALUE "1,234,"`。メッセージは `the VALUE is longer than the item` です。`VALUE "1,234"` と書いてください。
- **コンマと記述項の終止符の間に空白がある場合、** たとえば `PIC 99, .` では、コンマは分離符です。IBM では文字列の一部で、`PIC 99. .` の最初の終止符も同じです（Language Reference、794 ページ）。ただし、その記号を含めて文字列が正しい場合に限ります。そのため IBM では `PIC 99. .` の項目とそのレコードが 1 バイト長くなります。ファイルを書き直すか、終止符を 1 つ取り除いてください。ISO 2002 以降と Hitachi ではプログラムは拒否されます（`UDT076`）。`PIC 99,.` か `PIC 99.` と書いてください。
- **空白がない場合、** たとえば `PIC 99,VALUE 5` では、コンマは文字列の一部で、プログラムは拒否されます。
- **GnuCOBOL** では cobc 3.2 と同じくコンマを 2 つまで取り除き（`PIC 99,, VALUE 5`）、`PIC 99., VALUE "12."` と、文字列の直後の全角空白を拒否します。

## Log

- 2026-12-30 03:04 runtime-engineer: return 1 of the code review worked in, 89497fb48: UDT076 by the dialect of the source (`Rules::read_as`), constants by value, continuation, `backend.rs::a_comma_ends_a_picture_hrlhlhclanu904`, `behind`; rows DAT-663 to 666. Tests: backend, semantics, rules, interp whole, data_cases, java, cli as named: 2847 passed, 0 failed; text step of precheck ok. Not run again: golden, results_of_run, clippy.
- 2026-12-30 02:13 runtime-engineer: code, 41 programs, tests and docs written, t1157-blank (c5ff6e98f) merged (5d44eeff6). Gap of the design found by DAT-594: a source which is no program is read again as a copybook, without the dialect, so `99., VALUE "12."` of GC was taken; now both parsers give `PictureEnd` to every parse (`with_picture_end`). Suites with golden full running.
- 2026-12-30 01:45 runtime-engineer: code started on comma298 (fdb06b3fb).
- 2026-12-30 01:28 Return 3 worked in: CR, DB, a fixed trailing sign and P before the last symbol.
- 2026-12-30 01:26 Return 2 worked in: the symbol stays only in a valid picture, decided by `picture::string_of`; guide; T1157 first.
- 2026-12-30 01:22 Return 1 (eight points) worked in; decisions of the PM on IBM p. 794 and ISO from 2002 on (UDT076).
- 2026-12-30 01:08 Design written and committed on t1166-comma; tried with the binary of main and cobc 3.2 (probe in design/probes/comma-after-picture).

## Time

- 2026-12-30 00:52 → 2026-12-30 01:09 internal-designer (design)
- 2026-12-30 01:17 → 2026-12-30 01:22 internal-designer (design, return 1; the start is that of the first trial file)
- 2026-12-30 01:26 internal-designer (design, return 2; end, the start was not noted)
- 2026-12-30 01:45 → 2026-12-30 02:47 runtime-engineer (code; about 10 min of it for the review points of T1157) (62 min)
- 2026-12-30 02:51 → 2026-12-30 03:04 runtime-engineer (code review 1) (13 min)

## Result

- On `comma298`: 5d44eeff6 (merge of t1157-blank with c5ff6e98f), 5c6f9e4da (code, tests, docs), 1a1d342a4 (inventory line).
- Rows: `data_cases` runs DAT-580 to 599, 640, 641, 643, 644, 646 to 653, 656 to 662; DAT-642 in `options.rs::a_space_before_the_period_of_a_picture_udt076`; DAT-645 (`unsettled`) in `a_double_byte_space_behind_a_picture_hrlhlhclanu904`; FML-120 to 123 in `format.rs::a_space_beside_the_end_of_a_picture_hrlhlhclanu904`. DAT-654 and 655 stay `defect` without a test (T1167).
- Suites: core, grammars, parser, backend, semantics, rules, interp whole; cli and java as named; golden full: 3916 passed, 0 failed; golden 510 + 459 + 2 files, 0 differ. `results_of_run`: the 19 programs of T1157, none more. three_ways: 552 programs, 0 differ.
- Corrected in the design: `PictureEnd` is given to every parse and not with the decimal point (a source which is no program is read again as a copybook); FML-122: an entry keeps its lines. DAT-584: Java `not yet`, as it translates no RM/COBOL, so the row is `defect`.
- `PIC S99, .` in the test of T1157 was `PIC S99,.` by a slip of the test; both are tested now.
- Not run: NIST, whole three_ways, Oracle, MQ (batch).

## Notes for others

- Finding: `Picture::parse` accepts `99CR,`, `99CR.`, `99-,`, `99-.`, `99P,` (tried with IBM), which Enterprise COBOL 6.4 LR pp. 211 and 221 forbid. Not changed here.

- U+3000 as a space between words has no page for IBM, nor for MF with DBSPACE (the default). It is taken so in the whole source, not only behind a picture.
- `PIC S9,999 VALUE 5` (MF) and `PIC S99,.` with a number moved crash at moves.rs:227 without any separator comma: S in an edited picture, order 0 of T1157.


- 2026-12-30 PM: GC, `01 X PIC S99, .` (comma last in the entry) crashes too, with or without BLANK WHEN ZERO (review of T1157).

## Review 1 (RETURN)

T1166 design review (9df1b3989): **RETURN**. Trials: main's debug binary and cobc 3.2; nothing changed.
1. **Comma or period, space, then the closing period (`PIC 99, .`, `PIC 99. .`): the page speaks against "in every dialect".** Enterprise COBOL 6.4 LR p. 794 (also in 5.2 and 6.5) lists as implemented: "When the last symbol of a PICTURE character-string is a period or a comma, one or more spaces can precede the following separator period". The ISO FCD of 2001 has it too (p. 837, item 101), but its 13.16.38 rule 8 says "immediately". The FCD of 2010 forbids the space (p. 85, 8 d; p. 341). By p. 794 IBM can read `99,` (3 bytes); the design gives 2 without a word, and DAT-590 covers MF only. Settle it for IBM and ISO:2002 on, or make it a point of the policy, with rows. The Hitachi line ("ISO 2002 8.3.2 has the same rule") rests on the same text.
2. **"COPY and REPLACE need no change" is wrong.** `with_words_of` (`crates/cobaltite-parser/src/preprocessing/replacing.rs`, "Discard leading and trailing spaces") drops a comma at either end of pseudo-text. `REPLACE ==:P:== BY ==99,==` with `PIC :P:.` gives length 2 in MF, GC and IBM; cobc gives 3. `==9,9,==` gives 3, cobc 4; `PIC 99:P:.` with `==,==` gives 2, cobc 3; COPY REPLACING in GC gives 2, cobc 3. The planned test (`PIC :P: :V:.`) expects 99 either way and hides it. Correct it here, or name it as a limit with its own task, and add rows with the period right behind.
3. **Formatter: `PIC 99 ,VALUE 5` is not covered.** It runs today (length 2, cobc 2), but `format` joins it to `99,VALUE` and refuses with "this is a defect of the formatter". The new rule keeps the space only before `, ; .`, not before a word. Keep it when anything but a blank stands right behind the `,` or `.`; add a row.
4. **Programs that stop: a class is missing.** `PIC 9,999, VALUE "1,234,"` runs today in MF, IBM and GC. With the comma off it is refused as "the VALUE is longer than the item" (seen with `;`). The table, the guide and DAT-596 know only "a number needs a numeric VALUE", whose remedy `VALUE 5` does not fit. Add row, message and remedy (`VALUE "1,234"`). The refusal of `PIC 99, VALUE "05,"` itself is right (HRLHLHPDF40R).
5. **Code step 4, "No change in semantics", contradicts the removal of T1157's step.** To go: `without_comma` and its two calls (`crates/cobaltite-semantics/src/number_clauses.rs:32, 117, 165`), and in T1157's design/data-descriptions.md line 88 and the Known limit at line 153. Its test `options.rs:568` (`PIC S99, COMP`) allows LAYOUT_LENGTH issues and has to become strict. Make this a code step, with a row for `PIC S99,.` (S in an edited picture, then refused).
6. **The semicolon is not settled.** The pages make it a separator only before a space, yet `PIC 99;VALUE 5` runs in MF, IBM, GC and ISO:1985 (cobc too). The page says "semicolon" without this: name it as accepted, with reason or limit, and add a row.
7. **"White space" is not defined; the coder must guess.** Tab behind the comma: cobc 2, no row. U+3000: we take it as a blank in every dialect, cobc refuses it ("invalid PICTURE character"). Name both, with rows.
8. **Rows.** DAT-594 has no words of its message, so any syntax error passes. Column 72, continuation and `*>` are only parser tests, though cobc gives 2 / 5 / 2: give them rows and add them to the probe.
Checked and right: HRLHLHCLANU904, HRLHLHPDF40G, HRLHLHPDF205, IBM pp. 50 and 736, RM p. 27, HP 862332-003, X3.23; the GC table against the probe; DECIMAL-POINT IS COMMA by its page; no other picture reader found (SQL, CICS), and Hitachi USING is named; "write files again" is right. Not checked: ACU p. 2-8 beyond its separator rule, BS2000 rule 11. Size is fine.
Outside the task: `REPLACE ==99,== BY ==9(3)==` on `PIC 99,.` gives length 4, cobc 3 (same trimming, matching side).

## Review 2 (RETURN)

T1166 design review, round 3 (a8aaf4e2b): **RETURN**, one point; it belongs to point 1 of round 2.
1. **`string_of` asks `Picture::parse`, and that accepts pictures the page forbids.** Main's binary takes `99CR,`, `99CR.`, `99-,` and `99-.` as edited pictures without a word. Enterprise COBOL 6.4 LR p. 221: CR or DB "must occupy the rightmost two character positions", and a fixed + or - "must be the first or last character". So `PIC ZZ9CR. .` and `PIC ZZ9-. .` have one reading and run with IBM today (5 and 4 bytes). By the design the symbol would stay: one byte longer without a word, and UDT076 for ISO from 2002 on and Hitachi.
   To do: the test also counts the string as not valid if CR, DB or a fixed trailing + or - stands right before the last symbol; floating signs, as in `--,`, stay valid. `99P.` is accepted the same way: look up whether P may stand beside a decimal point, and say so. Rows: `ZZ9CR` and `ZZ9-`, each with `. .` and `, .`, for IBM and ISO:2002.
Everything else in the diff is right: the readers named are all there are that take a picture's text into an item (`build.rs`, `types.rs`, `number_clauses.rs`, `reports.rs`), DAT-657 to 659, the mixed blank with GC, T1157 merged first, and the guide with Hitachi and the longer IBM record in all three languages.

## Review 3 (RETURN)

T1166 code review (5c6f9e4da, 1a1d342a4): **RETURN**. Found by reading; points 1 and 2 come from the design, so it changes too.
1. **UDT076 asks the wrong dialect.** The parser goes by `--dialect`, but `space_before_period_of_picture_is_told` (`crates/cobaltite-rules/src/lib.rs:848`, used at `semantics/src/build.rs:442`) goes by the syntax of the rules, and `with_syntax` leaves that alone when the names differ. So `--dialect iso:2002 --rules IBM` takes `PIC 99, .` without a word, and `--dialect ibm --rules MF` (or ISO1985) refuses `PIC 99. .` with UDT076, although p. 794 settles it. Main's binary runs a plain program with each of these pairs. Decide by the dialect of the parse; add rows for both directions.
2. **`-(N), .` with a constant N = 3 loses its comma without a word** (ISO:2002, Hitachi). `can_end_with_symbol` (`semantics/src/picture.rs:152`) counts N as 1, so the floating sign looks fixed; `-(3), .` asks UDT076. Same for `+(N)`. Use the constant's value, or count 2. The tests have only `9(N)`.
3. **The desktop's own parser has no test.** Nothing in `crates/cobaltite-backend/tests` reaches `with_picture_end` (`backend/src/parser.rs:211`); without that line all stays green. Test GC, IBM and MF, program and copybook, without preprocessing.
4. **Continuation (minor).** `is_before_a_space` (`picture.rs:126`) takes any token in between for a space, also those skipped by a continuation. `PIC 99,` up to column 72 with `-    .` below has no space by the design's step 1, but gets UDT076 with ISO:2002. Add a row.
5. **Stale design (minor).** `design/format-lint.md:44` names `begins_digits`, which this commit removed; it is `behind` now.
**The two corrections are right:** `PictureEnd` for every parse (CobolParser and GrammarParser, `Kept` compares it), and FML-122.
**No fault found:** the cut and the GC table against the probe, all readers of a picture, IBM p. 794 with matching rules, DECIMAL-POINT IS COMMA, column 72, `*>`, tab, U+3000, EJECT and SQL INCLUDE before a period, formatter, guide and compatibility notes in en/zh/ja, inventory lines, parsing speed (by reading, not measured). Golden and Java Koopa: no list changed; the counts are the coder's.
**Outside the task:** nothing new. For `cases.md`: "a rule read in the parser by `--dialect` and in semantics by `Rules::syntax`: try `--rules` of another dialect".
- 2026-12-30 05:28 pm: pushed with the second part of batch 297 (cd678f834).
