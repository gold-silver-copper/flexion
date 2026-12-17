"""GitHub-hosted matched base-vs-candidate evaluation for Track 3 (`select_smoothing`).

Evaluates ONLY authorized pinned inputs:
  1. The 54 pinned SIG23 training/development files (`rewrite/baseline-sig23-inputs.sha256`)
     comparing pure `flexion::Grammar` (`flat[0]`) and full System B (`answer`) on all 27 languages.
  2. The pinned principal-parts pilot tracks (`LatInfLexi`, `PoliMorf`, `Vlexique`, `Vlexique-phon`)
     via `xtask research pilot`, comparing `flexion` top-1 across k=0..3 clues.

Only aggregate counts and histograms leave the ephemeral runner temporary directory.
"""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
for _p in (str(HERE), str(ROOT / "benchmarks/pilot")):
    if _p not in sys.path:
        sys.path.insert(0, _p)

from sig23 import check  # noqa: E402
from sig23_ci import fetch, plan  # noqa: E402
from sig23_compare import effects, estimate, question  # noqa: E402

CONTROLS_SIG23 = ("eng", "ita", "fin", "tur")
TARGETS_SIG23 = ("rus", "deu", "bel", "grc", "san", "fra", "spa")


def measure_sig23(code):
    """Run matched `full` fit of xtask-base vs xtask-cand on one pinned SIG23 language."""
    codes, files = plan("all")
    check(code in codes, f"unknown SIG23 code: {code}")
    bin_base = Path("bin/xtask-base").resolve()
    bin_cand = Path("bin/xtask-cand").resolve()

    with tempfile.TemporaryDirectory(dir=os.environ["RUNNER_TEMP"]) as temp:
        home = Path(temp)
        fetch(home, files)
        reports = {}
        for tag, binary in (("base", bin_base), ("cand", bin_cand)):
            work = home / f"reports-{tag}"
            work.mkdir()
            env = dict(
                HOME=temp, PATH=os.environ["PATH"],
                CARGO_NET_OFFLINE="true", FLEXION_THREADS="1",
            )
            for phase in ("freeze", "full"):
                args = [binary, "research", "sig23", phase]
                if phase != "freeze":
                    args.append(code)
                args.append(work)
                print(f"{code} [{tag}]: {phase}", flush=True)
                subprocess.run(
                    args, check=True, timeout=2400, env=env,
                    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                )
            data = json.loads((work / f"{code}.full.json").read_text())
            check((data["code"], data["phase"]) == (code, "full"), "wrong report")
            reports[tag] = data["report"]

        check(reports["base"]["fit_rows"] == reports["cand"]["fit_rows"], "fit_rows mismatch")
        check(reports["base"]["fit_keys"] == reports["cand"]["fit_keys"], "fit_keys mismatch")
        b_rows = reports["base"]["rows"]
        c_rows = reports["cand"]["rows"]
        check(len(b_rows) == len(c_rows) == 1000, "expected 1000 dev rows")
        for br, cr in zip(b_rows, c_rows, strict=True):
            check(question(br) == question(cr), "row alignment drift between base and cand")

        out_modes = {}
        for mode_name, getter in (
            ("system_b", lambda r: r.get("answer")),
            ("flat_top1", lambda r: (r["flat"][0] if r.get("flat") else None)),
        ):
            b_ans = [getter(r) for r in b_rows]
            c_ans = [getter(r) for r in c_rows]
            b_ok = sum(y == r["gold"] for y, r in zip(b_ans, b_rows, strict=True))
            c_ok = sum(y == r["gold"] for y, r in zip(c_ans, c_rows, strict=True))
            stats, groups = effects(
                (r["key"], a, b, r["gold"])
                for r, a, b in zip(b_rows, b_ans, c_ans, strict=True)
            )
            hist = [[net, n, freq] for (net, n), freq in sorted(Counter(groups).items())]
            out_modes[mode_name] = dict(
                stats, base=b_ok, cand=c_ok, delta=c_ok - b_ok, histogram=hist,
            )

    result = dict(
        sha=os.environ.get("GITHUB_SHA", "unknown"),
        base_sha=Path("bin/base.sha").read_text().strip() if Path("bin/base.sha").exists() else "unknown",
        code=code,
        base_binary=hashlib.sha256(bin_base.read_bytes()).hexdigest(),
        cand_binary=hashlib.sha256(bin_cand.read_bytes()).hexdigest(),
        modes=out_modes,
    )
    Path("sig23-metrics").mkdir(exist_ok=True)
    Path(f"sig23-metrics/{code}.json").write_text(json.dumps(result, indent=2))
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as summary:
        sb = out_modes["system_b"]
        fl = out_modes["flat_top1"]
        print(
            f"- **{code}**: flat `{fl['base']} -> {fl['cand']}` ({fl['delta']:+d}, +{fl['fix']}/-{fl['break']}); "
            f"System B `{sb['base']} -> {sb['cand']}` ({sb['delta']:+d}, +{sb['fix']}/-{sb['break']})",
            file=summary,
        )


