#!/usr/bin/env python3
"""Smoke S2c de Servo (Memory Saver/page_state + Escudos reales + paleta) en Xvfb aislado.

Escenarios:
- s2c / s2c-mp: 3 pestañas de la fixture local con formulario y scroll; duerme las
  2 inactivas con --sleep-after-secs 2, comprueba estado Sleeping/ventana con
  "2 dormidas", despierta con Ctrl+2/3 y verifica restauración de input+scroll
  (page_state::restore_script) y estado; deja una dormida, sale con Ctrl+Q y
  comprueba session.txt + --restore-session --no-sleep (0 dormidas en 2,5 s).
- shields: fixture HTTP con banner de cookies, /ads/banner_s2c.js y
  /ad-banner-s2c.png; bloqueo real de red (hits del servidor), contadores y
  página jupiter://shields, cosméticos/cookies ocultos, allowlist on/off real,
  y prueba del script YouTube (youtube::YT_ADBLOCK_SCRIPT) en fixture local vía
  --post-load-js. También con --multiprocess en shields-mp.
- palette: acciones activate/newtab/bookmarks-bar por puente de consola.
- measure-sleep / measure-sleep-mp: 3 pestañas (fixture con input+scroll),
  medición PSS/RSS/privada/CPU despiertas y luego con 2 dormidas usando
  scripts/measure.py (mismo protocolo), y verificación de despertar.

Aislamiento: Xvfb en display libre, HOME/XDG temporales bajo
/tmp/opencode/s2c-home, marcador JUPITER_S2C_TEST=1 en todos los procesos y
limpieza exclusivamente de los grupos propios (start_new_session). No toca
ventanas reales de DISPLAY=:0.0.
"""
import argparse
import functools
import json
import os
import re
import shutil
import subprocess
import sys
import threading
import time
from base64 import b64decode
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS = ROOT / "scripts"
sys.path.insert(0, str(SCRIPTS))
import smoke_s2b as base  # noqa: E402

# Reapuntar el módulo base al marcador/aislamiento de S2c.
base.TEST_MARKER = b"JUPITER_S2C_TEST=1"
base.S2_HOME_BASE = Path("/tmp/opencode/s2c-home")
base.DEFAULT_OUT = ROOT / "results-s2c"

BIN = base.BIN
PAGES = ROOT / "pages"
MEASURE = SCRIPTS / "measure.py"
DEFAULT_OUT = ROOT / "results-s2c"
VIEW_W = 1024
VIEW_H = 768
MEMORY_URL = (PAGES / "s2c-memory-fixture.html").resolve().as_uri()
PNG_1X1 = b64decode(
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
)
YT_SCRIPT_CONST = re.compile(
    r'pub const YT_ADBLOCK_SCRIPT: &str = r#"(.*?)"#;',
    re.S,
)
Checks = base.Checks


def new_temp_dir(prefix):
    tempdir, env = base.new_temp_dir(prefix)
    env.pop("JUPITER_S2B_TEST", None)
    env["JUPITER_S2C_TEST"] = "1"
    return tempdir, env


def pick_display():
    return base.pick_display(86)


def start_s2c_http_server():
    hits = []

    class Handler(SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=str(PAGES), **kwargs)

        def log_message(self, fmt, *args):
            pass

        def do_GET(self):
            path = self.path.split("?", 1)[0]
            hits.append(self.path)
            try:
                if path.startswith("/ads/banner_"):
                    body = b"window.__s2cAdScript = true;"
                    self.send_response(200)
                    self.send_header("Content-Type", "application/javascript")
                    self.send_header("Cache-Control", "no-store")
                    self.send_header("Content-Length", str(len(body)))
                    self.end_headers()
                    self.wfile.write(body)
                    return
                if path.startswith("/ad-banner-"):
                    self.send_response(200)
                    self.send_header("Content-Type", "image/png")
                    self.send_header("Cache-Control", "no-store")
                    self.send_header("Content-Length", str(len(PNG_1X1)))
                    self.end_headers()
                    self.wfile.write(PNG_1X1)
                    return
                super().do_GET()
            except (BrokenPipeError, ConnectionResetError):
                pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    return server, server.server_address[1], hits


def lines_of(run):
    return [line for _, line in run.collector.snapshot()]


def lines_since(run, start_index):
    return [line for _, line in run.collector.snapshot()[start_index:]]


def collect_extra(run):
    lines = lines_of(run)
    return {
        "sleeps": [line for line in lines if line.startswith("S2_EVENT tab_sleep ")],
        "sleep_begins": [
            line for line in lines if line.startswith("S2_EVENT tab_sleep_begin ")
        ],
        "sleep_cancels": [
            line for line in lines if line.startswith("S2_EVENT tab_sleep_cancel ")
        ],
        "wakes": [line for line in lines if line.startswith("S2_EVENT tab_wake ")],
        "restores": [
            line for line in lines if line.startswith("S2_EVENT tab_restore ")
        ],
        "restore_evals": [
            line for line in lines if line.startswith("S2_EVAL ") and " restore " in line
        ],
        "shields_blocks": [
            line for line in lines if line.startswith("S2_EVENT shields_block ")
        ],
        "shields_injects": [
            line for line in lines if line.startswith("S2_EVENT shields_inject ")
        ],
        "shields_inject_done": [
            line for line in lines if line.startswith("S2_EVENT shields_inject_done ")
        ],
        "shields_youtube": [
            line for line in lines if line.startswith("S2_EVENT shields_youtube ")
        ],
        "shields_youtube_done": [
            line for line in lines if line.startswith("S2_EVENT shields_youtube_done ")
        ],
        "shields_errors": [
            line
            for line in lines
            if line.startswith("S2_EVENT shields_")
            and ("error" in line or "failed" in line)
        ],
        "palette_actions": [
            line for line in lines if line.startswith("S2_EVENT palette_action ")
        ],
        "palette_unsupported": [
            line for line in lines if "S2B_PALETTE_UNSUPPORTED" in line
        ],
        "tabs_new": [line for line in lines if line.startswith("S2_EVENT tab_new ")],
        "tab_switches": [
            line for line in lines if line.startswith("S2_EVENT tab_switch ")
        ],
        "session_saved": [
            line for line in lines if line.startswith("S2_EVENT session_saved ")
        ],
        "session_restore": [
            line for line in lines if line.startswith("S2_EVENT session_restore ")
        ],
        "config_saved": [
            line for line in lines if line.startswith("S2_EVENT config_saved ")
        ],
        "consoles": [line for line in lines if line.startswith("S2_CONSOLE ")],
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
        "crashes": [
            line
            for line in lines
            if line.startswith("S2_EVENT crash ")
        ],
    }


def get_window_name(run):
    result = subprocess.run(
        ["xdotool", "getwindowname", run.window_id],
        env=run.env,
        capture_output=True,
        text=True,
        timeout=5,
    )
    return result.stdout.strip()


def wait_state_matching(run, label, predicate, timeout=8.0):
    deadline = time.monotonic() + timeout
    last = None
    while time.monotonic() < deadline:
        last = run.state(label)
        if predicate(last):
            return last
        time.sleep(0.15)
    return last


def wait_key_switch(run, key, target_id, timeout=8.0):
    start = run.collector.index()
    run.xdo.key(key)
    run.wait(
        lambda line: line.startswith("S2_EVENT tab_switch ")
        and f"to={target_id}" in line,
        timeout,
        f"tab_switch to={target_id} con {key}",
        start,
    )
    time.sleep(0.18)


