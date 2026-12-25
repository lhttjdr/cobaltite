# Syntax diagrams: Hitachi COBOL2002

348 of 348 diagrams of the newest version are transcribed, in 348 specifications (`crates/cobaltite-parser/tests/diagrams/hitachi/`). Versions: 04-70.

The column "Strict mode": ✔ checked by the test; `known:` the number of sentences which the grammar does otherwise on purpose, each with its reason in the spec; `before:` what the levels before the first version of the diagram do with its syntax; ✘ not transcribed; – no syntax to check. The versions are those of each specification file.

Parts:

- `c1`: Chapter 1. 日本語機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (11/11)
- `c10`: Chapter 10. コマンド行のアクセス, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (9/9)
- `c11`: Chapter 11. 通信節による画面機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (5/5)
- `c12`: Chapter 12. 画面節（SCREEN SECTION）による画面機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (40/40)
- `c13`: Chapter 13. 画面節（WINDOW SECTION）による画面機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (55/55)
- `c14`: Chapter 14. 書式印刷機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (2/2)
- `c15`: Chapter 15. アドレス操作機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (5/5)
- `c16`: Chapter 16. C 言語インタフェース機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (5/5)
- `c17`: Chapter 17. CSV ファイル入出力機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (7/7)
- `c18`: Chapter 18. OLE2 オートメーションインタフェース機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (19/19)
- `c19`: Chapter 19. データベース操作シミュレーション機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (28/28)
- `c2`: Chapter 2. テキストファイル機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (2/2)
- `c20`: Chapter 20. HiRDB による索引ファイル入出力機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (4/4)
- `c22`: Chapter 22. 動的長基本項目機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (3/3)
- `c24`: Chapter 24. コンパイラオプションによる仕様の相違, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (3/3)
- `c25`: Chapter 25. その他の拡張仕様, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (51/51)
- `c3`: Chapter 3. ファイル共用機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (9/9)
- `c4`: Chapter 4. 索引ファイル機能の拡張, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (8/8)
- `c5`: Chapter 5. ブール形式データを扱う機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (9/9)
- `c6`: Chapter 6. 浮動小数点形式データを扱う機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (3/3)
- `c7`: Chapter 7. 報告書作成機能の拡張, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (16/16)
- `c8`: Chapter 8. データコミュニケーション機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (8/8)
- `c9`: Chapter 9. データベースアクセス機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) (46/46)

## `c1`

Chapter 1. 日本語機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

11 of 11 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 1.2.2 文字列（日本語機能） (1.2.2 statement 字列（日本語機能）) `lr33a` | 33 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr33a.ebnf) 04-70 | ✔ |
| 1.2.2 文字列（日本語機能） (1.2.2 statement 字列（日本語機能）) `lr33b` | 33 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr33b.ebnf) 04-70 | ✔ |
| 1.2.5 標準けた寄せ規則（日本語機能） `lr36a` | 36 | – | – not syntax |
| 1.3.3 注記行（日本語機能） `lr37a` | 37 | – | – not syntax |
| 1.5.2 入出力管理段落の APPLY FORMS-OVERLAY 句（日本語機能） (1.5.2 I-O-CONTROL paragraph の APPLY FORMS-OVERLAY clause （日本語機能）) `lr39a` | 39 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr39a.ebnf) 04-70 | ✔ |
| 1.6.1 CHARACTER TYPE 句（日本語機能） (1.6.1 CHARACTER TYPE clause （日本語機能）) `lr40a` | 40 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr40a.ebnf) 04-70 | ✔ |
| 1.6.2 GROUP-USAGE 句（日本語機能） (1.6.2 GROUP-USAGE clause （日本語機能）) `lr40b` | 40 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr40b.ebnf) 04-70 | ✔ |
| 1.6.3 JUSTIFIED 句（日本語機能） (1.6.3 JUSTIFIED clause （日本語機能）) `lr42a` | 42 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr42a.ebnf) 04-70 | ✔ |
| 1.6.4 PICTURE 句（日本語機能） (1.6.4 PICTURE clause （日本語機能）) `lr43a` | 43 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr43a.ebnf) 04-70 | ✔ |
| 1.6.5 USAGE 句（日本語機能） (1.6.5 USAGE clause （日本語機能）) `lr44a` | 44 | – | – not syntax |
| 1.6.5 USAGE 句（日本語機能） (1.6.5 USAGE clause （日本語機能）) `lr44b` | 44 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr44b.ebnf) 04-70 | ✔ |
| 1.6.6 VALUE 句（日本語機能）, 書き方 1 データ項目の初期値を指定する場合 (1.6.6 VALUE clause （日本語機能）, format 1 データ項目の初期値を phrase する場合) `lr45a` | 45 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr45a.ebnf) 04-70 | ✔ |
| 1.6.6 VALUE 句（日本語機能）, 書き方 2 条件名で表す値を指定する場合 (1.6.6 VALUE clause （日本語機能）, format 2 condition 名で表す値を phrase する場合) `lr45b` | 45 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr45b.ebnf) 04-70 | ✔ |
| 1.7.2 INITIALIZE 文（日本語機能） (1.7.2 INITIALIZE statement （日本語機能）) `lr48a` | 48 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr48a.ebnf) 04-70 | ✔ |
| 1.7.3 INSPECT 文（日本語機能） (1.7.3 INSPECT statement （日本語機能）) `std48` | 48 | – | – image not to be had |
| 1.7.4 MOVE 文（日本語機能） (1.7.4 MOVE statement （日本語機能）) `std49` | 49 | – | – image not to be had |
| 1.7.5 SEARCH 文（日本語機能） (1.7.5 SEARCH statement （日本語機能）) `std50` | 50 | – | – image not to be had |
| 1.7.6 STRING 文（日本語機能） (1.7.6 STRING statement （日本語機能）) `std50a` | 50 | – | – image not to be had |
| 1.7.7 UNSTRING 文（日本語機能） (1.7.7 UNSTRING statement （日本語機能）) `std51` | 51 | – | – image not to be had |

## `c10`

Chapter 10. コマンド行のアクセス, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

9 of 9 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 10.1.1 環境部（SPECIAL-NAMES）（コマンド行，環境変数へのアクセス） (10.1.1 environment division （SPECIAL-NAMES）（コマンド行，環境変数へのアクセス）) `lr190a` | 190 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr190a.ebnf) 04-70 | ✔ |
| 10.1.2 手続き部（コマンド行，環境変数へのアクセス）, 書き方 1 コマンド行に現れた引数の個数を読み込む (10.1.2 procedure division （コマンド行，環境変数へのアクセス）, format 1 コマンド行に現れた引数の個数を読み込む) `lr190b` | 190 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr190b.ebnf) 04-70 | ✔ |
| 10.1.2 手続き部（コマンド行，環境変数へのアクセス）, 書き方 2 コマンド行から引数を次々に読み込む (10.1.2 procedure division （コマンド行，環境変数へのアクセス）, format 2 コマンド行から引数を次々に読み込む) `lr190c` | 190 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr190c.ebnf) 04-70 | ✔ |
| 10.1.2 手続き部（コマンド行，環境変数へのアクセス）, 書き方 3 コマンド行から引数を位置で読み込む (10.1.2 procedure division （コマンド行，環境変数へのアクセス）, format 3 コマンド行から引数を位置で読み込む) `lr190d` | 190 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr190d.ebnf) 04-70 | ✔ |
| 10.1.2 手続き部（コマンド行，環境変数へのアクセス）, 書き方 4 環境変数から値を読み込む, on p. 190 (10.1.2 procedure division （コマンド行，環境変数へのアクセス）, format 4 環境変数から値を読み込む, on p. 190) `lr191a` | 191 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr191a.ebnf) 04-70 | ✔ |
| 10.1.2 手続き部（コマンド行，環境変数へのアクセス）, 書き方 5 環境変数へ値を書き出す (10.1.2 procedure division （コマンド行，環境変数へのアクセス）, format 5 環境変数へ値を書き出す) `lr191b` | 191 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr191b.ebnf) 04-70 | ✔ |
| 10.2.1 環境部（SPECIAL-NAMES）（コマンド行へのアクセス（一括取得）） (10.2.1 environment division （SPECIAL-NAMES）（コマンド行へのアクセス（一括取得））) `lr193a` | 193 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr193a.ebnf) 04-70 | ✔ |
| 10.2.2 手続き部（コマンド行へのアクセス（一括取得））, (1) ACCEPT COMMAND-LINE (10.2.2 procedure division （コマンド行へのアクセス（一括取得））, (1) ACCEPT COMMAND-LINE) `lr193b` | 193 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr193b.ebnf) 04-70 | ✔ |
| 10.2.2 手続き部（コマンド行へのアクセス（一括取得））, (2) DISPLAY COMMAND-LINE (10.2.2 procedure division （コマンド行へのアクセス（一括取得））, (2) DISPLAY COMMAND-LINE) `lr194a` | 194 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr194a.ebnf) 04-70 | ✔ |

## `c11`

Chapter 11. 通信節による画面機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

5 of 5 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 11.1.1 通信記述項（CD）（通信節による画面機能） (11.1.1 communication description entry （CD）（通信 section による画面機能）) `lr196a` | 196 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr196a.ebnf) 04-70 | ✔ |
| 11.1.1 通信記述項（CD）（通信節による画面機能）, a table of the data names (11.1.1 communication description entry （CD）（通信 section による画面機能）, a table of the data names) `lr196b` | 196 | – | – not syntax |
| 11.1.1 通信記述項（CD）（通信節による画面機能）, a table of the status codes (11.1.1 communication description entry （CD）（通信 section による画面機能）, a table of the status codes) `lr197a` | 197 | – | – not syntax |
| 11.2.1 SEND 文（通信節による画面機能） (11.2.1 SEND statement （通信 section による画面機能）) `lr199a` | 199 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr199a.ebnf) 04-70 | ✔ |
| 11.2.2 RECEIVE 文（通信節による画面機能） (11.2.2 RECEIVE statement （通信 section による画面機能）) `lr200a` | 200 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr200a.ebnf) 04-70 | ✔ |
| 11.2.3 TRANSCEIVE 文（通信節による画面機能） (11.2.3 TRANSCEIVE statement （通信 section による画面機能）) `lr200b` | 200 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr200b.ebnf) 04-70 | ✔ |
| 11.2.4 DISABLE 文（通信節による画面機能） (11.2.4 DISABLE statement （通信 section による画面機能）) `lr201a` | 201 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr201a.ebnf) 04-70 | ✔ |

## `c12`

Chapter 12. 画面節（SCREEN SECTION）による画面機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

