#!/usr/bin/env python3
"""Orquesta el smoke/navegación S1 de Servo en Xvfb aislado.

Escenarios:
- nav:       navegación real con xdotool (1 proceso): file://, HTTP 127.0.0.1,
             pestañas nuevas con data: interna, barra de dirección Ctrl+L,
             atrás/adelante, recarga, teclado/ratón/rueda, cambio/cierre de
             pestañas y salida con Ctrl+Q.
- nav-mp:    igual que nav con --multiprocess (contenido en proceso aparte) y
             cierre de la última pestaña con Ctrl+W.
- measure-1 / measure-3: mide 1 y 3 pestañas locales vivas (mismo protocolo
             que S0: arranque hasta load Complete, 2 s de espera, 4 s de
             PSS/RSS/privada/CPU con scripts/measure.py, salida natural).
- measure-1-mp / measure-3-mp: lo mismo con --multiprocess.

No deja procesos colgados: Xvfb, servidor HTTP y el grupo de procesos del
shell se limpian en finally; además se comprueba que no queden procesos del
binario S1 huérfanos.
"""
import argparse
import functools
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
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET_DIR = Path(
    os.environ.get("S1_TARGET_DIR", str(ROOT.parent / "s0" / "target"))
).resolve()
BIN = TARGET_DIR / "release" / "servo-s1-shell"
PAGES = ROOT / "pages"
MEASURE = ROOT / "scripts" / "measure.py"
DEFAULT_OUT = ROOT / "results"

SNAPSHOT_JS = (
    "(function(){"
    "var q=document.getElementById('q'),b=document.getElementById('btn');"
    "var qr=q?q.getBoundingClientRect():null,br=b?b.getBoundingClientRect():null;"
    "return JSON.stringify({title:document.title,url:location.href,"
    "page:window.__s1Page||'',scrollY:Math.round(window.scrollY),"
    "input:q?q.value:'',clicks:window.__s1Clicks||0,"
    "qCenter:qr?{x:Math.round(qr.x+qr.width/2),y:Math.round(qr.y+qr.height/2)}:null,"
    "btnCenter:br?{x:Math.round(br.x+br.width/2),y:Math.round(br.y+br.height/2)}:null});})()"
)


class QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass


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
        time.sleep(0.05)
    return None


def pick_display(start=120):
    for number in range(start, start + 100):
        display = f":{number}"
        if not Path(f"/tmp/.X{number}-lock").exists() and not Path(
            f"/tmp/.X11-unix/X{number}"
        ).exists():
            return display
    raise RuntimeError("No hay display libre para Xvfb")


def start_xvfb(env, display):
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
    raise RuntimeError(f"Xvfb no creó {sock} a tiempo")


