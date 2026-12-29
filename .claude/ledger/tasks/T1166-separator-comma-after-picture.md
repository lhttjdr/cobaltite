---
id: T1166
title: PICTURE followed by the separator comma or semicolon: the comma is taken into the picture
short: PIC 后的分隔逗号被当成图形
state: running
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-t1166-comma
branch: t1166-comma
depends: [T1157]
claims: []
progress: 30
batch: 298
---

## Brief

Tried on 2026-12-30 with the binary of 296 in MF, IBM, ISO:1985 and GC: `01 X PIC 99, VALUE 5.` refused (numeric-edited), in MF it runs as an edited item; `PIC S99, COMP` and `PIC X(3), VALUE "AB"` refused in all four; `PIC S99, VALUE 5` crashes in MF (moves.rs:227). With a semicolon it is right. A comma followed by a space is a separator (HRLHLHCLANU904), a comma inside the string belongs to the picture (`9,999`).

## Design

The rule, its steps, pages and limits: `design/data-descriptions.md`, "Where a PICTURE ends"; the formatter: `design/format-lint.md`, section 5. Cases: DAT-580 to 596, FML-120 to 123. Only on branch `t1166-comma`. Here is what the coder has to do besides.

### Code

1. `crates/cobaltite-core/src/decimal_comma.rs`: field `commas_end_pictures`; `crates/cobaltite-core/src/parse.rs`: `Parse::commas_end_pictures()` beside `sign_starts_literal()`; `crates/cobaltite-grammars/src/decimal_comma.rs`: set for `GC`. Both parsers (`cobaltite-parser/src/parser.rs`, `cobaltite-backend/src/parser.rs`) go through `decimal_comma_of`: nothing to do there.
2. `crates/cobaltite-grammars/src/base.rs`, `pictureString`: steps 1 to 3 of the page. Its comment cites HRLHLHCLANU904 and the probe.
3. `apps/cobaltite-cli/src/format.rs`, `space_between` and its two callers (`reflow` and the layout of a sentence).
4. No change in semantics, ir, interp, llvm, java, lint or graph.

### Tests

- `apps/cobaltite-cli/tests/data_cases.txt`: one program for each DAT row, in free format, `--- options --dialect ...` where the row names a dialect; `--- items` with the lengths for DAT-580 (A=2 B=2 C=3 D=4 E=3 F=2 H=1 I=2 J=4 K=4 L=2). The expected results were seen on main with semicolons in place of the commas (580 to 585, 587 to 590, 593), so a difference is a fault of the code. DAT-591 and 592 were seen only in part (`9,999,;`, and `99..` with VALUE in front: 06, 03).
- `crates/cobaltite-parser/tests/dialects.rs`, `a_comma_ends_a_picture_hrlhlhclanu904`: source and text of the `pictureString`:
  - `PIC 99, VALUE 5` for no dialect, MF, IBM, ILE, GC, ISO:1985, RM, ACU, FUJITSU, HITACHI, TANDEM: `99`; the two tables of the page for no dialect, IBM, TANDEM and GC;
  - fixed format: `PIC 9(1),` with the comma in column 72, with VALUE in the next line, and with text in columns 73 to 80: `9(1)`; the same with a continued line `-    999`: `9(1),999`;
  - `PIC 99,*> text`; `PIC, 99, VALUE 5`; `PIC X(5), VARYING` of Pro*COBOL (VARYING stays in the clause); `PIC L(10), DEPENDING ON N` (GC);
  - an entry of the File, Local-Storage, Linkage, Report and Screen Section (`PIC 99, FROM N`, `PIC X(3), USING X, HIGHLIGHT`), and of a prototype;
  - with preprocessing: `COPY` with `PIC :P:, :V:.` and `==:P:== BY ==99==`; `PIC :P: :V:.` and `BY ==99,==`; `REPLACE ==99== BY ==9(3)==` with `PIC 99, VALUE 5`: `99`, `99`, `9(3)`.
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
- **Refused now:** `PIC 99, VALUE "05,"`, as `a number needs a numeric VALUE`. Write `VALUE 5`.
- **Without a space,** as in `PIC 99,VALUE 5`, the comma is a part of the picture, and the program is refused.
- **GnuCOBOL** takes off up to two commas (`PIC 99,, VALUE 5`), as cobc 3.2 does, and refuses `PIC 99., VALUE "12."`.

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
- **现在会被拒绝：** `PIC 99, VALUE "05,"`，消息是 `a number needs a numeric VALUE`。请写 `VALUE 5`。
- **没有空格时，** 例如 `PIC 99,VALUE 5`，逗号属于图形，程序被拒绝。
- **GnuCOBOL** 最多去掉两个逗号（`PIC 99,, VALUE 5`），与 cobc 3.2 相同，并拒绝 `PIC 99., VALUE "12."`。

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
- **拒否されるもの：** `PIC 99, VALUE "05,"`。メッセージは `a number needs a numeric VALUE` です。`VALUE 5` と書いてください。
- **空白がない場合、** たとえば `PIC 99,VALUE 5` では、コンマは文字列の一部で、プログラムは拒否されます。
- **GnuCOBOL** では cobc 3.2 と同じくコンマを 2 つまで取り除き（`PIC 99,, VALUE 5`）、`PIC 99., VALUE "12."` を拒否します。

## Log

- 2026-12-30 01:08 Design written and committed on t1166-comma; tried with the binary of main and cobc 3.2 (probe in design/probes/comma-after-picture).

## Time

- 2026-12-30 00:52 → 2026-12-30 01:09 internal-designer (design)

## Result

## Notes for others

- T1157: with this in, a comma at the end of `pictureString` is always an insertion character. The sentence "One `,` at the end is always left out before the picture is asked" (design/data-descriptions.md, BLANK WHEN ZERO) and its code have to go, or `PIC S99,.` is not told. DAT-473 stays right.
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
