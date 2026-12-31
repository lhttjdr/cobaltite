# 运行日立 COBOL2002 程序

`run`、`compile` 和 `java` 对 `--dialect HITACHI` 与 `HITACHI64` 的程序做什么。

相关：[文件中的规则](../execution/semantic-rules.md) · [自己的规则文件](rule-files.md) · [兼容性](../dialects/compatibility/README.md) · [所有文档](../README.md)

**`HITACHI` 和 `HITACHI64` 的程序会执行。** `HITACHI-run.toml` 和 `HITACHI.toml` 含有手册给出的值：用 `+`、`-`、`*` 的算术（也支持小数、`ROUNDED`、`GIVING` 和最多 30 位的结果）；比较和条件；`MOVE`；`INSPECT`；`SEARCH`；带 `OCCURS DEPENDING ON` 的表；`STRING` 和 `UNSTRING`；`PERFORM`；表的 `SORT`；`ACCEPT FROM DATE`、`DAY` 和 `TIME`；以及其手册提到的函数。`FUJITSU` 仍整体拒绝，消息为 `it is not known how FUJITSU executes programs`。`check`、`lint`、`format`、`layout` 和 `analyze` 也能读取这些程序。

**按名称拒绝的内容。** 每条拒绝都给出规则、页码和可以改写成什么。被拒绝的有：除法（`DIVIDE`、`/`、`REMAINDER`）、`**` 和数字函数（`run.arithmetic`）；`BINARY`、`COMP` 和 `COMP-4`（`run.binary-byte-order`），以及 `COMP-5` 和 `COMP-X`（`run.comp-5`）；`CALL`、`CANCEL` 和包含的程序（`run.program-names`、`run.finding-programs`）；从控制台 `ACCEPT`（`run.accept`）；浮点数（`run.floating-point`）；`RECURSIVE`（`run.recursion`）；带字面量的 `STOP`（`run.stop-with-text`）；指针、对象、调试、`REPORT` 和 `SORT-RETURN`（`run.pointers`、`run.objects`、`run.debug-item`、`run.debug-subjects`、`run.reports`、`run.sort.sort-return`）；以及文件，直到它的规则完成。OpenTP1 的调用（`CBLDCRPC` 等）也是 `CALL`，所以同样被拒绝，描述中有 `[opentp1]` 时也一样：请用其他方言的规则运行这样的程序，例如 `--dialect MF`（[OpenTP1](input/README.md#opentp1)）。

**除以常数写成乘积。** 没有值按手册的位数截断商：把除以 100 写成 `COMPUTE C = A * 0.01`。结果是 123.45：

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic 9(5) value 12345.
01 c pic 9(5)v99.
01 e pic z(4)9.99.
procedure division.
compute c = a * 0.01
move c to e
display e
stop run.
```

**数字的 DISPLAY。** 没有页面说明 `DISPLAY` 如何显示数字，所以默认拒绝（`URR070`）。编辑项不需要这一点：

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic 9(2) value 5.
01 b pic 9(2) value 7.
01 c pic 9(4).
01 e pic z(2).
procedure division.
compute c = a * b
move c to e
display e
stop run.
```

用命令行上的 `--unspecified URR070=unguaranteed`，或在项目的 `cobaltite.toml` 中写（`cobaltite run --project .`），数字显示为其各位数字，有符号的项在前面加符号，`SIGN TRAILING SEPARATE` 时在后面，并给出一次警告。该程序显示 033：

```toml
[unspecified]
rules = { URR070 = "unguaranteed" }
```

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 n pic 9(3) value 33.
procedure division.
display n
stop run.
```

有符号的项同理显示 -012 +012 012-；此时 Java 仍拒绝有符号的项，作为尚未支持，消息为 `by the rule run.display-numbers = "sign-in-front"`：

```toml
[unspecified]
rules = { URR070 = "unguaranteed" }
```

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic s9(3) value -12.
01 b pic s9(3) value 12.
01 t pic s9(3) sign trailing separate value -12.
procedure division.
display a ' ' b ' ' t
stop run.
```

带符号或小数的数字字面量在任何情况下都拒绝：把它写在引号里。

**缩写条件中的 NOT。** 在 `>=` 和 `<=` 之前它属于运算符，在 `<>` 和 `UNEQUAL TO` 之前它是逻辑运算（3021-3-605-60，第 455、456、564 页第 4 项）。该程序显示 `not >= is the operator` 和 `not <> is logical`：

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic 9 value 5.
01 b pic 9 value 4.
01 c pic 9 value 7.
01 d pic 9 value 3.
procedure division.
if a not >= c and d display 'wrong' else display 'not >= is the operator' end-if
if a > b and not <> c or d display 'not <> is logical' end-if
stop run.
```

**文件尚未支持。** 带文件的程序在运行前被拒绝，并给出文件所需的五条规则。消息为 `it is not known how HITACHI executes the file F: there are no rules for run.files.assigned-name, run.files.length-of-record, run.files.rest-of-area, run.files.status and run.files.record-contains`：

```cobol
identification division.
program-id. M.
environment division.
input-output section.
file-control.
select f assign to 'f.dat'.
data division.
file section.
fd f.
01 r pic x(3).
procedure division.
open output f
write r from 'abc'
close f
stop run.
```

这五条规则有值以后，文件名按原样取，在第一个空格或 X'00' 处截断（3021-3-602-50，第 124 和 129 页），不读取环境变量。空名称在 `OPEN` 处停止，消息为 `not supported: opening F, as its name is empty: it ends at the first space or X'00' (3021-3-602-50, p. 124)`；`stdin`、`stdout` 和 `stderr` 在 `OPEN` 处停止，消息为 `not supported: the file F is assigned to stdin, which is a standard file of the process (3021-3-602-50, p. 125) and not done yet`；不是数据项、也不属于 `SD` 的词是设备，拒绝消息为 `not supported: the file F is assigned to the device SYS-01, whose path is in the environment variable CBL_SYS_01 (3021-3-602-50, p. 126), which is not done yet: write the path as a literal, or move it to a data item and assign the file to that`。`STDOUT` 和 `./stdout` 是这些名称的文件。

**自己的规则文件。** 用 `-BigEndian,Bin` 编译的程序写 `binary-byte-order = "big-endian"`；用 `-MinusZero` 编译的程序写 `sign-of-zero = "dropped"`：

```toml
format = 1
name = "our-run"
extends = ["HITACHI64"]

[run]
binary-byte-order = "big-endian"
sign-of-zero = "dropped"
```

用 `cobaltite rules --rules our-run.toml --dialect HITACHI64 --why run.binary-byte-order` 检查它。

**限制。** 在文件末尾或出错后的 `READ` 之后记录区是未定义的；使用它的程序得到最后一条记录，没有提示。记录只有 5 字节时写 `RECORD CONTAINS 5 TO 8` 会被拒绝。另一个运行已打开的文件不会被拒绝为状态 93。含有 `USAGE INDEX`、`BINARY-LONG` 等的组项不能被移动、比较或显示。对含有 `OCCURS DEPENDING ON` 表且表后有内容的组项执行 `INITIALIZE` 会被拒绝。带 `SAMENDIO` 或 `SAMAADV` 的 `CBLD_<file>` 不会被读取。Java 拒绝位于 `OCCURS DEPENDING ON` 表之后的项、在 `URR070` 下 `DISPLAY` 有符号的项、表的 `SORT`，以及向带 `OCCURS DEPENDING ON` 的组项 `STRING` 或 `UNSTRING`；它对字节不是数字的项给出的消息与 `run` 和编译的程序不同。
