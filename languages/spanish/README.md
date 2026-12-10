# spanish

Spanish inflection for **any** Spanish word, attested or not: noun plurals,
adjective agreement, and the whole conjugation (every simple tense, both
imperfect subjunctives, voseo, imperatives, participles), each with how sure
the grammar is and why.

```rust
use spanish::*;

assert_eq!(noun("canción", Number::Plural), "canciones");
assert_eq!(noun("joven", Number::Plural), "jóvenes");
assert_eq!(adjective("feliz", Gender::Feminine, Number::Plural), "felices");
assert_eq!(verb("contar", Tense::Present, Person::First, Number::Singular), "cuento");
assert_eq!(verb("hacer", Tense::Preterite, Person::First, Number::Singular), "hice");
assert_eq!(vos("tener", Mood::Indicative), "tenés");
assert_eq!(participle("escribir", Gender::Feminine, Number::Plural), "escritas");
```

Written accents are part of the word: `papá` and `papa` are two words.

## How it works

This crate is Spanish inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's and the Spanish Wiktionary's
Spanish entries. Each part of speech is a module under `src/`, and has what its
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
| noun | 57319 | 21 | 0 | 273 | 706 | 62 | 0 |
| adjective | 23353 | 22 | 14 | 292 | 566 | 36 | 1 |
| verb | 17057 | 153 | 23 | 1044 | 826 | 363 | 225 |
| determiner | 71 | 6 | 1 | 9 | 11 | 5 | 0 |
| adverb | 7 | 2 | 0 | 1 | 6 | 4 | 0 |

*Words*: the dictionary's words the grammar is learned from. *Sound laws*: changes
where a stem meets its ending (or farther, along a tier). *Rules*: the endings that
choose a paradigm. *Listed words*: words no rule gets right, listed with their paradigm.
*Irregular forms*: forms no paradigm gives, listed. *Listed by relations*: the words the
relations' rules get wrong, listed with the change they take.

## How well it does

