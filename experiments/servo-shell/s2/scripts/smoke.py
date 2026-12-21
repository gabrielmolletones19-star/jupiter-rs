#!/usr/bin/env python3
"""Smoke S2a de Servo con jupiter-core en Xvfb aislado.

Escenarios:
- s2a:      3 arranques sobre el mismo HOME/XDG temporal:
             1) arranque sin URL -> jupiter://newtab (DOM/tema/acento/buscador);
                Ctrl+L -> jupiter://settings; cambio de acento/fondo/buscador con
                clics reales en radios + botón Guardar (form GET); comprueba
                config.txt; Ctrl+T -> newtab con la config nueva; abre fixture
                file:// y HTTP; Ctrl+Q -> comprueba session.txt.
             2) reinicio con --restore-session -> restaura las 2 pestañas
                http/file y el índice activo; Ctrl+T -> newtab con la config
                persistida; Ctrl+L -> settings muestra lo persistido; Ctrl+Q.
- s2a-mp:    igual núcleo (newtab -> settings -> guardar -> config.txt) con
             --multiprocess, más un reinicio --restore-session sin sesión
             previa (fallback a jupiter://newtab).
- measure-newtab / measure-newtab-mp: 1 pestaña jupiter://newtab en reposo
             (2 s de espera + 4 s de medida PSS/RSS/privada/CPU; salida natural).

Aislamiento: Xvfb en display libre, HOME/XDG bajo /tmp/opencode/s2-home,
marcador JUPITER_S2_TEST=1 en el entorno de todos los procesos del test.
La limpieza solo mata grupos de procesos propios (start_new_session) y solo
considera huérfanos los procesos con marcador + ejecutable servo-s2-shell.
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
    os.environ.get("S2_TARGET_DIR", str(ROOT / "target"))
).resolve()
BIN = TARGET_DIR / "release" / "servo-s2-shell"
PAGES = ROOT / "pages"
MEASURE = ROOT / "scripts" / "measure.py"
DEFAULT_OUT = ROOT / "results"
S2_HOME_BASE = Path("/tmp/opencode/s2-home")
TEST_MARKER = b"JUPITER_S2_TEST=1"
WINDOW_TITLE = "Jupiter Servo S2"
GOOGLE_URL = "https://www.google.com/search?q="
DDG_URL = "https://duckduckgo.com/?q="
BING_URL = "https://www.bing.com/search?q="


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
    """Solo procesos con marcador JUPITER_S2_TEST=1 y ejecutable/argv servo-s2-shell."""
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
        argv = [
            part.decode("utf-8", "replace") for part in raw.split(b"\0") if part
        ]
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
            "JUPITER_S2_TEST": "1",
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
            lambda l: "S2_EVENT window_ready" in l,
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
        return self.wait(lambda l: l == line, timeout, f"load Complete tab={tab_id}", start)

    def wait_title(self, tab_id, contains, timeout=10.0, start=0):
        return self.wait(
            lambda l: l.startswith(f"S2_EVENT title tab={tab_id} ") and contains in l,
            timeout,
            f"título tab={tab_id} contiene {contains!r}",
            start,
        )

    def snapshot(self, label, tab_id=None, timeout=6.0):
        start = self.collector.index()
        self.xdo.key("F9")
        if tab_id is None:
            predicate = lambda l: l.startswith("S2_EVAL tab=") and " snapshot " in l
        else:
            prefix = f"S2_EVAL tab={tab_id} snapshot "
            predicate = lambda l: l.startswith(prefix)
        found = self.wait(predicate, timeout, f"S2_EVAL snapshot {label}", start)
        payload = found[1].split(" snapshot ", 1)[1]
        value = json.loads(payload)
        self.probes.append({"label": label, "kind": "snapshot", "value": value})
        return value

    def state(self, label, timeout=6.0):
        start = self.collector.index()
        self.xdo.key("F10")
        found = self.wait(
            lambda l: l.startswith("S2_STATE "), timeout, "S2_STATE", start
        )
        value = json.loads(found[1].split(" ", 1)[1])
        self.probes.append({"label": label, "kind": "state", "value": value})
        return value

    def navigate_address(self, text):
        start = self.collector.index()
        self.xdo.key("ctrl+l")
        self.wait(lambda l: l == "S2_EVENT addr_ready", 10.0, "addr_ready", start)
        self.xdo.key("ctrl+a")
        self.xdo.key_repeat("BackSpace", max(120, len(text) + 24), 3)
        self.xdo.type_text(text, delay=25)
        submit_start = self.collector.index()
        self.xdo.key("Return")
        found = self.wait(
            lambda l: l.startswith("S2_EVENT addr_submit ") and text in l,
            10.0,
            f"addr_submit {text}",
            submit_start,
        )
        match = re.search(r"addr_submit tab=(\d+)", found[1])
        if not match:
            raise RuntimeError(f"addr_submit sin tab: {found[1]}")
        return int(match.group(1)), found[2]

    def exit_ctrl_q(self, timeout=12.0):
        start = self.collector.index()
        try:
            self.xdo.key("ctrl+q")
        except RuntimeError:
            pass
        try:
            self.wait(lambda l: l == "S2_EVENT shortcut key=ctrl+q", 4.0, "ctrl+q", start)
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
                "eval_count": len(events["evals"]),
                "state_count": len(events["states"]),
                "config_saved": events["config_saved"],
                "jupiter_pages": events["jupiter_pages"],
                "session_saved": events["session_saved"],
                "session_restore": events["session_restore"],
                "session_missing": events["session_missing"],
                "config_loaded": events["config_loaded"],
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


def check_snapshot_newtab(checks, prefix, snap, expected_accent, expected_theme,
                          expected_engine, expected_base, expected_bg, expected_accent_hex):
    checks.check(
        f"{prefix}: página jupiter://newtab con DOM y buscador visibles",
        snap.get("page") == "newtab"
        and snap.get("url") == "jupiter://newtab"
        and snap.get("title") == "Nueva pestaña — Jupiter"
        and "Nueva pestaña" in snap.get("h1", "")
        and snap.get("hasSearchInput") is True
        and "Buscar" in snap.get("bodyText", "")
        and "jupiter://settings" in snap.get("bodyText", "")
        and snap.get("accent") == expected_accent
        and snap.get("pageTheme") == expected_theme
        and snap.get("searchEngine") == expected_engine
        and snap.get("searchBase") == expected_base
        and snap.get("bg") == expected_bg
        and snap.get("accentColor") == expected_accent_hex
        and snap.get("probes", {}).get("search-input") is not None
        and snap.get("probes", {}).get("search-btn") is not None,
        snap,
    )


def check_snapshot_settings(checks, prefix, snap, accent, theme, engine):
    probes = snap.get("probes", {})
    checks.check(
        f"{prefix}: página jupiter://settings con formulario y valores {accent}/{theme}/{engine}",
        snap.get("page") == "settings"
        and snap.get("title") == "Ajustes — Jupiter"
        and "Ajustes" in snap.get("h1", "")
        and snap.get("hasSettingsForm") is True
        and "Guardar ajustes" in snap.get("bodyText", "")
        and snap.get("checked", {}).get("accent") == accent
        and snap.get("checked", {}).get("page_theme") == theme
        and snap.get("checked", {}).get("search_engine") == engine
        and probes.get("accent-blue") is not None
        and probes.get("page_theme-ocean") is not None
        and probes.get("search_engine-duckduckgo") is not None
        and probes.get("save") is not None,
        snap,
    )


def run_s2a(out_dir, name="s2a", multiprocess=False, subset=False):
    display = pick_display(87)
    tempdir, env = new_temp_dir(name)
    env["DISPLAY"] = display
    xvfb = None
    server = None
    runs = []
    checks = Checks()
    result = {
        "scenario": name,
        "mode": "s2a",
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
        result.update({"local_a_url": local_a_url, "http_b_url": http_b_url})

        # --- Arranque 1: newtab -> settings (form) -> config persistida -> sesión.
        args1 = ["--width", "1024", "--height", "768"]
        if multiprocess:
            args1.append("--multiprocess")
        run1 = Run("run1", env, display, args1, out_dir)
        runs.append(run1)
        ready_secs, window_line = run1.start()
        result["window_ready_seconds_run1"] = round(ready_secs, 3)
        result["window_ready_line_run1"] = window_line[1]
        load1 = run1.wait_load(1, 25.0, 0)
        result["load_complete_seconds_run1"] = round(
            load1[0] - run1.started_monotonic, 3
        )
        run1.wait_title(1, "Nueva pestaña — Jupiter")

        config_path = data_file(env, "config.txt")
        session_path = data_file(env, "session.txt")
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
        check_snapshot_newtab(
            checks,
            "inicial",
            snap_new,
            "violet",
            "aurora",
            "google",
            GOOGLE_URL,
            "rgb(26, 22, 53)",
            "#8b5cf6",
        )

        # Ctrl+L -> jupiter://settings
        tab, submit_idx = run1.navigate_address("jupiter://settings")
        checks.check("Ctrl+L navega a jupiter://settings en tab 1", tab == 1, tab)
        run1.wait_load(tab, 15.0, submit_idx)
        run1.wait_title(tab, "Ajustes — Jupiter", 10.0, submit_idx)
        snap_settings = run1.snapshot("settings_inicial", tab_id=tab)
        check_snapshot_settings(
            checks, "settings inicial", snap_settings, "violet", "aurora", "google"
        )

        probes = snap_settings["probes"]
        for probe_name in ("accent-blue", "page_theme-ocean", "search_engine-duckduckgo"):
            center = probes[probe_name]
            run1.xdo.click_at(center["x"], center["y"])
            time.sleep(0.08)
        snap_selected = run1.snapshot("settings_radios_marcados", tab_id=tab)
        checks.check(
            "clics reales en radios del formulario actualizan la selección",
            snap_selected.get("checked", {}).get("accent") == "blue"
            and snap_selected.get("checked", {}).get("page_theme") == "ocean"
            and snap_selected.get("checked", {}).get("search_engine") == "duckduckgo",
            snap_selected.get("checked"),
        )
        kv_presave = read_kv(config_path)
        checks.check(
            "antes de Guardar no se ha modificado config.txt",
            kv_presave.get("accent") == "violet"
            and kv_presave.get("page_theme") == "aurora"
            and kv_presave.get("search_engine") == "google",
            kv_presave,
        )

        save_start = run1.collector.index()
        save_center = probes["save"]
        run1.xdo.click_at(save_center["x"], save_center["y"])
        saved_line = run1.wait(
            lambda l: l.startswith("S2_EVENT config_saved ")
            and "accent=blue" in l
            and "page_theme=ocean" in l
            and "search_engine=duckduckgo" in l,
            10.0,
            "S2_EVENT config_saved blue/ocean/duckduckgo",
            save_start,
        )
        result["config_saved_line"] = saved_line[1]
        run1.wait_load(tab, 15.0, save_start)
        snap_saved = run1.snapshot("settings_guardado", tab_id=tab)
        checks.check(
            "tras Guardar, jupiter://settings recarga con acento/fondo/buscador nuevos",
            snap_saved.get("accent") == "blue"
            and snap_saved.get("pageTheme") == "ocean"
            and snap_saved.get("searchEngine") == "duckduckgo"
            and snap_saved.get("checked", {}).get("accent") == "blue"
            and snap_saved.get("checked", {}).get("page_theme") == "ocean"
            and snap_saved.get("checked", {}).get("search_engine") == "duckduckgo"
            and snap_saved.get("bg") == "rgb(6, 43, 61)"
            and snap_saved.get("accentColor") == "#3b82f6",
            snap_saved,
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

        # Ctrl+T -> nueva pestaña jupiter://newtab con la config nueva.
        tab_new_start = run1.collector.index()
        run1.xdo.key("ctrl+t")
        run1.wait(
            lambda l: l.startswith("S2_EVENT tab_new id=2 ")
            and "url=jupiter://newtab" in l,
            8.0,
            "tab_new id=2 jupiter://newtab",
            tab_new_start,
        )
        run1.wait_load(2, 15.0, tab_new_start)
        run1.wait_title(2, "Nueva pestaña — Jupiter", 10.0, tab_new_start)
        snap_new2 = run1.snapshot("newtab_tras_guardar", tab_id=2)
        check_snapshot_newtab(
            checks,
            "tras guardar",
            snap_new2,
            "blue",
            "ocean",
            "duckduckgo",
            DDG_URL,
            "rgb(6, 43, 61)",
            "#3b82f6",
        )

        # Tab 2 -> file:// fixture A; Ctrl+T tab 3 -> HTTP fixture B.
        tab, submit_idx = run1.navigate_address(local_a_url)
        checks.check("Ctrl+L en tab 2 navega a file:// fixture A", tab == 2, tab)
        run1.wait_load(2, 15.0, submit_idx)
        run1.wait_title(2, "Página A · fixture S2", 10.0, submit_idx)
        tab_new_start = run1.collector.index()
        run1.xdo.key("ctrl+t")
        run1.wait(
            lambda l: l.startswith("S2_EVENT tab_new id=3 ")
            and "url=jupiter://newtab" in l,
            8.0,
            "tab_new id=3",
            tab_new_start,
        )
        run1.wait_load(3, 15.0, tab_new_start)
        run1.wait_title(3, "Nueva pestaña — Jupiter", 10.0, tab_new_start)
        tab, submit_idx = run1.navigate_address(http_b_url)
        checks.check("Ctrl+L en tab 3 navega a HTTP fixture B", tab == 3, tab)
        run1.wait_load(3, 15.0, submit_idx)
        run1.wait_title(3, "Página B · fixture S2", 10.0, submit_idx)

        # Activar tab 2 (file://) y verificar estado de 3 pestañas.
        sw_start = run1.collector.index()
        run1.xdo.key("ctrl+2")
        run1.wait(
            lambda l: l.startswith("S2_EVENT tab_switch ") and "to=2" in l,
            6.0,
            "tab_switch a 2",
            sw_start,
        )
        state_three = run1.state("tres_pestanas")
        urls_by_id = {tab["id"]: tab["url"] for tab in state_three["tabs"]}
        checks.check(
            "3 pestañas vivas: settings(jupiter) + file:// + HTTP, activa file://",
            state_three.get("tab_count") == 3
            and state_three.get("active_id") == 2
            and urls_by_id.get(1, "").startswith("jupiter://settings")
            and urls_by_id.get(2) == local_a_url
            and urls_by_id.get(3) == http_b_url
            and all(tab["load"] == "Complete" for tab in state_three["tabs"]),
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

        # Salir con Ctrl+Q -> sesión guardada (solo file + http, sin internas).
        exit1 = run1.exit_ctrl_q()
        checks.check("salida run1 con Ctrl+Q código 0", exit1 == 0, exit1)
        result["exit_code_run1"] = exit1
        sess_saved = run1.wait(
            lambda l: l.startswith("S2_EVENT session_saved ")
            and "tabs=2" in l
            and "active=0" in l
            and "reason=exit" in l,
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
        session_text = (
            session_path.read_text(encoding="utf-8") if session_path.exists() else ""
        )
        result["session_txt_after_run1"] = session_text
        tab_lines = [
            line for line in session_text.splitlines() if line.startswith("tab=")
        ]
        checks.check(
            "session.txt guarda solo http(s)/file (2 pestañas, activa=0, sin jupiter:// ni data:)",
            "active=0" in session_text.splitlines()
            and len(tab_lines) == 2
            and f"tab=0\t{local_a_url}" in tab_lines
            and f"tab=0\t{http_b_url}" in tab_lines
            and "jupiter://" not in session_text
            and "data:" not in session_text,
            {"session_txt": session_text, "tab_lines": tab_lines},
        )

        # --- Arranque 2: --restore-session con el mismo HOME/XDG.
        args2 = ["--width", "1024", "--height", "768", "--restore-session"]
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
            lambda l: l.startswith("S2_EVENT session_restore ")
            and "tabs=2" in l
            and "active=0" in l,
            8.0,
            "session_restore tabs=2 active=0",
        )
        run2.wait_load(1, 20.0)
        run2.wait_load(2, 20.0)
        run2.wait_title(1, "Página A · fixture S2", 10.0)
        run2.wait_title(2, "Página B · fixture S2", 10.0)
        state_restored = run2.state("restaurada")
        restored_tabs = state_restored["tabs"]
        checks.check(
            "sesión restaurada: 2 pestañas file:// y HTTP, activa la 1 (file://)",
            state_restored.get("tab_count") == 2
            and state_restored.get("active_id") == 1
            and len(restored_tabs) == 2
            and restored_tabs[0]["url"] == local_a_url
            and restored_tabs[1]["url"] == http_b_url
            and all(tab["load"] == "Complete" for tab in restored_tabs)
            and restored_tabs[0]["title"].startswith("Página A")
            and restored_tabs[1]["title"].startswith("Página B"),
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

        # Persistencia de config entre reinicios: Ctrl+T -> newtab con config guardada.
        tab_new_start = run2.collector.index()
        run2.xdo.key("ctrl+t")
        run2.wait(
            lambda l: l.startswith("S2_EVENT tab_new id=3 ")
            and "url=jupiter://newtab" in l,
            8.0,
            "tab_new id=3 run2",
            tab_new_start,
        )
        run2.wait_load(3, 15.0, tab_new_start)
        run2.wait_title(3, "Nueva pestaña — Jupiter", 10.0, tab_new_start)
        snap_persist_newtab = run2.snapshot("newtab_persistido_run2", tab_id=3)
        check_snapshot_newtab(
            checks,
            "persistencia tras reinicio",
            snap_persist_newtab,
            "blue",
            "ocean",
            "duckduckgo",
            DDG_URL,
            "rgb(6, 43, 61)",
            "#3b82f6",
        )

        # Ctrl+L -> settings en tab 3: formulario refleja config persistida.
        tab, submit_idx = run2.navigate_address("jupiter://settings")
        checks.check("Ctrl+L en tab 3 (run2) navega a jupiter://settings", tab == 3, tab)
        run2.wait_load(3, 15.0, submit_idx)
        run2.wait_title(3, "Ajustes — Jupiter", 10.0, submit_idx)
        snap_persist_settings = run2.snapshot("settings_persistido_run2", tab_id=3)
        check_snapshot_settings(
            checks,
            "settings persistido run2",
            snap_persist_settings,
            "blue",
            "ocean",
            "duckduckgo",
        )

        exit2 = run2.exit_ctrl_q()
        checks.check("salida run2 con Ctrl+Q código 0", exit2 == 0, exit2)
        result["exit_code_run2"] = exit2
        # Activa era tab 3 (jupiter://, excluida): active se mapea a la última incluida anterior (1 = HTTP).
        run2.wait(
            lambda l: l.startswith("S2_EVENT session_saved ")
            and "tabs=2" in l
            and "active=1" in l,
            4.0,
            "session_saved run2 tabs=2 active=1",
        )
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
        # Guardar textos ya leídos antes de borrar el HOME temporal.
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


def run_measure_newtab(out_dir, name="measure-newtab", multiprocess=False,
                       measure_seconds=4.0, hold_seconds=12):
    display = pick_display(97)
    tempdir, env = new_temp_dir(name)
    env["DISPLAY"] = display
    xvfb = None
    run = None
    checks = Checks()
    result = {
        "scenario": name,
        "mode": "measure",
        "display": display,
        "multiprocess": multiprocess,
        "url": "jupiter://newtab",
        "ok": False,
    }
    try:
        xvfb = start_xvfb(env, display)
        args = [
            "--width",
            "1024",
            "--height",
            "768",
            "--exit-after-seconds",
            str(hold_seconds),
        ]
        if multiprocess:
            args.append("--multiprocess")
        run = Run("measure", env, display, args, out_dir)
        ready_secs, window_line = run.start()
        result["window_ready_seconds"] = round(ready_secs, 3)
        result["window_ready_line"] = window_line[1]
        load = run.wait_load(1, 25.0, 0)
        result["load_complete_seconds"] = round(load[0] - run.started_monotonic, 3)
        run.wait_title(1, "Nueva pestaña — Jupiter", 10.0)
        snap = run.snapshot("measure_newtab", tab_id=1)
        checks.check(
            "1 pestaña jupiter://newtab cargada (DOM/buscador)",
            snap.get("page") == "newtab"
            and snap.get("hasSearchInput") is True
            and snap.get("searchBase") == GOOGLE_URL,
            snap,
        )
        time.sleep(2.0)
        json_path = out_dir / f"{name}.metrics.json"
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
        finalize_logs(result, [run] if run is not None else [], out_dir, name, checks)
        if xvfb is not None:
            terminate_group(xvfb, grace=2.0)
        time.sleep(0.2)
        orphans = find_orphans()
        result["orphans"] = orphans
        checks.check("0 huérfanos", len(orphans) == 0, orphans)
        shutil.rmtree(tempdir, ignore_errors=True)
        result["tempdir_removed"] = not tempdir.exists()
        update_result(result, checks)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--scenario",
        choices=[
            "all",
            "s2a",
            "s2a-mp",
            "measure-newtab",
            "measure-newtab-mp",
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
        ["s2a", "s2a-mp", "measure-newtab", "measure-newtab-mp"]
        if args.scenario == "all"
        else [args.scenario]
    )
    results = []
    for scenario in wanted:
        print(f"== ejecutando escenario {scenario} ==", file=sys.stderr, flush=True)
        if scenario == "s2a":
            result = run_s2a(args.out_dir, "s2a", multiprocess=False)
        elif scenario == "s2a-mp":
            result = run_s2a(args.out_dir, "s2a-mp", multiprocess=True)
        elif scenario == "measure-newtab":
            result = run_measure_newtab(
                args.out_dir,
                "measure-newtab",
                multiprocess=False,
                measure_seconds=args.measure_seconds,
                hold_seconds=args.hold_seconds,
            )
        else:
            result = run_measure_newtab(
                args.out_dir,
                "measure-newtab-mp",
                multiprocess=True,
                measure_seconds=args.measure_seconds,
                hold_seconds=args.hold_seconds,
            )
        results.append(result)
        out_path = args.out_dir / f"{scenario}.result.json"
        out_path.write_text(
            json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
        compact = {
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
    return 0 if all(r.get("ok") for r in results) else 1


if __name__ == "__main__":
    sys.exit(main())
