# T1195: text for the guide, in the commits of the code

docs/using/directives.md, "Directives in the middle of a program". Line 56 of the table of messages goes; the messages are in design/mf-directives.md. The two lists are made from selfcheck/T1195-logs/design-late-forms.log, which has every form that runs late today; a test compares them.

## en

**`REMAINDER`, `RETRYLOCK` and `SWITCH-TYPE` count from their `$SET` on, as the others.** A program with one of them behind its first statement was refused; it runs now. It is still refused where statements before and behind a `SWITCH-TYPE` with another value use a switch: write the `$SET` before the first of them or behind the last.

**A directive which has to stand first is refused behind the first line of code, also where it changes nothing** (HRCDRHCDIR0X, HHBUCHCOMP08). These ran there without a word, and stop the program now:

- `NOACU`, `ACUUNDERSCORE`, `NOACUUNDERSCORE`, `NOCHECKREFMOD`, `COLLECTION`, `COLLECTION"…"`, `NOCOLLECTION`, `NOCOMMAND-LINE-LINKAGE`, `NOCOMS85`, `COPYSEARCH"MF"`, `COPYSEARCH"RM"`, `COPYSEARCH"RM-EXPANDED"`, `NODISPLAYAT`, `DPC-IN-DATA"XML"`, `EBC-COL-SEQ"1"`, `FASTINIT`, `GNTLITLINKSTD`, `NOGNTLITLINKSTD`, `NOHOSTRW`, `NOILCUTPREFIX`, `NOILOPTIMIZEDATA`, `NOILSMARTLINKAGE`, `NOILSMARTRESTRICT`, `NOILSMARTSERIAL`, `NOINIT-BY-TYPE`, `INITPTR`, `JAVA-CALLABLE`, `NOJAVA-CALLABLE`, `NOJVMDECIMAL`, `NOMAINFRAME-FLOATING-POINT`, `NOMANAGED-FNC-PARAM-BY`, `NONUMPROC`, `NORMFILEERRORS`, `RTNCODE-TYPE"COMP"`, `NOSIGNDISCARD`, `SORTTYPE"DFSORT"`, `XMLPARSE"XMLSS"`
- `NOJVMTARGET` and `NOILSTRINGLOAD` from 11.0 on, and `NOSYNC` from 12.0 on. Before that no page here says that they stand first, and they are taken as before.
- In releases up to 2.3, these too: `NOCALLMCS`, `COMP5-BYTE-ORDER"NATIVE"`, `COMS85`, `NOFASTINIT`, `NOHOSTSIGNS`, `NOTRUNCALLNAME`

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. A.
       PROCEDURE DIVISION.
           DISPLAY "A".
      $SET NOCOMS85
           STOP RUN.
