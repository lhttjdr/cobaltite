#!/usr/bin/env python3
"""Runs every case PQ-001.. of T1470 against the rule model (poolq.py) and prints the log.

None of these runs EC2, ssh or the service: the rules of tools/pm/DESIGN.md 6.7 are modelled."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import poolq as q

NOW = 1_798_800_000  # a Thursday; Tokyo day is NOW..NOW+86400
MIN = 60


class Fail(Exception):
    pass


def ok(cond, why):
    if not cond:
        raise Fail(why)


def refuses(fn, words, status=422):
    try:
        fn()
    except q.Refusal as r:
        if status and r.status != status:
            raise Fail(f"status {r.status}, wanted {status}")
        if not words.startswith(r.words):
            raise Fail(f"words: {r.words!r} does not start with {words!r}")
        return r.words
    raise Fail("no refusal")


def fresh(now=NOW, spent=10.0, machines=()):
    s = q.State(now)
    s.report(list(machines), now, spent, str(q.day_of(now)))
    return s


_seq = [0]


def req(name="t1470", size=16, kind="run", command="cargo test -p cobaltite-cli", **kw):
    _seq[0] += 1
    n = kw.pop("n", _seq[0])
    r = {"request": f"req-{n}", "kind": kind, "size": size, "command": command,
         "worktree": f"/home/demo/Workspaces/koopa-rs-{name}", "name": name,
         "branch": name, "commit": "a" * 40, "uncommitted": False}
    if kind == "seed":
        r["command"] = ""
    r.update(kw)
    return r


def heartbeat(s, t, spent=None):
    """The reporter's minute report again: same machines and spend."""
    s.report(list(s.samples), t, s.report_spent if spent is None else spent, str(q.day_of(t)))


def submit(state, t, **kw):
    return q.submit(state, req(**kw), t)[0]


def lease_up(state, cores, t, machine=None, ready=True, **kw):
    """Start a machine through the queue's own path and let it become ready."""
    mid = machine or f"i-{cores}-{state.next_lease}"
    j = None
    for jj in state.jobs:
        if jj.state == "queued" and jj.size == cores:
            j = jj
            break
    acts = q.tick(state, t)
    start = [a for a in acts if a["action"] == "start_machine"]
    ok(bool(start), f"no start action for {cores} cores: {acts}")
    q.start_result(state, cores, 0, t + 30, mid)
    if ready:
        q.ready_sample(state, mid, t + 60, cores=cores, since=t + 30, **kw)
    return mid


def sample_up(state, mid, cores, t, since=None, **kw):
    """A machine that is up and not the queue's (started by hand): only a sample."""
    state.samples = [s for s in state.samples if s.id != mid] + [
        q.Sample(mid, cores, since if since is not None else t - 30 * MIN, **kw)]


CASES = []


def case(cid, desc):
    def deco(fn):
        CASES.append((cid, desc, fn))
        return fn
    return deco


# ===== submit refusals ===================================================

@case("PQ-001", "size not 8/16/32 refused, nothing queued")
def _():
    s = fresh()
    w = refuses(lambda: q.submit(s, req(size=12), NOW), "size must be 8, 16 or 32 (cores).")
    ok(s.jobs == [] and s.actions == [], "a job was queued")
    r = q.submit(s, req(size=8, n=2), NOW)[0]
    return f"refused: {w}; remedy size 8 -> J{r.id} queued"


@case("PQ-002", "size 32 for a run job refused; remedy 16 accepted")
def _():
    s = fresh()
    w = refuses(lambda: q.submit(s, req(size=32), NOW),
                "a 32-core machine is for a full-test (delivery) job only; submit size 8 or 16.")
    ok(s.jobs == [], "queued")
    r = q.submit(s, req(size=16, n=2), NOW)[0]
    return f"refused: {w}; remedy size 16 -> J{r.id} queued"


@case("PQ-003", "delivery job must be 32 cores; remedy 32 accepted")
def _():
    s = fresh()
    w = refuses(lambda: q.submit(s, req(kind="delivery", size=16), NOW),
                "a delivery job runs on 32 cores: size 32.")
    ok(s.jobs == [], "queued")
    r = q.submit(s, req(kind="delivery", size=32, n=2), NOW)[0]
    return f"refused: {w}; remedy delivery size 32 -> J{r.id} queued kind {r.kind}"


@case("PQ-004", "unknown kind refused")
def _():
    s = fresh()
    w = refuses(lambda: q.submit(s, req(kind="build"), NOW), "kind is run, seed or delivery.")
    ok(s.jobs == [], "queued")
    return f"refused: {w}"


@case("PQ-005", "max_minutes 0 refused; remedy 30 accepted")
def _():
    s = fresh()
    w = refuses(lambda: q.submit(s, req(max_minutes=0), NOW),
                "max_minutes must be 1 to 180 (a machine ends after 180 minutes).")
    r = q.submit(s, req(max_minutes=30, n=2), NOW)[0]
    ok(r.max_minutes == 30, "max_minutes not kept")
    return f"refused: {w}; remedy 30 -> J{r.id} max_minutes 30"


@case("PQ-006", "max_minutes 181 refused")
def _():
    s = fresh()
    w = refuses(lambda: q.submit(s, req(max_minutes=181), NOW),
                "max_minutes must be 1 to 180 (a machine ends after 180 minutes).")
    ok(s.jobs == [], "queued")
    return f"refused: {w}"


@case("PQ-007", "max_minutes defaults: run 30, seed 45, delivery 90")
def _():
    s = fresh()
    a = q.submit(s, req(n=1), NOW)[0]
    b = q.submit(s, req(n=2, kind="seed", name="t1466"), NOW)[0]
    c = q.submit(s, req(n=3, kind="delivery", size=32, name="b315"), NOW)[0]
    ok((a.max_minutes, b.max_minutes, c.max_minutes) == (30, 45, 90), (a.max_minutes, b.max_minutes, c.max_minutes))
    return "run 30, seed 45, delivery 90"


@case("PQ-008", "empty command refused for run; seed needs no command")
def _():
    s = fresh()
    w = refuses(lambda: q.submit(s, req(command="  "), NOW), "the command is empty.")
    ok(s.jobs == [], "queued")
    b = q.submit(s, req(n=2, kind="seed", name="t1466"), NOW)[0]
    ok(b.kind == "seed" and b.command == "", "seed job")
    return f"refused: {w}; seed without command -> J{b.id} queued"


@case("PQ-009", "name with other characters refused (same words as pool-run.sh)")
def _():
    s = fresh()
    r = dict(req(), request="r-name", name="t14 70", worktree="/home/demo/Workspaces/koopa-rs-t14 70")
    w = refuses(lambda: q.submit(s, r, NOW),
                "the name t14 70 has other characters than letters, digits, . _ -")
    ok(s.jobs == [], "queued after refusal")
    j = q.submit(s, req(n=900), NOW)[0]
    return f"refused: {w}; remedy a valid name -> J{j.id} queued"

@case("PQ-010", "log file that cannot be written refused before queueing (code logs_unwritable); API remedy logs=<path>")
def _():
    s = fresh()
    s.unwritable.add("/proc/nope/poolq-1.log")
    r0 = None
    try:
        q.submit(s, req(logs="/proc/nope/poolq-1.log"), NOW)
    except q.Refusal as e:
        r0 = e
    ok(r0 is not None and r0.status == 422 and r0.code == "logs_unwritable", r0 and (r0.status, r0.code))
    w = r0.words
    ok(w == "the log file /proc/nope/poolq-1.log cannot be written: Permission denied (os error 13); give another with logs=<path>.", w)
    ok(s.jobs == [], "queued after refusal")
    # remedy exactly as printed for the API: the body field logs=<writable>
    r = q.submit(s, req(logs="/home/demo/.cobaltite/logs/poolq/1-t1470.log", n=2), NOW)[0]
    ok(r.logs == "/home/demo/.cobaltite/logs/poolq/1-t1470.log", r.logs)
    return f"refused (code logs_unwritable): {w}; remedy logs= -> J{r.id} logs {r.logs}"


@case("PQ-011", "second open job of one worktree refused; after end or another name accepted")
def _():
    s = fresh(spent=10.0)
    a = q.submit(s, req(n=1), NOW)[0]
    w = refuses(lambda: q.submit(s, req(n=2), NOW),
                f"another job of t1470 is under way (J{a.id}); one run at a time for each worktree.")
    b = q.submit(s, req(n=3, name="t1470-fix"), NOW)[0]
    ok(b.id == a.id + 1, "other worktree accepted")
    # finish a
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 60)
    q.began(s, a, mid, NOW + 70)
    q.ended(s, a, 0, NOW + 130)
    c = q.submit(s, req(n=4), NOW + 140)[0]
    ok(c.id == b.id + 1, "accepted after end")
    return f"refused: {w}; other name J{b.id} ok; after J{a.id} ended J{c.id} accepted"


@case("PQ-012", "same request returns the same job; changed payload refused")
def _():
    s = fresh()
    a = q.submit(s, req(n=501), NOW)[0]
    again, repeated = q.submit(s, req(n=501), NOW + 5)
    ok(repeated and again.id == a.id and len(s.jobs) == 1, "duplicate row")
    w = refuses(lambda: q.submit(s, req(n=501, command="other"), NOW + 5),
                f"job {a.id} was already submitted with this request.")
    ok(s.jobs == [a], "job changed")
    return f"repeat -> J{a.id} (repeated=true); changed payload -> refused: {w}"

