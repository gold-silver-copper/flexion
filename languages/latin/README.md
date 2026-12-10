# latin

Latin inflection for **any** Latin word, attested or not: nouns, adjectives and
participles, verbs (every finite form, imperatives, infinitives, participles,
gerund, supine), with long vowels marked, each with how sure the grammar is
and why.

```rust
use latin::*;

assert_eq!(noun("rosa", Case::Ablative, Number::Plural), "rosīs");
assert_eq!(noun("rex", Case::Genitive, Number::Singular), "rēgis");
assert_eq!(adjective("bonus", Case::Dative, Gender::Feminine, Number::Singular), "bonae");
assert_eq!(
    indicative("amo", Voice::Active, Tense::Perfect, Person::Third, Number::Plural),
    "amāvērunt"
);
assert_eq!(
    subjunctive("amo", Voice::Active, SubjunctiveTense::Imperfect, Person::First, Number::Singular),
    "amārem"
);
```

**Vowel length.** A word typed without macrons is found anyway, and comes back
with its long vowels marked. For a word the dictionary doesn't have, the
grammar restores the marks by rules on the letters around each vowel (`-ātiō`,
`dē-`), but a stem's own vowel lengths can't be told from its spelling, and its
answers say so. Type the lemma with its macrons and say so, and they are
certain:

```rust
use latin::*;

let word = Noun::new("thēsaurus").spelled_in_full();
assert_eq!(word.form((Case::Genitive, Number::Singular)), "thēsaurī");
```

## How it works

