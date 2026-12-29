---
id: T1157
title: MOVE to a signed or binary item with BLANK WHEN ZERO panics (PIC S99, PIC 99 COMP)
short: BLANK WHEN ZERO：带符号或二进制数字项 MOVE 时崩溃
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1157-blank
branch: t1157-blank
depends: []
claims: []
progress: 100
batch: 297
actual_min: 79
commits: [006bdfa42, 9af34dde5, c5ff6e98f]
updated: 2026-12-30 03:13
---

## Brief

Tried on 296: 01 X PIC S99 BLANK WHEN ZERO, MOVE 0 TO X panics at crates/cobaltite-runtime/src/moves.rs:227 (copy_from_slice) in MF, IBM, GC; PIC 99 COMP the same in MF and GC (IBM shows spaces). Study by pages: what each dialect says of the clause with S or COMP (refuse or meaning), all receivers (MOVE, INITIALIZE, arithmetic, READ INTO), run, compiled, Java. See studies/T1063.md.

## Design

The rule, its order, place, words and pages: `design/data-descriptions.md`, section "BLANK WHEN ZERO", on branch `t1157-blank`. The cases: `design/cases/data-descriptions.tsv` DAT-430 to 475, with DAT-074 and DAT-109. Here is only what the coder has to do.

### The three proofs of the study (section 8), read and tried

| No. | Result |
| --- | --- |
| 2 USAGE of a group | Holds. `build.rs` `item()` sets `usage` from `own_usage`, the group or the parent item when the entry is made; tried through two levels (`grp2`), COMP and COMP-3 |
| 3, 4, 5 reached and told once | Items: a copy has `copy_of`, an item with a type has no clause node of its own, so the entry with the clause is told alone, used or not. LINKAGE and prototypes are items; `pictures_of_groups` tells the same way for the Linkage Section of an `IS EXTERNAL` program of MF today and stops the run. The new rule is called after the layout, for the picture which VALUE gives. Reports and screens are no items: second pass over the tree |
| 6 NCHAR and unknown USAGE | Left out by order 2 and by "known" in order 5. NCHAR has its refusal and test (`micro_focus_dbcs.rs`, HRLHLHEDBC0O); an unknown USAGE is refused by the layout |

### Code

1. `crates/cobaltite-semantics/src/ids.rs`, behind `DATA_BWZ_STAR`: `DATA_BLANK_WHEN_ZERO = "check.data.blank-when-zero", "BLANK WHEN ZERO of a group, or of an item which is not an unsigned number of USAGE DISPLAY nor numeric-edited"`. S beside other symbols has `DATA_PICTURE`.
2. `crates/cobaltite-rules/src/lib.rs`, behind `page_of_one_value`: `pub enum BlankWhenZero { Clause, Sign, EditedSign }` and `pub fn page_of_blank_when_zero(&self, which: BlankWhenZero) -> Option<&'static str>`, by the first part of `syntax`, with the page table of the design. For ISO:1985 and `Sign`: none, as the point is asked there first.
3. `crates/cobaltite-semantics/src/number_clauses.rs` (new), `check(p, tree)`, called in `analyze_by` directly behind `layout::compute(p, ...)`. Collect first, then `issue`, as in `pictures_of_groups`. `blank_when_zero_with_star` stays in `build.rs` and so comes first (order 1). In `Program::doubt` (`lib.rs`) issues with the ID `DATA_BLANK_WHEN_ZERO` are left as they are.
4. `crates/cobaltite-ir/src/lower.rs`, `lower_as`, behind the end for `NAMES_NUMBER_SIGN`: the end before a first value, as the design has it, with `prototypes::errors`, which leaves out `MOVES_NOT_INTEGER` from now on. Existing tests which expect the error of a statement beside a sure issue of `check.data.` or `check.types.` have to be split: search the tests for the words of these issues. No fallback in `moves.rs`, no guard in `cleared_value`, `initial_value_of`, `describe_screens`. Nothing in runtime and java but step 6.
5. `crates/cobaltite-ir/src/screens/gnucobol.rs`, `like_item_for_gnucobol`: the refusal of the clause for a number without PICTURE.
6. The point `UDT072`, as `UDT067` is made (no `values`, refused at every level):
   - `crates/cobaltite-rules/unspecified/data.toml`: name `unspecified.data.blank-when-zero-with-sign`, class `unknown`, scope `ISO`; what `whether an item with S in its picture can have BLANK WHEN ZERO in the standard of 1985`; searched `docs/evidence/README.md#blank-when-zero-with-sign: X3.23-1985, VI-22 and VI-30, and its amendments of 1989 and 1993 do not name S; ISO/IEC FCD 1989:2001, p. 829, says that the standard did not specify it, and forbids it from then on; the web in English and Japanese; ACUCOBOL-GT 9.2.5 (BKRFRFDATAS048) and isCOBOL 2020 R1 exclude S in rules of their own, COBOL85 V2.3 of BS2000 does not mention it`.
   - `cobaltite-java/src/Unspecified.java` (three lines), `docs/unspecified-inventory.tsv`, `docs/unspecified-behaviour.md` in three languages (table row and bullet).

