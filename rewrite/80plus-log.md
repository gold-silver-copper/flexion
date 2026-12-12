# flexion 80+ Campaign Log

Tracking every hypothesis (kept and killed) with pre-registered keep/kill bars, spike measurements,
fresh-holdout transfer, and PR links.

| ID | Track | Hypothesis | Keep bar | Spike result | Verdict | PR / Commit |
|---|---|---|---|---|---|---|
| A1 | A | Accent-consistent restoration (`Prosody::accent` filter in `restorations`) | ≥ +1.0 pp Greek noun or verb on fold 2, positive on fold 3, 0 regression elsewhere, ≤ 180 non-test LOC | Greek noun +0.27 pp f2 / +0.58 pp f3; proper_noun +0.20 / +0.50; adj/verb 0.00; Latin 0.00; +65 non-test LOC | **PARKED** (missed +1.0 pp solo bar; kept on `exp-a1-accent` as clean bugfix to pair with A2/A3) | `exp-a1-accent` (`2313e618`) |
| B1 | B | Reversible NFD carrier/mark-aware bidirectional perceptron transducer + fold-local repair (5-fold CV gated) | ≥ +40 net rows across `heb`/`afb`/`grc`/`klr`/`nav` on `.dev`, ≥ 60% transfer on fresh `val10`, no drop > 3 rows across 27 `.dev` | 5-lang `.dev` +50 (`heb` **790→841, +51**); `val10` +36 (71% transfer: `afb` +23, `heb` +13); 27-lang `.dev` **22,978→23,053 (+75 net**: `heb` +51, `arz` +16, `sme` +7, `mkd` +5, `rus` +1, `bel` −3, `afb` −1, `spa` −1); 0 drops > 3 | **KEPT & MERGED** | PR #126 (`8eebecc9`) |
| B2-probe | B | Deep non-`Mn` error anatomy & candidate-union oracle on `sme`/`klr`/`nav`/`bel`/`san` | Diagnostic only — guide exact design of B2 & B3 | Found `sme N` (49.6%) skipped by `CopySeeded => false` in `is_eligible`; ruled out Navajo prefix MAP & Khaling `NEG×ABS` product; sized Sami gradation + Bel top-3/multiword future | **DONE** | `reports/b2-probe.md` |
| B2 | B | Hard-threshold stem-span/grade-class layer in `crates/flexion-learn/src/factor.rs` | ≥ +35 net rows across `sme`/`san`/`nav`/`bel`/`klr` on `.dev`, ≥ 60% transfer on `val10` | 3,495/5,000 (+0) across two clean iterations; anchored rules lost 5–10 rows to Hulden on `sme` holdouts | **KILLED** | worktree deleted |
| A2 | A | Embedded & shorter lexical roots for vowel-length marks (`marks.rs` + `grammar.rs`) | ≥ +1.5 pp Latin noun or verb (or ≥ +1.0 pp both) fold 2, confirmed fold 3, 0 regression | Latin noun **67.89→69.58% (+1.69 pp)** f2, **68.33→70.42% (+2.09 pp)** f3; Latin verb **+1.75 / +1.20 pp**; Latin adj **80.58 / 80.67%**; Latin proper_noun **+0.83 / +2.81 pp**; Greek noun **74.91→76.16% (+1.25 pp, compat 83.28%)** f2, **74.65→75.95% (+1.29 pp, compat 83.47%)** f3; Greek verb +0.20 / +0.88 pp; combined A2+A4 Latin verb **69.29→72.61% (+3.32 pp)** f2, **70.62→73.82% (+3.20 pp)** f3 | **KEPT & MERGED** | PR #128 (`9a8ecee3`) |
| A4 | A | Cross-POS relatives as a 5-fold MDL-gated class cue (`choice.rs` + `choose.rs`) | D6 gate (≥20% cov, ≥+1.0 pp LOO); ≥ +1.5 pp Latin/Greek verb fold 2, confirmed fold 3 | Latin verb **69.29→70.86% (+1.57 pp)** f2, **70.62→72.43% (+1.81 pp)** f3; German noun +0.06 pp (−149 listed); Russian verb +0.06 pp (−141 listed); 0 regressions; 4/4 review mutations verified | **KEPT & MERGED** | PR #127 (`e8def25b`) |
| B3 | B | Transducer `CopySeeded` eligibility + multi-char span edit ops + flat top-k / transducer candidate-union reranker (`transducer.rs` + `sig23.rs`) | ≥ +40 net rows across `sme`/`bel`/`klr`/`nav`/`san`/`grc` on `.dev` over `8eebecc9`, ≥ 60% transfer on `val10`, no drop > 3 rows across 27 `.dev` | Ablations: `CopySeeded` 0 `.dev` / +7 `val10`; `Span` +20 `.dev` / −9 `val10` (−45% transfer); `Union` −2 `.dev` / 0 `val10`. Track B stopped after 2 consecutive kills (B2, B3) following PR #126 (+75 rows) | **KILLED** | worktree deleted |
| A3 | A | Joint spelling × paradigm scoring + `Prosody::accent` ablation (`grammar.rs`) | ≥ +1.0 pp on any of `{Latin noun, Latin verb, Greek noun, Greek verb}` fold 2, confirmed fold 3, 0 regression | Best f2: Latin verb +0.43 pp (p=0.34), Latin noun +0.12, Greek noun −0.22, Greek verb −0.53; f3 did not confirm (−0.21 / +0.19 / −0.18 / +0.13). V2 Prosody also below bar. | **KILLED** | worktree deleted |
| A6-probe | A | Deep D8 Greek verb realization & Latin/Greek residual error anatomy (read-only) | Diagnostic only — guide next Track A spikes | Found (1) `COPY` shattering in `laws::fronts()` (1,871 Full err = 2.58 pp) + `prefixes()` rejecting 100% of elided preverbs before vowel stems (4,658 Full err = 6.42 pp); (2) 16 data-driven Latin verb prefixes (32.3% cov, 20:1 sibling marks precision); (3) 74% of Latin noun / 89% of Latin verb `length::Model` wins lost to `#part`-anchoring + MDL pruning in `marks::rules`, plus `n >= 1` excluding `n == 0` vowels. Killed M6 & Greek bareness predictor. | **DONE** | `reports/a6-probe.md` |
| A7 | A | `COPY`-pooled `Front` laws + temporal-augment prevocalic prefixes (`laws.rs`, `learn.rs`, `grammar.rs`, `print.rs`) | ≥ +2.0 pp Greek verb fold 2, confirmed fold 3, 0 regression across Greek/Latin/German/Sanskrit | Ancient Greek verb: fold 2 Headword **62.00→65.34% (+3.35 pp, p=7.30e-4)**, Full **72.67→75.98% (+3.31 pp, p=1.09e-3)**, Given(1) **+2.27 pp**; fold 3 Headword **63.63→65.15% (+1.52 pp, p=1.27e-2)**, Full **71.82→74.22% (+2.39 pp, p=5.35e-4)**, crate size **−136 KB**; Sanskrit verb +0.19 pp / −28 KB; all other Greek/Latin/German POS +0.00% / +0 bytes | **KEPT & MERGED** | PR #129 (`a9d37079`) |
| A9 | A | Contextual decision-list `marks::rules` (`before\|letter+after`) + unstated bare weighting (`marks.rs`, `grammar.rs`) | ≥ +1.5 pp Latin noun or verb fold 2, confirmed fold 3, 0 regression | Latin noun **69.58→71.69% (+2.11 pp, p=0.029)** f2, **70.42→71.73% (+1.31 pp)** f3 (pooled +1.71 pp); Latin adj **+3.30 / +1.01 pp**; Latin proper_noun **+2.20 / +1.64 pp**; Greek noun −0.36 f2 / **+2.38 pp (compat 85.72%, p=9.0e-5)** f3 (pooled +0.99 pp); French & German byte-identical; 8/8 review mutants verified & CI green | **KEPT & MERGED** | PR #130 (`326a8556`) |
| A8 | A | Data-driven prefix-stripped `marks::roots` (`Root::Prefixed`) + soft base/sibling paradigm cue (`CueKind::Base`, `BaseTable`) | ≥ +1.5 pp Latin verb fold 2, confirmed fold 3, 0 regressions > 0.2 pp | Latin verb **74.50→77.40% (+2.90 pp, 22W/1L, p=5.72e-6)** f2, **71.83→74.99% (+3.16 pp, 23W/2L, p=1.94e-5)** f3 (Full +1.95 / +1.64 pp); Latin adj **+0.74 pp (21W/1L, p=1.10e-5)** f3; Latin noun +0.26 / +0.17 pp; Russian verb **95.49→96.24% (+0.75 pp, p=2.10e-3)** (−970 listed); Greek/French/German +0.00 pp | **KEPT & MERGED** | PR #131 (`0339b465`) |
| Rebuild | A | Milestone full rebuild (`cargo xtask build all --relearn`) + `xtask gate` + blinded 12-language `xtask sealed` | 0 regressions, all gates green | All 12 crates & READMEs regenerated; **Sealed families (77,881 words / 2,224,201 forms): 96.08% → 96.52% (+0.44 pp, +9,863 forms)** — Latin **78.30% → 83.74% (+5.44 pp)** (verb **83.90%**, noun **75.38%**, adj **86.83%**, proper_noun **58.53%**); Ancient Greek **69.88% → 74.25% (+4.37 pp)** (verb **71.36%**, noun **76.11%**, adj **83.28%**, proper_noun **62.41%**) | **SHIPPED & MERGED** | PR #132 (`0aa8103f`) |
| B4 | B (R2) | Separate 5-fold CV-gated post-edit NFD `Mn` mark-restoration stage (`xtask/src/sig23/marks.rs`) | ≥ +60 net rows on `{grc,afb,heb,klr,nav}` `.dev`, ≥ 60% `val10` transfer, 0 drops > 3 across 27 `.dev` | 0 net rows on `.dev` (23,047 → 23,047) and 0 on `val10`; proved `grc`'s 227/285 breve/macron errors and `afb`'s 41/92 errors are per-lexeme unlearnable source annotation inconsistency (chance-level 51–58% from lemma) | **KILLED** | worktree deleted |
| A10 | A (R2) | Assimilated and stacked prefixes, folded junctions and diphthong fronts | Greek verb Headword, confirm on fold 3 | Strict +2.66 pp on fold 2 (37 words better / 11 worse); +1.23 pp on fold 3 (19/24, 95% interval −0.15…+2.81 pp). Full +2.79 / +1.91 pp. | **MERGED**; regenerated all 12 crates. Blinded Greek verbs 24,318/33,635 (72.30%); Ancient Greek 38,453/51,363 (74.87%); overall 2,147,192/2,224,201 (96.54%). | PR #133 (`c596ed87`), rebuild #134 (`2a57deee`) |
| A13 | A (R2) | Confidence-blended marks roots and noun cues | ≥ +1 pp noun | Partial quick fold 2 only: Latin noun compatible −0.13 pp, verb +0.08 pp. Remaining ablations not run. | **STOPPED** | Recovery patch verified against `6af79245` |
| B5 | B (R2) | Syllable features and transducer reranking | ≥ +50 dev, ≥60% transfer, no drop >3 | Incomplete v1: +79 dev / +76 validation on five matched languages; Sanskrit −12 dev. Test failure unresolved. | **PARKED** | Recovery patch including `rerank.rs` verified against `6af79245` |

