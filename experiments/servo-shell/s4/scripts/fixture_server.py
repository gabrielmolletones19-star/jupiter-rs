#!/usr/bin/env python3
"""Servidor HTTP local S4 con Range (206) para fixtures de medios y páginas."""
import mimetypes
import os
import re
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urlparse

ROOT = Path(__file__).resolve().parent.parent
PAGES = ROOT / "pages"
FIXTURES = ROOT / "fixtures"

MIME = {
    ".html": "text/html; charset=utf-8",
    ".js": "text/javascript; charset=utf-8",
    ".css": "text/css; charset=utf-8",
    ".webm": "video/webm",
    ".mp4": "video/mp4",
    ".png": "image/png",
    ".json": "application/json",
}


class S4Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    server_version = "S4Fixture/1.0"
    state = None

    def log_message(self, fmt, *args):
        pass

    def _resolve(self):
        parsed = urlparse(self.path)
        path = unquote(parsed.path)
        if path in ("/", "/media"):
            path = "/s4-media.html"
        if path in ("/gpu", "/s4-gpu.html"):
            path = "/s4-gpu.html"
        if path.startswith("/fixtures/"):
            base = FIXTURES
            rel = path[len("/fixtures/"):]
        else:
            base = PAGES
            rel = path.lstrip("/")
        candidate = (base / rel).resolve()
        try:
            candidate.relative_to(base.resolve())
        except ValueError:
            return None
        return candidate if candidate.is_file() else None

    def _record(self, status, sent, range_header):
        st = self.server.state
        with st["lock"]:
            st["requests"].append(
                {
                    "method": self.command,
                    "path": urlparse(self.path).path,
                    "query": urlparse(self.path).query,
                    "range": range_header,
                    "status": status,
                    "bytes": sent,
                    "user_agent": self.headers.get("User-Agent", ""),
                }
            )

    def do_HEAD(self):
        self._serve(head=True)

    def do_GET(self):
        self._serve(head=False)

    def _serve(self, head=False):
        target = self._resolve()
        if target is None:
            body = b"not found\n"
            self.send_response(404)
            self.send_header("Content-Type", "text/plain")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            if not head:
                self.wfile.write(body)
            self._record(404, len(body), None)
            return
        data_len = target.stat().st_size
        ctype = MIME.get(target.suffix.lower()) or mimetypes.guess_type(str(target))[0] or "application/octet-stream"
        range_header = self.headers.get("Range")
        start, end = 0, data_len - 1
        status = 200
        if range_header:
            match = re.match(r"bytes=(\d*)-(\d*)$", range_header.strip())
            if match:
                s, e = match.group(1), match.group(2)
                if s:
                    start = int(s)
                    end = int(e) if e else data_len - 1
                elif e:
                    length = int(e)
                    start = max(0, data_len - length)
                    end = data_len - 1
                if start > end or start >= data_len:
                    self.send_response(416)
                    self.send_header("Content-Range", f"bytes */{data_len}")
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    self._record(416, 0, range_header)
                    return
                end = min(end, data_len - 1)
                status = 206
        length = end - start + 1
        self.send_response(status)
        self.send_header("Content-Type", ctype)
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Content-Length", str(length))
        self.send_header("Cache-Control", "no-store")
        if status == 206:
            self.send_header("Content-Range", f"bytes {start}-{end}/{data_len}")
        self.send_header("Connection", "close")
        self.end_headers()
        sent = 0
        if not head:
            with target.open("rb") as fh:
                fh.seek(start)
                remaining = length
                while remaining > 0:
                    chunk = fh.read(min(65536, remaining))
                    if not chunk:
                        break
                    try:
                        self.wfile.write(chunk)
                    except (BrokenPipeError, ConnectionResetError):
                        break
                    sent += len(chunk)
                    remaining -= len(chunk)
        self._record(status, sent if not head else 0, range_header)


def create_server():
    state = {"requests": [], "lock": threading.Lock()}
    handler = type("BoundS4Handler", (S4Handler,), {"state": state})
    server = ThreadingHTTPServer(("127.0.0.1", 0), handler)
    server.state = state
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    return server, server.server_address[1], state


def reset_state(state):
    with state["lock"]:
        state["requests"].clear()


if __name__ == "__main__":
    srv, port, _ = create_server()
    print(f"http://127.0.0.1:{port}/media")
    try:
        threading.Event().wait()
    except KeyboardInterrupt:
        srv.shutdown()
