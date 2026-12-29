# JSON 和 XML 中带 `#` 的数据名（Micro Focus）

Micro Focus 程序有 `#pid` 这样的数据名，并且读写的 JSON 或 XML 与早先构建的 Cobaltite 不同时，应了解的内容。

相关：[Micro Focus 的 JSON 和 XML](../dialects/compatibility/execution.md#micro-focus-的-json) · [全部文档](../README.md)

**使用 `--dialect MF` 时，数据名开头的 `#` 在 JSON 和 XML 中不属于名字。** Visual COBOL 11.0 对 `JSON PARSE`（AseJ0ppO6JrB4gBS5rE5FA）、`JSON GENERATE`（c5hUvFM3~REdTprn24lLIg）和 `XML GENERATE`（Su1UnFQnEH6nn8hS27gU_Q）都这样说明。其他方言不变。

## 哪些程序受影响

使用方言 `MF`，并且这些语句写出或填入名字以 `#` 开头的项的程序：

| 程序中有 | 早先的构建 | 现在 |
| --- | --- | --- |
| 对 `#pid` 的 `JSON GENERATE` | `"#pid":12` | `"pid":12` |
| 对 `#pid` 的 `XML GENERATE` | `<#pid>12</#pid>`，这不是有效的 XML | `<pid>12</pid>` |
| `JSON PARSE` 到 `#pid`，文本中是 `"pid"` | 该项保持原值，`JSON-STATUS` 为 3 | 该项得到这个值 |
| `JSON PARSE` 到 `#pid`，文本中是 `"#pid"` | 该项得到这个值 | 该项保持原值 |
| 同一组中有 `pid` 和 `#pid` | 可以运行 | `not supported: two items of … with the name pid` |
| 对 `#xml-a` 的 `XML GENERATE` | 可以运行 | 与 `xml-a` 一样被拒绝 |
| 对 `##a` 的 `XML GENERATE` | 可以运行 | `not supported: ##A in XML, as #a is not a valid name there` |

`#` 后面是数字的数据名，如 `#1st`，原来以 `not understood` 拒绝，现在可以运行：JSON 中的名字是 `1st`，XML 中是 `_1st`。

`#` 位于名字的两个字符之间的写法，如 `a#c`，不是名字（HRLHLHCLANU002、HRLHLHCLANU005）。这样的程序和以前一样在运行之前被拒绝，现在的消息是 `A#C is no name: a # can only be before a data name`。请改写为 `a-c`。末尾的 `#`，如 `01 a# PIC 9.`，以 `A# is no name: a # can only be before a data name` 拒绝；如果有语句使用这个名字，如 `DISPLAY a#`，程序以语法错误 `Incomplete parse` 拒绝。

## 示例

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 msg.
          05 #pid PIC 9(4) VALUE 12.
       01 TEXT-OF PIC X(80).
       PROCEDURE DIVISION.
           JSON GENERATE TEXT-OF FROM msg
           DISPLAY FUNCTION TRIM(TEXT-OF)
           XML GENERATE TEXT-OF FROM msg
           DISPLAY FUNCTION TRIM(TEXT-OF)
           MOVE '{"msg":{"pid":1289}}' TO TEXT-OF
           JSON PARSE TEXT-OF INTO msg
           DISPLAY #pid
           STOP RUN.
```

它显示 `{"msg":{"pid":12}}`、`<msg><pid>12</pid></msg>` 和 `1289`。

## 怎么办

如果对方需要 JSON 中的 `#`，或者两个项会得到相同的名字，请用 `NAME` 给出名字。它按所写的使用：

```cobol
           JSON GENERATE TEXT-OF FROM msg NAME OF #pid IS '#pid'
           JSON PARSE TEXT-OF INTO msg NAME OF #pid IS '#pid'
```

XML 没有带 `#` 的名字：在那里请给出不带 `#` 的名字。