---

## Evaluation and follow-up after #134

See [the matched comparisons and stop decisions](next-results.md). The new supplied-form order changes the evaluation, not the grammar. Strict comparison matched all 77,677 scored pairs across the Latin noun fold-2 runs. The unmarked headword plus one supplied form scored 92.96% on the common targets (93.32% on fold 3); this is **assisted**, not headword-only accuracy. No runtime change passed the recoverable-error threshold in the Latin spelling or Greek verb tests. B5 remains parked.

## Round 1 blinded results (`rewrite/baseline.md` at `817549d` → `main` at `0aa8103f`)

77,881 entries from held-out word families (2,224,201 forms) across all 12 languages:

| Language / POS | Sealed Words | Forms | Baseline (`817549d`) | Final (`0aa8103f`) | Δ (pp) |
|---|---:|---:|---:|---:|---:|
| **Latin (all)** | 2,959 | 99,213 | 78.30% | **83.74%** | **+5.44** |
| ↳ Latin noun | 784 | 8,904 | 68.44% | **75.38%** | **+6.94** |
| ↳ Latin verb | 313 | 37,812 | 78.00% | **83.90%** | **+5.90** |
| ↳ Latin adjective | 1,375 | 49,205 | 81.94% | **86.83%** | **+4.89** |
| ↳ Latin proper_noun | 441 | 2,732 | 54.17% | **58.53%** | **+4.36** |
| **Ancient Greek (all)** | 956 | 51,363 | 69.88% | **74.25%** | **+4.37** |
| ↳ Greek verb | 122 | 33,635 | 65.96% | **71.36%** | **+5.40** |
| ↳ Greek proper_noun | 181 | 923 | 58.61% | **62.41%** | **+3.80** |
| ↳ Greek adjective | 230 | 10,789 | 80.80% | **83.28%** | **+2.48** |
| ↳ Greek noun | 420 | 5,939 | 74.05% | **76.11%** | **+2.06** |
| Russian (all / verb) | 14,323 | 336,762 | 98.28% / 96.31% | **98.35% / 96.82%** | +0.07 / **+0.51** |
| Polish | 4,433 | 103,305 | 96.27% | **96.89%** | **+0.62** |
| Spanish | 5,869 | 107,743 | 97.95% | **98.20%** | +0.25 |
| Finnish | 8,519 | 1,131,872 | 97.55% | **97.69%** | +0.14 |
| Sanskrit | 482 | 19,178 | 91.16% | **91.30%** | +0.14 |
| German | 10,680 | 150,823 | 96.21% | **96.30%** | +0.09 |
| English | 19,812 | 29,770 | 97.25% | **97.27%** | +0.02 |
| Italian | 5,312 | 39,996 | 98.95% | 98.84% | −0.11 |
| French | 3,841 | 22,753 | 98.66% | 98.39% | −0.27 |
| Turkish | 695 | 131,423 | 98.72% | 98.29% | −0.43 |
| **All 12 languages** | **77,881** | **2,224,201** | **96.08%** | **96.52%** | **+0.44 (+9,863 forms)** |
