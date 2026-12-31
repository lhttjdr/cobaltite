# Micro Focus 的用户函数

源文件用 `FUNCTION-ID` 定义的函数，只要与引用它的程序在同一个源文件中，并且写在该程序之前，就能用 `run` 执行，也能编译执行。Java 拒绝这样的源文件。

相关：[字符串与函数](strings-functions.md) · [手册没有确定的行为](../unspecified-behaviour.md) · [全部文档](../README.md)

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION ADDUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = ADDUP (X 30).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
00042
```

- **定义：** 首部要有 `RETURNING`，后面是 `LINKAGE` 中的数据项（HRLHLHDPF602）。`GOBACK`、`EXIT FUNCTION` 和最后一条语句结束函数，程序得到返回项的值（HRLHLHPDF907）。
- **实参：** 描述与形参相同的数据项按引用传递：函数改变的内容，在程序中也随之改变。字面量、表达式或常量以副本传递，副本像执行 `COMPUTE` 或 `MOVE` 那样得到值（HRLHLHPDF620S005）。
- **状态：** `WORKING-STORAGE` 的值从一次引用保留到下一次（HRLHLHCPRO01U052）。

## 名称必须写在 REPOSITORY 中

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = ADDUP (X 30).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
ADDUP is a function of this source, but REPOSITORY does not name it, which it has to (HRLHLHCLANU013): write CONFIGURATION SECTION. REPOSITORY. FUNCTION ADDUP. in the environment division
```

- **处理办法：** 在每个引用该函数的程序中写上第一个例子里的段落 `REPOSITORY. FUNCTION ADDUP.`。内含的程序不必自己再写。
- **使用 `DIALECT"ENTCOBOL"` 时**，带有该词的引用 `FUNCTION ADDUP (X 30)` 不需要这个段落（Visual COBOL 12.0 的 `qve1742953075164`）。与内部函数同名的函数在那里仍然需要。
- **定义写在程序之后** 时会被拒绝：请移到程序之前（HRLHLHPDF206）。
- **描述与形参不同的数据项** 会被拒绝，例如用 `PIC 9(4)` 对应 `PIC 9(5)`（HRLHLHPDF620S004）。两者都是数值时，请给出表达式，如 `(X + 0)`；否则先用 `MOVE` 送到描述与形参相同的数据项。`BINARY-LONG` 与 `PIC S9(9) COMP-5` 是两种描述；`BINARY-LONG` 与 `BINARY-LONG SIGNED` 是同一种。

## 没有页面说明的点

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 R PIC 9(4).
PROCEDURE DIVISION USING KIND RETURNING R.
    IF KIND = "A" MOVE 100 TO R.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE PRICE ("A") TO Z.
    DISPLAY Z.
    MOVE PRICE ("B") TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
0100
not supported: the returning item R of the function PRICE is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it (UCA081 …)
```

| 代码 | 内容 | 处理办法 |
| --- | --- | --- |
| `UCA081` | 使用了结果，而函数没有给它赋值 | 在每个分支中给返回项赋值。`--unspecified UCA081=unguaranteed` 对数值取零，对其他取空格，并给出警告 |
| `UCA079` | 对函数的名称使用 `CALL` 或 `CANCEL` | 改为引用函数；没有级别接受它 |
| `UCA080` | 程序与函数同名 | 给其中一个换个名称；没有级别接受它 |

如何设置级别，见[没有手册说明的行为](../unspecified-behaviour.md)。

## 形参的一部分

函数中含有像 `P (1:N)` 这样可能超出形参的部分时，目前还不支持。从 3.0 起，请在函数之前写 `$SET SSRANGE"2"`：这样，运行会在超出数据项的部分处结束（HRCDRHCDIR6Q）。

```cobol
$SET SSRANGE"2"
IDENTIFICATION DIVISION.
FUNCTION-ID. STARS.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(3).
01 N PIC 9.
01 R PIC 9.
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE ALL "*" TO P (1:N).
    MOVE N TO R.
    GOBACK.
