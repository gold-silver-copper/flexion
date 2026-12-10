# polish

Polish inflection for **any** Polish word, attested or not: noun declension,
adjectives, and verbs (non-past, past and conditional by person and gender,
imperative, participles), each with how sure the grammar is and why.

```rust
use polish::*;

assert_eq!(noun("kot", Case::Genitive, Number::Singular), "kota");
assert_eq!(noun("ręka", Case::Locative, Number::Singular), "ręce");
assert_eq!(non_past("czytać", Person::First, Number::Singular), "czytam");
assert_eq!(past("czytać", Person::First, Agreement::Feminine), "czytałam");
```

Whether a masculine noun's genitive takes `-a` or `-u` can't be told from its
spelling; the grammar says how sure it is, and a form you know settles it:

```rust
use polish::*;

for c in Noun::new("blorp").candidates((Case::Genitive, Number::Singular)) {
    println!("{c}");
}
let blorp = Noun::new("blorp").given((Case::Genitive, Number::Singular), "blorpu");
assert_eq!(blorp.form((Case::Locative, Number::Singular)), "blorpie");
```

Left out: the mobile person endings (`żebym`, `kiedyś`, `gdzieśmy`). The
dictionary gives the same six forms on conjunctions, adverbs and particles,
but they attach to whatever word begins the clause: they are no inflection of
those words.

## How it works

This crate is Polish inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's
Polish entries. Each part of speech is a module under `src/`, and has what its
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
- `gender.rs`: a word's gender, which decides which cell some cells' forms
  come from.

A word the dictionary lists gets its own forms. Any other word gets the paradigm its
ending suggests, with a probability that says how often such a guess is right, and the
reason (the rule and its counts).

## The grammar

