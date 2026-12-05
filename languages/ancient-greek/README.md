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
| noun | 8152 | 86 | 5 | 316 | 990 | 2189 | 85 |
| proper_noun | 3830 | 70 | 2 | 206 | 551 | 697 | 31 |
| adjective | 4717 | 46 | 3 | 330 | 866 | 3576 | 81 |
| verb | 2673 | 278 | 22 | 279 | 1420 | 26036 | 518 |
| pronoun | 58 | 19 | 0 | 14 | 23 | 415 | 13 |
| numeral | 19 | 7 | 0 | 4 | 2 | 22 | 0 |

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
| noun | 813 | 11541 | **75.04%** (72.1–77.8) | 91.07% | 93.87% | 62.85% | 0.040 | 3.905 | 89.27% | 96.19% | 94.60 / 95.86 / 96.12 | 76.00% | 75.04% (11541) |  | 51.41% (0.00%) | +25.16 (+21.50…+28.90) | 75.05% | 99.55% | 81.03% / 73.64% | 79.25% (588) | 74.87% (788) / 66.67% (3) / 82.32% (22) |  | 9.07% |
| proper_noun | 384 | 2019 | **60.43%** (55.3–65.4) | 81.82% | 84.35% | 55.47% | 0.063 | 8.202 | 86.87% | 91.51% | 94.48 / 95.93 / 96.31 | 61.86% | 60.43% (2019) |  | 47.60% (0.00%) | +14.41 (+7.98…+20.99) | 60.57% | 99.41% | 59.65% / 60.50% | 65.61% (221) | 60.82% (376) / – / 43.48% (8) |  | 5.30% |
| adjective | 475 | 22216 | **78.58%** (75.2–81.8) | 93.35% | 95.04% | 64.00% | 0.047 | 3.392 | 90.97% | 98.02% | 94.66 / 94.94 / 97.06 |  | 78.60% (22206) | 40.00% (10) | 52.45% (40.00%) | +26.91 (+22.37…+31.58) | 78.84% | 99.17% | 82.37% / 77.84% | 84.72% (301) | 79.73% (349) / 75.94% (116) / 68.31% (10) |  | 2.76% |
| verb | 259 | 69724 | **68.95%** (64.3–73.3) | 81.57% | 84.51% | 29.34% | 0.074 | 10.211 | 76.41% | 82.55% | 79.43 / 79.35 / 79.90 |  | 69.10% (69470) | 27.95% (254) | 43.72% (14.96%) | +26.02 (+20.37…+31.39) | 69.31% | 99.90% | 77.28% / 64.14% | 82.72% (162) | 69.49% (246) / 54.86% (3) / 55.87% (10) | 57.52% (4896) | 44.29% |
| pronoun | 11 | 367 | **reproduced 1771 of 1771**; a new word 55.22% (58 words) | 44.14% | 44.14% | 9.09% | 0.464 | 12.378 | 40.16% |  | 41.69 / 41.86 / 42.04 |  | 44.71% (331) | 0.00% (36) | 41.96% (50.00%) | +7.08 (-8.14…+30.97) | 40.33% | 99.46% | 0.00% / 40.33% | 100.00% (1) | 37.37% (8) / 88.89% (1) / 0.00% (2) |  | 51.72% |
| numeral | 2 | 30 | **reproduced 301 of 301**; a new word 66.78% (19 words) | 100.00% | 100.00% | 100.00% | 0.056 | 0.084 | 100.00% |  | 100.00 / 100.00 / 100.00 |  | 100.00% (30) |  | 100.00% (0.00%) | +0.00 (+0.00…+0.00) | 100.00% | 100.00% | 0.00% / 100.00% |  | 100.00% (2) / – / – |  | 21.05% |

*Compatible with stated length*: the dictionary marks a vowel's length both ways,
long and short, so a vowel it writes with neither has its length unstated where the
word's table leaves that vowel bare in every form, and stated where the table marks it
elsewhere (a circumflex marks it long). An answer that is the dictionary's form but for a
length mark on a vowel the form leaves bare is compatible with it where the table never
states that vowel's length otherwise. A second score, for the grammar and the floor alike,
beside top-1, which stays the score: the forms it adds are not more forms right.

