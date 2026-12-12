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
| noun | 7740 | 84 | 5 | 302 | 924 | 2162 | 78 |
| proper_noun | 3650 | 69 | 2 | 208 | 523 | 638 | 23 |
| adjective | 4490 | 45 | 3 | 309 | 830 | 3507 | 79 |
| verb | 2551 | 206 | 9 | 174 | 1068 | 39736 | 530 |
| pronoun | 56 | 18 | 1 | 13 | 22 | 342 | 11 |
| numeral | 18 | 7 | 0 | 4 | 2 | 22 | 0 |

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
| noun | 748 | 10677 | **75.03%** (72.0–77.8) | 91.03% | 93.02% | 64.57% | 0.053 | 4.109 | 90.86% | 96.88% | 96.33 (748) / 96.67 (748) / 96.65 (748) | 75.38% | 75.03% (10677) |  | 50.00% (0.00%) | +26.43 (+22.22…+30.28) | 75.07% | 99.63% | 85.53% / 73.19% | 79.71% (547) | 74.93% (731) / 100.00% (3) / 74.74% (14) |  | 9.25% |
| proper_noun | 354 | 1851 | **60.40%** (55.2–65.8) | 80.28% | 84.28% | 56.78% | 0.051 | 8.244 | 88.95% | 94.90% | 94.39 (353) / 95.92 (353) / 96.37 (353) | 60.83% | 60.40% (1851) |  | 44.57% (0.00%) | +17.02 (+9.70…+23.77) | 60.72% | 100.00% | 64.67% / 60.02% | 68.54% (213) | 60.48% (351) / 100.00% (1) / 35.71% (2) |  | 5.01% |
| adjective | 461 | 21604 | **79.79%** (76.2–83.0) | 93.17% | 94.24% | 70.72% | 0.037 | 3.658 | 94.66% | 98.10% | 96.50 (461) / 97.18 (461) / 97.30 (461) |  | 79.81% (21594) | 40.00% (10) | 51.95% (20.00%) | +28.19 (+23.31…+33.13) | 80.01% | 99.54% | 78.92% / 80.08% | 83.97% (287) | 80.47% (316) / 79.77% (136) / 56.13% (9) |  | 2.72% |
| verb | 265 | 69766 | **68.00%** (63.3–72.8) | 78.89% | 81.71% | 32.83% | 0.077 | 12.136 | 78.22% | 83.52% | 80.17 (265) / 81.24 (265) / 82.12 (265) |  | 68.06% (69710) | 0.00% (56) | 41.95% (0.00%) | +26.74 (+20.72…+32.89) | 68.30% | 99.94% | 74.88% / 63.81% | 79.88% (169) | 68.48% (249) / – / 57.50% (16) | 62.44% (4433) | 43.67% |
| pronoun | 6 | 151 | **reproduced 1998 of 2159**; a new word 47.38% (68 words, by tenth) | 88.08% | 88.08% | 16.67% | 0.155 | 4.838 | 82.67% |  | 84.03 (6) / 85.51 (6) / 87.12 (6) |  | 82.78% (151) |  | 67.55% (0.00%) | +23.18 (-24.32…+73.68) | 82.78% | 100.00% | 100.00% / 75.47% | 100.00% (1) | 89.93% (4) / – / 0.00% (2) |  | 51.79% |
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
| noun | 75.03% | 81.90% | 50.00% | 54.16% | +29.16 (+25.22…+32.78) |
| proper_noun | 60.40% | 80.01% | 44.57% | 55.48% | +25.93 (+19.97…+31.37) |
| adjective | 79.79% | 88.11% | 51.95% | 55.42% | +33.04 (+28.46…+37.73) |
| verb | 68.00% | 78.16% | 41.95% | 43.87% | +34.96 (+29.78…+40.20) |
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
| noun | 2666 | 22% | 65% | 5% | 0% | 5% | 0% | 2% | 0% | 75.03% | 99.24% | 100.00% |
| proper_noun | 733 | 15% | 77% | 3% | 1% | 3% | 1% | 0% | 0% | 60.40% | 99.26% | 100.00% |
| adjective | 4366 | 16% | 74% | 2% | 1% | 4% | 1% | 2% | 0% | 80.42% | 99.48% | 100.00% |
| verb | 22323 | 10% | 54% | 2% | 13% | 20% | 1% | 0% | 0% | 66.37% | 98.38% | 100.00% |
| pronoun | 26 | 31% | 23% | 46% | 0% | 0% | 0% | 0% | 0% | 82.78% | 92.54% | 100.00% |
| numeral | – | – | – | – | – | – | – | – | – | – | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 79.74% (20505), comparative 80.61% (330), superlative 80.06% (331), adverb 81.28% (438)
- verb: present 76.56% (16694), present_imperative 76.30% (4189), imperfect 70.61% (5056), future 63.71% (8052), aorist 65.02% (13383), aorist_imperative 65.74% (3348), perfect 61.45% (9888), perfect_imperative 62.58% (2472), pluperfect 53.85% (2080), future_perfect 64.71% (272), infinitive 67.60% (2167), participle 68.31% (2165)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 5 / 5 | 3 | 2162 / 1106 |
| proper_noun | 2 / 2 | 1 | 638 / 476 |
| adjective | 3 / 3 | 2 | 3507 / 2600 |
| verb | 9 / 7 | 3 | 39736 / 33825 |
| pronoun | 1 / 0 | 0 | 342 / 304 |
| numeral | 0 / 0 | 0 | 22 / 10 |

