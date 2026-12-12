# italian

Italian inflection for **any** Italian word, attested or not: noun plurals,
adjective and participle agreement, and the whole simple conjugation
(indicative, subjunctive, imperative, gerund, participles), each with how sure
the grammar is and why.

```rust
use italian::*;

assert_eq!(noun("uomo", Number::Plural), "uomini");
assert_eq!(noun("città", Number::Plural), "città");
assert_eq!(adjective("bello", Gender::Feminine, Number::Plural), "belle");
assert_eq!(verb("finire", Tense::Present, Person::First, Number::Singular), "finisco");
assert_eq!(verb("prendere", Tense::PastHistoric, Person::First, Number::Singular), "presi");
assert_eq!(agreeing_participle("scrivere", Gender::Feminine, Number::Singular), "scritta");
assert_eq!(before_noun("bello", Gender::Masculine, Number::Plural, "occhi").as_deref(), Some("begli"));
```

Forms are written in standard spelling, with an accent only on a final
stressed vowel (`città`, `prenderò`) and on the monosyllables that take one
(`dà`, `può`).

Left out: pronouns. Their dictionary entries give no forms but the
possessive (`io`, `mio`), which the determiners already decline.

## How it works

This crate is Italian inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's
Italian entries. Each part of speech is a module under `src/`, and has what its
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
- `prefixes.rs`: prefixes a word inflects behind, separable or not;
- `compounds.rs`: whether a word written in parts inflects each part;
- `heads.rs`: the words a word ending in one inflects as, its front kept (compounds);
- `stems.rs`: the stem slots (the cells a word builds on one stem, learned from the
  words that put different stems in different cells) and the ending tables paradigms
  share over a slot, each named after its commonest word;
- `irregular.rs`: what no paradigm gives a word: the stem it lists for a slot, built
  with an ending table, and the forms no stem gives.

A word the dictionary lists gets its own forms. Any other word gets the paradigm its
ending suggests, with a probability that says how often such a guess is right, and the
reason (the rule and its counts).

## The grammar

| | words | paradigms | sound laws | rules | listed words | irregular forms | listed by relations |
|---|---:|---:|---:|---:|---:|---:|---:|
| noun | 58807 | 24 | 0 | 993 | 2071 | 83 | 0 |
| adjective | 25028 | 12 | 1 | 292 | 495 | 50 | 0 |
| verb | 12393 | 110 | 14 | 429 | 374 | 770 | 71 |
| participle | 7738 | 2 | 0 | 6 | 2 | 3 | 0 |
| determiner | 42 | 4 | 0 | 6 | 8 | 7 | 0 |
| adverb | 7 | 1 | 0 | 1 | 5 | 6 | 0 |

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
| noun | 6123 | 6123 | **96.05%** (95.6–96.5) | 99.56% | 99.77% | 96.05% | 0.007 | 0.345 | 96.05% |  | – (0) / – (0) / – (0) | 96.54% | 96.05% (6123) |  | 95.28% (0.00%) | +0.77 (+0.31…+1.21) | 96.23% | 99.84% | 96.55% / 95.76% |  | 96.04% (5609) / 98.07% (207) / 94.79% (307) |  | 0.19% |
| adjective | 2600 | 7794 | **98.79%** (98.4–99.2) | 99.90% | 99.90% | 98.12% | 0.012 | 0.119 | 98.79% | 99.73% | 99.56 (2597) / 99.85 (2556) / 97.56 (41) |  | 98.79% (7790) | 100.00% (4) | 98.50% (100.00%) | +0.30 (-0.03…+0.63) | 98.81% | 100.00% | 99.34% / 98.54% |  | 98.78% (2484) / 100.00% (37) / 98.72% (79) |  | 0.20% |
| verb | 1324 | 72283 | **98.29%** (97.7–98.8) | 99.37% | 99.37% | 94.56% | 0.009 | 0.328 | 98.29% | 99.16% | 99.05 (1322) / 99.37 (1322) / 99.45 (1322) | 98.28% | 98.29% (72283) |  | 98.82% (0.00%) | -0.53 (-0.80…-0.30) | 98.38% | 99.90% | 98.29% / 98.29% |  | 98.43% (1223) / 100.00% (5) / 96.43% (96) |  | 1.79% |
| participle | 825 | 2475 | **100.00%** (100.0–100.0) | 100.00% | 100.00% | 100.00% | 0.000 | 0.000 | 100.00% |  | 100.00 (825) / 100.00 (825) / – (0) |  | 100.00% (2475) |  | 100.00% (0.00%) | +0.00 (+0.00…+0.00) | 100.00% | 100.00% | 100.00% / 100.00% |  | 100.00% (6) / 100.00% (818) / 100.00% (1) |  | 0.03% |
| determiner | 11 | 29 | **reproduced 108 of 108**; a new word 87.96% (42 words, by tenth) | 89.66% | 89.66% | 72.73% | 0.075 | 2.456 | 89.66% |  | 83.33 (9) / 66.67 (9) / – (0) |  | 89.66% (29) |  | 89.66% (0.00%) | +0.00 (-9.68…+9.68) | 89.66% | 100.00% | 0.00% / 89.66% |  | 93.75% (6) / – / 84.62% (5) |  | 11.90% |
| adverb | 1 | 1 | **reproduced 8 of 8**; a new word 25.00% (7 words) | 0.00% | 0.00% | 0.00% | 1.000 | 55.000 | 0.00% | 0.00% | – (0) / – (0) / – (0) |  | 0.00% (1) |  | 0.00% (0.00%) | +0.00 (+0.00…+0.00) | 0.00% | 100.00% | 0.00% / 0.00% |  | 0.00% (1) / – / – |  | 71.43% |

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
| noun | 242 | 86% | 0% | 0% | 5% | 0% | 5% | 4% | 0% | 96.05% | 98.43% | 100.00% |
| adjective | 94 | 90% | 0% | 0% | 4% | 4% | 1% | 0% | 0% | 98.18% | 99.85% | 100.00% |
| verb | 1234 | 58% | 0% | 0% | 21% | 11% | 5% | 6% | 0% | 98.40% | 99.88% | 100.00% |
| participle | 0 | – | – | – | – | – | – | – | – | 100.00% | 100.00% | 100.00% |
| determiner | 3 | 0% | 0% | 0% | 67% | 33% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| adverb | 1 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 98.80% (7753), superlative 97.56% (41)
- verb: verb 98.29% (55221), imperative 98.00% (6556), negative_imperative 98.54% (6559), gerund 99.17% (1319), participle 98.02% (2628)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 0 / 0 | 0 | 83 / 73 |
| adjective | 1 / 3 | 1 | 50 / 75 |
| verb | 14 / 16 | 11 | 770 / 390 |
| participle | 0 / 0 | 0 | 3 / 3 |
| determiner | 0 / 0 | 0 | 7 / 9 |
| adverb | 0 / 0 | 0 | 6 / 5 |

- adjective: Only the scored grammar's: `i+h → +`, `[cc|nc]+i → +hi`.
- verb: only the shipped grammar's: `[d|g|v|r|m|t|l|n]+gg → +`, `g+s → +ss`, `[l|n]+ss → +s`. Only the scored grammar's: `ic+e → ic+he after a vowel earlier in the stem`, `eg+e → eg+he after a vowel earlier in the stem`, `ed+d → +id`, `l+ss → l+s`, `[l|n]+gg → +g`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 5285 | 536239 |
| adjective | 1006 | 42726 |
| verb | 4794 | 192932 |
| participle | 341 | 11737 |
| determiner | 370 | 12365 |
| adverb | 305 | 10302 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract italian
cargo xtask build italian
```
