#!/usr/bin/env python3
"""Servidor HTTP fixture local de S3 (local pesado/JS + login con POST/cookie).

Rutas:
- GET  /heavy, /heavy.css, /heavy.js, /pixel.png  → página local pesada con JS
- GET  /login                                     → formulario usuario/contraseña
- POST /login                                     → valida credenciales ficticias,
                                                     redirige 303 a /welcome con
                                                     Set-Cookie HttpOnly
- GET  /welcome                                   → exige cookie de sesión
- GET  /api/data                                  → JSON para fetch() del fixture
- POST /api/client-probe                          → sonda JS de la página de bienvenida

Las credenciales (S3_USER / S3_PASS) son ficticias y solo existen en este fixture
local; no se usan datos reales. Se puede usar como módulo (matrix.py) o standalone:

    python3 fixture_server.py --port 8123
"""
import argparse
import base64
import html
import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs

PAGES = Path(__file__).resolve().parent.parent / "pages"
S3_USER = "s3user"
S3_PASS = "s3pass-correcta"
SESSION_TOKEN = "s3-session-token-fixture"
PNG_1X1 = base64.b64decode(
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
)


def new_state():
    return {
        "requests": [],
        "posts": [],
        "client_probes": [],
        "last_user": "",
        "welcome_authorized": None,
        "login_status": None,
    }


def reset_state(state):
    state["requests"].clear()
    state["posts"].clear()
    state["client_probes"].clear()
    state["last_user"] = ""
    state["welcome_authorized"] = None
    state["login_status"] = None


def create_server(host="127.0.0.1", port=0):
    state = new_state()

    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, fmt, *args):
            pass

        def _record(self, method):
            state["requests"].append(
                {
                    "method": method,
                    "path": self.path,
                    "cookie": self.headers.get("Cookie", ""),
                    "user_agent": self.headers.get("User-Agent", ""),
                    "content_type": self.headers.get("Content-Type", ""),
                }
            )

        def _send(self, status, body, content_type):
            if isinstance(body, str):
                body = body.encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type", content_type)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            if body:
                try:
                    self.wfile.write(body)
                except (BrokenPipeError, ConnectionResetError):
                    pass

        def _read_body(self):
            try:
                length = int(self.headers.get("Content-Length", "0") or "0")
            except ValueError:
                length = 0
            return self.rfile.read(length) if length > 0 else b""

        def do_GET(self):
            self._record("GET")
            path = self.path.split("?", 1)[0]
            try:
                if path == "/heavy":
                    self._send(200, (PAGES / "s3-heavy.html").read_bytes(), "text/html; charset=utf-8")
                elif path == "/heavy.css":
                    self._send(200, (PAGES / "s3-heavy.css").read_bytes(), "text/css; charset=utf-8")
                elif path == "/heavy.js":
                    self._send(
                        200,
                        (PAGES / "s3-heavy.js").read_bytes(),
                        "application/javascript; charset=utf-8",
                    )
                elif path == "/pixel.png":
                    self._send(200, PNG_1X1, "image/png")
                elif path == "/login":
                    self._send(200, (PAGES / "s3-login.html").read_bytes(), "text/html; charset=utf-8")
                elif path == "/welcome":
                    cookie = self.headers.get("Cookie", "")
                    authorized = f"s3_session={SESSION_TOKEN}" in cookie
                    state["welcome_authorized"] = authorized
                    if authorized:
                        page = (PAGES / "s3-login-welcome.html").read_text(encoding="utf-8")
                        page = page.replace("__USERNAME__", html.escape(state["last_user"]))
                        self._send(200, page, "text/html; charset=utf-8")
                    else:
                        self._send(
                            403,
                            "<!doctype html><title>S3 No autorizado</title>"
                            "<h1>403 · No autorizado</h1><p>Falta cookie de sesión.</p>",
                            "text/html; charset=utf-8",
                        )
                elif path == "/api/data":
                    payload = json.dumps({"ok": True, "items": [1, 2, 3], "source": "s3-fixture"})
                    self._send(200, payload, "application/json; charset=utf-8")
                elif path == "/favicon.ico":
                    self._send(204, b"", "image/x-icon")
                else:
                    self._send(404, "404 S3 fixture", "text/plain; charset=utf-8")
            except (BrokenPipeError, ConnectionResetError):
                pass

        def do_POST(self):
            self._record("POST")
            path = self.path.split("?", 1)[0]
            body = self._read_body()
            try:
                if path == "/login":
                    text = body.decode("utf-8", "replace")
                    form = {k: v[-1] for k, v in parse_qs(text, keep_blank_values=True).items()}
                    state["posts"].append({"path": path, "body": text, "form": form})
                    ok = form.get("username") == S3_USER and form.get("password") == S3_PASS
                    state["login_status"] = 303 if ok else 401
                    if ok:
                        state["last_user"] = form.get("username", "")
                        self.send_response(303)
                        self.send_header("Location", "/welcome")
                        self.send_header(
                            "Set-Cookie",
                            f"s3_session={SESSION_TOKEN}; Path=/; HttpOnly; SameSite=Lax",
                        )
                        self.send_header("Content-Length", "0")
                        self.send_header("Cache-Control", "no-store")
                        self.end_headers()
                    else:
                        self._send(
                            401,
                            "<!doctype html><title>S3 Login fallido</title>"
                            "<h1>401 · Credenciales incorrectas</h1>",
                            "text/html; charset=utf-8",
                        )
                elif path == "/api/client-probe":
                    text = body.decode("utf-8", "replace")
                    try:
                        parsed = json.loads(text)
                    except json.JSONDecodeError:
                        parsed = {"raw": text}
                    state["client_probes"].append(parsed)
                    self._send(200, '{"ok":true}', "application/json; charset=utf-8")
                else:
                    self._send(404, "404 S3 fixture", "text/plain; charset=utf-8")
            except (BrokenPipeError, ConnectionResetError):
                pass

    server = ThreadingHTTPServer((host, port), Handler)
    server.daemon_threads = True
    server.fixture_state = state
    return server, state


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=8123)
    args = parser.parse_args()
    server, _state = create_server(args.host, args.port)
    print(f"fixture S3 en http://{args.host}:{server.server_address[1]}/heavy y /login", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
