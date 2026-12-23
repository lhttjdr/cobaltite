# 图导出：控制流与数据流的 JSON lines（格式 13）

`cobaltite analyze` 输出的 JSON lines：每个程序的控制流和数据流，供图数据库使用。

相关：[ai-loop](ai-loop.md) · [json](json.md) · [performance](performance.md) · [文档目录](README.md#文档目录)

状态：格式 13（2026-12-23：在格式 12 基础上，类的工厂、对象、`CLASS-OBJECT` 和方法有了各自的 ID，见 [ID](#id)；格式 12，2026-12-22：在加入 IBM MQ 调用的格式 11 基础上，`REACHES` 改为经过共享的 `Definitions` 顶点，见[数据流](#数据流)），2026-12-21 已实现（大小与速度见[压缩与速度](#压缩与速度)）。每一部分都有测试固定其输出（见[测试](#测试)）。

`cobaltite analyze` 为项目里的每个程序输出语句级控制流图和数据流，并输出把程序连起来的调用、文件、表和 CICS 数据。输出是一张由带类型的顶点和带类型的边组成的图，每行一个 JSON 对象，供图数据库使用。它按 ArcadeDB 设计，底层用的是 ArcadeDB 的 Neo4j 导入器能读的格式。

- [命令](#命令)
- [分层](#分层)
- [行格式](#行格式)
- [ID](#id)
- [位置](#位置)
- [顶点](#顶点)
- [边](#边)
- [控制流](#控制流)
- [数据流](#数据流)
- [程序之间](#程序之间)
- [未知](#未知)
- [单元、键与清单](#单元键与清单)
- [上层](#上层)
- [控制级别](#控制级别)
- [摘要级别](#摘要级别)
- [下钻到单个程序](#下钻到单个程序)
- [导入 ArcadeDB](#导入-arcadedb)
- [压缩与速度](#压缩与速度)
- [测试](#测试)
- [基于哪些现有分析](#基于哪些现有分析)

## 命令

```
cobaltite analyze --project <dir> -o <base> [--level full|summary] [--compress gzip|none]
cobaltite analyze --project <dir> --base <base>/manifest.json -o <upper> [--whole-callers] [--apply-sql]
```

- `--project <dir>`：项目及其设置 `cobaltite.toml`，与 `export`、`find` 相同：源文件、方言、格式、编码、copybook 路径、SQL 预编译器、CICS。
- `-o <dir>`：输出目录。每次重新写，原有内容会被删除。
- `--base <manifest>`：输出上层，即与该底层的差异。不给这个选项时输出底层，即整个项目。
- `--whole-callers`：在上层里，把与其他程序之间的边有变化的程序整个作为一个单元输出。适用于索引工具只能整程序替换的情况。
- `-j, --jobs <n>`：同时分析的文件数，每个文件一个线程（默认每个 CPU 一个，最多 12 个，因为每个线程持有约 128 MB 的解析结果：不超过可用内存的一半，也不超过 1.5 GB）。与 `check` 一样，线程数不同，输出相同。
- `--compress gzip|none`：默认 `gzip`：`graph.ndjson.gz` 和 `upsert.jsonl.gz` 是 gzip（每段 8 MB，多线程压缩，所以任何 `-j` 下字节都相同）。ArcadeDB 26.12.1 的 `IMPORT DATABASE` 能导入 `.gz`，不能读 `.zst`。`none` 写纯文本的 `graph.ndjson` 和 `upsert.jsonl`。
- `--level full|control|summary`：默认 `full`，完整的图。`control` 是除数据的到达定义（`Definitions` 顶点以及 `DEFINES_INTO` 和 `REACHES` 边）之外的完整图（[控制级别](#控制级别)）。`summary` 只写程序、例程、copybook、文件、文件描述、表、列、容器、事务、节、段落以及 CALL 和 EXEC CICS 语句，程序与其节、段落之间的 CONTAINS，以及 COPIES、到文件描述的 DEFINES、ASSIGNED_TO、STARTS、CALLS、RUNS：没有其他语句、基本块、数据项、`Definitions`、DEFINES_INTO、REACHES、USES、PASSES（[摘要级别](#摘要级别)）。清单记下级别，底层只能在自己的级别下使用。
- `--apply-sql`（配合 `--base`）：同时写 `apply.sql`，即 `delete.jsonl` 和 `upsert.jsonl` 的 ArcadeDB 脚本。不加这个选项就不写。
- `--program <name>`：只写一个程序的底层，即它源文件所在的单元在完整级别下的图（[下钻到单个程序](#下钻到单个程序)）。
- `--stats`：按顶点、边的类型打印图的行数和字节数，从大到小。
- `--units-plain`：单元文件写成普通的 `.jsonl`，不写二进制的 `.cgu.gz`（调试用）。

只要输出写成功，退出码就是 0，即使有程序分析失败。这些程序和原因记在清单里，见[未知](#未知)。

## 分层

索引工具按层保存这张图：

- **底层**：整个项目，由 `analyze -o <base>` 生成，只导入一次。
- **上层**：只含与某个底层的差异，由 `analyze --base` 生成。它不是与上一次运行的差异：每个上层都相对它指定的那个底层来算。上层可以丢弃，再从同一个底层重新生成。

两层里的 ID 相同，所以上层按 ID 替换底层的顶点和边。

## 行格式

每行一个 JSON 对象，格式是 Neo4j 的 APOC 导出格式（`apoc.export.json.all`），ArcadeDB 的 Neo4j 导入器能读（ArcadeDB 手册 26.11.1，§7.5 "Neo4j Importer" 和 §7.5.12 "Importing a Neo4j database"）。

顶点：

```json
{"type":"node","id":"paragraph:PAYROLL//MAIN","labels":["Paragraph"],"properties":{"unit":"src/payroll.cbl","name":"MAIN","file":"src/payroll.cbl","line":12,"column":8,"end_line":20,"end_column":30}}
```

边：

```json
{"type":"relationship","id":"e0a1b2c3d4e5f6a7","label":"PERFORMS","start":{"id":"statement:PAYROLL//MAIN#3","labels":["Statement"]},"end":{"id":"paragraph:PAYROLL//CALC","labels":["Paragraph"]},"properties":{"id":"statement:PAYROLL//MAIN#3 PERFORMS paragraph:PAYROLL//CALC","unit":"src/payroll.cbl","thru":"paragraph:PAYROLL//CALC-END"}}
```

规则：

- 每个顶点只有一个 label，即它的类型。
- 键按 APOC 的顺序写：先 `type`，再 `id`，然后是其余的键。ArcadeDB 的 `IMPORT DATABASE` 只有在文件里出现 `"type":"node","id":"` 这段文本时，才把它当作 Neo4j 导出（在 ArcadeDB 26.12.1 上试过），所以按字母排序的键导入不了。
- 顶点的 APOC `id` 就是我们的 ID：导入器用它把边接到顶点上，并把它存进顶点的属性 `id`。所以顶点的 `properties` 里没有 `id`（有的话导入器会把它改名为 `_id`）。
- 边的 APOC `id` 只是一个短的本地键：`e` 加边在文件里的编号（`e1`、`e2`……），按写出顺序计数。我们的边 ID 在属性 `id` 里，导入器原样保留边的属性。（单元文件里用边 ID 的 FNV-1a 哈希，16 个十六进制数字，见[单元文件](#单元文件)。）导入器的记录 ID（RID）是它内部的，不使用。
- 值为空的属性（空列表、空字符串或 false；`found` 和 `analysed` 保留 false）不写。
- 属性是平的：字符串、数、布尔值和字符串列表。APOC 导出里没有 map，所以位置拆成几个属性来写（[位置](#位置)）。
- 值为空的属性省略：空列表、空字符串、`null`，以及除 `found` 和 `analysed` 外的 `false`（所以没有 COPY 语句的位置不带 `copy`）。
- 一个文件里，所有顶点在所有边之前，与 APOC 导出相同。
- 程序的每个顶点和边都有属性 `unit`，即它所属的单元（[单元](#单元键与清单)）。程序之间共享的顶点（文件、表、列、copybook、容器）是 `"unit":"shared"`。

## ID

ID 写作 `<kind>:<name>`。kind 把不同类型的 ID 分开，例如嵌套程序 `program:A/B` 与节 `section:A/B`。名字一律大写，与 COBOL 比较名字的方式一致。

| kind | 名字 | 例 |
|---|---|---|
| `program` | PROGRAM-ID；嵌套程序为 `OUTER/INNER`；类、方法和重复的名字见[程序的名字](#程序的名字) | `program:PAYROLL`、`program:SHOWS/OBJECT/show(V:S9(9):BINARY)` |
| `section` | `PROG/SECTION` | `section:PAYROLL/MAIN-SECTION` |
| `paragraph` | `PROG/SECTION/PARA`；不属于任何节的段落节名为空：`PROG//PARA` | `paragraph:PAYROLL//MAIN` |
| `statement` | `<段落名>#<n>`，段落里第 n 个语句，从 1 起，嵌套语句按正文顺序计数 | `statement:PAYROLL//MAIN#3` |
| `block` | `block:` 后接其第一个语句的 ID；没有语句的段落的入口为 `#0` | `block:PAYROLL//MAIN#3` |
| `data` | `PROG/` 加限定名，最外层在前，用 `.` 连接；FILLER 写作 `FILLER~n`，即其所在组里第 n 个，从 1 起 | `data:PAYROLL/EMP-REC.EMP-NAME` |
| `fd` | `PROG/` 加 SELECT 的文件名 | `fd:PAYROLL/EMP-FILE` |
| `file` | ASSIGN 的外部名，照程序里的写法 | `file:EMPFILE` |
| `table` | SQL 里写的表名，写了模式时带模式 | `table:HR.EMPLOYEE` |
| `column` | 表加列 | `column:HR.EMPLOYEE.SALARY` |
| `copybook` | copybook 的路径，相对项目 | `copybook:copy/emprec.cpy` |
| `container` | 通道加容器，取自 CICS 的字面量 | `container:PAYCHAN/RATES` |
| `transaction` | CICS 事务 ID | `transaction:PAY1` |
| `definitions` | 数据项在其 `data` ID 中的名字、`#`，以及该集合中各写的哈希的 16 个十六进制数字（[数据流](#数据流)） | `definitions:PAYROLL/EMP-REC.EMP-NAME#3ea514e648d761b4` |

语句：

- 过程部第一个段落之前的语句属于名字为空的段落：`PROG//#1`。
- 说明部分（declaratives）的节里的语句，段落名里带该节，与其他语句相同。
- 别的段落改了，语句 ID 不变。段落内部的改动只会挪动该段落里其后语句的 ID。

边的 ID 写作 `<from id> <LABEL> <to id>`。同一 label 的两条边连接同样两个顶点时，在 label 后加上边的 case：`block:P//A#1 FLOWS_TO[false] block:P//B#1`。

### 程序的名字

程序在 ID 里的名字是它的 PROGRAM-ID、CLASS-ID 等，大写，前面是包含它的程序的名字。没有这样的名字、或名字相同的程序，按下面的规则命名。`run` 的覆盖率用同样的名字（[coverage.md](coverage.md#文件)）。

- 类的工厂、对象和类对象（Micro Focus 的 `CLASS-OBJECT`，Object COBOL 4.1 lrooxt 的 17.4）为 `FACTORY`、`OBJECT` 和 `CLASS-OBJECT`；Micro Focus 的索引器为 `INDEXER`。什么也没给出名字的程序按其种类命名（`PROGRAM`、`METHOD`、`PROPERTY`、`ITERATOR`），所以没有 ID 以 `/` 结尾。
- 方法为名字加签名：USING 参数的类型，每个写作 `[V:|O:]<picture>[:<usage>][[n]]`（BY VALUE、BY OUTPUT；组项为 `G<字节数>`），如 `show(V:S9(9):BINARY,V:X)`。RETURNING 不在其中，与 Enterprise COBOL 的签名相同（6.4 Language Reference，"Method signature" 第 111 页，"Method overloading" 第 112 页）。所以增加、删除或移动一个重载不会改变其他 ID。
- 用字面量写的方法名保留大小写。Enterprise COBOL "以区分大小写的方式" 处理它（第 111 页）；Micro Focus 只在 OOCTRL(+F) 时把调用的方法名转成小写，为了 Java（HRLHLHOOXT01）。
- 名字里的 `%`、`/`、`~`、`,` 和 `@` 写作 `%25`、`%2F`、`%7E`、`%2C` 和 `%40`，所以 `@<unit>` 的 `@` 不会出现在名字里：字面量 `PROGRAM-ID. "P@X.CBL".` 是 `P%40X.CBL`，而不是单元 `X.CBL` 里的 `P`。
- 在同一个源文件里，同一程序内或顶层与前面同名的程序为 `NAME~n`，即该名字的第 n 个，从 2 起。只有两个 PROGRAM-ID 相同的顶层程序，或两个签名相同的方法（Enterprise COBOL 不接受，第 112 页）才会这样。
- 在一个项目的两个文件里，PROGRAM-ID 相同的两个程序加 `@<unit>`，如下。

项目里不同文件中 id 相同的两个程序，用它们的单元（文件路径）区分：`program:PAYROLL@src/old/payroll.cbl`。没有其他文件同名的程序保留原来的 id。

- 哪些：不在其他程序里、且项目里另一个文件也有同一 id 的程序。它们全都加 `@<unit>`，没有哪个保留原 id，所以 id 不取决于哪个文件先在。
- 位置：加在最外层程序的名字之后，它下面的每个 id 都一样：`paragraph:PAYROLL@src/old/payroll.cbl//MAIN`、`data:PAYROLL@src/old/payroll.cbl/EMP-REC`、`program:PAYROLL@src/old/payroll.cbl/INNER`，方法带签名：`program:SHOWS@src/shows.cbl/OBJECT/show(V:X)`。每个顶点的 `unit` 就是该路径，去掉 `@` 和单元即得不带它的 id。
- 与 `~n` 的关系：同一文件里的两个同名程序是 `NAME` 和 `NAME~2`（见上），`@<unit>` 只因其他文件而加。`src/t.cbl` 里有两个 `T`、`src/t2.cbl` 里有一个时，id 是 `T@src/t.cbl`、`T~2` 和 `T@src/t2.cbl`：`~n` 在文件内计数，`@<unit>` 区分文件。
- 清单的 `programs` 用这些 id 列出它们；这种程序的摘要带 `plain`，即不带 `@<unit>` 的 id。
- 对该名字的 CALL，以及写了它的 CICS 事务，连到其中每一个，带 `ambiguous`（[程序之间](#程序之间)）。
- 加入同一 id 的第二个程序，会使第一个的单元变化：它的 id 加上 `@<unit>`（[上层](#上层)）。删掉它，剩下的那个变回原样。
- 对这种名字的 `analyze --program NAME` 会报错并列出单元；`--program NAME@<unit>` 选其中一个（[下钻到单个程序](#下钻到单个程序)）。
- `run --coverage --project <dir>` 写出同样的 id（[coverage.md](coverage.md#文件)）。

## 位置

来自源码的顶点有这些属性：

| 属性 | 含义 |
|---|---|
| `file` | 文本所在文件，相对项目根，用 `/` 分隔；文本在 copybook 里时为该 copybook |
| `line`、`column` | 第一个字符；都从 1 起算；column 是物理行里的字符列（固定格式下第 8 列就是 8），按字符计，不按字节 |
| `end_line`、`end_column` | 最后一个字符（含）；没有时不写 |
| `copy` | 把这段文本带进来的 COPY 语句链，最外层在前，每项是该 COPY 语句的 `file:line:column`；不在 copybook 里的文本为 `[]` |

`check`、`run`、`test` 的 JSON 和覆盖率输出用同一套写法，在那里写成对象（`{"file":..., "line":..., ..., "copy":[{"file":...,"line":...,"column":...}]}`）。只有这里把属性拆平。

## 顶点

| 类型 | 是什么 | `id`、`unit` 和位置之外的属性 |
|---|---|---|
| `Program` | 程序，包括嵌套程序 | `name`、`source`（所在文件）、`dialect`、`entries`（ENTRY 名）、`using`（形参的 ID，按顺序）、`analysed`（分析失败时为 false） |
| `Section` | 过程部的节 | `name`、`declarative` |
| `Paragraph` | 段落 | `name` |
| `Statement` | 语句 | `verb`（`MOVE`、`EXEC SQL`、`EXEC CICS` 等）、`text`（源码原样，最多 200 个字符，按记号顺序生成：记号之间连续的空格、换行和注释写成一个空格，中间没有间隔的记号保持相连，如 `G-1`、`A-1B (3:2)`；续行的单词或字面量是一个整体；COPY REPLACING 或 REPLACE 的替换文本出现在被替换的位置，如 `(TAG)-WEEK` 写成 `PAYROLL-WEEK`）、`ends`：STOP RUN、GOBACK、EXIT PROGRAM 时为 `stop-run`、`goback`、`exit-program`；`mqi`：IBM MQ 的 CALL（`MQOPEN` 等；[IBM MQ](#ibm-mq)）；`bytes`：`text` 中某字符在源程序中的码位无法从文本得知时（[有两种码位的字符](#有两种码位的字符)） |
| `BasicBlock` | 依次执行的一串语句 | `statements`（这些语句的 ID，按顺序） |
| `DataItem` | 数据描述项 | `name`、`level`、`section`（`file`、`working-storage`、`local-storage`、`linkage` 等）、`picture`、`usage`（`display`、`binary`、`packed`、`national` 等）、`occurs`（最大次数）、`occurs_depending`、`redefines`（ID）、`offset`、`length`、`offset_varies`（[数据流](#数据流)） |
| `Definitions` | 一个数据项的、到达它某次读的那些写的集合（[数据流](#数据流)） | `item`（数据项的 ID）；没有位置 |
| `FileDescription` | 程序里的一个文件，即 SELECT 与 FD | `name`、`organization`（没写时为 `sequential`）、`access`（没写时为 `sequential`）、`assign`（照原写法）、`sort` |
| `File` | 外部文件，程序之间共享 | `name` |
| `Table` | SQL 表或视图 | `name`、`schema` |
| `Column` | 表的列 | `name` |
| `Copybook` | COPY 语句所指的 copybook | `path`（相对项目；cobaltite 自带的为 `<builtin>/...`）、`found`、`builtin`；没找到的还有按原文写的 `name` 和 `library` |
| `Routine` | CALL 所指的运行时例程：Micro Focus Unit Testing Framework、DL/I、Pro*COBOL 的例程；IBM MQ 的调用 | `name`、`kind`（`unit-test`、`dli`、`oracle`、`mq`），`mq` 时有 `page`（IBM MQ 参考的页面） |
| `Container` | CICS 容器 | `channel`、`name` |
| `Transaction` | CICS 事务 | `name` |

### 有两种码位的字符

`Statement` 的 `text` 中有字符在源程序中的码位不是把文本编码回去得到的码位时，带 `bytes`：按其文件的编码写出的文本，十六进制（每字节两位大写数字），用源程序中的码位。没有这种字符就没有 `bytes`，其他程序的行与以前相同。

- Shift_JIS 中 ≒ 是 X'8790'（NEC 第 13 区）和 X'81E0'（JIS X 0208），纊 是 X'ED40'（NEC 选定 IBM 扩展）和 X'FA5C'（IBM 扩展）；解码后每对都成为同一个字符。对 Micro Focus 来说两个码位是两个字符（HRLHLHDBCS0ZU902；[input.md](input.md#源程序的编码)）。
- 编码回去得到的码位按 WHATWG Encoding Standard：≒ 为 X'81E0'，纊 为 X'FA5C'。X'81E0' 的 `MOVE '≒' TO A` 没有 `bytes`；X'8790' 的则有 `bytes` `4D4F5645202787902720544F2041`。
- `bytes` 覆盖与 `text` 相同的字符（最多 200 个），间隔为一个空格（X'20'）。一个字面量可以同时有两种码位；来自 copybook 的语句用 copybook 中的码位。
- 这种字符的码位无法得知时也没有 `bytes`：与其 token 其余部分编码不同的文件中的字符，或读取器没有看到其自身字节的字符。ID 和名字仍是文本。
- 单元的键对其文件的字节做哈希（[单元、键与清单](#单元键与清单)），所以只改码位也会改变该单元；未改的单元保持键和行不变。

## 边

| label | 起点 | 终点 | 属性 | 单元 |
|---|---|---|---|---|
| `CONTAINS` | Program、Section、Paragraph | Section、Paragraph、Statement、嵌套 Program | `order` | 程序 |
| `HAS_BLOCK` | Paragraph；不在段落里的语句用 Section 或 Program | BasicBlock | | 程序 |
| `FLOWS_TO` | BasicBlock | BasicBlock | `case`（[控制流](#控制流)） | 程序 |
| `PERFORMS` | Statement（PERFORM、SORT、MERGE、XML PARSE、带 WHENEVER ... DO PERFORM 的 EXEC SQL） | Paragraph 或 Section | `thru`（ID）、`loop`（`once`、`times`、`until`、`varying`）、`test`（`before`、`after`；`once` 没有） | 程序 |
| `DEFINES` | Program | DataItem（01、77、66 级）、FileDescription | | 程序 |
| `HAS_RECORD` | FileDescription | DataItem | | 程序 |
| `HAS_PART` | DataItem | DataItem | `order` | 程序 |
| `REDEFINES` | DataItem | DataItem | | 程序 |
| `OVERLAPS` | DataItem | DataItem | | 程序 |
| `USES` | Statement | DataItem | `access`（`read`、`write`、`update`、`length`、`any`）、`implicit`、`mq_parameters`（[IBM MQ](#ibm-mq)） | 程序 |
| `DEFINES_INTO` | Statement（写） | Definitions | | 程序 |
| `REACHES` | Definitions | Statement（读） | | 程序 |
| `READS`、`WRITES` | Statement | FileDescription、Table、Column、Container | `host`（主变量的 ID）、`into`、`from` | 程序 |
| `ASSIGNED_TO` | FileDescription | File | | 程序 |
| `COPIES` | Program | Copybook | COPY 语句的位置（`file`、`line`、`column`，在 copybook 里的还有 `copy`） | 程序 |
| `CALLS` | Statement | Program、Routine | `static`（目标为字面量时为 true）、`via`（`call`、`link`、`xctl`、`start`） | links |
| `PASSES` | DataItem | DataItem | `order`、`passing`（`reference`、`content`、`value`、`commarea`）、`statement`（CALL 的 ID） | links |
| `STARTS` | Statement | Transaction | | 程序 |
| `RUNS` | Transaction | Program | | links |

## 控制流

每条 `FLOWS_TO` 边有一个 `case`：

| case | 出现在 |
|---|---|
| `next` | 正文里的下一个块，或有分支的语句之后的块 |
| `true`、`false` | IF |
| `when:<n>`、`when:other` | EVALUATE，第 n 个 WHEN，从 1 起；SEARCH WHEN |
| `at-end`、`not-at-end` | READ、RETURN、SEARCH |
| `invalid-key`、`not-invalid-key` | READ、WRITE、REWRITE、DELETE、START |
| `size-error`、`not-size-error` | 算术语句 |
| `overflow`、`not-overflow` | STRING、UNSTRING、CALL ON OVERFLOW |
| `exception`、`not-exception` | CALL、ACCEPT、DISPLAY、XML、JSON、INVOKE |
| `eop`、`not-eop` | WRITE AT END-OF-PAGE |
| `escape`、`not-escape` | ACCEPT ON ESCAPE |
| `no-data`、`with-data` | RECEIVE |
| `catch`、`finally` | TRY |
| `go-to` | GO TO |
| `go-to:<n>`、`go-to:other` | GO TO DEPENDING ON，第 n 个过程名，从 1 起；值超出范围时为 `other` |
| `altered` | 可能被 ALTER 改掉的 GO TO：某个 ALTER 设的每个目标各一条边 |
| `perform` | 从 PERFORM 到被执行过程的第一个块 |
| `return` | 从被执行过程的最后一个块回到 PERFORM 之后的块 |
| `loop`、`loop-exit` | PERFORM TIMES、UNTIL、VARYING 的判断：回到循环里，和出循环 |
| `sqlerror`、`sqlwarning`、`notfound` | EXEC SQL，按当时生效的 WHENEVER |
| `cics:<condition>` | EXEC CICS，按 HANDLE CONDITION 或 RESP |
| `declarative` | 从语句到可能因它执行的 USE 过程 |

没有 `FLOWS_TO` 出边的块结束运行单元或程序，其最后一个语句带 `ends`。

边的生成方式：

- case 来自控制流分析在建立每条连接时记下的值（`cobaltite_semantics::flow::Case`），导出时不从文本猜测。
- 块从以下位置开始：有多条边指向的语句、非 `next` 边的目标、有多条出边的语句之后，以及每个段落。
- 没有语句的段落自成一块 `block:P/S/PARA#0`，`statements` 为空；没有语句的节是 `block:P/S/#0`。
- 没有语句的 WHEN 共用下一个 WHEN 的语句：每个 WHEN 一条边，如 `when:1` 和 `when:2`。末尾没有语句的 WHEN，以及没有语句或不存在的 WHEN OTHER，走到 EVALUATE 之后。
- 同时有某个短语和它的 NOT 短语（如 ON SIZE ERROR 和 NOT ON SIZE ERROR）的语句没有 `next` 边：两者必执行其一。
- PERFORM：从 PERFORM 进入过程是 `perform`；从每个到达最后一个过程（THRU）末尾的块回到 PERFORM 之后是 `return`。有 TIMES、UNTIL 或 VARYING 时，返回到判断：`loop` 回到过程里，`loop-exit` 出循环。先判断时，PERFORM 本身也有一条 `loop-exit` 出边。
- 有循环的内联 PERFORM 以 `loop` 进入其语句，以 `loop-exit` 出去；最后一个语句以 `next` 回到它。
- 过程的末尾也走到下一个过程（`next`），即没有被 PERFORM 时的情形。
- EXEC SQL 在执行过程（DO PERFORM）时也保留其 WHENEVER 的 case。
- EXEC CICS：从设置 HANDLE CONDITION、AID、ABEND 的命令到其标签，case 为按原文书写的 `cics:<条件>`（`cics:NOTFND`；HANDLE ABEND LABEL 为 `cics:ABEND`）。CICS 实际在之后的某个命令处跳转，这条边代表那次跳转。
- `declarative`：从 OPEN、CLOSE、READ、WRITE、REWRITE、DELETE、START、UNLOCK 到本程序的 USE AFTER ERROR 节。条件是该节点名了语句的某个文件，或点名了一个模式（INPUT、OUTPUT、I-O、EXTEND），而本程序有 OPEN 以该模式打开其中某个文件。节的末尾以 `return` 回到该语句之后。外层程序的 declarative（GLOBAL）、USE FOR DEBUGGING 和 USE BEFORE REPORTING 暂时没有边。

## 数据流

- `USES` 把每个语句连到它读或写的每个数据项，取自使用分析的结果（`Program::uses`）：
  - 被写的项：MOVE（含 CORRESPONDING，每个项一条边）、COMPUTE 等算术语句、INITIALIZE（它点名的项）、READ INTO、RETURN INTO、ACCEPT、STRING 和 UNSTRING 的接收项、SET，以及 CALL BY REFERENCE 的实参（`update`：被调程序可能读也可能写它），但 IBM MQ 的调用给出参数方向时按方向（[IBM MQ](#ibm-mq)）；
  - WRITE FROM 和 REWRITE FROM 读 FROM 项，写记录；
  - `length`：只用到项的长度；`any`：用到它的地址，或它是文件的键；
  - 隐含的使用（FILE STATUS、SQLCODE 与 SQLCA、CRT STATUS、文件的键）带 `implicit: true`；
  - 一个语句以两种方式使用同一项时，每种一条边：`USES[read]` 和 `USES[write]`。
- 写到达读：写某个项的语句，在控制流的某条路径上可能是读它的语句之前对它的最后一次写。它按存储而不是按名字算：写一个组项能到达读其中项的语句；写一个项能到达读 REDEFINES 它或与它重叠的项（含 66 级 RENAMES）的语句。它表示"可能"：至少一条路径上成立。
  - 路径就是 `FLOWS_TO` 的路径，含 PERFORM、其返回和 declarative。
  - 只有确定给前面写过的全部存储赋值的写，才终止前面的写：MOVE、INITIALIZE、SET，以及没有 ON SIZE ERROR 的算术语句，写的项等于或包含前面的项，且不是表的元素，也不是引用修饰的一部分。`EXEC SQL` 语句也会终止它所隐式写入的项（SQLCODE 和 SQLCA）前面的写。READ INTO 和 ACCEPT 可能失败而不改变该项；STRING 和 UNSTRING 可能写不到全部；CALL 可能不写它。
- 自格式 12 起，到达一次读的那些写经过一个 `Definitions` 顶点，即它们的集合：`写 -DEFINES_INTO-> Definitions -REACHES-> 读`。同一项被同样的写到达的各次读共享这个顶点，所以图里每个集合只存一次，而不是每对写和读一条边。
  - 一次写对某个项到达一次读，当且仅当它有 `DEFINES_INTO` 指向一个 `item` 为该项、且有 `REACHES` 指向该读的 `Definitions` 顶点。没有丢失信息：把两条边连起来，逐个三元组得到格式 11 的 `REACHES` 边（在每个测试项目、NIST 的 NC 程序和[压缩与速度](#压缩与速度)里的生成程序上测试过）。
  - `item` 在顶点上：被读的项。一次读对它所读、且有写到达的每个项各有一条 `REACHES`，来自该项的集合。格式 11 在一次写对一次读涉及多个项时写 `REACHES[<项 ID>]`；格式 12 改为每个项一个集合。
  - ID 是 `definitions:<项>#<哈希>`：项如其 `data` ID 中所写，哈希是各写的 ID 排序后、每个后跟一个换行，取 64 位 FNV-1a 的 16 个十六进制数字。同一项的同样的写在每次运行、任何 `-j` 下都得到同样的 ID（有测试）。两个集合 ID 相同时（未见过；64 位）在单元的所有程序之间区分开，因为 GLOBAL 项的集合来自每个读它的程序：按程序和读的顺序，后一个先对一个盐值做哈希。
  - 上层不保留有变化的单元的顶点：它删除该单元的全部顶点，再整个重写（`delete.jsonl`、`apply.sql`）。集合 ID 跟随语句 ID，而语句 ID 按其在段落中的位置编号（`<段落>#n`）：
    - 语句位置不变的修改（改一个字面量）保留所有集合 ID；
    - 增删一条语句会给同一段落里其后的语句重新编号，所以含其中某个写的集合都得到新 ID；写全在它之前的集合保留原 ID（两种情况都有测试，`--jobs 1` 和 `--jobs 4`）。
  - 查询到达一次读的写，Cypher 和 ArcadeDB 的 SQL：

    ```cypher
    MATCH (w:Statement)-[:DEFINES_INTO]->(d:Definitions)-[:REACHES]->(r:Statement {id: 'statement:PAYROLL//MAIN#5'})
    RETURN w.id, d.item
    ```

    ```sql
    SELECT expand(in('REACHES').in('DEFINES_INTO')) FROM Statement WHERE id = 'statement:PAYROLL//MAIN#5'
    ```

    一次写到达的读：`out('DEFINES_INTO').out('REACHES')`。每个集合的 `item` 从读出发是 `in('REACHES').item`。
- `OVERLAPS` 连接存储重叠、但互不包含的两个项：一个项和它 REDEFINES 的项；66 级项和它 RENAMES 的最外层各项。它们的组成部分也相互重叠。
- 66 级项的 ID 带它的记录名 `data:P/REC.ALIAS`，与 COBOL 的限定方式一致；它由程序定义（DEFINES），不是记录的组成部分。
- 项在记录里的位置，与 `cobaltite layout` 显示的相同，来自同一个分析：
  - `offset`：从所在 01 或 77 级项开头算起的字节数；表里的项为第一次出现的位置；
  - `length`：一次出现所占的字节数（`occurs` 给出最多出现几次）；
  - `offset_varies: true`：前面有 OCCURS DEPENDING ON 使该项位置变化（`layout` 的 `~`）；此时偏移按最多出现次数计算；
  - `assumed: ["layout"]`：取决于只是假定的规则（`layout` 的 `!`）；
  - 算不出时（`layout` 的 `?`，例如记录里有缺失的 copybook），两者都不写，`unknown` 里有 `layout`（[未知](#未知)）。
  一个项与它 REDEFINES 的项偏移相同。

## 程序之间

程序之间的边取决于不止一个程序，所以不放在任一程序的单元里，而在 links 单元里。该单元每次运行都根据每个程序的接口摘要重新计算（见[单元](#单元键与清单)）。

- **CALL：**
  - `CALLS` 从 CALL 语句指向被调程序，带 `static`（字面量目标为 true）和 `via`（`call`、`link`、`xctl`、`start`）；
  - `PASSES` 从每个实参指向被调程序或 ENTRY 的 USING 里同一位置的形参，带 `order`（从 1）、`passing`（`reference`、`content`、`value`、`commarea`）和 `statement`（CALL 的 ID）；
  - BY REFERENCE 的实参和 COMMAREA 是双向传递的：返回边带 `back: true`；
  - 一个语句在多条 CALLS 边里，或一对项在多条 PASSES 边里时，ID 里用方括号带上区分：`PASSES[<语句 ID>#<order>]`；
  - 所有单元里都没有的被调程序是一个 `found: false` 的 `Program`；CALLS 边不输出，该语句带 `unknown`：`not-found`；
  - 不止一个程序以该名字进入时（项目的几个文件里 PROGRAM-ID 相同的程序，见 [程序的名字](#程序的名字)，或几个程序的同一 ENTRY 名），到每一个都有 CALLS 边，带 `ambiguous: true`，并有到各自 USING 的 PASSES：运行单元载入哪一个取决于构建和载入方式，源代码里看不出。
- **文件：**
  - 每个 `FileDescription` 按外部名 `ASSIGNED_TO` 一个 `File`；
  - ASSIGN 同一名字的两个程序共享这个 `File` 顶点；
  - ASSIGN 到数据项时，值要到运行时才知道，所以记为[未知](#未知)。
- **SQL：**
  - `READS` 和 `WRITES` 从 EXEC SQL 语句指向表，语句写出列名时也指向列；
  - PREPARE 或 EXECUTE IMMEDIATE 中的字面量 SQL 字符串按 EXEC SQL 语句的 SQL 读取：该语句到它的表和列有 `READS` 和 `WRITES`，不标为[未知](#未知)；主变量或表达式中的文本仍是 `sql-dynamic`；
  - 选择列表为 `*` 时，读的是表而不是列；
  - 主变量列在 `host` 里，同时也用 `USES` 连接（输入为 `read`，输出为 `write`）；`into` 列出被写的（INTO、VALUES、SET），`from` 列出被读的；
  - 语句涉及多个表时，未限定的列不连 Column 边（不猜属于哪个表），Table 边照常。
- **CICS：**
  - 带 COMMAREA 的 LINK 和 XCTL 是 `CALLS`（看 `via`），并有从 COMMAREA 项指向被调程序 DFHCOMMAREA 的 `PASSES`，双向（`back: true`）；
  - PUT、DELETE 和 MOVE 的目标是对 `Container` 的 `WRITES`，GET 和 MOVE 的来源是 `READS`（`channel/name` 取自字面量）；
  - RETURN TRANSID 和 START 是对 `Transaction` 的 `STARTS`；
  - 项目的 `[cics.transactions]` 表写了事务对应的程序时，用 `RUNS` 把事务连到该程序（在 links 单元里；表里写了但不在任何单元的程序是 `found: false` 的 `Program`；几个文件里都有的 PROGRAM-ID 到每一个都有 `RUNS`，带 `ambiguous: true`）。

### IBM MQ

MQI 的 CALL 按 MQI 调用显示：它的语句带 `mqi`，并 `CALLS` 一个 kind 为 `mq` 的 `Routine`，而不是缺失的程序。调用的页面给出参数时，每个实参按参数的方向使用。

- COBOL 程序用普通的 `CALL 'MQxxx'` 和 IBM MQ 的 copybook（CMQV 等）调用 IBM MQ，没有预编译器（IBM MQ 9.4 q023750_、q023730_）。调用按字面量名字识别，或按数据项只能取的那一个名字识别。
- 已知的调用是读过 IBM MQ 9.4.x 中其自身页面的那些（“Function calls” q101640_ 的子页面）：MQBACK、MQBEGIN、MQBUFMH、MQCB、MQCLOSE、MQCMIT、MQCONN、MQCONNX、MQCRTMH、MQDISC、MQGET、MQINQ、MQMHBUF、MQOPEN、MQPUT、MQPUT1、MQSET、MQSUB。其他名字照旧是程序调用，MQCTL、MQDLTMH、MQDLTMP、MQINQMP、MQSETMP、MQSTAT 和 MQSUBRQ 也是：它们的页面已读过（[evidence.md](evidence.md#ibm-mq-calls)），但导出尚未使用它们。
- 参数，取自调用页面的 COBOL 调用形式和每个参数的 `Type: ... - input` 行；每个调用都以 CompCode 和 Reason（output）结尾，此处从略：

  | 调用 | 页面 | 参数（方向） |
  |---|---|---|
  | MQBACK | 9.4 q101690_ | Hconn（input） |
  | MQBEGIN | 9.4 q101700_ | Hconn（input）、BeginOptions（input/output） |
  | MQBUFMH | 9.4 q101710_ | Hconn、Hmsg、BufMsgHOpts（input）、MsgDesc（input/output）、BufferLength（input）、Buffer（input/output）、DataLength（output） |
  | MQCB | 9.4 q101720_ | Hconn、Operation、CallbackDesc、Hobj、MsgDesc、GetMsgOpts（input） |
  | MQCLOSE | 9.4 q101740_ | Hconn（input）、Hobj（input/output）、Options（input） |
  | MQCMIT | 9.4 q101750_ | Hconn（input） |
  | MQCONN | 9.4 q101760_ | QMgrName（input）、Hconn（output） |
  | MQCONNX | 9.4 q101770_ | QMgrName（input）、ConnectOpts（input/output）、Hconn（output） |
  | MQCRTMH | 9.4 q101780_ | Hconn、CrtMsgHOpts（input）、Hmsg（output） |
  | MQDISC | 9.4 q101800_ | Hconn（input/output） |
  | MQGET | 9.4 q101830_ | Hconn、Hobj（input）、MsgDesc、GetMsgOpts（input/output）、BufferLength（input）、Buffer、DataLength（output） |
  | MQINQ | 9.4 q101840_ | Hconn、Hobj、SelectorCount、Selectors、IntAttrCount（input）、IntAttrs（output）、CharAttrLength（input）、CharAttrs（output） |
  | MQMHBUF | 9.4 q101860_ | Hconn、Hmsg、MsgHBufOpts、Name（input）、MsgDesc（input/output）、BufferLength（input）、Buffer、DataLength（output） |
  | MQOPEN | 9.4 q101870_ | Hconn（input）、ObjDesc（input/output）、Options（input）、Hobj（output） |
  | MQPUT | 9.4 q101880_ | Hconn、Hobj（input）、MsgDesc、PutMsgOpts（input/output）、BufferLength、Buffer（input） |
  | MQPUT1 | 9.4 q101890_ | Hconn（input）、ObjDesc、MsgDesc、PutMsgOpts（input/output）、BufferLength、Buffer（input） |
  | MQSET | 9.4 q101900_ | Hconn、Hobj、SelectorCount、Selectors、IntAttrCount、IntAttrs、CharAttrLength、CharAttrs（input） |
  | MQSUB | 9.4 q101930_ | Hconn（input）、SubDesc、Hobj（input/output）、Hsub（output） |

- 对每个调用，按引用传递的实参的 `USES` 边的 `access` 取自方向（input 为 `read`，output 为 `write`，input/output 为 `update`），并带 `mq_parameters`（参数名）。`REACHES` 也照此：MQOPEN 可能设置的句柄到达读它的 MQCLOSE；之前调用的 CompCode 不到达 MQCLOSE，因为 MQCLOSE 只写它。调用仍可能失败而保留输出原样，所以它不结束之前的写。
- 实参比参数多或少，或有 OMITTED 时，语句带 `unknown: ["mq-arguments"]`，实参保持 `update`。
- 队列名是数据：作为对象描述符（MQOD）传递的项里有队列名，`REACHES` 显示给它赋值的 MOVE。MQOD 的各字段尚未区分：作为 ObjDesc 传递的实参整体使用（input/output）。按 COBOL 声明（q098100_），ObjectName 是第 12-59 字节的 PIC X(48)，除 MQOPEN 打开模型队列外为 input（q098105_）；这已记在调用表中，尚未使用。
- 项目里与调用同名的程序是 `CALLS` 的目标，与其他例程相同。改变的只有 `CALLS`：每个单元在不看项目其余部分的情况下分析，所以语句仍带 `mqi`，`USES` 和 `REACHES` 仍按 MQI 的方向。

## 未知

分析不知道的地方明确标出，不猜。

- 目标或对象未知的顶点带 `unknown`，即原因列表；在 `Statement` 上，只有 `assign` 例外，它在 `FileDescription` 上：
  - `call-target`：CALL 一个数据项；
  - `assign`：ASSIGN 到数据项；
  - `sql-dynamic`：PREPARE 或 EXECUTE IMMEDIATE 的文本是主变量、表达式或无法理解（字面量字符串按静态 SQL 分析）；
  - `cics-dynamic`：PROGRAM、CHANNEL、CONTAINER 或 TRANSID 的名字是数据项；
  - `alter`：ALTER 了未知的过程；
  - `not-found`：被调程序不在项目里的 CALL；
  - `mq-arguments`：IBM MQ 的 CALL，其实参与页面给出的参数不符。
  本应生成的边不输出；`mq-arguments` 例外：它的实参保留普通 CALL BY REFERENCE 的 `USES`（`update`）和 `REACHES`。
- 不在任何单元里的被调程序是 `found: false` 的 `Program`，运行时例程（`Routine`）除外。
- 分析失败的程序带 `analysed: false`，原因记在清单里。它只有解析得到的顶点，没有 `FLOWS_TO`、`USES`、`REACHES` 边。
- 找不到的 copybook 带 `found: false`。
- 在记录里的位置算不出的 `DataItem` 带 `unknown: ["layout"]`，没有 `offset` 和 `length`。

## 单元、键与清单

单元是一个源文件：其中所有程序，包括嵌套程序和 END PROGRAM 之后的程序。单元 ID 是该文件相对项目的路径。links 单元的 ID 是 `links`；共享顶点在单元 `shared` 里。

单元的键是以下全部内容的 SHA-256：

- 源文件的字节；
- 为它读入的每个 copybook 的字节，以及查找过但没找到的 copybook 路径；
- 查找 copybook 的每个目录的文件列表；其中不含程序文件（扩展名是源文件扩展名而不是 copybook 扩展名），除非该目录是 copybook 路径或指令设置了 COPYEXT。所以增删一个程序不会改变其他单元的键；
- 适用于该文件的设置（`cobaltite.toml` 及其 overrides：方言、格式、编码、SQL、CICS、指令）；
- 除 `cobaltite.toml` 外读取设置所用文件的字节，以及查找过但不存在的路径：规则文件及其 extends 的文件、`cobol.dir`、`$COBDIR/etc/cobopt`、USE 或 DIRECTIVES 指定的指令文件；
- 环境变量 COBDIR 和 COBOPT，以及 USE 或 DIRECTIVES 用 `$` 指定的变量；
- cobaltite 的版本和其可执行文件的哈希；
- 格式的版本；
- 因另一单元有同一 id 的程序而 id 带 `@<unit>` 的那些程序的名字（[程序的名字](#程序的名字)）；没有这种程序的单元，键与以前相同。

这与导出索引缓存（`apps/cobaltite-cli/src/index_cache.rs`）的键相同，另加格式版本。上层先用底层清单里保存的 `read` 输入算出每个单元的键：键与底层相同的单元不解析、不重写，links 用底层清单里的摘要。copybook 改了，所有 COPY 它的单元的键都会变。

键是按解析之后的文件算出的，所以只有在单元解析期间这些文件都没改过时才保留；否则该单元没有键，下次重新解析：

- 源文件、读过或查找过的文件、列出过的文件夹和语法文件夹的时间都不能晚于解析开始；
- 未处理：文件时间落后于时钟（Linux 最多一个 tick，250 Hz 时为 4 ms），所以解析开始后最初几毫秒内的修改可能带着更早的时间而看不出来；
- 这适用于清单里的键、下钻的程序名缓存（[下钻到单个程序](#下钻到单个程序)）和导出索引缓存（`.cobaltite/index.json`）；
- 测试：`index_cache.rs` 的 `unchanged_since_the_parse` 和 `analyze.rs` 的 `a_file_edited_during_the_parse_is_not_kept`。

在一次运行内，以及在语言服务器和桌面应用中，规则、源程序外的指令和由它们得出的语法按每组设置只求一次，而不是每个文件一次。保存的值只在上面那些文件和变量都没变时使用：

- 读过的每个文件大小和时间相同（UNIX 上还有 inode 及其变更时间），或者仍然不存在；
- 若读过的文件是在 2 秒以内（或求值期间）写的，值不保存，因为之后再写可能留下相同的时间；下次调用会重新求值。

所以修改 `cobol.dir` 或规则文件，下一个读入的文件就能看到。`crates/cobaltite-project/tests/settings_cache.rs` 对 400 个 Micro Focus 文件打印使用和不使用此缓存的耗时。

程序的接口摘要是 links 所依赖的内容：
- 入口及其 USING；
- 它发出的 CALL 及实参；
- 它的文件及外部名；
- 它的表；
- 它的 CICS COMMAREA、容器和事务。

摘要的哈希记在清单里。一个单元重算后摘要哈希没变，其他单元的 links 就不会变。

`<out>/manifest.json`：

```json
{
  "format": 9,
  "cobaltite": "0.1.0+<hash of the executable>",
  "layer": "base",
  "base": null,
  "units": {
    "src/payroll.cbl": {
      "key": "<sha256>",
      "programs": ["program:PAYROLL"],
      "inputs": [{"path": "src/payroll.cbl", "sha256": "..."}, {"path": "copy/emprec.cpy", "sha256": "..."}, {"path": "copy/missing.cpy", "sha256": null}],
      "interface": "<sha256>",
      "file": "units/src/payroll.cbl.cgu.gz",
      "errors": [],
      "bad_bytes": [],
      "read": {"folders": ["/project/copy"], "files": ["/project/src/payroll.cbl", "/project/copy/emprec.cpy"], "variables": []},
      "summary": [{"program": "program:PAYROLL", "entries": [{"name": "PAYROLL", "using": [], "cics": false}], "calls": [], "files": [], "tables": [], "containers": [], "transactions": []}],
      "not_found": []
    }
  },
  "links": {"file": "links.jsonl"},
  "shared": {"file": "shared.jsonl"},
  "graph": {"file": "graph.ndjson.gz"},
  "level": "full",
  "unit_files": {"form": "cgu", "compression": "gzip"},
  "analyzed": ["src/payroll.cbl"]
}
```

单元条目里，`read` 是键除源文件外依赖的内容（读过的目录、文件和变量，路径为绝对路径）；`summary` 是计算 links 用的接口摘要（其哈希是 `interface`）；`not_found` 列出调用了项目中没有的程序的语句。`analyzed` 列出本次解析的单元；用 `--base` 时为不是从底层复用的单元。`graph` 是图文件名。`level` 是 `full` 或 `summary`（[摘要级别](#摘要级别)）。`format` 与本 cobaltite 的格式（12）不同、或 `level` 不同的底层清单会被拒绝，并提示用 `analyze -o` 重新生成底层。

单元条目的 `bad_bytes` 列出源文件及其包含的文件中不是该编码字符的字节，每一处为 `{"file", "line", "column", "text", "in"}`（`in` 为 `comment` 或 `program`），位置是其 U+FFFD 所在处；图中那里是 U+FFFD（[input.md](input.md#源程序的编码)）。

底层目录里有：

- `manifest.json`；
- `units/<unit>.cgu.gz`，每个单元一个，二进制（[单元文件](#单元文件)；`--units-plain`：`.jsonl`）；
- `shared.jsonl` 和 `links.jsonl`；
- `graph.ndjson.gz`（`--compress none` 时为 `graph.ndjson`）：以上全部合成一个文件，顶点在前，供导入器使用。不用 `.jsonl`：ArcadeDB 把以 `.jsonl` 结尾的文件当作它自己的导出格式，而不是 Neo4j 的；
- `schema.sql`：类型和 `id` 上的唯一索引（[导入](#导入-arcadedb)）。

### 单元文件

`units/<unit>.cgu.gz` 以二进制形式保存一个单元的行，供 cobaltite 自己使用：`graph.ndjson` 和 `upsert.jsonl` 由它生成，上层复制它。其他工具读 `graph.ndjson` 或 `upsert.jsonl`；`--units-plain` 把同样的行写成 `units/<unit>.jsonl`。

- 文件是 gzip（快速级别）。解压后以 `CGU1` 开头，接着是行数和顶点行数（顶点行在前）。所有数都是 LEB128 变长整数。
- 每行切成 token：一个字符串值、一个数，或它们之间连同键的文本（如 `,"line":`）。每个 token 是指向字符串表的编号，字符串表在文件里边写边建：0 带来一个新字符串（长度和字节），n 是第 n 个字符串。所以每个 ID、文件名、COPY 链、label 和键在一个文件里只写一次。
- 边的行按部件保存：label、两端的 ID 和 label、ID 里的 label 部分，以及其余属性的 token。它的 ID 和 APOC ID（其 FNV-1a 哈希）在读时重新生成。
- 读取就是拼接文件里的片段：JSON 行逐字节还原，不需要解析。测试比较由二进制和普通单元文件生成的 `graph.ndjson`，以及 `-j 1`、`4`、`32` 的全部输出。
- 每个单元文件由分析该单元的线程写出。`graph.ndjson` 和 `upsert.jsonl` 最多用 8 个线程读单元文件，按单元顺序写出。
- 单元的键和摘要在清单里：上层不打开单元文件就能决定解析哪些单元。
- 每个单元文件由写它或读它的线程压缩、解压。清单记下本次运行的单元文件怎样写：`"unit_files": {"form": "cgu", "compression": "gzip"}`，用 `--units-plain` 时为 `{"form": "jsonl", "compression": "none"}`；每个单元的 `file` 指出它自己的文件。
- 单元文件保存单元分析后、连接之前的行。CALL 的程序不在任何单元里的语句，在写 `graph.ndjson` 和 `upsert.jsonl` 时按清单里该单元的 `not_found` 加上 `not-found`；不为此重写任何单元文件。
- 代码：`apps/cobaltite-cli/src/unit_file.rs`。

## 上层

`analyze --base <base>/manifest.json -o <upper>` 只解析键与底层不同的单元（以及 `not_found` 语句有变的单元），并用所有单元的摘要计算 links。输出：

- `changes.json`：`{"added":[...], "changed":[...], "removed":[...]}`，相对底层的单元列表，每项为 `{"unit":"src/payroll.cbl","programs":["program:PAYROLL"]}`；
- `delete.jsonl`：要删的东西，一行一条：
  - `{"type":"delete","unit":"src/payroll.cbl"}`：该单元的所有顶点，连同它们的边，每个变了或删除的单元一条；
  - `{"type":"delete","id":"<id>","label":"<label>"}`：已不存在或已变化的 links 边、links 顶点（`found: false` 的 `Program`），或已没有单元使用或已变化的共享顶点；
- `upsert.jsonl.gz`（`--compress none` 时为 `upsert.jsonl`），按[行格式](#行格式)，顶点在前：
  - 每个新增或变了的单元的顶点和边；
  - 新的或变了的共享顶点和 links 顶点；
  - 新的或变了的 links，以及连到变了的单元顶点的每条 link（删除该单元顶点时它们也被删了）；
- `manifest.json`：应用上层之后的底层清单，`"layer": "upper"`，`"base"` 为底层清单的哈希，`"upsert": {"file": "upsert.jsonl.gz"}`；
- `apply.sql`，只在 `--apply-sql` 时写出：执行这两个文件的 ArcadeDB 脚本，每条语句一行，由 `upsert.jsonl.gz` 在多线程上生成、按顺序写出；
- `units/<unit>.cgu.gz`（或 `--units-plain` 时的 `.jsonl`）：在 `upsert.jsonl.gz` 里整单元写出的那些单元，与底层同样格式。

键与底层相同的单元不解析、不输出。CALL 的程序被删除的语句会带上 `not-found`，即使它自己的源文件没变；被调程序加回来时则去掉它。该单元算变了，但不重新解析：它的单元文件从底层复制，新的 `not_found` 写进清单。`manifest.json` 的 `analyzed` 列出本次解析的单元。输出目录要放在项目之外：项目里面的目录会改变键所包含的目录列表（copybook 目录和项目目录）。

应用上层：先 `delete.jsonl`，再 `upsert.jsonl`。变了的 links 保持原 ID，所以会替换底层里的那些边。

加 `--whole-callers` 时，有 link 变化的单元也整个作为 changed 输出，这样工具只需按程序替换。

加入或删除另一个文件时，一个单元的 id 可能改变（[程序的名字](#程序的名字)）。这样的单元会重新解析，并像被编辑过的单元一样是 `changed`，所以 `changes.json` 的列表保持正确：

- 加入带第二个 `PROGRAM-ID. B` 的 `src/b2.cbl`：`src/b2.cbl` 是 added，`src/b.cbl` 是 changed，它的顶点随单元删除并重写为 `program:B@src/b.cbl`，它在 `changes.json` 里的条目列出这些 id；到 `program:B` 的 links 被删除，写出到两者的 links，带 `ambiguous`；
- 再删掉 `src/b2.cbl`：它是 removed，`src/b.cbl` 是 changed，变回 `program:B`，键与以前相同；
- 保持 `@<unit>` 不变的单元照常复用；
- 上层的键和程序 id 与用同样文件新写的底层相同。

## 控制级别

`analyze --level control` 写出除数据的到达定义（`Definitions` 顶点以及 `DEFINES_INTO` 和 `REACHES` 边，见[数据流](#数据流)）之外的完整图：程序、节、段落、语句、基本块、`FLOWS_TO`、`PERFORMS`、数据项、`USES`、文件、表、列和调用。

- 在格式 11 里，`REACHES` 占完整图字节约 82%：在 1000 个程序的仓库上（[压缩与速度](#压缩与速度)），控制级别是 3,925.2 MB JSON lines、gzip 后 160.1 MB（12,496,267 行），而 `full` 是 21,975.8 MB 和 684.5 MB。默认 `-j` 的完整运行用 108.6 s、峰值内存 1,795 MB，单元文件 224.8 MB（`full` 为 413.6 MB）。
- 格式 12 每组写只写一次（[格式 12](#格式-12共享的到达定义集合)），所以 full 级别现在只比控制级别多花一点：8 个 10,000 行程序在 full 级别用 4.1 s 和 1.83 GB，在控制级别用 3.4 s 和 1.81 GB。

control 与 summary 级别根本不计算到达定义，而不是先建出再丢掉：8 个 10,000 行程序用 3.4 s 和 1.8 GB，原来是 7.6 s 和 4.8 GB，输出相同（[performance.md](performance.md#control-与-summary-级别所用的时间2026-12-22)）。

schema 仍保留 `Definitions`、`DEFINES_INTO` 和 `REACHES` 类型及其索引。边的 ID（属性 `id`）与 full 级别相同。在 `graph.ndjson` 和 `upsert.jsonl` 里，边的 APOC id 是它在文件里的编号（`e1`、`e2`……），所以这些编号与 full 级别不同；单元文件保存边 ID 的 FNV-1a 哈希（[行格式](#行格式)），两个级别相同。清单写 `"level": "control"`；其他级别的底层会被拒绝，控制级别的上层与其他级别一样可用。

## 摘要级别

`analyze --level summary` 为大仓库的全盘扫描写出项目的接口和程序骨架，而不是每条语句。在 1000 个程序的仓库上（[压缩与速度](#压缩与速度)），它是 118.5 MB JSON lines、gzip 后 6.7 MB，而 `full` 是 21,975.8 MB 和 684.5 MB。它写出：

- 顶点：`Program`、`Routine`、`Copybook`、`File`、`FileDescription`、`Table`、`Column`、`Container`、`Transaction`、`Section`、`Paragraph`，以及 `CALL` 和 `EXEC CICS` 的 `Statement`；
- 边：程序、节、段落之间的 `CONTAINS`（以及连到这些语句的），`COPIES`，到文件描述的 `DEFINES`，`ASSIGNED_TO`、`STARTS`、`CALLS`、`RUNS`；
- 没有其他语句、`BasicBlock`、`DataItem`、`REACHES`、`USES`、`PERFORMS`、`FLOWS_TO`、`READS`、`WRITES`、`PASSES`、`HAS_PART`、`REDEFINES`、`OVERLAPS`、`HAS_RECORD`。

单元文件保存摘要的行，上层的 `upsert.jsonl.gz` 也是同一级别。清单写 `"level": "summary"`；其他级别的底层会被拒绝。`-j` 是多少输出都相同。

## 下钻到单个程序

`analyze --project <dir> --program <name> -o <dir>` 写出 `full` 级别下某一个程序的图，供在 `summary` 或 `control` 级别扫完整个仓库后按需打开一个程序的索引工具使用。`<name>` 是它的 PROGRAM-ID，不区分大小写；嵌套程序写作 `OUTER/INNER`，也可以只写它自己的名字。输出是与 `analyze -o` 同样的底层：

- `units/` 只有该程序的单元（源文件）：它的全部程序（包括嵌套的和后面的）在 `full` 级别下，含语句、基本块、数据项和 `REACHES`；
- `graph.ndjson.gz`（`--compress none` 时为 `graph.ndjson`）包含该单元的行、它用到的共享顶点（copybook、文件、表、列、容器、事务），以及在本单元内连起来的 links：到同一单元的程序或运行时系统 `Routine` 的 `CALLS`（带 `Routine` 顶点）、它的数据项之间的 `PASSES`、`RUNS`；
- 不包含到其他单元程序的 links：调用其他单元程序的 `CALL` 在图中保留它的语句，但它的 `CALLS` 边、`PASSES` 边和对方程序的顶点不在这里（它们在 `summary` 或 `control` 图里）；不为它们生成 `found: false` 的 `Program`，这里的语句也没有 `not_found`；
- `manifest.json` 是一个只有该单元的底层清单，带 `"program": "<NAME>"`（大写的 PROGRAM-ID）；`links.jsonl`、`shared.jsonl`、`schema.sql` 与底层相同，只是针对该单元。

只分析含有 `PROGRAM-ID` 和该名字的文件，所以一次下钻只生成一个单元的图；没有单元有这个程序、或不止一个单元有，都会报错；`--program` 不能与 `--base` 或 `--level control|summary` 同用。名字在不止一个单元里时，报错信息列出这些单元；`--program NAME@<unit>` 选那个单元的程序，id 按 [程序的名字](#程序的名字)。

下钻的 id 与全量图相同。为决定该单元每个程序的 `@<unit>`，下钻需要其他每个程序文件的程序名；它从缓存里取，未改变的文件不再解析：

- 缓存是 `<root>/.cobaltite-analyze/names.json`（`<root>` 是项目文件夹）：每个程序文件记录其不在其他程序里的程序名、该文件的键（[单元、键与清单](#单元键与清单)，不含共享名）和为它读过的输入；
- 键未变的文件不解析；改过的或新的文件会解析以取得程序名（不生成图）；已不在项目里的文件从缓存中删除；
- 解析了全部单元的底层运行（任何级别的 `analyze -o`，不带 `--program`）写入所有单元的程序名，所以 `summary` 或 `control` 扫描之后的下钻不再解析其他文件；上层不写缓存；
- `run --coverage --project` 也从同一缓存取程序名；
- 只有内容有变化时才写文件，并经临时文件写入；键在列出文件夹时略去 `.cobaltite-analyze`，所以缓存不改变任何键；
- 键相符的条目按原样采用，不检查其中的程序名：手工改过但仍是合法 JSON 的条目会被信任；读不出或形式不同的文件会重建；
- 要重置缓存，删除 `.cobaltite-analyze` 文件夹；下次运行会重新取得所有程序名；
- 它应写进 `.gitignore`（`/.cobaltite-analyze/`），因为它依赖于机器（可执行文件的哈希、当前文件夹）；
- 只读的目录树写不了缓存：每次运行都在标准错误输出 `<path>: <error>; the names of the programs are found again in the next run.`，并解析其他所有文件，id 不变；
- `apps/cobaltite-cli/tests/graph.rs` 的 `drill_names_from_the_cache`：项目未变时不写缓存并使用保存的程序名；改过的文件重新解析；文件改用另一个文件的 PROGRAM-ID 时两者都带 `@<unit>`，与全量图相同；删除的文件从缓存中消失。

有缓存时，下钻只解析含有该名字的文件和改过的文件；没有缓存时，在 1000 个程序上要花七倍的时间（23.70 s 对 3.24 s）。2026-12-23 测量：

- 项目由 `parse_speed write-corpus <dir> 100|1000 3000` 生成，没有 `cobaltite.toml`（默认设置）；
- [压缩与速度](#压缩与速度) 中的构建机，`-j 32`，负载平均值 8 到 20；每项用 `/usr/bin/time` 测一次（墙钟时间、最大常驻内存）；
- “另一个文件改过”：在 `PGM0001.pco` 的末尾加了一行注释。

| | `proj100` | 1000 个程序 |
|---|---:|---:|
| `analyze -o`（full） | 5.90 s，3,520 MB | |
| `--program PGM0000`，无缓存（每个文件都解析以取程序名） | 5.54 s，3,414 MB | 23.70 s，3,790 MB |
| `--program PGM0000`，缓存是最新的 | 2.31 s，1,436 MB | 3.24 s，1,549 MB |
| `--program PGM0000`，另一个文件改过 | 3.28 s，1,528 MB | 4.10 s，1,636 MB |
| 全量运行之后的 `--program PGM0000` | 2.33 s，1,436 MB | |
| 下钻的全部输出 | 0.51 MB | 0.50 MB |

下钻读取其他文件的程序名之前，在 `proj100` 上、按 [压缩与速度](#压缩与速度) 的设置：

| | `analyze -o`（full） | `--program PGM0000` |
|---|---:|---:|
| 墙钟时间（负载平均值） | 14.0 s（7） | 1.9 s（7） |
| 峰值内存 | 1,583 MB | 195 MB |
| `graph.ndjson.gz` | 68.06 MB | 0.67 MB |
| `units/` | 41.30 MB | 0.41 MB |
| `manifest.json` | 2.51 MB | 0.02 MB |
| 全部输出 | 112.3 MB | 1.13 MB |

## 导入 ArcadeDB

底层导入新数据库（手册 §7.5.3 "Importing via SQL"）。`IMPORT DATABASE` 直接读 `graph.ndjson.gz`（默认；`--compress none` 为纯文本 `graph.ndjson`）；ArcadeDB 26.12.1 不读 `.zst`（试过）。默认写出的多段 gzip 也能作为一个流读取：

```sql
CREATE DATABASE cobol
IMPORT DATABASE file:///path/to/base/graph.ndjson.gz
```

服务器必须允许：ArcadeDB 26.12.1 只有在以 `-Darcadedb.server.restoreImportAllowLocalUrls=true`（容器的 `JAVA_OPTS`）启动时才读
`file://` URL；否则 `IMPORT DATABASE` 返回 HTTP 403，`RestoreImportUrlNotAllowedException`。`tools/arcadedb.sh` 会设置它，并把
`COBALTITE_ARCADEDB_IMPORT`（默认 `/tmp/cobaltite-arcadedb`）挂载为 `/import`。经 HTTP API 有两种写法：

- 在 `/api/v1/command/<db>` 上执行 `IMPORT DATABASE file:///import/graph.ndjson.gz`，导入先由 `/api/v1/server` 的
  `create database <db>` 建好的库，如上；
- 在 `/api/v1/server` 上执行 `IMPORT DATABASE <db> file:///import/graph.ndjson.gz`，由它自己建库（库已存在时返回 HTTP 409）。

然后执行 `schema.sql` 建唯一索引。upsert 要求所匹配的属性上有唯一索引（手册 §14.4 UPDATE 的 UPSERT 子句；§14.23.18）。每个类型一组：

```sql
CREATE PROPERTY Paragraph.id IF NOT EXISTS STRING;
CREATE INDEX IF NOT EXISTS ON Paragraph (id) UNIQUE;
CREATE PROPERTY Paragraph.unit IF NOT EXISTS STRING;
CREATE INDEX IF NOT EXISTS ON Paragraph (unit) NOTUNIQUE;
```

上层，即 `apply.sql` 的写法（用 `--apply-sql`；不加时由工具自己在一个事务里先应用 `delete.jsonl` 再应用 `upsert.jsonl.gz`，逐行照原样）：

```sql
BEGIN;
-- delete.jsonl: a unit, one DELETE for each vertex type of a program. SQL DELETE deletes a vertex with
-- its edges (manual 26.11.1, 'every path that deletes a vertex with its edges: vertex.delete(), SQL DELETE
-- and DELETE VERTEX'). Shared types (File, Table, Column, Copybook, Container, Transaction) are not
-- deleted by unit.
DELETE FROM Program WHERE unit = 'src/payroll.cbl';
DELETE FROM Statement WHERE unit = 'src/payroll.cbl';
-- ... Section, Paragraph, BasicBlock, DataItem, Definitions, FileDescription
-- delete.jsonl: one edge.
DELETE FROM CALLS WHERE id = 'statement:BILLING//MAIN#4 CALLS program:PAYROLL';
-- upsert.jsonl: a vertex.
UPDATE Paragraph SET id = 'paragraph:PAYROLL//MAIN', unit = 'src/payroll.cbl', name = 'MAIN', file = 'src/payroll.cbl', line = 12, column = 8
  UPSERT WHERE id = 'paragraph:PAYROLL//MAIN';
-- upsert.jsonl: an edge.
CREATE EDGE PERFORMS
  FROM (SELECT FROM Statement WHERE id = 'statement:PAYROLL//MAIN#3')
  TO (SELECT FROM Paragraph WHERE id = 'paragraph:PAYROLL//CALC')
  SET id = 'statement:PAYROLL//MAIN#3 PERFORMS paragraph:PAYROLL//CALC', unit = 'src/payroll.cbl';
COMMIT;
```

脚本说明：

- ArcadeDB 的边没有 UPSERT（手册 §14.4）。单元的边是在删除该单元之后才建的，所以用普通的 CREATE EDGE 就对。
- 变了的 link 先按 ID 删除，所以 links 也用普通的 CREATE EDGE。
- 不用 `CREATE EDGE ... IF NOT EXISTS`：它把同样两个顶点之间同一 label 的两条边当成一条（手册 §14.10 CREATE EDGE），而一个分支可能有两条这样的边（`true` 和 `false` 指向同一个块）。

用 Cypher 的客户端可以这样写：

```cypher
MATCH (n {unit: 'src/payroll.cbl'}) DETACH DELETE n;
MERGE (p:Paragraph {id: 'paragraph:PAYROLL//MAIN'}) SET p.unit = 'src/payroll.cbl', p.name = 'MAIN';
```

查过的资料：

- ArcadeDB 手册 26.11.1（docs.arcadedb.com 的 PDF，2026-12-20）：§7.5 Neo4j Importer、§14.4 UPDATE、§14.5 DELETE、§14.10 CREATE EDGE、§14.23.18；
- 容器里的 ArcadeDB 26.12.1，即 `tools/arcadedb.sh` 启动的镜像 `arcadedata/arcadedb:26.12.1@sha256:6d1f66511614d59c8d696963eefb6be176bc65d23986df2c66d99871c02f4892`：`apps/cobaltite-cli/tests/graph.rs` 的 `arcadedb_imports_the_base` 和 `arcadedb_applies_an_upper_layer` 验证（`bash tools/arcadedb-test.sh`）。上面的键顺序和文件名就是这样发现的，以及导入器能读 gzip（默认的 `graph.ndjson.gz`，多段 gzip 也行）但不能读 zstd。第一个测试导入底层、执行 `schema.sql`，检查每种类型的 ID、边按 ID 连到顶点、位置，以及作为列表的 COPY 语句链。第二个测试导入底层、修改/改名/删除文件、用 `--apply-sql` 生成上层、执行其 `apply.sql`（HTTP API 一次一条，测试逐行发送）并查询：删除的单元和 File 已不存在，新的 PASSES 边和改过的语句都在。`schema.sql` 和 `apply.sql` 的 SQL 在 ArcadeDB 中有效；服务器 HTTP API 一次只执行一条语句，控制台的脚本执行器接受 `BEGIN; ... COMMIT;`。

## 索引工具：完整示例

下面是在一个小项目上走完整流程，并在 ArcadeDB 26.12.1（`tools/arcadedb.sh` 的容器）上实际运行的结果：底层、导入、修改、上层、`apply.sql` 和查询。

项目 `demo` 有 `cobaltite.toml`（`format = "free"`，源文件在 `src`）、`src/payroll.cbl`：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. PAYROLL.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 WS-AMOUNT PIC 9(4).
PROCEDURE DIVISION.
    MOVE 100 TO WS-AMOUNT
    CALL "TAX" USING WS-AMOUNT
    DISPLAY WS-AMOUNT
    STOP RUN.
```

和 `src/tax.cbl`：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. TAX.
DATA DIVISION.
LINKAGE SECTION.
01 L-AMOUNT PIC 9(4).
PROCEDURE DIVISION USING L-AMOUNT.
    COMPUTE L-AMOUNT = L-AMOUNT * 8 / 10
    GOBACK.
```

写底层：

```sh
cobaltite analyze --project demo -o out/base
find out/base -type f | sort
```

```
out/base/graph.ndjson.gz
out/base/links.jsonl
out/base/manifest.json
out/base/schema.sql
out/base/shared.jsonl
out/base/units/src/payroll.cbl.cgu.gz
out/base/units/src/tax.cbl.cgu.gz
```

把图导入新数据库，`schema.sql` 逐行执行（ArcadeDB 的 HTTP API 一次只执行一条语句；控制台的脚本执行器接受 `BEGIN; ... COMMIT;`）。`/import` 是挂载到容器里的目录，这里是 `/tmp/cobaltite-arcadedb/demo.ndjson.gz`。

```sh
cp out/base/graph.ndjson.gz /import/demo.ndjson.gz
arcadedb-sql() {   # 数据库, SQL；-u root:cobaltite-test，密码由 tools/arcadedb.sh 设置
  curl -s -u root:cobaltite-test -X POST -H 'Content-Type: application/json' \
    --data-binary "$(python3 -c 'import json,sys; print(json.dumps({"language":"sql","command":sys.argv[1]}))' "$2")" \
    "http://localhost:2480/api/v1/command/$1"; echo
}
curl -s -u root:cobaltite-test -X POST -H 'Content-Type: application/json' \
  --data-binary '{"command":"create database demo"}' http://localhost:2480/api/v1/server
arcadedb-sql demo 'IMPORT DATABASE file:///import/demo.ndjson.gz'
while IFS= read -r line; do
  case "$line" in ""|--*|"BEGIN;"|"COMMIT;") continue;; esac
  arcadedb-sql demo "${line%;}" >/dev/null
done < out/base/schema.sql
arcadedb-sql demo "SELECT id, text FROM Statement WHERE id = 'statement:PAYROLL//#2'"
arcadedb-sql demo 'SELECT id FROM PASSES ORDER BY id'
arcadedb-sql demo "SELECT id FROM (SELECT expand(in('REACHES').in('DEFINES_INTO')) FROM Statement WHERE id = 'statement:PAYROLL//#3') ORDER BY id"
```

服务器的回答（关键部分）：

```
{"result":"ok"}
{"user":"root","result":[{"operation":"import database","fromUrl":"file:///import/demo.ndjson.gz","parsedRecords":36,"createdRecords":36,"createdVertices":14,"createdEdges":22,"result":"OK"}],"limit":20000,"returned":1,"truncated":false}
{"user":"root","result":[{"id":"statement:PAYROLL//#2","text":"CALL \"TAX\" USING WS-AMOUNT"}],"limit":20000,"returned":1,"truncated":false}
{"user":"root","result":[{"id":"data:PAYROLL/WS-AMOUNT PASSES data:TAX/L-AMOUNT"},{"id":"data:TAX/L-AMOUNT PASSES data:PAYROLL/WS-AMOUNT"}],"limit":20000,"returned":2,"truncated":false}
{"user":"root","result":[{"id":"statement:PAYROLL//#1"},{"id":"statement:PAYROLL//#2"}],"limit":20000,"returned":2,"truncated":false}
```

最后一个查询走数据流的两跳（[数据流](#数据流)）：到达 DISPLAY 的写是 MOVE 和 CALL，后者按引用传递 `WS-AMOUNT`，可能改变它。

然后 `payroll.cbl` 改了（`MOVE 100` 改成 `MOVE 200`），写上层并应用：

```sh
sed -i 's/MOVE 100 TO/MOVE 200 TO/' demo/src/payroll.cbl
cobaltite analyze --project demo --base out/base/manifest.json -o out/upper --jobs 4 --apply-sql
cat out/upper/changes.json
cat out/upper/delete.jsonl
cat out/upper/apply.sql   # 加了 --apply-sql：给 ArcadeDB 的脚本；这里经 HTTP API 逐条执行
while IFS= read -r line; do
  case "$line" in ""|--*|"BEGIN;"|"COMMIT;") continue;; esac
  arcadedb-sql demo "${line%;}" >/dev/null
done < out/upper/apply.sql
arcadedb-sql demo "SELECT id, text FROM Statement WHERE id = 'statement:PAYROLL//#1'"
```

上层只列出一个变了的单元，也只删除它（连到 `TAX` 的 PASSES 和 CALLS 边随它一起重新写入）：

```json
{
  "added": [],
  "changed": [{"programs": ["program:PAYROLL"], "unit": "src/payroll.cbl"}],
  "removed": []
}
```

```
{"type":"delete","unit":"src/payroll.cbl"}
```

执行 `apply.sql`（34 条语句）后，查询显示新的文本：

```
{"user":"root","result":[{"id":"statement:PAYROLL//#1","text":"MOVE 200 TO WS-AMOUNT"}],"limit":20000,"returned":1,"truncated":false}
```

## 压缩与速度

2026-12-21 测量格式 2（ae20cda59 的 `analyze`）对比格式 1（635884b31）。**输出小 55%，峰值内存低 76%；增量运行快 5.6 到 29 倍**，因为只解析变了的单元。完整运行默认慢 31%，原因是单元的 gzip；用 `--units-plain` 时比格式 1 快 16%。

格式 3（711a01ce0）用 gzip 的快速级别（`Compression::fast()`）而不是默认级别写单元。同一机器、同一项目，2026-12-21，各跑两次：

- 完整运行 20.0 s，默认级别为 41.9 s（20.05、20.01 s 对 41.9、40.9 s）；
- 峰值内存不变（3,083 MB 对 3,087 MB）；
- `units/` 为 169 MB，默认级别为 118 MB。

格式 4 把单元写成二进制单元文件（[单元文件](#单元文件)），不再用 gzip。同一机器、同一项目，2026-12-21，在空闲的机器上（负载平均值低于 10）各跑三次，对比格式 3：

- 完整运行 15.6 到 16.3 s，格式 3 为 19.7 到 19.9 s（−20%）；
- 峰值内存 3,430 到 3,470 MB，格式 3 为 3,050 到 3,120 MB（+12%）：为 `graph.ndjson` 读单元文件的线程各自持有一个单元的行；
- `units/` 为 215 MB，gzip 快速级别为 169 MB，默认级别为 118 MB；`graph.ndjson` 逐字节相同；
- 增量运行（改一个程序，跑两次）两者都是 2.4 s，峰值内存 242 MB 对 210 MB。

格式 5 把每个二进制单元文件再用 gzip 快速级别压缩。在格式 4 的 215 MB 单元文件上单线程实测两种快速压缩：deflate 级别 1（flate2，已有依赖）得到 41.1 MB，压缩 0.60 s，解压 0.33 s；lz4（lz4_flex 库）得到 59.4 MB，压缩 0.65 s，解压 0.20 s。选了 gzip：更小，不加依赖，常用工具能读。同一项目，2026-12-21，在负载平均值低于 8 时各跑三次（机器上的其他工作会让墙钟时间波动，CPU 时间不受影响）：

| | 格式 3（gzip JSON lines，快速） | 格式 4（`.cgu`） | 格式 5（`.cgu.gz`） |
|---|---:|---:|---:|
| `units/` | 169 MB | 215 MB | 41 MB |
| 全部输出 | 2,434 MB | 2,480 MB | 2,307 MB |
| 完整运行，三次中最快 | 20.3 s | 16.0 s | 17.1 s |
| 完整运行的 CPU 时间（user） | 130.0–130.4 s | 126.9–129.1 s | 130.4–131.3 s |
| 峰值内存 | 3,080–3,099 MB | 3,406–3,446 MB | 3,456–3,472 MB |
| 增量运行（改一个程序） | 2.4 s，208 MB | 2.4 s，241 MB | 2.4 s，243 MB |

三种格式的 `graph.ndjson` 逐字节相同。

格式 6 不再为 `not-found` 重写单元文件。格式 5 先写出每个单元文件，等连接算出后，再在单线程上把每个含 not-found 语句的单元解码、重写一遍：proj100 完整运行（2,512 个 not-found 语句）中占 9.0 s，比分析本身（5.7 s）还长；连接本身只用 0.03 s。格式 6 在各线程读单元文件时加上 `not-found`。同一项目，2026-12-21，在负载平均值低于 8 时各跑三次：

| | 格式 5 | 格式 6 |
|---|---:|---:|
| 完整运行 | 16.7–18.6 s | 7.7–7.8 s（−55%） |
| 完整运行的 CPU 时间（user） | 129.6–131.8 s | 121.4–122.1 s |
| 峰值内存 | 3,448–3,506 MB | 3,383–3,513 MB |
| 增量运行，改一个程序 | 2.47 s | 2.34 s |
| 增量运行，删一个程序（重新连接它的调用者） | 2.52 s，解析 1 个单元 | 1.08 s，不解析 |

两种格式的 `graph.ndjson` 和 `upsert.jsonl` 逐字节相同。

### 1000 个程序的仓库

`parse_speed write-corpus ~/corpus 1000 3000` 为 Micro Focus 写出 1000 个约 3000 行的 Pro*COBOL 程序，共 3,004,090 行，另有 104 个共享 copybook：100 个记录 copybook（其中 `REC00` 被 57 个程序 COPY），以及每个程序都 COPY 的 4 个错误处理段。完整运行，`-j 32`，与上面同一台机器，与其他工作共用（运行期间负载平均值 5 到 16）：

| | 完整运行，`-j 32` |
|---|---:|
| 墙钟时间 | 52.1 s |
| CPU 时间（user、sys） | 1,213 s、83 s |
| 峰值内存 | 3,972 MB |
| `units/`（1000 个文件） | 411.6 MB |
| `graph.ndjson`（62,049,275 行） | 22,449.5 MB |
| `manifest.json` | 24.0 MB |
| `links.jsonl` | 29.6 MB |
| `shared.jsonl` | 0.04 MB |

从这次完整运行出发的增量运行，`analyze --base base/manifest.json -j 32`，就地修改变了的文件：

| 改动 | 解析的单元 | 墙钟时间 | 峰值内存 | 输出 |
|---|---:|---:|---:|---:|
| 一个程序（加一行注释） | 1 | 7.4 s | 1,657 MB | 65.7 MB |
| copybook `REC00`（57 个程序） | 57 | 53.2 s | 4,558 MB | 2,382 MB |
| copybook `ERR00`（每个程序），200 个程序 | 200 | 62.1 s | 3,644 MB | 8,557 MB |

每个程序都 COPY 的 copybook 改了，所有单元都变了，输出和完整运行一样大：1000 个程序时是 `upsert.jsonl` 22.4 GB，`apply.sql` 按 200 个程序的运行（200 个为 3,971 MB）推算约 20 GB（每条语句一行，单线程写出）。最后一行只跑前 200 个程序，输出为 `upsert.jsonl` 4,504 MB、`apply.sql` 3,971 MB、单元 82.5 MB；当时机器负载平均值 72 到 79，墙钟时间包括等待。

`-j` 是多少输出都相同：1000 个程序、`--compress gzip` 的完整运行，`-j 32` 和 `-j 128` 的 `graph.ndjson.gz`、`manifest.json`、`links.jsonl`、`shared.jsonl` 以及 1000 个单元文件各自的 SHA-256 都相同；24 个程序、普通输出，`-j 1` 和 `-j 32` 也相同。内存随 `-j` 增长，每个线程持有自己单元的解析结果：`-j 32` 为 3,899 MB，`-j 128` 为 13,591 MB。

### 测试里的 COBOL

解释器和 Java 运行时测试的源码里有 120 个完整程序（Micro Focus 自由格式 95 个、固定格式 7 个，GnuCOBOL 18 个；其余是由片段经 `format!` 拼出的），Pro*COBOL for Oracle 在 `apps/cobaltite-cli/tests/oracle` 有 35 个样例：共 155 个。每个目录的完整运行和 `--base` 运行都没有崩溃、没有错误：项目没变时一个单元也不解析，改一个程序时只解析该单元。未知原因都是文档里写的那些：`not-found` 是 CALL 的程序不在任何单元里，或 CALL 的数据项的值是这样一个名字；`assign` 是 ASSIGN 到数据项；`call-target` 是 CALL 一个值未知的数据项；以及找不到的 copybook（测试在运行时自己写出它们）。EXECUTE IMMEDIATE 或 PREPARE 里的字面量 SQL 字符串现在按静态 SQL 分析：它的表和列有 `READS` 和 `WRITES`。

由 `format!` 拼出的程序由 `tools/analyze-test-sources.sh` 分析：见[测试里的程序](ai-loop.md#测试里的程序2026-12-23)。

下面的表是用格式 2 测的。

项目：构建机上的 `~/proj100`，100 个约 3000 行的程序（Micro Focus，含 EXEC SQL 的 Pro*COBOL，104 个共享 copybook），由 `parse_speed write-corpus` 生成。机器：128 核，246 GB；`-j 32`。每个数是 `/usr/bin/time -v` 运行一次的结果（墙钟时间、最大常驻内存）；大小来自 `du -sb` 和 `stat`，单位 10^6 字节。

完整运行，`analyze --project proj100 -o base -j 32`：

| | 格式 1 | 格式 2（默认） | 变化 | 格式 2，`--compress gzip` | 格式 2，`--units-plain` |
|---|---:|---:|---:|---:|---:|
| 墙钟时间 | 29.2 s | 38.1 s | +31% | 64.9 s | 24.5 s |
| 峰值内存 | 12,571 MB | 3,076 MB | −76% | 3,084 MB | 3,073 MB |
| 输出总量 | 5,236 MB | 2,383 MB | −55% | 238 MB | 4,527 MB |
| `units/` | 2,617 MB | 118 MB | −95.5% | 118 MB | 2,262 MB |
| `units/`，每个程序 | 26.2 MB | 1.18 MB | −95.5% | 1.18 MB | 22.6 MB |
| `graph.ndjson` | 2,618 MB | 2,262 MB | −13.6% | 118 MB（`.gz`） | 2,262 MB |
| `manifest.json` | 0.22 MB | 2.36 MB | ×10.8 | 2.36 MB | 2.36 MB |

增量运行，`analyze --base base/manifest.json -o upper -j 32`，底层为同一格式的完整运行：

| 改动 | 解析的单元（1 → 2） | 墙钟时间（1 → 2） | 峰值内存（1 → 2） | 输出（1 → 2） |
|---|---:|---:|---:|---:|
| 一个程序（改一行注释） | 100 → 1 | 23.8 s → 2.7 s | 7,357 → 235 MB | 71.2 → 45.3 MB |
| 一个被 5 个程序 COPY 的 copybook | 100 → 5 | 26.0 s → 4.7 s | 7,376 → 538 MB | 338.4 → 207.1 MB |
| 无改动 | 100 → 0 | 23.7 s → 0.8 s | 7,184 → 234 MB | 0.22 → 2.36 MB |

差别来自：

- 每个单元分析完就以 gzip 写进自己的文件（`units/<unit>.jsonl.gz`），随即丢掉它的行；`graph.ndjson` 和 `upsert.jsonl` 从单元文件流式写出。格式 1 把所有单元的行一直留在内存里，最后再把每个文件拼成一个字符串写出。
- 边的 APOC id 是短键，空属性省略（[行格式](#行格式)）：`graph.ndjson` 小 13.6%。
- `--base` 由清单（`read`）计算键，并复用摘要（`summary`），所以没变的单元不解析。清单因此大了 10.8 倍，100 个程序 2.36 MB。
- ArcadeDB 26.12.1 的 `IMPORT DATABASE` 能直接读 `graph.ndjson.gz`（试过），不能读 zstd，所以只提供 gzip。

默认完整运行多出的时间是单元按默认级别 gzip 的时间；`--compress gzip` 对图再加一份。上层的 `upsert.jsonl` 和 `apply.sql` 仍是纯文本，因为索引工具逐行读它们。


### 格式 8：按类型的体积、默认 gzip、摘要级别

`--stats` 按顶点和边的类型打印图的行数和字节数。对 `proj100`（格式 7：6,183,897 行，2,263.4 MB）和 1000 个程序（格式 7：62,049,275 行，22,458.4 MB）：

| 类型 | 种类 | proj100 行数 | proj100 MB | 1000 程序行数 | 1000 程序 MB |
|---|---|---:|---:|---:|---:|
| `REACHES` | 边 | 4,941,077 | 1,859.2 | 49,553,008 | 18,447.7 |
| `FLOWS_TO` | 边 | 287,500 | 99.9 | 2,875,000 | 987.0 |
| `USES` | 边 | 214,355 | 72.4 | 2,143,843 | 715.3 |
| `CONTAINS` | 边 | 154,301 | 53.0 | 1,543,000 | 523.4 |
| `Statement` | 顶点 | 136,601 | 40.5 | 1,366,000 | 393.9 |
| `HAS_BLOCK` | 边 | 119,600 | 39.7 | 1,196,000 | 392.2 |
| `BasicBlock` | 顶点 | 119,600 | 20.9 | 1,196,000 | 204.6 |
| `WRITES` | 边 | 40,600 | 18.4 | 406,000 | 182.6 |
| `READS` | 边 | 34,800 | 15.6 | 348,000 | 154.7 |
| `PERFORMS` | 边 | 40,500 | 14.6 | 405,000 | 144.3 |
| `DataItem` | 顶点 | 37,076 | 12.5 | 372,546 | 122.8 |
| `HAS_PART` | 边 | 35,573 | 11.6 | 357,558 | 115.0 |
| `Paragraph` | 顶点 | 17,700 | 3.9 | 177,000 | 37.4 |
| `PASSES` | 边 | 576 | 0.2 | 56,000 | 21.0 |
| `CALLS` | 边 | 288 | 0.1 | 28,000 | 8.6 |
| `DEFINES`、`COPIES` | 边 | 2,506 | 0.8 | 24,976 | 7.5 |
| `Program`、`Table`、`Column`、`Copybook` | 顶点 | 1,244 | 0.2 | 1,344 | 0.3 |

**两者中 `REACHES` 都占字节约 82%**（每条边 372 字节，1000 个程序有 4950 万条）。在 `proj100` 上为缩小输出试过的做法（2,263.4 MB JSON lines，用 GNU gzip）：

- **边的 APOC id 用编号 `e1`、`e2`……**（现在就这样写）：gzip -6 124.2 MB → 73.7 MB（−41%），gzip -1 164.5 MB → 102.8 MB。FNV-1a 的 16 个十六进制数字是每条边 8 字节的噪声，有 590 万条边：这是 gzip 唯一去不掉的部分。
- **边两端不要 `labels`**（`"labels":["Statement"]`）：在编号 id 之上，gzip -1 102.8 → 98.5 MB，gzip -6 73.7 → 76.2 MB（反而更大）；没有采用。
- **`REACHES` 不要 `id` 属性**（可以由起点、label、`item` 和终点重新得到）：再去掉 labels 后，gzip -6 73.7 → 56.3 MB（再少 24%）；没有做，因为 schema、删除和查询都按 `id` 指定每条边。
- **顶点 ID 改用短哈希**：能省更多，但 ID（`program:PAYROLL`、`statement:PAYROLL//MAIN#3`……）是导出的接口；没有做。数字本来就是 JSON 数字；位置只写在顶点上一次，不重复写在边上；多数顶点的 `file` 等于 `unit`，但没有去掉。

格式 8 默认写 gzip（`graph.ndjson.gz`、`upsert.jsonl.gz`；纯文本用 `--compress none`），按 8 MB 分段的成员在多个线程上用默认压缩级别写：ArcadeDB 能读，任何 `-j` 下字节相同（有测试）。`--level summary` 和 `--apply-sql` 见上；同一仓库重测，2026-12-21，机器与其他工作共用（时间旁给出负载平均值）：

| | `proj100` | 1000 个程序 |
|---|---:|---:|
| `graph.ndjson.gz` | 68.1 MB（gzip 级别 6 为 124.2 MB；级别 1 为 164.5 MB） | 684.5 MB（级别 1 为 1,694 MB） |
| `units/` | 41.3 MB | 413.6 MB |
| `manifest.json` | 2.4 MB | 24.0 MB |
| 图的 JSON lines | 2,209.4 MB | 21,975.8 MB（原为 22,458.4 MB） |
| 完整运行，默认 `-j`（这里 12） | 18.6 s（负载 362），1,639 MB，CPU 163 s | 145.1 s（负载 310），1,824 MB，CPU 1,391 s |
| 完整运行，`-j 32` | | 71.5 s（负载 37），3,940 MB，CPU 1,382 s |
| `--level summary`：图、单元 | 0.64 MB、0.60 MB | 6.67 MB、6.00 MB（449,332 行，118.5 MB） |
| `--level summary`：运行，默认 `-j` | 13.4 s（负载 310），1,257 MB | 105.6 s（负载 245），1,698 MB |

这些运行期间机器因其他工作的负载平均值很高；CPU 时间是机器自己的。格式 8 之前，1000 个程序的完整运行在 `-j 32` 下是 52.1 s、3,972 MB，纯文本 `graph.ndjson` 22,449.5 MB。

200 个程序的切片（1000 个中的前 200 个，`-j` 用默认值），以它的完整运行为底层做增量：

| 改动 | 格式 7 | 格式 8，默认 | 格式 8，`--level summary` |
|---|---:|---:|---:|
| 一个程序（加一行注释） | | 2.6 s，315 MB，输出 6.1 MB（`upsert.jsonl.gz` 0.67 MB） | |
| copybook `ERR00`（全部 200 个程序） | 62.1 s，3,644 MB，输出 8,557 MB（`upsert.jsonl` 4,504 MB、`apply.sql` 3,971 MB、单元 82.5 MB） | 28.3 s，1,721 MB，输出 225.2 MB（`upsert.jsonl.gz` 137.3 MB、单元 82.9 MB） | 20.9 s，1,374 MB，输出 7.5 MB（`upsert.jsonl.gz` 1.28 MB） |
| 同上加 `--apply-sql` | （总是写） | 31.5 s（负载 13），1,945 MB，`apply.sql` 3,973 MB（由 `upsert.jsonl.gz` 的 12,443,795 行和删除语句生成的 12,445,198 条语句） | |

它的完整运行：31.1 s（负载 245），1,667 MB，`graph.ndjson.gz` 137.4 MB，单元 82.9 MB；用 `--level summary`：20.4 s，1,292 MB，图 1.29 MB，单元 1.20 MB。当时其他工作带来的负载是 72 到 245。

### 格式 12：共享的到达定义集合

**格式 12 通过共享的 `Definitions` 顶点写到达定义，且不丢信息：10,000 行时图的行数只有原来的十分之一，`analyze` 用 4.1 s 和 1.8 GB，原来是 10.0 s 和 5.1 GB；30,000 行时用 14.0 s 和 1.5 GB，原来是 42.2 s 和 10.2 GB。** 在格式 11 里，每个没有被替换的写都有一条边指向它的存储的每次读，所以 `REACHES` 边随程序大小的平方增长：在 NIST 的 NC 程序里占行数的 35%，10,000 行时占 93%。

- 信息相同：在每个语料上，格式 11 的 `REACHES` 三元组（写、读、项）与格式 12 中 `DEFINES_INTO` 连接 `REACHES` 得到的三元组排序后逐行相同（"三元组"一列）。
- 2026-12-22 在构建机（c7a.32xlarge）上测量，c36d31aaa（格式 11）与格式 12 的 release 构建，`analyze` 用默认 `-j` 和 gzip，`/usr/bin/time`，一次运行（10,000 行：两次）。生成的程序来自 `parse_speed write-corpus`（[performance.md](performance.md#实际大小程序的内存2026-12-22)）；NIST NC 是 COBOL 85 测试套件的 95 个 NC* 程序。

| 语料 | 图的行数 | `graph.ndjson.gz` | 单元文件 | `analyze` | 三元组 | 集合、其 `REACHES`、`DEFINES_INTO` |
|---|---:|---:|---:|---:|---:|---:|
| NIST NC，95 个程序 | 648,275 → 493,233 | 8.3 → 6.9 MB | 7.7 → 7.4 MB | 2.25 s，841 MB → 2.08 s，846 MB | 227,651 | 7,968、16,372、48,269 |
| 8 × 3,000 行 | 502,857 → 134,122 | 5.5 → 1.7 MB | 3.3 → 1.9 MB | 1.99 s，896 MB → 1.61 s，698 MB | 402,477 | 764、9,397、23,581 |
| 8 × 10,000 行 | 4,730,874 → 457,207 | 48.8 → 5.4 MB | 22.4 → 6.1 MB | 10.0–10.2 s，5.1–5.2 GB → 4.1–4.2 s，1.8 GB | 4,412,482 | 1,446、31,851、105,518 |
| 2 × 30,000 行 | 9,738,084 → 394,945 | 97.4 → 4.4 MB | 39.2 → 4.5 MB | 42.2 s，10.2 GB → 14.0 s，1.5 GB | 9,502,695 | 844、23,917、134,795 |

- 各次读共享的集合不多：NIST NC 每个程序 84 个集合，3,000、10,000 和 30,000 行的生成程序分别为 96、181 和 422 个。最坏情况仍是平方：每次读看到的写都不同。
- full 级别现在只比控制级别多花一点（[控制级别](#控制级别)）。
- 对查询的代价：到达一次读的写在两跳之外（`in('REACHES').in('DEFINES_INTO')`，[数据流](#数据流)）。
- 已调查并决定（2026-12-22）：测过的其他编码有不带 `id` 的边行、每次读的写放在旁边的文件、块之间的边、记录之间的边、语句对之间的边；更粗的粒度减少不到 5%，因为平方来自每次读的写的集合；旁边的文件 ArcadeDB 无法导入。

## 测试

每种顶点和边、每个 `case` 都有一个小程序，其输出由测试固定：把 JSON lines 排序后，与程序旁的文件比较。用例：

- 控制流：
  - IF；
  - 带 WHEN OTHER 的 EVALUATE；
  - PERFORM，带和不带 THRU，以及 TIMES、UNTIL、VARYING、TEST AFTER；
  - 内联 PERFORM；
  - GO TO、GO TO DEPENDING ON、ALTER；
  - AT END、INVALID KEY、ON SIZE ERROR、ON OVERFLOW、ON EXCEPTION 及其 NOT 形式；
  - EXEC SQL WHENEVER，GO TO 和 DO PERFORM 两种；
  - CICS HANDLE CONDITION；
  - STOP RUN、GOBACK、EXIT PROGRAM；
  - declaratives；
- 数据流：
  - MOVE 和 MOVE CORRESPONDING；
  - INITIALIZE；
  - READ INTO、WRITE FROM；
  - ACCEPT；
  - CALL BY REFERENCE、CONTENT、VALUE；
  - REDEFINES、RENAMES，组项与其子项；
  - 偏移与长度：组项、COMP、COMP-3、OCCURS 及 REDEFINES 它的项、PIC N、PIC G、OCCURS DEPENDING ON 之后的项、含缺失 copybook 的记录，以及只是假定的规则，均与 `cobaltite layout` 一致；
  - 经过分支和经过 PERFORM 的 REACHES；
  - 格式 12 的集合：一次写到达两次读（一个集合）、两次写到达一次读（两个写的集合）、一个语句写两个项而一个语句读它们、写组项到达它的两个字段（每个项一个集合，哈希相同），ID 在另一次运行中以及在不移动语句的编辑之后不变；
  - 不丢信息：每个测试项目里，`DEFINES_INTO` 与 `REACHES` 连接起来得到格式 11 的 `REACHES`，保存在程序旁边的 `reaches.tsv` 里；
- 程序之间：
  - 静态与动态 CALL；
  - ENTRY USING；
  - 两个程序用同一个文件；
  - 带主变量的 EXEC SQL SELECT、INSERT、UPDATE、DELETE；
  - 带 COMMAREA 的 CICS LINK；
  - IBM MQ：按其页面方向的 MQOPEN 和 MQCLOSE，实参太少的 MQCLOSE，不是 MQI 调用的名字；
  - PUT 与 GET CONTAINER；
  - RETURN TRANSID；
- 未知：CALL 数据项、ASSIGN 到数据项、主变量的 EXECUTE IMMEDIATE；
- EXECUTE IMMEDIATE 和 PREPARE 中的字面量 SQL：与静态语句相同的表和列，主变量仍是 `sql-dynamic`；
- `--level control`：没有到达定义的完整图，schema 保留它们的类型，上层可用；每个测试项目里，control 级别的单元文件等于 full 级别的去掉这些行，它的 `links.jsonl` 和 `shared.jsonl` 与 full 级别相同，control 和 summary 级别的清单与 full 级别只差 `level`；
- `--program`：单元的行的与全量图相同（APOC 边的本地编号除外），带它用到的共享顶点，没有到其他单元的 CALLS 和 PASSES；项目里没有的名字和别的级别会报错；
- 位置与 ID：
  - 被 copybook 再 COPY 进来的 copybook 里的语句；
  - 嵌套程序；
  - PROGRAM-ID 相同的两个程序，在同一文件里（`~n`）和在两个文件里（`@<unit>`，含嵌套程序、数据、带 `ambiguous` 的 CALLS 和 RUNS、清单、`--jobs 4`、`--program` 报错与 `NAME@<unit>`，以及 `run --coverage --project` 的 id）；
  - 在上层里加入和删除同一 id 的第二个程序（第一个单元 changed、它的键、它的 links，以及与新写的底层相同）；
  - 改一个段落，其他段落的 ID 不变；
  - Shift_JIS 中有两种码位的字符（≒ X'8790' 和 X'81E0'）：只有编码回去得不到的码位才有 `bytes`，来自 copybook 的语句和一个字面量中有两种码位时也一样；只改码位之后的上层；
- 上层：
  - 改源文件；
  - 改 copybook（所有 COPY 它的单元都变，别的不变）；
  - 删文件；
  - 改设置；
  - 被调程序接口变了（其调用方的 links 变；加 `--whole-callers` 时调用方整个变）；
  - 项目没变（列表为空）；
- 摘要级别：没有普通语句、基本块、数据项，每条边都连到文件里的顶点，摘要级别的上层，其他级别的底层被拒绝；
- `apply.sql`：默认不写，任何 `-j` 字节相同，来自 gzip 或纯文本的 upsert；图和 upsert 默认 gzip，`--compress none` 给出同样的行；`--stats`；
- 导入器：把示例项目的 `graph.ndjson.gz`（多段 gzip）导入 ArcadeDB，并执行用 `--apply-sql` 写出的上层 `apply.sql`。使用 `tools/arcadedb.sh` 的容器（`bash tools/arcadedb-test.sh`）；没有 COBALTITE_ARCADEDB 时这些测试被忽略，并显示原因。

## 基于哪些现有分析

导出复用已有的分析，不另写新的。

- **控制流：**
  - 取自 `cobaltite-semantics` 的 flow（`flow.rs`）：语句级图，含 PERFORM、GO TO、ALTER、SQL WHENEVER、CICS HANDLE；
  - 基本块是其中只有一个入口、一个出口的连续步骤；
  - 边的 `case` 从离开的那个语句的短语读出。
  - `cobaltite-ir` 的 IR 有基本块，但只为能整个编译的程序生成，所以不用。
- **使用：** 取自 `uses.rs`（`Program::uses`，每条带其步骤）、它对存储重叠的判断（REDEFINES、66 级、组项）和 MOVE CORRESPONDING 的配对。到达定义（`Definitions`、`DEFINES_INTO`、`REACHES`）在 flow 上根据这些使用计算，是唯一新增的分析。
- **程序之间：**
  - 调用和实参取自 `calls.rs`；
  - 文件、表和容器取自 `dataflow.rs` 和 `embedded.rs`；
  - 列取自 SQL 的解析结果（能给出时）。
- **位置与 COPY 链：**
  - 取自核心的位置和树里的 `copyStatement` 节点；
  - 链取自 API 的 `Expansion` 和 `CopyEntry`。
- **键：** 取自导出索引缓存。