40 of 40 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 12.1.1 特殊名段落（SPECIAL-NAMES）（SCREEN SECTION） (12.1.1 SPECIAL-NAMES paragraph （SPECIAL-NAMES）（SCREEN SECTION）) `lr203a` | 203 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr203a.ebnf) 04-70 | ✔ |
| 12.1.2 CONSOLE IS CRT 句（SCREEN SECTION） (12.1.2 CONSOLE IS CRT clause （SCREEN SECTION）) `lr203b` | 203 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr203b.ebnf) 04-70 | ✔ |
| 12.1.3 CURSOR 句（SCREEN SECTION） (12.1.3 CURSOR clause （SCREEN SECTION）) `lr203c` | 203 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr203c.ebnf) 04-70 | ✔ |
| 12.1.4 CRT STATUS 句（SCREEN SECTION） (12.1.4 CRT STATUS clause （SCREEN SECTION）) `lr204a` | 204 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr204a.ebnf) 04-70 | ✔ |
| 12.2.1 画面節（SCREEN SECTION） (12.2.1 screen section （SCREEN SECTION）) `lr206a` | 206 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr206a.ebnf) 04-70 | ✔ |
| 12.2.2 画面記述項（SCREEN SECTION）, 書き方 1（集団項目）, heading on p. 206 (12.2.2 screen description entry （SCREEN SECTION）, format 1（集団項目）, heading on p. 206) `lr207a` | 207 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr207a.ebnf) 04-70 | ✔ |
| 12.2.2 画面記述項（SCREEN SECTION）, 書き方 2（定数項目） (12.2.2 screen description entry （SCREEN SECTION）, format 2（literal 項目）) `lr208a` | 208 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr208a.ebnf) 04-70 | ✔ |
| 12.2.2 画面記述項（SCREEN SECTION）, 書き方 3（データ項目）, on pp. 209-210 (12.2.2 screen description entry （SCREEN SECTION）, format 3（データ項目）, on pp. 209-210) `lr209a` | 209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr209a.ebnf) 04-70 | ✔ |
| 12.2.2 画面記述項（SCREEN SECTION）, the second half of 書き方 3, transcribed with its first half in lr209a (12.2.2 screen description entry （SCREEN SECTION）, the second half of format 3, transcribed with its first half in lr209a) `lr210a` | 210 | – | – not syntax |
| 12.2.3 AUTO 句（SCREEN SECTION） (12.2.3 AUTO clause （SCREEN SECTION）) `lr211a` | 211 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr211a.ebnf) 04-70 | ✔ |
| 12.2.4 BACKGROUND-COLOR 句（SCREEN SECTION） (12.2.4 BACKGROUND-COLOR clause （SCREEN SECTION）) `lr212a` | 212 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr212a.ebnf) 04-70 | ✔ |
| 12.2.5 BELL 句（SCREEN SECTION） (12.2.5 BELL clause （SCREEN SECTION）) `lr213a` | 213 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr213a.ebnf) 04-70 | ✔ |
| 12.2.6 BLANK 句（SCREEN SECTION） (12.2.6 BLANK clause （SCREEN SECTION）) `lr213b` | 213 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr213b.ebnf) 04-70 | ✔ |
| 12.2.7 BLANK WHEN ZERO 句（SCREEN SECTION） (12.2.7 BLANK WHEN ZERO clause （SCREEN SECTION）) `lr214a` | 214 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr214a.ebnf) 04-70 | ✔ |
| 12.2.8 BLINK 句（SCREEN SECTION） (12.2.8 BLINK clause （SCREEN SECTION）) `lr214b` | 214 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr214b.ebnf) 04-70 | ✔ |
| 12.2.9 COLUMN 句（SCREEN SECTION） (12.2.9 COLUMN clause （SCREEN SECTION）) `lr215a` | 215 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr215a.ebnf) 04-70 | ✔ |
| 12.2.10 ERASE 句（SCREEN SECTION） (12.2.10 ERASE clause （SCREEN SECTION）) `lr216a` | 216 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr216a.ebnf) 04-70 | ✔ |
| 12.2.11 FOREGROUND-COLOR 句（SCREEN SECTION） (12.2.11 FOREGROUND-COLOR clause （SCREEN SECTION）) `lr216b` | 216 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr216b.ebnf) 04-70 | ✔ |
| 12.2.12 FULL 句（SCREEN SECTION） (12.2.12 FULL clause （SCREEN SECTION）) `lr217a` | 217 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr217a.ebnf) 04-70 | ✔ |
| 12.2.13 GRID 句（SCREEN SECTION） (12.2.13 GRID clause （SCREEN SECTION）) `lr218a` | 218 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr218a.ebnf) 04-70 | ✔ |
| 12.2.14 HIGHLIGHT 句（SCREEN SECTION） (12.2.14 HIGHLIGHT clause （SCREEN SECTION）) `lr218b` | 218 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr218b.ebnf) 04-70 | ✔ |
| 12.2.15 JUSTIFIED 句（SCREEN SECTION） (12.2.15 JUSTIFIED clause （SCREEN SECTION）) `lr219a` | 219 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr219a.ebnf) 04-70 | ✔ |
| 12.2.16 LEFTLINE 句（SCREEN SECTION） (12.2.16 LEFTLINE clause （SCREEN SECTION）) `lr219b` | 219 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr219b.ebnf) 04-70 | ✔ |
| 12.2.17 LINE 句（SCREEN SECTION） (12.2.17 LINE clause （SCREEN SECTION）) `lr219c` | 219 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr219c.ebnf) 04-70 | ✔ |
| 12.2.18 LOWLIGHT 句（SCREEN SECTION） (12.2.18 LOWLIGHT clause （SCREEN SECTION）) `lr220a` | 220 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr220a.ebnf) 04-70 | ✔ |
| 12.2.19 OVERLINE 句（SCREEN SECTION） (12.2.19 OVERLINE clause （SCREEN SECTION）) `lr220b` | 220 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr220b.ebnf) 04-70 | ✔ |
| 12.2.20 PICTURE 句（SCREEN SECTION） (12.2.20 PICTURE clause （SCREEN SECTION）) `lr221a` | 221 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr221a.ebnf) 04-70 | ✔ |
| 12.2.21 PROMPT 句（SCREEN SECTION） (12.2.21 PROMPT clause （SCREEN SECTION）) `lr222a` | 222 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr222a.ebnf) 04-70 | ✔ |
| 12.2.22 REQUIRED 句（SCREEN SECTION） (12.2.22 REQUIRED clause （SCREEN SECTION）) `lr223a` | 223 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr223a.ebnf) 04-70 | ✔ |
| 12.2.23 REVERSE-VIDEO 句（SCREEN SECTION） (12.2.23 REVERSE-VIDEO clause （SCREEN SECTION）) `lr224a` | 224 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr224a.ebnf) 04-70 | ✔ |
| 12.2.24 SECURE 句（SCREEN SECTION） (12.2.24 SECURE clause （SCREEN SECTION）) `lr224b` | 224 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr224b.ebnf) 04-70 | ✔ |
| 12.2.25 SIGN 句（SCREEN SECTION） (12.2.25 SIGN clause （SCREEN SECTION）) `lr225a` | 225 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr225a.ebnf) 04-70 | ✔ |
| 12.2.26 SIZE 句（SCREEN SECTION） (12.2.26 SIZE clause （SCREEN SECTION）) `lr225b` | 225 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr225b.ebnf) 04-70 | ✔ |
| 12.2.27 UNDERLINE 句（SCREEN SECTION） (12.2.27 UNDERLINE clause （SCREEN SECTION）) `lr226a` | 226 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr226a.ebnf) 04-70 | ✔ |
| 12.2.28 USAGE 句（SCREEN SECTION） (12.2.28 USAGE clause （SCREEN SECTION）) `lr226b` | 226 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr226b.ebnf) 04-70 | ✔ |
| 12.2.29 VALUE 句（SCREEN SECTION）, 書き方 1（データ項目） (12.2.29 VALUE clause （SCREEN SECTION）, format 1（データ項目）) `lr226c` | 226 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr226c.ebnf) 04-70 | ✔ |
| 12.2.30 ZERO-FILL 句（SCREEN SECTION） (12.2.30 ZERO-FILL clause （SCREEN SECTION）) `lr227a` | 227 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr227a.ebnf) 04-70 | ✔ |
| 12.3.1 ACCEPT 文（SCREEN SECTION）, 書き方 4（画面節（SCREEN SECTION））（画面名） (12.3.1 ACCEPT statement （SCREEN SECTION）, format 4（screen section （SCREEN SECTION））（画面名）) `lr228a` | 228 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr228a.ebnf) 04-70 | ✔ |
| 12.3.1 ACCEPT 文（SCREEN SECTION）, 書き方 4（画面節（SCREEN SECTION））（一意名） (12.3.1 ACCEPT statement （SCREEN SECTION）, format 4（screen section （SCREEN SECTION））（identifier）) `lr228b` | 228 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr228b.ebnf) 04-70 | ✔ |
| 12.3.2 DISPLAY 文（SCREEN SECTION）, 書き方 3（画面節（SCREEN SECTION））（画面名） (12.3.2 DISPLAY statement （SCREEN SECTION）, format 3（screen section （SCREEN SECTION））（画面名）) `lr231a` | 231 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr231a.ebnf) 04-70 | ✔ |
| 12.3.2 DISPLAY 文（SCREEN SECTION）, 書き方 3（画面節（SCREEN SECTION））（一意名／定数） (12.3.2 DISPLAY statement （SCREEN SECTION）, format 3（screen section （SCREEN SECTION））（identifier ／ literal）) `lr231b` | 231 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr231b.ebnf) 04-70 | ✔ |

## `c13`

Chapter 13. 画面節（WINDOW SECTION）による画面機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

