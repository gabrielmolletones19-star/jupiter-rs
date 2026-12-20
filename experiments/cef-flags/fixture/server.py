#!/usr/bin/env python3
"""Servidor HTTP local del fixture CEF Flags.

Sirve tres orígenes distintos (por defecto 127.0.0.1:18765, localhost:18766 y
127.0.0.2:18767) con páginas A/B/C que contienen iframes cross-site entre sí,
JS externo, fetch same-origin y cross-origin, y un enlace de descarga.

Uso:
  python3 server.py --ports 18765,18766,18767 --log /tmp/requests.jsonl
"""
import argparse
import json
import os
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlparse

HERE = os.path.dirname(os.path.abspath(__file__))

DEFAULT_PORTS = {"A": 18765, "B": 18766, "C": 18767}
HOSTS = {"A": "127.0.0.1", "B": "localhost", "C": "127.0.0.2"}
PAGE_PATHS = {"A": "/a.html", "B": "/b.html", "C": "/c.html"}
PAGE_SEEDS = {"A": 1, "B": 2, "C": 3}
NEXT_LABEL = {"A": "B", "B": "C", "C": "A"}
FRAMES = {"A": ["B", "C"], "B": ["A", "C"], "C": ["A", "B"]}


class FixtureState:
    def __init__(self, ports, log_path):
        self.ports = ports
        self.log_path = log_path
        self.lock = threading.Lock()
        self.origins = {
            k: f"http://{HOSTS[k]}:{ports[k]}" for k in ("A", "B", "C")
        }

    def log(self, entry):
        with self.lock:
            with open(self.log_path, "a", encoding="utf-8") as fh:
                fh.write(json.dumps(entry, ensure_ascii=False) + "\n")
                fh.flush()

    def frame_seed(self, target, parent):
        return 10 + PAGE_SEEDS[target] * 3 + (ord(parent) - ord("A"))

    def page_html(self, label, listener):
        origin = self.origins[label]
        next_label = NEXT_LABEL[label]
        cross = f"{self.origins[next_label]}/api/ping?client=cross-{label}-to-{next_label}"
        iframes = []
        for target in FRAMES[label]:
            src = (
                f"{self.origins[target]}/frame.html?from={label}&name={target}"
            )
            iframes.append(
                f'<iframe id="frame-{target}" name="frame-{target}" '
                f'title="Frame {target} desde {label}" src="{src}"></iframe>'
            )
        cfg = {
            "kind": "page",
            "name": label,
            "label": f"page-{label}",
            "seed": PAGE_SEEDS[label],
            "expectedFrames": len(FRAMES[label]),
            "fetchUrl": f"/api/ping?client=page-{label}",
            "crossUrl": cross,
        }
        return f"""<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<title>JUPITER_FIXTURE_PAGE_{label}</title>
<link rel="icon" href="data:,">
</head>
<body>
<h1 id="heading">Jupiter fixture page {label}</h1>
<p>Origen: <span id="origin">{origin}</span> (listener {listener})</p>
<div>JS calc: <span id="calc">calculando</span></div>
<div>Fetch: <span id="fetch">pendiente</span></div>
<div>Iframes: <span id="iframes">0/2</span></div>
<p><a id="download" href="/download.txt">descargar fixture</a></p>
{"".join(iframes)}
<script>window.__inlineRan = (window.__inlineRan || 0) + 1;</script>
<script>window.__jupFixture = {json.dumps(cfg)};</script>
<script src="/fixture.js"></script>
</body>
</html>
"""

    def frame_html(self, from_label, target_label, listener):
        seed = self.frame_seed(target_label, from_label)
        cfg = {
            "kind": "frame",
            "name": target_label,
            "from": from_label,
            "label": f"frame-{target_label}-from-{from_label}",
            "seed": seed,
            "fetchUrl": f"/api/ping?client=frame-{target_label}-from-{from_label}",
            "crossUrl": None,
        }
        return f"""<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<title>JUPITER_FIXTURE_FRAME_{from_label}_{target_label}</title>
<link rel="icon" href="data:,">
</head>
<body>
<h1>Frame {target_label} (desde {from_label})</h1>
<p>Origen: <span id="origin">{self.origins[target_label]}</span> (listener {listener})</p>
<div>JS calc: <span id="calc">calculando</span></div>
<div>Fetch: <span id="fetch">pendiente</span></div>
<div>Iframes: <span id="iframes">0/0</span></div>
<script>window.__inlineRan = (window.__inlineRan || 0) + 1;</script>
<script>window.__jupFixture = {json.dumps(cfg)};</script>
<script src="/fixture.js"></script>
</body>
</html>
"""


