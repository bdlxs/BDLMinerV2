#!/usr/bin/env python3
"""Measure the real Scrypt hashrate of a BDLMiner V3 board over its HTTP API.

The main figure is (final total_hashes - initial total_hashes) divided by the
elapsed time.monotonic() seconds, never an average of hashrate_live. Every
reading is kept (private fields removed) next to a Markdown summary.

Standard library only. Example:
    tools/benchmark_scrypt.py --host 192.168.4.1 --version v17.0-dual --duration 600 \\
        --output firmware-rs/benchmarks/scrypt-v17.0-dual/benchmark.json
"""
import argparse
import json
import statistics
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

CPU_HZ = 240_000_000
# Fields that name the owner, the network or the device: never stored.
PRIVATE = ("address", "ip", "ssid", "crash")


def fetch(url, timeout):
    with urllib.request.urlopen(url, timeout=timeout) as response:
        return json.loads(response.read().decode("utf-8"))


def redact(stats):
    stats = dict(stats)
    for key in PRIVATE:
        stats.pop(key, None)
    return stats


def pool_connected(stats):
    pool = stats.get("pool")
    if isinstance(pool, dict) and "connected" in pool:
        return bool(pool["connected"])
    return bool((stats.get("pool_diagnostics") or {}).get("connected"))


def engines_by_name(diag):
    return {e.get("name"): e for e in (diag or {}).get("engines", [])}


def read(args):
    """One reading: monotonic time, /api/stats and (if offered) /api/diagnostics."""
    base = f"http://{args.host}"
    stats = fetch(f"{base}/api/stats?history=0", args.timeout)
    t = time.monotonic()
    try:
        diag = fetch(f"{base}/api/diagnostics", args.timeout)
    except (urllib.error.URLError, OSError, ValueError):
        diag = None
    return {"t": t, "wall": time.time(), "stats": stats, "diag": diag}


def read_retrying(args, tries=3):
    last = None
    for attempt in range(tries):
        try:
            return read(args), None
        except (urllib.error.URLError, OSError, ValueError) as e:
            last = f"{type(e).__name__}: {e}"
            time.sleep(1 + attempt)
    return None, last


def delta(a, b, key):
    va, vb = a.get(key), b.get(key)
    if isinstance(va, (int, float)) and isinstance(vb, (int, float)):
        return vb - va
    return None


def engine_window(first, last, seconds):
    """Per-worker figures between two /api/diagnostics readings."""
    out = {}
    e0, e1 = engines_by_name(first), engines_by_name(last)
    for name, b in e1.items():
        a = e0.get(name)
        if a is None:
            continue
        w = {}
        dh = delta(a, b, "hashes")
        if dh is not None and seconds > 0:
            w["rate_hs"] = dh / seconds
            w["hashes"] = dh
        dc, dch = delta(a, b, "cycles"), delta(a, b, "cycle_hashes")
        if dc and dch:
            w["cycles_per_hash"] = dc / dch
            w["batch_duty"] = dc / (seconds * CPU_HZ) if seconds > 0 else None
        ds = delta(a, b, "phase_samples")
        if ds:
            for phase in ("pbkdf2", "fill", "random"):
                d = delta(a, b, f"{phase}_cycles")
                if d is not None:
                    w[f"{phase}_cycles_avg"] = d / ds
            w["phase_samples"] = ds
        for key in ("min_batch_cycles_per_hash", "fill_min", "random_min"):
            if key in b:
                w[key] = b[key]
        out[name] = w
    return out


