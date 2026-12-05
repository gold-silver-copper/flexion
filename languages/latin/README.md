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
| noun | 15949 | 97 | 20 | 498 | 1301 | 222 | 16 |
| proper_noun | 8812 | 83 | 11 | 406 | 1009 | 156 | 11 |
| adjective | 27478 | 66 | 11 | 299 | 518 | 248 | 34 |
| verb | 6186 | 199 | 39 | 867 | 1075 | 482 | 70 |
| pronoun | 80 | 12 | 0 | 18 | 63 | 843 | 39 |
| numeral | 118 | 9 | 0 | 12 | 5 | 6 | 0 |
| adverb | 617 | 13 | 1 | 35 | 49 | 23 | 0 |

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
| noun | 1570 | 17918 | **71.73%** (69.5–73.9) | 91.55% | 93.62% | 70.00% | 0.037 | 3.967 | 92.95% | 98.71% | 97.81 / 99.32 / 99.41 | 72.59% | 71.75% (17913) | 0.00% (5) | 59.29% (0.00%) | +12.45 (+9.79…+15.08) | 71.84% | 99.39% | 79.67% / 69.30% | 70.34% (988) | 71.80% (1384) / 83.25% (19) / 69.90% (167) |  | 1.15% |
| proper_noun | 839 | 5155 | **60.70%** (57.3–64.0) | 87.45% | 90.13% | 60.19% | 0.060 | 5.772 | 92.94% | 98.30% | 96.81 / 98.55 / 98.72 | 60.70% | 60.91% (5129) | 19.23% (26) | 60.74% (26.92%) | -0.04 (-3.88…+3.97) | 61.18% | 99.32% | 58.77% / 60.86% | 48.50% (367) | 60.51% (806) / – / 65.22% (33) |  | 1.65% |
| adjective | 2846 | 101773 | **87.80%** (86.6–89.0) | 97.42% | 97.55% | 86.72% | 0.019 | 1.816 | 99.23% | 99.46% | 99.50 / 99.59 / 99.59 |  | 87.80% (101772) | 0.00% (1) | 71.85% (0.00%) | +15.95 (+14.06…+17.71) | 87.91% | 99.60% | 90.53% / 86.09% | 87.14% (2154) | 77.42% (985) / 93.96% (1682) / 86.84% (179) |  | 0.48% |
| verb | 621 | 77329 | **76.77%** (73.6–79.8) | 94.59% | 97.28% | 68.92% | 0.025 | 2.632 | 85.37% | 98.55% | 95.62 / 95.74 / 96.05 |  | 76.85% (77071) | 52.33% (258) | 64.23% (25.97%) | +12.55 (+8.43…+16.64) | 76.90% | 98.44% | 83.78% / 73.74% | 88.05% (594) | 77.43% (543) / – / 72.34% (78) | 72.87% (16190) | 4.70% |
| pronoun | 9 | 268 | **reproduced 2211 of 2211**; a new word 28.00% (80 words) | 27.99% | 43.66% | 0.00% | 0.230 | 31.506 | 19.08% |  | 33.20 / 35.25 / 35.74 |  | 6.34% (268) |  | 25.00% (0.00%) | -18.66 (-47.89…+3.14) | 10.07% | 100.00% | 0.00% / 6.34% | 14.29% (7) | 8.42% (7) / – / 0.00% (2) |  | 73.75% |
| numeral | 11 | 396 | **reproduced 3996 of 3996**; a new word 52.13% (118 words) | 100.00% | 100.00% | 72.73% | 0.303 | 1.225 | 100.00% |  | 100.00 / 100.00 / 100.00 |  | 72.73% (396) |  | 72.73% (0.00%) | +0.00 (-36.36…+36.36) | 72.73% | 100.00% | 66.67% / 75.00% | 72.73% (11) | 62.50% (8) / – / 100.00% (3) |  | 0.85% |
| adverb | 64 | 177 | **88.70%** (80.3–96.0) | 98.87% | 98.87% | 87.50% | 0.078 | 1.175 | 98.36% | 96.72% | 98.28 / 0.00 / 0.00 |  | 88.70% (177) |  | 44.07% (0.00%) | +44.63 (+31.28…+57.65) | 89.27% | 100.00% | 100.00% / 88.30% | 89.09% (55) | 87.73% (58) / 100.00% (4) / 100.00% (2) |  | 5.51% |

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
| noun | 5065 | 16% | 76% | 0% | 2% | 4% | 0% | 2% | 0% | 71.73% | 100.00% | 100.00% |
| proper_noun | 2026 | 7% | 83% | 0% | 2% | 5% | 1% | 2% | 0% | 58.49% | 100.00% | 100.00% |
| adjective | 12418 | 2% | 92% | 0% | 0% | 2% | 1% | 3% | 0% | 81.94% | 99.95% | 100.00% |
| verb | 17962 | 47% | 38% | 0% | 5% | 4% | 1% | 6% | 0% | 76.99% | 100.00% | 100.00% |
| pronoun | 251 | 24% | 15% | 0% | 8% | 49% | 4% | 0% | 0% | 6.34% | 100.00% | 100.00% |
| numeral | 108 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 72.73% | 100.00% | 100.00% |
| adverb | 20 | 0% | 90% | 0% | 0% | 5% | 5% | 0% | 0% | 88.70% | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 71.73% (17915); under 30 forms (not in the mean): noun_locative 66.67% (3)
- proper_noun: proper_noun 60.94% (4898), proper_noun_locative 56.03% (257)
- adjective: adjective 87.81% (101656), comparative 75.00% (64), superlative 83.02% (53)
- verb: indicative 76.65% (37569), subjunctive 76.40% (25062), present_imperative 79.24% (2168), future_imperative 79.57% (3842), infinitive 75.36% (3072), participle 75.90% (2116), gerund 79.97% (2476), supine 72.85% (1024)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
held-out tenth. Their sound laws (each with its tier) and irregular forms, side by side;
a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 20 / 18 | 16 | 222 / 221 |
| proper_noun | 11 / 9 | 8 | 156 / 142 |
| adjective | 11 / 10 | 9 | 248 / 213 |
| verb | 39 / 39 | 26 | 482 / 326 |
| pronoun | 0 / 0 | 0 | 843 / 665 |
| numeral | 0 / 0 | 0 | 6 / 6 |
| adverb | 1 / 0 | 0 | 23 / 27 |

