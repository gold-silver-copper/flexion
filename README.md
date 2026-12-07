# flexion

Point a trainer at a language's [Kaikki](https://kaikki.org/) Wiktionary dump and get a
Rust crate that **is that language's inflectional grammar**: its declensions and
conjugations as named tables, the rules that choose them with their evidence, its sound
laws, its accent system, its irregular words' principal parts. The crate inflects **any** word, attested or
not, and every answer comes with a calibrated probability, how settled it is, and why.

```rust
use russian::*;

assert_eq!(noun("книга", Case::Genitive, Number::Plural), "книг");
// A word the dictionary doesn't have: every candidate, how likely, and why.
for c in Noun::new("бокр").candidates((Case::Accusative, Number::Singular)) {
    println!("{c}");
}
// бокр (61%, regular): like приём; 5031 of 5179 words in -р
// бокра (39%, regular): like приём; 5031 of 5179 words in -р
// (inanimate, or animate: say which with `.animacy(…)`, and the guess is gone)
```

Twelve languages are built from the same trainer, with nothing language-specific in the
trainer or the runtime: [English](languages/english), [Russian](languages/russian),
[Latin](languages/latin), [Ancient Greek](languages/ancient-greek),
[Sanskrit](languages/sanskrit), [Polish](languages/polish), [German](languages/german),
[Spanish](languages/spanish), [French](languages/french), [Italian](languages/italian),
[Finnish](languages/finnish) and [Turkish](languages/turkish). Each is a config in
`crates/flexion-configs`; `cargo xtask build german` rebuilds one.

## How well it does