| | top-1 | compatible with stated length | floor | floor, compatible | against the floor, compatible |
|---|---:|---:|---:|---:|---:|
| noun | 75.04% | 81.14% | 51.41% | 55.47% | +27.25 (+23.84…+30.82) |
| proper_noun | 60.43% | 78.95% | 47.60% | 58.84% | +21.89 (+16.55…+27.37) |
| adjective | 78.58% | 85.33% | 52.45% | 57.68% | +28.47 (+24.20…+32.91) |
| verb | 68.95% | 75.75% | 43.72% | 45.70% | +30.89 (+25.67…+36.01) |
| pronoun | 40.33% | 40.33% | 41.96% | 41.96% | +7.08 (-8.14…+30.97) |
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
| noun | 2881 | 27% | 59% | 6% | 2% | 6% | 0% | 1% | 0% | 75.04% | 99.89% | 100.00% |
| proper_noun | 799 | 14% | 74% | 4% | 2% | 6% | 0% | 0% | 0% | 60.43% | 99.88% | 100.00% |
| adjective | 4759 | 28% | 58% | 3% | 4% | 4% | 1% | 1% | 0% | 81.16% | 99.84% | 100.00% |
| verb | 21649 | 20% | 44% | 3% | 19% | 14% | 1% | 0% | 0% | 67.23% | 99.08% | 100.00% |
| pronoun | 219 | 6% | 0% | 15% | 1% | 78% | 0% | 0% | 0% | 40.33% | 100.00% | 100.00% |
| numeral | 0 | – | – | – | – | – | – | – | – | 100.00% | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 78.40% (21096), comparative 82.79% (337), superlative 82.60% (339), adverb 80.86% (444)
- verb: present 79.22% (16538), present_imperative 79.43% (4152), imperfect 69.52% (5007), future 65.93% (7920), aorist 67.47% (12909), aorist_imperative 68.09% (3228), perfect 58.16% (10608), perfect_imperative 59.16% (2652), pluperfect 54.46% (2152), future_perfect 66.67% (240), infinitive 69.20% (2159), participle 69.48% (2159)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
held-out tenth. Their sound laws (each with its tier) and irregular forms, side by side;
a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 5 / 5 | 1 | 2189 / 1776 |
| proper_noun | 2 / 2 | 1 | 697 / 657 |
| adjective | 3 / 3 | 2 | 3576 / 1966 |
| verb | 22 / 19 | 11 | 26036 / 22960 |
| pronoun | 0 / 0 | 0 | 415 / 289 |
| numeral | 0 / 0 | 0 | 22 / 22 |