def click_probe(run, label, tab_id, probe_name):
    snap = run.snapshot(label, tab_id=tab_id)
    probe = (snap.get("probes") or {}).get(probe_name)
    if not probe:
        raise RuntimeError(f"probe {probe_name!r} no encontrado en {label}: {snap}")
    run.xdo.click_at(probe["x"], probe["y"])
    time.sleep(0.12)
    return snap


def seed_form_and_scroll(run, tab_id, text, wheel_count, label):
    click_probe(run, f"{label}_probe", tab_id, "name")
    run.xdo.key("ctrl+a")
    run.xdo.type_text(text, delay=25)
    time.sleep(0.15)
    run.xdo.wheel(up=False, count=wheel_count, x=500, y=400)
    time.sleep(0.4)
    snap = run.snapshot(f"{label}_seed", tab_id=tab_id)
    return snap


def finalize_run_logs(result, runs, out_dir, prefix, checks):
    combined_errors = []
    combined_panics = []
    combined_crashes = []
    extras_summary = []
    for run in runs:
        if run.collector is None:
            continue
        time.sleep(0.15)
        log_path = out_dir / f"{prefix}.{run.label}.log"
        log_path.write_text(run.collector.text() + "\n", encoding="utf-8")
        extra = collect_extra(run)
        extras_summary.append(
            {
                "run": run.label,
                "command": run.command,
                "pid": run.shell.pid if run.shell else None,
                "exit_code": run.shell.returncode if run.shell else None,
                "log_file": str(log_path),
                "sleeps": extra["sleeps"],
                "wakes": extra["wakes"],
                "restores": extra["restores"],
                "shields_blocks": extra["shields_blocks"],
                "shields_injects": extra["shields_injects"],
                "shields_youtube": extra["shields_youtube"],
                "palette_actions": extra["palette_actions"],
                "session_saved": extra["session_saved"],
                "session_restore": extra["session_restore"],
                "errors": extra["errors"],
                "shields_errors": extra["shields_errors"],
                "panics": extra["panics"],
                "crashes": extra["crashes"],
                "console_count": len(extra["consoles"]),
            }
        )
        combined_errors.extend(extra["errors"])
        combined_errors.extend(extra["shields_errors"])
        combined_panics.extend(extra["panics"])
        combined_crashes.extend(extra["crashes"])
    result["runs"] = extras_summary
    result["xdotool_calls"] = sum(
        len(run.xdo.calls) for run in runs if run.xdo is not None
    )
    checks.check(
        "logs sin S2_ERROR/S2_WARN/errores shields/panics/crashes",
        not combined_errors and not combined_panics and not combined_crashes,
        {
            "errors": combined_errors[:8],
            "panics": combined_panics[:5],
            "crashes": combined_crashes[:5],
        },
    )


def finish_checks(result, checks, runs, out_dir, prefix):
    finalize_run_logs(result, runs, out_dir, prefix, checks)
    time.sleep(0.2)
    orphans = base.find_orphans()
    result["orphans"] = orphans
    checks.check("0 huérfanos con JUPITER_S2C_TEST=1", len(orphans) == 0, orphans)
    result["checks"] = checks.items
    result["failed_checks"] = checks.failed
    result["checks_total"] = len(checks.items)
    result["checks_ok"] = sum(1 for item in checks.items if item.get("ok"))
    result["ok"] = checks.ok and not result.get("error")