Held-out words: a tenth of each part of speech (by a hash of the word) that the grammar
was not learned from, asked for every form the dictionary lists; the lemma's own form only
where it isn't what was typed (Latin `rex` asks for `rēx`). *Top-1 from the headword*: the
word typed as the dictionary's headword (Latin `rosa`, Greek `λύω`, no vowel length), with
its 95% interval (resampling words). *Lemma in full*: typed with every mark the tables
write. *Principal parts given*: the dictionary's principal parts given too. *Features
given*: the word's gender (Russian: and animacy; verbs: aspect) given, as `.gender(…)`
gives it. *Floor*: the exact non-neural baseline of the CoNLL–SIGMORPHON 2017 shared task
(letters only), learned from the same words as the grammar. *Against the floor*: the
grammar's letters right less the floor's, word by word on the same forms, with its 95%
interval. *On a training word / new root*: top-1 of the held-out words that are a training
word with a prefix or a compound's front, and of the rest. *Any listed form*: top-1 where
any form the dictionary lists in the cell counts. *Homograph ceiling*: the most any
grammar could get right (words typed alike get one answer per cell). *Lemma spelling*:
top-1 on the lemma's form where it isn't what was typed. *Own / form-of / alt-of*: top-1
of the words with an entry of their own, of those whose entry is a form of another word (a
participle, a comparative), and of spelling variants. *Phrases*: top-1 on the forms the
dictionary writes with a space (Latin `amātus sum`). *Irregular lines*: the share of the
training words the grammar lists a form or a stem of. This tenth was looked at while the
trainer was developed, up to PR #15; since PR #16 changes are judged on others (`cargo
xtask try` scores tenth 2, `--final` this one), and each PR's changes are confirmed once
on a tenth no decision looked at.

| language | part of speech | top-1 from the headword | lemma in full | principal parts given | features given | floor | against the floor | on a training word / new root | any listed form | homograph ceiling | lemma spelling | own / form-of / alt-of | phrases | irregular lines | calibration error |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| english | noun | **97.17%** (97.0–97.4) | 97.17% |  |  | 96.76% | +0.40 (+0.24…+0.56) | 98.69% / 95.71% | 97.98% | 99.88% |  | 97.33% (19601) / 90.00% (60) / 96.52% (4135) |  | 0.11% | 0.003 |
| english | proper_noun | **99.36%** (99.1–99.6) | 99.36% |  |  | 99.29% | +0.07 (-0.14…+0.25) | 99.48% / 99.34% | 99.68% | 100.00% |  | 99.38% (4340) / – / 90.00% (10) |  | 0.05% | 0.002 |
| english | verb | **97.21%** (96.8–97.6) | 97.21% | 99.57% |  | 97.79% | -0.58 (-0.88…-0.27) | 98.92% / 96.28% | 97.64% | 99.86% |  | 97.20% (3610) / 100.00% (3) / 97.25% (555) |  | 0.38% | 0.006 |
| english | adjective | **95.35%** (94.8–95.9) | 95.35% |  |  | 92.51% | +2.84 (+2.41…+3.29) | 99.05% / 93.61% | 96.29% | 99.94% |  | 95.58% (5592) / 83.33% (6) / 93.51% (664) | 99.05% (11940) | 0.06% | 0.005 |
| english | adverb | **99.01%** (98.4–99.5) | 99.01% |  |  | 98.34% | +0.66 (+0.25…+1.16) | 100.00% / 98.67% | 99.59% | 100.00% |  | 98.95% (1146) / – / 100.00% (61) | 99.67% (2398) | 0.11% | 0.005 |
| russian | noun | **94.65%** (94.0–95.2) | 94.65% | 95.74% | 97.31% | 94.74% | -0.08 (-0.52…+0.37) | 97.06% / 93.82% | 95.00% | 99.82% |  | 94.57% (2402) / 96.58% (180) / 90.49% (38) |  | 0.54% | 0.007 |
| russian | proper_noun | **90.73%** (88.4–92.9) | 90.73% | 92.55% | 96.72% | 93.60% | -2.87 (-4.17…-1.51) | 91.53% / 90.71% | 90.86% | 99.88% |  | 91.16% (331) / 100.00% (1) / 69.23% (8) |  | 2.18% | 0.024 |
| russian | adjective | **99.76%** (99.6–99.9) | 99.76% |  |  | 99.77% | -0.01 (-0.12…+0.09) | 99.71% / 99.77% | 99.76% | 99.94% |  | 99.15% (974) / 100.00% (2512) / 100.00% (4) |  | 0.07% | 0.002 |
| russian | verb | **95.74%** (95.0–96.5) | 95.74% | 98.90% | 95.47% | 96.65% | -0.91 (-1.41…-0.39) | 95.74% / 95.74% | 95.86% | 99.49% |  | 95.71% (1270) / 100.00% (29) / 81.44% (6) |  | 0.75% | 0.005 |
| russian | pronoun | **reproduced 1974 of 1974**; a new word 48.83% (42 words) | 54.26% |  |  | 54.26% | +0.00 (+0.00…+0.00) | 0.00% / 54.26% | 54.26% | 100.00% |  | 54.26% (4) / – / – |  | 30.95% | 0.290 |
| russian | numeral | **reproduced 2986 of 2986**; a new word 83.69% (77 words) | 94.12% |  |  | 100.00% | -5.88 (-32.53…+0.00) | 100.00% / 91.51% | 94.12% | 100.00% |  | 94.12% (4) / – / – |  | 24.68% | 0.006 |
| russian | adverb | **reproduced 187 of 187**; a new word 77.01% (187 words) | 63.16% |  |  | 78.95% | -15.79 (-31.58…+0.00) | 0.00% / 63.16% | 68.42% | 100.00% |  | 63.16% (19) / – / – |  | 12.30% | 0.324 |
| latin | noun | **71.73%** (69.5–73.9) | 92.95% | 98.71% | 72.59% | 59.29% | +12.45 (+9.79…+15.08) | 79.67% / 69.30% | 71.84% | 99.39% | 70.34% (988) | 71.80% (1384) / 83.25% (19) / 69.90% (167) |  | 1.15% | 0.037 |
| latin | proper_noun | **60.70%** (57.3–64.0) | 92.94% | 98.30% | 60.70% | 60.74% | -0.04 (-3.88…+3.97) | 58.77% / 60.86% | 61.18% | 99.32% | 48.50% (367) | 60.51% (806) / – / 65.22% (33) |  | 1.65% | 0.060 |
| latin | adjective | **87.80%** (86.6–89.0) | 99.23% | 99.46% |  | 71.85% | +15.95 (+14.06…+17.71) | 90.53% / 86.09% | 87.91% | 99.60% | 87.14% (2154) | 77.42% (985) / 93.96% (1682) / 86.84% (179) |  | 0.48% | 0.019 |
| latin | verb | **76.77%** (73.6–79.8) | 85.37% | 98.55% |  | 64.23% | +12.55 (+8.43…+16.64) | 83.78% / 73.74% | 76.90% | 98.44% | 88.05% (594) | 77.43% (543) / – / 72.34% (78) | 72.87% (16190) | 4.70% | 0.025 |
| latin | pronoun | **reproduced 2211 of 2211**; a new word 28.00% (80 words) | 19.08% |  |  | 25.00% | -18.66 (-47.89…+3.14) | 0.00% / 6.34% | 10.07% | 100.00% | 14.29% (7) | 8.42% (7) / – / 0.00% (2) |  | 73.75% | 0.230 |
| latin | numeral | **reproduced 3996 of 3996**; a new word 52.13% (118 words) | 100.00% |  |  | 72.73% | +0.00 (-36.36…+36.36) | 66.67% / 75.00% | 72.73% | 100.00% | 72.73% (11) | 62.50% (8) / – / 100.00% (3) |  | 0.85% | 0.303 |
| latin | adverb | **88.70%** (80.3–96.0) | 98.36% | 96.72% |  | 44.07% | +44.63 (+31.28…+57.65) | 100.00% / 88.30% | 89.27% | 100.00% | 89.09% (55) | 87.73% (58) / 100.00% (4) / 100.00% (2) |  | 5.51% | 0.078 |
| ancient-greek | noun | **75.04%** (72.1–77.8) | 89.27% | 96.19% | 76.00% | 51.41% | +25.16 (+21.50…+28.90) | 81.03% / 73.64% | 75.05% | 99.55% | 79.25% (588) | 74.87% (788) / 66.67% (3) / 82.32% (22) |  | 9.07% | 0.040 |
| ancient-greek | proper_noun | **60.43%** (55.3–65.4) | 86.87% | 91.51% | 61.86% | 47.60% | +14.41 (+7.98…+20.99) | 59.65% / 60.50% | 60.57% | 99.41% | 65.61% (221) | 60.82% (376) / – / 43.48% (8) |  | 5.30% | 0.063 |
| ancient-greek | adjective | **78.58%** (75.2–81.8) | 90.97% | 98.02% |  | 52.45% | +26.91 (+22.37…+31.58) | 82.37% / 77.84% | 78.84% | 99.17% | 84.72% (301) | 79.73% (349) / 75.94% (116) / 68.31% (10) |  | 2.76% | 0.047 |
| ancient-greek | verb | **68.95%** (64.3–73.3) | 76.41% | 82.55% |  | 43.72% | +26.02 (+20.37…+31.39) | 77.28% / 64.14% | 69.31% | 99.90% | 82.72% (162) | 69.49% (246) / 54.86% (3) / 55.87% (10) | 57.52% (4896) | 44.29% | 0.074 |
| ancient-greek | pronoun | **reproduced 1771 of 1771**; a new word 55.22% (58 words) | 40.16% |  |  | 41.96% | +7.08 (-8.14…+30.97) | 0.00% / 40.33% | 40.33% | 99.46% | 100.00% (1) | 37.37% (8) / 88.89% (1) / 0.00% (2) |  | 51.72% | 0.464 |
| ancient-greek | numeral | **reproduced 301 of 301**; a new word 66.78% (19 words) | 100.00% |  |  | 100.00% | +0.00 (+0.00…+0.00) | 0.00% / 100.00% | 100.00% | 100.00% |  | 100.00% (2) / – / – |  | 21.05% | 0.056 |
| sanskrit | noun | **92.17%** (90.9–93.4) | 92.17% |  | 97.30% | 91.80% | +0.37 (-0.71…+1.46) | 94.30% / 92.10% | 92.72% | 97.86% |  | 92.19% (570) / 100.00% (2) / 89.71% (12) |  | 1.44% | 0.016 |
| sanskrit | proper_noun | **95.15%** (90.0–99.1) | 95.15% |  | 96.34% | 86.65% | +8.50 (+3.32…+14.37) | 0.00% / 95.15% | 95.15% | 100.00% |  | 95.05% (48) / – / 100.00% (1) |  | 2.06% | 0.022 |
| sanskrit | adjective | **91.42%** (89.1–93.5) | 91.42% |  |  | 89.98% | +1.44 (-0.39…+3.13) | 88.89% / 91.54% | 91.45% | 100.00% |  | 91.10% (190) / 100.00% (6) / 100.00% (1) |  | 3.90% | 0.023 |
| sanskrit | numeral | **reproduced 1656 of 1656**; a new word 90.52% (65 words) | 63.64% |  |  | 92.42% | -28.79 (-55.13…-0.93) | 100.00% / 50.00% | 63.64% | 100.00% |  | 63.64% (9) / – / – |  | 7.69% | 0.349 |
| sanskrit | verb | **89.96%** (85.4–93.9) | 89.96% | 90.67% | 89.96% | 90.05% | -0.10 (-2.61…+2.22) | 95.65% / 89.43% | 90.47% | 100.00% | 100.00% (2) | 91.57% (72) / 55.52% (17) / – |  | 22.70% | 0.054 |
| sanskrit | pronoun | **reproduced 987 of 987**; a new word 68.90% (15 words) | 69.57% |  |  | 70.53% | -0.97 (-3.17…+0.00) | 0.00% / 69.57% | 69.57% | 100.00% |  | 69.57% (3) / – / – |  | 46.67% | 0.298 |
| polish | noun | **93.42%** (92.9–93.9) | 93.42% | 95.80% | 96.24% | 93.35% | +0.07 (-0.29…+0.43) | 95.21% / 93.08% | 93.70% | 99.23% |  | 92.44% (3112) / 98.90% (808) / 88.52% (62) |  | 1.73% | 0.003 |
| polish | proper_noun | **94.00%** (93.3–94.7) | 94.00% | 95.03% | 94.92% | 93.74% | +0.26 (-0.26…+0.81) | 98.13% / 93.37% | 94.19% | 97.11% |  | 94.12% (1760) / 38.46% (2) / 50.00% (4) |  | 1.36% | 0.005 |
| polish | adjective | **99.94%** (99.9–100.0) | 99.94% |  |  | 99.99% | -0.05 (-0.07…-0.03) | 99.97% / 99.93% | 99.94% | 100.00% |  | 99.93% (1150) / 100.00% (241) / 100.00% (8) |  | 0.35% | 0.000 |
| polish | verb | **97.14%** (96.4–97.9) | 97.14% | 98.24% | 97.30% | 97.62% | -0.48 (-0.99…+0.00) | 95.62% / 97.48% | 97.43% | 99.77% |  | 97.17% (1234) / 100.00% (2) / 93.03% (11) |  | 1.44% | 0.009 |
| polish | pronoun | **reproduced 1550 of 1550**; a new word 42.65% (28 words) | 81.64% |  |  | 81.64% | +0.00 (+0.00…+0.00) | 0.00% / 81.64% | 81.64% | 100.00% |  | 75.00% (4) / 100.00% (1) / 89.83% (1) |  | 60.71% | 0.656 |
| polish | numeral | **reproduced 329 of 329**; a new word 31.91% (40 words) | 50.00% |  |  | 100.00% | -50.00 (-100.00…+0.00) | 0.00% / 50.00% | 50.00% | 100.00% |  | 50.00% (4) / – / – |  | 20.00% | 0.314 |
| polish | adverb | **93.75%** (87.5–98.4) | 93.75% | 100.00% |  | 95.31% | -1.56 (-7.81…+3.12) | 100.00% / 93.65% | 93.75% | 100.00% |  | 93.65% (63) / – / 100.00% (1) |  | 5.23% | 0.068 |
| german | noun | **93.74%** (93.3–94.2) | 93.74% | 99.79% | 94.25% | 94.79% | -1.04 (-1.36…-0.75) | 96.89% / 89.94% | 94.52% | 99.69% |  | 93.55% (5260) / 98.91% (735) / 88.05% (345) |  | 0.49% | 0.008 |
| german | numeral | **reproduced 126 of 126**; a new word 100.00% (18 words) | 100.00% |  | 100.00% | 100.00% | +0.00 (+0.00…+0.00) | 0.00% / 100.00% | 100.00% | 100.00% |  | 100.00% (2) / – / – |  | 0.00% | 0.000 |
| german | proper_noun | **91.13%** (88.1–93.9) | 91.13% | 99.77% | 91.13% | 90.66% | +0.48 (-1.86…+2.78) | 100.00% / 90.64% | 92.72% | 99.21% |  | 90.98% (296) / 100.00% (1) / 95.00% (12) |  | 0.28% | 0.020 |
| german | adjective | **98.88%** (98.4–99.4) | 98.88% | 99.81% |  | 98.97% | -0.09 (-0.56…+0.39) | 98.87% / 98.88% | 99.19% | 100.00% |  | 98.83% (1416) / 100.00% (28) / 100.00% (49) | 96.80% (562) | 0.05% | 0.003 |
| german | verb | **95.06%** (94.1–96.0) | 95.06% | 95.87% | 95.17% | 73.12% | +21.94 (+20.30…+23.70) | 95.82% / 94.23% | 95.17% | 99.26% |  | 94.89% (937) / – / 99.83% (34) | 91.52% (9083) | 5.10% | 0.013 |
| german | determiner | **reproduced 532 of 532**; a new word 82.52% (36 words) | 40.00% |  |  | 40.00% | +0.00 (+0.00…+0.00) | 0.00% / 40.00% | 40.00% | 100.00% |  | 40.00% (3) / – / – |  | 13.89% | 0.598 |
| spanish | noun | **98.67%** (98.4–98.9) | 98.67% |  | 98.67% | 98.64% | +0.03 (-0.18…+0.25) | 99.85% / 98.12% | 98.88% | 99.98% |  | 98.74% (5254) / 100.00% (585) / 94.07% (253) |  | 0.11% | 0.003 |
| spanish | adjective | **98.51%** (98.0–98.9) | 98.51% | 99.67% |  | 98.60% | -0.10 (-0.35…+0.17) | 99.84% / 98.04% | 98.62% | 100.00% |  | 98.49% (2290) / 100.00% (68) / 97.18% (48) |  | 0.21% | 0.003 |
| spanish | verb | **98.99%** (98.6–99.3) | 98.99% | 99.78% |  | 99.26% | -0.27 (-0.57…+0.02) | 99.32% / 98.78% | 99.01% | 99.98% |  | 99.05% (884) / 100.00% (4) / 97.86% (46) |  | 1.67% | 0.004 |
| spanish | determiner | **reproduced 173 of 173**; a new word 80.35% (78 words) | 90.91% |  |  | 100.00% | -9.09 (-30.00…+0.00) | 100.00% / 90.48% | 90.91% | 100.00% | 0.00% (1) | 77.78% (4) / 100.00% (2) / 100.00% (3) |  | 11.54% | 0.094 |
| spanish | adverb | **reproduced 8 of 8**; a new word 12.50% (7 words) | – | – | – | – | – | – | – | – | – | – | – | 42.86% | – |
| french | noun | **97.58%** (97.1–98.0) | 97.58% |  | 97.58% | 97.02% | +0.55 (+0.23…+0.90) | 96.80% / 97.86% | 97.97% | 99.88% |  | 97.96% (3912) / 99.19% (246) / 86.78% (174) |  | 0.65% | 0.004 |
| french | adjective | **97.54%** (96.9–98.1) | 97.54% | 99.95% |  | 97.76% | -0.22 (-0.63…+0.24) | 98.86% / 97.17% | 97.61% | 100.00% |  | 97.95% (1786) / – / 85.06% (58) |  | 0.27% | 0.009 |
| french | verb | **98.70%** (98.1–99.3) | 98.70% | 99.48% |  | 99.28% | -0.59 (-1.06…-0.22) | 99.63% / 98.40% | 98.84% | 100.00% |  | 98.74% (724) / – / 97.08% (19) |  | 0.96% | 0.004 |
| french | participle | **99.84%** (99.5–100.0) | 99.84% |  |  | 99.52% | +0.32 (-0.16…+0.95) | 100.00% / 99.80% | 99.84% | 100.00% |  | 100.00% (1) / 99.84% (629) / – |  | 0.03% | 0.005 |
| french | determiner | **reproduced 103 of 103**; a new word 46.60% (49 words) | 46.15% |  |  | 69.23% | -23.08 (-64.29…+0.00) | 0.00% / 46.15% | 46.15% | 100.00% |  | 46.15% (6) / – / – |  | 22.45% | 0.538 |
| french | adverb | **reproduced 4 of 4**; a new word 0.00% (2 words) | – | – | – | – | – | – | – | – | – | – | – | 0.00% | – |
| italian | noun | **95.80%** (95.3–96.3) | 95.80% |  | 96.36% | 95.06% | +0.73 (+0.33…+1.14) | 95.92% / 95.71% | 95.94% | 99.75% |  | 95.84% (5868) / 98.57% (210) / 93.19% (323) |  | 0.20% | 0.004 |
| italian | adjective | **98.46%** (98.1–98.8) | 98.46% | 99.78% |  | 98.46% | +0.00 (-0.29…+0.29) | 99.36% / 97.96% | 98.50% | 100.00% |  | 98.48% (2518) / 100.00% (42) / 96.86% (75) |  | 0.19% | 0.010 |
| italian | verb | **99.06%** (98.6–99.4) | 99.06% | 99.53% | 99.06% | 99.22% | -0.17 (-0.46…+0.11) | 98.94% / 99.12% | 99.13% | 99.96% |  | 99.34% (1190) / 100.00% (9) / 95.17% (90) |  | 1.78% | 0.005 |
| italian | participle | **100.00%** (100.0–100.0) | 100.00% |  |  | 100.00% | +0.00 (+0.00…+0.00) | 100.00% / 100.00% | 100.00% | 100.00% |  | 100.00% (11) / 100.00% (810) / – |  | 0.02% | 0.000 |
| italian | determiner | **reproduced 117 of 117**; a new word 88.03% (45 words) | 81.82% |  |  | 86.36% | -4.55 (-13.64…+0.00) | 100.00% / 78.95% | 81.82% | 100.00% |  | 81.82% (8) / – / – |  | 13.33% | 0.182 |
| italian | adverb | **reproduced 10 of 10**; a new word 0.00% (8 words) | 0.00% | 0.00% |  | 0.00% | +0.00 (+0.00…+0.00) | 0.00% / 0.00% | 0.00% | 100.00% |  | 0.00% (1) / – / – |  | 75.00% | 1.000 |
| finnish | noun | **98.08%** (97.9–98.3) | 98.08% | 99.40% |  | 98.29% | -0.21 (-0.41…-0.04) | 98.97% / 96.29% | 98.25% | 99.98% |  | 98.14% (12668) / 100.00% (6) / 94.33% (214) |  | 1.01% | 0.011 |
| finnish | pronoun | **reproduced 1559 of 1559**; a new word 17.32% (78 words) | 6.95% |  |  | 9.63% | -2.67 (-5.42…-0.48) | 0.00% / 9.49% | 6.95% | 100.00% |  | 7.89% (7) / 0.00% (1) / 4.55% (1) |  | 70.51% | 0.431 |
| finnish | numeral | **reproduced 1873 of 1873**; a new word 31.50% (75 words) | 32.14% |  |  | 43.30% | -11.16 (-41.96…+19.73) | 0.00% / 36.18% | 32.14% | 100.00% |  | 23.62% (8) / – / 100.00% (1) |  | 44.00% | 0.288 |
| finnish | proper_noun | **93.82%** (92.5–95.1) | 93.82% | 99.01% |  | 91.71% | +2.11 (+0.73…+3.41) | 97.97% / 92.76% | 94.34% | 99.88% |  | 93.92% (914) / – / 75.61% (6) |  | 2.60% | 0.015 |
| finnish | adjective | **97.47%** (96.9–98.0) | 97.47% |  |  | 97.38% | +0.09 (-0.59…+0.77) | 99.24% / 96.37% | 97.51% | 100.00% |  | 97.39% (1573) / 98.54% (104) / 97.81% (47) |  | 0.83% | 0.007 |
| finnish | verb | **98.51%** (98.1–98.9) | 98.51% | 99.49% |  | 97.51% | +1.00 (+0.30…+1.77) | 99.43% / 98.27% | 98.51% | 99.93% |  | 98.51% (1109) / 100.00% (58) / 96.92% (59) | 98.97% (118341) | 4.10% | 0.002 |
| finnish | adverb | **96.67%** (94.5–98.6) | 96.67% | 98.57% |  | 97.39% | -0.71 (-1.67…+0.00) | 100.00% / 96.47% | 96.67% | 100.00% |  | 96.67% (211) / – / – |  | 2.73% | 0.024 |
| finnish | postposition | **reproduced 244 of 244**; a new word 85.25% (50 words) | 71.43% |  |  | 82.14% | -10.71 (-25.00…+0.00) | 0.00% / 71.43% | 71.43% | 100.00% |  | 71.43% (6) / – / – |  | 4.00% | 0.148 |
| turkish | noun | **96.63%** (95.7–97.5) | 96.63% | 99.53% |  | 93.30% | +3.33 (+2.44…+4.34) | 98.94% / 96.40% | 96.68% | 99.88% |  | 96.31% (983) / 100.00% (72) / 99.51% (16) |  | 1.10% | 0.010 |
| turkish | pronoun | **reproduced 133 of 133**; a new word 14.29% (13 words) | 0.00% |  |  | 90.91% | -90.91 (-90.91…-90.91) | 0.00% / 0.00% | 0.00% | 100.00% |  | 0.00% (1) / – / – |  | 61.54% | 1.000 |
| turkish | numeral | **reproduced 77 of 77**; a new word 37.66% (7 words) | 31.82% |  |  | 0.00% | +31.82 (+0.00…+63.64) | 0.00% / 31.82% | 31.82% | 100.00% |  | 31.82% (2) / – / – |  | 42.86% | 0.682 |
| turkish | proper_noun | **91.07%** (85.5–95.7) | 91.07% | 97.74% |  | 93.24% | -2.17 (-6.27…+1.73) | 100.00% / 90.77% | 91.33% | 100.00% |  | 91.07% (145) / – / – | 100.00% (23) | 1.96% | 0.046 |
| turkish | adjective | **reproduced 4116 of 4116**; a new word 98.13% (60 words, by tenth) | 86.75% | 100.00% |  | 81.93% | +4.82 (+0.00…+14.46) | 0.00% / 86.75% | 86.75% | 100.00% |  | 86.75% (3) / – / – |  | 1.11% | 0.116 |
| turkish | verb | **98.91%** (97.8–99.8) | 98.91% | 99.92% |  | 98.71% | +0.20 (-1.03…+1.37) | 98.64% / 99.14% | 98.91% | 100.00% |  | 98.74% (200) / 100.00% (30) / – | 99.54% (45080) | 6.40% | 0.007 |

*Where the errors are*: the wrong first answers by what went wrong. *Class*: the right
form is among the candidates, from another paradigm or reading (the grammar chose
wrong); *marks*: the same letters but for a mark the spelling folds (vowel length, a breathing; not a letter written with a combining mark, as a Devanagari vowel sign);
*accent*: the right letters, the accent elsewhere; *stem* and *ending*: where it goes
wrong; *variant*: another of the forms the dictionary lists in the cell; *homograph*:
another dictionary word spelled alike has this form; *gap*: no form at all (none, in
every part). *By block*: top-1 averaged over the part's groups of cells (a Turkish
verb's negative abilitative forms count as much as its plain ones). *Reproduced*: the
shipped grammar asked again for its own words (3,000 at most), and *complete*: of their
cells, those with a form. Closed classes (pronouns, numerals) are scored both ways:
their held-out tenth is a handful of words.

| language | part of speech | wrong forms | class | marks | accent | stem | ending | variant | homograph | gap | by block | reproduced | complete |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| english | noun | 674 | 63% | 0% | 0% | 4% | 2% | 29% | 2% | 0% | 97.17% | 100.00% | 100.00% |
| english | proper_noun | 28 | 46% | 0% | 0% | 4% | 0% | 50% | 0% | 0% | 99.36% | 100.00% | 100.00% |
| english | verb | 465 | 74% | 0% | 0% | 3% | 3% | 15% | 4% | 0% | 97.21% | 100.00% | 100.00% |
| english | adjective | 582 | 79% | 0% | 0% | 0% | 0% | 20% | 1% | 0% | 95.35% | 100.00% | 100.00% |
| english | adverb | 24 | 42% | 0% | 0% | 0% | 0% | 58% | 0% | 0% | 99.01% | 100.00% | 100.00% |
| russian | noun | 1483 | 81% | 0% | 0% | 2% | 7% | 6% | 3% | 0% | 94.65% | 100.00% | 100.00% |
| russian | proper_noun | 226 | 88% | 0% | 0% | 3% | 7% | 1% | 1% | 0% | 90.73% | 100.00% | 100.00% |
| russian | adjective | 412 | 70% | 0% | 0% | 0% | 5% | 0% | 25% | 0% | 98.11% | 100.00% | 100.00% |
| russian | verb | 876 | 75% | 0% | 0% | 8% | 5% | 3% | 9% | 0% | 96.02% | 99.98% | 100.00% |
| russian | pronoun | 86 | 95% | 0% | 0% | 0% | 5% | 0% | 0% | 0% | 54.26% | 100.00% | 100.00% |
| russian | numeral | 9 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 94.12% | 100.00% | 100.00% |
| russian | adverb | 7 | 14% | 0% | 0% | 71% | 0% | 14% | 0% | 0% | – | 100.00% | 100.00% |
| latin | noun | 5065 | 16% | 76% | 0% | 2% | 4% | 0% | 2% | 0% | 71.73% | 100.00% | 100.00% |
| latin | proper_noun | 2026 | 7% | 83% | 0% | 2% | 5% | 1% | 2% | 0% | 58.49% | 100.00% | 100.00% |
| latin | adjective | 12418 | 2% | 92% | 0% | 0% | 2% | 1% | 3% | 0% | 81.94% | 99.95% | 100.00% |
| latin | verb | 17962 | 47% | 38% | 0% | 5% | 4% | 1% | 6% | 0% | 76.99% | 100.00% | 100.00% |
| latin | pronoun | 251 | 24% | 15% | 0% | 8% | 49% | 4% | 0% | 0% | 6.34% | 100.00% | 100.00% |
| latin | numeral | 108 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 72.73% | 100.00% | 100.00% |
| latin | adverb | 20 | 0% | 90% | 0% | 0% | 5% | 5% | 0% | 0% | 88.70% | 100.00% | 100.00% |
| ancient-greek | noun | 2881 | 27% | 59% | 6% | 2% | 6% | 0% | 1% | 0% | 75.04% | 99.89% | 100.00% |
| ancient-greek | proper_noun | 799 | 14% | 74% | 4% | 2% | 6% | 0% | 0% | 0% | 60.43% | 99.88% | 100.00% |
| ancient-greek | adjective | 4759 | 28% | 58% | 3% | 4% | 4% | 1% | 1% | 0% | 81.16% | 99.84% | 100.00% |
| ancient-greek | verb | 21649 | 20% | 44% | 3% | 19% | 14% | 1% | 0% | 0% | 67.23% | 99.08% | 100.00% |
| ancient-greek | pronoun | 219 | 6% | 0% | 15% | 1% | 78% | 0% | 0% | 0% | 40.33% | 100.00% | 100.00% |
| ancient-greek | numeral | 0 | – | – | – | – | – | – | – | – | 100.00% | 100.00% | 100.00% |
| sanskrit | noun | 1095 | 50% | 0% | 0% | 9% | 6% | 7% | 27% | 0% | 92.17% | 100.00% | 100.00% |
| sanskrit | proper_noun | 57 | 33% | 0% | 0% | 26% | 40% | 0% | 0% | 0% | 95.15% | 100.00% | 100.00% |
| sanskrit | adjective | 1198 | 85% | 0% | 0% | 6% | 9% | 0% | 0% | 0% | 91.52% | 100.00% | 100.00% |
| sanskrit | numeral | 96 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 63.64% | 100.00% | 100.00% |
| sanskrit | verb | 730 | 18% | 0% | 0% | 22% | 54% | 5% | 0% | 0% | 78.77% | 100.00% | 100.00% |
| sanskrit | pronoun | 63 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 69.57% | 100.00% | 100.00% |
| polish | noun | 2921 | 69% | 0% | 0% | 3% | 12% | 4% | 11% | 0% | 93.42% | 99.99% | 100.00% |
| polish | proper_noun | 1284 | 39% | 0% | 0% | 2% | 7% | 3% | 48% | 0% | 94.00% | 100.00% | 100.00% |
| polish | adjective | 51 | 78% | 0% | 0% | 8% | 10% | 4% | 0% | 0% | 85.61% | 100.00% | 100.00% |
| polish | verb | 1534 | 66% | 0% | 0% | 5% | 11% | 10% | 8% | 0% | 96.80% | 100.00% | 100.00% |
| polish | pronoun | 65 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 81.64% | 100.00% | 100.00% |
| polish | numeral | 8 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| polish | adverb | 8 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 93.75% | 100.00% | 100.00% |
| german | noun | 2513 | 67% | 0% | 0% | 4% | 12% | 12% | 4% | 0% | 93.74% | 100.00% | 100.00% |
| german | numeral | 0 | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |
| german | proper_noun | 112 | 71% | 0% | 0% | 0% | 7% | 18% | 4% | 0% | 91.13% | 100.00% | 100.00% |
| german | adjective | 1421 | 62% | 0% | 0% | 0% | 10% | 28% | 0% | 0% | 98.22% | 100.00% | 100.00% |
| german | verb | 2499 | 55% | 0% | 0% | 19% | 9% | 2% | 15% | 0% | 94.09% | 100.00% | 100.00% |
| german | determiner | 27 | 56% | 0% | 0% | 22% | 22% | 0% | 0% | 0% | 40.00% | 100.00% | 100.00% |
| spanish | noun | 81 | 74% | 0% | 0% | 5% | 4% | 16% | 1% | 0% | 98.67% | 100.00% | 100.00% |
| spanish | adjective | 108 | 81% | 0% | 0% | 4% | 7% | 7% | 0% | 0% | 98.57% | 100.00% | 100.00% |
| spanish | verb | 678 | 43% | 0% | 0% | 33% | 23% | 2% | 0% | 0% | 98.84% | 100.00% | 100.00% |
| spanish | determiner | 2 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| spanish | adverb | – | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |
| french | noun | 105 | 75% | 0% | 0% | 5% | 1% | 16% | 3% | 0% | 97.58% | 100.00% | 100.00% |
| french | adjective | 136 | 81% | 0% | 0% | 3% | 13% | 3% | 0% | 0% | 97.58% | 100.00% | 100.00% |
| french | verb | 454 | 75% | 0% | 0% | 0% | 14% | 11% | 0% | 0% | 98.81% | 100.00% | 100.00% |
| french | participle | 3 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 99.84% | 100.00% | 100.00% |
| french | determiner | 7 | 0% | 0% | 0% | 29% | 71% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| french | adverb | – | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |
| italian | noun | 269 | 86% | 0% | 0% | 6% | 0% | 3% | 5% | 0% | 95.80% | 100.00% | 100.00% |
| italian | adjective | 122 | 90% | 0% | 0% | 3% | 4% | 2% | 0% | 0% | 96.56% | 100.00% | 100.00% |
| italian | verb | 665 | 50% | 0% | 0% | 21% | 18% | 7% | 4% | 0% | 99.05% | 100.00% | 100.00% |
| italian | participle | 0 | – | – | – | – | – | – | – | – | 100.00% | 100.00% | 100.00% |
| italian | determiner | 4 | 25% | 0% | 0% | 50% | 25% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| italian | adverb | 1 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| finnish | noun | 36549 | 57% | 0% | 0% | 5% | 28% | 9% | 1% | 0% | 98.07% | 100.00% | 100.00% |
| finnish | pronoun | 174 | 6% | 0% | 0% | 14% | 80% | 0% | 0% | 0% | 6.95% | 100.00% | 100.00% |
| finnish | numeral | 152 | 18% | 0% | 0% | 27% | 55% | 0% | 0% | 0% | 32.14% | 100.00% | 100.00% |
| finnish | proper_noun | 7403 | 73% | 0% | 0% | 4% | 13% | 8% | 2% | 0% | 93.76% | 100.00% | 100.00% |
| finnish | adjective | 1126 | 75% | 0% | 0% | 2% | 21% | 2% | 0% | 0% | 97.41% | 100.00% | 100.00% |
| finnish | verb | 2947 | 54% | 0% | 0% | 0% | 41% | 0% | 5% | 0% | 98.34% | 100.00% | 100.00% |
| finnish | adverb | 14 | 64% | 0% | 0% | 14% | 21% | 0% | 0% | 0% | 96.67% | 100.00% | 100.00% |
| finnish | postposition | 8 | 75% | 0% | 0% | 0% | 25% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| turkish | noun | 2414 | 72% | 0% | 0% | 13% | 7% | 1% | 7% | 0% | 96.90% | 100.00% | 100.00% |
| turkish | pronoun | 11 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| turkish | numeral | 15 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| turkish | proper_noun | 337 | 74% | 0% | 0% | 10% | 13% | 3% | 0% | 0% | 91.72% | 100.00% | 100.00% |
| turkish | adjective | 33 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 88.51% | 100.00% | 100.00% |
| turkish | verb | 2330 | 94% | 0% | 0% | 0% | 6% | 0% | 0% | 0% | 98.96% | 100.00% | 100.00% |

*Compatible with stated length* (Ancient Greek): the dictionary marks a vowel's length both
ways, so a bare α, ι or υ whose table never marks it otherwise leaves its length unstated, and
an answer that is the dictionary's form but for a length mark there is compatible with it. A
second score, for the grammar and the floor alike; top-1 stays the score.

| language | part of speech | top-1 | compatible with stated length | floor | floor, compatible | against the floor, compatible |
|---|---|---:|---:|---:|---:|---:|
| ancient-greek | noun | 75.04% | 81.14% | 51.41% | 55.47% | +27.25 (+23.84…+30.82) |
| ancient-greek | proper_noun | 60.43% | 78.95% | 47.60% | 58.84% | +21.89 (+16.55…+27.37) |
| ancient-greek | adjective | 78.58% | 85.33% | 52.45% | 57.68% | +28.47 (+24.20…+32.91) |
| ancient-greek | verb | 68.95% | 75.75% | 43.72% | 45.70% | +30.89 (+25.67…+36.01) |
| ancient-greek | pronoun | 40.33% | 40.33% | 41.96% | 41.96% | +7.08 (-8.14…+30.97) |
| ancient-greek | numeral | 100.00% | 100.00% | 100.00% | 100.00% | +0.00 (+0.00…+0.00) |

*The shipped grammar and the scored one*: the grammar a crate ships is learned on every word,
the one scored here on all but this tenth. Their sound laws (with tiers) and irregular forms side
by side; a law in one and not the other is listed in the crate's README.

| language | part of speech | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---|---:|---:|---:|
| english | noun | 0 / 0 | 0 | 244 / 232 |
| english | proper_noun | 0 / 0 | 0 | 20 / 19 |
| english | verb | 16 / 14 | 10 | 149 / 136 |
| english | adjective | 4 / 4 | 4 | 43 / 42 |
| english | adverb | 2 / 2 | 2 | 16 / 16 |
| russian | noun | 10 / 14 | 6 | 2168 / 2153 |
| russian | proper_noun | 2 / 3 | 2 | 158 / 116 |
| russian | adjective | 2 / 2 | 2 | 123 / 126 |
| russian | verb | 50 / 51 | 31 | 609 / 514 |
| russian | pronoun | 0 / 0 | 0 | 399 / 396 |
| russian | numeral | 5 / 4 | 4 | 129 / 128 |
| russian | adverb | 0 / 0 | 0 | 23 / 23 |
| latin | noun | 20 / 18 | 16 | 222 / 221 |
| latin | proper_noun | 11 / 9 | 8 | 156 / 142 |
| latin | adjective | 11 / 10 | 9 | 248 / 213 |
| latin | verb | 39 / 39 | 26 | 482 / 326 |
| latin | pronoun | 0 / 0 | 0 | 843 / 665 |
| latin | numeral | 0 / 0 | 0 | 6 / 6 |
| latin | adverb | 1 / 0 | 0 | 23 / 27 |
| ancient-greek | noun | 5 / 5 | 1 | 2189 / 1776 |
| ancient-greek | proper_noun | 2 / 2 | 1 | 697 / 657 |
| ancient-greek | adjective | 3 / 3 | 2 | 3576 / 1966 |
| ancient-greek | verb | 22 / 19 | 11 | 26036 / 22960 |
| ancient-greek | pronoun | 0 / 0 | 0 | 415 / 289 |
| ancient-greek | numeral | 0 / 0 | 0 | 22 / 22 |
| sanskrit | noun | 4 / 1 | 1 | 185 / 216 |
| sanskrit | proper_noun | 0 / 0 | 0 | 65 / 41 |
| sanskrit | adjective | 1 / 3 | 0 | 417 / 364 |
| sanskrit | numeral | 0 / 0 | 0 | 44 / 61 |
| sanskrit | verb | 5 / 4 | 1 | 1278 / 1173 |
| sanskrit | pronoun | 0 / 0 | 0 | 28 / 12 |
| polish | noun | 39 / 39 | 33 | 853 / 856 |
| polish | proper_noun | 48 / 46 | 36 | 294 / 301 |
| polish | adjective | 17 / 17 | 16 | 70 / 53 |
| polish | verb | 32 / 31 | 20 | 414 / 310 |
| polish | pronoun | 0 / 0 | 0 | 53 / 6 |
| polish | numeral | 0 / 0 | 0 | 23 / 23 |
| polish | adverb | 5 / 5 | 5 | 37 / 37 |
| german | noun | 47 / 48 | 32 | 280 / 273 |
| german | numeral | 1 / 1 | 1 | 0 / 0 |
| german | proper_noun | 1 / 1 | 0 | 11 / 11 |
| german | adjective | 5 / 4 | 2 | 14 / 26 |
| german | verb | 4 / 4 | 3 | 4481 / 7329 |
| german | determiner | 0 / 0 | 0 | 39 / 34 |
| spanish | noun | 1 / 0 | 0 | 66 / 61 |
| spanish | adjective | 17 / 19 | 13 | 39 / 49 |
| spanish | verb | 23 / 23 | 22 | 381 / 360 |
| spanish | determiner | 0 / 0 | 0 | 12 / 12 |
| spanish | adverb | 0 / 0 | 0 | 4 / 4 |
| french | noun | 0 / 0 | 0 | 282 / 257 |
| french | adjective | 5 / 5 | 3 | 61 / 58 |
| french | verb | 15 / 17 | 13 | 204 / 197 |
| french | participle | 0 / 0 | 0 | 2 / 2 |
| french | determiner | 1 / 1 | 1 | 14 / 12 |
| french | adverb | 0 / 0 | 0 | 0 / 0 |
| italian | noun | 0 / 0 | 0 | 90 / 83 |
| italian | adjective | 1 / 3 | 1 | 48 / 50 |
| italian | verb | 18 / 17 | 15 | 787 / 723 |
| italian | participle | 0 / 0 | 0 | 3 / 3 |
| italian | determiner | 0 / 0 | 0 | 8 / 8 |
| italian | adverb | 0 / 0 | 0 | 8 / 7 |
| finnish | noun | 22 / 22 | 15 | 10806 / 8154 |
| finnish | pronoun | 2 / 2 | 0 | 423 / 390 |
| finnish | numeral | 0 / 0 | 0 | 271 / 250 |
| finnish | proper_noun | 23 / 26 | 9 | 1395 / 1361 |
| finnish | adjective | 11 / 9 | 8 | 638 / 456 |
| finnish | verb | 28 / 24 | 18 | 5499 / 5136 |
| finnish | adverb | 0 / 0 | 0 | 75 / 71 |
| finnish | postposition | 1 / 1 | 1 | 2 / 5 |
| turkish | noun | 4 / 4 | 2 | 219 / 141 |
| turkish | pronoun | 0 / 0 | 0 | 18 / 23 |
| turkish | numeral | 0 / 0 | 0 | 5 / 6 |
| turkish | proper_noun | 3 / 3 | 3 | 71 / 57 |
| turkish | adjective | 4 / 4 | 2 | 147 / 126 |
| turkish | verb | 8 / 7 | 4 | 356 / 341 |

Every language now has every part of speech its dictionary inflects: proper nouns
(English names choose `-ys`, `Kennedys`, where nouns choose `-ies`, so they have
grammars of their own), adverbs in their degrees, pronouns and numerals where the
tables give them, Italian articles as their spellings in order (`il|lo|l'`), Finnish
verbs and postpositions, Turkish verbs (928 forms each). Each crate's README says what
it leaves out and why (the Polish mobile person endings, which attach to any word
beginning a clause; English and French personal pronouns, a hand-written table, as the
dictionary gives only some of their forms).

