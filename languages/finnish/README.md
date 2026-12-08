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
| noun | 126530 | 101 | 21 | 4344 | 4584 | 8591 | 11 |
| pronoun | 75 | 11 | 2 | 16 | 59 | 370 | 36 |
| numeral | 75 | 22 | 1 | 9 | 47 | 215 | 92 |
| proper_noun | 9040 | 81 | 30 | 733 | 880 | 1269 | 211 |
| adjective | 17353 | 73 | 8 | 667 | 400 | 468 | 30 |
| verb | 12219 | 98 | 35 | 447 | 454 | 4108 | 225 |
| adverb | 2152 | 14 | 0 | 65 | 79 | 58 | 4 |
| postposition | 41 | 6 | 1 | 8 | 7 | 4 | 0 |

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
training in turn (a tenth at a time when more than ten words are asked). A part
with no held-out words has no other score (–).

| | held-out words | forms | top-1 | top-3 | among the candidates | every cell right | calibration error | log loss | lemma in full | principal parts given | 1 / 2 / 3 forms given | features given | seen cells | unseen cells | floor (unseen) | against the floor | any listed form | homograph ceiling | on a training word / new root | lemma spelling | own / form-of / alt-of | phrases | irregular lines |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| noun | 12869 | 1899864 | **97.78%** (97.6–98.0) | 99.03% | 99.06% | 95.30% | 0.008 | 0.822 | 97.78% | 99.15% | 98.73 / 98.76 / 98.87 |  | 97.79% (1899718) | 23.97% (146) | 98.26% (97.95%) | -0.48 (-0.69…-0.26) | 97.95% | 99.98% | 98.90% / 96.11% |  | 97.84% (12649) / 100.00% (7) / 94.46% (213) |  | 1.00% |
| pronoun | 9 | 187 | **reproduced 1484 of 1484**; a new word 16.58% (75 words, by tenth) | 7.49% | 7.49% | 0.00% | 0.445 | 50.185 | 6.95% |  | 11.24 / 17.16 / 28.12 |  | 6.95% (187) |  | 9.63% (0.00%) | -2.67 (-6.02…+0.00) | 6.95% | 100.00% | 0.00% / 9.49% |  | 8.55% (7) / 0.00% (1) / 0.00% (1) |  | 69.33% |
| numeral | 9 | 224 | **reproduced 1873 of 1873**; a new word 31.66% (75 words, by tenth) | 44.20% | 44.20% | 22.22% | 0.396 | 47.454 | 32.14% |  | 54.42 / 54.37 / 54.31 |  | 32.14% (224) |  | 43.30% (0.00%) | -11.16 (-41.96…+19.73) | 32.14% | 100.00% | 0.00% / 36.18% |  | 23.62% (8) / – / 100.00% (1) |  | 44.00% |
| proper_noun | 917 | 119536 | **94.58%** (93.3–95.7) | 98.42% | 98.64% | 89.42% | 0.017 | 1.049 | 94.58% | 98.55% | 97.31 / 97.79 / 97.98 |  | 94.72% (119315) | 21.27% (221) | 91.28% (79.64%) | +3.31 (+1.94…+4.56) | 95.17% | 99.88% | 98.32% / 93.76% |  | 94.67% (911) / – / 79.55% (6) |  | 2.59% |
| adjective | 1721 | 44395 | **97.99%** (97.4–98.5) | 99.35% | 99.35% | 95.64% | 0.005 | 0.480 | 97.99% |  | 98.88 / 98.90 / 99.05 |  | 98.00% (44392) | 33.33% (3) | 97.04% (66.67%) | +0.95 (+0.32…+1.60) | 98.09% | 100.00% | 99.12% / 97.37% |  | 97.99% (1570) / 97.62% (104) / 98.99% (47) |  | 0.71% |
| verb | 1219 | 196574 | **98.54%** (98.1–99.0) | 99.34% | 99.34% | 95.08% | 0.002 | 0.503 | 98.54% | 99.51% | 99.12 / 99.10 / 99.11 |  | 98.54% (196426) | 97.97% (148) | 97.53% (2.70%) | +1.01 (+0.33…+1.76) | 98.54% | 99.93% | 99.39% / 98.35% |  | 98.54% (1103) / 100.00% (59) / 96.90% (57) | 99.01% (117603) | 1.58% |
| adverb | 211 | 421 | **97.62%** (95.7–99.3) | 98.81% | 98.81% | 96.21% | 0.009 | 0.691 | 97.62% | 98.10% | 99.05 / 0.00 / 0.00 |  | 97.62% (421) |  | 97.39% (0.00%) | +0.24 (-0.95…+1.42) | 97.62% | 100.00% | 100.00% / 97.49% |  | 97.62% (211) / – / – |  | 2.32% |
| postposition | 5 | 23 | **reproduced 199 of 199**; a new word 78.89% (41 words, by tenth) | 91.30% | 91.30% | 60.00% | 0.175 | 4.176 | 65.22% |  | 83.33 / 92.31 / 87.50 |  | 65.22% (23) |  | 78.26% (0.00%) | -13.04 (-30.43…+0.00) | 65.22% | 100.00% | 0.00% / 65.22% |  | 65.22% (5) / – / – |  | 4.88% |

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
| noun | 42087 | 52% | 0% | 0% | 6% | 33% | 7% | 1% | 0% | 97.76% | 100.00% | 100.00% |
| pronoun | 174 | 1% | 0% | 0% | 14% | 86% | 0% | 0% | 0% | 6.95% | 100.00% | 100.00% |
| numeral | 152 | 18% | 0% | 0% | 27% | 55% | 0% | 0% | 0% | 32.14% | 100.00% | 100.00% |
| proper_noun | 6476 | 63% | 0% | 0% | 4% | 20% | 11% | 2% | 0% | 94.54% | 100.00% | 100.00% |
| adjective | 892 | 63% | 0% | 0% | 4% | 28% | 5% | 0% | 0% | 97.96% | 100.00% | 100.00% |
| verb | 2875 | 50% | 0% | 0% | 0% | 45% | 0% | 5% | 0% | 98.36% | 100.00% | 100.00% |
| adverb | 10 | 50% | 0% | 0% | 20% | 30% | 0% | 0% | 0% | 97.62% | 100.00% | 100.00% |
| postposition | 8 | 75% | 0% | 0% | 0% | 25% | 0% | 0% | 0% | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- noun: noun 97.73% (306074), possessive 97.80% (1593790)
- proper_noun: proper_noun 94.49% (19218), proper_noun_possessive 94.60% (100318)
- adjective: adjective 97.99% (42985), comparative 97.59% (705), superlative 98.30% (705)
- verb: indicative 98.44% (67986), conditional 98.24% (34008), imperative 98.96% (14556), perfect_imperative 99.48% (7272), potential 99.51% (33944), long_infinitive 99.13% (6068), second_infinitive 98.89% (2427), second_infinitive_possessive 99.21% (6068), second_infinitive_instructive 99.34% (1213), third_infinitive 96.37% (7270), third_infinitive_passive 99.17% (1206), fourth_infinitive 96.37% (1213), fifth_infinitive 96.37% (6059), participle 97.52% (7284)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 21 / 34 | 11 | 8591 / 7843 |
| pronoun | 2 / 1 | 0 | 370 / 240 |
| numeral | 1 / 0 | 0 | 215 / 193 |
| proper_noun | 30 / 25 | 11 | 1269 / 1177 |
| adjective | 8 / 8 | 6 | 468 / 381 |
| verb | 35 / 27 | 17 | 4108 / 4480 |
| adverb | 0 / 0 | 0 | 58 / 52 |
| postposition | 1 / 1 | 1 | 4 / 5 |