def run_sleep_restore(out_dir, name="s2c", multiprocess=False, sleep_secs=2):
    display = pick_display()
    tempdir, env = new_temp_dir(name)
    env["DISPLAY"] = display
    xvfb = None
    runs = []
    checks = Checks()
    result = {
        "scenario": name,
        "mode": "sleep-restore",
        "display": display,
        "multiprocess": multiprocess,
        "sleep_after_secs": sleep_secs,
        "data_dir": str(tempdir / "data" / "JupiterRust"),
        "ok": False,
    }
    try:
        xvfb = base.start_xvfb(env, display)
        config_path = Path(env["XDG_DATA_HOME"]) / "JupiterRust" / "config.txt"
        session_path = Path(env["XDG_DATA_HOME"]) / "JupiterRust" / "session.txt"
        args = [
            "--width",
            str(VIEW_W),
            "--height",
            str(VIEW_H),
            "--tabs",
            "3",
            "--sleep-after-secs",
            str(sleep_secs),
        ]
        if multiprocess:
            args.append("--multiprocess")
        args.append(MEMORY_URL)
        run1 = base.Run("run1", env, display, args, out_dir)
        runs.append(run1)
        ready, _ = run1.start()
        result["window_ready_seconds"] = round(ready, 3)
        for tab in (1, 2, 3):
            run1.wait_load(tab, 25.0, 0)
            run1.wait_title(tab, "Fixture S2c", 10.0, 0)
        time.sleep(0.25)
        # Estado inicial: 3 despiertas.
        state0 = run1.state("inicial")
        checks.check(
            "3 pestañas despiertas al inicio (sin dormir)",
            state0.get("tab_count") == 3
            and len(state0.get("tabs", [])) == 3
            and all(not tab.get("sleeping") for tab in state0.get("tabs", [])),
            state0,
        )
        # Sembrar formulario+scroll en tab 2 y tab 3.
        wait_key_switch(run1, "ctrl+2", 2)
        snap2 = seed_form_and_scroll(run1, 2, "gato", 8, "tab2")
        saved2_scroll = snap2.get("scrollY", 0)
        saved2_name = (snap2.get("formValues", {}).get("name") or {}).get("value")
        checks.check(
            "tab 2 con input+scroll reales antes de dormir",
            saved2_name == "gato" and saved2_scroll >= 200,
            {"formValues": snap2.get("formValues"), "scrollY": saved2_scroll},
        )
        wait_key_switch(run1, "ctrl+3", 3)
        snap3 = seed_form_and_scroll(run1, 3, "perro", 5, "tab3")
        saved3_scroll = snap3.get("scrollY", 0)
        saved3_name = (snap3.get("formValues", {}).get("name") or {}).get("value")
        checks.check(
            "tab 3 con input+scroll reales antes de dormir",
            saved3_name == "perro" and saved3_scroll >= 120,
            {"formValues": snap3.get("formValues"), "scrollY": saved3_scroll},
        )
        result["saved_tab2"] = {"name": saved2_name, "scrollY": saved2_scroll}
        result["saved_tab3"] = {"name": saved3_name, "scrollY": saved3_scroll}
        wait_key_switch(run1, "ctrl+1", 1)
        # Esperar a que duerman 2 y 3.
        sleep2 = run1.wait(
            lambda line: line.startswith("S2_EVENT tab_sleep tab=2 "),
            sleep_secs + 10.0,
            "tab_sleep tab=2",
            0,
        )
        sleep3 = run1.wait(
            lambda line: line.startswith("S2_EVENT tab_sleep tab=3 "),
            sleep_secs + 12.0,
            "tab_sleep tab=3",
            0,
        )
        result["tab_sleep_lines"] = [sleep2[1], sleep3[1]]
        checks.check(
            "tab_sleep de 2 y 3 con snapshot y sleeping=true",
            "sleeping=true" in sleep2[1]
            and "snapshot=true" in sleep2[1]
            and "snapshot_bytes=" in sleep2[1]
            and "sleeping=true" in sleep3[1]
            and "snapshot=true" in sleep3[1],
            [sleep2[1], sleep3[1]],
        )
        time.sleep(0.6)
        state_sleep = wait_state_matching(
            run1,
            "dormidas",
            lambda st: all(
                tab.get("sleeping")
                for tab in st.get("tabs", [])
                if tab.get("id") in (2, 3)
            ),
            timeout=5.0,
        )
        tabs_by_id = {tab["id"]: tab for tab in state_sleep.get("tabs", [])}
        checks.check(
            "estado: pestañas 2 y 3 Sleeping, activa 1 y snapshot_bytes>0",
            tabs_by_id.get(2, {}).get("sleeping") is True
            and tabs_by_id.get(3, {}).get("sleeping") is True
            and tabs_by_id.get(2, {}).get("load") == "Sleeping"
            and tabs_by_id.get(3, {}).get("load") == "Sleeping"
            and tabs_by_id.get(2, {}).get("snapshot_bytes", 0) > 0
            and tabs_by_id.get(3, {}).get("snapshot_bytes", 0) > 0
            and state_sleep.get("active_id") == 1
            and tabs_by_id.get(1, {}).get("sleeping") is False,
            state_sleep,
        )
        win_sleep = get_window_name(run1)
        result["window_title_sleeping"] = win_sleep
        checks.check(
            "marca visual en título de ventana: 2 dormidas",
            "2 dormidas" in win_sleep,
            win_sleep,
        )
        # Despertar tab 2.
        wake_start = run1.collector.index()
        run1.xdo.key("ctrl+2")
        wake2 = run1.wait(
            lambda line: line.startswith("S2_EVENT tab_wake tab=2 "),
            8.0,
            "tab_wake tab=2",
            wake_start,
        )
        run1.wait(
            lambda line: line == "S2_EVENT load tab=2 status=Complete",
            20.0,
            "load Complete tab=2 tras despertar",
            wake_start,
        )
        restore2 = run1.wait(
            lambda line: line.startswith("S2_EVENT tab_restore tab=2 "),
            10.0,
            "tab_restore tab=2",
            wake_start,
        )
        run1.wait(
            lambda line: line.startswith("S2_EVAL tab=2 restore "),
            10.0,
            "S2_EVAL restore tab=2",
            wake_start,
        )
        time.sleep(0.7)
        snap2_wake = run1.snapshot("tab2_restaurada", tab_id=2)
        wake2_name = (snap2_wake.get("formValues", {}).get("name") or {}).get("value")
        wake2_scroll = snap2_wake.get("scrollY", 0)
        result["tab2_restored"] = {
            "wake_line": wake2[1],
            "restore_line": restore2[1],
            "name": wake2_name,
            "scrollY": wake2_scroll,
            "text_events": "eventos input=" in snap2_wake.get("text", ""),
        }
        checks.check(
            "despertar tab 2: input 'gato' y scroll restaurados",
            wake2_name == "gato"
            and abs(wake2_scroll - saved2_scroll) <= 100
            and wake2_scroll >= 150,
            result["tab2_restored"],
        )
        checks.check(
            "tab_wake/restore registran snapshot, historial y script",
            "snapshot=true" in wake2[1]
            and "snapshot_bytes=" in wake2[1]
            and "saved_history_len=" in wake2[1]
            and "tab_restore" in restore2[1]
            and "snapshot_bytes=" in restore2[1],
            {"wake": wake2[1], "restore": restore2[1]},
        )
        checks.check(
            "restore_script dispara input en el formulario",
            "eventos input=" in snap2_wake.get("text", ""),
            snap2_wake.get("bodyText", "")[:300],
        )
        # tab 3 sigue dormida tras despertar tab 2.
        state_mid = wait_state_matching(
            run1,
            "tras_despertar_tab2",
            lambda st: st.get("active_id") == 2,
            timeout=5.0,
        )
        mid_by_id = {tab["id"]: tab for tab in state_mid.get("tabs", [])}
        checks.check(
            "índice activo en pestaña 2 y pestaña 3 aún dormida",
            state_mid.get("active_id") == 2
            and mid_by_id.get(3, {}).get("sleeping") is True
            and mid_by_id.get(2, {}).get("sleeping") is False,
            state_mid,
        )
        win_mid = get_window_name(run1)
        checks.check(
            "marca visual con 1 dormida tras despertar una",
            "1 dormidas" in win_mid,
            win_mid,
        )
        # Despertar tab 3.
        wake3_start = run1.collector.index()
        run1.xdo.key("ctrl+3")
        run1.wait(
            lambda line: line.startswith("S2_EVENT tab_wake tab=3 "),
            8.0,
            "tab_wake tab=3",
            wake3_start,
        )
        run1.wait(
            lambda line: line == "S2_EVENT load tab=3 status=Complete",
            20.0,
            "load Complete tab=3 tras despertar",
            wake3_start,
        )
        run1.wait(
            lambda line: line.startswith("S2_EVENT tab_restore tab=3 "),
            10.0,
            "tab_restore tab=3",
            wake3_start,
        )
        run1.wait(
            lambda line: line.startswith("S2_EVAL tab=3 restore "),
            10.0,
            "S2_EVAL restore tab=3",
            wake3_start,
        )
        time.sleep(0.7)
        snap3_wake = run1.snapshot("tab3_restaurada", tab_id=3)
        wake3_name = (snap3_wake.get("formValues", {}).get("name") or {}).get("value")
        wake3_scroll = snap3_wake.get("scrollY", 0)
        result["tab3_restored"] = {
            "name": wake3_name,
            "scrollY": wake3_scroll,
        }
        checks.check(
            "despertar tab 3: input 'perro' y scroll restaurados",
            wake3_name == "perro"
            and abs(wake3_scroll - saved3_scroll) <= 100
            and wake3_scroll >= 80,
            result["tab3_restored"],
        )
        win_awake = get_window_name(run1)
        checks.check(
            "título de ventana vuelve a 'Jupiter Servo S2' sin dormidas",
            win_awake == base.WINDOW_TITLE,
            win_awake,
        )
        # Dejar dormir de nuevo y salir con una/dos dormidas para probar sesión.
        wait_key_switch(run1, "ctrl+1", 1)
        time.sleep(sleep_secs + 2.5)
        state_final = run1.state("pre_salida")
        # Ctrl+Q guarda session.txt con 3 pestañas (incluidas dormidas) y activa 1.
        exit_code1 = run1.exit_ctrl_q()
        result["exit_code_run1"] = exit_code1
        checks.check(
            "salida limpia Ctrl+Q run1 (código 0)",
            exit_code1 == 0,
            exit_code1,
        )
        session_text = session_path.read_text(encoding="utf-8") if session_path.exists() else ""
        result["session_text"] = session_text
        checks.check(
            "session.txt guarda las 3 pestañas (también dormidas) y active=0",
            session_path.exists()
            and session_text.count("tab=") == 3
            and "active=0" in session_text
            and MEMORY_URL in session_text,
            session_text,
        )
        # Reinicio --restore-session --no-sleep en el mismo HOME/XDG.
        args2 = [
            "--width",
            str(VIEW_W),
            "--height",
            str(VIEW_H),
            "--restore-session",
            "--no-sleep",
        ]
        if multiprocess:
            args2.append("--multiprocess")
        run2 = base.Run("run2", env, display, args2, out_dir)
        runs.append(run2)
        run2.start()
        restore_line = run2.wait(
            lambda line: line.startswith("S2_EVENT session_restore "),
            10.0,
            "session_restore",
            0,
        )
        for tab in (1, 2, 3):
            run2.wait_load(tab, 25.0, 0)
            run2.wait_title(tab, "Fixture S2c", 10.0, 0)
        time.sleep(2.6)
        extra2 = collect_extra(run2)
        result["session_restore_line"] = restore_line[1]
        checks.check(
            "--restore-session reabre 3 pestañas con active=0",
            "tabs=3" in restore_line[1] and "active=0" in restore_line[1],
            restore_line[1],
        )
        checks.check(
            "--no-sleep no duerme pestañas en 2,6 s",
            not extra2["sleeps"],
            extra2["sleeps"],
        )
        state2 = run2.state("restaurada")
        checks.check(
            "restauración de sesión conserva 3 pestañas y activa 1",
            state2.get("tab_count") == 3
            and state2.get("active_id") == 1
            and all(not tab.get("sleeping") for tab in state2.get("tabs", [])),
            state2,
        )
        exit_code2 = run2.exit_ctrl_q()
        result["exit_code_run2"] = exit_code2
        checks.check(
            "salida limpia Ctrl+Q run2 (código 0)",
            exit_code2 == 0,
            exit_code2,
        )
    except Exception as exc:  # noqa: BLE001
        result["error"] = f"{type(exc).__name__}: {exc}"
    finally:
        for run in runs:
            run.cleanup()
        finish_checks(result, checks, runs, out_dir, name)
        if xvfb is not None:
            base.terminate_group(xvfb, grace=2.0)
        time.sleep(0.2)
        orphans = base.find_orphans()
        checks.check("0 huérfanos finales", len(orphans) == 0, orphans)
        result["checks"] = checks.items
        result["failed_checks"] = checks.failed
        result["checks_total"] = len(checks.items)
        result["checks_ok"] = sum(1 for item in checks.items if item.get("ok"))
        result["orphans"] = orphans
        result["ok"] = checks.ok and not result.get("error")
        shutil.rmtree(tempdir, ignore_errors=True)
        result["tempdir_removed"] = not tempdir.exists()
    return result