### Tests

- `apps/cobaltite-cli/tests/data_cases.txt`: one program for each of DAT-430 to 475, in free format like the others, with `--- options --dialect ...` for IBM, GC, RM, ISO:1985. A refused one ends with `DISPLAY "RAN" STOP RUN.`, has `status stops`, `graph n/a`, `--- out` empty and `--- told` with the words of the row. DAT-447 begins with `$SET COMP"DISPLAY"`. DAT-441 has no other item; DAT-442 is program P `IS EXTERNAL` with `PROCEDURE DIVISION USING X.`, then M. DAT-466 has `--unspecified UDT072=unguaranteed`. DAT-454, 459 and 466 compare all that is told, as they are about one message.
- DAT-074 and DAT-109: all marks `wrong` become `yes`, `--- told` `is not DISPLAY` and `is neither numeric nor numeric-edited`; their rows become `refused`.
- Rows when the tests are there: marks `yes`, test `apps/cobaltite-cli/tests/data_cases.rs::data_cases`, state `refused`, or `ok` for DAT-446 to 450, 467, 468 and 473 to 475.
- `crates/cobaltite-semantics/tests/options.rs`, `blank_when_zero_of_no_number_hrlhlhpdf404`: whole texts, certainty and place, once each:
  - orders 0 and 3 to 6 for every line of the page table, `Unsure` for Hitachi (all) and TANDEM (order 6); NATIONAL refused for ILE and TANDEM, not for IBM; `UDT072` for ISO:1985;
  - once: a type used by two items; a type with a group; SAME AS (GC); a contained program;
  - a clause beside `TYPE T` or `USAGE T` with T `PIC S99` (MF, IBM, GC, ISO:1985): only the new issue; with T `PIC 99`: only `check.types.refused`;
  - `PIC **9 COMP BLANK WHEN ZERO` with NOBWZSTAR: only `check.data.bwz-star`; `PIC SZZ9 COMP` and `PIC X(3) COMP BLANK WHEN ZERO`: only `check.layout.length`;
  - `PIC X(5) VARYING BLANK WHEN ZERO` of Pro*COBOL: order 3;
  - ISO:1985: COMP, COMP-3, INDEX, POINTER and `VALUE "ABC"` with the clause, all `Sure`; `USAGE NOSUCH` with the clause: only the uncertain `check.layout.length`; RM with COMP-1: order 5 beside the uncertain length;
  - reports and screens: S, X, group, `SZZ9`; the MF screen group with and without a number which can get the clause; none for `VALUE "x"`, BELL and a line without items;
  - none: `PIC 99`, `9V99`, `99PP`, `+99`, `99DB`, `$$9`, `S9(4)V99`, `SPP9`, `S9PP` without the clause, `PIC S99, COMP` and `PIC S99, .` without the clause, `PIC 99, BLANK WHEN ZERO`, `PIC 99 NATIONAL` (IBM), `PIC 9(4) DISPLAY` in a COMP group, `USAGE NCHAR` with NCHAR.