```

```
not supported: the option NOCOMS85, which is not before the first line of COBOL code (HRCDRHCDIR22: "$SET: 初期", Initial, HRCDRHCDIR0X)
```

What to do: put the line before `IDENTIFICATION DIVISION`, or take it out. Other forms of these directives were refused there before.

**A directive which its page does not allow in `$SET` is taken, and `check` and `lint` tell it** (`PRT003`): `COBIDY`, `CONFIRM`, `COPYLBR`, `DATE`, `ECHOALL`, `ERRLIST`, `FCD3`, `FLAGSINEDIT`, `IDYSRCPATH`, `INT`, `NOLNKALIGN`, `PREPLIST`, `PROFILE`, `REFNO`, `TIME`, `VERBOSE`, `NOWB`, `NOWB2`, `NOWB3`. None changes what the program does here. The status of `lint` is 1 for it: take the line out, give the directive with `--directives`, or turn the rule off.

**Server Express (`MF:SX-2.0` to `MF:SX-5.0`): `REMAINDER` has to stand first** (cyadir), and is refused behind the first line of code. What a `DIVIDE` gives does not change: `REMAINDER"1"` stays the default.

## zh

**`REMAINDER`、`RETRYLOCK` 和 `SWITCH-TYPE` 与其他指令一样，从其 `$SET` 处起生效。** 以前程序把它们写在第一条语句之后会被拒绝，现在可以运行。只有一种情况仍然拒绝：`SWITCH-TYPE` 改成另一个值，而它前后都有语句使用开关。请把 `$SET` 放到第一条这种语句之前，或最后一条之后。

**必须写在最前面的指令，放在第一行代码之后会被拒绝，即使它不改变任何结果**（HRCDRHCDIR0X、HHBUCHCOMP08）。下列写法以前在那里无提示地通过，现在会使程序停止：

- `NOACU`、`ACUUNDERSCORE`、`NOACUUNDERSCORE`、`NOCHECKREFMOD`、`COLLECTION`、`COLLECTION"…"`、`NOCOLLECTION`、`NOCOMMAND-LINE-LINKAGE`、`NOCOMS85`、`COPYSEARCH"MF"`、`COPYSEARCH"RM"`、`COPYSEARCH"RM-EXPANDED"`、`NODISPLAYAT`、`DPC-IN-DATA"XML"`、`EBC-COL-SEQ"1"`、`FASTINIT`、`GNTLITLINKSTD`、`NOGNTLITLINKSTD`、`NOHOSTRW`、`NOILCUTPREFIX`、`NOILOPTIMIZEDATA`、`NOILSMARTLINKAGE`、`NOILSMARTRESTRICT`、`NOILSMARTSERIAL`、`NOINIT-BY-TYPE`、`INITPTR`、`JAVA-CALLABLE`、`NOJAVA-CALLABLE`、`NOJVMDECIMAL`、`NOMAINFRAME-FLOATING-POINT`、`NOMANAGED-FNC-PARAM-BY`、`NONUMPROC`、`NORMFILEERRORS`、`RTNCODE-TYPE"COMP"`、`NOSIGNDISCARD`、`SORTTYPE"DFSORT"`、`XMLPARSE"XMLSS"`
- `NOJVMTARGET` 和 `NOILSTRINGLOAD`（从 11.0 起），`NOSYNC`（从 12.0 起）。在更早的版本中，现有手册没有说它们必须在最前面，所以照旧接受。
- 在 2.3 及更早的版本中还有：`NOCALLMCS`、`COMP5-BYTE-ORDER"NATIVE"`、`COMS85`、`NOFASTINIT`、`NOHOSTSIGNS`、`NOTRUNCALLNAME`

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. A.
       PROCEDURE DIVISION.
           DISPLAY "A".
      $SET NOCOMS85
           STOP RUN.
```

```
not supported: the option NOCOMS85, which is not before the first line of COBOL code (HRCDRHCDIR22: "$SET: 初期", Initial, HRCDRHCDIR0X)
```

处理办法：把该行移到 `IDENTIFICATION DIVISION` 之前，或删除。这些指令的其他写法以前在那里就会被拒绝。

**手册不允许写在 `$SET` 里的指令会被接受，由 `check` 和 `lint` 提示**（`PRT003`）：`COBIDY`、`CONFIRM`、`COPYLBR`、`DATE`、`ECHOALL`、`ERRLIST`、`FCD3`、`FLAGSINEDIT`、`IDYSRCPATH`、`INT`、`NOLNKALIGN`、`PREPLIST`、`PROFILE`、`REFNO`、`TIME`、`VERBOSE`、`NOWB`、`NOWB2`、`NOWB3`。它们在这里都不改变程序的行为。`lint` 因此返回状态 1：删除该行，改用 `--directives` 给出，或关闭该规则。

**Server Express（`MF:SX-2.0` 至 `MF:SX-5.0`）：`REMAINDER` 必须写在最前面**（cyadir），放在第一行代码之后会被拒绝。`DIVIDE` 的结果不变：默认值仍是 `REMAINDER"1"`。

## ja

**`REMAINDER`、`RETRYLOCK`、`SWITCH-TYPE` は、ほかの指令と同じく、その `$SET` から後ろに効きます。** 最初の文より後ろにあるプログラムは拒否されていましたが、今は動きます。別の値の `SWITCH-TYPE` の前と後ろの両方にスイッチを使う文がある場合だけは、今も拒否します。そのような最初の文より前か、最後の文より後ろに `$SET` を置いてください。