- noun: only the shipped grammar's: `s → ∅ after [e|p|ā|ē|ō|ū]; ō → i after [d|g]; us → e after [d|l|m|n] in alternating stems (ˇ), before +[e|i|n|r|t|u|ē]`, `[r|n|l|x]+n → +`, `in+c → in+g`, `xi+e → x+e`. Only the scored grammar's: `s → ∅ after [e|p|ā|ē|ō|ū]; ō → i after [d|g]; us → e after [d|m|n] in alternating stems (ˇ), before +[e|i|n|r|t|u|ē]`, `[r|n|l]+n → +`.
- proper_noun: only the shipped grammar's: `te+t → t+`, `ū+t → +unt`, `ēn+t → +ent`. Only the scored grammar's: `[ā|ē]+d → +t`.
- adjective: only the shipped grammar's: `ē → e after [c|d|i|l|m|p|r|t|u] in alternating stems (ˇ), before +.., .+..`, `p+t → p+`. Only the scored grammar's: `x → c after [ā|ī|ō]; ēs → ed after p; ex → ic after l; s → d after r in alternating stems (ˇ), before +.`.
- verb: only the shipped grammar's: `u → ū after [b|i|l|n|p|r|s|t]; er → ∅ after s in alternating stems (ˇ), before +.[e|i|u|ē|ī|ū], +.tu[m|s], +.t[ī|ū], .+[c|s|x]`, `n → ∅ after i; un → ū after [f|t]; um → ū after r; ō → i after n; ī → ē after s in alternating stems (ˇ), before +[c|t], +d.r[a|u|ā|ī|ō], +d.ri[m|n|t], +d.s., +e.[a|ā|ī], +e.i.., +i..[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.r[a|u|ā|ī|ō], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.ri[m|n|t], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.s., [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.[u|ī|ū]`, `c+s → +x`, `ru+s → ru+`, `fī+ct → fī+x after a vowel earlier in the stem`, `g+c → +c`, `b+id → b+`, `oc+it → oc+t after a vowel earlier in the stem`, `qu+c → +c`, `qu+x → +x`, `v+es → v+ī`, `ol+t → +ult`, `[ā|e]+t → +st after p before [u|ī|ū]`. Only the scored grammar's: `u → ū after [b|i|l|n|p|s|t]; u → ūc after r in alternating stems (ˇ), before +.[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], .+[c|s|x]`, `n → ∅ after i; un → ū after [f|t]; um → ū after r; ī → ē after s; ō → i after n in alternating stems (ˇ), before +[c|t], +d.r[a|u|ā|ī|ō], +d.ri[m|n|t], +d.s., +e.[a|ā|ī], +e.i.., +i..[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.r[a|u|ā|ī|ō], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.ri[m|n|t], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.s., [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.[u|ī|ū]`, `in+t → i+t`, `on+s → +ōns`, `i+su → +īsu`, `i+sī → +īsī`, `i+sū → +īsū`, `in+s → +ēv`, `l+id → l+u`, `oc+i → oc+ after a vowel earlier in the stem`, `s+s → s+īv`, `lī+xu → lī+ctu`, `lī+xū → lī+ctū`.
- adverb: only the shipped grammar's: `L → that letter; l after none (the letter just before it, if one of l, r)`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 5862 | 210388 |
| proper_noun | 5103 | 180244 |
| adjective | 4947 | 180567 |
| verb | 10241 | 422632 |
| pronoun | 1265 | 60982 |
| numeral | 752 | 26565 |
| adverb | 657 | 23287 |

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
