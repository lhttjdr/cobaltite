# `CALL` 或 `INVOKE` 返回的值不同时（`RETURNING`、`GIVING`）

使用 Micro Focus 方言的程序，在 `CALL ... RETURNING`、`CALL ... GIVING` 或 `INVOKE ... RETURNING` 之后，或者在 `RETURN-CODE` 中，得到与较早的 Cobaltite 不同的结果时，需要知道什么。

相关：[规则和依据](../dialects/compatibility/execution.md) · [运行的状态](status.md) · [文档目录](../README.md#文档目录)

<a id="the-subscript-of-the-item-changes-in-the-called-program"></a>
## 被调用的程序改变了数据项的下标

**值放入 `CALL` 之前下标所指的元素。** 下标只求值一次，是语句的第一步（ANSI X3.23-1985 4.3.8，第 IV-18 页）。以前，`cobaltite run` 和编译后的程序使用程序返回时下标所指的元素；下标是 `GLOBAL` 或 `EXTERNAL` 数据项时，Java 也是如此。

- 受影响：Micro Focus 中的 `RETURNING T(I)` 或 `GIVING T(I)`，并且被调用的程序改变了 `I`，它是实参、`GLOBAL` 或 `EXTERNAL` 数据项。
- 如果 `I` 在 `CALL` 之前超出范围（例如 0），由被调用的程序设为正确的值，`run` 和编译后的程序现在在 `CALL` 处结束：`a subscript of T is 0, and has to be from 1 to 3`。办法相同。
- 不受影响：由被调用的程序设置地址的 `LINKAGE SECTION` 数据项。
  - 被调用的程序用 `GOBACK GIVING`、`EXIT PROGRAM GIVING` 或 `RETURN-CODE` 返回值：值放入该数据项在 `CALL` 之后所在的位置。
  - 被调用的程序的头部有 `RETURNING`：头部的数据项就是该数据项在 `CALL` 时的存储区（HRLHLHDPF602），所以值留在那里。`CALL` 时没有地址，则运行在该处结束：`L is used, but it has no address`。
- 相反的情况也受影响：IBM 和 GnuCOBOL 的编译后的程序，其 `CALL` 只由[输入的描述](input/README.md)回答，并且 `calls.sets` 设置了下标。值现在放入 `CALL` 之后下标所指的元素，与 `run` 相同；以前放入 `CALL` 之前的元素。
- 不受影响：IBM，值在 `CALL` 之后按 `MOVE` 的规则传送到此时下标所指的元素（Enterprise COBOL 6.4 Language Reference 第 323 页和第 401 页）；以及 GnuCOBOL 的各方言，因为 cobc 3.2 也是如此。

```cobol
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 3.
       01 I PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           MOVE 2 TO T(2).
           MOVE 3 TO T(3).
           CALL "NEXTONE" USING I RETURNING T(I).
           DISPLAY "T(2) " T(2) ", T(3) " T(3).
           STOP RUN.
       END PROGRAM MAIN.
       PROGRAM-ID. NEXTONE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9.
       PROCEDURE DIVISION USING N.
           ADD 1 TO N.
           GOBACK RETURNING 7.
       END PROGRAM NEXTONE.
```

| 结果 | 显示 |
| --- | --- |
| 现在 | `T(2) +0000000007, T(3) +0000000003` |
| 以前，`run` 和编译后的程序 | `T(2) +0000000002, T(3) +0000000007` |

**办法：** 如果需要新下标所指的元素，把值返回给没有下标的数据项，再在 `CALL` 之后写 `MOVE`：`RETURNING R` 和 `MOVE R TO T(I)`。这样在每个编译器上结果都相同。

<a id="return-code-in-a-compiled-micro-focus-program"></a>
## `INVOKE` 的 `RETURNING` 之后数据项的下标改变

**值写入下标在 `INVOKE` 之前所指的元素**（ANSI X3.23-1985，4.3.8，IV-18 页），`run`、编译后的程序和 Java 都一样。

- 受影响：Micro Focus 的 `INVOKE ... RETURNING T(I)`，其中 `I` 是 `EXTERNAL` 数据项，或下列代码能访问的其他数据项，并被它们改变：
  - 类的初始化，在第一次对该类执行 `INVOKE` 时；或
  - 类库调用的 COBOL 方法，如 Dictionary 的键的 "hash" 和 "equal"。
- 不受影响：COBOL 方法自己改变 `I`，而没有上述情况。值本来就写入 `INVOKE` 之前的元素。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       01 G.
          05 T PIC 9(3) VALUE 1 OCCURS 3.
       PROCEDURE DIVISION.
           MOVE 2 TO I.
           INVOKE Counter "seven" RETURNING T(I).
           DISPLAY "T(2) " T(2) ", T(3) " T(3).
           STOP RUN.
       END PROGRAM MAIN.
       CLASS-ID. Counter INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter"
           Base IS CLASS "base".
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       PROCEDURE DIVISION.
           ADD 1 TO I.
           EXIT PROGRAM.
       CLASS-OBJECT.
       METHOD-ID. "seven".
       LINKAGE SECTION.
       01 L PIC 9(3).
       PROCEDURE DIVISION RETURNING L.
           MOVE 7 TO L.
           EXIT METHOD.
       END METHOD "seven".
       END CLASS-OBJECT.
       END CLASS Counter.
```

| 结果 | 显示 |
| --- | --- |
| 现在 | `T(2) 007, T(3) 001` |
| 以前 | `T(2) 001, T(3) 007` |

**怎么办：** 要写入新下标所指的元素，先把值返回到不带下标的数据项，再在 `INVOKE` 之后写 `MOVE`：`RETURNING R` 和 `MOVE R TO T(I)`。

## 编译后的 Micro Focus 程序中的 `RETURN-CODE`

**没有 `GIVING` 的 `CALL` 之后，`RETURN-CODE` 是程序返回的数值，不论其 `USAGE` 是什么**（HRLHLHPDF804）。`run`、编译后的程序和 Java 都如此。以前，编译后的程序把数据项的字节当作 `COMP-5` 读取，字节是字符或地址时则以消息结束。

- 受影响：用 `cobaltite compile` 生成的程序，其被调用的程序用 `GOBACK GIVING` 或 `EXIT PROGRAM GIVING` 返回不是 `COMP-5` 的数据项，或者有小数位的 `COMP-5` 数据项。
- 不受影响：没有小数位的 `COMP-5`、整数、`RETURN-CODE`，以及带 `GIVING` 的 `CALL`。
- 不是数字的字符或地址使运行以错误 163 结束。

```cobol
       PROGRAM-ID. COUNTER.
       PROCEDURE DIVISION.
           CALL "COUNTALL".
           DISPLAY RETURN-CODE.
           MOVE 0 TO RETURN-CODE.
           STOP RUN.
       END PROGRAM COUNTER.
       PROGRAM-ID. COUNTALL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(9) COMP VALUE 300.
       PROCEDURE DIVISION.
           GOBACK RETURNING N.
       END PROGRAM COUNTALL.
```

| 结果 | 显示 |
| --- | --- |
| 现在 | `+000000300` |
| 以前，编译后的程序 | `+738263040` |

**办法：** 不需要修改，除非某个程序或脚本针对错误的数值做了处理：去掉那部分处理。

<a id="the-item-has-no-address-in-java"></a>
## Java 中数据项没有地址

**翻译后的程序现在在 `CALL` 或 `INVOKE` 处结束，被调用的程序或方法不再先运行，与 `run` 和编译后的程序相同。** 被调用的程序的头部有 `RETURNING` 时，头部的数据项就是 `CALL` 的数据项的存储区（HRLHLHDPF602），所以这个存储区必须先存在。

- 受影响：Micro Focus，Java，`RETURNING` 或 `GIVING` 之后是 `LINKAGE SECTION` 的数据项，而它的记录没有地址，或者存储区已被释放，或者存储区短于该数据项。
- 以前正常结束的程序也可能受影响：被调用的程序从不使用头部 `RETURNING` 之后的数据项，或者以 `STOP RUN` 结束。现在它以这条消息结束。
- 不受影响：没有这个程序时的 `ON EXCEPTION` 和 `ON OVERFLOW`；头部没有 `RETURNING` 的被调用程序，它的值在返回之后才存入；其他方言。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC 9(3) VALUE 0.
       LINKAGE SECTION.
       01 L PIC 9(3).
       PROCEDURE DIVISION.
           SET ADDRESS OF L TO NULL.
           CALL "NEXTNO" RETURNING L.
           DISPLAY L.
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NEXTNO.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "number.dat".
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 F-REC PIC 9(3).
       LINKAGE SECTION.
       01 N PIC 9(3).
       PROCEDURE DIVISION RETURNING N.
           OPEN OUTPUT F.
           MOVE 7 TO F-REC.
           WRITE F-REC.
           CLOSE F.
           MOVE 7 TO N.
           GOBACK.
       END PROGRAM NEXTNO.
```

| 结果 | 显示 |
| --- | --- |
| 现在 | `L is used, but it has no address`；不写 `number.dat` |
| 以前，Java | `a record is used, but it has no address`；在此之前已写出 `number.dat` |

**办法：** 在 `CALL` 之前给记录一个存储区：写 `SET ADDRESS OF L TO ADDRESS OF W`，不写 `TO NULL`。这时例子显示 `007`。然后重新翻译。
