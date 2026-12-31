# AI 开发闭环：样例项目演练

[English](../../ai/ai-loop.md) · 简体中文 · [日本語](../../ja/ai/ai-loop.md)

AI 修改 COBOL 时如何把 `cobaltite` 当作反馈，用一个样例项目演练。

相关：[json](../using/json.md) · [graph-export](graph-export/README.md) · [lint](../using/lint.md) · [formatter](../using/formatter.md) · [coverage](../execution/coverage.md) · [文档目录](../README.md#文档目录)

AI 开发 COBOL 时把 `cobaltite` 当作反馈：改代码，然后读 `check --json` 和 `lint --json` 找问题，用
`format` 排版，用 `run --json` 和 `test --json` 看结果，用覆盖率看运行执行了什么，用 `analyze` 看数据库里的图。
本页是在一个虚构项目 Harbor Books 上演练这一闭环：AI 改一轮代码。项目、生成器和演练脚本在
[tools/ai-loop](../../../tools/ai-loop/README.md)，下面的数字来自
[tools/ai-loop/report/report.json](../../../tools/ai-loop/report/report.json)，在 main b98159257 上用调试版运行。

运行之前，`check --json --for run,compile,java` 会报告这三个命令拒绝的全部内容，每条都有代码和位置，而且什么都不执行：代理可以一起改好，不必运行一次改一个。对象 `for` 说明每个命令的列表是否完整。不加 `--for` 时，`check` 只做分析，不能执行的内容不影响退出码。见 [run、compile 和 java 拒绝的内容](../using/json.md#runcompile-和-java-拒绝的内容)。

![AI 开发闭环与增量索引](../../ai/ai-loop.svg)

闭环：智能体修改项目，读取每个命令的退出码和 JSON，再查询图。`analyze --base` 只写出键与基础层不同的单元，并在 `changes.json` 中列出；键的组成见[单元、键与清单](graph-export/units.md#单元键与清单)。

**结论。** 闭环的每个操作在样例上都走通了：每次改动后，AI 都能拿到退出码、可解析的 JSON、ID/位置/复制链齐全的诊断、
位置带复制链的覆盖率（解释执行、本机编译，以及经 JaCoCo 的 Java，用 `cobaltite coverage jacoco` 映回 COBOL 行），以及只
写出变化单元的增量上层图（改一个程序写 1/24 个单元，改一个 copybook 写 7 个，删除或新增程序各写 2 个）。编译后的程序计数
（含决策）与解释器完全一致。图中 DataItem 的 `offset` 和 `length` 在每个阶段的每一项都与 `cobaltite layout` 一致；批处理在
Java 中运行的 JaCoCo 报告经 `coverage jacoco` 映射后，所列的每条语句、过程、分支与 `run --coverage` 的计数一致（生成的项目中
242 条语句、11 个过程、56 个分支，无一不同）。图按格式 9 计数：每个阶段 `analyze --level control` 都是全量图去掉 REACHES 边
（3499 行减到 3013 行，即 486 条 REACHES），`--level summary` 都是全量图裁到接口和骨架（234 行），SQL005 的字面量
`EXECUTE IMMEDIATE` 有到 `table:AUDIT_LOG` 和 `column:AUDIT_LOG.SEQ_NO` 的 WRITES、READS 边。每个阶段 `analyze --program <名字>` 都写出一个程序单元的
完整图——该单元的行、它用到的共享顶点和单元内做出的连接——与全量图中该单元的部分一致，不含其它单元的内容。`check`、`lint`、
`run`、`test` 的 JSON 文档在每个阶段都能解析，docs/using/json.md 给出的字段齐全（ID、严重级别、种类、文本、位置和复制链，`run` 的
结束状态、返回码、失败信息和 SQL 摘要，测试用例及其摘要）；文件大小也已记录：`check --json` 670 字节、`lint --json` 669、
`run --json` 1327，生成的项目中 `test --json` 三个套为 1002、888、910，copybook 改坏时为 4630、4629、15521、8867。调试版下每一阶段 15.1 到 16.9 秒（copybook 改坏时为 8.6 秒）；不算 Java 运行（每阶段 10.5 到 12.2 秒）为 4 到 5 秒。演练发现以下缺陷，均已修复：

| 问题 | 归属 | 状态 |
|---|---|---|
| copybook 里的 lowering 错误（`run.program.not-executable`）在 `run --json`、`test --json` 里没有 `copy` | json 输出 | 已在本分支修复：`cobaltite-ir` 按 copybook 行号补上复制链（6dd5fcab0） |
| `tools/arcadedb.sh` 启动 ArcadeDB 26.12.1 时没有 `arcadedb.server.restoreImportAllowLocalUrls`，导入 `file://` URL 报 HTTP 403 | analyze（8a） | 已在本分支的 `tools/arcadedb.sh` 修复（1fa4e5ca1）；`graph.rs` 两个忽略的 ArcadeDB 测试通过 |
| 底层图没有 `Copybook` 顶点和 `COPIES` 边，但 docs/ai/graph-export/README.md 有这两项 | analyze（8a） | main 已修（第 140 批）：10 个 `Copybook` 顶点、28 条 `COPIES` 边 |
| 文件和表相关的边标签曾是 `READs`、`WRITEs`，文档写的是 `READS`、`WRITES` | analyze（8a） | main 已修（第 140 批） |
| 调用 MFUnit 例程 `MFU_ASSERT_FAIL_Z` 曾生成没有 `source`、`analysed: false` 的 `Program` | analyze（8a） | main 已修（第 140 批）：改为 `Routine` 顶点，`kind: "unit-test"` |
| 在目录中新增或删除程序时，`analyze --base` 曾把该目录里所有带 COPY 的单元都重算（每次多 8 个没变的单元），因为 key 哈希了查找 copybook 的目录中的所有文件 | analyze（8a） | main 已修（第 140 批）：只重算变化的单元 |
| `format --project .` 曾被拒绝：`--project is only for check, lint, run, ir, sql, java, compile, export, find and analyze` | formatter（8f） | main 已修（第 138 批）；演练改用 `--project .` 排版 |
| 第 133 批新增的规则 `lint.sql.unchecked` 对 SQL 程序报 7 条 warning | 样例 | 已修：SQL 程序加上 `WHENEVER SQLERROR GO TO SQL-ERROR`（be35cece8） |
| Java 的 JaCoCo 报告曾列 `Ord002.java` 之类，不是 COBOL 文件：JaCoCo 不读类里带的 SMAP（JSR-45） | 覆盖率（ea） | main 已修（第 143 批）：`cobaltite coverage jacoco` 经 SMAP 把 JaCoCo 的 XML 报告映回 COBOL 行；JaCoCo 自己的报告仍列 Java 文件 |
| Java 中，从未赋值（无 `VALUE`）的 COMP-3 项被被调程序用 `MOVE` 或 `COMPUTE` 写入时，用例曾以 `0x2020202020 is not a packed number` 结束；解释器和编译后的程序都能运行 | Java（ea） | main 已修（第 141 批）；样例仍给 packed 项加 `VALUE 0` 并 `INITIALIZE` 记录（d636f018d） |
| `cobaltite coverage jacoco` 曾漏掉执行过的段：段的入口块里没有带自身 Java 代码的位置时（如以 `PERFORM VARYING` 开头的段，循环变量赋初值的位置在 `VARYING` 短语而不是语句处） | 覆盖率/Java（52） | main 已修（第 151 批）：这样的段取它所属语句的位置；`paragraph:ORD005//CHECK-ONE` 已在映射文件里，11/11 个过程 |

## 样例项目

Harbor Books 是一个 Micro Focus 订单批处理：24 个程序、9 个 copybook、一个行顺序输入文件里的 6 张订单、3 个 MFUnit 测试套
（10 个测试用例），以及带 SQL 回答的输入描述。没有厂商代码。`cobaltite.toml` 设定方言 MF、固定格式、Pro*COBOL 预编译器、
copybook 目录，并关闭两条 `[lint]` 规则（隐式作用域结束的风格、共享参数 copybook 里未引用项）。

| 位置 | 内容 |
|---|---|
| `src/batch/` | ORD001 主程序：读 `data/orders.dat`，校验（ORD002、ORD007），计价（ORD003、ORD009），汇总（ORD008、ORD010、UTIL002），折扣（ORD004、UTIL001），查库存（ORD005、SQL002），经 Pro*COBOL 写客户、订单头、订单行和审计（SQL001、SQL003、SQL004、SQL005），写报表（ORD011、ORD006、UTIL003、UTIL004） |
| `src/common/` | UTIL001 到 UTIL005：折扣、税、金额文本、原因文本、校验位 |
| `src/sql/` | SQL001 到 SQL005：Pro*COBOL，带 `EXEC SQL INCLUDE SQLCA` 和 `WHENEVER SQLERROR GO TO SQL-ERROR`；`SELECT INTO`、`UPDATE`、`INSERT`、游标 `DECLARE`/`OPEN`/`FETCH`/`CLOSE`、审计插入，以及用字面量 `EXECUTE IMMEDIATE` 的清理 |
| `src/tests/` | TESTMATH（4 个用例）、TESTFMT（3 个）、TESTORD（3 个）：调用批处理程序的 MFUnit 入口点 |
| `copy/` | ORDHEAD、ORDLINE、CUSREC、CONST、ERRS、LKAREA（CALL 的参数）、MSGFMT 和 TAXRATE（`COPY REPLACING ==:PFX:==`、`==:P:==` 模板）、FOOTER（ORD001 复制进过程部的段） |
| `input/ORD001.toml` | 运行的文件和 SQL 回答：每个 `SELECT` 一条，每个 `OPEN` 给出行 |
| `data/orders.dat` | 6 张订单，每张 80 列；5 张接受，1 张的州不受理 |

对生成的项目运行 `cobaltite run --json`：`end` 为 `returned`，退出码 0，输出为 `ORDERS 006 REJECTED 001`
和游标行，有一条没有位置的信息（`run.rules.assumed`，`run.byte-order`，docs/using/json.md 如此规定），SQL 摘要为
`"sql": {"executed": 57, "codes": [{"sqlcode": 0, "count": 52}, {"sqlcode": 1403, "count": 5}], "last_error": null}`，
其中 5 个 1403 是每次游标结束；SQL005 的字面量 `EXECUTE IMMEDIATE` 每张订单执行一次。

## 演练

`tools/ai-loop/drill.py` 生成项目，然后跑 7 个阶段。每个阶段像 AI 一样做一次改动，再按顺序运行：

1. `cobaltite check --json --project . <sources>`
2. `cobaltite lint --json --project . <sources>`
3. `cobaltite format --project . --check <sources>`；有文件会变就再 `format`，然后再次 `--check`
4. `cobaltite run --json --project . --input input/ORD001.toml <sources>`，带
   `COBALTITE_COVERAGE=destfile=...,append=false,sessionid=...`，再用 `cobaltite coverage report`
   输出 text、LCOV、JaCoCo XML、Cobertura
5. 三个套依次 `cobaltite test --json --project . -report:noprintfile <suite> <其调用的程序>`
6. 对全部程序 `cobaltite compile --project . --coverage`，再带 `COBALTITE_INPUT=input/ORD001.toml` 和
   `COBALTITE_COVERAGE` 运行该程序，把计数与 `run` 的比较
7. 每个套带 JaCoCo agent 运行 `cobaltite test --java --json`
   （`JAVA_TOOL_OPTIONS=-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=...,classdumpdir=... -Dcobaltite.record=...`），
   对实际运行的类执行 `java -jar org.jacoco.cli-0.8.16-nodeps.jar report`，再执行
   `cobaltite coverage jacoco <report.xml> <classes> --record <file> -o <file> --project . <suite> <其调用的程序>`，把 JaCoCo 的报告映回 COBOL 行
8. 批处理在 Java 中运行：`cobaltite java --project . --classes -o <dir>` 翻译不是测试套的 21 个程序；程序带 JaCoCo agent、
   去掉 `[files]` 并带 `other-files = "environment"` 的输入描述（`COBALTITE_INPUT`）和 Micro Focus 读取的文件环境变量 `dd_ORDERIN`、`dd_REPORTOUT` 在 Java 中运行；然后 `org.jacoco.cli report` 和 `cobaltite coverage jacoco <report.xml> <dir> --record <file> -o <file> --project . <这 21 个程序>`，
   把映射计数与同一程序、同一输入的 `run --coverage` 比较
9. `cobaltite analyze --project . -o <dir>`（`graph.ndjson.gz`，单元文件 `units/<unit>.cgu.gz`）；有上一阶段时再运行
   `analyze --base <上一阶段>/manifest.json --apply-sql`，写出 `upsert.jsonl.gz`、`delete.jsonl` 和 `apply.sql`
10. `cobaltite analyze --project . --level control` 和 `--level summary`，与全量图逐行比较：control 是全量图去掉到达定义（REACHES；自格式 12 起还有 Definitions 顶点和 DEFINES_INTO），
    summary 是全量图只留程序、例程、copybook、文件、文件描述、表、列、段、节以及 CALL 和 EXEC CICS 语句，连同 CONTAINS、
    COPIES、到文件描述的 DEFINES、ASSIGNED_TO、STARTS、CALLS 和 RUNS（边的 APOC id `e1` 在各档位不同，所以按边的 id 属性比较）。
    在全量图中找 SQL005 的字面量 `EXECUTE IMMEDIATE`：不能有 `sql-dynamic`，要有到表的 WRITES 边和到列的 READS 边
11. `cobaltite analyze --project . --program ORD001` 和 `--program TESTMATH`（docs/ai/graph-export/README.md 的 Drill down to one program），
    各自与全量图比较：单元的行与全量图自己的相同，共享顶点是它的边用到的，连接是单元内做出的（`TESTMATH` 到
    `routine:MFU_ASSERT_FAIL_Z` 的 4 条 `CALLS`，`ORD001` 没有，它的调用都去其它单元），没有其它单元的顶点或边，也没有
    `found: false` 或 `not_found`；manifest 写明程序和它的一个单元
12. `cobaltite layout --dialect MF --format fixed -I copy --preprocess --sql oracle <sources>`（layout 不接受 `--project`），
    把图中 DataItem 顶点的 `offset`、`length` 与 layout 显示的偏移和长度逐项比较
13. ArcadeDB：第一阶段用 `tools/arcadedb.sh`、`IMPORT DATABASE` 导入 gzip 的 `graph.ndjson.gz`、`schema.sql` 和 10 条查询；
    其余阶段执行上层的 `apply.sql`，再用查询验证

每一步记录：退出码、耗时、JSON 能否解析、诊断按 ID/严重级别/位置统计、每个位置是否有 `file`、`line`、`column`、`copy`
（图省略空的 `copy`）、copybook 里的诊断数及其中带非空复制链的数量、覆盖率计数（`run`、编译后的程序和映射后的 Java 运行）、
layout 中不一致的项、图的顶点和边、control 和 summary 档位是否恰为全量图如此筛选的结果、字面量动态 SQL 的边、
`--program` 图与全量图的比较、每个 JSON 文档的字节数和字段、上层写出的单元、查询结果。

### 各阶段

| 阶段 | 改动（按 AI 写法，由 `format` 排版） | check | lint | format | run | test | 编译 | Java | analyze |
|---|---|---|---|---|---|---|---|---|---|
| initial | 生成后的样子 | 0 | 0 | 24 个会变，执行排版 | 0 | 3 个套通过 | 0，计数相同 | 3 个套通过 | 0 |
| change-program | ORD010：满 300.00 免运费 | 0 | 0 | 0 | 0 | 通过 | 0，相同 | 通过 | 0 |
| change-copybook | ORDHEAD：在 ORD-CLASS 后加 `05 ORD-PRIORITY` | 0 | 0 | 0 | 0 | 通过 | 0，相同 | 通过 | 0 |
| delete-program | 删除 ORD009；ORD003 不再调用它；TESTORD 改为期望 75.00 | 0 | 0 | 0 | 0 | 通过 | 0，相同 | 通过 | 0 |
| add-program | 新增 ORD012 SURCHARGE（加急 R 多付 5.00）；ORD001 读优先级并调用它；订单 2 改为加急（报表从 $71.75 变 $76.75） | 0 | 0 | 2 个会变（ORD001、ORD012），执行排版 | 0 | 通过 | 0，相同 | 通过 | 0 |
| mistake-in-copybook | ORDLINE：`PIC 9(3` 少了句点 | 1 | 1 | 0 | 1，`not-run` | TESTMATH、TESTFMT 通过，TESTORD 36 | 编译 1 | TESTMATH、TESTFMT 通过，TESTORD 36 | 0 |
| fixed | ORDLINE 恢复 `PIC 9(3).` | 0 | 0 | 0 | 0 | 通过 | 0，相同 | 通过 | 0 |

`format --check` 列出 AI 没排好的文件（最初 24 个，add-program 时 2 个）；`format` 改写后再次 `--check` 为 0，也证明了幂等。

每个阶段的 layout 检查都逐项一致：生成的项目 448/448，改 copybook 后 455，删除后 444，新增后 458，copybook 改坏和修复后为 452
和 458。copybook 改坏时有 30 项位置未知：layout 显示 `?`，图中没有 `offset`，并带 `unknown: ["layout"]`。除 copybook 改坏的阶段
外，翻译成 Java 的批处理每次都与 `run` 输出相同（哈希相同，204 字节），映射后的计数没有差异；copybook 改坏时 `java --classes`
与 `compile` 一样以退出 1 拒绝。

每个阶段的两个档位都符合预期：control 是全量图去掉 REACHES 边（生成的项目 3499 行到 3013 行，486 条 REACHES；删除后 3434 到
2957），summary 是裁到 234 行（生成的项目：24 个 Program、1 个 Routine、10 个 Copybook、2 个 FileDescription、2 个 File、
5 个 Table、13 个 Column、11 个 Paragraph、41 个 CALL 语句，以及 52 条 CONTAINS、28 条 COPIES、2 条 ASSIGNED_TO、2 条 DEFINES、
41 条 CALLS）。格式 30 中它有 240 行：11 个 Copybook（多了 `<builtin>/oracle/SQLCA.cpy`）和 33 条 COPIES，其中 5 条来自 `EXEC SQL INCLUDE SQLCA`。SQL005 的字面量 `EXECUTE IMMEDIATE`（`statement:SQL005//#6`）在每个阶段都有 `WRITES table:AUDIT_LOG` 和
`READS column:AUDIT_LOG.SEQ_NO`，没有 `sql-dynamic`。

每个阶段 `analyze --program` 给出的都是全量图中该程序单元的部分，不含其它单元：`--program ORD001` 为 662 行（`src/batch/ORD001.cbl`
的 654 行，加上它的 COPY 和 ASSIGN 边用到的 8 个共享顶点；新增 ORD012 后为 699 和 707 行），`--program TESTMATH` 为 168 行（它的单元的
162 行、它的 copybook、`routine:MFU_ASSERT_FAIL_Z` 及到它的 4 条 `CALLS`）。`--program NOSUCH` 以退出码 3 结束
（`program Some("NOSUCH") is not in the project`），`--program ORD001 --level summary` 以退出码 2 结束
（`analyze --program writes the full graph`）。

JSON 文档在每个阶段都能解析，字段齐全：生成的项目中 `check --json` 和 `lint --json` 为 670 和 669 字节（copybook 改坏时 4630 和
4629，15 条诊断的 ID、严重级别、种类、文本、位置和复制链都在），`run --json` 为 1327（改坏阶段 15521：`end` 为 `not-run`，61 条
诊断），`test --json` 对 TESTMATH、TESTFMT、TESTORD 为 1002、888、910（TESTORD 的 36 条诊断时为 8867；删除 ORD009 后为 887），
每个文档的 summary 都等于其诊断和结果的计数。检查的字段是 docs/using/json.md 给出的：诊断的 `severity`、`kind`、`id`、`text` 和带
`file`、`copy`（有位置时还有 `line`、`column`）的 `position`，`lint` 发现的规则代码及其 `name`、`group`、`source`；`run` 的
`end`、`return_code`、`failure` 和 `sql`（`executed`、加起来等于它的 `codes`、带位置的 `last_error`）；`test` 每个用例的
`name`、`outcome`、`return_code`、`messages`、`error`、`millis`、`output`、`errors`，以及 `summary`。

### 耗时

EC2 构建机（c7a.32xlarge）上的调试版，单位秒；一条命令第一次运行还包括从磁盘读二进制。

| 步骤 | 耗时 |
|---|---|
| `check --json` | 1.54 到 1.91 |
| `lint --json` | 1.57 到 1.89 |
| `format --project . --check` | 0.65 到 0.66 |
| `format --project .`（原地） | 0.65 到 0.66 |
| `run --json` 加 `COBALTITE_COVERAGE` | 0.68 到 0.70 |
| `coverage report`，每种格式 | 0.006 |
| `test --json`，一个套 | 0.50 到 0.55 |
| `compile --coverage`（全部 24 个程序，用 clang） | 1.83 到 1.92（拒绝时 0.68） |
| 编译后的程序，加 `COBALTITE_COVERAGE` | 0.008 到 0.009 |
| 带 JaCoCo agent 的 `test --java --json`，一个套 | 2.0 到 3.7 |
| `org.jacoco.cli report`，一个套 | 0.20 到 0.42 |
| `coverage jacoco`，一个套 | 0.17 到 0.27 |
| `java --classes`（批处理的 21 个程序，javac） | 0.93 到 1.38（copybook 改坏时 0.28） |
| 批处理在 Java 中运行（带 `COBALTITE_INPUT`） | 0.58 到 0.60 |
| 批处理的 `org.jacoco.cli report` | 0.49 到 0.54 |
| 批处理的 `coverage jacoco` | 0.40 到 0.41 |
| `analyze`（全量：24 个单元，3499 行） | 0.54 到 0.56 |
| `analyze --base`（以上一阶段的完整分析为基准） | 0.54 到 0.55 |
| `analyze --level control` | 0.55 |
| `analyze --level summary` | 0.53 到 0.55 |
| `analyze --program`（一个程序） | 0.52 到 0.56 |
| `layout`（24 个程序，448 项） | 0.46 到 0.47 |
| `IMPORT DATABASE`（底层，`graph.ndjson.gz`） | 0.25 |
| `schema.sql`（165 条语句） | 0.71 |
| 上层的 `apply.sql` | 0.15 到 2.33 |
| 一条 ArcadeDB 查询 | 0.001 到 0.002 |
| 一个阶段 | 15.1 到 16.9（copybook 改坏时 8.6） |
| 全部 7 个阶段 | 103 |

容器已带设置运行时 ArcadeDB 启动 0.08 秒。`apply.sql` 耗时随上层大小变化：改一个程序 90 条语句（0.15 秒），删除程序 458 条
（0.61 秒），六七个单元 1666 到 1805 条（1.1 到 2.3 秒）。

### 诊断：位置、ID 和复制链

- 错误阶段 `check --json` 给 15 条诊断、退出码 1：6 条 `check.data.picture`、6 条 `check.layout.length`、3 条
  `check.names.undefined`。其中 12 条在 `copy/ORDLINE.cpy`，12 条全有 `copy`：复制它的每个程序的 COPY 语句（如
  `ORD001.cbl` 的行列）。15 个位置都有相对路径和从 1 起的行列，每个 ID 都是 `check.<group>.<name>`。
- 同一阶段的 `check --json --for run` 给 7 条错误：4 个程序里 `LINE-PRICE` 没有定义，另外 3 个程序各报一次无法理解的那个数据描述项。只由它们引起的 61 条拒绝计入 `withheld`。
- `lint --json` 给出同样的 15 条、同样的 ID 和位置（`check` 的错误随 `lint` 一起报），退出码 1，`command` 为 `"lint"`。
- `run --json` 给 `end: "not-run"`、退出码 1、61 条 `run.program.not-executable`：每个复制坏 copybook 的程序的
  lowering 错误。修复 `cobaltite-ir` 之前，其中在 `copy/ORDLINE.cpy` 的 12 条没有 `copy`；现在 12 条都有复制链，
  程序里的 49 条为 `copy: []`。同一个错误对每个复制该 copybook 的程序各报一次。
- TESTORD 的 `test --json` 退出码 36，文档有 36 条诊断、没有用例；其中 copybook 里的 6 条有复制链。不复制 ORDLINE 的
  TESTMATH、TESTFMT 仍通过。
- 其余阶段 `check` 和 `lint` 都没有诊断：项目干净。

### 覆盖率

对主程序带 `COBALTITE_COVERAGE` 运行 `run --json`，写出文件：24 个程序、385 条语句、96 个分支、54 个决策（含 C2 的条件和
MC/DC 向量）、11 个过程。546 个位置全有 `file`、`line`、`column`、`copy`；ORD001 复制进过程部的 `copy/FOOTER.cpy`
的 6 条语句都有复制链。`coverage report` 的 text、LCOV、JaCoCo XML、Cobertura 各用 6 毫秒。copybook 的行按 copybook
报告，与 docs/execution/coverage.md 一致。

#### 编译后的程序

`cobaltite compile --project . --coverage --clang /usr/bin/clang --native-lib libcobaltite_native.a -o orders <全部源>`
用 1.8 到 1.9 秒把 24 个程序编成一个程序。带 `COBALTITE_INPUT=input/ORD001.toml` 和 `COBALTITE_COVERAGE=destfile=...`
运行，0.008 秒写出与 `run` 相同的报表和输出；在每个能编译的阶段，它的覆盖率文件与解释器的 id、哈希以及语句、分支、过程计数
完全相同（演练逐程序比较），也有解释器的 54 个决策及其条件和 MC/DC 向量。546 个位置全有 `file`、`line`、`column`、`copy`；
`copy/FOOTER.cpy` 的 6 个有复制链。copybook 改坏时 `compile` 以退出码 1 拒绝，给出语句位置，
不写任何文件。

#### Java

每个套用 JaCoCo 0.8.16 的 agent 运行 `cobaltite test --java`。JaCoCo 来自 Maven Central，已核对仓库给出的 SHA-1
（agent `4325ec32eef129534b61041814d25ec88e3023ce`，命令行 `00718402b9bf534b3c8dceb66408b3c568907e64`），
许可为 Eclipse Public License 2.0：

    JAVA_TOOL_OPTIONS="-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=out/TESTMATH.exec,append=true,classdumpdir=out/TESTMATH-classes -Dcobaltite.record=out/TESTMATH.record" \
      cobaltite test --java --json --project . -report:noprintfile src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl
    java -jar org.jacoco.cli-0.8.16-nodeps.jar report out/TESTMATH.exec --classfiles out/TESTMATH-classes \
      --sourcefiles . --xml out/TESTMATH.xml
    cobaltite coverage jacoco out/TESTMATH.xml out/TESTMATH-classes --record out/TESTMATH.record -o out/TESTMATH-mapped.json \
      --project . src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl

- 三个套在 Java 中与解释器一样通过（4、3、3 个用例），每套 2.0 到 3.7 秒（javac，加上每个用例一个 JVM）。
- `classdumpdir` 保留实际运行的类：`test --java` 在结束时删除编译目录，而 JaCoCo 和 `coverage jacoco` 需要同样的类文件。每个套
  单独出报告，因为各套运行时类同名。
- JaCoCo 自己的报告统计 Java 类的行和分支（`Util001.java` 之类，如 UTIL001 18 行中覆盖 14 行、3 个分支中覆盖 2 个，ORD007
  43 行中覆盖 42 行）：它不读 `test --java` 和 `java --classes` 写进每个类的 JSR-45 SMAP（`*S COBOL`、
  `+ 1 src/common/UTIL001.cbl`）。
- `cobaltite coverage jacoco` 读取该 XML 报告和目录中类的 SMAP，写出与 `run --coverage` 相同格式的覆盖率文件，带 COBOL 的 id、位置和哈希。对三个套分别得到 3、4、5 个程序，28、26、92 条语句（全部执行：28、26、92 条），0、0、1 个过程，4、3、8 个分支，各用 0.17 到 0.27 秒；32、29、101 个位置都有 `file`、`line`、`column`、`copy`。套中没有覆盖到的都未知（它的类不保留 `.java` 文本，见 docs/execution/coverage.md），所以文件只列出执行过的。计数只有 1 或 0（JaCoCo 只说是否执行，不说次数），文件没有决策。
- 批处理以与 `run` 相同的输入在 Java 中运行，输出（204 字节，哈希相同）和报表文件都相同。`cobaltite java --project . --classes` 翻译它的 21 个程序用 0.93 到 1.38 秒；Java 运行 0.58 到 0.60 秒，`org.jacoco.cli report` 0.49 到 0.54 秒，`coverage jacoco` 0.40 到 0.41 秒。映射文件有 21 个程序、242 条语句（执行 213 条）、11 个过程、56 个分支（SQL005 的字面量 `EXECUTE IMMEDIATE` 是其中一条语句）；309 个位置都有 `file`、`line`、`column`、`copy`，`copy/FOOTER.cpy` 的 5 个有复制链。
  - 运行使用去掉 `[files]` 并带 `other-files = "environment"` 的输入描述：SQL 回答从 `COBALTITE_INPUT` 读取，文件由 Micro Focus 为 ASSIGN 后的名字读取的环境变量 `dd_ORDERIN`、`dd_REPORTOUT` 给出。
- 与同一程序、同一输入的 `run --coverage` 比较（JaCoCo 只说是否，所以 `run` 的计数大于 0 按 1 比较），映射文件列出的每一条都在且计数相同：242/242 条语句、11/11 个过程、56/56 个分支，无一不同；批处理能运行的每个阶段都如此（删除 ORD009 后为 236 条语句）。`run` 有而映射文件没有的都是未知：
  - 34 条没有自身 Java 代码的语句（如 `CONTINUE`、`GOBACK`），按 docs/execution/coverage.md 省略；
  - 3 个无 Java 代码的边，以及 14 个带 Java 代码的边（`loop-exit`、`WHEN`、执行过的 `IF` 无 `ELSE` 时的 `false` 边）：没有 Java 行说明是否走过；
  - 2 条语句和 1 个边位于异常离开的段落；
  - 映射文件没有决策：JaCoCo 没有 C2 和 MC/DC。
- 样例 packed 项加 `VALUE 0`，是为上表中 Java 的缺陷加的。第 141 批起，该缺陷的复现（没有 `VALUE` 的 packed 项由被调程序赋值）
  在 Java 中与解释器一样通过；样例没有在去掉这一绕行后再跑。

### 图与 ArcadeDB

生成项目的 `analyze`（按格式 9 计数）写出：24 个二进制单元 `units/<unit>.cgu.gz`，以及 3499 行的 gzip 文件 `graph.ndjson.gz`（manifest 指明）。顶点：24 个 Program、1 个 Routine
（`routine:MFU_ASSERT_FAIL_Z`，`kind: "unit-test"`）、10 个 Copybook（`copy/` 的 9 个和 `<builtin>/mfunit/mfunit.cpy`，
`builtin: true`）、11 个 Paragraph、385 个 Statement、158 个 BasicBlock、448 个 DataItem、2 个 FileDescription、2 个 File、
5 个 Table、13 个 Column；边：396 条 CONTAINS、28 条 COPIES、158 条 HAS_BLOCK、174 条 FLOWS_TO、5 条 PERFORMS、197 条
DEFINES、253 条 HAS_PART、1 条 REDEFINES、1 条 OVERLAPS、2 条 ASSIGNED_TO、2 条 HAS_RECORD、512 条 USES、486 条 REACHES、
9 条 READS、11 条 WRITES、41 条 CALLS、164 条 PASSES，共 2440 条。所有带位置的顶点都有 `file`、`line`、`column`，有 COPY 语句
时还有 `copy`（空列表省略）；copybook 的 208 个顶点都有复制链；没有指向不存在顶点的边；顶点在边之前。

每个 DataItem 顶点还有 `offset`（从所在 01 或 77 项起算的字节数）和 `length`（一次出现的字节数）（格式 7 起）。演练在每个阶段把它与
`cobaltite layout` 逐项比较：每一项数字相同（生成的项目 448/448），layout 显示 `~` 处有 `offset_varies`，显示 `!` 处有
`assumed: ["layout"]`，显示 `?` 处两者都没有（copybook 改坏时 30 项；图中带 `unknown: ["layout"]`）。

底层用 `IMPORT DATABASE orders_drill file:///import/orders_drill.ndjson.gz`（服务器端点，0.25 秒）导入 ArcadeDB
26.12.1，服务器必须带 `-Darcadedb.server.restoreImportAllowLocalUrls=true` 启动，`tools/arcadedb.sh` 现在会设置它。
不带该设置时服务器拒绝 `file://` URL（HTTP 403，`RestoreImportUrlNotAllowedException`）；加上后 graph.rs 的两个忽略测试
通过。`schema.sql`（165 条语句）用 0.71 秒。10 条底层查询各用 0.001 到 0.002 秒：

| 查询 | 结果 |
|---|---|
| 程序数 | 24 |
| ORD001 调用的程序 | ORD002、ORD003、ORD004、ORD005、ORD006、ORD008、ORD011、SQL001、SQL003、SQL004、SQL005 |
| 调用 UTIL002 的单元 | `src/batch/ORD008.cbl`、`src/tests/TESTMATH.cbl` |
| 读 CUSTOMER 的语句 | 1 |
| ORD001 的 copybook | `copy/CONST.cpy`、`ERRS.cpy`、`FOOTER.cpy`、`LKAREA.cpy`、`ORDHEAD.cpy`、`ORDLINE.cpy` |
| ORD001 中 case 为 `at-end` 的块 | 1 |
| 使用 ORD003 的 LINE-AMOUNT 的语句 | `statement:ORD003//#2` |
| 表 | AUDIT_LOG、CUSTOMER、ORDER_HEADER、ORDER_LINE、STOCK |
| 没有来源的程序 | 无 |
| 运行时例程 | `routine:MFU_ASSERT_FAIL_Z`，`unit-test` |

### 增量层：重算哪些

`analyze --base <上一阶段>/manifest.json --apply-sql` 以上一阶段为基准。上层在 `changes.json` 列出单元，并且只为变化和新增的
单元写 `units/<unit>.cgu.gz`；演练检查了两者一致。它的 `upsert.jsonl.gz` 和 `delete.jsonl` 由 `--apply-sql` 生成
`apply.sql`；这条在上层之后应用到同一个库，查询验证了每处改动。

| 阶段 | `changed` | `added` | `removed` | 原因 | `analyze --base` |
|---|---|---|---|---|---|
| change-program | ORD010 | | | 改动的程序 | 0.54 秒，写 1 个单元 |
| change-copybook | ORD001、ORD002、ORD003、ORD004、ORD008、ORD011、TESTORD | | | 复制 ORDHEAD 的 7 个单元 | 0.55 秒，7 个单元 |
| delete-program | ORD003、TESTORD | | ORD009 | ORD003 和 TESTORD 的改动 | 0.54 秒，2 个单元 |
| add-program | ORD001 | ORD012 | | ORD001 的改动和新程序 | 0.54 秒，2 个单元 |
| mistake-in-copybook | ORD001、ORD002、ORD003、ORD005、ORD008、TESTORD | | | 复制 ORDLINE 的 6 个单元 | 0.54 秒，6 个单元 |
| fixed | ORD001、ORD002、ORD003、ORD005、ORD008、TESTORD | | | 同样 6 个 | 0.55 秒，6 个单元 |

所以改一个程序只重算它自己，改 copybook 重算复制它的单元，新增或删除程序只重算随之改动的单元：上一轮演练因目录列表变化而重算的
`src/batch` 里另外 8 个单元，现在保持不动。上层 manifest 列出项目的全部单元，包括底层的，而 `units/` 只放写出的单元。

ArcadeDB 上层同理：执行 `apply.sql` 后，ORD010 的 IF 文本为 `300.00`，ORD001 有 `data:ORD001/ORD-HEADER.ORD-PRIORITY`，
没有 ORD009 时程序数为 23，新增后出现 `program:ORD012`，程序数回到 24。

### 测试运行器对源文件的要求

`cobaltite test` 的第一个源是测试套，后面是它调用的程序。把其他测试套也传进去会退出 42：
`not supported: MFUT_MoneyText in TESTFMT, which is not the first program, the test suite; no page tells whether the runner looks in other programs`。
AI 跑全部测试时，要给每个套各自调用的程序。

## 重新解析是瓶颈吗？（2026-12-22）

**不是。在实际大小的程序上，编辑后的解析已经是增量的，只占一轮的一小部分；瓶颈是 CFG/DFD 图，其次是语义模型，在每条命令一个进程的闭环里则是启动。** 现在不值得做红绿树；用户在 2026-12-22 决定暂不做。`check` 和 `lint` 带 `--project` 时在每个进程里构建两次语法的问题现已修正（2026-12-22，见下面第 2 项）。图的 REACHES（其增长远快于程序）在测量时是第一个要修的，现已修正（2026-12-22，见下面第 1 项）。

测量方法：

- 在构建机（c7a.32xlarge，128 个 CPU）上运行 `tools/ai-loop/measure.py`，main 32e6d1643 加上这些工具的 release 构建；数字见 [tools/ai-loop/report/measure.md](../../../tools/ai-loop/report/measure.md)。
- 程序：`parse_speed write-corpus` 生成的虚构 Micro Focus 用 Pro\*COBOL 仓库（每个程序都有 `EXEC SQL`、游标、CALL，以及用 `REPLACING` 复制的共享副本）：3,000 行的程序 64 个、10,000 行的 8 个、30,000 行的 2 个；另加 Harbor Books 样例（24 个程序，平均 30 行）。
- 在一个常驻进程里（如语言服务器），用 cobaltite-backend 的示例 `loop_phases`：每个文件先打开，再用每种编辑各改五次（加一条语句；替换整个段落；加一个数据项），最后在大多数文件复制的一个数据副本里，于第一个 05 级项之后加一项（样例中为 ORDHEAD，仓库中为 REC00 或 REC03；2026-12-22 重测，其他编辑只做一轮，不生成图）。每次修改后对各阶段计时，表中为中位数。30,000 行的程序只做两轮，图只在打开时生成。所有改过的程序都保持有效。
- 代理运行的命令，每条一个进程：三次中最短的一次，峰值 RSS 由 `/usr/bin/time` 测得。

常驻进程中编辑后的一轮（ms，中位数；30,000 行的程序为 2 个样本，其冷解析和图为 1 次运行）：

| 程序 | 词法 + COPY | 用保留的内容解析 | 冷解析 | 复用的单元 | 语义模型 | 图单元（CFG/DFD） |
|---|---|---|---|---|---|---|
| 样例，30 行 | 1.5 | 2.3 | 3.4 | 85–100% | 0.8 | 0.6 |
| 3,000 行 | 39 | 98 | 305 | 97–98% | 83 | 323 |
| 10,000 行 | 89 | 239 | 960 | 99.0–99.4% | 367 | 8,812 |
| 30,000 行 | 238 | 731 | 2,930 | 99.7–99.8% | 1,857 | 509,149（打开时） |

- 用 `cobaltite_core::kept` 保留的内容解析，在各种大小下都是冷解析的四分之一。其中包括重新读一遍记号流，占三分之一到 40%（词法一列）；其余是编辑能波及部分的解析和重建的树。改语句、段落或数据项，结果相同；在共享副本里加一项也一样（86、259 和 822 ms，复用 99.7–100% 的单元）。样例中段落编辑只改动有两个以上段落的程序。
- 红绿树只能缩短这剩余部分：3,000 行时一轮（解析、模型和图）500 ms 中的 59 ms，10,000 行时 9.4 s 中的 150 ms。即使不算图，模型（83、367、1,857 ms）在各种大小下也都比这部分（59、150、490 ms）长。
- 图单元的增长快于程序大小的平方：0.32 s、8.8 s 和 8.5 分钟（1 次运行），从 3,000 到 10,000 行指数约 2.8，从 10,000 到 30,000 行约 3.7。10,000 行时它有 564,000 行，一次运行中 57% 的 CPU 采样（perf，见报告）落在 `cobaltite_graph::data::reaches`，即 REACHES 边背后的到达定义：每个节点上都有覆盖全部定义的稠密位集，工作表没有顺序，kill 集靠两两比较定义得出。
- 模型的增长也快于程序（83、367、1,857 ms），并且每次修改都整个重做。
- 16 个线程各改自己的文件（如 16 个代理），每轮时间与单线程相同（3,000 行：90 对 98 ms）。

命令，每条一个进程（秒；峰值 RSS）：

| 命令 | 样例 | 3,000 行 | 10,000 行 | 30,000 行 |
|---|---|---|---|---|
| 一个程序的 `check --json --project .` | 0.71 | 1.08，92 MB | 2.07，100 MB | 5.55，206 MB |
| 同上，不用 `--project`（命令行选项） | | 0.74，79 MB | 1.74，85 MB | 5.22，191 MB |
| 一个程序的 `lint --json --project .` | | 1.13 | 2.21 | 6.00 |
| 全部程序的 `check --json --project .` | 1.77，1.6 GB | 4.09，4.5 GB（64 个程序） | 2.49，685 MB（8） | 5.72，444 MB（2） |
| 一个程序的 `check --json --for run` | 0.55（1.0 倍） | 2.95（2.0） | 4.39（1.9） | 12.7（2.1） |
| 一个程序的 `check --json --for run,compile,java` | 0.60（1.1） | 2.39（1.7） | 5.88（2.6） | 20.2（3.3） |
| 全部程序的 `check --json --for run` | 0.57（1.0） | 7.52（2.5）（64 个） | 5.58（2.1）（8） | 14.4（2.3）（2） |
| 全部程序的 `check --json --for run,compile,java` | 0.65（1.2） | 9.64（3.2）（64 个） | 8.09（3.1）（8） | 20.9（3.3）（2） |
| 项目的 `analyze` | | 8.2，1.5 GB | 16.9，5.3 GB | 533，12.3 GB |
| 改一个程序后的 `analyze --base` | | 1.76，238 MB | 12.8，738 MB | 529，5.1 GB |
| 批处理的 `run --json` | 0.53 | | | |
| 一个套件的 `test --json` | 0.39 | | | |
| 32 个代理同时各 `check` 一个程序（最慢者） | | 1.36 | 2.29 | 5.75 |

- 每个进程都要链接内置语法；语法的文本在构建 Cobaltite 时解析（[performance.md](../execution/performance.md)）。上面的时间来自每个进程都解析这些文本的构建，要 0.31 s 和 68 MB，`check` 和 `lint` 带 `--project` 时还要做两次：这就是前两行之间的 0.34 s，约占 3,000 行程序一次检查的三分之一，也是 64 个线程检查 64 个程序时的 4.5 GB。
- 带 `--for` 的四行，括号里是用时为相同文件的普通 `check --json --project .` 的几倍。两者轮流测量，当时机器上还有其他构建和测试，所以倍数比秒数更有意义。
- 无论检查一个程序还是整个项目，`--for run` 的用时最多约为普通 check 的 2.5 倍，三个命令一起最多约 3.3 倍。文件和普通 check 一样在多个线程上读取，所有命令只读一次；分析和降级也在这些线程上进行，为 `run` 和 `compile` 做一次，为 `java` 做一次。每次修改之后都可以这样检查整个项目。
- `analyze --base` 已经只重算改过的单元；它的开销就是那个单元的图。
- 在这台机器上，并行的代理互不拖慢。
- 实际大小的解析内存足够：见 [performance.md](../execution/performance.md#实际大小程序的内存2026-12-22)。

建议按以下顺序处理：

1. 已完成（2026-12-22）：图的 REACHES。它的计算不再随程序大小的立方增长，格式 12 把每组到达的写只写一次，而不是每对写和读一条边：8 个 10,000 行程序的 `analyze` 用 4.1 s 和 1.8 GB，原来是 10.0 s 和 5.1 GB；2 个 30,000 行程序用 14.0 s 和 1.5 GB，原来是 42.2 s 和 10.2 GB（[performance.md](../execution/performance.md#格式-12-的大小与时间2026-12-22)）。
2. 已完成（2026-12-22）：`check` 和 `lint` 带 `--project` 时，所有线程共用一套只构建一次的语法：检查一个 3,000 行的程序用 0.74 s 和 80 MB，原来是 1.09 s 和 92 MB；64 个线程检查 64 个程序用 1.3 GB，原来是 4.5 GB（[performance.md](../execution/performance.md#check-和-lint-只构建一次语法2026-12-22)）。
3. 如果在第 1 条之后语义模型仍慢于解析，再只重做改动的部分。
4. 暂不做红绿树：它能缩短的那部分解析在 3,000 行时占一轮的 12%，10,000 行时不到 2%，且在各种大小下都少于模型。完成第 1 和第 3 条后用 `measure.py` 再测。

## 测试里的程序（2026-12-23）

对解释器和 Java 运行时测试由片段经 `format!` 拼出的程序运行 `analyze`，没有崩溃、没有错误，标准错误上也没有输出。它发现类里几个程序共用一个 id，已修正。

- 运行范围：`cobaltite-interp` 和 `cobaltite-java` 的 44 个测试程序里的 8,920 个不同程序，按测试、格式和方言（解析器所用的方言，否则 `mf`、`gc`、`ibm` 各一次）分成 170 个项目，由检查溢出的调试版分析了 26,424 个单元。
- 已修正：类的工厂、对象和 `CLASS-OBJECT` 名字为空，用字面量命名的方法（`METHOD-ID. "started".`）也是，所以它们连同语句和数据都是 `program:ACCOUNT/` 或 `program:ACCOUNT//`；重载的方法也合成一个顶点。现在是 `ACCOUNT/CLASS-OBJECT/started()` 和 `SHOWS/OBJECT/show(V:S9(9):BINARY)`，每个方法的名字里带签名（[程序的名字](graph-export/README.md#程序的名字)，格式 13）；`run` 的覆盖率文件现在用同样的 ID，由 `apps/cobaltite-cli/tests/analyze_sources.rs` 固定。
- 后来已修：项目里两个文件中 PROGRAM-ID 相同的两个程序原来 id 相同；现在名字后带单元，如 `T@src/t.cbl`（[程序的名字](graph-export/README.md#程序的名字)）。
- 带 `CLASS-OBJECT` 的 Micro Focus 类在 `gc` 和 `ibm` 的项目里没有程序，因为那些语法里没有它；这是方言所致，不是缺陷。

在仓库根目录重做：

```sh
tools/analyze-test-sources.sh [<folder>]
```

- 它用 `COBALTITE_DUMP_SOURCES=<folder>/dump` 运行两个 crate 的测试。设了这个变量，解析器把每个不来自文件的文本写到 `<test>/<format>[-<dialect>]/<hash>.cbl`。
- 然后为每个目录、每种方言建一个项目并运行 `analyze`；失败的运行逐个程序重做。
- `<folder>/report.txt` 列出失败或 panic 的运行（项目失败时即使每个程序单独都通过也列出）、manifest 里的错误、标准错误上的任何输出、一个单元里出现两次的顶点 id，以及名字为空的程序 id。有任何一项时脚本以 1 退出。
- `<folder>` 默认是 `$CARGO_TARGET_DIR/test-sources`。这些程序不提交。

## 再次运行

```sh
python3 tools/ai-loop/gen.py --check
cargo build --locked -p cobaltite-cli -p cobaltite-native
python3 tools/ai-loop/drill.py --binary target/debug/cobaltite --jacoco <JaCoCo jar 所在目录> \
  --work /tmp/ai-loop-drill --report tools/ai-loop/report
```

演练需要 Python 3；ArcadeDB 需要带 sudo 的 Docker（`--no-arcadedb` 可跳过）；`compile --coverage` 需要 clang 和二进制旁的
`libcobaltite_native.a`（`--clang`、`--native-lib`）；Java 覆盖率需要 javac、java，以及 `--jacoco` 目录里的
`org.jacoco.agent-<v>-runtime.jar` 和 `org.jacoco.cli-<v>-nodeps.jar`。缺少工具的步骤记为跳过。