55 of 55 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 13.1 概説（WINDOW SECTION）, an example of a screen `lr237a` | 237 | – | – not syntax |
| 13.2.3 画面フィールドの種類とそのサイズ（WINDOW SECTION）, a figure `lr241a` | 241 | – | – not syntax |
| 13.2.3 画面フィールドの種類とそのサイズ（WINDOW SECTION）, a figure `lr241b` | 241 | – | – not syntax |
| 13.3.1 特殊名段落（SPECIAL-NAMES）（WINDOW SECTION） (13.3.1 SPECIAL-NAMES paragraph （SPECIAL-NAMES）（WINDOW SECTION）) `lr244a` | 244 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr244a.ebnf) 04-70 | ✔ |
| 13.3.2 入出力管理段落（WINDOW SECTION）, APPLY WINDOW-CONTROL-1 (13.3.2 I-O-CONTROL paragraph （WINDOW SECTION）, APPLY WINDOW-CONTROL-1) `lr244b` | 244 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr244b.ebnf) 04-70 | ✔ |
| 13.4.1 データ記述項（WINDOW SECTION）, 書き方 1 (13.4.1 data description entry （WINDOW SECTION）, format 1) `lr246a` | 246 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr246a.ebnf) 04-70 | ✔ |
| 13.4.1 データ記述項（WINDOW SECTION）, 書き方 2（集団項目） (13.4.1 data description entry （WINDOW SECTION）, format 2（集団項目）) `lr246b` | 246 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr246b.ebnf) 04-70 | ✔ |
| 13.4.1 データ記述項（WINDOW SECTION）, 書き方 3（基本項目） (13.4.1 data description entry （WINDOW SECTION）, format 3（基本項目）) `lr247a` | 247 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr247a.ebnf) 04-70 | ✔ |
| 13.4.1 データ記述項（WINDOW SECTION）, 書き方 4 (13.4.1 data description entry （WINDOW SECTION）, format 4) `lr247b` | 247 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr247b.ebnf) 04-70 | ✔ |
| 13.4.1 データ記述項（WINDOW SECTION）, 書き方 5 (13.4.1 data description entry （WINDOW SECTION）, format 5) `lr247c` | 247 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr247c.ebnf) 04-70 | ✔ |
| 13.4.1 データ記述項（WINDOW SECTION）, 書き方 6 (13.4.1 data description entry （WINDOW SECTION）, format 6) `lr247d` | 247 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr247d.ebnf) 04-70 | ✔ |
| 13.4.1 データ記述項（WINDOW SECTION）, an example of nested 書き方 2 entries (13.4.1 data description entry （WINDOW SECTION）, an example of nested format 2 entries) `lr248a` | 248 | – | – not syntax |
| 13.4.2 BLANK WHEN ZERO 句（WINDOW SECTION） (13.4.2 BLANK WHEN ZERO clause （WINDOW SECTION）) `lr250a` | 250 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr250a.ebnf) 04-70 | ✔ |
| 13.4.3 BLINK 句（WINDOW SECTION） (13.4.3 BLINK clause （WINDOW SECTION）) `lr250b` | 250 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr250b.ebnf) 04-70 | ✔ |
| 13.4.4 COLOR 句（WINDOW SECTION） (13.4.4 COLOR clause （WINDOW SECTION）) `lr251a` | 251 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr251a.ebnf) 04-70 | ✔ |
| 13.4.5 COLUMN NUMBER 句（WINDOW SECTION）, 書き方 3 (13.4.5 COLUMN NUMBER clause （WINDOW SECTION）, format 3) `lr252a` | 252 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr252a.ebnf) 04-70 | ✔ |
| 13.4.5 COLUMN NUMBER 句（WINDOW SECTION）, 書き方 4 (13.4.5 COLUMN NUMBER clause （WINDOW SECTION）, format 4) `lr252b` | 252 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr252b.ebnf) 04-70 | ✔ |
| 13.4.5 COLUMN NUMBER 句（WINDOW SECTION）, an example (13.4.5 COLUMN NUMBER clause （WINDOW SECTION）, an example) `lr253a` | 253 | – | – not syntax |
| 13.4.5 COLUMN NUMBER 句（WINDOW SECTION）, an example (13.4.5 COLUMN NUMBER clause （WINDOW SECTION）, an example) `lr254a` | 254 | – | – not syntax |
| 13.4.5 COLUMN NUMBER 句（WINDOW SECTION）, an example (13.4.5 COLUMN NUMBER clause （WINDOW SECTION）, an example) `lr254b` | 254 | – | – not syntax |
| 13.4.5 COLUMN NUMBER 句（WINDOW SECTION）, an example (13.4.5 COLUMN NUMBER clause （WINDOW SECTION）, an example) `lr254c` | 254 | – | – not syntax |
| 13.4.5 COLUMN NUMBER 句（WINDOW SECTION）, an example (13.4.5 COLUMN NUMBER clause （WINDOW SECTION）, an example) `lr255a` | 255 | – | – not syntax |
| 13.4.5 COLUMN NUMBER 句（WINDOW SECTION）, an example (13.4.5 COLUMN NUMBER clause （WINDOW SECTION）, an example) `lr255b` | 255 | – | – not syntax |
| 13.4.5 COLUMN NUMBER 句（WINDOW SECTION）, an example (13.4.5 COLUMN NUMBER clause （WINDOW SECTION）, an example) `lr256a` | 256 | – | – not syntax |
| 13.4.6 記述項名句（WINDOW SECTION）, 書き方 1（データ名） (13.4.6 記述項名 clause （WINDOW SECTION）, format 1（データ名）) `lr256b` | 256 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr256b.ebnf) 04-70 | ✔ |
| 13.4.7 ENTER-CHECK 句（WINDOW SECTION） (13.4.7 ENTER-CHECK clause （WINDOW SECTION）) `lr257a` | 257 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr257a.ebnf) 04-70 | ✔ |
| 13.4.8 FIELD TYPE 句（WINDOW SECTION） (13.4.8 FIELD TYPE clause （WINDOW SECTION）) `lr257b` | 257 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr257b.ebnf) 04-70 | ✔ |
| 13.4.9 GLOBAL 句（WINDOW SECTION） (13.4.9 GLOBAL clause （WINDOW SECTION）) `lr258a` | 258 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr258a.ebnf) 04-70 | ✔ |
| 13.4.10 HELP WINDOW 句（WINDOW SECTION） (13.4.10 HELP WINDOW clause （WINDOW SECTION）) `lr259a` | 259 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr259a.ebnf) 04-70 | ✔ |
| 13.4.10 HELP WINDOW 句（WINDOW SECTION）, an example (13.4.10 HELP WINDOW clause （WINDOW SECTION）, an example) `lr260a` | 260 | – | – not syntax |
| 13.4.11 HIGH-INTENSITY 句（WINDOW SECTION） (13.4.11 HIGH-INTENSITY clause （WINDOW SECTION）) `lr261a` | 261 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr261a.ebnf) 04-70 | ✔ |
| 13.4.12 JUSTIFIED 句（WINDOW SECTION） (13.4.12 JUSTIFIED clause （WINDOW SECTION）) `lr261b` | 261 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr261b.ebnf) 04-70 | ✔ |
| 13.4.13 LETTER 句（WINDOW SECTION）, 書き方 1 (13.4.13 LETTER clause （WINDOW SECTION）, format 1) `lr262a` | 262 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr262a.ebnf) 04-70 | ✔ |
| 13.4.13 LETTER 句（WINDOW SECTION）, 書き方 2 (13.4.13 LETTER clause （WINDOW SECTION）, format 2) `lr262b` | 262 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr262b.ebnf) 04-70 | ✔ |
| 13.4.13 LETTER 句（WINDOW SECTION）, an example (13.4.13 LETTER clause （WINDOW SECTION）, an example) `lr263a` | 263 | – | – not syntax |
| 13.4.13 LETTER 句（WINDOW SECTION）, an example (13.4.13 LETTER clause （WINDOW SECTION）, an example) `lr263b` | 263 | – | – not syntax |
| 13.4.14 LINE NUMBER 句（WINDOW SECTION）, 書き方 3 (13.4.14 LINE NUMBER clause （WINDOW SECTION）, format 3) `lr264a` | 264 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr264a.ebnf) 04-70 | ✔ |
| 13.4.14 LINE NUMBER 句（WINDOW SECTION）, 書き方 4 (13.4.14 LINE NUMBER clause （WINDOW SECTION）, format 4) `lr264b` | 264 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr264b.ebnf) 04-70 | ✔ |
| 13.4.14 LINE NUMBER 句（WINDOW SECTION）, an example (13.4.14 LINE NUMBER clause （WINDOW SECTION）, an example) `lr265a` | 265 | – | – not syntax |
| 13.4.14 LINE NUMBER 句（WINDOW SECTION）, an example (13.4.14 LINE NUMBER clause （WINDOW SECTION）, an example) `lr266a` | 266 | – | – not syntax |
| 13.4.14 LINE NUMBER 句（WINDOW SECTION）, an example (13.4.14 LINE NUMBER clause （WINDOW SECTION）, an example) `lr267a` | 267 | – | – not syntax |
| 13.4.14 LINE NUMBER 句（WINDOW SECTION）, an example (13.4.14 LINE NUMBER clause （WINDOW SECTION）, an example) `lr267b` | 267 | – | – not syntax |
| 13.4.15 PICTURE 句（WINDOW SECTION）, 書き方 1（基本仕様） (13.4.15 PICTURE clause （WINDOW SECTION）, format 1（基本仕様）) `lr268a` | 268 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr268a.ebnf) 04-70 | ✔ |
| 13.4.15 PICTURE 句（WINDOW SECTION）, a table of the PICTURE strings (13.4.15 PICTURE clause （WINDOW SECTION）, a table of the PICTURE strings) `lr269a` | 269 | – | – not syntax |
| 13.4.15 PICTURE 句（WINDOW SECTION）, a table of the PICTURE strings (13.4.15 PICTURE clause （WINDOW SECTION）, a table of the PICTURE strings) `lr269b` | 269 | – | – not syntax |
| 13.4.15 PICTURE 句（WINDOW SECTION）, a table of the PICTURE strings (13.4.15 PICTURE clause （WINDOW SECTION）, a table of the PICTURE strings) `lr269c` | 269 | – | – not syntax |
| 13.4.15 PICTURE 句（WINDOW SECTION）, a table of the PICTURE strings (13.4.15 PICTURE clause （WINDOW SECTION）, a table of the PICTURE strings) `lr270a` | 270 | – | – not syntax |
| 13.4.15 PICTURE 句（WINDOW SECTION）, a table of the PICTURE strings (13.4.15 PICTURE clause （WINDOW SECTION）, a table of the PICTURE strings) `lr270b` | 270 | – | – not syntax |
| 13.4.16 REPEAT COLUMN 句（WINDOW SECTION） (13.4.16 REPEAT COLUMN clause （WINDOW SECTION）) `lr270c` | 270 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr270c.ebnf) 04-70 | ✔ |
| 13.4.16 REPEAT COLUMN 句（WINDOW SECTION）, an example (13.4.16 REPEAT COLUMN clause （WINDOW SECTION）, an example) `lr271a` | 271 | – | – not syntax |
| 13.4.16 REPEAT COLUMN 句（WINDOW SECTION）, an example (13.4.16 REPEAT COLUMN clause （WINDOW SECTION）, an example) `lr272a` | 272 | – | – not syntax |
| 13.4.16 REPEAT COLUMN 句（WINDOW SECTION）, an example (13.4.16 REPEAT COLUMN clause （WINDOW SECTION）, an example) `lr272b` | 272 | – | – not syntax |
| 13.4.17 REPEAT LINE 句（WINDOW SECTION）, 書き方 1 (13.4.17 REPEAT LINE clause （WINDOW SECTION）, format 1) `lr273a` | 273 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr273a.ebnf) 04-70 | ✔ |
| 13.4.17 REPEAT LINE 句（WINDOW SECTION）, 書き方 2 (13.4.17 REPEAT LINE clause （WINDOW SECTION）, format 2) `lr273b` | 273 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr273b.ebnf) 04-70 | ✔ |
| 13.4.17 REPEAT LINE 句（WINDOW SECTION）, an example (13.4.17 REPEAT LINE clause （WINDOW SECTION）, an example) `lr273c` | 273 | – | – not syntax |
| 13.4.17 REPEAT LINE 句（WINDOW SECTION）, an example (13.4.17 REPEAT LINE clause （WINDOW SECTION）, an example) `lr274a` | 274 | – | – not syntax |
| 13.4.17 REPEAT LINE 句（WINDOW SECTION）, an example (13.4.17 REPEAT LINE clause （WINDOW SECTION）, an example) `lr275a` | 275 | – | – not syntax |
| 13.4.17 REPEAT LINE 句（WINDOW SECTION）, an example (13.4.17 REPEAT LINE clause （WINDOW SECTION）, an example) `lr275b` | 275 | – | – not syntax |
| 13.4.17 REPEAT LINE 句（WINDOW SECTION）, an example (13.4.17 REPEAT LINE clause （WINDOW SECTION）, an example) `lr275c` | 275 | – | – not syntax |
| 13.4.17 REPEAT LINE 句（WINDOW SECTION）, an example (13.4.17 REPEAT LINE clause （WINDOW SECTION）, an example) `lr276a` | 276 | – | – not syntax |
| 13.4.18 RESET 句（WINDOW SECTION） (13.4.18 RESET clause （WINDOW SECTION）) `lr276b` | 276 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr276b.ebnf) 04-70 | ✔ |
| 13.4.19 REVERSE 句（WINDOW SECTION） (13.4.19 REVERSE clause （WINDOW SECTION）) `lr277a` | 277 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr277a.ebnf) 04-70 | ✔ |
| 13.4.20 RULE LINE 句（WINDOW SECTION）, 書き方 1 (13.4.20 RULE LINE clause （WINDOW SECTION）, format 1) `lr277b` | 277 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr277b.ebnf) 04-70 | ✔ |
| 13.4.20 RULE LINE 句（WINDOW SECTION）, 書き方 2 (13.4.20 RULE LINE clause （WINDOW SECTION）, format 2) `lr278a` | 278 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr278a.ebnf) 04-70 | ✔ |
| 13.4.20 RULE LINE 句（WINDOW SECTION）, 書き方 3 (13.4.20 RULE LINE clause （WINDOW SECTION）, format 3) `lr278b` | 278 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr278b.ebnf) 04-70 | ✔ |
| 13.4.20 RULE LINE 句（WINDOW SECTION）, an example (13.4.20 RULE LINE clause （WINDOW SECTION）, an example) `lr278c` | 278 | – | – not syntax |
| 13.4.20 RULE LINE 句（WINDOW SECTION）, an example (13.4.20 RULE LINE clause （WINDOW SECTION）, an example) `lr279a` | 279 | – | – not syntax |
| 13.4.20 RULE LINE 句（WINDOW SECTION）, an example (13.4.20 RULE LINE clause （WINDOW SECTION）, an example) `lr279b` | 279 | – | – not syntax |
| 13.4.20 RULE LINE 句（WINDOW SECTION）, an example (13.4.20 RULE LINE clause （WINDOW SECTION）, an example) `lr280a` | 280 | – | – not syntax |
| 13.4.21 SECRET 句（WINDOW SECTION） (13.4.21 SECRET clause （WINDOW SECTION）) `lr280b` | 280 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr280b.ebnf) 04-70 | ✔ |
| 13.4.22 SIGN 句（WINDOW SECTION） (13.4.22 SIGN clause （WINDOW SECTION）) `lr280c` | 280 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr280c.ebnf) 04-70 | ✔ |
| 13.4.23 SOURCE 句（WINDOW SECTION） (13.4.23 SOURCE clause （WINDOW SECTION）) `lr281a` | 281 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr281a.ebnf) 04-70 | ✔ |
| 13.4.24 USAGE 句（WINDOW SECTION） (13.4.24 USAGE clause （WINDOW SECTION）) `lr281b` | 281 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr281b.ebnf) 04-70 | ✔ |
| 13.4.25 USING 句（WINDOW SECTION） (13.4.25 USING clause （WINDOW SECTION）) `lr282a` | 282 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr282a.ebnf) 04-70 | ✔ |
| 13.4.25 USING 句（WINDOW SECTION）, a table of the editing strings (13.4.25 USING clause （WINDOW SECTION）, a table of the editing strings) `lr282b` | 282 | – | – not syntax |
| 13.4.26 VALUE 句（WINDOW SECTION）, 書き方 1（データ項目） (13.4.26 VALUE clause （WINDOW SECTION）, format 1（データ項目）) `lr282c` | 282 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr282c.ebnf) 04-70 | ✔ |
| 13.5.1 フィールド状態条件（WINDOW SECTION） (13.5.1 フィールド状態 condition （WINDOW SECTION）) `lr284a` | 284 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr284a.ebnf) 04-70 | ✔ |
| 13.5.2 ACCEPT 文（WINDOW SECTION）, 書き方 5（画面節（WINDOW SECTION）） (13.5.2 ACCEPT statement （WINDOW SECTION）, format 5（screen section （WINDOW SECTION））) `lr284b` | 284 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr284b.ebnf) 04-70 | ✔ |
| 13.5.2 ACCEPT 文（WINDOW SECTION）, an example (13.5.2 ACCEPT statement （WINDOW SECTION）, an example) `lr286a` | 286 | – | – not syntax |
| 13.5.3 CANCEL 文（WINDOW SECTION）, 書き方 2（先読みデータのキャンセル） (13.5.3 CANCEL statement （WINDOW SECTION）, format 2（先読みデータのキャンセル）) `lr286b` | 286 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr286b.ebnf) 04-70 | ✔ |
| 13.5.4 DISPLAY 文（WINDOW SECTION）, 書き方 4（画面節（WINDOW SECTION）） (13.5.4 DISPLAY statement （WINDOW SECTION）, format 4（screen section （WINDOW SECTION））) `lr287a` | 287 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr287a.ebnf) 04-70 | ✔ |
| 13.5.4 DISPLAY 文（WINDOW SECTION）, 書き方 5（画面節（WINDOW SECTION）） (13.5.4 DISPLAY statement （WINDOW SECTION）, format 5（screen section （WINDOW SECTION））) `lr287b` | 287 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr287b.ebnf) 04-70 | ✔ |
| 13.5.4 DISPLAY 文（WINDOW SECTION）, an example (13.5.4 DISPLAY statement （WINDOW SECTION）, an example) `lr288a` | 288 | – | – not syntax |
| 13.5.5 ERASE 文（WINDOW SECTION） (13.5.5 ERASE statement （WINDOW SECTION）) `lr289a` | 289 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr289a.ebnf) 04-70 | ✔ |
| 13.5.6 EXIT USE 文（WINDOW SECTION）, 書き方 7（USE 出口） (13.5.6 EXIT USE statement （WINDOW SECTION）, format 7（USE 出口）) `lr290a` | 290 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr290a.ebnf) 04-70 | ✔ |
| 13.5.6 EXIT USE 文（WINDOW SECTION）, an example (13.5.6 EXIT USE statement （WINDOW SECTION）, an example) `lr290b` | 290 | – | – not syntax |
| 13.5.6 EXIT USE 文（WINDOW SECTION）, an example (13.5.6 EXIT USE statement （WINDOW SECTION）, an example) `lr291a` | 291 | – | – not syntax |
| 13.5.7 REPLY 文（WINDOW SECTION）, 書き方 1 (13.5.7 REPLY statement （WINDOW SECTION）, format 1) `lr291b` | 291 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr291b.ebnf) 04-70 | ✔ |
| 13.5.7 REPLY 文（WINDOW SECTION）, 書き方 2 (13.5.7 REPLY statement （WINDOW SECTION）, format 2) `lr291c` | 291 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr291c.ebnf) 04-70 | ✔ |
| 13.5.8 SET 文（WINDOW SECTION）, 書き方 13（画面節（WINDOW SECTION）の属性） (13.5.8 SET statement （WINDOW SECTION）, format 13（screen section （WINDOW SECTION）の属性）) `lr292a` | 292 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr292a.ebnf) 04-70 | ✔ |
| 13.5.8 SET 文（WINDOW SECTION）, 書き方 14（バックカーソルキー） (13.5.8 SET statement （WINDOW SECTION）, format 14（バックカーソルキー）) `lr293a` | 293 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr293a.ebnf) 04-70 | ✔ |
| 13.5.8 SET 文（WINDOW SECTION）, 書き方 15（ファンクションキー） (13.5.8 SET statement （WINDOW SECTION）, format 15（ファンクションキー）) `lr293b` | 293 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr293b.ebnf) 04-70 | ✔ |
| 13.5.8 SET 文（WINDOW SECTION）, 書き方 16（スクロール） (13.5.8 SET statement （WINDOW SECTION）, format 16（スクロール）) `lr293c` | 293 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr293c.ebnf) 04-70 | ✔ |
| 13.5.9 USE 文（WINDOW SECTION）, 書き方 5（フィールド処理） (13.5.9 USE statement （WINDOW SECTION）, format 5（フィールド処理）) `lr295a` | 295 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr295a.ebnf) 04-70 | ✔ |
| 13.5.9 USE 文（WINDOW SECTION）, 書き方 6（ファンクションキー処理） (13.5.9 USE statement （WINDOW SECTION）, format 6（ファンクションキー処理）) `lr295b` | 295 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr295b.ebnf) 04-70 | ✔ |
| 13.5.9 USE 文（WINDOW SECTION）, an example (13.5.9 USE statement （WINDOW SECTION）, an example) `lr296a` | 296 | – | – not syntax |
| 13.5.10 WAIT 文（WINDOW SECTION）, an example (13.5.10 WAIT statement （WINDOW SECTION）, an example) `lr298a` | 298 | – | – not syntax |
| 13.5.10 WAIT 文（WINDOW SECTION） (13.5.10 WAIT statement （WINDOW SECTION）) `lr298b` | 298 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr298b.ebnf) 04-70 | ✔ |

