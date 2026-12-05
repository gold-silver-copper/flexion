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
- `spellings.rs`: the words whose spelling their typed form doesn't show;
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
| noun | 37315 | 303 | 39 | 2170 | 7486 | 853 | 41 |
| proper_noun | 15865 | 137 | 48 | 634 | 1502 | 294 | 25 |
| adjective | 13253 | 20 | 17 | 335 | 324 | 70 | 0 |
| verb | 12056 | 148 | 32 | 760 | 810 | 414 | 10 |
| pronoun | 28 | 6 | 0 | 6 | 18 | 53 | 3 |
| numeral | 40 | 16 | 0 | 12 | 16 | 23 | 0 |
| adverb | 708 | 9 | 5 | 19 | 29 | 37 | 0 |

*Words*: the dictionary's words the grammar is learned from. *Sound laws*: changes
where a stem meets its ending (or farther, along a tier). *Rules*: the endings that
choose a paradigm. *Listed words*: words no rule gets right, listed with their paradigm.
*Irregular forms*: forms no paradigm gives, listed. *Listed by relations*: the words the
relations' rules get wrong, listed with the change they take.

## How well it does

A tenth of the words (by a hash of the word) was held out: the grammar scored here was
learned from the other nine tenths, and asked for every form the dictionary lists of
each held-out word, typed as the dictionary's headword. *Top-1*: its first answer is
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
training in turn (a tenth at a time where another part of speech's words teach it). A part
with no held-out words has no other score (–).

| | held-out words | forms | top-1 | top-3 | among the candidates | every cell right | calibration error | log loss | lemma in full | principal parts given | 1 / 2 / 3 forms given | features given | seen cells | unseen cells | floor (unseen) | against the floor | any listed form | homograph ceiling | on a training word / new root | lemma spelling | own / form-of / alt-of | phrases | irregular lines |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| noun | 3982 | 44410 | **93.42%** (92.9–93.9) | 98.73% | 98.84% | 77.15% | 0.003 | 0.697 | 93.42% | 95.80% | 94.90 / 95.43 / 95.65 | 96.24% | 93.45% (44378) | 56.25% (32) | 93.35% (59.38%) | +0.07 (-0.29…+0.43) | 93.70% | 99.23% | 95.21% / 93.08% |  | 92.44% (3112) / 98.90% (808) / 88.52% (62) |  | 1.73% |
| proper_noun | 1766 | 21405 | **94.00%** (93.3–94.7) | 99.15% | 99.34% | 81.54% | 0.005 | 0.549 | 94.00% | 95.03% | 95.29 / 96.36 / 97.42 | 94.92% | 94.13% (21288) | 70.09% (117) | 93.74% (82.05%) | +0.26 (-0.26…+0.81) | 94.19% | 97.11% | 98.13% / 93.37% |  | 94.12% (1760) / 38.46% (2) / 50.00% (4) |  | 1.36% |
| adjective | 1399 | 82693 | **99.94%** (99.9–100.0) | 99.99% | 99.99% | 98.28% | 0.000 | 0.008 | 99.94% |  | 99.95 / 99.95 / 99.95 |  | 99.94% (82693) |  | 99.99% (0.00%) | -0.05 (-0.07…-0.03) | 99.94% | 100.00% | 99.97% / 99.93% |  | 99.93% (1150) / 100.00% (241) / 100.00% (8) |  | 0.35% |
| verb | 1247 | 53684 | **97.14%** (96.4–97.9) | 99.30% | 99.30% | 90.62% | 0.009 | 0.486 | 97.14% | 98.24% | 98.10 / 98.24 / 98.78 | 97.30% | 97.15% (53520) | 95.12% (164) | 97.62% (92.68%) | -0.48 (-0.99…+0.00) | 97.43% | 99.77% | 95.62% / 97.48% |  | 97.17% (1234) / 100.00% (2) / 93.03% (11) |  | 1.44% |
| pronoun | 6 | 354 | **reproduced 1550 of 1550**; a new word 42.65% (28 words) | 81.64% | 81.64% | 50.00% | 0.656 | 5.799 | 81.64% |  | 97.70 / 97.66 / 97.62 |  | 81.64% (354) |  | 81.64% (0.00%) | +0.00 (+0.00…+0.00) | 81.64% | 100.00% | 0.00% / 81.64% |  | 75.00% (4) / 100.00% (1) / 89.83% (1) |  | 60.71% |
| numeral | 4 | 16 | **reproduced 329 of 329**; a new word 31.91% (40 words) | 75.00% | 100.00% | 50.00% | 0.314 | 1.343 | 50.00% |  | 100.00 / 100.00 / 100.00 |  | 66.67% (12) | 0.00% (4) | 100.00% (100.00%) | -50.00 (-100.00…+0.00) | 50.00% | 100.00% | 0.00% / 50.00% |  | 50.00% (4) / – / – |  | 20.00% |
| adverb | 64 | 128 | **93.75%** (87.5–98.4) | 93.75% | 93.75% | 93.75% | 0.068 | 3.280 | 93.75% | 100.00% | 100.00 / 0.00 / 0.00 |  | 93.75% (128) |  | 95.31% (0.00%) | -1.56 (-7.81…+3.12) | 93.75% | 100.00% | 100.00% / 93.65% |  | 93.65% (63) / – / 100.00% (1) |  | 5.23% |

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
| noun | 2921 | 69% | 0% | 0% | 3% | 12% | 4% | 11% | 0% | 93.42% | 99.99% | 100.00% |
| proper_noun | 1284 | 39% | 0% | 0% | 2% | 7% | 3% | 48% | 0% | 94.00% | 100.00% | 100.00% |
| adjective | 51 | 78% | 0% | 0% | 8% | 10% | 4% | 0% | 0% | 85.61% | 100.00% | 100.00% |
| verb | 1534 | 66% | 0% | 0% | 5% | 11% | 10% | 8% | 0% | 96.80% | 100.00% | 100.00% |
| pronoun | 65 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 81.64% | 100.00% | 100.00% |
| numeral | 8 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| adverb | 8 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | 93.75% | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 99.99% (82503), comparative 78.95% (95), superlative 77.89% (95)
- verb: non_past 95.28% (7436), past 97.86% (18590), conditional 97.77% (18605), imperative 93.61% (3707), impersonal 98.06% (1240), participle 97.50% (1602), adverbial_participle 96.51% (1260), verbal_noun 97.83% (1244)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
held-out tenth. Their sound laws (each with its tier) and irregular forms, side by side;
a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 39 / 39 | 33 | 853 / 856 |
| proper_noun | 48 / 46 | 36 | 294 / 301 |
| adjective | 17 / 17 | 16 | 70 / 53 |
| verb | 32 / 31 | 20 | 414 / 310 |
| pronoun | 0 / 0 | 0 | 53 / 6 |
| numeral | 0 / 0 | 0 | 23 / 23 |
| adverb | 5 / 5 | 5 | 37 / 37 |

- noun: only the shipped grammar's: `[k|l]+y → +i`, `i+y → i+`, `st+z → +ści`, `g+y → g+i`, `zy+e → z+e`, `zi+i → zi+`. Only the scored grammar's: `[k|l|g]+y → +i`, `zn+ie → +źnie`, `ś+a → +sia`, `ś+o → +sio`, `ś+i → +si`, `ś+u → +siu`.
- proper_noun: only the shipped grammar's: `e → ∅ after [b|c|d|i|j|l|m|n|p|r|s|t|w|z|ł|ż] in alternating stems (ˇ), before +.[a|e|i|ó], +.o., c+.$, c+.[^a|e|i|o|u|y|ó|ą|ę], cz+., [k|l|r|w|z]+.`, `ł+z → +l`, `[b|un|p|aw]+u → +ie`, `ż+i → ż+`, `[ż|yc]+ze → +y`, `ód+a → +oda`, `[im|uz]+u → +ie`, `ąd+u → ąd+zie`, `[nn|oz]+u → +ie`, `s+l → +śl`, `id+u → id+zie`, `yz+u → yz+ie`. Only the scored grammar's: `e → ∅ after [b|c|d|i|j|l|m|n|p|r|s|t|w|z|ł|ż] in alternating stems (ˇ), before +.., c+.$, c+.[^a|e|i|o|u|y|ó|ą|ę], cz+., [k|l|r|w|z]+.`, `[b|un|aw|p]+u → +ie`, `ż+ze → ż+y`, `im+u → im+ie`, `yc+ze → yc+y`, `[nn|uz]+u → +ie`, `[ąd|id]+u → +zie`, `oz+u → oz+ie`, `sn+i → +śni`, `s+ → +ś before l`.
- adjective: only the shipped grammar's: `s → ś after [a|e|i|o|u|y|ę]; z → ź after a in alternating stems (ˇ), before +.e..., +.i, .+i`. Only the scored grammar's: `s → ś after [a|e|i|o|u|y|ę] in alternating stems (ˇ), before +[c|n]i, +l, .+i`.
- verb: only the shipped grammar's: `ow → uj after [b|c|d|f|g|h|i|j|k|l|m|n|p|r|s|t|u|w|z|ł|ż]; yw → uj after [b|c|d|m|n|p|r|s|t|w|z|ł]; n → ń after [a|e|i|o|t|y]; iw → uj after [g|h|k]; t → cz after [o|p|ą]; k → cz after [a|u] in alternating stems (ˇ), before +$, +[c|m|ę]`, `a+e → a+`, `a+o → a+`, `o → ó after [d|g|k|m|n|p|r|s|w|ł]; ę → ą after [i|l] in alternating stems (ˇ), before +[^a|e|i|o|u|y|ó|ą|ę]$, +[^a|e|i|o|u|y|ó|ą|ę][c|m], +[^a|e|i|o|u|y|ó|ą|ę]ł$, +[^a|e|i|o|u|y|ó|ą|ę]ł.[y|z], [^a|e|i|o|u|y|ó|ą|ę]+$, [^a|e|i|o|u|y|ó|ą|ę]+c..$, [^a|e|i|o|u|y|ó|ą|ę]+m, [^a|e|i|o|u|y|ó|ą|ę]+ł$, [^a|e|i|o|u|y|ó|ą|ę]+ł.[y|z], [^a|e|i|o|u|y|ó|ą|ę][^a|e|i|o|u|y|ó|ą|ę]+$, [^a|e|i|o|u|y|ó|ą|ę][^a|e|i|o|u|y|ó|ą|ę]+.i[a|e|i|o|u|y|ó|ą|ę], [^a|e|i|o|u|y|ó|ą|ę][^a|e|i|o|u|y|ó|ą|ę]+.y`, `s → ś after [a|e|i|o|u|y|ą] in alternating stems (ˇ), before +$, +.i, .+i`, `z → ż after [a|i|o|ą|ę]; w → j after a in alternating stems (ˇ), before +$, +c..$, +[e|m|o|ą|ę]`, `i+y → i+`, `s+c → s+zc`, `e → a after [i|l] in alternating stems (ˇ), before +ł, [^a|e|i|o|u|y|ó|ą|ę]+ł`, `un+ij → u+ń`, `[d|z|w|b]+t → +et`, `fi+j → f+`. Only the scored grammar's: `ow → uj after [b|c|d|f|g|h|i|j|k|l|m|n|p|r|s|t|u|w|z|ł|ż]; yw → uj after [b|d|m|n|p|r|s|t|w|z|ł]; n → ń after [a|e|i|o|t|y]; iw → uj after [g|h|k]; t → cz after [o|p|ą]; k → cz after [a|u] in alternating stems (ˇ), before +$, +[c|m|ę]`, `y+ą → +ą`, `y+o → +o`, `yw+ie → +uje`, `yw+ią → +ują`, `[l|z|c|j]+ie → +e`, `li+on → l+on`, `li+ą → l+ą`, `z → ż after [a|i|o|ą]; w → j after a in alternating stems (ˇ), before +$, +[c|e|m|o|ą|ę]`, `in+ij → i+ń after a vowel earlier in the stem`, `l+y → l+i`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 13037 | 613595 |
| proper_noun | 4549 | 180199 |
| adjective | 1868 | 73319 |
| verb | 4993 | 236065 |
| pronoun | 827 | 31114 |
| numeral | 1052 | 39435 |
| adverb | 487 | 16685 |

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
