# `READ INTO` 的结果不同时

程序在 `READ ... INTO` 或 `RETURN ... INTO` 之后得到的结果与旧版 Cobaltite 不同时，应了解的内容：[带 `RECORD VARYING`](#带-record-varying) 的文件、[只有一个记录描述且没有该子句](#只有一个记录描述且没有-record-varying)的文件、[带 `JUSTIFIED` 的项](#带-justified-的项或记录)、[`SORT` 或 `MERGE` 之后的短记录](#sort-或-merge-之后对短记录使用-return-into)，以及 [GnuCOBOL](#gnucobol)。

相关：[该规则](../execution/semantic-rules.md) · [自己的规则文件](rule-files.md) · [全部文档](../README.md)

## 带 `RECORD VARYING`

**如果 `FD` 或 `SD` 有 `RECORD VARYING`，`INTO` 就按组项传送记录：只传送字符，不作转换。** 旧版 Cobaltite 会像 `MOVE` 那样按记录的类型进行转换。

### 哪些程序受影响

- 方言：`IBM`、`ISO:1985` 和 `MF`。GnuCOBOL 见[下文](#gnucobol)。
- 文件有 `RECORD VARYING`。对 Micro Focus 的行顺序文件，该子句不起作用，因此 `INTO` 在那里仍作转换。
- 结果在两种情况下可能不同：
  - `INTO` 后面的项是基本项，并且是数字项或编辑项。这时记录可以是任何形式：基本项、组项或多个记录描述。
  - 记录是数字项或编辑项，而且 `INTO` 后面的项不是组项。
- 带 `JUSTIFIED` 的项从另一边填充：见[下文](#带-justified-的项或记录)。
- 使用 Micro Focus 方言时，如果子句允许的记录比 `FD` 描述的更长，程序以前还可能因运行时错误 163 而停止。现在它会继续运行。

这是各手册的要求：Enterprise COBOL 4.2 和 6.5（READ 和 RETURN）以及 X3.23-1985（VII-45）。Micro Focus 关于 `RETURN` 的页面也有这条规则（HRLHLHPDFB04）；其关于 `READ` 的页面没有说明，因此以标准为准。

### 示例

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

### 怎么办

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

## 只有一个记录描述且没有 `RECORD VARYING`

**`READ ... INTO` 和 `RETURN ... INTO` 的结果，与不带 `INTO` 的语句再加上对记录的 `MOVE` 相同。** 在下列情况下，旧版 Cobaltite 传送的是记录的字符。依据：Enterprise COBOL 6.5 的 READ 和 RETURN（第 438、444 页）与 MOVE（第 417、418 页）；Micro Focus 的 HRLHLHPDFB02 和 HRLHLHPDFA02；X3.23-1985 的 VII-45。

| 哪些程序受影响 | 旧版 | 现在 |
| --- | --- | --- |
| `IBM`，以及带 `HOSTFD` 的 `MF`：记录是一个带小数、带符号或 `COMP`、`COMP-3`、`COMP-1` 的数字项，传送到数字项或编辑项 | 12.3 变成 123.00，或因不是有效数字而停止 | 12.30 |
| 同上：记录是一个带符号或 `COMP` 的整数，传送到 `PIC X` 项 | 记录的字节 | 它的数字，不带符号 |
| 同上：记录是组项，传送到数字项或编辑项 | 转换成数字：`00012300` | 按组项传送：`0123    ` |
| `ISO:1985`：含 `OCCURS DEPENDING ON` 的组项，传送到数字项 | 作了转换 | 按组项传送 |
| `IBM`、`MF` 和 `ISO:1985`：`RECORD CONTAINS` 的字符数多于记录描述，记录是一个数字项或编辑项，传送到 `MOVE` 允许的任何项 | 程序停止，或把记录后面的内容也一起传送：`0123456789` | 只传送记录：`0123      ` |
| `IBM`：同样的情况，记录是 `PIC X` 或组项 | 把记录后面的内容也一起传送 | 只传送记录 |
| `MF` 和 `ISO:1985`：同样的情况，记录是组项，传送到数字项 | 转换成数字 | 把整个记录区按组项传送 |
| `IBM`：读到的记录比唯一的记录描述短，且该描述是数字项；传送到数字项或编辑项，或者把带符号、`COMP` 或 `COMP-3` 的数字传送到 `PIC X` | `run` 用读到的字节得出一个数字；Java 停止 | 程序停止 |
| 带 `HOSTFD` 的 `MF`：同样的情况，以及传送到组项以外的 DBCS 记录 | 传送读到的字节 | 程序由 `UFI041` 这一点停止 |
| `IBM`，以及带 `HOSTFD` 的 `MF`：带小数的数字或浮点数，传送到 `PIC X` 项；`RECORD CONTAINS` 的字符数多于记录时，`MF` 和 `ISO:1985` 也一样 | 传送它的字节 | 运行前拒绝 |
| `IBM`，以及带 `HOSTFD` 的 `MF`：字母数字编辑的记录（如 `PIC X0XX`）传送到数字项 | 把它的字符当作数字 | 运行前拒绝 |
| 带 `HOSTFD` 的 `MF`：`BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG` 或 `BINARY-DOUBLE` 的记录传送到 `PIC X` 项或组项 | 传送它的字节 | 运行前拒绝，与没有 `HOSTFD` 时相同 |
| 带 `HOSTFD` 和 `SIGNDISCARD` 的 `MF`：带符号的数字传送到组项 | 带符号：`001r` | 它的数字：`0012` |
| 带 `HOST-NUMMOVE` 的 `MF`：`USAGE DISPLAY` 的记录，其字符不是数字 | 照样传送 | 程序停止 |
| `IBM`：`PIC X` 的记录传送到国家字符项 | 传送它的字节 | 每个字符变成一个国家字符 |
| `IBM` 和 `MF`：`PIC A` 的记录传送到数字项，数字或数字编辑的记录传送到 `PIC A` 项，或 `USAGE INDEX` 的记录传送到任何项 | 可以运行 | 运行前拒绝 |
| `GC`：记录是组项，传送到数字项 | 按组项传送 | 把它的字符作为数字，与 cobc 3.2 相同 |

第一个程序显示 ` 12.30.`；使用 `IBM` 时，旧版显示 `123.00.`

```cobol
       identification division.
       program-id. amounts.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(3)v9.
       working-storage section.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output f.
           move 12.3 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display amount ".".
           close f.
           stop run.
```

下一个程序显示 `0123      .`；旧版显示 `0123456789.`

```cobol
       identification division.
       program-id. longer.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
           select g assign to "f.dat".
       data division.
       file section.
       fd f record contains 10.
       01 r             pic x(10).
       fd g record contains 10.
       01 q             pic 9(4).
       working-storage section.
       01 shown         pic x(10).
       procedure division.
       main-paragraph.
           open output f.
           move "0123456789" to r.
           write r.
           close f.
           open input g.
           read g into shown.
           display shown ".".
           close g.
           stop run.
```

### 比描述短的记录

这种记录后面的字节是未定义的（Enterprise COBOL 6.5，第 439、442 页），也没有哪一页说明一个数字项的一部分是什么数。使用 `IBM` 时程序在 `READ` 处停止；使用 `MF` 和 `HOSTFD` 时由 `UFI041` 这一点停止。消息的开头是：

```text
Q is used, but READ left it undefined, as the record of G was shorter
```

字符，以及传送到组项的记录，只传送读到的部分。要使用短记录，请为它写出描述，并检查长度。这个程序显示 ` 56.00.`：

```cobol
       identification division.
       program-id. lengths.
       environment division.
       input-output section.
       file-control.
           select g assign to "f.dat".
       data division.
       file section.
       fd g record varying from 2 to 4 depending on len.
       01 q             pic 9(3)v9.
       01 q-short       pic 99.
       working-storage section.
       01 len           pic 99.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output g.
           move 2 to len.
           move 56 to q-short.
           write q-short.
           close g.
           open input g.
           read g.
           if len = 4
             move q to amount
           else
             move q-short to amount
           end-if.
           display amount ".".
           close g.
           stop run.
```

### 被拒绝的写法

`run`、`compile`、`java` 和 `check` 会说明原因和办法：

```text
R is a number with decimals, so it cannot be moved to code-x, which is alphanumeric: READ INTO moves the record as MOVE does; a record which is a group is moved as its characters
```

```text
R is alphabetic, so it cannot be moved to amount, which is numeric-edited: READ INTO moves the record as MOVE does; a record with PICTURE X is moved as an integer
```

- 要得到数字的字符，请把记录写成组项：用 `01 r.` 和 `05 r-number pic 9(3)v9.` 代替 `01 r pic 9(3)v9.`
- 要得到 `PIC A` 记录中的数字，请用 `PIC X` 描述该记录。
- 使用 `MF` 和 `ISO:1985` 时，小数的消息以 `T cannot receive a number with decimals` 开头，其中 T 是接收项；`check` 不把它算作错误：使用 `MF` 时是提示（`which not all compilers can move`），使用 `ISO:1985` 时是 `uncertain`。

## 带 `JUSTIFIED` 的项或记录

**在 `INTO` 或 `FROM` 按组项传送的地方，带 `JUSTIFIED` 的项从右边开始填充，与传送组项的 `MOVE` 相同。** 旧版 Cobaltite 从左边填充。无论记录怎样描述，它的字符都不变。

依据：组项传送是字符到字符的传送（Enterprise COBOL 6.5，第 418 页；HRLHLHPDFA02；X3.23-1985，VI-105），这种传送从右边填充带 `JUSTIFIED` 的项（第 203 页；X3.23-1985，IV-17）。

| 受影响的程序 | 旧版 | 现在 |
| --- | --- | --- |
| `IBM`、`ISO:1985` 和 `MF`：文件有 `RECORD VARYING`，`READ ... INTO` 或 `RETURN ... INTO` 的项带 `JUSTIFIED`；`1234` 传送到 `PIC X(8)` | `1234    ` | `    1234` |
| 同上，传送到 `PIC X(2)`：项太短 | `12` | `34` |
| 同上，使用 `READ`，4 个字符中只读到 2 个 | `12      ` | `      12` |
| `MF` 和 `NOIOCONV`：`READ ... INTO` 的项带 `JUSTIFIED`，没有 `RECORD VARYING` 时也一样；`1234` 传送到 `PIC X(8)` | `1234    ` | `    1234` |
| 同上，没有 `RECORD VARYING`，4 个字符中只读到 2 个：传送的是记录区，包括记录后面的空格 | `12      ` | `    12  ` |
| `MF` 和 `NOIOCONV`：`WRITE ... FROM` 的记录带 `JUSTIFIED`；`0123` 传送到 `PIC X(6)` | `0123  ` | `  0123` |

程序不会因此停止。`GC` 没有变化，它以前就从右边填充。使用 `IBM`、`ISO:1985` 和 `MF` 时，要从左边填充，请使用不带 `JUSTIFIED` 的项或记录。

使用 `IBM`、`ISO:1985` 和 `MF` 时，第一个程序显示 `    1234.` 和 `      12.`；旧版显示 `1234    .` 和 `12      .`

```cobol
       identification division.
       program-id. sides.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f record varying from 2 to 4 depending on len.
       01 r             pic x(4).
       working-storage section.
       01 len           pic 99.
       01 shown         pic x(8) justified right.
       procedure division.
       main-paragraph.
           open output f.
           move "1234" to r.
           move 4 to len.
           write r.
           move 2 to len.
           write r.
           close f.
           open input f.
           read f into shown.
           display shown ".".
           read f into shown.
           display shown ".".
           close f.
           stop run.
```

下一个程序使用 `MF` 和 `--directives NOIOCONV`，显示 `  0123.`；旧版显示 `0123  .`

```cobol
       identification division.
       program-id. sent.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic x(6) justified right.
       working-storage section.
       01 code-x        pic x(4) value "0123".
       procedure division.
       main-paragraph.
           open output f.
           write r from code-x.
           close f.
           open input f.
           read f.
           display r ".".
           close f.
           stop run.
```

**尚未支持**（同样是这三种方言）：记录比 `SD` 中最长的记录短时，`RETURN ... INTO` 传送整个记录区，因此右端是记录后面的内容：得到 `    12  `，而不是 `      12`。旧版得到 `12      `，同样不正确。请像[下面的第二个程序](#sort-或-merge-之后对短记录使用-return-into)那样检查长度，并从短记录自己的描述传送。

## `SORT` 或 `MERGE` 之后对短记录使用 `RETURN INTO`

**如果 `SD` 的记录只有一种长度，`SORT` 和 `MERGE` 会用空格补足 `USING` 文件中较短的记录，`RETURN ... INTO` 传送的是补足后的记录。** 记录中数字的字节这时可能是空格：二进制项的数不是短记录看上去的那个数，压缩十进制项则根本没有数。

- `MF`：关于 `SORT` 和 `MERGE` 的页面有这条规则（HRLHLHPDFC04、HRLHLHPDFA01）。
- `ISO:1985`：X3.23-1985，XI-17 和 XI-9：记录 "is space filled on the right"（右侧用空格填充）。
- `IBM`：采用 X3.23-1985 的同一规则。Enterprise COBOL 的页面没有说明用什么补足记录；[查找过的资料](../../evidence/README.md#ibm-sort-and-merge-of-a-file-whose-records-are-shorter-than-the-one-record-of-the-sd)。
- `GC`：记录同样被补足，但 [`INTO` 取其字符](#gnucobol)，因此下面的程序显示 `0000000056.00`（cobc 3.2）。

文件中有一个由两个字符 `56` 组成的记录，`SD` 的记录是四个字节。这四个字节是 `56` 和两个空格，即 X"35362020"，作为二进制数是 892739616。使用 `IBM` 和 `MF` 时程序显示 `089273961600`，即 `amount` 的 12 位数字；`ISO:1985` 还显示小数点，即 `0892739616.00`：

```cobol
       identification division.
       program-id. sorted.
       environment division.
       input-output section.
       file-control.
           select w assign to "f.dat".
           select g assign to "f.dat".
           select s assign to "s.wrk".
       data division.
       file section.
       fd w record varying from 2 to 4 depending on len.
       01 w-short       pic x(2).
       01 w-long        pic x(4).
       fd g record varying from 2 to 4.
       01 q             pic x(4).
       sd s.
       01 r             pic 9(9) comp.
       working-storage section.
       01 len           pic 99.
       01 amount        pic 9(10)v99.
       procedure division.
       main-paragraph.
           open output w.
           move 2 to len.
           move "56" to w-short.
           write w-short.
           close w.
           sort s on ascending key r using g
             output procedure is show-it.
           stop run.
       show-it.
           return s into amount at end continue end-return.
           display amount.
```

空格不是压缩十进制数，因此在 `IBM`、`MF` 和 `ISO:1985` 下遇到压缩十进制项时程序会停止：如果该项是键，在 `SORT` 处停止，消息为 `R does not have a valid number in it`；否则在使用该项的地方停止，消息为 `N does not have a valid number in it`。

使用 `GC` 时什么都不用做，因为 `INTO` 已经得到 56。这时请保持文件原样：对二进制记录，`INTO` 取的是字符，而这些字符不是数，下面的第一种方法会显示 `0000000000.00`。

使用 `IBM`、`MF` 和 `ISO:1985` 时，两种方法任选其一：

- 让文件的记录都是同一长度，即 `SD` 记录的长度。使用 `01 w-long pic 9(9) comp.`、`move 4 to len`、`move 56 to w-long` 和 `write w-long` 时，程序在 `IBM` 和 `MF` 下显示 `000000005600`，在 `ISO:1985` 下显示 `0000000056.00`。
- 在 `SD` 中也描述短记录，并在不带 `INTO` 的 `RETURN` 之后检查长度。这时 `SORT` 不补足记录。键必须在所有记录之内，否则程序被拒绝：`R is not in all records of S`。这个程序在 `IBM` 和 `MF` 下显示 `000000005600`，在 `ISO:1985` 下显示 `0000000056.00`：

```cobol
       identification division.
       program-id. asked.
       environment division.
       input-output section.
       file-control.
           select w assign to "f.dat".
           select g assign to "f.dat".
           select s assign to "s.wrk".
       data division.
       file section.
       fd w record varying from 2 to 4 depending on len.
       01 w-short       pic x(2).
       01 w-long        pic x(4).
       fd g record varying from 2 to 4.
       01 q             pic x(4).
       sd s record varying from 2 to 4 depending on len.
       01 r             pic 9(9) comp.
       01 r-short       pic x(2).
       working-storage section.
       01 len           pic 99.
       01 amount        pic 9(10)v99.
       procedure division.
       main-paragraph.
           open output w.
           move 2 to len.
           move "56" to w-short.
           write w-short.
           close w.
           sort s on ascending key r-short using g
             output procedure is show-it.
           stop run.
       show-it.
           return s at end continue end-return.
           if len = 4
             move r to amount
           else
             move r-short to amount
           end-if.
           display amount.
```

**尚未支持：** 如果 `SD` 有多种长度的记录，使用 `IBM`，或使用 `MF` 和 `HOSTFD` 时，较短记录后面的字节是未定义的。在 `READ` 之后使用这些字节，程序会停止；在 `RETURN` 之后程序会继续使用它们，不给出消息。去掉最后这个程序中的 `IF`，只写 `move r to amount`，在这些方言下就会显示 `089273961600`。因此请像该程序那样检查长度。

## GnuCOBOL

**使用方言 `GC` 时，`READ` 和 `RETURN` 的 `INTO` 对所有文件都传送记录的字符，与 cobc 3.2 相同。** 旧版 Cobaltite 传送的是数字，因此当记录是一个带小数、带符号或用法不是 `DISPLAY` 的数字项时，结果会改变。记录是组项、传送到数字项或编辑项时也会改变：内容为 `0123` 的组项得到 123，而不是按组项传送。

```cobol
       identification division.
       program-id. price.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(3)v9.
       working-storage section.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output f.
           move 12.3 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display "into: " amount.
           move r to amount.
           display "move: " amount.
           close f.
           stop run.
```

它显示 `into: 123.00` 和 `move:  12.30`；旧版两处都显示 12.30。带符号的记录或 `COMP-3` 的记录得到零；接收项是 `USAGE DISPLAY` 的整数时，[程序会停止](characters-to-numbers.md#程序何时停止)，因为 cobc 在那里得不到数。要得到数字，请写不带 `INTO` 的 `READ`，再写 `MOVE`。