| | words | paradigms | sound laws | rules | listed words | irregular forms | listed by relations |
|---|---:|---:|---:|---:|---:|---:|---:|
| noun | 37315 | 296 | 40 | 1969 | 7214 | 855 | 40 |
| proper_noun | 15865 | 131 | 53 | 636 | 1510 | 357 | 24 |
| adjective | 13253 | 20 | 17 | 335 | 324 | 70 | 0 |
| verb | 12056 | 121 | 33 | 707 | 834 | 609 | 23 |
| pronoun | 28 | 6 | 0 | 6 | 18 | 44 | 3 |
| numeral | 40 | 16 | 0 | 12 | 16 | 23 | 0 |
| adverb | 708 | 8 | 7 | 19 | 29 | 37 | 0 |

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
| noun | 3982 | 44410 | **93.46%** (92.9–93.9) | 98.74% | 98.84% | 76.82% | 0.005 | 0.704 | 93.46% | 95.80% | 94.90 (3979) / 95.47 (3979) / 95.78 (3977) | 96.34% | 93.48% (44362) | 75.00% (48) | 93.28% (77.08%) | +0.18 (-0.19…+0.56) | 93.74% | 99.23% | 95.32% / 93.13% |  | 92.48% (3112) / 98.90% (808) / 88.79% (62) |  | 1.72% |
| proper_noun | 1766 | 21405 | **93.88%** (93.2–94.6) | 99.12% | 99.31% | 81.09% | 0.007 | 0.569 | 93.88% | 95.07% | 95.25 (1765) / 96.30 (1765) / 97.37 (1765) | 94.84% | 94.05% (21282) | 65.04% (123) | 93.55% (76.42%) | +0.33 (-0.21…+0.92) | 94.08% | 97.11% | 98.09% / 93.26% |  | 94.00% (1760) / 38.46% (2) / 50.00% (4) |  | 1.46% |
| adjective | 1399 | 82693 | **99.95%** (99.9–100.0) | 99.99% | 99.99% | 98.57% | 0.000 | 0.006 | 99.95% |  | 99.96 (1399) / 99.95 (1399) / 99.95 (1399) |  | 99.95% (82693) |  | 99.98% (0.00%) | -0.03 (-0.06…-0.01) | 99.95% | 100.00% | 99.98% / 99.94% |  | 99.94% (1150) / 100.00% (241) / 100.00% (8) |  | 0.35% |
| verb | 1247 | 53684 | **96.01%** (95.2–96.7) | 99.00% | 99.05% | 86.29% | 0.018 | 0.708 | 96.01% | 98.34% | 97.22 (1247) / 97.62 (1247) / 98.46 (1247) | 96.09% | 96.01% (53661) | 100.00% (23) | 97.65% (100.00%) | -1.63 (-2.29…-0.99) | 96.30% | 99.77% | 95.06% / 96.20% |  | 96.07% (1234) / 100.00% (2) / 88.09% (11) |  | 2.65% |
| pronoun | 6 | 354 | **reproduced 1550 of 1550**; a new word 53.68% (28 words, by tenth) | 45.76% | 45.76% | 0.00% | 0.102 | 21.031 | 45.76% |  | 61.78 (6) / 61.70 (6) / 61.61 (6) |  | 45.76% (354) |  | 72.60% (0.00%) | -26.84 (-59.04…+0.00) | 45.76% | 100.00% | 0.00% / 45.76% |  | 37.29% (4) / 35.59% (1) / 89.83% (1) |  | 60.71% |
| numeral | 4 | 16 | **reproduced 329 of 329**; a new word 30.70% (40 words, by tenth) | 75.00% | 75.00% | 50.00% | 0.440 | 15.691 | 50.00% |  | 75.00 (4) / 75.00 (4) / 75.00 (4) |  | 50.00% (16) |  | 75.00% (0.00%) | -25.00 (-75.00…+0.00) | 50.00% | 100.00% | 0.00% / 50.00% |  | 50.00% (4) / – / – |  | 20.00% |
| adverb | 64 | 128 | **93.75%** (87.5–98.4) | 93.75% | 93.75% | 93.75% | 0.087 | 3.298 | 93.75% | 100.00% | 100.00 (64) / – (0) / – (0) |  | 93.75% (128) |  | 95.31% (0.00%) | -1.56 (-7.81…+3.12) | 93.75% | 100.00% | 0.00% / 93.75% |  | 93.65% (63) / – / 100.00% (1) |  | 5.23% |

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
| noun | 2905 | 69% | 0% | 0% | 4% | 12% | 4% | 11% | 0% | 93.46% | 98.49% | 100.00% |
| proper_noun | 1309 | 40% | 0% | 0% | 2% | 7% | 3% | 47% | 0% | 93.88% | 96.81% | 100.00% |
| adjective | 44 | 82% | 0% | 0% | 5% | 9% | 5% | 0% | 0% | 88.07% | 100.00% | 100.00% |
| verb | 2140 | 69% | 0% | 0% | 9% | 10% | 7% | 6% | 0% | 94.47% | 99.51% | 100.00% |
| pronoun | 192 | 0% | 0% | 0% | 33% | 67% | 0% | 0% | 0% | 45.76% | 100.00% | 100.00% |
| numeral | 8 | 50% | 0% | 0% | 0% | 50% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| adverb | 8 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 93.75% | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 99.99% (82503), comparative 82.11% (95), superlative 82.11% (95)
- verb: non_past 90.08% (7436), past 98.11% (18590), conditional 98.02% (18605), imperative 88.75% (3707), impersonal 98.23% (1240), participle 93.26% (1602), adverbial_participle 91.27% (1260), verbal_noun 98.07% (1244)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 40 / 43 | 31 | 855 / 763 |
| proper_noun | 53 / 46 | 36 | 357 / 318 |
| adjective | 17 / 17 | 16 | 70 / 49 |
| verb | 33 / 27 | 16 | 609 / 466 |
| pronoun | 0 / 0 | 0 | 44 / 35 |
| numeral | 0 / 0 | 0 | 23 / 18 |
| adverb | 7 / 7 | 7 | 37 / 30 |

