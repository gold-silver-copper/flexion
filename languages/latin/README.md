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
| noun | 1451 | 16497 | **69.90%** (67.6–72.2) | 90.61% | 93.68% | 67.82% | 0.054 | 4.252 | 92.38% | 98.32% | 97.58 (1451) / 99.17 (1451) / 99.24 (1451) | 71.30% | 69.90% (16497) |  | 59.73% (0.00%) | +10.18 (+7.57…+12.77) | 70.02% | 99.58% | 79.06% / 67.54% | 67.91% (888) | 70.72% (1281) / 67.57% (19) / 63.19% (151) |  | 1.21% |
| proper_noun | 780 | 4815 | **57.18%** (53.6–60.8) | 86.02% | 88.43% | 57.31% | 0.044 | 6.407 | 93.81% | 98.37% | 97.00 (780) / 98.70 (780) / 98.69 (780) | 57.61% | 57.19% (4800) | 53.33% (15) | 61.20% (66.67%) | -4.03 (-8.00…-0.12) | 57.53% | 99.56% | 59.95% / 56.93% | 45.99% (337) | 57.74% (761) / – / 37.12% (19) |  | 1.62% |
| adjective | 2547 | 91147 | **82.72%** (81.3–84.2) | 96.93% | 97.18% | 81.82% | 0.048 | 2.160 | 98.95% | 99.36% | 99.70 (2547) / 99.73 (2547) / 99.75 (2547) |  | 82.72% (91110) | 81.08% (37) | 69.27% (81.08%) | +13.45 (+11.52…+15.39) | 82.79% | 99.53% | 84.04% / 82.02% | 80.54% (1917) | 74.75% (896) / 88.25% (1492) / 75.63% (159) |  | 0.47% |
| verb | 555 | 68551 | **74.34%** (70.7–77.8) | 93.56% | 96.01% | 66.67% | 0.054 | 3.444 | 85.53% | 98.97% | 96.28 (555) / 96.43 (555) / 96.59 (555) |  | 74.43% (68398) | 36.60% (153) | 65.50% (50.33%) | +8.84 (+4.34…+13.58) | 74.41% | 99.25% | 81.54% / 71.96% | 87.12% (520) | 74.43% (490) / 100.00% (1) / 73.25% (64) | 69.85% (14587) | 4.92% |
| pronoun | 8 | 214 | **reproduced 2298 of 2373**; a new word 23.01% (86 words, by tenth) | 39.25% | 43.93% | 0.00% | 0.422 | 19.442 | 42.25% |  | 46.34 (8) / 52.28 (8) / 53.97 (8) |  | 6.54% (214) |  | 37.38% (0.00%) | -30.84 (-65.53…+2.26) | 7.01% | 100.00% | 0.00% / 6.54% | 0.00% (1) | 8.97% (6) / – / 0.00% (2) |  | 74.32% |
| numeral | 8 | 287 | **reproduced 3728 of 3728**; a new word 47.45% (110 words, by tenth) | 87.46% | 87.46% | 50.00% | 0.351 | 11.534 | 100.00% |  | 100.00 (8) / 100.00 (8) / 100.00 (8) |  | 49.83% (287) |  | 73.87% (0.00%) | -24.04 (-62.50…+25.00) | 49.83% | 100.00% | 0.00% / 56.97% | 42.86% (7) | 42.63% (7) / – / 100.00% (1) |  | 0.91% |
| adverb | 71 | 198 | **64.14%** (53.5–75.3) | 89.90% | 89.90% | 61.97% | 0.112 | 6.782 | 94.16% | 92.65% | 96.97 (66) / – (0) / – (0) |  | 64.14% (198) |  | 48.99% (0.00%) | +15.15 (-1.52…+31.84) | 64.14% | 100.00% | 0.00% / 64.14% | 65.57% (61) | 64.32% (65) / 71.43% (4) / 50.00% (2) |  | 5.63% |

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
| noun | 4965 | 17% | 76% | 0% | 2% | 3% | 0% | 1% | 0% | 69.90% | 98.23% | 100.00% |
| proper_noun | 2062 | 7% | 86% | 0% | 2% | 3% | 1% | 1% | 0% | 55.54% | 99.01% | 100.00% |
| adjective | 15753 | 3% | 93% | 0% | 0% | 1% | 0% | 2% | 0% | 78.40% | 99.00% | 100.00% |
| verb | 17587 | 43% | 45% | 0% | 7% | 2% | 0% | 2% | 0% | 74.73% | 97.75% | 100.00% |
| pronoun | 200 | 25% | 15% | 0% | 8% | 52% | 0% | 0% | 0% | 6.54% | 96.84% | 100.00% |
| numeral | 144 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 49.83% | 100.00% | 100.00% |
| adverb | 71 | 0% | 89% | 0% | 3% | 8% | 0% | 0% | 0% | 64.14% | 99.81% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 69.90% (16493); under 30 forms (not in the mean): noun_locative 75.00% (4)
- proper_noun: proper_noun 57.36% (4573), proper_noun_locative 53.72% (242)
- adjective: adjective 82.73% (91004), comparative 75.68% (74), superlative 76.81% (69)
- verb: indicative 74.17% (33278), subjunctive 73.92% (22206), present_imperative 76.99% (1930), future_imperative 77.28% (3407), infinitive 72.83% (2716), participle 74.18% (1886), gerund 77.94% (2212), supine 70.52% (916)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 20 / 19 | 15 | 223 / 249 |
| proper_noun | 11 / 13 | 3 | 148 / 124 |
| adjective | 9 / 7 | 4 | 197 / 143 |
| verb | 42 / 45 | 15 | 509 / 421 |
| pronoun | 0 / 0 | 0 | 756 / 633 |
| numeral | 0 / 0 | 0 | 6 / 6 |
| adverb | 1 / 1 | 0 | 23 / 25 |

