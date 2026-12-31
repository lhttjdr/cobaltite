# T1178: texts and tests for the code commit

The guide, the ID table and the tests change in the commit of the code (`ids_in_the_docs` and the guide test are red before it). Each change goes to en, zh and ja.

## `docs/{,zh/,ja/}using/json.md`

**ID table**, a new row directly behind `check.syntax.skipped`:

- en: `| `check.syntax.not-understood` | text of a data entry which the grammar does not know, and skips |`
- zh: `| `check.syntax.not-understood` | 描述项中语法不认识、被跳过的文本 |`
- ja: `| `check.syntax.not-understood` | 記述項の中の、文法が知らず読み飛ばすテキスト |`

**"What run, compile and java refuse"**, the first bullet (line 270 in zh), whole:

- en: `- Without `--for`, check only analyses: what cannot be executed does not change its result or its exit code, unless check finds it itself, as [text of a data entry which it does not understand](source-units.md#a-copybook-which-is-a-part-of-an-entry).`
- zh: `- 不加 `--for` 时，check 只做分析：不能执行的内容不影响它的结果和退出码，除非 check 自己就能发现，例如[它不认识的描述项文本](source-units.md#a-copybook-which-is-a-part-of-an-entry)。`
- ja: `- `--for` がなければ check は解析だけをします。実行できない内容は結果と終了コードを変えません。ただし check 自身が見つけるもの（[理解できない記述項のテキスト](source-units.md#a-copybook-which-is-a-part-of-an-entry)など）は別です。`

## `docs/{,zh/,ja/}using/copybooks.md`, the table "Finding, in a program with such a `COPY` or `REPLACE`"

Two rows behind "the same behind the `COPY`":

en:

```
| text of a data entry which is not understood ([source-units.md](source-units.md#a-copybook-which-is-a-part-of-an-entry)), in front of the `COPY` | problem, exit status 1 |
| the same in the entry of the `COPY` or behind it, or in or behind the entry where a `REPLACE` which was not done stands | uncertain, with the same words |
```

zh:

```
| 描述项中不认识的文本（[source-units.md](source-units.md#a-copybook-which-is-a-part-of-an-entry)），位于 `COPY` 之前 | 问题，退出状态为 1 |
| 同样的文本，位于带 `COPY` 的描述项中或其后，或者位于没有执行的 `REPLACE` 所在的描述项中或其后 | 不确定，用语相同 |
```

ja:

```
| 理解できない記述項のテキスト（[source-units.md](source-units.md#a-copybook-which-is-a-part-of-an-entry)）が `COPY` の前にある | 問題、終了状態は 1 |
| 同じものが `COPY` のある記述項の中か後、または実行されなかった `REPLACE` のある記述項の中か後にある | 不確か、文言は同じ |
```

## `docs/{,zh/,ja/}using/source-units.md`, line 95

The first bullet is replaced by these three (one line each).

en:

```
- **A mistake looks the same alone**, so check the programs with `--preprocess`, or with `--project`, which reads the copybooks unless `expand = false`. A mistake in a statement, as `MVOE 2 TO A.`, is an error of the program which copies it. So is one in a data entry, as `PIC X(20) VALU "A".`: `check` and `lint` name the place in the copybook, `src/NAMEPIC.cpy:1:27: problem: not understood: "A"`, in the words of `run`, and `the length of CUSTNAME is not known: part of this entry was not understood` follows as `uncertain` at the entry of the program. A copybook copied twice is told once.
- **Text of a data entry which is not understood ends `check` and `lint` with 1**, in the program itself and in a copybook; a script which stops on a failed `check` stops on these programs, which `run` refuses too. It is a mistake, or a form which Cobaltite does not take yet, such as `01 D type "System.DateTime".` of managed COBOL. Correct a mistake. A valid form cannot be run or translated: leave the program out of the sources given to `check`, or pass over the ID `check.syntax.not-understood` in the build which reads `--json`.
- **It is only `uncertain`, with status 0,** where a `COPY`, `REPLACE`, `EXEC SQL INCLUDE`, `-INC` or `++INCLUDE` which was not done stands in the entry or before it, as its text could make the entry right: give `--preprocess` and the folders of the copybooks.
```

zh:

