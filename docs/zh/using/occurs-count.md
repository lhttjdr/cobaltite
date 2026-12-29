# 程序在带 `OCCURS DEPENDING ON` 的表处停止

运行以 `the number of occurrences in … is …, and has to be from … to …` 结束，而旧版 Cobaltite 不会这样时，应了解的内容。

相关：[手册未确定的行为](../unspecified-behaviour.md) · [对这种组项执行 `INITIALIZE`](initialize-depending.md) · [规则文件](rule-files.md) · [全部文档](../README.md)

**`DEPENDING ON` 后面的项的值必须在 `OCCURS` 的第一个数到第二个数之间。值不在此范围内时，运行在使用该组项或该表的地方结束。只需一项设置，次数较小的程序就能像以前一样运行：`--unspecified URR060=unguaranteed`。** 旧版 Cobaltite 只在超过第二个数时停止，并且把 0 说成下限。

## 哪些程序受影响

| 方言 | `OCCURS 2 TO 5`，值为 0 或 1 | `OCCURS 1 TO 5`，值为 0 | 依据 |
| --- | --- | --- | --- |
| `MF`，所有版本 | 运行结束 | 允许：没有出现 | HRLHLHPDF40F，一般规则 4b；`JSON PARSE` 的示例对 `1 to 5` 设置 0（abk1742952287635） |
| `IBM` | 运行结束 | 运行结束 | Enterprise COBOL 6.4 Language Reference，第 205 页 |
| `ISO:1985` | 运行结束 | 运行结束 | X3.23-1985，VI-27 |
| `RM` | 运行结束 | 运行结束 | RM/COBOL 12 Language Reference，第 121 页 |
| `GC` 以及 GnuCOBOL 的其他标准 | 允许 | 允许 | cobc 3.2，不带 `-debug` 实测 |

- 语句需要组项的长度，或把表作为整体使用时，才看这个值：`MOVE`、`DISPLAY`、比较、把它作为来源的 `STRING`、`UNSTRING` 和 `INSPECT`、`FUNCTION LENGTH`、`INITIALIZE`、`CALL BY CONTENT`、不带 `FROM` 的 `WRITE`、`REWRITE` 和 `RELEASE`、`SEARCH`、对表的 `SORT`，以及下标 `ALL`。
- `JSON GENERATE`、`JSON PARSE`、`XML GENERATE` 和 `XML PARSE` 以同样的方式检查其组项的长度。对 `MF`，前三个语句检查它们用到的每个表，不在组项末尾的表也检查（[JSON 和 XML](json-tables.md)）。
- 以下语句执行之前不需要有效的次数：
  - 用该组项执行 `CALL BY REFERENCE`：被调用的程序得到整个存储区，并可以设置次数（HRLHLHPDF804；Enterprise COBOL 6.4 Language Reference，第 206 页）。对 `IBM`，仅当记录中该组项后面没有其他项时如此。对 `MF`，使用 `ODOSLIDE` 且组项后面有其他项时也是如此；但使用 `ODOSLIDE` 时，本身位于表后面的参数需要有效的次数，因为它的位置由次数决定。
  - 该组项的 `ADDRESS OF`。
  - `DEPENDING ON` 后面的项在组项之内时，改变该组项的语句，因为它使用最大长度：`MOVE`、`ACCEPT`、`READ INTO`、`RETURN INTO`、`STRING INTO`、`UNSTRING INTO`，以及带 `FROM` 的 `WRITE`、`REWRITE` 和 `RELEASE`，它们先传送到记录。
- 带 `FROM` 的 `WRITE`、`REWRITE` 和 `RELEASE` 现在写出 `FROM` 后面的全部内容。旧版按语句之前记录中的次数截断它，而且不给出提示。例外是使用标准 `ibm` 和 `mvs` 的 `GC`（`--rules GC,GC+IBM` 和 `--rules GC,GC+MVS`），以及带 `ODOSLIDE` 的 `GC`：它们仍然只传送该次数所表示的长度，与 cobc 3.2 相同（实测），记录的其余部分保持原来的内容。
- 单个出现，例如 `amount(1)`，不按次数检查，因此程序可以先填入它再增大次数。这是一个已知的限制：IBM 要求此时次数也在范围之内（Enterprise COBOL 6.4 Language Reference，第 206 页）。
- 值超过第二个数时，`SEARCH` 现在立即结束运行。以前它可能先找到一个出现。
- Micro Focus 的任何指令都不改变这一点：`NOBOUND`、`BOUNDOPT`、`NOSSRANGE` 和 `ODOSLIDE` 针对的是下标、引用修饰以及表后面的内容。

## 示例

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 5.
       01 amounts.
          03 amount     pic 9 occurs 2 to 5 depending on used.
       procedure division.
           move "12345" to amounts.
           move 1 to used.
           display "amounts " amounts.
           goback.
```

| 方言 | 旧版 Cobaltite | 现在 |
| --- | --- | --- |
| `MF`、`IBM`、`ISO:1985` | `amounts 1` | 运行结束：`the number of occurrences in AMOUNTS is 1, and has to be from 2 to 5` |
| `GC` | `amounts 1` | `amounts 1` |

改为 `occurs 1 to 5` 和 `move 0 to used` 时：

| 方言 | 旧版 Cobaltite | 现在 |
| --- | --- | --- |
| `MF` | `amounts` 和一个空格 | 相同 |
| `IBM`、`ISO:1985` | `amounts` 和一个空格 | 运行结束：`the number of occurrences in AMOUNTS is 0, and has to be from 1 to 5` |

被调用的程序可以设置次数，所以下面的程序在每种方言中都能运行，并显示 `amounts 123`：

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 0.
       01 amounts.
          03 amount     pic 9 occurs 2 to 5 depending on used.
       procedure division.
           call "fills" using used amounts.
           display "amounts " amounts.
           goback.
       end program shows.
       identification division.
       program-id. fills.
       data division.
       linkage section.
       01 how-many      pic 9.
       01 all-amounts   pic x(5).
       procedure division using how-many all-amounts.
           move 3 to how-many.
           move "12345" to all-amounts.
           goback.
       end program fills.
```

