# sanskrit

Sanskrit inflection for **any** word, attested or not, in Devanagari: nouns and
adjectives in eight cases and three numbers, and verbs (present system with its
four moods, imperfect, future, conditional, perfect, aorist, infinitive,
gerund, participles), each with how sure the grammar is and why.

```rust
use sanskrit::*;

assert_eq!(noun("देव", Case::Instrumental, Number::Singular), "देवेन");
assert_eq!(noun("देव", Case::Genitive, Number::Plural), "देवानाम्");
assert_eq!(adjective("नव", Case::Nominative, Gender::Feminine, Number::Singular), "नवा");

// A noun the dictionary lacks: by its ending masculine, unless you say otherwise.
assert_eq!(noun("सुकुल", Case::Nominative, Number::Singular), "सुकुलः");
let neuter = Noun::new("सुकुल").gender(Gender::Neuter);
assert_eq!(neuter.form((Case::Nominative, Number::Singular)), "सुकुलम्");
```

Nouns and adjectives are cited by their stem, as Sanskrit dictionaries do;
verbs by the third person singular present. The forms are Classical (Vedic
variants and accents are left out), with the sandhi inside the word.

## How it works

This crate is Sanskrit inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's
Sanskrit entries. Each part of speech is a module under `src/`, and has what its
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
| noun | 4824 | 53 | 8 | 280 | 834 | 161 | 6 |
| proper_noun | 600 | 23 | 0 | 61 | 84 | 66 | 11 |
| adjective | 1924 | 42 | 1 | 133 | 360 | 420 | 34 |
| numeral | 61 | 4 | 0 | 8 | 6 | 42 | 1 |
| verb | 959 | 61 | 4 | 154 | 277 | 1034 | 187 |
| pronoun | 14 | 3 | 0 | 3 | 8 | 49 | 0 |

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
| noun | 556 | 13308 | **92.07%** (90.7–93.4) | 98.67% | 98.72% | 74.10% | 0.017 | 0.763 | 92.07% |  | 94.75 (556) / 95.11 (556) / 96.05 (556) | 97.14% | 92.07% (13308) |  | 92.58% (0.00%) | -0.51 (-1.59…+0.52) | 92.58% | 97.91% | 93.98% / 92.01% |  | 92.09% (542) / 100.00% (2) / 89.71% (12) |  | 1.47% |
| proper_noun | 49 | 1176 | **95.15%** (90.0–99.1) | 96.77% | 96.77% | 83.67% | 0.035 | 1.684 | 95.15% |  | 95.12 (49) / 95.64 (49) / 96.11 (49) | 96.34% | 95.15% (1176) |  | 90.14% (0.00%) | +5.02 (+0.43…+10.88) | 95.15% | 100.00% | 0.00% / 95.15% |  | 95.05% (48) / – / 100.00% (1) |  | 2.50% |
| adjective | 185 | 13094 | **91.85%** (89.5–94.0) | 98.71% | 98.71% | 71.35% | 0.021 | 0.897 | 91.85% |  | 93.57 (185) / 94.25 (182) / 97.02 (182) |  | 91.91% (13085) | 11.11% (9) | 92.13% (11.11%) | -0.28 (-2.26…+1.54) | 91.88% | 100.00% | 87.50% / 92.05% |  | 91.53% (178) / 100.00% (6) / 100.00% (1) |  | 4.05% |
| numeral | 9 | 264 | **reproduced 1536 of 1536**; a new word 84.96% (61 words, by tenth) | 65.15% | 65.15% | 77.78% | 0.348 | 19.091 | 65.15% |  | 64.71 (9) / 64.23 (9) / 64.98 (9) |  | 65.15% (264) |  | 93.18% (0.00%) | -28.03 (-52.68…+0.00) | 65.15% | 100.00% | 100.00% / 52.08% |  | 65.15% (9) / – / – |  | 8.20% |
| verb | 84 | 6972 | **89.47%** (83.8–94.2) | 91.49% | 91.75% | 67.86% | 0.064 | 4.529 | 89.47% | 89.54% | 91.16 (84) / 91.50 (84) / 91.59 (84) | 89.47% | 90.35% (6634) | 72.19% (338) | 90.39% (67.16%) | -0.92 (-4.58…+1.83) | 90.00% | 100.00% | 100.00% / 89.09% | 100.00% (2) | 91.10% (68) / 55.21% (16) / – |  | 22.73% |
| pronoun | 3 | 207 | **reproduced 969 of 987**; a new word 68.79% (15 words, by tenth) | 67.15% | 67.15% | 33.33% | 0.329 | 11.908 | 67.15% |  | 73.53 (3) / 73.13 (3) / 72.73 (3) |  | 67.15% (207) |  | 70.53% (0.00%) | -3.38 (-6.94…+0.00) | 67.15% | 100.00% | 0.00% / 67.15% |  | 67.15% (3) / – / – |  | 50.00% |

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
| noun | 1055 | 53% | 0% | 0% | 7% | 7% | 6% | 26% | 0% | 92.07% | 97.47% | 100.00% |
| proper_noun | 57 | 33% | 0% | 0% | 26% | 40% | 0% | 0% | 0% | 95.15% | 99.47% | 100.00% |
| adjective | 1067 | 84% | 0% | 0% | 6% | 9% | 0% | 0% | 0% | 91.93% | 99.90% | 100.00% |
| numeral | 92 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 65.15% | 100.00% | 100.00% |
| verb | 734 | 22% | 0% | 0% | 9% | 64% | 5% | 0% | 0% | 78.67% | 99.99% | 100.00% |
| pronoun | 68 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 67.15% | 98.18% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 91.93% (13080); under 30 forms (not in the mean): comparative 14.29% (7), superlative 14.29% (7)
- verb: present 93.35% (4409), imperfect 89.87% (1116), future 91.89% (333), conditional 89.77% (342), perfect 64.75% (383), aorist 35.29% (153), participle 85.78% (204); under 30 forms (not in the mean): infinitive 93.75% (16), gerund 87.50% (16)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 8 / 1 | 1 | 161 / 175 |
| proper_noun | 0 / 0 | 0 | 66 / 53 |
| adjective | 1 / 1 | 0 | 420 / 364 |
| numeral | 0 / 0 | 0 | 42 / 61 |
| verb | 4 / 3 | 0 | 1034 / 1005 |
| pronoun | 0 / 0 | 0 | 49 / 23 |