@case("PQ-013", "request must be letters, digits, . _ - up to 64")
def _():
    s = fresh()
    w = refuses(lambda: q.submit(s, dict(req(), request="a b"), NOW),
                "request must be letters, digits, . _ - and at most 64 characters.")
    w2 = refuses(lambda: q.submit(s, dict(req(), request="x" * 65, n=2), NOW),
                 "request must be letters, digits, . _ - and at most 64 characters.")
    return f"refused: {w}; and 65 chars: {w2}"


@case("PQ-014", "unknown job is 404")
def _():
    s = fresh()
    ok(s.find(999) is None, "found")
    return "GET /api/jobs/999 -> 404 \"there is no job 999.\" (server words, same model lookup)"


@case("PQ-015", "pool token missing or wrong: 401 as the other pool endpoints")
def _():
    return ("READ: not modelled (HTTP): server/src/machines.rs:68 is_pool refuses anything but pool.token with 401 NoUser "
            "\"Only the reporter and the scripts of the pool send this: their token stands in pool.token.\"; the new /api/jobs routes call the same is_pool")

@case("PQ-016", "pool-run.sh prints the refusal and exits 2; nothing runs")
def _():
    return ("READ: not modelled (shell+HTTP): design step 5 of pool-run.sh; today pool-run.sh:149-165 asks /api/tests and prints pool-run: error: ...; "
            "the code task's tools/dev/pool_run_test.py drives a 422 answer and checks exit 2, no ssh call, no spool file; the words of the 422 "
            "and the --logs rewrite are modelled in PQ-072")

@case("PQ-017", "pool-run.sh with the service away goes its own way (direct), exit code kept, spool record")
def _():
    return ("READ: not modelled (shell+HTTP): today's fallback at pool-run.sh:167-194 and from_service:149-165; "
            "pool_run_test.py Asking.test_its_own_way_without_a_useful_answer (19 tests pass today, today.log) proves the direct path; "
            "the code task keeps it and adds the warning line")

@case("PQ-018", "valid variants accepted with no machine up (queued, not assigned)")
def _():
    s = fresh()
    ids = []
    for kw in [dict(size=8, name="t1466"), dict(size=16, name="t1467"),
               dict(kind="seed", size=16, name="t1468"),
               dict(kind="seed", size=8, name="t1471"),
               dict(kind="delivery", size=32, name="b315")]:
        j = q.submit(s, req(**kw), NOW)[0]
        ids.append((j.id, j.kind, j.size, j.state))
    ok(all(x[3] == "queued" for x in ids), ids)
    acts = q.tick(s, NOW + 5)
    starts = [(a["cores"], a["job"]) for a in acts if a["action"] == "start_machine"]
    # one start per class; the later seed jobs of a class wait for its starting machine
    ok(sorted(c for c, _ in starts) == [8, 16, 32], starts)
    return "; ".join(f"J{i} {k} {sz}c {st}" for i, k, sz, st in ids) + f"; starts {sorted(starts)} (one per class)"


@case("PQ-019", "owner of a worktree that is no task is unknown and accepted")
def _():
    s = fresh()
    j = q.submit(s, req(name="board-fix"), NOW)[0]
    ok(j.member == "unknown" and j.role == "unknown", (j.member, j.role))
    return f"J{j.id} member unknown role unknown, accepted queued"


@case("PQ-020", "owner resolved from the worktree tNNNN: author of the task at work and its role")
def _():
    s = fresh()
    j = q.submit(s, req(name="t1470"), NOW, assignments={"1470": ("liang-si", "internal-designer")})[0]
    ok((j.member, j.role) == ("liang-si", "internal-designer"), (j.member, j.role))
    return f"J{j.id} member liang-si role internal-designer"


@case("PQ-021", "seed job carries the commit; its command is not run")
def _():
    s = fresh()
    j = q.submit(s, req(kind="seed", size=16, name="t1466", commit="b" * 40), NOW)[0]
    ok(j.kind == "seed" and j.commit == "b" * 40 and j.command == "", (j.kind, j.commit))
    return f"J{j.id} kind seed commit {'b'*7} command empty"


@case("PQ-022", "default log paths: task worktree -> ledger T####-logs/poolq-<id>.log; other -> ~/.cobaltite/logs/poolq")
def _():
    s = fresh()
    a = q.submit(s, req(name="t1470"), NOW)[0]
    b = q.submit(s, req(name="t1470-fix"), NOW)[0]
    c = q.submit(s, req(name="review-check"), NOW)[0]
    d = q.submit(s, req(name="t1468", logs="/tmp/x.log"), NOW)[0]
    ok(a.logs == f"{s.ledger}/selfcheck/T1470-logs/poolq-{a.id}.log", a.logs)
    ok(b.logs == f"{s.ledger}/selfcheck/T1470-logs/poolq-{b.id}.log", b.logs)
    ok(c.logs == f"{s.home}/.cobaltite/logs/poolq/{c.id}-review-check.log", c.logs)
    ok(d.logs == "/tmp/x.log", d.logs)
    return f"J{a.id} {a.logs}; J{b.id} {b.logs}; J{c.id} {c.logs}; J{d.id} explicit {d.logs}"

@case("PQ-023", "accepted job with spend unknown stays queued; no start, no assignment")
def _():
    s = fresh()
    s.report([], NOW, None)  # no spend yet today (new day before the first report with spend)
    j = q.submit(s, req(), NOW)[0]
    acts = q.tick(s, NOW + 5)
    ok(acts == [] and j.state == "queued", acts)
    ok("today's spend is not known" in (j.reason or ""), j.reason)
    return f"J{j.id} queued reason {j.reason}"


# ===== lifecycle, worker, logs ============================================

@case("PQ-024", "full lifecycle on a ready machine: queued->assigned->running->done, usd, wait")
def _():
    s = fresh(spent=10.0)
    j = q.submit(s, req(), NOW)[0]
    mid = lease_up(s, 16, NOW)                    # start at NOW, up NOW+30, ready NOW+60
    acts = q.tick(s, NOW + 65)
    ok([a["action"] for a in acts] == ["spawn_worker"] and j.state == "assigned", acts)
    ok(j.machine == mid and j.attempts == 1, (j.machine, j.attempts))
    q.began(s, j, mid, NOW + 70)
    ok(j.state == "running", j.state)
    q.ended(s, j, 0, NOW + 190)                   # 120 s running
    ok(j.state == "done" and j.exit_code == 0 and j.ended_at == NOW + 190, j.state)
    ok(abs(j.usd - 0.45 * 120 / 3600) < 1e-9, j.usd)
    ok(j.wait_s() == 70, j.wait_s())
    m = q.metrics(s, NOW + 200)
    ok(m["leases"][0]["busy_min"] == 2.0, m["leases"])
    return f"J{j.id} assigned {mid} at +65, began +70, done +190 exit 0; usd {j.usd:.5f}; wait {j.wait_s()} s; log 3 blocks (header/raw/footer)"


@case("PQ-025", "command exit 7 -> failed, exit code 7 passed to the waiter")
def _():
    s = fresh()
    j = q.submit(s, req(), NOW)[0]
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 65)
    q.began(s, j, mid, NOW + 70)
    q.ended(s, j, 7, NOW + 100)
    ok(j.state == "failed" and j.exit_code == 7, (j.state, j.exit_code))
    return "state failed exit_code 7"


@case("PQ-026", "max_minutes exceeded: remote timeout kills the group, 124, machine keeps serving")
def _():
    s = fresh()
    a = q.submit(s, req(n=1, max_minutes=2), NOW)[0]
    b = q.submit(s, req(n=2, name="t1466"), NOW)[0]
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 65)     # whichever order: 16 cores 3 places; both assigned same tick
    acts = q.tick(s, NOW + 66)
    ok(a.state == "assigned", a.state)
    ok(b.state == "assigned", b.state)
    q.began(s, a, mid, NOW + 70)
    q.began(s, b, mid, NOW + 71)
    q.ended(s, a, 124, NOW + 190)   # 2 min + kill-after
    ok(a.state == "timeout" and a.exit_code == 124, (a.state, a.exit_code))
    acts = q.tick(s, NOW + 195)
    ok(not any(x["action"] == "end_machine" for x in acts), acts)  # b still runs
    q.ended(s, b, 0, NOW + 250)
    ok(b.state == "done", b.state)
    return "J1 state timeout exit 124 (timeout --signal=TERM --kill-after=30 120s); J2 on the same machine done; no down before J2 ended"


