# T1450 — points (PM, 2027-01-02; tool task; from DESIGN 9.12a and cases G1-G15)

P1 Menu groups: 工作/知识/团队/报表 with children as listed; parent with children is a toggle button (caret, aria-expanded, Enter/Space); no route removed.
P2 Fold state per parent remembered (pm.menu.groups, default open); active parent highlighted by the current route.
P3 Icons mode (T1416 whole-sidebar collapse) keeps parents working as designed.
P4 Counts stated with and without T1445's 代码 (not in main 33d6257cf7 yet) — no false number.
P5 Design text reconciled at 9, 9.12, 9.14, 16.12; case rows G1-G15 name tests; model 55/55.
P6 T1450-2 implements the screen (web only) with vitest/e2e per rows.
