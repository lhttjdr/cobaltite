# T1178: texts and tests for the code commit

The guide, the ID table and the tests change in the commit of the code (`ids_in_the_docs` and the guide test are red before it).

## `docs/{,zh/,ja/}using/json.md`, ID table, a new row directly behind `check.syntax.skipped`

- en: `| `check.syntax.not-understood` | text of a data entry which the grammar does not know, and skips |`
- zh: `| `check.syntax.not-understood` | 描述项中语法不认识、被跳过的文本 |`
- ja: `| `check.syntax.not-understood` | 記述項の中の、文法が知らず読み飛ばすテキスト |`

## `docs/{,zh/,ja/}using/source-units.md`, line 95, the first bullet, whole (one line)

en:

```
- **A mistake looks the same alone**, so check the programs with `--preprocess`, or with `--project`, which reads the copybooks unless `expand = false`. A mistake in a statement, as `MVOE 2 TO A.`, is an error of the program which copies it. So is one in a data entry, as `PIC X(20) VALU "A".`: `check` and `lint` end with 1 and name the place in the copybook, `src/NAMEPIC.cpy:1:27: problem: not understood: "A"`, in the words of `run`, and `the length of CUSTNAME is not known: part of this entry was not understood` follows as `uncertain` at the entry of the program. Correct the word in the copybook.
```

zh:

```
- **单独看不出其中有没有错误**，因此请用 `--preprocess` 检查程序，或者用 `--project`，它会读取 copybook，除非 `expand = false`。语句中的错误，如 `MVOE 2 TO A.`，是复制它的程序的错误。描述项中的错误，如 `PIC X(20) VALU "A".`，也是如此：`check` 和 `lint` 以状态 1 结束，并给出 copybook 中的位置：`src/NAMEPIC.cpy:1:27: problem: not understood: "A"`，用语与 `run` 相同；随后在程序的描述项处给出一条 `uncertain`：`the length of CUSTNAME is not known: part of this entry was not understood`。请改正 copybook 中的词。
```

ja:

```
- **単独では、誤りがあるかどうか区別できません。** プログラムを `--preprocess` を付けて調べるか、`--project` で調べてください。`--project` は、`expand = false` でなければ copybook を読みます。文の誤り（`MVOE 2 TO A.` など）は、それを複写するプログラムのエラーになります。記述項の誤り（`PIC X(20) VALU "A".` など）も同じです。`check` と `lint` は状態 1 で終わり、copybook の中の位置を `run` と同じ文言で示します：`src/NAMEPIC.cpy:1:27: problem: not understood: "A"`。続いて、プログラムの記述項の位置に `uncertain` として `the length of CUSTNAME is not known: part of this entry was not understood` が出ます。copybook の語を直してください。
```

## Tests (`apps/cobaltite-cli/tests/source_units.rs` unless named)

| Test | Rows |
| --- | --- |
| `a_mistake_in_a_part_of_an_entry_is_an_error_hrlhlhcomp02` (replaces `a_mistake_in_a_part_of_an_entry_is_uncertain_in_the_program`; check and lint, text and `--json`, run/java/compile give one line and no file) | STR-331, 344, 345, 348, 350 |
| `a_mistake_in_a_data_entry_of_the_program` | STR-332 to 337, 346, 347, 349 |
| `what_another_text_can_explain_hrlhlhcomp03` | STR-341 to 343 |
| `check_for_with_a_mistake_in_a_data_entry` | STR-339, 340 |
| `apps/cobaltite-lsp/tests/server.rs`, one new test beside the one for a part | STR-338 |

- Rows: set `test`, the ways the test runs, and `state` (`ok` or `refused`) with the code.
- Expected lines and columns: `selfcheck/T1178-logs/rule-against-rows.log` (words and places of `run` today).
- `guide_source_units.rs::the_copybook_of_the_guide_which_is_a_part_hrlhlhcomp02`: with the `VALU` part, `check` has status 1 and both lines; the quote to find for `check` is `src/NAMEPIC.cpy:1:27: problem: not understood: "A"`, and `run`'s stderr has it without `problem: `.
- `copy_left.rs` stays unchanged: CPL-014 (`88 T1 COPY NOTHERE.`) and CPL-021 are the controls of the word filter.
- `design/cases/program-structure.tsv` is appended to also by the delivery which is not yet in main (rows MLF-120 and on): keep both on a merge.