```
- **单独看不出其中有没有错误**，因此请用 `--preprocess` 检查程序，或者用 `--project`，它会读取 copybook，除非 `expand = false`。语句中的错误，如 `MVOE 2 TO A.`，是复制它的程序的错误。描述项中的错误，如 `PIC X(20) VALU "A".`，也是如此：`check` 和 `lint` 给出 copybook 中的位置 `src/NAMEPIC.cpy:1:27: problem: not understood: "A"`，用语与 `run` 相同；随后在程序的描述项处给出一条 `uncertain`：`the length of CUSTNAME is not known: part of this entry was not understood`。复制了两次的 copybook 只报告一次。
- **描述项中有不认识的文本时，`check` 和 `lint` 以 1 结束**，无论它在程序本身还是在 copybook 中；`check` 失败即停止的脚本会在这些程序上停止，`run` 也拒绝它们。它或者是错误，或者是 Cobaltite 还不接受的写法，例如托管 COBOL 的 `01 D type "System.DateTime".`。错误请改正。有效的写法还不能运行或翻译：不要把这个程序交给 `check`，或者在读取 `--json` 的构建中忽略 ID `check.syntax.not-understood`。
- **只是 `uncertain`、状态为 0 的情况：** 描述项中或它之前有没有执行的 `COPY`、`REPLACE`、`EXEC SQL INCLUDE`、`-INC` 或 `++INCLUDE`，其文本可能使该描述项成立。请加上 `--preprocess` 和 copybook 的文件夹。
```

ja:

```
- **単独では、誤りがあるかどうか区別できません。** プログラムを `--preprocess` を付けて調べるか、`--project` で調べてください。`--project` は、`expand = false` でなければ copybook を読みます。文の誤り（`MVOE 2 TO A.` など）は、それを複写するプログラムのエラーになります。記述項の誤り（`PIC X(20) VALU "A".` など）も同じです。`check` と `lint` は copybook の中の位置を `run` と同じ文言で示します：`src/NAMEPIC.cpy:1:27: problem: not understood: "A"`。続いて、プログラムの記述項の位置に `uncertain` として `the length of CUSTNAME is not known: part of this entry was not understood` が出ます。二回複写した copybook は一回だけ示します。
- **理解できない記述項のテキストがあると、`check` と `lint` は 1 で終わります。** プログラム自体でも copybook でも同じです。`check` の失敗で止まるスクリプトは、こうしたプログラムで止まります。`run` もこれらを拒否します。これは誤りか、Cobaltite がまだ受け付けない書き方（マネージ COBOL の `01 D type "System.DateTime".` など）です。誤りは直してください。正しい書き方でも実行や変換はできません。そのプログラムを `check` に渡すソースから外すか、`--json` を読むビルドで ID `check.syntax.not-understood` を無視してください。
- **`uncertain` にとどまり状態が 0 になるのは**、実行されなかった `COPY`、`REPLACE`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE` が記述項の中か前にある場合です。そのテキストで記述項が正しくなる可能性があります。`--preprocess` と copybook のフォルダーを指定してください。
```

## Tests (`apps/cobaltite-cli/tests/source_units.rs` unless named)

| Test | Rows |
| --- | --- |
| `a_mistake_in_a_part_of_an_entry_is_an_error_hrlhlhcomp02` (replaces `a_mistake_in_a_part_of_an_entry_is_uncertain_in_the_program`; check and lint, text and `--json`; run, java, compile give one line and no file) | STR-331, 336, 344, 350 |
| `a_mistake_in_a_data_entry_of_the_program` | STR-332, 334, 335, 337, 340, 346, 347, 349 |
| `what_was_not_done_leaves_it_uncertain_hrlhlhcomp03` | STR-333, 341 to 343, 345, 348 |
| `what_was_not_done_and_what_is_comment_text` | STR-351 to 356 |
| `check_for_with_a_mistake_in_a_data_entry` | STR-339, and the `--for` of 334, 336, 341 |
| `apps/cobaltite-lsp/tests/server.rs`, one new test beside the one for a part | STR-338 |

- Rows: set `test`, the ways the test runs, and `state` (`ok` or `refused`) with the code.
- Expected lines and columns: `selfcheck/T1178-logs/rule-against-rows.log`.
- STR-333 (the REPLACE which was done) and STR-343 (the COPY which was applied) is the control that the words of an applied statement do not count.
- `guide_source_units.rs::the_copybook_of_the_guide_which_is_a_part_hrlhlhcomp02`: with the `VALU` part, `check` has status 1 and both lines; the quote of the guide for `check` is `src/NAMEPIC.cpy:1:27: problem: not understood: "A"`, and `run`'s stderr has it without `problem: `. The page now has three bullets with `VALU` or quotes: the test takes the quotes of the first.
- `copy_left.rs` stays unchanged: CPL-014 (`88 T1 COPY NOTHERE.`) keeps status 0 (the line is uncertain), CPL-021 too.
- `library_include` and `is_include` in `crates/cobaltite-core/src/trees.rs`, and `is_comment_text` in `number_signs.rs`, are asked by their old places too (design page).
- `is_include` moves from `crates/cobaltite-parser/src/preprocessing/left.rs` to `crates/cobaltite-core/src/trees.rs`.
- `design/cases/program-structure.tsv` is appended to also by a delivery which is not yet in main (rows MLF-120 and on): keep both on a merge.