This crate is Latin inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's
Latin entries. Each part of speech is a module under `src/`, and has what its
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
- `marks.rs`: how a letter typed without its mark (vowel length) is written;
- `spellings.rs`: the words whose spelling their typed form doesn't show;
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
| noun | 15176 | 94 | 20 | 475 | 1262 | 223 | 39 |
| proper_noun | 8375 | 72 | 11 | 371 | 946 | 148 | 8 |
| adjective | 26151 | 64 | 9 | 289 | 508 | 197 | 10 |
| verb | 5879 | 196 | 42 | 843 | 1053 | 509 | 62 |
| pronoun | 74 | 11 | 0 | 18 | 56 | 756 | 40 |
| numeral | 110 | 9 | 0 | 11 | 4 | 6 | 0 |
| adverb | 586 | 13 | 1 | 34 | 47 | 23 | 0 |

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
| noun | 1501 | 17141 | **69.80%** (67.4–72.0) | 90.95% | 93.03% | 68.29% | 0.037 | 4.321 | 92.77% | 98.57% | 97.82 (1500) / 99.15 (1500) / 99.29 (1500) | 70.47% | 69.82% (17136) | 0.00% (5) | 59.47% (0.00%) | +10.33 (+7.77…+13.11) | 69.85% | 99.36% | 77.97% / 67.47% | 67.66% (943) | 69.78% (1321) / 82.32% (18) / 68.59% (162) |  | 1.21% |
| proper_noun | 806 | 4953 | **60.79%** (57.3–64.2) | 87.24% | 89.40% | 60.30% | 0.061 | 6.046 | 92.55% | 98.47% | 96.73 (806) / 98.86 (806) / 99.13 (806) | 61.09% | 60.86% (4944) | 22.22% (9) | 61.22% (33.33%) | -0.42 (-4.39…+3.40) | 61.30% | 99.29% | 61.85% / 60.73% | 50.57% (350) | 60.37% (774) / – / 70.65% (32) |  | 1.62% |
| adjective | 2720 | 97272 | **82.16%** (80.7–83.6) | 96.06% | 96.20% | 81.14% | 0.032 | 2.696 | 99.21% | 99.42% | 99.60 (2720) / 99.63 (2720) / 99.64 (2720) |  | 82.16% (97271) | 0.00% (1) | 71.02% (0.00%) | +11.14 (+9.24…+13.04) | 82.26% | 99.58% | 83.95% / 81.17% | 80.50% (2067) | 76.10% (937) / 85.57% (1614) / 83.09% (169) |  | 0.47% |
| verb | 585 | 72703 | **71.01%** (67.4–74.8) | 92.62% | 96.54% | 62.74% | 0.050 | 3.272 | 83.05% | 98.71% | 95.03 (585) / 95.15 (585) / 95.57 (585) |  | 70.98% (72456) | 78.54% (247) | 63.99% (21.05%) | +7.02 (+2.73…+11.33) | 71.09% | 98.34% | 81.51% / 67.60% | 82.97% (558) | 71.42% (511) / – / 68.21% (74) | 67.03% (15168) | 4.92% |
| pronoun | 8 | 232 | **reproduced 2298 of 2373**; a new word 27.27% (86 words, by tenth) | 23.28% | 38.36% | 0.00% | 0.200 | 28.302 | 14.16% |  | 27.98 (8) / 27.62 (8) / 30.69 (8) |  | 7.33% (232) |  | 28.88% (0.00%) | -21.55 (-51.43…+3.56) | 8.19% | 100.00% | 0.00% / 7.33% | 16.67% (6) | 8.42% (7) / – / 0.00% (1) |  | 74.32% |
| numeral | 10 | 360 | **reproduced 3728 of 3728**; a new word 51.50% (110 words, by tenth) | 100.00% | 100.00% | 70.00% | 0.306 | 1.131 | 100.00% |  | 100.00 (10) / 100.00 (10) / 100.00 (10) |  | 70.00% (360) |  | 80.00% (0.00%) | -10.00 (-40.00…+20.00) | 70.00% | 100.00% | 66.67% / 71.43% | 70.00% (10) | 62.50% (8) / – / 100.00% (2) |  | 0.91% |
| adverb | 60 | 167 | **83.83%** (74.1–92.7) | 98.80% | 98.80% | 83.33% | 0.122 | 1.427 | 98.26% | 96.49% | 98.18 (55) / – (0) / – (0) |  | 83.83% (167) |  | 46.71% (0.00%) | +37.13 (+22.02…+52.44) | 84.43% | 100.00% | 50.00% / 85.09% | 84.62% (52) | 82.58% (55) / 100.00% (3) / 100.00% (2) |  | 5.63% |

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
| noun | 5177 | 15% | 77% | 0% | 2% | 4% | 0% | 2% | 0% | 69.80% | 98.23% | 100.00% |
| proper_noun | 1942 | 7% | 82% | 0% | 2% | 5% | 1% | 2% | 0% | 60.34% | 99.01% | 100.00% |
| adjective | 17355 | 1% | 94% | 0% | 0% | 2% | 1% | 2% | 0% | 77.07% | 99.00% | 100.00% |
| verb | 21079 | 43% | 43% | 0% | 6% | 4% | 0% | 4% | 0% | 71.27% | 97.75% | 100.00% |
| pronoun | 215 | 25% | 8% | 0% | 7% | 59% | 1% | 0% | 0% | 7.33% | 96.84% | 100.00% |
| numeral | 108 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 70.00% | 100.00% | 100.00% |
| adverb | 27 | 0% | 93% | 0% | 0% | 4% | 4% | 0% | 0% | 83.83% | 99.81% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 69.80% (17139); under 30 forms (not in the mean): noun_locative 50.00% (2)
- proper_noun: proper_noun 60.84% (4704), proper_noun_locative 59.84% (249)
- adjective: adjective 82.17% (97159), comparative 72.58% (62), superlative 76.47% (51)
- verb: indicative 70.87% (35319), subjunctive 70.68% (23562), present_imperative 73.24% (2040), future_imperative 73.57% (3617), infinitive 69.75% (2886), participle 70.06% (1987), gerund 74.10% (2332), supine 67.92% (960)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 20 / 18 | 14 | 223 / 211 |
| proper_noun | 11 / 7 | 3 | 148 / 118 |
| adjective | 9 / 9 | 7 | 197 / 216 |
| verb | 42 / 29 | 20 | 509 / 388 |
| pronoun | 0 / 0 | 0 | 756 / 568 |
| numeral | 0 / 0 | 0 | 6 / 6 |
| adverb | 1 / 0 | 0 | 23 / 24 |