## `c14`

Chapter 14. 書式印刷機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

2 of 2 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 14.1.1 入出力管理記述項（書式印刷機能）, APPLY FORMS-OVERLAY (14.1.1 I-O control entry （書 expression 印刷機能）, APPLY FORMS-OVERLAY) `lr300a` | 300 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr300a.ebnf) 04-70 | ✔ |
| 14.2.1 データ記述項（書式印刷機能）, CHARACTER TYPE 句 (14.2.1 data description entry （書 expression 印刷機能）, CHARACTER TYPE clause) `lr301a` | 301 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr301a.ebnf) 04-70 | ✔ |
| 14.2.1 データ記述項（書式印刷機能）, a figure of POINT-l (14.2.1 data description entry （書 expression 印刷機能）, a figure of POINT-l) `lr303a` | 303 | – | – not syntax |
| 14.2.1 データ記述項（書式印刷機能）, a figure of FORMAT-n (14.2.1 data description entry （書 expression 印刷機能）, a figure of FORMAT-n) `lr304a` | 304 | – | – not syntax |
| 14.2.1 データ記述項（書式印刷機能）, a figure of INTERVAL-i (14.2.1 data description entry （書 expression 印刷機能）, a figure of INTERVAL-i) `lr304b` | 304 | – | – not syntax |
| 14.2.1 データ記述項（書式印刷機能）, a figure of WIDE (14.2.1 data description entry （書 expression 印刷機能）, a figure of WIDE) `lr305a` | 305 | – | – not syntax |

## `c15`

Chapter 15. アドレス操作機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

5 of 5 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 15.3.1 アドレス名によって参照されるデータ項目の定義 `lr309a` | 309 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr309a.ebnf) 04-70 | ✔ |
| 15.3.2 アドレスデータ項目の定義 `lr311a` | 311 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr311a.ebnf) 04-70 | ✔ |
| 15.4.2 COMPUTE 文（アドレス操作機能）, 書き方 1 (15.4.2 COMPUTE statement （アドレス操作機能）, format 1) `lr314a` | 314 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr314a.ebnf) 04-70 | ✔ |
| 15.4.2 COMPUTE 文（アドレス操作機能）, 書き方 2 (15.4.2 COMPUTE statement （アドレス操作機能）, format 2) `lr314b` | 314 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr314b.ebnf) 04-70 | ✔ |
| 15.4.3 アドレス型関数（アドレス操作機能） (15.4.3 アドレス型 function （アドレス操作機能）) `lr317a` | 317 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr317a.ebnf) 04-70 | ✔ |

## `c16`

Chapter 16. C 言語インタフェース機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

5 of 5 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 16.2.1 EXTERNAL 句（C 言語インタフェース機能） (16.2.1 EXTERNAL clause （C 言語インタフェース機能）) `lr321a` | 321 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr321a.ebnf) 04-70 | ✔ |
| 16.2.2 COMPUTATIONAL-5（C 言語インタフェース機能） `lr321b` | 321 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr321b.ebnf) 04-70 | ✔ |
| 16.3.1 手続き部見出し（C 言語インタフェース機能） (16.3.1 procedure division 見出し（C 言語インタフェース機能）) `lr323a` | 323 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr323a.ebnf) 04-70 | ✔ |
| 16.3.2 CALL 文（BY VALUE 指定）（C 言語インタフェース機能）, 書き方 1 (16.3.2 CALL statement （BY VALUE phrase）（C 言語インタフェース機能）, format 1) `lr324a` | 324 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr324a.ebnf) 04-70 | ✔ |
| 16.3.2 CALL 文（BY VALUE 指定）（C 言語インタフェース機能）, 書き方 2 (16.3.2 CALL statement （BY VALUE phrase）（C 言語インタフェース機能）, format 2) `lr324b` | 324 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr324b.ebnf) 04-70 | ✔ |

## `c17`

Chapter 17. CSV ファイル入出力機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

7 of 7 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 17.2.1 環境部（CSV ファイル入出力機能） (17.2.1 environment division （CSV ファイル入出力機能）) `lr328a` | 328 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr328a.ebnf) 04-70 | ✔ |
| 17.2.2 データ部（CSV ファイル入出力機能） (17.2.2 data division （CSV ファイル入出力機能）) `lr329a` | 329 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr329a.ebnf) 04-70 | ✔ |
| 17.2.3 手続き部（CSV ファイル入出力機能）, READ 文 (17.2.3 procedure division （CSV ファイル入出力機能）, READ statement) `lr330a` | 330 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr330a.ebnf) 04-70 | ✔ |
| 17.2.3 手続き部（CSV ファイル入出力機能）, WRITE 文 (17.2.3 procedure division （CSV ファイル入出力機能）, WRITE statement) `lr331a` | 331 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr331a.ebnf) 04-70 | ✔ |
| 17.3.1 環境部（SPECIAL-NAMES）（CSV ファイル入出力機能） (17.3.1 environment division （SPECIAL-NAMES）（CSV ファイル入出力機能）) `lr334a` | 334 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr334a.ebnf) 04-70 | ✔ |
| 17.3.2 手続き部（CSV ファイル入出力機能）, ACCEPT 文 (17.3.2 procedure division （CSV ファイル入出力機能）, ACCEPT statement) `lr334b` | 334 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr334b.ebnf) 04-70 | ✔ |
| 17.3.2 手続き部（CSV ファイル入出力機能）, DISPLAY 文 (17.3.2 procedure division （CSV ファイル入出力機能）, DISPLAY statement) `lr335a` | 335 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr335a.ebnf) 04-70 | ✔ |

## `c18`

Chapter 18. OLE2 オートメーションインタフェース機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

19 of 19 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 18.2.1 OLE オブジェクト参照データ項目（OLE2 オートメーションインタ `lr342a` | 342 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr342a.ebnf) 04-70 | ✔ |
| 18.2.2 バリアントデータ項目（OLE2 オートメーションインタフェース機能） `lr343a` | 343 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr343a.ebnf) 04-70 | ✔ |
| 18.3.1 INVOKE 文（OLE2 オートメーションインタフェース機能）, (1) 一般的な OLE メソッドの操作 (18.3.1 INVOKE statement （OLE2 オートメーションインタフェース機能）, (1) 一般的な OLE メソッドの操作) `lr345a` | 345 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr345a.ebnf) 04-70 | ✔ |
| 18.3.1 INVOKE 文（OLE2 オートメーションインタフェース機能）, (2) CREATEOBJ メソッドの操作 (18.3.1 INVOKE statement （OLE2 オートメーションインタフェース機能）, (2) CREATEOBJ メソッドの操作) `lr347a` | 347 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr347a.ebnf) 04-70 | ✔ |
| 18.3.1 INVOKE 文（OLE2 オートメーションインタフェース機能）, (3) GETOBJ メソッドの操作 (18.3.1 INVOKE statement （OLE2 オートメーションインタフェース機能）, (3) GETOBJ メソッドの操作) `lr348a` | 348 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr348a.ebnf) 04-70 | ✔ |
| 18.3.2 SET 文（OLE2 オートメーションインタフェース機能）, 書き方 17 OLE プロパティからの値の取得 (18.3.2 SET statement （OLE2 オートメーションインタフェース機能）, format 17 OLE プロパティからの値の取得) `lr349a` | 349 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr349a.ebnf) 04-70 | ✔ |
| 18.3.2 SET 文（OLE2 オートメーションインタフェース機能）, 書き方 18 OLE プロパティへの値の設定 (18.3.2 SET statement （OLE2 オートメーションインタフェース機能）, format 18 OLE プロパティへの値の設定) `lr349b` | 349 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr349b.ebnf) 04-70 | ✔ |
| 18.3.2 SET 文（OLE2 オートメーションインタフェース機能）, 書き方 19 データ項目の初期化 (18.3.2 SET statement （OLE2 オートメーションインタフェース機能）, format 19 データ項目の初期化) `lr349c` | 349 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr349c.ebnf) 04-70 | ✔ |
| 18.3.2 SET 文（OLE2 オートメーションインタフェース機能）, 書き方 20 バリアントデータ項目の設定 (18.3.2 SET statement （OLE2 オートメーションインタフェース機能）, format 20 バリアントデータ項目の設定) `lr349d` | 349 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr349d.ebnf) 04-70 | ✔ |
| 18.3.3 OLE オブジェクト参照データ比較の条件式（OLE2 オートメーショ (18.3.3 OLE オブジェクト参照データ比較の condition expression （OLE2 オートメーショ) `lr352a` | 352 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr352a.ebnf) 04-70 | ✔ |
| 18.3.4 バリアントデータ比較の条件式（OLE2 オートメーションインタ (18.3.4 バリアントデータ比較の condition expression （OLE2 オートメーションインタ) `lr352b` | 352 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr352b.ebnf) 04-70 | ✔ |
| 18.5.1 CONVERT-TO-VARIANT 関数（OLE2 オートメーションインタ (18.5.1 CONVERT-TO-VARIANT function （OLE2 オートメーションインタ) `lr354a` | 354 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr354a.ebnf) 04-70 | ✔ |
| 18.5.2 TYPE-OF-PROPERTY 関数（OLE2 オートメーションインタフェー (18.5.2 TYPE-OF-PROPERTY function （OLE2 オートメーションインタフェー) `lr355a` | 355 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr355a.ebnf) 04-70 | ✔ |
| 18.5.3 TYPE-OF-VARIANT 関数（OLE2 オートメーションインタフェース (18.5.3 TYPE-OF-VARIANT function （OLE2 オートメーションインタフェース) `lr356a` | 356 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr356a.ebnf) 04-70 | ✔ |
| 18.5.4 VARIANT-TO-INTEGER 関数（OLE2 オートメーションインタ (18.5.4 VARIANT-TO-INTEGER function （OLE2 オートメーションインタ) `lr357a` | 357 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr357a.ebnf) 04-70 | ✔ |
| 18.5.5 VARIANT-TO-NUMERIC 関数（OLE2 オートメーションインタ (18.5.5 VARIANT-TO-NUMERIC function （OLE2 オートメーションインタ) `lr357b` | 357 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr357b.ebnf) 04-70 | ✔ |
| 18.5.6 VARIANT-TO-ALPHANUMERIC 関数（OLE2 オートメーションイ (18.5.6 VARIANT-TO-ALPHANUMERIC function （OLE2 オートメーションイ) `lr358a` | 358 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr358a.ebnf) 04-70 | ✔ |
| 18.5.7 VARIANT-TO-OBJECT 関数（OLE2 オートメーションインタフェー (18.5.7 VARIANT-TO-OBJECT function （OLE2 オートメーションインタフェー) `lr358b` | 358 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr358b.ebnf) 04-70 | ✔ |
| 18.5.8 LENGTH-OF-VARIANT 関数（OLE2 オートメーションインタフェー (18.5.8 LENGTH-OF-VARIANT function （OLE2 オートメーションインタフェー) `lr359a` | 359 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr359a.ebnf) 04-70 | ✔ |

