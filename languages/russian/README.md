# russian

Russian inflection for **any** Russian word, attested or not: noun declension,
adjectives (long and short forms), verbs (non-past, past, imperative,
participles, gerunds), each with how sure the grammar is and why. Stress is
not written: it is stripped from what you type and never written in answers.

```rust
use russian::*;

assert_eq!(noun("книга", Case::Genitive, Number::Plural), "книг");
assert_eq!(noun("стол", Case::Genitive, Number::Singular), "стола");
assert_eq!(adjective("новый", Case::Dative, Agreement::Feminine, Animacy::Inanimate), "новой");
assert_eq!(non_past("читать", Person::Third, Number::Plural), "читают");
assert_eq!(past("читать", Agreement::Feminine), "читала");
```

A noun's accusative is its genitive if it is animate and its nominative if not.
The grammar knows which for the dictionary's words, and guesses for the others;
tell it, and the guess is gone:

```rust
use russian::*;

let бокр = Noun::new("бокр");
assert_eq!(бокр.form((Case::Genitive, Number::Singular)), "бокра");
let animate = бокр.clone().animacy(Animacy::Animate);
assert_eq!(animate.form((Case::Accusative, Number::Singular)), "бокра");
let inanimate = бокр.animacy(Animacy::Inanimate);
assert_eq!(inanimate.form((Case::Accusative, Number::Singular)), "бокр");

// Each candidate says how likely it is and why.
for c in Noun::new("бокр").candidates((Case::Accusative, Number::Singular)) {
    println!("{c}");
}
```

## How it works

This crate is Russian inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's and the Russian Wiktionary's
Russian entries. Each part of speech is a module under `src/`, and has what its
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
- `compounds.rs`: whether a word written in parts inflects each part;
- `heads.rs`: the words a word ending in one inflects as, its front kept (compounds);
- `stems.rs`: the stem slots (the cells a word builds on one stem, learned from the
  words that put different stems in different cells) and the ending tables paradigms
  share over a slot, each named after its commonest word;
- `irregular.rs`: what no paradigm gives a word: the stem it lists for a slot, built
  with an ending table, and the forms no stem gives;
- `animacy.rs`: a word's animacy, which decides which cell some cells' forms
  come from.

A word the dictionary lists gets its own forms. Any other word gets the paradigm its
ending suggests, with a probability that says how often such a guess is right, and the
reason (the rule and its counts).

## The grammar

| | words | paradigms | sound laws | rules | listed words | irregular forms | listed by relations |
|---|---:|---:|---:|---:|---:|---:|---:|
| noun | 109037 | 180 | 6 | 1926 | 3975 | 2231 | 18 |
| proper_noun | 3024 | 38 | 2 | 148 | 162 | 170 | 9 |
| adjective | 67911 | 41 | 2 | 611 | 1112 | 124 | 4 |
| verb | 46913 | 347 | 37 | 2852 | 4520 | 650 | 115 |
| pronoun | 42 | 10 | 0 | 10 | 13 | 399 | 2 |
| numeral | 77 | 4 | 4 | 11 | 19 | 129 | 2 |
| adverb | 187 | 5 | 0 | 7 | 38 | 23 | 0 |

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
| noun | 2620 | 27734 | **94.79%** (94.2–95.3) | 99.39% | 99.48% | 78.13% | 0.006 | 0.409 | 94.79% | 95.76% | 96.00 (2619) / 96.07 (2619) / 96.18 (2619) | 97.50% | 94.79% (27727) | 100.00% (7) | 94.60% (71.43%) | +0.20 (-0.24…+0.66) | 95.12% | 99.82% | 97.53% / 93.92% |  | 94.71% (2402) / 96.68% (180) / 91.00% (38) |  | 0.54% |
| proper_noun | 340 | 2439 | **90.73%** (88.4–92.9) | 98.89% | 99.10% | 68.53% | 0.030 | 0.703 | 90.73% | 92.21% | 92.81 (340) / 92.15 (340) / 92.25 (340) | 96.92% | 90.73% (2439) |  | 93.28% (0.00%) | -2.54 (-3.81…-1.30) | 90.86% | 99.88% | 91.53% / 90.71% |  | 91.16% (331) / 100.00% (1) / 69.23% (8) |  | 2.18% |
| adjective | 3490 | 168907 | **99.75%** (99.6–99.9) | 99.99% | 99.99% | 98.17% | 0.002 | 0.013 | 99.75% |  | 99.83 (3490) / 99.89 (3490) / 99.88 (3490) |  | 99.75% (168895) | 0.00% (12) | 99.78% (91.67%) | -0.03 (-0.14…+0.08) | 99.75% | 99.94% | 99.67% / 99.77% |  | 99.12% (974) / 100.00% (2512) / 98.44% (4) |  | 0.07% |
| verb | 1305 | 20556 | **95.67%** (94.9–96.4) | 99.48% | 99.52% | 86.74% | 0.008 | 0.351 | 95.67% | 98.99% | 96.60 (1305) / 97.14 (1301) / 98.07 (1301) | 95.45% | 95.70% (20520) | 80.56% (36) | 96.55% (55.56%) | -0.88 (-1.38…-0.40) | 95.80% | 99.49% | 96.20% / 95.44% |  | 95.64% (1270) / 100.00% (29) / 81.44% (6) |  | 0.83% |
| pronoun | 4 | 188 | **reproduced 1974 of 1974**; a new word 48.83% (42 words, by tenth) | 97.87% | 97.87% | 50.00% | 0.309 | 1.378 | 54.26% |  | 95.65 (4) / 95.56 (4) / 95.45 (4) |  | 54.26% (188) |  | 75.00% (0.00%) | -20.74 (-62.23…+0.00) | 54.26% | 100.00% | 0.00% / 54.26% |  | 54.26% (4) / – / – |  | 30.95% |
| numeral | 4 | 153 | **reproduced 2986 of 2986**; a new word 82.35% (77 words, by tenth) | 94.12% | 94.12% | 75.00% | 0.005 | 2.199 | 94.12% |  | 93.96 (4) / 93.79 (4) / 93.62 (4) |  | 94.12% (153) |  | 100.00% (0.00%) | -5.88 (-32.53…+0.00) | 94.12% | 100.00% | 100.00% / 91.51% |  | 94.12% (4) / – / – |  | 24.68% |
| adverb | 19 | 19 | **reproduced 187 of 187**; a new word 77.01% (187 words, by tenth) | 68.42% | 68.42% | 63.16% | 0.322 | 11.904 | 63.16% |  | – (0) / – (0) / – (0) |  | 63.16% (19) |  | 78.95% (0.00%) | -15.79 (-31.58…+0.00) | 68.42% | 100.00% | 0.00% / 63.16% |  | 63.16% (19) / – / – |  | 12.30% |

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
| noun | 1444 | 82% | 0% | 0% | 1% | 7% | 6% | 3% | 0% | 94.79% | 99.47% | 100.00% |
| proper_noun | 226 | 88% | 0% | 0% | 3% | 7% | 1% | 1% | 0% | 90.73% | 99.86% | 100.00% |
| adjective | 426 | 71% | 0% | 0% | 0% | 5% | 0% | 24% | 0% | 98.08% | 99.93% | 100.00% |
| verb | 890 | 78% | 0% | 0% | 6% | 3% | 3% | 9% | 0% | 95.99% | 99.40% | 100.00% |
| pronoun | 86 | 95% | 0% | 0% | 0% | 5% | 0% | 0% | 0% | 54.26% | 100.00% | 100.00% |
| numeral | 9 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 94.12% | 100.00% | 100.00% |
| adverb | 7 | 14% | 0% | 0% | 71% | 0% | 14% | 0% | 0% | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 94.79% (27707); under 30 forms (not in the mean): noun_second_case 96.30% (27)
- adjective: adjective 99.85% (164030), short_adjective 96.31% (4877)
- verb: non_past 93.43% (7796), past 98.92% (5208), imperative 92.29% (2594), participle 97.01% (2909), gerund 98.29% (2049)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 6 / 6 | 5 | 2231 / 1817 |
| proper_noun | 2 / 3 | 2 | 170 / 105 |
| adjective | 2 / 1 | 1 | 124 / 128 |
| verb | 37 / 45 | 17 | 650 / 544 |
| pronoun | 0 / 0 | 0 | 399 / 363 |
| numeral | 4 / 4 | 4 | 129 / 120 |
| adverb | 0 / 0 | 0 | 23 / 21 |

