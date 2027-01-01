# T1402: what the coder changes, file by file

Design: `design/rules-as-data.md`, "Storage rules by release"; rows RAD-076 to 087, DAT-982 to 981, GRF-174 and 175. The rows get their test and `ok` (RAD-078, 086, 087: `refused`) with the code. `yes` only for the ways in which the named test runs the program.

## 1. Code

`crates/cobaltite-rules/releases/MF.toml`, one line behind `title` of each:

```toml
# VC-8.0 and VC-9.0
checked = { storage = "HRCDRHCDIR61, HRCDRHCDIR1T, HRCDRHCDIR83, HRLHLHPDF40N, HRLHLHPDF40Q, HRLHLHCLANU935" }
# VC-10.0: a comment above the line: the Japanese pages of 10.0 are the files of 8.0 and 9.0, so these are the English ones
checked = { storage = "1U3j1G6nhak1523L~VSFDw, 8EGNbV3pZV81aLSsNi05VQ, _KVHXWchv22AT6vWyjAYeA, LB42amr2UjmCPsqZYCDhDw, orn0QZ4XgkL2ETAB_kfGIw, Db5HBKCaSkXQZ2eBDb04gA" }
```

Nothing for LEVEL-22 and LEVEL-23 (an entry there is an error of the file: "L stands for another release, so it has only a level"), nor for 3.0 to 7.0.

`apps/cobaltite-cli/src/main.rs:350`, the help: `read (MF:VC-2.1 to MF:VC-2.3-U2, MF:VC-8.0 to MF:VC-12.0, IBM:6.4, FUJITSU:10.2)`, broken at the width of the lines around it. No other line of Rust, Java or TypeScript outside of tests changes.

## 2. Tests

| Rows | Test | What changes |
| --- | --- | --- |
| RAD-076 | `crates/cobaltite-rules/tests/releases.rs::storage_is_checked_at_the_releases_whose_pages_were_read_hrcdrhcdir61_hrlhlhclanu935` | the list and the message: 8.0, 9.0, 10.0 before 11.0; the comment: 8.0 to 12.0 |
| RAD-076 | `crates/cobaltite-project/src/tests.rs::dialect_with_a_version` | the list in the message; the refused release stays SX-4.0-SP2 |
| RAD-077, 078, 080, 085, 086, 087 | `apps/cobaltite-cli/tests/rules.rs::dialect_with_a_version_has_its_storage_rules` | its loop of known versions gets the six of RAD-077; the project part once more with VC-9.0; the loop of refused ones gets each release of RAD-078 with `run`, `compile`, `java`, `layout` and `rules`. RAD-080, 085, 086, 087: a test of its own beside it, `releases_from_8_0_have_storage_rules_hrlhlhclanu945` |
| RAD-078, 079 | `apps/cobaltite-cli/tests/guide_strict.rs::versions_whose_storage_rules_are_not_known` | the known versions get 8.0, 9.0, 10.0, and there `run` with and without `--rules MF` has the same output; the refused ones get 3.0 and 7.0 beside 5.0 |
| RAD-088 | `apps/cobaltite-cli/tests/three_ways.rs::three_ways`, with `COBALTITE_THREE_WAYS=micro_focus.rs::compiled_as_native_code` | the line above |
| RAD-081 | `apps/cobaltite-cli/tests/help.rs::versions_of_the_dialects` | unchanged: green with the help |
| RAD-082 | `crates/cobaltite-rules/src/options/dump.rs::options_do_what_they_did` | the hashes written with `COBALTITE_WRITE_OPTIONS_DUMP=1`; `git diff` of hashes.tsv has ONE changed line |
| RAD-083 | `crates/cobaltite-backend/tests/backend.rs::storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q` | the known part as a loop over 8.0, 9.0, 10.0, LEVEL-22, 11.0. The refused one stays 3.0 |
| RAD-084 | `apps/cobaltite-lsp/tests/server.rs::hover_withholds_layouts_where_the_storage_rules_are_not_known_hrlhlhpdf40q` | three lines more in its list |
| GRF-174 | `apps/cobaltite-cli/tests/graph.rs::storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q` | the known part as a loop over 8.0, 9.0, 10.0, LEVEL-22, 11.0; the refused one stays 3.0 |
| GRF-175 | `apps/cobaltite-cli/tests/graph.rs`, new: `known_storage_rules_give_the_units_new_ids` | the project of the test above with MF:VC-7.0, `analyze`; then `dialect = "MF:VC-9.0"`, `analyze --base`; it reads changes.json, delete.jsonl and the upsert |
| DAT-982 to 981 | `apps/cobaltite-cli/tests/data_cases.rs::data_cases`, programs in `data_cases.txt` | DAT-982a, b, c and 983a, b, c: `--- options --dialect MF:VC-8.0`, `9.0`, `10.0`; DAT-984a at 2.3-U2, b, c, d at the three. No `--rules`. `run yes compiled yes java yes check yes graph yes`, `--- items` with the lengths of the row |