END FUNCTION STARS.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION STARS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(3) VALUE "abc".
01 M PIC 9 VALUE 2.
01 Z PIC 9.
PROCEDURE DIVISION.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    MOVE 4 TO M.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    STOP RUN.
END PROGRAM MAIN.
```

```text
**c
P(1:4) is not within its 3 characters
```

在 3.0 之前，请在形参上描述一个表，即 `01 V REDEFINES P. 05 C PIC X OCCURS n.`，并使用 `C (I)`（HRCDRHCDIR1H）：

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. STARS.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(3).
01 V REDEFINES P.
   05 C PIC X OCCURS 3.
01 N PIC 9.
01 R PIC 9.
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE "*" TO C (N).
    MOVE N TO R.
    GOBACK.
END FUNCTION STARS.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION STARS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(3) VALUE "abc".
01 M PIC 9 VALUE 2.
01 Z PIC 9.
PROCEDURE DIVISION.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    MOVE 4 TO M.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    STOP RUN.
END PROGRAM MAIN.
```

```text
a*c
a subscript of C is 4, and has to be from 1 to 3
```

## 调用程序的函数

函数中的 `CALL` 与程序中的一样，各种写法都可用（HRLHLHPDF804）。被调用的程序得到按引用传递的内容的存储：函数自己的数据项、形参，或者返回项，而返回项必须先有值。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 R PIC 9(4).
PROCEDURE DIVISION USING KIND RETURNING R.
    MOVE 0 TO R.
    CALL "TARIFF" USING KIND R.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE PRICE ("A") TO Z.
    DISPLAY Z.
    MOVE PRICE ("B") TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING KIND AMOUNT.
    EVALUATE KIND
        WHEN "A" MOVE 100 TO AMOUNT
        WHEN "B" MOVE 250 TO AMOUNT
    END-EVALUATE.
    GOBACK.
END PROGRAM TARIFF.
```

```text
0100
0250
```

有五类程序会停止，各有自己的消息：

| 受影响的程序 | 消息 | 改法 |
| --- | --- | --- |
| 引用旁边有一个数据项或寄存器，而被调用的程序可能改变它（[哪些](#被调用的程序可能改变什么)） | `the function F can change the operand E beside it`、`can change the receiver E, which is an operand too`、`can change E, which tells where the receiver T (E) is`；运行之前 | 在前一条语句中把结果 `MOVE` 到一个数据项 |
| 引用之后查看程序的 `RETURN-CODE`，而[函数从它的 `CALL` 得到了另一个值](#函数之后的-return-code) | `RETURN-CODE is used after the function F, …`；在查看处 | 在函数中写 `CALL … GIVING` 一个数据项 |
| 被调用的程序在函数返回之前又引用该函数 | `not supported yet: the function F is activated again by S before it came back; write it as a loop`；在第二次引用处 | 写成循环 |
| 返回项还没有值就被传递 | `the returning item R of the function F is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it (UCA081 …)`；在 `CALL` 处 | 在 `CALL` 之前写 `MOVE 0 TO R` 或 `MOVE SPACES TO R` |
| `CALL` 传递 `P (1:N)`、`ADDRESS OF P` 或 `RETURN-CODE` | 函数 `has P (1:N), which can go beyond P`、`has ADDRESS OF`、`uses RETURN-CODE`；运行之前 | 改用 `WORKING-STORAGE` 中的数据项 |

### 被调用的程序可能改变什么

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 AMOUNT PIC 9(4).
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    CALL "TARIFF" USING AMOUNT.
    COMPUTE R = QTY * AMOUNT.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 FEE PIC 9(4).
01 Z PIC 9(6).
PROCEDURE DIVISION.
    CALL "TARIFF" USING FEE.
    COMPUTE Z = FEE + PRICE (QTY).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING AMOUNT.
    MOVE 100 TO AMOUNT.
    GOBACK.
END PROGRAM TARIFF.
```

```text
not supported yet: the function PRICE can change the operand FEE beside it; MOVE its result to an item in a statement before, and use the item
```

没有任何手册页说明语句是在函数之前还是之后取 `FEE` 的值。`TARIFF` 之前得到过 `FEE`，可能保存了它的地址。分成两条语句就清楚了：

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 AMOUNT PIC 9(4).
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    CALL "TARIFF" USING AMOUNT.
    COMPUTE R = QTY * AMOUNT.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 FEE PIC 9(4).
