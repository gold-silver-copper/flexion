# german

German inflection for **any** German word, attested or not: noun declension,
adjectives in all three declensions and three degrees, and verbs (every finite
form in main and subordinate clauses, imperative, infinitives, participles),
each with how sure the grammar is and why.

```rust
use german::*;

assert_eq!(noun("Mann", Case::Nominative, Number::Plural), "Männer");
assert_eq!(noun("haus", Case::Dative, Number::Plural), "Häusern");
assert_eq!(adjective("schön", Declension::Weak, Case::Nominative, Agreement::Masculine), "schöne");
assert_eq!(verb("geben", Tense::Present, Person::Third, Number::Singular), "gibt");
assert_eq!(participle("singen", Participle::Past), "gesungen");
```

A verb that begins with a prefix inflects as the rest of it does. A separable
prefix goes where the form puts it, an inseparable one stays in front, and the
participle's `ge-` goes:

```rust
use german::*;

assert_eq!(verb("anfangen", Tense::Preterite, Person::First, Number::Singular), "fing an");
assert_eq!(subordinate("anfangen", Tense::Present, Person::Third, Number::Singular), "anfängt");
assert_eq!(participle("anfangen", Participle::Past), "angefangen");
assert_eq!(participle("verfangen", Participle::Past), "verfangen");
```

Nouns are always written capitalized, however the word is typed.

## How it works

This crate is German inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's and the German Wiktionary's
German entries. Each part of speech is a module under `src/`, and has what its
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
| noun | 145307 | 170 | 23 | 8550 | 13675 | 253 | 8 |
| numeral | 18 | 1 | 1 | 1 | 0 | 0 | 0 |
| proper_noun | 2865 | 16 | 1 | 242 | 367 | 11 | 0 |
| adjective | 14863 | 22 | 6 | 453 | 177 | 17 | 0 |
| verb | 9328 | 52 | 15 | 335 | 694 | 4303 | 51 |
| determiner | 36 | 3 | 0 | 6 | 8 | 39 | 1 |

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
| noun | 6340 | 40172 | **93.73%** (93.3–94.2) | 98.86% | 98.95% | 87.13% | 0.006 | 0.727 | 93.73% | 99.88% | 98.12 (6340) / 98.51 (6340) / 99.17 (5306) | 94.21% | 93.74% (40168) | 0.00% (4) | 94.71% (100.00%) | -0.98 (-1.28…-0.69) | 94.51% | 99.69% | 97.06% / 90.34% |  | 93.57% (5260) / 98.69% (735) / 87.77% (345) |  | 0.23% |
| numeral | 2 | 14 | **reproduced 126 of 126**; a new word 100.00% (18 words, by tenth) | 100.00% | 100.00% | 100.00% | 0.000 | 0.000 | 100.00% |  | 100.00 (2) / 100.00 (2) / 100.00 (2) | 100.00% | 100.00% (14) |  | 100.00% (0.00%) | +0.00 (+0.00…+0.00) | 100.00% | 100.00% | 0.00% / 100.00% |  | 100.00% (2) / – / – |  | 0.00% |
| proper_noun | 309 | 1263 | **91.84%** (89.0–94.4) | 99.05% | 99.37% | 87.38% | 0.029 | 0.667 | 91.84% | 99.77% | 97.90 (309) / 97.67 (308) / 98.52 (89) | 91.84% | 91.84% (1263) |  | 90.89% (0.00%) | +0.95 (-1.06…+3.05) | 93.11% | 99.21% | 98.36% / 91.51% |  | 91.72% (296) / 100.00% (1) / 95.00% (12) |  | 0.28% |
| adjective | 1493 | 126836 | **98.80%** (98.3–99.3) | 99.80% | 99.84% | 98.39% | 0.004 | 0.125 | 98.80% | 99.81% | 99.37 (1493) / 99.36 (1493) / 99.36 (1493) |  | 98.81% (126274) | 96.80% (562) | 99.01% (97.33%) | -0.21 (-0.65…+0.28) | 99.15% | 100.00% | 98.73% / 98.83% |  | 98.75% (1416) / 100.00% (28) / 100.00% (49) | 96.80% (562) | 0.07% |
| verb | 971 | 50628 | **95.07%** (94.1–96.0) | 98.15% | 98.27% | 83.63% | 0.027 | 1.069 | 95.07% | 95.33% | 95.42 (971) / 95.20 (969) / 95.28 (969) | 95.16% | 95.07% (50623) | 80.00% (5) | 72.65% (100.00%) | +22.42 (+20.67…+24.18) | 95.17% | 99.26% | 95.73% / 94.52% |  | 94.89% (937) / – / 99.83% (34) | 92.46% (9083) | 5.22% |
| determiner | 3 | 45 | **reproduced 582 of 592**; a new word 80.57% (40 words, by tenth) | 73.33% | 73.33% | 33.33% | 0.580 | 15.591 | 40.00% |  | 69.05 (3) / 69.23 (3) / 69.44 (3) |  | 40.00% (45) |  | 40.00% (0.00%) | +0.00 (+0.00…+0.00) | 40.00% | 100.00% | 0.00% / 40.00% |  | 40.00% (3) / – / – |  | 13.89% |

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
| noun | 2520 | 69% | 0% | 0% | 4% | 11% | 13% | 4% | 0% | 93.73% | 97.70% | 100.00% |
| numeral | 0 | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |
| proper_noun | 103 | 68% | 0% | 0% | 0% | 8% | 16% | 9% | 0% | 91.84% | 99.39% | 100.00% |
| adjective | 1519 | 61% | 0% | 0% | 0% | 10% | 29% | 0% | 0% | 98.08% | 100.00% | 100.00% |
| verb | 2497 | 53% | 0% | 0% | 20% | 10% | 2% | 15% | 0% | 94.24% | 99.36% | 100.00% |
| determiner | 27 | 56% | 0% | 0% | 22% | 22% | 0% | 0% | 0% | 40.00% | 98.31% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 99.79% (71664), comparative 98.22% (27024), superlative 96.80% (27024), predicative 97.51% (1124)
- verb: verb 92.86% (23208), subordinate 97.47% (23208), imperative 94.79% (1918), zu_infinitive 92.61% (352), participle 93.46% (1942)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 23 / 18 | 10 | 253 / 113 |
| numeral | 1 / 1 | 1 | 0 / 0 |
| proper_noun | 1 / 1 | 0 | 11 / 10 |
| adjective | 6 / 4 | 1 | 17 / 39 |
| verb | 15 / 10 | 10 | 4303 / 7730 |
| determiner | 0 / 0 | 0 | 39 / 34 |

