# 图导出：单元、上层及其级别

[English](../../../ai/graph-export/units.md) · 简体中文 · [日本語](../../../ja/ai/graph-export/units.md)

本文是英文版 [`docs/ai/graph-export/units.md`](../../../ai/graph-export/units.md) 的翻译，以英文版为准。

属于 [图导出：控制流与数据流的 JSON lines（格式 30）](README.md)。相关：[文档目录](../../README.md#文档目录)

## 单元、键与清单

单元是一个源文件：其中所有程序，包括嵌套程序和 END PROGRAM 之后的程序。单元 ID 是该文件相对项目的路径。links 单元的 ID 是 `links`；共享顶点在单元 `shared` 里。

单元的键是以下全部内容的 SHA-256：

- 源文件的字节；
- 为它读入的每个 copybook 的字节，以及查找过但没找到的 copybook 路径；
- 查找 copybook 的每个目录的文件列表；其中不含程序文件（扩展名是源文件扩展名而不是 copybook 扩展名），除非该目录是 copybook 路径或指令设置了 COPYEXT。所以增删一个程序不会改变其他单元的键；
- 适用于该文件的设置（`cobaltite.toml` 及其 overrides：方言、格式、编码、SQL、CICS、指令）；
- 除 `cobaltite.toml` 外读取设置所用文件的字节，以及查找过但不存在的路径：规则文件及其 extends 的文件、当前文件夹、`$COBDIR` 和 `$COBDIR/etc` 中的 `cobol.dir`，后两者中的 `cobopt`，COBOPT 指定的文件，项目文件夹及其上级文件夹中的 `directives.mf` 和 MFCROW_CONFIG 指定的 `directives.CONFIG.mf`，USE 或 DIRECTIVES 指定的指令文件；
- 环境变量 COBDIR、COBOPT、MFCROW_DISABLE 和 MFCROW_CONFIG，以及 USE、DIRECTIVES 或 `directives.mf` 所用的变量；
- [MF] 78 级常量使用 DATE-COMPILED 时（HRLHLHPDF40R），它给出的日期：此时 `read.variables` 含有 `SOURCE_DATE_EPOCH`（其值与其他变量一样计入）和 `DATE-COMPILED=<YYYYMMDD>`，即分析所用的日期，它不是变量；日期不是今天的单元没有键，所以会重新分析；
- [MF] 类带有 WITH DATA 时（HRLHLHOOXT02），为找到那个类（以及它自己以 WITH DATA 取得数据的类）而解析的程序及其 copybook 的字节，以及项目中哪些程序含有类、各自的设置和类的名称：此时 `read.variables` 含有 `CLASS-SOURCES=<哈希>`，它不是变量。所以那个类被修改时，或者有类新增、删除或改名时，带 WITH DATA 的单元会重新分析；
- 该单元预处理的问题（若有）：此时 `read.variables` 含有 `PREPROCESSING-PROBLEMS=<哈希>`，它不是变量。所以问题改变时键也随之改变。清单和 `export`、`find` 的索引保存相同的哈希；
- cobaltite 的版本和其可执行文件的哈希；
- 格式的版本。行中出现新的形状或新的值时它才增加，结果被更正时不增加：那时可执行文件的哈希已使每个键改变。因此保存单元的读取方应比较 `key`，而不是 `format`；
- 因另一单元有同一 id 的程序而 id 带 `@<unit>` 的那些程序的名字（[程序的名字](README.md#程序的名字)）；没有这种程序的单元，键与以前相同。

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
- 入口及其 USING 和 RETURNING；
- 它发出的 CALL 及实参；
- 它的文件及外部名；
- 它的表；
- 它的 CICS COMMAREA、容器和事务。

摘要的哈希记在清单里。一个单元重算后摘要哈希没变，其他单元的 links 就不会变。

`<out>/manifest.json`：

```json
{
  "format": 30,
  "cobaltite": "0.1.0+<hash of the executable>",
  "layer": "base",
  "base": null,
  "units": {
    "src/payroll.cbl": {
      "key": "<sha256>",
      "programs": ["program:PAYROLL"],
      "inputs": [{"path": "src/payroll.cbl", "sha256": "..."}, {"path": "copy/emprec.cpy", "sha256": "..."}],
      "interface": "<sha256>",
      "file": "units/src/payroll.cbl.cgu.gz",
      "errors": [],
      "bad_bytes": [],
      "warnings": [],
      "read": {"folders": ["/project/copy"], "files": ["/project/src/payroll.cbl", "/project/copy/emprec.cpy"], "variables": []},
      "summary": [{"program": "program:PAYROLL", "entries": [{"name": "PAYROLL", "using": [], "cics": false}], "calls": [], "files": [], "tables": [], "containers": [], "transactions": []}],
      "linkage_memory": [],
      "not_found": [],
      "unknown_parameters": []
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

单元条目里，`read` 是键除源文件外依赖的内容（读过的目录、文件和变量，路径为绝对路径）；`summary` 是计算 links 用的接口摘要（其哈希是 `interface`）；`linkage_memory` 列出因项目中有内容可能越出连接节数据项而带有 `linkage-memory` 的顶点；`unknown_parameters` 列出带有 `parameter` 的语句；`not_found` 列出这样的语句：所调用的程序项目中没有，或虽有但该处不能引用其名字（[程序之间](README.md#程序之间)）。`analyzed` 列出本次解析的单元；用 `--base` 时为不是从底层复用的单元。`graph` 是图文件名。`level` 是 `full` 或 `summary`（[摘要级别](#摘要级别)）。`format` 与本 cobaltite 的格式不同、或 `level` 不同的底层清单会被拒绝，并提示用 `analyze -o` 重新生成底层。

单元条目的 `bad_bytes` 列出源文件及其包含的文件中不是该编码字符的字节，每一处为 `{"file", "line", "column", "text", "in"}`（`in` 为 `comment` 或 `program`），位置是其 U+FFFD 所在处；图中那里是 U+FFFD（[input.md](../../using/input/README.md#源程序的编码)）。

单元条目的 `warnings` 列出读取中图所不显示的警告和错误，每条采用 `check --json` 给出的诊断的形式（[json.md](../../using/json.md)）：`severity`、`kind`、`id`、`text` 和 `position`；预处理问题带其语句的 `line` 和 `column`，而 `check --json` 不给出。`analyze` 也把它所解析的单元的警告输出到标准错误（使用 `--base` 时，从底层复用的单元在 manifest 中保留其警告，不再输出）：

- 因换行符而被接受的、没有手册规定的行为的点 `USR001` 或 `USR002`：`{"severity": "warning", "kind": "unspecified", "id", "name", "class", "level", "source", "text", "position"}`；
- 其所在行后面还有文本的单独 CR：`{"severity": "warning", "kind": "source", "id": "check.source.lone-cr", "text", "position"}`；
- 预处理的问题，如缺失或被拒绝的 copybook：`{"severity": "warning", "kind": "preprocessing", "id": "check.preprocessing.problem", "text", "position"}`。`id` 是 `check --json` 给出的代码，`text` 是它的消息。对于没有带入 copybook 的语句（`COPY`、`EXEC SQL INCLUDE`、`-INC` 或 `++INCLUDE`，copybook 缺失或被拒绝，图中为 `found: false`），`position` 的 `file`、`line`、`column` 就是其 `COPIES` 边或 [`unplaced_copies`](#没有边的复制语句) 中那一项的位置，紧挨着它的 `copybook:?<NAME>` 顶点（[顶点](README.md#顶点)）。不做预处理的文件（`expand = false`）对其中所有的 COPY、REPLACE 和 EXEC SQL INCLUDE 语句只有一条这样的警告，带有第一条语句的文本和 `position` 以及其余语句的数量；除 REPLACE 外，每条语句仍有自己的 `COPIES` 边。
- 解析器的消息，如不支持的行：`{"severity", "kind": "syntax", "id", "text", "position"}`，`id` 为 `check.syntax.warning`；源程序无法解析时 `severity` 为 `error`，`id` 为 `check.syntax.error`；
- 使用 `strict` 时，方言没有的词：`{"severity": "error", "kind": "dialect", "id": "check.dialect.strict", "text", "position"}`。程序的图照常输出；
- 分析程序时被接受的、没有手册规定的行为的其他点：`kind` 为 `unspecified`，形式与换行符的相同，只有 `file`。
- 没有程序的源程序、程序之前什么都不做的文本，以及不会执行的单元：`{"severity", "kind": "problem" 或 "uncertain", "id", "text", "position"}`，ID 为 `check.program.*`，注释项之后的文本为 `check.syntax.text-behind-comment`（[什么都不执行的源程序](../../using/source-units.md)）。图中照样有所有单元。报告某个单元时，`position` 也有它的终点。项目中没有任何源程序时，`analyze` 只在标准错误上警告；
- 不知道哪些分支有效的条件：没有给出平台时，Micro Focus 含有 `__unix` 或 `__windows` 的 `$IF`、`>>IF`、`>>WHEN` 或 `>>DEFINE`，以及符号可能由 Pro\*COBOL 自己定义的 `EXEC ORACLE IFDEF` 或 `IFNDEF`：`{"severity": "warning", "kind": "uncertain", "id": "check.unsupported.feature", "text", "position"}`，`position` 中有指令的终点。图中有所有分支的语句。如果两种平台的文本并列时无法解析，图中只有一种平台的文本，`text` 末尾说明读取的是哪一种（[条件](../../using/directives.md#if-和-if-的条件)）；
- `position` 为 `{"file", "line", "column", "copy"}`，文件相对于项目。解析器关于某个词的消息还有 `end_line` 和 `end_column`，`copy` 列出把该词复制进来的语句（`COPY`、`EXEC SQL INCLUDE`、`-INC` 和 `++INCLUDE`），最外层在前；其他的 `copy` 为空，与 check 相同，因为位置在所读的文件中，不论是不是 copybook。只知道文件时不含 `line` 和 `column`，例如源程序外指令的问题（`check --json` 对预处理问题不给行号）。
- 无法解析的源程序在 `errors` 中有 "could not be parsed"，在 `warnings` 中有解析器的错误及其位置；其单元[不完整](#不完整的单元)。
- 作为单元的 copybook（如 `cobcpy` 文件夹中的源程序）无法单独读取时没有错误，但单元[不完整](#不完整的单元)：`warnings` 中有一项，`severity` 为 `info`，ID 为 `check.syntax.copybook-part`（[只是描述项一部分的 copybook](../../using/source-units.md#a-copybook-which-is-a-part-of-an-entry)），标准错误上不报告。能够读取而没有程序的 copybook 没有 `check.program.none`。
- 不是该编码字符的字节在 `bad_bytes` 中，不在这里。被拒绝的选项和关于程序的其他发现（如未定义的名称）也不在这里：见 `check`。
- 因换行符被拒绝的文件没有警告：其单元在 `errors` 中有拒绝，没有程序（[input.md](../../using/input/README.md#line-endings)）。
- 其键和 `read.variables` 不含 `PREPROCESSING-PROBLEMS` 的单元从底层原样复用，即使它有问题：其清单条目保留原有的警告。用 `analyze -o` 重新生成底层，得到所有单元的预处理警告。

底层目录里有：

- `manifest.json`；
- `units/<unit>.cgu.gz`，每个单元一个，二进制（[单元文件](#单元文件)；`--units-plain`：`.jsonl`）；
- `shared.jsonl` 和 `links.jsonl`；
- `graph.ndjson.gz`（`--compress none` 时为 `graph.ndjson`）：以上全部合成一个文件，顶点在前，供导入器使用。不用 `.jsonl`：ArcadeDB 把以 `.jsonl` 结尾的文件当作它自己的导出格式，而不是 Neo4j 的；
- `schema.sql`：类型和 `id` 上的唯一索引（[导入](arcadedb.md#导入-arcadedb)）。

### 没有边的复制语句

**单元条目的 `unplaced_copies` 列出复制 copybook（`COPY`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE`）却没有 `COPIES` 边的语句，因为它们属于哪个程序只能靠猜。** 没有这种语句时不写这一项。它和边合起来包含源文件里的每一条这种语句，各个 `--level` 都一样，用不用 `expand = false` 也一样：它们是在源文件的文本里查找的，与解析器如何理解无关。

```json
{"form": "COPY", "book": "copybook:copy/PAR.cpy", "position": {"file": "src/BRK.cbl", "line": 17, "column": 12, "end_line": 17, "end_column": 20, "copy": []}}
```

- `form` 与边的相同；`book` 是 [`Copybook`](README.md#顶点) 顶点具有或应有的 id（没找到的为 `copybook:?<NAME>`）；`position` 的形式与 `warnings` 里的相同。
- 其中有源文件无法继续读取的位置之后的语句，以及没有程序或完全无法读取的源文件的全部语句。如 `errors` 所说被整个拒绝的源文件没有这一项：它什么也没有读。
- 对 `kept` 里的程序（[不完整的单元](#不完整的单元)）带有 `program`：该程序的边属于写底层时的文本，而这里是现在的源程序里的语句。
- 没有别的原因能解释该项时，`reason` 为 `not placed`：源文件已解析到末尾，而语句仍不在任何程序里。这是 Cobaltite 的错误。
- 从底层重用的单元保留它的列表。

### 不完整的单元

**带 `"incomplete": true` 的单元没有其文件的全部程序：源程序无法解析到结尾，或被拒绝，原因在 `errors` 中；或者它是无法单独读取的 copybook，见 `warnings`。** 完整单元的条目没有 `incomplete`。

- 单元有出错位置之前的程序，该位置在 `warnings` 中。之后的程序缺失。被拒绝的源程序没有任何程序。
- 单元的 `cut` 列出被该错误截断的程序，如 `["program:B"]`，图中每个这样的程序带 `cut: true`：出错位置之后的语句、调用和数据都缺失。它是读到的最后一个程序，以及其中的最后一个嵌套程序，只要没有读到其 END PROGRAM；没有 END PROGRAM 就无法判断程序是否完整，所以也列出。不要根据被截断的程序断定某项没有被使用或调用。
- 不要把那里缺失的程序当作已删除。在上层中，底层有而源程序现在给不出、或只给出截断部分的程序保持底层中的样子，包括其顶点、边和对它的调用。在底层中也被截断的程序和新的程序取自现在的源程序，并标为截断。单元的 `kept` 列出这些程序，如 `["program:B"]`；它们的行号是写底层时的源程序的行号。现在的源程序在这种程序里复制什么，见 [`unplaced_copies`](#没有边的复制语句)。现在在另一个单元中的程序是移到了那里，不保留。
- `changes.json` 中该单元也带 `"incomplete": true`。
- `analyze` 仍以状态 0 结束，并在标准错误上输出该错误。请修正源程序或 `cobaltite.toml` 中的设置，直到 `cobaltite check` 能解析它：单元就重新完整。

### 单元文件

`units/<unit>.cgu.gz` 以二进制形式保存一个单元的行，供 cobaltite 自己使用：`graph.ndjson` 和 `upsert.jsonl` 由它生成，上层复制它。其他工具读 `graph.ndjson` 或 `upsert.jsonl`；`--units-plain` 把同样的行写成 `units/<unit>.jsonl`。

- 文件是 gzip（快速级别）。解压后以 `CGU1` 开头，接着是行数和顶点行数（顶点行在前）。所有数都是 LEB128 变长整数。
- 每行切成 token：一个字符串值、一个数，或它们之间连同键的文本（如 `,"line":`）。每个 token 是指向字符串表的编号，字符串表在文件里边写边建：0 带来一个新字符串（长度和字节），n 是第 n 个字符串。所以每个 ID、文件名、COPY 链、label 和键在一个文件里只写一次。
- 边的行按部件保存：label、两端的 ID 和 label、ID 里的 label 部分，以及其余属性的 token。它的 ID 和 APOC ID（其 FNV-1a 哈希）在读时重新生成。
- 读取就是拼接文件里的片段：JSON 行逐字节还原，不需要解析。测试比较由二进制和普通单元文件生成的 `graph.ndjson`，以及 `-j 1`、`4`、`32` 的全部输出。
- 每个单元文件由分析该单元的线程写出。`graph.ndjson` 和 `upsert.jsonl` 最多用 8 个线程读单元文件，按单元顺序写出。
- 单元的键和摘要在清单里：上层不打开单元文件就能决定解析哪些单元。
- 每个单元文件由写它或读它的线程压缩、解压。清单记下本次运行的单元文件怎样写：`"unit_files": {"form": "cgu", "compression": "gzip"}`，用 `--units-plain` 时为 `{"form": "jsonl", "compression": "none"}`；每个单元的 `file` 指出它自己的文件。
- 单元文件保存单元分析后、连接之前的行。CALL 在各单元中找不到程序的语句，在写 `graph.ndjson` 和 `upsert.jsonl` 时按清单里该单元的 `not_found` 加上 `not-found`，`parameter` 同样按 `unknown_parameters` 加上；不为此重写任何单元文件。
- 代码：`apps/cobaltite-cli/src/unit_file.rs`。

## 上层

`analyze --base <base>/manifest.json -o <upper>` 只解析键与底层不同的单元（以及 `not_found` 或 `unknown_parameters` 语句有变的单元），并用所有单元的摘要计算 links。输出：

- `changes.json`：`{"added":[...], "changed":[...], "removed":[...]}`，相对底层的单元列表，每项为 `{"unit":"src/payroll.cbl","programs":["program:PAYROLL"]}`；
- `delete.jsonl`：要删的东西，一行一条：
  - `{"type":"delete","unit":"src/payroll.cbl"}`：该单元的所有顶点，连同它们的边，每个变了或删除的单元一条；
  - `{"type":"delete","id":"<id>","label":"<label>"}`：已不存在或已变化的 links 边、links 顶点（`found: false` 的 `Program`），或已没有单元使用或已变化的共享顶点；
- `upsert.jsonl.gz`（`--compress none` 时为 `upsert.jsonl`），按[行格式](README.md#行格式)，顶点在前：
  - 每个新增或变了的单元的顶点和边；
  - 新的或变了的共享顶点和 links 顶点；
  - 新的或变了的 links，以及连到变了的单元顶点的每条 link（删除该单元顶点时它们也被删了）；
- `manifest.json`：应用上层之后的底层清单，`"layer": "upper"`，`"base"` 为底层清单的哈希，`"upsert": {"file": "upsert.jsonl.gz"}`；
- `apply.sql`，只在 `--apply-sql` 时写出：执行这两个文件的 ArcadeDB 脚本，每条语句一行，由 `upsert.jsonl.gz` 在多线程上生成、按顺序写出；
- `units/<unit>.cgu.gz`（或 `--units-plain` 时的 `.jsonl`）：在 `upsert.jsonl.gz` 里整单元写出的那些单元，与底层同样格式。

键与底层相同的单元不解析、不输出。CALL 的程序被删除的语句会带上 `not-found`，即使它自己的源文件没变；被调程序加回来时则去掉它。该单元算变了，但不重新解析：它的单元文件从底层复制，新的 `not_found` 和 `unknown_parameters` 写进清单。`manifest.json` 的 `analyzed` 列出本次解析的单元。输出目录要放在项目之外：项目里面的目录会改变键所包含的目录列表（copybook 目录和项目目录）。

应用上层：先 `delete.jsonl`，再 `upsert.jsonl`。变了的 links 保持原 ID，所以会替换底层里的那些边。

加 `--whole-callers` 时，有 link 变化的单元也整个作为 changed 输出，这样工具只需按程序替换。

加入或删除另一个文件时，一个单元的 id 可能改变（[程序的名字](README.md#程序的名字)）。这样的单元会重新解析，并像被编辑过的单元一样是 `changed`，所以 `changes.json` 的列表保持正确：

- 加入带第二个 `PROGRAM-ID. B` 的 `src/b2.cbl`：`src/b2.cbl` 是 added，`src/b.cbl` 是 changed，它的顶点随单元删除并重写为 `program:B@src/b.cbl`，它在 `changes.json` 里的条目列出这些 id；到 `program:B` 的 links 被删除，写出到两者的 links，带 `ambiguous`；
- 再删掉 `src/b2.cbl`：它是 removed，`src/b.cbl` 是 changed，变回 `program:B`，键与以前相同；
- 保持 `@<unit>` 不变的单元照常复用；
- 上层的键和程序 id 与用同样文件新写的底层相同。

## 控制级别

`analyze --level control` 写出除数据的到达定义（`Definitions` 顶点以及 `DEFINES_INTO` 和 `REACHES` 边，见[数据流](README.md#数据流)）之外的完整图：程序、节、段落、语句、基本块、`FLOWS_TO`、`PERFORMS`、数据项、`USES`、文件、表、列和调用。

- 在格式 11 里，`REACHES` 占完整图字节约 82%：在 1000 个程序的仓库上（[压缩与速度](speed.md#压缩与速度)），控制级别是 3,925.2 MB JSON lines、gzip 后 160.1 MB（12,496,267 行），而 `full` 是 21,975.8 MB 和 684.5 MB。默认 `-j` 的完整运行用 108.6 s、峰值内存 1,795 MB，单元文件 224.8 MB（`full` 为 413.6 MB）。
- 格式 12 每组写只写一次（[格式 12](speed.md#格式-12共享的到达定义集合)），所以 full 级别现在只比控制级别多花一点：8 个 10,000 行程序在 full 级别用 4.1 s 和 1.83 GB，在控制级别用 3.4 s 和 1.81 GB。

control 与 summary 级别根本不计算到达定义，而不是先建出再丢掉：8 个 10,000 行程序用 3.4 s 和 1.8 GB，原来是 7.6 s 和 4.8 GB，输出相同（[performance.md](../../execution/performance.md#control-与-summary-级别所用的时间2026-12-22)）。

schema 仍保留 `Definitions`、`DEFINES_INTO` 和 `REACHES` 类型及其索引。边的 ID（属性 `id`）与 full 级别相同。在 `graph.ndjson` 和 `upsert.jsonl` 里，边的 APOC id 是它在文件里的编号（`e1`、`e2`……），所以这些编号与 full 级别不同；单元文件保存边 ID 的 FNV-1a 哈希（[行格式](README.md#行格式)），两个级别相同。清单写 `"level": "control"`；其他级别的底层会被拒绝，控制级别的上层与其他级别一样可用。

## 摘要级别

`analyze --level summary` 为大仓库的全盘扫描写出项目的接口和程序骨架，而不是每条语句。在 1000 个程序的仓库上（[压缩与速度](speed.md#压缩与速度)），它是 118.5 MB JSON lines、gzip 后 6.7 MB，而 `full` 是 21,975.8 MB 和 684.5 MB。它写出：

- 顶点：`Program`、`Routine`、`Copybook`、`File`、`FileDescription`、`Table`、`Column`、`Container`、`Transaction`、`Section`、`Paragraph`，以及 `CALL` 和 `EXEC CICS` 的 `Statement`；
- 边：程序、节、段落之间的 `CONTAINS`（以及连到这些语句的），`COPIES`，到文件描述的 `DEFINES`，`ASSIGNED_TO`、`STARTS`、`CALLS`、`RUNS`；
- 没有其他语句、`BasicBlock`、`DataItem`、`REACHES`、`USES`、`PERFORMS`、`FLOWS_TO`、`READS`、`WRITES`、`PASSES`、`HAS_PART`、`REDEFINES`、`OVERLAPS`、`HAS_RECORD`。

单元文件保存摘要的行，上层的 `upsert.jsonl.gz` 也是同一级别。清单写 `"level": "summary"`；其他级别的底层会被拒绝。`-j` 是多少输出都相同。

## 下钻到单个程序

`analyze --project <dir> --program <name> -o <dir>` 写出 `full` 级别下某一个程序的图，供在 `summary` 或 `control` 级别扫完整个仓库后按需打开一个程序的索引工具使用。`<name>` 是它的 PROGRAM-ID，不区分大小写；嵌套程序写作 `OUTER/INNER`，也可以只写它自己的名字。输出是与 `analyze -o` 同样的底层：

- `units/` 只有该程序的单元（源文件）：它的全部程序（包括嵌套的和后面的）在 `full` 级别下，含语句、基本块、数据项和 `REACHES`；
- `graph.ndjson.gz`（`--compress none` 时为 `graph.ndjson`）包含该单元的行、它用到的共享顶点（copybook、文件、表、列、容器、事务），以及在本单元内连起来的 links：到同一单元的程序或运行时系统 `Routine` 的 `CALLS`（带 `Routine` 顶点）、它的数据项之间的 `PASSES`、`RUNS`；
- 不包含到其他单元程序的 links：调用其他单元程序的 `CALL` 在图中保留它的语句，但它的 `CALLS` 边、`PASSES` 边和对方程序的顶点不在这里（它们在 `summary` 或 `control` 图里）；不为它们生成 `found: false` 的 `Program`，这里的语句也没有 `not_found`；对同一单元的程序则有 `parameter`；
- `manifest.json` 是一个只有该单元的底层清单，带 `"program": "<NAME>"`（大写的 PROGRAM-ID）；`links.jsonl`、`shared.jsonl`、`schema.sql` 与底层相同，只是针对该单元。

只分析含有 `PROGRAM-ID` 和该名字的文件，所以一次下钻只生成一个单元的图；没有单元有这个程序、或不止一个单元有，都会报错；`--program` 不能与 `--base` 或 `--level control|summary` 同用。名字在不止一个单元里时，报错信息列出这些单元；`--program NAME@<unit>` 选那个单元的程序，id 按 [程序的名字](README.md#程序的名字)。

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
- [压缩与速度](speed.md#压缩与速度) 中的构建机，`-j 32`，负载平均值 8 到 20；每项用 `/usr/bin/time` 测一次（墙钟时间、最大常驻内存）；
- “另一个文件改过”：在 `PGM0001.pco` 的末尾加了一行注释。

| | `proj100` | 1000 个程序 |
|---|---:|---:|
| `analyze -o`（full） | 5.90 s，3,520 MB | |
| `--program PGM0000`，无缓存（每个文件都解析以取程序名） | 5.54 s，3,414 MB | 23.70 s，3,790 MB |
| `--program PGM0000`，缓存是最新的 | 2.31 s，1,436 MB | 3.24 s，1,549 MB |
| `--program PGM0000`，另一个文件改过 | 3.28 s，1,528 MB | 4.10 s，1,636 MB |
| 全量运行之后的 `--program PGM0000` | 2.33 s，1,436 MB | |
| 下钻的全部输出 | 0.51 MB | 0.50 MB |

下钻读取其他文件的程序名之前，在 `proj100` 上、按 [压缩与速度](speed.md#压缩与速度) 的设置：

| | `analyze -o`（full） | `--program PGM0000` |
|---|---:|---:|
| 墙钟时间（负载平均值） | 14.0 s（7） | 1.9 s（7） |
| 峰值内存 | 1,583 MB | 195 MB |
| `graph.ndjson.gz` | 68.06 MB | 0.67 MB |
| `units/` | 41.30 MB | 0.41 MB |
| `manifest.json` | 2.51 MB | 0.02 MB |
| 全部输出 | 112.3 MB | 1.13 MB |
