---
id: T1157
title: MOVE to a signed or binary item with BLANK WHEN ZERO panics (PIC S99, PIC 99 COMP)
short: BLANK WHEN ZERO：带符号或二进制数字项 MOVE 时崩溃
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1157-blank
branch: t1157-blank
depends: []
claims: []
progress: 25
batch: 297
---

## Brief

Tried on 296: 01 X PIC S99 BLANK WHEN ZERO, MOVE 0 TO X panics at crates/cobaltite-runtime/src/moves.rs:227 (copy_from_slice) in MF, IBM, GC; PIC 99 COMP the same in MF and GC (IBM shows spaces). Study by pages: what each dialect says of the clause with S or COMP (refuse or meaning), all receivers (MOVE, INITIALIZE, arithmetic, READ INTO), run, compiled, Java. See studies/T1063.md.

## Design

The rule, its order, place, words and pages: `design/data-descriptions.md`, section "BLANK WHEN ZERO", on branch `t1157-blank`. The cases: `design/cases/data-descriptions.tsv` DAT-430 to 450, with DAT-074 and DAT-109. Here is only what the coder has to do.

### The three proofs of the study (section 8), read and tried

| No. | Result |
| --- | --- |
| 2 USAGE of a group | Holds. `build.rs` `item()` sets `usage` from `own_usage`, the group or the parent item when the entry is made; tried through two levels (`grp2`), COMP and COMP-3 |
| 3, 4, 5 reached and told once | Items: a copy has `copy_of`, an item with a type has no clause node of its own, so the entry with the clause is told alone, used or not. LINKAGE and prototypes are items; `pictures_of_groups` tells the same way for the Linkage Section of an `IS EXTERNAL` program of MF today and stops the run. But that function is called only under `dataDivision`: the new one has to stand at the end of the build. Reports and screens are no items: second pass over the tree |
| 6 NCHAR and unknown USAGE | Left out by order 2 and by "known" in order 5. NCHAR has its refusal and test (`micro_focus_dbcs.rs`, HRLHLHEDBC0O); an unknown USAGE is refused by the layout |

### Code

1. `crates/cobaltite-semantics/src/ids.rs`, behind `DATA_BWZ_STAR`: `DATA_BLANK_WHEN_ZERO = "check.data.blank-when-zero", "BLANK WHEN ZERO of a group, or of an item which is not an unsigned number of USAGE DISPLAY nor numeric-edited"`.
2. `crates/cobaltite-rules/src/lib.rs`, behind `page_of_one_value`: `pub fn page_of_blank_when_zero(&self, is_for_sign: bool) -> Option<&'static str>`, by the first part of `syntax`, with the table of the page.
3. `crates/cobaltite-semantics/src/build.rs`: `blank_when_zero_of_no_number(&mut self, division: Option<&Rc<Tree>>)`, called after `p.record_areas(unit)`. Collect first, then `issue`, as in `pictures_of_groups`. `blank_when_zero_with_star` stays where it is and so comes first (order 1).
4. Nothing in ir, runtime, java. No fallback in `moves.rs`.

### Tests

- `apps/cobaltite-cli/tests/data_cases.txt`: one program for each of DAT-430 to 450, in free format like the others, with `--- options --dialect …` for IBM, GC, RM, ISO:1985. A refused one ends with `DISPLAY "RAN" STOP RUN.`, has `status stops`, `graph n/a`, `--- out` empty and `--- told` with the words of the row. DAT-447 begins with `$SET COMP"DISPLAY"`. DAT-441 has no other item; DAT-442 is program P `IS EXTERNAL` with `PROCEDURE DIVISION USING X.`, then M.
- DAT-074 and DAT-109: all marks `wrong` become `yes`, `--- told` `is not DISPLAY` and `is neither numeric nor numeric-edited`; their rows become `refused`.
- Rows when the tests are there: marks `yes`, test `apps/cobaltite-cli/tests/data_cases.rs::data_cases`, state `refused`, or `ok` for DAT-446 to 450.
- `crates/cobaltite-semantics/tests/options.rs`, `blank_when_zero_of_no_number_hrlhlhpdf404`: whole texts and `Certainty::Sure`, at the clause, once each:
  - order 3 to 6 for MF, IBM, GnuCOBOL, RM, ISO:1985, and with Fujitsu, Hitachi (no brackets) and ACUCOBOL-GT order 6;
  - once: a type used by two items; a type with a group; SAME AS (GC); a contained program;
  - `01 X USAGE T BLANK WHEN ZERO` with T `PIC S99` (MF): only `check.types.refused`; with IBM, where that one is unsure, both;
  - `PIC **9 COMP BLANK WHEN ZERO` with NOBWZSTAR: only `check.data.bwz-star`;
  - `PIC X(5) VARYING BLANK WHEN ZERO` of Pro*COBOL: order 3;
  - report and screen: S, X; none for a screen group with the clause, nor for a report entry without PICTURE;
  - none: `PIC 99`, `9V99`, `99PP`, `+99`, `99DB`, `$$9`, `PIC 99 NATIONAL` (IBM), `PIC 9(4) DISPLAY` in a COMP group, `USAGE FOO-BAR`, `USAGE NCHAR` with NCHAR.
