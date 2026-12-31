# 指令被拒绝时（Micro Focus）

本文是英文版 [`docs/using/directives.md`](../../using/directives.md) 的翻译，以英文版为准。

Cobaltite 因某个指令、因所设版本的指令没有某个值，因缺少一个手册未能确定其默认值的指令，或因有一个可能起作用的指令文件而拒绝程序时，应该修改或设置什么。

本文还说明：

- 因指令而改变长度的记录：[使用 `DIALECT"ACU"` 时的 `COMP-1` 组](#使用-dialectacu-时的-comp-1-组)；
- [使用 `FDCLEAR` 时 `WRITE` 之后的记录](#使用-fdclear-时-write-之后的记录)；
- 在[单独占一行的 `READY TRACE.`](#单独占一行的-ready-tracereset-trace-和-enter) 处结束的 `IF`。

以及 [`$IF` 和 `>>IF` 的条件](#if-和-if-的条件)：取手册所说的分支，或者被拒绝。

相关：[指令的效果](../dialects/compatibility/option-effects.md) · [各版本之间的差异](../dialects/dialect-versions.md) · [Micro Focus 的指令](input/README.md#micro-focus-的指令) · [文档目录](../README.md#文档目录)

**程序在运行之前被拒绝，其中任何部分都不会执行。** 带有代码 [`UDI007`](#没有-dbcs-的-pic-n-和-pic-g)、[`UDI073` 或 `UDI074`](#较晚版本才有的值) 的消息可以接受，程序随后带警告运行；[`INDD` 和 `OUTDD`](#大型机方言) 的文件的 `UDI030`、`UDI078` 和 `UDI079` 也可以接受，其中后两个在程序运行时才出现；同样在运行时才出现的 [`UDI084`](#使用-nativeebcdic-时字符的顺序) 也可以接受。其他情形不能用 `--unspecified` 的任何级别接受：手册对它们已有规定，或没有页面说明结果（[大型机方言](#大型机方言)），或者由你来选定文件（[多个文件夹](#含有多个文件夹的-cobdir)、[版本](#cobol-dir-and-cobopt-by-version)、[`directives.mf`](#directives-mf)）。

## 从消息到办法

| 消息中有 | 原因 | 怎么办 |
| --- | --- | --- |
| `…, a boolean data item after the variable-length table … in the same record, which ODOSLIDE does not allow` | 使用 `ODOSLIDE` 时表后面的数据项会移动，而布尔数据项不能移动 | [让布尔数据项单独成为一个记录](#odoslide-与布尔数据项) |
| `…, which is after the variable-length table … in the same record, as that holds the boolean data item …, which ODOSLIDE does not allow` | 表本身含有布尔数据项 | [让表后面的内容单独成为一个记录](#odoslide-与布尔数据项) |
| `…, a variable-length table after the boolean data item … in the same record, which ODOSLIDE does not allow` | 从 5.0 起，表也不能位于布尔数据项之后 | [让布尔数据项单独成为一个记录](#odoslide-与布尔数据项) |
| `not supported: the option SSRANGE"3", which came with Visual COBOL and Enterprise Developer 3.0 …` | 所设版本早于 3.0 | [设置版本，或去掉该值](#较晚版本才有的值) |
| `not supported: the option SSRANGE"2", as the list of values of SSRANGE up to 2.3 Update 2 has only 1 … (UDI073 …` | 没有页面说明所设版本是否有该值 | [设置版本、去掉该值，或接受 `UDI073`](#较晚版本才有的值) |
| `not supported: the option COMP-6"3", as the page of COMP-6 up to 4.0 has only 1 and 2 … (UDI074 …` | 没有页面说明所设版本是否有该值 | [设置版本、去掉该指令，或接受 `UDI074`](#较晚版本才有的值) |
| `… on UNIX the page of DBCS gives NODBCS as the default … give DBCS or NODBCS in the program … (UDI007 …` | 面向 UNIX 的程序使用 `PIC N`、`PIC G` 或 DBCS 字面量，却既没有 `DBCS` 也没有 `NODBCS` | [写上 `DBCS"3"`](#没有-dbcs-的-pic-n-和-pic-g) |
| `… the page of DBCS of … gives NODBCS as the default on every platform … give DBCS or NODBCS in the program … (UDI007 …` | 同上，版本为 2.1 至 4.0 或级别 8 至 10，在 Windows 上也一样；还有 Windows 上的级别 11 | [写上 `DBCS"3"`](#没有-dbcs-的-pic-n-和-pic-g) |
| `… the default of DBCS is DBCS"3" on Windows and NODBCS on UNIX …, and the rules do not tell the platform …` | 同上，并且没有告诉 Cobaltite 程序用于哪个系统 | [写上 `DBCS"3"`](#没有-dbcs-的-pic-n-和-pic-g)，或[设置平台](copybooks.md#设置平台) |
| `… DBCS"3" is not the default up to level 7 … give DBCS or NODBCS in the program, DBCS"3" if it is to have PIC N, PIC G and DBCS literals` | 同上，版本为级别 7 及以前，在 Windows 上也一样 | [写上 `DBCS"3"`](#没有-dbcs-的-pic-n-和-pic-g) |
| `… NODBCS is in effect, the default on UNIX at level 11 … give DBCS"3" in the program` | 同上，用于 UNIX，版本为 Server Express 2.0 或 2.2，那里的默认值是 `NODBCS` | [写上 `DBCS"3"`](#没有-dbcs-的-pic-n-和-pic-g) |
| `… at level 11 NODBCS is the default on UNIX …, and the rules do not tell the platform: give DBCS"3" in the program …` | 同上，版本为级别 11，并且没有告诉 Cobaltite 程序用于哪个系统。`DBCS"3"` 在两个系统上都不是默认值 | [写上 `DBCS"3"`](#没有-dbcs-的-pic-n-和-pic-g) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether cobol.dir is looked for in each of them …` | `COBDIR` 是一个列表，其中一个文件夹有 `etc/cobol.dir` | [把文件放到当前文件夹，或把 `COBDIR` 设为一个文件夹](#含有多个文件夹的-cobdir) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether cobopt is looked for in each of them …` | 同上，文件为 `etc/cobopt`，用于 UNIX | [把 `COBDIR` 设为一个文件夹](#含有多个文件夹的-cobdir) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether the file of directives … is looked for in each of them …` | `USE` 或 `DIRECTIVES` 指定的文件只在列表的某个文件夹中 | [把文件放到当前文件夹，或给出完整路径](#含有多个文件夹的-cobdir) |
| `not supported: … is there, but no version of Micro Focus is set, and up to 2.2 Update 1 the compiler looks for cobol.dir in the folder of COBDIR itself, later in its folder etc …` | `cobol.dir` 在 `COBDIR` 文件夹本身中，即较早的编译器查找之处，而没有设定版本 | [设定版本](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no page was found which tells whether this version looks for cobol.dir in the folder of COBDIR itself or in its folder etc: …` | 所设版本的手册没有找到 | [把文件放到当前文件夹](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but the page of 2.3 tells that cobol.dir is looked for in the folder of COBDIR itself, but those of 2.2 Update 2 and 2.3 Update 1 in its folder etc …` | 设定了 `MF:VC-2.3`，而 `etc` 中有 `cobol.dir` | [把起作用的文件放到当前文件夹](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no version of Micro Focus is set, and COBOL 3.2 reads cobopt in the folder of COBDIR itself, Server Express 4.0 SP2 and later ones in its folder etc …` | 用于 UNIX，`cobopt` 在 `COBDIR` 文件夹本身中，而没有设定版本 | [设定版本](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no page was found which tells whether this version reads cobopt in the folder of COBDIR itself or in its folder etc: …` | 用于 UNIX，所设版本的手册没有找到 | [用 `COBOPT` 指定文件](#cobol-dir-and-cobopt-by-version) |
| `not supported: … gives directives for …, but neither it nor one in a folder above is marked @root …` | `directives.mf` 有适用于该源程序的指令，而向上各级文件夹中没有一个文件标有 `@root` | [在最上层的文件中写上 `@root`](#directives-mf) |
| `not supported: …directives.mf, line …: …, or give the directives with --directives, …` | `directives.mf` 的某一行对该源程序起作用，而各页面没有说明它的含义 | [按消息所说的改写](#directives-mf) |
| `directives.mf gives … other directives than …: they are taken once for all the sources given …` | 一起给出的源程序匹配不同的模式 | [分开给出，或用项目](#directives-mf) |
| `not supported: … has the line …, but …, and no page tells what cob makes of that …` | 要在 COBCPY 中查找副本，而 `cobopt` 或 `COBOPT` 中最后的 `set COBCPY=…` 行含有 `$`、引号、空格或第二个变量 | [直接写出文件夹，每行一个变量](#cobol-dir-and-cobopt-by-version) |
| `not supported: … has the line …, and no page tells whether cob, which has read its files by then, reads others by the new value …` | `cobopt` 的某一行设置 `COBDIR` 或 `COBOPT` | [去掉该行，在环境中设置](#cobol-dir-and-cobopt-by-version) |
| `The environment variable COBOPT names a file with options of cob, …, which is not there …` | `COBOPT` 是一个路径，而该文件不存在 | [更正 `COBOPT`](#cobol-dir-and-cobopt-by-version) |
| `warning: … has the line …, so the folders of COBCPY are …, not those of …` | `cobopt` 或 `COBOPT` 为 COBCPY 设置的文件夹与 `--cobcpy` 或 `cobaltite.toml` 的不同，以该行为准 | [去掉两者之一](#cobol-dir-and-cobopt-by-version) |
| `not supported: the option COPYPATH…, with a : in its list, which parts the folders on UNIX alone …` | 只有用于 UNIX、并且从 10.0 起，冒号才分隔 `COPYPATH` 的文件夹 | [在文件夹之间写 `;`](../dialects/compatibility/sources.md#cobcpy-与-copypath)，或[设置平台](copybooks.md#设置平台) |
| `not supported: DISPLAY without UPON with OUTDD"SYSOUT 121 R", with which it writes to a file … (UDI030 …` | `DIALECT"ENTCOBOL"` 等大型机方言会设置 `OUTDD`：`DISPLAY` 因此写到文件，而不是终端；它们设置的记录如何排列，没有手册说明 | [在 `DIALECT` 后面写 `NOOUTDD`，或写文本行的 `OUTDD`](#大型机方言) |
| `not supported: ACCEPT AMOUNT at the end of the file SYSIN, which it reads by INDD … (UDI078 …`，或 `opening SYSIN …` | `DIALECT"ENTCOBOL"` 等大型机方言会设置 `INDD`：`ACCEPT` 因此读文件 `SYSIN`，而不是终端。该文件不存在，或者已经没有记录 | [提供该文件，或在 `DIALECT` 后面写 `NOINDD`](#大型机方言) |
| `not supported: a program with parameters with STICKY-LINKAGE without a value, which DIALECT"COBOL370" of this release sets … (UDI075 …` | 2.1 到 2.2 Update 1 中，部分大型机方言设置的 `STICKY-LINKAGE` 没有值 | [在 `DIALECT` 后面写 `STICKY-LINKAGE"1"` 或 `"2"`](#大型机方言) |
| `not supported: …, a level 78 constant with AND, OR, EXCLUSIVE OR or NOT beside another operator under LEVEL78-PREC …` | 使用 `LEVEL78-PREC` 时，没有页面说明 `AND` 和 `+` 哪个先算 | [用括号括住先算的部分](#使用-level78-prec-时-78-级的运算符) |
| `a subscript of … is …: with NOBOUND, what is behind a table is read only with NOBOUNDOPT too …` | 程序有 `NOBOUND` 或设定它的指令，而下标指到表之外 | [改正下标，或查看这些指令的作用](table-bounds.md) |
| `not supported: opening …, an indexed file, whose SELECT has IDXFORMAT"0" and this statement IDXFORMAT"3" …` | `IDXFORMAT` 或 `FILETYPE` 位于 `SELECT` 和 `OPEN` 之间 | [在 `SELECT` 之前设置](#程序中间的指令) |
| `not supported: opening …, an indexed file, whose SELECT has KEYCHECK and this statement NOKEYCHECK …` | `KEYCHECK` 或 `NOKEYCHECK` 位于 `SELECT` 和打开文件的语句之间 | [在 `SELECT` 之前设置](#程序中间的指令) |
| `not supported: … with SWITCH-TYPE"2", as … is used with SWITCH-TYPE"1": a program has one kind of switches here …` | `SWITCH-TYPE` 改成另一个值，而它前后都有语句使用开关；这里一个程序只有一种开关 | [放到第一条这种语句之前，或最后一条之后](#程序中间的指令) |
| `not supported: the option …, which is not before the first line of COBOL code …` | 该指令必须写在 `IDENTIFICATION DIVISION` 之前，即使它不改变任何结果 | [移动该行，或删除](#程序中间的指令) |
| `not supported: the option …, which is not before a program: its page lets it be in any $SET …` | 这里 `CASE`、`FLAG`、`FLAGAS`、`SAA`、`OOCTRL` 和 `P64` 对整个程序只有一个值。不改变设置的指令会被接受，例如在 `CASE` 为默认值（UNIX 上从级别 16 起，[程序名](program-names.md#the-default-on-unix)）的程序内写 `$SET CASE` | 如果它是给整个程序的，[在程序之前设置](#程序中间的指令)。在 UNIX 上从级别 16 起 `CASE` 为默认值时，程序之前或程序之外设置的 `NOCASE` 胜过默认值 |
| `not supported: …, a COMP-6 item of 11 digits or more with COMP-6"1" …` | 这样的数据项之前有一个空字节，而没有页面说明它在表中、文件记录中或该数据项重定义另一种数据项时是否计入 | 如果数据是压缩十进制，去掉 `COMP-6"1"`；否则把数据项放进一个组：`05 T OCCURS 2.`，其中 `10 A PIC 9(11) COMP-6.` |
| `not supported: …, with SYNCHRONIZED and MFSYNC"4", as its page has only the boundaries of items of 2, 4 and 8 bytes …` | 带 `SYNC` 的数据项是别的大小，例如 3 个字节 | 让该项为 2、4 或 8 个字节，或去掉 `SYNC`：`NOMFSYNC` 对所有项有同样的作用 |
| `not supported: …, with SYNCHRONIZED and ACUSYNC, … (UDI081 …` | 使用 `ACUSYNC` 时，没有页面说明超过 8 字节的项的边界，也没有说明 `MFSYNC` 的值更小时、或所重定义的项不在该边界上时的边界 | [写 `MFSYNC"8"`，或把填充写成一个项](#使用-acusync-时的-sync) |
| `not supported: … as a number here, as … (UDI083 …` | `b""` 字面量默认是数，没有页面说明它有几位 | [写 `BINLIT"BOOLEAN"`，或先传送给数字项](#二进制字面量与-binlit) |
| `not supported: the order of … and … with NATIVE"EBCDIC", as no page gives … one place … (UDI084 …` | 在 EBCDIC 的顺序中没有位置的字符（例如 `[` 或汉字）决定比较或排序的结果 | [接受 `UDI084`，或采用 ASCII 的顺序](#使用-nativeebcdic-时字符的顺序) |
| `not supported: the order of characters of …, which is …, with NATIVE"EBCDIC": only STANDARD-1, STANDARD-2 and ASCII are done with it so far; …` | 与 `NATIVE"EBCDIC"` 一起，用字母表规定字符的顺序，或在 `CODE-SET` 中使用字母表 | [按消息所说的修改](#使用-nativeebcdic-时字符的顺序) |
| `not supported: the … with NATIVE"EBCDIC", as its … goes by the native order …` | 类中有 `THRU` 或编号，或者符号字符没有 `IN` | [写出字符，或 ASCII 中的编号](#使用-nativeebcdic-时字符的顺序) |
| `the special register CURRENT-DATE is "valid only as the sending area of a MOVE statement" …` | 该寄存器不是 `MOVE` 的发送项 | [把它传送给一个项，再使用该项](#特殊寄存器-current-date) |
| `not supported: the special register CURRENT-DATE with the directive CURRENT-DATE"MMDDYYYY" … (UDI082 …` | Server Express 2.0 和 2.2 的年份是四位，没有页面说明这 8 个字符 | [使用 `FUNCTION CURRENT-DATE`](#特殊寄存器-current-date) |
| `not supported: CALL of …, the word of PROGRAM-ID which IDENTIFIERLEN"30" cuts to … (UDI080 …` | `PROGRAM-ID` 的字比有效长度长，因此被截断；字面量或数据项的内容不截断 | [用截断后的名称调用程序](#比-identifierlen-长的名称) |
| `not supported: the word …, of which only … count with IDENTIFIERLEN"…": the last of them is within a character …` | 含有多字节字符（例如汉字）的名称比有效长度长，而界限落在某个字符中间 | [缩短名称，或设置更大的 `IDENTIFIERLEN`](#比-identifierlen-长的名称) |

## ODOSLIDE 与布尔数据项

**受影响的程序使用 `ODOSLIDE`，并且有一个记录同时含有可变长表（`OCCURS … DEPENDING ON`）和布尔数据项（`PIC 1`）。** 没有 `ODOSLIDE`（默认）时，这样的记录可以接受。下面的程序被拒绝：

```cobol
      $SET ODOSLIDE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 2.
       01 ORDER-REC.
          05 ITEM-CODE OCCURS 1 TO 3 DEPENDING ON N PIC X.
          05 IS-PAID PIC 1.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite run --dialect MF FLAGS.cbl
```

```
not supported: IS-PAID, a boolean data item after the variable-length table ITEM-CODE in the same record, which ODOSLIDE does not allow (GUID-653C3E8B; HRCDRHCDIR4N from 5.0 on)
```

- **适用于所有版本的办法：** 把布尔数据项移出该记录，单独成为一个记录：

```cobol
       01 PAID-REC.
          05 IS-PAID PIC 1.
```

- **4.0 及更早的版本**：布尔数据项也可以放在同一记录中的表之前。从 5.0 起，以及使用不带版本的 `MF` 时，这样也被拒绝。
- **不用 `ODOSLIDE`：** 如果程序不需要表后面的数据项移动，请去掉该指令，或者写

```
      $SET NOODOSLIDE
```

  这时每个数据项都位于元素个数最多时的位置。记录的布局会因此改变：如果该记录要写入文件，或传给需要较短记录的程序，请不要这样做。

## 可变长表之后的计数项

**`DEPENDING ON` 后面的数据项必须有固定位置：不能在同一记录中另一个可变长表之后，也不能在它自己的表的开头与记录末尾之间。** 下面的程序可以运行，`check` 会报告这一点：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOTES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ITEMS-USED PIC 9 VALUE 2.
       01 ORDER-REC.
          05 ITEM-CODE PIC X OCCURS 1 TO 3 DEPENDING ON ITEMS-USED.
          05 NOTES-USED PIC 9 VALUE 1.
          05 NOTE-CODE PIC X OCCURS 1 TO 4 DEPENDING ON NOTES-USED.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite check --dialect MF NOTES.cbl
```

```
uncertain: NOTES-USED, a number of occurrences, must not follow ITEM-CODE, which has an OCCURS DEPENDING ON itself (HRLHLHPDF40F, general rule 3)
```

- **没有 `ODOSLIDE`（默认）时**，该数据项不移动。程序照常运行，`check` 的退出码与没有这条消息时相同。
- **有 `ODOSLIDE` 时**（包括由 `ODOOSVS` 设置），该数据项随前面的元素个数移动。程序在运行前被拒绝，文字相同，即使没有语句使用该表。以前这样的程序有时可以运行，但 `NOTES-USED` 显示为空格而不是 `1`，因为读取的位置与它的值所在的位置不同。
- **计数项在它自己的表之后时**，文字不同，例如 `NOTES-USED, the number of occurrences of NOTE-CODE, must not be between the start of NOTE-CODE and the end of its record (HRLHLHPDF40F, data-name-1 of OCCURS)`。处理方式相同。
- **解决方法：** 把计数项移到记录中第一个可变长表之前，或者放进单独的记录。前一种做法会改变记录的布局，使用该记录的文件和程序也要一起修改。

## 较晚版本才有的值

**受影响的情形是：所设的版本早于该值出现的版本。** 不带版本的 `dialect = "mf"` 或 `--dialect MF` 接受此表中的所有值。

| 值 | 从何时起接受 | 更早的版本 |
| --- | --- | --- |
| `SSRANGE"3"` | 引入它的 3.0（级别 19） | 拒绝 |
| `SSRANGE"2"` | 3.0（级别 19） | 拒绝，或作为 `UDI073` 接受 |
| `COMP-6"3"` | 2.2 Update 2，以及级别 18 | 拒绝，或作为 `UDI074` 接受 |
| `FP-ROUNDING"COBOL370"` | 5.0（级别 20） | 拒绝：到 4.0 为止它的名称是 `"COB370"` |
| `FP-ROUNDING"ISO2002"` | 2.2 Update 2（级别 18） | 拒绝：去掉该指令，效果相同 |
| `FP-ROUNDING"ENTCOBOL"`、`"MVS"`、`"OS390"` | 级别 12 | 拒绝：改写为 `"VSC2"`，舍入方式相同 |

下面的程序被拒绝，因为 `SSRANGE"3"` 是在 2.3 Update 2 之后引入的：

```cobol
      $SET SSRANGE"3"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(5) VALUE "abcde".
       01 L PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           DISPLAY X(1:L)
           STOP RUN.
```

```
cobaltite run --dialect MF:VC-2.3-U2 PART.cbl
```

- **如果你的编译器接受该值，** 说明版本设得太低。请在 `cobaltite.toml` 中或命令行上设置实际使用的版本：

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-3.0"
rules = ["MF"]
```

```
cobaltite run --project . PART.cbl
cobaltite run --dialect MF:VC-3.0 --rules MF PART.cbl
```

  `rules = ["MF"]` 和 `--rules MF` 指定存储规则，即该方言的规则。对存储页面未读过的版本（如 3.0、4.0 和 5.0），`run` 都要求指定。

- **如果版本正确，而值是 `"3"`，** 说明你的编译器没有该值。请去掉该值：

```
      $SET SSRANGE
```

  只有 `SSRANGE"3"` 允许运行时长度为 0；取其他值时，程序在该处停止。这些值还检查什么：[SSRANGE](#ssrange)。对 Micro Focus，如果下标中函数的参数是延伸到 `LINKAGE` 数据项之后的部分，并且语句可能改变它，也会停止：[应该怎么写](move-subscripts.md#a-part-behind-the-end-of-its-item)。
- **对于更早版本中的 `SSRANGE"2"` 和 `COMP-6"3"`，** 没有页面说明编译器是否有该值。在 Cobaltite 中，`SSRANGE"2"` 的效果与从 3.0 起相同，`COMP-6"3"` 按 2.2 Update 2 处理：没有符号的压缩十进制。所以请去掉该值或该指令，或者为一条命令或整个项目接受该点：

```
cobaltite run --dialect MF:VC-2.3-U2 --unspecified UDI073=unguaranteed PART.cbl
```

```toml
[unspecified]
rules = { UDI073 = "unguaranteed", UDI074 = "unguaranteed" }
```

  接受该点后，不能保证该版本的 Micro Focus 编译器接受该值。

**`FP-ROUNDING"COB370"` 只在级别 11 到 4.0 之间被接受。** 从 5.0 起，以及不带版本时，它被拒绝，因为该指令的页面改为 `"COBOL370"`（HRCDRHCDIR8R）。下面的程序被拒绝：

```cobol
      $SET FP-ROUNDING"COB370"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ROUND.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           COMPUTE N = +7.6E0
           DISPLAY N
           STOP RUN.
```

```
cobaltite run --dialect MF ROUND.cbl
```

- **使用 5.0 或更高版本时，** 请写 `FP-ROUNDING"COBOL370"`。这时程序显示 `008`。
- **使用 2.1 到 4.0 时，** 保留原名并设置版本，例如 `--dialect MF:VC-4.0 --rules MF`。结果相同。

## SSRANGE

**对 Micro Focus，`L(1:N)` 可以超出连接节的数据项 `L`，直到实参所在的 01 级末尾。** 旧结果：运行在数据项末尾结束。新结果：程序继续使用其后的字节。受影响的是把参数描述得比调用方传递的更短的被调程序，手册的例子就是这样（HRLHLHEXAM04）：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER.
          05 CODE-1 PIC X VALUE "A".
          05 NAME-1 PIC X(6) VALUE "TANAKA".
       01 N PIC 9(4) COMP-5 VALUE 7.
       PROCEDURE DIVISION.
           CALL "SHOW" USING CUSTOMER N
           STOP RUN.
       END PROGRAM PARTS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 FIRST-BYTE PIC X.
       01 N PIC 9(4) COMP-5.
       PROCEDURE DIVISION USING FIRST-BYTE N.
           DISPLAY FIRST-BYTE(1:N)
           EXIT PROGRAM.
       END PROGRAM SHOW.
```

```
cobaltite run --dialect MF PARTS.cbl
```

```
ATANAKA
```

- **需要旧结果时，** 请给出 `SSRANGE"2"` 或 `"3"`（HRCDRHCDIR6Q）：

```
      $SET SSRANGE"2"
```

```
FIRST-BYTE(1:7) is not within its 1 characters
```

- **超出实参的 01 级时，运行结束，** 此前不读也不写任何内容。`N` 为 8 时：

```
FIRST-BYTE goes up to byte 8, but the program was called with something of 7 bytes
```

- **不带值的 `SSRANGE`** 从 3.0 起检查末尾，与 `"2"` 相同。更早时与 `"1"` 相同，只检查起始位置和长度是否为正。
- **字面量**，如 `FIRST-BYTE(1:7)`，是警告（`DAT014`；旧结果：错误），只有使用 `SSRANGE"2"` 或 `"3"` 时才是错误。
- **其他节的数据项，以及过程节的参数**（`P SECTION (REFERENCE H AS TD)`），在数据项末尾结束运行；其他方言也是如此。
- **首部中 `RETURNING` 的数据项**就是 `CALL` 中 `RETURNING` 之后的数据项（HRLHLHDPF602），所以对它的部分引用可以延伸到后者所在的记录。旧结果：运行以 `RESULT(1:7) is not within its 1 characters` 结束。新结果（`run`、编译后的程序和 Java 都一样）：程序填满该记录。这里用 `SSRANGE"2"` 也得到旧结果。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GETS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER.
          05 CODE-1 PIC X VALUE "A".
          05 NAME-1 PIC X(6) VALUE "TANAKA".
       01 N PIC 9(4) COMP-5 VALUE 7.
       PROCEDURE DIVISION.
           CALL "FILLS" USING N RETURNING CODE-1
           DISPLAY CUSTOMER
           STOP RUN.
       END PROGRAM GETS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. FILLS.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9(4) COMP-5.
       01 RESULT PIC X.
       PROCEDURE DIVISION USING N RETURNING RESULT.
           MOVE "BSUZUKI" TO RESULT(1:N)
           EXIT PROGRAM.
       END PROGRAM FILLS.
```

```
cobaltite run --dialect MF GETS.cbl
```

```
BSUZUKI
```

- **`CALL … USING BY CONTENT L(1:N)`**：`N` 是数据项时，副本最多只有该项的字节，超出该项的部分会让运行结束。用字面量时，副本与该部分一样长。
- **`cobaltite java`：** 请把被调程序和调用方一起翻译。单独翻译时，它得到与数据项一样长的副本，引用在那里停止：尚未支持。这样的部分作为参数传递、而其后的字节少于被调用方的参数时，运行在 `CALL` 处结束。
- **`cobaltite analyze`** 在这样的语句、交出存储的语句（如 `CALL`）和该存储的其他数据项的 `unknown` 中写出 `linkage-memory`。`check` 和 `lint` 在[关于这些数据项的提示](unused-values.md#提示中的附加说明传给程序的存储)后说明可能经由哪里到达它们。

## 含有多个文件夹的 COBDIR

**如果 `COBDIR` 是文件夹的列表，其中之一有指令文件，而且该文件会起作用，命令就被拒绝。** 文件夹之间用 `:` 或 `;` 分隔。这些文件是 `etc/cobol.dir`、UNIX 上的 `etc/cobopt`，以及 `USE` 和 `DIRECTIVES` 指定的文件。Micro Focus 的页面对它们只讲一个文件夹，所以 Cobaltite 无法知道你的编译器是否读取该文件。不给出指令的文件不起作用：空文件、只有注释的文件，或只有 `set COBPATH=…`、`cobextn: …` 之类行的 `cobopt`。如果列表中没有文件夹含有起作用的文件，则一切照旧。

有文件 `/opt/app/etc/cobol.dir` 时，这个程序被拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HELLO.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
export COBDIR=/opt/cobol:/opt/app
cobaltite run --dialect MF HELLO.cbl
```

```
not supported: COBDIR has several paths, /opt/cobol:/opt/app, and there is /opt/app/etc/cobol.dir, but no page tells whether cobol.dir is looked for in each of them
```

- **`cobol.dir`，如果你的编译器读取它：** 把它复制到当前文件夹；使用 `--project` 时复制到项目的文件夹。Cobaltite 先在那里找，`COBDIR` 可以不变：

```
cp /opt/app/etc/cobol.dir .
```

- **`cobol.dir`，如果你的编译器不读取它：** 给出 `NOCOBOLDIR`，写在命令行上，或在 `cobaltite.toml` 的 `[source]` 下写 `directives = ["NOCOBOLDIR"]`：

```
cobaltite run --dialect MF --directives NOCOBOLDIR HELLO.cbl
```

- **`cobopt`：** 为 Cobaltite 把 `COBDIR` 设为一个文件夹，即你的编译器读取其 `etc/cobopt` 的那个。此后不再查找其他文件夹：如果你的编译器读取其中某个文件夹的 `cobol.dir` 或 `cobsql.dir`，先按上面的方法把它复制到当前文件夹：

```
export COBDIR=/opt/app
```

- **`USE` 或 `DIRECTIVES` 指定的文件：** 把它放到当前文件夹，或给出完整路径。

<a id="cobol-dir-and-cobopt-by-version"></a>
## 各版本的 cobol.dir 和 cobopt

**`COBDIR` 的哪个文件夹中的 `cobol.dir` 起作用取决于版本，所以请设定你编译所用的版本。** 当前文件夹始终优先。

| 版本 | `cobol.dir` | `cobopt`（UNIX） |
| --- | --- | --- |
| COBOL 3.2 | `$COBDIR` | `$COBDIR` |
| Server Express 4.0 SP2 至 5.1；2.1、2.2、2.2 Update 1、2.3 | `$COBDIR` | `$COBDIR/etc` |
| 2.2 Update 2、2.3 Update 1 及以后 | `$COBDIR/etc` | `$COBDIR/etc` |
| 2.1 之前的其他版本 | 没有找到页面：两处的文件都被拒绝 | 到 Server Express 4.0 SP1 为止相同 |

没有设定版本时，按最新版本处理，另一处的文件被拒绝。使用 `MF:VC-2.3` 时，`$COBDIR/etc` 中的 `cobol.dir` 也被拒绝，因为 2.3 前后的版本都在那里查找。有文件 `/opt/microfocus/cobol.dir` 时，下面的命令被拒绝：

```
export COBDIR=/opt/microfocus
cobaltite run --dialect MF HELLO.cbl
```

- **设定版本**，这里是 Server Express 5.0。在 `cobaltite.toml` 中，于 `[source]` 下写 `dialect = "MF:SX-5.0"` 和 `rules = ["MF"]`：

```
cobaltite run --dialect MF:SX-5.0 --rules MF HELLO.cbl
```

- **对 `MF:VC-2.3` 以及没有找到页面的版本，** 把你的编译器读取的 `cobol.dir` 放到当前文件夹；使用 `--project` 时放到项目的文件夹。只有在它不读取任何 `cobol.dir` 时才给出 `NOCOBOLDIR`：那样两个文件都不读取。
- **对没有找到页面的版本的 `cobopt`，** 先把你的编译器读取的 `cobol.dir` 和 `cobsql.dir` 放到当前文件夹，因为此后不再到原来的 `COBDIR` 中查找它们。然后把 `COBOPT` 设为它读取的 `cobopt` 的路径（如果它读取的话），并把 `COBDIR` 设为没有这些文件的文件夹。如果 `COBOPT` 已有选项，把它们写在该文件副本的末尾，并指定这个副本。这里的 `unix.toml` 是[用于 UNIX 的规则文件](#没有-dbcs-的-pic-n-和-pic-g)：

```
export COBOPT=/opt/microfocus/cobopt
export COBDIR=/opt/empty
cobaltite run --dialect MF:SX-2.2 --rules unix.toml HELLO.cbl
```

`COBOPT` 要么是选项，如 `-C TRUNC`，要么是含有这种选项的文件的路径（相对于当前文件夹），如 `COBOPT=temp/options`。如果没有该文件，Cobaltite 会说明，并且什么都不执行。

**`cobopt` 或 `COBOPT` 中的 `set COBCPY=…` 行在 UNIX 上给出 COBCPY 的文件夹**，取代 `--cobcpy` 和 `cobaltite.toml` 的 `cobcpy`，因为 `cob` 为编译器设置该变量。文件夹不同时会给出警告。以最后一个这样的行为准：

```
set COBCPY=/u/app/copy:/u/shared/copy
```

- 请直接写出文件夹，并且每行只写一个变量：含有 `$HOME`、引号、空格或第二个变量的行被拒绝，因为没有页面说明 `cob` 如何处理它。只有当 COBCPY 之前的文件夹中都没有该副本时，它才使 `COPY` 停止；使用 `COPYPATH` 或 `COPYSEARCH"RM"` 时，或后面另有一行设置 COBCPY 时，则不会。
  - 对 2.1 之前的版本，以及使用 `COPYSEARCH"RM-EXPANDED"` 时，只有第一个文件夹中的副本才算数：即程序所在的文件夹，使用 `COPYSEARCH"RM-EXPANDED"` 时则是当前文件夹。`-I` 或 `paths` 中的副本此时也被拒绝，因为没有页面说明它们是否在 COBCPY 之前。
  - Cobaltite 看不到这种行的文件夹中有什么。如果在它们之前的文件夹中有 `CUSTREC.cpy`，而它们之中有 `CUSTREC.cbl`，则直接取前者而没有消息；知道文件夹时，两者并存会被拒绝。要检查这一点，请直接写出文件夹。
- 在 shell 中设置 `COBOPT` 时请用双引号，如 `export COBOPT="set COBCPY=$HOME/copy"`：shell 会代入 `$HOME` 的值。用单引号时 `$` 原样保留，该行被拒绝。
- 设置 `COBDIR` 或 `COBOPT` 的行被拒绝，除非环境中的值相同。请去掉该行，在环境中设置该变量。含有 `$`、引号或空格的值总是被拒绝。
- 在那里设置的变量，在 `USE"$name"` 或 `directives.mf` 用到它时也起作用。其他变量，如 `COBPATH` 和 `LANG`，在 Cobaltite 中不改变任何东西。

<a id="directives-mf"></a>
## directives.mf

**Cobaltite 像 9.0 起的 Visual COBOL 和 Enterprise Developer 那样读取 `directives.mf`。** 其中的指令在 `cobol.dir` 之后、`cobopt` 和 `--directives` 之前起作用。9.0 之前的版本不读取它；不带版本的 `MF` 读取。下面这个文件把 `TRUNC` 给予扩展名为 `.cbl` 的所有源程序：

```
@root
[*.cbl]
trunc
```

- **文件夹：** 当前文件夹（使用 `--project` 时是项目的文件夹）及其上级文件夹，直到标有 `@root` 的文件。源程序所在的文件夹不算。最上层文件的指令在先，所以离当前文件夹最近的优先。
- **模式：** 与 `.editorconfig` 相同，须含扩展名，并区分文件名的大小写。`[*.cbl]` 匹配其下所有文件夹中的文件，`[sql/*.cbl]` 只匹配该文件旁边的 `sql` 中的文件。每个指令各占一行。
- **变量：** `${root.dir}`、`${directives.dir}`、`${source.path}`、`${source.dir}`、`${source.basename}`、`${source.name}`、`${source.ext}`、`${env.NAME}`、`${os.ds}` 和 `${os.ps}`。文件夹以分隔符结尾，例如 `copypath(${root.dir}cpy)`。最后两个需要平台（[设置平台](copybooks.md#设置平台)）。
- **一个命令中的多个源程序** 须有相同的指令。其他的请分开给出，或者使用项目，在项目中每个源程序有自己的指令。

**配置**（从 11.0 起，以及不带版本的 `MF`）是最后一个 `directives.mf` 所在文件夹中的文件 `directives.NAME.mf`。`MFCROW_CONFIG` 指定它们时（如 `debug` 或 `debug,64`），它们在 `directives.mf` 之后起作用；有多个时，第一个名称优先。名称之间写逗号，不加空格。例如文件 `directives.debug.mf`：

```
[*.cbl]
constant DEBUG (1)
```

```
export MFCROW_CONFIG=debug
cobaltite run --dialect MF HELLO.cbl
```

**在各页面没有说明编译器如何处理的地方，命令被拒绝，但只在对你的源程序有影响时。** 消息给出文件、行号，以及应当改写成什么：

| 文件中 | 请写 |
| --- | --- |
| 向上各级的文件都没有 `@root` | 在最上层文件的第一行写 `@root` |
| `@root` 在模式之后 | 把 `@root` 放在第一行 |
| 其他带 `@` 的词，如 `@other` 或 `@ROOT` | 去掉它，或写成 `@root` |
| 第一个模式之前的指令 | 在它上面写一个模式，如 `[*.cbl]` |
| 一行两个指令 | 每个指令各占一行 |
| 模式没有扩展名，或含有 `\`、`{1..3}` 之类的数字范围，或花括号中只有一个名称 | 名称本身，文件夹之间用 `/` |
| `[a-c]`，而源程序名在该处是 `b` 或 `-`：`.editorconfig` 把它当作这三个字符，shell 则当作范围 | 每个字符，如 `[abc]` |
| 9.0 中指令之后的注释 | 让注释单独占一行 |
| 源程序不在该文件的文件夹之下 | 在源程序的文件夹或其上级文件夹中启动 Cobaltite |
| 配置在最后一个 `directives.mf` 的上级文件夹中，或用于 9.0 或 10.0 | 把文件放在最后一个 `directives.mf` 旁边；设置版本 |
| 没有设置的 `${env.NAME}` | 设置该变量 |

- **如果你不能修改该文件，** 用 `--directives` 或 `cobaltite.toml` 的 `directives` 给出其中适用于你的源程序的指令，并用 `MFCROW_DISABLE` 关掉该文件：

```
export MFCROW_DISABLE=Y
cobaltite run --dialect MF --directives TRUNC HELLO.cbl
```

## 没有 DBCS 的 PIC N 和 PIC G

**受影响的程序使用 `PIC N`、`PIC G` 或 DBCS 字面量（`N"…"`、`G"…"`），却既没有 `DBCS` 也没有 `NODBCS`。请写上 `DBCS"3"`，这个问题就不再出现。** Micro Focus 的页面互相矛盾：`DBCS` 的页面给出的默认值是 `NODBCS`，而默认方言 `DIALECT"MF"` 设置 `DBCS"3"`。在级别 8 至 10 以及 Windows 上的级别 11 中，这样设置的是 `MF` 的默认值。在 UNIX 上的级别 11 中，各页面一致给出 `NODBCS`。所以在 Windows 上，2.1 至 4.0 以及级别 11 及以前的所有版本中，含有这些数据项的程序也需要该指令。程序中写 `DBCS"3"` 适用于所有版本。

| 版本 | 用于 UNIX | 用于 Windows |
| --- | --- | --- |
| 级别 7 及以前 | 拒绝，不能接受 | 拒绝，不能接受 |
| 级别 8 至 10（COBOL 3.2、Object COBOL 4.1） | 拒绝，或作为 `UDI007` 接受 | 拒绝，或作为 `UDI007` 接受 |
| 级别 11（Server Express 2.0 和 2.2、Net Express 3.0 和 3.1） | `NODBCS`：拒绝，不能接受 | 拒绝，或作为 `UDI007` 接受 |
| 级别 12 至 15 | 拒绝，或作为 `UDI007` 接受 | `DBCS"3"` |
| 2.1 至 4.0（级别 16 至 19） | 拒绝，或作为 `UDI007` 接受 | 拒绝，或作为 `UDI007` 接受 |
| 从 5.0 起，以及不带版本的 `MF` | 拒绝，或作为 `UDI007` 接受 | `DBCS"3"` |

使用 `unix.toml`（[用于 UNIX 的规则文件](copybooks.md#设置平台)）时，下面的程序被拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUST-NAME PIC N(4) VALUE SPACES.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```toml
format = 1
name = "unix-mf"
extends = ["MF"]
platform = "unix"
```

```
cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml NAMES.cbl
```

- **办法：** 在程序前面写上该指令：

```
      $SET DBCS"3"
```

  或者在 `cobaltite.toml` 中为整个项目设置：

```toml
[source]
dialect = "mf"
encoding = "Shift_JIS"
rules = ["unix.toml"]
directives = ['DBCS"3"']
```

- **`NODBCS` 也能解决这个问题，** 但它不适合含有这些数据项的程序：Cobaltite 随后会以 `NODBCS is in effect` 拒绝它们，因为没有页面说明没有 `DBCS` 时它们是什么。
- **构建中的 `DBCS`：** 如果编译器从指令文件或命令行得到它，请把同样的指令也给 Cobaltite。
- **还需要编码：** `Shift_JIS` 或 `EUC-JP`，因为 DBCS 空格和字面量的字节都取决于它。
- **如果不想改动程序，** 可以接受该点。程序随后以 `DBCS"3"` 运行并给出警告，但不能保证你的编译器也这样做：

```
cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml --unspecified UDI007=unguaranteed NAMES.cbl
```

## 大型机方言

**使用 `DIALECT"ENTCOBOL"`、`"OS390"`、`"COBOL370"` 到 `"COBOL372"`、`"VSC23"` 或 `"VSC24"` 时，如果 `DISPLAY` 和 `ACCEPT` 要用终端，请在 `DIALECT` 后面写 `NOINDD NOOUTDD`。** 这些方言会设置 `INDD` 和 `OUTDD`，使这两种语句改用文件。Cobaltite 会读 `ACCEPT` 的文件，也会为 `DISPLAY` 写文本行；但这些方言从 2.2 Update 2 起为它设置的 121 字节的记录会被拒绝，因为没有手册说明其排列。下面的程序会被拒绝：

```cobol
      $SET DIALECT"ENTCOBOL"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BALANCE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(5) VALUE -120.
       PROCEDURE DIVISION.
           DISPLAY "AMOUNT " AMOUNT
           STOP RUN.
```

```
cobaltite run --dialect MF BALANCE.cbl
```

- **解决办法：** 按这个顺序写指令，因为 `DIALECT` 写在后面时会重新设置这两项：

```
      $SET DIALECT"ENTCOBOL" NOINDD NOOUTDD
```

```
AMOUNT 0012}
```

- **`DISPLAY` 写文件：** 要写文本行，在 `DIALECT` 后面写 `OUTDD"list.txt 132 L"`。之后每个不带 `UPON` 或带 `UPON SYSOUT` 的 `DISPLAY` 在文件已有内容后面写一行，超过 132 个字符的文本在下一行继续。文本行需要[设置平台](copybooks.md#设置平台)。从 2.1 到 2.2 Update 1，这些方言自己就设置这样的行，写到文件 `SYSOUT`。要写 121 字节的 EBCDIC 记录，用 `--unspecified UDI030=unguaranteed`：每条记录最多有 120 个字符的文本，后面是空格。
- **最后一个 `DISPLAY … WITH NO ADVANCING`** 写到该文件、后面再没有其他 `DISPLAY` 时，运行在结束处以错误停止（`UDI079`）。请再用一个 `DISPLAY` 结束该行，或用 `--unspecified UDI079=unguaranteed`，这时文本成为最后一行。消息中有未写入文件的文本，运行因其他原因停止时也一样。
- **使用 Object COBOL 4.1**（`MF:OC-4.1`）时，比 `OUTDD` 或 `INDD` 的记录长的文本或输入行会失去其余部分。从 Net Express 3.0 和 Server Express 2.0 起，`DISPLAY` 在下一行继续，`ACCEPT` 则使运行停止：请在指令中给出最长一行的长度，如 `INDD"cards.txt 200 L"`。COBOL 3.2 及更早的级别没有这两个指令，会拒绝它们：在那里请去掉它们。
- **使用 `RM` 时的 `EXIT PROGRAM`** 在使用这些文件的程序中被拒绝，因为没有手册说明它是否关闭这些文件。在被调用的程序中请写不关闭任何文件的 `GOBACK`，或写 `NOINDD NOOUTDD`。
- **从文件 `ACCEPT`：** 没有 `NOINDD` 时，不带 `FROM` 或 `FROM SYSIN` 的 `ACCEPT` 读文件 `SYSIN` 的下一条记录，与大型机相同。用这些方言时，每条记录为 80 字节的 EBCDIC，记录之间没有任何分隔；在 2.1 到 2.2 Update 1 中则是最多 80 个字符的一行文本。该文件与其他外部文件一样查找，例如通过环境变量 `dd_SYSIN`。要用别的文件或文本行，请在 `DIALECT` 后面写 `INDD"cards.txt 80 L"`，在 2.1 到 2.2 Update 1 中写 `INDD"cards.txt"`。文本行在这里同样需要设置平台。在文件末尾执行 `ACCEPT` 会使运行停止（`UDI078`）：请用程序认识的一条记录结束输入，或使用 `--unspecified UDI078=unguaranteed`，此时该项保持原值。
- **无需改动的情况：** 程序只有 `DISPLAY … UPON CONSOLE`，以及 `ACCEPT … FROM CONSOLE`、`DATE` 等。它们不使用这些文件。
- **符号在最后一位数字里：** 从 4.0 起，这些方言的 `DISPLAY` 这样显示负数：`}` 是带负号的 0，`J` 到 `R` 是 1 到 9。要把符号显示在前面，请加上 `DISPSIGN"SEP"`：

```
      $SET DIALECT"ENTCOBOL" NOINDD NOOUTDD DISPSIGN"SEP"
```

```
AMOUNT -00120
```

- **从 11.0 起 `DISPSIGN"ROCKET"`** 显示符号的方式与没有大型机方言时相同，[取决于数据描述](numbers.md#display-signs)：`PIC S9(5)` 为 `00120-`，带 `SIGN LEADING` 或为 `COMP-3` 时为 `-00120`。
- **`DISPSIGN` 本身在三种情况下被拒绝。** 4.0 之前没有这个指令：请删掉它。这时 `DISPLAY` 单独显示符号；只有在 3.0，`USAGE DISPLAY` 的数[按存储的字符显示](numbers.md#30-版与大型机方言)；带符号的 `COMP-3` 在这些版本中都被拒绝（[`UDT078`](numbers.md#使用大型机指令时的-comp-3)）。从 4.0 起它必须带值：请写 `"COMPAT"` 或 `"SEP"`。`"ROCKET"` 在 11.0 之前被拒绝。
- **数据是 EBCDIC，** 程序写出的文件也是。要用 ASCII 数据，请在 `DIALECT` 后面写 `CHARSET"ASCII"`。这时 `DISPLAY` 带符号的数（包括 `COMP`、`COMP-3` 和 `COMP-5`）还需要 `SIGN"EBCDIC"`、`DISPSIGN"SEP"`，或从 11.0 起的 `DISPSIGN"ROCKET"`，否则会被拒绝（`UDI076`）。4.0 之前都不需要；带符号的 `COMP-3` [在那里被拒绝](numbers.md#使用大型机指令时的-comp-3)。
- **2.1 到 2.2 Update 1：** `COBOL370` 到 `COBOL372`、`VSC23` 和 `VSC24` 设置的 `STICKY-LINKAGE` 缺少必需的值。带参数的程序会被拒绝，直到在 `DIALECT` 后面写上 `STICKY-LINKAGE"1"` 或 `"2"`。两者的区别在于调用方省略的参数。
- **`cobaltite java`** 不支持这些方言设定的全部内容。在 `DIALECT` 后面写 `CHARSET"ASCII" NOMAPNAME TRUNC` 时可以翻译，但程序的行为会改变：数据是 ASCII，`COMP` 按 PICTURE 截断。有 `DECLARATIVES`、`ENTRY` 或带参数的节的程序还需要 `PERFORM-TYPE"MF"`：`PERFORM` 的结束方式随之与 `DIALECT"MF"` 相同。用 `"ENTCOBOL"` 和 `"OS390"` 时还要写 `ARITHMETIC"VSC2"`：数字和中间结果的限制随之为 18 位，而不是 31 位。从 4.0 起，`DISPLAY` 带符号的数还需要 `DISPSIGN"SEP"`，或从 11.0 起的 `DISPSIGN"ROCKET"`（符号为 `SEPARATE` 时除外），因为 `SIGN"EBCDIC"` 不翻译；也可以先把它 `MOVE` 到 `PIC -(5)9` 这样的项，再显示该项。固定格式的 `$SET` 行到第 72 列为止，所以请分成两行：

```
      $SET DIALECT"ENTCOBOL" CHARSET"ASCII" NOMAPNAME
      $SET TRUNC ARITHMETIC"VSC2" NOINDD NOOUTDD
```

- **还不能运行：** `OSVS`、`DOSVS`、`VSC21`、`VSC22` 和 `MVS`，以及 2.1 之前的所有这些方言。见[各版本的差异](../dialects/dialect-versions.md)。

## 使用 DIALECT"ACU" 时的 COMP-1 组

**如果程序有 `DIALECT"ACU"` 或 `COMP1"BINARY"`，并且有带 `COMP-1` 的组，组中的数据项带有 `PICTURE`，就会受影响。程序不会被拒绝：这些数据项无论图形如何，都是两个字节并带符号。** 自身带有 `USAGE` 的数据项保持自己的用法。`DIALECT"ACU"` 会设定 `COMP1"BINARY"`。`DIALECT"RM"` 也会设定，但带有它的程序尚不能运行，只能分析。下面的程序显示其记录的长度，是 4。没有该指令时是 8，因为每个数据项都是四个字节的浮点数：

```cobol
      $SET DIALECT"ACU" DISPLAY"CONSOLE"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTALS COMP-1.
          05 SOLD PIC 9(8) VALUE 1234.
          05 RETURNED PIC 9(8) VALUE 7.
       PROCEDURE DIVISION.
           DISPLAY LENGTH OF TOTALS
           STOP RUN.
```

```
cobaltite run --dialect MF COUNTS.cbl
```

```
000000004
```

- **要检查什么：** 如果记录会写入文件或传给另一个程序，请检查记录的长度。数据项与 `S9(4) COMP` 一样，容纳 -9999 到 9999 的数，因此图形中的八位数字放不下。
- **如果要让图形起作用，** 从组中去掉 `COMP-1`，把它写在需要它的数据项上。记录就有 10 个字节：

```cobol
       01 TOTALS.
          05 SOLD PIC 9(8) VALUE 1234.
          05 RETURNED PIC 9(8) COMP-1 VALUE 7.
```

## 使用 LEVEL78-PREC 时 78 级的运算符

**程序使用 `LEVEL78-PREC`（11.0 起），并且某个 78 级的值中 `AND`、`OR`、`EXCLUSIVE OR` 或 `NOT` 与 `+` 等另一种运算符并列时，会受影响。** 该指令让算术按通常的次序进行：先 `**`，再 `*` 和 `/`，再 `+` 和 `-`，然后是 `B-AND`、`B-XOR`、`B-OR`。因此 `6 + 5 * 12` 是 66，而不是 132。没有页面说明另外四个排在哪里。下面的程序被拒绝：

```cobol
      $SET LEVEL78-PREC
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MASKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 PAGE-LINES VALUE 6 + 5 * 12.
       78 FLAG-MASK  VALUE 6 AND 3 + 1.
       PROCEDURE DIVISION.
           DISPLAY PAGE-LINES ' ' FLAG-MASK
           STOP RUN.
```

```
cobaltite run --dialect MF:VC-11.0 MASKS.cbl
```

```
not supported: FLAG-MASK, a level 78 constant with AND, OR, EXCLUSIVE OR or NOT beside another operator under LEVEL78-PREC, and no page tells which of them comes first (chq1747658133654): put parentheses around the part which comes first, and around NOT with the operator before it, as in (a AND NOT b) AND c
```

- **解决办法：** 用括号括住要先算的部分。程序随后显示：

```cobol
       78 FLAG-MASK  VALUE (6 AND 3) + 1.
```

```
66 3
```

- **`NOT` 的操作数后面还有运算符时**也会被拒绝，如 `6 AND NOT 3 AND 5`：`NOT` 可以只作用于 `3`，也可以作用于 `3 AND 5`。请写成 `(6 AND NOT 3) AND 5`。
- **不使用该指令时**（默认），所有运算符从左到右计算，程序会被接受，`PAGE-LINES` 则为 132。要让某一行之后的常量这样计算，请写

```
      $SET NOLEVEL78-PREC
```

## 使用 NOBOUND 时表之外的下标

**哪些下标会使运行结束，见[超出表的下标](table-bounds.md)，那里也说明谁受影响、该怎么做。** `NOCHECK` 和大型机方言（如 `DIALECT"ENTCOBOL"`）也设定 `NOBOUND`；需要恢复检查时，在 `DIALECT` 后面写 `BOUND`。

## 程序中间的指令

**页面允许出现在任何位置的指令从其 `$SET` 起有效，在程序之内也是：** `RESTRICT-GOTO` 对其后的语句有效，`IDXFORMAT` 对其后的 `SELECT` 子句有效，`RDW` 对其后的 `FD` 条目有效（[列表](../dialects/compatibility/option-effects.md)）。有两种情形没有页面说明，因此被拒绝：索引文件的 `SELECT` 和 `OPEN` 的格式不同，或一个有 `KEYCHECK` 而另一个有 `NOKEYCHECK`。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT ORDERS ASSIGN "orders.dat"
               ORGANIZATION INDEXED RECORD KEY ORDER-NO.
      $SET IDXFORMAT"3"
       DATA DIVISION.
       FILE SECTION.
       FD ORDERS.
       01 ORDER-REC.
          05 ORDER-NO PIC 9(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT ORDERS
           CLOSE ORDERS
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite run --dialect MF ORDERS.cbl
```

```
not supported: opening ORDERS, an indexed file, whose SELECT has IDXFORMAT"0" and this statement IDXFORMAT"3", as no page tells which of them counts (HRCDRHCDIR3N, HRCDRHCDIR37): set it before the SELECT
```

- **办法：** 如果指令是给该文件的，把它移到 `SELECT` 之前。Cobaltite 只有格式 `"0"` 和 `"8"`，所以在那里使用别的格式时 `OPEN` 也被拒绝。如果它是给其他文件的，在那些 `SELECT` 之后重新设置 `IDXFORMAT"0"`：

```
      $SET IDXFORMAT"0"
```

- **`KEYCHECK` 影响谁：** 在索引文件的 `SELECT` 和 `OPEN` 之间有 `$SET NOKEYCHECK` 或 `KEYCHECK` 的程序。它在 `OPEN` 处停止；把指令移到 `SELECT` 之前。
- **在程序之内尚未支持：** `CASE`、`FLAG`、`FLAGAS`、`SAA`、`OOCTRL` 和 `P64`；位于两条使用开关的语句之间的 `SWITCH-TYPE`。写在程序内但不改变设置的指令会被接受，例如在 `CASE` 为默认值（UNIX 上从级别 16 起，[程序名](program-names.md#the-default-on-unix)）时写 `$SET CASE`；在那里写 `$SET NOCASE` 会改变默认值并被拒绝：请在程序之前或在程序之外设置 `NOCASE`，例如在 `cobol.dir`、`cobaltite.toml` 或 `--directives` 中。

**`REMAINDER` 和 `SWITCH-TYPE` 与其他指令一样，从其 `$SET` 处起生效**（HRCDRHCDIR96、HRCDRHCDIR6V）：每条 `DIVIDE` 按源程序中它之前的最后一个 `REMAINDER` 计算。程序把这两个指令之一写在第一条语句之后，以前会被拒绝，现在可以运行。`SWITCH-TYPE` 改成另一个值，而它前后都有语句使用开关时，仍然拒绝。请把 `$SET` 放到第一条这种语句之前，或最后一条之后。

**每条 `READ` 按它之前的最后一个 `RETRYLOCK` 或 `NORETRYLOCK` 执行**（HRCDRHCDIR5P）；被包含的程序读取外层程序所描述的 `GLOBAL` 文件时，其中的 `READ` 也是如此。整个源程序只有一种设定的程序不受影响。记录已被另一个文件锁定时，受影响的是：

| 程序 | 早期 Cobaltite | 现在 | 怎么做 |
| --- | --- | --- | --- |
| 同一文件的两条 `READ` 语句之间有 `RETRYLOCK`；各程序的 `RETRYLOCK` 设定不同的 `EXTERNAL` 文件，且同一路径上还打开了第二个文件 | 在运行之前或在 `CALL` 处被拒绝 | 可以运行，每条 `READ` 按自己的设定 | 无需处理 |
| 被包含的程序读取 `GLOBAL` 文件；`RETRYLOCK` 写在被包含的程序之前，而外层程序之前没有 | `READ` 得到 9/068 | 它会等待；如果持有锁的是同一个运行中的文件，运行停止 | 在被包含的程序之前写 `$SET NORETRYLOCK` |
| 相反的情况：`RETRYLOCK` 在最前面，`NORETRYLOCK` 在被包含的程序之前 | `READ` 等待，或运行停止 | 9/068 | 在被包含的程序之前写 `$SET RETRYLOCK` |

下面 `SHOWS` 中的 `READ` 等待的记录由这个运行自己锁定，所以运行停止：

```cobol
      $SET RETRYLOCK
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCK.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CHANGES ASSIGN "stock.dat" ORGANIZATION SEQUENTIAL
               LOCK MODE IS AUTOMATIC FILE STATUS IS S1.
           SELECT LISTING ASSIGN "stock.dat" ORGANIZATION SEQUENTIAL
               LOCK MODE IS AUTOMATIC FILE STATUS IS S2.
       DATA DIVISION.
       FILE SECTION.
       FD CHANGES.
       01 CHANGED PIC X(3).
       FD LISTING GLOBAL.
       01 LISTED PIC X(3).
       WORKING-STORAGE SECTION.
       01 S1 PIC XX.
       01 S2 PIC XX GLOBAL.
       PROCEDURE DIVISION.
           OPEN OUTPUT CHANGES
           MOVE "nut" TO CHANGED
           WRITE CHANGED
           CLOSE CHANGES
           OPEN I-O CHANGES LISTING
           READ CHANGES
           CALL "SHOWS"
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWS.
       PROCEDURE DIVISION.
           READ LISTING
           IF S2 = X"3944" DISPLAY "in use" END-IF
           EXIT PROGRAM.
       END PROGRAM SHOWS.
       END PROGRAM STOCK.
```

```
cobaltite run --dialect MF STOCK.cbl
```

```
READ of a record of the file LISTING: another file of the same run unit has locked it, and with RETRYLOCK, which RM sets too, the READ is repeated until it is free, so for ever (HRCDRHCDIR5P); with NORETRYLOCK its status is 9/068
```

在 `SHOWS` 的 `IDENTIFICATION DIVISION` 之前写 `$SET NORETRYLOCK`，程序就会显示 `in use`。

**必须写在最前面的指令，放在第一行代码之后会被拒绝，即使它不改变任何结果**（HRCDRHCDIR0X、HHBUCHCOMP08）。下列写法以前在那里无提示地通过，现在会使程序停止：

- `NOACU`、`ACUUNDERSCORE`、`NOACUUNDERSCORE`、`NOCHECKREFMOD`、`COLLECTION`、`COLLECTION"…"`、`NOCOLLECTION`、`NOCOMMAND-LINE-LINKAGE`、`NOCOMS85`、`COPYSEARCH"MF"`、`COPYSEARCH"RM"`、`COPYSEARCH"RM-EXPANDED"`、`NODISPLAYAT`、`DPC-IN-DATA"XML"`、`EBC-COL-SEQ"1"`、`FASTINIT`、`GNTLITLINKSTD`、`NOGNTLITLINKSTD`、`NOHOSTRW`、`NOILCLR`、`NOILCUTPREFIX`、`NOILOPTIMIZEDATA`、`NOILSMARTLINKAGE`、`NOILSMARTRESTRICT`、`NOILSMARTSERIAL`、`NOINIT-BY-TYPE`、`INITPTR`、`JAVA-CALLABLE`、`NOJAVA-CALLABLE`、`NOJVMDECIMAL`、`NOMAINFRAME-FLOATING-POINT`、`NOMANAGED-FNC-PARAM-BY`、`METHODDEFAULT"REFERENCE"`、`NLS-CURRENCY-LENGTH"…"`、`NONUMPROC`、`NORMFILEERRORS`、`RTNCODE-TYPE"COMP"`、`NOSIGNDISCARD`、`SORTTYPE"DFSORT"`、`XMLPARSE"XMLSS"`
- 从 11.0 起 `NOJVMCLASSPATH`、`NOJVMTARGET`、`NOILSTRINGLOAD`，从 12.0 起 `NOSYNC`。`NOJVMTARGET` 和 `NOILSTRINGLOAD` 在 11.0 之前、`NOSYNC` 在 12.0 之前照旧接受：现有手册没有说它们必须写在最前面。
- 到 4.0 为止 `NOCALLMCS` 和 `COMS85`
- 到 2.3 Update 2 为止 `NOFASTINIT`、`NOHOSTSIGNS` 和 `NOTRUNCALLNAME`
- 到 2.2 Update 2 为止 `COMP5-BYTE-ORDER"NATIVE"`

2.3 之前的版本没有 `NLS-CURRENCY-LENGTH"…"` 的页面，在那里照旧接受它。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       PROCEDURE DIVISION.
           DISPLAY "done".
      $SET NOCOMS85
           STOP RUN.
```

```
cobaltite run --dialect MF TOTALS.cbl
```

```
not supported: the option NOCOMS85, which is not before the first line of COBOL code (HRCDRHCDIR22: "$SET: 初期", Initial, HRCDRHCDIR0X)
```

处理办法：把该行移到 `IDENTIFICATION DIVISION` 之前，或删除。这些指令的其他写法以前在那里就会被拒绝。`NOJVMCLASSPATH` 在 2.1 至 10.0 与下一段的指令一样，不能写进 `$SET`，会被接受并给出 `PRT003`。

**页面不允许写在 `$SET` 里的指令会被接受，由 `check` 和 `lint` 提示**（`PRT003`）：`COBIDY`、`CONFIRM`、`COPYLBR`、`DATE`、`ECHOALL`、`ERRLIST`、`FCD3`、`FLAGSINEDIT`、`IDYSRCPATH`、`NOILINCREMENTALBUILD`、`INT`、`NOLNKALIGN`、`PREPLIST`、`PROFILE`、`REFNO`、`TIME`、`VERBOSE`、`NOWB`、`NOWB2`、`NOWB3`、`NODOTNET`、`NOILGEN`、`NOJVMGEN`。另外还有 10.0 及更早版本的 `NOJVMCLASSPATH`（从 11.0 起 `JVMCLASSPATH` 必须写在第一行代码之前），以及写法 `LIST"filename"`、`LIST()`、`PRINT"filename"` 和 `PRINT()`；不带目标名的 `LIST`、`NOLIST`、`PRINT` 和 `NOPRINT` 可以出现在任何位置。`check` 给出提示（remark），状态为 0；`lint` 给出警告，状态为 1。它们在这里都不改变程序的行为：删除该行，改用 `--directives` 给出，或[关闭该规则](lint.md)。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TIMED.
       PROCEDURE DIVISION.
           DISPLAY "done".
      $SET TIME
           STOP RUN.
```

```
cobaltite lint --dialect MF TIMED.cbl
```

```
the directive TIME in the source is taken here, but its page does not let it be in $SET (HRCDRHCDIR70): leave it out, or give it with --directives
```

**写在程序开头之后的 `PROGID-INT-NAME` 会使程序停止，早期的 Cobaltite 在那里无提示地接受它：** `not supported: the option PROGID-INT-NAME, which is not before the first program`。请把它移到 `IDENTIFICATION DIVISION` 之前，或删除：它改变 [`CALL` 查找文件所用的名字](program-names.md#a-program-called-by-the-name-of-its-file)。带名字的 `INT`、`GNT` 和 `OBJ` 也改变这个名字，但只有写在 `IDENTIFICATION DIVISION` 之前或用 `--directives` 给出时才改变；写在其后时，程序可以运行，文件保留原来的名字。对源程序中的 `INT` 给出 `PRT003`，对 `GNT` 和 `OBJ` 不提示。

**Server Express（`MF:SX-2.0` 至 `MF:SX-5.0`，以及代表 2.2 的 `MF:LEVEL-11`）：`REMAINDER` 必须写在最前面**（cyadir），放在第一行代码之后会被拒绝。不改变任何结果、以前在那里可以运行的 `REMAINDER"1"` 也是如此：请删除它，或移到 `IDENTIFICATION DIVISION` 之前。`DIVIDE` 的结果不变：默认值是 `REMAINDER"1"`。

## 比 IDENTIFIERLEN 长的名称

**比 `IDENTIFIERLEN` 长的 COBOL 字按其开头的字符运行：只在其后才不同的名称是同一个名称。** `"30"` 和 `"31"` 按字符计，但在 UTF-8 的源程序中按字节计；`ACU` 设定的 `"62"` 和默认的 `"128"` 按字节计（GUID-E0DE015B）。这适用于数据（包括 `EXEC SQL` 中的宿主变量）、段落和文件，也适用于 `PROGRAM-ID`、`EXTERNAL` 和 `ASSIGN` 的字，以及 `XML GENERATE` 和 `JSON GENERATE` 的标签。字面量的内容不截断（HRCDRHCDIR99）。因此下面程序中的 `CALL` 被拒绝：

```cobol
      $SET IDENTIFIERLEN"30"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BALANCES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER-BALANCE-OF-LAST-MONTH-2024 PIC 9(3) VALUE 120.
       PROCEDURE DIVISION.
           DISPLAY CUSTOMER-BALANCE-OF-LAST-MONTH-2025
           CALL "CUSTOMER-BALANCE-OF-LAST-MONTH-PRINT"
           STOP RUN.
       END PROGRAM BALANCES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUSTOMER-BALANCE-OF-LAST-MONTH-PRINT.
       PROCEDURE DIVISION.
           DISPLAY "PRINTED"
           GOBACK.
```

```
cobaltite run --dialect MF BALANCES.cbl
```

```
not supported: CALL of CUSTOMER-BALANCE-OF-LAST-MONTH-PRINT, the word of PROGRAM-ID which IDENTIFIERLEN"30" cuts to CUSTOMER-BALANCE-OF-LAST-MONTH
```

- **办法：** 写程序实际的名称，即前 30 个字符。程序随后显示：

```cobol
           CALL "CUSTOMER-BALANCE-OF-LAST-MONTH"
```

```
120
PRINTED
```

- **每个被截断的字都有一条警告，** `run`、`check` 和其他命令都会给出：

```
BALANCES.cbl: warning: 6:11: the word CUSTOMER-BALANCE-OF-LAST-MONTH-2024 is taken as CUSTOMER-BALANCE-OF-LAST-MONTH, as only 30 bytes of a name count with IDENTIFIERLEN"30"
```

- **要检查什么：** 在界限之前相同的两个名称。同一组中的两个数据项，或同一节中的两个段落，在使用该名称处就成为错误（`… is ambiguous`）；如果在两个组中，可以用 `OF` 区分。一个程序的两个 `EXTERNAL` 记录不能变成同名（HRLHLHPDF409）。
- **程序可以在同一次运行的另一个文件中：** 那里的 `CALL` 同样被拒绝，有 `ON EXCEPTION` 时也是。`CANCEL` 和 `SET ... TO ENTRY` 与 `CALL` 一样被拒绝。
- **方法：** `METHOD-ID` 的字被截断，`INVOKE` 的字面量不截断。用整个字的 `INVOKE` 会使运行停止，并显示 `does not understand`；请写有效的前若干个字符。
- **`CALL` 或 `CANCEL` 中的数据项** 如果长到能容纳整个字，也会被拒绝。让它与截断后的名称一样长，或者写字面量。
- **`COPY REPLACING` 和 `REPLACE`** 在截断之前进行，比较的是整个字。
- **要让名称保持不同，** 请设置更大的值，例如 `IDENTIFIERLEN"128"`，或者去掉该指令。

## $IF 中由 CONSTANT 定义的常量

**`$IF` 查询 `$SET CONSTANT` 的常量，与查询 78 级常量一样，所以在 `$SET CONSTANT RELEASE (2)` 之后，`$IF RELEASE = 2` 和 `$IF RELEASE DEFINED` 成立**（HRLHLHCOMP0N、HRCDRHCDIR24）。这决定哪些行属于程序：

```cobol
      $SET CONSTANT RELEASE (2)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BUILD.
       PROCEDURE DIVISION.
      $IF RELEASE = 2
           DISPLAY "release 2"
      $ELSE
           DISPLAY "another release"
      $END
           STOP RUN.
```

```
cobaltite run --dialect MF BUILD.cbl
```

```
release 2
```

- **要检查什么：** 同时含有 `$SET CONSTANT` 和使用同一名称的 `$IF` 的源程序：值相同时，`$IF` 之后的行属于程序；不同时，`$ELSE` 之后的行属于程序。

## 使用 FDCLEAR 时 WRITE 之后的记录

**如果程序有 `FDCLEAR` 或 `DIALECT"ENTCOBOL"`，并且在 `WRITE` 失败之后使用记录，就会受影响。键无效时，或超出顺序文件的边界时（状态 34），记录仍然保留。旧版本的 Cobaltite 会清空它。** 其他任何 `WRITE` 之后，记录区都是 `DEFAULTBYTE` 的字节：默认是空格，使用 `DIALECT"ENTCOBOL"` 时是 x"00"。`WRITE` 的页面说，这样失败的 `WRITE` 不影响记录区（HRLHLHPDFC0E）。下面的程序不会被拒绝：

```cobol
      $SET FDCLEAR
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADDS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT STOCK ASSIGN TO "stock.dat" ORGANIZATION INDEXED
               ACCESS DYNAMIC RECORD KEY PART.
       DATA DIVISION.
       FILE SECTION.
       FD STOCK.
       01 STOCK-RECORD.
          05 PART PIC X(3).
          05 ITEM PIC X(5).
       PROCEDURE DIVISION.
           OPEN OUTPUT STOCK
           MOVE "A01BOLTS" TO STOCK-RECORD
           PERFORM ADD-RECORD
           MOVE "A01SCREW" TO STOCK-RECORD
           PERFORM ADD-RECORD
           CLOSE STOCK
           STOP RUN.
       ADD-RECORD.
           WRITE STOCK-RECORD
               INVALID KEY DISPLAY "not added: [" STOCK-RECORD "]"
               NOT INVALID KEY DISPLAY "added: [" STOCK-RECORD "]"
           END-WRITE.
```

```
cobaltite run --dialect MF ADDS.cbl
```

```
added: [        ]
not added: [A01SCREW]
```

- **哪里能看到：** `INVALID KEY` 的语句、处理错误的 `USE` 过程，以及带有 `FILE STATUS` 的程序中 `WRITE` 之后的语句。旧版本在这里显示 `not added: [        ]`。
- **要检查什么：** 程序是否认为这样失败之后记录是空的。如果是，请在 `INVALID KEY` 中把空格传送给记录。
- **其他失败，** 例如对未打开的文件执行 `WRITE`（状态 48）或磁盘已满（9/007），仍像以前一样清空记录。这是我们的理解，没有页面提到这些情况。

## 单独占一行的 READY TRACE、RESET TRACE 和 ENTER

**如果 `READY TRACE.` 或 `RESET TRACE.` 连同句点单独占一行，而它前面有尚未结束的 `IF` 或其他语句，程序就会受影响。** 这个句点与其他句点一样，会结束该语句。这适用于方言 `MF`、`IBM` 和 `GC`。较旧版本的 Cobaltite 把这一行连同句点一起丢掉，后面的语句仍属于 `IF`。下面的程序显示 `DONE`，而那些版本什么也不显示：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 QUANTITY PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           IF QUANTITY = 1
               DISPLAY "ONE"
           READY TRACE.
           DISPLAY "DONE"
           STOP RUN.
```

```
cobaltite run --dialect MF ORDERS.cbl
```

```
DONE
```

- **如果这一行之后的语句应当属于 `IF`，** 就删去这一行，并在 `IF` 应当结束的地方写 `END-IF`。
- **使用 Micro Focus 的指令 `TRACE` 时，** `READY TRACE` 和 `RESET TRACE` 会被拒绝，单独占一行时也是如此，因为没有页面说明段落名如何显示。较旧版本的 Cobaltite 会运行含有这种行的程序，但不做跟踪。没有 `TRACE`，或使用默认的 `NOTRACE` 时，这两个语句什么也不做。
- **`ENTER COBOL.`** 在 `MF` 和 `IBM` 中是注释，它的句点同样会结束 `IF`。较旧版本的 Cobaltite 拒绝这样的行，所以原来能运行的程序没有变化。在 `GC` 中它与以前一样被拒绝：GnuCOBOL 没有这个语句。请删去这一行。
- **其他方言** 把这样的行读作指令，它的句点不结束任何语句。

## 使用 ACUSYNC 时的 SYNC

**如果程序有 `ACUSYNC`（或设定它的 `DIALECT"ACU"`）以及带 `SYNC` 的项，就会受影响。它现在可以运行；旧版本的 Cobaltite 拒绝它。** 二进制项按自身大小位于 2、4 或 8 字节的倍数。组位于其中带 `SYNC` 的项的最大边界，并填充到它的倍数（GUID-363C40C7）。所以下面这个 9 字节的记录有 16 字节：

```cobol
      $SET ACUSYNC
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE-REC.
          05 RATE-VALUE PIC S9(18) COMP SYNC.
          05 RATE-KIND PIC X.
       01 N PIC 99.
       PROCEDURE DIVISION.
           MOVE LENGTH OF RATE-REC TO N
           DISPLAY N
           STOP RUN.
```

```
cobaltite run --dialect MF RATES.cbl
```

```
16
```

- **要检查什么：** 使用不带填充的该记录的文件和其他程序。要保持 9 字节的记录，请去掉 `SYNC`：没有指令 `NOACUSYNC`。
- **仍然拒绝：** 超过 8 字节的带 `SYNC` 的项、使用 `MFSYNC"4"` 时 8 字节的项、使用 `MFSYNC"2"` 时 4 或 8 字节的项，同时含有 `OCCURS DEPENDING ON` 和带 `SYNC` 的项的组，以及带 `SYNC` 而所重定义的项不在其边界上的项，例如 `B` 位于 `PIC X` 之后时的 `C REDEFINES B COMP-2 SYNC`（`UDI081`），因为没有页面说明其边界或长度。这样的程序即使不使用该项也会停止。请写 `MFSYNC"8"`，或去掉 `SYNC` 并把填充写成一个项。对于重定义，请去掉它的 `SYNC`，或在被重定义的项之前加上填充。

## 二进制字面量与 BINLIT

**`B"101"` 是数 5，除非给出 `BINLIT"BOOLEAN"` 或它前面有 `PIC 1` 的项**（GUID-9B910ADC）。旧版本的 Cobaltite 拒绝这样的程序。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BITS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           MOVE B"101" TO N
           DISPLAY N
           STOP RUN.
```

```
cobaltite run --dialect MF BITS.cbl
```

```
005
```

- **仍然拒绝：** 位数有影响的地方的这种数，例如 `DISPLAY B"101"` 或 `MOVE` 到 `PIC X` 的项，以及超过 64 位的字面量（`UDI083`），因为没有页面说明它有几位。作为下标的这种字面量（例如 `C(B"11")`）和 `TIMES` 前的这种字面量尚不支持：请写 `C(3)` 和 `3 TIMES`。
- **如果需要字符 `101`，** 在程序之前写这条指令。`MOVE` 到 `PIC X(3)` 就得到 `101`：

```
      $SET BINLIT"BOOLEAN"
```

- **如果需要数，** 先把字面量传送给数字项，再使用该项。

## 使用 NATIVE"EBCDIC" 时字符的顺序

**没有 `CHARSET"EBCDIC"` 的 `NATIVE"EBCDIC"` 按 EBCDIC 的顺序比较和排序 ASCII 数据：小写字母、大写字母、数字**（HRCDRHCDIR4I、HRLHLHACHA01）。旧版本的 Cobaltite 拒绝所有使用它的程序。数据仍是 ASCII，索引文件的键仍按 ASCII 的顺序。下面的程序对四个名字排序：

```cobol
      $SET NATIVE"EBCDIC"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           ALPHABET ASCII-ORDER IS STANDARD-1.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT W ASSIGN TO "W".
       DATA DIVISION.
       FILE SECTION.
       SD W.
       01 NAME PIC X(6).
       WORKING-STORAGE SECTION.
       01 DONE PIC X VALUE "N".
       PROCEDURE DIVISION.
           SORT W ON ASCENDING KEY NAME
               INPUT PROCEDURE FILL
               OUTPUT PROCEDURE SHOW
           STOP RUN.
       FILL.
           MOVE "4711-A" TO NAME RELEASE NAME
           MOVE "SUZUKI" TO NAME RELEASE NAME
           MOVE "suzuki" TO NAME RELEASE NAME
           MOVE "山田" TO NAME RELEASE NAME.
       SHOW.
           PERFORM UNTIL DONE = "Y"
               RETURN W AT END MOVE "Y" TO DONE
                   NOT AT END DISPLAY NAME
               END-RETURN
           END-PERFORM.
```

```
cobaltite run --dialect MF NAMES.cbl
```

**它在 `SORT` 处停止**，因为没有页面给出 `X"7F"` 以上的字节（例如汉字的字节）在这个顺序中的位置。`[`、`]` 和 `^` 也是这样，而 `|` 有三个位置。只有当这样的字节决定顺序时程序才停止：`<` 和 `>`、`THRU`、`SEARCH ALL`、`SORT` 和 `MERGE`，以及函数 `MAX`、`MIN`、`ORD-MAX`、`ORD-MIN`、`ORD` 和 `CHAR`。`=` 从不停止。

有两种办法，**它们的结果不同**：

- **接受这一点。** 没有位置的字节于是放在代码页 37 中的位置，但 `X"B0"`、`X"B1"` 和 `X"C9"` 除外，它们在那里的位置属于其他字符。其余字符保持 EBCDIC 的顺序。没有页面说明这就是 Micro Focus 的顺序，所以会有警告：

```
cobaltite run --dialect MF --unspecified UDI084=unguaranteed NAMES.cbl
```

```
山田
suzuki
SUZUKI
4711-A
```

- **采用 ASCII 的顺序，** 即在 `KEY NAME` 之后写 `COLLATING SEQUENCE IS ASCII-ORDER`。这不是大型机的顺序：数字在大写字母之前，大写字母在小写字母之前：

```
4711-A
SUZUKI
suzuki
山田
```

  要用于整个程序，请在 `SPECIAL-NAMES` 之前写 `OBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS ASCII-ORDER.`。

**有多个范围时，先写确定的那个。** 88 级的各个范围和 `EVALUATE` 的各个 `WHEN` 按书写的顺序判断。下面的程序会停止，因为 `"2"` 可能在 `"["` 和 `"5"` 之间：

```cobol
      $SET NATIVE"EBCDIC"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RANGES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X VALUE "2".
          88 WANTED VALUE "[" THRU "5" "1" THRU "3".
       PROCEDURE DIVISION.
           IF WANTED DISPLAY "WANTED" ELSE DISPLAY "OTHER".
           STOP RUN.
```

```
cobaltite run --dialect MF RANGES.cbl
```

写成 `VALUE "1" THRU "3" "[" THRU "5"` 时，它显示 `WANTED`。

**以下写法与 `NATIVE"EBCDIC"` 一起使用时尚不支持，** 如果有语句用到，程序在运行之前被拒绝：

| 被拒绝的写法 | 改写为 |
| --- | --- |
| `CLASS DIGITS IS "0" THRU "9"`，以及带编号的类 | 写出全部字符：`CLASS DIGITS IS "0123456789"` |
| 使用 `ALPHABET HOST IS EBCDIC` 或 `ALPHABET HOST IS NATIVE` 的 `COLLATING SEQUENCE` 或 `PROGRAM COLLATING SEQUENCE` | 不写：去掉该短语，因为没有它时就是这个顺序 |
| 同样的写法，用在有另一个 `PROGRAM COLLATING SEQUENCE` 的程序的 `SORT` 或 `MERGE` 中 | 把 `SORT` 放进一个有 `NATIVE"EBCDIC"` 而没有 `PROGRAM COLLATING SEQUENCE` 的单独程序，再调用它 |
| 同样的写法，使用由字面量组成的字母表，例如 `ALPHABET OWN IS "Z" "A"` | 不带 `NATIVE"EBCDIC"` 的程序，前提是字母表没有列出的字符可以按 ASCII 的顺序排在后面 |
| `SYMBOLIC CHARACTERS BIG-A IS 194` | ASCII 中的编号：`SYMBOLIC CHARACTERS BIG-A IS 66 IN ASCII-ORDER` |
| 使用 `ALPHABET HOST IS NATIVE` 的 `CODE-SET IS HOST` | 不写：去掉该子句，因为它不转换任何内容 |

## 特殊寄存器 CURRENT-DATE

**`MOVE CURRENT-DATE` 给出 `MM/DD/YY` 形式的日期，在 `CURRENT-DATE"DDMMYY"` 之后则是 `DD/MM/YY`**（HRCDRHCDIR2C、HRLHLHCLANU020）。旧版本的 Cobaltite 拒绝该寄存器和值 `"DDMMYY"`。下面的程序先显示日：

```cobol
      $SET CURRENT-DATE"DDMMYY"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TODAY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC X(8).
       PROCEDURE DIVISION.
           MOVE CURRENT-DATE TO D
           DISPLAY D
           STOP RUN.
```

```
cobaltite run --dialect MF TODAY.cbl
```

- **仍然拒绝：** 该寄存器出现在 `MOVE` 的发送项以外的任何位置，因为它的页面只允许在那里使用。请把它传送给 `PIC X(8)` 的项，再使用该项。
- **Server Express 2.0 和 2.2** 的值是默认的 `"MMDDYYYY"` 和 `"DDMMYYYY"`，没有页面说明四位的年份如何放进 8 个字符。因此在这些版本中该 `MOVE` 被拒绝（`UDI082`）。这些版本没有 `"DDMMYY"`，所以这里去掉了 `$SET`：

```
cobaltite run --dialect MF:SX-2.2 --rules MF TODAY.cbl
```

  在那里请使用 `FUNCTION CURRENT-DATE`：它的前 8 个字符是四位的年份、月和日。
- **Server Express 2.0 和 2.2 中的 `CURRENT-DATE"MMDDYY"`**：旧版本的 Cobaltite 接受它，但它不起作用。现在程序在运行之前停止，即使不使用该寄存器也一样，因为这些版本没有这个值：`its value is DDMMYYYY or MMDDYYYY in Server Express 2.0 and 2.2`。请删除该指令；不使用该寄存器的程序随后照旧运行。


## $IF 和 >>IF 的条件

**如果程序中 Micro Focus 的 `$IF`、`>>IF` 或 `>>EVALUATE` 的条件结果由手册给出，而 Cobaltite 取了另一个分支或两个分支，或者条件无法求出，程序就会受影响。** 前一种情形编译手册所说的分支。后一种情形在运行之前以一条消息停止，其中任何分支都不会执行。下面的程序被拒绝：

```cobol
      $SET CONSTANT SITE"PC"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BUILD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 MAX-LINES VALUE 60.
       PROCEDURE DIVISION.
      $IF SITE = "PC"
           DISPLAY "pc"
      $ELSE
           DISPLAY "unix"
      $END
      $IF MAX-LINES > 50
           DISPLAY "long"
      $END
      $IF IBMCOMP SET
           DISPLAY "ibmcomp"
      $END
      $IF TRACE-LEVEL = 1
           DISPLAY "trace"
      $END
           STOP RUN.
```

```
cobaltite run --dialect MF --directives IBMCOMP BUILD.cbl
```

```
not supported: TRACE-LEVEL is not defined, so it has no value to compare
```

- **解决办法：** 定义该常量，或改用 `$IF TRACE-LEVEL DEFINED` 询问。在第一个 `$IF` 之前加上下面这一行，程序显示：

```cobol
      $SET CONSTANT TRACE-LEVEL(0)
```

```
pc
long
ibmcomp
```

哪些条件起作用，哪些被拒绝：

| 条件 | 结果 | 页面 |
| --- | --- | --- |
| `$IF` 使用指令 `CONSTANT` 或 78 级的常量 | 比较其值，数字按数值比较 | HRLHLHCOMP0N、HRCDRHCDIR24 |
| `$IF … SET` | 按生效的指令，来自 `$SET`、`--directives`、`cobol.dir`、方言和默认值 | HRLHLHCOMP0N |
| `>>DEFINE`、`>>IF`、`>>EVALUATE` 中的计算 | 用整数计算 | GUID-1B6133F8 |
| 其中不是整数的商，如 `5 / 2` | 在级别 11 和 12 截为整数；否则拒绝：没有页面说明它变成什么（`USR014`），`--unspecified` 的任何级别都不接受。请直接写出想要的整数 | lhcomp06、GUID-1B6133F8 |
| `>>IF` 比较长度不同的文本 | 较短的一方用空格补齐；在 `>>EVALUATE` 中二者不相等 | GUID-EA3F430A、GUID-6AF0F900 |
| 比较没有定义的名字 | 拒绝；可以用 `DEFINED` 询问 | HRLHLHCOMP0N、GUID-1A4F8633 |
| `EXEC ORACLE DEFINE` 或 Pro\*COBOL 选项 `DEFINE` 的符号 | 只有 `EXEC ORACLE IFDEF` 和 `IFNDEF` 查询它；对 `$IF` 和 `>>IF` 来说它没有定义 | HRLHLHCOMP0N、GUID-1A4F8633 |
| `>>DEFINE … AS PARAMETER`，但没有指令 `DEFINE` 给出值 | 该名字没有定义。如果它原来有值，则需要 `OVERRIDE` | GUID-1A4F8633 |
| 带 `REPLACING` 的副本中有 78 级，其后的 `$IF X DEFINED` | 如果没有别处定义 `X`，则拒绝，因为替换后的文本可能定义它 | HRLHLHCOMP0N |
| `>>DEFINE` 一个已有其他值的名字，且没有 `OVERRIDE` | 拒绝 | GUID-1A4F8633 |
| 数字与文本比较，文本用 `<` 或 `>` 比较，`V = 1 OR 5` | 拒绝 | GUID-EA3F430A |
| 块没有 `$END`、`>>END-IF` 或 `>>END-EVALUATE`；`>>IF` 或 `>>EVALUATE` 的块一部分在副本中、一部分在源程序中 | 拒绝 | HRLHLHCOMP0M、GUID-FA468BC8 |
| `$IF` 在源程序中而它的 `$END` 在副本中，或者相反 | 接受，因为复制进来的文本处于 `COPY` 的位置。被略去的文本中的 `COPY` 不会被读取，所以其中的 `$END` 不算，块就没有结束：请把 `$END` 写在源程序中 | HRLHLHCOMP02、HRLHLHCOMP0M、HRLHLHCOMP0N |
| 第二个 `$ELSE` | 拒绝：没有页面说明结果（`USR011`），`--unspecified` 的任何级别都不接受 | HRLHLHCOMP0L |
| 没有对应 `$IF` 的 `$ELSE` 或 `$END` | 忽略该行，并给出警告 `COBCH0650 No matching $IF - ignored` | ngz1742953186086 |
| 单独的布尔值，如 `>>DEFINE V AS B'1'` 之后的 `>>IF V`，或 `>>EVALUATE TRUE` 之后的 `>>WHEN V`；由 `DEFINE V(TRUE)` 给出值的 `>>DEFINE V AS PARAMETER` 的 `V` 也一样 | 在 11.0、12.0 以及不指定版本时，没有 `BINLIT"BOOLEAN"` 就拒绝。请在它之前写 `$SET BINLIT"BOOLEAN"` | YG_KLQcp4_rj44fxtt1Gug、kof1742953057980、GUID-9B910ADC |
| `EXEC ORACLE DEFINE` 或选项 `DEFINE` 的符号以数字开头或含连字符 | 拒绝。请换一个名字 | GUID-1252DB09 |
| 带文本的 `$DISPLAY` | 文本出现在消息中，不在程序的输出中 | HRLHLHCOMP0K |
| `__unix` 或 `__windows`，没有给出平台，而结果因平台不同 | 拒绝。在规则文件中给出 `platform`，或使用 `--define` | HRLHLHCOMP0N, F_OHIvRdNqw_07PRG8U6Yw |
| 同上，但两种平台结果相同，如 `__unix DEFINED OR __windows DEFINED` | 取这一结果 | HRLHLHCOMP0N, GUID-55BBB7F9 |
| 源程序自己定义的 `__unix` 或 `__windows`：`>>IF` 看 `>>DEFINE`，`$IF` 看 `CONSTANT` 或 78 级 | 已定义 | GUID-1A4F8633, HRLHLHCOMP0N |

**如果 Micro Focus 程序的 `$IF`、`$ELIF`、`>>IF`、`>>WHEN` 或 `>>DEFINE` 用到 `__unix` 或 `__windows`，而没有给出平台，程序也会受影响。** 从 9.0 版起，以及未指定版本时，编译器按编译所在的平台定义其中一个。Cobaltite 按两种平台分别求出条件：结果相同就取那个分支，结果不同就在运行之前拒绝程序：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLACE.
       PROCEDURE DIVISION.
       >>IF __unix DEFINED
           DISPLAY "unix"
       >>ELSE
           DISPLAY "windows"
       >>END-IF
           STOP RUN.
```

```
cobaltite run --dialect MF PLACE.cbl
```

```
not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles
```

- **解决办法：** 在规则文件中为整个项目给出一次平台：

```toml
# on-unix.toml
format = 1
name = "on-unix"
extends = ["MF"]
platform = "unix"
```

```
cobaltite run --dialect MF --rules on-unix.toml PLACE.cbl
```

- 或者只为一条命令给出，用 `--define __unix` 或 `--define __windows`：

```
cobaltite run --dialect MF --define __unix PLACE.cbl
```

- `check` 和 `lint` 把这一拒绝报告为 `uncertain`，并按 UNIX 读取源程序。消息末尾会说明这一点，并说明没有检查 Windows 的分支。如果只有 Windows 的文本能够解析，则正好相反。源程序以 `WITH DATA` 取得其数据的类也以同样方式读取；如果它不在给出的源程序之中，消息位于取得数据的类处。
- [图](../ai/graph-export/units.md)包含两个分支，并以警告给出这一拒绝。


## 指针和 RETURN-CODE 的大小

在 64 位 UNIX 上，指针和 `RETURN-CODE` 为 8 字节，因为那里默认的是 `P64`；在 Windows 上为 4 字节，因为默认的是 `NOP64`（[证据](../../evidence/micro-focus.md#mf-p64-default)）。所以在大小会显现的地方，Cobaltite 需要知道平台。

| 规则中写的 | 指针和 `RETURN-CODE` |
| --- | --- |
| `platform = "unix"` | 8 字节，从级别 16（Visual COBOL 和 Enterprise Developer 2.1）起以及只写 `MF` 时；更早的为 4 字节 |
| `platform = "windows"` | 4 字节 |
| 没有 `platform` | 4 字节，大小会显现的程序被拒绝 |
| 指令 `P64`、`NOP64` 或 `RTNCODE-SIZE`，由 `DIALECT` 设置的也算（`DIALECT"MF"` 设置 `RTNCODE-SIZE"4"`） | 按指令 |

`platform = "unix"` 还会使程序名从级别 16 起和只写 `MF` 时默认采用 `CASE`（[UNIX 上的默认值](program-names.md#the-default-on-unix)）。

大小会在这些地方显现：指针或 `RETURN-CODE` 的 `LENGTH OF`；含有指针的组被显示、移动、比较、写出或传递；重定义指针的数据项；`BY VALUE` 的 5 至 8 字节；作为 `CALL` 实参的 `RETURN-CODE`；`RETURN-CODE` 与组之间的 `MOVE`；超出 4 字节的 `RETURN-CODE`。下面的程序被拒绝，消息为 `not supported: NODE, whose length or contents depend on the size of a pointer, as addresses and RETURN-CODE have 8 bytes with P64, …`

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIZES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NODE.
          05 NEXT-NODE POINTER.
          05 NODE-TEXT PIC X(6) VALUE "FIRST".
       PROCEDURE DIVISION.
           DISPLAY "a node has " LENGTH OF NODE " bytes"
           STOP RUN.
```

```
cobaltite run --dialect MF SIZES.cbl
```

设置程序的[平台](copybooks.md#设置平台)，UNIX 时写成 `unix.toml`：

```
cobaltite run --dialect MF --rules unix.toml SIZES.cbl
```

| 平台 | 输出 |
| --- | --- |
| `unix` | `a node has 000000014 bytes` |
| `windows` | `a node has 000000010 bytes` |

使用 `platform = "unix"` 时，`RETURN-CODE` 的两种用法与 4 字节时结果不同，而且没有任何消息：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHORT-TEXT PIC X(9).
       PROCEDURE DIVISION.
           MOVE 12 TO RETURN-CODE.
           MOVE RETURN-CODE TO SHORT-TEXT.
           DISPLAY "as text " SHORT-TEXT.
           CALL "TAKES" USING RETURN-CODE.
           STOP RUN.
       END PROGRAM CODES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAKES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC 9(9).
       LINKAGE SECTION.
       01 CODE-GIVEN PIC S9(9) COMP.
       PROCEDURE DIVISION USING CODE-GIVEN.
           MOVE CODE-GIVEN TO SHOWN.
           DISPLAY "as argument " SHOWN.
           GOBACK.
       END PROGRAM TAKES.
```

```
cobaltite run --dialect MF --rules unix.toml CODES.cbl
```

| 语句 | 4 字节时 | 8 字节时 | 处理方法 |
| --- | --- | --- | --- |
| `MOVE RETURN-CODE TO` 一个 `PIC X(9)`，它得到 18 位中的前 9 位 | `as text 000000012` | `as text 000000000` | 先传送到 `PIC 9(9)`，再传送到字符项 |
| 带 `USING RETURN-CODE` 的 `CALL`，参数是 `PIC S9(9) COMP`，它得到高位的 4 字节 | `as argument 000000012` | `as argument 000000000` | 把参数描述为 `PIC S9(18) COMP` |

必须保持 4 字节的程序，请改为设置 `NOP64` 或 `RTNCODE-SIZE"4"`：这两条语句的结果就与 4 字节时相同。

**使用 `platform = "unix"` 时，带 `GIVING` 或 `RETURNING` 和 4 字节数据项的 `CALL` 会使运行停止。** 被调用的程序交回系统区域，它的大小与地址相同，在那里是 8 字节。旧版本的 Cobaltite 取 4 字节，显示 `answer +0000000007`。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ANSWER PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           CALL "GIVES" GIVING ANSWER.
           DISPLAY "answer " ANSWER.
           STOP RUN.
       END PROGRAM ASKS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVES.
       PROCEDURE DIVISION.
           MOVE 7 TO RETURN-CODE.
           GOBACK.
       END PROGRAM GIVES.
```

```
cobaltite run --dialect MF --rules unix.toml ASKS.cbl
```

```
GIVES gives back 8 bytes, but ANSWER after RETURNING has 4
```

- **处理方法：** 把数据项描述为 `PIC S9(18) COMP-5`，或者去掉 `GIVING`，在 `CALL` 之后使用 `RETURN-CODE`。这时运行以状态 7 结束，因为 `STOP RUN` 把 `RETURN-CODE` 交给系统；在它之前写 `MOVE 0 TO RETURN-CODE`，状态就是 0。对 32 位程序请设置 `NOP64`，结果就与以前相同。
- `RTNCODE-SIZE"4"` 在这里没有用：系统区域的大小仍与地址相同。
- `GOBACK GIVING` 和 `EXIT PROGRAM GIVING` 之后的数据项，请看[数据项的大小不同](status.md#数据项的大小不同)。

- **结果会不同的程序：** 有 `platform = "unix"` 而没有 `P64` 的程序。含有指针的组变长，`DISPLAY` 中的 `RETURN-CODE` 有 18 位数字，表中的两条语句给出不同的值，`LITVAL-SIZE` 被拒绝：请去掉它，或者设置 `NOP64`。对 32 位程序（`cob32`、`COBMODE=32`），请在 `cobaltite.toml` 的 `[source]` 下设置 `directives = ['NOP64']`。
- **被拒绝的程序：** 没有 `platform` 而大小会显现的程序。只设置、比较和传递指针的程序照常运行，记录互相指向的程序也是如此。把可能超过 31 个的字符（例如 `PIC X(80)`）或字符函数的结果（例如 `FUNCTION TRIM(X)`）用 `MOVE` 传送到 `RETURN-CODE` 也会被拒绝，因为只能对最多 31 位数字与 4 字节作比较：请先把它传送到 `PIC S9(18) COMP-5` 数据项，再传送到 `RETURN-CODE`，或者设置平台。
- **使用 IBM MQ 的程序：** 拷贝簿 `CMQODV`、`CMQODL`、`CMQPMOV` 和 `CMQPMOL` 中含有指针，但 `CALL "MQOPEN"`、`"MQPUT"` 和 `"MQPUT1"` 没有 `platform` 也能运行：它们只接受版本 1 的 MQOD 和 MQPMO，而版本 1 在第一个指针之前结束。没有 `platform` 时被拒绝的是对整个组的其他使用（如 `MOVE`、`DISPLAY`、`LENGTH OF` 或 `BY CONTENT`）、名称放在数据项中的 `CALL`，以及您自己的名为 `MQOPEN`、`MQPUT` 或 `MQPUT1` 的程序。请设置平台，32 位程序也可设置 `NOP64`。
- **会收到警告的程序：** 没有 `platform`，并且用 `DISPLAY` 显示 `RETURN-CODE` 或把它传送到字符项的程序。`check`、`run`、`compile` 和 `java` 会警告：这时 `RETURN-CODE` 有 9 位数字，而 8 字节时有 18 位。在较长的数据项中只有前导零不同，但 `PIC X(9)` 得到 18 位中的前 9 位，值较小时全是零。对每个含有指针的记录，`check` 也给出一次警告。请设置平台。
- **没有平台时不会提示的情况：** 把字符传给一个含有指针的组形参。指针之后的内容按 4 字节读取。
- **放在 `PIC X(4)` 或 `S9(9) COMP-5` 中的指针：** 指针为 8 字节时，被调用的程序会覆盖其后的数据项。请把参数描述为 `POINTER`。
- **使用 `P64` 时以 `SELF`、`SELFCLASS` 或类传递的对象：** 方法现在能收到它们，`raiseException` 的异常处理程序也一样，它返回的对象不会丢失。旧版 Cobaltite 在这里传递的是空对象。对象引用在两种模式下都是 4 字节（HRLHLHPDF40Q）。无需修改，只需去掉为绕开此问题而写的代码。
