# 把字符 MOVE 到数字（GnuCOBOL）

使用方言 `GC` 时，把字符 `MOVE` 到数字所得的数与 cobc 3.2 相同。旧版 Cobaltite 把每个字符都当作一位数字，所以传送带空格、符号或小数点的文本的程序，结果会改变。

相关：[数字](numbers.md) · [规则](../execution/semantic-rules.md) · [全部文档](../README.md)

```cobol
       identification division.
       program-id. amounts.
       data division.
       working-storage section.
       01 typed         pic x(6).
       01 pieces        pic 9(6).
       01 amount        pic s9(4)v99.
       procedure division.
       main-paragraph.
           move "12" to typed.
           move typed to pieces.
           display "pieces: " pieces.
           move " -1.5" to typed.
           move typed to amount.
           display "amount: " amount.
           stop run.
```

它显示 `pieces: 000012` 和 `amount: -0001.50`。旧版显示 `pieces: 120000`，金额也是另一个数。

## 哪些程序受影响

- 使用 `--dialect GC`，并把字母数字项、它的一部分或函数的结果传送到数字项或数字编辑项，或用 `UNSTRING` 放入数字项的程序。
- `READ INTO` 和 `RETURN INTO`，它们传送[记录的字符](read-into.md#gnucobol)。
- `RETURN-CODE` 和 `SORT-RETURN` 有[自己的规则](#return-code-和-sort-return)。
- 不受影响：只有数字的文本、浮点接收项（`COMP-1`、`COMP-2`）以及其他方言。

## 什么算作数

- 数字，前面可以有一个 `+` 或 `-`，并可以有一个小数点。
- 空格、制表符、行结束符和逗号可以在任何位置，它们不起作用。使用 `DECIMAL-POINT IS COMMA` 时，逗号是小数点，句点不起作用。一次运行中只有一部分程序有这个子句时，以 `MOVE` 所在的程序为准。
- 其他文本在 `COMP`、`COMP-3` 和 `COMP-5` 项、带小数的项以及数字编辑项中得到零。

## 程序何时停止

文本不是数（例如 `12-`），而接收项是 `USAGE DISPLAY` 的整数时：

```text
not supported: a MOVE of characters which are no number to an integer of USAGE DISPLAY
```

cobc 按其他字符的位置在那里留下一部分数字或零，所以程序停止，而不是猜测。请用 `NUMVAL` 取得这个数，它也认识数字后面的符号：

```cobol
       identification division.
       program-id. credit.
       data division.
       working-storage section.
       01 typed         pic x(6) value "12-".
       01 pieces        pic s9(6).
       procedure division.
       main-paragraph.
           compute pieces = function numval(typed).
           display "pieces: " pieces.
           stop run.
```

它显示 `pieces: -000012`。

以下情况也会被拒绝，什么都不会执行：

- `MOVE "-5" TO N`：带引号、不全是数字的字面量，传送到 `USAGE DISPLAY` 的整数或 `COMP-3` 项。什么都不会执行。请写不带引号的数：`MOVE -5 TO N`。
- **参数是带符号的数或带符号的数字编辑项的字符函数的结果，** 例如 `N PIC S9(3)` 时的 `MOVE FUNCTION UPPER-CASE(N) TO M`，传送到数字项或数字编辑项。cobc 对某些函数和接收项保留符号，对另一些则丢掉符号。请直接传送这个数：`MOVE N TO M`。PICTURE 中有货币符号、`*`、`/`、`V` 或 `P` 的编辑项也会被拒绝；只有数字、空格、逗号和小数点的编辑项可以运行。

## RETURN-CODE 和 SORT-RETURN

**不超过 9 个字符的字母数字项在那里得到另一个数。** cobc 把每个字符当作一位数字，空格也算，按 0 计。

```cobol
       identification division.
       program-id. codes.
       data division.
       working-storage section.
       01 typed         pic x(5) value "12".
       01 pieces        pic 9(5).
       procedure division.
       main-paragraph.
           move typed to return-code.
           display "at once: " return-code.
           move typed to pieces.
           move pieces to return-code.
           display "by a number: " return-code.
           move 0 to return-code.
           stop run.
```

它显示 `at once: +000012000` 和 `by a number: +000000012`。

- **处理方法：** 像上面的程序那样，先把字符传送到数字项，再把数字项传送到 `RETURN-CODE`。
- 10 个字符或更长的项，以及 `TRIM` 等函数的结果，得到的数与其他接收项相同。
- **会被拒绝：** 不超过 9 个字符的项的一部分，例如 `MOVE typed(1:2) TO RETURN-CODE`，因为 cobc 会取这一部分以外的字符；以及带引号、不全是数字的字面量。