Where the grammar is weak or below the floor, and why:

- **Latin, from the headword.** A headword doesn't write vowel length (`fox` for `fōx`);
  the grammar restores it by rules on the letters around each vowel (`-ātiō`, `dē-`, a
  diphthong), learned from every part of speech's words and reading which part a word is
  (`quīngēnī`, a numeral; `indigenus`, an adjective), and reads the three likeliest
  spellings. But a stem's own lengths are lexical, so a root its training words agree on
  (two or more, nine in ten) where the rules spell it otherwise is listed and read first
  (`ROOTS` in `marks.rs`). Every form of every training word votes on its root, one vote a
  word (a form-of page with the word whose table lists it), not only its lemma: on the
  development tenth nouns +0.61, on a tenth no decision looked at +0.89; adjectives +0.2. A root no other word shares stays a
  guess. The vowel-length rules learn from every part's words, proper nouns and adverbs
  too, which took nouns from 70.1% to 71.1%, adjectives from 87.3% to 87.5% and verbs
  from 76.9% to 77.5% on this tenth (on the development tenths verbs lost 0.41, within
  chance, and on tenth 9 0.61, within chance). Typed in full the same grammars reach
  92.9% (nouns), 99.2% (adjectives), 84.9% (verbs), and with the principal parts
  98.6–99.5%. The perfect passive is the phrase it
  is (`amātus sum`, `amātum esse`, `hortātus sum`), 74.6% right as typed from the headword.