In DAT-982 the record is that of `kinds.cbl` in the scratch folder, where `J` is X(4): Java refuses PIC N. N(2) is in RAD-085 (`procptr2.cbl`).

The programs are in the scratch folder `~/.cobaltite/scratch-moved/T1402-design/m/`: `kinds`, `linkp`, `initodo`, `procptr`, `usagesize`, `later`.

`three_ways` (RAD-088): 359 programs of the tests at 8.0, 9.0, 10.0, LEVEL-22 and LEVEL-23, which were left out, are compared from now on. With the entries one of them needs a line in `apps/cobaltite-cli/tests/three_ways/differences.tsv`, behind that of the same program at `MF`; without it the full test of the batch is red:

```
java out	crates/cobaltite-interp/tests/micro_focus.rs::compiled_as_native_code#d11dbe0c	$IF tells code for the JVM from native code: not a defect
```

To run once with `COBALTITE_GOLDEN=full` before the hand-over, as no trial has run them to the end: `ids_of_coverage_are_those_of_the_graph` and `coverage_of_java_is_that_of_run` of three_ways.rs, which take these programs from now on too.

`not_yet.tsv` and `messages.tsv` need nothing. `ways.rs` stays as it is: `of_dialect` asks `storage_checked`. `results.tsv` is not touched and no `Changed-results` line is needed: these programs are not in the list, so they are new and not changed (`results.rs`, `changed`).

## 3. Pages, each in en, zh and ja

1. `README.md:179`, `README.zh.md:112`, `README.ja.md:112`, and `docs/{,zh/,ja/}dialects/compatibility/README.md` (24 and 25; 22; 22): the list of releases.
   - en: `MF:VC-2.1` to `MF:VC-2.3-U2`, `MF:VC-8.0` to `MF:VC-12.0`, `IBM:6.4` and `FUJITSU:10.2`
   - zh: `MF:VC-2.1` 到 `MF:VC-2.3-U2`、`MF:VC-8.0` 到 `MF:VC-12.0`、`IBM:6.4` 和 `FUJITSU:10.2`
   - ja: `MF:VC-2.1` から `MF:VC-2.3-U2`、`MF:VC-8.0` から `MF:VC-12.0`、`IBM:6.4`、`FUJITSU:10.2`
2. `docs/{,zh/,ja/}dialects/compatibility/README.md`, the rows of 8.0, 9.0 and 10.0 (75 to 77; 63 to 65; 63 to 65): `◐ ⁶` becomes `✔ ⁶`. In the row of 10.0 the English pages get "and those on storage", 「以及存储相关页面」, 「と記憶域のページ」.
3. The same files, note ⁶ (246; 216; 217):
   - en: Also ◐: the levels other than 2.1 to 2.3 Update 2 and 8.0 to 12.0, whose storage pages were not checked
   - zh: 同样为 ◐ 的是 2.1 到 2.3 Update 2 和 8.0 到 12.0 以外的级别
   - ja: 2.1 から 2.3 Update 2 と 8.0 から 12.0 以外のレベルも ◐ です
4. The same files, below the table of long binary items (855; 670; 670): "3.0 to 10.0" becomes "3.0 to 7.0", 「3.0 到 7.0」, 「3.0 から 7.0」.
5. `docs/{,zh/,ja/}dialects/dialect-versions.md`:
   - Known (40; 42; 42), behind 2.3 Update 2: en `MF:VC-8.0`, `MF:VC-9.0` and `MF:VC-10.0` (and the levels 22 and 23, which stand for 9.0 and 10.0), whose storage pages say the same (second table below); zh `MF:VC-8.0`、`MF:VC-9.0`、`MF:VC-10.0`（以及代表 9.0 和 10.0 的级别 22 和 23），其存储相关页面的内容相同（见下面第二张表）; ja 記憶域のページが同じことを述べている `MF:VC-8.0`、`MF:VC-9.0`、`MF:VC-10.0`（9.0 と 10.0 を表すレベル 22 と 23 も。下の二つ目の表）
   - Not known (41; 43; 43): "3.0 to 10.0" becomes "3.0 to 7.0". The sentence on USAGE BINARY stays.
   - Tests (48, 49; 50, 51; 50, 51): "each at `MF:VC-3.0` and `MF:VC-8.0` to `MF:VC-11.0`".
   - Behind the table of 2.1 to 2.3 a second one:

