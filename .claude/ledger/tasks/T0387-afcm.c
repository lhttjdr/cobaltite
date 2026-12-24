/* T0384: how OCI treats a SQLT_AFC (CHAR, 96) bind of value_sz = 4 bytes, scalar and
   PL/SQL indexed table, in an anonymous block, without OCI_ATTR_MAXDATA_SIZE (as the OCI
   guide says for PL/SQL binds, GUID-2A4C92CD). Prototypes declared by hand (no SDK). */
#include <stdio.h>
#include <string.h>
typedef int sword; typedef unsigned int ub4; typedef int sb4; typedef unsigned short ub2;
typedef short sb2; typedef unsigned char text; typedef void dvoid;
sword OCIEnvCreate(void **, ub4, void *, void *, void *, void *, size_t, void **);
sword OCIHandleAlloc(const void *, void **, ub4, size_t, void **);
sword OCILogon(void *, void *, void **, const text *, ub4, const text *, ub4, const text *, ub4);
sword OCIStmtPrepare(void *, void *, const text *, ub4, ub4, ub4);
sword OCIBindByName(void *, void **, void *, const text *, sb4, void *, sb4, ub2, void *, ub2 *, ub2 *, ub4, ub4 *, ub4);
sword OCIStmtExecute(void *, void *, void *, ub4, ub4, const void *, void *, ub4);
sword OCIErrorGet(void *, ub4, text *, sb4 *, text *, ub4, ub4);
sword OCIAttrSet(void *, ub4, void *, ub4, ub4, void *);
static void *env, *err, *svc;
static char T[3][4]; static sb2 Ti[3]; static ub2 Tl[3], Tr[3]; static ub4 Tcur;
static char C[4]; static sb2 Ci; static ub2 Cl, Cr;
static int L[4]; static sb2 Li[4];
static void run(const char *label, const char *block) {
  void *st, *b; char msg[512]; sb4 code = 0; int i;
  memcpy(T[0], "AB  ", 4); memcpy(T[1], "CDEF", 4); memcpy(T[2], "XY  ", 4);
  for (i = 0; i < 3; i++) { Ti[i] = 0; Tl[i] = 4; Tr[i] = 0; } Tcur = 3;
  memcpy(C, "AB  ", 4); Ci = 0; Cl = 4; Cr = 0;
  for (i = 0; i < 4; i++) { L[i] = -99; Li[i] = -1; }
  OCIHandleAlloc(env, &st, 4, 0, 0);
  OCIStmtPrepare(st, err, (const text *)block, strlen(block), 1, 0);
  if (strstr(block, ":T")) { OCIBindByName(st, &b, err, (text *)":T", 2, T, 4, 96, Ti, Tl, Tr, 3, &Tcur, 0); { ub4 m = 4; OCIAttrSet(b, 13, &m, 0, 33, err); } }
  if (strstr(block, ":C")) { OCIBindByName(st, &b, err, (text *)":C", 2, C, 4, 96, &Ci, &Cl, &Cr, 0, 0, 0); { ub4 m = 4; OCIAttrSet(b, 13, &m, 0, 33, err); } }
  for (i = 0; i < 4; i++) { char n[4]; sprintf(n, ":L%d", i + 1);
    if (strstr(block, n)) OCIBindByName(st, &b, err, (text *)n, 3, &L[i], 4, 3, &Li[i], 0, 0, 0, 0, 0); }
  sword r = OCIStmtExecute(svc, st, err, 1, 0, 0, 0, 0);
  printf("== %s\n   %s\n   status %d", label, block, r);
  if (r != 0) { msg[0] = 0; OCIErrorGet(err, 1, 0, &code, (text *)msg, sizeof msg, 2); char *nl = strchr(msg, '\n'); if (nl) *nl = 0; printf(" %s", msg); }
  printf("\n   T cur=%u", Tcur);
  for (i = 0; i < 3; i++) printf(" [%.4s] alen=%u ind=%d rc=%u;", T[i], Tl[i], Ti[i], Tr[i]);
  printf("\n   C [%.4s] alen=%u ind=%d rc=%u\n   L", C, Cl, Ci, Cr);
  for (i = 0; i < 4; i++) printf(" %d", Li[i] == -1 ? -99 : L[i]);
  printf("\n");
}
int main(int argc, char **argv) {
  const char *u = "COBALTITE", *db = argv[1];
  if (OCIEnvCreate(&env, 0, 0, 0, 0, 0, 0, 0)) { puts("env"); return 1; }
  OCIHandleAlloc(env, &err, 2, 0, 0);
  if (OCILogon(env, err, &svc, (text *)u, 9, (text *)u, 9, (text *)db, strlen(db))) { char m[512]; sb4 c; OCIErrorGet(err, 1, 0, &c, (text *)m, 512, 2); printf("logon %s\n", m); return 1; }
  if (argc > 2) { run("one", argv[2]); return 0; }
  run("lengths, padding", "BEGIN :L1 := LENGTH(:T(1)); :T(2) := 'ZZ'; :L2 := LENGTH(:T(2)); :L3 := LENGTH(:C); :C := 'Q'; :L4 := LENGTH(:C); END;");
  run("copy element", "BEGIN :T(3) := :T(1); :L1 := LENGTH(:T(3)); END;");
  run("compare", "BEGIN :L1 := CASE WHEN :T(1) = 'AB' THEN 1 ELSE 0 END; :L2 := CASE WHEN :C = 'AB' THEN 1 ELSE 0 END; END;");
  run("table element too long", "BEGIN :T(3) := 'ABCDEF'; :L1 := LENGTH(:T(3)); END;");
  run("scalar too long", "BEGIN :C := 'ABCDEF'; :L1 := LENGTH(:C); END;");
  run("table element 5", "BEGIN :T(3) := 'ABCDE'; :L1 := LENGTH(:T(3)); END;");
  return 0;
}