01 Z PIC 9(6).
PROCEDURE DIVISION.
    CALL "TARIFF" USING FEE.
    MOVE PRICE (QTY) TO Z.
    COMPUTE Z = FEE + Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING AMOUNT.
    MOVE 100 TO AMOUNT.
    GOBACK.
END PROGRAM TARIFF.
```

```text
000400
```

在调用程序的函数旁边，以下内容会被拒绝：

- `EXTERNAL` 数据项、`EXTERNAL` 文件的记录，以及使用指令 `EXTINDEX`（到级别 12 为止）时 `EXTERNAL` 表的索引；
- 如果函数把形参继续传递出去：实参所在 01 层中的各项；
- 本源程序交出去的 01 层中的数据项，包括由外层程序或内含程序交出的：在 `CALL` 中按引用传递、写在 `RETURNING` 或 `GIVING` 之后、用于 `ADDRESS OF`，或者传给会继续传递它的函数。带引用形参的节的 `PERFORM` 以及 `INVOKE` 也算。表的索引和寄存器（如 `RETURN-CODE`）以同样的方式交出时同样算；
- 如果该程序或它外层的程序是 `RECURSIVE` 或有 `LOCAL-STORAGE SECTION`，因而可能再次被调用：除 `LOCAL-STORAGE` 中的数据项以外的所有数据项、所有索引和所有寄存器。

其他的都能运行，例如两者在同一记录中的 `QTY * PRICE (ITEM)`，只要函数不把 `ITEM` 传递出去。只接收结果的接收项也能运行，例如 `COMPUTE FEE = PRICE (QTY)`。

### 函数之后的 RETURN-CODE

没有 `GIVING` 的 `CALL` 把被调用程序的代码放进函数的 `RETURN-CODE`。没有任何手册页说明引用该函数的程序此后是否也有这个值。因此两个数不同时，查看 `RETURN-CODE` 会使运行停止。运行结束也算一次查看，因为这个数会交给系统：

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF PIC S9(9) COMP-5.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    MOVE 0 TO R.
    CALL "TARIFF" USING QTY R.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 Z PIC 9(6).
PROCEDURE DIVISION.
    MOVE PRICE (QTY) TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 AMOUNT PIC 9(6).
PROCEDURE DIVISION USING QTY AMOUNT.
    COMPUTE AMOUNT = QTY * 100.
    MOVE 4 TO RETURN-CODE.
    GOBACK.
END PROGRAM TARIFF.
```

```text
000300
not supported yet: RETURN-CODE is used after the function PRICE, which has the RETURN-CODE 4 of a program which it called, while MAIN has 0; give the CALL in PRICE the phrase GIVING with an item, which takes the number
```

有 `GIVING` 时，这个数放进函数的一个数据项，程序的 `RETURN-CODE` 保持不变。该数据项为 `PIC S9(9) COMP-5`；`RETURN-CODE` 为 8 字节时（如使用 `P64`）为 `PIC S9(18) COMP-5`：

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF PIC S9(9) COMP-5.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    MOVE 0 TO R.
    CALL "TARIFF" USING QTY R GIVING CODE-OF.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 Z PIC 9(6).
PROCEDURE DIVISION.
    MOVE PRICE (QTY) TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 AMOUNT PIC 9(6).
PROCEDURE DIVISION USING QTY AMOUNT.
    COMPUTE AMOUNT = QTY * 100.
    MOVE 4 TO RETURN-CODE.
    GOBACK.
