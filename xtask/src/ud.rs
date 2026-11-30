//! `cargo xtask ud <lang> <train.conllu> <eval.conllu> [--limit N] [--recension synodal] [--errors N] [--out <prefix>]`:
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
    /// evaluation sentences to `<out>.base.conllu` and `<out>.fused.conllu`,
    /// and their rules as Rust to `<out>.base.rules.rs` and
    /// `<out>.fused.rules.rs`.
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
        // Lemmas spelled as the training treebank spells them.
        let spelled = (train_sents.iter().flat_map(|s| &s.tokens))
            .filter(|t| t.upos == *upos)
            .filter_map(|t| t.lemma.as_deref());
        analyzers.push(
            PosAnalyzer::new(*upos, &l.grammar, feats.clone())
                .with_lemmas(known.iter())
                .with_spellings(spelled),
        );
    }
    let mut morph = Morphology::new(analyzers);
    if let Some(rec) = opt.recension.clone() {
        morph = morph.with_recension(rec);
    }
    let idx_ms = t_idx.elapsed().as_secs_f64() * 1000.0;

    let t_tag = Instant::now();
    // The baseline learns without Layer 2; the fused tagger learns how far to
    // trust it.
    let tagger = ud::train_tagger(&train_sents, None);
    let fused_tagger = ud::train_tagger(&train_sents, Some(&morph));
    let train_ms = t_tag.elapsed().as_secs_f64() * 1000.0;

    let base = ud::evaluate(&tagger, &eval_sents, None, Some(&orthography));
    let fused = ud::evaluate(&fused_tagger, &eval_sents, Some(&morph), Some(&orthography));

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
        "  setup: learn {:.2}s ({} POS), index {:.1}ms, tagger train {:.1}ms (lexicon {} forms, rules {} base / {} fused)",
        learn_secs,
        learned.len(),
        idx_ms,
        train_ms,
        tagger.lexicon_size(),
        tagger.rules().len(),
        fused_tagger.rules().len()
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
        for (name, t, m) in [
            ("base", &tagger, None),
            ("fused", &fused_tagger, Some(&morph)),
        ] {
            let preds: Vec<Vec<flexion::TaggedToken>> = (eval_sents.iter())
                .map(|s| {
                    let surf: Vec<&str> = s.tokens.iter().map(|t| t.form.as_str()).collect();
                    t.tag(&surf, m)
                })
                .collect();
            let path = suffixed(out, &format!(".{name}.conllu"));
            std::fs::write(&path, write_conllu(&eval_sents, &preds)?)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            eprintln!("wrote {}", path.display());
            let path = suffixed(out, &format!(".{name}.rules.rs"));
            let about = format!("{} ({name})", opt.train.display());
            std::fs::write(&path, flexion::rules::program(t.rules(), &about))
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
            let fused_p = fused_tagger.tag(&surf, Some(&morph));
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

/// `prefix` with `suffix` appended to its last component (`run.v1` and
/// `.base.conllu` give `run.v1.base.conllu`; no extension is replaced).
pub fn suffixed(prefix: &Path, suffix: &str) -> std::path::PathBuf {
    let mut name = prefix.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

/// `sentences` as CoNLL-U with each word's lemma, UPOS and features those of
/// `preds` (the same words, in order), everything else (ids, forms,
/// multiword ranges and their forms, FEATS and MISC, heads, relations, MISC,
/// `# sent_id`, `# text`) the gold's. XPOS is left out; so are empty nodes,
/// other comments and DEPS, which the reader does not keep (the CoNLL 2018
/// scorer's word-level scores ignore them). An error
/// when a sentence's predictions are not one per word.
pub fn write_conllu(
    sentences: &[conllu::Sentence],
    preds: &[Vec<flexion::TaggedToken>],
) -> Result<String, String> {
    use std::fmt::Write as _;
    if sentences.len() != preds.len() {
        return Err(format!(
            "{} sentences but predictions for {}",
            sentences.len(),
            preds.len()
        ));
    }
    let blank = |s: &str| {
        if s.is_empty() {
            "_".to_string()
        } else {
            s.to_string()
        }
    };
    let mut out = String::new();
    for (i, (s, p)) in sentences.iter().zip(preds).enumerate() {
        if s.tokens.len() != p.len() {
            return Err(format!(
                "sentence {} ({}): {} words but {} predictions",
                i + 1,
                s.sent_id.as_deref().unwrap_or("no sent_id"),
                s.tokens.len(),
                p.len()
            ));
        }
        if let Some(id) = &s.sent_id {
            let _ = writeln!(out, "# sent_id = {id}");
        }
        if let Some(text) = &s.text {
            let _ = writeln!(out, "# text = {text}");
        }
        for (t, pred) in s.tokens.iter().zip(p) {
            for m in s.multiword.iter().filter(|m| m.start == t.id) {
                let _ = writeln!(
                    out,
                    "{}-{}\t{}\t_\t_\t_\t{}\t_\t_\t_\t{}",
                    m.start,
                    m.end,
                    m.form,
                    blank(&m.feats),
                    blank(&m.misc)
                );
            }
            let head = t.head.map_or_else(|| "_".to_string(), |h| h.to_string());
            let _ = writeln!(
                out,
                "{}\t{}\t{}\t{}\t_\t{}\t{head}\t{}\t_\t{}",
                t.id,
                t.form,
                blank(&pred.lemma),
                pred.upos.as_str(),
                flexion::format_feats(&pred.feats),
                blank(&t.deprel),
                blank(&t.misc),
            );
        }
        out.push('\n');
    }
    Ok(out)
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
    fn written_predictions_carry_the_predicted_labels_on_the_gold_words() -> Result<(), String> {
        let gold = conllu::parse_str(
            "# sent_id = s1\n# text = во доме\n\
             1-2\tво\t_\t_\t_\tTypo=Yes\t_\t_\t_\tSpaceAfter=No\n\
             1\tв\tв\tADP\t_\t_\t2\tcase\t_\t_\n\
             2\tо\tо\tADP\t_\t_\t3\tcase\t_\t_\n\
             3\tдоме\tдом\tNOUN\t_\tCase=Loc|Number=Sing\t0\troot\t_\tGloss=house\n\n",
        )?;
        // Predictions that differ from gold in every predicted field.
        let pred = |i: usize, t: &conllu::Token| flexion::TaggedToken {
            surface: t.form.clone(),
            upos: flexion::Upos::X,
            lemma: format!("p{i}"),
            feats: flexion::parse_feats("Foreign=Yes"),
            confidence: 1.0,
            source: flexion::TagSource::Lexicon,
            alternatives: Vec::new(),
        };
        let preds: Vec<Vec<flexion::TaggedToken>> = (gold.iter())
            .map(|s| {
                s.tokens
                    .iter()
                    .enumerate()
                    .map(|(i, t)| pred(i, t))
                    .collect()
            })
            .collect();
        let back = conllu::parse_str(&write_conllu(&gold, &preds)?)?;
        let syntax = |s: &[conllu::Sentence]| -> Vec<_> {
            (s.iter().flat_map(|s| &s.tokens))
                .map(|t| {
                    (
                        t.id,
                        t.form.clone(),
                        t.head,
                        t.deprel.clone(),
                        t.misc.clone(),
                    )
                })
                .collect()
        };
        assert_eq!(syntax(&back), syntax(&gold));
        let labels: Vec<_> = (back.iter().flat_map(|s| &s.tokens))
            .map(|t| (t.lemma.clone(), t.upos, flexion::format_feats(&t.feats)))
            .collect();
        let want: Vec<_> = (preds.iter().flatten())
            .map(|p| {
                (
                    Some(p.lemma.clone()),
                    p.upos,
                    flexion::format_feats(&p.feats),
                )
            })
            .collect();
        assert_eq!(labels, want);
        let mwt = |s: &[conllu::Sentence]| -> Vec<_> {
            (s.iter().flat_map(|s| &s.multiword))
                .map(|m| {
                    (
                        m.start,
                        m.end,
                        m.form.clone(),
                        m.feats.clone(),
                        m.misc.clone(),
                    )
                })
                .collect()
        };
        assert_eq!(mwt(&back), mwt(&gold));
        let ids = |s: &[conllu::Sentence]| -> Vec<_> {
            s.iter()
                .map(|s| (s.sent_id.clone(), s.text.clone()))
                .collect()
        };
        assert_eq!(ids(&back), ids(&gold));

        // One prediction short is an error, not a shorter sentence.
        let mut short = preds.clone();
        if let Some(s) = short.first_mut() {
            s.pop();
        }
        assert!(write_conllu(&gold, &short).is_err());
        assert!(write_conllu(&gold, &[]).is_err());
        Ok(())
    }

    #[test]
    fn out_files_append_to_the_prefix() {
        let p = |s: &str| suffixed(Path::new(s), ".base.conllu");
        assert_eq!(p("runs/bg.v1"), Path::new("runs/bg.v1.base.conllu"));
        assert_eq!(p("runs/bg"), Path::new("runs/bg.base.conllu"));
        assert_ne!(p("runs/bg.v1"), p("runs/bg.v2"));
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
        assert_eq!(
            parse("a b --out runs/bg.v1").map(|a| a.out),
            Ok(Some("runs/bg.v1"))
        );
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
