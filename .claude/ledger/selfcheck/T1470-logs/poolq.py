"""Model of the T1470 pool job queue rules (tools/pm/DESIGN.md 6.7 planned).

Pure state machine: submit validation, per-class queues, fair share, bin-packing,
backfill/promised start, 40 USD stop line, 7 machines, start/end leases, Spot loss
requeue, max_minutes timeout, metrics. No network, no EC2, no clock: `now` is a number.
A case in rule_model.py drives it and prints what it did."""

import re
import statistics

MIN = 60
HOUR = 3600

LIMITS = {
    "most": 7,
    "life": 180 * MIN,          # machine ends itself then
    "stop_usd": 40.0,           # machines.toml stop_usd (new)
    "tick": 5,                  # seconds
    "boot": 90,                 # expected up -> ready
    "start_backoff": 60,
    "starting": 10 * MIN,
    "max_attempts": 3,
    "spare": 5 * MIN,
    "unknown_run": 20 * MIN,
    "disk_free_gb": 8.0,
    "memory_low_gb": 4.0,
    "report_old": 2 * MIN,
    "long_wait": 15 * MIN,
}

# cores: (places, usd per hour). places(32) = 5 is machines.toml for the old direct /api/tests path
# (test_run rows and choice.rs); queue jobs on 32 cores are delivery-only and take the machine alone (1 place).
SIZES = {32: (5, 0.80), 16: (3, 0.45), 8: (2, 0.26)}

KINDS = ("run", "seed", "delivery")
DEFAULT_MAX = {"run": 30, "seed": 45, "delivery": 90}
NAME_RE = re.compile(r"^[A-Za-z0-9_][A-Za-z0-9._-]*$")
REQ_RE = re.compile(r"^[A-Za-z0-9._-]{1,64}$")


class Refusal(Exception):
    def __init__(self, words, status=422, code="check_failed"):
        super().__init__(words)
        self.words = words
        self.status = status
        self.code = code


def day_of(t, offset=0):
    # Tokyo is UTC+9, no DST.
    return (t + 9 * HOUR + offset) // (24 * HOUR)


def start_of_day(t, offset=0):
    return (day_of(t, offset)) * 24 * HOUR - 9 * HOUR


class Job:
    def __init__(self, id, req, now):
        self.id = id
        self.request = req["request"]
        self.kind = req.get("kind", "run")
        self.size = req["size"]
        self.command = req.get("command", "")
        self.worktree = req["worktree"]
        self.name = req["name"]
        self.branch = req.get("branch")
        self.commit = req.get("commit")
        self.uncommitted = req.get("uncommitted")
        self.member = req.get("member") or "unknown"
        self.role = req.get("role") or "unknown"
        self.max_minutes = req.get("max_minutes") or DEFAULT_MAX[self.kind]
        self.logs = req.get("logs")
        self.state = "queued"
        self.queued_at = now
        self.requeued_at = None
        self.assigned_at = None
        self.began_at = None
        self.ended_at = None
        self.exit_code = None
        self.machine = None
        self.attempts = 0
        self.usd = 0.0
        self.worker_pid = None
        self.reason = None
        self.promised = None
        self.place = None
        self.attempt_log = []       # dicts: n, machine, assigned_at, began_at, ended_at, exit_code, lost, usd
        self.payload = {k: req.get(k) for k in
                        ("kind", "size", "command", "worktree", "name", "branch", "commit",
                         "uncommitted", "max_minutes", "member", "role", "logs")}

    @property
    def open(self):
        return self.state in ("queued", "assigned", "running")

    def wait_s(self):
        return None if self.began_at is None else self.began_at - self.queued_at


class Lease:
    def __init__(self, seq, cores, by_job, asked_at):
        self.seq = seq
        self.id = None
        self.cores = cores
        self.by_job = by_job
        self.asked_at = asked_at
        self.up_at = None
        self.ready_at = None
        self.down_asked_at = None
        self.down_fail_at = None
        self.down_at = None
        self.gone = False

    @property
    def open(self):
        return self.down_at is None and not self.gone


class Sample:
    """One machine in the last report (the reporter's sample)."""

    def __init__(self, id, cores, since, ready=True, disk_free_gb=100.0, memory_free_gb=50.0,
                 answers=True, drained=False, held_for=None, under_full_test=False):
        self.id = id
        self.cores = cores
        self.since = since
        self.ready = ready
        self.disk_free_gb = disk_free_gb
        self.memory_free_gb = memory_free_gb
        self.answers = answers
        self.drained = drained
        self.held_for = held_for
        self.under_full_test = under_full_test


