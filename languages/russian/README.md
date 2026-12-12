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
| noun | 103707 | 180 | 4 | 1836 | 3764 | 2182 | 18 |
| proper_noun | 2883 | 38 | 2 | 144 | 141 | 136 | 8 |
| adjective | 64596 | 41 | 2 | 586 | 1032 | 123 | 4 |
| verb | 44612 | 340 | 45 | 2799 | 3150 | 642 | 111 |
| pronoun | 39 | 9 | 0 | 9 | 14 | 409 | 3 |
| numeral | 77 | 4 | 4 | 11 | 19 | 129 | 2 |
| adverb | 179 | 5 | 0 | 7 | 35 | 20 | 0 |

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
| noun | 2460 | 26101 | **94.76%** (94.1–95.4) | 99.30% | 99.41% | 78.29% | 0.007 | 0.447 | 94.76% | 95.87% | 96.24 (2460) / 96.39 (2460) / 96.62 (2460) | 97.41% | 94.76% (26100) | 100.00% (1) | 94.32% (0.00%) | +0.44 (+0.00…+0.91) | 95.03% | 99.87% | 97.20% / 94.01% |  | 94.76% (2288) / 96.45% (139) / 87.35% (33) |  | 0.55% |
| proper_noun | 322 | 2304 | **91.19%** (88.8–93.2) | 99.00% | 99.22% | 70.19% | 0.020 | 0.665 | 91.19% | 92.60% | 93.84 (322) / 93.86 (322) / 93.50 (322) | 97.31% | 91.19% (2304) |  | 94.10% (0.00%) | -2.91 (-4.47…-1.43) | 91.32% | 99.87% | 95.35% / 91.11% |  | 91.64% (316) / 100.00% (1) / 54.84% (5) |  | 1.94% |
| adjective | 3259 | 157581 | **99.84%** (99.7–99.9) | 100.00% | 100.00% | 98.71% | 0.002 | 0.008 | 99.84% |  | 99.93 (3259) / 99.93 (3259) / 99.94 (3259) |  | 99.84% (157581) |  | 99.86% (0.00%) | -0.02 (-0.11…+0.04) | 99.85% | 99.97% | 99.89% / 99.83% |  | 99.46% (898) / 99.99% (2357) / 98.47% (4) |  | 0.07% |
| verb | 1242 | 19381 | **96.26%** (95.5–97.0) | 99.40% | 99.46% | 87.36% | 0.009 | 0.401 | 96.26% | 98.82% | 97.65 (1242) / 98.25 (1238) / 98.71 (1238) | 96.16% | 96.27% (19368) | 76.92% (13) | 96.48% (30.77%) | -0.22 (-0.70…+0.22) | 96.67% | 99.26% | 97.47% / 95.68% |  | 96.21% (1199) / 96.83% (33) / 100.00% (10) |  | 0.92% |
| pronoun | 1 | 47 | **reproduced 1833 of 1833**; a new word 37.59% (39 words, by tenth) | 4.26% | 4.26% | 0.00% | 0.388 | 38.298 | 4.26% |  | 4.35 (1) / 4.44 (1) / 4.55 (1) |  | 4.26% (47) |  | 4.26% (0.00%) | +0.00 (+0.00…+0.00) | 4.26% | 100.00% | 0.00% / 4.26% |  | 4.26% (1) / – / – |  | 38.46% |
| numeral | 6 | 212 | **reproduced 2986 of 2986**; a new word 82.35% (77 words, by tenth) | 95.75% | 95.75% | 83.33% | 0.008 | 1.606 | 95.75% |  | 96.12 (6) / 96.50 (6) / 96.91 (6) |  | 95.75% (212) |  | 100.00% (0.00%) | -4.25 (-19.01…+0.00) | 95.75% | 100.00% | 100.00% / 94.55% |  | 95.75% (6) / – / – |  | 24.68% |
| adverb | 13 | 13 | **reproduced 179 of 179**; a new word 77.65% (179 words, by tenth) | 84.62% | 84.62% | 84.62% | 0.154 | 5.000 | 84.62% |  | – (0) / – (0) / – (0) |  | 84.62% (13) |  | 84.62% (0.00%) | +0.00 (+0.00…+0.00) | 84.62% | 100.00% | 0.00% / 84.62% |  | 84.62% (13) / – / – |  | 11.17% |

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
| noun | 1367 | 82% | 0% | 0% | 1% | 10% | 5% | 2% | 0% | 94.76% | 99.50% | 100.00% |
| proper_noun | 203 | 88% | 0% | 0% | 4% | 5% | 1% | 1% | 0% | 91.19% | 99.86% | 100.00% |
| adjective | 245 | 76% | 0% | 0% | 0% | 2% | 1% | 21% | 0% | 98.73% | 99.93% | 100.00% |
| verb | 725 | 60% | 0% | 0% | 6% | 5% | 11% | 18% | 0% | 96.44% | 99.41% | 100.00% |
| pronoun | 45 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 4.26% | 100.00% | 100.00% |
| numeral | 9 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 95.75% | 100.00% | 100.00% |
| adverb | 2 | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 0% | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 94.76% (26077); under 30 forms (not in the mean): noun_second_case 95.83% (24)
- adjective: adjective 99.91% (153126), short_adjective 97.55% (4455)
- verb: non_past 94.61% (7405), past 99.19% (4956), imperative 93.18% (2464), participle 96.52% (2672), gerund 98.67% (1884)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 4 / 6 | 1 | 2182 / 1757 |
| proper_noun | 2 / 3 | 2 | 136 / 104 |
| adjective | 2 / 1 | 0 | 123 / 126 |
| verb | 45 / 47 | 15 | 642 / 509 |
| pronoun | 0 / 0 | 0 | 409 / 320 |
| numeral | 4 / 4 | 4 | 129 / 124 |
| adverb | 0 / 0 | 0 | 20 / 19 |

