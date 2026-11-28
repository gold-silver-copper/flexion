//! Streaming Universal Dependencies CoNLL-U reader.
//!
//! Parses standard CoNLL-U v2 files (`# sent_id`, `# text`, word tokens `1`,
//! multiword token ranges `1-2`, and skips enhanced empty nodes `1.1`) without
//! panicking or allocating regexes.

use flexion::{Feats, Upos, parse_feats};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// One multiword token range (`1-2\tdel\t...`) covering word IDs `start..=end`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Multiword {
    pub start: u32,
    pub end: u32,
    pub form: String,
    pub misc: String,
}

/// One syntactic word line in a CoNLL-U sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub id: u32,
    pub form: String,
    pub lemma: String,
    pub upos: Upos,
    pub xpos: String,
    pub feats: Feats,
    pub head: Option<u32>,
    pub deprel: String,
    pub misc: String,
}

/// One CoNLL-U sentence.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sentence {
    pub sent_id: Option<String>,
    pub text: Option<String>,
    pub tokens: Vec<Token>,
    pub multiword: Vec<Multiword>,
}

/// Stream CoNLL-U sentences from a [`BufRead`], stopping after `limit`
/// sentences when `Some`.
pub fn read_reader<R: BufRead>(reader: R, limit: Option<usize>) -> Result<Vec<Sentence>, String> {
    let mut sentences = Vec::new();
    let mut cur = Sentence::default();

    for (idx, line) in reader.lines().enumerate() {
        let line_no = idx + 1;
        let line = line.map_err(|e| format!("line {line_no}: {e}"))?;
        let trimmed = line.trim_end_matches(['\r', '\n']);

        if trimmed.is_empty() {
            if !cur.tokens.is_empty() {
                sentences.push(std::mem::take(&mut cur));
                if limit.is_some_and(|n| sentences.len() >= n) {
                    return Ok(sentences);
                }
            } else {
                cur = Sentence::default();
            }
            continue;
        }

        if let Some(comment) = trimmed.strip_prefix('#') {
            let comment = comment.trim();
            if let Some(id) = comment.strip_prefix("sent_id")
                && let Some((_, val)) = id.split_once('=')
            {
                cur.sent_id = Some(val.trim().to_string());
            } else if let Some(text) = comment.strip_prefix("text")
                && let Some((_, val)) = text.split_once('=')
            {
                cur.text = Some(val.trim().to_string());
            }
            continue;
        }

        let cols: Vec<&str> = trimmed.split('\t').collect();
        if cols.len() != 10 {
            return Err(format!(
                "line {line_no}: expected 10 tab-separated columns, found {}",
                cols.len()
            ));
        }

        let id_col = cols.first().copied().unwrap_or("");
        // Empty nodes (`1.1`) belong only to enhanced UD graphs.
        if id_col.contains('.') {
            continue;
        }

        // Multiword token range (`1-2`).
        if let Some((a, b)) = id_col.split_once('-') {
            let start: u32 = a
                .parse()
                .map_err(|_| format!("line {line_no}: bad MWT start id {id_col:?}"))?;
            let end: u32 = b
                .parse()
                .map_err(|_| format!("line {line_no}: bad MWT end id {id_col:?}"))?;
            cur.multiword.push(Multiword {
                start,
                end,
                form: cols.get(1).copied().unwrap_or("").to_string(),
                misc: cols.get(9).copied().unwrap_or("").to_string(),
            });
            continue;
        }

        let id: u32 = id_col
            .parse()
            .map_err(|_| format!("line {line_no}: bad token id {id_col:?}"))?;
        let form = cols.get(1).copied().unwrap_or("").to_string();
        let lemma_col = cols.get(2).copied().unwrap_or("_");
        let lemma = if lemma_col == "_" {
            form.clone()
        } else {
            lemma_col.to_string()
        };
        let upos_col = cols.get(3).copied().unwrap_or("_");
        let upos = Upos::parse(upos_col)
            .ok_or_else(|| format!("line {line_no}: unknown UPOS {upos_col:?}"))?;
        let xpos = cols.get(4).copied().unwrap_or("_").to_string();
        let feats = parse_feats(cols.get(5).copied().unwrap_or("_"));
        let head_col = cols.get(6).copied().unwrap_or("_");
        let head = if head_col == "_" {
            None
        } else {
            Some(
                head_col
                    .parse::<u32>()
                    .map_err(|_| format!("line {line_no}: bad HEAD {head_col:?}"))?,
            )
        };
        let deprel = cols.get(7).copied().unwrap_or("_").to_string();
        let misc = cols.get(9).copied().unwrap_or("_").to_string();

        cur.tokens.push(Token {
            id,
            form,
            lemma,
            upos,
            xpos,
            feats,
            head,
            deprel,
            misc,
        });
    }

    if !cur.tokens.is_empty() && limit.is_none_or(|n| sentences.len() < n) {
        sentences.push(cur);
    }

    Ok(sentences)
}

/// Read all CoNLL-U sentences from a file on disk.
pub fn read_file(path: &Path, limit: Option<usize>) -> Result<Vec<Sentence>, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    read_reader(BufReader::new(file), limit).map_err(|e| format!("{}: {e}", path.display()))
}

/// Parse CoNLL-U text directly from a string slice.
pub fn parse_str(text: &str) -> Result<Vec<Sentence>, String> {
    read_reader(std::io::Cursor::new(text.as_bytes()), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mwt_empty_nodes_comments_and_feats() -> Result<(), String> {
        let sample = "\
# sent_id = s1
# text = del libro
1-2\tdel\t_\t_\t_\t_\t_\t_\t_\t_
1\tde\tde\tADP\t_\t_\t3\tcase\t_\t_
2\tel\tel\tDET\t_\tDefinite=Def|Gender=Masc|Number=Sing\t3\tdet\t_\t_
2.1\tfue\tser\tVERB\t_\t_\t_\t_\t_\t_
3\tlibro\tlibro\tNOUN\t_\tNumber=Sing|Gender=Masc\t0\troot\t_\tSpaceAfter=No
";
        let sents = parse_str(sample)?;
        assert_eq!(sents.len(), 1);
        let s = &sents[0];
        assert_eq!(s.sent_id.as_deref(), Some("s1"));
        assert_eq!(s.text.as_deref(), Some("del libro"));
        assert_eq!(s.multiword.len(), 1);
        assert_eq!(s.multiword[0].start, 1);
        assert_eq!(s.multiword[0].end, 2);
        assert_eq!(s.tokens.len(), 3);
        assert_eq!(s.tokens[2].lemma, "libro");
        assert_eq!(s.tokens[2].upos, Upos::Noun);
        assert_eq!(
            s.tokens[2].feats,
            vec![
                ("Gender".into(), "Masc".into()),
                ("Number".into(), "Sing".into())
            ]
        );
        Ok(())
    }

    #[test]
    fn malformed_column_count_reports_line_error() {
        let err = parse_str("1\tbroken\tNOUN\n").expect_err("must fail");
        assert!(err.contains("line 1"));
    }
}
