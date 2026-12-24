#!/usr/bin/env python3
"""Mide la PoC wry en Linux (WebKitGTK) bajo Xvfb: 1/3/5 pestañas, hide/discard.

Uso (desde experiments/wry-poc, con el binario ya compilado en release):
    python3 scripts/medir-memoria-linux.py [--bin target/release/jupiter-wry-poc]

Necesita `Xvfb` y `xdpyinfo`. Usa un perfil temporal por celda y HOME/XDG aislados.
Muestrea PSS/RSS/privada de `smaps_rollup` a los ~4,2 s del lanzamiento y CPU durante
2 s (desde ~2,2 s), igual que el script de Windows (`medir-memoria.ps1`).
"""
import argparse
import json
import os
import shutil
import subprocess
import tempfile
import time

DISPLAY = ":99"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", default="target/release/jupiter-wry-poc")
    ap.add_argument("--close-ms", type=int, default=7000)
    args = ap.parse_args()

    base = tempfile.mkdtemp(prefix="jupiter-wry-bench-")
    os.chmod(base, 0o700)
    xvfb = subprocess.Popen(
        ["Xvfb", DISPLAY, "-screen", "0", "1280x860x24"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    env = os.environ.copy()
    env.update({
        "HOME": base,
        "XDG_RUNTIME_DIR": base,
        "DISPLAY": DISPLAY,
        "WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS": "1",
    })
    for _ in range(50):
        if subprocess.run(["xdpyinfo"], env=env,
                          stdout=subprocess.DEVNULL,
                          stderr=subprocess.DEVNULL).returncode == 0:
            break
        time.sleep(0.1)

    clk = os.sysconf("SC_CLK_TCK")

    def descendants(root):
        ppid = {}
        comm = {}
        for name in os.listdir("/proc"):
            if not name.isdigit():
                continue
            try:
                stat = open(f"/proc/{name}/stat").read()
                r = stat.rfind(")")
                fields = stat[r + 2:].split()
                ppid[int(name)] = int(fields[1])
                comm[int(name)] = stat[stat.find("(") + 1:r]
            except Exception:
                pass
        res = {root}
        changed = True
        while changed:
            changed = False
            for pid, pp in ppid.items():
                if pid not in res and pp in res:
                    res.add(pid)
                    changed = True
        return res, comm

    def metrics(root):
        pids, comm = descendants(root)
        pss = rss = priv = 0
        for pid in pids:
            try:
                vals = {}
                for line in open(f"/proc/{pid}/smaps_rollup"):
                    if line.startswith(("Pss:", "Rss:", "Private_Clean:", "Private_Dirty:")):
                        parts = line.split()
                        vals[parts[0].rstrip(":")] = int(parts[1])
                pss += vals.get("Pss", 0)
                rss += vals.get("Rss", 0)
                priv += vals.get("Private_Clean", 0) + vals.get("Private_Dirty", 0)
            except Exception:
                pass
        names = [comm.get(pid, "?") for pid in pids]
        return pids, pss / 1024, rss / 1024, priv / 1024, names

    def cpu_ticks(root):
        pids, _ = descendants(root)
        total = 0
        for pid in pids:
            try:
                stat = open(f"/proc/{pid}/stat").read()
                r = stat.rfind(")")
                fields = stat[r + 2:].split()
                total += int(fields[11]) + int(fields[12])
            except Exception:
                pass
        return total

    results = []
    try:
        for tabs in (1, 3, 5):
            for policy in ("hide", "discard"):
                profile = os.path.join(base, f"prof-{tabs}-{policy}")
                log = open(os.path.join(base, f"out-{tabs}-{policy}.log"), "w")
                app = subprocess.Popen(
                    [args.bin, "--tabs", str(tabs), "--policy", policy,
                     "--close-after-ms", str(args.close_ms), "--profile", profile],
                    env=env, stdout=log, stderr=subprocess.STDOUT,
                )
                time.sleep(2.2)
                c0 = cpu_ticks(app.pid)
                t0 = time.time()
                time.sleep(2.0)
                c1 = cpu_ticks(app.pid)
                dt = time.time() - t0
                pids, pss, rss, priv, names = metrics(app.pid)
                cpu = (c1 - c0) / clk / dt * 100 if dt > 0 else 0
                try:
                    rc = app.wait(timeout=10)
                except Exception:
                    app.kill()
                    rc = "killed"
                time.sleep(1.0)
                alive = 0
                for pid in pids:
                    try:
                        os.kill(pid, 0)
                        alive += 1
                    except Exception:
                        pass
                row = {
                    "tabs": tabs,
                    "policy": policy,
                    "procs": len(pids),
                    "pss_mib": round(pss, 1),
                    "rss_mib": round(rss, 1),
                    "private_mib": round(priv, 1),
                    "cpu_pct_1core": round(cpu, 2),
                    "alive_after": alive,
                    "rc": rc,
                    "webkit_procs": sum(1 for n in names if "WebKit" in n),
                }
                results.append(row)
                print(json.dumps(row, ensure_ascii=False), flush=True)
                log.close()
    finally:
        xvfb.terminate()
        try:
            xvfb.wait(timeout=4)
        except Exception:
            xvfb.kill()
        shutil.rmtree(base, ignore_errors=True)
    print(json.dumps(results, ensure_ascii=False, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