- **Ancient Greek.** A circumflex on a diphthong's second letter (`ἀριθμοῦ`) was read as
  vowel length, which split declensions in two; read as the diphthong's, nouns went from
  133 to 87 declensions and +3.8 points, adjectives +3.1 (development tenth). The augment
  (a law where the form's first letters meet the stem: `ἐ‹ἀ → ἠ`), the perfect's
  reduplication (`%ε~κα`) and the augment behind a preverb (`ἀπο + ἐ → ἀπε`) are laws.
  The augment is one law for every vowel it meets, those few verbs show too (`ὑστέρουν`,
  `ηὔξανον`, `ἐνῴκουν`): verbs +1.3 points from the headword on the development tenth.
  A dictionary leaves a short α, ι or υ bare as often as it writes its breve; a second
  score, *compatible with stated length* (its table above), counts an answer that differs
  from such a form only by a length mark the word's table never contradicts. Top-1 stays
  the score. The perfect middle-passive subjunctive and optative are phrases (`λελυμένος ὦ`), each
  word keeping its own accent. What's left in the verbs is mostly stems: a verb's aorist
  or perfect stem (`ἀγγέλλω` → `ἠγγέλθην`) follows from no ending, so a new verb's is a
  guess; known verbs list it with the ending table it takes, and a principal part given
  fixes its stem (81.1%). A preverb kept in front moves the accent back only in a cell
  whose accent recedes, counting the optative's `-οι` long (`προφέροι`; Smyth §§ 169,
  425–426); a breathing stays at the word's start (`προοισθήσεσθαι`); `-εως`, `-εων`
  count short for the accent (`πόλεως`, § 163a); a form that needs an accent always has
  one. With the futures' and imperatives' invented cells gone, nouns went from 71.9% to
  74.8%, adjectives from 77.3% to 78.0%, verbs from 65.5% to 68.0%, and the verbs'
  irregular lines from 52.4% to 46.7%.
