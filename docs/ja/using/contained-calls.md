# プロジェクトの一覧での、内側のプログラムの呼び出し

プログラムが別のプログラムに含まれるとき、`cobaltite export` と `cobaltite find` が `CALL` に対してどのプログラムを示すか、またその CSV を読むツールで何を直すか。

関連：[各表の列](../dialects/compatibility/README.md#プロジェクトの書き出しとその中での検索) · [CALL が見つけるプログラム](program-names.md) · [上書きされるファイル](written-files.md) · [すべての文書](../README.md)

**一覧は `CALL` ごとに、`cobaltite run` が見つけるプログラムを示します。含まれているプログラムには、そのファイルの中から、名前の有効範囲に従ってだけ届きます**（HRLHLHCLANU008、HRLHLHPDF804）。影響があるのは、プロジェクトのソースに別のプログラムに含まれるプログラムがある場合と、`calls.csv`、`call-graph.csv`、`find` の出力を読むツールがある場合です。

## 何が変わるか

| 該当するもの | 以前のバージョン | 現在 | すること |
| --- | --- | --- | --- |
| `calls.csv`、`call-graph.csv`、または `find callers`、`find callees`、`find unresolved` の出力を読むツール | 9 列、`call-graph.csv` は 4 列 | 後ろに 2 列増える：`within` と `caller within` | 列を名前で、または以前の列を位置で取るなら不要。列数を固定しているなら 2 列加える |
| `find path` の出力を読むツール | 4 列 | 後ろに 1 列増える：`within` | 同じく、1 列加える |
| 同じプログラムに含まれるプログラムの `CALL` | `found` は空で、呼び出しは `external.csv` にあった | `found` にファイルがあり、呼び出しは `external.csv` にない | 不要 |
| 上と同じで、別のファイルに同じ名前の独立したプログラムがある | `found` は独立したプログラムのファイルだった | `found` はその `CALL` があるファイル | 不要 |
| 別の場所に含まれるプログラムだけが持つ名前の `CALL` | `find path` はそのプログラムを通っていた | どのプログラムにも届かないので、それを通る連鎖はない。`find path` が終了ステータス 1 で終わることがある | その呼び出しがそのプログラムのためのものなら、プログラムを独立したファイルにする |
| 含まれているプログラムの `ENTRY` の、外からの `CALL` | `found` に `ENTRY` のファイルがあった | `found` は空で、呼び出しは `external.csv` にある。`ENTRY` には、そのプログラムに届くところからだけ届く。`cobaltite run` はそのようなソースを拒否する（HRLHLHPDF902） | `ENTRY` を別のプログラムに含まれないプログラムへ移す |
| 別のプログラムに含まれる同じ名前の複数のプログラム | `call-graph.csv` では 1 行 | それぞれに 1 行 | 以前の数が必要なら、`caller` と `callee` が同じ行の `calls` を合計する |
| `PROGRAM-ID` の定数の末尾に空白があるプログラム（例：`"Inner "`） | `CALL "INNER"` の `found` は空だった。`check` は引数について何も示さず、`analyze` のグラフには辺がなかった | `cobaltite run` が見つけるとおり、`found` にファイルがある。`check` は引数を比べ、グラフには辺がある | `check` が引数を指摘したら直す |
| 以前のバージョンが `export -o` で書いたフォルダ | – | 表は上書きされる | 不要 |
| このバージョンが書いたフォルダ | – | 以前のバージョンは拒否する：`this file is not from cobaltite, or was changed since` | 以前のバージョンには別のフォルダを指定する |
| デスクトップアプリケーションまたは言語サーバーで開くプロジェクト | 定義へ移動すると、その `CALL` が届かない内側のプログラムに着くことがあった。同じ名前の内側のプログラムがあると、デスクトップアプリケーションでの実行に独立したプログラムのファイルが欠けることがあった | どちらも名前の有効範囲に従う | 不要 |

## 例

`MAIN.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL 'OUTER'.
           CALL 'INNER'.
           STOP RUN.
```

`OUTER.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER.
       PROCEDURE DIVISION.
           CALL 'INNER'.
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       PROCEDURE DIVISION.
           DISPLAY 'INNER'.
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM OUTER.
```

```
cobaltite find callers INNER --project .
```

```
file,line,caller,callee,kind,name,found,unknown,known,within,caller within
MAIN.cbl,5,MAIN,INNER,static,'INNER',,,yes,,
OUTER.cbl,4,OUTER,INNER,static,'INNER',OUTER.cbl,,yes,OUTER,
```

- **`within`** は、呼び出されるプログラムを含むプログラムです。`OUTER`、2 段下なら `OUTER/MID` です。別のプログラムに含まれないプログラムと、どれにも届かない場合は空です。
- **`caller within`** は、同じ書き方で呼び出し元を含むものを示します。メソッドではクラスです。
- **`MAIN` の呼び出しはどのプログラムにも届きません。** `found` は空で、呼び出しは `external.csv` にあります。プロジェクトにないプログラムと同じです。名前はわかっているので `known` は `yes` です。`cobaltite run` はそこで `there is no program "INNER"` と表示して止まります。

## 複数のプログラムのうち一つを指定する

**`OUTER/INNER` は `OUTER` の直下にある `INNER` です。`INNER` だけなら、その名前のすべてのプログラムです。** これは `find callers`、`find callees`、`find path`、`find copybooks` に当てはまります。

- **それを含むプログラムをすべて書く必要があります。** `OUTER` の中の `MID` の中の `INNER` は `OUTER/MID/INNER` です。`OUTER/INNER` や `MID/INNER` では最初の行だけが表示され、終了ステータスは 0 です。
- **`AS` の後の名前が有効です。** `CALL` と同じで、`PROGRAM-ID. OUTER AS "XX"` なら `XX/INNER` であり、`OUTER/INNER` では最初の行だけが表示されます。メソッドではクラスだけの `CLS/M` なので、クラスオブジェクトのメソッドとインスタンスの同名のメソッドは区別できません。`analyze` のグラフの id はこれとは違います。
- `A/B` は、`PROGRAM-ID. "A/B"` のように名前そのものがそうであるプログラムも指します。

```
cobaltite find path MAIN OUTER/INNER --project .
```

```
step,program,file,line,within
1,MAIN,MAIN.cbl,4,
2,OUTER,OUTER.cbl,4,
3,INNER,,,OUTER
```

`MAIN` に `OUTER` の `CALL` がなければ連鎖はなく、終了ステータスは 1 です：

```
No calls which are known lead from MAIN to INNER.
```

## 一覧からわからないこと

- **GnuCOBOL は、含まれているプログラムを書かれたとおりの大文字と小文字でだけ見つけます。** 同じプログラムの中の `INNER` に対する `CALL 'inner'` では、`run` は見つけませんが、`found` にはファイルがあります。まだ対応していません：名前は大文字にして比べています。
- **Micro Focus の `CASE` では**（[UNIX での既定](program-names.md#the-default-on-unix)のときも）、別のプログラムに含まれないプログラムの大文字と小文字も見ません。`CALL "sub"` の `found` には `"SUB"` のファイルがあります。同じ理由でまだ対応していません。`cobaltite check` と `analyze` は区別します。
- **`INNER` を含む `OUTER` が二つのファイルにある場合**、どちらも `OUTER/INNER` です。`call-graph.csv` にはファイルの列がないので、両方の呼び出しを合わせた 1 行になります。`find callers OUTER/INNER` と `find callees OUTER/INNER` は両方の呼び出しを示し、`file` と `found` で区別できます。
- **`ENTRY`** は `find path` の連鎖の終わりになれますが、そこを通る連鎖はありません。その呼び出しは、それを持つプログラムのものだからです。
- **Micro Focus のクラス、関数、呼び出しプロトタイプ**はプログラムとして示されます。その名前の `CALL` の `found` にはそれらのファイルがあり、呼び出しは `external.csv` にありませんが、`run` はプログラムを見つけず、関数の `CALL` は拒否します（`UCA079`）。まだ対応していません：索引はそれらをプログラムと区別しません。
- `find table` と、登録集の一覧の `programs` 列には、プログラムの名前だけがあり、それを含むプログラムはありません。
