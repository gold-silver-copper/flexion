# ancient-greek

Ancient Greek (Attic) inflection for **any** word, attested or not: nouns,
adjectives, and verbs in every tense, mood and voice, with accents, breathings
and vowel length, each with how sure the grammar is and why.

```rust
use ancient_greek::*;

assert_eq!(noun("λόγος", Case::Genitive, Number::Plural), "λόγων");
assert_eq!(noun("δῶρον", Case::Genitive, Number::Singular), "δώρου");
assert_eq!(present("λύω", Mood::Indicative, Voice::Active, Person::Third, Number::Plural), "λῡ́ουσῐ");
```

The accent is placed by rule. A noun keeps it on the syllable its lemma has it
on, as far as the law of limitation allows: on the third syllable from the end
only before a short last syllable, and a long next-to-last syllable before a
short last one takes the circumflex. A verb's accent recedes as far as the law
allows.

```rust
use ancient_greek::*;

// Vowel length is marked on α, ι, υ, as Wiktionary's tables do, except
// where a breathing takes the letter (`ᾰ̓` is written `ἀ`).
assert_eq!(noun("ἄνθρωπος", Case::Genitive, Number::Singular), "ἀνθρώπου");
assert_eq!(noun("δῶρον", Case::Nominative, Number::Plural), "δῶρᾰ");
```

A word is found whether or not it is typed with breathings, iota subscripts or
length marks. For a word the dictionary doesn't have, vowel length is restored
by rules on the letters around each vowel; type the lemma with its marks and
say so (`spelled_in_full`), and none is a guess.

## How it works