def parse_shields_event(line):
    match = re.search(r"type=(\S+) .*?url=(\S+)", line)
    if not match:
        return None, None, None
    total_match = re.search(r"total=(\d+)", line)
    return match.group(1), match.group(2), int(total_match.group(1)) if total_match else None


def run_shields(out_dir, name="shields", multiprocess=False):
    display = pick_display()
    tempdir, env = new_temp_dir(name)
    env["DISPLAY"] = display
    xvfb = None
    server = None
    runs = []
    checks = Checks()
    result = {
        "scenario": name,
        "mode": "shields",
        "display": display,
        "multiprocess": multiprocess,
        "ok": False,
    }
    try:
        xvfb = base.start_xvfb(env, display)
        server, port, hits = start_s2c_http_server()
        fixture_url = f"http://127.0.0.1:{port}/s2c-shields-fixture.html"
        result["fixture_url"] = fixture_url
        config_path = Path(env["XDG_DATA_HOME"]) / "JupiterRust" / "config.txt"
        args = ["--width", str(VIEW_W), "--height", str(VIEW_H)]
        if multiprocess:
            args.append("--multiprocess")
        args.append(fixture_url)
        run1 = base.Run("run1", env, display, args, out_dir)
        runs.append(run1)
        run1.start()
        run1.wait_load(1, 25.0, 0)
        run1.wait_title(1, "Fixture S2c", 10.0, 0)
        inject_start = 0
        run1.wait(
            lambda line: line.startswith("S2_EVENT shields_inject_done tab=1 "),
            10.0,
            "shields_inject_done tab=1",
            inject_start,
        )
        time.sleep(0.9)
        snap1 = run1.snapshot("shields_inicial", tab_id=1)
        probe_styles = snap1.get("probeStyles", {})
        fixtures = snap1.get("fixtures", {})
        extra1 = collect_extra(run1)
        result["shields_snapshot"] = {
            "probeStyles": probe_styles,
            "fixtures": fixtures,
        }
        result["shields_blocks_initial"] = extra1["shields_blocks"]
        result["hits_initial"] = list(hits)
        checks.check(
            "fixture local carga con DOM y banner de cookies oculto (cosmético)",
            snap1.get("url", "").startswith(fixture_url)
            and probe_styles.get("cookie", {}).get("display") == "none"
            and probe_styles.get("cookie", {}).get("cookie") == "hidden"
            and bool(fixtures.get("shieldCss")),
            {"probeStyles": probe_styles, "fixtures": fixtures},
        )
        checks.check(
            "aviso de cookies con atributo data-jupiter-cookie=hidden",
            probe_styles.get("cookie", {}).get("cookie") == "hidden",
            probe_styles.get("cookie"),
        )
        checks.check(
            "fixture marca que el script de anuncios NO se cargó",
            fixtures.get("adScript") is False
            and (fixtures.get("s2c") or {}).get("adScriptLoaded") is False,
            fixtures,
        )
        blocked_types = {}
        blocked_urls = []
        for line in extra1["shields_blocks"]:
            rtype, url, total = parse_shields_event(line)
            blocked_types[rtype] = blocked_types.get(rtype, 0) + 1
            blocked_urls.append((url, total))
            checks.check(
                f"evento shields_block con site=127.0.0.1 y total ({rtype})",
                "site=127.0.0.1" in line and total is not None,
                line,
            )
        result["blocked_urls"] = blocked_urls
        checks.check(
            "bloqueo real de red de script (/ads/banner_) e imagen (/ad-banner-)",
            blocked_types.get("script", 0) >= 1
            and blocked_types.get("image", 0) >= 1
            and any("/ads/banner_s2c.js" in (url or "") for url, _ in blocked_urls)
            and any("/ad-banner-s2c.png" in (url or "") for url, _ in blocked_urls),
            {"blocked_types": blocked_types, "blocked_urls": blocked_urls},
        )
        checks.check(
            "el servidor local no recibió las peticiones bloqueadas",
            not any(path.startswith("/ads/banner_") or path.startswith("/ad-banner-") for path in hits),
            list(hits),
        )
        # Página jupiter://shields con contadores reales.
        strip_url = "jupiter://shields?site=127.0.0.1"
        tab, submit_idx = run1.navigate_address(strip_url)
        run1.wait_load(tab, 15.0, submit_idx)
        run1.wait_title(tab, "Escudos", 10.0, submit_idx)
        snap_shields = run1.snapshot("shields_page", tab_id=tab)
        result["shields_page_text"] = snap_shields.get("text", "")[:800]
        site_count_match = re.search(
            r"127\.0\.0\.1\s+(\d+)bloqueados en este sitio",
            snap_shields.get("bodyText", snap_shields.get("text", "")),
        )
        site_count = int(site_count_match.group(1)) if site_count_match else 0
        result["shields_page_site_count"] = site_count
        checks.check(
            "jupiter://shields muestra sitio, contador real (>=2) y desglose",
            snap_shields.get("page") == "shields"
            and "127.0.0.1" in snap_shields.get("text", "")
            and site_count >= 2
            and site_count == len(extra1["shields_blocks"])
            and "Scripts" in snap_shields.get("text", "")
            and "Imágenes" in snap_shields.get("text", ""),
            {
                "site_count": site_count,
                "blocks": len(extra1["shields_blocks"]),
                "text": snap_shields.get("text", "")[:500],
            },
        )
        # Activar allowlist para 127.0.0.1 vía página de Escudos.
        allow_url = "jupiter://shields?site=127.0.0.1&site_toggle=1"
        tab, submit_idx = run1.navigate_address(allow_url)
        run1.wait(
            lambda line: line.startswith("S2_EVENT config_saved ") and "reason=shields" in line,
            10.0,
            "config_saved reason=shields",
            submit_idx,
        )
        time.sleep(0.3)
        cfg_text = config_path.read_text(encoding="utf-8") if config_path.exists() else ""
        checks.check(
            "allowlist: config.txt guarda shields_allowlist=127.0.0.1",
            "shields_allowlist=127.0.0.1" in cfg_text,
            [line for line in cfg_text.splitlines() if "shields_allowlist" in line],
        )
        # Recargar fixture con allowlist: no bloqueo, no cosméticos, script carga.
        hits_before_allow = len(hits)
        start_allow = run1.collector.index()
        tab, submit_idx = run1.navigate_address(fixture_url)
        run1.wait_load(tab, 20.0, submit_idx)
        time.sleep(1.0)
        snap_allow = run1.snapshot("shields_allowlist", tab_id=tab)
        extra_allow = collect_extra(run1)
        blocks_after_allow = [
            line
            for line in lines_since(run1, start_allow)
            if line.startswith("S2_EVENT shields_block ")
        ]
        hits_allow = hits[hits_before_allow:]
        result["allowlist_check"] = {
            "probeStyles": snap_allow.get("probeStyles"),
            "fixtures": snap_allow.get("fixtures"),
            "new_hits": hits_allow,
            "new_blocks": blocks_after_allow,
        }
        checks.check(
            "allowlist: banner de cookies visible y sin inyección de Escudos",
            (snap_allow.get("probeStyles", {}).get("cookie") or {}).get("display") != "none"
            and (snap_allow.get("probeStyles", {}).get("cookie") or {}).get("cookie") == ""
            and snap_allow.get("fixtures", {}).get("shieldGuard") is False,
            snap_allow.get("probeStyles"),
        )
        checks.check(
            "allowlist: script e imagen de anuncios SÍ llegan al servidor y cargan",
            (snap_allow.get("fixtures", {}).get("adScript") is True)
            and ((snap_allow.get("fixtures", {}).get("s2c") or {}).get("adScriptLoaded") is True)
            and any(path.startswith("/ads/banner_") for path in hits_allow)
            and any(path.startswith("/ad-banner-") for path in hits_allow)
            and not blocks_after_allow,
            {
                "hits": hits_allow,
                "blocks": blocks_after_allow,
                "fixtures": snap_allow.get("fixtures"),
            },
        )
        # Quitar allowlist y verificar bloqueo de nuevo.
        hits_before_off = len(hits)
        tab, submit_idx = run1.navigate_address(allow_url)
        run1.wait(
            lambda line: line.startswith("S2_EVENT config_saved ") and "reason=shields" in line,
            10.0,
            "config_saved reason=shields (quitar allowlist)",
            submit_idx,
        )
        time.sleep(0.3)
        cfg_text = config_path.read_text(encoding="utf-8") if config_path.exists() else ""
        checks.check(
            "allowlist: quitar 127.0.0.1 deja shields_allowlist vacía",
            "shields_allowlist=\n" in cfg_text or cfg_text.rstrip().endswith("shields_allowlist="),
            [line for line in cfg_text.splitlines() if "shields_allowlist" in line],
        )
        start_off = run1.collector.index()
        tab, submit_idx = run1.navigate_address(fixture_url)
        run1.wait_load(tab, 20.0, submit_idx)
        run1.wait(
            lambda line: line.startswith("S2_EVENT shields_inject_done tab=1 "),
            10.0,
            "shields_inject_done tras quitar allowlist",
            start_off,
        )
        time.sleep(0.9)
        snap_off = run1.snapshot("shields_bloqueo_off", tab_id=tab)
        blocks_off = [
            line
            for line in lines_since(run1, start_off)
            if line.startswith("S2_EVENT shields_block ")
        ]
        hits_off = hits[hits_before_off:]
        result["block_again_check"] = {
            "probeStyles": snap_off.get("probeStyles"),
            "fixtures": snap_off.get("fixtures"),
            "new_hits": hits_off,
            "new_blocks": blocks_off,
        }
        checks.check(
            "quitar allowlist vuelve a bloquear anuncios y ocultar cookies",
            (snap_off.get("probeStyles", {}).get("cookie") or {}).get("display") == "none"
            and (snap_off.get("probeStyles", {}).get("cookie") or {}).get("cookie") == "hidden"
            and snap_off.get("fixtures", {}).get("adScript") is False
            and (snap_off.get("fixtures", {}).get("s2c") or {}).get("adScriptLoaded") is False
            and len(blocks_off) >= 2
            and not any(
                path.startswith("/ads/banner_") or path.startswith("/ad-banner-")
                for path in hits_off
            ),
            {
                "probeStyles": snap_off.get("probeStyles"),
                "fixtures": snap_off.get("fixtures"),
                "hits": hits_off,
                "blocks": blocks_off,
            },
        )
        exit_code = run1.exit_ctrl_q()
        result["exit_code_run1"] = exit_code
        checks.check("salida limpia Ctrl+Q shields (código 0)", exit_code == 0, exit_code)

        # Prueba del script YouTube de jupiter-core en fixture local vía --post-load-js.
        youtube_rs = (
            ROOT.parents[2] / "crates" / "jupiter-core" / "src" / "youtube.rs"
        ).read_text(encoding="utf-8")
        match = YT_SCRIPT_CONST.search(youtube_rs)
        if not match:
            raise RuntimeError("no se encontró YT_ADBLOCK_SCRIPT en jupiter-core/src/youtube.rs")
        yt_script = match.group(1)
        yt_probe = (
            "(function(){"
            + yt_script
            + "\ntry{"
            "window.ytInitialPlayerResponse={adPlacements:[{x:1}],playerAds:[{y:2}],formats:[{itag:18}]};"
            "console.log('S2C_YT_INITIAL '+JSON.stringify(window.ytInitialPlayerResponse));"
            "var p=JSON.parse('{\"adPlacements\":[1],\"formats\":[{\"itag\":22}],\"adSlots\":[3]}');"
            "console.log('S2C_YT_PARSE '+JSON.stringify(p));"
            "}catch(e){console.log('S2C_YT_ERROR '+String(e));}"
            "})();"
        )
        tempdir_yt, env_yt = new_temp_dir(f"{name}-yt")
        env_yt["DISPLAY"] = display
        args_yt = [
            "--width",
            str(VIEW_W),
            "--height",
            str(VIEW_H),
            "--post-load-js",
            yt_probe,
        ]
        if multiprocess:
            args_yt.append("--multiprocess")
        yt_url = MEMORY_URL
        args_yt.append(yt_url)
        run_yt = base.Run("yt", env_yt, display, args_yt, out_dir)
        runs.append(run_yt)
        try:
            run_yt.start()
            run_yt.wait_load(1, 25.0, 0)
            yt_initial = run_yt.wait(
                lambda line: "S2C_YT_INITIAL " in line,
                15.0,
                "S2C_YT_INITIAL en S2_CONSOLE",
                0,
            )
            yt_parse = run_yt.wait(
                lambda line: "S2C_YT_PARSE " in line,
                10.0,
                "S2C_YT_PARSE en S2_CONSOLE",
                0,
            )
            initial_json = json.loads(yt_initial[1].split("S2C_YT_INITIAL ", 1)[1])
            parse_json = json.loads(yt_parse[1].split("S2C_YT_PARSE ", 1)[1])
            result["yt_check"] = {
                "initial": initial_json,
                "parse": parse_json,
                "initial_line": yt_initial[1],
                "parse_line": yt_parse[1],
            }
            checks.check(
                "youtube::YT_ADBLOCK_SCRIPT poda adPlacements/playerAds en fixture local",
                "adPlacements" not in initial_json
                and "playerAds" not in initial_json
                and initial_json.get("formats") == [{"itag": 18}],
                initial_json,
            )
            checks.check(
                "youtube::YT_ADBLOCK_SCRIPT poda JSON.parse (adPlacements/adSlots)",
                "adPlacements" not in parse_json
                and "adSlots" not in parse_json
                and parse_json.get("formats") == [{"itag": 22}],
                parse_json,
            )
            yt_exit = run_yt.exit_ctrl_q()
            result["exit_code_yt"] = yt_exit
            checks.check("salida limpia Ctrl+Q yt (código 0)", yt_exit == 0, yt_exit)
        finally:
            run_yt.cleanup()
            shutil.rmtree(tempdir_yt, ignore_errors=True)
    except Exception as exc:  # noqa: BLE001
        result["error"] = f"{type(exc).__name__}: {exc}"
    finally:
        for run in runs:
            run.cleanup()
        finish_checks(result, checks, runs, out_dir, name)
        if server is not None:
            server.shutdown()
            server.server_close()
        if xvfb is not None:
            base.terminate_group(xvfb, grace=2.0)
        time.sleep(0.2)
        orphans = base.find_orphans()
        checks.check("0 huérfanos finales", len(orphans) == 0, orphans)
        result["checks"] = checks.items
        result["failed_checks"] = checks.failed
        result["checks_total"] = len(checks.items)
        result["checks_ok"] = sum(1 for item in checks.items if item.get("ok"))
        result["orphans"] = orphans
        result["ok"] = checks.ok and not result.get("error")
        shutil.rmtree(tempdir, ignore_errors=True)
        result["tempdir_removed"] = not tempdir.exists()
    return result


