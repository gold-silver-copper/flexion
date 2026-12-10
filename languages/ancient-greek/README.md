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
| noun | 769 | 10930 | **76.06%** (73.3–78.8) | 91.04% | 93.39% | 64.24% | 0.057 | 4.128 | 91.11% | 96.69% | 95.36 (769) / 95.95 (769) / 96.34 (769) | 76.47% | 76.06% (10930) |  | 50.59% (0.00%) | +26.93 (+22.95…+30.82) | 76.08% | 99.77% | 83.50% / 74.51% | 80.22% (556) | 75.81% (746) / 100.00% (2) / 82.43% (21) |  | 9.28% |
| proper_noun | 362 | 1915 | **62.61%** (57.5–67.9) | 81.67% | 83.97% | 58.84% | 0.077 | 8.374 | 91.15% | 95.13% | 94.87 (360) / 96.85 (360) / 96.96 (360) | 63.13% | 62.61% (1915) |  | 48.51% (0.00%) | +15.77 (+8.78…+22.76) | 62.77% | 100.00% | 65.91% / 62.37% | 68.42% (209) | 63.08% (354) / – / 43.48% (8) |  | 5.07% |
| adjective | 448 | 20971 | **80.40%** (76.9–83.9) | 94.12% | 94.73% | 69.20% | 0.052 | 3.619 | 94.13% | 98.48% | 96.47 (448) / 96.73 (448) / 97.98 (448) |  | 80.41% (20967) | 50.00% (4) | 51.00% (0.00%) | +29.75 (+25.04…+34.44) | 80.61% | 99.93% | 87.87% / 79.47% | 83.62% (287) | 81.66% (327) / 77.37% (111) / 72.16% (10) |  | 2.74% |
| verb | 250 | 67452 | **66.09%** (61.2–70.7) | 79.66% | 82.79% | 27.20% | 0.047 | 11.325 | 74.60% | 82.06% | 78.43 (250) / 78.31 (250) / 79.23 (250) |  | 66.17% (67312) | 28.57% (140) | 46.08% (0.00%) | +20.77 (+14.79…+26.43) | 66.37% | 99.95% | 71.23% / 63.96% | 80.65% (155) | 66.29% (238) / 50.69% (3) / 61.17% (9) | 53.04% (4736) | 44.57% |
| pronoun | 11 | 367 | **reproduced 1998 of 2159**; a new word 44.14% (68 words, by tenth) | 44.14% | 44.14% | 9.09% | 0.343 | 12.639 | 40.16% |  | 41.69 (11) / 41.86 (11) / 42.04 (11) |  | 42.41% (349) | 0.00% (18) | 40.05% (11.11%) | +8.72 (-5.23…+30.89) | 40.33% | 99.46% | 0.00% / 40.33% | 100.00% (1) | 37.37% (8) / 88.89% (1) / 0.00% (2) |  | 51.79% |
| numeral | 2 | 30 | **reproduced 286 of 286**; a new word 65.03% (18 words, by tenth) | 100.00% | 100.00% | 100.00% | 0.064 | 0.097 | 100.00% |  | 100.00 (2) / 100.00 (2) / 100.00 (2) |  | 100.00% (30) |  | 100.00% (0.00%) | +0.00 (+0.00…+0.00) | 100.00% | 100.00% | 0.00% / 100.00% |  | 100.00% (2) / – / – |  | 22.22% |

*Compatible with stated length*: the dictionary marks a vowel's length both ways,
long and short, so a vowel it writes with neither has its length unstated where the
word's table leaves that vowel bare in every form, and stated where the table marks it
elsewhere (a circumflex marks it long). An answer that is the dictionary's form but for a
length mark on a vowel the form leaves bare is compatible with it where the table never
states that vowel's length otherwise. A second score, for the grammar and the floor alike,
beside top-1, which stays the score: the forms it adds are not more forms right.

| | top-1 | compatible with stated length | floor | floor, compatible | against the floor, compatible |
|---|---:|---:|---:|---:|---:|
| noun | 76.06% | 82.35% | 50.59% | 54.47% | +29.39 (+25.69…+33.09) |
| proper_noun | 62.61% | 81.25% | 48.51% | 59.27% | +23.86 (+17.98…+29.30) |
| adjective | 80.40% | 87.52% | 51.00% | 55.84% | +32.03 (+27.44…+36.42) |
| verb | 66.09% | 72.91% | 46.08% | 47.69% | +25.99 (+20.62…+31.18) |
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
| noun | 2617 | 21% | 64% | 6% | 1% | 6% | 0% | 1% | 0% | 76.06% | 99.24% | 100.00% |
| proper_noun | 716 | 9% | 81% | 4% | 2% | 4% | 0% | 0% | 0% | 62.61% | 99.28% | 100.00% |
| adjective | 4110 | 19% | 70% | 2% | 1% | 6% | 1% | 0% | 0% | 81.70% | 99.51% | 100.00% |
| verb | 22874 | 18% | 43% | 2% | 20% | 16% | 1% | 0% | 0% | 63.44% | 98.77% | 100.00% |
| pronoun | 219 | 6% | 0% | 14% | 1% | 78% | 0% | 0% | 0% | 40.33% | 92.54% | 100.00% |
| numeral | 0 | – | – | – | – | – | – | – | – | 100.00% | 100.00% | 100.00% |

