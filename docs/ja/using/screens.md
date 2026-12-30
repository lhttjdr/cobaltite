# 画面の `ACCEPT`：時間制限と、キーでカーソルがどこへ行くか

Micro Focus のプログラムで画面の `ACCEPT` が時間切れ（`TIME-OUT AFTER`）で終わるとき、またはそのような `ACCEPT` で止まるときに知っておくことと、各キーの働きです：[キーでカーソルがどこへ行くか](#キーでカーソルがどこへ行くか)。

関連：[Micro Focus の画面](../dialects/compatibility/screens.md#micro-focus-の画面) · [入力の記述のキー](input/README.md#キー) · [すべての文書](../README.md)

**`TIME-OUT AFTER n` は、何かが打たれていても、開始から n 秒後に `ACCEPT` を終わらせ、`ON EXCEPTION` を実行します。** 項目にはそれまでに打たれたものが入り、`FULL` と `REQUIRED` は調べません。負の数は制限なしです。0 では、前に打たれたキーがなければすぐに終わります（HRLHLHPDF801）。`run` とコンパイルしたプログラムがこのように動きます。Java には画面がないので拒否します。

## 10 分の 1 秒と、文字ごとの計り直し

- Adis の構成ファイル ADISCTRL のオプション 32（単位）と 33（計り直し）は読みません。ADISCTRL でどちらかを設定しているなら、下のようにプログラムの中で `X"AF"` で設定してください。設定しなくても何も報告されず、時間は秒で、計り直しません。
- 機能 1 の `X"AF"` は、`"6"` と番号 14 または 15 で、その後の実行全体に対してこれらを設定します。1 は 10 分の 1 秒または計り直し、0 は既定に戻します（Server Express 4.0 SP2 の uiadis）。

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

`a` と `b` を打ち、その後 2 秒間何も打たないと、3 行目は `time-out: ab` になります。

## 入力の記述に `keys` があるとき

```toml
format = 1
keys = ["ab"]
```

- 記述されたキーは時間を取りません。`ACCEPT` の値が尽き、その中のどのキーも `ACCEPT` を終わらせていなければ、次は待たずに時間切れです。例は `time-out: ab` を表示します。時間内に終わらせるには `{Enter}` を書きます。
- 空のテキスト `""` はすぐの時間切れです。値は `ACCEPT` ごとに必要です。`keys = []` では実行がエラーで終わります。
- 負の数のとき、または 0 でキーが一つでもあるときは時間切れがないので、`ACCEPT` を終わらせない値はエラーです。
- `now` はそのままです。プログラムが尋ねる時刻は時間切れでは進みません。

## 実行が止まるとき、プログラムが拒否されるとき

次の場合の結果を述べるページがないので、`--unspecified` のどのレベルも受け入れません。

| コード | 場合 | 対処 |
| --- | --- | --- |
| `USC048` | 一つの `ACCEPT` に `TIME-OUT` が二つ、または `BEFORE TIME` と一緒にある。何も実行する前に拒否します | 一つだけ残す |
| `USC049` | `CRT STATUS` のあるプログラムで時間切れになる：`not supported: CRT STATUS after the ACCEPT ended by TIME-OUT, …` | `CRT STATUS` をやめて `ON EXCEPTION` を使う。キーが時間内に `ACCEPT` を終わらせる限り、プログラムは動きます |
| `USC050` | 文字ごとに計り直すときに、Tab、Left、Backspace のように文字を入れないキー、またはベルで拒否されるキーが打たれる：`not supported: Tab in an ACCEPT with TIME-OUT whose time starts again by X"AF", …` | その `ACCEPT` の前に番号 15 を 0 にする |

`--strict` は `AFTER` のない `TIME-OUT` を報告します。`run` は受け付けます。

## `BEFORE TIME 0`

ウィンドウ構文（`PREPROCESS"window1"`）の `BEFORE TIME` が 0 のとき、`ACCEPT` の前に打たれたキーを読むようになりました。古い版の Cobaltite はそれを見ずに `ACCEPT` を終わらせていました。前のキーを読んではならないプログラムのための設定は、まだありません。

## キーでカーソルがどこへ行くか

**Tab、Backtab、矢印、Home、End、Undo は Adis のキー機能のとおりに動きます（Enterprise Developer 7.0 の BKCICIADISS043）。以前の Cobaltite では別の場所へ行くものがあったので、これらのキーの後に打ったものは別の場所に入ります。** これは Micro Focus の場合で、端末でも入力の記述の `keys` でも、`run` でもコンパイルしたプログラムでも同じです。GnuCOBOL には独自のキーがあります。

UNIX の端末では、Micro Focus の `ACCEPT` で Insert キーは何もしません。上書きと挿入を切り替えるには Ctrl+T を押してください。Windows では Insert キーです。記述の `{Insert}` はどのシステムでもモードを切り替えます。

| キー | カーソルの行き先 |
| --- | --- |
| Tab | 次のフィールドの先頭。最後のフィールドではその最後の文字で、ベルが鳴る |
| Backtab | フィールドの先頭。先頭からは、前のフィールドの先頭 |
| Home | すぐに最初のフィールドの先頭 |
| End | 行の最後の文字、次にフィールドの最後の文字、次に最後のフィールドの先頭 |
| Up、Down | 上または下で、同じ桁がフィールドにある最も近い行。複数行のフィールドの中の行も含む |
| Left、Right | 小数点と挿入された文字は飛び越す。最後の位置に打った後の Left は、最後から 2 番目の文字へ行く |
| Clear to end、Clear field（Ctrl+Z、Ctrl+X） | 複数行のフィールドでは、カーソルのある行だけを消し、後ろの行は消さない。最後の位置に打った後の Clear to end は最後の文字を消す |
| 拒否された Enter | `FULL` では、文字列ならカーソルは動かず、編集した数なら小数点へ行く。`REQUIRED` では先頭へ行く |
| Undo | フィールドまたはその行が、最初の内容ではなく、カーソルが入ってきたときの内容に戻る |

`PROMPT` があると（画面節の項目にはどれにもあります）、キーにとって文字列は打たれたものの終わりで終わります。そこからの Right は次のフィールドへ行きます（HRLHLHPDF50N）。

### 例

`G` は `A` と `B` の集団で、どちらも `X(5)`、1 行目と 2 行目の先頭にあります。

| フィールド | キー | 以前 | 現在 |
| --- | --- | --- | --- |
| `G` | `abc{Down}xy{Enter}` | A `abc`、B `xy` | A `abc`、B `   xy` |
| `G` | `abc{Tab}de{BackTab}Z{Enter}` | A `Zbc`、B `de` | A `abc`、B `Ze` |
| `X(5)` | `abc{BackTab}Z{Enter}` | `abcZ` | `Zbc` |
| `X(5)` | `abc{Tab}Z{Enter}` | `abcZ` | `abc Z` |
| `G` | `abc{Tab}de{Home}Z{Enter}` | A `abc`、B `Ze` | A `Zbc`、B `de` |
| `G` | `ab{End}{End}Z{Enter}` | A `ab  Z`、B 空白 | A `ab`、B `Z` |
| `G` | `abc{Tab}{BackTab}Z{Undo}{Enter}` | A 空白、B 空白 | A `abc`、B 空白 |
| 画面節の `G` | `ab{Right}c{Enter}` | A `ab c`、B 空白 | A `ab`、B `c` |
| 画面節の `G` | `ab{End}Z{Enter}` | A `ab  Z`、B 空白 | A `abZ`、B 空白、警告 `USC053` 付き |
| 画面節の `G` | `abc{Left}{Right}d{Enter}` | A `abcd`、B 空白 | A `abcd`、B 空白、警告 `USC053` 付き |
| `vwxyz` の入った `X(5)` | `abc{Undo}Z{Enter}` | `Zwxyz` | `Zwxyz`、警告 `USC054` 付き |
| `ZZ9` | `123{Left}9{Enter}` | `129` | `193` |
| `X(5)` | `abcde{Left}Z{Enter}` | `abcdZ` | `abcZe` |
| `FULL` 付きの `ZZ9.99` | `1{Enter}23{Enter}` | 受け付けられない：Enter がカーソルを最初の数字に置いた | `123.00` |
| `FULL` 付きの `X(5)` | `ab{Enter}cde{Enter}` | 受け付けられない：Enter がカーソルを先頭に置いた | `abcde` |
| `X(5)` | `abcde{ClearToEnd}{Enter}` | `abcde` | `abcd` |
| `9(5)` | `12345{ClearToEnd}{Enter}` | `12345` | `12340` |

対処：記述の `keys` でこれらのキーを含むものを確かめ、以前の結果が必要なところを直してください。たとえばフィールドの途中から前のフィールドへは `{BackTab}{BackTab}` です。

数で小数点より前の数字を打った後、`CURSOR` は小数点の桁になり、その次の桁ではありません。`ACCEPT` の前に `CURSOR` が数の小数点を指し、小数点の前に数字が表示されているとき（12.34 の `ZZ9.99` など）、打ったものは小数点の後ろに入ります（BKCICIADISS018）。以前の Cobaltite では小数点の前に入りました。

端末の Ctrl+Home と Ctrl+End は、もう Home と End ではありません。Micro Focus では何もしません。GnuCOBOL では、これらと Ctrl+T はベルを鳴らし、`TIMEOUT` の時間を計り直します。cobc 3.2 と同じです。

### 警告 `USC053` と `USC054`

`PROMPT` があり途中まで入ったフィールドで、カーソルが最後の文字の上にあるのかその後ろにあるのか（`USC053`）、また Undo の後にどこにあるのか（`USC054`）は、どのページにもありません。Cobaltite は、続けて打てるように文字列の後ろに置き、Undo の後はフィールドに入ってきた場所に置きます。そのような場所からキーが打たれると、実行の終わりに一度知らせます。End のほか、Left、Right、Tab、Up、Down も、文字列の後ろで止まるときや、フィールドの空の行を飛び越すときは、そのような場所に着きます：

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

`a` は `abc`、`b` は `x` です。そのようなキーで実行を止めたいときは、`--unspecified USC053=refuse` を指定するか、`cobaltite.toml` に次のように書きます：

```toml
[unspecified]
rules = { USC053 = "refuse", USC054 = "refuse" }
```

```text
not supported: a key from the end of a partly filled field with PROMPT, as the pages (HRLHLHPDF50N and BKCICIADISS043 of Enterprise Developer 7.0) do not tell whether the cursor is on its last character or behind it
```

この場所に頼らずに続けるには、先に Home を押してください。

### まだないキー

ベルを鳴らさずに読み飛ばします。

| 機能 | Windows | UNIX |
| --- | --- | --- |
| Terminate program | Ctrl+K | Ctrl+K |
| Change case | Ctrl+F | Ctrl+F |
| Retype character | Ctrl+Y | Ctrl+R |
| Insert character | Ctrl+O | Insert、Ctrl+V |
| Restore character | Ctrl+R | Ctrl+U |
| Clear to end of screen、Clear screen | Ctrl+End、Ctrl+Home | Ctrl+D、Ctrl+E |
| Start of field | なし | Ctrl+W |
| ほかのキーでの Backtab と End | なし | Ctrl+L、Ctrl+O |
