# finnish

Finnish inflection for **any** Finnish word, attested or not: nouns, names,
adjectives, pronouns and numerals in fourteen cases, two numbers and the
possessive forms; verbs in every mood, person, tense and polarity, the
negatives and perfects the phrases they are (`en tule`, `olen tullut`), and
their infinitives and participles; postpositions with their possessive
suffixes; adverbs in their degrees. Each answer says how sure the grammar is
and why. Vowel harmony is a learned sound law: an ending is written once
(`-ssA`) and the law chooses `a` or `ä` from the word's vowels. A verb of two
words inflects its first (`pyydän anteeksi`, `kiinni otettu`).

```rust
use finnish::*;

assert_eq!(noun("talo", Case::Inessive, Number::Singular), "talossa");
assert_eq!(noun("kylä", Case::Inessive, Number::Singular), "kylässä");
let me = Person::FirstSingular;
assert_eq!(indicative("tulla", Tense::Present, Polarity::Affirmative, me), "tulen");
assert_eq!(indicative("tulla", Tense::Perfect, Polarity::Negative, Person::ThirdSingular), "ei ole tullut");
assert_eq!(indicative("pyytää anteeksi", Tense::Present, Polarity::Affirmative, me), "pyydän anteeksi");
assert_eq!(postposition("alla", Suffix::FirstSingular), "allani");
```

## How it works

