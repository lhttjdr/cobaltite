---
id: T1052
title: OpenTP1: TX calls that table 4-2 forbids return TX-OK in an MHP, a service and a main program
short: OpenTP1：不允许的 TX 调用返回成功
state: review
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1052-opentp1-tx-forbidden
branch: t1052-opentp1-tx-forbidden
depends: []
claims: [crates/cobaltite-description/src/opentp1, crates/cobaltite-java]
progress: 95
commits: [7a18c039d]
actual_min: 28
batch: 295
---

## Brief

Defects 2 and 3 of the audit T0901: TXROLLBACK and TXCOMMIT in an MHP end its transaction, TXINFORM in a service, TXOPEN and TXCOMMIT in a main program run; table 4-2 (PCBL0163) forbids them: give the status of the page. A new branch whose client can only roll back gets TX-ACTIVE: a registered point, after a search. OpenTP1 support is not narrowed beyond the page.

## Log

- 2026-12-29 09:47 runtime-engineer: pages of table 4-2, all TX calls, the guide 2.3.1, 2.3.2, 3.7, 5.2 and the X/Open specification read; web searched. TX-PROTOCOL-ERROR is the status for a call in a wrong context, so it is given in an MHP; TXOPEN has none (UTP025 is widened); TXBEGIN in an MHP outside a transaction is a contradiction of the pages (UTP032); the state in another branch is UTP033.
- 2026-12-29 10:10 runtime-engineer: committed 7a18c039d; opentp1 107 passed, rules and description green; precheck against 6392beb6e ok.

## Time

- 2026-12-29 09:42 → 2026-12-29 10:10 runtime-engineer (28 min, T0876, T0952 and the change of UCA042 beside it)

## Cases

They become OTP-095 and on of design/cases/opentp1.tsv; the rows OTS-001 to 007 of the audit table are answered by them. OpenTP1 runs only in `run` (compiled and Java refuse `[opentp1]`).

| Case | Expected | Page |
| --- | --- | --- |
| Service program of an MHP in its transaction: TXBEGIN, TXCLOSE, TXCOMMIT, TXROLLBACK, TXINFORM, TXSETCOMMITRET, TXSETTIMEOUT, TXSETTRANCTL (also with a wrong value) | TX-PROTOCOL-ERROR, TX-INFO-AREA as before; the transaction goes on and its message is sent | PCBL0163, page of each |
| The same without the transaction attribute, and in the main program before and after MAINLOOP; but TXBEGIN | TX-PROTOCOL-ERROR, also where atomic-update is not told | PCBL0163 |
| TXOPEN in these three places | UTP025 | PCBL0163, PCBL0184 |
| TXBEGIN in the main program and without the attribute | UTP032 | PCBL0163, PCBL0180, PROG0195 |
| TPCALL in an MHP | TPEPROTO, no service is executed | PCBL0163, PCBL0168 |
| TXINFORM, TXROLLBACK in a service program of an SPP which the MHP called | as in every SPP | PCBL0163 |
| TXINFORM in the branch after its own TXROLLBACK, and in the next CALL of a chained RPC | TX-ROLLBACK-ONLY | PCBL0185, PROG0062 |
| TXINFORM in the client (root) after a branch called TXROLLBACK; TXCOMMIT | TX-ROLLBACK-ONLY; TX-ROLLBACK | PROG0060, PCBL0182 |
| TXINFORM in a new branch of such a transaction, and in a branch between | UTP033 | PCBL0183, PCBL0185 |
| The same branch calls TXROLLBACK first; a service outside the transaction (+32) | TX-ROLLBACK-ONLY; not in a transaction | PCBL0185, PCBL0114 |
| TX-CHAINED: TXCOMMIT of a transaction which can only roll back; TXINFORM; TXCOMMIT | TX-ROLLBACK; TX-ACTIVE; TX-OK | PCBL0182, PCBL0188 |

## Result

- In an MHP the calls of TX give TX-PROTOCOL-ERROR (-05) and TPCALL gives TPEPROTO; nothing is executed and its transaction goes on. TXOPEN (UTP025) and TXBEGIN outside a transaction (UTP032) are refused at every level.
- What a branch did to the transaction is known to the caller; TXINFORM in another branch is refused (UTP033), as no page tells it.
- Rows OTP-095 to OTP-103; search in docs/evidence/README.md.

## Notes for others

- CBLDCTRN (U-ROLL, or BEGIN when not joined) and TX in a service program of an SPP which an MHP calls: PROG0059 and PROG0112 forbid it, PCBL0145 and table 4-2 allow it. Not changed.
- The audit rows OTS-001 to 003 and 005 of design/cases/opentp1-openesql.tsv (other branches) lose "defect" at the merge: the status is TX-PROTOCOL-ERROR.
