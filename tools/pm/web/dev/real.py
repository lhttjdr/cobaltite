#!/usr/bin/env python3
"""real.py --api 8795 [--rest 8771] [--port 8774] [--told "<words>"]: the built screens before a pm-server.

/api goes to the server at --api with the headers of the page, so what is written there is written by the rules of the service; pages which it
does not have yet are read from --rest. For a server on a copy of the ledger: a line on top says so; none with --told "". It goes when the service serves dist/."""
import argparse, http.client, os
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ap = argparse.ArgumentParser()
ap.add_argument("--port", type=int, default=8774)
ap.add_argument("--api", type=int, required=True)
ap.add_argument("--rest", type=int)
ap.add_argument("--told", default="试用：台账的一份拷贝，规则和正式的一样。这里的改动不写进台账。")
A = ap.parse_args()
DIST = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "dist")
MIME = dict(html="text/html; charset=utf-8", js="text/javascript", css="text/css")
TOLD = f'<div style="padding:5px 24px;background:#8a4a00;color:#fff;font-size:13px">{A.told}</div>'.encode() if A.told else b""


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def send(self, status, body, mime, tag=None):
        self.send_response(status)
        for k, v in (("Content-Type", mime), *([] if status == 304 else [("Content-Length", str(len(body)))]), ("Cache-Control", "no-cache"), ("X-Content-Type-Options", "nosniff")): self.send_header(k, v)
        if tag: self.send_header("ETag", tag)
        self.end_headers()
        try: self.wfile.write(body)
        except ConnectionError: pass  # the page has gone on

    def ask(self, port, body, headers):
        c = http.client.HTTPConnection("127.0.0.1", port, timeout=60)
        try:
            c.request(self.command, self.path, body, headers)
            a = c.getresponse()
            return a.status, a.read(), a.getheader("Content-Type") or "application/json", a.getheader("ETag")
        except OSError: return 502, '{"error":"internal","message":"服务没有回应"}'.encode(), "application/json"
        finally: c.close()

    def api(self):
        body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        got = self.ask(A.api, body, {k: v for k, v in self.headers.items() if k.lower() not in ("connection", "content-length", "accept-encoding")})
        if A.rest and self.command == "GET" and got[0] == 404 and b"There is no GET" in got[1]: got = self.ask(A.rest, None, {})
        self.send(*got)

    def do_GET(self):
        if self.path.startswith("/api/"): return self.api()
        root = os.path.realpath(DIST)
        f = os.path.realpath(root + self.path.split("?")[0])
        if not f.startswith(root + "/") or not os.path.isfile(f): f = root + "/index.html"
        body = open(f, "rb").read()
        if f.endswith(".html"): body = body.replace(b'<div id="root">', TOLD + b'<div id="root">')
        self.send(200, body, MIME.get(f.rsplit(".", 1)[-1], "application/octet-stream"))

    do_POST = do_PATCH = do_PUT = do_DELETE = api

    def log_message(self, *a): pass


class Server(ThreadingHTTPServer):
    allow_reuse_port = True  # as in ledger.py
    daemon_threads = True


if __name__ == "__main__":
    print(f"http://127.0.0.1:{A.port}/", flush=True)
    Server(("127.0.0.1", A.port), Handler).serve_forever()
