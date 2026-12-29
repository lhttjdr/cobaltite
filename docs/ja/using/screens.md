# 時間制限のある `ACCEPT`：`TIME-OUT AFTER`

Micro Focus のプログラムで画面の `ACCEPT` が時間切れで終わるとき、またはそのような `ACCEPT` で止まるときに知っておくことです。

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
