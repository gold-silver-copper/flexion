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
| noun | 58807 | 24 | 0 | 993 | 2128 | 83 | 0 |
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
| noun | 6086 | 6086 | **95.78%** (95.3–96.3) | 99.41% | 99.65% | 95.78% | 0.004 | 0.394 | 95.78% |  | – (0) / – (0) / – (0) | 96.24% | 95.78% (6086) |  | 95.17% (0.00%) | +0.61 (+0.16…+1.04) | 95.94% | 99.75% | 96.33% / 95.46% |  | 95.80% (5575) / 98.48% (197) / 93.63% (314) |  | 0.19% |
| adjective | 2497 | 7497 | **98.33%** (97.9–98.8) | 99.85% | 99.85% | 97.48% | 0.011 | 0.143 | 98.33% | 99.69% | 99.56 (2495) / 99.68 (2452) / 100.00 (53) |  | 98.33% (7492) | 100.00% (5) | 98.32% (100.00%) | +0.01 (-0.31…+0.36) | 98.37% | 100.00% | 99.28% / 97.94% |  | 98.37% (2388) / 100.00% (41) / 96.04% (68) |  | 0.20% |
| verb | 1233 | 67385 | **98.85%** (98.4–99.2) | 99.46% | 99.47% | 95.78% | 0.007 | 0.298 | 98.85% | 99.41% | 99.11 (1232) / 99.29 (1232) / 99.33 (1231) | 98.83% | 98.85% (67385) |  | 99.00% (0.00%) | -0.15 (-0.50…+0.19) | 98.90% | 99.96% | 98.47% / 99.01% |  | 99.13% (1136) / 100.00% (9) / 95.04% (88) |  | 1.79% |
| participle | 781 | 2343 | **100.00%** (100.0–100.0) | 100.00% | 100.00% | 100.00% | 0.000 | 0.000 | 100.00% |  | 100.00 (781) / 100.00 (781) / – (0) |  | 100.00% (2343) |  | 100.00% (0.00%) | +0.00 (+0.00…+0.00) | 100.00% | 100.00% | 100.00% / 100.00% |  | 100.00% (11) / 100.00% (770) / – |  | 0.03% |
| determiner | 7 | 19 | **reproduced 108 of 108**; a new word 87.96% (42 words, by tenth) | 84.21% | 84.21% | 71.43% | 0.211 | 3.421 | 78.95% |  | 75.00 (6) / 66.67 (6) / – (0) |  | 88.24% (17) | 0.00% (2) | 84.21% (0.00%) | -5.26 (-15.79…+0.00) | 78.95% | 100.00% | 100.00% / 75.00% |  | 78.95% (7) / – / – |  | 11.90% |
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
| noun | 257 | 84% | 0% | 0% | 6% | 0% | 4% | 5% | 0% | 95.78% | 98.43% | 100.00% |
| adjective | 125 | 90% | 0% | 0% | 3% | 4% | 2% | 0% | 0% | 96.35% | 99.85% | 100.00% |
| verb | 777 | 49% | 0% | 0% | 24% | 18% | 5% | 3% | 0% | 98.81% | 99.88% | 100.00% |
| participle | 0 | – | – | – | – | – | – | – | – | 100.00% | 100.00% | 100.00% |
| determiner | 4 | 25% | 0% | 0% | 50% | 25% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| adverb | 1 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 98.36% (7444), superlative 94.34% (53)
- verb: verb 98.87% (51462), imperative 98.68% (6121), negative_imperative 98.99% (6123), gerund 99.27% (1230), participle 98.24% (2449)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 0 / 0 | 0 | 83 / 70 |
| adjective | 1 / 3 | 1 | 50 / 66 |
| verb | 14 / 11 | 9 | 770 / 687 |
| participle | 0 / 0 | 0 | 3 / 3 |
| determiner | 0 / 0 | 0 | 7 / 7 |
| adverb | 0 / 0 | 0 | 6 / 5 |

- adjective: Only the scored grammar's: `i+h → +`, `[cc|nc]+i → +hi`.
- verb: only the shipped grammar's: `[d|g|v|r|m|t|l|n]+gg → +`, `[eg|og|ec|ug]+i → +hi`, `g+s → +ss`, `[l|n]+ss → +s`, `al+r → a+r`. Only the scored grammar's: `ic+e → ic+he after a vowel earlier in the stem`, `[eg|og|oc|ec|ug]+i → +hi`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 2045 | 106831 |
| adjective | 1006 | 42697 |
| verb | 4794 | 192875 |
| participle | 341 | 11708 |
| determiner | 370 | 12336 |
| adverb | 305 | 10273 |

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