This crate is Ancient Greek inflection as a grammar, learned by
[flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's
Ancient Greek entries. Each part of speech is a module under `src/`, and has what its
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
- `accent.rs`: per cell, which rule places the accent, and which words have which
  pattern;
- `prefixes.rs`: prefixes a word inflects behind, separable or not;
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
| noun | 7740 | 84 | 5 | 302 | 937 | 2168 | 78 |
| proper_noun | 3650 | 69 | 2 | 208 | 523 | 640 | 23 |
| adjective | 4490 | 45 | 3 | 309 | 867 | 3514 | 88 |
| verb | 2551 | 269 | 20 | 259 | 1361 | 23668 | 624 |
| pronoun | 56 | 18 | 1 | 13 | 22 | 342 | 11 |
| numeral | 18 | 7 | 0 | 4 | 2 | 22 | 0 |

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
| noun | 748 | 10677 | **75.10%** (72.1–78.0) | 90.47% | 93.01% | 63.77% | 0.075 | 4.295 | 90.86% | 96.88% | 95.16 (748) / 95.86 (748) / 96.62 (748) | 75.44% | 75.10% (10677) |  | 50.00% (0.00%) | +26.63 (+22.50…+30.49) | 75.13% | 99.63% | 83.65% / 73.59% | 79.34% (547) | 75.17% (731) / 100.00% (3) / 65.46% (14) |  | 9.28% |
| proper_noun | 354 | 1851 | **63.05%** (57.8–68.4) | 80.77% | 83.95% | 59.04% | 0.070 | 8.393 | 88.95% | 94.90% | 94.55 (353) / 96.03 (353) / 95.33 (353) | 63.48% | 63.05% (1851) |  | 44.57% (0.00%) | +19.67 (+12.62…+26.10) | 63.37% | 100.00% | 68.00% / 62.61% | 69.48% (213) | 63.16% (351) / 100.00% (1) / 35.71% (2) |  | 5.07% |
| adjective | 461 | 21604 | **79.86%** (76.3–83.2) | 94.53% | 95.32% | 70.50% | 0.065 | 3.100 | 94.53% | 98.10% | 96.50 (461) / 96.75 (461) / 97.83 (461) |  | 79.87% (21594) | 40.00% (10) | 51.95% (20.00%) | +28.25 (+23.29…+33.03) | 80.07% | 99.54% | 75.76% / 81.20% | 83.28% (287) | 82.15% (316) / 75.99% (136) / 56.13% (9) |  | 2.74% |
| verb | 265 | 69766 | **63.93%** (59.3–68.5) | 78.10% | 81.73% | 26.42% | 0.078 | 12.201 | 73.56% | 81.48% | 76.59 (265) / 76.71 (265) / 76.89 (265) |  | 64.02% (69642) | 14.52% (124) | 41.95% (14.52%) | +22.66 (+16.38…+28.91) | 64.22% | 99.94% | 68.79% / 61.52% | 79.88% (169) | 64.78% (249) / – / 45.36% (16) | 50.89% (4433) | 44.57% |
| pronoun | 6 | 151 | **reproduced 1998 of 2159**; a new word 45.25% (68 words, by tenth) | 88.08% | 88.08% | 16.67% | 0.244 | 4.967 | 82.67% |  | 84.03 (6) / 86.96 (6) / 88.64 (6) |  | 82.78% (151) |  | 67.55% (0.00%) | +23.18 (-23.21…+73.68) | 82.78% | 100.00% | 100.00% / 75.47% | 100.00% (1) | 89.93% (4) / – / 0.00% (2) |  | 51.79% |
| numeral | 0 | 0 | **reproduced 286 of 286**; a new word 52.45% (18 words, by tenth) | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | 22.22% |

*Compatible with stated length*: the dictionary marks a vowel's length both ways,
long and short, so a vowel it writes with neither has its length unstated where the
word's table leaves that vowel bare in every form, and stated where the table marks it
elsewhere (a circumflex marks it long). An answer that is the dictionary's form but for a
length mark on a vowel the form leaves bare is compatible with it where the table never
states that vowel's length otherwise. A second score, for the grammar and the floor alike,
beside top-1, which stays the score: the forms it adds are not more forms right.

| | top-1 | compatible with stated length | floor | floor, compatible | against the floor, compatible |
|---|---:|---:|---:|---:|---:|
| noun | 75.10% | 81.56% | 50.00% | 54.16% | +28.95 (+25.17…+32.46) |
| proper_noun | 63.05% | 81.36% | 44.57% | 55.48% | +27.28 (+21.77…+32.49) |
| adjective | 79.86% | 88.38% | 51.95% | 55.42% | +33.30 (+29.00…+37.49) |
| verb | 63.93% | 73.33% | 41.95% | 43.87% | +30.14 (+24.53…+35.80) |
| pronoun | 82.78% | 82.78% | 67.55% | 67.55% | +27.15 (-7.14…+78.95) |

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
| noun | 2659 | 21% | 65% | 6% | 1% | 5% | 0% | 2% | 0% | 75.10% | 99.24% | 100.00% |
| proper_noun | 684 | 14% | 75% | 3% | 1% | 5% | 1% | 0% | 0% | 63.05% | 99.28% | 100.00% |
| adjective | 4352 | 17% | 73% | 2% | 1% | 4% | 1% | 2% | 0% | 81.65% | 99.51% | 100.00% |
| verb | 25166 | 17% | 45% | 2% | 18% | 17% | 1% | 0% | 0% | 61.51% | 98.77% | 100.00% |
| pronoun | 26 | 31% | 23% | 46% | 0% | 0% | 0% | 0% | 0% | 82.78% | 92.54% | 100.00% |
| numeral | – | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 79.73% (20505), comparative 82.73% (330), superlative 82.18% (331), adverb 81.96% (438)
- verb: present 75.36% (16694), present_imperative 75.22% (4189), imperfect 62.99% (5056), future 62.85% (8052), aorist 61.74% (13383), aorist_imperative 63.77% (3348), perfect 50.95% (9888), perfect_imperative 52.55% (2472), pluperfect 43.85% (2080), future_perfect 58.82% (272), infinitive 64.79% (2167), participle 65.27% (2165)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 5 / 5 | 3 | 2168 / 1114 |
| proper_noun | 2 / 2 | 1 | 640 / 478 |
| adjective | 3 / 3 | 2 | 3514 / 2608 |
| verb | 20 / 16 | 11 | 23668 / 23147 |
| pronoun | 1 / 0 | 0 | 342 / 304 |
| numeral | 0 / 0 | 0 | 22 / 10 |

- noun: only the shipped grammar's: `[γ|ρῠ]+κ → +γ`, `[ῑ|ῡ|ἰ]+τ → +ν`. Only the scored grammar's: `γ+κ → γ+γ`, `[ῑ|ἰ]+τ → +ν`.
- proper_noun: only the shipped grammar's: `[τῐ|λῐ|νῐ|σῐ]+τ → +δ`. Only the scored grammar's: `[τῐ|νῐ]+τ → +δ`.
- adjective: only the shipped grammar's: `[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|ργ|υρ|ων|δν|ωρ|δρ|κρ|ρτ|σσ|υλ|λλ|ῡμ|ην|θρ|ιρ|μν|ντ|πν|τρ|υτ|ωπ|ημ|ιμ|γγ|πρ|υκ|ῡσ|λμ|νδ|ρμ|ρφ|ωγ|ωλ|ᾱτ|ῡλ|ῡχ|ιτ|κλ|κν|μβ|πλ|υθ|υχ|χν|χρ|ᾱν|ῑμ|ῑν|ῡρ|ῳ]+ωτ → +οτ`. Only the scored grammar's: `[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|υρ|ργ|ων|δν|κρ|δρ|ρτ|σσ|λλ|μν|υλ|ωρ|ην|ντ|πν|ωπ|θρ|ιρ|πρ|υτ|ῡμ|ημ|ιμ|νδ|ρμ|τρ|υκ|ῡχ|γγ|κν|μβ|πλ|χν|ωλ|ᾱν|ᾱτ|ῑμ|ῑν]+ωτ → +οτ`.
- verb: only the shipped grammar's: `ἐ‹α → η, αἰ → ᾐ, αἱ → ᾑ, γῡ → ἐγυ, ε → ε, εὐ → ηὐ, κι → ἐκῐ, λῠ → ἐλυ, ο → ο, οφ → ωφ, οἰ → ᾠ, υ → υ, χυ → ἐκχυ, ἀ → ἠ, ἁ → ἡ, ἐθ → εἰθ, ἐκ → ἐξε, ἐμ → ἐνε, ἐξ → ἐξ, ἐπ → ἐπ, ἐφ → ἐφ, ἐχ → εἰχ, ἑ → εἱ, ἑρ → εἰρ, ἑψ → ἡψ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὐ → εὐ, ὑ → ὑ, ὠ → ὠ, ὠθ → ἐωθ, ὠν → ἐων, ᾀ → ᾐ, ᾰ → η, ῐ → ῑ, ῥ → ἐρρ (αι → ῃ, αϊ → ῃ, εθ → ειθ, εκ → εξε, εμ → ενε, εξ → εξ, επ → επ, ερ → εἰρ, ευ → ηυ, εφ → εφ, εχ → ειχ, εψ → ηψ, εϋ → ηυ, η → η, ι → ι, οι → ῳ, οϊ → ῳ, ω → ω, ωθ → εωθ, ων → εων, ϊ → ι, ϋ → ευ, ᾳ → ῃ)`, `ἐ%ε‹ἀ → ἠ, ἀν → ἀν, ἀτ → ητ (α → η, αν → αν, ατ → ητ)`, `ζ+σ → +σ`, `%ε‹ἐ → ἠ, ἐθ → εἰθ, ἐκ → ἐκδε, ἐμ → ἐμημ, ἐν → ἐνδε, ἐξ → ἐξ, ἐχ → ἐσχ (ε → η, εθ → ειθ, εκ → εκδε, εμ → εμημ, εν → ενδε, εξ → εξ, εχ → εσχ)`, `ζ+θ → +σθ`, `κ+σ → +ξ`, `%ε‹ζ → ἐζ`, `ἐ%ε‹ἐ → ἐ, ἐθ → εἰθ, ἐλ → ἐνελε, ἐμ → ἐμημ, ἐχ → ἐσχ (ε → ε, εθ → ειθ, ελ → ενελε, εμ → εμημ, εχ → εσχ)`, `ἐ%ε‹ζ → ἐζ`. Only the scored grammar's: `ἐ‹α → η, αἰ → ᾐ, αἱ → ᾑ, δῡ → ἐδῠ, ε → ε, εὐ → ηὐ, οι → ῳ, ομ → ωμ, οἰ → ᾠ, οὐ → ἐου, συ → σῠνε, υ → υ, χυ → ἐκχυ, ἀ → ἠ, ἀπ → ἀπ, ἀφ → ἀφ, ἀᾰ → ἀᾱ, ἁ → ἡ, ἐθ → εἰθ, ἐκ → ἐξε, ἐξ → ἐξ, ἐπ → ἐπ, ἐσ → ἐσε, ἐφ → ἐφ, ἐχ → εἰχ, ἑ → εἱ, ἑψ → ἡψ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὀμ → ὀμ, ὁ → ὡ, ὐ → εὐ, ὑ → ὑ, ὠ → ἐω, ὠρ → ὠρ, ᾀ → ᾐ, ᾰ → η, ᾰν → ἠν, ᾱ → η, ῐ → ῑ, ῥ → ἐρρ (αα → αᾱ, αι → ῃ, αν → ἠν, απ → απ, αφ → αφ, αϊ → ῃ, αᾰ → αᾱ, εθ → ειθ, εκ → εξε, εξ → εξ, επ → επ, εσ → εσε, ευ → ηυ, εφ → εφ, εχ → ειχ, εψ → ηψ, εϋ → ηυ, η → η, ι → ι, ο → ω, ου → εου, οϊ → ῳ, οϋ → εου, ω → εω, ωρ → ωρ, ϊ → ι, ϋ → ευ, ἀα → ἀᾱ, ᾳ → ῃ)`, `ἐ%ε‹ἀ → ἠ, ἀτ → ητ (α → η, ατ → ητ)`, `%ε‹ἐ → ἠ, ἐθ → εἰθ, ἐκ → ἐκδε, ἐμ → ἐμημ, ἐν → ἐἐν, ἐξ → ἐξ, ἐσ → ἐσγε, ἐχ → ἐσχη (ε → η, εθ → ειθ, εκ → εκδε, εμ → εμημ, εν → εεν, εξ → εξ, εσ → εσγε, εχ → εσχη)`, `ἐ%ε‹ἐ → ἠ, ἐθ → εἰθ, ἐμ → ἐμημ, ἐν → ἐἐν, ἐξ → ἐξ, ἐσ → ἐσεγε, ἐχ → ἐσχη (ε → η, εθ → ειθ, εμ → εμημ, εν → εεν, εξ → εξ, εσ → εσεγε, εχ → εσχη)`, `πε‹α → η, θ → τεθ, μ → μεμ, ἀ → ἠ, ἑ → ἡ, ὀ → ὠ (ε → η, ο → ω)`.
- pronoun: only the shipped grammar's: `Η → ᾱ after ε, ι, ἱ; η after ο, υ, none (the nearest of ε, ι, ο, υ, ἱ before it, as written)`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 5938 | 327325 |
| proper_noun | 3935 | 204042 |
| adjective | 4299 | 249234 |
| verb | 27797 | 2102017 |
| pronoun | 1407 | 61165 |
| numeral | 930 | 35970 |

## Data and license

The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via
[Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),
and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see
`DATA-LICENSE.md`.

## Regenerating

```sh
cd flexion
cargo xtask extract ancient-greek
cargo xtask build ancient-greek
```
