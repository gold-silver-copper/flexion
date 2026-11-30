//! Universal Dependencies bridge: maps `flexion` cell tags to UD `UPOS` and
//! `FEATS`, trains [`ContextualTagger`] from [`conllu::Sentence`] slices, and
//! evaluates Layer 5 tagging/lemmatization with and without Layer 2
//! [`Morphology`].

use crate::cells::Cells;
use crate::conllu::Sentence;
use crate::spec::{Language, PartOfSpeech};
use flexion::{ContextualTagger, Feats, Morphology, Orthography, TagSource, TrainToken, Upos};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

/// Map a `flexion` config part-of-speech name to its canonical UD [`Upos`].
pub fn part_upos(part_name: &str) -> Option<Upos> {
    match part_name {
        "noun" => Some(Upos::Noun),
        "proper_noun" => Some(Upos::Propn),
        "adjective" => Some(Upos::Adj),
        "verb" => Some(Upos::Verb),
        "pronoun" => Some(Upos::Pron),
        "adverb" => Some(Upos::Adv),
        "determiner" => Some(Upos::Det),
        "numeral" => Some(Upos::Num),
        _ => None,
    }
}

/// Wiktionary tag → UD `(Key, Value)` mapping used to project `flexion` cells
/// into Universal Dependencies `FEATS` without language-specific code.
const WIKT_TO_UD: &[(&str, (&str, &str))] = &[
    // Case
    ("nominative", ("Case", "Nom")),
    ("genitive", ("Case", "Gen")),
    ("dative", ("Case", "Dat")),
    ("accusative", ("Case", "Acc")),
    ("vocative", ("Case", "Voc")),
    ("locative", ("Case", "Loc")),
    ("prepositional", ("Case", "Loc")),
    ("instrumental", ("Case", "Ins")),
    ("ablative", ("Case", "Abl")),
    ("partitive", ("Case", "Par")),
    ("inessive", ("Case", "Ine")),
    ("elative", ("Case", "Ela")),
    ("illative", ("Case", "Ill")),
    ("adessive", ("Case", "Ade")),
    ("allative", ("Case", "All")),
    ("essive", ("Case", "Ess")),
    ("translative", ("Case", "Tra")),
    ("abessive", ("Case", "Abe")),
    ("comitative", ("Case", "Com")),
    ("instructive", ("Case", "Ins")),
    // Number
    ("singular", ("Number", "Sing")),
    ("plural", ("Number", "Plur")),
    ("dual", ("Number", "Dual")),
    // Gender & Animacy
    ("masculine", ("Gender", "Masc")),
    ("feminine", ("Gender", "Fem")),
    ("neuter", ("Gender", "Neut")),
    ("animate", ("Animacy", "Anim")),
    ("inanimate", ("Animacy", "Inan")),
    // Person
    ("first-person", ("Person", "1")),
    ("second-person", ("Person", "2")),
    ("third-person", ("Person", "3")),
    // Tense
    ("present", ("Tense", "Pres")),
    ("past", ("Tense", "Past")),
    ("future", ("Tense", "Fut")),
    ("imperfect", ("Tense", "Imp")),
    ("aorist", ("Tense", "Past")),
    ("pluperfect", ("Tense", "Pqp")),
    // Mood
    ("indicative", ("Mood", "Ind")),
    ("imperative", ("Mood", "Imp")),
    ("subjunctive", ("Mood", "Sub")),
    ("optative", ("Mood", "Opt")),
    ("conditional", ("Mood", "Cnd")),
    // Voice
    ("active", ("Voice", "Act")),
    ("passive", ("Voice", "Pass")),
    ("middle", ("Voice", "Mid")),
    ("middle-voice", ("Voice", "Mid")),
    // VerbForm
    ("infinitive", ("VerbForm", "Inf")),
    ("participle", ("VerbForm", "Part")),
    ("adverbial", ("VerbForm", "Conv")),
    ("transgressive", ("VerbForm", "Conv")),
    ("gerund", ("VerbForm", "Conv")),
    ("supine", ("VerbForm", "Sup")),
    // Degree & Definiteness & Variant
    ("comparative", ("Degree", "Cmp")),
    ("superlative", ("Degree", "Sup")),
    ("indefinite", ("Definite", "Ind")),
    ("definite", ("Definite", "Def")),
    ("short-form", ("Variant", "Short")),
];

/// The tags that make a cell possessive (the possessor's number may be one).
const POSSESSIVE: &[&str] = &["possessive", "singular-possessive", "plural-possessive"];

/// Tags read only in a possessive cell: how many things the possessed word
/// is (its own number), and how many possessors.
const IN_POSSESSIVE: &[(&str, (&str, &str))] = &[
    ("possessed-single", ("Number", "Sing")),
    ("possessed-many", ("Number", "Plur")),
    ("singular-possessive", ("Number[psor]", "Sing")),
    ("plural-possessive", ("Number[psor]", "Plur")),
];

