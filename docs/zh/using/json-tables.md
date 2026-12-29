# 当 JSON 或 XML 中的表元素过少时

Micro Focus 程序在 `JSON GENERATE`、`JSON PARSE` 或 `XML GENERATE` 处停止，并给出关于元素个数的消息时，需要了解的内容。

相关：[Micro Focus 的 JSON](../dialects/compatibility/execution.md#micro-focus-的-json) · [全部文档](../README.md)

**这些语句使用表时，`DEPENDING ON` 后的数据项必须在 `OCCURS` 的下限和上限之间；对 `JSON GENERATE`，用 `SUPPRESS` 略去该表时也一样。** 旧版 Cobaltite 在这里接受从 0 到上限的任何数。手册要求这一范围（HRLHLHPDF40F 一般规则 4b）。

## 谁受影响

- 只有方言 `MF`，并且只有下限为 2 或更大的表，例如 `OCCURS 2 TO 5`。
- 以前能运行的程序有两种：表是组项的最后一项；或者打开了指令 `ODOSLIDE`，表后面还有其他项。没有 `ODOSLIDE` 时，表后面有其他项的组项以前无论元素个数是多少都被拒绝。
- 个数超过上限时，和以前一样结束运行。表在组项末尾时，消息里写的是组项：`the number of occurrences in G is 6, and has to be from 2 to 5`。
- `1 TO` 和 `0 TO` 也接受 0 个元素：`JSON GENERATE` 写 `[]`，与 Micro Focus 的教程相同。

## 示例

```cobol
       identification division.
       program-id. counts.
       data division.
       working-storage section.
       01 n       pic 9 value 1.
       01 g.
          05 t    pic x occurs 2 to 5 depending on n value "v".
       01 d       pic x(40).
       procedure division.
           json generate d from g
           display function trim(d)
           stop run.
```

| 版本 | 结果 |
| --- | --- |
| 现在 | 运行结束，消息为 `the number of occurrences in G is 1, and has to be from 2 to 5`（`URR060`） |
| 旧版 | `{"g":{"t":["v"]}}` |

## 怎么办

写出该数据项实际会有的最小个数：`occurs 1 to 5`。程序随后显示 `{"g":{"t":["v"]}}`。存储不变，因为它总是按上限分配。

也可以不修改程序，用 `--unspecified URR060=unguaranteed` 运行，与[其他语句](occurs-count.md)相同。此时按较小的个数处理并给出警告，程序显示同样的文本。没有手册保证编译器也这样做。小于 0 或大于上限的个数仍使运行结束；对 `XML GENERATE`，0 也是如此（`UXJ002`），因为没有手册说明它对空表写什么。

## 接收项位于表的未用存储中

接收项、`COUNT` 的数据项或 `JSON PARSE` 的文本通过 `REDEFINES` 位于表当前没有的元素的存储中时，程序也会停止。这只涉及没有 `ODOSLIDE` 的 `MF`，并且记录中表之后还有数据项，与表的下限无关：此时组项始终具有所有元素（HRLHLHPDF40F），所以接收项与它重叠，而语句禁止重叠（c5hUvFM3~REdTprn24lLIg）。该数据项在组项之内还是在组项之后都一样。只有记录以该表结尾时，组项才到最后一个现有元素为止，其后的存储可以使用。

```cobol
       identification division.
       program-id. unused.
       data division.
       working-storage section.
       01 n       pic 9 value 1.
       01 g.
          05 t    pic x(40) occurs 1 to 3 depending on n.
          05 k    pic x value "k".
       01 r redefines g.
          05      pic x(80).
          05 d    pic x(40).
       procedure division.
           move "v" to t(1)
           json generate d from g
           display function trim(d)
           stop run.
```

| 版本 | 结果 |
| --- | --- |
| 现在 | 运行结束，消息为 `D overlaps another item of the same statement` |
| 旧版 | 运行前就拒绝，与没有 `ODOSLIDE` 时表后面有数据项的所有组项一样 |

怎么办：用组项之外的数据项作接收项，例如 `01 d pic x(40).`。程序随后显示 `{"g":{"t":["v"],"k":"k"}}`。

下面的程序中，该数据项在组项之后，旧版能运行它：

```cobol
       identification division.
       program-id. behind.
       data division.
       working-storage section.
       01 n          pic 9 value 1.
       01 rec.
          03 g.
             05 t    pic x(40) occurs 1 to 3 depending on n.
          03 k       pic x value "k".
       01 r redefines rec.
          05         pic x(80).
          05 d       pic x(40).
       procedure division.
           move "v" to t(1)
           json generate d from g
           display function trim(d)
           stop run.
```

| 版本 | 结果 |
| --- | --- |
| 现在 | 运行以同样的消息结束 |
| 旧版 | `{"g":{"t":["v"]}}` |

解决办法相同，程序随后重新显示 `{"g":{"t":["v"]}}`。