def start_http_server():
    handler = functools.partial(QuietHandler, directory=str(PAGES))
    server = ThreadingHTTPServer(("127.0.0.1", 0), handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    return server, server.server_address[1]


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
            try:
                proc.kill()
            except ProcessLookupError:
                pass
        try:
            proc.wait(timeout=2)
        except subprocess.TimeoutExpired:
            pass


def find_orphans():
    """Procesos vivos (aparte de este script) que ejecutan el binario S1."""
    marker = str(BIN)
    orphans = []
    own = os.getpid()
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        pid = int(name)
        if pid == own:
            continue
        try:
            raw = Path(f"/proc/{pid}/cmdline").read_bytes()
        except OSError:
            continue
        argv = [
            part.decode("utf-8", "replace") for part in raw.split(b"\0") if part
        ]
        if not argv:
            continue
        # Solo procesos cuyo ejecutable real sea el binario S1 (el padre
        # `bash -c "...servo-s1-shell..."` o un `timeout` no son huérfanos).
        if Path(argv[0]).name != BIN.name:
            continue
        cmdline = " ".join(argv)
        if marker not in cmdline and BIN.name not in cmdline:
            continue
            state = "?"
            try:
                stat = Path(f"/proc/{pid}/stat").read_text(encoding="utf-8", errors="replace")
                rparen = stat.rfind(")")
                state = stat[rparen + 2 :].split()[0]
            except (OSError, IndexError):
                pass
            if state == "Z":
                continue
            orphans.append({"pid": pid, "cmdline": cmdline, "state": state})
    return sorted(orphans, key=lambda item: item["pid"])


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
        the_call = {
            "args": ["xdotool", *args],
            "rc": result.returncode,
            "stdout": result.stdout.strip(),
            "stderr": result.stderr.strip(),
        }
        self.calls.append(the_call)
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

    def key_repeat(self, key, repeat, delay=5):
        rc, _out, err = self.run(
            ["key", "--repeat", str(repeat), "--delay", str(delay), key]
        )
        if rc != 0:
            raise RuntimeError(f"xdotool key --repeat {key} falló (rc={rc}): {err}")

    def type_text(self, text, delay=35):
        rc, _out, err = self.run(["type", "--delay", str(delay), text], timeout=20)
        if rc != 0:
            self.focus()
            rc, _out, err = self.run(["type", "--delay", str(delay), text], timeout=20)
        if rc != 0:
            raise RuntimeError(f"xdotool type falló (rc={rc}): {err}")

    def click_at(self, x, y, repeat=1, delay=60, button=1):
        args = [
            "mousemove",
            "--window",
            self.window_id,
            str(x),
            str(y),
            "click",
        ]
        if repeat > 1:
            args += ["--repeat", str(repeat), "--delay", str(delay)]
        args += [str(button)]
        rc, _out, err = self.run(args)
        if rc != 0:
            raise RuntimeError(f"xdotool click falló (rc={rc}): {err}")

    def move(self, x, y):
        rc, _out, err = self.run(
            ["mousemove", "--window", self.window_id, str(x), str(y)]
        )
        if rc != 0:
            raise RuntimeError(f"xdotool mousemove falló (rc={rc}): {err}")

    def wheel_down(self, count=5, x=500, y=400):
        self.move(x, y)
        rc, _out, err = self.run(
            ["click", "--repeat", str(count), "--delay", "60", "5"]
        )
        if rc != 0:
            raise RuntimeError(f"xdotool rueda falló (rc={rc}): {err}")


class Checks:
    def __init__(self):
        self.items = []

    def check(self, name, condition, detail=None):
        entry = {"name": name, "ok": bool(condition)}
        if detail is not None:
            entry["detail"] = detail
        self.items.append(entry)
        return bool(condition)

    @property
    def failed(self):
        return [item["name"] for item in self.items if not item["ok"]]

    @property
    def ok(self):
        return not self.failed


def new_env(name):
    tempdir = Path(tempfile.mkdtemp(prefix=f"servo-s1-{name}-", dir="/tmp/opencode"))
    home = tempdir / "home"
    xdg_runtime = tempdir / "runtime"
    for sub in (home, xdg_runtime, tempdir / "config", tempdir / "cache", tempdir / "data"):
        sub.mkdir(parents=True, exist_ok=True)
    os.chmod(xdg_runtime, 0o700)
    env = os.environ.copy()
    env.update(
        {
            "HOME": str(home),
            "XDG_CONFIG_HOME": str(tempdir / "config"),
            "XDG_CACHE_HOME": str(tempdir / "cache"),
            "XDG_DATA_HOME": str(tempdir / "data"),
            "XDG_RUNTIME_DIR": str(xdg_runtime),
            "RUST_BACKTRACE": "1",
        }
    )
    env.setdefault("LIBGL_ALWAYS_SOFTWARE", "1")
    return tempdir, env


def collect_events(collector):
    lines = collector.snapshot()
    events = {
        "titles": [line for _, line in lines if line.startswith("S1_EVENT title ")],
        "loads": [line for _, line in lines if line.startswith("S1_EVENT load ")],
        "urls": [line for _, line in lines if line.startswith("S1_EVENT url ")],
        "histories": [line for _, line in lines if line.startswith("S1_EVENT history ")],
        "evals": [line for _, line in lines if line.startswith("S1_EVAL ")],
        "states": [line for _, line in lines if line.startswith("S1_STATE ")],
        "consoles": [line for _, line in lines if line.startswith("S1_CONSOLE ")],
        "errors": [
            line
            for _, line in lines
            if line.startswith("S1_ERROR") or line.startswith("S1_WARN")
        ],
        "panics": [
            line
            for _, line in lines
            if "panicked at" in line or (line.startswith("thread '") and "panicked" in line)
        ],
        "crashes": [line for _, line in lines if line.startswith("S1_EVENT crash ")],
    }
    return events


class NavSession:
    def __init__(self, name, multiprocess, out_dir, exit_mode):
        self.name = name
        self.multiprocess = multiprocess
        self.out_dir = out_dir
        self.exit_mode = exit_mode
        self.tempdir, self.env = new_env(name)
        self.display = pick_display(120)
        self.env["DISPLAY"] = self.display
        self.xvfb = None
        self.http_server = None
        self.shell = None
        self.collector = None
        self.xdo = None
        self.checks = Checks()
        self.result = {
            "scenario": name,
            "mode": "nav",
            "display": self.display,
            "multiprocess": multiprocess,
            "ok": False,
        }
        self.probes = []

    def probe_state(self, label, tab_id=None):
        start = self.collector.index()
        self.xdo.key("F10")
        found = wait_for_line(
            self.collector, lambda l: l.startswith("S1_STATE "), 6.0, start
        )
        if not found:
            raise RuntimeError(f"no llegó S1_STATE tras F10 ({label})")
        state = json.loads(found[1].split(" ", 1)[1])
        self.probes.append({"label": label, "kind": "state", "value": state})
        if tab_id is not None:
            self.checks.check(
                f"{label}: pestaña activa id={tab_id}",
                state.get("active_id") == tab_id,
                {"active_id": state.get("active_id")},
            )
        return state

    def probe_snapshot(self, label, tab_id):
        start = self.collector.index()
        self.xdo.key("F9")
        prefix = f"S1_EVAL tab={tab_id} snapshot "
        found = wait_for_line(
            self.collector, lambda l: l.startswith(prefix), 6.0, start
        )
        if not found:
            raise RuntimeError(f"no llegó {prefix} tras F9 ({label})")
        snapshot = json.loads(found[1][len(prefix) :])
        self.probes.append({"label": label, "kind": "snapshot", "value": snapshot})
        return snapshot

    def wait_between(self, start, predicate, timeout, description):
        found = wait_for_line(self.collector, predicate, timeout, start)
        if not found:
            raise RuntimeError(f"timeout esperando {description}")
        return found

    def clear_and_type_in_address(self, text):
        self.xdo.key("ctrl+a")
        self.xdo.key_repeat("BackSpace", 120, 4)
        self.xdo.type_text(text, delay=30)
        start = self.collector.index()
        self.xdo.key("Return")
        return start

    def run(self):
        try:
            self.xvfb = start_xvfb(self.env, self.display)
            self.http_server, port = start_http_server()
            local_a = (PAGES / "s1-page-a.html").resolve()
            local_b = (PAGES / "s1-page-b.html").resolve()
            local_a_url = local_a.as_uri()
            local_b_url = local_b.as_uri()
            http_b_url = f"http://127.0.0.1:{port}/s1-page-b.html"
            self.result.update(
                {
                    "local_a_url": local_a_url,
                    "local_b_url": local_b_url,
                    "http_b_url": http_b_url,
                    "local_b_path": str(local_b),
                }
            )

            cmd = [
                str(BIN),
                "--width",
                "1024",
                "--height",
                "768",
                local_a_url,
            ]
            if self.multiprocess:
                cmd.insert(-1, "--multiprocess")
            self.result["command"] = cmd

            start_monotonic = time.monotonic()
            self.shell = subprocess.Popen(
                cmd,
                env=self.env,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
                encoding="utf-8",
                errors="replace",
                bufsize=1,
                start_new_session=True,
            )
            self.result["pid"] = self.shell.pid
            self.result["started_wall"] = time.time()
            self.collector = LineCollector(self.shell.stdout)

            found_window = self.wait_between(
                0, lambda l: "S1_EVENT window_ready" in l, 15.0, "window_ready"
            )
            self.result["window_ready_seconds"] = round(found_window[0] - start_monotonic, 3)
            found_load = self.wait_between(
                0,
                lambda l: l == "S1_EVENT load tab=1 status=Complete",
                25.0,
                "load Complete tab=1",
            )
            self.result["load_complete_seconds"] = round(found_load[0] - start_monotonic, 3)
            self.wait_between(
                0,
                lambda l: l.startswith("S1_EVENT title tab=1 S1-A"),
                10.0,
                "título S1-A",
            )

            search = subprocess.run(
                ["xdotool", "search", "--name", "Jupiter Servo S1"],
                env=self.env,
                capture_output=True,
                text=True,
                timeout=5,
            )
            if search.returncode != 0 or not search.stdout.strip():
                raise RuntimeError(
                    f"no se encontró la ventana de S1: rc={search.returncode} err={search.stderr}"
                )
            window_id = search.stdout.strip().splitlines()[-1]
            self.result["xdotool_window_id"] = window_id
            self.xdo = Xdo(self.env, self.display, window_id)
            self.xdo.focus()

            # 1) Estado inicial + snapshot JS (F10/F9) + foco/teclado/ratón/rueda reales.
            state1 = self.probe_state("inicial", tab_id=1)
            self.checks.check(
                "inicial: 1 pestaña, URL file:// y load Complete",
                state1["tab_count"] == 1
                and state1["tabs"][0]["url"] == local_a_url
                and state1["tabs"][0]["load"] == "Complete"
                and state1["address_active"] is False,
                state1["tabs"][0],
            )
            snap1 = self.probe_snapshot("inicial", 1)
            self.checks.check(
                "inicial: snapshot página A sin scroll ni input",
                snap1.get("page") == "A"
                and snap1.get("url") == local_a_url
                and snap1.get("input") == ""
                and snap1.get("scrollY") == 0
                and snap1.get("qCenter") is not None
                and snap1.get("btnCenter") is not None,
                snap1,
            )

            q_center = snap1["qCenter"]
            btn_center = snap1["btnCenter"]
            start = self.collector.index()
            self.xdo.click_at(q_center["x"], q_center["y"])
            self.xdo.type_text("hola", delay=50)
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT title tab=1 ")
                and "S1-A" in l
                and "input=hola" in l,
                6.0,
                "título input=hola",
            )
            start = self.collector.index()
            self.xdo.click_at(btn_center["x"], btn_center["y"])
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT title tab=1 ")
                and "S1-A" in l
                and "clicks=1" in l,
                5.0,
                "título clicks=1",
            )
            start = self.collector.index()
            self.xdo.wheel_down(count=5)
            wheel_title = self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT title tab=1 ")
                and "S1-A" in l
                and (m := re.search(r"scroll=(\d+)", l))
                and int(m.group(1)) > 0,
                6.0,
                "título scroll>0",
            )
            snap_input = self.probe_snapshot("tras_entrada_scroll", 1)
            self.checks.check(
                "entrada/ratón/rueda reales: input=hola, clicks=1 y scroll>0",
                snap_input.get("input") == "hola"
                and snap_input.get("clicks") == 1
                and snap_input.get("scrollY", 0) > 0,
                {"snapshot": snap_input, "wheel_title": wheel_title[1]},
            )

            # 2) Barra de dirección Ctrl+L → HTTP 127.0.0.1 (página B).
            self.xdo.key("ctrl+l")
            self.result["addr_open"] = True
            addr_ready = self.wait_between(
                0,
                lambda l: l == "S1_EVENT addr_ready",
                10.0,
                "addr_ready",
            )
            self.result["address_overlay_ready"] = True
            submit_start = self.clear_and_type_in_address(http_b_url)
            submit = self.wait_between(
                submit_start,
                lambda l: l.startswith("S1_EVENT addr_submit tab=1 ")
                and http_b_url in l,
                8.0,
                "addr_submit http B",
            )
            # Esperar nueva carga Complete de la pestaña 1 posterior al submit.
            self.wait_between(
                submit[2],
                lambda l: l == "S1_EVENT load tab=1 status=Complete",
                15.0,
                "load Complete HTTP B",
            )
            self.wait_between(
                submit[2],
                lambda l: l.startswith("S1_EVENT title tab=1 ")
                and "S1-B" in l,
                8.0,
                "título S1-B",
            )
            self.result["address_nav_seconds"] = round(time.monotonic() - start_monotonic, 3)
            snap_b = self.probe_snapshot("pagina_b_http", 1)
            state_b = self.probe_state("pagina_b_http", tab_id=1)
            self.checks.check(
                "Ctrl+L navega a HTTP 127.0.0.1/página B",
                snap_b.get("page") == "B"
                and snap_b.get("url") == http_b_url
                and snap_b.get("input") == ""
                and state_b["tabs"][0]["url"] == http_b_url
                and state_b["tabs"][0]["title"].startswith("S1-B"),
                {"snapshot": snap_b, "tab": state_b["tabs"][0]},
            )
            self.checks.check(
                "historial tras navegación: can_back=true, can_forward=false",
                state_b["tabs"][0]["can_back"] is True
                and state_b["tabs"][0]["can_forward"] is False,
                state_b["tabs"][0],
            )

            # 3) Atrás (Alt+Izq) → página A local; adelante (Alt+Der) → B HTTP.
            start = self.collector.index()
            self.xdo.key("alt+Left")
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT url tab=1 url=") and local_a_url in l,
                10.0,
                "URL local A tras atrás",
            )
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT history tab=1 current=0 "),
                10.0,
                "history current=0 tras atrás",
            )
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT title tab=1 ") and "S1-A" in l,
                8.0,
                "título S1-A tras atrás",
            )
            snap_back = self.probe_snapshot("tras_atras", 1)
            state_back = self.probe_state("tras_atras", tab_id=1)
            self.checks.check(
                "Alt+Izquierda vuelve a file:// página A",
                snap_back.get("page") == "A"
                and snap_back.get("url") == local_a_url
                and state_back["tabs"][0]["can_back"] is False
                and state_back["tabs"][0]["can_forward"] is True,
                {"snapshot": snap_back, "tab": state_back["tabs"][0]},
            )

            start = self.collector.index()
            self.xdo.key("alt+Right")
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT url tab=1 url=") and http_b_url in l,
                10.0,
                "URL HTTP B tras adelante",
            )
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT history tab=1 current=1 "),
                10.0,
                "history current=1 tras adelante",
            )
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT title tab=1 ") and "S1-B" in l,
                8.0,
                "título S1-B tras adelante",
            )
            snap_fwd = self.probe_snapshot("tras_adelante", 1)
            state_fwd = self.probe_state("tras_adelante", tab_id=1)
            self.checks.check(
                "Alt+Derecha avanza a HTTP página B",
                snap_fwd.get("page") == "B"
                and snap_fwd.get("url") == http_b_url
                and state_fwd["tabs"][0]["can_back"] is True
                and state_fwd["tabs"][0]["can_forward"] is False,
                {"snapshot": snap_fwd, "tab": state_fwd["tabs"][0]},
            )

            # 4) Recarga Ctrl+R: modificar input, recargar y ver reset.
            q_b = snap_fwd["qCenter"]
            start = self.collector.index()
            self.xdo.click_at(q_b["x"], q_b["y"])
            self.xdo.type_text("xyz", delay=50)
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT title tab=1 ")
                and "S1-B" in l
                and "input=xyz" in l,
                6.0,
                "título B input=xyz",
            )
            reload_start = self.collector.index()
            self.xdo.key("ctrl+r")
            self.wait_between(
                reload_start,
                lambda l: l == "S1_EVENT reload tab=1 url=" + http_b_url,
                5.0,
                "evento reload",
            )
            self.wait_between(
                reload_start,
                lambda l: l == "S1_EVENT load tab=1 status=Complete",
                12.0,
                "load Complete tras recarga",
            )
            self.wait_between(
                reload_start,
                lambda l: l.startswith("S1_EVENT title tab=1 ")
                and "S1-B scroll=0 input= clicks=0" in l,
                8.0,
                "título B reseteado tras recarga",
            )
            snap_reload = self.probe_snapshot("tras_recarga", 1)
            self.checks.check(
                "Ctrl+R recarga página B y resetea input/estado",
                snap_reload.get("page") == "B"
                and snap_reload.get("url") == http_b_url
                and snap_reload.get("input") == ""
                and snap_reload.get("clicks") == 0,
                snap_reload,
            )

            # 5) Cancelar barra de dirección con Escape.
            start = self.collector.index()
            self.xdo.key("ctrl+l")
            self.wait_between(
                start, lambda l: l == "S1_EVENT addr_ready", 10.0, "addr_ready cancel"
            )
            self.xdo.key("Escape")
            self.wait_between(
                start,
                lambda l: l == "S1_EVENT addr_cancel tab=1",
                6.0,
                "addr_cancel",
            )
            state_cancel = self.probe_state("tras_cancelar_direccion", tab_id=1)
            self.checks.check(
                "Escape cancela dirección y vuelve a página B",
                state_cancel["address_active"] is False
                and state_cancel["tabs"][0]["url"] == http_b_url
                and state_cancel["tabs"][0]["title"].startswith("S1-B"),
                state_cancel,
            )

            # 6) Ctrl+T → pestaña 2 con página interna data: nueva pestaña.
            start = self.collector.index()
            self.xdo.key("ctrl+t")
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT tab_new id=2 ") and "url=data:" in l,
                6.0,
                "tab_new id=2 data:",
            )
            self.wait_between(
                start,
                lambda l: l == "S1_EVENT load tab=2 status=Complete",
                10.0,
                "load Complete nueva pestaña data:",
            )
            self.wait_between(
                start,
                lambda l: l == "S1_EVENT title tab=2 Nueva pestaña S1",
                8.0,
                "título nueva pestaña",
            )
            snap_tab2 = self.probe_snapshot("pestana2_data", 2)
            state_tab2 = self.probe_state("pestana2_data", tab_id=2)
            self.checks.check(
                "Ctrl+T abre pestaña 2 interna data: (Nueva pestaña S1)",
                snap_tab2.get("page") == "newtab"
                and state_tab2["tab_count"] == 2
                and state_tab2["tabs"][1]["id"] == 2
                and state_tab2["tabs"][1]["url"].startswith("data:")
                and state_tab2["tabs"][1]["title"] == "Nueva pestaña S1"
                and state_tab2["tabs"][1]["load"] == "Complete",
                {"snapshot": snap_tab2, "tabs": state_tab2["tabs"]},
            )

            # 7) Ctrl+T → pestaña 3 data:; barra de dirección con ruta local -> B.
            start = self.collector.index()
            self.xdo.key("ctrl+t")
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT tab_new id=3 ") and "url=data:" in l,
                6.0,
                "tab_new id=3 data:",
            )
            self.wait_between(
                start,
                lambda l: l == "S1_EVENT load tab=3 status=Complete",
                10.0,
                "load Complete pestaña 3 data:",
            )
            self.wait_between(
                start,
                lambda l: l == "S1_EVENT title tab=3 Nueva pestaña S1",
                8.0,
                "título pestaña 3",
            )
            start = self.collector.index()
            self.xdo.key("ctrl+l")
            self.wait_between(
                start, lambda l: l == "S1_EVENT addr_ready", 10.0, "addr_ready tab3"
            )
            submit3_start = self.clear_and_type_in_address(str(local_b))
            self.wait_between(
                submit3_start,
                lambda l: l.startswith("S1_EVENT addr_submit tab=3 ")
                and local_b_url in l,
                8.0,
                "addr_submit ruta local B",
            )
            self.wait_between(
                submit3_start,
                lambda l: l == "S1_EVENT load tab=3 status=Complete",
                15.0,
                "load Complete local B tab3",
            )
            self.wait_between(
                submit3_start,
                lambda l: l.startswith("S1_EVENT title tab=3 ") and "S1-B" in l,
                8.0,
                "título S1-B tab3",
            )
            snap_tab3 = self.probe_snapshot("pestana3_local_b", 3)
            state_three = self.probe_state("tres_pestanas", tab_id=3)
            urls = {tab["id"]: tab["url"] for tab in state_three["tabs"]}
            self.checks.check(
                "3 pestañas vivas simultáneas (HTTP B, data:, file:// B)",
                state_three["tab_count"] == 3
                and urls.get(1) == http_b_url
                and urls.get(2, "").startswith("data:")
                and urls.get(3) == local_b_url
                and all(tab["load"] == "Complete" for tab in state_three["tabs"])
                and snap_tab3.get("page") == "B"
                and snap_tab3.get("url") == local_b_url,
                {"state": state_three, "snapshot": snap_tab3},
            )

            # 8) Cambio de pestañas con Ctrl+Tab / Ctrl+Shift+Tab / Ctrl+2.
            start = self.collector.index()
            self.xdo.key("ctrl+Tab")
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT tab_switch ")
                and "from=3" in l
                and "to=1" in l,
                6.0,
                "tab_switch 3->1",
            )
            state_sw1 = self.probe_state("switch_3_a_1", tab_id=1)
            self.checks.check(
                "Ctrl+Tab desde 3 vuelve a 1 (HTTP B)",
                state_sw1["active_id"] == 1
                and state_sw1["tabs"][0]["url"] == http_b_url
                and state_sw1["tab_count"] == 3,
                state_sw1,
            )

            start = self.collector.index()
            self.xdo.key("ctrl+shift+Tab")
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT tab_switch ")
                and "from=1" in l
                and "to=3" in l,
                6.0,
                "tab_switch 1->3",
            )
            state_sw2 = self.probe_state("switch_1_a_3", tab_id=3)
            self.checks.check(
                "Ctrl+Shift+Tab desde 1 vuelve a 3 (file:// B)",
                state_sw2["active_id"] == 3
                and state_sw2["tabs"][2]["url"] == local_b_url,
                state_sw2,
            )

            # Foco/teclado reales en la pestaña recién activada tras el cambio.
            q_tab3 = snap_tab3["qCenter"]
            start = self.collector.index()
            self.xdo.click_at(q_tab3["x"], q_tab3["y"])
            self.xdo.type_text("foco", delay=50)
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT title tab=3 ")
                and "S1-B" in l
                and "input=foco" in l,
                6.0,
                "título tab3 input=foco tras cambio",
            )
            snap_focus3 = self.probe_snapshot("foco_tras_switch_tab3", 3)
            tab1_got_foco = any(
                line.startswith("S1_EVENT title tab=1 ") and "input=foco" in line
                for _, line in self.collector.snapshot()
            )
            self.checks.check(
                "foco/teclado llega a la pestaña activa tras cambiar (tab 3 input=foco)",
                snap_focus3.get("input") == "foco"
                and snap_focus3.get("page") == "B"
                and not tab1_got_foco,
                {"snapshot": snap_focus3, "tab1_lo_recibio": tab1_got_foco},
            )

            start = self.collector.index()
            self.xdo.key("ctrl+2")
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT tab_switch ")
                and "from=3" in l
                and "to=2" in l,
                6.0,
                "tab_switch 3->2 (Ctrl+2)",
            )
            state_sw3 = self.probe_state("switch_ctrl_2", tab_id=2)
            self.checks.check(
                "Ctrl+2 selecciona pestaña 2 (data:)",
                state_sw3["active_id"] == 2
                and state_sw3["tabs"][1]["url"].startswith("data:")
                and state_sw3["tabs"][1]["title"] == "Nueva pestaña S1",
                state_sw3,
            )

            # 9) Cerrar pestaña activa (Ctrl+W).
            start = self.collector.index()
            self.xdo.key("ctrl+w")
            self.wait_between(
                start,
                lambda l: l == "S1_EVENT tab_close id=2 remaining=2 reason=ctrl_w",
                6.0,
                "tab_close id=2",
            )
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT tab_switch ")
                and "to=3" in l
                and "reason=close_tab" in l,
                6.0,
                "tab_switch a 3 tras cerrar 2",
            )
            state_after_close = self.probe_state("tras_cerrar_pestana_2", tab_id=3)
            self.checks.check(
                "Ctrl+W cierra pestaña 2 y activa 3; quedan 2",
                state_after_close["tab_count"] == 2
                and [tab["id"] for tab in state_after_close["tabs"]] == [1, 3]
                and state_after_close["active_id"] == 3
                and state_after_close["tabs"][1]["url"] == local_b_url,
                state_after_close,
            )

            start = self.collector.index()
            self.xdo.key("ctrl+w")
            self.wait_between(
                start,
                lambda l: l == "S1_EVENT tab_close id=3 remaining=1 reason=ctrl_w",
                6.0,
                "tab_close id=3",
            )
            self.wait_between(
                start,
                lambda l: l.startswith("S1_EVENT tab_switch ")
                and "to=1" in l
                and "reason=close_tab" in l,
                6.0,
                "tab_switch a 1 tras cerrar 3",
            )
            state_one_left = self.probe_state("queda_pestana_1", tab_id=1)
            self.checks.check(
                "segundo Ctrl+W deja solo pestaña 1 (HTTP B)",
                state_one_left["tab_count"] == 1
                and state_one_left["active_id"] == 1
                and state_one_left["tabs"][0]["url"] == http_b_url
                and state_one_left["tabs"][0]["title"].startswith("S1-B"),
                state_one_left,
            )

            # 10) Salida limpia: Ctrl+Q o cerrar la última pestaña con Ctrl+W.
            if self.exit_mode == "ctrl_q":
                start = self.collector.index()
                self.xdo.key("ctrl+q")
                self.wait_between(
                    start,
                    lambda l: l == "S1_EVENT shortcut key=ctrl+q",
                    5.0,
                    "shortcut ctrl+q",
                )
            else:
                start = self.collector.index()
                self.xdo.key("ctrl+w")
                self.wait_between(
                    start,
                    lambda l: l == "S1_EVENT tab_close id=1 remaining=0 reason=ctrl_w",
                    6.0,
                    "tab_close última",
                )
                self.wait_between(
                    start,
                    lambda l: l == "S1_EVENT tabs_empty exit=true",
                    5.0,
                    "tabs_empty exit",
                )

            try:
                self.shell.wait(timeout=12.0)
                self.result["exit_code"] = self.shell.returncode
            except subprocess.TimeoutExpired:
                self.result["exit_code"] = None
                self.checks.check("salida del proceso en <=12 s", False, "timeout")
                terminate_group(self.shell)

            self.checks.check(
                "código de salida 0",
                self.result.get("exit_code") == 0,
                {"exit_code": self.result.get("exit_code")},
            )
            time.sleep(0.3)
            self.result["orphans"] = find_orphans()
            self.checks.check(
                "sin procesos hijos/huérfanos de servo-s1-shell",
                len(self.result["orphans"]) == 0,
                self.result["orphans"],
            )
            self.result["xdotool_calls"] = len(self.xdo.calls)
            self.result["xdotool_sample"] = self.xdo.calls[:8]
            self.result["probes"] = self.probes
            self.result["checks"] = self.checks.items
            self.result["addr_ready_line"] = addr_ready[1]
            self.result["ok"] = self.checks.ok and not collect_events(self.collector)["crashes"]
        except Exception as exc:  # noqa: BLE001
            self.result["error"] = f"{type(exc).__name__}: {exc}"
            self.result["checks"] = self.checks.items
            self.result["probes"] = self.probes
            self.result["ok"] = False
            if self.xdo is not None:
                self.result["xdotool_calls"] = len(self.xdo.calls)
            if self.shell is not None:
                try:
                    self.shell.wait(timeout=1.0)
                    self.result["exit_code"] = self.shell.returncode
                except subprocess.TimeoutExpired:
                    self.result["exit_code"] = None
        finally:
            if self.collector is not None:
                time.sleep(0.2)
                log_text = self.collector.text()
                (self.out_dir / f"{self.name}.log").write_text(
                    log_text + "\n", encoding="utf-8"
                )
                self.result["log_file"] = str(self.out_dir / f"{self.name}.log")
                events = collect_events(self.collector)
                self.result["events"] = {
                    "title_count": len(events["titles"]),
                    "load_count": len(events["loads"]),
                    "url_count": len(events["urls"]),
                    "history_count": len(events["histories"]),
                    "eval_count": len(events["evals"]),
                    "state_count": len(events["states"]),
                    "console_count": len(events["consoles"]),
                    "errors": events["errors"],
                    "panics": events["panics"],
                    "crashes": events["crashes"],
                }
                if events["panics"] or events["errors"]:
                    self.checks.check(
                        "log sin S1_ERROR/S1_WARN/panics",
                        False,
                        {"errors": events["errors"][:5], "panics": events["panics"][:5]},
                    )
                    self.result["checks"] = self.checks.items
                    self.result["ok"] = False
            terminate_group(self.shell, grace=3.0)
            if self.http_server is not None:
                self.http_server.shutdown()
                self.http_server.server_close()
            terminate_group(self.xvfb, grace=2.0)
            shutil.rmtree(self.tempdir, ignore_errors=True)
            final_orphans = find_orphans()
            if final_orphans:
                self.result["orphans_after_cleanup"] = final_orphans
                self.checks.check(
                    "sin huérfanos tras limpiar Xvfb/shell",
                    False,
                    final_orphans,
                )
                self.result["checks"] = self.checks.items
                self.result["ok"] = False
            if "started_wall" in self.result:
                self.result["elapsed_seconds"] = round(
                    time.time() - self.result["started_wall"], 3
                )
        return self.result