- noun: only the shipped grammar's: `[к|г|х|ш|ч|ж|щ]+ы → +и`, `[иц|ющ|рш]+о → +е`, `[щ|ш|ч|ж|ц|к|г]+ям → +ам`. Only the scored grammar's: `[к|г|х|ш|ж|ч|щ]+ы → +и`, `[иц|ющ]+о → +е`, `[щ|ш|ч|ж|г|ц|к]+ям → +ам`, `[к|щ|ч|г|ж|х]+ым → +им`, `[к|щ|ч|ж|г|х]+ых → +их`.
- proper_noun: Only the scored grammar's: `[ч|ш|ц|ж|щ|й|е|а]+о → +е after [а|д|и|о|п|у|ю|я]`.
- adjective: only the shipped grammar's: `[к|х|г|ш|ж]+ы → +и`, `[к|г]+е → +о`. Only the scored grammar's: `[к|х|г|ш]+ы → +и`.
- verb: only the shipped grammar's: `[ч|ш|ж|щ]+я → +а`, `ов+у → +у`, `[ч|ж]+ю → +у`, `ы+й → +ой after a vowel earlier in the stem`, `[а|ч|ж]+о → +е`, `[сн|сл|зн]+ь → +и`, `[ж|о|ш]+нё → +и`, `ус+ть → ус+ти`, `∅ → е after [б|д] in alternating stems (ˇ), before р+.$, р+.[м|ш], р+.т$, р+.т[а|е|и|о|у|ы|э|ю|я|ё]`, `[тр|бр|др]+ь → +и`, `ор+л → ор+`, `еж+н → е+г`, `[е|ма]+жи → +жь`, `[лн|мн|рл|гр|гл|зл]+ь → +и`, `ис+ть → ис+ти`, `зв+у → з+ову`, `же+г → ж+г`, `же+ж → ж+ж`, `зв+ё → з+овё`, `мо+к → мо+г`, `н+й → +й`, `ни+ву → ни+ю`, `ю → у after д, ж, з, с, т, ч, ш, щ unless а, б, в, г, е, и, й, к, л, м, н, о, п, р, у, ф, х, ц, ъ, ы, ь, э, ю, я, ё comes between, not before е, й, ю, я`, `[дл|бл]+ь → +и`, `цв+ёт → цв+ет`, `ъе+ше → ъе+де`, `ъе+ши → ъе+зжай`, `ъе+шу → ъе+ду`, `з+ь → з+и after [у|ы|ь]`, `он+ё → он+е after т`. Only the scored grammar's: `в+в → в+ав`, `ов+й → +уй`, `ов+ю → +ую`, `ов+е → +уе`, `ж+ю → ж+у`, `ж+я → ж+а`, `[сл|тр|др]+ь → +и`, `[ус|ис]+ть → +ти`, `са+не → +ше`, `са+ну → +шу`, `са+нь → +ши`, `кл+у → кл+ю`, `бы+н → б+уд`, `х+е → +ше`, `х+и → +ши`, `ня+не → +ймё`, `ня+ну → +йму`, `ня+нь → +йми`, `[ре|ма]+жи → +жь`, `бл+у → бл+ю`, `ж+ег → ж+г`, `[лн|рл]+ь → +и`, `[ру|во]+зь → +зи`, `ж+еж → ж+ж`, `[мн|зл|бл|гр]+ь → +и`, `в+ой → в+и`, `в+оё → в+ё`, `ев+ою → ев+у`, `бл+юе → бл+юё`, `[гл|юл]+ь → +и`, `ел+ё → ел+е after т`, `он+ё → он+е after [а|с]т`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 14294 | 949995 |
| proper_noun | 1667 | 80303 |
| adjective | 8075 | 883889 |
| verb | 29076 | 3352866 |
| pronoun | 798 | 37974 |
| numeral | 837 | 34473 |
| adverb | 364 | 12807 |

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