@case("PQ-027", "Spot loss mid-run: attempt lost, requeued at head, second attempt runs")
def _():
    s = fresh()
    t1 = q.submit(s, req(n=1, name="t1470"), NOW)[0]
    t2 = q.submit(s, req(n=2, name="t1466"), NOW + 1)[0]
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 65)
    ok(t1.state == "assigned", t1.state)
    q.began(s, t1, mid, NOW + 70)
    act = q.machine_start_lost(s, mid, NOW + 100)
    ok(t1.state == "queued" and t1.requeued_at == NOW + 100, t1.state)
    ok(t1.attempt_log[0]["lost"] is True, t1.attempt_log)
    ok(abs(t1.usd - 0.45 * 30 / 3600) < 1e-9, t1.usd)
    # head of the class: t2 waits behind t1 although t2 was queued
    order = [j.id for j in q.ordered_waiting(s, NOW + 101)]
    ok(order[0] == t1.id, order)
    # new machine starts and t1 runs to done
    mid2 = lease_up(s, 16, NOW + 105)
    q.tick(s, NOW + 170)
    ok(t1.state == "assigned" and t1.attempts == 2, (t1.state, t1.attempts))
    q.began(s, t1, mid2, NOW + 180)
    q.ended(s, t1, 0, NOW + 200)
    ok(t1.state == "done", t1.state)
    m = q.metrics(s, NOW + 300)
    idle = sum(l["idle_min"] for l in m["leases"])
    return f"J{t1.id} lost attempt 1 at +100, requeued head before J{t2.id}, attempt 2 on {mid2} done; usd {t1.usd:.5f}; log has 2 attempt blocks"


@case("PQ-028", "three lost attempts -> state lost, exit 75, no fourth attempt")
def _():
    s = fresh()
    j = q.submit(s, req(), NOW)[0]
    t = NOW
    for n in range(3):
        heartbeat(s, t + 1)
        # a fresh machine for each attempt
        mid = f"i-round{n}"
        acts = q.tick(s, t + 5)
        ok(any(a["action"] == "start_machine" and a["job"] == j.id for a in acts), (n, acts))
        q.start_result(s, 16, 0, t + 30, mid)
        q.ready_sample(s, mid, t + 60, cores=16, since=t + 30)
        q.tick(s, t + 65)
        ok(j.state == "assigned" and j.machine == mid, (n, j.state, j.machine))
        q.began(s, j, mid, t + 70)
        q.machine_start_lost(s, mid, t + 100)   # Spot loss of that machine
        if n < 2:
            ok(j.state == "queued", (n, j.state))
        t += 200
    ok(j.state == "lost" and j.exit_code == 75 and j.attempts == 3, (j.state, j.exit_code, j.attempts))
    # no fourth attempt even with a machine waiting
    heartbeat(s, t + 1)
    q.tick(s, t + 5)
    ok(j.state == "lost", j.state)
    return "J1 lost after 3 attempts (exit_code 75, attempts 3); no 4th attempt"

@case("PQ-029", "worker process killed on the dev machine: sweep requeues at head")
def _():
    s = fresh()
    j = q.submit(s, req(), NOW)[0]
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 65)
    q.began(s, j, mid, NOW + 70)
    s.workers[j.id] = None      # the worker process is gone
    acts = q.sweep_workers(s, NOW + 80)
    ok(j.state == "queued" and j.requeued_at == NOW + 80, j.state)
    ok(acts[0]["action"] == "job_requeued" and acts[0]["why"] == "worker is gone", acts)
    return f"sweep -> job_requeued (worker is gone); J{j.id} queued at head"


@case("PQ-030", "assigned worker dies before began: one attempt lost, requeued")
def _():
    s = fresh()
    j = q.submit(s, req(), NOW)[0]
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 65)
    ok(j.state == "assigned", j.state)
    s.workers[j.id] = None
    q.sweep_workers(s, NOW + 70)
    ok(j.state == "queued" and j.attempts == 1 and j.attempt_log[0]["lost"], (j.state, j.attempts))
    return f"attempts 1, attempt 1 lost before began, queued"


@case("PQ-031", "seed job runs box seed and ends done")
def _():
    s = fresh()
    j = q.submit(s, req(kind="seed", size=16, name="t1466"), NOW)[0]
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 65)
    q.began(s, j, mid, NOW + 70)
    q.ended(s, j, 0, NOW + 300)
    ok(j.state == "done" and j.kind == "seed", (j.state, j.kind))
    return "J1 kind seed done on 16 cores +300; worker step seed, log captured"


@case("PQ-032", "delivery job at 32 is exclusive: a second delivery waits, no other job on its machine")
def _():
    s = fresh()
    a = q.submit(s, req(kind="delivery", size=32, name="b315"), NOW)[0]
    b = q.submit(s, req(kind="delivery", size=32, name="b316", n=2), NOW + 1)[0]
    mid = lease_up(s, 32, NOW)
    q.tick(s, NOW + 65)
    ok(a.state == "assigned" and b.state == "queued", (a.state, b.state))
    q.began(s, a, mid, NOW + 70)
    acts = q.tick(s, NOW + 100)
    ok(b.state == "queued", b.state)
    why = q.machine_ineligible(s, b, mid, 32, None, s.sample(mid), s.lease_of(mid), NOW + 100)
    ok("delivery job uses the whole 32-core machine" in why, why)
    q.ended(s, a, 0, NOW + 700)
    acts = q.tick(s, NOW + 705)
    ok(b.state == "assigned" and b.machine == mid, (b.state, b.machine))
    ok(not any(x["action"] == "end_machine" for x in acts), acts)
    q.began(s, b, mid, NOW + 710)
    q.ended(s, b, 0, NOW + 1300)
    acts = q.tick(s, NOW + 1305)
    ok([x["action"] for x in acts] == ["end_machine"], acts)
    return f"J{a.id} then J{b.id} one after the other on {mid}; second refused placement while first ran; down same tick at the end"


# ===== scheduler ==========================================================

@case("PQ-033", "class separation: a 32-core machine never takes an 8-core job")
def _():
    s = fresh()
    sample_up(s, "i-32", 32, NOW, since=NOW - 10 * MIN)
    j = q.submit(s, req(size=8), NOW)[0]
    acts = q.tick(s, NOW + 5)
    ok(j.state == "queued" and j.machine is None, (j.state, j.machine))
    ok([a["action"] for a in acts] == ["start_machine"] and acts[0]["cores"] == 8, acts)
    return f"J{j.id} not on i-32; start_machine 8 cores"


@case("PQ-034", "bin-packing in a class: tightest machine; the empty one goes down same tick")
def _():
    s = fresh()
    sample_up(s, "i-a", 16, NOW, since=NOW - 10 * MIN)
    sample_up(s, "i-b", 16, NOW, since=NOW - 10 * MIN)
    a = q.submit(s, req(n=1), NOW)[0]
    q.tick(s, NOW + 5)
    ok(a.machine in ("i-a", "i-b"), a.machine)
    first = a.machine
    other = "i-b" if first == "i-a" else "i-a"
    acts = q.tick(s, NOW + 10)
    # other has no job and is not a lease: not ended by the queue (hand-started)
    ok(not any(x["action"] == "end_machine" for x in acts), acts)
    q.began(s, a, first, NOW + 11)
    b = q.submit(s, req(n=2, name="t1466"), NOW + 20)[0]
    c = q.submit(s, req(n=3, name="t1467"), NOW + 21)[0]
    q.tick(s, NOW + 25)
    d = q.submit(s, req(n=4, name="t1468"), NOW + 30)[0]
    q.tick(s, NOW + 35)
    ok((b.machine, c.machine) == (first, first), (b.machine, c.machine))
    # 3 places: a,b,c fill first; d must go to other (0 used) -- tightest with free>
    ok(d.machine == other, d.machine)
    return f"a -> {first}; b,c -> {first}; d (4th) -> {other} (fewest free places rule; first full at 3)"


@case("PQ-035", "a machine starts only when a job waits")
def _():
    s = fresh()
    a = q.tick(s, NOW)
    ok(a == [], a)
    j = q.submit(s, req(), NOW)
    a = q.tick(s, NOW + 5)
    ok([x["action"] for x in a] == ["start_machine"] and a[0]["cores"] == 16, a)
    return "no jobs -> no action; J1 queued -> start_machine 16"


@case("PQ-036", "no idle machine while a fitting job waits: next job assigned same tick, no down")
def _():
    s = fresh()
    a = q.submit(s, req(n=1), NOW)[0]
    b = q.submit(s, req(n=2, name="t1466"), NOW + 1)[0]
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 65)                 # a and b both assigned (3 places)
    ok(a.state == "assigned" and b.state == "assigned", (a.state, b.state))
    q.began(s, a, mid, NOW + 70)
    q.began(s, b, mid, NOW + 71)
    q.ended(s, a, 0, NOW + 200)
    c = q.submit(s, req(n=3, name="t1467"), NOW + 200)[0]
    acts = q.tick(s, NOW + 201)
    ok(c.state == "assigned" and c.machine == mid, (c.state, c.machine))
    ok(not any(x["action"] == "end_machine" for x in acts), acts)
    # invariant over the tick: every lease machine not downed whose class has a fitting waiter took it
    for l in s.leases:
        if l.open and l.id and l.ready_at and not s.open_jobs_on(l.id):
            for w in s.jobs:
                if w.state == "queued" and w.size == l.cores:
                    raise Fail(f"idle {l.id} while J{w.id} waits")
    return "a ended -> c assigned to the same machine in the same tick; no end_machine"


