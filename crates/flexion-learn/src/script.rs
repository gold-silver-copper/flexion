//! A language's [`Orthography`], built from its config: every letter that is
//! a vowel, and every precomposed letter that carries a stress mark, found
//! from Unicode.

use flexion::Orthography;
use unicode_normalization::UnicodeNormalization;

/// Spelling conventions for building a language's [`Script`] and [`Orthography`].
#[derive(Debug, Clone, Default)]
pub struct Spelling {
    /// Fold case on lookup and restore casing on output: `None` preserves
    /// case as written, `Some(&[])` uses Unicode defaults, and `Some(pairs)`
    /// overrides specific `(uppercase, lowercase)` pairs in both directions
    /// (e.g. Turkish `Some(&[('İ', 'i'), ('I', 'ı')])`).
    pub case: Option<&'static [(char, char)]>,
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
    pub case: Option<&'static [(char, char)]>,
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
        Self::build(s, "")
    }

    /// Build a [`Script`] like [`Script::new`], supplying `extra_vowels` when
    /// `s.vowels` is empty (for example, from [`infer_vowels`]). All vowel,
    /// case-folding, stress, and length rules run through the same single path.
    pub fn with_inferred_vowels(s: &Spelling, extra_vowels: &str) -> Script {
        let extra = if s.vowels.is_empty() {
            extra_vowels
        } else {
            ""
        };
        Self::build(s, extra)
    }

    fn build(s: &Spelling, extra_vowels: &str) -> Script {
        let marks: Vec<char> = s.stress_marks.chars().collect();
        let vowel_source: String = if s.vowels.is_empty() {
            extra_vowels.to_string()
        } else {
            s.vowels.to_string()
        };
        let base_vowels: Vec<char> = vowel_source.chars().collect();
        let mut vowels = String::new();
        let mut stressed: Vec<(bool, char, char, u8)> = Vec::new();
        let mut folded: Vec<(char, char)> = s.fold.iter().chain(&s.unmark).copied().collect();
        let mut long = String::new();
        let mut hiatus = String::new();
        // Scan the standard Unicode blocks plus any explicitly listed/inferred
        // vowel outside those blocks (e.g. Armenian, Georgian, Hebrew, Arabic)
        // through the exact same classifier.
        let in_blocks = |c: char| {
            let cp = u32::from(c);
            BLOCKS.iter().any(|&(a, b)| (a..=b).contains(&cp))
        };
        let mut extra_chars: Vec<char> = base_vowels
            .iter()
            .copied()
            .filter(|&c| !in_blocks(c))
            .collect();
        extra_chars.sort_unstable();
        extra_chars.dedup();
        for c in BLOCKS
            .iter()
            .flat_map(|&(a, b)| (a..=b).filter_map(char::from_u32))
            .chain(extra_chars)
        {
            if c.is_uppercase() && s.case.is_some() {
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
            if !vowel_source.contains(c)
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
            case: s.case,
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
            case: self.case,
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

/// Unsupervised vowel discovery (Sukhotin's algorithm) from a corpus of words.
///
/// Splits words into contiguous alphabetic runs (avoiding cross-separator
/// bigrams), folds single-character lowercase mappings, and greedily extracts
/// letters with a positive total co-occurrence balance (non-vowel minus
/// already-found vowel neighbours). A candidate must also have a non-negative
/// balance on each side separately: letters appearing only at word boundaries
/// or with an even split on one side remain eligible, while a consonant of a
/// frequent cluster or digraph (Swahili `ch`, Albanian `sh`, Hungarian `ny`)
/// sits next to a consonant on one side and vowels on the other (negative
/// balance on that side) and is passed over as a consonant. Returns a
/// deterministic sorted string of vowels (including single-character uppercase
/// counterparts when `!fold_case`).
pub fn infer_vowels<'a>(words: impl IntoIterator<Item = &'a str>, fold_case: bool) -> String {
    // `next[(a, b)]`: how often `b` directly follows `a`.
    let mut next: std::collections::BTreeMap<(char, char), i128> =
        std::collections::BTreeMap::new();
    let mut adj: crate::HashMap<(char, char), i128> = crate::HashMap::default();
    let mut score: std::collections::BTreeMap<char, i128> = std::collections::BTreeMap::new();
    for w in words {
        // Skip all-uppercase acronyms (`DVD`, `TV`) so consonant-only
        // initialisms don't pollute adjacency counts, while keeping caseless
        // scripts and normal capitalized words.
        if w.chars().any(char::is_uppercase) && !w.chars().any(char::is_lowercase) {
            continue;
        }
        for run in w.split(|c: char| !c.is_alphabetic()) {
            // Lowercase first, then keep only alphabetic characters (prevents
            // multi-char expansions like `'İ'` -> `'i' + '\u{0307}'` from
            // inserting combining marks as letters).
            let cs: Vec<char> = run
                .chars()
                .flat_map(char::to_lowercase)
                .filter(|c| c.is_alphabetic())
                .collect();
            for pair in cs.windows(2) {
                if let [a, b] = *pair
                    && a != b
                {
                    let n = next.entry((a, b)).or_default();
                    *n = n.saturating_add(1);
                    let ab = adj.entry((a, b)).or_default();
                    *ab = ab.saturating_add(1);
                    let ba = adj.entry((b, a)).or_default();
                    *ba = ba.saturating_add(1);
                    let sa = score.entry(a).or_default();
                    *sa = sa.saturating_add(1);
                    let sb = score.entry(b).or_default();
                    *sb = sb.saturating_add(1);
                }
            }
        }
    }
    let mut found: std::collections::BTreeSet<char> = std::collections::BTreeSet::new();
    let mut passed: std::collections::BTreeSet<char> = std::collections::BTreeSet::new();
    while let Some((v, s)) = score
        .iter()
        .filter(|(c, _)| !found.contains(*c) && !passed.contains(*c))
        .max_by(|(c1, s1), (c2, s2)| s1.cmp(s2).then_with(|| c2.cmp(c1)))
        .map(|(&c, &s)| (c, s))
    {
        if s <= 0 {
            break;
        }
        // Non-vowel neighbours minus found-vowel neighbours, on one side.
        let side = |left: bool| {
            (next.iter())
                .filter_map(|(&(a, b), &n)| {
                    let (here, other) = if left { (b, a) } else { (a, b) };
                    (here == v).then_some((other, n))
                })
                .fold(0i128, |m, (c, n)| {
                    if found.contains(&c) {
                        m.saturating_sub(n)
                    } else {
                        m.saturating_add(n)
                    }
                })
        };
        if side(true) < 0 || side(false) < 0 {
            passed.insert(v);
            continue;
        }
        found.insert(v);
        for (&c, val) in &mut score {
            if c != v {
                let delta = adj.get(&(v, c)).copied().unwrap_or(0).saturating_mul(2);
                *val = val.saturating_sub(delta);
            }
        }
    }
    let mut out: std::collections::BTreeSet<char> = found.clone();
    if !fold_case {
        for c in found {
            // Only add 1-to-1 uppercase mappings (skip multi-char expansions
            // like `'ß' -> "SS"` or `'և' -> "ԵՒ"`).
            let mut up = c.to_uppercase();
            if let (Some(u), None) = (up.next(), up.next())
                && u.is_alphabetic()
            {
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
            case: Some(&[]),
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
            case: None,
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

        // A digraph consonant (`ch`) has a consonant on one side and vowels on
        // the other (negative balance on the vowel-adjacent side): skipped,
        // while real vowels survive.
        let digraph_left = corpus
            .into_iter()
            .chain(["kacha", "mechi", "pochu", "chama", "chuki", "chepo"]);
        let v_left = infer_vowels(digraph_left, true);
        assert!(v_left.contains('a') && v_left.contains('e'));
        assert!(!v_left.contains('c'));

        // Mirror image: consonant on the left (`hc`), vowel on the right ->
        // negative right-side balance rejects `c`.
        let digraph_right = corpus
            .into_iter()
            .chain(["ahcak", "ehcim", "ohcup", "amahc", "ikuhc", "opehc"]);
        let v_right = infer_vowels(digraph_right, true);
        assert!(v_right.contains('a') && v_right.contains('e'));
        assert!(!v_right.contains('c'));

        // Documented non-negative side rule: an observed tie (0) on one side
        // with a positive total score remains eligible.
        assert!(infer_vowels(["ab", "db", "bc", "ada"], true).contains('b'));

        // Common vowel pairs (diphthongs like `ou`/`au`/`eu`) still keep real vowels
        // when non-vowel neighbours are present on both sides.
        let diphthong = corpus
            .into_iter()
            .chain(["bout", "pout", "gout", "maul", "haul", "peut", "feud"]);
        let v_diph = infer_vowels(diphthong, true);
        assert!(v_diph.contains('u') && v_diph.contains('o') && v_diph.contains('a'));

        // Lowercasing `'İ'` must not inject U+0307 COMBINING DOT ABOVE as a vowel,
        // and multi-char uppercase mappings (like `'ß'` -> "SS") must not inject consonants.
        let dot_vowels = infer_vowels(["İba", "İpe", "İko", "İta", "bİt", "pİk"], false);
        assert!(!dot_vowels.contains('\u{0307}'), "dot leaked: {dot_vowels}");
        assert!(dot_vowels.contains('i'));
        let eszett = infer_vowels(["bßa", "pßo", "kßu", "tßi", "ßab", "ßep"], false);
        assert!(
            !eszett.contains('S'),
            "multi-char uppercase leaked: {eszett}"
        );

        // `with_inferred_vowels` respects `case` and never overrides configured vowels.
        let folded_generic = Script::with_inferred_vowels(
            &Spelling {
                case: Some(&[]),
                ..Spelling::default()
            },
            "AEIOUaeiou",
        );
        assert!(folded_generic.orthography().is_vowel('a'));
        assert!(!folded_generic.orthography().is_vowel('A'));
        let kept = Script::with_inferred_vowels(
            &Spelling {
                case: None,
                vowels: "աեէըիոօ",
                ..Spelling::default()
            },
            "aeiou",
        );
        assert!(kept.orthography().is_vowel('ա') && !kept.orthography().is_vowel('a'));
    }
}
