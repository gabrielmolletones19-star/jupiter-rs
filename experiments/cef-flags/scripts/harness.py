#!/usr/bin/env python3
"""Utilidades compartidas del benchmark CEF Flags (Linux/Xvfb aislado).

- Xvfb propio en un display libre y con HOME/XDG_* temporales.
- Lanza solo el binario target/release/jupiter-rs del worktree.
- Registra y mata únicamente los PIDs propios (grupo/sesión/descendientes),
  nunca usa pkill/pgrep por patrón.
- Mide PSS/RSS/privada/hilos/CPU de todos los procesos jupiter-rs propios.
"""
import json
import os
import random
import shutil
import signal
import socket
import statistics
import subprocess
import sys
import time
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parent
EXP_DIR = SCRIPTS_DIR.parent
REPO_ROOT = EXP_DIR.parents[1]
FIXTURE_DIR = EXP_DIR / "fixture"
APP_BIN = REPO_ROOT / "target" / "release" / "jupiter-rs"
RUN_BASE = Path("/tmp/opencode/cef-flags-runs")

HOSTS = {"A": "127.0.0.1", "B": "localhost", "C": "127.0.0.2"}
PAGE_SEEDS = {"A": 1, "B": 2, "C": 3}
FRAMES = {"A": ["B", "C"], "B": ["A", "C"], "C": ["A", "B"]}
NEXT_LABEL = {"A": "B", "B": "C", "C": "A"}
PAGE_PATHS = {"A": "/a.html", "B": "/b.html", "C": "/c.html"}
CLK_TCK = os.sysconf("SC_CLK_TCK")
XVFB_RESOLUTION = "1440x940x24"  # ventana app 1280x860 en (140,70) cabe entera

sys.path.insert(0, str(SCRIPTS_DIR))
import cdp  # noqa: E402


# ---------------------------------------------------------------------------
# Utilidades generales
# ---------------------------------------------------------------------------

def now_iso():
    return datetime.now(timezone.utc).isoformat()


def sha256_file(path):
    import hashlib
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def git_info():
    def run(*args):
        r = subprocess.run(
            ["git", *args], cwd=REPO_ROOT, capture_output=True, text=True
        )
        return r.stdout.strip() if r.returncode == 0 else None

    app_diff = subprocess.run(
        ["git", "diff", "--", "src/app.rs"],
        cwd=REPO_ROOT,
        capture_output=True,
        text=True,
    ).stdout
    return {
        "commit": run("rev-parse", "HEAD"),
        "branch": run("rev-parse", "--abbrev-ref", "HEAD"),
        "app_rs_diff_sha256": __import__("hashlib").sha256(app_diff.encode()).hexdigest(),
        "app_rs_modified": bool(app_diff.strip()),
    }


def host_info():
    def read(path):
        try:
            return Path(path).read_text(encoding="utf-8", errors="replace").strip()
        except OSError:
            return ""

    mem_kb = 0
    for line in read("/proc/meminfo").splitlines():
        if line.startswith("MemTotal:"):
            mem_kb = int(line.split()[1])
            break
    return {
        "hostname": socket.gethostname(),
        "kernel": read("/proc/sys/kernel/osrelease"),
        "cpus": os.cpu_count(),
        "mem_total_mib": round(mem_kb / 1024.0, 1),
        "rustc": subprocess.run(
            ["rustc", "--version"], capture_output=True, text=True
        ).stdout.strip(),
        "cargo": subprocess.run(
            ["cargo", "--version"], capture_output=True, text=True
        ).stdout.strip(),
    }


def free_display():
    used = set()
    xdir = Path("/tmp/.X11-unix")
    if xdir.exists():
        for p in xdir.iterdir():
            if p.name.startswith("X") and p.name[1:].isdigit():
                used.add(int(p.name[1:]))
    for lock in Path("/tmp").glob(".X*-lock"):
        stem = lock.name[1:-5]
        if stem.isdigit():
            used.add(int(stem))
    random.seed()
    for n in list(range(120, 250)):
        if n not in used:
            return n
    raise RuntimeError("no hay display Xvfb libre")


def free_ports(count):
    ports = []
    while len(ports) < count:
        s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        s.bind(("0.0.0.0", 0))
        port = s.getsockname()[1]
        s.close()
        if port not in ports:
            ports.append(port)
    return ports


