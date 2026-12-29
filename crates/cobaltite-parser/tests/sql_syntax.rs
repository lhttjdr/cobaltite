//! Common Oracle SQL in EXEC SQL: the statements and expressions which Pro*COBOL programs use, by
//! the syntax diagrams of the SQL Language Reference 23ai (reference/oracle/sql-language-reference-23.pdf).
//! Each case names the diagram or statement of that reference which has its syntax; the tests of
//! the versions of the forms are in dialects.rs (versions_of_pro_cobol, oracle_sql_of_pro_cobol).
//! The cases were checked on 2026-12-21 as a survey: the grammar must understand all of them.

use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::grammar::Grammars;
use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, ParseResults, ParserConfig, SourceFormat};

thread_local! {
    static GRAMMARS: Arc<Grammars> = Arc::new(cobaltite_grammars::build_grammars().0);
}

fn free(source: &str) -> ParseResults {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_string(source))
}

fn words(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn skipped(t: &Rc<Tree>, out: &mut Vec<String>) {
    if (t.is_water() || t.is_node_named("unknown") || t.is_node_named("water")) && !t.program_text().trim().is_empty() {
        out.push(words(&t.program_text()));
        return;
    }
    t.children().iter().for_each(|c| skipped(c, out));
}

fn problems(sql: &str) -> Vec<String> {
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    EXEC SQL {sql} END-EXEC.\n    STOP RUN.\n");
    let r = free(&source);
    let mut found: Vec<String> = r.errors.iter().chain(&r.warnings).map(|m| m.to_string()).collect();
    if !r.valid {
        found.push("not valid".into());
    }
    if let Some(t) = &r.tree {
        let mut s = Vec::new();
        skipped(t, &mut s);
        found.extend(s.iter().map(|s| format!("skipped: {s}")));
    }
    found
}

/// Each case: what it is, the SQL of the statement, and the section or diagram of the SQL Language
/// Reference 23ai (chapter 19 is SELECT, chapter 15 the statements CREATE to DROP, chapter 2 the data
/// types and literals, chapter 3 pseudocolumns).
const CASES: &[(&str, &str, &str)] = &[
    // SELECT
    ("select", "SELECT A, B FROM T WHERE C = 1", "SELECT"),
    ("select distinct", "SELECT DISTINCT A FROM T", "SELECT"),
    ("select all", "SELECT ALL A FROM T", "SELECT"),
    ("select star qualified", "SELECT T.*, U.A FROM T, U WHERE T.K = U.K", "SELECT"),
    ("select no from", "SELECT 1 INTO :X", "SELECT without FROM"),
    ("with", "WITH Q AS (SELECT A FROM T) SELECT A INTO :X FROM Q", "subquery_factoring_clause"),
    ("with two", "WITH Q AS (SELECT A FROM T), R (B) AS (SELECT B FROM U) SELECT Q.A INTO :X FROM Q, R", "subquery_factoring_clause"),
    ("with recursive", "WITH Q (N) AS (SELECT 1 FROM DUAL UNION ALL SELECT N + 1 FROM Q WHERE N < 5) SELECT N INTO :X FROM Q", "subquery_factoring_clause"),
    ("join inner", "SELECT A INTO :X FROM T JOIN U ON T.K = U.K", "join_clause"),
    ("join inner explicit", "SELECT A INTO :X FROM T INNER JOIN U ON T.K = U.K", "join_clause"),
    ("join left", "SELECT A INTO :X FROM T LEFT JOIN U ON T.K = U.K", "join_clause"),
    ("join left outer", "SELECT A INTO :X FROM T LEFT OUTER JOIN U ON T.K = U.K", "join_clause"),
    ("join right outer", "SELECT A INTO :X FROM T RIGHT OUTER JOIN U ON T.K = U.K", "join_clause"),
    ("join full outer", "SELECT A INTO :X FROM T FULL OUTER JOIN U ON T.K = U.K", "join_clause"),
    ("join cross", "SELECT A INTO :X FROM T CROSS JOIN U", "join_clause"),
    ("join natural", "SELECT A INTO :X FROM T NATURAL JOIN U", "join_clause"),
    ("join using", "SELECT A INTO :X FROM T JOIN U USING (K)", "join_clause"),
    ("join three", "SELECT A INTO :X FROM T JOIN U ON T.K = U.K LEFT JOIN V ON U.J = V.J", "join_clause"),
    ("join parenthesised", "SELECT A INTO :X FROM T JOIN (U JOIN V ON U.J = V.J) ON T.K = U.K", "join_clause"),
    ("join parenthesised start", "SELECT A INTO :X FROM (T JOIN U ON T.K = U.K)", "join_clause"),
    ("join parenthesised name", "SELECT A INTO :X FROM (T)", "join_clause"),
    ("join parenthesised alias", "SELECT A INTO :X FROM (T JOIN U ON T.K = U.K) Q", "join_clause"),
    ("join parenthesised comma", "SELECT A INTO :X FROM T, (U JOIN V ON U.J = V.J)", "join_clause"),
    ("join parenthesised simple", "SELECT A INTO :X FROM T JOIN (U JOIN V ON U.J = V.J) ON (T.K = U.K)", "join_clause"),
    ("subquery scalar", "SELECT (SELECT MAX(B) FROM U WHERE U.K = T.K) INTO :X FROM T", "Scalar Subquery Expressions"),
    ("subquery exists", "SELECT A INTO :X FROM T WHERE EXISTS (SELECT 1 FROM U WHERE U.K = T.K)", "EXISTS Condition"),
    ("subquery not exists", "SELECT A INTO :X FROM T WHERE NOT EXISTS (SELECT 1 FROM U WHERE U.K = T.K)", "EXISTS Condition"),
    ("subquery in", "SELECT A INTO :X FROM T WHERE K IN (SELECT K FROM U)", "IN Condition"),
    ("subquery not in", "SELECT A INTO :X FROM T WHERE K NOT IN (1, 2, 3)", "IN Condition"),
    ("subquery any", "SELECT A INTO :X FROM T WHERE K > ANY (SELECT K FROM U)", "ANY, SOME, ALL Comparison Conditions"),
    ("subquery all", "SELECT A INTO :X FROM T WHERE K >= ALL (SELECT K FROM U)", "ANY, SOME, ALL Comparison Conditions"),
    ("subquery inline view", "SELECT A INTO :X FROM (SELECT A FROM T) Q", "SELECT"),
    ("subquery correlated in select", "SELECT A, (SELECT COUNT(*) FROM U WHERE U.K = T.K) C INTO :X FROM T", "Scalar Subquery Expressions"),
    ("analytic row_number", "SELECT ROW_NUMBER() OVER (PARTITION BY A ORDER BY B) INTO :X FROM T", "Analytic Functions"),
    ("analytic rank", "SELECT RANK() OVER (ORDER BY A DESC NULLS LAST) INTO :X FROM T", "Analytic Functions"),
    ("analytic dense_rank", "SELECT DENSE_RANK() OVER (PARTITION BY C ORDER BY A) INTO :X FROM T", "Analytic Functions"),
    ("analytic sum rows", "SELECT SUM(B) OVER (PARTITION BY A ORDER BY C ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) INTO :X FROM T", "Analytic Functions"),
    ("analytic range", "SELECT SUM(B) OVER (ORDER BY C RANGE BETWEEN INTERVAL '1' DAY PRECEDING AND CURRENT ROW) INTO :X FROM T", "Analytic Functions"),
    ("analytic lag lead", "SELECT LAG(B, 1, 0) OVER (ORDER BY A), LEAD(B) OVER (ORDER BY A) INTO :X FROM T", "LAG"),
    ("analytic first_value", "SELECT FIRST_VALUE(B) OVER (PARTITION BY A ORDER BY C) INTO :X FROM T", "FIRST_VALUE"),
    ("analytic listagg", "SELECT LISTAGG(A, ',') WITHIN GROUP (ORDER BY A) INTO :X FROM T", "LISTAGG"),
    ("analytic ratio_to_report", "SELECT RATIO_TO_REPORT(B) OVER () INTO :X FROM T", "RATIO_TO_REPORT"),
    ("keep dense rank", "SELECT MAX(B) KEEP (DENSE_RANK FIRST ORDER BY C) INTO :X FROM T", "FIRST"),
    ("window clause", "SELECT SUM(B) OVER W INTO :X FROM T WINDOW W AS (PARTITION BY A ORDER BY C)", "SELECT"),
    ("connect by", "SELECT LEVEL, A INTO :X FROM T CONNECT BY PRIOR ID = PID START WITH PID IS NULL", "Hierarchical Queries"),
    ("connect by order", "SELECT A INTO :X FROM T START WITH PID IS NULL CONNECT BY NOCYCLE PRIOR ID = PID", "Hierarchical Queries"),
    ("connect by root", "SELECT CONNECT_BY_ROOT A, CONNECT_BY_ISLEAF INTO :X FROM T CONNECT BY PRIOR ID = PID", "CONNECT_BY_ROOT"),
    ("model", "SELECT A INTO :X FROM T MODEL DIMENSION BY (A) MEASURES (B) RULES (B[1] = 0)", "SELECT"),
    ("pivot", "SELECT * FROM T PIVOT (SUM(B) FOR C IN ('A' AS A1, 'B' AS B1))", "PIVOT"),
    ("unpivot", "SELECT * FROM T UNPIVOT (B FOR C IN (D, E))", "UNPIVOT"),
    ("fetch first", "SELECT A INTO :X FROM T ORDER BY A FETCH FIRST 5 ROWS ONLY", "SELECT"),
    ("offset fetch", "SELECT A INTO :X FROM T ORDER BY A OFFSET 2 ROWS FETCH NEXT 5 ROWS ONLY", "SELECT"),
    ("fetch percent ties", "SELECT A INTO :X FROM T ORDER BY A FETCH FIRST 10 PERCENT ROWS WITH TIES", "SELECT"),
    ("order nulls", "SELECT A INTO :X FROM T ORDER BY A ASC NULLS FIRST, B DESC NULLS LAST", "SELECT"),
    ("order position alias", "SELECT A, B INTO :X FROM T ORDER BY 1, B", "SELECT"),
    ("for update", "SELECT A INTO :X FROM T WHERE K = 1 FOR UPDATE", "SELECT FOR UPDATE"),
    ("for update of nowait", "SELECT A INTO :X FROM T FOR UPDATE OF B NOWAIT", "SELECT FOR UPDATE"),
    ("for update wait", "SELECT A INTO :X FROM T FOR UPDATE WAIT 5", "SELECT FOR UPDATE"),
    ("for update skip locked", "SELECT A INTO :X FROM T FOR UPDATE SKIP LOCKED", "SELECT FOR UPDATE"),
    ("group by having", "SELECT A, COUNT(*) INTO :X FROM T GROUP BY A HAVING COUNT(*) > 1", "SELECT"),
    ("group by rollup", "SELECT A, SUM(B) INTO :X FROM T GROUP BY ROLLUP (A, C)", "GROUP BY"),
    ("group by cube", "SELECT A, SUM(B) INTO :X FROM T GROUP BY CUBE (A, C)", "GROUP BY"),
    ("grouping sets", "SELECT A, SUM(B) INTO :X FROM T GROUP BY GROUPING SETS ((A), ())", "GROUP BY"),
    ("grouping function", "SELECT GROUPING(A) INTO :X FROM T GROUP BY ROLLUP (A)", "GROUPING"),
    ("set union", "SELECT A INTO :X FROM T UNION SELECT B FROM U", "The UNION Operator"),
    ("set union all", "SELECT A INTO :X FROM T UNION ALL SELECT B FROM U ORDER BY 1", "The UNION Operator"),
    ("set intersect", "SELECT A INTO :X FROM T INTERSECT SELECT B FROM U", "The INTERSECT Operator"),
    ("set minus", "SELECT A INTO :X FROM T MINUS SELECT B FROM U", "The MINUS Operator"),
    ("hint comment", "SELECT /*+ FIRST_ROWS(10) */ A INTO :X FROM T", "Comments"),
    ("alias as", "SELECT A AS X, B Y INTO :X FROM T Q", "SELECT"),
    ("table sample", "SELECT A INTO :X FROM T SAMPLE (10)", "SAMPLE Clause"),
    ("flashback as of", "SELECT A INTO :X FROM T AS OF TIMESTAMP SYSDATE - 1", "Flashback Query"),
    ("partition query", "SELECT A INTO :X FROM T PARTITION (P1)", "SELECT"),
    ("outer join +", "SELECT A INTO :X FROM T, U WHERE T.K = U.K (+)", "Joins"),
    // The tables of FROM, each in a statement with a host variable.
    ("lateral", "SELECT V.B INTO :X FROM T A, LATERAL (SELECT U.B FROM U WHERE U.K = A.K AND U.C = :Y) V", "LATERAL"),
    ("lateral join", "SELECT V.B INTO :X FROM T A LEFT OUTER JOIN LATERAL (SELECT U.B FROM U WHERE U.K = A.K) V ON V.B = :Y", "LATERAL"),
    ("cross apply", "SELECT V.B INTO :X FROM T CROSS APPLY (SELECT U.B FROM U WHERE U.K = T.K AND U.C = :Y) V", "cross_outer_apply_clause"),
    ("outer apply alias", "SELECT V.B INTO :X FROM T A OUTER APPLY (SELECT U.B FROM U WHERE U.K = A.K AND U.C = :Y) V WHERE A.C = :Y", "cross_outer_apply_clause"),
    ("apply after on", "SELECT V.B INTO :X FROM T A JOIN U ON U.K = A.K OUTER APPLY TABLE(F(A.K, :Y)) V", "cross_outer_apply_clause"),
    ("apply function", "SELECT V.B INTO :X FROM T A CROSS APPLY F(A.K, :Y) V", "cross_outer_apply_clause"),
    ("join natural alias", "SELECT A.C INTO :X FROM T A NATURAL JOIN U B WHERE B.C = :Y", "join_clause"),
    ("join natural inner", "SELECT A INTO :X FROM T NATURAL INNER JOIN (SELECT K FROM U WHERE C = :Y) B", "join_clause"),
    ("join natural outer", "SELECT A.C INTO :X FROM T A NATURAL LEFT OUTER JOIN U NATURAL FULL JOIN V WHERE A.C = :Y", "join_clause"),
    ("join natural after on", "SELECT A INTO :X FROM T JOIN U ON T.K = :Y NATURAL JOIN V", "join_clause"),
    ("join partitioned", "SELECT A INTO :X FROM T A PARTITION BY (A.C) RIGHT OUTER JOIN U ON A.K = U.K AND U.C = :Y", "outer_join_clause"),
    ("table function", "SELECT COLUMN_VALUE INTO :X FROM TABLE(F(:Y))", "table_collection_expression"),
    ("table column outer", "SELECT A.C INTO :X FROM T A, TABLE(A.L) (+) B WHERE A.C = :Y", "table_collection_expression"),
    ("table query", "SELECT B.C INTO :X FROM TABLE(SELECT L FROM T WHERE K = :Y) B", "table_collection_expression"),
    ("the query", "SELECT B.C INTO :X FROM THE (SELECT L FROM T WHERE K = :Y) B", "table_collection_expression"),
    ("function without table", "SELECT B.C INTO :X FROM PKG.F(:Y) B", "table_collection_expression"),
    ("only", "SELECT A.C INTO :X FROM ONLY (V) A JOIN U ON A.K = :Y", "table_reference"),
    ("partition for", "SELECT A INTO :X FROM T PARTITION FOR (DATE '2020-01-01') A JOIN U ON A.K = :Y", "partition_extension_clause"),
    ("partition sample", "SELECT A INTO :X FROM T PARTITION (P1) SAMPLE (10) A JOIN U ON A.K = :Y", "query_table_expression"),
    ("flashback period", "SELECT A INTO :X FROM T AS OF PERIOD FOR VT :Y", "flashback_query_clause"),
    ("versions period", "SELECT A INTO :X FROM T VERSIONS PERIOD FOR VT BETWEEN :Y AND MAXVALUE", "flashback_query_clause"),
    ("pivot names", "SELECT * FROM (SELECT C, D, B FROM T WHERE K = :Y) PIVOT (SUM(B) AS S, COUNT(*) N FOR (C, D) IN ((1, :Y) AS A, (2, 2) B))", "pivot_clause"),
    ("pivot xml", "SELECT * FROM T PIVOT XML (SUM(B) FOR C IN (SELECT C FROM U WHERE K = :Y))", "pivot_clause"),
    ("pivot xml any", "SELECT * FROM T PIVOT XML (SUM(B) FOR C IN (ANY)) A JOIN U ON U.K = :Y", "pivot_clause"),
    ("unpivot literals", "SELECT * FROM T UNPIVOT INCLUDE NULLS ((A, B) FOR C IN ((D, E) AS ('d', 1), (F, G) AS 'f')) Q JOIN U ON U.K = :Y", "unpivot_clause"),
    ("values table", "SELECT V.B INTO :X FROM (VALUES (1, :Y), (2, 'b')) V (A, B) WHERE V.A = 1", "values_clause"),
    ("xmltable", "SELECT X.B INTO :X FROM T, XMLTABLE(XMLNAMESPACES(DEFAULT 'u'), '/a' PASSING BY VALUE T.D, :Y AS \"y\" COLUMNS N FOR ORDINALITY, B NUMBER PATH 'b' DEFAULT :Y, C VARCHAR2(10) PATH 'c') X", "XMLTABLE"),
    ("containers", "SELECT C.A INTO :X FROM CONTAINERS(T) C JOIN U ON U.K = :Y", "containers_clause"),
    // A query which begins with WITH, in parentheses and after INSERT, and what its queries can have.
    ("with in from", "SELECT V.B INTO :X FROM (WITH Q AS (SELECT B FROM U WHERE C = :Y) SELECT B FROM Q WHERE B > :Y) V", "with_clause"),
    ("with in exists", "SELECT A INTO :X FROM T WHERE EXISTS (WITH Q AS (SELECT B FROM U WHERE U.K = T.K) SELECT 1 FROM Q WHERE B = :Y) AND A > 1", "with_clause"),
    ("with in in", "SELECT A INTO :X FROM T WHERE A IN (WITH Q AS (SELECT B FROM U) SELECT B FROM Q WHERE B = :Y) AND A > 1", "with_clause"),
    ("with in list", "SELECT A, (WITH Q AS (SELECT B FROM U) SELECT MAX(B) FROM Q WHERE B < :Y) M INTO :X, :Y FROM T", "with_clause"),
    ("with in with", "WITH Q AS (WITH R AS (SELECT B FROM U WHERE C = :Y) SELECT B FROM R) SELECT B INTO :X FROM Q", "with_clause"),
    ("with in update", "UPDATE T SET A = (WITH Q AS (SELECT B FROM U WHERE C = :Y) SELECT MAX(B) FROM Q) WHERE K = :Y", "with_clause"),
    ("with values", "WITH Q (A, B) AS (VALUES (1, :Y), (2, 'b')) SELECT B INTO :X FROM Q", "values_clause"),
    ("with search cycle", "WITH Q (A, B) AS (SELECT K, 1 FROM T WHERE K = :Y UNION ALL SELECT T.K, Q.B + 1 FROM T, Q WHERE T.P = Q.A) SEARCH DEPTH FIRST BY A DESC NULLS LAST, B SET O CYCLE A SET C TO 'Y' DEFAULT 'N' SELECT A INTO :X FROM Q WHERE O = :Y", "search_clause"),
    ("insert with", "INSERT INTO T (A) WITH Q AS (SELECT B FROM U WHERE C = :Y) SELECT B FROM Q", "with_clause"),
    ("insert with in parentheses", "INSERT INTO T (WITH Q AS (SELECT B FROM U WHERE C = :Y) SELECT B FROM Q)", "with_clause"),
    ("insert all with", "INSERT ALL INTO T (A) VALUES (B) INTO V (A) VALUES (B) WITH Q AS (SELECT B FROM U WHERE C = :Y) SELECT B FROM Q", "with_clause"),
    // MATCH_RECOGNIZE: "Row Pattern Matching: Example" of SELECT, and each part of row_pattern_clause.
    ("match recognize", "DECLARE C CURSOR FOR SELECT * FROM TICKER MATCH_RECOGNIZE (PARTITION BY SYMBOL ORDER BY TSTAMP MEASURES STRT.TSTAMP AS START_TSTAMP, LAST(DOWN.TSTAMP) AS BOTTOM_TSTAMP, LAST(UP.TSTAMP) AS END_TSTAMP ONE ROW PER MATCH AFTER MATCH SKIP TO LAST UP PATTERN (STRT DOWN+ UP+) DEFINE DOWN AS DOWN.PRICE < PREV(DOWN.PRICE), UP AS UP.PRICE > PREV(UP.PRICE)) MR WHERE MR.SYMBOL = :Y ORDER BY MR.SYMBOL, MR.START_TSTAMP", "row_pattern_clause"),
    ("match recognize functions", "SELECT M.N INTO :X FROM (SELECT A, B FROM T WHERE K = :Y) MATCH_RECOGNIZE (ORDER BY A DESC MEASURES FINAL COUNT(*) AS N, RUNNING SUM(D.B) S, COUNT(D.*) C, FINAL LAST(D.B, 1) L, PREV(FIRST(D.B), 2) + :Y P, CLASSIFIER() K, MATCH_NUMBER() Q ALL ROWS PER MATCH PATTERN (D+) DEFINE D AS D.B > :Y AND (D.B IN (1, :Y) OR D.A = 1)) M", "row_pattern_rec_func"),
    ("match recognize pattern", "SELECT M.N INTO :X FROM T MATCH_RECOGNIZE (MEASURES 1 AS N AFTER MATCH SKIP PAST LAST ROW PATTERN (^ A{2,3} (B | C*?)+ {- D{,2} -} PERMUTE (E, F?) G?? $) SUBSET S = (A, B), U = (C, D) DEFINE A AS A.K = :Y, B AS NOT S.K = 1)", "row_pattern"),
    ("match recognize skip", "SELECT M.N INTO :X FROM T MATCH_RECOGNIZE (ORDER BY K AFTER MATCH SKIP TO NEXT ROW PATTERN (()) DEFINE A AS A.K = :Y) M", "row_pattern_skip_to"),
    ("match recognize empty", "SELECT M.N INTO :X FROM T MATCH_RECOGNIZE (ORDER BY K ALL ROWS PER MATCH WITH UNMATCHED ROWS PATTERN (A*) DEFINE A AS A.K = :Y) M JOIN U ON U.K = M.K", "\"SQL for Pattern Matching\", Data Warehousing Guide 26"),
    ("shards", "SELECT C.A INTO :X FROM SHARDS(T) C JOIN U ON U.K = :Y", "shards_clause"),
    ("join to one", "SELECT A.C INTO :X FROM T A JOIN TO ONE (U, V B, W) WHERE A.C = :Y", "join_to_one_clause"),
    ("join to one on", "SELECT A.C INTO :X FROM T A JOIN TO ONE (LEFT OUTER JOIN U B ON A.K = B.K AND B.C IN (1, :Y) INNER JOIN V OUTER JOIN W ON W.K = :Y) CROSS JOIN Z", "join_to_one_clause"),
    ("hierarchies", "SELECT H.A INTO :X FROM V HIERARCHIES (D.H1, H2) H JOIN U ON U.K = :Y", "query_table_expression"),
    ("subpartition for", "SELECT A.B INTO :X FROM T SUBPARTITION FOR (:Y, 'b') A", "partition_extension_clause"),
    ("update subpartition", "UPDATE T SUBPARTITION (P1) SET A = :Y", "partition_extension_clause"),
    ("update partition for", "UPDATE T PARTITION FOR (:Y) SET A = :Y", "partition_extension_clause"),
    ("delete partition for", "DELETE FROM T PARTITION FOR (:Y) WHERE A = :Y", "partition_extension_clause"),
    ("insert partition for", "INSERT INTO T SUBPARTITION FOR (1, :Y) (A) VALUES (:Y)", "partition_extension_clause"),
    // DML
    ("insert values", "INSERT INTO T (A, B) VALUES (1, 'X')", "INSERT"),
    ("insert select", "INSERT INTO T (A, B) SELECT C, D FROM U", "INSERT"),
    ("insert default", "INSERT INTO T (A, B) VALUES (DEFAULT, 'X')", "INSERT"),
    ("insert all", "INSERT ALL INTO T (A) VALUES (1) INTO U (A) VALUES (2) SELECT 1 FROM DUAL", "Multi-table INSERT"),
    ("insert first", "INSERT FIRST WHEN A > 0 THEN INTO T (A) VALUES (A) ELSE INTO U (A) VALUES (A) SELECT A FROM V", "Multi-table INSERT"),
    ("insert returning", "INSERT INTO T (A) VALUES (1) RETURNING A INTO :X", "INSERT"),
    ("insert with check option", "INSERT INTO (SELECT A FROM T WITH CHECK OPTION) VALUES (1)", "INSERT"),
    ("update simple", "UPDATE T SET A = 1, B = 'X' WHERE K = :X", "UPDATE"),
    ("update subquery", "UPDATE T SET A = (SELECT MAX(B) FROM U) WHERE K = 1", "UPDATE"),
    ("update multi column", "UPDATE T SET (A, B) = (SELECT C, D FROM U WHERE U.K = T.K) WHERE K = 1", "UPDATE"),
    ("update multi column values", "UPDATE T SET (A, B) = (1, 2)", "UPDATE"),
    ("update default", "UPDATE T SET A = DEFAULT WHERE K = 1", "UPDATE"),
    ("update returning", "UPDATE T SET A = 1 RETURNING A INTO :X", "UPDATE"),
    ("merge", "MERGE INTO T USING U ON (T.K = U.K) WHEN MATCHED THEN UPDATE SET T.A = U.A WHEN NOT MATCHED THEN INSERT (K, A) VALUES (U.K, U.A)", "MERGE"),
    ("merge where", "MERGE INTO T USING U ON (T.K = U.K) WHEN MATCHED THEN UPDATE SET T.A = U.A WHERE T.B > 0 DELETE WHERE T.B = 0", "MERGE"),
    ("merge only", "MERGE INTO T USING (SELECT * FROM U) S ON (T.K = S.K) WHEN NOT MATCHED THEN INSERT VALUES (S.K, S.A)", "MERGE"),
    ("delete", "DELETE FROM T WHERE K = :X", "DELETE"),
    ("delete subquery", "DELETE FROM (SELECT A FROM T) WHERE A = 1", "DELETE"),
    ("delete returning", "DELETE FROM T WHERE K = 1 RETURNING A INTO :X", "DELETE"),
    ("delete alias", "DELETE FROM T A WHERE A.K = 1", "DELETE"),
    // DDL
    ("create table", "CREATE TABLE T (K NUMBER(10) NOT NULL, V VARCHAR2(20) DEFAULT 'X', D DATE, PRIMARY KEY (K))", "CREATE TABLE"),
    ("create table constraints", "CREATE TABLE T (K NUMBER CONSTRAINT PK_T PRIMARY KEY, V VARCHAR2(10) UNIQUE, F NUMBER REFERENCES U (K) ON DELETE CASCADE, C NUMBER CHECK (C > 0))", "CREATE TABLE"),
    ("create table table constraints", "CREATE TABLE T (K NUMBER, V NUMBER, CONSTRAINT PK PRIMARY KEY (K), CONSTRAINT FK FOREIGN KEY (V) REFERENCES U (K), CONSTRAINT CK CHECK (V > 0), CONSTRAINT UQ UNIQUE (K, V))", "CREATE TABLE"),
    ("create table identity", "CREATE TABLE T (ID NUMBER GENERATED ALWAYS AS IDENTITY, V VARCHAR2(10))", "CREATE TABLE"),
    ("create table virtual", "CREATE TABLE T (A NUMBER, B NUMBER GENERATED ALWAYS AS (A * 2) VIRTUAL)", "CREATE TABLE"),
    ("create table tablespace", "CREATE TABLE T (A NUMBER) TABLESPACE USERS PCTFREE 10 STORAGE (INITIAL 64K NEXT 1M)", "CREATE TABLE"),
    ("create table partition", "CREATE TABLE T (A NUMBER, D DATE) PARTITION BY RANGE (D) (PARTITION P1 VALUES LESS THAN (TO_DATE('2020-01-01', 'YYYY-MM-DD')), PARTITION P2 VALUES LESS THAN (MAXVALUE))", "CREATE TABLE"),
    ("create table partition list", "CREATE TABLE T (A NUMBER, R VARCHAR2(10)) PARTITION BY LIST (R) (PARTITION P1 VALUES ('A'), PARTITION P2 VALUES (DEFAULT))", "CREATE TABLE"),
    ("create table partition list one", "CREATE TABLE T (R VARCHAR2(10)) PARTITION BY LIST (R) (PARTITION P1 VALUES ('A'))", "CREATE TABLE"),
    ("create table partition list default", "CREATE TABLE T (R VARCHAR2(10)) PARTITION BY LIST (R) (PARTITION P1 VALUES (DEFAULT))", "CREATE TABLE"),
    ("create table partition range one", "CREATE TABLE T (D DATE) PARTITION BY RANGE (D) (PARTITION P1 VALUES LESS THAN (TO_DATE('2020-01-01', 'YYYY-MM-DD')))", "CREATE TABLE"),
    ("create table partition hash", "CREATE TABLE T (A NUMBER) PARTITION BY HASH (A) PARTITIONS 4", "CREATE TABLE"),
    ("create table lob", "CREATE TABLE T (A NUMBER, B CLOB) LOB (B) STORE AS (TABLESPACE USERS)", "CREATE TABLE"),
    ("create table as", "CREATE TABLE T AS SELECT A, B FROM U", "CREATE TABLE"),
    ("create table if not exists", "CREATE TABLE IF NOT EXISTS T (A NUMBER)", "CREATE TABLE"),
    ("create global temporary", "CREATE GLOBAL TEMPORARY TABLE T (A NUMBER) ON COMMIT PRESERVE ROWS", "CREATE TABLE"),
    ("create index", "CREATE INDEX IX_T ON T (A, B DESC)", "CREATE INDEX"),
    ("create unique index", "CREATE UNIQUE INDEX UX_T ON T (A) TABLESPACE USERS", "CREATE INDEX"),
    ("create bitmap index", "CREATE BITMAP INDEX BX_T ON T (A)", "CREATE INDEX"),
    ("create function based index", "CREATE INDEX FX_T ON T (UPPER(A))", "CREATE INDEX"),
    ("alter table add", "ALTER TABLE T ADD (B NUMBER(10))", "ALTER TABLE"),
    ("alter table add column", "ALTER TABLE T ADD B NUMBER(10) DEFAULT 0 NOT NULL", "ALTER TABLE"),
    ("alter table modify", "ALTER TABLE T MODIFY (B VARCHAR2(20))", "ALTER TABLE"),
    ("alter table drop column", "ALTER TABLE T DROP COLUMN B", "ALTER TABLE"),
    ("alter table rename column", "ALTER TABLE T RENAME COLUMN A TO B", "ALTER TABLE"),
    ("alter table add constraint", "ALTER TABLE T ADD CONSTRAINT PK PRIMARY KEY (K)", "ALTER TABLE"),
    ("alter table drop constraint", "ALTER TABLE T DROP CONSTRAINT PK", "ALTER TABLE"),
    ("alter table disable constraint", "ALTER TABLE T ENABLE CONSTRAINT PK", "ALTER TABLE"),
    ("alter table rename", "ALTER TABLE T RENAME TO U", "ALTER TABLE"),
    ("alter table add partition", "ALTER TABLE T ADD PARTITION P3 VALUES LESS THAN (MAXVALUE)", "ALTER TABLE"),
    ("create view", "CREATE OR REPLACE VIEW V AS SELECT A, B FROM T WHERE C = 1", "CREATE VIEW"),
    ("create view columns", "CREATE VIEW V (X, Y) AS SELECT A, B FROM T WITH READ ONLY", "CREATE VIEW"),
    ("create materialized view", "CREATE MATERIALIZED VIEW MV AS SELECT A, SUM(B) S FROM T GROUP BY A", "CREATE MATERIALIZED VIEW"),
    ("create trigger", "CREATE OR REPLACE TRIGGER TRG BEFORE INSERT ON T FOR EACH ROW BEGIN :NEW.A := 1; END;", "CREATE TRIGGER"),
    ("create function", "CREATE OR REPLACE FUNCTION F (P NUMBER) RETURN NUMBER IS BEGIN RETURN P + 1; END;", "CREATE FUNCTION"),
    ("create procedure", "CREATE OR REPLACE PROCEDURE P (X IN NUMBER, Y OUT NUMBER) IS BEGIN Y := X; END;", "CREATE PROCEDURE"),
    ("create package", "CREATE OR REPLACE PACKAGE PKG AS PROCEDURE P; END PKG;", "CREATE PACKAGE"),
    ("create synonym", "CREATE SYNONYM S FOR T", "CREATE SYNONYM"),
    ("drop table", "DROP TABLE T CASCADE CONSTRAINTS", "DROP TABLE"),
    ("drop index", "DROP INDEX IX_T", "DROP INDEX"),
    ("drop view", "DROP VIEW V", "DROP VIEW"),
    ("truncate", "TRUNCATE TABLE T", "TRUNCATE TABLE"),
    ("comment on", "COMMENT ON TABLE T IS 'A table'", "COMMENT"),
    ("grant", "GRANT SELECT, INSERT ON T TO U", "GRANT"),
    // grant::= of the SQL Language Reference 26, pages 32 to 34 of chapter 18.
    ("grant system privileges", "GRANT CREATE SESSION, SELECT ANY TABLE, R1 TO U, V WITH ADMIN OPTION", "GRANT"),
    ("grant with passwords", "GRANT CONNECT, RESOURCE TO U, V IDENTIFIED BY P1, \"p 2\" WITH DELEGATE OPTION CONTAINER = CURRENT", "GRANT"),
    ("grant all privileges", "GRANT ALL PRIVILEGES TO U CONTAINER = ALL", "GRANT"),
    ("grant on a schema", "GRANT SELECT ANY TABLE ON SCHEMA S TO U WITH ADMIN OPTION", "GRANT"),
    ("grant on an object", "GRANT UPDATE (A, B), SELECT ON S.T TO PUBLIC WITH HIERARCHY OPTION WITH GRANT OPTION", "GRANT"),
    ("grant on users", "GRANT INHERIT PRIVILEGES ON USER U, V TO W", "GRANT"),
    ("grant on an edition", "GRANT USE ON EDITION E TO U", "GRANT"),
    ("grant on a mining model", "GRANT SELECT ON MINING MODEL S.M TO U", "GRANT"),
    ("grant on java", "GRANT EXECUTE ON JAVA SOURCE S.J TO U", "GRANT"),
    ("grant on a translation profile", "GRANT ALL ON SQL TRANSLATION PROFILE S.P TO U", "GRANT"),
    ("grant to program units", "GRANT R1, R2 TO FUNCTION S.F, PROCEDURE P, PACKAGE K", "GRANT"),
    ("revoke system privileges", "REVOKE CREATE SESSION FROM U", "REVOKE"),
    ("rename", "RENAME T TO U", "RENAME"),
    ("lock table", "LOCK TABLE T IN EXCLUSIVE MODE NOWAIT", "LOCK TABLE"),
    ("analyze", "ANALYZE TABLE T COMPUTE STATISTICS", "ANALYZE"),
    ("explain plan", "EXPLAIN PLAN FOR SELECT A FROM T", "EXPLAIN PLAN"),
    ("savepoint", "SAVEPOINT S1", "SAVEPOINT"),
    ("set transaction", "SET TRANSACTION READ ONLY", "SET TRANSACTION"),
    // functions and expressions
    ("case searched", "SELECT CASE WHEN A > 0 THEN 'P' WHEN A < 0 THEN 'N' ELSE 'Z' END INTO :X FROM T", "CASE Expressions"),
    ("case simple", "SELECT CASE A WHEN 1 THEN 'A' WHEN 2 THEN 'B' END INTO :X FROM T", "CASE Expressions"),
    ("cast", "SELECT CAST(A AS VARCHAR2(20)), CAST(B AS NUMBER(10, 2)) INTO :X FROM T", "CAST"),
    ("extract", "SELECT EXTRACT(YEAR FROM D), EXTRACT(MONTH FROM D) INTO :X FROM T", "EXTRACT"),
    ("date arithmetic", "SELECT D + 1, D - 7, SYSDATE - D FROM T", "Datetime Expressions"),
    ("interval arithmetic", "SELECT D + INTERVAL '1' DAY, D - INTERVAL '2' MONTH FROM T", "Datetime Expressions"),
    ("add_months", "SELECT ADD_MONTHS(D, 3) INTO :X FROM T", "ADD_MONTHS"),
    ("to_char date", "SELECT TO_CHAR(D, 'YYYY-MM-DD'), TO_DATE('2020-01-01', 'YYYY-MM-DD') INTO :X FROM T", "TO_CHAR"),
    ("to_number", "SELECT TO_NUMBER('12.5') INTO :X FROM DUAL", "TO_NUMBER"),
    ("trunc date", "SELECT TRUNC(D), TRUNC(D, 'MM'), ROUND(D, 'DD') INTO :X FROM T", "TRUNC (date)"),
    ("nvl", "SELECT NVL(A, 0), NVL2(A, B, C) INTO :X FROM T", "NVL"),
    ("decode", "SELECT DECODE(A, 1, 'A', 2, 'B', 'X') INTO :X FROM T", "DECODE"),
    ("coalesce", "SELECT COALESCE(A, B, C) INTO :X FROM T", "COALESCE"),
    ("nullif", "SELECT NULLIF(A, 0) INTO :X FROM T", "NULLIF"),
    ("greatest", "SELECT GREATEST(A, B), LEAST(A, B) INTO :X FROM T", "GREATEST"),
    ("count", "SELECT COUNT(*), COUNT(DISTINCT A), SUM(B), AVG(B) INTO :X FROM T", "Aggregate Functions"),
    ("string functions", "SELECT SUBSTR(A, 1, 2), INSTR(A, 'x'), LENGTH(A), UPPER(A), LOWER(A), TRIM(A), LTRIM(A), RTRIM(A), REPLACE(A, 'x', 'y'), LPAD(A, 5, '0'), RPAD(A, 5), CONCAT(A, B) INTO :X FROM T", "Character Functions"),
    ("numeric functions", "SELECT ABS(A), CEIL(A), FLOOR(A), MOD(A, 2), POWER(A, 2), SQRT(A), SIGN(A), ROUND(A, 1), TRUNC(A, 1) INTO :X FROM T", "Numeric Functions"),
    ("rownum", "SELECT A INTO :X FROM T WHERE ROWNUM <= 10", "ROWNUM Pseudocolumn"),
    ("rowid", "SELECT ROWID INTO :X FROM T", "ROWID Pseudocolumn"),
    ("sysdate", "SELECT SYSDATE, SYSTIMESTAMP, USER INTO :X FROM DUAL", "Pseudocolumns"),
    ("sequence nextval", "SELECT SEQ.NEXTVAL INTO :X FROM DUAL", "Sequence Pseudocolumns"),
    ("bind variables", "SELECT A INTO :X:IND FROM T WHERE K = :K", "Pro*COBOL"),
];
/// What follows a table in FROM is not taken for its name: NATURAL and OUTER are not reserved, so each is a name where no JOIN
/// or APPLY is after it (join_clause::= and cross_outer_apply_clause::= of SELECT, SQL Language Reference 26, pages 52 and 53
/// of chapter 19). A table with the hints of SQL Server is no function.
#[test]
fn names_of_tables_in_from() {
    fn walk(t: &Rc<Tree>, name: &str, out: &mut Vec<String>) {
        if t.is_node_named(name) {
            out.push(words(&t.program_text()));
        }
        t.children().iter().for_each(|c| walk(c, name, out));
    }
    let nodes = |sql: &str, name: &str| {
        let r = free(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    EXEC SQL {sql} END-EXEC.\n    STOP RUN.\n"));
        let mut out = Vec::new();
        walk(r.tree.as_ref().unwrap(), name, &mut out);
        out
    };
    let cases: &[(&str, &str, &[&str])] = &[
        ("SELECT A INTO :X FROM T NATURAL JOIN U", "correlationName", &[]),
        ("SELECT A INTO :X FROM T NATURAL JOIN U", "tableName", &["T", "U"]),
        ("SELECT A INTO :X FROM T NATURAL, U", "correlationName", &["NATURAL"]),
        ("SELECT A INTO :X FROM T NATURAL WHERE NATURAL.A = 1", "correlationName", &["NATURAL"]),
        ("SELECT A INTO :X FROM T OUTER, U", "correlationName", &["OUTER"]),
        ("SELECT A INTO :X FROM T OUTER APPLY (SELECT 1 FROM U) V", "correlationName", &["V"]),
        ("SELECT A INTO :X FROM T CROSS APPLY (SELECT 1 FROM U) V", "applyOperator", &["CROSS APPLY"]),
        ("SELECT A INTO :X FROM LATERAL L", "tableName", &["LATERAL"]),
        ("SELECT A INTO :X FROM T, LATERAL (SELECT 1 FROM U) V", "lateralTable", &["LATERAL (SELECT 1 FROM U)"]),
        // Db2: data-change-table-reference (Db2 12 for z/OS SQL Reference SC27-8859-02, p. 1055).
        ("SELECT A INTO :X FROM FINAL TABLE (INSERT INTO T (A) VALUES (:Y))", "dataChangeTable", &["FINAL TABLE (INSERT INTO T (A) VALUES (:Y))"]),
        ("SELECT A INTO :X FROM FINAL TABLE (UPDATE T SET A = (B + 1) WHERE C = 1) F", "correlationName", &["F"]),
        ("SELECT A INTO :X FROM OLD TABLE (DELETE FROM T WHERE A IN (1, 2))", "tableName", &["T"]),
        ("SELECT A INTO :X FROM FINAL F, OLD", "tableName", &["FINAL", "OLD"]),
        ("SELECT A INTO :X FROM F(1) G", "tableFunction", &["F(1)"]),
        ("SELECT A INTO :X FROM GRAPH_TABLE (G MATCH (P WHERE P.K = 1) COLUMNS (P.A AS A)) V WHERE A = 2", "graphTable", &["GRAPH_TABLE (G MATCH (P WHERE P.K = 1) COLUMNS (P.A AS A))"]),
        ("SELECT A INTO :X FROM GRAPH_TABLE (G MATCH (P WHERE P.K = 1) COLUMNS (P.A AS A)) V WHERE A = 2", "correlationName", &["V"]),
        ("SELECT A INTO :X FROM GRAPH_TABLE G", "graphTable", &[]),
        ("SELECT A INTO :X FROM T (NOLOCK)", "tableFunction", &[]),
        ("SELECT A INTO :X FROM T G (NOLOCK)", "correlationColumns", &[]),
        ("SELECT A INTO :X FROM T (INDEX(1))", "tableFunction", &[]),
        ("SELECT A INTO :X FROM ONLY (V) W", "tableName", &["V"]),
        // The variables of a pattern, and what is a name where no pattern or function follows.
        ("SELECT A INTO :X FROM T MATCH_RECOGNIZE (PATTERN (B PERMUTE (C, D)) DEFINE C AS C.A > 1) M", "patternVariable", &["B", "C", "D", "C"]),
        ("SELECT A INTO :X FROM T MATCH_RECOGNIZE (PATTERN (B) DEFINE B AS B.A > 1) M", "correlationName", &["M"]),
        ("SELECT A INTO :X FROM T MATCH_RECOGNIZE, U", "correlationName", &["MATCH_RECOGNIZE"]),
        ("SELECT FINAL INTO :X FROM T WHERE FINAL IN (1, 2) AND RUNNING LIKE 'A'", "rowPatternFunction", &[]),
        ("SELECT A INTO :X FROM T APPLY, U", "correlationName", &["APPLY"]),
        ("SELECT A INTO :X FROM APPLY A", "tableName", &["APPLY"]),
        ("SELECT A INTO :X FROM T A JOIN TO ONE (U, V)", "tableName", &["T", "U", "V"]),
        ("SELECT A INTO :X FROM T A JOIN TO ONE (U, V)", "correlationName", &["A"]),
        ("SELECT A INTO :X FROM T JOIN TO ONE (OUTER JOIN U OUTER JOIN V B INNER JOIN W)", "correlationName", &["B"]),
        ("SELECT A INTO :X FROM T JOIN TO ONE ON T.K = ONE.K", "correlationName", &["ONE"]),
        // Hints alone, also those for which Transact-SQL wants WITH.
        ("SELECT A INTO :X FROM T (HOLDLOCK)", "tableName", &["T"]),
        ("SELECT A INTO :X FROM T (NOLOCK, HOLDLOCK)", "tableName", &["T"]),
        ("SELECT A INTO :X FROM T (NOLOCK INDEX = 1)", "tableName", &["T"]),
        ("SELECT A INTO :X FROM T A (HOLDLOCK)", "correlationColumns", &[]),
        ("SELECT A INTO :X FROM F(NOLOCK, B) G", "tableFunction", &["F(NOLOCK, B)"]),
    ];
    for (sql, node, expected) in cases {
        assert_eq!(nodes(sql, node), *expected, "{node} of {sql}");
    }
}

/// The conditions of chapter 6 of the SQL Language Reference 26: each takes expressions (expr, char1, expr1, expression_list), with a host
/// variable in them too, on both sides, after NOT, and beside another condition. The pages are those of that chapter.
#[test]
fn conditions_of_expressions_are_understood() {
    let operands = [
        "A", "A || :X", ":X || A", "NVL(A, :X) || 'B'", "- A + :X", "(A + :X) * 2", "(A || :X)", "((A + 1) * :X)", "CASE WHEN A = :X THEN 1 ELSE B END", "(SELECT MAX(B) FROM U WHERE K = :X)",
        "MAX(A) + :X",
        // "COLLATE Operator", pages 4 and 5 of chapter 4: after an expression, in quotes if the name has a blank.
        "A COLLATE BINARY_CI", ":X COLLATE \"BINARY_CI\"", "(A || :X) COLLATE BINARY_AI", "UPPER(:X) COLLATE GENERIC_M || A COLLATE BINARY_CI", "CASE WHEN A = :X THEN B END COLLATE BINARY",
        // [schema.]table.column (simple_expression, page 3 of chapter 5), and with the database (SQL Server).
        "SCOTT.EMP.ENAME", "SCOTT.EMP.ENAME || :X", "DB.DBO.EMP.ENAME", "S . EMP . ENAME COLLATE BINARY_CI",
    ];
    let conditions = [
        ("null_condition, page 21", "IS NULL"),
        ("null_condition, page 21", "IS NOT NULL"),
        ("floating_point_condition, page 8", "IS NAN"),
        ("floating_point_condition, page 8", "IS NOT INFINITE"),
        ("IS_JSON_condition, page 24", "IS JSON"),
        ("IS_JSON_condition, page 24", "IS NOT JSON STRICT"),
        ("is_of_type_condition, page 41", "IS OF (E_T)"),
        ("is_of_type_condition, page 41", "IS NOT OF TYPE (ONLY S.E_T, F_T)"),
        ("boolean_test_condition, page 43 of chapter 5", "IS TRUE"),
        ("boolean_test_condition, page 43 of chapter 5", "IS NOT FALSE"),
        ("is_a_set_condition, page 12", "IS A SET"),
        ("is_empty_condition, page 13", "IS NOT EMPTY"),
        ("member_condition, page 13", "MEMBER OF C"),
        ("member_condition, page 13", "NOT MEMBER F(:X)"),
        ("submultiset_condition, page 15", "SUBMULTISET OF C"),
        ("like_condition, page 15", "LIKE :X"),
        ("like_condition, page 15", "LIKE :X || '%'"),
        ("like_condition, page 15", "LIKE '%' || :X || '%' ESCAPE '!'"),
        ("like_condition, page 15", "NOT LIKE UPPER(:X) ESCAPE SUBSTR(:X, 1, 1)"),
        ("like_condition, page 15", "LIKE ('%' || :X)"),
        ("like_condition, page 15", "LIKEC :X || '%'"),
        ("like_condition, page 15", "LIKE2 :X"),
        ("like_condition, page 15", "NOT LIKE4 :X ESCAPE :X"),
        ("between_condition, page 37", "BETWEEN :X AND :X + 1"),
        ("between_condition, page 37", "NOT BETWEEN (B - :X) * 2 AND B"),
        ("COLLATE Operator, page 4 of chapter 4", "BETWEEN :X COLLATE BINARY_CI AND S.T.B COLLATE BINARY_CI"),
        ("COLLATE Operator, page 4 of chapter 4", "LIKE :X COLLATE BINARY_CI ESCAPE '!'"),
        ("COLLATE Operator, page 4 of chapter 4", "NOT IN (:X COLLATE BINARY_CI, S.T.B)"),
        ("in_condition, page 39", "IN (:X, :X + 1, UPPER(:X) || 'A')"),
        ("in_condition, page 39", "NOT IN (-1, (:X), CASE WHEN B = :X THEN 1 END)"),
        ("in_condition, page 39", "IN (SELECT B FROM U WHERE K = :X)"),
        ("simple_comparison_condition, page 5", "= :X || 'A'"),
        ("group_comparison_condition, page 7", ">= ALL (:X, :X + 1)"),
    ];
    let mut failures = Vec::new();
    let mut check = |what: &str, condition: &str| {
        for sql in [format!("SELECT A INTO :X FROM T WHERE {condition}"), format!("SELECT A INTO :X FROM T WHERE K = :X AND ({condition} OR NOT {condition}) AND J = 1")] {
            let p = problems(&sql);
            if !p.is_empty() {
                failures.push(format!("({what}): {sql}\n    {}", p.join(" | ")));
            }
        }
    };
    for operand in operands {
        for (what, condition) in conditions {
            check(what, &format!("{operand} {condition}"));
        }
    }
    for (what, condition) in [
        ("in_condition, page 39", "(A, B + :X) IN ((:X, 1), (2, :X || 'A'))"),
        ("in_condition, page 39", "(A, B) NOT IN (SELECT C, D FROM U WHERE K = :X)"),
        ("in_condition, page 39", "(A) IN (:X)"),
        ("in_condition, page 39", "A || :X IN (VALUES (:X), ('B'))"),
        ("in_condition, page 39", "(A, B) NOT IN (VALUES (1, :X), (2, 3)) AS V (C, D)"),
        ("is_present_condition, page 11", "A[:X, 2] IS PRESENT"),
        ("is_any_condition, page 10", "A IS ANY"),
        ("group_comparison_condition, page 7", "(A, B) = ANY ((:X, 1), (2, :X))"),
        ("boolean_test_condition, page 43 of chapter 5", "(A = :X) IS TRUE"),
        ("boolean_test_condition, page 43 of chapter 5", "(A = :X AND B > 1) IS NOT NULL"),
        ("compound_condition, page 37", "((A = :X OR (B || :X) IS NULL))"),
        ("exists_condition, page 38", "EXISTS (SELECT 1 FROM U WHERE U.K || :X IS NULL)"),
        // The words of the conditions in names.
        ("simple_comparison_condition, page 5", "A_LIKE = :X AND :X < B_IN + C_IS AND IS_LIKE(:X) > MEMBER"),
        ("like_condition, page 15", "A_LIKE || :X LIKE :X"),
        ("regexp_like_condition, page 19", "REGEXP_LIKE(A || :X, '^' || :X, 'i')"),
    ] {
        check(what, condition);
    }
    assert!(failures.is_empty(), "{} are not understood:\n{}", failures.len(), failures.join("\n"));
}

/// COLLATE and names with a schema outside of conditions; COLLATE is no reserved word ("Oracle SQL Reserved Words", appendix E), and
/// a function of a package is no column.
#[test]
fn collations_and_names_with_a_schema_are_understood() {
    let has = |sql: &str, nodes: &[(&str, &[&str])]| {
        assert_eq!(problems(sql), Vec::<String>::new(), "{sql}");
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    EXEC SQL {sql} END-EXEC.\n    STOP RUN.\n");
        let tree = free(&source).tree.unwrap();
        for (name, texts) in nodes {
            let mut found = Vec::new();
            named(&tree, name, &mut found);
            assert_eq!(found, *texts, "{name} of {sql}");
        }
    };
    has(
        "SELECT A COLLATE BINARY_CI N, MAX(B COLLATE BINARY_AI) INTO :X, :X FROM T GROUP BY A COLLATE BINARY_CI ORDER BY A COLLATE \"BINARY_CI\" DESC NULLS LAST",
        &[("collation", &["COLLATE BINARY_CI", "COLLATE BINARY_AI", "COLLATE BINARY_CI", "COLLATE \"BINARY_CI\""]), ("columnAlias", &["N"]), ("columnReference", &["A", "B", "A", "A"])],
    );
    has("SELECT A INTO :X FROM T ORDER BY CASE WHEN A = :X THEN B END COLLATE BINARY_CI", &[("collation", &["COLLATE BINARY_CI"])]);
    has("UPDATE T SET A = :X COLLATE BINARY_CI WHERE B = 1", &[("collation", &["COLLATE BINARY_CI"])]);
    has("SELECT A COLLATE INTO :X FROM T", &[("collation", &[]), ("columnAlias", &["COLLATE"])]);
    has("SELECT A COLLATE, COLLATE INTO :X, :X FROM T WHERE COLLATE = :X", &[("collation", &[]), ("columnAlias", &["COLLATE"]), ("columnReference", &["A", "COLLATE", "COLLATE"])]);
    has("SELECT A COLLATE_N INTO :X FROM T", &[("collation", &[]), ("columnAlias", &["COLLATE_N"])]);
    has(
        "SELECT S.T.A, D.S.T.B, S.P.F(:X), S.T.ROWID INTO :X, :X, :X, :X FROM S.T, U WHERE S.T.K = S.U.K (+)",
        &[
            ("columnReference", &["S.T.A", "D.S.T.B", "S.T.K", "S.U.K (+)"]),
            ("catalogQualifier", &["D"]),
            ("schemaQualifier", &["S", "S", "S", "S"]),
            ("tableQualifier", &["T", "T", "T", "U"]),
            ("functionName", &["S.P.F"]),
            ("pseudocolumn", &["S.T.ROWID"]),
        ],
    );
}

fn named(t: &Rc<Tree>, name: &str, out: &mut Vec<String>) {
    if t.is_node_named(name) {
        out.push(words(&t.program_text()));
    }
    t.children().iter().for_each(|c| named(c, name, out));
}

/// LIKE after an expression with text behind it which the grammar does not have: the condition and the column are read, and the
/// host variable of the pattern is known. The LIKE in a name, or in a CASE after =, is none of the condition.
#[test]
fn like_after_text_which_is_not_read() {
    let of = |sql: &str, name: &str| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    EXEC SQL SELECT A INTO :X FROM T WHERE {sql} END-EXEC.\n    STOP RUN.\n");
        let mut found = Vec::new();
        named(&free(&source).tree.unwrap(), name, &mut found);
        found
    };
    for (condition, unread) in [
        ("B AT TIME ZONE 'UTC' LIKE :X", "AT TIME ZONE 'UTC'"),
        ("B AT TIME ZONE 'UTC' NOT LIKE :X || '%' ESCAPE '!'", "AT TIME ZONE 'UTC'"),
        ("B ->> 'n' LIKE :X", "->> 'n'"),
        ("B #>> '{a,b}' LIKE :X", "#>> '{a,b}'"),
        ("B FOO_LIKE (C = 1) LIKE :X", "FOO_LIKE (C = 1)"),
    ] {
        let sql = format!("SELECT A INTO :X FROM T WHERE {condition}");
        assert_eq!(problems(&sql), [format!("skipped: {unread}")], "{sql}");
        assert_eq!((of(condition, "likePredicate").len(), of(condition, "columnReference")), (1, vec!["A".to_string(), "B".to_string()]), "{sql}");
    }
    // What is before LIKE begins with text which is not read.
    assert_eq!(problems("SELECT A INTO :X FROM T WHERE ~ B LIKE :X"), ["skipped: ~ B"]);
    for condition in ["A_LIKE = B_LIKE", "A = CASE WHEN B LIKE :X THEN 1 END", "A > LIKE_B", "REGEXP_LIKE(A, :X)"] {
        assert_eq!(problems(&format!("SELECT A INTO :X FROM T WHERE {condition}")), Vec::<String>::new(), "{condition}");
        let likes = usize::from(condition.contains(" LIKE "));
        assert_eq!(of(condition, "likePredicate").len(), likes, "{condition}");
    }
    assert_eq!(of("A = CASE WHEN B LIKE :X THEN 1 END", "comparison"), ["A = CASE WHEN B LIKE :X THEN 1 END"]);
}

#[test]
fn common_sql_of_oracle_is_understood() {
    let mut failures = Vec::new();
    for (what, sql, section) in CASES {
        let p = problems(sql);
        if !p.is_empty() {
            failures.push(format!("[{what}] ({section}): {sql}\n    {}", p.join(" | ")));
        }
    }
    assert!(failures.is_empty(), "{} of {} are not understood:\n{}", failures.len(), CASES.len(), failures.join("\n"));
}