A tenth of the words (by a hash of the word) was held out: the grammar scored here was
learned from eight tenths, calibrated on the remaining tenth, and asked for every form
the dictionary lists of each held-out word, typed as the dictionary's headword.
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
forms, typed in full, given that many of the word's forms chosen at random, with the
number of words scored: a word with no more forms than that (the lemma's aside) has
none left and isn't.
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
| noun | 5765 | 5765 | **98.79%** (98.5–99.1) | 99.88% | 99.91% | 98.79% | 0.004 | 0.096 | 98.79% |  | – (0) / – (0) / – (0) | 98.79% | 98.79% (5765) |  | 98.79% (0.00%) | +0.00 (-0.21…+0.21) | 99.01% | 99.98% | 99.94% / 98.32% |  | 98.91% (4975) / 100.00% (551) / 93.31% (239) |  | 0.11% |
| adjective | 2282 | 6857 | **98.40%** (97.9–98.8) | 99.80% | 99.82% | 97.55% | 0.003 | 0.192 | 98.40% | 99.52% | 99.54 (2280) / 99.78 (2280) / 86.67 (14) |  | 98.40% (6857) |  | 98.29% (0.00%) | +0.10 (-0.19…+0.39) | 98.51% | 100.00% | 100.00% / 97.99% |  | 98.44% (2173) / 100.00% (63) / 94.12% (46) |  | 0.19% |
| verb | 876 | 63023 | **98.78%** (98.3–99.2) | 99.40% | 99.40% | 95.09% | 0.008 | 0.354 | 98.78% | 99.73% | 99.12 (876) / 99.28 (876) / 99.42 (876) |  | 98.78% (63023) |  | 99.27% (0.00%) | -0.50 (-0.91…-0.12) | 98.80% | 99.98% | 99.15% / 98.59% |  | 98.82% (828) / 100.00% (4) / 97.76% (44) |  | 1.69% |
| determiner | 9 | 22 | **reproduced 206 of 206**; a new word 88.83% (89 words, by tenth) | 95.45% | 100.00% | 88.89% | 0.089 | 1.677 | 90.91% |  | 100.00 (6) / 100.00 (6) / – (0) |  | 90.48% (21) | 100.00% (1) | 100.00% (100.00%) | -9.09 (-30.00…+0.00) | 90.91% | 100.00% | 0.00% / 90.91% | 0.00% (1) | 77.78% (4) / 100.00% (2) / 100.00% (3) |  | 5.63% |
| adverb | 0 | 0 | **reproduced 8 of 8**; a new word 12.50% (7 words) | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | 42.86% |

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
| noun | 70 | 74% | 0% | 0% | 4% | 1% | 19% | 1% | 0% | 98.79% | 99.87% | 100.00% |
| adjective | 110 | 82% | 0% | 0% | 5% | 6% | 7% | 0% | 0% | 98.48% | 100.00% | 100.00% |
| verb | 771 | 50% | 0% | 0% | 29% | 19% | 2% | 0% | 0% | 98.64% | 99.96% | 100.00% |
| determiner | 2 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| adverb | – | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 98.48% (6842); under 30 forms (not in the mean): superlative 50.00% (12), before_noun 100.00% (3)
- verb: verb 98.97% (47268), vos 99.70% (2625), imperative 97.17% (4375), negative_imperative 97.05% (4375), gerund 99.54% (876), participle 99.43% (3504)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 0 / 0 | 0 | 62 / 50 |
| adjective | 14 / 7 | 2 | 36 / 33 |
| verb | 23 / 22 | 19 | 363 / 345 |
| determiner | 1 / 1 | 1 | 5 / 6 |
| adverb | 0 / 0 | 0 | 4 / 5 |

- adjective: only the shipped grammar's: `[e|a]+e → +`, `ón+e → +one`, `ón+a → +ona`, `és+e → +ese`, `és+a → +esa`, `i+e → i+`, `z+e → +ce`, `ín+e → +ine`, `ún+e → +une`, `ún+a → +una`, `h+s → h+`, `ng+es → ng+`. Only the scored grammar's: `[e|o|é]+e → +`, `s+s → s+`, `z+s → +ces`, `ón+es → ón+`, `[d|h|ía]+s → +`.
- verb: only the shipped grammar's: `o → ue after [c|d|f|l|m|p|r|s|t|v] in alternating stems (ˇ), before +.a$, +.a[n|s]$, +.o, b+[a|e|i|o|u|í|ü]$, b+[a|e|i|o|u|í|ü][n|s]$, b.+[a|e|i|o|u|í|ü]$, b.+[a|e|i|o|u|í|ü][n|s]$, [d|ñ]+[a|e|i|o|u|í|ü]$, l+a$, l+a[n|s]$, l+e$, l+e[n|s], l+o, l.+e$, l.+e.$, n+[a|e|i|o|u|í|ü]$, n+[a|e|i|o|u|í|ü][n|s]$, nt+[a|e|i|o|u|í|ü]$, nt+[a|e|i|o|u|í|ü][n|s]$, r+e.$, r+z[a|e|i|o|u|í|ü]$, r+z[a|e|i|o|u|í|ü][n|s]$, rd+a$, rd+a[n|s]$, rd+e$, rd+e[n|s], rd+o, rm+[a|e], rn+[a|e|i|o|u|í|ü]$, rn+[a|e|i|o|u|í|ü][n|s]$, s+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü][n|s]$, v+a$, v+a.$, v+e$`, `[b|ñ|l]+ya → +a`, `[b|ñ|l]+yá → +á`, `uc+é → u+qué`. Only the scored grammar's: `o → ue after [c|d|l|m|r|s|t] in alternating stems (ˇ), before +.a$, +.a[n|s]$, +.o, b+[a|e|i|o|u|í|ü]$, b+[a|e|i|o|u|í|ü][n|s]$, [d|ñ]+[a|e|i|o|u|í|ü]$, l+a$, l+a[n|s]$, l+e$, l+e[n|s], l+o, ld+[a|e|i|o|u|í|ü]$, ld+[a|e|i|o|u|í|ü][n|s]$, lt+[a|e|i|o|u|í|ü]$, n+[a|e|i|o|u|í|ü]$, n+[a|e|i|o|u|í|ü][n|s]$, nt+[a|e|i|o|u|í|ü]$, r+z[a|e|i|o|u|í|ü]$, r+z[a|e|i|o|u|í|ü].$, rd+a$, rd+a[n|s]$, rd+e$, rd+e[n|s], rd+o, rm+[a|e], rn+[a|e|i|o|u|í|ü]$, rn+[a|e|i|o|u|í|ü][n|s]$, rt+[a|e|i|o|u|í|ü]$, s+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü][n|s]$, v+a$, v+a.$, v+e$`, `[ñ|b|l]+ya → +a`, `[ñ|b|l]+yá → +á`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 966 | 39715 |
| adjective | 1334 | 54827 |
| verb | 6862 | 318042 |
| determiner | 407 | 13973 |
| adverb | 313 | 10510 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract spanish
cargo xtask build spanish
```