def measure_pilot():
    """Run matched `xtask-base` vs `xtask-cand` on the 4 pinned principal-parts tracks."""
    from clues import TRACKS
    from pilot import N, predict, questions, split
    from sources import load

    bin_base = str(Path("bin/xtask-base").resolve())
    bin_cand = str(Path("bin/xtask-cand").resolve())
    tracks_out = {}

    for lang, names in TRACKS.items():
        tables, _, links = load(lang)
        teach, dev, _ = split(tables, links)
        for name in names:
            print(f"Pilot [{name}]", flush=True)
            train = [(x, tables[name][x]) for x in teach[name][:N]]
            queries, gold = questions(tables[name], dev[name])
            res_base = predict(bin_base, train, queries)
            res_cand = predict(bin_cand, train, queries)
            b_ans = res_base["flexion"]["answers"]
            c_ans = res_cand["flexion"]["answers"]
            check(len(b_ans) == len(c_ans) == len(queries), "pilot prediction count mismatch")

            per_k = {}
            for k_label, idxs in (
                ("k0_bare", [i for i in range(len(queries)) if i % 4 == 0]),
                ("all_k0_3", list(range(len(queries)))),
            ):
                b_hits = [int(b_ans[i] in gold[i // 4]) for i in idxs]
                c_hits = [int(c_ans[i] in gold[i // 4]) for i in idxs]
                diffs = [c - b for b, c in zip(b_hits, c_hits, strict=True)]
                n_q = len(idxs)
                width = n_q // len(dev[name])
                blocks = [sum(diffs[j:j + width]) for j in range(0, n_q, width)]
                rng = random.Random("flexion-pilot-v1")
                scale = 100.0 / n_q
                draws = sorted(sum(rng.choices(blocks, k=len(blocks))) for _ in range(2000))
                per_k[k_label] = dict(
                    n=n_q,
                    base=sum(b_hits),
                    cand=sum(c_hits),
                    delta=sum(diffs),
                    fix=diffs.count(1),
                    loss=diffs.count(-1),
                    points=round(sum(diffs) * scale, 4),
                    ci=[round(draws[49] * scale, 4), round(draws[1949] * scale, 4)],
                )
            tracks_out[name] = per_k

    result = dict(
        sha=os.environ.get("GITHUB_SHA", "unknown"),
        base_sha=Path("bin/base.sha").read_text().strip() if Path("bin/base.sha").exists() else "unknown",
        base_binary=hashlib.sha256(Path(bin_base).read_bytes()).hexdigest(),
        cand_binary=hashlib.sha256(Path(bin_cand).read_bytes()).hexdigest(),
        tracks=tracks_out,
    )
    Path("pilot-headroom.json").write_text(json.dumps(result, indent=2))
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as summary:
        print("## Pilot Principal-Parts Comparison (`xtask-base` vs `xtask-cand`)\n", file=summary)
        for name, row in tracks_out.items():
            k0 = row["k0_bare"]
            ka = row["all_k0_3"]
            print(
                f"- **{name}**: bare k=0 `{k0['base']}/{k0['n']} -> {k0['cand']}/{k0['n']}` "
                f"(`{k0['points']:+.2f}` pp, CI `[{k0['ci'][0]:+.2f}, {k0['ci'][1]:+.2f}]`); "
                f"all k=0..3 `{ka['base']}/{ka['n']} -> {ka['cand']}/{ka['n']}` "
                f"(`{ka['points']:+.2f}` pp, CI `[{ka['ci'][0]:+.2f}, {ka['ci'][1]:+.2f}]`)",
                file=summary,
            )


def report_all():
    codes, _ = plan("all")
    sha = os.environ.get("GITHUB_SHA", "unknown")
    sig_records = {}
    for code in codes:
        item = json.loads(Path(f"sig23-metrics/{code}.json").read_text())
        check((item["sha"], item["code"]) == (sha, code), f"revision mismatch on {code}")
        sig_records[code] = item
    base_bins = {r["base_binary"] for r in sig_records.values()}
    cand_bins = {r["cand_binary"] for r in sig_records.values()}
    base_shas = {r.get("base_sha", "unknown") for r in sig_records.values()}
    check(len(base_bins) == 1 and len(cand_bins) == 1 and len(base_shas) == 1, "mixed SIG23 binaries")
    pilot_data = json.loads(Path("pilot-headroom.json").read_text())
    check(pilot_data["sha"] == sha, "pilot revision mismatch")
    check(
        {pilot_data["base_binary"]} == base_bins and {pilot_data["cand_binary"]} == cand_bins,
        "pilot/SIG23 binary hash mismatch",
    )
    base_sha = next(iter(base_shas))

    agg = {}
    for mode in ("flat_top1", "system_b"):
        totals = Counter()
        groups = {}
        for code, item in sig_records.items():
            row = item["modes"][mode]
            totals.update({k: v for k, v in row.items() if k != "histogram"})
            groups[code] = [(net, n) for net, n, freq in row["histogram"] for _ in range(freq)]
            check(sum(n for _, n in groups[code]) == row["rows"] == 1000, "key mass drift")
            check(sum(net for net, _ in groups[code]) == row["delta"] == row["fix"] - row["break"], "delta drift")
        # sig23_compare.estimate returns: {macro, keys: [lo, hi], languages: [lo, hi], largest, without}
        est = estimate(groups)
        agg[mode] = dict(
            base=totals["base"], cand=totals["cand"], delta=totals["delta"],
            fix=totals["fix"], **{"break": totals["break"]}, rows=totals["rows"],
            estimate=est,
        )

    # Strict KEEP gate matching rewrite/core-headroom-audit.md:
    #   1. Positive 95% key-cluster CI on SIG23 flat_top1 (`keys[0] > 0`) AND non-negative `without_strongest` (`without > 0`)
    #   2. Non-negative aggregate System B delta (`system_b.delta >= 0`)
    #   3. Strict zero regression (`delta >= 0`) on ALL 5 high-baseline controls:
    #      - SIG23 eng, ita, fin, tur (both flat_top1 AND system_b)
    #      - Pilot PoliMorf (both bare k=0 AND all k=0..3)
    #   4. No single SIG23 language drops by more than 3 rows on flat_top1 or system_b.
    flat_est = agg["flat_top1"]["estimate"]
    flat_ci_pos = (flat_est["keys"][0] > 0.0) and (flat_est["without"] > 0.0)
    sysb_nonneg = agg["system_b"]["delta"] >= 0
    worst_sig_flat = min(sig_records[c]["modes"]["flat_top1"]["delta"] for c in codes)
    worst_sig_sysb = min(sig_records[c]["modes"]["system_b"]["delta"] for c in codes)
    ctrl_sig_ok = all(
        sig_records[c]["modes"]["flat_top1"]["delta"] >= 0
        and sig_records[c]["modes"]["system_b"]["delta"] >= 0
        for c in CONTROLS_SIG23
    )
    polimorf_ok = (
        pilot_data["tracks"]["PoliMorf"]["k0_bare"]["delta"] >= 0
        and pilot_data["tracks"]["PoliMorf"]["all_k0_3"]["delta"] >= 0
    )
    keep = bool(
        flat_ci_pos and sysb_nonneg and worst_sig_flat >= -3 and worst_sig_sysb >= -3
        and ctrl_sig_ok and polimorf_ok
    )
    verdict = "KEEP" if keep else "REVERT"

    out_json = dict(
        sha=sha,
        base_sha=base_sha,
        verdict=verdict,
        gate=dict(
            flat_ci_positive=flat_ci_pos,
            system_b_nonnegative=sysb_nonneg,
            worst_sig23_flat_delta=worst_sig_flat,
            worst_sig23_sysb_delta=worst_sig_sysb,
            controls_sig23_zero_regression=ctrl_sig_ok,
            polimorf_zero_regression=polimorf_ok,
        ),
        sig23_aggregate=agg,
        sig23_by_code={c: sig_records[c]["modes"] for c in codes},
        pilot=pilot_data["tracks"],
    )
    Path("core-headroom-report.json").write_text(json.dumps(out_json, indent=2))

    lines = [
        f"# Track 3 · Core Headroom Verdict (`select_smoothing`): **`{verdict}`**",
        "",
        f"Candidate `{sha[:12]}` vs matched base `{base_sha[:12]}`.",
        "",
        "## 1. Aggregate SIG23 (27 Pinned Languages, 27,000 Dev Rows)",
        "",
        "| Mode | Base | Cand | Delta | Fix | Break | Macro pp | 95% Key CI | 95% Lang CI | Without Largest |",
        "|---|---:|---:|---:|---:|---:|---:|---|---|---:|",
    ]
    for mode in ("flat_top1", "system_b"):
        a = agg[mode]
        e = a["estimate"]
        lines.append(
            f"| `{mode}` | {a['base']} | {a['cand']} | {a['delta']:+d} | {a['fix']} | {a['break']} "
            f"| `{e['macro']:+.4f}` | `[{e['keys'][0]:+.4f}, {e['keys'][1]:+.4f}]` "
            f"| `[{e['languages'][0]:+.4f}, {e['languages'][1]:+.4f}]` | `{e['without']:+.4f}` ({e['largest']}) |"
        )
    lines.extend([
        "",
        "## 2. Principal-Parts Pilot (Latin, Polish Control, French)",
        "",
        "| Track | Bare k=0 (Base -> Cand) | Bare Δ pp [95% family CI] | All k=0..3 (Base -> Cand) | All Δ pp [95% family CI] |",
        "|---|---:|---|---:|---|",
    ])
    for name, row in pilot_data["tracks"].items():
        k0, ka = row["k0_bare"], row["all_k0_3"]
        lines.append(
            f"| {name} | {k0['base']}/{k0['n']} -> {k0['cand']}/{k0['n']} ({k0['delta']:+d}) "
            f"| `{k0['points']:+.2f}` `[{k0['ci'][0]:+.2f}, {k0['ci'][1]:+.2f}]` "
            f"| {ka['base']}/{ka['n']} -> {ka['cand']}/{ka['n']} ({ka['delta']:+d}) "
            f"| `{ka['points']:+.2f}` `[{ka['ci'][0]:+.2f}, {ka['ci'][1]:+.2f}]` |"
        )
    lines.extend([
        "",
        "## 3. High-Baseline Controls & Per-Language SIG23 Breakdown",
        "",
        "| Code | Role | Flat Base -> Cand (Δ, +fix/-brk) | System B Base -> Cand (Δ, +fix/-brk) |",
        "|---|---|---:|---:|",
    ])
    for code in codes:
        role = "CONTROL" if code in CONTROLS_SIG23 else ("target" if code in TARGETS_SIG23 else "transfer")
        fl = sig_records[code]["modes"]["flat_top1"]
        sb = sig_records[code]["modes"]["system_b"]
        lines.append(
            f"| `{code}` | {role} "
            f"| {fl['base']} -> {fl['cand']} ({fl['delta']:+d}, +{fl['fix']}/-{fl['break']}) "
            f"| {sb['base']} -> {sb['cand']} ({sb['delta']:+d}, +{sb['fix']}/-{sb['break']}) |"
        )
    md = "\n".join(lines) + "\n"
    Path("core-headroom-report.md").write_text(md)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a") as f:
            f.write(md)


if __name__ == "__main__":
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        raise SystemExit("GitHub-hosted runner required")
    cmd = sys.argv[1]
    if cmd == "plan":
        codes, _ = plan("all")
        print(json.dumps(codes))
    elif cmd == "sig23":
        measure_sig23(sys.argv[2])
    elif cmd == "pilot":
        measure_pilot()
    elif cmd == "report":
        report_all()
    else:
        raise SystemExit(f"unknown command: {cmd}")
