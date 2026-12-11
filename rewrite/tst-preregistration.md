# SIGMORPHON 2023 test set: what will be run and reported

Written before any `.tst` file has been fetched to any machine we use. Nothing below is changed after
the run; the results are appended as a separate section.

## What is run

- **Code:** one frozen commit of `main`, named in the results section, with a clean tree. It includes
  the fold-local recipe choice for the analogy gate and the stem gate's edge probe.
- **Data:** the 27 `.trn` files we already train on (their SHA-256 are in
  `rewrite/baseline-sig23-inputs.sha256`) and the 27 `.tst` files of
  `github.com/sigmorphon/2023InflectionST`, `part1/data`, fetched once, on the cloud machine that
  runs them, and hashed.
- **Command, once per language:** `cargo xtask sig23 <code> --dev <code>.tst --out <code>.tsv`.
  For the ten languages that have a hand-written spelling configuration, also once with `--generic`.
- **Once.** No language is run a second time. A run that crashes is reported as crashed and its
  language scores zero in the headline; it is not repaired and rerun.

## What is reported

- **Headline:** system B with the spelling configurations, exact match after Unicode NFC
  normalisation of both sides (what the official evaluation script does), per language and as the
  macro average over the 27 files.
- **Beside it:** B without the configurations (`--generic`); our own suffix rules (not the shared
  task's baseline); and the published test-set numbers from the shared task's overview paper
  (Table 3): non-neural baseline 69.6, neural baseline 81.6, best system (IL4) 84.3 macro, and each
  per language.
- **The comparison made:** our macro average against 84.3 and against 81.6, with the number of
  languages where we are above the best published system, and a paired sign test over the 27
  languages against IL4's and the neural baseline's per-language scores.
- **Caveats stated with the result:** ours is a symbolic system trained on the same `.trn` files only;
  the Hebrew conditions map `heb` (vocalised) and `heb_unvoc` to the paper's `hebvoc` and `heb` as
  their data shows, checked by which file has vowel points; the development set was used freely
  during development (85.12% there before the fold-local fix).

## What is not done afterwards

- No change to the SIGMORPHON harness is ever justified by, tuned on, or evaluated against `.tst`.
- The per-row outputs are kept on disk but not inspected for error analysis.
- If the result is below the published systems, it is reported the same way and in the same place.

## Results

Run once on **2026-12-10** (UTC `2026-12-11T06:59:43Z`–`07:25:54Z`, 26 min 11 s wall time, 10 jobs in
parallel on GCP Spot VM `flexion-tst`, `c3-standard-22`, deleted after download).

- **Frozen code:** `main` commit `75884bcc372e11e52ce5e30ece27ef9b829b3d2c` (clean tree, includes
  PR #125 fold-local recipe choice). Built in release mode (`cargo build --release -p xtask --bin xtask`).
- **Inputs:** all 27 `.trn` files verified against `rewrite/baseline-sig23-inputs.sha256`
  (`sha256sum -c`); all 27 `.tst` files fetched once on `flexion-tst` from
  `github.com/sigmorphon/2023InflectionST` commit `e7f1b325b76b41e9ead998e449b17ec1cf536a9c`
  (`part1/data`), 26,993 rows total (`heb.tst` has 993 rows; all other 26 have 1,000).
- **Crashes:** none (`37/37` runs exited `0`: 27 headline + 10 `--generic`).
- **Scoring:** Unicode NFC exact match over every row (empty answer counted wrong), verified to
  match `xtask`'s own printed tallies on all 37/37 runs.

### Summary

| System | Macro avg (27 langs) | Micro (26,993 rows) | Δ vs IL4 (84.3) | Δ vs Neural (81.6) |
|---|---:|---:|---:|---:|
| **B (headline, with configs)** | **84.43%** | 22,791 (84.43%) | **+0.13 pp** | **+2.83 pp** |
| B (`--generic`, no configs) | 84.46% | 22,799 (84.46%) | +0.16 pp | +2.86 pp |
| Suffix rules (ours) | 68.46% | 18,482 (68.47%) | −15.84 pp | −13.14 pp |
| Published IL4 (Table 3) | 84.3% (84.27% mean) | — | 0.00 | +2.7 pp |
| Published neural baseline (Table 3) | 81.6% (81.61% mean) | — | −2.7 pp | 0.00 |
| Published non-neural baseline (Table 3) | 69.6% (69.60% mean) | — | −14.7 pp | −12.0 pp |

### Pre-registered comparisons (headline B over the 27 languages)

- **Against IL4 (best published system, 84.3% macro):** headline B scores **84.43%** (+0.13 pp vs
  published 84.3; +0.16 pp vs 84.27 unrounded mean of Table 3). B is above IL4 on **18 of 27
  languages** (18 wins, 0 ties, 9 losses; exact two-sided paired sign test **$p = 0.1221$** — not
  statistically significant at $\alpha = 0.05$).
- **Against the neural baseline (81.6% macro):** headline B scores **+2.83 pp** higher (+2.82 pp vs
  81.61 unrounded mean). B is above the neural baseline on **16 of 27 languages** (16 wins, 0 ties,
  11 losses; exact two-sided paired sign test **$p = 0.4421$** — not statistically significant at
  $\alpha = 0.05$).
- **Spelling configurations (the 10 configured languages, B vs `--generic`):** 6 languages are
  unchanged (`deu`, `eng`, `fin`, `san`, `spa`, `tur`), 2 improve (`ita` +13 rows / +1.30 pp, `rus`
  +2 / +0.20 pp), and 2 drop (`fra` −15 / −1.50 pp, `grc` −8 / −0.80 pp), for a net −8 rows
  (−0.03 pp macro). `B --generic` has the same 18–9 win count vs IL4 ($p = 0.1221$) and 16–11 vs
  the neural baseline ($p = 0.4421$).

### Per-language scores (%)

Published baselines and IL4 are from Table 3 of the SIGMORPHON–UniMorph 2023 Shared Task 0 overview
paper (`2023.sigmorphon-1.13`, p. 121). `B_gen` equals `B` on the 17 unconfigured languages.

| Code | Paper | Rows | B | B (`--generic`) | Suffix rules (ours) | Non-neural base | Neural base | IL4 | B − IL4 | B − Neural |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `afb` | `afb` | 1000 | 77.70 | 77.70 | 30.40 | 30.8 | 80.1 | 84.6 | −6.90 | −2.40 |
| `amh` | `amh` | 1000 | 89.00 | 89.00 | 65.40 | 65.4 | 82.2 | 88.6 | +0.40 | +6.80 |
| `arz` | `arz` | 1000 | 88.20 | 88.20 | 77.70 | 77.9 | 89.6 | 88.7 | −0.50 | −1.40 |
| `bel` | `bel` | 1000 | 74.30 | 74.30 | 68.10 | 68.1 | 74.5 | 72.9 | +1.40 | −0.20 |
| `dan` | `dan` | 1000 | 88.60 | 88.60 | 89.50 | 89.5 | 88.8 | 87.5 | +1.10 | −0.20 |
| `deu` | `deu` | 1000 | 85.90 | 85.90 | 79.80 | 79.8 | 83.7 | 79.7 | +6.20 | +2.20 |
| `eng` | `eng` | 1000 | 97.50 | 97.50 | 96.60 | 96.6 | 95.1 | 95.0 | +2.50 | +2.40 |
| `fin` | `fin` | 1000 | 84.30 | 84.30 | 80.80 | 80.8 | 85.4 | 86.1 | −1.80 | −1.10 |
| `fra` | `fra` | 1000 | 80.20 | 81.70 | 77.70 | 77.7 | 73.3 | 72.9 | +7.30 | +6.90 |
| `grc` | `grc` | 1000 | 54.20 | 55.00 | 52.60 | 52.6 | 54.0 | 56.0 | −1.80 | +0.20 |
| `heb` | `hebvoc` | 993 | 79.96 | 79.96 | 30.92 | 30.9 | 92.0 | 91.0 | −11.04 | −12.04 |
| `heb_unvoc` | `heb` | 1000 | 83.30 | 83.30 | 64.50 | 64.5 | 83.2 | 83.6 | −0.30 | +0.10 |
| `hun` | `hun` | 1000 | 85.10 | 85.10 | 74.70 | 74.7 | 80.5 | 85.0 | +0.10 | +4.60 |
| `hye` | `hye` | 1000 | 96.70 | 96.70 | 86.30 | 86.3 | 91.0 | 94.3 | +2.40 | +5.70 |
| `ita` | `ita` | 1000 | 97.20 | 95.90 | 75.00 | 75.0 | 94.1 | 92.2 | +5.00 | +3.10 |
| `jap` | `jap` | 1000 | 99.40 | 99.40 | 64.10 | 64.1 | 26.3 | 94.9 | +4.50 | +73.10 |
| `kat` | `kat` | 1000 | 84.20 | 84.20 | 82.00 | 82.0 | 84.5 | 82.9 | +1.30 | −0.30 |
| `klr` | `klr` | 1000 | 89.90 | 89.90 | 52.80 | 54.5 | 99.5 | 99.4 | −9.50 | −9.60 |
| `mkd` | `mkd` | 1000 | 94.60 | 94.60 | 91.60 | 91.6 | 93.8 | 92.4 | +2.20 | +0.80 |
| `nav` | `nav` | 1000 | 50.00 | 50.00 | 9.80 | 35.8 | 52.1 | 55.6 | −5.60 | −2.10 |
| `rus` | `rus` | 1000 | 92.10 | 91.90 | 86.00 | 86.0 | 90.5 | 85.5 | +6.60 | +1.60 |
| `san` | `san` | 1000 | 72.70 | 72.70 | 62.20 | 62.2 | 66.3 | 65.9 | +6.80 | +6.40 |
| `sme` | `sme` | 1000 | 56.10 | 56.10 | 56.00 | 56.0 | 74.8 | 67.3 | −11.20 | −18.70 |
| `spa` | `spa` | 1000 | 94.60 | 94.60 | 87.80 | 87.8 | 93.6 | 93.1 | +1.50 | +1.00 |
| `sqi` | `sqi` | 1000 | 92.80 | 92.80 | 83.20 | 83.4 | 85.9 | 91.6 | +1.20 | +6.90 |
| `swa` | `swa` | 1000 | 98.50 | 98.50 | 58.30 | 60.5 | 93.7 | 96.6 | +1.90 | +4.80 |
| `tur` | `tur` | 1000 | 92.60 | 92.60 | 64.60 | 64.6 | 95.0 | 92.0 | +0.60 | −2.40 |
| **macro** | — | **26993** | **84.43** | **84.46** | **68.46** | **69.6** | **81.6** | **84.3** | **+0.13** | **+2.83** |

### Caveats

- Ours is a symbolic system trained on the same `.trn` files only.
- The Hebrew mapping was verified directly on the fetched test files: `heb.tst` contains 7,778
  Hebrew vowel-point characters (`U+0591..U+05C7`, 993 rows) and maps to Table 3's `hebvoc`;
  `heb_unvoc.tst` contains 0 vowel-point characters (1,000 rows) and maps to Table 3's `heb`. As an
  additional consistency check, our unreversed suffix rules match Table 3's non-neural baseline to
  the tenth on all 21 suffixing languages (including `heb` 30.92 vs 30.9 and `heb_unvoc` 64.50 vs
  64.5).
- The development set was used freely during development (85.12% before PR #125; 85.10%, 22,978 /
  27,000, on `75884bcc`).
- The per-row `.tsv` outputs and logs are kept on disk
  (`/home/gsc/.cache/flexion-rewrite/tst-results/tst-out/`) and were not inspected for error
  analysis.

### SHA-256 of the 27 fetched `.tst` files

```text
946884bbf585d13a372f5e3b51e8d4ca24fc7a6b7c376908ccad35b5fefa0eeb  afb.tst
eeaa8ae28bb4d4579c68edc27c25e9d9a1ad186d797cf16c1d87fcceacd2bbda  amh.tst
8c62ba89f5b70e5efa5a91dab18fdcd1f6af154044ca27f27b0ac6a13e4678b0  arz.tst
c13936e24e30e2f2a7832f5da962253384d44b2b861c2cfb90dd6fcfd8195de8  bel.tst
494992906fb7f07411428842d44356e2b2295004fdb532b8f1d09f2d3c67f1fb  dan.tst
5f6d0471fde913316e719f830591bf4905fd1c4ada17d3283ed82a71d2fba69d  deu.tst
c56e1fda1806b0d044e6eea54652367fb9a2c517cac3dec522f940e54033f858  eng.tst
ad1977ef3cd00606b37e03384a2fef7a959ef80a5879a5a2f1714e63af7eb9fb  fin.tst
702ddb812ca6b8cb230a8bb35f177ee187fc813048481ea7852751d796a7d8e1  fra.tst
d967443b761df5d79108bb5fa72faea1c784f57f06dbf304810adda07e06c24e  grc.tst
a59ed36c80e9bfa97af51273796c461c4bd824f351cf68e0f2c74dc998f83fa7  heb.tst
2a574b16ba626ede883e7fb18e36c20749840265648f316a44c1a1685ef49ab0  heb_unvoc.tst
a12811f767b997febf6bb2a42ca08b308cf1b250a3e40fc519f0427580c68309  hun.tst
0a864e9160b33fe9fe63993f70b48220c9876ce2c6cfe14d377693a3152ba220  hye.tst
97b222f76717f40f149839eddbf00759d7657a6e646ebe09695581d88aec5838d  ita.tst
c1b62489fb2d47eda623b6b8001077e5bb8f754981d6892f438aa5645546db3a  jap.tst
c086e402d2d6a1df50ef9ce427283f777ea64779b3a4edfe6772e3ed090df6f2  kat.tst
7ff1cd6ae8465b0ff21d1f7b9a83bf8ee2b301fe423830c5c8bc6c3ce79edc0a  klr.tst
4f26f52e306e1e8db48deae4cebe5971df3841cbf325586890a129b01fbfbc0c  mkd.tst
437f99a62d3340c1d7fd79162702147c2c9667c95f7f7080d3bcca717f0127b0  nav.tst
26590af3dc8c98ac098101929a45d2e9997587f0f5dcd677795e098a95577d1d  rus.tst
e1dc48af684339d7ba4b6040f08013cde889b718ff16a1caaf648d34779a77c9  san.tst
6f6a32ef89839ed22c0d51e144e5a32bb00236d8172a8462ddbd6a9eb6b045d5  sme.tst
4de04d0b29bb4f61bce7cb5d96c9c20205d5e7cd1ebe5f8e84187e2f0b824b8e  spa.tst
9f20f62cf1e33ae8c4ff0e57a8a15d3b686ea8dbd9c4df63aba93c0d1f555959  sqi.tst
110b976a147dfc27b6402d262e1113a44a4cd648d37537f5d6b0614e382b85e3  swa.tst
7efbb6b2a1d5dd70dc90bba5f30e9c202bb8d187f82309e750e82cf11fab5c00  tur.tst
```
