//! Pro*COBOL: the blocks of PL/SQL of EXEC SQL EXECUTE ... END-EXEC (Pro*COBOL Programmer's
//! Guide, E-28, ch. 6), by the syntax diagrams of the PL/SQL Language Reference 26 ("LR 26"),
//! chapter 14, "PL/SQL Language Elements", whose sections and pages (in the chapter) each test
//! names.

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

/// The text of all nodes with this name.
fn nodes(r: &ParseResults, name: &str) -> Vec<String> {
    fn walk(t: &Rc<Tree>, name: &str, out: &mut Vec<String>) {
        if t.is_node_named(name) {
            out.push(words(&t.all_text()));
        }
        t.children().iter().for_each(|c| walk(c, name, out));
    }
    let mut out = Vec::new();
    walk(r.tree.as_ref().unwrap_or_else(|| panic!("no tree: {:?}", r.errors)), name, &mut out);
    out
}

/// Text which did not fit the grammar, anywhere, the statements of SQL included.
fn skipped(t: &Rc<Tree>, out: &mut Vec<String>) {
    if (t.is_water() || t.is_node_named("unknown") || t.is_node_named("water")) && !t.program_text().trim().is_empty() {
        out.push(words(&t.program_text()));
        return;
    }
    t.children().iter().for_each(|c| skipped(c, out));
}

/// Parses one block of PL/SQL in a program, and checks that the block is all of it, understood.
fn block(plsql: &str) -> ParseResults {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    EXEC SQL EXECUTE\n{plsql}\n    END-EXEC.\n    STOP RUN.\n"
    );
    let r = free(&source);
    let mut problems: Vec<String> = r.errors.iter().chain(&r.warnings).map(|m| m.to_string()).collect();
    if !r.valid {
        problems.push("not valid".into());
    }
    if let Some(t) = &r.tree {
        let mut s = Vec::new();
        skipped(t, &mut s);
        problems.extend(s.iter().map(|s| format!("skipped: {s}")));
    }
    assert_eq!(problems, Vec::<String>::new(), "{plsql}");
    let statements = nodes(&r, "plsqlBlockStatement");
    // The semicolon after the last END ends the statement of Pro*COBOL.
    let text = words(plsql);
    assert_eq!(statements, [format!("EXECUTE {}", text.strip_suffix(';').unwrap_or(&text))], "{}", r.to_xml(false));
    r
}

/// The number of nodes with this name.
fn count(r: &ParseResults, name: &str) -> usize {
    nodes(r, name).len()
}

/// Block (LR 26, ch. 14, "Block", p. 15): labels, the declare section, the body, its handlers of
/// exceptions and the name after END; a block is a statement, so blocks nest.
#[test]
fn block_structure() {
    let r = block("<<OUTER>> <<MAIN>> DECLARE N NUMBER; BEGIN NULL; <<INNER>> BEGIN N := 1; EXCEPTION WHEN OTHERS THEN NULL; END INNER; END MAIN;");
    assert_eq!(count(&r, "plsqlBlock"), 2);
    assert_eq!(nodes(&r, "plsqlLabel"), ["<<OUTER>>", "<<MAIN>>", "<<INNER>>"]);
    assert_eq!(count(&r, "plsqlDeclareSection"), 1);
    assert_eq!(count(&r, "plsqlHandler"), 1);
    block("BEGIN NULL; END;");
    block("DECLARE BEGIN NULL; END;");
}

/// The text which is no block of PL/SQL stays the EXECUTE of a prepared statement (Pro*COBOL
/// E-28, ch. 6, and the EXECUTE of dynamic SQL method 4).
#[test]
fn execute_of_a_statement_is_no_block() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    EXEC SQL EXECUTE S1 USING :X END-EXEC.\n    STOP RUN.\n";
    let r = free(source);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(nodes(&r, "plsqlBlockStatement"), Vec::<String>::new());
    assert_eq!(nodes(&r, "executeStatement"), ["EXECUTE S1 USING :X"]);
}

/// Scalar Variable Declaration (p. 160), Constant Declaration (p. 42), Exception Declaration
/// (p. 74), with NOT NULL and := or DEFAULT; %TYPE Attribute (p. 185) and %ROWTYPE Attribute
/// (p. 158) as the data types; the types of appendix E of more than one word or with a size.
#[test]
fn declarations_of_items() {
    let r = block(
        "DECLARE
           N NUMBER(5) := 0;
           M NUMBER(9, -2) NOT NULL DEFAULT 1;
           S VARCHAR2(200 CHAR) DEFAULT 'DELETE FROM T1';
           C CONSTANT NUMBER NOT NULL := 1;
           D CONSTANT DATE := DATE '2026-12-18';
           E EXCEPTION;
           NAME EMP.ENAME%TYPE;
           ROW_OF_EMP EMP%ROWTYPE;
           R SCOTT.EMP@REMOTE%ROWTYPE;
           P DOUBLE PRECISION;
           T TIMESTAMP(6) WITH LOCAL TIME ZONE;
           I INTERVAL DAY(2) TO SECOND(3);
           Y INTERVAL YEAR TO MONTH;
           L LONG RAW;
           V CHARACTER VARYING(10);
           NV NATIONAL CHAR VARYING(10);
         BEGIN NULL; END;",
    );
    assert_eq!(count(&r, "plsqlVariableDeclaration"), 13);
    assert_eq!(count(&r, "plsqlConstantDeclaration"), 2);
    assert_eq!(count(&r, "plsqlExceptionDeclaration"), 1);
    assert_eq!(nodes(&r, "plsqlValue"), ["0", "1", "'DELETE FROM T1'", "1", "DATE '2026-12-18'"]);
    assert_eq!(nodes(&r, "typeAttribute"), ["%TYPE"]);
    assert_eq!(nodes(&r, "rowtypeAttribute"), ["%ROWTYPE", "%ROWTYPE"]);
}

/// Collection Variable Declaration (p. 34): associative arrays, nested tables and varrays; Record
/// Variable Declaration (p. 147); Cursor Variable Declaration (p. 51), REF CURSOR; and the
/// subtype_definition of "Block" (p. 15), with a constraint of RANGE.
#[test]
fn declarations_of_types() {
    let r = block(
        "DECLARE
           TYPE NAMES IS TABLE OF EMP.ENAME%TYPE INDEX BY BINARY_INTEGER;
           TYPE BY_NAME IS TABLE OF NUMBER INDEX BY VARCHAR2(64);
           TYPE LIST IS TABLE OF VARCHAR2(10) NOT NULL;
           TYPE SMALL IS VARRAY(10) OF NUMBER;
           TYPE OTHER IS VARYING ARRAY(3) OF DATE NOT NULL;
           TYPE PAIR IS RECORD (A NUMBER := 0, B VARCHAR2(10) NOT NULL DEFAULT 'X', C EMP.SAL%TYPE);
           TYPE WEAK IS REF CURSOR;
           TYPE STRONG IS REF CURSOR RETURN EMP%ROWTYPE;
           SUBTYPE DIGIT IS PLS_INTEGER RANGE 0 .. 9 NOT NULL;
           SUBTYPE NAME IS VARCHAR2(30);
           X NAMES;
           CV WEAK;
         BEGIN NULL; END;",
    );
    assert_eq!(count(&r, "plsqlTypeDefinition"), 8);
    assert_eq!(count(&r, "plsqlAssocArrayType"), 2);
    assert_eq!(count(&r, "plsqlNestedTableType"), 1);
    assert_eq!(count(&r, "plsqlVarrayType"), 2);
    assert_eq!(count(&r, "plsqlRecordType"), 1);
    assert_eq!(count(&r, "plsqlField"), 3);
    assert_eq!(count(&r, "plsqlRefCursorType"), 2);
    assert_eq!(count(&r, "plsqlSubtypeDefinition"), 2);
    assert_eq!(count(&r, "plsqlVariableDeclaration"), 2);
}

