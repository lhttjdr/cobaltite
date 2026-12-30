# T1195: text for the guide, in the commits of the code

docs/using/directives.md, "Directives in the middle of a program". Line 56 of the table of messages goes; the messages are in design/mf-directives.md. The lists of forms follow design/mf-directives.md (75 directives: 35 first-line, 17 initial, 23 never) and the pages; a test compares them. Tests: rows MDR-615 to 620 and 625; `RETRYLOCK` is T1282 and stays as on main.

## en

**`REMAINDER` and `SWITCH-TYPE` count from their `$SET` on, as the others.** A program with one of them behind its first statement was refused; it runs now. It is still refused where statements before and behind a `SWITCH-TYPE` with another value use a switch: write the `$SET` before the first of them or behind the last. `RETRYLOCK` between two `READ` statements for one file stays refused, as on main.

**A directive which has to stand first is refused behind the first line of code, also where it changes nothing** (HRCDRHCDIR0X, HHBUCHCOMP08). These ran there without a word, and stop the program now:

- `NOACU`, `ACUUNDERSCORE`, `NOACUUNDERSCORE`, `NOCHECKREFMOD`, `COLLECTION`, `COLLECTION"…"`, `NOCOLLECTION`, `NOCOMMAND-LINE-LINKAGE`, `NOCOMS85`, `COPYSEARCH"MF"`, `COPYSEARCH"RM"`, `COPYSEARCH"RM-EXPANDED"`, `NODISPLAYAT`, `DPC-IN-DATA"XML"`, `EBC-COL-SEQ"1"`, `FASTINIT`, `GNTLITLINKSTD`, `NOGNTLITLINKSTD`, `NOHOSTRW`, `NOILCLR`, `NOILCUTPREFIX`, `NOILOPTIMIZEDATA`, `NOILSMARTLINKAGE`, `NOILSMARTRESTRICT`, `NOILSMARTSERIAL`, `NOINIT-BY-TYPE`, `INITPTR`, `JAVA-CALLABLE`, `NOJAVA-CALLABLE`, `NOJVMDECIMAL`, `NOMAINFRAME-FLOATING-POINT`, `NOMANAGED-FNC-PARAM-BY`, `NLS-CURRENCY-LENGTH"…"`, `NONUMPROC`, `NORMFILEERRORS`, `RTNCODE-TYPE"COMP"`, `NOSIGNDISCARD`, `SORTTYPE"DFSORT"`, `XMLPARSE"XMLSS"`
- From 11.0 on `NOJVMCLASSPATH`, `NOJVMTARGET`, `NOILSTRINGLOAD`, and from 12.0 on `NOSYNC`. `NOJVMTARGET` and `NOILSTRINGLOAD` before 11.0, and `NOSYNC` before 12.0, are taken as before: no page here says that they stand first. `NOJVMCLASSPATH` from 2.1 to 10.0 belongs to the never list below and is taken with `PRT003`.
- Up to 4.0: `NOCALLMCS`, `COMS85`
- Up to 2.3 Update 2: `NOFASTINIT`, `NOHOSTSIGNS`, `NOTRUNCALLNAME`
- Up to 2.2 Update 2: `COMP5-BYTE-ORDER"NATIVE"`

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

**A directive which its page does not allow in `$SET` is taken, and `check` and `lint` tell it** (`PRT003`): `COBIDY`, `CONFIRM`, `COPYLBR`, `DATE`, `ECHOALL`, `ERRLIST`, `FCD3`, `FLAGSINEDIT`, `IDYSRCPATH`, `NOILINCREMENTALBUILD`, `INT`, `NOLNKALIGN`, `PREPLIST`, `PROFILE`, `REFNO`, `TIME`, `VERBOSE`, `NOWB`, `NOWB2`, `NOWB3`, `NODOTNET`, `NOILGEN`, `NOJVMGEN`. So are `NOJVMCLASSPATH` up to 10.0 (`JVMCLASSPATH` is first-line from 11.0), and the forms `LIST"filename"`, `LIST()`, `PRINT"filename"` and `PRINT()`; `LIST`, `NOLIST`, `PRINT` and `NOPRINT` without a destination may stand anywhere. None changes what the program does here. The status of `lint` is 1 for it: take the line out, give the directive with `--directives`, or turn the rule off.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       PROCEDURE DIVISION.
           DISPLAY "done".
      $SET TIME
           STOP RUN.
