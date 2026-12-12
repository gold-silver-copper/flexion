//! The README's report of a build: the grammar's size and how well it does,
//! from what the build learned and measured. Only formatting, so left out of
//! the key a saved build is kept under (see [`crate::saved`]): a change here
//! reprints from the saved build.

use crate::bundle::Facts;
use crate::eval::{self, Score};
use crate::pipeline::law_sides;
use std::fmt::Write as _;

/// A table of the report: the section it is in, its header, its rows (a
/// part of speech's each).
pub struct Table {
    pub heading: &'static str,
    pub header: &'static str,
    pub rows: Vec<String>,
}

impl Table {
    /// Its columns, the part of speech's aside.
    pub fn columns(&self) -> usize {
        self.header.matches('|').count().saturating_sub(2)
    }

    /// Put it, as Markdown, at the end of `s`, and with `tables`.
    fn put(self, s: &mut String, tables: &mut Vec<Table>) {
        let rows: String = self.rows.iter().map(|r| format!("{r}\n")).collect();
        let _ = write!(
            s,
            "{}\n|---{}|\n{rows}",
            self.header,
            "|---:".repeat(self.columns())
        );
        tables.push(self);
    }
}

/// The README's report, from a build's facts (see [`crate::bundle::Facts`]):
/// the grammar's size and how well it does; and its tables.
pub fn report(measured: &[Facts]) -> (String, Vec<Table>) {
    let mut s = String::from("## The grammar\n\n");
    let mut tables = Vec::new();
    let mut heading = "The grammar";
    let rows = measured.iter().map(|m| {
        let g = &m.grammar;
        format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            m.name,
            g.stats.words,
            g.stats.paradigms,
            g.laws.len(),
            g.rules,
            g.exceptions,
            g.stats.irregular_forms,
            g.stats.relation_listed,
        )
    });
    Table {
        heading,
        header: "| | words | paradigms | sound laws | rules | listed words | irregular forms | listed by relations |",
        rows: rows.collect(),
    }
    .put(&mut s, &mut tables);
    heading = "How well it does";
    s.push_str(
        "\n*Words*: the dictionary's words the grammar is learned from. *Sound laws*: changes\n\
         where a stem meets its ending (or farther, along a tier). *Rules*: the endings that\n\
         choose a paradigm. *Listed words*: words no rule gets right, listed with their paradigm.\n\
         *Irregular forms*: forms no paradigm gives, listed. *Listed by relations*: the words the\n\
         relations' rules get wrong, listed with the change they take.\n\n## How well it does\n\n\
         Word families were assigned to tenths by hashing each family's smallest key. The\n\
         grammar scored here learned from eight tenths, was calibrated on one, and was asked\n\
         for every listed form of the remaining tenth's words, typed as dictionary headwords.\n\
         The shipped grammar learned from all ten tenths; sealed families are in none of them.\n\
         *Top-1*: its first answer is\n\
         right; *top-3*: the right answer is among its first three. *Calibration error*: how far\n\
         its stated probabilities are, on average, from how often it is right (0 is perfect).\n\
         The lemma's own form isn't scored where it is the letters typed (it is the input); where\n\
         it isn't (vowel length the headword doesn't write) it is scored, and also apart (*lemma\n\
         spelling*). After top-1, its 95% interval, resampling words. *Lemma in full*: top-1 typed\n\
         with every mark the dictionary's table writes, and said to be so (`spelled_in_full`).\n\
         *Principal parts given*: top-1 of the other forms, given the dictionary's principal\n\
         parts. *Features given*: top-1 from the headword, told the word's inherent features\n\
         (its gender, as `.gender(…)` tells it). *Among the candidates*: the right answer is\n\
         among its answers at all. *Every cell right*: the share of words with every form right.\n\
         *Coding cost*: bits per form, −log₂ of the probability it gives the right answer, at\n\
         most what listing the form costs (5 bits per letter plus 5 for the form's end), which\n\
         is also what a form it doesn't give costs. *1 / 2 / 3 forms given*: top-1 of the other\n\
         forms, given the fully marked lemma and the first 1, 2 or 3 attested non-lemma cells\n\
         in a deterministic shuffle for that word. Each count includes only words with at\n\
         least one further non-lemma cell to score.\n\
         *Seen* and *unseen cells*: top-1 on the cells some training word of the word's\n\
         paradigm has a form in, and on the others, derived\n\
         from other cells (with the number of forms). *Floor*: the CoNLL–SIGMORPHON 2017\n\
         shared task's non-neural baseline (letters only), and on the unseen cells. *Against the\n\
         floor*: the grammar's letters right less the floor's, on the same forms, with its 95%\n\
         interval (resampling words). *Any listed form*: top-1 where any of the forms the\n\
         dictionary lists in the cell counts. *Ceiling among held-out words*: the most any grammar\n\
         could get right, held-out words typed alike getting one answer per cell (homographs\n\
         among the training words aren't counted). *On a training word / new root*:\n\
         top-1 of the held-out words that are a training word with a prefix or a compound's front\n\
         before it, and of the rest. *Own / form-of / alt-of*: top-1 of the held-out entries that\n\
         are words of their own, another word's form (a participle, a comparative) and another\n\
         word's spelling, with their number of words. *Phrases*: top-1 on the forms the dictionary\n\
         writes as phrases (the Latin perfect passive, `amātus sum`). *Irregular lines*: the share of the\n\
         dictionary's words the grammar lists a form or a stem of. The held-out tenth was looked at while the trainer was being\n\
         developed (changes are judged on another tenth since PR #16). A closed class (pronouns,\n\
         numerals, determiners, adpositions) and a part of speech with fewer than 30 held-out words\n\
         is judged first on its own words: its top-1 is *reproduced*, the shipped grammar's right\n\
         forms of the forms of its own words, then *a new word*, top-1 with each word left out of\n\
         training in turn (a tenth at a time when more than ten words are asked). A part\n\
         with no held-out words has no other score (–).\n\n",
    );
    let mut rows = Vec::new();
    // `right` of `forms`, as a percentage with the count of forms.
    let share = |(forms, right): (usize, usize)| {
        if forms == 0 {
            String::new()
        } else {
            #[allow(clippy::cast_precision_loss)]
            let p = 100.0 * right as f64 / forms as f64;
            format!("{p:.2}% ({forms})")
        }
    };
    // Empty where nothing is scored (English nouns given their plural:
    // nothing is left).
    let accuracy = |s: &Option<Score>| {
        s.as_ref()
            .filter(|s| s.forms > 0)
            .map_or(String::new(), |s| format!("{:.2}%", 100.0 * s.accuracy()))
    };
    for m in measured {
        #[allow(clippy::cast_precision_loss)]
        let irregular_share =
            m.grammar.stats.irregular_words as f64 / m.grammar.stats.words.max(1) as f64;
        let p = m.headword.accuracy();
        let headline = match &m.left_out {
            Some(_) if m.reproduced.forms == 0 => "–".to_string(),
            Some((left_out, by_tenth)) => format!(
                "**reproduced {} of {}**; a new word {}",
                m.reproduced.right,
                m.reproduced.forms,
                match left_out.forms {
                    0 => "–".to_string(),
                    _ => format!(
                        "{:.2}% ({} word{}{})",
                        100.0 * left_out.accuracy(),
                        left_out.words,
                        if left_out.words == 1 { "" } else { "s" },
                        if *by_tenth { ", by tenth" } else { "" }
                    ),
                }
            ),
            None => format!(
                "**{:.2}%** ({:.1}–{:.1})",
                100.0 * p,
                100.0 * m.interval.0,
                100.0 * m.interval.1
            ),
        };
        if m.headword.forms == 0 {
            let none = vec!["–"; 19].join(" | ");
            rows.push(format!(
                "| {} | {} | 0 | {headline} | {none} | {:.2}% |",
                m.name,
                m.held_out,
                100.0 * irregular_share
            ));
            continue;
        }
        // Each k on its own: one with nothing scored is no accuracy.
        let given = (m.given.iter())
            .map(|s| match s.forms {
                0 => format!("– ({})", s.words),
                _ => format!("{:.2} ({})", 100.0 * s.accuracy(), s.words),
            })
            .collect::<Vec<_>>()
            .join(" / ");
        let f = &m.against_floor;
        rows.push(format!(
            "| {} | {} | {} | {headline} | {:.2}% | {:.2}% | {:.2}% | {:.3} | {:.3} | {:.2}% | {} | {} | {} | {} | {} | {:.2}% ({:.2}%) | {:+.2} ({:+.2}…{:+.2}) | {:.2}% | {:.2}% | {:.2}% / {:.2}% | {} | {} | {} | {:.2}% |",
            m.name,
            m.held_out,
            m.headword.forms,
            100.0 * m.headword.top3_accuracy(),
            100.0 * m.headword.among_accuracy(),
            100.0 * m.headword.whole_words(),
            m.headword.calibration_error(),
            m.headword.log_loss(),
            100.0 * m.full.accuracy(),
            accuracy(&m.citation),
            given,
            accuracy(&m.features),
            share(m.headword.seen),
            share(m.headword.unseen),
            100.0 * m.floor.0,
            100.0 * m.floor.1,
            100.0 * (f.b - f.a),
            100.0 * f.low,
            100.0 * f.high,
            100.0 * m.headword.any_accuracy(),
            100.0 * m.ceiling,
            100.0 * m.on_training.accuracy(),
            100.0 * m.new_root.accuracy(),
            share(m.headword.lemma),
            m.by_entry
                .iter()
                .map(|s| if s.words == 0 {
                    "–".to_string()
                } else {
                    format!("{:.2}% ({})", 100.0 * s.accuracy(), s.words)
                })
                .collect::<Vec<_>>()
                .join(" / "),
            share((m.phrases.forms, m.phrases.right)),
            100.0 * irregular_share,
        ));
    }
    Table {
        heading,
        header: "| | held-out words | forms | top-1 | top-3 | among the candidates | every cell right | calibration error | coding cost (bits per form, at most the form's listing) | lemma in full | principal parts given | 1 / 2 / 3 forms given (words) | features given | seen cells | unseen cells | floor (unseen) | against the floor | any listed form | ceiling among held-out words | on a training word / new root | lemma spelling | own / form-of / alt-of | phrases | irregular lines |",
        rows,
    }
    .put(&mut s, &mut tables);
    let compatible: Vec<(&Facts, &(f64, crate::measure::Comparison))> = measured
        .iter()
        .filter(|m| m.headword.forms > 0)
        .filter_map(|m| Some((m, m.compatible.as_ref()?)))
        .collect();
    if !compatible.is_empty() {
        s.push_str(
            "\n*Compatible with stated length*: the dictionary marks a vowel's length both ways,\n\
             long and short, so a vowel it writes with neither has its length unstated where the\n\
             word's table leaves that vowel bare in every form, and stated where the table marks it\n\
             elsewhere (a circumflex marks it long). An answer that is the dictionary's form but for a\n\
             length mark on a vowel the form leaves bare is compatible with it where the table never\n\
             states that vowel's length otherwise. A second score, for the grammar and the floor alike,\n\
             beside top-1, which stays the score: the forms it adds are not more forms right.\n\n",
        );
        let rows = compatible.iter().map(|(m, (floor, f))| {
            format!(
                "| {} | {:.2}% | {:.2}% | {:.2}% | {:.2}% | {:+.2} ({:+.2}…{:+.2}) |",
                m.name,
                100.0 * m.headword.accuracy(),
                100.0 * m.headword.compatible_accuracy(),
                100.0 * m.floor.0,
                100.0 * floor,
                100.0 * (f.b - f.a),
                100.0 * f.low,
                100.0 * f.high,
            )
        });
        Table {
            heading,
            header: "| | top-1 | compatible with stated length | floor | floor, compatible | against the floor, compatible |",
            rows: rows.collect(),
        }
        .put(&mut s, &mut tables);
    }
    heading = "Where the errors are";
    s.push_str(
        "\n## Where the errors are\n\n\
         The held-out forms the grammar gets wrong from the headword, by what went wrong, as a share\n\
         of them: *class*, the right form is among its answers but another paradigm's comes first;\n\
         *marks*, the right letters but for a mark the spelling folds (a vowel's length, a\n\
         breathing; not a letter written with a combining mark, as a Devanagari vowel sign);\n\
         *accent*, the right letters with the accent wrong; *stem* and *ending*, wrong letters\n\
         inside the stem or after it; *variant*, another of the forms the dictionary lists comes\n\
         first; *homograph*, another dictionary word spelled the same has that form; *gap*, no form\n\
         at all. *By block*: the mean of each group of cells' top-1, so a group of many cells\n\
         doesn't outweigh the rest; a group with fewer than 30 held-out forms is left out of it and\n\
         named below. *Reproduced*: the shipped grammar on the dictionary's own words (at most\n\
         3,000), from the headword; *complete*: of those words' cells, the dictionary's or not, the\n\
         share with a form.\n\n",
    );
    let mut rows = Vec::new();
    for m in measured {
        let errors = &m.headword.errors;
        let wrong: usize = errors.iter().sum();
        let of = |k: crate::measure::Kind| {
            if wrong == 0 {
                return "–".to_string();
            }
            let n = crate::measure::Kind::ALL
                .iter()
                .position(|&x| x == k)
                .and_then(|i| errors.get(i))
                .copied()
                .unwrap_or(0);
            #[allow(clippy::cast_precision_loss)]
            let share = 100.0 * n as f64 / wrong.max(1) as f64;
            format!("{share:.0}%")
        };
        use crate::measure::Kind as K;
        // `part` of `all`, as a percentage; – where there is none.
        let percent = |part: usize, all: usize| {
            #[allow(clippy::cast_precision_loss)]
            let p = 100.0 * part as f64 / all.max(1) as f64;
            if all == 0 {
                "–".to_string()
            } else {
                format!("{p:.2}%")
            }
        };
        let wrong = if m.headword.forms == 0 {
            "–".to_string()
        } else {
            wrong.to_string()
        };
        rows.push(format!(
            "| {} | {wrong} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            m.name,
            of(K::Paradigm),
            of(K::Marks),
            of(K::Accent),
            of(K::Stem),
            of(K::Ending),
            of(K::Variant),
            of(K::Homograph),
            of(K::Gap),
            m.by_block
                .map_or("–".to_string(), |b| format!("{:.2}%", 100.0 * b)),
            percent(m.reproduced.right, m.reproduced.forms),
            percent(m.grammar.complete.1, m.grammar.complete.0),
        ));
    }
    Table {
        heading,
        header: "| | wrong forms | class | marks | accent | stem | ending | variant | homograph | gap | by block | reproduced | complete |",
        rows,
    }
    .put(&mut s, &mut tables);
    let blocks: Vec<String> = measured
        .iter()
        .filter(|m| m.blocks.iter().filter(|(_, b)| b.forms > 0).count() > 1)
        .map(|m| format!("- {}: {}", m.name, blocks(&m.blocks)))
        .collect();
    if !blocks.is_empty() {
        s.push_str("\n*By block*, each group of cells' top-1 and held-out forms:\n\n");
        s.push_str(&blocks.join("\n"));
        s.push('\n');
    }
    s.push_str(
        "\n## The shipped grammar and the scored one\n\n\
         The grammar shipped is learned from every word; the one scored above from all but the\n\
         test and calibration tenths. Their sound laws (each with its tier) and irregular forms,\n\
         side by side; a law one has and the other doesn't is listed below the table.\n\n",
    );
    heading = "The shipped grammar and the scored one";
    let (mut differ, mut rows) = (Vec::new(), Vec::new());
    for m in measured {
        let g = &m.grammar;
        let sides = law_sides(&g.laws, &g.scored_laws);
        let same = sides.iter().filter(|(mark, _)| *mark == '=').count();
        rows.push(format!(
            "| {} | {} / {} | {same} | {} / {} |",
            m.name,
            g.laws.len(),
            g.scored_laws.len(),
            g.stats.irregular_forms,
            g.scored_stats.irregular_forms,
        ));
        let only = |side: char| -> Vec<String> {
            sides
                .iter()
                .filter(|(mark, _)| *mark == side)
                .map(|(_, law)| format!("`{law}`"))
                .collect()
        };
        let (shipped_only, scored_only) = (only('+'), only('−'));
        if !shipped_only.is_empty() || !scored_only.is_empty() {
            let mut line = format!("- {}:", m.name);
            if !shipped_only.is_empty() {
                let _ = write!(
                    line,
                    " only the shipped grammar's: {}.",
                    shipped_only.join(", ")
                );
            }
            if !scored_only.is_empty() {
                let _ = write!(
                    line,
                    " Only the scored grammar's: {}.",
                    scored_only.join(", ")
                );
            }
            differ.push(line);
        }
    }
    Table {
        heading,
        header: "| | sound laws, shipped / scored | the same laws | irregular forms, shipped / scored |",
        rows,
    }
    .put(&mut s, &mut tables);
    if !differ.is_empty() {
        s.push('\n');
        s.push_str(&differ.join("\n"));
        s.push('\n');
    }
    s.push('\n');
    let rows = measured
        .iter()
        .map(|m| format!("| {} | {} | {} |", m.name, m.sizes.0, m.sizes.1));
    Table {
        heading,
        header: "| | lines of grammar | bytes |",
        rows: rows.collect(),
    }
    .put(&mut s, &mut tables);
    (s, tables)
}