- noun: only the shipped grammar's: `्म+् → ्म+ after a vowel earlier in the stem`, `्म+्न → ्म+न`, `ज+्न → ज+्ञ`, `ा+क → ा+ट`, `ा+ग → ा+ड`, `्+यो → +ो`, `्व+्न → ्व+न`.
- adjective: only the shipped grammar's: `A → न after ज, ट, ठ, ड, ढ, ण, त, थ, द, ध, न, ल, श, स, none; ण after र, ष, ृ, ॄ (the nearest of ज, ट, ठ, ड, ढ, ण, त, थ, द, ध, न, र, ल, श, ष, स, ृ, ॄ before it, as written)`. Only the scored grammar's: `A → न after ं, ज, ट, ठ, ड, ण, त, थ, द, ध, न, ल, ळ, श, स, none; ण after र, ष, ृ, ॄ (the nearest of ं, ज, ट, ठ, ड, ण, त, थ, द, ध, न, र, ल, ळ, श, ष, स, ृ, ॄ before it, as written)`.
- verb: only the shipped grammar's: `A → न after क, ग, च, ज, ट, ठ, ण, त, द, ध, श, स, none; ण after र, ष, ृ (the nearest of क, ग, च, ज, ट, ठ, ण, त, द, ध, र, श, ष, स, ृ before it, as written)`, `अ‹अ → आ, इ → ऐ, उ → औ, उद → उदा, उप → उपा, ऊ → औ, ऋ → आर्, ऋच → अर्च, ओ → औ, सं → सम, सम → समा`, `[ा|े|्|ो|ू|ए]+ा → +`, `[ष|स]+ीष → +`. Only the scored grammar's: `A → न after क, ग, च, ज, ट, ठ, ण, त, द, ध, ब, भ, श, none; ण after र, ष, ृ (the nearest of क, ग, च, ज, ट, ठ, ण, त, द, ध, ब, भ, र, श, ष, ृ before it, as written)`, `अ‹अ → आ, इ → ऐ, उ → औ, उद → उदा, ऊ → औ, ऋ → आर्, ऋच → अर्च, ओ → औ, सं → सम`, `[ा|े|ौ|ो|ू|ए]+ा → +`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 2128 | 108410 |
| proper_noun | 1069 | 46676 |
| adjective | 2718 | 129176 |
| numeral | 877 | 34866 |
| verb | 5152 | 275795 |
| pronoun | 776 | 30388 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract sanskrit
cargo xtask build sanskrit
```