def run_palette(out_dir, name="palette", multiprocess=False):
    display = pick_display()
    tempdir, env = new_temp_dir(name)
    env["DISPLAY"] = display
    xvfb = None
    runs = []
    checks = Checks()
    result = {"scenario": name, "mode": "palette", "display": display, "ok": False}
    try:
        xvfb = base.start_xvfb(env, display)
        args = [
            "--width",
            str(VIEW_W),
            "--height",
            str(VIEW_H),
            "--tabs",
            "2",
        ]
        if multiprocess:
            args.append("--multiprocess")
        args.append(MEMORY_URL)
        run = base.Run("run1", env, display, args, out_dir)
        runs.append(run)
        run.start()
        for tab in (1, 2):
            run.wait_load(tab, 25.0, 0)
            run.wait_title(tab, "Fixture S2c", 10.0, 0)
        run.xdo.key("ctrl+1")
        time.sleep(0.3)
        # Abrir paleta en tab 1.
        start = run.collector.index()
        run.xdo.key("ctrl+k")
        run.wait_title(1, "Paleta", 10.0, start)
        run.wait_load(1, 15.0, start)
        snap = run.snapshot("palette", tab_id=1)
        links = snap.get("links", [])
        checks.check(
            "paleta lista pestañas y acciones (TabItem reales)",
            snap.get("page") == "palette"
            and any("action=activate&tab=2" in link.get("href", "") for link in links)
            and any("action=newtab" in link.get("href", "") for link in links)
            and any("action=bookmarks-bar" in link.get("href", "") for link in links),
            {"links": links[:8]},
        )
        # Clic real en activar pestaña 2.
        start = run.collector.index()
        _snap, link, click_idx = run.click_link(
            "palette_activate", href_part="action=activate&tab=2", tab_id=1
        )
        action_line = run.wait(
            lambda line: line.startswith("S2_EVENT palette_action action=activate tab=2 ok=true"),
            8.0,
            "palette_action activate tab=2",
            click_idx,
        )
        run.wait(
            lambda line: line.startswith("S2_EVENT tab_switch ")
            and "to=2" in line
            and "palette_activate" in line,
            8.0,
            "tab_switch a tab 2 por paleta",
            click_idx,
        )
        time.sleep(0.3)
        state = run.state("tras_activate")
        checks.check(
            "paleta activate cambia a la pestaña 2",
            state.get("active_id") == 2
            and action_line[1].startswith("S2_EVENT palette_action action=activate tab=2 ok=true"),
            {"state": state, "action_line": action_line[1]},
        )
        # Volver a tab 1 (paleta) y probar newtab.
        run.xdo.key("ctrl+1")
        time.sleep(0.35)
        start = run.collector.index()
        _snap, link, click_idx = run.click_link(
            "palette_newtab", href_part="action=newtab", tab_id=1
        )
        newtab_action = run.wait(
            lambda line: line.startswith("S2_EVENT palette_action action=newtab ok=true"),
            8.0,
            "palette_action newtab",
            click_idx,
        )
        tab_new = run.wait(
            lambda line: line.startswith("S2_EVENT tab_new ")
            and "reason=palette_newtab" in line,
            8.0,
            "tab_new reason=palette_newtab",
            click_idx,
        )
        run.wait(
            lambda line: line == "S2_EVENT load tab=3 status=Complete",
            20.0,
            "load Complete tab=3 (newtab)",
            click_idx,
        )
        run.wait_title(3, "Nueva pestaña", 10.0, click_idx)
        snap_new = run.snapshot("palette_newtab_page", tab_id=3)
        state_new = run.state("tras_newtab")
        checks.check(
            "paleta newtab abre una pestaña nueva jupiter://newtab",
            state_new.get("tab_count") == 3
            and state_new.get("active_id") == 3
            and snap_new.get("page") == "newtab"
            and snap_new.get("brandTag") == "RUST · SERVO"
            and "reason=palette_newtab" in tab_new[1],
            {"state": state_new, "page": snap_new.get("page"), "tab_new": tab_new[1]},
        )
        # bookmarks-bar documentada como no soportada (sin barra persistente).
        run.xdo.key("ctrl+1")
        time.sleep(0.35)
        # El contenedor de resultados de la paleta tiene scroll propio; bajar
        # con rueda real sobre él para que la acción quede visible y clicable.
        run.xdo.wheel(up=False, count=8, x=500, y=300)
        time.sleep(0.35)
        snap_bb = run.snapshot("palette_scrolled", tab_id=1)
        bb_link = next(
            (
                link
                for link in snap_bb.get("links", [])
                if "action=bookmarks-bar" in link.get("href", "")
            ),
            None,
        )
        if not bb_link:
            raise RuntimeError(f"no se encontró enlace bookmarks-bar: {snap_bb.get('links')}")
        start = run.collector.index()
        run.xdo.click_at(bb_link["x"], bb_link["y"])
        click_idx = start
        bb = run.wait(
            lambda line: line.startswith("S2_EVENT palette_action action=bookmarks-bar ")
            and "ok=false" in line
            and "sin_barra_marcadores" in line,
            8.0,
            "palette_action bookmarks-bar",
            click_idx,
        )
        extra = collect_extra(run)
        checks.check(
            "paleta bookmarks-bar se registra como no soportada (sin S2B_PALETTE_UNSUPPORTED)",
            "sin_barra_marcadores" in bb[1] and not extra["palette_unsupported"],
            {"line": bb[1], "unsupported": extra["palette_unsupported"]},
        )
        exit_code = run.exit_ctrl_q()
        result["exit_code"] = exit_code
        checks.check("salida limpia Ctrl+Q palette (código 0)", exit_code == 0, exit_code)
    except Exception as exc:  # noqa: BLE001
        result["error"] = f"{type(exc).__name__}: {exc}"
    finally:
        for run in runs:
            run.cleanup()
        finish_checks(result, checks, runs, out_dir, name)
        if xvfb is not None:
            base.terminate_group(xvfb, grace=2.0)
        time.sleep(0.2)
        orphans = base.find_orphans()
        checks.check("0 huérfanos finales", len(orphans) == 0, orphans)
        result["checks"] = checks.items
        result["failed_checks"] = checks.failed
        result["checks_total"] = len(checks.items)
        result["checks_ok"] = sum(1 for item in checks.items if item.get("ok"))
        result["orphans"] = orphans
        result["ok"] = checks.ok and not result.get("error")
        shutil.rmtree(tempdir, ignore_errors=True)
        result["tempdir_removed"] = not tempdir.exists()
    return result