/// Derive canonical sorted UD `FEATS` for every cell of `part` in `lang`
/// directly from its Wiktionary tag specification. A cell with a tag of
/// [`POSSESSIVE`] is possessive; in it, a feature value with a person tag is
/// the possessor's (its person and number are UD's `Person[psor]` and
/// `Number[psor]`), and the tags of [`IN_POSSESSIVE`] are read.
pub fn cell_ud_feats(lang: &Language, part: &PartOfSpeech) -> Result<Vec<Feats>, String> {
    let cells = Cells::new(lang, part)?;
    let mut out = Vec::with_capacity(cells.total);
    for c in 0..cells.total {
        let mut map: BTreeMap<String, String> = BTreeMap::new();
        let mut group_name = "";
        for g in cells
            .groups
            .iter()
            .filter(|g| (g.offset..g.offset + g.len()).contains(&c))
        {
            group_name = g.group.name;
            let values: Vec<&[&str]> = (g.features.iter().zip(g.values(c)))
                .filter_map(|(f, v)| Some(f.values.get(v)?.all.as_slice()))
                .collect();
            let possessive = std::iter::once(g.group.all.as_slice())
                .chain(values.iter().copied())
                .flatten()
                .any(|t| POSSESSIVE.contains(t));
            // Each tag, and whether it is the possessor's.
            let mut tags: Vec<(&str, bool)> = g.group.all.iter().map(|t| (*t, false)).collect();
            let person = |t: &&str| (WIKT_TO_UD.iter()).any(|(w, (k, _))| w == t && *k == "Person");
            for all in &values {
                let possessor = possessive && all.iter().any(person);
                tags.extend(all.iter().map(|t| (*t, possessor)));
            }
            for (tag, possessor) in tags {
                let read = (WIKT_TO_UD.iter())
                    .chain(IN_POSSESSIVE.iter().filter(|_| possessive))
                    .find(|(w, _)| *w == tag);
                if let Some((_, (k, v))) = read {
                    let k = if possessor && matches!(*k, "Person" | "Number") {
                        format!("{k}[psor]")
                    } else {
                        (*k).to_string()
                    };
                    map.entry(k).or_insert_with(|| (*v).to_string());
                }
            }
        }

        // Fill `VerbForm=Fin` on finite verbal cells when no non-finite VerbForm was set.
        if part.name == "verb" && !map.contains_key("VerbForm") {
            let finite = map.contains_key("Person")
                || map.contains_key("Mood")
                || matches!(
                    group_name,
                    "present"
                        | "non_past"
                        | "past"
                        | "future"
                        | "aorist"
                        | "imperfect"
                        | "imperative"
                );
            if finite {
                map.insert("VerbForm".to_string(), "Fin".to_string());
            }
        }

        out.push(map.into_iter().collect());
    }
    Ok(out)
}

/// Train a Layer 5 [`ContextualTagger`] from parsed CoNLL-U sentences, with
/// the Layer 2 `morph` it will tag with (see [`ContextualTagger::train`]).
pub fn train_tagger(
    sentences: &[Sentence],
    morph: Option<&Morphology<'_, '_>>,
) -> ContextualTagger {
    let batch: Vec<Vec<TrainToken<'_>>> = sentences
        .iter()
        .map(|s| {
            s.tokens
                .iter()
                .map(|t| TrainToken {
                    form: t.form.as_str(),
                    lemma: t.lemma.as_deref(),
                    upos: t.upos,
                    feats: t.feats.as_slice(),
                })
                .collect()
        })
        .collect();
    ContextualTagger::train(&batch, morph)
}

/// Evaluation report over a UD CoNLL-U split.
#[derive(Debug, Clone, Default)]
pub struct UdReport {
    pub sentences: usize,
    pub tokens: usize,
    pub oov_tokens: usize,
    pub open_tokens: usize,
    pub open_oov_tokens: usize,
    pub upos_correct: usize,
    pub oov_upos_correct: usize,
    /// Lemma denominators: tokens whose gold lemma is given (not `_`).
    pub lemma_tokens: usize,
    pub open_lemma_tokens: usize,
    pub open_oov_lemma_tokens: usize,
    pub lemma_correct: usize,
    pub open_lemma_correct: usize,
    pub open_oov_lemma_correct: usize,
    pub feats_tp: usize,
    pub feats_pred: usize,
    pub feats_gold: usize,
    pub oov_feats_tp: usize,
    pub oov_feats_pred: usize,
    pub oov_feats_gold: usize,
    pub feats_exact: usize,
    pub flexion_oov_hits: usize,
    pub syncretic_gold: usize,
    pub syncretic_best_cell: usize,
    pub elapsed_ms: f64,
}

