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
| noun | 8124 | 86 | 4 | 316 | 972 | 2165 | 87 |
| proper_noun | 3793 | 68 | 3 | 200 | 563 | 705 | 26 |
| adjective | 4674 | 46 | 3 | 319 | 889 | 3592 | 88 |
| verb | 2655 | 282 | 27 | 277 | 1407 | 27225 | 500 |
| pronoun | 58 | 19 | 1 | 14 | 23 | 402 | 13 |
| numeral | 19 | 7 | 0 | 4 | 2 | 22 | 0 |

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
| noun | 809 | 11483 | **76.12%** (73.3–78.8) | 90.76% | 93.35% | 64.40% | 0.054 | 4.089 | 90.82% | 96.66% | 95.30 / 95.89 / 96.28 | 76.57% | 76.12% (11483) |  | 50.34% (0.00%) | +27.23 (+23.35…+30.86) | 76.15% | 99.55% | 85.83% / 74.09% | 80.38% (586) | 75.96% (784) / 100.00% (3) / 78.46% (22) |  | 9.06% |
| proper_noun | 383 | 2014 | **62.02%** (57.1–67.0) | 81.18% | 84.26% | 59.27% | 0.079 | 8.422 | 91.02% | 94.60% | 95.25 / 96.79 / 96.91 | 62.61% | 62.02% (2014) |  | 47.32% (0.00%) | +16.19 (+9.47…+23.24) | 62.07% | 99.40% | 69.70% / 61.48% | 66.97% (221) | 62.45% (375) / – / 43.48% (8) |  | 5.54% |
| adjective | 474 | 22171 | **80.92%** (77.6–84.1) | 94.06% | 94.85% | 69.62% | 0.059 | 3.514 | 94.11% | 98.39% | 96.32 / 96.63 / 97.93 |  | 80.93% (22167) | 50.00% (4) | 52.09% (0.00%) | +29.31 (+24.73…+33.84) | 81.12% | 99.17% | 86.82% / 80.02% | 84.72% (301) | 81.77% (349) / 79.04% (115) / 72.16% (10) |  | 2.97% |
| verb | 257 | 68968 | **68.02%** (63.5–72.5) | 80.70% | 83.75% | 28.40% | 0.082 | 10.529 | 76.42% | 81.84% | 79.49 / 79.56 / 79.85 |  | 68.17% (68780) | 12.77% (188) | 43.61% (0.00%) | +25.29 (+19.58…+30.92) | 68.37% | 99.90% | 73.80% / 65.38% | 81.25% (160) | 68.54% (244) / 47.92% (3) / 55.87% (10) | 56.29% (4832) | 44.22% |
| pronoun | 11 | 367 | **reproduced 1771 of 1771**; a new word 55.11% (58 words, by tenth) | 44.14% | 44.14% | 9.09% | 0.218 | 12.667 | 40.16% |  | 41.69 / 41.86 / 42.04 |  | 42.41% (349) | 0.00% (18) | 39.78% (11.11%) | +8.99 (-5.08…+31.22) | 40.33% | 99.46% | 0.00% / 40.33% | 100.00% (1) | 37.37% (8) / 88.89% (1) / 0.00% (2) |  | 51.72% |
| numeral | 2 | 30 | **reproduced 301 of 301**; a new word 66.78% (19 words, by tenth) | 100.00% | 100.00% | 100.00% | 0.059 | 0.089 | 100.00% |  | 100.00 / 100.00 / 100.00 |  | 100.00% (30) |  | 100.00% (0.00%) | +0.00 (+0.00…+0.00) | 100.00% | 100.00% | 0.00% / 100.00% |  | 100.00% (2) / – / – |  | 21.05% |

*Compatible with stated length*: the dictionary marks a vowel's length both ways,
long and short, so a vowel it writes with neither has its length unstated where the
word's table leaves that vowel bare in every form, and stated where the table marks it
elsewhere (a circumflex marks it long). An answer that is the dictionary's form but for a
length mark on a vowel the form leaves bare is compatible with it where the table never
states that vowel's length otherwise. A second score, for the grammar and the floor alike,
beside top-1, which stays the score: the forms it adds are not more forms right.

