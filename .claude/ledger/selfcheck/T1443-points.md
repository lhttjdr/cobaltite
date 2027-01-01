# T1443 — points (PM, 2027-01-02; tool task; from DESIGN.md 17.1-17.16 and rows CD1-CD60)

P1 In-process conductor in pm-server driving headless `claude -p` (the SDK CLI form) — one implementation choice, no second mechanism; off by default; off = today's manual PM exactly.
P2 Process contract (17.x): `--agent <role>`, `--session-id/--resume`, `--output-format stream-json`, `--permission-mode auto --permission-prompts none`, prompt on a 0600 stdin file; hook predicate (agent_id OR PM_CONDUCTOR=1 and agent_type != "pm"); pool.sh in guard; KillMode=process and restart adoption.
P3 State and tables: conductor_session/conductor_note, wake kind CONDUCTOR, service user `conductor` + set.conductor, conductor.toml; no conflict with existing tables/roles; migration number checked against the migrations in main (0010 from T1428 design not yet in main).
P4 Events and order (17.x): submit→reviewer, pass→next, return→resume, 2nd return→CAUSE to PM, no_member/no_worktree notes, report via 4.9 intake; dispatcher duties of 6.3; no event dropped or doubled.
P5 Budget and limits: token budget (Tokyo day), USD only where prices exist, concurrency 6+PM, retries/backoff, stuck stop (SIGINT→SIGTERM→SIGKILL), a stopped run is visible.
P6 PM session headless with hello/token ownership and manual takeover; the chat 16.5 contract in-process; the PM can always switch the conductor off.
P7 Slices cd-1 (review+return+dispatcher only), cd-2, cd-3 are safe and useful first; cd-1 must not need T1444 chat or T1429 to work.
P8 Tests and rows CD1-CD60: rule model 92 pass; probes of claude 2.1.358 recorded; hook tests node --test 9/9.
P9 Skills/agents texts (pm.md, task-flow, pm-service) change in cd-3; docs en/zh/ja only if the user guide mentions the PM service (it does not; DESIGN only).