- noun: only the shipped grammar's: `Ᾰ → ᾱ after ε; ᾰ after η, ι, κ, ο, π, ω, ᾰ, ᾱ, ῐ, ῑ, ῠ, none (the nearest of ε, η, ι, κ, ο, π, ω, ᾰ, ᾱ, ῐ, ῑ, ῠ before it, as written)`, `[γ|ρῠ]+κ → +γ`, `[ῑ|ῡ|ἰ]+τ → +ν`, `[ε|ᾰ]+ν → +ς after a vowel earlier in the stem`. Only the scored grammar's: `Ᾰ → ᾱ after ε; ᾰ after η, ι, κ, ο, ω, ᾰ, ᾱ, ῐ, ῑ, ῠ, none (the nearest of ε, η, ι, κ, ο, ω, ᾰ, ᾱ, ῐ, ῑ, ῠ before it, as written)`, `ο+ες → ο+ι`, `γ+κ → γ+γ`, `[ῑ|ἰ]+τ → +ν`.
- proper_noun: only the shipped grammar's: `[τῐ|λῐ|νῐ]+τ → +δ`. Only the scored grammar's: `τῐ+τ → τῐ+δ`.
- adjective: only the shipped grammar's: `[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|ων|ργ|υρ|δν|ωρ|δρ|κρ|υλ|λλ|ρτ|σσ|υτ|ωπ|ῡμ|ημ|ην|θρ|ιρ|μν|ντ|πν|τρ|ιμ|γγ|πρ|ρφ|υκ|ωγ|ῡσ|ιτ|λμ|μβ|νδ|ρμ|χν|ωλ|ᾱτ|ῡλ|ῡχ]+ωτ → +οτ`. Only the scored grammar's: `[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|ργ|υρ|ων|δν|ωρ|κρ|δρ|σσ|υλ|λλ|ρτ|ωπ|ῡμ|ντ|πν|υτ|ημ|θρ|ιρ|μν|ην|ιμ|τρ|ῡσ|λμ|πρ|ρμ|ρφ|υκ|χν|ᾱτ|ῡχ]+ωτ → +οτ`.
- verb: only the shipped grammar's: `ἐ‹α → η, αἰ → ᾐ, αἱ → ᾑ, γῡ → ἐγυ, ε → ε, εὐ → ηὐ, κι → ἐκῐ, λῠ → ἐλυ, ο → ο, οἰ → ᾠ, υ → υ, χυ → ἐκχυ, ἀ → ἠ, ἁ → ἡ, ἐθ → εἰθ, ἐκ → ἐξε, ἐμ → ἐνε, ἐξ → ἐξ, ἐπ → ἐπ, ἐφ → ἐφ, ἐχ → εἰχ, ἑ → εἱ, ἑρ → εἰρ, ἑψ → ἡψ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὐ → εὐ, ὑ → ὑ, ὠ → ὠ, ὠθ → ἐωθ, ὠν → ἐων, ᾀ → ᾐ, ᾱ → ἀε, ῐ → ῑ, ῥ → ἐρρ (αι → ῃ, αϊ → ῃ, εθ → ειθ, εκ → εξε, εμ → ενε, εξ → εξ, επ → επ, ερ → εἰρ, ευ → ηυ, εφ → εφ, εχ → ειχ, εψ → ηψ, εϋ → ηυ, η → η, ι → ι, οι → ῳ, οϊ → ῳ, ω → ω, ωθ → εωθ, ων → εων, ϊ → ι, ϋ → ευ, ᾳ → ῃ)`, `ἐ%ε‹ἀ → ἠ, ἀν → ἀν, ἀτ → ητ (α → η, αν → αν, ατ → ητ)`, `%ε‹ἐ → ἠ, ἐθ → εἰθ, ἐκ → ἐκδε, ἐμ → ἐμημ, ἐν → ἐνδε, ἐξ → ἐξ, ἐχ → ἐσχ (ε → η, εθ → ειθ, εκ → εκδε, εμ → εμημ, εν → ενδε, εξ → εξ, εχ → εσχ)`, `κ+σ → +ξ`, `ζ+θ → +σθ`, `%ε‹ὑ → ὑ (υ → υ, ϋ → υ)`, `ν+σ → ν+`, `%ε‹α → η, αἰ → ᾐ, αἱ → ᾑ (αι → ῃ, αϊ → ῃ)`, `ἐ%ε‹α → η, αἰ → ᾐ, αἱ → ᾑ (αι → ῃ, αϊ → ῃ)`, `ἐ%ε‹ὑ → ὑ (υ → υ, ϋ → υ)`, `[υ|ι|ε|ῡ|ῠ|ῑ|ᾱ|ὑ|ω]+θ → +σθ after [α|ζ|ξ]`. Only the scored grammar's: `ἐ‹α → η, αἰ → ᾐ, αἱ → ᾑ, γῡ → ἐγυ, ε → ε, εὐ → ηὐ, λῠ → ἐλυ, οἰ → ᾠ, οὐ → ἐου, υ → υ, χυ → ἐκχυ, ϊ → ϊ, ἀ → ἠ, ἀφ → ἀφ, ἁ → ἡ, ἐθ → εἰθ, ἐκ → ἐξε, ἐμ → ἐνε, ἐξ → ἐξ, ἐπ → ἐπ, ἐφ → ἐφ, ἐχ → εἰχ, ἑ → εἱ, ἑρ → εἰρ, ἑψ → ἡψ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὐ → εὐ, ὑ → ὑ, ὠ → ὠ, ὠθ → ἐωθ, ὠν → ἐων, ᾀ → ᾐ, ῐ → ῑ, ῥ → ἐρρ, ῥῠ → ἐρρυ (αι → ῃ, αφ → αφ, εθ → ειθ, εκ → εξε, εμ → ενε, εξ → εξ, επ → επ, ερ → εἰρ, ευ → ηυ, εφ → εφ, εχ → ειχ, εψ → ηψ, η → η, ι → ι, ο → ω, οι → ῳ, ου → εου, ω → ω, ωθ → εωθ, ων → εων, ᾳ → ῃ)`, `ἐ%ε‹ἀ → ἠ (α → η)`, `%ε‹ἐ → ἠ, ἐθ → εἰθ, ἐκ → ἐκδε, ἐμ → ἐμημ, ἐν → ἐἐν, ἐξ → ἐξ, ἐχ → ἐσχ (ε → η, εθ → ειθ, εκ → εκδε, εμ → εμημ, εν → εεν, εξ → εξ, εχ → εσχ)`, `ὀ‹δ → ὁδ, ἰ → οἰ (ι → οι)`, `ὠ‹δ → ὡδ, ἰ → ᾠ (ι → ῳ)`, `%ε‹ὁ → ὡ (ο → ω)`, `%ε‹ὑ → ὑ (υ → υ)`, `ἐ%ε‹ὑ → ὑ (υ → υ)`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 6210 | 335685 |
| proper_noun | 4080 | 208207 |
| adjective | 4376 | 251531 |
| verb | 28238 | 2279788 |
| pronoun | 1407 | 61233 |
| numeral | 933 | 35692 |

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
