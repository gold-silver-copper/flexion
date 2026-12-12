# turkish

Turkish inflection for **any** Turkish word, attested or not: nouns, names,
adjectives, pronouns and numerals in six cases, two numbers and the
possessed forms; verbs in all 928 forms of the dictionary's tables (the
tenses with their copulas, the imperatives, participles and converbs, each
positive and negative, plain and abilitative), each with how sure the
grammar is and why. Vowel harmony is a learned sound law: an ending is
written once (`-lAr`, `-DA`) and the law chooses its vowel from the vowel
before it, as written, so it runs through a chain of suffixes
(`ev-ler-imiz-de`, `gel-me-yecek-ler`). A name keeps the apostrophe before
its endings (`Nepal'e`).

```rust
use turkish::*;

assert_eq!(noun("ev", Case::Locative, Number::Plural), "evlerde");
assert_eq!(noun("kitap", Case::Locative, Number::Plural), "kitaplarda");
let (yes, no, plain) = (Polarity::Positive, Polarity::Negative, Ability::Plain);
assert_eq!(finite("gelmek", yes, plain, Tense::Progressive, Copula::None, Subject::FirstSingular), "geliyorum");
assert_eq!(finite("gelmek", no, plain, Tense::Future, Copula::None, Subject::ThirdPlural), "gelmeyecekler");
assert_eq!(converb("gelmek", yes, plain, Converb::Doubled), "gele gele");
```

Left out: comparison with `daha` and `en`, which are words of their own; and
the predicative forms the noun tables end with (`evim` "I am a house",
`evdir`). Those endings are the copula, which attaches to any predicate (an
adjective, a case form: `evdeyim`; Göksel & Kerslake ch. 12), not forms of
the noun; the verb part writes the copula's forms.

## How it works

This crate is Turkish inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's
Turkish entries. Each part of speech is a module under `src/`, and has what its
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
| noun | 9905 | 23 | 4 | 259 | 596 | 98 | 25 |
| pronoun | 13 | 2 | 0 | 1 | 11 | 17 | 0 |
| numeral | 6 | 1 | 0 | 1 | 3 | 6 | 10 |
| proper_noun | 1398 | 9 | 2 | 80 | 172 | 75 | 6 |
| adjective | 9957 | 23 | 4 | 264 | 596 | 98 | 25 |
| verb | 2274 | 30 | 6 | 169 | 155 | 220 | 0 |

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
| noun | 1054 | 71420 | **96.63%** (95.8–97.4) | 99.36% | 99.36% | 93.07% | 0.011 | 0.444 | 96.63% | 99.19% | 98.55 (1054) / 98.88 (1054) / 99.13 (1054) |  | 96.63% (71420) |  | 95.01% (0.00%) | +1.61 (+0.76…+2.54) | 96.67% | 99.75% | 98.56% / 96.48% |  | 96.34% (955) / 100.00% (81) / 91.84% (18) |  | 0.76% |
| pronoun | 1 | 11 | **reproduced 133 of 133**; a new word 20.30% (13 words, by tenth) | 0.00% | 0.00% | 0.00% | 1.000 | 31.364 | 0.00% |  | 0.00 (1) / 0.00 (1) / 0.00 (1) |  | 0.00% (11) |  | 0.00% (0.00%) | +0.00 (+0.00…+0.00) | 0.00% | 100.00% | 0.00% / 0.00% |  | 0.00% (1) / – / – |  | 61.54% |
| numeral | 3 | 33 | **reproduced 66 of 66**; a new word 60.61% (6 words) | 81.82% | 81.82% | 33.33% | 0.121 | 8.176 | 54.55% |  | 83.33 (3) / 55.56 (3) / 54.17 (3) |  | 54.55% (33) |  | 33.33% (0.00%) | +21.21 (+0.00…+63.64) | 54.55% | 100.00% | 0.00% / 54.55% |  | 54.55% (3) / – / – |  | 50.00% |
| proper_noun | 147 | 3879 | **90.38%** (85.0–95.2) | 97.96% | 97.96% | 87.76% | 0.037 | 1.663 | 90.38% | 97.75% | 96.22 (147) / 97.38 (147) / 97.85 (147) |  | 94.66% (3519) | 48.61% (360) | 93.14% (93.06%) | -2.76 (-6.60…+1.03) | 90.62% | 100.00% | 100.00% / 90.08% |  | 90.38% (147) / – / – | 100.00% (23) | 2.36% |
| adjective | 3 | 249 | **reproduced 3773 of 3773**; a new word 98.83% (55 words, by tenth) | 100.00% | 100.00% | 66.67% | 0.115 | 0.482 | 86.75% | 100.00% | 86.59 (3) / 86.42 (3) / 86.25 (3) |  | 86.75% (249) |  | 86.75% (0.00%) | +0.00 (+0.00…+0.00) | 86.75% | 100.00% | 0.00% / 86.75% |  | 86.75% (3) / – / – |  | 0.75% |
| verb | 235 | 217637 | **99.53%** (98.9–99.9) | 99.97% | 99.97% | 89.36% | 0.002 | 0.066 | 99.53% | 99.97% | 99.82 (235) / 99.82 (235) / 99.83 (235) |  | 99.53% (217611) | 100.00% (26) | 98.50% (100.00%) | +1.03 (+0.04…+2.05) | 99.53% | 100.00% | 99.82% / 99.41% |  | 99.47% (210) / 100.00% (25) / – | 99.73% (40499) | 4.88% |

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
| noun | 2410 | 70% | 0% | 0% | 14% | 4% | 1% | 11% | 0% | 96.88% | 99.88% | 100.00% |
| pronoun | 11 | 0% | 0% | 0% | 0% | 100% | 0% | 0% | 0% | – | 100.00% | 100.00% |
| numeral | 15 | 60% | 0% | 0% | 0% | 40% | 0% | 0% | 0% | 54.55% | 100.00% | 100.00% |
| proper_noun | 373 | 76% | 0% | 0% | 9% | 12% | 2% | 0% | 0% | 91.14% | 100.00% | 100.00% |
| adjective | 33 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 88.51% | 100.00% | 100.00% |
| verb | 1026 | 93% | 0% | 0% | 0% | 7% | 0% | 0% | 0% | 99.57% | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 97.26% (11516), possessive 96.50% (59904)
- proper_noun: proper_noun 94.80% (1539), proper_noun_possessive 87.48% (2340)
- adjective: adjective 90.91% (33), adjective_possessive 86.11% (216)
- verb: finite 99.49% (135168), past 99.68% (16920), conditional 99.78% (16920), optative 99.65% (16920), imperative 99.73% (7520), infinitive 99.72% (705), verbal_noun 99.68% (940), participle 99.61% (2820), relative 99.65% (11280), converb 98.76% (8444)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 4 / 4 | 2 | 98 / 89 |
| pronoun | 0 / 0 | 0 | 17 / 25 |
| numeral | 0 / 0 | 0 | 6 / 0 |
| proper_noun | 2 / 2 | 2 | 75 / 49 |
| adjective | 4 / 4 | 2 | 98 / 146 |
| verb | 6 / 6 | 0 | 220 / 177 |

