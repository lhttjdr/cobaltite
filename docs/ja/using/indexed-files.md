# 索引ファイルとそのキー（Micro Focus）

索引ファイルを作成したときと違うキーをプログラムが書いている場合に、`OPEN` がどうなるか。また、その違いを見つけられるように既存のファイルを作り直す方法。

関連：[互換性](../dialects/compatibility/README.md) · [Java が書いた索引ファイル](java-files.md) · [マニュアルが定めていない動作](../unspecified-behaviour.md) · [すべての文書](../README.md)

**Micro Focus のプログラムが作成する索引ファイルは、キーの記録で始まります。違うキーで開くプログラムのファイル状態は 39 です（HRLHLPDF613U907、HRCDRHCDIR3Z）。この記録がないファイルはそのまま読み、キーの違いは、レコードがキーと矛盾するときだけ見つかります。**

- 記録はファイルを作成するときに書きます。`OPEN OUTPUT`、`GIVING` 付きの `SORT` と `MERGE`、存在しない `OPTIONAL` ファイルの `OPEN I-O` と `EXTEND` です。
- **既存のファイルが記録付きのファイルに変わることはありません**。`OPEN I-O` や `EXTEND` でも同じです。したがって、ファイルを作り直すまで、以下のことは起こりません。
- `run`、コンパイルしたプログラム、Java に変換したプログラムは、同じファイルを読み書きします。
- ほかの方言のプログラムが作成するファイルには記録がありません。記録付きのファイルは読むことができ、記録を保ちます。
- 最初の行が `cobaltite indexed file 2`（[`SUPPRESS`](sparse-keys.md) のあるキーがあれば `cobaltite indexed file 3`、複数の部分からなるキーがあれば `cobaltite indexed file 4`）なら、記録付きのファイルです。`head -c 24 <ファイル>` で確認できます。

## 影響を受けるプログラム

次のプログラムは、記録付きのファイルと記録のないファイルで結果が違います。

