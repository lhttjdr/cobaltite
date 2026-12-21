-- The case of every character in PL/SQL on Oracle Database (crates/cobaltite-plsql/src/case_map.rs).
-- Run with sqlplus -s; the output, as case1.out, goes to case_map.js. For the national character
-- set (case2.out) declare ch, u, l and i as NVARCHAR2, hx(s NVARCHAR2), and cast with TO_CHAR(s).
-- Lines: U cp hex (UPPER changes it), L cp hex (LOWER), I cp hex (INITCAP('a'||ch||'b') other than
-- 'A'||UPPER(ch)||'b' or 'B'), T cp hex (INITCAP(ch) other than UPPER(ch)), W first last (word characters).
set serveroutput on size unlimited
set linesize 32767 trimspool on feedback off
DECLARE
  ch VARCHAR2(8);
  u VARCHAR2(32);
  l VARCHAR2(32);
  i VARCHAR2(40);
  hi PLS_INTEGER; lo PLS_INTEGER;
  word BOOLEAN; prev BOOLEAN := FALSE; start_cp PLS_INTEGER;
  FUNCTION hx(s VARCHAR2) RETURN VARCHAR2 IS BEGIN RETURN RAWTOHEX(UTL_RAW.CAST_TO_RAW(s)); END;
BEGIN
  FOR cp IN 0 .. 1114111 LOOP
    CONTINUE WHEN cp BETWEEN 55296 AND 57343;
    IF cp < 65536 THEN
      ch := UNISTR('\' || LPAD(TO_CHAR(cp, 'FMXXXX'), 4, '0'));
    ELSE
      hi := 55296 + TRUNC((cp - 65536) / 1024);
      lo := 56320 + MOD(cp - 65536, 1024);
      ch := UNISTR('\' || TO_CHAR(hi, 'FMXXXX') || '\' || TO_CHAR(lo, 'FMXXXX'));
    END IF;
    IF cp > 0 THEN
      u := UPPER(ch); l := LOWER(ch);
      IF u <> ch OR u IS NULL THEN DBMS_OUTPUT.PUT_LINE('U ' || cp || ' ' || hx(u)); END IF;
      IF l <> ch OR l IS NULL THEN DBMS_OUTPUT.PUT_LINE('L ' || cp || ' ' || hx(l)); END IF;
      i := INITCAP('a' || ch || 'b');
      word := SUBSTR(i, -1) = 'b';
      IF i <> 'A' || UPPER(ch) || CASE WHEN word THEN 'b' ELSE 'B' END THEN
        DBMS_OUTPUT.PUT_LINE('I ' || cp || ' ' || hx(i));
      END IF;
      i := INITCAP(ch);
      IF i <> u THEN DBMS_OUTPUT.PUT_LINE('T ' || cp || ' ' || hx(i)); END IF;
    ELSE
      word := FALSE;
    END IF;
    IF word AND NOT prev THEN start_cp := cp; END IF;
    IF NOT word AND prev THEN DBMS_OUTPUT.PUT_LINE('W ' || start_cp || ' ' || (cp - 1)); END IF;
    prev := word;
  END LOOP;
  IF prev THEN DBMS_OUTPUT.PUT_LINE('W ' || start_cp || ' 1114111'); END IF;
END;
/
