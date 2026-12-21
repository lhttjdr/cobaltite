# プリコンパイラ、コンパイラ、方言とデータベース

方言は COBOL コンパイラに属し、データベースはプリコンパイラに属します。各プリコンパイラは 1 つのデータベースのためのもので、Micro Focus の OpenESQL だけが例外です。コンパイラとプリコンパイラは自由に組み合わせられます。Cobaltite はこの三つを別々に設定します：`--dialect`、`--sql`、`[database]`。

![プリコンパイラ、コンパイラ、方言とデータベース](../precompilers.svg)

## EXEC SQL を含むプログラムのビルド

`EXEC SQL` を含むプログラムは、データに届くまでに 3 つの段階を通ります：

1. プリコンパイラが各 `EXEC SQL` を、そのデータベースのライブラリの呼び出しに置き換えます。
2. COBOL コンパイラが、プリコンパイラの書いたものをコンパイルします。方言はこのコンパイラのものです。
3. 実行時に、クライアントライブラリとリンクされたプログラムがデータベースに接続します。

## プリコンパイラとデータベース：OpenESQL を除き一対一

プリコンパイラは 1 つのデータベースが提供するか、そのために作られたものなので、プリコンパイラを選べばデータベースが決まります。

| プリコンパイラ | データベース |
| --- | --- |
| Pro\*COBOL | Oracle Database |
| Db2 のプリコンパイラ | Db2 |
| HiRDB のプリコンパイラ | HiRDB（日立） |
| ESQL/COBOL | Informix |
| OCESQL（GnuCOBOL と共に使用） | PostgreSQL |
| Micro Focus の OpenESQL | 任意。ODBC、JDBC または ADO.NET 経由で、接続が決めます |

- [input.md](input.md#cobol-でよく使うデータベース) の表にも同じ対応と、各データベースの手続き型言語があります。
- OpenESQL がどのデータベースを使うかをどう決めるかは、調査中です（`docs/todo.md`、「Subsystems and databases still to come」）。

## コンパイラとプリコンパイラ：多対多

プリコンパイラが書くのはたいていのコンパイラが受け付ける COBOL なので、Micro Focus のプログラムが Pro\*COBOL を、IBM のプログラムが Db2 を使うこともあります。したがって方言はデータベースを決めません。

- プリコンパイラのオプションは、書き出す COBOL をコンパイラに合わせます。Pro\*COBOL のもの（Programmer's Guide 26、「プリコンパイラのオプション」）：
  - `COMP5`：バイナリ項目を COMP-5 にするか COMP にするか。マニュアルは各プラットフォームのマニュアルに委ねています。
  - `FORMAT=ANSI | TERMINAL | VARIABLE`：ソース行の書式。
  - `NESTED`：コンパイラが入れ子プログラムを受け付けるかどうか。
- コンパイラ自身がプリコンパイラを動かすこともあります。Micro Focus にはそのための指令が 3 つあります：
  - `SQL`：OpenESQL。Cobaltite は `sql = "openesql"` として扱います（[compatibility.md](compatibility.md#プリコンパイラ)）。
  - `DB2`：`EXEC SQL` を Db2 の呼び出しにします（HRCDRHCDIR7Z）。Cobaltite は拒否します。
  - `COBSQL`：コンパイル中に Pro\*COBOL などの外部プリコンパイラを動かします。まだ調査が必要です。
- つまり、方言によってデータベースに縛られているように見えるプログラムは、実際にはコンパイラの指令かオプションによって縛られており、それがプリコンパイラを指定しています。

## Cobaltite では

Cobaltite は段階 1 の COBOL を書き出しません。インタープリターが `EXEC SQL` を直接実行します。各段階にはそれぞれの設定があります：

| 段階 | 設定 | 決めること |
| --- | --- | --- |
| コンパイラ | `--dialect` | COBOL そのものの構文と規則 |
| プリコンパイラ | `--sql oracle \| openesql`、または Micro Focus の指令 `SQL` | 許される `EXEC SQL` の形、SQLCA、プリコンパイラのオプション（[input.md](input.md#procobol-のデータベース)） |
| データベース | `[database] kind`、`connect` | 本物のデータベースを使うときだけ。現在は Oracle のみ（[input.md](input.md#procobol-のデータベース)） |

- Pro\*COBOL、Db2、HiRDB では、プリコンパイラがすでにデータベースを決めています。`kind` はバージョンを与えるだけです。
- OpenESQL では、プリコンパイラがデータベースを決めないので、別に指定する必要があります。
- 書き出す COBOL をコンパイラに合わせるだけのオプションは、ここではたいてい意味を持ちません。Pro\*COBOL の `COMP5` と `FORMAT` は今のところ拒否します。受け付けるべきかは未定です（`docs/todo.md`、Pro\*COBOL の節）。
- `--sql` がなければ、文はその形で判別されます（[input.md](input.md)）。たとえば Db2 の rowset です。

## 未解決

以下は [todo.md](../todo.md) にあります：

- OpenESQL がデータベースをどう選ぶか、`[database] kind` がそれにどう対応するか。
- Micro Focus の `COBSQL` と Pro\*COBOL。
- Pro\*COBOL のオプション `COMP5` と `FORMAT`。
- 本物の Db2 と ODBC 経由のデータベース、SQL PL と T-SQL のインタープリター。
