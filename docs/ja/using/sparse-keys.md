# 副キーの抑制される値（Micro Focus）

`ALTERNATE RECORD KEY` の `SUPPRESS` の動作と、これを持つプログラムが `UFI057`、`UFI058` で止まる理由です。

関連：[これらの点](../unspecified-behaviour.md) · [索引ファイルとそのキー](indexed-files.md) · [すべての文書](../README.md)

**副キーが抑制する文字だけからなるレコードは、保存されますが、そのキーの索引には入りません（fhmisc）。** `run`、コンパイルしたプログラム、Java のどれでも同じです。

- `WRITE` はレコードを保存し、レコードキーによる `READ` はそれを見つけます。
- ほかのレコードも抑制される値を持つとき、`WRITE` と `REWRITE` の状態は 02 ではなく 00 です。索引に重複がないためです。
- 抑制される値による `READ` と、`=` の `START` は何も見つけません：`INVALID KEY`、状態 23。
- 副キーによる `READ NEXT` と `READ PREVIOUS` は、これらのレコードを飛ばします。
- `REWRITE` で抑制される値に変えるとレコードは索引から外れ、その値からほかの値に変えると索引に入ります。
- 一部の位置だけにその文字があるキーは索引に入ります。

最初の規則はマニュアルのものです。ほかはそこから導いたもので、明記したページはありません。

## プログラムが止まる場合

| プログラム | 結果 | 対処 |
| --- | --- | --- |
| `ALL "AB"` のように異なる文字からなる値を抑制する、またはキーに DBCS 文字がある | 実行の前に、どのレベルでも拒否：`UFI057` | 1 文字にする。`ALL "AA"` のように同じ文字をキー全体に繰り返したものも 1 文字と同じ |
| そのキーに `DUPLICATES` がない | 実行の前に、どのレベルでも拒否：`UFI058` | 2 つのレコードが同じ値を持ってよければ `WITH DUPLICATES` を書く |
| `RECORD KEY` に `SUPPRESS` がある | 実行の前に拒否 | 取り除く。対象は副キーだけ |

`SUPPRESS` はキーの一部です。これを持つプログラムが作ったファイルを、持たないプログラムが開くと 39 になります。逆も同じです。このようなファイルの最初の行は `cobaltite indexed file 3` で、古い版の Cobaltite は拒否します。

古い版の Cobaltite は `SUPPRESS` のあるプログラムをすべて拒否していたので、これまで動いていたプログラムに影響はありません。

## 例

```cobol
       identification division.
       program-id. sparse.
       environment division.
       input-output section.
       file-control.
           select customers assign to "f.dat"
             organization is indexed access is dynamic
             record key is c-number
             alternate record key is c-phone
               with duplicates suppress when spaces
             file status is c-status.
       data division.
       file section.
       fd customers.
       01 customer.
          03 c-number   pic x(2).
          03 c-phone    pic x(4).
       working-storage section.
       01 c-status      pic xx.
       procedure division.
       main-paragraph.
           open output customers
           move "01" to c-number move spaces to c-phone
           write customer
           move "02" to c-number move "5511" to c-phone
           write customer
           move "03" to c-number move spaces to c-phone
           write customer
           close customers
           open input customers
           move low-values to c-phone
           start customers key is > c-phone
           perform until c-status = "10"
             read customers next record
               not at end display c-number
             end-read
           end-perform
           move spaces to c-phone
           read customers key is c-phone
             invalid key display c-status
           end-read
           move "01" to c-number
           read customers key is c-number
             not invalid key display c-number
           end-read
           close customers
           goback.
```

電話番号のない顧客が 2 人います。`c-phone` の索引にあるただ 1 人の顧客、空白による `READ` の状態、番号で見つけた最初の顧客を表示します：

```sh
cobaltite run --dialect MF sparse.cbl
```

```text
02
23
01
```