def measure_run(run, interval, out_path):
    proc = subprocess.run(
        [
            sys.executable,
            str(MEASURE),
            "--pid",
            str(run.shell.pid),
            "--interval",
            str(interval),
            "--json-out",
            str(out_path),
        ],
        capture_output=True,
        text=True,
        timeout=interval + 25,
    )
    if proc.returncode != 0:
        raise RuntimeError(
            f"measure.py falló rc={proc.returncode}: {proc.stderr}"
        )
    return json.loads(proc.stdout)


def run_measure_sleep(out_dir, name="measure-sleep", multiprocess=False, repeats=2):
    result = {
        "scenario": name,
        "mode": "measure-sleep",
        "multiprocess": multiprocess,
        "repeats": repeats,
        "sleep_after_secs": 8,
        "ok": False,
    }
    reps = []
    all_checks = Checks()
    for rep in range(1, repeats + 1):
        suffix = "" if rep == 1 else f"-rep{rep}"
        rep_result = measure_sleep_once(out_dir, name, multiprocess, suffix)
        reps.append(rep_result)
        prefix = f"rep{rep}: " if repeats > 1 else ""
        for item in rep_result.get("checks", []):
            all_checks.check(prefix + item["name"], item["ok"], item.get("detail"))
    result["runs"] = reps
    result["checks"] = all_checks.items
    result["failed_checks"] = all_checks.failed
    result["checks_total"] = len(all_checks.items)
    result["checks_ok"] = sum(1 for item in all_checks.items if item.get("ok"))
    result["ok"] = all_checks.ok and all(r.get("ok") for r in reps)
    # Comparación resumida de la primera repetición.
    if reps:
        first = reps[0]
        awake = first.get("metrics_awake") or {}
        asleep = first.get("metrics_sleeping") or {}
        result["comparison"] = {
            "awake": {k: awake.get(k) for k in ("process_count", "thread_count", "pss_mib", "rss_mib", "private_mib", "cpu_pct_one_core")},
            "sleeping": {k: asleep.get(k) for k in ("process_count", "thread_count", "pss_mib", "rss_mib", "private_mib", "cpu_pct_one_core")},
            "delta": {
                "process_count": (asleep.get("process_count") or 0) - (awake.get("process_count") or 0),
                "thread_count": (asleep.get("thread_count") or 0) - (awake.get("thread_count") or 0),
                "pss_mib": round((asleep.get("pss_mib") or 0) - (awake.get("pss_mib") or 0), 2),
                "rss_mib": round((asleep.get("rss_mib") or 0) - (awake.get("rss_mib") or 0), 2),
                "private_mib": round((asleep.get("private_mib") or 0) - (awake.get("private_mib") or 0), 2),
            },
        }
    return result


