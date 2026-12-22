#!/usr/bin/env python3
"""Smoke S4b + S2d (primer slice) en Xvfb aislado.

Escenarios:
- control: arranque/reposo jupiter://newtab y métricas (comparativa S4a/S4b).
- gpu: WebGL1/WebGL2 reales (renderer, clear + triángulo + readPixels) y
  navigator.gpu/requestAdapter/getContext('webgpu') si existen.
- local-vp9-opus / local-h264-aac: playback local GStreamer de S4a sigue OK.
- local-vp9-unmuted-audio: playback sin autoplay con clic real y pila de audio
  AISLADA (PipeWire + pipewire-pulse + sink nulo propio) para comprobar que
  GStreamer conecta un sink-input real sin tocar el audio del escritorio.
- remote-progressive: <video> H.264 progresivo remoto (MDN flower.mp4) para
  delimitar que el fallo de YouTube es MSE/API y no de códecs/red.
- youtube: watch?v=YE7VzlLtp-4, APIs MSE/MediaCapabilities, estado literal del
  <video>, clics reales y play().
- history-s2d: pila propia A->B->C, atrás/adelante, dormir/despertar
  (--sleep-after-secs 2), salida Ctrl+Q y --restore-session con historial.
- history-redirect: redirección 302 sin duplicar entradas en la pila propia.

Aislamiento estricto: Xvfb propio en display libre desde :83, HOME/XDG
temporales bajo /tmp/opencode/s4b-home, marcador JUPITER_S4B_TEST=1 en todos
los procesos propios, ALSA forzada a un PCM null aislado y, para audio real,
PipeWire/pipewire-pulse propios en XDG_RUNTIME_DIR temporal. NO usa
DISPLAY=:0.0, no toca el audio del escritorio ni mata procesos ajenos.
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
from urllib.parse import urlencode

ROOT = Path(__file__).resolve().parent.parent
REPO = ROOT.parent
SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))
from fixture_server import create_server, reset_state  # noqa: E402

DEFAULT_BIN = REPO / "s2" / "target" / "release" / "servo-s2-shell"
MEASURE = REPO / "s2" / "scripts" / "measure.py"
OUT_DEFAULT = ROOT / "results"
SHOTS_DEFAULT = ROOT / "screenshots"
HOME_BASE = Path("/tmp/opencode/s4b-home")
AUDIO_DIR = SCRIPT_DIR / "audio"
PIPEWIRE_NULL = AUDIO_DIR / "pipewire-null.conf"
TEST_MARKER = b"JUPITER_S4B_TEST=1"
WINDOW_TITLE = "Jupiter Servo S2"
VIEW_W = 1024
VIEW_H = 768
YOUTUBE_URL = "https://www.youtube.com/watch?v=YE7VzlLtp-4"
REMOTE_VIDEO_URL = "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4"

CONTROL_PROBE = (
    "(function(){try{"
    "var c=document.createElement('canvas');var gl=null;try{gl=c.getContext('webgl');}catch(e){}"
    "return JSON.stringify({kind:'control',readyState:document.readyState,href:String(location.href),"
    "title:document.title,bodyTextLen:document.body?(document.body.innerText||'').length:0,"
    "videos:document.querySelectorAll('video').length,webgl:!!gl,navigatorGpu:typeof navigator.gpu});"
    "}catch(e){return JSON.stringify({kind:'control',error:String(e)});}})()"
)


def build_media_probe_js():
    return (
        "(function(){try{"
        "var s=(window.__s4State?window.__s4State():null);"
        "if(window.__s4Publish)window.__s4Publish();"
        "return JSON.stringify({kind:'s4bmedia',state:s,videoCount:document.querySelectorAll('video').length,"
        "readyStateDoc:document.readyState,href:String(location.href),title:String(document.title).slice(0,120)});"
        "}catch(e){return JSON.stringify({kind:'s4bmedia',error:String(e)});}})()"
    )


def build_gpu_probe_js():
    return (
        "(function(){try{"
        "if(window.__s4bGpuState)window.__s4bGpuState();"
        "else if(window.__s4bGpuPublish)window.__s4bGpuPublish();"
        "return JSON.stringify({kind:'s4bgpu',gpu:(window.__s4bGpu||null),readyStateDoc:document.readyState,"
        "href:String(location.href),title:String(document.title).slice(0,120),"
        "bodyTextLen:document.body?(document.body.innerText||'').length:0});"
        "}catch(e){return JSON.stringify({kind:'s4bgpu',error:String(e)});}})()"
    )


def build_youtube_probe_js():
    return r"""(function(){
function r3(x){return Math.round(x*1000)/1000;}
window.__s4bYtEvents=window.__s4bYtEvents||[];
window.__s4bYtClicks=window.__s4bYtClicks||[];
window.__s4bYtPlayAttempts=window.__s4bYtPlayAttempts||[];
function describeClick(ev){
  try{
    var t=ev.target;
    return {t:Math.round(performance.now()),tag:t&&t.tagName?String(t.tagName):'',
      id:t&&t.id?String(t.id):'',cls:t&&t.className?String(t.className).slice(0,80):''};
  }catch(_){return {t:Math.round(performance.now())};}
}
if(!window.__s4bYtClickHook){
  window.__s4bYtClickHook=true;
  try{document.addEventListener('click',function(ev){window.__s4bYtClicks.push(describeClick(ev));
    if(window.__s4bYtPublish)window.__s4bYtPublish();},true);}catch(_){}
}
function ytState(){
  try{
    var v=document.querySelector('video');
    if(!window.__s4bYtDocTitle){var t0=String(document.title||'');if(t0&&t0.indexOf('S4BYT ')!==0)window.__s4bYtDocTitle=t0;}
    var dt=String(document.title||''); if(dt.indexOf('S4BYT ')===0)dt=String(window.__s4bYtDocTitle||'');
    var ranges=[]; var e=v?v.error:null;
    var mediaApis={
      MediaSourceType:typeof MediaSource,
      ManagedMediaSourceType:typeof ManagedMediaSource,
      mediaCapabilitiesType:typeof navigator.mediaCapabilities,
      canPlayType:{}, mediaSourceSupported:{}
    };
    var probeVideo=document.createElement('video');
    function cpt(t){try{return probeVideo.canPlayType(t);}catch(err){return 'ERR:'+err;}}
    var codecs={webm_vp9_opus:'video/webm; codecs="vp9, opus"',
      webm_vp8_vorbis:'video/webm; codecs="vp8, vorbis"',
      mp4_avc1_base_aac:'video/mp4; codecs="avc1.42E01E, mp4a.40.2"',
      mp4_avc1_high_aac:'video/mp4; codecs="avc1.640028, mp4a.40.2"',
      mp4_av1_aac:'video/mp4; codecs="av01.0.08M.08, mp4a.40.2"'};
    Object.keys(codecs).forEach(function(k){mediaApis.canPlayType[k]=cpt(codecs[k]);});
    if(typeof MediaSource!=='undefined'&&MediaSource.isTypeSupported){
      Object.keys(codecs).forEach(function(k){try{mediaApis.mediaSourceSupported[k]=!!MediaSource.isTypeSupported(codecs[k]);}catch(err){mediaApis.mediaSourceSupported[k]='ERR:'+err;}});
    }
    var base={kind:'s4byoutube',t_ms:Math.round(performance.now()),href:String(location.href),
      docTitle:dt.slice(0,160),
      bodyText:document.body?(document.body.innerText||'').replace(/\s+/g,' ').trim().slice(0,300):'',
      videoCount:document.querySelectorAll('video').length,
      iframeCount:document.querySelectorAll('iframe').length,
      playButton:null,playerRect:null,mediaApis:mediaApis,
      clicks:(window.__s4bYtClicks||[]).slice(-20),
      playAttempts:(window.__s4bYtPlayAttempts||[]).slice(-10),
      events:(window.__s4bYtEvents||[]).slice(-30),video:null};
    function rectOf(el){var r=el.getBoundingClientRect();return {x:Math.round(r.x),y:Math.round(r.y),w:Math.round(r.width),h:Math.round(r.height)};}
    try{var pr=document.querySelector('#movie_player, .html5-video-player, ytd-player, #player');
      if(pr)base.playerRect=rectOf(pr);}catch(_){}
    try{var pb=document.querySelector('.ytp-large-play-button, button.ytp-play-button');
      if(pb)base.playButton=rectOf(pb);}catch(_){}
    if(!v)return base;
    try{var b=v.buffered;for(var i=0;i<b.length;i++)ranges.push([r3(b.start(i)),r3(b.end(i))]);}catch(_){}
    base.video={
      readyState:v.readyState,networkState:v.networkState,
      error:e?{code:e.code,message:String(e.message||'')}:null,
      srcAttr:String(v.getAttribute('src')||'').slice(0,240),
      currentSrc:String(v.currentSrc||'').slice(0,300),
      paused:!!v.paused,ended:!!v.ended,muted:!!v.muted,autoplay:!!v.autoplay,controls:!!v.controls,
      currentTime:r3(v.currentTime||0),
      duration:(typeof v.duration==='number'&&isFinite(v.duration))?r3(v.duration):null,
      videoWidth:v.videoWidth||0,videoHeight:v.videoHeight||0,
      buffered:ranges,seeking:!!v.seeking,volume:v.volume,playbackRate:v.playbackRate,
      rect:rectOf(v),quality:null
    };
    try{if(v.getVideoPlaybackQuality){var pq=v.getVideoPlaybackQuality();
      base.video.quality={total:pq.totalVideoFrames,dropped:pq.droppedVideoFrames};}}catch(_){}
    return base;
  }catch(e){return {kind:'s4byoutube',error:String(e)};}
}
window.__s4bYtState=ytState;
window.__s4bYtPublish=function(){try{var s=ytState();document.title='S4BYT '+JSON.stringify(s);return s;}catch(e){return {error:String(e)};}};
window.__s4bYtTryPlay=function(tag){
  var rec={tag:tag||'manual',t:Math.round(performance.now()),result:'pending',error:null,
    before:null,after:null};
  try{
    var v=document.querySelector('video');
    if(!v){rec.result='no_video';window.__s4bYtPlayAttempts.push(rec);return rec;}
    rec.before={readyState:v.readyState,currentSrc:String(v.currentSrc||''),
      paused:!!v.paused,error:v.error?v.error.code:null};
    window.__s4bYtPlayAttempts.push(rec);
    var finish=function(kind,err){
      rec.result=kind; if(err)rec.error=String(err);
      try{rec.after={readyState:v.readyState,currentSrc:String(v.currentSrc||''),
        paused:!!v.paused,currentTime:r3(v.currentTime||0),
        error:v.error?v.error.code:null};}catch(_){}
      window.__s4bYtPublish();
    };
    var p=v.play();
    if(p&&typeof p.then==='function'){
      p.then(function(){finish('resolved');},function(err){finish('rejected',err);});
    }else{finish('returned');}
  }catch(err){rec.result='throw';rec.error=String(err);}
  return rec;
};
function attach(){
  var v=document.querySelector('video');
  if(v&&!v.__s4bAttached){v.__s4bAttached=true;
    ['loadstart','loadedmetadata','loadeddata','canplay','canplaythrough','play','playing','pause',
     'waiting','stalled','seeking','seeked','ended','error','durationchange','volumechange','suspend'].forEach(function(n){
      try{v.addEventListener(n,function(){window.__s4bYtEvents.push({t:Math.round(performance.now()),ev:n,
        rs:v.readyState,ct:r3(v.currentTime||0),paused:!!v.paused,err:v.error?v.error.code:null});
        if(window.__s4bYtEvents.length>60)window.__s4bYtEvents.shift();window.__s4bYtPublish();});}catch(_){}
    });
  }
  return v;
}
attach();window.__s4bYtPublish();
setInterval(function(){attach();window.__s4bYtPublish();},1200);
setTimeout(function(){window.__s4bYtTryPlay('timer_2500');},2500);
setTimeout(function(){window.__s4bYtTryPlay('timer_7000');},7000);
var s=ytState();s.events=(window.__s4bYtEvents||[]).slice(-30);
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


def pick_display(start=83):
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
    env = {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY")}
    env["JUPITER_S4B_TEST"] = "1"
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


def new_temp_env(prefix, display):
    HOME_BASE.mkdir(parents=True, exist_ok=True)
    tempdir = Path(tempfile.mkdtemp(prefix=f"{prefix}-", dir=str(HOME_BASE)))
    home = tempdir / "home"
    for sub in (
        home, tempdir / "runtime", tempdir / "config", tempdir / "cache", tempdir / "data",
        tempdir / "audio",
    ):
        sub.mkdir(parents=True, exist_ok=True)
    os.chmod(tempdir / "runtime", 0o700)
    env = os.environ.copy()
    for key in (
        "WAYLAND_DISPLAY", "DISPLAY", "PULSE_SERVER", "PULSE_RUNTIME_PATH",
        "PIPEWIRE_REMOTE", "PIPEWIRE_PROPS", "GST_AUDIO_SINK", "GST_DEBUG",
        "VK_ICD_FILENAMES", "VK_DRIVER_FILES", "ALSA_CONFIG_PATH",
    ):
        env.pop(key, None)
    env.update(
        {
            "HOME": str(home),
            "XDG_CONFIG_HOME": str(tempdir / "config"),
            "XDG_CACHE_HOME": str(tempdir / "cache"),
            "XDG_DATA_HOME": str(tempdir / "data"),
            "XDG_RUNTIME_DIR": str(tempdir / "runtime"),
            "PIPEWIRE_RUNTIME_DIR": str(tempdir / "runtime"),
            "DBUS_SESSION_BUS_ADDRESS": "unix:path=/tmp/opencode/s4b-no-session-bus",
            "DBUS_SYSTEM_BUS_ADDRESS": "unix:path=/tmp/opencode/s4b-no-system-bus",
            "LIBGL_ALWAYS_SOFTWARE": "1",
            "RUST_BACKTRACE": "1",
            "JUPITER_S4B_TEST": "1",
            "DISPLAY": display,
        }
    )
    return tempdir, env


def _malloc_env():
    return {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY")}


def start_audio_stack(env, tempdir):
    """Arranca dbus-daemon + PipeWire + pipewire-pulse + WirePlumber aislados
    en XDG_RUNTIME_DIR temporal con un sink nulo propio `s4b-null-sink`."""
    info = {"ok": False, "runtime": env["XDG_RUNTIME_DIR"], "processes": {}, "errors": []}
    audio_logs = Path(tempdir) / "audio"
    audio_logs.mkdir(parents=True, exist_ok=True)
    runtime = Path(env["XDG_RUNTIME_DIR"])
    procs = {}
    dbus_sock = audio_logs / "dbus-session"
    logs = {
        "dbus-daemon": audio_logs / "dbus-daemon.log",
        "pipewire": audio_logs / "pipewire.log",
        "pipewire-pulse": audio_logs / "pipewire-pulse.log",
        "wireplumber": audio_logs / "wireplumber.log",
    }

    def spawn(name, argv):
        fh = logs[name].open("w")
        procs[name] = subprocess.Popen(
            argv, env=env, stdout=fh, stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        return procs[name]

    def wait_path(path, timeout=6.0, proc=None):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if Path(path).exists():
                return True
            if proc is not None and proc.poll() is not None:
                return False
            time.sleep(0.05)
        return False

    try:
        if dbus_sock.exists():
            dbus_sock.unlink()
        spawn(
            "dbus-daemon",
            ["dbus-daemon", "--session", "--nofork", "--nopidfile",
             f"--address=unix:path={dbus_sock}"],
        )
        sync_env = dict(env)
        if not wait_path(dbus_sock, 4.0, procs["dbus-daemon"]):
            info["errors"].append("dbus-daemon aislado no creó socket")
        env["DBUS_SESSION_BUS_ADDRESS"] = f"unix:path={dbus_sock}"
        sync_env["DBUS_SESSION_BUS_ADDRESS"] = f"unix:path={dbus_sock}"
        spawn("pipewire", ["pipewire", "-c", str(PIPEWIRE_NULL)])
        wait_path(runtime / "pipewire-0", 6.0, procs["pipewire"])
        time.sleep(0.5)
        spawn(
            "pipewire-pulse",
            ["pipewire-pulse", "-c", "/usr/share/pipewire/pipewire-pulse.conf"],
        )
        wait_path(runtime / "pulse" / "native", 6.0, procs["pipewire-pulse"])
        time.sleep(0.4)
        spawn("wireplumber", ["wireplumber"])
        time.sleep(1.8)
        info["processes"] = {name: proc.pid for name, proc in procs.items()}
        deadline = time.monotonic() + 6.0
        sinks = ""
        while time.monotonic() < deadline:
            sinks = _pactl(env, ["list", "short", "sinks"])
            if "s4b-null-sink" in sinks:
                break
            time.sleep(0.2)
        info["pactl_info"] = _pactl(env, ["info"])[:1200]
        info["pactl_sinks"] = sinks
        info["pw_dump_nodes"] = _pw_nodes(env)
        info["ok"] = (
            "s4b-null-sink" in sinks
            and all(proc.poll() is None for proc in procs.values())
        )
        if not info["ok"]:
            info["errors"].append("sink nulo aislado no visible o proceso caído")
    except Exception as exc:  # noqa: BLE001
        info["errors"].append(f"{type(exc).__name__}: {exc}")
    info["_procs"] = procs
    info["_logs"] = {name: str(path) for name, path in logs.items()}
    return info


def stop_audio_stack(info):
    procs = info.pop("_procs", {})
    for name in ("wireplumber", "pipewire-pulse", "pipewire", "dbus-daemon"):
        terminate_group(procs.get(name), grace=2.0)
    info["stopped"] = all(
        proc.poll() is not None for proc in procs.values() if proc is not None
    )
    for name, path in info.get("_logs", {}).items():
        try:
            info[f"{name}_log_tail"] = Path(path).read_text(encoding="utf-8", errors="replace")[-1200:]
        except OSError:
            pass
    return info


def _pactl(env, args, timeout=5):
    try:
        res = subprocess.run(
            ["pactl", *args], env=env, capture_output=True, text=True, timeout=timeout
        )
        return (res.stdout or res.stderr).strip()
    except Exception as exc:  # noqa: BLE001
        return f"pactl error: {exc}"


def _pw_nodes(env, timeout=4):
    try:
        res = subprocess.run(
            ["pw-dump"], env=env, capture_output=True, text=True, timeout=timeout
        )
        names = re.findall(r'"node\.name":\s*"([^"]+)"', res.stdout)
        classes = re.findall(r'"media\.class":\s*"([^"]+)"', res.stdout)
        return {"node_names": names[:20], "media_classes": classes[:20]}
    except Exception as exc:  # noqa: BLE001
        return {"error": str(exc)}


def audio_probe(env):
    return {
        "t": round(time.monotonic(), 3),
        "pactl_info": _pactl(env, ["info"])[:900],
        "sinks": _pactl(env, ["list", "short", "sinks"]),
        "sink_inputs_short": _pactl(env, ["list", "short", "sink-inputs"]),
        "sink_inputs": _pactl(env, ["list", "sink-inputs"])[:3000],
    }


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


def cleanup_marked_all(known_names):
    killed = []
    for item in scan_marked_processes():
        base = Path(item["exe"]).name if item["exe"] else ""
        if base not in known_names and not any(n in item["cmdline"] for n in known_names):
            continue
        try:
            os.kill(item["pid"], signal.SIGTERM)
            killed.append({"pid": item["pid"], "signal": "SIGTERM", "exe": base})
        except ProcessLookupError:
            pass
    if killed:
        time.sleep(0.5)
        for item in scan_marked_processes():
            base = Path(item["exe"]).name if item["exe"] else ""
            if base not in known_names and not any(n in item["cmdline"] for n in known_names):
                continue
            try:
                os.kill(item["pid"], signal.SIGKILL)
                killed.append({"pid": item["pid"], "signal": "SIGKILL", "exe": base})
            except ProcessLookupError:
                pass
    return killed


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

    def key_repeat(self, key, repeat, delay=5):
        rc, _out, err = self.run(["key", "--repeat", str(repeat), "--delay", str(delay), key])
        if rc != 0:
            self.focus()
            rc, _out, err = self.run(["key", "--repeat", str(repeat), "--delay", str(delay), key])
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


class Run:
    def __init__(self, label, bin_path, env, display, args, out_dir):
        self.label = label
        self.bin_path = Path(bin_path)
        self.env = env
        self.display = display
        self.args = args
        self.out_dir = out_dir
        self.shell = None
        self.collector = None
        self.xdo = None
        self.window_id = None
        self.started = None
        self.command = [str(bin_path), *args]

    def start(self, window_timeout=15.0):
        self.started = time.monotonic()
        self.shell = subprocess.Popen(
            self.command, env=self.env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            text=True, encoding="utf-8", errors="replace", bufsize=1, start_new_session=True,
        )
        self.collector = LineCollector(self.shell.stdout)
        found = self.wait(
            lambda line: "S2_EVENT window_ready" in line, window_timeout,
            "S2_EVENT window_ready", 0,
        )
        self.window_id = find_window(self.env, self.display, timeout=5.0)
        self.xdo = Xdo(self.env, self.display, self.window_id)
        try:
            self.xdo.focus()
        except Exception:  # noqa: BLE001
            pass
        return found

    def wait(self, predicate, timeout, description, start=0):
        found = wait_for_line(self.collector, predicate, timeout, start)
        if not found:
            raise RuntimeError(f"timeout esperando {description} ({self.label})")
        return found

    def lines(self):
        return self.collector.snapshot() if self.collector else []

    def wait_load(self, tab_id, timeout=25.0, start=0):
        line = f"S2_EVENT load tab={tab_id} status=Complete"
        return self.wait(lambda l: l == line, timeout, f"load Complete tab={tab_id}", start)

    def snapshot(self, label, tab_id=None, timeout=8.0):
        start = self.collector.index()
        self.xdo.focus()
        self.xdo.key("F9")
        if tab_id is None:
            predicate = lambda line: line.startswith("S2_EVAL tab=") and " snapshot " in line
        else:
            predicate = lambda line: line.startswith(f"S2_EVAL tab={tab_id} snapshot ")
        found = self.wait(predicate, timeout, f"S2_EVAL snapshot {label}", start)
        payload = found[1].split(" snapshot ", 1)[1]
        return json.loads(payload)

    def state(self, label, timeout=6.0):
        start = self.collector.index()
        self.xdo.focus()
        self.xdo.key("F10")
        found = self.wait(lambda line: line.startswith("S2_STATE "), timeout, "S2_STATE", start)
        return json.loads(found[1].split(" ", 1)[1])

    def navigate_address(self, text):
        start = self.collector.index()
        self.xdo.focus()
        self.xdo.key("ctrl+l")
        self.wait(lambda line: line == "S2_EVENT addr_ready", 10.0, "addr_ready", start)
        self.xdo.key("ctrl+a")
        self.xdo.key_repeat("BackSpace", max(120, len(text) + 24), 3)
        self.xdo.type_text(text, delay=20)
        submit_start = self.collector.index()
        self.xdo.key("Return")
        found = self.wait(
            lambda line: line.startswith("S2_EVENT addr_submit ") and text in line,
            10.0, f"addr_submit {text}", submit_start,
        )
        match = re.search(r"addr_submit tab=(\d+)", found[1])
        if not match:
            raise RuntimeError(f"addr_submit sin tab: {found[1]}")
        return int(match.group(1)), found[2]

    def exit_ctrl_q(self, timeout=12.0):
        start = self.collector.index()
        try:
            self.xdo.focus()
            self.xdo.key("ctrl+q")
        except Exception:  # noqa: BLE001
            pass
        try:
            self.wait(lambda line: line == "S2_EVENT shortcut key=ctrl+q", 4.0, "ctrl+q", start)
        except RuntimeError:
            pass
        try:
            self.shell.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            terminate_group(self.shell)
            return None
        return self.shell.returncode

    def stop(self):
        if self.shell.poll() is not None:
            return self.shell.returncode, "process_exit"
        rc = self.exit_ctrl_q(timeout=8.0)
        if rc is not None:
            return rc, "ctrl_q"
        terminate_group(self.shell, grace=2.0)
        return self.shell.poll(), "terminated_group"

    def cleanup(self):
        terminate_group(self.shell, grace=2.0)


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
    shell_errors, panics, crashes, gst_lines, gst_debug = [], [], [], [], []
    shields = 0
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
        if re.search(r"GStreamer|gstreamer|GstPulse|pulsesink|autoaudiosink|fake-audio|gst_|ERROR:|WARNING:|Failed to connect|Failed to load|Plugin|ALSOFT", line):
            if len(gst_lines) < 60:
                gst_lines.append(line[:400])
        if "autodetect" in line and re.search(r"Testing|worked|pulsesink|alsasink|pipewiresink", line):
            if len(gst_debug) < 30:
                gst_debug.append(line[:400])
    return {
        "shell_errors": shell_errors,
        "panics": panics,
        "crashes": crashes,
        "shields_blocked_count": shields,
        "gst_audio_video_lines": gst_lines,
        "gst_autodetect_debug": gst_debug,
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


def relpath(path):
    try:
        return str(Path(path).relative_to(ROOT))
    except ValueError:
        return str(path)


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
        "sample_requests": state["requests"][:14],
    }


def new_result(name, spec, bin_path, args):
    return {
        "scenario": name,
        "category": spec.get("category", ""),
        "kind": spec.get("kind", ""),
        "url": spec.get("url", ""),
        "note": spec.get("note", ""),
        "binary": str(bin_path),
        "binary_size": Path(bin_path).stat().st_size if Path(bin_path).exists() else None,
        "command_preview": [str(a) for a in args],
        "started_at": datetime.fromtimestamp(time.time(), timezone.utc).isoformat(),
        "snapshots": {},
        "checks": {},
    }


def finish_result(result, run, out_dir, prefix, fixture_state=None, kind=None):
    lines = run.lines()
    result["load_events"] = parse_load_events(lines, run.started)
    result["console"] = summarize_console(lines)
    result["process_output"] = summarize_process_output(lines)
    result["log_lines"] = len(lines)
    if fixture_state is not None:
        result["server"] = summarize_server_state(fixture_state)
    result["xdotool_calls"] = run.xdo.calls if run.xdo else []
    log_path = out_dir / f"{prefix}{result['scenario']}.log"
    log_path.write_text(run.collector.text() + "\n", encoding="utf-8")
    result["log_file"] = relpath(log_path)
    result["completed_at"] = datetime.now(timezone.utc).isoformat()


def run_gpu_scenario(spec, display, out_dir, shots_dir, fixture_state, prefix, bin_path):
    name = spec["name"]
    tempdir, env = new_temp_env(f"{prefix}{name}", display)
    probe_js = build_gpu_probe_js()
    args = [
        "--width", str(VIEW_W), "--height", str(VIEW_H),
        "--exit-after-seconds", str(spec.get("exit_after", 24)),
        "--no-sleep", "--post-load-js", probe_js, spec["url"],
    ]
    display_args = [a if a != probe_js else "<PROBE_JS>" for a in args]
    run = Run(name, bin_path, env, display, args, out_dir)
    result = new_result(name, spec, bin_path, run.command[:1] + display_args)
    checks = {}
    try:
        run.start()
        result["window_ready_s"] = round(time.monotonic() - run.started, 3)
        load = run.wait_load(1, timeout=spec.get("timebox", 15.0))
        result["initial_load_time_s"] = round(load[0] - run.started, 3)
        # Esperar a que WebGPU async termine (si navigator.gpu existe).
        gpu = None
        deadline = time.monotonic() + spec.get("settle", 5.0)
        while time.monotonic() < deadline:
            snap = run.snapshot("gpu", timeout=6.0)
            gpu = parse_prefixed_title(snap, "S4BGPU")
            if isinstance(gpu, dict) and gpu.get("webgpuAsyncDone"):
                break
            time.sleep(0.4)
        result["gpu"] = gpu
        post = parse_post_load_lines(run.lines(), run.started)
        result["post_load"] = post[-1]["value"] if post else None
        result["metrics"] = run_measure(run.shell.pid, 3.0, tempdir / "metrics.json")
        shot = capture_screenshot(display, run.window_id, env, shots_dir / f"{prefix}{name}.png")
        if "path" in shot:
            shot["path"] = relpath(shot["path"])
        result["screenshot"] = shot
        result["snapshots"]["final"] = {"title": snap.get("title"), "summary_body_len": len(snap.get("bodyText") or "")}
        gpu = gpu or {}
        webgl = gpu.get("webgl") or {}
        webgl2 = gpu.get("webgl2") or {}
        webgpu = gpu.get("webgpu") or {}

        def pixel_close(pix, expected, tol=6):
            return isinstance(pix, list) and len(pix) == 4 and all(
                abs(int(pix[i]) - expected[i]) <= tol for i in range(4)
            )

        def redish(pix):
            return isinstance(pix, list) and len(pix) == 4 and pix[0] >= 200 and pix[1] <= 80 and pix[2] <= 80

        def bluish(pix):
            return isinstance(pix, list) and len(pix) == 4 and pix[2] >= 180 and pix[0] <= 80

        checks["webgl_available"] = bool(webgl.get("available")) and gpu.get("webglContextType") == "webgl"
        checks["webgl_renderer_string"] = bool(webgl.get("renderer")) and bool(webgl.get("unmaskedRenderer") is not None)
        checks["webgl_clear_pixel"] = pixel_close(webgl.get("clearPixel"), [26, 128, 230, 255])
        draw1 = webgl.get("draw") or {}
        checks["webgl_triangle_draw_center_red"] = bool(draw1.get("ok")) and redish(draw1.get("centerPixel"))
        checks["webgl_triangle_corner_blue"] = bool(draw1.get("ok")) and bluish(draw1.get("cornerPixel"))
        checks["webgl2_available"] = bool(webgl2.get("available")) and gpu.get("webgl2ContextType") == "webgl2"
        checks["webgl2_clear_pixel"] = pixel_close(webgl2.get("clearPixel"), [26, 128, 230, 255])
        draw2 = webgl2.get("draw") or {}
        checks["webgl2_triangle_draw_center_red"] = bool(draw2.get("ok")) and redish(draw2.get("centerPixel"))
        checks["webgl2_triangle_corner_blue"] = bool(draw2.get("ok")) and bluish(draw2.get("cornerPixel"))
        checks["webgpu_navigator_gpu_exists"] = webgpu.get("navigatorGpuType") == "object"
        checks["webgpu_canvas_context"] = webgpu.get("canvasContext") == "webgpu"
        checks["webgpu_adapter_available"] = bool(webgpu.get("available")) or bool(webgpu.get("adapter"))
        checks["webgpu_device_ok"] = bool(isinstance(webgpu.get("device"), dict) and webgpu["device"].get("ok"))
        result["checks"] = checks
        result["checks_core_all_ok"] = all(
            checks[k] for k in checks if not k.startswith("webgpu_")
        )
        result["checks_all_ok"] = all(checks.values())
        rc, via = run.stop()
        result["exit_code"] = rc
        result["exit_via"] = via
        time.sleep(0.5)
        finish_result(result, run, out_dir, prefix)
    finally:
        run.cleanup()
    return result


def run_control_scenario(spec, display, out_dir, shots_dir, fixture_state, prefix, bin_path):
    name = spec["name"]
    tempdir, env = new_temp_env(f"{prefix}{name}", display)
    args = [
        "--width", str(VIEW_W), "--height", str(VIEW_H),
        "--exit-after-seconds", str(spec.get("exit_after", 22)),
        "--no-sleep", "--post-load-js", CONTROL_PROBE, spec["url"],
    ]
    run = Run(name, bin_path, env, display, args, out_dir)
    result = new_result(name, spec, bin_path, [str(bin_path)] + [a if a != CONTROL_PROBE else "<PROBE_JS>" for a in args])
    try:
        run.start()
        result["window_ready_s"] = round(time.monotonic() - run.started, 3)
        load = run.wait_load(1, timeout=10.0)
        result["initial_load_time_s"] = round(load[0] - run.started, 3)
        time.sleep(spec.get("settle", 0.5))
        snap = run.snapshot("final", timeout=6.0)
        result["snapshots"]["final"] = {
            "title": snap.get("title"), "url": snap.get("url"),
            "bodyText_len": len(snap.get("bodyText") or ""),
            "bodyText_sample": (snap.get("bodyText") or "")[:240],
        }
        result["metrics"] = run_measure(run.shell.pid, 3.0, tempdir / "metrics.json")
        shot = capture_screenshot(display, run.window_id, env, shots_dir / f"{prefix}{name}.png")
        if "path" in shot:
            shot["path"] = relpath(shot["path"])
        result["screenshot"] = shot
        post = parse_post_load_lines(run.lines(), run.started)
        result["post_load"] = post[-1]["value"] if post else None
        checks = {
            "window_ready": True,
            "page_loaded": bool(load),
            "title_newtab": "Nueva pestaña" in (snap.get("title") or "")
            or "Jupiter" in (snap.get("bodyText") or ""),
        }
        result["checks"] = checks
        result["checks_all_ok"] = all(checks.values())
        rc, via = run.stop()
        result["exit_code"] = rc
        result["exit_via"] = via
        time.sleep(0.5)
        finish_result(result, run, out_dir, prefix)
    finally:
        run.cleanup()
    return result


def run_media_scenario(spec, display, out_dir, shots_dir, fixture_state, prefix, bin_path):
    name = spec["name"]
    reset_state(fixture_state) if spec.get("kind") != "remote" else None
    tempdir, env = new_temp_env(f"{prefix}{name}", display)
    audio_info = None
    if spec.get("audio_isolation"):
        audio_info = start_audio_stack(env, tempdir)
        env["GST_DEBUG"] = "autodetect:4"
    probe_js = build_media_probe_js()
    args = [
        "--width", str(VIEW_W), "--height", str(VIEW_H),
        "--exit-after-seconds", str(spec.get("exit_after", 32)),
        "--no-sleep", "--post-load-js", probe_js, spec["url"],
    ]
    run = Run(name, bin_path, env, display, args, out_dir)
    result = new_result(name, spec, bin_path, [str(bin_path)] + [a if a != probe_js else "<PROBE_JS>" for a in args])
    if audio_info is not None:
        result["audio_stack"] = {k: v for k, v in audio_info.items() if not k.startswith("_")}
    try:
        run.start()
        result["window_ready_s"] = round(time.monotonic() - run.started, 3)
        load = run.wait_load(1, timeout=spec.get("timebox", 18.0))
        result["initial_load_time_s"] = round(load[0] - run.started, 3)
        is_click = "autoplay=0" in spec["url"]
        time.sleep(spec.get("settle", 0.8))
        snap0 = run.snapshot("before", timeout=6.0)
        st0 = parse_prefixed_title(snap0, "S4STATE")
        result["snapshots"]["before"] = {"title": snap0.get("title"), "state": st0}
        shot0_name = f"{prefix}{name}-before.png" if is_click else f"{prefix}{name}.png"
        shot0 = capture_screenshot(display, run.window_id, env, shots_dir / shot0_name)
        if "path" in shot0:
            shot0["path"] = relpath(shot0["path"])
        result.setdefault("screenshots", {})["initial"] = shot0

        snap_pre, st_pre = snap0, st0
        if not is_click:
            base_ct = (st0 or {}).get("currentTime", 0) if isinstance(st0, dict) else 0
            for attempt in range(6):
                time.sleep(0.6)
                snap_pre = run.snapshot(f"pre_{attempt}", timeout=6.0)
                st_pre = parse_prefixed_title(snap_pre, "S4STATE")
                if isinstance(st_pre, dict) and isinstance(st_pre.get("currentTime"), (int, float)) and st_pre["currentTime"] > base_ct + 0.2:
                    break
        else:
            time.sleep(0.3)
        result["snapshots"]["pre_click"] = {"title": snap_pre.get("title"), "state": st_pre}

        click_info = {"applicable": is_click}
        if is_click:
            probes = snap0.get("probes") if isinstance(snap0, dict) else {}
            probe = probes.get("play") if isinstance(probes, dict) else None
            click_info["probe"] = probe
            if probe:
                x, y = probe["x"], probe["y"]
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
            result["snapshots"]["after_click"] = {"title": snap1.get("title"), "state": st1}
        else:
            snap1, st1 = snap_pre, st_pre
        result["click"] = click_info
        if audio_info is not None:
            result["audio_probe_playing"] = audio_probe(env)
        result["metrics"] = run_measure(run.shell.pid, 2.0, tempdir / "metrics.json")
        time.sleep(0.2)
        snap2 = run.snapshot("final", timeout=6.0)
        st2 = parse_prefixed_title(snap2, "S4STATE")
        result["snapshots"]["final"] = {"title": snap2.get("title"), "state": st2}
        final_state = st2 or st1 or st_pre or st0
        result["final_state"] = final_state
        result["state_timeline"] = parse_title_state_lines(run.lines(), run.started, "S4STATE")[-120:]
        shot2_name = f"{prefix}{name}-after-click.png" if is_click else f"{prefix}{name}-final.png"
        shot2 = capture_screenshot(display, run.window_id, env, shots_dir / shot2_name)
        if "path" in shot2:
            shot2["path"] = relpath(shot2["path"])
        result.setdefault("screenshots", {})["final"] = shot2

        def getval(st, key):
            return st.get(key) if isinstance(st, dict) else None

        def ct(st):
            v = getval(st, "currentTime")
            return float(v) if isinstance(v, (int, float)) else None

        def rs(st):
            v = getval(st, "readyState")
            return int(v) if isinstance(v, (int, float)) else None

        checks = {
            "video_readyState_ge2": rs(final_state) is not None and rs(final_state) >= 2,
            "video_readyState_ge3": rs(final_state) is not None and rs(final_state) >= 3,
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
            if audio_info is not None:
                probe = result.get("audio_probe_playing") or {}
                inputs = (probe.get("sink_inputs_short") or "") + "\n" + (probe.get("sink_inputs") or "")
                checks["audio_sink_input_present"] = "s4b-null-sink" in inputs or bool((probe.get("sink_inputs_short") or "").strip())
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
        rc, via = run.stop()
        result["exit_code"] = rc
        result["exit_via"] = via
        time.sleep(0.5)
        finish_result(
            result, run, out_dir, prefix,
            fixture_state if spec.get("kind") != "remote" else None,
        )
    finally:
        run.cleanup()
        if audio_info is not None:
            stopped = stop_audio_stack(audio_info)
            result["audio_stack_stopped"] = {k: v for k, v in stopped.items() if not k.startswith("_")}
    return result


def run_youtube_scenario(spec, display, out_dir, shots_dir, fixture_state, prefix, bin_path):
    name = spec["name"]
    tempdir, env = new_temp_env(f"{prefix}{name}", display)
    probe_js = build_youtube_probe_js()
    args = [
        "--width", str(VIEW_W), "--height", str(VIEW_H),
        "--exit-after-seconds", str(spec.get("exit_after", 100)),
        "--no-sleep", "--post-load-js", probe_js, spec["url"],
    ]
    run = Run(name, bin_path, env, display, args, out_dir)
    result = new_result(name, spec, bin_path, [str(bin_path)] + [a if a != probe_js else "<PROBE_JS>" for a in args])
    try:
        run.start()
        result["window_ready_s"] = round(time.monotonic() - run.started, 3)
        load = run.wait_load(1, timeout=spec.get("timebox", 30.0))
        result["initial_load_time_s"] = round(load[0] - run.started, 3)
        post = parse_post_load_lines(run.lines(), run.started)
        result["post_load"] = post[-1]["value"] if post else None
        time.sleep(spec.get("settle", 5.0))
        snap0 = run.snapshot("before_click", timeout=6.0)
        state0 = parse_prefixed_title(snap0, "S4BYT")
        result["snapshots"]["before_click"] = {"title": snap0.get("title"), "state": state0}
        shot0 = capture_screenshot(display, run.window_id, env, shots_dir / f"{prefix}{name}-before-click.png")
        if "path" in shot0:
            shot0["path"] = relpath(shot0["path"])
        result.setdefault("screenshots", {})["before_click"] = shot0
        result["metrics_load"] = run_measure(run.shell.pid, 3.0, tempdir / "metrics-load.json")

        def rect_center(rect):
            if not rect or rect.get("w", 0) <= 4 or rect.get("h", 0) <= 4:
                return None
            x = rect["x"] + rect["w"] // 2
            y = rect["y"] + rect["h"] // 2
            if not (4 <= x <= VIEW_W - 4 and 4 <= y <= VIEW_H - 4):
                return None
            return x, y

        def click_target(tag, ordinal=0):
            snap = run.snapshot(f"yt_{tag}", timeout=6.0)
            state = parse_prefixed_title(snap, "S4BYT") or state0
            candidates = []
            if isinstance(state, dict):
                for key in ("playButton", "playerRect"):
                    pt = rect_center(state.get(key))
                    if pt:
                        candidates.append((key, pt[0], pt[1]))
                v = state.get("video")
                if isinstance(v, dict):
                    pt = rect_center(v.get("rect"))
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
            return info

        click1 = click_target("click1", 0)
        time.sleep(1.8)
        snap1 = run.snapshot("after_click1", timeout=6.0)
        state1 = parse_prefixed_title(snap1, "S4BYT")
        result["snapshots"]["after_click1"] = {"title": snap1.get("title"), "state": state1}
        click2 = click_target("click2", 1)
        time.sleep(1.8)
        snap2 = run.snapshot("after_click2", timeout=6.0)
        state2 = parse_prefixed_title(snap2, "S4BYT")
        result["snapshots"]["after_click2"] = {"title": snap2.get("title"), "state": state2}
        final_state = state2 or state1 or state0
        result["clicks"] = [click1, click2]

        def is_playing(st):
            v = st.get("video") if isinstance(st, dict) else None
            return bool(v and v.get("readyState", 0) >= 2 and v.get("currentTime", 0) > 0.1 and not v.get("paused", True))

        playing = is_playing(final_state)
        interval = 10.0 if playing else 3.0
        result["metrics_playback_interval_s"] = interval
        result["metrics_playback"] = run_measure(run.shell.pid, interval, tempdir / "metrics-playback.json")
        result["metrics"] = result["metrics_playback"]
        snap3 = run.snapshot("final", timeout=6.0)
        state3 = parse_prefixed_title(snap3, "S4BYT")
        result["snapshots"]["final"] = {"title": snap3.get("title"), "state": state3}
        final_state = state3 or final_state
        result["final_state"] = final_state
        result["playing"] = is_playing(final_state)
        result["state_timeline"] = parse_title_state_lines(run.lines(), run.started, "S4BYT")[-160:]
        shot1 = capture_screenshot(display, run.window_id, env, shots_dir / f"{prefix}{name}.png")
        if "path" in shot1:
            shot1["path"] = relpath(shot1["path"])
        result["screenshot"] = shot1
        apis = (final_state or {}).get("mediaApis") or {}
        v = (final_state or {}).get("video") or {}
        checks = {
            "loaded_title": bool(final_state and (final_state.get("docTitle") or "")),
            "video_elem_present": bool(final_state and final_state.get("videoCount", 0) >= 1),
            "real_clicks_ok": bool(click1.get("ok") and click2.get("ok")),
            "mediaSource_undefined": apis.get("MediaSourceType") == "undefined",
            "ManagedMediaSource_undefined": apis.get("ManagedMediaSourceType") == "undefined",
            "mediaCapabilities_undefined": apis.get("mediaCapabilitiesType") == "undefined",
            "state_recorded_literally": bool(v),
        }
        result["checks"] = checks
        result["checks_all_ok"] = all(checks.values())
        result["mse_and_no_src"] = bool(
            checks["mediaSource_undefined"] and not v.get("srcAttr") and v.get("readyState", 0) == 0
        )
        rc, via = run.stop()
        result["exit_code"] = rc
        result["exit_via"] = via
        time.sleep(0.5)
        finish_result(result, run, out_dir, prefix)
    finally:
        run.cleanup()
    return result


def own_history_lines(run):
    return [line for line in (l for _, l in run.lines()) if line.startswith("S2_EVENT own_history ")]


def tab_state(state, tab_id):
    for tab in state.get("tabs", []):
        if tab.get("id") == tab_id:
            return tab
    return {}


def run_history_scenario(spec, display, out_dir, shots_dir, fixture_state, prefix, bin_path):
    name = spec["name"]
    base = spec["base"]
    tempdir, env = new_temp_env(f"{prefix}{name}", display)
    run1 = Run("hist-run1", bin_path, env, display, [], out_dir)
    run2 = None
    result = new_result(name, spec, bin_path, [])
    checks = {}
    try:
        args1 = [
            "--width", str(VIEW_W), "--height", str(VIEW_H),
            "--sleep-after-secs", "2", "--exit-after-seconds", "150",
            f"{base}/hist/a",
        ]
        run1 = Run("hist-run1", bin_path, env, display, args1, out_dir)
        run1.command = [str(bin_path), *args1]
        run1.start()
        result["window_ready_s"] = round(time.monotonic() - run1.started, 3)
        run1.wait_load(1, timeout=15.0)
        snap_a = run1.snapshot("initial_a", tab_id=1)
        result["snapshots"]["initial_a"] = {
            "url": snap_a.get("url"), "title": snap_a.get("title"),
            "h1": snap_a.get("h1"), "page": snap_a.get("page"),
        }
        # Crear pestaña 2 (newtab) y volver a la 1.
        start = run1.collector.index()
        run1.xdo.focus()
        run1.xdo.key("ctrl+t")
        run1.wait(lambda l: l.startswith("S2_EVENT tab_new ") and "id=2" in l, 8.0, "tab_new id=2", start)
        run1.wait(lambda l: l.startswith("S2_EVENT tab_switch ") and "to=2" in l, 8.0, "tab_switch to=2", start)
        start = run1.collector.index()
        run1.xdo.key("ctrl+1")
        run1.wait(lambda l: l.startswith("S2_EVENT tab_switch ") and "to=1" in l, 8.0, "tab_switch to=1", start)
        # A -> B -> C con la barra de direcciones.
        start_b = run1.collector.index()
        run1.navigate_address(f"{base}/hist/b")
        run1.wait_load(1, timeout=15.0, start=start_b)
        time.sleep(0.3)
        snap_b = run1.snapshot("navigated_b", tab_id=1)
        result["snapshots"]["navigated_b"] = {
            "url": snap_b.get("url"), "title": snap_b.get("title"),
            "h1": snap_b.get("h1"), "page": snap_b.get("page"),
        }
        start_c = run1.collector.index()
        run1.navigate_address(f"{base}/hist/c")
        run1.wait_load(1, timeout=15.0, start=start_c)
        time.sleep(0.3)
        snap_c = run1.snapshot("navigated_c", tab_id=1)
        result["snapshots"]["navigated_c"] = {
            "url": snap_c.get("url"), "title": snap_c.get("title"),
            "h1": snap_c.get("h1"), "page": snap_c.get("page"),
        }
        st_abc = run1.state("after_abc")
        tab_abc = tab_state(st_abc, 1)
        checks["A_B_C_stack_len3_index2"] = bool(
            tab_abc.get("own_history_len") == 3
            and tab_abc.get("own_history_index") == 2
            and tab_abc.get("can_back") is True
            and tab_abc.get("can_forward") is False
            and tab_abc.get("url", "").endswith("/hist/c")
        )
        hist_lines = own_history_lines(run1)
        result["own_history_events_run1"] = hist_lines[-30:]

        def back_forward(key, expected_page, expected_index, label):
            start_idx = run1.collector.index()
            run1.xdo.focus()
            run1.xdo.key(key)
            nav = run1.wait(lambda l: l.startswith("S2_EVENT nav direction="), 6.0, f"nav {label}", start_idx)
            run1.wait_load(1, timeout=15.0, start=start_idx)
            time.sleep(0.25)
            snap = run1.snapshot(label, tab_id=1)
            st = run1.state(f"{label}_state")
            tab = tab_state(st, 1)
            return nav[1], snap, st, tab

        nav_back1, snap_back1, st_back1, tab_back1 = back_forward("alt+Left", "B", 1, "back_to_b")
        result["snapshots"]["before_sleep_back_b"] = {
            "nav": nav_back1, "url": snap_back1.get("url"), "h1": snap_back1.get("h1"),
            "page": snap_back1.get("page"), "tab": tab_back1,
        }
        checks["back_to_B_before_sleep"] = bool(
            snap_back1.get("page") == "s4b-history-b"
            and tab_back1.get("own_history_index") == 1
            and tab_back1.get("can_back") is True and tab_back1.get("can_forward") is True
        )
        nav_fwd1, snap_fwd1, st_fwd1, tab_fwd1 = back_forward("alt+Right", "C", 2, "forward_to_c")
        result["snapshots"]["before_sleep_forward_c"] = {
            "nav": nav_fwd1, "url": snap_fwd1.get("url"), "h1": snap_fwd1.get("h1"),
            "page": snap_fwd1.get("page"), "tab": tab_fwd1,
        }
        checks["forward_to_C_before_sleep"] = bool(
            snap_fwd1.get("page") == "s4b-history-c"
            and tab_fwd1.get("own_history_index") == 2
            and tab_fwd1.get("can_forward") is False
        )
        # Volver a B y dejar la pestaña 1 inactiva para que duerma.
        nav_back2, snap_back2, st_back2, tab_back2 = back_forward("alt+Left", "B", 1, "back_b_again")
        result["snapshots"]["pre_sleep_b"] = {
            "nav": nav_back2, "url": snap_back2.get("url"), "h1": snap_back2.get("h1"),
            "page": snap_back2.get("page"), "tab": tab_back2,
        }
        # Ctrl+2 -> pestaña 2 activa; esperar tab_sleep tab=1.
        start = run1.collector.index()
        run1.xdo.focus()
        run1.xdo.key("ctrl+2")
        run1.wait(lambda l: l.startswith("S2_EVENT tab_switch ") and "to=2" in l, 8.0, "tab_switch to=2 sleep", start)
        sleep_line = run1.wait(lambda l: l.startswith("S2_EVENT tab_sleep tab=1 "), 12.0, "tab_sleep tab=1", start)
        result["sleep_line"] = sleep_line[1]
        time.sleep(0.4)
        st_sleep = run1.state("sleeping")
        tab_sleep = tab_state(st_sleep, 1)
        result["tab_sleep_state"] = tab_sleep
        checks["tab1_sleeps_with_own_history"] = bool(
            tab_sleep.get("sleeping") is True
            and tab_sleep.get("own_history_len") == 3
            and tab_sleep.get("own_history_index") == 1
            and tab_sleep.get("can_back") is True
            and tab_sleep.get("can_forward") is True
            and "history_len=3" in sleep_line[1]
            and "history_index=1" in sleep_line[1]
        )
        # Ctrl+1 -> despertar.
        start = run1.collector.index()
        run1.xdo.focus()
        run1.xdo.key("ctrl+1")
        wake_line = run1.wait(lambda l: l.startswith("S2_EVENT tab_wake tab=1 "), 8.0, "tab_wake tab=1", start)
        result["wake_line"] = wake_line[1]
        run1.wait_load(1, timeout=20.0, start=start)
        try:
            run1.wait(lambda l: l.startswith("S2_EVENT tab_restore tab=1 "), 4.0, "tab_restore tab=1", start)
        except RuntimeError:
            pass
        time.sleep(0.4)
        snap_wake = run1.snapshot("after_wake", tab_id=1)
        st_wake = run1.state("after_wake")
        tab_wake = tab_state(st_wake, 1)
        result["after_wake"] = {
            "wake_line": wake_line[1], "snapshot": {
                "url": snap_wake.get("url"), "title": snap_wake.get("title"),
                "h1": snap_wake.get("h1"), "page": snap_wake.get("page"),
            },
            "tab": tab_wake,
            "native_history_after_wake": [l for l in (x for _, x in run1.lines()) if l.startswith("S2_EVENT history tab=1 ")][-3:],
        }
        checks["wake_restores_own_stack_and_content"] = bool(
            "history_restore=own_stack" in wake_line[1]
            and "saved_history_len=3" in wake_line[1]
            and "saved_history_index=1" in wake_line[1]
            and "own_history_len=3" in wake_line[1]
            and "own_history_index=1" in wake_line[1]
            and snap_wake.get("page") == "s4b-history-b"
            and tab_wake.get("own_history_len") == 3
            and tab_wake.get("own_history_index") == 1
            and tab_wake.get("can_back") is True and tab_wake.get("can_forward") is True
        )
        # Atrás/adelante tras despertar.
        nav_wb, snap_wb, _, tab_wb = back_forward("alt+Left", "A", 0, "wake_back_a")
        checks["back_to_A_after_wake"] = bool(
            snap_wb.get("page") == "s4b-history-a"
            and tab_wb.get("own_history_index") == 0
            and tab_wb.get("can_forward") is True
            and "source=own_stack" in nav_wb and "ok=true" in nav_wb
        )
        result["snapshots"]["wake_back_a"] = {"nav": nav_wb, "url": snap_wb.get("url"), "h1": snap_wb.get("h1"), "tab": tab_wb}
        nav_wf1, snap_wf1, _, tab_wf1 = back_forward("alt+Right", "B", 1, "wake_forward_b")
        checks["forward_to_B_after_wake"] = bool(
            snap_wf1.get("page") == "s4b-history-b"
            and tab_wf1.get("own_history_index") == 1
            and tab_wf1.get("can_back") is True and tab_wf1.get("can_forward") is True
        )
        nav_wf2, snap_wf2, _, tab_wf2 = back_forward("alt+Right", "C", 2, "wake_forward_c")
        checks["forward_to_C_after_wake"] = bool(
            snap_wf2.get("page") == "s4b-history-c"
            and tab_wf2.get("own_history_index") == 2
            and tab_wf2.get("can_forward") is False
        )
        result["snapshots"]["wake_forward_c"] = {"nav": nav_wf2, "url": snap_wf2.get("url"), "h1": snap_wf2.get("h1"), "tab": tab_wf2}
        # Dejar en B (índice 1) para probar la restauración de sesión con forward.
        back_forward("alt+Left", "B", 1, "leave_at_b")
        shot_hist = capture_screenshot(display, run1.window_id, env, shots_dir / f"{prefix}{name}-after-wake.png")
        if "path" in shot_hist:
            shot_hist["path"] = relpath(shot_hist["path"])
        result["screenshots"] = {"after_wake": shot_hist}
        # Salir Ctrl+Q -> session.txt + session-history.txt.
        exit_code1 = run1.exit_ctrl_q()
        result["exit_code_run1"] = exit_code1
        time.sleep(0.4)
        (out_dir / f"{prefix}{name}-run1.log").write_text(run1.collector.text() + "\n", encoding="utf-8")
        data_dir = Path(env["XDG_DATA_HOME"]) / "JupiterRust"
        session_path = data_dir / "session.txt"
        sidecar_path = data_dir / "session-history.txt"
        session_text = session_path.read_text(encoding="utf-8") if session_path.exists() else ""
        sidecar_text = sidecar_path.read_text(encoding="utf-8") if sidecar_path.exists() else ""
        result["session_text"] = session_text
        result["session_history_text"] = sidecar_text
        checks["exit1_clean_session_and_sidecar"] = bool(
            exit_code1 == 0
            and session_path.exists()
            and "/hist/b" in session_text
            and sidecar_path.exists()
            and sidecar_text.count("url=0\t") == 3
            and "active=1" in sidecar_text
            and sidecar_text.count("/hist/a") >= 1
            and sidecar_text.count("/hist/b") >= 1
            and sidecar_text.count("/hist/c") >= 1
        )
        result["session_saved_lines"] = [l for l in (x for _, x in run1.lines()) if l.startswith("S2_EVENT session_")]

        # Reinicio --restore-session --no-sleep en el mismo HOME/XDG.
        args2 = [
            "--width", str(VIEW_W), "--height", str(VIEW_H),
            "--restore-session", "--no-sleep", "--exit-after-seconds", "120",
        ]
        run2 = Run("hist-run2", bin_path, env, display, args2, out_dir)
        run2.start()
        restore_line = run2.wait(lambda l: l.startswith("S2_EVENT session_restore "), 10.0, "session_restore", 0)
        hist_restore_line = run2.wait(lambda l: l.startswith("S2_EVENT session_history_restore "), 10.0, "session_history_restore", 0)
        own_restore_line = run2.wait(lambda l: l.startswith("S2_EVENT own_history ") and "action=restore" in l, 10.0, "own_history restore", 0)
        run2.wait_load(1, timeout=20.0)
        time.sleep(0.4)
        snap_r = run2.snapshot("restored_b", tab_id=1)
        st_r = run2.state("restored_b")
        tab_r = tab_state(st_r, 1)
        result["restore_run2"] = {
            "session_restore": restore_line[1],
            "session_history_restore": hist_restore_line[1],
            "own_history_restore": own_restore_line[1],
            "snapshot": {"url": snap_r.get("url"), "title": snap_r.get("title"), "h1": snap_r.get("h1"), "page": snap_r.get("page")},
            "tab": tab_r,
        }
        checks["restore_session_restores_own_stack"] = bool(
            "tabs=1" in restore_line[1]
            and "tabs=1 entries=3" in hist_restore_line[1]
            and "current=1 len=3" in own_restore_line[1]
            and snap_r.get("page") == "s4b-history-b"
            and tab_r.get("own_history_len") == 3
            and tab_r.get("own_history_index") == 1
            and tab_r.get("can_back") is True and tab_r.get("can_forward") is True
        )

        def back_forward2(key, expected_page, expected_index, label):
            start_idx = run2.collector.index()
            run2.xdo.focus()
            run2.xdo.key(key)
            nav = run2.wait(lambda l: l.startswith("S2_EVENT nav direction="), 6.0, f"nav {label}", start_idx)
            run2.wait_load(1, timeout=15.0, start=start_idx)
            time.sleep(0.25)
            snap = run2.snapshot(label, tab_id=1)
            st = run2.state(f"{label}_state")
            tab = tab_state(st, 1)
            return nav[1], snap, st, tab

        nav_rb, snap_rb, _, tab_rb = back_forward2("alt+Left", "A", 0, "restore_back_a")
        checks["back_to_A_after_restore_session"] = bool(
            snap_rb.get("page") == "s4b-history-a"
            and tab_rb.get("own_history_index") == 0
            and tab_rb.get("can_forward") is True
            and "source=own_stack" in nav_rb and "ok=true" in nav_rb
        )
        nav_rf1, snap_rf1, _, tab_rf1 = back_forward2("alt+Right", "B", 1, "restore_forward_b")
        checks["forward_to_B_after_restore_session"] = bool(
            snap_rf1.get("page") == "s4b-history-b"
            and tab_rf1.get("own_history_index") == 1
            and tab_rf1.get("can_back") is True and tab_rf1.get("can_forward") is True
        )
        nav_rf2, snap_rf2, _, tab_rf2 = back_forward2("alt+Right", "C", 2, "restore_forward_c")
        checks["forward_to_C_after_restore_session"] = bool(
            snap_rf2.get("page") == "s4b-history-c"
            and tab_rf2.get("own_history_index") == 2
            and tab_rf2.get("can_forward") is False
        )
        result["snapshots"]["restore_forward_c"] = {"nav": nav_rf2, "url": snap_rf2.get("url"), "h1": snap_rf2.get("h1"), "tab": tab_rf2}
        shot2 = capture_screenshot(display, run2.window_id, env, shots_dir / f"{prefix}{name}-restored.png")
        if "path" in shot2:
            shot2["path"] = relpath(shot2["path"])
        result["screenshots"]["restored"] = shot2
        result["own_history_events_run2"] = own_history_lines(run2)[-30:]
        exit_code2 = run2.exit_ctrl_q()
        result["exit_code_run2"] = exit_code2
        result["exit_code"] = exit_code2
        result["exit_via"] = "ctrl_q" if exit_code2 is not None else "terminated_group"
        checks["exit2_clean"] = exit_code2 == 0
        result["checks"] = checks
        result["checks_all_ok"] = all(checks.values())
        time.sleep(0.4)
        finish_result(result, run2, out_dir, prefix)
        all_lines = [l for _, l in run1.lines()] + [l for _, l in run2.lines()]
        result["combined_console"] = summarize_console([(0, l) for l in all_lines])
        result["combined_process_output"] = summarize_process_output([(0, l) for l in all_lines])
    finally:
        run1.cleanup()
        if run2 is not None:
            run2.cleanup()
    return result


def run_history_redirect_scenario(spec, display, out_dir, shots_dir, fixture_state, prefix, bin_path):
    name = spec["name"]
    base = spec["base"]
    tempdir, env = new_temp_env(f"{prefix}{name}", display)
    args = [
        "--width", str(VIEW_W), "--height", str(VIEW_H),
        "--no-sleep", "--exit-after-seconds", "90", f"{base}/hist/a",
    ]
    run = Run("hist-redirect", bin_path, env, display, args, out_dir)
    result = new_result(name, spec, bin_path, [str(bin_path), *args])
    checks = {}
    try:
        run.start()
        result["window_ready_s"] = round(time.monotonic() - run.started, 3)
        run.wait_load(1, timeout=15.0)
        time.sleep(0.3)
        start = run.collector.index()
        run.navigate_address(f"{base}/redirect?to=/hist/b")
        run.wait_load(1, timeout=15.0, start=start)
        time.sleep(0.4)
        snap = run.snapshot("after_redirect", tab_id=1)
        st = run.state("after_redirect")
        tab = tab_state(st, 1)
        result["after_redirect"] = {
            "snapshot": {"url": snap.get("url"), "title": snap.get("title"), "page": snap.get("page")},
            "tab": tab, "own_history_events": own_history_lines(run)[-10:],
        }
        hist_events = own_history_lines(run)
        urls_line = next((l for l in reversed(hist_events) if "urls=" in l), "")
        checks["redirect_no_duplicate"] = bool(
            tab.get("own_history_len") == 2
            and tab.get("own_history_index") == 1
            and snap.get("page") == "s4b-history-b"
            and "redirect" not in urls_line
            and tab.get("url", "").endswith("/hist/b")
        )
        # Atrás debe volver a A.
        start = run.collector.index()
        run.xdo.focus()
        run.xdo.key("alt+Left")
        run.wait(lambda l: l.startswith("S2_EVENT nav direction=back "), 6.0, "nav back redirect", start)
        run.wait_load(1, timeout=15.0, start=start)
        time.sleep(0.3)
        snap_back = run.snapshot("back_to_a", tab_id=1)
        st_back = run.state("back_to_a")
        tab_back = tab_state(st_back, 1)
        result["after_back"] = {
            "snapshot": {"url": snap_back.get("url"), "page": snap_back.get("page")},
            "tab": tab_back,
        }
        checks["back_after_redirect_goes_to_a"] = bool(
            snap_back.get("page") == "s4b-history-a"
            and tab_back.get("own_history_index") == 0
            and tab_back.get("can_forward") is True
        )
        result["checks"] = checks
        result["checks_all_ok"] = all(checks.values())
        rc, via = run.stop()
        result["exit_code"] = rc
        result["exit_via"] = via
        time.sleep(0.4)
        finish_result(result, run, out_dir, prefix)
    finally:
        run.cleanup()
    return result


def build_specs(port):
    base = f"http://127.0.0.1:{port}"
    remote_q = urlencode({"src": REMOTE_VIDEO_URL, "label": "MDN flower.mp4 H.264"})
    return [
        {
            "name": "control", "kind": "control", "category": "control",
            "url": "jupiter://newtab", "exit_after": 22, "settle": 0.5,
            "note": "Control de arranque/reposo jupiter://newtab y métricas S4b vs S4a.",
        },
        {
            "name": "gpu", "kind": "gpu", "category": "gpu",
            "url": f"{base}/gpu", "exit_after": 24, "timebox": 15.0, "settle": 5.0,
            "note": "WebGL/WebGL2 reales (clear+triángulo+readPixels) y WebGPU si existe.",
        },
        {
            "name": "local-vp9-opus", "kind": "local", "category": "medios-local",
            "url": f"{base}/media?src=/fixtures/vp9-opus.webm&label=VP9%2BOpus%20WebM",
            "settle": 0.7, "exit_after": 30,
            "note": "Regresión S4a: WebM VP9+Opus autoplay muted con GStreamer.",
        },
        {
            "name": "local-h264-aac", "kind": "local", "category": "medios-local",
            "url": f"{base}/media?src=/fixtures/h264-aac.mp4&label=H.264%2BAAC%20MP4",
            "settle": 0.7, "exit_after": 30,
            "note": "Regresión S4a: MP4 H.264+AAC autoplay muted con GStreamer.",
        },
        {
            "name": "local-vp9-unmuted-audio", "kind": "local", "category": "audio",
            "url": f"{base}/media?src=/fixtures/vp9-opus.webm&label=VP9%2BOpus%20unmuted&autoplay=0&muted=0",
            "settle": 0.7, "exit_after": 32, "audio_isolation": True,
            "note": "Clic real, muted=false; PipeWire+pipewire-pulse aislados con sink nulo s4b-null-sink.",
        },
        {
            "name": "remote-progressive", "kind": "remote", "category": "medios-remoto",
            "url": f"{base}/media?{remote_q}",
            "settle": 0.8, "exit_after": 42, "timebox": 25.0,
            "note": "H.264 progresivo remoto (MDN flower.mp4) sin MSE en <video>.",
        },
        {
            "name": "youtube", "kind": "youtube", "category": "medios-remoto",
            "url": YOUTUBE_URL, "exit_after": 100, "timebox": 30.0, "settle": 5.0,
            "note": "YouTube Big Buck Bunny (YE7VzlLtp-4): MSE/APIs, estado literal, clics reales y play().",
        },
        {
            "name": "history-s2d", "kind": "history", "category": "s2d",
            "url": f"{base}/hist/a", "base": base,
            "note": "Pila propia A->B->C, atrás/adelante, dormir/despertar y --restore-session con historial.",
        },
        {
            "name": "history-redirect", "kind": "history-redirect", "category": "s2d",
            "url": f"{base}/redirect?to=/hist/b", "base": base,
            "note": "Redirección 302 no duplica entradas en la pila propia.",
        },
    ]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", default=os.environ.get("S4B_BIN", str(DEFAULT_BIN)))
    parser.add_argument("--only", help="lista separada por comas de escenarios")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--out-dir", default=str(OUT_DEFAULT))
    parser.add_argument("--shots-dir", default=str(SHOTS_DEFAULT))
    parser.add_argument("--prefix", default="")
    parser.add_argument("--summary-file", default="_summary.json")
    parser.add_argument("--display-start", type=int, default=83)
    args = parser.parse_args()

    bin_path = Path(args.bin).resolve()
    out_dir = Path(args.out_dir).resolve()
    shots_dir = Path(args.shots_dir).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    shots_dir.mkdir(parents=True, exist_ok=True)

    server, port, fixture_state = create_server()
    scenarios = build_specs(port)
    names = [s["name"] for s in scenarios]
    if args.list:
        for s in scenarios:
            print(f"{s['name']:28s} {s['category']:14s} {s['url']}")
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

    display = pick_display(args.display_start)
    xvfb = start_xvfb(display)
    results = {}
    cleanup = {}
    try:
        print(f"S4b display={display} bin={bin_path} scenarios={[s['name'] for s in selected]}", flush=True)
        for spec in selected:
            print(f"==> {spec['name']} ({spec['url']})", flush=True)
            try:
                kind = spec["kind"]
                if kind == "control":
                    res = run_control_scenario(spec, display, out_dir, shots_dir, fixture_state, args.prefix, bin_path)
                elif kind == "gpu":
                    res = run_gpu_scenario(spec, display, out_dir, shots_dir, fixture_state, args.prefix, bin_path)
                elif kind in ("local", "remote"):
                    res = run_media_scenario(spec, display, out_dir, shots_dir, fixture_state, args.prefix, bin_path)
                elif kind == "youtube":
                    res = run_youtube_scenario(spec, display, out_dir, shots_dir, fixture_state, args.prefix, bin_path)
                elif kind == "history":
                    res = run_history_scenario(spec, display, out_dir, shots_dir, fixture_state, args.prefix, bin_path)
                elif kind == "history-redirect":
                    res = run_history_redirect_scenario(spec, display, out_dir, shots_dir, fixture_state, args.prefix, bin_path)
                else:
                    res = {"scenario": spec["name"], "error": f"kind desconocido {kind}"}
            except Exception as exc:  # noqa: BLE001
                res = {"scenario": spec["name"], "error": f"excepción en runner: {type(exc).__name__}: {exc}"}
            results[spec["name"]] = res
            out_path = out_dir / f"{args.prefix}{spec['name']}.json"
            out_path.write_text(json.dumps(res, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
            print(
                f"    ok={res.get('checks_all_ok', res.get('playing'))} "
                f"load={res.get('initial_load_time_s')} exit={res.get('exit_code')} "
                f"via={res.get('exit_via')} "
                f"pss={(res.get('metrics') or res.get('metrics_playback') or {}).get('pss_mib')} MiB "
                f"error={res.get('error')}",
                flush=True,
            )
    finally:
        terminate_group(xvfb)
        cleanup["xvfb_stopped"] = xvfb.poll() is not None
        cleanup["killed_leftovers"] = cleanup_marked_all(
            {
                bin_path.name, "gst-plugin-scanner", "pipewire", "pipewire-pulse",
                "wireplumber", "dbus-daemon", "pw-cli", "pw-dump", "pactl",
            }
        )
        cleanup["remaining_marked"] = scan_marked_processes()
        server.shutdown()

    summary = {
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "display": display,
        "binary": str(bin_path),
        "binary_size": bin_path.stat().st_size,
        "test_marker": "JUPITER_S4B_TEST=1",
        "home_base": str(HOME_BASE),
        "selected": [s["name"] for s in selected],
        "scenarios": {name: {
            "checks_all_ok": res.get("checks_all_ok"),
            "checks_core_all_ok": res.get("checks_core_all_ok"),
            "checks": res.get("checks"),
            "error": res.get("error"),
            "exit_code": res.get("exit_code"),
            "metrics": res.get("metrics") or res.get("metrics_playback"),
            "audio_probe_playing": res.get("audio_probe_playing"),
            "gpu": res.get("gpu"),
            "playing": res.get("playing"),
        } for name, res in results.items()},
        "cleanup": cleanup,
    }
    summary_path = out_dir / args.summary_file
    summary_path.write_text(json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"resumen: {summary_path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
