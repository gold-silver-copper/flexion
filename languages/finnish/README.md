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
| noun | 126718 | 101 | 22 | 4350 | 5053 | 10806 | 11 |
| pronoun | 78 | 11 | 2 | 16 | 62 | 423 | 26 |
| numeral | 75 | 23 | 0 | 9 | 48 | 271 | 139 |
| proper_noun | 9062 | 84 | 23 | 735 | 1141 | 1395 | 132 |
| adjective | 17376 | 71 | 11 | 636 | 594 | 638 | 21 |
| verb | 12276 | 105 | 28 | 449 | 667 | 5499 | 354 |
| adverb | 2163 | 15 | 0 | 68 | 113 | 75 | 1 |
| postposition | 50 | 6 | 1 | 9 | 7 | 2 | 0 |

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
| noun | 12888 | 1902624 | **98.08%** (97.9–98.3) | 99.29% | 99.31% | 95.69% | 0.011 | 0.621 | 98.08% | 99.40% | 98.98 / 99.02 / 99.14 |  | 98.09% (1902336) | 7.99% (288) | 98.29% (98.96%) | -0.21 (-0.41…-0.04) | 98.25% | 99.98% | 98.97% / 96.29% |  | 98.14% (12668) / 100.00% (6) / 94.33% (214) |  | 1.01% |
| pronoun | 9 | 187 | **reproduced 1559 of 1559**; a new word 17.32% (78 words) | 11.76% | 12.30% | 0.00% | 0.431 | 48.448 | 6.95% |  | 6.74 / 10.06 / 16.25 |  | 7.03% (185) | 0.00% (2) | 9.63% (0.00%) | -2.67 (-5.42…-0.48) | 6.95% | 100.00% | 0.00% / 9.49% |  | 7.89% (7) / 0.00% (1) / 4.55% (1) |  | 70.51% |
| numeral | 9 | 224 | **reproduced 1873 of 1873**; a new word 31.50% (75 words) | 44.20% | 44.20% | 22.22% | 0.288 | 47.482 | 32.14% |  | 54.42 / 54.37 / 54.31 |  | 32.14% (224) |  | 43.30% (0.00%) | -11.16 (-41.96…+19.73) | 32.14% | 100.00% | 0.00% / 36.18% |  | 23.62% (8) / – / 100.00% (1) |  | 44.00% |
| proper_noun | 920 | 119827 | **93.82%** (92.5–95.1) | 98.92% | 98.93% | 87.50% | 0.015 | 0.873 | 93.82% | 99.01% | 97.60 / 98.00 / 98.17 |  | 94.00% (119536) | 22.68% (291) | 91.71% (69.07%) | +2.11 (+0.73…+3.41) | 94.34% | 99.88% | 97.97% / 92.76% |  | 93.92% (914) / – / 75.61% (6) |  | 2.60% |
| adjective | 1724 | 44470 | **97.47%** (96.9–98.0) | 99.40% | 99.40% | 94.78% | 0.007 | 0.451 | 97.47% |  | 98.66 / 98.70 / 98.91 |  | 97.47% (44467) | 33.33% (3) | 97.38% (66.67%) | +0.09 (-0.59…+0.77) | 97.51% | 100.00% | 99.24% / 96.37% |  | 97.39% (1573) / 98.54% (104) / 97.81% (47) |  | 0.83% |
| verb | 1226 | 197708 | **98.51%** (98.1–98.9) | 99.39% | 99.39% | 93.39% | 0.002 | 0.473 | 98.51% | 99.49% | 99.02 / 99.04 / 99.05 |  | 98.51% (197560) | 97.97% (148) | 97.51% (2.70%) | +1.00 (+0.30…+1.77) | 98.51% | 99.93% | 99.43% / 98.27% |  | 98.51% (1109) / 100.00% (58) / 96.92% (59) | 98.97% (118341) | 4.10% |
| adverb | 211 | 421 | **96.67%** (94.5–98.6) | 98.81% | 98.81% | 94.31% | 0.024 | 0.691 | 96.67% | 98.57% | 98.57 / 0.00 / 0.00 |  | 96.67% (421) |  | 97.39% (0.00%) | -0.71 (-1.67…+0.00) | 96.67% | 100.00% | 100.00% / 96.47% |  | 96.67% (211) / – / – |  | 2.73% |
| postposition | 6 | 28 | **reproduced 244 of 244**; a new word 85.25% (50 words) | 92.86% | 92.86% | 66.67% | 0.148 | 3.439 | 71.43% |  | 86.36 / 93.75 / 90.00 |  | 71.43% (28) |  | 82.14% (0.00%) | -10.71 (-25.00…+0.00) | 71.43% | 100.00% | 0.00% / 71.43% |  | 71.43% (6) / – / – |  | 4.00% |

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
| noun | 36549 | 57% | 0% | 0% | 5% | 28% | 9% | 1% | 0% | 98.07% | 100.00% | 100.00% |
| pronoun | 174 | 6% | 0% | 0% | 14% | 80% | 0% | 0% | 0% | 6.95% | 100.00% | 100.00% |
| numeral | 152 | 18% | 0% | 0% | 27% | 55% | 0% | 0% | 0% | 32.14% | 100.00% | 100.00% |
| proper_noun | 7403 | 73% | 0% | 0% | 4% | 13% | 8% | 2% | 0% | 93.76% | 100.00% | 100.00% |
| adjective | 1126 | 75% | 0% | 0% | 2% | 21% | 2% | 0% | 0% | 97.41% | 100.00% | 100.00% |
| verb | 2947 | 54% | 0% | 0% | 0% | 41% | 0% | 5% | 0% | 98.34% | 100.00% | 100.00% |
| adverb | 14 | 64% | 0% | 0% | 14% | 21% | 0% | 0% | 0% | 96.67% | 100.00% | 100.00% |
| postposition | 8 | 75% | 0% | 0% | 0% | 25% | 0% | 0% | 0% | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 98.05% (306519), possessive 98.08% (1596105)
- proper_noun: proper_noun 93.68% (19264), proper_noun_possessive 93.85% (100563)
- adjective: adjective 97.47% (43060), comparative 97.02% (705), superlative 97.73% (705)
- verb: indicative 98.43% (68378), conditional 98.11% (34204), imperative 98.95% (14640), perfect_imperative 99.45% (7314), potential 99.50% (34140), long_infinitive 99.13% (6103), second_infinitive 98.85% (2441), second_infinitive_possessive 99.21% (6103), second_infinitive_instructive 99.34% (1220), third_infinitive 96.39% (7312), third_infinitive_passive 99.09% (1213), fourth_infinitive 96.39% (1220), fifth_infinitive 96.39% (6094), participle 97.50% (7326)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
held-out tenth. Their sound laws (each with its tier) and irregular forms, side by side;
a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 22 / 22 | 15 | 10806 / 8154 |
| pronoun | 2 / 2 | 0 | 423 / 390 |
| numeral | 0 / 0 | 0 | 271 / 250 |
| proper_noun | 23 / 26 | 9 | 1395 / 1361 |
| adjective | 11 / 9 | 8 | 638 / 456 |
| verb | 28 / 24 | 18 | 5499 / 5136 |
| adverb | 0 / 0 | 0 | 75 / 71 |
| postposition | 1 / 1 | 1 | 2 / 5 |