通过 `FROM` 得到次数的记录也是如此。如果文件的记录是 `01 line-out.`、`03 used pic 9.` 和 `03 amount pic 9 occurs 2 to 5 depending on used.`，那么无论 `used` 之前是什么，`write line-out from "3123"` 都写出 `3123`。

## Micro Focus：其后还有内容的组项

**在默认的 `NOODOSLIDE` 下，只要记录中表之后还有数据项，含有该表的每个组项就始终具有所有出现，以该表结尾的组项也是如此。** HRLHLHPDF40F 说的是“所有含有该表的组项”。旧版 Cobaltite 让此例中的组项按次数取长度：

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 5.
       01 all-items.
          03 amounts.
             05 amount  pic 9 occurs 1 to 5 depending on used.
          03 last-one   pic x value "Z".
       procedure division.
           move "12345" to amounts.
           move 2 to used.
           display "amounts " amounts.
           goback.
```

| 方言 | 旧版 Cobaltite | 现在 |
| --- | --- | --- |
| `MF` | `amounts 12` | `amounts 12345` |
| 带 `$SET ODOSLIDE` 的 `MF`，以及 `IBM` | `amounts 12` | 相同 |

- 受影响的程序：把这种组项作为整体使用的 `MF` 程序，例如在 `MOVE`、`DISPLAY`、比较或 `LENGTH OF` 中。对它的 `MOVE` 现在会填满所有出现。
- 不受影响：以该表结尾的记录、`amount(1)` 这样的单个出现，以及只被另一项重定义的组项。
- 只要使用到次数为止的出现，就写出它们的字符：`display amounts(1:used)`。
- 位于另一个可变长表中的可变长表需要 `ODOSLIDE`（GUID-C0AA0079-7BA3-4751-8DDB-5B2578DA5EB6）。没有它时，外层表的一个出现现在被拒绝：`an OCCURS DEPENDING ON is in another one, which needs ODOSLIDE`。请设置该指令。

## 次数是表的元素

**对 `IBM`、`RM` 和 `GC`，`DEPENDING ON` 后面的名称不能带下标。这样的程序在运行之前被拒绝。** 旧版 Cobaltite 会运行它。

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9.
       01 counts.
          03 how-many   pic 9 occurs 2.
       01 amounts.
          03 amount     pic 9 occurs 1 to 5 depending on how-many(2).
       procedure division.
           move 3 to how-many(2).
           move how-many(2) to used.
           move "12345" to amounts.
           display "amounts " amounts.
           goback.
```

| 方言 | 旧版 Cobaltite | 现在 | 依据 |
| --- | --- | --- | --- |
| `IBM`、`RM`、`GC` | `amounts 123` | 拒绝：`HOW-MANY(2) cannot have a number of occurrences, as it is an element of a table` | Enterprise COBOL 6.4 Language Reference，PDF 第 233 页；RM/COBOL 12 Language Reference，消息 0438；cobc 3.2：语法错误 |
| `MF` | `amounts 123` | 相同 | HRLHLHPDF40F |

- 带 `$SET ODOSLIDE` 的 `MF` 只在含有 `how-many` 的表的各元素长度不同时拒绝，即该表中还有带 `DEPENDING ON` 的表时：`HOW-MANY(2) cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON`。次数的位置必须固定（HRLHLHPDF40F）。
- 怎么办：改用表之外的数据项，写 `depending on used`，并像示例那样在使用该表之前把次数传送给它。这样 `cobaltite run` 在这些方言中都能运行它。

## 怎么办

- 要让程序不加修改地运行，请接受 `URR060` 这一点。此时按原值使用次数并给出警告；没有手册保证编译器也这样做。一项设置就适用于 Micro Focus、IBM 和 COBOL 85 的所有程序：

```sh
cobaltite run --dialect IBM --unspecified URR060=unguaranteed shows.cbl
```

在项目中写入 `cobaltite.toml`：

```toml
[unspecified]
rules = { URR060 = "unguaranteed" }
```

- 在 `OCCURS` 中写程序实际使用的最小次数，例如 `occurs 0 to 5 depending on used`。表的大小不变，此时这里的每种方言都接受 0。
- 或者在次数过小时不使用该组项：`if used >= 2`。
- 小于 0 或大于 `OCCURS` 第二个数的次数，在这项设置下也使运行结束；没有出现时的 `ALL` 也是如此。
- 对于 `RM`，这项设置不起作用，因为它的手册规定了错误（102）。在那里可以用规则文件得到以前的结果，用 `--rules` 或 `cobaltite.toml` 中的 `rules` 指定。它也适用于其他方言，并且没有警告：在 `extends` 后面写 `MF`、`IBM` 或 `ISO1985`。

`occurs.toml`：

```toml
format = 1
name = "OCCURS DEPENDING ON as before"
extends = ["RM"]

[run]
occurs-count = "up-to-maximum"
```
