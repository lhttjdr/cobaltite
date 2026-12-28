# 带 `RECORD VARYING` 时 `READ INTO` 的结果不同

使用 IBM、ISO 1985 或 Micro Focus 方言的程序，在 `READ ... INTO` 或 `RETURN ... INTO` 之后得到的结果与旧版 Cobaltite 不同时，应了解的内容。

相关：[该规则](../execution/semantic-rules.md) · [自己的规则文件](rule-files.md) · [全部文档](../README.md)

**如果 `FD` 或 `SD` 有 `RECORD VARYING`，`INTO` 就按组项传送记录：只传送字符，不作转换。** 旧版 Cobaltite 会像 `MOVE` 那样按记录的类型进行转换。

## 哪些程序受影响

- 方言：`IBM`、`ISO:1985` 和 `MF`。GnuCOBOL 仍像以前一样转换。
- 文件有 `RECORD VARYING`。对 Micro Focus 的行顺序文件，该子句不起作用，因此 `INTO` 在那里仍作转换。
- 记录是一个基本项，例如 `PIC 9(4)` 或 `PIC X(4)`，而且它或 `INTO` 后面的项是数字项、编辑项或带 `JUSTIFIED`。如果两者之一是组项，或者两者都是普通的 `PIC X`，结果不变。

这是各手册的要求：Enterprise COBOL 4.2 和 6.5（READ 和 RETURN）、X3.23-1985（VII-45）以及 Micro Focus（HRLHLHPDFB04）。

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
