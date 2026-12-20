#!/usr/bin/env python3
"""Regresión funcional mínima por candidato (Linux/Xvfb aislado).

Comprueba en una sesión nueva:
  - navegación UI (Ctrl+L) y 3 pestañas (Ctrl+T) con orígenes distintos
  - 6 iframes cross-site cargados (JS/DOM/fetch/postMessage) y requests en servidor
  - recarga con F5
  - barra de búsqueda Ctrl+F abrir/escribir/Escape sin crash
  - Ctrl+, abre Ajustes y Ctrl+W la cierra volviendo a las 3 pestañas
  - descarga simple desde el fixture a ~/Downloads
"""
import argparse
import json
import shutil
import sys
import time
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPTS_DIR))

import cdp  # noqa: E402
import harness as H  # noqa: E402


def wait_settings_target(port, timeout=15.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            for p in cdp.pages(port):
                if p.get("title") == "Ajustes":
                    return p
        except Exception:  # noqa: BLE001
            pass
        time.sleep(0.1)
    raise TimeoutError("no apareció la página Ajustes")


def wait_pages_back(port, origins, timeout=15.0):
    expected = H.expected_fixture(origins)["pages"]
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            pages = cdp.pages(port)
            fixture_pages = []
            for label, spec in expected.items():
                prefix = spec["origin"] + spec["path"]
                if any(p.get("url", "").startswith(prefix) for p in pages):
                    fixture_pages.append(label)
            if len(fixture_pages) == 3:
                return
        except Exception:  # noqa: BLE001
            pass
        time.sleep(0.1)
    raise TimeoutError("no volvieron las 3 pestañas del fixture")


def run_regression(args):
    out_path = Path(args.out) if args.out else H.EXP_DIR / "results" / f"regression-{args.candidate}.json"
    out_path.parent.mkdir(parents=True, exist_ok=True)
    timestamp = time.strftime("%Y%m%d-%H%M%S")
    H.RUN_BASE.mkdir(parents=True, exist_ok=True)
    run_root = H.RUN_BASE / f"regression-{args.candidate}-{timestamp}"
    run_root.mkdir(parents=True, exist_ok=True)
    xvfb = H.XvfbProcess(run_root)
    fixture = H.FixtureServer(run_root)
    result = {
        "candidate": args.candidate,
        "generated_at": H.now_iso(),
        "git": H.git_info(),
        "host": H.host_info(),
        "app_binary": str(H.APP_BIN),
        "app_binary_sha256": H.sha256_file(H.APP_BIN),
        "run_dir": str(run_root),
        "steps": {},
        "checks": [],
    }
    proc = None
    root_pid = None
    log_fh = None
    try:
        foreign = H.find_processes_by_binary(H.APP_BIN)
        if foreign:
            raise RuntimeError(f"hay procesos jupiter-rs de este binario: {foreign}")
        xvfb.start()
        fixture.start()
        result["display"] = xvfb.display
        result["fixture"] = {
            "ports": fixture.ports,
            "origins": fixture.origins,
        }
        cdp_port = H.free_ports(1)[0]
        env, dirs, cache_used = H.prepare_run_env(
            run_root, xvfb.display, cdp_port, lists_cache=args.lists_cache
        )
        result["cdp_port"] = cdp_port
        result["lists_cache"] = cache_used
        log_path = run_root / "app.log"
        proc, t_launch, log_fh = H.launch_app(env, log_path)
        root_pid = proc.pid
        result["root_pid"] = root_pid
        wid, window_ready = H.wait_window(env, t_launch, timeout=30.0)
        H.wait_cdp_ready(cdp_port, timeout=30.0)
        result["window_ready_seconds"] = round(window_ready, 3)
        result["wid"] = wid
        expected = H.expected_fixture(fixture.origins)
        expected_pages = expected["pages"]

        # 1) Navegación y 3 pestañas + iframes
        target_a = H.navigate_ui(
            env, wid, cdp_port,
            fixture.origins["A"] + expected_pages["A"]["path"],
            expected_pages["A"]["title"],
        )
        cdp.evaluate(target_a["webSocketDebuggerUrl"], "window.__jupFixtureReady()")
        H.open_new_tab_ui(env, wid, cdp_port)
        target_b = H.navigate_ui(
            env, wid, cdp_port,
            fixture.origins["B"] + expected_pages["B"]["path"],
            expected_pages["B"]["title"],
        )
        cdp.evaluate(target_b["webSocketDebuggerUrl"], "window.__jupFixtureReady()")
        H.open_new_tab_ui(env, wid, cdp_port)
        target_c = H.navigate_ui(
            env, wid, cdp_port,
            fixture.origins["C"] + expected_pages["C"]["path"],
            expected_pages["C"]["title"],
        )
        cdp.evaluate(target_c["webSocketDebuggerUrl"], "window.__jupFixtureReady()")
        verify = H.verify_pages(cdp_port, fixture.origins)
        reqs = H.verify_server_requests(fixture.read_requests(), verify["expected"])
        result["steps"]["navigation_tabs_iframes"] = {
            "ok": verify["ok"] and reqs["ok"],
            "failed_checks": [c for c in verify["checks"] + reqs["checks"] if not c["ok"]],
            "checks_total": len(verify["checks"]) + len(reqs["checks"]),
            "requests_summary": reqs["summary"],
        }

        # 2) F5 recarga la pestaña activa C
        c_target = next(
            p for p in cdp.pages(cdp_port)
            if p.get("url", "").startswith(fixture.origins["C"] + "/c.html")
        )
        cdp.evaluate(c_target["webSocketDebuggerUrl"], "window.__regressionMarker = 12345; true")
        H.xdo(env, "windowfocus", "--sync", str(wid))
        H.xdo(env, "key", "--clearmodifiers", "F5")
        reload_ok = False
        reload_err = None
        last_state = None
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            try:
                c_target = next(
                    p for p in cdp.pages(cdp_port)
                    if p.get("url", "").startswith(fixture.origins["C"] + "/c.html")
                )
                state = cdp.evaluate(
                    c_target["webSocketDebuggerUrl"],
                    "window.__jupFixtureReady().then(function (s) { return "
                    "{marker: typeof window.__regressionMarker, title: s.title, ready: s.ready}; })",
                    timeout=8,
                )
                last_state = state
                if state and state.get("marker") == "undefined" and state.get("ready"):
                    reload_ok = state.get("title") == expected_pages["C"]["title"]
                    break
            except Exception as exc:  # noqa: BLE001
                reload_err = str(exc)
            time.sleep(0.2)
        result["steps"]["reload_f5"] = {
            "ok": reload_ok,
            "error": reload_err,
            "last_state": last_state,
        }

        # 3) Ctrl+F: abrir barra, escribir y cerrar sin crash
        H.xdo(env, "windowfocus", "--sync", str(wid))
        H.xdo(env, "key", "--clearmodifiers", "ctrl+f")
        time.sleep(0.5)
        H.xdo(env, "type", "--delay", "20", "fixture")
        time.sleep(0.6)
        H.xdo(env, "key", "Escape")
        time.sleep(0.4)
        alive_after_find = proc.poll() is None
        verify_after_find = H.verify_pages(cdp_port, fixture.origins)
        result["steps"]["ctrl_f"] = {
            "ok": alive_after_find and verify_after_find["ok"],
            "note": "se abre/escribe/cierra Ctrl+F con xdotool; contador nativo no legible por CDP",
            "alive": alive_after_find,
            "pages_ok": verify_after_find["ok"],
        }

        # 4) Ctrl+, abre Ajustes; Ctrl+W la cierra y vuelven las 3 pestañas
        H.xdo(env, "windowfocus", "--sync", str(wid))
        H.xdo(env, "key", "--clearmodifiers", "ctrl+comma")
        settings_ok = False
        settings_err = None
        try:
            st = wait_settings_target(cdp_port)
            body = cdp.evaluate(
                st["webSocketDebuggerUrl"],
                "({title: document.title, hasSettings: document.body.innerText.includes('Ajustes')})",
                timeout=5,
            )
            settings_ok = body.get("title") == "Ajustes" and body.get("hasSettings") is True
        except Exception as exc:  # noqa: BLE001
            settings_err = str(exc)
        H.xdo(env, "key", "--clearmodifiers", "ctrl+w")
        close_ok = False
        close_err = None
        try:
            wait_pages_back(cdp_port, fixture.origins)
            close_ok = True
        except Exception as exc:  # noqa: BLE001
            close_err = str(exc)
        verify_after_settings = H.verify_pages(cdp_port, fixture.origins)
        result["steps"]["settings_ctrl_comma_ctrl_w"] = {
            "ok": settings_ok and close_ok and verify_after_settings["ok"],
            "settings_opened": settings_ok,
            "settings_error": settings_err,
            "closed_back_to_3_tabs": close_ok,
            "close_error": close_err,
            "pages_ok_after_close": verify_after_settings["ok"],
        }

        # 5) Descarga simple desde el fixture
        c_target = next(
            p for p in cdp.pages(cdp_port)
            if p.get("url", "").startswith(fixture.origins["C"] + "/c.html")
        )
        click_res = cdp.evaluate(
            c_target["webSocketDebuggerUrl"],
            "document.getElementById('download').click(); true",
            user_gesture=True,
        )
        download_path = dirs["home"] / "Downloads" / "cef-flags-regression.txt"
        download_ok = False
        download_err = None
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            if download_path.exists() and download_path.stat().st_size > 0:
                if "jupiter cef-flags regression download" in download_path.read_text(
                    encoding="utf-8", errors="replace"
                ):
                    download_ok = True
                    break
            time.sleep(0.1)
        if not download_ok and not download_path.exists():
            download_err = f"no apareció {download_path}"
        result["steps"]["download"] = {
            "ok": download_ok and click_res is True,
            "path": str(download_path),
            "bytes": download_path.stat().st_size if download_path.exists() else 0,
            "error": download_err,
        }

        final_verify = H.verify_pages(cdp_port, fixture.origins)
        result["steps"]["final_state"] = {
            "ok": proc.poll() is None and final_verify["ok"] and len(cdp.pages(cdp_port)) == 3,
            "alive": proc.poll() is None,
            "pages_ok": final_verify["ok"],
            "cdp_pages": len(cdp.pages(cdp_port)),
        }
        result["all_ok"] = all(s.get("ok") for s in result["steps"].values())
    finally:
        leftover = []
        if root_pid is not None:
            leftover = H.terminate_app(proc, root_pid, H.APP_BIN)
        if proc is not None:
            result["app_exit_code"] = proc.poll()
        result["leftover_pids"] = leftover
        try:
            if log_fh is not None:
                log_fh.close()
        except Exception:
            pass
        fixture.stop()
        xvfb.stop()
    out_path.write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"[{args.candidate}] regresión ok={result.get('all_ok')} -> {out_path}")
    for name, step in result["steps"].items():
        print(f"  {name}: ok={step.get('ok')}")
    if not result.get("all_ok"):
        sys.exit(2)
    return result


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--candidate", default="baseline")
    ap.add_argument("--out", default=None)
    ap.add_argument("--lists-cache", default=None)
    args = ap.parse_args()
    if not H.APP_BIN.exists():
        raise SystemExit(f"falta {H.APP_BIN}; ejecuta cargo build --release")
    run_regression(args)


if __name__ == "__main__":
    main()