/// Explicit Cursor Declaration and Definition (p. 82): the declaration with RETURN, the definition
/// with its query, and the parameters with IN and their defaults.
#[test]
fn explicit_cursors() {
    let r = block(
        "DECLARE
           CURSOR C1 RETURN EMP%ROWTYPE;
           CURSOR C2 (D NUMBER, J IN VARCHAR2 := 'CLERK') IS SELECT ENAME FROM EMP WHERE DEPTNO = D AND JOB = J;
           CURSOR C1 RETURN EMP%ROWTYPE IS SELECT * FROM EMP;
         BEGIN NULL; END;",
    );
    assert_eq!(count(&r, "plsqlCursorDeclaration"), 1);
    assert_eq!(count(&r, "plsqlCursorDefinition"), 2);
    assert_eq!(count(&r, "plsqlCursorParameter"), 2);
    assert_eq!(nodes(&r, "plsqlSql"), ["SELECT ENAME FROM EMP WHERE DEPTNO = D AND JOB = J", "SELECT * FROM EMP"]);
}

/// Function Declaration and Definition (p. 106), Procedure Declaration and Definition (p. 139),
/// Formal Parameter Declaration (p. 103), and the clauses DETERMINISTIC (p. 65), PIPELINED
/// (p. 136), PARALLEL_ENABLE (p. 132), RESULT_CACHE (p. 152), SQL_MACRO (p. 168), ACCESSIBLE BY
/// (p. 3), DEFAULT COLLATION (p. 55) and Invoker's Rights (AUTHID, p. 116).
#[test]
fn subprograms() {
    let r = block(
        "DECLARE
           N NUMBER;
           FUNCTION F (A NUMBER) RETURN NUMBER;
           PROCEDURE P (A IN NUMBER := 1, B OUT NOCOPY VARCHAR2, C IN OUT DATE);
           FUNCTION F (A NUMBER) RETURN NUMBER DETERMINISTIC RESULT_CACHE RELIES_ON (EMP, DEPT) IS
             M NUMBER := A;
           BEGIN RETURN M * 2; END F;
           FUNCTION G RETURN NUMBER PARALLEL_ENABLE (PARTITION C BY HASH (A, B)) PIPELINED IS BEGIN RETURN NULL; END;
           FUNCTION H RETURN VARCHAR2 SQL_MACRO (TYPE => TABLE) IS BEGIN RETURN 'SELECT 1 FROM DUAL'; END;
           FUNCTION K RETURN VARCHAR2 SQL_MACRO(SCALAR) AS BEGIN RETURN 'A'; END;
           PROCEDURE P (A IN NUMBER := 1, B OUT NOCOPY VARCHAR2, C IN OUT DATE) ACCESSIBLE BY (PROCEDURE Q, PACKAGE SCOTT.PK) AUTHID DEFINER IS
           BEGIN B := TO_CHAR(A); END P;
           PROCEDURE Q DEFAULT COLLATION USING_NLS_COMP AS BEGIN NULL; END;
         BEGIN P(1, :B, :C); END;",
    );
    assert_eq!(count(&r, "plsqlFunctionDeclaration"), 1);
    assert_eq!(count(&r, "plsqlProcedureDeclaration"), 1);
    assert_eq!(count(&r, "plsqlFunctionDefinition"), 4);
    assert_eq!(count(&r, "plsqlProcedureDefinition"), 2);
    assert_eq!(count(&r, "plsqlParameter"), 8);
    assert_eq!(nodes(&r, "deterministic"), ["DETERMINISTIC"]);
    assert_eq!(nodes(&r, "resultCache"), ["RESULT_CACHE RELIES_ON (EMP, DEPT)"]);
    assert_eq!(nodes(&r, "parallelEnable"), ["PARALLEL_ENABLE (PARTITION C BY HASH (A, B))"]);
    assert_eq!(nodes(&r, "pipelined"), ["PIPELINED"]);
    assert_eq!(nodes(&r, "sqlMacro"), ["SQL_MACRO (TYPE => TABLE)", "SQL_MACRO(SCALAR)"]);
    assert_eq!(nodes(&r, "accessibleBy"), ["ACCESSIBLE BY (PROCEDURE Q, PACKAGE SCOTT.PK)"]);
    assert_eq!(nodes(&r, "invokerRights"), ["AUTHID DEFINER"]);
    assert_eq!(nodes(&r, "defaultCollation"), ["DEFAULT COLLATION USING_NLS_COMP"]);
}

/// Call Specification (p. 24): Java, C (LANGUAGE C and EXTERNAL, with its parameters) and MLE.
#[test]
fn call_specifications() {
    let r = block(
        "DECLARE
           FUNCTION J (S VARCHAR2) RETURN NUMBER AS LANGUAGE JAVA NAME 'Util.length(java.lang.String) return int';
           PROCEDURE C1 (X BINARY_INTEGER) AS LANGUAGE C NAME C1X LIBRARY LIB1 WITH CONTEXT PARAMETERS (CONTEXT, X INDICATOR SHORT, X, RETURN INDICATOR);
           PROCEDURE C2 IS EXTERNAL LIBRARY SCOTT.LIB2 NAME C2 AGENT IN (X);
           FUNCTION M (A NUMBER) RETURN NUMBER AS MLE MODULE JSMOD SIGNATURE 'm(number)';
           FUNCTION L RETURN NUMBER AS MLE LANGUAGE JAVASCRIPT PURE 'return 1;';
         BEGIN NULL; END;",
    );
    assert_eq!(count(&r, "plsqlCallSpecification"), 5);
    assert_eq!(count(&r, "plsqlExternalParameter"), 4);
}

/// The pragmas of chapter 14: AUTONOMOUS_TRANSACTION (p. 11), COVERAGE (p. 46), DEPRECATE (p. 57),
/// EXCEPTION_INIT (p. 72), INLINE (p. 115), RESTRICT_REFERENCES (p. 150), SERIALLY_REUSABLE
/// (p. 164), SUPPRESSES_WARNING_6009 (p. 180) and UDF (p. 187).
#[test]
fn pragmas() {
    let r = block(
        "DECLARE
           PRAGMA AUTONOMOUS_TRANSACTION;
           E EXCEPTION;
           PRAGMA EXCEPTION_INIT(E, -60);
           PRAGMA SERIALLY_REUSABLE;
           PRAGMA DEPRECATE (F, 'Use G');
           FUNCTION F RETURN NUMBER;
           PRAGMA RESTRICT_REFERENCES (F, WNDS, RNPS);
           PRAGMA RESTRICT_REFERENCES (DEFAULT, TRUST);
           PRAGMA INLINE (F, 'YES');
           PRAGMA UDF;
           PRAGMA SUPPRESSES_WARNING_6009 (F);
         BEGIN
           PRAGMA COVERAGE ('NOT_FEASIBLE_START');
           NULL;
         END;",
    );
    assert_eq!(nodes(&r, "autonomousTransaction"), ["AUTONOMOUS_TRANSACTION"]);
    assert_eq!(nodes(&r, "exceptionInit"), ["EXCEPTION_INIT(E, -60)"]);
    assert_eq!(nodes(&r, "seriallyReusable"), ["SERIALLY_REUSABLE"]);
    assert_eq!(nodes(&r, "deprecate"), ["DEPRECATE (F, 'Use G')"]);
    assert_eq!(count(&r, "restrictReferences"), 2);
    assert_eq!(nodes(&r, "inline"), ["INLINE (F, 'YES')"]);
    assert_eq!(nodes(&r, "udf"), ["UDF"]);
    assert_eq!(nodes(&r, "suppressesWarning6009"), ["SUPPRESSES_WARNING_6009 (F)"]);
    assert_eq!(nodes(&r, "coverage"), ["COVERAGE ('NOT_FEASIBLE_START')"]);
}

