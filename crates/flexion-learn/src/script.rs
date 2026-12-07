//! A language's [`Orthography`], built from its config: every letter that is
//! a vowel, and every precomposed letter that carries a stress mark, found
//! from Unicode.

use flexion::Orthography;
use unicode_normalization::UnicodeNormalization;

/// Spelling conventions for building a language's [`Script`] and [`Orthography`].
#[derive(Debug, Clone, Default)]
pub struct Spelling {
    pub fold_case: bool,
    /// The combining marks that write stress, one per kind (Russian the
    /// acute; Ancient Greek acute and circumflex). Precomposed letters that
    /// carry them are found from Unicode. Empty: the data writes no stress.
    pub stress_marks: &'static str,
    /// Marks read as a stress mark: `(mark, as)` (Greek grave as acute).
    pub stress_aliases: Vec<(char, char)>,
    pub mark_monosyllables: bool,
    /// Letters that carry a syllable. Letters made of one of these plus
    /// marks this spelling folds or drops are vowels too.
    pub vowels: &'static str,
    pub implicit: &'static str,
    pub fold: Vec<(char, char)>,
    /// Combining marks lookup ignores: every letter written with one folds
    /// to the letter without it (Greek breathings, iota subscript).
    pub fold_marks: &'static str,
    pub strip_marks: &'static str,
    /// Combining marks written only on a word's first letter or first vowels
    /// (Greek breathings): written after a consonant of the word (a
    /// dictionary's compound, `ὑπἔκρυπτον`), they are dropped.
    pub initial_marks: &'static str,
    /// Letters written plain when the caller turns marks off (Latin
    /// `ā` → `a`). Lookup ignores them too.
    pub unmark: Vec<(char, char)>,
    /// Combining marks the marks setting drops (Greek length marks): every
    /// letter written with one is written without it. Lookup ignores them.
    pub unmark_marks: &'static str,
    /// Letters that carry an inherent vowel (Devanagari consonants), and the
    /// marks that mute it (the virama): for syllable counts.
    pub syllabic: &'static str,
    pub mute: &'static str,
    /// Pairs of vowels that make one syllable (Greek `αι`, `ευ`), for stress
    /// counted in syllables from the word's end; lowercase, unmarked.
    pub diphthongs: Vec<&'static str>,
    /// The mark that keeps two vowels apart (the diaeresis): letters with it
    /// never close a diphthong.
    pub hiatus_mark: Option<char>,
    /// Vowels that are always long (Greek `η`, `ω`); set for a language with
    /// a law of limitation (see [`flexion::Prosody`]).
    pub long_vowels: &'static str,
    /// Marks that make a vowel long (the macron, the iota subscript).
    pub long_marks: &'static str,
    /// Marks that state a vowel's length both ways, long and short (Greek
    /// macron and breve). Where the dictionary writes short vowels marked
    /// too, a vowel it writes with neither has its length unstated: a
    /// second score, compatible with stated length, accepts an answer that
    /// marks it where the word's table doesn't state it otherwise (see
    /// [`crate::eval::TableLength`]). Empty: a bare vowel is short, or
    /// length isn't written.
    pub stated_length: &'static str,
    /// Diphthongs short at a word's end (`αι`, `οι`).
    pub short_finals: Vec<&'static str>,
    /// Endings whose last syllable counts short, long as it is (Greek
    /// `-εως`, `-εων`: `πόλεως`, Smyth §163a).
    pub short_endings: Vec<&'static str>,
    /// The stress mark that can only stand on a long vowel (the circumflex):
    /// a vowel read with it is read long (`ᾶ` as `ᾱ`).
    pub circumflex: Option<char>,
    /// Name of the generated setting that turns stress marks off (`stress`,
    /// `accents`); empty for no setting.
    pub stress_setting: &'static str,
    /// Name of the generated setting that writes marked letters plain
    /// (`macrons`); empty for no setting.
    pub marks_setting: &'static str,
}

/// The letters an orthography is built from, owned.
#[derive(Debug, Clone)]
pub struct Script {
    pub lowercase: bool,
    pub vowels: String,
    pub stress_marks: String,
    pub stressed: Vec<(char, char, u8)>,
    pub implicit: String,
    pub dropped: String,
    pub mark_monosyllables: bool,
    /// Letters a lookup reads as another, sorted (see
    /// [`flexion::Orthography::folded`]).
    pub folded: Vec<(char, char)>,
    /// The law of limitation's facts, where the language has one.
    pub prosody: Option<Prosody>,
    pub initial: String,
    /// The marks that state a vowel's length both ways (see
    /// [`Spelling::stated_length`]).
    pub stated_length: String,
}

