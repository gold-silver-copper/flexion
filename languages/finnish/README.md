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
| noun | 120302 | 100 | 27 | 4231 | 4255 | 14077 | 13 |
| pronoun | 74 | 9 | 2 | 15 | 61 | 362 | 42 |
| numeral | 73 | 21 | 1 | 9 | 46 | 207 | 59 |
| proper_noun | 8632 | 81 | 31 | 710 | 941 | 1236 | 95 |
| adjective | 16485 | 74 | 10 | 639 | 390 | 508 | 36 |
| verb | 11664 | 100 | 32 | 440 | 420 | 3606 | 189 |
| adverb | 2042 | 15 | 0 | 66 | 81 | 65 | 4 |
| postposition | 49 | 6 | 1 | 9 | 7 | 4 | 0 |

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
| noun | 12226 | 1804582 | **97.93%** (97.7–98.1) | 99.16% | 99.17% | 95.42% | 0.008 | 0.734 | 97.93% | 99.23% | 98.82 (12226) / 98.85 (12226) / 98.94 (12226) |  | 97.94% (1804294) | 9.72% (288) | 98.22% (98.61%) | -0.30 (-0.51…-0.09) | 98.08% | 99.97% | 98.98% / 96.52% |  | 97.99% (12017) / 100.00% (6) / 94.05% (203) |  | 1.05% |
| pronoun | 9 | 187 | **reproduced 1524 of 1534**; a new word 16.95% (76 words, by tenth) | 6.95% | 6.95% | 0.00% | 0.353 | 50.464 | 6.95% |  | 15.17 (9) / 21.30 (9) / 31.25 (9) |  | 6.95% (187) |  | 13.90% (0.00%) | -6.95 (-20.92…+0.46) | 6.95% | 100.00% | 0.00% / 9.49% |  | 7.89% (7) / 7.69% (1) / 0.00% (1) |  | 74.32% |
| numeral | 9 | 224 | **reproduced 1823 of 1823**; a new word 29.79% (73 words, by tenth) | 44.20% | 44.20% | 11.11% | 0.417 | 47.463 | 20.98% |  | 54.42 (9) / 54.37 (9) / 54.31 (9) |  | 20.98% (224) |  | 45.09% (0.00%) | -24.11 (-66.67…+17.86) | 20.98% | 100.00% | 0.00% / 23.62% |  | 23.62% (8) / – / 0.00% (1) |  | 45.21% |
| proper_noun | 878 | 114193 | **94.46%** (93.2–95.7) | 98.28% | 98.41% | 89.29% | 0.018 | 1.183 | 94.46% | 98.64% | 97.28 (878) / 97.74 (878) / 97.92 (878) |  | 94.54% (114050) | 28.67% (143) | 92.11% (100.00%) | +2.35 (+1.04…+3.67) | 95.08% | 99.87% | 98.56% / 93.59% |  | 94.55% (872) / – / 79.55% (6) |  | 2.61% |
| adjective | 1621 | 41799 | **97.66%** (97.0–98.2) | 99.21% | 99.26% | 95.37% | 0.006 | 0.538 | 97.66% |  | 98.71 (1621) / 98.73 (1621) / 98.98 (1621) |  | 97.66% (41796) | 33.33% (3) | 97.16% (0.00%) | +0.50 (-0.13…+1.15) | 97.77% | 100.00% | 99.31% / 96.77% |  | 97.61% (1478) / 97.49% (99) / 99.82% (44) |  | 0.72% |
| verb | 1174 | 189284 | **98.47%** (98.0–98.9) | 99.32% | 99.33% | 95.06% | 0.002 | 0.514 | 98.47% | 99.50% | 98.88 (1174) / 98.90 (1174) / 98.89 (1174) |  | 98.47% (189136) | 97.97% (148) | 94.16% (2.70%) | +4.31 (+3.45…+5.27) | 98.47% | 99.93% | 99.34% / 98.28% |  | 98.47% (1060) / 100.00% (56) / 96.91% (58) | 98.97% (113349) | 1.36% |
| adverb | 201 | 401 | **97.76%** (96.0–99.3) | 98.75% | 98.75% | 96.52% | 0.022 | 0.726 | 97.76% | 98.00% | 99.00 (200) / – (0) / – (0) |  | 97.76% (401) |  | 97.51% (0.00%) | +0.25 (-0.75…+1.49) | 97.76% | 100.00% | 100.00% / 97.63% |  | 97.76% (201) / – / – |  | 2.84% |
| postposition | 6 | 28 | **reproduced 239 of 239**; a new word 82.43% (49 words, by tenth) | 92.86% | 92.86% | 66.67% | 0.145 | 3.434 | 71.43% |  | 86.36 (6) / 93.75 (6) / 90.00 (5) |  | 71.43% (28) |  | 92.86% (0.00%) | -21.43 (-50.00…+0.00) | 71.43% | 100.00% | 0.00% / 71.43% |  | 71.43% (6) / – / – |  | 4.08% |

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
| noun | 37424 | 55% | 0% | 0% | 4% | 32% | 8% | 1% | 0% | 97.91% | 99.42% | 100.00% |
| pronoun | 174 | 0% | 0% | 0% | 14% | 86% | 0% | 0% | 0% | 6.95% | 99.35% | 100.00% |
| numeral | 177 | 29% | 0% | 0% | 23% | 47% | 0% | 0% | 0% | 20.98% | 100.00% | 100.00% |
| proper_noun | 6327 | 59% | 0% | 0% | 5% | 23% | 11% | 2% | 0% | 94.41% | 99.79% | 100.00% |
| adjective | 978 | 64% | 0% | 0% | 4% | 28% | 5% | 0% | 0% | 97.40% | 100.00% | 100.00% |
| verb | 2898 | 51% | 0% | 0% | 0% | 44% | 0% | 5% | 0% | 98.28% | 99.95% | 100.00% |
| adverb | 9 | 44% | 0% | 0% | 22% | 33% | 0% | 0% | 0% | 97.76% | 100.00% | 100.00% |
| postposition | 8 | 75% | 0% | 0% | 0% | 25% | 0% | 0% | 0% | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 97.89% (290727), possessive 97.93% (1513855)
- proper_noun: proper_noun 94.34% (18360), proper_noun_possessive 94.48% (95833)
- adjective: adjective 97.67% (40485), comparative 96.96% (657), superlative 97.56% (657)
- verb: indicative 98.35% (65466), conditional 98.19% (32748), imperative 98.89% (14016), perfect_imperative 99.43% (7002), potential 99.48% (32684), long_infinitive 99.09% (5843), second_infinitive 98.80% (2337), second_infinitive_possessive 99.18% (5843), second_infinitive_instructive 99.32% (1168), third_infinitive 96.23% (7000), third_infinitive_passive 99.05% (1161), fourth_infinitive 96.23% (1168), fifth_infinitive 96.23% (5834), participle 97.39% (7014)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 27 / 25 | 8 | 14077 / 11987 |
| pronoun | 2 / 1 | 1 | 362 / 248 |
| numeral | 1 / 0 | 0 | 207 / 200 |
| proper_noun | 31 / 22 | 7 | 1236 / 1057 |
| adjective | 10 / 7 | 6 | 508 / 379 |
| verb | 32 / 32 | 21 | 3606 / 4741 |
| adverb | 0 / 0 | 0 | 65 / 59 |
| postposition | 1 / 1 | 1 | 4 / 5 |

