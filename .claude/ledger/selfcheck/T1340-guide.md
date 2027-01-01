# T1340: words for the guide and the places in the code

## docs/using/other-results.md: a line in the table of the page, and a part of its own behind "Undefined bytes after SORT, ..."

Anchor `local-storage-without-a-value`. Line of the table, four columns (en; zh and ja alike from the first paragraph): `| Micro Focus: a program with a LOCAL-STORAGE SECTION which [uses an item before it has a value](#local-storage-without-a-value) | The program went on without a word | The same result, and a warning | Give the item a \`VALUE\`, or store into it before it is used |`

The VERSION 61 refusal of compiled programs gets a row of its own in the same table, for every dialect and also a program without the section: `| Compiled programs built by an earlier Cobaltite | Ran | Refused before anything runs: the program was compiled for version 60 of the runtime, which is 61 | Compile the program again |`

### en

**LOCAL-STORAGE without a value.** An item of the `LOCAL-STORAGE SECTION` without a `VALUE` is undefined each time the program is called, until a statement stores something there (HRLHLHCPRO01U052, HRLHLHPDF306). A program of Micro Focus which uses such bytes goes on, with the output and the exit status it had, and `run` and a compiled program tell it at the end of the messages.

Who is affected: each program of Micro Focus with this section, compiled or with `run`, which uses an item, or a group with one byte, which has no value yet. For example a counter which is only added to, a switch which is tested before it is set, or a print line with a `FILLER`. Java does not tell it yet. Functions of the user and methods are not looked at.

This program shows `[     TOTAL]` and `+08225`, with `cobaltite run --dialect MF TOTALS.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       DATA DIVISION.
       LOCAL-STORAGE SECTION.
       01 LINE-OUT.
          05 FILLER PIC X(5).
          05 TEXT-OUT PIC X(5).
       01 COUNTER PIC S9(4) COMP-5.
       PROCEDURE DIVISION.
           MOVE "TOTAL" TO TEXT-OUT
           DISPLAY "[" LINE-OUT "]"
           ADD 1 TO COUNTER
           DISPLAY COUNTER
           GOBACK.
```

It tells this for `LINE-OUT`, whose `FILLER` nothing sets, and for `COUNTER`:

`warning: COUNTER is used, with bytes of the LOCAL-STORAGE SECTION which have no value: no VALUE clause gives them one, and no statement has stored one since the program was called, so they are undefined (HRLHLHCPRO01U052, HRLHLHPDF306; docs/using/other-results.md) (reached 1 times)`

What to do, any of these:

- Give the item a `VALUE`: `05 FILLER PIC X(5) VALUE SPACES.` and `01 COUNTER PIC S9(4) COMP-5 VALUE 0.` The program then shows `+00001` and tells nothing.
- Store into it first. `INITIALIZE LINE-OUT` leaves the `FILLER` as it was, so the group is still told; `INITIALIZE LINE-OUT WITH FILLER` and `MOVE SPACES TO LINE-OUT` fill it. `INITIALIZE COUNTER` or `MOVE 0 TO COUNTER` gives the counter a value.

What else to know:

- The directive `DEFAULTBYTE` does not apply to the section by its page. The bytes which Cobaltite has there are still those it fills: spaces (X"20") in Micro Focus with its ASCII encoding, null for object references, the byte of `DEFAULTBYTE` with the directive; no program can count on them.
- The warning is told once for the same bytes in each call of the program, and `(reached N times)` at its end says how often. A part of an item and the whole are told separately.
- `STRING ... INTO` an item without a value tells nothing at the statement: it defines the characters it writes, and the rest of the item is told when it is used. `UNSTRING` into it fills it wholly and tells nothing.
- Passing the item `BY REFERENCE` is no use, and after that nothing is told of it. A program which reads its parameter is not told either. `BY CONTENT` and `BY VALUE` are uses.
- Not looked at: a `GLOBAL` record, and one whose address the program takes. An `EXTERNAL` item cannot be in the section (HRLHLHPDF402).
- A zoned (`DISPLAY`) or packed (`COMP-3`) number in a calculation stops the run with error 163, as before.
- Compiled programs with the section take up to 4 % more instructions, more where a short program is called very often. Items which the first statements of the program set cost nothing.

### zh

**没有值的 LOCAL-STORAGE。** `LOCAL-STORAGE SECTION` 中没有 `VALUE` 的项，在程序每次被调用时内容未定义，直到有语句存入内容为止（HRLHLHCPRO01U052、HRLHLHPDF306）。使用这种字节的 Micro Focus 程序会继续运行，输出和退出状态与原来相同；`run` 和编译后的程序会在消息末尾给出警告。

受影响的是：带有这个节、编译后运行或用 `run` 运行，并且使用了还没有值的项（或含有一个这种字节的组）的每个 Micro Focus 程序。例如只做加法而从未赋值的计数器、设置之前就被检查的开关、带有 `FILLER` 的打印行。Java 目前还不给出警告。用户函数和方法不检查。

处理方法，任选其一：给该项加上 `VALUE`，程序随后显示 `+00001` 且不警告；或先存入内容。`INITIALIZE LINE-OUT` 不改变 `FILLER`，所以整个组仍会警告；`INITIALIZE LINE-OUT WITH FILLER` 和 `MOVE SPACES TO LINE-OUT` 会填上它。`INITIALIZE COUNTER` 或 `MOVE 0 TO COUNTER` 给计数器赋值。

其他说明：

