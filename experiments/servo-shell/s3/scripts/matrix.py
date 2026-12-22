#!/usr/bin/env python3
"""Matriz S3 de compatibilidad de webs reales en Servo 0.9.0 (shell S2).

Ejecuta ~15 escenarios en un Xvfb aislado (display libre desde :85), con
HOME/XDG temporales bajo /tmp/opencode/s3-home y marcador de entorno
JUPITER_S3_TEST=1 en todos los procesos del test. NO usa DISPLAY=:0.0 ni
controla ventanas/procesos ajenos. La limpieza solo usa grupos propios
(start_new_session) y, como red de seguridad, procesos con el marcador S3 en
/proc/<pid>/environ.

Para cada escenario:
- lanza servo-s2-shell con --exit-after-seconds, --no-sleep, --post-load-js
  (sonda JSON), --multiprocess en local-heavy-mp;
- registra URL, título, estados LoadStatus y tiempos hasta Complete/Stopped;
- guarda la salida JSON de la sonda (readyState, href, title, bodyTextLen,
  scripts/images/iframes, videos con readyState/error, ...);
- tras cargar mide procesos/hilos/PSS/privada/CPU con measure.py (adaptado de
  S2) y toma captura de pantalla en Xvfb con PIL ImageGrab;
- en local-login rellena usuario/contraseña con xdotool real, pulsa Entrar y
  comprueba POST, cookie/redirección y sonda post-login;
- en YouTube espera una sonda diferida (setTimeout 7 s) para ver el estado
  real de <video> (readyState/error) sin inventar reproducción.

Uso:
    python3 s3/scripts/matrix.py                 # todos los escenarios
    python3 s3/scripts/matrix.py --only wikipedia,github
    python3 s3/scripts/matrix.py --list
"""
import argparse
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPT_DIR = Path(__file__).resolve().parent
REPO = ROOT.parent
sys.path.insert(0, str(SCRIPT_DIR))
from fixture_server import S3_PASS, S3_USER, create_server, reset_state  # noqa: E402

BIN = Path(
    os.environ.get(
        "S3_BIN", str(REPO / "s2" / "target" / "release" / "servo-s2-shell")
    )
).resolve()
MEASURE = SCRIPT_DIR / "measure.py"
OUT_DEFAULT = ROOT / "results"
SHOTS_DEFAULT = ROOT / "screenshots"
HOME_BASE = Path("/tmp/opencode/s3-home")
TEST_MARKER = b"JUPITER_S3_TEST=1"
WINDOW_TITLE = "Jupiter Servo S2"
VIEW_W = 1024
VIEW_H = 768
CLK_TCK = os.sysconf("SC_CLK_TCK")


# ---------------------------------------------------------------------------
# Sonda JS (--post-load-js)
# ---------------------------------------------------------------------------
def build_probe_js(delayed_ms=0):
    """Devuelve JSON.stringify(...) con el estado de la página.

    Si delayed_ms > 0, programa además un setTimeout que guarda la misma
    sonda en document.title y en un <script id="s3-delayed-probe"> para leerla
    después con F9 (útil para <video> tras unos segundos de carga).
    """
    body = (
        "(function(){"
        "function __s3p(){"
        "try{"
        "var vs=[],vv=document.querySelectorAll(\"video\");"
        "for(var i=0;i<vv.length;i++){"
        "var v=vv[i],e=v.error;"
        "vs.push({"
        "readyState:v.readyState,networkState:v.networkState,"
        "error:e?e.code:null,"
        "errorMessage:e&&e.message?String(e.message):\"\","
        "src:String(v.currentSrc||v.src||\"\").slice(0,200),"
        "paused:!!v.paused,"
        "videoWidth:v.videoWidth||0,videoHeight:v.videoHeight||0,"
        "duration:(typeof v.duration===\"number\"&&isFinite(v.duration))?Math.round(v.duration*1000)/1000:null,"
        "muted:!!v.muted,autoplay:!!v.autoplay,controls:!!v.controls"
        "});"
        "}"
        "var res=0;try{res=performance.getEntriesByType(\"resource\").length;}catch(e){}"
        "return JSON.stringify({"
        "readyState:document.readyState,"
        "href:String(location.href),"
        "title:document.title,"
        "bodyTextLen:document.body?(document.body.innerText||\"\").length:0,"
        "bodyHtmlLen:document.body?(document.body.innerHTML||\"\").length:0,"
        "scripts:document.scripts?document.scripts.length:0,"
        "images:document.images?document.images.length:0,"
        "iframes:document.querySelectorAll(\"iframe\").length,"
        "links:document.querySelectorAll(\"a[href]\").length,"
        "stylesheets:document.styleSheets?document.styleSheets.length:0,"
        "videoCount:vs.length,videos:vs,"
        "resourceCount:res,"
        "canvases:document.querySelectorAll(\"canvas\").length,"
        "cookieLen:(document.cookie||\"\").length,"
        "bodySample:document.body?(document.body.innerText||\"\").replace(/\\s+/g,\" \").trim().slice(0,240):\"\""
        "});"
        "}catch(e){return JSON.stringify({error:String(e)});}"
        "}"
    )
    delay = ""
    if delayed_ms:
        delay = (
            "try{setTimeout(function(){try{var d=__s3p();"
            "document.title=\"S3_DELAYED \"+d;"
            "if(document.body){"
            "var el=document.getElementById(\"s3-delayed-probe\");"
            "if(!el){el=document.createElement(\"script\");"
            "el.type=\"application/json\";el.id=\"s3-delayed-probe\";"
            "document.body.insertBefore(el,document.body.firstChild);}"
            "el.textContent=\"S3_DELAYED_JSON:\"+d;"
            "}}catch(e){}}," + str(int(delayed_ms)) + ");}catch(e){}"
        )
    return body + delay + "return __s3p();})()"


# ---------------------------------------------------------------------------
# Utilidades de proceso / Xvfb / xdotool / recolección de salida
# ---------------------------------------------------------------------------
class LineCollector:
    def __init__(self, stream):
        self.lines = []
        self.lock = threading.Lock()
        self.thread = threading.Thread(target=self._reader, args=(stream,), daemon=True)
        self.thread.start()

    def _reader(self, stream):
        for raw in iter(stream.readline, ""):
            line = raw.rstrip("\r\n")
            with self.lock:
                self.lines.append((time.monotonic(), line))

    def snapshot(self):
        with self.lock:
            return list(self.lines)

    def index(self):
        with self.lock:
            return len(self.lines)

    def text(self):
        return "\n".join(line for _, line in self.snapshot())