- noun: only the shipped grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`, `I → a after e, o, v; i after k, none; ä after ä (the nearest of e, k, o, v, ä before it, as written)`, `E → i after h, i, o, u, y, ö; e after ä, none (the nearest of h, i, o, u, y, ä, ö before it, as written)`, `k → ∅ after [a|e|i|k|l|o|r|u|ä]; t → ∅ after t; t → d after [a|e|h|i|o|u|y|ä]; t → n after n; p → ∅ after p; p → v after [a|i|r|u|ä]; k → g after n; t → r after r; t → l after l; p → m after m in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|ö], +e[k|l|t], +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], e+i.[^a|e|i|o|u|y|ä|ö], e+[k|l], e+s.., [o|u|y|ö]+i.$, [o|u|y|ö]+i.[^a|e|i|o|u|y|ä|ö], [o|u|y|ö]+[k|l|t], [o|u|y|ö]+n$, [o|u|y|ö]+s..`, `de+i → +tei`, `n → t after n; r → t after r; g → k after n; l → t after l in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|ö], .+[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `r+d → r+r`, `yö+i → +öi`, `yö+ö → yö+hö`, `i+i → i+hi`, `y+ie → +ide`, `y+ii → +ihi`, `y+iä → +itä`, `y+yy → y+hy`, `yy+i → y+i`, `yy+y → yy+`, `[u|o]+g → +`, `un+te → un+ie`, `us+ea → us+ta`. Only the scored grammar's: `A → ä after -, y, ä, ö, none; a after a, o, u (the nearest of -, a, o, u, y, ä, ö before it, as written)`, `I → that letter; a after none (the nearest of a, i, m, ä before it, as written)`, `T → that letter; a after none (the nearest of a, t, ä before it, as written)`, `k → ∅ after [a|i|k|l|r|u|ä]; t → ∅ after t; t → n after n; t → d after [a|e|h|i|o|u|ä]; p → ∅ after p; k → g after n; t → l after l; t → r after r; p → m after m in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|ö], +e[k|l|t], +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], e+i.[^a|e|i|o|u|y|ä|ö], e+[k|l], e+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s.., y+i.[^a|e|i|o|u|y|ä|ö], y+[k|l|t], y+s..`, `e+ii → e+isii`, `e+ee → e+esee`, `ke+te → k+keide`, `e+ia → e+ita`, `e+ta → e+tta`, `ai+a → a+ja`, `ai+o → a+jo`, `de+id → +teid`, `de+it → +teit`, `n → t after n; r → t after r in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|ö], .+[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `e+iä → e+itä`, `ä+j → +id`, `ga+ → +ka`.
- pronoun: only the shipped grammar's: `V → that letter; a after none (the nearest of a, e, i, o, u, y, ä, ö before it, as written)`.
- numeral: only the shipped grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`.
- proper_noun: only the shipped grammar's: `A → a after a, o, u, å; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, å, ö before it, as written)`, `I → i after -, c, i, y, ö, none; e after p, ä (the nearest of -, c, i, p, y, ä, ö before it, as written)`, `E → that letter; a after none (the nearest of a, e, i, m, ä before it, as written)`, `k → ∅ after [k|l|o|ä]; t → d after [h|i|o|u]; t → n after n; p → ∅ after p; k → g after n; t → r after r; p → m after m; p → v after [a|r]; t → l after l in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|å|ö], +e[k|l|t], +en$, +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], i+[k|l|t], i+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|å|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s..`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž|j]+ks → +iks`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž|j]+ll → +ill`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž]+mm → +imm`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž]+nn → +inn`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž|j]+lt → +ilt`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|c|b|ž]+ns → +ins`, `[n|r|t|l|m|v|d|k|s|x|b|f|š|g|c]+ih → +eih`, `io+a → io+ta`, `[n|t|l|v|r|d|s|m|k|b|x|f|š|c]+ja → +eja`, `g → k after n; n → t after n; r → t after r in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|å|ö]`, `e+ei → e+i`, `∅ → k after k in alternating stems (ˇ), before [a|ä]+[a|e|i|o|u|y|ä|å|ö]`, `[ni|si|mi|ti|li]+h → +`, `[e|a]+ia → +ita`, `au+a → au+ta`, `iv+ea → iv+eä`, `vi+h → vi+`, `∅ → p after p in alternating stems (ˇ), before a+[a|e|i|o|u|y|ä|å|ö]`, `[di|ji]+h → +`, `[r|n|l|d|s|m|h|g]+ei → +ii before [d|m]`. Only the scored grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`, `I → i after c, i, w, y, ö, none; e after p, ä (the nearest of c, i, p, w, y, ä, ö before it, as written)`, `k → ∅ after [k|l|o|ä]; t → d after [h|i|o|u]; t → n after n; p → ∅ after p; k → g after n; t → r after r; p → m after m; t → l after l in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|å|ö], +e[k|l|t], +en$, +es.., +o.[d|k|l|s|t], +o.n$, i+[k|l|t], i+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|å|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s..`, `[n|r|t|k|l|d|m|s|v|g|h|š|x|f|b|ž|j|c]+ks → +iks`, `[n|r|t|k|l|d|m|s|v|g|h|š|x|f|b|ž|c]+mm → +imm`, `[n|r|t|k|l|d|m|s|v|g|h|š|x|f|b|ž|c]+nn → +inn`, `[n|r|t|l|k|m|d|s|v|g|h|š|x|f|b|ž|c]+ns → +ins`, `[io|au]+a → +ta`, `e+ee → e+esee`, `e+eä → e+ttä`, `oo+a → oo+ta after a vowel earlier in the stem`, `oo+o → oo+see`, `[n|v|r|k|t|s|d|x|g|f|b]+o → +ii before [m|s]`, `on+a → on+ia after [b|e|l|m|n|r|s|t]`, `[v|m]+ea → +eä after [e|i]`.
- adjective: only the shipped grammar's: `O → o after a, u, none; ö after i, ä (the nearest of a, i, u, ä before it, as written)`, `t → ∅ after t; t → d after [h|i]; t → l after l; p → ∅ after p in alternating stems (ˇ), before +[a|i][^a|e|i|o|u|y|ä|ö]$, +[a|i][^a|e|i|o|u|y|ä|ö].., +e.[^a|e|i|o|u|y|ä|ö]$, +e.[^a|e|i|o|u|y|ä|ö].[a|e|i|o|u|y|ä|ö], +o...[a|e|i|o|u|y|ä|ö], .+i.$, .+i..[a|e|i|o|u|y|ä|ö], .+[k|l|m|s|t], .+n$`, `i+e → +e`, `kä+ → k+ after t`. Only the scored grammar's: `ä+j → +i`.
- verb: only the shipped grammar's: `t → ∅ after t; t → d after [a|h|i|o|u|y|ä]; t → n after n; t → r after r; t → l after l; p → v after [i|o|r]; p → ∅ after p; k → g after n; p → m after m in alternating stems (ˇ), before +[a|ä]$, +[a|ä][^a|e|i|o|u|y|ä|ö]$, +[a|ä][^a|e|i|o|u|y|ä|ö][^a|e|i|o|u|y|ä|ö], +e, +i.$, +i..[a|e|i|o|u|y|ä|ö], +o..$, +o...[a|e|i|o|u|y|ä|ö], i+m.[a|e|i|o|u|y|ä|ö]$, i+n$, i+t, [u|y]+$, [u|y]+i.$, [u|y]+i..[a|e|i|o|u|y|ä|ö], [u|y]+m.[a|e|i|o|u|y|ä|ö]$, [u|y]+n$, [u|y]+t`, `[n|r|l|y|u|i|e]+di → +si`, `∅ → k after [a|i|k|l|o|r|u] in alternating stems (ˇ), before e+[a|s|ä], e+n[a|e|i|o|u|y|ä|ö], ä+.$, ä+.[i|m|s|v], ä+.n$, ä+.t$, ä+.t[^a|e|i|o|u|y|ä|ö]`, `d → t after [a|h|i|u]; n → t after n; r → t after r; l → t after l; j → k after [l|r]; v → p after [a|i|l]; g → k after n; m → p after m in alternating stems (ˇ), before .+[a|i|s|ä], .+n[a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `[an|on]+a → +na`, `[in|on]+i → +si`, `[a|ah]+di → +doi`, `[a|ah]+ti → +toi`, `un+a → un+na`, `[un|än]+i → +si`, `[n|r]+si → +ti before [i|ˇ]`. Only the scored grammar's: `t → ∅ after t; t → d after [a|h|i|o|u|y|ä]; t → n after n; t → r after r; t → l after l; k → g after n; p → m after m in alternating stems (ˇ), before +[a|ä]$, +[a|ä][^a|e|i|o|u|y|ä|ö]$, +[a|ä][^a|e|i|o|u|y|ä|ö][^a|e|i|o|u|y|ä|ö], +e, +i.$, +i..[a|e|i|o|u|y|ä|ö], +o..$, +o...[a|e|i|o|u|y|ä|ö], i+[^a|e|i|o|u|y|ä|ö]$, i+[^a|e|i|o|u|y|ä|ö][^a|e|i|o|u|y|ä|ö], [u|y]+$, [u|y]+i.$, [u|y]+i..[a|e|i|o|u|y|ä|ö], [u|y]+m.[a|e|i|o|u|y|ä|ö]$, [u|y]+n$, [u|y]+t`, `[n|r|l|y|u|i]+di → +si`, `∅ → k after [a|i|k|o|r|u] in alternating stems (ˇ), before e+[a|s|ä], e+n[a|e|i|o|u|y|ä|ö], el+[a|e|i|o|u|y|ä|ö], ä+.$, ä+.[i|m|s|v], ä+.n$, ä+.t$, ä+.t[^a|e|i|o|u|y|ä|ö]`, `n+at → n+nat`, `d → t after [a|h|i|u]; n → t after n; r → t after r; l → t after l; j → k after [l|r]; g → k after n; v → p after a; m → p after m in alternating stems (ˇ), before .+[a|i|s|ä], .+n[a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `an+a → an+na`, `in+i → in+si`, `p → ∅ after p in alternating stems (ˇ), before +.$, +.i.$, +.i..[a|e|i|o|u|y|ä|ö], +.m.[a|e|i|o|u|y|ä|ö]$, +.n$, +.t, i+m.[a|e|i|o|u|y|ä|ö]$, i+n$, i+t, [o|y]+$, [o|y]+t, u+$, u+i.$, u+i..[a|e|i|o|u|y|ä|ö], u+m.[a|e|i|o|u|y|ä|ö]$, u+n$, u+t`, `on+a → on+na`, `on+i → on+si`, `an+o → an+no`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 13178 | 931225 |
| pronoun | 1042 | 39744 |
| numeral | 1327 | 50980 |
| proper_noun | 8500 | 416286 |
| adjective | 4385 | 183752 |
| verb | 9968 | 555707 |
| adverb | 629 | 23880 |
| postposition | 417 | 15620 |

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
