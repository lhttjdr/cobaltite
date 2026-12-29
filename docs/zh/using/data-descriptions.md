# CONSTANT、REDEFINES 或级别 78 被拒绝时

本文是英文版 [`docs/using/data-descriptions.md`](../../using/data-descriptions.md) 的翻译，以英文版为准。

Micro Focus 程序因为 `CONSTANT`、`REDEFINES` 或级别 78 的常量被拒绝，而用旧版 Cobaltite 能运行时，应该修改或设置什么。

相关：[规则及其页面](../dialects/compatibility/README.md) · [没有手册能决定的点](../unspecified-behaviour.md#已登记的点) · [有两个数的 VALUE](value.md) · [文档目录](../README.md#文档目录)

**Micro Focus 的手册在所有版本中都禁止这些写法。** `run`、`compile` 和 `java` 拒绝程序，不执行任何东西；`check` 和 `lint` 报告同样的内容。其他方言不变。

如果程序缺少 copybook，这些消息只是 `check` 的警告：缺少的 copybook 中可能有所需的内容。`run` 会在缺少的 copybook 处停止。

## 受影响的程序

| 程序中有 | 旧版 | 现在的拒绝消息 | 应该怎么做 |
| --- | --- | --- | --- |
| 改变带 `CONSTANT` 的项的语句，也包括 `CALL … RETURNING` 该项、`FILE STATUS`，以及 `PROCEDURE DIVISION USING` 一个 `WORKING-STORAGE SECTION` 中的常量 | 该项被改变 | `K cannot be given a value, as it is described with CONSTANT` | 去掉 `CONSTANT`，或[改变副本](#被改变的常量)。形参应在 `LINKAGE SECTION` 中描述 |
| 改变基本 `TYPEDEF` 带有 `CONSTANT` 的项、含有它的组项或它的重定义 | 该项被改变 | `U cannot be given a value, as its type T is described with CONSTANT` | 从类型中去掉 `CONSTANT`，或逐个改变组中的其他项 |
| `SET ADDRESS OF L TO ADDRESS OF K`，`K` 带有 `CONSTANT` | `L` 使用该常量的存储 | `the address of K cannot be given to L, as K is described with CONSTANT` | 把 `K` 传送到另一个项，取那个项的地址 |
| `CONSTANT` 不在级别 01、位于其他节、没有 `VALUE`，或与 `COMP-1`、`COMP-2`、`PIC 1`、指针、`REDEFINES`、`EXTERNAL-FORM`、索引名、`THREAD-LOCAL` 或表中的表同用 | 与没有该词的项相同 | `K cannot have CONSTANT, as it has no VALUE`，或其他原因 | 按消息所说：大多是去掉 `CONSTANT` 或加上 `VALUE` |
| `REDEFINES` 与其对象之间有另一个项 | 它位于其对象之上 | `C cannot redefine A, as B, which is between the two, has storage of its own` | [紧接在对象之后](#位于另一个项之后的-redefines) |
| `78 L VALUE LENGTH OF G`，而组项 `G` 之后还没有任何项 | 整个组项的长度，也包括常量之后的项 | `L has LENGTH OF G, a group which is not complete there` | [把级别 78 放在下一个项之后](#组项的长度) |
| 对后面才描述的项使用 `LENGTH OF`、`SIZE OF` 或 `START OF` | 该项的值 | `L has LENGTH OF G, which is described only after it` | 把级别 78 放在该项之后 |
| 在描述之前使用级别 78：在 `VALUE`、条件名、文件描述、`SELECT`、屏幕或另一个级别 78 中 | 它的值 | `K is used before it has been described` | 把它的描述项放在前面，或直接写值。对于文件描述，可以放在 `FILE SECTION` 之前的 `WORKING-STORAGE SECTION` 中；在 `ENVIRONMENT DIVISION` 中只能写值 |

如果文件的记录中有类型带 `CONSTANT` 的项，`READ` 该文件仍与以前一样运行。

## 没有手册能决定的写法

三种写法默认拒绝，可以在给出警告的情况下接受：

| 程序中有 | 点 | 应该怎么做 |
| --- | --- | --- |
| `SET ADDRESS OF L`，或带 `SET(ADDRESS OF L)` 或 `ADDRESS CWA(ADDRESS OF L)` 的 `EXEC CICS`，`L` 带有 `CONSTANT` | `UDT073` | 从 `L` 去掉 `CONSTANT`，或设置该点 |
| `LINKAGE SECTION` 中级别 01 或 77 的 `REDEFINES`，中间有另一条记录 | `UDT074` | 紧接在对象之后，或设置该点 |
| 改变 `TYPEDEF` 为带 `CONSTANT` 的组的项 | `UDT075` | 从类型中去掉 `CONSTANT`，或设置该点 |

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
