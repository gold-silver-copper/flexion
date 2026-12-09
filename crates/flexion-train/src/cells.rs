//! A part of speech's cells: every group's feature product, numbered in
//! declaration order, and the mapping from Wiktionary tags to cells.

use crate::spec::{Feature, Language, PartOfSpeech};

pub struct Cells<'a> {
    pub groups: Vec<GroupCells<'a>>,
    pub total: usize,
}

/// A part of speech's cells together with its resolved lemma and citation
/// cell indices: validated once at the boundary.
pub(crate) struct ResolvedCells<'a> {
    pub cells: Cells<'a>,
    pub lemma: Option<usize>,
    pub citation: Vec<usize>,
}

impl<'a> ResolvedCells<'a> {
    pub(crate) fn new(lang: &'a Language, part: &'a PartOfSpeech) -> Result<Self, String> {
        let cells = Cells::new(lang, part)?;
        let find = |kind, &(g, ref v): &(&str, Vec<&str>)| {
            cells
                .find(g, v)
                .ok_or_else(|| format!("{}: no {kind} cell {g} {v:?}", part.name))
        };
        Ok(Self {
            lemma: part.lemma.as_ref().map(|r| find("lemma", r)).transpose()?,
            citation: part
                .citation
                .iter()
                .map(|r| find("citation", r))
                .collect::<Result<_, _>>()?,
            cells,
        })
    }
}

pub struct GroupCells<'a> {
    pub name: &'static str,
    pub offset: usize,
    pub features: Vec<&'a Feature>,
    pub group: &'a crate::spec::Group,
}

impl GroupCells<'_> {
    pub fn len(&self) -> usize {
        self.features.iter().map(|f| f.values.len()).product()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The cell index for one value index per feature.
    pub fn index(&self, values: &[usize]) -> usize {
        let mut i = 0;
        for (f, v) in self.features.iter().zip(values) {
            i = i * f.values.len() + v;
        }
        self.offset + i
    }

    /// Value indices of a cell inside this group.
    pub fn values(&self, cell: usize) -> Vec<usize> {
        let mut rest = cell.saturating_sub(self.offset);
        let mut out = vec![0; self.features.len()];
        for (slot, f) in out.iter_mut().zip(&self.features).rev() {
            let n = f.values.len().max(1);
            *slot = rest % n;
            rest /= n;
        }
        out
    }
}

impl<'a> Cells<'a> {
    /// Top-1 by group of cells, each with its name (see [`crate::eval::by_block`]).
    pub fn by_block(
        &self,
        outcomes: &[crate::eval::Outcome],
    ) -> (Option<f64>, Vec<(String, crate::eval::Score)>) {
        let blocks: Vec<std::ops::Range<usize>> = self
            .groups
            .iter()
            .map(|g| g.offset..g.offset + g.len())
            .collect();
        let (mean, scores) = crate::eval::by_block(outcomes, &blocks);
        let names = self.groups.iter().map(|g| g.name.to_string());
        (mean, names.zip(scores).collect())
    }

    pub fn new(lang: &'a Language, pos: &'a PartOfSpeech) -> Result<Cells<'a>, String> {
        let mut groups = Vec::new();
        let mut offset: usize = 0;
        for g in &pos.groups {
            let features = g
                .features
                .iter()
                .map(|f| lang.feature(f).ok_or(format!("unknown feature {f}")))
                .collect::<Result<Vec<_>, _>>()?;
            let len = features
                .iter()
                .try_fold(1usize, |acc, f| acc.checked_mul(f.values.len()))
                .filter(|&n| n <= usize::from(u16::MAX))
                .ok_or_else(|| format!("{}: group {} cell count overflows", pos.name, g.name))?;
            let next = offset
                .checked_add(len)
                .filter(|&n| n <= usize::from(u16::MAX))
                .ok_or_else(|| format!("{}: total cell count overflows", pos.name))?;
            groups.push(GroupCells {
                name: g.name,
                offset,
                features,
                group: g,
            });
            offset = next;
        }
        Ok(Cells {
            groups,
            total: offset,
        })
    }

    pub fn find(&self, group: &str, values: &[&str]) -> Option<usize> {
        let g = self.groups.iter().find(|g| g.name == group)?;
        if values.len() != g.features.len() {
            return None;
        }
        let idx = g
            .features
            .iter()
            .zip(values)
            .map(|(f, v)| f.values.iter().position(|x| x.name == *v))
            .collect::<Option<Vec<_>>>()?;
        Some(g.index(&idx))
    }

    /// Every cell a form with these tags fills, in the groups `wanted`
    /// accepts.
    pub fn match_tags(
        &self,
        tags: &[String],
        wanted: &dyn Fn(&crate::spec::Group) -> bool,
    ) -> Vec<usize> {
        let has = |t: &str| tags.iter().any(|x| x == t);
        let mut out = Vec::new();
        for g in &self.groups {
            let spec = g.group;
            if !wanted(spec) {
                continue;
            }
            if !spec.all.iter().all(|t| has(t))
                || (!spec.any.is_empty() && !spec.any.iter().any(|t| has(t)))
                || spec.none.iter().any(|t| has(t))
            {
                continue;
            }
            let mut choices: Vec<Vec<usize>> = Vec::new();
            for f in &g.features {
                let mut vals: Vec<usize> = f
                    .values
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| v.all.iter().all(|t| has(t)) && !v.none.iter().any(|t| has(t)))
                    .map(|(i, _)| i)
                    .collect();
                if vals.is_empty() && f.unspecified_means_all {
                    let mentions_any = f.values.iter().any(|v| v.all.iter().any(|t| has(t)));
                    if !mentions_any {
                        vals = (0..f.values.len()).collect();
                    }
                }
                choices.push(vals);
            }
            if choices.iter().any(Vec::is_empty) {
                continue;
            }
            out.extend(combinations(choices).iter().map(|vals| g.index(vals)));
        }
        out
    }
}

/// Every way of taking one of each of `choices`, in order.
pub fn combinations(choices: impl IntoIterator<Item = Vec<usize>>) -> Vec<Vec<usize>> {
    let mut combos: Vec<Vec<usize>> = vec![Vec::new()];
    for c in choices {
        combos = combos
            .into_iter()
            .flat_map(|prefix| c.iter().map(move |&v| [prefix.as_slice(), &[v]].concat()))
            .collect();
    }
    combos
}
