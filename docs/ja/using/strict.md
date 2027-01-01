# 厳格モードが後の版の構文を報告するとき（Micro Focus）

設定した版にはその形がなく、後の版で加わったものだと `--strict` が報告したときに、何を書き、何を設定するか。

関連：[版ごとの構文と根拠](../dialects/compatibility-notes/diagrams.md#レベル-11-と-12-の本) · [版による違い](../dialects/dialect-versions.md) · [すべての文書](../README.md)

**`--strict`、または `cobaltite.toml` の `strict = true` で調べ、設定した版がプログラムの使う形より古いときに影響があります。**

| 厳格モードの設定 | `check` と `lint` | `run`、`compile`、`java` |
| --- | --- | --- |
| コマンドラインの `--strict` | その形を問題として数える | メッセージを出して止まる。何も実行も変換もしない |
| `cobaltite.toml` の `strict = true` と `--project` | その形を問題として数える | メッセージを警告として出し、プログラムを実行または変換する |
| どちらもない | 報告しない | 報告しない |

- **プロジェクトの `strict = true` は `run`、`compile`、`java` を止めません。** プログラムを止めたいときは、先に `cobaltite check --project .` を実行してください。`--strict` は `--project` と一緒には使えません。
- `--dialect MF` のように版を付けないときは、このページのことは何も報告しません。
- `run`、`compile`、`java` は別の理由で版を拒否することがあります：[記憶域の規則がわからない版](#記憶域の規則がわからない版)。

## どの形がどの版からあるか

| 形 | いつから | それより前の書き方 |
| --- | --- | --- |
| レベル 78 の値の括弧、`EXCLUSIVE OR`、`NOT`、`SIZE OF`、数字の `LENGTH OF` | 5.0（レベル 20） | [段階ごとの定数と `LENGTH OF`](#レベル-78-の定数) |
| `ENCODING` または `VALIDATING` のある `XML PARSE` | Visual COBOL R4（レベル 16） | その句のない `XML PARSE` |
| `RETURNING NATIONAL` のある `XML PARSE` | レベル 14 | その句のない `XML PARSE` |
| `ASSEMBLY-ATTRIBUTES` | Net Express 5.0、Server Express 5.0 | 代わりはありません。マネージド COBOL の構文です |
| 添字としての算術式。例は `E(J * 2)` | Server Express 4.0 SP1 | `COMPUTE` で項目に入れ、その項目を添字にする。`E(J + 1)` はどの版でも受け付けます |
| 算術式の `B-AND`、`B-OR`、`B-XOR`、`B-EXOR`、`B-NOT` | Server Express 4.0 SP2、Net Express 5.0 | ライブラリ ルーチン `CBL_AND`、`CBL_OR`、`CBL_XOR`、`CBL_NOT` の `CALL`（[その動作](library-routines.md)） |
| `CALL` や `INVOKE` の引数としての算術式 | Net Express 4.0（レベル 12） | `COMPUTE` で項目に入れ、その項目を引数にする |
| `AS NESTED` または `AS` とプロトタイプのある `CALL` | Net Express 4.0（レベル 12） | 名前だけの `CALL` |
| `INVOKE` の `OMITTED` | Net Express 4.0（レベル 12） | 引数を書く |
| 表の `VALUE … FROM` | Net Express 4.0（レベル 12） | 要素への `MOVE` |
| `INHERITS` の後の複数のクラス | Net Express 4.0（レベル 12） | 一つのクラス |

## レベル 78 の定数

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIZES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-NO PIC X(4).
       78 MAX-LEN VALUE (2 + 3) * 4.
       78 CODE-LEN VALUE SIZE OF CODE-NO.
       PROCEDURE DIVISION.
           DISPLAY MAX-LEN " " CODE-LEN
           STOP RUN.
```

```sh
cobaltite check --strict --dialect MF:VC-2.3 SIZES.cbl
```

```
… (: … (MFLEVEL 18) does not have this …, which came with 20.
… SIZE: … (MFLEVEL 18) does not have this …, which came with 20.
```

- **お使いのコンパイラがこのプログラムを受け付けるなら、** 設定した版が古すぎます。お使いの版を `cobaltite.toml` かコマンドラインで設定してください：

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-5.0"
strict = true
rules = ["MF"]
```

```sh
cobaltite check --project . SIZES.cbl
cobaltite run --project . SIZES.cbl
cobaltite check --strict --dialect MF:VC-5.0 --rules MF SIZES.cbl
cobaltite run --strict --dialect MF:VC-5.0 --rules MF SIZES.cbl
```

  5.0 では `run`、`compile`、`java` に `rules` か `--rules` が必要です。[下](#記憶域の規則がわからない版)を見てください。

- **版が正しいなら、** そのコンパイラにはこの形がありません。括弧の中をそれぞれ別の定数にし、`SIZE OF` は `LENGTH OF` と書いてください。二つの行の代わりに次の行を書けば、どの版でも同じ値になります：

```cobol
       78 PART-LEN VALUE 2 + 3.
       78 MAX-LEN VALUE PART-LEN * 4.
       78 CODE-LEN VALUE LENGTH OF CODE-NO.
```

- **括弧を取るだけにしないでください。** 演算子は左から右へ計算されるので、`4 * 2 + 3` は `4 * (2 + 3)` と同じではありません。
- **何も報告させないときは、** `--strict` を外すか `strict = false` と書きます。その版のコンパイラがプログラムを拒否するかもしれないことは、もう知らされません。ただし Micro Focus 9.0 では、そこで新たに予約される八つの語の一つを名前として使うと警告が出ます（下記）。

## 記憶域の規則がわからない版

**2.1 より前と 3.0 から 7.0 では、厳格モードかどうかにかかわらず、`run`、`compile`、`java` はデータの格納方法も尋ねます。`[source]` に `rules = ["MF"]` と書くか、`--rules MF` を付けてください。** ないときは次のメッセージを出して止まり、`check` は同じメッセージを警告として出します：

```
The storage rules of … are not known: give them with …
```

- 2.1 から 2.3 Update 2 と 8.0 から 12.0 では記憶域のページを読んであるので必要ありません。版を付けないときも必要ありません。そこでは `rules = ["MF"]` と `--rules MF` は何も変えないので、残しておいてかまいません。
- **この選択の意味：** データは `MF` の規則、つまり 11.0 の規則で置かれます。用途ごとのバイト数、符号、境界調整です。お使いの版が同じかどうかは誰も確かめていません。違う場合、ファイルのレコード、集団項目、ほかのプログラムに渡すデータのバイトが、お使いのコンパイラと異なることがあります。
- お使いの版の格納方法が違うとわかっているときは、`MF` の代わりに自分の[規則ファイル](../execution/semantic-rules.md)を指定してください。
- `rules` と `--rules` は、厳格モードが報告する内容を変えません。

## Micro Focus 9.0 が予約する名前

**Micro Focus 9.0 では、`--strict` なしで、9.0 が新たに予約する八つの語の一つを名前として使うと警告が出て、プログラムはそのまま実行されます。** 八つの語は `ALLOCATE`、`FREE`、`JSON`、`END-JSON`、`JSON-CODE`、`JSON-STATUS`、`DECLARE`、`POINTER-32` です（HRLHLHARES01U005；ppu1743704978514）。`run`、`compile`、`java`、`check`、`lint` が名前の位置に警告を出し、何も止めません。
```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       01 JSON PIC X(4) VALUE "ABCD".
       PROCEDURE DIVISION.
           MOVE JSON TO X
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF NAMES.cbl
```

```
JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and is used as a name. Give it another name, or put $SET REMOVE"JSON" or $SET MFLEVEL"18" at the start of the source (ppu1743704978514).
```

- **名前を使い続けるには、** ソースの先頭に `$SET REMOVE"JSON"` か `$SET MFLEVEL"18"` を書くか、項目に別の名前を付けます。`MFLEVEL"18"` はプログラム全体の予約語のレベルを設定します。そうすると `check` も `lint` も何も言わず、`--strict` も通ります。
```cobol
      $SET REMOVE"JSON"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       01 JSON PIC X(4) VALUE "ABCD".
       PROCEDURE DIVISION.
           MOVE JSON TO X
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF NAMES.cbl
```

  `ABCD` を出力します。

- **`FREE` と `ALLOCATE`** も同じように警告されますが、警告が示すのは `REMOVE` だけです。`$SET MFLEVEL"18"` は、9.0 の文法が `MOVE FREE TO X` を文 `MOVE` と `FREE TO X` として読むのを止めません。
```
FREE is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and is used as a name. Give it another name, or put $SET REMOVE"FREE" at the start of the source (ppu1743704978514).
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ALLOC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ALLOCATE PIC X(4) VALUE "WXYZ".
       01 X PIC X(4) VALUE "WXYZ".
       PROCEDURE DIVISION.
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF ALLOC.cbl
```

```
ALLOCATE is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and is used as a name. Give it another name, or put $SET REMOVE"ALLOCATE" at the start of the source (ppu1743704978514).
```

  `$SET REMOVE"ALLOCATE"` または `$SET REMOVE"FREE"` で警告は消えます。`$SET MFLEVEL"18"` でも消えますが、`MOVE FREE TO X` や `MOVE ALLOCATE TO X` が二つの文として読まれるのは止まりません（`TO is not defined` または `not understood: TO X`、そして `not supported: MOVE`）。

- **プログラムがどこにも宣言していない語** が `JSON`、`END-JSON`、`DECLARE`、`POINTER-32` の一つなら、未定義として報告され、理由にその予約語が示されます。
```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNDEF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY JSON
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF UNDEF.cbl
```

```
JSON is not defined: JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22). Give it another name, or declare it and put $SET REMOVE"JSON" or $SET MFLEVEL"18" at the start of the source (ppu1743704978514).
```

- **その名前を使うには、** 項目を宣言し、ソースの先頭に `$SET REMOVE"JSON"` か `$SET MFLEVEL"18"` を書きます。指令だけでは `JSON is not defined` のままです。
```cobol
      $SET REMOVE"JSON"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DECL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 JSON PIC X(4) VALUE "ABCD".
       PROCEDURE DIVISION.
           DISPLAY JSON
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF DECL.cbl
```

  `ABCD` を出力します。`$SET MFLEVEL"18"` でも同じです。

- **`MOVE FREE TO X`** は 9.0 で `MOVE` と `FREE TO X` として読まれます。未定義の名前は `TO` で、メッセージは `FREE` とその前の動詞を示します。ソースの先頭に `$SET REMOVE"FREE"` を書き、`FREE` を宣言してください。
```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FRX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       PROCEDURE DIVISION.
           MOVE FREE TO X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF FRX.cbl
```

```
TO is not defined: FREE is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and starts a FREE statement, so MOVE has no operand. To use FREE as a name, give it another name, or declare FREE and put $SET REMOVE"FREE" at the start of the source (ppu1743704978514).
```

```cobol
      $SET REMOVE"FREE"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FREE PIC X(4) VALUE "ABCD".
       01 X PIC X(4).
       PROCEDURE DIVISION.
           MOVE FREE TO X
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF FR.cbl
```

  `ABCD` を出力します。`$SET MFLEVEL"18"` と `01 FREE` では、`run` は `TO is not defined` と `not supported: MOVE` のままです。

- **`--strict` では、** 代わりに古いメッセージが出て、何も実行されません：`JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22).` `--strict` は、この八つの語だけでなく、これらの位置にある予約語もすべて報告します：`DECLARE` の局所名、`FUNCTION-ID`、`RD` や報告グループ、クラス、インターフェース、メソッド、プロパティ、デリゲート、列挙、イテレーター、値型、属性の名前、プロトタイプの名前（たとえば `DECLARE ACCESS AS BINARY-LONG.`、`CLASS-ID. ACCESS.`、`RD ACCESS.`、`ITERATOR-ID. ACCESS.`）。以前は黙っていました。
- **9.0 のそのほか：** `ASSIGN TO` に宣言していない語を書くと、9.0 のページに従って拒否されます（[プログラムが宣言していない語](input/README.md#プログラムが宣言していない語)）。ポインタの `p::a` は 9.0 の What's New に従って拒否されます（[pointer dereferencing](../dialects/compatibility-notes/diagrams.md)）。
