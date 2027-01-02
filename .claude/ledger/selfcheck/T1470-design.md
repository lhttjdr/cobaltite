# T1470 pool job queue: design (T1470-1)

Status: design for review. Design page of T1470 (算力池作业队列). The code task copies the normative
parts into `tools/pm/DESIGN.md` (new 6.7, edits in 6.3, 7.1, 8.1, 12) and the two skills. This page is
the whole specification: rules, words, order, states, slices, tests.

Read with: `selfcheck/T1470-cases.tsv` (77 cases PQ-001..PQ-077), `selfcheck/T1470-matrix.tsv`
(104 combinations, generated), `selfcheck/T1470-logs/rule-against-rows.log` (68 cases run in the
model, 9 read; 0 fail), `selfcheck/T1470-logs/today.log` (today probes).

## 1. Purpose and limits

An agent submits a job (command, worktree and commit, size class 8|16|32, max minutes) instead of
picking a machine. The service queues it per class, assigns it a place on a machine of the same
class, starts an EC2 Spot machine only when a job waits and today's spend is below the 40 USD stop
line, ends the machines it started as soon as no job is on them (scale to zero, no idle machine
while a fitting job waits), captures the raw log at the ledger path, requeues a job lost with its
Spot machine at the head of its class, kills a command at `max_minutes`, records the spend of each
job and the busy/idle ratio of each machine, and shows the queue and the measures in
`pm machines`, `pm jobs` and `pm wake`. `tools/dev/pool-run.sh` becomes submit-and-wait.

Not in this design: EKS/Fargate/Batch (decided: direct EC2 Spot, queue in our own service);
`pool-merge.sh` keeps starting its own machines (it lives outside the repository in
`~/.cobaltite/ec2/`); cancelling a running job; preemption; a delivery job covering several
machines.

## 2. Where the queue lives

**In the PM service**, in the existing `~/.cobaltite/pm/machines.db` and a scheduler tick in the
server, with an executor behind a trait (`Runner`: real = `pool.sh up/down` + `pool-run.sh --work`;
fake in tests).