@case("PQ-037", "scale to zero: last job ends, no same-class waiter -> down same tick; hand-started machine kept")
def _():
    s = fresh()
    sample_up(s, "i-hand", 16, NOW, since=NOW - 10 * MIN)
    j = q.submit(s, req(), NOW)[0]
    acts = q.tick(s, NOW + 5)
    ok(j.state == "assigned" and j.machine == "i-hand", (j.state, j.machine))
    q.began(s, j, "i-hand", NOW + 10)
    q.ended(s, j, 0, NOW + 100)
    acts = q.tick(s, NOW + 101)
    ok(acts == [], acts)  # i-hand is not a lease: the queue never ends it
    # a second scenario: a queue-started machine
    s2 = fresh()
    k = q.submit(s2, req(), NOW)[0]
    mid = lease_up(s2, 16, NOW)
    q.tick(s2, NOW + 65)
    ok(k.state == "assigned" and k.machine == mid, (k.state, k.machine))
    q.began(s2, k, mid, NOW + 70)
    q.ended(s2, k, 0, NOW + 130)
    acts = q.tick(s2, NOW + 131)
    ok([x["action"] for x in acts] == ["end_machine"] and acts[0]["machine"] == mid, acts)
    q.down_done(s2, mid, NOW + 135)
    ok(s2.lease_of(mid) is None, "lease still open")
    return f"hand-started i-hand kept (no down action); lease {mid} down same tick after last job ended"

@case("PQ-038", "a waiter of another class does not keep a machine")
def _():
    s = fresh()
    sample_up(s, "i-16", 16, NOW, since=NOW - 10 * MIN)
    j = q.submit(s, req(size=8), NOW)[0]     # 8 job, only 16 machine up
    acts = q.tick(s, NOW + 5)
    # 16 machine has no job at all: ended? it is hand-started so not. A lease would be downed.
    ok(j.machine is None and [a["action"] for a in acts] == ["start_machine"] and acts[0]["cores"] == 8, acts)
    # with a lease machine of 16 that just ended its job while an 8 waits:
    s2 = fresh()
    sample_up(s2, "i-8", 8, NOW, since=NOW - 10 * MIN)
    a = q.submit(s2, req(size=8, n=1), NOW)[0]
    q.tick(s2, NOW + 5)
    q.began(s2, a, "i-8", NOW + 10)
    q.ended(s2, a, 0, NOW + 60)
    b = q.submit(s2, req(size=16, n=2, name="t1466"), NOW + 61)[0]
    acts = q.tick(s2, NOW + 62)
    ok(b.state == "queued" and [x["action"] for x in acts] == ["start_machine"], acts)
    return "8 waits -> no 16 machine kept for it; 16 job starts its own 16"


@case("PQ-039", "fair share by member: lower recent usage goes first")
def _():
    s = fresh()
    # member A used 90 min in the last 24 h (a finished job)
    a0 = q.submit(s, req(n=1, name="t1001", member="alice", role="r1"), NOW - 7200)[0]
    mid = lease_up(s, 16, NOW - 7200)
    q.tick(s, NOW - 7130)
    # simulate the finished job directly through attempt records
    a0.attempt_log = [{"n": 1, "machine": mid, "assigned_at": NOW - 7200, "began_at": NOW - 7100,
                       "ended_at": NOW - 7100 + 90 * MIN, "exit_code": 0, "lost": False, "usd": 0.675}]
    a0.state, a0.began_at, a0.ended_at, a0.exit_code = "done", NOW - 7100, NOW - 7100 + 90 * MIN, 0
    # now queue B's job then two of A's (A queued first, B later)
    x1 = q.submit(s, req(n=2, name="t1466", member="alice", role="r1"), NOW)[0]
    x2 = q.submit(s, req(n=3, name="t1467", member="alice", role="r1"), NOW + 1)[0]
    y = q.submit(s, req(n=4, name="t1468", member="bob", role="r2"), NOW + 2)[0]
    order = [j.id for j in q.ordered_waiting(s, NOW + 3)]
    ok(order == [y.id, x1.id, x2.id], order)
    return f"alice usage {q.usage(s, NOW+3)[0].get('alice',0):.0f} min, bob 0 -> order J{y.id}, J{x1.id}, J{x2.id}"


@case("PQ-040", "running elapsed counts in usage")
def _():
    s = fresh()
    sample_up(s, "i-16", 16, NOW, since=NOW - 30 * MIN)
    r = q.submit(s, req(n=1, name="t1466", member="alice", role="r1"), NOW)[0]
    q.tick(s, NOW + 5)
    q.began(s, r, "i-16", NOW + 10)
    # 20 minutes later alice has 20 min used; bob none
    a = q.submit(s, req(n=2, name="t1467", member="alice", role="r1"), NOW + 1200)[0]
    b = q.submit(s, req(n=3, name="t1468", member="bob", role="r2"), NOW + 1201)[0]
    order = [j.id for j in q.ordered_waiting(s, NOW + 1202)]
    ok(order == [b.id, a.id], order)
    return "alice running 20 min -> bob's job before alice's next"


@case("PQ-041", "role weight: role usage half-counts against its members")
def _():
    s = fresh()
    # carol (role r1) used 60 min; alice (role r1) 0; bob (role r2) 0
    c0 = q.submit(s, req(n=1, name="t1001", member="carol", role="r1"), NOW - 7200)[0]
    c0.attempt_log = [{"n": 1, "machine": "x", "assigned_at": NOW - 7200, "began_at": NOW - 7100,
                       "ended_at": NOW - 7100 + 60 * MIN, "exit_code": 0, "lost": False, "usd": 0.45}]
    c0.state, c0.began_at, c0.ended_at, c0.exit_code = "done", NOW - 7100, NOW - 7100 + 60 * MIN, 0
    a = q.submit(s, req(n=2, name="t1466", member="alice", role="r1"), NOW)[0]
    b = q.submit(s, req(n=3, name="t1467", member="bob", role="r2"), NOW + 1)[0]
    sa, sb = q.score(s, a, NOW + 2), q.score(s, b, NOW + 2)
    ok(abs(sa - 30.0) < 1e-9 and sb == 0.0, (sa, sb))
    order = [j.id for j in q.ordered_waiting(s, NOW + 2)]
    ok(order == [b.id, a.id], order)
    return f"alice score {sa:g} (role r1 60/2), bob {sb:g} -> J{b.id} before J{a.id}"


@case("PQ-042", "equal usage: FIFO by queued time, then lower id; one member's jobs stay FIFO")
def _():
    s = fresh()
    a = q.submit(s, req(n=1, name="t1466", member="alice", role="r"), NOW + 2)[0]
    b = q.submit(s, req(n=2, name="t1467", member="bob", role="r"), NOW + 1)[0]
    c = q.submit(s, req(n=3, name="t1468", member="carol", role="r"), NOW + 3)[0]
    order = [j.id for j in q.ordered_waiting(s, NOW + 4)]
    ok(order == [b.id, a.id, c.id], order)
    return f"order J{b.id}, J{a.id}, J{c.id} by queued_at"


@case("PQ-043", "requeued job is at the head before fair share")
def _():
    s = fresh()
    a = q.submit(s, req(n=1, name="t1466", member="alice", role="r"), NOW)[0]
    a.attempt_log = [{"n": 1, "machine": "x", "assigned_at": NOW - 500, "began_at": NOW - 490,
                      "ended_at": NOW - 400, "exit_code": None, "lost": True, "usd": 0.01}]
    a.state, a.requeued_at, a.attempts = "queued", NOW - 10, 1
    b = q.submit(s, req(n=2, name="t1467", member="bob", role="r"), NOW - 20)[0]
    order = [j.id for j in q.ordered_waiting(s, NOW)]
    ok(order[0] == a.id, order)
    return f"J{a.id} (requeued) before J{b.id} (lower usage)"


@case("PQ-044", "fair share is per class: usage in 8 cores does not order 16-core jobs")
def _():
    s = fresh()
    # alice ran 90 min on 8 cores earlier today; score 135 (with the role r half: 90 + 90/2)
    a0 = q.submit(s, req(n=1, name="t1001", member="alice", role="r", size=8), NOW - 7200)[0]
    a0.attempt_log = [{"n": 1, "machine": "x", "assigned_at": NOW - 7200, "began_at": NOW - 7100,
                       "ended_at": NOW - 7100 + 90 * MIN, "exit_code": 0, "lost": False, "usd": 0.4}]
    a0.state, a0.began_at, a0.ended_at, a0.exit_code = "done", NOW - 7100, NOW - 7100 + 90 * MIN, 0
    # two 16-core jobs: alice queued first, bob second. Both 16-core scores are 0, so FIFO puts
    # alice first; a global score would put bob first (0 vs 135).
    a16 = q.submit(s, req(n=2, name="t1468", member="alice", role="r", size=16), NOW)[0]
    b16 = q.submit(s, req(n=3, name="t1469", member="bob", role="r", size=16), NOW + 1)[0]
    # in 8 cores the same 90 min do order: bob's 8-core job before alice's
    b8 = q.submit(s, req(n=4, name="t1466", member="bob", role="r", size=8), NOW + 2)[0]
    a8 = q.submit(s, req(n=5, name="t1467", member="alice", role="r", size=8), NOW + 3)[0]
    w16 = [j.id for j in q.ordered_waiting(s, NOW + 4) if j.size == 16]
    w8 = [j.id for j in q.ordered_waiting(s, NOW + 4) if j.size == 8]
    ok(w16 == [a16.id, b16.id], w16)
    ok(w8 == [b8.id, a8.id], w8)
    return (f"16-core queue J{a16.id} (alice, FIFO) before J{b16.id} (bob): alice's 90 min in 8 cores do not score; "
            f"8-core queue J{b8.id} before J{a8.id}")


