//! How a language writes: which letters carry a syllable, how stress is
//! marked, and how a typed word is read into letters and stress.

use unicode_normalization::UnicodeNormalization;

/// A language's writing conventions, as far as inflection needs them.
///
/// Built as a `const` in a generated crate; nothing is computed before use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Orthography<'a> {
    /// Fold case on lookup and restore the caller's casing on output.
    /// `None` preserves case as written; `Some(&[])` uses Unicode defaults;
    /// `Some(pairs)` overrides specific `(uppercase, lowercase)` pairs in both
    /// directions (e.g. Turkish `&[('İ', 'i'), ('I', 'ı')]`).
    pub case: Option<&'a [(char, char)]>,
    /// Every letter that carries a syllable, with whatever marks it keeps
    /// once stress marks are read off (Greek `ἀ` is a vowel).
    pub vowels: &'a str,
    /// The combining marks that write stress, one per kind of stress (the
    /// Russian acute; the Greek acute and circumflex).
    pub stress_marks: &'a str,
    /// Letters written with a stress mark built in, as `(letter, the letter
    /// without it, kind)`: Greek `ά` is `('ά', 'α', 0)`.
    pub stressed: &'a [(char, char, u8)],
    /// Letters that are always stressed and never take the mark (Russian `ё`).
    pub implicit: &'a str,
    /// Combining marks that are read and dropped (a secondary-stress grave).
    pub dropped: &'a str,
    /// Whether a word of one syllable is written with its stress mark.
    pub mark_monosyllables: bool,
    /// Letters a lookup reads as another, sorted: a letter with a length
    /// mark as the letter without it (Latin `ā` as `a`), Russian `ё` as `е`,
    /// Greek `ἀ` as `α`. A caller may type either.
    pub folded: &'a [(char, char)],
    /// The law that limits where the accent falls, where the language has
    /// one (Ancient Greek).
    pub prosody: Option<crate::Prosody<'a>>,
    /// Combining marks written only on a word's first letter or its first
    /// vowels (Greek breathings): behind a consonant of the word they go
    /// (`ὑπἔκρυπτον` is `ὑπέκρυπτον`, `προοἰσθήσεσθαι` `προοισθήσεσθαι`).
    pub initial: &'a str,
}

/// Where a word is stressed: its `vowel`-th vowel from the start (from 0),
/// with the stress mark of kind `kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Stress {
    pub vowel: u8,
    pub kind: u8,
}

/// How the caller capitalized a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Casing {
    #[default]
    Lower,
    /// First letter capital (`Haus`).
    Title,
    /// Every letter capital (`HAUS`).
    Upper,
}

/// A word as read: its letters (no stress marks; lowercase where the
/// language folds case), where it is stressed, and how it was capitalized.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Written {
    pub letters: String,
    pub stress: Option<Stress>,
    pub casing: Casing,
}