def kill_popen_own(proc, timeout=5.0):
    """Mata solo el proceso/grupo propio creado con start_new_session."""
    if proc is None:
        return
    if proc.poll() is None:
        try:
            os.killpg(proc.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        except PermissionError:
            proc.terminate()
        try:
            proc.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            try:
                proc.wait(timeout=2)
            except subprocess.TimeoutExpired:
                pass


def http_json(url, timeout=2.0):
    with urllib.request.urlopen(url, timeout=timeout) as r:
        return json.loads(r.read().decode())


# ---------------------------------------------------------------------------
# Fixture HTTP y Xvfb
# ---------------------------------------------------------------------------

class FixtureServer:
    def __init__(self, tmp_dir, ports=None):
        self.tmp_dir = Path(tmp_dir)
        self.tmp_dir.mkdir(parents=True, exist_ok=True)
        self.ports_list = ports or free_ports(3)
        self.ports = dict(zip(("A", "B", "C"), self.ports_list))
        self.origins = {
            k: f"http://{HOSTS[k]}:{self.ports[k]}" for k in ("A", "B", "C")
        }
        self.log_path = self.tmp_dir / "server_requests.jsonl"
        self.log_file = self.tmp_dir / "server.log"
        self.proc = None

    def start(self):
        self._log_fh = open(self.log_file, "w", encoding="utf-8")
        self.proc = subprocess.Popen(
            [
                sys.executable,
                "-u",
                str(FIXTURE_DIR / "server.py"),
                "--ports",
                ",".join(str(self.ports[k]) for k in ("A", "B", "C")),
                "--log",
                str(self.log_path),
            ],
            stdout=self._log_fh,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        deadline = time.monotonic() + 8
        last_err = None
        while time.monotonic() < deadline:
            if self.proc.poll() is not None:
                raise RuntimeError(
                    f"fixture server terminó: {self.log_file.read_text(errors='replace')}"
                )
            try:
                res = http_json(f"http://127.0.0.1:{self.ports['A']}/health", timeout=1)
                if res.get("ok"):
                    self.clear_log()
                    return
            except Exception as exc:  # noqa: BLE001
                last_err = exc
            time.sleep(0.05)
        raise RuntimeError(f"fixture server no arrancó: {last_err}")

    def clear_log(self):
        self.log_path.write_text("", encoding="utf-8")

    def read_requests(self):
        out = []
        try:
            for line in self.log_path.read_text(encoding="utf-8").splitlines():
                if line.strip():
                    out.append(json.loads(line))
        except FileNotFoundError:
            pass
        return out

    def stop(self):
        kill_popen_own(self.proc)
        try:
            self._log_fh.close()
        except Exception:
            pass


class XvfbProcess:
    def __init__(self, tmp_dir):
        self.display_num = free_display()
        self.display = f":{self.display_num}"
        self.tmp_dir = Path(tmp_dir)
        self.log_path = self.tmp_dir / f"xvfb{self.display_num}.log"
        self.proc = None

    def start(self):
        self._log_fh = open(self.log_path, "w", encoding="utf-8")
        self.proc = subprocess.Popen(
            [
                "Xvfb",
                self.display,
                "-screen",
                "0",
                XVFB_RESOLUTION,
                "-nolisten",
                "tcp",
            ],
            stdout=self._log_fh,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        sock = Path(f"/tmp/.X11-unix/X{self.display_num}")
        deadline = time.monotonic() + 8
        while time.monotonic() < deadline:
            if self.proc.poll() is not None:
                raise RuntimeError(
                    f"Xvfb terminó: {self.log_path.read_text(errors='replace')}"
                )
            if sock.exists():
                time.sleep(0.15)
                return
            time.sleep(0.05)
        raise RuntimeError("Xvfb no creó el socket X11")

    def stop(self):
        kill_popen_own(self.proc)
        try:
            self._log_fh.close()
        except Exception:
            pass


# ---------------------------------------------------------------------------
# Entorno aislado y app
# ---------------------------------------------------------------------------

def prepare_run_env(tmp_dir, display, cdp_port, lists_cache=None):
    tmp_dir = Path(tmp_dir)
    dirs = {
        "home": tmp_dir / "home",
        "data": tmp_dir / "data",
        "config": tmp_dir / "config",
        "cache": tmp_dir / "cache",
        "state": tmp_dir / "state",
        "runtime": tmp_dir / "runtime",
    }
    for p in dirs.values():
        p.mkdir(parents=True, exist_ok=True)
    os.chmod(dirs["runtime"], 0o700)
    jup_data = dirs["data"] / "JupiterRust"
    jup_data.mkdir(parents=True, exist_ok=True)

    # Evita que el hilo de Escudos descargue listas de Internet durante el benchmark:
    # reutiliza una caché local >50 KB y con mtime reciente (o genera una válida).
    cache_used = "synthetic"
    source = Path(lists_cache) if lists_cache else Path.home() / ".local/share/JupiterRust/lists-v2.txt"
    target = jup_data / "lists-v2.txt"
    if source.exists() and source.stat().st_size > 50_000:
        shutil.copyfile(source, target)
        cache_used = str(source)
    else:
        chunk = "! Jupiter Rust benchmark cache (sin red)\n"
        lines = [chunk] * (60_000 // len(chunk) + 2)
        lines.append("||doubleclick.net^\n")
        target.write_text("".join(lines), encoding="utf-8")
    now = time.time()
    os.utime(target, (now, now))

    env = os.environ.copy()
    for key in ("WAYLAND_DISPLAY", "JUPITER_OPEN_TABS", "JUPITER_CDP_PORT"):
        env.pop(key, None)
    env.update({
        "DISPLAY": display,
        "HOME": str(dirs["home"]),
        "XDG_DATA_HOME": str(dirs["data"]),
        "XDG_CONFIG_HOME": str(dirs["config"]),
        "XDG_CACHE_HOME": str(dirs["cache"]),
        "XDG_STATE_HOME": str(dirs["state"]),
        "XDG_RUNTIME_DIR": str(dirs["runtime"]),
        "XDG_SESSION_TYPE": "x11",
        "JUPITER_CDP_PORT": str(cdp_port),
        "LD_LIBRARY_PATH": str(APP_BIN.parent)
        + ((":" + env["LD_LIBRARY_PATH"]) if env.get("LD_LIBRARY_PATH") else ""),
    })
    return env, dirs, cache_used


def find_processes_by_binary(binary_path):
    binary_real = os.path.realpath(str(binary_path))
    found = []
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        pid = int(name)
        try:
            exe = os.path.realpath(os.readlink(f"/proc/{pid}/exe"))
        except OSError:
            continue
        if exe == binary_real:
            try:
                cmdline = " ".join(
                    part.decode("utf-8", "replace")
                    for part in Path(f"/proc/{pid}/cmdline").read_bytes().split(b"\0")
                    if part
                )
            except OSError:
                cmdline = ""
            found.append({"pid": pid, "cmdline": cmdline[:300]})
    return found


def launch_app(env, log_path):
    if not APP_BIN.exists():
        raise RuntimeError(f"no existe {APP_BIN}; compila con cargo build --release")
    log_fh = open(log_path, "wb")
    t0 = time.monotonic()
    proc = subprocess.Popen(
        [str(APP_BIN)],
        cwd=REPO_ROOT,
        env=env,
        stdout=log_fh,
        stderr=subprocess.STDOUT,
        start_new_session=True,
    )
    return proc, t0, log_fh


def xdo(env, *args, check=True):
    r = subprocess.run(
        ["xdotool", *args], env=env, capture_output=True, text=True, timeout=15
    )
    if check and r.returncode != 0:
        raise RuntimeError(f"xdotool {' '.join(args)} falló: {r.stderr.strip()}")
    return r


def wait_window(env, t0, timeout=30.0):
    deadline = time.monotonic() + timeout
    last = ""
    while time.monotonic() < deadline:
        r = xdo(env, "search", "--onlyvisible", "--name", "Jupiter Rust", check=False)
        ids = [x.strip() for x in r.stdout.splitlines() if x.strip()]
        if ids:
            return ids[0], time.monotonic() - t0
        time.sleep(0.05)
    raise TimeoutError("no apareció la ventana Jupiter Rust")


def wait_cdp_ready(port, timeout=30.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            pages = cdp.pages(port, timeout=1.0)
            if pages:
                return pages
        except Exception:  # noqa: BLE001
            pass
        time.sleep(0.05)
    raise TimeoutError("CDP no respondió")


def wait_new_page_target(port, previous_ids, timeout=10.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            pages = cdp.pages(port, timeout=1.0)
            new = [p for p in pages if p.get("id") not in previous_ids]
            if new:
                return new[0]
        except Exception:  # noqa: BLE001
            pass
        time.sleep(0.05)
    raise TimeoutError("no apareció target CDP de la nueva pestaña")


def navigate_ui(env, wid, port, url, expected_title, timeout=20.0):
    last_pages = []
    last_error = None
    for attempt in range(2):
        xdo(env, "windowfocus", "--sync", str(wid))
        time.sleep(0.45)
        xdo(env, "key", "--clearmodifiers", "ctrl+l")
        time.sleep(0.4)
        xdo(env, "key", "--clearmodifiers", "ctrl+a")
        xdo(env, "type", "--delay", "10", url)
        time.sleep(0.2)
        xdo(env, "key", "Return")
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            try:
                pages = cdp.pages(port, timeout=1.0)
                last_pages = [(p.get("title"), p.get("url", "")[:80]) for p in pages]
                matches = [
                    p for p in pages
                    if p.get("url", "").startswith(url)
                    and p.get("title") == expected_title
                ]
                if matches:
                    return matches[0]
            except Exception as exc:  # noqa: BLE001
                last_error = str(exc)
            time.sleep(0.1)
        if attempt == 0:
            print(
                f"  [nav] reintento Ctrl+L tras timeout a {url}: {last_pages}",
                flush=True,
            )
    raise TimeoutError(
        f"navegación a {url} no llegó a título {expected_title!r}: {last_pages} ({last_error})"
    )


def open_new_tab_ui(env, wid, port):
    prev = {p["id"] for p in cdp.pages(port)}
    xdo(env, "windowfocus", "--sync", str(wid))
    xdo(env, "key", "--clearmodifiers", "ctrl+t")
    target = wait_new_page_target(port, prev, timeout=10.0)
    # Esperar a que la página interna de nueva pestaña termine de cargar (su
    # <input autofocus> puede robar el foco si Ctrl+L se envía demasiado pronto).
    deadline = time.monotonic() + 8.0
    while time.monotonic() < deadline:
        try:
            current = next(
                (p for p in cdp.pages(port, timeout=1.0) if p.get("id") == target["id"]),
                None,
            )
            if current and current.get("webSocketDebuggerUrl"):
                ready = cdp.evaluate(
                    current["webSocketDebuggerUrl"],
                    "document.readyState",
                    timeout=2.0,
                )
                if ready == "complete":
                    break
        except Exception:  # noqa: BLE001
            pass
        time.sleep(0.1)
    time.sleep(0.45)
    return target


# ---------------------------------------------------------------------------
# Especificaciones esperadas del fixture
# ---------------------------------------------------------------------------

def frame_seed(target, parent):
    return 10 + PAGE_SEEDS[target] * 3 + (ord(parent) - ord("A"))


def calc_value(label, seed, host, port):
    return f"{label}:{seed * 7 + 3}:{host}:{port}"


def fixture_ports_from_origins(origins):
    from urllib.parse import urlparse
    ports = {}
    for k, url in origins.items():
        parsed = urlparse(url)
        ports[k] = parsed.port
    return ports


def expected_fixture(origins):
    ports = fixture_ports_from_origins(origins)
    pages = {}
    frames_by_parent = {}
    all_frames = []
    for label in ("A", "B", "C"):
        next_label = NEXT_LABEL[label]
        frames = []
        for target in FRAMES[label]:
            seed = frame_seed(target, label)
            frame = {
                "from": label,
                "name": target,
                "title": f"JUPITER_FIXTURE_FRAME_{label}_{target}",
                "origin": origins[target],
                "hostname": HOSTS[target],
                "port": str(ports[target]),
                "label": f"frame-{target}-from-{label}",
                "seed": seed,
                "calc": calc_value(
                    f"frame-{target}-from-{label}", seed, HOSTS[target], ports[target]
                ),
                "fetch": f"ok:frame-{target}-from-{label}",
                "ping_listener": target,
            }
            frames.append(frame)
            all_frames.append(frame)
        frames_by_parent[label] = frames
        label_name = f"page-{label}"
        pages[label] = {
            "name": label,
            "title": f"JUPITER_FIXTURE_PAGE_{label}",
            "origin": origins[label],
            "hostname": HOSTS[label],
            "port": str(ports[label]),
            "label": label_name,
            "seed": PAGE_SEEDS[label],
            "calc": calc_value(label_name, PAGE_SEEDS[label], HOSTS[label], ports[label]),
            "fetch": f"ok:{label_name}",
            "cross_label": f"cross-{label}-to-{next_label}",
            "crossFetch": f"ok:cross-{label}-to-{next_label}",
            "cross_listener": next_label,
            "path": PAGE_PATHS[label],
            "frames": frames,
        }
    return {
        "ports": ports,
        "pages": pages,
        "frames_by_parent": frames_by_parent,
        "all_frames": all_frames,
    }


# ---------------------------------------------------------------------------
# Verificación de páginas/iframes/requests
# ---------------------------------------------------------------------------

def verify_pages(port, origins, timeout=15.0):
    expected = expected_fixture(origins)
    checks = []
    states = {}
    pages_now = cdp.pages(port)
    checks.append({
        "check": "page_target_count_3",
        "ok": len(pages_now) == 3,
        "detail": len(pages_now),
    })
    for label, spec in expected["pages"].items():
        url_prefix = spec["origin"] + spec["path"]
        match = [
            p for p in pages_now
            if p.get("url", "").startswith(url_prefix)
        ]
        if not match:
            checks.append({"check": f"target_{label}", "ok": False,
                           "detail": f"sin target para {url_prefix}; targets={[p.get('url') for p in pages_now]}"})
            continue
        target = match[0]
        state = None
        last_err = None
        for attempt in range(2):
            try:
                state = cdp.evaluate(
                    target["webSocketDebuggerUrl"],
                    "window.__jupFixtureReady()",
                    timeout=timeout,
                )
                break
            except Exception as exc:  # noqa: BLE001
                last_err = str(exc)
                time.sleep(0.3)
        if state is None:
            checks.append({"check": f"ready_{label}", "ok": False, "detail": last_err})
            continue
        states[label] = state
        page_checks = [
            ("kind", state.get("kind") == "page", state.get("kind")),
            ("name", state.get("name") == label, state.get("name")),
            ("title", state.get("title") == spec["title"], state.get("title")),
            ("origin", state.get("origin") == spec["origin"], state.get("origin")),
            ("hostname", state.get("hostname") == spec["hostname"], state.get("hostname")),
            ("port", state.get("port") == spec["port"], state.get("port")),
            ("calc", state.get("calc") == spec["calc"], state.get("calc")),
            ("inlineRan", state.get("inlineRan") == 1, state.get("inlineRan")),
            ("domOk", state.get("domOk") is True, state.get("domOk")),
            ("fetch", state.get("fetch") == spec["fetch"], state.get("fetch")),
            ("crossFetch", state.get("crossFetch") == spec["crossFetch"], state.get("crossFetch")),
            ("ready", state.get("ready") is True, state.get("ready")),
        ]
        for name, ok, detail in page_checks:
            checks.append({"check": f"page_{label}_{name}", "ok": bool(ok), "detail": detail})
        frames = state.get("frames") or []
        checks.append({"check": f"page_{label}_frame_count", "ok": len(frames) == len(spec["frames"]),
                       "detail": len(frames)})
        for fspec in spec["frames"]:
            found = next(
                (f for f in frames if f.get("from") == fspec["from"] and f.get("name") == fspec["name"]),
                None,
            )
            if not found:
                checks.append({"check": f"page_{label}_frame_{fspec['name']}", "ok": False,
                               "detail": "ausente"})
                continue
            fchecks = [
                ("origin", found.get("origin") == fspec["origin"], found.get("origin")),
                ("messageOrigin", found.get("messageOrigin") == fspec["origin"], found.get("messageOrigin")),
                ("title", found.get("title") == fspec["title"], found.get("title")),
                ("calc", found.get("calc") == fspec["calc"], found.get("calc")),
                ("fetch", found.get("fetch") == fspec["fetch"], found.get("fetch")),
            ]
            for fname, ok, detail in fchecks:
                checks.append({
                    "check": f"page_{label}_frame_{fspec['name']}_{fname}",
                    "ok": bool(ok),
                    "detail": detail,
                })
    return {"ok": all(c["ok"] for c in checks), "checks": checks, "states": states, "expected": expected}


def verify_server_requests(requests, expected):
    checks = []
    # Documentos principales
    for label, spec in expected["pages"].items():
        ok = any(
            r["listener"] == label
            and r["path"] == spec["path"]
            and r.get("status") == 200
            for r in requests
        )
        checks.append({"check": f"req_page_{label}", "ok": ok,
                       "detail": f"{spec['path']} listener {label}"})
    # Iframes cross-site
    for fspec in expected["all_frames"]:
        from urllib.parse import urlparse, parse_qs
        ok = False
        for r in requests:
            u = urlparse(r["path"])
            qs = parse_qs(u.query)
            if (
                u.path == "/frame.html"
                and r["listener"] == fspec["name"]
                and r.get("status") == 200
                and qs.get("from", [""])[0] == fspec["from"]
                and qs.get("name", [""])[0] == fspec["name"]
            ):
                ok = True
                break
        checks.append({"check": f"req_frame_{fspec['from']}_{fspec['name']}",
                       "ok": ok, "detail": fspec["origin"] + "/frame.html"})
    # Pings same-origin y cross-origin
    ping_clients = []
    for label, spec in expected["pages"].items():
        ping_clients.append((f"page-{label}", spec["fetch"], label))
        ping_clients.append((spec["cross_label"], spec["crossFetch"], spec["cross_listener"]))
    for fspec in expected["all_frames"]:
        ping_clients.append((fspec["label"], fspec["fetch"], fspec["name"]))
    from urllib.parse import urlparse, parse_qs
    ping_requests = []
    for r in requests:
        u = urlparse(r["path"])
        if u.path == "/api/ping":
            qs = parse_qs(u.query)
            ping_requests.append((qs.get("client", [""])[0], r["listener"], r.get("status")))
    for client, expected_fetch, listener in ping_clients:
        ok = any(
            c == client and l == listener and st == 200
            for c, l, st in ping_requests
        )
        checks.append({"check": f"req_ping_{client}", "ok": ok,
                       "detail": f"listener {listener}"})
    js_count = sum(
        1 for r in requests if urlparse(r["path"]).path == "/fixture.js" and r.get("status") == 200
    )
    checks.append({"check": "req_fixture_js", "ok": js_count >= 1, "detail": js_count})
    bad = [
        {"path": r["path"], "status": r.get("status"), "listener": r["listener"]}
        for r in requests
        if r.get("status", 0) >= 400 and r.get("path") != "/favicon.ico"
    ]
    checks.append({"check": "req_no_http_errors", "ok": len(bad) == 0, "detail": bad[:10]})
    summary = {
        "total_requests": len(requests),
        "fixture_js_requests": js_count,
        "page_doc_requests": sum(
            1 for r in requests if r["path"] in PAGE_PATHS.values()
        ),
        "frame_doc_requests": sum(
            1 for r in requests if urlparse(r["path"]).path == "/frame.html"
        ),
        "ping_requests": len(ping_requests),
        "http_errors": len(bad),
        "paths": sorted(set(urlparse(r["path"]).path for r in requests)),
    }
    return {"ok": all(c["ok"] for c in checks), "checks": checks, "summary": summary}


# ---------------------------------------------------------------------------
# Snapshot / medición de procesos propios
# ---------------------------------------------------------------------------

def read_proc_stat(pid):
    try:
        data = Path(f"/proc/{pid}/stat").read_text(encoding="utf-8", errors="replace")
    except OSError:
        return None
    rparen = data.rfind(")")
    if rparen == -1:
        return None
    comm = data[data.find("(") + 1:rparen]
    rest = data[rparen + 2:].split()
    try:
        return {
            "pid": pid,
            "comm": comm,
            "state": rest[0],
            "ppid": int(rest[1]),
            "pgrp": int(rest[2]),
            "session": int(rest[3]),
            "ticks": int(rest[11]) + int(rest[12]),
        }
    except (IndexError, ValueError):
        return None


def all_procs_stat():
    procs = {}
    for name in os.listdir("/proc"):
        if name.isdigit():
            pid = int(name)
            st = read_proc_stat(pid)
            if st:
                procs[pid] = st
    return procs


def read_proc_mem(pid):
    values = {
        "rss_kb": 0, "pss_kb": 0, "private_kb": 0,
        "shared_clean_kb": 0, "shared_dirty_kb": 0,
    }
    try:
        with open(f"/proc/{pid}/smaps_rollup", "r", encoding="utf-8", errors="replace") as fh:
            for line in fh:
                if ":" not in line:
                    continue
                key, raw = line.split(":", 1)
                key = key.strip()
                try:
                    kb = int(raw.strip().split()[0])
                except (IndexError, ValueError):
                    continue
                if key == "Rss":
                    values["rss_kb"] = kb
                elif key == "Pss":
                    values["pss_kb"] = kb
                elif key.startswith("Private_"):
                    values["private_kb"] += kb
                elif key == "Shared_Clean":
                    values["shared_clean_kb"] = kb
                elif key == "Shared_Dirty":
                    values["shared_dirty_kb"] = kb
    except OSError:
        pass
    return values


def read_threads(pid):
    try:
        for line in Path(f"/proc/{pid}/status").read_text(
            encoding="utf-8", errors="replace"
        ).splitlines():
            if line.startswith("Threads:"):
                return int(line.split()[1])
    except (OSError, ValueError):
        pass
    return 0


def read_cmdline_parts(pid):
    try:
        raw = Path(f"/proc/{pid}/cmdline").read_bytes()
        return [p.decode("utf-8", "replace") for p in raw.split(b"\0") if p]
    except OSError:
        return []


def proc_exe(pid):
    try:
        return os.path.realpath(os.readlink(f"/proc/{pid}/exe"))
    except OSError:
        return ""


RELEVANT_SWITCHES = (
    "disable-features", "enable-features", "renderer-process-limit",
    "site-per-process", "process-per-site", "process-per-tab",
    "disable-site-isolation-trials",
)


def _relevant_switches(parts):
    out = {}
    for part in parts[1:]:
        if part.startswith("--"):
            if "=" in part:
                k, v = part[2:].split("=", 1)
            else:
                k, v = part[2:], ""
            if k in RELEVANT_SWITCHES:
                out[k] = v
    return out


def own_process_snapshot(root_pid, app_bin=APP_BIN):
    """Todos los procesos jupiter-rs de nuestra instancia (por sesión/descendientes/exe)."""
    procs = all_procs_stat()
    children = {}
    for pid, st in procs.items():
        children.setdefault(st["ppid"], []).append(pid)
    descendants = set()
    pending = [root_pid]
    while pending:
        pid = pending.pop()
        if pid in descendants:
            continue
        descendants.add(pid)
        pending.extend(children.get(pid, []))
    binary_real = os.path.realpath(str(app_bin))
    selected = []
    for pid, st in procs.items():
        if st["state"] == "Z":
            continue
        exe = proc_exe(pid)
        in_own_tree = (
            pid == root_pid
            or pid in descendants
            or st["pgrp"] == root_pid
            or st["session"] == root_pid
        )
        if exe == binary_real and (in_own_tree or st["session"] == root_pid):
            selected.append(pid)
        elif pid in descendants and st["comm"] == "jupiter-rs":
            selected.append(pid)
    rows = []
    for pid in sorted(selected):
        st = procs[pid]
        parts = read_cmdline_parts(pid)
        cmdline = " ".join(parts)
        ptype = "browser"
        subtype = ""
        for part in parts[1:]:
            if part.startswith("--type="):
                ptype = part.split("=", 1)[1]
            elif part.startswith("--utility-sub-type="):
                subtype = part.split("=", 1)[1]
        switches = {}
        if ptype == "browser":
            for part in parts[1:]:
                if part.startswith("--"):
                    if "=" in part:
                        k, v = part[2:].split("=", 1)
                        switches[k] = v
                    else:
                        switches[part[2:]] = ""
        mem = read_proc_mem(pid)
        rows.append({
            "pid": pid,
            "ppid": st["ppid"],
            "pgrp": st["pgrp"],
            "session": st["session"],
            "comm": st["comm"],
            "exe": proc_exe(pid),
            "type": ptype,
            "cmdline_type": ptype,
            "cdp_type": None,
            "subtype": subtype,
            "threads": read_threads(pid),
            "rss_kb": mem["rss_kb"],
            "pss_kb": mem["pss_kb"],
            "private_kb": mem["private_kb"],
            "shared_clean_kb": mem["shared_clean_kb"],
            "shared_dirty_kb": mem["shared_dirty_kb"],
            "ticks": st["ticks"],
            "cmdline": cmdline,
            "switches": switches,
            "relevant_switches": _relevant_switches(parts),
            "cmdline_parts": parts if ptype == "browser" else None,
        })
    return rows


def total_mem(rows):
    totals = {
        "pss_kb": 0, "rss_kb": 0, "private_kb": 0,
        "shared_clean_kb": 0, "shared_dirty_kb": 0, "threads": 0,
    }
    for r in rows:
        for k in totals:
            if k == "threads":
                totals[k] += r["threads"]
            else:
                totals[k] += r[k]
    return totals


def mem_mib(rows):
    t = total_mem(rows)
    return {
        "pss_mib": round(t["pss_kb"] / 1024.0, 2),
        "rss_mib": round(t["rss_kb"] / 1024.0, 2),
        "private_mib": round(t["private_kb"] / 1024.0, 2),
        "shared_clean_mib": round(t["shared_clean_kb"] / 1024.0, 2),
        "shared_dirty_mib": round(t["shared_dirty_kb"] / 1024.0, 2),
        "threads": t["threads"],
    }


def process_type_counts(rows):
    counts = {}
    for r in rows:
        key = r["type"]
        if key == "utility" and r["subtype"]:
            key = f"utility:{r['subtype']}"
        counts[key] = counts.get(key, 0) + 1
    return counts


def summarize_processes(rows):
    return [
        {
            "pid": r["pid"],
            "ppid": r["ppid"],
            "type": r["type"],
            "cmdline_type": r.get("cmdline_type"),
            "cdp_type": r.get("cdp_type"),
            "subtype": r["subtype"],
            "comm": r["comm"],
            "threads": r["threads"],
            "pss_mib": round(r["pss_kb"] / 1024.0, 2),
            "rss_mib": round(r["rss_kb"] / 1024.0, 2),
            "private_mib": round(r["private_kb"] / 1024.0, 2),
            "cpu_pct_one_core": round(r.get("cpu_pct", 0.0), 2),
            "cmdline_prefix": r["cmdline"][:180],
        }
        for r in rows
    ]


def apply_cdp_process_types(rows, proc_info):
    by_pid = {}
    for entry in proc_info or []:
        try:
            by_pid[int(entry["id"])] = entry.get("type", "")
        except (KeyError, TypeError, ValueError):
            continue
    for r in rows:
        cdp_t = by_pid.get(r["pid"])
        if not cdp_t:
            continue
        r["cdp_type"] = cdp_t
        if cdp_t == "browser":
            r["type"] = "browser"
        elif cdp_t == "GPU":
            r["type"] = "gpu"
        elif cdp_t == "renderer":
            r["type"] = "renderer"
        elif "." in cdp_t:
            r["type"] = "utility"
            r["subtype"] = cdp_t
        else:
            r["type"] = cdp_t.lower()


def merge_effective_switches(rows):
    disable = set()
    enable = set()
    others = {}
    for r in rows:
        for key, val in (r.get("relevant_switches") or {}).items():
            if key == "disable-features":
                disable.update(x for x in val.split(",") if x)
            elif key == "enable-features":
                enable.update(x for x in val.split(",") if x)
            else:
                others[key] = val
    out = {}
    if disable:
        out["disable-features"] = sorted(disable)
    if enable:
        out["enable-features"] = sorted(enable)
    out.update(others)
    return out


def measure_window(root_pid, seconds, app_bin=APP_BIN, cdp_port=None):
    t0 = time.monotonic()
    rows0 = own_process_snapshot(root_pid, app_bin)
    sleep_until = time.monotonic() + seconds
    time.sleep(max(0.0, sleep_until - time.monotonic()))
    t1 = time.monotonic()
    rows1 = own_process_snapshot(root_pid, app_bin)
    elapsed = t1 - t0
    proc_info = cdp.process_info(cdp_port) if cdp_port else []
    apply_cdp_process_types(rows1, proc_info)
    ticks0 = {r["pid"]: r["ticks"] for r in rows0}
    new_pids = []
    delta_total = 0
    for r in rows1:
        if r["pid"] in ticks0:
            delta = r["ticks"] - ticks0[r["pid"]]
        else:
            delta = 0
            new_pids.append(r["pid"])
        delta_total += delta
        r["cpu_pct"] = (delta / CLK_TCK / elapsed * 100.0) if elapsed > 0 else 0.0
    exited_pids = sorted(set(ticks0) - {r["pid"] for r in rows1})
    cpu_seconds = delta_total / CLK_TCK
    cpu_pct_one_core = (cpu_seconds / elapsed * 100.0) if elapsed > 0 else 0.0
    mem = mem_mib(rows1)
    browser = next((r for r in rows1 if r["type"] == "browser"), None)
    result = {
        "window_seconds_requested": seconds,
        "elapsed_seconds": round(elapsed, 3),
        "processes": len(rows1),
        "threads": mem["threads"],
        "pss_mib": mem["pss_mib"],
        "rss_mib": mem["rss_mib"],
        "private_mib": mem["private_mib"],
        "shared_clean_mib": mem["shared_clean_mib"],
        "shared_dirty_mib": mem["shared_dirty_mib"],
        "cpu_seconds": round(cpu_seconds, 4),
        "cpu_pct_one_core": round(cpu_pct_one_core, 3),
        "process_types": process_type_counts(rows1),
        "renderer_processes": sum(1 for r in rows1 if r["type"] == "renderer"),
        "new_pids": new_pids,
        "exited_pids": exited_pids,
        "per_process": summarize_processes(rows1),
        "browser_pid": browser["pid"] if browser else None,
        "browser_cmdline": browser["cmdline"] if browser else None,
        "browser_switches": browser["switches"] if browser else {},
        "browser_cmdline_parts": browser["cmdline_parts"] if browser else None,
        "effective_switches": merge_effective_switches(rows1),
        "cdp_process_info": proc_info,
        "snapshot_start_mem_mib": mem_mib(rows0),
    }
    return result


def terminate_app(proc, root_pid, app_bin=APP_BIN):
    """Mata solo los procesos propios de esta app y devuelve PIDs huérfanos restantes."""
    pids = {r["pid"] for r in own_process_snapshot(root_pid, app_bin)}
    if proc is not None and proc.poll() is None:
        try:
            os.killpg(proc.pid, signal.SIGTERM)
        except (ProcessLookupError, PermissionError):
            pass
    for pid in pids:
        try:
            os.kill(pid, signal.SIGTERM)
        except (ProcessLookupError, PermissionError):
            pass
    deadline = time.monotonic() + 4
    while time.monotonic() < deadline:
        remaining = {r["pid"] for r in own_process_snapshot(root_pid, app_bin)}
        if not remaining and (proc is None or proc.poll() is not None):
            break
        time.sleep(0.05)
    remaining = {r["pid"] for r in own_process_snapshot(root_pid, app_bin)}
    if remaining or (proc is not None and proc.poll() is None):
        try:
            os.killpg(root_pid, signal.SIGKILL)
        except (ProcessLookupError, PermissionError):
            pass
        for pid in remaining:
            try:
                os.kill(pid, signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass
        if proc is not None:
            try:
                proc.wait(timeout=2)
            except subprocess.TimeoutExpired:
                pass
        time.sleep(0.1)
    leftover = sorted(r["pid"] for r in own_process_snapshot(root_pid, app_bin))
    return leftover


# ---------------------------------------------------------------------------
# Resumen estadístico
# ---------------------------------------------------------------------------

def stat_summary(values):
    vals = [float(v) for v in values]
    if not vals:
        return None
    mean = statistics.mean(vals)
    std = statistics.stdev(vals) if len(vals) > 1 else 0.0
    variance = statistics.variance(vals) if len(vals) > 1 else 0.0
    return {
        "n": len(vals),
        "mean": round(mean, 3),
        "std": round(std, 3),
        "variance": round(variance, 4),
        "min": round(min(vals), 3),
        "max": round(max(vals), 3),
        "values": [round(v, 3) for v in vals],
    }


def summarize_runs(runs):
    def collect(getter):
        out = []
        for r in runs:
            try:
                v = getter(r)
                if v is not None:
                    out.append(v)
            except Exception:  # noqa: BLE001
                pass
        return out

    fields = {
        "processes": lambda r: r["measurement"]["processes"],
        "threads": lambda r: r["measurement"]["threads"],
        "renderer_processes": lambda r: r["measurement"]["renderer_processes"],
        "pss_mib": lambda r: r["measurement"]["pss_mib"],
        "rss_mib": lambda r: r["measurement"]["rss_mib"],
        "private_mib": lambda r: r["measurement"]["private_mib"],
        "cpu_pct_one_core": lambda r: r["measurement"]["cpu_pct_one_core"],
        "cpu_seconds": lambda r: r["measurement"]["cpu_seconds"],
        "window_ready_seconds": lambda r: r["startup"]["window_ready_seconds"],
        "cdp_ready_seconds": lambda r: r["startup"]["cdp_ready_seconds"],
        "fixture_ready_seconds": lambda r: r["startup"]["fixture_ready_seconds"],
    }
    return {k: stat_summary(collect(fn)) for k, fn in fields.items()}
