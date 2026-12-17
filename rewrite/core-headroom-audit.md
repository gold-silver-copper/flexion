# Track 3 · Core Headroom Audit Ledger & Nominated Primitive

Read-only audit of uncommitted main-checkout state (`4fe51a99`) and the three pre-existing worktrees (`a10-greek-verbs`, `a13-noun-roots`, `b5-decomposed-transducer`), followed by the nomination and hosted GitHub Actions evaluation of one shared, language-agnostic ranking primitive in `crates/flexion-learn`.

## 1. Ledger of Pre-Existing Work (Preserved Untouched)

### Main checkout (`4fe51a99`, uncommitted)
- **`xtask/src/research{,.rs,/screen.rs,/replay.rs,/screen/census*}` + `tools/observability/census.py` + `rewrite/linguistic-failure-census-results.md`**: Guarded verb-failure census across Greek, Latin, Turkish, Sanskrit, and Finnish (~180k targets/phase). Proved headword-only frequency selection loses everywhere (Latin −2.14, Greek −3.53, Turkish −0.30 pp), one adaptive Latin form recovers +13.49 pp [8.74, 18.52], and error localization works (~2× concentration) while competitor reranking does not. Uncommitted, requires pinned Kaikki extracts unavailable on Actions.
- **`rewrite/sig23-*.md`**: Records run `49360938881` rejecting 5-fit stability on full and reduced fits and retaining the two-witness model (23,686/27,000).
- **`docs/research.md`, `rewrite/executive-summary.md`, `prompts/*`, `research-papers/`**: Research notes and prompts.

### Pre-existing worktrees (all rooted at `6af79245`)

| Worktree | State | Hypothesis | Verified Disposition |
|---|---|---|---|
| `a10-greek-verbs` | Clean (`b48fe7d1`, `6fa66362`) | Assimilated/stacked prefixes, folded junctions, diphthong fronts | **Already merged in #133 (`c596ed87`)** (+2.66 / +1.23 pp Greek verbs; 72.30% blinded). Do not redo. |
| `a13-noun-roots` | Uncommitted (7 files, +559/−174) | Fitted per-POS/per-root-kind `root_odds` in `flexion::Marks` | **Dead/stopped** (Latin noun −0.13 pp, verb +0.08 pp). Do not redo. |
| `b5-decomposed-transducer` | Uncommitted `transducer.rs` (+393) & `rerank.rs` (493 LOC) | SIG23 transducer syllable features + cross-fitted beam reranker | **Parked** (+79 dev / +76 val across 5 langs, Sanskrit −12, unresolved test failure & missing split provenance). Handoff says no restart. |

### Closed hypotheses never to repeat
- A1 accent filter, A3 joint spelling×paradigm scoring, B2 stem-span layer, B3 span edits / candidate-union reranking, B4 SIG23 mark restoration (per-lexeme, 51–58% from lemma).
- Greek prefix/sound-law suppression (−10.65 / −7.61 pp) and single-rule suppression (≤132 cells, `next-results.md` §D).
- Calibration cross-fitting (Brier slightly worse, 0 top-1 change), bare flexion-vs-suffix arbitration (no gain), depth penalty, and selective direct-pattern arm.
- Already implemented in `main`: mapped reduplicant copies (`Change::Copy`) and same-form probability summation (`grammar.rs:3197`).

## 2. Headroom Decomposition

- **Missing headword marks (lexical):** accounts for most of the Latin/Greek top-1 vs any-candidate gap (e.g. Latin noun 74.03% bare vs 92.38% full-lemma vs 94.66% any-candidate).
- **Given-lemma candidate ranking:** ~7.8 pp on Latin verbs (88.58% → 96.41%) and ~4–5 pp on Russian/German/Polish nouns (93.6–94.8% → 98.9–99.4%).
- **Missing candidates:** 63% of Greek verb errors (no learnable cue found in §D).

## 3. Nominated Shared Primitive: Cross-Validated Backoff Smoothing (`choose::select_smoothing`)

- **Mechanism:** `Grammar.smoothing` (`choose::Settings::default().smoothing = 2.0`) controls absolute-discount backoff from specific endings to shorter rules everywhere (`Choice::read`, `marks`, `relations`, `accent`, `compound`). Unlike sharpness/trust (post-hoc probability rescalings that preserve ranking), `smoothing` directly alters top-1 candidate ranking and has **never been fitted**.
- **Design (`crates/flexion-learn/src/choose.rs` + `learn.rs`):** 5-fold word-hash CV (exact word bytes, not family clusters; matching `select_cues`) over `{0.5, 1.0, 2.0, 4.0, 8.0}` on paradigm `Choice` rules learned at 2.0. Adopts a non-default smoothing **only if** it minimizes total held-out NLL bits, beats `2.0` in **≥4 of 5 folds**, strictly reduces total NLL, and passes the one-sided paired McNemar test (`p <= 0.05`, used as a heuristic selection gate rather than a multiplicity-calibrated p-value) on deduplicated words; skips POS with `< 40` examples. Selected smoothing flows into `paradigm_choice` (rules, cues, exceptions), `accent`, unconfigured `marks`, `listed`, `grammar.smoothing`, `derive`, and `irregular` (compounds and relations are fitted earlier at default smoothing, and caller-supplied marks are cloned). Zero `crates/flexion` changes, zero language switches.
- **Explicit predictions:**
  - *Primary beneficiary:* given-lemma class/stem ranking on Latin (`LatInfLexi`) and multi-class inflectional languages (`rus`, `deu`, `bel`, `grc`, `san`).
  - *Transfer case:* structurally distinct agglutinative/non-Indo-European SIG23 languages (`hun`, `swa`, `nav`, `kat`, `klr`).
  - *High-baseline regression controls:* `eng`, `ita`, `fin`, `tur` (SIG23) and `PoliMorf` (pilot). Conservative 4/5-fold + McNemar gate should keep default `2.0` where already near-optimal.