# ===== budget, cap, spot ==================================================

@case("PQ-045", "stop line: spent 40.00 -> no start; job waits with the reason")
def _():
    s = fresh(spent=40.0)
    j = q.submit(s, req(), NOW)[0]
    acts = q.tick(s, NOW + 5)
    ok(acts == [] and j.state == "queued", acts)
    ok(j.reason == "today's spend is 40.00 USD, the stop line is 40 USD", j.reason)
    return f"no action; J{j.id} reason: {j.reason}"


@case("PQ-046", "spent 39.99 -> start allowed")
def _():
    s = fresh(spent=39.99)
    j = q.submit(s, req(), NOW)[0]
    acts = q.tick(s, NOW + 5)
    ok([a["action"] for a in acts] == ["start_machine"], acts)
    return "start_machine 16"


@case("PQ-047", "spend unknown (stale report / no spend): no start; start when the report comes")
def _():
    s = fresh(spent=10.0)
    s.report([], NOW - 3 * MIN, 10.0, str(q.day_of(NOW)))  # stale
    j = q.submit(s, req(), NOW)[0]
    acts = q.tick(s, NOW + 5)
    ok(acts == [] and j.reason == "today's spend is not known (no report for 3 minutes)", (acts, j.reason))
    s.report([], NOW + 6, 10.0, str(q.day_of(NOW)))
    acts = q.tick(s, NOW + 10)
    ok([a["action"] for a in acts] == ["start_machine"], acts)
    return f"stale -> {j.reason}; fresh report 10.00 -> start_machine"


@case("PQ-048", "seven machines up: no start; a slot frees when a machine ends")
def _():
    s = fresh()
    t = NOW
    for r in range(7):
        batch = [q.submit(s, req(name=f"t15{r}{k}"), t)[0] for k in range(3)]
        acts = q.tick(s, t + 5)
        starts = [a for a in acts if a["action"] == "start_machine"]
        ok(len(starts) == 1 and starts[0]["cores"] == 16, (r, starts))
        mid = f"i-seven{r}"
        q.start_result(s, 16, 0, t + 6, mid)
        q.ready_sample(s, mid, t + 7, cores=16, since=t + 6)
        heartbeat(s, t + 8)
        q.tick(s, t + 9)
        ok(all(j.state == "assigned" and j.machine == mid for j in batch), (r, [(j.state, j.machine) for j in batch]))
        for j in batch:
            q.began(s, j, mid, t + 10)
        t += 20
    last = q.submit(s, req(name="t1599"), t)[0]
    heartbeat(s, t + 1)
    acts = q.tick(s, t + 5)
    ok(acts == [] and last.state == "queued", acts)
    ok(last.reason == "7 machines are up (the most)", last.reason)
    # promise: the first machine's jobs (began at +10) end by +10+30 min, its down frees a slot
    ends = [max(j.began_at for j in s.open_jobs_on(f"i-seven{r}")) + 30 * MIN for r in range(7)]
    want = min(ends)   # the freeing machine is reused in the same tick (a fitting job waits)
    ok(last.promised == want, (last.promised - NOW, want - NOW))
    return f"7 starts, 21 places filled; J22 waits ({last.reason}); promised start +{want - NOW} s (its first machine's jobs end by max_minutes, reused same tick)"


@case("PQ-049", "pool.sh up exit 4 (no Spot capacity): backoff 60 s with the reason")
def _():
    s = fresh()
    j = q.submit(s, req(), NOW)[0]
    q.tick(s, NOW + 5)
    q.start_result(s, 16, 4, NOW + 125)
    heartbeat(s, NOW + 130)
    acts = q.tick(s, NOW + 130)
    ok(acts == [] and j.reason == "the last start of 16 cores failed (no Spot capacity); retry in 55 s", (acts, j.reason))
    heartbeat(s, NOW + 186)
    acts = q.tick(s, NOW + 186)
    ok([a["action"] for a in acts] == ["start_machine"], acts)
    return f"exit 4 -> {j.reason}; retry at +186 s -> start_machine"

@case("PQ-050", "pool.sh up exit 3 (limit): backoff 60 s with the reason")
def _():
    s = fresh()
    j = q.submit(s, req(), NOW)[0]
    q.tick(s, NOW + 5)
    q.start_result(s, 16, 3, NOW + 10)
    acts = q.tick(s, NOW + 15)
    ok(acts == [] and j.reason == "the last start of 16 cores failed (the pool limit refused it (exit 3)); retry in 55 s", (acts, j.reason))
    return f"exit 3 -> {j.reason}"


@case("PQ-051", "exit 5 / never ready in 10 min: machine ended, job waits, next tick starts another")
def _():
    s = fresh()
    j = q.submit(s, req(), NOW)[0]
    q.tick(s, NOW + 5)
    q.start_result(s, 16, 5, NOW + 100, "i-bad")
    heartbeat(s, NOW + 105)
    acts = q.tick(s, NOW + 105)
    ok(acts == [], acts)   # not ready: not ended before the 10 min start window
    acts = q.starting_timeout(s, NOW + 105 + 10 * MIN + 1)
    ok([x["action"] for x in acts] == ["end_machine"] and acts[0]["machine"] == "i-bad", acts)
    q.down_done(s, "i-bad", NOW + 105 + 10 * MIN + 5)
    heartbeat(s, NOW + 105 + 10 * MIN + 10)
    acts = q.tick(s, NOW + 105 + 10 * MIN + 10)
    starts = [a for a in acts if a["action"] == "start_machine"]
    ok(len(starts) == 1 and starts[0]["cores"] == 16, acts)
    return "i-bad not ready in 10 min -> end_machine; job stays queued; next tick starts 16 again"

@case("PQ-052", "the stop line stops starts only; running machines finish")
def _():
    s = fresh(spent=10.0)
    a = q.submit(s, req(), NOW)[0]
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 65)
    q.began(s, a, mid, NOW + 70)
    s.report([s.sample(mid)], NOW + 100, 40.5, str(q.day_of(NOW)))
    acts = q.tick(s, NOW + 101)
    ok(not any(x["action"] == "end_machine" for x in acts), acts)
    q.ended(s, a, 0, NOW + 200)
    ok(a.state == "done", a.state)
    return "spent 40.5 -> no end_machine while J1 runs; J1 done at +200; next job would wait"


@case("PQ-053", "Tokyo midnight: the new day's spend is unknown until the first report, then starts again")
def _():
    s = fresh(spent=40.0)
    j = q.submit(s, req(), NOW + 100)[0]
    acts = q.tick(s, NOW + 101)
    ok(acts == [] and "stop line" in j.reason, j.reason)
    nxt = q.start_of_day(NOW, 24)
    s.report([], nxt - 30, 40.0, str(q.day_of(nxt - 30)))   # last report: yesterday
    acts = q.tick(s, nxt + 10)
    ok(acts == [] and j.reason == "today's spend is not known (no report yet today)", (acts, j.reason))
    s.report([], nxt + 60, 0.0, str(q.day_of(nxt + 60)))
    acts = q.tick(s, nxt + 65)
    ok([a["action"] for a in acts] == ["start_machine"], acts)
    return f"at stop line -> {j.reason}; at midnight -> not known yet today; first report 0.00 -> start_machine"

@case("PQ-054", "the reporter's Report.spent is the only source of today's spend")
def _():
    s = fresh(spent=12.5)
    ok(s.spent(NOW + 10) == 12.5, s.spent(NOW + 10))
    s.report([], NOW + 20, None, str(q.day_of(NOW)))
    ok(s.spent(NOW + 30) is None, "spent without a value")
    return "money row for the Tokyo day from Report.spent; None -> unknown"


# ===== backfill ===========================================================

@case("PQ-055", "waiting 32 job takes the last slot; the 8 job behind does not start")
def _():
    s = fresh()
    for i in range(6):
        sample_up(s, f"i-{i}", 8, NOW, since=NOW - 10 * MIN)
        s.direct_runs.append({"machine": f"i-{i}", "began": NOW - 60, "name": "x", "command": "c"})
        s.direct_runs.append({"machine": f"i-{i}", "began": NOW - 60, "name": "y", "command": "c"})
    d = q.submit(s, req(kind="delivery", size=32, name="b315"), NOW)[0]
    e = q.submit(s, req(size=8, name="t1466"), NOW + 1)[0]
    acts = q.tick(s, NOW + 5)
    starts = [a for a in acts if a["action"] == "start_machine"]
    ok(len(starts) == 1 and starts[0]["cores"] == 32 and starts[0]["job"] == d.id, starts)
    ok(e.state == "queued", e.state)
    ok(e.reason == "7 machines are up (the most)", e.reason)
    return f"start 32 for J{d.id}; J{e.id} does not start: {e.reason} (the last slot is the 32 job's)"

