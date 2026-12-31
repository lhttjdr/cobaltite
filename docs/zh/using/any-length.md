# ANY LENGTH：长度取实参的形参

Micro Focus 程序 `LINKAGE SECTION` 中的 `01 P PIC X ANY LENGTH.` 使形参 `P` 取每次 `CALL` 实参的长度（HRLHLHPDF403）。`LENGTH OF P` 和 `FUNCTION LENGTH (P)` 给出本次调用的长度，`MOVE` 到 `P` 只修改它的字符。

相关：[没有最大次数的表](occurs-unbounded.md) · [数据描述](../dialects/compatibility/README.md) · [全部文档](../README.md)

## 谁可以使用

- 仅限 Micro Focus：内部程序从 Visual COBOL 和 Enterprise Developer 2.1 到 4.0（以及 Net Express 4.0），最外层程序从 5.0 起（HRLHLHPDF403）。
- `cobaltite run` 和编译后的程序执行它。Java 在写出类之前拒绝程序：`not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it`。
- `P` 是首部 `USING` 之后、`BY REFERENCE` 的 01 级 `PIC X` 形参。带这种形参的程序由另一个 COBOL 程序调用：作为运行中的第一个程序时被拒绝，消息为 `S has the parameter P with ANY LENGTH, so it has to be called by another program (HRLHLHPDF403)`。

## 示例

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 given         pic x(7) value "1234567".
       procedure division.
           call "how-many" using given
           call "how-many" using by content "abc"
           stop run.
       end program shows.

       identification division.
       program-id. how-many.
       data division.
       working-storage section.
       01 k             pic 9(4).
       linkage section.
       01 p             pic x any length.
       procedure division using p.
           move function length (p) to k
           display "length " k ": [" p "]"
           move "z" to p
           goback.
       end program how-many.
```

输出：

```
length 0007: [1234567]
length 0003: [abc]
```

`MOVE` 到 `p` 只填实参的字符；实参后面的存储保持不变。

## 被拒绝的情况

- `P` 作为 `CALL` 的实参（包括 `BY CONTENT` 和它的一部分）、放在 `RETURNING` 之后，或以 `BY REFERENCE` 传给段：`P, ANY LENGTH, cannot be passed on by CALL (HRLHLHPDF804): MOVE it to an item of your own and pass that`；传给段时为 `not supported: P, ANY LENGTH, passed to a section, which Cobaltite does not take yet: MOVE it to an item with a length and pass that`。请先 `MOVE` 到定长数据项再传递。
- 长度取决于 `OCCURS DEPENDING ON` 的实参，以及 DBCS 字符数据项：`not supported: T as the argument for P of S, which has ANY LENGTH: its length depends on an OCCURS DEPENDING ON, and it is not settled which of its lengths counts; pass a part with a length, as T (1:n)`。请传带长度的部分，如 `T (1:n)` 或 `T (1:3)`。
- `P` 出现在 `EXEC SQL`、CICS 程序、`XML GENERATE` 或 `JSON GENERATE` 中，或取它的地址（`ADDRESS OF`、`SET ADDRESS OF`）：均被拒绝，消息指出 `ANY LENGTH` 以及 Cobaltite 尚不支持在该处使用，不给出其他写法。用于屏幕（`DISPLAY AT`、`ACCEPT AT`）时，消息要求先 `MOVE` 到带长度的数据项再显示。用作用户函数的实参时，消息要求先 `MOVE` 到与形参描述相同的数据项，再传递该项。
- 形参为 `BY VALUE`、在 `RETURNING` 之后、由 `ENTRY` 语句命名、带 `STICKY-LINKAGE`、被重定义、`PICTURE` 和 `USAGE` 之外还有子句，或 `PICTURE X(n)`：按子句页面拒绝（HRLHLHPDF402、HRLHLHPDF403、HRLHLHPDF40K）。
- 其他方言：`not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet`。
- 在 Java 中：把长度作为一个额外实参传入，并把数据项声明为定长 picture 或带 `OCCURS UNBOUNDED` 的表；从 3.0 起三种方式都执行它（[没有最大次数的表](occurs-unbounded.md)）。

## 限制

- 尚未支持：Java、用户函数、`PIC N`、`ENTRY` 和 `RETURNING` 之后的部分、屏幕、`EXEC SQL`、CICS、XML 和 JSON。
- 带 `OCCURS DEPENDING ON` 的实参和 DBCS 字符实参无页面决定，被拒绝。
