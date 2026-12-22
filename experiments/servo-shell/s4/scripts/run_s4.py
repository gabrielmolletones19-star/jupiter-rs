#!/usr/bin/env python3
"""Smoke S4 de medios/GPU en Servo 0.9.0 (shell S2 con media-gstreamer).

Aislamiento estricto: Xvfb propio en display libre desde :84, HOME/XDG
temporales bajo /tmp/opencode/s4-home, marcador JUPITER_S4_TEST=1 en todos los
procesos propios. NO usa DISPLAY=:0.0, no mata procesos ajenos y solo limpia
grupos propios o procesos con el marcador S4 en /proc/<pid>/environ.

Escenarios:
- jupiter-control: control de arranque/RAM con jupiter://newtab.
- gpu: WebGL/WebGL2/WebGPU/navigator.gpu en s4-gpu.html.
- local-vp9-opus / local-vp8-vorbis / local-h264-aac: <video controls autoplay muted>
  sobre fixtures deterministas locales; clic real en botón Reproducir.
- local-vp8-click: sin autoplay, reproducción iniciada con clic real.
- local-vp9-unmuted: sin autoplay y muted=false (documenta sink de audio).
- youtube: https://www.youtube.com/watch?v=YE7VzlLtp-4, sonda del <video>,
  clic real sobre el reproductor y medición de CPU de 10 s si arranca.

Uso:
    python3 s4/scripts/run_s4.py --list
    python3 s4/scripts/run_s4.py
    python3 s4/scripts/run_s4.py --only local-vp9-opus,youtube
"""
import argparse
import json
import os
import re
import signal
import subprocess
import sys
import tempfile
import threading
import time
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPO = ROOT.parent
SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))
from fixture_server import create_server, reset_state  # noqa: E402

DEFAULT_BIN = REPO / "s2" / "target" / "release" / "servo-s2-shell"
MEASURE = REPO / "s2" / "scripts" / "measure.py"
OUT_DEFAULT = ROOT / "results"
SHOTS_DEFAULT = ROOT / "screenshots"
HOME_BASE = Path("/tmp/opencode/s4-home")
TEST_MARKER = b"JUPITER_S4_TEST=1"
WINDOW_TITLE = "Jupiter Servo S2"
VIEW_W = 1024
VIEW_H = 768
YOUTUBE_URL = "https://www.youtube.com/watch?v=YE7VzlLtp-4"
CONTROL_PROBE = (
    "(function(){try{"
    "var c=document.createElement('canvas');var gl=null;try{gl=c.getContext('webgl');}catch(e){}"
    "return JSON.stringify({kind:'control',readyState:document.readyState,href:String(location.href),"
    "title:document.title,bodyTextLen:document.body?(document.body.innerText||'').length:0,"
    "videos:document.querySelectorAll('video').length,webgl:!!gl,navigatorGpu:typeof navigator.gpu});"
    "}catch(e){return JSON.stringify({kind:'control',error:String(e)});}})()"
)


def build_local_probe_js():
    return (
        "(function(){try{"
        "var s=(window.__s4State?window.__s4State():null);"
        "if(window.__s4Publish)window.__s4Publish();"
        "return JSON.stringify({kind:'s4media',state:s,videoCount:document.querySelectorAll('video').length,"
        "readyStateDoc:document.readyState,href:String(location.href),title:String(document.title).slice(0,120)});"
        "}catch(e){return JSON.stringify({kind:'s4media',error:String(e)});}})()"
    )


def build_gpu_probe_js():
    return (
        "(function(){try{"
        "if(window.__s4GpuPublish)window.__s4GpuPublish();"
        "return JSON.stringify({kind:'s4gpu',gpu:(window.__s4Gpu||null),readyStateDoc:document.readyState,"
        "href:String(location.href),title:String(document.title).slice(0,120),"
        "bodyTextLen:document.body?(document.body.innerText||'').length:0});"
        "}catch(e){return JSON.stringify({kind:'s4gpu',error:String(e)});}})()"
    )