## 4. Hosted GitHub Actions Evaluation Gate (`.github/workflows/core-headroom.yml`)

Matched `xtask-base` (`2dd471b5`) vs `xtask-cand` (`HEAD`) on public `ubuntu-latest` runners using **only authorized pinned inputs**:
1. **Principal-parts pilot (`LatInfLexi`, `PoliMorf`, `Vlexique`, `Vlexique-phon`)**: paired `flexion` top-1 fixes/breaks and whole-family 95% bootstrap CIs across `k=0..3` clues.
2. **SIG23 (all 27 languages, 54 pinned files in `rewrite/baseline-sig23-inputs.sha256`)**: paired fixes/breaks and whole-key 95% bootstrap CIs on BOTH pure `flexion::Grammar` (`flat[0]`) and full System B (`answer`), with explicit adversarial check on `eng`, `ita`, `fin`, `tur`, and `PoliMorf`.

**Merge rule:** Keep `crates/flexion-learn` code **only if** verified gains clear regressions with positive aggregate CI and zero high-baseline control regression; otherwise revert `crates/flexion-learn` and merge the verified negative result and audit ledger cleanly.

## 5. Verified Hosted Actions Result: **`REVERT`** (Closed Negative Result)

- **Hosted Actions run:** [49997907439](https://github.com/gold-silver-copper/flexion/actions/runs/49997907439) (all 30/30 jobs succeeded: `build`, `pilot`, all 27/27 SIG23 languages, `report`; candidate `0b6fbbc46ca2` vs matched base `2dd471b57df8`)
- **Artifact:** `core-headroom-report-0b6fbbc46ca2262efdaa8e518ae74b0693ea1f3c-1` (`core-headroom-report.json`, `core-headroom-report.md`)
- **CI run on prototype:** [49997914228](https://github.com/gold-silver-copper/flexion/actions/runs/49997914228) (6/6 passed)

### Aggregate SIG23 (27 Pinned Languages, 27,000 Dev Rows)

| Mode | Base | Cand | Delta | Fix | Break | Macro pp | 95% Key CI | 95% Lang CI |
|---|---:|---:|---:|---:|---:|---:|---|---|
| `flat_top1` | 19,528 | 19,528 | `+0` | 2 | 2 | `+0.0000` | `[-0.0222, +0.0223]` | `[+0.0000, +0.0000]` |
| `system_b` | 23,047 | 23,047 | `+0` | 2 | 2 | `+0.0000` | `[-0.0222, +0.0223]` | `[+0.0000, +0.0000]` |

### Principal-Parts Pilot (4 Pinned Tracks)

| Track | Bare `k=0` (Base → Cand) | All `k=0..3` (Base → Cand) |
|---|---:|---:|
| `Vlexique` | 448/480 → 448/480 (`+0`) | 1837/1920 → 1837/1920 (`+0`) |
| `Vlexique-phon` | 409/480 → 409/480 (`+0`) | 1787/1920 → 1787/1920 (`+0`) |
| `LatInfLexi` | 432/480 → 432/480 (`+0`) | 1825/1920 → 1825/1920 (`+0`) |
| `PoliMorf` (control) | 445/480 → 445/480 (`+0`) | 1854/1920 → 1854/1920 (`+0`) |

### Per-Language Disposition
- **High-baseline controls (`eng`, `ita`, `fin`, `tur`, `PoliMorf`):** `+0 / -0` across all five.
- **Target languages (`rus`, `deu`, `bel`, `grc`, `san`, `fra`, `spa`, `LatInfLexi`):** `+0 / -0` across all eight.
- **Only activation across all 31 evaluations:** `dan` (`851 → 851` flat, `878 → 878` System B; `+2` fixes, `-2` breaks, `+0` net).

### Conclusion
Cross-validated backoff smoothing over `{0.5, 1.0, 2.0, 4.0, 8.0}` under the 4/5-fold NLL + McNemar gate yields **zero net gain** across 27 SIG23 languages (27,000 dev rows) and 4 pilot corpora (7,680 queries). Default `smoothing = 2.0` is already near-optimal for top-1 paradigm ranking. The `crates/flexion-learn` prototype has been **reverted** in full; production crates and grammars remain untouched.