This crate is Finnish inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's
Finnish entries. Each part of speech is a module under `src/`, and has what its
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
| noun | 120302 | 100 | 27 | 4231 | 4160 | 14078 | 13 |
| pronoun | 74 | 9 | 2 | 15 | 61 | 362 | 42 |
| numeral | 73 | 21 | 1 | 9 | 46 | 207 | 59 |
| proper_noun | 8632 | 81 | 31 | 710 | 941 | 1236 | 95 |
| adjective | 16485 | 74 | 10 | 639 | 369 | 508 | 36 |
| verb | 11664 | 100 | 32 | 440 | 380 | 3606 | 189 |
| adverb | 2042 | 15 | 0 | 66 | 81 | 65 | 4 |
| postposition | 49 | 6 | 1 | 9 | 7 | 4 | 0 |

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
| noun | 12143 | 1791492 | **97.93%** (97.7–98.1) | 99.26% | 99.28% | 95.67% | 0.009 | 0.655 | 97.93% | 99.35% | 98.90 (12143) / 99.13 (12143) / 99.27 (12143) |  | 97.95% (1791275) | 0.00% (217) | 98.21% (98.16%) | -0.27 (-0.48…-0.07) | 98.10% | 99.97% | 98.95% / 96.56% |  | 98.02% (11940) / 88.00% (8) / 92.84% (195) |  | 1.05% |
| pronoun | 5 | 115 | **reproduced 1524 of 1534**; a new word 15.51% (76 words, by tenth) | 33.91% | 33.91% | 20.00% | 0.334 | 33.270 | 22.61% |  | 33.64 (5) / 33.33 (5) / 41.00 (5) |  | 22.61% (115) |  | 29.57% (0.00%) | -6.96 (-14.66…-0.81) | 22.61% | 100.00% | 0.00% / 22.61% |  | 1.11% (4) / – / 100.00% (1) |  | 74.32% |
| numeral | 10 | 249 | **reproduced 1823 of 1823**; a new word 27.37% (73 words, by tenth) | 39.76% | 39.76% | 10.00% | 0.392 | 51.549 | 18.88% |  | 53.14 (10) / 53.28 (10) / 52.97 (10) |  | 18.88% (249) |  | 37.35% (0.00%) | -18.47 (-49.60…+15.32) | 18.88% | 100.00% | 0.00% / 20.98% |  | 20.98% (9) / – / 0.00% (1) |  | 45.21% |
| proper_noun | 902 | 117031 | **92.38%** (90.9–93.8) | 97.02% | 97.07% | 86.03% | 0.017 | 2.256 | 92.38% | 98.22% | 96.98 (902) / 97.71 (902) / 98.05 (902) |  | 92.46% (116888) | 28.67% (143) | 91.43% (100.00%) | +0.96 (-0.59…+2.45) | 92.84% | 100.00% | 91.03% / 92.67% |  | 92.46% (894) / – / 80.52% (8) |  | 2.61% |
| adjective | 1605 | 41397 | **97.99%** (97.4–98.5) | 99.53% | 99.54% | 96.01% | 0.006 | 0.350 | 97.99% |  | 98.96 (1605) / 99.25 (1605) / 99.36 (1605) |  | 97.99% (41393) | 25.00% (4) | 97.10% (50.00%) | +0.89 (+0.21…+1.55) | 98.11% | 100.00% | 99.12% / 97.41% |  | 97.97% (1470) / 98.05% (88) / 98.58% (47) |  | 0.72% |
| verb | 1170 | 189053 | **98.62%** (98.2–99.0) | 99.59% | 99.59% | 94.70% | 0.007 | 0.334 | 98.62% | 99.79% | 98.96 (1170) / 99.16 (1170) / 99.32 (1170) |  | 98.66% (188266) | 90.98% (787) | 94.47% (4.19%) | +4.15 (+3.32…+4.96) | 98.63% | 99.90% | 99.69% / 98.39% |  | 98.64% (1050) / 100.00% (62) / 96.79% (58) | 99.22% (113157) | 1.36% |
| adverb | 198 | 396 | **97.22%** (94.9–99.2) | 97.98% | 97.98% | 96.46% | 0.028 | 1.050 | 97.22% | 97.98% | 96.97 (198) / – (0) / – (0) |  | 97.22% (396) |  | 96.21% (0.00%) | +1.01 (+0.25…+2.02) | 97.22% | 100.00% | 100.00% / 97.11% |  | 97.22% (198) / – / – |  | 2.84% |
| postposition | 5 | 23 | **reproduced 239 of 239**; a new word 81.59% (49 words, by tenth) | 65.22% | 65.22% | 60.00% | 0.348 | 16.087 | 65.22% |  | 88.89 (5) / 100.00 (5) / 100.00 (4) |  | 65.22% (23) |  | 100.00% (0.00%) | -34.78 (-78.26…+0.00) | 65.22% | 100.00% | 0.00% / 65.22% |  | 65.22% (5) / – / – |  | 4.08% |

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
| noun | 36996 | 60% | 0% | 0% | 4% | 27% | 8% | 1% | 0% | 97.92% | 99.42% | 100.00% |
| pronoun | 89 | 15% | 0% | 0% | 0% | 85% | 0% | 0% | 0% | 22.61% | 99.35% | 100.00% |
| numeral | 202 | 26% | 0% | 0% | 26% | 48% | 0% | 0% | 0% | 18.88% | 100.00% | 100.00% |
| proper_noun | 8912 | 56% | 0% | 0% | 2% | 36% | 6% | 0% | 0% | 92.33% | 99.79% | 100.00% |
| adjective | 833 | 72% | 0% | 0% | 5% | 18% | 6% | 0% | 0% | 97.61% | 100.00% | 100.00% |
| verb | 2603 | 66% | 0% | 0% | 0% | 28% | 1% | 5% | 0% | 98.40% | 99.95% | 100.00% |
| adverb | 11 | 27% | 0% | 0% | 0% | 73% | 0% | 0% | 0% | 97.22% | 100.00% | 100.00% |
| postposition | 8 | 0% | 0% | 0% | 12% | 88% | 0% | 0% | 0% | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 97.90% (288622), possessive 97.94% (1502870)
- proper_noun: proper_noun 92.25% (18798), proper_noun_possessive 92.41% (98233)
- adjective: adjective 98.01% (40087), comparative 97.25% (655), superlative 97.56% (655)
- verb: indicative 98.51% (65376), conditional 98.23% (32692), imperative 99.17% (14000), perfect_imperative 99.69% (6996), potential 99.73% (32656), long_infinitive 99.26% (5838), second_infinitive 98.93% (2335), second_infinitive_possessive 99.18% (5838), second_infinitive_instructive 99.31% (1167), third_infinitive 96.25% (6994), third_infinitive_passive 99.31% (1163), fourth_infinitive 96.23% (1166), fifth_infinitive 96.28% (5827), participle 97.56% (7005)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 27 / 26 | 11 | 14078 / 9798 |
| pronoun | 2 / 0 | 0 | 362 / 269 |
| numeral | 1 / 0 | 0 | 207 / 170 |
| proper_noun | 31 / 27 | 12 | 1236 / 1169 |
| adjective | 10 / 12 | 7 | 508 / 436 |
| verb | 32 / 30 | 23 | 3606 / 3424 |
| adverb | 0 / 0 | 0 | 65 / 56 |
| postposition | 1 / 1 | 1 | 4 / 16 |