impl Orthography<'_> {
    /// Whether this orthography folds case on lookup.
    pub const fn folds_case(&self) -> bool {
        self.case.is_some()
    }

    /// Lowercase one scalar according to [`Self::case`].
    pub fn lower_char(&self, c: char) -> char {
        let Some(pairs) = self.case else {
            return c;
        };
        if let Some(&(_, low)) = pairs.iter().find(|&&(up, _)| up == c) {
            return low;
        }
        lower(c)
    }

    fn lower_text(&self, s: &str) -> String {
        let Some(pairs) = self.case else {
            return s.to_string();
        };
        if pairs.is_empty() || !s.chars().any(|c| pairs.iter().any(|&(up, _)| up == c)) {
            return s.to_lowercase();
        }
        s.chars()
            .map(|c| {
                pairs
                    .iter()
                    .find(|&&(up, _)| up == c)
                    .map_or(c, |&(_, low)| low)
            })
            .collect::<String>()
            .to_lowercase()
    }

    /// NFC-compose `s` and fold case when [`Self::case`] is `Some`.
    ///
    /// Unlike [`Self::read`], this preserves dictionary spelling marks and does
    /// not perform lookup-only letter folding.
    pub fn lowercase_str(&self, s: &str) -> String {
        self.lower_text(&nfc(s))
    }

    /// `word` (lowercase) written in `casing`, honoring [`Self::case`] overrides
    /// in reverse (`lowercase` → `uppercase`) after NFC composition.
    pub fn recase(&self, word: &str, casing: Casing) -> String {
        let pairs = self.case.unwrap_or(&[]);
        let upper = |c: char| -> String {
            match pairs.iter().find(|&&(_, low)| low == c) {
                Some(&(up, _)) => up.to_string(),
                None => c.to_uppercase().collect(),
            }
        };
        match casing {
            Casing::Lower => word.to_string(),
            Casing::Upper => nfc(word).chars().map(upper).collect(),
            Casing::Title => {
                let composed = nfc(word);
                let mut chars = composed.chars();
                chars.next().map_or_else(String::new, |first| {
                    format!("{}{}", upper(first), chars.as_str())
                })
            }
        }
    }

    /// Whether `c` carries a syllable.
    pub fn is_vowel(&self, c: char) -> bool {
        self.vowels.contains(c)
    }

    /// The letter in [`Self::folded`] that `c` maps to, or `c` itself.
    fn fold_table(&self, c: char) -> char {
        match self.folded.binary_search_by_key(&c, |e| e.0) {
            Ok(i) => self.folded.get(i).map_or(c, |e| e.1),
            Err(_) => c,
        }
    }

    /// If `c` is an unknown precomposed character carrying a non-stress mark
    /// from [`Self::dropped`] (such as Latin `ĭ` or Russian `ѐ`) and stripping
    /// those marks leaves a single NFC character, return that character.
    pub(crate) fn strip_dropped_char(&self, c: char) -> Option<char> {
        if c.is_ascii()
            || self.dropped.is_empty()
            || unicode_normalization::char::is_combining_mark(c)
            || self.is_vowel(c)
            || self.stressed.iter().any(|e| e.0 == c)
            || self.folded.binary_search_by_key(&c, |e| e.0).is_ok()
        {
            return None;
        }
        let drop_mark = |m: char| self.dropped.contains(m) && !self.stress_marks.contains(m);
        if !c.nfd().any(drop_mark) {
            return None;
        }
        let mut out = c.nfd().filter(|&m| !drop_mark(m)).nfc();
        match (out.next(), out.next()) {
            (Some(x), None) => Some(x),
            _ => None,
        }
    }

    /// The letter a lookup reads `c` as (see [`Orthography::folded`]),
    /// also stripping precomposed non-stress [`Self::dropped`] marks so
    /// pattern and key matching agree with [`Self::read`].
    pub fn fold(&self, c: char) -> char {
        let folded = self.fold_table(c);
        if folded != c {
            folded
        } else {
            self.strip_dropped_char(c).map_or(c, |x| self.fold_table(x))
        }
    }

    /// The key a word is looked up by: its letters, folded.
    pub fn key(&self, letters: &str) -> String {
        letters.chars().map(|c| self.fold(c)).collect()
    }

    /// Whether `self.key(letters) == key`, without allocating on the common path.
    pub(crate) fn key_eq(&self, letters: &str, key: &str) -> bool {
        if self.folded.is_empty() && self.dropped.is_empty() {
            letters == key
        } else if letters.chars().map(|c| self.fold(c)).eq(key.chars()) {
            true
        } else if !self.dropped.is_empty() && !letters.is_ascii() {
            self.strip_precomposed_dropped(letters)
                .chars()
                .map(|c| self.fold(c))
                .eq(key.chars())
        } else {
            false
        }
    }

    /// Strip any mark in [`Self::dropped`] that NFC precomposed into `c` when
    /// `c` itself is not a recognized vowel, stressed letter, or folded letter
    /// (for example, Russian `ѐ`/`ѝ` or Latin `ă`/`ŏ` when `\u{300}`/`\u{306}`
    /// is dropped, while preserving Latin `ō` and Russian `ё`).
    pub(crate) fn strip_precomposed_dropped(&self, word: &str) -> String {
        if word.is_ascii()
            && (self.dropped.is_empty() || !self.dropped.chars().any(|c| c.is_ascii()))
        {
            return word.to_string();
        }
        let base = nfc(word);
        if self.dropped.is_empty() {
            return base;
        }
        let known = |c: char| {
            self.is_vowel(c)
                || self.stressed.iter().any(|e| e.0 == c)
                || self.folded.binary_search_by_key(&c, |e| e.0).is_ok()
        };
        let drop_mark = |m: char| self.dropped.contains(m) && !self.stress_marks.contains(m);
        let strip_char = |c: char| {
            !unicode_normalization::char::is_combining_mark(c)
                && !known(c)
                && c.nfd().any(drop_mark)
        };
        if !base.chars().any(|c| drop_mark(c) || strip_char(c)) {
            return base;
        }
        let mut out = String::with_capacity(base.len());
        for c in base.chars() {
            if drop_mark(c) {
                continue;
            }
            if strip_char(c) {
                out.extend(c.nfd().filter(|&m| !drop_mark(m)).nfc());
            } else {
                out.push(c);
            }
        }
        nfc(&out)
    }

    /// Bind `pattern` to `word` with `same`, normalizing precomposed non-stress
    /// [`Self::dropped`] marks in `pattern` first so cluster-level reductions
    /// (such as `~ѐ\u{308}` → `~ё`) match [`Self::read`] output.
    pub(crate) fn bind_pattern<'w>(
        &self,
        pattern: &str,
        word: &'w str,
        same: impl Fn(char, char) -> bool + Copy,
    ) -> Option<Vec<&'w str>> {
        if self.dropped.is_empty() {
            crate::pattern::bind_by(pattern, word, same)
        } else {
            let pat = self.strip_precomposed_dropped(pattern);
            crate::pattern::bind_by(&pat, word, same)
        }
    }

    /// `word` in Unicode's composed form (NFC), a mark a lookup ignores
    /// that can't join its letter joining it without the letter's own (`ᾰ`
    /// with a breathing, which no character writes, is `ἀ`), so that each
    /// letter is one character. Not a mark reading drops (Latin `ō̆`, its
    /// length unsure, is `ō`, not `ŏ`), and not a stress mark or stress alias
    /// (Greek `ᾱ\u{300}` keeps its macron rather than folding to `ὰ`).
    fn compose(&self, word: &str, strip_dropped: bool, keep_stress: bool) -> String {
        let base = if strip_dropped {
            self.strip_precomposed_dropped(word)
        } else {
            nfc(word)
        };
        let joinable = |m: char| {
            unicode_normalization::char::is_combining_mark(m)
                && !self.stress_marks.contains(m)
                && !self.dropped.contains(m)
        };
        // Nothing to join: no letter folds (so none is ever replaced), or the
        // word is composed with no mark that could join.
        if self.folded.is_empty() || !base.chars().any(joinable) {
            return base;
        }
        let is_stressed = |x: char| self.stressed.iter().any(|e| e.0 == x);
        let mut out = String::with_capacity(base.len());
        let mut chars = base.chars().peekable();
        let mut changed = false;
        while let Some(c) = chars.next() {
            let joined = chars.peek().filter(|&&m| joinable(m)).and_then(|&m| {
                let plain = self.fold_table(c);
                let mut one = [plain, m].into_iter().nfc();
                match (plain != c, one.next(), one.next()) {
                    (true, Some(x), None) if !keep_stress || !is_stressed(x) => Some(x),
                    _ => None,
                }
            });
            if joined.is_some() {
                chars.next();
                changed = true;
            }
            out.push(joined.unwrap_or(c));
        }
        if changed { nfc(&out) } else { out }
    }

    /// True iff `nfc(kept)` and `nfc(aliased)` agree everywhere except where
    /// `kept` has an uncomposed folded-letter + combining-mark cluster (e.g.
    /// `ᾱ\u{300}` or `ᾱ\u{300}\u{345}`) at the exact position where `aliased`
    /// has its NFC composition over `fold_table(k)` (`ὰ` or `ᾲ`) carrying a
    /// stress alias.
    fn differs_only_by_stress_aliases(&self, kept: &str, aliased: &str) -> bool {
        let kept_nfc = nfc(kept);
        let aliased_nfc = nfc(aliased);
        let mut ks = kept_nfc.chars().peekable();
        let mut as_ = aliased_nfc.chars();
        loop {
            match (ks.next(), as_.next()) {
                (None, None) => return true,
                (Some(k), Some(a)) if k == a => continue,
                (Some(k), Some(a)) => {
                    let plain = self.fold_table(k);
                    if plain == k {
                        return false;
                    }
                    let mut marks = Vec::new();
                    while let Some(&m) = ks
                        .peek()
                        .filter(|&&m| unicode_normalization::char::is_combining_mark(m))
                    {
                        marks.push(m);
                        ks.next();
                    }
                    let Some(&first_mark) = marks.first() else {
                        return false;
                    };
                    if self.stress_marks.contains(first_mark) || self.dropped.contains(first_mark) {
                        return false;
                    }
                    let mut first_comp = [plain, first_mark].into_iter().nfc();
                    let is_alias = matches!(
                        (first_comp.next(), first_comp.next()),
                        (Some(x), None) if self.stressed.iter().any(|e| e.0 == x)
                    );
                    if !is_alias {
                        return false;
                    }
                    let mut full = std::iter::once(plain).chain(marks).nfc();
                    if !matches!((full.next(), full.next()), (Some(x), None) if x == a) {
                        return false;
                    }
                }
                _ => return false,
            }
        }
    }

    /// Apply a surface `program` while preserving single-word free stress
    /// aliases (like Greek `ᾱ\u{300}`) when no rule depends on the precomposed
    /// alias (`θεὰ`), yet firing alias rules even when other rules also rewrite
    /// the word.
    fn apply_pre_fold(&self, lower: &str, program: &sound_law::Program<'_>) -> String {
        let kept = self.compose(lower, false, !lower.contains(' '));
        let applied_kept = program.apply(&kept);
        let aliased = self.compose(lower, false, false);
        if aliased == kept {
            return applied_kept;
        }
        let applied_aliased = program.apply(&aliased);
        if self.differs_only_by_stress_aliases(&applied_kept, &applied_aliased) {
            applied_kept
        } else {
            applied_aliased
        }
    }

    /// Stress kind of a standalone combining stress mark (either listed in
    /// [`Self::stress_marks`] directly or forming an entry in [`Self::stressed`]
    /// over `prev`'s unstressed folded base, such as Greek grave alias `\u{300}`
    /// on `ᾱ` or `ᾶ`).
    fn stress_mark_kind(&self, c: char, prev: Option<char>) -> Option<u8> {
        if let Some(kind) = self.stress_marks.chars().position(|m| m == c) {
            return Some(u8::try_from(kind).unwrap_or(0));
        }
        if !unicode_normalization::char::is_combining_mark(c) || self.dropped.contains(c) {
            return None;
        }
        let prev = prev?;
        let plain = self.unstressed(prev, None).map_or(prev, |(p, _)| p);
        let mut one = [self.fold(plain), c].into_iter().nfc();
        match (one.next(), one.next()) {
            (Some(x), None) => self.stressed.iter().find(|e| e.0 == x).map(|e| e.2),
            _ => None,
        }
    }

    /// How many vowels `letters` has.
    pub fn vowel_count(&self, letters: &str) -> usize {
        letters.chars().filter(|&c| self.is_vowel(c)).count()
    }

    /// Read a typed word, however its letters and marks are composed (it is
    /// read in Unicode's composed form, NFC): stress marks become
    /// [`Written::stress`], letters are lowercased where the language folds
    /// case. A phrase (Greek `λελυμένος ὦ`) keeps its words' marks as
    /// written: each word's accent is its own (the participle's on `-μέν-`,
    /// the auxiliary's), none a rule places.
    pub fn read(&self, word: &str) -> Written {
        self.read_with(word, None)
    }

    /// [`Orthography::read`] `word` after `pre_fold` rewrites it, so that a
    /// spelling of several letters (Old Church Slavonic `ꙋ` for `оу`) is
    /// folded before its vowels are counted and its stress placed. Input is
    /// NFC-composed, lowercased when [`Self::case`] is `Some`, and lookup-composed
    /// before `pre_fold` runs, while [`Written::casing`] reflects the original input.
    pub fn read_with(&self, word: &str, pre_fold: Option<&sound_law::Program<'_>>) -> Written {
        let original = nfc(word);
        let casing = casing(&original);
        // Lowercase first so uppercase letters (including Greek `Ᾰ\u{313}`,
        // `Ἄδωνις`, and OCS `Ꙋ`) enter lookup composition and pre-fold laws
        // on the same lowercase footing as lowercase input.
        let lower = self.lower_text(&original);
        let folded = match pre_fold {
            Some(program) => {
                let rewritten = self.apply_pre_fold(&lower, program);
                self.compose(&rewritten, true, !rewritten.contains(' '))
            }
            None => self.compose(&lower, true, !lower.contains(' ')),
        };
        let word: &str = &folded;
        if word.contains(' ') {
            let raw: String = word
                .chars()
                .filter(|&c| !self.dropped.contains(c))
                .map(|c| self.lower_char(c))
                .collect();
            return Written {
                letters: self.compose(&raw, false, false),
                stress: None,
                casing,
            };
        }
        // The word's stress is its last stress mark (a compound's head,
        // `мастер-цили́ндр`); marks before it are dropped.
        let is_stressed = |c: char| self.stressed.iter().any(|e| e.0 == c);
        let mut last = None;
        let mut prev_letter = None;
        for (i, c) in word.char_indices() {
            if self.stress_mark_kind(c, prev_letter).is_some() || is_stressed(c) {
                last = Some(i);
            }
            if !unicode_normalization::char::is_combining_mark(c) {
                prev_letter = Some(c);
            }
        }
        let mut letters = String::with_capacity(word.len());
        let mut last_vowel_prefix: Option<usize> = None;
        let mut stress_at: Option<(usize, u8)> = None;
        let mut prev = None;
        let mut needs_recompose = false;
        for (i, c) in word.char_indices() {
            let main = Some(i) == last;
            if let Some(kind) = self.stress_mark_kind(c, prev) {
                // A mark stresses the vowel before it.
                if main && let Some(prefix) = last_vowel_prefix {
                    stress_at = Some((prefix, kind));
                }
                needs_recompose = true;
                continue;
            }
            if self.dropped.contains(c) {
                needs_recompose = true;
                continue;
            }
            let (c, kind) = match self.unstressed(c, letters.chars().next_back()) {
                Some((plain, kind)) => {
                    needs_recompose = true;
                    (plain, main.then_some(kind))
                }
                None => (c, None),
            };
            let c = self.lower_char(c);
            if !unicode_normalization::char::is_combining_mark(c) {
                prev = Some(c);
            }
            let prefix = letters.len();
            letters.push(c);
            if self.is_vowel(c) {
                last_vowel_prefix = Some(prefix);
                if let Some(kind) = kind {
                    stress_at = Some((prefix, kind));
                }
            }
        }
        let stress = stress_at.and_then(|(prefix, kind)| {
            let before = letters.get(..prefix)?;
            let at_and_after = letters.get(prefix..)?;
            let (count, still_vowel) = if needs_recompose {
                (
                    self.vowel_count(&self.compose(before, false, true)),
                    self.compose(at_and_after, false, true)
                        .chars()
                        .next()
                        .is_some_and(|c| self.is_vowel(c)),
                )
            } else {
                (
                    self.vowel_count(before),
                    at_and_after
                        .chars()
                        .next()
                        .is_some_and(|c| self.is_vowel(c)),
                )
            };
            still_vowel
                .then(|| u8::try_from(count).ok().map(|vowel| Stress { vowel, kind }))
                .flatten()
        });
        if needs_recompose {
            letters = self.compose(&letters, false, true);
        }
        // A letter like `ё` stresses a word that marks none.
        let implicit = || {
            let at = letters.find(|c| self.implicit.contains(c))?;
            let vowel = u8::try_from(self.vowel_count(letters.get(..at)?)).ok()?;
            Some(Stress { vowel, kind: 0 })
        };
        let stress = stress.or_else(implicit);
        Written {
            letters,
            stress,
            casing,
        }
    }

    /// The letter a stressed letter `c` is without its stress mark, and the
    /// mark's kind: its first reading, or one that closes a diphthong with
    /// the letter `before` it (Greek `ῦ` is a long `ῡ`, but in `οῦ` the
    /// diphthong `ου`).
    fn unstressed(&self, c: char, before: Option<char>) -> Option<(char, u8)> {
        let mut readings = self.stressed.iter().filter(|e| e.0 == c);
        let first = readings.next()?;
        let closes = |plain: char| {
            let (Some(before), Some(p)) = (before, &self.prosody) else {
                return false;
            };
            p.diphthongs.iter().any(|d| {
                let mut letters = d.chars();
                (letters.next(), letters.next(), letters.next())
                    == (Some(before), Some(plain), None)
            })
        };
        let e = readings.find(|e| closes(e.1)).unwrap_or(first);
        Some((e.1, e.2))
    }

    /// Write `letters` with `stress` marked (if the language marks it and the
    /// word has enough syllables) in `casing`.
    pub fn write(&self, letters: &str, stress: Option<Stress>, casing: Casing) -> String {
        let mut out = String::with_capacity(letters.len().saturating_add(2));
        let marked = stress.filter(|_| {
            !self.stress_marks.is_empty()
                && (self.mark_monosyllables || self.vowel_count(letters) > 1)
        });
        // No mark to write: the letters as they are, recased.
        if marked.is_none() {
            return match casing {
                Casing::Lower => self.initial_only(letters),
                _ => self.initial_only(&self.recase(letters, casing)),
            };
        }
        let mut vowel: usize = 0;
        for c in letters.chars() {
            let is_vowel = self.is_vowel(c);
            match marked {
                Some(s)
                    if is_vowel && usize::from(s.vowel) == vowel && !self.implicit.contains(c) =>
                {
                    match self.stressed.iter().find(|e| e.1 == c && e.2 == s.kind) {
                        Some(&(composed, _, _)) => out.push(composed),
                        None => {
                            out.push(c);
                            if let Some(m) = self.stress_marks.chars().nth(usize::from(s.kind)) {
                                out.push(m);
                            }
                        }
                    }
                }
                _ => out.push(c),
            }
            if is_vowel {
                vowel = vowel.saturating_add(1);
            }
        }
        self.initial_only(&self.recase(&out, casing))
    }

    /// `word` without the [`Orthography::initial`] marks written behind a
    /// consonant of it.
    pub fn initial_only(&self, word: &str) -> String {
        let composed = nfc(word);
        if self.initial.is_empty() || !composed.nfd().any(|c| self.initial.contains(c)) {
            return composed;
        }
        let is_v = |ch: char| self.is_vowel(ch) || self.is_vowel(ch.nfd().next().unwrap_or(ch));
        let (mut letters, mut consonant) = (0usize, false);
        let mut out = String::with_capacity(composed.len());
        for c in composed.chars() {
            if unicode_normalization::char::is_combining_mark(c) {
                if !(self.initial.contains(c) && consonant && letters > 1) {
                    out.push(c);
                }
                continue;
            }
            if c.is_alphabetic() {
                letters += 1;
                let vowel = match self.case {
                    Some(_) => is_v(self.lower_char(c)),
                    None => is_v(c) || is_v(lower(c)),
                };
                consonant |= !vowel;
            } else {
                (letters, consonant) = (0, false);
            }
            if consonant && letters > 1 {
                out.extend(c.nfd().filter(|m| !self.initial.contains(*m)));
            } else {
                out.push(c);
            }
        }
        out.nfc().collect()
    }
}

