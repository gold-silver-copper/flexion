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
- `heads.rs`: the words a word ending in one inflects as, its front kept (compounds);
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
| noun | 43225 | 15 | 0 | 266 | 625 | 282 | 0 |
| adjective | 18208 | 17 | 5 | 231 | 477 | 60 | 0 |
| verb | 7315 | 56 | 15 | 292 | 147 | 203 | 35 |
| participle | 6518 | 5 | 0 | 17 | 25 | 2 | 0 |
| determiner | 49 | 9 | 1 | 14 | 12 | 14 | 5 |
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
| noun | 4332 | 4332 | **97.67%** (97.2–98.1) | 99.63% | 99.77% | 97.67% | 0.006 | 0.225 | 97.67% |  | – (0) / – (0) / – (0) | 97.67% | 97.67% (4332) |  | 97.05% (0.00%) | +0.62 (+0.30…+0.97) | 98.04% | 99.88% | 96.77% / 97.96% |  | 98.06% (3912) / 99.19% (246) / 86.78% (174) |  | 0.65% |
| adjective | 1844 | 5532 | **97.52%** (96.9–98.1) | 99.53% | 99.58% | 96.58% | 0.010 | 0.278 | 97.52% | 99.95% | 98.73 (1843) / 99.67 (1843) / 100.00 (2) |  | 97.56% (5530) | 0.00% (2) | 97.79% (50.00%) | -0.27 (-0.69…+0.14) | 97.60% | 100.00% | 98.95% / 97.15% |  | 97.93% (1786) / – / 85.06% (58) |  | 0.27% |
| verb | 743 | 34807 | **98.81%** (98.2–99.4) | 99.65% | 99.65% | 97.44% | 0.006 | 0.222 | 98.81% | 99.37% | 99.31 (742) / 99.36 (742) / 99.48 (742) |  | 98.81% (34807) |  | 99.22% (0.00%) | -0.41 (-0.86…-0.05) | 98.85% | 100.00% | 99.56% / 98.62% |  | 98.92% (724) / – / 94.72% (19) |  | 0.96% |
| participle | 630 | 1890 | **99.84%** (99.5–100.0) | 100.00% | 100.00% | 99.84% | 0.006 | 0.012 | 99.84% |  | 100.00 (630) / 100.00 (630) / – (0) |  | 99.84% (1890) |  | 99.37% (0.00%) | +0.48 (+0.00…+1.11) | 99.84% | 100.00% | 100.00% / 99.80% |  | 100.00% (1) / 99.84% (629) / – |  | 0.03% |
| determiner | 6 | 13 | **reproduced 104 of 106**; a new word 47.17% (50 words, by tenth) | 46.15% | 46.15% | 50.00% | 0.538 | 15.385 | 46.15% |  | 57.14 (4) / 66.67 (3) / – (0) |  | 46.15% (13) |  | 69.23% (0.00%) | -23.08 (-64.29…+0.00) | 46.15% | 100.00% | 0.00% / 46.15% |  | 46.15% (6) / – / – |  | 22.45% |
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
| noun | 101 | 75% | 0% | 0% | 5% | 1% | 16% | 3% | 0% | 97.67% | 99.67% | 100.00% |
| adjective | 137 | 80% | 0% | 0% | 3% | 14% | 3% | 0% | 0% | 97.56% | 99.92% | 100.00% |
| verb | 414 | 68% | 0% | 0% | 9% | 21% | 3% | 0% | 0% | 98.84% | 99.96% | 100.00% |
| participle | 3 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 99.84% | 99.97% | 100.00% |
| determiner | 7 | 0% | 0% | 0% | 29% | 71% | 0% | 0% | 0% | – | 98.11% | 100.00% |
| adverb | – | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 97.56% (5530); under 30 forms (not in the mean): before_vowel 0.00% (2)
- verb: verb 98.81% (31108), imperative 98.74% (2214), participle 98.99% (1485)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 0 / 0 | 0 | 282 / 233 |
| adjective | 5 / 6 | 2 | 60 / 53 |
| verb | 15 / 17 | 12 | 203 / 234 |
| participle | 0 / 0 | 0 | 2 / 2 |
| determiner | 1 / 1 | 1 | 14 / 12 |
| adverb | 0 / 0 | 0 | 0 / 0 |

- adjective: only the shipped grammar's: `[s|x|ch]+s → +`, `[t|i|u|o]+n → +t`, `gu+e → gu+ë`. Only the scored grammar's: `[x|s]+s → +`, `[t|u|i]+n → +t`, `au+s → au+x`, `ch+s → ch+`.
- verb: only the shipped grammar's: `é → è after [b|c|d|f|g|h|i|l|m|n|p|r|s|t] in alternating stems (ˇ), before [c|q].+e$, [c|q].+e[n|s], [c|q].+er., [d|l|n|r|s]+e$, [d|l|n|r|s]+e[n|s], [d|l|n|r|s]+er., g+e$, g+e[n|s], g.+e$, g.+e[n|s], g.+er., m+e$, m+e.., t+e$, t+e[n|s], t+er., t.+e$, t.+e[n|s], t.+er., v.+e$, v.+e..`, `∅ → e after g in alternating stems (ˇ), before +.[^a|e|i|o|u|y|â|æ|è|é|ê|ë|î|ï|ô|û|ü|œ]s`, `e → è after [c|g|h|l|m|p|r|s|t|u|v] in alternating stems (ˇ), before +.e$, +.e.., .+e$, .+e[n|s], .+er.`. Only the scored grammar's: `E → e after a, b, e, i, o, u, y, â, æ, è, ê, î, ï, ô, û; a after none (the nearest of a, b, e, i, o, u, y, â, æ, è, ê, î, ï, ô, û before it, as written)`, `g+o → g+eo`, `e → è after [h|l|m|p|r|s|t] in alternating stems (ˇ), before +.e$, +.e.., .+e$, .+e[n|s], .+er.`, `c+u → +çu`, `c+û → +çû`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 1282 | 50860 |
| adjective | 962 | 38871 |
| verb | 2747 | 110072 |
| participle | 372 | 12877 |
| determiner | 486 | 16570 |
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
