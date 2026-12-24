#!/usr/bin/env python3
"""Prueba de reproducción real de YouTube en la PoC WebKitGTK bajo Xvfb.

Uso: scripts/test-youtube-linux.py <url> <W> <H> <label> [smoke_s]

Lanza Xvfb :98, abre la URL con --media-probe --window-size WxH, espera la carga,
hace clic en el centro (gesto de usuario real con xdotool) y, si hace falta, pulsa
espacio; espera a que currentTime avance y mide PSS/RSS/privada y CPU durante 8 s.
Imprime un resumen JSON y deja el log en /tmp/opencode/yt-<label>.log.
Requiere: Xvfb, xdpyinfo, xdotool y el binario release compilado.
"""
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIN = os.environ.get("WK_BIN", str(ROOT / "target/release/jupiter-webkitgtk-poc"))
DISP = os.environ.get("WK_DISPLAY", ":98")


def descendants(root):
    ppid = {}
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        try:
            stat = open(f"/proc/{name}/stat").read()
            r = stat.rfind(")")
            fields = stat[r + 2:].split()
            ppid[int(name)] = int(fields[1])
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
    return res


def metrics(root):
    pids = descendants(root)
    pss = rss = priv = 0
    names = []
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
            names.append(open(f"/proc/{pid}/comm").read().strip())
        except Exception:
            pass
    return pids, pss / 1024, rss / 1024, priv / 1024, names


def cpu_ticks(root):
    total = 0
    for pid in descendants(root):
        try:
            stat = open(f"/proc/{pid}/stat").read()
            r = stat.rfind(")")
            fields = stat[r + 2:].split()
            total += int(fields[11]) + int(fields[12])
        except Exception:
            pass
    return total


def parse_samples(log_path):
    samples = []
    if not os.path.exists(log_path):
        return samples
    for line in open(log_path, errors="replace"):
        if "MEDIA sample=" not in line:
            continue
        i = line.find('{"href"')
        if i < 0:
            continue
        try:
            d = json.loads(line[i:])
        except Exception:
            continue
        samples.append((line.split("]", 1)[0] + "]", d))
    return samples


def main():
    url, w, h, label = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
    smoke = int(sys.argv[5]) if len(sys.argv) > 5 else 42
    base = f"/tmp/opencode/yt-{label}"
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(base + "/home")
    os.chmod(base, 0o700)
    log = f"/tmp/opencode/yt-{label}.log"
    if os.path.exists(log):
        os.remove(log)
    xvfb = subprocess.Popen(
        ["Xvfb", DISP, "-screen", "0", f"{w}x{h}x24"],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    env = os.environ.copy()
    env.update({
        "HOME": base + "/home",
        "XDG_RUNTIME_DIR": base,
        "DISPLAY": DISP,
        "WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS": "1",
    })
    for _ in range(60):
        if subprocess.run(["xdpyinfo"], env=env, stdout=subprocess.DEVNULL,
                          stderr=subprocess.DEVNULL).returncode == 0:
            break
        time.sleep(0.1)

    out = open(base + "/app.out", "w")
    app = subprocess.Popen(
        [BIN, "--temp-profile", "--window-size", f"{w}x{h}", "--url", url,
         "--media-probe", "--smoke", str(smoke), "--log", log],
        env=env, stdout=out, stderr=subprocess.STDOUT,
    )
    try:
        t0 = time.time()
        loaded = False
        while time.time() - t0 < 35:
            if os.path.exists(log) and "LOAD_FINISHED" in open(log, errors="replace").read():
                loaded = True
                break
            if app.poll() is not None:
                break
            time.sleep(0.2)
        time.sleep(8)
        # Gesto de usuario real: clic en el centro del vídeo (enfoca y reproduce).
        subprocess.run(["xdotool", "mousemove", str(w // 2), str(int(h * 0.55)),
                        "click", "1"], env=env)

        def is_playing():
            for _, d in parse_samples(log)[-3:]:
                if (not d.get("paused")) and d.get("currentTime", 0) > 0.3 and d.get("playerState") == 1:
                    return True
            return False

        playing = False
        wait_until = time.time() + 8
        while time.time() < wait_until:
            if is_playing():
                playing = True
                break
            if app.poll() is not None:
                break
            time.sleep(0.5)
        if not playing and app.poll() is None:
            # Si el clic no bastó, probar espacio una sola vez.
            subprocess.run(["xdotool", "key", "space"], env=env)
            wait_until = time.time() + 8
            while time.time() < wait_until:
                if is_playing():
                    playing = True
                    break
                if app.poll() is not None:
                    break
                time.sleep(0.5)
        # Medir CPU 8 s y memoria al final (si está reproduciendo).
        clk = os.sysconf("SC_CLK_TCK")
        c0 = cpu_ticks(app.pid)
        t_start = time.time()
        time.sleep(8.0)
        c1 = cpu_ticks(app.pid)
        dt = time.time() - t_start
        pids, pss, rss, priv, names = metrics(app.pid)
        cpu = (c1 - c0) / clk / dt * 100 if dt > 0 else 0
        samples = parse_samples(log)
        try:
            rc = app.wait(timeout=max(1, smoke - (time.time() - t0) + 10))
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
        summary = {
            "label": label, "url": url, "window": f"{w}x{h}", "loaded": loaded,
            "playing": playing, "rc": rc, "procs": len(pids), "pss_mib": round(pss, 1),
            "rss_mib": round(rss, 1), "private_mib": round(priv, 1),
            "cpu_pct_1core": round(cpu, 2), "alive_after": alive,
            "names": names,
        }
        last = samples[-1][1] if samples else {}
        st = last.get("stats") or {}
        summary["last"] = {
            "paused": last.get("paused"), "currentTime": last.get("currentTime"),
            "readyState": last.get("readyState"), "videoWidth": last.get("videoWidth"),
            "videoHeight": last.get("videoHeight"), "dropped": last.get("dropped"),
            "total": last.get("total"), "playerState": last.get("playerState"),
            "resolution": st.get("resolution"), "codecs": st.get("codecs"),
            "dims_and_frames": st.get("dims_and_frames"),
        }
        # Resumen de muestras relevantes
        summary["samples"] = [
            {
                "ts": ts, "paused": d.get("paused"), "t": d.get("currentTime"),
                "state": d.get("playerState"),
                "res": (d.get("stats") or {}).get("resolution"),
                "codecs": (d.get("stats") or {}).get("codecs"),
                "drop_total": d.get("total"),
            }
            for ts, d in samples
        ]
        print(json.dumps(summary, ensure_ascii=False, indent=1))
        with open(f"/tmp/opencode/yt-{label}.json", "w") as f:
            json.dump(summary, f, ensure_ascii=False, indent=1)
    finally:
        if app.poll() is None:
            app.kill()
        out.close()
        xvfb.terminate()
        try:
            xvfb.wait(timeout=4)
        except Exception:
            xvfb.kill()
        shutil.rmtree(base, ignore_errors=True)


if __name__ == "__main__":
    main()