def measure_sleep_once(out_dir, name, multiprocess, suffix):
    display = pick_display()
    tempdir, env = new_temp_dir(f"{name}{suffix}")
    env["DISPLAY"] = display
    xvfb = None
    run = None
    checks = Checks()
    result = {
        "scenario": name,
        "suffix": suffix,
        "display": display,
        "multiprocess": multiprocess,
        "ok": False,
    }
    try:
        xvfb = base.start_xvfb(env, display)
        args = [
            "--width",
            str(VIEW_W),
            "--height",
            str(VIEW_H),
            "--tabs",
            "3",
            "--sleep-after-secs",
            "8",
        ]
        if multiprocess:
            args.append("--multiprocess")
        args.append(MEMORY_URL)
        run = base.Run(f"measure{suffix}", env, display, args, out_dir)
        run.start()
        for tab in (1, 2, 3):
            run.wait_load(tab, 25.0, 0)
            run.wait_title(tab, "Fixture S2c", 10.0, 0)
        # Sembrar formulario+scroll en 2 y 3 (como en el smoke de restauración).
        wait_key_switch(run, "ctrl+2", 2)
        snap2 = seed_form_and_scroll(run, 2, "gato", 8, "m_tab2")
        saved2 = {"name": (snap2.get("formValues", {}).get("name") or {}).get("value"), "scrollY": snap2.get("scrollY", 0)}
        wait_key_switch(run, "ctrl+3", 3)
        snap3 = seed_form_and_scroll(run, 3, "perro", 5, "m_tab3")
        saved3 = {"name": (snap3.get("formValues", {}).get("name") or {}).get("value"), "scrollY": snap3.get("scrollY", 0)}
        wait_key_switch(run, "ctrl+1", 1)
        state_awake = run.state("awake")
        result["state_awake"] = state_awake
        checks.check(
            "3 pestañas despiertas antes de medir",
            state_awake.get("tab_count") == 3
            and all(not tab.get("sleeping") for tab in state_awake.get("tabs", [])),
            state_awake,
        )
        json_awake = out_dir / f"{name}{suffix}.awake.metrics.json"
        metrics_awake = measure_run(run, 2.0, json_awake)
        result["metrics_awake"] = metrics_awake
        # Esperar a que duerman las dos inactivas.
        sleep2 = run.wait(
            lambda line: line.startswith("S2_EVENT tab_sleep tab=2 "),
            15.0,
            "tab_sleep tab=2 (medición)",
            0,
        )
        sleep3 = run.wait(
            lambda line: line.startswith("S2_EVENT tab_sleep tab=3 "),
            120.0,
            "tab_sleep tab=3 (medición)",
            0,
        )
        time.sleep(0.6)
        state_sleep = wait_state_matching(
            run,
            "sleeping",
            lambda st: all(
                tab.get("sleeping")
                for tab in st.get("tabs", [])
                if tab.get("id") in (2, 3)
            )
            and st.get("active_id") == 1,
            timeout=5.0,
        )
        result["state_sleeping"] = state_sleep
        checks.check(
            "2 pestañas dormidas (Sleeping) durante la medición",
            all(
                tab.get("sleeping") is True and tab.get("load") == "Sleeping"
                for tab in state_sleep.get("tabs", [])
                if tab.get("id") in (2, 3)
            )
            and next((t for t in state_sleep.get("tabs", []) if t.get("id") == 1), {}).get("sleeping") is False,
            state_sleep,
        )
        win_name = get_window_name(run)
        checks.check("título de ventana marca 2 dormidas", "2 dormidas" in win_name, win_name)
        json_sleep = out_dir / f"{name}{suffix}.sleeping.metrics.json"
        metrics_sleep = measure_run(run, 3.0, json_sleep)
        result["metrics_sleeping"] = metrics_sleep
        delta_pss = round(metrics_sleep.get("pss_mib", 0.0) - metrics_awake.get("pss_mib", 0.0), 2)
        result["delta_pss_mib"] = delta_pss
        checks.check(
            "dormir 2 pestañas reduce PSS y libera hilos (mono) o procesos (mp)",
            delta_pss < 0
            and metrics_sleep.get("thread_count", 0) <= metrics_awake.get("thread_count", 0),
            {
                "awake": metrics_awake.get("pss_mib"),
                "sleeping": metrics_sleep.get("pss_mib"),
                "delta_pss_mib": delta_pss,
                "threads_awake": metrics_awake.get("thread_count"),
                "threads_sleeping": metrics_sleep.get("thread_count"),
                "procs_awake": metrics_awake.get("process_count"),
                "procs_sleeping": metrics_sleep.get("process_count"),
            },
        )
        if multiprocess:
            checks.check(
                "multiprocess: dormir 2 pestañas cierra 2 procesos de contenido",
                metrics_sleep.get("process_count", 0) < metrics_awake.get("process_count", 0),
                {
                    "awake": metrics_awake.get("process_count"),
                    "sleeping": metrics_sleep.get("process_count"),
                },
            )
        # Despertar tab 2 y comprobar restauración real.
        wake_start = run.collector.index()
        run.xdo.key("ctrl+2")
        run.wait(
            lambda line: line.startswith("S2_EVENT tab_wake tab=2 "),
            8.0,
            "tab_wake tab=2 (medición)",
            wake_start,
        )
        run.wait(
            lambda line: line == "S2_EVENT load tab=2 status=Complete",
            20.0,
            "load Complete tab=2 (medición)",
            wake_start,
        )
        run.wait(
            lambda line: line.startswith("S2_EVENT tab_restore tab=2 "),
            10.0,
            "tab_restore tab=2 (medición)",
            wake_start,
        )
        run.wait(
            lambda line: line.startswith("S2_EVAL tab=2 restore "),
            10.0,
            "S2_EVAL restore tab=2 (medición)",
            wake_start,
        )
        time.sleep(0.7)
        snap_wake = run.snapshot("medicion_tab2_restaurada", tab_id=2)
        wake_name = (snap_wake.get("formValues", {}).get("name") or {}).get("value")
        wake_scroll = snap_wake.get("scrollY", 0)
        result["restored"] = {
            "saved": saved2,
            "woke": {"name": wake_name, "scrollY": wake_scroll},
            "saved_tab3": saved3,
            "sleep_lines": [sleep2[1], sleep3[1]],
        }
        checks.check(
            "después de medir, despertar tab 2 restaura input+scroll",
            wake_name == "gato"
            and abs(wake_scroll - saved2["scrollY"]) <= 100
            and wake_scroll >= 150,
            result["restored"],
        )
        exit_code = run.exit_ctrl_q()
        result["exit_code"] = exit_code
        checks.check("salida limpia Ctrl+Q (código 0)", exit_code == 0, exit_code)
    except Exception as exc:  # noqa: BLE001
        result["error"] = f"{type(exc).__name__}: {exc}"
    finally:
        if run is not None:
            run.cleanup()
        if run is not None and run.collector is not None:
            time.sleep(0.15)
            log_path = out_dir / f"{name}{suffix}.log"
            log_path.write_text(run.collector.text() + "\n", encoding="utf-8")
            extra = collect_extra(run)
            result["log_file"] = str(log_path)
            result["errors"] = extra["errors"]
            result["shields_errors"] = extra["shields_errors"]
            result["panics"] = extra["panics"]
            result["crashes"] = extra["crashes"]
            checks.check(
                "logs sin S2_ERROR/S2_WARN/errores shields/panics/crashes",
                not extra["errors"]
                and not extra["shields_errors"]
                and not extra["panics"]
                and not extra["crashes"],
                {
                    "errors": (extra["errors"] + extra["shields_errors"])[:8],
                    "panics": extra["panics"][:5],
                    "crashes": extra["crashes"][:5],
                },
            )
        if xvfb is not None:
            base.terminate_group(xvfb, grace=2.0)
        time.sleep(0.2)
        orphans = base.find_orphans()
        checks.check("0 huérfanos", len(orphans) == 0, orphans)
        result["orphans"] = orphans
        result["checks"] = checks.items
        result["failed_checks"] = checks.failed
        result["checks_total"] = len(checks.items)
        result["checks_ok"] = sum(1 for item in checks.items if item.get("ok"))
        result["ok"] = checks.ok and not result.get("error")
        shutil.rmtree(tempdir, ignore_errors=True)
        result["tempdir_removed"] = not tempdir.exists()
    return result