Reasons: the service already is the one place that holds the samples of every machine each minute
(`report`, `core/src/machines/records.rs`), today's spend (`money`, filled from `Report.spent`),
the open runs from spool files (`test_run`), the choice of machine (`core/src/machines/choice.rs`)
and the pool token (`server/src/machines.rs:68 is_pool`); `pool-run.sh` already asks it
(`pool-run.sh:149-165`). `pm machines` and `pm wake` read it. A second service would need the same
samples and money, its own unit, token and database, and two places would answer "what is up" and
"what is today's spend". Ruled out: a tools/dev `poolq` service (duplicate state); a dispatcher
agent loop (tokens, not a service; the user's note asks for no AI in the reporter either).

Parts:
- `tools/pm/core/src/machines/jobs.rs` — job record, submit validation, state machine, order and
  fair share, tick decisions (pure: given tables + report + limits + now, returns actions), events
  (began, ended, start results, samples, sweep), metrics, wake lines. All SQLite in tables below.
- `tools/pm/core/src/machines/records.rs` — the three tables in `TABLES`.
- `tools/pm/core/src/machines/mod.rs`, `choice.rs`, `mod` — Limits fields; one helper
  `places_used(machine)` (open job rows on it + open `test_run` rows on it with `began IS NOT NULL`)
  used by `choice.rs` and `jobs.rs`.
- `tools/pm/server/src/jobs.rs` — HTTP routes, the `Runner` trait and `RealRunner`, the 5 s tick
  (also woken by submit, began, ended, report, start/down results), `job_lines()` for wake.
- `tools/pm/cli/src/{args,main,show}.rs` — `pm jobs`; lines added to `pm machines`; POOL wake lines.
- `tools/pm/core/src/wake.rs` — `"POOL"` added to `KINDS` after `"MACHINE"` (37 -> 38).
- `tools/dev/pool-run.sh` — submit-and-wait; `--work` worker; timeout; direct fallback.
- `tools/pm/machines.toml` — `stop_usd`, `tick`, `boot`, `start_backoff`, `max_attempts`.

## 3. Job record, leases, states

Tables added to `records.rs` `TABLES` (strict):

```sql
CREATE TABLE IF NOT EXISTS job (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  request TEXT UNIQUE, kind TEXT NOT NULL, state TEXT NOT NULL, cores INTEGER NOT NULL,
  command TEXT NOT NULL, worktree TEXT NOT NULL, name TEXT NOT NULL,
  branch TEXT, "commit" TEXT, uncommitted INTEGER,
  member TEXT, role TEXT, max_minutes INTEGER NOT NULL, logs TEXT NOT NULL,
  attempts INTEGER NOT NULL DEFAULT 0, machine TEXT,
  queued_at INTEGER NOT NULL, requeued_at INTEGER, assigned_at INTEGER,
  began_at INTEGER, ended_at INTEGER, exit_code INTEGER,
  usd REAL NOT NULL DEFAULT 0, worker_pid INTEGER, reason TEXT, promised_at INTEGER
) STRICT;
CREATE INDEX IF NOT EXISTS job_wait ON job (state, cores, queued_at);

CREATE TABLE IF NOT EXISTS job_attempt (
  job INTEGER NOT NULL, n INTEGER NOT NULL, machine TEXT NOT NULL,
  assigned_at INTEGER NOT NULL, began_at INTEGER, ended_at INTEGER,
  exit_code INTEGER, lost INTEGER, usd REAL, PRIMARY KEY (job, n)
) STRICT;

CREATE TABLE IF NOT EXISTS machine_lease (   -- a machine the queue started and will end
  seq INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT UNIQUE, cores INTEGER NOT NULL,
  by_job INTEGER, asked_at INTEGER NOT NULL, up_at INTEGER, ready_at INTEGER,
  down_asked_at INTEGER, down_at INTEGER, gone INTEGER
) STRICT;
```

`job.state`: `queued` (waits, no machine) -> `assigned` (machine chosen, worker spawned, `assigned_at`,
`worker_pid`) -> `running` (`began_at`, open attempt row) -> `done` (exit 0) | `failed` (other exit)
| `timeout` (124) | `lost` (after 3 lost attempts, exit 75). A lost attempt before 3 goes back to
`queued` with `requeued_at = now`, `machine/assigned_at/began_at = NULL`; attempts stay.
`reason` is the last computed explanation shown by the API and `pm machines`; `promised_at` the next
computed start time (unix seconds, NULL when none).

`max_minutes` defaults: run 30, seed 45, delivery 90; allowed 1..180 (a machine lives 180 min).
`attempts` grows at assignment; `job_attempt` has one row per attempt; a lost attempt is charged
for the minutes it ran (`lost = 1`).

`machine_lease`: a machine the queue started (`by_job` = the job whose wait caused the start);
only machines with an open lease are ended by the queue. Machines started by hand, by the PM, by
`pool-merge.sh` or `pool.sh up` have no lease and are never ended by it, though jobs may be placed
on them.

Retention: rows stay; the queue and metrics read the last 24 h for usage/wait and `state` shows
open jobs plus the last 30 ended (same as runs today).

## 4. Submit and wait interface (HTTP, pool token)

All routes require the pool token as `/api/tests` does (401 words unchanged). New routes in
`server/src/jobs.rs`:

- `POST /api/jobs` — body `{request, kind?, size, command?, worktree, name?, branch?, commit?,
  uncommitted?, max_minutes?, member?, role?, logs?}`; `kind` omitted means `run` (PQ-075); 200
  with the job (below), or a refusal.
  A successful submit wakes the scheduler tick before the answer, so the answer already carries
  the first `reason`, `promised_start` and `place`.
- `GET /api/jobs/<id>?wait=30` — the job; waits (at most 30 s) until something about it changes or
  it is terminal. 404 `there is no job <id>.`
- `GET /api/jobs?state=queued|assigned|running|done|failed|timeout|lost&limit=50` — `{jobs: [...]}`
  newest first.
- `POST /api/jobs/<id>/began` `{attempt, machine}` — assigned -> running; 409 `job <id> is not
  assigned to <machine> at attempt <n> (state <state>).`
- `POST /api/jobs/<id>/ended` `{attempt, exit_code, lost}` — closes the attempt; 409 `job <id> has
  no open attempt <n>.`

Job JSON: `{id, request, kind, state, size, command, worktree, name, branch, commit, uncommitted,
member, role, max_minutes, logs, attempts, machine, queued_at, requeued_at, assigned_at, began_at,
ended_at, exit_code, usd, wait_s (began-queued or null), place, reason, promised_start}`.
`attempts` is the number of attempts made so far and the current attempt number (0 queued before any
assignment, 1 in the first attempt, 2 after a requeue and second assignment). It is the only attempt
number in the JSON; the worker reads it, and the body field `attempt` of `began` and `ended` equals it.

`name`: `pool-run.sh`'s name today — worktree basename without `koopa-rs-`
(`koopa-rs-t1470` -> `t1470`); a request may send it.
`member`/`role`: if the request does not send them, the server resolves the owner once before it
calls submit: a `name` beginning `tNNNN` -> the task of that issue with duty `author` and
`until IS NULL` at work (doing or returned) in the main PM store -> its `user`, and the role of that
member from `people.toml`; else both `unknown`. Stored on the row; never resolved again.

Refusals at submit — in this order; each 422, the body `{error: <code>, message: <words>, details:
[]}` as every refusal of the service, nothing inserted, no action emitted, nothing run. Code
`check_failed` for 1..9, `logs_unwritable` for 10. Message exactly as quoted; the remedy is given in
each caller's own form: the API's `logs=<path>` field, pool-run.sh's `--logs <path>` (8). Remedy
tried in the model (`PQ-001..013`, `PQ-072`):

| # | Refused when | Words | Remedy |
| --- | --- | --- | --- |
| 1 | request not `^[A-Za-z0-9._-]{1,64}$` | `request must be letters, digits, . _ - and at most 64 characters.` | a key of that shape |
| 2 | request exists with a different payload | `job <id> was already submitted with this request.` | a new key; the same request with the same payload returns the old job (200, idempotent) |
| 3 | kind not run/seed/delivery | `kind is run, seed or delivery.` | one of the three |
| 4 | size not 8/16/32 | `size must be 8, 16 or 32 (cores).` | 8, 16 or 32 (`PQ-001`) |
| 5 | size 32 and kind != delivery | `a 32-core machine is for a full-test (delivery) job only; submit size 8 or 16.` | size 16 (`PQ-002`) |
| 5b | kind delivery and size != 32 | `a delivery job runs on 32 cores: size 32.` | size 32 (`PQ-003`) |
| 6 | name not `^[A-Za-z0-9_][A-Za-z0-9._-]*$` | `the name <name> has other characters than letters, digits, . _ -` (the words of `pool-run.sh:42`) | a valid worktree name (`PQ-009`) |
| 7 | command empty (run, delivery) | `the command is empty.` | a command (`PQ-008`) |
| 7b | kind seed without commit | `a seed job needs the commit to build.` | a commit (`PQ-008`) |
| 8 | max_minutes not 1..180 | `max_minutes must be 1 to 180 (a machine ends after 180 minutes).` | 30 (`PQ-005`) |
| 9 | another open job (queued/assigned/running) of the same name | `another job of <name> is under way (J<id>); one run at a time for each worktree.` | wait for it, or another worktree name (`PQ-011`) |
| 10 | log file cannot be opened for append (code `logs_unwritable`) | `the log file <path> cannot be written: <os error>; give another with logs=<path>.` | API: `logs=<writable>` (`PQ-010`); pool-run.sh prints the same words with `--logs <path>` (8) and the remedy is `--logs <writable>` (`PQ-072`) |

Default log path: name `tNNNN` -> `<main checkout>/.claude/ledger/selfcheck/TNNNN-logs/poolq-<id>.log`
(the folder is created when missing; the main checkout is the PM's configured repository root);
any other name -> `<home>/.cobaltite/logs/poolq/<id>-<name>.log`. The file is opened at submit to
check writability and created there; the worker appends.

Order of checks: token; request key; kind; size/kind; name; command/commit; max_minutes; open job
of the name; log file. Before a refusal: no row, no lease, no worker, no log file created (the
open is the check). `GET /api/jobs/999` -> 404 (PQ-014).

`queue` rules for ordering waiting jobs are in 6.

## 5. Worker, logs, timeout, loss

`pool-run.sh --work <job> <request> <machine>` is the only worker; the server starts it as a child
(`RealRunner::spawn_worker`, storing the child's pid as `worker_pid`; `FakeRunner` in tests records
the call and lets the test post `began`/`ended` through the HTTP API). `--work` takes no run-mode
lock: it is dispatched at the top of `pool-run.sh`, before the `case` on the mode, the name check,
the `up=$(machines)` check and the run-mode `flock pool-run-<name>.lock` (today lines 111-112), so it
never waits on the lock a waiting client holds (that would deadlock until `max_minutes`). The rule
"one open job per worktree" (refusal 9) replaces the dev-machine lock for jobs; the remote per-task
lock `$T/lock` that `box run` takes on the machine (today lines 222-224) is kept as it is.

Worker steps, in order:
1. `GET /api/jobs/<id>` (job JSON): kind, command, worktree, name, branch, commit, uncommitted,
   logs, max_minutes, attempts (the current attempt number, sent as `attempt` in steps 3 and 6).
2. The existing receive work of `pool-run.sh` on `<machine>` (receive, manuals, javac, history —
   lines 213-427 today), unchanged, still without `began`.
3. For `run`/`delivery`: `POST /api/jobs/<id>/began {attempt, machine}`; then open `logs` with
   `O_APPEND` and write the header line
   `== poolq job <id> attempt <n> machine <machine> started <UTC ISO8601> ==` and newline.
   For `seed`: `began` first, same header, then `box seed <commit>`.
4. Run the command inside `box run` under
   `timeout --signal=TERM --kill-after=30 $((max_minutes*60)) bash -c "$POOL_COMMAND"`; remote
   stdout and stderr go, merged in order, to the log file as they arrive (the worker is the only
   writer; `pool-run.sh` submit-and-wait and `pm` only read). Exit 124 = timeout.
5. Footer line: `== poolq job <id> attempt <n> ended <UTC ISO8601> exit <code> ==` or `... ended
   <UTC ISO8601> lost ==`.
6. `POST /api/jobs/<id>/ended {attempt, exit_code, lost}`; exit 0.

Loss: ssh ending 255 runs today's check (`pool.sh list` lacks the machine -> `lost: true`; machine
present and answers -> `lost: false, exit_code: 255`; present and silent -> `exit_code: 255` after
the retries of `pool-run.sh:199-209`). A machine gone before `began` reports `lost: true` as well.
A worker process that is no longer alive while its job is `assigned`/`running` is treated as a lost
attempt by the service sweep (PQ-029, PQ-030). There is no fixed assigned->began deadline: boot and
receive take minutes (a machine that never becomes ready is handled by the lease, 6).

Service on `ended`: computes `usd = price(cores) * (ended - began)/3600` for a begun attempt (0 if
not begun); `lost`: attempt closed `lost = 1`; if `attempts >= max_attempts (3)` -> `lost`,
`ended_at`, `exit_code = 75`; else `queued` with `requeued_at = now` (head of its class). Else
`done` (0) / `timeout` (124) / `failed` (other) with `ended_at`, `exit_code`.

## 6. Scheduler

A tick runs every `tick = 5` s and on submit, began, ended, report, and start/down results. One
function `Machines::tick(now)` in `jobs.rs` makes every decision and returns actions
(`Start{cores, lease}`, `End{machine}`, `SpawnWorker{job, attempt, machine}`); the server's Runner
executes them and feeds results back. No other code chooses a job, a machine or a start.

Limits (`machines.toml`, parsed into `Limits`): `most` 7, `life` 180, `starting` 10, `stop_usd`
40.0 (new), `tick` 5 (new), `boot` 90 (new), `start_backoff` 60 (new), `max_attempts` 3 (new),
`spare` 5, `unknown_run` 20, `disk_free_gb` 8, `memory_low_gb` 4, `report_old` 2, `long_wait` 15,
`given` unchanged for the old /api/tests path.

Tick order:
1. **Settle.** A worker dead without `ended` -> lost attempt (requeue/lost). A lease whose machine
   disappeared from the last report -> gone; its jobs lost. A lease whose machine has not become
   ready within `starting` (10 min) of `up` -> `End` action, then gone.
2. **Order.** Waiting jobs ordered by: requeued jobs first (by `requeued_at`), then
   `score = member_usage + role_usage / 2`, then `queued_at`, then `id`. Usage is in
   machine-minutes over the last 24 h: running elapsed + minutes of every attempt that ran (lost
   ones included) on machines of the job's own class only (`size` cores), grouped by the stored
   `member` and `role`; unknown owners form their own group and go with the same score rule. Usage
   in another class does not score: 8-core minutes do not order 16-core jobs, and the queues of the
   classes are independent. One member's own jobs stay in `queued_at` order. The metrics (7) still
   report total usage over all classes.
   (Model PQ-039..044: lower usage in the same class first, running counts, role half, FIFO on ties,
   requeued head, per class: PQ-044 has two 16-core jobs ordered by FIFO though alice ran 90 min on 8.)
3. **Place**, for each waiting job in that order:
   a. Existing place: among machines of its exact class (`cores == size` — a 32 machine never takes
      an 8 or 16 job and the reverse) that are up and ready (ready sample; or a lease with
      `ready_at` set), not drained, not held for another delivery (`reserved` file, existing rules),
      not under a full test unless the job is a delivery, `disk_free_gb >= 8`,
      `memory_free_gb >= 4`, minutes left of `life` >= `needed(job)`, and with a free place.
      `places` = 2/3 for 8/16 cores (`size.places` in machines.toml, shared with the old
      `/api/tests` path); a 32-core machine takes only delivery jobs and one delivery job takes it
      alone: `places_used == 0` (no other open job and no open direct `test_run` run) is required,
      and no other job is placed on it (PQ-032). `places(32) = 5` in machines.toml stays for the old
      direct `/api/tests` path only (`choice.rs` full ratio and `pm machines` places); the queue
      never places five jobs there. `places_used` = open jobs (assigned/running) on the machine +
      open direct (`test_run`) runs on it. `needed(job) = min(max_minutes, max(unknown_run, last done duration
      of the same command)) + spare`. Bin-packing within a class: choose the machine with the
      FEWEST free places; ties by larger disk free, longer remaining life, machine id. A place on
      an existing machine takes no cap slot and no money: always allowed, even while a 32 job
      waits (PQ-057). Action `SpawnWorker`.
   b. A new machine of the job's class, if allowed: no lease of that class is still starting (a
      waiting job rides the starting machine first: reason `the <c>-core machine is starting` or
      `the <c>-core machine <id> is starting`); backoff of that class has passed; today's spend is
      known; spend < `stop_usd` (40.0); and machines up or starting < `most` (7), counting leases
      not down plus report machines not in a lease (a delivery job needs 32 and only 32).
      Spend is `Machines::spend_today(now)`: the `money` row of the Tokyo day written from
      `Report.spent`, unknown when the report is older than `report_old` (2 min) or of another day
      or carries no spend. Reasons, in this order:
      - `the last start of <c> cores failed (<why>); retry in <s> s` with `<why>` `no Spot
        capacity` (exit 4), `the pool limit refused it (exit 3)`, `exit <n>` (any other nonzero
        exit of `pool.sh up`: 1, 2, 255 …) or `exit <n>, no machine id` (exit 0 or 5 without a
        machine id) (PQ-049, PQ-050, PQ-073);
      - `today's spend is not known (no report yet today)` / `today's spend is not known (no report
        for <m> minutes)`;
      - `today's spend is <usd> USD, the stop line is 40 USD`;
      - `7 machines are up (the most)`;
      - backfill: if starting this machine would move any waiting job BEFORE this one in the order
        to a later promised start (6.1), do not start: `waits behind J<id> (its start would delay
        it)`;
      - otherwise Action `Start{cores, lease}` with a new `machine_lease` (`asked_at = now`,
        `by_job = job`), reason `waiting for a <c>-core machine to start`. One start per class per
        tick (the next tick sees the starting lease).
      `pool.sh up` end: 0 with a machine id -> lease `id`, `up_at`; 5 with a machine id -> lease
      `id`, `up_at`, waiting for the first ready sample (else the 10 min rule of step 1); 3 or 4 or
      any other exit code (1, 2, 255 …), or 0/5 without a machine id -> failed start: lease gone,
      `backoff_until[cores] = now + start_backoff` (60 s), `last_fail` kept with the `<why>` above
      (PQ-049, PQ-050, PQ-073). The machine gets jobs only from its first ready sample (`ready_at`).
