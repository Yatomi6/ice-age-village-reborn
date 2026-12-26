"""Measure one Linux client run in isolation from previous child processes."""
import argparse
import json
import os
import resource
import subprocess
import time
from pathlib import Path


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("cache", type=Path)
    parser.add_argument("--binary", default="target/release/reborn-app")
    parser.add_argument("--frames", type=int, default=600)
    parser.add_argument("--mode", type=int, choices=range(3), default=2)
    args = parser.parse_args()
    if not 1 <= args.frames <= 100000 or not any((args.cache / "textures").glob("*.png")):
        parser.error("Expected 1..100000 frames and a cache with PNG textures")
    start = time.monotonic()
    run = subprocess.run([args.binary, args.cache], text=True, stdout=subprocess.PIPE,
                         env=dict(os.environ, REBORN_BENCH_FRAMES=str(args.frames),
                                  REBORN_MODE=str(args.mode)), timeout=300, check=True)
    stats = resource.getrusage(resource.RUSAGE_CHILDREN)
    line = run.stdout.strip().splitlines()[-1]
    if not line.startswith(f"{args.frames} frames "):
        parser.error("Incomplete run")
    print(json.dumps(dict(mode=args.mode, render=line, elapsed_s=time.monotonic()-start,
                          cpu_s=stats.ru_utime+stats.ru_stime, peak_rss_kib=stats.ru_maxrss)))


if __name__ == "__main__":
    main()
