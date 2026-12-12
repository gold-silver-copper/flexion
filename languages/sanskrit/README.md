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
| verb | 959 | 59 | 4 | 138 | 283 | 812 | 261 |
| pronoun | 14 | 3 | 0 | 3 | 8 | 49 | 0 |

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
| noun | 552 | 13228 | **92.20%** (90.9–93.5) | 98.40% | 98.49% | 75.00% | 0.022 | 0.811 | 92.20% |  | 94.09 (552) / 95.60 (552) / 96.56 (552) | 97.20% | 92.20% (13228) |  | 92.53% (0.00%) | -0.33 (-1.41…+0.68) | 92.68% | 97.97% | 93.98% / 92.14% |  | 92.17% (539) / – / 93.27% (13) |  | 1.47% |
| proper_noun | 49 | 1176 | **95.15%** (89.6–99.1) | 96.77% | 96.77% | 83.67% | 0.035 | 1.681 | 95.15% |  | 96.27 (49) / 96.94 (49) / 96.89 (49) | 96.34% | 95.15% (1176) |  | 94.05% (0.00%) | +1.11 (-0.17…+2.98) | 95.15% | 100.00% | 0.00% / 95.15% |  | 95.05% (48) / – / 100.00% (1) |  | 2.50% |
| adjective | 186 | 13240 | **93.16%** (91.0–95.1) | 99.04% | 99.04% | 75.81% | 0.021 | 0.740 | 93.16% |  | 95.43 (186) / 96.77 (184) / 97.50 (184) |  | 93.22% (13231) | 0.00% (9) | 92.42% (11.11%) | +0.73 (-1.29…+2.53) | 93.19% | 100.00% | 85.71% / 93.45% |  | 92.85% (178) / 100.00% (6) / 100.00% (2) |  | 4.05% |
| numeral | 9 | 264 | **reproduced 1536 of 1536**; a new word 84.96% (61 words, by tenth) | 65.15% | 65.15% | 77.78% | 0.348 | 19.091 | 65.15% |  | 66.67 (9) / 65.45 (9) / 64.98 (9) |  | 65.15% (264) |  | 93.18% (0.00%) | -28.03 (-52.68…+0.00) | 65.15% | 100.00% | 100.00% / 52.08% |  | 65.15% (9) / – / – |  | 8.20% |
| verb | 91 | 6666 | **89.18%** (83.3–94.0) | 91.10% | 91.48% | 67.03% | 0.043 | 4.584 | 89.18% | 89.18% | 90.90 (91) / 90.72 (91) / 90.88 (91) | 89.18% | 89.57% (6557) | 66.06% (109) | 90.65% (83.49%) | -1.47 (-5.23…+1.48) | 89.24% | 100.00% | 100.00% / 88.78% | 50.00% (2) | 93.59% (63) / 52.05% (28) / – |  | 22.42% |
| pronoun | 2 | 144 | **reproduced 969 of 987**; a new word 68.79% (15 words, by tenth) | 96.53% | 96.53% | 50.00% | 0.035 | 1.597 | 96.53% |  | 96.48 (2) / 96.43 (2) / 96.38 (2) |  | 96.53% (144) |  | 100.00% (0.00%) | -3.47 (-6.94…+0.00) | 96.53% | 100.00% | 0.00% / 96.53% |  | 96.53% (2) / – / – |  | 50.00% |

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
| noun | 1032 | 50% | 0% | 0% | 11% | 7% | 6% | 26% | 0% | 92.20% | 97.47% | 100.00% |
| proper_noun | 57 | 33% | 0% | 0% | 26% | 40% | 0% | 0% | 0% | 95.15% | 99.47% | 100.00% |
| adjective | 906 | 86% | 0% | 0% | 5% | 9% | 0% | 0% | 0% | 93.26% | 99.90% | 100.00% |
| numeral | 92 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 65.15% | 100.00% | 100.00% |
| verb | 721 | 21% | 0% | 0% | 6% | 73% | 1% | 0% | 0% | 80.79% | 99.99% | 100.00% |
| pronoun | 5 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 96.53% | 98.18% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 93.26% (13224); under 30 forms (not in the mean): comparative 12.50% (8), superlative 0.00% (8)
- verb: present 92.82% (4124), imperfect 91.67% (1044), future 97.22% (324), conditional 94.75% (324), perfect 61.11% (414), aorist 42.51% (207), participle 85.43% (199); under 30 forms (not in the mean): infinitive 93.33% (15), gerund 86.67% (15)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 8 / 1 | 1 | 161 / 195 |
| proper_noun | 0 / 0 | 0 | 66 / 53 |
| adjective | 1 / 3 | 0 | 420 / 285 |
| numeral | 0 / 0 | 0 | 42 / 61 |
| verb | 4 / 3 | 1 | 812 / 656 |
| pronoun | 0 / 0 | 0 | 49 / 71 |

- noun: only the shipped grammar's: `्म+् → ्म+ after a vowel earlier in the stem`, `्म+्न → ्म+न`, `ज+्न → ज+्ञ`, `ा+क → ा+ट`, `ा+ग → ा+ड`, `्+यो → +ो`, `्व+्न → ्व+न`.
- adjective: only the shipped grammar's: `A → न after ज, ट, ठ, ड, ढ, ण, त, थ, द, ध, न, ल, श, स, none; ण after र, ष, ृ, ॄ (the nearest of ज, ट, ठ, ड, ढ, ण, त, थ, द, ध, न, र, ल, श, ष, स, ृ, ॄ before it, as written)`. Only the scored grammar's: `A → न after ज, ट, ठ, ड, ण, त, थ, द, ध, न, ल, ळ, श, स, none; ण after र, ष, ृ, ॄ (the nearest of ज, ट, ठ, ड, ण, त, थ, द, ध, न, र, ल, ळ, श, ष, स, ृ, ॄ before it, as written)`, `[ढ|च]+ाण → +ान`, `[ढ|च]+ेण → +ेन`.
- verb: only the shipped grammar's: `A → न after क, च, ज, ट, ठ, त, द, ध, ब, श, स, none; ण after र, ष, ृ (the nearest of क, च, ज, ट, ठ, त, द, ध, ब, र, श, ष, स, ृ before it, as written)`, `अ‹अ → आ, इ → ऐ, उ → औ, ऊ → औ, ऋ → आर्, ओ → औ, छि → अच्छि, पक → पक, यक → यक, सं → सम, सम → समा`, `[ष|स]+ीष → +`. Only the scored grammar's: `A → न after अ, क, ग, च, ज, ञ, ट, ठ, ण, त, द, ध, ब, श, स, none; र after इ; ण after र, ष (the nearest of अ, इ, क, ग, च, ज, ञ, ट, ठ, ण, त, द, ध, ब, र, श, ष, स before it, as written)`, `अ‹अ → आ, आम → आम, इ → ऐ, ईष → ऐष, उ → औ, ऊ → औ, ऋ → आर्, ओ → औ, छि → अच्छि, पक → पक, यक → यक, सं → सम`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 2128 | 108437 |
| proper_noun | 1069 | 46705 |
| adjective | 2718 | 129204 |
| numeral | 877 | 34895 |
| verb | 5249 | 273495 |
| pronoun | 776 | 30417 |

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