class State:
    def __init__(self, now):
        self.now = now
        self.jobs = []
        self.leases = []
        self.samples = []           # from the last report
        self.report_at = None       # when the last report came
        self.report_spent = None    # USD of the Tokyo day from that report
        self.report_day = None
        self.backoff_until = {}     # cores -> time
        self.last_fail = {}         # cores -> (code, why)
        self.direct_runs = []       # spool runs on a machine: dict(machine, began, name, command)
        self.next_job = 1
        self.next_lease = 1
        self.ledger = "/home/demo/Workspaces/koopa-rs/.claude/ledger"
        self.home = "/home/demo"
        self.unwritable = set()     # log paths that cannot be written (the model's fake disk)
        self.workers = {}           # job id -> pid (None: the worker is gone)
        self.next_pid = 1000
        self.actions = []           # what the last tick asked the runner to do
        self.last_ok_duration = {}  # command -> seconds of its last done attempt
        self.ended_history = []     # (job) copies for metrics after removal? jobs stay

    # ---- helpers -------------------------------------------------------
    def price(self, cores):
        return SIZES[cores][1]

    def places(self, cores):
        return SIZES[cores][0]

    def report(self, samples, now, spent=None, day=None):
        self.report_at = now
        self.samples = samples
        self.report_spent = spent
        self.report_day = day if day is not None else str(day_of(now))

    def spent(self, t):
        """USD of the day at t, from the last report plus the machines up since then (linear)."""
        base = self.report_spent
        if base is None or self.report_day != str(day_of(t)):
            return None
        if self.report_at is None or t - self.report_at > LIMITS["report_old"]:
            return None
        extra = 0.0
        for l in self.leases:
            if l.id is not None and l.up_at is not None and t > self.report_at:
                extra += self.price(l.cores) * (t - self.report_at) / HOUR
        return base + extra

    def find(self, job_id):
        for j in self.jobs:
            if j.id == job_id:
                return j
        return None

    def sample(self, machine):
        for s in self.samples:
            if s.id == machine:
                return s
        return None

    def lease_of(self, machine):
        for l in self.leases:
            if l.id == machine and l.open:
                return l
        return None

    def open_jobs_on(self, machine):
        return [j for j in self.jobs if j.machine == machine and j.state in ("assigned", "running")]

    def live_machines(self):
        """Machines that count for the cap of 7: leases not down, plus report machines without a lease."""
        ids = set()
        count = 0
        for l in self.leases:
            if l.open:
                count += 1
                if l.id:
                    ids.add(l.id)
        for s in self.samples:
            if s.id not in ids and s.answers:
                # a machine in the last report that is running and not one of ours
                count += 1
        return count

    def up_machines(self, t):
        """Machines (id, cores, since, sample) a job can be placed on now."""
        out = []
        for l in self.leases:
            if l.open and l.id and l.ready_at is not None:
                s = self.sample(l.id)
                out.append((l.id, l.cores, l.up_at, s, l))
        leased = {l.id for l in self.leases if l.open and l.id}
        for s in self.samples:
            if s.id not in leased and s.answers and s.ready:
                out.append((s.id, s.cores, s.since, s, None))
        return out

    def machines_up_or_starting(self):
        return self.live_machines()


# ---- submit -------------------------------------------------------------

def resolve_owner(worktree_name, assignments):
    """The service resolves the owner before it calls submit: timetabled tasks map to author+role."""
    m = re.match(r"^t(\d{4})", worktree_name)
    if m and m.group(1) in assignments:
        member, role = assignments[m.group(1)]
        return member, role
    return "unknown", "unknown"


def submit(state, req, now, assignments=None):
    req = dict(req)
    name = req.get("name") or req["worktree"].rstrip("/").rsplit("/", 1)[-1]
    name = name[len("koopa-rs-"):] if name.startswith("koopa-rs-") else name
    req["name"] = name
    req.setdefault("kind", "run")
    # 1 request key first: a repeat returns the job it made, it is not a second job
    r = req.get("request", "")
    if not isinstance(r, str) or not REQ_RE.match(r):
        raise Refusal("request must be letters, digits, . _ - and at most 64 characters.")
    for old in state.jobs:
        if old.request == r:
            payload = {k: req.get(k) for k in old.payload}
            same = payload == old.payload and old.worktree == req["worktree"]
            if same:
                return old, True
            raise Refusal(f"job {old.id} was already submitted with this request.")
    kind = req.get("kind")
    if kind not in KINDS:
        raise Refusal("kind is run, seed or delivery.")
    size = req.get("size")
    if size not in SIZES:
        raise Refusal("size must be 8, 16 or 32 (cores).")
    if size == 32 and kind != "delivery":
        raise Refusal("a 32-core machine is for a full-test (delivery) job only; submit size 8 or 16.")
    if kind == "delivery" and size != 32:
        raise Refusal("a delivery job runs on 32 cores: size 32.")
    if not NAME_RE.match(name):
        raise Refusal(f"the name {name} has other characters than letters, digits, . _ -")
    command = req.get("command", "")
    if kind != "seed" and not str(command).strip():
        raise Refusal("the command is empty.")
    if kind == "seed" and not req.get("commit"):
        raise Refusal("a seed job needs the commit to build.")
    mx = req.get("max_minutes")
    if mx is not None and (not isinstance(mx, int) or not 1 <= mx <= 180):
        raise Refusal("max_minutes must be 1 to 180 (a machine ends after 180 minutes).")
    for old in state.jobs:
        if old.open and old.name == name:
            raise Refusal(f"another job of {name} is under way (J{old.id}); one run at a time for each worktree.")
    member, role = req.get("member"), req.get("role")
    if not member:
        member, role = resolve_owner(name, assignments or {})
    # log path is opened before the job is queued: a job whose log cannot be written is not queued
    new_id = state.next_job
    logs = req.get("logs")
    if not logs:
        m = re.match(r"^t(\d{4})", name)
        if m:
            logs = f"{state.ledger}/selfcheck/T{m.group(1)}-logs/poolq-{new_id}.log"
        else:
            logs = f"{state.home}/.cobaltite/logs/poolq/{new_id}-{name}.log"
    if logs in state.unwritable:
        raise Refusal(f"the log file {logs} cannot be written: Permission denied (os error 13); give another with logs=<path>.",
                      422, "logs_unwritable")
    req2 = dict(req)
    req2["member"], req2["role"] = member, role
    job = Job(new_id, req2, now)
    job.payload = {k: req.get(k) for k in
                   ("kind", "size", "command", "worktree", "name", "branch", "commit",
                    "uncommitted", "max_minutes", "member", "role", "logs")}
    job.logs = logs
    state.next_job += 1
    state.jobs.append(job)
    return job, False