## `c19`

Chapter 19. データベース操作シミュレーション機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

28 of 28 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 19.1.1 データ部（構造型データベース（XDM/SD）操作シミュレーション機能） (19.1.1 data division （構造型データベース（XDM/SD）操作シミュレーション機能）) `lr362a` | 362 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr362a.ebnf) 04-70 | ✔ |
| 19.1.1 データ部（構造型データベース（XDM/SD）操作シミュレーション機能）, (1) サブスキーマ記述項（SUBSCHEMA SECTION） (19.1.1 data division （構造型データベース（XDM/SD）操作シミュレーション機能）, (1) サブスキーマ記述項（SUBSCHEMA SECTION）) `lr362b` | 362 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr362b.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (1) CONNECT 文 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (1) CONNECT statement) `lr364a` | 364 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr364a.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (2) DISCONNECT 文 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (2) DISCONNECT statement) `lr364b` | 364 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr364b.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (3) ERASE 文 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (3) ERASE statement) `lr364c` | 364 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr364c.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (4) FETCH 文, 書き方 1 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (4) FETCH statement, format 1) `lr365a` | 365 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr365a.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (4) FETCH 文, 書き方 2 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (4) FETCH statement, format 2) `lr365b` | 365 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr365b.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (4) FETCH 文, 書き方 3 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (4) FETCH statement, format 3) `lr365c` | 365 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr365c.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (4) FETCH 文, 書き方 4, heading on p. 365 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (4) FETCH statement, format 4, heading on p. 365) `lr366a` | 366 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr366a.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (4) FETCH 文, 図 19-1 データ名 1 の形式 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (4) FETCH statement, 図 19-1 データ名 1 の形 expression) `lr366b` | 366 | – | – not syntax |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (5) FIND 文, 書き方 1 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (5) FIND statement, format 1) `lr367a` | 367 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr367a.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (5) FIND 文, 書き方 2 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (5) FIND statement, format 2) `lr367b` | 367 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr367b.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (5) FIND 文, 書き方 3 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (5) FIND statement, format 3) `lr367c` | 367 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr367c.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (6) GET 文, 書き方 1 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (6) GET statement, format 1) `lr368a` | 368 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr368a.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (6) GET 文, 書き方 2 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (6) GET statement, format 2) `lr368b` | 368 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr368b.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (7) MODIFY 文 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (7) MODIFY statement) `lr368c` | 368 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr368c.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (8) NULLIFY 文 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (8) NULLIFY statement) `lr369a` | 369 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr369a.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (9) RECONNECT 文 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (9) RECONNECT statement) `lr369b` | 369 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr369b.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (10) STORE 文 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (10) STORE statement) `lr369c` | 369 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr369c.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (11) 検索条件文 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (11) 検索 condition statement) `lr370a` | 370 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr370a.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (12) データベース条件文, 書き方 1 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (12) データベース condition statement, format 1) `lr372a` | 372 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr372a.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (12) データベース条件文, 書き方 2 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (12) データベース condition statement, format 2) `lr373a` | 373 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr373a.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (12) データベース条件文, 書き方 3 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (12) データベース condition statement, format 3) `lr373b` | 373 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr373b.ebnf) 04-70 | ✔ |
| 19.1.2 手続き部（構造型データベース（XDM/SD）操作シミュレーション機能）, (12) データベース条件文, 書き方 4 (19.1.2 procedure division （構造型データベース（XDM/SD）操作シミュレーション機能）, (12) データベース condition statement, format 4) `lr373c` | 373 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr373c.ebnf) 04-70 | ✔ |
| 19.2.1 全般規則（リレーショナルデータベース（XDM/RD）操作シミュレーション機能）, (1) 区切り文字, a table (19.2.1 全般規則（リレーショナルデータベース（XDM/RD）操作シミュレーション機能）, (1) 区切り statement 字, a table) `lr374a` | 374 | – | – not syntax |
| 19.2.1 全般規則（リレーショナルデータベース（XDM/RD）操作シミュレーション機能）, (3) 埋め込み変数 `lr375a` | 375 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr375a.ebnf) 04-70 | ✔ |
| 19.2.4 データ部（リレーショナルデータベース（XDM/RD）操作シミュレーション機能） (19.2.4 data division （リレーショナルデータベース（XDM/RD）操作シミュレーション機能）) `lr375b` | 375 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr375b.ebnf) 04-70 | ✔ |
| 19.2.4 データ部（リレーショナルデータベース（XDM/RD）操作シミュレーション機能）, (1) SQL 連絡領域, heading on p. 375 (19.2.4 data division （リレーショナルデータベース（XDM/RD）操作シミュレーション機能）, (1) SQL 連絡領域, heading on p. 375) `lr376a` | 376 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr376a.ebnf) 04-70 | ✔ |
| 19.2.4 データ部（リレーショナルデータベース（XDM/RD）操作シミュレーション機能）, (1) SQL 連絡領域, heading on p. 375 (19.2.4 data division （リレーショナルデータベース（XDM/RD）操作シミュレーション機能）, (1) SQL 連絡領域, heading on p. 375) `lr376b` | 376 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr376b.ebnf) 04-70 | ✔ |
| 19.2.6 手続き部（リレーショナルデータベース（XDM/RD）操作シミュレーション機能） (19.2.6 procedure division （リレーショナルデータベース（XDM/RD）操作シミュレーション機能）) `lr377a` | 377 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr377a.ebnf) 04-70 | ✔ |

## `c2`

Chapter 2. テキストファイル機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

2 of 2 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 2.2.1 ファイル管理段落（テキストファイル機能） (2.2.1 FILE-CONTROL paragraph （テキストファイル機能）) `lr54a` | 54 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr54a.ebnf) 04-70 | ✔ |
| 2.3.1 ファイル記述項（テキストファイル機能） (2.3.1 file description entry （テキストファイル機能）) `lr56a` | 56 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr56a.ebnf) 04-70 | ✔ |

## `c20`

Chapter 20. HiRDB による索引ファイル入出力機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

4 of 4 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 20.2.1 ファイル管理段落（HiRDB による索引ファイル入出力機能）, (2) ORGANIZATION 句（HiRDB による索引ファイル入出力機能） (20.2.1 FILE-CONTROL paragraph （HiRDB による索引ファイル入出力機能）, (2) ORGANIZATION clause （HiRDB による索引ファイル入出力機能）) `lr381a` | 381 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr381a.ebnf) 04-70 | ✔ |
| 20.3.1 ファイル記述項（FD）（HiRDB による索引ファイル入出力機能） (20.3.1 file description entry （FD）（HiRDB による索引ファイル入出力機能）) `lr382a` | 382 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr382a.ebnf) 04-70 | ✔ |
| 20.4.3 COMMIT 文（HiRDB による索引ファイル入出力機能） (20.4.3 COMMIT statement （HiRDB による索引ファイル入出力機能）) `lr384a` | 384 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr384a.ebnf) 04-70 | ✔ |
| 20.4.9 ROLLBACK 文（HiRDB による索引ファイル入出力機能） (20.4.9 ROLLBACK statement （HiRDB による索引ファイル入出力機能）) `lr386a` | 386 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr386a.ebnf) 04-70 | ✔ |

## `c22`

Chapter 22. 動的長基本項目機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

3 of 3 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 22.4.1 特殊名段落（動的長基本項目機能）, set as text (22.4.1 SPECIAL-NAMES paragraph （動的長基本項目機能）, set as text) `lr433t1` | 433 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr433t1.ebnf) 04-70 | ✔ |
| 22.4.2 DYNAMIC LENGTH STRUCTURE 句, set as text (22.4.2 DYNAMIC LENGTH STRUCTURE clause, set as text) `lr433t2` | 433 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr433t2.ebnf) 04-70 | ✔ |
| 22.4.2 DYNAMIC LENGTH STRUCTURE 句, a figure of the area (22.4.2 DYNAMIC LENGTH STRUCTURE clause, a figure of the area) `lr433a` | 433 | – | – not syntax |
| 22.5.1 DYNAMIC LENGTH 句, set as text (22.5.1 DYNAMIC LENGTH clause, set as text) `lr435t1` | 435 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr435t1.ebnf) 04-70 | ✔ |
| 22.6.7 MOVE 文（動的長基本項目機能）, a figure of the area (22.6.7 MOVE statement （動的長基本項目機能）, a figure of the area) `lr441a` | 441 | – | – not syntax |

## `c24`

Chapter 24. コンパイラオプションによる仕様の相違, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

3 of 3 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 24.2.1 第 1 次規格以前の仕様（-StdVersion,1）, (6) COPY 文 (24.2.1 第 1 次規格以前の仕様（-StdVersion,1）, (6) COPY statement) `lr457a` | 457 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr457a.ebnf) 04-70 | ✔ |
| 24.2.1 第 1 次規格以前の仕様（-StdVersion,1）, (6) COPY 文, syntax rule 2: a place where COPY may be written (24.2.1 第 1 次規格以前の仕様（-StdVersion,1）, (6) COPY statement, syntax rule 2: a place where COPY may be written) `lr457b` | 457 | – | – not syntax |
| 24.2.2 第 2 次規格以前の仕様（-StdVersion,1，-StdVersion,2）, PERFORM 文 (24.2.2 第 2 次規格以前の仕様（-StdVersion,1，-StdVersion,2）, PERFORM statement) `lr460a` | 460 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr460a.ebnf) 04-70 | ✔ (known: 18) |
| 24.2.2 第 2 次規格以前の仕様（-StdVersion,1，-StdVersion,2）, a flow chart of the example `lr461a` | 461 | – | – not syntax |
| 24.2.2 第 2 次規格以前の仕様（-StdVersion,1，-StdVersion,2）, the table of example 1 `lr461b` | 461 | – | – not syntax |
| 24.2.2 第 2 次規格以前の仕様（-StdVersion,1，-StdVersion,2）, the table of example 2 `lr462a` | 462 | – | – not syntax |
| 24.3.2 分離符の選択（-DoubleQuote）, national literals `lr466a` | 466 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr466a.ebnf) 04-70 | ✔ |

## `c25`

Chapter 25. その他の拡張仕様, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

