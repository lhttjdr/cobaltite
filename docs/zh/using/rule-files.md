# 自己的规则文件

您的编译器与 Cobaltite 所知的不同时，如何告诉它：未列出的发行版或补丁、从该版本起不同的规则，以及它不认识的指令。

相关：[规则及文件的格式](../execution/semantic-rules.md) · [版本的名字](versions.md) · [指令](directives.md) · [全部文档](../README.md)

**写进一个规则文件，再用 `--rules` 或 `cobaltite.toml` 中的 `rules` 指定这个文件。** 它的键与内置文件相同，内容优先于内置文件。

## 示例

`our.toml`，用于带有自己补丁的 Visual COBOL 2.3 Update 2：

```toml
format = 1
name = "our compiler"
extends = ["MF"]
vendor = "MF"

[release."VC-2.3-U2-OURS"]
parent = "VC-2.3-U2"
title = "Visual COBOL 2.3 Update 2 with our patches"

[since."VC-2.3-U2-OURS".run]
# Our handbook, page 7.
quote = "apostrophe"

[directive.OUR-TRACE]
page = "our handbook, page 12"

[[directive.OUR-TRACE.form]]
plain = true
nothing = true

[[directive.OUR-TRACE.form]]
value = "FULL"
refused = "as a program which is not here writes the trace"
```

命令行：

```sh
cobaltite run --rules our.toml --dialect MF:VC-2.3-U2-OURS PROG.cbl
```