4. Queue positions: `place` = 1 + number of waiting jobs of its class before it in the order.
5. **End.** Every open lease with `id`, `up_at`, `ready_at` and no open job on it gets Action
   `End{machine}` in this tick. `pool.sh down` exit 0 -> lease `down_at = now`; nonzero (the
   machine is still up) -> the lease stays open, End is asked again after `start_backoff` (60 s),
   not in the ticks between (PQ-074); a lease whose machine is absent from the report -> `gone`
   (`machine_start_lost`). Rule "no idle machine while a fitting job waits": because step 3a placed a
   waiting same-class job on it first, a lease with zero jobs has no fitting waiter; asserted after
   every tick in the model and tests. Hand-started machines have no lease and are never ended
   (PQ-037, PQ-068).
6. Compute `reason` and `promised_at` of every waiting job for the API and `pm machines`.

### 6.1 Promised start and backfill

`promised_start(job)` = earliest time `>= now` at which `job` can be assigned under the current
commitments, with no new submissions: now if it can be placed or started now (+`boot` 90 s if a
start is allowed now); else a minute-step simulation: running/assigned jobs end at
`began + max_minutes`; a machine with no job and no direct run left goes down and frees a cap slot;
leases become ready at their `ready_at` (or `up_at/asked_at + boot`); backoff ends; spend grows
linearly with the machines up; Tokyo midnight starts a new day whose spend is known again a minute
later. A machine whose jobs end while a job waits is reused in the same tick, so a job waiting for a
slot behind 7 machines gets the time the earliest machine's jobs end by `max_minutes` (PQ-048).
The same simulation with one hypothetical extra lease is the backfill test: a job B behind A may
start a machine only when `promised_start(A)` is unchanged (PQ-055..059).

