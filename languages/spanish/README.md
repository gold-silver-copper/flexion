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
| noun | 5704 | 5704 | **98.53%** (98.2–98.8) | 99.81% | 99.88% | 98.53% | 0.002 | 0.117 | 98.53% |  | – (0) / – (0) / – (0) | 98.53% | 98.53% (5704) |  | 98.60% (0.00%) | -0.07 (-0.30…+0.16) | 98.76% | 99.98% | 99.94% / 97.95% |  | 98.75% (4954) / 99.27% (548) / 91.09% (202) |  | 0.11% |
| adjective | 2294 | 6890 | **98.46%** (98.0–98.9) | 99.81% | 99.84% | 97.82% | 0.004 | 0.174 | 98.46% | 99.78% | 99.39 (2293) / 99.83 (2293) / 90.00 (9) |  | 98.46% (6890) |  | 98.46% (0.00%) | +0.00 (-0.33…+0.35) | 98.58% | 100.00% | 99.58% / 98.11% |  | 98.44% (2192) / 100.00% (50) / 98.08% (52) |  | 0.19% |
| verb | 854 | 61488 | **98.92%** (98.5–99.3) | 99.54% | 99.56% | 95.43% | 0.003 | 0.242 | 98.92% | 99.88% | 99.27 (854) / 99.44 (854) / 99.48 (854) |  | 98.92% (61488) |  | 99.28% (0.00%) | -0.37 (-0.67…-0.08) | 98.92% | 99.98% | 99.75% / 98.45% |  | 98.88% (809) / 100.00% (3) / 99.54% (42) |  | 1.69% |
| determiner | 7 | 18 | **reproduced 206 of 206**; a new word 83.50% (89 words, by tenth) | 100.00% | 100.00% | 85.71% | 0.087 | 0.488 | 88.89% |  | 100.00 (5) / 100.00 (5) / – (0) |  | 88.89% (18) |  | 100.00% (0.00%) | -11.11 (-37.50…+0.00) | 88.89% | 100.00% | 0.00% / 88.89% | 0.00% (1) | 83.33% (5) / – / 100.00% (2) |  | 5.63% |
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
| noun | 84 | 76% | 0% | 0% | 6% | 1% | 15% | 1% | 0% | 98.53% | 99.87% | 100.00% |
| adjective | 106 | 82% | 0% | 0% | 3% | 8% | 8% | 0% | 0% | 98.49% | 100.00% | 100.00% |
| verb | 666 | 59% | 0% | 0% | 29% | 11% | 0% | 0% | 0% | 98.75% | 99.96% | 100.00% |
| determiner | 2 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| adverb | – | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 98.49% (6880); under 30 forms (not in the mean): superlative 77.78% (9), before_noun 100.00% (1)
- verb: verb 99.11% (46116), vos 99.69% (2562), imperative 97.26% (4270), negative_imperative 97.14% (4270), gerund 99.41% (854), participle 99.88% (3416)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 0 / 0 | 0 | 62 / 52 |
| adjective | 14 / 14 | 10 | 36 / 75 |
| verb | 23 / 20 | 18 | 363 / 322 |
| determiner | 1 / 0 | 0 | 5 / 6 |
| adverb | 0 / 0 | 0 | 4 / 5 |

- adjective: only the shipped grammar's: `án+e → +ane`, `án+a → +ana`, `h+s → h+`, `ng+es → ng+`. Only the scored grammar's: `s+e → +`, `é+e → é+`, `d+s → d+`, `[x|h|ng|án]+es → +`.
- verb: only the shipped grammar's: `o → ue after [c|d|f|l|m|p|r|s|t|v] in alternating stems (ˇ), before +.a$, +.a[n|s]$, +.o, b+[a|e|i|o|u|í|ü]$, b+[a|e|i|o|u|í|ü][n|s]$, b.+[a|e|i|o|u|í|ü]$, b.+[a|e|i|o|u|í|ü][n|s]$, [d|ñ]+[a|e|i|o|u|í|ü]$, l+a$, l+a[n|s]$, l+e$, l+e[n|s], l+o, l.+e$, l.+e.$, n+[a|e|i|o|u|í|ü]$, n+[a|e|i|o|u|í|ü][n|s]$, nt+[a|e|i|o|u|í|ü]$, nt+[a|e|i|o|u|í|ü][n|s]$, r+e.$, r+z[a|e|i|o|u|í|ü]$, r+z[a|e|i|o|u|í|ü][n|s]$, rd+a$, rd+a[n|s]$, rd+e$, rd+e[n|s], rd+o, rm+[a|e], rn+[a|e|i|o|u|í|ü]$, rn+[a|e|i|o|u|í|ü][n|s]$, s+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü][n|s]$, v+a$, v+a.$, v+e$`, `[b|ñ|l]+ya → +a`, `[b|ñ|l]+yá → +á`, `gu+e → g+üe`, `gu+é → g+üé`. Only the scored grammar's: `[ñ|b|l]+ya → +a`, `[ñ|b|l]+yá → +á`.
- determiner: only the shipped grammar's: `o+l → +`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 966 | 39745 |
| adjective | 1334 | 54859 |
| verb | 6862 | 318077 |
| determiner | 407 | 14002 |
| adverb | 313 | 10539 |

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