# ---- usage and order ----------------------------------------------------

def usage(state, t, cores=None):
    """Member and role usage in machine-minutes within one class (cores), or all classes when None:
    running elapsed + attempts ended in the last 24 h. Fair share asks usage(state, t, job.size):
    machine-minutes on machines of another class do not score (8-core work does not order 16-core jobs).
    The metrics (total usage per member) pass cores=None."""
    member, role = {}, {}
    since = t - 24 * HOUR
    for j in state.jobs:
        if cores is not None and j.size != cores:
            continue
        mins = 0.0
        for a in j.attempt_log:
            if a["began_at"] is None:
                continue
            end = a["ended_at"] if a["ended_at"] is not None else t
            if end > since:
                mins += (min(end, t) - max(a["began_at"], since)) / MIN
        if j.state == "running" and j.began_at is not None and t > since:
            # counted by its open attempt? the open attempt is appended at began; avoid double count
            pass
        if mins > 0:
            member[j.member] = member.get(j.member, 0.0) + mins
            role[j.role] = role.get(j.role, 0.0) + mins
    return member, role


def score(state, job, t):
    # per class: the job's own core count only (design 6 step 2)
    member, role = usage(state, t, job.size)
    return member.get(job.member, 0.0) + role.get(job.role, 0.0) / 2.0


def order_key(state, job, t):
    # requeued jobs go to the head of their class queue (earlier requeue first)
    if job.requeued_at is not None:
        return (0, job.requeued_at, 0.0, 0, job.id)
    return (1, 0, score(state, job, t), job.queued_at, job.id)


def ordered_waiting(state, t):
    return sorted([j for j in state.jobs if j.state == "queued"], key=lambda j: order_key(state, j, t))


# ---- eligibility and placement -----------------------------------------

def needed_time(state, job):
    if job.kind == "seed":
        last = state.last_ok_duration.get(job.command, LIMITS["unknown_run"])
        return min(job.max_minutes * MIN, max(LIMITS["unknown_run"], last)) + LIMITS["spare"]
    last = state.last_ok_duration.get(job.command, LIMITS["unknown_run"])
    return min(job.max_minutes * MIN, max(LIMITS["unknown_run"], last)) + LIMITS["spare"]


def machine_ineligible(state, job, mid, cores, since, s, lease, t, reserved=None):
    """Why this machine cannot take job (word), or None."""
    if cores != job.size:
        return None  # wrong class: not even considered
    if s is None and (lease is None or lease.ready_at is None):
        return f"the {cores}-core machine {mid} is starting"
    if s is not None:
        if not s.answers:
            return f"machine {mid} does not answer"
        if not s.ready:
            return f"the {cores}-core machine {mid} is starting"
        if s.drained:
            return f"machine {mid} is drained"
        if s.held_for and s.held_for != job.worktree:
            return f"machine {mid} is held for {s.held_for}"
        if s.under_full_test and job.kind != "delivery":
            return f"machine {mid} is under a full test"
        if s.disk_free_gb < LIMITS["disk_free_gb"]:
            return f"machine {mid} has {s.disk_free_gb:g} GB free (< 8)"
        if s.memory_free_gb < LIMITS["memory_low_gb"]:
            return f"machine {mid} has {s.memory_free_gb:g} GB memory free (< 4)"
    used = len(state.open_jobs_on(mid))
    used += sum(1 for d in state.direct_runs if d["machine"] == mid and d["began"] is not None)
    if job.kind == "delivery":
        if used > 0:
            return f"machine {mid} has work on it; a delivery job uses the whole 32-core machine"
    else:
        if any(j.kind == "delivery" for j in state.open_jobs_on(mid)):
            return f"a delivery job uses the whole 32-core machine {mid}"
    free = state.places(cores) - used
    if free <= 0:
        return f"machine {mid} is full ({used} of {state.places(cores)} places)"
    left = since + LIMITS["life"] - t
    need = needed_time(state, job)
    if left < need:
        return f"machine {mid} ends in {max(0, left) // MIN} min, less than the {need // MIN + (1 if need % MIN else 0)} min the job needs"
    return None