Backfill in short: smaller-class jobs start at once when slots and budget still leave the head job
its promised start; a short job may use a near-end machine of its class the head cannot use, if
the head's start is not moved (PQ-058); a job behind a head whose start waits for its class
backoff does not take the last slot (PQ-059).

## 7. Metrics and views

Computed on read in `jobs.rs` / `pool.rs`, one place:
- `wait_s = began_at - queued_at` per job; in `/api/machines/state` `metrics.wait = {median_s,
  max_s, n}` over jobs ended in the last 24 h.
- `usd` per job: sum over attempts of `price(cores) * (ended - began)/3600` with 32:0.80, 16:0.45,
  8:0.26 USD/h (machines.toml `size.usd`); a lost attempt is charged for the minutes it ran.
- per lease machine `metrics.machines`: `life_min = (down_at or now) - up_at`, `busy_min` = the
  union of its attempts' `began..ended` (clipped to the lease), `idle_min = life - busy`,
  `idle_ratio = idle/life`. The percent printed by `pm machines` is the idle share of life:
  `(idle <idle_ratio * 100 rounded> %)` — 42 min busy and 3 min idle of 45 min prints `(idle 7 %)`.
  Hand-started machines have no entry (not the queue's).

`GET /api/machines/state` gains: `jobs` (open jobs + last 30 ended), `metrics` (above), and in
`spend`: `stop_usd`, `known` beside the existing `spent`.

## 8. `pool-run.sh`, CLI, wake, docs

`pool-run.sh` (single place for ssh work):
- Args: run `pool-run.sh [any|<machine>] <worktree> '<command>' [--size N] [--max-minutes N]
  [--logs PATH]` (`--size` default 16, forwarded unchanged: the service decides whether N is 8, 16
  or 32, so `--size 32` for a run reaches the service's refusal); `--seed [<machine>] [<commit>]
  [--size N]` (size 16 default); `--clean <machine> <name>` (unchanged, direct); hidden `--work
  <job> <request> <machine>` (dispatched first, takes no run-mode lock, 5).
- Run mode order: usage/name check (today's lines 30-44) -> `flock pool-run-<name>.lock` (today
  lines 111-112) -> if `POOL_THIS=1` or `POOL_FIRST=1` or the token file is unreadable: today's
  direct path (spool records), unchanged -> else `POST /api/jobs` (2 s connect, 5 s total): 422 ->
  `pool-run: error: <message>` stderr, exit 2, nothing run; for code `logs_unwritable` the message
  keeps the service's words with its remedy in the script's form: `pool-run: error: the log file
  <path> cannot be written: <os error>; give another with --logs <path>.` (PQ-072); no answer / 5xx
  / nonsense -> `pool-run: the service does not answer; choosing a machine as before` stderr and
  today's direct path; 200 -> wait.
- Wait: `GET /api/jobs/<id>?wait=30`; append the new bytes of the log file to stdout; stderr lines
  on change: `pool-run: job <id> queued, place <n>: <reason>`, `pool-run: job <id> waiting, place
  <n>: <reason>`, `pool-run: job <id> running on <machine> (<c> cores)`, `pool-run: job <id> lost on
  <machine> (attempt <k> of 3); requeued at head` (PQ-077). At terminal state copy the rest of the
  log and exit with the job's `exit_code` (done 0, failed code, timeout 124, lost 75). 10 failed
  polls in a row: `pool-run: error: the service does not answer; job <id> may still run; its log is
  <path>` exit 3 (job untouched) (PQ-077). Killing the waiting script does not stop the job: it is
  logged and recorded.
- A named machine (or a `--seed <machine>`) is ignored by the queue with one line `pool-run: the
  queue chooses the machine; <id> is ignored` (PQ-076); `POOL_THIS=1` runs on the named machine
  directly.
  `--size 32` from pool-run.sh is forwarded and refused by the service (422, `pool-run: error: a
  32-core machine is for a full-test (delivery) job only; submit size 8 or 16.`, exit 2, nothing
  queued; PQ-072): the script keeps no size check of its own.
- `--seed` submits kind `seed`, size 16 default, commit `main` when omitted.

CLI:
- `pm jobs [--state <s>] [--json]`: table from `GET /api/jobs`; columns `J<id> <state> <cores>c
  <member>/<role> waited <m> ran <m> $<usd> <machine|-> <command (cut 60)>`; `--json` the service
  JSON.
- `pm machines`: first line and per-machine lines as today; then `queue: <n> waiting · oldest <m>
  min · <k> running` with one line per waiting/running job (same fields as `pm jobs`), and
  `machines busy/idle:` lines (`i-… <c> cores busy 42m idle 3m (idle 7 %)`, the idle share of
  life, 7) and `wait last 24 h:
  median 1m, max 12m · stop line 40 USD, today 15.50 USD`. `queue: empty` and no metric lines when
  there is none.
- `pm wake`: two POOL lines at most, from `job_lines()`: when a job waited `>= long_wait` (15 min):
  `QUEUE <n> waiting; J<id> <c>c <member> waited <m>m: <reason>`; when spend >= `stop_usd` and jobs
  wait: `STOP today's spend <usd> USD reached the 40 USD stop line; <n> job(s) wait`. No line when
  the queue is empty or under the thresholds (PQ-063, PQ-066).

Docs: `tools/pm/DESIGN.md` 6.7 (this design, normative), edits in 6.3 ("does not start or end a
machine" -> "starts and ends the leases of its queue; never holds"), 7.1 (routes), 8.1 (`pm jobs`,
`pm machines`, `pm wake`), 9.9 screen, 12 tests. `.claude/skills/ec2-round/SKILL.md` (section 1:
submit `pool-run.sh any`, the queue starts/stops, 40 USD stop line in the service, wake lines).
`.claude/skills/pm-service/SKILL.md` Test machines paragraph. `~/.cobaltite/ec2/POOL.md` gets the
same section by the PM (it is outside the repository, not committed). `docs/using`, compatibility
tables: none (internal tool, not the COBOL product).

## 9. Slices (12 h in all; each stands alone, one agent, green committed)

1. **Queue core, submit, worker, logs, wait (3 h).** Tables and `jobs.rs`: submit validation and
   refusals with the exact words, request idempotency, one open job per worktree, default log
   paths, states and attempts, began/ended events, usd, timeout 124, lost 75/lost requeue at
   head; placement FIFO on existing ready same-class machines (no start/end yet). Server routes
   and `Runner` trait + `RealRunner` + `FakeRunner`. `pool-run.sh`: submit-and-wait, `--work`
   worker, log header/raw/footer, timeout, fallback, named-machine warning, `--seed`. Tests:
   `core/tests/jobs.rs` (submit/refusal/lifecycle), `server/tests/jobs.rs` (HTTP + FakeRunner),
   `tools/dev/pool_run_test.py` (Asking -> job API; worker; refusal; fallback). DESIGN 6.7 first
   part; surface `pool.jobs` added to design/interfaces.tsv.
2. **Scheduler on existing machines (3 h).** Tick loop and decisions: eligibility (class, places,
   near-end, disk, memory, drained/held/full-test, delivery exclusive), bin-packing tightest,
   fair-share order (member+role usage, running elapsed, FIFO ties), requeued at head, `place`,
   `reason`, `promised_start`, backfill against existing machines, no-idle same-tick assignment.
   Tests `core/tests/jobs.rs` (PQ-033..044, 055..059 with existing machines), server tick test.
3. **Budget, Spot, auto start/stop, metrics (3 h).** `machine_lease`, `stop_usd`/`tick`/`boot`/
   `start_backoff`/`max_attempts` in machines.toml and Limits; start on wait (spend known < 40,
   < 7 machines), reasons, backoff exit 3/4, exit 5 / not ready in 10 min; end same tick when a
   lease has no job (scale to zero), hand-started machines kept; Spot loss requeue and worker-gone
   sweep (wiring to the existing pool detection), 3 losses -> 75; backfill with slot reservation
   (PQ-055..059 with starts); metrics wait/usd/idle ratio in `state`; `spend_today` one function.
   Tests core + server (PQ-045..062, 068) with FakeRunner only (no EC2).
4. **CLI, wake, docs (3 h).** `pm jobs` (table/`--json`/`--state`), `pm machines` queue and metric
   lines, `pm wake` POOL lines (`KINDS` 38, `job_lines()`), cli tests (fake service, as
   `commands.rs:432`), DESIGN 6.3/6.7/7.1/8.1/9.9/12, `ec2-round` and `pm-service` skills, POOL.md
   note for the PM. Tests: `cli/tests/jobs.rs`, `core/tests/jobs.rs::wake_lines`, existing cli
   `commands.rs` sessions unchanged.

## 10. Tests and cases

- Model: `selfcheck/T1470-logs/rule_model.py` on `poolq.py` runs 68 cases (PQ-001..077 minus 9
  read); log `rule-against-rows.log`; matrix `gen_matrix.py` -> `T1470-matrix.tsv`. Today:
  `today.log`.
- Code tests as named in `T1470-cases.tsv` (evidence column): `core/tests/jobs.rs`,
  `server/tests/jobs.rs` (FakeRunner, no real EC2; ports and tokens as in `server/tests/http.rs`),
  `cli/tests/jobs.rs`, `tools/dev/pool_run_test.py` (fake `pool.sh`, fake `ssh`, fake HTTP service,
  as today).
- Each refusal has a test at its place: submit API (server or core), pool-run.sh exit 2, 404, 409,
  401; each is driven to the refusing place and checks the words.

## 11. Known limits

- `pool-merge.sh` keeps starting its own machines (`POOL_FIRST=1`, spool kind `delivery`); kind
  `delivery` exists in the API and scheduler as one exclusive 32-core command, using it for the
  multi-machine full test is later.
- No cancel: killing the waiting `pool-run.sh` leaves the job running and logged; it ends by itself
  or at `max_minutes`.
- A job on a machine that reaches its 3-hour life is lost and requeued (attempts count).
- The queue ends only the machines it started (leases); hand-started machines left idle stay until
  the PM or dispatcher ends them.
- `pm tests` still reads `test_run` (spool runs); queue jobs are in `pm jobs` and `pm machines`.
- The old `/api/tests` path stays for old checkouts; it counts open queue jobs in a machine's
  places but does not queue them.

## 12. Affected: what runs today and changes

- `tools/dev/pool-run.sh any <worktree> '<command>'` with the service up: instead of asking
  `/api/tests` and taking a machine itself, it submits a job, streams the job's log on stdout,
  prints job lines on stderr, and exits with the job's code; exit 75 only after 3 lost attempts;
  new exit 124 (max_minutes) and 3 (service lost while waiting). With the service down or
  `POOL_THIS=1`/`POOL_FIRST=1`: unchanged direct path and spool records.
- `pool-run.sh <machine> <worktree> '<command>'` and `--seed <machine>`: the machine is ignored by
  the queue (warning line); `POOL_THIS=1` keeps a named machine. `--clean`: unchanged.
- `pm machines` gains queue and metric lines (old lines unchanged); `pm wake` gains POOL lines
  only while a job waits >= 15 min or the stop line is reached.
- `tools/dev/pool_run_test.py` `Asking` class tests change from `/api/tests` to `/api/jobs`
  (today 19 tests pass); `Records` stay. `pool-run.sh --work` takes no run-mode lock (today only
  run mode takes `flock pool-run-<name>.lock`, lines 111-112). `tools/pm/core/tests/machines.rs` keeps passing (Limits
  gains fields). No COBOL program, guide page or compatibility row changes.

## 13. Interfaces touched

- `tooling.tests_for` — `tools/dev/pool-run.sh` is in its paths; contract unchanged (same CLI
  forms plus options), consumer-side tests: `script:tools/dev/tests_for_test.py` (unchanged),
  `tools/dev/pool_run_test.py` (updated in slice 1).
- New surface `pool.jobs` (added with slice 1 to `design/interfaces.tsv` and `interfaces.md`):
  paths `tools/pm/core/src/machines/jobs.rs; tools/pm/server/src/jobs.rs;
  tools/pm/machines.toml; tools/dev/pool-run.sh; tools/pm/core/src/wake.rs`; contract this design
  (6.7); consumers `pm.cli` (pm jobs, pm machines, pm wake), ec2-round skill; required
  `test:tools/pm core jobs`, `test:tools/pm server jobs`, `script:tools/dev/pool_run_test.py`;
  evidence `selfcheck/T1470-cases.tsv; selfcheck/T1470-matrix.tsv`.