- noun: only the shipped grammar's: `[γ|ρῠ]+κ → +γ`, `[ῑ|ῡ|ἰ]+τ → +ν`. Only the scored grammar's: `γ+κ → γ+γ`, `[ῑ|ἰ]+τ → +ν`.
- proper_noun: only the shipped grammar's: `[τῐ|λῐ|νῐ|σῐ]+τ → +δ`. Only the scored grammar's: `[τῐ|νῐ]+τ → +δ`.
- adjective: only the shipped grammar's: `[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|ργ|υρ|ων|δν|ωρ|δρ|κρ|ρτ|σσ|υλ|λλ|ῡμ|ην|θρ|ιρ|μν|ντ|πν|τρ|υτ|ωπ|ημ|ιμ|γγ|πρ|υκ|ῡσ|λμ|νδ|ρμ|ρφ|ωγ|ωλ|ᾱτ|ῡλ|ῡχ|ιτ|κλ|κν|μβ|πλ|υθ|υχ|χν|χρ|ᾱν|ῑμ|ῑν|ῡρ|ῳ]+ωτ → +οτ`. Only the scored grammar's: `[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|υρ|ργ|ων|δν|κρ|δρ|ρτ|σσ|λλ|μν|υλ|ωρ|ην|ντ|πν|ωπ|θρ|ιρ|πρ|υτ|ῡμ|ημ|ιμ|νδ|ρμ|τρ|υκ|ῡχ|γγ|κν|μβ|πλ|χν|ωλ|ᾱν|ᾱτ|ῑμ|ῑν]+ωτ → +οτ`.
- verb: only the shipped grammar's: `ἐ‹αι → αι, αἰ → ᾐ, αἱ → ᾑ, αὐ → ηὐ, γῡ → ἐγυ, ει → ει, ευ → ηυ, εἰ → εἰ, εὐ → ηὐ, εὑ → εὑ, η → η, λῠ → ἐλυ, ο → ω, οἰ → ᾠ, χυ → ἐκχυ, ἀ → ἠ, ἁ → ἡ, ἐ → ἠ, ἑ → εἱ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὐ → εὐ, ὑ → ὑ, ὠ → ὠ, ᾀ → ᾐ, ᾰ → η, ῐ → ῑ, ῠ → ῡ, ῥ → ἐρρ (α → η, αυ → ηυ, αϊ → ῃ, αϋ → ηυ, ε → η, εϊ → ει, εϋ → ηυ, ι → ι, οι → ῳ, οϊ → ῳ, υ → ευ, ω → ω, ϊ → ι, ϋ → ευ, ᾳ → ῃ)`, `%ε‹αἰ → ᾐ, αἱ → ᾑ, αὐ → ηὐ, γν → ἐγν, γῡ → γεγυ, εἰ → εἰ, εὐ → εὐ, εὑ → ευ, ζ → ἐζ, η → η, θ → τεθ, κτ → ἐκτ, λῠ → λελυ, λῡ → λελυ, ξ → ἐξ, ο → ω, οἰ → ᾠ, σκ → ἐσκ, σπ → ἐσπ, σχ → ἐσχ, τυ → τυ, φ → πεφ, χ → κεχ, ψ → ἐψ, ω → δεδιω, ἀ → ἠ, ἁ → ἡ, ἐ → ἠ, ἑ → ἑ, ἑο → ἑω, ἑψ → ἡψ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὑ → ὑ, ὠ → ὠ, ῐ → ῑ, ῠ → ῡ, ῥ → ἐρρ (α → η, αι → ῃ, αυ → ηυ, αϊ → ῃ, αϋ → ηυ, ε → η, ει → ει, εο → εω, ευ → ευ, εψ → ηψ, εϊ → ει, εϋ → ευ, ι → ι, οι → ῳ, οϊ → ῳ, υ → υ, ϊ → ι, ϋ → υ)`, `ἐ%ε‹αἰ → ᾐ, αἱ → ᾑ, αὐ → ηὐ, εἰ → εἰ, εὐ → εὐ, εὑ → ηυ, ζ → ἐζ, η → η, θ → ἐτεθ, λῠ → ἐλελυ, ξ → ἐξ, ο → ω, οἰ → ᾠ, σκ → ἐσκ, σπ → ἐσπ, φ → ἐπεφ, χ → ἐκεχ, ψ → ἐψ, ἀ → ἠ, ἐ → ει, ἐγ → ἐἐγκε, ἐθ → εἰθ, ἐλ → ἐνελε, ἐμ → ἐμημ, ἐχ → ἐσχ, ἑο → ἑω, ἠ → ἠ, ἡ → ἡ, ἱ → ἱ, ὀ → ὀ, ὀρ → ὠρωρ, ὁ → ὡ, ὑ → ὑ, ὠ → ὠ, ῐ → ῑ, ῠ → ῡ, ῥ → ἐρρ (α → η, αι → ῃ, αυ → ηυ, αϊ → ῃ, αϋ → ηυ, ε → ει, εγ → εεγκε, εθ → ειθ, ει → ει, ελ → ενελε, εμ → εμημ, εο → εω, ευ → ευ, εχ → εσχ, εϊ → ει, εϋ → ευ, ι → ι, οι → ῳ, ορ → ωρωρ, οϊ → ῳ, υ → υ, ω → ω, ϊ → ι, ϋ → υ)`, `copy of θ → τ`, `ζ+σ → +σ`, `ζ+θ → +σθ`. Only the scored grammar's: `ἐ‹αἰ → ᾐ, αἱ → ᾑ, αὐ → ηὐ, ει → ει, εἰ → εἰ, εὐ → ηὐ, εὑ → εὑ, η → η, ο → ω, οι → ῳ, οἰ → ᾠ, χυ → ἐκχυ, ἀ → ἠ, ἁ → ἡ, ἐλ → ἠλ, ἐμ → ἠμ, ἐπ → ἠπ, ἐρ → ἠρ, ἑ → εἱ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὐ → εὐ, ὑ → ὑ, ὠ → ἐω, ᾀ → ᾐ, ᾰ → η, ᾱ → η, ῐ → ῑ, ῠ → ῠ, ῥ → ἐρρ (α → η, αι → ῃ, αυ → ηυ, αϊ → ῃ, αϋ → ηυ, ε → ει, ελ → ηλ, εμ → ημ, επ → ηπ, ερ → ηρ, ευ → ηυ, εϊ → ει, εϋ → ηυ, ι → ι, οϊ → ῳ, υ → ευ, ω → εω, ϊ → ι, ϋ → ευ, ᾳ → ῃ)`, `%ε‹αἰ → ᾐ, αἱ → ᾑ, αὐ → ηὐ, γν → ἐγν, εἰ → εἰ, εὐ → εὐ, ζ → ἐζ, η → η, θ → τεθ, λυ → λελῠ, λῠ → λελυ, λῡ → λελυ, ξ → ἐξ, ο → ω, σκ → ἐσκ, σπ → ἐσπ, στ → ἐστ, σχ → ἐσχ, τυ → τυ, φ → πεφ, χ → κεχ, ψ → ἐψ, ἀ → ἠ, ἁ → ἡ, ἐ → ἠ, ἑ → ἑ, ἑο → ἑω, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὑ → ὑ, ὠ → ἐω, ᾰ → η, ῐ → ῑ, ῥ → ἐρρ (α → η, αι → ῃ, αυ → ηυ, αϊ → ῃ, αϋ → ηυ, ε → η, ει → ει, εο → εω, ευ → ευ, εϊ → ει, εϋ → ευ, ι → ι, υ → υ, ω → εω, ϊ → ι, ϋ → υ)`, `ἐ%ε‹αἰ → ᾐ, αἱ → ᾑ, αὐ → ηὐ, εἰ → εἰ, εὐ → εὐ, ζ → ἐζ, η → η, θ → ἐτεθ, λυ → ἐλελῠ, λῠ → ἐλελυ, μα → μεμα, ξ → ἐξ, ο → ω, σκ → ἐσκ, σπ → ἐσπ, στ → ἐστ, σχ → ἐσχ, φ → ἐπεφ, χ → ἐκεχ, ψ → ἐψ, ἀ → ἠ, ἐ → ἠ, ἑο → ἑω, ἡ → ἡ, ἱ → ἱ, ὀ → ὀ, ὁ → ὡ, ὑ → ὑ, ὠ → ἐω, ῐ → ῑ, ῥ → ἐρρ (α → η, αι → ῃ, αυ → ηυ, αϊ → ῃ, αϋ → ηυ, ε → η, ει → ει, εο → εω, ευ → ευ, εϊ → ει, εϋ → ευ, ι → ι, υ → υ, ω → εω, ϊ → ι, ϋ → υ)`, `πε‹αὐ → ηὐ, θ → τεθ, μ → μεμ, ἀ → ἠ, ἑ → ἡ, ὀ → ὠ (α → η, αυ → ηυ, αϋ → ηυ, ε → η, ο → ω)`.
- pronoun: only the shipped grammar's: `Η → ᾱ after ε, ι, ἱ; η after ο, υ, none (the nearest of ε, ι, ο, υ, ἱ before it, as written)`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 5591 | 311204 |
| proper_noun | 3829 | 199321 |
| adjective | 5442 | 418367 |
| verb | 22305 | 2300300 |
| pronoun | 1406 | 61335 |
| numeral | 930 | 36169 |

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
