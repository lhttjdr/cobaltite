# 屏幕上的 `ACCEPT`：时限，以及按键把光标移到哪里

Micro Focus 程序的屏幕 `ACCEPT` 因超时（`TIME-OUT AFTER`）而结束，或在这样的 `ACCEPT` 处停止时，需要知道的内容；以及每个键的作用：[按键把光标移到哪里](#按键把光标移到哪里)。

相关：[Micro Focus 的屏幕](../dialects/compatibility/screens.md#micro-focus-的屏幕) · [输入描述中的按键](input/README.md#按键) · [全部文档](../README.md)

**`TIME-OUT AFTER n` 在 `ACCEPT` 开始 n 秒后结束它，即使已经输入了内容，并执行 `ON EXCEPTION`。** 数据项得到到那时为止输入的内容；不检查 `FULL` 和 `REQUIRED`。负数表示没有时限。为 0 时 `ACCEPT` 立即结束，除非之前已经按了键（HRLHLHPDF801）。`run` 和编译后的程序都这样做；Java 没有屏幕，所以拒绝。

## 十分之一秒，以及每输入一个字符重新计时

- 不读取 Adis 的配置文件 ADISCTRL 中的选项 32（单位）和 33（重新计时）。如果您的 ADISCTRL 设置了其中之一，请像下面那样在程序中用 `X"AF"` 设置。否则不会有任何提示：时间以秒为单位，并且不重新计时。
- 功能为 1、带 `"6"` 和编号 14 或 15 的 `X"AF"` 为其后的整个运行设置它们：1 表示十分之一秒或重新计时，0 恢复默认（Server Express 4.0 SP2 的 uiadis）。

```cobol
       identification division.
       program-id. waits.
       data division.
       working-storage section.
       01 name          pic x(10).
       01 af-function   pic 99 comp-x value 1.
       01 af-block.
          03 af-setting pic 99 comp-x value 1.
          03 filler     pic x value "6".
          03 af-number  pic 99 comp-x.
          03 filler     pic 99 comp-x value 1.
       procedure division.
      *    14: tenths of a second. 15: a new start at each character.
           move 14 to af-number
           call x"af" using af-function af-block
           move 15 to af-number
           call x"af" using af-function af-block
           accept name at 0101 with time-out after 20
               on exception
                   display "time-out: " at 0301 name
               not on exception
                   display "name: " at 0301 name
           end-accept
           stop run.
```

输入 `a` 和 `b` 之后两秒内没有输入时，第 3 行显示 `time-out: ab`。

## 输入描述中有 `keys` 时

```toml
format = 1
keys = ["ab"]
```

- 描述中的按键不占时间。`ACCEPT` 的值用完而其中没有键结束该 `ACCEPT` 时，接下来就是超时，不会等待：示例显示 `time-out: ab`。要在时限内结束，请写 `{Enter}`。
- 空文本 `""` 表示立即超时。每个 `ACCEPT` 仍然需要一个值：`keys = []` 时运行以错误结束。
- 负数时，或者为 0 且至少有一个键时，没有超时，所以不能结束 `ACCEPT` 的值是错误。
- `now` 保持不变：超时不会让程序查询到的时间前进。

## 运行停止或程序被拒绝时

没有页面说明以下情形的结果，所以 `--unspecified` 的任何级别都不接受。

| 代码 | 情形 | 怎么办 |
| --- | --- | --- |
| `USC048` | 一个 `ACCEPT` 中有两个 `TIME-OUT`，或同时有 `BEFORE TIME`；在运行任何内容之前拒绝 | 只保留一个 |
| `USC049` | 有 `CRT STATUS` 的程序中发生超时：`not supported: CRT STATUS after the ACCEPT ended by TIME-OUT, …` | 去掉 `CRT STATUS`，改用 `ON EXCEPTION`；只要有键在时限内结束 `ACCEPT`，程序就能运行 |
| `USC050` | 每输入一个字符重新计时时，按了不输入字符的键，例如 Tab、Left 或 Backspace，或者按了响铃拒绝的键：`not supported: Tab in an ACCEPT with TIME-OUT whose time starts again by X"AF", …` | 在该 `ACCEPT` 之前把编号 15 设为 0 |

`--strict` 会报告没有 `AFTER` 的 `TIME-OUT`。`run` 接受它。

## `BEFORE TIME 0`

窗口语法（`PREPROCESS"window1"`）的 `BEFORE TIME` 为 0 时，现在会读取在 `ACCEPT` 之前按下的键；旧版 Cobaltite 不看它就结束 `ACCEPT`。如果程序不应读取先前的按键，目前还没有相应的设置。

## 按键把光标移到哪里

**Tab、Backtab、方向键、Home、End 和 Undo 按 Adis 的按键功能执行（Enterprise Developer 7.0 的 BKCICIADISS043）。早期的 Cobaltite 中有些键会移到别处，所以按这些键之后输入的内容会落到不同的位置。** 这适用于 Micro Focus，在终端上和用输入描述中的 `keys` 时都是如此，`run` 和编译后的程序相同。GnuCOBOL 有自己的按键。

在 UNIX 终端上，Insert 键在 Micro Focus 的 `ACCEPT` 中不起作用。请按 Ctrl+T 在覆盖和插入之间切换。在 Windows 上是 Insert 键。描述中的 `{Insert}` 在每个系统上都切换模式。

| 键 | 光标移到哪里 |
| --- | --- |
| Tab | 下一个字段的开头；在最后一个字段中移到其最后一个字符，并响铃 |
| Backtab | 字段的开头；已在开头时，移到前一个字段的开头 |
| Home | 立即移到第一个字段的开头 |
| End | 依次为行的最后一个字符、字段的最后一个字符、最后一个字段的开头 |
| Up、Down | 上方或下方最近的、同一列位于字段中的行，也包括多行字段中的行 |
| Left、Right | 越过小数点和插入的字符；输入最后一个位置之后，Left 移到倒数第二个字符 |
| Clear to end、Clear field（Ctrl+Z、Ctrl+X） | 在多行字段中只清除光标所在的行，不清除其后的行；输入最后一个位置之后，Clear to end 清除最后一个字符 |
| 被拒绝的 Enter | 带 `FULL` 时，光标在文本中停留不动，在编辑数中移到小数点；带 `REQUIRED` 时移到开头 |
| Undo | 字段或其中的一行恢复为光标进入时的内容，而不是最初的内容 |

带有 `PROMPT` 时（屏幕节的每一项都有），对按键来说文本在已输入内容的末尾结束：在那里按 Right 会移到下一个字段（HRLHLHPDF50N）。

### 例子

`G` 是包含 `A` 和 `B` 的组，两者都是 `X(5)`，位于第 1 行和第 2 行的开头。

| 字段 | 按键 | 以前 | 现在 |
| --- | --- | --- | --- |
| `G` | `abc{Down}xy{Enter}` | A `abc`、B `xy` | A `abc`、B `   xy` |
| `G` | `abc{Tab}de{BackTab}Z{Enter}` | A `Zbc`、B `de` | A `abc`、B `Ze` |
| `X(5)` | `abc{BackTab}Z{Enter}` | `abcZ` | `Zbc` |
| `X(5)` | `abc{Tab}Z{Enter}` | `abcZ` | `abc Z` |
| `G` | `abc{Tab}de{Home}Z{Enter}` | A `abc`、B `Ze` | A `Zbc`、B `de` |
| `G` | `ab{End}{End}Z{Enter}` | A `ab  Z`、B 空格 | A `ab`、B `Z` |
| `G` | `abc{Tab}{BackTab}Z{Undo}{Enter}` | A 空格、B 空格 | A `abc`、B 空格 |
| 屏幕节中的 `G` | `ab{Right}c{Enter}` | A `ab c`、B 空格 | A `ab`、B `c` |
| 屏幕节中的 `G` | `ab{End}Z{Enter}` | A `ab  Z`、B 空格 | A `abZ`、B 空格，并给出警告 `USC053` |
| 屏幕节中的 `G` | `abc{Left}{Right}d{Enter}` | A `abcd`、B 空格 | A `abcd`、B 空格，并给出警告 `USC053` |
| 内容为 `vwxyz` 的 `X(5)` | `abc{Undo}Z{Enter}` | `Zwxyz` | `Zwxyz`，并给出警告 `USC054` |
| `ZZ9` | `123{Left}9{Enter}` | `129` | `193` |
| `X(5)` | `abcde{Left}Z{Enter}` | `abcdZ` | `abcZe` |
| 带 `FULL` 的 `ZZ9.99` | `1{Enter}23{Enter}` | 不被接受：Enter 把光标移到了第一位数字 | `123.00` |
| 带 `FULL` 的 `X(5)` | `ab{Enter}cde{Enter}` | 不被接受：Enter 把光标移到了开头 | `abcde` |
| `X(5)` | `abcde{ClearToEnd}{Enter}` | `abcde` | `abcd` |
| `9(5)` | `12345{ClearToEnd}{Enter}` | `12345` | `12340` |

怎么办：检查描述中含有这些键的 `keys`，需要原来的结果时加以修改，例如从字段中间移到前一个字段时写 `{BackTab}{BackTab}`。

在数中输入小数点之前的数字之后，`CURSOR` 得到小数点所在的列，而不是其后一列。如果 `ACCEPT` 之前 `CURSOR` 指向数的小数点，并且小数点之前显示有数字（例如值为 12.34 的 `ZZ9.99`），输入的内容落在小数点之后（BKCICIADISS018）。早期的 Cobaltite 把它放在小数点之前。

在终端上，Ctrl+Home 和 Ctrl+End 不再等同于 Home 和 End。在 Micro Focus 中它们不起作用。在 GnuCOBOL 中，它们和 Ctrl+T 会响铃，并使 `TIMEOUT` 重新计时，与 cobc 3.2 相同。

### 警告 `USC053` 和 `USC054`

没有页面说明在带 `PROMPT` 且部分填写的字段中，光标是在最后一个字符上还是在其后（`USC053`），也没有页面说明 Undo 之后光标在哪里（`USC054`）。Cobaltite 把光标放在文本之后，以便继续输入；Undo 之后放在它进入字段的位置。如果从这样的位置按了键，运行会在结束时提示一次。End 会到达这样的位置；Left、Right、Tab、Up 和 Down 停在文本之后，或越过字段中的空行时，也是如此：

```cobol
       identification division.
       program-id. edits.
       data division.
       working-storage section.
       01 g.
          03 a      pic x(5).
          03 filler pic x(75).
          03 b      pic x(5).
       procedure division.
           accept g at 0101 with prompt
           display a at 1201
           display b at 1301
           stop run.
```

```toml
format = 1
keys = ["ab{End}c{Down}x{Enter}"]
```

```text
warning: USC053 unspecified.screens.end-with-prompt, unknown: the last place to which a key moves the cursor in a field with PROMPT which is partly filled: its last character, or behind it: behind-last is used, which no manual guarantees (the first prompt character marks the end of the field, and typing puts the cursor there) (reached 1 times)
```

`a` 为 `abc`，`b` 为 `x`。如果希望运行在这样的键处停止，请指定 `--unspecified USC053=refuse`，或在 `cobaltite.toml` 中写：

```toml
[unspecified]
rules = { USC053 = "refuse", USC054 = "refuse" }
```

```text
not supported: a key from the end of a partly filled field with PROMPT, as the pages (HRLHLHPDF50N and BKCICIADISS043 of Enterprise Developer 7.0) do not tell whether the cursor is on its last character or behind it
```

如果不想依赖这个位置，请先按 Home。

### 还没有的键

这些键会被忽略，不响铃。

| 功能 | Windows | UNIX |
| --- | --- | --- |
| Terminate program | Ctrl+K | Ctrl+K |
| Change case | Ctrl+F | Ctrl+F |
| Retype character | Ctrl+Y | Ctrl+R |
| Insert character | Ctrl+O | Insert、Ctrl+V |
| Restore character | Ctrl+R | Ctrl+U |
| Clear to end of screen、Clear screen | Ctrl+End、Ctrl+Home | Ctrl+D、Ctrl+E |
| Start of field | 无 | Ctrl+W |
| 用其他键的 Backtab 和 End | 无 | Ctrl+L、Ctrl+O |
