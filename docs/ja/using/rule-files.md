# 自分の規則ファイル

お使いのコンパイラが Cobaltite の知っているものと違うときの伝え方です。一覧にないリリースやパッチ、そのリリースから変わる規則、Cobaltite の知らない指令を書けます。

関連：[規則とファイルの形式](../execution/semantic-rules.md) · [バージョンの名前](versions.md) · [指令](directives.md) · [すべての文書](../README.md)

**規則ファイルに書き、`--rules` か `cobaltite.toml` の `rules` でそのファイルを指定してください。** キーは組み込みのファイルと同じで、書いた内容は組み込みのものより優先されます。

## 例

自社のパッチを当てた Visual COBOL 2.3 Update 2 のための `our.toml`：

```toml
format = 1
name = "our compiler"
extends = ["MF"]
vendor = "MF"

[release."VC-2.3-U2-OURS"]
parent = "VC-2.3-U2"
title = "Visual COBOL 2.3 Update 2 with our patches"

[since."VC-2.3-U2-OURS".run]
# Our handbook, page 7.
quote = "apostrophe"

[directive.OUR-TRACE]
page = "our handbook, page 12"

[[directive.OUR-TRACE.form]]
plain = true
nothing = true

[[directive.OUR-TRACE.form]]
value = "FULL"
refused = "as a program which is not here writes the trace"
```

コマンドライン：

```sh
cobaltite run --rules our.toml --dialect MF:VC-2.3-U2-OURS PROG.cbl
```

