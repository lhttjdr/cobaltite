# Micro Focus：下标超出表的范围

运行以 `a subscript of … is …, and has to be from 1 to …` 结束，或者以前会这样结束的程序现在继续执行时，应了解的内容。

相关：[带 `OCCURS DEPENDING ON` 的表](occurs-count.md) · [指令](directives.md) · [全部文档](../README.md)

**对 Micro Focus，只有超出整个表的下标才结束运行；指定 `NOBOUND` 时连这种下标也不结束运行。** 旧版 Cobaltite 不看指令，逐个检查下标。其他方言仍然如此。

## 哪些程序受影响

方言：只有 `MF`，适用于 `run` 和 `compile`。`java` 仍在每个这样的下标处结束运行，显示 Java 的信息（`Index … out of bounds …`）：尚未支持。但指定 `NOBOUND` 时 `BOUNDOPT` 忽略的数字，它同样会忽略。

| 程序中的写法 | 旧版 | 现在 |
| --- | --- | --- |
| 外层 2 次、内层各 3 次的表中的 `B(1 I)`，`I` 为 4 | 运行结束 | 就是 `B(2 1)`：该位置仍在表内 |
| 位置在表外，`BOUND`（默认） | 运行结束 | 与以前相同 |
| 同上，指定 `NOBOUND` 和 `NOBOUNDOPT` | 运行结束 | 取同一记录中该处的内容，或作为参数传入的存储区中该处的内容；超出这些范围则运行结束 |
| 同上，只指定 `NOBOUND` | 运行结束 | `USAGE DISPLAY` 下标只取末尾几位，位数与出现次数的位数相同：在 50 次的表中，102 就是 2。仍在表外则运行结束 |

- `CHECK` 和 `SSRANGE` 会设置 `BOUND`。`NOCHECK` 会设置 `NOBOUND`，大型机的 `DIALECT`（如 `DIALECT"ENTCOBOL"`）也会。需要检查时，在它后面写 `BOUND`。
- 字面量下标（如 `B(1 4)` 或 `E(5)`）如果超出自己的范围，无论如何设置，都在运行之前被拒绝。
- 指定 `NOBOUND` 和 `NOBOUNDOPT` 时，图会给这种语句标上 `unknown: ["subscript"]`，`check` 和 `lint` 不提示该记录中哪些项从未使用。
- 指定 `ODOSLIDE` 且各次出现的长度会变化的表，与以前一样逐个检查下标。
- 作为接收项时，会改变该处的内容。指定 `NOBOUND` 时，那可能是记录中的另一个项。

手册依据：`BOUND`（HRCDRHCDIR1H）、`BOUNDOPT`（HRCDRHCDIR1I）、`CHECK`（HRCDRHCDIR8E）和 `SSRANGE`（HRCDRHCDIR6Q）。手册没有说明记录之后是什么，因此运行在那里结束。

## 示例

```cobol
      $SET NOBOUND NOBOUNDOPT
       identification division.
       program-id. bounds.
       data division.
       working-storage section.
       01 g.
          03 e        pic x occurs 3.
          03 behind   pic x(3) value "XYZ".
       01 i           pic 99 value 5.
       procedure division.
           display e(i)
           goback.
```

- 显示 `Y`，即 `behind` 的第二个字符。
- 去掉 `$SET` 一行后，运行结束：`a subscript of E is 5, and has to be from 1 to 3`。
- 只指定 `NOBOUND` 时也会结束：`a subscript of E is 5, and has to be from 1 to 3: with NOBOUND, what is behind a table is read only with NOBOUNDOPT too (HRCDRHCDIR1I)`。

表中的表，使用 `BOUND`：

```cobol
       identification division.
       program-id. nested.
       data division.
       working-storage section.
       01 t.
          03 a          occurs 2.
             05 b       pic 9 occurs 3.
       01 i             pic 9 value 4.
       procedure division.
           move "123456" to t.
           display b(1 i).
           goback.
```

- 显示 `4`，即 `b(2 1)`。
- 改为 `b(2 i)` 时运行结束：`a subscript of B is 4, and has to be from 1 to 3`。

## 应该怎么做

- 如果下标必须在自己的范围内，请在程序中检查：`if i > 3 …`。对嵌套在另一个表中的表，没有指令会做这种检查。
- 如果程序依赖表之后的内容，请同时设置 `NOBOUND` 和 `NOBOUNDOPT`。
