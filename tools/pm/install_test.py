"""python3 install_test.py: install.sh and uninstall.sh in a home folder of their own, with a systemctl and a mise which only pretend."""
import os
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
# Whether a unit runs stands in a file of its name.
SYSTEMCTL = r"""#!/bin/sh
[ ! -e "$FAKE/no-bus" ] || { echo "Failed to connect to user scope bus via local transport" >&2; exit 1; }
shift
echo "$*" >> "$FAKE/asked"
case $1 in
  start|restart) echo on > "$FAKE/run.$2"
    if [ "$2" = pm-server ] && grep -q new "$HOME/.cobaltite/pm/bin/pm-server"; then mv "$HOME/.cobaltite/pm/pm.db" "$HOME/.cobaltite/pm/pm-steps.db"; echo new > "$HOME/.cobaltite/pm/pm.db"; fi ;;
  stop) echo off > "$FAKE/run.$2" ;;
  enable) shift 2; for u; do echo on > "$FAKE/run.$u"; done ;;
  disable) [ -e "$FAKE/stays" ] || echo off > "$FAKE/run.$3" ;;
  show) if grep -qs on "$FAKE/run.$5"; then echo active; else echo inactive; fi ;;
esac
"""
MISE = r"""#!/bin/sh
mkdir -p "$CARGO_TARGET_DIR/release"
for p in pm pm-server; do printf '#!/bin/sh\necho %s 1\n%s' $p "$(cat "$FAKE/more" 2>/dev/null)" > "$CARGO_TARGET_DIR/release/$p"; chmod +x "$CARGO_TARGET_DIR/release/$p"; done
"""
MEASURES = 'echo "$$ measures $1" >> "$(dirname "$0")/ran"; sleep 60\n'
TELLS = '# It only tells\necho "$$ tells" >> "$(dirname "$0")/ran"; sleep 60\n'