/// An orthographic and typographical recension over a shared core grammar
/// (for example, Synodal Church Slavonic print over normalized OCS), with
/// optional abbreviation expansions and lexical/inflectional overrides.
#[derive(Debug, Clone)]
pub struct Recension<'a> {
    pub name: &'a str,
    pub orthography: Orthography<'a>,
    /// Rewrite normalized core forms into recension surface spelling.
    pub to_surface: sound_law::Program<'a>,
    /// Rewrite recension surface spelling back to normalized core spelling.
    pub from_surface: sound_law::Program<'a>,
    /// Surface abbreviation (e.g. titla) -> normalized expansion. Multiple
    /// entries for the same surface key represent ambiguous expansions.
    pub abbreviations: &'a [(&'a str, &'a str)],
    /// Corpus-backed `(lemma_key, cell, surface_override)` overrides that
    /// supersede `to_surface` for recension-specific inflections.
    pub overrides: &'a [(&'a str, u16, &'a str)],
}

impl Recension<'_> {
    /// A normalized core form in the recension's spelling.
    pub fn surface(&self, normalized: &str) -> String {
        self.to_surface.apply(normalized)
    }

    /// `lemma_key`'s form in `cell`, normalized `normalized`, in the
    /// recension's spelling: its override if it has one.
    pub fn surface_for(&self, lemma_key: &str, cell: u16, normalized: &str) -> String {
        self.overrides
            .iter()
            .find(|&&(k, c, _)| k == lemma_key && c == cell)
            .map_or_else(|| self.surface(normalized), |&(_, _, s)| s.to_string())
    }

    /// The normalized forms a surface spelling may stand for: every distinct
    /// expansion of an abbreviation, in order, else its one rewriting. Input
    /// is NFC-composed and (when [`Orthography::case`] is `Some`) lowercased
    /// before abbreviation matching and `from_surface` rewriting; abbreviation
    /// matching also ignores stress marks and [`Orthography::dropped`] marks
    /// (keeping titla intact).
    pub fn normalize(&self, surface: &str) -> Vec<String> {
        let strip = |canonical: &str| -> String {
            let mut prev = None;
            let mut out = String::with_capacity(canonical.len());
            for c in canonical.chars() {
                if self.orthography.stress_mark_kind(c, prev).is_some()
                    || self.orthography.dropped.contains(c)
                {
                    continue;
                }
                let base = self
                    .orthography
                    .stressed
                    .iter()
                    .find(|&&(p, _, _)| p == c)
                    .map_or(c, |&(_, base, _)| base);
                if !unicode_normalization::char::is_combining_mark(base) {
                    prev = Some(base);
                }
                out.push(base);
            }
            self.orthography.compose(&out, false, true)
        };
        let canonical = |s: &str| {
            let lower = self.orthography.lowercase_str(s);
            self.orthography
                .compose(&lower, false, !lower.contains(' '))
        };
        let lower_surface = self.orthography.lowercase_str(surface);
        let single_word = !lower_surface.contains(' ');
        let key = self.orthography.compose(&lower_surface, false, single_word);
        let akey = strip(&self.orthography.strip_precomposed_dropped(&key));
        let aliased_akey = single_word.then(|| {
            let ak = self.orthography.compose(&lower_surface, false, false);
            strip(&self.orthography.strip_precomposed_dropped(&ak))
        });
        let mut out: Vec<String> = Vec::new();
        for &(abbr, expansion) in self.abbreviations {
            let exact =
                strip(&self.orthography.strip_precomposed_dropped(&canonical(abbr))) == akey;
            let aliased = aliased_akey.as_deref().is_some_and(|want| {
                let c =
                    self.orthography
                        .compose(&self.orthography.lowercase_str(abbr), false, false);
                strip(&self.orthography.strip_precomposed_dropped(&c)) == want
            });
            if (exact || aliased) && !out.iter().any(|o| o == expansion) {
                out.push(expansion.to_string());
            }
        }
        if out.is_empty() {
            out.push(
                self.orthography
                    .apply_pre_fold(&lower_surface, &self.from_surface),
            );
        }
        out
    }

    /// Read a surface spelling as the core orthography reads its normalized
    /// form.
    pub fn read(&self, surface: &str) -> Written {
        self.orthography
            .read_with(surface, Some(&self.from_surface))
    }
}