/// DEPRECATE has its parentheses always (deprecate_pragma, 13-56 of the Language Reference 12.2; p. 58 of
/// 26), and SUPPRESSES_WARNING_6009 is spelt so in 20 to 26 (14-183 of 20, 14-177 of 21, p. 180 of 26),
/// never SUPPRESS_WARNING_6009: neither is a pragma. PRAGMA is a keyword, not a reserved word
/// (Table D-2 of 26), so `PRAGMA DEPRECATE;` is a variable PRAGMA of a type DEPRECATE.
#[test]
fn pragmas_as_the_books_have_them() {
    for wrong in ["PRAGMA DEPRECATE;", "PRAGMA SUPPRESS_WARNING_6009 (F);"] {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    EXEC SQL EXECUTE DECLARE {wrong} BEGIN NULL; END; END-EXEC.\n    STOP RUN.\n"
        );
        let r = free(&source);
        assert_eq!(nodes(&r, "plsqlPragma"), Vec::<String>::new(), "{wrong}");
    }
}

/// Assignment Statement (p. 8) to variables, fields, elements of collections and host variables
/// with indicators; procedure calls and Collection Method Invocation (p. 31); NULL Statement
/// (p. 128).
#[test]
fn assignments_and_calls() {
    let r = block(
        "BEGIN
           N := 1;
           R.A.B := 2;
           LIST(3) := 'X';
           M(I).F := N;
           :X:IX := 'A';
           LOG('done');
           DBMS_OUTPUT.PUT_LINE(N);
           P;
           LIST.DELETE;
           LIST.DELETE(1, 3);
           LIST.EXTEND(2);
           LIST.TRIM;
           NULL;
         END;",
    );
    assert_eq!(nodes(&r, "plsqlAssignment"), ["N := 1;", "R.A.B := 2;", "LIST(3) := 'X';", "M(I).F := N;", ":X:IX := 'A';"]);
    assert_eq!(
        nodes(&r, "plsqlCall"),
        ["LOG('done');", "DBMS_OUTPUT.PUT_LINE(N);", "P;", "LIST.DELETE;", "LIST.DELETE(1, 3);", "LIST.EXTEND(2);", "LIST.TRIM;"]
    );
    assert_eq!(nodes(&r, "plsqlNull"), ["NULL;"]);
}

/// IF Statement (p. 112) and CASE Statement (p. 27), simple and searched, with a label after
/// END CASE, and dangling predicates after WHEN (CASE Statement, p. 27).
#[test]
fn conditions() {
    let r = block(
        "BEGIN
           IF I > 10 THEN NULL; ELSIF MOD(I, 2) = 0 THEN N := 0; ELSIF B THEN NULL; ELSE N := N + I; END IF;
           CASE :KIND WHEN 1 THEN :X := 'A'; WHEN 2, 3 THEN NULL; ELSE RAISE E; END CASE;
           CASE WHEN N > 1 THEN NULL; WHEN N IS NULL THEN N := 0; END CASE;
           CASE N WHEN < 0 THEN NULL; WHEN IS NULL THEN NULL; WHEN BETWEEN 1 AND 9, IN (10, 20) THEN NULL; END CASE C;
         END;",
    );
    assert_eq!(count(&r, "plsqlIf"), 1);
    assert_eq!(count(&r, "plsqlCase"), 3);
    assert_eq!(nodes(&r, "plsqlSelector"), [":KIND", "N"]);
    assert_eq!(nodes(&r, "danglingPredicate"), ["< 0", "IS NULL", "BETWEEN 1 AND 9", "IN (10, 20)"]);
}

/// Basic LOOP Statement (p. 12), WHILE LOOP Statement (p. 189), FOR LOOP Statement (p. 98) with
/// REVERSE, Cursor FOR LOOP Statement (p. 49), and EXIT (p. 80) and CONTINUE (p. 44) with labels
/// and WHEN.
#[test]
fn loops() {
    let r = block(
        "BEGIN
           <<OUTER>>
           FOR I IN 1 .. :COUNT LOOP
             IF I > 10 THEN EXIT OUTER; END IF;
             CONTINUE WHEN I = 2;
             CONTINUE OUTER WHEN I = 3;
           END LOOP OUTER;
           FOR J IN 1..10 LOOP NULL; END LOOP;
           FOR J IN REVERSE 1 .. N LOOP NULL; END LOOP;
           WHILE N > 0 LOOP N := N - 1; EXIT WHEN N = 5; END LOOP;
           LOOP NULL; EXIT; END LOOP;
           FOR R IN (SELECT A FROM T2) LOOP N := N + 1; END LOOP;
           FOR R IN CE(10) LOOP NULL; END LOOP;
         END;",
    );
    assert_eq!(count(&r, "plsqlForLoop"), 5);
    assert_eq!(count(&r, "plsqlWhileLoop"), 1);
    assert_eq!(count(&r, "plsqlLoop"), 7);
    assert_eq!(count(&r, "stepped"), 3);
    assert_eq!(nodes(&r, "reverse"), ["REVERSE"]);
    assert_eq!(nodes(&r, "cursorIteration"), ["(SELECT A FROM T2)"]);
    assert_eq!(nodes(&r, "plsqlExit"), ["EXIT OUTER;", "EXIT WHEN N = 5;", "EXIT;"]);
    assert_eq!(nodes(&r, "plsqlContinue"), ["CONTINUE WHEN I = 2;", "CONTINUE OUTER WHEN I = 3;"]);
}

/// Iterator (p. 119), of 20 ("PL/SQL Extended Iterators", 1.1.1 of its Language Reference) and
/// 21: more than one control, BY, WHILE and WHEN, REPEAT, VALUES OF, INDICES OF and PAIRS OF,
/// MUTABLE, a type of the iterand, two iterands, and a query run by EXECUTE IMMEDIATE.
#[test]
fn iterators() {
    let r = block(
        "BEGIN
           FOR I IN 1 .. 3, 10 .. 30 BY 10 LOOP NULL; END LOOP;
           FOR I MUTABLE PLS_INTEGER IN 1, REPEAT I * 2 WHILE I < 100 LOOP NULL; END LOOP;
           FOR I IN 1 .. 10 WHEN MOD(I, 2) = 0 LOOP NULL; END LOOP;
           FOR V IN VALUES OF LIST LOOP NULL; END LOOP;
           FOR I IN INDICES OF LIST LOOP NULL; END LOOP;
           FOR K, V IN PAIRS OF LIST LOOP NULL; END LOOP;
           FOR V IN VALUES OF (EXECUTE IMMEDIATE 'SELECT A FROM T' USING N) LOOP NULL; END LOOP;
           FOR V IN VALUES OF (SELECT A FROM T) LOOP NULL; END LOOP;
         END;",
    );
    assert_eq!(count(&r, "plsqlForLoop"), 8);
    assert_eq!(count(&r, "plsqlIterationControl"), 10);
    assert_eq!(nodes(&r, "by"), ["BY 10"]);
    assert_eq!(nodes(&r, "repeat"), ["REPEAT I * 2"]);
    assert_eq!(nodes(&r, "whileClause"), ["WHILE I < 100"]);
    assert_eq!(nodes(&r, "whenClause"), ["WHEN MOD(I, 2) = 0"]);
    assert_eq!(nodes(&r, "mutable"), ["MUTABLE"]);
    assert_eq!(count(&r, "valuesOf"), 3);
    assert_eq!(count(&r, "indicesOf"), 1);
    assert_eq!(count(&r, "pairsOf"), 1);
    assert_eq!(count(&r, "plsqlDynamicSql"), 1);
}

