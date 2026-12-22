#!/usr/bin/env python3
"""Smoke S2b de Servo con el núcleo ampliado jupiter-core en Xvfb aislado.

Escenarios:
- s2b:      flujo completo monoproceso:
            1) arranque sin URL -> jupiter://newtab con newtab::render_page
               (marca RUST · SERVO, tema/acento/buscador de core);
            2) Ctrl+L -> jupiter://settings con settings::render_page y clics
               reales en enlaces de acento/fondo/buscador (con scroll de rueda
               cuando hace falta) -> apply_query_to + config::save -> config.txt
               y recarga/F5 con los valores nuevos;
            3) Ctrl+T -> newtab con config nueva; file:// fixture A (tab 2);
               HTTP local B y C (tab 3) -> history::record/update_title ->
               jupiter://history y history.txt reales;
            4) Ctrl+D en HTTP C -> bookmarks::toggle -> jupiter://bookmarks,
               quitar, comprobar vacío, volver a añadir y persistir bookmarks.txt;
            5) jupiter://games, jupiter://downloads y jupiter://palette (tabs
               como TabItem; clic real en acción Historial), Ctrl+2 y estado de
               3 pestañas; Ctrl+Q -> session.txt (solo file/http);
            6) reinicio --restore-session: 2 pestañas y activa restauradas,
               configuración/historial/marcadores persistidos en newtab/settings/
               history/bookmarks; Ctrl+Q limpio y 0 huérfanos.
- s2b-mp:   mismo flujo con --multiprocess.
- measure-newtab / measure-newtab-mp: 1 pestaña jupiter://newtab (core) en
            reposo, 2 repeticiones independientes (2 s espera + 4 s de medida
            PSS/RSS/privada/CPU con scripts/measure.py; salida natural).

Aislamiento: Xvfb en display libre, HOME/XDG bajo /tmp/opencode/s2b-home,
marcador JUPITER_S2B_TEST=1 en el entorno de todos los procesos del test.
La limpieza solo mata grupos de procesos propios (start_new_session) y solo
considera huérfanos procesos con marcador + ejecutable servo-s2-shell.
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
TARGET_DIR = Path(os.environ.get("S2_TARGET_DIR", str(ROOT / "target"))).resolve()
BIN = TARGET_DIR / "release" / "servo-s2-shell"
PAGES = ROOT / "pages"
MEASURE = ROOT / "scripts" / "measure.py"
DEFAULT_OUT = ROOT / "results-s2b"
S2_HOME_BASE = Path("/tmp/opencode/s2b-home")
TEST_MARKER = b"JUPITER_S2B_TEST=1"
WINDOW_TITLE = "Jupiter Servo S2"
GOOGLE_URL = "https://www.google.com/search?q="
DDG_URL = "https://duckduckgo.com/?q="
BING_URL = "https://www.bing.com/search?q="
VIEW_W = 1024
VIEW_H = 768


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


def pick_display(start=87):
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


def _proc_has_marker(pid):
    try:
        raw = Path(f"/proc/{pid}/environ").read_bytes()
    except OSError:
        return False
    return TEST_MARKER in raw.split(b"\0")


def find_orphans():
    """Solo procesos con marcador JUPITER_S2B_TEST=1 y ejecutable servo-s2-shell."""
    orphans = []
    own = os.getpid()
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        pid = int(name)
        if pid == own or not _proc_has_marker(pid):
            continue
        try:
            raw = Path(f"/proc/{pid}/cmdline").read_bytes()
        except OSError:
            continue
        argv = [part.decode("utf-8", "replace") for part in raw.split(b"\0") if part]
        if not argv:
            continue
        is_bin = Path(argv[0]).name == BIN.name
        try:
            exe = os.readlink(f"/proc/{pid}/exe")
            is_bin = is_bin or Path(exe).name == BIN.name
        except OSError:
            pass
        if not is_bin:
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
        orphans.append({"pid": pid, "cmdline": " ".join(argv), "state": state})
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
        self.calls.append(
            {
                "args": ["xdotool", *args],
                "rc": result.returncode,
                "stdout": result.stdout.strip(),
                "stderr": result.stderr.strip(),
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

    def key_repeat(self, key, repeat, delay=5):
        rc, _out, err = self.run(
            ["key", "--repeat", str(repeat), "--delay", str(delay), key]
        )
        if rc != 0:
            raise RuntimeError(f"xdotool key --repeat {key} falló (rc={rc}): {err}")

    def type_text(self, text, delay=25):
        rc, _out, err = self.run(["type", "--delay", str(delay), text], timeout=20)
        if rc != 0:
            self.focus()
            rc, _out, err = self.run(["type", "--delay", str(delay), text], timeout=20)
        if rc != 0:
            raise RuntimeError(f"xdotool type falló (rc={rc}): {err}")

    def move(self, x, y):
        rc, _out, err = self.run(
            ["mousemove", "--window", self.window_id, str(x), str(y)]
        )
        if rc != 0:
            raise RuntimeError(f"xdotool mousemove falló (rc={rc}): {err}")

    def click_at(self, x, y, button=1):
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

    def wheel(self, up=False, count=3, x=500, y=400):
        self.move(x, y)
        button = "4" if up else "5"
        rc, _out, err = self.run(
            ["click", "--repeat", str(count), "--delay", "25", button]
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


def new_temp_dir(prefix):
    S2_HOME_BASE.mkdir(parents=True, exist_ok=True)
    tempdir = Path(tempfile.mkdtemp(prefix=f"{prefix}-", dir=str(S2_HOME_BASE)))
    home = tempdir / "home"
    xdg_runtime = tempdir / "runtime"
    for sub in (
        home,
        xdg_runtime,
        tempdir / "config",
        tempdir / "cache",
        tempdir / "data",
    ):
        sub.mkdir(parents=True, exist_ok=True)
    os.chmod(xdg_runtime, 0o700)
    env = os.environ.copy()
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("DISPLAY", None)
    env.update(
        {
            "HOME": str(home),
            "XDG_CONFIG_HOME": str(tempdir / "config"),
            "XDG_CACHE_HOME": str(tempdir / "cache"),
            "XDG_DATA_HOME": str(tempdir / "data"),
            "XDG_RUNTIME_DIR": str(xdg_runtime),
            "LIBGL_ALWAYS_SOFTWARE": "1",
            "RUST_BACKTRACE": "1",
            "JUPITER_S2B_TEST": "1",
        }
    )
    return tempdir, env


def data_file(env, name):
    return Path(env["XDG_DATA_HOME"]) / "JupiterRust" / name


def read_kv(path):
    values = {}
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, value = line.split("=", 1)
        values[key.strip()] = value.strip()
    return values


class Run:
    def __init__(self, label, env, display, args, out_dir):
        self.label = label
        self.env = env
        self.display = display
        self.args = args
        self.out_dir = out_dir
        self.shell = None
        self.collector = None
        self.xdo = None
        self.command = [str(BIN), *args]
        self.started_monotonic = None
        self.started_wall = None
        self.window_id = None
        self.probes = []

    def start(self, window_timeout=20.0):
        self.started_monotonic = time.monotonic()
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
        found = self.wait(
            lambda line: "S2_EVENT window_ready" in line,
            window_timeout,
            "S2_EVENT window_ready",
            0,
        )
        search = subprocess.run(
            ["xdotool", "search", "--name", WINDOW_TITLE],
            env=self.env,
            capture_output=True,
            text=True,
            timeout=5,
        )
        if search.returncode != 0 or not search.stdout.strip():
            raise RuntimeError(
                f"no se encontró la ventana {WINDOW_TITLE}: rc={search.returncode} err={search.stderr}"
            )
        self.window_id = search.stdout.strip().splitlines()[-1]
        self.xdo = Xdo(self.env, self.display, self.window_id)
        self.xdo.focus()
        return time.monotonic() - self.started_monotonic, found

    def wait(self, predicate, timeout, description, start=0):
        found = wait_for_line(self.collector, predicate, timeout, start)
        if not found:
            raise RuntimeError(f"timeout esperando {description} ({self.label})")
        return found

    def wait_load(self, tab_id, timeout=25.0, start=0):
        line = f"S2_EVENT load tab={tab_id} status=Complete"
        return self.wait(lambda line_: line_ == line, timeout, f"load Complete tab={tab_id}", start)

    def wait_title(self, tab_id, contains, timeout=10.0, start=0):
        return self.wait(
            lambda line: line.startswith(f"S2_EVENT title tab={tab_id} ") and contains in line,
            timeout,
            f"título tab={tab_id} contiene {contains!r}",
            start,
        )

    def snapshot(self, label, tab_id=None, timeout=8.0):
        start = self.collector.index()
        self.xdo.key("F9")
        if tab_id is None:
            predicate = lambda line: line.startswith("S2_EVAL tab=") and " snapshot " in line
        else:
            prefix = f"S2_EVAL tab={tab_id} snapshot "
            predicate = lambda line: line.startswith(prefix)
        found = self.wait(predicate, timeout, f"S2_EVAL snapshot {label}", start)
        payload = found[1].split(" snapshot ", 1)[1]
        value = json.loads(payload)
        self.probes.append({"label": label, "kind": "snapshot", "value": value})
        return value

    def state(self, label, timeout=6.0):
        start = self.collector.index()
        self.xdo.key("F10")
        found = self.wait(
            lambda line: line.startswith("S2_STATE "), timeout, "S2_STATE", start
        )
        value = json.loads(found[1].split(" ", 1)[1])
        self.probes.append({"label": label, "kind": "state", "value": value})
        return value

    def navigate_address(self, text):
        start = self.collector.index()
        self.xdo.key("ctrl+l")
        self.wait(lambda line: line == "S2_EVENT addr_ready", 10.0, "addr_ready", start)
        self.xdo.key("ctrl+a")
        self.xdo.key_repeat("BackSpace", max(120, len(text) + 24), 3)
        self.xdo.type_text(text, delay=25)
        submit_start = self.collector.index()
        self.xdo.key("Return")
        found = self.wait(
            lambda line: line.startswith("S2_EVENT addr_submit ") and text in line,
            10.0,
            f"addr_submit {text}",
            submit_start,
        )
        match = re.search(r"addr_submit tab=(\d+)", found[1])
        if not match:
            raise RuntimeError(f"addr_submit sin tab: {found[1]}")
        return int(match.group(1)), found[2]

    def scroll_to_top(self):
        self.xdo.wheel(up=True, count=28, x=500, y=400)
        time.sleep(0.12)

    def click_link(
        self,
        label,
        href_part=None,
        text_part=None,
        tab_id=None,
        max_scrolls=24,
    ):
        self.scroll_to_top()
        for _ in range(max_scrolls):
            snap = self.snapshot(label, tab_id=tab_id)
            for link in snap.get("links", []):
                href_ok = href_part is None or href_part in link.get("href", "")
                text_ok = text_part is None or text_part in link.get("text", "")
                visible = (
                    3 <= link.get("x", -1) <= VIEW_W - 3
                    and 3 <= link.get("y", -1) <= VIEW_H - 3
                )
                if href_ok and text_ok and visible:
                    click_index = self.collector.index()
                    self.xdo.click_at(link["x"], link["y"])
                    return snap, link, click_index
            self.xdo.wheel(up=False, count=2, x=500, y=400)
            time.sleep(0.12)
        raise RuntimeError(
            f"no se encontró enlace visible href_part={href_part!r} text_part={text_part!r} ({label})"
        )

    def exit_ctrl_q(self, timeout=12.0):
        start = self.collector.index()
        try:
            self.xdo.key("ctrl+q")
        except RuntimeError:
            pass
        try:
            self.wait(
                lambda line: line == "S2_EVENT shortcut key=ctrl+q",
                4.0,
                "ctrl+q",
                start,
            )
        except RuntimeError:
            pass
        try:
            self.shell.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            terminate_group(self.shell)
            return None
        return self.shell.returncode

    def cleanup(self):
        terminate_group(self.shell, grace=3.0)


def collect_events(collector):
    lines = [line for _, line in collector.snapshot()]
    return {
        "titles": [line for line in lines if line.startswith("S2_EVENT title ")],
        "loads": [line for line in lines if line.startswith("S2_EVENT load ")],
        "urls": [line for line in lines if line.startswith("S2_EVENT url ")],
        "histories": [line for line in lines if line.startswith("S2_EVENT history ")],
        "history_records": [
            line for line in lines if line.startswith("S2_EVENT history_record ")
        ],
        "history_titles": [
            line for line in lines if line.startswith("S2_EVENT history_title ")
        ],
        "bookmark_toggles": [
            line for line in lines if line.startswith("S2_EVENT bookmark_toggle ")
        ],
        "navigates": [line for line in lines if line.startswith("S2_EVENT navigate ")],
        "evals": [line for line in lines if line.startswith("S2_EVAL ")],
        "states": [line for line in lines if line.startswith("S2_STATE ")],
        "consoles": [line for line in lines if line.startswith("S2_CONSOLE ")],
        "config_saved": [
            line for line in lines if line.startswith("S2_EVENT config_saved ")
        ],
        "jupiter_pages": [
            line for line in lines if line.startswith("S2_EVENT jupiter_page ")
        ],
        "session_saved": [
            line for line in lines if line.startswith("S2_EVENT session_saved ")
        ],
        "session_restore": [
            line for line in lines if line.startswith("S2_EVENT session_restore ")
        ],
        "session_missing": [
            line for line in lines if line.startswith("S2_EVENT session_missing ")
        ],
        "config_loaded": [
            line for line in lines if line.startswith("S2_EVENT config_loaded ")
        ],
        "errors": [
            line
            for line in lines
            if line.startswith("S2_ERROR") or line.startswith("S2_WARN")
        ],
        "panics": [
            line
            for line in lines
            if "panicked at" in line or (line.startswith("thread '") and "panicked" in line)
        ],
        "crashes": [line for line in lines if line.startswith("S2_EVENT crash ")],
    }


def finalize_logs(result, runs, out_dir, prefix, checks):
    combined_errors = []
    combined_panics = []
    combined_crashes = []
    events_summary = []
    for run in runs:
        if run.collector is None:
            continue
        time.sleep(0.15)
        log_path = out_dir / f"{prefix}.{run.label}.log"
        log_path.write_text(run.collector.text() + "\n", encoding="utf-8")
        events = collect_events(run.collector)
        events_summary.append(
            {
                "run": run.label,
                "command": run.command,
                "pid": run.shell.pid if run.shell else None,
                "log_file": str(log_path),
                "title_count": len(events["titles"]),
                "load_count": len(events["loads"]),
                "url_count": len(events["urls"]),
                "history_count": len(events["histories"]),
                "history_records": events["history_records"],
                "bookmark_toggles": events["bookmark_toggles"],
                "eval_count": len(events["evals"]),
                "state_count": len(events["states"]),
                "config_saved": events["config_saved"],
                "jupiter_pages": events["jupiter_pages"],
                "session_saved": events["session_saved"],
                "session_restore": events["session_restore"],
                "session_missing": events["session_missing"],
                "config_loaded": events["config_loaded"],
                "console_count": len(events["consoles"]),
                "errors": events["errors"],
                "panics": events["panics"],
                "crashes": events["crashes"],
            }
        )
        combined_errors.extend(events["errors"])
        combined_panics.extend(events["panics"])
        combined_crashes.extend(events["crashes"])
    result["runs"] = events_summary
    result["probes"] = [probe for run in runs for probe in run.probes]
    result["xdotool_calls"] = sum(
        len(run.xdo.calls) for run in runs if run.xdo is not None
    )
    result["xdotool_sample"] = [
        call for run in runs if run.xdo is not None for call in run.xdo.calls[:4]
    ]
    checks.check(
        "logs sin S2_ERROR/S2_WARN/panics/crashes",
        not combined_errors and not combined_panics and not combined_crashes,
        {
            "errors": combined_errors[:6],
            "panics": combined_panics[:5],
            "crashes": combined_crashes[:5],
        },
    )


def update_result(result, checks):
    result["checks"] = checks.items
    result["failed_checks"] = checks.failed
    result["ok"] = checks.ok and not result.get("crashes") and not result.get("error")


def check_core_newtab(
    checks,
    prefix,
    snap,
    accent,
    theme,
    engine,
    search_base,
    accent_hex,
    bg_token,
):
    forms = snap.get("forms", [])
    search_forms = [
        form for form in forms if form.get("action") == search_base and form.get("method") == "get"
    ]
    checks.check(
        f"{prefix}: jupiter://newtab con newtab::render_page, marca SERVO y config de core",
        snap.get("page") == "newtab"
        and snap.get("url") == "jupiter://newtab"
        and snap.get("title") == "Nueva pestaña"
        and snap.get("h1") == "Jupiter"
        and snap.get("brandTag") == "RUST · SERVO"
        and snap.get("accent") == accent
        and snap.get("pageTheme") == theme
        and snap.get("searchEngine") == engine
        and snap.get("searchBase") == search_base
        and snap.get("accentColor") == accent_hex
        and snap.get("bgToken") == bg_token
        and snap.get("hasSearchInput") is True
        and snap.get("hasShim") is True
        and snap.get("hooks", {}).get("widgets") == "object"
        and len(search_forms) >= 1
        and "CEF" not in (snap.get("bodyText", "") + snap.get("text", "")),
        snap,
    )


def check_core_settings(checks, prefix, snap, accent, theme, engine, accent_hex, bg_token):
    active = snap.get("activeOptions", [])
    links = snap.get("links", [])
    leaked = [link.get("href") for link in links if "jupiter.invalid" in link.get("href", "")]
    checks.check(
        f"{prefix}: jupiter://settings con settings::render_page y opciones {accent}/{theme}/{engine}",
        snap.get("page") == "settings"
        and snap.get("title") == "Ajustes"
        and snap.get("h1") == "Ajustes"
        and snap.get("brandTag") == "RUST · SERVO"
        and snap.get("hasShim") is True
        and snap.get("accent") == accent
        and snap.get("pageTheme") == theme
        and snap.get("searchEngine") == engine
        and snap.get("accentColor") == accent_hex
        and snap.get("bgToken") == bg_token
        and any(f"accent={accent}" in href for href in active)
        and any(f"page_theme={theme}" in href for href in active)
        and any(f"search_engine={engine}" in href for href in active)
        and "Memory Saver" in snap.get("text", "")
        and "CEF" not in (snap.get("bodyText", "") + snap.get("text", ""))
        and not leaked,
        {
            "accent": snap.get("accent"),
            "pageTheme": snap.get("pageTheme"),
            "searchEngine": snap.get("searchEngine"),
            "activeOptions": active,
            "leaked": leaked,
        },
    )


def run_s2b(out_dir, name="s2b", multiprocess=False):
    display = pick_display(87)
    tempdir, env = new_temp_dir(name)
    env["DISPLAY"] = display
    xvfb = None
    server = None
    runs = []
    checks = Checks()
    result = {
        "scenario": name,
        "mode": "s2b",
        "display": display,
        "multiprocess": multiprocess,
        "home_base": str(S2_HOME_BASE),
        "tempdir": str(tempdir),
        "ok": False,
    }
    try:
        xvfb = start_xvfb(env, display)
        server, port = start_http_server()
        local_a = (PAGES / "s2-page-a.html").resolve()
        local_a_url = local_a.as_uri()
        http_b_url = f"http://127.0.0.1:{port}/s2-page-b.html"
        http_c_url = f"http://127.0.0.1:{port}/s2-page-c.html"
        result.update(
            {
                "local_a_url": local_a_url,
                "http_b_url": http_b_url,
                "http_c_url": http_c_url,
            }
        )
        config_path = data_file(env, "config.txt")
        session_path = data_file(env, "session.txt")
        history_path = data_file(env, "history.txt")
        bookmarks_path = data_file(env, "bookmarks.txt")
        downloads_dir = Path(env["HOME"]) / "Downloads"

        # --- Arranque 1.
        args1 = ["--width", str(VIEW_W), "--height", str(VIEW_H)]
        if multiprocess:
            args1.append("--multiprocess")
        run1 = Run("run1", env, display, args1, out_dir)
        runs.append(run1)
        ready_secs, window_line = run1.start()
        result["window_ready_seconds_run1"] = round(ready_secs, 3)
        result["window_ready_line_run1"] = window_line[1]
        load1 = run1.wait_load(1, 25.0, 0)
        result["load_complete_seconds_run1"] = round(load1[0] - run1.started_monotonic, 3)
        run1.wait_title(1, "Nueva pestaña")
        checks.check(
            "config::load crea config.txt en XDG_DATA_HOME temporal",
            config_path.exists(),
            {"path": str(config_path)},
        )
        kv_initial = read_kv(config_path) if config_path.exists() else {}
        checks.check(
            "config.txt inicial tiene valores por defecto",
            kv_initial.get("accent") == "violet"
            and kv_initial.get("page_theme") == "aurora"
            and kv_initial.get("search_engine") == "google",
            kv_initial,
        )
        snap_new = run1.snapshot("newtab_inicial", tab_id=1)
        check_core_newtab(
            checks,
            "inicial",
            snap_new,
            "violet",
            "aurora",
            "google",
            GOOGLE_URL,
            "#7c6cff",
            "#0b0d12",
        )

        # Ctrl+L -> jupiter://settings.
        tab, submit_idx = run1.navigate_address("jupiter://settings")
        checks.check("Ctrl+L navega a jupiter://settings en tab 1", tab == 1, tab)
        run1.wait_load(tab, 15.0, submit_idx)
        run1.wait_title(tab, "Ajustes", 10.0, submit_idx)
        snap_settings = run1.snapshot("settings_inicial", tab_id=tab)
        check_core_settings(
            checks,
            "settings inicial",
            snap_settings,
            "violet",
            "aurora",
            "google",
            "#7c6cff",
            "#0b0d12",
        )

        # Clic real en Azo/blue con scroll si hace falta.
        _snap, link, click_idx = run1.click_link(
            "settings_link_acento", href_part="accent=blue", tab_id=tab
        )
        result["clicked_accent_link"] = link
        saved_line = run1.wait(
            lambda line: line.startswith("S2_EVENT config_saved ")
            and "accent=blue" in line
            and "page_theme=aurora" in line
            and "search_engine=google" in line
            and "reason=settings" in line,
            10.0,
            "config_saved accent=blue",
            click_idx,
        )
        result.setdefault("config_saved_lines", []).append(saved_line[1])
        run1.wait_load(tab, 15.0, click_idx)
        run1.wait_title(tab, "Ajustes", 10.0, click_idx)
        snap_after_accent = run1.snapshot("settings_acento_blue", tab_id=tab)
        check_core_settings(
            checks,
            "tras clic acento",
            snap_after_accent,
            "blue",
            "aurora",
            "google",
            "#3f8cff",
            "#0b0d12",
        )

        # Clic real en fondo océano.
        _snap, link, click_idx = run1.click_link(
            "settings_link_tema", href_part="page_theme=ocean", tab_id=tab
        )
        result["clicked_theme_link"] = link
        saved_line = run1.wait(
            lambda line: line.startswith("S2_EVENT config_saved ")
            and "accent=blue" in line
            and "page_theme=ocean" in line
            and "reason=settings" in line,
            10.0,
            "config_saved page_theme=ocean",
            click_idx,
        )
        result.setdefault("config_saved_lines", []).append(saved_line[1])
        run1.wait_load(tab, 15.0, click_idx)
        run1.wait_title(tab, "Ajustes", 10.0, click_idx)
        snap_after_theme = run1.snapshot("settings_tema_ocean", tab_id=tab)
        check_core_settings(
            checks,
            "tras clic fondo",
            snap_after_theme,
            "blue",
            "ocean",
            "google",
            "#3f8cff",
            "#06111a",
        )

        # Clic real en buscador DuckDuckGo.
        _snap, link, click_idx = run1.click_link(
            "settings_link_buscador", href_part="search_engine=duckduckgo", tab_id=tab
        )
        result["clicked_engine_link"] = link
        saved_line = run1.wait(
            lambda line: line.startswith("S2_EVENT config_saved ")
            and "accent=blue" in line
            and "page_theme=ocean" in line
            and "search_engine=duckduckgo" in line
            and "reason=settings" in line,
            10.0,
            "config_saved search_engine=duckduckgo",
            click_idx,
        )
        result.setdefault("config_saved_lines", []).append(saved_line[1])
        run1.wait_load(tab, 15.0, click_idx)
        run1.wait_title(tab, "Ajustes", 10.0, click_idx)
        snap_after_engine = run1.snapshot("settings_buscador_ddg", tab_id=tab)
        check_core_settings(
            checks,
            "tras clic buscador",
            snap_after_engine,
            "blue",
            "ocean",
            "duckduckgo",
            "#3f8cff",
            "#06111a",
        )
        kv_saved = read_kv(config_path)
        checks.check(
            "config.txt escrito con accent=blue/page_theme=ocean/search_engine=duckduckgo",
            kv_saved.get("accent") == "blue"
            and kv_saved.get("page_theme") == "ocean"
            and kv_saved.get("search_engine") == "duckduckgo",
            {
                "path": str(config_path),
                "accent": kv_saved.get("accent"),
                "page_theme": kv_saved.get("page_theme"),
                "search_engine": kv_saved.get("search_engine"),
            },
        )
        result["config_txt_after_run1"] = config_path.read_text(encoding="utf-8")

        # F5 recarga real: settings sigue reflejando config.txt.
        f5_start = run1.collector.index()
        run1.xdo.key("ctrl+r")
        run1.wait_load(tab, 15.0, f5_start)
        run1.wait_title(tab, "Ajustes", 10.0, f5_start)
        snap_after_f5 = run1.snapshot("settings_tras_f5", tab_id=tab)
        check_core_settings(
            checks,
            "settings tras F5",
            snap_after_f5,
            "blue",
            "ocean",
            "duckduckgo",
            "#3f8cff",
            "#06111a",
        )

        # Ctrl+T -> tab 2 newtab con config nueva; Ctrl+L -> file:// fixture A.
        tab_new_start = run1.collector.index()
        run1.xdo.key("ctrl+t")
        run1.wait(
            lambda line: line.startswith("S2_EVENT tab_new id=2 ")
            and "url=jupiter://newtab" in line,
            8.0,
            "tab_new id=2 jupiter://newtab",
            tab_new_start,
        )
        run1.wait_load(2, 15.0, tab_new_start)
        run1.wait_title(2, "Nueva pestaña", 10.0, tab_new_start)
        snap_new2 = run1.snapshot("newtab_tras_guardar", tab_id=2)
        check_core_newtab(
            checks,
            "tras guardar",
            snap_new2,
            "blue",
            "ocean",
            "duckduckgo",
            DDG_URL,
            "#3f8cff",
            "#06111a",
        )
        tab, submit_idx = run1.navigate_address(local_a_url)
        checks.check("Ctrl+L en tab 2 navega a file:// fixture A", tab == 2, tab)
        run1.wait_load(2, 15.0, submit_idx)
        run1.wait_title(2, "Página A · fixture S2", 10.0, submit_idx)

        # Ctrl+T -> tab 3; HTTP B y HTTP C (historial real).
        tab_new_start = run1.collector.index()
        run1.xdo.key("ctrl+t")
        run1.wait(
            lambda line: line.startswith("S2_EVENT tab_new id=3 ")
            and "url=jupiter://newtab" in line,
            8.0,
            "tab_new id=3",
            tab_new_start,
        )
        run1.wait_load(3, 15.0, tab_new_start)
        run1.wait_title(3, "Nueva pestaña", 10.0, tab_new_start)
        tab, submit_idx = run1.navigate_address(http_b_url)
        checks.check("Ctrl+L en tab 3 navega a HTTP fixture B", tab == 3, tab)
        run1.wait_load(3, 15.0, submit_idx)
        run1.wait_title(3, "Página B · fixture S2", 10.0, submit_idx)
        run1.wait(
            lambda line: line.startswith("S2_EVENT history_record ")
            and f"tab=3" in line
            and http_b_url in line,
            6.0,
            "history_record B",
            submit_idx,
        )
        tab, submit_idx = run1.navigate_address(http_c_url)
        checks.check("Ctrl+L en tab 3 navega a HTTP fixture C", tab == 3, tab)
        run1.wait_load(3, 15.0, submit_idx)
        run1.wait_title(3, "Página C · fixture S2b", 10.0, submit_idx)
        run1.wait(
            lambda line: line.startswith("S2_EVENT history_record ")
            and f"tab=3" in line
            and http_c_url in line,
            6.0,
            "history_record C",
            submit_idx,
        )
        time.sleep(0.15)
        history_text = history_path.read_text(encoding="utf-8") if history_path.exists() else ""
        result["history_txt_after_visits"] = history_text
        hist_lines = [line for line in history_text.splitlines() if line.strip()]
        checks.check(
            "history.txt contiene las 2 visitas HTTP reales con título",
            len(hist_lines) == 2
            and any(http_b_url in line and "Página B" in line for line in hist_lines)
            and any(http_c_url in line and "Página C" in line for line in hist_lines),
            {"path": str(history_path), "lines": hist_lines},
        )

        # Ctrl+D añade marcador de la pestaña HTTP C.
        bm_start = run1.collector.index()
        run1.xdo.key("ctrl+d")
        toggle_line = run1.wait(
            lambda line: line.startswith("S2_EVENT bookmark_toggle ")
            and http_c_url in line
            and "marked=true" in line
            and "count=1" in line,
            6.0,
            "bookmark_toggle alta C",
            bm_start,
        )
        result["bookmark_add_line"] = toggle_line[1]
        time.sleep(0.15)
        bookmarks_text = bookmarks_path.read_text(encoding="utf-8") if bookmarks_path.exists() else ""
        result["bookmarks_txt_after_add"] = bookmarks_text
        checks.check(
            "Ctrl+D añade marcador real y bookmarks.txt lo persiste",
            http_c_url in bookmarks_text and "Página C · fixture S2b" in bookmarks_text,
            {"path": str(bookmarks_path), "text": bookmarks_text},
        )

        # Ctrl+1 -> tab 1: jupiter://history con visitas reales.
        sw_start = run1.collector.index()
        run1.xdo.key("ctrl+1")
        run1.wait(
            lambda line: line.startswith("S2_EVENT tab_switch ") and "to=1" in line,
            6.0,
            "tab_switch a 1",
            sw_start,
        )
        tab, submit_idx = run1.navigate_address("jupiter://history")
        checks.check("Ctrl+L navega a jupiter://history", tab == 1, tab)
        run1.wait_load(1, 15.0, submit_idx)
        run1.wait_title(1, "Historial", 10.0, submit_idx)
        snap_history = run1.snapshot("history_con_visitas", tab_id=1)
        hist_entries = snap_history.get("entries", [])
        checks.check(
            "jupiter://history (history::render_page) muestra B y C reales",
            snap_history.get("page") == "history"
            and snap_history.get("title") == "Historial"
            and snap_history.get("h1") == "Historial"
            and snap_history.get("brandTag") == "RUST · SERVO"
            and any(e.get("url") == http_b_url and "Página B" in e.get("title", "") for e in hist_entries)
            and any(e.get("url") == http_c_url and "Página C" in e.get("title", "") for e in hist_entries)
            and "visitas guardadas" in snap_history.get("text", ""),
            {"entries": hist_entries, "bodyText": snap_history.get("bodyText", "")[:400]},
        )

        # jupiter://bookmarks muestra el marcador de C.
        tab, submit_idx = run1.navigate_address("jupiter://bookmarks")
        run1.wait_load(1, 15.0, submit_idx)
        run1.wait_title(1, "Marcadores", 10.0, submit_idx)
        snap_bookmarks = run1.snapshot("bookmarks_con_marcador", tab_id=1)
        bm_entries = snap_bookmarks.get("entries", [])
        checks.check(
            "jupiter://bookmarks (bookmarks::render_page) muestra C y 1 enlace",
            snap_bookmarks.get("page") == "bookmarks"
            and snap_bookmarks.get("title") == "Marcadores"
            and snap_bookmarks.get("h1") == "Marcadores"
            and snap_bookmarks.get("brandTag") == "RUST · SERVO"
            and any(e.get("url") == http_c_url and "Página C" in e.get("title", "") for e in bm_entries)
            and "1 enlace guardado" in snap_bookmarks.get("text", ""),
            {"entries": bm_entries},
        )

        # Ctrl+3 -> tab 3 HTTP C; Ctrl+D quita; bookmarks.txt vacío; F5 en tab 1.
        sw_start = run1.collector.index()
        run1.xdo.key("ctrl+3")
        run1.wait(
            lambda line: line.startswith("S2_EVENT tab_switch ") and "to=3" in line,
            6.0,
            "tab_switch a 3",
            sw_start,
        )
        bm_start = run1.collector.index()
        run1.xdo.key("ctrl+d")
        toggle_line = run1.wait(
            lambda line: line.startswith("S2_EVENT bookmark_toggle ")
            and http_c_url in line
            and "marked=false" in line
            and "changed=true" in line
            and "count=0" in line,
            6.0,
            "bookmark_toggle baja C",
            bm_start,
        )
        result["bookmark_remove_line"] = toggle_line[1]
        time.sleep(0.15)
        bookmarks_text = bookmarks_path.read_text(encoding="utf-8") if bookmarks_path.exists() else ""
        result["bookmarks_txt_after_remove"] = bookmarks_text
        checks.check(
            "segundo Ctrl+D quita el marcador y deja bookmarks.txt vacío",
            bookmarks_path.exists() and not bookmarks_text.strip(),
            {"path": str(bookmarks_path), "text": bookmarks_text},
        )
        sw_start = run1.collector.index()
        run1.xdo.key("ctrl+1")
        run1.wait(
            lambda line: line.startswith("S2_EVENT tab_switch ") and "to=1" in line,
            6.0,
            "tab_switch a 1 tras quitar",
            sw_start,
        )
        f5_start = run1.collector.index()
        run1.xdo.key("ctrl+r")
        run1.wait_load(1, 15.0, f5_start)
        run1.wait_title(1, "Marcadores", 10.0, f5_start)
        snap_bm_empty = run1.snapshot("bookmarks_vacio", tab_id=1)
        checks.check(
            "F5 en jupiter://bookmarks refleja lista vacía tras quitar",
            snap_bm_empty.get("entries", []) == []
            and "Aún no tienes marcadores" in snap_bm_empty.get("text", ""),
            {"entries": snap_bm_empty.get("entries"), "bodyText": snap_bm_empty.get("bodyText", "")[:300]},
        )

        # Volver a añadir C y comprobar de nuevo la página.
        sw_start = run1.collector.index()
        run1.xdo.key("ctrl+3")
        run1.wait(
            lambda line: line.startswith("S2_EVENT tab_switch ") and "to=3" in line,
            6.0,
            "tab_switch a 3 tras quitar",
            sw_start,
        )
        bm_start = run1.collector.index()
        run1.xdo.key("ctrl+d")
        run1.wait(
            lambda line: line.startswith("S2_EVENT bookmark_toggle ")
            and http_c_url in line
            and "marked=true" in line
            and "count=1" in line,
            6.0,
            "bookmark_toggle re-alta C",
            bm_start,
        )
        time.sleep(0.15)
        bookmarks_text = bookmarks_path.read_text(encoding="utf-8") if bookmarks_path.exists() else ""
        result["bookmarks_txt_after_readd"] = bookmarks_text
        checks.check(
            "tercer Ctrl+D vuelve a añadir C y persiste bookmarks.txt",
            http_c_url in bookmarks_text and "Página C · fixture S2b" in bookmarks_text,
            {"path": str(bookmarks_path), "text": bookmarks_text},
        )
        sw_start = run1.collector.index()
        run1.xdo.key("ctrl+1")
        run1.wait(
            lambda line: line.startswith("S2_EVENT tab_switch ") and "to=1" in line,
            6.0,
            "tab_switch a 1 tras re-alta",
            sw_start,
        )
        f5_start = run1.collector.index()
        run1.xdo.key("ctrl+r")
        run1.wait_load(1, 15.0, f5_start)
        run1.wait_title(1, "Marcadores", 10.0, f5_start)
        snap_bm_again = run1.snapshot("bookmarks_reañadido", tab_id=1)
        checks.check(
            "F5 en jupiter://bookmarks vuelve a mostrar C",
            any(e.get("url") == http_c_url for e in snap_bm_again.get("entries", [])),
            {"entries": snap_bm_again.get("entries")},
        )

        # jupiter://games.
        tab, submit_idx = run1.navigate_address("jupiter://games")
        run1.wait_load(1, 15.0, submit_idx)
        run1.wait_title(1, "Juegos", 10.0, submit_idx)
        snap_games = run1.snapshot("games", tab_id=1)
        checks.check(
            "jupiter://games (games::render_page) con 2048/Serpiente y hook JS",
            snap_games.get("page") == "games"
            and snap_games.get("title") == "Juegos"
            and snap_games.get("h1") == "Juegos"
            and snap_games.get("brandTag") == "RUST · SERVO"
            and snap_games.get("hooks", {}).get("games") == "object"
            and "2048" in snap_games.get("text", "")
            and "Serpiente" in snap_games.get("text", ""),
            {"bodyText": snap_games.get("bodyText", "")[:300], "hooks": snap_games.get("hooks")},
        )

        # jupiter://downloads (formato compartido; handler nativo pendiente).
        tab, submit_idx = run1.navigate_address("jupiter://downloads")
        run1.wait_load(1, 15.0, submit_idx)
        run1.wait_title(1, "Descargas", 10.0, submit_idx)
        snap_downloads = run1.snapshot("downloads", tab_id=1)
        checks.check(
            "jupiter://downloads (downloads::render_page) renderiza estado vacío y carpeta",
            snap_downloads.get("page") == "downloads"
            and snap_downloads.get("title") == "Descargas"
            and snap_downloads.get("h1") == "Descargas"
            and snap_downloads.get("brandTag") == "RUST · SERVO"
            and "Aún no hay descargas" in snap_downloads.get("text", "")
            and str(downloads_dir) in snap_downloads.get("text", ""),
            {"bodyText": snap_downloads.get("bodyText", "")[:400]},
        )

        # Rutas opcionales del núcleo: shields, passwords y profiles.
        tab, submit_idx = run1.navigate_address("jupiter://shields")
        run1.wait_load(1, 15.0, submit_idx)
        run1.wait_title(1, "Escudos", 10.0, submit_idx)
        snap_shields = run1.snapshot("shields", tab_id=1)
        checks.check(
            "jupiter://shields (shields_page::render_page) renderiza estado y allowlist",
            snap_shields.get("page") == "shields"
            and snap_shields.get("title") == "Escudos"
            and snap_shields.get("h1") == "Escudos"
            and snap_shields.get("brandTag") == "RUST · SERVO"
            and "Allowlist por sitio" in snap_shields.get("text", "")
            and "lista básica integrada" in snap_shields.get("text", ""),
            {"bodyText": snap_shields.get("bodyText", "")[:400]},
        )
        tab, submit_idx = run1.navigate_address("jupiter://passwords")
        run1.wait_load(1, 15.0, submit_idx)
        run1.wait_title(1, "Contraseñas", 10.0, submit_idx)
        snap_passwords = run1.snapshot("passwords", tab_id=1)
        checks.check(
            "jupiter://passwords (passwords::render_page) renderiza bóveda sin crear",
            snap_passwords.get("page") == "passwords"
            and snap_passwords.get("title") == "Contraseñas"
            and snap_passwords.get("h1") == "Contraseñas"
            and snap_passwords.get("brandTag") == "RUST · SERVO"
            and "Crear bóveda" in snap_passwords.get("text", ""),
            {"bodyText": snap_passwords.get("bodyText", "")[:400]},
        )
        tab, submit_idx = run1.navigate_address("jupiter://profiles")
        run1.wait_load(1, 15.0, submit_idx)
        run1.wait_title(1, "Perfiles", 10.0, submit_idx)
        snap_profiles = run1.snapshot("profiles", tab_id=1)
        checks.check(
            "jupiter://profiles (profiles::render_page) renderiza Principal sin CEF",
            snap_profiles.get("page") == "profiles"
            and snap_profiles.get("title") == "Perfiles"
            and snap_profiles.get("h1") == "Perfiles"
            and snap_profiles.get("brandTag") == "RUST · SERVO"
            and "Principal" in snap_profiles.get("text", "")
            and "CEF" not in (snap_profiles.get("bodyText", "") + snap_profiles.get("text", "")),
            {"bodyText": snap_profiles.get("bodyText", "")[:400]},
        )

        # Ctrl+K -> jupiter://palette con pestañas como TabItem.
        palette_start = run1.collector.index()
        run1.xdo.key("ctrl+k")
        run1.wait(
            lambda line: line == "S2_EVENT shortcut key=ctrl+k",
            5.0,
            "shortcut ctrl+k",
            palette_start,
        )
        run1.wait_load(1, 15.0, palette_start)
        run1.wait_title(1, "Paleta", 10.0, palette_start)
        snap_palette = run1.snapshot("palette", tab_id=1)
        palette_links = snap_palette.get("links", [])
        tab_item_links = [
            link for link in palette_links if "action=activate&tab=" in link.get("href", "")
        ]
        checks.check(
            "jupiter://palette (palette::render_page) lista pestañas, acciones y búsqueda",
            snap_palette.get("page") == "palette"
            and snap_palette.get("title") == "Paleta"
            and "Pestañas abiertas" in snap_palette.get("text", "")
            and "Acciones" in snap_palette.get("text", "")
            and "Paleta" in snap_palette.get("text", "")
            and len(tab_item_links) >= 3
            and any("Página A" in link.get("text", "") for link in tab_item_links)
            and any("Página C" in link.get("text", "") for link in tab_item_links)
            and any("Historial" in link.get("text", "") for link in palette_links),
            {"tab_items": tab_item_links, "bodyText": snap_palette.get("bodyText", "")[:500]},
        )

        # Acción de navegación de la paleta con clic real: Historial.
        _snap, link, click_idx = run1.click_link(
            "palette_accion_historial",
            href_part="jupiter://history",
            text_part="Historial",
            tab_id=1,
        )
        result["clicked_palette_link"] = link
        run1.wait_load(1, 15.0, click_idx)
        run1.wait_title(1, "Historial", 10.0, click_idx)
        snap_palette_history = run1.snapshot("palette_historial", tab_id=1)
        checks.check(
            "clic real en acción Historial de la paleta navega a jupiter://history",
            snap_palette_history.get("page") == "history"
            and any(e.get("url") == http_c_url for e in snap_palette_history.get("entries", [])),
            {"page": snap_palette_history.get("page")},
        )

        # Ctrl+2 -> tab 2 file:// activa y estado de 3 pestañas.
        sw_start = run1.collector.index()
        run1.xdo.key("ctrl+2")
        run1.wait(
            lambda line: line.startswith("S2_EVENT tab_switch ") and "to=2" in line,
            6.0,
            "tab_switch a 2",
            sw_start,
        )
        state_three = run1.state("tres_pestanas")
        urls_by_id = {tab_info["id"]: tab_info["url"] for tab_info in state_three["tabs"]}
        checks.check(
            "3 pestañas vivas: interna(tab1) + file:// A(tab2) + HTTP C(tab3), activa tab2",
            state_three.get("tab_count") == 3
            and state_three.get("active_id") == 2
            and urls_by_id.get(1, "").startswith("jupiter://")
            and urls_by_id.get(2) == local_a_url
            and urls_by_id.get(3) == http_c_url
            and all(tab_info["load"] == "Complete" for tab_info in state_three["tabs"]),
            {"state": state_three, "urls": urls_by_id},
        )
        snap_file = run1.snapshot("fixture_file_activa", tab_id=2)
        checks.check(
            "pestaña file:// activa muestra fixture A",
            snap_file.get("page") == "fixture-a"
            and snap_file.get("url") == local_a_url
            and "Página A" in snap_file.get("h1", ""),
            snap_file,
        )

        # Ctrl+Q -> sesión guardada (solo file + http, sin internas).
        exit1 = run1.exit_ctrl_q()
        checks.check("salida run1 con Ctrl+Q código 0", exit1 == 0, exit1)
        result["exit_code_run1"] = exit1
        sess_saved = run1.wait(
            lambda line: line.startswith("S2_EVENT session_saved ")
            and "tabs=2" in line
            and "active=0" in line
            and "reason=exit" in line,
            4.0,
            "session_saved tabs=2 active=0",
        )
        result["session_saved_line_run1"] = sess_saved[1]
        time.sleep(0.25)
        orphans1 = find_orphans()
        result["orphans_run1"] = orphans1
        checks.check("0 huérfanos tras run1", len(orphans1) == 0, orphans1)
        checks.check(
            "session.txt creado al salir",
            session_path.exists(),
            {"path": str(session_path)},
        )
        session_text = session_path.read_text(encoding="utf-8") if session_path.exists() else ""
        result["session_txt_after_run1"] = session_text
        tab_lines = [line for line in session_text.splitlines() if line.startswith("tab=")]
        checks.check(
            "session.txt guarda solo http(s)/file (2 pestañas, activa=0, sin jupiter://)",
            "active=0" in session_text.splitlines()
            and len(tab_lines) == 2
            and f"tab=0\t{local_a_url}" in tab_lines
            and f"tab=0\t{http_c_url}" in tab_lines
            and "jupiter://" not in session_text
            and "data:" not in session_text,
            {"session_txt": session_text, "tab_lines": tab_lines},
        )
        result["history_txt_after_run1"] = (
            history_path.read_text(encoding="utf-8") if history_path.exists() else ""
        )
        result["bookmarks_txt_after_run1"] = (
            bookmarks_path.read_text(encoding="utf-8") if bookmarks_path.exists() else ""
        )

        # --- Arranque 2: --restore-session con el mismo HOME/XDG.
        args2 = ["--width", str(VIEW_W), "--height", str(VIEW_H), "--restore-session"]
        if multiprocess:
            args2.append("--multiprocess")
        run2 = Run("run2", env, display, args2, out_dir)
        runs.append(run2)
        ready2, window_line2 = run2.start()
        result["window_ready_seconds_run2"] = round(ready2, 3)
        result["window_ready_line_run2"] = window_line2[1]
        checks.check(
            "run2 --restore-session anuncia 2 pestañas a restaurar",
            "tabs=2" in window_line2[1] and "restore_session=true" in window_line2[1],
            window_line2[1],
        )
        run2.wait(
            lambda line: line.startswith("S2_EVENT session_restore ")
            and "tabs=2" in line
            and "active=0" in line,
            8.0,
            "session_restore tabs=2 active=0",
        )
        run2.wait_load(1, 20.0)
        run2.wait_load(2, 20.0)
        run2.wait_title(1, "Página A · fixture S2", 10.0)
        run2.wait_title(2, "Página C · fixture S2b", 10.0)
        state_restored = run2.state("restaurada")
        restored_tabs = state_restored["tabs"]
        checks.check(
            "sesión restaurada: 2 pestañas file:// y HTTP, activa la 1 (file://)",
            state_restored.get("tab_count") == 2
            and state_restored.get("active_id") == 1
            and len(restored_tabs) == 2
            and restored_tabs[0]["url"] == local_a_url
            and restored_tabs[1]["url"] == http_c_url
            and all(tab_info["load"] == "Complete" for tab_info in restored_tabs)
            and restored_tabs[0]["title"].startswith("Página A")
            and restored_tabs[1]["title"].startswith("Página C"),
            state_restored,
        )
        snap_restored = run2.snapshot("restaurada_activa", tab_id=1)
        checks.check(
            "pestaña restaurada activa renderiza fixture A",
            snap_restored.get("page") == "fixture-a"
            and snap_restored.get("url") == local_a_url
            and "Página A" in snap_restored.get("h1", ""),
            snap_restored,
        )

        # Ctrl+T -> newtab con config persistida (blue/ocean/duckduckgo).
        tab_new_start = run2.collector.index()
        run2.xdo.key("ctrl+t")
        run2.wait(
            lambda line: line.startswith("S2_EVENT tab_new id=3 ")
            and "url=jupiter://newtab" in line,
            8.0,
            "tab_new id=3 run2",
            tab_new_start,
        )
        run2.wait_load(3, 15.0, tab_new_start)
        run2.wait_title(3, "Nueva pestaña", 10.0, tab_new_start)
        snap_persist_newtab = run2.snapshot("newtab_persistido_run2", tab_id=3)
        check_core_newtab(
            checks,
            "persistencia tras reinicio",
            snap_persist_newtab,
            "blue",
            "ocean",
            "duckduckgo",
            DDG_URL,
            "#3f8cff",
            "#06111a",
        )

        # jupiter://settings persistido.
        tab, submit_idx = run2.navigate_address("jupiter://settings")
        checks.check("Ctrl+L en tab 3 (run2) navega a jupiter://settings", tab == 3, tab)
        run2.wait_load(3, 15.0, submit_idx)
        run2.wait_title(3, "Ajustes", 10.0, submit_idx)
        snap_persist_settings = run2.snapshot("settings_persistido_run2", tab_id=3)
        check_core_settings(
            checks,
            "settings persistido run2",
            snap_persist_settings,
            "blue",
            "ocean",
            "duckduckgo",
            "#3f8cff",
            "#06111a",
        )

        # jupiter://bookmarks persistido (C sigue guardado).
        tab, submit_idx = run2.navigate_address("jupiter://bookmarks")
        run2.wait_load(3, 15.0, submit_idx)
        run2.wait_title(3, "Marcadores", 10.0, submit_idx)
        snap_persist_bm = run2.snapshot("bookmarks_persistido_run2", tab_id=3)
        checks.check(
            "bookmarks.txt persiste tras reinicio en jupiter://bookmarks",
            any(
                e.get("url") == http_c_url and "Página C" in e.get("title", "")
                for e in snap_persist_bm.get("entries", [])
            ),
            {"entries": snap_persist_bm.get("entries")},
        )

        # jupiter://history persistido (B y C de la sesión anterior).
        tab, submit_idx = run2.navigate_address("jupiter://history")
        run2.wait_load(3, 15.0, submit_idx)
        run2.wait_title(3, "Historial", 10.0, submit_idx)
        snap_persist_hist = run2.snapshot("history_persistido_run2", tab_id=3)
        persist_entries = snap_persist_hist.get("entries", [])
        checks.check(
            "history.txt persiste tras reinicio en jupiter://history",
            any(e.get("url") == http_b_url for e in persist_entries)
            and any(e.get("url") == http_c_url for e in persist_entries)
            and any("Página B" in e.get("title", "") for e in persist_entries)
            and any("Página C" in e.get("title", "") for e in persist_entries),
            {"entries": persist_entries},
        )

        exit2 = run2.exit_ctrl_q()
        checks.check("salida run2 con Ctrl+Q código 0", exit2 == 0, exit2)
        result["exit_code_run2"] = exit2
        sess_saved2 = run2.wait(
            lambda line: line.startswith("S2_EVENT session_saved ")
            and "tabs=2" in line
            and "active=1" in line,
            4.0,
            "session_saved run2 tabs=2 active=1",
        )
        result["session_saved_line_run2"] = sess_saved2[1]
        time.sleep(0.25)
        orphans2 = find_orphans()
        result["orphans_run2"] = orphans2
        checks.check("0 huérfanos tras run2", len(orphans2) == 0, orphans2)
    except Exception as exc:  # noqa: BLE001
        result["error"] = f"{type(exc).__name__}: {exc}"
        result["ok"] = False
    finally:
        for run in runs:
            run.cleanup()
        finalize_logs(result, runs, out_dir, name, checks)
        if server is not None:
            server.shutdown()
            server.server_close()
        terminate_group(xvfb, grace=2.0)
        time.sleep(0.1)
        final_orphans = find_orphans()
        if final_orphans:
            result["orphans_after_cleanup"] = final_orphans
            checks.check(
                "sin huérfanos tras limpiar Xvfb/shell",
                False,
                final_orphans,
            )
        shutil.rmtree(tempdir, ignore_errors=True)
        result["tempdir_removed"] = not tempdir.exists()
        update_result(result, checks)
    return result


def measure_once(out_dir, name, multiprocess, measure_seconds, hold_seconds, suffix):
    display = pick_display(97)
    tempdir, env = new_temp_dir(f"{name}{suffix}")
    env["DISPLAY"] = display
    xvfb = None
    run = None
    checks = Checks()
    result = {
        "scenario": name,
        "display": display,
        "multiprocess": multiprocess,
        "url": "jupiter://newtab",
        "ok": False,
    }
    log_path = None
    try:
        xvfb = start_xvfb(env, display)
        args = [
            "--width",
            str(VIEW_W),
            "--height",
            str(VIEW_H),
            "--exit-after-seconds",
            str(hold_seconds),
        ]
        if multiprocess:
            args.append("--multiprocess")
        run = Run(f"measure{suffix}", env, display, args, out_dir)
        ready_secs, window_line = run.start()
        result["window_ready_seconds"] = round(ready_secs, 3)
        result["window_ready_line"] = window_line[1]
        load = run.wait_load(1, 25.0, 0)
        result["load_complete_seconds"] = round(load[0] - run.started_monotonic, 3)
        run.wait_title(1, "Nueva pestaña", 10.0)
        snap = run.snapshot("measure_newtab", tab_id=1)
        checks.check(
            "1 pestaña jupiter://newtab con núcleo (DOM/buscador/marca)",
            snap.get("page") == "newtab"
            and snap.get("title") == "Nueva pestaña"
            and snap.get("brandTag") == "RUST · SERVO"
            and snap.get("h1") == "Jupiter"
            and snap.get("hasSearchInput") is True
            and snap.get("searchBase") == GOOGLE_URL
            and snap.get("hooks", {}).get("widgets") == "object",
            snap,
        )
        time.sleep(2.0)
        json_name = (
            f"{name}.metrics.json" if not suffix else f"{name}{suffix}.metrics.json"
        )
        json_path = out_dir / json_name
        measure_proc = subprocess.run(
            [
                sys.executable,
                str(MEASURE),
                "--pid",
                str(run.shell.pid),
                "--interval",
                str(measure_seconds),
                "--json-out",
                str(json_path),
            ],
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
            run.shell.wait(timeout=hold_seconds + 12.0)
            result["exit_code"] = run.shell.returncode
        except subprocess.TimeoutExpired:
            result["exit_code"] = None
            terminate_group(run.shell)
        checks.check(
            "salida natural con --exit-after-seconds código 0",
            result.get("exit_code") == 0,
            result.get("exit_code"),
        )
    except Exception as exc:  # noqa: BLE001
        result["error"] = f"{type(exc).__name__}: {exc}"
    finally:
        if run is not None:
            run.cleanup()
        if run is not None and run.collector is not None:
            time.sleep(0.15)
            log_path = out_dir / f"{name}{suffix}.log"
            log_path.write_text(run.collector.text() + "\n", encoding="utf-8")
            events = collect_events(run.collector)
            result["log_file"] = str(log_path)
            result["title_count"] = len(events["titles"])
            result["load_count"] = len(events["loads"])
            result["errors"] = events["errors"]
            result["panics"] = events["panics"]
            result["crashes"] = events["crashes"]
            result["config_saved"] = events["config_saved"]
            result["jupiter_pages"] = events["jupiter_pages"]
            result["config_loaded"] = events["config_loaded"]
            checks.check(
                "logs sin S2_ERROR/S2_WARN/panics/crashes",
                not events["errors"] and not events["panics"] and not events["crashes"],
                {
                    "errors": events["errors"][:5],
                    "panics": events["panics"][:5],
                    "crashes": events["crashes"][:5],
                },
            )
        if xvfb is not None:
            terminate_group(xvfb, grace=2.0)
        time.sleep(0.2)
        orphans = find_orphans()
        result["orphans"] = orphans
        checks.check("0 huérfanos", len(orphans) == 0, orphans)
        shutil.rmtree(tempdir, ignore_errors=True)
        result["tempdir_removed"] = not tempdir.exists()
        result["checks"] = checks.items
        result["failed_checks"] = checks.failed
        result["ok"] = checks.ok and not result.get("error")
    return result


def run_measure(out_dir, name="measure-newtab", multiprocess=False,
                measure_seconds=4.0, hold_seconds=12, repeats=2):
    checks = Checks()
    result = {
        "scenario": name,
        "mode": "measure",
        "multiprocess": multiprocess,
        "url": "jupiter://newtab",
        "measure_seconds": measure_seconds,
        "hold_seconds": hold_seconds,
        "repeats": repeats,
        "ok": False,
    }
    rep_results = []
    for idx in range(1, repeats + 1):
        suffix = "" if idx == 1 else f"-rep{idx}"
        rep = measure_once(
            out_dir, name, multiprocess, measure_seconds, hold_seconds, suffix
        )
        rep_results.append(rep)
        prefix = f"rep{idx}: " if repeats > 1 else ""
        for check in rep.get("checks", []):
            checks.check(prefix + check["name"], check["ok"], check.get("detail"))
        checks.check(
            prefix + "repetición sin error",
            rep.get("ok") is True and "error" not in rep,
            rep.get("error"),
        )
    result["repeats_data"] = rep_results
    first = rep_results[0]
    for key in (
        "window_ready_seconds",
        "load_complete_seconds",
        "metrics",
        "exit_code",
        "window_ready_line",
        "log_file",
        "title_count",
        "load_count",
        "config_saved",
        "jupiter_pages",
        "config_loaded",
        "errors",
        "panics",
        "crashes",
        "orphans",
        "tempdir_removed",
    ):
        if key in first:
            result[key] = first[key]
    if repeats > 1:
        variance = {}
        for key in (
            "window_ready_seconds",
            "load_complete_seconds",
            "process_count",
            "thread_count",
            "pss_mib",
            "rss_mib",
            "private_mib",
            "shared_clean_mib",
            "cpu_pct_one_core",
        ):
            values = []
            for rep in rep_results:
                if key in ("window_ready_seconds", "load_complete_seconds"):
                    val = rep.get(key)
                else:
                    val = rep.get("metrics", {}).get(key)
                if isinstance(val, (int, float)):
                    values.append(float(val))
            if values:
                variance[key] = {
                    "min": round(min(values), 3),
                    "max": round(max(values), 3),
                    "spread": round(max(values) - min(values), 3),
                    "values": values,
                }
        result["variance"] = variance
    result["checks"] = checks.items
    result["failed_checks"] = checks.failed
    result["ok"] = checks.ok
    return result


def compact(result):
    out = {
        key: result.get(key)
        for key in (
            "scenario",
            "ok",
            "exit_code",
            "exit_code_run1",
            "exit_code_run2",
            "window_ready_seconds",
            "load_complete_seconds",
            "window_ready_seconds_run1",
            "load_complete_seconds_run1",
            "window_ready_seconds_run2",
            "error",
            "failed_checks",
        )
        if key in result
    }
    out["checks_total"] = len(result.get("checks", []))
    out["checks_ok"] = sum(1 for check in result.get("checks", []) if check.get("ok"))
    if "metrics" in result:
        out["metrics"] = {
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
    if "variance" in result:
        out["variance"] = result["variance"]
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--scenario",
        choices=[
            "all",
            "s2b",
            "s2b-mp",
            "measure-newtab",
            "measure-newtab-mp",
        ],
        default="all",
    )
    parser.add_argument("--measure-seconds", type=float, default=4.0)
    parser.add_argument("--hold-seconds", type=int, default=12)
    parser.add_argument("--measure-repeats", type=int, default=2)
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
        ["s2b", "s2b-mp", "measure-newtab", "measure-newtab-mp"]
        if args.scenario == "all"
        else [args.scenario]
    )
    results = []
    for scenario in wanted:
        print(f"== ejecutando escenario {scenario} ==", file=sys.stderr, flush=True)
        if scenario == "s2b":
            result = run_s2b(args.out_dir, "s2b", multiprocess=False)
        elif scenario == "s2b-mp":
            result = run_s2b(args.out_dir, "s2b-mp", multiprocess=True)
        elif scenario == "measure-newtab":
            result = run_measure(
                args.out_dir,
                "measure-newtab",
                multiprocess=False,
                measure_seconds=args.measure_seconds,
                hold_seconds=args.hold_seconds,
                repeats=args.measure_repeats,
            )
        else:
            result = run_measure(
                args.out_dir,
                "measure-newtab-mp",
                multiprocess=True,
                measure_seconds=args.measure_seconds,
                hold_seconds=args.hold_seconds,
                repeats=args.measure_repeats,
            )
        results.append(result)
        out_path = args.out_dir / f"{scenario}.result.json"
        out_path.write_text(
            json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
        print(json.dumps(compact(result), ensure_ascii=False))

    summary = {
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "s2b": True,
        "binary": str(BIN),
        "target_dir": str(TARGET_DIR),
        "home_base": str(S2_HOME_BASE),
        "test_marker": TEST_MARKER.decode(),
        "scenarios": results,
    }
    (args.out_dir / "_summary.json").write_text(
        json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    return 0 if all(r.get("ok") for r in results) else 1


if __name__ == "__main__":
    sys.exit(main())
