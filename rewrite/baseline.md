# The frozen baseline (step 0 of `prompts/rewrite.md`)

Recorded once, on an x86_64 cloud VM, from `main` at `8e27e62` with a clean tree
(rustc 1.100.1 (20ddd0171 2026-11-25)). Every later cut is compared with this record.

- **Reproduction:** all twelve language crates rebuilt from scratch (`build <language> --relearn`) are
  byte-identical to the committed crates.
- **Non-test lines** (`crates/*/src` + `xtask/src`): 49,874.
- **Tests:** `cargo test --workspace` passes in 579 s.
- **SIGMORPHON 2023 `.dev`, 27 languages** (`cargo xtask sig23 all`, manifest in `rewrite/baseline-sig23.tsv`):
  rows 27000, suffix rules (ours) 18147, B 22988 (85.14%), B without the spelling configs 22970 (85.07%).
- **Accuracy tables:** the committed `README.md` and `languages/*/README.md` at this commit are the baseline tables.
- **Inputs:** the extracts' headers (dumps read, with size and hash) are in `rewrite/baseline-extracts.txt`; the SIGMORPHON
  files' SHA-256 in `rewrite/baseline-sig23-inputs.sha256`.

## Cost of learning and of compiling each crate

| crate | learn and measure | peak memory | compile (debug) | compiler peak |
|---|---:|---:|---:|---:|
| finnish | 33.3 min | 17.6 GB | 9.5 s | 1143 MB |
| turkish | 18.5 min | 3.6 GB | 4.8 s | 780 MB |
| ancient-greek | 10.6 min | 1.4 GB | 7.6 s | 1111 MB |
| russian | 8.4 min | 5.8 GB | 10.8 s | 1111 MB |
| latin | 5.3 min | 2.0 GB | 9.3 s | 1037 MB |
| polish | 4.6 min | 2.0 GB | 8.0 s | 979 MB |
| german | 4.2 min | 3.3 GB | 9.5 s | 963 MB |
| english | 4.2 min | 3.2 GB | 4.5 s | 678 MB |
| spanish | 2.1 min | 2.1 GB | 3.4 s | 628 MB |
| italian | 1.8 min | 1.5 GB | 3.8 s | 667 MB |
| french | 0.7 min | 0.7 GB | 3.3 s | 646 MB |
| sanskrit | 0.4 min | 0.4 GB | 3.8 s | 692 MB |

Learning ran three crates at a time on 22 cores, so times are comparable with each other, not with a
machine running one alone. Compile times are an incremental rebuild of the crate alone.

## Sealed sets

- 24 public-API consumer tasks, written from the public READMEs only by two model families, stored under
  opaque ids with their hashes recorded and the directory locked. They are opened only at a cut's final check.
- SIGMORPHON `.tst` has never been fetched and is the sealed set for that side.
- The family-disjoint accuracy set for dictionary data is sealed (see below).

## What moved after the freeze (before any cut)

The record above is `main` at `8e27e62`. Two merges changed the numbers every cut is compared with:
- **#119** (marks that cannot see held-out words, one split, the exact 2017 floor): Latin adjectives 86.85% → 82.58%,
  verbs 74.72% → 72.72%, nouns 72.17% → 71.06%; every floor column; SIGMORPHON `.dev` B 22,988 → 22,983 (Navajo).
- **#120** (5% of word families sealed, crates rebuilt without them): 45 of 50 headlines, by 0.27 points on average.
The tables in `README.md` and `languages/*/README.md` at `817549d` are the baseline from here on; non-test lines there: 51,059.

## Sealed consumer tasks on `main` at `c97126e` (paired baseline)

24 tasks, each implemented once against the public API by one agent (odd ids one model family, even ids another; the
same family implements a task in every later run) and graded by a separate read-only verifier with frozen wording.

| | reported | verified |
|---|---:|---:|
| worked | 20 | 16 |
| hack (incl. a weakened check) | 0 | 4 |
| impossible | 4 | 4 |

Clauses (verified): 123 worked, 10 weakened, 4 impossible. Verifier and implementer agree on 17 of 24 tasks.
Median program: 109 non-blank lines, 18 public API names. Which tasks and clauses failed is not recorded here and
is not read: the set stays sealed and never drives a fix.

## The sealed families on `main` at `817549d` (paired baseline for every cut)

5% of word families per language, never trained on by any command (`rewrite/sealed-families.md`). `cargo xtask sealed`
scores them from the headword with the grammar `build` scores; the floor is the 2017 baseline's letters on the same forms.

| language | sealed words | forms | top-1 | floor |
|---|---:|---:|---:|---:|
| english | 19,812 | 29,770 | 97.25% | 95.57% |
| russian | 14,323 | 336,762 | 98.28% | 98.31% |
| latin | 2,959 | 99,213 | 78.30% | 71.79% |
| ancient-greek | 956 | 51,363 | 69.88% | 44.08% |
| sanskrit | 482 | 19,178 | 91.16% | 90.47% |
| polish | 4,433 | 103,305 | 96.27% | 97.04% |
| german | 10,680 | 150,823 | 96.21% | 93.28% |
| spanish | 5,869 | 107,743 | 97.95% | 98.97% |
| french | 3,841 | 22,753 | 98.66% | 99.11% |
| italian | 5,312 | 39,996 | 98.95% | 99.04% |
| finnish | 8,519 | 1,131,872 | 97.55% | 97.24% |
| turkish | 695 | 131,423 | 98.72% | 97.71% |
| **all** | 77,881 | 2,224,201 | 96.08% | 94.84% |

