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
| noun | 60444 | 21 | 0 | 289 | 738 | 66 | 0 |
| adjective | 24603 | 22 | 14 | 301 | 578 | 37 | 1 |
| verb | 18005 | 157 | 23 | 1091 | 830 | 343 | 168 |
| determiner | 78 | 7 | 0 | 10 | 15 | 12 | 4 |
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
| noun | 6092 | 6092 | **98.72%** (98.4–99.0) | 99.80% | 99.87% | 98.72% | 0.005 | 0.115 | 98.72% |  | – (0) / – (0) / – (0) | 98.72% | 98.72% (6092) |  | 98.74% (0.00%) | -0.02 (-0.23…+0.20) | 98.93% | 99.98% | 99.83% / 98.25% |  | 98.84% (5254) / 100.00% (585) / 93.28% (253) |  | 0.11% |
| adjective | 2406 | 7229 | **98.51%** (98.0–98.9) | 99.81% | 99.83% | 97.71% | 0.002 | 0.181 | 98.51% | 99.50% | 99.56 (2404) / 99.71 (2404) / 86.67 (14) |  | 98.51% (7229) |  | 98.38% (0.00%) | +0.12 (-0.14…+0.43) | 98.59% | 100.00% | 99.83% / 98.09% |  | 98.55% (2290) / 100.00% (68) / 94.37% (48) |  | 0.20% |
| verb | 934 | 67199 | **98.70%** (98.2–99.1) | 99.43% | 99.43% | 95.07% | 0.005 | 0.332 | 98.70% | 99.70% | 99.03 (934) / 99.19 (934) / 99.45 (934) |  | 98.70% (67199) |  | 99.26% (0.00%) | -0.56 (-0.99…-0.20) | 98.72% | 99.98% | 99.22% / 98.41% |  | 98.74% (884) / 100.00% (4) / 97.86% (46) |  | 1.67% |
| determiner | 9 | 22 | **reproduced 231 of 231**; a new word 83.98% (98 words, by tenth) | 100.00% | 100.00% | 77.78% | 0.107 | 0.661 | 86.36% |  | 100.00 (6) / 100.00 (6) / – (0) |  | 90.48% (21) | 0.00% (1) | 100.00% (100.00%) | -13.64 (-38.10…+0.00) | 86.36% | 100.00% | 0.00% / 86.36% | 0.00% (1) | 77.78% (4) / 100.00% (2) / 85.71% (3) |  | 11.54% |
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
| noun | 78 | 73% | 0% | 0% | 5% | 4% | 17% | 1% | 0% | 98.72% | 99.83% | 100.00% |
| adjective | 108 | 83% | 0% | 0% | 5% | 6% | 6% | 0% | 0% | 98.59% | 100.00% | 100.00% |
| verb | 871 | 55% | 0% | 0% | 25% | 18% | 2% | 0% | 0% | 98.55% | 99.95% | 100.00% |
| determiner | 3 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| adverb | – | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 98.59% (7214); under 30 forms (not in the mean): superlative 50.00% (12), before_noun 100.00% (3)
- verb: verb 98.90% (50400), vos 99.64% (2799), imperative 97.11% (4665), negative_imperative 96.96% (4665), gerund 99.36% (934), participle 99.36% (3736)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 0 / 0 | 0 | 66 / 51 |
| adjective | 14 / 7 | 2 | 37 / 59 |
| verb | 23 / 23 | 22 | 343 / 293 |
| determiner | 0 / 0 | 0 | 12 / 11 |
| adverb | 0 / 0 | 0 | 4 / 5 |

- adjective: only the shipped grammar's: `[e|a]+e → +`, `ón+e → +one`, `ón+a → +ona`, `és+e → +ese`, `és+a → +esa`, `i+e → i+`, `z+e → +ce`, `ín+e → +ine`, `[d|h]+s → +`, `ún+e → +une`, `ún+a → +una`, `ng+es → ng+`. Only the scored grammar's: `[e|o|é]+e → +`, `s+s → s+`, `z+s → +ces`, `[ón|y]+es → +`, `[d|h|ía]+s → +`.
- verb: only the shipped grammar's: `o → ue after [c|d|f|l|m|p|r|s|t|v] in alternating stems (ˇ), before +.a$, +.a[n|s]$, +.o, b+[a|e|i|o|u|í|ü]$, b+[a|e|i|o|u|í|ü][n|s]$, b.+[a|e|i|o|u|í|ü]$, b.+[a|e|i|o|u|í|ü][n|s]$, [d|ñ]+[a|e|i|o|u|í|ü]$, l+a$, l+a[n|s]$, l+e$, l+e[n|s], l+o, l[d|t]+[a|e|i|o|u|í|ü]$, ll+[a|e|i|o|u|í|ü]$, ll+[a|e|i|o|u|í|ü][n|s]$, n+[a|e|i|o|u|í|ü]$, n+[a|e|i|o|u|í|ü][n|s]$, nt+[a|e|i|o|u|í|ü]$, nt+[a|e|i|o|u|í|ü][n|s]$, r+[a|e|i|o|u|í|ü]$, r+[^a|e|i|o|u|í|ü]a$, r+[^a|e|i|o|u|í|ü]a[n|s]$, r+[^a|e|i|o|u|í|ü]o, rd+a$, rd+a[n|s]$, rd+e$, rd+e[n|s], rd+o, rm+[a|e], rn+[a|e|i|o|u|í|ü]$, rn+[a|e|i|o|u|í|ü][n|s]$, s+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü][n|s]$, v+a$, v+a.$, v+e$`. Only the scored grammar's: `o → ue after [c|d|f|l|m|p|r|s|t|v] in alternating stems (ˇ), before +.a$, +.a[n|s]$, +.o, b+[a|e|i|o|u|í|ü]$, b+[a|e|i|o|u|í|ü][n|s]$, b.+[a|e|i|o|u|í|ü]$, b.+[a|e|i|o|u|í|ü][n|s]$, [d|ñ]+[a|e|i|o|u|í|ü]$, l+a$, l+a[n|s]$, l+e$, l+e[n|s], l+o, ld+[a|e|i|o|u|í|ü]$, ld+[a|e|i|o|u|í|ü][n|s]$, l[l|t]+[a|e|i|o|u|í|ü]$, n+[a|e|i|o|u|í|ü]$, n+[a|e|i|o|u|í|ü][n|s]$, nt+[a|e|i|o|u|í|ü]$, r+[a|e|i|o|u|í|ü]$, r+[^a|e|i|o|u|í|ü]a$, r+[^a|e|i|o|u|í|ü]a[n|s]$, rd+a$, rd+a[n|s]$, rd+e$, rd+e[n|s], rd+o, rm+[a|e], rn+[a|e|i|o|u|í|ü]$, rn+[a|e|i|o|u|í|ü][n|s]$, rt+[a|e|i|o|u|í|ü]$, s+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü][n|s]$, v+a$, v+a.$, v+e$`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 988 | 40957 |
| adjective | 1358 | 55325 |
| verb | 6801 | 312424 |
| determiner | 403 | 13271 |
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
