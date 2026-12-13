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
| noun | 138024 | 165 | 21 | 8240 | 12912 | 250 | 9 |
| numeral | 17 | 1 | 1 | 1 | 0 | 0 | 0 |
| proper_noun | 2713 | 15 | 1 | 229 | 352 | 13 | 0 |
| adjective | 14111 | 22 | 5 | 431 | 167 | 17 | 0 |
| verb | 8842 | 50 | 16 | 315 | 652 | 4313 | 62 |
| determiner | 35 | 3 | 0 | 6 | 8 | 38 | 1 |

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
| noun | 6050 | 38245 | **93.78%** (93.3–94.2) | 98.93% | 99.01% | 87.22% | 0.006 | 0.697 | 93.78% | 99.92% | 96.47 (6050) / 97.97 (6050) / 98.81 (5042) | 94.36% | 93.81% (38233) | 0.00% (12) | 94.65% (100.00%) | -0.87 (-1.17…-0.56) | 94.59% | 99.65% | 96.77% / 91.03% |  | 93.61% (4985) / 98.35% (735) / 88.38% (330) |  | 0.26% |
| numeral | 2 | 14 | **reproduced 119 of 119**; a new word 100.00% (17 words, by tenth) | 100.00% | 100.00% | 100.00% | 0.000 | 0.000 | 100.00% |  | 100.00 (2) / 100.00 (2) / 100.00 (2) | 100.00% | 100.00% (14) |  | 100.00% (0.00%) | +0.00 (+0.00…+0.00) | 100.00% | 100.00% | 0.00% / 100.00% |  | 100.00% (2) / – / – |  | 0.00% |
| proper_noun | 287 | 1172 | **92.32%** (89.3–94.9) | 98.63% | 98.98% | 86.41% | 0.045 | 0.798 | 92.32% | 99.51% | 93.90 (287) / 95.48 (286) / 97.12 (81) | 92.32% | 92.32% (1172) |  | 90.61% (0.00%) | +1.71 (-0.44…+4.05) | 93.60% | 99.40% | 97.92% / 92.08% |  | 92.78% (273) / – / 82.00% (14) |  | 0.37% |
| adjective | 1456 | 124472 | **98.55%** (97.9–99.1) | 99.80% | 99.84% | 98.21% | 0.005 | 0.129 | 98.55% | 99.53% | 99.44 (1456) / 99.68 (1456) / 99.67 (1456) |  | 98.56% (123916) | 96.76% (556) | 98.97% (96.22%) | -0.43 (-0.97…+0.08) | 98.90% | 100.00% | 99.01% / 98.37% |  | 98.63% (1362) / 100.00% (41) / 95.76% (53) | 96.76% (556) | 0.08% |
| verb | 963 | 50141 | **94.82%** (93.8–95.8) | 98.29% | 98.62% | 84.32% | 0.019 | 1.034 | 94.82% | 95.63% | 95.10 (963) / 95.26 (958) / 95.37 (958) | 94.99% | 94.82% (50141) |  | 73.23% (0.00%) | +21.59 (+19.86…+23.26) | 94.83% | 99.46% | 94.52% / 95.05% |  | 94.97% (918) / – / 91.80% (45) | 91.65% (9149) | 5.55% |
| determiner | 1 | 15 | **reproduced 567 of 577**; a new word 80.07% (39 words, by tenth) | 80.00% | 80.00% | 0.00% | 0.200 | 6.000 | 80.00% |  | 7.14 (1) / 15.38 (1) / 8.33 (1) |  | 80.00% (15) |  | 80.00% (0.00%) | +0.00 (+0.00…+0.00) | 80.00% | 100.00% | 0.00% / 80.00% |  | 80.00% (1) / – / – |  | 14.29% |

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
| noun | 2380 | 69% | 0% | 0% | 3% | 10% | 13% | 5% | 0% | 93.78% | 97.75% | 100.00% |
| numeral | 0 | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |
| proper_noun | 90 | 64% | 0% | 0% | 0% | 12% | 17% | 7% | 0% | 92.32% | 99.41% | 100.00% |
| adjective | 1807 | 67% | 0% | 0% | 0% | 8% | 24% | 0% | 0% | 97.90% | 100.00% | 100.00% |
| verb | 2597 | 65% | 0% | 0% | 21% | 3% | 0% | 10% | 0% | 93.01% | 99.38% | 100.00% |
| determiner | 3 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | – | 98.27% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 99.51% (69888), comparative 98.03% (26736), superlative 96.59% (26736), predicative 97.48% (1112)
- verb: verb 92.66% (22976), subordinate 97.28% (22976), imperative 93.82% (1910), zu_infinitive 87.82% (353), participle 93.46% (1926)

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
| verb | 16 / 14 | 14 | 4313 / 8449 |
| determiner | 0 / 0 | 0 | 38 / 27 |

- noun: only the shipped grammar's: `[on|k|z|d|m]+n → +en`, `ur+n → ur+en`, `um → ∅ after [i|k|r|s|t]; is → ∅ after s in alternating stems (ˇ), before +[a|e|i|o|u|y|ä|ö|ü]$, +[a|e|i|o|u|y|ä|ö|ü]n`, `[hr|ll]+n → +en`, `ss+s → ss+es`, `er+er → er+`, `[u|x|hn]+n → +en`, `[y|mi|ni|ti]+e → +s`, `[ni|ti|mi|fi]+en → +s`, `ür+n → ür+en`, `[da|fi|ka|pa]+e → +s`, `w+n → w+`. Only the scored grammar's: `[on|d|k|z|m|ur]+n → +en`, `um → ∅ after [i|k|r|t]; is → ∅ after s in alternating stems (ˇ), before +[a|e|i|o|u|y|ä|ö|ü]$, +[a|e|i|o|u|y|ä|ö|ü]n`, `o+e → o+s`, `[hr|ll|hl]+n → +en`, `[u|hn|ür]+n → +en`, `[y|bi|ti|da|mi]+e → +s`, `[bi|ti|mi]+en → +s`.
- proper_noun: only the shipped grammar's: `[z|ls|ns|rs|ß|os]+s → +`. Only the scored grammar's: `[z|ls|ns|os|ß]+s → +`.
- adjective: only the shipped grammar's: `[s|nt|ft|ht|st|kt|u|zt|bt|mt|ß|ut|id|it|at|ei|x|dt|md|z|pt|sk]+s → +es`, `äh+s → ä+chs after a vowel earlier in the stem`, `[w|ßt]+s → +es`, `lt+s → lt+es after [a|h|i|l|o|u|ä|‹]`. Only the scored grammar's: `äh+es → ä+chs`, `w+s → w+es`.
- verb: only the shipped grammar's: `copy of c → o`, `copy of m → o`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 17438 | 1103353 |
| numeral | 366 | 12786 |
| proper_noun | 818 | 34872 |
| adjective | 2244 | 103452 |
| verb | 4364 | 269223 |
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
