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
| noun | 138024 | 165 | 21 | 8240 | 13120 | 250 | 9 |
| numeral | 17 | 1 | 1 | 1 | 0 | 0 | 0 |
| proper_noun | 2713 | 15 | 1 | 229 | 352 | 13 | 0 |
| adjective | 14111 | 22 | 5 | 431 | 167 | 17 | 0 |
| verb | 8842 | 50 | 17 | 334 | 665 | 4356 | 43 |
| determiner | 35 | 3 | 0 | 6 | 8 | 38 | 1 |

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
| noun | 6050 | 38245 | **93.78%** (93.3–94.3) | 98.93% | 99.01% | 87.19% | 0.006 | 0.697 | 93.78% | 99.92% | 97.94 (6050) / 98.58 (6050) / 99.18 (5042) | 94.37% | 93.81% (38233) | 0.00% (12) | 94.65% (100.00%) | -0.86 (-1.16…-0.58) | 94.60% | 99.65% | 96.77% / 91.05% |  | 93.62% (4985) / 98.35% (735) / 88.38% (330) |  | 0.26% |
| numeral | 2 | 14 | **reproduced 119 of 119**; a new word 100.00% (17 words, by tenth) | 100.00% | 100.00% | 100.00% | 0.000 | 0.000 | 100.00% |  | 100.00 (2) / 100.00 (2) / 100.00 (2) | 100.00% | 100.00% (14) |  | 100.00% (0.00%) | +0.00 (+0.00…+0.00) | 100.00% | 100.00% | 0.00% / 100.00% |  | 100.00% (2) / – / – |  | 0.00% |
| proper_noun | 287 | 1172 | **92.32%** (89.3–94.9) | 98.63% | 98.98% | 86.41% | 0.045 | 0.798 | 92.32% | 99.51% | 97.51 (287) / 97.32 (286) / 98.72 (81) | 92.32% | 92.32% (1172) |  | 90.61% (0.00%) | +1.71 (-0.44…+4.05) | 93.60% | 99.40% | 97.92% / 92.08% |  | 92.78% (273) / – / 82.00% (14) |  | 0.37% |
| adjective | 1456 | 124472 | **98.55%** (97.9–99.1) | 99.80% | 99.84% | 98.21% | 0.005 | 0.129 | 98.55% | 99.53% | 99.32 (1456) / 99.31 (1456) / 99.30 (1456) |  | 98.56% (123916) | 96.76% (556) | 98.97% (96.22%) | -0.43 (-0.97…+0.08) | 98.90% | 100.00% | 99.01% / 98.37% |  | 98.63% (1362) / 100.00% (41) / 95.76% (53) | 96.76% (556) | 0.08% |
| verb | 963 | 50141 | **94.83%** (93.8–95.8) | 98.16% | 98.51% | 84.53% | 0.019 | 1.090 | 94.83% | 95.63% | 95.10 (963) / 95.24 (958) / 95.33 (958) | 95.10% | 94.83% (50141) |  | 73.23% (0.00%) | +21.60 (+19.87…+23.29) | 94.83% | 99.46% | 94.51% / 95.07% |  | 94.98% (918) / – / 91.80% (45) | 91.65% (9149) | 5.72% |
| determiner | 1 | 15 | **reproduced 567 of 577**; a new word 80.07% (39 words, by tenth) | 80.00% | 80.00% | 0.00% | 0.200 | 6.000 | 80.00% |  | 78.57 (1) / 76.92 (1) / 75.00 (1) |  | 80.00% (15) |  | 80.00% (0.00%) | +0.00 (+0.00…+0.00) | 80.00% | 100.00% | 0.00% / 80.00% |  | 80.00% (1) / – / – |  | 14.29% |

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
| noun | 2377 | 69% | 0% | 0% | 3% | 10% | 13% | 5% | 0% | 93.78% | 97.75% | 100.00% |
| numeral | 0 | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |
| proper_noun | 90 | 64% | 0% | 0% | 0% | 12% | 17% | 7% | 0% | 92.32% | 99.41% | 100.00% |
| adjective | 1807 | 67% | 0% | 0% | 0% | 8% | 24% | 0% | 0% | 97.90% | 100.00% | 100.00% |
| verb | 2594 | 63% | 0% | 0% | 23% | 3% | 0% | 10% | 0% | 92.92% | 99.38% | 100.00% |
| determiner | 3 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | – | 98.27% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 99.51% (69888), comparative 98.03% (26736), superlative 96.59% (26736), predicative 97.48% (1112)
- verb: verb 92.63% (22976), subordinate 97.33% (22976), imperative 93.93% (1910), zu_infinitive 87.25% (353), participle 93.46% (1926)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 21 / 16 | 9 | 250 / 107 |
| numeral | 1 / 1 | 1 | 0 / 0 |
| proper_noun | 1 / 1 | 0 | 13 / 8 |
| adjective | 5 / 3 | 1 | 17 / 25 |
| verb | 17 / 14 | 13 | 4356 / 7557 |
| determiner | 0 / 0 | 0 | 38 / 27 |

- noun: only the shipped grammar's: `[on|k|z|d|m]+n → +en`, `ur+n → ur+en`, `um → ∅ after [i|k|r|s|t]; is → ∅ after s in alternating stems (ˇ), before +[a|e|i|o|u|y|ä|ö|ü]$, +[a|e|i|o|u|y|ä|ö|ü]n`, `[hr|ll]+n → +en`, `ss+s → ss+es`, `er+er → er+`, `[u|x|hn]+n → +en`, `[y|mi|ni|ti]+e → +s`, `[ni|ti|mi|fi]+en → +s`, `ür+n → ür+en`, `[da|fi|ka|pa]+e → +s`, `w+n → w+`. Only the scored grammar's: `[on|d|k|z|m|ur]+n → +en`, `um → ∅ after [i|k|r|t]; is → ∅ after s in alternating stems (ˇ), before +[a|e|i|o|u|y|ä|ö|ü]$, +[a|e|i|o|u|y|ä|ö|ü]n`, `o+e → o+s`, `[hr|ll|hl]+n → +en`, `[u|hn|ür]+n → +en`, `[y|bi|ti|da|mi]+e → +s`, `[bi|ti|mi]+en → +s`.
- proper_noun: only the shipped grammar's: `[z|ls|ns|rs|ß|os]+s → +`. Only the scored grammar's: `[z|ls|ns|os|ß]+s → +`.
- adjective: only the shipped grammar's: `[s|nt|ft|ht|st|kt|u|zt|bt|mt|ß|ut|id|it|at|ei|x|dt|md|z|pt|sk]+s → +es`, `äh+s → ä+chs after a vowel earlier in the stem`, `[w|ßt]+s → +es`, `lt+s → lt+es after [a|h|i|l|o|u|ä|‹]`. Only the scored grammar's: `äh+es → ä+chs`, `w+s → w+es`.
- verb: only the shipped grammar's: `ss+f → ss+`, `copy of m → o`, `ch+f → ch+`, `copy of g → e`. Only the scored grammar's: `[ss|ch]+f → +`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 15014 | 776860 |
| numeral | 366 | 12786 |
| proper_noun | 818 | 34872 |
| adjective | 2244 | 103452 |
| verb | 4417 | 270219 |
| determiner | 425 | 15118 |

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