def build_youtube_probe_js():
    return r"""(function(){
function r3(x){return Math.round(x*1000)/1000;}
function ytState(){
  try{
    var v=document.querySelector('video');
    var dt=String(document.title||''); if(dt.indexOf('S4YT ')===0)dt='';
    var base={kind:'s4youtube',t_ms:Math.round(performance.now()),href:String(location.href),
      docTitle:dt.slice(0,160),
      bodyText:document.body?(document.body.innerText||'').replace(/\s+/g,' ').trim().slice(0,260):'',
      videoCount:document.querySelectorAll('video').length,
      iframeCount:document.querySelectorAll('iframe').length,
      playerRect:null,playButton:null,
      events:(window.__s4ytEvents||[]).slice(-30),video:null};
    try{var pr=document.querySelector('#movie_player, .html5-video-player, ytd-player, #player');
      if(pr){var rr=pr.getBoundingClientRect();base.playerRect={x:Math.round(rr.x),y:Math.round(rr.y),w:Math.round(rr.width),h:Math.round(rr.height)};}}catch(_){}
    try{var pb=document.querySelector('.ytp-large-play-button, button.ytp-play-button');
      if(pb){var br=pb.getBoundingClientRect();base.playButton={x:Math.round(br.x),y:Math.round(br.y),w:Math.round(br.width),h:Math.round(br.height)};}}catch(_){}
    if(!v)return base;
    var r=v.getBoundingClientRect(),e=v.error,ranges=[];
    try{var b=v.buffered;for(var i=0;i<b.length;i++)ranges.push([r3(b.start(i)),r3(b.end(i))]);}catch(_){}
    base.video={
      readyState:v.readyState,networkState:v.networkState,
      error:e?{code:e.code,message:String(e.message||'')}:null,
      srcAttr:String(v.getAttribute('src')||'').slice(0,200),
      currentSrc:String(v.currentSrc||'').slice(0,260),
      paused:!!v.paused,ended:!!v.ended,muted:!!v.muted,autoplay:!!v.autoplay,controls:!!v.controls,
      currentTime:r3(v.currentTime||0),
      duration:(typeof v.duration==='number'&&isFinite(v.duration))?r3(v.duration):null,
      videoWidth:v.videoWidth||0,videoHeight:v.videoHeight||0,
      buffered:ranges,seeking:!!v.seeking,volume:v.volume,playbackRate:v.playbackRate,
      rect:{x:Math.round(r.x),y:Math.round(r.y),w:Math.round(r.width),h:Math.round(r.height)},
      quality:null
    };
    try{if(v.getVideoPlaybackQuality){var pq=v.getVideoPlaybackQuality();
      base.video.quality={total:pq.totalVideoFrames,dropped:pq.droppedVideoFrames};}}catch(_){}
    return base;
  }catch(e){return {kind:'s4youtube',error:String(e)};}
}
window.__s4ytState=ytState;
window.__s4ytPublish=function(){try{var s=ytState();document.title='S4YT '+JSON.stringify(s);return s;}catch(e){return {error:String(e)};}};
window.__s4ytEvents=window.__s4ytEvents||[];
function attach(){
  var v=document.querySelector('video');
  if(v&&!v.__s4attached){v.__s4attached=true;
    ['loadstart','loadedmetadata','loadeddata','canplay','canplaythrough','play','playing','pause',
     'waiting','stalled','seeking','seeked','ended','error','durationchange','volumechange','suspend'].forEach(function(n){
      try{v.addEventListener(n,function(){window.__s4ytEvents.push({t:Math.round(performance.now()),ev:n,
        rs:v.readyState,ct:r3(v.currentTime||0),paused:!!v.paused,err:v.error?v.error.code:null});
        if(window.__s4ytEvents.length>60)window.__s4ytEvents.shift();window.__s4ytPublish();});}catch(_){}
    });
  }
}
attach();window.__s4ytPublish();
setInterval(function(){attach();window.__s4ytPublish();},1200);
var s=ytState();s.events=(window.__s4ytEvents||[]).slice(-30);
return JSON.stringify(s);
})()"""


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
        time.sleep(0.04)
    return None


def pick_display(start=84):
    for number in range(start, start + 100):
        if not Path(f"/tmp/.X{number}-lock").exists() and not Path(
            f"/tmp/.X11-unix/X{number}"
        ).exists():
            return f":{number}"
    raise RuntimeError("No hay display libre para Xvfb")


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
            pass
        try:
            proc.wait(timeout=2)
        except subprocess.TimeoutExpired:
            pass


