#!/usr/bin/env python3
"""Resume el log de /usr/bin/time -v de scripts/build.sh a results/build.json."""
import argparse
import hashlib
import json
import re
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--log", type=Path, default=ROOT / "results" / "build.log")
    parser.add_argument("--binary", type=Path, default=ROOT / "target" / "release" / "servo-s2-shell")
    parser.add_argument("--target-dir", type=Path, default=ROOT / "target")
    parser.add_argument("--out", type=Path, default=ROOT / "results" / "build.json")
    parser.add_argument("--rc", type=int, default=0)
    parser.add_argument("--note", default="")
    args = parser.parse_args()

    log = args.log.read_text(encoding="utf-8", errors="replace") if args.log.exists() else ""
    elapsed = None
    m = re.search(r"Elapsed \(wall clock\) time \(h:mm:ss or m:ss\):\s*([0-9:.]+)", log)
    if m:
        parts = [float(p) for p in m.group(1).split(":")]
        if len(parts) == 2:
            elapsed = parts[0] * 60 + parts[1]
        elif len(parts) == 3:
            elapsed = parts[0] * 3600 + parts[1] * 60 + parts[2]
    max_rss = None
    m = re.search(r"Maximum resident set size \(kbytes\):\s*(\d+)", log)
    if m:
        max_rss = int(m.group(1))
    warnings = len(re.findall(r"^warning:", log, flags=re.MULTILINE))
    summary = {
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "package": "servo-s2-shell",
        "servo_version": "=0.9.0",
        "build": "build limpio normal (env -i, clang 18, mozjs_sys precompilado, target dir propio)",
        "command": "./scripts/build.sh",
        "rc": args.rc,
        "elapsed_seconds": round(elapsed, 2) if elapsed is not None else None,
        "elapsed_minutes": round(elapsed / 60, 2) if elapsed is not None else None,
        "max_rss_kb": max_rss,
        "warnings_in_build": warnings,
        "target_dir": str(args.target_dir.resolve()),
        "log_file": str(args.log),
        "note": args.note,
    }
    try:
        summary["rustc"] = subprocess.check_output(["rustc", "--version"], text=True).strip()
        summary["cargo"] = subprocess.check_output(["cargo", "--version"], text=True).strip()
    except Exception as exc:  # noqa: BLE001
        summary["toolchain_error"] = str(exc)
    if args.binary.exists():
        data = args.binary.read_bytes()
        summary.update(
            {
                "binary_path": str(args.binary.resolve()),
                "binary_bytes": len(data),
                "binary_mib": round(len(data) / (1024 * 1024), 2),
                "binary_sha256": hashlib.sha256(data).hexdigest(),
            }
        )
    if args.target_dir.exists():
        total = 0
        for path in args.target_dir.rglob("*"):
            try:
                if path.is_file() and not path.is_symlink():
                    total += path.stat().st_size
            except OSError:
                pass
        summary["target_size_bytes"] = total
        summary["target_size_mib"] = round(total / (1024 * 1024), 1)
    args.out.write_text(json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps(summary, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