class Ways(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name)
        self.pool = self.top / ".cobaltite"
        (self.top / "bin").mkdir()
        (self.pool / "pm").mkdir(parents=True)
        for name, text in (("systemctl", SYSTEMCTL), ("mise", MISE)):
            (self.top / "bin" / name).write_text(text)
            (self.top / "bin" / name).chmod(0o755)
        self.watch, self.before = self.pool / "pool-watch.sh", self.pool / "pool-watch.sh.before-pm"
        self.watch.write_text(MEASURES)
        self.env = {**os.environ, "HOME": str(self.top), "FAKE": str(self.top), "PATH": f"{self.top / 'bin'}:{os.environ['PATH']}"}
        for name in ("XDG_CONFIG_HOME", "CARGO_TARGET_DIR"):
            self.env.pop(name, None)
        self.addCleanup(self.end_all)

    def ran(self, count=0):
        """What each pool-watch.sh wrote when it began: its process and which one it is."""
        until = time.time() + 10
        while True:
            path = self.pool / "ran"
            lines = [line.split(maxsplit=1) for line in path.read_text().splitlines()] if path.exists() else []
            if len(lines) >= count or time.time() > until:
                return [(int(pid), words) for pid, words in lines]
            time.sleep(0.05)

    def end_all(self):
        for pid, _ in self.ran():
            try:
                os.killpg(os.getpgid(pid), signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass

    def alive(self, pid):
        try:
            return Path(f"/proc/{pid}/stat").read_text().split(") ")[1][0] != "Z"
        except OSError:
            return False

    def script(self, name, *words):
        done = subprocess.run([HERE / name, *words], env=self.env, capture_output=True, text=True, timeout=60)
        return done.returncode, done.stdout + done.stderr

    def running(self):
        return sorted(p.name.removeprefix("run.") for p in self.top.glob("run.*") if p.read_text() == "on\n")

    def in_use(self):
        """Installed and begun as DESIGN.md says; gives the process of the pool-watch.sh which only tells."""
        code, said = self.script("install.sh")
        self.assertEqual(code, 0, said)
        self.assertEqual(self.running(), [], "it starts nothing")
        self.watch.write_text(TELLS)
        subprocess.Popen(["bash", str(self.watch), "45"], start_new_session=True)
        subprocess.run([self.top / "bin/systemctl", "--user", "enable", "--now", "pm-server", "pm-pool-report", "pm-compare.timer"], env=self.env, check=True)
        self.assertEqual(self.running(), ["pm-compare.timer", "pm-pool-report", "pm-server"])
        return self.ran(1)[0][0]

    def test_there_and_back(self):
        tells = self.in_use()
        self.assertEqual(subprocess.run([self.pool / "pm/bin/pm"], capture_output=True, text=True).stdout, "pm 1\n")
        units = self.top / ".config/systemd/user"
        self.assertEqual(sorted(p.name for p in units.iterdir()), ["pm-compare.service", "pm-compare.timer", "pm-pool-report.service", "pm-server.service"])
        self.assertEqual(self.before.read_text(), MEASURES)
        # Installed again, the one for the way back is still the one which measures.
        self.assertEqual(self.script("install.sh")[0], 0)
        self.assertEqual(self.before.read_text(), MEASURES)
        kept = self.pool / "pm/machines.db"
        kept.write_text("x")
        code, said = self.script("uninstall.sh")
        self.assertEqual(code, 0, said)
        self.assertEqual((self.running(), self.watch.read_text()), ([], MEASURES))
        measures, words = self.ran(2)[1]
        self.assertEqual((words, self.alive(measures), self.alive(tells), kept.exists()), ("measures 45", True, False, True))

    def goes_over(self, more):
        """A new version where the old one runs; gives what was asked of systemd in between."""
        self.in_use()
        self.database = self.pool / "pm/pm.db"
        self.database.write_text("old")
        (self.top / "more").write_text(more)
        (self.top / "asked").unlink()
        self.env["PM_INSTALL_WAIT"] = "1"
        code, said = self.script("install.sh")
        asked = [line for line in (self.top / "asked").read_text().splitlines() if not line.startswith("show")]
        return code, said, asked

    def test_a_new_version_the_server_first(self):
        code, said, asked = self.goes_over("# new\n")
        self.assertEqual(code, 0, said)
        self.assertEqual(asked, ["daemon-reload", "stop pm-server", "start pm-server", "restart pm-pool-report"])
        self.assertEqual((self.database.read_text(), (self.pool / "pm/pm-steps.db").read_text()), ("new\n", "old"))
        self.assertIn("pm hello pm", said)
        self.assertEqual((self.pool / "pm/before-install/databases/pm.db").read_text(), "old")
        self.assertTrue((self.pool / "pm/usage").is_dir(), "usage.py ran")

    def test_a_new_version_which_does_not_answer_is_taken_back(self):
        code, said, asked = self.goes_over("# new\nexit 3\n")
        self.assertEqual(code, 1, said)
        self.assertEqual(asked, ["daemon-reload", "stop pm-server", "start pm-server", "stop pm-server", "daemon-reload", "start pm-server"], "the reporter is not touched")
        self.assertEqual(self.database.read_text(), "old")
        self.assertFalse((self.pool / "pm/pm-steps.db").exists())
        self.assertEqual((self.pool / "pm/failed-install/pm-steps.db").read_text(), "old")
        for program in ("pm", "pm-server"):
            self.assertNotIn("new", (self.pool / "pm/bin" / program).read_text())
        self.assertIn("the one of before answers again", said)
        self.assertEqual(self.running(), ["pm-compare.timer", "pm-pool-report", "pm-server"])

    def test_only_the_service(self):
        tells = self.in_use()
        code, said = self.script("uninstall.sh", "--service")
        self.assertEqual(code, 0, said)
        self.assertEqual((self.running(), self.watch.read_text(), self.alive(tells)), (["pm-pool-report"], TELLS, True))

    def nothing_is_done(self, words, *more):
        before = (self.running(), self.watch.read_text(), self.ran())
        code, said = self.script("uninstall.sh", *more)
        self.assertEqual(code, 1, said)
        self.assertIn(words, said)
        self.assertNotIn("Traceback", said)
        self.assertEqual((self.running(), self.watch.read_text(), self.ran()), before)

    def test_not_after_the_switch(self):
        self.in_use()
        database = sqlite3.connect(self.pool / "pm/pm.db")
        self.addCleanup(database.close)
        database.execute("CREATE TABLE setting (name TEXT, version INTEGER, text TEXT)")
        database.executemany("INSERT INTO setting VALUES ('mode', ?, ?)", [(1, "mirror"), (2, "service")])
        database.commit()
        self.nothing_is_done("switch back first")
        self.nothing_is_done("switch back first", "--service")
        database.execute("INSERT INTO setting VALUES ('mode', 3, 'mirror')")
        database.commit()
        self.assertEqual(self.script("uninstall.sh")[0], 0)

    def test_a_systemd_which_does_not_answer_says_nothing_of_the_units(self):
        self.in_use()
        (self.top / "no-bus").touch()
        for more in ((), ("--service",)):
            self.nothing_is_done("does not answer (systemctl --user; is XDG_RUNTIME_DIR set?). Nothing was done.", *more)

    def test_a_broken_database_is_a_reason_to_go_back(self):
        for broken in (b"this is no database at all" * 50, b""):
            with self.subTest(broken[:4]):
                self.end_all()
                self.setUp()
                self.in_use()
                (self.pool / "pm/pm.db").write_bytes(broken)  # an empty file is a database without the table
                self.nothing_is_done("cannot be read")
                code, said = self.script("uninstall.sh", "--service")
                self.assertEqual((code, self.running()), (0, ["pm-pool-report"]), said)
                self.assertIn("it is not known whether the files of the ledger rule", said)
                code, said = self.script("uninstall.sh")
                self.assertEqual((code, self.running(), self.watch.read_text()), (0, [], MEASURES), said)
                self.assertEqual(self.ran(2)[1][1], "measures 45")

    def test_not_without_the_one_which_measures(self):
        self.in_use()
        self.before.unlink()
        self.nothing_is_done("nobody would measure")

    def test_a_unit_which_does_not_end_is_told(self):
        self.in_use()
        (self.top / "stays").touch()
        code, said = self.script("uninstall.sh")
        self.assertEqual(code, 1)
        self.assertIn("pm-server still runs", said)


if __name__ == "__main__":
    sys.exit(unittest.main())
