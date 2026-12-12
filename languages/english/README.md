# english

English inflection for **any** English word, attested or not: noun plurals,
verb forms, comparatives and superlatives, each with how sure the grammar is
and why.

```rust
use english::*;

assert_eq!(noun("cat", Number::Plural), "cats");
assert_eq!(noun("child", Number::Plural), "children");
assert_eq!(verb("go", VerbForm::Past), "went");
assert_eq!(adjective("good", Degree::Comparative), "better");
```

A word nobody wrote down inflects by the rules learned from the words that
were. Every answer can come with its alternatives, how likely each is, and why:

```rust
use english::*;

let plurals = Noun::new("glorp").candidates(Number::Plural);
assert_eq!(plurals[0].form, "glorps");
println!("{}", plurals[0]);
```

Agreement, pronouns and possessives are hand-written helpers on top:

```rust
use english::*;

assert_eq!(conjugate("be", Tense::Present, Person::First, Number::Singular), "am");
assert_eq!(conjugate("walk", Tense::Present, Person::Third, Number::Singular), "walks");
assert_eq!(pronoun(Person::Third, Number::Singular, Gender::Feminine, Case::Accusative), "her");
assert_eq!(count_with_number("mouse", 3), "3 mice");
assert_eq!(add_possessive("dogs"), "dogs'");
```

The personal pronouns are a fixed table written by hand (`pronoun`): the
dictionary's head lines give only some of their forms (`he` lists `himself`
and not `him`), so a grammar learned from them would guess the rest.

## How it works

This crate is English inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's
English entries. Each part of speech is a module under `src/`, and has what its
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
| noun | 217351 | 85 | 0 | 2121 | 5509 | 232 | 0 |
| proper_noun | 40688 | 5 | 0 | 91 | 267 | 20 | 0 |
| verb | 36430 | 81 | 11 | 1063 | 1156 | 141 | 5 |
| adjective | 58532 | 9 | 4 | 458 | 1917 | 39 | 3 |
| adverb | 12018 | 4 | 2 | 78 | 162 | 16 | 2 |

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
| noun | 22446 | 22446 | **97.17%** (97.0–97.4) | 99.59% | 99.71% | 97.17% | 0.004 | 0.262 | 97.17% |  | – (0) / – (0) / – (0) |  | 97.17% (22446) |  | 96.75% (0.00%) | +0.42 (+0.28…+0.58) | 97.91% | 99.84% | 98.74% / 95.94% |  | 97.38% (18559) / 90.91% (55) / 96.27% (3832) |  | 0.11% |
| proper_noun | 4141 | 4141 | **99.42%** (99.2–99.6) | 99.98% | 99.98% | 99.42% | 0.001 | 0.050 | 99.42% |  | – (0) / – (0) / – (0) |  | 99.42% (4141) |  | 99.44% (0.00%) | -0.02 (-0.22…+0.17) | 99.73% | 100.00% | 99.58% / 99.40% |  | 99.44% (4123) / – / 94.44% (18) |  | 0.05% |
| verb | 3859 | 15421 | **97.77%** (97.4–98.1) | 99.67% | 99.71% | 95.91% | 0.006 | 0.191 | 97.77% | 99.56% | 98.65 (3857) / 99.33 (3854) / 99.84 (3851) |  | 97.77% (15421) |  | 97.87% (0.00%) | -0.10 (-0.39…+0.18) | 98.22% | 99.88% | 98.67% / 97.38% |  | 97.89% (3368) / 100.00% (2) / 96.92% (489) |  | 0.38% |
| adjective | 5937 | 11872 | **96.53%** (96.0–97.0) | 99.90% | 99.93% | 96.51% | 0.004 | 0.167 | 96.53% |  | 99.93 (5935) / – (0) / – (0) |  | 96.53% (11872) |  | 89.42% (0.00%) | +7.11 (+6.43…+7.78) | 97.09% | 99.93% | 99.36% / 95.38% |  | 96.83% (5318) / 83.33% (6) / 94.04% (613) | 98.01% (11340) | 0.06% |
| adverb | 1131 | 2262 | **99.03%** (98.3–99.6) | 99.91% | 99.91% | 99.03% | 0.008 | 0.105 | 99.03% |  | 99.91 (1131) / – (0) / – (0) |  | 99.03% (2262) |  | 93.63% (0.00%) | +5.39 (+4.42…+6.45) | 99.56% | 100.00% | 100.00% / 98.73% |  | 98.97% (1073) / – / 100.00% (58) | 99.73% (2246) | 0.12% |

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
| noun | 635 | 63% | 0% | 0% | 5% | 3% | 26% | 3% | 0% | 97.17% | 99.20% | 100.00% |
| proper_noun | 24 | 42% | 0% | 0% | 4% | 0% | 54% | 0% | 0% | 99.42% | 99.93% | 100.00% |
| verb | 344 | 66% | 0% | 0% | 6% | 3% | 20% | 5% | 0% | 97.77% | 99.36% | 100.00% |
| adjective | 412 | 81% | 0% | 0% | 1% | 0% | 16% | 1% | 0% | 96.53% | 99.50% | 100.00% |
| adverb | 22 | 36% | 0% | 0% | 9% | 0% | 55% | 0% | 0% | 99.03% | 100.00% | 100.00% |

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 0 / 0 | 0 | 232 / 202 |
| proper_noun | 0 / 0 | 0 | 20 / 16 |
| verb | 11 / 11 | 1 | 141 / 105 |
| adjective | 4 / 4 | 4 | 39 / 33 |
| adverb | 2 / 2 | 1 | 16 / 12 |

- verb: only the shipped grammar's: `N → that letter; n after none (the letter just before it, if one of d, g, m, n, t)`, `S → that letter; s after none (the letter just before it, if one of s, x, z)`, `p+n → p+p`, `b+n → b+b`, `[c|k]+n → +k`, `l+n → l+l`, `[v|s|k|i]+ne → +e`, `nd+d → n+t`, `f+n → f+f`, `ld+d → l+t`. Only the scored grammar's: `T → that letter; t after none (the letter just before it, if one of g, m, n, t)`, `S → that letter; s after none (the letter just before it, if one of s, z)`, `b+t → b+b`, `d+t → d+d`, `l+p → l+l`, `[c|k]+d → +ked`, `[c|k]+t → +k`, `ll+t → +old`, `f+t → f+f`, `ll+d → l+t`.
- adverb: only the shipped grammar's: `y+e → +ie`. Only the scored grammar's: `ly+e → l+ie`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 4255 | 215274 |
| proper_noun | 499 | 20013 |
| verb | 2913 | 124535 |
| adjective | 26172 | 3375033 |
| adverb | 511 | 19141 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract english
cargo xtask build english
```