- `cobaltite lint` tells what `check` tells: one line in the same test file is not needed; the `check` mark of the rows covers it.
- The guide: `the_guide_on_numbers_hrlhlhpdfa02` in `arithmetic_cases.rs` takes three blocks more behind `digits`: `blank, blank_message, blank_remedy`. The first is refused in every way with nothing shown and has the message; the third shows `[  -12]` and `[     ]`.
- Selected runs: `COBALTITE_CASES` does not know `data_cases`; run `--test data_cases -- --exact data_cases rows_and_programs`, `-p cobaltite-semantics --test options`, `--test arithmetic_cases the_guide_on_numbers_hrlhlhpdfa02`, `-p cobaltite-rules --test design_cases --test manual_pages`, and what `tests-for.py` names.

### Docs (en, zh, ja in the same commit)

1. `docs/using/json.md`, behind `check.data.bwz-star`:
   - en `BLANK WHEN ZERO of a group, or of an item which is not an unsigned number of USAGE DISPLAY nor numeric-edited` (as in `ids.rs`)
   - zh `组项的 BLANK WHEN ZERO，或既不是 USAGE DISPLAY 的无符号数字项、也不是数字编辑项的 BLANK WHEN ZERO`
   - ja `集団項目の BLANK WHEN ZERO、または USAGE DISPLAY の符号なし数字項目でも数字編集項目でもない項目の BLANK WHEN ZERO`