impl UdReport {
    pub fn pct(num: usize, den: usize) -> f64 {
        if den == 0 {
            0.0
        } else {
            100.0 * (num as f64) / (den as f64)
        }
    }

    pub fn f1(tp: usize, pred: usize, gold: usize) -> f64 {
        if pred + gold == 0 {
            100.0
        } else {
            100.0 * (2.0 * tp as f64) / ((pred + gold) as f64)
        }
    }

    pub fn upos_acc(&self) -> f64 {
        Self::pct(self.upos_correct, self.tokens)
    }
    pub fn oov_upos_acc(&self) -> f64 {
        Self::pct(self.oov_upos_correct, self.oov_tokens)
    }
    pub fn lemma_acc(&self) -> f64 {
        Self::pct(self.lemma_correct, self.lemma_tokens)
    }
    pub fn open_lemma_acc(&self) -> f64 {
        Self::pct(self.open_lemma_correct, self.open_lemma_tokens)
    }
    pub fn open_oov_lemma_acc(&self) -> f64 {
        Self::pct(self.open_oov_lemma_correct, self.open_oov_lemma_tokens)
    }
    pub fn feats_f1(&self) -> f64 {
        Self::f1(self.feats_tp, self.feats_pred, self.feats_gold)
    }
    pub fn oov_feats_f1(&self) -> f64 {
        Self::f1(self.oov_feats_tp, self.oov_feats_pred, self.oov_feats_gold)
    }
    pub fn feats_exact_acc(&self) -> f64 {
        Self::pct(self.feats_exact, self.tokens)
    }
    pub fn flexion_oov_coverage(&self) -> f64 {
        Self::pct(self.flexion_oov_hits, self.open_oov_tokens)
    }
    pub fn syncretism_acc(&self) -> f64 {
        Self::pct(self.syncretic_best_cell, self.syncretic_gold)
    }
    pub fn tokens_per_sec(&self) -> f64 {
        if self.elapsed_ms <= 0.0 {
            0.0
        } else {
            (self.tokens as f64) / (self.elapsed_ms / 1000.0)
        }
    }
}

/// Normalize a lemma for evaluation: lowercase, optionally passing through the
/// language's [`Orthography::key`] so stress/macron/historical iota spellings
/// compare fairly against UD treebank lemmas.
fn norm_lemma(s: &str, orthography: Option<&Orthography<'_>>) -> String {
    match orthography {
        Some(o) => o.key(&o.read(s).letters),
        None => s.to_lowercase(),
    }
}

/// Score `tagger` over `sentences` (with optional Layer 2 `morph` and optional
/// `orthography` for stress/diacritic-insensitive lemma comparison).
pub fn evaluate(
    tagger: &ContextualTagger,
    sentences: &[Sentence],
    morph: Option<&Morphology<'_, '_>>,
    orthography: Option<&Orthography<'_>>,
) -> UdReport {
    let mut r = UdReport {
        sentences: sentences.len(),
        ..UdReport::default()
    };
    let start = Instant::now();

    for sent in sentences {
        let surfaces: Vec<&str> = sent.tokens.iter().map(|t| t.form.as_str()).collect();
        let preds = tagger.tag(&surfaces, morph);

        for (gold, pred) in sent.tokens.iter().zip(&preds) {
            r.tokens += 1;
            let oov = !tagger.in_lexicon(&gold.form);
            let open = gold.upos.is_open_inflecting();
            if oov {
                r.oov_tokens += 1;
            }
            if open {
                r.open_tokens += 1;
                if oov {
                    r.open_oov_tokens += 1;
                }
            }

            if pred.upos == gold.upos {
                r.upos_correct += 1;
                if oov {
                    r.oov_upos_correct += 1;
                }
            }

            // Tokens without a gold lemma are left out of every lemma score.
            let gold_l = gold.lemma.as_deref().map(|l| norm_lemma(l, orthography));
            if gold_l.is_some() {
                r.lemma_tokens += 1;
                if open {
                    r.open_lemma_tokens += 1;
                    if oov {
                        r.open_oov_lemma_tokens += 1;
                    }
                }
            }
            let lemma_ok = gold_l
                .as_ref()
                .is_some_and(|g| *g == norm_lemma(&pred.lemma, orthography));
            if lemma_ok {
                r.lemma_correct += 1;
                if open {
                    r.open_lemma_correct += 1;
                    if oov {
                        r.open_oov_lemma_correct += 1;
                    }
                }
            }

            if oov && open && matches!(pred.source, TagSource::Flexion { .. }) {
                r.flexion_oov_hits += 1;
            }

            // Feature micro-F1 and exact match.
            let gold_set: BTreeSet<&(String, String)> = gold.feats.iter().collect();
            let pred_set: BTreeSet<&(String, String)> = pred.feats.iter().collect();
            let tp = gold_set.intersection(&pred_set).count();
            r.feats_tp += tp;
            r.feats_pred += pred_set.len();
            r.feats_gold += gold_set.len();
            if oov {
                r.oov_feats_tp += tp;
                r.oov_feats_pred += pred_set.len();
                r.oov_feats_gold += gold_set.len();
            }
            if gold_set == pred_set {
                r.feats_exact += 1;
            }

            if lemma_ok
                && let Some(gold_l) = &gold_l
                && let Some(hit) = syncretic_hit(pred, &gold_set, gold_l, orthography)
            {
                r.syncretic_gold += 1;
                r.syncretic_best_cell += usize::from(hit);
            }
        }
    }

    r.elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    r
}