| Release | Pages which were read | What they show |
| --- | --- | --- |
| 8.0, 9.0 | HRCDRHCDIR61, HRCDRHCDIR1T, HRCDRHCDIR83, HRCDRHCDIR3T, HRLHLHPDF40N, HRLHLHPDF40Q, HRLHLHCLANU935, HRLHLHCLANU943, HRLHLHEDBC0O (Japanese) | the text of 11.0 |
| 10.0 | in English, from docs.rocketsoftware.com: SIGN `1U3j1G6nhak1523L~VSFDw`, CHARSET `8EGNbV3pZV81aLSsNi05VQ`, MFSYNC `_KVHXWchv22AT6vWyjAYeA`, SYNCHRONIZED `LB42amr2UjmCPsqZYCDhDw`, USAGE `orn0QZ4XgkL2ETAB_kfGIw`, Computer Memory Natural Boundaries `Db5HBKCaSkXQZ2eBDb04gA` | what 12.0 says |

     Below it: en "The Japanese pages of 10.0 are the files of 8.0 and 9.0, so they do not count for 10.0."; zh 「10.0 的日文页面就是 8.0 和 9.0 的文件，因此不作为 10.0 的依据。」; ja 「10.0 の日本語のページは 8.0 と 9.0 のファイルそのものなので、10.0 の根拠にはしません。」 Heads of the table: 版本, 读过的页面, 结论; リリース, 読んだページ, わかること.
6. `docs/{,zh/,ja/}using/strict.md`, "Versions whose storage rules are not known" (93 and 99):
   - en: **Before 2.1, and from 3.0 to 7.0, `run`, `compile` and `java` also ask how data is stored, with or without strict mode. Set …** — Not needed at 2.1 to 2.3 Update 2 and at 8.0 to 12.0, whose pages on storage were read, nor without a version. There `rules = ["MF"]` and `--rules MF` change nothing, and can stay.
   - zh: **在 2.1 之前以及 3.0 到 7.0，无论是否使用严格模式，`run`、`compile` 和 `java` 还会询问数据如何存储。……** — 2.1 到 2.3 Update 2 以及 8.0 到 12.0 不需要，因为这些版本的存储页面已经读过；不带版本时也不需要。在这些版本，`rules = ["MF"]` 和 `--rules MF` 不改变任何结果，可以保留。
   - ja: **2.1 より前と 3.0 から 7.0 では、厳格モードかどうかにかかわらず、`run`、`compile`、`java` はデータの格納方法も尋ねます。……** — 2.1 から 2.3 Update 2 と 8.0 から 12.0 では記憶域のページを読んであるので必要ありません。版を付けないときも必要ありません。そこでは `rules = ["MF"]` と `--rules MF` は何も変えないので、残しておいてかまいません。
7. `docs/{,zh/,ja/}ai/graph-export/README.md`, "Storage rules not known", one point more behind the one on overloads. This is where the user of an index learns it:
   - en: Once the rules are known, by `rules` or by a Cobaltite which knows them for the version (Micro Focus 2.1 to 2.3 Update 2 and 8.0 to 12.0), `show(G?)` is `show(G5)`, and the ids of all in that method change with it. `analyze --base` has the unit in `changed` and deletes it whole, so nothing old stays in the graph. What you keep outside by such an id has to be made anew.
   - zh: 一旦规则已知（通过 `rules`，或所用的 Cobaltite 已知该版本的规则：Micro Focus 2.1 到 2.3 Update 2 和 8.0 到 12.0），`show(G?)` 就成为 `show(G5)`，该方法内所有内容的 ID 也随之改变。`analyze --base` 把该单元列入 `changed` 并整体删除，因此图中不会留下旧内容。您在图之外按这种 ID 保存的数据需要重新生成。
   - ja: 規則がわかると（`rules` による場合も、使う Cobaltite がその版の規則を知っている場合も。Micro Focus 2.1 から 2.3 Update 2 と 8.0 から 12.0）、`show(G?)` は `show(G5)` になり、そのメソッドの中のすべての ID も変わります。`analyze --base` はその単位を `changed` に入れて丸ごと削除するので、古いものはグラフに残りません。グラフの外でこのような ID をキーに保存しているものは、作り直してください。

Still true, not to be changed: `docs/using/directives.md:194` (3.0, 4.0, 5.0), `docs/using/input/README.md:1570, 1593, 1661` (SX-4.0-SP2, 6.0), `docs/using/numbers.md:642` (3.0), `docs/using/json.md`, `docs/using/versions.md`, `docs/execution/semantic-rules.md:257`, the desktop help.

Affected, for the commit and the report: no program stops or has another result. At 8.0, 9.0 and 10.0 (also LEVEL-22, LEVEL-23) every program which was refused without `--rules` runs; `check` loses one warning; the graph has offsets, and ids of methods with a group parameter change.