- **Turkish verbs.** Their suffix vowels follow the vowel before them as written: one law
  on the vowels and the space (` a e i o u ö ü ı`). Learned on every word it used to take
  `b`, `d`, `g`, `v` for triggers (some paradigms write a `t` where the others write `a` or
  `e`, and a class with a consonant read every letter); 32,526 forms were listed to patch
  it, and the grammar shipped was not the one scored. Now a class of vowels reads vowels:
  irregular lines 59.04% → 6.33% of the verbs, 352 listed forms.
- **Sanskrit.** The `n` → `ṇ` rule is a law (`तर्काणाम्`), and a noun's gender, given,
  takes it from 92.1% to 97.3%. The verbs are small (a tenth is ~300 words). Reading a
  root's tense pages (a perfect's, an aorist's) into its verb was tried: fewer classes
  (59 → 34), but 1.9 points lost, so they stay apart.
- **Closed classes** (pronouns, numerals, determiners, postpositions) and parts with fewer
  than 30 held-out words are a handful of words each, mostly listed: their headline is what
  their grammar does with its own words (*reproduced N of N*), beside a new word's score,
  each word left out of training in turn (Turkish pronouns 14.29%, Finnish pronouns 16.51%).
- **Polish nouns** lost Middle Polish (`pl-mid-decl-noun`) tables, which aren't the modern
  language's: on the development tenth −0.06 from the headword and −0.14 with the
  principal parts, the one loss this change was kept with.