- noun: only the shipped grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`, `k → ∅ after [a|i|k|l|o|r|u|ä]; t → ∅ after t; t → d after [a|e|h|i|o|u|y|ä]; t → n after n; p → ∅ after p; p → v after [a|i|r|u|ä]; k → g after n; t → l after l; t → r after r; p → m after m in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|ö], +e[k|l|t], +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], e+i.[^a|e|i|o|u|y|ä|ö], e+[k|l], e+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s.., y+i.[^a|e|i|o|u|y|ä|ö], y+[k|l|t], y+s..`, `∅ → t after t in alternating stems (ˇ), before [a|e]+[a|e|i|o|u|y|ä|ö], i+.[a|e|i|o|u|y|ä|ö]`, `[e|ä|a]+ii → +isii`, `de+i → +tei`, `[e|ä]+iä → +itä`, `r+d → r+r`. Only the scored grammar's: `A → ä after -, y, ä, ö, none; a after a, o, u (the nearest of -, a, o, u, y, ä, ö before it, as written)`, `k → ∅ after [a|e|i|k|l|r|u|ä]; t → ∅ after t; t → d after [a|e|h|i|o|u|ä]; t → n after n; p → ∅ after p; p → v after [a|i|r|u|ä]; k → g after n; t → l after l; t → r after r; p → m after m in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|ö], +e[k|l|t], +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], e+i.[^a|e|i|o|u|y|ä|ö], e+[k|l], e+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s.., y+i.[^a|e|i|o|u|y|ä|ö], y+[k|l|t], y+s..`, `[e|a]+ii → +isii`, `∅ → t after t in alternating stems (ˇ), before [a|e]+[a|e|i|o|u|y|ä|ö], i+.e, i+.i.`, `de+id → +teid`, `de+it → +teit`, `e+iä → e+itä`.
- pronoun: only the shipped grammar's: `A → a after o, u; ä after none (the nearest of o, u before it, as written)`, `V → that letter; a after none (the nearest of a, e, i, o, u, y, ä, ö before it, as written)`. Only the scored grammar's: `A → a after o, u; ä after ä, none (the nearest of o, u, ä before it, as written)`, `E → ä after e; e after o; u after none (the nearest of e, o before it, as written)`.
- proper_noun: only the shipped grammar's: `A → a after a, o, u, å; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, å, ö before it, as written)`, `I → i after -, c, i, none; e after p, ä (the nearest of -, c, i, p, ä before it, as written)`, `E → that letter; a after none (the nearest of a, e, i, m, ä before it, as written)`, `k → ∅ after [k|l|o|ä]; t → d after [e|h|i|o|u]; t → n after n; p → ∅ after p; k → g after n; t → r after r; p → m after m; p → v after [a|r]; t → l after l in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|å|ö], +e[k|l|t], +en$, +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], i+[k|l|t], i+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|å|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s..`, `[n|r|t|l|k|d|s|m|v|g|h|š|x|f|c|b|ž|j]+ks → +iks`, `[n|r|t|l|k|d|s|m|v|g|h|š|x|f|c|b|ž]+mm → +imm`, `[n|r|t|l|k|d|s|m|v|g|h|š|x|f|c|b|ž]+nn → +inn`, `[n|r|t|l|k|d|s|m|v|g|h|š|x|f|c|b|ž]+ns → +ins`, `g → k after n; n → t after n in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|å|ö]`, `[ni|si|ti|mi|li]+h → +`, `iv+ea → iv+eä`, `[ji|vi]+h → +`, `∅ → p after p in alternating stems (ˇ), before a+[a|e|i|o|u|y|ä|å|ö]`, `[r|n|d|l|s|p|m|h|g]+ei → +ii before [d|m]`. Only the scored grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`, `I → i after c, i, w, none; e after p, ä (the nearest of c, i, p, w, ä before it, as written)`, `k → ∅ after [k|l|o|ä]; t → d after [e|h|i|o|u]; t → n after n; p → ∅ after p; k → g after n; t → r after r; p → m after m; t → l after l; p → v after r in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|å|ö], +e[k|l|t], +en$, +es.., +o.[d|k|l|s|t], +o.n$, i+[k|l|t], i+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|å|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s..`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|b|ž|j|c]+ks → +iks`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|b|ž|j|c]+ll → +ill`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|b|ž|c]+mm → +imm`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|b|ž|c]+nn → +inn`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|b|ž|j|c]+lt → +ilt`, `[n|r|t|l|k|d|m|s|v|g|h|š|x|f|b|ž|c]+ns → +ins`, `ti+h → ti+`, `n → t after n in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|å|ö]`, `oo+a → oo+ta after a vowel earlier in the stem`, `oo+o → oo+see`, `[n|r|v|k|t|d|s|x|g|f|b]+o → +ii before [m|s]`, `on+a → on+ia after [b|e|l|m|n|r|s|t]`, `[r|n|d|l|p|m|h|g]+ei → +ii before [d|m]`, `[v|m]+ea → +eä after [e|i]`.
- adjective: only the shipped grammar's: `t → ∅ after t; t → l after l; p → ∅ after p in alternating stems (ˇ), before +[a|i][^a|e|i|o|u|y|ä|ö]$, +[a|i][^a|e|i|o|u|y|ä|ö].., +e.[^a|e|i|o|u|y|ä|ö]$, +e.[^a|e|i|o|u|y|ä|ö].[a|e|i|o|u|y|ä|ö], +o...[a|e|i|o|u|y|ä|ö], .+i.$, .+i..[a|e|i|o|u|y|ä|ö], .+[k|l|m|s|t], .+n$`, `i+e → +e`, `kä+i → k+i after t`. Only the scored grammar's: `t → ∅ after t; t → d after [h|i|ä]; t → l after l; p → ∅ after p in alternating stems (ˇ), before +[a|i][^a|e|i|o|u|y|ä|ö]$, +[a|i][^a|e|i|o|u|y|ä|ö].., +e.[^a|e|i|o|u|y|ä|ö]$, +e.[^a|e|i|o|u|y|ä|ö].[a|e|i|o|u|y|ä|ö], +o...[a|e|i|o|u|y|ä|ö], .+i.$, .+i..[a|e|i|o|u|y|ä|ö], .+[k|l|m|s|t], .+n$`.
- verb: only the shipped grammar's: `t → ∅ after t; t → d after [a|h|i|o|u|y|ä]; t → n after n; t → r after r; t → l after l; p → v after [i|o|r]; k → g after n in alternating stems (ˇ), before +[a|ä]$, +[a|ä][^a|e|i|o|u|y|ä|ö]$, +[a|ä][^a|e|i|o|u|y|ä|ö][^a|e|i|o|u|y|ä|ö], +e, +i.$, +i..[a|e|i|o|u|y|ä|ö], i+m.[a|e|i|o|u|y|ä|ö]$, i+n$, i+t, [u|y]+$, [u|y]+i.$, [u|y]+i..[a|e|i|o|u|y|ä|ö], [u|y]+m.[a|e|i|o|u|y|ä|ö]$, [u|y]+n$, [u|y]+t`, `∅ → k after [a|i|k|l|o|r|u] in alternating stems (ˇ), before e+[a|s|ä], e+n[a|e|i|o|u|y|ä|ö], ä+.$, ä+.[i|m|s|v], ä+.n$, ä+.t$, ä+.t[^a|e|i|o|u|y|ä|ö]`, `d → t after [a|h|i|u]; n → t after n; r → t after r; l → t after l; j → k after [l|r]; v → p after [a|i|l]; g → k after n; m → p after m in alternating stems (ˇ), before .+[a|i|s|ä], .+n[a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `k → ∅ after [a|i|k|l|r|ä]; p → m after m in alternating stems (ˇ), before a+.nu$, i+m.[a|e|i|o|u|y|ä|ö]$, i+n$, i+t, [o|u]+$, [o|u]+i.$, [o|u]+i..[a|e|i|o|u|y|ä|ö], [o|u]+m.[a|e|i|o|u|y|ä|ö]$, [o|u]+n$, [o|u]+t$, [o|u]+t.e, y+$, y+i.$, y+i..[a|e|i|o|u|y|ä|ö], y+m.[a|e|i|o|u|y|ä|ö]$, y+n$, y+t`, `aa+a → a+kaa`, `aa+i → a+kai`, `aa+s → a+kas`, `o+a → +koa after [a|i]`, `o+s → +kos after [a|i]`, `pi+ → +i before ˇ`. Only the scored grammar's: `t → ∅ after t; t → d after [a|h|i|o|u|y|ä]; t → n after n; t → r after r; t → l after l; p → v after [i|o|r]; k → g after n in alternating stems (ˇ), before +[a|ä]$, +[a|ä][^a|e|i|o|u|y|ä|ö]$, +[a|ä][^a|e|i|o|u|y|ä|ö][^a|e|i|o|u|y|ä|ö], +e, +i.$, +i..[a|e|i|o|u|y|ä|ö], i+[^a|e|i|o|u|y|ä|ö]$, i+[^a|e|i|o|u|y|ä|ö][^a|e|i|o|u|y|ä|ö], [u|y]+$, [u|y]+i.$, [u|y]+i..[a|e|i|o|u|y|ä|ö], [u|y]+m.[a|e|i|o|u|y|ä|ö]$, [u|y]+n$, [u|y]+t`, `∅ → k after [a|i|k|o|r|u] in alternating stems (ˇ), before e+[a|s|ä], e+n[a|e|i|o|u|y|ä|ö], ä+.$, ä+.[i|m|s|v], ä+.n$, ä+.t$, ä+.t[^a|e|i|o|u|y|ä|ö]`, `n+at → n+nat`, `d → t after [a|h|i|u]; n → t after n; r → t after r; l → t after l; j → k after [l|r]; g → k after n; m → p after m; v → p after a in alternating stems (ˇ), before .+[a|i|s|ä], .+n[a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `an+o → an+no`, `ko+t → +ot after [a|k]`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 12887 | 799733 |
| pronoun | 1172 | 44674 |
| numeral | 1507 | 58931 |
| proper_noun | 8167 | 397662 |
| adjective | 3831 | 159166 |
| verb | 9984 | 601000 |
| adverb | 640 | 23427 |
| postposition | 434 | 16102 |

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
