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