END PROGRAM TARIFF.
```

```text
000300
```

- **给 `RETURN-CODE` 一个值**：在引用之后、查看之前写 `MOVE 0 TO RETURN-CODE` 等，也可以。
- **库例程**：给出状态的例程（如 `CBL_TOUPPER`）与程序一样算。它给出 0，所以程序的值为 0 时不会停止。

## 组项作为结果

返回项可以是组项，其中包含什么数据项都可以，但[有六种会被拒绝](#目前还没有的)。对结果的 `MOVE` 与从任何组项传送一样，原样取其字节（HRLHLHPDFA02）：

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. COLOURS.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 R.
   05 HOW-MANY PIC 9.
   05 FILLER PIC X.
   05 NAME-OF PIC X(5) OCCURS 1 TO 5 DEPENDING ON HOW-MANY.
PROCEDURE DIVISION USING KIND RETURNING R.
    MOVE SPACES TO R.
    MOVE 2 TO HOW-MANY.
    MOVE "red" TO NAME-OF (1).
    MOVE "blue" TO NAME-OF (2).
    GOBACK.
END FUNCTION COLOURS.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION COLOURS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G.
   05 HOW-MANY PIC 9.
   05 FILLER PIC X.
   05 NAME-OF PIC X(5) OCCURS 1 TO 5 DEPENDING ON HOW-MANY.
PROCEDURE DIVISION.
    MOVE COLOURS ("A") TO G.
    DISPLAY HOW-MANY " " NAME-OF (1) NAME-OF (2).
    STOP RUN.
END PROGRAM MAIN.
```

```text
2 red  blue
```

**组项的每个字节都要有值**，因为 `MOVE` 会取全部字节。否则运行以 `UCA081` 停止，位置在该 `MOVE` 处，或在函数中传递该组项的 `CALL` 处：

| 没有值的字节 | 在函数中先写什么 |
| --- | --- |
| `OCCURS DEPENDING ON` 省去的元素：按最大长度计算（HRLHLHPDF620S007） | 在给计数和元素赋值之前写 `INITIALIZE R` 或 `MOVE SPACES TO R` |
| `FILLER` | `INITIALIZE R WITH FILLER` 或 `MOVE SPACES TO R`。只写 `INITIALIZE R` 时 `FILLER` 保持原样（HRLHLHPDF90B） |
| 使用 `IBMCOMP` 时 `SYNCHRONIZED` 数据项前面的字节（不用时 `SYNCHRONIZED` 只起说明作用） | `MOVE LOW-VALUES TO R` |

**`PIC X` 结果与 DBCS 类数据项比较，或在 `NCHAR"2"` 下与 NCHAR 类数据项比较**，会被拒绝，与 `PIC X` 数据项的同样比较一致：“Each operand must be either a group item or of class DBCS”（HRLHLHDBCS0ZU902）。请把结果 `MOVE` 到一个组项，再用它比较。组项结果可以使用。在 `NCHAR"2"` 下，与任何组项一样，它的长度必须与被比较的数据项相同（HRLHLHEDBC0T）。

## STICKY-LINKAGE"2" 与省略的实参

使用 `STICKY-LINKAGE"2"` 时，引用中省略的形参仍然是前一次引用的实参（HRCDRHCDIR6S）。因此函数可以改变那个数据项，它出现在引用旁边时会被拒绝，无论函数是否调用程序：

```cobol
$SET STICKY-LINKAGE"2"
IDENTIFICATION DIVISION.
FUNCTION-ID. NEXT-ONE.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 COUNTER PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P COUNTER RETURNING R.
    ADD 1 TO COUNTER.
    COMPUTE R = P + 1.
    GOBACK.
END FUNCTION NEXT-ONE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NEXT-ONE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
01 K PIC 9(4) VALUE 10.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    COMPUTE Z = NEXT-ONE (X K).
    COMPUTE Z = K + NEXT-ONE (X).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
not supported yet: the function NEXT-ONE can change the operand K beside it; MOVE its result to an item in a statement before, and use the item
```

```cobol
$SET STICKY-LINKAGE"2"
IDENTIFICATION DIVISION.
FUNCTION-ID. NEXT-ONE.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 COUNTER PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P COUNTER RETURNING R.
    ADD 1 TO COUNTER.
    COMPUTE R = P + 1.
    GOBACK.
END FUNCTION NEXT-ONE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NEXT-ONE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
01 K PIC 9(4) VALUE 10.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    COMPUTE Z = NEXT-ONE (X K).
    MOVE NEXT-ONE (X) TO Z.
    COMPUTE Z = K + Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
0018
```

给出全部实参，或者分成两条语句。为另一个形参给出过的数据项可以运行。

