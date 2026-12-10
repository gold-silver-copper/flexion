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
| noun | 8152 | 86 | 4 | 316 | 979 | 2182 | 87 |
| proper_noun | 3830 | 70 | 4 | 208 | 557 | 690 | 30 |
| adjective | 4717 | 46 | 3 | 319 | 895 | 3583 | 101 |
| verb | 2673 | 277 | 27 | 280 | 1422 | 24638 | 628 |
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
| noun | 813 | 11541 | **76.25%** (73.3–79.0) | 91.03% | 93.30% | 64.45% | 0.052 | 4.130 | 90.84% | 96.67% | 95.33 (813) / 95.92 (813) / 96.30 (813) | 76.70% | 76.25% (11541) |  | 50.68% (0.00%) | +27.03 (+23.43…+30.73) | 76.28% | 99.78% | 85.07% / 74.42% | 80.61% (588) | 76.09% (788) / 100.00% (3) / 78.46% (22) |  | 9.05% |
| proper_noun | 384 | 2019 | **61.81%** (56.5–66.8) | 80.93% | 84.35% | 58.59% | 0.080 | 8.418 | 90.60% | 94.62% | 94.84 (382) / 96.80 (382) / 96.92 (382) | 62.41% | 61.81% (2019) |  | 48.19% (0.00%) | +15.11 (+8.29…+22.06) | 61.86% | 100.00% | 65.91% / 61.53% | 67.42% (221) | 62.24% (376) / – / 43.48% (8) |  | 5.40% |
| adjective | 475 | 22216 | **80.60%** (77.3–83.9) | 94.10% | 94.67% | 69.47% | 0.064 | 3.628 | 94.19% | 98.40% | 96.39 (475) / 96.70 (475) / 97.93 (475) |  | 80.61% (22212) | 50.00% (4) | 52.14% (0.00%) | +28.93 (+24.51…+33.57) | 80.80% | 99.94% | 86.82% / 79.66% | 84.05% (301) | 81.86% (349) / 77.46% (116) / 72.16% (10) |  | 2.93% |
| verb | 259 | 69724 | **68.18%** (63.6–72.7) | 80.47% | 84.38% | 28.19% | 0.073 | 10.344 | 76.54% | 82.50% | 79.35 (259) / 79.55 (259) / 79.99 (259) |  | 68.33% (69536) | 12.77% (188) | 45.99% (0.00%) | +22.95 (+16.95…+28.95) | 68.54% | 99.96% | 74.38% / 65.40% | 82.10% (162) | 68.69% (246) / 54.86% (3) / 55.87% (10) | 56.54% (4896) | 44.00% |
| pronoun | 11 | 367 | **reproduced 2060 of 2221**; a new word 45.25% (70 words, by tenth) | 44.14% | 44.14% | 9.09% | 0.226 | 12.669 | 40.16% |  | 41.69 (11) / 41.86 (11) / 42.04 (11) |  | 42.41% (349) | 0.00% (18) | 40.05% (11.11%) | +8.72 (-5.23…+30.89) | 40.33% | 99.46% | 0.00% / 40.33% | 100.00% (1) | 37.37% (8) / 88.89% (1) / 0.00% (2) |  | 51.72% |
| numeral | 2 | 30 | **reproduced 301 of 301**; a new word 66.78% (19 words, by tenth) | 100.00% | 100.00% | 100.00% | 0.061 | 0.091 | 100.00% |  | 100.00 (2) / 100.00 (2) / 100.00 (2) |  | 100.00% (30) |  | 100.00% (0.00%) | +0.00 (+0.00…+0.00) | 100.00% | 100.00% | 0.00% / 100.00% |  | 100.00% (2) / – / – |  | 21.05% |

*Compatible with stated length*: the dictionary marks a vowel's length both ways,
long and short, so a vowel it writes with neither has its length unstated where the
word's table leaves that vowel bare in every form, and stated where the table marks it
elsewhere (a circumflex marks it long). An answer that is the dictionary's form but for a
length mark on a vowel the form leaves bare is compatible with it where the table never
states that vowel's length otherwise. A second score, for the grammar and the floor alike,
beside top-1, which stays the score: the forms it adds are not more forms right.

