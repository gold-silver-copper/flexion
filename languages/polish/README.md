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
| noun | 35349 | 291 | 38 | 1861 | 6805 | 833 | 25 |
| proper_noun | 15021 | 128 | 52 | 609 | 1410 | 296 | 26 |
| adjective | 12565 | 20 | 17 | 321 | 332 | 65 | 6 |
| verb | 11445 | 118 | 33 | 687 | 777 | 530 | 21 |
| pronoun | 28 | 6 | 0 | 6 | 18 | 44 | 3 |
| numeral | 40 | 16 | 0 | 12 | 16 | 23 | 0 |
| adverb | 674 | 8 | 7 | 19 | 31 | 36 | 0 |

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
| noun | 3774 | 42045 | **93.48%** (92.9–94.0) | 98.76% | 98.88% | 77.29% | 0.004 | 0.687 | 93.48% | 95.81% | 94.96 (3771) / 95.54 (3771) / 95.87 (3769) | 96.36% | 93.50% (41997) | 75.00% (48) | 93.53% (77.08%) | -0.05 (-0.42…+0.32) | 93.76% | 99.25% | 95.71% / 93.12% |  | 92.50% (2939) / 98.93% (775) / 87.84% (60) |  | 1.73% |
| proper_noun | 1665 | 20180 | **94.01%** (93.3–94.7) | 99.10% | 99.31% | 81.26% | 0.009 | 0.574 | 94.01% | 95.06% | 95.21 (1664) / 96.24 (1664) / 97.28 (1664) | 94.93% | 94.22% (20023) | 67.52% (157) | 93.78% (80.89%) | +0.23 (-0.37…+0.79) | 94.15% | 97.15% | 98.03% / 93.42% |  | 94.13% (1659) / 38.46% (2) / 50.00% (4) |  | 1.48% |
| adjective | 1334 | 78848 | **99.95%** (99.9–100.0) | 99.99% | 99.99% | 98.58% | 0.000 | 0.008 | 99.95% |  | 99.95 (1334) / 99.95 (1334) / 99.95 (1334) |  | 99.95% (78848) |  | 99.99% (0.00%) | -0.04 (-0.06…-0.02) | 99.95% | 100.00% | 99.98% / 99.94% |  | 99.94% (1098) / 100.00% (229) / 100.00% (7) |  | 0.37% |
| verb | 1184 | 50956 | **95.83%** (95.0–96.6) | 98.95% | 99.00% | 85.98% | 0.018 | 0.733 | 95.83% | 98.26% | 97.04 (1184) / 97.43 (1184) / 98.39 (1184) | 95.90% | 95.83% (50943) | 100.00% (13) | 97.65% (100.00%) | -1.81 (-2.49…-1.16) | 96.13% | 99.77% | 95.14% / 95.96% |  | 95.91% (1174) / 100.00% (1) / 85.24% (9) |  | 2.71% |
| pronoun | 6 | 354 | **reproduced 1550 of 1550**; a new word 53.68% (28 words, by tenth) | 45.76% | 45.76% | 0.00% | 0.102 | 21.031 | 45.76% |  | 61.78 (6) / 61.70 (6) / 61.61 (6) |  | 45.76% (354) |  | 81.64% (0.00%) | -35.88 (-68.08…-9.04) | 45.76% | 100.00% | 0.00% / 45.76% |  | 37.29% (4) / 35.59% (1) / 89.83% (1) |  | 60.71% |
| numeral | 4 | 16 | **reproduced 329 of 329**; a new word 30.70% (40 words, by tenth) | 75.00% | 75.00% | 50.00% | 0.440 | 15.691 | 50.00% |  | 75.00 (4) / 75.00 (4) / 75.00 (4) |  | 50.00% (16) |  | 75.00% (0.00%) | -25.00 (-75.00…+0.00) | 50.00% | 100.00% | 0.00% / 50.00% |  | 50.00% (4) / – / – |  | 20.00% |
| adverb | 58 | 116 | **94.83%** (87.9–100.0) | 94.83% | 94.83% | 94.83% | 0.087 | 2.731 | 94.83% | 100.00% | 100.00 (58) / – (0) / – (0) |  | 94.83% (116) |  | 94.83% (0.00%) | +0.00 (-5.17…+5.17) | 94.83% | 100.00% | 0.00% / 94.83% |  | 94.74% (57) / – / 100.00% (1) |  | 5.34% |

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
| noun | 2742 | 70% | 0% | 0% | 4% | 11% | 4% | 11% | 0% | 93.48% | 98.57% | 100.00% |
| proper_noun | 1209 | 40% | 0% | 0% | 2% | 7% | 2% | 48% | 0% | 94.01% | 96.96% | 100.00% |
| adjective | 40 | 75% | 0% | 0% | 5% | 15% | 5% | 0% | 0% | 88.14% | 100.00% | 100.00% |
| verb | 2123 | 68% | 0% | 0% | 9% | 10% | 7% | 5% | 0% | 94.32% | 99.48% | 100.00% |
| pronoun | 192 | 0% | 0% | 0% | 33% | 67% | 0% | 0% | 0% | 45.76% | 100.00% | 100.00% |
| numeral | 8 | 50% | 0% | 0% | 0% | 50% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| adverb | 6 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 94.83% | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 99.99% (78668), comparative 82.22% (90), superlative 82.22% (90)
- verb: non_past 89.90% (7058), past 97.92% (17645), conditional 97.83% (17660), imperative 88.57% (3518), impersonal 98.13% (1177), participle 93.16% (1521), adverbial_participle 91.05% (1196), verbal_noun 97.97% (1181)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 38 / 45 | 30 | 833 / 735 |
| proper_noun | 52 / 46 | 37 | 296 / 307 |
| adjective | 17 / 17 | 16 | 65 / 50 |
| verb | 33 / 25 | 15 | 530 / 338 |
| pronoun | 0 / 0 | 0 | 44 / 35 |
| numeral | 0 / 0 | 0 | 23 / 18 |
| adverb | 7 / 6 | 6 | 36 / 29 |