- `crates/cobaltite-interp/tests/`, beside the other tests of refusals: `01 Q PIC X. 05 Q1 PIC X.` in front of `01 X PIC S99 BLANK WHEN ZERO` (GC) gives the two messages and no panic; a program with a sure data issue and `MOVE NOWHERE TO X` tells what `prototypes::errors` has; the same with `MOVE "1.5" TO N` (MF) tells nothing of that MOVE.
- The guide: `the_guide_on_numbers_hrlhlhpdfa02` in `arithmetic_cases.rs` takes three blocks more behind `digits`: `blank, blank_message, blank_remedy`. The first is refused in every way with nothing shown and has the message; the third shows `[  -12]` and `[     ]`. The list behind them is covered by DAT-436, 448, 458, 460, 465, 468, 469 and 475.
- Selected runs: `COBALTITE_CASES` does not know `data_cases`; run `--test data_cases -- --exact data_cases rows_and_programs`, `-p cobaltite-semantics --test options`, `--test arithmetic_cases the_guide_on_numbers_hrlhlhpdfa02`, `-p cobaltite-rules --test design_cases --test manual_pages`, the tests of the registry, and what `tests-for.py` names (`lower_as` reaches every refusal of a data description: `-p cobaltite-interp` once).

### Docs (en, zh, ja in the same commit)

1. `docs/using/json.md`, behind `check.data.bwz-star`:
   - en `BLANK WHEN ZERO of a group, or of an item which is not an unsigned number of USAGE DISPLAY nor numeric-edited` (as in `ids.rs`)
   - zh `组项的 BLANK WHEN ZERO，或既不是 USAGE DISPLAY 的无符号数字项、也不是数字编辑项的 BLANK WHEN ZERO`
   - ja `集団項目の BLANK WHEN ZERO、または USAGE DISPLAY の符号なし数字項目でも数字編集項目でもない項目の BLANK WHEN ZERO`
