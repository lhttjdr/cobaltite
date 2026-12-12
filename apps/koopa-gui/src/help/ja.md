# Koopa

Koopa は COBOL プログラムを読み取り、その内容と、認識できなかった部分を表示します。フォルダーに書き込むファイルは `koopa.toml` だけで、保存したときにのみ書き込まれます。

## プロジェクト

**フォルダーを開く**(Ctrl+O、またはウィンドウへのドロップ)でプロジェクトを開きます。すべてのプログラムの索引が作成され、変更があれば自動で更新されます。`koopa.toml` がないフォルダーでは、内容を調べて設定案を表示します。

```toml
[project]
sources = ["src"]
exclude = ["src/old/**"]

[source]
format = "fixed"       # fixed、free、variable、tandem、auto
dialect = "ibm"        # 記憶域の規則: ibm, mf, fujitsu, fujitsu64, hitachi, hitachi64
strict = false         # true: そのコンパイラーにない構文を警告する
sql = "none"           # SQL プリコンパイラー: none、oracle、db2 または hirdb
encoding = "UTF-8"     # または GBK、Shift_JIS など

[copybooks]
paths = ["copy", "../shared/copy"]

[[override]]           # 一部のファイルの別設定。最後のものが優先
files = "src/online/**"
format = "free"

[[column]]             # 概要に追加する列
title = "Paragraphs"
xpath = "count(//paragraph)"
```

パスはこのファイルからの相対パスです。**プロジェクト設定**にはすべての項目のフォームがあります。フォームとテキストは互いに同期し、コメントは残ります。

## 概要

プログラムごとに 1 行表示されます。帯はプログラムの先頭行から最終行までを表し、読み飛ばしたコードは青、問題は赤または黄で示されます。印をクリックするとその位置へ移動し、行をダブルクリックするとプログラムが開きます。右側には、選択したプログラムの問題、プロジェクト全体で読み飛ばした文、見つからなかったコピー句が表示されます。

## ファイル

- ソースの上の**ルーラー**には桁番号が表示され、縦線が COBOL の各領域を区切ります。固定形式では、1-6 桁が一連番号、7 桁が標識領域、8-11 桁が A領域、12-72 桁が B領域、73-80 桁が識別領域です。右上にはカーソルの行、桁、領域が表示されます。タブは次のタブ位置まで進み、全角文字は 2 桁を占めます。自由形式には領域がなく、桁番号だけが表示されます。
- **コピー句の内容**は COPY または EXEC SQL INCLUDE 文の下に紫色の背景で表示されます。入れ子のコピー句はより濃い色になります。行番号はコピー句のもので、REPLACING で置換された部分には下線が付きます。見出しをクリックすると開閉でき、300 行を超えるものは最初は閉じています。Ctrl+P のコマンドですべて隠せます。検索(Ctrl+F)の対象はファイル本体だけです。
- `sql = "oracle"`（Pro*COBOL）または `sql = "db2"`（Db2 for z/OS）とすると、プロジェクトに **SQLCA**、**ORACA**（Oracle）、**SQLDA**（Db2）がない場合に内蔵のものを使い、「内蔵」と表示します。プロジェクトのフォルダーにあるコピー句が常に優先されます。
- `sql = "hirdb"`（日立 HiRDB）とすると、EXEC SQL を含むプログラムで SQLCA の名前（`SQLCODE`、`SQLERRMC` など）が認識されます。プリプロセッサーが自動的に展開するためです。`SQLDA` と `SQLCSNA`、64 ビット UNIX 用の `SQLDA64` と `SQLCSNA64` も内蔵されています。
- **CICS** のプログラムでは設定は不要です。`DFHAID` と `DFHBMSCA` も内蔵されています。EXEC CICS を含むか `DFH…` のコピー句を使うプログラムでは、EIB の項目（`EIBAID`、`EIBCALEN` など）と `DFHCOMMAREA` も認識されます。
- **Language Environment** の日付などのサービス（`CEEDAYS` など）用に、フィードバックコード `CEEIGZCT` が内蔵されています。COBOL 実行時ルーチンの `IGZIGZCT` も同様です。
- **IBM MQ** のプログラムでも設定は不要です。定数の `CMQV` と、構造体の `CMQMD`、`CMQOD`、`CMQGMO`、`CMQPMO`、`CMQTM`、`CMQTMC2`、`CMQDLH`（初期値ありの `…V` と初期値なしの `…L`）が内蔵されています。PCF コマンド用の定数は含まれません。
- **OpenTP1** のプログラムでも設定は不要です。XATMI と TX インタフェースのコピー句 `TPSTATUS`、`TPSVCDEF`、`TPSVCRET`、`TPTYPE`、`TXSTATUS`、`TXINFDEF` が内蔵されています。`DCTRN`、`DCRPC`、`DCMCF` などの `DC…` テンプレートは、利用者が補完して使うものなので内蔵されていません。そのフォルダ（または OpenTP1 の `examples/COBOL`）をコピー句フォルダに追加してください。
- 背景が青いコードは**読み飛ばし**た部分で、文法にない記述です。
- **名前**をクリックすると、種類、定義と使用箇所、レコード内で占めるバイトが表示されます。プログラム名や CALL では呼び出し元、COPY 文ではそのコピー句を使うプログラムが表示されます。
- **問題**にはエラーと警告が一覧表示されます。エラーは確実なものです。警告は、コピー句が見つからない場合や、Koopa が対応していない構文による場合があります。
- **レイアウト**には各データ項目のオフセットと長さがバイト単位で表示されます。`~` は OCCURS DEPENDING ON により変動するオフセット、`?` は不明な値です。
- **XPath** は構文木を検索します。例: `//paragraph/paragraphName`、`count(//dataDescriptionEntry)`

## キーボード

| | |
| --- | --- |
| ファイル、名前、コマンドへ移動 | Ctrl+P |
| フォルダーを開く | Ctrl+O |
| 戻る、進む | Alt+←、Alt+→ |
| 定義へ移動 | F12 または Ctrl+クリック |
| 検索、次を検索 | Ctrl+F、F3 |
| 行へ移動 | Ctrl+L、または Ctrl+P の後に行番号 |
| XPath で検索 | Ctrl+K |
| ファイルの再解析、またはプロジェクトの再索引 | F5 |