def candidates(state, job, t):
    out = []
    for (mid, cores, since, s, lease) in state.up_machines(t):
        if cores != job.size:
            continue
        why = machine_ineligible(state, job, mid, cores, since, s, lease, t)
        if why is None:
            out.append((mid, cores, since, s, lease))
    return out


def free_places(state, job, mid, cores):
    used = len(state.open_jobs_on(mid))
    used += sum(1 for d in state.direct_runs if d["machine"] == mid and d["began"] is not None)
    if job.kind == "delivery":
        return 1 if used == 0 else 0
    return state.places(cores) - used


def choose_machine(state, job, t):
    cands = candidates(state, job, t)
    if not cands:
        return None
    # bin-packing within the class: the tightest machine that still has a place
    def key(c):
        mid, cores, since, s, lease = c
        return (free_places(state, job, mid, cores), -(s.disk_free_gb if s else 0),
                -(since + LIMITS["life"]), mid)
    return sorted(cands, key=key)[0]


# ---- promised start and backfill ---------------------------------------

def start_allowed_reason(state, job, t, extra=None):
    """Why a new machine of job.size cannot start now (word), or None when it can."""
    starting = [l for l in state.leases if l.open and l.cores == job.size and l.ready_at is None]
    if starting and extra is None:
        where = starting[0].id or "is starting"
        return f"the {job.size}-core machine {where} is starting" if starting[0].id else f"the {job.size}-core machine is starting"
    if state.backoff_until.get(job.size, 0) > t:
        code, why = state.last_fail.get(job.size, (4, "no Spot capacity"))
        return f"the last start of {job.size} cores failed ({why}); retry in {state.backoff_until[job.size] - t} s"
    # (reasons in order: last start failed with <why>; spend not known; stop line; cap 7; backfill)
    sp = state.spent(t)
    if sp is None:
        if state.report_day != str(day_of(t)):
            return "today's spend is not known (no report yet today)"
        age = 1 if state.report_at is None else (t - state.report_at) // MIN
        return f"today's spend is not known (no report for {age} minutes)"
    if sp >= LIMITS["stop_usd"]:
        return f"today's spend is {sp:.2f} USD, the stop line is 40 USD"
    count = state.live_machines() + (1 if extra else 0)
    if count >= LIMITS["most"]:
        return f"{LIMITS['most']} machines are up (the most)"
    return None


def _sim_machines(state, t, extra=None):
    """Copy of the machines for the simulation: list of dicts."""
    out = []
    for (mid, cores, since, s, lease) in state.up_machines(t):
        jobs = state.open_jobs_on(mid)
        ends = []
        for j in jobs:
            if j.state == "running":
                ends.append(elapsed_end(j, t))
            else:
                ends.append(t + j.max_minutes * MIN)
        out.append({"id": mid, "cores": cores, "since": since, "lease": lease,
                    "ends": ends, "ready_at": t, "starting": False})
    for l in state.leases:
        if l.open and (l.id is None or l.ready_at is None):
            ready = l.ready_at if l.ready_at is not None else (l.up_at or l.asked_at) + LIMITS["boot"]
            out.append({"id": l.id, "cores": l.cores, "since": l.up_at or t, "lease": l,
                        "ends": [], "ready_at": max(t, ready), "starting": True})
    if extra:
        out.append({"id": "new", "cores": extra, "since": t, "lease": None, "ends": [],
                    "ready_at": t + LIMITS["boot"], "starting": True})
    return out


def elapsed_end(job, t):
    """When a running job is sure to be over: its max_minutes, or its machine's life."""
    end = job.began_at + job.max_minutes * MIN
    if job.machine:
        for l in job.lease_state() if hasattr(job, "lease_state") else []:
            pass
    return end


