from m5 import *
# whether the client tells of NULLs which a group function left out, ORA-24347, with the execution of a statement which is no query
ex("CREATE TABLE N7 (V NUMBER)")
ex("INSERT INTO N7 VALUES (NULL)")
ex("INSERT INTO N7 VALUES (5)")
ex("CREATE TABLE N7A AS SELECT SUM(V) S FROM N7")
ex("CREATE TABLE N7B AS SELECT SUM(X) S FROM (SELECT 1 X FROM DUAL UNION ALL SELECT NULL FROM DUAL)")
ex("CREATE TABLE N7C AS SELECT COUNT(V) S FROM N7 GROUP BY V")
ex("INSERT INTO N7 SELECT SUM(V) FROM N7")
print(when("SELECT SUM(V) FROM N7",1,0), 'FETCH of the query')
for t in ("N7","N7A","N7B","N7C"): ex(f"DROP TABLE {t} PURGE")