| プログラム | 記録のないファイル | 記録付きのファイル | 対処 |
| --- | --- | --- | --- |
| キーが少ない、または多い、キーの位置や長さが違う、あるキーの `DUPLICATES` か `SUPPRESS` がファイルとプログラムの一方にだけある | `OPEN` は 00、2 つのレコードがキーと矛盾するときは 39 | 39 | すべてのキーをファイルのとおりに書く。キーが少ないだけなら `NOKEYCHECK` でもよい。ファイルにないキーを書いた場合はリリースによって違う：[下記](#nokeycheck) |
| 固定のレコード長が違う | ファイルの長さがその倍数なら 00 | 39 | ファイルのレコード長にする |
| 長さの異なるレコードで、最短または最長の長さが違う | 00 | 拒否：`UFI045` | ファイルの長さにするか、この点を受け入れる |
| Micro Focus、IBM、ISO のプログラムで、`ORGANIZATION SEQUENTIAL` または `RELATIVE` として読む | `SEQUENTIAL`：各レコード | 39 | `INDEXED` と `ACCESS SEQUENTIAL` で開く |
| `LINE SEQUENTIAL` として読む | 内容を行として読む | Micro Focus：拒否、`UFI046`。IBM と ISO：39 | 同上 |
| `NOKEYCHECK` があり、レコードキーが違う | 00、レコードがキーと矛盾するときは拒否 | 00、レコードキーを書かずに使う最初の文で拒否：`URR055` | ファイルのレコードキーを書く |
| `NOKEYCHECK` があり、ファイルにない副キーがある | 00、そのキーの `READ` はレコードを見つける | そのキーを書いた `READ` または `START` で 39。Object COBOL 4.1、Net Express 3、Server Express 2.0 では `OPEN` で 39 | 副キーをファイルのとおりに書くか、そのキーのあるプログラムでファイルを作り直す |
| COBOL 3.2 のプログラムで、`isam_open_key_check=FALSE`（既定値）でキーが違う | 00、レコードがキーと矛盾するときは拒否 | 拒否：`URR054` | すべてのキーを書くか、`TRUE` にして 39 を得る |
| IBM または ISO のプログラムで、キーまたはレコード長が違う | 00、レコードがキーと矛盾するときは 39 | 39 | ファイルのキーを書く |
| GnuCOBOL のプログラムで、キーまたはレコード長が違う | 同上 | 拒否：`UFI047` | 同上 |
| GnuCOBOL のプログラムで、`SEQUENTIAL` または `LINE SEQUENTIAL` として開く | 各レコード、または内容を行として読む | 拒否：`UFI049`。`measured` では cobc 3.2 と同じく、先頭のヘッダーを含むバイトを読む | `INDEXED` と `ACCESS SEQUENTIAL` で開く |
| GnuCOBOL のプログラムで、`RELATIVE` として開く | 39 | 拒否：`UFI047` | 同上 |
| 2 つの実行が違うキーで同時に開く | 終了コード 3、`the two do not describe its records in the same way` | 2 つ目は 39 | 両方に同じキーを書く |

- 副キーの順序だけが違う場合、名前が違う場合、同じ位置のキーの項類が違う場合は、同じキーです。`OPEN` は 00 になります。
- `FILE STATUS` の項目がなければ、39 で実行は `opening F (f.dat) failed with the status 39` を出して終わります。
- **ファイルのバイトを直接読むもの**、たとえば期待するファイルとの比較、ほかの製品のツール、`CBL_READ_FILE` は、先頭でこの記録を見つけます。そのようなツールには、索引ファイルとして読むプログラムで書いた順ファイルの写しを渡してください。
- **古い版の Cobaltite と、それが変換したクラス**はこの記録を知りません。索引ファイルとして開くと 39 になります。順ファイルとして開くと、メッセージなしで記録をデータとして読みます。1 つのファイルを使うプログラムはすべて同じ版にし、Java へは変換し直してください。
- 記録が途中で切れているか、正しくありえないファイルは、Micro Focus のプログラムでは 9/041、`X"3929"`、「索引ファイルの破損」になります。IBM または ISO のプログラムでは 39 になり、GnuCOBOL のプログラムは拒否されます（`UFI047`）。作り直すか、バックアップを使ってください。

プログラムまたはオプションに `KEYCHECK` が書いてあると、記録のないファイルの `OPEN` は、求められた検査ができないことを一度だけ知らせます。

```text
warning: the keys of F (f.dat) cannot be checked, as KEYCHECK asks (HRCDRHCDIR3Z): the file does not have the record of its keys, which one has that a program of Micro Focus makes here with OPEN OUTPUT: docs/using/indexed-files.md
```

## `NOKEYCHECK`

`NOKEYCHECK` のプログラムは、ファイルと違うキーを書けます。ファイルのキーはそのままです。`WRITE` は、プログラムが書いていないキーの順序と一意性も保ちます。

- ファイルにないキーを `READ` または `START` の `KEY` に書くと 39 になります（HRCDRHCDIR3Z）。
- Object COBOL 4.1、Net Express 3、Server Express 2.0 では、検査しないのはキーの数だけです。ファイルにないキーは `OPEN` で 39 になります。そのため、キーの位置や長さが違う場合、これらのリリースでは `NOKEYCHECK` は役に立ちません。キーをファイルのとおりに書いてください。副キーなら書かなくてもかまいません。

## ファイル ハンドラー構成ファイル

`extfh.cfg` には `IDXFORMAT` と `KEYCHECK` を書けます。どちらも指令でもあります。Server Express と Net Express（レベル 11 と 12 を含む）では**ファイルが指令より優先し**、Enterprise Developer 2.1（レベル 16）以降ではプログラムの `IDXFORMAT` が優先します。書いた `KEYCHECK=ON` と `NOKEYCHECK` のどちらに従うかは、前の 2 つだけで決まっています。

| プログラム | 以前 | 現在 | 対処 |
| --- | --- | --- | --- |
| Server Express、Net Express：`IDXFORMAT"0"`、`IDXFORMAT"8"`、`FILETYPE"0"` のどれかがあり、`extfh.cfg` には別の形式がある | 指令に従って実行 | 開始時に拒否、終了コード 3 | `extfh.cfg` から `IDXFORMAT` を取り除くか、`0` か `8` にする |
| Object COBOL 4.1：同じ場合で、指令が `IDXFORMAT"0"` | 同上 | 開始時に拒否 | 同上、またはプログラムで `IDXFORMAT"8"` を使う |
| COBOL 3.2 以前、レベル 13 から 15：同じ場合 | 同上 | 開始時に拒否：`UFI050` | 同上、または指令に従う `--unspecified UFI050=unguaranteed` を使う |
| Server Express、Net Express：`NOKEYCHECK` があり、`extfh.cfg` の `[XFH-DEFAULT]` の下に `KEYCHECK=ON` がある | 違うキー：00 | 違うキー：`OPEN` で 39 | その行を取り除くか、ファイルのキーを書く |
| 同じ行がファイルやフォルダーのタグの下にある | 違うキー：00 | 開始時に拒否 | 同上 |
| Visual COBOL と Enterprise Developer を含む、その他のすべてのリリース：`NOKEYCHECK` があり、`extfh.cfg` のどれかのタグの下に `KEYCHECK=ON` がある | 違うキー：00 | 開始時に拒否：`UFI051` | `ON` はデフォルトなので、`extfh.cfg` から `KEYCHECK` を取り除く。または指令に従う `--unspecified UFI051=unguaranteed` を使う |

対象は、索引ファイルを開く文のあるプログラムだけです。`run`、コンパイルしたプログラム、Java の動作は同じです。

**古い版の Cobaltite で Java に翻訳したプログラム**はこれらの項目を無視します。翻訳し直してください。その後は、`extfh.cfg` に次のものがあると、`run` と同じように開始時に停止します。Java のコードから `main` を通さずに起動したときも同じです。

- `0` と `8` 以外の形式（指令のないプログラムでも同じ）、`KEYCHECK=OFF`、無効な値：その行を削除するか、`IDXFORMAT=8`、`KEYCHECK=ON` と書く
- 最初のタグより前のオプション：`[XFH-DEFAULT]` などのタグの下に移す
- 小文字で書いたこの 2 つの名前：大文字で書く
- `]` のないタグ：`[名前]` と書く
- タグでもオプションでもない行（コメントなど）と、UTF-8 でないファイル：その行を削除し、ファイルを UTF-8 で保存する

たとえば `--dialect MF:SX-4.0-SP2` では、`$set idxformat"0"` のあるプログラムは、次の `extfh.cfg` があると

```ini
[XFH-DEFAULT]
IDXFORMAT=3
```

最初の文の前に止まります：`not supported: opening FA, an indexed file, as the file handler configuration file extfh.cfg has IDXFORMAT=3 under [XFH-DEFAULT]`。メッセージの終わりは `the file wins over the directive IDXFORMAT, which the program has (mgdirs of Server Express). Take IDXFORMAT out of the file, or set it to 0 or 8` です。

## `IDXFORMAT"21"` と `FILETYPE"21"`

2.2 Update 2 から、どちらかを持つプログラムを実行できます。索引ファイルは指令がないときと同じで、RM/COBOL のファイルではありません。エラー出力がファイルごとに一度知らせます。RM/COBOL の印があるファイルは拒否し、そのまま残します。`FILETYPE"21"` では、すべてのファイルの状態が RM/COBOL のものになります：[RM/COBOL 向けのファイル](rm-files.md)。

## 既存のファイルを作り直す

1. 次のようなプログラムでファイルを複写します。**どちらのファイルにも、副キーを含めてプログラムのすべてのキーを書きます**。新しいファイルが記録するのは、このプログラムが書いたキーです。
2. 古いファイルを新しいファイルに置き換えます。

```cobol
       identification division.
       program-id. renew.
       environment division.
       input-output section.
       file-control.
           select old-file assign to "old.dat"
               organization indexed access dynamic
               record key old-key
               alternate record key old-name with duplicates.
           select new-file assign to "new.dat"
               organization indexed access dynamic
               record key new-key
               alternate record key new-name with duplicates.
       data division.
       file section.
       fd old-file.
       01 old-record.
          03 old-key      pic x(2).
          03 old-name     pic x(2).
          03 filler       pic x(2).
       fd new-file.
       01 new-record.
          03 new-key      pic x(2).
          03 new-name     pic x(2).
          03 filler       pic x(2).
       working-storage section.
       01 at-end          pic x value "n".
       procedure division.
           open input old-file output new-file
           move low-values to old-name
           start old-file key >= old-name
               invalid key move "y" to at-end
           end-start
           if at-end = "n"
               read old-file next at end move "y" to at-end end-read
           end-if
           perform until at-end = "y"
               write new-record from old-record
               read old-file next at end move "y" to at-end end-read
           end-perform
           close old-file new-file
           goback.
```

- **副キーがない場合**：二つの `alternate record key`、`start` 文、最初の `read` を囲む `if` を取り除きます。
- **`DUPLICATES` 付きの副キーが 1 つの場合**：古いファイルをそのキー（ここでは `old-name`）で読みます。同じ値のレコードは書かれた順のまま残ります。
- **`DUPLICATES` 付きの副キーが 2 つ以上の場合**：すべてのキーで重複レコードの順序をいつも保つような複写の順はありません。順序が大切なキーで読んでください。2 つ以上のキーで大切なら、記録のないファイルのまま使ってください。

## 2 つ目の名前があるファイル（ハード リンク）

UNIX では、相対ファイルと索引ファイルのすべての名前が、`CLOSE` の書いた内容になります（HRLHLHPDFA07：`OPEN` の表はファイルについてのものです）。

| | 旧 | 新 |
| --- | --- | --- |
| プログラムが 1 つの名前でファイルを変更する | もう一方の名前には古いレコードが残る | 両方の名前に変更が反映される |
| 2 つの実行が別々の名前で開く | 両方が開き、互いの変更を失う | 2 つ目の状態は 9/065 |
| 同じ場合で、両方に `LOCK MODE`、`SHARING`、`AUTOLOCK` がある | 同上 | 2 つ目の `OPEN` を拒否する。両方のプログラムで同じ名前を使う |

対処：ハード リンクはバックアップになりません。本当のコピーを作ってください（`ln` や `cp -l` ではなく `cp`）。詳しくは[実行の説明](../dialects/compatibility/execution.md)を参照してください。

## 最後まで書かれなかったファイル

`CLOSE` は、次の 2 つの場合に相対ファイルや索引ファイルを新しいファイルとしてではなく元の場所に書きます。ファイルに 2 つ目の名前（ハード リンク）がある場合と、プログラムがそのフォルダーにファイルを作れない場合です。その途中で実行が強制終了されるかディスクが失敗すると、ファイルには古い内容と新しい内容が混ざります。その後の `OPEN` は、どの方言でもプログラムを停止させます。

```text
not supported: OPEN INPUT of the file F (data): a run was broken off while it wrote the file where it is, or is writing it now, so it can have parts of its old and its new content; the file was not opened. All of the new content is in /data/data.4711.whole. Copy that over the file (cp /data/data.4711.whole data, which keeps other names of the file), or delete /data/data.4711.whole to go on with the file as it is
```

- **その実行の変更を採用する**：メッセージのとおり、`cp` で控えをファイルに上書きします。`mv` は使わないでください。ファイルのほかの名前に壊れた内容が残ります。控えは次の `OPEN` が削除します。
- **今のファイルのまま続ける**：控えを削除します。ファイルは壊れている可能性があります。
- 控えはファイルの隣にあります。フォルダーにプログラムが書けない場合は `/var/tmp` にあります。読めるのはプログラムを実行したユーザーだけです。
- `/var/tmp` の控えは早めに使うか削除してください。多くのシステムは、そこの古いファイルを自動的に削除します（systemd では 30 日後）。控えがなくなるとこのメッセージも出なくなり、壊れたファイルが何の知らせもなく開かれます。
- ほかのユーザーは、`/var/tmp` のファイルで `OPEN` を妨げることができます。そのときのメッセージはそのユーザーを示し、`not from that of this run, root or the owner of the file, and everybody can make files in /var/tmp` と伝えます。ファイルに何かを上書きする前に、そのユーザーに確認してください。複数の名前を持つデータ ファイルは、プログラムが書けるフォルダーに置いてください。控えがファイルの隣にできます。

| | 旧 | 新 |
| --- | --- | --- |
| 書けないフォルダーのファイルで、`CLOSE` が中断された | 開けるが、レコードが欠けるか混ざる、または 9/041 | このメッセージで拒否 |

控えを作れない場合は、ファイルを書く前に警告を出します：`is written where it is; if that is broken off, it has parts of its old and its new content`。

異なるコンテナーの実行、`PrivateTmp` を使うサービス、NFS でファイルを共有するホストには、共通の `/var/tmp` がありません。ファイルの別々の名前では互いを見つけられないので、そこでは同じ名前を使ってください。