def promised_start(state, job, t, extra=None, horizon=26 * HOUR):
    """Earliest time job can be assigned (began) under the current commitments.

    Simulated to the minute: existing machine places free as their jobs end, machines with no
    job left leave (freeing a cap slot), leases become ready, backoff ends, spend grows linearly,
    Tokyo midnight opens a new day (spend known again a minute after, with a report)."""
    if extra is None and _can_place_now(state, job, t):
        return t
    if extra is None and _can_start_now(state, job, t):
        return t + LIMITS["boot"]
    end_time = t + horizon
    # event-driven simulation in steps of one minute, simple and deterministic
    sim_jobs = []
    for j in state.jobs:
        if j.state in ("assigned", "running") and j.machine:
            end = (j.began_at + j.max_minutes * MIN) if j.state == "running" else (t + j.max_minutes * MIN)
            sim_jobs.append({"machine": j.machine, "kind": j.kind, "end": end, "id": j.id})
    sim_leases = []
    for l in state.leases:
        if l.open:
            sim_leases.append({"id": l.id, "cores": l.cores, "since": l.up_at if l.up_at is not None else t,
                               "ready_at": (l.ready_at if l.ready_at is not None else
                                            ((l.up_at or l.asked_at) + LIMITS["boot"])),
                               "down": False})
    extra_lease = None
    if extra:
        extra_lease = {"id": None, "cores": extra, "since": t, "ready_at": t + LIMITS["boot"], "down": False}
    sim_direct = [dict(d) for d in state.direct_runs if d["began"] is not None and d["machine"]]
    for d in sim_direct:
        d["end"] = t + LIMITS["unknown_run"]
    tt = t
    while tt <= end_time:
        # jobs and direct runs that ended by tt
        sim_jobs = [j for j in sim_jobs if j["end"] > tt]
        sim_direct = [d for d in sim_direct if d["end"] > tt]
        machines = []
        for l in sim_leases + ([extra_lease] if extra_lease else []):
            if l["down"]:
                continue
            if l["cores"] != job.size:
                # keep counting for slots and money
                machines.append(l)
                continue
            if l["ready_at"] > tt or l["since"] + LIMITS["life"] <= tt:
                continue
            place = free_places_sim(state, job, l, sim_jobs, sim_direct, tt)
            if place:
                return tt
            machines.append(l)
        # did a machine with no job end (freeing a slot)?
        for l in sim_leases:
            if l["down"] or l["ready_at"] > tt:
                continue
            busy = any(j["machine"] == l["id"] for j in sim_jobs) or any(d["machine"] == l["id"] for d in sim_direct)
            if l["id"] is not None and not busy:
                l["down"] = True
        # cap and budget at tt
        live = sum(1 for l in sim_leases if not l["down"]) + (1 if extra_lease else 0)
        report_machines = [s for s in state.samples if s.answers and s.id not in {l["id"] for l in sim_leases}]
        live += len(report_machines)
        if live < LIMITS["most"] and state.backoff_until.get(job.size, 0) <= tt:
            sp = _spent_sim(state, tt, sim_leases, report_machines)
            if sp is not None and sp < LIMITS["stop_usd"]:
                return tt + LIMITS["boot"]
        # advance to the next event (a whole minute, or a job end, or a ready time)
        events = [tt + MIN]
        events += [j["end"] for j in sim_jobs if j["end"] > tt]
        events += [d["end"] for d in sim_direct if d["end"] > tt]
        events += [l["ready_at"] for l in sim_leases if l["ready_at"] > tt]
        events += [l["since"] + LIMITS["life"] for l in sim_leases if l["since"] + LIMITS["life"] > tt]
        if state.backoff_until.get(job.size, 0) > tt:
            events.append(state.backoff_until[job.size])
        nxt_day = start_of_day(tt, 24)
        if nxt_day > tt:
            events.append(nxt_day + MIN)
        tt = min(e for e in events if e is not None and e > tt)
    return None


def free_places_sim(state, job, l, sim_jobs, sim_direct, tt):
    mid = l["id"]
    if l.get("starting") or l["ready_at"] > tt:
        return False
    if l["cores"] != job.size:
        return False
    sample = state.sample(mid) if mid else None
    if sample is not None:
        if not sample.answers or not sample.ready or sample.drained or sample.under_full_test and job.kind != "delivery":
            return False
        if sample.held_for and sample.held_for != job.worktree:
            return False
        if sample.disk_free_gb < LIMITS["disk_free_gb"] or sample.memory_free_gb < LIMITS["memory_low_gb"]:
            return False
        since = sample.since
    else:
        since = l["since"]
    left = since + LIMITS["life"] - tt
    if left < needed_time(state, job):
        return False
    jobs_here = [j for j in sim_jobs if j["machine"] == mid]
    direct_here = [d for d in sim_direct if d["machine"] == mid]
    used = len(jobs_here) + len(direct_here)
    if job.kind == "delivery":
        return used == 0
    if any(j["kind"] == "delivery" for j in jobs_here):
        return False
    return used < state.places(l["cores"])


def _spent_sim(state, tt, sim_leases, report_machines):
    day = str(day_of(tt))
    if state.report_at is not None and tt - state.report_at <= LIMITS["report_old"] and state.report_day == day and state.report_spent is not None:
        base = state.report_spent + sum(state.price(l["cores"]) * (tt - state.report_at) / HOUR for l in sim_leases)
        return base
    if day != state.report_day:
        # a new day: the first report of it comes within a minute (reporter runs each minute)
        return 0.0 if tt - start_of_day(tt) >= MIN else None
    return None