def summary_stats(values):
    if not values:
        return {}
    return {"mean": statistics.fmean(values), "median": statistics.median(values),
            "min": min(values), "max": max(values), "count": len(values)}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--version", required=True, help="label of the firmware under test, e.g. v17.0-core1")
    p.add_argument("--duration", type=float, default=300, help="seconds of measurement (default 300)")
    p.add_argument("--interval", type=float, default=10, help="seconds between readings (default 10)")
    p.add_argument("--host", required=True, help="miner address, e.g. 192.168.4.1 or bdlminer-xxxx.local")
    p.add_argument("--output", type=Path, required=True, help="JSON file to write")
    p.add_argument("--markdown", type=Path, help="Markdown summary (default: next to --output)")
    p.add_argument("--min-uptime", type=float, default=120, help="wait for this uptime first (default 120 s)")
    p.add_argument("--max-wait", type=float, default=900, help="give up waiting after this (default 900 s)")
    p.add_argument("--slow-threshold", type=float, default=40.0, help="interval rate counted as slow (H/s)")
    p.add_argument("--timeout", type=float, default=5.0, help="HTTP timeout (s)")
    p.add_argument("--note", default="", help="free text stored in the report")
    args = p.parse_args()
    if args.interval < 2 or args.duration < args.interval:
        p.error("use --interval >= 2 and --duration >= --interval")
    markdown = args.markdown or args.output.with_suffix(".md")

    # 1-2. Uptime and pool connection.
    waited_from = time.monotonic()
    while True:
        first, error = read_retrying(args)
        if first:
            up = first["stats"].get("uptime_s", 0)
            if up >= args.min_uptime and pool_connected(first["stats"]):
                break
            state = f"uptime {up} s, pool {'up' if pool_connected(first['stats']) else 'down'}"
        else:
            state = error
        if time.monotonic() - waited_from > args.max_wait:
            sys.exit(f"gave up waiting: {state}")
        print(f"waiting: {state}", file=sys.stderr)
        time.sleep(5)

    # 3-5. Initial state.
    s0 = first["stats"]
    boot_id = s0.get("boot_id")
    print(f"start: {args.version}, boot {boot_id}, uptime {s0.get('uptime_s')} s, "
          f"total_hashes {s0.get('total_hashes')}", file=sys.stderr)
    readings = [first]
    errors = []
    status = "complete"
    t_start = first["t"]
    k = 1
    while True:
        target = t_start + k * args.interval
        if target - t_start > args.duration + 1e-6:
            break
        time.sleep(max(0.0, target - time.monotonic()))
        k += 1
        r, error = read_retrying(args)
        if r is None:
            errors.append({"wall": time.time(), "error": error})
            print(f"reading failed: {error}", file=sys.stderr)
            continue
        prev = readings[-1]["stats"]
        st = r["stats"]
        readings.append(r)
        # 9. Restarts: another boot, uptime going back or hashes going back.
        if (st.get("boot_id") != boot_id or st.get("uptime_s", 0) < prev.get("uptime_s", 0)
                or st.get("total_hashes", 0) < prev.get("total_hashes", 0)):
            status = "restart_detected"
            print("RESTART DETECTED: measurement stopped", file=sys.stderr)
            break
        dt = r["t"] - readings[-2]["t"]
        dh = st.get("total_hashes", 0) - prev.get("total_hashes", 0)
        print(f"{r['t'] - t_start:7.1f} s  {dh / dt:6.2f} H/s  live {st.get('hashrate_live', 0):.2f}  "
              f"temp {st.get('temp_c')}  pool {'up' if pool_connected(st) else 'DOWN'}", file=sys.stderr)

    valid = [r for r in readings if r["stats"].get("boot_id") == boot_id]
    last = valid[-1]
    s1 = last["stats"]
    elapsed = last["t"] - t_start
    hashes = s1.get("total_hashes", 0) - s0.get("total_hashes", 0)
    average = hashes / elapsed if elapsed > 0 else 0.0

    intervals = []
    for a, b in zip(valid, valid[1:]):
        dt = b["t"] - a["t"]
        dh = b["stats"].get("total_hashes", 0) - a["stats"].get("total_hashes", 0)
        iv = {"t": b["t"] - t_start, "seconds": dt, "hashes": dh, "rate_hs": dh / dt if dt > 0 else 0.0,
              "temp_c": b["stats"].get("temp_c"), "pool_connected": pool_connected(b["stats"])}
        if a["diag"] and b["diag"]:
            iv["workers"] = engine_window(a["diag"], b["diag"], dt)
        intervals.append(iv)
    rates = [iv["rate_hs"] for iv in intervals]
    temps = [r["stats"]["temp_c"] for r in valid if isinstance(r["stats"].get("temp_c"), (int, float))]
    disconnected = sum(1 for r in valid if not pool_connected(r["stats"]))
    pool0, pool1 = s0.get("pool") or {}, s1.get("pool") or {}
    d0, d1 = first["diag"] or {}, last["diag"] or {}
    mem = [r["diag"].get("memory", {}) for r in valid if r["diag"]]

    def mem_min(key):
        values = [m[key] for m in mem if isinstance(m.get(key), (int, float))]
        return min(values) if values else None

    report = {
        "kind": "bdlminer-scrypt-benchmark",
        "version": args.version,
        "note": args.note,
        "host": args.host,
        "status": status,
        "started_wall": first["wall"],
        "boot_id": boot_id,
        "firmware": s0.get("firmware"),
        "start_uptime_s": s0.get("uptime_s"),
        "duration_s": elapsed,
        "interval_s": args.interval,
        "total_hashes": hashes,
        "average_hs": average,
        "average_method": "(final total_hashes - initial total_hashes) / (final - initial time.monotonic())",
        "intervals_hs": summary_stats(rates),
        "slow_threshold_hs": args.slow_threshold,
        "slow_intervals": sum(1 for x in rates if x < args.slow_threshold),
        "temperature_c": summary_stats(temps),
        "pool": {
            "disconnected_readings": disconnected,
            "readings": len(valid),
            "sessions_delta": delta(pool0, pool1, "sessions"),
            "failovers_delta": delta(pool0, pool1, "failovers"),
            "connected_percent_end": pool1.get("connected_percent"),
        },
        "jobs_delta": delta(d0, d1, "job_seq"),
        "shares_delta": {k: delta(s0.get("shares", {}), s1.get("shares", {}), k) for k in ("accepted", "rejected")},
        "workers": engine_window(d0, d1, elapsed) if d0 and d1 else {},
        "memory_min": {k: mem_min(k) for k in ("internal_free", "internal_largest", "internal_min_free",
                                                "psram_free", "psram_largest")},
        "heap_min": min((r["stats"].get("heap", 0) for r in valid), default=None),
        "task_failures_values": sorted({r["stats"].get("task_failures") for r in valid}, key=str),
        "task_failures_note": "hard-coded to 0 in app/src/web.rs: not a measurement",
        "http_errors": errors,
        "quantization_note": "total_hashes moves by 16-hash batches and is updated once a second on the device",
        "intervals": intervals,
        "readings": [{"t": r["t"] - t_start, "wall": r["wall"], "stats": redact(r["stats"]), "diag": r["diag"]}
                     for r in readings],
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=1) + "\n")
    markdown.write_text(render_markdown(report))
    print(render_markdown(report))
    if status != "complete":
        sys.exit(2)