51 of 51 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 25.1.2 16 進英数字定数 (25.1.2 16 進英数字 literal) `lr483a` | 483 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr483a.ebnf) 04-70 | ✔ |
| 25.1.3 16 進数字定数 (25.1.3 16 進数字 literal) `lr483b` | 483 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr483b.ebnf) 04-70 | ✔ |
| 25.1.4 表意定数（POINTER 項目） (25.1.4 表意 literal （POINTER 項目）) `lr484a` | 484 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr484a.ebnf) 04-70 | ✔ |
| 25.2.1 プログラム間連絡機能の環境部, (1) 特殊名段落（SPECIAL-NAMES） (25.2.1 プログラム間連絡機能の environment division, (1) SPECIAL-NAMES paragraph （SPECIAL-NAMES）) `lr487a` | 487 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr487a.ebnf) 04-70 | ✔ |
| 25.2.1 プログラム間連絡機能の環境部, (2) 外部プログラム節（EXTERNAL-PROGRAM SECTION） (25.2.1 プログラム間連絡機能の environment division, (2) 外部プログラム section （EXTERNAL-PROGRAM SECTION）) `lr487b` | 487 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr487b.ebnf) 04-70 | ✔ |
| 25.2.2 ファイル管理記述項, (1) ASSIGN 句のデータ名指定 (25.2.2 file control entry, (1) ASSIGN clause のデータ名 phrase) `lr489a` | 489 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr489a.ebnf) 04-70 | ✔ |
| 25.2.2 ファイル管理記述項, (2) ASSIGN 句の MULTIPLE REEL／UNIT 指定 (25.2.2 file control entry, (2) ASSIGN clause の MULTIPLE REEL／UNIT phrase) `lr489b` | 489 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr489b.ebnf) 04-70 | ✔ |
| 25.2.2 ファイル管理記述項, (3) FILE-LIMIT 句 (25.2.2 file control entry, (3) FILE-LIMIT clause) `lr489c` | 489 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr489c.ebnf) 04-70 | ✔ |
| 25.2.2 ファイル管理記述項, (4) PASSWORD 句 (25.2.2 file control entry, (4) PASSWORD clause) `lr490a` | 490 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr490a.ebnf) 04-70 | ✔ |
| 25.2.2 ファイル管理記述項, (4) PASSWORD 句, its place after RECORD KEY and ALTERNATE RECORD KEY (25.2.2 file control entry, (4) PASSWORD clause, its place after RECORD KEY and ALTERNATE RECORD KEY) `lr490b` | 490 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr490b.ebnf) 04-70 | ✔ |
| 25.2.2 ファイル管理記述項, (5) RESERVE 句の ALTERNATE 指定 (25.2.2 file control entry, (5) RESERVE clause の ALTERNATE phrase) `lr490c` | 490 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr490c.ebnf) 04-70 | ✔ |
| 25.2.2 ファイル管理記述項, (6) TRACK-AREA 句 (25.2.2 file control entry, (6) TRACK-AREA clause) `lr490d` | 490 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr490d.ebnf) 04-70 | ✔ |
| 25.2.2 ファイル管理記述項, (7) SELECT 句の NOT OPTIONAL 指定 (25.2.2 file control entry, (7) SELECT clause の NOT OPTIONAL phrase) `lr491a` | 491 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr491a.ebnf) 04-70 | ✔ |
| 25.2.2 ファイル管理記述項, (8) FILE STATUS 句のデータ名 2 指定 (25.2.2 file control entry, (8) FILE STATUS clause のデータ名 2 phrase) `lr491b` | 491 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr491b.ebnf) 04-70 | ✔ |
| 25.2.3 入出力管理記述項, (1) APPLY WRITE-ONLY 句 (25.2.3 I-O control entry, (1) APPLY WRITE-ONLY clause) `lr491c` | 491 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr491c.ebnf) 04-70 | ✔ |
| 25.2.3 入出力管理記述項, (2) APPLY FORMS-NAME 句 (25.2.3 I-O control entry, (2) APPLY FORMS-NAME clause) `lr492a` | 492 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr492a.ebnf) 04-70 | ✔ |
| 25.2.3 入出力管理記述項, (3) APPLY FILE-SHARE 句 (25.2.3 I-O control entry, (3) APPLY FILE-SHARE clause) `lr492b` | 492 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr492b.ebnf) 04-70 | ✔ |
| 25.2.3 入出力管理記述項, (5) RERUN 句 (25.2.3 I-O control entry, (5) RERUN clause) `lr493a` | 493 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr493a.ebnf) 04-70 | ✔ |
| 25.3.1 ファイル記述項, (1) LABEL RECORD 句のデータ名指定 (25.3.1 file description entry, (1) LABEL RECORD clause のデータ名 phrase) `lr494a` | 494 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr494a.ebnf) 04-70 | ✔ |
| 25.3.1 ファイル記述項, (2) RECORDING MODE 句 (25.3.1 file description entry, (2) RECORDING MODE clause) `lr494b` | 494 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr494b.ebnf) 04-70 | ✔ |
| 25.3.2 データ記述項, (1) OCCURS 句（可変長項目の複数回記述） (25.3.2 data description entry, (1) OCCURS clause （可変長項目の複数回記述）) `lr495a` | 495 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr495a.ebnf) 04-70 | ✔ |
| 25.3.2 データ記述項, (4) 78 定数名の記述 (25.3.2 data description entry, (4) 78 literal 名の記述) `lr497a` | 497 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr497a.ebnf) 04-70 | ✔ |
| 25.3.2 データ記述項, (6) USAGE IS POINTER 句 (25.3.2 data description entry, (6) USAGE IS POINTER clause) `lr497b` | 497 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr497b.ebnf) 04-70 | ✔ |
| 25.3.2 データ記述項, (8) EXTERNAL 句の DYNAMIC 指定 (25.3.2 data description entry, (8) EXTERNAL clause の DYNAMIC phrase) `lr498a` | 498 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr498a.ebnf) 04-70 | ✔ |
| 25.4.3 ポインタ項目の参照, (1) ポインタ比較の条件式 (25.4.3 ポインタ項目の参照, (1) ポインタ比較の condition expression) `lr499a` | 499 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr499a.ebnf) 04-70 | ✔ |
| 25.4.3 ポインタ項目の参照, (2) SET 文 (25.4.3 ポインタ項目の参照, (2) SET statement) `lr500a` | 500 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr500a.ebnf) 04-70 | ✔ |
| 25.4.4 ACCEPT 文の拡張 (25.4.4 ACCEPT statement の拡張) `lr501a` | 501 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr501a.ebnf) 04-70 | ✔ |
| 25.4.5 CALL 文の引数指定の拡張, the part common to 書き方 1 and 2 (25.4.5 CALL statement の引数 phrase の拡張, the part common to format 1 and 2) `lr502a` | 502 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr502a.ebnf) 04-70 | ✔ |
| 25.4.6 CALL 文（下線付き定数の呼び出し）, the part common to 書き方 1 and 2 (25.4.6 CALL statement （下線付き literal の呼び出し）, the part common to format 1 and 2) `lr503a` | 503 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr503a.ebnf) 04-70 | ✔ |
| 25.4.7 DISPLAY 文（機能名を直接指定） (25.4.7 DISPLAY statement （機能名を直接 phrase）) `lr503b` | 503 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr503b.ebnf) 04-70 | ✔ |
| 25.4.8 ENTRY 文 (25.4.8 ENTRY statement) `lr504a` | 504 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr504a.ebnf) 04-70 | ✔ |
| 25.4.9 EXAMINE 文と TALLY 特殊レジスタ (25.4.9 EXAMINE statement と TALLY special register) `lr506a` | 506 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr506a.ebnf) 04-70 | ✔ |
| 25.4.9 EXAMINE 文と TALLY 特殊レジスタ, a figure of the example (25.4.9 EXAMINE statement と TALLY special register, a figure of the example) `lr507a` | 507 | – | – not syntax |
| 25.4.9 EXAMINE 文と TALLY 特殊レジスタ, a figure of the example (25.4.9 EXAMINE statement と TALLY special register, a figure of the example) `lr508a` | 508 | – | – not syntax |
| 25.4.9 EXAMINE 文と TALLY 特殊レジスタ, a figure of the example (25.4.9 EXAMINE statement と TALLY special register, a figure of the example) `lr508b` | 508 | – | – not syntax |
| 25.4.9 EXAMINE 文と TALLY 特殊レジスタ, the table of EXAMINE and the INSPECT it stands for (25.4.9 EXAMINE statement と TALLY special register, the table of EXAMINE and the INSPECT it stands for) `lr508c` | 508 | – | – not syntax |
| 25.4.10 GO TO MORE-LABELS 文 (25.4.10 GO TO MORE-LABELS statement) `lr508d` | 508 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr508d.ebnf) 04-70 | ✔ |
| 25.4.11 MOVE 文（日付と時刻用）, 書き方 1 (25.4.11 MOVE statement （日付と時刻用）, format 1) `lr509a` | 509 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr509a.ebnf) 04-70 | ✔ |
| 25.4.11 MOVE 文（日付と時刻用）, 書き方 2 (25.4.11 MOVE statement （日付と時刻用）, format 2) `lr509b` | 509 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr509b.ebnf) 04-70 | ✔ |
| 25.4.12 CORRESPONDING 指定のある MOVE 文（受け取り側作用対象を複数指定） (25.4.12 CORRESPONDING phrase のある MOVE statement （受け取り側作用対象を複数 phrase）) `lr510a` | 510 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr510a.ebnf) 04-70 | ✔ |
| 25.4.13 RELEASE 文（定数 1 指定） (25.4.13 RELEASE statement （literal 1 phrase）) `lr510b` | 510 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr510b.ebnf) 04-70 | ✔ |
| 25.4.13 RELEASE 文（定数 1 指定）, the MOVE that RELEASE FROM literal stands for (25.4.13 RELEASE statement （literal 1 phrase）, the MOVE that RELEASE FROM literal stands for) `lr511a` | 511 | – | – not syntax |
| 25.4.14 REWRITE 文（定数 1 指定） (25.4.14 REWRITE statement （literal 1 phrase）) `lr511b` | 511 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr511b.ebnf) 04-70 | ✔ |
| 25.4.14 REWRITE 文（定数 1 指定）, the MOVE that REWRITE FROM literal stands for (25.4.14 REWRITE statement （literal 1 phrase）, the MOVE that REWRITE FROM literal stands for) `lr511c` | 511 | – | – not syntax |
| 25.4.15 PERFORM 文の実行範囲の出口の共有, a figure (25.4.15 PERFORM statement の実行範囲の出口の共有, a figure) `lr512a` | 512 | – | – not syntax |
| 25.4.16 TRANSFORM 文 (25.4.16 TRANSFORM statement) `lr512b` | 512 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr512b.ebnf) 04-70 | ✔ |
| 25.4.17 USE 文（GIVING 指定） (25.4.17 USE statement （GIVING phrase）) `lr513a` | 513 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr513a.ebnf) 04-70 | ✔ |
| 25.4.18 USE LABEL 文 (25.4.18 USE LABEL statement) `lr513b` | 513 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr513b.ebnf) 04-70 | ✔ |
| 25.4.19 WRITE 文（印刷制御文字の直接指定，区域外書き出し）, 書き方 1 (25.4.19 WRITE statement （印刷制御 statement 字の直接 phrase ，区域外書き出し）, format 1) `lr514a` | 514 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr514a.ebnf) 04-70 | ✔ |
| 25.4.19 WRITE 文（印刷制御文字の直接指定，区域外書き出し）, 書き方 2 (25.4.19 WRITE statement （印刷制御 statement 字の直接 phrase ，区域外書き出し）, format 2) `lr514b` | 514 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr514b.ebnf) 04-70 | ✔ |
| 25.4.20 WRITE 文（定数 1 指定） (25.4.20 WRITE statement （literal 1 phrase）) `lr516a` | 516 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr516a.ebnf) 04-70 | ✔ |
| 25.4.20 WRITE 文（定数 1 指定）, the MOVE that WRITE FROM literal stands for (25.4.20 WRITE statement （literal 1 phrase）, the MOVE that WRITE FROM literal stands for) `lr516b` | 516 | – | – not syntax |
| 25.5.2 CONVERT-CODE 関数, (1) 一般形式 (25.5.2 CONVERT-CODE function, (1) general format) `lr518a` | 518 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr518a.ebnf) 04-70 | ✔ |
| 25.5.2 CONVERT-CODE 関数, an empty image (25.5.2 CONVERT-CODE function, an empty image) `lr518b` | 518 | – | – not syntax |
| 25.5.3 COUNT-CHAR 関数, (1) 一般形式 (25.5.3 COUNT-CHAR function, (1) general format) `lr519a` | 519 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr519a.ebnf) 04-70 | ✔ |
| 25.5.3 COUNT-CHAR 関数, an example (25.5.3 COUNT-CHAR function, an example) `lr520a` | 520 | – | – not syntax |
| 25.5.3 COUNT-CHAR 関数, an example (25.5.3 COUNT-CHAR function, an example) `lr521a` | 521 | – | – not syntax |
| 25.5.3 COUNT-CHAR 関数, an example (25.5.3 COUNT-CHAR function, an example) `lr521b` | 521 | – | – not syntax |
| 25.5.3 COUNT-CHAR 関数, an example (25.5.3 COUNT-CHAR function, an example) `lr521c` | 521 | – | – not syntax |
| 25.5.3 COUNT-CHAR 関数, an example (25.5.3 COUNT-CHAR function, an example) `lr522a` | 522 | – | – not syntax |
| 25.5.4 DISPLAY-OF 関数, (1) 一般形式 (25.5.4 DISPLAY-OF function, (1) general format) `lr523a` | 523 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr523a.ebnf) 04-70 | ✔ |
| 25.5.4 DISPLAY-OF 関数, an example (25.5.4 DISPLAY-OF function, an example) `lr524a` | 524 | – | – not syntax |
| 25.5.5 LENGTH-OF-SUBSTRING 関数, (1) 一般形式 (25.5.5 LENGTH-OF-SUBSTRING function, (1) general format) `lr524b` | 524 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr524b.ebnf) 04-70 | ✔ |
| 25.5.5 LENGTH-OF-SUBSTRING 関数, an example (25.5.5 LENGTH-OF-SUBSTRING function, an example) `lr526a` | 526 | – | – not syntax |
| 25.5.5 LENGTH-OF-SUBSTRING 関数, an example (25.5.5 LENGTH-OF-SUBSTRING function, an example) `lr526b` | 526 | – | – not syntax |
| 25.5.5 LENGTH-OF-SUBSTRING 関数, an example (25.5.5 LENGTH-OF-SUBSTRING function, an example) `lr527a` | 527 | – | – not syntax |
| 25.5.5 LENGTH-OF-SUBSTRING 関数, an example (25.5.5 LENGTH-OF-SUBSTRING function, an example) `lr527b` | 527 | – | – not syntax |
| 25.5.5 LENGTH-OF-SUBSTRING 関数, an example (25.5.5 LENGTH-OF-SUBSTRING function, an example) `lr527c` | 527 | – | – not syntax |
| 25.5.5 LENGTH-OF-SUBSTRING 関数, an example (25.5.5 LENGTH-OF-SUBSTRING function, an example) `lr527d` | 527 | – | – not syntax |
| 25.5.5 LENGTH-OF-SUBSTRING 関数, an example (25.5.5 LENGTH-OF-SUBSTRING function, an example) `lr527e` | 527 | – | – not syntax |
| 25.5.6 NATIONAL-OF 関数, (1) 一般形式 (25.5.6 NATIONAL-OF function, (1) general format) `lr528a` | 528 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr528a.ebnf) 04-70 | ✔ |
| 25.5.6 NATIONAL-OF 関数, an example (25.5.6 NATIONAL-OF function, an example) `lr530a` | 530 | – | – not syntax |
| 25.5.7 SUBSTRING 関数, (1) 一般形式 (25.5.7 SUBSTRING function, (1) general format) `lr530b` | 530 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr530b.ebnf) 04-70 | ✔ |
| 25.5.7 SUBSTRING 関数, an example (25.5.7 SUBSTRING function, an example) `lr532a` | 532 | – | – not syntax |
| 25.5.7 SUBSTRING 関数, an example (25.5.7 SUBSTRING function, an example) `lr533a` | 533 | – | – not syntax |
| 25.5.7 SUBSTRING 関数, an example (25.5.7 SUBSTRING function, an example) `lr533b` | 533 | – | – not syntax |
| 25.5.7 SUBSTRING 関数, an example (25.5.7 SUBSTRING function, an example) `lr533c` | 533 | – | – not syntax |
| 25.5.7 SUBSTRING 関数, an example (25.5.7 SUBSTRING function, an example) `lr533d` | 533 | – | – not syntax |
| 25.5.7 SUBSTRING 関数, an example (25.5.7 SUBSTRING function, an example) `lr533e` | 533 | – | – not syntax |
| 25.5.7 SUBSTRING 関数, an example (25.5.7 SUBSTRING function, an example) `lr533f` | 533 | – | – not syntax |
| 25.6.2 COMP-X 項目, (4) データ部 (25.6.2 COMP-X 項目, (4) data division) `lr537a` | 537 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr537a.ebnf) 04-70 | ✔ |

