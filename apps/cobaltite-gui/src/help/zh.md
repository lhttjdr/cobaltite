# Cobaltite

Cobaltite 读取 COBOL 程序，展示其中的内容，并指出哪些部分没有识别。它只会向你的文件夹写入一个文件，即 `cobaltite.toml`，而且只在你保存时写入。

## 项目

点击**打开文件夹**（Ctrl+O，或把文件夹拖到窗口上）即可打开项目。Cobaltite 会为所有程序建立索引，文件改动后自动更新。如果文件夹里没有 `cobaltite.toml`，Cobaltite 会先检测一遍，再给出建议的设置。拖入单个文件，或在启动 `cobaltite-gui` 时指定文件，会连同离它最近且含有 `cobaltite.toml` 的上级文件夹一起打开；没有的话就打开文件所在的文件夹。

```toml
[project]
sources = ["src"]
exclude = ["src/old/**"]

[source]
format = "fixed"       # fixed、free、variable、tandem 或 auto
dialect = "ibm"        # 采用哪种存储规则：ibm、mf、fujitsu、fujitsu64、hitachi、hitachi64、gc、iso:1985；带版本时（如 "MF:VC-2.3-U2"）等同于该方言加 syntax = "MF:VC-2.3-U2"
strict = false         # true：对该编译器不支持的语法给出警告
syntax = ""            # strict 所用的方言与上面的 dialect 不同时填写：ISO:1985、IBM:6.2、MF:LEVEL-12、ACU 等
directives = []        # 仅用于 dialect = "mf"：与其命令行相同的指令，例如 ["IBMCOMP", "USE\"proj\""]
sql = "none"           # SQL 预编译器：none、oracle、db2、hirdb 或 openesql
precompiler-options = []  # 仅用于 sql = "oracle"：与其命令行相同的选项，例如 ["MODE=ANSI"]
encoding = "UTF-8"     # 或 GBK、Shift_JIS 等

[copybooks]
paths = ["copy", "../shared/copy"]

[[override]]           # 某些文件使用不同选项，以最后一条为准
files = "src/online/**"
format = "free"

[[column]]             # 概览中的额外列
title = "Paragraphs"
xpath = "count(//paragraph)"
```

路径相对于这个文件。**项目设置**页面提供了所有选项的表单。表单和文本会互相同步，注释保持不变。

方言显示在窗口底部。打开文件时，它是这个文件在设置中的方言，同时也会检测文件内容所属的方言：两者不同时会同时显示并加以标记。点击它可以选择另一个方言：它会写入 `cobaltite.toml`，对整个项目生效，文件会按它重新解析。由 `[[override]]` 指定了自己方言的文件仍保持原来的方言。

## 概览

每个程序占一行。色条表示程序从首行到末行的内容：跳过的代码为蓝色，问题为红色或黄色。点击标记可以跳转到对应位置，双击一行可以打开程序。右侧列出所选程序的问题、整个项目中跳过的语句，以及找不到的 copybook。

## 文件

