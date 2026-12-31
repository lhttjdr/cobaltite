# 覆盖率

[English](../../execution/coverage.md) · 简体中文 · [日本語](../../ja/execution/coverage.md)

运行的语句、分支、条件和 MC/DC 覆盖率及其报告。

相关：[mfunit](mfunit.md) · [json](../using/json.md) · [ai-loop](../ai/ai-loop.md) · [文档目录](../README.md#文档目录)

`cobaltite run --coverage[=<file>]` 统计一次运行执行了哪些语句、过程和分支，并把计数累加到文件里（不给文件名时为 `cobaltite-coverage.json`），就像 JaCoCo 的 agent 在 `append=true` 时那样（也可用 `COBALTITE_COVERAGE`）：语句（C0）、分支（C1）、条件（C2）和 MC/DC，在解释器和编译后的程序中都可以，并有报告（text、LCOV、JaCoCo XML、Cobertura、HTML）和合并；Java 由 JaCoCo 统计，`cobaltite coverage jacoco` 把它的报告映射到 COBOL 的行。

## 统计什么

- 每条语句，也包括什么都不执行的语句（如 `CONTINUE`），以及从未执行到的语句（计数为 0）。
- 每个节和段落，控制每进入一次就计一次，无论是顺序执行进入、`PERFORM` 还是 `GO TO`。
- 每个分支的每条边，也包括源码里没有相应短语的边，如没有 `ELSE` 的 `IF` 的 `false`。边的名称与 CFG 导出的边相同（docs/ai/graph-export/README.md，“Control flow”）：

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

`SEARCH` 和 `SEARCH ALL` 不统计分支和条件：`AT END` 和 `WHEN` 中的语句说明控制到了哪里。含 `SEARCH ALL` 的程序加上 `--coverage` 后与不加时运行相同，编译后的程序也一样。下例中 `WHEN` 的 `DISPLAY` 计数为 1，`AT END` 的为 0：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. cities.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CITIES VALUE "LISBON MADRID ROME   ".
   02 CITY PIC X(7) OCCURS 3 ASCENDING KEY IS CITY INDEXED BY I.
PROCEDURE DIVISION.
    SEARCH ALL CITY
        AT END DISPLAY "not found"
        WHEN CITY(I) = "MADRID" DISPLAY "found"
    END-SEARCH
    STOP RUN.
```

```console
$ cobaltite run --free-format --coverage cities.cbl
found
```

测试：crates/cobaltite-interp/tests/coverage.rs 的 `branches_and_statements` 和 `branches_of_files`，每类分支一个小程序，固定它应有的计数；apps/cobaltite-cli/tests/coverage.rs 的 `counts_of_runs_are_added` 测试文件，`search_all_is_counted` 和 `the_example_of_search_all_runs` 测试 `SEARCH`。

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


## 代理：COBALTITE_COVERAGE

与 JaCoCo 的 agent 一样，环境变量为脚本里的每个 `cobaltite run` 打开计数，不必写 `--coverage`，程序启动的子进程也会继承它：

    COBALTITE_COVERAGE=destfile=<file>,append=<true|false>,sessionid=<name>

不给 `destfile` 时为 `cobaltite-coverage.json`；其中的 `%p` 是进程号，`%t` 是毫秒时间，用于每个进程一个文件。`append` 默认为 `true`；`false` 时重写该文件。`sessionid` 把计数放在一个会话下：各会话的计数分开保存，报告的 `--session` 只显示其中一个。没有 `=` 时，变量就是文件名。

## 合并和报告

- `cobaltite coverage merge -o <out> <files>` 把覆盖率文件相加：同一程序（同一 id、文件、hash 和会话，且文本由同样的语句复制进来，见[文件](#文件)）的计数相加，其余保留。
- `cobaltite coverage report [--format text|lcov|jacoco|cobertura|html] [-o <path>] [--session <name>] <files>` 写出报告（不给文件时为 `cobaltite-coverage.json`）：
  - `text`（默认）：每个文件的行、分支和函数；
  - `lcov`：`SF`、`FN`/`FNDA`、`BRDA`、`DA`、`LF`/`LH`、`BRF`/`BRH`、`end_of_record`，供 VS Code 等显示 LCOV 的编辑器使用；
  - `jacoco`：JaCoCo 的 XML（`report.dtd`），有 `line nr mi ci mb cb` 和计数；
  - `cobertura`：Cobertura 的 XML（`coverage-04.dtd`），有 `condition-coverage`；
  - `html`：`index.html` 和每个文件一页，目录：源码各行标为 `hit`、`miss` 或 `na`（没有语句），行尾给出分支。

一行上有语句被执行，该行就算覆盖。语句从未执行的分支显示为未取到（LCOV 中为 `-`）。函数是节和段落。copybook 的行报告在 copybook 下。测试：apps/cobaltite-cli/tests/coverage.rs 的 `agent_sessions_merge_and_reports`。


这些命令、`run` 和编译后的程序都不会覆盖不是覆盖率的文件：[覆盖哪些文件](../using/written-files.md)。

## 编译后的程序

`cobaltite compile --coverage` 像 gcc 的 `--coverage` 一样，把语句、过程、分支以及条件（C2）和 MC/DC 的计数放进编译后的程序。程序在设置了 `COBALTITE_COVERAGE` 时运行（`destfile`、`append`、`sessionid`、`%p`、`%t` 与 `run` 相同），运行时写出同样的 JSON 文件，ID、位置和 hash 相同，并像 `run --coverage` 那样累加到文件里。`cobaltite coverage merge` 和 `report` 对 `run` 的文件和编译后的程序的文件一视同仁。测试：apps/cobaltite-cli/tests/coverage.rs 的 `compiled_program_counts_into_the_same_file`。

## Java

JaCoCo 统计翻译出的 Java；`cobaltite coverage jacoco` 把它的报告映射回 COBOL，写进与 `run --coverage` 相同的文件。

- `cobaltite java --classes -o <folder>` 用 javac 编译翻译出的 Java，并给每个类加上 JSR-45 的 SMAP（`SourceDebugExtension`）：每行 COBOL 及为它写的 Java 行，供调试器使用；在厂商节 `cobaltite` 中还有每行 Java 所属语句的位置 `file:line:column`。`cobaltite test --java` 也给测试套件的类加上它。
- JaCoCo（0.8.16）不读 SMAP：它的报告写的是 Java 的文件和行。
- `cobaltite coverage jacoco <report.xml> <classes> [--record <file>] [-o <file>] [options] <sources>` 读 JaCoCo 的 XML 报告（`java -jar jacococli.jar report <exec> --classfiles <classes> --xml <report.xml>`）和类中的 SMAP，把程序的过程、语句和分支加到文件中（不给 `-o` 时为 `cobaltite-coverage.json`），id、位置和散列与 `run` 相同。源文件和选项与给 `cobaltite java` 的相同。
- JaCoCo 只给出是否执行，不给次数：每个计数是 1 或 0。它的报告中没有条件（C2）和 MC/DC，文件中也没有 decisions。

### 运行时写下记录

**JaCoCo 未覆盖的行可能执行过。** `STOP RUN`、被调用程序的 `GOBACK` 和运行时错误以异常离开翻译后的程序，而 JaCoCo 不把异常离开的行算作覆盖：即运行在其中结束的 `PERFORM` 或 `CALL`，以及紧接在它之前的内容。只要您要求，Java 运行时就会写下这些行：

1. 运行时在 JaCoCo 的 agent 之外加上属性 `-Dcobaltite.record=<file>`。每次运行都追加到该文件，与 JaCoCo 追加自己的文件一样。
2. 把该文件交给命令：`coverage jacoco … --record <file>`。
3. 让 `.java` 文件留在类文件旁边，即 `cobaltite java --classes` 写出的样子。

没有记录时，只给出已覆盖的内容；**其余一律为未知**，不写入文件。

受影响的有：

- 不带 `--record` 调用 `coverage jacoco` 的脚本：文件中不再有 0。请加上该属性和选项。
- 读取这类文件百分比的人：百分比只按已知部分计算。`run --coverage` 对全部内容准确计数。
- 程序不受影响：没有该属性时，运行时什么也不做。

下面的程序在第二个 `PERFORM` 中结束：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. ends.
PROCEDURE DIVISION.
MAIN.
    PERFORM SAVES.
    PERFORM LEAVES.
    DISPLAY "never".
SAVES.
    DISPLAY "saved".
LEAVES.
    DISPLAY "bye".
    STOP RUN.
UNUSED.
    DISPLAY "unused".
```

```sh
cobaltite java --free-format --classes -o classes ends.cbl
java -Dcobaltite.record=ends.record -javaagent:jacocoagent.jar=destfile=ends.exec -cp classes Ends
java -jar jacococli.jar report ends.exec --classfiles classes --xml ends.xml
cobaltite coverage jacoco ends.xml classes --record ends.record -o ends.json --free-format ends.cbl
```

最后一条命令在标准错误上说明它不知道什么：

```text
ENDS: not known: 1 statement. An exception left their paragraph.
```

| | `run --coverage` | 带 `--record` | 不带 |
| --- | --- | --- | --- |
| `PERFORM SAVES` | 1 | 1 | 1 |
| `PERFORM LEAVES` | 1 | 1 | 未知 |
| `DISPLAY "never"` | 0 | 未知 | 未知 |
| `UNUSED` 及其 `DISPLAY` | 0 | 0 | 未知 |

不带 `--record ends.record` 时，消息为：

```text
ENDS: not known: 3 statements, 1 section or paragraph. The report does not tell what an exception left. Run it with -Dcobaltite.record=<file> beside the agent of JaCoCo, and give --record <file>.
```

### 给出什么

| | 1 | 0 |
| --- | --- | --- |
| 语句 | 它的某一行已覆盖或在记录中，或它的短语（`UNTIL`、`VARYING`、`WHEN`、`SORT` 的文件）的某一行如此，或其中的语句已执行 | 都没有，且没有异常离开它所在的段落 |
| `IF` 和 `EVALUATE` 的边 | 其后的语句已执行，或不可能走了别的边 | 其后的第一条语句未执行，或该 `IF`、`EVALUATE` 未执行 |
| 其他语句的边 | 其后的语句已执行；带 `TEST AFTER` 时除外 | 该语句未执行 |
| 段落 | 其中的语句已执行 | 它的第一条语句未执行 |
| 节 | 第一个段落之前的语句已执行，或针对该节的 `PERFORM` 或 `GO TO` 已执行 | 其中什么都未执行 |

其余均为未知：

- 异常离开的段落中的其他行，例如上面的 `DISPLAY "never"`；
- 没有 Java 代码的语句，例如 `CONTINUE`，或程序末尾的 `STOP RUN`；
- `true` 也走过时，没有 `ELSE` 的 `IF` 的 `false`；以及 `READ` 或循环中没有自己的行的边；
- 几个程序都复制，或一个程序多次复制的 copybook：行不说明是哪一份副本；
- 含有 `ENTRY` 语句的段落，以及只有其中某个段落被执行过的节；
- `cobaltite test --java` 的测试套件中所有未覆盖的内容：该命令不保留 `.java` 文件，agent 的 `classdumpdir` 只保留类文件。

### 记录何时不算数

此时未覆盖的内容一律为未知。消息指出是哪次运行，并说明怎么做：

| 这次运行 | 怎么做 |
| --- | --- |
| 没有记录 | 带上该属性运行。旧版本 cobaltite 的运行时不认识它：请重新翻译程序。然后重新生成 `jacoco.exec` 和记录 |
| 由您自己的 `main` 或测试框架启动 | 用程序自己的类启动 |
| 程序运行时被外部终止 | 让它自行结束 |
| 在超过 1024 层调用的深处出错 | `-XX:MaxJavaStackTraceDepth=1000000` |
| 出错时 Java 没有给出跟踪 | `-XX:-OmitStackTraceInFastThrow`，并去掉 `-XX:-StackTraceInThrowable` |
| 用满了 JVM 的栈或内存 | 用 `cobaltite run --coverage` 统计 |
| JaCoCo 没有在结束时一次写出 | 用 `-javaagent` 和 `output=file` 运行，不用 `jmx=true`，也不用事先插桩的类 |
| 与另一次运行的 `sessionid` 相同 | 各用各的，或不指定 |
| 没有测量某个类，或运行的是它的另一份文本 | 测量该类，并在每次翻译后重新生成 `jacoco.exec` 和记录；其他类照常给出 |

生成报告时，`--classfiles` 必须是交给 `coverage jacoco` 的同一个文件夹：若是另一次构建的类，JaCoCo 会把一切都报为未覆盖，而命令无法察觉。

测试：apps/cobaltite-cli/tests/coverage.rs 的 `java_classes_carry_the_cobol_lines` 和 `jacoco_report_maps_to_the_cobol`（同一程序在解释器中和在带 JaCoCo agent 的 Java 中，逐条语句对照），以及 `jacoco_report_maps_phrases_to_their_statements` 和 `jacoco_report_tells_nothing_false_of_loops_in_copybooks`；还有 apps/cobaltite-cli/tests/jacoco.rs 的测试，包括本例和所有测试的程序。除第一个外都需要 `JACOCO_LIB` 或 `~/jacoco/lib` 中有 JaCoCo 的 `jacocoagent.jar` 和 `jacococli.jar`。

## 单元测试

`cobaltite test --coverage[=<file>]` 或 `COBALTITE_COVERAGE` 像 `run --coverage` 统计一次运行那样统计 Micro Focus Unit Testing Framework 的测试用例（[mfunit.md](mfunit.md)），每个测试用例放在它自己的会话中。这里的覆盖率是 Cobaltite 自己的功能：没有 MFUnit 页面提到它。

- 每个测试用例像在自己的进程中一样运行（`-process:separate`、`-isolate:true`，GUID-E3D17BF8）。程序本身、设置、测试用例和拆卸（GUID-E6B7EBE0）一起统计，测试用例结束时把计数加到文件中，失败或出错时也一样。
- 会话名是测试用例的名字（`MFUT_One`）；`COBALTITE_COVERAGE` 带 `sessionid` 时为 `<sessionid>/<测试用例>`。`cobaltite coverage report --session MFUT_One` 显示一个测试用例执行了什么；不带 `--session` 时报告把它们全部相加。
- `destfile` 和 `append` 与 `run` 相同。`append=false` 时在本次运行的第一个测试用例重新创建文件，其余的加到其中。文件名中不能有逗号，因为 `COBALTITE_COVERAGE` 用逗号分隔选项。
- 带 `--compiled` 时，套件带计数编译（与 `compile --coverage` 相同），每个测试用例的运行时把计数加到同一个文件，id、位置、哈希和会话都与解释器相同。这时 `%p` 是各测试用例的进程号。进程被信号终止的测试用例（例如崩溃或 `kill`）不写计数：运行时在运行结束时写计数，运行时错误之后也写，但信号在此之前就结束了进程。
- 以 32 拒绝：与 `--java` 一起给出的 `--coverage` 或 `COBALTITE_COVERAGE`（Java 中由 JaCoCo 统计，见 [Java](#java)），以及只用于 `run` 的 `output=tcpserver`。

测试：apps/cobaltite-cli/tests/unit_test.rs 的 `test_cases_count_coverage`。

## 程序运行中导出

在 `cobaltite run` 中，运行时间长的程序可在运行时导出计数，与 JaCoCo 的 agent 的 `output=tcpserver` 相同：`COBALTITE_COVERAGE=destfile=...,output=tcpserver[,address=host:port]` 使它监听，不给地址时为 `127.0.0.1:6300`。`cobaltite coverage dump [--reset] [--address host:port] [-o <file>]` 经该套接字取得计数，写到 `cobaltite-coverage-dump.json` 或 `-o` 给出的文件；带 `--reset` 时程序从 0 重新计数，使测试的每一步可以单独度量。运行结束时写的文件包含最后一次清零之后的计数。无法在该地址监听时（例如另一个程序占用了它），运行在程序开始之前以 2 结束，消息中给出该地址。`coverage dump` 最多等待回答 60 秒。测试：apps/cobaltite-cli/tests/coverage.rs 的 `dump_and_reset_while_running` 和 `tcpserver_which_cannot_listen`。
## 文件

JSON，使用 JSON 输出和 CFG/DFD 导出共用的 ID 和位置写法（docs/ai/graph-export/README.md，“Ids”和“Positions”）：

- `programs`：每个程序的 `id`（`program:SHOP`、`program:OUTER/INNER`，名字与图里相同，见[程序的名字](../ai/graph-export/README.md#程序的名字)）、`file` 和 `hash`（它经过 `COPY` 和 `REPLACE` 之后的文本的 SHA-256）；使用 `--project` 时，若项目里另一个文件也有同一 id 的程序，id 为 `program:SHOP@src/shop.cbl`，与图一致，为此会解析项目里每个程序文件以取得程序名；
- `procedures`：`id`（`section:SHOP/MAIN`、`paragraph:SHOP/MAIN/FIRST-PARA`，不属于任何节的段落为 `paragraph:SHOP//PARA`）、`position` 和 `count`；
- `statements`：`id`（`statement:SHOP/MAIN/FIRST-PARA#1`，第一个段落之前为 `statement:SHOP//#1`，节中第一个段落之前为 `statement:SHOP/MAIN/#1`，在每个段落里从 1 起，嵌套语句按文本顺序）、`kind`、`position` 和 `count`。ID 就是图中同一语句的 ID，两者可以按它连接；程序多次复制的 copybook 中的语句只有一项，ID 是第一份副本的，计数是所有副本之和；
- `branches`：`statement`、`case`、`position` 和 `count`；
- `decisions`：`statement`、`position`、`conditions`（每个有 `position`、`within`、`true`、`false`、`not_evaluated` 和 `mcdc`）和 `vectors`（`values` 写作 `TF-`、`outcome` 和 `count`），按向量累加。

位置是 `{file, line, column, copy}`：文件相对于当前文件夹，用 `/` 分隔；行和列从 1 起；`copy` 是把这段文本复制进来的语句（`COPY`、`EXEC SQL INCLUDE`、`-INC` 和 `++INCLUDE`），最外层在前。copybook 里的语句以 copybook 为文件。

一次运行的计数累加到文件中同一程序的计数上：id、文件和 hash 相同，而且文本由同样的语句复制进来。源码改了的程序 hash 不同，与旧的并列保存。每个计数加到 ID 和位置都相同的那一项上；其中一个文件缺少某些项时也是如此，例如 `coverage jacoco` 写的文件。

文件不记录 ID 和位置的格式：旧版本用别的 ID 或位置写的计数会留在新的旁边，所以请重新开始一个文件，并重新编译用 `--coverage` 编译的程序。旧版本编译的程序按那个版本的规则累加计数，加到现在的文件上时，可能把同一位置写两次。ID 不同的有：

- 方法（[程序的名字](../ai/graph-export/README.md#程序的名字)，格式 19）；
- 带 `AT END` 的 `SEARCH` 之内及其后的语句：旧版本中 `WHEN` 的编号在 `AT END` 之前；
- 同时带某个短语及其 `NOT` 短语、且按以下顺序书写的语句，其内部及其后的语句：
  - `CALL` 和 `INVOKE`：`ON EXCEPTION` 写在 `NOT ON EXCEPTION` 之前；
  - 其他所有语句：`NOT` 短语写在前面，例如 `READ` 中 `NOT AT END` 在 `AT END` 之前，或 `STRING` 中 `NOT ON OVERFLOW` 在 `ON OVERFLOW` 之前；
- 声明节中第一个段落之前的语句：现在 `USE` 是第一条；
- 节中第一个段落之前的语句：旧版本为 `statement:SHOP/MAIN#1`，`#` 之前没有 `/`；
- 同一段落中第二次复制同一 copybook 之后的语句。

`copy` 不同的是由 `EXEC SQL INCLUDE`、`-INC` 和 `++INCLUDE`（包括注释行中的 `++INCLUDE`）复制进来的文本：旧版本不给出 `copy`，或者给出同一文件的某条 `COPY`。

图的 ID 在两个版本中相同。

测试：apps/cobaltite-cli/tests/coverage.rs 的 `ids_are_those_of_the_graph`、`counts_are_added_by_their_statements` 和 `counts_of_an_older_file`，以及 apps/cobaltite-cli/tests/three_ways.rs 的 `ids_of_coverage_are_those_of_the_graph`（使用所有测试的程序）。
