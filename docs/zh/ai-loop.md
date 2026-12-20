# AI 开发闭环：样例项目演练

[English](../ai-loop.md) · 简体中文 · [日本語](../ja/ai-loop.md)

AI 开发 COBOL 时把 `cobaltite` 当作反馈：改代码，然后读 `check --json` 和 `lint --json` 找问题，用
`format` 排版，用 `run --json` 和 `test --json` 看结果，用覆盖率看运行执行了什么，用 `analyze` 看数据库里的图。
本页是在一个虚构项目 Harbor Books 上演练这一闭环：AI 改一轮代码。项目、生成器和演练脚本在
[tools/ai-loop](../../tools/ai-loop/README.md)，下面的数字来自
[tools/ai-loop/report/report.json](../../tools/ai-loop/report/report.json)，在 main d6ffdda32 上用调试版运行。

**结论。** 闭环的每个操作在样例上都走通了：每次改动后，AI 都能拿到退出码、可解析的 JSON、ID/位置/复制链齐全的诊断、
位置带复制链的覆盖率（解释执行、本机编译，以及经 JaCoCo 的 Java），以及只写出变化单元的增量上层图（改一个程序写 1/24 个
单元，改一个 copybook 写 7/24，copybook 改错时写 6/24）。编译后的程序计数与解释器完全一致。调试版下每一阶段 24 到 33 秒；
不算三个套的 Java 运行（约 12 秒）时为 10 到 14 秒。演练发现以下缺陷：

