#!/usr/bin/env python3
"""pool_report.py [--once] [--server HOST:PORT]: reports the test machines to the PM service, each minute (DESIGN.md, 6.3).

It measures and sends, and judges nothing. For each machine of `pool.sh list` one short ssh connection: processor (the
difference to the counters of the minute before), load, memory, disk, whether it is ready (its tools and databases are there), programs of a test which are busy
for more than 12 minutes. A machine which does not answer is asked for the banner of its ssh port. It
  - sends all to POST /api/machines/samples; when the service is away it goes on without,
  - writes ~/.cobaltite/pool-load.tsv, which pool-run.sh reads when it goes its own way,
  - runs pool-tidy.sh on a machine whose disk is 80 % full, at most every 10 minutes,
  - keeps a connection open to each machine which the file `reserved` holds: a machine without one ends itself when idle.
It starts and ends no machine. When `pool.sh list` fails it sends nothing: the service tells the silence.
COBALTITE_HOME: another folder than ~/.cobaltite, for the tests."""
import argparse
import json
import os
import re
import socket
import subprocess
import sys
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime
from http.client import HTTPException
from pathlib import Path

HOME = Path(os.environ.get("COBALTITE_HOME", Path.home() / ".cobaltite"))
EC2 = HOME / "ec2"
CORES = {"8xlarge": 32, "4xlarge": 16, "2xlarge": 8}
TIDY_AT, TIDY_EVERY, SPEND_EVERY, STUCK = 80, 600, 300, 720
# One line of words for each thing. The programs under test lie below /out/ or are cobaltite or java; the worktree is the name of
# the run in whose environment they are.
MEASURE = r"""head -1 /proc/stat; echo load $(cat /proc/loadavg); df --output=avail,pcent -BM / | tail -1 | sed 's/^/disk /'
free -m | awk 'NR==2{print "memory", $7}'; [ ! -e /var/lib/tools ] || [ ! -e /run/oracle-ready ] || echo ready
ps -eo pid,etimes,times,args | awk -v most=STUCK '$2 > most && $3 > $2 * 0.8 && $4 ~ /\/out\/|cobaltite|java/ && $4 !~ /sccache|rustc/ {print $1, $4}' | head -5 |
while read -r pid program; do name=$(tr '\0' '\n' < /proc/$pid/environ 2>/dev/null | sed -n 's/^POOL_NAME=//p' | head -1); echo stuck ${name:--} ${program##*/}; done""".replace("STUCK", str(STUCK))


def run(words, seconds, **more):
    return subprocess.run(words, capture_output=True, text=True, timeout=seconds, stdin=subprocess.DEVNULL, **more)


def ssh(machine, address, *words):
    return ["ssh", "-i", str(EC2 / "key.pem"), "-o", "StrictHostKeyChecking=accept-new", "-o", f"UserKnownHostsFile={EC2 / 'pool_hosts'}", "-o", f"HostKeyAlias={machine}",
            "-o", "ConnectTimeout=10", "-o", "BatchMode=yes", "-o", "ServerAliveInterval=30", f"ubuntu@{address}", *words]


def banner(address, port=22):
    try:
        with socket.create_connection((address, port), timeout=10) as connection:
            return bool(connection.recv(64))
    except OSError:
        return False


def listed():
    """(id, cores, state, since, address) of each machine; an error when the pool cannot be asked."""
    done = run([str(EC2 / "pool.sh"), "list"], 40)
    if done.returncode:
        raise RuntimeError(f"pool.sh list: {done.stderr.strip()[-200:]}")
    found = []
    for line in done.stdout.splitlines():
        words = line.split("\t") if "\t" in line else line.split()
        if len(words) >= 4:
            since = int(datetime.fromisoformat(words[3]).timestamp())
            found.append((words[0], CORES.get(words[1].split(".")[-1], 32), words[2], since, words[4] if len(words) > 4 else ""))
    return found