**旁边另一个函数所保留的数据项也算操作数。** 在 `PUREF (X K)` 之后，`IF PUREF (X) = 1 OR CHANGE (K)` 和 `EVALUATE PUREF (X) WHEN CHANGE (K)` 在运行前被拒绝：`not supported yet: the function CHANGE can change K, which PUREF keeps from a reference before with STICKY-LINKAGE"2"; MOVE its result to an item in a statement before, and use the item`。

**目前还不提示：省略实参时，有些语句照常运行，其结果取决于没有手册说明的次序。** 在给出过 `K` 的引用之后：

- `K + VIAB (X)`，其中 `VIAB` 引用另一个函数时省略了该实参，而那个函数改变 `K`；经由函数所调用的程序时也是如此；
- `IF PUREF (X) = 1 OR PUREF (Y K2)` 和 `EVALUATE PUREF (X) WHEN PUREF (Y K2)`：第一个 `PUREF` 可能使用 `K`，也可能使用 `K2`；
- `EVALUATE` 之后的 `PUREF (X)`，而该 `EVALUATE` 中不一定到达的 `WHEN` 含有 `PUREF (Y K2)`。

请在每个引用中都给出该实参，包括函数内部以及函数所调用的程序中的引用。这样语句就使用该实参运行，或者以上面的消息被拒绝。

## 条件和 `EVALUATE`

条件从左到右求值，求出结果后就不再继续，因此结果已定的部分之后的条件函数不会被激活。写在 `IF`、`PERFORM UNTIL`、`SEARCH WHEN` 或 `EVALUATE` 条件中的函数就在该处激活；前面某个 `WHEN` 已匹配时，后面的 `WHEN` 不求值。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. SHOW.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    DISPLAY "ACTIVATED " P.
    MOVE P TO R.
    GOBACK.
END FUNCTION SHOW.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC 9 VALUE 1.
01 X PIC 9(4) VALUE 5.
PROCEDURE DIVISION.
    IF A = 0 AND SHOW (X) = 5 DISPLAY "NO" END-IF.
    IF A = 1 OR SHOW (X) = 5 DISPLAY "YES" END-IF.
    IF A = 1 AND SHOW (X) = 5 DISPLAY "YES" END-IF.
    EVALUATE TRUE
        WHEN A = 1 DISPLAY "ONE"
        WHEN SHOW (X) = 5 DISPLAY "NO"
    END-EVALUATE.
    STOP RUN.
END PROGRAM M.
```

```text
YES
ACTIVATED 0005
YES
ONE
```

`EVALUATE` 的主题在第一个 `WHEN` 之前只求值一次（除非与它比较的每个对象都是部分表达式，如 `WHEN = 1`：这时每个这样的条件都会再次激活它的函数）；选择对象中的函数只在到达它的 `WHEN` 且前面的对象都已匹配时才激活。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION ADDUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Y PIC 9(4) VALUE 30.
01 Z PIC 9(5) VALUE 0.
PROCEDURE DIVISION.
    EVALUATE ADDUP (X Y)
        WHEN 41 DISPLAY "NO"
        WHEN 42 DISPLAY "YES"
    END-EVALUATE.
    EVALUATE 42
        WHEN 41 DISPLAY "NO"
        WHEN ADDUP (X Y) DISPLAY "YES"
    END-EVALUATE.
    COMPUTE Z = ADDUP (X Y).
    DISPLAY Z.
    STOP RUN.
END PROGRAM M.
```

```text
YES
YES
00042
```

**缩写条件会再次激活它所省略的主语中的函数，** 因为主语要插入到那里。`SHOW (X) = 1 OR 5` 就是 `SHOW (X) = 1 OR SHOW (X) = 5`：

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. SHOW.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    DISPLAY "ACTIVATED " P.
    MOVE P TO R.
    GOBACK.
END FUNCTION SHOW.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
PROCEDURE DIVISION.
    IF SHOW (X) = 1 OR 5
        DISPLAY "YES"
    END-IF.
    STOP RUN.
