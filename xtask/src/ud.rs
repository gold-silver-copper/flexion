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
    pub recension: Option<flexion::Recension<'static>>,
    pub errors: usize,
    /// Write the baseline's and the fused tagger's predictions on the
    /// evaluation sentences to `<out>.base.conllu` and `<out>.fused.conllu`.
    pub out: Option<&'a Path>,
}

const USAGE: &str = "usage: cargo xtask ud <lang> <train.conllu> <eval.conllu> [--limit N] [--recension synodal] [--errors N] [--out <prefix>]";

/// The arguments of `ud` after `<lang>`.
#[derive(Debug, PartialEq, Eq)]
pub struct Args<'a> {
    pub train: &'a str,
    pub eval: &'a str,
    pub limit: Option<usize>,
    pub recension: Option<&'a str>,
    pub errors: usize,
    pub out: Option<&'a str>,
}

/// Read `<train> <eval>` and the `ud` flags; anything starting with `-` is
/// a flag, every flag takes a value, and a value never starts with `-`.
pub fn parse_args(args: &[String]) -> Result<Args<'_>, String> {
    let (mut paths, mut limit, mut recension, mut errors, mut out) =
        (Vec::new(), None, None, 0, None);
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        if !a.starts_with('-') {
            paths.push(a.as_str());
            continue;
        }
        if !matches!(a.as_str(), "--limit" | "--errors" | "--recension" | "--out") {
            return Err(format!("unknown flag {a}; {USAGE}"));
        }
        let value = rest
            .next()
            .filter(|v| !v.starts_with('-'))
            .ok_or_else(|| format!("{a} needs a value; {USAGE}"))?;
        let count = || {
            value
                .parse::<usize>()
                .map_err(|_| format!("bad {a} {value:?}"))
        };
        match a.as_str() {
            "--limit" => limit = Some(count()?),
            "--errors" => errors = count()?,
            "--out" => out = Some(value.as_str()),
            _ => recension = Some(value.as_str()),
        }
    }
    let [train, eval] = paths.as_slice() else {
        return Err(USAGE.into());
    };
    Ok(Args {
        train,
        eval,
        limit,
        recension,
        errors,
        out,
    })
}

/// The recension `--recension` names for `lang`, checked before any file is
/// read or grammar loaded.
pub fn recension(
    lang: &Language,
    name: Option<&str>,
) -> Result<Option<flexion::Recension<'static>>, String> {
    match name {
        None => Ok(None),
        Some("synodal") if lang.name == "old_church_slavonic" => Ok(Some(
            flexion_configs::old_church_slavonic::synodal_recension(),
        )),
        Some("synodal") => Err(format!(
            "--recension synodal is Old Church Slavonic's, not {}'s",
            lang.name
        )),
        Some(other) => Err(format!(
            "unknown --recension {other:?} (expected `synodal`)"
        )),
    }
}