- noun: only the shipped grammar's: `[on|k|z|m|d]+n → +en`, `ur+n → ur+en`, `i+n → i+s`, `um → ∅ after [i|k|r|s|t]; is → ∅ after s in alternating stems (ˇ), before +[a|e|i|o|u|y|ä|ö|ü]$, +[a|e|i|o|u|y|ä|ö|ü]n`, `hr+n → hr+en`, `er+er → er+`, `[y|u]+n → +s`, `[x|hn]+n → +en`, `[y|ma|mi|ni|ti]+e → +s`, `[ni|mi|ti]+en → +s`, `ür+n → ür+en`, `[da|fi|ka|pa]+e → +s`, `um+er → um+e`. Only the scored grammar's: `[on|d|k|z|m|ur]+n → +en`, `o+e → o+s`, `[hr|hl|x]+n → +en`, `y+n → y+s`, `[hn|u|ür]+n → +en`, `[y|mi|da|hi|ti]+e → +s`, `u+ss → +üss`, `[hi|mi|ti]+en → +s`.
- proper_noun: only the shipped grammar's: `[z|ls|ns|rs|ß|os]+s → +`. Only the scored grammar's: `[z|ls|ns|os|rs|ß]+s → +`.
- adjective: only the shipped grammar's: `[s|nt|ft|ht|st|kt|u|zt|mt|bt|ß|ut|it|id|at|ei|dt|x|md|sk|z|pt]+s → +es`, `äh+s → ä+chs after a vowel earlier in the stem`, `[w|ld|ot|ßt]+s → +es`, `üg+es → üg+s`, `lt+s → lt+es after [a|h|i|l|o|u|ä|‹]`. Only the scored grammar's: `[s|nt|ft|ht|st|kt|u|zt|bt|mt|ß|it|ut|ei|id|at|x|dt|md|sk|pt|w|z]+s → +es`, `äh+es → ä+chs`, `ßt+s → ßt+es`.
- verb: only the shipped grammar's: `[s|h|i]+fe → +e`, `[s|h]+ft → +t`, `[s|i]+fs → +es`, `[ss|ch]+f → +`, `it+f → it+t`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 15502 | 803608 |
| numeral | 366 | 12757 |
| proper_noun | 856 | 36914 |
| adjective | 2273 | 104817 |
| verb | 4437 | 270351 |
| determiner | 409 | 14593 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract german
cargo xtask build german
```