| | top-1 | compatible with stated length | floor | floor, compatible | against the floor, compatible |
|---|---:|---:|---:|---:|---:|
| noun | 76.12% | 82.54% | 50.34% | 54.31% | +29.73 (+26.19…+33.06) |
| proper_noun | 62.02% | 80.29% | 47.32% | 58.59% | +23.39 (+17.69…+29.29) |
| adjective | 80.92% | 87.85% | 52.09% | 57.34% | +31.00 (+26.50…+35.44) |
| verb | 68.02% | 74.62% | 43.61% | 45.45% | +30.07 (+24.87…+35.30) |
| pronoun | 40.33% | 40.33% | 39.78% | 39.78% | +8.99 (-5.08…+31.22) |
| numeral | 100.00% | 100.00% | 100.00% | 100.00% | +0.00 (+0.00…+0.00) |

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
| noun | 2742 | 22% | 64% | 6% | 1% | 7% | 0% | 1% | 0% | 76.12% | 99.89% | 100.00% |
| proper_noun | 765 | 10% | 81% | 4% | 1% | 4% | 0% | 0% | 0% | 62.02% | 99.85% | 100.00% |
| adjective | 4230 | 21% | 69% | 3% | 1% | 5% | 1% | 0% | 0% | 82.10% | 99.84% | 100.00% |
| verb | 22058 | 17% | 45% | 3% | 20% | 15% | 1% | 0% | 0% | 66.44% | 99.07% | 100.00% |
| pronoun | 219 | 6% | 0% | 14% | 1% | 78% | 0% | 0% | 0% | 40.33% | 100.00% | 100.00% |
| numeral | 0 | – | – | – | – | – | – | – | – | 100.00% | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 80.84% (21052), comparative 82.79% (337), superlative 82.60% (339), adverb 82.17% (443)
- verb: present 78.01% (16394), present_imperative 78.06% (4116), imperfect 67.92% (4959), future 65.31% (7824), aorist 66.69% (12765), aorist_imperative 67.20% (3192), perfect 57.26% (10464), perfect_imperative 58.60% (2616), pluperfect 54.70% (2128), future_perfect 66.67% (240), infinitive 68.20% (2135), participle 68.71% (2135)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 4 / 4 | 2 | 2165 / 1539 |
| proper_noun | 3 / 1 | 1 | 705 / 445 |
| adjective | 3 / 3 | 2 | 3592 / 1923 |
| verb | 27 / 21 | 12 | 27225 / 25703 |
| pronoun | 1 / 0 | 0 | 402 / 311 |
| numeral | 0 / 0 | 0 | 22 / 16 |