/// Syncretism disambiguation for one correctly lemmatized token: `None`
/// unless Layer 2 emitted a cell and offered >= 2 distinct cells of the gold
/// lemma `gold_l` sharing features with `gold`; otherwise whether the emitted
/// reading (the best-ranked alternative of the emitted cell) has the most
/// features in common with `gold` among those cells. Readings are compared on
/// their own cell features, before projection and backoff fill-in, so every
/// candidate is scored on the same terms.
fn syncretic_hit(
    pred: &flexion::TaggedToken,
    gold: &BTreeSet<&(String, String)>,
    gold_l: &str,
    orthography: Option<&Orthography<'_>>,
) -> Option<bool> {
    let TagSource::Flexion {
        cell: Some(chosen), ..
    } = &pred.source
    else {
        return None;
    };
    let mut cells: BTreeMap<u16, usize> = BTreeMap::new();
    for a in &pred.alternatives {
        if let Some(c) = a.cell
            && norm_lemma(&a.lemma, orthography) == gold_l
        {
            let shared = a.feats.iter().filter(|kv| gold.contains(kv)).count();
            let o = cells.entry(c).or_insert(0);
            *o = (*o).max(shared);
        }
    }
    let emitted = pred
        .alternatives
        .iter()
        .find(|a| a.cell == Some(*chosen) && norm_lemma(&a.lemma, orthography) == gold_l)
        .map(|a| a.feats.iter().filter(|kv| gold.contains(kv)).count());
    let best = cells.values().copied().max().unwrap_or(0);
    (cells.len() >= 2 && best > 0).then(|| emitted == Some(best))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flexion::{MorphReading, Status, TaggedToken, parse_feats};

    fn reading(cell: u16, feats: &str) -> MorphReading {
        MorphReading {
            lemma: "луна".into(),
            upos: Upos::Noun,
            feats: parse_feats(feats),
            paradigm: None,
            status: Some(Status::Regular),
            cell: Some(cell),
            probability: 0.5,
        }
    }

    fn token(chosen: u16, alternatives: Vec<MorphReading>) -> TaggedToken {
        TaggedToken {
            surface: "лунѣ".into(),
            upos: Upos::Noun,
            lemma: "луна".into(),
            feats: Vec::new(),
            confidence: 1.0,
            source: TagSource::Flexion {
                paradigm: String::new(),
                status: Status::Regular,
                cell: Some(chosen),
            },
            alternatives,
        }
    }

    #[test]
    fn syncretism_counts_distinct_cells_and_scores_the_emitted_one() {
        let gold_feats = parse_feats("Case=Loc|Number=Sing");
        let gold: BTreeSet<&(String, String)> = gold_feats.iter().collect();
        let (dat, loc) = (
            reading(4, "Case=Dat|Number=Sing"),
            reading(6, "Case=Loc|Number=Sing"),
        );
        let hit = |t: &TaggedToken| syncretic_hit(t, &gold, "луна", None);

        // One cell read twice is not syncretism.
        assert_eq!(hit(&token(4, vec![dat.clone(), dat.clone()])), None);
        // The emitted cell decides, wherever it ranks among the alternatives.
        assert_eq!(hit(&token(6, vec![dat.clone(), loc.clone()])), Some(true));
        assert_eq!(hit(&token(4, vec![loc.clone(), dat.clone()])), Some(false));
        // A better cell ranked past any display cut still counts.
        let mut many = vec![dat.clone(); 6];
        many.push(loc);
        assert_eq!(hit(&token(4, many)), Some(false));
        // Credit goes to the emitted reading, not a later one of the same cell.
        let loc_wrong = reading(6, "Case=Loc|Number=Plur");
        let loc_right = reading(6, "Case=Loc|Number=Sing");
        assert_eq!(hit(&token(6, vec![loc_wrong, loc_right, dat])), Some(false));
    }
}
