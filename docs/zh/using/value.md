# VALUE 有两个数而被拒绝时

本文是英文版 [`docs/using/value.md`](../../using/value.md) 的翻译，以英文版为准。

带有 `VALUE 10 -1` 或 `VALUE 1 1` 的程序被拒绝，而用旧版 Cobaltite 能运行时，应该修改什么。

相关：[规则及其页面](../dialects/compatibility/README.md) · [PERFORM、NOT 或 SET TO TRUE 结果出乎意料时](control-flow.md) · [文档目录](../README.md#文档目录)

**运算符前后都有空格，所以 `10 -1` 是两个数：10 和 -1。** 只有条件名（级别 88）可以有两个值。其他情况由 `run`、`compile` 和 `java` 拒绝，不执行任何东西。

## 受影响的程序

| 程序中有 | `--dialect` | 旧版 | 现在 |
| --- | --- | --- | --- |
| `78 K VALUE 10 -1` | MF | `K` 是 9 | `10 -1 in the VALUE of K is two numbers: an operator has a space after it (HRLHLPDF603S001), as in 10 - 1` |
| `01 N PIC 9 VALUE 1 1` | MF、IBM、ISO 1985、RM | `N` 没有初值，也没有消息 | `the VALUE of N has more than the one literal which that of a data item can have` |
| 同上，或带 `VALUES ARE 1 2 3` 的表 | GnuCOBOL 和其他 | 同上 | `not supported: the VALUE of N with several literals, FROM or REPEATED` |
| `88 A VALUE 1 -1` | 全部 | 被拒绝 | 可以运行：`A` 在 1 和 -1 时为真 |

使用 `--dialect GC` 时，`78 K VALUE 10 -1` 仍是 9，与 cobc 3.2 相同。

## 如何修改

- 级别 78 中写上空格：`78 K VALUE 10 - 1` 是 9。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUES1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 K VALUE 10 -1.
       PROCEDURE DIVISION.
           DISPLAY K
           STOP RUN.
```

- 数据项只保留它应有的那一个值：`VALUE 1`。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUES2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 1 1.
       PROCEDURE DIVISION.
           DISPLAY N
           STOP RUN.
```

- 对于表，用 `MOVE` 给每个元素赋值，或在一个组中写出各个值并重新定义它。
