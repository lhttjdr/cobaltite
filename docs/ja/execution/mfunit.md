# Micro Focus の単体テスト：`cobaltite test`

`cobaltite test` が Micro Focus の単体テスト（MFUnit）をどう実行するかを説明します。

関連：[coverage](coverage.md) · [json](../using/json.md) · [input](../using/input/README.md) · [文書の目次](../README.md#文書の目次)

`cobaltite test` は、Micro Focus Unit Testing Framework（MFUnit）のテスト ケースを、Visual COBOL と
Enterprise Developer の `mfurun` と同じようにインタープリターで実行します。規則は Visual COBOL 11.0 のページ（日本語版）
によります。5.0 から 10.0 と Enterprise Developer 5.0 から 11.0 のページも同じです。ほかにチュートリアル
CBVCEL00_1100_NAUT と CBVCEL00_1100_01_JVUT によります。どの規則にもページを示しています。
`crates/cobaltite-interp/tests/entries.rs` と `apps/cobaltite-cli/tests/unit_test.rs` のテストがそれらを引用します。
製品とは比較していません。

```text
cobaltite test [-<ランナーのオプション>]... <テスト スイート> [<ほかのソース>]...
```

## テスト スイートとテスト ケース

- テスト スイートは最初のソースの最初のプログラムで、`mfurun` が受け取る `.dll` に当たります。ほかのソースは、
  それが呼び出すプログラムです。
- テスト ケースは、名前が `MFUT_` で始まる入口点です。接頭辞の後が同じ名前の `MFUS_` と `MFUE_` が、その
  セットアップとティアダウンです（GUID-E6B7EBE0、GUID-12A1EE74）。PROGRAM-ID が `MFUT_` で始まるプログラムは、
  それ自体がテスト ケースです（GUID-03EA7C79）。
- どのテスト ケースも、スイートが前に実行されていないかのように実行します。デフォルトの `-isolate:true` と
  `-process:separate` のとおりです（GUID-E3D17BF8）。まずプログラム自体を呼び出し、次にセットアップ、テスト ケース、
  ティアダウンの順です（GUID-E6B7EBE0）。これらは 1 回の実行の中なので、WORKING-STORAGE と RETURN-CODE は前の呼び出しが
  残したままです（HRLHLHCLANU020）。
- テスト ケースは、戻りコードが 0 で、どの単体テスト ルーチンも失敗を伝えなかったときに合格です（GUID-338FFB06、
  GUID-530BEEE6）。`GOBACK RETURNING` はその呼び出しのコードだけを返します（HRLHLHPDF907）。`MOVE … TO RETURN-CODE`
  はティアダウンまで残ります。
- スイートはランナーが呼び出すので、`GOBACK RETURNING` が指すものは[実行の状態](../using/status.md)ではありません。戻りコードは、`GIVING` のない `CALL` と同じく、それを `MOVE` した値です（HRLHLHPDF804）。`COMP-5` でない項目でも同じです。大きさは `RTNCODE-SIZE` にかかわらずアドレスの大きさです。数字でない文字やアドレスは、テスト ケースをエラーで終わらせます。`EXIT PROGRAM` もランナーに戻ります。3 つの実行方法はどれも同じです（テスト `a_test_case_gives_back_to_the_runner_as_to_a_caller_hrlhlhpdf804_guid_338ffb06`）。
- テスト ケースはソースの順に実行します。順序を示すページはありません。
- `mfunit.cpy` を組み込みで持っています。接頭辞、ルーチンの名前、`MFU-PASS-RETURN-CODE` があります。`--project`
  がないとき、`cobaltite test` は `--dialect MF` と `--preprocess` を加えます。

## ENTRY

Micro Focus の `ENTRY` 文（形式 1、HRLHLHPDF902）は `cobaltite run` と `cobaltite test` が実行し、`compile` が作る
プログラムと Java でも実行されます。プログラム `apps/cobaltite-cli/tests/compile/entries*-mf.cbl` は三つのどれでも同じことをし、
同じメッセージで失敗します（`apps/cobaltite-cli/tests/compile.rs` のテスト `compiled_programs_do_what_run_does` と
`crates/cobaltite-java/tests/files_and_calls.rs` の `micro_focus_entry_points`）。

- その名前の `CALL` は、`ENTRY` の次の実行可能文から続けます。名前はリテラル、またはリテラルとレベル 78 の定数の連結
  （`MFU-TC-PREFIX & "Name"` など）です。
- 入口点を呼び出せるのは、プログラム自体が呼ばれた後だけです。`CANCEL` の後も同じです（HRPGRHPROG03）。それより前の
  呼び出しはプログラムを止めます。このページは MFENTMAP 機能を、古いマニュアルは静的にリンクしたプログラムを例外としています
  （Object COBOL 4.1、Server Express 2.0 と 4.0 SP2 の `prlimi`）。どちらもここでは扱いません。
- 手続きポインタの `SET ... TO ENTRY` は、`CALL` と同じように入口点を探します（HRLHLHPDFC03）。ただし、`FOLD-CALL-NAME` はその名前に影響しません（HRCDRHCDIR3F）。大文字と小文字を区別するかは、文のあるファイルで決まります（[プログラムの名前](../using/program-names.md)）。入口点のあるプログラムがまだ呼ばれていないか、その後 `CANCEL` された場合、ポインタが持つのは "the address of a COBOL system error procedure" です。それによる `CALL` は、後でプログラムを呼んだ場合もプログラムを止めます。
- ほかのプログラムの中にあるプログラムには `ENTRY` を書けません（HRLHLHPDF902、HRPGRHPROG03）。127 バイトを超える名前は
  拒否します。名前は 127 バイトに切り詰められるとページにありますが、名前全体の `CALL` が何を見つけるかは書かれていないためです
  （HRPGRHPROG03）。MAPNAME は一番外側のプログラムの名前と同じようにこれらの名前を変えます（HRCDRHCDIR8X）。
- `ENTRY ... USING` は、その名前の `CALL` の引数を、自分の順序と自分の `BY REFERENCE`、`BY VALUE` で受け取ります（HRLHLHPDF902）。そこに書かれていないパラメーターは、`STICKY-LINKAGE` が残す場合（HRCDRHCDIR6S）を除き、そのときアドレスを持ちません。Java ではまだ対応していません。
- 拒否するもの：見出しと違う呼び出し規則の `ENTRY`、`RETURNING` 付きの `ENTRY`、CICS や IMS のプログラムの `USING` 付きの `ENTRY`。前の文から制御が `ENTRY` に来ること。そのとき
  どうなるかは HRLHLHPDF902 にも HRPGRHPROG03 にも、[調べた資料](#調べた資料)のページにも書かれていません。
- 初期プログラムは呼ばれるたびに初期状態から始まる（HRLHLHCPRO01U042）ので、`CANCEL` の後と同じく、戻った後にはその入口点を
  呼び出せません。
- Java でだけ拒否するもの：ほかの文の中の文のブロックにある `ENTRY`（終わりのない `IF` の中など）。HRLHLHPDF902 は JVM COBOL
  への変換時にこれを許可していません。同じ文の中で `ENTRY` より前にある `NEXT SENTENCE`。そのとき実行中かもしれないプログラムや、
  見出しの `USING` の後に項目があるプログラムの入口点の `CALL`。Java ではプログラムごとにオブジェクトが一つで、パラメーターはその
  フィールドだからです。

`cobaltite test` はテスト スイートをインタープリターで実行します。`--compiled` を付けると、`cobaltite compile` と同じようにスイートを
コンパイルし（`--clang` と `--native-lib` があればそれを使います）、`-process:separate` のとおり各テスト ケースをそれぞれのプロセスで
実行します："one for the test runner and one for each test case within the run"、そのため "the parent test runner process can log
errors and continue with the test run in the event of a test case failure"（GUID-E3D17BF8、Visual COBOL 9.0 の英語版）。そのプロセスでは
ランタイムがプログラムを呼び出し、続いて準備、テスト ケース、後処理の入口点を呼び出し、単体テスト ルーチンを持ち、各呼び出しの結果を
ランナーに伝えます。規則とメッセージはインタープリターと同じで、テキスト レポートは `interpreted` のところが `compiled` になります
（`apps/cobaltite-cli/tests/unit_test.rs` のテスト `test_suites_do_the_same_compiled_and_in_java`）。`--java` を付けると、
`cobaltite java` と同じようにスイートを翻訳し、同じやり方でテスト ケースを一つ実行するクラス `CobaltiteUnitTest` を作り、
`javac` でコンパイルして、各テスト ケースを `java` でそれぞれの JVM で実行します。どちらも `PATH` にある必要があります。
テキスト レポートは `in Java` になります。Java の実行時エラーもインタープリターと同じくどこで起きたかを伝えるので、
メッセージは三つの実行で同じです。Java が
翻訳しないもの、たとえば与えられていないプログラムの `CALL` は、実行の前にコード 42 で拒否します。

テスト ケースの終わりには、開いたままのファイルを閉じます。実行時エラーの後も同じで、書いた内容は保存されます。そのファイルに書き込めないときは、テスト ケースは `F could not be written` のエラーになります。先に実行時エラーがあれば、そのエラーを伝えます。三つの実行とも同じです（テスト `files_left_open_at_an_error_are_saved_guid_4f11d926` と `files_left_open_which_cannot_be_written_guid_e3d17bf8`）。

## 単体テスト ルーチン

単体テスト ルーチン（GUID-D6AC86CD）のうち次のものを、`cobaltite test` が実行するテスト ケースの中でだけ使えます。

| ルーチン | ページ | 受け取るもの |
| --- | --- | --- |
| `MFU_ASSERT_FAIL`、`MFUFMSG` | GUID-4F11D926、GUID-7412461D | 参照渡しのメッセージ、値渡しのその長さ |
| `MFU_ASSERT_FAIL_Z`、`MFUFMSGZ` | GUID-E42A30E9、GUID-655B7E7E | null で終わるメッセージ |

拒否するもの：`CALL` の `RETURNING` の後の項目（ページにこの句はありません。[UCA040](../unspecified-behaviour.md#登録済みの点)）、項目より大きい長さ、null のないメッセージ、セットアップやティアダウンの中、または `cobaltite test` の外での
これらのルーチン、データ駆動型テストのための `MFU_GET_FILE` / `MFUGETF`（GUID-232346CA、GUID-80E9EDC2）。

## ランナーのオプション

`mfurun` のオプションです（GUID-E3D17BF8）。`-I` や `--project` など、Cobaltite 自身のオプションも一緒に指定できます。

| オプション | |
| --- | --- |
| `-testcase:name,…` | これらのテスト ケースだけ。名前はレポートに出るとおり（`MFUT_…`）で、テスト フィクスチャ ファイルのセクションと同じです（GUID-D730F1F8）。`-testcase:@file` は拒否します。ファイルの書き方を示すページがないためです |
| `-verbose[:true\|false]` | Cobaltite が各テスト ケースの結果を表示します。画面の出力は Cobaltite 独自のもので、`mfurun` のものではありません |
| `-ignore-return-code[:true\|false]` | 戻りコードではテスト ケースを失敗にしません |
| `-report:printfile`、`noprintfile`、`junit`、`nojunit` | テキスト レポート（デフォルト）と JUnit レポート |
| `-reportfile:file`、`-outdir:folder` | テキスト レポートの名前（デフォルトは `<スイート>-report.txt`）と、レポートのフォルダー（デフォルトはカレント フォルダー）。`-outdir` がないとき、ほかのフォルダーにあるスイートは拒否します（42）。ただしレポートがない場合は別です。`-outdir` の説明はレポートをテストを実行したディレクトリに置き（GUID-E3D17BF8）、GUID-F0EE10E3 はスイートと同じディレクトリに置くとしているためです（Visual COBOL 9.0 の英語版も同じ） |
| `-junit-packname:name` | JUnit レポートのパッケージ名。JUnit レポートに必要です |
| `-process:separate`、`-isolate:true` | デフォルト値です。`single` と `false` は拒否します。そのときテスト ケースが何を共有するかを示すページがないためです |

ほかのオプションはすべて拒否し、コードは 42 です：`-report:markdown`、`-report:timings-csv`、`-trait`、テスト フィクスチャ
ファイル（`.mfu`、`-generate-mfu`）、データ駆動型テスト、`-jit`、デバッガー、`-application-exe`、`-jenkins-ci`、
`-silk-central`、`-diagnostics-color`、`-high-res-timer`、`-generate-flist`、`-shortcuts`。

Cobaltite 独自の `--coverage[=<file>]` と `COBALTITE_COVERAGE` は、各テスト ケースの文、手続き、分岐を、そのテスト ケースの名前のセッションに数えます。インタープリターでも `--compiled` でも使え、`--java` では JaCoCo が数えます（[coverage.md](coverage.md#単体テスト)）。

## レポートと終了コード

- テキスト レポートは GUID-F0EE10E3 の形式です。合格（`Completed / Passed`）またはエラーのテスト ケースと、その時間と戻りコード、
  そして集計です。"Overall Result : Passed" は CBVCEL00_1100_NAUT（26 ページ）によります。最初の 2 行は Cobaltite の名前です。
- JUnit レポートはテスト ケースごとに 1 つのファイル `TEST-<パッケージ>-<テスト ケース>.xml` で（GUID-E3D17BF8）、
  GUID-8BC34B95 の図のとおりです。エラーのテスト ケースには `error` 要素があり、その message はエラーの最初の行です。
- エラーは、プログラムを止めたものについての Cobaltite のメッセージで、ソースの中の位置が付きます。
- 失敗したテスト ケースをレポートがどう示すかは、どのページにもありません：Status 行、メッセージ、`<failure>` 要素。
  そのため、そのようなテスト ケースがあるときはレポートを書かず、コードは 42 です。レポートなし（`-report:noprintfile`）
  なら、コード 1 で失敗を伝えます。
- 終了コードは GUID-C5A44CCA のとおりです：0 すべて合格、1 失敗またはエラーが 1 つ以上、32 無効な引数、34 スイートがない、
  35 そのテスト ケースがない、または 1 つもない、36 ソースにエラーがある、38 レポートを書けない、42 拒否したもの。
- `--json` は Cobaltite 独自のオプションで、各テスト ケースの結果を標準出力の行の代わりに 1 つの JSON 文書として書きます。終了コードは同じです（json.md の「test の文書」）。
- どのマニュアルも述べていないが、あるレベルで受け入れる動作の点（[マニュアルが定めていない動作](../unspecified-behaviour.md)）、たとえば `UCA040` の警告は、`cobaltite run` と同じように、テスト ケースごとに標準エラーに出ます。`--json` では、そのテスト ケースの一覧 `unspecified` に入ります。`--compiled` と `--java` の警告は、そのテスト ケースの `errors` に入ります。
- 実行時に拒否するものも 42 で終わります：テスト ケースの中の STOP RUN、プログラム自体・セットアップ・ティアダウンの
  0 でない戻りコード、インタープリターがサポートしないもの。

## まだのもの

- テスト ケースのメタデータ（`MFUM_`）、データ駆動型テスト（`MFUDS_`、`MFUDE_`）、グローバルな入口点（`MFUGM_`、`MFUGA_`）：
  そのような入口点があるスイートは拒否します。タイムアウトとテスト フィクスチャ ファイルもまだです。
- 項目 `MFU-MD-…` と `MFU-DD-…`（完全な記述を示すページがありません）、`MFU-FAIL-RETURN-CODE`（値を示すページがありません）：
  `mfunit.cpy` にはないので、それらを使うプログラムはコンパイルできません。
- GUID-EA6054B9 の制限（テスト ケースではネイティブのオブジェクト指向 COBOL とユーザー インターフェイスの構文は使えない）は検査しません。

## 調べた資料

- 失敗したテスト ケースのテキスト レポート、`<failure>` 要素、`MFU-FAIL-RETURN-CODE` の値：Visual COBOL 5.0 から 11.0 と
  Enterprise Developer 5.0 から 11.0 の MFUnit のページ（日本語版。GUID-56868D50、GUID-D6AC86CD、GUID-10D3F8CE と
  その下のページ）、CBVCEL00_1100_NAUT と CBVCEL00_1100_01_JVUT。例では `MFU-FAIL-RETURN-CODE` を使っていますが、
  値を示すものはありません。microfocus.com は英語版のページに 403 を返します。Visual COBOL 9.0 for Eclipse（UNIX）の
  MFUnit のページ 76 のうち、Wayback Machine が保存していた 59 は 2025 年のもので
  （`http://web.archive.org/web/<capture>id_/https://www.microfocus.com/documentation/visual-cobol/vc90/EclUNIX/<page>`、
  それぞれ `reference/micro-focus/visual-cobol-9.0-en-unix/sources.tsv` にあります）、そのどれにもこれらはありません。
  日本語版のページと同じことが書かれていて、GUID-338FFB06 は失敗のルーチンを呼ばずに最後まで実行したかリターン コードが 0 の
  テスト ケースは合格とし、GUID-5C286FF5 と GUID-82574520 は値を示さずに `goback returning MFU-FAIL-RETURN-CODE` を
  使っています。残りの 17 は保存されていませんでした。
- 同じことを docs.rocketsoftware.com の検索で Visual COBOL と Enterprise Developer 7.0 から 12.0 の英語版と日本語版のページについて再び調べました（[evidence.md](../evidence/micro-focus.md#mfunit-failed-test-cases)）：
  - 12.0 の GUID-F0EE10E3 も、合格かエラーのテスト ケースしか示しません。
  - GUID-82AD0B05 は値を示さずに `MFU-FAIL-RETURN-CODE` を使っています。
  - 失敗したテスト ケースの Status 行や `<failure>` 要素を示すページはありません。7.0 から 9.0 の Jenkins の例はコンソールだけを示します：`Completed test case : … - Failed`。
- `ENTRY` への制御の流れ込み：ここにあるどの版の `ENTRY` 文のページにも書かれていません。どれもその名前の `CALL` のことだけです。
  それらのページは次のとおりです：Object COBOL 4.1（UNIX 版 4.1.20 と Developer Suite 4.1.40 も）、Net Express 3.0、3.1、4.0、
  Server Express 1.0 から 2.2 SP1 の `lrpdf9`、Server Express 2.2 と 4.0 SP2 の日本語版の `lrpdf9`、Net Express 5.0 と
  Server Express 5.0 の `lhpdf902`、Visual COBOL 3.0 から 11.0 と Enterprise Developer 2.1 から 11.0（日本語版）の
  HRLHLHPDF902。ほかに：Visual COBOL 11.0 の HRPGRHPROG03、Object COBOL 4.1 と Server Express 2.0、4.0 SP2 の `prlimi`、
  `prwrit`、`prcall`（入口点）、Server Express 4.0 SP2 の `lhpdf40q` と `lhpdf620`、`ENTRY` 文のない Personal COBOL 1.1
  のクラス ライブラリのソース。Net Express 5.0 日本語版の PDF はテキストとして読めませんでした。