`cobaltite.toml`：

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-2.3-U2-OURS"
rules = ["our.toml"]
```

これで `QUOTE` はアポストロフィになり、`$SET OUR-TRACE` は読み飛ばされ、`$SET OUR-TRACE"FULL"` は書いた理由とともに拒否されます。同じファイルで `--dialect MF:VC-2.3-U2` を指定すると、`QUOTE` は二重引用符です。

## ファイルに書けるもの

| キー | 意味 |
| --- | --- |
| `vendor` | どのベンダーのリリースについて書くか：`MF`、`IBM`、`FUJITSU`、`ISO`。下のキーを使うときに必要で、規則の方言と同じでなければなりません |
| `[release."<名前>"]` | 自分のリリース。`parent`（必須）は元になるリリース、`title` は正式な名前です |
| `[since."<リリース>".<節>]` | そのリリースと、そこから来るすべてのリリースの規則。リリースの代わりに `level 18` と書くと、そのレベル以上のすべてのリリースです |
| `[directive.<NAME>]` と `[[directive.<NAME>.form]]` | 指令。`vendor = "MF"` のときだけ使えます。どのリリースにあるか、それぞれの形が何をするか |
| `[why]` | 指令の `why` が指す文 |

- 自分のリリースは、ファイルがそのリリースについて述べることを除き、`parent` と同じ動作をします。レベルと予約語も `parent` のものなので、`level`、`words`、`stands-for`、`was`、`checked` は拒否されます。
- Cobaltite の知らない指令の形には、`rules`、`nothing`、`refused`、`outside-only` を書けます。Cobaltite のコードを指すキー（`code`、`setting`、`point`、`unsettled`、`default`）は拒否されます。
- Cobaltite の知っている指令については、その指令やその値がどのリリースにあるかだけを書けます：`has`、`why`、`since`、`set`。働きを変えるには、規則そのものを書いてください。
- ファイルの誤りは行番号とともに示され、検査も実行もされません。1 つの規則が 2 通りの書き方（`COMP-6` と `COMPUTATIONAL-6` など）で `since` の外、または 1 つのリリースに書かれているときも誤りです。どちらかの行だけを残してください。
- すべてのキーは[リリースごとの規則](../execution/semantic-rules.md#リリースごとの規則)と[リリースごとの指令](../execution/semantic-rules.md#リリースごとの指令)にあります。

## どの値が使われるか

- 自分のファイルの値は組み込みの値より優先されます。ファイルが複数あれば後のものが優先され、前のファイルのリリースも使えます。
- **2 つ目のファイルには `extends = ["MF"]` を書かないでください。** 書くと組み込みの値がもう一度読み込まれ、前のファイルの値より優先されます。書かなければ、ファイルにある内容だけが加わります。
- **`since` の外の値はすべてのリリースで成り立ちます。** Cobaltite の最後のリリースの値と同じ値でもそうです。リリースによって違う規則で、古いリリースに使うつもりがなければ、`since` に書いてください。
- **ファイルの `syntax = "MF:NE-3.0"` は、ファイルに書かれていない規則をそのリリースの値にします。** ここにリリースを書いていて、最後のリリースの値を当てにしていたファイルでは、この点を確かめてください。
- **どのファイルも方言を継承しなければ、ファイルに書いた規則しかありません。** ほかの規則を必要とするプログラムは実行前に拒否され、メッセージが規則の名前を示します。[`SUPPRESS` のある `JSON GENERATE`](json-null.md#json-all-suppressed-のない規則ファイル)では `there is no rule for run.json-all-suppressed`、[`AS` のある `EXTERNAL` のレコード](calls.md#external-record-names-のない規則ファイル)では `run.external-record-names`、[複数の項目のレベル 66 の `MOVE`](move.md#renames-moves-のない規則ファイル)では `run.renames-moves` です。
  - `[run]` の下の三つの規則は省略できます。省略すると次のようになります：

    | 規則 | ないとき |
    | --- | --- |
    | `binary-byte-order` | `"big-endian"`：`BINARY`、`COMP`、`COMP-4` は最上位のバイトが先 |
    | `stop-with-text` | `"shown"`：定数を持つ `STOP` はその定数を表示する |
    | `sign-of-zero` | ファイルに `environment = "micro-focus"` があれば `"kept"`、なければ `"dropped"`：負の数の桁が切り捨てられてゼロになるとき、負号を保つかどうか |

  - `syntax = "HITACHI"` のファイルには三つとも書く必要があります。Hitachi COBOL2002 ではどれも動作が異なるためです。`"unknown"` と書いた規則は、ほかの規則と同じく不明になります。
  - **方言を継承するファイルは、別の `environment` を書いても、その方言の `sign-of-zero` を使います。** ファイルが `IBM` を継承し、`environment = "micro-focus"` を持つ場合、ゼロの負号を保つには `sign-of-zero = "kept"` を加えてください。`FUJITSU` と `common` はこの三つの規則を持たないので、これらを継承するファイルには上の表が当てはまります。
- ソースの指令などのオプションは、すべてのファイルより優先されます。
  - Micro Focus の `P64` と `INTLEVEL` は、2 進項目の最大桁数だけを決めます。組込みの値と異なる COMP、COMP-5、COMP-X のサイズがファイルにあれば、桁数も含めてそのまま使います。`IBMCOMP` と `NOIBMCOMP` はバイト数を決めるので、それらを置き換えます。

## 一覧にないパッチ

`MF:VC-2.3-U2-HF07` や `MF:NE-5.1-WP7` のように、一覧にあるリリースの後に `HF`、`WP`、`PU` と番号が付いた名前は、そのリリースとして扱われ、警告が出ます。警告は `check`、`lint`、`run`、`test` の [JSON](json.md) にも入りますが、言語サーバーは表示しません。パッチで何かが変わるなら `[release]` で加えてください。そうすれば警告は出ません。ほかの未知のバージョンは誤りです。

## 値の出どころ

`cobaltite rules` は選んだリリースの規則を示します。`--why` は、その一つがどこから来たかを示します：

```sh
cobaltite rules --rules our.toml --dialect MF:VC-2.3-U2-OURS --why run.quote
```

- 値、根拠の種類、ファイルと行番号、どのリリースから成り立つか、ファイルの中でその値に添えられた注釈、何の代わりになっているかを示します。`storage` では、そのリリースのページを読んでいない場合にそのことも示します。
- 根拠の種類は値に付きます。ファイルの `[evidence]` は、そのファイル自身の値と、継承しただけの規則がどう分かったかを示します。組み込みのファイルの値は自分の根拠を保ちます。
- キーは規則（`run.quote`）、節（`storage`）、Micro Focus の指令（`CHECKDIV`）のどれかです。
- `--json` は同じ内容を [JSON](json.md) で出します。プロジェクトではファイルごとに規則が違いうるので、`--project` とは一緒に使えません。
- `cobaltite rules` は規則ファイルだけを示し、プラットフォームとレベルによって実行時に加わる既定値は示しません。そのため UNIX でレベル 16 以降と `MF` だけのときも `run.program-names` は `any-case` のままですが、実行では `CASE` を使います（[UNIX での既定](program-names.md#the-default-on-unix)）。

## 仮定にすぎない規則

**プログラムは、ベンダーのどのページも述べていない規則に依存することがあります。そのとき `run`、`compile`、`java` はエラー出力にその規則を挙げます。**

```text
What the program does may depend on rules which are only assumed: run.moved-floats
```

- エラーではありません。プログラムは実行または生成され、終了状態は変わらず、コンパイルしたプログラムにも Java のコードにもこの行は入りません。
- `run` は最初の文の前に、`compile` と `java` は変換のときに知らせます。`test` は一度だけ知らせ、`--json` では種類が `assumed` の項目になります。
- IBM の方言では、`MOVE` や `VALUE` で `COMP-1` か `COMP-2` の項目に数値を入れるプログラムで出ます。Micro Focus の方言では、マニュアルが述べていない部分で [4 つの規則](../execution/semantic-rules.md#micro-focus-の仮定の規則)のどれかを使うプログラムで出ます。例えば `CALL`、ポインタ、`COMP-5`、`COMP` の `DISPLAY` です。RM/COBOL では、バイトの順序が関わるプログラムで出ます。GnuCOBOL の規則は測定したものなので、出ません。
- 以前の Cobaltite の `java` は知らせませんでした。エラー出力の文字をすべて失敗とみなすスクリプトは、終了状態を見るようにしてください。
- 値がお手元のマニュアルやコンパイラからわかっているなら、上のように根拠とともに規則ファイルに書いてください。その規則は挙げられなくなります。