2. `docs/using/numbers.md`, table "Older versions and now", behind the row of `BLANK WHEN ZERO` with `*`, two rows:
   - en `` | `BLANK WHEN ZERO` of a number with `S` (also `SIGN SEPARATE`), of a `USAGE` which is not `DISPLAY`, of a picture such as `X(3)` (also by `VALUE "ABC"` without `PICTURE`), and of a group; in data items, reports and screens | crashed when a value was stored in a number with `S`, or in most binary and packed ones; with `SIGN SEPARATE` 5 and -5 both showed `S05`. Ran where nothing was stored, and for `COMP-1`, `INDEX`, `POINTER`, `X(3)` and groups, where the clause did nothing, and for short `COMP` items of IBM and RM/COBOL | [refused before the run](#blank-when-zero-with-a-sign-or-a-usage), for every dialect | ``
   - en `` | `PIC SZZ9`, `S9,999`, `S99CR`, `SX(3)`: `S` with other symbols than `9`, `V` and `P` | crashed at the first value, or ran where nothing was stored | [refused before the run](#blank-when-zero-with-a-sign-or-a-usage), for every dialect | ``
   - zh `` | 带 `S` 的数字项（包括 `SIGN SEPARATE`）、不是 `DISPLAY` 的 `USAGE`、`X(3)` 之类的图像（包括没有 `PICTURE`、只有 `VALUE "ABC"` 的项），以及组项的 `BLANK WHEN ZERO`；数据项、报表和屏幕都一样 | 向带 `S` 的数字项或大多数二进制、压缩十进制项存入值时崩溃；有 `SIGN SEPARATE` 时，5 和 -5 都显示为 `S05`。没有存入值时能运行；`COMP-1`、`INDEX`、`POINTER`、`X(3)` 和组项也能运行，但该子句不起作用；IBM 和 RM/COBOL 的短 `COMP` 项也能运行 | 在任何方言下都[在运行之前被拒绝](#带符号或带-usage-的-blank-when-zero) | ``
   - zh `` | `PIC SZZ9`、`S9,999`、`S99CR`、`SX(3)`：`S` 与 `9`、`V`、`P` 以外的符号同用 | 第一次存入值时崩溃，没有存入值时能运行 | 在任何方言下都[在运行之前被拒绝](#带符号或带-usage-的-blank-when-zero) | ``
   - ja `` | `S` の付いた数字項目（`SIGN SEPARATE` も）、`DISPLAY` でない `USAGE` の項目、`X(3)` のような PICTURE の項目（`PICTURE` がなく `VALUE "ABC"` だけの項目も）、集団項目の `BLANK WHEN ZERO`。データ項目、報告書、画面のどれでも | `S` の付いた項目や、たいていの 2 進・パック 10 進項目に値を入れると異常終了した。`SIGN SEPARATE` では 5 も -5 も `S05` と表示した。値を入れなければ動いた。`COMP-1`、`INDEX`、`POINTER`、`X(3)`、集団項目も動いたが、句は働かなかった。IBM と RM/COBOL の短い `COMP` 項目も動いた | どの方言でも[実行前に拒否される](#符号や-usage-のある-blank-when-zero) | ``
   - ja `` | `PIC SZZ9`、`S9,999`、`S99CR`、`SX(3)`：`9`、`V`、`P` 以外の記号と `S` | 最初に値を入れたときに異常終了した。値を入れなければ動いた | どの方言でも[実行前に拒否される](#符号や-usage-のある-blank-when-zero) | ``
3. `docs/using/numbers.md`, a new last section, the three code blocks the same in all languages:
   - en `## BLANK WHEN ZERO with a sign or a USAGE`. "**`BLANK WHEN ZERO` is only for a number without `S` which is `DISPLAY`, and for a numeric-edited item** (HRLHLHPDF404, HRLHLHPDF40Q). Everything else is refused before the run, in every dialect. This program is refused:" [1] "with the message" [2] "Take the clause away from the number, and show the number through an item with an edited picture:" [3] "It shows `[  -12]` and `[     ]`." Then the list: "`-(4)9` and `-9(4)` show the sign and are one byte longer than `S9(4)`: if the item is in a record, its layout changes. A number which is never negative needs only `S` taken away." / "In a `COMP` group give the item `USAGE DISPLAY`." / "Of a group, also of a report or a screen, give the clause to each number in it." / "`COMP-1` and `COMP-2`: move the item to one with an edited picture, such as `ZZ9.99 BLANK WHEN ZERO`." / "`INDEX`: `SET N TO X`, then move the number `N` to the edited item. `POINTER`: leave the clause out, as there is no number to show." / "A picture such as `X(3)`, or `VALUE "ABC"` without `PICTURE`: leave the clause out, or write the picture of a number, such as `ZZ9`." / "GnuCOBOL: a screen item which shows a number with `FROM` or `USING` and has no `PICTURE`: write the picture of the number." / "`PIC SZZ9` is refused also without the clause: write `-ZZ9` or `+ZZ9`." / "RM/COBOL: the compile option S, with which the sign is a trailing `+`, is not supported yet; write `9(4)+`."
   - zh `## 带符号或带 USAGE 的 BLANK WHEN ZERO`. "**`BLANK WHEN ZERO` 只能用于不带 `S` 的 `DISPLAY` 数字项和数字编辑项**（HRLHLHPDF404、HRLHLHPDF40Q）。其他情况在任何方言下都在运行之前被拒绝。下面的程序被拒绝：" [1] "消息为" [2] "请去掉数字项的该子句，用带编辑图像的项来显示这个数：" [3] "它显示 `[  -12]` 和 `[     ]`。" 列表："`-(4)9` 和 `-9(4)` 显示符号，比 `S9(4)` 多一个字节：如果该项在记录中，记录的布局会改变。从不为负的数只需去掉 `S`。" / "在 `COMP` 组中，请给该项写上 `USAGE DISPLAY`。" / "对于组项（包括报表和屏幕的组项），请把该子句写在其中的每个数字项上。" / "`COMP-1` 和 `COMP-2`：请把该项传送到带编辑图像的项，例如 `ZZ9.99 BLANK WHEN ZERO`。" / "`INDEX`：先 `SET N TO X`，再把数字项 `N` 传送到编辑项。`POINTER`：请去掉该子句，因为没有可显示的数。" / "`X(3)` 之类的图像，或没有 `PICTURE` 的 `VALUE "ABC"`：请去掉该子句，或写数字的图像，例如 `ZZ9`。" / "GnuCOBOL：用 `FROM` 或 `USING` 显示数字而没有 `PICTURE` 的屏幕项：请写上数字的图像。" / "`PIC SZZ9` 没有该子句也被拒绝：请写 `-ZZ9` 或 `+ZZ9`。" / "RM/COBOL：编译选项 S（符号成为末尾的 `+`）尚不支持；请写 `9(4)+`。"
   - ja `## 符号や USAGE のある BLANK WHEN ZERO`. "**`BLANK WHEN ZERO` を書けるのは、`S` のない `DISPLAY` の数字項目と数字編集項目だけです**（HRLHLHPDF404、HRLHLHPDF40Q）。それ以外は、どの方言でも実行前に拒否されます。次のプログラムは拒否されます。" [1] "メッセージは次のとおりです。" [2] "数の項目から句を取り、編集用の PICTURE の項目で表示します。" [3] "`[  -12]` と `[     ]` を表示します。" 一覧："`-(4)9` と `-9(4)` は符号を示し、`S9(4)` より 1 バイト長くなります。レコードの中の項目では、レコードの配置が変わります。負にならない数は `S` を取るだけで済みます。" / "`COMP` の集団の中では、項目に `USAGE DISPLAY` を書きます。" / "集団項目（報告書と画面の集団も）では、その中の数の項目それぞれに句を書きます。" / "`COMP-1` と `COMP-2`：`ZZ9.99 BLANK WHEN ZERO` のような編集用の PICTURE の項目に転記します。" / "`INDEX`：`SET N TO X` のあと、数字項目 `N` を編集項目に転記します。`POINTER`：表示する数がないので、句を取ります。" / "`X(3)` のような PICTURE や、`PICTURE` のない `VALUE "ABC"`：句を取るか、`ZZ9` のような数の PICTURE を書きます。" / "GnuCOBOL：`FROM` や `USING` で数を表示し、`PICTURE` のない画面項目：数の PICTURE を書きます。" / "`PIC SZZ9` は句がなくても拒否されます。`-ZZ9` か `+ZZ9` と書いてください。" / "RM/COBOL：符号を末尾の `+` にするコンパイルオプション S は、まだサポートしていません。`9(4)+` と書いてください。"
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
AMOUNT cannot have BLANK WHEN ZERO, as its USAGE, its own or that of a group around it, is not DISPLAY: show the number through an item with an edited picture, such as ZZ9 BLANK WHEN ZERO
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

4. `docs/dialects/compatibility/README.md` (three languages), behind the bullet of `VALUE 1 1`: the rule in one sentence with the pages of the design, link to the guide section, and "Not yet: the compile option S of RM/COBOL; the clause at a group of the Screen Section of Micro Focus". With ISO:1985 the link to `UDT072`.
5. `docs/evidence/README.md` (English only), a section `BLANK WHEN ZERO with S in the standard of 1985` with the anchor `blank-when-zero-with-sign`:
   - Question: can an item with S in its picture have the clause in COBOL 85?
   - `reference/iso`: X3.23-1985, VI-22, asks for a numeric or numeric-edited picture and USAGE DISPLAY and does not name S; VI-30 has no S among the symbols of a numeric-edited item. X3.23a-1989 and X3.23b-1993: nothing on it. ISO/IEC FCD 1989:2001, p. 829, item 34: the standard "did not specify whether" it was valid, which "may have led to different behavior across implementations"; forbidden from then on, by "an interpretation of the previous COBOL standard".
   - Web, English and Japanese, with curl (no browser and no search tool at hand; DuckDuckGo, Startpage and Mojeek gave no results, Bing nothing on it): FIPS 21-1 (X3.23-1974, page 11-14) has the rule of 1985 without S; cobol.co.jp (`z052-blankwhenzerobun`) says that a signed item cannot have the clause, without a dialect or a source; of X/Open COBOL (`009680799`) only the contents are there; the VSI COBOL Reference was not reachable. The text of the interpretation was not found.
   - Result: not settled, the point `UDT072`.

### Programs which change

- Refused now and ran: S with SIGN SEPARATE; S, COMP, COMP-3 and COMP-5 where nothing was stored (MF, IBM, RM); 99 COMP of IBM and RM and 9(4) COMP of RM; COMP-1, INDEX, POINTER (MF, IBM, ISO:1985); a picture which is no number, also by VALUE (MF, GC, ISO:1985); a group, also of a report or a screen; a group of the Screen Section of Micro Focus with a number in it; a screen item of GnuCOBOL which shows a number by FROM or USING without PICTURE, where the clause did nothing; S beside other symbols where nothing was stored. The others crashed.
- Told differently: a program with a sure issue of a data description or a type is told the errors of its statements only when that is corrected.
- In the repository: only DAT-074 and DAT-109 (a scan over `crates`, `apps`, `testdata`, `tools`, `docs`, the Pro*COBOL samples and Personal COBOL 1.1; one-line entries). Commit message: `Changed-results:` lines for them if `results_of_run` names them.

## Log
- 2026-12-30 01:53 runtime-engineer: return 1 of the code review worked in, c5ff6e98f, ready for its second look:
  1. `*`: compatibility README and guide (en, zh, ja) say that it is not refused yet outside Micro Focus; one line under Known limits.
  2. The guide row tells what `cobaltite java` did (`S05`; `PIC 99 COMP` refused by javac). 3. Row DAT-476, RM `9(4)+`: run, compiled and graph right, Java `not yet` (it translates no RM/COBOL).
  Tests: data_cases 5/5, docs and design 11/11, the guide 1/1.
- 2026-12-30 01:44 runtime-engineer: commits 006bdfa42 and the guide line on UDT072; precheck of 006bdfa42 ok; its one remark (UDT072 not in docs/using) is answered by the second commit.
- 2026-12-30 01:16 runtime-engineer: pages confirmed (IBM p. 218 = PDF 246, FCD 13.16.38.3 rule 12, ILE p. 188, BKRFRFDATAS041): no S among the symbols of a numeric-edited item. Code, 46 programs, tests, docs written; first runs green but for `--dialect IBM` in cobaltite.toml of the graph (lower case needed). Suites of tests-for.py running (r3).
- 2026-12-30 00:59 runtime-engineer: started the code from the passed design (011714e1e)
- 2026-12-30 PM: decided on studies/T1157.md: refused before the run in all dialects, one place in semantics; all four cases here; S refused in OS/VS and ISO 1985 too; RM compile option S refused as "not yet". Small: the three proofs for the checker are done by the design and its review.
- 2026-12-30 design, round 3: the four points of review 2; rows to DAT-475. Measured: screens of cobc 3.2 without PICTURE (`screen.out`). DAT-473 to 475 ran with run and in Java (binary of 2026-12-29 23:43), none compiled.
- 2026-12-30 design, round 2: the eight points of review 1 and S beside other symbols (`PIC SZZ9`: the pages forbid it, so it is in); rows to DAT-469, point UDT072. Programs tried with run and check of the binary of 2026-12-29 23:43 and cobc 3.2; DAT-467 and 468 also in Java; none compiled.
- 2026-12-30 00:27 design: section Design, `design/data-descriptions.md`, 21 rows DAT-430 to 450; programs tried: ~/.cobaltite/scratch-moved/t1157-design (run and check of the binary of 2026-12-29 23:43, cobc 3.2). Commit ea752cbf4.

## Time

- 2026-12-30 00:16 → 2026-12-30 00:27 internal-designer
- 2026-12-30 00:32 → 2026-12-30 00:51 internal-designer (round 2)
- 2026-12-30 00:54 → 2026-12-30 00:58 internal-designer (round 3)
- 2026-12-30 00:59 → 2026-12-30 01:44 runtime-engineer (45 min)

## Result

- Commits on `t1157-blank`: 006bdfa42 (code, tests, docs), then the guide line on UDT072 (docs only; docs tests and the guide test run again).
- Rows: DAT-430 to 475, 074, 109 by `data_cases` (415 programs, run, compiled, Java, check, graph); one message (DAT-454, 459, 466) by `one_message_of_blank_when_zero_with_sign_hrlhlhpdf404`; texts, pages, certainty by `blank_when_zero_of_no_number_hrlhlhpdf404`; end of the lowering by `wrong_data_description_ends_the_lowering`; the guide by `the_guide_on_numbers_hrlhlhpdfa02`.
- Suites of `tests-for.py` (rules, semantics, interp whole; java, cli, parser as named): two red, both tests of the old order of messages, changed as the design tells: `typedef.rs::usage_with_the_name_of_a_type` (a group type with the clause has the new message; the old one is now tested with the type of a number) and `pcw.rs::types_of_a_contained_program_lrclan` (only the type is told). Green after it.
- Slips of the design, corrected in it: `check(p)` without `tree` (not needed); a space at the end of the cell of DAT-434; the IDs of ACUCOBOL-GT are only in the function, as the table of editions has none of them.
- `results_of_run`: 19 programs changed; besides DAT-074 and 109 one IBM program of `typedef.rs` which ran is refused (the clause beside a group type), not in the list of the design. The other 16 were refused before and are told fewer errors.
- Not run: golden, NIST, whole three_ways, Oracle, MQ (batch).

## Notes for others

- 2026-12-30 00:55 PM: the search for ISO:1985 with S is enough. WebSearch, two queries: no text or interpretation of X3.23-1985 found; ACUCOBOL-GT 9.2.5 (BKRFRFDATAS048) and isCOBOL 2020 R1 exclude S in their own rules, Fujitsu BS2000 does not mention it. UDT072 stays, refused. The coder adds these places to its `searched`.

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

## Review 2 (RETURN)

T1157 design, round 2 (948681a8c): **RETURN**. Old points 2, 4, 5, 6 and 8 are closed; 1 and 3 are closed except for ISO:1985. Read and tried with the old binary; compiled programs not tried.
The end in `lower_as` stops no program that runs today: `Lowerer::check` (lower.rs:1360) already fails every sure issue except `check.moves.not-integer`. Commas are safe where a clause follows, and all semicolons.
1. **ISO:1985 still panics or runs for a USAGE.** Its storage rules are "open", so `analyze` compares with a second model without them, and `doubt` makes unsure what is missing there. In that model the length of COMP, COMP-5, INDEX, POINTER and `VALUE "ABC"` is not known (`layout` marks them `0!`), so your rule skips the item ("left to that message"). By reading, the new issue then becomes unsure and nothing stops. Today `PIC 9(4) COMP BLANK WHEN ZERO` panics there; INDEX, POINTER and VALUE run, yet the task file lists them as refused. The same happens now to `TYPE T` with the clause: "uncertain … (if rules hold …)", then the panic. Say how the issue stays sure (skip only for a wrong picture, not for an unknown size; also the picture by VALUE). Add ISO rows for COMP, INDEX and VALUE.
2. **`PIC S99, .` would be refused.** The comma is left out only if another clause follows. With the comma last in the entry, order 0 tells "the picture S99, has S". cobc accepts `01 X PIC S99, .`, and it runs today in MF and IBM when nothing is stored. Leave out a last comma always, and add a row.
3. **Order 7 refuses programs without a number.** `05 … FROM A BLANK WHEN ZERO` with A `PIC XX` runs in GC, RM, IBM and ISO:1985, and cobc accepts it. By your own rule for VALUE and BELL there is no zero to blank, and the remedy "write the picture of the number" does not fit. Limit order 7 to numeric and numeric-edited operands, or give the reason. For GC with a number, measure with `tools/screens` or say why not: cobc can answer it. The same for an MF screen group with only `VALUE "HELLO"`: no item in it can have the clause, so the result is certain, yet it is refused as "not yet".
4. **Small:** `prototypes::errors` does not leave out `check.moves.not-integer`. A valid `MOVE "1.5" TO N` (a warning today) would then be listed among the errors as soon as another data issue stops the program. Exclude it in the new end.
Pages opened for the new cells: ILE p. 164, HPE pp. 206 and 229, X3.23 VI-30, RM p. 125 and the RM screen page, Fujitsu p. 167, FCD p. 829: they say it. Not confirmed: IBM p. 218, FCD 13.16.38, ILE p. 188, BKRFRFDATAS041 for order 0.
Trials: /tmp/claude-1000/s/880630107846/scratchpad/t1157r2/ (comp.cbl, ptr2.cbl, ty.cbl, c3.cbl, mv.cbl, s/fa.cbl, s/gx.cbl).

## Review 3 (RETURN)

T1157 code 006bdfa42 + 9af34dde5: **RETURN**, to the design. Point 1 decides it. By reading, I found no fault in what the design does cover.
1. **`*` is missing (confirmed; missed before, in the study and both design reviews).** The rule the code cites forbids `*` in the same place as S: IBM p. 195 ("without the picture symbol S or *"), RM p. 117, ILE p. 164, BKRFRFDATAS048. I measured cobc 3.2 with `-std=default` and `ibm`: "cannot have * in PICTURE string and BLANK WHEN ZERO". `PIC **9 BLANK WHEN ZERO`, MOVE 0: the old binary (12-29 23:43) shows `[     ]`-style spaces in IBM and RM and GC, and `check` is silent (tried in IBM, RM). The branch does not change that: `number_clauses.rs` only looks at `check.data.bwz-star`, which comes from NOBWZSTAR of Micro Focus. The study left `*` out as "done", but it is done for MF only.
   - Docs: the new bullet in `docs/dialects/compatibility/README.md:939` and the first sentence of the section in `docs/using/numbers.md:372` (en, zh, ja) allow every numeric-edited item in every dialect. The bullet cites p. 195, p. 117 and cobc for it, so it is wrong.
   - Design: decide `*` per dialect. MF stays with BWZSTAR. ISO:1985, Fujitsu and TANDEM have to be looked up. Add words, pages, rows (IBM, GC, RM; item, report, screen) and who is affected.
2. **Small, guide row "Older versions and now" (3 languages):** it says S "crashed when a value was stored". By study section 3, `cobaltite java` did not crash: S99 gave `S05`, one character too long, and 99 COMP gave a class javac rejects. Add it.
3. **Small, untested remedy:** no test runs `9(4)+` with the clause for RM. The old binary gives `[0005-]` and spaces, so the text is right. Add it to a row.
**Checked, in order:** `lower_as` stops no program that ran, as `Lowerer::check` (lower.rs:637) already failed every sure issue except `check.moves.not-integer`, which the new end also leaves out. Only later statement errors go untold. Both changed tests follow the page or design: a group cannot have the clause (HRLHLHPDF404), and the old "beside USAGE" text is kept with a number type. `doubt`, `without_comma` (T1166 removes it), and one message for types, prototypes, reports and screens are right. UDT072 is tested at default and `unguaranteed`.
**Late pages:** all four opened and they say it: IBM p. 218, FCD 13.16.38.3 rule 12, ILE p. 188, BKRFRFDATAS041. None lists S for a numeric-edited item. The coder's three design corrections are fine.
**Not run:** no build of the branch here, so its test results are the coder's. `PIC S99, VALUE 5` still panics in MF (old binary); that is T1166.
**Proposed line for `cases.md`:** when a page is cited for a refusal, every symbol and condition in that sentence gets a row or a "does not apply", for each dialect.
- 2026-12-30 03:13 pm: pushed with the first part of batch 297 (6a6b5bda6).