- noun: only the shipped grammar's: `s → ∅ after [e|p|ā|ē|ō|ū]; ō → i after [d|g]; us → e after [d|l|m|n] in alternating stems (ˇ), before +[e|i|n|r|t|u|ē]`, `[r|n|l|x]+n → +`, `[p|b|ō|m|y]+tē → +ē`, `ui+e → u+e`, `ui+ē → u+ē`, `xi+e → x+e`. Only the scored grammar's: `s → ∅ after [e|p|ā|ē|ō|ū]; ō → i after [d|g]; us → e after [d|m|n] in alternating stems (ˇ), before +[e|i|n|r|t|u|ē]`, `[r|n|l]+n → +`, `[p|b|ō|y|m]+tē → +ē`, `cī+ → c+`.
- proper_noun: only the shipped grammar's: `i+e → +ī`, `ia+e → ia+`, `[n|r|l|u|t|o|d]+nī → +ī`, `[n|r|l|t|o|d]+ne → +e`, `[n|r|l|t|o|d]+ni → +i`, `sa+e → sa+`, `ū+t → +unt`, `ēn+t → +ent`. Only the scored grammar's: `ēs+e → +e`, `[n|r|l|u|t|o|d]+n → +`, `ē+d → ē+t`, `as+ē → a+dē`.
- adjective: only the shipped grammar's: `ē → e after [c|d|i|l|p|r|t|u] in alternating stems (ˇ), before +.., .+..`, `ā → a after [d|p|r] in alternating stems (ˇ), before .+[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], .+[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].`. Only the scored grammar's: `x → c after [ā|ī]; ēs → ed after p; ex → ic after l; s → d after r in alternating stems (ˇ), before +.`, `ā → a after [d|p|r] in alternating stems (ˇ), before .+[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]`.
- verb: only the shipped grammar's: `d+um → +sum`, `e → ē after [c|h|l|p|t|v] in alternating stems (ˇ), before +[c|x], g+.r[a|u|ā|ī|ō], g+.ri[m|n|t], g+.s., n+[e|s|ē], n+i[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].`, `g+t → +s`, `g+s → +s`, `g+x → +x`, `ru+s → ru+`, `rc+īv → r+s`, `[d|x|b|t|s|n]+ēc → +āc`, `g+c → +c`, `id+u → +ēd`, `b+id → b+`, `uī+ss → uī+sīv`, `uī+st → uī+sīt`, `ēt+it → ē+ns`, `oc+it → oc+t after a vowel earlier in the stem`, `l+āc → l+ēc`, `ss+t → ss+īt`, `d+ēx → d+ēg`, `ns+t → ns+`, `pā+t → pā+st`, `t+ūd → t+ud`, `īs+t → īs+`. Only the scored grammar's: `u → ū after [b|i|l|n|p|s|t]; u → ūc after r in alternating stems (ˇ), before +.[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], .+[c|s|x]`, `ov+i → +ō`, `ov+u → +ōv`, `l+id → l+u`, `īr+s → ī+sīv`, `īr+t → ī+sīt`, `id+id → id+`, `oc+i → oc+ after a vowel earlier in the stem`, `īs+s → +u`.
- adverb: only the shipped grammar's: `L → that letter; l after none (the letter just before it, if one of l, r)`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 5686 | 203791 |
| proper_noun | 4912 | 173531 |
| adjective | 4722 | 173062 |
| verb | 10311 | 421818 |
| pronoun | 1180 | 56197 |
| numeral | 740 | 26690 |
| adverb | 648 | 23089 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract latin
cargo xtask build latin
```
