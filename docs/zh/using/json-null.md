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

## SUPPRESS 使组项什么都不剩（Micro Focus）

**如果 `SUPPRESS` 排除了 `FROM` 的组项中的全部内容，`JSON GENERATE` 为该组项写 `{}`，在 3.0 中写 `null`**（Visual COBOL 和 Enterprise Developer 3.0、4.0 的 GUID-EA039140，Visual COBOL 12.0 的 bo4qNheOXKz7ZQdSPlaI1g）。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G.
   05 A PIC X(3) VALUE SPACES.
   05 H.
      10 B PIC 9 VALUE 0.
01 T PIC X(60).
01 N PIC 99.
PROCEDURE DIVISION.
JSON GENERATE T FROM G COUNT IN N SUPPRESS A B
DISPLAY T(1:N) " " N
STOP RUN.
END PROGRAM M.
```

| 方言 | 程序显示 |
| --- | --- |
| `MF`，以及 `MF:VC-4.0` 起 | `{"G":{}} 08` |
| `MF:VC-3.0` | `{"G":null} 10` |
| Cobaltite 旧版，`MF` | 运行在该语句处结束，消息为 `not supported: SUPPRESS which leaves nothing of G` |

- 带 `WHEN` 的 `SUPPRESS`，如果语句执行时每个条件都为真，结果相同。
- `G` 中什么都不剩的组项 `H` 被省略，3.0 也是如此。
- 接收项必须容得下 `SUPPRESS` 之前的文本，这与任何 `SUPPRESS` 相同。
- 使用内置规则时，以前能运行的程序结果不变；IBM 和 GnuCOBOL 写出的内容与以前相同。只有[缺少这条规则的规则文件](#缺少-json-all-suppressed-的规则文件)会使其中一些程序停下。

### 缺少 json-all-suppressed 的规则文件

**不继承任何方言的规则文件，要处理带 `SUPPRESS` 的 `JSON GENERATE`，就需要 `json-all-suppressed`。** 这样的程序以前能运行，`SUPPRESS` 还留下内容时也一样；现在它们在运行前被拒绝。没有 `SUPPRESS` 时照常运行。消息中有：

```
there is no rule for run.json-all-suppressed
```

- **办法：** 补上这条规则，或继承一个方言。`"null"` 用于 Visual COBOL 和 Enterprise Developer 3.0，`"empty-object"` 用于其他所有情形：

```toml
[run]
json-all-suppressed = "empty-object"
```