def wait_for_line(collector, predicate, timeout, start_index=0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        lines = collector.snapshot()
        for index in range(start_index, len(lines)):
            ts, line = lines[index]
            if predicate(line):
                return ts, line, index
        time.sleep(0.04)
    return None


def pick_display(start=85):
    for number in range(start, start + 100):
        if not Path(f"/tmp/.X{number}-lock").exists() and not Path(
            f"/tmp/.X11-unix/X{number}"
        ).exists():
            return f":{number}"
    raise RuntimeError("No hay display libre para Xvfb")


def terminate_group(proc, grace=3.0):
    if proc is None or proc.poll() is not None:
        return
    try:
        os.killpg(proc.pid, signal.SIGTERM)
    except ProcessLookupError:
        try:
            proc.terminate()
        except ProcessLookupError:
            return
    try:
        proc.wait(timeout=grace)
    except subprocess.TimeoutExpired:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        try:
            proc.wait(timeout=2)
        except subprocess.TimeoutExpired:
            pass


def start_xvfb(display):
    env = os.environ.copy()
    env.pop("DISPLAY", None)
    env.pop("WAYLAND_DISPLAY", None)
    env["JUPITER_S3_TEST"] = "1"
    proc = subprocess.Popen(
        [
            "Xvfb",
            display,
            "-screen",
            "0",
            "1280x800x24",
            "-nolisten",
            "tcp",
            "+extension",
            "GLX",
            "+render",
            "-noreset",
        ],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
        env=env,
        start_new_session=True,
    )
    number = display.lstrip(":")
    sock = Path(f"/tmp/.X11-unix/X{number}")
    deadline = time.monotonic() + 8.0
    while time.monotonic() < deadline:
        if proc.poll() is not None:
            err = proc.stderr.read() if proc.stderr else ""
            raise RuntimeError(f"Xvfb murió al arrancar (rc={proc.returncode}): {err}")
        if sock.exists():
            return proc
        time.sleep(0.05)
    terminate_group(proc)
    raise RuntimeError(f"Xvfb no creó {sock} a tiempo")


def new_temp_env(prefix, display):
    HOME_BASE.mkdir(parents=True, exist_ok=True)
    tempdir = Path(tempfile.mkdtemp(prefix=f"{prefix}-", dir=str(HOME_BASE)))
    home = tempdir / "home"
    for sub in (
        home,
        tempdir / "runtime",
        tempdir / "config",
        tempdir / "cache",
        tempdir / "data",
    ):
        sub.mkdir(parents=True, exist_ok=True)
    os.chmod(tempdir / "runtime", 0o700)
    env = os.environ.copy()
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("DISPLAY", None)
    env.update(
        {
            "HOME": str(home),
            "XDG_CONFIG_HOME": str(tempdir / "config"),
            "XDG_CACHE_HOME": str(tempdir / "cache"),
            "XDG_DATA_HOME": str(tempdir / "data"),
            "XDG_RUNTIME_DIR": str(tempdir / "runtime"),
            "LIBGL_ALWAYS_SOFTWARE": "1",
            "RUST_BACKTRACE": "1",
            "JUPITER_S3_TEST": "1",
            "DISPLAY": display,
        }
    )
    return tempdir, env


def _malloc_env():
    return {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY")}


class Xdo:
    def __init__(self, env, display, window_id):
        self.env = dict(env)
        self.env["DISPLAY"] = display
        self.window_id = window_id
        self.calls = []

    def run(self, args, timeout=8):
        result = subprocess.run(
            ["xdotool", *args],
            env=self.env,
            capture_output=True,
            text=True,
            timeout=timeout,
        )
        self.calls.append(
            {
                "args": ["xdotool", *args],
                "rc": result.returncode,
                "stderr": result.stderr.strip()[:200],
            }
        )
        return result.returncode, result.stdout.strip(), result.stderr.strip()

    def focus(self):
        rc, _out, err = self.run(["windowfocus", "--sync", self.window_id])
        if rc != 0:
            raise RuntimeError(f"xdotool windowfocus falló (rc={rc}): {err}")

    def key(self, key):
        rc, _out, err = self.run(["key", "--delay", "50", key])
        if rc != 0:
            self.focus()
            rc, _out, err = self.run(["key", "--delay", "50", key])
        if rc != 0:
            raise RuntimeError(f"xdotool key {key} falló (rc={rc}): {err}")

    def type_text(self, text, delay=30):
        rc, _out, err = self.run(["type", "--delay", str(delay), text], timeout=20)
        if rc != 0:
            self.focus()
            rc, _out, err = self.run(
                ["type", "--delay", str(delay), text], timeout=20
            )
        if rc != 0:
            raise RuntimeError(f"xdotool type falló (rc={rc}): {err}")

    def click_at(self, x, y, button=1):
        self.focus()
        rc, _out, err = self.run(
            [
                "mousemove",
                "--window",
                self.window_id,
                str(x),
                str(y),
                "click",
                str(button),
            ]
        )
        if rc != 0:
            raise RuntimeError(f"xdotool click falló (rc={rc}): {err}")


def find_window(env, display, timeout=8.0):
    deadline = time.monotonic() + timeout
    env_x = dict(env)
    env_x["DISPLAY"] = display
    last = ""
    while time.monotonic() < deadline:
        result = subprocess.run(
            ["xdotool", "search", "--name", WINDOW_TITLE],
            env=env_x,
            capture_output=True,
            text=True,
            timeout=5,
        )
        if result.returncode == 0 and result.stdout.strip():
            return result.stdout.strip().splitlines()[-1]
        last = result.stderr.strip()
        time.sleep(0.1)
    raise RuntimeError(f"no se encontró la ventana {WINDOW_TITLE}: {last}")


def get_window_geometry(window_id, env, display):
    env_x = dict(env)
    env_x["DISPLAY"] = display
    result = subprocess.run(
        ["xdotool", "getwindowgeometry", "--shell", window_id],
        env=env_x,
        capture_output=True,
        text=True,
        timeout=5,
    )
    if result.returncode != 0:
        return None
    values = {}
    for line in result.stdout.splitlines():
        if "=" in line:
            key, value = line.split("=", 1)
            values[key.strip()] = value.strip()
    try:
        return {
            "x": int(values["X"]),
            "y": int(values["Y"]),
            "width": int(values["WIDTH"]),
            "height": int(values["HEIGHT"]),
        }
    except (KeyError, ValueError):
        return None


def scan_marked_processes():
    """Procesos con JUPITER_S3_TEST=1 en /proc/<pid>/environ (nunca ajenos)."""
    own = os.getpid()
    found = []
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        pid = int(name)
        if pid == own:
            continue
        try:
            raw_env = Path(f"/proc/{pid}/environ").read_bytes()
        except OSError:
            continue
        if TEST_MARKER not in raw_env.split(b"\0"):
            continue
        try:
            raw_cmd = Path(f"/proc/{pid}/cmdline").read_bytes()
        except OSError:
            raw_cmd = b""
        argv = [part.decode("utf-8", "replace") for part in raw_cmd.split(b"\0") if part]
        try:
            exe = os.readlink(f"/proc/{pid}/exe")
        except OSError:
            exe = ""
        try:
            stat = Path(f"/proc/{pid}/stat").read_text(encoding="utf-8", errors="replace")
            state = stat[stat.rfind(")") + 2 :].split()[0]
        except (OSError, IndexError):
            state = "?"
        if state == "Z":
            continue
        found.append(
            {
                "pid": pid,
                "state": state,
                "exe": exe,
                "cmdline": " ".join(argv)[:300],
            }
        )
    return sorted(found, key=lambda item: item["pid"])


def cleanup_marked_servo():
    """Mata solo hijos propios de servo-s2-shell con marcador S3 (red de seguridad)."""
    killed = []
    for item in scan_marked_processes():
        base = Path(item["exe"]).name if item["exe"] else ""
        if base != BIN.name and "servo-s2-shell" not in item["cmdline"]:
            continue
        try:
            os.kill(item["pid"], signal.SIGTERM)
            killed.append({"pid": item["pid"], "signal": "SIGTERM"})
        except ProcessLookupError:
            pass
    if killed:
        time.sleep(0.5)
        for item in scan_marked_processes():
            base = Path(item["exe"]).name if item["exe"] else ""
            if base != BIN.name and "servo-s2-shell" not in item["cmdline"]:
                continue
            try:
                os.kill(item["pid"], signal.SIGKILL)
                killed.append({"pid": item["pid"], "signal": "SIGKILL"})
            except ProcessLookupError:
                pass
    return killed


# ---------------------------------------------------------------------------
# Run
# ---------------------------------------------------------------------------
class Run:
    def __init__(self, label, env, display, args):
        self.label = label
        self.env = env
        self.display = display
        self.args = args
        self.command = [str(BIN), *args]
        self.shell = None
        self.collector = None
        self.xdo = None
        self.window_id = None
        self.started = None
        self.started_wall = None

    def start(self):
        self.started = time.monotonic()
        self.started_wall = time.time()
        self.shell = subprocess.Popen(
            self.command,
            env=self.env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            encoding="utf-8",
            errors="replace",
            bufsize=1,
            start_new_session=True,
        )
        self.collector = LineCollector(self.shell.stdout)

    def wait_window(self, timeout=12.0):
        found = wait_for_line(
            self.collector,
            lambda line: "S2_EVENT window_ready" in line,
            timeout,
            0,
        )
        if not found:
            return None
        self.window_id = find_window(self.env, self.display, timeout=5.0)
        self.xdo = Xdo(self.env, self.display, self.window_id)
        try:
            self.xdo.focus()
        except Exception:  # noqa: BLE001
            pass
        return found

    def lines(self):
        return self.collector.snapshot() if self.collector else []

    def snapshot(self, label, timeout=6.0):
        if self.xdo is None or self.shell.poll() is not None:
            return {"__error__": "sin ventana o proceso terminado"}
        start = self.collector.index()
        try:
            self.xdo.focus()
            self.xdo.key("F9")
        except Exception as exc:  # noqa: BLE001
            return {"__error__": f"xdotool F9: {exc}"}
        found = wait_for_line(
            self.collector,
            lambda line: line.startswith("S2_EVAL tab=") and " snapshot " in line,
            timeout,
            start,
        )
        if not found:
            return {"__error__": f"timeout esperando S2_EVAL snapshot ({label})"}
        payload = found[1].split(" snapshot ", 1)[1]
        try:
            return json.loads(payload)
        except json.JSONDecodeError:
            return {"__error__": f"snapshot no JSON: {payload[:200]}"}

    def stop(self, exit_after_s):
        if self.shell.poll() is not None:
            rc = self.shell.returncode
            elapsed = time.monotonic() - self.started
            via = "exit_after_seconds" if elapsed >= exit_after_s - 1.0 else "process_exit"
            return rc, via
        if self.xdo is not None:
            try:
                self.xdo.focus()
                self.xdo.key("ctrl+q")
            except Exception:  # noqa: BLE001
                pass
        try:
            self.shell.wait(timeout=5.0)
            return self.shell.returncode, "ctrl_q"
        except subprocess.TimeoutExpired:
            terminate_group(self.shell, grace=3.0)
            return self.shell.poll(), "terminated_group"


# ---------------------------------------------------------------------------
# Escenarios
# ---------------------------------------------------------------------------
def build_scenarios(fixture_port):
    base = f"http://127.0.0.1:{fixture_port}"
    common_local = {
        "timebox": 8,
        "exit_after": 18,
        "settle": 1.0,
        "screenshot": True,
        "login": False,
        "delayed_ms": 0,
        "multiprocess": False,
    }
    scenarios = [
        dict(
            common_local,
            name="jupiter-control",
            category="control-interno",
            url="jupiter://newtab",
            timebox=6,
            exit_after=16,
            note="Página interna jupiter://newtab como control del shell en el mismo Xvfb.",
        ),
        dict(
            common_local,
            name="local-heavy",
            category="local-js",
            url=f"{base}/heavy",
            timebox=8,
            exit_after=18,
            note="Fixture HTTP local: 1200 nodos generados por JS, reloj, canvas, fetch e imágenes.",
        ),
        dict(
            common_local,
            name="local-heavy-mp",
            category="local-js",
            url=f"{base}/heavy",
            timebox=8,
            exit_after=18,
            multiprocess=True,
            note="Mismo fixture pesado con --multiprocess (proceso de contenido aparte).",
        ),
        dict(
            common_local,
            name="local-login",
            category="formulario-login",
            url=f"{base}/login",
            timebox=10,
            exit_after=28,
            settle=0.8,
            login=True,
            note="Login local real con xdotool: teclado en usuario/contraseña, submit, POST, 303+cookie y /welcome.",
        ),
        dict(
            common_local,
            name="wikipedia",
            category="referencia",
            url="https://es.wikipedia.org/wiki/Rust",
            timebox=20,
            exit_after=36,
            note="Wikipedia ES (artículo Rust).",
        ),
        dict(
            common_local,
            name="github",
            category="desarrollo",
            url="https://github.com/",
            timebox=30,
            exit_after=46,
            note="GitHub portada pública (sin login).",
        ),
        dict(
            common_local,
            name="hackernews",
            category="noticias",
            url="https://news.ycombinator.com/",
            timebox=20,
            exit_after=36,
            note="Hacker News portada.",
        ),
        dict(
            common_local,
            name="google-docs",
            category="productividad",
            url="https://docs.google.com/",
            timebox=20,
            exit_after=36,
            note="Google Docs sin login: comprobar si carga la app o redirige a login público.",
        ),
        dict(
            common_local,
            name="youtube",
            category="medios",
            url="https://www.youtube.com/watch?v=YE7VzlLtp-4",
            timebox=20,
            exit_after=40,
            settle=1.5,
            delayed_ms=7000,
            note="YouTube vídeo Big Buck Bunny (YE7VzlLtp-4); sonda diferida a 7 s para <video> (readyState/error).",
        ),
        dict(
            common_local,
            name="mercadolibre",
            category="comercio",
            url="https://www.mercadolibre.com.ar/",
            timebox=20,
            exit_after=36,
            note="MercadoLibre Argentina portada pública.",
        ),
        dict(
            common_local,
            name="aliexpress",
            category="comercio",
            url="https://www.aliexpress.com/",
            timebox=20,
            exit_after=36,
            note="AliExpress portada pública (alternativa de comercio).",
        ),
        dict(
            common_local,
            name="reddit",
            category="red-social",
            url="https://www.reddit.com/",
            timebox=20,
            exit_after=36,
            note="Reddit portada pública (puede bloquear/captcha).",
        ),
        dict(
            common_local,
            name="mastodon",
            category="red-social",
            url="https://mastodon.social/",
            timebox=20,
            exit_after=36,
            note="Mastodon.social portada pública (alternativa social).",
        ),
        dict(
            common_local,
            name="openstreetmap",
            category="webapp-js",
            url="https://www.openstreetmap.org/",
            timebox=20,
            exit_after=36,
            note="OpenStreetMap: mapa JS/raster tile ligero como web app.",
        ),
        dict(
            common_local,
            name="excalidraw",
            category="webapp-js",
            url="https://excalidraw.com/",
            timebox=20,
            exit_after=36,
            note="Excalidraw: app pública de dibujo en canvas/JS.",
        ),
    ]
    return scenarios


# ---------------------------------------------------------------------------
# Parseo de resultados
# ---------------------------------------------------------------------------
def parse_post_load_lines(lines, started):
    results = []
    for ts, line in lines:
        if line.startswith("S2_EVAL ") and " post_load " in line:
            payload = line.split(" post_load ", 1)[1]
            parsed = None
            try:
                parsed = json.loads(payload)
            except json.JSONDecodeError:
                parsed = {"__raw__": payload[:1000]}
            results.append(
                {"t": round(ts - started, 3), "line": line[:500], "value": parsed}
            )
    return results


def parse_load_events(lines, started):
    events = []
    pattern = re.compile(r"^S2_EVENT load tab=(\d+) status=(\w+)$")
    for ts, line in lines:
        match = pattern.match(line)
        if match:
            events.append(
                {
                    "t": round(ts - started, 3),
                    "tab": int(match.group(1)),
                    "status": match.group(2),
                }
            )
    return events


def parse_titles_and_urls(lines, started):
    titles, urls = [], []
    title_re = re.compile(r"^S2_EVENT title tab=(\d+) (.*)$")
    url_re = re.compile(r"^S2_EVENT url tab=(\d+) url=(.*)$")
    for ts, line in lines:
        match = title_re.match(line)
        if match:
            titles.append(
                {
                    "t": round(ts - started, 3),
                    "tab": int(match.group(1)),
                    "title": match.group(2)[:300],
                }
            )
            continue
        match = url_re.match(line)
        if match:
            urls.append(
                {
                    "t": round(ts - started, 3),
                    "tab": int(match.group(1)),
                    "url": match.group(2)[:500],
                }
            )
    return titles, urls


def summarize_snapshot(snap):
    if not isinstance(snap, dict):
        return {"__error__": "snapshot no es objeto"}
    if "__error__" in snap:
        return snap
    errors = snap.get("error")
    body_text = snap.get("bodyText") or ""
    text = snap.get("text") or ""
    links = snap.get("links") or []
    return {
        "title": snap.get("title"),
        "url": snap.get("url"),
        "page": snap.get("page"),
        "error": errors,
        "bodyText_len": len(body_text),
        "bodyText_sample": body_text[:400],
        "text_len": len(text),
        "text_sample": text[:400],
        "link_count": len(links),
        "links_sample": [
            {"href": str(link.get("href", ""))[:160], "text": str(link.get("text", ""))[:100]}
            for link in links[:8]
        ],
        "probe_coords": snap.get("probes") or {},
        "form_values": snap.get("formValues") or {},
        "forms": snap.get("forms") or [],
        "scrollY": snap.get("scrollY"),
        "has_search_input": snap.get("hasSearchInput"),
        "fixtures": snap.get("fixtures") or {},
    }


def parse_delayed_probe(snap):
    if not isinstance(snap, dict) or "__error__" in snap:
        return None
    title = snap.get("title") or ""
    marker = "S3_DELAYED "
    if title.startswith(marker):
        try:
            return json.loads(title[len(marker) :])
        except json.JSONDecodeError:
            pass
    text = snap.get("text") or ""
    json_marker = "S3_DELAYED_JSON:"
    idx = text.find(json_marker)
    if idx >= 0:
        raw = text[idx + len(json_marker) :]
        try:
            value, _end = json.JSONDecoder().raw_decode(raw)
            return value
        except json.JSONDecodeError:
            pass
    return None


def summarize_console(lines):
    by_level = Counter()
    errors = []
    messages = 0
    for _ts, line in lines:
        if not line.startswith("S2_CONSOLE "):
            continue
        messages += 1
        match = re.match(r"^S2_CONSOLE tab=([^ ]+) level=(\w+) (.*)$", line)
        if match:
            level = match.group(2)
            by_level[level] += 1
            if level in ("Error", "Warn") and len(errors) < 20:
                errors.append({"level": level, "message": match.group(3)[:300]})
        else:
            by_level["?"] += 1
    return {
        "count": messages,
        "by_level": dict(by_level),
        "error_warn_samples": errors,
    }


def summarize_other_lines(lines):
    errors, crashes, panics, blocked, console_lines = [], [], [], 0, []
    for _ts, line in lines:
        if line.startswith("S2_ERROR") or line.startswith("S2_WARN"):
            if len(errors) < 30:
                errors.append(line[:300])
        elif line.startswith("S2_EVENT crash "):
            crashes.append(line[:400])
        elif "panicked at" in line or (line.startswith("thread '") and "panicked" in line):
            panics.append(line[:400])
        elif line.startswith("S2_EVENT shields_block "):
            blocked += 1
        elif line.startswith("S2_CONSOLE "):
            console_lines.append(line[:200])
    return {
        "shell_errors": errors,
        "crashes": crashes,
        "panics": panics,
        "shields_blocked_count": blocked,
    }


def capture_screenshot(display, window_id, env, path):
    try:
        from PIL import ImageGrab, ImageStat
    except ImportError as exc:
        return {"error": f"PIL no disponible: {exc}"}
    try:
        img = ImageGrab.grab(xdisplay=display)
    except Exception as exc:  # noqa: BLE001
        return {"error": f"ImageGrab falló: {exc}"}
    geom = None
    if window_id:
        geom = get_window_geometry(window_id, env, display)
        if geom:
            left = max(0, geom["x"])
            top = max(0, geom["y"])
            right = min(img.width, geom["x"] + geom["width"])
            bottom = min(img.height, geom["y"] + geom["height"])
            if right > left and bottom > top:
                img = img.crop((left, top, right, bottom))
    path.parent.mkdir(parents=True, exist_ok=True)
    img.save(path, "PNG", optimize=True)
    stat = ImageStat.Stat(img)
    gray = img.convert("L")
    lo, hi = gray.getextrema()
    return {
        "path": str(path),
        "width": img.width,
        "height": img.height,
        "bytes": path.stat().st_size,
        "window_geometry": geom,
        "mean_rgb": [round(v, 2) for v in stat.mean],
        "stddev_rgb": [round(v, 2) for v in stat.stddev],
        "gray_range": [lo, hi],
        "uniform_color": (hi - lo) < 4,
    }


def summarize_server_state(state):
    paths = [req["path"] for req in state["requests"]]
    return {
        "request_count": len(paths),
        "path_counts": dict(Counter(paths)),
        "posts": state["posts"],
        "client_probes": state["client_probes"],
        "welcome_authorized": state["welcome_authorized"],
        "login_status": state["login_status"],
        "user_agents": sorted(
            {req.get("user_agent", "") for req in state["requests"] if req.get("user_agent")}
        )[:3],
    }


def summarize_metrics(metrics):
    if not isinstance(metrics, dict):
        return {"error": "sin métricas"}
    keep = {
        key: metrics.get(key)
        for key in (
            "root_pid",
            "interval_seconds",
            "process_count",
            "thread_count",
            "pss_mib",
            "rss_mib",
            "private_mib",
            "shared_clean_mib",
            "shared_dirty_mib",
            "cpu_delta_ticks",
            "cpu_pct_one_core",
        )
    }
    procs = []
    for proc in metrics.get("processes", []):
        procs.append(
            {
                "pid": proc.get("pid"),
                "ppid": proc.get("ppid"),
                "comm": proc.get("comm"),
                "threads": proc.get("threads"),
                "pss_mib": proc.get("pss_mib"),
                "rss_mib": proc.get("rss_mib"),
                "private_mib": proc.get("private_mib"),
                "cmdline": str(proc.get("cmdline", ""))[:220],
            }
        )
    keep["processes"] = procs
    return keep


# ---------------------------------------------------------------------------
# Interacción login
# ---------------------------------------------------------------------------
def wait_server_client_probe(state, timeout=3.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if state["client_probes"]:
            return True
        time.sleep(0.05)
    return False


def interact_login(run, state, started, collector, result, tempdir):
    login = {
        "form_snapshot": None,
        "typed_snapshot": None,
        "submit_method": None,
        "submit_time_s": None,
        "welcome_load_detected": False,
        "welcome_complete_s": None,
        "welcome_title": None,
        "welcome_url": None,
        "welcome_snapshot_summary": None,
        "token_checks": {},
    }
    result["login"] = login
    form_snap = run.snapshot("login_form", timeout=6.0)
    login["form_snapshot"] = summarize_snapshot(form_snap)
    probes = (form_snap.get("probes") or {}) if isinstance(form_snap, dict) else {}
    if not all(key in probes for key in ("user", "pass", "submit")):
        login["error"] = f"faltan probes del formulario: {sorted(probes.keys())}"
        return
    try:
        user = probes["user"]
        pwd = probes["pass"]
        submit = probes["submit"]
        run.xdo.click_at(user["x"], user["y"])
        time.sleep(0.15)
        run.xdo.type_text(S3_USER, delay=30)
        run.xdo.click_at(pwd["x"], pwd["y"])
        time.sleep(0.15)
        run.xdo.type_text(S3_PASS, delay=30)
        time.sleep(0.25)
        typed_snap = run.snapshot("login_typed", timeout=6.0)
        login["typed_snapshot"] = summarize_snapshot(typed_snap)
        form_values = typed_snap.get("formValues") if isinstance(typed_snap, dict) else {}
        login["typed_ok"] = (
            isinstance(form_values, dict)
            and isinstance(form_values.get("username"), dict)
            and form_values.get("username", {}).get("value") == S3_USER
            and isinstance(form_values.get("password"), dict)
            and form_values.get("password", {}).get("value") == S3_PASS
        )
        submit_index = collector.index()
        submit_time = time.monotonic()
        login["submit_time_s"] = round(submit_time - started, 3)
        login["submit_method"] = "click"
        run.xdo.click_at(submit["x"], submit["y"])
        # Esperar el Complete posterior al envío (la redirección 303 a /welcome).
        def welcome_signal(line):
            if re.match(r"^S2_EVENT load tab=\d+ status=Complete$", line):
                return True
            if line.startswith("S2_EVENT title tab=") and "S3 Login OK" in line:
                return True
            return False

        found = wait_for_line(collector, welcome_signal, 6.0, submit_index)
        if not found:
            # Fallback real: pulsar Return en el campo de contraseña.
            login["submit_method"] = "click+Return"
            run.xdo.focus()
            run.xdo.key("Return")
            found = wait_for_line(collector, welcome_signal, 6.0, submit_index)
        if found:
            login["welcome_load_detected"] = True
            login["welcome_complete_s"] = round(found[0] - started, 3)
        wait_server_client_probe(state, timeout=3.0)
        after = run.snapshot("login_after", timeout=6.0)
        login["welcome_snapshot_summary"] = summarize_snapshot(after)
        if isinstance(after, dict) and "__error__" not in after:
            login["welcome_title"] = after.get("title")
            login["welcome_url"] = after.get("url")
        login["token_checks"] = {
            "post_received": any(
                post["path"] == "/login" for post in state["posts"]
            ),
            "post_fields_ok": any(
                post["form"].get("username") == S3_USER
                and post["form"].get("password") == S3_PASS
                for post in state["posts"]
            ),
            "cookie_set": state["welcome_authorized"] is True,
            "welcome_authorized": state["welcome_authorized"] is True,
            "client_probe_received": bool(state["client_probes"]),
        }
    except Exception as exc:  # noqa: BLE001
        login["error"] = str(exc)


# ---------------------------------------------------------------------------
# Ejecución de un escenario
# ---------------------------------------------------------------------------
def run_scenario(spec, display, out_dir, shots_dir, fixture_state, fixture_port):
    name = spec["name"]
    tempdir, env = new_temp_env(name, display)
    if name.startswith("local-"):
        reset_state(fixture_state)
    probe_js = build_probe_js(spec.get("delayed_ms", 0))
    args = [
        "--width",
        str(VIEW_W),
        "--height",
        str(VIEW_H),
        "--exit-after-seconds",
        str(spec["exit_after"]),
        "--no-sleep",
        "--post-load-js",
        probe_js,
    ]
    if spec.get("multiprocess"):
        args.append("--multiprocess")
    args.append(spec["url"])
    display_args = [a if a != probe_js else "<PROBE_JS>" for a in args]
    run = Run(name, env, display, args)
    result = {
        "scenario": name,
        "category": spec["category"],
        "url": spec["url"],
        "note": spec.get("note", ""),
        "multiprocess": bool(spec.get("multiprocess")),
        "timebox_s": spec["timebox"],
        "exit_after_s": spec["exit_after"],
        "binary": str(BIN),
        "command_preview": [str(BIN), *display_args],
        "probe_delayed_ms": spec.get("delayed_ms", 0),
        "started_at": datetime.fromtimestamp(time.time(), timezone.utc).isoformat(),
        "xdotool_calls": [],
    }
    metrics_path = tempdir / "metrics.json"
    metrics_proc = None
    measure_summary = {"error": "no se inició medición"}
    snap = {}
    delayed_probe = None
    login_done = False
    try:
        run.start()
        window_found = run.wait_window(timeout=12.0)
        result["window_ready"] = bool(window_found)
        if window_found:
            result["window_ready_s"] = round(window_found[0] - run.started, 3)
        # Esperar primer Complete/Stopped de la pestaña principal o timebox.
        timebox_deadline = run.started + spec["timebox"]
        load_found = None
        load_re = re.compile(r"^S2_EVENT load tab=(\d+) status=(Complete|Stopped)$")
        while time.monotonic() < timebox_deadline:
            lines = run.lines()
            for ts, line in lines:
                match = load_re.match(line)
                if match:
                    load_found = (ts, line, int(match.group(1)))
                    break
            if load_found:
                break
            if run.shell.poll() is not None:
                break
            time.sleep(0.05)
        first_load_t = round(load_found[0] - run.started, 3) if load_found else None
        main_tab_id = load_found[2] if load_found else None
        result["initial_load_found"] = bool(load_found)
        result["initial_load_time_s"] = first_load_t
        result["timeout"] = load_found is None

        if spec.get("login"):
            if load_found:
                interact_login(run, fixture_state, run.started, run.collector, result, tempdir)
                login_done = True
                main_tab_id = load_found[2]
            else:
                result["login"] = {"error": "no se alcanzó Complete/Stopped de /login antes del timebox"}
        # Settle + medición si el proceso sigue vivo.
        if load_found and run.shell.poll() is None:
            time.sleep(min(spec.get("settle", 1.0), 2.0))
        if run.shell.poll() is None:
            measure_summary = {"error": "medida en curso"}
            metrics_proc = subprocess.Popen(
                [
                    sys.executable,
                    str(MEASURE),
                    "--pid",
                    str(run.shell.pid),
                    "--interval",
                    "3.0",
                    "--json-out",
                    str(metrics_path),
                ],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.PIPE,
                text=True,
                env=_malloc_env(),
            )

        # Sonda diferida (YouTube) mientras corre measure.py.
        if spec.get("delayed_ms") and run.shell.poll() is None:
            post_lines = parse_post_load_lines(run.lines(), run.started)
            base_t = post_lines[0]["t"] if post_lines else (first_load_t or 0.0)
            target_t = base_t + spec["delayed_ms"] / 1000.0 + 1.8
            while (
                time.monotonic() - run.started < target_t
                and run.shell.poll() is None
            ):
                time.sleep(0.1)

        # Recoger medición.
        if metrics_proc is not None:
            try:
                _out, err = metrics_proc.communicate(timeout=8.0)
            except subprocess.TimeoutExpired:
                terminate_group(metrics_proc, grace=2.0)
                err = "timeout measure.py"
            if metrics_path.exists():
                try:
                    measure_summary = summarize_metrics(
                        json.loads(metrics_path.read_text(encoding="utf-8"))
                    )
                except (OSError, json.JSONDecodeError) as exc:
                    measure_summary = {"error": f"metrics JSON inválido: {exc}"}
            else:
                measure_summary = {
                    "error": "measure.py no escribió JSON",
                    "stderr": (err or "")[:300] if metrics_proc.returncode else "",
                }
        result["metrics"] = measure_summary

        # Snapshot F9 final (en login ya se tomó tras /welcome).
        if not login_done and spec.get("login") is False:
            snap = run.snapshot("final", timeout=6.0)
        elif login_done:
            # reutilizar el snapshot post-login guardado en login
            snap = run.snapshot("final", timeout=6.0)
        else:
            snap = run.snapshot("final", timeout=6.0)
        result["snapshot_summary"] = summarize_snapshot(snap)
        if spec.get("delayed_ms"):
            delayed_probe = parse_delayed_probe(snap)
            attempts = 0
            while (
                delayed_probe is None
                and attempts < 4
                and run.shell.poll() is None
            ):
                time.sleep(0.8)
                snap = run.snapshot(f"final_delayed{attempts}", timeout=5.0)
                result["snapshot_summary"] = summarize_snapshot(snap)
                delayed_probe = parse_delayed_probe(snap)
                attempts += 1
            result["delayed_probe"] = delayed_probe
            result["delayed_probe_attempts"] = attempts + 1

        # Captura de pantalla antes de cerrar.
        if spec.get("screenshot", True) and run.window_id:
            shot_path = shots_dir / f"{name}.png"
            result["screenshot"] = capture_screenshot(
                display, run.window_id, env, shot_path
            )
            # guardar ruta relativa a s3 para el informe
            if "path" in result["screenshot"]:
                try:
                    result["screenshot"]["path"] = str(
                        Path(result["screenshot"]["path"]).relative_to(ROOT)
                    )
                except ValueError:
                    pass

        # Cerrar shell (Ctrl+Q preferente, grupo propio como red).
        rc, exit_via = run.stop(spec["exit_after"])
    finally:
        if metrics_proc is not None and metrics_proc.poll() is None:
            terminate_group(metrics_proc, grace=2.0)
        if run.shell is not None:
            if run.shell.poll() is None:
                terminate_group(run.shell, grace=3.0)
            # esperar fin del colector
            if run.collector is not None:
                run.collector.thread.join(timeout=1.5)
        # Matar solo restos propios con marcador S3.
        killed = cleanup_marked_servo()
        if killed:
            result["cleanup_killed"] = killed
        # limpiar temporales de home (los logs completos van a results)
        # se conserva tempdir solo si hay error? se elimina para no acumular.
        try:
            shutil.rmtree(tempdir, ignore_errors=True)
        except OSError:
            pass

    rc = run.shell.returncode if run.shell is not None else None
    result["exit_code"] = rc
    result["exit_via"] = exit_via if "exit_via" in locals() else "unknown"
    if rc is not None and rc < 0:
        result["exit_signal"] = -rc
    result["elapsed_total_s"] = round(time.monotonic() - run.started, 3)
    lines = run.lines()

    # Guardar log completo (ignorado por git) y resumen en JSON.
    log_path = out_dir / f"{name}.log"
    log_path.write_text(
        "\n".join(f"{round(ts - run.started, 3):8.3f} {line}" for ts, line in lines)
        + "\n",
        encoding="utf-8",
    )
    result["log_file"] = str(log_path.relative_to(ROOT))

    load_events = parse_load_events(lines, run.started)
    result["load_events"] = load_events
    if main_tab_id is None and load_events:
        main_tab_id = load_events[0]["tab"]
    if main_tab_id is None:
        for _ts, line in lines:
            m = re.match(r"^S2_EVENT tab_new id=(\d+)", line)
            if m:
                main_tab_id = int(m.group(1))
                break
    result["main_tab_id"] = main_tab_id
    observed = []
    for event in load_events:
        if event["tab"] == main_tab_id and event["status"] not in observed:
            observed.append(event["status"])
    result["observed_statuses"] = observed
    completes = [
        e["t"]
        for e in load_events
        if e["tab"] == main_tab_id and e["status"] == "Complete"
    ]
    stops = [
        e["t"]
        for e in load_events
        if e["tab"] == main_tab_id and e["status"] == "Stopped"
    ]
    head = [
        e["t"]
        for e in load_events
        if e["tab"] == main_tab_id and e["status"] == "HeadParsed"
    ]
    result["time_to_head_parsed_s"] = head[0] if head else None
    result["time_to_complete_s"] = completes[0] if completes else None
    if spec.get("login") and len(completes) >= 2:
        result["login"]["welcome_complete_s"] = completes[1]
    result["time_to_stopped_s"] = stops[0] if stops else None
    result["completed_within_timebox"] = bool(
        completes and completes[0] <= spec["timebox"]
    )

    post_loads = parse_post_load_lines(lines, run.started)
    result["post_load_evals"] = post_loads
    if post_loads:
        result["post_load_probe"] = post_loads[0]["value"]
        result["post_load_time_s"] = post_loads[0]["t"]
        first_probe = post_loads[0]["value"]
        if isinstance(first_probe, dict):
            result["probe_initial"] = {
                key: first_probe.get(key)
                for key in (
                    "readyState",
                    "href",
                    "title",
                    "bodyTextLen",
                    "bodyHtmlLen",
                    "scripts",
                    "images",
                    "iframes",
                    "links",
                    "stylesheets",
                    "videoCount",
                    "videos",
                    "resourceCount",
                    "canvases",
                    "cookieLen",
                    "bodySample",
                    "error",
                )
            }
    else:
        result["post_load_probe"] = None

    all_titles, all_urls = parse_titles_and_urls(lines, run.started)
    titles = [e for e in all_titles if e.get("tab") == main_tab_id]
    urls = [e for e in all_urls if e.get("tab") == main_tab_id]
    result["titles"] = titles[-12:]
    result["urls"] = urls[-12:]
    probe = result.get("probe_initial") or {}
    result["final_title"] = (
        probe.get("title")
        or (titles[-1]["title"] if titles else None)
        or (result.get("snapshot_summary") or {}).get("title")
    )
    result["final_url"] = (
        probe.get("href")
        or (urls[-1]["url"] if urls else None)
        or (result.get("snapshot_summary") or {}).get("url")
    )
    result["console"] = summarize_console(lines)
    other = summarize_other_lines(lines)
    result.update(other)
    result["child_process_lines"] = [
        line[:240]
        for _ts, line in lines
        if not line.startswith(("S2_EVENT", "S2_EVAL", "S2_CONSOLE", "S2_STATE", "S2_ERROR", "S2_WARN"))
    ][:20]
    result["xdotool_calls"] = len(run.xdo.calls) if run.xdo else 0
    if spec.get("login") and isinstance(result.get("login"), dict):
        # Añadir estado del servidor + comprobaciones finales del login.
        server_state = summarize_server_state(fixture_state)
        result["server"] = server_state
        login = result["login"]
        token = login.get("token_checks", {})
        login["server"] = server_state
        login["all_checks_ok"] = all(
            bool(token.get(key))
            for key in (
                "post_received",
                "post_fields_ok",
                "cookie_set",
                "welcome_authorized",
                "client_probe_received",
            )
        ) and bool(login.get("typed_ok"))
    elif name.startswith("local-"):
        result["server"] = summarize_server_state(fixture_state)

    # Reintento/confirmación no automático aquí: se hace con --only si hay crash.
    out_path = out_dir / f"{name}.json"
    out_path.write_text(
        json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    return result


# ---------------------------------------------------------------------------
# Main
# ---------------------------------------------------------------------------
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--only", help="Lista separada por comas de escenarios")
    parser.add_argument("--list", action="store_true", help="Lista escenarios y sale")
    parser.add_argument("--out", default=str(OUT_DEFAULT))
    parser.add_argument("--screenshots", default=str(SHOTS_DEFAULT))
    parser.add_argument("--display-start", type=int, default=85)
    args = parser.parse_args()

    if not BIN.exists():
        raise SystemExit(f"no existe el binario: {BIN}")
    out_dir = Path(args.out).resolve()
    shots_dir = Path(args.screenshots).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    shots_dir.mkdir(parents=True, exist_ok=True)

    server, fixture_state = create_server("127.0.0.1", 0)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    fixture_port = server.server_address[1]
    scenarios = build_scenarios(fixture_port)

    if args.list:
        for spec in scenarios:
            print(f"{spec['name']:16s} {spec['category']:18s} {spec['url']}")
        server.shutdown()
        server.server_close()
        return 0

    selected = scenarios
    if args.only:
        wanted = {item.strip() for item in args.only.split(",") if item.strip()}
        selected = [spec for spec in scenarios if spec["name"] in wanted]
        missing = wanted - {spec["name"] for spec in selected}
        if missing:
            raise SystemExit(f"escenarios desconocidos: {sorted(missing)}")

    display = pick_display(args.display_start)
    xvfb = None
    summary = {
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "display": display,
        "binary": str(BIN),
        "binary_size": BIN.stat().st_size,
        "test_marker": TEST_MARKER.decode(),
        "home_base": str(HOME_BASE),
        "fixture_base": f"http://127.0.0.1:{fixture_port}",
        "selected": [spec["name"] for spec in selected],
        "scenarios": {},
        "cleanup": {},
    }
    failures = []
    try:
        xvfb = start_xvfb(display)
        for spec in selected:
            print(
                f"[S3] {spec['name']} → {spec['url']} (timebox {spec['timebox']}s)",
                flush=True,
            )
            t0 = time.monotonic()
            try:
                result = run_scenario(
                    spec, display, out_dir, shots_dir, fixture_state, fixture_port
                )
            except Exception as exc:  # noqa: BLE001
                failures.append({"scenario": spec["name"], "error": str(exc)})
                print(f"[S3] {spec['name']} ERROR: {exc}", flush=True)
                continue
            summary["scenarios"][spec["name"]] = {
                "category": result.get("category"),
                "url": result.get("url"),
                "final_title": result.get("final_title"),
                "observed_statuses": result.get("observed_statuses"),
                "time_to_complete_s": result.get("time_to_complete_s"),
                "timeout": result.get("timeout"),
                "completed_within_timebox": result.get("completed_within_timebox"),
                "exit_code": result.get("exit_code"),
                "exit_via": result.get("exit_via"),
                "crash_lines": len(result.get("crashes") or []),
                "panics": len(result.get("panics") or []),
                "console_count": (result.get("console") or {}).get("count"),
                "console_errors": (result.get("console") or {}).get("error_warn_samples"),
                "shields_blocked": result.get("shields_blocked_count"),
                "metrics": {
                    key: (result.get("metrics") or {}).get(key)
                    for key in (
                        "process_count",
                        "thread_count",
                        "pss_mib",
                        "private_mib",
                        "cpu_pct_one_core",
                    )
                },
                "probe_initial": result.get("probe_initial"),
                "delayed_probe": result.get("delayed_probe"),
                "login": result.get("login"),
                "screenshot": result.get("screenshot"),
                "result_file": str((out_dir / f"{spec['name']}.json").relative_to(ROOT)),
                "elapsed_s": round(time.monotonic() - t0, 2),
            }
            print(
                f"[S3] {spec['name']} listo en {time.monotonic() - t0:.1f}s "
                f"(load={result.get('time_to_complete_s')}s, pss={(result.get('metrics') or {}).get('pss_mib')} MiB)",
                flush=True,
            )
    finally:
        terminate_group(xvfb, grace=3.0) if xvfb is not None else None
        # Red de seguridad final: solo procesos con marcador S3 de servo-shell.
        leftover = cleanup_marked_servo()
        time.sleep(0.2)
        remaining = [
            item
            for item in scan_marked_processes()
            if Path(item["exe"]).name == BIN.name
            or "servo-s2-shell" in item["cmdline"]
        ]
        summary["cleanup"] = {
            "xvfb_stopped": xvfb is None or xvfb.poll() is not None,
            "killed_leftovers": leftover,
            "remaining_servo_marked": remaining,
        }
        server.shutdown()
        server.server_close()
        summary["failures"] = failures
        summary_path = out_dir / "_summary.json"
        if args.only and summary_path.exists():
            try:
                previous = json.loads(summary_path.read_text(encoding="utf-8"))
                if isinstance(previous.get("scenarios"), dict):
                    merged = dict(previous["scenarios"])
                    merged.update(summary["scenarios"])
                    summary["scenarios"] = merged
                    summary["selected"] = list(merged.keys())
                    if previous.get("fixture_base"):
                        summary["fixture_base"] = previous["fixture_base"]
                    summary["merged_previous"] = True
            except (OSError, json.JSONDecodeError):
                pass
        summary_path.write_text(
            json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
        print(f"[S3] resumen: {summary_path}", flush=True)
    return 0 if not failures and not summary["cleanup"]["remaining_servo_marked"] else 1


if __name__ == "__main__":
    sys.exit(main())
