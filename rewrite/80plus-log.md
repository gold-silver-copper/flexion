# flexion 80+ Campaign Log

Tracking every hypothesis (kept and killed) with pre-registered keep/kill bars, spike measurements,
fresh-holdout transfer, and PR links.

| ID | Track | Hypothesis | Keep bar | Spike result | Verdict | PR / Commit |
|---|---|---|---|---|---|---|
| A1 | A | Accent-consistent restoration (`Prosody::accent` filter in `restorations`) | ≥ +1.0 pp Greek noun or verb on fold 2, positive on fold 3, 0 regression elsewhere, ≤ 180 non-test LOC | Greek noun +0.27 pp f2 / +0.58 pp f3; proper_noun +0.20 / +0.50; adj/verb 0.00; Latin 0.00; +65 non-test LOC | **PARKED** (missed +1.0 pp solo bar; kept on `exp-a1-accent` as clean bugfix to pair with A2/A3) | `exp-a1-accent` (`2313e618`) |
| B1 | B | Reversible NFD carrier/mark-aware bidirectional perceptron transducer + fold-local repair (5-fold CV gated) | ≥ +40 net rows across `heb`/`afb`/`grc`/`klr`/`nav` on `.dev`, ≥ 60% transfer on fresh `val10`, no drop > 3 rows across 27 `.dev` | 5-lang `.dev` +50 (`heb` **790→841, +51**); `val10` +36 (71% transfer: `afb` +23, `heb` +13); 27-lang `.dev` **22,978→23,053 (+75 net**: `heb` +51, `arz` +16, `sme` +7, `mkd` +5, `rus` +1, `bel` −3, `afb` −1, `spa` −1); 0 drops > 3 | **KEPT & MERGED** | PR #126 (`8eebecc9`) |
| B2-probe | B | Deep non-`Mn` error anatomy & candidate-union oracle on `sme`/`klr`/`nav`/`bel`/`san` | Diagnostic only — guide exact design of B2 & B3 | Found `sme N` (49.6%) skipped by `CopySeeded => false` in `is_eligible`; ruled out Navajo prefix MAP & Khaling `NEG×ABS` product; sized Sami gradation + Bel top-3/multiword future | **DONE** | `reports/b2-probe.md` |
| B2 | B | Hard-threshold stem-span/grade-class layer in `crates/flexion-learn/src/factor.rs` | ≥ +35 net rows across `sme`/`san`/`nav`/`bel`/`klr` on `.dev`, ≥ 60% transfer on `val10` | 3,495/5,000 (+0) across two clean iterations; anchored rules lost 5–10 rows to Hulden on `sme` holdouts | **KILLED** | worktree deleted |
| A2 | A | Embedded & shorter lexical roots for vowel-length marks (`marks.rs` + `grammar.rs`) | ≥ +1.5 pp Latin noun or verb (or ≥ +1.0 pp both) fold 2, confirmed fold 3, 0 regression | *in flight* (`claude-fable-5-2`) | pending | — |
| A4 | A | Cross-POS relatives as a 5-fold MDL-gated class cue (`choice.rs` + `choose.rs`) | D6 gate (≥20% cov, ≥+1.0 pp LOO); ≥ +1.5 pp Latin/Greek verb fold 2, confirmed fold 3 | *in flight* (`gemini-4-neon-high`) | pending | — |
| B3 | B | Transducer `CopySeeded` eligibility + multi-char span edit ops + flat top-k / transducer candidate-union reranker (`transducer.rs` + `sig23.rs`) | ≥ +40 net rows across `sme`/`bel`/`klr`/`nav`/`san` on `.dev` over `8eebecc9`, ≥ 60% transfer on `val10`, no drop > 3 rows across 27 `.dev` | *launching* (`gpt-6.2-sol`) | pending | — |