def start_xvfb(display):
    env = os.environ.copy()
    env.pop("DISPLAY", None)
    env.pop("WAYLAND_DISPLAY", None)
    env["JUPITER_S4_TEST"] = "1"
    proc = subprocess.Popen(
        [
            "Xvfb", display, "-screen", "0", "1280x800x24", "-nolisten", "tcp",
            "+extension", "GLX", "+render", "-noreset",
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
    terminate_group(proc)
    raise RuntimeError(f"Xvfb no creó {sock} a tiempo")


def new_temp_env(prefix, display, extra_env=None):
    HOME_BASE.mkdir(parents=True, exist_ok=True)
    tempdir = Path(tempfile.mkdtemp(prefix=f"{prefix}-", dir=str(HOME_BASE)))
    home = tempdir / "home"
    for sub in (
        home, tempdir / "runtime", tempdir / "config", tempdir / "cache", tempdir / "data",
    ):
        sub.mkdir(parents=True, exist_ok=True)
    os.chmod(tempdir / "runtime", 0o700)
    env = os.environ.copy()
    for key in ("WAYLAND_DISPLAY", "DISPLAY"):
        env.pop(key, None)
    env.update(
        {
            "HOME": str(home),
            "XDG_CONFIG_HOME": str(tempdir / "config"),
            "XDG_CACHE_HOME": str(tempdir / "cache"),
            "XDG_DATA_HOME": str(tempdir / "data"),
            "XDG_RUNTIME_DIR": str(tempdir / "runtime"),
            "LIBGL_ALWAYS_SOFTWARE": "1",
            "RUST_BACKTRACE": "1",
            "JUPITER_S4_TEST": "1",
            "DISPLAY": display,
        }
    )
    if extra_env:
        env.update(extra_env)
    return tempdir, env


def _malloc_env():
    return {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY")}


class Xdo:
    def __init__(self, env, display, window_id):
        self.env = dict(env)
        self.env["DISPLAY"] = display
        self.window_id = window_id
        self.calls = []

    def run(self, args, timeout=8):
        result = subprocess.run(
            ["xdotool", *args], env=self.env, capture_output=True, text=True, timeout=timeout
        )
        self.calls.append(
            {"args": ["xdotool", *args], "rc": result.returncode, "stderr": result.stderr.strip()[:200]}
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

    def click_at(self, x, y, button=1):
        self.focus()
        rc, _out, err = self.run(
            ["mousemove", "--window", self.window_id, str(int(x)), str(int(y)), "click", str(button)]
        )
        if rc != 0:
            raise RuntimeError(f"xdotool click falló (rc={rc}): {err}")


def find_window(env, display, timeout=8.0):
    deadline = time.monotonic() + timeout
    env_x = dict(env)
    env_x["DISPLAY"] = display
    last = ""
    while time.monotonic() < deadline:
        result = subprocess.run(
            ["xdotool", "search", "--name", WINDOW_TITLE],
            env=env_x, capture_output=True, text=True, timeout=5,
        )
        if result.returncode == 0 and result.stdout.strip():
            return result.stdout.strip().splitlines()[-1]
        last = result.stderr.strip()
        time.sleep(0.1)
    raise RuntimeError(f"no se encontró la ventana {WINDOW_TITLE}: {last}")


def get_window_geometry(window_id, env, display):
    env_x = dict(env)
    env_x["DISPLAY"] = display
    result = subprocess.run(
        ["xdotool", "getwindowgeometry", "--shell", window_id],
        env=env_x, capture_output=True, text=True, timeout=5,
    )
    if result.returncode != 0:
        return None
    values = {}
    for line in result.stdout.splitlines():
        if "=" in line:
            key, value = line.split("=", 1)
            values[key.strip()] = value.strip()
    try:
        return {
            "x": int(values["X"]), "y": int(values["Y"]),
            "width": int(values["WIDTH"]), "height": int(values["HEIGHT"]),
        }
    except (KeyError, ValueError):
        return None


def scan_marked_processes():
    own = os.getpid()
    found = []
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        pid = int(name)
        if pid == own:
            continue
        try:
            raw_env = Path(f"/proc/{pid}/environ").read_bytes()
        except OSError:
            continue
        if TEST_MARKER not in raw_env.split(b"\0"):
            continue
        try:
            raw_cmd = Path(f"/proc/{pid}/cmdline").read_bytes()
        except OSError:
            raw_cmd = b""
        argv = [part.decode("utf-8", "replace") for part in raw_cmd.split(b"\0") if part]
        try:
            exe = os.readlink(f"/proc/{pid}/exe")
        except OSError:
            exe = ""
        try:
            stat = Path(f"/proc/{pid}/stat").read_text(encoding="utf-8", errors="replace")
            state = stat[stat.rfind(")") + 2 :].split()[0]
        except (OSError, IndexError):
            state = "?"
        if state == "Z":
            continue
        found.append({"pid": pid, "state": state, "exe": exe, "cmdline": " ".join(argv)[:300]})
    return sorted(found, key=lambda item: item["pid"])


def cleanup_marked_servo(bin_name):
    killed = []
    for item in scan_marked_processes():
        base = Path(item["exe"]).name if item["exe"] else ""
        cmd = item["cmdline"]
        if base not in (bin_name, "gst-plugin-scanner") and bin_name not in cmd:
            continue
        try:
            os.kill(item["pid"], signal.SIGTERM)
            killed.append({"pid": item["pid"], "signal": "SIGTERM"})
        except ProcessLookupError:
            pass
    if killed:
        time.sleep(0.5)
        for item in scan_marked_processes():
            base = Path(item["exe"]).name if item["exe"] else ""
            if base not in (bin_name, "gst-plugin-scanner") and bin_name not in item["cmdline"]:
                continue
            try:
                os.kill(item["pid"], signal.SIGKILL)
                killed.append({"pid": item["pid"], "signal": "SIGKILL"})
            except ProcessLookupError:
                pass
    return killed


class Run:
    def __init__(self, label, bin_path, env, display, args):
        self.label = label
        self.bin_path = Path(bin_path)
        self.env = env
        self.display = display
        self.command = [str(bin_path), *args]
        self.shell = None
        self.collector = None
        self.xdo = None
        self.window_id = None
        self.started = None

    def start(self):
        self.started = time.monotonic()
        self.shell = subprocess.Popen(
            self.command, env=self.env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            text=True, encoding="utf-8", errors="replace", bufsize=1, start_new_session=True,
        )
        self.collector = LineCollector(self.shell.stdout)

    def wait_window(self, timeout=12.0):
        found = wait_for_line(self.collector, lambda line: "S2_EVENT window_ready" in line, timeout, 0)
        if not found:
            return None
        self.window_id = find_window(self.env, self.display, timeout=5.0)
        self.xdo = Xdo(self.env, self.display, self.window_id)
        try:
            self.xdo.focus()
        except Exception:  # noqa: BLE001
            pass
        return found

    def lines(self):
        return self.collector.snapshot() if self.collector else []

    def snapshot(self, label, timeout=6.0):
        if self.xdo is None or self.shell.poll() is not None:
            return {"__error__": "sin ventana o proceso terminado"}
        start = self.collector.index()
        try:
            self.xdo.focus()
            self.xdo.key("F9")
        except Exception as exc:  # noqa: BLE001
            return {"__error__": f"xdotool F9: {exc}"}
        found = wait_for_line(
            self.collector,
            lambda line: line.startswith("S2_EVAL tab=") and " snapshot " in line,
            timeout, start,
        )
        if not found:
            return {"__error__": f"timeout esperando S2_EVAL snapshot ({label})"}
        payload = found[1].split(" snapshot ", 1)[1]
        try:
            return json.loads(payload)
        except json.JSONDecodeError:
            return {"__error__": f"snapshot no JSON: {payload[:200]}"}

    def stop(self):
        if self.shell.poll() is not None:
            return self.shell.returncode, "process_exit"
        if self.xdo is not None:
            try:
                self.xdo.focus()
                self.xdo.key("ctrl+q")
            except Exception:  # noqa: BLE001
                pass
        try:
            self.shell.wait(timeout=5.0)
            return self.shell.returncode, "ctrl_q"
        except subprocess.TimeoutExpired:
            terminate_group(self.shell, grace=3.0)
            return self.shell.poll(), "terminated_group"


def parse_post_load_lines(lines, started):
    results = []
    for ts, line in lines:
        if line.startswith("S2_EVAL ") and " post_load " in line:
            payload = line.split(" post_load ", 1)[1]
            try:
                parsed = json.loads(payload)
            except json.JSONDecodeError:
                parsed = {"__raw__": payload[:1000]}
            results.append({"t": round(ts - started, 3), "value": parsed})
    return results


def parse_load_events(lines, started):
    events = []
    pattern = re.compile(r"^S2_EVENT load tab=(\d+) status=(\w+)$")
    for ts, line in lines:
        match = pattern.match(line)
        if match:
            events.append({"t": round(ts - started, 3), "tab": int(match.group(1)), "status": match.group(2)})
    return events


def parse_title_state_lines(lines, started, prefix):
    out = []
    pattern = re.compile(r"^S2_EVENT title tab=\d+ " + re.escape(prefix) + r" (.*)$")
    for ts, line in lines:
        match = pattern.match(line)
        if not match:
            continue
        try:
            value = json.loads(match.group(1))
        except json.JSONDecodeError:
            continue
        out.append({"t": round(ts - started, 3), "value": value})
    return out


def parse_prefixed_title(snap, prefix):
    if not isinstance(snap, dict) or "__error__" in snap:
        return None
    title = snap.get("title") or ""
    if not title.startswith(prefix + " "):
        return None
    try:
        return json.loads(title[len(prefix) + 1 :])
    except json.JSONDecodeError:
        return None


def summarize_snapshot(snap):
    if not isinstance(snap, dict):
        return {"__error__": "snapshot no es objeto"}
    if "__error__" in snap:
        return snap
    return {
        "title": (snap.get("title") or "")[:240],
        "url": snap.get("url"),
        "bodyText_len": len(snap.get("bodyText") or ""),
        "bodyText_sample": (snap.get("bodyText") or "")[:360],
        "probe_coords": snap.get("probes") or {},
        "scrollY": snap.get("scrollY"),
    }


def summarize_console(lines):
    by_level = Counter()
    errors = []
    messages = 0
    for _ts, line in lines:
        if not line.startswith("S2_CONSOLE "):
            continue
        messages += 1
        match = re.match(r"^S2_CONSOLE tab=([^ ]+) level=(\w+) (.*)$", line)
        if match:
            level = match.group(2)
            by_level[level] += 1
            if level in ("Error", "Warn") and len(errors) < 30:
                errors.append({"level": level, "message": match.group(3)[:300]})
        else:
            by_level["?"] += 1
    return {"count": messages, "by_level": dict(by_level), "error_warn_samples": errors}


def summarize_process_output(lines):
    shell_errors, panics, crashes, shields = [], [], [], 0
    gst_lines = []
    for _ts, line in lines:
        if line.startswith("S2_ERROR") or line.startswith("S2_WARN"):
            if len(shell_errors) < 30:
                shell_errors.append(line[:300])
        if "panicked at" in line or (line.startswith("thread '") and "panicked" in line):
            if len(panics) < 10:
                panics.append(line[:400])
        if line.startswith("S2_EVENT crash ") or "Segmentation fault" in line or "SIGSEGV" in line:
            if len(crashes) < 10:
                crashes.append(line[:400])
        if line.startswith("S2_EVENT shields_block "):
            shields += 1
        if re.search(r"GStreamer|gstreamer|GstPulse|pulsesink|autoaudiosink|fake-audio|gst_|ERROR:|WARNING:|Failed to connect|Failed to load|Plugin", line):
            if len(gst_lines) < 60:
                gst_lines.append(line[:400])
    return {
        "shell_errors": shell_errors,
        "panics": panics,
        "crashes": crashes,
        "shields_blocked_count": shields,
        "gst_audio_video_lines": gst_lines,
    }


def capture_screenshot(display, window_id, env, path):
    try:
        from PIL import ImageGrab, ImageStat
    except ImportError as exc:
        return {"error": f"PIL no disponible: {exc}"}
    try:
        img = ImageGrab.grab(xdisplay=display)
    except Exception as exc:  # noqa: BLE001
        return {"error": f"ImageGrab falló: {exc}"}
    geom = None
    if window_id:
        geom = get_window_geometry(window_id, env, display)
        if geom:
            left = max(0, geom["x"])
            top = max(0, geom["y"])
            right = min(img.width, geom["x"] + geom["width"])
            bottom = min(img.height, geom["y"] + geom["height"])
            if right > left and bottom > top:
                img = img.crop((left, top, right, bottom))
    path.parent.mkdir(parents=True, exist_ok=True)
    img.save(path, "PNG", optimize=True)
    stat = ImageStat.Stat(img)
    gray = img.convert("L")
    lo, hi = gray.getextrema()
    return {
        "path": str(path),
        "width": img.width,
        "height": img.height,
        "bytes": path.stat().st_size,
        "window_geometry": geom,
        "mean_rgb": [round(v, 2) for v in stat.mean],
        "stddev_rgb": [round(v, 2) for v in stat.stddev],
        "gray_range": [lo, hi],
        "uniform_color": (hi - lo) < 4,
    }


def summarize_metrics(metrics):
    if not isinstance(metrics, dict):
        return {"error": "sin métricas"}
    keep = {
        key: metrics.get(key)
        for key in (
            "root_pid", "interval_seconds", "process_count", "thread_count",
            "pss_mib", "rss_mib", "private_mib", "shared_clean_mib",
            "shared_dirty_mib", "cpu_delta_ticks", "cpu_pct_one_core",
        )
    }
    keep["processes"] = [
        {
            "pid": p.get("pid"), "ppid": p.get("ppid"), "comm": p.get("comm"),
            "threads": p.get("threads"), "pss_mib": p.get("pss_mib"),
            "rss_mib": p.get("rss_mib"), "private_mib": p.get("private_mib"),
            "cmdline": str(p.get("cmdline", ""))[:220],
        }
        for p in metrics.get("processes", [])
    ]
    return keep


def run_measure(pid, interval, out_path):
    out_path.parent.mkdir(parents=True, exist_ok=True)
    try:
        result = subprocess.run(
            [sys.executable, str(MEASURE), "--pid", str(pid), "--interval", str(interval),
             "--json-out", str(out_path)],
            capture_output=True, text=True, timeout=interval + 12, env=_malloc_env(),
        )
    except subprocess.TimeoutExpired:
        return {"error": f"timeout measure.py ({interval}s)"}
    if out_path.exists():
        try:
            return summarize_metrics(json.loads(out_path.read_text(encoding="utf-8")))
        except (OSError, json.JSONDecodeError) as exc:
            return {"error": f"metrics JSON inválido: {exc}"}
    return {"error": "measure.py no escribió JSON", "stderr": result.stderr[:300], "rc": result.returncode}


def summarize_server_state(state):
    counts = Counter(req["path"] for req in state["requests"])
    ranges = [req for req in state["requests"] if req.get("range")]
    return {
        "request_count": len(state["requests"]),
        "path_counts": dict(counts),
        "range_requests": len(ranges),
        "sample_requests": state["requests"][:12],
    }


def build_scenarios(port):
    base = f"http://127.0.0.1:{port}"
    local_common = {"category": "medios-local", "kind": "local", "timebox": 12, "exit_after": 32, "settle": 0.8}
    return [
        dict(local_common, name="jupiter-control", category="control", kind="control",
             url="jupiter://newtab", timebox=8, exit_after=22, settle=0.5,
             note="Control de arranque/reposo de jupiter://newtab."),
        dict(local_common, name="gpu", kind="gpu", url=f"{base}/gpu", timebox=10, exit_after=24, settle=1.8,
             note="WebGL/WebGL2/WebGPU/navigator.gpu en página local."),
        dict(local_common, name="local-vp9-opus", url=f"{base}/media?src=/fixtures/vp9-opus.webm&label=VP9%2BOpus%20WebM",
             settle=0.7, exit_after=30,
             note="WebM VP9+Opus, <video controls autoplay muted>, botón Reproducir con clic real."),
        dict(local_common, name="local-vp8-vorbis", url=f"{base}/media?src=/fixtures/vp8-vorbis.webm&label=VP8%2BVorbis%20WebM",
             settle=0.7, exit_after=30,
             note="WebM VP8+Vorbis, <video controls autoplay muted>."),
        dict(local_common, name="local-h264-aac", url=f"{base}/media?src=/fixtures/h264-aac.mp4&label=H.264%2BAAC%20MP4",
             settle=0.7, exit_after=30,
             note="MP4 H.264 Constrained Baseline+AAC, <video controls autoplay muted>."),
        dict(local_common, name="local-vp8-click", url=f"{base}/media?src=/fixtures/vp8-vorbis.webm&label=VP8%2BVorbis%20click&autoplay=0",
             settle=0.7, exit_after=30,
             note="WebM VP8+Vorbis sin autoplay: el botón se pulsa con clic real."),
        dict(local_common, name="local-vp9-unmuted", url=f"{base}/media?src=/fixtures/vp9-opus.webm&label=VP9%2BOpus%20unmuted&autoplay=0&muted=0",
             settle=0.7, exit_after=30,
             note="WebM VP9+Opus con muted=false y clic real (sink de audio en Xvfb sin Pulse/ALSA)."),
        dict(local_common, name="youtube", category="medios-remoto", kind="youtube",
             url=YOUTUBE_URL, timebox=30, exit_after=100, settle=5.0,
             note="YouTube Big Buck Bunny (YE7VzlLtp-4): sonda realidad <video>, clic real y CPU 10 s."),
    ]


def local_interaction(run, spec, result, collector, display, shots_dir, tempdir, prefix):
    """Espera, mide estado, pulsa botón real (si no hay autoplay) y verifica reproducción."""
    name = spec["name"]
    is_click = "autoplay=0" in spec.get("url", "")
    run.snapshot("pre_settle", timeout=5.0)  # ensure page ready; value ignored
    time.sleep(spec.get("settle", 0.7))
    snap0 = run.snapshot("before_click", timeout=6.0)
    st0 = parse_prefixed_title(snap0, "S4STATE")
    result["snapshots"]["before_click"] = {"summary": summarize_snapshot(snap0), "state": st0}
    shot_name = f"{prefix}{name}-before.png" if is_click else f"{prefix}{name}.png"
    shot0 = capture_screenshot(display, run.window_id, run.env, shots_dir / shot_name)
    if "path" in shot0:
        try:
            shot0["path"] = str(Path(shot0["path"]).relative_to(ROOT))
        except ValueError:
            pass
    result.setdefault("screenshots", {})["initial"] = shot0

    # En autoplay esperamos a que currentTime avance antes del clic/medida;
    # en modo clic el vídeo está pausado y no debe avanzar todavía.
    snap_pre, st_pre = snap0, st0
    if not is_click:
        base_ct = (st0 or {}).get("currentTime", 0) if isinstance(st0, dict) else 0
        for attempt in range(5):
            time.sleep(0.6)
            snap_pre = run.snapshot(f"pre_click_{attempt}", timeout=6.0)
            st_pre = parse_prefixed_title(snap_pre, "S4STATE")
            if isinstance(st_pre, dict) and isinstance(st_pre.get("currentTime"), (int, float)) and st_pre["currentTime"] > base_ct + 0.2:
                break
    else:
        time.sleep(0.3)
    result["snapshots"]["pre_click_advance"] = {"summary": summarize_snapshot(snap_pre), "state": st_pre}

    click_info = {"applicable": is_click}
    if is_click:
        probes = snap0.get("probes") if isinstance(snap0, dict) else {}
        click_info["probe"] = probes.get("play") if isinstance(probes, dict) else None
        if click_info["probe"]:
            x, y = click_info["probe"]["x"], click_info["probe"]["y"]
            click_info.update({"x": x, "y": y, "t": round(time.monotonic() - run.started, 3)})
            try:
                run.xdo.click_at(x, y)
                click_info["ok"] = True
            except Exception as exc:  # noqa: BLE001
                click_info["ok"] = False
                click_info["error"] = str(exc)
        else:
            click_info["ok"] = False
            click_info["error"] = "sin probe play"
        time.sleep(0.9)
        snap1 = run.snapshot("after_click", timeout=6.0)
        st1 = parse_prefixed_title(snap1, "S4STATE")
        result["snapshots"]["after_click"] = {"summary": summarize_snapshot(snap1), "state": st1}
    else:
        snap1, st1 = snap_pre, st_pre
    result["click"] = click_info

    # Medición de recursos durante reproducción (mientras avanza).
    metrics = run_measure(run.shell.pid, 2.0, tempdir / "metrics.json")
    result["metrics"] = metrics

    time.sleep(0.2)
    snap2 = run.snapshot("final", timeout=6.0)
    st2 = parse_prefixed_title(snap2, "S4STATE")
    result["snapshots"]["final"] = {"summary": summarize_snapshot(snap2), "state": st2}
    final_state = st2 or st1 or st_pre or st0
    result["final_state"] = final_state

    timeline = parse_title_state_lines(run.lines(), run.started, "S4STATE")
    result["state_timeline"] = timeline[-120:]

    shot2_name = f"{prefix}{name}-after-click.png" if is_click else f"{prefix}{name}-final.png"
    shot2 = capture_screenshot(display, run.window_id, run.env, shots_dir / shot2_name)
    if "path" in shot2:
        try:
            shot2["path"] = str(Path(shot2["path"]).relative_to(ROOT))
        except ValueError:
            pass
    result.setdefault("screenshots", {})["after_click" if is_click else "final"] = shot2

    def getval(st, key):
        return st.get(key) if isinstance(st, dict) else None

    def ct(st):
        v = getval(st, "currentTime")
        return float(v) if isinstance(v, (int, float)) else None

    def rs(st):
        v = getval(st, "readyState")
        return int(v) if isinstance(v, (int, float)) else None

    checks = {
        "video_readyState_ge2": (rs(final_state) is not None and rs(final_state) >= 2),
        "video_readyState_ge3": (rs(final_state) is not None and rs(final_state) >= 3),
        "dimensions_positive": bool(final_state and final_state.get("videoWidth", 0) > 0 and final_state.get("videoHeight", 0) > 0),
        "duration_positive": bool(final_state and isinstance(final_state.get("duration"), (int, float)) and final_state.get("duration", 0) > 0),
        "no_media_error": bool(final_state and final_state.get("error") in (None, {})),
        "paused_false_final": bool(final_state and final_state.get("paused") is False),
        "play_errors_empty": bool(final_state and not final_state.get("playErrors")),
    }
    if is_click:
        checks.update({
            "click_ok": bool(click_info.get("ok")),
            "click_registered_by_page": bool(final_state and final_state.get("clicks", 0) >= 1),
            "paused_before_click": bool(st0 and st0.get("paused") is True),
            "click_time_advancing": bool(
                ct(st2) is not None and ct(st1) is not None and ct(st2) > ct(st1) + 0.2
            ),
        })
    else:
        pre_ct = ct(st_pre)
        pre_ct0 = ct(st0)
        checks["autoplay_time_advancing"] = bool(
            pre_ct is not None and pre_ct0 is not None
            and pre_ct > pre_ct0 + 0.2 and getval(st_pre, "paused") is False
        )
        checks["final_time_advancing"] = bool(
            ct(st2) is not None and ct(st_pre) is not None and ct(st2) > ct(st_pre) + 0.2
        )
    result["checks"] = checks
    result["checks_all_ok"] = all(checks.values())

def run_scenario(spec, display, out_dir, shots_dir, fixture_state, prefix, bin_path):
    name = spec["name"]
    tempdir, env = new_temp_env(f"{prefix}{name}", display)
    if spec["kind"] in ("local",):
        reset_state(fixture_state)
    if spec["kind"] == "local":
        probe_js = build_local_probe_js()
    elif spec["kind"] == "gpu":
        probe_js = build_gpu_probe_js()
    elif spec["kind"] == "youtube":
        probe_js = build_youtube_probe_js()
    else:
        probe_js = CONTROL_PROBE
    args = [
        "--width", str(VIEW_W), "--height", str(VIEW_H),
        "--exit-after-seconds", str(spec.get("exit_after", 30)),
        "--no-sleep", "--post-load-js", probe_js, spec["url"],
    ]
    display_args = [a if a != probe_js else "<PROBE_JS>" for a in args]
    run = Run(name, bin_path, env, display, args)
    result = {
        "scenario": name,
        "category": spec["category"],
        "kind": spec["kind"],
        "url": spec["url"],
        "note": spec.get("note", ""),
        "binary": str(bin_path),
        "binary_size": Path(bin_path).stat().st_size if Path(bin_path).exists() else None,
        "command_preview": [str(bin_path), *display_args],
        "started_at": datetime.fromtimestamp(time.time(), timezone.utc).isoformat(),
        "snapshots": {},
        "xdotool_calls": [],
    }
    try:
        run.start()
        window_found = run.wait_window(timeout=12.0)
        result["window_ready"] = bool(window_found)
        if window_found:
            result["window_ready_s"] = round(window_found[0] - run.started, 3)
        load_re = re.compile(r"^S2_EVENT load tab=(\d+) status=(Complete|Stopped)$")
        timebox_deadline = run.started + spec["timebox"]
        load_found = None
        while time.monotonic() < timebox_deadline:
            for ts, line in run.lines():
                match = load_re.match(line)
                if match:
                    load_found = (ts, line, int(match.group(1)))
                    break
            if load_found or run.shell.poll() is not None:
                break
            time.sleep(0.05)
        result["initial_load_found"] = bool(load_found)
        result["initial_load_time_s"] = round(load_found[0] - run.started, 3) if load_found else None
        result["timeout"] = load_found is None

        kind = spec["kind"]
        if kind == "local":
            if load_found:
                local_interaction(run, spec, result, run.collector, display, shots_dir, tempdir, prefix)
            else:
                result["error"] = "no se alcanzó Complete/Stopped antes del timebox"
        elif kind in ("gpu", "control"):
            if load_found:
                time.sleep(spec.get("settle", 1.0))
                snap = run.snapshot("final", timeout=6.0)
                result["snapshots"]["final"] = {"summary": summarize_snapshot(snap), "state": snap}
                # título completo si existe prefijo
                title_state = parse_prefixed_title(snap, "S4GPU")
                result["gpu_state"] = title_state
                # post_load completo
                post = parse_post_load_lines(run.lines(), run.started)
                result["post_load"] = post[-1]["value"] if post else None
                if kind == "gpu":
                    result["gpu"] = title_state or (result["post_load"] or {}).get("gpu")
                result["metrics"] = run_measure(run.shell.pid, 3.0, tempdir / "metrics.json")
                shot = capture_screenshot(display, run.window_id, run.env, shots_dir / f"{prefix}{name}.png")
                if "path" in shot:
                    try:
                        shot["path"] = str(Path(shot["path"]).relative_to(ROOT))
                    except ValueError:
                        pass
                result["screenshot"] = shot
            else:
                result["error"] = "no se alcanzó Complete/Stopped antes del timebox"
        elif kind == "youtube":
            if load_found:
                post = parse_post_load_lines(run.lines(), run.started)
                result["post_load"] = post[-1]["value"] if post else None
                time.sleep(spec.get("settle", 5.0))
                snap0 = run.snapshot("youtube_before_click", timeout=6.0)
                state0 = parse_prefixed_title(snap0, "S4YT")
                result["snapshots"]["before_click"] = {"summary": summarize_snapshot(snap0), "state": state0}
                # captura antes de clic
                shot0 = capture_screenshot(display, run.window_id, run.env, shots_dir / f"{prefix}{name}-before-click.png")
                if "path" in shot0:
                    try:
                        shot0["path"] = str(Path(shot0["path"]).relative_to(ROOT))
                    except ValueError:
                        pass
                result.setdefault("screenshots", {})["before_click"] = shot0
                result["metrics_load"] = run_measure(run.shell.pid, 3.0, tempdir / "metrics-load.json")

                def _rect_center(rect):
                    if not rect or rect.get("w", 0) <= 4 or rect.get("h", 0) <= 4:
                        return None
                    x = rect["x"] + rect["w"] // 2
                    y = rect["y"] + rect["h"] // 2
                    if not (4 <= x <= VIEW_W - 4 and 4 <= y <= VIEW_H - 4):
                        return None
                    return x, y

                def click_video(tag, ordinal=0):
                    snap = run.snapshot(f"youtube_{tag}", timeout=6.0)
                    state = parse_prefixed_title(snap, "S4YT")
                    if state is None:
                        state = snap0 and parse_prefixed_title(snap0, "S4YT")
                    candidates = []
                    if isinstance(state, dict):
                        for key in ("playButton", "playerRect"):
                            pt = _rect_center(state.get(key))
                            if pt:
                                candidates.append((key, pt[0], pt[1]))
                        v = state.get("video")
                        if isinstance(v, dict):
                            pt = _rect_center(v.get("rect"))
                            if pt:
                                candidates.append(("video", pt[0], pt[1]))
                    candidates.append(("fallback", VIEW_W // 2, 360))
                    key, x, y = candidates[min(ordinal, len(candidates) - 1)]
                    info = {"tag": tag, "source": key, "x": x, "y": y,
                            "t": round(time.monotonic() - run.started, 3), "ok": False}
                    try:
                        run.xdo.click_at(x, y)
                        info["ok"] = True
                    except Exception as exc:  # noqa: BLE001
                        info["error"] = str(exc)
                    return info, snap, state

                click1, snap_c1, state_c1 = click_video("click1", 0)
                time.sleep(1.8)
                snap1 = run.snapshot("youtube_after_click1", timeout=6.0)
                state1 = parse_prefixed_title(snap1, "S4YT")
                result["snapshots"]["after_click1"] = {"summary": summarize_snapshot(snap1), "state": state1}
                playing = bool(
                    state1 and isinstance(state1.get("video"), dict)
                    and state1["video"].get("readyState", 0) >= 2
                    and state1["video"].get("currentTime", 0) > 0.1
                    and not state1["video"].get("paused", True)
                )
                clicks = [click1]
                if not playing:
                    click2, snap_c2, state_c2 = click_video("click2", 1)
                    clicks.append(click2)
                    time.sleep(1.8)
                    snap2 = run.snapshot("youtube_after_click2", timeout=6.0)
                    state2 = parse_prefixed_title(snap2, "S4YT")
                    result["snapshots"]["after_click2"] = {"summary": summarize_snapshot(snap2), "state": state2}
                    state1 = state2 or state1
                    playing = bool(
                        state1 and isinstance(state1.get("video"), dict)
                        and state1["video"].get("readyState", 0) >= 2
                        and state1["video"].get("currentTime", 0) > 0.1
                        and not state1["video"].get("paused", True)
                    )
                result["clicks"] = clicks
                # Medición CPU 10 s si arrancó; si no, 3 s para documentar coste en reposo.
                interval = 10.0 if playing else 3.0
                result["metrics_playback_interval_s"] = interval
                result["metrics_playback"] = run_measure(run.shell.pid, interval, tempdir / "metrics-playback.json")
                result["metrics"] = result["metrics_playback"]
                snap3 = run.snapshot("youtube_final", timeout=6.0)
                state3 = parse_prefixed_title(snap3, "S4YT")
                result["snapshots"]["final"] = {"summary": summarize_snapshot(snap3), "state": state3}
                final_state = state3 or state1
                result["final_state"] = final_state
                result["playing"] = bool(
                    final_state and isinstance(final_state.get("video"), dict)
                    and final_state["video"].get("readyState", 0) >= 2
                    and final_state["video"].get("currentTime", 0) > 0.1
                    and not final_state["video"].get("paused", True)
                )
                result["state_timeline"] = parse_title_state_lines(run.lines(), run.started, "S4YT")[-160:]
                shot1 = capture_screenshot(display, run.window_id, run.env, shots_dir / f"{prefix}{name}.png")
                if "path" in shot1:
                    try:
                        shot1["path"] = str(Path(shot1["path"]).relative_to(ROOT))
                    except ValueError:
                        pass
                result["screenshot"] = shot1
            else:
                result["error"] = "no se alcanzó Complete/Stopped antes del timebox"

        # Capturar eventos de carga y líneas de consola antes de cerrar.
        result["load_events"] = parse_load_events(run.lines(), run.started)
        result["post_load_all"] = parse_post_load_lines(run.lines(), run.started)
        if not result.get("post_load"):
            result["post_load"] = result["post_load_all"][-1]["value"] if result["post_load_all"] else None

        rc, exit_via = run.stop()
        result["exit_code"] = rc
        result["exit_via"] = exit_via
        time.sleep(0.8)
        if run.shell.poll() is None:
            terminate_group(run.shell, grace=2.0)
        lines = run.lines()
        result["console"] = summarize_console(lines)
        result["process_output"] = summarize_process_output(lines)
        result["log_lines"] = len(lines)
        if spec["kind"] == "local" and spec.get("url", "").find("/media") >= 0:
            # El page title final también se puede leer del snapshot title si falló el timeline
            pass
        if spec["kind"] == "local":
            result["server"] = summarize_server_state(fixture_state)
        result["xdotool_calls"] = run.xdo.calls if run.xdo else []
        # guardar log completo (ignorado por git)
        log_path = out_dir / f"{prefix}{name}.log"
        log_path.write_text(run.collector.text() + "\n", encoding="utf-8")
        try:
            result["log_file"] = str(log_path.relative_to(ROOT))
        except ValueError:
            result["log_file"] = str(log_path)
        result["completed_at"] = datetime.now(timezone.utc).isoformat()
        return result
    finally:
        if run.shell is not None and run.shell.poll() is None:
            terminate_group(run.shell, grace=2.0)
        # No borrar tempdir: conserva config/session/cache para inspección.


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", default=os.environ.get("S4_BIN", str(DEFAULT_BIN)))
    parser.add_argument("--only", help="lista separada por comas de escenarios")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--out-dir", default=str(OUT_DEFAULT))
    parser.add_argument("--shots-dir", default=str(SHOTS_DEFAULT))
    parser.add_argument("--prefix", default="")
    parser.add_argument("--summary-file", default="_summary.json")
    args = parser.parse_args()

    bin_path = Path(args.bin).resolve()
    out_dir = Path(args.out_dir).resolve()
    shots_dir = Path(args.shots_dir).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    shots_dir.mkdir(parents=True, exist_ok=True)

    # Servidor local con puerto efímero antes de construir escenarios.
    server, port, fixture_state = create_server()
    scenarios = build_scenarios(port)
    names = [s["name"] for s in scenarios]
    if args.list:
        for s in scenarios:
            print(f"{s['name']:20s} {s['category']:14s} {s['url']}")
        server.shutdown()
        return 0
    selected = scenarios
    if args.only:
        wanted = [x.strip() for x in args.only.split(",") if x.strip()]
        unknown = [x for x in wanted if x not in names]
        if unknown:
            print(f"escenarios desconocidos: {unknown}; válidos: {names}", file=sys.stderr)
            server.shutdown()
            return 2
        selected = [s for s in scenarios if s["name"] in wanted]
    if not bin_path.exists():
        print(f"binario no encontrado: {bin_path}", file=sys.stderr)
        server.shutdown()
        return 2

    display = pick_display(84)
    xvfb = start_xvfb(display)
    results = {}
    cleanup = {}
    try:
        print(f"S4 display={display} bin={bin_path} scenarios={[s['name'] for s in selected]}", flush=True)
        for spec in selected:
            print(f"==> {spec['name']} ({spec['url']})", flush=True)
            try:
                res = run_scenario(spec, display, out_dir, shots_dir, fixture_state, args.prefix, bin_path)
            except Exception as exc:  # noqa: BLE001
                res = {"scenario": spec["name"], "error": f"excepción en runner: {exc}"}
            results[spec["name"]] = res
            out_path = out_dir / f"{args.prefix}{spec['name']}.json"
            out_path.write_text(json.dumps(res, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
            print(
                f"    ok={res.get('checks_all_ok', res.get('playing'))} "
                f"load={res.get('initial_load_time_s')} "
                f"exit={res.get('exit_code')} via={res.get('exit_via')} "
                f"metrics={(res.get('metrics') or res.get('metrics_playback') or {}).get('pss_mib')} MiB",
                flush=True,
            )
    finally:
        terminate_group(xvfb)
        cleanup["xvfb_stopped"] = xvfb.poll() is not None
        cleanup["killed_leftovers"] = cleanup_marked_servo(bin_path.name)
        remaining = scan_marked_processes()
        cleanup["remaining_servo_marked"] = remaining
        server.shutdown()

    summary = {
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "display": display,
        "binary": str(bin_path),
        "binary_size": bin_path.stat().st_size,
        "test_marker": "JUPITER_S4_TEST=1",
        "home_base": str(HOME_BASE),
        "selected": [s["name"] for s in selected],
        "scenarios": results,
        "cleanup": cleanup,
    }
    summary_path = out_dir / args.summary_file
    summary_path.write_text(json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"resumen: {summary_path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
