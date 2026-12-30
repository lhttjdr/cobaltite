# 程序因指令而给出不同结果时（Micro Focus）

哪些程序受影响、原来和现在的结果，以及应该怎么做。

本文是英文版 [`docs/using/directive-results.md`](../../using/directive-results.md) 的翻译，以英文版为准。

相关：[每个指令的作用](../dialects/compatibility/option-effects.md) · [指令被拒绝时](directives.md) · [超出表的下标](table-bounds.md) · [全部文档](../README.md)

**这些程序现在遵循指令的页面；与旧版 Cobaltite 比较结果之前，请先查找它们。**

| 程序 | 原来 | 现在 |
| --- | --- | --- |
| [`BY REFERENCE` 传递的 `RETURN-CODE`](#return-code-作为参数) | 字节按机器的顺序 | 最高字节在前，与 `COMP` 相同 |
| [`INIT-BY-TYPE` 与 `DEFAULTBYTE"0"`](#init-by-type-与-defaultbyte0) | 没有作用：所有项都是 `X"00"` | 按类型为空格、零或 1 |
| [`STICKY-LINKAGE"1"` 下的 `ENTRY`](#sticky-linkage1-下的-entry) | 运行在该参数处停止 | 上一次调用的参数仍然有效 |
| [被包含的程序的 `RETURN-CODE`](#被包含的程序的-return-code) | 就是外层程序的 | 每个程序有自己的，最初为零 |
| [`MS` 下的 `LOCKING IS EXCLUSIVE`](#ms-下的-locking-is-exclusive) | 对同一文件的两个 `OPEN INPUT` 都是 00 | 第二个是 9/065 |
| [什么会设置 `DBSPACE` 和 `DBCS`](#级别-8-和-9-的产品的-dbspace)，所有产品 | `VSC2`、`VSC2"4"`、`COBOL370"1"`、`ENTCOBOL`、`OS390` 和 `MVS` 都不设置；级别 8 默认为 `DBSPACE` | 它们两者都设置；级别 8 默认为 `NODBSPACE`；在级别 8 和 9，`MF"n"` 不改变它 |

## RETURN-CODE 作为参数

**`RETURN-CODE` 是 `COMP`，所以以参数得到它的程序需要 `COMP`，而不是 `COMP-5`**（HRCDRHCDIR5S、GUID-A34A0AD2）。受影响的是带有 `CALL ... USING RETURN-CODE` 且对方程序使用 `COMP-5` 的程序；在那里值 1 成为 16777216：

```cobol
      $SET NOP64
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           MOVE 1 TO RETURN-CODE
           CALL "SHOW" USING RETURN-CODE
           MOVE 0 TO RETURN-CODE
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 CODE-IN PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING CODE-IN.
           DISPLAY CODE-IN
           EXIT PROGRAM.
       END PROGRAM SHOW.
```

```
+0016777216
```

- **办法：**把参数描述为 `PIC S9(9) COMP`，或设定 `RTNCODE-TYPE"COMP5"`，这时 `RETURN-CODE` 是 `COMP-5`。两种办法都显示 1。
- **没有给出平台时，`RETURN-CODE` 的长度未知**，这个 `CALL` 会被拒绝：如本例用 `NOP64` 指定 4 字节，或者设置 `platform`（[长度在哪里起作用](directives.md)）。长度为 8 字节时，参数写作 `PIC S9(18) COMP`。
- 使用 `COMP` 的参数原来是错的，现在是对的：无需改动。
- 使用 `RTNCODE-SIZE"2"` 和 `RTNCODE-TYPE"COMP5"` 时，参数是 `PIC S9(4) COMP-5`；原来按 `COMP` 读取。
- 不受影响：`CALL` 之后的 `RETURN-CODE`、运行的状态，以及 `CALL ... GIVING`。

## INIT-BY-TYPE 与 DEFAULTBYTE"0"

**无论 `DEFAULTBYTE` 是什么，`INIT-BY-TYPE` 都有效**（GUID-FC6FFD2F）。受影响的是使用 `INIT-BY-TYPE` 和 `DEFAULTBYTE"0"` 的程序（`CHARSET"EBCDIC"` 和 `MS` 也设定后者），以及使用 `INIT-BY-TYPE` 和 `INDEXED BY` 的 Java 程序：

```cobol
      $SET CHARSET"ASCII" DEFAULTBYTE"0" INIT-BY-TYPE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER-NAME PIC X(5).
       01 COUNTER PIC 9(3).
       PROCEDURE DIVISION.
           IF CUSTOMER-NAME = SPACES
               DISPLAY "NO NAME"
           ELSE
               DISPLAY "A NAME"
           END-IF
           ADD 1 TO COUNTER
           DISPLAY COUNTER
           STOP RUN.
```

```
NO NAME
001
```

- 原来程序显示 `A NAME`，并在 `ADD` 处停止或出错，因为 `COUNTER` 是 `X"000000"`。
- 在 Java 中，表的索引现在从 1 开始，与 `run` 和编译后的程序相同。
- 需要 `X"00"` 时的**办法**：去掉 `INIT-BY-TYPE`，或给这些项写上 `VALUE LOW-VALUES`。

## STICKY-LINKAGE"1" 下的 ENTRY

**调用没有 `USING` 的 `ENTRY` 时，程序的参数保持链接**（HRCDRHCDIR6S）。只有被调用的入口点的参数重新链接。原来运行在 `ENT` 中的 `LINK-1` 处停止：

```cobol
      $SET STICKY-LINKAGE"1"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PARAM PIC X VALUE "a".
       PROCEDURE DIVISION.
           CALL "SUB" USING PARAM
           CALL "ENT"
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LINK-1 PIC X.
       PROCEDURE DIVISION USING LINK-1.
           DISPLAY "SUB " LINK-1
           EXIT PROGRAM.
       ENTRY "ENT".
           DISPLAY "ENT " LINK-1
           EXIT PROGRAM.
       END PROGRAM SUB.
```

```
SUB a
ENT a
```

- 无需改动。不带参数调用 `SUB` 时，`LINK-1` 与原来一样失去链接。
- 如果上一次调用以 `BY CONTENT` 传递参数，`run` 在调用 `ENTRY` 时停止；编译后的程序和 Java 在运行之前就拒绝该程序。请以 `BY REFERENCE` 传递。
- 副本有可能到达该程序时，编译后的程序和 Java 也会拒绝它：中间的程序把以 `BY CONTENT` 得到的内容继续传递，或者传递副本（`BY CONTENT` 或文字）的 `CALL` 把程序名放在数据项中。请把程序名写成文字。只有其他程序得到的副本没有影响。

## 被包含的程序的 RETURN-CODE

**程序中的程序有自己的 `RETURN-CODE`，与单独的程序相同**（HRLHLHCLANU020）。第一次进入该程序时它为零，它的值保留到下一次 `CALL`；程序返回时，该值进入调用方的 `RETURN-CODE`。**退出状态可能改变：** 这个程序原来以 8 结束，现在以 0 结束：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RESULT PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           MOVE 8 TO RETURN-CODE
           CALL "CHECKS"
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECKS.
       PROCEDURE DIVISION.
           IF RETURN-CODE = 8
               DISPLAY "AN ERROR BEFORE"
           ELSE
               DISPLAY "NO ERROR BEFORE"
           END-IF
           GOBACK.
       END PROGRAM CHECKS.
       END PROGRAM MAIN.
```

```
NO ERROR BEFORE
```

- **受影响的程序：** 含有被包含程序的 Micro Focus 程序，在 `CALL` 被包含程序之前设置 `RETURN-CODE`，并在其中或之后读取它。被包含的程序不必写出这个名称：它没有设置任何值就返回时，调用方得到 0；在其中执行 `STOP RUN` 时，退出状态为 0。
- **办法，保留调用方的值：** `CALL "CHECKS" GIVING RESULT`。`MAIN` 的 `RETURN-CODE` 仍为 8，退出状态也是 8。
- **办法，在被包含的程序中读取该值：** 把它移到一个数据项，用 `USING` 传递，或把该数据项设为 `GLOBAL`。
- 要以被包含程序中的值结束：在那里写 `STOP RUN GIVING 8`，或 `MOVE 8 TO RETURN-CODE`。
- 不受影响：被包含的程序设置 `RETURN-CODE` 并返回，然后由调用方读取。对 IBM 和 GnuCOBOL，所有这些程序仍共用一个 `RETURN-CODE`。

## MS 下的 LOCKING IS EXCLUSIVE

**带有 `LOCKING IS EXCLUSIVE` 或 `NO LOCKING` 的文件只能打开一次，`INPUT` 也一样**（HRLHLHPDF61F、HRLHLHDMSO01U913、HRLHLHDMSO01U914）。原来这里的两个 `OPEN` 都是 00：

```cobol
      $SET MS"2"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RATES-A ASSIGN TO "rates.dat"
               ORGANIZATION RELATIVE
               LOCKING IS EXCLUSIVE
               FILE STATUS IS STATE.
           SELECT RATES-B ASSIGN TO "rates.dat"
               ORGANIZATION RELATIVE
               FILE STATUS IS STATE.
       DATA DIVISION.
       FILE SECTION.
       FD RATES-A.
       01 RATE-A PIC X(5).
       FD RATES-B.
       01 RATE-B PIC X(5).
       WORKING-STORAGE SECTION.
       01 STATE PIC X(2).
       PROCEDURE DIVISION.
           OPEN OUTPUT RATES-A
           CLOSE RATES-A
           OPEN INPUT RATES-A
           DISPLAY "FIRST " STATE
           OPEN INPUT RATES-B
           IF STATE = X"3941"
               DISPLAY "SECOND 9/065"
           ELSE
               DISPLAY "SECOND " STATE
           END-IF
           STOP RUN.
```

```
FIRST 00
SECOND 9/065
```

- **受影响的程序：** 使用 `MS`，在 `SELECT` 或 `OPEN` 中写有这两个短语之一，并且该文件同时又以 `INPUT` 打开一次的程序：由另一个 `SELECT`、在被调用的程序中、由 `SORT` 的 `USING`，或在另一个运行中。没有 `FILE STATUS` 时，运行以 `failed with the status 9/065` 结束。两者中哪一个写有该短语都一样。
- **两个运行通过两个硬链接读取同一文件**时也遵循这条规则，使用 `LOCK MODE IS EXCLUSIVE`、`SHARING WITH NO OTHER` 或 `WITH LOCK` 且没有 `MS` 时也是如此：第二个 `OPEN INPUT` 原来是 00。
- **办法，如果两者都只读取：** 把两处的短语都去掉。相对文件或索引文件也可以在 `SELECT` 或 `OPEN` 中改写为 `LOCKING IS AUTOMATIC`。
- **办法，如果其中一个要独占文件：** 在另一个打开它之前先 `CLOSE`。
- **`EXTERNAL` 文件**：拥有它的所有程序都要写这个短语，或者都不写。否则第二个程序的 `CALL` 会结束运行，消息中有 `whether it is shared with no other (LOCK MODE IS EXCLUSIVE, LOCKING IS EXCLUSIVE, SHARING WITH NO OTHER) is not the same for the EXTERNAL file`；Java 在运行之前就拒绝，消息中有 `not supported in Java: the EXTERNAL file`。原来这样的程序可以运行。
- 不受影响：行顺序文件；没有该短语的文件；以及 `I-O`、`EXTEND` 和 `OUTPUT`，它们原来就是 9/065。在 Object COBOL 4.1 和级别 10 及以前，同一运行中的两个文件都能打开；另一个运行在那里也得到 9/065。

## 级别 8 和 9 的产品的 DBSPACE

**使用 `--dialect MF:LEVEL-8` 时，除非有指令设置 `DBSPACE`，DBCS 项中的 `SPACE` 是两个单字节空格**（Microsoft COBOL 5.0 的帮助；[哪些指令会设置](../dialects/compatibility/option-effects.md#各产品的-dbspace)）。原来这个程序显示 `DOUBLE-BYTE SPACES`：

```cobol
      $SET DBCS"3"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KANJI PIC G(2) DISPLAY-1.
       01 KANJI-BYTES REDEFINES KANJI PIC X(4).
       PROCEDURE DIVISION.
           MOVE SPACE TO KANJI
           IF KANJI-BYTES = X"20202020"
               DISPLAY "SINGLE-BYTE SPACES"
           ELSE
               DISPLAY "DOUBLE-BYTE SPACES"
           END-IF
           STOP RUN.
```

```
SINGLE-BYTE SPACES
```

```console
$ cobaltite run --dialect MF:LEVEL-8 --rules MF --encoding Shift_JIS main.cbl
```

- **受影响的程序：** 以 `MF:LEVEL-8` 运行，没有 `DBSPACE`、`DBCS"2"`、`SAA`、`VSC2` 或 `COBOL370`，并且有 DBCS 项的程序；以及以 `MF:LEVEL-9` 运行，并带有 `NODBSPACE` 和 `MF"n"` 的程序（现在以 `NODBSPACE` 为准），或带有 `MF"7"` 或更低级别的程序（现在保持 `DBSPACE`）。
- **所有产品：** 在 `NODBSPACE`、`NODBCS` 或另一个 `DBCS` 之后有不带值的 `VSC2`、`VSC2"4"`、`COBOL370"1"`、`COBOL370"2"`，以及从级别 12 起的 `ENTCOBOL`、`OS390` 或 `MVS`。它们设置 `DBSPACE`（HRCDRHCDIR76、HRCDRHCDIR8L、HRCDRHCDIR9D、HRCDRHCDIR91、HRCDRHCDIR8Y），所以现在 `SPACE` 是双字节空格，源程序中的双字节空格保持不变；原来以 `NODBSPACE` 为准。办法：把 `NODBSPACE` 写在它们之后。
- **它们也设置 `DBCS`：** `VSC2` 设置 `DBCS"2"`，其他设置 `DBCS"3"`。含有 `PIC N` 和 `VSC2` 或 `VSC2"4"` 的程序，如果前面有 `DBCS"3"`，或者没有写 `DBCS` 而 `DBCS"3"` 是默认值（在 Windows 上，HRCDRHCDIR2I；在 UNIX 上 `UDI007` 为 `unguaranteed` 时），原来可以运行，现在被拒绝，消息中有 `as PIC N and N literals of DBCS come with DBCS"3"`。办法：把 `DBCS"3"` 写在 `VSC2` 之后。
- **级别 7 和 8：** `VSC2"2"` 设置 `DBCS"1"`，原来可以运行的含 `PIC G` 的程序现在被拒绝，消息中有 `as DBCS"1" is that of older versions of the compiler`。办法：在其后写 `DBCS"3"`。
- **产品没有的指令或值**现在被拒绝，消息说明应该写什么：级别 11 及以前的 `ENTCOBOL`、`OS390` 和 `MVS`（`which came with level 12`：去掉它），级别 9 及以前的 `COBOL370"2"`（`which came with level 10`：写 `COBOL370`），级别 7 及以前的 `VSC2"4"` 和带值的 `SAA`（`which came with level 8`：写 `VSC2"3"`、`SAA`）。原来这三个方言在那里只保留单词，这些值则被接受。
- **办法，级别 8：** 在程序之前写 `$SET DBSPACE`，或使用 `--directives DBSPACE`。结果与原来相同。
- **办法，级别 9 的 `MF"7"`：** 加上 `NODBSPACE`。
- **源程序中的双字节空格**在级别 8 及以前保持不变，有 `NODBSPACE` 时也一样：`CONVSPACE` 从级别 9 才有。原来在级别 7 及以前，以及在级别 8 写有 `NODBSPACE` 时，它变成两个单字节空格；源程序为 UTF-8 时程序被拒绝。现在 `$SET CONVSPACE` 和 `NOCONVSPACE` 在那里被拒绝，消息中有 `which came with level 9`。办法：去掉它们。
- 不受影响：其他产品的其他指令，以及在更新的产品的程序中作为指令的 `MF"8"`。