/// What [`flexion::Prosody`] needs, owned.
#[derive(Debug, Clone)]
pub struct Prosody {
    pub diphthongs: Vec<&'static str>,
    pub hiatus: String,
    pub long: String,
    pub short_finals: Vec<&'static str>,
    pub short_endings: Vec<&'static str>,
    pub acute: u8,
    pub circumflex: u8,
}

/// The Unicode blocks the languages write in (Cyrillic Extended-B and -C
/// for Old Church Slavonic's `ꙋ`, `ꙃ`, `ᲂ`).
const BLOCKS: &[(u32, u32)] = &[
    (0x0041, 0x024F),
    (0x0370, 0x03FF),
    (0x0400, 0x052F),
    (0x0900, 0x097F),
    (0x1C80, 0x1C8F),
    (0x1E00, 0x1EFF),
    (0x1F00, 0x1FFF),
    (0xA640, 0xA69F),
];

impl Script {
    pub fn new(s: &Spelling) -> Script {
        let marks: Vec<char> = s.stress_marks.chars().collect();
        let base_vowels: Vec<char> = s.vowels.chars().collect();
        let mut vowels = String::new();
        let mut stressed: Vec<(bool, char, char, u8)> = Vec::new();
        let mut folded: Vec<(char, char)> = s.fold.iter().chain(&s.unmark).copied().collect();
        let mut long = String::new();
        let mut hiatus = String::new();
        for c in BLOCKS
            .iter()
            .flat_map(|&(a, b)| (a..=b).filter_map(char::from_u32))
        {
            if c.is_uppercase() && s.fold_case {
                continue;
            }
            let decomposed: Vec<char> = c.to_string().nfd().collect();
            let Some((&base, rest)) = decomposed.split_first() else {
                continue;
            };
            // A letter whose marks a lookup ignores reads as the letter
            // without them (Greek `ᾰ` as `α`, `ἀ` as `α`).
            let ignored = |m: &char| s.fold_marks.contains(*m) || s.unmark_marks.contains(*m);
            let stress =
                |m: &char| marks.contains(m) || s.stress_aliases.iter().any(|(f, _)| f == m);
            if rest.iter().any(ignored)
                && !rest.iter().any(|m| marks.contains(m))
                && let Some(plain) = compose(base, rest.iter().filter(|m| !ignored(m)))
                && plain != c
                && !folded.iter().any(|e| e.0 == c)
            {
                folded.push((c, plain));
            }
            // A vowel: listed, or a listed vowel with marks the language
            // writes on vowels (Greek breathings and length; stress marks).
            let vowel_marks = |m: &char| ignored(m) || stress(m);
            if !s.vowels.contains(c)
                && !(base_vowels.contains(&base) && rest.iter().all(vowel_marks))
            {
                continue;
            }
            // The stress mark it carries, if any (or one read as one).
            let kind = rest.iter().find_map(|m| {
                let m = s
                    .stress_aliases
                    .iter()
                    .find(|(from, _)| from == m)
                    .map_or(*m, |&(_, to)| to);
                marks.iter().position(|&x| x == m)
            });
            match kind {
                Some(kind) => {
                    let without: Vec<&char> = rest.iter().filter(|m| !stress(m)).collect();
                    // A circumflex stands on a long vowel: `ᾶ` reads `ᾱ`
                    // (where the long letter is one character).
                    let circumflexed = s.circumflex.is_some_and(|m| rest.contains(&m));
                    let lengthened = (circumflexed && !s.long_vowels.contains(base))
                        .then(|| {
                            compose(
                                base,
                                std::iter::once(&'\u{304}').chain(without.iter().copied()),
                            )
                        })
                        .flatten();
                    let short = compose(base, without.iter().copied());
                    // A letter whose mark is only read as a stress mark (the
                    // grave) is never written: it goes after the others.
                    let aliased = !rest.iter().any(|m| marks.contains(m));
                    let kind = u8::try_from(kind).unwrap_or(0);
                    if let Some(plain) = lengthened.or(short) {
                        stressed.push((aliased, c, plain, kind));
                    }
                    // Closing a diphthong, the circumflex is the diphthong's
                    // (`οῦ` reads `ου`; see `Orthography::read`).
                    if let (Some(_), Some(short)) = (lengthened, short) {
                        stressed.push((aliased, c, short, kind));
                    }
                }
                None => {
                    vowels.push(c);
                    if s.long_vowels.contains(base)
                        || rest.iter().any(|m| s.long_marks.contains(*m))
                    {
                        long.push(c);
                    }
                    if s.hiatus_mark.is_some_and(|h| rest.contains(&h)) {
                        hiatus.push(c);
                    }
                }
            }
        }
        // Preserve any listed vowel outside `BLOCKS` (e.g. Armenian, Georgian,
        // Hebrew, Arabic, Ethiopic) so non-configured scripts work uniformly.
        for c in base_vowels {
            if (c.is_uppercase() && s.fold_case)
                || vowels.contains(c)
                || stressed.iter().any(|e| e.1 == c)
            {
                continue;
            }
            vowels.push(c);
            if s.long_vowels.contains(c) && !long.contains(c) {
                long.push(c);
            }
        }
        let prosody = (!s.long_vowels.is_empty()).then(|| Prosody {
            diphthongs: s.diphthongs.clone(),
            hiatus,
            long,
            short_finals: s.short_finals.clone(),
            short_endings: s.short_endings.clone(),
            acute: 0,
            circumflex: s
                .circumflex
                .and_then(|m| marks.iter().position(|&x| x == m))
                .map_or(0, |k| u8::try_from(k).unwrap_or(0)),
        });
        stressed.sort_by_key(|e| e.0);
        folded.sort_unstable();
        folded.dedup_by_key(|e| e.0);
        Script {
            folded,
            prosody,
            lowercase: s.fold_case,
            vowels,
            stress_marks: s.stress_marks.to_string(),
            stressed: stressed.into_iter().map(|(_, c, p, k)| (c, p, k)).collect(),
            implicit: s.implicit.to_string(),
            dropped: s.strip_marks.to_string(),
            mark_monosyllables: s.mark_monosyllables,
            initial: s.initial_marks.to_string(),
            stated_length: s.stated_length.to_string(),
        }
    }