| | top-1 | compatible with stated length | floor | floor, compatible | against the floor, compatible |
|---|---:|---:|---:|---:|---:|
| noun | 76.25% | 82.61% | 50.68% | 54.74% | +29.37 (+26.05…+32.79) |
| proper_noun | 61.81% | 80.53% | 48.19% | 58.59% | +23.63 (+17.81…+29.44) |
| adjective | 80.60% | 87.73% | 52.14% | 57.27% | +30.95 (+26.46…+35.35) |
| verb | 68.18% | 74.84% | 45.99% | 47.66% | +27.95 (+22.60…+33.31) |
| pronoun | 40.33% | 40.33% | 40.05% | 40.05% | +8.72 (-5.23…+30.89) |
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
| noun | 2741 | 22% | 63% | 6% | 1% | 7% | 0% | 1% | 0% | 76.25% | 99.34% | 100.00% |
| proper_noun | 771 | 11% | 80% | 4% | 1% | 4% | 0% | 0% | 0% | 61.81% | 99.36% | 100.00% |
| adjective | 4310 | 19% | 70% | 2% | 1% | 6% | 1% | 0% | 0% | 81.77% | 99.51% | 100.00% |
| verb | 22184 | 18% | 45% | 2% | 20% | 14% | 1% | 0% | 0% | 66.58% | 98.76% | 100.00% |
| pronoun | 219 | 6% | 0% | 14% | 1% | 78% | 0% | 0% | 0% | 40.33% | 92.75% | 100.00% |
| numeral | 0 | – | – | – | – | – | – | – | – | 100.00% | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 80.52% (21096), comparative 82.49% (337), superlative 82.30% (339), adverb 81.76% (444)
- verb: present 78.57% (16538), present_imperative 78.61% (4152), imperfect 67.92% (5007), future 65.73% (7920), aorist 66.57% (12909), aorist_imperative 67.10% (3228), perfect 57.14% (10608), perfect_imperative 58.45% (2652), pluperfect 54.83% (2152), future_perfect 66.67% (240), infinitive 68.60% (2159), participle 68.74% (2159)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 4 / 4 | 2 | 2182 / 1541 |
| proper_noun | 4 / 2 | 1 | 690 / 433 |
| adjective | 3 / 3 | 2 | 3583 / 1935 |
| verb | 27 / 22 | 12 | 24638 / 25031 |
| pronoun | 1 / 0 | 0 | 402 / 311 |
| numeral | 0 / 0 | 0 | 22 / 16 |

