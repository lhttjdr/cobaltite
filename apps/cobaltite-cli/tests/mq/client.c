/* A stand-in for the C client of IBM MQ, for the tests of mq_mode.rs alone: one queue with one message in memory. Nothing of IBM is in it, and it
   is no evidence for IBM MQ. The C invocations are those of the pages q101770_ (MQCONNX) to q101900_ (MQSET). After MQCC_OK and MQCC_WARNING it
   writes every output field of a structure, as the pages have them (IBM MQ 9.4 Developing Applications Reference, p. 339 to 359, 391 to 427,
   464 to 473); after MQCC_FAILED it writes nothing but CompCode and Reason ("other parameters are unchanged", p. 846). */
#include <string.h>
typedef int L;
static char message[4096];
static L length = -1, zeros = 0;

static void done(L *cc, L *rc, L c, L r) { *cc = c; *rc = r; }
static void number(char *s, int at, L n) { memcpy(s + at, &n, 4); }
static L version(const char *s) { L v; memcpy(&v, s + 4, 4); return v; }
static int starts(const char *s, const char *with) { return !strncmp(s, with, strlen(with)); }

/* QMgrName BAD fails (2059), WARN gives a warning (2002), and ZERO lets each MQGET give DataLength 0 after a failure too. */
void MQCONNX(char *name, void *cno, L *h, L *cc, L *rc) {
  (void)cno;
  zeros = starts(name, "ZERO");
  if (starts(name, "BAD")) { *h = -1; done(cc, rc, 2, 2059); return; }
  *h = 7;
  if (starts(name, "WARN")) done(cc, rc, 1, 2002); else done(cc, rc, 0, 0);
}
void MQDISC(L *h, L *cc, L *rc) { *h = -1; done(cc, rc, 0, 0); }
void MQOPEN(L h, void *od, L options, L *object, L *cc, L *rc) {
  (void)h; (void)options;
  if (starts((char *)od + 12, "NOQ")) { done(cc, rc, 2, 2085); return; }
  *object = 9; done(cc, rc, 0, 0);
}
void MQCLOSE(L h, L *object, L options, L *cc, L *rc) { (void)h; (void)options; *object = -1; done(cc, rc, 0, 0); }
void MQPUT(L h, L object, void *md, void *pmo, L n, void *b, L *cc, L *rc) {
  char *p = pmo;
  (void)h; (void)object;
  if (n > (L)sizeof message) { done(cc, rc, 2, 2030); return; }
  memcpy(message, b, n); length = n;
  memset((char *)md + 48, 'M', 24);
  number(p, 20, 0); number(p, 24, 0); number(p, 28, 0);
  memset(p + 32, ' ', 96);
  done(cc, rc, 0, 0);
}
void MQPUT1(L h, void *od, void *md, void *pmo, L n, void *b, L *cc, L *rc) { (void)od; MQPUT(h, 0, md, pmo, n, b, cc, rc); }
void MQGET(L h, L object, void *md, void *gmo, L n, void *b, L *data, L *cc, L *rc) {
  char *m = md, *g = gmo;
  L options;
  (void)h; (void)object;
  memcpy(&options, g + 8, 4);
  if (options & 1024) { done(cc, rc, 0, 0); return; }
  if (length < 0) { if (zeros) *data = 0; done(cc, rc, 2, 2033); return; }
  *data = length;
  memcpy(b, message, n < length ? n : length);
  number(m, 8, 0); number(m, 12, 8); number(m, 16, -1); number(m, 20, 0); number(m, 24, 273); number(m, 28, 819);
  memset(m + 32, ' ', 8); number(m, 40, 0); number(m, 44, 0);
  memset(m + 48, 'M', 24); memset(m + 72, 0, 24); number(m, 96, 0); memset(m + 100, ' ', 172);
  number(m, 272, 0); memset(m + 276, ' ', 48);
  if (version(m) > 1) { memset(m + 324, 0, 24); number(m, 348, 1); number(m, 352, 0); number(m, 356, 0); number(m, 360, -1); }
  memset(g + 24, ' ', 48);
  if (version(g) > 1) memset(g + 76, ' ', 3);
  if (version(g) > 2) { memset(g + 80, 0, 16); number(g, 96, -1); }
  if (n < length) { done(cc, rc, 1, 2080); return; }
  length = -1; done(cc, rc, 0, 0);
}
void MQCMIT(L h, L *cc, L *rc) { (void)h; done(cc, rc, 0, 0); }
void MQBACK(L h, L *cc, L *rc) { (void)h; done(cc, rc, 0, 0); }
/* The value of an integer attribute is its selector, that of MQCA_Q_NAME (2016) is Q1. The values are put one after the other, what is behind them stays
   (p. 689), and the first name which does not fit and all behind it are left out (IBM MQ 9.4 Reference, p. 1140). */
void MQINQ(L h, L object, L count, L *selectors, L integers, L *into, L characters, char *text, L *cc, L *rc) {
  L k = 0, at = 0, is_full = 0;
  (void)h; (void)object;
  done(cc, rc, 0, 0);
  for (L i = 0; i < count; i++) {
    if (selectors[i] < 2001) {
      if (k < integers) into[k++] = selectors[i]; else done(cc, rc, 1, 2022);
    } else if (!is_full && at + 48 <= characters) {
      memset(text + at, ' ', 48); memcpy(text + at, "Q1", 2); at += 48;
    } else { is_full = 1; done(cc, rc, 1, 2008); }
  }
}
void MQSET(L h, L object, L count, L *selectors, L integers, L *from, L characters, char *text, L *cc, L *rc) {
  (void)h; (void)object; (void)count; (void)selectors; (void)integers; (void)from; (void)characters; (void)text;
  done(cc, rc, 0, 0);
}
