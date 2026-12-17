# flexion

The runtime of the grammar crates `flexion-train` writes. A language crate *is*
its grammar, written as Rust values of the types defined here; this crate
answers from them. Nothing is computed before the first answer: the grammar
is `static` data.

What a grammar is made of:

- **Paradigms** ([`Paradigm`]): how a group of words inflects, one pattern per
  cell: `~а` is the stem and `а`; `~о~` a stem with a vowel inside it that
  other forms drop; `ge~t` a prefix and an ending. A paradigm states the
  inherent features its words share (Sanskrit `साधन` is neuter), and can be
  *like* another, stating only the cells that differ. A cell may be
  [`Form::Derived`]: its form comes from another cell's.
- **Relations** ([`Relation`]): where a cell's form comes from: another cell's
  form of the word (which one, by a feature of the word where that decides:
  the Russian accusative is the genitive of an animate noun, the nominative
  of an inanimate one), its end changed by rules read off that form's ending
  (Latin `amāvī` → `amāvistī`). A word whose forms are listed lists its
  principal parts; its other forms are told from them.
- **Choices** ([`Choice`]): which paradigm (or accent class, animacy,
  change, spelling) a word takes, read off its ending: the longest rule
  decides, each with how many of the dictionary's words follow it, and the
  words no rule gets right are listed. A rule's status ([`Status`]) says whether
  speakers extend it (Yang's Tolerance Principle) or vary.
- **Accent** ([`Accent`], [`Prosody`]): per cell, the rule that places the
  accent (on the lemma's syllable, on the ending, or as far back as the law
  allows), and the law of limitation that moves it and picks acute or
  circumflex by the syllables' length (Ancient Greek).
- **Prefixes** ([`Prefixes`]): separable ones go where the cell puts them
  (German `räuchre aus`, `ausgeräuchert`); inseparable ones stay in front and
  take off what the cell says (`verhindert`, not `vergehindert`).
- **Compounds** ([`Compound`]): a word written in parts inflects only its
  last part, or each part.
- **Sound laws** ([`sound_law::Program`]): every built form goes through
  them, marked `+` where its stem meets its ending (Russian `к+ы` → `к+и`,
  Greek `κ+σ` → `ξ`, Sanskrit `न` → `ण` after `र` along a tier).
- **Spelling**: the [`Orthography`] reads a typed word into letters and
  stress; marks a caller may leave off are restored by rules on the letters
  around them, or as the dictionary lists them, for whatever pairs the
  grammar lists in [`Orthography::folded`] (for example Latin vowel length
  `ā` → `a`; the shipped Russian grammar folds stress marks via `dropped` and
  treats `ё` as a distinct letter).
- **Irregular forms**: the forms no rule gives, listed.

[`Grammar::candidates`] returns a list of [`Candidate`]s, likeliest first.
For the winner alone, [`Grammar::best_candidate`] preserves its probability,
status and evidence, or returns `None` when there is no reading. A predicted
form can legitimately equal the lemma. [`Grammar::best`] also returns the lemma
on a gap, so use it only when that fallback is wanted.

For a subset of a complete table, use [`Grammar::table_cells`] or
[`Grammar::table_cells_top1`]. They preserve table order during derivation and
return results in request order. With cyclic dependencies an isolated query
may find a reading where the table has a gap. To distinguish an out-of-range
cell index from a real linguistic gap, use the checked variants
[`Grammar::try_candidates`], [`Grammar::try_best_candidate`],
[`Grammar::try_table_cells`], and [`Grammar::try_table_cells_top1`] (and the
matching `try_*` methods on [`Inflect`]), which return `Err(OutOfRange)`
before running inference.

The same operations work through [`Inflect`] when an application chooses a
language or part of speech at run time. Pass one piece of evidence to the
whole request. Cell numbers belong to the selected grammar.

```rust
use flexion::{Inflect, Known};

fn complete(
    grammar: &dyn Inflect,
    lemma: &str,
    given: (usize, &str),
    targets: &[usize],
) -> Vec<Option<String>> {
    let known = Known {
        forms: &[given],
        ..Known::default()
    };
    grammar.table_cells_top1(lemma, targets, &known)
}
```

The trainer calibrates probabilities on held-out headwords
([`ScoreKind::Calibrated`]). Supplying any non-empty [`Known`] produces
[`ScoreKind::Ordinal`] scores for ranking only: [`Candidate::calibrated_probability`]
returns `None`, and [`Candidate`]'s `Display` prints `(ordinal, ...)` without
`%`. Under [`Known::default()`], a candidate displays as:

```text
книги (97%, regular): like книга; 1203 of 1210 words in -га
```

What the caller knows ([`Known`]: a principal part, the word's gender or
animacy, that the lemma is spelled in full) weighs the readings: forms that
disagree drop them, and a paradigm whose words have another gender is less
likely.