def run_measure(name, tabs, multiprocess, out_dir, measure_seconds, hold_seconds):
    tempdir, env = new_env(name)
    display = pick_display(140)
    env["DISPLAY"] = display
    xvfb = None
    server = None
    shell = None
    collector = None
    result = {
        "scenario": name,
        "mode": "measure",
        "display": display,
        "tabs_requested": tabs,
        "multiprocess": multiprocess,
        "ok": False,
    }
    try:
        xvfb = start_xvfb(env, display)
        server, _port = start_http_server()  # mantener paridad de entorno con S0
        url = (PAGES / "s1-page-a.html").resolve().as_uri()
        cmd = [
            str(BIN),
            "--width",
            "1024",
            "--height",
            "768",
            "--tabs",
            str(tabs),
            "--post-load-js",
            SNAPSHOT_JS,
            "--exit-after-seconds",
            str(hold_seconds),
            url,
        ]
        if multiprocess:
            cmd.insert(-1, "--multiprocess")
        result["command"] = cmd
        result["url"] = url

        start_monotonic = time.monotonic()
        start_wall = time.time()
        shell = subprocess.Popen(
            cmd,
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            encoding="utf-8",
            errors="replace",
            bufsize=1,
            start_new_session=True,
        )
        result["pid"] = shell.pid
        result["started_wall"] = start_wall
        collector = LineCollector(shell.stdout)

        found_window = wait_for_line(
            collector, lambda l: "S1_EVENT window_ready" in l, 15.0
        )
        result["window_ready_seconds"] = (
            round(found_window[0] - start_monotonic, 3) if found_window else None
        )
        if not found_window:
            raise RuntimeError("no llegó S1_EVENT window_ready en 15 s")

        loaded = {}
        deadline = time.monotonic() + 25.0
        while time.monotonic() < deadline and len(loaded) < tabs:
            for ts, line in collector.snapshot():
                if line.startswith("S1_EVENT load tab=") and line.endswith(
                    " status=Complete"
                ):
                    tab_id = int(line.split("tab=", 1)[1].split(" ", 1)[0])
                    if tab_id not in loaded:
                        loaded[tab_id] = round(ts - start_monotonic, 3)
            time.sleep(0.05)
        result["load_complete_seconds_by_tab"] = loaded
        result["load_complete_seconds"] = (
            max(loaded.values()) if loaded else None
        )
        if len(loaded) < tabs:
            raise RuntimeError(
                f"solo {len(loaded)}/{tabs} pestañas llegaron a load Complete: {loaded}"
            )

        # Esperar a que el arranque asiente y medir igual que S0: 2 s + ventana de 4 s.
        time.sleep(2.0)
        json_path = out_dir / f"{name}.metrics.json"
        measure_cmd = [
            sys.executable,
            str(MEASURE),
            "--pid",
            str(shell.pid),
            "--interval",
            str(measure_seconds),
            "--json-out",
            str(json_path),
        ]
        measure_proc = subprocess.run(
            measure_cmd,
            capture_output=True,
            text=True,
            timeout=measure_seconds + 25,
        )
        if measure_proc.returncode != 0:
            raise RuntimeError(
                f"measure.py falló rc={measure_proc.returncode}: {measure_proc.stderr}"
            )
        metrics = json.loads(measure_proc.stdout)
        metrics["json_file"] = str(json_path)
        result["metrics"] = metrics
        result["measure_seconds"] = measure_seconds

        try:
            shell.wait(timeout=hold_seconds + 10.0)
            result["exit_code"] = shell.returncode
        except subprocess.TimeoutExpired:
            result["exit_code"] = None
            result["error"] = "el shell no salió con --exit-after-seconds"
            terminate_group(shell)
        result["ok"] = (
            result.get("exit_code") == 0
            and metrics.get("pss_mib", 0) > 0
            and len(loaded) >= tabs
        )
    except Exception as exc:  # noqa: BLE001
        result["error"] = f"{type(exc).__name__}: {exc}"
        result["ok"] = False
        if shell is not None and shell.poll() is None:
            try:
                shell.wait(timeout=1.0)
                result["exit_code"] = shell.returncode
            except subprocess.TimeoutExpired:
                result["exit_code"] = None
    finally:
        if collector is not None:
            time.sleep(0.2)
            (out_dir / f"{name}.log").write_text(
                collector.text() + "\n", encoding="utf-8"
            )
            result["log_file"] = str(out_dir / f"{name}.log")
            events = collect_events(collector)
            result["errors"] = events["errors"]
            result["panics"] = events["panics"]
            result["crashes"] = events["crashes"]
            if events["errors"] or events["panics"] or events["crashes"]:
                result["ok"] = False
        terminate_group(shell, grace=3.0)
        if server is not None:
            server.shutdown()
            server.server_close()
        terminate_group(xvfb, grace=2.0)
        shutil.rmtree(tempdir, ignore_errors=True)
        result["orphans"] = find_orphans()
        if result["orphans"]:
            result["ok"] = False
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--scenario",
        choices=[
            "all",
            "nav",
            "nav-mp",
            "measure-1",
            "measure-3",
            "measure-1-mp",
            "measure-3-mp",
        ],
        default="all",
    )
    parser.add_argument("--measure-seconds", type=float, default=4.0)
    parser.add_argument("--hold-seconds", type=int, default=12)
    parser.add_argument("--out-dir", type=Path, default=DEFAULT_OUT)
    args = parser.parse_args()

    if not BIN.exists():
        print(f"ERROR: no existe {BIN}; ejecuta antes scripts/build.sh", file=sys.stderr)
        return 2
    if shutil.which("Xvfb") is None or shutil.which("xdotool") is None:
        print("ERROR: faltan Xvfb o xdotool", file=sys.stderr)
        return 2
    args.out_dir.mkdir(parents=True, exist_ok=True)

    wanted = (
        ["nav", "nav-mp", "measure-1", "measure-3", "measure-1-mp", "measure-3-mp"]
        if args.scenario == "all"
        else [args.scenario]
    )
    results = []
    for scenario in wanted:
        print(f"== ejecutando escenario {scenario} ==", file=sys.stderr, flush=True)
        if scenario == "nav":
            result = NavSession("nav", False, args.out_dir, "ctrl_q").run()
        elif scenario == "nav-mp":
            result = NavSession("nav-mp", True, args.out_dir, "last_ctrl_w").run()
        else:
            multiprocess = scenario.endswith("-mp")
            tabs = 1 if scenario.startswith("measure-1") else 3
            result = run_measure(
                scenario,
                tabs,
                multiprocess,
                args.out_dir,
                args.measure_seconds,
                args.hold_seconds,
            )
        if result.get("checks"):
            result["failed_checks"] = [
                item["name"] for item in result["checks"] if not item.get("ok")
            ]
        results.append(result)
        out_path = args.out_dir / f"{scenario}.result.json"
        out_path.write_text(
            json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
        # Resumen compacto por stdout.
        compact = {
            key: result.get(key)
            for key in (
                "scenario",
                "ok",
                "exit_code",
                "window_ready_seconds",
                "load_complete_seconds",
                "error",
            )
            if key in result
        }
        if "metrics" in result:
            compact["metrics"] = {
                key: result["metrics"].get(key)
                for key in (
                    "process_count",
                    "thread_count",
                    "pss_mib",
                    "rss_mib",
                    "private_mib",
                    "cpu_pct_one_core",
                )
            }
        if result.get("failed_checks"):
            compact["failed_checks"] = result["failed_checks"]
        print(json.dumps(compact, ensure_ascii=False))

    summary = {
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "binary": str(BIN),
        "target_dir": str(TARGET_DIR),
        "scenarios": results,
    }
    (args.out_dir / "_summary.json").write_text(
        json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    failed = [item["scenario"] for item in results if not item.get("ok")]
    if failed:
        print(f"ESCENARIOS FALLIDOS: {failed}", file=sys.stderr)
        for item in results:
            if not item.get("ok"):
                failed_checks = [
                    c["name"] for c in item.get("checks", []) if not c.get("ok")
                ]
                if failed_checks:
                    print(
                        f"  {item['scenario']}: {failed_checks}",
                        file=sys.stderr,
                    )
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
