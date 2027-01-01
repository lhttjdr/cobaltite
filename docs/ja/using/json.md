# 機械可読の出力（`--json`）

ツールや AI エージェントのための、`check`、`lint`、`run`、`test`、`rules` の JSON 出力です。

関連：[graph-export](../ai/graph-export/README.md) · [lint](lint.md) · [ai-loop](../ai/ai-loop.md) · [文書の目次](../README.md#文書の目次)

`cobaltite check --json`、`cobaltite lint --json`、`cobaltite run --json`、`cobaltite test --json`、`cobaltite rules --json` は結果を 1 つの JSON 文書として標準出力に書きます。ツールや、COBOL を開発する AI エージェントのためのものです。位置と名前の書き方は CFG/DFD のエクスポート（graph-export.md の "Ids" と "Positions"）と同じなので、両者を突き合わせられます。

テストは `apps/cobaltite-cli/tests/json.rs` にあります。rules のテストは同じフォルダーの `input.rs` にあります。

## check の文書

```json
{
  "version": 1,
  "command": "check",
  "files": ["src/MAIN.cbl"],
  "diagnostics": [
    {
      "severity": "error",
      "kind": "problem",
      "id": "check.names.undefined",
      "text": "UNDEFINED-ONE is not defined",
      "position": {
        "file": "src/INNER.cpy", "line": 1, "column": 22, "end_line": 1, "end_column": 34,
        "copy": [
          { "file": "src/MAIN.cbl", "line": 7, "column": 12 },
          { "file": "src/OUTER.cpy", "line": 2, "column": 14 }
        ]
      }
    }
  ],
  "summary": { "errors": 1, "warnings": 0, "infos": 0 },
  "exit": 1
}
```

- `version`：形式の版で、現在は 1 です。
  - フィールドの意味が変わるか、フィールドがなくなるときだけ変わります。
  - 新しいフィールドは版を変えずに加わることがあるので、読む側は知らないフィールドを無視してください。
- `command`：`check`（lint では `lint`。[lint の文書](#lint-の文書) を参照）。
- `files`：検査したファイル。位置の `file` と同じ書き方です。
- `diagnostics`：どのファイルのものでもない設定についてのものが最初で、その後はファイルの順に並びます。
  - 各ファイルでは、まず構文解析器のもの、次に検査のものです。
  - その後に `--for` の拒否、最後にファイル間の呼び出しのものが来ます。
- `for`：`--for` があるときだけあります。[run、compile、java が拒否するもの](#runcompilejava-が拒否するもの) を参照してください。
- `summary`：重大度ごとの診断の数。
- `exit`：終了コードで、プロセスの終了コードと同じです。
- 文書は 1 行で書かれ、標準出力にはほかに何も書かれません。標準エラーに書かれるのは、設定についての警告（`check.dialect.patch-unlisted`、`check.dialect.cobcpy-replaced`、`check.encoding.environment-disagrees`。文書にも入ります。最後のものは、標準エラーには最初のファイルの分だけ、文書にはファイルごとに入ります）と、文書ができる前に終わるときの理由（終了コード 2 と 3）だけです。

## 診断

| フィールド | 内容 |
|---|---|
| `severity` | `error`、`warning`、`info` のいずれか |
| `kind` | テキスト出力の語：`syntax`、`dialect`、`preprocessing`、`problem`、`uncertain`、`remark`、`lint`、`unspecified` |
| `id` | 診断の内容。版の間で変わりません（「ID」を参照）：そこの表の `check.*` か `run.*`、注意（remark）と `lint` の結果はそのルールのコードで、`FLW001` など（`lint --json`、[lint.md](lint.md) を参照） |
| `name` | 注意と `lint` の結果だけ：ルールの名前、`lint.flow.never-executed` など |
| `group` | 注意と `lint` の結果だけ：ルールのグループ、`flow` など |
| `source` | 注意と `lint` の結果だけ：ルールの出典：`ISO`、`MF`、`IBM`、`CICS`、`Oracle`、`check`、`style`、`lint` |
| `text` | メッセージ。テキスト出力と同じ |
| `position` | 位置（下記）。ファイル内に位置がないときは `file` と `copy` だけ。設定についてのメッセージはどのファイルのものでもないので `null` |
| `refused_by` | `--for` があるときだけ：それを拒否するコマンド。`["run", "compile"]` など（[run、compile、java が拒否するもの](#runcompilejava-が拒否するもの) を参照） |

種類と重大度の対応：

| 種類 | 重大度 | 終了コード 1 に数えるか | 内容 |
|---|---|---|---|
| `syntax` | `error` | ファイルを解析できなかったとき | 構文解析器のエラーと "Could not parse FILE" |
| `syntax` | `warning` | いいえ | 構文解析器の警告 |
| `syntax` | `info` | いいえ | 記述項や文の一部だけなので、単独で読めない copybook（[source-units.md](source-units.md#a-copybook-which-is-a-part-of-an-entry)）。`--json` だけ。エラーの代わりに診断が一つある |
| `dialect` | `error` | はい | `--strict` が見つけ、check が問題として数えるもの |
| `preprocessing` | `warning` | いいえ | 前処理の問題。copybook が見つからないなど。`--preprocess` がないときは、読まなかった文があるファイルごとに 1 件（[コピーブック](copybooks.md#処理されなかった-copy-はプログラムを止める)） |
| `problem` | `error` | はい | 確かな問題 |
| `not-executable` | `error` | はい | 実行、コンパイル、変換ができないもの。`run` が示し、`check` も `--for` があれば示す |
| `not-executable` | `warning` | いいえ | そこに来たときにだけ実行を終わらせるもの。`--for run` または `compile` を付けた `check` が示す（`run.program.shared-name`、`run.program.letters`、`run.program.routine-address`）。最後のものは `run` と `test` も示す |
| `uncertain` | `warning` | いいえ | copybook の欠落や未対応の構文によるかもしれない問題、または別の意図かもしれないもの：ソースにプログラムがない、またはプログラムが何もしない |
| `remark` | `info` | いいえ | 注記 |
| `lint` | ルールの重大度 | `error` と `warning` がはい | linter のルールの結果（`lint --json`、[lint.md](lint.md) を参照） |
| `unspecified` | 拒否なら `error`、受け入れなら `warning` | `error` がはい | 実行前に決まる、マニュアルが定めていない動作（下記）。IR への変換（lowering）での拒否は `not-executable` ではなくこの種類 |

関連する位置と修正は linter のために予約済みです：

- `related`（あるとき）：`[{"position": P, "text": "..."}]`。
- `fixes`（あるとき）：`[{"text": "...", "edits": [{"position": P, "replacement": "..."}]}]`。
  - edit は `line`/`column` から `end_line`/`end_column` までの文字を置き換えます。両端を含みます。
  - replacement が空なら削除です。
  - 挿入は、同じ行で `end_column` = `column` - 1 とします。

## ID

すべての診断に ID があり、版が変わっても変わりません。ツールは診断をテキストでなく ID で照合します。

- ID は `<tool>.<group>.<name>` の形で小文字です。`check.*` はソースを読んで検査するときの診断で、run と test も出します。`run.*` は run と test だけのものです。linter は `SQL003` のようなコードを ID とし、名前は `lint.*` です。
- 一度付けた ID は変えず、なくなった ID は再び使いません。
- 検査の複数の箇所が同じ種類の問題を見つけるときは、同じ ID になります。
- 表は `cobaltite_semantics::ids` にあり、テストがそれとコードとこの表を一致させています。
- `check` の注意（remark）は linter のルールの結果で、その ID は [lint.md](lint.md) のルールのコードです。ここの表にはありません。

| ID | 内容 |
|---|---|
| `check.syntax.error` | 構文解析器のエラー |
| `check.syntax.warning` | 構文解析器の警告。たとえば Micro Focus 9.0 の予約語を名前として使っている場合 |
| `check.syntax.unparsable` | ファイルを解析できない |
| `check.syntax.copybook-part` | 単独で読めない copybook：記述項や文の一部であるか、誤りがある |
| `check.syntax.skipped` | 文法が知らず、読み飛ばす句 |
| `check.syntax.not-understood` | 記述項の中の、文法が知らず読み飛ばすテキスト |
| `check.syntax.text-behind-comment` | AUTHOR などの注記項の後ろのテキストで、A 領域で始まるか、自由形式で独立した行にあるため注記ではなく、見出しでもないもの（[すること](source-units.md#three-kinds-of-programs-which-are-refused)） |
| `check.preprocessing.problem` | 前処理の問題。copybook が見つからない、`COPY`、`REPLACE`、`EXEC SQL INCLUDE` 文を読んでいないなど |
| `check.encoding.bytes` | ソース、copybook またはメンバーの中で、その符号化の文字でないバイト |
| `check.source.lone-cr` | 行を終えない CR で、同じ行のその後に文字があるもの |
| `check.dialect.strict` | 方言にない構文（--strict） |
| `check.dialect.storage-unchecked` | 記憶域の規則が成り立つとわかっていない方言のバージョン。check はその規則のまま続ける |
| `check.dialect.patch-unlisted` | 一覧にない方言のパッチ。その前のリリースとして扱われる（[規則ファイル](rule-files.md#一覧にないパッチ)）。どのファイルのものでもない |
| `check.dialect.cobcpy-replaced` | ソースの外の指令の COBCPY。指定したフォルダーの代わりに使われる。どのファイルのものでもない |
| `check.encoding.environment-disagrees` | `COBALTITE_ENCODING` が、`cobaltite.toml` がファイルに指定するエンコーディングと違う。ファイルは `cobaltite.toml` のエンコーディングで読まれる。該当するファイルごとに 1 件で、ファイル名はテキストにある |
| `check.program.none` | プログラムもクラスもほかのソース単位も見つからないソース（[何も実行しないソース](source-units.md)） |
| `check.program.lost-text` | Micro Focus で、属するプログラムやクラスの見出しより前にある部。何もしない独立したプログラムになるか、その PROGRAM-ID を取り込む。次のプログラムの PROGRAM-ID を取り込むプログラムも含む。`run`、`compile`、`java` は実行を始めるソースでは拒否する。ほかのソースでは、PROGRAM-ID が取り込まれたものは同じく拒否し、そのほかはこの ID で警告するだけである（種類は `uncertain`） |
| `check.program.not-executed` | PROGRAM-ID がなくプログラムではないテキスト、または文だけのプログラム。実行されない |
| `check.program.lost-header` | 見出し部の注記の中にあり、プログラムのほかの場所にない見出し。または、手続き部のないプログラムで、プログラム名の後ろにある注記（[すること](source-units.md#a-header-behind-the-program-name-or-in-a-comment)） |
| `check.program.does-nothing` | 手続き部のない Micro Focus のプログラムで、名前がないもの、別のプログラムを含むもの、または別のプログラムの前にあるもの |
| `check.names.undefined` | 定義されていない名前 |
| `check.names.no-procedure` | 存在しない節または段落 |
| `check.names.ambiguous` | 定義が複数ある名前 |
| `check.names.all-of-item` | ALL のあとが記号文字でなくデータ項目 |
| `check.names.type-as-item` | データ項目が要るところの型 |
| `check.names.prexml` | PREXML-- で始まる名前。Micro Focus の XML プリプロセッサが自分用に予約している |
| `check.names.number-sign` | Micro Focus で、# が先頭以外にある名前 |
| `check.qualification.method` | NetCOBOL の `::`。インライン メソッド呼び出し |
| `check.qualification.level` | Micro Focus のそのレベルにまだない `::` の修飾 |
| `check.qualification.flag` | FLAG と FLAGAS が拒否する `::` の修飾 |
| `check.qualification.subscripts` | 修飾の中の添字が表より多い |
| `check.literals.hexadecimal` | 数字のない 16 進リテラル、16 進数字以外の文字がある 16 進リテラル、または方言が受け付けないのに数字の数が奇数である 16 進リテラル |
| `check.literals.octal` | HP COBOL または Micro Focus の 8 進リテラル |
| `check.dereference.level` | Micro Focus のレベルにないポインター間接参照 |
| `check.dereference.flag` | FLAG と FLAGAS が拒否するポインター間接参照 |
| `check.dereference.not-pointer` | アドレスを読む項目がポインターでない |
| `check.dereference.no-typedef` | AS の TYPEDEF がこのプログラムにない |
| `check.dereference.pointer-typedef` | ポインターの TO の TYPEDEF がない |
| `check.dereference.outer-typedef` | ポインターの TYPEDEF がこのプログラムを含むプログラムのもの。未対応 |
| `check.dereference.untyped` | 型付きでなければならないポインター |
| `check.dereference.not-in-record` | アドレスの TYPEDEF にない名前 |
| `check.dereference.untyped-data` | 型のないポインターのアドレスに DATA。未対応 |
| `check.dereference.types` | ある型へのポインターを別の型へのポインターに代入 |
| `check.dereference.subscripts` | `::` の前のポインターに添字 |
| `check.data.no-level-01` | 01 より下のレベルで、レベル 01 の項目がない |
| `check.data.no-cd` | 通信節の CD のないレコード |
| `check.data.cd-names` | CD の名前がフィールドより多い |
| `check.data.no-condition-item` | 項目のないレベル 88 |
| `check.data.redefines` | 同じレベルの前の項目でないもの、または後ろに別の記憶域があるものの REDEFINES |
| `check.data.level-78` | 記述項より前で使われるレベル 78、または後で記述される項目や完結していない項目を測るレベル 78 |
| `check.data.constant-item` | CONSTANT を持てない項目の CONSTANT、または変更されうる CONSTANT の項目 |
| `check.data.value-place` | 別の項目を再定義する項目、その中の項目、VALUE のある集団項目の中の項目、または EXTERNAL のレコードの中の項目の VALUE |
| `check.data.external-place` | Working-Storage Section のレベル 01 でない項目、名前のない項目、REDEFINES か THREAD-LOCAL のある項目の EXTERNAL |
| `check.data.renames-record` | レコード全体の RENAMES |
| `check.data.renames` | そのレコードにないものの RENAMES |
| `check.data.varying` | 英数字でない PICTURE の Pro*COBOL の VARYING |
| `check.data.xd` | XD の項目が持てない句 |
| `check.data.xd-constant` | XD のレベル 78 をその XD の外で使う、または記述していない XD で使う |
| `check.data.picture` | 誤った、または理解できない PICTURE 文字列、または集団項目の PICTURE 句 |
| `check.data.currency-sign` | 通貨記号になれない CURRENCY SIGN |
| `check.data.currency-symbol` | 通貨記号になれない記号 |
| `check.data.currency-case` | 大文字小文字だけが違う 2 つの通貨記号 |
| `check.data.bwz-star` | NOBWZSTAR での、PICTURE に * がある項目の BLANK WHEN ZERO |
| `check.data.blank-when-zero` | 集団項目（Micro Focus の画面の集団項目を除く）の BLANK WHEN ZERO、または USAGE DISPLAY の符号なし数字項目でも数字編集項目でもない項目の BLANK WHEN ZERO |
| `check.data.justified` | 外部浮動小数点項目の JUSTIFIED |
| `check.data.external-name` | 一つのプログラムの二つの EXTERNAL の記述が同じ外部名を持つ |
| `check.types.typedef-level` | レベル 01 でも 77 でもない項目の TYPEDEF |
| `check.types.typedef-filler` | 名前のない TYPEDEF |
| `check.types.beside-typedef` | TYPEDEF と並べられない句 |
| `check.types.value-in-type` | 型の中の項目の VALUE |
| `check.types.usage-above` | 上位に USAGE 句のある項目の下の型 |
| `check.types.several` | 同じ名前の複数の型 |
| `check.types.type-clause` | Micro Focus の TYPE。.NET や JVM のためのもの |
| `check.types.refused` | 型からすべてを得る項目が持てないもの |
| `check.types.group-local` | 局所項目の型としての集団 TYPEDEF |
| `check.layout.occurrences` | 出現回数が分からない |
| `check.layout.length` | 項目の長さが分からない |
| `check.layout.return-code` | 表示するか文字の項目に転記する RETURN-CODE で、4 バイトか 8 バイトか分からないもの（[指令](directives.md#ポインターと-return-code-の大きさ)） |
| `check.layout.alignment` | SYNCHRONIZED。境界合わせがコンパイラーの設定による |
| `check.layout.bits` | バイトの境界から始まらない出現 |
| `check.layout.boolean` | ODOSLIDE での同じレコードのブール項目と可変長テーブル |
| `check.layout.count-item` | OCCURS DEPENDING ON の項目が、可変長テーブルの後、または自分のテーブルの始まりから後の同じレコードの中にある |
| `check.value.not-a-number` | 数字項目の数でない VALUE |
| `check.value.unsigned` | 符号なし項目の負の VALUE |
| `check.value.edited` | 数字編集項目の VALUE が数 |
| `check.value.no-literal` | 条件名の VALUE が定数でも定数名でもない |
| `check.value.alphabetic` | 英字項目の VALUE が ZERO |
| `check.moves.kinds` | 転記できない種類の項目の間の転記 |
| `check.moves.literal` | その項目に転記できないリテラル |
| `check.moves.not-integer` | 整数を表さない文字定数の数への転記で、ゼロになるもの |
| `check.moves.decimals` | 小数を取らないところへの小数のある数の転記 |
| `check.storage.shared` | ある項目を読み、それと記憶域を共有する別の項目を変える文。IBM のみ、どちらも変えない `INSPECT TALLYING` の被検査項目が `BEFORE` または `AFTER` の後ろのテキスト（identifier-4）と記憶域を共有する場合も対象です（Enterprise COBOL 6.4 Language Reference の 387 ページ）。Micro Focus と IBM の場合（[記憶域を共有する作用対象](overlapping-operands.md)） |
| `check.arithmetic.not-numeric` | 算術演算の中の数でないもの |
| `check.arithmetic.not-integer` | 整数が要るところの整数でないもの |
| `check.compare.kinds` | 比較できない種類の項目の比較 |
| `check.string.operand` | STRING に使えない項目 |
| `check.string.receiver` | STRING の受け取り側にある集団項目（Micro Focus：HRLHLHPDFC07） |
| `check.string.pointer` | STRING または UNSTRING の POINTER で、テキストの長さに 1 を加えた値が入らないもの（HRLHLHPDFC07、HRLHLHPDFC0B。IBM、ISO 1985、RM/COBOL の STRING も） |
| `check.string.delimited` | DELIMITED BY のない UNSTRING の DELIMITER IN または COUNT IN（HRLHLHPDFC0B。IBM、ISO 1985、RM/COBOL も） |
| `check.string.part` | STRING の受け取り側、または UNSTRING で分ける項目の部分参照（ISO 1985、RM/COBOL） |
| `check.string.argument` | REVERSE、UPPER-CASE、LOWER-CASE、TRIM の引数にある数（HRLHLHPDF71A、HRLHLHPDF71H、HRLHLHPDF70S、GUID-9DE0BF67。IBM と、TRIM を除く ISO 1985 も） |
| `check.inspect.lengths` | INSPECT で同じ長さでなければならない作用対象 |
| `check.subscripts.not-table` | 表にない項目の添字 |
| `check.subscripts.count` | 表の数と合わない添字の数 |
| `check.subscripts.range` | 出現回数を超える添字 |
| `check.reference.zero` | 長さ 0 の部分参照 |
| `check.reference.range` | 項目を超える部分参照 |
| `check.sections.default-by-value` | 既定値があり BY VALUE でないパラメーター |
| `check.sections.default-order` | 既定値のあるパラメーターのあとの、既定値のないパラメーター |
| `check.sections.perform-paragraph` | パラメーター付きの節の中の段落の PERFORM |
| `check.sections.typedef` | BY REFERENCE で渡す引数とパラメーターの TYPEDEF が違う |
| `check.sections.definition` | BY REFERENCE で渡す引数とパラメーターの定義が違う |
| `check.sections.arguments` | パラメーターより多い引数 |
| `check.sections.missing` | 既定値も引数もないパラメーター |
| `check.sections.by-content` | BY REFERENCE でないパラメーターへの BY CONTENT |
| `check.calls.missing` | 使われるのに渡されない、または OMITTED のパラメーター |
| `check.calls.passing` | BY REFERENCE が要るところの BY VALUE、またはその逆 |
| `check.calls.size` | パラメーターより短い引数 |
| `check.calls.parameter` | パラメーターが別のプログラムの項目であるため、引数に何をするか分からない |
| `check.calls.numbers` | 形式、小数部、バイト順がパラメーターと違う数の引数 |
| `check.calls.routine` | コンパイラのライブラリのルーチンの、そのページが認めない呼び出し |
| `check.calls.literal` | コンパイラーが受け付けないか、そのようには渡さない定数の引数 |
| `check.calls.chain` | 対象のプログラムか仮引数がその文に使えない CHAIN。実行はそこに来ると終わる |
| `check.functions.name` | ソースの関数の名前が REPOSITORY にない、または定義が参照より後ろにある（[ユーザー関数](functions.md)） |
| `check.functions.header` | 関数の見出しに RETURNING がない、または返却項目がページの規則に合わない |
| `check.functions.argument` | 関数の引数がパラメーターに渡せない |
| `check.functions.place` | 関数が受け取り側にある、または関数の外に EXIT FUNCTION がある |
| `check.files.xml-phrase` | Micro Focus の XML ファイルの READ や WRITE の AT END や INVALID KEY |
| `check.files.file-id` | Micro Focus の VALUE OF FILE-ID が ASSIGN の名前に優先するファイル（[影響を受けるプログラム](file-id.md)） |
| `check.sort.place` | 宣言部分、または SORT や MERGE の手続きの中でのファイルの SORT または MERGE |
| `check.sort.repeated` | MERGE が 2 回指定するファイル |
| `check.objects.invoked` | INVOKED の verb-signature に `<OBJECT>`、`<SELF>`、`<THIS>` のどれもない、または複数ある（HRLHLHOOXT08） |
| `check.objects.invoked-place` | 外部クラスのメソッドでも呼び出しプロトタイプでもない単位の PROCEDURE DIVISION 見出しにある INVOKED（HRLHLHOOXT08） |
| `check.objects.inherited-data` | クラスが WITH DATA で得るデータで、もう一方のクラスのソースが見つからない、複数ある、読めない、同じソースである、または逆にデータを受け取るため不明なもの、または継承できないもの（15.2.1、HRLHLHOOXT02）。一方のプラットフォームの分岐だけを読んだソースのクラスも含む（[条件](directives.md#if-と-if-の条件)） |
| `check.cics.commarea-size` | DFHCOMMAREA と長さの違う COMMAREA |
| `check.sql.sqlca-not-filled` | 全体を転記するか渡す SQLCA。設定しないフィールドや値が不明になりうるフィールドがある（[SQL](input/sql.md#sqlca-全体)） |
| `check.unsupported.feature` | Cobaltite が対応していない、または規則が示さないもの |
| `run.program.letters` | `NOCASE` と `FOLD-CALL-NAME"LOWER"` で、大文字を含む `SET ... TO ENTRY` または `ADDRESS OF PROGRAM` の名前。実行が `UCA082` で終わることがある |
| `run.program.shared-name` | 複数のプログラムまたは入口点が持つ名前の CALL、CHAIN、CANCEL、SET ... TO ENTRY、ADDRESS OF PROGRAM。Micro Focus の CALL、CHAIN、CANCEL は、[ファイルの一つがその名前であれば](program-names.md#a-copy-of-a-program)含まない |
| `run.program.not-executable` | ソースにある、実行できないもの |
| `run.program.inherited-data` | 継承できないクラスのデータ |
| `run.rules.assumed` | プログラムの動作が依存する、仮定にすぎない規則 |
| `run.call.library-routine` | Cobaltite にないコンパイラのライブラリのルーチンへの `CALL`、`SET ... TO ENTRY`、`ADDRESS OF PROGRAM`（[ライブラリのルーチン](library-routines.md)） |
| `run.program.not-given` | 渡されていないプログラムの `ADDRESS OF PROGRAM`。値は `NULL` になる（[program-names.md](program-names.md#address-of-program)）。`run`、`test` と、`--for run` または `compile` を付けた `check` が示す。`compile` と `java` は同じ文を示す |
| `run.program.routine-address` | `MQCONN` のような実行時システムのルーチンの `SET ... TO ENTRY`。ポインターでは呼び出せないので、このアドレスの `CALL` は実行を終わらせる（[program-names.md](program-names.md#set-to-entry-of-a-routine)）。`run`、`test` と、`--for run` または `compile` を付けた `check` が示す。`compile` と `java` は同じ文を示す |
| `run.input.unused` | 入力の記述にあって、プログラムが使わなかったもの |
| `run.data.undefined-bytes` | 短いレコードの `READ` か `ACCEPT ... FROM ENVIRONMENT` が未定義のまま残し、`INITIALIZE` も変えなかったバイトの使用（[other-results.md](other-results.md#undefined-bytes-after-sort-cancel-initialize-and-other-statements)）、またはこの呼び出しで SET されていない指標の使用（[calls.md](calls.md#local-storage-または-linkage-の表の指標)）、またはこの呼び出しで値のない `LOCAL-STORAGE` の使用（[other-results.md](other-results.md#local-storage-without-a-value)）。`run` と `test` が示す。コンパイルしたプログラムと Java は同じ文を示す（Java は `LOCAL-STORAGE` についてまだ） |
| `run.sql.sqlda-order` | OpenESQL か Db2 の SQLDA が指す項目または標識変数で、SQLTYPE が別の `USAGE` のものなので、バイトを逆の順に扱うもの（[openesql.md](input/openesql.md#sqlda-order-of-bytes)）。`run` と `test` が示す |
| `run.sql.not-done` | SQL 文が結果のほかに求め、行わなかったもの。トレースなど |

## マニュアルが定めていない動作

プログラムが何をするかをマニュアルが定めていない点は、種類 `unspecified` の診断です（[unspecified-behaviour.md](../unspecified-behaviour.md)）。その `id` は点のコードで、`UCI031` などです。上の表の ID ではありません。

```json
{"severity": "warning", "kind": "unspecified", "id": "URR035", "name": "unspecified.run.byte-order-mf",
 "class": "unknown", "level": "unguaranteed", "source": null, "text": "...", "position": {...}}
```

- `name`：点の名前、`unspecified.<area>.<name>`。
- `class`：`undefined`、`unspecified`、`unknown` のいずれか。
- `level`：その点に効くレベル：`refuse`、`measured`、`unguaranteed`。方針のレベルで、方針に何もなければその点自身の既定です。たとえば `USC053` では `unguaranteed` です。`measured` や `unguaranteed` でもそのレベルの値がなくて拒否された点は、そのレベルを持ち、重大度は `error` です。
- `source`：測定値の測定元 `{"name", "version"}`、たとえば `{"name": "ibm-mq", "version": "9.4"}`。それ以外は `null`。
- `position`：点を判定した位置。ソースの読み込みや IR への変換のときに受け入れた点はファイルだけで、行はありません。

コードはエラーのテキストに載って運ばれ、そのテキストは判定器が書きます。今のところ出すのはインタプリタと `check` です（`check` は解析で拒否する点、たとえば UCA017 や UDI008）。Java とコンパイルしたプログラムも同じテキストから読み取りますが、そこで点を拒否する箇所はまだありません。

- 点を拒否する IR への変換のエラー（`cobaltite_ir::Error::refused`）は、`not-executable` ではなくこの診断で、`error` です。`text` はその箇所のテキストに拒否の説明を加えたものです。
- 点の拒否で終わった実行は、そのコードを `failure.id` に持ちます（run の文書を参照）。`test` は `error.id` に持ちます。`--java` と `--compiled` でも `error.id` は失敗のテキストから同じように読み取りますが、そこではまだ点を拒否しないので、今は `null` です。
- 実行中に受け入れた点は run の文書の一覧 `unspecified` です。`[{"id", "name", "class", "level", "source", "count", "position"}]` で、点ごとに 1 つ、最初に到達した文の位置と到達した回数を持ちます。`--json` なしでは、点ごとに標準エラーへ 1 行 `warning: ... (reached N times)` を、プログラムの出力の後に出します。

## run、compile、java が拒否するもの

`check --json --for run,compile,java` は、この 3 つのコマンドが実行の前に拒否するものもすべて報告します。一部のコマンドだけを書くこともできます。何も実行されず、clang も javac も要りません。

- `--for` がなければ check は解析だけをします。実行できない内容は結果と終了コードを変えません。ただし check 自身が見つけるもの（[理解できない記述項のテキスト](source-units.md#a-copybook-which-is-a-part-of-an-entry)など）は別です。
- `--for` があれば、拒否は `error` で、終了コードは 1 です。エージェントは、プログラムを実行する前にすべてを直すか、ポリシーを設定できます（[unspecified-behaviour.md](../unspecified-behaviour.md)）。
- `--for` には `--json` が必要です。

次のプログラム `P.cbl` には、Micro Focus のマニュアルが動作を定めていない文が 2 つあります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4) VALUE 'AB'.
       01 Y PIC X(4) VALUE 'AB'.
       01 N PIC 9(4).
       PROCEDURE DIVISION.
           IF (X) = (Y) DISPLAY 'EQ' END-IF.
           STRING X DELIMITED BY SPACE INTO N.
           STOP RUN.
```

```sh
cobaltite check --json --dialect mf --for run,compile,java P.cbl
```

文書のうち関係する部分です（`text` は省略しています）。

```json
{
  "command": "check",
  "diagnostics": [
    {
      "severity": "error", "kind": "unspecified", "id": "UDT042", "level": "refuse",
      "text": "(X) is an arithmetic expression ...",
      "position": { "file": "P.cbl", "line": 9, "column": 15, "copy": [] },
      "refused_by": ["run", "compile", "java"]
    },
    {
      "severity": "error", "kind": "unspecified", "id": "UDT043", "level": "refuse",
      "text": "N cannot be the target of STRING ...",
      "position": { "file": "P.cbl", "line": 10, "column": 45, "copy": [] },
      "refused_by": ["run", "compile", "java"]
    }
  ],
  "for": {
    "run": { "refused": 2, "withheld": 0, "complete": false },
    "compile": { "refused": 2, "withheld": 0, "complete": false },
    "java": { "refused": 2, "withheld": 0, "complete": false }
  },
  "exit": 1
}
```

- 拒否の種類、ID、テキスト、位置は `run --json` が示すものと同じです。マニュアルが定めていない動作なら `unspecified` とその点のコード、それ以外は `not-executable` です。各コマンド自身の関数がこれを示します。`compile` や `java` が同じ位置の同じことを別の言い方で示すときは、診断は 1 つで、テキストは `run` のものです。
- `refused_by` は、それを拒否するコマンドです。1 つのコマンドだけができないものには、`["java"]` のようにその名前だけがあります。
- check 自身が見つけたエラー（定義されていない名前など）は繰り返されず、`refused_by` が付きます。
- ポリシーが受け入れた点は、`run` が示すのと同じ警告で、拒否ではありません。
- Cobaltite にない[コンパイラのライブラリのルーチン](library-routines.md)の `CALL` は拒否ではありません。実行はそこに達したときだけ終わるからです。`--for` があるとき、注意 `CAL003` の重大度は `[lint]` のそのルールの重大度で、既定は `warning` です。警告かエラーなら終了コードは 1 です。
- Micro Focus で、定数でプログラムを指す `CHAIN` のうち、実行がそこに来ると必ず終わるものは、種類 `problem` のエラーです（`check.calls.chain`）。`--for run` か `compile` のときだけ示し、終了コードは 1 です。`refused_by` は付かず、`refused` にも数えません。コマンドはプログラムを始め、その `CHAIN` に来ない実行は普通に終わります。「必ず」とは、渡されたファイルについてのことです：作用対象の数、ヘッダの `RETURNING`、`BY VALUE` または長さの決まらない仮引数、名前としての入口点、`MOVE` が仮引数へ移せない作用対象（[calls.md](calls.md#chain-using-が止まるまたは別の値になるプログラム)）。値によるもの、項目の中の名前、渡されていないプログラムについては何も示しません。
- 複数のプログラムまたは入口点が持つ名前の `CALL`、`CHAIN`、`CANCEL`、`SET ... TO ENTRY`、`ADDRESS OF PROGRAM` も警告で（`run.program.shared-name`）、`refused_by` は付きません。実行はそこに来たときにだけ終わります（[program-names.md](program-names.md#as-with-the-name-of-another-program)）。
- `NOCASE` と `FOLD-CALL-NAME"LOWER"` で、名前に大文字がある `SET ... TO ENTRY` または `ADDRESS OF PROGRAM` は警告で（`run.program.letters`）、`refused_by` は付きません。実行がそこに来ると `UCA082` で終わることがあります（[program-names.md](program-names.md#small-letters-with-case)）。ポリシーがその点を受け入れるときと、名前が項目にあるときは出ません。`CASE` の `CALL`、`CANCEL`、`SET` にはこの警告は出ません。`CASE` では名前は書いたとおりだからです。入力の記述の `[[calls]]` の名前は、プログラムの規則の大文字と小文字の区別に従います：UNIX でレベル 16 以降と `MF` だけのときは `CASE` が既定なので、大文字と小文字の違う名前にはもう応答しません。`NOCASE` か同じ大文字と小文字で書くと回復します（[プログラム名](program-names.md#the-default-on-unix)）。

オブジェクト `for` には、書いたコマンドごとに項目があります。

| フィールド | 内容 |
|---|---|
| `refused` | `refused_by` にそのコマンドがある診断の数 |
| `withheld` | ほかの問題の結果にすぎないかもしれない拒否の数。診断には含まれません |
| `complete` | コマンドが何も拒否しなければ `true`。一覧のほかにも拒否があるかもしれなければ `false` |

何かが拒否されると、一覧は完全でないことがあります。直した後、`complete` が `true` になるまで同じコマンドを実行してください。

- 1 つの文については、最初の拒否だけを報告します。`IF` の条件が拒否されても、分岐の中の文は調べます。
- `compile` だけ、または `java` だけが拒否するものは、どのファイルにもほかの拒否がないときに報告します。
- 長さがわからない（そのため記憶域もない）項目は、項目そのもの（または理解できないデータ記述項）を報告した後、使うたびに `withheld` に数えるだけです。check のエラーがあるファイルでは、何ができないかをそれ自体で示さない拒否も `withheld` に数えます。

ファイルは、各コマンドと同じく、まとめて扱います。ソース以外にも依存するものは、コマンド自身だけが報告します。

- どのプログラムから実行を始めるか：ほかのプログラムから呼び出す必要があるプログラム（[`RETURNING` のあるもの](calls.md#a-program-with-returning-which-was-given-first)）も、単独で検査できます。最初に実行されるプログラムの [`GOBACK GIVING` が渡す状態](status.md)も報告しません。
- 入力の記述（`--input`）：これがなければ EXEC SQL、EXEC CICS、EXEC DLI は実行されません。
- メッセージ制御システム（`--mcs`）：これがなければ COMMUNICATION SECTION のあるプログラムは実行されません。
- 実行時構成。

1 つの実行の中で文字の異なるプログラム（`CHARSET"EBCDIC"` と `CHARSET"ASCII"`）は、`run` だけが拒否します。`compile` は受け入れ、コンパイルしたプログラムは開始時に同じテキストで終了し、文を 1 つも実行しません。

ソースは、書いたコマンドすべてのために 1 回だけ、`--jobs` の数のスレッドで読み込みます。解析と IR への変換（lowering）は、`run` と `compile` のために 1 回、`java` のために 1 回行います。`--jobs 1` のとき、またはクラスが `WITH DATA` で継承か拡張をするときは、ファイルごとに順に行います。結果は同じで、遅くなるだけです。クラスと、ソースに `__jvm` か `__native` があるときは、Java のために別に読み込みます。

## 位置

| フィールド | 内容 |
|---|---|
| `file` | テキストのあるファイル。プロジェクト（`--project`）からの、なければ現在のフォルダーからの相対パスで、区切りは `/`。テキストが copybook にあるときはその copybook。そのフォルダーの外のファイルは完全なパスのまま |
| `line`、`column` | テキストの始まり。どちらも 1 から数えます。column は物理行の中の文字の位置で、文字単位（UTF-8 のバイト単位ではない）で数えます。固定形式では A 領域は 8 桁目から始まります |
| `end_line`、`end_column` | 最後の文字（含む）。分からないとき、またはテキストが別の copybook で終わるときは省略 |
| `copy` | テキストを取り込んだ文。プログラムにあるものが先です。`COPY`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE` のどれも含みます。各要素はその文の `{"file", "line", "column"}`。テキストが copybook から来ていなければ `[]` |

COPY の連鎖には `--preprocess` が必要です。これがないと copybook は読まれず、その中のテキストは検査されません。

## 終了コード

| コード | `check` |
|---|---|
| 0 | 数えるものがない：確かな問題がなく、すべてのファイルを解析できた |
| 1 | 確かな問題、`dialect` の診断、解析できないファイル（[単独で読めない copybook](source-units.md#a-copybook-which-is-a-part-of-an-entry) を除く）、または `--for` があるときは拒否がある |
| 2 | コマンド行か記述が誤っている。何も検査せず、文書はない |
| 3 | ファイルを読めない、または出力を書けない。文書はない |

`--json` の有無で終了コードは変わりません。`check`、`lint`、`run`、`test`、`rules` 以外のコマンドに `--json` を付けると、コード 2 で拒否されます。

## lint の文書

`cobaltite lint --json` は、`"command": "lint"` の check の文書を出します（[lint.md](lint.md) の「出力」）。

- `diagnostics` は check の診断（`problem`、`uncertain`、`syntax`、`dialect`、`preprocessing`。書き方も ID も check と同じです）と、ルールの結果です。ルールの結果は `kind` が `lint`、`id` がルールのコード（ほかに `name`、`group`、`source`）、`severity` が設定でのその重大度です（`error`、`warning`、`info`。`off` のルールは出ません）。check の注意は `remark` の診断ではなく、ルールの結果です。
- `files` と `summary` は check と同じです。`exit`：エラー、または重大度が error か warning の結果があれば 1。info は数えません。
- 順序：各ファイルの中で、構文解析器の診断、エラーと uncertain の結果、ルールの結果。ファイルの後は、ファイルの間（呼び出し）の結果、最後に各ファイルで何も無効にしなかった抑止コメント（`MET001`、`MET002`）です。

## run の文書

```json
{
  "version": 1,
  "command": "run",
  "files": ["FAIL.cbl"],
  "diagnostics": [],
  "end": "error",
  "return_code": null,
  "failure": {
    "text": "there is no program \"NOT-THERE\"",
    "id": null,
    "position": { "file": "FAILING.cpy", "line": 1, "column": 12, "copy": [{ "file": "FAIL.cbl", "line": 5, "column": 12 }] }
  },
  "unspecified": [],
  "sql": null,
  "output": "BEFORE\n",
  "errors": "",
  "exit": 3
}
```

- `version`、`command`（`run`）、`files`、`exit` は check の文書と同じです。
- `diagnostics`：
  - ソースを読むときの診断。check と同じです。
  - `not-executable`：ソースにある、実行できないもの。
  - `library`：Cobaltite にないコンパイラのライブラリのルーチンの `CALL` ごとの `warning`（[ライブラリのルーチン](library-routines.md)）。
  - そのあとに位置のない `info`：`assumed` はプログラムの動作が仮定にすぎない規則に依存すること、`unused` は入力の記述にあってプログラムが使わなかったもの。
  - 位置のない `warning`：`not-done` は SQL 文が結果のほかに求め、行わなかったもの。OpenESQL の `SET TRACELEVEL` のトレースなど。
- `end`：実行の終わり方。

| `end` | 何が起きたか | `exit` |
|---|---|---|
| `returned` | 実行単位が終わった：STOP RUN、または最初のプログラムの GOBACK | 戻りコード：下位 8 ビット、Windows では[数の全体](status.md#the-exit-status-on-windows) |
| `error` | プログラムが誤ったこと、または未対応のことをした。`failure` が何をどこでかを示す | [Micro Focus の実行時エラー](status.md#a-run-time-error-ends-with-255)は 255、Windows では 32。それ以外は 3 |
| `input` | 入力の記述がプログラムに合わない。何も実行していない | 3 |
| `output` | プログラムの表示を書けなかった | `error` と同じ |
| `not-run` | ソースに誤り、または実行できないものがある。何も実行していない | 1 |

- `return_code`：実行単位が終わったときの戻りコード（RETURN-CODE）。それ以外は `null`。
- `failure`：`error`、`input`、`output` のとき `{"text", "id", "position"}`、それ以外は `null`。
  - `id`：実行が拒否した、マニュアルが定めていない動作の点のコード。`UMQ001` など。それ以外は `null`。
  - 実行時エラーの位置はその文の位置です。`copy` は check と同じで、`end_line` と `end_column` はありません。実行の終わりや `CANCEL` が閉じたパイプのコマンドが失敗したとき（`error`、`UFI020`）の位置は `null` です。
  - 残りの 2 つの position は `null` です。
- `unspecified`：実行中に到達して受け入れた、マニュアルが定めていない動作の点。[マニュアルが定めていない動作](#マニュアルが定めていない動作)を参照。なければ `[]`。
- `sql`：実行した EXEC SQL 文の結果。下を参照。EXEC SQL 文を 1 つも実行しなかったときは `null`。
- `output`：プログラムが標準出力に表示したもの。`errors`：UPON SYSERR（標準エラー）に表示したものと、`CLOSE` がファイルを保存できなかったときの警告。
  - バイトが UTF-8 でないときはそのフィールドが `null` になり、`output_hex` または `errors_hex` にバイトが 16 進で入ります。
- `--json` のとき、ACCEPT は引き続き標準入力を読み、標準入出力が端末でもコンソールは使いません。

### EXEC SQL 文の結果

データベースの問題を調べるためのものです。各文の結果を、プログラムが SQLCA で受け取った値で示します。OpenESQL のエラー マップ（ERRORMAP）があるときは、マップした後の値です。

```json
"sql": {
  "executed": 4,
  "codes": [
    { "sqlcode": -404, "sqlstate": "22001", "count": 1 },
    { "sqlcode": 0, "sqlstate": null, "count": 2 },
    { "sqlcode": 100, "sqlstate": "02000", "count": 1 }
  ],
  "last_error": {
    "sqlcode": -404, "sqlstate": "22001", "message": "KFPA", "statement": "DELETE FROM T",
    "position": { "file": "m.cob", "line": 6, "column": 5, "copy": [] }
  }
}
```

- `executed`：実行した EXEC SQL 文の数。エラーで終わった文も数えます。
- `codes`：SQLCODE と SQLSTATE の組ごとの文の数。SQLCODE、次に SQLSTATE の順です。
  - 入力の記述もデータベースも SQLSTATE を返さなかったときは `sqlstate` が `null` です。
  - 結果を得られなかった文は両方 `null` です。入力の記述に必要なものがなかったか、文のテキストが一部しか分からなかった場合です。このとき実行は `error` で終わり、`failure` が理由を示します。
- `last_error`：SQLCODE が 0 未満で終わった最後の文。なければ `null`。その中のパスワードは `***` です：`CONNECT` のものと、Oracle、SQL Server、Db2 の文のもの（[パスワード](input/sql.md#文の中のパスワード)）。
  - `message`：SQLERRMC。返されなかったときは `null`。
  - `statement`：プログラム中の文のテキスト。上のパスワードだけは除きます。
  - `position`：文の位置。実行時エラーと同じで、`copy` が付きます。

run の終了コードは戻りコードなので、1、2、3、32、255 が戻りコードのこともあります。どれかは `end` で分かります。`--json` がなくても終了コードは同じです。コマンド行か記述の誤りは 2、ソースを読めないときは 3 で、どちらも文書はありません。

## test の文書

`cobaltite test --json` は Micro Focus Unit Testing Framework のテスト ケースを `--json` なしと同じように実行し（mfunit.md）、標準出力の行の代わりに各テスト ケースを文書に書きます。レポートは引き続きランナーのオプションどおりに書かれます。

```json
{
  "version": 1,
  "command": "test",
  "files": ["suite.cbl"],
  "diagnostics": [],
  "cases": [
    { "name": "MFUT_Passes", "outcome": "passed", "return_code": 0, "messages": [], "error": null,
      "millis": 3, "output": "fine\n", "errors": "", "unspecified": [] },
    { "name": "MFUT_Asserts", "outcome": "failed", "return_code": 0, "messages": ["Condition 6 has failed."],
      "error": null, "millis": 1, "output": "", "errors": "", "unspecified": [] },
    { "name": "MFUT_Errs", "outcome": "errored", "return_code": null, "messages": [],
      "error": { "text": "there is no program \"NoSuchProgram\"", "position": { "file": "suite.cbl", "line": 19, "column": 8, "copy": [] } },
      "millis": 1, "output": "", "errors": "before\n", "unspecified": [] }
  ],
  "summary": { "run": 3, "passed": 1, "failed": 1, "errored": 1 },
  "exit": 1
}
```

- `version`、`command`（`test`）、`files`、`exit` は check の文書と同じです。
- `diagnostics`：run の文書と同じです。
- `cases`：実行した順のテスト ケース。

| フィールド | 内容 |
|---|---|
| `name` | エントリポイントの名前。レポートと同じ |
| `outcome` | `passed`、`failed`、`errored` のいずれか |
| `return_code` | テスト ケースの RETURN-CODE。errored のときは `null` |
| `messages` | 単体テスト ルーチン（MFU-ASSERT-FAIL-Z など）のメッセージ。順に並ぶ |
| `error` | errored のとき `{"text", "id", "position"}`。`id` は run の `failure.id` と同じ。それ以外は `null` |
| `millis` | 実行時間（ミリ秒） |
| `output`、`errors` | 表示したもの、UPON SYSERR に表示したもの。run の文書と同じ |
| `unspecified` | 到達し、あるレベルが受け入れた、マニュアルが定めていない動作の点。一覧の形は run の文書と同じ。`--compiled` と `--java` では `null` で、警告は `errors` の行 |

- 戻りコードが 0 でない（`-ignore-return-code` がない場合）か、単体テスト ルーチンのメッセージがあると、テスト ケースは failed です（GUID-338FFB06）。
- `--java` は `javac` と `java` を `-XX:-UsePerfData` で起動します。JVM が性能データのファイルについての警告を出力に書かないようにするためで、これらのプロセスは `jps` と `jstat` に表示されません。
- `--compiled` と `--java` では各テスト ケースが別プロセスで実行され、その出力も文書に入ります。
  - このときエラーの position は `null` で、text は `--json` なしと同じく位置で始まります。
- `summary`：実行、成功、失敗、エラーのテスト ケースの数。

終了コードはランナーのもの（GUID-C5A44CCA、mfunit.md）で、`--json` の有無で変わりません：

| コード | `test` | 文書 |
|---|---|---|
| 0 | すべて成功 | あり |
| 1 | 失敗またはエラーが 1 つ以上 | あり |
| 36 | ソースに誤りがある | あり。診断を含み、テスト ケースはなし。読んだあとコンパイル（`--compiled`）や翻訳（`--java`）ができないときはなし |
| 32、34、35、38、42 | 無効な引数、テスト スイートがない、そのテスト ケースがない、レポートを書けない、拒否されるもの | なし。理由は標準エラーに書かれる |

## rules の文書

方言の規則と、Pro\*COBOL を使う場合は有効なオプションです（[有効なオプション](input/procobol-options.md#procobol-in-force)）。抜粋：

```json
{
  "version": 1,
  "command": "rules",
  "rules": [{ "key": "storage.address", "value": "4", "evidence": "manual", "file": "IBM" }],
  "missing": [],
  "pro_cobol": "26",
  "options": [
    { "name": "END_OF_FETCH", "value": "100", "source": "file", "file": "home/precomp/admin/pcbcfg.cfg", "line": 2, "by_mode": "ANSI" },
    { "name": "NESTED", "value": "NO", "source": "command-line" }
  ],
  "files": [
    {
      "file": "p.cob",
      "pro_cobol": "26",
      "options": [{ "name": "NESTED", "value": "NO", "source": "command-line" }],
      "inline": [{ "name": "MAXOPENCURSORS", "value": "20", "position": { "file": "p.cob", "line": 4, "column": 12, "copy": [] } }]
    }
  ],
  "exit": 0
}
```

- `rules`：`key`、`value`（TOML の書き方）、`evidence`（ファイルに記述がなければ `null`）、`file`。`missing`：値のない規則。どちらも `--project` を使わないときだけあります。
- `pro_cobol`：Pro\*COBOL のバージョン。ほかのプリコンパイラを使う場合や、プリコンパイラを使わない場合は `null` で、`options` は空です。最上位のこの 2 つは `--project` を使わないときだけあり、`files` の中のものはソースごとです。
- `options`：値の指定も既定値もないオプションの `value` は `null` です。`source`：`default`、`file`（`file` と `line` が付く）、`project`、`command-line`、`cobsql`。`by_mode`：値が MODE によるときの MODE の値で、`source` は MODE の出どころです。`unspecified`：値についてページどうしが食い違うとき、実行時に当たる点で、`USQ080` などです。このとき `value` は `null` です。
- `files`：指定したソース。`--project` を使わないときは、Pro\*COBOL の場合だけ入ります。`inline`：ソースの `EXEC ORACLE OPTION` で、`position` の書き方はほかの文書と同じです。
- `exit`：解析できないソースがあれば 1 で、`inline` に欠けがあるかもしれません。それ以外は 0 です。

### rules --why の文書

`cobaltite rules --why run.quote --json`（[自分の規則ファイル](rule-files.md#値の出どころ)）：

```json
{
  "version": 1,
  "command": "rules",
  "release": "MF:VC-2.3-U2-OURS",
  "storage_checked": null,
  "why": [
    {
      "key": "run.quote",
      "value": "\"apostrophe\"",
      "evidence": null,
      "from": [
        { "value": "\"apostrophe\"", "file": "/work/our.toml", "line": 12, "since": "VC-2.3-U2-OURS", "comment": "Our handbook, page 7." },
        { "value": "\"quotation-mark\"", "file": "MF-run", "line": 247, "since": null, "comment": "" }
      ]
    }
  ],
  "exit": 0
}
```

- `release`：値がどのリリースのものか。規則ファイルが加えたリリースなら、そのファイルの名前です。
- `storage_checked`：そのリリースの記憶域のページを読んだかどうか。キーが `storage` の外のとき、またはバージョンがないときは `null` です。
- `why`：規則なら一つ、節ならその規則ごとに一つ。値のない規則の `value` は `null` です。`from`：それぞれのファイルの内容で、使われるものが先頭です。`since` はどのリリースからか、`comment` はファイルの中で値に添えられた注釈です。
- 指令では `key` の代わりに `directive` があり、`from` には `file`、`line`、`page`、`has`（ファイルに記述がなければ `null`）、`missing`（そのリリースにない理由）、`values` が入ります。そのリリースにあるかどうかをどのページも述べていないときは、`has` が `null`、`untold` が述べられていない内容、`point` がそれを決めるコードになり（[マニュアルに定めのない動作](../unspecified-behaviour.md)）、それ以外では両方とも `null` です。`values` のそれぞれには `value` と、同じ `has`、`missing`、`untold`、`point` があります。
