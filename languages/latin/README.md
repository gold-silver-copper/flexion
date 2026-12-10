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
| noun | 15949 | 97 | 20 | 498 | 1301 | 228 | 39 |
| proper_noun | 8812 | 72 | 11 | 378 | 1013 | 150 | 9 |
| adjective | 27478 | 65 | 10 | 299 | 520 | 240 | 39 |
| verb | 6186 | 196 | 45 | 861 | 1086 | 474 | 71 |
| pronoun | 80 | 12 | 0 | 18 | 63 | 817 | 50 |
| numeral | 118 | 9 | 0 | 12 | 5 | 6 | 0 |
| adverb | 617 | 13 | 1 | 35 | 49 | 23 | 0 |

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
| noun | 1570 | 17918 | **72.17%** (69.9–74.3) | 91.06% | 92.86% | 70.38% | 0.034 | 4.333 | 93.00% | 98.71% | 98.00 (1569) / 99.25 (1569) / 99.34 (1569) | 72.93% | 72.19% (17913) | 0.00% (5) | 59.12% (0.00%) | +13.05 (+10.26…+15.71) | 72.22% | 99.39% | 81.00% / 69.61% | 70.75% (988) | 72.42% (1384) / 83.25% (19) / 68.90% (167) |  | 1.15% |
| proper_noun | 839 | 5155 | **60.72%** (57.3–64.1) | 87.53% | 89.91% | 60.07% | 0.105 | 5.874 | 92.86% | 98.30% | 96.83 (839) / 98.59 (839) / 98.94 (839) | 60.72% | 60.79% (5146) | 22.22% (9) | 60.78% (33.33%) | -0.06 (-3.96…+3.72) | 61.24% | 99.32% | 58.33% / 60.87% | 51.50% (367) | 60.53% (806) / – / 65.22% (33) |  | 1.65% |
| adjective | 2846 | 101773 | **86.85%** (85.5–88.1) | 97.17% | 97.30% | 85.77% | 0.022 | 1.988 | 99.21% | 99.46% | 99.60 (2846) / 99.66 (2846) / 99.66 (2846) |  | 86.85% (101772) | 0.00% (1) | 71.40% (0.00%) | +15.44 (+13.52…+17.27) | 86.96% | 99.60% | 88.62% / 85.85% | 86.07% (2154) | 77.02% (985) / 92.71% (1682) / 85.70% (179) |  | 0.48% |
| verb | 621 | 77329 | **74.72%** (71.4–77.9) | 93.70% | 96.89% | 66.34% | 0.035 | 2.896 | 84.23% | 98.79% | 95.31 (621) / 95.42 (621) / 95.72 (621) |  | 74.73% (77136) | 72.54% (193) | 64.31% (11.92%) | +10.41 (+6.00…+14.60) | 74.80% | 98.44% | 84.59% / 71.27% | 86.53% (594) | 75.18% (543) / – / 71.64% (78) | 71.19% (16190) | 4.75% |
| pronoun | 9 | 268 | **reproduced 2501 of 2578**; a new word 25.14% (93 words, by tenth) | 21.27% | 37.31% | 0.00% | 0.191 | 32.638 | 15.27% |  | 28.85 (9) / 31.56 (9) / 34.89 (9) |  | 10.45% (268) |  | 25.00% (0.00%) | -14.55 (-45.72…+10.50) | 14.55% | 100.00% | 0.00% / 10.45% | 14.29% (7) | 13.86% (7) / – / 0.00% (2) |  | 73.75% |
| numeral | 11 | 396 | **reproduced 3996 of 3996**; a new word 52.13% (118 words, by tenth) | 100.00% | 100.00% | 72.73% | 0.218 | 1.196 | 100.00% |  | 100.00 (11) / 100.00 (11) / 100.00 (11) |  | 72.73% (396) |  | 72.73% (0.00%) | +0.00 (-36.36…+36.36) | 72.73% | 100.00% | 66.67% / 75.00% | 72.73% (11) | 62.50% (8) / – / 100.00% (3) |  | 0.85% |
| adverb | 64 | 177 | **83.05%** (73.6–91.5) | 98.87% | 98.87% | 82.81% | 0.088 | 1.343 | 98.36% | 96.72% | 98.28 (58) / – (0) / – (0) |  | 83.05% (177) |  | 45.76% (0.00%) | +37.29 (+20.23…+52.81) | 83.62% | 100.00% | 50.00% / 84.21% | 83.64% (55) | 81.60% (58) / 100.00% (4) / 100.00% (2) |  | 5.51% |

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
| noun | 4987 | 16% | 76% | 0% | 2% | 4% | 0% | 2% | 0% | 72.17% | 98.30% | 100.00% |
| proper_noun | 2025 | 8% | 83% | 0% | 2% | 4% | 1% | 2% | 0% | 58.68% | 99.01% | 100.00% |
| adjective | 13384 | 2% | 92% | 0% | 0% | 2% | 1% | 3% | 0% | 81.63% | 99.05% | 100.00% |
| verb | 19548 | 46% | 39% | 0% | 6% | 3% | 0% | 6% | 0% | 75.09% | 97.75% | 100.00% |
| pronoun | 240 | 24% | 6% | 0% | 9% | 57% | 5% | 0% | 0% | 10.45% | 97.01% | 100.00% |
| numeral | 108 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 72.73% | 100.00% | 100.00% |
| adverb | 30 | 0% | 93% | 0% | 0% | 3% | 3% | 0% | 0% | 83.05% | 99.82% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 72.17% (17915); under 30 forms (not in the mean): noun_locative 33.33% (3)
- proper_noun: proper_noun 60.94% (4898), proper_noun_locative 56.42% (257)
- adjective: adjective 86.86% (101656), comparative 75.00% (64), superlative 83.02% (53)
- verb: indicative 74.55% (37569), subjunctive 74.36% (25062), present_imperative 77.03% (2168), future_imperative 77.38% (3842), infinitive 73.60% (3072), participle 74.05% (2116), gerund 77.87% (2476), supine 71.88% (1024)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 20 / 18 | 14 | 228 / 219 |
| proper_noun | 11 / 6 | 4 | 150 / 115 |
| adjective | 10 / 9 | 8 | 240 / 209 |
| verb | 45 / 34 | 23 | 474 / 367 |
| pronoun | 0 / 0 | 0 | 817 / 579 |
| numeral | 0 / 0 | 0 | 6 / 6 |
| adverb | 1 / 0 | 0 | 23 / 24 |

