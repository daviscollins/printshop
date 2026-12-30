"""Made-up versions of the Bambu account and of GitHub's list of releases."""

import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from . import Notes

NOTED = ("Authorization", "Accept", "Content-Type", "User-Agent", "If-None-Match")


class Website:
    """
    `replies` is {"GET /path": reply}, without what's after the "?" unless that's in there too. A reply is JSON, or
    {"status": …, "headers": {…}, "body": …}. What isn't listed is a 404.
    """

    def __init__(self, replies=None):
        self.replies, self.notes = dict(replies or {}), Notes()
        site = self

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def answer(self):
                body = self.rfile.read(int(self.headers.get("Content-Length") or 0)).decode()
                asked = f"{self.command} {self.path}"
                about = {name: self.headers[name] for name in NOTED if self.headers[name]}
                site.notes.add({"asked": asked, "headers": about} | ({"body": json.loads(body)} if body else {}))
                self.reply(site.replies.get(asked, site.replies.get(asked.partition("?")[0], {"status": 404, "body": {}})))

            do_GET = do_POST = answer

            def reply(self, reply):
                if not (isinstance(reply, dict) and "status" in reply):
                    reply = {"status": 200, "body": reply}
                etag = reply.get("headers", {}).get("ETag")
                if etag and self.headers.get("If-None-Match") == etag:
                    reply = {"status": 304}
                body = reply.get("body", "")
                body = (body if isinstance(body, str) else json.dumps(body)).encode()
                self.send_response(reply["status"])
                for name, value in reply.get("headers", {}).items():
                    self.send_header(name, value)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.server.daemon_threads = True
        self.address = f"http://127.0.0.1:{self.server.server_port}"
        threading.Thread(target=self.server.serve_forever, kwargs={"poll_interval": 0.02}, daemon=True).start()

    def close(self):
        self.server.shutdown()
        self.server.server_close()