```

```
cobaltite lint TOTALS.cbl
```

```
the directive TIME in the source is taken here, but its page does not let it be in $SET (HRCDRHCDIR70): leave it out, or give it with --directives
```

**Server Express (`MF:SX-2.0` to `MF:SX-5.0`): `REMAINDER` has to stand first** (cyadir), and is refused behind the first line of code. What a `DIVIDE` gives does not change: `REMAINDER"1"` stays the default.

## zh

**`REMAINDER` 和 `SWITCH-TYPE` 与其他指令一样，从其 `$SET` 处起生效。** 以前程序把它们写在第一条语句之后会被拒绝，现在可以运行。只有一种情况仍然拒绝：`SWITCH-TYPE` 改成另一个值，而它前后都有语句使用开关。请把 `$SET` 放到第一条这种语句之前，或最后一条之后。`RETRYLOCK` 在同一个文件的两条 `READ` 语句之间仍和在 main 上一样被拒绝。

**必须写在最前面的指令，放在第一行代码之后会被拒绝，即使它不改变任何结果**（HRCDRHCDIR0X、HHBUCHCOMP08）。下列写法以前在那里无提示地通过，现在会使程序停止：

- `NOACU`、`ACUUNDERSCORE`、`NOACUUNDERSCORE`、`NOCHECKREFMOD`、`COLLECTION`、`COLLECTION"…"`、`NOCOLLECTION`、`NOCOMMAND-LINE-LINKAGE`、`NOCOMS85`、`COPYSEARCH"MF"`、`COPYSEARCH"RM"`、`COPYSEARCH"RM-EXPANDED"`、`NODISPLAYAT`、`DPC-IN-DATA"XML"`、`EBC-COL-SEQ"1"`、`FASTINIT`、`GNTLITLINKSTD`、`NOGNTLITLINKSTD`、`NOHOSTRW`、`NOILCLR`、`NOILCUTPREFIX`、`NOILOPTIMIZEDATA`、`NOILSMARTLINKAGE`、`NOILSMARTRESTRICT`、`NOILSMARTSERIAL`、`NOINIT-BY-TYPE`、`INITPTR`、`JAVA-CALLABLE`、`NOJAVA-CALLABLE`、`NOJVMDECIMAL`、`NOMAINFRAME-FLOATING-POINT`、`NOMANAGED-FNC-PARAM-BY`、`NLS-CURRENCY-LENGTH"…"`、`NONUMPROC`、`NORMFILEERRORS`、`RTNCODE-TYPE"COMP"`、`NOSIGNDISCARD`、`SORTTYPE"DFSORT"`、`XMLPARSE"XMLSS"`
- 从 11.0 起有 `NOJVMCLASSPATH`、`NOJVMTARGET`、`NOILSTRINGLOAD`，从 12.0 起有 `NOSYNC`。`NOJVMTARGET` 和 `NOILSTRINGLOAD` 在 11.0 之前、`NOSYNC` 在 12.0 之前照旧接受：现有手册没有说它们必须写在最前面。`NOJVMCLASSPATH` 在 2.1 至 10.0 属于下面的 never 列表，会给出 `PRT003`。
- 至 4.0：`NOCALLMCS`、`COMS85`
- 至 2.3 Update 2：`NOFASTINIT`、`NOHOSTSIGNS`、`NOTRUNCALLNAME`
- 至 2.2 Update 2：`COMP5-BYTE-ORDER"NATIVE"`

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

**手册不允许写在 `$SET` 里的指令会被接受，由 `check` 和 `lint` 提示**（`PRT003`）：`COBIDY`、`CONFIRM`、`COPYLBR`、`DATE`、`ECHOALL`、`ERRLIST`、`FCD3`、`FLAGSINEDIT`、`IDYSRCPATH`、`NOILINCREMENTALBUILD`、`INT`、`NOLNKALIGN`、`PREPLIST`、`PROFILE`、`REFNO`、`TIME`、`VERBOSE`、`NOWB`、`NOWB2`、`NOWB3`、`NODOTNET`、`NOILGEN`、`NOJVMGEN`。另外还有 10.0 及更早版本的 `NOJVMCLASSPATH`（`JVMCLASSPATH` 从 11.0 起属于 first-line），以及写法 `LIST"filename"`、`LIST()`、`PRINT"filename"` 和 `PRINT()`；不带目标名的 `LIST`、`NOLIST`、`PRINT` 和 `NOPRINT` 可以出现在任何位置。它们在这里都不改变程序的行为。`lint` 因此返回状态 1：删除该行，改用 `--directives` 给出，或关闭该规则。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       PROCEDURE DIVISION.
           DISPLAY "done".
      $SET TIME
           STOP RUN.
```

```
cobaltite lint TOTALS.cbl
```

```
the directive TIME in the source is taken here, but its page does not let it be in $SET (HRCDRHCDIR70): leave it out, or give it with --directives
```

**Server Express（`MF:SX-2.0` 至 `MF:SX-5.0`）：`REMAINDER` 必须写在最前面**（cyadir），放在第一行代码之后会被拒绝。`DIVIDE` 的结果不变：默认值仍是 `REMAINDER"1"`。

## ja

