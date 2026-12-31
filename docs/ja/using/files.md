# Micro Focus のファイル：フォルダー、`WRITE ADVANCING`、`USE`

Micro Focus の方言のプログラムで、`OPEN OUTPUT` の状態が Cobaltite の古い版と違うとき、または `WRITE ADVANCING` が拒否されるときに、何を直すか。[`ADVANCING` のある `WRITE` とない `WRITE` が混在する帳票](#advancing-のある-write-とない-write-が混在する帳票)、[相対ファイルのレコード 0](#相対ファイルのレコード-0-の-write-は-9129)、[`NOT OPTIONAL` のある `OPEN EXTEND`](#open-extend-は-not-optional-のファイルを作る)、[実行が終わるファイルの文](#実行が終わるファイルの文)も扱います。

関連：[ディスクがいっぱいのとき](input/README.md#ディスクがいっぱいのときmicro-focus) · [互換性](../dialects/compatibility/execution.md#open-output-and-folders) · [すべての文書](../README.md)

## `OPEN OUTPUT` が 9/009 または 9/021 になる

**`OPEN OUTPUT` の後で `"30"` や `"37"` を調べるプログラムは、新しい状態を調べるように直します。**

| `OPEN OUTPUT` の名前 | 古い版 | 現在 | 状態のバイト |
| --- | --- | --- | --- |
| 存在しないフォルダーの中のファイル | 30 | 9/009 | `X"3909"` |
| フォルダー | 37 | 9/021 | `X"3915"` |

- 影響を受けるもの：Micro Focus の方言で `OPEN OUTPUT` を使うプログラム。どの編成でも同じです。
- `SORT` と `MERGE` の `GIVING` も影響を受けます。ファイルを出力用に開くからです。`USE` の手続きがなければこれまでと同じく実行が終わり、メッセージの状態は 30 や 37 ではなく 9/009 または 9/021 になります。
- 存在しないフォルダーにファイルを作ることになる `OPEN I-O` と `EXTEND` も 9/009 になります（[ファイル状態](file-statuses.md)）。
- 影響を受けないもの：`OPEN INPUT`、ほかの方言、状態が `"00"` かどうか、または `"0"` で始まるかどうかだけを調べるプログラム。
- `FILE STATUS` も `USE` の手続きもないときは、これまでと同じく実行が終わります。メッセージは `failed with the status 9/009` または `9/021` になります。

2 バイト目は文字ではなく数値です。次のプログラムは両方を調べます：

```cobol
       identification division.
       program-id. opens.
       environment division.
       input-output section.
       file-control.
           select f assign to "reports/list.txt"
               organization line sequential file status is file-state.
       data division.
       file section.
       fd f.
       01 r             pic x(20).
       working-storage section.
       01 file-state.
          03 state-1    pic x.
          03 state-2    pic x comp-x.
       procedure division.
       main-paragraph.
           open output f
           evaluate true
               when file-state = "00"
                   display "open"
                   close f
               when state-1 = "9" and state-2 = 9
                   display "the folder is not there"
               when state-1 = "9" and state-2 = 21
                   display "the name is that of a folder"
               when other
                   display "another error"
           end-evaluate
           stop run.
```

フォルダー `reports` がなければ `the folder is not there` と表示します。

## 行順ファイルの `WRITE ADVANCING` が拒否される

メッセージは次のように始まります：

```text
not supported: WRITE AFTER ADVANCING for the file F, which is LINE SEQUENTIAL
```

`AFTER ADVANCING`、`BEFORE ADVANCING PAGE`、`BEFORE ADVANCING 0 LINES` がこのファイルにどの制御文字を書くかを述べたマニュアルはありません。古い版はこのファイルの `ADVANCING` をすべて拒否したので、変わったのは `BEFORE ADVANCING` だけです。1 行なら実行し、UNIX の規則ではそれより多くても実行します。行を終え、その後に空行を残します。行数がデータ項目のときは、値が 0 なら、その `WRITE` で実行が終わります。

- UNIX の規則では、`BEFORE ADVANCING` に書き換え、空行を前の行の後に置きます。Object COBOL 4.1 から使えます：

```cobol
       identification division.
       program-id. lines2.
       environment division.
       input-output section.
       file-control.
           select f assign to "list.txt" organization line sequential.
       data division.
       file section.
       fd f.
       01 r             pic x(20).
       procedure division.
       main-paragraph.
           open output f
           move "Title" to r
           write r before advancing 2 lines
           move "first line" to r
           write r
           close f
           stop run.
```

- または受け入れます：`--unspecified UFI042=unguaranteed`。このとき、どのレコードにも行末が付き、`AFTER` は行ごとの x"0A" をレコードの前に、`PAGE` は x"0C" を書きます。このファイルを読むプログラムは、余分な x"0A" ごとに空のレコードを読み、制御文字である x"0C" で拒否されます。

Windows の規則（`platform = "windows"`）では、2 行以上の `BEFORE ADVANCING` も拒否します。行数がデータ項目のときは、その `WRITE` で拒否します。空行が x"0D0A" か x"0A" だけかを述べたマニュアルはありません。

```text
not supported: WRITE BEFORE ADVANCING 2 LINES for the file F, which is LINE SEQUENTIAL
```

`UFI042=unguaranteed` では、空行ごとに x"0D0A" を書きます。または、空行をそれぞれ空白だけのレコードとして書いてください。どちらのプラットフォームでも同じです：

```cobol
           move "Title" to r
           write r
           move spaces to r
           write r
```

COBOL 3.2 以前の方言（`MF:COBOL-3.2` など）では、このファイルの `ADVANCING` をすべて拒否します。そのマニュアルが禁じているからです。空行は、`ADVANCING` を付けずに、空白だけのレコードとして書いてください。メッセージ：

```text
WRITE with ADVANCING is not possible for F: in COBOL 3.2 and earlier a file which is LINE SEQUENTIAL must not have BEFORE or AFTER
```

## `INPUT`、`OUTPUT`、`I-O`、`EXTEND` に対する `USE`

このようなプログラムは設定なしで動きます。`cobaltite.toml` やコマンド行に `URR014` または `URR015` が残っていると、コマンドは止まります：

```text
URR014 is no longer a point, so remove this setting
```

その設定を削除してください。結果は、[開いているファイルの `OPEN`](#開いているファイルの-open-とモードごとの-use) を除いて `unguaranteed` のときと同じです。2 つの点の長い名前（たとえば `unspecified.run.declaratives-after-close-mf`）を使ったときも、同じように知らせます。

## `SORT` と `MERGE` のファイルに対する `USE`

**`USING` や `GIVING` のファイルに `USE` の手続きが必要になると、`SORT` と `MERGE` はそれを実行します。ファイルの名前によるものも、モードによるものも同じです。** 古い版はエラーのところで実行を終え、手続きを実行しませんでした。

次のプログラムは、`in.txt` がなければ `in.txt: status 35` と表示して終わります：

```cobol
       identification division.
       program-id. sorts.
       environment division.
       input-output section.
       file-control.
           select in-file assign to "in.txt"
               organization line sequential file status is file-state.
           select out-file assign to "out.txt"
               organization line sequential.
           select sort-file assign to "sort.tmp".
       data division.
       file section.
       fd in-file.
       01 in-rec        pic x(20).
       fd out-file.
       01 out-rec       pic x(20).
       sd sort-file.
       01 sort-rec      pic x(20).
       working-storage section.
       01 file-state    pic xx.
       procedure division.
       declaratives.
       in-errors section.
           use after error procedure on in-file.
       in-errors-1.
           display "in.txt: status " file-state
           stop run.
       end declaratives.
       main-section section.
       main-paragraph.
           sort sort-file on ascending key sort-rec
               using in-file giving out-file
           display "sorted"
           stop run.
```

`OPEN` や `CLOSE` の失敗では、手続きが戻ると `SORT` は次のファイルへ進みます。エラーになったファイルのレコードは読まれず、書かれもしないので、実行が正常に終わっても**出力にレコードが足りないことがあります**。手続きで状態を表示するだけでは不十分です。`SORT-RETURN` にも現れません。このような `SORT` の後では 0 です。手続きの中で自分の項目に印を付け、文の後で調べてください。

`SORT` を終えるには、手続きの中で `MOVE 16 TO SORT-RETURN` を実行します。すぐにではなく次のレコードで終わり、プログラムは `SORT-RETURN` が 16 のまま文の次へ進みます：

| 手続きの対象のファイル | `SORT` がまだ行うこと |
| --- | --- |
| `USING` のファイルで、次のファイルがある | 次のファイルを開き、最初のレコードを読む。`GIVING` のファイルは開かない |
| `USING` の最後のファイル | `GIVING` の最初のファイルを開く。そのファイルは空になる |
| `GIVING` のファイルで、次のファイルがある | 次のファイルを開く。そのファイルは空になる |
| `GIVING` の最後のファイル | 述べたマニュアルがなく、実行が終わる：`not supported: the end of SORT or MERGE with 16 in SORT-RETURN, which no RELEASE or RETURN is left for`。`--unspecified UFI060=unguaranteed` で受け入れると、文が終わり、16 が残る |

- `INPUT PROCEDURE` が最後の `RELEASE` の後で 16 にしたときも同じように終わり、`GIVING` の最初のファイルは空になります。`OUTPUT PROCEDURE` の最後の `RETURN` の後では、`GIVING` の最後のファイルの後と同じです。
- 次の `SORT` の前に `MOVE 0 TO SORT-RETURN` を実行してください。16 で始まる `SORT` は拒否されます。
- Java への変換は `SORT-RETURN` を拒否します。

`GIVING` のファイルの境界を越える `WRITE`（24、34、9/007）の後は、それ以上書かずにファイルを閉じ、文は先へ進みます。ほかの `READ` や `WRITE` の失敗と、`MERGE` のほかのエラーの後のことを述べたマニュアルはなく、手続きが戻ったところで実行が終わります：

```text
not supported: going on with SORT or MERGE after the USE procedure, as opening IN-FILE failed with the status 35
```

- 上のように手続きの中で実行を終えるか、`SORT` の前にファイルを開いて、あるかどうかを確かめます。
- または受け入れます：`--unspecified UFI043=unguaranteed`。エラーになったファイルの処理はそこで終わり、文はそれまでのレコードで先へ進みます。出力にレコードが足りないことがあります。

## 開いているファイルの `OPEN` と、モードごとの `USE`

開いているファイルを別のモードで `OPEN` すると、状態は 41 です。2 つのモードに当てはまる `USE` の手続きが 1 つだけなら、それを実行します。それぞれのモードに 1 つずつあるときは、どちらを実行するかを述べたマニュアルがないので、そこで実行が終わります。古い版は、ファイルが開いているモードのものを実行し、新しいモードのものは実行しませんでした：

```text
not supported: OPEN OUTPUT of the file F, which is open INPUT, where there is a USE procedure for each of the two modes
```

- 開き直す前にファイルを閉じるか、ファイルを名指す `USE` の手続きを 1 つ書きます。
- または受け入れます：`--unspecified UFI044=unguaranteed`。ファイルが開いているモードの手続きを実行します。

## コンパイルしたプログラムでの、値のない `RELATIVE KEY`

順アクセスでは、`RELATIVE KEY` の項目を設定するのは `READ` と `WRITE` だけで、その前の値は使いません。古い版でコンパイルしたプログラムはこれを読み、項目に `VALUE` がないと `WRITE` がエラー 163 で実行を終えました。今は `cobaltite run` と同じくレコードを書きます。直すところはありません。

## 相対ファイルのレコード 0 の `WRITE` は 9/129

**これについて 24 を調べるプログラムや `INVALID KEY` を使うプログラムは、新しい状態を調べるように直してください。** `RELATIVE KEY` が 0 の `WRITE` は 9/129、相対ファイルのレコード 0（emrunt）になります。バイトは `X"3981"` です。古い版では 24 で、`INVALID KEY` を実行しました。Micro Focus の方言が対象です。

`FILE STATUS` も `USE` の手続きもなければ、実行はこの `WRITE` で終わります。次のプログラムは `there is no record 0` を表示し、`invalid key` は表示しません：

```cobol
       identification division.
       program-id. record0.
       environment division.
       input-output section.
       file-control.
           select out-file assign to "out.dat" organization relative
               access random relative key record-number
               file status is file-state.
       data division.
       file section.
       fd  out-file.
       01  r pic x(4).
       working-storage section.
       01  record-number pic 9(4) value 0.
       01  file-state.
           03  state-1 pic x.
           03  state-2 pic x comp-x.
       procedure division.
           open output out-file
           write r from "aaaa"
               invalid key display "invalid key"
           end-write
           if state-1 = "9" and state-2 = 129
               display "there is no record 0"
           end-if
           close out-file
           stop run.
```

## `OPEN EXTEND` は `NOT OPTIONAL` のファイルを作る

**`OPEN EXTEND` の後に 35 を調べてファイルがないことを知るプログラムは、05 を調べるように直してください。** `NOT OPTIONAL` は `OPEN I-O` にだけ効くので（HRLHLHPDF209）、`EXTEND` は存在しないファイルを作り、状態は 05 です。古い版では 35 で、ファイルを作りませんでした。Micro Focus の方言が対象です。`OPEN I-O` は今までどおり 35 で、`NOOPTIONAL-FILE` では `EXTEND` も 35 です。

ファイルを作りたくないときは、先に `OPEN INPUT` を使います。ファイルがなければ 35 になります。次のプログラムは `the file was not there` を表示します：

```cobol
       identification division.
       program-id. extends.
       environment division.
       input-output section.
       file-control.
           select not optional log-file assign to "log.dat"
               file status is file-state.
       data division.
       file section.
       fd  log-file.
       01  r pic x(4).
       working-storage section.
       01  file-state pic xx.
       procedure division.
           open extend log-file
           if file-state = "05"
               display "the file was not there"
           end-if
           write r from "aaaa"
           close log-file
           stop run.
```

## 実行が終わるファイルの文

これらの文は、古い版の Cobaltite では実行できました。マニュアルに 2 つの結果があるか、結果がないため、既定ではそこで実行を終えます：

| メッセージ | 書き換え方 | 受け入れる場合 |
| --- | --- | --- |
| `not supported: OPEN of the file G (f.dat), which another SELECT of the run unit closed WITH LOCK` | `WITH LOCK` のない `CLOSE` にします | `UFI064=unguaranteed`：以前と同じくファイルを開きます |
| `not supported: REWRITE of the file F, whose length is not that of the record which was read` | レコードの長さを変えません | `UFI067=unguaranteed`：以前と同じ 44 |

設定は `--unspecified <番号>=unguaranteed` です。プロジェクトでは `cobaltite.toml` に書き、`cobaltite run --project . program.cbl` がそれを読みます：

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { UFI067 = "unguaranteed" }
```

**`START WITH SIZE`、`OPEN INPUT REVERSED`、`DELETE FILE` は動きますが、どのページにも書かれていない場合が 3 つあります。** 実行はそこで `UFI065`、`UFI066`、`UFI069` として終わり、`--unspecified` のどのレベルでも受け入れません。古い版は、これらの書き方を使うプログラムをすべて拒否しました。

| メッセージ | 対処 |
| --- | --- |
| `not supported: START of the file F WITH SIZE 3, where the key has 2 bytes` | 長さを 1 からキーの長さまでにします |
| `not supported: READ of the file F, which was opened REVERSED and ends with a part of a record` | `REVERSED` を付けずに読むか、完全なレコードで終わるようにファイルを直します |
| `not supported: DELETE FILE of the file F (f.dat), which another SELECT or another run has open` | 先に、ほかの `SELECT` またはほかの実行でファイルを `CLOSE` します |


## Micro Focus のファイル名

Micro Focus はファイルを開く前に `ASSIGN` の名前をマップします。この節は Object COBOL 4.1（`MF:OC-4.1`）と、そう書いた所では COBOL 3.2（`MF:COBOL-3.2`）についてのものです。後の版には[それぞれの規則](../dialects/compatibility/execution.md#ファイルの環境変数micro-focus)があり、そこでは `"$file1"` は `file1` でも探します。先頭の `$` はマッピングを強制します（Object COBOL 4.1 の fhname の 2.3.5 と、COBOL 3.2 の System Reference の 51 ページ）。`"$file1"` は `dd_file1` か `DD_file1`、次に変数 `$file1` を探します。どれも設定されていなければ `OPEN` は状態 35 になり、ファイルを作らず、`file1` も探しません。先頭の `$` だけが特別で、`x/$y` は `x` だけをマップします。

値に `;` を含む `dd_` 変数はパスのリストです（Object COBOL 4.1 の fhname の 2.3.1）。`OPEN INPUT` と `OPEN I-O` はそのファイルがある最初のパスを選び、`OPEN I-O`、`OPEN OUTPUT`、`OPEN EXTEND` はどのパスにもないファイルを最初のディレクトリに作ります。COBDATA は区切り文字を含むパスには働きません。

`ASSIGN TO EXTERNAL UT-Z` では、最後のハイフンより後の部分が変数名です。`dd_`、`DD_`、次に `$` の変数、次に変数そのものを探します（2.3.2）。`$Z` と `Z` を別のファイルに設定したプログラムは、以前は `Z` のファイルを読みましたが、今は `$Z` のファイルを読みます。`Z` だけのときは変わりません。

`OPEN` のときに、ファイルを作る前に次の場合は拒否されます。メッセージは次のとおりです。`file1` だけが設定された `$file1`、`$` だけまたは `$dir/file1`、パイプか `&` を含む `$` の値（Object COBOL 4.1 では `;` も）、COBDATA があるときのリスト中の区切りのないパス、`;` で終わりファイルがその要素を除いた名前にあるリストです：

```text
not supported: the file $F, with $, as F is set: 2.3.5 of fhname (Object COBOL 4.1) searches for the environment variable dd_F then "$F" and does not search for F, while later pages look for F (HHFLCHNAME06, mgfile)
not supported: the file $, with $ before what is no one file name: 2.3.5 of fhname (Object COBOL 4.1) tells of $ before a file name, as "$file1", which 2.3 takes as one element, and no page tells what $ before a separator or alone does
not supported: the file $F, whose environment variable dd_F is a;b: forcing the mapping with $ "is supported only when mapping is to a file-name. It is not supported to a directory path list, pipes or to split index and data-names" (2.3.5 of fhname, Object COBOL 4.1)
not supported: the file F, whose environment variable has several paths, a;b, of which a has no separator, while COBDATA is set: the pages do not tell whether COBDATA applies to the paths of a list (2.3.1, 2.3.7 of fhname (Object COBOL 4.1); BKFHFHNAMES009, HRENRHENVV01)
not supported: the file DIR/f.txt, which is in none of the paths a/f.txt;b/f.txt, but is f.txt: the list ends with an empty entry, as "dd_dir=/a/b;/c/d;" does, and the page does not tell whether it stands for the current directory (2.3.1 of fhname, Object COBOL 4.1; BKFHFHNAMES009)
```

Java は COBOL 3.2 を翻訳しません。`MF:COBOL-3.2` のファイルはプログラムの翻訳時に拒否されます。

規則ファイルは UNIX のプラットフォームを与えます。`DIR/f.txt` の区切り文字に必要です。例には `$` のファイル、2 番目のパスにあるリストのファイル、最初のパスに作られるリストのファイル、変数のない `$` のファイル、EXTERNAL の `$Z` があります。`dd: 00`、`ONE`、`list: 00`、`TWO`、`made`、`none: 35`、`ext: 00`、`DOL` を表示し、`NEW` を書いた `a/g.txt` を作ります：

```cobol
       identification division.
       program-id. mfnames.
       environment division.
       input-output section.
       file-control.
           select from-dd assign to "$FILE1"
               organization line sequential file status state.
           select from-list assign to "DIR/f.txt"
               organization line sequential file status state.
           select made-list assign to "DIR/g.txt"
               organization line sequential file status state.
           select missing assign to "$NONE"
               organization line sequential file status state.
           select from-external assign to external ut-Z
               organization line sequential file status state.
       data division.
       file section.
       fd  from-dd.
       01  rec-dd pic x(3).
       fd  from-list.
       01  rec-list pic x(3).
       fd  made-list.
       01  rec-made pic x(3).
       fd  missing.
       01  rec-missing pic x(3).
       fd  from-external.
       01  rec-external pic x(3).
       working-storage section.
       01  state pic xx.
       procedure division.
           open input from-dd
           display "dd: " state
           if state = "00"
               read from-dd
               display rec-dd
               close from-dd
           end-if
           open input from-list
           display "list: " state
           if state = "00"
               read from-list
               display rec-list
               close from-list
           end-if
           open output made-list
           display "made"
           if state = "00" or state = "05"
               move "NEW" to rec-made
               write rec-made
               close made-list
           end-if
           open input missing
           display "none: " state
           open input from-external
           display "ext: " state
           if state = "00"
               read from-external
               display rec-external
               close from-external
           end-if
           stop run.
```

```toml
format = 1
name = 'unix-mf'
extends = ['MF']
platform = 'unix'
```

```sh
mkdir -p a b
printf 'ONE\n' > f1.txt
printf 'TWO\n' > b/f.txt
printf 'DOL\n' > dol.txt
printf 'LIT\n' > lit.txt
env dd_FILE1=f1.txt dd_DIR='a;b;' Z=lit.txt '$Z=dol.txt' \
    cobaltite run --rules unix-mf.toml --dialect MF:OC-4.1 mfnames.cbl
```

## `ADVANCING` のある `WRITE` とない `WRITE` が混在する帳票

**ディスク上のレコード順ファイルでは、`ADVANCING` のない `WRITE` はレコード領域だけを書きます。同じファイルのほかの `WRITE` にこの句があっても同じです。** `AFTER ADVANCING 1 LINE` と同じになるのはプリンターに対してだけです（HRLHLHPDFC0E）。ほかのファイルに入る制御文字は `ADVANCING` のものだけです（COBOL for UNIX 5.0 の system-reference-2-54）。

- 影響を受けるもの：Micro Focus の方言で、一つのファイルに両方の `WRITE` で書くプログラム。例えば、見出しは `AFTER ADVANCING PAGE`、明細行はこの句なしの場合です。ファイルはディスク上にあり、レコードは固定形式です。`LINE SEQUENTIAL` ではなく、`LINAGE` がなく、`PRINTER` にも `LINE ADVANCING FILE` にも割り当てられていません。`check` と `lint` は、該当する `WRITE` をそれぞれ [`FIL003`](#どの-write-か) で示します。
- これも影響を受けます：この句のある `WRITE` が一度も実行されないファイル。レコードだけが入ります。
- 影響を受けないもの：すべての `WRITE` にこの句があるか、どれにもないファイル。可変形式のファイル（`RECORDING MODE V`、`RECORD VARYING`、`"F"` 以外の `RECMODE`、`RECORDING MODE F` のない `OCCURS DEPENDING ON`）。EBCDIC のデータ。装置、プロセス、`LPT1` と `LPT2`。ほかの方言。

```cobol
       identification division.
       program-id. mixed.
       environment division.
       input-output section.
       file-control.
           select f assign to "report.txt".
       data division.
       file section.
       fd f.
       01 r             pic x(8).
       procedure division.
       main-paragraph.
           open output f
           move "Heading" to r
           write r after advancing page
           move "line 1" to r
           write r
           move "line 2" to r
           write r
           close f
           stop run.
```

| `report.txt` | バイト。`<FF>` は x"0C"、`<LF>` は x"0A"、`<CR>` は x"0D" |
| --- | --- |
| 古い版 | `<FF>Heading <LF>line 1  <LF>line 2  <LF>` |
| 現在 | `<FF>Heading line 1  line 2  <LF>` |

- ファイルの最も長いレコードより短いレコードの後には、レコード領域の残りが続きます。そこに別の内容があるなら、先に領域へ空白を移してください。残りの部分に値を与えた文がなくても、そのまま書きます。それを知らせるメッセージはまだありません。
- このファイルをレコード単位で読むプログラムが完全なレコードを得るのは、この句のある最初の `WRITE` までです。
- この句が書くバイトを一つずつ述べたマニュアルはなく、最後の `AFTER` の後の `CLOSE` での `<LF>` も同じです。どちらも古い版と同じです。
- この句を付けて書くレコードは、古い版と同じく自身の長さのままです。固定長のレコードでは "the entire record area is written to the file"（HRLHLHPDFC0E）ですが、今のところはこちらの選択であり、まだ変えていません。このレコードがレコード領域より短いと、ファイルには二つの長さのレコードができます。

### どの WRITE か

**このようなファイルで句のない `WRITE` を、`cobaltite check` は注記で、`cobaltite lint` は警告で、一つずつ [`FIL003`](lint.md#ルール) として示します。** `check` の終了コードは変わりません。`lint` は 1 で終わります。上のプログラムに対して `check --dialect MF mixed.cbl` は次を出します：

```text
mixed.cbl:17:12: remark: WRITE of r without ADVANCING, while other WRITEs of the file F have it: if the file is on disk, the record area is written alone, without a new line (HRLHLHPDFC0E, system-reference-2-54); to keep the lines apart, write the phrase in every WRITE of the file, all with AFTER or all with BEFORE, as AFTER ADVANCING 1 LINE; for a file which is printed, LINE ADVANCING FILE before the name in ASSIGN gives other bytes (docs/using/files.md) [FIL003]
mixed.cbl:19:12: remark: WRITE of r without ADVANCING, while other WRITEs of the file F have it: if the file is on disk, the record area is written alone, without a new line (HRLHLHPDFC0E, system-reference-2-54); to keep the lines apart, write the phrase in every WRITE of the file, all with AFTER or all with BEFORE, as AFTER ADVANCING 1 LINE; for a file which is printed, LINE ADVANCING FILE before the name in ASSIGN gives other bytes (docs/using/files.md) [FIL003]
```

- 実行時にしか分からないファイル名（項目の中の名前や `dd_` が対応付ける名前など）は、ディスク上のファイルとして扱います。装置、`LPT1`、`LPT2`、プロセスだとソースから分かる名前は示しません。
- 示さないもの：句のある `WRITE` とない `WRITE` が別々のソース ファイルにある `EXTERNAL` ファイル。`check` と `lint` は一度に一つのソースだけを見ます。
- 同じ理由で、別のソース ファイルのプログラムが `EXTERNAL` ファイルを可変形式（`RECORDING MODE V` など）で記述している場合は、結果が変わっていなくても示します。実行がそのファイルに書くときは、句のないレコードは今もそれぞれ新しい行に入ります（`UFI052`）。
- レコードを続けて書くつもりなら、`lint` で止めます。`WRITE` の前にコメント `*> cobaltite-lint: allow-next FIL003` を書くか、`allow-file FIL003` または `--rule FIL003=off` を使います。

**対処：** 各レコードを 1 行ずつにしたい場合：

- すべての `WRITE` にこの句を書きます。すべてを `AFTER` にするか、すべてを `BEFORE` にします。`AFTER ADVANCING 1 LINE` と `BEFORE ADVANCING 1 LINE` を混ぜると、二つのレコードが同じ行に入ります。ファイルは古い版が書いたものと同じ `<FF>Heading <LF>line 1  <LF>line 2  <LF>` になります：

```cobol
           write r after advancing 1 line
```

- または、印刷するファイルなら、プリンターのファイルにします。この句のない `WRITE` は新しい行を始めます。ファイルは `<CR><FF>Heading<CR><LF>line 1<CR><LF>line 2<CR>` で、レコードの末尾の空白はありません：

```cobol
           select f assign to line advancing file "report.txt".
```

複数のプログラムの `EXTERNAL` ファイルについては、[コンパイルしたプログラム](compiled.md#external-のファイルと-advancing)を参照してください。
