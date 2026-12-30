# T1195: text for the guide, in the commits of the code

docs/using/directives.md, "Directives in the middle of a program". Line 56 of the table of messages goes; three new ones (texts in design/mf-directives.md).

en:

- **`REMAINDER`, `RETRYLOCK` and `SWITCH-TYPE` count from their `$SET` on, as the others.** A program with one of them behind its first statement was refused; it runs now. Only where statements before and behind a `SWITCH-TYPE` use a switch the program is still refused: write the `$SET` before the first of them or behind the last.
- **A directive which has to stand first is refused behind the first line of code, also where it changes nothing** (HRCDRHCDIR0X). *Who is affected:* a program with one of these behind its first line, which ran before without a word: `ACUUNDERSCORE`, `NOCHECKREFMOD`, `COLLECTION`, `NOCOMMAND-LINE-LINKAGE`, `NOCOMS85`, `COPYSEARCH`, `NODISPLAYAT`, `DPC-IN-DATA`, `EBC-COL-SEQ`, `FASTINIT`, `GNTLITLINKSTD`, `NOHOSTRW`, `NOINIT-BY-TYPE`, `INITPTR`, `JAVA-CALLABLE`, `NOMAINFRAME-FLOATING-POINT`, `NORM-FILE-ERRORS`, `RTNCODE-TYPE"COMP"`, `NOSIGNDISCARD`, `SORTTYPE`, `NOSYNC`, `XMLPARSE`. *What to do:* put the line before `IDENTIFICATION DIVISION`, or take it out.

      not supported: the option NOCOMS85, which is not before the first line of COBOL code (HRCDRHCDIR22: "$SET: 初期", Initial, HRCDRHCDIR0X)

- **A directive which its page does not allow in `$SET` is taken, and `check` and `lint` tell it** (`PRT003`): `COBIDY`, `CONFIRM`, `COPYLBR`, `DATE`, `ECHOALL`, `ERRLIST`, `FCD3`, `FLAGSINEDIT`, `IDYSRCPATH`, `INT`, `NOLNKALIGN`, `PREPLIST`, `PROFILE`, `REFNO`, `TIME`, `VERBOSE`, `NOWB`, `NOWB2`, `NOWB3`. None changes what the program does here. The status of `lint` is 1 for it: take the line out, give the directive with `--directives`, or turn the rule off.
- **Server Express (`MF:SX-2.0` to `MF:SX-5.0`): `REMAINDER"2"` is the default** (cyadir). A `DIVIDE` with `REMAINDER` whose quotient has no sign, and a negative number, gives another remainder than before: -7 by 2 gives -1, not -13. `$SET REMAINDER"1"` on the first line gives the old one.

zh:

- **`REMAINDER`、`RETRYLOCK` 和 `SWITCH-TYPE` 与其他指令一样，从其 `$SET` 处起生效。** 以前写在第一条语句之后会被拒绝，现在可以运行。只有 `SWITCH-TYPE` 前后都有语句使用开关时仍拒绝：把 `$SET` 放到第一条这种语句之前，或最后一条之后。
- **必须写在最前面的指令，放在第一行代码之后会被拒绝，即使它不改变任何结果**（HRCDRHCDIR0X）。*受影响的程序：* 在第一行代码之后写有上面列出的指令之一、以前无提示运行的程序。*处理：* 把该行移到 `IDENTIFICATION DIVISION` 之前，或删除。
- **手册不允许写在 `$SET` 里的指令会被接受，由 `check` 和 `lint` 提示**（`PRT003`）。它们在这里不改变程序的行为。`lint` 因此返回状态 1：删除该行，改用 `--directives` 给出，或关闭该规则。
- **Server Express（`MF:SX-2.0` 至 `MF:SX-5.0`）的默认值是 `REMAINDER"2"`**（cyadir）。商没有符号而有负数时，余数与以前不同：-7 除以 2 得 -1，而不是 -13。在第一行写 `$SET REMAINDER"1"` 可得到旧结果。

ja:

- **`REMAINDER`、`RETRYLOCK`、`SWITCH-TYPE` は、ほかの指令と同じく、その `$SET` から後ろに効く。** 最初の文より後ろにあると拒否されていたが、今は動く。`SWITCH-TYPE` の前と後ろの両方でスイッチを使う場合だけは拒否する。その最初の文より前か、最後の文より後ろに `$SET` を置く。
- **先頭に書くべき指令は、何も変えないものでも、最初のコード行より後ろでは拒否する**（HRCDRHCDIR0X）。*影響を受けるプログラム：* 上に挙げた指令が最初のコード行より後ろにあり、これまで何も言われずに動いていたもの。*対処：* その行を `IDENTIFICATION DIVISION` の前に移すか、削除する。
- **`$SET` に書けないとページにある指令は受け付け、`check` と `lint` が知らせる**（`PRT003`）。ここではどれもプログラムの動作を変えない。`lint` の状態は 1 になる。その行を削除するか、`--directives` で指定するか、規則を無効にする。
- **Server Express（`MF:SX-2.0` ～ `MF:SX-5.0`）の既定は `REMAINDER"2"`**（cyadir）。商に符号がなく負の数があるとき、剰余が以前と変わる。-7 を 2 で割ると -13 ではなく -1 になる。先頭行に `$SET REMAINDER"1"` と書けば以前の値になる。

The program of the example: `$SET NOCOMS85` behind a DISPLAY; a test runs it, and the same with the line at the top.

Others: line 720 of directives.md, option-effects.md 865 and 866, compatibility/README.md (version table: the three directives from "not within a program" to supported; REMAINDER by release), in en, zh and ja; the header of directives/MF.toml (`never`, `set-why`).
