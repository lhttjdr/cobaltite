"""python3 tools/dev/pool_run_test.py: the records which pool-run.sh leaves of its runs, and that no run is changed by them.
With a pool.sh and an ssh which only pretend: no machine is used."""
import fcntl
import json
import os
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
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
                "PATH": f"{self.top / 'bin'}:{os.environ['PATH']}", "COBALTITE_PM_SPOOL": str(self.spool),
                "COBALTITE_PM_TOKEN": str(self.top / "token"), "COBALTITE_PM_SERVER": "127.0.0.1:9", **more}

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
                                 "branch": "main", "uncommitted": False, "command": COMMAND, "wanted": "any", "machine": "i-1", "given_by": "script", "others": 0,
                                 "exit_code": 3})
        asked = found["asked"]
        self.assertEqual([asked[name] for name in ("machine", "given_by", "others", "began", "ended", "exit_code")], [None] * 6)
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


class Asking(Records):
    """The machine is the one which the PM service names, as long as it says one of its three answers."""

    # The tests of the records run once, above.
    for name in [n for n in dir(Records) if n.startswith("test_")]:
        locals()[name] = None

    def service(self, *answers):
        """Gives these answers, one after the other, and the last one for ever; a number is a status, a float a time to say nothing."""
        self.asked = asked = []

        class Service(BaseHTTPRequestHandler):
            def answer(self):
                body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
                now = answers[min(len(asked), len(answers) - 1)]
                asked.append((self.command, self.path, json.loads(body or "null"), self.headers["Authorization"]))
                if isinstance(now, float):
                    time.sleep(now)
                    now = {"machine": "i-2", "reason": "too late"}
                try:
                    self.send_response(now if isinstance(now, int) else 200)
                    self.end_headers()
                    self.wfile.write(now if isinstance(now, bytes) else json.dumps(now).encode())
                except OSError:
                    pass

            do_GET = do_POST = answer

            def log_message(self, *_):
                pass

        server = ThreadingHTTPServer(("127.0.0.1", 0), Service)
        server.daemon_threads, server.block_on_close = True, False
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        (self.top / "token").write_text("secret\n")
        self.two_machines()
        return {"COBALTITE_PM_SERVER": f"127.0.0.1:{server.server_port}"}

    def took(self, words=("any",), **more):
        code, out, err = self.run_it(*words, str(self.tree), COMMAND, CODE="4", **more)
        self.assertEqual((code, out), (4, "out\n"), err)
        ended = self.records()["ended"]
        for path in self.spool.glob("*"):
            path.unlink()
        return ended["machine"], ended["given_by"], err

    def full(self, *machines):
        for machine in machines:
            for n in range(1, 6):
                place = open(self.top / f"pool-run-place-{machine}-{n}.lock", "a")
                self.addCleanup(place.close)
                fcntl.flock(place, fcntl.LOCK_EX)

    def test_the_machine_which_it_names(self):
        more = self.service({"machine": "i-2", "reason": "emptiest of 2"})
        machine, by, err = self.took(("i-1",), **more)
        self.assertEqual((machine, by), ("i-2", "service"))
        self.assertIn("pool-run: took i-2: emptiest of 2\n", err)
        method, path, body, token = self.asked[0]
        self.assertRegex(body.pop("request"), r"^\d{16}-\d+$")
        self.assertEqual((method, path, token, body), ("POST", "/api/tests", "Bearer secret", {"worktree": str(self.tree), "command": COMMAND, "wish": "i-1"}))
        self.assertEqual(len(self.asked), 1)

    def test_it_waits_and_says_why(self):
        wait = {"place": 2, "reason": "2 machines full; before it: b307"}
        more = self.service(wait, wait, {"place": 1, "reason": "2 machines full"}, {"machine": "i-2", "reason": "free"})
        machine, by, err = self.took(**more)
        self.assertEqual((machine, by), ("i-2", "service"))
        self.assertEqual([line for line in err.splitlines() if "waiting" in line],
                         ["pool-run: waiting, place 2: 2 machines full; before it: b307", "pool-run: waiting, place 1: 2 machines full"])
        self.assertRegex(self.asked[1][1], r"^/api/tests/\d{16}-\d+/turn\?wait=30$")

    def test_a_machine_without_a_free_place(self):
        more = self.service({"machine": "i-2", "reason": "x"}, {"machine": "i-1", "reason": "y"})
        self.full("i-2")
        self.assertEqual(self.took(**more)[:2], ("i-1", "service"))
        self.assertRegex(self.asked[1][1], r"/turn\?full=i-2$")
        # Twice: its own way. A machine which is not there any more counts the same.
        for second in ("i-2", "i-gone"):
            more = self.service({"machine": "i-2", "reason": "x"}, {"machine": second, "reason": "y"})
            self.assertEqual(self.took(**more)[:2], ("i-1", "script"))
            self.assertEqual(len(self.asked), 2)

    def test_its_own_way_without_a_useful_answer(self):
        for answer in ({"not_known": "the last report is 4 minutes old"}, 404, 500, b"nonsense", b"", [], {}, {"machine": None}, {"machine": 7}, "x"):
            with self.subTest(answer=answer):
                self.assertEqual(self.took(**self.service(answer))[:2], ("i-1", "script"))
        self.assertIn("the service does not know the machines (the last report", self.took(**self.service({"not_known": "the last report"}))[2])
        with self.subTest("away"):
            self.assertEqual(self.took()[:2], ("i-1", "script"))
        with self.subTest("away while it waits"):
            self.assertEqual(self.took(**self.service({"place": 1, "reason": "x"}, 500))[:2], ("i-1", "script"))
        with self.subTest("no token"):
            more = self.service({"machine": "i-2", "reason": "x"})
            (self.top / "token").unlink()
            self.assertEqual((self.took(**more)[:2], self.asked), (("i-1", "script"), []))

    def test_a_service_which_hangs_costs_two_seconds(self):
        usual = time.monotonic()
        self.took()
        usual = time.monotonic() - usual
        more = self.service(30.0)
        begun = time.monotonic()
        self.assertEqual(self.took(**more)[:2], ("i-1", "script"))
        self.assertLess(time.monotonic() - begun, usual + 4)

    def test_the_machines_are_looked_at_again_after_waiting_for_the_service(self):
        # i-1 is there until the service was asked; then i-3, or none.
        changes = """#!/bin/sh
if [ -e "$FAKE/asked" ]; then cat "$FAKE/later"; else printf 'i-1 c7a.8xlarge running x 10.0.0.1\\n'; fi
"""
        for last in ({"not_known": "no machine answered in the last report"}, 500):
            for later, code in (("i-3 c7a.8xlarge running x 10.0.0.3\n", 4), ("", 75)):
                with self.subTest(last=last, later=later):
                    self.setUp()
                    more = self.service({"place": 1, "reason": "1 machine full"}, last)
                    (self.top / "keys/pool.sh").write_text(changes)
                    (self.top / "later").write_text(later)
                    asked, sign = self.asked, self.top / "asked"

                    def ends():
                        while not asked:
                            time.sleep(0.01)
                        sign.touch()

                    threading.Thread(target=ends, daemon=True).start()
                    done, _, err = self.run_it("any", str(self.tree), COMMAND, CODE="4", **more)
                    self.assertEqual(done, code, err)
                    ended = self.records()["ended"]
                    self.assertEqual((ended["machine"], ended["given_by"]), ("i-3", "script") if later else (None, None))

    def test_who_insists_or_does_not_wait_asks_nothing(self):
        for name in ("POOL_THIS", "POOL_FIRST"):
            more = self.service({"machine": "i-2", "reason": "x"})
            self.assertEqual(self.took(("i-1",), **more, **{name: "1"})[:2], ("i-1", "script"))
            self.assertEqual(self.asked, [])

    def test_it_asks_only_with_the_lock_of_its_worktree(self):
        more = self.service({"machine": "i-2", "reason": "x"})
        with open(self.top / "pool-run-t0042-part.lock", "w") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            run = subprocess.Popen([str(SCRIPT), "any", str(self.tree), COMMAND], env=self.environment(**more), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            self.assertIn("another run of t0042-part is under way", run.stderr.readline())
            time.sleep(0.5)
            self.assertEqual(self.asked, [])
        self.assertEqual(run.communicate(timeout=60)[0], "out\n")
        self.assertEqual(len(self.asked), 1)


if __name__ == "__main__":
    sys.exit(unittest.main())
