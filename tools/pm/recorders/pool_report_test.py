"""python3 pool_report_test.py: the reporter with a pool.sh, an ssh and a pool-tidy.sh which only pretend, and a service which takes what it
sends. No machine is used."""
import json
import os
import socket
import sys
import tempfile
import threading
import time
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pool_report  # noqa: E402

POOL = r"""#!/bin/sh
[ ! -e "$FAKE/broken" ] || { echo "no pool" >&2; exit 1; }
case $1 in list) cat "$FAKE/list" ;; spend) cat "$FAKE/spend" ;; esac
"""
# The machine is the value of HostKeyAlias; what it says lies in a file of its name. -N stays until it is ended.
SSH = r"""#!/usr/bin/env bash
for w; do case $w in HostKeyAlias=*) m=${w#*=} ;; -N) echo "$m" >> "$FAKE/kept"; exec sleep 60 ;; esac; done
[ -e "$FAKE/$m" ] || { echo "no route" >&2; exit 255; }
cat "$FAKE/$m"
"""
TIDY = '#!/bin/sh\necho "$1" >> "$FAKE/tidied"\n'
SAID = "cpu  100 0 100 {idle} 0 0 0 0 0 0\nload 12.50 9 9 3/900 77\ndisk 102400M {disk}%\nmemory 51200\nready\nstuck t1213-x three_ways-0a\n"
START = "2026-12-31T10:00:00+00:00"


