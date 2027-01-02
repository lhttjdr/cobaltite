# 图导出：控制流与数据流的 JSON lines（格式 30）

`cobaltite analyze` 输出的 JSON lines：每个程序的控制流和数据流，供图数据库使用。

相关：[ai-loop](../ai-loop.md) · [json](../../using/json.md) · [performance](../../execution/performance.md) · [文档目录](../../README.md#文档目录)

状态：格式 30。旧格式的底层会被拒绝（退出状态 3），请用 `analyze -o` 重新写。大小与速度见[压缩与速度](speed.md#压缩与速度)。每一部分都有测试固定其输出（见[测试](speed.md#测试)）。

`cobaltite analyze` 为项目里的每个程序输出语句级控制流图和数据流，并输出把程序连起来的调用、文件、表和 CICS 数据。输出是一张由带类型的顶点和带类型的边组成的图，每行一个 JSON 对象，供图数据库使用。它按 ArcadeDB 设计，底层用的是 ArcadeDB 的 Neo4j 导入器能读的格式。

- [命令](#命令)
- [输出目录](#输出目录)
- [分层](#分层)
- [行格式](#行格式)
- [ID](#id)
- [位置](#位置)
- [顶点](#顶点)
- [边](#边)
- [控制流](#控制流)
- [数据流](#数据流)
- [程序之间](#程序之间)
- [存储规则未知](#存储规则未知)
- [其他类的数据](#其他类的数据)
- [未知](#未知)
- [旧版本写出的图](#旧版本写出的图)
- [单元、键与清单](units.md#单元键与清单)
- [上层](units.md#上层)
- [控制级别](units.md#控制级别)
- [摘要级别](units.md#摘要级别)
- [下钻到单个程序](units.md#下钻到单个程序)
- [导入 ArcadeDB](arcadedb.md#导入-arcadedb)
- [压缩与速度](speed.md#压缩与速度)
- [测试](speed.md#测试)
- [基于哪些现有分析](speed.md#基于哪些现有分析)

## 命令

```
cobaltite analyze --project <dir> -o <base> [--level full|summary] [--compress gzip|none]
cobaltite analyze --project <dir> --base <base>/manifest.json -o <upper> [--whole-callers] [--apply-sql]
```

- `--project <dir>`：项目及其设置 `cobaltite.toml`，与 `export`、`find` 相同：源文件、方言、格式、编码、copybook 路径、SQL 预编译器、CICS。默认是当前目录。命令行上的源文件和 `--dialect` 之类的选项不起作用，因此拒绝：请写在 `cobaltite.toml` 中。
- `-o <dir>`：输出目录，必须不存在、为空，或是 `analyze` 以前的输出。以前的输出会重新写。其他目录一律拒绝（[输出目录](#输出目录)）。
- `--base <manifest>`：输出上层，即与该底层的差异。不给这个选项时输出底层，即整个项目。上层的清单会被拒绝，因为上层的目录里只有与底层的差异。
- `--whole-callers`：在上层里，把与其他程序之间的边有变化的程序整个作为一个单元输出。适用于索引工具只能整程序替换的情况。
- `-j, --jobs <n>`：同时分析的文件数，每个文件一个线程（默认每个 CPU 一个，最多 12 个，因为每个线程持有约 128 MB 的解析结果：不超过可用内存的一半，也不超过 1.5 GB）。与 `check` 一样，线程数不同，输出相同。
- `--compress gzip|none`：默认 `gzip`：`graph.ndjson.gz` 和 `upsert.jsonl.gz` 是 gzip（每段 8 MB，多线程压缩，所以任何 `-j` 下字节都相同）。ArcadeDB 26.12.1 的 `IMPORT DATABASE` 能导入 `.gz`，不能读 `.zst`。`none` 写纯文本的 `graph.ndjson` 和 `upsert.jsonl`。
- `--level full|control|summary`：默认 `full`，完整的图。`control` 是除数据的到达定义（`Definitions` 顶点以及 `DEFINES_INTO` 和 `REACHES` 边）之外的完整图（[控制级别](units.md#控制级别)）。`summary` 只写程序、例程、copybook、文件、文件描述、表、列、容器、事务、节、段落以及 CALL 和 EXEC CICS 语句，程序与其节、段落之间的 CONTAINS，以及 COPIES、到文件描述的 DEFINES、ASSIGNED_TO、STARTS、CALLS、RUNS：没有其他语句、基本块、数据项、`Definitions`、DEFINES_INTO、REACHES、USES、PASSES（[摘要级别](units.md#摘要级别)）。清单记下级别，底层只能在自己的级别下使用。
- `--apply-sql`（配合 `--base`）：同时写 `apply.sql`，即 `delete.jsonl` 和 `upsert.jsonl` 的 ArcadeDB 脚本。不加这个选项就不写。
- `--program <name>`：只写一个程序的底层，即它源文件所在的单元在完整级别下的图（[下钻到单个程序](units.md#下钻到单个程序)）。
- `--stats`：按顶点、边的类型打印图的行数和字节数，从大到小。
- `--units-plain`：单元文件写成普通的 `.jsonl`，不写二进制的 `.cgu.gz`（调试用）。

只要输出写成功，退出码就是 0，即使有程序分析失败。这些程序和原因记在清单里，见[未知](#未知)。

### 输出目录

`analyze` 只删除它自己写的文件。它在改动任何东西之前先检查目录；拒绝时退出码为 3，消息说明目录里有什么，所有文件保持原样。没有强制执行的选项。

| `-o` 指定的 | 结果 |
| --- | --- |
| 不存在或为空的目录 | 写入 |
| 以前的输出（底层或上层，完整或未写完） | 删除 `analyze` 写的文件，重新写 |
| 以前的输出，旁边有您自己的文件，如 `notes.txt` | 您的文件保留 |
| 以前的输出，但 `units/` 里或 `analyze` 使用的文件名（如 `schema.sql`）下有您自己的文件 | 拒绝 |
| 含有其他内容的目录 | 拒绝 |
| 项目目录、底层目录、当前工作目录，或包含它们的目录 | 拒绝，经由链接或 `..` 指定时也一样 |
| 项目里的目录，如 `out/` | 与其他目录相同；不会被当作源文件读取 |
| 文件 | 拒绝 |

- 写入期间，目录里有 `analyze.unfinished`，旧的 `manifest.json` 最先删除。有 `analyze.unfinished` 或没有 `manifest.json` 的目录不是完整的层：那次运行被中断或出错结束。用同一个 `-o` 再运行一次即可。不要往它的 `units/` 里放文件：与单元文件同名的文件（如 `units/src/payroll.cbl.cgu.gz`）会被当作那次运行写的而删除。运行中断时正在写或正在删除的输出文件（如 `links.jsonl`）也是如此。
- 两次运行同时写同一个目录时，后一次被拒绝。
- 要使用被拒绝的目录，请自己清空它，或指定另一个目录：

```
cobaltite analyze --project demo -o out/base
```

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
- 边的 APOC `id` 只是一个短的本地键：`e` 加边在文件里的编号（`e1`、`e2`……），按写出顺序计数。我们的边 ID 在属性 `id` 里，导入器原样保留边的属性。（单元文件里用边 ID 的 FNV-1a 哈希，16 个十六进制数字，见[单元文件](units.md#单元文件)。）导入器的记录 ID（RID）是它内部的，不使用。
- 值为空的属性（空列表、空字符串或 false；`found` 和 `analysed` 保留 false）不写。
- 属性是平的：字符串、数、布尔值和字符串列表。APOC 导出里没有 map，所以位置拆成几个属性来写（[位置](#位置)）。
- 值为空的属性省略：空列表、空字符串、`null`，以及除 `found` 和 `analysed` 外的 `false`（所以不是由语句复制进来的文本，其位置不带 `copy`）。
- 一个文件里，所有顶点在所有边之前，与 APOC 导出相同。
- 程序的每个顶点和边都有属性 `unit`，即它所属的单元（[单元](units.md#单元键与清单)）。程序之间共享的顶点（文件、表、列、copybook、容器）是 `"unit":"shared"`。

## ID

ID 写作 `<kind>:<name>`。kind 把不同类型的 ID 分开，例如嵌套程序 `program:A/B` 与节 `section:A/B`。名字一律大写，与 COBOL 比较名字的方式一致。

| kind | 名字 | 例 |
|---|---|---|
| `program` | PROGRAM-ID；嵌套程序为 `OUTER/INNER`；类、方法和重复的名字见[程序的名字](#程序的名字) | `program:PAYROLL`、`program:SHOWS/OBJECT/show(V:S9(9):BINARY)` |
| `missing` | `CALL` 中找不到程序的名字，而项目中某个程序的 ID 正是 `program:` 加这个名字，只是没有 `CALL` 能找到它：带 `AS` 的程序（写了 `PROGRAM-ID. S2 AS "EXTY".` 之后，只有 `CALL "EXTY"` 能找到 `program:S2`）、调用原型，或没有 `PROCEDURE DIVISION` 的程序。它是 `found: false` 的 `Program`；没有程序使用该 ID 时，它的 ID 是 `program:` 加名字 | `missing:S2` |
| `section` | `PROG/SECTION` | `section:PAYROLL/MAIN-SECTION` |
| `paragraph` | `PROG/SECTION/PARA`；不属于任何节的段落节名为空：`PROG//PARA`；同一节中第二个同名段落为 `PARA~2`，第二个同名节也是如此 | `paragraph:PAYROLL//MAIN` |
| `statement` | `<段落名>#<n>`，段落里第 n 个语句，从 1 起，嵌套语句按正文顺序计数 | `statement:PAYROLL//MAIN#3` |
| `block` | `block:` 后接其第一个语句的 ID；没有语句的段落的入口为 `#0` | `block:PAYROLL//MAIN#3` |
| `data` | `PROG/` 加限定名，最外层在前，用 `.` 连接；FILLER 写作 `FILLER~n`，即其所在组里第 n 个，从 1 起 | `data:PAYROLL/EMP-REC.EMP-NAME` |
| `fd` | `PROG/` 加 SELECT 的文件名 | `fd:PAYROLL/EMP-FILE` |
| `file` | ASSIGN 的外部名：字面量照程序里的写法，词的规则见[程序之间](#程序之间) | `file:EMPFILE` |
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

程序在 ID 里的名字是它的 PROGRAM-ID、CLASS-ID 等，大写，前面是包含它的程序的名字。没有这样的名字、或名字相同的程序，按下面的规则命名。`run` 的覆盖率用同样的名字（[coverage.md](../../execution/coverage.md#文件)）。

- 类的工厂、对象和类对象（Micro Focus 的 `CLASS-OBJECT`，Object COBOL 4.1 lrooxt 的 17.4）为 `FACTORY`、`OBJECT` 和 `CLASS-OBJECT`；使用 `SELF` 或类对象数据的类的 `PROCEDURE DIVISION`，以及没有 `CLASS-OBJECT` 段而有 `LOCAL-STORAGE SECTION` 的类的 `PROCEDURE DIVISION`，为其中的 `INITIALIZATION`（`ACCOUNT/CLASS-OBJECT/INITIALIZATION`，Server Express 2.0 opclap 的 11.4.2）；Micro Focus 的索引器为 `INDEXER` 加参数（见下）。什么也没给出名字的程序按其种类命名（`PROGRAM`、`METHOD`、`PROPERTY`、`ITERATOR`），所以没有 ID 以 `/` 结尾。
- 方法为名字加签名：参数的类型，包括 USING 的参数和方法名之后括号里的参数，每个写作 `[V:|O:|PARAMS:]<picture>[:<usage>][[n]]`（BY VALUE、BY OUTPUT、PARAMS，不带 AS 时也一样；组项为 `G<字节数>`，大小未知时为 `G?`：见[存储规则未知](#存储规则未知)，或缺失的 copybook），如 `show(V:S9(9):BINARY,V:X)`。`COMP`、`COMP-4` 和 `BINARY` 在那里都是 `BINARY`，`COMP-5` 是 `COMP-5`；带字节数的参数把字节数写在用法之后：`show(V:S9(9):BINARY(4))`。RETURNING 不在其中，与 Enterprise COBOL 的签名相同（6.4 Language Reference，"Method signature" 第 111 页，"Method overloading" 第 112 页）。所以增加、删除或移动一个重载不会改变其他 ID。
  - 带 `AS` 的参数用其后所写的类型代替 picture，写成大写，OCCURS 的每一维写作 `[n]` 或 `[ANY]`：`show(V:STRING,O:BINARY-LONG UNSIGNED,PARAMS:STRING[ANY])`。类型按所写的样子：`AS TYPE X` 和 `AS X` 的 ID 不同，因为单独的 `X` 可以是 REPOSITORY 中代表另一类型的类名；`BINARY-LONG` 和 `BINARY-LONG SIGNED` 的也不同。
  - 没有写传递方式时，括号里的参数为 BY VALUE；USING 的参数为 BY REFERENCE（没有字母），但在 `EXTENSION` 方法中为 BY VALUE（Visual COBOL 12.0 的 Method Signature）。改变这一默认值的 `METHODDEFAULT"value"` 被拒绝。
  - USING 中写的传递方式一直有效到下一个；括号里的只对自己的参数有效：`(REFERENCE A AS STRING B AS STRING)` 是 `show(STRING,V:STRING)`。同一页两种读法都说得通（[证据](../../evidence/README.md#micro-focus方法头括号中的传递方式)）；这里只决定 ID。
  - 有 `FOR` 时，接口写在最后：`CHECKALARM(BINARY-LONG) FOR TYPE IALARM1`，索引器（`INDEXER(V:BINARY-LONG) FOR TYPE INTERFACE1`）和属性也一样。一个类可以为两个接口实现名字和签名相同的成员（Visual COBOL 12.0 的 Methods、Indexers 和 Properties）。
  - Micro Focus 的索引器和迭代器的 ID 中也有参数：`INDEXER(V:BINARY-LONG)`；没有参数的只有名字：`EVENS`。没有写传递方式时，参数也为 BY VALUE，因为两者都不能有引用参数（COBCH1666）。
  - Micro Focus 的运算符（`OPERATOR-ID`，HRLHLHPDFX11）为 `OPERATOR` 加符号和签名：`OPERATOR +(V:TYPE C,V:TYPE C)`；`/` 写作 `%2F`。`IMPLICIT` 和 `EXPLICIT` 在最后还有返回的类型：`OPERATOR IMPLICIT(V:TYPE C) RETURNING STRING`，因为两个转换可以只在这一点上不同。测试：`operators_have_their_symbol_and_signature_in_their_ids_hrlhlhpdfx11`。
  - 泛型方法的类型参数（`USING T`）不在 ID 中，因为没有页面讲到只在类型参数上不同的两个方法。如果有两个，第二个为 `~2`。
  - 测试：`overloads_have_the_type_after_as_in_both_headers_guid_c37c8ac1`、`using_without_a_phrase_is_by_value_in_an_extension_method_7q_yz3dnyr3rtzvkoxvlja`、`members_for_two_interfaces_have_the_interface_in_their_ids_l_sgazftlui2b4yrxcgbda`、`indexers_and_iterators_have_their_parameters_in_their_ids_hpb6irkjfz4s1uqblygnuq`、`type_parameters_are_not_in_the_id_oyk5_qkmqopv4yhtvyxjdw`。
- 用字面量写的方法名保留大小写。Enterprise COBOL "以区分大小写的方式" 处理它（第 111 页）；Micro Focus 只在 OOCTRL(+F) 时把调用的方法名转成小写，为了 Java（HRLHLHOOXT01）。
- 名字里的 `%`、`/`、`~`、`,` 和 `@` 写作 `%25`、`%2F`、`%7E`、`%2C` 和 `%40`，所以 `@<unit>` 的 `@` 不会出现在名字里：字面量 `PROGRAM-ID. "P@X.CBL".` 是 `P%40X.CBL`，而不是单元 `X.CBL` 里的 `P`。
- 在同一个源文件里，同一程序内或顶层与前面同名的程序为 `NAME~n`，即该名字的第 n 个，从 2 起。只有两个 PROGRAM-ID 相同的顶层程序，或两个签名相同的方法（Enterprise COBOL 不接受，第 112 页；泛型方法见上）才会这样。
- 在一个项目的两个文件里，PROGRAM-ID 相同的两个程序加 `@<unit>`，如下。

项目里不同文件中 id 相同的两个程序，用它们的单元（文件路径）区分：`program:PAYROLL@src/old/payroll.cbl`。没有其他文件同名的程序保留原来的 id。

- 哪些：不在其他程序里、且项目里另一个文件也有同一 id 的程序。它们全都加 `@<unit>`，没有哪个保留原 id，所以 id 不取决于哪个文件先在。
- 位置：加在最外层程序的名字之后，它下面的每个 id 都一样：`paragraph:PAYROLL@src/old/payroll.cbl//MAIN`、`data:PAYROLL@src/old/payroll.cbl/EMP-REC`、`program:PAYROLL@src/old/payroll.cbl/INNER`，方法带签名：`program:SHOWS@src/shows.cbl/OBJECT/show(V:X)`。每个顶点的 `unit` 就是该路径，去掉 `@` 和单元即得不带它的 id。
- 与 `~n` 的关系：同一文件里的两个同名程序是 `NAME` 和 `NAME~2`（见上），`@<unit>` 只因其他文件而加。`src/t.cbl` 里有两个 `T`、`src/t2.cbl` 里有一个时，id 是 `T@src/t.cbl`、`T~2` 和 `T@src/t2.cbl`：`~n` 在文件内计数，`@<unit>` 区分文件。
- 清单的 `programs` 用这些 id 列出它们；这种程序的摘要带 `plain`，即不带 `@<unit>` 的 id。
- 对该名字的 CALL（没有更近的同名嵌套程序时），以及写了它的 CICS 事务，连到其中每一个，带 `ambiguous`（[程序之间](#程序之间)）；如果有文件叫该名字，Micro Focus 的 CALL 只连到那个文件的程序。
- 加入同一 id 的第二个程序，会使第一个的单元变化：它的 id 加上 `@<unit>`（[上层](units.md#上层)）。删掉它，剩下的那个变回原样。
- 对这种名字的 `analyze --program NAME` 会报错并列出单元；`--program NAME@<unit>` 选其中一个（[下钻到单个程序](units.md#下钻到单个程序)）。
- `run --coverage --project <dir>` 写出同样的 id（[coverage.md](../../execution/coverage.md#文件)）。

## 位置

来自源码的顶点有这些属性：

| 属性 | 含义 |
|---|---|
| `file` | 文本所在文件，相对项目根，用 `/` 分隔；文本在 copybook 里时为该 copybook |
| `line`、`column` | 第一个字符；都从 1 起算；column 是物理行里的字符列（固定格式下第 8 列就是 8），按字符计，不按字节 |
| `end_line`、`end_column` | 最后一个字符（含）；没有时不写 |
| `copy` | 把这段文本复制进来的语句链（`COPY`、`EXEC SQL INCLUDE`、`-INC` 和 `++INCLUDE`），最外层在前，每项是该语句的 `file:line:column`；不在 copybook 里的文本为 `[]` |

`check`、`run`、`test` 的 JSON 和覆盖率输出用同一套写法，在那里写成对象（`{"file":..., "line":..., ..., "copy":[{"file":...,"line":...,"column":...}]}`）。只有这里把属性拆平。

## 顶点

| 类型 | 是什么 | `id`、`unit` 和位置之外的属性 |
|---|---|---|
| `Program` | 程序，包括嵌套程序 | `name`、`source`（所在文件）、`dialect`、`entries`（ENTRY 名）、`using`（形参的 ID，按顺序）、`analysed`（分析失败时为 false）、`cut`（源程序无法读到该程序的结尾：[不完整的单元](units.md#不完整的单元)）、`storage_unknown`（为何没有数据项带偏移和长度：见[存储规则未知](#存储规则未知)）、`hands_on_return_code`（它可能把图中没有语句读取的 RETURN-CODE 值交给调用者：见[数据流](#数据流)）、`refused_options`（用于它的选项为何被拒绝：见[未知](#未知)） |
| `Section` | 过程部的节 | `name`、`declarative` |
| `Paragraph` | 段落 | `name` |
| `Statement` | 语句 | `verb`（`MOVE`、`EXEC SQL`、`EXEC CICS` 等）、`text`（源码原样，最多 200 个字符，按记号顺序生成：记号之间连续的空格、换行和注释写成一个空格，中间没有间隔的记号保持相连，如 `G-1`、`A-1B (3:2)`；续行的单词或字面量是一个整体；COPY REPLACING 或 REPLACE 的替换文本出现在被替换的位置，如 `(TAG)-WEEK` 写成 `PAYROLL-WEEK`）、`ends`：STOP RUN、GOBACK、EXIT PROGRAM 时为 `stop-run`、`goback`、`exit-program`；`mqi`：IBM MQ 的 CALL（`MQOPEN` 等；[IBM MQ](#ibm-mq)）；`sets_return_code`（true）：可能设置本程序 RETURN-CODE 的 CALL（[数据流](#数据流)）；`bytes`：`text` 中某字符在源程序中的码位无法从文本得知时（[有两种码位的字符](#有两种码位的字符)） |
| `BasicBlock` | 依次执行的一串语句 | `statements`（这些语句的 ID，按顺序） |
| `DataItem` | 数据描述项 | `name`、`level`、`section`（`file`、`working-storage`、`local-storage`、`linkage` 等）、`picture`、`usage`（`display`、`binary`、`packed`、`national`、`index-name` 等）、`occurs`（最大次数）、`occurs_depending`、`redefines`（ID）、`index_of`（索引名所属表的 ID）、`offset`、`length`、`offset_varies`、`unbounded`（[数据流](#数据流)；存储规则未知时三者都没有）；特殊寄存器只有 `name` 和 `special_register`（[数据流](#数据流)） |
| `Definitions` | 一个数据项的、到达它某次读的那些写的集合（[数据流](#数据流)） | `item`（数据项的 ID）；没有位置 |
| `FileDescription` | 程序里的一个文件，即 SELECT 与 FD | `name`、`organization`（没写时为 `sequential`）、`access`（没写时为 `sequential`）、`assign`（照原写法）、`sort` |
| `File` | 外部文件，程序之间共享 | `name` |
| `Table` | SQL 表或视图 | `name`、`schema` |
| `Column` | 表的列 | `name` |
| `Copybook` | `COPY`、`EXEC SQL INCLUDE`、`-INC` 或 `++INCLUDE` 所指的 copybook，不论该语句是否执行了 | `path`（相对项目；cobaltite 自带的为 `<builtin>/...`）、`found`、`builtin`；没找到的还有大写的 `name` 和 `library`。同一个找不到的名字只有一个顶点 `copybook:?<NAME>`，不论由哪种语句指出。语句未执行的原因在清单中该单元的 `warnings` 里（[单元](units.md#单元键与清单)） |
| `Routine` | CALL 所指的运行时例程：Micro Focus Unit Testing Framework、DL/I、Pro*COBOL 的例程；IBM MQ 的调用；编译器库例程 | `name`、`kind`（`unit-test`、`dli`、`oracle`、`mq`；`mf-library`、`gc-library`、`ibm-library`、`rm-library`、`acu-library`），`mq` 时有 `page`（IBM MQ 参考的页面），库例程时有 `page`、`book` 和 `executed`（Cobaltite 执行的例程，如 `CBL_TOUPPER`，以及执行部分功能的 `X"AF"` 为 `true`） |
| `Container` | CICS 容器 | `channel`、`name` |
| `Transaction` | CICS 事务 | `name` |

### 有两种码位的字符

`Statement` 的 `text` 中有字符在源程序中的码位不是把文本编码回去得到的码位时，带 `bytes`：按其文件的编码写出的文本，十六进制（每字节两位大写数字），用源程序中的码位。没有这种字符就没有 `bytes`，其他程序的行与以前相同。

- Shift_JIS 中 ≒ 是 X'8790'（NEC 第 13 区）和 X'81E0'（JIS X 0208），纊 是 X'ED40'（NEC 选定 IBM 扩展）和 X'FA5C'（IBM 扩展）；解码后每对都成为同一个字符。对 Micro Focus 来说两个码位是两个字符（HRLHLHDBCS0ZU902；[input.md](../../using/input/README.md#源程序的编码)）。
- 编码回去得到的码位按 WHATWG Encoding Standard：≒ 为 X'81E0'，纊 为 X'FA5C'。X'81E0' 的 `MOVE '≒' TO A` 没有 `bytes`；X'8790' 的则有 `bytes` `4D4F5645202787902720544F2041`。
- `bytes` 覆盖与 `text` 相同的字符（最多 200 个），间隔为一个空格（X'20'）。一个字面量可以同时有两种码位；来自 copybook 的语句用 copybook 中的码位。
- 这种字符的码位无法得知时也没有 `bytes`：与其 token 其余部分编码不同的文件中的字符，或读取器没有看到其自身字节的字符。ID 和名字仍是文本。
- 单元的键对其文件的字节做哈希（[单元、键与清单](units.md#单元键与清单)），所以只改码位也会改变该单元；未改的单元保持键和行不变。

### 密码

`EXEC SQL CONNECT` 的 `text` 中，密码在语法的每种形式中都写作 `***`，这样的语句没有 `bytes`。含有 `CONNECT` 的外层语句（如 `IF`、`EVALUATE` 或内联 `PERFORM`）的 `text` 也是如此。`CONNECT` 中语法不认识的部分也写作 `***`。测试 `passwords_of_connect_are_not_in_the_graph_bcj1764777205979`、`passwords_of_nested_connects_are_not_in_the_graph_bcj1764777205979`。

- Oracle 其他带密码的语句也写作 `***`，包括 `EXECUTE IMMEDIATE`、`PREPARE` 或语句块的字面量中的语句：`IDENTIFIED BY`、`ALTER USER` 的 `REPLACE`，以及 `ADMINISTER KEY MANAGEMENT` 和可插拔数据库的密码与密钥。测试 `passwords_of_statements_of_oracle_are_not_in_the_graph`。
- SQL Server 和 Db2 语句的密码也是如此，例如 `CREATE LOGIN`、`SET ENCRYPTION PASSWORD` 和 `sp_setapprole`（[有哪些](../../using/input/sql.md#语句中的密码)）。测试 `passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph`。较早版本的 Cobaltite 写出的格式 25 的图可能含有这些密码：如果您的程序中有这样的语句，请用 `analyze -o` 重新写底层，删除旧的图文件，并重新导入数据库。
- 格式 16 及以前的图可能含有 `CONNECT` 的密码，格式 23 及以前的图可能含有其他语句的密码。用 `analyze -o` 重新写底层：旧格式的底层会被拒绝。请删除旧的图文件，并重新导入数据库。
- 只隐藏 `EXEC SQL` 中的密码。程序移到项目中的密码仍在那条 `MOVE` 的 `text` 中。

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
| `USES` | Statement | DataItem | `access`（`read`、`write`、`update`、`length`、`any`）、`implicit`、`mq_parameters`、`mq_version`（[IBM MQ](#ibm-mq)） | 程序 |
| `DEFINES_INTO` | Statement（写） | Definitions | | 程序 |
| `REACHES` | Definitions | Statement（读） | | 程序 |
| `READS`、`WRITES` | Statement | FileDescription、Table、Column、Container | `host`（宿主变量的 ID）、`into`、`from` | 程序 |
| `ASSIGNED_TO` | FileDescription | File | | 程序 |
| `COPIES` | Program | Copybook | 每条语句一条边：`form`（`COPY`、`INCLUDE`、`-INC` 或 `++INCLUDE`）及其位置（`file`、`line`、`column`、`end_line`、`end_column`，在 copybook 里的还有 `copy`）。语句不在任何程序里时有 `outside: true`：边从源文件中的下一个程序出发，在最后一个程序之后则从最后一个程序出发 | 程序 |
| `CALLS` | Statement | Program、Routine | `static`（目标为字面量时为 true）、`via`（`call`、`link`、`xctl`、`start`） | links |
| `PASSES` | DataItem | DataItem | `order`、`passing`（`reference`、`content`、`value`、`commarea`、`returning`）、`statement`（CALL 的 ID） | links |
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
| `cics:<condition>` | EXEC CICS，到 HANDLE CONDITION、AID 或 ABEND 的标签 |
| `declarative` | 从语句到可能因它执行的 USE 过程 |

没有 `FLOWS_TO` 出边的块结束运行单元或程序，其最后一个语句带 `ends`。

边的生成方式：

- case 来自控制流分析在建立每条连接时记下的值（`cobaltite_semantics::flow::Case`），导出时不从文本猜测。
- 块从以下位置开始：有多条边指向的语句、非 `next` 边的目标、有多条出边的语句之后，以及每个段落。
- 没有语句的段落自成一块 `block:P/S/PARA#0`，`statements` 为空；没有语句的节是 `block:P/S/#0`。
- 没有语句的 WHEN 共用下一个 WHEN 的语句：每个 WHEN 一条边，如 `when:1` 和 `when:2`。末尾没有语句的 WHEN，以及没有语句或不存在的 WHEN OTHER，走到 EVALUATE 之后。
- 同时有某个短语和它的 NOT 短语（如 ON SIZE ERROR 和 NOT ON SIZE ERROR）的语句没有 `next` 边：两者必执行其一。
- PERFORM：从 PERFORM 进入过程是 `perform`；从每个到达最后一个过程（THRU）末尾的块回到 PERFORM 之后是 `return`。有 TIMES、UNTIL 或 VARYING 时，返回到判断：`loop` 回到过程里，`loop-exit` 出循环。先判断时，PERFORM 本身也有一条 `loop-exit` 出边。最后一个过程本身以 PERFORM 结尾时，内层过程末尾的块也有一条 `return` 回到外层 PERFORM 之后。
  - 被执行的过程末尾是其他会执行过程的语句时也一样：SORT 和 MERGE（INPUT、OUTPUT PROCEDURE）、XML PARSE、带 WHENEVER ... DO PERFORM 的 EXEC SQL，以及有 USE 过程的 I/O 语句。
  - 从内层范围用 GO TO 到达外层范围的末尾，在每种方言下都算作外层的返回。PERFORM-TYPE"MF" 时只有最内层的范围返回（HRCDRHCDIR53），所以这时图里可能有实际运行不会走的 `return`，以及经它到达读的写。
- 有循环的内联 PERFORM 以 `loop` 进入其语句，以 `loop-exit` 出去；最后一个语句以 `next` 回到它。
- 过程的末尾也走到下一个过程（`next`），即没有被 PERFORM 时的情形。
- EXEC SQL 在执行过程（DO PERFORM）时也保留其 WHENEVER 的 case。
- EXEC CICS：从每个可能处于其作用之下、并且会以此方式失败的命令，到 HANDLE CONDITION、AID 或 ABEND 的标签，case 为按原文书写的 `cics:<条件>`（`cics:NOTFND`；`cics:PF3`；HANDLE ABEND LABEL 为 `cics:ABEND`），而不是从 HANDLE 出发（CICS TS 5.3 Application Programming Reference SC34-7402-00，pp. 314 to 320, 418, 424）：
  - 沿控制流跟踪之后对同一条件的 HANDLE 或 IGNORE CONDITION，以及 PUSH HANDLE 和 POP HANDLE；
  - 带 RESP 或 NOHANDLE 的命令不到 HANDLE CONDITION 和 AID 的任何标签；
  - 只有手册中该命令一节列出的条件才到其标签；没有被点名、且默认结束任务的条件到 ERROR 的标签。手册里没有的命令（如 INQUIRE FILE）可能有任何条件；
  - 旧版本的条件中，DSIDERR 就是 FILENOTFOUND，case 也写作 `cics:FILENOTFOUND`；INVTSREQ 是 RETRIEVE 的条件（CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1，pp. 98, 283）。任何命令都没有的条件：见[未知](#未知)；
  - HANDLE AID：从 RECEIVE 和 RECEIVE MAP；
  - HANDLE ABEND：从不带 CANCEL 的 ABEND，以及每个有条件的命令，带 RESP 时也一样，因为 LINK 启动的程序可能异常终止。其他语句处的程序检查也会到该标签：这些路径没有边，HANDLE ABEND 带 `unknown: ["abend"]`。
- XML PARSE 为每个事件执行一次处理过程：过程的末尾以 `loop` 回到 XML PARSE，以 `return` 到其后（Enterprise COBOL 6.4 Language Reference SC27-8713-03，pp. 491, 493）。
- `declarative`：从 OPEN、CLOSE、READ、WRITE、REWRITE、DELETE、START、UNLOCK 到本程序的 USE AFTER ERROR 节。条件是该节点名了语句的某个文件，或点名了一个模式（INPUT、OUTPUT、I-O、EXTEND），而本程序有 OPEN 以该模式打开其中某个文件。节的末尾以 `return` 回到该语句之后。USE 本身从不执行（HRLHLHPDFC0C），不设置 FILE STATUS。外层程序的 declarative（GLOBAL）、USE FOR DEBUGGING 和 USE BEFORE REPORTING 暂时没有边。
- SORT（HRLHLHPDFC04）和 MERGE（HRLHLHPDFA01）自己打开、读、写和关闭文件，并在那里执行这些文件的 USE 过程。USING 文件以 INPUT 打开，GIVING 文件以 OUTPUT 打开；程序中的 OPEN 以什么模式打开它们不影响这里。
  - USING：从 SORT 或 MERGE 出发的 `declarative`；有输出过程时，从节的末尾以 `perform` 到输出过程。MERGE 在输出过程取记录时读这些文件，在它之后关闭它们：所以从其文件的每个 RETURN 和从输出过程的末尾也有 `declarative`。
  - GIVING：从输入过程的末尾出发的 `declarative`；没有输入过程时从该语句出发。
  - 节的末尾还以 `declarative` 回到节的开头，并从 USING 的节到 GIVING 的节：这些操作可能不止一个失败。
- `declarative`：从 OPEN、CLOSE、READ、WRITE、REWRITE、DELETE、START、UNLOCK 到本程序的 USE AFTER ERROR 节。条件是该节点名了语句的某个文件，或点名了一个模式（INPUT、OUTPUT、I-O、EXTEND），而本程序有 OPEN 以该模式打开其中某个文件。节的末尾以 `return` 回到该语句之后。外层程序的 declarative（GLOBAL）、USE FOR DEBUGGING 和 USE BEFORE REPORTING 暂时没有边。

## 数据流

- `USES` 把每个语句连到它读或写的每个数据项，取自使用分析的结果（`Program::uses`）：
  - 被写的项：MOVE（含 CORRESPONDING，每个项一条边）、COMPUTE 等算术语句、INITIALIZE（它点名的项；有 REPLACING 时，是其中属于所列类别的各项，HRLHLHPDF90B）、READ INTO、RETURN INTO、ACCEPT、STRING 和 UNSTRING 的接收项、SET，以及 CALL 和 INVOKE BY REFERENCE 的实参（`update`：被调程序或方法可能读也可能写它），但 IBM MQ 的调用给出参数方向时按方向（[IBM MQ](#ibm-mq)）；
  - Micro Focus 的 `INVOKE A AS C "m"` 的 A 为 `update`：它是方法的数据，方法可能读也可能写它，如 "setValue"（clintr0k）。是哪个方法不影响结果。该处的对象引用为 `read`；
  - CALL 或 INVOKE 的 RETURNING 或 GIVING 之后的项是 `write`；Micro Focus 的是 `update`，因为被调程序或方法头部的项就使用它的存储（HRLHLHDPF602），使用调用约定 1024 时它是第一个参数（HHMXCHMIXL19）：被调程序可以读它，也可以让它保持原样。RM/COBOL 的 CALL 也是 `update`：它等同于 USING 的实参（Language Reference 12，第 283 页）；
  - EXEC SQL 的宿主变量按它在语句中的位置是 `read` 或 `write`。在 PL/SQL 块和存储过程的 CALL 中：
    - INTO 和 `:=` 的目标、函数的结果、`OUT` 绑定是 `write`；USING 的绑定不写方向时是 `IN`，即 `read`；
    - 只由一个宿主变量构成的实参（连同指示变量）是 `update`，因为只有过程知道它的方向；`IN OUT` 绑定和游标变量也一样；
    - 是表达式的实参（如 `P(:A + 1)`）和宿主表的下标是 `read`；
    - `EXECUTE ... USING` 的宿主变量，在预备的文本可能给它们赋值时是 `update`（Pro*COBOL Programmer's Guide 10.2，9-22）：PL/SQL 块、CALL、RETURNING，或文件中不是字面量的文本。否则是 `read`；Db2 总是 `read`。对 OpenESQL，只有带 `OUT`、`OUTPUT`、`INOUT` 或 `? =` 的调用（Visual COBOL 12.0 的 cdz1742952471651），或文件中不是字面量的文本，才给出值。这种调用的游标的 `CLOSE` 给 `OPEN ... USING` 的宿主变量的值不显示；
    - 在 OpenESQL 中，CALL 的参数按所写的方向，不写时是输入；EXECSP 的参数只有写了 OUT 或 OUTPUT 才是输出（Visual COBOL 11.0，HRDBRHESQL04、HRDBRHESQL0F）；
    - 它们都不终止更早的写：语句可能失败，也可能执行不到赋值；
  - INDEXED BY 的索引名自成一个 `DataItem`，带 `usage: index-name` 和 `index_of`（其表的 ID），没有 `level`、`offset` 和 `length`，因为它不属于记录（HRLHLHPDF40F）。SET、PERFORM VARYING 和下标像使用数据项一样使用它。SEARCH 读写该表的索引，VARYING 写的是同一个表的索引时则读写那个索引，带 `implicit`；SEARCH ALL 不读之前的值（HRLHLHPDFC01）。SET 给每次调用的索引的值不延续到下一次 CALL；
  - 含有表的组项会读该表 DEPENDING ON 的项，带 `implicit`：它决定组项的长度（HRLHLHPDF40F）。组项被赋值且该项就在其中时不读，只用表的一个元素时也不读；
  - WRITE FROM 和 REWRITE FROM 读 FROM 项，写记录；
  - READ 和 RETURN 写文件的每个 01 记录，它们共用存储（HRLHLHPDFB02）；
  - 有 Micro Focus 的 FDCLEAR 时（DIALECT"ENTCOBOL" 也会设置它），WRITE 读完记录后还写文件的每个 01 记录，所以之前移入的内容不到达后面的读（HRCDRHCDIR35）；SAME RECORD AREA 的文件除外。只有 SAME AREA 时，该页面没有说明，所以 WRITE 只是可能清除：两个值都到达后面的读。WRITE 失败后程序继续执行时也是如此，因为失败的 WRITE 不改变记录区（HRLHLHPDFC0E）：语句有 INVALID KEY，文件有 FILE STATUS，或者有处理错误的 USE 过程；
  - Micro Focus 指针解引用（`P1::X`、`X AT P1`、`DATA AT P1`）中的指针是 `read`，写它所指的存储时也是（la9sNSuv1cVrJ577_SFSKA）；
  - `length`：只用到项的长度，如 `LENGTH OF X` 和 `FUNCTION LENGTH(X)`（HRLHLHPDF70O）；带 DYNAMIC LENGTH 的项在此为 `read`；`any`：用到它的地址，或文件的子句点名了它，而不知道该语句是否读或写它；
  - 隐含的使用（FILE STATUS、SQLCODE 与 SQLCA、CRT STATUS、文件的记录和键、屏幕的各项）带 `implicit: true`；
  - 一个语句以两种方式使用同一项时，每种一条边：`USES[read]` 和 `USES[write]`；用同一个名字既读又写一个表的语句，如 `MOVE T1(I) TO T1(J)`，只有一条 `update`；
  - 要找出谁读写某一项，需查看该项以及它上面各组项的 `USES` 边（沿 `HAS_PART` 向上）：组项的 MOVE 或 `VALUES (:GRP)` 只有一条边，指向组项本身。
- 文件各子句点名的项，是该文件各语句的隐含使用：

  | 子句 | `read` | `write` |
  | --- | --- | --- |
  | RECORD KEY | 无 KEY 的随机 READ（HRLHLHPDFB02）、WRITE（HRLHLHPDFC0E）、REWRITE（HRLHLHPDFB05）、随机 DELETE（HRLHLHPDF80B）、无 KEY 的 START（HRLHLHPDFC05） | |
  | ALTERNATE RECORD KEY | WRITE、REWRITE | |
  | RELATIVE KEY | 随机的 READ、WRITE、REWRITE、DELETE，无 KEY 的 START | 顺序 READ、ACCESS SEQUENTIAL 的 WRITE |
  | RECORD VARYING DEPENDING ON（HRLHLHPDF40I） | WRITE、REWRITE、RELEASE | READ、RETURN |
  | LINAGE（HRLHLHPDF40E） | WRITE、OPEN OUTPUT | |

  - 随机指 ACCESS RANDOM，或 ACCESS DYNAMIC 且没有 NEXT 或 PREVIOUS。
  - READ 或 START 有 KEY 时，读的是其中点名的项或分割键，其他键是 `any`。
  - 有 FIRST 或 LAST 而没有 KEY 的 START（ISO 2002 和 GnuCOBOL）不读键：键是 `any`。
  - WRITE FROM 和 REWRITE FROM 先填记录，所以之前的写不到达记录中的键。
  - 这里的 `write` 不终止之前的写，因为语句可能失败。
- `READS` 和 `WRITES` 从移动记录的语句指向 `FileDescription`，不带 `host`、`into` 和 `from`。GLOBAL 文件（HRLHLHPDF40A）属于描述它的程序。
  - `READS`：READ（HRLHLHPDFB02）和 RETURN（HRLHLHPDFB04）。
  - `WRITES`：WRITE（HRLHLHPDFC0E）、REWRITE（HRLHLHPDFB05）、DELETE（HRLHLHPDF80B）和 RELEASE。
  - SORT（HRLHLHPDFC04）和 MERGE：对 USING 文件是 `READS`，对 GIVING 文件是 `WRITES`。它们自己的文件（SD）有 USING 时得到 `WRITES`，有 GIVING 时得到 `READS`。
  - GENERATE 和 TERMINATE：对报表的文件是 `WRITES`。
  - OPEN、CLOSE、START、UNLOCK、INITIATE 和 DELETE FILE（HRLHLHPDF80C）不移动记录，两种边都没有。
- 写到达读：写某个项的语句，在控制流的某条路径上可能是读它的语句之前对它的最后一次写。它按存储而不是按名字算：写一个组项能到达读其中项的语句；写一个项能到达读 REDEFINES 它或与它重叠的项（含 66 级 RENAMES）的语句。它表示"可能"：至少一条路径上成立。
  - 路径就是 `FLOWS_TO` 的路径，含 PERFORM、其返回和 declarative。
  - PERFORM 在每轮之后也有动作：把 BY 的值加到它所变化的项上，并在 WITH TEST AFTER 时判断条件（HRLHLHPDFB01）。循环内的写到达这些读；循环之前的写只有在一轮之后仍保留时才到达。`USES` 和 `REACHES` 把它们记在 PERFORM 语句上；被变化的项既被读也被写。
  - 按字节计算：`T(1)` 和 `T(2)`、`X(1:4)` 和 `X(5:4)`、REDEFINES 中没有共同字节的两部分互不到达。下标或引用修饰中有变量时，可能是任何一个元素，或该项的任何一部分。项的位置不可知时（例如在带 DEPENDING ON 的表之后），与它共用存储的所有项都算。BY REFERENCE 传递的项按其表的全部元素计算。
  - 写只在它确定赋值的那些字节上终止前面的写：MOVE、INITIALIZE、SET，以及没有 ON SIZE ERROR 的算术语句。对组项的写，到其中的字段被写为止能到达该字段；到每个字节都被写为止能到达该组项。下标或引用修饰中有变量的写不终止任何写。INITIALIZE 不改变 FILLER、带 REDEFINES 的项、索引数据项，以及有 REPLACING 时其他类别的项（HRLHLHPDF90B）；对指针它不终止前面的写。PERFORM VARYING 在第一次判断之前以 FROM 终止对其各项的写，并在每轮之后终止；有 AFTER 时，一轮之后只终止每轮都变化的那个项的写。`EXEC SQL` 语句也会终止它所隐式写入的项（SQLCODE 和 SQLCA）前面的写。READ INTO 和 ACCEPT 可能失败而不改变该项；STRING 和 UNSTRING 可能写不到全部；CALL 可能不写它。READ 或 RETURN 不成功之后，记录区的内容未定义（HRLHLHPDFB02），所以之前的内容仍是可能的来源。
  - PERFORM TIMES 的次数只在第一轮之前读一次：循环体中对它的写不到达它。
  - 任何路径都不到达的语句中的写，例如 STOP RUN 之后没有 PERFORM 点名的段落，不到达可能执行的语句。
- SCREEN SECTION 的屏幕不是 `DataItem`。点名它或其外层组的语句隐式地使用它的各项：
  - DISPLAY 读 FROM 和 USING 的项（HRLHLHPDF50C、HRLHLHPDF50W）；
  - ACCEPT 写 TO 和 USING 的项（HRLHLHPDF50T），也可能不改变它们。有指令 ACCEPTREFRESH 时先读 USING 的项（HRCDRHCDIR10）；
  - 两者都读其他子句的项，如 LINE 和 COLUMN。
- 从屏幕接收而没有 UPDATE 的 ACCEPT 写它的项；在 Micro Focus 程序中还有一条带 `implicit` 的 `read`：在输入任何内容之前，字段先显示项中的内容（HRLHLHPDF801；这是默认设置，见 Server Express 4.0 SP2 的 uiadcf）。有 UPDATE 时为 `update`。有指令 MS 时没有这条 `read`，因为字段从空格开始（HRLHLHDMSO01U909）；有 SECURE 或 NO-ECHO 时也没有，因为只显示空格（HRLHLHPDF50Q）。ADISCTRL 中不先显示字段的设置不被读取，所以那时也有这条 `read`。
- CRT STATUS 的项由从屏幕接收的 ACCEPT 写入（HRLHLHPDF205）。在 Micro Focus 程序中，它们是：接收屏幕的 ACCEPT，带位置、FROM CRT、WITH、MODE IS BLOCK 或异常短语的 ACCEPT，以及有 CONSOLE IS CRT 时其他格式 1 的 ACCEPT（HRLHLHPDF801）。`F1 AT P1`（P1 是指针）中的 AT 不是位置（la9sNSuv1cVrJ577_SFSKA）。
- 特殊寄存器 RETURN-CODE 是带 `special_register: true` 而没有位置的 `DataItem`，即最外层程序的 `data:PROG/RETURN-CODE`，条件是该程序或其中的程序点名了这个寄存器；对 Micro Focus 则是每个点名它的程序各有一个。没有点名的程序没有它。
  - CALL 隐式地写它，并终止之前的写：程序得到被调程序留在自己寄存器中的值（HRLHLHPDF804）。有 RETURNING 或 GIVING 时，在由该项返回值的方言中不写：Micro Focus、IBM、ILE、Fujitsu、Hitachi、2002 年起的标准；在 RM/COBOL 中写，因为 GIVING 只是多一个实参（Language Reference 12，pp. 21、283）；规则把 `by_value` 的 giving 设为按引用时也写。在用自己的规则的 GnuCOBOL、ACUCOBOL-GT、NonStop COBOL、1985 年的标准中不写。
  - CALL 带 ON EXCEPTION 或 ON OVERFLOW，或被调程序未知时，之前的值也是可能的来源。以 OMITTED 作为反馈代码调用 Language Environment 服务（`CALL "CEEDAYS" USING ... OMITTED`）之后也是如此（Enterprise COBOL 6.4 Programming Guide，p. 790）。
  - 在 IBM 的程序中，执行 EXEC SQL 之后 RETURN-CODE “might not be valid”（同一手册，p. 509）：该语句写它，之前的值也是可能的来源，`unknown` 中有 `return-code`。
  - Micro Focus 的逻辑例程（如 `CBL_AND`）不改变它（HRCLRHCALL0E），带第 2 位的调用约定也不改变它（HHMXCHMIXL19）。
  - 没有自带值的 GOBACK、EXIT PROGRAM 和 STOP RUN 隐式地读它。STOP RUN 在有 RETURNING 或 GIVING 的首部时也读它；在由该项返回值的方言中，GOBACK 和 EXIT PROGRAM 不读它。
  - 可能设置它的 CALL 在每个程序中都带 `sets_return_code: true`，没有点名该寄存器的程序也是如此。没有它的 CALL 不改变该寄存器。
  - `Program` 可能把该寄存器的值交给调用者或运行环境，而图中没有语句读它时，带 `hands_on_return_code: true`：它没有点名该寄存器却有这样的 CALL 或 EXEC SQL，或者它不经 GOBACK、EXIT PROGRAM 或 STOP RUN 就到达末尾。这样就能沿 `CALLS` 从设置值的程序追到读取它的程序。
  - 对 Micro Focus，内含程序有自己的寄存器 `data:PROG/INNER/RETURN-CODE`（HRLHLHCLANU020）：它留在那里的值通过 CALL 到达外层程序。
  - Micro Focus 没有页面说明一个类的各方法是否使用同一个寄存器。图把它当作类的寄存器；方法点名它或有这样的 CALL 时，该项的 `unknown` 中有 `register`。
- 其他特殊寄存器在被程序点名时也是这样的 `DataItem`。语句对它们的使用是隐含的：
  - SORT-RETURN：文件的 SORT 和 MERGE 写它，RELEASE 和 RETURN 读它；IBM 的 SORT 还读 SORT-CONTROL 等寄存器；
  - TALLY 由 EXAMINE 写；XML-CODE 和事件的寄存器由 XML PARSE 写；JSON-CODE 和 JSON-STATUS 由 JSON GENERATE 和 JSON PARSE 写；
  - LINAGE-COUNTER：每个有 LINAGE 的文件各有一个，OPEN 设置它，WRITE 读并设置它；
  - EIB 的字段：EIBRESP、EIBRESP2、EIBFN 和 EIBRCODE 由每条 CICS 命令写，其余由手册页点名它们的命令写。
  - PAGE-COUNTER 和 LINE-COUNTER：每个报表各有一个，INITIATE 设置它们，GENERATE 和 TERMINATE 读并设置它们；
  - 不知道由谁写的寄存器，如 DEBUG-ITEM，`unknown` 中有 `register`。WHEN-COMPILED、CURRENT-DATE 等是值，不是数据项。
- RECEIVE、SEND、ENABLE、DISABLE、PURGE 和 ACCEPT MESSAGE COUNT 隐含地读写 CD 的字段。有 FOR INITIAL 时，队列在第一条语句之前就有值：它们的 `unknown` 中有 `register`。
- GENERATE 和 TERMINATE 隐含地读 REPORT SECTION 的数据项（HRLHLHRWRI10、HRLHLHRWRI11、HRLHLHRWRI17）：
  - GENERATE：CONTROL 的各项，SUM 的加数（有 UPON 时只限该 DETAIL），以及各标题、页脚、控制脚和所点名的 DETAIL 中 SOURCE 的各项。对报表本身的 GENERATE 不输出 DETAIL；
  - TERMINATE：页标题和所有脚中 SOURCE 的各项。其中的控制项取最后一次 GENERATE 保存的值，因此不再读；
  - 求和计数器不是 `DataItem`，图中看不出它的值从哪里来、到哪里去。
- 对带参数的节的 PERFORM（Micro Focus）读实参并写形参，节执行后读节首部 RETURNING 的数据项。对应 BY REFERENCE 形参的实参是 `update`（GUID-5F718DAC、GUID-7241BE36、GUID-B798A606）。
- Pro\*COBOL（Programmer's Guide 10.2）：
  - 每条执行的语句隐含地读源程序中它之前的 CONTEXT USE 的上下文（12-6）；
  - 有 ORACA=YES 时，语句读 ORACA 的标志，写说明该语句的字段（8-17 至 8-21）；没有这个选项时，ORACA 没有这些使用；
  - 在 `SET DESCRIPTOR 'd' ... REF DATA = :A` 之后，使用 `'d'` 的 EXECUTE、OPEN 或 FETCH 读或写 A（10-6）。不带 REF 时，值经过描述符的传递不显示；
  - SQLDA 由 DESCRIBE 写，由 OPEN、EXECUTE 和 FETCH 读。它的地址所指的数据项不可知；
  - 带 INTO 的 SELECT、FETCH 和 RETURNING，目标是 LOB 定位符或 SQL-ROWID 时为 `update`：它们需要 ALLOCATE 放在那里的定位符（4-26、5-13、13-5、13-6）。目标是含定位符的组时，组为 `write`，其中每个定位符为隐式的 `update`。在 PL/SQL 块中，以及在带 INTO 的 GET DESCRIPTOR、EXECUTE 和 CALL 中，定位符为 `write`：没有哪一页说明是否用到它原来的值。
- Db2 或 OpenESQL 的 SQLDA，带不带冒号都一样：DESCRIBE 和 PREPARE INTO 填写它并保留 SQLN，为 `update`；OPEN、FETCH 和 EXECUTE（包括 INTO DESCRIPTOR）为 `read`（Db2 12 for z/OS SQL Reference SC27-8859-02，pp. 1979、1981、1985、2165）。后三者使用其地址所指的内容，图中没有：`unknown` 中有 `address`。
- 使用含 OCCURS DEPENDING ON 表的组项的语句，也隐式地读 DEPENDING ON 的项：它取的是“操作开始时”的出现次数（HRLHLHPDF40F）。对表本身的 SEARCH 和 SORT 也是如此。
  - 表所在位置的下标 ALL 也是如此，如 `FUNCTION SUM(T(ALL))`：它代表当时存在的各次出现（HRLHLHPDF791；Enterprise COBOL 6.4 Language Reference SC27-8713-03，p. 503）。Micro Focus 的 JSON GENERATE 和 JSON PARSE 中省略最后一个下标的表同样如此。
  - 记录中位于该表之后的项，如果出现次数会使它移动，也读 DEPENDING ON 的项：Micro Focus 使用 ODOSLIDE 时（HRLHLHPDF40F）、IBM（SC27-8713-03，p. 206）和 Hitachi COBOL2002（3021-3-605-60，p. 496），除只取长度外的每次使用都是如此。Cobaltite 的规则尚未登记某方言中该项是否移动时（Fujitsu、RM/COBOL、1985 年标准、不带 `-std` 的 GnuCOBOL），也有这条读，因为位置可能由该次数决定。元素中含有带 DEPENDING ON 的表时，外层表的元素也是如此。
  - **出现次数改变后，该项对应另一些字节，`REACHES` 从写到这些字节的语句指向它**，即使写时用的是另一个名字：TAIL 位于 T 之后、N 为 T 计数时，`MOVE "3" TO T(3). MOVE 2 TO N. DISPLAY TAIL.` 显示第一个 MOVE 写的内容。反过来，表也得到写给该项的内容。写 N 的语句没有指向该项的边：请查看到达 N 的写。可能有某些边在任何一次运行中都不出现：
    - 不跟踪 N 的值，只看该项可能在的位置；
    - 在一条改变 N 的语句内，只知道 MOVE、SET、INITIALIZE 和算术语句的接收项以及只取一次的发送项的先后；使用 CORRESPONDING 时和对其他操作数不知道；
    - 对 GLOBAL 和 EXTERNAL 的项不看语句的先后：文件中对 N 的每次改变都算在每次写和读上；
    - 记录中有 SYNCHRONIZED 的项、假定的项（假定规则或 UDT066，不只大小）、`USAGE BIT` 的项或布局未知时：SYNCHRONIZED 的项及其同组中后面的项没有最小位置，所以其后被移动项的 room 仍为 ANYWHERE，表之前的写仍能到达它；它之前的项和包含它的组保留计算出的最小位置，组的 room 只在组自身的布局为假定、位或未知时为 ANYWHERE。假定、`USAGE BIT` 或布局未知的项，其 room 为 ANYWHERE；表中的项取最外层表的 room，所以干净外表内的 `USAGE BIT` 表取外表的 room。REDEFINES 从被重定义的项的位置开始，若更长则延伸到后面的项，所以仍计算 room。
    - 多条路径汇合处（如 IF 之后或循环中），以及一条记录中有多个这样的次数时。
  - 该项在组内而组只接收值时不读：此时使用组的最大长度。
  - 该项在组外时，写该组只在最少出现次数以内终止前面的写：其余元素可能不在计数之内，保留原来的值。
  - 以 BY REFERENCE 传递的组不读：被调程序有自己的描述。
- SET ADDRESS OF（HRLHLHPDFC03）之后，连接节的项代表它所得地址的那个项：用其中一个名字的写到达用另一个名字的读，按它们共有的字节计算。
  - 地址经过指针也会跟随：`SET P TO ADDRESS OF X`、`SET ADDRESS OF LK TO P`。对指针不计语句的先后：它含有该文件给它的每个地址。UP BY 或 DOWN BY 之后，它在该记录中的某处。
  - 用一个名字的写不终止用另一个名字的写。
  - 地址不可知时（例如指针由调用者或被调程序设置），SET 语句的 `unknown` 中有 `address`；以 BY REFERENCE 传递某项的 ADDRESS OF 的 CALL 或 INVOKE，以及给它地址的 EXEC CICS（如 `ADDRESS CWA(ADDRESS OF LK)`、`GETMAIN SET(ADDRESS OF LK)`）也是如此。这样的命令终止之前 SET ADDRESS OF 给的地址，除非程序在出现条件后仍继续：RESP、RESP2、NOHANDLE、HANDLE CONDITION、IGNORE CONDITION。
- 程序一次调用留下的内容，在下一次调用时仍在（HRLHLHPDF804）：程序返回时仍保留的写，到达从程序开头和从各 ENTRY 语句开始的读。
  - LOCAL-STORAGE 除外。INITIAL 程序以及其中包含的程序也除外，但其 EXTERNAL 记录保留（HRLHLHPDF409）。
  - 由 SET ADDRESS OF 链接的连接节记录，只有指定 STICKY-LINKAGE（HRCDRHCDIR6S）时才在下一次调用中仍然链接：`"1"` 时限于不是所调用入口的参数的记录，`"2"` 时全部保留。
  - 程序留在参数里的内容在调用者传递的项中：CALL 语句有它，下一次 CALL 读它。
  - 源程序表明它会被再次调用时有这些边：它有 ENTRY 语句、RETURNING，或 CICS 的参数（DFHEIBLK、DFHCOMMAREA）以外的参数；或者同一文件的程序从多处、在循环中、或从一个会被再次调用的程序调用它。
  - 源程序没有表明这一点，而留下的内容会到达某个读时，`Program` 的 `unknown` 中有 `next-call`。
- 直接或通过同一文件的其他程序调用自身的程序，所有调用共用一个 WORKING-STORAGE：`REACHES` 像程序之间的 CALL 一样跟随这些 CALL。有 LOCAL-STORAGE（HRLHLHPDF306）或 RECURSIVE 的程序在运行期间可能再次被调用：如果它或它调用的同文件程序调用了文件之外的程序，或有 INVOKE，而且某个保留的项既被写也被读，`Program` 的 `unknown` 中就有 `next-call`。有 LOCAL-STORAGE 的方法也一样（HRLHLHOOXT07）。
- 类、类对象和对象的数据（HRLHLHOOXT04 至 HRLHLHOOXT06）在其方法的各次调用之间保留，而源程序不说明接下来调用哪个方法：一个方法返回时留下的内容到达该类每个方法的读。
  - 在 INVOKE、`OB::Method()`、`OB::Prop` 或 `NEW` 处，以及在调用文件之外的程序的 CALL 处存在的内容，也到达其他方法；在其之后，可能有其他方法写的内容。
  - 不区分同一个类的各个对象：对一个对象的数据的写，到达对另一个对象的数据的读。
  - 类之间不跟随：其他类的方法可以使用的记录，其 `DataItem` 的 `unknown` 中有 `external`。这包括继承的数据（DATA IS PROTECTED 或 RESTRICTED，以及 WITH DATA 带来的数据：HRLHLHOOXT02），以及带 PROPERTY、PUBLIC、PROTECTED 或 INTERNAL 的项。
  - INVOKE 把这样的项按引用传给该类中一个也用自己的名字使用它的方法时，其 `unknown` 中有 `alias`。
- 在同一源文件的程序之间，`REACHES` 对共用的存储跟随 CALL：带 GLOBAL 的项（HRLHLHPDF40A）、外部名相同的 EXTERNAL 记录（HRLHLHPDF409），以及带这些子句的文件的记录。
  - CALL 时存在的写到达被调程序的读；被调程序返回时（GOBACK、EXIT PROGRAM、过程部的结尾）存在的写到达 CALL 之后的读。一次 CALL 留下的值在下一次 CALL 时仍在；一个调用者写的值不会返回到另一个调用者。
  - 被调程序中必定执行的写终止更早的写。CALL 有 ON EXCEPTION 或 ON OVERFLOW，或者可能调用不在该文件中的程序时，更早的写仍然可能。
  - 集合属于读它的程序中的那个项；其中的写可以是该文件任何程序的语句。
  - 同一条 EXTERNAL 记录的两种描述按字节比较。
  - 文件之间不跟随：带 EXTERNAL 的项的记录，或带 EXTERNAL 的文件的记录，其 `DataItem` 的 `unknown` 中有 `external`，在方法中也是如此。其他文件的程序可以读写它。
  - CALL 把这样的项按引用传给一个也用自己的名字使用它（或调用这样的程序）的程序时，该 CALL 的 `unknown` 中有 `alias`：用其中一个名字做的读写，对另一个名字没有说明。
  - CALL 或 INVOKE 在两处按引用传递同一存储时也有 `alias`，如 `USING A A`、`INVOKE A AS C "m" USING A`，或一个组和其中的项（HRLHLHPDF804）：被调程序用一个参数写的内容，可能用另一个参数读到。被调程序只读它们时也给出。字面量表明互不重叠的部分（`T(1) T(2)`、`A(1:4) A(5:4)`）和 IBM MQ 的调用除外。方法之后括号中的实参（`OB::M(A A)`）与 INVOKE 的实参相同。
- 自格式 12 起，到达一次读的那些写经过一个 `Definitions` 顶点，即它们的集合：`写 -DEFINES_INTO-> Definitions -REACHES-> 读`。同一项被同样的写到达的各次读共享这个顶点，所以图里每个集合只存一次，而不是每对写和读一条边。
  - 一次写对某个项到达一次读，当且仅当它有 `DEFINES_INTO` 指向一个 `item` 为该项、且有 `REACHES` 指向该读的 `Definitions` 顶点。没有丢失信息：把两条边连起来，就得到格式 11 的 `REACHES` 边，只有后来的格式更正过的三元组不同（在每个测试项目、NIST 的 NC 程序和[压缩与速度](speed.md#压缩与速度)里的生成程序上测试过）。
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
  - 一个文件的各 01 记录共用存储（HRLHLHPDFB02），SAME RECORD AREA 中各文件的记录也是（HRLHLHPDF20A）：每个记录有一条边指向其中第一个。没有 RECORD 的 SAME AREA 对 Micro Focus 和 RM/COBOL 相同，对 IBM 只在 ORGANIZATION INDEXED 或 RELATIVE 的文件之间相同，对其他方言不产生边。
- 66 级项的 ID 带它的记录名 `data:P/REC.ALIAS`，与 COBOL 的限定方式一致；它由程序定义（DEFINES），不是记录的组成部分。
- 项在记录里的位置，与 `cobaltite layout` 显示的相同，来自同一个分析：
  - `offset`：从所在 01 或 77 级项开头算起的字节数；表里的项为第一次出现的位置；
  - `length`：一次出现所占的字节数（`occurs` 给出最多出现几次）；
  - 两者都按设置中的大小计算指针：对 Micro Focus，有 `platform = "unix"` 或 `P64` 时为 8 字节，有 `platform = "windows"` 或 `NOP64` 时为 4 字节。没有平台时大小未知，`unknown` 会说明（[设置方法](../../using/directives.md#指针和-return-code-的大小)）；
  - `offset_varies: true`：前面有 OCCURS DEPENDING ON 使该项位置变化（`layout` 的 `~`）；此时偏移按最多出现次数计算；
  - `assumed: ["layout"]`：取决于只是假定的规则，或含有多字节字符的货币字符串的长度（[UDT066](../../unspecified-behaviour.md#已登记的点)）（`layout` 的 `!`）；
  - 算不出时（`layout` 的 `?`，例如记录里有缺失的 copybook），两者都不写，`unknown` 里有 `layout`（[未知](#未知)）。
  - `unbounded: true`：因 OCCURS UNBOUNDED 而没有最大值。用于表本身（有 `occurs_depending`，没有 `occurs`）、含有它的组（没有 `length`）和它后面的项（没有 `offset`）；
  - 版本的存储规则未知时，以上都不写，`unknown` 里有 `storage-rules`（[存储规则未知](#存储规则未知)）。
  一个项与它 REDEFINES 的项偏移相同。

## 程序之间

程序之间的边取决于不止一个程序，所以不放在任一程序的单元里，而在 links 单元里。该单元每次运行都根据每个程序的接口摘要重新计算（见[单元](units.md#单元键与清单)）。

- **CALL：**
  - `CALLS` 从 CALL 语句指向被调程序，带 `static`（字面量目标为 true）和 `via`（`call`、`link`、`xctl`、`start`）；
  - `PASSES` 从每个实参指向被调程序或 ENTRY 的 USING 里同一位置的形参，带 `order`（从 1）、`passing`（`reference`、`content`、`value`、`commarea`）和 `statement`（CALL 的 ID）；
  - `PASSES` 还把 CALL 的 RETURNING 或 GIVING 之后的项与被调程序头部的相应项连接，`order` 为 0，`passing` 为 `returning`。返回什么由源程序的方言决定；头部的项是否 `returning` 由设置的规则决定：源程序是 Micro Focus 而以另一种方言的规则代替时，`result_of_call` 为 Storage 但没有 `returning`，所以没有 `PASSES`，而有 `parameter`（RIF-107）：

    | 方言 | `PASSES` | 头部没有这样的项时 |
    | --- | --- | --- |
    | Micro Focus | 有 `returning`（Micro Focus 的规则）时双向；以另一种方言的规则代替时没有 `returning`：没有 `PASSES`，有 `parameter`（RIF-107）。两者是同一存储（HRLHLHDPF602） | 没有，也不说明：该项得到程序的 RETURN-CODE，或 GOBACK GIVING 指定的值（HRLHLHPDF804） |
    | RM/COBOL | 双向：它只是多一个实参（Language Reference 12，第 283 页） | 没有，也不说明：该短语被忽略（第 190 页） |
    | IBM、ILE COBOL、Fujitsu、Hitachi、2002 年起的标准 | 只从程序指向 CALL，带 `back: true`（Enterprise COBOL 6.4 Language Reference SC27-8713-03，第 323 页） | 没有，CALL 的 `unknown` 中有 `parameter` |
    | GnuCOBOL、ACUCOBOL-GT、NonStop COBOL、1985 年的标准 | 没有，并有 `parameter`：没有资料说明返回什么 | 相同 |

    - 源程序是 Micro Focus、规则是另一种方言且 `syntax = "MF"` 时没有这种边，并有 `parameter`，因为这时没有 `returning`；以下情况也没有这种边，并有 `parameter`：两个程序的方言做法不同；Micro Focus 的调用约定不同，或约定为 1024 而只有一方有 RETURNING；带 RETURNING 的 ENTRY。
    - 被调程序工作存储节或文件节中第 01 或 77 层的形参是一份副本：`PASSES` 只从实参单向指向它，没有 `back`，也没有 `parameter`。在首部 RETURNING 或 GIVING 之后的项，或不是第 01 或 77 层的形参，不是其连接节记录的，没有 `PASSES`，CALL 的 `unknown` 中有 `parameter`。
    - 首部是缺失的 COPY 时没有 `PASSES`；CALL 带 RETURNING 或 GIVING 之后的项或数据项实参时，`unknown` 中有 `parameter`；两者都没有，或只有字面量时，什么都不写。
    - GOBACK 没有对头部该项的 `USES`：边从该项开始。INVOKE 尚没有这种 `PASSES`，因为方法没有与其 INVOKE 连接。
  - BY REFERENCE 的实参和 COMMAREA 是双向传递的：返回边带 `back: true`；
  - WORKING-STORAGE 或 FILE SECTION 中的参数是一份副本（Micro Focus），所以即使是 BY REFERENCE，也没有带 `back: true` 的边；
  - 一个语句在多条 CALLS 边里，或一对项在多条 PASSES 边里时，ID 里用方括号带上区分：`PASSES[<语句 ID>#<order>]`；程序把自己的参数传给自己时，返回边在序号后带 `<`：`PASSES[<语句 ID>#<order><]`；
  - 名字指哪个程序按名字的作用域决定，与 `cobaltite run` 相同（HRLHLHCLANU008、HRLHLHPDF804；Enterprise COBOL 6.4 Language Reference, pp. 86, 87）：先是调用方所含的程序，再由内向外是外围各程序所含的程序，最后是独立的程序和 ENTRY 名；对于 Micro Focus，只有没有程序叫该名字时才算 ENTRY，与 `cobaltite run` 相同：手册允许 CALL 使用这两种名字（HRLHLHPDF804），但没有说明先后。Micro Focus 使用 `CASE`（HRCDRHCDIR1R）时，独立的程序或 ENTRY 只有大小写与 CALL 相同才会连接，与 `cobaltite run` 相同；id 仍用大写。不带引号的 `PROGRAM-ID` 保持原样（HRCDRHCDIR1R）；`UCA082` 的任何级别都不改变 `CALL`，`UCA082` 只用于同时使用 `NOCASE` 和 `FOLD-CALL-NAME"LOWER"` 时 `SET ... TO ENTRY` 或 `ADDRESS OF PROGRAM` 中带大写字母的名字。Micro Focus 与其他方言之间，每个名字按自己文件的规则。数据项里的名字与字面量一样计算大小写：Micro Focus 使用 `CASE` 时，独立的程序或 ENTRY 只有大小写相同才会连接，一个数据项中的 `"sub"` 和 `"SUB"` 各连接一次；只有一种写法找到多个程序时才带 `ambiguous`。外围程序所含的程序只有带 COMMON、或就是调用方自身时才算；对于 Micro Focus，嵌套程序自身及其内部的程序只有在它是递归程序时才能找到它；GnuCOBOL 总能找到（cobc 3.2）；Enterprise COBOL 不允许嵌套程序递归（p. 102）。因此，别的文件里的嵌套程序不会从其容器之外被调用，也不会与同名的独立程序一起成为 `ambiguous`。CICS 的 LINK 和 XCTL 只到独立的程序；
  - 所有单元里都没有的、或调用方不能引用其名字的被调程序，是一个 `found: false` 的 `Program`；CALLS 边不输出，该语句带 `unknown`：`not-found`；
  - 同一作用域中不止一个程序以该名字进入时（项目的几个文件里 PROGRAM-ID 相同的程序，见 [程序的名字](#程序的名字)，或几个程序的同一 ENTRY 名，或 Micro Focus 以外的一个程序和一个 ENTRY），到每一个都有 CALLS 边，带 `ambiguous: true`，并有到各自 USING 的 PASSES：运行单元载入哪一个取决于构建和载入方式，源代码里看不出。对 Micro Focus，几个文件里都有的 PROGRAM-ID 的 CALL 只到文件名就是该名字的程序，与 `cobaltite run` 相同（[程序的副本](../../using/program-names.md#a-copy-of-a-program)）。
- **文件：**
  - 每个 `FileDescription` 按外部名 `ASSIGNED_TO` 一个 `File`；
  - ASSIGN 同一名字的两个程序共享这个 `File` 顶点；
  - 文件名就是 `cobaltite run` 打开文件时所用的名字，不考虑环境对名字的映射：
    - 字面量，照原写法；Micro Focus 忽略名字前的 PRINTER；
    - Micro Focus 的一个 ASSIGN 有多个名字时，取第一个；
    - 外部名：词中最后一个连字符之后的部分，转为大写。EXTERNAL 之后的词、Micro Focus 指定 ASSIGN"EXTERNAL" 时的所有词，以及 IBM 的词都是如此：`UT-S-MASTER` 为 `file:MASTER`；
    - Micro Focus 未指定 ASSIGN"EXTERNAL" 时，SELECT 自己的文件名，照原写法。
    - 只在 ASSIGN 中出现的单词，照原样：Micro Focus 2.3 Update 1、2.3 Update 2 和 6.0，以及项目的 `[unspecified]` 接受 `UFI027` 的其他版本（[execution.md](../../dialects/compatibility/execution.md)）；否则为 unknown；
  - 名字在数据项中（值要到运行时才知道；GnuCOBOL 以及未指定 ASSIGN"EXTERNAL" 的 Micro Focus 把未声明的词也作为数据项）、PRINTER 之后没有名字、其他方言的一个 ASSIGN 有多个名字时，记为[未知](#未知)。
  - SORT 工作文件的 SD 既没有 ASSIGNED_TO，也没有 `unknown`。
- **SQL：**
  - `READS` 和 `WRITES` 从 EXEC SQL 语句指向表，语句写出列名时也指向列；
  - PREPARE 或 EXECUTE IMMEDIATE 中的字面量 SQL 字符串按 EXEC SQL 语句的 SQL 读取：该语句到它的表和列有 `READS` 和 `WRITES`，不标为[未知](#未知)；宿主变量或表达式中的文本仍是 `sql-dynamic`；
  - 选择列表为 `*` 时，读的是表而不是列；
  - 宿主变量列在 `host` 里，同时也用 `USES` 连接（输入为 `read`，输出为 `write`）；`into` 列出被写的（INTO、VALUES、SET），`from` 列出被读的；
  - 未限定的列属于其所在查询或语句能看到的唯一一个表；能看到多个表时不连 Column 边（语句带 `unknown`：`sql-name`），Table 边照常；
  - INSERT 列清单中的列，以及 UPDATE、MERGE 设置或插入的列，属于被修改的表，没有限定也一样：`INSERT INTO T1 (A) SELECT B FROM T2` 写 `T1.A`，读 `T2.B`；
  - `INSERT ALL` 和 `INSERT FIRST` 的每个 INTO 写它的表和列出的列；其 VALUES 和 WHEN 中的名字是查询的列，在查询处记为读取；
  - PL/SQL 块中用记录的 `INSERT ... VALUES` 和 `UPDATE ... SET ROW` 写它们的表，不写出列；
  - UPDATE 和 DELETE 的 FROM 或 USING 中的表是读取。语句用那里的别名指要修改的表时，如 `UPDATE E SET A = 1 FROM T1 AS E`，边属于表 `T1`，不属于 `E`；
  - Db2 的 `FINAL TABLE` 和 `OLD TABLE`（SQL Reference SC27-8859-02，第 1055 页）：其中的语句写它的表，外层查询读该表及其列；
  - 限定名按最近一层查询或语句给表起的名字解释，MERGE 的 USING 也一样；FROM、WITH 或 USING 中的查询在选择列表里命名的列没有边，其查询里的列有边。经 `*` 得到的列属于那里的表，如 `SELECT S.A FROM (SELECT * FROM T1) S` 中的 `T1.A`；`*` 涉及多个表或在 UNION 中时没有边，带 `sql-name`；
  - SQL Server 的表提示（如 `WITH (NOLOCK)`）不影响结果；
  - 同一语句既读又写的列（如 `SET A = A + 1`）两种边都有；
  - 不是列的名字没有边：
    - Oracle 的无括号函数（`SYSTIMESTAMP`、`LOCALTIMESTAMP`、`DBTIMEZONE` 等）和伪列（`ORA_ROWSCN` 等），以及 SQL Server 的 `DATEADD(DAY, 1, D)` 之类函数的日期部分；
    - `UID`、没有 CONNECT BY 的查询中的 `LEVEL`、`ASC` 和 `DESC`，它们是 Oracle 的词，但在 SQL Server 或 Db2 中可能是列：没有边，带 `sql-name`；
    - 保留字（如 `NULL` 和 `DEFAULT`），以及 `XMLELEMENT` 中的元素名；
    - 没有读懂的文本之前的词，如 `TRIM(LEADING '0' FROM A)` 的 `LEADING`、`INTERVAL 1 DAY` 的 `INTERVAL`，以及 `CONVERT(DATETIME, A)` 中的类型（Oracle 的 CONVERT 在该处没有类型）：没有边，带 `sql-name`；
    - 查询给自己的列起的名字，在 ORDER BY 中和在该查询之外；
    - PL/SQL 块的变量、参数和记录。条件或 SET 中未限定的变量名也可能是列，而 PL/SQL 会优先取列：没有边，带 `sql-name`。在 INSERT 的 VALUES 中则不是列；
    - `CURRENT_USER`、`SESSION_USER`、`CURRENT_TIME` 等，在 SQL Server 或 PostgreSQL 中是函数，在 Oracle 中可能是列：没有边，带 `sql-name`。
- **CICS：**
  - 带 COMMAREA 的 LINK 和 XCTL 是 `CALLS`（看 `via`），并有从 COMMAREA 项指向被调程序 DFHCOMMAREA 的 `PASSES`，双向（`back: true`）；
  - PUT、DELETE 和 MOVE 的目标是对 `Container` 的 `WRITES`，GET 和 MOVE 的来源是 `READS`（`channel/name` 取自字面量）；
  - RETURN TRANSID 和 START 是对 `Transaction` 的 `STARTS`；
  - 项目的 `[cics.transactions]` 表写了事务对应的程序时，用 `RUNS` 把事务连到该程序（在 links 单元里；表里写了但不在任何单元的程序是 `found: false` 的 `Program`；几个文件里都有的 PROGRAM-ID 到每一个都有 `RUNS`，带 `ambiguous: true`）。

### IBM MQ

MQI 的 CALL 按 MQI 调用显示：它的语句带 `mqi`，并 `CALLS` 一个 kind 为 `mq` 的 `Routine`，而不是缺失的程序。调用的页面给出参数时，每个实参按参数的方向使用。

- COBOL 程序用普通的 `CALL 'MQxxx'` 和 IBM MQ 的 copybook（CMQV 等）调用 IBM MQ，没有预编译器（IBM MQ 9.4 q023750_、q023730_）。调用按字面量名字识别，或按数据项只能取的那一个名字识别。
- 已知的调用是读过 IBM MQ 9.4.x 中其自身页面的 25 个（“Function calls” q101640_ 的子页面），全部列在下表中。其他名字是程序调用。
- MQCB_FUNCTION（q101730_）不是调用：“No entry point called MQCB_FUNCTION is provided by the queue manager”；该页面只描述传给 MQCB 所指定回调的参数。`CALL 'MQCB_FUNCTION'` 是对同名程序的调用，项目里没有时为 `found: false`。读自 IBM MQ 9.4 Developing Applications Reference 第 622-623 页（[evidence](../../evidence/cics-mq.md#ibm-mq-calls)）。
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
  | MQCTL | 9.4 q101790_ | Hconn、Operation、ControlOpts（input） |
  | MQDISC | 9.4 q101800_ | Hconn（input/output） |
  | MQDLTMH | 9.4 q101810_ | Hconn（input）、Hmsg（input/output）、DltMsgHOpts（input） |
  | MQDLTMP | 9.4 q101820_ | Hconn、Hmsg、DltPropOpts、Name（input） |
  | MQGET | 9.4 q101830_ | Hconn、Hobj（input）、MsgDesc、GetMsgOpts（input/output）、BufferLength（input）、Buffer、DataLength（output） |
  | MQINQ | 9.4 q101840_ | Hconn、Hobj、SelectorCount、Selectors、IntAttrCount（input）、IntAttrs（output）、CharAttrLength（input）、CharAttrs（output） |
  | MQINQMP | 9.4 q101850_ | Hconn、Hmsg（input）、InqPropOpts、Name（input/output）、PropDesc（output）、Type（input/output）、ValueLength（input）、Value、DataLength（output） |
  | MQMHBUF | 9.4 q101860_ | Hconn、Hmsg、MsgHBufOpts、Name（input）、MsgDesc（input/output）、BufferLength（input）、Buffer、DataLength（output） |
  | MQOPEN | 9.4 q101870_ | Hconn（input）、ObjDesc（input/output）、Options（input）、Hobj（output） |
  | MQPUT | 9.4 q101880_ | Hconn、Hobj（input）、MsgDesc、PutMsgOpts（input/output）、BufferLength、Buffer（input） |
  | MQPUT1 | 9.4 q101890_ | Hconn（input）、ObjDesc、MsgDesc、PutMsgOpts（input/output）、BufferLength、Buffer（input） |
  | MQSET | 9.4 q101900_ | Hconn、Hobj、SelectorCount、Selectors、IntAttrCount、IntAttrs、CharAttrLength、CharAttrs（input） |
  | MQSETMP | 9.4 q101910_ | Hconn、Hmsg、SetPropOpts、Name（input）、PropDesc（input/output）、Type、ValueLength、Value（input） |
  | MQSTAT | 9.4 q101920_ | Hconn、Type（input）、Stat（input/output） |
  | MQSUB | 9.4 q101930_ | Hconn（input）、SubDesc、Hobj（input/output）、Hsub（output） |
  | MQSUBRQ | 9.4 q101940_ | Hconn、Hsub、Action（input）、SubRqOpts（input/output） |

- 对每个调用，按引用传递的实参的 `USES` 边的 `access` 取自方向（input 为 `read`，output 为 `write`，input/output 为 `update`），并带 `mq_parameters`（参数名）。`REACHES` 也照此：MQOPEN 可能设置的句柄到达读它的 MQCLOSE；之前调用的 CompCode 不到达 MQCLOSE，因为 MQCLOSE 只写它。调用仍可能失败而保留输出原样，所以它不结束之前的写。
- 实参比参数多或少，或有 OMITTED 时，语句带 `unknown: ["mq-arguments"]`，实参保持 `update`。
- 队列名是数据：作为对象描述符（MQOD）传递的项里有队列名，`REACHES` 显示给它赋值的 MOVE。作为 ObjDesc 传递的实参（MQOPEN、MQPUT1）整体使用（input/output），其中落在 MQOD 某一个字段内的每个项按该字段使用：`access` 取自字段的方向，`mq_parameters` 为 `ObjDesc.<字段>`。
  - 字段是 MQOD 版本 4 的全部字段，偏移按 COBOL 声明（q098100_）逐个相接（没有 SYNCHRONIZED，所以没有填充字节）：ObjectName 是第 12-59 字节。
  - 从 ObjectRecPtr 起，偏移取决于 POINTER 的大小。页面没有给出唯一的大小（MQOD_CURRENT_LENGTH “value differs by platform or version”；32 位应用中指针为 4 字节，64 位中为 8 字节）。副本把这些字段声明为 POINTER，所以它们和程序的 POINTER 一样长：方言 IBM 中为 4；Micro Focus 有 P64 或 `platform = "unix"` 时为 8，否则为 4，没有平台时也是 4。MQCHARV（ObjectString、SelectionString、ResObjectString）是一个 POINTER 加 16 字节（q094690_）。
  - 存储规则没有给出 POINTER 的大小时（内置规则都给出；只有自己的规则文件没有 `storage.address` 时才会如此），含 POINTER 的组没有长度。这时该结构的字段都不加以区分，POINTER 之前的也不例外；只有实参整体的边。没有 POINTER 的结构（如 MQDMHO）仍然拆分。
  - 在存储规则未知的版本（如 MF:VC-3.0，见[存储规则未知](#存储规则未知)），字段按该方言的内置规则区分，即 POINTER 为 4 字节，尽管各项没有 `offset`。
  - 程序可以把指针字段声明为字节串（MQCHARV，q094690_，p. 238：`COPY CMQCHRVV REPLACING POINTER BY ==BINARY PIC S9(9)==`）。从第一个 POINTER 起，只有当实参中有一项恰好位于每个指针（或每个完整的 MQCHARV）应在的位置时，才区分字段。字节串长度不同时（例如 P64 下的这 4 字节），从第一个指针起的字段都不区分。
  - 方向取自 “Field details for MQOD”（q098105_）：KnownDestCount、UnknownDestCount、InvalidDestCount、ResolvedQName、ResolvedQMgrName、ResObjectString 和 ResolvedType 为 output，其余为 input。其中三个字段，页面既没有称为 input 也没有称为 output，方向由措辞推断（pp. 451-452）：SelectionString（“If SelectionString is provided”）、ResObjectString（“will not be returned, but the length will be returned”）和 ResolvedType（“the type of the resolved (base) object being opened”）。
  - 作为 output 的 MQCHARV（ResObjectString；MQSTS 的 ObjectString 和 SubName）把字符串返回到调用者在 MQCHARV 中描述的缓冲区（q094690_，p. 240）。它的成员各有自己的 `access`：VSPtr、VSOffset 和 VSBufSize（“must be initialised with the length of the buffer provided”）为 `read`，VSLength 为 `write`，VSCCSID 为 `update`（页面没有说明调用是读取调用者的值还是返回自己的值），整个 MQCHARV 为 `update`。所以 `MOVE 100 TO MQOD-RESOBJECTSTRING-VSBUFSIZE` 到达 MQOPEN。
  - ObjectName 和 ObjectQMgrName 在 MQOPEN 上 “when ObjectName is the name of a model queue” 时为 input/output。源程序看不出这一点，所以在 MQOPEN 上为 `update`，在 MQPUT1 上为 `read`。
  - `mq_version`：字段表写着 “The remaining fields are ignored if Version is less than” 2（从 RecsPresent 起）、3（从 AlternateSecurityId 起）和 4（从 ObjectString 起）。这类字段的边带 `mq_version`，即调用使用它的最小 Version；版本 1 的 MQOD 到第 168 字节为止。Version 字段的值是数据，图不跟踪它，所以边照样存在，并说明何时成立；版本 1 的字段没有 `mq_version`。
  - `implicit: true`：CALL 写出的是实参，而不是其中的项，与其他隐含的使用相同。实参本身的边不是隐含的。
  - `REACHES` 跟随调用读取的字段：给 ObjectName 赋值的 MOVE 以 ObjectName 到达 MQOPEN。调用的写仍是整个实参的写。
  - 不区分的：跨两个字段的项，例如包含全部字段的组。
- 七个调用的选项结构用同样的方法拆分，依据其 COBOL 声明和字段说明（IBM MQ 9.4 Developing Applications Reference）：

  | 参数（调用） | 结构，页面 | 区分的字段 | 不区分的字段及原因 |
  |---|---|---|---|
  | ControlOpts（MQCTL） | MQCTLO q095800_，pp. 291-294 | StrucId、Version、Options（input） | Reserved（“The value must be zero”）、ConnectionArea（“an input and output field to the callback function”，不是对 MQCTL 的方向） |
  | DltMsgHOpts（MQDLTMH） | MQDMHO q096320_，pp. 310-312 | StrucId、Version、Options（input） | 无 |
  | DltPropOpts（MQDLTMP） | MQDMPO q096430_，pp. 312-315 | StrucId、Version、Options（input） | 无 |
  | InqPropOpts（MQINQMP） | MQIMPO q097210_，pp. 367-376 | StrucId、Version、Options、RequestedEncoding、RequestedCCSID（input；后两个依据 Options 所说的 “input value”，p. 371）、ReturnedEncoding、ReturnedCCSID（output） | 从 Reserved1 起，因为 COBOL 声明（p. 368）没有给 Reserved1 写 PICTURE，ReturnedName 只有 MQCHARV 五个字段中的三个，TypeString（MQCHAR8）写成 PIC S9(9) BINARY |
  | SetPropOpts（MQSETMP） | MQSMPO q100270_，pp. 555-559 | StrucId、Version、Options、ValueEncoding、ValueCCSID（input） | 无 |
  | Stat（MQSTAT） | MQSTS q100520_，pp. 562-571 | StrucId、Version（input），其余（output）；ObjectString、SubName（MQCHARV）、OpenOptions、SubOptions 带 `mq_version` 2 | 无 |
  | SubRqOpts（MQSUBRQ） | MQSRO q100400_，pp. 559-561 | StrucId、Version、Options（input；Options 由 “One of the following options must be specified” 推断）、NumPubs（output） | 无 |

  - 传给调用的其他结构（MQMD、MQPMO、MQGMO、MQCNO、MQSD、MQBO、MQCBD、MQPD 等）不拆分：它们的字段不在这些表中。
- 项目里与调用同名的程序是 `CALLS` 的目标，与其他例程相同。改变的只有 `CALLS`：每个单元在不看项目其余部分的情况下分析，所以语句仍带 `mqi`，`USES` 和 `REACHES` 仍按 MQI 的方向。

## 存储规则未知

方言在该版本的存储规则未知时，图不写偏移、长度和组的大小，每个程序说明原因。`cobaltite layout` 和 `run` 拒绝这样的版本，语言服务器的悬停在那里也不显示偏移。

- 哪些版本：`releases/*.toml` 中没有 `checked` 的版本，即其页面没有读过，例如 `dialect = "MF:VC-3.0"`。一个版本的规则不能直接沿用：Micro Focus 到 2.2 Update 1 为止，没有 `INTLEVEL"4"` 时 COMP-X 最多 8 字节，之后为 16 字节（HRLHLHCLANU943）。`cobaltite.toml` 里的 `rules` 或另一种方言给出存储规则（[dialect-versions.md](../../dialects/dialect-versions.md)）。
- `Program`：`storage_unknown`，原因的文本，如 "The storage rules of ... are not known ... known to hold only at MF:VC-2.1, MF:VC-2.2, ..."。规则已知时不写。
- `DataItem`：没有 `offset`、`length`、`offset_varies` 和 `assumed`，代之以 `unknown: ["storage-rules"]`。名字、层号、picture、usage、OCCURS、REDEFINES 和各条边保留。
- 方法 ID：组参数写作 `G?` 而不是 `G<字节数>`：MF:VC-3.0 下是 `show(G?)`，MF:VC-11.0 下是 `show(G5)`。
- 只在组的大小上不同的重载这时签名相同，源里的第二个是 `show(G?)~2`（[程序的名字](#程序的名字)）。它们的 ID 于是取决于方法的顺序：移动其中一个会使两者互换。以这些 ID 为键的索引工具不应在重排之后把这样的 ID 当作同一个方法。
- 一旦规则已知（通过 `rules`，或所用的 Cobaltite 已知该版本的规则：Micro Focus 2.1 到 2.3 Update 2 和 8.0 到 12.0），`show(G?)` 就成为 `show(G5)`，该方法内所有内容的 ID 也随之改变。底层的格式相同时，`analyze --base` 把该单元列入 `changed` 并整体删除；格式较旧的底层会被拒绝，需要重新生成整个图（[units.md](units.md)）。两种情况下图中都不会留下旧内容。您在图之外按这种 ID 保存的数据需要重新生成。

## 其他类的数据

[MF] 用 `WITH DATA` 继承或扩展的类也有另一个类的数据项，如同 Checker 插入它们（HRLHLHOOXT02；Server Express 2.0 的 "OO Programming with Object COBOL" 11.3.2.1）。另一个类在项目的程序中查找（[oo-micro-focus.md](../../dialects/compatibility/oo-micro-focus.md#with-data)）。

- 每个这样的项是该类的 `DataItem`（`data:SAVINGS/...`），`unit` 是该类的单元；`file` 和 `line` 在另一个类的源程序中。方法对它的读写与其他项一样有边。
- 数据未知时，清单中该单元的 `warnings` 有 `check.objects.inherited-data`，与 `check --json` 相同：这些数据的名字这时没有边。

## 未知

分析不知道的地方明确标出，不猜。

- 目标或对象未知的顶点带 `unknown`，即原因列表；在 `Statement` 上，只有 `assign` 例外，它在 `FileDescription` 上：
  - `call-target`：CALL 一个数据项，或 CALL 一个名称未知的字面量：`c""`、不是 ASCII 的十六进制数字（`X"E2E4C2"`），以及使用 CHARSET"EBCDIC" 时的 `X"535542"`；
  - `assign`：ASSIGN 到数据项，或以其他不能得知文件名的方式指定（见[程序之间](#程序之间)）；
  - `sql-dynamic`：PREPARE 或 EXECUTE IMMEDIATE 的文本是宿主变量或表达式（字面量字符串按静态 SQL 分析）；
  - `sql-text`：SQL 语句（或 PREPARE、EXECUTE IMMEDIATE 的字面量字符串）有一部分或全部没有被语法读懂，其中的表或列可能缺失；其余部分的边照常；
  - `sql-name`：从文本看不出某列属于哪个表，或修改的是哪个表；其他名字的边照常；
  - `cics-dynamic`：PROGRAM、CHANNEL、CONTAINER 或 TRANSID 的名字是数据项；
  - `abend`：HANDLE ABEND LABEL。任何语句处的程序检查都会到该标签，而只有 CICS 命令有到它的边；
  - `abend-program`：HANDLE ABEND PROGRAM。任务在任何语句处异常终止时，控制交给该程序；没有到它的边。HANDLE ABEND RESET 也有它，条件是控制能从程序开头到达该语句，而途中没有带 LABEL 或 PROGRAM 的 HANDLE ABEND，或者程序中任何地方有 PUSH HANDLE 或 POP HANDLE：在另一程序的 HANDLE ABEND PROGRAM 指定的程序中，下一次异常终止会再次进入本程序，COMMAREA 保持它离开时的内容（SC34-7401-00，p. 372）；
  - `handle-label`：HANDLE 点名了程序中没有的段落或节，例如缺少它的 COPY 库：没有到那里的边；
  - `handle-condition`：HANDLE 或 IGNORE CONDITION 点名了手册中任何命令都没有的条件。其后每个不带 RESP 或 NOHANDLE 的命令都有到其标签的边；
  - `option`：Micro Focus 的 FDCLEAR 被拒绝，例如 `"2"`、`"3"`，或写在 SELECT 语句之间：WRITE（`"2"` 时还有 OPEN）可能清除记录区。两个值都到达后面的读；
  - `pointer`：Micro Focus 的指针解引用，所指的存储未知，例如无类型指针的 `DATA(1:4) AT P1`，或 TYPEDEF 在外层程序中。指针是 `read`；没有到所指内容的边；
  - `alter`：ALTER 了未知的过程；
  - `file`：输入输出语句、SORT、MERGE、GENERATE 或 TERMINATE 点名的文件、记录或报表没有声明（例如缺少其 copybook），或点名的记录名为多个文件所有。它的 `READS`、`WRITES`、`declarative` 边和该文件各项的 `USES` 缺失；
  - `use-global`：内含程序的输入输出语句，外层程序的 USE GLOBAL 过程可能处理它（HRLHLHPDFC0C）：没有到该过程的 `declarative` 边，也没有经过它的 `REACHES`；
  - `use-reporting`：会执行 USE BEFORE REPORTING 过程的 GENERATE 或 TERMINATE（HRLHLHRWRI11）：没有到该过程的边，也没有经过它的 `REACHES`；
  - `not-found`：被调程序不在项目里，或嵌套在别的程序中而此处不能引用其名字的 CALL；
  - `form`：语句中某个名字的位置还没有人决定该语句对它做什么、文法跳过了一个词或一个数的文字，或 `WRITE FILE`、`REWRITE FILE` 的文件名看不出记录（方言有该短语时，GnuCOBOL 是其中之一）。语句已决定的部分照常导出 `USES`，该名字为 `any`；EXEC SQL、CICS 和 HTML 之内不报，它们各有自己的原因；Hitachi 的 `INVOKE ... USING A NAMED B` 没有 `form`：NAMED 被当作项的名字（`check` 会提示它没有定义），B 被当作又一个实参，传递方式与 A 相同。
  - `parameter`：CALL 把数据项传给名字没有定义、属于外层程序或属于被调程序但不是 01 或 77 层的形参，或用 RETURNING、GIVING 对应首部的数据项，而后者不是被调程序连接节的记录（属于被调程序的工作存储节或文件节，或不是 01 或 77 层）。被调程序工作存储节或文件节中第 01 或 77 层的形参是一份副本，有单向的 `PASSES`，没有 `parameter`。以下情况也有：CALL 带 RETURNING 或 GIVING 之后的项或数据项实参，而被调程序的首部是缺失的 COPY；以及 CALL 的 RETURNING 或 GIVING 之后的项不知道得到什么（见“程序之间的边”中的 `PASSES`）。不知道对该数据项做了什么，也没有 `PASSES`；
  - `user-function`：引用用户函数（Micro Focus 的 `FUNCTION-ID`）的语句：没有到该函数的边，也不说明函数如何改变它的实参；
  - `address`：把某项的 ADDRESS 设为不可知的地址的 SET，以 BY REFERENCE 传递某项的 ADDRESS OF 的 CALL 或 INVOKE，或给它地址的 EXEC CICS：此后用它的名字读写的是哪个项，图中没有（[数据流](#数据流)）。在 Pro\*COBOL 中还有使用 SQLDA 的语句，以及使用 REF、或描述符可能带 REF 而名称在数据项中的语句；Db2 和 OpenESQL 中是使用 SQLDA 的 OPEN、FETCH 和 EXECUTE；
  - `oraca-text`：有 ORACA=YES 时，OPEN、CLOSE、ROLLBACK 这样的语句，没有手册页说明 ORACA 是否保存它的文本（8-20）；
  - `alias`：CALL 把 GLOBAL 或 EXTERNAL 项传给一个也用自己的名字使用它的程序，或 CALL、INVOKE 在两处传递同一存储：可能用一个名字写、用另一个名字读，而 `REACHES` 中没有（[数据流](#数据流)）；
  - `inherited-data`：类带 WITH DATA，而得不到那份数据（例如另一个类的源程序不在项目里），语句中的名字可能就在那份数据里：该语句没有这个名字的 `USES` 和 `REACHES`；
  - `member`：`TYPE C::` 或 `C::`（Micro Focus）之后的类成员名，而找不到这样的 STATIC 项、常量、方法或属性：它可能是别处某个类的项，该语句没有它的 `USES`；
  - `return-code`：执行后不知道 RETURN-CODE 是什么的语句，没有点名它的程序中也有：对以下各项的 CALL，以及 IBM 程序中的 EXEC SQL。CALL 的对象是 Cobaltite 没有的 Micro Focus 库例程、SQLLIB 的函数（“unpredictable”，Pro*COBOL Programmer's Guide 10.2，A-2）、OpenTP1、DL/I 或 IBM MQ。语句之前的值和语句给的值都到达后面的读（[数据流](#数据流)）；
  - `linkage-memory`（Micro Focus）：语句可能使用本程序中没有名字的字节。它出现在：
    - 对连接节数据项作部分引用、且可能超出该项的语句，如 `L(1:N)`；
    - 交出数据项存储的语句，以及该存储中的每个其他数据项（无论在它之前还是之后，但与它有共同字节的除外）。交出存储的有：`CALL`、`INVOKE`、对节的 `PERFORM` 和用户函数的按引用实参，`RETURNING` 之后的项，LINK 和 XCTL 的 `COMMAREA`，`INVOKE A AS C` 的 A，以及数据项的 `ADDRESS OF`（只作比较的地址，以及该项获得或失去地址的情况除外，如 `SET ADDRESS OF L TO P`、GETMAIN、FREEMAIN）。只有项目中有内容可能越出数据项时才标出：上述部分引用、对项目中没有、包含在别的程序中而该 `CALL` 不能指名、或名字未知的程序的 `CALL`、`INVOKE`，或用户函数。图不说明实际到达哪些数据项，只说明可能到达；
  - `mq-arguments`：IBM MQ 的 CALL，其实参与页面给出的参数不符；
  - `subscript`：Micro Focus 指定 `NOBOUND` 和 `NOBOUNDOPT`，且下标不是字面量：它可能指到表外，即记录中的另一个项。对这种记录中各项的值，`check` 和 `lint` 不作提示。其他设置下，认为每个下标都在自己的范围内；嵌套在另一个表中的表也是如此，虽然 `BOUND` 在那里只看整个表。
  本应生成的边不输出；`mq-arguments` 和 `subscript` 例外：前者的实参保留普通 CALL BY REFERENCE 的 `USES`（`update`）和 `REACHES`，后者保留带下标的项自己的边。
- 不在任何单元里的被调程序是 `found: false` 的 `Program`，运行时例程（`Routine`）除外。
- 分析失败的程序带 `analysed: false`，原因记在清单里。它只有解析得到的顶点，没有 `FLOWS_TO`、`USES`、`REACHES` 边。
- 找不到的 copybook 带 `found: false`；原因在清单中该单元的 `warnings` 里（[单元](units.md#单元键与清单)）。
- 有选项被拒绝的 `Program` 带 `refused_options`，即 `check` 对每个选项给出的文本：图中没有这些选项会改变的内容，例如数据项的长度。源文件中写在更早程序之前的选项也在其中。
- 特殊寄存器不知道内含程序是否共用、或不知道由谁写时，以及 CD FOR INITIAL 的队列，其 `DataItem` 带 `unknown: ["register"]`（[数据流](#数据流)）。
- 在记录里的位置算不出的 `DataItem` 带 `unknown: ["layout"]`，没有 `offset` 和 `length`。
- 带 `STATIC` 的 `DataItem`（Micro Focus）在每个对象或每次调用各有一份的地方带 `unknown: ["static"]`：没有页面说明写了该词后是否共用一份（[UDT065](../../unspecified-behaviour.md#已登记的点)），所以可能缺少从一份到下一份的 `REACHES`。
- 层号 01 或 77 的 `DataItem` 是 EXTERNAL、是带 EXTERNAL 的文件的记录，或是其他类可以使用的类或对象的数据时，带 `unknown: ["external"]`：其他源文件的程序可以读写它，`REACHES` 中没有这一点（[数据流](#数据流)）。
- `Program` 的一次调用留下的内容会到达下一次调用中的读，而源程序没有表明是否有下一次时，带 `unknown: ["next-call"]`（[数据流](#数据流)）。
- 属性（PROPERTY-ID）的 `Program` 含有 GETTER 和 SETTER 之后的语句：两者各有自己的入口，每次访问该属性时进入。

## 旧版本写出的图

**旧格式的底层会被拒绝，请用 `analyze -o` 重新写并重新导入。** 源程序中有下表所列内容时，同样的源程序得到不同的图（由 `apps/cobaltite-cli/tests/graph/cases` 和 `apps/cobaltite-cli/tests/graph_warnings.rs` 的用例测试）。

### 格式 30：哪个程序复制哪个 copybook

**图里有每一条复制 copybook 的语句，不再只有程序里的 `COPY`。** 请用 `analyze -o` 写出新的底层；之后上层照旧工作，`delete.jsonl` 不列出 `COPIES`，因为边随其程序的单元一起删除。

| 源程序中 | 旧的图 | 格式 30 的图 |
| --- | --- | --- |
| `EXEC SQL INCLUDE`、`-INC`（LIBRARIAN）、`++INCLUDE`（PANVALET），也包括 `SQLCA`、`ORACA` 和 `SQLDA` | 什么也不说 | 一个 `Copybook` 顶点，和一条带 `form` 的 `COPIES` 边 |
| 程序里的 `COPY` | 没有 `form` 的 `COPIES` | `form` 为 `COPY` 的 `COPIES` |
| 以上语句在第一个程序之前、两个程序之间或最后一个程序之后，不论 copybook 是否找到 | 什么也不说，或者边从解析器把语句归入的程序出发 | 带 `outside: true` 的 `COPIES` |
| copybook 找不到，且语句在 EXEC SQL、EXEC CICS 里或在未能理解的文本里，如 `88 X COPY M.` | 只有清单里的警告 | 指向 `found: false` 的 `Copybook` 的 `COPIES` |
| 语句在源文件无法继续读取的位置之后，或源文件没有程序 | 什么也不说 | 该单元的 [`unplaced_copies`](units.md#没有边的复制语句) 中的一项 |
| 一个 copybook 复制另一个，又在程序里被复制两次 | 两条边同一个 id，ArcadeDB 的唯一索引会拒绝 | 各有自己的 id |
| 程序里对同一个 copybook 的第二条语句现在也列出 | id 中为 `COPIES` | `COPIES[file:line:column]` |

- 只要 `COPY` 语句时，取 `form = 'COPY'` 的边。Pro\*COBOL 读取 INCLUDE 的文本，不读取 COPY 的文本（Programmer's Guide 26，2.2.8，GUID-0499C071），所以宿主变量在前者里有效，在后者里无效。
- `outside: true` 的语句不是边起点那个程序的文本。在所有程序之外找不到的 copybook 可能产生一个没有标题的 `Program`，名为 `PROGRAM`；源文件另有程序时，它没有这种边；下一个程序可能位于它之内，id 为 `program:PROGRAM/PB`。找到 copybook 后它就消失。
- 请从属性读取 `file`、`line` 和 `copy`，不要从 id 读取。同一程序对同一 copybook 的两条语句 `file:line:column` 相同时（例如在被复制两次的 copybook 里），id 在它前面写出把它们复制进来的语句：`COPIES[src/P.cbl:5:12>copy/NEST.cpy:1:12]`。
- 断定没有程序复制某个 copybook 之前，也要看 `unplaced_copies`：它和边合起来包含源文件里的每一条这种语句。
- LIBRARIAN 和 PANVALET 的级别 1 忽略各自的语句（HRCDRHCDIR8W、HRCDRHCDIR93），所以图里没有它们。ACUCOBOL-GT 的 `COPY RESOURCE` 和 BASIS 语句不复制文本，图里也没有。
- 用 `expand = false` 时不查找 copybook：每条语句都是 `found: false`，级别 1 忽略的语句也一样。注释项里的 `COPY` 对多数方言只是文本，没有边（[哪些方言](../../using/copybooks.md#注释项里的-copy)）。

### 格式 30：Micro Focus 8.0 到 10.0 的存储规则，以及 `CBL_READ_FILE` 的标志 128

**还有两项变化会让同样的源程序得到另一个格式 30 的图。** 用 `analyze -o` 一次写出新的底层即可涵盖这些变化和上面复制 copybook 的边；之后在图之外按改变了的方法或边的 ID 保存的数据需要重新生成。

- **`MF:VC-8.0`、`MF:VC-9.0` 和 `MF:VC-10.0` 有了存储规则**（级别 22 和 23 也是）：每个 `DataItem` 有 `offset` 和 `length`，不再带 `unknown: ["storage-rules"]`；带组参数的方法，其 ID 中有组的大小，如 `show(G5)` 而不是 `show(G?)`（[存储规则未知](#存储规则未知)）。
- **使用字面量 `X"80"` 作为标志的 `CALL "CBL_READ_FILE"` 没有 `USES` 边**：从 `CALL` 到缓冲区没有，到继续传递它的参数也没有（[字节流文件](../../using/library-routines.md#字节流文件)）。使用其他标志，或标志在数据项、78 级常量中时，这条边仍然存在。

### 格式 29 及更早

`unknown` 的 `form` 一行和改变答案的各行是格式 29 新增的。

格式 29 在 `unknown` 的词中增加了 `form`。索引器要用 `analyze -o` 写出新的底层并重新加载；语句带有 `form` 时，其中的名字按不知道对它做了什么（`any`）处理。

| 源程序中 | 旧的图 | 格式 29 的图 |
| --- | --- | --- |
| 没有答案的名字位置（`START ... INDICATORS`、INVOKE 与线程 START 的 ON EXCEPTION、Hitachi 的 REPLY A、PIC ... DEPENDING ON 与 LOCALE SIZE、ACCEPT ... FROM WINDOW、Hitachi 的 SET FIELD 与 SET ... WITH、SERVICE RELOAD、DISPLAY MESSAGE BOX、表上用 USING 的 SORT、未被替换的副本参数后面的名字、ACCEPT 各 FROM 格式后的 ON EXCEPTION、DISPLAY 的 CURSOR、PROMPT、BEFORE TIME、TIME-OUT 和 FIRST FIELD、START 的 STARTING、ROLLING 和 TERMINAL），以及文法跳过的文字 | `any`，或不说明 | 语句的 `unknown` 中有 `form`；该名字为 `any` |
| `ACCEPT A FROM B`，B 是数据项 | `write` | `read` |
| `DISPLAY A UPON B`，B 是数据项 | `any` | `read` |
| `ACCEPT ... ON EXCEPTION M` | `read` | `write` |
| `ACCEPT ... CURSOR M` | `read` | `update` |
| `SET N TO LENGTH OF A` | 没有 A 的 `USES` | A 为 `length` |
| `JSON PARSE ... SUPPRESS X` | `write` | 没有 X 的 `USES`；组仍保留写，之前的 MOVE 到达后面的读 |
| `ENTER "f" OF B`、`CALL N "S"`、`ENTRY N "E1"`、`CALL "S" OF B`、`EXHIBIT A UPON B`、`REPLY A UPON B`、`GENERATE N` | `write` 或 `any` | 该名字没有 `USES` |
| 对带 DYNAMIC LENGTH 的数据项执行 `SET LENGTH OF ...` 和 `SET SIZE OF ... TO` | `read` 或 `length`，以及 `write` | `update` |
| `CALL ... BY VALUE LENGTH OF (A)` | `read` | `length` |
| 方言有该短语时（GnuCOBOL 是其中之一）的 `WRITE FILE F FROM A` 和 `REWRITE FILE F FROM A` | `r:A`，不说明 | `unknown` 中有 `form`：找不到该文件的记录；`r:A` |
| `PERFORM Q-S (N + 1)`，以及作为 PERFORM 和 ENTER 实参的 `FUNCTION UPPER-CASE(A)` 中的 A | `any` | `read` |
| `RECEIVE ... BEFORE TIME N`（ACUCOBOL-GT） | `any` | `read` |
| `WAIT ... STATUS N`（ACUCOBOL-GT） | `any` | `write` |

关于程序返回什么的三行、数据项中的名字一行和数据项调用几行是格式 28 新增的，`parameter` 一行是格式 27 新增的，`CASE` 一行是格式 26 新增的，其余是格式 25 新增的。

| 源程序中 | 旧的图 | 格式 28 的图 |
| --- | --- | --- |
| 可能超出连接节数据项的 `L(1:N)`（Micro Focus） | 不说明 | 该语句的 `unknown` 中有 `linkage-memory` |
| 数据项传给 `CALL`、方法、按引用的节或用户函数，或取其 `ADDRESS OF`，它的存储中还有其他数据项，并且项目中有内容可能越出数据项（Micro Focus） | 不说明 | 该语句和其他数据项的 `unknown` 中有 `linkage-memory` |
| 引用用户函数，即 `FUNCTION-ID`（Micro Focus） | 不说明 | 语句的 `unknown` 中有 `user-function`，按引用传递的实参为 `update` |
| `INVOKE A AS C "m"`，A 不是对象引用（Micro Focus） | `read` | `update`；A 同时是实参或 RETURNING 的项时，`unknown` 中有 `alias` |
| 有 `CASE` 或两种方言的文件，而 `CALL` 的名字与程序或 `ENTRY` 的大小写不同（Micro Focus） | 有指向它的 `CALLS` 和 `PASSES` | 没有，语句带 `not-found`；`"sub"` 和 `"SUB"` 中只连接运行时调用的那个 |
| 首部 RETURNING、GIVING 之后的项，不是被调程序连接节的记录 | 没有 `PASSES`，也不说明 | CALL 的 `unknown` 中有 `parameter` |
| 两个程序的方言做法不同的 `CALL ... RETURNING` 或 `GIVING`，以及 Micro Focus 中双方不一致时 | 该项没有 `PASSES`，也不说明 | CALL 的 `unknown` 中有 `parameter`（见“程序之间的边”） |
| 不是被调程序 01 或 77 层数据项的形参，或首部 RETURNING、GIVING 之后的此类名字 | 没有 `PASSES`，也没有说明 | CALL 的 `unknown` 中有 `parameter` |
| 有 `CASE`，`CALL` 的数据项中的名字大小写不同，或有两种写法（Micro Focus） | `CALLS` 和 `PASSES` 指向任何大小写的同名程序 | 指向与数据项大小写相同的程序，没有时为 `not-found`；数据项有 `"sub"` 和 `"SUB"` 时指向每一个 |

| 源程序中 | 方言 | 旧的图 | 格式 28 的图 |
| --- | --- | --- | --- |
| 双方都有 RETURNING 或 GIVING | IBM、Fujitsu、Hitachi；以 IBM 规则代替的 ISO:2002、ISO:2014、ISO:2023 | 该项没有 `PASSES`，也不说明 | 从程序指向 CALL |
| 同上 | RM/COBOL | 同上 | 双向 |
| 同上 | GnuCOBOL、1985 年的标准 | 同上 | 没有 `PASSES`，有 `parameter` |
| 同上 | 以 Micro Focus 规则代替的 ILE COBOL，以及 ISO:2002、ISO:2014、ISO:2023 | 双向 | 只从程序指向 CALL |
| 同上 | 以 Micro Focus 规则代替的 ACUCOBOL-GT、NonStop COBOL | 双向 | 没有，有 `parameter` |
| CALL 有该短语而首部没有 | IBM、Fujitsu、Hitachi、GnuCOBOL、1985 年的标准，以 Micro Focus 规则代替的 ILE、ACUCOBOL-GT、NonStop COBOL，以及以 IBM 规则代替的 ISO:2002、ISO:2014、ISO:2023 | 该项没有 `PASSES`，也不说明 | 相同，并有 `parameter` |
| 同上 | Micro Focus、RM/COBOL | 同上 | 同上 |
| 带 RETURNING 的 ENTRY 被带 RETURNING 的 CALL 调用 | Micro Focus | 同上 | 同上，并有 `parameter` |
| 首部 RETURNING 之后是工作存储节的项，CALL 带 RETURNING | 所有方言 | 该项没有 `PASSES`，也不说明 | 相同，并有 `parameter` |
| 首部是缺失副本的 COPY，CALL 带数据项 | 所有方言 | 没有 `PASSES`，也不说明 | 相同，并有 `parameter` |
| 首部只有 `GIVING Q`，`CALL "SUB" USING A` | RM/COBOL、IBM、GnuCOBOL、Fujitsu、Hitachi、1985 年的标准，以及以 IBM 规则代替的 ISO:2002、ISO:2014、ISO:2023 | Q 与 A 之间有 `PASSES`；`check`：“SUB uses 4 bytes of Q, but A has only 1 byte”，状态 1 | 没有；CAL002，备注，状态 0 |
| 首部只有 `GIVING Q`，`CALL "SUB" GIVING R` 或 `CALL "SUB"` | 同上 | `check`：“SUB uses its parameter Q, which is not given”，状态 1 | `check` 什么都不说明，状态 0；`CALL "SUB" GIVING R` 的 PASSES 同上，GnuCOBOL 和 1985 年的标准还有 `parameter`；`CALL "SUB"` 图中什么都不说明 |
| 首部只有 RETURNING，工作存储节的项在两次调用之间保留 | RM/COBOL、IBM、GnuCOBOL、Fujitsu、Hitachi、1985 年的标准，以及以 IBM 规则代替的 ISO:2002、ISO:2014、ISO:2023 | `next-call` | 从一次调用到下一次调用的边 |
| 首部只有 GIVING，同上 | 所有方言 | 有这些边 | 有这些边 |
| 首部有 RETURNING，或有 USING 和 GIVING；GOBACK、EXIT PROGRAM | RM/COBOL、GnuCOBOL、1985 年的标准，以及以 Micro Focus 或 IBM 规则代替的同上 | 不读 RETURN-CODE | 读取，并有到它的 `REACHES` |
| 首部有 RETURNING 或 GIVING；同上 | 以 Micro Focus 规则代替的 ACUCOBOL-GT、NonStop COBOL | 不读 | 读取 |
| 首部只有 `GIVING Q`；同上 | IBM、Fujitsu、Hitachi、以 IBM 规则代替的 ILE 和 ISO:2002、ISO:2014、ISO:2023 | 读取，并有到它的 `REACHES` | 没有 |
| 首部只有 `GIVING Q`；同上 | RM/COBOL、GnuCOBOL | 读取 | 读取 |
| 首部只有 `GIVING Q`；同上 | 1985 年的标准，以及以 Micro Focus 规则代替的 RM/COBOL、GnuCOBOL、ACUCOBOL-GT、NonStop COBOL | 不读 | 读取 |
| 不写 RETURN-CODE 的程序，其中 CALL 可能设置它，用 GOBACK 或在程序末尾结束 | 首部带 RETURNING Q 的 RM/COBOL、GnuCOBOL、1985 年的标准，以及以 IBM 规则代替的 ACUCOBOL-GT、NonStop COBOL | `hands_on_return_code` 为假 | 真 |
| 同上 | 首部带 GIVING Q 的 IBM、Fujitsu、Hitachi、ISO:2002、ISO:2014、ISO:2023，以及以 IBM 规则代替的 ILE | 真 | 假 |
| 同上 | 首部带 GIVING Q 的 RM/COBOL、GnuCOBOL、1985 年的标准；首部带 GIVING Q 且以 IBM 规则代替的 ACUCOBOL-GT、NonStop COBOL | 真 | 真 |

NonStop COBOL 和 1985 年的标准没有 GOBACK：对它们，关于 GOBACK 的行适用于 EXIT PROGRAM。GnuCOBOL 接受首部的 RETURNING，但不接受 GIVING（cobc 3.2：“syntax error, unexpected GIVING”）：Cobaltite 会读取，所以 GnuCOBOL 的首部带 GIVING 的行所对应的是 cobc 拒绝的源程序。

旧图中的值取自代替的规则，而不是源方言。`dialect = "ibm"`、`rules = ["MF"]` 时源是 Micro Focus（未设 `syntax` 时语法也由规则给出）；`syntax = "IBM"`、`rules = ["MF"]` 时源是 IBM 而由 Micro Focus 的规则代替：旧图取 Micro Focus 的行，格式 28 的图给出从程序到 CALL 的一个 `PASSES`、带该短语的 CALL 与不带的首部给出 `parameter`、`CALL "SUB" GIVING R` 为 Q 到 R、`GIVING Q` 单独为 CAL002 状态 0、没有 `next-call`、GOBACK 不读 RETURN-CODE。以 IBM 规则代替 ACUCOBOL-GT 或 NonStop COBOL 时旧图取 IBM 的行，格式 28 的图给出没有 `PASSES` 而有 `parameter`、CAL002 状态 0、`CALL "SUB" GIVING R` 时 `check` 什么都不说明、状态 0，图中给出 `parameter`，没有 `next-call`、任何首部的 GOBACK 都读 RETURN-CODE。ISO:2002、ISO:2014、ISO:2023 以 IBM 的规则读取（一个 `PASSES`、CAL002 状态 0、`GIVING Q` 单独的 GOBACK 不读、没有 next-call）；旧图中 `GIVING Q` 单独的 GOBACK 对 GnuCOBOL 读取，对 1985 年的标准不读；现在两者都读。源程序是 Micro Focus、规则是另一种方言且 `syntax = "MF"` 时旧图取规则的线；格式 28 的图有 Storage 而没有 `returning`，所以结果项给出 `parameter`，`GIVING Q` 单独给出 CAL002 状态 0，`CALL "SUB" GIVING R` 给出 `parameter` 且 `check` 状态 0，带 RETURNING 的首部没有 next-call，`GIVING Q` 单独的 GOBACK 不读 RETURN-CODE。

结果得到更正时，格式号不变（[单元](units.md#单元键与清单)）。所以两个格式 30 的图也可能不同，取决于写出它们的 Cobaltite 版本；每个单元的键含有该版本，因此上层会包含有变化的单元。

| 源程序中 | 旧版 Cobaltite | 现在 |
| --- | --- | --- |
| Db2 或 OpenESQL 的 EXEC SQL 中的 SQLDA | `any`，不带冒号时没有 `USES` | DESCRIBE 和 PREPARE 为 `update`；OPEN、FETCH 和 EXECUTE 为 `read`，`unknown` 中有 `address`；不带冒号时相同 |
| OpenESQL 的 `EXECUTE ... USING :A` | `read` | 文本能给出值时为 `update`：带 `OUT`、`OUTPUT`、`INOUT` 或 `? =` 的调用，或不是字面量的文本（[见上文](#数据流)） |
| 带 INTO 的 `SELECT`、`FETCH` 或 `RETURNING`，目标是定位符或 SQL-ROWID（Pro\*COBOL） | `write` | `update` |
| 没有 UPDATE、SECURE 和 NO-ECHO 的 `ACCEPT X AT 0101`，以及其他从屏幕接收数据项的 ACCEPT（Micro Focus） | `write` | `write`，以及带 `implicit` 的 `read` 和它的 `REACHES`；该值可能是前一次调用留下的时，程序有 `next-call` |
| `FUNCTION SUM(T(ALL))`，T 有 DEPENDING ON，以及 JSON GENERATE 和 JSON PARSE 中省略最后一个下标的 T（Micro Focus） | 没有计数项的 `USES` | 带 `implicit` 的 `read`，以及它的 `REACHES` |
| 位于带 DEPENDING ON 的表之后的项：使用 ODOSLIDE（Micro Focus）时、IBM 和 Hitachi COBOL2002，以及 Cobaltite 的规则尚未登记它是否移动的方言（Fujitsu、RM/COBOL、1985 年标准、GnuCOBOL） | 没有计数项的 `USES` | 带 `implicit` 的 `read`，以及它的 `REACHES` |
| 同一项，在写和读之间出现次数改变时 | 没有来自以另一名字写到这些字节的 `REACHES`，而对它的后一次写会终止在另一位置的前一次写 | 有来自此时这些字节内容的 `REACHES` |
| 元素中含有这种表的表的元素，如 `C(2 1)`，与记录的另一种描述并存时，即使次数从不改变 | 按最大次数计算字节：没有指向其实际位置上的项的 `REACHES`，而写它会终止在另一位置的前一次写 | 有指向它可能所在位置的每个项的 `REACHES`，写它不按位置终止任何写 |
| 这样的项为 GLOBAL 或 EXTERNAL 并被写两次，而次数在文件中任何地方改变，或次数为 EXTERNAL 时 | 只有后一次写到达读 | 两次写都到达 |
| `WITH DEBUGGING MODE` 程序中第 7 列为 `D` 的[调试行](../../using/other-results.md#调试行)（Hitachi 除外） | 注释：图中没有其中的任何内容 | 与其他行相同。同一段落内它们之后的语句编号 `#n` 变大，所以 id 不同 |
| 有 CRT STATUS 时的 `ACCEPT F1 AT P1`，P1 是指针（Micro Focus） | CRT STATUS 被写 | 不被写 |
| 可能是另一程序的退出程序的程序中的 HANDLE ABEND RESET | 不说明 | `unknown` 中有 `abend-program` |
| `CALL "INN"`，INN 嵌套在别的程序中，调用方不能引用其名字 | 有到嵌套的 INN 的 `CALLS` 和 `PASSES`；另有独立的 INN 或 `ENTRY "INN"` 时带 `ambiguous`；同名的库例程被遮住 | 不再到嵌套的那一个：到独立的 INN，否则到有 `ENTRY "INN"` 的程序，否则到该名字的 `Routine`（如 `CBL_TOUPPER`）；都没有时 `unknown` 中有 `not-found`，并有 `found: false` 的 `Program` INN |
| 含有 INN 的程序中的 `CALL "INN"`，别处另有独立的 INN 或 `ENTRY "INN"` | 到每一个都有 `CALLS` 和 `PASSES`，带 `ambiguous` | 只到所含的那一个 |
| `CALL "INN"`，有独立的程序 INN，另一程序中又有 `ENTRY "INN"`（Micro Focus） | 到两者都有 `CALLS` 和 `PASSES`，带 `ambiguous` | 只到程序 INN |
| `CALL "OLD"`，`OLD.cbl` 和 `NEW.cbl` 中各有一个 `PROGRAM-ID` 为 OLD 的程序（Micro Focus） | 到两者都有 `CALLS` 和 `PASSES`，带 `ambiguous` | 只到 `OLD.cbl` 中的程序 |
| `PROGRAM-ID` 的字面量末尾有空格的程序，例如 `"INN "`，以及 `CALL "INN"` | `entries` 中带有空格，该 CALL 没有到它的 `CALLS`，而是 `not-found` | `entries` 中是 `INN`，`CALLS` 到达它，与执行时调用的相同（[对嵌套程序的调用](../../using/contained-calls.md)） |
| `CALL` 的数据项得到 `MOVE "B" TO I (4:1)`，即同一位置的部分 | `CALLS` 指向程序 B | `CALLS` 指向数据项带有该部分时的名称，如 SUBA 和 SUBB |
| `CALL` 的数据项得到两个位置的部分，或集团的前缀和后缀都会改变（`VALUE SPACES` 时也是） | `CALLS` 指向所有能拼出名称的程序 | 没有 `CALLS`；语句的 `unknown` 含有 `call-target` |
| `CALL` 的数据项重定义带 `VALUE` 的数据项 | 没有指向该 `VALUE` 的程序的 `CALLS` | 也有指向它的 `CALLS` |
| `CALL` 重定义其值的表中的小写名称，`NOCASE`（Micro Focus）、IBM、GnuCOBOL | `unknown` 含有 `not-found` | `CALLS` 指向任何大小写的同名程序 |
| 由 `EXEC SQL INCLUDE`、`-INC` 或 `++INCLUDE` 复制进来的文本 | 没有 `copy`，或是前面同一文件的 `COPY` 的，或缺少外层的语句 | `copy` 含有把它复制进来的每条语句 |
| `CALL` 大小写不同的程序或 `ENTRY`（Micro Focus），规则中有 `platform = "unix"`，从级别 16 起或只写 `MF`，且没有写 `CASE` 或 `NOCASE` | 到它的 `CALLS` 和 `PASSES` | 没有，而是 `not-found`，因为 `CASE` 是[那里的默认值](../../using/program-names.md#the-default-on-unix) |


格式 24 把 Oracle 语句中的密码写作 `***`（[密码](#密码)），另有下面第二个表中的差别。

| 源程序中 | 格式 22 的图 | 格式 23 的图 |
| --- | --- | --- |
| Pro*COBOL 的 `EXECUTE ... USING :A` | `read` | `update`，除非预备的文本只读它 |
| 类或对象的数据 | 方法之间没有 `REACHES` | 有 `REACHES`；其他类可以使用的数据，`unknown` 中有 `external` |
| WITH DATA，且类名中有数字 | 缺少继承的数据，或是另一个类的数据 | 所写名字的类的数据；得不到时 `unknown` 中有 `inherited-data` |
| GETTER 或 SETTER 之后的语句 | 缺失 | 在图中，各有一个入口 |
| `SELF::N`，即对象的项 | 没有 `USES` | 有 N 的 `USES` 和 `REACHES` |
| `T(1)::E(2)`、`SET OB::P TO 5` | T 有与 E 相同的 `USES`；OB 为写入 | 只有 E；OB 为读取 |
| JSON_TABLE 中名字带数字的列 | 对另一个表的列的 `READS` | 没有 |
| 在两处传递同一存储，如 `USING A A` | 不说明 | `unknown` 中有 `alias` |
| 方法之后括号中的实参，如 `OB::M(A)`（Micro Focus） | `read` | `update`，BY VALUE、BY CONTENT 和表达式除外 |
| `C::N`、`N OF C`、`TYPE C::N`：在类 C 中或同一文件的别处指它的 `STATIC` 项（Micro Focus） | 没有 `USES` | 有 N 的 `USES` 和 `REACHES`；找不到 N、N 为私有或 C 在另一个文件中时，`unknown` 中有 `member` |
| `VALUETYPE-ID`（Micro Focus） | `program:PROGRAM` | id 中有它的名字 |
| `OPERATOR-ID`（Micro Focus） | 其语句属于类 | 类所包含的一个独立的 `Program`，有自己的语句和数据 |
| 给某项地址的 EXEC CICS，如 `GETMAIN SET(ADDRESS OF LK)` | 不说明 | `unknown` 中有 `address` |
| 带标签的 HANDLE CONDITION、AID 或 ABEND | 到标签的边从 HANDLE 出发 | 从 HANDLE 可能有效时每个会这样失败的命令出发；去向未知时，`unknown` 中有 `abend`、`abend-program`、`handle-label` 或 `handle-condition` |
| 带处理过程的 XML PARSE | 没有为下一个事件返回的边 | 从过程末尾到 XML PARSE 有 `loop`，并有经过它的 `REACHES` |
| `P1::X`、`X AT P1`、`DATA AT P1`，即指针解引用（Micro Focus） | 没有指针的 `read`；`MOVE 'X' TO DATA(1:4) AT P1` 写入 P1 | 指针是 `read`；所指存储未知时，`unknown` 中有 `pointer` |
| 有 FDCLEAR 或 DIALECT"ENTCOBOL" 时的 WRITE（Micro Focus） | 只读取记录 | 还写文件的每个 01 记录；FDCLEAR 被拒绝时，`unknown` 中有 `option` |
| 被 `check` 拒绝的选项 | 不说明 | `Program` 的 `refused_options` |
| 无法解析到结尾的文件 | 出错位置之前的程序，没有任何说明 | 同样的程序；清单中的单元有错误和 `incomplete`（[不完整的单元](units.md#不完整的单元)）；无法单独读取的 copybook 有信息而不是错误，也有 `incomplete` |
| 出错位置所在的程序 | 与完整的程序没有区别 | 带 `cut: true`，并列在单元的 `cut` 中；上层保留底层中完整的程序 |
| 解析器警告的内容，如不支持的行 | 只有 `check` 说明 | 单元的 `warnings` 中也有 |
| 对 Cobaltite 没有的编译器库例程的 `CALL`，如 `PC_PRINT_FILE` 或 `X"91"` | `found: false` 的 `Program`，语句的 `unknown` 中有 `not-found`；编号则什么也没有 | 带页面的 `Routine` 和 `CALLS` |
| 对 Cobaltite 执行的例程的 `CALL`，如 `CBL_TOUPPER` 或 `X"F4"` | 同上，每个 `BY REFERENCE` 参数的 `USES` 为 `update` | 带 `executed: true` 的 `Routine`；`USES` 按例程的页面为 `read`、`write` 或 `update`，`REACHES` 也照此。`USES` 不考虑另一个文件中的同名程序 |
| 十六进制字面量的 `CALL` | 没有程序 | 它所指的程序或例程 |
| 每个对象或每次调用各有一份的数据项上的 `STATIC`（Micro Focus） | 不说明 | `unknown` 中有 `static` |
| 使用 `SELF` 或类对象数据的类的 `PROCEDURE DIVISION`，或类没有 `CLASS-OBJECT` 段而有 `LOCAL-STORAGE SECTION`（Micro Focus） | 语句属于类 `ACCOUNT` | 属于 `ACCOUNT/CLASS-OBJECT/INITIALIZATION`，并有类对象数据的 `USES` |

| 源程序中 | 格式 23 的图 | 格式 24 的图 |
| --- | --- | --- |
| `T(1)` 和 `T(2)`、项的一部分、REDEFINES 和 RENAMES；在组项之后写的字段；对含 FILLER 的组项的 INITIALIZE，或带 REPLACING 的 INITIALIZE | 没有共同字节的项之间有 `REACHES`，写组项也到达该字段；INITIALIZE 之前的写都不再到达 | 按字节的 `REACHES`（[数据流](#数据流)）；带 REPLACING 的 INITIALIZE 有它所设置各项的 `USES` |
| 含有带 DEPENDING ON 的表的组项 | 没有计数项的 `USES` | 带 `implicit` 的 `read`，以及它的 `REACHES` |
| INDEXED BY 的索引名，如 `SET IX UP BY 1`、`T(IX)`、`PERFORM VARYING IX` 或 SEARCH 中的 | 不说明 | `usage: index-name` 的 `DataItem`，以及它的 `USES` 和 `REACHES` |
| 程序中的 RETURN-CODE | 不说明 | 带 `special_register` 的 `DataItem`，每个 CALL、GOBACK、EXIT PROGRAM 和 STOP RUN 的 `USES`，以及 `REACHES`；不知道 CALL 或 EXEC SQL 留下什么时，`unknown` 中有 `return-code`；CALL 的 `sets_return_code` 和 `Program` 的 `hands_on_return_code` |
| 其他特殊寄存器、CD 的字段、节的参数、Pro\*COBOL 的上下文和 ORACA | 不说明，或 `any` | 它们的 `USES` 和 `REACHES` |
| GENERATE 和 TERMINATE | 没有 `USES` | 报表各项带 `implicit` 的 `read`，以及 `REACHES`；会执行 USE 过程时，`unknown` 中有 `use-reporting` |
| EXEC CICS 的选项，如 LOAD 的 ENTRY 或 WEB READ 的 VALUELENGTH | `any` | 按其页面为 `read`、`write` 或 `update`，以及 `REACHES` |
| 屏幕的 DISPLAY 和 ACCEPT | 没有 FROM、TO、USING 各项的 `USES` | 带 `implicit` 的 `read` 和 `write`，以及 `REACHES` |
| 有 CRT STATUS 时格式 1 的 `ACCEPT X`（Micro Focus） | CRT STATUS 被写 | 不被写 |
| `FUNCTION LENGTH(X)` | X 的 `read` | `length` |
| 循环体中写 N 的 PERFORM N TIMES | 该写到 PERFORM 的 `REACHES` | 没有 |
| 任何路径都不到达的段落中的写 | 到可能执行的语句的 `REACHES` | 没有 |
| 内层程序的 I/O 语句，外层有 USE GLOBAL 过程 | 不说明 | `unknown` 中有 `use-global` |

格式 22 的读取程序不认识 `unknown` 的这些值：语句的 `abend`、`abend-program`、`handle-condition`、`handle-label`、`inherited-data`、`member`、`option`、`pointer`、`subscript`，以及 `DataItem` 的 `static`。不看它们，不可知的边就像不存在的边。格式 23 的读取程序不认识语句的 `return-code`、`use-global`、`use-reporting` 和 `oraca-text`，以及 `DataItem` 的 `register`。

- [单元、键与清单](units.md#单元键与清单)
- [上层](units.md#上层)
- [控制级别](units.md#控制级别)
- [摘要级别](units.md#摘要级别)
- [下钻到单个程序](units.md#下钻到单个程序)
- [导入 ArcadeDB](arcadedb.md#导入-arcadedb)
- [索引工具：完整示例](arcadedb.md#索引工具完整示例)
- [压缩与速度](speed.md#压缩与速度)
- [测试](speed.md#测试)
- [基于哪些现有分析](speed.md#基于哪些现有分析)