**`REMAINDER` と `SWITCH-TYPE` は、ほかの指令と同じく、その `$SET` から後ろに効きます。** 最初の文より後ろにあるプログラムは拒否されていましたが、今は動きます。別の値の `SWITCH-TYPE` の前と後ろの両方にスイッチを使う文がある場合だけは、今も拒否します。そのような最初の文より前か、最後の文より後ろに `$SET` を置いてください。`RETRYLOCK` は 1 つのファイルの 2 つの `READ` 文の間では main と同じく拒否されたままです。

**先頭に書くべき指令は、何も変えないものでも、最初のコード行より後ろでは拒否します**（HRCDRHCDIR0X、HHBUCHCOMP08）。次の書き方は、これまでそこで何も言われずに通っていましたが、今はプログラムが止まります：

- `NOACU`、`ACUUNDERSCORE`、`NOACUUNDERSCORE`、`NOCHECKREFMOD`、`COLLECTION`、`COLLECTION"…"`、`NOCOLLECTION`、`NOCOMMAND-LINE-LINKAGE`、`NOCOMS85`、`COPYSEARCH"MF"`、`COPYSEARCH"RM"`、`COPYSEARCH"RM-EXPANDED"`、`NODISPLAYAT`、`DPC-IN-DATA"XML"`、`EBC-COL-SEQ"1"`、`FASTINIT`、`GNTLITLINKSTD`、`NOGNTLITLINKSTD`、`NOHOSTRW`、`NOILCLR`、`NOILCUTPREFIX`、`NOILOPTIMIZEDATA`、`NOILSMARTLINKAGE`、`NOILSMARTRESTRICT`、`NOILSMARTSERIAL`、`NOINIT-BY-TYPE`、`INITPTR`、`JAVA-CALLABLE`、`NOJAVA-CALLABLE`、`NOJVMDECIMAL`、`NOMAINFRAME-FLOATING-POINT`、`NOMANAGED-FNC-PARAM-BY`、`NLS-CURRENCY-LENGTH"…"`、`NONUMPROC`、`NORMFILEERRORS`、`RTNCODE-TYPE"COMP"`、`NOSIGNDISCARD`、`SORTTYPE"DFSORT"`、`XMLPARSE"XMLSS"`
- 11.0 から `NOJVMCLASSPATH`、`NOJVMTARGET`、`NOILSTRINGLOAD`、12.0 から `NOSYNC`。`NOJVMTARGET` と `NOILSTRINGLOAD` の 11.0 より前、`NOSYNC` の 12.0 より前は、これまでどおり受け付けます。先頭に書くべきだと述べたページが手元にないためです。`NOJVMCLASSPATH` の 2.1 から 10.0 は下の never のリストにあり、`PRT003` が出ます。
- 4.0 まで：`NOCALLMCS`、`COMS85`
- 2.3 Update 2 まで：`NOFASTINIT`、`NOHOSTSIGNS`、`NOTRUNCALLNAME`
- 2.2 Update 2 まで：`COMP5-BYTE-ORDER"NATIVE"`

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

**`$SET` に書けないとページにある指令は受け付け、`check` と `lint` が知らせます**（`PRT003`）：`COBIDY`、`CONFIRM`、`COPYLBR`、`DATE`、`ECHOALL`、`ERRLIST`、`FCD3`、`FLAGSINEDIT`、`IDYSRCPATH`、`NOILINCREMENTALBUILD`、`INT`、`NOLNKALIGN`、`PREPLIST`、`PROFILE`、`REFNO`、`TIME`、`VERBOSE`、`NOWB`、`NOWB2`、`NOWB3`、`NODOTNET`、`NOILGEN`、`NOJVMGEN`。さらに 10.0 までの `NOJVMCLASSPATH`（`JVMCLASSPATH` は 11.0 から first-line）、および `LIST"filename"`、`LIST()`、`PRINT"filename"`、`PRINT()` の形です。宛先のない `LIST`、`NOLIST`、`PRINT`、`NOPRINT` はどこにでも書けます。ここではどれもプログラムの動作を変えません。`lint` の状態は 1 になります。その行を削除するか、`--directives` で指定するか、規則を無効にしてください。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       PROCEDURE DIVISION.
           DISPLAY "done".
      $SET TIME
           STOP RUN.
```

```
cobaltite lint TOTALS.cbl
```

```
the directive TIME in the source is taken here, but its page does not let it be in $SET (HRCDRHCDIR70): leave it out, or give it with --directives
```

**Server Express（`MF:SX-2.0` ～ `MF:SX-5.0`）：`REMAINDER` は先頭に書く必要があり**（cyadir）、最初のコード行より後ろでは拒否します。`DIVIDE` の結果は変わりません。既定は `REMAINDER"1"` のままです。

## Others

Line 720 of directives.md, option-effects.md 865 and 866, compatibility/README.md (the three directives from "not within a program" to supported; the place of REMAINDER in Server Express; the directive place sentence without "every version"), in en, zh and ja; the header of directives/MF.toml (`never`, `set-why`). docs/evidence/micro-focus.md has its part already.