- noun: only the shipped grammar's: `[иц|рш|ющ]+о → +е`. Only the scored grammar's: `[иц|ющ]+о → +е`.
- proper_noun: Only the scored grammar's: `[ч|ш|ц|ж|щ]+о → +е after [а|д|и|к|о|у|я]`.
- adjective: only the shipped grammar's: `[к|г]+е → +о`.
- verb: only the shipped grammar's: `[ч|ж]+ю → +у`, `ы+е → +ое`, `ы+й → +ой after a vowel earlier in the stem`, `ы+ю → +ою`, `[сн|сл|зн]+ь → +и`, `ре+жи → ре+жь`, `[бр|тр|др]+ь → +и`, `ск+и → +щи after a vowel earlier in the stem`, `яз+и → я+жи`, `ев+у → +у after a vowel earlier in the stem`, `ма+жи → ма+жь`, `[лн|мн|гл|гр|зл|рл|дл]+ь → +и`, `пт+и → п+чи`, `мо+чё → мо+же`, `н+й → +й`, `ни+ву → ни+ю`, `цв+ёт → цв+ет`, `бл+ь → бл+и`, `з+ь → з+и after [р|у|ы|ь]`, `он+ё → он+е after т`. Only the scored grammar's: `[ч|ж|ш]+ю → +у`, `з → ж after [а|и|я]; с → ш after [е|и|я]; т → ч after [о|п]; ск → щ after [е|о|ы]; х → ш after а; к → ч after а in alternating stems (ˇ), before +.$, +.[м|ш], +.т$, +.т[а|е|и|о|у|ы|э|ю|я|ё]`, `[сл|зн|тр|др]+ь → +и`, `ев+у → +у`, `ор+л → ор+`, `ск+и → +щи`, `[ре|а]+жи → +жь`, `кл+у → кл+ю`, `с+ч → +щ`, `х+е → +ше`, `х+и → +ши`, `ня+не → +ймё`, `ня+ну → +йму`, `ня+нь → +йми`, `[лн|мн]+ь → +и`, `[бл|рл|гр|дл]+ь → +и`, `и+ну → и+ю`, `ал+юё → ал+юе`, `ж+ег → ж+г`, `[гл|зл|юл]+ь → +и`, `жа+ну → ж+му`, `жа+нь → ж+ми`, `га+не → +жё`, `га+ну → г+у`, `га+нь → г+и`, `жа+не → ж+мё`, `ел+ё → ел+е after т`, `ел+у → ел+ю after [б|р|т]`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 14781 | 984840 |
| proper_noun | 1705 | 83686 |
| adjective | 2589 | 150979 |
| verb | 10599 | 747387 |
| pronoun | 829 | 38395 |
| numeral | 837 | 34443 |
| adverb | 367 | 12900 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract russian
cargo xtask build russian
```