*By block*, each group of cells' top-1 and held-out forms:

- adjective: adjective 80.31% (19919), comparative 82.28% (316), superlative 82.33% (317), adverb 81.86% (419)
- verb: present 77.31% (16010), present_imperative 77.09% (4020), imperfect 67.26% (4823), future 64.87% (7680), aorist 64.10% (12525), aorist_imperative 64.56% (3132), perfect 53.43% (10224), perfect_imperative 54.77% (2556), pluperfect 50.86% (2096), future_perfect 53.85% (208), infinitive 66.40% (2089), participle 66.83% (2089)

## The shipped grammar and the scored one

The grammar shipped is learned from every word; the one scored above from all but the
test and calibration tenths. Their sound laws (each with its tier) and irregular forms,
side by side; a law one has and the other doesn't is listed below the table.

| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |
|---|---:|---:|---:|
| noun | 5 / 4 | 3 | 2168 / 1519 |
| proper_noun | 2 / 2 | 1 | 640 / 393 |
| adjective | 3 / 3 | 2 | 3514 / 1855 |
| verb | 20 / 13 | 5 | 23668 / 23705 |
| pronoun | 1 / 0 | 0 | 342 / 310 |
| numeral | 0 / 0 | 0 | 22 / 16 |

- noun: only the shipped grammar's: `[ῑ|ῡ|ἰ]+τ → +ν`, `[ε|ᾰ]+ν → +ς after a vowel earlier in the stem`. Only the scored grammar's: `[ῑ|ἰ]+τ → +ν`.
- proper_noun: only the shipped grammar's: `[τῐ|λῐ|νῐ|σῐ]+τ → +δ`. Only the scored grammar's: `[τῐ|νῐ]+τ → +δ`.
- adjective: only the shipped grammar's: `[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|ργ|υρ|ων|δν|ωρ|δρ|κρ|ρτ|σσ|υλ|λλ|ῡμ|ην|θρ|ιρ|μν|ντ|πν|τρ|υτ|ωπ|ημ|ιμ|γγ|πρ|υκ|ῡσ|λμ|νδ|ρμ|ρφ|ωγ|ωλ|ᾱτ|ῡλ|ῡχ|ιτ|κλ|κν|μβ|πλ|υθ|υχ|χν|χρ|ᾱν|ῑμ|ῑν|ῡρ|ῳ]+ωτ → +οτ`. Only the scored grammar's: `[ι|κτ|ητ|ικ|πτ|ηρ|ιν|ωτ|ηλ|υρ|δν|ων|ργ|κρ|ρτ|ωρ|δρ|λλ|πν|σσ|υλ|μν|ωπ|ημ|ην|θρ|ιμ|ιρ|ντ|τρ|υτ|ῡμ|πρ|ῡσ|ῡχ|γγ|κν|μβ|νδ|πλ|ρμ|ρφ|υθ|χν|χρ|ωλ|ᾱν|ᾱτ|ῑμ|ῑν|ῳ]+ωτ → +οτ`.
- verb: only the shipped grammar's: `ἐ‹α → η, αἰ → ᾐ, αἱ → ᾑ, γῡ → ἐγυ, ε → ε, εὐ → ηὐ, κι → ἐκῐ, λῠ → ἐλυ, ο → ο, οφ → ωφ, οἰ → ᾠ, υ → υ, χυ → ἐκχυ, ἀ → ἠ, ἁ → ἡ, ἐθ → εἰθ, ἐκ → ἐξε, ἐμ → ἐνε, ἐξ → ἐξ, ἐπ → ἐπ, ἐφ → ἐφ, ἐχ → εἰχ, ἑ → εἱ, ἑρ → εἰρ, ἑψ → ἡψ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὐ → εὐ, ὑ → ὑ, ὠ → ὠ, ὠθ → ἐωθ, ὠν → ἐων, ᾀ → ᾐ, ᾰ → η, ῐ → ῑ, ῥ → ἐρρ (αι → ῃ, αϊ → ῃ, εθ → ειθ, εκ → εξε, εμ → ενε, εξ → εξ, επ → επ, ερ → εἰρ, ευ → ηυ, εφ → εφ, εχ → ειχ, εψ → ηψ, εϋ → ηυ, η → η, ι → ι, οι → ῳ, οϊ → ῳ, ω → ω, ωθ → εωθ, ων → εων, ϊ → ι, ϋ → ευ, ᾳ → ῃ)`, `%ε‹ἀ → ἠ (α → η)`, `ἐ%ε‹ἀ → ἠ, ἀν → ἀν, ἀτ → ητ (α → η, αν → αν, ατ → ητ)`, `ζ+σ → +σ`, `%ε‹ἐ → ἠ, ἐθ → εἰθ, ἐκ → ἐκδε, ἐμ → ἐμημ, ἐν → ἐνδε, ἐξ → ἐξ, ἐχ → ἐσχ (ε → η, εθ → ειθ, εκ → εκδε, εμ → εμημ, εν → ενδε, εξ → εξ, εχ → εσχ)`, `%ε‹ὀ → ὠ, ὀλ → ὀλ (ο → ω, ολ → ολ)`, `ζ+θ → +σθ`, `κ+σ → +ξ`, `%ε‹ζ → ἐζ`, `ἐ%ε‹ἐ → ἐ, ἐθ → εἰθ, ἐλ → ἐνελε, ἐμ → ἐμημ, ἐχ → ἐσχ (ε → ε, εθ → ειθ, ελ → ενελε, εμ → εμημ, εχ → εσχ)`, `ν+σ → ν+`, `%ε‹α → η, αἰ → ᾐ, αἱ → ᾑ (αι → ῃ, αϊ → ῃ)`, `ἐ%ε‹α → η, αἰ → ᾐ, αἱ → ᾑ (αι → ῃ, αϊ → ῃ)`, `ἐ%ε‹ζ → ἐζ`, `γ+σ → +ξ`. Only the scored grammar's: `ἐ‹α → η, αἰ → ᾐ, αἱ → ᾑ, ε → ε, εὐ → ηὐ, λῠ → ἐλυ, οἰ → ᾠ, συ → σῠνε, υ → υ, χυ → ἐκχυ, ϊ → ϊ, ἀ → ἠ, ἀπ → ἀπ, ἀφ → ἀφ, ἀᾰ → ἠ, ἁ → ἡ, ἐθ → εἰθ, ἐκ → ἐξε, ἐμ → ἐνε, ἐξ → ἐξ, ἐπ → ἐπ, ἐσ → ἐσε, ἐφ → ἐφ, ἐχ → εἰχ, ἑ → εἱ, ἑψ → ἡψ, ἠ → ἠ, ἡ → ἡ, ἰ → ἰ, ἱ → ἱ, ὀ → ὠ, ὁ → ὡ, ὑ → ὑ, ὠ → ὠ, ὠθ → ἐωθ, ὠν → ἐων, ᾀ → ᾐ, ᾰ → η, ῐ → ῑ, ῥ → ἐρρ (αα → η, αι → ῃ, απ → απ, αφ → αφ, αᾰ → η, αᾱ → η, αῑ → ῃ, εθ → ειθ, εκ → εξε, εμ → ενε, εξ → εξ, επ → επ, εσ → εσε, ευ → ηυ, εφ → εφ, εχ → ειχ, εψ → ηψ, εῡ → ηυ, η → η, ι → ι, ο → ω, οι → ῳ, οῑ → ῳ, ω → ω, ωθ → εωθ, ων → εων, ἀα → ἠ, ἀᾱ → ἠ, ᾱ → η, ᾱα → η, ᾱπ → απ, ᾱφ → αφ, ᾱᾰ → η, ᾱᾱ → η, ᾳ → ῃ, ῑ → ι, ῡ → υ)`, `%ε‹ἀ → ἠ (α → η, ᾱ → η)`, `ἐ%ε‹ἀ → ἠ (α → η, ᾱ → η)`, `%ε‹ἐ → ἠ, ἐθ → εἰθ, ἐκ → ἐκδε, ἐμ → ἐμπε, ἐν → ἐἐν, ἐξ → ἐξ, ἐσ → ἐσγε, ἐχ → ἐσχ (ε → η, εθ → ειθ, εκ → εκδε, εμ → εμπε, εν → εεν, εξ → εξ, εσ → εσγε, εχ → εσχ)`, `ἐ%ε‹ἐ → ἐ, ἐθ → εἰθ, ἐλ → ἐνελε, ἐν → ἐἐν, ἐσ → ἐσεγε, ἐχ → ἐσχ (ε → ε, εθ → ειθ, ελ → ενελε, εν → εεν, εσ → εσεγε, εχ → εσχ)`, `θ+σ → +σ`, `%ε‹α → η, αἰ → ᾐ, αἱ → ᾑ (αι → ῃ, αῑ → ῃ)`, `[φ|χ|ν]+ντ → +ᾰτ`.
- pronoun: only the shipped grammar's: `Η → ᾱ after ε, ι, ἱ; η after ο, υ, none (the nearest of ε, ι, ο, υ, ἱ before it, as written)`.

| | lines of grammar | bytes |
|---|---:|---:|
| noun | 5938 | 327333 |
| proper_noun | 3935 | 204041 |
| adjective | 4299 | 249233 |
| verb | 27797 | 2102023 |
| pronoun | 1407 | 61164 |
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