- noun: only the shipped grammar's: `[ῑ|ῡ|ἰ]+τ → +ν`, `[ε|ᾰ]+ν → +ς after a vowel earlier in the stem`. Only the scored grammar's: `ων+ες → +ονες`, `[ῑ|ἰ]+τ → +ν`.
- proper_noun: only the shipped grammar's: `Ε → ε after α, ε, η, ο, σ, ἀ, ἑ, ῐ, none; ῠ after ἁ, ἐ, ὀ (the nearest of α, ε, η, ο, σ, ἀ, ἁ, ἐ, ἑ, ὀ, ῐ before it, as written)`, `[ρ|π|ν|λ|χ|φ|θ|δ|γ]+ῠ → +ε after [ξ|ρ|ὀ|ᾰ|ῠ][γ|ν|ρ|ω|ῠ]`.
- adjective: only the shipped grammar's: `[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|ργ|υρ|ων|δν|ωρ|δρ|κρ|υλ|λλ|ρτ|σσ|υτ|ωπ|ῡμ|ημ|ην|θρ|ιρ|μν|ντ|πν|τρ|ιμ|γγ|πρ|ρφ|υκ|ωγ|ῡσ|ιτ|λμ|μβ|νδ|χν|ωλ|ᾱτ|ῡλ|ῡχ|βρ|κλ|κν|πλ|ρμ|ρρ|υθ|υχ|χρ|ᾱν|ῑν|ῡρ|ῳ]+ωτ → +οτ`. Only the scored grammar's: `[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|υρ|ων|δν|κρ|ργ|λλ|ρτ|υλ|ωρ|δρ|πν|σσ|ωπ|ημ|μν|ην|θρ|ιμ|ιρ|ντ|τρ|υτ|ῡμ|πρ|ρφ|ῡσ|ῡχ|γγ|ιτ|κν|μβ|νδ|πλ|υθ|χν|χρ|ωλ|ᾱν|ᾱτ|ῑν|ῳ]+ωτ → +οτ`.
- verb: only the shipped grammar's: `ἐ‹α → η, αἰ → ᾐ, αἱ → ᾑ, γῡ → ἐγυ, ε → ε, εὐ → ηὐ, κι → ἐκῐ, λῠ → ἐλυ, ο → ο, οχ → ωχ, οἰ → ᾠ, υ → υ, χυ → ἐκχυ, ἀ → ἠ, ἁ → ἡ, ἐθ → εἰθ, ἐκ → ἐξε, ἐμ → ἐνε, ἐξ → ἐξ, ἐπ → ἐπ, ἐφ → ἐφ, ἐχ → εἰχ, ἑ → εἱ, ἑρ → εἰρ, ἑψ → ἡψ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὐ → εὐ, ὑ → ὑ, ὠ → ὠ, ὠθ → ἐωθ, ὠν → ἐων, ᾀ → ᾐ, ᾱ → ἀε, ῐ → ῑ, ῥ → ἐρρ (αι → ῃ, αϊ → ῃ, εθ → ειθ, εκ → εξε, εμ → ενε, εξ → εξ, επ → επ, ερ → εἰρ, ευ → ηυ, εφ → εφ, εχ → ειχ, εψ → ηψ, εϋ → ηυ, η → η, ι → ι, οι → ῳ, οϊ → ῳ, ω → ω, ωθ → εωθ, ων → εων, ϊ → ι, ϋ → ευ, ᾳ → ῃ)`, `%ε‹ἀ → ἠ (α → η)`, `ἐ%ε‹ἀ → ἠ, ἀν → ἀν, ἀτ → ητ (α → η, αν → αν, ατ → ητ)`, `ζ+σ → +σ`, `%ε‹ἐ → ἠ, ἐθ → εἰθ, ἐκ → ἐκδε, ἐμ → ἐμημ, ἐν → ἐνδε, ἐξ → ἐξ, ἐχ → ἐσχ (ε → η, εθ → ειθ, εκ → εκδε, εμ → εμημ, εν → ενδε, εξ → εξ, εχ → εσχ)`, `%ε‹ὑ → ὑ (υ → υ, ϋ → υ)`, `ζ+θ → +σθ`, `%ε‹ζ → ἐζ`, `ἐ%ε‹ἐ → ἐ, ἐθ → εἰθ, ἐλ → ἐνελε, ἐμ → ἐμημ, ἐν → ἐἐν, ἐχ → ἐσχ (ε → ε, εθ → ειθ, ελ → ενελε, εμ → εμημ, εν → εεν, εχ → εσχ)`, `ν+σ → ν+`, `ἐ%ε‹ζ → ἐζ`, `%ε‹α → η, αἰ → ᾐ, αἱ → ᾑ (αι → ῃ, αϊ → ῃ)`, `ἐ%ε‹α → η, αἰ → ᾐ, αἱ → ᾑ (αι → ῃ, αϊ → ῃ)`, `ἐ%ε‹ὑ → ὑ (υ → υ, ϋ → υ)`, `γ+σ → +ξ`. Only the scored grammar's: `ἐ‹α → η, αἰ → ᾐ, αἱ → ᾑ, ε → ε, εὐ → ηὐ, λῠ → ἐλυ, οχ → ωχ, οἰ → ᾠ, συ → σῠνε, υ → υ, χυ → ἐκχυ, ϊ → ϊ, ἀ → ἠ, ἀφ → ἀφ, ἀᾰ → ἠ, ἁ → ἡ, ἐθ → εἰθ, ἐκ → ἐξε, ἐμ → ἐνε, ἐξ → ἐξ, ἐπ → ἐπ, ἐσ → ἐσε, ἐφ → ἐφ, ἐχ → εἰχ, ἑ → εἱ, ἑψ → ἡψ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὑ → ὑ, ὠ → ὠ, ὠθ → ἐωθ, ὠν → ἐων, ᾀ → ᾐ, ᾰ → η, ᾰγ → ἠγ, ῐ → ῑ, ῥ → ἐρρ, ῥῠ → ἐρρυ (αα → η, αγ → ἠγ, αι → ῃ, αφ → αφ, αᾰ → η, αᾱ → η, αῑ → ῃ, εθ → ειθ, εκ → εξε, εμ → ενε, εξ → εξ, επ → επ, εσ → εσε, ευ → ηυ, εφ → εφ, εχ → ειχ, εψ → ηψ, εῡ → ηυ, η → η, ι → ι, ο → ω, οι → ῳ, οῑ → ῳ, ω → ω, ωθ → εωθ, ων → εων, ἀα → ἠ, ἀᾱ → ἠ, ᾱ → η, ᾱα → η, ᾱγ → ἠγ, ᾱφ → αφ, ᾱᾰ → η, ᾱᾱ → η, ᾳ → ῃ, ῑ → ι, ῡ → υ)`, `%ε‹ἀ → ἠ (α → η, ᾱ → η)`, `ἐ%ε‹ἀ → ἠ (α → η, ᾱ → η)`, `%ε‹ἐ → ἠ, ἐθ → εἰθ, ἐκ → ἐκδε, ἐμ → ἐμπε, ἐν → ἐἐν, ἐξ → ἐξ, ἐσ → ἐσγε, ἐχ → ἐσχ (ε → η, εθ → ειθ, εκ → εκδε, εμ → εμπε, εν → εεν, εξ → εξ, εσ → εσγε, εχ → εσχ)`, `%ε‹οἰ → ᾠ (οι → ῳ, οῑ → ῳ)`, `ἐ%ε‹ἐ → ἐ, ἐθ → εἰθ, ἐλ → ἐνελε, ἐν → ἐἐν, ἐσ → ἐσεγε, ἐχ → ἐσχ (ε → ε, εθ → ειθ, ελ → ενελε, εν → εεν, εσ → εσεγε, εχ → εσχ)`, `θ+σ → +σ`, `%ε‹ὁ → ὡ (ο → ω)`, `[φ|χ|ν]+ντ → +ᾰτ`.
- pronoun: only the shipped grammar's: `Η → ᾱ after ε, ι, ἱ; η after ο, υ, ὁ, none (the nearest of ε, ι, ο, υ, ἱ, ὁ before it, as written)`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 6143 | 336583 |
| proper_noun | 4017 | 210815 |
| adjective | 4378 | 253751 |
| verb | 29083 | 2344699 |
| pronoun | 1428 | 62711 |
| numeral | 935 | 36119 |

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
