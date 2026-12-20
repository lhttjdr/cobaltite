# 覆盖率

[English](../coverage.md) · 简体中文 · [日本語](../ja/coverage.md)

`cobaltite run --coverage[=<file>]` 统计一次运行执行了哪些语句、过程和分支，并把计数累加到文件里（不给文件名时为 `cobaltite-coverage.json`），就像 JaCoCo 的 agent 在 `append=true` 时那样。目前只有解释器，统计语句（C0）、分支（C1）、条件（C2）和 MC/DC。报告、环境变量，以及编译后的程序和 Java 还没有做（[todo.md](../todo.md#coverage-and-debugging)）。

## 统计什么

- 每条语句，也包括什么都不执行的语句（如 `CONTINUE`），以及从未执行到的语句（计数为 0）。
- 每个节和段落，控制每进入一次就计一次，无论是顺序执行进入、`PERFORM` 还是 `GO TO`。
- 每个分支的每条边，也包括源码里没有相应短语的边，如没有 `ELSE` 的 `IF` 的 `false`。边的名称与 CFG 导出的边相同（docs/graph-export.md，“Control flow”）：

| 语句 | 边 |
| --- | --- |
| `IF` | `true`、`false` |
| `EVALUATE` | 每个 `WHEN` 一个 `when:<n>`（从 1 起）；`when:other`，即 `WHEN OTHER`，没有它时为什么都不匹配的情况 |
| 带 `UNTIL`、`VARYING`（每个条件）或 `TIMES` 的 `PERFORM` | `loop`、`loop-exit` |
| `READ`、`RETURN` 等带 `AT END` 的语句 | `at-end`、`not-at-end` |
| 带 `INVALID KEY` 的 `READ`、`WRITE`、`REWRITE`、`DELETE`、`START` | `invalid-key`、`not-invalid-key` |
| `ON SIZE ERROR` | `size-error`、`not-size-error` |
| `STRING` 和 `UNSTRING` 的 `ON OVERFLOW` | `overflow`、`not-overflow` |
| `CALL`、`ACCEPT`、`DISPLAY`、`XML` 和 `JSON` 的 `ON EXCEPTION` | `exception`、`not-exception` |
| `GO TO ... DEPENDING ON` | `go-to:<n>`（从 1 起）、`go-to:other` |

有这类短语的语句，只有写了其中之一时才统计分支：既没有 `AT END` 也没有 `NOT AT END` 的 `READ` 没有分支。

测试：crates/cobaltite-interp/tests/coverage.rs 的 `branches_and_statements` 和 `branches_of_files`，每类分支一个小程序，固定它应有的计数；apps/cobaltite-cli/tests/coverage.rs 的 `counts_of_runs_are_added` 测试文件。

## 条件（C2）和 MC/DC

每个判定（被统计的分支的条件）在每次求值时记下其简单条件的结果向量：真、假，或因短路求值而未求值。由这些向量得出：

- C2：每个简单条件为真、为假和未求值的次数；
- MC/DC：是否有两个向量表明该条件单独改变了结果。即两者中它都被求值且不同、结果不同，且其他每个条件相同或在其中之一未求值（唯一原因，允许短路）。

简单条件按书写来定：

- 每个关系条件、类条件、符号条件和开关条件，以及每个条件名；
- 缩写关系的每个对象：`A = 1 OR 3` 是两个；
- 有多个值或 `THRU` 的条件名的每个值，计在它下面（`within`）；MC/DC 针对条件名；
- `EVALUATE` 的每个主体和对象，也包括 `ALSO`。

JaCoCo 只统计字节码的分支，所以 C2 和 MC/DC 比它更进一步。测试：apps/cobaltite-cli/tests/coverage.rs 的 `conditions_and_mcdc` 和 `evaluate_also`。

## 文件

JSON，使用 JSON 输出和 CFG/DFD 导出共用的 ID 和位置写法（docs/graph-export.md，“Ids”和“Positions”）：

- `programs`：每个程序的 `id`（`program:SHOP`、`program:OUTER/INNER`）、`file` 和 `hash`（它经过 `COPY` 和 `REPLACE` 之后的文本的 SHA-256）；
- `procedures`：`id`（`section:SHOP/MAIN`、`paragraph:SHOP/MAIN/FIRST-PARA`，不属于任何节的段落为 `paragraph:SHOP//PARA`）、`position` 和 `count`；
- `statements`：`id`（`statement:SHOP/MAIN/FIRST-PARA#1`，在每个段落里从 1 起，嵌套语句按文本顺序）、`kind`、`position` 和 `count`；
- `branches`：`statement`、`case`、`position` 和 `count`；
- `decisions`：`statement`、`position`、`conditions`（每个有 `position`、`within`、`true`、`false`、`not_evaluated` 和 `mcdc`）和 `vectors`（`values` 写作 `TF-`、`outcome` 和 `count`），按向量累加。

位置是 `{file, line, column, copy}`：文件相对于当前文件夹，用 `/` 分隔；行和列从 1 起；`copy` 是把这段文本引入的 `COPY` 语句，最外层在前。copybook 里的语句以 copybook 为文件。

一次运行的计数累加到文件中同一程序（同一 id、文件和 hash）的计数上。源码改了的程序 hash 不同，与旧的并列保存。