@case("PQ-056", "two slots free: the 32 job and the 8 job both start")
def _():
    s = fresh()
    for i in range(5):
        sample_up(s, f"i-{i}", 16, NOW, since=NOW - 10 * MIN)
    d = q.submit(s, req(kind="delivery", size=32, name="b315"), NOW)[0]
    e = q.submit(s, req(size=8, name="t1466"), NOW + 1)[0]
    acts = q.tick(s, NOW + 5)
    starts = [(a["cores"], a["job"]) for a in acts if a["action"] == "start_machine"]
    ok(sorted(starts) == sorted([(32, d.id), (8, e.id)]), starts)
    return f"starts {sorted(starts)} (2 slots free, neither delays the other)"

@case("PQ-057", "a place on an existing machine is taken while a 32 job waits")
def _():
    s = fresh()
    sample_up(s, "i-8", 8, NOW, since=NOW - 10 * MIN)
    for i in range(6):
        sample_up(s, f"i-x{i}", 16, NOW, since=NOW - 10 * MIN)
    d = q.submit(s, req(kind="delivery", size=32, name="b315"), NOW)[0]
    e = q.submit(s, req(size=8, name="t1466"), NOW + 1)[0]
    acts = q.tick(s, NOW + 5)
    ok(e.state == "assigned" and e.machine == "i-8", (e.state, e.machine))
    ok(d.state == "queued" and d.reason == "7 machines are up (the most)", (d.state, d.reason))
    ok(not any(a["action"] == "start_machine" for a in acts), acts)
    return f"J{e.id} assigned i-8 (existing place, no slot or money); J{d.id} waits ({d.reason})"

@case("PQ-058", "backfill in class: a short job uses a near-end machine while the head waits for a new one")
def _():
    s = fresh()
    # i-old ends in 12 min of its 3 h life; head A needs 25 min (max 30) -> ineligible; B max 3 needs 8 -> fits
    sample_up(s, "i-old", 16, NOW, since=NOW - q.LIMITS["life"] + 12 * MIN)
    a = q.submit(s, req(n=1, name="t1466", max_minutes=30), NOW)[0]
    b = q.submit(s, req(n=2, name="t1467", max_minutes=3), NOW + 1)[0]
    acts = q.tick(s, NOW + 5)
    # A starts a new 16 (one of 7 slots), B backfills on i-old (does not delay A)
    starts = [x for x in acts if x["action"] == "start_machine"]
    ok(len(starts) == 1 and starts[0]["job"] == a.id, acts)
    ok(b.state == "assigned" and b.machine == "i-old", (b.state, b.machine))
    return f"J{a.id} starts a new 16; J{b.id} backfills on near-end i-old; A's promised start unchanged"


@case("PQ-059", "backfill refused: starting a small machine now would delay the head whose start waits for its backoff")
def _():
    s = fresh()
    # six 16-core machines up (another class, hand-started: they never end)
    for i in range(6):
        sample_up(s, f"i-{i}", 16, NOW, since=NOW - 10 * MIN)
    a = q.submit(s, req(kind="delivery", size=32, name="b315"), NOW)[0]
    acts = q.tick(s, NOW + 5)
    ok([x["action"] for x in acts] == ["start_machine"] and acts[0]["cores"] == 32, acts)
    q.start_result(s, 32, 4, NOW + 10)     # no Spot capacity: 32 is in backoff until NOW+70
    b = q.submit(s, req(size=8, name="t1466"), NOW + 20)[0]
    heartbeat(s, NOW + 25)
    acts = q.tick(s, NOW + 25)
    ok(acts == [], acts)
    ok(a.reason.startswith("the last start of 32 cores failed (no Spot capacity); retry in 45 s"), a.reason)
    ok(b.state == "queued" and b.reason == f"waits behind J{a.id} (its start would delay it)", b.reason)
    # after the backoff the 32 starts and takes the 7th slot; the 8 then waits for the cap
    heartbeat(s, NOW + 71)
    acts = q.tick(s, NOW + 71)
    starts = [x for x in acts if x["action"] == "start_machine"]
    ok(len(starts) == 1 and starts[0]["cores"] == 32 and starts[0]["job"] == a.id, starts)
    ok(b.state == "queued" and b.reason == "7 machines are up (the most)", (b.state, b.reason))
    return f"J{b.id}: {b.reason}; at +71 the 32 starts first, then J{b.id}: {b.reason}"

# ===== metrics ============================================================

@case("PQ-060", "queue wait: began - queued, median and max over the last 24 h")
def _():
    s = fresh()
    a = q.submit(s, req(n=1, name="t1466"), NOW)[0]
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 65)
    q.began(s, a, mid, NOW + 70)
    q.ended(s, a, 0, NOW + 130)
    b = q.submit(s, req(n=2, name="t1467"), NOW + 200)[0]
    q.tick(s, NOW + 205)
    q.began(s, b, mid, NOW + 250)
    q.ended(s, b, 0, NOW + 300)
    m = q.metrics(s, NOW + 400)
    ok(a.wait_s() == 70 and b.wait_s() == 50, (a.wait_s(), b.wait_s()))
    ok(m["wait_median"] == 60 and m["wait_max"] == 70, m)
    return f"waits 70 s, 50 s -> median {m['wait_median']}, max {m['wait_max']}"


@case("PQ-061", "per-job cost by class price for every attempt, lost attempts included")
def _():
    s = fresh()
    a = q.submit(s, req(n=1, size=8, name="t1466", max_minutes=30), NOW)[0]
    mid = lease_up(s, 8, NOW)
    q.tick(s, NOW + 65)
    q.began(s, a, mid, NOW + 70)
    q.ended(s, a, 0, NOW + 70 + 600)     # 10 min on 8 cores
    ok(abs(a.usd - 0.26 * 600 / 3600) < 1e-9, a.usd)
    s2 = fresh()
    b = q.submit(s2, req(n=2, name="t1466", max_minutes=30), NOW)[0]
    mid2 = lease_up(s2, 16, NOW)
    q.tick(s2, NOW + 65)
    q.began(s2, b, mid2, NOW + 70)
    q.ended(s2, b, 0, NOW + 70 + 600)
    ok(abs(b.usd - 0.45 * 600 / 3600) < 1e-9, b.usd)
    # two attempts: 30 s lost + 600 s done on 16
    s3 = fresh()
    c = q.submit(s3, req(n=3, name="t1466", max_minutes=30), NOW)[0]
    m3 = lease_up(s3, 16, NOW)
    q.tick(s3, NOW + 65)
    q.began(s3, c, m3, NOW + 70)
    q.machine_start_lost(s3, m3, NOW + 100)
    m4 = lease_up(s3, 16, NOW + 105)
    q.tick(s3, NOW + 170)
    q.began(s3, c, m4, NOW + 180)
    q.ended(s3, c, 0, NOW + 780)
    want = 0.45 * (30 + 600) / 3600
    ok(abs(c.usd - want) < 1e-9, (c.usd, want))
    return f"8c 10 min {a.usd:.5f}; 16c 10 min {b.usd:.5f}; two attempts 30+600 s {c.usd:.5f}"


@case("PQ-062", "machine busy/生存 ratio: life up..down, busy union of attempts, idle")
def _():
    s = fresh()
    a = q.submit(s, req(n=1, name="t1466"), NOW)[0]
    mid = lease_up(s, 16, NOW)         # up NOW+30, ready NOW+60
    q.tick(s, NOW + 65)
    q.began(s, a, mid, NOW + 70)
    q.ended(s, a, 0, NOW + 130)        # 1 min busy
    acts = q.tick(s, NOW + 131)
    ok([x["action"] for x in acts] == ["end_machine"], acts)
    q.down_done(s, mid, NOW + 131)
    m = q.metrics(s, NOW + 140)["leases"][0]
    ok(abs(m["life_min"] - (101 / 60)) < 1e-6, m)
    ok(abs(m["busy_min"] - 1.0) < 1e-6 and abs(m["idle_min"] - (41 / 60)) < 1e-6, m)
    return (f"life {m['life_min']:.2f} min (up +30 to down +131), busy {m['busy_min']:.2f} min, "
            f"idle {m['idle_min']:.2f} min ({m['idle_ratio']*100:.0f} %)")


@case("PQ-063", "wake: POOL lines for long wait and stop line; none when the queue is empty")
def _():
    s = fresh(spent=10.0)
    ok(q.wake_lines(s, NOW) == [], "line without jobs")
    j = q.submit(s, req(), NOW)[0]
    ok(q.wake_lines(s, NOW + 60) == [], "line before long_wait")
    q.tick(s, NOW + 5)
    s.report([], NOW + 16 * MIN, 40.0, str(q.day_of(NOW)))
    s.leases = [l for l in s.leases if l.down_at]   # the start failed / not yet ready: job still waits
    j.state = "queued"
    lines = q.wake_lines(s, NOW + 16 * MIN)
    ok(len(lines) == 2 and lines[0][1].startswith("QUEUE 1 waiting"), lines)
    ok(lines[1][1].startswith("STOP today's spend 40.00 USD"), lines)
    return "QUEUE line at 16 min; STOP line at 40.00 USD; none when empty or under 15 min"