def compact(result):
    out = {
        "scenario": result.get("scenario"),
        "mode": result.get("mode"),
        "ok": result.get("ok"),
        "checks_total": result.get("checks_total"),
        "checks_ok": result.get("checks_ok"),
        "failed_checks": result.get("failed_checks"),
        "error": result.get("error"),
    }
    if "comparison" in result:
        out["comparison"] = result["comparison"]
    elif "metrics_awake" in result:
        out["metrics_awake"] = {
            key: result["metrics_awake"].get(key)
            for key in ("process_count", "thread_count", "pss_mib", "rss_mib", "private_mib", "cpu_pct_one_core")
        }
        out["metrics_sleeping"] = {
            key: result["metrics_sleeping"].get(key)
            for key in ("process_count", "thread_count", "pss_mib", "rss_mib", "private_mib", "cpu_pct_one_core")
        }
        out["delta_pss_mib"] = result.get("delta_pss_mib")
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--scenario",
        choices=[
            "all",
            "s2c",
            "s2c-mp",
            "shields",
            "shields-mp",
            "palette",
            "measure-sleep",
            "measure-sleep-mp",
        ],
        default="all",
    )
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
        ["s2c", "s2c-mp", "shields", "shields-mp", "palette", "measure-sleep", "measure-sleep-mp"]
        if args.scenario == "all"
        else [args.scenario]
    )
    results = []
    for scenario in wanted:
        print(f"== ejecutando escenario {scenario} ==", file=sys.stderr, flush=True)
        if scenario == "s2c":
            result = run_sleep_restore(args.out_dir, "s2c", multiprocess=False)
        elif scenario == "s2c-mp":
            result = run_sleep_restore(
                args.out_dir, "s2c-mp", multiprocess=True, sleep_secs=5
            )
        elif scenario == "shields":
            result = run_shields(args.out_dir, "shields", multiprocess=False)
        elif scenario == "shields-mp":
            result = run_shields(args.out_dir, "shields-mp", multiprocess=True)
        elif scenario == "palette":
            result = run_palette(args.out_dir, "palette", multiprocess=False)
        elif scenario == "measure-sleep":
            result = run_measure_sleep(
                args.out_dir,
                "measure-sleep",
                multiprocess=False,
                repeats=args.measure_repeats,
            )
        else:
            result = run_measure_sleep(
                args.out_dir,
                "measure-sleep-mp",
                multiprocess=True,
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
        "s2c": True,
        "binary": str(BIN),
        "target_dir": str(base.TARGET_DIR),
        "home_base": str(base.S2_HOME_BASE),
        "test_marker": base.TEST_MARKER.decode(),
        "scenarios": [compact(r) for r in results],
    }
    (args.out_dir / "_summary.json").write_text(
        json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    return 0 if all(r.get("ok") for r in results) else 1


if __name__ == "__main__":
    sys.exit(main())