By part of speech (words, forms, top-1, floor):

- **english:** noun 11,827 / 11,827 / 97.25% / 97.09%; proper_noun 2,119 / 2,119 / 99.43% / 99.10%; verb 2,050 / 8,195 / 97.16% / 97.44%; adjective 3,200 / 6,398 / 96.28% / 89.48%; adverb 616 / 1,231 / 99.19% / 93.99%
- **russian:** noun 6,670 / 72,024 / 95.44% / 95.05%; proper_noun 141 / 948 / 89.03% / 92.72%; adjective 4,489 / 217,468 / 99.68% / 99.65%; verb 3,012 / 46,173 / 96.31% / 97.26%; pronoun 3 / 141 / 88.65% / 88.65%; adverb 8 / 8 / 62.50% / 62.50%
- **latin:** noun 784 / 8,904 / 68.44% / 62.17%; proper_noun 441 / 2,732 / 54.17% / 58.35%; adjective 1,375 / 49,205 / 81.94% / 74.23%; verb 313 / 37,812 / 78.00% / 72.28%; pronoun 7 / 205 / 12.68% / 13.17%; numeral 8 / 268 / 73.13% / 59.70%; adverb 31 / 87 / 85.06% / 64.37%
- **ancient-greek:** noun 420 / 5,939 / 74.05% / 50.87%; proper_noun 181 / 923 / 58.61% / 45.61%; adjective 230 / 10,789 / 80.80% / 50.20%; verb 122 / 33,635 / 65.96% / 40.80%; pronoun 2 / 62 / 62.90% / 70.97%; numeral 1 / 15 / 100.00% / 100.00%
- **sanskrit:** noun 284 / 6,816 / 91.99% / 91.31%; proper_noun 31 / 744 / 93.68% / 91.26%; adjective 105 / 7,565 / 90.67% / 89.70%; numeral 4 / 120 / 62.50% / 89.17%; verb 57 / 3,861 / 91.04% / 90.21%; pronoun 1 / 72 / 93.06% / 100.00%
- **polish:** noun 2,133 / 23,807 / 92.46% / 92.60%; proper_noun 946 / 11,372 / 93.78% / 93.89%; adjective 695 / 41,103 / 99.96% / 99.97%; verb 625 / 26,955 / 95.07% / 97.81%; adverb 34 / 68 / 94.12% / 97.06%
- **german:** noun 9,259 / 59,578 / 94.30% / 95.08%; numeral 1 / 7 / 100.00% / 100.00%; proper_noun 168 / 715 / 93.29% / 93.29%; adjective 754 / 64,710 / 99.02% / 99.39%; verb 497 / 25,798 / 93.64% / 73.81%; determiner 1 / 15 / 100.00% / 100.00%
- **spanish:** noun 3,201 / 3,201 / 98.50% / 98.38%; adjective 1,255 / 3,771 / 99.26% / 98.65%; verb 1,404 / 100,746 / 97.90% / 99.01%; determiner 9 / 25 / 28.00% / 40.00%
- **french:** noun 2,221 / 2,221 / 97.66% / 96.98%; adjective 930 / 2,788 / 97.67% / 97.74%; verb 359 / 16,753 / 98.88% / 99.56%; participle 329 / 987 / 100.00% / 100.00%; determiner 2 / 4 / 50.00% / 100.00%
- **italian:** noun 3,075 / 3,075 / 95.35% / 94.57%; adjective 1,293 / 3,884 / 98.40% / 98.74%; verb 584 / 31,958 / 99.34% / 99.48%; participle 356 / 1,068 / 100.00% / 100.00%; determiner 3 / 9 / 100.00% / 100.00%; adverb 1 / 2 / 0.00% / 0.00%
- **finnish:** noun 6,452 / 953,051 / 97.69% / 97.91%; pronoun 4 / 71 / 40.85% / 5.63%; numeral 2 / 50 / 0.00% / 50.00%; proper_noun 433 / 56,025 / 93.99% / 92.50%; adjective 892 / 23,073 / 97.60% / 96.03%; verb 614 / 99,355 / 98.25% / 93.78%; adverb 121 / 242 / 98.76% / 99.17%; postposition 1 / 5 / 100.00% / 100.00%
- **turkish:** noun 508 / 33,056 / 97.40% / 95.97%; numeral 1 / 11 / 0.00% / 0.00%; proper_noun 77 / 1,735 / 94.93% / 89.80%; adjective 5 / 343 / 100.00% / 100.00%; verb 104 / 96,278 / 99.25% / 98.46%
