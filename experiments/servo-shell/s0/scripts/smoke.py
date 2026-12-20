#!/usr/bin/env python3
"""Orquesta el smoke test S0 de Servo en Xvfb aislado.

Escenarios:
- local:    file://<pages>/s0-fixture.html
- http:     http://127.0.0.1:<puerto>/s0-fixture.html (servidor Python local)
- selftest: --self-test (foco JS + rueda e IME sintéticos vía API de Servo)

Para local/http: mide arranque (spawn -> load Complete), espera 2 s, mide
PSS/RSS/privada/CPU en reposo durante `--measure-seconds` (defecto 4), y luego
intenta entrada real con xdotool dentro del Xvfb (teclado y rueda) para
comprobar los eventos de título en el log. No deja procesos colgados.
"""
import argparse
import functools
import json
import os
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "servo-s0-shell"
PAGES = ROOT / "pages"
MEASURE = ROOT / "scripts" / "measure.py"
DEFAULT_OUT = ROOT / "results"

SNAPSHOT_JS = (
    "(function(){"
    "var q=document.getElementById('q'),b=document.getElementById('btn');"
    "var qr=q?q.getBoundingClientRect():null,br=b?b.getBoundingClientRect():null;"
    "return JSON.stringify({title:document.title,url:location.href,"
    "scrollY:Math.round(window.scrollY),"
    "input:q?q.value:'',clicks:window.__s0Clicks||0,"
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


def pick_display(start=90):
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


def run_measure(root_pid, interval, json_path):
    cmd = [
        sys.executable,
        str(MEASURE),
        "--pid",
        str(root_pid),
        "--interval",
        str(interval),
        "--json-out",
        str(json_path),
    ]
    result = subprocess.run(cmd, capture_output=True, text=True, timeout=interval + 20)
    if result.returncode != 0:
        return {"error": result.stderr or result.stdout, "returncode": result.returncode}
    try:
        return json.loads(result.stdout)
    except json.JSONDecodeError as exc:
        return {"error": f"JSON inválido de measure.py: {exc}", "raw": result.stdout}


def xdotool_env(env, display):
    out = dict(env)
    out["DISPLAY"] = display
    return out


def run_xdotool(args, env, timeout=5):
    try:
        result = subprocess.run(
            ["xdotool", *args],
            env=env,
            capture_output=True,
            text=True,
            timeout=timeout,
        )
        return result.returncode, result.stdout.strip(), result.stderr.strip()
    except Exception as exc:  # noqa: BLE001
        return 127, "", str(exc)


def run_scenario(name, mode, args, out_dir, http_port=None):
    tempdir = Path(tempfile.mkdtemp(prefix=f"servo-s0-{name}-", dir="/tmp/opencode"))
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
    # En Xvfb sin GPU real lo habitual es llvmpipe; se puede desactivar con
    # LIBGL_ALWAYS_SOFTWARE=0 en el entorno del script.
    env.setdefault("LIBGL_ALWAYS_SOFTWARE", "1")

    display = pick_display(90 + (0 if name.startswith("local") else 10))
    xvfb = None
    http_server = None
    shell = None
    collector = None
    result = {
        "scenario": name,
        "mode": mode,
        "display": display,
        "multiprocess": bool(args.multiprocess),
        "ok": False,
    }

    try:
        env["DISPLAY"] = display
        xvfb = start_xvfb(env, display)

        if mode == "local":
            url = (PAGES / "s0-fixture.html").as_uri()
        elif mode == "http":
            http_server, port = start_http_server()
            url = f"http://127.0.0.1:{port}/s0-fixture.html"
        elif mode == "selftest":
            url = (PAGES / "s0-fixture.html").as_uri()
        else:
            raise ValueError(f"modo desconocido: {mode}")
        result["url"] = url

        cmd = [
            str(BIN),
            "--width",
            "1024",
            "--height",
            "768",
            "--post-load-js",
            SNAPSHOT_JS,
            url,
        ]
        if args.multiprocess:
            cmd.insert(-1, "--multiprocess")
        if mode == "selftest":
            cmd.insert(-1, "--self-test")
        else:
            cmd.insert(-1, "--exit-after-seconds")
            cmd.insert(-1, str(args.hold_seconds))
        result["command"] = cmd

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
        collector = LineCollector(shell.stdout)

        found_window = wait_for_line(
            collector, lambda l: "S0_EVENT window_ready" in l, timeout=15.0
        )
        result["window_ready_seconds"] = (
            round(found_window[0] - start_monotonic, 3) if found_window else None
        )

        found_load = wait_for_line(
            collector, lambda l: l.startswith("S0_EVENT load Complete"), timeout=25.0
        )
        if found_load:
            result["load_complete_seconds"] = round(found_load[0] - start_monotonic, 3)
        else:
            result["load_complete_seconds"] = None
            result["error"] = "no llegó S0_EVENT load Complete dentro de 25 s"

        if mode == "selftest":
            found_selftest = wait_for_line(
                collector, lambda l: l.startswith("S0_SELFTEST "), timeout=20.0
            )
            if found_selftest:
                result["selftest_seconds"] = round(found_selftest[0] - start_monotonic, 3)
                result["selftest_line"] = found_selftest[1]
                payload = found_selftest[1].split(" ", 1)[1].strip()
                try:
                    result["selftest_json"] = json.loads(payload)
                except json.JSONDecodeError:
                    result["selftest_raw"] = payload
            else:
                result["error"] = "no llegó S0_SELFTEST dentro de 20 s"
            try:
                shell.wait(timeout=8.0)
                result["exit_code"] = shell.returncode
            except subprocess.TimeoutExpired:
                result["exit_code"] = None
                result["error"] = result.get("error", "") + " proceso no salió tras self-test"
        elif found_load and shell.poll() is None:
            time.sleep(2.0)
            json_path = out_dir / f"{name}.metrics.json"
            result["metrics"] = run_measure(shell.pid, args.measure_seconds, json_path)
            result["metrics"]["json_file"] = str(json_path)

            if not args.no_input and mode in ("local", "http"):
                env_x = xdotool_env(env, display)
                # Buscar la ventana creada por winit.
                rc, out, err = run_xdotool(["search", "--name", "Jupiter Servo S0"], env_x)
                window_id = out.splitlines()[-1] if rc == 0 and out else None
                result["xdotool_window_id"] = window_id
                if window_id:
                    # Coordenadas reales del input y botón desde el snapshot JS inicial.
                    initial_eval = None
                    for _, line in collector.snapshot():
                        if line.startswith("S0_EVAL {"):
                            try:
                                initial_eval = json.loads(line[len("S0_EVAL ") :])
                            except json.JSONDecodeError:
                                pass
                    result["initial_snapshot"] = initial_eval
                    q_center = (initial_eval or {}).get("qCenter") or {"x": 100, "y": 110}
                    btn_center = (initial_eval or {}).get("btnCenter") or {"x": 400, "y": 112}
                    result["xdotool_q_center"] = q_center
                    result["xdotool_btn_center"] = btn_center

                    run_xdotool(["windowfocus", "--sync", window_id], env_x)
                    focus_click = run_xdotool(
                        [
                            "mousemove",
                            "--window",
                            window_id,
                            str(q_center["x"]),
                            str(q_center["y"]),
                            "click",
                            "1",
                        ],
                        env_x,
                    )
                    result["xdotool_focus_click_rc"] = focus_click[0]
                    type_rc = run_xdotool(["type", "--delay", "60", "hola"], env_x)
                    result["xdotool_type_rc"] = type_rc[0]
                    result["xdotool_type_stderr"] = type_rc[2]
                    time.sleep(1.0)
                    button_click = run_xdotool(
                        [
                            "mousemove",
                            "--window",
                            window_id,
                            str(btn_center["x"]),
                            str(btn_center["y"]),
                            "click",
                            "1",
                        ],
                        env_x,
                    )
                    result["xdotool_button_click_rc"] = button_click[0]
                    time.sleep(0.8)
                    move_rc = run_xdotool(
                        ["mousemove", "--window", window_id, "500", "400"], env_x
                    )
                    result["xdotool_mousemove_rc"] = move_rc[0]
                    wheel_rc = run_xdotool(
                        ["click", "--repeat", "5", "--delay", "60", "5"], env_x
                    )
                    result["xdotool_wheel_rc"] = wheel_rc[0]
                    result["xdotool_wheel_stderr"] = wheel_rc[2]
                    time.sleep(1.5)
                else:
                    result["xdotool_error"] = err or "ventana no encontrada"

            # Esperar salida natural por --exit-after-seconds.
            try:
                shell.wait(timeout=args.hold_seconds + 10.0)
                result["exit_code"] = shell.returncode
            except subprocess.TimeoutExpired:
                result["exit_code"] = None
                result["error"] = (
                    result.get("error", "") + " proceso no salió a tiempo; se termina el grupo"
                )
        else:
            # Falló la carga o el proceso ya murió.
            try:
                shell.wait(timeout=2.0)
            except subprocess.TimeoutExpired:
                pass
            result["exit_code"] = shell.returncode

        # Dar un instante al lector para vaciar el pipe.
        time.sleep(0.2)
        lines = collector.snapshot() if collector else []
        log_text = "\n".join(line for _, line in lines)
        result["events"] = {
            "titles": [l for _, l in lines if l.startswith("S0_EVENT title ")],
            "loads": [l for _, l in lines if l.startswith("S0_EVENT load ")],
            "evals": [l for _, l in lines if l.startswith("S0_EVAL ")],
            "consoles": [l for _, l in lines if l.startswith("S0_CONSOLE ")],
            "errors": [
                l
                for _, l in lines
                if l.startswith("S0_ERROR") or l.startswith("S0_WARN")
            ],
            "panics": [
                l
                for _, l in lines
                if "panicked at" in l or l.startswith("thread '") and "panicked" in l
            ],
        }
        result["input_observed"] = any("input=hola" in t for t in result["events"]["titles"])
        result["scroll_observed"] = any(
            "scroll=" in t and "scroll=0" not in t for t in result["events"]["titles"]
        )
        result["click_observed"] = any(
            "clicks=1" in t for t in result["events"]["titles"]
        )
        if mode == "selftest":
            sj = result.get("selftest_json") or {}
            result["ok"] = bool(
                found_load
                and result.get("selftest_line")
                and isinstance(sj, dict)
                and sj.get("input") == "motor"
                and (sj.get("scrollY") or 0) > 0
            )
        else:
            result["ok"] = bool(
                found_window
                and found_load
                and result.get("metrics", {}).get("pss_mib")
                and (args.no_input or result["input_observed"] or not result.get("xdotool_window_id"))
            )

        (out_dir / f"{name}.log").write_text(log_text + "\n", encoding="utf-8")
        result["log_file"] = str(out_dir / f"{name}.log")
        result["elapsed_seconds"] = round(time.monotonic() - start_monotonic, 3)
        result["started_wall"] = start_wall
    except Exception as exc:  # noqa: BLE001
        result["error"] = f"{type(exc).__name__}: {exc}"
        if collector is not None:
            (out_dir / f"{name}.log").write_text(collector.text() + "\n", encoding="utf-8")
            result["log_file"] = str(out_dir / f"{name}.log")
    finally:
        terminate_group(shell, grace=3.0)
        if xvfb is not None:
            terminate_group(xvfb, grace=2.0)
        if http_server is not None:
            http_server.shutdown()
            http_server.server_close()
        shutil.rmtree(tempdir, ignore_errors=True)

    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--scenario",
        choices=["all", "local", "http", "selftest"],
        default="all",
        help="Escenario(s) a ejecutar",
    )
    parser.add_argument(
        "--measure-seconds",
        type=float,
        default=4.0,
        help="Ventana de medición de CPU en reposo",
    )
    parser.add_argument(
        "--hold-seconds",
        type=int,
        default=16,
        help="--exit-after-seconds del shell en escenarios de medición",
    )
    parser.add_argument("--no-input", action="store_true", help="No usar xdotool")
    parser.add_argument(
        "--multiprocess",
        action="store_true",
        help="Pasar --multiprocess al shell",
    )
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=DEFAULT_OUT,
        help="Directorio de logs/métricas",
    )
    args = parser.parse_args()

    if not BIN.exists():
        print(f"ERROR: no existe {BIN}; ejecuta antes scripts/build.sh", file=sys.stderr)
        return 2
    if shutil.which("Xvfb") is None:
        print("ERROR: falta Xvfb", file=sys.stderr)
        return 2
    args.out_dir.mkdir(parents=True, exist_ok=True)

    wanted = (
        ["local", "http", "selftest"]
        if args.scenario == "all"
        else [args.scenario]
    )
    results = []
    suffix = "-mp" if args.multiprocess else ""
    for mode in wanted:
        name = f"{mode}{suffix}"
        print(f"== ejecutando escenario {name} ==", file=sys.stderr, flush=True)
        result = run_scenario(name, mode, args, args.out_dir)
        results.append(result)
        (args.out_dir / f"{name}.result.json").write_text(
            json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
        print(json.dumps(result, indent=2, ensure_ascii=False))

    summary = {
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "scenarios": results,
    }
    (args.out_dir / f"_summary{suffix}.json").write_text(
        json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    return 0 if all(item.get("ok") for item in results) else 1


if __name__ == "__main__":
    sys.exit(main())