在 `cobaltite.toml` 中：

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-2.3-U2-OURS"
rules = ["our.toml"]
```

这样，`QUOTE` 是撇号，`$SET OUR-TRACE` 被略过，`$SET OUR-TRACE"FULL"` 以给出的理由被拒绝。用同一个文件和 `--dialect MF:VC-2.3-U2` 时，`QUOTE` 是双引号。

## 文件中可以写什么

| 键 | 含义 |
| --- | --- |
| `vendor` | 文件所说的是哪个厂商的发行版：`MF`、`IBM`、`FUJITSU` 或 `ISO`。使用下面的键时必须写，并且必须是这些规则的方言 |
| `[release."<名字>"]` | 自己的发行版。`parent`（必须写）是它所来自的发行版，`title` 是完整的名称 |
| `[since."<发行版>".<节>]` | 从该发行版起，对所有来自它的发行版成立的规则。写 `level 18` 代替发行版时，表示该级别及以上的所有发行版 |
| `[directive.<NAME>]` 和 `[[directive.<NAME>.form]]` | 指令，只能与 `vendor = "MF"` 一起使用：哪些发行版有它，每种形式做什么 |
| `[why]` | 指令的 `why` 所指的文本 |

- 自己的发行版做的事与 `parent` 完全相同，只有您的文件针对它所说的除外。它的级别和保留字也是 `parent` 的，所以 `level`、`words`、`stands-for`、`was` 和 `checked` 会被拒绝。
- 对 Cobaltite 不认识的指令，形式可以写 `rules`、`nothing`、`refused` 或 `outside-only`。指向 Cobaltite 代码的键（`code`、`setting`、`point`、`unsettled`、`default`）会被拒绝。
- 对 Cobaltite 认识的指令，文件只能说明哪些发行版有它，或有它的某个值：`has`、`why`、`since` 和 `set`。要改变它的作用，请直接给出规则。
- 文件中的错误会连同行号报告，此时不检查也不执行任何程序。同一条规则以两种写法出现（如 `COMP-6` 和 `COMPUTATIONAL-6`），无论在 `since` 之外还是在同一个发行版中，也是错误：请只保留其中一行。
- 所有的键见[各发行版的规则](../execution/semantic-rules.md#各发行版的规则)和[各发行版的指令](../execution/semantic-rules.md#各发行版的指令)。

## 哪个值有效

- 您的文件中的值优先于内置的值。有几个文件时，后面的优先；后面的文件可以使用前面文件中的发行版。
- **第二个文件里不要写 `extends = ["MF"]`。** 写了，这个文件就再带来一遍内置的值，它们优先于前一个文件的值；不写，这个文件就只包含其中写明的内容。
- **不在 `since` 中的值对所有发行版都成立**，即使它与 Cobaltite 中最后一个发行版的值相同。对随发行版而不同的规则，如果这个值不是给较早的发行版用的，请写在 `since` 中。
- **文件中的 `syntax = "MF:NE-3.0"` 使文件没有写到的规则取该发行版的值。** 如果您的文件在那里写了发行版，却依赖最后一个发行版的值，请检查这一点。
- **如果没有文件继承方言，就只有文件中写明的规则。** 需要其他规则的程序在运行前被拒绝，消息给出规则的名字：[带 `SUPPRESS` 的 `JSON GENERATE`](json-null.md#缺少-json-all-suppressed-的规则文件)为 `there is no rule for run.json-all-suppressed`，[带 `AS` 的 `EXTERNAL` 记录](calls.md#缺少-external-record-names-的规则文件)为 `run.external-record-names`，[多个项的级别 66 的 `MOVE`](move.md#缺少-renames-moves-的规则文件)为 `run.renames-moves`。
  - `[run]` 下有三条规则可以省略。省略时按下表处理：

    | 规则 | 没有它时 |
    | --- | --- |
    | `binary-byte-order` | `"big-endian"`：`BINARY`、`COMP` 和 `COMP-4` 的最高字节在前 |
    | `stop-with-text` | `"shown"`：带字面量的 `STOP` 显示该字面量 |
    | `sign-of-zero` | 文件有 `environment = "micro-focus"` 时为 `"kept"`，否则为 `"dropped"`：负数的数字被截成零时是否保留负号 |

  - 带 `syntax = "HITACHI"` 的文件必须写明它们，因为 Hitachi COBOL2002 对每一条都有不同的做法。写成 `"unknown"` 的规则与其他规则一样视为未知。
  - **继承方言的文件使用该方言的 `sign-of-zero`，即使它给出另一个 `environment`。** 如果您的文件继承 `IBM` 并写有 `environment = "micro-focus"`，而零需要保留负号，请加上 `sign-of-zero = "kept"`。`FUJITSU` 和 `common` 没有这三条规则，所以继承它们的文件按上表处理。
- 选项（例如源程序中的指令）优先于所有文件。
  - Micro Focus 的 `P64` 和 `INTLEVEL` 只说明二进制项最多有多少位。文件中与内置值不同的 COMP、COMP-5 或 COMP-X 的大小保持不变，位数也以文件为准。`IBMCOMP` 和 `NOIBMCOMP` 说明字节数，因此会替换它们。

## 未列出的补丁

`MF:VC-2.3-U2-HF07`、`MF:NE-5.1-WP7` 之类，即在已列出的发行版后面加 `HF`、`WP` 或 `PU` 和数字的名字，按该发行版处理，并给出警告；`check`、`lint`、`run` 和 `test` 的 [JSON](json.md) 中也有它，语言服务器不显示它。如果补丁改变了什么，请用 `[release]` 添加它，这样就没有警告。其他未知的版本都是错误。

## 值来自哪里

`cobaltite rules` 显示所选发行版的规则。`--why` 说明其中一条来自哪里：

```sh
cobaltite rules --rules our.toml --dialect MF:VC-2.3-U2-OURS --why run.quote
```

- 它显示值、依据的种类、文件和行号、从哪个发行版起成立、文件中旁边的注释，以及它取代了什么。对 `storage`，还会说明是否没有读过该发行版的页面。
- 依据的种类跟随值：您的文件的 `[evidence]` 说明其自身的值以及它只是继承的规则是如何得知的。内置文件的值保留自己的依据。
- 键可以是规则（`run.quote`）、节（`storage`）或 Micro Focus 的指令（`CHECKDIV`）。
- `--json` 以 [JSON](json.md) 给出相同的内容。不能与 `--project` 一起使用，因为项目中各文件的规则可以不同。
- `cobaltite rules` 只显示规则文件，不显示运行时按平台和级别加入的默认值。所以在 UNIX 上从级别 16 起和只写 `MF` 时，它仍显示 `run.program-names` 为 `any-case`，而运行时使用 `CASE`（[UNIX 上的默认值](program-names.md#the-default-on-unix)）。

## 仅为假定的规则

**程序可能依赖于厂商的页面没有说明的规则。这时 `run`、`compile` 和 `java` 会在错误输出上列出它：**

```text
What the program does may depend on rules which are only assumed: run.moved-floats
```

- 这不是错误：程序照常运行或生成，退出状态不变，编译后的程序和 Java 代码中也没有这一行。
- `run` 在第一条语句之前给出，`compile` 和 `java` 在翻译时给出。`test` 只给出一次；使用 `--json` 时，它是类别为 `assumed` 的一项。
- 使用 IBM 的方言时，程序用 `MOVE` 或 `VALUE` 把数值放入 `COMP-1` 或 `COMP-2` 项才会出现；使用 Micro Focus 的方言时，程序在手册没有说明的地方用到[四条规则](../execution/semantic-rules.md#micro-focus-的假定规则)之一才会出现，例如 `CALL`、指针、`COMP-5` 或 `COMP` 的 `DISPLAY`；使用 RM/COBOL 时，字节顺序起作用的程序才会出现。GnuCOBOL 的规则是实测的，所以不会出现。
- 早先的 Cobaltite 在 `java` 时不给出它。把错误输出上的任何文字都当作失败的脚本，应改为检查退出状态。
- 如果您从手册或编译器得知该值，请连同依据写进规则文件，如上所述。之后就不再列出该规则。