/// GOTO Statement (p. 108), RAISE Statement (p. 146), RETURN Statement (p. 154), PIPE ROW
/// Statement (p. 135), and Exception Handler (p. 75) with OR and OTHERS.
#[test]
fn transfers_of_control() {
    let r = block(
        "DECLARE
           FUNCTION F RETURN NUMBER IS BEGIN RETURN 1; END;
           PROCEDURE P IS BEGIN RETURN; END;
         BEGIN
           GOTO L;
           <<L>> NULL;
           PIPE ROW (R);
           RAISE E;
           RAISE SCOTT.PK.E;
         EXCEPTION
           WHEN E OR TOO_MANY_ROWS THEN ROLLBACK; RAISE;
           WHEN OTHERS THEN :ERR := SQLCODE;
         END;",
    );
    assert_eq!(nodes(&r, "plsqlGoto"), ["GOTO L;"]);
    assert_eq!(nodes(&r, "plsqlReturn"), ["RETURN 1;", "RETURN;"]);
    assert_eq!(nodes(&r, "plsqlPipeRow"), ["PIPE ROW (R);"]);
    assert_eq!(nodes(&r, "plsqlRaise"), ["RAISE E;", "RAISE SCOTT.PK.E;", "RAISE;"]);
    assert_eq!(count(&r, "plsqlHandler"), 2);
}

/// EXECUTE IMMEDIATE Statement (p. 77) with INTO, BULK COLLECT INTO, USING with IN, OUT and IN OUT,
/// and RETURNING INTO (RETURNING INTO Clause, p. 155).
#[test]
fn execute_immediate() {
    let r = block(
        "BEGIN
           EXECUTE IMMEDIATE S;
           EXECUTE IMMEDIATE 'SELECT A FROM T3 WHERE B = :1' INTO :A USING IN :B, OUT :C;
           EXECUTE IMMEDIATE 'SELECT A FROM T3' BULK COLLECT INTO LIST;
           EXECUTE IMMEDIATE 'DELETE FROM T WHERE A = :1 RETURNING B INTO :2' USING N, IN OUT M RETURNING INTO X;
           EXECUTE IMMEDIATE 'BEGIN P; END;' || :X;
         END;",
    );
    assert_eq!(count(&r, "plsqlExecuteImmediate"), 5);
    assert_eq!(
        nodes(&r, "plsqlDynamicText"),
        ["S", "'SELECT A FROM T3 WHERE B = :1'", "'SELECT A FROM T3'", "'DELETE FROM T WHERE A = :1 RETURNING B INTO :2'", "'BEGIN P; END;' || :X"]
    );
    assert_eq!(nodes(&r, "plsqlInto"), ["INTO :A", "BULK COLLECT INTO LIST", "INTO X"]);
    assert_eq!(nodes(&r, "bulkCollect"), ["BULK COLLECT"]);
    assert_eq!(nodes(&r, "plsqlBind"), ["IN :B", "OUT :C", "N", "IN OUT M"]);
}

/// OPEN Statement (p. 128), OPEN FOR Statement (p. 130) with a query or its text and USING, FETCH
/// Statement (p. 96) with BULK COLLECT and LIMIT, and CLOSE Statement (p. 30), of cursors, cursor
/// variables and host cursor variables.
#[test]
fn cursors() {
    let r = block(
        "BEGIN
           OPEN CE(10);
           OPEN C1;
           FETCH CE INTO :NAME;
           FETCH C1 INTO R.A, R.B;
           FETCH C1 BULK COLLECT INTO LIST LIMIT 100;
           CLOSE CE;
           OPEN :CV FOR SELECT * FROM DEPT;
           OPEN CV FOR 'SELECT * FROM EMP WHERE DEPTNO = :D' USING 10;
           FETCH :CV INTO :D;
           CLOSE :CV;
         END;",
    );
    assert_eq!(nodes(&r, "plsqlOpen"), ["OPEN CE(10);", "OPEN C1;"]);
    assert_eq!(count(&r, "plsqlOpenFor"), 2);
    assert_eq!(count(&r, "plsqlFetch"), 4);
    assert_eq!(nodes(&r, "plsqlClose"), ["CLOSE CE;", "CLOSE :CV;"]);
    assert_eq!(nodes(&r, "plsqlCursorName"), ["CE", "C1", "CE", "C1", "C1", "CE", ":CV", "CV", ":CV", ":CV"]);
    assert_eq!(nodes(&r, "plsqlSql"), ["SELECT * FROM DEPT"]);
}

/// The statements of SQL in PL/SQL (sql_statement of "Block", p. 15, and SELECT INTO Statement,
/// p. 161): queries with INTO, INSERT, UPDATE, DELETE, MERGE, LOCK TABLE, COMMIT, ROLLBACK,
/// SAVEPOINT and SET TRANSACTION; and FORALL Statement (p. 101) with SAVE EXCEPTIONS.
#[test]
fn statements_of_sql() {
    let r = block(
        "BEGIN
           SELECT ENAME, JOB INTO :EMP-NAME:IND-NAME, :JOB FROM EMP WHERE EMPNO = :EMPNO;
           WITH W AS (SELECT 1 N FROM DUAL) SELECT N INTO :EMP-NAME FROM W;
           SELECT EMPNO BULK COLLECT INTO LIST FROM EMP;
           INSERT INTO LOG VALUES (M);
           INSERT INTO LOG VALUES (M) RETURNING LOGID INTO X;
           UPDATE EMP SET SAL = SAL * 2 RETURNING SAL INTO :EMP-NAME, X;
           UPDATE EMP SET SAL = SAL * 2 WHERE CURRENT OF CE;
           DELETE FROM T4;
           LOCK TABLE EMP IN EXCLUSIVE MODE;
           SAVEPOINT S1;
           ROLLBACK TO S1;
           COMMIT;
           SET TRANSACTION READ ONLY;
           SET TRANSACTION ISOLATION LEVEL SERIALIZABLE NAME 'T';
           FORALL I IN 1 .. LIST.COUNT SAVE EXCEPTIONS DELETE FROM T WHERE A = LIST(I);
           FORALL I IN INDICES OF LIST BETWEEN 1 AND 10 INSERT INTO T VALUES (LIST(I));
           FORALL I IN VALUES OF IDX EXECUTE IMMEDIATE 'DELETE FROM T WHERE A = :1' USING LIST(I);
         END;",
    );
    assert_eq!(
        nodes(&r, "plsqlSql"),
        [
            "SELECT ENAME, JOB INTO :EMP-NAME:IND-NAME, :JOB FROM EMP WHERE EMPNO = :EMPNO",
            "WITH W AS (SELECT 1 N FROM DUAL) SELECT N INTO :EMP-NAME FROM W",
            "SELECT EMPNO BULK COLLECT INTO LIST FROM EMP",
            "INSERT INTO LOG VALUES (M)",
            "INSERT INTO LOG VALUES (M) RETURNING LOGID INTO X",
            "UPDATE EMP SET SAL = SAL * 2 RETURNING SAL INTO :EMP-NAME, X",
            "UPDATE EMP SET SAL = SAL * 2 WHERE CURRENT OF CE",
            "DELETE FROM T4",
            "LOCK TABLE EMP IN EXCLUSIVE MODE",
            "SAVEPOINT S1",
            "ROLLBACK TO S1",
            "COMMIT",
            "DELETE FROM T WHERE A = LIST(I)",
            "INSERT INTO T VALUES (LIST(I))",
        ]
    );
    assert_eq!(count(&r, "plsqlSetTransaction"), 2);
    assert_eq!(count(&r, "plsqlForall"), 3);
}

