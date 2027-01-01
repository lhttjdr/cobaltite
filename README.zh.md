# Cobaltite

[English](README.md) · 简体中文 · [日本語](README.ja.md)

本文是英文版 [`README.md`](README.md) 的翻译，以英文版为准；译自提交 `78f4056`。

在命令行和桌面应用程序中读取、分析、执行和翻译 COBOL 程序。解析器最初是 [Koopa](https://sourceforge.net/projects/koopa/) 的 Rust 移植版，其余部分都构建于其上。

它是一个*孤岛*解析器：解析其文法认识的部分（“陆地”），跳过不认识的部分（“水”）。它可以读取单个源文件，不需要其拷贝簿或编译器，并且能处理嵌入的 SQL、CICS 和 DLI。

## 文档

全部文档按章节列在 [docs/zh/README.md](docs/zh/README.md) 中：使用 Cobaltite、面向 AI 代理和索引器的输出、执行、翻译、方言和证据。英文版目录见 [docs/README.md](docs/README.md)。

## 功能

### 解析

- 固定、自由、可变和 TANDEM（HP NonStop）格式，可生成语法树、XML，并支持 XPath 1.0 查询。
- 一套文法覆盖 IBM Enterprise COBOL、ILE、Micro Focus（包括托管代码）、GnuCOBOL、ACUCOBOL-GT、RM/COBOL、Fujitsu NetCOBOL、Hitachi COBOL2002、HP NonStop 和 ISO COBOL。
- 按要求展开 `COPY`（包括 `REPLACING`）、`REPLACE` 和 `EXEC SQL INCLUDE`，并遵循条件编译。
- 指出因文法不认识而不得不跳过的文本。
- 严格模式：对所选方言没有的语法发出警告。参见[方言](#方言)。
- 源程序可采用 UTF-8、GBK、Shift_JIS 及其他编码。

### 分析

- 记录布局：按 IBM Enterprise COBOL（默认）、Micro Focus、Fujitsu NetCOBOL、Hitachi COBOL2002、GnuCOBOL 或 RM/COBOL 的存储规则，给出每个数据项的偏移量和长度。
- 名称：每个数据名、文件名、节名和段落名所指的对象，以及哪些未定义或有歧义。
- 控制流：`PERFORM`、`GO TO`、顺序落入（fall through），以及永远不会执行的代码。
- 数据使用：数据项在哪里被赋值和使用，从未被使用的值，以及未赋值就被使用的数据项。
- 类型：按各编译器所接受的规则，找出类型或长度与其用法不符的数据项和常量。
- 程序间调用：`CALL` 的实参是否与被调程序的 `USING` 相符，`EXEC CICS LINK` 和 `XCTL` 的 `COMMAREA` 是否与其 `DFHCOMMAREA` 相符，以及被调程序如何使用它们。
- 执行程序（`cobaltite run`），按 IBM、Micro Focus、Hitachi COBOL2002、GnuCOBOL 或 COBOL 85 标准（`--dialect ISO:1985`）的规则，以及 RM/COBOL（`--dialect RM`）已知的规则，使用 ASCII 而非 EBCDIC 字符：算术运算、`STRING`、`UNSTRING`、`INSPECT`、`ACCEPT`、常用内部函数、可变长度的表、顺序文件、索引文件和相对文件、`SORT`、报表、给定源程序之间的 `CALL`，对 IBM 和 Micro Focus 而言用 COBOL 编写的类和方法，以及对 Micro Focus 而言的[用户函数](docs/zh/using/functions.md)（`FUNCTION-ID`）。[尚缺少](#进行中)的内容会被报告，此时什么都不执行；只有对缺少的[编译器库例程](docs/zh/using/library-routines.md)的 `CALL` 以警告给出，运行到达那里时结束。输入可以[在文件中描述](docs/zh/using/input/README.md)：`ACCEPT`、文件、参数、日期、不存在的程序的返回值，以及 `EXEC SQL` 的结果。
- 执行 COBOL 85 的[通信模块](docs/zh/execution/communication.md)（不适用于 IBM）：`RECEIVE`、`SEND` 和队列，也可以在同时运行的程序之间进行（`cobaltite mcs`）。
- 通过以这类输入[执行程序](docs/zh/using/input/README.md#查找动态-sql)来找出动态 SQL（`cobaltite sql`），并将其与程序本身给出的内容区分开来。
- 将程序翻译为 Java（`cobaltite java`），生成的代码便于阅读和维护：段落变成方法，组项变成类，注释得以保留。适用于计算、条件、循环、段落、文件、`SORT`、报表、`CALL` 和 `EXEC SQL`，按 IBM、Micro Focus、Hitachi COBOL2002、GnuCOBOL 或 COBOL 85 标准的规则；[支持的内容](docs/zh/dialects/compatibility/README.md#翻译为-java)。注释会指出程序可能丢失数位的地方。
- 用 LLVM 将程序编译为本机程序（`cobaltite compile`），其行为与 `cobaltite run` 相同：计算、条件、循环、段落、`CALL`、文件、`SORT`、报表，以及带输入描述的 `EXEC SQL` 和 `EXEC CICS`。不支持的内容会被拒绝（报错）；[支持的内容](docs/zh/dialects/compatibility/README.md#编译程序)和[工作原理](docs/zh/translation/native.md)。
- 用解释器运行 Micro Focus Unit Testing Framework 的单元测试（`cobaltite test`）：作为入口点的测试用例、设置和拆卸、断言，以及 `mfurun` 的文本报告和 JUnit 报告；[功能说明](docs/zh/execution/mfunit.md)。
- 把项目的调用、外部程序、缺失的拷贝簿和拷贝簿的使用者导出为 CSV（`cobaltite export`），并借助桌面应用程序的索引查找调用者、被调用者、两个程序之间的路径、使用某个表的程序，以及谁复制了某个拷贝簿（`cobaltite find`）；[各列的说明](docs/zh/dialects/compatibility/README.md#导出项目以及在其中查找)。
- 报告合法但可疑的代码（`cobaltite lint`，[规则](docs/zh/using/lint.md)），以及在不改变内容的前提下整理源程序的版面（`cobaltite format`，[formatter](docs/zh/using/formatter.md)）。
- 面向工具和 AI 代理：以 [JSON](docs/zh/using/json.md) 给出 `check`、`lint`、`run`、`test` 和 `rules` 的结果，并把项目的控制流和数据流写成供图数据库使用的 JSON lines（`cobaltite analyze`，[格式](docs/zh/ai/graph-export/README.md)）。
- 内置拷贝簿，涵盖 CICS、Db2、Pro\*COBOL、HiRDB、IBM MQ、OpenTP1、Micro Focus 的 Dialog System 和 Language Environment，供手头没有厂商拷贝簿时使用。项目自身的拷贝簿始终优先。SQL 预编译器需要选择：在 `cobaltite.toml` 中用 `sql`，或者用 `--sql`。

### 桌面应用程序

- 将文件夹作为项目打开，为其建议一个 `cobaltite.toml`，为所有程序建立索引，并在程序变化时重新索引。
- 项目概览：问题、被跳过的代码、缺失的拷贝簿、通过 XPath 自定义的列、导出为 CSV。
- 显示源程序，其中嵌入拷贝簿的文本，显示 COBOL 的列和区、大纲、语法树、记号和文法规则。
- 转到定义、引用、程序的调用者、拷贝簿的使用者，以及在整个项目中搜索名称。
- 记录布局、问题、XPath，以及控制流和数据流的图：文件、表、CICS 资源、IMS 段和程序。
- 提供英文、日文和中文界面；有浅色和深色主题。

### 在编辑器中

- 语言服务器 `cobaltite-lsp`：输入时显示问题、大纲、转到定义（也可以进入拷贝簿，以及从 `CALL` 转到被调程序）、悬停显示声明，以及名称和保留字的补全。项目中程序之间的调用会被检查。参见[语言服务器](#语言服务器)。

### 进行中

尚未完成，你手上的版本可能还没有：

- 执行程序：部分 `EXEC CICS` 和 DL/I、Micro Focus 和 GnuCOBOL 以外的屏幕、GnuCOBOL 的国家字符数据项和 Micro Focus 中带 `USAGE NATIONAL` 的数据项，以及部分内部函数尚不支持。全部内容见 [compatibility.md](docs/zh/dialects/compatibility/execution.md#执行程序)。
- 翻译为 Java 支持的更少，例如没有 `EXEC CICS`。

### 与 Java 版本的比较

| | Java Koopa | Cobaltite |
| --- | --- | --- |
| 孤岛解析器，文法在 `.kg` 文件中 | 是 | 是，修改文法后也无需编译 |
| 格式 | 固定、自由、可变 | 另有 TANDEM |
| `COPY`、`REPLACE`、`EXEC SQL INCLUDE` | 是 | 是 |
| 条件编译 | 否 | 是 |
| XML 和 XPath | 是；XPath 在 GUI 中 | 是，命令行中也可以 |
| 带大纲、语法树、批量概览和 CSV 的查看器 | 是 | 是 |
| 区分方言，严格模式 | 否 | 是 |
| 记录布局、名称、控制流、数据使用 | 否 | 是 |
| 内置拷贝簿 | 否 | 是 |
| 带索引、定义和引用的项目 | 否 | 是 |
| 调试窗口：记录下来的解析过程，包括文法跟踪和栈 | 是 | 否 |
| 解析器各部分的日志级别 | 是 | 否 |
| 从命令行用一个文件打开 GUI | 是，带选项 | 是；选项在 `cobaltite.toml` 中 |

结果与 Java 版本的结果做了比较，参见[测试](#测试)。

所有功能，以及各功能支持哪些内容、在哪里支持，列于 [compatibility.md](docs/zh/dialects/compatibility/README.md)。

### 可以信赖什么

无法确知的内容，例如因为缺少拷贝簿，会报告为不确定，而不是去猜测。布局遵循各编译器的文档；只有 GnuCOBOL 的布局与其编译器做过比较。有些厂商不允许这样做，参见[是哪些厂商](docs/zh/dialects/compatibility/README.md#不做比较的编译器)。对每种方言了解什么、来源何处，见[方言](#方言)。桌面应用程序只在 Windows 11 上运行过。

## 方言

无论选择哪种方言，所有方言的源程序都会被解析。所做的选择影响严格模式和记录布局：

| 方言（[版本](#版本)） | `--dialect` | 严格模式 | 保留字 | 记录布局 |
| --- | --- | --- | --- | --- |
| IBM Enterprise COBOL for z/OS | `IBM`（默认） | 是 | 是 | 是 |
| IBM ILE COBOL | `ILE` | 是 | 是 | 否 |
| Micro Focus | `MF` | 是 | 是 | 是 |
| GnuCOBOL | `GC` | 是 | 是 | 是，64 位 |
| ACUCOBOL-GT | `ACU` | 是 | 否 | 否 |
| RM/COBOL | `RM` | 是 | 否 | 是 |
| Fujitsu NetCOBOL | `FUJITSU`、`FUJITSU64` | 是 | 是 | 是，32 位和 64 位 |
| Hitachi COBOL2002 | `HITACHI`、`HITACHI64` | 是 | 否 | 是，32 位和 64 位 |
| HP NonStop COBOL | `TANDEM` | 是 | 是 | 否 |
| ISO 标准 COBOL | `ISO` | 是 | 是，至 2014 年版 | `ISO:1985`：同 GnuCOBOL |

Hitachi COBOL2002 的程序按已知的规则执行；带文件、`CALL` 或除法的程序被拒绝（[哪些可以运行](docs/zh/using/hitachi.md)）。

- **严格模式**只对已知某方言缺少的语法提出异议，因此没有警告并不能证明程序能够编译。对于只有 RM/COBOL 和 ACUCOBOL-GT 才有或才缺少的内容，所知甚少。
- **保留字**：严格模式是否也报告该方言保留的名称。
- **记录布局**：版本只有在其存储相关页面已核对过时才沿用其方言的存储规则：`MF:VC-2.1` 到 `MF:VC-2.3-U2`、`MF:VC-8.0` 到 `MF:VC-12.0`、`IBM:6.4` 和 `FUJITSU:10.2`（[dialect-versions.md](docs/zh/dialects/dialect-versions.md)）。因此 `--dialect MF:VC-2.3-U2` 不需要 `--rules`。`cobaltite layout`、`run` 和 `rules` 拒绝其他版本以及没有存储规则的方言（ILE、ACU、TANDEM、1985 之后的 ISO），消息会指明可提供规则的 `--rules`。此时 `cobaltite check` 使用最接近的规则：ACUCOBOL-GT 和 Micro Focus 的各级别使用 Micro Focus 的，Fujitsu 的各版本使用 Fujitsu 的，其他方言使用 IBM 的；对某个版本会警告这些规则不一定成立。
- 在项目（`cobaltite.toml`）和桌面应用程序中，`dialect` 选择记录布局，如果严格模式要用另一种方言，则由 `syntax` 选择该方言及其版本。版本也可以直接写在 `dialect` 中：`dialect = "MF:VC-2.3-U2"` 等同于 `dialect = "mf"` 加 `syntax = "MF:VC-2.3-U2"`（`ibm:` 和 `fujitsu:` 同理）。与命令行一样，`run` 会拒绝存储规则未知的版本，除非 `rules` 给出了规则。

### 超出通用 COBOL 的语法

以下是文法对各方言所认识的部分内容。其他方言可能也有其中一些：

| 方言 | 示例 |
| --- | --- |
| IBM Enterprise COBOL | `VOLATILE`、`POINTER-31` 和 `POINTER-32`、UTF-8 数据项（`PIC U`） |
| IBM ILE COBOL | `LIKE`、`INDICATORS`、用于显示的 `FORMAT` 和 `STARTING AT LINE`、空值映射、提交控制 |
| Micro Focus | 托管 COBOL：类、方法、枚举、`TRY`；`START ... WHILE LIKE` |
| GnuCOBOL | `SWITCH`、`CALL-CONVENTION`、`FLOAT-DECIMAL` 和 `FLOAT-BINARY` 数据项 |
| ACUCOBOL-GT | `DISPLAY MESSAGE BOX`、句柄、线程、`MASS-UPDATE` |
| Fujitsu NetCOBOL | `BASED-STORAGE` 和 `CONSTANT SECTION`、`P->X`、`CHARACTER TYPE`、`NC"..."` |
| Hitachi COBOL2002 | `WINDOW` 和 `SUBSCHEMA SECTION`、CSV 和 RDB 文件、OLE 对象、`ND"..."` |
| HP NonStop | TANDEM 格式、`RECEIVE-CONTROL`、`CHECKPOINT`、`EXTENDED-STORAGE SECTION`、`NATIVE-2`、`-4`、`-8` |

更多示例在 `crates/cobaltite-semantics/tests/understood` 中。

### SQL、CICS 和其他产品

| 产品 | 已知的内容 | 设置 |
| --- | --- | --- |
| CICS | `EXEC CICS`；EIB 字段和 `DFHCOMMAREA`；拷贝簿 `DFHAID`、`DFHBMSCA` | 无需设置 |
| Db2 for z/OS | `EXEC SQL`；带 `SQL TYPE IS` 的数据项；拷贝簿 `SQLCA`、`SQLDA` | `sql = "db2"` |
| Oracle Pro\*COBOL | `EXEC SQL`；`VARYING` 字符串；拷贝簿 `SQLCA`、`ORACA` | `sql = "oracle"` |
| Hitachi HiRDB | `EXEC SQL`；其预处理器添加的 SQLCA；拷贝簿 `SQLDA`、`SQLCSNA` | `sql = "hirdb"` |
| Micro Focus OpenESQL | `EXEC SQL` 及 OpenESQL 的语句；拷贝簿 `SQLCA` | `sql = "openesql"` |
| IBM MQ | 拷贝簿 `CMQV`、`CMQMD`、`CMQOD`、`CMQGMO`、`CMQPMO` 等；[对真实队列管理器的调用](docs/zh/execution/communication.md#ibm-mq模式-ibm-mq) | 拷贝簿无需设置；调用用输入描述中的 `[mq]` |
| Language Environment，COBOL 运行时 | 拷贝簿 `CEEIGZCT`、`IGZIGZCT` | 无需设置 |
| OpenTP1 | XATMI 和 TX 的拷贝簿，例如 `TPSTATUS` 和 `TXINFDEF`；`cobaltite run` 和编译后的程序中的 [`CALL` 接口](docs/zh/using/input/README.md#opentp1) | 拷贝簿无需设置；接口用输入描述中的 `[opentp1]` |
| Micro Focus Dialog System | 拷贝簿 `DS-CNTRL.MF`，以及用于字符模式的 `DS-CNTRL.ANS`。其屏幕不会被执行。 | 无需设置，或 `dialog-system` |
| Micro Focus Unit Testing Framework | 拷贝簿 `mfunit.cpy`，用于 `cobaltite test`（[mfunit.md](docs/zh/execution/mfunit.md)） | 无需设置 |

设置用于 `cobaltite.toml`。在命令行中是 `--sql`，拷贝簿在使用 `--preprocess` 时可用。它们依据厂商公开的文档编写，用于图形屏幕的 `DS-CNTRL.MF` 依据[一个程序的列表](reference/README.md)编写；项目自身文件夹中的拷贝簿始终优先。

### 版本

部分方言可以为严格模式选择版本，例如 `--dialect IBM:6.2`。不指定时为最新版本：

| 方言 | 版本 | 来源 |
| --- | --- | --- |
| ISO | `ISO:1985`、`ISO:2002`、`ISO:2014`、`ISO:2023` | 2014 年的草案；2023 年版的新功能列表，未与任何东西做过比较 |
| IBM Enterprise COBOL | `IBM:4.2`、`5.1`、`5.2`、`6.1`、`6.2`、`6.3`、`6.4` | 语言参考和迁移指南。各版本均包含其更新（PTF）所添加的内容 |
| Micro Focus | 产品，例如 `MF:NE-5.1`（Net Express）、`MF:SX-5.0`（Server Express）、`MF:VC-2.1` 至 `MF:VC-12.0`（Visual COBOL 和 Enterprise Developer），以及 `MF:LEVEL-1` 至 `MF:LEVEL-24`，即指令 `MFLEVEL` 的级别（[名称](docs/zh/using/versions.md)） | 保留字来自其手册和发行说明 |
| Fujitsu NetCOBOL | `FUJITSU:10.2`、`10.4`、`11`、`11.1`、`12`、`13` | V10.2 至 V12.2 的保留字和发行说明；V13 新增的内容未经核对 |

其他方言只有一套语法，根据其手册整理而成。手册对应哪些版本、哪些内容与编译器做过比较、各功能支持哪些内容，列于 [compatibility.md](docs/zh/dialects/compatibility/README.md)。各版本的发布时间见 [dialect-history.md](docs/zh/dialects/dialect-history.md)。

GnuCOBOL 的布局是 3.2 版在默认配置下的布局；`-std=ibm`、`-std=mf` 等选项会以其他大小存储二进制数据项。

## 命令行

构建需要 Rust 1.91.1 或更高版本。

```
cargo build --release -p cobaltite-cli

cobaltite parse PROG.CBL                       # syntax tree as XML
cobaltite query "//paragraphName" PROG.CBL     # XPath
cobaltite batch -r src/                        # statistics per file
cobaltite layout --preprocess -I copy PROG.CBL # record layouts
cobaltite check --preprocess -I copy PROG.CBL  # wrong names, dead code, unused values
cobaltite check -r src/                        # also calls between these programs
cobaltite flow --preprocess -I copy PROG.CBL   # PERFORM, GO TO, what falls through
cobaltite uses --preprocess -I copy PROG.CBL   # where data items are set and used
cobaltite sql --input in.toml PROG.CBL         # SQL which is put together, by executing it
cobaltite unknown -r src/                      # text the grammar does not know
cobaltite dialects -r src/                     # syntax which not all dialects have
cobaltite detect -r src/                       # for which compiler these were written
cobaltite lint -r src/                         # what is legal but doubtful
cobaltite format PROG.CBL                      # lay out, without changing what it says
cobaltite run --input in.toml PROG.CBL         # execute a program
cobaltite java -o out/ PROG.CBL                # translate to Java
cobaltite compile PROG.CBL -o prog             # native program, with clang
cobaltite analyze --project . -o graph/        # control flow and data flow as JSON lines
cobaltite rules --dialect MF --why run.quote   # where the value of a rule is from
cobaltite check --strict --dialect GC PROG.CBL # also what GnuCOBOL does not have
cobaltite check --strict --dialect ISO:1985 PROG.CBL # ... or the standard of 1985
cobaltite help                                 # all options
```

条件编译（`>>IF`、`$IF`）排除的行会被跳过；`-D NAME=VALUE` 定义其变量。制表位间隔 8 列，单词最长 63 个字符，除非 `--tab-length` 和 `--word-length` 另有指定；指定 `--dialect MF` 时制表位由 `SOURCETABSTOP` 决定，与之不同的 `--tab-length` 和任何 `--tab-stops` 都被拒绝。托管 COBOL 通常需要 `--format VARIABLE`，因为它的行会超过第 72 列。

`-I` 添加一个拷贝簿文件夹。在这些文件夹之前先查哪个文件夹取决于方言：默认方言 IBM 和 GnuCOBOL 查找当前文件夹，而不是程序的文件夹，所以请从程序所在的文件夹运行 Cobaltite，或者用 `-I` 加入该文件夹；Micro Focus 查找程序的文件夹。见 [副本在哪里查找](docs/zh/dialects/compatibility/sources.md#副本在哪里查找)。

## 桌面应用程序

用 [Tauri 2](https://tauri.app/) 构建；需要 Node.js 20 或更高版本。

```
cd apps/cobaltite-gui
npm install
npm run tauri dev      # run it
npm run bundle         # make installers, in target/release/bundle
```

`cobaltite-gui PROG.CBL` 打开一个文件及其项目，`cobaltite-gui <folder>` 打开一个文件夹。**Run**（F9）在窗口内的终端中执行当前显示的程序；这由 `cobaltite` 完成，安装程序会一并安装它。应用程序中的帮助按钮会解释其功能。这些功能与 Java 应用程序功能的对比列于 [gui-features.md](docs/zh/using/gui-features.md)。

## 语言服务器

```
cargo build --release -p cobaltite-lsp
```

这会生成 `target/release/cobaltite-lsp`，供支持 Language Server Protocol 的编辑器使用。编辑器启动它，并通过标准输入和输出与它通信。例如对于 Neovim 0.11 或更高版本：

```lua
vim.lsp.config("cobaltite", {
  cmd = { "/path/to/cobaltite-lsp" },
  filetypes = { "cobol" },
  root_markers = { "cobaltite.toml", ".git" },
})
vim.lsp.enable("cobaltite")
```

对于 VS Code，有一个启动它的扩展，位于 [apps/cobaltite-vscode](apps/cobaltite-vscode)。该扩展没有发布，需要按其中的说明打包和安装。

- 设置来自文件所在位置最近的 `cobaltite.toml`。没有该文件时，根据所打开文件夹中的文件推测设置，与应用程序中的做法相同。
- 拷贝簿中的问题显示在 `COPY` 语句处，并附有指向该问题的链接。
- 转到定义适用于数据、文件、节和段落，以及从 `COPY` 和 `EXEC SQL INCLUDE` 转到拷贝簿。从 `CALL` 中的字面量，或 `EXEC CICS LINK` 和 `XCTL` 中的字面量，可转到同一项目中的程序。
- 悬停在名称上时显示其声明：它是什么、层号和子句（`PICTURE`、`USAGE`、`OCCURS` 等）、已知时的偏移和长度，以及声明所在的文件和行，也包括拷贝簿中的声明。有歧义的名称显示其所有声明；由编译器、CICS 或 HiRDB 提供的名称显示已知的信息。
- 补全提供光标所在程序声明的名称（数据、条件名、索引、文件、节和段落），也包括其拷贝簿中的名称，以及该方言的保留字。
  - 只有解析器知道该方言的保留字表时才提供保留字（ISO 2023 没有）。Micro Focus 用其版本的表（`syntax = "MF:VC-11.0"`），按其 `MFLEVEL`。源程序之外的指令（`cobol.dir`、`cobaltite.toml` 中的 `directives`）会被考虑，包括 `ADDRSV`、`ADDSYN` 和 `MAKESYN` 添加的字；源程序中的指令（如 `$SET`）不考虑。
  - 在嵌套程序中，不提供包含它的程序的 `GLOBAL` 名称。
- 调用的检查方式与应用程序中相同。打开项目中的某个程序后，项目的其他程序会在后台读取，因此程序之间的错误会稍晚一些显示。已打开的程序以编辑器中的内容为准。
- 拷贝簿保存后，程序才能看到其改动。
- 修改后只重新解析改动所能影响的部分，但名称和控制流会针对整个文件重新求出。对 15,000 行的文件，总共约需一秒。

## 编译器规则

数据项占用多少存储，以及其他一些因编译器而异的规则，也记录在文件中。对于未内置的编译器或选项，编写一个 `.toml` 文件写明不同之处，并通过 `--rules <file>` 传入，或在 `cobaltite.toml` 中指定。命令 `probe` 会编写一些程序来探明你的编译器的规则，并根据这些程序显示的结果生成这样的文件。命令 `rules` 列出某方言的规则，以及每条规则是用编译器测得的、来自其手册的、来自手册所指标准的、仅仅是假定的，还是标准未作规定的；`rules --why <key>` 说明一条规则来自哪里。如何写自己的文件见 [rule-files.md](docs/zh/using/rule-files.md)，规则见 [semantic-rules.md](docs/zh/execution/semantic-rules.md)。

## 文法

文法是 `.kg` 文件，来自 Koopa，位于 [crates/cobaltite-grammars/kg](crates/cobaltite-grammars/kg)。内置文法在构建 Cobaltite 时预先处理；您自己的文件在运行时读取：要修改文法，复制该文件夹并用 `--grammars <folder>` 传入，或在应用程序中将其设为文法文件夹。无需编译。要添加一条语句或修改一条规则，只需一个扩展内置文法的小文件即可，参见 [semantic-rules.md](docs/zh/execution/semantic-rules.md#只修改文法的一部分)。

它们与 Koopa 自身截至 2026 年 10 月 31 日的文法保持同步（[4fa7939](https://github.com/krisds/koopa/commit/4fa7939)），另外修正了 [issue 8](https://github.com/krisds/koopa/issues/8)（`PROCEDURE DIVISION USING` 一条 `COPY` 语句）和 [issue 15](https://github.com/krisds/koopa/issues/15)（`XML GENERATE` 的短语，以及函数实参中的下标），以及 `crates/cobaltite-parser/tests/issues.rs` 中的问题。还添加了大量 Koopa 作为“水”跳过的语法；`crates/cobaltite-semantics/tests/understood` 中有其示例。各方言的语法取自其手册。只有 GnuCOBOL 的语法与编译器所接受的内容做过比较。

所有方言共用这套文法，无论哪种方言，所有内容都会被解析。文法标出并非所有方言都有的部分：在规则的某部分之前写 `%only(MF GC)` 或 `%except(IBM)`。`%except(ISO<2002)` 用于 2002 年标准引入的内容，`%except(ISO>=2002)` 用于该标准删除的内容。使用 `--strict` 时，所选方言没有的语法会被报告，属于其保留字的名称也会被报告（除 ACUCOBOL-GT、RM/COBOL、Hitachi 和 2023 年标准外，其余方言的保留字均已知）。这并不完整：没有标记的语法也可能在某些方言中缺失。

方言的名称在 `crates/cobaltite-grammars/src/dialects.rs` 中，IBM、Micro Focus、Fujitsu 和 ISO 的[版本](#版本)在 `crates/cobaltite-rules/releases` 中。

## 源代码编码

源程序按 UTF-8 读取。其他编码请传入 `--encoding`（`GBK`、`Shift_JIS`、`windows-1252` 等），或在应用程序的设置中选择编码。

## 架构

![全体架构图](docs/start/architecture.svg)

[docs/start/architecture.svg](docs/start/architecture.svg) 分六层展示整个系统：前端、解析、分析、执行与翻译、程序使用的子系统，以及替身：没有中间件和数据库时代替它们的 Cobaltite 组件。最下方的虚线区域是 Cobaltite 之外的部分：各种数据库。

- 解释器在没有真实中间件的情况下执行 `EXEC CICS`、IMS 的 DL/I、通信模块和 `EXEC SQL`。中间件本应返回的内容来自输入描述；SQL 也可以交给 Oracle 数据库，过程 SQL（Oracle 的 PL/SQL，以后还有 Db2 的 SQL PL 和 T-SQL）也可以交给 Cobaltite 对应语言的解释器：它代替数据库中执行该语言的引擎，并以真实的数据库核对。
- 实线箭头表示调用或使用，虚线箭头通向外部数据库。
- 灰色虚线框是已计划、尚未实现的模块：供 IDE 使用的调试器（DAP）、IMS TM、SQL PL 和 T-SQL 的解释器，以及 Db2。ODBC 只用于 OpenESQL，已实现一部分，需要 cargo feature `odbc`（[可执行的内容](docs/zh/using/input/openesql.md#通过-odbc-连接数据库)）。


## Crate

程序位于 [apps](apps)，构成它们的库位于 [crates](crates)。

| Crate | 内容 |
| --- | --- |
| `cobaltite-core` | 记号、源程序、树、解析机制 |
| `cobaltite-kg` | 读取 `.kg` 文法 |
| `cobaltite-grammars` | 文法 |
| `cobaltite-cobol` | COBOL 源格式、词法分析、文本替换 |
| `cobaltite-copybooks` | CICS、MQ、SQL 预编译器等的拷贝簿 |
| `cobaltite-parser` | 带预处理的 COBOL 解析器：作为库使用时从这里开始 |
| `cobaltite-xpath` | 语法树上的 XPath 1.0 |
| `cobaltite-mcs` | [通信模块](docs/zh/execution/communication.md)的消息队列，在单个进程中或作为服务 |
| `cobaltite-rules` | 编译器之间的不同之处，作为[规则文件](docs/zh/execution/semantic-rules.md) |
| `cobaltite-semantics` | 数据项、记录布局、名称解析 |
| `cobaltite-project` | 项目：`cobaltite.toml`，以及其程序的索引 |
| `cobaltite-lint` | `cobaltite lint` 的规则 |
| `cobaltite-graph` | `cobaltite analyze` 写出的控制流和数据流的图 |
| `cobaltite-description` | 程序的[输入描述](docs/zh/using/input/README.md) |
| `cobaltite-plsql`、`cobaltite-plsql-base` | PL/SQL 解释器，以及它与文法和数据库共用的部分 |
| `cobaltite-ir`、`cobaltite-interp`、`cobaltite-runtime` | 执行程序：中间表示、解释器、算术运算和 `MOVE` |
| `cobaltite-java` | 将程序翻译为 Java |
| `cobaltite-llvm`、`cobaltite-native` | 用 LLVM 编译程序，以及编译后程序的运行时 |
| `cobaltite-console` | 作为 `ACCEPT` 和 `DISPLAY` 屏幕的终端，用于 `cobaltite run` 和编译后的程序 |
| `cobaltite-stage` | 运行文法测试（`.stage` 文件） |
| `cobaltite-api`、`cobaltite-backend` | 桌面应用程序和语言服务器与之通信的部分 |
| `cobaltite-cli` | `cobaltite` 命令 |
| `cobaltite-terminal` | 在伪终端中运行程序，供桌面应用程序使用 |
| `cobaltite-gui` | 桌面应用程序 |
| `cobaltite-lsp` | 语言服务器 |
| `cobaltite-vscode` | VS Code 扩展，用 JavaScript 编写 |

## 测试

```
cargo test
COBALTITE_GOLDEN=full cargo test --release     # the whole COBOL 85 test suite
```

该测试套件中的程序也会被执行，其测试结果与表格做比较：参见 [nist.rs](apps/cobaltite-cli/tests/nist.rs)，以及[结果及失败的测试](docs/zh/dialects/compatibility/README.md#cobol-85-测试套件)。

测试中的程序还会以三种方式（`run`、`compile`、`java`）运行，并比较所有可见的结果：参见 [three_ways.rs](apps/cobaltite-cli/tests/three_ways.rs) 及其[设计](design/three-ways.md)（英文）。

许多测试将结果与 Java 版本做比较，需要其源代码：放在与本仓库相邻的 `koopa` 文件夹中，或放在 `KOOPA_JAVA` 指定的文件夹中。凡 Java 的结果属于缺陷之处，期望结果已作更正。Koopa 的文法测试在 `testdata/koopa` 中。

## 许可证

BSD，与解析器所源自的 Koopa 相同：参见 [LICENSE.md](LICENSE.md)。
