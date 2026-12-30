# 用报表名执行 `GENERATE`

报表的合计与旧版 Cobaltite 不同，或者程序在 `GENERATE` 处被拒绝，消息为 `the report SALES-LIST has more than one DETAIL, and then GENERATE has to name one of them and not the report` 时，请看本页。两个报表中有同名的组时，参见[下文](#两个报表中有相同的名字)。

相关：[报表功能中可以运行的部分](../dialects/compatibility/execution.md) · [全部文档](../README.md)

**用报表名执行 `GENERATE` 时不打印 DETAIL，但现在会为它做其余的一切：`SUM … UPON` 会累加，它的 `USE BEFORE REPORTING` 会执行。** 旧版两者都不做，也没有消息，所以这样的合计偏小，常常是 0。

**报表有多个 DETAIL 时，必须写其中一个的名字。** 否则 `MF` 和 `ISO:1985` 在运行前就拒绝程序，`IBM` 和 `GC` 则可以运行。

## 哪些程序受影响

| 程序中有 | 旧版 Cobaltite | 现在 | 依据 |
| --- | --- | --- | --- |
| 对报表的 `GENERATE`，以及对唯一 DETAIL 的 `SUM … UPON` | 不累加 | 累加 | HRLHLHRWRI11，一般规则 11；X3.23-1985，XIII-58 |
| 对报表的 `GENERATE`，以及对唯一 DETAIL 的 `USE BEFORE REPORTING` | 不执行该过程 | 在累加合计之后执行 | 同上 |
| `MF`、`ISO:1985`：对报表的 `GENERATE`，以及两个或更多 DETAIL | 可以运行；不带 `UPON` 的 `SUM` 会累加，`SUM … UPON` 不累加 | 被拒绝，合计原本正确的程序也一样 | HRLHLHRWRI11，语法规则；X3.23-1985，XIII-56 |
| `IBM`：同上 | 同上 | 可以运行，相当于对每个 DETAIL 各执行一次 `GENERATE`：是多个 DETAIL 的 `SOURCE` 的数据项，为其中每个各累加一次。如果其中一个 DETAIL 有 `USE BEFORE REPORTING` 则被拒绝，因为没有手册说明是否执行它 | COBOL Report Writer Precompiler，SC26-4301-03，第 214 页 |
| `GC`：同上 | 同上 | 可以运行，每个数据项累加一次，带 `UPON` 时也一样 | cobc 3.2，实测 |
| `IBM`：有多个 DETAIL，且不带 `UPON` 的 `SUM` 的数据项只是其中一部分的 `SOURCE` | 对任何 DETAIL 的 `GENERATE` 都累加 | 只有对以它为 `SOURCE` 的 DETAIL 执行 `GENERATE` 时才累加 | COBOL Report Writer Precompiler，SC26-4301-03，第 183 页 |
| `UPON` 两次写同一个 DETAIL | 累加一次 | 累加两次；`GC` 拒绝 `UPON` 后有多个名字，与 cobc 3.2 相同 | HRLHLHRWRI10；X3.23-1985，XIII-54 |

不受影响的有：用 DETAIL 的名字执行的 `GENERATE`（最后两行的情况除外），以及最多有一个 DETAIL 的报表中不带 `UPON` 的 `SUM`。

## 示例

```cobol
       identification division.
       program-id. sales.
       environment division.
       input-output section.
       file-control.
           select list-file assign to "sales.txt"
               organization line sequential.
       data division.
       file section.
       fd list-file report is sales-list.
       working-storage section.
       01 branch       pic 9 value 1.
       01 amount       pic 9(4) value 100.
       report section.
       rd sales-list control is branch.
       01 sale type detail line plus 1.
          03 column 1  pic x(6) value "sale".
          03 column 8  pic zzz9 source amount.
       01 type control footing branch line plus 1.
          03 column 1  pic x(6) value "total".
          03 column 8  pic zzz9 sum amount upon sale.
       procedure division.
           open output list-file.
           initiate sales-list.
           generate sales-list.
           move 250 to amount.
           generate sales-list.
           terminate sales-list.
           close list-file.
           goback.
```

`sales.txt` 中只有合计：

| 旧版 Cobaltite | 现在 |
| --- | --- |
| `total     0` | `total   350` |

对 `IBM`，在示例中增加第二个不含 `amount` 的 DETAIL `other`，去掉 `upon sale`，并把第一个 `generate` 写成 `generate sale`，第二个写成 `generate other`：合计以前是 `total   350`，现在是 `total   100`。写上 `upon sale other` 后又是 `total   350`。

## 应该怎么做

- **合计变了**：不用改程序，新的合计符合手册。旧版用这样的程序打印的报表，请重新生成。
- **`IBM` 只为部分 DETAIL 累加某个数据项，而您想为全部累加**：在 `UPON` 后写上所有 DETAIL 的名字。
- **程序被拒绝**：把报表名换成一个 DETAIL 的名字。如果不想打印它的行，就抑制打印。在示例中，把 `generate sales-list` 换成 `generate sale`，并把过程部的开头写成下面这样，得到的文件相同：

```cobol
       procedure division.
       declaratives.
       hide section.
           use before reporting sale.
       hide-it.
           suppress printing.
       end declaratives.
       main section.
       start-it.
           open output list-file.
```

## 两个报表中有相同的名字

**两个报表中有同名的组或合计时，在 `OF` 或 `IN` 之后写报表名，说明指的是哪个报表。** 在 `GENERATE` 中、`UPON` 之后、`USE BEFORE REPORTING` 中都可以这样写，带 `SUM` 的数据项在任何使用它的地方也可以。语句中不写时被拒绝，消息为 `SALE is ambiguous: it has 2 definitions`。在报表内部，`UPON sale`、`SUM sold` 和 `SOURCE sold` 指本报表的名字。`GC` 在这里也拒绝 `UPON sale` 和 `SUM sold`，而且始终拒绝对带 `SUM` 的数据项使用 `SOURCE`，因为 cobc 3.2 中它的值是最后打印的内容。`IBM` 拒绝 `SOURCE sold`，因为其手册只对 `SUM` 和 `UPON` 说明指本报表。

```cobol
       identification division.
       program-id. regions.
       environment division.
       input-output section.
       file-control.
           select north-file assign to "north.txt"
               organization line sequential.
           select south-file assign to "south.txt"
               organization line sequential.
       data division.
       file section.
       fd north-file report is north-list.
       fd south-file report is south-list.
       working-storage section.
       01 amount       pic 9(4) value 100.
       01 shown        pic zzz9.
       report section.
       rd north-list control is final.
       01 sale type detail line plus 1.
          03 column 1  pic x(6) value "sale".
          03 column 8  pic zzz9 source amount.
       01 total type control footing final line plus 1.
          03 column 1  pic x(6) value "total".
          03 sold column 8 pic zzz9
             sum amount upon sale of north-list.
       rd south-list control is final.
       01 sale type detail line plus 1.
          03 column 1  pic x(6) value "sale".
          03 column 8  pic zzz9 source amount.
       01 total type control footing final line plus 1.
          03 column 1  pic x(6) value "total".
          03 sold column 8 pic zzz9
             sum amount upon sale of south-list.
       procedure division.
       declaratives.
       last-line section.
           use before reporting total of south-list.
       show-it.
           move sold of south-list to shown
           display "south:" shown.
       end declaratives.
       main section.
       start-it.
           open output north-file south-file
           initiate north-list south-list
           generate sale of north-list
           move 250 to amount
           generate sale of south-list
           generate sale of south-list
           terminate north-list south-list
           close north-file south-file
           goback.
```

程序显示 `south: 500`。`north.txt` 中有一笔 100 和合计 100，`south.txt` 中有两笔 250 和合计 500。

| 名字 | `MF`、`ISO:1985` | `IBM` | `GC` |
| --- | --- | --- | --- |
| 组：`sale of north-list` | 报表名 | 报表名 | 不能限定：`is not defined`，与 cobc 3.2 相同 |
| 带 `SUM` 的数据项：`sold of south-list` | 它所在的组、组中有名字的行、报表名，或者由内到外写其中几个：`sold of total of south-list` | 只能是报表名 | 它所在的组，用于 `SUM` 子句。在语句中被拒绝，因为 cobc 3.2 中它的值是最后打印的内容 |
| 依据 | HRLHLHRWRI17、HRLHLHRWRI10、HRLHLHRWRI1C、HRLHLHRWRI0Q；X3.23-1985，XIII-22、52 和 66 | SC26-4301-03，第 51、168、213 和 312 页 | 实测 |

对 `GC`，请给各组起不同的名字。

**哪些程序受影响：** 旧版拒绝带限定的写法。以下程序以前可以运行，现在被拒绝：

| 程序中有 | 旧版 Cobaltite | 现在 | 应写什么 |
| --- | --- | --- | --- |
| `MF`、`ISO:1985`、`GC`：`MOVE sold OF total`，WORKING-STORAGE 的组 `total` 中有数据项 `sold`，报表的组 `total` 中也有带 `SUM` 的数据项 `sold` | 取 WORKING-STORAGE 的数据项 | `SOLD OF TOTAL is ambiguous: it has 2 definitions`（HRLHLHCLANU045F001） | 给带 `SUM` 的数据项换一个名字 |
| `MF`、`ISO:1985`：一个报表中写 `SOURCE sold`，而只有另一个报表有带 `SUM` 的数据项 `sold` | 打印另一个报表的合计 | `SOLD is an item with SUM of another report, which SOURCE cannot name`（HRLHLHRWRI0Z；X3.23-1985，XIII-51） | 在打印该行之前 `move sold to carried`，并写 `source carried` |
| `MF`、`ISO:1985`：`CONTROL IS sold`，即另一个报表中带 `SUM` 的数据项 | 可以运行 | `SOLD is an item with SUM, which cannot be a control`（HRLHLHRWRI0N；X3.23-1985，XIII-15） | 同上，写 `control is carried` |

`IBM` 仍像以前一样运行这三种程序（SC26-4301-03，第 158 和 312 页）。Java 对 `IBM` 拒绝第三种：请在每个 `GENERATE` 之前 `move sold to carried`，并写 `control is carried`。

### 另一个报表打印内容的合计

**`IBM` 和 `GC` 尚不支持：** `SUM` 或 `UPON` 指明另一个报表，例如在 `south-list` 中写 `sum sold of north-list` 或 `upon sale of north-list`。`IBM` 有这两种写法（SC26-4301-03，第 175 和 282 页）。cobc 3.2 接受不带报表名的写法，但累加的是该数据项最后一次打印时的值，并且忽略 `UPON`。程序在运行前被拒绝。对 `MF` 和 `ISO:1985`，这样的合计是程序的错误。

请改用 WORKING-STORAGE 的两个数据项，这里是 `carried` 和 `all-sold`，都是 `pic 9(4) value 0`，并在 `south-list` 的合计中写 `source all-sold`：

```cobol
       procedure division.
       declaratives.
       add-north section.
           use before reporting total of north-list.
       add-it.
           add sold of north-list to carried.
       south-total section.
           use before reporting total of south-list.
       take-it.
           move carried to all-sold
           move 0 to carried.
       end declaratives.
```

- 第二个节让每个合计从 0 开始，`SUM` 在打印之后会自动这样做（第 169 页）。没有它，`south-list` 的第二组就会包含第一组的金额。
- 代替 `upon sale of north-list` 时，去掉第一个节，并在每个 `generate sale of north-list` 之后写 `add amount to carried`。`GC` 只能用这种写法，因为它拒绝在语句中使用 `sold`；其各组的名字不同。
- `IBM` 中对同一报表内不带 `SUM` 的数据项写 `sum`：改写它的 `source`，并用 `upon` 指明 DETAIL（第 167 页）。
