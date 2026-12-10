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
| adjective | 64596 | 41 | 2 | 586 | 1076 | 123 | 4 |
| verb | 44612 | 340 | 45 | 2799 | 4326 | 642 | 111 |
| pronoun | 39 | 9 | 0 | 9 | 14 | 409 | 3 |
| numeral | 77 | 4 | 4 | 11 | 19 | 129 | 2 |
| adverb | 179 | 5 | 0 | 7 | 35 | 20 | 0 |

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
| noun | 2508 | 26575 | **94.74%** (94.1–95.3) | 99.39% | 99.48% | 78.19% | 0.007 | 0.410 | 94.74% | 95.81% | 96.02 (2507) / 96.09 (2507) / 96.21 (2507) | 97.46% | 94.74% (26568) | 100.00% (7) | 94.48% (85.71%) | +0.26 (-0.20…+0.69) | 95.04% | 99.81% | 97.42% / 93.93% |  | 94.65% (2299) / 96.61% (173) / 90.74% (36) |  | 0.55% |
| proper_noun | 325 | 2327 | **90.98%** (88.8–93.0) | 98.88% | 99.10% | 68.92% | 0.025 | 0.703 | 90.98% | 92.38% | 92.91 (325) / 92.31 (325) / 92.46 (325) | 96.82% | 90.98% (2327) |  | 93.68% (0.00%) | -2.71 (-4.12…-1.38) | 91.10% | 99.87% | 95.35% / 90.89% |  | 91.43% (316) / 100.00% (1) / 69.23% (8) |  | 1.94% |
| adjective | 3299 | 159650 | **99.77%** (99.6–99.9) | 99.99% | 99.99% | 98.18% | 0.002 | 0.013 | 99.77% |  | 99.80 (3299) / 99.85 (3299) / 99.88 (3299) |  | 99.77% (159642) | 0.00% (8) | 99.78% (87.50%) | -0.01 (-0.15…+0.10) | 99.77% | 99.94% | 99.77% / 99.77% |  | 99.21% (929) / 99.99% (2366) / 98.44% (4) |  | 0.07% |
| verb | 1233 | 19432 | **95.59%** (94.8–96.3) | 99.48% | 99.52% | 86.37% | 0.009 | 0.354 | 95.59% | 98.81% | 96.51 (1233) / 97.12 (1230) / 97.96 (1230) | 95.40% | 95.60% (19402) | 93.33% (30) | 96.58% (63.33%) | -0.99 (-1.51…-0.50) | 95.72% | 99.56% | 96.16% / 95.36% |  | 95.58% (1203) / 100.00% (24) / 81.44% (6) |  | 0.92% |
| pronoun | 4 | 188 | **reproduced 1833 of 1833**; a new word 40.53% (39 words, by tenth) | 97.87% | 97.87% | 50.00% | 0.287 | 1.303 | 54.26% |  | 95.65 (4) / 95.56 (4) / 95.45 (4) |  | 54.26% (188) |  | 78.19% (0.00%) | -23.94 (-71.81…+0.00) | 54.26% | 100.00% | 0.00% / 54.26% |  | 54.26% (4) / – / – |  | 38.46% |
| numeral | 4 | 153 | **reproduced 2986 of 2986**; a new word 82.35% (77 words, by tenth) | 94.12% | 94.12% | 75.00% | 0.005 | 2.199 | 94.12% |  | 93.96 (4) / 93.79 (4) / 93.62 (4) |  | 94.12% (153) |  | 100.00% (0.00%) | -5.88 (-32.53…+0.00) | 94.12% | 100.00% | 100.00% / 91.51% |  | 94.12% (4) / – / – |  | 24.68% |
| adverb | 19 | 19 | **reproduced 179 of 179**; a new word 77.65% (179 words, by tenth) | 68.42% | 68.42% | 63.16% | 0.319 | 11.899 | 63.16% |  | – (0) / – (0) / – (0) |  | 63.16% (19) |  | 78.95% (0.00%) | -15.79 (-31.58…+0.00) | 68.42% | 100.00% | 0.00% / 63.16% |  | 63.16% (19) / – / – |  | 11.17% |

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
| noun | 1398 | 82% | 0% | 0% | 1% | 8% | 6% | 3% | 0% | 94.74% | 99.50% | 100.00% |
| proper_noun | 210 | 87% | 0% | 0% | 3% | 7% | 1% | 1% | 0% | 90.98% | 99.86% | 100.00% |
| adjective | 368 | 68% | 0% | 0% | 0% | 5% | 1% | 25% | 0% | 98.12% | 99.93% | 100.00% |
| verb | 856 | 80% | 0% | 0% | 6% | 4% | 3% | 7% | 0% | 95.90% | 99.41% | 100.00% |
| pronoun | 86 | 95% | 0% | 0% | 0% | 5% | 0% | 0% | 0% | 54.26% | 100.00% | 100.00% |
| numeral | 9 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 94.12% | 100.00% | 100.00% |
| adverb | 7 | 14% | 0% | 0% | 71% | 0% | 14% | 0% | 0% | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 94.74% (26550); under 30 forms (not in the mean): noun_second_case 96.00% (25)
- adjective: adjective 99.87% (155053), short_adjective 96.37% (4597)
- verb: non_past 93.35% (7369), past 98.92% (4923), imperative 91.97% (2452), participle 97.02% (2750), gerund 98.25% (1938)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 4 / 4 | 2 | 2182 / 1770 |
| proper_noun | 2 / 3 | 1 | 136 / 97 |
| adjective | 2 / 1 | 1 | 123 / 126 |
| verb | 45 / 51 | 16 | 642 / 525 |
| pronoun | 0 / 0 | 0 | 409 / 356 |
| numeral | 4 / 4 | 4 | 129 / 120 |
| adverb | 0 / 0 | 0 | 20 / 18 |

