# polish

Polish inflection for **any** Polish word, attested or not: noun declension,
adjectives, and verbs (non-past, past and conditional by person and gender,
imperative, participles), each with how sure the grammar is and why.

```rust
use polish::*;

assert_eq!(noun("kot", Case::Genitive, Number::Singular), "kota");
assert_eq!(noun("ręka", Case::Locative, Number::Singular), "ręce");
assert_eq!(non_past("czytać", Person::First, Number::Singular), "czytam");
assert_eq!(past("czytać", Person::First, Agreement::Feminine), "czytałam");
```

Whether a masculine noun's genitive takes `-a` or `-u` can't be told from its
spelling; the grammar says how sure it is, and a form you know settles it:

```rust
use polish::*;

for c in Noun::new("blorp").candidates((Case::Genitive, Number::Singular)) {
    println!("{c}");
}
let blorp = Noun::new("blorp").given((Case::Genitive, Number::Singular), "blorpu");
assert_eq!(blorp.form((Case::Locative, Number::Singular)), "blorpie");
```

Left out: the mobile person endings (`żebym`, `kiedyś`, `gdzieśmy`). The
dictionary gives the same six forms on conjunctions, adverbs and particles,
but they attach to whatever word begins the clause: they are no inflection of
those words.

## How it works

This crate is Polish inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's
Polish entries. Each part of speech is a module under `src/`, and has what its
grammar needs of:

- `paradigms.rs`: how words inflect, one table per paradigm, named after a word that
  follows it, with a pattern per form (`~`: the stem, then what follows it;
  `derived`: another cell's form, changed);
- `relations.rs`: which cell each cell's form is told from, and the rules on that
  form's ending that change it;
- `laws.rs`: sound laws where a stem meets its ending or a literal before it (along a
  tier, on a copied letter, or on a class letter an ending writes: harmony), each
  with the words whose forms it gives and the forms it gets wrong;
- `rules.rs`: which paradigm a word takes, as rules on its ending, each with how many
  of the dictionary's words with that ending follow each paradigm, and the words no
  rule gets right, listed;
- `compounds.rs`: whether a word written in parts inflects each part;
- `heads.rs`: the words a word ending in one inflects as, its front kept (compounds);
- `stems.rs`: the stem slots (the cells a word builds on one stem, learned from the
  words that put different stems in different cells) and the ending tables paradigms
  share over a slot, each named after its commonest word;
- `irregular.rs`: what no paradigm gives a word: the stem it lists for a slot, built
  with an ending table, and the forms no stem gives;
- `gender.rs`: a word's gender, which decides which cell some cells' forms
  come from.

A word the dictionary lists gets its own forms. Any other word gets the paradigm its
ending suggests, with a probability that says how often such a guess is right, and the
reason (the rule and its counts).

## The grammar

| | words | paradigms | sound laws | rules | listed words | irregular forms | listed by relations |
|---|---:|---:|---:|---:|---:|---:|---:|
| noun | 35349 | 291 | 38 | 1861 | 6420 | 820 | 25 |
| proper_noun | 15021 | 128 | 52 | 609 | 1310 | 300 | 26 |
| adjective | 12565 | 20 | 17 | 321 | 332 | 65 | 6 |
| verb | 11445 | 118 | 33 | 687 | 649 | 530 | 21 |
| pronoun | 28 | 6 | 0 | 6 | 18 | 44 | 3 |
| numeral | 40 | 16 | 0 | 12 | 16 | 23 | 0 |
| adverb | 674 | 8 | 7 | 19 | 31 | 36 | 0 |

*Words*: the dictionary's words the grammar is learned from. *Sound laws*: changes
where a stem meets its ending (or farther, along a tier). *Rules*: the endings that
choose a paradigm. *Listed words*: words no rule gets right, listed with their paradigm.
*Irregular forms*: forms no paradigm gives, listed. *Listed by relations*: the words the
relations' rules get wrong, listed with the change they take.

## How well it does

Word families were assigned to tenths by hashing each family's smallest key. The
grammar scored here learned from eight tenths, was calibrated on one, and was asked
for every listed form of the remaining tenth's words, typed as dictionary headwords.
The shipped grammar learned from all ten tenths; sealed families are in none of them.
*Top-1*: its first answer is
right; *top-3*: the right answer is among its first three. *Calibration error*: how far
its stated probabilities are, on average, from how often it is right (0 is perfect).
The lemma's own form isn't scored where it is the letters typed (it is the input); where
it isn't (vowel length the headword doesn't write) it is scored, and also apart (*lemma
spelling*). After top-1, its 95% interval, resampling words. *Lemma in full*: top-1 typed
with every mark the dictionary's table writes, and said to be so (`spelled_in_full`).
*Principal parts given*: top-1 of the other forms, given the dictionary's principal
parts. *Features given*: top-1 from the headword, told the word's inherent features
(its gender, as `.gender(…)` tells it). *Among the candidates*: the right answer is
among its answers at all. *Every cell right*: the share of words with every form right.
*Coding cost*: bits per form, −log₂ of the probability it gives the right answer, at
most what listing the form costs (5 bits per letter plus 5 for the form's end), which
is also what a form it doesn't give costs. *1 / 2 / 3 forms given*: top-1 of the other
forms, given the fully marked lemma and the first 1, 2 or 3 attested non-lemma cells
in a deterministic shuffle for that word. Each count includes only words with at
least one further non-lemma cell to score.
*Seen* and *unseen cells*: top-1 on the cells some training word of the word's
paradigm has a form in, and on the others, derived
from other cells (with the number of forms). *Floor*: the CoNLL–SIGMORPHON 2017
shared task's non-neural baseline (letters only), and on the unseen cells. *Against the
floor*: the grammar's letters right less the floor's, on the same forms, with its 95%
interval (resampling words). *Any listed form*: top-1 where any of the forms the
dictionary lists in the cell counts. *Ceiling among held-out words*: the most any grammar
could get right, held-out words typed alike getting one answer per cell (homographs
among the training words aren't counted). *On a training word / new root*:
top-1 of the held-out words that are a training word with a prefix or a compound's front
before it, and of the rest. *Own / form-of / alt-of*: top-1 of the held-out entries that
are words of their own, another word's form (a participle, a comparative) and another
word's spelling, with their number of words. *Phrases*: top-1 on the forms the dictionary
writes as phrases (the Latin perfect passive, `amātus sum`). *Irregular lines*: the share of the
dictionary's words the grammar lists a form or a stem of. The held-out tenth was looked at while the trainer was being
developed (changes are judged on another tenth since PR #16). A closed class (pronouns,
numerals, determiners, adpositions) and a part of speech with fewer than 30 held-out words
is judged first on its own words: its top-1 is *reproduced*, the shipped grammar's right
forms of the forms of its own words, then *a new word*, top-1 with each word left out of
training in turn (a tenth at a time when more than ten words are asked). A part
with no held-out words has no other score (–).

| | held-out words | forms | top-1 | top-3 | among the candidates | every cell right | calibration error | coding cost (bits per form, at most the form's listing) | lemma in full | principal parts given | 1 / 2 / 3 forms given (words) | features given | seen cells | unseen cells | floor (unseen) | against the floor | any listed form | ceiling among held-out words | on a training word / new root | lemma spelling | own / form-of / alt-of | phrases | irregular lines |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| noun | 3726 | 41304 | **93.56%** (93.0–94.1) | 98.75% | 98.85% | 77.00% | 0.004 | 0.701 | 93.56% | 95.85% | 95.51 (3724) / 95.95 (3724) / 96.28 (3722) | 96.52% | 93.55% (41286) | 100.00% (18) | 93.58% (100.00%) | -0.03 (-0.45…+0.37) | 93.83% | 99.27% | 95.54% / 93.21% |  | 92.76% (2911) / 98.50% (755) / 85.83% (60) |  | 1.70% |
| proper_noun | 1656 | 20064 | **93.75%** (93.0–94.5) | 99.02% | 99.04% | 81.40% | 0.011 | 0.641 | 93.75% | 95.03% | 95.93 (1655) / 97.22 (1655) / 97.64 (1655) | 94.76% | 93.80% (19953) | 83.78% (111) | 94.03% (86.49%) | -0.28 (-0.91…+0.33) | 93.91% | 97.15% | 97.20% / 93.22% |  | 93.83% (1652) / 7.69% (1) / 66.67% (3) |  | 1.48% |
| adjective | 1300 | 76843 | **99.86%** (99.7–100.0) | 99.92% | 99.92% | 98.54% | 0.001 | 0.036 | 99.86% |  | 99.89 (1300) / 99.89 (1300) / 99.91 (1300) |  | 99.86% (76843) |  | 99.98% (0.00%) | -0.12 (-0.30…-0.02) | 99.86% | 100.00% | 99.97% / 99.82% |  | 99.94% (1099) / 99.48% (187) / 98.31% (14) |  | 0.37% |
| verb | 1201 | 51559 | **97.05%** (96.3–97.8) | 98.96% | 98.96% | 90.09% | 0.012 | 0.612 | 97.05% | 98.16% | 98.14 (1201) / 98.57 (1201) / 98.78 (1201) | 96.97% | 97.05% (51553) | 66.67% (6) | 97.67% (33.33%) | -0.62 (-1.17…-0.12) | 97.28% | 99.76% | 98.23% / 96.85% |  | 97.26% (1191) / 100.00% (1) / 66.67% (9) |  | 2.71% |
| pronoun | 4 | 236 | **reproduced 1550 of 1550**; a new word 40.45% (28 words, by tenth) | 75.85% | 75.85% | 75.00% | 0.237 | 8.940 | 75.85% |  | 80.60 (4) / 80.70 (4) / 80.80 (4) |  | 75.85% (236) |  | 75.85% (0.00%) | +0.00 (+0.00…+0.00) | 75.85% | 100.00% | 0.00% / 75.85% |  | 75.85% (4) / – / – |  | 60.71% |
| numeral | 5 | 20 | **reproduced 329 of 329**; a new word 30.70% (40 words, by tenth) | 60.00% | 60.00% | 40.00% | 0.394 | 21.610 | 40.00% |  | 80.00 (5) / 90.00 (5) / 100.00 (5) |  | 40.00% (20) |  | 60.00% (0.00%) | -20.00 (-60.00…+0.00) | 40.00% | 100.00% | 0.00% / 40.00% |  | 40.00% (5) / – / – |  | 20.00% |
| adverb | 69 | 138 | **97.10%** (92.8–100.0) | 97.10% | 97.10% | 97.10% | 0.002 | 1.488 | 97.10% | 100.00% | 100.00 (69) / – (0) / – (0) |  | 97.10% (138) |  | 97.10% (0.00%) | +0.00 (-4.35…+4.35) | 97.10% | 100.00% | 100.00% / 97.06% |  | 97.01% (67) / – / 100.00% (2) |  | 5.34% |

## Where the errors are

The held-out forms the grammar gets wrong from the headword, by what went wrong, as a share
of them: *class*, the right form is among its answers but another paradigm's comes first;
*marks*, the right letters but for a mark the spelling folds (a vowel's length, a
breathing; not a letter written with a combining mark, as a Devanagari vowel sign);
*accent*, the right letters with the accent wrong; *stem* and *ending*, wrong letters
inside the stem or after it; *variant*, another of the forms the dictionary lists comes
first; *homograph*, another dictionary word spelled the same has that form; *gap*, no form
at all. *By block*: the mean of each group of cells' top-1, so a group of many cells
doesn't outweigh the rest; a group with fewer than 30 held-out forms is left out of it and
named below. *Reproduced*: the shipped grammar on the dictionary's own words (at most
3,000), from the headword; *complete*: of those words' cells, the dictionary's or not, the
share with a form.

| | wrong forms | class | marks | accent | stem | ending | variant | homograph | gap | by block | reproduced | complete |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| noun | 2662 | 69% | 0% | 0% | 4% | 11% | 4% | 11% | 0% | 93.56% | 98.57% | 100.00% |
| proper_noun | 1255 | 45% | 0% | 0% | 2% | 6% | 3% | 45% | 0% | 93.75% | 96.96% | 100.00% |
| adjective | 108 | 43% | 0% | 0% | 3% | 55% | 0% | 0% | 0% | 89.68% | 100.00% | 100.00% |
| verb | 1522 | 57% | 0% | 0% | 13% | 14% | 8% | 8% | 0% | 96.53% | 99.48% | 100.00% |
| pronoun | 57 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 75.85% | 100.00% | 100.00% |
| numeral | 12 | 33% | 0% | 0% | 0% | 67% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| adverb | 4 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 97.10% | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 99.89% (76681), comparative 85.19% (81), superlative 83.95% (81)
- verb: non_past 95.22% (7138), past 97.92% (17845), conditional 97.74% (17875), imperative 92.74% (3554), impersonal 97.98% (1191), participle 97.04% (1554), adverbial_participle 95.69% (1207), verbal_noun 97.91% (1195)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 38 / 39 | 28 | 820 / 734 |
| proper_noun | 52 / 49 | 39 | 300 / 300 |
| adjective | 17 / 17 | 16 | 65 / 46 |
| verb | 33 / 26 | 19 | 530 / 488 |
| pronoun | 0 / 0 | 0 | 44 / 2 |
| numeral | 0 / 0 | 0 | 23 / 12 |
| adverb | 7 / 6 | 6 | 36 / 37 |

- noun: only the shipped grammar's: `[k|l|g]+y → +i`, `ł+i → +l`, `[ch|j]+ze → +u`, `j+ie → j+u`, `s+l → +śl`, `ci+i → ci+`, `pi+n → p+n`, `uj+i → u+i`, `we+e → we+`, `ia+ → i+e after [c|m|w] before [ś|ź]`. Only the scored grammar's: `k+y → k+i`, `e → ∅ after [b|c|d|f|j|l|m|n|p|r|s|t|w|z|ł|ż] in alternating stems (ˇ), before +c..., +[i|n|z], +[t|ł]., [c|n|p]+[a|e|i|o|u|y|ó|ą|ę], [k|m|z|ż]+., l+e., l+i, l+o.., r+u`, `[l|g]+y → +i`, `ó → o after [b|d|h|i|k|m|n|p|r|w|z|ł] in alternating stems (ˇ), before +.., .+.$, .+.[c|e|i|m|w], .z+.`, `ie → ∅ after [g|k|p|w] in alternating stems (ˇ), before +c..., +n, +ł., [c|z]+[a|e|i|o|u|y|ó|ą|ę], [l|p|s]+., r+., r.+.`, `[h|j]+ze → +u`, `zn+ie → +źnie`, `ą → ę after [r|z] in alternating stems (ˇ), before b+.`, `te+e → te+`, `zi+i → zi+`, `ór+zy → ór+y`.
- proper_noun: only the shipped grammar's: `ó → o after [b|c|d|g|h|i|j|k|m|n|p|r|t|w|z|ł] in alternating stems (ˇ), before +.., d+.., [g|l|w|z]+., j+.$, j+..$, j+..[h|i], r+., rz+., t+[a|e|i|o|u|y|ó|ą|ę]`, `[i|u|e]+ie → +`, `łk+ie → ł+ce`, `ug+ie → u+dze after a vowel earlier in the stem`, `jk+ie → j+ce`, `rz+ie → rz+u`, `ód+a → +oda`, `[im|uz]+u → +ie`, `ąd+u → ąd+zie`, `[nn|oz]+u → +ie`, `dz+ie → dz+u`, `id+u → id+zie`, `yz+u → yz+ie`. Only the scored grammar's: `∅ → i after [g|k|m|w] in alternating stems (ˇ), before +e`, `ó → o after [b|d|g|h|i|j|k|m|n|r|t|w|z|ł] in alternating stems (ˇ), before +.., d+.[^a|e|i|o|u|y|ó|ą|ę], [g|l|w|z]+., j+.$, j+..$, j+..[h|i], r+., rz+.`, `tk+ie → t+ce`, `ng+ie → n+dze`, `ug+ie → u+dze`, `og+ie → o+dze after a vowel earlier in the stem`, `ż+ie → ż+u`, `oz+u → oz+ie`, `[ąd|id]+u → +zie`, `[im|nn|uz]+u → +ie`.
- adjective: only the shipped grammar's: `s → ś after [a|e|i|o|u|y|ę] in alternating stems (ˇ), before +.e..., +.i, .+i`. Only the scored grammar's: `s → ś after [a|e|i|o|u|y|ę] in alternating stems (ˇ), before +[c|n]i, +l, .+i`.
- verb: only the shipped grammar's: `ow → uj after [b|c|d|f|g|h|i|j|k|l|m|n|p|r|s|t|u|w|z|ł|ż]; yw → uj after [b|c|d|m|n|p|r|s|t|w|z|ł]; n → ń after [a|e|i|o|t|y]; t → cz after [o|p|ą]; k → cz after [a|u] in alternating stems (ˇ), before +$, +[c|m|ę]`, `[l|z|c]+io → +o`, `z → ż after [a|i|o|ą|ę] in alternating stems (ˇ), before +$, +c..$, +[e|m|o|ą|ę]`, `s+c → s+zc`, `in+ij → i+ń`, `un+ij → u+ń`, `ai+j → a+j`, `ai+o → a+jo`, `ai+ą → a+ją`, `s+cz → s+zcz`, `or+ej → or+z after a vowel earlier in the stem`, `l+y → l+i`, `y+cz → y+ż`, `y+k → y+g`. Only the scored grammar's: `ow → uj after [b|c|d|f|g|h|i|j|k|l|m|n|p|r|s|t|u|w|z|ł|ż]; yw → uj after [b|c|d|m|n|p|r|s|t|w|z|ł]; n → ń after [a|e|i|o|y]; t → cz after [o|p|ą]; k → cz after a in alternating stems (ˇ), before +$, +[c|m|ę]`, `[l|z|c|j]+ie → +e`, `[l|z]+io → +o`, `z → ż after [a|i|o|ą] in alternating stems (ˇ), before +$, +[c|e|m|o|ą|ę]`, `[s|r]+ej → +z`, `i+n → +n after a vowel earlier in the stem`, `c+n → +tn`.
- adverb: only the shipped grammar's: `g+e → +że`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 15992 | 1082452 |
| proper_noun | 9550 | 855985 |
| adjective | 1786 | 70805 |
| verb | 11037 | 1096131 |
| pronoun | 818 | 30950 |
| numeral | 920 | 34859 |
| adverb | 471 | 16268 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract polish
cargo xtask build polish
```