- noun: only the shipped grammar's: `s → ∅ after [e|p|ā|ē|ō|ū]; ō → i after [d|g]; us → e after [d|l|m|n] in alternating stems (ˇ), before +[e|i|n|r|t|u|ē]`, `[r|n|l|x]+n → +`, `[p|b|m|ō]+tē → +ē`, `ui+e → u+e`, `ui+ē → u+ē`, `xi+e → x+e`. Only the scored grammar's: `s → ∅ after [e|p|ā|ē|ō|ū]; ō → i after [d|g]; us → e after [d|m|n] in alternating stems (ˇ), before +[e|i|n|r|t|u|ē]`, `[r|n|l]+n → +`, `[p|b|ō|y|m]+tē → +ē`, `cī+ → c+`.
- proper_noun: only the shipped grammar's: `i+e → +ī`, `ia+e → ia+`, `[n|r|l|t|o|d]+ni → +i`, `sa+e → sa+`, `te+t → t+`, `ū+t → +unt`, `ēn+t → +ent`. Only the scored grammar's: `ē+d → ē+t`, `as+ē → a+dē`.
- adjective: only the shipped grammar's: `ē → e after [c|d|i|l|p|r|t|u] in alternating stems (ˇ), before +.., .+..`, `ā → a after [p|r] in alternating stems (ˇ), before .+[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], .+[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].`. Only the scored grammar's: `ā → a after [d|p|r] in alternating stems (ˇ), before .+[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]`.
- verb: only the shipped grammar's: `u → ū after [b|i|l|n|p|r|s|t]; er → ∅ after s in alternating stems (ˇ), before +.[e|i|u|ē|ī|ū], +.tu[m|s], +.t[ī|ū], .+[c|s|x]`, `e → ē after [c|h|l|p|t|v] in alternating stems (ˇ), before +[c|x], g+.r[a|u|ā|ī|ō], g+.ri[m|n|t], g+.s., n+[e|s|ē], n+i[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].`, `n → ∅ after i; un → ū after [f|t]; um → ū after r; ō → i after n; ī → ē after s in alternating stems (ˇ), before +[c|t], +d.r[a|u|ā|ī|ō], +d.ri[m|n|t], +d.s., +e.[a|ā|ī], +e.i.., +i..[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.r[a|u|ā|ī|ō], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.ri[m|n|t], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.s., [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.[u|ī|ū]`, `sc+s → +v`, `sc+t → +t`, `g+x → +x`, `ec+i → ec+ after a vowel earlier in the stem`, `ru+s → ru+`, `fī+ct → fī+x after a vowel earlier in the stem`, `g+c → +c`, `[d|x|b|t|s|n]+ēc → +āc`, `b+id → b+`, `oc+it → oc+t after a vowel earlier in the stem`, `ēt+it → ē+ns`, `qu+c → +c`, `qu+x → +x`, `ss+t → ss+īt`, `[d|ēl]+ēx → +ēg`, `pā+t → pā+st`, `t+ūd → t+ud`, `īs+t → īs+`, `ōm+t → ōm+pt`. Only the scored grammar's: `u → ū after [b|i|l|n|p|s|t]; u → ūc after r in alternating stems (ˇ), before +.[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], .+[c|s|x]`, `sc+id → +v`, `ov+i → +ō`, `ov+u → +ōv`, `[ec|oc]+i → + after a vowel earlier in the stem`, `l+id → l+u`, `b+īv → b+`, `l+āc → l+ēc`, `ib+īt → ib+it`, `īs+s → +u`, `[r|x|l|s|c|b]+īv → +u after [a|p]`.
- adverb: only the shipped grammar's: `L → that letter; l after none (the letter just before it, if one of l, r)`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 5855 | 210367 |
| proper_noun | 4983 | 175290 |
| adjective | 4918 | 180500 |
| verb | 10253 | 423274 |
| pronoun | 1388 | 64672 |
| numeral | 750 | 26675 |
| adverb | 653 | 23274 |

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
