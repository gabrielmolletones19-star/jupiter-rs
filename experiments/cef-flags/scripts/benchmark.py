#!/usr/bin/env python3
"""Benchmark reproducible de flags CEF en Linux/Xvfb aislado.

Mide N repeticiones del escenario:
  - app release en Xvfb propio (1440x940, ventana 1280x860)
  - 3 pestañas abiertas con Ctrl+L/Ctrl+T (xdotool): A=127.0.0.1, B=localhost, C=127.0.0.2
  - cada página con 2 iframes cross-site + JS + fetch same/cross-origin
  - reposo estable y ventana de medición de 10 s (PSS/RSS/privada/CPU/hilos/procesos)
  - verificación funcional de DOM/iframes/requests en cada repetición
"""
import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPTS_DIR))

import cdp  # noqa: E402
import harness as H  # noqa: E402


def scan_app_log(log_path):
    text = ""
    try:
        text = Path(log_path).read_text(encoding="utf-8", errors="replace")
    except OSError:
        pass
    lines = text.splitlines()
    markers = (
        "fatal", "check failed", "trace/breakpoint", "sigsegv", "sigtrap",
        "segmentation fault", "crash", "killed",
    )
    interesting = [
        ln for ln in lines
        if any(m in ln.lower() for m in markers)
    ]
    return {
        "lines": len(lines),
        "interesting_count": len(interesting),
        "interesting_sample": interesting[:15],
        "tail": lines[-12:],
    }


def wait_target_fixture_ready(target, timeout=15.0):
    state = None
    last_err = None
    for _ in range(3):
        try:
            state = cdp.evaluate(
                target["webSocketDebuggerUrl"], "window.__jupFixtureReady()",
                timeout=timeout,
            )
            if state and state.get("ready"):
                return state
        except Exception as exc:  # noqa: BLE001
            last_err = str(exc)
            time.sleep(0.25)
    if state is not None:
        return state
    raise RuntimeError(f"fixture no listo en {target.get('url')}: {last_err}")


