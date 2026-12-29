# 函数或字符串语句被拒绝时（Micro Focus）

本文是英文版 [`docs/using/strings-functions.md`](../../using/strings-functions.md) 的翻译，以英文版为准。

Micro Focus 的程序在 `NUMVAL-F` 处停止或被拒绝时，应该修改什么。

相关：[文件中的语义规则](../execution/semantic-rules.md) · [手册没有确定的行为](../unspecified-behaviour.md) · [文档目录](../README.md#文档目录)

## 指数没有符号的数用于 NUMVAL-F

**程序在运行中停在该语句处；此前显示和写出的内容都保留。** 给指数写上符号：写 `1.5E+3`，不写 `1.5E3`。

- 受影响的是：把 `1.5E3` 这样的文本交给 `NUMVAL-F` 的 Micro Focus 程序。没有指数的文本不受影响，其他方言也不受影响。
- 旧的结果是 1500，现在没有结果。`NUMVAL-F` 的页面要求指数带符号（GUID-5166B535），其他形式的实参结果未定义（HRLHLHPDF790）。
- 带指数、且指数前超过 16 位的数也一样，例如 `12345678901234567E+0`：页面只允许 16 位。旧的结果保留全部数字。这样的数请不带指数书写。
- `TEST-NUMVAL-F` 可以事先检查：文本是数时为 0，否则为第一个错误的位置，这里是 5。

下面的程序会停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT-X PIC X(8) VALUE "1.5E3".
       01 AMOUNT-N PIC 9(5)V99.
       PROCEDURE DIVISION.
           COMPUTE AMOUNT-N = FUNCTION NUMVAL-F(AMOUNT-X)
           DISPLAY AMOUNT-N
           GOBACK.
```

`run` 给出消息：

```text
NUMVAL-F cannot get a number from "1.5E3   "
```

改为 `VALUE "1.5E+3"` 后显示 `0150000`。