def _can_place_now(state, job, t):
    return choose_machine(state, job, t) is not None


def _can_start_now(state, job, t):
    return start_allowed_reason(state, job, t) is None


# ---- tick ---------------------------------------------------------------

def assign(state, job, machine, t):
    state.next_pid += 1
    job.state = "assigned"
    job.machine = machine
    job.assigned_at = t
    job.attempts += 1
    job.attempt_log.append({"n": job.attempts, "machine": machine, "assigned_at": t,
                            "began_at": None, "ended_at": None, "exit_code": None,
                            "lost": None, "usd": 0.0})
    job.worker_pid = state.next_pid
    state.workers[job.id] = job.worker_pid
    return {"action": "spawn_worker", "job": job.id, "attempt": job.attempts, "machine": machine}


def start_machine(state, job, t):
    l = Lease(state.next_lease, job.size, job.id, t)
    state.next_lease += 1
    state.leases.append(l)
    return {"action": "start_machine", "cores": job.size, "lease": l.seq, "job": job.id}


def delays_ahead(state, job, order, t):
    """Would starting a machine for job move any waiting job before it to a later promised start?"""
    ahead = [a for a in order[:order.index(job)] if a.state == "queued"]
    if not ahead:
        return None
    before = {a.id: promised_start(state, a, t) for a in ahead}
    after = {a.id: promised_start(state, a, t, extra=job.size) for a in ahead}
    for a in ahead:
        if after[a.id] is not None and before[a.id] is not None and after[a.id] > before[a.id]:
            return a.id
        if after[a.id] is None and before[a.id] is not None:
            return a.id
    return None


def tick(state, t):
    """One scheduler step. Returns the actions for the runner and the server."""
    state.now = t
    acts = []
    # an assigned/running job whose worker process is gone is handled by sweep_workers (worker_lost);
    # there is no fixed assigned->began deadline: receive + boot can take minutes on a starting machine
    order = ordered_waiting(state, t)
    reserved_jobs = []
    for j in order:
        if j.state != "queued":
            continue
        # 1) a place on a machine already up (same class); takes no cap slot and no new money
        m = choose_machine(state, j, t)
        if m is not None:
            mid = m[0]
            acts.append(assign(state, j, mid, t))
            j.reason = None
            j.place = None
            continue
        # 2) a new machine, if the stop line, the cap, backoff and the jobs ahead allow it
        why = start_allowed_reason(state, j, t)
        if why is not None:
            j.reason = why
        else:
            ahead = delays_ahead(state, j, order, t)
            if ahead is not None:
                j.reason = f"waits behind J{ahead} (its start would delay it)"
            else:
                acts.append(start_machine(state, j, t))
                j.reason = f"waiting for a {j.size}-core machine to start"
        j.promised = promised_start(state, j, t)
    # queue positions after the decisions (for place in the API)
    waiting = ordered_waiting(state, t)
    for cls in SIZES:
        n = 0
        for j in waiting:
            if j.size == cls:
                n += 1
                j.place = n
    # end machines with no job on them: same tick as the last job ended
    for l in state.leases:
        if l.open and l.id is not None and l.up_at is not None and l.ready_at is not None and not state.open_jobs_on(l.id):
            if down_due(l, t):
                l.down_asked_at = t
                l.down_fail_at = None
                acts.append({"action": "end_machine", "machine": l.id, "lease": l.seq})
    state.actions = acts
    return acts


# ---- events -------------------------------------------------------------

def began(state, job, machine, t, attempt=None):
    assert job.state == "assigned" and job.machine == machine
    a = job.attempt_log[-1]
    job.state = "running"
    job.began_at = t
    a["began_at"] = t


def ended(state, job, exit_code, t, lost=False):
    a = job.attempt_log[-1]
    a["ended_at"] = t
    a["exit_code"] = exit_code
    a["lost"] = lost
    if a["began_at"] is not None and t > a["began_at"]:
        a["usd"] = state.price(job.size) * (t - a["began_at"]) / HOUR
        job.usd += a["usd"]
    if lost:
        return worker_lost(state, job, t, already_closed=True)
    if exit_code == 0:
        job.state = "done"
        if job.began_at is not None:
            state.last_ok_duration[job.command] = t - job.began_at
    elif exit_code == 124:
        job.state = "timeout"
    else:
        job.state = "failed"
    job.ended_at = t
    job.exit_code = exit_code
    job.machine = None
    state.workers.pop(job.id, None)
    return None


def worker_lost(state, job, t, why="", already_closed=False):
    if not already_closed:
        a = job.attempt_log[-1]
        a["ended_at"] = t
        a["lost"] = True
        if a["began_at"] is not None and t > a["began_at"]:
            a["usd"] = state.price(job.size) * (t - a["began_at"]) / HOUR
            job.usd += a["usd"]
    job.machine = None
    job.worker_pid = None
    job.assigned_at = None
    job.began_at = None
    state.workers.pop(job.id, None)
    if job.attempts >= LIMITS["max_attempts"]:
        job.state = "lost"
        job.ended_at = t
        job.exit_code = 75
        return {"action": "job_lost", "job": job.id, "attempts": job.attempts}
    job.state = "queued"
    job.requeued_at = t
    return {"action": "job_requeued", "job": job.id, "attempts": job.attempts, "why": why}