## `c3`

Chapter 3. ファイル共用機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

9 of 9 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 3.1.1 ファイル記述項（ファイル共用機能）, 書き方 1 順ファイル (3.1.1 file description entry （ファイル共用機能）, format 1 順ファイル) `lr61a` | 61 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr61a.ebnf) 04-70 | ✔ |
| 3.1.1 ファイル記述項（ファイル共用機能）, 書き方 2 索引ファイル (3.1.1 file description entry （ファイル共用機能）, format 2 索引ファイル) `lr62a` | 62 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr62a.ebnf) 04-70 | ✔ |
| 3.1.1 ファイル記述項（ファイル共用機能）, 書き方 3 相対ファイル (3.1.1 file description entry （ファイル共用機能）, format 3 相対ファイル) `lr62b` | 62 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr62b.ebnf) 04-70 | ✔ |
| 3.1.1 ファイル記述項（ファイル共用機能）, 書き方 4 テキストファイル (3.1.1 file description entry （ファイル共用機能）, format 4 テキストファイル) `lr63a` | 63 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr63a.ebnf) 04-70 | ✔ |
| 3.2.3 OPEN 文（ファイル共用機能）, 書き方 1（順ファイル） (3.2.3 OPEN statement （ファイル共用機能）, format 1（順ファイル）) `lr65a` | 65 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr65a.ebnf) 04-70 | ✔ |
| 3.2.3 OPEN 文（ファイル共用機能）, 書き方 2（相対ファイル，索引ファイル） (3.2.3 OPEN statement （ファイル共用機能）, format 2（相対ファイル，索引ファイル）) `lr65b` | 65 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr65b.ebnf) 04-70 | ✔ |
| 3.2.4 READ 文（ファイル共用機能）, 書き方 1 (3.2.4 READ statement （ファイル共用機能）, format 1) `lr66a` | 66 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr66a.ebnf) 04-70 | ✔ |
| 3.2.4 READ 文（ファイル共用機能）, 書き方 2 (3.2.4 READ statement （ファイル共用機能）, format 2) `lr66b` | 66 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr66b.ebnf) 04-70 | ✔ |
| 3.2.7 UNLOCK 文（ファイル共用機能） (3.2.7 UNLOCK statement （ファイル共用機能）) `lr68a` | 68 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr68a.ebnf) 04-70 | ✔ |

## `c4`

Chapter 4. 索引ファイル機能の拡張, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

8 of 8 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 4.2.1 ファイル管理記述項（FILE-CONTROL）（索引ファイル機能の拡張）, 合成キーを使用する場合 (4.2.1 file control entry （FILE-CONTROL）（索引ファイル機能の拡張）, 合成キーを使用する場合) `lr71a` | 71 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr71a.ebnf) 04-70 | ✔ |
| 4.2.1 ファイル管理記述項（FILE-CONTROL）（索引ファイル機能の拡張）, (1) ALTERNATE RECORD KEY 句 (4.2.1 file control entry （FILE-CONTROL）（索引ファイル機能の拡張）, (1) ALTERNATE RECORD KEY clause) `lr71b` | 71 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr71b.ebnf) 04-70 | ✔ |
| 4.2.1 ファイル管理記述項（FILE-CONTROL）（索引ファイル機能の拡張）, (2) RECORD KEY 句 (4.2.1 file control entry （FILE-CONTROL）（索引ファイル機能の拡張）, (2) RECORD KEY clause) `lr73a` | 73 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr73a.ebnf) 04-70 | ✔ |
| 4.3.1 DATA FORMAT 句（索引ファイル機能の拡張） (4.3.1 DATA FORMAT clause （索引ファイル機能の拡張）) `lr75a` | 75 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr75a.ebnf) 04-70 | ✔ |
| 4.4.1 READ 文（索引ファイル機能の拡張）, 書き方 1 順アクセスの READ 文 (4.4.1 READ statement （索引ファイル機能の拡張）, format 1 順アクセスの READ statement) `lr76a` | 76 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr76a.ebnf) 04-70 | ✔ |
| 4.4.1 READ 文（索引ファイル機能の拡張）, 書き方 2 乱アクセスの READ 文 (4.4.1 READ statement （索引ファイル機能の拡張）, format 2 乱アクセスの READ statement) `lr76b` | 76 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr76b.ebnf) 04-70 | ✔ |
| 4.4.2 START 文（索引ファイル機能の拡張）, 書き方 1 (4.4.2 START statement （索引ファイル機能の拡張）, format 1) `lr80a` | 80 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr80a.ebnf) 04-70 | ✔ (known: 6) |
| 4.4.2 START 文（索引ファイル機能の拡張）, 書き方 2 (4.4.2 START statement （索引ファイル機能の拡張）, format 2) `lr80b` | 80 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr80b.ebnf) 04-70 | ✔ |

## `c5`

Chapter 5. ブール形式データを扱う機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

9 of 9 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 5.4.2 OCCURS 句（ブール形式データを扱う機能） (5.4.2 OCCURS clause （ブール形 expression データを扱う機能）) `lr88a` | 88 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr88a.ebnf) 04-70 | ✔ |
| 5.4.3 PICTURE 句（ブール形式データを扱う機能）, a table of the contents of boolean items (5.4.3 PICTURE clause （ブール形 expression データを扱う機能）, a table of the contents of boolean items) `lr89a` | 89 | – | – not syntax |
| 5.4.4 REDEFINES 句（ブール形式データを扱う機能） (5.4.4 REDEFINES clause （ブール形 expression データを扱う機能）) `lr89b` | 89 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr89b.ebnf) 04-70 | ✔ |
| 5.4.5 RENAMES 句（ブール形式データを扱う機能） (5.4.5 RENAMES clause （ブール形 expression データを扱う機能）) `lr90a` | 90 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr90a.ebnf) 04-70 | ✔ |
| 5.4.7 USAGE 句（ブール形式データを扱う機能）, 例 1 (5.4.7 USAGE clause （ブール形 expression データを扱う機能）, 例 1) `lr92a` | 92 | – | – not syntax |
| 5.4.7 USAGE 句（ブール形式データを扱う機能）, 例 2 (5.4.7 USAGE clause （ブール形 expression データを扱う機能）, 例 2) `lr92b` | 92 | – | – not syntax |
| 5.4.8 VALUE 句（ブール形式データを扱う機能）, 書き方 1 (5.4.8 VALUE clause （ブール形 expression データを扱う機能）, format 1) `lr93a` | 93 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr93a.ebnf) 04-70 | ✔ |
| 5.4.8 VALUE 句（ブール形式データを扱う機能）, 書き方 2 (5.4.8 VALUE clause （ブール形 expression データを扱う機能）, format 2) `lr93b` | 93 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr93b.ebnf) 04-70 | ✔ |
| 5.4.8 VALUE 句（ブール形式データを扱う機能）, an example of 書き方 1 (5.4.8 VALUE clause （ブール形 expression データを扱う機能）, an example of format 1) `lr93c` | 93 | – | – not syntax |
| 5.5.1 文に共通な規則（ブール形式データを扱う機能）, (2)(c) 字類条件 (5.5.1 statement に共通な規則（ブール形 expression データを扱う機能）, (2)(c) class condition) `lr96a` | 96 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr96a.ebnf) 04-70 | ✔ |
| 5.5.2 ブール形式データが書ける文（ブール形式データを扱う機能）, (2) COMPUTE 文 (5.5.2 ブール形 expression データが書ける statement （ブール形 expression データを扱う機能）, (2) COMPUTE statement) `lr96b` | 96 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr96b.ebnf) 04-70 | ✔ |
| 5.5.2 ブール形式データが書ける文（ブール形式データを扱う機能）, an example of COMPUTE (5.5.2 ブール形 expression データが書ける statement （ブール形 expression データを扱う機能）, an example of COMPUTE) `lr97a` | 97 | – | – not syntax |
| 5.5.2 ブール形式データが書ける文（ブール形式データを扱う機能）, (4) EVALUATE 文 (5.5.2 ブール形 expression データが書ける statement （ブール形 expression データを扱う機能）, (4) EVALUATE statement) `lr98a` | 98 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr98a.ebnf) 04-70 | ✔ |
| 5.5.2 ブール形式データが書ける文（ブール形式データを扱う機能）, (5) INITIALIZE 文 (5.5.2 ブール形 expression データが書ける statement （ブール形 expression データを扱う機能）, (5) INITIALIZE statement) `lr99a` | 99 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr99a.ebnf) 04-70 | ✔ |

## `c6`

Chapter 6. 浮動小数点形式データを扱う機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

3 of 3 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 6.7.1 PICTURE 句（浮動小数点形式データを扱う機能） (6.7.1 PICTURE clause （浮動小数点形 expression データを扱う機能）) `lr109a` | 109 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr109a.ebnf) 04-70 | ✔ |
| 6.7.3 USAGE 句（浮動小数点形式データを扱う機能） (6.7.3 USAGE clause （浮動小数点形 expression データを扱う機能）) `lr110a` | 110 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr110a.ebnf) 04-70 | ✔ |
| 6.7.4 VALUE 句（浮動小数点形式データを扱う機能）, (3) 条件名 (6.7.4 VALUE clause （浮動小数点形 expression データを扱う機能）, (3) condition 名) `lr111a` | 111 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr111a.ebnf) 04-70 | ✔ |
| 6.8.2 (5) DISPLAY 文（浮動小数点形式データを扱う機能）, how an infinite value is shown (6.8.2 (5) DISPLAY statement （浮動小数点形 expression データを扱う機能）, how an infinite value is shown) `lr117a` | 117 | – | – not syntax |
| 6.8.2 (5) DISPLAY 文（浮動小数点形式データを扱う機能）, how a NaN is shown (6.8.2 (5) DISPLAY statement （浮動小数点形 expression データを扱う機能）, how a NaN is shown) `lr117b` | 117 | – | – not syntax |

## `c7`

Chapter 7. 報告書作成機能の拡張, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

16 of 16 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 7.1.2 環境部（報告書作成機能の拡張）, (1) 特殊名段落 (7.1.2 environment division （報告書作成機能の拡張）, (1) SPECIAL-NAMES paragraph) `lr122a` | 122 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr122a.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張） (7.1.3 data division （報告書作成機能の拡張）) `lr122b` | 122 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr122b.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (1) ファイル記述項 (7.1.3 data division （報告書作成機能の拡張）, (1) file description entry) `lr123a` | 123 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr123a.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (3) 報告書記述項 (7.1.3 data division （報告書作成機能の拡張）, (3) 報告書記述項) `lr124a` | 124 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr124a.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (4) CODE 句 (7.1.3 data division （報告書作成機能の拡張）, (4) CODE clause) `lr124b` | 124 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr124b.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (5) CONTROL 句 (7.1.3 data division （報告書作成機能の拡張）, (5) CONTROL clause) `lr124c` | 124 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr124c.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (6) PAGE LIMIT 句 (7.1.3 data division （報告書作成機能の拡張）, (6) PAGE LIMIT clause) `lr125a` | 125 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr125a.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (7) 報告集団記述項, 書き方 1 (7.1.3 data division （報告書作成機能の拡張）, (7) report group description entry, format 1) `lr125b` | 125 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr125b.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (7) 報告集団記述項, 書き方 2 (7.1.3 data division （報告書作成機能の拡張）, (7) report group description entry, format 2) `lr125c` | 125 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr125c.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (7) 報告集団記述項, 書き方 3 (7.1.3 data division （報告書作成機能の拡張）, (7) report group description entry, format 3) `lr126a` | 126 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr126a.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (7) 報告集団記述項, 書き方 4 (7.1.3 data division （報告書作成機能の拡張）, (7) report group description entry, format 4) `lr126b` | 126 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr126b.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (7) 報告集団記述項, the whole report group (7.1.3 data division （報告書作成機能の拡張）, (7) report group description entry, the whole report group) `lr126c` | 126 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr126c.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (8) LINE NUMBER 句 (7.1.3 data division （報告書作成機能の拡張）, (8) LINE NUMBER clause) `lr127a` | 127 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr127a.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (10) RESET 句 (7.1.3 data division （報告書作成機能の拡張）, (10) RESET clause) `lr129a` | 129 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr129a.ebnf) 04-70 | ✔ |
| 7.1.3 データ部（報告書作成機能の拡張）, (12) SUM 句 (7.1.3 data division （報告書作成機能の拡張）, (12) SUM clause) `lr129b` | 129 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr129b.ebnf) 04-70 | ✔ |
| 7.1.4 手続き部（報告書作成機能の拡張）, USE BEFORE REPORTING 文 (7.1.4 procedure division （報告書作成機能の拡張）, USE BEFORE REPORTING statement) `lr135a` | 135 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr135a.ebnf) 04-70 | ✔ |