- noun: only the shipped grammar's: `s → ∅ after [e|p|ā|ē|ō|ū]; ō → i after [d|g]; us → e after [d|l|m|n] in alternating stems (ˇ), before +[e|i|n|r|t|u|ē]`, `[r|n|l|x]+n → +`, `[p|b|ō|m|y]+tē → +ē`, `ui+e → u+e`, `ui+ē → u+ē`. Only the scored grammar's: `s → ∅ after [e|p|ā|ē|ō|ū]; us → e after [d|m|n] in alternating stems (ˇ), before +[e|i|r|t|u|ē]`, `[r|n|l]+n → +`, `[p|b|ō|y]+tē → +ē`, `u+r → +or`.
- proper_noun: only the shipped grammar's: `i+e → +ī`, `ia+e → ia+`, `[n|r|l|u|t|o|d]+nī → +ī`, `[n|r|l|t|o|d]+ne → +e`, `[n|r|l|t|o|d]+ni → +i`, `sa+e → sa+`, `ū+t → +unt`, `ēn+t → +ent`. Only the scored grammar's: `[a|ia|sa]+e → +`, `[n|r|l|u|t|o|d]+n → +`, `s → nt after ū in alternating stems (ˇ), before +[e|i|ī]`, `[p|y|ō]+de → +e`, `[p|y|ō]+di → +i`, `ē+d → ē+t`, `ū+n → +un`, `p+d → p+`, `y+t → y+`, `ā+d → ā+t`.
- adjective: only the shipped grammar's: `ē → e after [c|d|i|l|p|r|t|u] in alternating stems (ˇ), before +.., .+..`, `x+i → +ci`, `x+ē → +cē`, `x+em → +cem`, `ā → a after [d|p|r] in alternating stems (ˇ), before .+[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], .+[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].`. Only the scored grammar's: `ēs → ed after p; s → t after [r|ā]; ex → ic after l in alternating stems (ˇ), before +.`, `ā → a after [d|p|r] in alternating stems (ˇ), before .+[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]`, `or+t → or+d`.
- verb: only the shipped grammar's: `d+t → +s`, `d+um → +sum`, `e → ē after [c|h|l|p|t|v] in alternating stems (ˇ), before +[c|x], g+.r[a|u|ā|ī|ō], g+.ri[m|n|t], g+.s., n+[e|s|ē], n+i[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].`, `b+t → +pt`, `g+x → +x`, `m+s → m+ps`, `m+tū → m+ptū`, `ru+s → ru+`, `rc+īv → r+s`, `[d|x|b|t|s|n]+ēc → +āc`, `g+c → +c`, `ūr+s → +uss`, `ūr+t → +ust`, `id+u → +ēd`, `uī+ss → uī+sīv`, `uī+st → uī+sīt`, `ēt+it → ē+ns`, `oc+it → oc+t after a vowel earlier in the stem`, `v+es → v+ī`, `v+ēd → v+īd`, `ol+t → +ult`, `ss+t → ss+īt`, `d+ēx → d+ēg`, `ns+t → ns+`, `pā+t → pā+st`, `t+ūd → t+ud`, `īs+t → īs+`. Only the scored grammar's: `u → ū after [b|i|n|p|s|t]; u → ūc after r; er → i after s in alternating stems (ˇ), before +.[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], .+[c|s|x]`, `e → ē after [c|h|l|p|t|v]; i → ē after [l|r|s]; in → ī after v; um → ū after r in alternating stems (ˇ), before +[c|x], .+e.[a|ā|ī|ō], .+e.i[m|n|t], .+i[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], .+s, .+ē.un`, `ūd+īt → ū+s`, `ūd+īv → ū+s`, `rg+īv → r+s`, `b+īv → +ps`, `īb+ī → ī+p`, `on+āv → on+u`, `b+ct → +ps`, `t+ct → +s`, `[ēp|rp]+īv → +s`, `[d|v|u]+ēv → +`, `ād+īv → ā+s`, `ūm+īt → ūm+pt`, `ūm+īv → ūm+ps`, `fī+s → fī+x`, `rp+ī → rp+`, `sc+c → +`, `ēp+īt → ēp+t`, `ōd+īt → ō+s`, `ōd+īv → ō+s`, `ū+ss → +uss`, `ū+st → +ust`, `ād+īt → ā+s`, `ūb+ī → ū+p`, `īs+s → +u`, `īs+īt → īs+`, `īs+īv → īs+`, `ag+īt → +āct`, `ag+īv → +ēg`.
- adverb: only the shipped grammar's: `L → that letter; l after none (the letter just before it, if one of l, r)`. Only the scored grammar's: `i+i → i+ after a vowel earlier in the stem`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 5686 | 203779 |
| proper_noun | 4912 | 173531 |
| adjective | 4722 | 173061 |
| verb | 10311 | 421817 |
| pronoun | 1180 | 56203 |
| numeral | 740 | 26701 |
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