/// Expression (p. 86) by Operator Precedence (ch. 3, Table 3-3, p. 28): ** binds tighter than the
/// signs, which bind tighter than * and /, then +, - and ||, then the comparisons, NOT, AND, OR.
#[test]
fn precedence_of_operators() {
    let r = block("BEGIN B := NOT A = 1 AND C OR D; X := - 2 ** 2 * 3 + 4 || 'A'; END;");
    // OR of (AND of (NOT (A = 1)) and C) and D.
    let or = nodes(&r, "plsqlExpression");
    assert!(or.contains(&"NOT A = 1 AND C OR D".to_string()), "{or:?}");
    assert_eq!(nodes(&r, "plsqlAnd")[0], "NOT A = 1 AND C");
    assert_eq!(nodes(&r, "plsqlNot")[0], "NOT A = 1");
    assert_eq!(nodes(&r, "plsqlComparison")[0..2], ["A = 1", "C"]);
    // + of (* of (- (2 ** 2)) and 3) and 4, then || 'A'.
    let terms = nodes(&r, "plsqlTerm");
    assert!(terms.contains(&"- 2 ** 2 * 3".to_string()), "{terms:?}");
    let powers = nodes(&r, "plsqlPower");
    assert!(powers.contains(&"2 ** 2".to_string()), "{powers:?}");
}

/// Expression (p. 86): the forms of boolean_expression (IS [NOT] NULL, [NOT] BETWEEN, [NOT] IN,
/// [NOT] LIKE with ESCAPE, the relational operators), the comparisons of collections (ch. 6,
/// "Collection Comparisons", p. 27), Implicit Cursor Attribute (p. 113), Named Cursor Attribute
/// (p. 125), CASE expressions, literals (ch. 3, "Literals", p. 10), the functions of SQL whose
/// arguments are no list (ch. 3, "SQL Functions in PL/SQL Expressions", p. 47), and Qualified
/// Expression (p. 141).
#[test]
fn expressions() {
    let r = block(
        "BEGIN
           B := A IS NOT NULL AND A NOT BETWEEN 1 AND 2 AND A IN (1, 2) AND S NOT LIKE 'A\\_%' ESCAPE '\\';
           B := A <> 1 OR A != 1 OR A ~= 1 OR A ^= 1 OR A <= 1 OR A >= 1 OR A < 1 OR A > 1;
           B := L IS EMPTY OR L IS NOT A SET OR 1 MEMBER OF L OR L NOT SUBMULTISET OF M;
           B := SQL%FOUND OR SQL%NOTFOUND OR C%ISOPEN OR C%ROWCOUNT > 0 OR SQL%BULK_ROWCOUNT(1) > 0;
           N := SQL%BULK_EXCEPTIONS.COUNT + SQL%BULK_EXCEPTIONS(1).ERROR_INDEX;
           N := CASE WHEN A = 1 THEN 1 WHEN A = 2 THEN 2 ELSE 3 END;
           N := CASE A WHEN 1 THEN 10 ELSE 20 END;
           N := 1.5 + .5 + 1E10 + 1.5E-3 + 2.0F + 3D + 1. ;
           S := N'abc' || 'it''s';
           B := TRUE AND NOT FALSE;
           D := DATE '2026-12-18' + INTERVAL '3' DAY + INTERVAL '1-2' YEAR TO MONTH;
           T := TIMESTAMP '2026-12-18 10:00:00';
           N := CAST(S AS NUMBER) + EXTRACT(YEAR FROM D);
           S := TRIM(BOTH ' ' FROM S) || TRIM(S) || TRIM(LEADING FROM S);
           R := PAIR(A => 1, B => 'X');
           L := LIST(1, 2, 3);
           L := LIST(1 => 'A', 2 | 3 => 'B', OTHERS => 'C');
           L := LIST(FOR I IN 1 .. 3 => I * I);
           N := (SELECT COUNT(*) FROM T);
           N := (A + 1) * F(A, B => 2);
           N := X.Y@REMOTE;
         END;",
    );
    assert_eq!(count(&r, "plsqlAssignment"), 21);
    assert_eq!(count(&r, "plsqlCaseExpression"), 2);
    assert_eq!(nodes(&r, "cursorAttribute"), ["%ISOPEN", "%ROWCOUNT"]);
    assert_eq!(nodes(&r, "bulkRowcount"), ["BULK_ROWCOUNT(1)"]);
    assert_eq!(count(&r, "bulkExceptions"), 2);
    assert_eq!(count(&r, "plsqlSpecialFunction"), 5);
    assert_eq!(nodes(&r, "others"), ["OTHERS => 'C'"]);
    assert_eq!(nodes(&r, "iteratorChoice"), ["FOR I IN 1 .. 3 => I * I"]);
    assert_eq!(count(&r, "named"), 5);
}

/// Text after EXECUTE BEGIN which is no block by the diagrams of "Block" (p. 15) is still a block
/// of Pro*COBOL (E-28, ch. 6), and not the EXECUTE of a statement named BEGIN: its statements of
/// SQL and its host variables are known, and the rest is unknown, which is reported.
#[test]
fn text_which_is_no_block() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    EXEC SQL EXECUTE BEGIN :Q FROB; DELETE FROM T1; END; END-EXEC.\n    STOP RUN.\n";
    let r = free(source);
    assert_eq!(nodes(&r, "plsqlBlockStatement"), ["EXECUTE BEGIN :Q FROB; DELETE FROM T1; END"]);
    assert_eq!(nodes(&r, "plsqlBlock"), Vec::<String>::new());
    assert_eq!(nodes(&r, "executeStatement"), Vec::<String>::new());
    assert_eq!(nodes(&r, "hostParameterSpecification"), [":Q"]);
    assert_eq!(nodes(&r, "plsqlSql"), ["DELETE FROM T1"]);
    let mut s = Vec::new();
    skipped(r.tree.as_ref().unwrap(), &mut s);
    assert_eq!(s, ["BEGIN", "FROB", ";", ";", "END"]);
}

/// "INSERT Statement Extensions" (p. 118) and "UPDATE Statement Extensions" (p. 188): VALUES record
/// and SET ROW = record, with WHERE CURRENT OF; with a list of values it is the INSERT of SQL.
#[test]
fn records_in_insert_and_update() {
    let r = block(
        "BEGIN
           INSERT INTO T VALUES R;
           INSERT INTO T X VALUES R;
           UPDATE T SET ROW = R WHERE K = 1;
           UPDATE T SET ROW = R WHERE CURRENT OF C;
           INSERT INTO T VALUES (1, 2);
         END;",
    );
    assert_eq!(nodes(&r, "plsqlInsertRecord"), ["INSERT INTO T VALUES R", "INSERT INTO T X VALUES R"]);
    assert_eq!(nodes(&r, "plsqlUpdateRow"), ["UPDATE T SET ROW = R WHERE K = 1", "UPDATE T SET ROW = R WHERE CURRENT OF C"]);
    assert_eq!(count(&r, "insertStatement"), 1);
}

