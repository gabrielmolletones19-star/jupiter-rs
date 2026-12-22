#!/usr/bin/env python3
"""Mide PSS/RSS/privada/CPU de un proceso y todos sus descendientes vía /proc.

Adaptado de experiments/servo-shell/s2/scripts/measure.py para S3: mide el
árbol de `servo-s2-shell` (proceso raíz + proceso(s) de contenido si
`--multiprocess`) tras cargar una web real. Mismo protocolo S0/S1/S2.

Protocolo (docs/PLAN-RAMAS.md §6):
- PSS: suma de `/proc/<pid>/smaps_rollup` -> `Pss`.
- RSS: suma de `Rss`.
- Privada: suma de `Private_Clean` + `Private_Dirty` (+ `Private_Hugetlb` si existe).
- CPU % de un núcleo: delta de utime+stime de `/proc/<pid>/stat` / CLK_TCK / segundos * 100.
"""
import argparse
import json
import os
import sys
import time
from datetime import datetime, timezone

CLK_TCK = os.sysconf("SC_CLK_TCK")


def read_stat(pid):
    try:
        with open(f"/proc/{pid}/stat", "r", encoding="utf-8", errors="replace") as fh:
            data = fh.read()
    except OSError:
        return None
    rparen = data.rfind(")")
    if rparen == -1:
        return None
    comm = data[data.find("(") + 1 : rparen]
    rest = data[rparen + 2 :].split()
    # rest[0] = state, rest[1] = ppid, rest[11] = utime, rest[12] = stime
    try:
        return {
            "pid": int(pid),
            "comm": comm,
            "ppid": int(rest[1]),
            "ticks": int(rest[11]) + int(rest[12]),
        }
    except (IndexError, ValueError):
        return None


def all_procs():
    procs = {}
    for name in os.listdir("/proc"):
        if name.isdigit():
            stat = read_stat(int(name))
            if stat is not None:
                procs[stat["pid"]] = stat
    return procs


def descendants(root_pid):
    procs = all_procs()
    children = {}
    for pid, stat in procs.items():
        children.setdefault(stat["ppid"], []).append(pid)
    selected = []
    pending = [root_pid]
    seen = set()
    while pending:
        pid = pending.pop()
        if pid in seen:
            continue
        seen.add(pid)
        if pid in procs:
            selected.append(procs[pid])
            pending.extend(children.get(pid, []))
        else:
            # El proceso raíz puede haber muerto; aun así devolver lo que exista.
            selected.append({"pid": pid, "comm": "?", "ppid": 0, "ticks": 0})
    return sorted(selected, key=lambda p: p["pid"])


def read_mem(pid):
    values = {
        "rss_kb": 0,
        "pss_kb": 0,
        "private_kb": 0,
        "shared_clean_kb": 0,
        "shared_dirty_kb": 0,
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
        with open(f"/proc/{pid}/status", "r", encoding="utf-8", errors="replace") as fh:
            for line in fh:
                if line.startswith("Threads:"):
                    return int(line.split()[1])
    except (OSError, ValueError):
        pass
    return 0


def read_cmdline(pid):
    try:
        with open(f"/proc/{pid}/cmdline", "rb") as fh:
            raw = fh.read()
        if not raw:
            return ""
        return " ".join(part.decode("utf-8", "replace") for part in raw.split(b"\0") if part)
    except OSError:
        return ""


def snapshot(root_pid):
    procs = []
    totals = {
        "pss_kb": 0,
        "rss_kb": 0,
        "private_kb": 0,
        "shared_clean_kb": 0,
        "shared_dirty_kb": 0,
        "ticks": 0,
        "threads": 0,
    }
    for stat in descendants(root_pid):
        if stat["comm"] == "?":
            continue
        mem = read_mem(stat["pid"])
        threads = read_threads(stat["pid"])
        entry = {
            "pid": stat["pid"],
            "ppid": stat["ppid"],
            "comm": stat["comm"],
            "cmdline": read_cmdline(stat["pid"]),
            "threads": threads,
            **mem,
            "ticks": stat["ticks"],
        }
        procs.append(entry)
        for key in totals:
            if key == "ticks":
                totals[key] += stat["ticks"]
            else:
                totals[key] += entry[key]
    return {
        "time_monotonic": time.monotonic(),
        "processes": procs,
        "totals": totals,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pid", type=int, required=True, help="PID raíz (servo-s2-shell)")
    parser.add_argument("--interval", type=float, default=4.0, help="Ventana de CPU en segundos")
    parser.add_argument("--json-out", help="Guardar el resultado JSON en este fichero")
    args = parser.parse_args()

    first = snapshot(args.pid)
    time.sleep(args.interval)
    second = snapshot(args.pid)
    elapsed = second["time_monotonic"] - first["time_monotonic"]
    delta_ticks = second["totals"]["ticks"] - first["totals"]["ticks"]
    cpu_pct_one_core = (delta_ticks / CLK_TCK / elapsed * 100.0) if elapsed > 0 else 0.0

    per_process = []
    for entry in second["processes"]:
        per_process.append(
            {
                "pid": entry["pid"],
                "ppid": entry["ppid"],
                "comm": entry["comm"],
                "threads": entry["threads"],
                "pss_mib": round(entry["pss_kb"] / 1024.0, 2),
                "rss_mib": round(entry["rss_kb"] / 1024.0, 2),
                "private_mib": round(entry["private_kb"] / 1024.0, 2),
                "cmdline": entry["cmdline"],
            }
        )

    result = {
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "root_pid": args.pid,
        "interval_seconds": round(elapsed, 3),
        "process_count": len(second["processes"]),
        "thread_count": second["totals"]["threads"],
        "pss_mib": round(second["totals"]["pss_kb"] / 1024.0, 2),
        "rss_mib": round(second["totals"]["rss_kb"] / 1024.0, 2),
        "private_mib": round(second["totals"]["private_kb"] / 1024.0, 2),
        "shared_clean_mib": round(second["totals"]["shared_clean_kb"] / 1024.0, 2),
        "shared_dirty_mib": round(second["totals"]["shared_dirty_kb"] / 1024.0, 2),
        "cpu_delta_ticks": delta_ticks,
        "cpu_pct_one_core": round(cpu_pct_one_core, 2),
        "processes": per_process,
    }

    output = json.dumps(result, indent=2, ensure_ascii=False)
    print(output)
    if args.json_out:
        with open(args.json_out, "w", encoding="utf-8") as fh:
            fh.write(output + "\n")


if __name__ == "__main__":
    sys.exit(main())
