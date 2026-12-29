# 有时限的 `ACCEPT`：`TIME-OUT AFTER`

Micro Focus 程序的屏幕 `ACCEPT` 因超时而结束，或在这样的 `ACCEPT` 处停止时，需要知道的内容。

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