/// The MULTISET operators on nested tables ("Assigning Set Operation Results to Nested Table
/// Variables", ch. 6, p. 24 of LR 26).
#[test]
fn multiset_operators() {
    let r = block(
        "BEGIN
           A := B MULTISET UNION C;
           A := B MULTISET INTERSECT DISTINCT C MULTISET EXCEPT ALL D;
         END;",
    );
    assert_eq!(nodes(&r, "multiset"), ["MULTISET UNION C", "MULTISET INTERSECT DISTINCT C", "MULTISET EXCEPT ALL D"]);
}

/// Conditional compilation (ch. 3, pp. 55 and 56 of LR 26): selection directives among the
/// declarations and among the statements, an error directive, and inquiry directives as values.
#[test]
fn conditional_compilation() {
    let r = block(
        "DECLARE
           $IF $$DEBUG $THEN D BOOLEAN := TRUE; $ELSE D BOOLEAN := FALSE; $END
         BEGIN
           $IF DBMS_DB_VERSION.VER_LE_10 $THEN NULL;
           $ELSIF $$PLSQL_LINE > 1 $THEN X := $$PLSQL_UNIT;
           $ELSE $ERROR 'not supported: ' || $$PLSQL_UNIT $END
           $END
         END;",
    );
    assert_eq!(count(&r, "plsqlItemSelection"), 1);
    assert_eq!(count(&r, "plsqlSelection"), 1);
    assert_eq!(nodes(&r, "plsqlErrorDirective"), ["$ERROR 'not supported: ' || $$PLSQL_UNIT $END"]);
    assert_eq!(nodes(&r, "inquiryDirective"), ["$$DEBUG", "$$PLSQL_LINE", "$$PLSQL_UNIT", "$$PLSQL_UNIT"]);
}

/// Static expressions as lengths, precisions and scales ("Static Expressions", 2-49 of the
/// Language Reference 12.2); literals stay literals.
#[test]
fn static_expressions_as_sizes() {
    let r = block(
        "DECLARE
           N CONSTANT PLS_INTEGER := 10;
           S VARCHAR2(N * 2);
           D NUMBER(N, 2);
           T TIMESTAMP(N) WITH TIME ZONE;
           V VARCHAR2(10 CHAR);
           W NUMBER(7, -2);
         BEGIN NULL; END;",
    );
    assert_eq!(nodes(&r, "staticExpression"), ["N * 2", "N", "N"]);
}

/// "VECTOR Data Type" (ch. 4, p. 14 of LR 26): dimension, format and storage, each may be *.
#[test]
fn vectors() {
    let r = block(
        "DECLARE
           V1 VECTOR;
           V2 VECTOR(3, FLOAT32);
           V3 VECTOR(*, INT8);
           V4 VECTOR(*, *, SPARSE);
         BEGIN NULL; END;",
    );
    assert_eq!(nodes(&r, "vector"), ["VECTOR(3, FLOAT32)", "VECTOR(*, INT8)", "VECTOR(*, *, SPARSE)"]);
}

