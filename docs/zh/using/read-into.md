# 带 `RECORD VARYING` 时 `READ INTO` 的结果不同

使用 IBM、ISO 1985 或 Micro Focus 方言的程序，在 `READ ... INTO` 或 `RETURN ... INTO` 之后得到的结果与旧版 Cobaltite 不同时，应了解的内容。

相关：[该规则](../execution/semantic-rules.md) · [自己的规则文件](rule-files.md) · [全部文档](../README.md)

**如果 `FD` 或 `SD` 有 `RECORD VARYING`，`INTO` 就按组项传送记录：只传送字符，不作转换。** 旧版 Cobaltite 会像 `MOVE` 那样按记录的类型进行转换。

## 哪些程序受影响

- 方言：`IBM`、`ISO:1985` 和 `MF`。GnuCOBOL 见[下文](#gnucobol)。
- 文件有 `RECORD VARYING`。对 Micro Focus 的行顺序文件，该子句不起作用，因此 `INTO` 在那里仍作转换。
- 结果在两种情况下可能不同：
  - `INTO` 后面的项是基本项，并且是数字项、编辑项或带 `JUSTIFIED`。这时记录可以是任何形式：基本项、组项或多个记录描述。
  - 记录是数字项或编辑项，而且 `INTO` 后面的项不是组项。
- 使用 Micro Focus 方言时，如果子句允许的记录比 `FD` 描述的更长，程序以前还可能因运行时错误 163 而停止。现在它会继续运行。

这是各手册的要求：Enterprise COBOL 4.2 和 6.5（READ 和 RETURN）以及 X3.23-1985（VII-45）。Micro Focus 关于 `RETURN` 的页面也有这条规则（HRLHLHPDFB04）；其关于 `READ` 的页面没有说明，因此以标准为准。

## 示例

这个程序显示 `READ` 之后 `amount` 的内容：

```cobol
       identification division.
       program-id. shows.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f record varying from 2 to 4.
       01 r             pic 9(4).
       working-storage section.
       01 amount        pic 9(8).
       01 amount-x redefines amount pic x(8).
       procedure division.
       main-paragraph.
           open output f.
           move 1234 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display amount-x ".".
           close f.
           stop run.
```

| 结果 | 显示 |
| --- | --- |
| 现在，按组项传送 | `1234    .` |
| 使用 `into-with-varying = "move"`，与旧版相同 | `00001234.` |

## 怎么办

- 如果要转换记录，请去掉 `INTO`，在 `READ` 之后写 `MOVE`：`read f.` 和 `move r to amount.`。这样在每种编译器上结果都相同。
- 如果不改程序而要得到旧的结果，请用 `--rules`，或在 `cobaltite.toml` 中用 `rules` 指定一个规则文件。`extends` 写您的方言：`IBM`、`ISO1985` 或 `MF`。

`into.toml`：

```toml
format = 1
name = "INTO as before"
extends = ["IBM"]

[run.files]
into-with-varying = "move"
```

在命令行中：

```sh
cobaltite run --rules into.toml --dialect IBM shows.cbl
```

## GnuCOBOL

**使用方言 `GC` 时，`READ` 和 `RETURN` 的 `INTO` 对所有文件都传送记录的字符，与 cobc 3.2 相同。** 旧版 Cobaltite 传送的是数字，因此当记录是一个带小数、带符号或用法不是 `DISPLAY` 的数字项时，结果会改变。

```cobol
       identification division.
       program-id. price.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(3)v9.
       working-storage section.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output f.
           move 12.3 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display "into: " amount.
           move r to amount.
           display "move: " amount.
           close f.
           stop run.
```

它显示 `into: 123.00` 和 `move:  12.30`；旧版两处都显示 12.30。带符号的记录或 `COMP-3` 的记录得到零；接收项是 `USAGE DISPLAY` 的整数时，[程序会停止](characters-to-numbers.md#程序何时停止)，因为 cobc 在那里得不到数。要得到数字，请写不带 `INTO` 的 `READ`，再写 `MOVE`。
