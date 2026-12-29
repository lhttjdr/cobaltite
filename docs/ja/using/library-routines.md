# プログラムがコンパイラのライブラリのルーチンを呼ぶとき

この文書は英語版 [`docs/using/library-routines.md`](../../using/library-routines.md) の翻訳です。正式なのは英語版です。

コンパイラに付属するルーチン（`CBL_GET_OS_INFO`、`PC_PRINT_FILE`、`X"91"`、`C$SLEEP`、`CEEDAYS` など）をプログラムが呼び、Cobaltite にそのルーチンがないときに、何をするかを示します。

関連：[設計](../../../design/library-routines.md) · [CALL が拒否されるとき](calls.md) · [呼び出しへの答え](input/README.md#呼び出し) · [文書の目次](../README.md#文書の目次)

**このような `CALL` はどれも最初の文の前に警告で示し、実行はそのうちの一つに達したところで終わります。`ON EXCEPTION` があっても同じです。** プログラムのシステムにそのルーチンがあるかどうかを Cobaltite は知らないので、分岐を代わりに選びません。`cobaltite run`、コンパイルしたプログラム、Java のどれでも、Micro Focus、GnuCOBOL、IBM について同じです。

```cobol
identification division.
program-id. PRINTIT.
procedure division.
display "start"
call "PC_PRINT_FILE" on exception display "no printer" end-call
display "end"
stop run.
```

```
PRINTIT.cbl:5:1: warning: CALL "PC_PRINT_FILE": a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0), which Cobaltite does not have. The run ends there if it is reached, also with ON EXCEPTION
start
PRINTIT.cbl:5:1: not supported: CALL "PC_PRINT_FILE", a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0), which Cobaltite does not have. It is not known whether the system of the program has it, so ON EXCEPTION is not taken. A given program of that name takes its place, or [[calls]] with program = 'PC_PRINT_FILE' in the description of the input (--input) answers it, with missing = true so that ON EXCEPTION is taken
```

## 何をするか

| 方法 | `run`、コンパイルしたプログラム | Java |
| --- | --- | --- |
| [その名前のプログラムを与える](#ルーチンの代わりのプログラム) | できる。GnuCOBOL と番号ではできない | できる。GnuCOBOL と番号ではできない |
| `[[calls]]` で[呼び出しに答える](#呼び出しへの答え) | できる | できない |
| `missing = true` で [`ON EXCEPTION` を実行する](#on-exception-を実行する) | できる | できない |

Java では、番号と GnuCOBOL のルーチンの代わりになるものはありません。

### ルーチンの代わりのプログラム

ルーチンと同じ名前の小さなプログラムを書き、`cobaltite run --format FREE --dialect MF PRINTIT.cbl PC_PRINT_FILE.cbl` のようにほかのプログラムと一緒に与えます：

```cobol
identification division.
program-id. PC_PRINT_FILE.
procedure division.
display "printed"
goback.
```

- GnuCOBOL では役に立ちません。cobc 3.2 は同じ名前のプログラムがあっても自分のルーチンを呼ぶので、実行はやはりそこで終わります。
- `CBL_EXIT_PROC` や `CBL_ERROR_PROC` の代わりにすると、何も登録されません。終了手続きやエラー手続きは実行されません。

### 呼び出しへの答え

入力の記述に `CALL` が何をするかを書きます。`cobaltite run --format FREE --dialect MF --input in.toml PRINTIT.cbl` のように使い、コンパイルしたプログラムは `COBALTITE_INPUT` から読みます：

```toml
format = 1

[[calls]]
program = 'PC_PRINT_FILE'
return-code = 0
repeat = true
```

番号はソースと同じ形で、数字は大文字で書きます：

```toml
format = 1

[[calls]]
program = 'X"91"'
return-code = 0
repeat = true
```

**記述を使うときは、プログラムが外から必要とするものをすべて書く必要があります：**日付、ファイル、ほかの足りないプログラムです。記述なしで動いたプログラムが、記述に `now` を書くまで `ACCEPT ... FROM DATE` で止まることがあります。

### ON EXCEPTION を実行する

プログラムのシステムにそのルーチンがなければ（UNIX での `PC_FIND_DRIVES` など）、`ON EXCEPTION` が正しい分岐です：

```toml
format = 1

[[calls]]
program = 'PC_PRINT_FILE'
missing = true
repeat = true
```

## 実行の前に見つける

- `check` はそれぞれを注意として、`lint` は警告として示します：ルール `CAL003`、`lint.call.library-routine`（[lint](lint.md)）。
- `check --for run` はそのルールの重大度で示し、警告かエラーなら終了コードは 1 です。`[lint]` の `rules = { CAL003 = "info" }` か、コメント `cobaltite-lint: allow CAL003` で変えられます。
- `analyze` のグラフには、ルーチンのページを持つ `Routine` があります。
- 項目にある名前は、その値が分かるときだけ示します。分からなければ、前もって警告せずに `CALL` で実行が終わります。

## Cobaltite にあるルーチン

次の Micro Focus のルーチンは `run`、コンパイルしたプログラム、Java が実行するので、`ON EXCEPTION` は実行しません：

| ルーチン | ページ | 動作 |
| --- | --- | --- |
| `CBL_TOUPPER`, `CBL_TOLOWER` | HRCLRHCALL53, HRCLRHCALL52 | 項目の先頭から長さの分のバイトの大文字と小文字を変える |
| `CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_EQ`, `CBL_IMP`, `CBL_NOT` | HRCLRHCALL0E | 2 つの項目のビットを演算する、または 1 つの項目のビットを反転する。`RETURN-CODE` は変わらない |
| `X"F4"`, `X"F5"` | HRCLRHCALL74, HRCLRHCALL75 | 8 バイトを 1 バイトの各ビットにまとめる、またはその逆 |

```cobol
identification division.
program-id. TEXTS.
data division.
working-storage section.
01 s pic x(6) value "abcdef".
procedure division.
call "CBL_TOUPPER" using s by value 3 on exception display "no routine" end-call
display s
stop run.
```

```
ABCdef
```

- **その名前のプログラム、または `[[calls]]` の答えが先になるのは変わりません。** `missing = true` なら `ON EXCEPTION` を実行します。
- **その `CALL` に達しなくても実行の前に拒否し**、`check` も示すもの：引数の過不足、`OMITTED`、`BY REFERENCE` の長さ、4 バイト（`P64` では 8 バイトも可）の 2 進整数でない項目にある長さ、`CHARSET"EBCDIC"` での大文字と小文字のルーチン（HRCLRHCALL13）。`using s by value length of s` のように、ページの形で書いてください。そのような `CALL` のあるプログラムは[下](#以前のビルドと現在の結果)にあります。
- **`CALL` で拒否するもの**：レコードの終わりを越える長さと、負の長さ。
- **大文字と小文字のルーチンが変えるのは、英字 `a` から `z` と `A` から `Z` だけです。** "é" にあるような 127 より大きいバイトはそのまま残ります。長さは項目と照合されません。項目より長いと、レコードの終わりまで、項目に続くバイトも変わります（BKPPPPLIBRS092）。項目だけを対象にするなら `length of s` を与えてください。
- **どのページも述べていないこと**：Shift_JIS の "ア" X"8341" のように 2 バイト目が英字である 2 バイト文字を大文字と小文字のルーチンがどうするか（[UCA042](../unspecified-behaviour.md#登録済みの点)）と、重なる 2 つの引数の結果（`UCA044`）。そこで実行は終わります。`--unspecified UCA042=unguaranteed` ならそのような文字をそのまま残し、警告を出します。データが Shift_JIS なら、ソースが ASCII だけでも `--encoding Shift_JIS`（またはデータのエンコーディング）を指定してください。指定がないか UTF-8 のときは、バイト列が UTF-8 でない限り、127 より大きいバイトの直後にある、変わるはずの英字で実行が終わります。
- **Java では**名前がリテラルでなければなりません。名前が項目にあると、実行は `CALL` で終わります。

## 以前のビルドと現在の結果

表に断りがなければ、コンパイルしたプログラムと Java でも同じです。

| プログラム | 以前 | 現在 |
| --- | --- | --- |
| Cobaltite に[ある](#cobaltite-にあるルーチン)ルーチンの、`ON EXCEPTION` のある `CALL` | 何も示さずにその分岐を実行し、終了コードは 0 で、項目は変わらない | ルーチンを実行し、分岐は実行しない。分岐を残すには `missing = true` で呼び出しに答える |
| 同じもので `ON EXCEPTION` なし | `there is no program "CBL_TOUPPER"` | ルーチンを実行する |
| これらのルーチンの、長さがないなどページが認めない `CALL` で、`ON EXCEPTION` のあるもの | その分岐を実行した。`CALL` に達しなければ動いた | 何かが動く前に拒否する。`CALL` をページの形で書くか、`missing = true` で答える。Java では前者だけ |
| これらのルーチンの `CALL` で、Shift_JIS の "ア" のように 2 バイト目が英字である文字、または重なる 2 つの引数があり、`ON EXCEPTION` のあるもの | その分岐を実行した | 実行は `CALL` で終わる。`--unspecified UCA042=unguaranteed`（`UCA044`）で受け付けるか、`missing = true` で分岐を実行する。Java では前者だけ |
| 同じもので、レコードの終わりを越える長さ | その分岐を実行した | 実行は `CALL` で終わる。項目の長さを与えるか、`missing = true` にする。後者は Java にはない |
| Cobaltite にないルーチンの、`ON EXCEPTION` のある `CALL`。リテラルでも項目でも | 何も示さずにその分岐を実行し、終了コードは 0 | 実行は `CALL` で終わる |
| 同じもので `ON EXCEPTION` なし | `there is no program "PC_PRINT_FILE"` | やはりそこで終わり、ルーチンとそのページを示す |
| 達しない分岐や段落にある `CALL` | 動いた | 動き、警告を出す |
| ルーチンへの `SET ... TO ENTRY` | Micro Focus：`there is no program`、Java では翻訳時に拒否。GnuCOBOL：空のアドレス | 実行はそこで終わり、ルーチンを示す |
| `CALL X"91"` などの番号 | UTF-8 の文字についてのメッセージ。Shift_JIS のソースの `X"A7"` と `X"B0"` では `ON EXCEPTION` | 実行はそこで終わり、番号とそのページを示す |
| `CANCEL X"91"` | 実行が終わった | 何もしない。呼ばれていないプログラムと同じ |
| GnuCOBOL：ルーチンと同じ名前の、与えられたプログラム | 呼ばれた | 実行は `CALL` で終わる。プログラムの名前を変えるか、呼び出しに答える |
| Cobaltite にないルーチンの `CALL` に達する `cobaltite test` のテストケース | `ON EXCEPTION` があれば合格し、なければそのテストケースだけがエラーになった | サポートされないものすべてと同じく、テストの実行全体がそこで終了コード 42 で終わり、そのテストケースを示す。同じ名前のプログラムをスイートとともに与える |
| このような `CALL` のあるプログラムへの `check --for` と `lint` | 何も示さない | 警告、終了コード 1 |

誤った `CALL` のあるプログラム（ここでは長さがない）を拒否するときのメッセージ：

```cobol
identification division.
program-id. FAULTY.
data division.
working-storage section.
01 s pic x(6) value "abcdef".
procedure division.
display "start"
if s = spaces
    call "CBL_TOUPPER" using s on exception display "no routine" end-call
end-if
stop run.
```

```
FAULTY.cbl:9:5: not supported: CALL "CBL_TOUPPER" with 1 of the 2 parameters of its page: string, BY VALUE length (HRCLRHCALL53)
```

`X"41"` は番号ではなく名前 `A` です。以前と同じく、足りないプログラムです。
