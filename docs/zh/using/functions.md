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
- **描述与形参不同的数据项** 会被拒绝，例如用 `PIC 9(4)` 对应 `PIC 9(5)`（HRLHLHPDF620S004）。请给出表达式，如 `(X + 0)`，或先用 `MOVE` 送到描述与形参相同的数据项。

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
not supported: the returning item R of the function PRICE is used, but nothing has given it a value in this activation (UCA081 …)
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

## 目前还没有的

以下各项都在运行之前拒绝，消息以 `not supported yet: the function` 开头，并说明替代办法：

- **引用的位置：** 引用可以写在 `MOVE`、`COMPUTE`、`ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`DISPLAY` 中，以及只有一个简单条件的 `IF` 中，每条语句一个。在其他语句、下标、函数的实参中，以及带有 `ON SIZE ERROR` 时：请在前一条语句中把结果用 `MOVE` 送到数据项，再使用该数据项。
- **引用旁边的内容：** 函数可以通过实参改变的数据项，如 `X + ADDUP (X 1)`。替代办法相同。
- **函数中的内容：** 文件、`CALL`、`ACCEPT`、`SORT`、`EXEC SQL`、`EXEC CICS`、`RETURN-CODE`、`LOCAL-STORAGE`、`EXTERNAL` 和 `GLOBAL` 数据项、指针、对自身的引用，以及 `DEFAULTCALLS` 的调用约定 1024。
- **形参和结果：** 组项、编辑项和国家字符项、`COMP-1`、`COMP-2`、`BY VALUE`、`OPTIONAL` 和 `OMITTED`。结果须是 `DISPLAY` 数值或 `PIC X`。
- **其他源文件：** 原型、`AS`，以及使用指令 `REPOSITORY` 的外部存储库。请用 `COPY` 把定义放到程序之前。
- **`cobaltite test` 和覆盖率。**
- **空括号：** 没有形参的函数写成 `SEVEN ()`。请只写名称，即 `SEVEN` 或 `FUNCTION SEVEN`。
- **Java：** 在 `FUNCTION-ID` 所在的行给出 `not supported yet: the user function ADDUP in Java`。

语法分析器不认识下面两种写法，所以它们的消息不说明原因：

- **函数中内含的程序** 以 `Incomplete parse` 结束。请把它的语句写成函数的段落。
- **`FUNCTION SEVEN ()`**，即带有该词和空括号的写法，在 `MOVE` 中以 `not understood` 结束，在 `COMPUTE` 中以 `Incomplete parse` 结束。请写 `FUNCTION SEVEN`。

**函数返回的数值** 与内部函数的数值一样，“只能用在算术表达式中”（HRLHLHCLANU045F004）。因此下列写法不是缺口，而是按规则拒绝，处理办法相同：对它执行 `DISPLAY`；把它 `MOVE` 到既非数值也非数值编辑的数据项（HRLHLHPDFA02）；与字符比较，如 `IF ADDUP (X 1) = "0006"`；以及 `IF ADDUP (X 1) NUMERIC`。请先把它 `MOVE` 到数值数据项，再使用该数据项；带小数的数值要经由数值编辑数据项（如 `PIC -9.99`）才能送到字符。`IF ADDUP (X 1) = 6` 可以执行。
