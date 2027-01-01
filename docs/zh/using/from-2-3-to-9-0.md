# 从 Micro Focus 2.3 Update 2 到 9.0：程序有什么不同

程序在 `MF:VC-2.3-U2` 下运行，换到 `MF:VC-9.0` 后给出另一种结果、被拒绝或停止时，应改写或设置什么。

相关：[版本的名字](versions.md) · [带 `OCCURS DEPENDING ON` 的 `INITIALIZE`](initialize-depending.md) · [`DISPLAY` 显示的数字](numbers.md#display-signs) · [严格模式](strict.md) · [指令](directives.md) · [运行的状态](status.md) · [`RECORD DELIMITER`](record-delimiter.md) · [Micro Focus 的文件](files.md) · [方言的版本](../dialects/dialect-versions.md) · [兼容性](../dialects/compatibility/README.md) · [全部文档](../README.md)

**用 `--dialect MF:VC-9.0` 指定版本，或在 `cobaltite.toml` 中写 `dialect = "MF:VC-9.0"`；9.0 不需要 `--rules`。** 有三处变化不经提示就给出另一种结果，另有三处变化 Cobaltite 完全不显示，其余的要么是新出现的拒绝，要么是保留字或名字的变化。节中链接到其他页面的地方，该页面有更多说明。

## 不经提示就改变结果的地方

| 程序做什么 | `MF:VC-2.3-U2` | `MF:VC-9.0` | 页面 |
| --- | --- | --- | --- |
| `INITIALIZE` 元素带 `FILLER` 项的表中元素 | `FILLER` 项保持原来的值 | 第一个元素把它的 `FILLER` 项和指针给其他元素 | GUID-4ADDAE29、HRLHLHPDF90B |
| `INITIALIZE` 带 `OCCURS DEPENDING ON` 的组项 | 设置到计数为止的出现 | 设置所有可能的出现 | HRLHLHPDF90B |
| 主框架方言下有符号数的 `DISPLAY` | 单独显示符号：`012-` | 按 `DISPSIGN"COMPAT"` 显示：`01K` | GUID-D16C5A95、HRLHLHPDF80D |

### INITIALIZE 之后表中元素的 FILLER 项：FASTINIT

**从 3.0 起 `FASTINIT` 是默认值（GUID-4ADDAE29）：`INITIALIZE` 把表的第一个元素的 `FILLER` 项和指针给其他元素（HRLHLHPDF90B）。** 在 2.3 Update 2 中默认是 `NOFASTINIT`，`FILLER` 项保持原来的值。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FAST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 TE OCCURS 3.
             10 FILLER PIC X.
             10 TX PIC X.
       01 TV REDEFINES T PIC X(6).
       PROCEDURE DIVISION.
           MOVE "abcdef" TO TV
           INITIALIZE T
           DISPLAY "[" TV "]"
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 FAST.cbl
```

```text
[a c e ]
```

```sh
cobaltite run --dialect MF:VC-9.0 FAST.cbl
```

```text
[a a a ]
```

- 要得到 2.3 Update 2 的结果，在程序前写 `$SET NOFASTINIT`。
- [`INITIALIZE` 设置什么](../dialects/compatibility/execution.md) 里有其他数据项以及 `FASTINIT` 不处理的情况。

### 带 OCCURS DEPENDING ON 的组项的 INITIALIZE

**在 9.0 中，带 `OCCURS DEPENDING ON` 的组项的 `INITIALIZE` 设置所有可能的出现；在 2.3 Update 2 中只设置到计数为止的出现**（HRLHLHPDF90B）。[哪些方言拒绝它，以及应写什么](initialize-depending.md)。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 USED PIC 9 VALUE 5.
       01 AMOUNTS.
          03 AMOUNT PIC 9 OCCURS 1 TO 5 DEPENDING ON USED.
       PROCEDURE DIVISION.
           MOVE "12345" TO AMOUNTS
           MOVE 2 TO USED
           INITIALIZE AMOUNTS
           MOVE 5 TO USED
           DISPLAY AMOUNTS
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 DEP.cbl
```

```text
00345
```

```sh
cobaltite run --dialect MF:VC-9.0 DEP.cbl
```

```text
00000
```

- `345` 是 Cobaltite 留在计数之上的出现里的内容；手册并不保证这一点（HRLHLHPDF40F）。
- 要保留 2.3 Update 2 的结果，逐个清除出现，或指定版本，或在规则文件中把规则 `run.initialize-depending` 设为 `"as-receiver"`（在 `[run]` 下写 `initialize-depending = "as-receiver"`）：[怎么做](initialize-depending.md#怎么办)。

### 主框架方言下有符号数的 DISPLAY

**从 4.0 起，`DISPSIGN` 决定主框架方言下 `DISPLAY` 把符号显示在哪里（GUID-D16C5A95）。** 默认值 `"COMPAT"` 像主框架一样把符号放在最后一位：`PIC S9(3)` 中的 `-12` 显示为 `01K`。在 2.3 Update 2 中符号是单独的（HRLHLHPDF80D）：`012-`。在 2.3 Update 2 下，Cobaltite 会提示 `run.display-numbers` 属于仅作假设的规则。

```cobol
      $SET DIALECT"ENTCOBOL"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIGNS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Z PIC S9(3) VALUE -12.
       PROCEDURE DIVISION.
           DISPLAY Z UPON CONSOLE
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 SIGNS.cbl
```

```text
012-
```

```sh
cobaltite run --dialect MF:VC-9.0 SIGNS.cbl
```

```text
01K
```

- 例子用 `UPON CONSOLE` 显示数字，因为 `DIALECT"ENTCOBOL"` 还会设置 `OUTDD`。
- 在 9.0 中要别的符号：`$SET DISPSIGN"SEP"` 显示 `-012`；`SIGN TRAILING SEPARATE` 显示 `012-`，但数据项多一个字节；编辑项如 `PIC -(2)9` 显示 `-12`。[`DISPLAY` 显示的数字](numbers.md#display-signs) 里有各种数据项和设置。

## 新增和不再保留的保留字

**使用 `--strict` 时，`check` 报告其版本保留的名字，`run`、`compile` 和 `java` 则停止；不使用 `--strict` 时，其余新增保留字和所有不再保留的字都可以作为普通名字运行程序。** 在 9.0 中 `ALLOCATE` 和 `FREE` 同时也是语句：不能把它们用作语句中的名字，请改用别的名字。[严格模式](strict.md)。

| 从哪个版本起保留 | 保留字 |
| --- | --- |
| 3.0 | `ALLOCATE`、`FREE`、`JSON`、`END-JSON` |
| 6.0 | `DECLARE`、`JSON-CODE`、`JSON-STATUS` |
| 8.0 | `POINTER-32` |

表中列出的是各版本新增的保留字，下面的条目列出了部分不再保留的字；各版本的保留字表在其 Language Reference 中（HRLHLHARES01U005）。

- 不再保留：从 6.0 起 `PARSE`、`ENCODING` 以及 SQL 类型的名字（`SQL`、`TIMESTAMP`、`CHAR`、`BLOB` 等）；从 9.0 起 `FIXED`。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWME.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 JSON PIC X VALUE "j".
       01 FIXED PIC X VALUE "f".
       PROCEDURE DIVISION.
           DISPLAY JSON " " FIXED
           GOBACK.
```

```sh
cobaltite check --strict --dialect MF:VC-2.3-U2 NAMES.cbl
```

```text
NAMES.cbl: warning: 6:11: FIXED is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 2.3 Update 2 (MFLEVEL 18).
```

```sh
cobaltite check --strict --dialect MF:VC-9.0 NAMES.cbl
```

```text
NAMES.cbl: warning: 5:11: JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22).
```

不使用 `--strict` 时，同一个程序在 9.0 下可以运行：

```sh
cobaltite run --dialect MF:VC-9.0 NAMES.cbl
```

```text
j f
```

## 9.0 不再有的指令和方言名

**在 9.0 中，以下指令作为级别 22 没有的指令被拒绝：`HOSTSIGNS`、`DLL`、`KEEPINT`、`COMS85`、`CALLMCS`、`EDITOR` 和 `ENSUITE`。** 在 2.3 Update 2 中 `DLL`、`KEEPINT` 和 `COMS85` 可以运行；其余四个在那里也被拒绝，但各有各的原因。

```cobol
      $SET DLL
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GONE.
       PROCEDURE DIVISION.
           DISPLAY "ok"
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 GONE.cbl
```

```text
ok
```

```sh
cobaltite run --dialect MF:VC-9.0 GONE.cbl
```

```text
GONE.cbl:1:8: not supported: the option DLL, which is no directive of level 22: the contents of Visual COBOL and Enterprise Developer 8.0 and 9.0 do not have it
```

| 在 2.3 Update 2 中 | 在 9.0 中 | 在 9.0 中应写 |
| --- | --- | --- |
| `$SET DIALECT"COB370"` 可以运行 | 被拒绝：`not supported: the option DIALECT"COB370", which is the name of the dialect on its page in Enterprise Developer 2.1 to 2.3 Update 2 only (HRCDRHCDIRB3): from 3.0 on that page names it COBOL370, COBOL371 or COBOL372` | `$SET DIALECT"COBOL370"` |
| `$SET PERFORM-TYPE"COB370"` 可以运行 | 被拒绝：`not supported: the option PERFORM-TYPE"COB370", which is the name on the page of PERFORM-TYPE of Visual COBOL and Enterprise Developer 2.1 to 4.0 only (HRCDRHCDIR53): from 5.0 on it is COBOL370 alone` | `$SET PERFORM-TYPE"COBOL370"` |
| `$SET RECMODE"COB370"` 已经被拒绝：2.3 Update 1 到 11.0 的页面叫它 `COBOL370`（HRCDRHCDIR5H） | 被拒绝 | `$SET RECMODE"COBOL370"` |

## 赋值给未声明的字的 ASSIGN TO

**在 2.3 Update 2 中，程序没有声明数据项 `DATFIL` 时，`SELECT F ASSIGN TO DATFIL` 打开文件 `DATFIL`；在 9.0 中会被拒绝（`UFI027`）。** 把字换成字面量 `"DATFIL"`，声明 `DATFIL` 并在 `OPEN` 之前把文件名移进去，或者写 `ASSIGN TO EXTERNAL DATFIL`，它在外部环境中给出文件名（HRCDRHCDIR1D、HRLHLHPDF209）。用 `EXTERNAL` 时只有名字最后一个连字符之后的部分算数（HRLHLHPDF209）；Cobaltite 把这个名字取为大写（`EXTERNAL datfil` 打开 `DATFIL`），这是它自己的选择，手册的页面没有说明大小写。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASGN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO DATFIL.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 FR PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE "abcd" TO FR
           WRITE FR
           CLOSE F
           DISPLAY "written"
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 ASSIGN.cbl
```

```text
written
```

```sh
cobaltite run --dialect MF:VC-9.0 ASSIGN.cbl
```

```text
ASSIGN.cbl:6:31: not supported: a file assigned to DATFIL, which the program neither declares nor has anywhere else, … (UFI027 …)
```

## 不带值的 SSRANGE

**不带值的 `SSRANGE` 从 3.0 起是 `"2"`，在此之前是 `"1"`（HRCDRHCDIR6Q）。** 用 `"2"` 时，`LINKAGE SECTION` 中数据项的一部分必须在数据项之内结束；用 `"1"` 时可以一直到参数的一级 01 的末尾。[其他值和细节](directives.md#ssrange)。

```cobol
      $SET SSRANGE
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

```sh
cobaltite run --dialect MF:VC-2.3-U2 PARTS.cbl
```

```text
ATANAKA
```

```sh
cobaltite run --dialect MF:VC-9.0 PARTS.cbl
```

```text
PARTS.cbl:22:12: FIRST-BYTE(1:7) is not within its 1 characters
```

- 要得到 2.3 Update 2 的结果，写 `$SET SSRANGE"1"`。
- 两次运行中 Cobaltite 都提示 `run.byte-order` 和 `run.program-names` 属于仅作假设的规则。

## __unix、__windows 和 __native

**从 9.0 起，Micro Focus 按编译的平台定义 `__unix` 或 `__windows`，并为原生 COBOL 定义 `__native`（HRLHLHCOMP0N）；在 2.3 Update 2 中它们都没有定义。** Cobaltite 对两个平台分别计算条件：分支结果不同而又没有给出平台时，程序在运行前被拒绝。在规则文件中给出 `platform`，或者给出 `--define __unix` 或 `--define __windows`。`cobaltite java` 为 JVM 编译并定义 `__jvm`，所以翻译后的程序显示 `managed`。[`$IF` 和 `>>IF` 的条件](directives.md#if-和-if-的条件)。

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

```sh
cobaltite run --dialect MF:VC-2.3-U2 PLACE.cbl
```

```text
windows
```

```sh
cobaltite run --dialect MF:VC-9.0 --define __unix PLACE.cbl
```

```text
unix
```

- 不给 `--define __unix`、`--define __windows` 或平台规则时，9.0 的运行以 `not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles …` 停止；给 `--define __windows` 时显示 `windows`，用 `--rules unix.toml` 或 `--rules windows.toml` 时分别显示 `unix` 或 `windows`，退出码为 0。

## 其他结果和拒绝的变化

| 程序有什么 | `MF:VC-2.3-U2` | `MF:VC-9.0` | 页面 |
| --- | --- | --- | --- |
| 把 `PIC X(8) COMP-5` 移到字符（4.0） | 按 18 位运行 | 被拒绝（`UAR021`）：18 位或 19 位不确定 | HRLHLHPDF40Q、[数字](numbers.md) |
| `RECORD DELIMITER IS LINE-SEQUENTIAL`（4.0） | 这个子句不起作用 | 被拒绝（`UFI053`） | HRLHLHPDF209、[`RECORD DELIMITER`](record-delimiter.md) |
| 带 `ODOSLIDE` 时在可变长表之前有布尔数据项（5.0） | 允许 | 被拒绝 | HRCDRHCDIR4N、[指令](directives.md#odoslide-与布尔数据项) |
| `$SET P64` 和 `RETURN-CODE`（5.0） | 8 字节 | 除非 `$SET P64` 之后有 `RTNCODE-SIZE` 或 `NOP64`（`RTNCODE-SIZE` 给 4 或 8 字节，`NOP64` 给 4 字节），或规则文件中有 `platform = "unix"`（此时为 8 字节，除非 `NOP64` 或 `RTNCODE-SIZE` 另有规定），否则被拒绝；有 `platform = "windows"` 时单独的 `$SET P64` 被拒绝，消息会指出两页不一致，并说在 `P64` 之后给出 `RTNCODE-SIZE` | HRCDRHCDIR5S、[指针和 `RETURN-CODE`](directives.md#指针和-return-code-的大小) |
| `STOP RUN GIVING` 后的数据项（3.0） | 4 字节 | `RETURN-CODE` 的大小，即 `RTNCODE-SIZE` 给出的大小：`platform = "unix"` 时 8 字节（那里是默认值，不写 `$SET P64` 也是），除非 `NOP64` 或 `RTNCODE-SIZE` 另有规定；`platform = "windows"` 时 4 字节，除非 `NOP64` 或 `RTNCODE-SIZE` 另有规定；`RTNCODE-SIZE"4"` 给 4 字节，`RTNCODE-SIZE"8"` 给 8 字节，平台为 unix、windows 或未指定时都一样；`$SET P64` 后接 `RTNCODE-SIZE"4"` 或 `"8"` 时在任何平台上都给该大小，`$SET P64` 后接 `NOP64` 时在任何平台上都给 4 字节；单独的 `$SET P64` 在没有平台规则以及 Windows 上被拒绝，如 `$SET P64` 行所说 | HRLHLHPDFC06、HRCDRHCDIR5S、[运行的状态](status.md) |
| 对不存在的文件做 `OPEN EXTEND` | 建立文件，状态 05 | 相同 | HRLHLHPDF209、[文件](files.md) |

**在 9.0 中没有平台规则时，Cobaltite 从 `RTNCODE-SIZE` 取得 `STOP RUN GIVING` 后数据项的大小，但尚未应用 `P64` 的平台默认值（UNIX 上 8 字节，Windows 上 4 字节），也不在平台未知时拒绝：它取 `RTNCODE-SIZE` 的 4 字节默认值，除非给出 `NOP64` 或 `RTNCODE-SIZE`，`LENGTH OF RETURN-CODE` 以平台未知被拒绝。** 不写 `$SET P64` 也不写 `RTNCODE-SIZE` 时，4 字节的数据项可以运行（其值是退出状态），8 字节的数据项被拒绝，消息为 `RC after GIVING has to have the 4 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)`；`$SET RTNCODE-SIZE"2"` 拒绝 4 字节的数据项，消息为 `RC after GIVING has to have the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)`，2 字节的数据项可以运行；`$SET RTNCODE-SIZE"4"` 给 4 字节，并以 4 字节消息拒绝 8 字节的数据项，有 `platform = "unix"` 时也一样；`$SET RTNCODE-SIZE"8"` 运行 8 字节的数据项；`$SET NOP64` 给 4 字节，有 `platform = "unix"` 时也一样，单独使用或在 `$SET P64` 之后使用都如此。单独的 `$SET P64` 程序如上表 `$SET P64` 的行所说被拒绝；在 `P64` 之后写 `$SET RTNCODE-SIZE"4"` 或 `"8"`（同一 `$SET` 行或后面的行）时以 4 或 8 字节运行，在 `P64` 之后写 `$SET NOP64` 时以 4 字节运行，平台为 unix、windows 或未指定时都一样。`$SET NOP64`（单独使用或在 `$SET P64` 之后使用）为 `LENGTH OF RETURN-CODE` 显示 `0004`，`$SET RTNCODE-SIZE"2"`、`"4"` 和 `"8"` 分别显示 `0002`、`0004` 和 `0008`（退出码 0），没有平台规则、`platform = "unix"` 或 `platform = "windows"` 时都如此。在 2.3 Update 2 中，4 字节的数据项没有规则也能运行；有 `platform = "unix"` 时 8 字节的数据项也能运行（退出码 4）；没有平台规则或有 `platform = "windows"` 时，8 字节的数据项以 4 字节消息被拒绝（Cobaltite 在 3.0 之前的 `status_sizes` 是 `[4, area]`，unix 时 area 为 8）；没有 `RTNCODE-SIZE` 的 2 字节数据项被拒绝（4 字节，或在 2.3 Update 2 中 unix 时为 `4 or 8 bytes`）。请在规则文件中写 `platform = "unix"` 或 `platform = "windows"`。

## Cobaltite 不显示的内容

- **`OPTIMIZECURSORS` 从 3.0 起默认为 `YES`（GUID-9800783A），它改变带 `FOR UPDATE` 的 `WITH HOLD` 游标的锁。** Cobaltite 对此不作提示：`$SET SQL(OPTIMIZECURSORS=YES)` 在两个版本中都被接受，`SQL(OPTIMIZECURSORS=NO)` 被拒绝并给出 `not supported: the option SQL(OPTIMIZECURSORS=NO), with OPTIMIZECURSORS=NO, as its page (GUID-9800783A) tells only that it does what Visual COBOL did before 3.0`。
- **从 7.0 起，超过 62 KB 的记录给出级别 E 的 `COBCH0649`，但仍可运行**（Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0，"Significant Changes in Release 7.0"，第 123 页）。Cobaltite 不作提示，在两个版本中都运行这样的记录。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BIG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 BIG PIC X(64000) VALUE SPACES.
       PROCEDURE DIVISION.
           DISPLAY "ok " LENGTH OF BIG
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 BIG.cbl
```

```text
ok 000064000
```

```sh
cobaltite run --dialect MF:VC-9.0 BIG.cbl
```

```text
ok 000064000
```

- **两个外部程序对同一个名字的 typedef 定义不同时，从 4.0 起给出 `COBCH1888`**（Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0，"Significant Changes in Release 4.0"，第 133 页；这句话在第 135 页）。Cobaltite 对此不作提示。

## 8.0、9.0 和 10.0 版本

**在 8.0、9.0 和 10.0 中，`run`、`compile`、`java` 和 `layout` 不需要 `--rules MF` 就使用存储规则；从 3.0 到 7.0 仍然需要。** 8.0 和 9.0 的存储页面与 11.0 相同（HRCDRHCDIR61、HRCDRHCDIR1T、HRCDRHCDIR83、HRLHLHPDF40N、HRLHLHPDF40Q、HRLHLHCLANU935）；10.0 的英文页面与 12.0 的相同（[注 6](../dialects/compatibility-notes/README.md#note-6)）。

- `--dialect MF:VC-9.0` 可以运行、编译和翻译为 Java；`check` 不再有关于存储规则的警告；`layout` 和图中有偏移和长度。
- Micro Focus 的所有版本都用同一套语法分析。版本决定存储规则、`--strict` 报告的内容、指令的默认值、运行的规则，以及接受什么、拒绝什么：上面的结果中，`FASTINIT`、带 `OCCURS DEPENDING ON` 的 `INITIALIZE`、`DISPSIGN`、`SSRANGE`、`P64` 和 `RETURN-CODE`、`COMP-5` 到字符、`RECORD DELIMITER` 和 `ODOSLIDE` 随版本而变，并且从 9.0 起有 `__unix`、`__windows` 和 `__native` 这几个名字。
- 各版本保留哪些字见[严格模式](strict.md)；各版本的语法及其依据见[兼容性](../dialects/compatibility/README.md)。