/// The SQL/JSON functions in PL/SQL expressions, whose syntax is that of the SQL Language
/// Reference 26: json_value::= (p. 266), json_query::= (p. 229) and json_exists_condition::= (p.
/// 34), with the clauses of the earlier releases merged in them. PL/SQL has them from 12.2 ("SQL
/// Functions in PL/SQL Expressions", 2-46 of LR 12.2).
#[test]
fn json_functions() {
    let r = block(
        "BEGIN
           X := JSON_VALUE(DOC, '$.a' RETURNING VARCHAR2(10 CHAR) ERROR ON ERROR DEFAULT 'X' ON EMPTY IGNORE ON MISMATCH (MISSING DATA) TYPE ( STRICT ));
           X := JSON_VALUE(DOC FORMAT JSON, '$.a' RETURNING NUMBER(10, 2) DEFAULT 0 ON ERROR NULL ON EMPTY ERROR ON MISMATCH ( TYPE ERROR ) TYPE ( LAX ));
           X := JSON_VALUE(DOC, '$.a' RETURNING CLOB ASCII);
           X := JSON_VALUE(DOC, '$.a' RETURNING DATE TRUNCATE TIME);
           X := JSON_VALUE(DOC, '$.a' RETURNING BOOLEAN);
           X := JSON_VALUE(DOC, '$.a' RETURNING ALLOW BOOLEAN TO NUMBER);
           X := JSON_VALUE(DOC, '$.a' RETURNING SDO_GEOMETRY);
           X := JSON_VALUE(DOC, '$.a' RETURNING T.GEO USING CASE_SENSITIVE MAPPING);
           X := JSON_QUERY(DOC, '$.a' RETURNING CLOB PRETTY ASCII WITHOUT ARRAY WRAPPER ERROR ON ERROR NULL ON EMPTY);
           X := JSON_QUERY(DOC, '$.a' PASSING N AS \"N\" RETURNING VECTOR DISALLOW SCALARS WITH CONDITIONAL ARRAY WRAPPER KEEP QUOTES ON SCALAR STRING EMPTY ARRAY ON ERROR EMPTY OBJECT ON EMPTY ERROR ON MISMATCH TYPE ( LAX ));
           IF JSON_EXISTS(DOC, '$.a' PASSING N AS \"N\" TRUE ON ERROR TYPE ( STRICT ) FALSE ON EMPTY) THEN NULL; END IF;
         END;",
    );
    assert_eq!(count(&r, "jsonValue"), 8);
    assert_eq!(count(&r, "jsonQuery"), 2);
    assert_eq!(count(&r, "jsonExists"), 1);
    assert_eq!(nodes(&r, "jsonTime"), ["TRUNCATE TIME"]);
    assert_eq!(nodes(&r, "jsonTypeMode"), ["TYPE ( STRICT )", "TYPE ( LAX )", "TYPE ( LAX )", "TYPE ( STRICT )"]);
}

/// The other SQL/JSON functions and conditions in PL/SQL expressions, by the diagrams of the SQL
/// Language Reference 26 (json_object::=, p. 221; json_array::=, p. 213; json_arrayagg::=, p. 216;
/// json_objectagg::=, p. 227; json_serialize::=, p. 237; json_transform::=, p. 253; json_dataguide::=,
/// p. 218; json_mergepatch::=, p. 220; json_scalar::=, p. 236; json_table::=, p. 241; IS_JSON_condition,
/// JSON_EQUAL_condition and JSON_TEXTCONTAINS_condition of chapter 6, pp. 30 to 36).
#[test]
fn other_json_functions() {
    let r = block(
        "BEGIN
           X := JSON_OBJECT('a' VALUE A FORMAT JSON, KEY 'b' VALUE B ABSENT ON NULL RETURNING VARCHAR2(100) STRICT WITH UNIQUE KEYS);
           X := JSON_OBJECT(*);
           X := JSON_OBJECT('a' : A, T.*);
           X := JSON_ARRAY(A FORMAT JSON, B NULL ON NULL RETURNING CLOB STRICT);
           X := JSON_ARRAYAGG(A FORMAT JSON ORDER BY A DESC NULLS LAST ABSENT ON NULL RETURNING JSON STRICT) FILTER (WHERE A > 0);
           X := JSON_OBJECTAGG(KEY 'a' VALUE A NULL ON NULL RETURNING BLOB WITH UNIQUE KEYS);
           X := JSON_SERIALIZE(D RETURNING VARCHAR2(10) PRETTY ASCII ORDERED TRUNCATE EMPTY ARRAY ON ERROR);
           X := JSON_TRANSFORM(D, SET '$.a' = 1, REMOVE '$.b' TYPE (LAX) PASSING N AS \"N\" RETURNING JSON);
           X := JSON_DATAGUIDE(D, 1, 2);
           X := JSON_MERGEPATCH(D, P RETURNING CLOB PRETTY ASCII TRUNCATE ERROR ON ERROR);
           X := JSON_SCALAR(A JSON NULL ON NULL ERROR ON ERROR EMPTY STRING ON NULL);
           IF D IS NOT JSON FORMAT JSON STRICT DISALLOW SCALARS WITH UNIQUE KEYS THEN NULL; END IF;
           IF D IS JSON (OBJECT, SCALAR) VALIDATE '{}' THEN NULL; END IF;
           IF JSON_EQUAL(A, B) AND JSON_TEXTCONTAINS(D, '$.a', 'x') THEN NULL; END IF;
           X := JSON_TABLE(D, '$' COLUMNS (A NUMBER PATH '$.a', NESTED PATH '$.b' COLUMNS (B FOR ORDINALITY)));
           IF D IS JSON (STRICT) THEN NULL; END IF;
           X := JSON {'a' : A, 'b' VALUE JSON [A, B ABSENT ON NULL] RETURNING JSON};
           SELECT JSON_ARRAY(SELECT A FROM T ORDER BY A RETURNING CLOB) INTO X FROM DUAL;
         END;",
    );
    assert_eq!(count(&r, "jsonConstructor"), 2);
    assert_eq!(count(&r, "jsonObjectBraces"), 1);
    assert_eq!(count(&r, "jsonArrayBrackets"), 1);
    assert_eq!(count(&r, "jsonArrayQuery"), 1);
    assert_eq!(count(&r, "jsonObject"), 3);
    assert_eq!(count(&r, "jsonArray"), 2);
    assert_eq!(count(&r, "jsonArrayagg"), 1);
    assert_eq!(count(&r, "jsonObjectagg"), 1);
    assert_eq!(count(&r, "jsonSerialize"), 1);
    assert_eq!(count(&r, "jsonTransform"), 1);
    assert_eq!(count(&r, "jsonDataguide"), 1);
    assert_eq!(count(&r, "jsonMergepatch"), 1);
    assert_eq!(count(&r, "jsonScalar"), 1);
    assert_eq!(count(&r, "isJsonTail"), 3);
    assert_eq!(count(&r, "jsonTable"), 1);
    assert_eq!(count(&r, "jsonNestedPath"), 1);
    assert_eq!(nodes(&r, "jsonOperationName"), ["SET", "REMOVE"]);
    assert_eq!(count(&r, "jsonEqual"), 1);
    assert_eq!(count(&r, "jsonTextcontains"), 1);
    assert_eq!(nodes(&r, "jsonFilter"), ["FILTER (WHERE A > 0)"]);
    assert_eq!(nodes(&r, "jsonIsValidate"), ["VALIDATE '{}'"]);
}

/// A host table of Pro*COBOL in a block is a PL/SQL table of INDEX BY BINARY_INTEGER (Pro*COBOL
/// Programmer's Guide 10.2, 6-10 to 6-13), so that `:T(i)` is an element of it, in a statement
/// and in an expression, and the block may take `:T` whole as well (measured on Oracle Database
/// Free 23.26.4: :1(2) := :1(1) and LENGTH(:1(3))).
#[test]
fn host_tables_in_blocks() {
    let r = block("BEGIN :H1(2) := :H1(1); :H2 := LENGTH(:H1(3)); :H1 := NULL; END;");
    assert_eq!(count(&r, "plsqlHostParameter"), 5);
    assert_eq!(count(&r, "hostParameterName"), 5);
}

/// A range and a difference of host variables without blanks: FORALL i IN :lower..:upper (PL/SQL Language Reference 19, Example
/// 12-28, "Anonymous Block Bulk-Binds Input Host Array"), and :A-:B, as a word of COBOL does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68).
#[test]
fn ranges_and_differences_of_host_variables() {
    let r = block(
        "BEGIN
           FORALL I IN :LO-1..:HI-X DELETE FROM T WHERE A = :DEPTS(I);
           FOR J IN :LO..:HI LOOP :N := :HI-:LO; END LOOP;
         END;",
    );
    assert_eq!(nodes(&r, "hostParameterName"), [":LO-1", ":HI-X", ":DEPTS", ":LO", ":HI", ":N", ":HI", ":LO"]);
    // With another colon after the difference.
    let r = block("BEGIN P(:A-:B,:C); :N := :A-:B-:C; :S := :A-:B||':'; END;");
    assert_eq!(nodes(&r, "hostParameterName"), [":A", ":B", ":C", ":N", ":A", ":B", ":C", ":S", ":A", ":B"]);
    // With parentheses after the minus, in PL/SQL and in SQL. An element of a host table stays one.
    let r = block("BEGIN :N := :A-(:B); :N := :G.A-(:B-:C)*2; :N := :T(1)-(1); DELETE FROM T WHERE K = :A-(:B); END;");
    assert_eq!(nodes(&r, "hostParameterName"), [":N", ":A", ":B", ":N", ":G.A", ":B", ":C", ":N", ":T", ":A", ":B"]);
    assert_eq!(nodes(&r, "plsqlArguments"), ["(1)"]);
    // With indicators, and with a name of the block in the parentheses.
    let r = block("BEGIN :N := :A-:B:C; :N := :A:I-:B:C; :N := :A-(X); :N := :A-(X)-:B; END;");
    assert_eq!(nodes(&r, "hostParameterSpecification"), [":N", ":A", ":B:C", ":N", ":A:I", ":B:C", ":N", ":A", ":N", ":A", ":B"]);
    assert_eq!(count(&r, "plsqlArguments"), 0);
}

/// The interpreter of PL/SQL (cobaltite-plsql) parses a block when it executes it, with a parser
/// of its own; it takes nothing which this grammar does not: each block of its cases which it
/// parses is a block here as well. Its bind variables `:1`, `:2` are host variables `:H1`, `:H2`
/// here, as a host variable of COBOL is no number.
#[test]
fn what_the_interpreter_parses_is_a_block_here() {
    use cobaltite_plsql::cases::Expect;
    use cobaltite_plsql::parser::{parse, Unparsed};
    use cobaltite_plsql::reserved::plsql_reserved;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../cobaltite-plsql/tests/cases");
    let mut checked = 0;
    for file in std::fs::read_dir(folder).unwrap().flatten().map(|e| e.path()) {
        for case in cobaltite_plsql::cases::read(&std::fs::read_to_string(&file).unwrap()).unwrap() {
            if matches!(parse(&case.block, plsql_reserved("26").0), Err(Unparsed::Syntax { .. } | Unparsed::NotYet { .. })) {
                continue;
            }
            // A block which does not compile, ORA-06550, is wrong for both, though the grammar
            // may see it sooner, as NOT NULL without := (Scalar Variable Declaration, LR 26).
            if matches!(case.expect, Expect::Error { code: 6550, .. } | Expect::Refused(_)) {
                continue;
            }
            // A literal over two lines is no literal of a line of COBOL, which this test puts the
            // block in; such a block comes to the interpreter as the text of dynamic SQL.
            let over_lines = cobaltite_plsql::lexer::tokens(&case.block)
                .unwrap()
                .iter()
                .any(|t| matches!(&t.kind, cobaltite_plsql::lexer::Kind::Text { value, .. } if value.contains('\n')));
            if over_lines {
                continue;
            }
            let (mut text, mut quote) = (String::new(), None);
            let mut chars = case.block.chars().peekable();
            while let Some(c) = chars.next() {
                text.push(c);
                match (quote, c) {
                    (None, '\'' | '"') => quote = Some(c),
                    (Some(q), _) if q == c => quote = None,
                    (None, ':') if chars.peek().is_some_and(char::is_ascii_digit) => text.push('H'),
                    _ => {}
                }
            }
            block(&text);
            checked += 1;
        }
    }
    assert!(checked > 0);
}

/// A line with `$` in column 1 of free format between EXEC SQL and END-EXEC is no directive of
/// Micro Focus where Pro*COBOL precompiles the program: it "accepts the host program as input,
/// translates the embedded SQL statements" and "generates a source program that you can compile"
/// (Pro*COBOL Programmer's Guide 10.2, "What is the Pro*COBOL Precompiler?", p. 1-1; the same for
/// COBSQL, BKDBDBCSQL of Enterprise Developer 2.2). So `$IF`, `$ELSE` and `$END` there are of PL/SQL,
/// its conditional compilation (PL/SQL User's Guide 10.2, p. 2-31), and stay in the block. Outside
/// the blocks they are of Micro Focus, also with Pro*COBOL. Without it, with OpenESQL or no
/// precompiler, the compiler takes them, as before: the pages of OpenESQL show `$IF` only outside
/// EXEC SQL (HRDBRHESQL0C, HRDBRHESQL18 of Visual COBOL 11.0) and do not tell of it inside.
#[test]
fn dollar_lines_in_blocks_of_pro_cobol() {
    use cobaltite_grammars::dialects::Dialect;
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    EXEC SQL EXECUTE\n    BEGIN\n\
                  $IF DBMS_DB_VERSION.VER_LE_10 $THEN\n    NULL;\n$ELSE\n    COMMIT;\n$END\n    END;\n    END-EXEC.\n\
                  $IF X DEFINED\n    DISPLAY 'X'.\n$END\n    STOP RUN.\n";
    let parse = |pro_cobol: Option<&str>| {
        let dialect = Dialect::from_name("MF").unwrap().with_pro_cobol(pro_cobol).unwrap();
        let config = ParserConfig { format: SourceFormat::FREE, dialect: Some(dialect), ..Default::default() };
        GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_string(source))
    };
    let pro = parse(Some(cobaltite_grammars::pro_cobol::LATEST));
    let block = nodes(&pro, "execSQLStatement");
    assert_eq!(block.len(), 1, "{block:?}");
    for line in ["$IF DBMS_DB_VERSION.VER_LE_10 $THEN", "NULL;", "$ELSE", "COMMIT;", "$END END;"] {
        assert!(block[0].contains(line), "{line}: {block:?}");
    }
    // Micro Focus has $IF X DEFINED after END-EXEC, and X is not defined.
    assert_eq!(nodes(&pro, "displayStatement"), [""; 0]);
    // Without Pro*COBOL, the directive phase still takes $ELSE and $END in column 1 of the block
    // as directives of Micro Focus; with it, none of the block is a directive.
    let directive_words = |r: &ParseResults| -> Vec<String> {
        r.tree
            .as_ref()
            .unwrap()
            .tokens()
            .into_iter()
            .filter(|t| t.has_tag(cobaltite_core::data::Tag::COMPILER_DIRECTIVE))
            .map(|t| t.text().to_string())
            .collect()
    };
    let mf = directive_words(&parse(None));
    assert!(mf.iter().any(|w| w.eq_ignore_ascii_case("ELSE")) || mf.iter().any(|w| w.contains("ELSE")), "{mf:?}");
    let pro = directive_words(&pro);
    assert!(!pro.iter().any(|w| w.contains("ELSE")), "{pro:?}");
}


/// Pro*COBOL embeds CREATE PACKAGE and CREATE PACKAGE BODY (Pro*COBOL Programmer's Guide 23,
/// "Creating Stored Subprograms", 6-16, and the CALL Example, 6-18; SQLWARN5, 8-10; PL/SQL Language
/// Reference 23, "CREATE PACKAGE Statement", 15-35 to 15-39, and "CREATE PACKAGE BODY Statement",
/// 15-39 to 15-41). The text is PL/SQL, where `:=` is an assignment and not a host variable.
#[test]
fn create_package_and_body_of_pro_cobol() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n\
        EXEC SQL CREATE OR REPLACE PACKAGE P AS\n  FUNCTION TWICE(N NUMBER) RETURN NUMBER;\nEND P;\nEND-EXEC.\n\
        EXEC SQL CREATE OR REPLACE PACKAGE BODY P AS\n  R NUMBER := 0;\n  FUNCTION TWICE(N NUMBER) RETURN NUMBER IS\n  BEGIN R := N * 2; RETURN R; END;\nEND P;\nEND-EXEC.\n\
        STOP RUN.\n";
    let r = free(source);
    let mut problems: Vec<String> = r.errors.iter().chain(&r.warnings).map(|m| m.to_string()).collect();
    if !r.valid {
        problems.push("not valid".into());
    }
    if let Some(t) = &r.tree {
        let mut s = Vec::new();
        skipped(t, &mut s);
        problems.extend(s.iter().map(|s| format!("skipped: {s}")));
    }
    assert_eq!(problems, Vec::<String>::new(), "{}", r.to_xml(false));
    assert_eq!(count(&r, "packageSpecification"), 1);
    assert_eq!(count(&r, "packageBodyDefinition"), 1);
    assert_eq!(nodes(&r, "plsqlAssignment"), ["R := N * 2;"]);
    assert_eq!(nodes(&r, "hostParameterSpecification"), Vec::<String>::new());
}

/// Quoted user-defined identifiers in expressions and calls (PL/SQL Language Reference 23, ch. 2,
/// "Quoted User-Defined Identifiers"; measured on Oracle Database Free 23.26.4: a block calls
/// `"SYS"."DBMS_RANDOM"."SEED"(1)` and reads `"SYS"."DBMS_RANDOM"."VALUE"`). A token in double
/// quotation marks is a delimited identifier here, and still a string of COBOL; a string literal of
/// SQL and PL/SQL is in single quotation marks.
#[test]
fn quoted_identifiers_in_expressions() {
    let r = block(
        "BEGIN \"DBMS_RANDOM\".\"SEED\"(1); :H1 := \"SYS\".\"DBMS_RANDOM\".\"VALUE\"; :H2 := SYS.\"DBMS_RANDOM\".\"VALUE\" + \"SYS\".DBMS_RANDOM.VALUE; :H3 := \"SYS\".\"DBMS_RANDOM\".\"STRING\"('U', 10) || 'x'; END;",
    );
    assert_eq!(count(&r, "plsqlCall"), 1);
    assert_eq!(count(&r, "plsqlReference"), 4);
    assert_eq!(count(&r, "delimitedIdentifier"), 11);
    assert_eq!(nodes(&r, "stringLiteral"), ["'U'", "'x'"]);
}