## `c8`

Chapter 8. データコミュニケーション機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

8 of 8 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 8.2 データ部（データコミュニケーション機能） (8.2 data division （データコミュニケーション機能）) `lr140a` | 140 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr140a.ebnf) 04-70 | ✔ |
| 8.2.1 通信記述項（CD）（データコミュニケーション機能） (8.2.1 communication description entry （CD）（データコミュニケーション機能）) `lr141a` | 141 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr141a.ebnf) 04-70 | ✔ |
| 8.3.1 COMMIT 文（データコミュニケーション機能） (8.3.1 COMMIT statement （データコミュニケーション機能）) `lr143a` | 143 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr143a.ebnf) 04-70 | ✔ |
| 8.3.2 DISABLE 文（データコミュニケーション機能） (8.3.2 DISABLE statement （データコミュニケーション機能）) `lr143b` | 143 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr143b.ebnf) 04-70 | ✔ |
| 8.3.3 ENABLE 文（データコミュニケーション機能） (8.3.3 ENABLE statement （データコミュニケーション機能）) `lr144a` | 144 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr144a.ebnf) 04-70 | ✔ |
| 8.3.4 RECEIVE 文（データコミュニケーション機能） (8.3.4 RECEIVE statement （データコミュニケーション機能）) `lr144b` | 144 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr144b.ebnf) 04-70 | ✔ |
| 8.3.5 ROLLBACK 文（データコミュニケーション機能） (8.3.5 ROLLBACK statement （データコミュニケーション機能）) `lr145a` | 145 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr145a.ebnf) 04-70 | ✔ |
| 8.3.6 SEND 文（データコミュニケーション機能） (8.3.6 SEND statement （データコミュニケーション機能）) `lr145b` | 145 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr145b.ebnf) 04-70 | ✔ |

## `c9`

Chapter 9. データベースアクセス機能, COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60)

46 of 46 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 9.2 埋め込み SQL 文（データベースアクセス機能） (9.2 埋め込み SQL statement （データベースアクセス機能）) `lr148a` | 148 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr148a.ebnf) 04-70 | ✔ |
| 9.3.2 全般規則（データベースアクセス機能）, the qualification of a table name and a procedure name `lr151a` | 151 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr151a.ebnf) 04-70 | ✔ |
| 9.4 データ部（埋め込み SQL 宣言節）（データベースアクセス機能） (9.4 data division （埋め込み SQL 宣言 section）（データベースアクセス機能）) `lr155a` | 155 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr155a.ebnf) 04-70 | ✔ |
| 9.4.1 SQLCODE `lr156a` | 156 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr156a.ebnf) 04-70 | ✔ |
| 9.4.3 標識変数（データベースアクセス機能） `lr159a` | 159 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr159a.ebnf) 04-70 | ✔ |
| 9.5.1 値指定と相手指定（データベースアクセス機能）, 値指定 (9.5.1 値 phrase と相手 phrase （データベースアクセス機能）, 値 phrase) `lr161a` | 161 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr161a.ebnf) 04-70 | ✔ |
| 9.5.1 値指定と相手指定（データベースアクセス機能）, 相手指定 (9.5.1 値 phrase と相手 phrase （データベースアクセス機能）, 相手 phrase) `lr161b` | 161 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr161b.ebnf) 04-70 | ✔ |
| 9.5.2 列指定（データベースアクセス機能） (9.5.2 列 phrase （データベースアクセス機能）) `lr161c` | 161 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr161c.ebnf) 04-70 | ✔ |
| 9.5.3 集合関数指定（データベースアクセス機能） (9.5.3 集合 function phrase （データベースアクセス機能）) `lr162a` | 162 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr162a.ebnf) 04-70 | ✔ |
| 9.5.4 値式（データベースアクセス機能） (9.5.4 値 expression （データベースアクセス機能）) `lr163a` | 163 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr163a.ebnf) 04-70 | ✔ |
| 9.5.6 比較述語（データベースアクセス機能） `lr164a` | 164 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr164a.ebnf) 04-70 | ✔ |
| 9.5.7 BETWEEN 述語（データベースアクセス機能） `lr164b` | 164 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr164b.ebnf) 04-70 | ✔ |
| 9.5.8 IN 述語（データベースアクセス機能） `lr165a` | 165 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr165a.ebnf) 04-70 | ✔ (known: 2) |
| 9.5.9 LIKE 述語（データベースアクセス機能） `lr165b` | 165 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr165b.ebnf) 04-70 | ✔ |
| 9.5.10 NULL 述語（データベースアクセス機能）, a format set as text `lr166t1` | 166 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr166t1.ebnf) 04-70 | ✔ |
| 9.5.11 限定述語（データベースアクセス機能） `lr167a` | 167 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr167a.ebnf) 04-70 | ✔ |
| 9.5.13 探索条件（データベースアクセス機能） (9.5.13 探索 condition （データベースアクセス機能）) `lr167b` | 167 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr167b.ebnf) 04-70 | ✔ |
| 9.5.12 EXISTS 述語（データベースアクセス機能）, a format set as text `lr167t1` | 167 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr167t1.ebnf) 04-70 | ✔ |
| 9.5.14 表式（データベースアクセス機能）, a format set as text (9.5.14 表 expression （データベースアクセス機能）, a format set as text) `lr168t1` | 168 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr168t1.ebnf) 04-70 | ✔ |
| 9.5.15 副問い合わせ（データベースアクセス機能） `lr169a` | 169 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr169a.ebnf) 04-70 | ✔ |
| 9.5.16 問い合わせ指定（データベースアクセス機能） (9.5.16 問い合わせ phrase （データベースアクセス機能）) `lr170a` | 170 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr170a.ebnf) 04-70 | ✔ |
| 9.5.17 問い合わせ式（データベースアクセス機能） (9.5.17 問い合わせ expression （データベースアクセス機能）) `lr170b` | 170 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr170b.ebnf) 04-70 | ✔ |
| 9.6.1 WHENEVER（埋め込み例外宣言）文（データベースアクセス機能） (9.6.1 WHENEVER（埋め込み例外宣言） statement （データベースアクセス機能）) `lr171a` | 171 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr171a.ebnf) 04-70 | ✔ |
| 9.6.1 WHENEVER（埋め込み例外宣言）文（データベースアクセス機能）, an example of the scope of WHENEVER (9.6.1 WHENEVER（埋め込み例外宣言） statement （データベースアクセス機能）, an example of the scope of WHENEVER) `lr172a` | 172 | – | – not syntax |
| 9.6.2 DECLARE CURSOR（カーソル宣言）文（データベースアクセス機能）, 書き方 1 静的 (9.6.2 DECLARE CURSOR（カーソル宣言） statement （データベースアクセス機能）, format 1 静的) `lr173a` | 173 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr173a.ebnf) 04-70 | ✔ |
| 9.6.2 DECLARE CURSOR（カーソル宣言）文（データベースアクセス機能）, 書き方 2 動的, set as text (9.6.2 DECLARE CURSOR（カーソル宣言） statement （データベースアクセス機能）, format 2 動的, set as text) `lr173t1` | 173 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr173t1.ebnf) 04-70 | ✔ |
| 9.7.3 CONNECT 文（データベースアクセス機能）, 書き方 1 (9.7.3 CONNECT statement （データベースアクセス機能）, format 1) `lr176a` | 176 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr176a.ebnf) 04-70 | ✔ |
| 9.7.3 CONNECT 文（データベースアクセス機能）, 書き方 2 (9.7.3 CONNECT statement （データベースアクセス機能）, format 2) `lr176b` | 176 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr176b.ebnf) 04-70 | ✔ |
| 9.7.4 DISCONNECT 文（データベースアクセス機能） (9.7.4 DISCONNECT statement （データベースアクセス機能）) `lr177a` | 177 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr177a.ebnf) 04-70 | ✔ |
| 9.7.5 SET CONNECTION 文（データベースアクセス機能） (9.7.5 SET CONNECTION statement （データベースアクセス機能）) `lr178a` | 178 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr178a.ebnf) 04-70 | ✔ |
| 9.7.6 COMMIT 文（データベースアクセス機能）, a format set as text (9.7.6 COMMIT statement （データベースアクセス機能）, a format set as text) `lr178t1` | 178 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr178t1.ebnf) 04-70 | ✔ |
| 9.7.7 ROLLBACK 文（データベースアクセス機能）, a format set as text (9.7.7 ROLLBACK statement （データベースアクセス機能）, a format set as text) `lr179t1` | 179 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr179t1.ebnf) 04-70 | ✔ |
| 9.8.2 SELECT 文（単一行）（データベースアクセス機能） (9.8.2 SELECT statement （単一行）（データベースアクセス機能）) `lr181a` | 181 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr181a.ebnf) 04-70 | ✔ |
| 9.8.3 INSERT 文（データベースアクセス機能） (9.8.3 INSERT statement （データベースアクセス機能）) `lr182a` | 182 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr182a.ebnf) 04-70 | ✔ |
| 9.8.4 DELETE 文（データベースアクセス機能）, 書き方 1 探索, set as text (9.8.4 DELETE statement （データベースアクセス機能）, format 1 探索, set as text) `lr182t1` | 182 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr182t1.ebnf) 04-70 | ✔ |
| 9.8.4 DELETE 文（データベースアクセス機能）, 書き方 2 位置づけ, set as text (9.8.4 DELETE statement （データベースアクセス機能）, format 2 位置づけ, set as text) `lr182t2` | 182 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr182t2.ebnf) 04-70 | ✔ |
| 9.8.5 UPDATE 文（データベースアクセス機能）, 書き方 1 探索 (9.8.5 UPDATE statement （データベースアクセス機能）, format 1 探索) `lr183a` | 183 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr183a.ebnf) 04-70 | ✔ |
| 9.8.5 UPDATE 文（データベースアクセス機能）, 書き方 2 位置づけ (9.8.5 UPDATE statement （データベースアクセス機能）, format 2 位置づけ) `lr183b` | 183 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr183b.ebnf) 04-70 | ✔ |
| 9.8.6 OPEN 文（データベースアクセス機能）, 書き方 1 静的, set as text (9.8.6 OPEN statement （データベースアクセス機能）, format 1 静的, set as text) `lr184t1` | 184 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr184t1.ebnf) 04-70 | ✔ |
| 9.8.6 OPEN 文（データベースアクセス機能）, 書き方 2 動的, set as text (9.8.6 OPEN statement （データベースアクセス機能）, format 2 動的, set as text) `lr184t2` | 184 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr184t2.ebnf) 04-70 | ✔ |
| 9.8.7 FETCH 文（データベースアクセス機能）, set as text (9.8.7 FETCH statement （データベースアクセス機能）, set as text) `lr184t3` | 184 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr184t3.ebnf) 04-70 | ✔ |
| 9.8.8 CLOSE 文（データベースアクセス機能）, set as text (9.8.8 CLOSE statement （データベースアクセス機能）, set as text) `lr185t1` | 185 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr185t1.ebnf) 04-70 | ✔ |
| 9.8.9 CALL 文（データベースアクセス機能）, set as text (9.8.9 CALL statement （データベースアクセス機能）, set as text) `lr185t2` | 185 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr185t2.ebnf) 04-70 | ✔ |
| 9.8.10 EXECUTE IMMEDIATE 文（データベースアクセス機能） (9.8.10 EXECUTE IMMEDIATE statement （データベースアクセス機能）) `lr186a` | 186 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr186a.ebnf) 04-70 | ✔ |
| 9.8.11 PREPARE 文（データベースアクセス機能） (9.8.11 PREPARE statement （データベースアクセス機能）) `lr186b` | 186 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr186b.ebnf) 04-70 | ✔ |
| 9.8.13 EXECUTE 文（データベースアクセス機能） (9.8.13 EXECUTE statement （データベースアクセス機能）) `lr187a` | 187 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr187a.ebnf) 04-70 | ✔ |
| 9.8.12 DEALLOCATE PREPARE 文（データベースアクセス機能）, set as text (9.8.12 DEALLOCATE PREPARE statement （データベースアクセス機能）, set as text) `lr187t1` | 187 | [spec](../../../crates/cobaltite-parser/tests/diagrams/hitachi/lr187t1.ebnf) 04-70 | ✔ |

Made by the test `syntax_diagram_overview_is_current` of `crates/cobaltite-parser/tests/diagrams.rs`; do not edit it by hand: `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`.