| 问题 | 归属 | 状态 |
|---|---|---|
| copybook 里的 lowering 错误（`run.program.not-executable`）在 `run --json`、`test --json` 里没有 `copy` | json 输出 | 已在本分支修复：`cobaltite-ir` 按 copybook 行号补上复制链（6dd5fcab0） |
| `tools/arcadedb.sh` 启动 ArcadeDB 26.12.1 时没有 `arcadedb.server.restoreImportAllowLocalUrls`，导入 `file://` URL 报 HTTP 403 | analyze（8a） | 已在本分支的 `tools/arcadedb.sh` 修复（1fa4e5ca1）；`graph.rs` 两个忽略的 ArcadeDB 测试通过 |
| 底层图没有 `Copybook` 顶点和 `COPIES` 边，但 docs/graph-export.md 有这两项 | analyze（8a） | 未修，记在 [todo.md](../todo.md#ai-loop-rehearsal-2026-12-20) |
| 文件和表相关的边标签是 `READs`、`WRITEs`，文档写的是 `READS`、`WRITES`；调用内置 MFUnit 例程 `MFU_ASSERT_FAIL_Z` 会生成没有 `source`、`analysed: false` 的 `Program` | analyze（8a） | 未修，记在 todo |
| `format --project .` 被拒绝：`--project is only for check, lint, run, ir, sql, java, compile, export, find and analyze` | formatter（8f） | 未修，记在 todo |
| 第 133 批新增的规则 `lint.sql.unchecked` 对 SQL 程序报 7 条 warning | 样例 | 已修：SQL 程序加上 `WHENEVER SQLERROR GO TO SQL-ERROR`（be35cece8） |
| Java 的 JaCoCo 报告列的是 `Ord002.java` 之类，不是 COBOL 文件：JaCoCo 不读类里带的 SMAP（JSR-45） | 覆盖率（ea） | JaCoCo 本身的限制；记在 todo：经 SMAP 把 JaCoCo 的数据映回 COBOL 行 |
| Java 中，从未赋值（无 `VALUE`）的 COMP-3 项被被调程序用 `MOVE` 或 `COMPUTE` 写入时，用例以 `0x2020202020 is not a packed number` 结束；解释器和编译后的程序都能运行 | Java（ea） | 记在 todo；样例给 packed 项加 `VALUE 0` 并 `INITIALIZE` 记录（d636f018d） |

## 样例项目

Harbor Books 是一个 Micro Focus 订单批处理：24 个程序、9 个 copybook、一个行顺序输入文件里的 6 张订单、3 个 MFUnit 测试套
（10 个测试用例），以及带 SQL 回答的输入描述。没有厂商代码。`cobaltite.toml` 设定方言 MF、固定格式、Pro*COBOL 预编译器、
copybook 目录，并关闭两条 `[lint]` 规则（隐式作用域结束的风格、共享参数 copybook 里未引用项）。

| 位置 | 内容 |
|---|---|
| `src/batch/` | ORD001 主程序：读 `data/orders.dat`，校验（ORD002、ORD007），计价（ORD003、ORD009），汇总（ORD008、ORD010、UTIL002），折扣（ORD004、UTIL001），查库存（ORD005、SQL002），经 Pro*COBOL 写客户、订单头、订单行和审计（SQL001、SQL003、SQL004、SQL005），写报表（ORD011、ORD006、UTIL003、UTIL004） |
| `src/common/` | UTIL001 到 UTIL005：折扣、税、金额文本、原因文本、校验位 |
| `src/sql/` | SQL001 到 SQL005：Pro*COBOL，带 `EXEC SQL INCLUDE SQLCA` 和 `WHENEVER SQLERROR GO TO SQL-ERROR`；`SELECT INTO`、`UPDATE`、`INSERT`、游标 `DECLARE`/`OPEN`/`FETCH`/`CLOSE`、审计插入 |
| `src/tests/` | TESTMATH（4 个用例）、TESTFMT（3 个）、TESTORD（3 个）：调用批处理程序的 MFUnit 入口点 |
| `copy/` | ORDHEAD、ORDLINE、CUSREC、CONST、ERRS、LKAREA（CALL 的参数）、MSGFMT 和 TAXRATE（`COPY REPLACING ==:PFX:==`、`==:P:==` 模板）、FOOTER（ORD001 复制进过程部的段） |
| `input/ORD001.toml` | 运行的文件和 SQL 回答：每个 `SELECT` 一条，每个 `OPEN` 给出行 |
| `data/orders.dat` | 6 张订单，每张 80 列；5 张接受，1 张的州不受理 |

对生成的项目运行 `cobaltite run --json`：`end` 为 `returned`，退出码 0，输出为 `ORDERS 006 REJECTED 001`
和游标行，有一条没有位置的信息（`run.rules.assumed`，`run.byte-order`，docs/json.md 如此规定），SQL 摘要为
`"sql": {"executed": 51, "codes": [{"sqlcode": 0, "count": 46}, {"sqlcode": 1403, "count": 5}], "last_error": null}`，
其中 5 个 1403 是每次游标结束。

## 演练

`tools/ai-loop/drill.py` 生成项目，然后跑 7 个阶段。每个阶段像 AI 一样做一次改动，再按顺序运行：

1. `cobaltite check --json --project . <sources>`
2. `cobaltite lint --json --project . <sources>`
3. `cobaltite format --check <sources>`；有文件会变就再 `format`，然后再次 `--check`
4. `cobaltite run --json --project . --input input/ORD001.toml <sources>`，带
   `COBALTITE_COVERAGE=destfile=...,append=false,sessionid=...`，再用 `cobaltite coverage report`
   输出 text、LCOV、JaCoCo XML、Cobertura
5. 三个套依次 `cobaltite test --json --project . -report:noprintfile <suite> <其调用的程序>`
6. 对全部程序 `cobaltite compile --project . --coverage`，再带 `COBALTITE_INPUT=input/ORD001.toml` 和
   `COBALTITE_COVERAGE` 运行该程序，把计数与 `run` 的比较
7. 每个套带 JaCoCo agent 运行 `cobaltite test --java --json`
   （`JAVA_TOOL_OPTIONS=-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=...,classdumpdir=...`），
   再对实际运行的类执行 `java -jar org.jacoco.cli-0.8.16-nodeps.jar report`
8. `cobaltite analyze --project . -o <dir>`；有上一阶段时再运行 `analyze --base <上一阶段>/manifest.json`
9. ArcadeDB：第一阶段用 `tools/arcadedb.sh`、`IMPORT DATABASE`、`schema.sql` 和 9 条查询；其余阶段执行上层的
   `apply.sql`，再用查询验证

每一步记录：退出码、耗时、JSON 能否解析、诊断按 ID/严重级别/位置统计、每个位置是否有 `file`、`line`、`column`、`copy`、
copybook 里的诊断数及其中带非空复制链的数量、覆盖率计数、图的顶点和边、上层写出的单元、查询结果。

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

### 耗时

EC2 构建机（c7a.32xlarge）上的调试版，单位秒；一条命令第一次运行还包括从磁盘读二进制。

| 步骤 | 耗时 |
|---|---|
| `check --json` | 1.73 到 2.08 |
| `lint --json` | 1.71 到 1.98 |
| `format --check` | 0.72 到 0.75 |
| `format`（原地） | 0.72 到 0.74 |
| `run --json` 加 `COBALTITE_COVERAGE` | 0.75 到 0.77 |
| `coverage report`，每种格式 | 0.006 |
| `test --json`，一个套 | 0.56 到 0.62 |
| `compile --coverage`（全部 24 个程序，用 clang） | 1.95 到 2.05（拒绝时 0.74） |
| 编译后的程序，加 `COBALTITE_COVERAGE` | 0.007 到 0.05 |
| 带 JaCoCo agent 的 `test --java --json`，一个套 | 3.66 到 5.67 |
| `org.jacoco.cli report`，一个套 | 0.81 到 1.05 |
| `analyze`（全量：24 个单元，3442 行） | 0.64 到 0.79 |
| `analyze --base`（相对上一阶段的上层） | 0.60 到 0.75 |
| `IMPORT DATABASE`（底层，加 `schema.sql`） | 0.26 + 0.85 |
| 上层的 `apply.sql` | 0.15 到 3.81 |
| 一条 ArcadeDB 查询 | 0.001 到 0.007 |
| 一个阶段 | 24.2 到 32.7 |
| 全部 7 个阶段 | 190.1 |

容器已带设置运行时 ArcadeDB 启动 0.07 秒，需要重新启动容器时 4.4 秒。`apply.sql` 耗时随上层大小变化：改一个程序 90 条语句
（0.15 秒），删除程序 10 个单元共 2164 条（3.0 秒）。

### 诊断：位置、ID 和复制链

- 错误阶段 `check --json` 给 15 条诊断、退出码 1：6 条 `check.data.picture`、6 条 `check.layout.length`、3 条
  `check.names.undefined`。其中 12 条在 `copy/ORDLINE.cpy`，12 条全有 `copy`：复制它的每个程序的 COPY 语句（如
  `ORD001.cbl` 的行列）。15 个位置都有相对路径和从 1 起的行列，每个 ID 都是 `check.<group>.<name>`。
- `lint --json` 给出同样的 15 条、同样的 ID 和位置（`check` 的错误随 `lint` 一起报），退出码 1，`command` 为 `"lint"`。
- `run --json` 给 `end: "not-run"`、退出码 1、61 条 `run.program.not-executable`：每个复制坏 copybook 的程序的
  lowering 错误。修复 `cobaltite-ir` 之前，其中在 `copy/ORDLINE.cpy` 的 12 条没有 `copy`；现在 12 条都有复制链，
  程序里的 49 条为 `copy: []`。同一个错误对每个复制该 copybook 的程序各报一次。
- TESTORD 的 `test --json` 退出码 36，文档有 36 条诊断、没有用例；其中 copybook 里的 6 条有复制链。不复制 ORDLINE 的
  TESTMATH、TESTFMT 仍通过。
- 其余阶段 `check` 和 `lint` 都没有诊断：项目干净。

### 覆盖率

对主程序带 `COBALTITE_COVERAGE` 运行 `run --json`，写出文件：24 个程序、384 条语句、96 个分支、54 个决策（含 C2 的条件和
MC/DC 向量）、11 个过程。545 个位置全有 `file`、`line`、`column`、`copy`；ORD001 复制进过程部的 `copy/FOOTER.cpy`
的 6 条语句都有复制链。`coverage report` 的 text、LCOV、JaCoCo XML、Cobertura 各用 6 毫秒。copybook 的行按 copybook
报告，与 docs/coverage.md 一致。

#### 编译后的程序

`cobaltite compile --project . --coverage --clang /usr/bin/clang --native-lib libcobaltite_native.a -o orders <全部源>`
用 2.0 秒把 24 个程序编成一个程序。带 `COBALTITE_INPUT=input/ORD001.toml` 和 `COBALTITE_COVERAGE=destfile=...`
运行，0.007 秒写出与 `run` 相同的报表和输出；在每个能编译的阶段，它的覆盖率文件与解释器的 id、哈希以及语句、分支、过程计数
完全相同（演练逐程序比较）。没有决策：编译后程序的 C2 和 MC/DC 尚未实现，docs/coverage.md 已说明。491 个位置全有 `file`、
`line`、`column`、`copy`；`copy/FOOTER.cpy` 的 6 个有复制链。copybook 改坏时 `compile` 以退出码 1 拒绝，给出语句位置，
不写任何文件。

#### Java

每个套用 JaCoCo 0.8.16 的 agent 运行 `cobaltite test --java`。JaCoCo 来自 Maven Central，已核对仓库给出的 SHA-1
（agent `4325ec32eef129534b61041814d25ec88e3023ce`，命令行 `00718402b9bf534b3c8dceb66408b3c568907e64`），
许可为 Eclipse Public License 2.0：

    JAVA_TOOL_OPTIONS="-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=out/TESTMATH.exec,append=true,classdumpdir=out/TESTMATH-classes" \
      cobaltite test --java --json --project . -report:noprintfile src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl
    java -jar org.jacoco.cli-0.8.16-nodeps.jar report out/TESTMATH.exec --classfiles out/TESTMATH-classes \
      --sourcefiles . --xml out/TESTMATH.xml --csv out/TESTMATH.csv

- 三个套在 Java 中与解释器一样通过（4、3、3 个用例），每套 3.7 到 5.7 秒（javac，加上每个用例一个 JVM）。
- `classdumpdir` 保留实际运行的类：`test --java` 在结束时删除编译目录，而 JaCoCo 出报告需要同样的类文件。每个套单独出报告，
  因为各套运行时类同名。
- 报告统计程序类的行和分支，如 UTIL001 15 行中覆盖 13 行、3 个分支中覆盖 2 个，ORD007 42 行中覆盖 41 行。
- 报告列的是 `Util001.java` 之类，不是 COBOL 文件：JaCoCo 不读 `test --java` 写进每个类的 JSR-45 SMAP
  （`*S COBOL`、`+ 1 src/common/UTIL001.cbl`）。从 JaCoCo 数据报告 COBOL 行尚未实现，记在 [todo.md](../todo.md#ai-loop-rehearsal-2026-12-20)。
- 样例 packed 项加 `VALUE 0`，是因为上表中 Java 的缺陷。

### 图与 ArcadeDB

生成项目的 `analyze` 写 24 个单元、3442 行：25 个 Program（24 个项目程序，另一个是没有来源、`analysed: false` 的内置
mfunit.cpy 例程 `MFU_ASSERT_FAIL_Z`）、11 个 Paragraph、384 个 Statement、157 个 BasicBlock、448 个 DataItem、2 个
FileDescription、2 个 File、5 个 Table、13 个 Column；395 条 CONTAINS、157 条 HAS_BLOCK、172 条 FLOWS_TO、5 条
PERFORMS、197 条 DEFINES、253 条 HAS_PART、1 条 REDEFINES、1 条 OVERLAPS、2 条 ASSIGNED_TO、2 条 HAS_RECORD、510 条
USES、488 条 REACHES、8 条 READs、10 条 WRITEs、30 条 CALLS、164 条 PASSES，共 2395 条边。所有带位置的顶点都有
`file`、`line`、`column`、`copy`；copybook 的 208 个顶点都有复制链；没有指向不存在顶点的边；顶点在边之前。

没有 `Copybook` 顶点和 `COPIES` 边，虽然 docs/graph-export.md 列出了它们：查询 ORD001 的 copybook 返回空。文件和表
相关边的标签是 `READs`、`WRITEs`（小写 s），文档写的是 `READS`、`WRITES`。

底层用 `IMPORT DATABASE orders_drill file:///import/orders_drill.ndjson`（服务器端点，1.1 MB 用 0.26 秒）导入 ArcadeDB
26.12.1，服务器必须带 `-Darcadedb.server.restoreImportAllowLocalUrls=true` 启动，`tools/arcadedb.sh` 现在会设置它。
不带该设置时服务器拒绝 `file://` URL（HTTP 403，`RestoreImportUrlNotAllowedException`）；加上后 graph.rs 的两个忽略测试
通过。`schema.sql`（160 条语句）用 0.85 秒。9 条底层查询各用 0.001 到 0.007 秒：

| 查询 | 结果 |
|---|---|
| 程序数 | 25 |
| ORD001 调用的程序 | ORD002、ORD003、ORD004、ORD005、ORD006、ORD008、ORD011、SQL001、SQL003、SQL004、SQL005 |
| 调用 UTIL002 的单元 | `src/batch/ORD008.cbl`、`src/tests/TESTMATH.cbl` |
| 读 CUSTOMER 的语句 | 1 |
| ORD001 的 copybook | 无（没有 `COPIES` 边） |
| ORD001 中 case 为 `at-end` 的块 | 1 |
| 使用 ORD003 的 LINE-AMOUNT 的语句 | `statement:ORD003//#2` |
| 表 | AUDIT_LOG、CUSTOMER、ORDER_HEADER、ORDER_LINE、STOCK |
| 没有来源的程序 | `program:MFU_ASSERT_FAIL_Z` |

### 增量层：重算哪些

`analyze --base <上一阶段>/manifest.json` 以上一阶段为基准。上层在 `changes.json` 列出单元，并且只为变化和新增的单元写
`units/<unit>.jsonl`；演练检查了两者一致。它的 `apply.sql` 在上一阶段上层之后应用到同一个库，查询验证了每处改动。

| 阶段 | `changed` | `added` | `removed` | 原因 | `analyze --base` |
|---|---|---|---|---|---|
| change-program | ORD010 | | | 改动的程序 | 0.61 秒，写 1 个单元 |
| change-copybook | ORD001、ORD002、ORD003、ORD004、ORD008、ORD011、TESTORD | | | 复制 ORDHEAD 的 7 个单元 | 0.62 秒，7 个单元 |
| delete-program | ORD001 到 ORD008、ORD011、TESTORD | | ORD009 | ORD003 和 TESTORD 确实变了；另外 8 个因为从 `src/batch` 复制 copybook，该目录的列表变了 | 0.60 秒，10 个单元 |
| add-program | ORD001 到 ORD008、ORD011 | ORD012 | | ORD001 确实变了；另外 8 个同上 | 0.61 秒，10 个单元 |
| mistake-in-copybook | ORD001、ORD002、ORD003、ORD005、ORD008、TESTORD | | | 复制 ORDLINE 的 6 个单元 | 0.75 秒，6 个单元 |
| fixed | ORD001、ORD002、ORD003、ORD005、ORD008、TESTORD | | | 同样 6 个 | 0.61 秒，6 个单元 |

所以改一个程序只重算 24 个单元里的 1 个，改 copybook 重算复制它的单元。在 `src/batch` 新增或删除程序时，同目录里所有带
COPY 的单元也会重算：单元 key 会哈希它查找 copybook 的目录列表，而列表含目录里的所有文件，不只是 copybook。add-program
里有 8 个其实没变的单元（如 ORD005）；若列表只看 copybook 扩展名，它们可以保持不动。上层 manifest 列出项目的全部单元，
包括底层的，而 `units/` 只放写出的单元。

ArcadeDB 上层同理：执行 `apply.sql` 后，ORD010 的 IF 文本为 `300.00`，ORD001 有 `data:ORD001/ORD-HEADER.ORD-PRIORITY`，
没有 ORD009 时程序数为 24，新增后出现 `program:ORD012`。

### 测试运行器对源文件的要求

`cobaltite test` 的第一个源是测试套，后面是它调用的程序。把其他测试套也传进去会退出 42：
`not supported: MFUT_MoneyText in TESTFMT, which is not the first program, the test suite; no page tells whether the runner looks in other programs`。
AI 跑全部测试时，要给每个套各自调用的程序。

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