- **Below the floor, beyond chance**, the floor learning from the same words as the
  grammar: German nouns (−1.02), Russian verbs (−0.91), English verbs (−0.56), French verbs
  (−0.59), Spanish verbs (−0.30), Finnish nouns (−0.22), Polish adjectives (−0.05), and of
  the newer parts Russian proper nouns (−2.83), Finnish pronouns (−3.21), Sanskrit numerals
  (−28.79) and Turkish pronouns (one held-out word). Spanish adjectives are within chance
  of it (−0.10), Finnish verbs above it (+0.94). It isn't the declension chosen by the
  ending: a classifier reading endings up to eight letters chooses no better by a point on
  German and Finnish nouns, English and French verbs or Spanish adjectives. Of 200 wrong
  German plurals, two in three are the plural class chosen wrong (a loanword's `-s`).
- **Russian** has no stress any more (stripped from input, never written).

## The generated code

A language crate has a module per part of speech. Excerpts from `russian`:

A paradigm: named after its commonest word, with the gender its words share, the stem
slots it builds through a shared ending table (`stems.rs`), then the cells that differ
from them, `~` for the stem, `derived` for a cell it takes from another. A paradigm
*like* another writes only what differs (`_` for the rest):

```rust
    // Приём: 37,690 words (указ, зонт, кот, зонтик, бортник, бочаг).
    declension!("приём", 37690, "~", [gender: Masculine];
    stem pl: "~- like приём";
    stem gen_sg: "~- like приём";
    nom: "~", _;
    noun_second_case: derived, _;
    ),
    // Полнота: 12,546 words (собака, буява, былица, масленица, царица, вата). Like Приём, except in 2 cells: gen_ pl, noun_second_case loc.
    declension!("полнота", 12546, "~а", [gender: Feminine], like Приём;
    stem lemma: "~- like полнота";
    stem gen_sg: "~- like полнота";
    gen_: _, "~";
    noun_second_case: _, derived;
    ),
```

An ending table: a slot's cells, in order, built on one stem. From `latin`, the third
declension's, which the consonant stems take (`stem gen_sg: "~- like ratiō"`: a slot is
named after the principal part it holds), and a word
that lists its stem with it (`irregular.rs`: `anas`, `anatis`… as the dictionary
writes it, `anit-`):

```rust
    // gen_sg like ratiō: 4,121 words.
    EndingTable {
        name: Cow::Borrowed("ratiō"),
        words: 4121,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ēs\t",
            "~is\t~um\t",
            "~ī\t~ibus\t",
            "~em\t~ēs\t",
            "~e\t~ibus\t",
            "~ēs\t",
            "\t\t",
        )),
    },
```

```text
anas	gen_sg	anit- like ratiō
```

An analytic form is the phrase it is, learned like any other form: a Latin deponent's
perfect system (`modulātus sum` … `modulātum esse`), the participle agreeing in number:

```rust
    // rest_ like modulor: 561 words.
        table: Cow::Borrowed(concat!(
            "~us sum\t~ī sumus\t",
            "~us es\t~ī estis\t",
            "~us est\t~ī sunt\t",
            ...
            "~um esse\t",
```

Where a `derived` cell comes from (`relations.rs`): the accusative is the genitive or the
nominative, by the word's animacy. From `latin`, a relation that changes the form, with
the rules on its ending that choose the change (`0`, `1`, `2`: the changes in order):

```rust
    relation!(ACC_SG, [GEN_SG, NOM_SG], [], none, false, None),

    relation!(IND_ACT_PERF_2_SG, [IND_ACT_PERF_1_SG], [("~iī", "~īstī"), ("~sum", "~es"), ("~ī", "~istī")], rules {
        "" => [2 4877, 1 563, 0 30],
        "m" => [1 563],
        "um" => [1 563],
        "ī" => [2 4877, 0 30],
        "iī" => [0 30, 2 14],
```

A cell no word (or too few) has is still built: by analogy with a pair of cells that
differ the same way. Greek has no future subjunctive; it is made from the future
indicative as the perfect subjunctive is from the perfect indicative:

```rust
    // FUTURE_SUBJ_ACT_1_SG, from FUTURE_IND_ACT_1_SG. Few or no words have it: changed as PERFECT_IND_ACT_1_SG is into PERFECT_SUBJ_ACT_1_SG.
    relation!(FUTURE_SUBJ_ACT_1_SG, [FUTURE_IND_ACT_1_SG], [("~ᾰ", "~ω")], rules {
        "" => [0 1124],
    } listed {}, true, Some((PERFECT_IND_ACT_1_SG, PERFECT_SUBJ_ACT_1_SG))),
```

Sound laws (`laws.rs`) are written in `sound-law`'s notation (`"target" => "replacement"
/ "before" _ "after"`) and compiled when the crate is built, each with the words whose
forms it gives and the forms it gets wrong (those are listed). Laws that are one law are
stated once: Russian `ы` → `и` after a velar or a hushing letter (seven laws, one per
letter, as learned), a captured letter (`{x}`) kept:

```rust
        // [к|г|х|ш|ч|ж|щ]+ы → +и: 12,996 words (собака, зонтик, бортник, бредник), 17 forms wrong.
        law0: "{x:[к|г|х|ш|ч|ж|щ]}+ы" => "{x}+и";
        // [щ|ц|ч|ш|ж|к|г|х]+ям → +ам: 84 words (ночь, помочь, печь, рожь), 6 forms wrong.
        law2: "{x:[щ|ц|ч|ш|ж|к|г|х]}+ям" => "{x}+ам";