END PROGRAM M.
```

```text
ACTIVATED 0005
ACTIVATED 0005
YES
```

**能改变 `EVALUATE` 主题所读内容的函数在运行前拒绝，** 如 `EVALUATE X WHEN CHANGE (X)`：`not supported yet: the function CHANGE can change the operand X beside it; MOVE its result to an item in a statement before, and use the item`。先 `MOVE` 之后，主题是被函数改过的 `X`；要比较改动前的 `X`，请先把 `X` 移到另一个数据项：

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. CHANGE.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    MOVE 3 TO P.
    MOVE 7 TO R.
    GOBACK.
END FUNCTION CHANGE.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION CHANGE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
01 OLD-X PIC 9(4).
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE X TO OLD-X.
    MOVE CHANGE (X) TO Z.
    EVALUATE X
        WHEN Z DISPLAY "RESULT"
        WHEN 3 DISPLAY "X AS CHANGED"
    END-EVALUATE.
    EVALUATE OLD-X
        WHEN 5 DISPLAY "X AS BEFORE"
    END-EVALUATE.
    STOP RUN.
END PROGRAM M.
```

```text
X AS CHANGED
X AS BEFORE
```

**只做计算的函数在被省略处，其内部的错误不会出现，** 例如匹配的 `WHEN` 之后、或不匹配的对象之后的值对象：函数在那里没有被激活。

以下写法在运行之前拒绝，替代办法都是在前一条语句中把结果用 `MOVE` 送到数据项：

- **`SEARCH ALL` 中的引用：** `not supported yet: the function COUNT in SEARCH ALL, as the number of its tests is not told; MOVE its result to an item in a statement before, and use the item`。
- **能改变旁边操作数的函数，** 缩写条件中插入的主语也算在内，如 `X = 1 OR CHANGE (X)`；以及一个插入后的关系中有两个不只是计算的函数，如 `SHOW (X) = 1 OR SHOW (Y)`：请在前一条语句中把一个结果 `MOVE` 到数据项。
- **同一个简单条件或选择对象中的两个引用：** `not supported yet: the functions F and F in one statement; MOVE the result of the first to an item in a statement before, and use the item`。
- **接收项：** 接收项的下标或引用修改中的函数，如 `MOVE 1 TO T (NEXT (I))`，给出 `not supported yet: the function NEXT in the subscript of a receiver` 或 `in the reference modification of a receiver`。

**`EVALUATE` 的手册说法不同之处，运行在分歧处停止，** 并给出 `not supported yet: the function COUNT in EVALUATE; MOVE its result to an item in a statement before, and use the item`：

- 主题中的函数，到达第二个 `WHEN` 时；
- 匹配的 `WHEN` 之后、或不匹配的对象之后要比较的值中的函数，如果它不只是计算：显示一行、改变内容、写入别的数据项，或者使用易变名称或寄存器。

只写自己的 `RETURNING` 数据项或其下属项、且不使用易变名称的函数可以运行，并且在匹配的 `WHEN` 之后不会被激活。`WORKING-STORAGE` 的数据项算作别的数据项，函数在读取前先设置的临时项和 `PERFORM VARYING` 的控制项也是如此：目前还不加区分。

**`EVALUATE` 的两种情况在运行之前拒绝，** 因为从源代码就能看出：

- 主题以两种方式比较：第一个 `WHEN` 是部分表达式，另一个是值或 `ANY`，如 `EVALUATE SHOW (X) WHEN = 1 ... WHEN 5`：`not supported yet: the function SHOW in EVALUATE; MOVE its result to an item in a statement before, and use the item`。
- 主题和第一个 `WHEN` 的对象都不只是计算，如 `EVALUATE COUNT WHEN COUNT - 1`：`not supported yet: the functions COUNT and COUNT in one statement; MOVE the result of the first to an item in a statement before, and use the item`。

## 目前还没有的

以下各项都在运行之前拒绝，消息以 `not supported yet: the function` 开头，并说明替代办法；上面在运行中停止的 `EVALUATE` 情况除外：

