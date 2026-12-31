# CONSTANT、REDEFINES、VALUE、EXTERNAL、レベル 78 が拒否されるとき

この文書は英語版 [`docs/using/data-descriptions.md`](../../using/data-descriptions.md) の翻訳です。正式なのは英語版です。

Micro Focus のプログラムが `CONSTANT`、`REDEFINES`、`VALUE`、`EXTERNAL`、またはレベル 78 の定数のために拒否され、古い版の Cobaltite では動いたとき、何を直し、何を設定するか。

関連：[規則とそのページ](../dialects/compatibility/README.md#micro-focus-の-perform略記した条件set-to-true) · [どのマニュアルでも決まらない点](../unspecified-behaviour.md#登録済みの点) · [数が 2 つある VALUE](value.md) · [文書の目次](../README.md#文書の目次)

**これらの書き方は、Micro Focus のマニュアルがどの版でも禁じています。** `run`、`compile`、`java` はプログラムを拒否し、何も実行しません。`check` と `lint` も同じことを報告します。ほかの方言は以前のままです。

プログラムの COPY 句が見つからないとき、これらのメッセージは `check` の警告にとどまります。見つからない COPY 句に、必要なものがあるかもしれないからです。`run` は見つからない COPY 句のところで止まります。

## 影響を受けるプログラム

| プログラムにあるもの | 古い版 | 今の拒否メッセージ | 直し方 |
| --- | --- | --- | --- |
| `CONSTANT` の項目を変える文。その項目への `CALL … RETURNING`、`FILE STATUS`、`CRT STATUS`、画面の `USING` と `TO`、`WORKING-STORAGE SECTION` か `FILE SECTION` の定数を書いた `PROCEDURE DIVISION USING` と `ENTRY … USING` も | 項目が変わった | `K cannot be given a value, as it is described with CONSTANT` | `CONSTANT` を取るか、[写しを変える](#変更される定数)。パラメータは `LINKAGE SECTION` に記述する |
| 基本項目の `TYPEDEF` に `CONSTANT` がある項目、それを含む集団項目（定数と記憶域を共有する別の項目がない場合の `INITIALIZE` によるものを除く）、またはその再定義の変更 | 項目が変わった | `U cannot be given a value, as its type T is described with CONSTANT` | 型から `CONSTANT` を取るか、集団項目のほかの項目を 1 つずつ変える |
| 基本型に `CONSTANT` がある項目と同じ記憶域を共有する別の項目がある集団項目の `INITIALIZE`（`V0 PIC X`、`V1 REDEFINES V0 USAGE T`、`V2 PIC X` など） | 別の項目を通じて定数のバイトが変わった | `V0 cannot be given a value, as V1, which shares its storage and whose type T is described with CONSTANT, would change` | 型から `CONSTANT` を取るか、`V1` の周りの項目（`V2`）を 1 つずつ初期化する |
| `SET ADDRESS OF L TO ADDRESS OF K` で、`K` に `CONSTANT` がある | `L` が定数の記憶域を持った | `the address of K cannot be given to L, as K is described with CONSTANT` | `K` を別の項目に転記し、そのアドレスを取る |
| レベル 01 以外で名前がある場合（レベル 21 以降の `05 CONSTANT` は名前がなく定数ではない。後述）、ほかの節、`VALUE` なし、または `COMP-1`、`COMP-2`、`PIC 1`、ポインタ、`REDEFINES`、`EXTERNAL-FORM`、指標名、`THREAD-LOCAL`、表の中の表と一緒の `CONSTANT` | この語がない項目と同じ | `K cannot have CONSTANT, as it has no VALUE`、またはほかの理由 | メッセージのとおり。多くは `CONSTANT` を取るか `VALUE` を書く |
| `CONSTANT` の項目の `REDEFINES` | 定数の上に置かれた | `B cannot redefine K, which is described with CONSTANT` | 2 つの句の一方を取る。語 `CONSTANT` を取るか、`REDEFINES` を取って定数をもう一方の項目に転記する |
| `REDEFINES` とその対象の間に別の項目がある | 対象の上に置かれた | `C cannot redefine A, as B, which is between the two, has storage of its own` | [対象のすぐ後ろに置く](#別の項目の後ろにある-redefines) |
| `REDEFINES` の項目、またはその中の項目の `VALUE`。条件名（レベル 88）の `VALUE` は除く | 再定義される項目の初期値を上書きした。`LINKAGE SECTION` では、その項目の `INITIALIZE … TO VALUE` だけがそれを使った | `C cannot have VALUE, as B, which it is in, redefines A` | [メッセージのとおり](#再定義の中の-value)。`MOVE` を使うか、同じバイトの項目に `VALUE` を書く |
| 集団項目の `VALUE` と、その中の項目の `VALUE`。条件名（レベル 88）の `VALUE` は除く | 記憶域は集団項目の値を持ち、その上に項目の値が入った | `A cannot have VALUE, as G, which it is in, has one` | [どちらか一方を残す](#集団項目とその中の項目の-value) |
| `EXTERNAL` のレコードの中、または `EXTERNAL` のファイルのレコードの中の `VALUE`。条件名（レベル 88）の `VALUE` は除く | 項目はこの値を持たず、空白で始まった。`INITIALIZE … TO VALUE` だけがそれを使った | `A cannot have VALUE, as E, which it is in, is EXTERNAL` | [`MOVE` で値を入れる](#external-のレコードの中の-value) |
| レベル 77 かレベル 01 より下、`LINKAGE SECTION`、ファイルのレコード、名前のない項目の `EXTERNAL`、または `REDEFINES` や `THREAD-LOCAL` と一緒の `EXTERNAL` | レベル 01 より下、`LINKAGE SECTION`、`REDEFINES` と一緒のときは無視され、ほかのプログラムから項目が見えなかった。レベル 77 と、`THREAD-LOCAL` と一緒のときは働いた。そのほかは `EXTERNAL here` で拒否された | `E cannot be EXTERNAL, as it is of level 77 and not 01`、またはほかの理由 | [レベル 01 で記述する](#レベル-01-より下の-external)、またはメッセージのとおり |
| `78 L VALUE LENGTH OF G` で、集団項目 `G` の後ろにまだ項目がない | 集団項目全体の長さ。定数より後ろの項目も含む | `L has LENGTH OF G, a group which is not complete there` | [レベル 78 を次の項目の後ろに置く](#集団項目の長さ) |
| 後で記述する項目の `LENGTH OF`、`SIZE OF`、`START OF` | その項目の値 | `L has LENGTH OF G, which is described only after it` | レベル 78 をその項目の後ろに置く |
| 記述より前でのレベル 78 の使用。`VALUE`、条件名、ファイル記述、`SELECT`、画面、別のレベル 78 で | その値 | `K is used before it has been described` | 記述項を前に置くか、値を書く。ファイル記述なら、`FILE SECTION` の前の `WORKING-STORAGE SECTION` に置ける。`ENVIRONMENT DIVISION` には値しか書けない |
| `ACCEPT A FROM B` で、B に `CONSTANT` があるもの | 書かれるので B が拒否された | 指摘なし：B は読まれるだけ | — |
| `ENTER "f" OF B USING A` で、B に `CONSTANT` があるもの | B が拒否された | 指摘なし：B はファイルのニーモニック名で、使わない | — |
| `JSON PARSE D INTO G SUPPRESS X OF G` で、X の型に `CONSTANT` があるもの | X と G が拒否された | 指摘なし：X は割り当ての対象外で、G の書き込みは X を数えない | — |
| スレッドの `START ... ON EXCEPTION N` または `INVOKE ... ON EXCEPTION N` で、N に `CONSTANT` があり、`RETURNING` か `GIVING`（`INVOKE`）、または `RETURNING`、`IDENTIFIED`、`STATUS`（`START`）の後にあるもの | 書かれるので N が拒否された | 指摘なし：N は開いている（`any`） | — |

基本型に `CONSTANT` がある項目について、次のものは動きます（集団型の `CONSTANT` は下の表の `UDT075` を参照）：

- そのような項目をレコードに持つファイルの `READ` と、そのファイルの別のレコードへの `MOVE`。このとき項目は変わりえます
- 集団項目の `INITIALIZE`。どの句を付けても、定数は値を保ち、ほかの項目が初期化されます。`MOVE` の受け取り側になれない項目は除かれるからです（HRLHLHPDF90B）。集団項目の別の項目が定数と記憶域を共有するときだけ拒否し、メッセージは上の表のとおりです。集団型の `CONSTANT` は `UDT075` で拒否します
- 集団項目の一部、`MOVE … TO V(1:3)` と、ポインタを通した変更。項目は変わります。
- レベル 21 以降の `05 CONSTANT PIC X VALUE "Q"` は名前のない項目で、`CONSTANT` の規則はレベル番号の後ろの語を名前として扱うため、`CONSTANT` の規則は適用されず、`INITIALIZE G WITH FILLER` は FILLER として初期化します

## CONSTANT という名前の項目

**Micro Focus のレベル 21 以降、`01 CONSTANT` は名前のない項目です**。`CONSTANT` は予約語なので（Visual COBOL 10.0 から 12.0 の表、fac1742952204520）、この語は句になります。その項目を名前で使う文は拒否します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CONSTANT PIC X(4) VALUE "OPEN".
       PROCEDURE DIVISION.
           DISPLAY CONSTANT
           STOP RUN.
```

`CONSTANT is not defined: the word is reserved from level 21 on (fac1742952204520), so 01 CONSTANT is an item without a name: give the item another name, or write $SET REMOVE"CONSTANT" before the program`

- 項目に別の名前を付けます。
- または、プログラムの前に `$SET REMOVE"CONSTANT"` を書きます。この語はまた名前になります。
- レベル 21 より下、たとえば `--dialect MF:VC-2.3` では、プログラムはそのまま動きます。
- `--dialect MF` と古い版の `--rules`（`syntax = "MF:VC-2.3"` の規則ファイル）では、ソースの方言は最新レベルの Micro Focus のままです。この語は予約語で、このメッセージが出ます。古い版の語を使うには `--dialect MF:VC-2.3` と書きます。プログラムはそのまま動きます。

## どのマニュアルでも決まらない書き方

4 つの書き方は既定で拒否し、警告を出して受け入れることもできます。

| プログラムにあるもの | 点 | 直し方 |
| --- | --- | --- |
| `L` に `CONSTANT` がある `SET ADDRESS OF L`、`CALL "CBL_ALLOC_MEM" USING ADDRESS OF L …`、または `SET(ADDRESS OF L)` か `ADDRESS CWA(ADDRESS OF L)` のある `EXEC CICS` | `UDT073` | `L` から `CONSTANT` を取るか、点を設定する |
| `LINKAGE SECTION` のレベル 01 か 77 の `REDEFINES` で、間に別のレコードがある | `UDT074` | 対象のすぐ後ろに置くか、点を設定する |
| `TYPEDEF` が `CONSTANT` のある集団である項目の変更 | `UDT075` | 型から `CONSTANT` を取るか、点を設定する |
| 入れ子のプログラムで、記述項より前に使うレベル 78。外側のプログラムに同じ名前の `GLOBAL` のものがある | `UDT077` | 記述項を前に置くか、どちらかの名前を変える。この点は外側のものを取る。古い版は `PICTURE` と `OCCURS` では外側のもの、`VALUE` では後のものを取った |

古い版の結果を保つには、`--unspecified UDT074=unguaranteed` を付けます。プロジェクトでは `cobaltite.toml` に書き、`cobaltite run --project . NAME.cbl` で読み込みます。

```toml
[unspecified]
rules = { UDT074 = "unguaranteed" }
```

## 変更される定数

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONST1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE CONSTANT PIC 9(3) VALUE 19.
       01 NEW-RATE PIC 9(3).
       PROCEDURE DIVISION.
           ADD 1 TO RATE
           DISPLAY RATE
           STOP RUN.
```

メッセージは `RATE cannot be given a value, as it is described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move RATE to another item and change that` です。

- `RATE` が変わるべきなら、語 `CONSTANT` を取ります。プログラムは 020 を表示します。
- 変わってはならないなら、写しを変えます：`MOVE RATE TO NEW-RATE` と `ADD 1 TO NEW-RATE`。

## 集団項目の長さ

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONST2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER.
           05 CUST-NO PIC 9(6).
           05 CUST-NAME PIC X(20).
       78 CUST-LEN VALUE LENGTH OF CUSTOMER.
       01 TOTALS PIC 9(4).
       PROCEDURE DIVISION.
           DISPLAY CUST-LEN
           STOP RUN.
```

メッセージは `CUST-LEN has LENGTH OF CUSTOMER, a group which is not complete there (HRLHLHPDF40R): put the level 78 behind the next item of the same or a lower level number, or describe such an item between the two` です。

- レベル 78 の行を `TOTALS` の後ろに置きます。プログラムは 26 を表示します。
- 後ろに項目がなければ、集団項目の後ろに 1 つ記述します。たとえば `01 FILLER PIC X.` です。

## 別の項目の後ろにある REDEFINES

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONST3.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC X(4) VALUE "0042".
       01 COUNTER PIC 9(4).
       01 AMOUNT-N REDEFINES AMOUNT PIC 9(4).
       PROCEDURE DIVISION.
           DISPLAY AMOUNT-N
           STOP RUN.
```

メッセージは `AMOUNT-N cannot redefine AMOUNT, as COUNTER, which is between the two, has storage of its own (HRLHLHPDF40K): put AMOUNT-N right behind AMOUNT` です。

- `AMOUNT-N` の行を `AMOUNT` の行のすぐ後ろに置きます。プログラムは 0042 を表示します。

## 再定義の中の VALUE

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUE1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-DATE PIC X(8).
       01 ORDER-PARTS REDEFINES ORDER-DATE.
           05 ORDER-YEAR PIC 9(4) VALUE 2026.
           05 ORDER-MONTH PIC 99 VALUE 12.
           05 ORDER-DAY PIC 99 VALUE 31.
       PROCEDURE DIVISION.
           DISPLAY ORDER-DATE
           STOP RUN.
```

メッセージは `ORDER-YEAR cannot have VALUE, as ORDER-PARTS, which it is in, redefines ORDER-DATE (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out, and give the value with a statement, such as MOVE` です。ほかの 2 つの項目にも同じ形のメッセージが出ます。

- 3 つの `VALUE` 句を取り、プログラムの初めに `MOVE 2026 TO ORDER-YEAR` などを書きます。プログラムは 20261231 を表示します。
- 何度も呼ばれるプログラムでは、`VALUE` は一度だけ働きました。`MOVE` も一度だけにします。`01 STARTED PIC X VALUE "N".` を記述し、`IF STARTED = "N"` の中に入れて、その後に `MOVE "Y" TO STARTED` と書きます。
- この例のようにすべての項目が符号のない `DISPLAY` なら、再定義される項目に `VALUE` を 1 つ書いても同じです。3 つの句を取り、`01 ORDER-DATE PIC X(8) VALUE "20261231".` と書きます。プログラムは 20261231 を表示します。
- 両方の値が同じなら、再定義の `VALUE` を取ります。結果は変わりません。
- 再定義される項目にすでに別の `VALUE` があるとき、古い版は再定義の値で始まりました。前の値で始まるはずのプログラムなら、再定義の `VALUE` を取ります。そうでなければ、その値を `MOVE` で入れます。
- `PIC X(4)` を再定義する `PIC 9(8) COMP` のように項目の種類が違うときは、`VALUE` をもう一方の項目に移さないでください。別のバイトになります。ポインタには `SET … TO NULL` と書きます。
- `VALUE` を取ると、その項目の `INITIALIZE … ALL TO VALUE` は項目を変えなくなります。そこには `MOVE` を書きます。

## 集団項目とその中の項目の VALUE

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUE2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTALS VALUE SPACES.
           05 TITLE-LINE PIC X(5).
           05 AMOUNT PIC 9(3) VALUE ZERO.
       PROCEDURE DIVISION.
           DISPLAY TOTALS
           STOP RUN.
```

メッセージは `AMOUNT cannot have VALUE, as TOTALS, which it is in, has one (HRLHLHPDF40R): leave VALUE out, or leave it out of TOTALS and give the other items in TOTALS a VALUE of their own` です。

- 古い版の結果を保つには、集団項目の `VALUE` を取り、各項目に値を書きます：`05 TITLE-LINE PIC X(5) VALUE SPACES.` プログラムは空白 5 つと 000 を表示します。集団項目の中のすべての項目を確認してください。`VALUE` のない項目は、集団項目のバイトを持っていました。
- 集団項目の値が正しいときは、項目の `VALUE` を取ります。

## EXTERNAL のレコードの中の VALUE

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUE3.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 COUNTERS EXTERNAL.
           05 RUN-NO PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           DISPLAY RUN-NO
           STOP RUN.
```

メッセージは `RUN-NO cannot have VALUE, as COUNTERS, which it is in, is EXTERNAL (HRLHLHPDF409): leave VALUE out, and give the value with a statement, such as MOVE` です。

- `VALUE` を取り、最初に動くプログラムの初めに `MOVE 1 TO RUN-NO` と書きます。プログラムは 0001 を表示します。古い版は空白 4 つを表示しました。
- `INITIALIZE COUNTERS ALL TO VALUE` は、項目に `VALUE` の値を入れていました。`VALUE` を取ると項目を変えなくなるので、そこには `MOVE 1 TO RUN-NO` と書きます。
- このレコードを持つほかのプログラムには書かないでください。項目が元の値に戻ってしまいます。

## レベル 01 より下の EXTERNAL

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTERN1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHARED-ITEMS.
           05 STATE-CODE EXTERNAL PIC X(4).
       PROCEDURE DIVISION.
           MOVE "OPEN" TO STATE-CODE
           DISPLAY STATE-CODE
           STOP RUN.
```

メッセージは `STATE-CODE cannot be EXTERNAL, as it is of level 05 and not 01 (HRLHLHPDF402): describe it at level 01, or leave EXTERNAL out` です。

- ほかのプログラムからも項目が見える必要があるなら、集団項目の外に `01 STATE-CODE EXTERNAL PIC X(4).` と記述します。すると集団項目の一部ではなくなります。古い版ではプログラムごとに別の項目だったので、プログラムどうしの値が初めて互いに見えるようになります。
- 古い版で正しく動いていたなら、自分だけの項目で動いていたということです。`EXTERNAL` を取ります。
- レベル 77 の項目はレベル 01 にします。同じ項目のままです。