- noun: only the shipped grammar's: `[k|l|g]+y → +i`, `[l|h]+ie → +u`, `j+ie → j+u`, `j+ze → j+u`, `ne+e → ne+`, `pi+n → p+n`, `we+e → we+`, `uj+i → u+i`, `ia+ → i+e after [c|m|w] before [ś|ź]`. Only the scored grammar's: `k+y → k+i`, `e → ∅ after [b|c|d|f|h|j|l|m|n|p|r|s|t|w|z|ł|ż]; j → ∅ after [a|e|o|u] in alternating stems (ˇ), before +c..., +[i|n|z], +[t|ł]., [c|n|p]+[a|e|i|o|u|y|ó|ą|ę], [k|m|z|ż]+., l+e., l+i, l+o.., r+o..., r+u, w+..`, `[l|g]+y → +i`, `ie → ∅ after [g|k|p|w] in alternating stems (ˇ), before +c..., +n, +ł., [c|l|p|s]+., r+., r.+., z+[a|e|i|o|u|y|ó|ą|ę]`, `h+i → h+`, `l+ie → l+u`, `[h|j]+ze → +u`, `zn+ie → +źnie`, `ą → ę after [r|z] in alternating stems (ˇ), before [b|g]+.`, `[ne|we]+e → +`, `se+l → +śl`, `zc+ → +c after r`.
- proper_noun: only the shipped grammar's: `e → ∅ after [b|c|d|i|j|l|m|n|p|r|s|t|w|z|ł|ż] in alternating stems (ˇ), before +.[a|e|i], +.o., c+.$, c+.[^a|e|i|o|u|y|ó|ą|ę], [k|l|r|z]+.`, `k+y → k+i`, `ó → o after [b|g|h|i|j|k|m|n|p|r|t|w|z|ł] in alternating stems (ˇ), before +.., d+.., [g|j|l|w|z|ż]+., r+., rz+., t+[a|e|i|o|u|y|ó|ą|ę]`, `[g|l]+y → +i`, `[i|u|e]+ie → +`, `cz+ie → cz+u`, `ug+ie → u+dze after a vowel earlier in the stem`, `jk+ie → j+ce`, `ód+a → +oda`, `ż+ze → ż+y`, `uz+u → uz+ie`, `ąd+u → ąd+zie`, `[nn|oz]+u → +ie`, `yc+ze → yc+y`, `id+u → id+zie`, `yz+u → yz+ie`, `g+ie → +dze after [l|ł|ż]`. Only the scored grammar's: `∅ → i after [g|k|m|w] in alternating stems (ˇ), before +e`, `e → ∅ after [b|c|d|i|j|l|m|n|p|r|s|t|w|z|ł|ż] in alternating stems (ˇ), before +.., c+.$, c+.[^a|e|i|o|u|y|ó|ą|ę], cz+., [k|l|r|w|z]+.`, `[k|g|l]+y → +i`, `tk+ie → t+ce`, `ug+ie → u+dze`, `ż+ie → ż+u`, `ig+ie → i+dze`, `[ż|yc]+ze → +y`, `[ąd|id]+u → +zie`, `[nn|oz|uz]+u → +ie`.
- adjective: only the shipped grammar's: `s → ś after [a|e|i|o|u|y|ę]; z → ź after a in alternating stems (ˇ), before +.e..., +.i, .+i`. Only the scored grammar's: `s → ś after [a|e|i|o|u|y|ę] in alternating stems (ˇ), before +[c|n]i, +l, .+i`.
- verb: only the shipped grammar's: `ow → uj after [b|c|d|f|g|h|i|j|k|l|m|n|p|r|s|t|u|w|z|ł|ż]; yw → uj after [b|c|d|m|n|p|r|s|t|w|z|ł]; n → ń after [a|e|i|o|t|y]; t → cz after [o|p|ą]; k → cz after [a|u] in alternating stems (ˇ), before +$, +[c|m|ę]`, `[yw|iw]+z → +uj`, `yw+e → +uje`, `yw+ą → +ują`, `z → ż after [a|i|o|ą|ę] in alternating stems (ˇ), before +$, +c..$, +[e|m|o|ą|ę]`, `t+z → +cz`, `t+ą → +czą`, `s+c → s+zc`, `un+ij → u+ń`, `k+ą → +czą`, `[i|z|l]+z → +ej`, `s+cz → s+zcz`, `fi+j → f+`, `or+ej → or+z after a vowel earlier in the stem`, `g+ń → g+nij`, `y+cz → y+ż`, `y+k → y+g`. Only the scored grammar's: `[l|z|c|j]+ie → +e`, `y+ą → +ą`, `y+o → +o`, `[yw|iw]+e → +u`, `[t|k]+ą → +czą`, `oi+j → +ój`, `[s|r]+ej → +z`, `in+ij → i+ń`, `i+n → +n`, `ś+c → +szcz before [e|ę]`, `[h|k|z|d|s|p]+nę → + before [l|ł]`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 12691 | 600612 |
| proper_noun | 4432 | 179148 |
| adjective | 1837 | 72390 |
| verb | 4936 | 236783 |
| pronoun | 818 | 30928 |
| numeral | 920 | 34831 |
| adverb | 470 | 16203 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract polish
cargo xtask build polish
```
