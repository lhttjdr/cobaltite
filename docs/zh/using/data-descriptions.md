# CONSTANT、REDEFINES、VALUE、EXTERNAL 或级别 78 被拒绝时

本文是英文版 [`docs/using/data-descriptions.md`](../../using/data-descriptions.md) 的翻译，以英文版为准。

Micro Focus 程序因为 `CONSTANT`、`REDEFINES`、`VALUE`、`EXTERNAL` 或级别 78 的常量被拒绝，而用旧版 Cobaltite 能运行时，应该修改或设置什么。

相关：[规则及其页面](../dialects/compatibility/README.md#micro-focus-的-perform缩写条件和-set-to-true) · [没有手册能决定的点](../unspecified-behaviour.md#已登记的点) · [有两个数的 VALUE](value.md) · [文档目录](../README.md#文档目录)

**Micro Focus 的手册在所有版本中都禁止这些写法。** `run`、`compile` 和 `java` 拒绝程序，不执行任何东西；`check` 和 `lint` 报告同样的内容。其他方言不变。

如果程序缺少 copybook，这些消息只是 `check` 的警告：缺少的 copybook 中可能有所需的内容。`run` 会在缺少的 copybook 处停止。

## 受影响的程序

| 程序中有 | 旧版 | 现在的拒绝消息 | 应该怎么做 |
| --- | --- | --- | --- |
| 改变带 `CONSTANT` 的项的语句。也包括：`CALL … RETURNING` 该项、`FILE STATUS`、`CRT STATUS`、屏幕中的 `USING` 或 `TO`，以及 `PROCEDURE DIVISION USING` 或 `ENTRY … USING` 一个 `WORKING-STORAGE SECTION` 或 `FILE SECTION` 中的常量 | 该项被改变 | `K cannot be given a value, as it is described with CONSTANT` | 去掉 `CONSTANT`，或[改变副本](#被改变的常量)。形参应在 `LINKAGE SECTION` 中描述 |
| 改变基本 `TYPEDEF` 带有 `CONSTANT` 的项、含有它的组项（没有其他项与常量共用存储时 `INITIALIZE` 除外）或它的重定义 | 该项被改变 | `U cannot be given a value, as its type T is described with CONSTANT` | 从类型中去掉 `CONSTANT`，或逐个改变组中的其他项 |
| `INITIALIZE` 一个组，其中有基本类型带 `CONSTANT` 的项和与它共用存储的另一项，如 `V0 PIC X`、`V1 REDEFINES V0 USAGE T`、`V2 PIC X` | 通过另一项改变了常量的字节 | `V0 cannot be given a value, as V1, which shares its storage and whose type T is described with CONSTANT, would change` | 从类型中去掉 `CONSTANT`，或逐个初始化 `V1` 旁边的项（`V2`） |
| `SET ADDRESS OF L TO ADDRESS OF K`，`K` 带有 `CONSTANT` | `L` 使用该常量的存储 | `the address of K cannot be given to L, as K is described with CONSTANT` | 把 `K` 传送到另一个项，取那个项的地址 |
| `CONSTANT` 不在级别 01 且有名字时（级别 21 起的 `05 CONSTANT` 没有名字，不是常量，见下文）、位于其他节、没有 `VALUE`，或与 `COMP-1`、`COMP-2`、`PIC 1`、指针、`REDEFINES`、`EXTERNAL-FORM`、索引名、`THREAD-LOCAL` 或表中的表同用 | 与没有该词的项相同 | `K cannot have CONSTANT, as it has no VALUE`，或其他原因 | 按消息所说：大多是去掉 `CONSTANT` 或加上 `VALUE` |
| 对带 `CONSTANT` 的项使用 `REDEFINES` | 它位于该常量之上 | `B cannot redefine K, which is described with CONSTANT` | 去掉两个子句之一：去掉 `CONSTANT` 一词，或去掉 `REDEFINES` 并把常量传送到另一个项 |
| `REDEFINES` 与其对象之间有另一个项 | 它位于其对象之上 | `C cannot redefine A, as B, which is between the two, has storage of its own` | [紧接在对象之后](#位于另一个项之后的-redefines) |
| 带 `REDEFINES` 的项或其中的项带有 `VALUE`。条件名（级别 88）的 `VALUE` 除外 | 它覆盖了被重定义项的初值。在 `LINKAGE SECTION` 中，只有对该项的 `INITIALIZE … TO VALUE` 才使用它 | `C cannot have VALUE, as B, which it is in, redefines A` | [按消息所说](#重定义中的-value)：用 `MOVE`，或把 `VALUE` 写在字节相同的项上 |
| 组项带有 `VALUE`，其中的项也带有 `VALUE`。条件名（级别 88）的 `VALUE` 除外 | 存储先有组项的值，再被该项的值覆盖 | `A cannot have VALUE, as G, which it is in, has one` | [只保留其中一个](#组项及其中的项的-value) |
| `EXTERNAL` 记录中，或 `EXTERNAL` 文件的记录中带有 `VALUE`。条件名（级别 88）的 `VALUE` 除外 | 该项以空格开始，没有这个值。只有 `INITIALIZE … TO VALUE` 才使用它 | `A cannot have VALUE, as E, which it is in, is EXTERNAL` | [用 `MOVE` 赋值](#external-记录中的-value) |
| `EXTERNAL` 用在级别 77 或级别 01 以下、`LINKAGE SECTION` 中、文件的记录上、没有名字的项上，或与 `REDEFINES`、`THREAD-LOCAL` 同用 | 在级别 01 以下、`LINKAGE SECTION` 中以及与 `REDEFINES` 同用时它被忽略：其他程序看不到该项。在级别 77 以及与 `THREAD-LOCAL` 同用时它起作用。其余写法以 `EXTERNAL here` 被拒绝 | `E cannot be EXTERNAL, as it is of level 77 and not 01`，或其他原因 | [在级别 01 描述它](#级别-01-以下的-external)，或按消息所说 |
| `78 L VALUE LENGTH OF G`，而组项 `G` 之后还没有任何项 | 整个组项的长度，也包括常量之后的项 | `L has LENGTH OF G, a group which is not complete there` | [把级别 78 放在下一个项之后](#组项的长度) |
| 对后面才描述的项使用 `LENGTH OF`、`SIZE OF` 或 `START OF` | 该项的值 | `L has LENGTH OF G, which is described only after it` | 把级别 78 放在该项之后 |
| 在描述之前使用级别 78：在 `VALUE`、条件名、文件描述、`SELECT`、屏幕或另一个级别 78 中 | 它的值 | `K is used before it has been described` | 把它的描述项放在前面，或直接写值。对于文件描述，可以放在 `FILE SECTION` 之前的 `WORKING-STORAGE SECTION` 中；在 `ENVIRONMENT DIVISION` 中只能写值 |
| `ACCEPT A FROM B`，B 带 `CONSTANT` | B 因被写入而被拒绝 | 没有提示：B 只被读取 | — |
| `ENTER "f" OF B USING A`，B 带 `CONSTANT` | B 被拒绝 | 没有提示：B 是文件助忆名，不使用 | — |
| `JSON PARSE D INTO G SUPPRESS X OF G`，X 的类型带 `CONSTANT` | X 和 G 被拒绝 | 没有提示：X 不参与赋值，G 的写入不计 X | — |
| 线程的 `START ... ON EXCEPTION N` 或 `INVOKE ... ON EXCEPTION N`，N 带 `CONSTANT`，且在 `RETURNING` 或 `GIVING`（`INVOKE`），或 `RETURNING`、`IDENTIFIED`、`STATUS`（`START`）之后 | N 因被写入而被拒绝 | 没有提示：N 是开放的（`any`） | — |

对于基本类型带 `CONSTANT` 的项，以下写法可以运行（组类型带 `CONSTANT` 见下表中的 `UDT075`）：

- `READ` 记录中有这种项的文件，以及向该文件的另一条记录 `MOVE`。这时该项可能改变；
- 组的 `INITIALIZE`，带任何短语都可以：常量保持其值，其他项被初始化，因为不能作为 `MOVE` 接收项的项会被跳过（HRLHLHPDF90B）。只有当组中另一个项与常量共用存储时才被拒绝，消息见上表；组类型带 `CONSTANT` 时按 `UDT075` 拒绝；
- 组的一部分，`MOVE … TO V(1:3)`，以及通过指针的改变。该项会改变；
- 级别 21 起的 `05 CONSTANT PIC X VALUE "Q"`：该描述项没有名字，`CONSTANT` 的规则把级别号后面的词当作名字，因此不适用 `CONSTANT` 规则，`INITIALIZE G WITH FILLER` 把它作为 FILLER 初始化。

## 名为 CONSTANT 的项

**从 Micro Focus 的级别 21 起，`01 CONSTANT` 是一个没有名字的项**：`CONSTANT` 是保留字（Visual COBOL 10.0 到 12.0 的表，fac1742952204520），所以这个词是子句。使用该项名字的语句被拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CONSTANT PIC X(4) VALUE "OPEN".
       PROCEDURE DIVISION.
           DISPLAY CONSTANT
           STOP RUN.
```

`CONSTANT is not defined: the word is reserved from level 21 on (fac1742952204520), so 01 CONSTANT is an item without a name: give the item another name, or write $SET REMOVE"CONSTANT" before the program`

- 给该项换一个名字。
- 或在程序之前写 `$SET REMOVE"CONSTANT"`：这个词就又是名字。
- 在级别 21 以下，例如 `--dialect MF:VC-2.3`，程序原样运行。
- 使用 `--dialect MF` 和旧版的 `--rules`（带 `syntax = "MF:VC-2.3"` 的规则文件）时，源方言仍是最新级别的 Micro Focus：该词仍是保留字，并给出这条消息。要使用旧版词表，请写 `--dialect MF:VC-2.3`：程序原样运行。

## 没有手册能决定的写法

四种写法默认拒绝，可以在给出警告的情况下接受：

| 程序中有 | 点 | 应该怎么做 |
| --- | --- | --- |
| `SET ADDRESS OF L`、`CALL "CBL_ALLOC_MEM" USING ADDRESS OF L …`，或带 `SET(ADDRESS OF L)` 或 `ADDRESS CWA(ADDRESS OF L)` 的 `EXEC CICS`，`L` 带有 `CONSTANT` | `UDT073` | 从 `L` 去掉 `CONSTANT`，或设置该点 |
| `LINKAGE SECTION` 中级别 01 或 77 的 `REDEFINES`，中间有另一条记录 | `UDT074` | 紧接在对象之后，或设置该点 |
| 改变 `TYPEDEF` 为带 `CONSTANT` 的组的项 | `UDT075` | 从类型中去掉 `CONSTANT`，或设置该点 |
| 在嵌套程序中，级别 78 在其描述项之前被使用，而外层程序有同名的 `GLOBAL` 级别 78 | `UDT077` | 把描述项放在前面，或给两者之一改名。该点取外层的常量；旧版在 `PICTURE` 和 `OCCURS` 中取外层的，在 `VALUE` 中取后面的 |

要保留旧版的结果，使用 `--unspecified UDT074=unguaranteed`。在项目中则写在 `cobaltite.toml` 里，由 `cobaltite run --project . NAME.cbl` 读取：

```toml
[unspecified]
rules = { UDT074 = "unguaranteed" }
```

## 被改变的常量

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONST1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE CONSTANT PIC 9(3) VALUE 19.
       01 NEW-RATE PIC 9(3).
       PROCEDURE DIVISION.
           ADD 1 TO RATE
           DISPLAY RATE
           STOP RUN.
```

消息是 `RATE cannot be given a value, as it is described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move RATE to another item and change that`。

- 如果 `RATE` 应该改变，去掉 `CONSTANT` 一词：程序显示 020。
- 如果它应该保持不变，改变副本：`MOVE RATE TO NEW-RATE` 和 `ADD 1 TO NEW-RATE`。

## 组项的长度

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONST2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER.
           05 CUST-NO PIC 9(6).
           05 CUST-NAME PIC X(20).
       78 CUST-LEN VALUE LENGTH OF CUSTOMER.
       01 TOTALS PIC 9(4).
       PROCEDURE DIVISION.
           DISPLAY CUST-LEN
           STOP RUN.
```

消息是 `CUST-LEN has LENGTH OF CUSTOMER, a group which is not complete there (HRLHLHPDF40R): put the level 78 behind the next item of the same or a lower level number, or describe such an item between the two`。

- 把级别 78 的那一行放在 `TOTALS` 之后：程序显示 26。
- 如果后面没有项，就在组项之后描述一个，例如 `01 FILLER PIC X.`

## 位于另一个项之后的 REDEFINES

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONST3.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC X(4) VALUE "0042".
       01 COUNTER PIC 9(4).
       01 AMOUNT-N REDEFINES AMOUNT PIC 9(4).
       PROCEDURE DIVISION.
           DISPLAY AMOUNT-N
           STOP RUN.
```

消息是 `AMOUNT-N cannot redefine AMOUNT, as COUNTER, which is between the two, has storage of its own (HRLHLHPDF40K): put AMOUNT-N right behind AMOUNT`。

- 把 `AMOUNT-N` 的那一行紧接在 `AMOUNT` 之后：程序显示 0042。

## 重定义中的 VALUE

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUE1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-DATE PIC X(8).
       01 ORDER-PARTS REDEFINES ORDER-DATE.
           05 ORDER-YEAR PIC 9(4) VALUE 2026.
           05 ORDER-MONTH PIC 99 VALUE 12.
           05 ORDER-DAY PIC 99 VALUE 31.
       PROCEDURE DIVISION.
           DISPLAY ORDER-DATE
           STOP RUN.
```

消息是 `ORDER-YEAR cannot have VALUE, as ORDER-PARTS, which it is in, redefines ORDER-DATE (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out, and give the value with a statement, such as MOVE`，另外两个项也各有一条同样的消息。

- 去掉这三个 `VALUE` 子句，在程序开始处写 `MOVE 2026 TO ORDER-YEAR` 等语句。程序显示 20261231。
- 在被多次调用的程序中，`VALUE` 只生效一次。`MOVE` 也应只执行一次：描述 `01 STARTED PIC X VALUE "N".`，把它放在 `IF STARTED = "N"` 之中，并在其后写 `MOVE "Y" TO STARTED`。
- 如果所有项都是不带符号的 `DISPLAY`，像这里一样，也可以只在被重定义的项上写一个 `VALUE`：`01 ORDER-DATE PIC X(8) VALUE "20261231".` 程序显示 20261231。
- 如果两者的值相同，去掉重定义的 `VALUE`：结果不变。
- 如果被重定义的项已经有另一个 `VALUE`，旧版以重定义的值开始。如果程序本应以前一个值开始，就去掉重定义的 `VALUE`；否则用 `MOVE` 赋予它的值。
- 如果两个项的种类不同，例如 `PIC 9(8) COMP` 重定义 `PIC X(4)`，不要把 `VALUE` 移到另一个项上：那样得到的是别的字节。对于指针，写 `SET … TO NULL`。
- 去掉 `VALUE` 之后，对这种项的 `INITIALIZE … ALL TO VALUE` 不再改变它：在那里改写 `MOVE`。

## 组项及其中的项的 VALUE

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUE2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTALS VALUE SPACES.
           05 TITLE-LINE PIC X(5).
           05 AMOUNT PIC 9(3) VALUE ZERO.
       PROCEDURE DIVISION.
           DISPLAY TOTALS
           STOP RUN.
```

消息是 `AMOUNT cannot have VALUE, as TOTALS, which it is in, has one (HRLHLHPDF40R): leave VALUE out, or leave it out of TOTALS and give the other items in TOTALS a VALUE of their own`。

- 要保持旧版的结果，去掉组项的 `VALUE`，给每个项写上自己的值：`05 TITLE-LINE PIC X(5) VALUE SPACES.` 程序显示五个空格和 000。请检查组中的每个项：没有 `VALUE` 的项以前得到的是组项的字节。
- 如果组项的值才是正确的，就去掉该项的 `VALUE`。

## EXTERNAL 记录中的 VALUE

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUE3.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 COUNTERS EXTERNAL.
           05 RUN-NO PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           DISPLAY RUN-NO
           STOP RUN.
```

消息是 `RUN-NO cannot have VALUE, as COUNTERS, which it is in, is EXTERNAL (HRLHLHPDF409): leave VALUE out, and give the value with a statement, such as MOVE`。

- 去掉 `VALUE`，在最先运行的程序开始处写 `MOVE 1 TO RUN-NO`。程序显示 0001；旧版显示四个空格。
- `INITIALIZE COUNTERS ALL TO VALUE` 以前确实把 `VALUE` 赋给该项。去掉 `VALUE` 之后，它不再改变该项：在那里改写 `MOVE 1 TO RUN-NO`。
- 不要在使用该记录的其他程序中也这样写，否则它们会把该项改回去。

## 级别 01 以下的 EXTERNAL

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTERN1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHARED-ITEMS.
           05 STATE-CODE EXTERNAL PIC X(4).
       PROCEDURE DIVISION.
           MOVE "OPEN" TO STATE-CODE
           DISPLAY STATE-CODE
           STOP RUN.
```

消息是 `STATE-CODE cannot be EXTERNAL, as it is of level 05 and not 01 (HRLHLHPDF402): describe it at level 01, or leave EXTERNAL out`。

- 如果其他程序需要看到该项，就在组项之外描述为 `01 STATE-CODE EXTERNAL PIC X(4).`。这样它就不再是组项的一部分。旧版让每个程序各有自己的项，所以这些程序会第一次看到彼此的值。
- 如果程序在旧版中运行正确，那么它用的是自己的项：去掉 `EXTERNAL`。
- 级别 77 的项改为级别 01，仍是同一个项。
