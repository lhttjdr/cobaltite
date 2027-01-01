# T1448 — points (PM, 2027-01-02; tool task; from DESIGN 18 and cases SN-001..SN-125)

P1 The public-surface block in every task Result: written tasks (code etc.) submitted without a valid `Public surface:` block are refused surface_invalid with remedy (`Public surface: none` or items); tasks that write nothing are not refused; a notice never refuses anything.
P2 The block's vocabulary is the catalog of 18.3, aligned to design/interfaces.tsv (ids <area>.<name>, columns surface/paths/contract/consumers/required/evidence, ';' separators) — no second list of surfaces.
P3 Tables and migration: next free number on main (0006) checked; surface_notice (or as designed) with ids stable; a notice records who, commit, surface, affected consumers.
P4 Order at submit/try/pass/return is as designed; the service parses the block at the place the design names and keeps the notice once (no duplicate on re-submit).
P5 Query: /api/notices, `pm notices <path|code|surface>`, shown at issue/item/show and screens; wake SURFACE line for the PM; dispatch attaches the notices matching the task's claims/shared files at the top of the brief automatically; conductor prompt amendment for T1443 (17.x) stated.
P6 Skills task-flow/task-work lines (18.7) are specified and land in T1448-2; `.claude/ledger/README.md`/`interfaces.md` journal relation is PM-decided: the notices live in the service only, no journal file.
P7 Tests and cases SN-001..SN-125: model 125/125 pass; matrix 36 cells; each refusal reached by a program; slice 18.9 cut clearly.