```

Sanskrit `n` → `ṇ`, with what may come between and what may not follow:

```rust
        // न → ण after र, ष, ृ unless च, ज, ट, ठ, ड, ढ, ण, त, थ, द, ध, न, ल, श, स comes between, not before ्: 1,181 words (वृक्ष, समुद्र, तरंग, तीर), 1 forms wrong.
        law0: "न" => "ण" / "{t:[र|ष|ृ]}{a:![र|ष|ृ|च|ज|ट|ठ|ड|ढ|ण|त|थ|द|ध|न|ल|श|स]*}+{b:![र|ष|ृ|च|ज|ट|ठ|ड|ढ|ण|त|थ|द|ध|न|ल|श|स]*}" _ "" unless "" _ "{[्]}";
```

The start of a word too. From `ancient-greek`: the perfect copies the stem's first letter
(`%`), the augment is a law where the form's first letters meet the stem (`‹`), its
lengthening a map, and a preverb meets the augment as the dictionary's compounds show:

```rust
    maps {
        law0 = ["ἀ" => "ἠ", "ᾰ" => "η", "ᾱ" => "η", "ᾳ" => "η"];
    ...
        // ἐ‹ἀ → ἠ (ᾰ → η, ᾱ → η, ᾳ → η): 88 words (ἀγω, ἀγᾰπᾰω, ἀκουω, ἀγᾰθοποιεω), 0 forms wrong.
        law0: "^ἐ‹{x:[ἀ|ᾰ|ᾱ|ᾳ]}" => "{x|law0}";

    perfect_ind_act_1: "%ε~κᾰ", _, _;
    perfect_subj_pass_1: "%ε~γμένος ὦ", _, "%ε~γμένοι ὦμεν";

        ), // ανα + ἐ → ἀνε