- noun: only the shipped grammar's: `[ῑ|ῡ|ἰ]+τ → +ν`, `[ε|ᾰ]+ν → +ς after a vowel earlier in the stem`. Only the scored grammar's: `ων+ες → +ονες`, `[ῑ|ἰ]+τ → +ν`.
- proper_noun: only the shipped grammar's: `Ε → ε after α, ε, η, ο, σ, ἀ, ἑ, ῐ, none; ῠ after ἁ, ἐ, ὀ (the nearest of α, ε, η, ο, σ, ἀ, ἁ, ἐ, ἑ, ὀ, ῐ before it, as written)`, `[τῐ|λῐ|νῐ|σῐ]+τ → +δ`, `[ρ|π|ν|λ|χ|φ|θ|δ|γ]+ῠ → +ε after [ξ|ρ|ὀ|ᾰ|ῠ][γ|ν|ρ|ω|ῠ]`. Only the scored grammar's: `[τῐ|νῐ]+τ → +δ`.
- adjective: only the shipped grammar's: `[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|ων|ργ|υρ|δν|ωρ|δρ|κρ|υλ|λλ|ρτ|σσ|υτ|ωπ|ῡμ|ημ|ην|θρ|ιρ|μν|ντ|πν|τρ|ιμ|γγ|πρ|ρφ|υκ|ωγ|ῡσ|ιτ|λμ|μβ|νδ|ρμ|χν|ωλ|ᾱτ|ῡλ|ῡχ|βρ|κλ|κν|πλ|ρρ|υθ|υχ|χρ|ᾱν|ῑμ|ῑν|ῡρ|ῳ]+ωτ → +οτ`. Only the scored grammar's: `[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|υρ|ων|δν|κρ|ργ|λλ|ρτ|υλ|ωρ|δρ|πν|σσ|ωπ|ημ|μν|ην|θρ|ιμ|ιρ|ντ|τρ|υτ|ῡμ|πρ|ρφ|ῡσ|ῡχ|γγ|ιτ|κν|μβ|νδ|πλ|ρμ|υθ|χν|χρ|ωλ|ᾱν|ᾱτ|ῑμ|ῑν|ῳ]+ωτ → +οτ`.
- verb: only the shipped grammar's: `ἐ‹α → η, αἰ → ᾐ, αἱ → ᾑ, γῡ → ἐγυ, ε → ε, εὐ → ηὐ, κι → ἐκῐ, λῠ → ἐλυ, ο → ο, οἰ → ᾠ, υ → υ, χυ → ἐκχυ, ἀ → ἠ, ἁ → ἡ, ἐθ → εἰθ, ἐκ → ἐξε, ἐμ → ἐνε, ἐξ → ἐξ, ἐπ → ἐπ, ἐφ → ἐφ, ἐχ → εἰχ, ἑ → εἱ, ἑρ → εἰρ, ἑψ → ἡψ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὐ → εὐ, ὑ → ὑ, ὠ → ὠ, ὠθ → ἐωθ, ὠν → ἐων, ᾀ → ᾐ, ᾱ → ἀε, ῐ → ῑ, ῥ → ἐρρ (αι → ῃ, αϊ → ῃ, εθ → ειθ, εκ → εξε, εμ → ενε, εξ → εξ, επ → επ, ερ → εἰρ, ευ → ηυ, εφ → εφ, εχ → ειχ, εψ → ηψ, εϋ → ηυ, η → η, ι → ι, οι → ῳ, οϊ → ῳ, ω → ω, ωθ → εωθ, ων → εων, ϊ → ι, ϋ → ευ, ᾳ → ῃ)`, `%ε‹ἀ → ἠ (α → η)`, `ἐ%ε‹ἀ → ἠ, ἀν → ἀν, ἀτ → ητ (α → η, αν → αν, ατ → ητ)`, `ζ+σ → +σ`, `%ε‹ἐ → ἠ, ἐθ → εἰθ, ἐκ → ἐκδε, ἐμ → ἐμημ, ἐν → ἐνδε, ἐξ → ἐξ, ἐχ → ἐσχ (ε → η, εθ → ειθ, εκ → εκδε, εμ → εμημ, εν → ενδε, εξ → εξ, εχ → εσχ)`, `ζ+θ → +σθ`, `%ε‹ὑ → ὑ (υ → υ, ϋ → υ)`, `%ε‹ζ → ἐζ`, `ἐ%ε‹ἐ → ἐ, ἐθ → εἰθ, ἐλ → ἐνελε, ἐμ → ἐμημ, ἐν → ἐἐν, ἐχ → ἐσχ (ε → ε, εθ → ειθ, ελ → ενελε, εμ → εμημ, εν → εεν, εχ → εσχ)`, `ν+σ → ν+`, `ἐ%ε‹ζ → ἐζ`, `%ε‹α → η, αἰ → ᾐ, αἱ → ᾑ (αι → ῃ, αϊ → ῃ)`, `ἐ%ε‹α → η, αἰ → ᾐ, αἱ → ᾑ (αι → ῃ, αϊ → ῃ)`, `ἐ%ε‹ὑ → ὑ (υ → υ, ϋ → υ)`, `γ+σ → +ξ`. Only the scored grammar's: `ἐ‹α → η, αἰ → ᾐ, αἱ → ᾑ, ε → ε, εὐ → ηὐ, λῠ → ἐλυ, οἰ → ᾠ, συ → σῠνε, υ → υ, χυ → ἐκχυ, ϊ → ϊ, ἀ → ἠ, ἀφ → ἀφ, ἀᾰ → ἠ, ἁ → ἡ, ἐθ → εἰθ, ἐκ → ἐξε, ἐμ → ἐνε, ἐξ → ἐξ, ἐπ → ἐπ, ἐσ → ἐσε, ἐφ → ἐφ, ἐχ → εἰχ, ἑ → εἱ, ἑψ → ἡψ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὑ → ὑ, ὠ → ὠ, ὠθ → ἐωθ, ὠν → ἐων, ᾀ → ᾐ, ᾰ → η, ᾰγ → ἠγ, ῐ → ῑ, ῥ → ἐρρ, ῥῠ → ἐρρυ (αα → η, αγ → ἠγ, αι → ῃ, αφ → αφ, αᾰ → η, αᾱ → η, αῑ → ῃ, εθ → ειθ, εκ → εξε, εμ → ενε, εξ → εξ, επ → επ, εσ → εσε, ευ → ηυ, εφ → εφ, εχ → ειχ, εψ → ηψ, εῡ → ηυ, η → η, ι → ι, ο → ω, οι → ῳ, οῑ → ῳ, ω → ω, ωθ → εωθ, ων → εων, ἀα → ἠ, ἀᾱ → ἠ, ᾱ → η, ᾱα → η, ᾱγ → ἠγ, ᾱφ → αφ, ᾱᾰ → η, ᾱᾱ → η, ᾳ → ῃ, ῑ → ι, ῡ → υ)`, `%ε‹ἀ → ἠ (α → η, ᾱ → η)`, `ἐ%ε‹ἀ → ἠ (α → η, ᾱ → η)`, `%ε‹ἐ → ἠ, ἐθ → εἰθ, ἐκ → ἐκδε, ἐμ → ἐμπε, ἐν → ἐἐν, ἐξ → ἐξ, ἐσ → ἐσγε, ἐχ → ἐσχ (ε → η, εθ → ειθ, εκ → εκδε, εμ → εμπε, εν → εεν, εξ → εξ, εσ → εσγε, εχ → εσχ)`, `ὀ‹δ → ὁδ, π → ὁπ, ἰ → οἰ (ι → οι, ῑ → οι)`, `ὠ‹δ → ὡδ, π → ὡπ, ἰ → ᾠ (ι → ῳ, ῑ → ῳ)`, `ἐ%ε‹ἐ → ἐ, ἐθ → εἰθ, ἐλ → ἐνελε, ἐν → ἐἐν, ἐσ → ἐσεγε, ἐχ → ἐσχ (ε → ε, εθ → ειθ, ελ → ενελε, εν → εεν, εσ → εσεγε, εχ → εσχ)`, `%ε‹ὁ → ὡ (ο → ω)`, `θ+σ → +σ`, `[φ|χ|ν]+ντ → +ᾰτ`.
- pronoun: only the shipped grammar's: `Η → ᾱ after ε, ι, ἱ; η after ο, υ, ὁ, none (the nearest of ε, ι, ο, υ, ἱ, ὁ before it, as written)`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 6164 | 338139 |
| proper_noun | 4089 | 213795 |
| adjective | 4408 | 256069 |
| verb | 27999 | 2173300 |
| pronoun | 1427 | 62685 |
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