2. `docs/using/numbers.md`, table "Older versions and now", behind the row of `BLANK WHEN ZERO` with `*`:
   - en `` | `BLANK WHEN ZERO` of a number with `S` (also `SIGN SEPARATE`), of `COMP`, `COMP-3` and every other `USAGE` which is not `DISPLAY`, of a picture such as `X(3)`, and of a group | crashed at the first value which was stored, or showed `S05` for 5 and for -5; ran where nothing was stored, for `X(3)` and for a group, where the clause did nothing | [refused before the run](#blank-when-zero-with-a-sign-or-a-usage), for every dialect | ``
   - zh `` | 带 `S` 的数字项（包括 `SIGN SEPARATE`）、`COMP`、`COMP-3` 及其他不是 `DISPLAY` 的 `USAGE`、`X(3)` 之类的图像，以及组项的 `BLANK WHEN ZERO` | 第一次存入值时崩溃，或者把 5 和 -5 都显示为 `S05`；没有存入值时能运行；对 `X(3)` 和组项该子句不起作用 | 在任何方言下都[在运行之前被拒绝](#带符号或带-usage-的-blank-when-zero) | ``
   - ja `` | `S` の付いた数字項目（`SIGN SEPARATE` も）、`COMP`、`COMP-3` など `DISPLAY` でない `USAGE` の項目、`X(3)` のような PICTURE の項目、集団項目の `BLANK WHEN ZERO` | 最初に値を入れたときに異常終了するか、5 も -5 も `S05` と表示した。値を入れなければ動いた。`X(3)` と集団項目では句は働かなかった | どの方言でも[実行前に拒否される](#符号や-usage-のある-blank-when-zero) | ``
3. `docs/using/numbers.md`, a new last section, the three code blocks the same in all languages:
   - en `## BLANK WHEN ZERO with a sign or a USAGE`. "**`BLANK WHEN ZERO` is only for a number without `S` which is `DISPLAY`, and for a numeric-edited item** (HRLHLHPDF404, HRLHLHPDF40Q). Everything else is refused before the run, in every dialect. This program is refused:" [1] "with the message" [2] "Take the clause away from the number, and show the number through an item with an edited picture:" [3] "It shows `[  -12]` and `[     ]`." Then the list: "`-(4)9` and `-9(4)` show the sign and are one byte longer than `S9(4)`: if the item is in a record, its layout changes. A number which is never negative needs only `S` taken away." / "In a `COMP` group give the item `USAGE DISPLAY`." / "Of a group, give the clause to each number in it." / "RM/COBOL: the compile option S, with which the sign is a trailing `+`, is not supported yet; write `9(4)+`."
   - zh `## 带符号或带 USAGE 的 BLANK WHEN ZERO`. "**`BLANK WHEN ZERO` 只能用于不带 `S` 的 `DISPLAY` 数字项和数字编辑项**（HRLHLHPDF404、HRLHLHPDF40Q）。其他情况在任何方言下都在运行之前被拒绝。下面的程序被拒绝：" [1] "消息为" [2] "请去掉数字项的该子句，用带编辑图像的项来显示这个数：" [3] "它显示 `[  -12]` 和 `[     ]`。" 列表："`-(4)9` 和 `-9(4)` 显示符号，比 `S9(4)` 多一个字节：如果该项在记录中，记录的布局会改变。从不为负的数只需去掉 `S`。" / "在 `COMP` 组中，请给该项写上 `USAGE DISPLAY`。" / "对于组项，请把该子句写在其中的每个数字项上。" / "RM/COBOL：编译选项 S（符号成为末尾的 `+`）尚不支持；请写 `9(4)+`。"
   - ja `## 符号や USAGE のある BLANK WHEN ZERO`. "**`BLANK WHEN ZERO` を書けるのは、`S` のない `DISPLAY` の数字項目と数字編集項目だけです**（HRLHLHPDF404、HRLHLHPDF40Q）。それ以外は、どの方言でも実行前に拒否されます。次のプログラムは拒否されます。" [1] "メッセージは次のとおりです。" [2] "数の項目から句を取り、編集用の PICTURE の項目で表示します。" [3] "`[  -12]` と `[     ]` を表示します。" 一覧："`-(4)9` と `-9(4)` は符号を示し、`S9(4)` より 1 バイト長くなります。レコードの中の項目では、レコードの配置が変わります。負にならない数は `S` を取るだけで済みます。" / "`COMP` の集団の中では、項目に `USAGE DISPLAY` を書きます。" / "集団項目では、その中の数の項目それぞれに句を書きます。" / "RM/COBOL：符号を末尾の `+` にするコンパイルオプション S は、まだサポートしていません。`9(4)+` と書いてください。"
   - Blocks (fixed format, as the others of the page):

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BLANKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(4) COMP BLANK WHEN ZERO.
       PROCEDURE DIVISION.
           MOVE -12 TO AMOUNT
           DISPLAY AMOUNT
           GOBACK.
```

```text
AMOUNT cannot have BLANK WHEN ZERO, as its USAGE, its own or that of a group around it, is not DISPLAY
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BLANKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(4) COMP VALUE -12.
       01 SHOWN PIC -(4)9 BLANK WHEN ZERO.
       PROCEDURE DIVISION.
           MOVE AMOUNT TO SHOWN
           DISPLAY "[" SHOWN "]"
           MOVE 0 TO AMOUNT
           MOVE AMOUNT TO SHOWN
           DISPLAY "[" SHOWN "]"
           GOBACK.
```

4. `docs/dialects/compatibility/README.md` (three languages), behind the bullet of `VALUE 1 1`: the rule in one sentence with the pages of the design, link to the guide section, and "Not yet: the compile option S of RM/COBOL".

### Programs which change

- Refused now and ran: these forms where nothing was stored in the item (MF, IBM, RM; GC and ISO:1985 panicked at the first value), SIGN SEPARATE, 99 COMP of IBM, COMP of RM, COMP-1, INDEX, POINTER, a picture which is no number, a group. The others panicked.
- In the repository: only DAT-074 and DAT-109 (a scan over `crates`, `apps`, `testdata`, `tools`, `docs`, the Pro*COBOL samples and Personal COBOL 1.1; one-line entries). Commit message: `Changed-results:` lines for them if `results_of_run` names them.

## Log
- 2026-12-30 PM: decided on studies/T1157.md: refused before the run in all dialects, one place in semantics; all four cases here; S refused in OS/VS and ISO 1985 too; RM compile option S refused as "not yet". Small: the three proofs for the checker are done by the design and its review.
- 2026-12-30 00:27 design: section Design, `design/data-descriptions.md`, 21 rows DAT-430 to 450; programs tried: ~/.cobaltite/scratch-moved/t1157-design (run and check of the binary of 2026-12-29 23:43, cobc 3.2). Commit ea752cbf4.

## Time

- 2026-12-30 00:16 → 2026-12-30 00:27 internal-designer

## Result

## Notes for others

## Review 1 (RETURN)

T1157 design ea752cbf4: **RETURN**. S and USAGE are grounded on the pages read (MF 404/40Q/40G/0212, IBM 6.4 p. 195 and 6.5, RM 12, X3.23, FCD 2001, Fujitsu, ACU; cobc measured). Points, most severe first:
1. **The refusal does not stop the panic.** The first values are computed inside the lowering, which goes on after a Sure issue. Tried with another Sure issue in front (`01 Q PIC X. 05 Q1 PIC X.`): S99 with the clause still panics in GC and ISO:1985 (`cleared_value`; `java` in GC too), MF with `VALUE 7` or COMP `VALUE 7` (`initial_value_of`), a GC screen (`describe_screens`). DAT-432 and 434 would stay red with "nothing in ir". Say where the lowering stops or skips; add rows MF S99 VALUE, MF COMP VALUE, GC screen S99.
2. **Groups of reports and screens still pass without a word.** `01 D TYPE DETAIL … BLANK WHEN ZERO` runs in MF, IBM and ISO:1985; a screen group runs in GC. cobc refuses both ("group item … cannot have"), yet the Refusals table says groups are refused in every dialect. Only the MF screen group differs (HRLHLHPDF501, in found.md); it needs at least a word.
3. **An item without PICTURE is not always told by the layout.** `01 X VALUE "ABC" BLANK WHEN ZERO` runs in MF, GC and ISO:1985, and `check` is silent in MF and GC. MF implies PIC X(3) (HRLHLHPDF402), so order 4 should count. Row missing; cobc refuses it too.
4. **Remedies.** Orders 3, 4 and 5 name none in the message, only order 6 does. The guide has none for X pictures, COMP-1, INDEX and POINTER.
5. **The guide row is wrong about what ran.** It says other USAGEs crashed or showed `S05`, and ran only where nothing was stored. With a value stored, COMP-1 (MF, IBM, ISO:1985), INDEX and POINTER (MF, IBM, ISO:1985), 99 COMP (IBM, RM) and 9(4) COMP (RM) ran. Reports and screens are not named as places.
6. **Two messages for one item.** MF screen S99 without SEPARATE also gets "not supported: a number with a sign on the screen, unless the sign is SEPARATE" (`screens.rs:997`), whose remedy the new rule refuses. By reading, IBM TYPE with the clause gives two as well (your test list says "both"), against "told once".
7. **ISO:1985 with S** is unsettled by the page's own words (FCD 2001, PDF 851), and the study made no web search. `design.md` and `evidence.md` ask for the search, then a registered point. Do that, or record the PM's exception in the design.
8. **Page table has gaps.** ILE and TANDEM are dialects of `check` without a line; Hitachi is told as Sure though the study found no page. Say Sure, Unsure or nothing for each.
Outside the task: `PIC SZZ9` panics even without the clause (GC at start; with the clause MF and IBM at MOVE); cobc: "Z … cannot follow S".
Not tried: compiled programs, the valid rows DAT-446 to 450. My `find /` for cobc was blocked by the auto mode check (it would have reached the excluded private folder); I used the mise cobc instead. Trials: /tmp/claude-1000/s/124976812947/scratchpad/t1157rev/ (d/sure.cbl, d/surev.cbl, d/surec.cbl, d/sures.cbl, b/s6.cbl, b/r2.cbl, d/val.cbl).