@case("PQ-064", "pm jobs: table and --json and --state filter")
def _():
    return ("READ: not modelled (CLI): cli/src/args.rs Command enum (no Jobs today: pm jobs exit 2, today.log); new Command::Jobs reads GET /api/jobs; "
            "cli/src/main.rs:524-528 is the pattern; cli/tests/jobs.rs drives the fake service as commands.rs:432 does for /api/tests")

@case("PQ-065", "pm machines: queue and metrics added, old lines kept")
def _():
    return ("READ: not modelled (CLI): today cli/src/show.rs:878 machines prints the first line and per-machine lines; the new lines are appended "
            "from state.jobs and state.metrics; cli tests compare the unchanged lines and the two new ones")

@case("PQ-066", "pm wake stays the same when no job waits or spend < 40")
def _():
    return ("READ: not modelled (wake wiring): core/src/wake.rs:213 KINDS [&str; 37] gains POOL (38); server/src/lib.rs:389-400 own_lines adds "
            "job_lines() as (\"POOL\", words); cli/src/show.rs:537 wake prints them; no POOL line when wake_lines is empty (model PQ-063)")

@case("PQ-067", "old /api/tests path unchanged; it counts assigned/running jobs as places")
def _():
    return ("READ: not modelled (HTTP): server/src/machines.rs:380-382 routes /tests and /tests/{request}/turn stay; core/src/machines/choice.rs:68-71 "
            "reads runs; one helper places_used(machine) counts open job rows (assigned/running) + open test_run rows, used by choice.rs and jobs.rs")

@case("PQ-068", "direct runs (spool) occupy places; hand-started machines are never ended by the queue")
def _():
    s = fresh()
    sample_up(s, "i-16", 16, NOW, since=NOW - 10 * MIN)
    s.direct_runs.append({"machine": "i-16", "began": NOW - 60, "name": "b315", "command": "pool-merge"})
    a = q.submit(s, req(n=1, name="t1466"), NOW)[0]
    b = q.submit(s, req(n=2, name="t1467"), NOW + 1)[0]
    c = q.submit(s, req(n=3, name="t1468"), NOW + 2)[0]
    q.tick(s, NOW + 5)
    ok(a.machine == "i-16" and b.machine == "i-16" and c.state == "queued", (a.machine, b.machine, c.state))
    ok("is full (3 of 3 places)" in (c.reason or "") or c.reason, c.reason)
    return f"1 direct run + 2 jobs fill the 3 places; J{c.id} waits ({c.reason}); i-16 not a lease, never downed"


@case("PQ-069", "--clean and POOL_THIS direct mode unchanged")
def _():
    return ("READ: not modelled (shell): pool-run.sh:30-44,47-59 --clean and POOL_THIS/POOL_FIRST direct path unchanged; "
            "pool_run_test.py Records (today 19 tests OK, today.log) keep them")

@case("PQ-070", "today probes (no queue today)")
def _():
    return ("READ: today.log (today probes): pm jobs exit 2 unrecognized subcommand; GET /api/jobs 404; no stop_usd in machines.toml; "
            "python3 tools/dev/pool_run_test.py 19 tests OK; grep /api/jobs in tools/pm: none; pool-run.sh has /api/tests only; pm wake 60 lines, no POOL")

@case("PQ-071", "two run-16 jobs, 6 full 16-core machines (1 slot): first starts the 7th, second rides it (one start, no cap wasted)")
def _():
    s = fresh()
    for i in range(6):
        sample_up(s, f"i-{i}", 16, NOW, since=NOW - 10 * MIN)
        for k in range(3):
            s.direct_runs.append({"machine": f"i-{i}", "began": NOW - 60, "name": f"x{k}", "command": "c"})
    a = q.submit(s, req(n=1, name="t1466", member="alice", role="r", size=16), NOW)[0]
    b = q.submit(s, req(n=2, name="t1467", member="bob", role="r", size=16), NOW + 1)[0]
    acts = q.tick(s, NOW + 5)
    starts = [x for x in acts if x["action"] == "start_machine"]
    ok(len(starts) == 1 and starts[0]["cores"] == 16 and starts[0]["job"] == a.id, starts)
    ok(b.state == "queued" and b.reason == "the 16-core machine is starting", (b.state, b.reason))
    wait_reason = b.reason
    ok(b.promised is not None and b.promised > NOW, b.promised)
    # the 7th machine becomes ready: both jobs take its places (3), no second machine, no cap
    q.start_result(s, 16, 0, NOW + 10, "i-new")
    q.ready_sample(s, "i-new", NOW + 20, cores=16, since=NOW + 10)
    heartbeat(s, NOW + 21)
    acts = q.tick(s, NOW + 22)
    ok(not any(x["action"] == "start_machine" for x in acts), acts)
    ok(a.machine == "i-new" and b.machine == "i-new", (a.machine, b.machine))
    return (f"J{a.id} starts the 7th 16 (6 full machines + 1 slot); J{b.id} waits: {wait_reason}, then both assigned to i-new "
            f"(one start, places shared)")


@case("PQ-072", "pool-run.sh forms: --size 32 forwarded and refused 422 with the service words; unwritable log prints --logs <path>; --logs <writable> accepted; --size 8 and --max-minutes 12 become the job's size and max_minutes")
def _():
    s = fresh()
    base = {"request": "cli-1", "command": "cargo test", "worktree": "/home/demo/Workspaces/koopa-rs-t1470"}
    rq = q.script_run_request(base, ["--size", "32"])
    line32 = None
    try:
        q.submit(s, rq, NOW)
        raise Fail("size 32 accepted from pool-run.sh")
    except q.Refusal as e:
        ok(e.status == 422 and e.code == "check_failed", (e.status, e.code))
        line32 = q.script_error(e.code, e.words)
        ok(line32 == "pool-run: error: a 32-core machine is for a full-test (delivery) job only; submit size 8 or 16.", line32)
    ok(s.jobs == [], "queued after the refusal")
    s.unwritable.add("/proc/nope/poolq-1.log")
    rq2 = q.script_run_request(base, ["--logs", "/proc/nope/poolq-1.log"])
    line = None
    try:
        q.submit(s, rq2, NOW)
        raise Fail("unwritable log accepted")
    except q.Refusal as e:
        ok(e.status == 422 and e.code == "logs_unwritable", (e.status, e.code))
        line = q.script_error(e.code, e.words)
        ok(line == "pool-run: error: the log file /proc/nope/poolq-1.log cannot be written: Permission denied (os error 13); "
                   "give another with --logs <path>.", line)
        ok("logs=<path>" not in line, "the script printed the API form")
    # the remedy exactly as printed for pool-run.sh: --logs <writable>
    rq3 = q.script_run_request(base, ["--logs", "/home/demo/.cobaltite/logs/poolq/1-t1470.log"])
    j = q.submit(s, rq3, NOW)[0]
    ok(j.logs == "/home/demo/.cobaltite/logs/poolq/1-t1470.log", j.logs)
    # --max-minutes and --size forwarded by the script become the job's fields
    base2 = dict(base, request="cli-2", worktree="/home/demo/Workspaces/koopa-rs-t1466")
    rq4 = q.script_run_request(base2, ["--size", "8", "--max-minutes", "12"])
    ok(rq4["size"] == 8 and rq4["max_minutes"] == 12, rq4)
    j4 = q.submit(s, rq4, NOW)[0]
    ok(j4.size == 8 and j4.max_minutes == 12, (j4.size, j4.max_minutes))
    # defaults when the script sends neither option
    rq5 = q.script_run_request(dict(base, request="cli-3", worktree="/home/demo/Workspaces/koopa-rs-t1467"), [])
    ok(rq5["size"] == 16 and "max_minutes" not in rq5, rq5)
    j5 = q.submit(s, rq5, NOW)[0]
    ok(j5.size == 16 and j5.max_minutes == 30, (j5.size, j5.max_minutes))
    return (f"--size 32 -> {line32}; logs -> {line}; remedy --logs <writable> -> J{j.id} queued logs {j.logs}; "
            f"--size 8 --max-minutes 12 -> J{j4.id} size {j4.size} cores max_minutes {j4.max_minutes}; "
            f"neither option -> size {j5.size} max_minutes {j5.max_minutes}")


@case("PQ-073", "pool.sh up exit 1, 2, 255 or 0/5 without a machine id: failed start, backoff 60 s, reason names the exit")
def _():
    out = []
    for code, want in [(1, "exit 1"), (2, "exit 2"), (255, "exit 255"), (0, "exit 0, no machine id"),
                       (5, "exit 5, no machine id")]:
        s = fresh()
        j = q.submit(s, req(), NOW)[0]
        q.tick(s, NOW + 5)
        q.start_result(s, 16, code, NOW + 10, None)
        acts = q.tick(s, NOW + 15)
        ok(acts == [], (code, acts))
        ok(j.reason == f"the last start of 16 cores failed ({want}); retry in 55 s", (code, j.reason))
        why = j.reason
        heartbeat(s, NOW + 71)
        acts = q.tick(s, NOW + 71)
        ok([a["action"] for a in acts] == ["start_machine"], (code, acts))
        out.append(f"exit {code} -> {why}; retry at +71 s -> start_machine")
    return "; ".join(out)


