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
| adjective | 17279 | 16 | 5 | 230 | 447 | 58 | 0 |
| verb | 6958 | 55 | 16 | 282 | 133 | 195 | 8 |
| participle | 6190 | 5 | 0 | 17 | 25 | 2 | 0 |
| determiner | 47 | 9 | 1 | 14 | 11 | 13 | 5 |
| adverb | 2 | 2 | 0 | 1 | 0 | 0 | 0 |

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
| noun | 4141 | 4141 | **97.63%** (97.2–98.1) | 99.71% | 99.81% | 97.63% | 0.007 | 0.192 | 97.63% |  | – (0) / – (0) / – (0) | 97.63% | 97.63% (4141) |  | 97.05% (0.00%) | +0.58 (+0.22…+0.94) | 97.97% | 99.88% | 97.13% / 97.79% |  | 98.08% (3745) / 99.05% (211) / 87.03% (185) |  | 0.66% |
| adjective | 1766 | 5296 | **97.51%** (96.8–98.1) | 99.64% | 99.70% | 96.60% | 0.009 | 0.252 | 97.51% | 99.89% | 98.81 (1765) / 99.89 (1765) / – (0) |  | 97.51% (5296) |  | 97.75% (0.00%) | -0.25 (-0.62…+0.11) | 97.58% | 100.00% | 99.21% / 97.10% |  | 97.79% (1721) / – / 86.67% (45) |  | 0.28% |
| verb | 703 | 32915 | **97.89%** (97.1–98.6) | 98.82% | 98.82% | 94.88% | 0.009 | 0.541 | 97.89% | 98.80% | 98.54 (702) / 98.81 (702) / 98.90 (702) |  | 97.89% (32915) |  | 99.17% (0.00%) | -1.28 (-1.95…-0.69) | 97.97% | 99.93% | 97.85% / 97.90% |  | 98.04% (683) / – / 92.55% (20) |  | 0.91% |
| participle | 621 | 1863 | **99.36%** (98.7–99.8) | 100.00% | 100.00% | 99.36% | 0.003 | 0.040 | 99.36% |  | 100.00 (621) / 100.00 (621) / – (0) |  | 99.36% (1863) |  | 99.19% (0.00%) | +0.16 (-0.32…+0.64) | 99.36% | 100.00% | 100.00% / 99.22% |  | 100.00% (1) / 99.35% (620) / – |  | 0.03% |
| determiner | 5 | 11 | **reproduced 100 of 102**; a new word 48.04% (48 words, by tenth) | 72.73% | 72.73% | 60.00% | 0.453 | 14.547 | 54.55% |  | 33.33 (3) / 66.67 (3) / – (0) |  | 54.55% (11) |  | 81.82% (0.00%) | -27.27 (-69.23…+0.00) | 54.55% | 100.00% | 0.00% / 54.55% |  | 54.55% (5) / – / – |  | 21.28% |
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
| noun | 98 | 77% | 0% | 0% | 6% | 0% | 14% | 3% | 0% | 97.63% | 99.67% | 100.00% |
| adjective | 132 | 85% | 0% | 0% | 3% | 9% | 3% | 0% | 0% | 97.51% | 99.92% | 100.00% |
| verb | 696 | 37% | 0% | 0% | 26% | 29% | 4% | 3% | 0% | 97.92% | 99.96% | 100.00% |
| participle | 12 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 99.36% | 99.97% | 100.00% |
| determiner | 5 | 40% | 0% | 0% | 40% | 20% | 0% | 0% | 0% | – | 98.04% | 100.00% |
| adverb | – | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- verb: verb 97.88% (29431), imperative 97.79% (2079), participle 98.08% (1405)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 0 / 0 | 0 | 271 / 224 |
| adjective | 5 / 5 | 2 | 58 / 51 |
| verb | 16 / 13 | 12 | 195 / 130 |
| participle | 0 / 0 | 0 | 2 / 2 |
| determiner | 1 / 0 | 0 | 13 / 13 |
| adverb | 0 / 0 | 0 | 0 / 0 |

- adjective: only the shipped grammar's: `[s|x|ch]+s → +`, `[t|i|o]+n → +t`, `gu+e → gu+ë`. Only the scored grammar's: `[x|s|ch]+s → +`, `er+e → +ère`, `[t|i]+n → +t`.
- verb: only the shipped grammar's: `é → è after [b|c|d|f|g|h|i|l|m|n|p|r|s|t] in alternating stems (ˇ), before [c|q].+e$, [c|q].+e[n|s], [c|q].+er., [d|l|n|r|s]+e$, [d|l|n|r|s]+e[n|s], [d|l|n|r|s]+er., g+e$, g+e[n|s], g.+e$, g.+e[n|s], g.+er., m+e$, m+e.., t+e$, t+e[n|s], t+er., t.+e$, t.+e[n|s], t.+er., v.+e$, v.+e..`, `c+u → +çu`, `c+û → +çû`, `rt+u → rt+i`. Only the scored grammar's: `é → è after [b|c|d|f|g|h|i|l|m|n|p|r|s|t] in alternating stems (ˇ), before c.+e$, c.+e[n|s], c.+er., [d|l|n|r|s]+e$, [d|l|n|r|s]+e[n|s], [d|l|n|r|s]+er., g+e$, g+e[n|s], g.+e$, g.+e[n|s], g.+er., m+e$, m+e.., [q|v].+e$, [q|v].+e.., t+e$, t+e[n|s], t+er., t.+e$, t.+e[n|s], t.+er.`.
- determiner: only the shipped grammar's: `s+ → + after [e|t] before [e|s]`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 1257 | 49746 |
| adjective | 1918 | 166974 |
| verb | 2859 | 131211 |
| participle | 372 | 12904 |
| determiner | 485 | 16557 |
| adverb | 305 | 10159 |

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