- noun: only the shipped grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`, `k → ∅ after [a|i|k|l|o|r|u|ä]; t → ∅ after t; t → d after [a|e|h|i|o|u|y|ä]; t → n after n; p → ∅ after p; p → v after [a|i|r|u|ä]; k → g after n; t → l after l; t → r after r; p → m after m in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|ö], +e[k|l|t], +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], e+i.[^a|e|i|o|u|y|ä|ö], e+[k|l], e+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s.., y+i.[^a|e|i|o|u|y|ä|ö], y+[k|l|t], y+s..`, `∅ → t after t in alternating stems (ˇ), before [a|e]+[a|e|i|o|u|y|ä|ö], i+.[a|e|i|o|u|y|ä|ö]`, `[e|ä|a]+ii → +isii`, `de+i → +tei`, `n → t after n; r → t after r; g → k after n; l → t after l in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|ö], .+[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `[e|ä]+iä → +itä`, `r+d → r+r`, `i+i → i+hi`, `us+ea → us+ta`. Only the scored grammar's: `A → ä after -, y, ä, ö, none; a after a, o, u (the nearest of -, a, o, u, y, ä, ö before it, as written)`, `k → ∅ after [a|i|k|l|r|u|ä]; t → ∅ after t; t → n after n; t → d after [a|e|h|i|o|u|ä]; p → ∅ after p; k → g after n; p → v after [a|r|u|ä]; t → l after l; t → r after r; p → m after m in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|ö], +e[k|l|t], +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], e+i.[^a|e|i|o|u|y|ä|ö], e+[k|l], e+s.., [o|u|y|ö]+i.$, [o|u|y|ö]+i.[^a|e|i|o|u|y|ä|ö], [o|u|y|ö]+[k|l|t], [o|u|y|ö]+n$, [o|u|y|ö]+s..`, `[e|a]+ii → +isii`, `∅ → t after t in alternating stems (ˇ), before [a|e]+[a|e|i|o|u|y|ä|ö], i+.e, i+.i.`, `de+id → +teid`, `de+it → +teit`, `n → t after n; d → t after [h|i|u]; r → t after r in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|ö], .+[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `ai+a → a+ja`, `ai+o → a+jo`, `e+iä → e+itä`, `m+t → m+i`, `ga+ → +ka`, `ä+j → +id`, `aa+a → a+i`, `aa+i → a+i`, `[h|us]+ea → +ta`, `oe+te → o+keide`, `y+ie → +ide`, `y+ii → +ihi`, `y+iä → +itä`, `y+yy → y+hy`, `yy+i → y+i`, `yy+y → yy+`.
- pronoun: only the shipped grammar's: `A → a after a, o, u; ä after ä, ö, none (the nearest of a, o, u, ä, ö before it, as written)`, `V → that letter; a after none (the nearest of a, e, i, o, u, y, ä, ö before it, as written)`. Only the scored grammar's: `A → a after o, u; ä after ä, ö, none (the nearest of o, u, ä, ö before it, as written)`.
- numeral: only the shipped grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`.
- proper_noun: only the shipped grammar's: `A → a after a, o, u, å; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, å, ö before it, as written)`, `I → i after -, c, i, y, ö, none; e after p, ä (the nearest of -, c, i, p, y, ä, ö before it, as written)`, `E → that letter; a after none (the nearest of a, e, i, m, ä before it, as written)`, `k → ∅ after [k|l|o|ä]; t → d after [e|h|i|o|u]; t → n after n; p → ∅ after p; k → g after n; t → r after r; p → m after m; p → v after [a|r]; t → l after l in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|å|ö], +e[k|l|t], +en$, +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], i+[k|l|t], i+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|å|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s..`, `[n|r|t|l|k|d|s|m|v|g|h|š|x|f|c|b|ž|j]+ks → +iks`, `[n|r|t|l|k|d|s|m|v|g|h|š|x|f|c|b|ž]+mm → +imm`, `[n|r|t|l|k|d|s|m|v|g|h|š|x|f|c|b|ž]+nn → +inn`, `[n|r|t|l|k|d|s|m|v|g|h|š|x|f|c|b|ž]+ns → +ins`, `[n|r|t|l|m|v|d|k|s|x|b|f|š|g|c]+ih → +eih`, `[n|t|l|v|r|d|s|m|k|b|x|f|š|c]+ja → +eja`, `g → k after n; n → t after n; r → t after r in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|å|ö]`, `[ni|si|ti|mi|li]+h → +`, `[e|a]+ia → +ita`, `iv+ea → iv+eä`, `[ji|vi]+h → +`, `ö+hi → ö+hö`, `∅ → p after p in alternating stems (ˇ), before a+[a|e|i|o|u|y|ä|å|ö]`, `di+h → di+`, `[r|n|d|l|s|p|m|h|g]+ei → +ii before [d|m]`. Only the scored grammar's: `A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written)`, `I → i after c, i, w, y, ö, none; e after p, ä (the nearest of c, i, p, w, y, ä, ö before it, as written)`, `k → ∅ after [k|l|o|ä]; t → d after [e|h|i|o|u]; t → n after n; p → ∅ after p; k → g after n; t → r after r; p → m after m; t → l after l in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|å|ö], +e[k|l|t], +en$, +es.., +o.[d|k|l|s|t], +o.n$, i+[k|l|t], i+s.., [o|u|ö]+i.$, [o|u|ö]+i.[^a|e|i|o|u|y|ä|å|ö], [o|u|ö]+[k|l|t], [o|u|ö]+n$, [o|u|ö]+s..`, `[n|r|l|k|t|d|m|s|v|g|h|š|x|f|b|ž|j|c]+ks → +iks`, `[n|r|l|k|t|d|m|s|v|g|h|š|x|f|b|ž|c]+mm → +imm`, `[n|r|l|k|t|d|m|s|v|g|h|š|x|f|b|ž|c]+nn → +inn`, `[n|r|l|t|k|m|d|s|v|g|h|š|x|f|b|ž|c]+ns → +ins`, `e+ee → e+esee`, `n → t after n; r → t after r in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|å|ö]`, `e+eä → e+ttä`, `oo+a → oo+ta after a vowel earlier in the stem`, `oo+o → oo+see`, `[n|v|r|k|t|s|d|x|g|f|b]+o → +ii before [m|s]`, `on+a → on+ia after [b|e|l|m|n|r|s|t]`.
- adjective: only the shipped grammar's: `O → o after a, u, none; ö after i, ä (the nearest of a, i, u, ä before it, as written)`, `t → ∅ after t; t → d after [h|i]; t → l after l; p → ∅ after p in alternating stems (ˇ), before +[a|i][^a|e|i|o|u|y|ä|ö]$, +[a|i][^a|e|i|o|u|y|ä|ö].., +e.[^a|e|i|o|u|y|ä|ö]$, +e.[^a|e|i|o|u|y|ä|ö].[a|e|i|o|u|y|ä|ö], +o...[a|e|i|o|u|y|ä|ö], .+i.$, .+i..[a|e|i|o|u|y|ä|ö], .+[k|l|m|s|t], .+n$`. Only the scored grammar's: `ä+j → +i`, `t → ∅ after t; t → d after [h|i|ä]; t → l after l; p → ∅ after p in alternating stems (ˇ), before +[a|i][^a|e|i|o|u|y|ä|ö]$, +[a|i][^a|e|i|o|u|y|ä|ö].., +e.[^a|e|i|o|u|y|ä|ö]$, +e.[^a|e|i|o|u|y|ä|ö].[a|e|i|o|u|y|ä|ö], +o...[a|e|i|o|u|y|ä|ö], .+i.$, .+i..[a|e|i|o|u|y|ä|ö], .+[k|l|m|s|t], .+n$`.
- verb: only the shipped grammar's: `Ä → a after a, o, u; i after i; ä after y, ä, none (the nearest of a, i, o, u, y, ä before it, as written)`, `V → that letter; u after none (the nearest of a, e, i, o, u, y, ä, ö before it, as written)`, `t → ∅ after t; t → d after [a|h|i|o|u|y|ä]; t → n after n; t → r after r; t → l after l; p → v after [i|o|r]; k → g after n in alternating stems (ˇ), before +[a|ä]$, +[a|ä][^a|e|i|o|u|y|ä|ö]$, +[a|ä][^a|e|i|o|u|y|ä|ö][^a|e|i|o|u|y|ä|ö], +e, +i.$, +i..[a|e|i|o|u|y|ä|ö], +o..$, +o...[a|e|i|o|u|y|ä|ö], i+m.[a|e|i|o|u|y|ä|ö]$, i+n$, i+t, [u|y]+$, [u|y]+i.$, [u|y]+i..[a|e|i|o|u|y|ä|ö], [u|y]+m.[a|e|i|o|u|y|ä|ö]$, [u|y]+n$, [u|y]+t`, `[n|r|l|y|u|i|e]+di → +si`, `[n|e|o|u|a]+et → +net`, `∅ → k after [a|i|k|l|o|r|u] in alternating stems (ˇ), before e+[a|s|ä], e+n[a|e|i|o|u|y|ä|ö], ä+.$, ä+.[i|m|s|v], ä+.n$, ä+.t$, ä+.t[^a|e|i|o|u|y|ä|ö]`, `n+at → n+nat`, `d → t after [a|h|i|u]; n → t after n; r → t after r; l → t after l; j → k after [l|r]; v → p after [a|i|l]; g → k after n; m → p after m in alternating stems (ˇ), before .+[a|i|s|ä], .+n[a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `an+a → an+na`, `p → ∅ after p in alternating stems (ˇ), before +.$, +.i.$, +.i..[a|e|i|o|u|y|ä|ö], +.m.[a|e|i|o|u|y|ä|ö]$, +.n$, +.t, i+m.[a|e|i|o|u|y|ä|ö]$, i+n$, i+t, [o|y]+$, [o|y]+t, u+$, u+i.$, u+i..[a|e|i|o|u|y|ä|ö], u+m.[a|e|i|o|u|y|ä|ö]$, u+n$, u+t`, `[in|on]+i → +si`, `it+at → it+ät`, `[a|ah]+di → +doi`, `[a|ah]+ti → +toi`, `an+o → an+no`, `un+a → un+na`, `[un|än]+i → +si`, `[n|r]+si → +ti before [i|ˇ]`. Only the scored grammar's: `V → that letter; a after none (the nearest of a, e, i, o, u, y, ä, ö before it, as written)`, `t → ∅ after t; t → d after [a|h|i|o|u|y|ä]; t → n after n; t → r after r; t → l after l; k → g after n in alternating stems (ˇ), before +[a|ä]$, +[a|ä][^a|e|i|o|u|y|ä|ö]$, +[a|ä][^a|e|i|o|u|y|ä|ö][^a|e|i|o|u|y|ä|ö], +e, +i.$, +i..[a|e|i|o|u|y|ä|ö], +o..$, +o...[a|e|i|o|u|y|ä|ö], i+[^a|e|i|o|u|y|ä|ö]$, i+[^a|e|i|o|u|y|ä|ö][^a|e|i|o|u|y|ä|ö], [u|y]+$, [u|y]+i.$, [u|y]+i..[a|e|i|o|u|y|ä|ö], [u|y]+m.[a|e|i|o|u|y|ä|ö]$, [u|y]+n$, [u|y]+t`, `[n|r|l|y|u|i]+di → +si`, `∅ → k after [a|i|k|o|r|u] in alternating stems (ˇ), before e+[a|s|ä], e+n[a|e|i|o|u|y|ä|ö], el+[a|e|i|o|u|y|ä|ö], ä+.[i|m|v], ä+.n$, ä+.s.[m|n|t], ä+.t$, ä+.t[^a|e|i|o|u|y|ä|ö]`, `d → t after [a|h|i|u]; n → t after n; r → t after r; l → t after l; j → k after [l|r]; g → k after n; m → p after m; v → p after a in alternating stems (ˇ), before .+[a|i|s|ä], .+n[a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]`, `in+i → in+si`, `p → ∅ after p in alternating stems (ˇ), before +.$, +.i.$, +.i..[a|e|i|o|u|y|ä|ö], +.m.[a|e|i|o|u|y|ä|ö]$, +.n$, +.t, i+m.[a|e|i|o|u|y|ä|ö]$, i+n$, i+t, o+$, o+t, u+$, u+i.$, u+i..[a|e|i|o|u|y|ä|ö], u+m.[a|e|i|o|u|y|ä|ö]$, u+n$, u+t`, `∅ → a after a in alternating stems (ˇ), before +$, +.a[^a|e|i|o|u|y|ä|ö]$`, `on+i → on+si`, `∅ → ä after ä in alternating stems (ˇ), before +$, +.ä[^a|e|i|o|u|y|ä|ö]$`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 13253 | 783160 |
| pronoun | 1077 | 40591 |
| numeral | 1423 | 55171 |
| proper_noun | 8599 | 424206 |
| adjective | 4234 | 179625 |
| verb | 9326 | 549584 |
| adverb | 605 | 22834 |
| postposition | 416 | 15569 |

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