def fmt(value, digits=2):
    if value is None:
        return "n/a"
    if isinstance(value, float):
        return f"{value:.{digits}f}"
    return str(value)


def render_markdown(r):
    iv, temp, pool = r["intervals_hs"], r["temperature_c"], r["pool"]
    lines = [
        f"# Scrypt benchmark {r['version']}",
        "",
        f"- Status: **{r['status']}**" + (f" — {r['note']}" if r["note"] else ""),
        f"- Firmware: {r['firmware']}, boot {r['boot_id']}, uptime at start {r['start_uptime_s']} s",
        f"- Duration: {fmt(r['duration_s'])} s, interval {fmt(r['interval_s'], 0)} s, {r['total_hashes']:.0f} hashes",
        f"- **Average: {fmt(r['average_hs'])} H/s** ({r['average_method']})",
        f"- Intervals: median {fmt(iv.get('median'))}, min {fmt(iv.get('min'))}, max {fmt(iv.get('max'))} H/s "
        f"({iv.get('count', 0)} intervals, {r['slow_intervals']} below {fmt(r['slow_threshold_hs'], 0)} H/s)",
        f"- Temperature: mean {fmt(temp.get('mean'), 1)} °C, max {fmt(temp.get('max'), 0)} °C",
        f"- Pool: {pool['disconnected_readings']}/{pool['readings']} readings disconnected, "
        f"sessions +{fmt(pool['sessions_delta'])}, failovers +{fmt(pool['failovers_delta'])}, "
        f"jobs +{fmt(r['jobs_delta'])}, shares {r['shares_delta']}",
        f"- Memory (minimum seen): {json.dumps(r['memory_min'])}, total heap {fmt(r['heap_min'])}",
        f"- task_failures: {r['task_failures_values']} ({r['task_failures_note']})",
        f"- HTTP errors: {len(r['http_errors'])}",
        "",
        "| Worker | H/s | cycles/hash | batch duty | fill avg | fill min | random avg | random min | PBKDF2 avg |",
        "|---|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for name, w in sorted(r["workers"].items()):
        lines.append(
            f"| {name} | {fmt(w.get('rate_hs'))} | {fmt(w.get('cycles_per_hash'), 0)} | "
            f"{fmt(w.get('batch_duty'), 3)} | {fmt(w.get('fill_cycles_avg'), 0)} | {fmt(w.get('fill_min'))} | "
            f"{fmt(w.get('random_cycles_avg'), 0)} | {fmt(w.get('random_min'))} | {fmt(w.get('pbkdf2_cycles_avg'), 0)} |")
    lines += ["", "Cycles are CCOUNT wall cycles of the worker's core: interrupts and preemption included.",
              f"Note: {r['quantization_note']}.", ""]
    return "\n".join(lines)


if __name__ == "__main__":
    main()