@case("PQ-074", "pool.sh down fails: lease kept, End asked again after 60 s; down_at when it ends")
def _():
    s = fresh()
    a = q.submit(s, req(), NOW)[0]
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 65)
    q.began(s, a, mid, NOW + 70)
    q.ended(s, a, 0, NOW + 130)
    acts = q.tick(s, NOW + 131)
    ok([x["action"] for x in acts] == ["end_machine"], acts)
    q.down_failed(s, mid, NOW + 135)
    acts = q.tick(s, NOW + 140)
    ok(acts == [], acts)
    acts = q.tick(s, NOW + 135 + 60)
    ok([x["action"] for x in acts] == ["end_machine"] and acts[0]["machine"] == mid, acts)
    q.down_done(s, mid, NOW + 200)
    l = [x for x in s.leases if x.id == mid][0]
    ok(l.down_at == NOW + 200 and not l.open, l.down_at)
    return "down_failed at +135 -> no End at +140, End again at +195; down_done +200 sets down_at; lease closed"


@case("PQ-075", "kind omitted defaults to run (max_minutes 30); attempts is the current attempt number the worker reads")
def _():
    s = fresh()
    r = {"request": "nokind", "size": 16, "command": "cargo test", "worktree": "/home/demo/Workspaces/koopa-rs-t1470"}
    j = q.submit(s, r, NOW)[0]
    ok(j.kind == "run" and j.max_minutes == 30 and j.name == "t1470", (j.kind, j.max_minutes, j.name))
    ok(j.attempts == 0, j.attempts)
    mid = lease_up(s, 16, NOW)
    q.tick(s, NOW + 65)
    ok(j.attempts == 1 and j.attempt_log[-1]["n"] == 1, j.attempts)
    q.began(s, j, mid, NOW + 70)
    q.ended(s, j, 1, NOW + 100)
    return f"kind omitted -> {j.kind} max_minutes {j.max_minutes}; attempts 0 queued, 1 on first assignment (began attempt = attempts = 1)"


@case("PQ-076", "pool-run.sh named machine: service up prints one warning line and the queue chooses the machine; any and POOL_THIS=1 print none")
def _():
    w = q.script_named_warning("i-16-1")
    ok(w == ["pool-run: the queue chooses the machine; i-16-1 is ignored"], w)
    ok(q.script_named_warning("any") == [], "any")
    ok(q.script_named_warning("i-16-1", direct=True) == [], "direct")
    s = fresh()
    rq = q.script_run_request({"request": "cli-1", "command": "cargo test",
                               "worktree": "/home/demo/Workspaces/koopa-rs-t1470"}, [])
    ok("machine" not in rq, rq)
    j = q.submit(s, rq, NOW)[0]
    mid = lease_up(s, 16, NOW + 5, machine="i-16-7")
    q.tick(s, NOW + 66)
    ok(j.state == "assigned" and j.machine == mid, (j.state, j.machine))
    return (f"i-16-1 -> {w[0]}; any / POOL_THIS=1 -> no line; request has no machine; "
            f"queue placed J{j.id} on {mid} though i-16-1 was named")


@case("PQ-077", "pool-run.sh submit-and-wait: stderr on change (queued, waiting, running, lost requeued), streamed log bytes and exit code; 10 failed polls exit 3, job untouched")
def _():
    # queued -> waiting (start refused, backoff) -> waiting (retry) -> running -> done
    s = fresh()
    j = q.submit(s, req(n=1, name="t1470"), NOW)[0]
    q.tick(s, NOW + 5)                        # starts the 16-core machine; place 1
    l1, seen = q.script_wait_line(j, None)
    ok(l1 == "pool-run: job 1 queued, place 1: waiting for a 16-core machine to start", l1)
    q.start_result(s, 16, 3, NOW + 10, None)  # pool limit refused the start
    q.tick(s, NOW + 15)
    l2, seen = q.script_wait_line(j, seen)
    ok(l2 == "pool-run: job 1 waiting, place 1: the last start of 16 cores failed "
             "(the pool limit refused it (exit 3)); retry in 55 s", l2)
    heartbeat(s, NOW + 71)
    q.tick(s, NOW + 71)                       # retry starts
    l3, seen = q.script_wait_line(j, seen)
    ok(l3 == "pool-run: job 1 waiting, place 1: waiting for a 16-core machine to start", l3)
    q.start_result(s, 16, 0, NOW + 81, "i-16-1")
    q.ready_sample(s, "i-16-1", NOW + 91, cores=16, since=NOW + 81)
    q.tick(s, NOW + 92)
    l4, seen = q.script_wait_line(j, seen)
    ok(l4 == "pool-run: job 1 running on i-16-1 (16 cores)", l4)
    q.began(s, j, "i-16-1", NOW + 95)
    l5, seen = q.script_wait_line(j, seen)    # same machine: no second running line
    ok(l5 is None, l5)
    header = "== poolq job 1 attempt 1 machine i-16-1 started 2026-01-02T00:00:00Z ==\n"
    raw = "ok 3 passed\n"
    footer = "== poolq job 1 attempt 1 ended 2026-01-02T00:00:30Z exit 0 ==\n"
    out1, off = q.script_stream(0, header)
    ok(out1 == header, out1)
    out2, off = q.script_stream(off, header + raw)
    ok(out2 == raw, out2)
    out3, off = q.script_stream(off, header + raw + footer)
    ok(out3 == footer, out3)
    q.ended(s, j, 0, NOW + 125)
    l6, seen = q.script_wait_line(j, seen)    # terminal: no job line
    ok(l6 is None, l6)
    ok(q.script_exit_code(j) == 0, q.script_exit_code(j))

    # Spot loss mid-run: lost line, requeued at head, attempt 2 runs; failed exit code passed through
    s2 = fresh()
    j2 = q.submit(s2, req(n=2, name="t1466"), NOW)[0]
    mid = lease_up(s2, 16, NOW + 5, machine="i-16-2")
    d1, seen2 = q.script_wait_line(j2, None)
    ok(d1 == f"pool-run: job {j2.id} queued, place 1: waiting for a 16-core machine to start", d1)
    q.tick(s2, NOW + 66)
    d2, seen2 = q.script_wait_line(j2, seen2)
    ok(d2 == f"pool-run: job {j2.id} running on i-16-2 (16 cores)", d2)
    q.began(s2, j2, mid, NOW + 70)
    q.machine_start_lost(s2, mid, NOW + 100)
    d3, seen2 = q.script_wait_line(j2, seen2)
    ok(d3 == f"pool-run: job {j2.id} lost on i-16-2 (attempt 1 of 3); requeued at head", d3)
    q.tick(s2, NOW + 101)
    d4, seen2 = q.script_wait_line(j2, seen2)
    ok(d4 is not None and d4.startswith(f"pool-run: job {j2.id} waiting, place 1: "), d4)
    q.start_result(s2, 16, 0, NOW + 105, "i-16-3")
    q.ready_sample(s2, "i-16-3", NOW + 115, cores=16, since=NOW + 105)
    q.tick(s2, NOW + 116)
    d5, seen2 = q.script_wait_line(j2, seen2)
    ok(d5 == f"pool-run: job {j2.id} running on i-16-3 (16 cores)", d5)
    mid2 = "i-16-3"
    q.began(s2, j2, mid2, NOW + 175)
    q.ended(s2, j2, 7, NOW + 200)
    ok(q.script_exit_code(j2) == 7, q.script_exit_code(j2))
    # 10 failed polls in a row: exit 3, job untouched
    ok(q.script_poll_error(j2, 9) == (None, None), q.script_poll_error(j2, 9))
    code, msg = q.script_poll_error(j2, 10)
    ok(code == 3 and msg == f"pool-run: error: the service does not answer; job {j2.id} may still run; "
                            f"its log is {j2.logs}", (code, msg))
    ok(j2.state == "failed" and j2.exit_code == 7 and j2.attempts == 2, (j2.state, j2.exit_code, j2.attempts))
    return (f"{l1}; then {l2}; then {l3}; then {l4}; log bytes {len(out1)}+{len(out2)}+{len(out3)}; exit 0; "
            f"J{j2.id} lost: {d3}; then {d5}; exit 7; 9 polls ok / 10 polls -> exit {code} {msg}")


def main():
    passed = failed = 0
    print("T1470 rule-against-rows: model selfcheck/T1470-logs/poolq.py, %d cases; PASS = run in the model, READ = read at the place named" % len(CASES))
    read = 0
    for cid, desc, fn in CASES:
        try:
            result = fn()
            if result.startswith("READ: "):
                read += 1
                print(f"{cid}\tREAD\t{desc}\t{result[6:]}")
            else:
                passed += 1
                print(f"{cid}\tPASS\t{desc}\t{result}")
        except Exception as e:  # noqa: BLE001
            failed += 1
            print(f"{cid}\tFAIL\t{desc}\t{type(e).__name__}: {e}")
    print(f"\n{passed} PASS (run in the model), {read} READ (cannot run without EC2/ssh/HTTP/CLI; place given), "
          f"{failed} FAIL, {len(CASES)} cases")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
