# JSON 中的 null

`JSON GENERATE` 和 `JSON PARSE` 在 Micro Focus 和 IBM 中如何处理 `null`，以及已经使用 `INDICATING`、`IGNORING` 或 `CONVERTING ... NULL` 的 IBM 程序有哪些变化。

相关：[XML 和 JSON](../dialects/compatibility/execution.md#xml-和-json) · [手册未规定的行为](../unspecified-behaviour.md) · [全部文档](../README.md)

**对 Micro Focus，这些短语现在按 Visual COBOL 11.0 的规定运行。** 以前它们都被拒绝（c5hUvFM3~REdTprn24lLIg、rO5PKRtYxXpyRfrc_2cbqw）。下标 `ALL` 也能运行：`JSON GENERATE d FROM b1(ALL) NAME b1 OMITTED`（ap9ZLBEBQgJvQ8RYDXbucA）。

**对 IBM，如果带 `INDICATING` 的数据项遇到 null，之后读取 `JSON-STATUS` 的程序现在会停在读取处。** 旧版给出 0，而没有页面说明这个值。

## 示例

```cobol
       identification division.
       program-id. jsonnull.
       data division.
       working-storage section.
       01 g.
          05 a       pic x(3) value "old".
          05 a-null  pic x.
       01 d          pic x(40).
       procedure division.
           move '{"g":{"a":null}}' to d
           json parse d into g
             indicating a is json null using "Y" and "N" in a-null
           end-json
           if json-status = 0 display "all there" end-if
           display a a-null
           stop run.
```

| 版本和设置 | 结果 |
| --- | --- |
| 现在，`MF` 和 `IBM` | 运行在 `if` 处结束，消息为 `not supported: JSON-STATUS after a JSON PARSE with a null for an item which has INDICATING`，代码在 Micro Focus 为 `UXJ032`，在 IBM 为 `UXJ033` |
| `--unspecified UXJ=unguaranteed` | `JSON-STATUS` 为 32，程序显示 `oldY` |
| 旧版，`IBM` | 先显示 `all there`，再显示 `oldY` |

应做的修改：改为检查指示项，`if a-null = "N" display "all there" end-if`。程序随后显示 `oldY`。不读取 `JSON-STATUS` 的程序照旧运行。如果由内含程序读取它，运行在 `JSON PARSE` 处结束。

## 谁受影响

下表是以前能运行、现在会停止或结果不同的 IBM 程序。第二列中也给出 Micro Focus 在同一处的代码。

| 程序 | 代码 | 旧版 | 现在的结果和处理方法 |
| --- | --- | --- | --- |
| 在被指示的 null 之后读取 `JSON-STATUS` | `UXJ033`、`UXJ032` | 0 | 运行在该处结束；改为检查指示项，或接受 32（表中为 64） |
| 数组比表短，而且表或其中的数据项带 `INDICATING` | `UXJ035`、`UXJ034` | 其余元素的指示项保持原值 | 运行在该语句处结束；`unguaranteed` 给它们“不是 null”的值 |
| 文本中有指示项的名字 | `UXJ042`、`UXJ041` | `JSON-STATUS` 为 2 | 运行在该语句处结束；`unguaranteed` 与以前相同 |
| 对指示项使用 `NAME` 或 `SUPPRESS` | `UXJ040`、`UXJ039` | 没有作用 | 运行前拒绝；去掉该短语，或接受它没有作用 |
| `JSON PARSE` 中一个指示项用于两个数据项，或对带 `INDICATING` 的数据项使用 `SUPPRESS`，或对一个数据项给出两个常量 | `UXJ037`、`UXJ036` | 只有其中一个短语起作用 | 任何级别都在运行前拒绝；每个数据项只写一个短语 |
| `JSON PARSE` 中对字母数据项使用 `CONVERTING ... NULL USING ZERO` | 无 | 填入零 | 运行前拒绝，因为 `MOVE` 不允许 |
| 条件名带引用修饰，例如 `n-null(1:1)`，在 `BOOLEAN` 的 `USING` 之后也一样；使用 `BOOLEAN` 的 Micro Focus 程序同样受影响 | 无 | 被忽略 | 运行前拒绝；去掉引用修饰 |
| 一个数据项有两个互不矛盾的短语，例如两个指示项 | 无 | 第二个丢失 | 两个都起作用 |

以下情况以前被拒绝，现在可以运行：`JSON PARSE` 的文本中没有带 `INDICATING` 的数据项的名字，此时指示项得到“不是 null”的值；以及指示项位于组项之外。

要接受某个点，请写 `--unspecified UXJ033=unguaranteed`，或在 `cobaltite.toml` 的 `[unspecified]` 下写该代码。每个被接受的点都会给出警告。