- **引用的位置：** 引用可以写在 `MOVE`、`COMPUTE`、`ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`DISPLAY` 中，写在任意条件的 `IF`、`PERFORM UNTIL` 和 `PERFORM VARYING ... UNTIL`、`SEARCH` 的 `WHEN` 中，以及 `EVALUATE` 的主题、`WHEN` 条件和选择对象中；每个简单条件或选择对象一个。在其他语句、下标、函数的实参中，以及带有 `ON SIZE ERROR` 时：请在前一条语句中把结果用 `MOVE` 送到数据项，再使用该数据项。
- **引用旁边的内容：** 函数可以通过实参改变的数据项，如 `X + ADDUP (X 1)`。替代办法相同。
- **不在程序的 `WORKING-STORAGE` 中的实参，** 例如 `LINKAGE` 的数据项：`not supported yet: the function F with X as argument, which is not in WORKING-STORAGE but in LINKAGE`。请把它 `MOVE` 到 `WORKING-STORAGE` 的数据项，再用该数据项作实参。如果函数会改变它的形参，请在该语句之后把数据项 `MOVE` 回去。
- **不检查的下标，** 即 [`NOBOUND` 和 `NOBOUNDOPT`](table-bounds.md) 生效时：`T (I)` 作为实参或位于引用旁边，给出 `the function F beside T (I), whose subscript is not checked with NOBOUNDOPT`；函数中重定义形参的表也是如此。请设置 `BOUND`，对函数则写在函数之前。字面量下标（如 `T (1)`）可以使用。
- **函数中的内容：** 文件、`ACCEPT`、`SORT`、`EXEC SQL`、`EXEC CICS`、`RETURN-CODE`、`LOCAL-STORAGE`、`EXTERNAL` 和 `GLOBAL` 数据项、指针、对自身的引用，以及 `DEFAULTCALLS` 的调用约定 1024。
- **形参和结果：** 作为形参的组项、编辑项和国家字符项、`COMP-1`、`COMP-2`、`BY VALUE`、`OPTIONAL` 和 `OMITTED`。带 `SIGN` 子句的形参或结果也不可用，如 `the function F gives back R, which has SIGN`：描述时请去掉该子句。作为结果的组项如果带有 88 层、`BIT`、`OCCURS UNBOUNDED`、`GROUP-USAGE NATIONAL`、指针或对象引用，或者被另一个记录重定义，也不可用。可以使用的是 `PIC X` 和其他所有数值：`DISPLAY`、`COMP`、`COMP-3`、`COMP-5`、`COMP-X` 和 `COMP-6`，也包括带 `COMP-5` 或 `COMP-X` 的 `PIC X(n)`，以及 `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG` 和 `BINARY-DOUBLE`。
- **其他源文件：** 原型、`AS`，以及使用指令 `REPOSITORY` 的外部存储库。请用 `COPY` 把定义放到程序之前。
- **`cobaltite test` 和覆盖率：** 也包括条件或 `EVALUATE` 中含有引用的覆盖率。
- **空括号：** 没有形参的函数写成 `SEVEN ()`。请只写名称，即 `SEVEN` 或 `FUNCTION SEVEN`。
- **Java：** 在 `FUNCTION-ID` 所在的行给出 `not supported yet: the user function ADDUP in Java`。

语法分析器不认识下面两种写法，所以它们的消息不说明原因：

- **函数中内含的程序** 以 `Incomplete parse` 结束。请把它的语句写成函数的段落。
- **`FUNCTION SEVEN ()`**，即带有该词和空括号的写法，在 `MOVE` 中以 `not understood` 结束，在 `COMPUTE` 中以 `Incomplete parse` 结束。请写 `FUNCTION SEVEN`。

**函数返回的数值** 与内部函数的数值一样，“只能用在算术表达式中”（HRLHLHCLANU045F004）。因此下列写法不是缺口，而是按规则拒绝，处理办法相同：对它执行 `DISPLAY`；把它 `MOVE` 到既非数值也非数值编辑的数据项（HRLHLHPDFA02）；与字符比较，如 `IF ADDUP (X 1) = "0006"`；以及 `IF ADDUP (X 1) NUMERIC`。请先把它 `MOVE` 到数值数据项，再使用该数据项；带小数的数值要经由数值编辑数据项（如 `PIC -9.99`）才能送到字符。`IF ADDUP (X 1) = 6` 可以执行。