fn lower(c: char) -> char {
    let mut l = c.to_lowercase();
    match (l.next(), l.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}

/// `word` in Unicode's composed form (NFC), copied as it is when it is so
/// already.
fn nfc(word: &str) -> String {
    if word.is_ascii() || unicode_normalization::is_nfc(word) {
        return word.to_string();
    }
    word.nfc().collect()
}

fn casing(word: &str) -> Casing {
    let mut letters = word.chars().filter(|c| c.is_alphabetic());
    match letters.next() {
        Some(first) if first.is_uppercase() => {
            let mut rest = letters.peekable();
            if rest.peek().is_some() && rest.all(char::is_uppercase) {
                Casing::Upper
            } else {
                Casing::Title
            }
        }
        _ => Casing::Lower,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUSSIAN: Orthography<'static> = Orthography {
        case: Some(&[]),
        vowels: "аеёиоуыэюя",
        stress_marks: "\u{301}",
        stressed: &[],
        implicit: "ё",
        dropped: "\u{300}",
        mark_monosyllables: false,
        folded: &[('ё', 'е')],
        prosody: None,
        initial: "",
    };

    #[test]
    fn reads_and_writes_stress() {
        let w = RUSSIAN.read("Соба́ка");
        assert_eq!(w.letters, "собака");
        assert_eq!(w.stress, Some(Stress { vowel: 1, kind: 0 }));
        assert_eq!(w.casing, Casing::Title);
        assert_eq!(RUSSIAN.write(&w.letters, w.stress, w.casing), "Соба́ка");
        // ё is stressed by itself and takes no mark.
        let w = RUSSIAN.read("ёжик");
        assert_eq!(w.stress, Some(Stress { vowel: 0, kind: 0 }));
        assert_eq!(RUSSIAN.write("ёжик", w.stress, Casing::Lower), "ёжик");
        // One syllable: no mark.
        assert_eq!(
            RUSSIAN.write("кот", Some(Stress { vowel: 0, kind: 0 }), Casing::Lower),
            "кот"
        );
        // Typed with е, looked up as the word written with ё.
        assert_eq!(RUSSIAN.key("ёжик"), RUSSIAN.key("ежик"));
    }

    #[test]
    fn every_cased_letter_is_read_lowercase() {
        // A symbol with case (a circled letter), alone and in a phrase.
        assert_eq!(RUSSIAN.read("Ⓐ").letters, "ⓐ");
        assert_eq!(RUSSIAN.read("Ⓐ Ⓑ").letters, "ⓐ ⓑ");
        // A stressed letter whose table names a capital as its plain letter.
        let capital = Orthography {
            vowels: "a",
            stressed: &[('á', 'A', 0)],
            implicit: "",
            folded: &[],
            ..RUSSIAN
        };
        let w = capital.read("bá");
        assert_eq!(w.letters, "ba");
        assert_eq!(w.stress, Some(Stress { vowel: 0, kind: 0 }));
    }

    const OCS: Orthography<'static> = Orthography {
        vowels: "аеиоуъь",
        ..RUSSIAN
    };

    const FOLD: sound_law::Program<'static> =
        crate::laws! { classes {} rules { uk: "ꙋ" => "оу"; uk2: "ѹ" => "оу"; } };

    #[test]
    fn a_pre_fold_of_several_letters_is_read_before_stress_is_placed() {
        for w in ["Соба́ка", "ёжик", "сꙋхо́", "", "а б"] {
            assert_eq!(RUSSIAN.read_with(w, None), RUSSIAN.read(w));
        }
        for w in ["сꙋхо́", "сѹхо́"] {
            let folded = OCS.read_with(w, Some(&FOLD));
            assert_eq!(folded, OCS.read("соухо́"));
            assert_eq!(folded.stress, Some(Stress { vowel: 2, kind: 0 }));
            assert_ne!(OCS.read(w).stress, folded.stress);
        }
        // Capitals and NFD input are composed and case-folded before pre_fold runs,
        // while preserving original casing.
        assert_eq!(OCS.read_with("Ꙋчи́ти", Some(&FOLD)), OCS.read("Оучи́ти"));
        assert_eq!(OCS.read_with("Ꙋхо́", Some(&FOLD)), OCS.read("Оухо́"));
        assert_eq!(OCS.read_with("СꙊХО́", Some(&FOLD)), OCS.read("СОУХО́"));
        let nfd_law = crate::laws! { classes {} rules { izh: "ѷ" => "и"; } };
        assert_eq!(OCS.read_with("ѵ\u{30F}", Some(&nfd_law)).letters, "и");
    }

    #[test]
    fn a_recension_round_trips_and_expands_every_reading() {
        let r = Recension {
            name: "test",
            orthography: OCS,
            to_surface: crate::laws! { classes {} rules { uk: "оу" => "ꙋ"; } },
            from_surface: FOLD,
            abbreviations: &[("бг҃ъ", "богъ"), ("бг҃ъ", "бгъ"), ("бг҃ъ", "богъ")],
            overrides: &[("доухъ", 3, "доуси")],
        };
        for x in ["доухъ", "соухо", "градъ"] {
            assert!(r.normalize(&r.surface(x)).contains(&x.to_string()));
            assert_eq!(r.read(&r.surface(x)).letters, OCS.read(x).letters);
        }
        assert_eq!(r.normalize("бг҃ъ"), ["богъ", "бгъ"]);
        assert_eq!(r.normalize("Бг҃ъ"), ["богъ", "бгъ"]);
        assert_eq!(r.surface_for("доухъ", 3, "доухѣ"), "доуси");
        assert_eq!(r.surface_for("доухъ", 2, "доухоу"), r.surface("доухоу"));
        assert_eq!(r.surface_for("соухо", 3, "соухо"), "сꙋхо");
    }

    #[test]
    fn a_mark_reading_drops_never_takes_its_letter_s_place() {
        // Latin `homō̆`, its length unsure: the breve after `ō` goes, and the
        // word is looked up as `homo`, not `homŏ`.
        let latin = Orthography {
            case: Some(&[]),
            vowels: "aeiouyāēīōūȳ",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "\u{306}\u{304}",
            mark_monosyllables: false,
            folded: &[('ā', 'a'), ('ē', 'e'), ('ī', 'i'), ('ō', 'o'), ('ū', 'u')],
            prosody: None,
            initial: "",
        };
        let w = latin.read("homō\u{306}");
        assert_eq!(w.letters, "homō");
        assert_eq!(latin.key(&w.letters), "homo");
    }

    #[test]
    fn a_breathing_behind_a_consonant_of_the_word_is_dropped() {
        // A dictionary's compound (`ὑπἔκρυπτον`) and a preverb put in front
        // (`προ` + `οἰσθήσεσθαι`); not the first vowels' (`αἰτέω`), nor
        // another word's (`ὁ ἀνήρ`).
        let greek = Orthography {
            case: Some(&[]),
            vowels: "αεηιουω",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &[],
            prosody: None,
            initial: "\u{313}\u{314}",
        };
        let write = |w: &str| greek.write(w, None, Casing::Lower);
        assert_eq!(
            ["ὑπἔκρυπτον", "προοἰσθησεσθαι", "αἰτεω", "ῥητωρ", "ὁ ἀνηρ"].map(write),
            ["ὑπέκρυπτον", "προοισθησεσθαι", "αἰτεω", "ῥητωρ", "ὁ ἀνηρ"]
        );
    }

    #[test]
    fn turkish_case_pairs_roundtrip_both_i_letters_nfc_and_nfd() {
        let turkish = Orthography {
            case: Some(&[('İ', 'i'), ('I', 'ı')]),
            vowels: "aeıioöuüâîû",
            ..Orthography::default()
        };
        // Precomposed `İ` and decomposed `I + U+0307` both fold to dotted `i`.
        assert_eq!(turkish.read("İstanbul").letters, "istanbul");
        assert_eq!(turkish.read("I\u{307}stanbul").letters, "istanbul");
        assert_eq!(turkish.lowercase_str("I\u{307}zmir"), "izmir");
        // Dotless capital `I` folds to dotless back vowel `ı`.
        assert_eq!(turkish.read("Iğdır").letters, "ığdır");
        assert_eq!(turkish.read("Iraklı").letters, "ıraklı");
        assert_eq!(turkish.read("IŞIK").letters, "ışık");
        assert_eq!(turkish.read("IŞIK").casing, Casing::Upper);
        // Reverse direction uses the exact same table.
        assert_eq!(turkish.write("istanbul", None, Casing::Title), "İstanbul");
        assert_eq!(turkish.write("izmir", None, Casing::Upper), "İZMİR");
        assert_eq!(turkish.write("ığdır", None, Casing::Title), "Iğdır");
        assert_eq!(turkish.write("ışık", None, Casing::Upper), "IŞIK");
        // Case-preserving orthography (`case: None`) leaves all letters untouched.
        let preserved = Orthography {
            case: None,
            vowels: "aeiou",
            ..Orthography::default()
        };
        assert_eq!(preserved.read("İstanbul").letters, "İstanbul");
        assert_eq!(preserved.lowercase_str("RV"), "RV");
        // NFC/NFD equivalence on recasing Turkish accented `î` (`i` + U+0302 must not become `İ` + U+0302).
        assert_eq!(turkish.write("î", None, Casing::Upper), "Î");
        assert_eq!(turkish.write("i\u{302}", None, Casing::Upper), "Î");
        assert_eq!(
            turkish.write("i\u{302}stanbul", None, Casing::Title),
            "Îstanbul"
        );
        assert_eq!(turkish.write("îstanbul", None, Casing::Title), "Îstanbul");
    }

    #[test]
    fn lowercase_str_preserves_greek_length_final_sigma_and_initial_breathings() {
        let greek = Orthography {
            case: Some(&[]),
            vowels: "αεηιουω",
            folded: &[('ς', 'σ'), ('ἀ', 'α'), ('ᾰ', 'α'), ('ᾱ', 'α')],
            initial: "\u{313}\u{314}",
            ..Orthography::default()
        };
        // Dictionary extraction (`lowercase_str`) preserves length + breathing (`ᾰ̓κούω`),
        // while lookup `read()` composes both lower- and uppercase `ᾰ\u{313}` / `Ᾰ\u{313}` identically.
        assert_eq!(greek.lowercase_str("ᾰ̓κούω"), "ᾰ̓κούω");
        assert_eq!(greek.lowercase_str("ᾰ̓γᾰθός"), "ᾰ̓γᾰθός");
        assert_eq!(greek.read("ᾰ\u{313}").letters, "ἀ");
        assert_eq!(greek.read("Ᾰ\u{313}").letters, "ἀ");
        assert_eq!(greek.key(&greek.read("Ᾰ\u{313}").letters), "α");
        // Recension::normalize matches read_with on uppercase/lowercase `Ᾰ\u{313}` / `ᾰ\u{313}`.
        let rec = Recension {
            name: "grc",
            orthography: greek,
            to_surface: sound_law::Program::from_rules(&[]),
            from_surface: sound_law::Program::from_rules(&[]),
            abbreviations: &[],
            overrides: &[],
        };
        assert_eq!(rec.normalize("Ᾰ\u{313}"), vec!["ἀ"]);
        assert_eq!(rec.normalize("ᾰ\u{313}"), vec!["ἀ"]);
        // Whole-string Unicode lowercasing keeps final sigma and multi-scalar `İ`.
        assert_eq!(greek.lowercase_str("ΛΟΓΟΣ"), "λογος");
        assert_eq!(greek.read("ΛΟΓΟΣ").letters, "λογος");
        assert_eq!(greek.lowercase_str("İstanbul"), "i\u{307}stanbul");
        // Case-preserving `initial_only` still recognizes uppercase Greek vowels
        // while removing medial breathings after real consonants.
        let greek_cased = Orthography {
            case: None,
            ..greek
        };
        assert_eq!(greek_cased.initial_only("Αἰ"), "Αἰ");
        assert_eq!(greek_cased.initial_only("Κἰ"), "Κι");
        // Case overrides apply to precomposed/decomposed NFC capitals before mark
        // stripping: `İ` -> `i` (vowel) retains U+0313 in both NFC and NFD, while
        // dotless `I` -> `ı` (non-vowel here) drops U+0313.
        let override_tr = Orthography {
            case: Some(&[('İ', 'i'), ('I', 'ı')]),
            vowels: "i",
            initial: "\u{313}",
            ..Orthography::default()
        };
        assert_eq!(override_tr.initial_only("İi\u{313}"), "İi\u{313}");
        assert_eq!(override_tr.initial_only("I\u{307}i\u{313}"), "İi\u{313}");
        assert_eq!(override_tr.initial_only("Ii\u{313}"), "Ii");
        // An override mapping a decomposable capital to a decomposable vowel (`Ᾰ` -> `ᾰ`)
        // still checks the mapped lowercase letter's NFD base (`α`).
        let override_decomposable = Orthography {
            case: Some(&[('Ᾰ', 'ᾰ')]),
            vowels: "αι",
            initial: "\u{313}",
            ..Orthography::default()
        };
        assert_eq!(override_decomposable.initial_only("ᾰἰ"), "ᾰἰ");
        assert_eq!(override_decomposable.initial_only("Ᾰἰ"), "Ᾰἰ");
    }

    #[test]
    fn dropped_precomposed_marks_and_stress_aliases_preserve_base_letters() {
        // Russian: grave accent composes `е + \u{300}` into `ѐ` (U+0450) in NFC,
        // but must still be dropped while keeping `ё` intact.
        let russian = Orthography {
            case: Some(&[]),
            vowels: "аеёиоуыэюя",
            stress_marks: "\u{301}",
            dropped: "\u{301}\u{300}",
            implicit: "ё",
            ..Orthography::default()
        };
        let w = russian.read("сѐверо-за́падный");
        assert_eq!(w.letters, "северо-западный");
        assert_eq!(w.stress, Some(Stress { vowel: 3, kind: 0 }));
        assert_eq!(russian.read("Ѐдва").letters, "едва");
        assert_eq!(russian.read("ёлка").letters, "ёлка");
        // Removing a dropped or stress mark must recompose across scalar
        // boundaries (`все\u{300}\u{308}`, `все\u{300}\u{300}\u{308}`, `все\u{301}\u{308}` -> `всё`).
        assert_eq!(russian.read("все\u{300}\u{308}").letters, "всё");
        assert_eq!(russian.read("все\u{300}\u{300}\u{308}").letters, "всё");
        let acute_yo = russian.read("все\u{301}\u{308}");
        assert_eq!(acute_yo.letters, "всё");
        assert_eq!(acute_yo.stress, Some(Stress { vowel: 0, kind: 0 }));
        assert_eq!(russian.read("все\u{301}\u{308} дома").letters, "всё дома");
        assert_eq!(russian.read("\u{0450}\u{308}").letters, "ё");
        // Removing an earlier acute lets `и\u{306}` recompose to `й`, so the
        // final stress index must match the composed vowels (`райо́н`).
        let rayon = russian.read("раи\u{301}\u{306}о\u{301}н");
        assert_eq!(rayon.letters, "район");
        assert_eq!(rayon.stress, Some(Stress { vowel: 1, kind: 0 }));
        assert_eq!(
            russian.write(&rayon.letters, rayon.stress, rayon.casing),
            "райо\u{301}н"
        );
        // When removing the acute lets the stressed `и` itself merge into
        // non-vowel `й`, the orphaned stress is dropped rather than pointing
        // past the word's vowels.
        let krai = russian.read("краи\u{301}\u{306}");
        assert_eq!(krai.letters, "край");
        assert_eq!(krai.stress, None);
        // Same check when built-in precomposed stress (`ѝ` -> `и`) is removed.
        let ocs_grave = Orthography {
            case: Some(&[]),
            vowels: "аеиоу",
            stressed: &[('ѝ', 'и', 0)],
            ..Orthography::default()
        };
        let krai_pre = ocs_grave.read("краи\u{300}\u{306}");
        assert_eq!(krai_pre.letters, "край");
        assert_eq!(krai_pre.stress, None);
        // Recension abbreviation matching recomposes after stripping marks while
        // keeping dropped marks intact until after `from_surface` runs in both
        // `normalize` and `read`.
        let ru_rec = Recension {
            name: "ru",
            orthography: russian,
            abbreviations: &[("всё", "vsyo")],
            from_surface: sound_law::Program::from_rules(&[]),
            to_surface: sound_law::Program::from_rules(&[]),
            overrides: &[],
        };
        assert_eq!(ru_rec.normalize("все\u{301}\u{308}"), vec!["vsyo"]);
        let ocs_laws = crate::laws! {
            classes {}
            rules {
                az: "а\u{486}зъ" => "аз";
            }
        };
        let ocs_rec = Recension {
            name: "ocs",
            orthography: Orthography {
                case: Some(&[]),
                vowels: "аеиоуъыьѣѧѩѫѭ",
                dropped: "\u{486}",
                ..Orthography::default()
            },
            abbreviations: &[],
            from_surface: ocs_laws,
            to_surface: sound_law::Program::from_rules(&[]),
            overrides: &[],
        };
        assert_eq!(ocs_rec.normalize("а\u{486}зъ"), vec!["аз"]);
        assert_eq!(ocs_rec.read("а\u{486}зъ").letters, "аз");
        assert_eq!(ocs_rec.normalize("а\u{486}з"), vec!["а\u{486}з"]);

        // Latin: precomposed breves (`ă`, `ŏ`) are stripped while macrons (`ō`)
        // in `vowels` are preserved and ambiguous `ō\u{306}` keeps `ō`.
        let latin = Orthography {
            case: Some(&[]),
            vowels: "aeiouyāēīōūȳ",
            dropped: "\u{306}\u{304}",
            folded: &[
                ('ā', 'a'),
                ('ē', 'e'),
                ('ī', 'i'),
                ('ō', 'o'),
                ('ū', 'u'),
                ('ȳ', 'y'),
            ],
            ..Orthography::default()
        };
        assert_eq!(latin.read("ăqua").letters, "aqua");
        assert_eq!(latin.read("rŏsa").letters, "rosa");
        assert_eq!(latin.vowel_count(&latin.read("rŏsa").letters), 2);
        assert_eq!(latin.read("ō\u{306}").letters, "ō");

        // Ancient Greek: free grave alias `\u{300}` on macron `ᾱ` extracts acute
        // stress (`kind: 0`) without folding away the macron, beats an earlier
        // circumflex on `ᾶ\u{300}`, recomposes joined breathings in phrases, and
        // matches recension abbreviations consistently with `\u{301}`.
        let greek = Orthography {
            case: Some(&[]),
            vowels: "αεηιουωᾰᾱῑἀἄἱἵ",
            stress_marks: "\u{301}\u{342}",
            stressed: &[
                ('ά', 'α', 0),
                ('ὰ', 'α', 0),
                ('ί', 'ι', 0),
                ('ᾶ', 'ᾱ', 1),
                ('ἄ', 'ἀ', 0),
                ('ἵ', 'ἱ', 0),
            ],
            // Matches the shipped Ancient Greek fold table shape: unaccented
            // breathings and length marks fold, while accented breathing
            // letters (`ἄ`, `ἵ`) are in `stressed` only (not in `folded`).
            folded: &[
                ('ἀ', 'α'),
                ('ἱ', 'ι'),
                ('ᾰ', 'α'),
                ('ᾱ', 'α'),
                ('ῐ', 'ι'),
                ('ῑ', 'ι'),
                ('ῡ', 'υ'),
            ],
            ..Orthography::default()
        };
        let grave = greek.read("ᾱ\u{300}");
        let acute = greek.read("ᾱ\u{301}");
        assert_eq!(grave.letters, "ᾱ");
        assert_eq!(grave.stress, Some(Stress { vowel: 0, kind: 0 }));
        assert_eq!(grave, acute);
        let double = greek.read("ᾶ\u{300}");
        assert_eq!(double.letters, "ᾱ");
        assert_eq!(double.stress, Some(Stress { vowel: 0, kind: 0 }));
        // Stress preceding a breathing (`ῑ́̔δρῡσᾰ`) recomposes the breathing via
        // lookup composition after stress removal so its key matches `ἵδρυσα`.
        let hidrysa_marked = greek.read("ῑ\u{301}\u{314}δρῡσᾰ");
        let hidrysa_plain = greek.read("ἵδρυσα");
        assert_eq!(
            greek.key(&hidrysa_marked.letters),
            greek.key(&hidrysa_plain.letters)
        );
        let phrase_joined = greek.read("ἡ ᾰ\u{313}\u{301}νθρωπος");
        let phrase_nfc = greek.read("ἡ ἄνθρωπος");
        assert_eq!(phrase_joined.letters, phrase_nfc.letters);
        assert_eq!(
            greek.key(&phrase_joined.letters),
            greek.key(&phrase_nfc.letters)
        );
        // Phrase lookup preserves length marks with explicit stress marks
        // while keeping the 1-to-1 scalar invariant required by restoration,
        // and still composes grave aliases (`θεᾱ̀ καλή` == `θεὰ καλή`) before
        // `pre_fold` and lookup keys just like `main`.
        let phrase_acute = greek.read("ἡ πῑ\u{301}ειρᾰ");
        assert_eq!(phrase_acute.letters, "ἡ πῑ\u{301}ειρᾰ");
        assert_eq!(
            greek.key(&phrase_acute.letters).chars().count(),
            phrase_acute.letters.chars().count()
        );
        let phrase_grave_marked = greek.read("θεᾱ\u{300} καλή");
        let phrase_grave_plain = greek.read("θεὰ καλή");
        assert_eq!(phrase_grave_marked.letters, phrase_grave_plain.letters);
        assert_eq!(
            greek.key(&phrase_grave_marked.letters),
            greek.key(&phrase_grave_plain.letters)
        );
        let phrase_laws = crate::laws! {
            classes {}
            rules {
                thea: "θεὰ" => "θεα";
            }
        };
        assert_eq!(
            greek
                .read_with("θεᾱ\u{300} καλή", Some(&phrase_laws))
                .letters,
            greek.read_with("θεὰ καλή", Some(&phrase_laws)).letters
        );
        // Single-word `pre_fold` rules written against `θεὰ` still fire on
        // `θεᾱ\u{300}` even when another rule also rewrites the word, while
        // words not matched by an alias rule keep their macron.
        let multi_laws = crate::laws! {
            classes {}
            rules {
                thea: "θεὰ" => "θεα";
                kappa: "κ" => "χ";
            }
        };
        assert_eq!(
            greek.read_with("θεᾱ\u{300}", Some(&phrase_laws)),
            greek.read_with("θεὰ", Some(&phrase_laws))
        );
        assert_eq!(
            greek.read_with("θεᾱ\u{300}κ", Some(&multi_laws)),
            greek.read_with("θεὰκ", Some(&multi_laws))
        );
        let kappa_only = crate::laws! {
            classes {}
            rules {
                kappa: "κ" => "ι\u{308}";
            }
        };
        assert_eq!(
            greek.read_with("ᾱ\u{300}κ", Some(&kappa_only)),
            greek.read("ᾱ\u{301}ϊ")
        );
        assert_eq!(greek.read_with("ᾱ\u{300}", Some(&phrase_laws)), grave);
        // A surface rule that rewrites `ὰ` to `ᾰ\u{300}` still fires on `ᾱ\u{300}`
        // (and when another rule `κ → χ` also rewrites the word) even though
        // both fold back to `ὰ` under lookup composition.
        let shorten_laws = crate::laws! {
            classes {}
            rules {
                shorten: "ὰ" => "ᾰ\u{300}";
                kappa: "κ" => "χ";
            }
        };
        let shorten_rec = Recension {
            name: "shorten",
            orthography: greek,
            abbreviations: &[],
            from_surface: shorten_laws,
            to_surface: sound_law::Program::from_rules(&[]),
            overrides: &[],
        };
        assert_eq!(shorten_rec.normalize("ᾱ\u{300}"), vec!["ᾰ\u{300}"]);
        assert_eq!(shorten_rec.normalize("ᾱ\u{300}κ"), vec!["ᾰ\u{300}χ"]);
        // An unrelated rule that itself emits a stress alias (`κ → ᾰ\u{300}`)
        // must not erase an untouched initial macron (`ᾱ\u{300}κ` -> `ᾱ\u{300}ᾰ\u{300}`).
        let emit_alias_laws = crate::laws! {
            classes {}
            rules {
                emit: "κ" => "ᾰ\u{300}";
            }
        };
        let emit_alias_rec = Recension {
            name: "emit_alias",
            orthography: greek,
            abbreviations: &[],
            from_surface: emit_alias_laws,
            to_surface: sound_law::Program::from_rules(&[]),
            overrides: &[],
        };
        assert_eq!(
            emit_alias_rec.normalize("ᾱ\u{300}κ"),
            vec!["ᾱ\u{300}ᾰ\u{300}"]
        );
        // An unrelated rule that appends a combining mark (`κ → \u{345}` iota
        // subscript) onto `ᾱ\u{300}` must keep the macron even though `ὰ\u{345}`
        // NFC-composes to `ᾲ`.
        let iota_sub_laws = crate::laws! {
            classes {}
            rules {
                sub: "κ" => "\u{345}";
            }
        };
        let iota_sub_rec = Recension {
            name: "iota_sub",
            orthography: greek,
            abbreviations: &[],
            from_surface: iota_sub_laws,
            to_surface: sound_law::Program::from_rules(&[]),
            overrides: &[],
        };
        assert_eq!(iota_sub_rec.normalize("ᾱ\u{300}κ"), vec!["ᾱ\u{300}\u{345}"]);
        // Stress at the last representable `u8` vowel index (255) writes
        // exactly one accent instead of saturating onto trailing vowels.
        let long_word = format!("{}ῑ\u{301}α", "α".repeat(255));
        let long_read = greek.read(&long_word);
        assert_eq!(
            long_read.stress,
            Some(Stress {
                vowel: 255,
                kind: 0
            })
        );
        let long_written = greek.write(&long_read.letters, long_read.stress, long_read.casing);
        assert_eq!(long_written, long_word);
        let recension = Recension {
            name: "test",
            orthography: greek,
            abbreviations: &[
                ("ᾱ", "alpha"),
                ("ἱ", "rough_i"),
                ("θεὰ", "plain"),
                ("θεᾱ\u{300}", "long"),
                ("θεᾱ\u{300}ς", "goddess_stored"),
                ("θεὰ καλή", "goddess"),
            ],
            from_surface: sound_law::Program::from_rules(&[]),
            to_surface: sound_law::Program::from_rules(&[]),
            overrides: &[],
        };
        assert_eq!(recension.normalize("ᾱ\u{301}"), vec!["alpha"]);
        assert_eq!(recension.normalize("ᾱ\u{300}"), vec!["alpha"]);
        assert_eq!(recension.normalize("ῑ\u{314}"), vec!["rough_i"]);
        assert_eq!(recension.normalize("ῑ\u{301}\u{314}"), vec!["rough_i"]);
        // Both spellings return every matching expansion in table order.
        assert_eq!(recension.normalize("θεᾱ\u{300}"), vec!["plain", "long"]);
        assert_eq!(recension.normalize("θεὰ"), vec!["plain", "long"]);
        assert_eq!(recension.normalize("θεὰς"), vec!["goddess_stored"]);
        assert_eq!(recension.normalize("θεᾱ\u{300}ς"), vec!["goddess_stored"]);
        assert_eq!(recension.normalize("θεᾱ\u{300} καλή"), vec!["goddess"]);
        assert_eq!(recension.normalize("θεὰ καλή"), vec!["goddess"]);
    }
}
