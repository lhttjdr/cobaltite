# T1429 — points (PM, 2027-01-02; tool task; from DESIGN.md 9.13 and cases C1-C23)

P1 One RoleBadge/RoleLegend in tools/pm/web/src/role-badge.tsx; every place a member name is shown uses it (board cards, issue/task page, comments, logs, members page, team composition, filters, dialogs, mentions, 交给谁).
P2 The role label comes only from the API pair beside the role id (Member.role.label); no second table or useLabels()/workflow lookup in the web code.
P3 Colours: 8 colour-blind-safe tones (Okabe-Ito 6 + black + grey), DJB2(id) mod 8; text label always present, never colour alone; legend on 成员/团队组成.
P4 Existing assertions updated where the text changes (people.test.tsx:110, e2e/write.spec.ts:38-39,187,280 and any other); no red tests in the t1429 tree.
P5 No API/Rust change; the design lists every place changed and no other; /team (T1422) row is conditional on T1422-2.
P6 Tests: vitest on the t1429 tree (its own count, not main's), e2e where applicable; cases C1-C23 each name a test.