- 按其页面，指令 `DEFAULTBYTE` 不适用于这个节。Cobaltite 在那里放的仍是它填入的字节：Micro Focus 使用 ASCII 编码时是空格（X"20"），对象引用是空（null），有 `DEFAULTBYTE` 指令时是指令的字节；程序不能依赖它们。
- 在程序的每次调用中，同样的字节只警告一次，警告末尾的 `(reached N times)` 表示次数。项的一部分和整个项分别警告。
- `STRING ... INTO` 一个没有值的项时，语句本身不警告：它给写入的字符赋值，项的其余部分在被使用时才警告。`UNSTRING` 写入该项会填满整个项，也不警告。
- `BY REFERENCE` 传递该项不算使用，之后也不再警告。读取参数的程序也没有警告。`BY CONTENT` 和 `BY VALUE` 算使用。
- 不检查：`GLOBAL` 记录，以及程序取了地址的记录。这个节里不能有 `EXTERNAL` 项（HRLHLHPDF402）。
- `DISPLAY`（分区十进制）或 `COMP-3` 数字参与计算时，仍像以前一样以错误 163 停止。
- 带有这个节的编译程序最多多执行约 4 % 的指令，很短的程序被频繁调用时更多。程序最初的语句所赋值的项没有开销。

### ja

**値のない LOCAL-STORAGE。** `LOCAL-STORAGE SECTION` の `VALUE` のない項目は、プログラムが呼ばれるたびに、文が何かを入れるまで不定です（HRLHLHCPRO01U052、HRLHLHPDF306）。そのようなバイトを使う Micro Focus のプログラムは、これまでと同じ出力と終了状態で続きます。`run` とコンパイルしたプログラムは、メッセージの最後に警告を出します。

影響を受けるのは、この節があり、コンパイルして、または `run` で動かし、まだ値のない項目（またはそのようなバイトを一つでも含む集団）を使う、すべての Micro Focus のプログラムです。例えば、加算だけされるカウンター、設定の前に調べられるスイッチ、`FILLER` のある印刷行です。Java はまだ警告しません。ユーザー関数とメソッドは調べません。

対処は次のどれかです：項目に `VALUE` を付ける（プログラムは `+00001` を示し、警告しません）。または先に値を入れる。`INITIALIZE LINE-OUT` は `FILLER` を変えないので、集団はやはり警告されます。`INITIALIZE LINE-OUT WITH FILLER` と `MOVE SPACES TO LINE-OUT` は埋めます。`INITIALIZE COUNTER` か `MOVE 0 TO COUNTER` がカウンターに値を入れます。

ほかに知っておくこと：

- 指令 `DEFAULTBYTE` は、そのページによればこの節には適用されません。Cobaltite がそこに置くのは今もそれが埋めるバイトです：Micro Focus の ASCII では空白（X"20"）、オブジェクト参照は null、指令があればそのバイト。プログラムはそれに頼れません。
- 同じバイトの警告は、プログラムの呼び出しごとに一度だけで、警告の末尾の `(reached N times)` が回数を示します。項目の一部と全体は別々に警告します。
- 値のない項目に `STRING ... INTO` しても、文のところでは警告しません：書き込んだ文字に値を与え、残りの部分は使うときに警告します。`UNSTRING` でその項目に書き込むと全体が埋まり、警告しません。
- 項目を `BY REFERENCE` で渡すことは使用ではなく、その後は警告しません。パラメーターを読むプログラムも警告されません。`BY CONTENT` と `BY VALUE` は使用です。
- 調べないもの：`GLOBAL` のレコードと、プログラムがアドレスを取るレコード。この節には `EXTERNAL` の項目は置けません（HRLHLHPDF402）。
- `DISPLAY`（ゾーン）や `COMP-3` の数を計算に使うと、これまでどおりエラー 163 で止まります。
- この節のあるコンパイル済みプログラムは、命令が最大で約 4 % 増えます。とても短いプログラムが頻繁に呼ばれるときはもっと増えます。プログラムの最初の文が値を入れる項目には費用がかかりません。

## docs/using/compiled.md ("When a compiled program differs from an earlier one", en, zh and ja)

Add a row to its table and a part of its own:

| Program | earlier | now | What to do |
| --- | --- | --- | --- |
| Compiled by an earlier Cobaltite (version 60 of the runtime) | ran | ends before anything runs: `the program was compiled for version 60 of the runtime, which is 61`, also without a `LOCAL-STORAGE SECTION` | Compile the program again |

**Compiled by an earlier Cobaltite.** A program made with `cobaltite compile` by an earlier Cobaltite stops before anything runs, with the message `the program was compiled for version 60 of the runtime, which is 61` (the version of the binary and its runtime). Every dialect is affected, and also a program without a `LOCAL-STORAGE SECTION`: the metadata written into every compiled program has a version and the new `unset` list. Compile the program again.

## Other places

| Where | What |
| --- | --- |
| `docs/using/json.md:252` (en), `:246` (zh, ja), `crates/cobaltite-semantics/src/ids.rs:205`, `RUN_UNDEFINED_BYTES` | "..., or of `LOCAL-STORAGE` which has no value in this call" |
| `crates/cobaltite-native/src/meta.rs` `VERSION` 61, `crates/cobaltite-native/src/lib.rs` `old_meta_version_is_refused`, `docs/using/other-results.md` (two rows: LOCAL-STORAGE and VERSION), `docs/using/compiled.md` row and section | compiled programs of version 60 are refused; compile them again |
| `docs/evidence/README.md` | nothing: the pages settle that the bytes are undefined, and nothing is refused |
| `design/unknown-contents.md`, table of the kinds and "Data and states" | one line each, with the link to `mf-local-storage.md` (in this commit) |
| `docs/dialects/compatibility/execution.md`, the line of `LOCAL-STORAGE` | link to the part of the guide |
| `apps/cobaltite-cli/tests/three_ways/differences.tsv` | `java errors` for each program which is told now: "not yet in Java: LOCAL-STORAGE without a value is not told" |
| commit message | `Changed-results:` for each program which `results_of_run` names |
