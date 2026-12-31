"""python3 tools/dev/pool_run_test.py: the records which pool-run.sh leaves of its runs, and that no run is changed by them.
With a pool.sh and an ssh which only pretend: no machine is used."""
import fcntl
import json
import os
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

SCRIPT = Path(os.environ.get("POOL_RUN", Path(__file__).resolve().parent / "pool-run.sh"))
POOL = """#!/bin/sh
[ -e "$FAKE/away" ] || printf 'i-1 c7a.8xlarge running x 10.0.0.1\\n'
"""
# The last argument is what runs on the machine; only "box run" does something here.
SSH = """#!/usr/bin/env bash
case "${*: -1}" in *" box run "*) echo out; echo err >&2; [ -z "${SLEEP:-}" ] || { touch "$FAKE/runs"; sleep "$SLEEP"; }
  [ -z "${GOES_AWAY:-}" ] || touch "$FAKE/away"; exit "${CODE:-0}" ;; esac
case " $* " in *" -n "*) ;; *) cat > /dev/null ;; esac
"""
COMMAND = 'cargo test -- "a \\ b"\n echo 表'


class Records(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.top = Path(self.folder.name)
        self.spool, self.tree = self.top / "pm" / "spool", self.top / "koopa-rs-t0042-part"
        (self.top / "bin").mkdir()
        (self.top / "keys").mkdir()
        for path, text in ((self.top / "keys/pool.sh", POOL), (self.top / "bin/ssh", SSH)):
            path.write_text(text)
            path.chmod(0o755)
        self.git("init", "-q", "-b", "main", str(self.tree), at=self.top)
        (self.tree / "a.txt").write_text("a\n")
        self.git("add", ".")
        self.git("-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "a")
        self.git("remote", "add", "origin", "https://example.com/x.git")

    def git(self, *words, at=None):
        return subprocess.run(["git", *words], cwd=at or self.tree, check=True, capture_output=True, text=True).stdout.strip()

    def environment(self, **more):
        return {**os.environ, "FAKE": str(self.top), "COBALTITE_POOL": str(self.top / "keys"), "COBALTITE_POOL_LOCKS": str(self.top), "COBALTITE_POOL_LOAD": str(self.top / "load.tsv"),
                "PATH": f"{self.top / 'bin'}:{os.environ['PATH']}", "COBALTITE_PM_SPOOL": str(self.spool), **more}

    def run_it(self, *words, before=(), **more):
        done = subprocess.run([*before, str(SCRIPT), *(words or ("any", str(self.tree), COMMAND))], env=self.environment(**more),
                              capture_output=True, text=True, timeout=60)
        return done.returncode, done.stdout, done.stderr

    def records(self):
        found = {}
        for path in sorted(self.spool.glob("*")):
            self.assertRegex(path.name, r"^\d{16}-\d+-(asked|began|ended)\.json$")  # nothing half written stays
            record = json.loads(path.read_text())
            self.assertEqual(path.name, f"{record['request']}-{record['event']}.json")
            found[record["event"]] = record
        return found

    def two_machines(self):
        path = self.top / "keys/pool.sh"
        path.write_text("#!/bin/sh\nprintf 'i-1 c7a.8xlarge running x 10.0.0.1\\ni-2 c7a.8xlarge running x 10.0.0.2\\n'\n")

    def test_a_named_machine_is_a_wish(self):
        self.two_machines()
        self.assertEqual(self.run_it("i-2", str(self.tree), COMMAND)[0], 0)
        self.assertEqual((self.records()["ended"]["machine"], self.records()["ended"]["wanted"]), ("i-2", "i-2"))
        full = [open(self.top / f"pool-run-place-i-2-{n}.lock", "w") for n in range(1, 9)]
        for place in full:
            self.addCleanup(place.close)
            fcntl.flock(place, fcntl.LOCK_EX)
        for path in self.spool.glob("*"):
            path.unlink()
        self.assertEqual(self.run_it("i-2", str(self.tree), COMMAND)[0], 0)
        self.assertEqual(self.records()["ended"]["machine"], "i-1")

    def test_the_measured_load_counts(self):
        self.two_machines()
        (self.top / "load.tsv").write_text("2026-12-31 19:00:00\ni-1 2026-12-31T10:00:00+00:00 99 225.11 56 20\ni-2 2026-12-31T10:00:00+00:00 40 12.00 56 20\n")
        self.assertEqual(self.run_it("any", str(self.tree), COMMAND)[0], 0)
        self.assertEqual(self.records()["ended"]["machine"], "i-2")

    def test_a_reserved_machine_is_for_its_delivery(self):
        self.two_machines()
        (self.top / "keys/reserved").write_text("i-1 b307\n")
        for wish in ("any", "i-1"):
            self.assertEqual(self.run_it(wish, str(self.tree), COMMAND)[0], 0)
            self.assertEqual(self.records()["ended"]["machine"], "i-2")
            for path in self.spool.glob("*"):
                path.unlink()
        self.tree = self.tree.rename(self.top / "koopa-rs-b307-x")
        self.assertEqual(self.run_it("i-1", str(self.tree), COMMAND)[0], 0)
        self.assertEqual(self.records()["ended"]["machine"], "i-1")

    def test_a_place_is_held_whatever_tmpdir_is(self):
        # As pool-merge.sh holds all places of a machine of the full test.
        held = [open(self.top / f"pool-run-place-i-1-{i}.lock", "a") for i in range(1, 6)]
        for f in held:
            fcntl.flock(f, fcntl.LOCK_EX)
        (self.top / "other").mkdir()
        run = subprocess.Popen([str(SCRIPT), "any", str(self.tree), COMMAND], env=self.environment(TMPDIR=str(self.top / "other")), stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, text=True)
        said = run.stderr.readline()
        for f in held:
            f.close()
        self.assertEqual(run.communicate(timeout=60)[0], "out\n")
        self.assertIn("no place for a run on any machine", said)

    def test_a_run_has_three_records_and_the_last_has_all(self):
        before = time.time()
        code, out, err = self.run_it(CODE="3")
        self.assertEqual((code, out), (3, "out\n"))
        self.assertIn("err\n", err)
        found = self.records()
        self.assertEqual(list(found), ["asked", "began", "ended"])
        ended = found["ended"]
        self.assertTrue(before <= ended["asked"] <= ended["began"] <= ended["ended"] <= time.time())
        for name in ("event", "pid", "request", "asked", "began", "ended"):
            ended.pop(name)
        self.assertEqual(ended, {"kind": "run", "first": False, "task": "T0042", "worktree": str(self.tree), "commit": self.git("rev-parse", "HEAD"),
                                 "branch": "main", "uncommitted": False, "command": COMMAND, "wanted": "any", "machine": "i-1", "others": 0,
                                 "exit_code": 3})
        asked = found["asked"]
        self.assertEqual([asked[name] for name in ("machine", "others", "began", "ended", "exit_code")], [None] * 5)
        self.assertEqual([found["began"][name] for name in ("machine", "ended", "exit_code")], ["i-1", None, None])

    def test_success_is_0_and_uncommitted_files_are_told(self):
        (self.tree / "b.txt").write_text("b\n")
        self.assertEqual(self.run_it(POOL_FIRST="1")[0], 0)
        ended = self.records()["ended"]
        self.assertEqual((ended["exit_code"], ended["uncommitted"], ended["first"]), (0, True, True))

    def test_a_machine_that_goes_away_is_75(self):
        self.assertEqual(self.run_it(CODE="255", GOES_AWAY="1")[0], 75)
        self.assertEqual(self.records()["ended"]["exit_code"], 75)

    def test_a_seed_is_recorded_and_clean_is_not(self):
        self.assertEqual(self.run_it("--clean", "i-1", "koopa-rs-t0042-part")[0], 0)
        self.assertFalse(self.spool.exists())
        copy = self.tree / "pool-run.sh"  # --seed takes the tree in which the script is
        copy.write_bytes(SCRIPT.read_bytes())
        copy.chmod(0o755)
        done = subprocess.run([str(copy), "--seed", "i-1"], env=self.environment(), capture_output=True, text=True, timeout=60)
        self.assertEqual(done.returncode, 0, done.stderr)
        ended = self.records()["ended"]
        self.assertEqual([ended[name] for name in ("kind", "command", "task", "machine", "exit_code")], ["seed", None, None, "i-1", 0])
        self.assertEqual([ended[name] for name in ("commit", "branch", "uncommitted")], [self.git("rev-parse", "main"), None, False])

    def test_no_record_can_be_written(self):
        usual = self.run_it(CODE="4")
        self.assertEqual(usual[0], 4)
        self.assertEqual(len(self.records()), 3)
        with self.subTest("the folder cannot be made"):
            self.assertEqual(self.run_it(CODE="4", COBALTITE_PM_SPOOL=str(self.tree / "a.txt" / "spool")), usual)
        with self.subTest("no jq"):
            (self.top / "bin/jq").write_text("#!/bin/sh\necho broken; echo broken >&2; exit 5\n")
            (self.top / "bin/jq").chmod(0o755)
            for path in self.spool.glob("*"):
                path.unlink()
            self.assertEqual(self.run_it(CODE="4"), usual)
            self.assertEqual(self.records(), {})
            (self.top / "bin/jq").unlink()
        with self.subTest("the disk is full"):
            full = self.top / "full"
            full.mkdir()
            inside = 'mount -t tmpfs -o size=16k x "$0" || exit 99; cat /dev/zero > "$0/fill" 2>/dev/null; "$@"; code=$?; ls -A "$0" >&2; exit $code'
            code, out, err = self.run_it(before=("unshare", "-rm", "bash", "-c", inside, str(full)), CODE="4", COBALTITE_PM_SPOOL=str(full))
            if code in (1, 99) and "out" not in out:
                self.skipTest("no file system of its own can be mounted here: " + err)
            self.assertEqual((code, out, err), (usual[0], usual[1], usual[2] + "fill\n"))

    def killed(self, by):
        # The run is stopped as a whole, as a terminal and the harness of the agents do it.
        run = subprocess.Popen([str(SCRIPT), "any", str(self.tree), COMMAND], env=self.environment(SLEEP="20"), start_new_session=True,
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        until = time.time() + 30
        while not (self.top / "runs").exists() and time.time() < until:
            time.sleep(0.05)
        os.killpg(run.pid, by)
        run.wait(timeout=30)
        return self.records()

    def test_killed_leaves_no_end(self):
        self.assertEqual(list(self.killed(signal.SIGKILL)), ["asked", "began"])

    def test_a_stopped_run_is_never_a_success(self):
        found = self.killed(signal.SIGTERM)
        self.assertEqual(found["began"]["machine"], "i-1")
        self.assertNotEqual(found.get("ended", {}).get("exit_code"), 0)


if __name__ == "__main__":
    sys.exit(unittest.main())
