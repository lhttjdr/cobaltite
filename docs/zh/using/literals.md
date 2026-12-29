# `O"52"` 使程序停止时（Micro Focus）

本文是英文版 [`docs/using/literals.md`](../../using/literals.md) 的翻译，以英文版为准。

Micro Focus 程序中，数据项 `O` 紧挨着字面量，程序被拒绝，而用旧版 Cobaltite 能运行时，应该修改什么。

相关：[Micro Focus 的字面量](../dialects/compatibility/README.md) · [手册没有确定的行为](../unspecified-behaviour.md) · [文档目录](../README.md#文档目录)

**使用 `--dialect MF` 时，字母 `O` 后面紧跟引号会被读作八进制字面量，并被拒绝。** 关于托管 COBOL 的页面这样写它（Visual COBOL 12.0 的 Nskd_n6eAYpo1iRdMHiGag），没有页面说明原生 COBOL 是否有它。其他方言不变。

## 哪些程序受影响

| 程序中有 | 旧版 | 现在 |
| --- | --- | --- |
| 数据项 `O` 和 `DISPLAY O"52"`，中间没有空格 | 显示该项和字面量：`252` | `not supported: the octal literal O"52"`，代码为 `UDT064`，什么都不运行 |

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOGETHER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O PIC X VALUE "2".
       PROCEDURE DIVISION.
           DISPLAY O"52"
           STOP RUN.
```

## 怎么办

- 如果指的是数据项，在中间加一个空格：程序显示 `252`。

```cobol
           DISPLAY O "52"
```

- 如果指的是八进制数，用十六进制写：`h"2a"` 就是 `o"52"` 的数。