def run_rep(rep_index, args, xvfb, fixture):
    rep_dir = Path(args.run_root) / f"rep-{rep_index}"
    rep_dir.mkdir(parents=True, exist_ok=True)
    fixture.clear_log()
    cdp_port = H.free_ports(1)[0]
    env, dirs, cache_used = H.prepare_run_env(
        rep_dir, xvfb.display, cdp_port, lists_cache=args.lists_cache
    )
    log_path = rep_dir / "app.log"
    proc = None
    root_pid = None
    log_fh = None
    run = {
        "rep": rep_index,
        "cdp_port": cdp_port,
        "run_dir": str(rep_dir),
        "fixture_origins": dict(fixture.origins),
        "lists_cache": cache_used,
        "ok": False,
    }
    try:
        if H.find_processes_by_binary(H.APP_BIN):
            raise RuntimeError("hay otro proceso jupiter-rs de este binario antes de lanzar")
        proc, t_launch, log_fh = H.launch_app(env, log_path)
        root_pid = proc.pid
        run["root_pid"] = root_pid
        wid, window_ready = H.wait_window(env, t_launch, timeout=30.0)
        cdp_pages = H.wait_cdp_ready(cdp_port, timeout=30.0)
        cdp_ready = time.monotonic() - t_launch
        run["wid"] = wid
        run["startup"] = {
            "window_ready_seconds": round(window_ready, 3),
            "cdp_ready_seconds": round(cdp_ready, 3),
            "initial_cdp_pages": len(cdp_pages),
        }

        expected = H.expected_fixture(fixture.origins)
        navs = {}
        # Pestaña inicial (nueva pestaña interna) -> A
        t_nav = time.monotonic()
        target_a = H.navigate_ui(
            env, wid, cdp_port,
            fixture.origins["A"] + expected["pages"]["A"]["path"],
            expected["pages"]["A"]["title"],
        )
        navs["A"] = round(time.monotonic() - t_nav, 3)
        wait_target_fixture_ready(target_a)

        # Ctrl+T -> B
        t_nav = time.monotonic()
        H.open_new_tab_ui(env, wid, cdp_port)
        target_b = H.navigate_ui(
            env, wid, cdp_port,
            fixture.origins["B"] + expected["pages"]["B"]["path"],
            expected["pages"]["B"]["title"],
        )
        navs["B"] = round(time.monotonic() - t_nav, 3)
        wait_target_fixture_ready(target_b)

        # Ctrl+T -> C (queda activa)
        t_nav = time.monotonic()
        H.open_new_tab_ui(env, wid, cdp_port)
        target_c = H.navigate_ui(
            env, wid, cdp_port,
            fixture.origins["C"] + expected["pages"]["C"]["path"],
            expected["pages"]["C"]["title"],
        )
        navs["C"] = round(time.monotonic() - t_nav, 3)
        wait_target_fixture_ready(target_c)
        fixture_ready = time.monotonic() - t_launch
        run["startup"]["fixture_ready_seconds"] = round(fixture_ready, 3)
        run["startup"]["navigation_seconds"] = navs

        verify1 = H.verify_pages(cdp_port, fixture.origins)
        reqs1 = H.verify_server_requests(fixture.read_requests(), verify1["expected"])
        load_origins = {
            label: st.get("timeOrigin")
            for label, st in verify1["states"].items()
        }
        run["time_origins_at_load"] = load_origins
        run["verification_at_load"] = {
            "ok": verify1["ok"] and reqs1["ok"],
            "page_ok": verify1["ok"],
            "requests_ok": reqs1["ok"],
            "failed_checks": [c for c in verify1["checks"] + reqs1["checks"] if not c["ok"]],
            "checks_total": len(verify1["checks"]) + len(reqs1["checks"]),
            "requests_summary": reqs1["summary"],
        }

        # Reposo estable antes de medir.
        time.sleep(args.settle)
        if proc.poll() is not None:
            raise RuntimeError(f"la app terminó durante el reposo (rc={proc.returncode})")

        before = H.verify_pages(cdp_port, fixture.origins)
        run["verification_before_measure"] = {
            "ok": before["ok"],
            "failed_checks": [c for c in before["checks"] if not c["ok"]],
        }
        measurement = H.measure_window(
            root_pid, args.measure, H.APP_BIN, cdp_port=cdp_port
        )
        run["measurement"] = measurement
        if proc.poll() is not None:
            raise RuntimeError(
                f"la app terminó durante la medición (rc={proc.returncode})"
            )
        after = H.verify_pages(cdp_port, fixture.origins)
        reqs_after = H.verify_server_requests(fixture.read_requests(), after["expected"])
        pages_after = cdp.pages(cdp_port)
        after_origins = {
            label: st.get("timeOrigin")
            for label, st in after["states"].items()
        }
        before_origins = {
            label: st.get("timeOrigin")
            for label, st in before["states"].items()
        }
        origins_stable = (
            load_origins == before_origins == after_origins
            and all(load_origins.values())
        )
        run["post_measure"] = {
            "alive": proc.poll() is None,
            "pages_ok": after["ok"],
            "requests_ok": reqs_after["ok"],
            "failed_checks": [
                c for c in after["checks"] + reqs_after["checks"] if not c["ok"]
            ],
            "cdp_page_count": len(pages_after),
            "cdp_page_urls": [p.get("url") for p in pages_after],
            "time_origins_at_after": after_origins,
            "time_origins_stable": origins_stable,
        }
        run["ok"] = bool(
            run["verification_at_load"]["ok"]
            and before["ok"]
            and after["ok"]
            and reqs_after["ok"]
            and run["post_measure"]["alive"]
            and origins_stable
            and measurement["processes"] >= 1
        )
        run["app_exit_code_before_terminate"] = proc.poll()
    finally:
        leftover = []
        if root_pid is not None:
            leftover = H.terminate_app(proc, root_pid, H.APP_BIN)
        elif proc is not None:
            leftover = H.terminate_app(proc, proc.pid, H.APP_BIN)
        if proc is not None:
            run["app_exit_code_after_terminate"] = proc.poll()
        run["leftover_pids"] = leftover
        try:
            if log_fh is not None:
                log_fh.close()
        except Exception:
            pass
        run["app_log"] = scan_app_log(log_path)
    return run


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--candidate", default="baseline", help="Nombre del candidato (p. ej. baseline, candidate-a)")
    ap.add_argument("--reps", type=int, default=3)
    ap.add_argument("--settle", type=float, default=10.0,
                    help="Segundos de reposo estable tras cargar las 3 pestañas")
    ap.add_argument("--measure", type=float, default=10.0,
                    help="Ventana de medición de CPU/RAM en segundos")
    ap.add_argument("--out", default=None, help="Fichero JSON de resultados")
    ap.add_argument("--lists-cache", default=None,
                    help="Caché lists-v2.txt local para evitar descarga de Escudos")
    args = ap.parse_args()

    if not H.APP_BIN.exists():
        raise SystemExit(f"falta {H.APP_BIN}; ejecuta cargo build --release")
    foreign = H.find_processes_by_binary(H.APP_BIN)
    if foreign:
        raise SystemExit(f"hay procesos jupiter-rs de este binario: {foreign}")
    if shutil.which("Xvfb") is None or shutil.which("xdotool") is None:
        raise SystemExit("faltan Xvfb o xdotool")

    out_path = Path(args.out) if args.out else H.EXP_DIR / "results" / f"{args.candidate}.json"
    out_path.parent.mkdir(parents=True, exist_ok=True)
    timestamp = time.strftime("%Y%m%d-%H%M%S")
    H.RUN_BASE.mkdir(parents=True, exist_ok=True)
    args.run_root = str(H.RUN_BASE / f"bench-{args.candidate}-{timestamp}")
    Path(args.run_root).mkdir(parents=True, exist_ok=True)

    result = {
        "candidate": args.candidate,
        "generated_at": H.now_iso(),
        "git": H.git_info(),
        "host": H.host_info(),
        "app_binary": str(H.APP_BIN),
        "app_binary_sha256": H.sha256_file(H.APP_BIN),
        "app_binary_bytes": H.APP_BIN.stat().st_size,
        "protocol": {
            "reps": args.reps,
            "settle_seconds": args.settle,
            "measure_seconds": args.measure,
            "xvfb_resolution": H.XVFB_RESOLUTION,
            "app_window": "1280x860 (bounds 140,70)",
            "cdp_enabled_via_env": True,
            "tabs": 3,
            "fixture": "A 127.0.0.1 / B localhost / C 127.0.0.2; 2 iframes cross-site por página",
            "measure_method": "PSS/RSS/privada de smaps_rollup; CPU delta de ticks /proc/<pid>/stat en % de 1 núcleo",
        },
        "run_root": args.run_root,
        "runs": [],
    }

    xvfb = H.XvfbProcess(args.run_root)
    fixture = H.FixtureServer(args.run_root)
    try:
        xvfb.start()
        result["display"] = xvfb.display
        fixture.start()
        result["fixture"] = {
            "ports": fixture.ports,
            "origins": fixture.origins,
            "server_script": str(H.FIXTURE_DIR / "server.py"),
            "log_path": str(fixture.log_path),
        }
        for i in range(1, args.reps + 1):
            print(f"[{args.candidate}] repetición {i}/{args.reps}...", flush=True)
            run = run_rep(i, args, xvfb, fixture)
            result["runs"].append(run)
            result["summary"] = H.summarize_runs(result["runs"])
            out_path.write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
            m = run.get("measurement", {})
            print(
                f"  ok={run['ok']} procs={m.get('processes')} "
                f"renderers={m.get('renderer_processes')} "
                f"pss={m.get('pss_mib')} MiB priv={m.get('private_mib')} MiB "
                f"cpu={m.get('cpu_pct_one_core')}% "
                f"window={run['startup']['window_ready_seconds']}s "
                f"fixture={run['startup']['fixture_ready_seconds']}s",
                flush=True,
            )
    finally:
        fixture.stop()
        xvfb.stop()

    result["summary"] = H.summarize_runs(result["runs"])
    result["all_ok"] = all(r.get("ok") for r in result["runs"])
    out_path.write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"Resultados: {out_path}")
    if not result["all_ok"]:
        sys.exit(2)


if __name__ == "__main__":
    main()
