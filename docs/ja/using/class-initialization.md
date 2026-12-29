# クラスの `PROCEDURE DIVISION`（Micro Focus）

クラス自身の `PROCEDURE DIVISION` に文があるとき、古い版の Cobaltite では実行できなかったものが実行される、または結果が変わる理由です。

関連：[クラスの初期化とその根拠](../dialects/compatibility/oo-micro-focus.md#クラスの初期化) · [`WITH DATA`](with-data.md) · [すべての文書](../README.md)

**これらの文はクラスを初期化し、クラスメソッドと同じようにクラスオブジェクトのデータを使います**（"OO Programming with Object COBOL" 11.4.2）。`CLASS-OBJECT` またはクラス本体の `OBJECT-STORAGE SECTION` にある自分のデータと、`WITH DATA` で継承したデータです。そこでの `SELF` はクラスオブジェクトです。

`CLASS-OBJECT` 段落のあるクラスと、クラス本体にクラスデータまたはクラスメソッドのあるクラスに当てはまります。

| プログラムの中 | 古い版 | 現在 |
| --- | --- | --- |
| 文がクラスオブジェクトのデータを使う（自分のもの、継承したもの） | `run`、`compile`、`java` が拒否：`CLASS-LIMIT is not defined`。`check` も同じ報告 | 実行される |
| 文に `SELF` がある（`INVOKE SELF "reset"` など） | 拒否：`SELF is only in an instance method, the object it was invoked on` | クラスオブジェクト |
| クラス（`WORKING-STORAGE` など）とクラスオブジェクトに同じ名前の項目がある | 文はクラスの項目を使う | 同じ。これらの文はクラス自身のもので、名前はまず文のあるソース要素の項目を指す（"Scope of Names"、HRLHLHCLANU007）。クラスメソッドはクラスオブジェクトの項目を使う |
| `REPORT`、`SCREEN`、`COMMUNICATION SECTION` のあるクラスで、文が `SELF` またはクラスオブジェクトのデータを使う | 拒否：`MADE is not defined` | まだ対応しておらず拒否：`not supported: MADE of the class object in the PROCEDURE DIVISION of a class with a REPORT SECTION, not yet` |
| `CLASS-OBJECT` 段落のないクラス（`OOCTRL(-N)`）の `LOCAL-STORAGE` の項目をメソッドが使う | 使えた | 未定義として拒否：使えるのはこれらの文だけで、"not from any methods"（17.4 "Class-body" の形式 2、HRLHLHOOXT04） |
| `CLASS-OBJECT` のあるクラス（`OOCTRL(+N)`）で同じことをする | 実行される | 同じ。どのメソッドも使え、値は保たれる（形式 1） |
| `SELF` もクラスオブジェクトのデータも使わない | 実行される | 同じ。クラスのファイル、`SORT`、`LINAGE-COUNTER` も使える |

**対処：** 同じ名前が両方にあり、文でクラスオブジェクトの項目を指したいなら、どちらかの名前を変えます。`REPORT`、`SCREEN`、`COMMUNICATION SECTION` のあるクラスでは、クラスオブジェクトのデータをクラスメソッドで設定します。`CLASS-OBJECT` のないクラスの `LOCAL-STORAGE` をメソッドが使うなら、その項目をクラスの `WORKING-STORAGE` に移します。

**`analyze` のグラフと `run` のカバレッジでは**、`SELF` またはクラスオブジェクトのデータを使う文と、`CLASS-OBJECT` 段落がなく `LOCAL-STORAGE SECTION` のあるクラスの文は `ACCOUNT/CLASS-OBJECT/INITIALIZATION` にあります。古い版では `ACCOUNT` にあり、ほかのクラスの文は今もそこにあります。

## 例

プログラムは `5` を表示します。古い版はこのクラスを拒否しました：`CLASS-LIMIT is not defined`。

```cobol
PROGRAM-ID. Shop.
ENVIRONMENT DIVISION.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account".
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9.
PROCEDURE DIVISION.
    INVOKE Account "limit" RETURNING N
    DISPLAY N
    STOP RUN.
END PROGRAM Shop.
```

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
WORKING-STORAGE SECTION.
01 Start-Value PIC 9 VALUE 5.
PROCEDURE DIVISION.
    MOVE Start-Value TO Class-Limit
    EXIT PROGRAM.
CLASS-OBJECT.
OBJECT-STORAGE SECTION.
01 Class-Limit PIC 9 VALUE 0.
METHOD-ID. "limit".
LINKAGE SECTION.
01 L PIC 9.
PROCEDURE DIVISION RETURNING L.
    MOVE Class-Limit TO L
    EXIT METHOD.
END METHOD "limit".
END CLASS-OBJECT.
OBJECT.
END OBJECT.
END CLASS Account.
```