pub fn run(lang: &Language, data: &[PosData], opt: &Options<'_>) -> Result<(), String> {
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
    if let Some(rec) = opt.recension.clone() {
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

    if let Some(out) = opt.out {
        for (name, m) in [("base", None), ("fused", Some(&morph))] {
            let preds: Vec<Vec<flexion::TaggedToken>> = (eval_sents.iter())
                .map(|s| {
                    let surf: Vec<&str> = s.tokens.iter().map(|t| t.form.as_str()).collect();
                    tagger.tag(&surf, m)
                })
                .collect();
            let path = out.with_extension(format!("{name}.conllu"));
            std::fs::write(&path, write_conllu(&eval_sents, &preds))
                .map_err(|e| format!("{}: {e}", path.display()))?;
            eprintln!("wrote {}", path.display());
        }
    }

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

/// `sentences` as CoNLL-U with each word's lemma, UPOS and features those of
/// `preds` (the same words, in order), everything else (ids, forms,
/// multiword lines, heads, relations) the gold's; XPOS is left out.
pub fn write_conllu(sentences: &[conllu::Sentence], preds: &[Vec<flexion::TaggedToken>]) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for (s, p) in sentences.iter().zip(preds) {
        if let Some(id) = &s.sent_id {
            let _ = writeln!(out, "# sent_id = {id}");
        }
        if let Some(text) = &s.text {
            let _ = writeln!(out, "# text = {text}");
        }
        for (t, pred) in s.tokens.iter().zip(p) {
            for m in s.multiword.iter().filter(|m| m.start == t.id) {
                let misc = if m.misc.is_empty() { "_" } else { &m.misc };
                let _ = writeln!(
                    out,
                    "{}-{}\t{}\t_\t_\t_\t_\t_\t_\t_\t{misc}",
                    m.start, m.end, m.form
                );
            }
            let feats = flexion::format_feats(&pred.feats);
            let head = t.head.map_or_else(|| "_".to_string(), |h| h.to_string());
            let deprel = if t.deprel.is_empty() { "_" } else { &t.deprel };
            let misc = if t.misc.is_empty() { "_" } else { &t.misc };
            let _ = writeln!(
                out,
                "{}\t{}\t{}\t{}\t_\t{}\t{head}\t{deprel}\t_\t{misc}",
                t.id,
                t.form,
                pred.lemma,
                pred.upos.as_str(),
                if feats.is_empty() { "_" } else { &feats },
            );
        }
        out.push('\n');
    }
    out
}

fn row(label: &str, base: f64, fused: f64) {
    let delta = fused - base;
    println!(
        "{:<26} {:>11.2}% {:>11.2}% {:>+9.2} pp",
        label, base, fused, delta
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Args<'static>, String> {
        let args: Vec<String> = line.split_whitespace().map(String::from).collect();
        let args: &'static [String] = Box::leak(args.into_boxed_slice());
        parse_args(args)
    }

    #[test]
    fn predictions_written_as_conllu_read_back_as_the_same_words() -> Result<(), String> {
        let gold = conllu::parse_str(
            "# sent_id = s1\n# text = во доме\n\
             1-2\tво\t_\t_\t_\t_\t_\t_\t_\tSpaceAfter=No\n\
             1\tв\tв\tADP\t_\t_\t2\tcase\t_\t_\n\
             2\tо\tо\tADP\t_\t_\t3\tcase\t_\t_\n\
             3\tдоме\tдом\tNOUN\t_\tCase=Loc|Number=Sing\t0\troot\t_\t_\n\n",
        )?;
        let preds: Vec<Vec<flexion::TaggedToken>> = (gold.iter())
            .map(|s| {
                (s.tokens.iter())
                    .map(|t| flexion::TaggedToken {
                        surface: t.form.clone(),
                        upos: t.upos,
                        lemma: t.lemma.clone().unwrap_or_default(),
                        feats: t.feats.clone(),
                        confidence: 1.0,
                        source: flexion::TagSource::Lexicon,
                        alternatives: Vec::new(),
                    })
                    .collect()
            })
            .collect();
        let back = conllu::parse_str(&write_conllu(&gold, &preds))?;
        let words = |s: &[conllu::Sentence]| -> Vec<_> {
            (s.iter().flat_map(|s| &s.tokens))
                .map(|t| {
                    (
                        t.id,
                        t.form.clone(),
                        t.lemma.clone(),
                        t.upos,
                        t.feats.clone(),
                        t.head,
                        t.deprel.clone(),
                    )
                })
                .collect()
        };
        assert_eq!(words(&back), words(&gold));
        let mwt = |s: &[conllu::Sentence]| -> Vec<_> {
            (s.iter().flat_map(|s| &s.multiword))
                .map(|m| (m.start, m.end, m.form.clone()))
                .collect()
        };
        assert_eq!(mwt(&back), mwt(&gold));
        assert_eq!(
            back.first().and_then(|s| s.text.clone()).as_deref(),
            Some("во доме")
        );
        Ok(())
    }

    #[test]
    fn ud_args_take_two_paths_and_valued_known_flags_only() {
        assert_eq!(
            parse("a b --limit 3 --recension synodal --errors 2"),
            Ok(Args {
                train: "a",
                eval: "b",
                limit: Some(3),
                recension: Some("synodal"),
                errors: 2,
                out: None,
            })
        );
        assert_eq!(parse("--limit 0 a b").map(|a| a.limit), Ok(Some(0)));
        for bad in [
            "a",
            "a b c",
            "a b --limit",
            "a b --limit x",
            "a b -x",
            "a -x",
            "-x a b",
            "a b --bogus 1",
            "a b --recension -x",
            "a --limit b c",
            "a b --out",
            "a b --out -x",
        ] {
            assert!(parse(bad).is_err(), "{bad:?} accepted");
        }
    }
}