- noun: only the shipped grammar's: `k → ğ after [a|e|i|u|ü|ı]; t → d after [a|e|i|n|r|u|ü|ı]; ç → c after [a|e|i|n|u|ı]; p → b after [a|e|i|o|r|u]; g → ğ after o; k → g after n in alternating stems (ˇ), before +.$, +.[^a|e|i|o|u|â|î|ö|û|ü|ı]`, `[ol|ul]+i → +ü`. Only the scored grammar's: `k → ğ after [a|e|i|u|ü|ı]; t → d after [a|e|i|n|r|u|ü|ı]; ç → c after [a|e|n|u|ı]; p → b after [a|e|i|u]; g → ğ after o; k → g after n in alternating stems (ˇ), before +.$, +.[^a|e|i|o|u|â|î|ö|û|ü|ı]`, `ol+i → ol+ü`.
- adjective: only the shipped grammar's: `k → ğ after [a|e|i|u|ü|ı]; t → d after [a|e|i|n|r|u|ü|ı]; ç → c after [a|e|i|n|u|ı]; p → b after [a|e|i|o|r|u]; g → ğ after o; k → g after n in alternating stems (ˇ), before +.$, +.[^a|e|i|o|u|â|î|ö|û|ü|ı]`, `[ol|ul]+i → +ü`. Only the scored grammar's: `k → ğ after [a|e|i|u|ü|ı]; t → d after [a|e|i|n|r|u|ü|ı]; ç → c after [a|e|n|u|ı]; p → b after [a|e|i|u]; g → ğ after o; k → g after n in alternating stems (ˇ), before +.$, +.[^a|e|i|o|u|â|î|ö|û|ü|ı]`, `ol+i → ol+ü`.
- verb: only the shipped grammar's: `A → e after  , e, i, ö, ü, none; a after a, o, u, ı; I → i after  , e, i, none; ı after a, ı; u after o, u; ü after ö, ü (the nearest of  , a, e, i, o, u, ö, ü, ı before it, as written)`, `[t|ş|k|p|ç|s]+d → +t`, `[y|l|ğ|z|r|n|v|ı]+tı → +dı`, `[y|r|ğ|n|m|l|v|z|u]+tu → +du`, `[s|ç|ğ]+ır → +ar`, `[z|ç|v]+ir → +er`. Only the scored grammar's: `A → e after  , e, i, ö, ü, none; a after a, o, u, ı; E → i after  , none; a after a, o, u, ı; e after e, i, ö, ü; I → i after  , e, i, none; ı after a, ı; u after o, u; ü after ö, ü (the nearest of  , a, e, i, o, u, ö, ü, ı before it, as written)`, `V → g after g; ç after k; k after o; y after p; v after r; t after t; b after none (the nearest of g, k, o, p, r, t before it, as written)`, `[ş|t|k|p|s|ç]+d → +t`, `[l|y|ğ|z|r|n|m|v|u|d]+t → +d`, `[s|ap|ç]+ır → +ar`, `[z|ç]+ir → +er`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 2247 | 96106 |
| pronoun | 408 | 13490 |
| numeral | 398 | 12996 |
| proper_noun | 1210 | 62398 |
| adjective | 2239 | 99636 |
| verb | 7305 | 415618 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract turkish
cargo xtask build turkish
```