/// Each block of cells' top-1 and forms, those with fewer than
/// [`eval::BLOCK_FORMS`] (not in the mean) apart: `name 93.10% (2000), …;
/// under 30 forms: name 50.00% (4)`.
pub fn blocks(blocks: &[(String, Score)]) -> String {
    let each = |few: bool| -> Vec<String> {
        blocks
            .iter()
            .filter(|(_, b)| b.forms > 0 && (b.forms < eval::BLOCK_FORMS) == few)
            .map(|(name, b)| format!("{name} {:.2}% ({})", 100.0 * b.accuracy(), b.forms))
            .collect()
    };
    let (enough, few) = (each(false), each(true));
    let mut out = enough.join(", ");
    if !few.is_empty() {
        if !out.is_empty() {
            out.push_str("; ");
        }
        let _ = write!(
            out,
            "under {} forms (not in the mean): {}",
            eval::BLOCK_FORMS,
            few.join(", ")
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scores_table_says_what_its_numbers_count() {
        let score = |forms, right, words| Score {
            forms,
            right,
            words,
            ..Score::default()
        };
        let comparison = crate::measure::Comparison {
            words: 0,
            forms: 0,
            a: 0.0,
            b: 0.0,
            low: 0.0,
            high: 0.0,
            better: 0,
            worse: 0,
            p: 1.0,
        };
        let grammar = crate::bundle::PartFacts {
            sharpness: flexion::Sharpness::ONE,
            trust: flexion::Trust::FULL,
            stats: Default::default(),
            laws: Vec::new(),
            rules: 0,
            exceptions: 0,
            scored_stats: Default::default(),
            scored_laws: Vec::new(),
            complete: (0, 0),
            closed: false,
            citation: false,
            features: false,
            stated: false,
            by_tenth: false,
            blocks: Vec::new(),
        };
        let measured = Facts {
            name: "noun".into(),
            held_out: 40,
            full: score(100, 50, 40),
            headword: score(100, 50, 40),
            interval: (0.4, 0.6),
            citation: None,
            features: None,
            // Fewer words with each form more given: a word needs one left.
            given: vec![score(90, 45, 40), score(60, 30, 30), score(20, 10, 10)],
            floor: (0.5, 0.5),
            against_floor: comparison,
            compatible: None,
            ceiling: 1.0,
            on_training: score(0, 0, 0),
            new_root: score(0, 0, 0),
            by_entry: [score(0, 0, 0), score(0, 0, 0), score(0, 0, 0)],
            phrases: score(0, 0, 0),
            by_block: None,
            blocks: Vec::new(),
            reproduced: score(0, 0, 0),
            left_out: None,
            grammar,
            sizes: (0, 0),
        };
        // A k with no form scored is no accuracy, beside one with some or
        // in a row of none.
        let some = Facts {
            name: "verb".into(),
            given: vec![score(2, 1, 1), score(0, 0, 0), score(0, 0, 0)],
            ..measured.clone()
        };
        let none = Facts {
            name: "adjective".into(),
            given: vec![score(0, 0, 0); 3],
            ..measured.clone()
        };
        let (text, tables) = report(&[measured, some, none]);
        // Each table has a row per part of speech.
        assert!(tables.iter().all(|t| t.rows.len() == 3));
        let header = text.lines().find(|l| l.contains("| held-out words |"));
        let header = header.unwrap_or_default();
        for column in [
            "| coding cost (bits per form, at most the form's listing) |",
            "| 1 / 2 / 3 forms given (words) |",
            "| ceiling among held-out words |",
        ] {
            assert!(header.contains(column), "{column}");
        }
        assert!(!text.contains("log loss") && !text.contains("homograph ceiling"));
        assert!(text.contains("| 50.00 (40) / 50.00 (30) / 50.00 (10) |"));
        let scores = tables
            .iter()
            .find(|t| t.header.contains("| held-out words |"));
        let rows = scores.map_or(&[][..], |t| &t.rows);
        let row = |part: &str| {
            rows.iter()
                .find(|l| l.starts_with(part))
                .map_or("", |r| r.as_str())
        };
        assert!(row("| verb |").contains("| 50.00 (1) / – (0) / – (0) |"));
        assert!(row("| adjective |").contains("| – (0) / – (0) / – (0) |"));
        assert!(text.contains("*Ceiling among held-out words*"));
        // Listing a form costs its letters and its end (`eval::listing_bits`).
        let legend = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(legend.contains("(5 bits per letter plus 5 for the form's end)"));
        assert_eq!(flexion_learn::eval::listing_bits("a"), 10.0);
    }
}
