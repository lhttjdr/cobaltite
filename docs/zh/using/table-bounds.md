# Micro Focus：下标超出表的范围

运行以 `a subscript of … is …, and has to be from 1 to …` 结束，或者以前会这样结束的程序现在继续执行时，应了解的内容。

相关：[带 `OCCURS DEPENDING ON` 的表](occurs-count.md) · [指令](directives.md) · [全部文档](../README.md)

**对 Micro Focus，只有超出整个表的下标才结束运行；指定 `NOBOUND` 时连这种下标也不结束运行。** 旧版 Cobaltite 不看指令，逐个检查下标。其他方言仍然如此。

## 哪些程序受影响

方言：只有 `MF`，适用于 `run` 和 `compile`。指定 `NOBOUND` 和 `NOBOUNDOPT` 时，`java` 也这样做；指定 `NOBOUND` 时 `BOUNDOPT` 忽略的数字，它同样会忽略。指定 `BOUND` 时，如果记录按字符保存（见下文），它也这样做；如果表是 Java 数组，它仍在每个超出自己范围的下标处结束运行，显示同样的信息：尚未支持。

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
- `CALL` 或 `INVOKE` 的 `RETURNING` 之后的数据项与其他位置规则相同。运行因它的下标而结束时，在 `CALL` 之前就结束：被调用的程序不会执行。
- 函数中与 `ALL` 并列的下标超出自己的范围时，如 `FUNCTION SUM(B(I ALL))`，Java 在那里结束运行：尚未支持。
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

本身就是表的记录，以及 `LINKAGE SECTION` 中带 `OCCURS 1` 的基本项，使用 `NOBOUND` 和 `NOBOUNDOPT`：

```cobol
      $SET NOBOUND NOBOUNDOPT
       identification division.
       program-id. storage.
       data division.
       working-storage section.
       01 r             occurs 2.
          03 c          pic x occurs 3.
       01 g             pic x(4) value "WXYZ".
       01 i             pic 9 value 5.
       procedure division.
           move "ABC" to r(1).
           move "DEF" to r(2).
           display c(1 i).
           call "given" using g i.
           goback.
       end program storage.
       identification division.
       program-id. given.
       data division.
       linkage section.
       01 e             pic x occurs 1.
       01 i             pic 9.
       procedure division using e i.
           subtract 2 from i.
           display e(i).
           goback.
       end program given.
```

- 先显示 `E`，即 `r(2)` 的第二个字符；再显示 `Y`，即 `g` 传入的 4 个字节中的第三个。
- 去掉 `subtract 2 from i.` 一行后，显示 `E` 之后运行结束：`E goes up to byte 5, but the program was called with something of 4 bytes`。

## NOBOUND 写在 SSRANGE 之前

**在所有版本中，写在 `NOBOUND` 之后的 `SSRANGE` 都会重新打开下标检查。** 不想检查时，把 `NOBOUND` 写在 `SSRANGE` 之后。

```cobol
      $SET NOBOUND NOBOUNDOPT SSRANGE"1"
       identification division.
       program-id. ordered.
       data division.
       working-storage section.
       01 g.
          03 e        pic x occurs 3.
          03 behind   pic x(3) value "XYZ".
       01 i           pic 9 value 5.
       procedure division.
           display e(i)
           goback.
```

- 运行结束：`a subscript of E is 5, and has to be from 1 to 3`。
- 第一行改为 `$SET SSRANGE"1" NOBOUND NOBOUNDOPT` 后，显示 `Y`。
- `SSRANGE` 的手册页说它立即设置 `BOUND`，6.0 与其他版本都是如此（HRCDRHCDIR6Q）。
- 立即设置的值可以由后面的指令重新设置（HRCDRHCDIR0X），因此 Cobaltite 在所有版本中都接受写在 `SSRANGE` 之后的 `NOBOUND`。7.0 的发行说明（00491644）暗示，7.0 之前的产品并不总是如此。
- 有用户[报告](https://community.rocketsoftware.com/rocket-visual-cobol-28/nobound-and-ssrange-setting-in-cobol-version-7-0-21240)，`NOBOUND` 写在 `SSRANGE` 之前的程序在 Visual COBOL 6.0 中继续运行，在 7.0 中以错误 153 结束。Cobaltite 以手册页为准，因此指定 `MF:VC-6.0` 时这种程序也会结束：请把 `NOBOUND` 写在 `SSRANGE` 之后。[查找记录](../../evidence/README.md#mf-nobound-before-ssrange)。

## 翻译成的 Java

**早期版本翻译出的 Java 可能不给任何信息就用错误的元素继续执行，所有方言都是如此。现在的 Java 与 `cobaltite run` 一样，在那里结束运行。** 请重新翻译，并把运行时的类（`Cobol.java` 等）与程序的类一起替换。

| 程序中有 | 早期版本翻译出的 Java | 现在的 Java |
| --- | --- | --- |
| 超过 9 位的下标、位置或长度，其值大于 2147483647 | 只看最后 32 位：4294967297 当作 1 | 运行结束 |
| 超过 9 位的 `OCCURS DEPENDING ON` 数据项，用于 `JSON`、`XML` 或带 `ALL` 的函数 | 同上：4294967299 当作出现 3 次 | 运行结束 |
| `CALL` 或 `INVOKE` 的参数，其下标在表之后 | 传递表之后的数据项 | 运行结束。对 Micro Focus，仍在最外层表之内的内容会传递（见下文） |

```cobol
       identification division.
       program-id. translated.
       data division.
       working-storage section.
       01 t.
          03 e        pic x occurs 3.
          03 behind   pic x.
       01 i           pic 9(10) value 4294967297.
       procedure division.
           move "ABCD" to t.
           display e(i).
           goback.
```

- 早期版本翻译出的 Java 显示 `A`，即 `e(1)`。
- 现在运行结束：`a subscript of E is 4294967297, and has to be from 1 to 3`。
- 请在程序中改正这个数。没有设置可以恢复以前的结果。

对 Micro Focus，指定 `NOBOUND` 和 `NOBOUNDOPT` 时，早期版本翻译出的 Java 在下标超出表时结束运行。现在的 Java 与 `cobaltite run` 一样：上面第一个示例显示 `Y`。位于表之后的接收项会改变该处的内容。需要检查时，请设置 `BOUND`。

对 Micro Focus，指定 `BOUND` 时，下标超出自己的范围、但没有超出最外层表，如第二个示例中的 `b(1 i)`：

- 早期版本翻译出的 Java 在那里结束运行。现在的 Java 与 `run` 和 `compile` 一样显示 `4`，也会把这样的元素传递给 `CALL`。位于那里的接收项会改变该处的内容。
- 前提是 Java 按字符保存该记录，如该示例：类中有类型为 `Cobol.Area` 的字段对应它。
- 否则表是 Java 数组，`PIC X` 数据项的表常常如此，运行仍在那里结束：尚未支持。请写成 `b(2 1)`，或者计算两个下标。

## 应该怎么做

- 如果下标必须在自己的范围内，请在程序中检查：`if i > 3 …`。对嵌套在另一个表中的表，没有指令会做这种检查。
- 如果程序依赖表之后的内容，请同时设置 `NOBOUND` 和 `NOBOUNDOPT`，并写在 `SSRANGE` 之后。
