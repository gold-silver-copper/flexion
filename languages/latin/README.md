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
| noun | 15883 | 95 | 20 | 497 | 1300 | 267 | 57 |
| proper_noun | 8787 | 72 | 10 | 371 | 1003 | 152 | 13 |
| adjective | 27458 | 65 | 10 | 298 | 518 | 206 | 30 |
| verb | 6168 | 197 | 47 | 861 | 1085 | 484 | 62 |
| pronoun | 80 | 12 | 0 | 18 | 63 | 817 | 50 |
| numeral | 118 | 9 | 0 | 12 | 5 | 6 | 0 |
| adverb | 612 | 13 | 1 | 35 | 49 | 23 | 0 |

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
*Log loss*: bits per form, −log₂ of the probability it gives the right answer (a form
it doesn't give costs 5 bits a letter). *1 / 2 / 3 forms given*: top-1 of the other
forms, typed in full, given that many of the word's forms chosen at random.
*Seen* and *unseen cells*: top-1 on the cells some training word of the word's
paradigm has a form in, and on the others, derived
from other cells (with the number of forms). *Floor*: the CoNLL–SIGMORPHON 2017
shared task's non-neural baseline (letters only), and on the unseen cells. *Against the
floor*: the grammar's letters right less the floor's, on the same forms, with its 95%
interval (resampling words). *Any listed form*: top-1 where any of the forms the
dictionary lists in the cell counts. *Homograph ceiling*: the most any grammar could get
right, words typed alike getting one answer per cell. *On a training word / new root*:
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

| | held-out words | forms | top-1 | top-3 | among the candidates | every cell right | calibration error | log loss | lemma in full | principal parts given | 1 / 2 / 3 forms given | features given | seen cells | unseen cells | floor (unseen) | against the floor | any listed form | homograph ceiling | on a training word / new root | lemma spelling | own / form-of / alt-of | phrases | irregular lines |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| noun | 1565 | 17859 | **72.27%** (70.0–74.6) | 91.18% | 92.97% | 70.48% | 0.034 | 4.262 | 92.98% | 98.70% | 97.94 / 99.22 / 99.34 | 73.03% | 72.29% (17854) | 0.00% (5) | 58.98% (0.00%) | +13.28 (+10.41…+16.01) | 72.32% | 99.46% | 80.94% / 69.76% | 70.73% (984) | 72.53% (1379) / 83.25% (19) / 68.90% (167) |  | 1.16% |
| proper_noun | 834 | 5119 | **60.34%** (57.0–63.6) | 87.58% | 89.96% | 59.71% | 0.102 | 5.850 | 92.71% | 98.39% | 96.92 / 98.67 / 98.94 | 60.34% | 60.41% (5110) | 22.22% (9) | 60.44% (33.33%) | -0.10 (-3.89…+3.53) | 60.87% | 99.32% | 58.33% / 60.47% | 50.83% (362) | 60.14% (801) / – / 65.22% (33) |  | 1.64% |
| adjective | 2841 | 101595 | **86.83%** (85.6–88.0) | 97.17% | 97.29% | 85.78% | 0.022 | 1.991 | 99.22% | 99.46% | 99.60 / 99.65 / 99.66 |  | 86.83% (101594) | 0.00% (1) | 71.43% (0.00%) | +15.41 (+13.62…+17.23) | 86.94% | 99.60% | 88.62% / 85.82% | 86.01% (2151) | 76.84% (981) / 92.72% (1684) / 86.01% (176) |  | 0.48% |
| verb | 619 | 77103 | **74.78%** (71.5–78.1) | 93.68% | 96.88% | 66.24% | 0.038 | 2.914 | 84.19% | 98.79% | 95.29 / 95.40 / 95.71 |  | 74.79% (76910) | 72.54% (193) | 64.25% (11.92%) | +10.53 (+6.49…+14.51) | 74.86% | 98.43% | 84.82% / 71.30% | 86.49% (592) | 75.25% (541) / – / 71.64% (78) | 71.54% (16157) | 4.73% |
| pronoun | 9 | 268 | **reproduced 2211 of 2211**; a new word 26.01% (80 words, by tenth) | 21.27% | 37.31% | 0.00% | 0.191 | 32.637 | 15.27% |  | 28.85 / 31.56 / 34.89 |  | 10.45% (268) |  | 25.00% (0.00%) | -14.55 (-45.72…+10.50) | 14.55% | 100.00% | 0.00% / 10.45% | 14.29% (7) | 13.86% (7) / – / 0.00% (2) |  | 73.75% |
| numeral | 11 | 396 | **reproduced 3996 of 3996**; a new word 52.13% (118 words, by tenth) | 100.00% | 100.00% | 72.73% | 0.221 | 1.203 | 100.00% |  | 100.00 / 100.00 / 100.00 |  | 72.73% (396) |  | 72.73% (0.00%) | +0.00 (-36.36…+36.36) | 72.73% | 100.00% | 66.67% / 75.00% | 72.73% (11) | 62.50% (8) / – / 100.00% (3) |  | 0.85% |
| adverb | 63 | 175 | **82.86%** (72.9–91.6) | 98.86% | 98.86% | 82.54% | 0.098 | 1.355 | 98.35% | 96.72% | 98.28 / 0.00 / 0.00 |  | 82.86% (175) |  | 46.29% (0.00%) | +36.57 (+19.77…+53.14) | 83.43% | 100.00% | 50.00% / 84.02% | 83.33% (54) | 81.60% (58) / 100.00% (3) / 100.00% (2) |  | 5.56% |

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
| noun | 4953 | 16% | 76% | 0% | 2% | 4% | 0% | 2% | 0% | 72.27% | 100.00% | 100.00% |
| proper_noun | 2030 | 8% | 83% | 0% | 2% | 4% | 1% | 2% | 0% | 58.49% | 100.00% | 100.00% |
| adjective | 13376 | 2% | 92% | 0% | 0% | 2% | 1% | 3% | 0% | 80.99% | 99.95% | 100.00% |
| verb | 19443 | 46% | 39% | 0% | 6% | 3% | 0% | 6% | 0% | 75.15% | 100.00% | 100.00% |
| pronoun | 240 | 24% | 6% | 0% | 9% | 57% | 5% | 0% | 0% | 10.45% | 100.00% | 100.00% |
| numeral | 108 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 72.73% | 100.00% | 100.00% |
| adverb | 30 | 0% | 93% | 0% | 0% | 3% | 3% | 0% | 0% | 82.86% | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 72.27% (17856); under 30 forms (not in the mean): noun_locative 33.33% (3)
- proper_noun: proper_noun 60.55% (4862), proper_noun_locative 56.42% (257)
- adjective: adjective 86.84% (101478), comparative 75.00% (64), superlative 81.13% (53)
- verb: indicative 74.62% (37461), subjunctive 74.43% (24990), present_imperative 76.94% (2160), future_imperative 77.30% (3828), infinitive 73.76% (3064), participle 74.17% (2110), gerund 77.80% (2468), supine 72.21% (1022)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 20 / 18 | 14 | 267 / 217 |
| proper_noun | 10 / 9 | 4 | 152 / 113 |
| adjective | 10 / 9 | 8 | 206 / 202 |
| verb | 47 / 36 | 23 | 484 / 343 |
| pronoun | 0 / 0 | 0 | 817 / 579 |
| numeral | 0 / 0 | 0 | 6 / 6 |
| adverb | 1 / 0 | 0 | 23 / 24 |

- noun: only the shipped grammar's: `s → ∅ after [e|p|ā|ē|ō|ū]; ō → i after [d|g]; us → e after [d|l|m|n] in alternating stems (ˇ), before +[e|i|n|r|t|u|ē]`, `[r|n|l|x]+n → +`, `[p|b|ō|m]+tē → +ē`, `ui+e → u+e`, `ui+ē → u+ē`, `xi+e → x+e`. Only the scored grammar's: `s → ∅ after [e|p|ā|ē|ō|ū]; ō → i after [d|g]; us → e after [d|m|n] in alternating stems (ˇ), before +[e|i|n|r|t|u|ē]`, `[r|n|l]+n → +`, `[p|ō|b|y|m]+tē → +ē`, `cī+ → c+`.
- proper_noun: only the shipped grammar's: `i+e → +ī`, `ia+e → ia+`, `[n|r|l|t|o|d]+ni → +i`, `sa+e → sa+`, `ū+t → +unt`, `ēn+t → +ent`. Only the scored grammar's: `[y|p|ō]+de → +e`, `[p|y|ō]+di → +i`, `ē+d → ē+t`, `p+d → p+`, `as+ē → a+dē`.
- adjective: only the shipped grammar's: `ē → e after [c|d|i|l|p|r|t|u] in alternating stems (ˇ), before +.., .+..`, `ā → a after [p|r] in alternating stems (ˇ), before .+[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], .+[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].`. Only the scored grammar's: `ā → a after [d|p|r] in alternating stems (ˇ), before .+[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]`.
- verb: only the shipped grammar's: `u → ū after [b|i|l|n|p|r|s|t]; er → ∅ after s in alternating stems (ˇ), before +.[e|i|u|ē|ī|ū], +.tu[m|s], +.t[ī|ū], .+[c|s|x]`, `e → ē after [c|h|l|p|t|v] in alternating stems (ˇ), before +[c|x], g+.r[a|u|ā|ī|ō], g+.ri[m|n|t], g+.s., n+[e|s|ē], n+i[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].`, `n → ∅ after i; un → ū after [f|t]; um → ū after r; ō → i after n; ī → ē after s in alternating stems (ˇ), before +[c|t], +d.r[a|u|ā|ī|ō], +d.ri[m|n|t], +d.s., +e.[a|ā|ī], +e.i.., +i..[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.r[a|u|ā|ī|ō], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.ri[m|n|t], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.s., [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.[u|ī|ū]`, `sc+s → +v`, `sc+t → +t`, `g+x → +x`, `ec+i → ec+ after a vowel earlier in the stem`, `ru+s → ru+`, `g+c → +c`, `[d|x|b|t|s|n]+ēc → +āc`, `i+su → +īsu`, `i+sī → +īsī`, `i+sū → +īsū`, `b+id → b+`, `oc+it → oc+t after a vowel earlier in the stem`, `ēt+it → ē+ns`, `qu+c → +c`, `qu+x → +x`, `ss+t → ss+īt`, `[d|ēl]+ēx → +ēg`, `pā+t → pā+st`, `t+ūd → t+ud`, `īs+t → īs+`, `ōm+t → ōm+pt`. Only the scored grammar's: `u → ū after [b|i|l|n|p|s|t]; u → ūc after r in alternating stems (ˇ), before +.[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], .+[c|s|x]`, `sc+id → +v`, `ov+i → +ō`, `ov+u → +ōv`, `i → ē after [l|r|s] in alternating stems (ˇ), before +[c|x], +de.[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], +di, .+.r[a|ā], .+.ri[m|n|t], .+.rī., .+.s.`, `[ec|oc]+i → + after a vowel earlier in the stem`, `l+id → l+u`, `b+īv → b+`, `l+āc → l+ēc`, `ib+īt → ib+it`, `v+es → v+ī`, `īs+s → +u`, `[r|x|l|s|c|b]+īv → +u after [a|p]`.
- adverb: only the shipped grammar's: `L → that letter; l after none (the letter just before it, if one of l, r)`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 5831 | 209945 |
| proper_noun | 4971 | 174616 |
| adjective | 4917 | 180045 |
| verb | 10242 | 422951 |
| pronoun | 1388 | 64671 |
| numeral | 748 | 26603 |
| adverb | 653 | 23272 |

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
