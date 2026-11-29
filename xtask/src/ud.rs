//! `cargo xtask ud <lang> <train.conllu> <eval.conllu> [--limit N] [--recension synodal]`:
//! train a Layer 5 contextual tagger on `<train.conllu>`, fuse it with
//! `<lang>`'s compiled Layer 2 `flexion` analyzers, and run a side-by-side
//! ablation (`UD-only baseline` vs `flexion L2+L5`) on `<eval.conllu>`.

use flexion::{Morphology, PosAnalyzer};
use flexion_train::conllu;
use flexion_train::extract::PosData;
use flexion_train::spec::Language;
use flexion_train::ud::{self, UdReport};
use flexion_train::{choose, learn, script};
use std::path::Path;
use std::time::Instant;

pub struct Options<'a> {
    pub train: &'a Path,
    pub eval: &'a Path,
    pub limit: Option<usize>,
    pub recension: Option<&'a str>,
    pub errors: usize,
}

pub fn run(lang: &Language, data: &[PosData], opt: &Options<'_>) -> Result<(), String> {
    // Check the recension before any reading or learning.
    let recension = match opt.recension {
        None => None,
        Some("synodal") if lang.name == "old_church_slavonic" => {
            Some(flexion_configs::old_church_slavonic::synodal_recension())
        }
        Some("synodal") => {
            return Err(format!(
                "--recension synodal is Old Church Slavonic's, not {}'s",
                lang.name
            ));
        }
        Some(other) => {
            return Err(format!(
                "unknown --recension {other:?} (expected `synodal`)"
            ));
        }
    };
    let t0 = Instant::now();
    let train_sents = conllu::read_file(opt.train, None)?;
    let eval_sents = conllu::read_file(opt.eval, opt.limit)?;
    if train_sents.is_empty() {
        return Err(format!("{}: no training sentences", opt.train.display()));
    }
    if eval_sents.is_empty() {
        return Err(format!("{}: no evaluation sentences", opt.eval.display()));
    }

    let script = script::Script::new(&lang.spelling);
    let orthography = script.orthography();
    let settings = choose::Settings::default();
    let lang_marks = flexion_train::marks(lang, &orthography, data, |_| true, settings)?;

    let mut learned: Vec<(
        flexion::Upos,
        learn::Learned<'_>,
        Vec<flexion::Feats>,
        Vec<String>,
    )> = Vec::new();
    for (part, d) in lang.parts.iter().zip(data) {
        let Some(upos) = ud::part_upos(part.name) else {
            continue;
        };
        if d.lexemes.is_empty() {
            continue;
        }
        let mut shape = flexion_train::shape(lang, part)?;
        if let Some(ref lm) = lang_marks {
            shape.marks = Some(lm.of(part.name));
        }
        let g = learn::learn(orthography, &shape, &d.lexemes, settings);
        let cell_feats = ud::cell_ud_feats(lang, part)?;
        let known: Vec<String> = d
            .lexemes
            .iter()
            .flat_map(|l| [l.lemma.clone(), l.key.clone()])
            .collect();
        learned.push((upos, g, cell_feats, known));
    }
    let learn_secs = t0.elapsed().as_secs_f64();

    let t_idx = Instant::now();
    let mut analyzers: Vec<PosAnalyzer<'_>> = Vec::with_capacity(learned.len());
    for (upos, l, feats, known) in &learned {
        analyzers
            .push(PosAnalyzer::new(*upos, &l.grammar, feats.clone()).with_lemmas(known.iter()));
    }
    let mut morph = Morphology::new(analyzers);
    if let Some(rec) = recension {
        morph = morph.with_recension(rec);
    }
    let idx_ms = t_idx.elapsed().as_secs_f64() * 1000.0;

    let t_tag = Instant::now();
    let tagger = ud::train_tagger(&train_sents);
    let train_ms = t_tag.elapsed().as_secs_f64() * 1000.0;

    let base = ud::evaluate(&tagger, &eval_sents, None, Some(&orthography));
    let fused = ud::evaluate(&tagger, &eval_sents, Some(&morph), Some(&orthography));

    println!(
        "UD Layer 5 Ablation — {} ({} train sents, {} eval sents, {} eval tokens, {} OOV ({:.1}%), {} open OOV)",
        lang.display,
        train_sents.len(),
        eval_sents.len(),
        fused.tokens,
        fused.oov_tokens,
        UdReport::pct(fused.oov_tokens, fused.tokens),
        fused.open_oov_tokens,
    );
    println!(
        "  setup: learn {:.2}s ({} POS), index {:.1}ms, tagger train {:.1}ms (lexicon {} forms)",
        learn_secs,
        learned.len(),
        idx_ms,
        train_ms,
        tagger.lexicon_size()
    );
    println!();
    println!(
        "{:<26} {:>12} {:>12} {:>10}",
        "Metric", "UD Baseline", "Flexion L2+5", "Delta"
    );
    println!("{}", "-".repeat(64));
    row("UPOS (all)", base.upos_acc(), fused.upos_acc());
    row("UPOS (OOV)", base.oov_upos_acc(), fused.oov_upos_acc());
    row("Lemma (all)", base.lemma_acc(), fused.lemma_acc());
    row(
        "Lemma (open POS)",
        base.open_lemma_acc(),
        fused.open_lemma_acc(),
    );
    row(
        "Lemma (open OOV)",
        base.open_oov_lemma_acc(),
        fused.open_oov_lemma_acc(),
    );
    row("UFeats micro-F1 (all)", base.feats_f1(), fused.feats_f1());
    row(
        "UFeats micro-F1 (OOV)",
        base.oov_feats_f1(),
        fused.oov_feats_f1(),
    );
    row(
        "UFeats exact (all)",
        base.feats_exact_acc(),
        fused.feats_exact_acc(),
    );
    println!("{}", "-".repeat(64));
    println!(
        "  Layer 2 OOV coverage (open POS): {:.2}% ({}/{})",
        fused.flexion_oov_coverage(),
        fused.flexion_oov_hits,
        fused.open_oov_tokens
    );
    if fused.syncretic_gold > 0 {
        println!(
            "  Syncretism disambiguation (best cell): {:.2}% ({}/{})",
            fused.syncretism_acc(),
            fused.syncretic_best_cell,
            fused.syncretic_gold
        );
    }
    println!(
        "  Throughput: baseline {:.0} tok/s ({:.1}ms) | flexion L2+L5 {:.0} tok/s ({:.1}ms)",
        base.tokens_per_sec(),
        base.elapsed_ms,
        fused.tokens_per_sec(),
        fused.elapsed_ms
    );

    if opt.errors > 0 {
        println!(
            "\nSample OOV open-class lemma mismatches (up to {}):",
            opt.errors
        );
        let mut shown = 0usize;
        for sent in &eval_sents {
            let surf: Vec<&str> = sent.tokens.iter().map(|t| t.form.as_str()).collect();
            let base_p = tagger.tag(&surf, None);
            let fused_p = tagger.tag(&surf, Some(&morph));
            for ((g, b), f) in sent.tokens.iter().zip(&base_p).zip(&fused_p) {
                if let Some(gold_lemma) = &g.lemma
                    && !tagger.in_lexicon(&g.form)
                    && g.upos.is_open_inflecting()
                {
                    let gk = orthography.key(&orthography.read(gold_lemma).letters);
                    let fk = orthography.key(&orthography.read(&f.lemma).letters);
                    if gk != fk {
                        let alts: Vec<String> = f
                            .alternatives
                            .iter()
                            .take(4)
                            .map(|a| {
                                format!(
                                    "{}({:?},{:.2},{})",
                                    a.lemma,
                                    a.status,
                                    a.probability,
                                    flexion::format_feats(&a.feats)
                                )
                            })
                            .collect();
                        println!(
                            "  form={:<18} gold={:<16}[{}] base={:<16} pred={:<16}[{:?}] alts=[{}]",
                            g.form,
                            gold_lemma,
                            g.upos,
                            b.lemma,
                            f.lemma,
                            f.source,
                            alts.join("; ")
                        );
                        shown += 1;
                        if shown >= opt.errors {
                            return Ok(());
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

fn row(label: &str, base: f64, fused: f64) {
    let delta = fused - base;
    println!(
        "{:<26} {:>11.2}% {:>11.2}% {:>+9.2} pp",
        label, base, fused, delta
    );
}
