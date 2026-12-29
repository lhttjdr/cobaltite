# EXHIBIT 被拒绝或使程序停止时（Micro Focus）

本文是英文版 [`docs/using/exhibit.md`](../../using/exhibit.md) 的翻译，以英文版为准。

Micro Focus 的 `EXHIBIT NAMED` 或 `EXHIBIT CHANGED` 被拒绝或使运行结束时，应该修改或设置什么。

相关：[手册没有确定的行为](../unspecified-behaviour.md) · [各版本的支持情况](../dialects/compatibility/README.md) · [文档目录](../README.md#文档目录)

## 对组中的数据项使用 EXHIBIT NAMED

**除非语句限定了该数据项，否则程序在运行之前被拒绝。** 手册说显示的名称 “including any qualifiers”（HRLHLHPDF906），但没有说明语句中没有写出的限定词是否也包括在内。

这个程序会被拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-REC.
          05 PRICE PIC 9(3) VALUE 12.
       PROCEDURE DIVISION.
           EXHIBIT NAMED PRICE
           GOBACK.
```

消息的开头是：

```text
not supported: EXHIBIT NAMED PRICE, which is in a group and is not qualified: whether PRICE OF ORDER-REC is shown is not known (URR065
```

**应该写：** 名称加上它的一个组。这时会显示它所有的组，包括没有写出的组。

```cobol
           EXHIBIT NAMED PRICE OF ORDER-REC
```

显示：

```text
PRICE OF ORDER-REC = 012
```

**程序不能修改时应该设置：** 这时显示同样的一行，并警告没有手册保证这一结果：

```
cobaltite run --dialect MF --unspecified URR065=unguaranteed PRICES.cbl
```

用于整个项目，写在 `cobaltite.toml` 中：

```toml
[unspecified]
rules = { URR065 = "unguaranteed" }
```

- 不在任何组中的数据项两者都不需要。
- 带下标的数据项或数据项的一部分用于 `NAMED` 时以 `URR066` 拒绝，没有设置能接受它。把它送到一个单独的数据项，或使用不带 `NAMED` 的 `EXHIBIT`。

## CANCEL 之后的 EXHIBIT CHANGED

**运行在该语句处结束；此前显示和写出的内容都保留。** `EXHIBIT CHANGED` 显示 “since the last execution” 以来改变的内容（HRLHLHPDF906）。没有页面说明其程序的 `CANCEL`，或对其 `INITIAL` 程序的再次调用，是否会忘掉那次执行。

这个程序显示 `N = 1`，并在第二次调用中停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALLER.
       PROCEDURE DIVISION.
           CALL "COUNTS"
           CANCEL "COUNTS"
           CALL "COUNTS"
           DISPLAY "end"
           GOBACK.
       END PROGRAM CALLER.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 1.
       PROCEDURE DIVISION.
           EXHIBIT CHANGED NAMED N
           GOBACK.
       END PROGRAM COUNTS.
```

消息的开头是：

```text
not supported: EXHIBIT CHANGED which was executed before its program was canceled, or the INITIAL program called again: whether it compares with the values of before is not known (URR067
```

**应该写：** 去掉 `CANCEL`，或使用每次都显示该数据项的 `EXHIBIT NAMED`。

**程序不能修改时应该设置：** 这时上次显示的值在 `CANCEL` 之后仍然保留，并给出警告：

```
cobaltite run --dialect MF --unspecified URR067=unguaranteed CALLER.cbl
```

用于整个项目，写在 `cobaltite.toml` 中：

```toml
[unspecified]
rules = { URR067 = "unguaranteed" }
```

显示：

```text
N = 1
end
```

## 在哪里可以执行

- `run` 和编译后的程序执行上面所有的形式。在 Java 中 `EXHIBIT CHANGED` 被拒绝，因为尚未支持。
- 使用指令 `OUTDD` 时，这一行与 `DISPLAY` 的一样写到它的文件（[指令的效果](../dialects/compatibility/option-effects.md)）。
