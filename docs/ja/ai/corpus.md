# 変更を試すためのプログラム

この文書は英語版 [`docs/ai/corpus.md`](../../ai/corpus.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `78f4056` です。

変更の前後に試すための公開 COBOL リポジトリです。

関連：[performance](../execution/performance.md) · [compatibility](../dialects/compatibility/README.md) · [文書の目次](../README.md#文書の目次)

リポジトリのテストデータのほかに、変更は公開リポジトリの COBOL プログラムで試しています：1393 のファイルを変更の前後で検査し、新しく出たメッセージや消えたメッセージをすべて確認します。それらはこのリポジトリには含まれず、それぞれに独自のライセンスがあります。必要なときに改めてクローンしてください：

| リポジトリ | コミット |
|---|---|
| <https://github.com/shamrice/COBOL-Examples> | `5c6dc7ceda` |
| <https://github.com/gaessaki/COBOLCalc> | `3e4af9afba` |
| <https://github.com/nuranjanagit/COBOL_TANDEM_CONVERSION-NURANJANA> | `a239740119` |
| <https://github.com/ojunkes/CobolWeb> | `2f49e78311` |
| <https://github.com/shreemithran/Hp-NonStop-Bootcamp> | `bfe7940e68` |
| <https://github.com/IBM/IBM-Z-zOS> | `b92569eeaa` |
| <https://github.com/wenhan-sqs-org/NetCobol-scan> | `797e0d3e5c` |
| <https://github.com/angeloa/TANDEM-COBOL> | `96c386d3f0` |
| <https://github.com/aws-samples/aws-mainframe-modernization-carddemo> | `59cc6c2fd7` |
| <https://github.com/cicsdev/cics-async-api-credit-card-application-example> | `c32c52fcfd` |
| <https://github.com/cicsdev/cics-banking-sample-application-cbsa> | `6727d03718` |
| <https://github.com/cicsdev/cics-genapp> | `f6f3f4b258` |
| <https://github.com/ve3wwg/cobcurses> | `fffa1142c1` |
| <https://github.com/Apress/cobol-VB-on-.net> | `1113fe35af` |
| <https://github.com/neopragma/cobol-check> | `c79624bd28` |
| <https://github.com/openmainframeproject/cobol-programming-course> | `780b1c9624` |
| <https://github.com/neopragma/cobol-samples> | `11ad5f8c9f` |
| <https://github.com/bpdts/cobol-task> | `4e96e4960b` |
| <https://github.com/neopragma/cobol-unit-test> | `8e2c04fc8c` |
| <https://github.com/IBM/dbb-zappbuild> | `796f48dd82` |
| <https://github.com/OlegKunitsyn/fuji-bitwise> | `eb305ac50c` |
| <https://github.com/OCamlPro/gnucobol-contrib> | `789bc95d2d` |
| <https://github.com/debinix/openjensen> | `62cf0e3bc4` |
| <https://github.com/darmin/sample-mainframe-repo> | `61e51d123a` |
| <https://github.com/rsduapitue-del/visual-cobol> | `f35f2820bf` |
| <https://github.com/walmartlabs/zFAM> | `f57e36adec` |
| <https://github.com/IBM/zopeneditor-sample> | `8f9835308d` |

Micro Focus については、84 の公開リポジトリの COBOL ファイルを持つデータセット [X-COBOL](https://doi.org/10.5281/zenodo.7968845) もあります。そのうち `abrignoli/COBSOFT` のものは Micro Focus 向けに書かれた 45 のプログラムで、画面と索引ファイルを持ちます。一つを除いてすべて構文解析できます：`--dialect MF` で、`-I` の後にそのフォルダ自身を指定します。

次のものも Micro Focus 向けに書かれています。最初のものは群を抜いて大きく、4520 のファイルがあります。すべてにライセンスがあるわけではないので、そのどれもこのリポジトリにコピーしてはなりません。

| リポジトリ | コミット |
|---|---|
| <https://github.com/shujuuu/kello> | `c73a3c9860` |
| <https://github.com/pingleware/apac-accounting-code> | `bee104c735` |
| <https://github.com/ssalvatella/CitaME> | `1ba1cd156b` |
| <https://github.com/RoySpino/InGen_Soda_Machine> | `511b1365e4` |
| <https://github.com/paolopig/cobol_vs> | `e0e86e9793` |
| <https://github.com/petli/VisualCobolCodeExamples> | `2f49a144a5` |
| <https://github.com/10thTARDIS/COBOL_Projects_Spring_2017> | `f056f335ba` |
| <https://github.com/alto4/CobolFinalProject> | `20afc20d64` |
| <https://github.com/smitpatelx/cobol_project> | `f643b5eba6` |
| <https://github.com/kiranhexaware/visual-cobol-qa-2> | `a1dfc46457` |
| <https://github.com/brokenprogrammer/CobolGL> | `ddbbc3660e` |
| <https://github.com/cledirjusto/cobol> | `3a83d6b247` |
| <https://github.com/hpaluch/cobol-demoseq> | `3f6256ad37` |

`kello` のプログラムは Dialog System の語彙を使います：`MOVE-OBJECT-HANDLE` のような文で、登録集 `DSLANG.CPY` が `INVOKED AS` で定義しています。それらはその登録集があるときにだけ構文解析できます：`--preprocess` と、`-I` の後にフォルダ `src/copybook_files`、`CPY`、`CPB`。1417 のうち 1414 が構文解析でき、残りの 3 つは一つのファイルのコピーで、その一部が上書きされています。Micro Focus COBOL に付属する `DS-CNTRL.MF` は内蔵されています。ほかのいくつかの登録集もリポジトリにはありません。

マニュアルが定めていない動作のポリシーがどのレベルでも構文解析の結果は同じですが、呼び出しプロトタイプの `INVOKED` は未規定点 `UCA017` です（[未規定の動作](../unspecified-behaviour.md#registered-points)を参照）：`check` は既定で `DSLANG.CPY` のプロトタイプを拒否し、`--unspecified UCA017=unguaranteed` は警告付きで受け入れます。

`apac-accounting-code` のプログラムは二つの時期のものです。フォルダ `New Development` の外にある 717 のうち 703 が構文解析できます。残りの 14 には誤りがあります：綴りの誤った語や欠けた語、余分なピリオド、誤った桁にあるテキスト。`New Development` では 339 のうち 108 です：ほかのうち 211 では、多くの行のテキストが誤った桁から始まっています。

再現の方法：

    cobaltite check --preprocess -I <folder of the file> -I <folders with copybooks> \
        --encoding windows-1252 --format FIXED|VARIABLE|FREE <file>

形式はファイルごとに異なります：知らないテキストが最も少なくなるもの（`cobaltite unknown`）を選んでください。登録集のフォルダはたいてい `cpy`、`copy`、`copybooks`、`cpy-bms`、`copylib` という名前で、プログラムのフォルダの隣にあります。プログラム全体ではないファイルは除きました。

GnuCOBOL の規則は、そのテストスイート（GnuCOBOL 3.2 のソースの `tests/testsuite.src/*.at`）のプログラムでも試しています：`AT_CHECK` がコンパイラに 0 を返すことを期待している `AT_DATA` の部分で、1257 のプログラムです。cobc がパスにあれば、次のコマンドは、cobc がコンパイルするプログラムについて `check` が報告するものを一覧にします：

    cargo run -p cobaltite-semantics --example compare_cobc -- --names <folder>/*.at

プログラムには、テストスイートでのオプションと登録集が与えられます。オプションのうち、こちらの検査は `-std=ibm` を `--rules GC,GC+IBM` として、`-std=mf` を `GC,GC+MF` として、`-fintrinsics` を規則 `names.intrinsics` として、`-fhp-octal-literals` を `types.hp-octal-literals` として、`-freserved-words` を `names.reserved-words` として、`-fregister` を `names.registers` として、`-freserved` と `-fnot-reserved` を `[names.words]` として扱います。cobc がコンパイルする 1255 のプログラムのうち 16 で何かが報告されます（[todo.md](../../todo.md#data-of-gnucobols-test-suite) を参照）。C の `long` は cobc を実行するコンピュータの大きさを持ちます：`GC-LP64`、Windows では `GC-LLP64`。

## 実務のプログラム（2026-12-19）

**利用者が自分たちの Micro Focus Pro\*COBOL のバッチプログラム 263 本を動かしました：29% がそのまま受け付けられ、6 つのローカルパッチで 98% になりました。** これらのプログラムはこのリポジトリにはありません。見つかったことは、何かを変える前にマニュアル（Micro Focus、Pro\*COBOL、Oracle）で確かめ、ページを示すテストを付けます。マニュアルに記述がなければ、調べたうえで拒否します。

- ソースは Shift_JIS、`PIC N` は Shift_JIS の 2 バイト文字。
- `cobaltite run --dialect MF --encoding Shift_JIS --preprocess --sql oracle:19 --precompiler-option MODE=ORACLE` と cargo の機能 `oracle` で、Oracle XE 21c に対して実行しました。本番のテスト環境の前の確認です。
- CALL のない 97 本のうち 96 本、CALL のある 98 本のうち 85 本が最後まで動きました。
- あるバッチのメインプログラムは、19 のテストサイクルのうち 12 で期待どおりのエラーメッセージを出し、もう 1 つは指摘 B1 だけが違いました：「no data found」 の後で SQLERRMC が空だったもので、今は設定されます（[input.md](../using/input/README.md)、「no data found」 の SQLERRMC）。
- 最初の確認（2026-12-19、コードと Pro\*COBOL 12.2 ガイド日本語版に照らして）は、17 の指摘（A1〜A6、B1〜B5、C1〜C6）のうち 5 つを対象にしました：A1、A6、B1、B2 と、C1 のうち別名とヒントの部分は正しく、C1 のうちコロンがない部分は正しくありませんでした。
- 測られたメモリー（COPY の後の 1 語あたり約 1.1 KB）は 4 分の 1 減りました：[performance.md](../execution/performance.md#copy-の多いプログラムのメモリー2026-12-21) を参照。