**先頭に書くべき指令は、何も変えないものでも、最初のコード行より後ろでは拒否します**（HRCDRHCDIR0X、HHBUCHCOMP08）。次の書き方は、これまでそこで何も言われずに通っていましたが、今はプログラムが止まります：

- `NOACU`、`ACUUNDERSCORE`、`NOACUUNDERSCORE`、`NOCHECKREFMOD`、`COLLECTION`、`COLLECTION"…"`、`NOCOLLECTION`、`NOCOMMAND-LINE-LINKAGE`、`NOCOMS85`、`COPYSEARCH"MF"`、`COPYSEARCH"RM"`、`COPYSEARCH"RM-EXPANDED"`、`NODISPLAYAT`、`DPC-IN-DATA"XML"`、`EBC-COL-SEQ"1"`、`FASTINIT`、`GNTLITLINKSTD`、`NOGNTLITLINKSTD`、`NOHOSTRW`、`NOILCUTPREFIX`、`NOILOPTIMIZEDATA`、`NOILSMARTLINKAGE`、`NOILSMARTRESTRICT`、`NOILSMARTSERIAL`、`NOINIT-BY-TYPE`、`INITPTR`、`JAVA-CALLABLE`、`NOJAVA-CALLABLE`、`NOJVMDECIMAL`、`NOMAINFRAME-FLOATING-POINT`、`NOMANAGED-FNC-PARAM-BY`、`NONUMPROC`、`NORMFILEERRORS`、`RTNCODE-TYPE"COMP"`、`NOSIGNDISCARD`、`SORTTYPE"DFSORT"`、`XMLPARSE"XMLSS"`
- `NOJVMTARGET` と `NOILSTRINGLOAD` は 11.0 から、`NOSYNC` は 12.0 から。それより前の版では、先頭に書くべきだと述べたページが手元にないため、これまでどおり受け付けます。
- 2.3 までの版では、さらに：`NOCALLMCS`、`COMP5-BYTE-ORDER"NATIVE"`、`COMS85`、`NOFASTINIT`、`NOHOSTSIGNS`、`NOTRUNCALLNAME`

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. A.
       PROCEDURE DIVISION.
           DISPLAY "A".
      $SET NOCOMS85
           STOP RUN.
```

```
not supported: the option NOCOMS85, which is not before the first line of COBOL code (HRCDRHCDIR22: "$SET: 初期", Initial, HRCDRHCDIR0X)
```

対処：その行を `IDENTIFICATION DIVISION` の前に移すか、削除してください。これらの指令のほかの書き方は、以前からそこでは拒否されていました。

**`$SET` に書けないとページにある指令は受け付け、`check` と `lint` が知らせます**（`PRT003`）：`COBIDY`、`CONFIRM`、`COPYLBR`、`DATE`、`ECHOALL`、`ERRLIST`、`FCD3`、`FLAGSINEDIT`、`IDYSRCPATH`、`INT`、`NOLNKALIGN`、`PREPLIST`、`PROFILE`、`REFNO`、`TIME`、`VERBOSE`、`NOWB`、`NOWB2`、`NOWB3`。ここではどれもプログラムの動作を変えません。`lint` の状態は 1 になります。その行を削除するか、`--directives` で指定するか、規則を無効にしてください。

**Server Express（`MF:SX-2.0` ～ `MF:SX-5.0`）：`REMAINDER` は先頭に書く必要があり**（cyadir）、最初のコード行より後ろでは拒否します。`DIVIDE` の結果は変わりません。既定は `REMAINDER"1"` のままです。

## Others

Line 720 of directives.md, option-effects.md 865 and 866, compatibility/README.md (the three directives from "not within a program" to supported; the place of REMAINDER in Server Express), in en, zh and ja; the header of directives/MF.toml (`never`, `set-why`). docs/evidence/micro-focus.md has its part already.
