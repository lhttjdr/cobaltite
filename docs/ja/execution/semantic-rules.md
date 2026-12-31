# ファイルに書かれた意味の規則

この文書は英語版 [`docs/execution/semantic-rules.md`](../../execution/semantic-rules.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `5bec3e5e` です。

コンパイラごとの違いを記述する規則ファイルです。

関連：[compatibility](../dialects/compatibility/README.md) · [gnucobol-layout](../dialects/gnucobol-layout.md) · [dialect-versions](../dialects/dialect-versions.md) · [文書の目次](../README.md#文書の目次)

**状態**：記憶域、転記と比較、実行時に起こること、およびその他いくつかのものについて規則ファイルがあります。[作業の順序](#作業の順序)を参照してください。残りは提案です。まだ決めるべきことは[決定事項](#決定事項)にあります。

## 理由

コンパイラの違いは構文だけでなく、プログラムの意味にもあります。私たちが実行できるのは GnuCOBOL だけです。商用コンパイラについてわかっていることはそのマニュアルによるもので、欠けているものもあります。そのようなコンパイラを持っている人なら調べられますが、今のところそのためには Rust のコードを変更しなければなりません。

構文にはこの問題がありません：文法は `.kg` ファイルであり、誰でもコンパイルなしで変更できます。意味の規則も同じように開かれているべきです。

## 開かれるものと、開かれないもの

文法では、パーサーではなく規則を変更します。ここでも同じです：**規則はファイルに、アルゴリズムは Rust に。**

| 何を | どこに | 現在 |
| --- | --- | --- |
| 文がどのオペランドを読み、どれに書くか | `.kg` の印 | [uses.rs](../../../crates/cobaltite-semantics/src/uses.rs) の `access` |
| 大きさと境界合わせ | [規則ファイル](../../../crates/cobaltite-rules/rules) | 同じ |
| 何を何に転記でき、何と比較できるか | 規則ファイル | 同じ |
| 実行時に起こること | 規則ファイル | 同じ |
| 名前の解決、項目の配置、制御とデータの流れ | Rust | Rust |

読み書きは文法に属します。文の中のオペランドの位置から決まるからです。残りはどの文法規則にも依存せず、コンパイラごとに異なるので、表のほうが適しています。

これには限界があります：ファイルは、私たちが持っている動作の中から選び、数値を埋めることができるだけです。誰も考えたことのない動作には依然として Rust が必要です。

### 属性文法にしない理由

属性文法ならこのほぼすべてを記述できるでしょう。しかし名前には木の離れた部分への参照が必要で、`GO TO` と `PERFORM` は循環を作るので、独自のプログラミング言語が必要になり、そのエラーやデバッグも抱えることになります。利用者が言いたいのは「`S9(4) COMP` は 2 バイト」ということです。以下の印は、属性文法のうち割に合う小さな部分です：決まった属性の集まりで、計算はありません。

## 規則ファイル

### 例

指令 `IBMCOMP` を付けてプログラムをコンパイルしている Micro Focus の利用者は、`our-mf.toml` を書きます：

```toml
format = 1
name = "our-mf"
syntax = "MF:LEVEL-12"                 # for strict mode
extends = ["MF", "ibmcomp.toml"] # later ones win

[storage]
address = 8
```

その隣の `ibmcomp.toml` には、そのオプションが変えるものだけを書きます：

```toml
format = 1
name = "ibmcomp"

[storage.binary]
signed = { 4 = 2, 9 = 4, 18 = 8 }     # up to 4 digits: 2 bytes
unsigned = { 4 = 2, 9 = 4, 18 = 8 }
```

この例の数値は Micro Focus で確認していません。そのため、そのような内蔵のファイルはありません。

`[storage.binary]` の `group-bytes` は、`01 G BINARY (4)` のような集団項目の `USAGE` のバイト数が、その中のどの項目に及ぶかを表します：

- `"binary-items"`：自分のバイト数がない 2 進項目すべて。`MF` の値です（HRLHLHPDF40Q）。
- `"items-without-usage"`：`USAGE` 句がなく、`USAGE` のあるより近い集団項目の中にもない項目だけ。`RM` の値で（RM/COBOL Language Reference 12、141 ページ）、`DIALECT"RM"` もこれを設定します（HRLHLHDRMF01U909）。
- この規則がなければ、そのような集団項目の中で `USAGE` がありバイト数のない項目の長さはわかりません。その下にある `USAGE` 句のない項目の長さも同じです。

これで何が変わるか：[利用者の手引き](../using/other-results.md#rmcobol-での集団項目のバイト数)。

使い方：`cobaltite layout --rules our-mf.toml PROG.CBL`、または `cobaltite.toml` の `[source]` か `[[override]]` の中に `rules = ["our-mf.toml"]` と書きます。どちらも `GC, GC+MF` のような内蔵ファイルの名前も受け付けます。`cobaltite rules --rules our-mf.toml` は、そのとき有効なすべての規則を表示します：それぞれの値、それがどのようにわかったか、それがどのファイルから来たか、そしてどれが値を持たないか。

`format = 1` は各ファイルに必要です。ファイルの意味が以前と変わる場合はこの番号が上がるので、古いファイルが誤って読まれることはありません。より大きい番号のファイルは、新しいバージョンの Cobaltite が必要であるというメッセージとともに拒否されます。

### 原則

1. **内蔵の方言もそのようなファイルです**。形式が私たち自身に必要なことを表せないなら、それは十分ではありません。
2. **わからないものはわからないままです**。ファイルもそれが拡張するファイルも述べていないものは、わからないものとして報告され、推測されることはありません。`"unknown"` は継承した値を取り消します。`run` の下の三つの規則は、ほかを継承しないファイルや、これらの規則を持たない `FUJITSU`、`common` を継承するファイルでは[書かなくても値を持ちます](../using/rule-files.md#どの値が使われるか)。
3. **誤りはエラーです**。知らないキーや値は、`cobaltite.toml` と同じように、その行とともに報告されます。
4. **値は全体として置き換えられます**。上の `signed` のような表は一つの値です。もしマージされたら、親の大きさが新しいものの間に残ってしまいます。[`move` と `compare`](#転記と比較) の行は値ではありません：それぞれの組が一つの規則です。

### 方言とは何か？

内蔵の方言は、`FUJITSU64` のような変種を持つ決まった一覧です。しかしプログラムが何をするかは、コンパイラ、そのバージョン、*そして*そのオプションによって決まります。そのため規則ファイルは一つの環境を記述します：「`IBMCOMP` 付きの私たちの Micro Focus 12」。オプションは拡張するための断片です。

構文は別の選択のままです。規則ファイルの `syntax` は厳格モードの方言を指定し、`cobaltite.toml` の `syntax` は依然としてそれより優先されます。その中のバージョンは[リリース](#コンパイラのリリース)のどれかでなければなりません（大文字と小文字は区別しません）。それ以外のバージョン（`MF:2.4` など）や、そのようなファイルのない方言のバージョン（`GC:3.2` など）は、`--dialect` を指定した場合も含めて、行番号付きのエラーです。最新のバージョンとして扱うことはありません。

`platform = "windows"` または `"unix"` は、プログラムをコンパイルし実行した OS を示します。コンパイラが OS ごとに異なるデフォルトを持つ場合に使います。組み込みの規則はこれを設定しません。これがなければ、それに依存するものは拒否されます。Cobaltite は代わりに自分が動いているマシンを使いません。そのマシンがプログラムの対象のプラットフォームとは限らないからです。インタプリタ、コンパイルしたプログラム、Java は同じようにこれに従います。Micro Focus では次を決めます：

- `DBCS`（HRCDRHCDIR2I）と `EOF-1A`（GUID-F58A04C3）のデフォルト
- ファイル名の区切り文字 `\` または `/`（BKFHFHNAMEU002）と、コピーブックの拡張子の `COPYEXT`（HRCDRHCDIR27）
- `LINE SEQUENTIAL` ファイルの行末：Windows では x"0D0A"、UNIX では x"0A"（BKFHFHORGSS005）。Windows では x"0A" だけで終わる行も読めます。UNIX で x"0D0A" で終わる行を読むと、前に NUL のない制御文字があることになり、不明としてプログラムを終了します。`platform` がなければ、このようなファイルは読みも書きもしません：行の最初の `READ` または `WRITE` でプログラムが終了し、メッセージが設定のしかたを示します。
- `$COBDIR/etc/cobopt` と `COBOPT` の `-C` オプションが効くかどうか：UNIX でだけ効きます（GUID-BC811861）。
- レベル 20 以降の `P64` での `RETURN-CODE` の大きさ：UNIX では 8 バイトです（HRCDRHCDIR5S）。Windows と `platform` がないときは、ページが食い違うので、そのようなプログラムはレイアウトを得ますが実行はしません（[compatibility.md](../dialects/compatibility/README.md) の `P64` を参照）。
- `P64` も `NOP64` も指定がないときのポインターと `RETURN-CODE` の大きさ：UNIX では 8 バイト、Windows では 4 バイトです。`platform` がなければ、大きさが現れるところでプログラムを拒否します（[影響を受けるプログラム](../using/directives.md#ポインターと-return-code-の大きさ)）。

`platform` を設定していない場合：

- `LINE SEQUENTIAL` ファイルを読み書きする Micro Focus のプログラムは、そこで終了します。
- `$COBDIR/etc/cobopt` があるか `COBOPT` が設定されていると（空でも）、Micro Focus のソースはすべて読む前に拒否されます。メッセージは見つかったファイルまたは変数と、`platform` の設定を示します。

8 バイトの `RETURN-CODE`（Micro Focus の `RTNCODE-SIZE"8"`）は、その下位 32 ビットとしてシステムに渡ります。8 バイトからシステムが何を受け取るかを書いたページはないので、これは Cobaltite のやり方であり、マニュアルの規定ではありません。

- インタープリター、コンパイルしたプログラム、Java のいずれも下位 32 ビットを保ちます。
- 実行の終了ステータスは、4 バイトのときと同じく最下位のバイトです。
- `run --json` はこの 32 ビットを "returned" として報告するので、それを超える値は別の数として表示されます。

### 規則の出所

誤った規則は、欠けている規則よりも害が大きいので、ファイルはその規則がどのようにわかったかを述べることができます：

```toml
[evidence]
"storage.binary" = "measured"    # with the compiler
"storage.sync" = "manual"
"move" = "assumed"
```

- キーは規則、またはその中のすべての規則に対するセクションです。より小さいほうが優先されます。
- **継承したものにも使えます**。そのため、親の規則がこの環境について測定されたものだと述べることができます。ファイルが規則を変更すると、親がそれについて述べたことはもう有効ではありません。
- 値を持たないものに対する根拠はエラーです。
- 述べられていないものは `cobaltite rules` で `-` と表示され、わかっているものとして使われます。出所を記録していない内蔵ファイルの規則の一部も同様です。
- `"standard"` は、規格から取った値のためのものです：ベンダーのマニュアルがコンパイラはその規格に従うと述べ、マニュアル自体には記述がない場合です。どこでも `manual` と同じ扱いで、違いを示すのは `cobaltite rules` だけです。
- `"open"` は、何かをコンパイラに委ねている規格、または結果が予測できないと述べているマニュアルのためのものです：値は可能なものの一つです。`layout` と `check` にとっては `assumed` と同じです。`run` はこれらを挙げません。GnuCOBOL の値で、cobc が場合によって違うことを実測したものにも使い、その場合をファイルに書きます（`run.sign-of-zero`）。

`assumed` の規則から導かれることは確かではありません：

| コマンド | 仮定（assumed）の規則があるとき |
| --- | --- |
| `layout` | 位置や長さがそれに、または複数バイトの文字を含む通貨文字列の長さ（[UDT066](../unspecified-behaviour.md#登録済みの点)）に依存する項目のオフセットの後に `!` |
| `check` | それに依存する問題は不確かで、そう述べる |
| `run`、`compile`、`java` | `storage` と `run` にあるものを[挙げる](../using/rule-files.md#仮定にすぎない規則)。それぞれがプログラムの動作を変えうるため。`run.moved-floats` は、プログラムが `MOVE` や `VALUE` などで `COMP-1` または `COMP-2` 項目に数値を入れる場合だけ。[4 つの規則](#micro-focus-の仮定の規則)は、マニュアルが述べていない部分を使う場合だけ |

それらに依存するものを見つけるために、プログラムはそれらがわかっていないものとしてもう一度分析されます。そのとき違うものが、それらに依存しています。そのため、このために独自のコードを必要とする規則はありません。

### Micro Focus の仮定の規則

Micro Focus では、マニュアルが述べていない部分をプログラムが使う場合にだけ、`run`、`compile`、`java` がその規則を「仮定にすぎない」ものとして挙げます。11.0 以降（`--dialect MF` は 12.0）のプログラムで、文字、`USAGE DISPLAY` の数値、ファイル状態を表示するだけのものには、このメッセージは出ません。

| 規則 | 挙げる場合 | マニュアルにあるので挙げない場合 |
| --- | --- | --- |
| `run.byte-order` | `COMP-5`、`BINARY-LONG` など、ポインタ、`USAGE INDEX` があるプログラム。`COMP-5` としての `RETURN-CODE`（`RTNCODE-TYPE"COMP5"`）を使うもの。`ADDRESS OF` を `CALL` の引数にするもの。`BY VALUE` の引数やパラメーターがあるもの。`CALL`、手続き部の見出し、`GOBACK`、`EXIT PROGRAM`、`STOP RUN` の `GIVING` または `RETURNING` があるもの。クラスとオブジェクト（ハッシュ値と、クラス ライブラリのメソッドに渡す数）があるもの。長さや 2 進数のフィールドを自分で持つ SQL（`VARCHAR` 型の `EXEC SQL VAR`、SQLDA、`ALLOCATE DESCRIPTOR`、`SQL TYPE`、`GEN-SQLCA`）があるもの。機械を x86 または x86-64 とみなす | これらの機械での値。Windows でも Linux でも同じ：Object COBOL 4.1 の `prenvi`、wsr1742952511382。ほかの機械では異なることがある（bhx1742953021833） |
| `run.program-names` | `CALL`、`CHAIN`、`CANCEL`、`SET ... TO ENTRY`、`ADDRESS OF PROGRAM`、`LINK`、`XCTL`、`WHENEVER ... DO CALL`、クラス `entryCallback` のいずれかがあるプログラム：大文字と小文字を区別しない。つまり `NOCASE` | `platform = "windows"` のとき、UNIX でレベル 16 以降と `MF` だけのとき（既定の `CASE` がページと一致する）、指令 `CASE` または `NOCASE` があるとき、レベル 15 まで（cyadir；ページはどのプラットフォームでも `NOCASE` を与える）。Windows のレベル 16 と 17（ページが環境を示していない）と、環境がないときのレベル 16 以降と `MF` だけは除く（HRCDRHCDIR1R、[証拠](../../evidence/micro-focus.md#mf-case-default)） |
| `run.display-comp-5` | 符号のない `COMP-5` や `BINARY-LONG` など、小数のあるもの、4 桁でも 9 桁でもないものの `DISPLAY` または `EXHIBIT`。2 バイト以上か小数のある `COMP-X` のものも | `S9(4)` と `S9(9)`：Object COBOL 4.1 の `prh2cp`、kft1742952402734、vlkfnvUf_D5mIsajCK~khA。`PIC X COMP-X`：mzy1742953323607 |
| `run.display-numbers` | ほかの用途の数の `DISPLAY` または `EXHIBIT`：`COMP`、`BINARY`、`COMP-3`、`COMP-6`、`COMP-1`、`COMP-2`、`RETURN-CODE` などの特殊レジスタ。11.0 より前では、符号が `SEPARATE` でない `USAGE DISPLAY` も（3.0 のメインフレームの方言を除く） | それ以外の `USAGE DISPLAY`：11.0 のリリース ノート（9 ページ）、gwe1742953112886_2、HRLHLHPDF80D。`9(9)` である `LENGTH OF`（HRLHLHCLANU020） |

プログラムを Windows で実行する場合は、次の規則ファイルでそれを示すと、初めの 2 つは挙げられなくなります：

```toml
format = 1
name = "our-machine"
extends = ["MF"]
platform = "windows"

[run]
byte-order = "little-endian"
```

ほかの機械については [Solaris の Micro Focus COBOL 3.2J](#solaris-の-micro-focus-cobol-32j) を参照してください。`platform = "unix"` では、レベル 16 以降と `MF` だけのとき名前はページどおり `CASE` になります。レベル 15 まで、Windows、環境のないときは `NOCASE` のままです（[UNIX での既定](../../using/program-names.md#the-default-on-unix)）。

### 規則がないとき

| 機能 | 規則がないと |
| --- | --- |
| レイアウト | その項目のレイアウトはなく、メッセージが欠けているものを挙げる |
| 型の検査 | 問題ではなく注記。現在と同じ |
| `cobaltite run` | `run` のすべての規則がわかっていなければ拒否する |
| `cobaltite java` | `storage` と `run` のものが IBM のものでなければ拒否する |

### コンパイラのリリース

コンパイラのどのリリースを区別するかもデータです。[releases](../../../crates/cobaltite-rules/releases) にベンダーごとのファイルがあります。`--dialect MF:VC-2.3-U2` の名前はそこから取られ、文法の印も同じです。既にあるレベルのリリースなら、そこに数行を加えるだけです。次の二つには Rust の変更も要ります。

- 新しい予約語の表は、`apps/cobaltite-lsp/src/words.rs` の一覧にも手で加えます。
- Micro Focus の新しいレベルは `src/options/dump.rs` の一覧にも加えます。指令の働きがそのレベルで異なるときは、`directives/MF.toml` に（計算するものは `src/options/mf.rs` に）書きます。

```toml
[release."VC-2.3-U2"]
parent = "VC-2.3-U1"
level = 18
words = "3.0"
title = "Visual COBOL and Enterprise Developer 2.3 Update 2"
```

| キー | 意味 |
| --- | --- |
| `parent` | 同じ製品系列の一つ前のリリース。最初のものだけにはありません |
| `level` | `MFLEVEL` のレベル（HRCDRHCDIR4E） |
| `words` | 予約語の表。`words/mf` のファイルです。`level` のあるリリースには必要です |
| `title` | メッセージで使う製品名 |
| `stands-for` | そのリリース（そのレベルの最後のもの）の別名にすぎないもの：`MF:LEVEL-18` は `MF:VC-2.3-U2` で、2.3 以降に成り立つことはこれにも成り立ちます |
| `was` | そのリリースの以前の名前。受け付けず、使われたときのメッセージが新しい名前を示します |
| `checked = { storage = "pages" }` | これらのページにより、方言の組み込みの記憶域の規則がそのリリースで成り立つとわかっています。なければ、`--rules` で規則を与えない限り、`layout`、`run`、`rules` はそのリリースを拒否します |

- 前後を決めるのは番号ではなく `parent` です。Net Express と Server Express はどちらも Object COBOL 4.1 から来ています。
- 先頭の `latest` は、`MF` だけを書いたときのリリースです。
- 先頭の `patches = ["WP", "HF", "PU"]`：`NE-5.1-WP7` のように、一覧にあるリリースの後にこれらの一つと番号が付いた名前は、そのリリースとして扱われ、警告が出ます。何かを変えるパッチには自分のリリースを加えます。
- 次のものは行番号付きのエラーです（`tests/releases.rs`）：未知のキー、前にない `parent`、同じ名前の重複、ファイル名と異なる `vendor`、`words` のない `level`、別のリリースの名前である `was`、そのレベルの最後のリリースではない `stands-for`。

#### リリースごとの規則

規則ファイルは、すべてのリリースで同じではない規則を `since` で述べます。ファイルの `vendor` は、どのベンダーのリリースかを示します。その上にある値は最初のリリースの値です：

```toml
vendor = "MF"

[storage]
bit = "unknown"

[since."level 14".storage]
bit = "packed"

[since."NE-3.0".run]
size-error-bytes = "notrunc-cut"
```

- `since` のキーの意味は[指令](#リリースごとの指令)と同じです：そのリリースと、そこから来るすべてのリリースについて、その規則を持つ次の `since` まで成り立ちます。`level 14` は、そのレベル以上のすべてのリリースです。
- `MF` だけの指定と、`MF` を拡張するファイルは、最後のリリースの値を持ちます。
- `--dialect` や `syntax`（規則ファイルの `syntax` も含む）のバージョンは、これらの規則をそのバージョンの値にします。規則ファイルが `since` の外で与えた値と、オプションが与えた値はそのままです。
- 次のものは誤りで、行番号とともに示します（テストは `src/file.rs`）：`vendor` のない `since` と `since` のない `vendor`、未知のリリース・規則・値、リリースの順でない `since`、最初のリリースの値がない規則、`name`、`syntax`、`platform` を含むもの。
- 利用者のファイルでも `since`、`[release]`、`[directive]` を使え、組み込みのものより優先されます（[手引き](../using/rule-files.md)、`tests/user_rule_files.rs`）。そこでは最初のリリースの値は要りません。なければ、最初の `since` の前では、それより前のファイルの内容が成り立ちます。利用者のリリースは、コードと組み込みのファイルにとっては、元になる組み込みのリリースです。

#### ソースの方言の規則

どの方言のソースかで決まり、実行の仕方にはよらないものは、[dialects](../../../crates/cobaltite-rules/dialects) にあります。`::` や添字の中のコンマが何か、どの通貨記号を使えるか、`ENTRY` があるかなどです。

- `common.toml` には、各規則の意味と、ほかに何も言わない方言での値があります。方言ごとのファイルには、異なるものだけをページとともに書きます。`none.toml` は `syntax` のない規則のためのものです。
- 規則ファイルと同じく、`vendor` と `since` で、あるリリースから別の値にできます。
- 規則ファイルではなく `syntax` に従います。ほかのコンパイラの実行の仕方を借りるファイルでも、その構文の方言の規則のままです。そのため、規則ファイルには書けません。
- `tests/dialect_rules.rs` は、各規則をすべてのリリースで、それが表す方言とレベルと比べます。

#### リリースごとの指令

どのリリースにどの指令があり、そのどの値があるか、ソースのどこに書けるか、リリースによって異なる既定値は何かは、[directives](../../../crates/cobaltite-rules/directives) にベンダーごとのファイルとしてあります。今のところ Micro Focus だけです。指令の形が何をするかも同じファイルにあり、計算するものは `code` で `src/options/mf.rs` の関数を指します。

```toml
[[SSRANGE.form]]
value = "2"
point = "UDI073"
why = "ssrange-2-untold"
since."VC-3.0" = { has = true }
setting = { part_checks = "inside" }

[[CHECKDIV.form]]
value = "ACOS"
has = false
why = "checkdiv-came-with-4.0"
since."VC-4.0" = { has = true }
rules = { "run.division-by-zero" = "dividend" }

[[ANALYZE.form]]
any = true
outside-only = "in the source, as its page does not let it be in $SET (cyadir of Object COBOL 4.1)"
```

```toml
[COMP5-BYTE-ORDER]
has = false
since."VC-2.1" = { has = true }
since."VC-2.3" = { has = false, why = "comp5-byte-order-gone-with-2.3" }

[[RECMODE.form]]
value = ["ENTCOBOL", "MVS", "OS390", "VSC21", "VSC22", "VSC24"]
has = false
why = "recmode-came-with-level-12"
since."level 12" = { has = true }

[PRESERVECASE]
page = "HRCDRHCDIRC9"
has = false
set = "any"
since."VC-2.1" = { has = true, default = "NOPRESERVECASE" }
since."VC-2.3-U1" = { default = "PRESERVECASE" }

[[SSRANGE.form]]
value = "2"
point = "UDI073"
why = "ssrange-2-untold"
since."VC-3.0" = { has = true }
```

| キー | 意味 |
| --- | --- |
| `has` | 最初のリリースにあるかどうか。書かなければ true |
| `since."<リリース>"` | そのリリースと、そこから来るすべてのリリースについて、次の `since` まで |
| `since."level 12"` | どの製品系列でも、そのレベル以上のすべてのリリースについて |
| `why` | ないときに拒否する理由。`[why]` の文を指します。なければ `[missing]` のそのリリースの文です |
| `[[<名前>.form]]` | 指令の形：`value`（一つの値または一覧）、`other-than`（これら以外の値）、`plain = true`（引数なし）、`empty-parens = true`（括弧内に引数なしで、plain の形と区別します）、`no-value = true`（引数なし、または二つ以上）、`any = true`（任意の引数）。`no = true` を付けると NO の付いた形（`no = true` だけなら値のない NO の形） |
| `nothing = true` | その形は何も変えない |
| `refused = "text"` | その形は拒否される。理由はこの文 |
| `outside-only = "text"` | その形はソースの外からのみ使える。文は `$SET` に書けない理由 |
| `unsettled` と `unsettled-why` | その形はあり、その働きを `unspecified/*.toml` のこの点が決める。`unsettled-why` はどのページも述べないことを説明する |
| `rules = { "key" = value }` | 規則ファイルの規則。`open = true` なら証拠は `open`、なければ `manual` |
| `setting = { key = value }` | `src/options/settings.rs` の `Settings` の一つの項目、または `src/options/mf.rs` に名前のある設定 |
| `code = "name"` | 計算する形のための `src/options/mf.rs` の関数 |
| `point` | 形の中で `has` の代わりに書きます。そのリリースにあるかどうかをどのページも述べておらず、`unspecified/*.toml` のこの点が決めます。`why` は何が分からないかを述べます |
| `page` | 指令のページ |
| `set` | `$SET` のどこに書けるか：`any` はどこでも、`initial` と `first-line` は最初のコード行より前だけ（ページの言葉による）、`before-program` は何かを変えるなら最初のプログラムより前だけ（書かなければこれ）、`never` は書けない |
| `set-why` | 場所が正しくないときの理由。`[why]` の文を指し、`page` を示す通常の文の代わりになります |
| `default` | 何も与えないときの形。`"NOFASTINIT"` など。ファイルが述べないなら false |

- 上のどれも述べる必要のない指令には項目が要りません。
- `set`、`set-why`、`default` は `since` の中にも書けます。`since` が述べないものは前のままです。形にも独自の `set` と `set-why` を書けますが、`since` の中には書けません。
- 一つの形が持つ働きは一つまでで、働きは `since` にも書けて、リリースによって変えられます。複数の形が一致するときは、働きを述べる最初の形によります。
- 調べるのは直接与えられたものだけで、別の指令が設定するものは調べません。
- 次のものは行番号付きのエラーです（`tests/directive_files.rs`）：未知のキー、リリース、文、使われない文、リリースの順ではない `since`、レベルをリリースとして書いた `since`（`LEVEL-12` は Net Express 5.1 だけを指します）、指令や形の重複（`[NOA]` と `[A]` のような NO の付いたものも）、`why` のない欠けた形、大文字ではない値、必要なページや文のない `set`、その指令の形ではない `default`、一つの形に複数の働き、`unsettled-why` のない、または点ではない `unsettled`、型の違う働きの値、対応するキーのない `open` や `unsettled-why`、true ではない `plain`、`empty-parens`、`no-value`、`any`。

`tests/directive_files.rs` は形の働きと選択を読み、`src/options/dump.rs` はファイルが名指す設定とコードがすべて既知であることを確かめます。リリースによって異なるものは、二つのテストが見張ります：

- `src/options/dump.rs` は、各オプションが各リリースで行うことのハッシュ値を、以前の値と比べます。オプション、プラットフォーム、ポリシーのどの組み合わせを省いているかは、その冒頭にあります。
- `tests/dialect_questions.rs` には、コードの中でまだ方言を尋ねている場所の一覧があります。この一覧は短くなるだけです。ページを引用する文のためだけに方言を尋ねる場所も数えます。

#### 他の指令を設定する指令

`DIALECT` の各方言が各リリースで設定するものと、`ACU`、`RM`、`NORM`、`MS` が設定するものは、[directive-sets](../../../crates/cobaltite-rules/directive-sets) にベンダーごとのファイルとしてあります。今のところ Micro Focus だけです。すべてのキーはファイルの冒頭で説明しています。

```toml
books = ["NE-3.0", "SX-2.0", "...", "VC-5.0", "VC-6.0"]
each-dialect-from = "VC-2.1"

[dialect.ACU]
page = "GUID-04C1CFF2-F851-4315-8425-CD03165272E6"
rules = { "names.keys-qualified-by-file" = true }
sets = '''ACU ACUCOMMENT ACUSYNC ... TRUNC"ACU"'''

[[differs]]
dialects = ["ANS85"]
at = ["VC-5.0"]
remove = '''...'''
add = '''...'''
```

| キー | 意味 |
| --- | --- |
| `books` | そのリリースから方言のページが変わるもの。あるリリースの「本」は、それが来る元のうち最後のものです |
| `each-dialect-from` | すべての方言の一覧がある最初の本 |
| `other-directives` | 一覧にあって、`directives` のファイルにない指令 |
| `[directive.<名前>]` | 指令が設定するものと、そのページ |
| `[dialect.<名前>]` | 最後の本によって方言が設定するもの。後の項目が前の項目を上書きするので、順序はページのとおりです |
| `also`、`called` | 方言の別名：常に使えるもの、一部の本だけで使えるもの |
| `rules` | 方言が一覧のほかに設定する規則。ほかの方言は、これを `[without-dialect]` の値に戻します |
| `instead` | 一覧の中の指令がその方言で設定する規則。単独のときの働きに代わります |
| `[[differs]]` | 一部の本の一覧と最後の本との違い：`remove` と `add` |
| `[[list]]` | 一覧の全体。`each-dialect-from` より前の本のためのものです。`only-grammars = true` なら、文法が読むものだけに使います |
| `[[untold]]` | 一覧を示すページがないため一部の本で拒否する方言と、その理由 `why` |
| `[grammars]` | 設定が方言を拒否するときに、文法がどの本の一覧を読むか |

- 一覧の異なる新しいリリースには、`books` の最後の項目と、その前の本の `[[differs]]` を加えるだけでよく、Rust の変更は要りません。
- 次のものはエラーで、場所を示せるときは行番号が付きます（`tests/directive_sets.rs`）：未知のキー、リリース、規則、値。リリースの順ではない `books`。方言の重複。`[[differs]]`、`[[untold]]`、`[[list]]` の中の、ファイルにない方言や、そこに書けない本。同じ本の同じ方言に二つの一覧や二つの理由。設定のための `[[list]]` を持つ方言が、`each-dialect-from` より前の別の本に一覧も `[[untold]]` も持たないこと。`directives` のファイルにも `other-directives` にもない指令と、`other-directives` にあってどの一覧にもない指令。`[without-dialect]` が元に戻さない規則。一覧にない指令の `instead`。

## 転記と比較

種類の各組が一つの規則で、`true`、`false`、またはわからない、のいずれかです：

```toml
[move]                            # from, then to
decimal = { alphanumeric = true, national = false }

[compare]                         # the order does not matter
pointer = { integer = true }
```

種類は `group`、`alphabetic`、`alphanumeric`、`alphanumeric-edited`、`integer`、`decimal`、`computational-integer`、`computational-decimal`、`floating-point`、`numeric-edited`、`national`、`pointer`、`index` です。computational のものは 2 進またはパックです：IBM は文字で表された数値をテキストと比較しますが、これらは比較しません。`decimal` は小数部を持つ数値です。

`false` は問題です。わからない場合は、すべてのコンパイラがそれをできるわけではないという注記が出ます。`types` の 4 つの規則は定数と `STRING` に関するものです。[IBM.toml](../../../crates/cobaltite-rules/rules/IBM.toml) を参照してください。

IBM のものは、その Language Reference 6.4 の表によります。GnuCOBOL のものは、各組を `-std=default`、`ibm`、`mf` で測定しました。その他の方言は、この二つが一致するものだけを持ちます。以前は二つのことが誤っていました：数値と比較されるポインタがすべての方言で受け付けられていましたが、どちらもそれを許していません；また、テキストと比較されるパック数値が IBM で報告されていませんでした。

Micro Focus では、どの USAGE の整数も文字と比較できます："The numeric operand is treated as if it were moved to a USAGE DISPLAY item of the same size"（HRLHLHPDF60C）。

- `COMP`、`COMP-3`、`COMP-5`、`COMP-X` の項目は、符号なしの数字で比較します。文字への `MOVE` の結果と同じです（HRLHLHPDFA02）。
- 小数部を持つ数値は拒否します。作用対象は "must be an integer data item or an integer literal" だからです。
- `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` の項目は拒否します。数字項目か数字編集項目にしか転記できないからです（HRLHLHPDFA02）。
- その他の方言は、ここで 2 進項目とパック項目を拒否します。

Micro Focus の、数と数字編集項目についての `MOVE`（[利用者が直すもの](../using/numbers.md)）：

- 指標名と指標データ項目は `MOVE` の作用対象になりません（HRLHLHPDFA02）。実行前に拒否します。
- 数字だけの英数字定数は 38 桁までの符号なし整数です。整数を表さない定数はゼロになり、警告が出ます。`check` はエラー `check.moves.not-integer` を報告します（HRLHLHPDFA02）。符号や空白の付いた数字は拒否します（[UAR014](../unspecified-behaviour.md#登録済みの点)）。`RM` では文字をそのまま転記します。
- 数字の `ALL` は項目の文字位置の数まで繰り返し、符号なし整数として転記します（HRLHLHCLANU014F004）。`PIC 9(3)` への `ALL "12"` は 121 です。USAGE が `DISPLAY` でも `NATIONAL` でもない数では、結果が位置の数によって変わる場合に拒否します（[UAR015](../unspecified-behaviour.md#登録済みの点)）。
- 文字が PICTURE に合わない編集項目は、数としてはゼロです（HRLHLHPDFA02）。
- 数字定数による編集項目の `VALUE` は、その定数の `MOVE` と同じですが、`BLANK WHEN ZERO` には左右されません。`PIC ZZ9.99 BLANK WHEN ZERO` の `VALUE 0` は `  0.00` です。この項目のレベル 88 の数も、`SET` でも条件でも同じように編集します。文字の値はそのまま使います（HRLHLHPDFC03）。`BLANK WHEN ZERO` のある項目への定数 0 の `SET` だけは、既定では拒否します（[UDT061](../unspecified-behaviour.md#登録済みの点)）。符号のある定数は拒否します。それを持てるのは符号付きの数字項目だけだからです（HRLHLHPDF40R）。

## 文法の中の印

`%only(MF GC)` は、構文解析されるものを変えずに文法の一部に印を付けます。次のものも同じように働き、それが始める並びの終わりまで有効です：

| 印 | `Access` | 文は |
| --- | --- | --- |
| `%read` | `Read` | 値を使う |
| `%write` | `Write` | 古い値に依存しない値を与える |
| `%update` | `Update` | 古い値に依存する値を与える |
| `%readwrite` | `ReadWrite` | 値を使い、それから別の値を与える |
| `%length` | `Length` | 長さだけを使う |
| `%any` | `Any` | 何をしてもよい |

- **最も内側の印が有効です**。ただし `MOVE A TO B(I)` では、`B` の印が何であれ `I` は常に読まれます。条件、計算、関数の引数の中の項目も同様で、`LENGTH OF` の下では長さだけが意味を持ちます。
- 印は、`ON ERROR` の後のものなど、ほかの文には及びません。
- 利用者が追加する文では、**印がなければ `Any` です**。
- **`Cobol.kg` の文にはまだ印がありません**。それらが何をするかは [uses.rs](../../../crates/cobaltite-semantics/src/uses.rs) の表が示します。印があれば、代わりにそれが有効になります。そのため、内蔵の規則を置き換える規則には、違うことをする箇所にだけ印が必要です。
- 構文木はその印をノードに保持する（`Tree::access`）ので、`cobaltite_semantics::analyze` にはそれ以上何も必要ありません。印は XML には含まれず、問い合わせからは見えません。

オペランドの位置に関することではないので、Rust に残るもの：

- 両方の集団項目の項目に依存する `CORRESPONDING`。
- 文の中に名前のない効果：`FILE STATUS`、`SQLCODE`、表の長さ。`FILE STATUS` はすでに、ファイルを指定するどの文でも設定されます。利用者が追加した文でも同様です。

## 文法の一部だけを変える

`--grammars` のフォルダには内蔵ファイルのコピーは必要ありません。コピーではその後のすべての修正が反映されません。独自の名前を持つファイルが内蔵ファイルの一つを拡張し、違うものだけを持ちます。フォルダに `Our.kg` があれば、プリプロセッサの文が理解されます：

```
grammar Our extends Cobol.

extend def statement = fetchRateStatement end
extend def verb = FETCH-RATE end

def fetchRateStatement =
    FETCH-RATE ( %read identifier | literal ) INTO ( %write identifier )
end
```

- `extend def` は規則に追加します。規則自身が持つものより先に試されます。内蔵の規則の名前を持つ `def` はその規則を置き換えます。
- `Our` が拡張できるのは `Cobol`、`SQL`、`CICS`、`Directives`、`CobolPreprocessing` です。
- **新しいキーワードを引用符で囲まないでください**。引用符で囲まれた語は予約されないので、ピリオドのない `MOVE X TO Y FETCH-RATE A INTO B` では、`FETCH-RATE` は `MOVE` が設定するもう一つの項目になってしまいます。
- **新しい文は `verb` にも入れる必要があります**。そうしないと、ピリオドのない別の文の後で見つかりません。
- その中の名前は、ほかのどこでもと同じように探されます。[印](#文法の中の印)が、それを設定するのか使うのかを示します。

## 試してみる

### 1. すべての方言の記憶域の規則

7 つの方言すべてが規則ファイルになりました。大きさと境界合わせは、方言、用途、PICTURE、符号の 144,648 通りの組み合わせについて以前のコードと比較しました：違いはありませんでした。

本当のテストは、以前は持っていなかった GnuCOBOL の `-std=ibm` と `-std=mf` でした。これらは私たちが実行できるコンパイラのオプションなので、実行できないコンパイラのオプションの代わりになります。それらは `GC+IBM` と `GC+MF` であり、[compare_layouts.rs](../../../crates/cobaltite-semantics/examples/compare_layouts.rs) がそれらを cobc と比較します。その他の `-std` はレイアウトだけのファイルを持ちます。[gnucobol-layout.md](../dialects/gnucobol-layout.md#その他の構成) を参照してください。

わかったこと：

- **測定が必要です**。どちらのファイルも最初の版は誤っていました。cobc の構成ファイルに従っていたにもかかわらずです。`-std=ibm` では `COMP` だけが別の大きさになり、`COMP-5` はならず、形式はそれを表すことさえできませんでした。`-std=mf` では `SYNCHRONIZED` は効果がありません。
- 桁は少ないので、以前コードが計算していたこと（「最大値を収める最小のバイト数」）を表で表せます。
- すべてが数値ではありません。`PIC X(n) COMP-X`、`USAGE BIT`、`SYNCHRONIZED`、および項目の配置の方法には、名前の付いた選択肢が必要です。
- **実際上の限界は `placing` です**。GnuCOBOL は、別の数値ではなく別のアルゴリズムで遊びバイトを置きます（[gnucobol-layout.md](../dialects/gnucobol-layout.md) を参照）。三つ目の方法を持つコンパイラには Rust が必要です。
- `MF` と `HITACHI` で `sync` の規則を省くと、以前と同じ結果になります：境界合わせされた項目の位置はわかりません。

### 2. 難しい文の印

これは机上でしか試していません。内蔵の文法にはまだこれらの印がありません。

`ADD`：`TO` が何をするかは `GIVING` によって決まります。文法にはすでにそれぞれに対する選択肢があるので、印はそれに従うだけです：

```
where private def format2 =
    %not (CORRESPONDING | CORR)
    (%read identifier | literal)+
    [ to     : %read TO (identifier | literal) ]
    ( giving : GIVING (%write identifier [rounded])+ )
end

where private def format3 =
    %not (CORRESPONDING | CORR)
    (%read identifier | literal)+
    ( to : TO (%update identifier [rounded])+ )
end
```

`STRING` と `UNSTRING`：現在は、`INTO`、`POINTER`、`TALLYING` を探すためにオペランドの前のキーワードを調べています。印があればそれは不要です：

```
def stringStatement =
    STRING
    ( ( %read identifier | literal )
      [DELIMITED [BY] (SIZE | %read identifier | literal)] )+
    INTO (%write identifier) [[WITH] POINTER (%readwrite identifier)]
    ...

def unstringStatement =
    UNSTRING (%read identifier | %except(IBM ILE TANDEM ISO) literal)
    [ DELIMITED [BY] [ALL] (%read identifier | literal)
      ( OR [ALL] (%read identifier | literal) )* ]
    INTO (
      (%write identifier)
      [DELIMITER [IN] (%write identifier)]
      [COUNT [IN] (%write identifier)]
    )+
    [[WITH] POINTER (%readwrite identifier)]
    [TALLYING [IN] (%update identifier)]
    ...
```

`CALL`：`arg` は三つすべてで同じ規則なので、その印は外から来なければなりません：

```
where def byReference =  %any  [[BY] REFERENCE] (modifier | arg)+  end
where def byContent   =  %read [BY] CONTENT     (modifier | arg)+  end
where def byValue     =  %except(ISO<2002) %read [BY] VALUE (modifier | arg)+  end
```

`READ`：`INTO (%write identifier_format2)` と `KEY [IS] (%read qualifiedDataName)`。

`SET`：名前は、それに何が起こるかを示す語の*前に*来ます。規則を選択肢に分割しなければなりません：

```
( (%update setTarget)+ ( up:   UP   BY (%read identifier | integer)
                       | down: DOWN BY (%read identifier | integer) )
| (%write setTarget)+ ( to: ... )
)
```

わかったこと：

- 6 つすべてが書けます。`WRITE ... FROM` と `INSPECT` は `SET` のように分割しなければなりません。
- 分割すると、パーサーは名前を二度読みます。頻繁に使われる `WRITE` と `INSPECT` についてはこれを測定する必要があります。
- 利用者の XPath の問い合わせが構文木に依存しているので、分割で構文木が変わってはなりません。文法のテストでそれがわかります。
- 印が示すのは、何が読まれ、何が書かれるかだけです。たとえばオペランドが整数でなければならないことは `types.rs` に残ります。そのような印は後で追加できるかもしれません。

### 3. 独自のオプションと文を持つ利用者

`IBMCOMP` 付きの Micro Focus と、文 `FETCH-RATE currency INTO rate` を持つプリプロセッサ。利用者は次のものを書くことになります：

1. [例](#例)のような `our-mf.toml`：数行です。これは今動きます。
2. [上述](#文法の一部だけを変える)のような `Our.kg`。これは今、次の印付きで動きます：

   ```
   def fetchRateStatement =
       FETCH-RATE (%read identifier | literal) INTO (%write identifier)
   end
   ```
3. `cobaltite.toml` に、規則ファイルと `Our.kg` のフォルダ。

わかったこと：

- 最初の版ではキーワードが引用符で囲まれており、文が見つからなかった理由は何も示されませんでした。小さなプログラムで試すことは、規則についてと同じくここでも必要です。
- 知らない文の後は、制御はそのまま続くものとみなされます。プログラムを終了させる文や段落へ移る文は記述できません。それにも印が必要かもしれません。

## 実行時の規則

実行されたときにプログラムが何をするかは、セクション `run`、`run.files`、`run.sort` にあります：`inspect = "by-phrase"` または `"by-position"` のような規則です。二つのファイル [IBM-run](../../../crates/cobaltite-rules/rules/IBM-run.toml) と [GC-run](../../../crates/cobaltite-rules/rules/GC-run.toml) がそのすべてを持ち、方言 `IBM` と `GC` がそれを拡張します。各規則の意味は [run.rs](../../../crates/cobaltite-rules/src/run.rs) にあります。

### ソース中のオプション

`CBL TRUNC(BIN)` のようなソース中のオプションは、それが対象とするプログラムの規則を変更します。[options.rs](../../../crates/cobaltite-rules/src/options.rs) を参照してください。それらはすべての規則ファイルより優先され、そのときの規則の根拠はそのオプションのものになります。[それらが何をするかはこちらです](../dialects/compatibility/options.md#ソース中のオプション)。次の値は IBM のオプションのためのもので、ファイルに書くこともできます：

- `arithmetic = "limited-31"`：`limited` と同じですが 31 桁です。`ARITH(EXTEND)` のためのものです。これと一緒に `max-digits` は 31 にすべきです。どちらも、桁が多すぎる途中の結果は先頭の桁を失い、警告を出しますが、桁あふれではありません（[影響](../using/other-results.md#30-桁を超える途中の結果)）。
- `arithmetic = "os-vs"`：OS/VS COBOL の中間結果（GC26-3857-3 の付録 D）で、Micro Focus の `ARITHMETIC"OSVS"` のためのものです。[compatibility.md](../dialects/compatibility/options.md#ソース中のオプション) を参照してください。これと一緒に `max-digits` は 18 にすべきです。
- `display-numbers = "sign-in-front"`：`DISPLAY` は符号を独立した文字として表示します。`DISPSIGN(SEP)` のためのものです。
- `display-numbers = "micro-focus-compat"` と `"micro-focus-sep"`：`"micro-focus"` と同じで、符号は最後の数字の中か前に付きます。IBM メインフレームの方言での Micro Focus の `DISPSIGN"COMPAT"` と `"SEP"` のためのものです（GUID-D16C5A95）。
- `display-numbers = "micro-focus-comp-3-compat"` と `"micro-focus-as-stored"`：`"micro-focus"` と同じで、`DISPSIGN` のない IBM メインフレームの指令と方言のためのものです。どちらでも符号付きの `COMP-3` は登録された点 [`UDT078`](../unspecified-behaviour.md#登録済みの点) です。後のほうは 3.0 のもので、`USAGE DISPLAY` の数字に含まれる符号を格納されているまま表示します（Visual COBOL 3.0 のリリースノート、2879364）。
- `integer-dates = "lilian"`：関数の 1 日目は 1601 年 1 月 1 日ではなく 1582 年 10 月 15 日です。`INTDATE(LILIAN)` のためのものです。
- `quote = "apostrophe"`：表意定数 `QUOTE` が何であるか。`APOST` のためのものです。

Micro Focus では、ソース外の指令がソースの指令より先に来ます：`cobol.dir`、`cob` のオプション、`cobaltite.toml` とコマンド行の指令です。選んだレベルのマニュアルにない `cobol.dir` の指令は、2.3 Update 1 より前の Enterprise Developer 2.1 ～ 2.3 と Server Express 4.0 SP2 では注意 `PRT002` を出して飛ばします。これらのコンパイラはそれを飛ばしてコンパイルを続けるからです（HHBUCHCOMP09）。ほかのレベルでは拒否します。単一引用符で囲んだパラメータ（`OOCTRL'-W'` など）はどこでも拒否します。[詳細](../evidence/micro-focus.md#mf-directive-quotes)。

### COBOL 85 規格

[ISO1985](../../../crates/cobaltite-rules/rules/ISO1985.toml) は `--dialect ISO:1985`、つまり COBOL 85 規格のためのものです。

- 規格が述べることを、各規則について[その本文](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf)のページとともに持ち、規格が何かをコンパイラに委ねている箇所では `GC` を拡張し、根拠は `open` です。
- 関数の追補はその本文にはありません。
- これは `cobc -std=cobol85` と同じではありません。`probe` のプログラムによれば、そちらは `run` の規則のうち三つだけが cobc の既定と異なります：`independent-segments`（そのときは規格どおり）、`data-without-value`、`files.assigned-name` です。
- COBOL 85 のテストスイートのうち 4 つのテストは、[これを使ってもまだ失敗します](../dialects/compatibility/README.md#cobol-85-テストスイート)。

### Micro Focus

[MF-run](../../../crates/cobaltite-rules/rules/MF-run.toml) は `MF` が拡張するもので、規則の大部分を持ち、その多くは Visual COBOL 8.0 のマニュアルとその既定の指令によるものです。

- それぞれがその記載ページを示します。
- 残りの規則はわかっておらず、ファイルにその理由があります。一部しかわかっていない `display-numbers` についても、ファイルに理由があります。これらに依存するプログラムはわずかです。そのようなプログラムは規則の名前とともに拒否され、それ以外はすべて実行されます。
- わかっているかどうかにかかわらず、どの規則もテストで固定されています：`crates/cobaltite-rules/probe` のプログラムをこれらの規則で実行し、その値を出すか、わかっていないものなら拒否されなければなりません。`crates/cobaltite-interp/tests/micro_focus_probes.rs` の `every_rule_of_micro_focus_is_tested` は、プローブもテストもない規則があると失敗し、それぞれに記載ページか調べた内容があります。

Fujitsu にはそのような規則はありません。Hitachi COBOL2002 には[後述](#hitachi-cobol2002)の規則があります。

ここにあるすべてのマニュアルを調べても、Micro Focus についてまだわからないもの：

- 別のプログラムの中のプログラムが自分の `SORT-RETURN` を持つかどうか（`sort.sort-return`）。最も外側のプログラムで `GLOBAL` とされるのは `JSON-CODE` と `JSON-STATUS` だけです（HRLHLHCLANU020）。
- 符号付きの、`COMP"UNPACKED"` での `COMP` と `COMP2"DECIMAL"` での `COMP-2` について `DISPLAY` が何を表示するか：分離した符号を持つことしか述べられていません（HRLHLHPDF80D）。
- `COMP-1` と `COMP-2` が 40 桁の演算にどう加わるか、整数でない指数を含めて。これらは 6 から 7 桁、15 から 16 桁の IEEE の数で（Object COBOL 4.1 の Programmer's Guide 1.4、HP MPE/iX の User Guide）、指数は 2 桁だけです（Server Express 2.0 の Programmer's Guide 1.3）、浮動小数点の演算の結果は常に丸められます（Net Express 4.0 の lrpdf6）が、どの精度で演算するかは述べられていません。これは登録済みの点 `UAR001` で、受け取り側項目では[違いが出る場合](../unspecified-behaviour.md)だけ問題になります：`--unspecified UAR001=unguaranteed` では 40 桁のレジスタを使い、項目は正確な値で入り、浮動小数点の受取り側は最も近い数に丸めます（[根拠](../evidence/micro-focus.md#mf-floating-items)）。
- 数値関数の桁はその表現で定まっており、Micro Focus では `PIC SV9(39)ES9(4)` です（HRLHLHCLANU038、pzm1742953020927）。十の近似関数は点 `UAR012` です（[ガイド](../using/strings-functions.md)）。

これらに依存するプログラムは拒否されます。USAGE `DISPLAY` の正の数の末尾に `+` が付くことは、分離した符号から推論したもので、そのとおりに行います。

`COMP-1` と `COMP-2` の `MOVE` と、式がそのような項目 1 つだけの `COMPUTE` は定まっていて、実行します（[根拠](../../evidence/micro-focus.md#mf-move-floating)、[ガイド](../using/floating-moves.md)）：

- 固定小数点の項目へは、正確な 2 進の値を切り捨て、丸めません。8.7 は `PIC 9V9` で 8.6 になります。`ROUNDED` 付きの `COMPUTE` では 8.7 です。
- `COMP-1` と `COMP-2` の項目へは、最も近い 2 進の数を格納します。1.1 は 1.1 のまま戻ります。

調べたマニュアル：

- Visual COBOL と Enterprise Developer 3.0 から 11.0 の日本語の言語リファレンス
- Net Express 3.0、3.1、4.0 と、文を含む 5.0
- Server Express 1.0、Programmer's Guide・File Handling・Error Messages を含む 2.0、2.2 SP1、4.0 SP2 のすべて（言語リファレンス、Programmer's Guide、File Handling、Error Messages、指令）、5.0
- Object COBOL 4.1 とその Programmer's Guide、UNIX 版 4.1.20
- HP MPE/iX の COBOL for UNIX 5.0
- ここにある Net Express 5.1 と 6.0、Server Express 5.1 と 6.0、Enterprise Developer 2.1、REUZE Developer 6.0、UNIX 版 Studio Enterprise Edition 6.0 のページ
- Mainframe Express 2.5 SP1 と 3.0、Server Express 2.0.11 SP1、4.0 と英語の 4.0 SP1、Object COBOL Developer Suite 4.1.40 と 4.2、Net Express 5.0 WrapPack 3 と 5.1 WrapPack 1、英語の Enterprise Developer 2.1：これ以上のことは書いていない（[evidence.md](../evidence/micro-focus.md#mf-old-manuals-download)）

次の規則には、Micro Focus だけの値があります：

- `arithmetic = "40-digits"`：40 桁の 10 進浮動小数点で計算します。
  - 古い本の一冊だけ数が違います：Server Express 2.0.11 SP1（`lrpdf6.htm`）では `ARITHMETIC"MF"` が "evaluates each intermediate result using an internal floating-point register of 38 decimal digits" とあります。ここにあるこの文のほかの 24 の写し（Net Express 4.0 から 5.1 WrapPack 1、Server Express 2.2 SP1 から 5.1 WrapPack 2、Mainframe Express 3.0、Enterprise Developer 2.1 HRLHLPDF603S005、Visual COBOL 11.0 と 12.0）は 40 です。事実の記録だけで、規則は 3.0 以降のためのもので 40 のままです。
- `files.length-of-record = "micro-focus"`：長さの異なるレコードを持つファイルは独自のヘッダを持ちます。
- `files.record-contains = "fixed"`：そのようなファイルを作るのは `RECORD VARYING` と `RECORDING MODE V` だけです。
  - `"by-records"`：`"all-records"` と同じですが、数が 1 つの `RECORD CONTAINS` は、異なる長さで記述されたレコードを同じ長さにしません（`RECMODE"OSVS"`、HRCDRHCDIR5H）。
- `occurs-count`：集団項目の長さまたは表全体を使うところで、`DEPENDING ON` の後の項目がどの値を持てるか。それ以外の値では実行が終わります（[影響を受けるプログラム](../using/occurs-count.md)）。最初の二つの値では、0 から最初の数より小さい回数までが `URR060` の点なので、`--unspecified URR060=unguaranteed` で使えます。
  - `"in-range"`：`OCCURS` の最初の数から 2 番目の数まで（Enterprise COBOL 6.4 Language Reference、p. 205、X3.23-1985、VI-27）。
  - `"zero-for-one"`：同じですが、最初の数が 1 なら 0 も使えます（Micro Focus、HRLHLHPDF40F と abk1742952287635 の例）。
  - `"in-range-or-ends"`：`"in-range"` と同じですが、それ以外の回数にマニュアルがエラーを定めているので、この点ではありません（RM/COBOL、LRM p. 121 と User's Guide のエラー 102）。
  - `"up-to-maximum"`：0 から 2 番目の数まで（`-debug` のない GnuCOBOL、実測）。
- `initialize-depending`：回数を持つ項目が集団の外にあるとき、`OCCURS DEPENDING ON` のある集団項目の `INITIALIZE` がいくつの反復を設定するか。
  - `"as-receiver"`：その集団への `MOVE` と同じで、現在の回数まで（GnuCOBOL は実測、RM/COBOL は LRM p. 335、Micro Focus は Net Express 4.0 と Server Express 4.0 SP1 から 6.0 まで HRLHLHPDF90B）。Micro Focus の `ODOSLIDE` があると `URR059` として拒否します。
  - `"forbidden"`：拒否します。表の一つの反復も同じです（それより前の Micro Focus は lrpdf9、X3.23-1985 は VI-91）。
  - `"forbidden-for-groups"`：このような表を含む集団項目は拒否しますが、一つの反復は拒否しません（Enterprise COBOL 6.4 Language Reference、p. 351）。
  - `"all"`：ありうるすべての反復。`ODOSLIDE` があると拒否します（Micro Focus の 7.0 以降、HRLHLHPDF90B。[影響を受けるプログラム](../using/initialize-depending.md)）。
- `types.computed-subscripts`：算術式である添字に何を書けるか。結果は切り捨てられます。
  - `"truncated"`：どの数でもよい（Micro Focus、HRLHLHCLANU045F002。`ISO:1985`）。
  - `"of-integers"`：整数だけで、小数部のある項目は拒否します（GnuCOBOL、実測）。
  - `"none"`：このような添字を拒否します（IBM、RM/COBOL、Fujitsu、Hitachi）。
- `types.sort-table-by-indexes = true`：ほかの表の中の表を添字なしで `SORT` すると、外側の各表の最初の指標が示す反復を整列します（Micro Focus、HRLHLHPDFC04）。そうでなければ添字を書く必要があります。
- `types.sort-places = "restricted"`：宣言部分と、`SORT` または `MERGE` の手続きの中で、ファイルの `SORT` と `MERGE` を拒否し、一つの `MERGE` に同じファイルを二度書くことも拒否します（Micro Focus、HRLHLHPDFC04 と HRLHLHPDFA01。Enterprise COBOL 6.4 Language Reference、396 ページと 453 ページ。RM/COBOL、LRM 410 ページ。X3.23-1985、XI-16）。`"any"`：拒否しません（ほかの方言）。
- `types.sort-registers`：グラフのデータフローで `SORT-CONTROL`、`SORT-CORE-SIZE`、`SORT-FILE-SIZE`、`SORT-MESSAGE`、`SORT-MODE-SIZE` が何であるか。
  - `"read-by-sort"`：ファイルの `SORT` と `MERGE` は、プログラムが転記した値を読みます（Enterprise COBOL 6.4 Language Reference、21 ～ 30 ページ）。
  - `"constant"`：空白かゼロだけを持ち、自分からこれらを読む文はありません（Micro Focus、HRLHLHCLANU020）。
  - 値がないとき（ほかの方言）、グラフでは `unknown` になります。
- `performs-left`：`GO TO` で抜けた `PERFORM`、または自分の中でもう一度実行される `PERFORM` がどうなるか（[ガイド](../using/control-flow.md)）。
  - `"stay-active"`：有効なままで、`PERFORM … TIMES` は実行ごとに自分の回数を持ちます（Micro Focus、HRLHLHPDFB01）。
  - `"stay-active-with-one-count"`：同じですが、回数はすべての実行で 1 つです（GnuCOBOL、実測）。
  - `"any-end-comes-back"`：それに加えて、有効などの `PERFORM` の範囲の終わりでも戻ります（GnuCOBOL の `-std=ibm` と `-std=mvs`、実測）。
  - `"end-when-repeated"`：同じ `PERFORM` をもう一度実行すると、それとその後のすべてが終わります（IBM と RM/COBOL。マニュアルには記述がありません）。
- `moved-floats`：`COMP-1` や `COMP-2` の項目が正確に持てない数を `MOVE` や `VALUE` で受けるときの値：`"nearest"` は最も近い数（Micro Focus、[ガイド](../using/floating-moves.md)。IBM では仮定）、`"toward-zero"` はゼロの方向の数（GnuCOBOL）。
- `types.any-length`：プログラムの仮引数が `ANY LENGTH` を持てる場所。持てるとき、その長さは各 `CALL` の引数の長さになります（5.0 以降の HRLHLHPDF403、Net Express 4.0 の lrpdf4、[ガイド](../using/any-length.md)）。
  - `"contained"`：ほかのプログラムに含まれるプログラムだけ（Visual COBOL と Enterprise Developer 2.1 から 4.0）。
  - `"programs"`：最外部プログラムも（Visual COBOL と Enterprise Developer 5.0 以降、版のない Micro Focus）。
  - `"not-taken"`：不可（ほかの方言）。
- `types.chain`：`CHAIN` 文と `PROCEDURE DIVISION CHAINING` の見出しがどの規則に従うか：`"micro-focus"`（HRLHLHPDF806、[ガイド](../using/calls.md#chain)）または `"refused"`（ほかの方言）。
- `types.unbounded-receiver`：`OCCURS UNBOUNDED` のある集団項目が受取り側で、その反復回数が集団の中にあるときの長さ。
  - `"actual-length"`：その回数による長さ（Enterprise COBOL 6.5 Language Reference、p. 210）。
  - `"not-told"`：このとき受取り側は最大の長さになりますが、このような集団にはそれがありません（Micro Focus、HRLHLHPDF40F。ほかの方言も同じ）。`URR069` の点を受け入れないかぎり、それとして拒否します。
  - `"beyond-storage"`：cobc 3.2 が記憶域の後ろまで書くため、拒否します（GnuCOBOL、実測）。
- `types.occurs-unbounded`：`OCCURS UNBOUNDED` があるか（Micro Focus の 3.0 以降、HRLHLHPDF40F。Enterprise COBOL 6.5 Language Reference、p. 209。cobc 3.2 で実測）。`types.unbounded-byte-length`：`FUNCTION BYTE-LENGTH` が `LENGTH` と同じくそれを持つ集団を受け取るか（p. 547）。
- `types.length-of-element-alone`：表の要素の `LENGTH OF` に添字が要らず、一つの反復の長さになるか（Enterprise COBOL 6.5 Language Reference、p. 23）。
- `types.composite-subscripts = true`：項目の添字をまとめて検査し、指す場所が表の中にあることを求めます（Micro Focus、HRCDRHCDIR1H）。`false`：どの添字も 1 からその反復回数までであることを求めます（ほかの方言）。
- `types.inspect-trailing`：`INSPECT` に `TRAILING` があるか。
  - `"format"`：独立した形式で、句は一つだけ、`BEFORE` と `AFTER` はなく、対象は一文字です（Micro Focus の level 16 以降、HRLHLHPDF90C）。
  - `"phrase"`：`ALL` や `LEADING` と同じ句です（GnuCOBOL、実測）。
  - `"none"`：拒否します（ほかの方言と、level 16 より前の Micro Focus）。
- `types.constant-signs`：レベル 78 の `VALUE` で、`10 -1` のように作用対象の後にあり、数字がすぐ続く符号が何か。
  - `"numbers"`：二つ目の数なので、その定数を拒否します（Micro Focus、HRLHLPDF603S001）。
  - `"operators"`：演算子です（GnuCOBOL、実測。ほかの方言）。
- `types.initialize-phrases = true`：`INITIALIZE` に `WITH FILLER`、`TO VALUE`、`TO DEFAULT` を書けます（Micro Focus、HRLHLHPDF90B）。`false`：それらがあると拒否します（ほかの方言）。
- `types.sort-by-ebcdic-alphabet = true`：`SORT` と `MERGE` の `COLLATING SEQUENCE` に `IS EBCDIC` のアルファベットを指定できます（Micro Focus、HRLHLHPDF205）。`false`：拒否します（ほかの方言）。
- `types.functions-by-repository = true`：`REPOSITORY` 段落に書いた組み込み関数は `FUNCTION` なしで使え、プログラムの名前にその関数の名前は使えません（Micro Focus、Net Express 3.1 と Server Express 2.0 から、HRLHLHPDF206）。`false`：この段落は `run` に影響しません（ほかの方言と、それより前の版）。
- `types.optional-procedure-division = true`：手続き部のないプログラムは実行でき、何もしません（Micro Focus、HRLHLHPDF601）。`false`：拒否します（ほかの方言）。別のソース単位の見出しより前にある部は、実行を始めるソースでは拒否し、ほかのソースでは `CALL` にとってプログラムではありません（HRLHLHPDF101）。その単位の `PROGRAM-ID` を取り込むときは、どのソースでも拒否します。
- `types.programs-named-by-file = true`：ファイルの最初のプログラムに `PROGRAM-ID` がなければ、ファイルの名前がその名前です（Micro Focus、HRLHLHPDFX01）。`false`：名前がなく、拒否します（ほかの方言）。
- `types.table-values = true`：`FROM` と `TO` のある `VALUE` は表の各要素に初期値を与えます（Micro Focus のレベル 12 から、HRLHLHPDF40R）。`false`：拒否します（ほかの方言）。
- `types.comp-5-characters`：GnuCOBOL と Micro Focus で、`COMP-5` の `PIC X(n)` が数値かどうか。
  - `"text"`：文字です（ほかの方言と、COMP-5 がパック十進である GC+GCOS。実測）。
  - `"number"`：バイトが収めるすべてを数値として持ち、レベル 88 があっても同じです（Micro Focus、HRLHLHPDF40Q）。
  - `"number-without-level-88"`：数値ですが、直下にレベル 88 がある項目は文字のままです（GnuCOBOL、cobc 3.2 で実測）。
- `types.texts-in-binary-groups = true`：`COMP` または `COMP-3` の集団の中で PICTURE が数字でない項目は `DISPLAY` です。`COMP-5` の集団の中の編集項目も同じです（Micro Focus、HRLHLHPDF40Q）。`false`：集団の用途になり、PICTURE がそれに合いません（ほかの方言）。
- `types.renames-of-renames = true`：レベル 66 は、その前にある別のレベル 66 を再命名できます（Micro Focus：Server Express は 2.2 から、すべての版でレベル 12 から、HRLHLHPDF40L）。`false`：拒否します（ほかの方言と、それより前の版）。
- `files.into-with-varying`：`FD` または `SD` に `RECORD VARYING` があるとき、`READ` と `RETURN` の `INTO` がレコードをどう転記するか。
  - `"group"`：変換せず、集団項目として転記します（規格 X3.23-1985 VII-45、IBM の Enterprise COBOL 4.2 と 6.5）。
  - `"group-except-lines"`：同じですが、句に効果のない行順ファイルでは `MOVE` の規則に従います（Micro Focus、HRLHLHPDFB04、HRLHLHPDF40I）。
  - `"move"`：句のないファイルと同じです（GnuCOBOL、cobc 3.2 で実測）。
  - GnuCOBOL は句の有無にかかわらず、記述がどうであれレコードの文字を転記します。12.3 の入った `PIC 9(3)V9` は数では 123 です（実測）。
- `files.longer-in-indd-outdd`：`INDD` と `OUTDD` のファイルのレコードに入りきらない文字がどうなるか。
  - `"cut"`：捨てます（Object COBOL 4.1、cyadir の `SYSIN`）。
  - `"as-statement"`：`ACCEPT` は `READ` と同じく止まり、`DISPLAY` は次のレコードに続きます（Net Express 3.0 と Server Express 2.0 以降、HRCDRHCDIR3O、HRCDRHCDIR4Z、HRLHLHPDF80D）。[INDD のファイルからの ACCEPT](../dialects/compatibility/option-effects.md#indd-のファイルからの-accept) を参照。
- `files.advancing-names = "as-after-1"`：`C01` から `C12`、`S01` から `S05`、`CSP` を付けた `ADVANCING` は、文が `BEFORE` と述べていても `AFTER ADVANCING 1 LINE` として働きます。Object COBOL 4.1 の DOS、Windows、OS/2 での動作です（そのプログラマーズ ガイド `prdevc.htm`）。
- `files.same-area = "storage"`：`SAME AREA` のファイルは、編成にかかわらず、すべての記憶域を、したがってそのレコードを共有します。
- `reports = "micro-focus"`：COBOL 85 と同じですが、ページは改ページの代わりに `PAGE LIMIT` までの空行で終わり、最初のページの前には何も来ません。
- `reports = "ibm"`：印刷は COBOL 85 と同じです。`UPON` のない `SUM` の項目が DETAIL の `SOURCE` であれば、その DETAIL についてだけ加算します。レポート名を書いた `GENERATE` は、DETAIL ごとに一つあるのと同じように加算します（COBOL Report Writer Precompiler、SC26-4301-03、183 と 214 ページ）。`SUM` のある項目を修飾できるのはレポート名だけで、その集団は修飾できません（312 ページ）。[合計](../using/report-totals.md)を参照。
- `reports = "gnucobol"`：cobc 3.2 と同じように印刷します。レポート名は何も修飾せず、`SUM` のある項目はその集団で修飾できます（実測）。
- `json-all-suppressed`：`SUPPRESS` が `FROM` の集団項目に何も残さないとき、`JSON GENERATE` がその集団項目に何を書くか（[ガイド](../using/json-null.md#suppress-が集団項目に何も残さないときmicro-focus)）。
  - `"null"`：`null` を書きます（Micro Focus 3.0、GUID-EA039140）。
  - `"empty-object"`：`{}` を書きます（Micro Focus の 4.0 以降、GUID-EA039140 と bo4qNheOXKz7ZQdSPlaI1g。IBM と GnuCOBOL）。
  - 規則ファイルにこれがないときは、`SUPPRESS` のある `JSON GENERATE` だけを拒否します。
- `external-record-names`：`EXTERNAL` のレコードで、`AS` または `BY` の後の定数の大文字と小文字を区別するか（[ガイド](../using/calls.md#external-as-の大文字と小文字)）。
  - `"same-case"`：`"rec"` と `"REC"` は二つのレコードです（Micro Focus、HRLHLHCLANU005）。
  - `"any-case"`：一つのレコードです（ほかの方言）。
  - 規則ファイルにこれがないときは、そのような定数のある `EXTERNAL` のレコードだけを拒否します。ファイルには `files.external-names` があります。
- `literals-of-add`：GnuCOBOL で算術文の 1 オペランドに複数のリテラルがある場合の扱い。`"together"` はその和を 1 つの整数とし、項目の後にリテラル 0 が続くものはその項目とする。`"apart"`（GnuCOBOL の `-std=acu`）は 2 オペランドで、結果は絶対値（実測；[ガイド](../using/other-results.md#gnucobol-の-2-進項目に整数を一つ加える)）。
- `renames-moves`：複数の項目または集団を改名するレベル 66 が `MOVE` で何になるか。集団だけを改名するものについては、各国語項目との比較や `GIVING` の後など、集団かどうかで変わるすべての場所でもこれで決まります（[ガイド](../using/move.md#複数の項目または集団のレベル-66)）。
  - `"group"`：集団項目で、バイトを移します（GnuCOBOL 以外のすべての方言。HRLHLHPDF40L）。
  - `"alphanumeric"`：英数字項目です（GnuCOBOL。cobc 3.2 で実測）。
  - 規則ファイルにこれがないときは、このようなレベル 66 と文字とビットデータ項目以外の項目との間の転記、`CHAIN USING` に渡すもの、集団だけを改名するレベル 66 をビットデータ項目との間で移すもの、各国語、DBCS、ビットデータ項目と比較するもの、`DBSPACE"MIXED"` で文字と比較するもの、`REPLACING BOOLEAN BY` の後に書くもの、`STOP RUN`、`EXIT PROGRAM`、`GOBACK` の `GIVING` の後に書くものだけを拒否します。
- `string-operands = "checked"`：次のものはエラーです：`STRING` の送り先の集団項目、テキストの長さが入らない `POINTER`、`DELIMITED BY` のない `DELIMITER IN` と `COUNT IN`、`REVERSE`、`UPPER-CASE`、`LOWER-CASE`、`TRIM` の引数の数字（HRLHLHPDFC07、HRLHLHPDFC0B、HRLHLHPDF71A）。[何を直すか](../using/strings-functions.md)を参照。
- `fractional-position = "cut-or-rounded"`：部分参照の開始位置や長さが整数でないとき、固定小数点では切り捨て、浮動小数点では四捨五入します（HRLHLHCLANU045F005）。`"not-supported"` では実行がそこで止まります。
- `unstring = "any-usage"`：`UNSTRING` の各部分は、浮動小数点以外のどの `USAGE` の数字項目にも、編集項目にも、`MOVE` と同じように入ります（HRLHLHPDFC0B）。`"display-only"` では項目は `USAGE DISPLAY` でなければなりません。
- `numval-comma = "exchanged"`：`DECIMAL-POINT IS COMMA` があるとき、`NUMVAL`、`NUMVAL-C`、`NUMVAL-F` とその検査関数の引数で、コンマとピリオドが入れ替わります（HRLHLHPDF710、HRLHLHPDF711、GUID-5166B535）。`"not-supported"` では、そのときこれらの関数を拒否します。
- `numval-f-sign = "before-and-in-exponent"`：`NUMVAL-F` の指数には符号が必要です。[NUMVAL-F](../dialects/compatibility/national-dbcs.md) を参照。
- `comp-5 = "wraps"`（`COMP-5` と `COMP-X` 用）：PICTURE に符号がなくても負の数を 2 の補数として受け取り、サイズエラーがあるかどうかは PICTURE の桁によります。
  - その `VALUE` は PICTURE ではなくバイト数で制限されます：`PIC 9(4) COMP-5 VALUE H"8AE9"` は 35561 で、COMP-5 のバイト順で E9 8A と格納されます（COMP-X はビッグエンディアンで 8A E9）。
  - なお拒否するもの：バイトに収まらない値（`PIC S9(4) COMP-5 VALUE H"8AE9"`、`PIC 99 COMP-X VALUE 256`）、S のない負の値、ゼロでない小数桁が落ちる値。
  - `COMP`、`BINARY`、`COMP-3`、`DISPLAY` は PICTURE の制限のままです（TRUNC"ANSI"、HRCDRHCDIR73）。
  - `"wraps"` はバイトの中に格納される場合だけです：算術文の結果がバイトを超えると値は未定義です。下の `size-error-bytes` を参照。
  - 根拠：HRLHLHCLANU943（COMP-5 と COMP-X を制限するのは 9 の数ではなく記憶域で、TRUNC は効かない）、HRLHLHPDF40R（VALUE は "the range of values indicated by the PICTURE clause or the USAGE clause" の中）、Server Express 4.0 SP2 の例 `pic 99 comp-x value 255` と `pic 9(2) comp-x value 126`（`uisckb.htm`、`uiadis.htm`）。調査記録は [evidence.md](../evidence/micro-focus.md#mf-comp5-value-storage)。
  - テスト `mf_comp5_value_above_picture_fits_storage_hrlhlhclanu943`、`mf_comp5_value_decimal_above_picture_hrlhlhclanu943`、`mf_comp5_signed_value_beyond_storage_refused_hrlhlhclanu943`、`mf_compx_value_above_picture_uisckb`、`mf_comp_value_above_picture_still_refused_hrlhlhpdf40r`（インタープリター、`micro_focus.rs`）。
- 符号なしの 16 バイトの 2 進項目で最上位ビットが 1 のものは、2 ** 127 以上の数を持ちます。この数は格納できますが、39 桁を収める余地がないため、読み取り時に拒否します（`ON SIZE ERROR` があっても同じです）。負の数になることはありません。
  - Micro Focus では `BINARY (16)` と `COMP-5 (16)` で生じます。バイト数は 1 から 16、桁数は最大 38 です（HRLHLHPDF40Q）。37 桁か 38 桁、または `X(16)` の `COMP-5` と `COMP-X` でも生じます（HRLHLHCLANU935）。このような項目は "the largest binary number for which the allocated storage has space" まで保持します（HRLHLHCLANU943）。
  - RM/COBOL は 19 から 30 桁に 16 バイトを使います。"the value is always interpreted as a positive number"（User's Guide 12、466-467 ページ）。
  - GnuCOBOL で 16 バイトになるのは 37 桁か 38 桁の `COMP-X` だけで、これは実行しません。cobc 3.2 はそこでバッファオーバーフローにより終了します。IBM は最大 18 桁で、8 バイトです。
  - テスト `sixteen_bytes_without_a_sign_hrlhlhpdf40q`（ランタイムとインタープリター）、`sixteen_bytes_without_a_sign`（RM/COBOL）、`more_than_eight_bytes_hrlhlhpdf40q`（Java）、`binary-sixteen-bytes-mf`（コンパイル）。
- `comp-5-moves = "as-others"`：`COMP-5` 項目への `MOVE` は、他の文と同じように数を格納します。
  - `TRUNC"ACU"` はこれを `"picture"` にします：数は 10 進でピクチャの桁数に切り捨てられます。[互換性](../dialects/compatibility/options.md#ソース中のオプション)を参照。
  - 他の方言も `"as-others"` です。
- `size-error-decimal`、`size-error-binary`、`size-error-bytes = "undefined"`：`ON SIZE ERROR` なしでサイズエラーが起きたとき、Micro Focus がターゲットの値を未定義とする場合、プログラムは何も格納する前にエラーで終わります。文書にある三つの場合は実行されます。
  - 一般の規則：「When a size error condition occurs, the value of those resultant-identifier(s) affected is undefined」（Visual COBOL 11.0 の yaGIFm~isanvDJYFRzN45g、HRLHLHPDF60TU902。Net Express 3.0 まで同じ）。`ON SIZE ERROR` があればターゲットは変わりません（X~izEPBZ_fizqEGvwTzZCw）。
  - `HOSTARITHMETIC` は `size-error-decimal = "host-arithmetic"` にします：浮動小数点のソースも `**` も組み込み関数もなく、オペランドと中間結果が 31 桁を超えないとき、`DISPLAY` または `COMP-3` のターゲットは上位の桁を切り捨てます（HRCDRHCDIR8C）。それ以外の場合と、ページが挙げない数字編集項目と national のターゲットでは、値は未定義のままです。
  - パラメーターなしの `TRUNC` は `size-error-binary = "cut"` にします：`COMP`、`BINARY`、`COMP-4` は 10 進でピクチャに切り捨てられ、`PIC 99 COMP` の 13 + 150 は 63 です（HRCDRHCDIR73、e_tGrNvvqQi1SuyfwFUsHw）。既定の `TRUNC"ANSI"` では結果は予測できません（HRCDRHCDIR73）。
  - `ON SIZE ERROR` があるときは、`NOTRUNC` の 2 進項目のバイトではなく PICTURE が決めます："Regardless of the setting of any directive, an arithmetic statement gives the size error condition if the result has more decimal digits than specified in the PICTURE"（HRLHLHCLANU939）。`PIC 99 COMP` の 13 + 150 は桁あふれで、13 のままです。`NOT ON SIZE ERROR` だけのときは項目が 163 になり、その句は実行しません。
  - `NOTRUNC` の 2 進項目、`COMP-5`、`COMP-X` は、結果がバイトに収まる間は結果全体を保ちます（e_tGrNvvqQi1SuyfwFUsHw の表の 163、gor1gbCfj_mv7KpGDb7mTQ、HRLHLHCLANU943）。バイトを超えると未定義です（同じ表の "ADD 250"、Net Express 5.0 から）。Net Express 3.0 から 4.0 は 7、つまり収まるバイトを示すので、`--dialect MF:NE-3.0`、`MF:NE-3.1`、`MF:NE-4.0` は `NOTRUNC` の 2 進項目のバイトを保ちます（`size-error-bytes = "notrunc-cut"`）。ページが挙げるのは `NOTRUNC` の `COMP` だけで、これらの版には `COMP-5` や `COMP-X` がバイトを超えたときのページがないため、それらはそこでも拒否します。
  - 数が収まらない浮動小数点のターゲットの値を示すページはありません。`ON SIZE ERROR` がなければ、プログラムはそこで止まります。`COMP` 指令のオーバーフローは "defined (but nonstandard)" ですが説明がないため、この指令では 2 進の項目に収まらない数を格納するときに、これらの規則より先に拒否します（HRCDRHCDIR1Z）。
  - `HOSTARITHMETIC` は `$SET` がどこにあってもプログラム全体に効きます：ここではソース全体に効き、最後のものが有効です。
  - `not-on-size-error-alone = "no-phrase"`：ページは「ON SIZE ERROR Phrase Not Specified」（yaGIFm~isanvDJYFRzN45g）で、「any NOT ON SIZE ERROR phrase is ignored whether or not an ON SIZE ERROR phrase is specified」（X~izEPBZ_fizqEGvwTzZCw）とあります。そのため `NOT ON SIZE ERROR` だけのときターゲットは句がないときと同じで、サイズエラーはその句を飛ばします。Java も同じで、DIVIDE、ALL 添字、`**`、16 進浮動小数点だけは拒否します。
  - 例外は `COMP-5` と `COMP-X` のターゲットです：「When either clause is present [ON SIZE ERROR or NOT ON SIZE ERROR], only arithmetic results falling within this range [of the 9s] ... are stored」（gor1gbCfj_mv7KpGDb7mTQ、Server Express 4.0 SP2 の lhclan s043）。`NOT ON SIZE ERROR` だけのとき、サイズエラーでは値を保ち、サイズエラーかどうかは 9 の数で決まります。インタプリタ、ネイティブコード、Java とも同じです。調査記録は [evidence.md](../evidence/README.md#not-on-size-error-alone)。
  - Java への翻訳も同じです：生成したコードはそこで同じメッセージを投げます（`Cobol.undefined`、[java.md](../translation/java.md#数値と算術)）。`NOTRUNC` のバイナリ項目は翻訳しません。
  - ほかの方言。それぞれ cobaltite-rules と cobaltite-interp の `size_errors.rs` でテストします：
    - IBM は `"cut"` です（Enterprise COBOL 6.4 言語リファレンス SIZE ERROR phrases、296 ページ「truncation rules apply」）。これは SIZE ERROR 句がまったくない文のためのものです。`NOT ON SIZE ERROR` だけのときはターゲットが値を保ちます（`"keep"`）：IBM COBOL/370 V1R1 は CCVS85 4.2 に対して不適合なしで認証され、その NC170A の MPY-TEST-F2-23 がそれを期待します（NISTIR 5510 2.7.1、NIST-94/1081、[根拠](../evidence/README.md#not-on-size-error-alone-ibm)）。
    - GnuCOBOL は `"cut"` で、`-std=mf` と `-std=ibm`（GC+MF、GC+IBM）も同じです。`NOT ON SIZE ERROR` だけのときターゲットは元の値を保ちます（`"keep"`）。cobc 3.2 で実測し、`-std=default`、`cobol85`、`cobol2002`、`cobol2014`、`ibm`、`mf`、`rm` とも同じです。
    - RM/COBOL は `"undefined"`（LRM 202 ページ）ですが、`size-error-binary = "bytes"` です：句のない `COMPUTE` は `PIC S9(4) BINARY(2)` に 32767 を入れ、`MOVE` では 2767 になります（LRM 19–20 ページ）。2 進項目はバイトに収まる値を保ち、超えると未定義です。Java はそのような格納を拒否します。
    - ISO1985 は `"undefined"` です（ANSI X3.23-1985、VI-68）。`NOT ON SIZE ERROR` だけのときはターゲットが値を保ちます（`"keep"`）。1985 年の本文はこの場合を「not specified」に含めていますが、次のとおりです。
      - 次の規格は、これらの規則が「were not clear」で、「Most implementors interpreted the rules to have size error checking done when NOT SIZE ERROR was specified」と述べています（ISO/IEC FCD 1989:2001、附属書 D.1 第 17 項、824 ページ）。
      - COBOL 85 テストスイートがそれを期待しています（NIST NC170A の MPY-TEST-F2-23、ほかに NC106A、NC171A から NC173A、NC175A から NC177A、NC202A、NC253A）。
  - テスト `host_arithmetic_hrcdrhcdir8c`、`host_arithmetic_uncovered_hrcdrhcdir8c`、`size_error_undefined_yagifm`、`trunc_decimal_cut_and_ansi_undefined_e_tgrnvvqqi1suyfwfushw_hrcdrhcdir73`、`notrunc_binary_e_tgrnvvqqi1suyfwfushw`、`comp_x_comp_5_capacity_gor1gbcfj`、`float_arithmetic_refused_before_size_errors`、`comp_directive_overflow_hrcdrhcdir1z`（インタープリター、`micro_focus.rs`）。調査記録は [evidence.md](../evidence/micro-focus.md#mf-size-error-without-phrase)。
- `screens = "micro-focus"`：画面上の位置に対する `ACCEPT` と `DISPLAY`、および `SCREEN SECTION`。[それらについてわかっていること](../dialects/compatibility/screens.md#micro-focus-の画面)を参照してください。
- `environment = "micro-focus"`：[コマンドラインと環境](../dialects/compatibility/execution.md#コマンドラインと環境)。
- `files.line-sequential = "micro-focus"`：既定の実行時スイッチのときの `LINE SEQUENTIAL` ファイル。各制御文字の前に NUL を置きます；読まれたタブは空白になります；そのようなファイルは `I-O` で開くことができます。[compatibility](../dialects/compatibility/execution.md#micro-focus-の-line-sequential-ファイル) を参照してください。
  - それ以外は `as-bytes` を持ちます：IBM のマニュアルが述べるとおり、制御文字はデータです。
- `files.missing-for-update = "created"`：`OPEN I-O` と `EXTEND` は、`OPTIONAL` でも `NOT OPTIONAL` でもないファイルを `OPTIONAL` として扱い、存在しなければ状態 05 で作ります。既定の指令 `OPTIONAL-FILE` のとおりです。`NOT OPTIONAL` は `I-O` にだけ効くので（HRLHLHPDF209）、`EXTEND` はそのファイルも作ります。
  - ほかは `"error"` で、どちらも 35 です。`NOOPTIONAL-FILE` でもそうです（BKCGCGRMCIS002F015、Enterprise Developer 2.3 Update 1）。
- `display-numbers = "micro-focus"`：`DISPLAY` が数値について何を表示するか。
  - 小数点はありません。
  - 2 進数と `COMP-3` は、符号を持ちうる場合は前に符号を持ち、`+` も表示します。USAGE `DISPLAY` のものは末尾に持ち（`12345-`）、`SIGN LEADING` では前に持ちます（gwe1742953112886）。[影響を受けるプログラムと対処](../using/numbers.md#display-signs)。
  - `COMP` はその PICTURE の桁数を、`COMP-5` はそれより 1 つ多い桁数を持ちます：`PIC S9(9)` の 512 は `+000000512` または `+0000000512` です。`COMP-X` は符号なしの `COMP-5` と同じ表示です（HRLHLHCLANU943）。
  - `COMP-1` と `COMP-2` は指数を持ちます：` .15000000E 01`。
  - `PIC X(n) COMP-5` は、USAGE 句がそれと同じとする整数項目の桁数を持ち、1 から 8 バイトでそれぞれ "2, 4, 7, 9, 12, 14, 16 or 18 decimal digit positions" です（Net Express 3.0 から 4.0 の lrpdf4、HRLHLHPDF40Q）。したがって `PIC X(4) COMP-5` は `PIC 9(9) COMP-5` と同じく 10 桁を表示します。項目を文字に転記するときや文字と比較するときも同じ桁数で、それより上の桁は失われます：`X(5) COMP-X` の 1099511627775 を `PIC X(13)` に転記すると `099511627775 ` になります（[証拠](../../evidence/micro-focus.md#mf-binary-beyond-picture)）。PICTURE が数字の場合を述べるページはありません。`PIC 9(n) COMP-5`、`COMP-X`、`NOTRUNC` の `COMP`、または集団項目を通してバイトを入れた `COMP` の値が PICTURE より多い桁を持つときは、その文で拒否します（[UAR013](../unspecified-behaviour.md#登録済みの点)、[対処](../using/numbers.md)）。PIC X COMP-X の項目は状態 254 と 255 を受け取るので（Server Express 2.0 の pracon）、項目はそのバイトが保持できるすべての値を保持します。9 から 16 バイトは 21、24、26、28、31、33、36、38 桁です（4.0 からの HRLHLHPDF40Q）。8 バイトは 3.0 までは 18 桁です。4.0 以降の HRLHLHPDF40Q は 18 と 19 の両方を挙げているので、`PIC X(8)` の `COMP-X` や `COMP-5` の文字への `MOVE` と文字との比較は、実行の前に拒否します（[UAR021](../unspecified-behaviour.md#登録済みの点)）。
- [MF] `MOVE` や算術文が負の数の桁を切ってゼロにしても、符号は残ります（HRLHLHDPF60RS005）。`-0.04` は `PIC S9` では `0-`、`PIC ---9` では `  -0` です。符号付きの `DISPLAY`、`NATIONAL`、`COMP-3` の項目と、符号を表示する編集項目が符号を残し、2 進項目は残しません。影響を受けるプログラムは[使い方](../using/numbers.md#負の符号を持つゼロ)にあります。

マニュアルが述べているのは、最後のもの、符号が独立していること、USAGE `DISPLAY` の数の符号の位置がデータ定義によること（gwe1742953112886_2、11.0 から）、`S9(4)` と `S9(9) COMP-5` の桁数（Object COBOL 4.1 の `prh2cp`、kft1742952402734）です。残りはベンダーのフォーラムで見られたもので、[MF-run](../../../crates/cobaltite-rules/rules/MF-run.toml) にその場所があります。`COMP-3` の符号が前に付くことは実行結果の印刷に基づくので（[証拠](../../evidence/micro-focus.md#mf-display-signs)）、それを表示するプログラムではこの規則を仮定として挙げます。`-1.5` のような定数の `DISPLAY` を持つプログラムは拒否されます。それらも実行するには、何を表示するかを指定します：

```toml
format = 1
name = "our-run"
extends = ["MF"]

[run]
display-numbers = "digits-and-sign"
display-comp-5 = "as-described"
```

レベル 12 まで（`syntax = "MF:LEVEL-12"`）は、これがなくても通信モジュールがあります。それより後のレベルでこれを必要とするプログラムでは、`communication = "standard"` を追加します。

### Hitachi COBOL2002

`HITACHI` と `HITACHI64` は `HITACHI-run.toml` と `HITACHI.toml` の値でプログラムを実行します。値は使用の手引 手引編（3021-3-602-50）、言語 拡張仕様編（3021-3-605-60）、およびマニュアルが挙げる規格（ISO/IEC FCD 1989:2001）によります。`[evidence]` が各値の種類を示します：

- `manual`：`storage.embedded-sign = "ascii"`、`storage.after-variable-table = "moves"`、`run.division-by-zero = "error"`、`run.remainder = "stored-quotient"`、`run.max-digits = 18`、`run.return-code = "s9(9)-comp-5"`、`run.binary = "bytes"`、`run.comp-5-moves = "as-others"`、`run.size-error-decimal = "cut"`、`run.size-error-binary = "cut"`、`run.size-error-bytes = "cut"`、`run.not-on-size-error-alone = "keep"`、`run.independent-segments = "as-left"`、`run.inspect = "by-position"`、`run.occurs-count = "in-range"`、`run.external-records = "same-length"`、`run.byte-order = "little-endian"`、`run.quote = "apostrophe"`、`run.screens = "not-supported"`、`run.sign-of-zero = "kept-by-move"`、`run.abbreviated-not = "before-any-but-unequal"`、`run.files.variable-contents = "not-used"`、`run.files.missing-for-update = "error"`、`run.files.too-large-length = "error"`、`run.sort.missing-files = "error"`、`run.sort.file-status = "set"`、`run.sort.return-after-end = "error"`、`run.communication = "none"`。
- `standard`：`run.invalid-zoned = "error"`、`run.whole-groups = "if-changed"`、`run.search-varying = "by-one"`、`run.set-condition = "as-value"`、`run.collating-sequence = "inherited"`、`run.fractional-position = "not-supported"`、`run.unstring = "display-and-functions"`、`run.numval-comma = "exchanged"`、`run.string-operands = "no-parts-of-target"`、`run.string-subscripts = "once"`、`run.ord-and-char = "by-sequence"`、`run.initialize-depending = "as-receiver"`、`run.renames-moves = "group"`、`run.integer-dates = "ansi"`、`run.files.external-after-cancel = "open"`、`run.sort.records = "as-released"`、`run.sort.tables = "by-sequence"`。
- `open`：`run.separate-signs-without-value = "as-others"`、`run.zoned-moves = "by-value"`、`run.length-digits = "as-needed"`、`run.performs-left = "end-when-repeated"`、`run.configuration = "none"`。
- `assumed`：`run.data-without-value = "low-values"`。VALUE のない項目は各バイトが X'00' で、`run` はこの規則を出力の前に一度告げます。バイトがすべて X'00' の数には ` (X'00' is what an item without a VALUE has here: 3021-3-602-50, p. 358, does not tell its content)` を加えます。

ほかの方言と異なる規則：

- `binary-byte-order = "big-endian"` は IBM、Micro Focus、RM/COBOL、GnuCOBOL の規則ファイル用です：`BINARY`、`COMP`、`COMP-4` は最上位バイトが先です。Hitachi COBOL2002 は Linux と Windows で最下位バイトが先で（3021-3-602-50、824 ページ）、それを表す値はありません。`-BigEndian,Bin` でコンパイルしたプログラムには規則ファイルで `"big-endian"` を書きます。`byte-order` は `COMP-5` のものです。
- `stop-with-text = "shown"` はほかの方言用です：定数付きの `STOP` はそれを標準出力に表示し、標準入力の 1 行を待ちます。Hitachi COBOL2002 では定数はメッセージとともに標準エラー出力に出て（3021-3-602-50、225 ページ）、それを表す値はありません。
- Hitachi の `sign-of-zero = "kept-by-move"`：`MOVE` は負の数の桁が切り捨てられてゼロになっても負号を保ち、編集項目はゼロを正として受け取り、算術文は [URR071](../unspecified-behaviour.md#登録済みの点) の点です（3021-3-602-50、837、838 ページ）。`"kept"` は Micro Focus（HRLHLHDPF60RS005）、`"dropped"` は IBM、RM/COBOL、GnuCOBOL です（GnuCOBOL の `USAGE DISPLAY` 項目どうしの `MOVE` は `zoned-moves = "by-characters"` によります。cobc 3.2 はもっと多くの場合に符号を保ちます、実測）。1 回の実行に二つの方言のプログラムがあるときは、文のあるプログラムの規則に従います。Hitachi の `-MinusZero` は `"dropped"` にあたります。
- `string-operands = "no-parts-of-target"`：`"no-parts"` と同じですが、`UNSTRING S(4:)` のように `UNSTRING` は項目の一部を分解できます。`STRING` の送り先には引き続き部分参照を付けられません（ISO/IEC FCD 1989:2001、542、551 ページ）。
- `abbreviated-not` には三つの値があります。`"before-any-operator"` はすべての演算子に NOT を与え（RM/COBOL、GnuCOBOL）、`"before-simple-operators"` は `GREATER`、`>`、`LESS`、`<`、`EQUAL`、`=` にだけ与え（IBM、Micro Focus）、`"before-any-but-unequal"` は `<>` と `UNEQUAL TO` を除くすべてに与えます（Hitachi COBOL2002；3021-3-605-60、455、456、564 ページの第 4 項）。Hitachi では `A NOT >= C AND D` と `A NOT >= (B OR C)` の NOT は演算子の一部で、`A > B AND NOT <> C OR D` の `<>` の前の NOT は論理演算子です。
- `display-numbers` には値がありません。`DISPLAY` が数をどう表示するかは [URR070](../unspecified-behaviour.md#登録済みの点) の点です。
- `files.variable-contents = "not-used"`：ファイル名は書いたとおりに取り、最初の空白または X'00' で切ります（3021-3-602-50、124、129 ページ）。環境変数は読みません。
- ファイルはまだ実装していません：`run.files.assigned-name`、`run.files.length-of-record`、`run.files.rest-of-area`、`run.files.status`、`run.files.record-contains` に値がないため、ファイルを持つプログラムは実行前に拒否されます。

値のない規則は、プログラムがそれに依存する場所で、名前とページの説明とともに拒否されます：`run.arithmetic`、`run.binary-byte-order`、`run.comp-5`、`run.program-names`、`run.finding-programs`、`run.by-value`、`run.accept`、`run.floating-point`、`run.recursion`、`run.stop-with-text`、`run.pointers`、`run.objects`、`run.debug-item`、`run.debug-subjects`、`run.sort.sort-return`、`run.reports`、`run.files.external-names`、`run.external-record-names`、`run.files.line-sequential`、`run.files.length-of-record`、`run.files.write-without-advancing`、`run.files.lines-of-page`。`run.display-numbers` は URR070 の点で、`run.sign-of-zero` は算術文について URR071 の点です。`files.write-without-advancing` と `files.lines-of-page` は `ADVANCING`、`LINAGE`、`END-OF-PAGE` だけが必要とします。

### Micro Focus の 2 バイト環境

`dbcs-environment` は、実行が 2 バイト環境にあるかどうかを示します。これはコンパイラではなくシステムが決めます：Base の `isDBCSEnvironment` は "Answer true if we are in a DBCS environment otherwise return false" で（clbase14）、Personal COBOL for Windows 1.1 の base.cbl はそれを `CBL_GET_OS_INFO` に問い合わせます。UNIX ではロケールが `LANG` とそのコードページです（Server Express 4.0 SP2 の cyaenv）。

- すべての方言は `"system"` です：そのとき `isDBCSEnvironment` と `DBCSCharacterArray` は拒否され、メッセージはこの規則の名前を示します。
- `dbcs-environment = false` では、`isDBCSEnvironment` は false を返し、`DBCSCharacterArray` はやはり拒否されます："It is illegal to create instances of DBCSCharacterArray in a single-byte environment"（cldbar00）で、その後どうなるかはどのページも述べていません。
- `true` では true を返します。`DBCSCharacterArray` は同じく拒否されます。文字は 1 バイトか 2 バイトで（cldbar0l、cldbar0i）、それはロケールの文字集合、たとえば日本語の Shift-JIS や EUC（cyswit、lhedbc01）によりますが、クラスライブラリのページはそれを示しておらず、Personal COBOL 1.1 には `DBCSCharacterArray` のソースがないからです。

Personal COBOL 1.1 のクラスライブラリが 2 バイト環境で別のことをするところ、たとえば cobolpicx の picx.cbl や `CharacterArray` の chararry.cbl が `dbcsEnvironmentStatus` によってするところは：

- `false` では 1 バイトのやり方を実行します。
- `true` では拒否します。
- `"system"` では読むバイトがどれも x"80" 未満のときだけ実行します。そのようなバイトはどの文字集合でも 1 バイトです。[cobolpicx](../dialects/compatibility/oo-micro-focus.md#micro-focus-のオブジェクト指向-cobol) を参照してください。

### Solaris の Micro Focus COBOL 3.2J

Solaris/SPARC の Micro Focus COBOL 3.2（日本版は 3.2J）のプログラムには、自分の規則ファイルが 1 つ要ります。SPARC はビッグエンディアンで、組み込みの `MF` 規則は Intel 上の Windows を仮定しているからです。新しい設定は要らず、`platform` と `run.byte-order` で足ります。

```toml
format = 1
name = "mf-solaris"
extends = ["MF"]
platform = "unix"

[storage]
address = 4

[run]
byte-order = "big-endian"
```

`--rules mf-solaris.toml` で与えるか、`cobaltite.toml` の `[source]` に `rules = ["mf-solaris.toml"]` と書き、`dialect = "mf"` とします。

- `COMP-5` と `POINTER` は "native format" と "32-bit quantities in native byte format" です（COBOL for UNIX User Guide、3.2 の HP MPE/iX 5.0 再版、`user-guide-23.htm`。HRLHLHCLANU943、HRLHLHCLANU944）。このファイルで、記憶域でもファイルのレコードでも上位バイトが先になります。`address = 4` でアドレスは 4 バイトのままです。`platform = "unix"` だけなら 64 ビットの UNIX の 8 バイトになります。
- `COMP`、`BINARY`、`COMP-X` はどの規則でも上位バイトが先です（"In COBOL, the highest order byte is always first"、Sun 版 COBOL 3.2 の `changes.1`）。
- `platform = "unix"` は UNIX のコピーブック拡張子と名前を、大文字小文字を区別して与えます。さらに `LINE SEQUENTIAL` ファイルの行末を x"0A" にし（BKFHFHORGSS005）、`$COBDIR/etc/cobopt` と `COBOPT` の `-C` オプションを読みます（GUID-BC811861）。Cobaltite を動かすマシンにかかわらずそうなります。
- このファイルがあれば、`run.byte-order` は仮定にすぎない規則として報告されなくなります。
- `DISPLAY` は `COMP-5` を既定の規則のときと同じに表示します。このときバイトは `COMP-X` と同じで、符号なしの `COMP-X` の表示も同じです。
- テスト：`crates/cobaltite-interp/tests/micro_focus_solaris.rs`。コンパイルしたプログラムは `apps/cobaltite-cli/tests/inline` の `mf-solaris` で `cobaltite run` と照合します。
- `platform` による行末と `COBOPT` のテスト：`crates/cobaltite-interp/tests/micro_focus.rs` と `crates/cobaltite-java/tests/micro_focus.rs` の `line_ends_by_the_platform_bkfhfhorgss005` と `lines_without_platform_refused_bkfhfhorgss005`、`apps/cobaltite-cli/tests/compile/line-ends-{windows,unix,unset}-mf.cbl`、`crates/cobaltite-rules/src/directives.rs` の `cobopt_and_cobopt_of_the_system`、`crates/cobaltite-project/tests/platform_cache.rs`。

このファイルでは扱わないもの：

- 3.2 のレベル（`syntax`）とその NCHAR 拡張は別の作業です。[dialect-versions.md](../dialects/dialect-versions.md#cobol-32-と-32j) を参照してください。
- ソースの文字コード EUC-JP か Shift_JIS は `--encoding`（または `cobaltite.toml` の `[source]` の `encoding`）で与えます。3.2J がどちらを使ったかは、そのマシンの `/cobver` の PTI 行でわかります。

### GnuCOBOL の画面

`screens = "gnucobol"` は GC-run にあります：cobc 3.2 が表示するとおりの画面で、[tools/screens](../../../tools/screens/README.md) を使って端末で測定しました。[それについてわかっていること](../dialects/compatibility/screens.md#gnucobol-の画面)を参照してください。

`GC+IBM` と `GC+MF` は `screens = "not-supported"` を持ちます。cobc は `-std=ibm` と `-std=mf` では別のものを表示し、それらは調べていないためです。

### 規則の限界

- プログラムが実行されるのは、それが依存するすべての規則がわかっている場合だけで、メッセージは欠けているものを挙げます。12 の規則については、プログラムがそれに依存するかどうかを調べます。`Run::for_programs` を参照してください。すべてのプログラムがそれ以外の規則に依存します。
- コンパイラと比較したのは `GC-run` 全体だけです。規則のほかの組み合わせも可能ですが、一度も試されたことのないものもあるかもしれません。
- 規則は、私たちが知っている IBM と GnuCOBOL の違いです。別のコンパイラは、まだ規則のない点で異なるかもしれません。`files.status` は今もいくつかを一つにまとめたものです。キー付きファイルの状態コードはこの二つについてしか調べていないためです。

## 規則を調べる

ほとんどの利用者も、自分のコンパイラが `S9(4) COMP` をどう格納するかは言えません。そこで、コンパイルして実行するプログラムと、その出力から規則ファイルを作るコマンドを提供すべきです。三つの種類があります：

| 調べるもの | 方法 |
| --- | --- |
| 大きさ、オフセット | それらを出力する一つのプログラム |
| 実行時の動作 | いくつかの小さなプログラム。エラーで終わるものがあるため |
| 何が受け付けられるか | 問いごとに一つのプログラム。それぞれがコンパイルに失敗しうるため |

それらは素の COBOL 85 と固定形式でなければならず、その出力は EBCDIC を経ても損なわれてはなりません。GnuCOBOL が試金石です：それで作ったファイルは内蔵のものと同じでなければなりません。

**まずお使いのコンパイラのライセンスを確認してください**：これが許されるかどうか、また結果を公開してよいかどうか。私たちがこれらのプログラムを実行するのは GnuCOBOL だけで、その `-std=ibm` と `-std=mf` でも実行します。IBM、Micro Focus、Fujitsu、Hitachi のコンパイラでは[実行しません](../dialects/compatibility/README.md#比較していないコンパイラ)。それらの内蔵の規則は文書だけによるものです。

最初の種類は、ほとんどのコンパイラが持つ用途の大きさと境界合わせについて**できています**。二つ目も、`run`、`run.files`、`run.sort` の規則の大部分について（手で測った `remainder`、`by-value`、`communication`、`pointers`、`environment`、`integer-dates`、`quote`、`objects`、`recursion`、`finding-programs`、`performs-left`、`dbcs-environment`、`files.line-sequential`、同じく手で測った `files.variable-contents`、cobc 3.2 で手で測ったサイズエラーの四つ `size-error-decimal`、`size-error-binary`、`size-error-bytes`、`not-on-size-error-alone`、`zoned-moves`、`renames-moves`（GC-run.toml を参照）、および Micro Focus 用の四つ `comp-5`、`comp-5-moves`、`screens`、`configuration`、cobc 3.2 で手で測った `binary-byte-order` と `stop-with-text`、`sign-of-zero`、文を別に測った `json-and-xml` を除く。`pointers` は IBM のマニュアルと cobc 3.2 の実行によるもの）できており、三つ目も転記と比較についてできています：

```
cobaltite probe -o programs                 writes PROBE01.cbl and so on
cobaltite probe out.txt --dialect GC -o our.toml
```

その間に、各プログラムをお使いのコンパイラでコンパイルして実行し、それらが表示したものをすべて `out.txt` に入れます。作られるファイルは、測定されたものすべてについて、拡張元と同じ場合も含めて、根拠として `measured` を持ちます。コンパイルできないプログラムは、コンパイラが持たないもの、またはすべての大きさでは持たないものを使っています；何が測定されなかったかは規則ファイルに示されます。それらの規則は拡張元のファイルのとおりになるので、確認してください。集団項目の `SYNCHRONIZED`、`placing`、`bit`、`SYNCHRONIZED` 付きの `COMP-X`、`usage` の規則は測定されません。

`PROBE` という名前でないプログラムは、何が受け付けられるかのためのものです。それらは、すべてのコンパイラに対する規則が未定にしている組を扱います。そのようなプログラムは、受け付けられたことを表示します。**コンパイルできなければ、その名前で `RULE MV0603 refused` を `out.txt` に入れてください**。試されなかったプログラムからそれがわかるのはあなただけだからです。

`PROBE13` 以降のプログラムは `run` のためのもので、それぞれ一つの規則に対応します：

- **エラーで終わるものもあります**。たとえばゼロで割るものです。それも結果なので、それまでに表示したものを残してください。
- コンパイラが私たちの知っているどちらの動作もしない場合、その規則はファイルで `"unknown"` になり、`cobaltite run` はそれを持つプログラムの実行を拒否します。
- `debug-item` のための `PROBE56` は、実行時にデバッグのスイッチが必要です：GnuCOBOL では `COB_SET_DEBUG=1`、IBM では実行時オプション `DEBUG`。そうでなければ `NOT MEASURED` を表示します。
- `PROBE59` は `storage` の `after-variable-table` のためのもので、`OCCURS DEPENDING ON` を持つ表の後に何も続けられないところではコンパイルできません。その場合、その規則は測定されません。
- `debug-subjects` のための `PROBE58` は、`USE FOR DEBUGGING` が手続きにしか使えないところではコンパイルできません。その場合は `RULE run.debug-subjects procedures` を `out.txt` に入れてください。
- `max-digits` については、18、31、38 だけを試します。
- `accept` のための `PROBE32` は入力を 1 行読み、それは `5` でなければなりません。
- `PROBE33` から `PROBE44` は `run.files` と、ファイルを使う `SORT` のためのものです。必要なファイル `PROBEF1`、`PROBEF2`、`PROBEX1` を作るので、空のフォルダで実行してください。`PROBENO` は存在してはなりません。z/OS のようにプログラムの外でファイルに名前を割り当てる必要があるところでは、`PROBENO` 以外のすべてにそれが必要です。`PROBEX1` は索引ファイルで、代替キーを持ちます。`PROBE50` も `PROBEX1` を作り、`PROBEX2` を指定しますが、それは開きません。
- `PROBE61` は `files.missing-for-update` のためのもので、`PROBEN2` を `I-O` で、`PROBEN3` を `EXTEND` で開きます。これらは存在してはならず、そのため z/OS で名前を割り当てる必要もありません。ファイルが `OPTIONAL` として扱われる場合には、それらを作ります。
- `PROBE64` は `files.into-with-varying` のためのもので、`PROBEN4` を作ります。
- ファイルを開けないプログラムは `NOT MEASURED` と `FILE STATUS` を表示し、その規則は測定されなかったものに含まれます。z/OS では `files.length-of-record` と `files.write-without-advancing` でそうなることが予想されます：それらのプログラムはファイルを 1 バイトのレコードとして読み直しますが、それはファイルが単なるバイトであるところでしか動きません。
- `files.status` は三つの場合から調べますが、それはもっと多くの場合を決めます：書き込み時と読み込み時の重複した代替キー、および存在しないレコードの `REWRITE` です。大きすぎるレコードや存在しないファイルに対するコードは試しません。`files.external-after-cancel` は `CANCEL` を試し、`INITIAL` プログラムの終了は試しません。

GnuCOBOL 以外のコンパイラではどれも試していないので、IBM 用の内蔵ファイルが `run` について述べていることは依然としてそのマニュアルによるものです。

cobc 3.2 では、`-std=default`、`ibm`、`mf` での出力から作ったファイルは、どの規則を拡張していても内蔵の規則と一致します。これにより、欠けていたものも二つ見つかりました：`-std=ibm` では `VALUE` のないデータは `LOW-VALUES` で、`-std=mf` では `COMP` や指標も含めてすべて空白です。後に三つ目も見つかりました：`-std=ibm` では、`ASSIGN` の中の名前は決して項目の名前ではなく、最後のハイフンの後に続くものだけが意味を持ちます。`cobaltite run` も、`IBM` と `GC` の規則で、自身の規則を見つけます。`COMP-5` または `COMP-X` を持つ `PIC X` は 8 文字までしか試していません。

## 決定事項

最初の二つが他のすべてを形作ります。

1. **方言とは何か**？提案：ファイルごとに一つの環境、オプションは拡張するための断片として。
2. **私たちが持っているアルゴリズムの中から選べれば十分か**？提案：はい。新しいものには Rust が必要であることを受け入れます。
3. **読み書きのための `.kg` の印**を、規則ファイルのパスの代わりに使うか？提案：はい。利用者が追加するものについては実装済み。
4. **文法をどう拡張するか**？独自のファイルで、`def` が規則を置き換え、`extend def` が規則に追加します。実装済み；記法はまだ変わりえます。
5. **根拠**：持つ価値があるか、そして `assumed` の規則は結果を不確かにするか？決定：どちらもはい。実装済み。
6. 規則が欠けているとき、**どの機能が動作を拒否するか**？提案：[上](#規則がないとき)の表。
7. **互換性**：ファイルはその形式のバージョン番号を持つか？決定：はい。実装済み：`format = 1`、これは必須です。

## 作業の順序

各段階は、次の段階がなくても役に立ちます：

1. 記憶域の規則。`names.assign-to-items`、`types.compute-addresses`、`calls.numeric-literals`、およびそれらを調べるプログラムとともに、**完了**。
2. 実行時の規則と、それらを調べるプログラム。**完了**。
3. 何を転記し、比較できるか。**完了**。
4. 文法の拡張と印（**完了**）、次に内蔵の文の印。これは Rust の表が邪魔になる場合にだけ価値があります。