class Reports(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name)
        for name in ("ec2", "bin", "pm"):
            (self.top / name).mkdir()
        for path, text in (("ec2/pool.sh", POOL), ("bin/ssh", SSH), ("pool-tidy.sh", TIDY)):
            (self.top / path).write_text(text)
            (self.top / path).chmod(0o755)
        (self.top / "pm/pool.token").write_text("secret\n")
        environment = mock.patch.dict(os.environ, FAKE=str(self.top), PATH=f"{self.top / 'bin'}:{os.environ['PATH']}")
        environment.start()
        self.addCleanup(environment.stop)
        for name, value in (("HOME", self.top), ("EC2", self.top / "ec2")):
            patch = mock.patch.object(pool_report, name, value)
            patch.start()
            self.addCleanup(patch.stop)
        (self.top / "spend").write_text('{"day": "2026-12-31", "usd": 11.25}')
        self.taken = taken = []

        class Service(BaseHTTPRequestHandler):
            def do_POST(self):
                body = self.rfile.read(int(self.headers["Content-Length"]))
                taken.append((self.path, self.headers["Authorization"], json.loads(body)))
                self.send_response(200)
                self.end_headers()

            def log_message(self, *_):
                pass

        self.service = HTTPServer(("127.0.0.1", 0), Service)
        threading.Thread(target=self.service.serve_forever, daemon=True).start()
        self.addCleanup(self.service.server_close)
        self.addCleanup(self.service.shutdown)
        self.reporter = pool_report.Reporter(f"127.0.0.1:{self.service.server_port}")
        self.addCleanup(self.reporter.close)

    def machines(self, *lines):
        (self.top / "list").write_text("".join("\t".join(line) + "\n" for line in lines))

    def says(self, machine, idle=800, disk=40):
        (self.top / machine).write_text(SAID.format(idle=idle, disk=disk))

    def test_all_machines_in_one_report(self):
        self.machines(("i-1", "c7a.8xlarge", "running", START, "127.0.0.1"), ("i-2", "c7a.4xlarge", "running", START, "127.0.0.1"), ("i-3", "c7a.2xlarge", "pending", START, "None"))
        self.says("i-1")
        with mock.patch.object(pool_report, "banner", return_value=False):
            report, sent = self.reporter.once()
            self.assertTrue(sent)
            self.says("i-1", idle=825)  # all the time since then was idle
            again = self.reporter.once()[0]
        path, token, body = self.taken[0]
        self.assertEqual((path, token, body), ("/api/machines/samples", "Bearer secret", report))
        since = 1798711200
        self.assertEqual(report["machines"], [
            {"id": "i-1", "size": 32, "state": "running", "since": since, "answers": True, "load": 12.5, "memory_free_gb": 50.0, "ready": True,
             "disk_free_gb": 100.0, "disk_percent": 40.0, "stuck": ["t1213-x three_ways-0a"], "processor": None},
            {"id": "i-2", "size": 16, "state": "running", "since": since, "answers": False, "banner": False},
            {"id": "i-3", "size": 8, "state": "pending", "since": since, "answers": False},
        ])
        self.assertEqual((report["spent"], report["spent_day"]), (11.25, "2026-12-31"))
        self.assertEqual(again["machines"][0]["processor"], 0.0)
        # As pool-run.sh reads it: the machine, and its load in the fourth place.
        load = (self.top / "pool-load.tsv").read_text().splitlines()
        self.assertEqual(load[1:], [f"i-1 {START} 0 12.5 40 50", f"i-2 {START} ? ? ? ?"])

    def test_the_money_names_its_day(self):
        midnight = int(time.mktime((2027, 1, 1, 0, 0, 0, 0, 0, -1)))
        says = (self.top / "spend").write_text
        self.assertEqual(self.reporter.spend(midnight - 90), (11.25, "2026-12-31"))
        says('{"day": "2026-12-31", "usd": 11.5}')
        self.assertEqual(self.reporter.spend(midnight - 30), (11.25, "2026-12-31"), "asked every 5 minutes")
        self.assertEqual(self.reporter.spend(midnight + 30), (11.5, "2026-12-31"), "asked anew on another day")
        says('{"day": "2027-01-01", "usd": 0.1}')
        self.assertEqual(self.reporter.spend(midnight + 330), (0.1, "2027-01-01"))
        for wrong in ("", "none", '{"usd": 1}', '{"day": "2027-01-01", "usd": null}'):
            says(wrong)
            self.reporter.spent_at = 0
            self.assertEqual(self.reporter.spend(midnight + 900), (None, None), wrong)

    def test_the_processor_is_the_difference(self):
        self.assertIsNone(self.reporter.processor("i", 1000, 900))
        self.assertEqual(self.reporter.processor("i", 1100, 925), 75.0)
        self.assertIsNone(self.reporter.processor("i", 50, 10), "it was started again")

    def test_a_pool_which_cannot_be_asked_sends_nothing(self):
        (self.top / "broken").touch()
        with self.assertRaisesRegex(RuntimeError, "no pool"):
            self.reporter.once()
        self.assertEqual(self.taken, [])

    def test_a_service_which_is_away_holds_up_nothing(self):
        self.machines(("i-1", "c7a.8xlarge", "running", START, "127.0.0.1"))
        self.says("i-1")
        self.reporter.server = "127.0.0.1:9"
        self.assertFalse(self.reporter.once()[1])
        self.assertTrue((self.top / "pool-load.tsv").exists())

    def lines_of(self, name, count):
        until = time.time() + 10
        while time.time() < until:
            lines = (self.top / name).read_text().split() if (self.top / name).exists() else []
            if len(lines) >= count:
                return lines
            time.sleep(0.05)
        return lines

    def test_a_disk_is_tidied_at_80(self):
        self.machines(*((f"i-{n}", "c7a.8xlarge", "running", START, "127.0.0.1") for n in (79, 80)))
        for n in (79, 80):
            self.says(f"i-{n}", disk=n)
        self.reporter.once()
        self.reporter.once()  # not again within 10 minutes
        self.assertEqual(self.lines_of("tidied", 1), ["i-80"])
        time.sleep(0.3)
        self.assertEqual(self.lines_of("tidied", 1), ["i-80"])

    def test_a_held_machine_has_a_connection(self):
        self.machines(*((f"i-{n}", "c7a.8xlarge", "running", START, "127.0.0.1") for n in (1, 2, 3)))
        for n in (1, 2, 3):
            self.says(f"i-{n}")
        (self.top / "ec2/reserved").write_text("i-1 b307\ni-2 drain\ni-9 b307\n")
        self.reporter.once()
        self.reporter.once()
        self.assertEqual(self.lines_of("kept", 1), ["i-1"], "once, and only the one which is held and there")
        connection = self.reporter.kept["i-1"]
        (self.top / "ec2/reserved").write_text("")
        self.reporter.once()
        self.assertEqual(self.reporter.kept, {})
        self.assertIsNotNone(connection.wait(timeout=10))

    def test_the_banner(self):
        with socket.create_server(("127.0.0.1", 0)) as server:
            port = server.getsockname()[1]
            threading.Thread(target=lambda: server.accept()[0].sendall(b"SSH-2.0-x\r\n"), daemon=True).start()
            self.assertTrue(pool_report.banner("127.0.0.1", port))
        self.assertFalse(pool_report.banner("127.0.0.1", port))


if __name__ == "__main__":
    sys.exit(unittest.main())
