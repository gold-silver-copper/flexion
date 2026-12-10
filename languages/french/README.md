# french

French inflection for **any** French word, attested or not: noun plurals,
adjective and participle agreement, and the whole simple conjugation
(indicative, subjunctive, imperative, participles), each with how sure the
grammar is and why.

```rust
use french::*;

assert_eq!(noun("cheval", Number::Plural), "chevaux");
assert_eq!(adjective("beau", Gender::Feminine, Number::Singular), "belle");
assert_eq!(before_vowel("nouveau"), "nouvel");
assert_eq!(verb("appeler", Tense::Present, Person::First, Number::Singular), "appelle");
assert_eq!(verb("manger", Tense::Present, Person::First, Number::Plural), "mangeons");
assert_eq!(verb("prendre", Tense::PastHistoric, Person::Third, Number::Singular), "prit");
assert_eq!(agreeing_participle("prendre", Gender::Feminine, Number::Plural), "prises");
```

Accents and `ç` are letters: `pêcher` and `pécher` are two words.

Left out: proper nouns, whose dictionary entries give no forms (a French
name doesn't inflect).

## How it works

This crate is French inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's
French entries. Each part of speech is a module under `src/`, and has what its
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
| noun | 41061 | 15 | 0 | 256 | 599 | 271 | 0 |
| adjective | 17279 | 16 | 5 | 230 | 451 | 58 | 0 |
| verb | 6958 | 55 | 16 | 282 | 144 | 195 | 8 |
| participle | 6190 | 5 | 0 | 17 | 25 | 2 | 0 |
| determiner | 47 | 9 | 1 | 14 | 11 | 13 | 5 |
| adverb | 2 | 2 | 0 | 1 | 0 | 0 | 0 |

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
| noun | 4127 | 4127 | **97.67%** (97.2–98.1) | 99.66% | 99.78% | 97.67% | 0.007 | 0.215 | 97.67% |  | – (0) / – (0) / – (0) | 97.67% | 97.67% (4127) |  | 97.07% (0.00%) | +0.61 (+0.27…+0.97) | 98.06% | 99.88% | 97.01% / 97.88% |  | 98.12% (3724) / 99.15% (236) / 85.63% (167) |  | 0.66% |
| adjective | 1754 | 5262 | **97.53%** (96.9–98.1) | 99.47% | 99.49% | 96.58% | 0.008 | 0.314 | 97.53% | 99.94% | 98.77 (1753) / 99.66 (1753) / 100.00 (2) |  | 97.57% (5260) | 0.00% (2) | 97.83% (50.00%) | -0.30 (-0.74…+0.11) | 97.61% | 100.00% | 99.22% / 97.12% |  | 97.92% (1699) / – / 85.45% (55) |  | 0.28% |
| verb | 705 | 33024 | **98.84%** (98.2–99.4) | 99.68% | 99.68% | 97.73% | 0.009 | 0.171 | 98.84% | 99.40% | 99.32 (704) / 99.37 (704) / 99.50 (704) |  | 98.84% (33024) |  | 99.27% (0.00%) | -0.43 (-0.93…-0.04) | 98.88% | 100.00% | 99.80% / 98.60% |  | 98.89% (687) / – / 96.92% (18) |  | 0.91% |
| participle | 605 | 1815 | **99.83%** (99.5–100.0) | 100.00% | 100.00% | 99.83% | 0.006 | 0.013 | 99.83% |  | 100.00 (605) / 100.00 (605) / – (0) |  | 99.83% (1815) |  | 99.34% (0.00%) | +0.50 (+0.00…+1.16) | 99.83% | 100.00% | 100.00% / 99.80% |  | 100.00% (1) / 99.83% (604) / – |  | 0.03% |
| determiner | 6 | 13 | **reproduced 100 of 102**; a new word 47.06% (48 words, by tenth) | 61.54% | 61.54% | 50.00% | 0.537 | 15.386 | 46.15% |  | 57.14 (4) / 66.67 (3) / – (0) |  | 46.15% (13) |  | 69.23% (0.00%) | -23.08 (-64.29…+0.00) | 46.15% | 100.00% | 0.00% / 46.15% |  | 46.15% (6) / – / – |  | 21.28% |
| adverb | 0 | 0 | **reproduced 4 of 4**; a new word 0.00% (2 words) | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | 0.00% |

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
| noun | 96 | 75% | 0% | 0% | 5% | 0% | 17% | 3% | 0% | 97.67% | 99.67% | 100.00% |
| adjective | 130 | 76% | 0% | 0% | 3% | 18% | 3% | 0% | 0% | 97.57% | 99.92% | 100.00% |
| verb | 384 | 69% | 0% | 0% | 6% | 22% | 3% | 0% | 0% | 98.95% | 99.96% | 100.00% |
| participle | 3 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 99.83% | 99.97% | 100.00% |
| determiner | 7 | 29% | 0% | 0% | 29% | 43% | 0% | 0% | 0% | – | 98.04% | 100.00% |
| adverb | – | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 97.57% (5260); under 30 forms (not in the mean): before_vowel 0.00% (2)
- verb: verb 98.82% (29512), imperative 98.95% (2103), participle 99.08% (1409)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 0 / 0 | 0 | 271 / 222 |
| adjective | 5 / 7 | 2 | 58 / 52 |
| verb | 16 / 14 | 12 | 195 / 217 |
| participle | 0 / 0 | 0 | 2 / 2 |
| determiner | 1 / 0 | 0 | 13 / 12 |
| adverb | 0 / 0 | 0 | 0 / 0 |

- adjective: only the shipped grammar's: `[s|x|ch]+s → +`, `[t|i|o]+n → +t`, `gu+e → gu+ë`. Only the scored grammar's: `[x|s]+s → +`, `er+e → +ère`, `[t|i]+n → +t`, `au+s → au+x`, `ch+s → ch+`.
- verb: only the shipped grammar's: `é → è after [b|c|d|f|g|h|i|l|m|n|p|r|s|t] in alternating stems (ˇ), before [c|q].+e$, [c|q].+e[n|s], [c|q].+er., [d|l|n|r|s]+e$, [d|l|n|r|s]+e[n|s], [d|l|n|r|s]+er., g+e$, g+e[n|s], g.+e$, g.+e[n|s], g.+er., m+e$, m+e.., t+e$, t+e[n|s], t+er., t.+e$, t.+e[n|s], t.+er., v.+e$, v.+e..`, `∅ → e after g in alternating stems (ˇ), before +.[^a|e|i|o|u|y|â|æ|è|é|ê|ë|î|ï|ô|û|ü|œ]s`, `c+u → +çu`, `c+û → +çû`. Only the scored grammar's: `E → e after a, b, e, i, o, u, y, â, æ, è, ê, î, ï, ô, û; a after none (the nearest of a, b, e, i, o, u, y, â, æ, è, ê, î, ï, ô, û before it, as written)`, `g+o → g+eo`.
- determiner: only the shipped grammar's: `s+ → + after [e|t] before [e|s]`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 1257 | 49717 |
| adjective | 942 | 37979 |
| verb | 2668 | 105432 |
| participle | 372 | 12875 |
| determiner | 485 | 16528 |
| adverb | 305 | 10130 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract french
cargo xtask build french
```