def make_handler(state, listener):
    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, fmt, *args):
            pass

        def _respond(self, status, body, content_type):
            if isinstance(body, str):
                body = body.encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type", content_type)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Cache-Control", "no-store")
            self.send_header("Access-Control-Allow-Origin", "*")
            self.end_headers()
            if self.command != "HEAD":
                self.wfile.write(body)
            return status

        def do_GET(self):
            parsed = urlparse(self.path)
            path = parsed.path
            qs = parse_qs(parsed.query)
            status = 404
            try:
                if path == "/health":
                    status = self._respond(200, '{"ok":true}', "application/json")
                elif path == "/api/ping":
                    client = qs.get("client", [""])[0]
                    body = json.dumps({
                        "ok": True,
                        "client": client,
                        "listener": listener,
                        "origin": state.origins[listener],
                    })
                    status = self._respond(200, body, "application/json")
                elif path == "/fixture.js":
                    with open(os.path.join(HERE, "fixture.js"), "rb") as fh:
                        status = self._respond(
                            200, fh.read(), "application/javascript; charset=utf-8"
                        )
                elif path in PAGE_PATHS.values():
                    label = next(k for k, v in PAGE_PATHS.items() if v == path)
                    status = self._respond(
                        200, state.page_html(label, listener), "text/html; charset=utf-8"
                    )
                elif path == "/frame.html":
                    from_label = qs.get("from", [""])[0]
                    target = qs.get("name", [""])[0]
                    if from_label in ("A", "B", "C") and target in ("A", "B", "C"):
                        status = self._respond(
                            200,
                            state.frame_html(from_label, target, listener),
                            "text/html; charset=utf-8",
                        )
                elif path == "/download.txt":
                    body = "jupiter cef-flags regression download\n"
                    self.send_response(200)
                    self.send_header("Content-Type", "text/plain; charset=utf-8")
                    self.send_header("Content-Disposition", 'attachment; filename="cef-flags-regression.txt"')
                    self.send_header("Content-Length", str(len(body)))
                    self.send_header("Cache-Control", "no-store")
                    self.end_headers()
                    self.wfile.write(body.encode("utf-8"))
                    status = 200
                elif path == "/favicon.ico":
                    status = self._respond(204, b"", "image/x-icon")
                else:
                    status = self._respond(404, "not found", "text/plain; charset=utf-8")
            except Exception as exc:  # noqa: BLE001
                try:
                    status = self._respond(500, f"error: {exc}", "text/plain")
                except Exception:
                    pass
            state.log({
                "ts": time.time(),
                "listener": listener,
                "method": self.command,
                "path": self.path,
                "status": status,
                "host": self.headers.get("Host", ""),
            })

        def do_HEAD(self):
            self.do_GET()

    return Handler


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--ports", default="18765,18766,18767",
                    help="Puertos para A,B,C separados por comas")
    ap.add_argument("--log", required=True, help="Fichero JSONL de peticiones")
    args = ap.parse_args()
    port_list = [int(x) for x in args.ports.split(",")]
    if len(port_list) != 3:
        raise SystemExit("--ports necesita 3 puertos A,B,C")
    ports = dict(zip(("A", "B", "C"), port_list))
    os.makedirs(os.path.dirname(os.path.abspath(args.log)), exist_ok=True)
    open(args.log, "w", encoding="utf-8").close()
    state = FixtureState(ports, args.log)
    servers = []
    for label in ("A", "B", "C"):
        srv = ThreadingHTTPServer(("0.0.0.0", ports[label]), make_handler(state, label))
        srv.daemon_threads = True
        servers.append((label, srv))
    for label, srv in servers:
        threading.Thread(target=srv.serve_forever, daemon=True).start()
    print(json.dumps({"ready": True, "origins": state.origins}), flush=True)
    try:
        while True:
            time.sleep(1)
    except KeyboardInterrupt:
        pass
    finally:
        for _, srv in servers:
            srv.shutdown()


if __name__ == "__main__":
    main()