def sweep_workers(state, t):
    """Workers whose process is gone without an ended event: their attempt is lost."""
    acts = []
    for j in list(state.jobs):
        if j.state in ("assigned", "running") and j.worker_pid is not None:
            if state.workers.get(j.id) is None:
                acts.append(worker_lost(state, j, t, why="worker is gone"))
    return acts


def start_result(state, cores, code, t, machine_id=None):
    """pool.sh up ended. 0 or 5 with a machine id: lease gets id and up_at (assignable on the first
    ready sample; 5 also waits for it, ended after 10 min). 3: the pool limit refused it; 4: no
    Spot capacity; any other code (1, 2, 255 ...) or 0/5 without an id: failed start named by its exit."""
    lease = next((l for l in state.leases if l.cores == cores and l.id is None and l.open), None)
    if lease is None:
        return
    if code in (0, 5) and machine_id:
        lease.id = machine_id
        lease.up_at = t            # the machine becomes assignable when the reporter's first ready sample arrives
    else:
        lease.gone = True
        state.backoff_until[cores] = t + LIMITS["start_backoff"]
        if code == 4:
            why = "no Spot capacity"
        elif code == 3:
            why = "the pool limit refused it (exit 3)"
        elif code in (0, 5):
            why = f"exit {code}, no machine id"
        else:
            why = f"exit {code}"
        state.last_fail[cores] = (code, why)


def ready_sample(state, machine, t, cores=None, since=None, **kw):
    l = next((x for x in state.leases if x.id == machine and x.open), None)
    if l is not None and l.ready_at is None:
        l.ready_at = t
    s = Sample(machine, cores or (l.cores if l else 32), since if since is not None else (l.up_at if l else t - 60), **kw)
    state.samples = [x for x in state.samples if x.id != machine] + [s]


def machine_start_lost(state, machine, t):
    """The reporter's sample no longer lists a lease machine: gone (Spot, 3 h life, idle exit)."""
    acts = []
    l = state.lease_of(machine)
    if l is None:
        return acts
    l.gone = True
    for j in state.open_jobs_on(machine):
        acts.append(worker_lost(state, j, t, why="machine went away"))
    state.samples = [x for x in state.samples if x.id != machine]
    return acts


def down_due(l, t):
    """Ask End now: never asked yet, or asked and pool.sh down failed at least start_backoff (60 s) ago."""
    if l.down_asked_at is None:
        return True
    return l.down_fail_at is not None and t - l.down_fail_at >= LIMITS["start_backoff"]


def down_done(state, machine, t):
    l = state.lease_of(machine)
    if l is not None:
        l.down_at = t


def down_failed(state, machine, t):
    """pool.sh down ended nonzero: the lease stays open (the machine is still up); End is asked
    again after start_backoff (60 s). A machine absent from the report is gone (machine_start_lost)."""
    l = state.lease_of(machine)
    if l is not None and l.down_at is None:
        l.down_fail_at = t


def starting_timeout(state, t):
    """A lease whose machine never became ready within 10 minutes: down it (again after a failed down)."""
    acts = []
    for l in state.leases:
        if l.open and l.id is not None and l.ready_at is None and l.up_at is not None:
            if t - l.up_at > LIMITS["starting"]:
                if down_due(l, t):
                    l.down_asked_at = t
                    l.down_fail_at = None
                    acts.append({"action": "end_machine", "machine": l.id, "lease": l.seq, "why": "not ready in 10 min"})
    return acts


# ---- metrics ------------------------------------------------------------

def metrics(state, t):
    member, role = usage(state, t)
    waits = [j.wait_s() for j in state.jobs if j.ended_at is not None and j.ended_at > t - 24 * HOUR and j.wait_s() is not None]
    leases = []
    for l in state.leases:
        if l.id is None or l.up_at is None:
            continue
        end = l.down_at if l.down_at is not None else (t if l.gone else t)
        life = max(0, end - l.up_at)
        intervals = []
        for j in state.jobs:
            for a in j.attempt_log:
                if a["machine"] == l.id and a["began_at"] is not None:
                    ae = a["ended_at"] if a["ended_at"] is not None else t
                    intervals.append((max(a["began_at"], l.up_at), min(ae, end)))
        intervals.sort()
        merged = []
        for s, e in intervals:
            if e <= s:
                continue
            if merged and s <= merged[-1][1]:
                merged[-1] = (merged[-1][0], max(merged[-1][1], e))
            else:
                merged.append((s, e))
        busy = sum(e - s for s, e in merged)
        leases.append({"id": l.id, "cores": l.cores, "life_min": life / MIN, "busy_min": busy / MIN,
                       "idle_min": (life - busy) / MIN,
                       "idle_ratio": (life - busy) / life if life else 0.0})
    return {
        "wait_median": statistics.median(waits) if waits else None,
        "wait_max": max(waits) if waits else None,
        "leases": leases,
        "member_min": member,
        "role_min": role,
    }