- noun: only the shipped grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`, `I → a after e, o, v; i after k, none; ä after ä (the nearest of e, k, o, v, ä before it, as written)`, `E → i after h, i, o, u, y, ö; e after ä, none (the nearest of h, i, o, u, y, ä, ö before it, as written)`, `k → ∅ after [a|e|i|k|l|o|r|u|ä]; t → ∅ after t; t → d after [a|e|h|i|o|u|y|ä]; t → n after n; p → ∅ after p; p → v after [a|i|r|u|ä]; k → g after n; t → r after r; t → l after l; p → m after m in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|ö], +e[k|l|t], +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], e+i.[^a|e|i|o|u|y|ä|ö], e+[k|l], e+s.., [o|u|y|ö]+i.$, [o|u|y|ö]+i.[^a|e|i|o|u|y|ä|ö], [o|u|y|ö]+[k|l|t], [o|u|y|ö]+n$, [o|u|y|ö]+s..`, `∅ → t after t in alternating stems (ˇ), before [a|e]+[a|e|i|o|u|y|ä|ö], i+.[a|e|i|o|u|y|ä|ö]`, `n → t after n; r → t after r; g → k after n; l → t after l in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|ö], .+[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `yö+i → +öi`, `yö+ö → yö+hö`, `y+ie → +ide`, `y+ii → +ihi`, `y+iä → +itä`, `y+yy → y+hy`, `yy+i → y+i`, `yy+y → yy+`, `[u|o]+g → +`, `us+ea → us+ta`. Only the scored grammar's: `A → ä after -, y, ä, ö, none; a after a, o, u (the nearest of -, a, o, u, y, ä, ö before it, as written)`, `I → that letter; a after none (the nearest of a, i, m, ä before it, as written)`, `T → that letter; a after none (the nearest of a, t, ä before it, as written)`, `k → ∅ after [a|i|k|l|o|r|u|ä]; t → ∅ after t; t → n after n; t → d after [a|e|h|i|o|u|y]; p → ∅ after p; k → g after n; t → r after r; t → l after l; p → m after m in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|ö], +e[k|l|t], +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], e+i.[^a|e|i|o|u|y|ä|ö], e+[k|l], e+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s.., y+i.[^a|e|i|o|u|y|ä|ö], y+[k|l|t], y+s..`, `[e|ä]+ii → +isii`, `e+ee → e+esee`, `ke+te → k+keide`, `e+ia → e+ita`, `e+ta → e+tta`, `n → t after n; r → t after r in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|ö], .+[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `[r|n|l]+eä → +tä`, `[e|ä]+iä → +itä`, `ke+tä → ke+ttä`, `ga+ → +ka`, `s+ea → s+ta`.
- pronoun: only the shipped grammar's: `A → a after a, o, u; ä after ä, ö, none (the nearest of a, o, u, ä, ö before it, as written)`, `V → that letter; a after none (the nearest of a, e, i, o, u, y, ä, ö before it, as written)`.
- numeral: only the shipped grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`.
- proper_noun: only the shipped grammar's: `A → a after a, o, u, å; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, å, ö before it, as written)`, `I → i after -, c, i, y, ö, none; e after p, ä (the nearest of -, c, i, p, y, ä, ö before it, as written)`, `k → ∅ after [k|l|o|ä]; t → d after [h|i|o|u]; t → n after n; p → ∅ after p; k → g after n; t → r after r; p → m after m; p → v after [a|r]; t → l after l in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|å|ö], +e[k|l|t], +en$, +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], i+[k|l|t], i+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|å|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s..`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž|j]+ks → +iks`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž|j]+ll → +ill`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž]+mm → +imm`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž]+nn → +inn`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž|j]+lt → +ilt`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž]+ns → +ins`, `[n|r|t|l|m|v|d|k|s|x|b|f|š|g|c]+ih → +eih`, `[n|t|l|v|r|d|s|m|k|b|x|f|š|c]+ja → +eja`, `g → k after n; n → t after n; r → t after r in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|å|ö]`, `e+ei → e+i`, `[ni|si|mi|ti|li]+h → +`, `[e|a]+ia → +ita`, `iv+ea → iv+eä`, `vi+h → vi+`, `[di|ji]+h → +`, `[r|n|l|d|s|m|h|g]+ei → +ii before [d|m]`. Only the scored grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`, `I → i after c, i, w, y, ö, none; e after p, ä (the nearest of c, i, p, w, y, ä, ö before it, as written)`, `k → ∅ after [k|l|o|ä]; t → d after [h|i|o|u]; t → n after n; p → ∅ after p; k → g after n; t → r after r; p → m after m; t → l after l in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|å|ö], +e[k|l|t], +en$, +es.., +o.[d|k|l|s|t], +o.n$, i+[k|l|t], i+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|å|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s..`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|b|ž|j|c]+ks → +iks`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|b|ž|c]+mm → +imm`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|b|ž|c]+nn → +inn`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|b|ž|c]+ns → +ins`, `ga+ → +ka`, `e+ee → e+esee`, `e+eä → e+ttä`, `oo+a → oo+ta after a vowel earlier in the stem`, `oo+o → oo+see`, `[n|v|r|k|t|s|g|d|x|f|b]+o → +ii before [m|s]`, `on+a → on+ia after [b|e|m|n|r|s|t]`, `[v|m]+ea → +eä after [e|i]`.
- adjective: only the shipped grammar's: `O → o after a, u, none; ö after i, ä (the nearest of a, i, u, ä before it, as written)`, `i+e → +e`, `kä+ → k+ after t`. Only the scored grammar's: `ä+j → +i`, `t+äl → +däl`, `t+äs → +däs`, `t+ät → +dät`, `ät+ → ä+d`.
- verb: only the shipped grammar's: `A → a after a, o, u; ä after y, ä, ö, none; O → o after a, o, u; ö after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`, `∅ → k after [a|i|k|l|o|r|u] in alternating stems (ˇ), before e+[a|s|ä], e+n[a|e|i|o|u|y|ä|ö], ä+.$, ä+.[i|m|s|v], ä+.n$, ä+.t$, ä+.t[^a|e|i|o|u|y|ä|ö]`, `d → t after [a|h|i|u]; n → t after n; r → t after r; l → t after l; j → k after [l|r]; v → p after [a|i|l]; g → k after n; m → p after m in alternating stems (ˇ), before .+[a|i|s|ä], .+n[a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `∅ → t after t in alternating stems (ˇ), before [a|ä]+.$, [a|ä]+.[i|m|s|v], [a|ä]+.n$, [a|ä]+.t$, [a|ä]+.t[^a|e|i|o|u|y|ä|ö], e.+[a|e|i|o|u|y|ä|ö], o+a.$, o+a.[a|e|i|o|u|y|ä|ö], o+a.[^a|e|i|o|u|y|ä|ö]i, o+s, u+a[a|e|i|o|u|y|ä|ö], u+a[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], u+s`, `[a|ah]+di → +doi`, `[a|ah]+ti → +toi`, `es+ko → es+kö`, `un+a → un+na`, `[un|än]+i → +si`. Only the scored grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`, `∅ → k after [a|i|k|o|r|u] in alternating stems (ˇ), before e+[a|s|ä], e+n[a|e|i|o|u|y|ä|ö], el+[a|e|i|o|u|y|ä|ö], ä+.$, ä+.[i|m|s|v], ä+.n$, ä+.t$, ä+.t[^a|e|i|o|u|y|ä|ö]`, `d → t after [a|h|u]; n → t after n; r → t after r; l → t after l; j → k after [l|r]; g → k after n; m → p after m in alternating stems (ˇ), before .+[a|i|s|ä], .+n[a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `∅ → t after t in alternating stems (ˇ), before [a|ä]+.$, [a|ä]+.[i|m|s|v], [a|ä]+.n$, [a|ä]+.t$, [a|ä]+.t[^a|e|i|o|u|y|ä|ö], e.+[a|e|i|o|u|y|ä|ö], u+a[a|e|i|o|u|y|ä|ö], u+a[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], u+s`, `an+o → an+no`, `ah+di → ah+doi`, `ah+ti → ah+toi`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 16851 | 1419681 |
| pronoun | 1042 | 39773 |
| numeral | 1327 | 51008 |
| proper_noun | 8500 | 416309 |
| adjective | 18248 | 2027543 |
| verb | 14348 | 1139237 |
| adverb | 629 | 23907 |
| postposition | 417 | 15649 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract finnish
cargo xtask build finnish
```
