# flexion 80+ Campaign Log

Tracking every hypothesis (kept and killed) with pre-registered keep/kill bars, spike measurements,
fresh-holdout transfer, and PR links.

| ID | Track | Hypothesis | Keep bar | Spike result | Verdict | PR / Commit |
|---|---|---|---|---|---|---|
| A1 | A | Accent-consistent restoration (`Prosody::accent` filter in `restorations` + `marks::check`/`roots`) | ≥ +1.0 pp Greek noun or verb on fold 2, positive on fold 3, 0 regression elsewhere, ≤ 180 non-test LOC | *in flight* | pending | — |
| B1 | B | Reversible NFD carrier/mark (base + `Mn`) grapheme-aware transducer (5-fold CV gated) | ≥ +40 net rows across `heb`/`afb`/`grc`/`klr`/`nav` on `.dev`, ≥ 60% transfer on fresh `val10`, no language drop > 3 rows across 27 `.dev` | *in flight* | pending | — |
| B2-probe | B | Deep error & candidate-union oracle probe on `sme`/`klr`/`nav`/`bel`/`san` | Diagnostic only — guide exact design of B2 & B3 | *in flight* | pending | — |