def wake_lines(state, t):
    """The POOL lines pm wake carries (server job_lines, kind POOL)."""
    lines = []
    waiting = [j for j in state.jobs if j.state == "queued"]
    if not waiting:
        return lines
    oldest = min(waiting, key=lambda j: j.queued_at)
    if t - oldest.queued_at >= LIMITS["long_wait"]:
        lines.append(("POOL", f"QUEUE {len(waiting)} waiting; J{oldest.id} {oldest.size}c {oldest.member} "
                              f"waited {(t - oldest.queued_at) // MIN}m: {oldest.reason or 'waits'}"))
    sp = state.spent(t)
    if sp is not None and sp >= LIMITS["stop_usd"]:
        lines.append(("POOL", f"STOP today's spend {sp:.2f} USD reached the 40 USD stop line; "
                              f"{len(waiting)} job{'s' if len(waiting) != 1 else ''} wait"))
    return lines


# ---- pool-run.sh client (design 8) --------------------------------------

def script_run_request(base, argv):
    """The request pool-run.sh submits for a run: its options forwarded unchanged to POST /api/jobs.
    --size N (default 16; forwarded as sent, so --size 32 reaches the service's refusal),
    --max-minutes N, --logs PATH."""
    req = dict(base)
    i = 0
    while i + 1 < len(argv):
        opt, val = argv[i], argv[i + 1]
        if opt == "--size":
            req["size"] = int(val)
        elif opt == "--max-minutes":
            req["max_minutes"] = int(val)
        elif opt == "--logs":
            req["logs"] = val
        i += 2
    req.setdefault("size", 16)
    return req


def script_error(code, words):
    """The stderr line pool-run.sh prints for a 422 (and exits 2, nothing run). Every refusal keeps
    the service's words, except the unwritable log whose remedy is the script's own --logs <path>."""
    if code == "logs_unwritable":
        words = words.replace("; give another with logs=<path>.", "; give another with --logs <path>.")
    return f"pool-run: error: {words}"


def script_named_warning(machine, direct=False):
    """pool-run.sh with a named machine and the service up (design 8): the queue chooses the
    machine, the named id is ignored, one stderr line. None for `any` or the direct path
    (POOL_THIS=1 / POOL_FIRST=1)."""
    if direct or machine == "any":
        return []
    return [f"pool-run: the queue chooses the machine; {machine} is ignored"]


def script_wait_line(job, seen=None):
    """One answer of GET /api/jobs/<id>?wait=30 -> (stderr line or None, seen) (design 8 Wait).
    Lines on change: queued/waiting with place and reason; running on machine; lost attempt
    requeued at head. seen keeps the last sample and the machine the job last ran on."""
    seen = dict(seen or {})
    last_machine = seen.get("machine")
    line = None
    if job.state == "queued":
        if seen.get("state") in ("assigned", "running") and last_machine:
            line = (f"pool-run: job {job.id} lost on {last_machine} "
                    f"(attempt {job.attempts} of 3); requeued at head")
        elif seen.get("state") == "queued" and seen.get("place") == job.place and seen.get("reason") == job.reason:
            line = None
        elif seen.get("state") == "queued":
            line = f"pool-run: job {job.id} waiting, place {job.place}: {job.reason}"
        else:
            line = f"pool-run: job {job.id} queued, place {job.place}: {job.reason}"
    elif job.state in ("assigned", "running"):
        if not (seen.get("state") in ("assigned", "running") and seen.get("machine") == job.machine):
            line = f"pool-run: job {job.id} running on {job.machine} ({job.size} cores)"
    seen = {"state": job.state, "place": job.place, "reason": job.reason, "attempts": job.attempts,
            "machine": job.machine if job.state in ("assigned", "running") else last_machine}
    return line, seen


def script_exit_code(job):
    """The wait ends with the job's exit code (design 8 Wait): done 0, failed its code, timeout 124,
    lost 75."""
    return job.exit_code


def script_poll_error(job, failed_polls):
    """10 failed polls of GET /api/jobs/<id>?wait=30 in a row: (3, stderr line), job untouched
    (design 8 Wait). Under 10 failed polls: (None, None)."""
    if failed_polls < 10:
        return None, None
    return 3, (f"pool-run: error: the service does not answer; job {job.id} may still run; "
               f"its log is {job.logs}")


def script_stream(shown, text):
    """pool-run.sh appends the new bytes of the job's log file to stdout (design 8 Wait):
    returns (bytes printed, new offset)."""
    if len(text) <= shown:
        return "", shown
    return text[shown:], len(text)