    pub fn orthography(&self) -> Orthography<'_> {
        Orthography {
            lowercase: self.lowercase,
            vowels: &self.vowels,
            stress_marks: &self.stress_marks,
            stressed: &self.stressed,
            implicit: &self.implicit,
            dropped: &self.dropped,
            mark_monosyllables: self.mark_monosyllables,
            folded: &self.folded,
            prosody: self.prosody.as_ref().map(|p| flexion::Prosody {
                diphthongs: &p.diphthongs,
                hiatus: &p.hiatus,
                long: &p.long,
                short_finals: &p.short_finals,
                short_endings: &p.short_endings,
                acute: p.acute,
                circumflex: p.circumflex,
            }),
            initial: &self.initial,
        }
    }
}

/// The one character `base` with `marks` composes to, if it is one.
fn compose<'m>(base: char, marks: impl Iterator<Item = &'m char>) -> Option<char> {
    let composed: String = std::iter::once(base)
        .chain(marks.copied())
        .collect::<String>()
        .nfc()
        .collect();
    let mut chars = composed.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Some(c),
        _ => None,
    }
}

impl Script {
    /// Set `vowels` from an owned string when `Spelling::vowels` is empty
    /// (for example, vowels discovered unsupervised via [`infer_vowels`]).
    pub fn with_vowels(mut self, vowels: String) -> Script {
        if self.vowels.is_empty() {
            self.vowels = vowels;
        }
        self
    }
}