```

The rules choosing a declension, each with its evidence (how many of the dictionary's
words with that ending take each declension), then the words no rule gets right, listed
by the declension they take (sorted into one lookup array when the crate is built):

```rust
        "ба" => [Полнота 241, Какао 10, Люлька 4, Порубка 1] regular,
        "ьба" => [Полнота 32, Люлька 4, Порубка 1] regular,
        "дьба" => [Полнота 6, Люлька 4] regular,
    ...
    listed {
        Приём => [
            "#абдалхан", "#авиаспорт", "#ага-хан", "#аер", "#азиат", "#айршир", "#алихан", "#аллес",
```

Proper nouns have grammars of their own, as they choose otherwise: from `english`,
a name in `-y` takes `-s` (`Kennedys`), where a noun takes `-ies`:

```rust
        "y" => [Hopewell 3091, Kelly 31, Douglas 1, Miles 1] regular,
        "ey" => [Hopewell 1366] regular,

    // Hopewell: 39,422 words (december, april, june, september, october, november).
    declension!("hopewell", 39422, "~";
    proper_noun: "~", "~s";
    ),
```

A part's cells are the language's. From `latin`, the subjunctive has no future:

```rust
/// Tense of a subjunctive: Latin has no future one (A&G §§ 184–196).
pub enum SubjunctiveTense {
    Present,
    Imperfect,
    Perfect,
    Pluperfect,
}
```

From `turkish`, a verb's 928 forms; the doubled converb (`gele gele`) is the optative's
third person written twice, a change of its own (`~` → `~ ~`), beside the verbs of
words whose second word is another verb's (`~ gElE`):

```rust
    // CONVERB_POS_PLAIN_DOUBLED, from OPTATIVE_POS_PLAIN___3SG.
    relation!(CONVERB_POS_PLAIN_DOUBLED, [OPTATIVE_POS_PLAIN___3SG], [("~", "~ EdE"), ..., ("~", "~ ~"), ...], rules {
        "" => [36 1879, 0 186, 31 33, 27 29, ...
```

From `finnish`, a verb of two words inflects its first and keeps the other, after it
(`pyydän anteeksi`, `en pyydä anteeksi`) or before it in the participles (`anteeksi
pyytävä`, `kiinni otettu`), as the dictionary's verbs put it, cell by cell:

```rust
pub(super) static KEPT: [flexion::Placement; 163] = [
    flexion::Placement::After,  // PRES_AFF_1SG
    ...
    flexion::Placement::Before, // PARTICIPLE_PRES_ACT
```

From `latin`, how a vowel typed without its macron is written, by the letter before it
and the letters after it (`#` is the word's start or end), and, read first, a root whose
words all write a vowel one way the rules don't (`ROOTS`):

```rust
        "#a" => ['a' 6208, 'ā' 289],
        "#act" => ['ā' 26, 'a' 11],
    ...
    "abbati" => 'ā',
```

From `ancient-greek`, the law of limitation's facts, and an accent pattern (where each
cell's accent goes before the law moves it):

```rust
    prosody: Some(flexion::Prosody {
        diphthongs: &["αι", "ει", "οι", "υι", "αυ", "ευ", "ηυ", "ου", "ωυ"],
        hiatus: "ϊϋ",
        long: "ηωἠἡὠὡᾀᾁᾐᾑᾠᾡᾱᾳῃῑῡῳ",
        short_finals: &["αι", "οι"],
        short_endings: &["εως", "εων"],
        ...
    }),

    // 1, `νῠμφη`: 1,865 words. Like 0 (`σημειον`), except in 1 cell.
    pattern!("νῠμφη", 1865, like 0;
    gen_: _, _, Ending;
    ),
```

And what no rule gives, as the dictionary writes it (a table: word, then its listed
stems and forms by cell). Latin `adiuvō`'s perfect `adiūvī` follows from no rule on
`adiuvō`:

```text
adiuvo	18	adiūvī	20	adiūvistī	22	adiūvit
```

## What it costs

A clean debug build of each crate, one at a time (one machine, `-j 4`; CI's numbers
are in its compile-cost job; every build's compiler peaked under 0.92 GB), and one call
(release: a word's candidates for one cell, over 30 words and their first 40 cells;
`cargo xtask bench <language> --pos <part>`, last measured on the grammars of PR #14),
on words the grammar was learned from and on held-out words:

| crate | source MB | build seconds | `.rlib` MB | one call, nouns | one call, verbs |
|---|---:|---:|---:|---:|---:|
| english | 0.5 | 2 | 52 | 9 / 9 µs | 10 / 10 µs |
| russian | 2.0 | 6 | 86 | 16 / 17 µs | 36 / 38 µs |
| latin | 1.5 | 5 | 94 | 21 / 23 µs | 32 / 40 µs |
| ancient-greek | 3.4 | 4 | 86 | 44 / 81 µs | 52 / 146 µs |
| sanskrit | 0.7 | 2 | 55 | 5 / 7 µs | 19 / 25 µs |
| polish | 1.2 | 4 | 76 | 13 / 25 µs | 13 / 17 µs |
| german | 1.2 | 5 | 69 | 12 / 22 µs | 16 / 24 µs |
| spanish | 0.5 | 2 | 48 | 4 / 4 µs | 9 / 12 µs |
| french | 0.3 | 1 | 53 | 4 / 4 µs | 6 / 6 µs |
| italian | 0.4 | 2 | 55 | 4 / 4 µs | 6 / 11 µs |
| finnish | 2.1 | 5 | 84 | 16 / 16 µs | – |
| turkish | 0.9 | 3 | 56 | 8 / 9 µs | – |

The crates are 14.56 MB of source (15.97 before PR #21): 11.88 MB for the parts of speech
they had before PR #19 and 2.68 MB for its new ones, most of them Finnish verbs and names
(Turkish verbs are 0.55 MB, 1.62 before their vowel law read only vowels). Ancient Greek's
verbs, 489 cells each, are most of its size: their paradigms (0.6 MB, 278 conjugations)
and their irregular forms (0.9 MB: 26,036 forms no paradigm and listed stem give, 27,750
before PR #21). Nothing is computed
before the first answer, and the same entries always give the same crate, byte for byte.

## How the grammar is learned

Everything below is learned from the dictionary's inflection tables, the same way for
every language, and kept only where it pays for itself: what an item costs to write
down (its letters and references, in bits) against what it saves in listing the words
it describes (`crates/flexion-learn/src/bits.rs`).

- **Paradigms.** A word's forms are aligned on the letters they all keep (the stem
  pieces); what's left is a pattern per form: `~а`, `~о~` (a vowel the other forms drop),
  `ge~t`. Words with the same patterns share a paradigm, named after its commonest word
  that no sense marks vulgar or offensive (the dumps give no word frequencies: commonest
  means in the most dictionaries, with the most senses). A word missing some forms joins
  the fullest paradigm that builds the forms it has. A paradigm states the inherent
  features its words share (`[gender: Neuter]`), and is *like* the commoner paradigm it
  shares the most cells with: it writes only the cells that differ (`_` for the rest). It
  may be like it through a *view*: one feature's value read as another (a Latin deponent
  is like `agitō` with its active cells read as the passive ones: `like Agitō as
  ACT_AS_PASS`), or with something added after every pattern it reads there (an
  *affix*: a Russian reflexive is its plain verb with `~я`, `~ь` after a vowel, the stem's
  last piece their `с`: `like Играть with "~ь", "~я" after "йлмть"`). A paradigm of
  more than one word is kept where it costs fewer bits than
  listing the forms the next paradigm doesn't build; a word whose table only another
  paradigm nearly builds is listed there. A cell whose form is another cell's for nearly
  every word is that cell's, stated once (Greek middle = passive outside the aorist and
  future).
- **Stems and ending tables.** A part of speech's cells fall into stem slots, learned
  from where words' stems change together (Greek verbs: the twelve tense stems the
  dictionary's own conjugation template has). Per slot, the ending tables paradigms share
  are named after their commonest word; a word the paradigms don't build lists one stem
  per slot and the table that builds on it, not every form (`αγοραζω  perfect  ἠγορᾰσ-
  like ἐλπω`: ἀγοράζω builds its perfect on `ἠγορᾰσ-` with ἐλπω's endings). A form the
  caller gives fixes its slot's stem.
- **Sound laws.** A built form marks where its stem meets its ending (`+`). Where a word's
  paradigm, or a more general one, would build its forms but for a change there, the
  change is a law: Russian `[к|г|х|ш|ч|ж|щ]+ы → +и`, Greek `γ+σ → +ξ`, `κ+θ → +χθ`. A law
  can also change a letter of the ending by the nearest of some letters before it (a
  tier): Sanskrit `न → ण` after `र`, `ष`, `ृ` unless a dental, palatal or retroflex comes
  between. Which letters make the change, block it, or stop it after it, is learned. A
  law can also change a copied letter (reduplication, `%`): Greek copies `φ` as `π`
  (`πεφίληκα`); or join a form's first literal with the stem's first letters (`‹`): the
  Greek augment lengthens a vowel (`ἐ‹ἀ → ἠ`, `ἐ‹αἰ → ᾐ`: `ἦγον`, `ᾔτουν`), and the
  same law takes the letter written without its breathing (inside a compound). A law
  is kept when it gives forms of five or more words in two or more cells and breaks
  fewer than one in twenty of the forms it gives; the words it explains
  join the more general paradigm, and the forms it breaks are listed. A law may read its
  own earlier output and map a class of letters by the class letter that triggers it, so
  vowel harmony through stacked suffixes is one law: Turkish `I` → ı/i/u/ü and `A` →
  a/e by the word's last vowel, Finnish `A` → a/ä with `e`, `i` transparent; endings then
  print with class letters (`~lAr`). A class can copy the vowel before it: Finnish `V`,
  the illative `talo-Vn` → `taloon`, `maa-hVn` → `maahan`, and the possessive `-Vn`. A
  law can change a letter inside the stem, by what follows it, in the stems a paradigm
  marks as alternating (`ˇ`): Finnish consonant gradation (`katu`, `kadun`: `t → d`
  before a closed syllable; `kukka`, `kukan`) and its inverse (`hammas`, `hampaan`) are
  such laws, so `katu`, `itu`, `veto` and `otto` (`oton`) share a paradigm. Contexts grow
  one letter at a time while a law breaks too much, and every law is checked on held-out
  words. Laws run in [`sound-law`](crates/sound-law), printed in its notation and compiled
  when the crate is built (a law that doesn't compile is a compile error). A class letter
  goes on every spelling a cell lists (Finnish `~sellAAn|~sellAnsA`), not its first only.
- **Relations.** Each cell's form is told from another cell's (the one that predicts it
  best: a tree on the lemma's cell), its end changed by rules read off that form's ending
  (Latin `amāvī` → `amāvistī`). They are learned after the sound laws, and a change whose
  new ending is written in class letters goes through them: Turkish "my" is one change,
  `+Im` (`evim`, `kızım`, `gölüm`, `okulum`), where it was a change per vowel. A
  paradigm's cell that a relation with one change tells from a cell of the same stem
  slot is `derived` rather than written where that costs fewer bits (Finnish `talossani`
  is `talossa` and `-ni`, for every noun). Where a feature of the word decides which
  cell (Russian: the accusative is the genitive of animate nouns, the nominative of
  inanimate ones), the relation is by that feature, and the feature is a choice of its
  own; where one cell gives the form whatever the feature is, the feature has no say
  (Italian `parli`, the polite imperative, is the subjunctive's third person for every
  verb). A paradigm takes the cells none of its words has from its relations (`derived`),
  and a word whose forms are listed lists only its principal parts: its other forms are
  told from them, where that does as well as its paradigm. A cell too few words have is
  told by analogy: from the cell that differs from it as another pair of cells does,
  with that pair's change. Every word gets a form in every cell, attested or not.
- **Every word.** Where a part of speech has far more words than its structure needs
  (Finnish nouns: ~114,000), its paradigms, relations and laws are learned from the
  commonest (6,000), word by word; then every word takes the paradigm that builds the
  most of its forms, teaches the rules that choose one, and lists what the grammar still
  gets wrong. Every dictionary word gets its own forms.
- **Choices.** Which paradigm a word takes is a list of rules on its ending: the longest
  rule the word has decides, with how many of the dictionary's words with that ending
  take each paradigm. A rule is kept only when it describes its words in fewer bits
  than the broader rule does, by more than the rule costs (minimum description length). Words no rule gets
  right are listed. A rule's status follows Yang's Tolerance Principle, judged as a learner
  meets it: on the 250, 500, 1,000 and 2,000 commonest words (in the most dictionaries,
  with the most senses) that have its ending; a rule with few enough exceptions there is
  productive (`regular`, printed on the rule); otherwise speakers vary (`unsettled`).
- **Compounds and prefixes.** A word written in parts inflects its last part or each
  part (Russian `диван-кровать`). A word the grammar doesn't list that ends in a listed
  word takes that word's listing, its front kept (Finnish `aavameri` inflects as `meri`,
  and its forms aren't listed): every listed word from some length on, where nine in ten
  of the dictionary's words ending in an irregular word that long inflect as it (Finnish
  five letters; none in English, Russian or German), and, of the shorter ones, each word
  whose own compounds do (`heads.rs`: German `Schein` for `Fahrschein`, `Wein` for
  `Schaumwein`). German verbs inflect behind their prefixes: separable ones go where the
  form puts them (`fing an`), inseparable ones stay in front and take off the
  participle's `ge-` (`verhindert`). The prefixes, and what the participle drops, are
  learned.
- **Accent.** Where a language writes it (Ancient Greek), each cell has a rule placing the
  accent (where the lemma has it, on the ending, as far back as allowed, or on the word's
  last or next-to-last syllable) and the law
  of limitation moves it and picks acute or circumflex by the syllables' length. Which
  endings take the circumflex, and where a final `-οι` counts long (the optative), are
  learned.
- **Spelling.** Words are read in Unicode's composed form (NFC), so a letter typed with
  its marks in any order is the same letter. A word is found however it is typed:
  without vowel length (`rosa`, `λυω`), without `ё`. Rules on the letters around each
  vowel restore the marks (`-ātiō`, `dē-`), learned once for the language from every
  part of speech's words (`marks.rs`: a root's length shown in a verb tells it in its
  noun), and the three likeliest spellings are read, over every vowel at once; the
  dictionary's words that the rules don't spell are listed, a root whose words (two or
  more) all write a vowel one way the rules don't is listed and read first (Latin words
  beginning `amico` write `amīc-`), and the answer's probability
  says how much of the spelling was a guess. A circumflex is vowel length on a single
  vowel (`σῦς`), not on a diphthong's second letter (`ἀριθμοῦ`).
- **Phrases.** A form the dictionary writes as a phrase is learned like any other: Latin
  `amātus sum`, the participle agreeing in number (`amātī sumus`), Greek `λελυμένος ὦ`,
  each word keeping its own accent. Where the dictionary's table only gives the recipe
  (the Latin perfect passive: the participle and a form of `sum`), the forms are written
  out from it (Allen & Greenough §§184–196; Smyth §§599, 696).
- **Irregular forms.** Whatever no rule gives is listed, as the dictionary writes it.
- **Calibration.** Probabilities are sharpened by one power per part of speech, fitted on
  a tenth of the words the grammar didn't learn from, typed as their headwords; an answer
  of a status whose answers are right less often than they say keeps only the share it
  earns (`trust`), the rest is "none of these".

The trainer builds the same values the crates hold, and prints them; a test prints
grammars learned from real entries, compiles them, and checks that they answer exactly
as the grammars they were printed from.

## Layout

- `crates/flexion`: the runtime: the grammar's types and how they answer.
- `crates/flexion-learn`: the dataset-neutral morphological learner and evaluator.
- `crates/flexion-train`: the Wiktionary/Kaikki trainer: extraction, build pipeline,
  caching, and crate printing.
- `crates/flexion-configs`: what the trainer knows about each language: its features,
  cells and Wiktionary's tags, and its README's introduction.
- `crates/sound-law`: sound-law programs.
- `languages/*`: the generated crates.
- `xtask`: `cargo xtask extract|build|readme|try|inspect <language>`.

## Building a language

```sh
cd flexion
cargo xtask extract russian   # read ~/.cache/flexion/dumps/Russian.jsonl
cargo xtask build russian     # learn, measure, and write languages/russian
cargo xtask build all --lanes 2   # every language, two at a time
```

A build saves what it learned and measured in `target/build-cache/`: built again with only
the printer changed, it reprints from there without learning again.

## License

The code is MIT or Apache-2.0. The generated grammars are derived from Wiktionary and are
licensed under CC BY-SA 4.0 (see each crate's `DATA-LICENSE.md`).
