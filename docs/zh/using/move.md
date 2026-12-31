# 对多个项的 MOVE 给出另一个值时（GnuCOBOL）

本文是英文版 [`docs/using/move.md`](../../using/move.md) 的翻译，以英文版为准。

GnuCOBOL 方言的程序用 `run` 或编译后运行，结果与旧版 Cobaltite 不同时需要了解的内容。

相关：[语义规则](../execution/semantic-rules.md) · [翻译成 Java](../translation/java.md) · [文档目录](../README.md#文档目录)

**对多个项的 MOVE 会为每个接收项重新读取发送项，与 cobc 3.2 相同。** 以下条件都满足时，某个项得到的值与以前不同：

- `MOVE` 有两个或更多接收项；
- 发送项没有下标，也没有引用修改；
- 前面的某个接收项与发送项共用一部分存储，原因可以是 `REDEFINES`、同在一个组中，或指针；或者发送项是长度由 `OCCURS DEPENDING ON` 决定的组，而前面的某个接收项就是 `DEPENDING ON` 后面的项。

| 方式 | 旧版 | 现在 |
| --- | --- | --- |
| `run`、编译后的程序 | 所有项都得到语句执行前的值 | 该项被赋值时那里的内容 |
| Java 程序 | 与现在相同；但发送项的长度由 `OCCURS DEPENDING ON` 决定时，为语句执行前的值 | 该项被赋值时那里的内容 |

其他方言仍只读取一次发送项。对带下标或引用修改的项，GnuCOBOL 也是如此。

## 示例

下面的程序显示 `ababcdef/ababcdef`：对 `b` 的移动改变了 `x`，`y` 得到新的值。旧版显示 `abcdefgh/ababcdef`。

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 x pic x(8) value 'abcdefgh'.
01 r redefines x.
 05 filler pic xx.
 05 b pic x(6).
01 y pic x(8).
procedure division.
move x to b y. display y '/' x. stop run.
```

含有 `OCCURS DEPENDING ON` 的组，其长度也会重新确定。下面的程序显示 `3bc   /3bc   /3` 和 `5bcde /5bcde /5`，旧版显示 `3bcdef/3bcdef/3` 和 `5b    /5b    /5`。第二行中 `x` 变长，重新包含其存储中原有的内容：

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 n pic 9 value 6.
01 x.
 05 e pic x occurs 1 to 6 depending on n.
01 y pic x(6).
01 w pic x(6).
procedure division.
move '3bcdef' to x. move x to n y w. display y '/' w '/' n.
move 2 to n. move '5b' to x. move x to n y w. display y '/' w '/' n. stop run.
```

如果前面的某个接收项把出现次数设为大于该表最大值的数，运行就在那里停止，与以这样的次数使用该组的任何地方相同。旧版按语句执行前的长度继续运行。

**应做什么：** 如果所有项都应得到最初的值，请先把它移到一个单独的项中。下面的程序显示 `abcdefgh/ababcdef`：

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 x pic x(8) value 'abcdefgh'.
01 r redefines x.
 05 filler pic xx.
 05 b pic x(6).
01 y pic x(8).
01 keep pic x(8).
procedure division.
move x to keep. move keep to b y. display y '/' x. stop run.
```

## 多个项或一个组的级别 66

**除 GnuCOBOL 外，在所有方言中，重命名多个项或一个组的级别 66 对 `MOVE`（也包括 `READ` 和 `RETURN` 的 `INTO`，以及 `WRITE`、`REWRITE` 和 `RELEASE` 的 `FROM`）来说是组：移动它的字节，不做转换。**（Micro Focus：HRLHLHPDF40L；Enterprise COBOL 6.4 Language Reference，PDF 第 257 页；X3.23-1985，FIPS 21-2 的 PDF 第 271 页。）`run`、编译后的程序和 Java 都是如此。

- 移到数或编辑项时，旧版把它的字符当作数，或以错误 163 停止。
- 数移到它时，旧版给出数字；现在给出字节，例如 `COMP-3` 的字节，或最后一位带符号的数字。从值为 -12345 的 `PIC S9(5)` 记录执行 `READ F INTO K`，旧版得到 `12345`，现在在 IBM 下得到 `1234u`。
- 向数字记录执行 `WRITE R FROM K`，而 `K` 为 `"12  "` 时，旧版停止；现在写出这四个字符。
- 重命名一个组的级别 66 具有该组的全部属性，不只是对 `MOVE`。[其他改变](#重命名一个组的级别-66-在哪些地方也按组处理)见下文。
- 只重命名一个基本项的级别 66 与该项相同，和以前一样。GnuCOBOL 没有变化：cobc 3.2 把级别 66 当作字母数字项（实测）。

需要数时，移动一个重定义同一存储的 `PIC X` 项。下面的程序显示 `[123  ]` 和 `[00123]`：

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 r.
   05 b pic x(2) value "12".
   05 c pic x value "3".
66 a renames b thru c.
01 x redefines r pic x(3).
01 n pic 9(5).
procedure division.
move a to n
display "[" n "]"
move x to n
display "[" n "]"
goback.
```

### 重命名一个组的级别 66 在哪些地方也按组处理

**只重命名组 `G` 的级别 66 `K`，在下列语句中与 `G` 相同；旧版把它当作基本项。** 重命名多个项的级别 66 以前就是这样。

| 语句 | 旧版 | 现在 | 怎么做 |
| --- | --- | --- | --- |
| IBM：`IF K = N`，`N` 是国家字符项 | 转换 `K` 的字符：`"ab  "` 等于 `N"ab"` | 比较字节：不相等 | 用重定义 `G` 的 `PIC X` 项比较 |
| Micro Focus：`IF K = D`，`D` 是 DBCS 类的项 | 拒绝 | 比较字节 | 无需处理 |
| 使用 `DBSPACE"MIXED"` 的 Micro Focus：`IF K = SPACES`，或 `K` 与另一长度的项比较 | 由 DBCS 空格决定结果时停止 | 按页面对数据项的说明比较 | 无需处理 |
| Micro Focus：`K` 与位数据项之间的 `MOVE` | 字符 `0` 和 `1` | 字节 | 移动重定义 `G` 的 `PIC X` 项 |
| Micro Focus：`INITIALIZE … REPLACING BOOLEAN BY K` | 字符 `0` 和 `1` | 拒绝（`UDT056`） | 写重定义 `G` 的 `PIC X` 项 |
| Micro Focus：`EXIT PROGRAM GIVING K`，或被调用程序中的 `GOBACK GIVING K`，不足 4 字节 | 运行到 `CALL` 为止，之后其 `RETURN-CODE` 未知 | 运行前拒绝：`K after GIVING has to have the 4 bytes of the system area` | 使用 `PIC S9(9) COMP-5` 的项 |
| Micro Focus：使用 `UCA041=unguaranteed` 的 `STOP RUN GIVING K` | 字符所表示的数：`"0012"` 得到 12 | 字节，按 `COMP-5`：48 | 使用 `PIC S9(9) COMP-5` 的项 |

### 缺少 renames-moves 的规则文件

**不继承任何方言的规则文件，如果程序在这样的级别 66 与字符和位数据项以外的项之间 `MOVE`，或把它传给 `CHAIN USING`，或者在[上面的语句](#重命名一个组的级别-66-在哪些地方也按组处理)中使用重命名一个组的级别 66，就需要 `renames-moves`。** 这样的程序在运行前被拒绝，以前能运行的也一样。其他程序没有这条规则也能运行。消息中有：

```
there is no rule for run.renames-moves
```

- **解决办法：** 加上这条规则，或继承一种方言。`"alphanumeric"` 用于 GnuCOBOL，`"group"` 用于其他所有方言：

```toml
[run]
renames-moves = "group"
```