- 源代码上方的**标尺**显示列号，竖线分隔 COBOL 的各个区：固定格式中第 1-6 列为序号区，第 7 列为指示区，第 8-11 列为 A 区，第 12-72 列为 B 区，第 73-80 列为标识区。右上角显示光标所在的行、列和区。制表符跳到下一个制表位，中文等全角字符占两列。自由格式没有分区，只显示列号。
- **copybook 的内容**显示在 COPY 或 EXEC SQL INCLUDE 语句下面，用紫色背景区分，嵌套的 copybook 颜色更深。左侧是 copybook 自己的行号，下划线标出由 REPLACING 替换的文字。点击标题可以收起或展开，超过 300 行的默认收起。按 Ctrl+P 可以隐藏全部内容。查找（Ctrl+F）只搜索文件本身。
- 设置 `sql = "oracle"`（Pro*COBOL）或 `sql = "db2"`（Db2 for z/OS）后，如果项目中没有 **SQLCA**、**ORACA**（Oracle）或 **SQLDA**（Db2），就使用内置版本，并标明“内置”。项目文件夹中的 copybook 始终优先。
- 设置 `sql = "hirdb"`（日立 HiRDB）后，含有 EXEC SQL 的程序可以直接识别 SQLCA 中的名称（`SQLCODE`、`SQLERRMC` 等），因为它们由预处理器自动展开。`SQLDA` 和 `SQLCSNA`，以及用于 64 位 UNIX 的 `SQLDA64` 和 `SQLCSNA64` 均已内置。
- 设置 `sql = "openesql"`（Micro Focus 的 OpenESQL）后，包含 **SQLCA** 的程序使用 OpenESQL 的内置版本，`cobaltite run` 用输入描述中的答案执行 OpenESQL 的语句。
- **CICS** 程序不需要设置。`DFHAID` 和 `DFHBMSCA` 同样有内置版本；含有 EXEC CICS 或复制了 `DFH…` copybook 的程序可以直接识别 EIB 字段（`EIBAID`、`EIBCALEN` 等）和 `DFHCOMMAREA`。
- **Language Environment** 的日期等服务（`CEEDAYS` 等）所用的返回码 `CEEIGZCT`，以及 COBOL 运行时的返回码 `IGZIGZCT` 均已内置。
- **IBM MQ** 程序同样不需要设置。内置了常量 `CMQV`，以及结构 `CMQMD`、`CMQOD`、`CMQGMO`、`CMQPMO`、`CMQTM`、`CMQTMC2`、`CMQDLH`（带初始值的 `…V` 和不带的 `…L`）。不包括 PCF 命令用的常量。
- 调用 Micro Focus **Dialog System** 的程序一般不需要设置。控制块 `DS-CNTRL.MF`，以及字符模式的 `DS-CNTRL.ANS` 均已内置。`DS-CNTRL.MF` 的字段在字符模式和图形画面下不同，按程序用到的名字（如 `DS-PANEL-NAME`）判断用哪一份；也可以在 `[source]` 下用 `dialog-system = "graphical"` 或 `"character"` 指定。
- **OpenTP1** 程序也不需要设置。XATMI 和 TX 接口的 copybook 有内置版本：`TPSTATUS`、`TPSVCDEF`、`TPSVCRET`、`TPTYPE`、`TXSTATUS`、`TXINFDEF`，以及结束服务程序的 `TPRETURN`。`DCTRN`、`DCRPC`、`DCMCF` 等 `DC…` 模板没有内置，因为各单位都要自己补全后才使用：请把它们所在的文件夹（或 OpenTP1 的 `examples/COBOL`）加入 copybook 文件夹。
- 蓝色背景的代码是**跳过**的代码，语法不认识它们。
- 点击**名称**可以查看它是什么、在哪里定义和使用，以及占用记录中的哪些字节。点击程序名或 CALL 可以查看它在哪里被调用，点击 COPY 语句可以查看哪些程序使用这个 copybook。
- **问题**列出发现的错误和警告。错误是确定的；警告可能是因为缺少 copybook，或者 Cobaltite 不认识某些语法。
- **布局**列出每个数据项的偏移和长度，单位为字节。`~` 表示偏移随 OCCURS DEPENDING ON 变化，`?` 表示无法确定，`!` 表示所依据的编译器规则只是假定的。
- **流程**以图形显示节和段落之间的控制流：PERFORM 向右，GO TO 和顺序进入下一段向下，执行不到的段落显示为灰色。点击段落或连线可跳到源代码；Ctrl+滚轮缩放，拖动背景平移，**放大**会暂时隐藏源代码。
- **数据流**以图形显示数据从哪里来、到哪里去：文件（包括报表的输出文件）、SQL 表、CICS 的文件、队列、容器和画面、IMS 的段、ACCEPT 和 DISPLAY，以及其他程序。只读取的在左边，其余在右边。**整个程序**把所有段落合并成一个框。被调用的程序在项目里时，连线的方向取决于它读取还是修改参数；无法得知时按双向画，鼠标停在连线上会有说明。动态 SQL 的表，会根据常量、MOVE、STRING 和集团项尽量推算。来自文件或输入的未知部分用 `?` 表示，例如 `ORDERS_?`；未知部分里也可能还有别的表。IMS 的段只取自 EXEC DLI，不包括对 CBLTDLI 的调用。
- **XPath** 用于查询语法树，例如 `//paragraph/paragraphName` 或 `count(//dataDescriptionEntry)`。

## 运行程序

点击**运行**（F9）即可执行当前显示的程序，规则取自项目设置中的方言，支持 `ibm`、`mf`、`gc` 和 `iso:1985`（COBOL 85 标准）。它调用的程序只要在项目里，并且能从源代码中得知名称（包括通过 MOVE 或 VALUE 给出的），就会一起载入。点击**停止**或按 Ctrl+C 可以结束程序。

- 程序在项目文件夹中运行，会真的读写其中的文件。可以用与 ASSIGN 后的名称同名的环境变量指定文件位置。
- ACCEPT 读取你在终端里输入的内容。结束输入时，Windows 上按 Ctrl+Z 再按回车，其他系统按 Ctrl+D。
- 如果有尚不支持的内容，程序不会执行，终端会列出所在位置，点击即可跳转。含有 EXEC SQL 的程序需要输入描述。EXEC CICS 无法执行。
- **运行**旁边的 **…** 用于设置选项，按文件保存：输入描述（即 `cobaltite run --input` 的 `.toml` 文件）或参数，以及运行时才知道名称的被调用程序。
- Ctrl+P 中的**翻译成 Java…**把程序及其调用的程序翻译成 Java。如果有尚不支持的内容，终端会列出，并且不会写入任何文件。
- **数据流**中的**执行以查找 SQL…**用你选择的每个输入描述各执行一次程序，并把它拼出的 SQL 所用的表以紫色加到图中。换用其他输入可能找到别的表。源代码改变后这些结果会消失。

## 快捷键

| | |
| --- | --- |
| 跳转到文件、名称或命令 | Ctrl+P |
| 打开文件夹 | Ctrl+O |
| 后退、前进 | Alt+←、Alt+→ |
| 转到定义 | F12 或 Ctrl+点击 |
| 查找、查找下一个 | Ctrl+F、F3 |
| 跳转到行 | Ctrl+L，或按 Ctrl+P 后输入行号 |
| XPath 查询 | Ctrl+K |
| 重新解析文件或重新索引项目 | F5 |
| 运行程序 | F9 |