- noun: only the shipped grammar's: `[к|г|х|ш|ч|ж|щ]+ы → +и`, `[иц|ющ|рш]+о → +е`. Only the scored grammar's: `[к|г|х|ш|ж|ч|щ]+ы → +и`, `[иц|ющ]+о → +е`.
- proper_noun: only the shipped grammar's: `[к|ч|г|ш|х|ж]+ы → +и`. Only the scored grammar's: `[к|г|ч|ш|х|ж]+ы → +и`, `[ч|ш|ц|ж|щ]+о → +е after [а|д|и|к|о|у|я]`.
- adjective: only the shipped grammar's: `[к|г]+е → +о`.
- verb: only the shipped grammar's: `[ч|ш|ж|щ]+я → +а`, `[ч|ж]+ю → +у`, `[о|е|а|и]+ь → +й`, `ы+е → +ое`, `ы+й → +ой after a vowel earlier in the stem`, `ы+ю → +ою`, `[а|ч|ж]+о → +е`, `[сн|сл|зн]+ь → +и`, `[ж|о|ш]+нё → +и`, `ус+ть → ус+ти`, `∅ → е after [б|д] in alternating stems (ˇ), before р+.$, р+.[м|ш], р+.т$, р+.т[а|е|и|о|у|ы|э|ю|я|ё]`, `[тр|бр|др]+ь → +и`, `ск+и → +щи after a vowel earlier in the stem`, `яз+и → я+жи`, `[е|ма]+жи → +жь`, `ев+у → +у after a vowel earlier in the stem`, `[лн|мн|рл|гр|гл|зл]+ь → +и`, `ис+ть → ис+ти`, `же+г → ж+г`, `же+ж → ж+ж`, `мо+к → мо+г`, `мо+чё → мо+же`, `н+й → +й`, `ни+ву → ни+ю`, `ю → у after д, ж, з, с, т, ч, ш, щ unless а, б, в, г, е, и, й, к, л, м, н, о, п, р, у, ф, х, ц, ъ, ы, ь, э, ю, я, ё comes between, not before е, й, ю, я`, `[дл|бл]+ь → +и`, `цв+ёт → цв+ет`, `з+ь → з+и after [у|ы|ь]`, `он+ё → он+е after т`. Only the scored grammar's: `[ч|ж|ш]+ю → +у`, `[ч|ж|ш]+я → +а`, `о+ь → о+и`, `[о|е|а]+ь → +й`, `з → ж after [а|и|я]; с → ш after [е|и|я]; т → ч after [е|о|п]; ск → щ after [е|о|ы]; х → ш after а; к → ч after а in alternating stems (ˇ), before +.$, +.[м|ш], +.т$, +.т[а|е|и|о|у|ы|э|ю|я|ё]`, `[сл|тр|др]+ь → +и`, `[ус|ис]+ть → +ти`, `ев+у → +у`, `[ж|о]+нё → +и`, `ск+и → +щи`, `кл+у → кл+ю`, `с+ч → +щ`, `[а|е]+жи → +жь`, `ня+не → +ймё`, `ня+ну → +йму`, `ня+нь → +йми`, `х+е → +ше`, `х+и → +ши`, `ло+г → ло+к`, `ло+же → ло+чё`, `[лн|мн|рл]+ь → +и`, `ал+юё → ал+юе`, `[бл|гр]+ь → +и`, `и+ну → и+ю`, `ж+ег → ж+г`, `жа+ну → ж+му`, `жа+нь → ж+ми`, `[гл|дл|зл|юл]+ь → +и`, `ж+еж → ж+ж`, `жа+не → ж+мё`, `[ч|ж|ш|щ|з|ц|в|р|с|т|д|б]+ю → +у after [ж|р|ч|ю]`, `ел+ё → ел+е after т`, `ел+у → ел+ю after [б|п|р|т]`, `[ж|ш]+мё → +и after бе`, `еж+м → е+г after б`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 14294 | 949959 |
| proper_noun | 1667 | 80274 |
| adjective | 2547 | 147721 |
| verb | 10434 | 732314 |
| pronoun | 798 | 37939 |
| numeral | 837 | 34443 |
| adverb | 364 | 12778 |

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