/// Unsupervised vowel discovery (Sukhotin's algorithm) from a corpus of words.
///
/// Counts adjacent pairs of distinct lowercased alphabetic characters and
/// greedily extracts letters that co-occur more often with non-vowels than
/// with already-found vowels. Returns a deterministic sorted string of vowels
/// (including uppercase forms when `!fold_case`).
pub fn infer_vowels<'a>(words: impl IntoIterator<Item = &'a str>, fold_case: bool) -> String {
    let mut adj: crate::HashMap<(char, char), i64> = crate::HashMap::default();
    let mut chars: std::collections::BTreeSet<char> = std::collections::BTreeSet::new();
    for w in words {
        // Skip all-uppercase acronyms (`DVD`, `TV`) so consonant-only
        // initialisms don't pollute adjacency counts, while keeping caseless
        // scripts and normal capitalized words.
        if w.chars().any(char::is_uppercase) && !w.chars().any(char::is_lowercase) {
            continue;
        }
        let cs: Vec<char> = w
            .chars()
            .filter(|c| c.is_alphabetic())
            .flat_map(char::to_lowercase)
            .collect();
        for &c in &cs {
            chars.insert(c);
        }
        for pair in cs.windows(2) {
            if let [a, b] = *pair
                && a != b
            {
                *adj.entry((a, b)).or_default() += 1;
                *adj.entry((b, a)).or_default() += 1;
            }
        }
    }
    let mut score: std::collections::BTreeMap<char, i64> = chars
        .iter()
        .map(|&c| {
            let s: i64 = chars
                .iter()
                .filter(|&&d| d != c)
                .map(|&d| adj.get(&(c, d)).copied().unwrap_or(0))
                .sum();
            (c, s)
        })
        .collect();
    let mut found: std::collections::BTreeSet<char> = std::collections::BTreeSet::new();
    for _ in 0..16 {
        let best = score
            .iter()
            .filter(|(c, _)| !found.contains(*c))
            .max_by(|(c1, s1), (c2, s2)| s1.cmp(s2).then_with(|| c2.cmp(c1)))
            .map(|(&c, &s)| (c, s));
        let Some((v, s)) = best else {
            break;
        };
        if s <= 0 {
            break;
        }
        found.insert(v);
        for (&c, val) in &mut score {
            if c != v {
                *val -= 2 * adj.get(&(v, c)).copied().unwrap_or(0);
            }
        }
    }
    let mut out: std::collections::BTreeSet<char> = found.clone();
    if !fold_case {
        for c in found {
            for u in c.to_uppercase() {
                out.insert(u);
            }
        }
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cyrillic_extended_letters_are_read() {
        let script = Script::new(&Spelling {
            fold_case: true,
            vowels: "аеиоуꙋꙊᲂ",
            fold: vec![('ꙃ', 'ѕ'), ('ꙁ', 'з')],
            ..Spelling::default()
        });
        let o = script.orthography();
        assert_eq!(o.key("ꙃело ꙁемла"), "ѕело земла");
        // Vowels of Extended-B and -C are found, their capitals folded away.
        assert!(o.is_vowel('ꙋ') && o.is_vowel('ᲂ') && !o.is_vowel('Ꙋ'));
        assert_eq!(o.read("Ꙋмъ").letters, "ꙋмъ");
    }

    #[test]
    fn non_block_vowels_survive_and_sukhotin_infers_vowels() {
        // Armenian (U+0530..U+058F) is outside BLOCKS: listed vowels must not be dropped.
        let arm = Script::new(&Spelling {
            fold_case: false,
            vowels: "աեէըիոօ",
            ..Spelling::default()
        });
        assert!(arm.orthography().is_vowel('ա'));
        assert!(arm.orthography().is_vowel('ի'));
        assert!(!arm.orthography().is_vowel('բ'));

        // Unsupervised Sukhotin discovers vowels on CVCV words and ignores uppercase acronyms.
        let corpus = [
            "bata", "peto", "miku", "lona", "suri", "tako", "pena", "kumi", "sora", "bemi", "fotu",
            "gale", "dori", "nusa", "keba", "DVD", "TV",
        ];
        let v_folded = infer_vowels(corpus, true);
        for v in ['a', 'e', 'i', 'o', 'u'] {
            assert!(v_folded.contains(v), "missing vowel {v} in {v_folded}");
        }
        for c in ['b', 't', 'k', 'm', 'n', 's', 'd', 'v'] {
            assert!(!v_folded.contains(c), "consonant {c} in {v_folded}");
        }
        let v_cased = infer_vowels(corpus, false);
        assert!(v_cased.contains('A') && v_cased.contains('a'));
        assert!(!v_cased.contains('D') && !v_cased.contains('V'));

        // `with_vowels` populates empty vowels without overriding configured ones.
        let generic = Script::new(&Spelling::default()).with_vowels(v_folded.clone());
        assert!(generic.orthography().is_vowel('a'));
        let kept = arm.with_vowels("aeiou".to_string());
        assert!(kept.orthography().is_vowel('ա') && !kept.orthography().is_vowel('a'));
    }
}
