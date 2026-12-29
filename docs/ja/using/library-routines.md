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

- `check` は `CALL` と `SET ... TO ENTRY` のそれぞれを注意として、`lint` は警告として示します：ルール `CAL003`、`lint.call.library-routine`（[lint](lint.md)）。
- `check --for run` はそのルールの重大度で示し、警告かエラーなら終了コードは 1 です。`[lint]` の `rules = { CAL003 = "info" }` か、コメント `cobaltite-lint: allow CAL003` で変えられます。
- `analyze` のグラフには、ルーチンのページを持つ `Routine` があります。
- 項目にある名前は、その値が分かるときだけ示します。分からなければ、前もって警告せずに `CALL` で実行が終わります。`CHARSET"EBCDIC"` では、項目にあるバイト `X"91"` は文字 `j` でもあります。まずプログラム `j`、または `[[calls]]` の `j` への答えを使います。どちらもなければ、`ON EXCEPTION` があっても `CALL` で実行が終わります。定数やレベル 78 の `X"91"` は常に番号、`"j"` は常に名前です。

## Cobaltite にあるルーチン

次の Micro Focus のルーチンは `run`、コンパイルしたプログラム、Java が実行するので、`ON EXCEPTION` は実行しません：

| ルーチン | ページ | 動作 |
| --- | --- | --- |
| `CBL_TOUPPER`, `CBL_TOLOWER` | HRCLRHCALL53, HRCLRHCALL52 | 項目の先頭から長さの分のバイトの大文字と小文字を変える |
| `CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_EQ`, `CBL_IMP`, `CBL_NOT` | HRCLRHCALL0E | 2 つの項目のビットを演算する、または 1 つの項目のビットを反転する。`RETURN-CODE` は変わらない |
| `X"F4"`, `X"F5"` | HRCLRHCALL74, HRCLRHCALL75 | 8 バイトを 1 バイトの各ビットにまとめる、またはその逆 |
| `CBL_CREATE_FILE`, `CBL_OPEN_FILE`, `CBL_READ_FILE`, `CBL_WRITE_FILE`, `CBL_CLOSE_FILE`, `CBL_FLUSH_FILE` | HRCLRHCALL1O, HRCLRHCALL3G, HRCLRHCALL3K, HRCLRHCALL57, HRCLRHCALL1K, HRCLRHCALL25 | ファイルをオフセットとバイト数で読み書きする：[バイトストリームファイル](#バイトストリームファイル) |
| `CBL_CHECK_FILE_EXIST`, `CBL_COPY_FILE`, `CBL_DELETE_FILE`, `CBL_RENAME_FILE` | HRCLRHCALL1I, HRCLRHCALL1M, HRCLRHCALL1S, HRCLRHCALL3R | ファイルの大きさと日付を示し、コピー、削除、名前の変更をする：[ファイル、フォルダー、名前](#ファイルフォルダー名前) |
| `CBL_CREATE_DIR`, `CBL_DELETE_DIR`, `CBL_CHANGE_DIR`, `CBL_READ_DIR`, `CBL_GET_CURRENT_DIR` | HRCLRHCALL1N, HRCLRHCALL1R, HRCLRHCALL1H, fhdire (Server Express 4.0 SP2), HRCLRHCALL2C | フォルダーを作り、削除し、移り、現在のフォルダーを示す |
| `CBL_SPLIT_FILENAME`, `CBL_JOIN_FILENAME`, `CBL_LOCATE_FILE` | HRCLRHCALL4D, HRCLRHCALL2S, HRCLRHCALL2T | ファイル名を分け、組み立て、環境変数でファイルを探す |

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
| `CBL_DELETE_FILE`、`CBL_RENAME_FILE`、`CBL_COPY_FILE`、`CBL_CREATE_FILE`、`CBL_WRITE_FILE` またはフォルダーのルーチンの、`ON EXCEPTION` のある `CALL` | その分岐を実行し、ファイルは変わらなかった | ファイルやフォルダーを実際に削除し、名前を変え、置き換え、空にし、書き込み、作る（`CBL_CREATE_FILE` は既にあるファイルを空にする）。このようなプログラムは専用のフォルダーで実行するか、`--input` を使う。その場合は記述にあるファイルだけを使える |
| これらのルーチンの、長さがないなどページが認めない `CALL` で、`ON EXCEPTION` のあるもの | その分岐を実行した。`CALL` に達しなければ動いた | 何かが動く前に拒否する。`CALL` をページの形で書くか、`missing = true` で答える。Java では前者だけ |
| これらのルーチンの `CALL` で、Shift_JIS の "ア" のように 2 バイト目が英字である文字、または重なる 2 つの引数があり、`ON EXCEPTION` のあるもの | その分岐を実行した | 実行は `CALL` で終わる。`--unspecified UCA042=unguaranteed`（`UCA044`）で受け付けるか、`missing = true` で分岐を実行する。Java では前者だけ |
| 同じもので、レコードの終わりを越える長さ | その分岐を実行した | 実行は `CALL` で終わる。項目の長さを与えるか、`missing = true` にする。後者は Java にはない |
| Cobaltite にないルーチンの、`ON EXCEPTION` のある `CALL`。リテラルでも項目でも | 何も示さずにその分岐を実行し、終了コードは 0 | 実行は `CALL` で終わる |
| 同じもので `ON EXCEPTION` なし | `there is no program "PC_PRINT_FILE"` | やはりそこで終わり、ルーチンとそのページを示す |
| 達しない分岐や段落にある `CALL` | 動いた | 動き、警告を出す |
| ルーチンへの `SET ... TO ENTRY` | Micro Focus：`there is no program`、Java では翻訳時に拒否。GnuCOBOL：空のアドレス | 実行はそこで終わり、ルーチンを示す |
| `CALL X"91"` などの番号 | UTF-8 の文字についてのメッセージ。Shift_JIS のソースの `X"A7"` と `X"B0"` では `ON EXCEPTION` | 実行はそこで終わり、番号とそのページを示す |
| `CHARSET"EBCDIC"`：`X"91"` または `"j"` が入った項目、あるいは定数やレベル 78 の `X"91"` の `CALL` で、プログラム `j` がない場合。`X"E5"` と `V` など、ほかの番号も同じ | 何も示さずに `ON EXCEPTION` に進み終了コード 0、または `there is no program "j"` | `CALL` で実行が終わり、番号を示します。項目ならプログラム `j` を与えるか `j` への答えを、定数やレベル 78 なら `X"91"` への答えを書いてください。`missing = true` で分岐に進みます |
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

## バイトストリームファイル

**これらのルーチンは、`OPEN` と同じく、システムのファイルか[入力の記述](input/README.md)のファイルを使います。** 名前は空白か `x"00"` で終わるか、引用符で囲みます。ファイル名のマッピング（`dd_NAME`）も通ります。ファイルは `CBL_CLOSE_FILE` か実行の終わりまで開いています。

次のファイルの最後のブロックは `byte-count` より短くなっています。バイトは渡されますが、状態を述べるページはありません：

```cobol
identification division.
program-id. BYTES.
data division.
working-storage section.
01 file-name pic x(20) value "bytes.dat".
01 access-mode pic x comp-x value 3.
01 deny-mode pic x comp-x value 0.
01 device pic x comp-x value 0.
01 file-handle pic x(4) comp-5.
01 file-offset pic x(8) comp-x value 0.
01 byte-count pic x(4) comp-x value 5.
01 flags pic x comp-x value 0.
01 buffer pic x(10) value "HELLO".
procedure division.
call "CBL_CREATE_FILE" using file-name access-mode deny-mode device file-handle
if return-code not = 0 display "no file" stop run end-if
call "CBL_WRITE_FILE" using file-handle file-offset byte-count flags buffer
move 128 to flags
call "CBL_READ_FILE" using file-handle file-offset byte-count flags buffer
if file-offset = 5 display "size 5" end-if
move 0 to flags file-offset
move 10 to byte-count
move all "." to buffer
call "CBL_READ_FILE" using file-handle file-offset byte-count flags buffer
display buffer
display return-code
call "CBL_CLOSE_FILE" using file-handle
stop run.
```

```
size 5
HELLO.....
```

- **実行は `HELLO` の後、`display return-code` で止まります。** 終わりを越える読み取りの状態は未規定の点 [UCA051](../unspecified-behaviour.md#登録済みの点) です。先にフラグ 128 で大きさを調べ、残りより多くのバイトを求めないでください。または `--unspecified UCA051=unguaranteed` で受け付けると、状態は 0 になり、警告が出ます。
- **`STOP RUN` もこれを見ます。** `RETURN-CODE` は実行の状態だからです。`MOVE 0 TO RETURN-CODE` か、このようなルーチンの次の `CALL` で新しい値になります。
- **状態**は 0 か、2 バイトのファイル状態です。ファイルの終わりでは 12592（1/0）、ファイルがなければ 14605（9/013）、ほかがファイルを使っていれば 14657（9/065）です。ほかの失敗の番号はどのページにもありません。`IF RETURN-CODE NOT = 0` は動き、番号を見るのは `UCA053` です。
- **フラグ 128 の後**のバッファの内容は述べられていません。見る前に値を入れるか、読み込んでください（`UCA052`）。
- **`--input` があるとき**、記述にないファイルで実行は終わります。`other-files = "environment"` があれば別です。
- **まだ対応していないもの：**ライブラリ（`.lbr`）の中のファイルと、バイトのロック（`CBL_GET_RECORD_LOCK` とほかの 2 つ）。
- **2 つの実行**が同時に 1 つのファイルを使えるのは、どちらも deny-mode 1 か 3 で読むときだけです。deny-mode がそれ以上を許すときは、2 つ目の実行を拒否し、理由を示します。

## ファイル、フォルダー、名前

**これらのルーチンはシステムのファイルとフォルダーを使い、`CBL_COPY_FILE` は既にあるコピー先を置き換えます。** [入力の記述](input/README.md)があるときは、そこにあるファイルだけを使います。ファイルの名前は `OPEN` と同じくファイル名のマッピングを通り、フォルダーの名前は通りません。

ファイルがないときの番号はページにあります。ほかの失敗の番号はどのページにもありません：

```cobol
identification division.
program-id. FILES.
data division.
working-storage section.
01 old-name pic x(20) value "old.txt".
01 new-name pic x(20) value "new.txt".
procedure division.
call "CBL_DELETE_FILE" using old-name
if return-code = 14605 display "no such file" end-if
call "CBL_COPY_FILE" using old-name new-name
if return-code not = 0 display "not copied" end-if
call "CBL_CREATE_DIR" using "no/folder"
if return-code not = 0 display "no folder" end-if
display return-code
stop run.
```

```
no such file
not copied
no folder
```

- **実行は `display return-code` で止まります。** フォルダーがないときの番号は未規定の点 [UCA057](../unspecified-behaviour.md#登録済みの点) です。たいていのプログラムには `IF RETURN-CODE NOT = 0` で足ります。`--unspecified UCA057=unguaranteed` なら、合う実行時エラーの番号（ここでは 14601、9/009）になり、警告が出ます。
- **状態**は、成功なら 0、ファイルがなければ 14605（9/013）、読み取り専用のファイルへのコピーなら 14629（9/037）です。`STOP RUN` もこれを見るので、その前に `MOVE 0 TO RETURN-CODE` を書いてください。
- **`CBL_CHANGE_DIR`** は、その後でプログラムが使うすべての名前のフォルダーを変えます。`OPEN`、ルーチン、`OPEN` が起動するコマンドが対象です。開いているファイルと入力の記述のパスは変わりません。`CBL_GET_CURRENT_DIR` はフォルダーをシステムの書き方で返します。Windows では `D:\data\in` です。
- **`CBL_CHECK_FILE_EXIST`** は最後に変更した時刻を示します。ファイルがないとき、詳細の内容は述べられていません（`UCA059`）。
- **`CBL_JOIN_FILENAME`** は "/" を、Windows では "\" を入れます。空白のある名前を引用符で囲みません。`OPEN` には引用符が必要です。
- **`CALL` で、ファイルが変わる前に拒否するもの**（`UCA060`、`UCA061`）。何が起きるかをどのページも述べていません：`*` や `?` のある名前（フォルダーも同じ）、フォルダーへの `CBL_CHECK_FILE_EXIST`、既にある名前や別のフォルダーへの名前の変更（一方の名前だけにフォルダーがあるときも同じ）、その実行が開いているファイル、自分自身へのコピー、現在のフォルダーへの `CBL_DELETE_DIR`、ページにない値。
- **`--input` があるとき**、記述にないファイルで実行は終わります。ルーチンが作るファイルも同じです。`CBL_CREATE_DIR`、`CBL_DELETE_DIR`、`CBL_CHANGE_DIR` は `other-files = "environment"` があるときだけ動きます。
- **別の実行が開いているファイル**は、削除も名前の変更もコピーもしません。実行は終わり、理由を示します（`UCA060`）。ほかの実行が読むだけのファイルはコピーできます。
- **終わった実行がファイルのそばに残した変更**（`<name>.cobaltite-records` の中）：そのファイルを受け取るルーチンはどれも、何かをする前に `nothing was changed` と示して実行を終えます。そばのファイルは削除しないでください。対処はメッセージによります：
  - `has changes of Micro Focus programs which are not in the data file yet`：その `SELECT` のある Micro Focus のプログラムでファイルを `I-O` で開いて閉じます。変更がファイルに入ります。
  - `is of a later version of Cobaltite and can have changes which are not in the file yet`：その版で同じことをします。
  - `cannot be read, and it can have changes which are not in the file yet`：プログラムを実行するユーザーに、そばのファイルを読み書きする権限を与えます。
  - `has changes which cannot be read` または `has changes for a data file of another length or checksum, so it is not known whether they are in it`：二つのファイルのどちらかが壊れたか、別のものに変えられていて、変更を適用できるプログラムはありません。両方のファイルを同じバックアップから戻してください。
- **途中で失敗したコピー**（ディスクがいっぱいのときなど）では、コピー先が空になるか、コピー元の一部だけになります。前の内容は失われます。前の内容が大切なら、先に新しい名前へコピーしてください。
- **「/」で終わる名前**はファイルの名前にはなりません。`"a.dat/"` への `CBL_DELETE_FILE` は失敗し、`a.dat` はそのまま残ります。この名前の `OPEN` は、どのモードでも状態 30 です。以前のビルドの Java のプログラムは `a.dat` を開き、`OPEN OUTPUT` は中身を消していました。ファイルのつもりなら「/」を取ってください。
- **まだ対応していないもの：**ライブラリ（`.lbr`）の中のファイルと、データストアの URL（`sql://`）。