- noun: only the shipped grammar's: `[k|l|g]+y → +i`, `[ch|j]+ze → +u`, `j+ie → j+u`, `e+ch → +ych after a vowel earlier in the stem`, `pi+n → p+n`, `uj+i → u+i`, `we+e → we+`, `ia+ → i+e after [c|m|w] before [ś|ź]`. Only the scored grammar's: `k+y → k+i`, `e → ∅ after [b|c|d|f|h|j|l|m|n|p|r|s|t|w|z|ł|ż] in alternating stems (ˇ), before +c..., +[i|n|z], +[t|ł]., [c|n|p]+[a|e|i|o|u|y|ó|ą|ę], [k|m|z|ż]+., l+e., l+i, l+o.., r+o..., r+u`, `[l|g]+y → +i`, `ó → o after [b|d|h|i|k|n|p|r|w|z|ł] in alternating stems (ˇ), before +.., .+.$, .+.[c|e|i|m|w], .z+.`, `ie → ∅ after [g|k|p|w] in alternating stems (ˇ), before +c..., +n, +ł., [c|l|p|s]+., r+., r.+., z+[a|e|i|o|u|y|ó|ą|ę]`, `[h|j]+ze → +u`, `zn+ie → +źnie`, `ź+i → +zi`, `ą → ę after [r|z] in alternating stems (ˇ), before b+.`, `ź+a → +zia`, `ź+o → +zio`, `te+e → te+`, `e+ch → +ych`, `se+l → +śl`, `zc+ → +c after r`.
- proper_noun: only the shipped grammar's: `e → ∅ after [b|c|d|i|j|l|m|n|p|r|s|t|w|z|ł|ż] in alternating stems (ˇ), before +.[a|e|i|ó], +.o., c+.$, c+.[^a|e|i|o|u|y|ó|ą|ę], cz+., [k|l|r|w|z]+.`, `k+y → k+i`, `ó → o after [b|c|d|g|h|i|j|k|m|n|p|r|t|w|z|ł] in alternating stems (ˇ), before +.., d+.., [g|l|w|z]+., j+.$, j+..$, j+..[h|i], r+., rz+., t+[a|e|i|o|u|y|ó|ą|ę]`, `[g|l]+y → +i`, `[i|u|e]+ie → +`, `ug+ie → u+dze after a vowel earlier in the stem`, `jk+ie → j+ce`, `ód+a → +oda`, `[im|uz]+u → +ie`, `ąd+u → ąd+zie`, `[nn|oz]+u → +ie`, `dz+ie → dz+u`, `id+u → id+zie`, `yz+u → yz+ie`, `oj+i → o+i`. Only the scored grammar's: `∅ → i after [g|k|m|w] in alternating stems (ˇ), before +e`, `e → ∅ after [b|c|d|i|j|l|m|n|p|r|s|t|w|z|ł|ż] in alternating stems (ˇ), before +.., c+.$, c+.[^a|e|i|o|u|y|ó|ą|ę], cz+., [k|l|r|w|z]+.`, `[k|g|l]+y → +i`, `ny+o → n+o`, `tk+ie → t+ce`, `ng+ie → n+dze`, `ug+ie → u+dze`, `[ąd|id]+u → +zie`, `[im|nn|oz|uz]+u → +ie`.
- adjective: only the shipped grammar's: `s → ś after [a|e|i|o|u|y|ę] in alternating stems (ˇ), before +.e..., +.i, .+i`. Only the scored grammar's: `s → ś after [a|e|i|o|u|y|ę] in alternating stems (ˇ), before +[c|n]i, +l, .+i`.
- verb: only the shipped grammar's: `ow → uj after [b|c|d|f|g|h|i|j|k|l|m|n|p|r|s|t|u|w|z|ł|ż]; yw → uj after [b|c|d|m|n|p|r|s|t|w|z|ł]; n → ń after [a|e|i|o|t|y]; t → cz after [o|p|ą]; k → cz after [a|u] in alternating stems (ˇ), before +$, +[c|m|ę]`, `[yw|iw]+z → +uj`, `yw+e → +uje`, `yw+ą → +ują`, `z → ż after [a|i|o|ą|ę] in alternating stems (ˇ), before +$, +c..$, +[e|m|o|ą|ę]`, `t+z → +cz`, `s+c → s+zc`, `un+ij → u+ń`, `ai+j → a+j`, `ai+o → a+jo`, `ai+ą → a+ją`, `[i|z|l]+z → +ej`, `s+cz → s+zcz`, `fi+j → f+`, `or+ej → or+z after a vowel earlier in the stem`, `g+ń → g+nij`, `y+cz → y+ż`, `y+k → y+g`. Only the scored grammar's: `[l|z|c|j]+ie → +e`, `y+o → +o`, `y+ą → +ą`, `[yw|iw]+e → +u`, `oi+j → +ój`, `[s|r]+ej → +z`, `i+n → +n`, `śc+z → +szcz`, `ś+c → +szcz before [e|ę]`, `[h|z|k|d|s|p]+nę → + before [l|ł]`.
- adverb: only the shipped grammar's: `g+e → +że`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 12235 | 577716 |
| proper_noun | 4438 | 176799 |
| adjective | 1786 | 70777 |
| verb | 4841 | 231554 |
| pronoun | 818 | 30928 |
| numeral | 920 | 34831 |
| adverb | 471 | 16240 |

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