class Reporter:
    def __init__(self, server):
        self.server = server
        self.counters, self.tidied, self.kept = {}, {}, {}
        self.spent, self.spent_at = (None, None), 0

    def sample(self, one):
        machine, cores, state, since, address = one
        found = {"id": machine, "size": cores, "state": state, "since": since, "answers": False}
        if state != "running":
            return found
        try:
            done = run(ssh(machine, address, MEASURE), 20)
            lines = [line.split() for line in done.stdout.splitlines() if line.strip()]
            said = {words[0]: words[1:] for words in lines if words[0] in ("cpu", "load", "disk", "memory", "ready")}
            if done.returncode or not {"cpu", "load", "disk", "memory"} <= said.keys():
                raise OSError(done.stderr)
            times = [int(n) for n in said["cpu"][:8]]
            found.update(answers=True, load=float(said["load"][0]), memory_free_gb=round(int(said["memory"][0]) / 1024, 1), ready="ready" in said,
                         disk_free_gb=round(int(said["disk"][0].rstrip("M")) / 1024, 1), disk_percent=float(said["disk"][1].rstrip("%")),
                         stuck=[" ".join(words[1:]) for words in lines if words[0] == "stuck"])
            found["processor"] = self.processor(machine, sum(times), times[3] + times[4])
        except (OSError, ValueError, IndexError, subprocess.TimeoutExpired):
            found = {k: found[k] for k in ("id", "size", "state", "since")} | {"answers": False, "banner": banner(address)}
        return found

    def processor(self, machine, all_, idle):
        """In percent since the last sample; None for the first one."""
        before = self.counters.get(machine)
        self.counters[machine] = (all_, idle)
        if not before or all_ <= before[0]:
            return None
        return round(100 * (1 - (idle - before[1]) / (all_ - before[0])), 1)

    def spend(self, now):
        """USD and the day of which they are, as `pool.sh spend` names it: just after midnight that is still the day before."""
        if now - self.spent_at >= SPEND_EVERY or time.localtime(now)[:3] != time.localtime(self.spent_at)[:3]:
            self.spent_at = now
            try:
                said = json.loads(run([str(EC2 / "pool.sh"), "spend"], 30).stdout)
                self.spent = float(said["usd"]), str(said["day"])
            except (OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired):
                self.spent = None, None
        return self.spent

    def send(self, report):
        try:
            token = (HOME / "pm/pool.token").read_text().strip()
            request = urllib.request.Request(f"http://{self.server}/api/machines/samples", data=json.dumps(report).encode(), method="POST",
                                             headers={"Authorization": f"Bearer {token}", "Content-Type": "application/json"})
            with urllib.request.urlopen(request, timeout=10):
                return True
        except (OSError, HTTPException) as error:
            print(f"pool_report: the service did not take it: {error}", file=sys.stderr, flush=True)
            return False

    def write_load(self, samples):
        """The form of pool-watch.sh: a time, then id, start, processor, load, disk in %, free memory in GB."""
        lines = [time.strftime("%Y-%m-%d %H:%M:%S")]
        for s in samples:
            if s["state"] == "running":
                since = time.strftime("%Y-%m-%dT%H:%M:%S+00:00", time.gmtime(s["since"]))
                cells = [f"{s['processor'] or 0:.0f}", f"{s['load']}", f"{s['disk_percent']:.0f}", f"{s['memory_free_gb']:.0f}"] if s["answers"] else ["?"] * 4
                lines.append(" ".join([s["id"], since, *cells]))
        new = HOME / f".pool-load.{os.getpid()}"
        new.write_text("\n".join(lines) + "\n")
        os.replace(new, HOME / "pool-load.tsv")

    def tidy(self, samples, now):
        for s in samples:
            if s.get("disk_percent", 0) >= TIDY_AT and now - self.tidied.get(s["id"], 0) >= TIDY_EVERY:
                self.tidied[s["id"]] = now
                (HOME / "logs").mkdir(exist_ok=True)
                with open(HOME / "logs/pool-tidy.log", "a") as log:
                    subprocess.Popen(["timeout", "300", str(HOME / "pool-tidy.sh"), s["id"]], stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)

    def keep_up(self, machines):
        """A connection to each held machine, and none to the others."""
        try:
            lines = [line.split() for line in (EC2 / "reserved").read_text().splitlines() if not line.startswith("#")]
        except OSError:
            lines = []
        held = {words[0] for words in lines if len(words) > 1 and words[1] != "drain"}
        running = {m[0]: m[4] for m in machines if m[2] == "running"}
        for machine in list(self.kept):
            if machine not in held or machine not in running or self.kept[machine].poll() is not None:
                self.kept.pop(machine).terminate()
        for machine in held & running.keys() - self.kept.keys():
            self.kept[machine] = subprocess.Popen(ssh(machine, running[machine], "-N"), stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def once(self):
        now = int(time.time())
        machines = listed()
        with ThreadPoolExecutor(16) as pool:
            samples = list(pool.map(self.sample, machines))
        self.write_load(samples)
        self.keep_up(machines)
        self.tidy(samples, now)
        for gone in self.counters.keys() - {m[0] for m in machines}:
            del self.counters[gone]
        spent, day = self.spend(now)
        report = {"at": now, "spent": spent, "spent_day": day, "machines": samples}
        return report, self.send(report)

    def close(self):
        for connection in self.kept.values():
            connection.terminate()


def main():
    words = argparse.ArgumentParser()
    words.add_argument("--once", action="store_true")
    words.add_argument("--server", default="127.0.0.1:8766")
    words = words.parse_args()
    reporter = Reporter(words.server)
    try:
        while True:
            begun = time.monotonic()
            try:
                report, sent = reporter.once()
                if words.once:
                    print(json.dumps(report))
                    return 0 if sent else 1
            except (OSError, RuntimeError, ValueError, subprocess.TimeoutExpired) as error:
                print(f"pool_report: {error}", file=sys.stderr, flush=True)
                if words.once:
                    return 1
            time.sleep(max(1.0, 60 - (time.monotonic() - begun)))
    finally:
        reporter.close()


if __name__ == "__main__":
    sys.exit(main())
