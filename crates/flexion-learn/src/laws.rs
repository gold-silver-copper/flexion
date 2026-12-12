//! Sound laws: changes where a stem meets its ending (Greek `γ+σ → +ξ`,
//! Russian `[к|г|х]+ы → +и`), of a letter of the ending by the nearest of
//! some letters before it (Sanskrit `न → ण` after `र`), of a class letter
//! an ending writes by the nearest letter of a tier before it as written
//! (harmony: Turkish `-lAr`; or the letter itself, a copy: the Finnish
//! illative `-Vn`), or of a copied
//! letter (Greek `φ` copied as `π`: `πεφίληκα`), or where a literal before
//! the stem meets it (the Greek augment lengthens a vowel: `ἐ‹ἀ → ἠ`,
//! `ἤγον`), or inside a stem that alternates, by what follows it (Finnish
//! consonant gradation, `katu`, `kadun`). They are found where a word's
//! paradigm, or a more general one, would build its forms but for such a
//! change, and kept when they fix many
//! forms and break few, on the words they are learned from and on words
//! held out (Rasin & Katzir 2020). A change at the stem's edge that breaks
//! too many is tried again with a letter more of context on whichever side
//! best tells the forms it gives from those it breaks (Belth 2024 (11),
//! p. 8). The words they explain join the more general paradigm, and
//! paradigms left without words go.
//!
//! Which stems alternate is the word's (Finnish `auto`, `auton` keeps its
//! `t`): a more general paradigm has a twin whose patterns end in
//! [`ALTERNATES`] (a rule feature, Chomsky & Halle 1968 ch. 8; Koskenniemi
//! 1983's morphophonemes), and only its forms go through the laws inside
//! the stem. Such a law's context is a decision tree on the letters after
//! the change (Quinlan 1986), read as any letter, vowel or not, or letter
//! by letter, whichever gives as many forms; its shifts after different
//! letters are one law where one context makes them all (`t → d after
//! [a|o|u|h]; t → n after n; k → ∅ after k; …`), applying at once (a
//! changed letter is marked [`CHANGED`]: `voitto`, `voiton`, not
//! `voidon`).

mod harmony;

use crate::HashMap;
use flexion::pattern::{self, ALTERNATES, BOUNDARY, CHANGED, COPIED, FRONT};
use flexion::{Orthography, Paradigm};
use sound_law::{CompiledRule, Map, Program, Rule, RuleSet};
use std::borrow::Cow;

/// What a law changes.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Change {
    /// Where stem meets ending: after one of `stem` (the stem's last
    /// letters), the ending's first letters `ending` and those of the stem
    /// become `to` (with the boundary): `ε+ο → +ου`. With `keep`, the stem's
    /// letter stays before `to`: `[к|г|х]+ы → +и`. With `earlier`, only
    /// where one of those letters (the vowels) comes earlier in the stem
    /// (`φιλε+ο` contracts, `πλε+ο` doesn't). With `left` and `right`,
    /// only between those letters, a set per letter, the nearest first.
    Edge {
        stem: Vec<String>,
        ending: String,
        to: String,
        keep: bool,
        earlier: Vec<char>,
        left: Vec<Vec<char>>,
        right: Vec<Vec<char>>,
    },
    /// Along a tier: `letter` in the ending becomes `to` where the nearest
    /// of `on` and `off` before it is one of `on`, and none of `stop`
    /// follows it.
    Tier {
        letter: char,
        to: char,
        on: Vec<char>,
        off: Vec<char>,
        stop: Vec<char>,
    },
    /// Harmony: each class letter an ending writes (`A` of `-lAr`) is,
    /// after the nearest of `tier` before it as written (or none), what
    /// `map` says: `(class letter, tier letter, value)`. An `adjacent` law
    /// reads only the letter just before it (a copy of consonants: `S` of
    /// English `quizzes`, never the `x` of `foxproof`).
    Harmony {
        tier: Vec<char>,
        map: Vec<(char, Option<char>, char)>,
        adjacent: bool,
    },
    /// A copy of `letter` (see [`pattern::COPY`]) is `to`.
    Copy { letter: char, to: char },
    /// Inside a stem that alternates (its paradigm's patterns end in
    /// [`ALTERNATES`]): each of `shifts` where what follows it begins as one
    /// of `after` says, a set of letters per place (the stem's end `+`
    /// among them, `$` the form's end): Finnish consonant gradation, `t → d
    /// after [a|o|u|h]; t → n after n; … before [o|u]+n$` (`katu`, `kadun`,
    /// `ranta`, `rannan`; Koskenniemi 1983 pp. 73–75).
    Inner {
        shifts: Vec<Shift>,
        after: Vec<Vec<Vec<char>>>,
    },
    /// Where the literal a form begins with meets the stem (see [`FRONT`]):
    /// the literal (as built, a copy marked) and the stem's first letters,
    /// the longest of `map`'s, become what `map` says: the Greek augment,
    /// `ἐ‹ἀ → ἠ, ὀ → ὠ, οἰ → ᾠ`. One law per literal (Smyth §§ 428–438: one
    /// augment, whatever vowel it meets), each of its letters learned from
    /// the words whose stems begin so, however few. First letters written
    /// without some of their marks (inside a compound, `συν|αρχω`) change
    /// as well, into `plain`'s (`α → η`).
    Front {
        literal: String,
        map: Vec<(String, String)>,
        plain: Vec<(String, String)>,
    },
}

/// One change of [`Change::Inner`]: after one of the letters, the first
/// string becomes the second (`t → d` after `[a|o|u|h]`).
pub type Shift = (Vec<char>, String, String);

/// One learned law.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Law {
    pub change: Change,
    /// The discovery words whose forms it gives.
    pub words: u32,
    /// Some of them.
    pub examples: Vec<String>,
    /// The discovery forms it changes from right to wrong.
    pub breaks: u32,
}

impl std::fmt::Display for Law {
    /// As a grammar states it: `ε+ο → +ου`, `[к|г|х]+ы → +и`, `न → ण after र,
    /// ष unless त, … comes between, not before ्`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let list = |l: &[char]| l.iter().map(char::to_string).collect::<Vec<_>>().join(", ");
        match &self.change {
            Change::Edge {
                stem,
                ending,
                to,
                earlier,
                left,
                right,
                ..
            } => {
                match stem.as_slice() {
                    [one] => write!(f, "{one}{BOUNDARY}{ending} → {to}")?,
                    many => write!(f, "[{}]{BOUNDARY}{ending} → {to}", many.join("|"))?,
                }
                if !earlier.is_empty() {
                    write!(f, " after a vowel earlier in the stem")?;
                }
                // The letters around it, as they come.
                let sets = |sets: &mut dyn Iterator<Item = &Vec<char>>| -> String {
                    sets.map(|s| match s.as_slice() {
                        [one] => one.to_string(),
                        many => {
                            let letters: Vec<String> = many.iter().map(char::to_string).collect();
                            format!("[{}]", letters.join("|"))
                        }
                    })
                    .collect()
                };
                if !left.is_empty() {
                    write!(f, " after {}", sets(&mut left.iter().rev()))?;
                }
                if !right.is_empty() {
                    write!(f, " before {}", sets(&mut right.iter()))?;
                }
                Ok(())
            }
            Change::Tier {
                letter,
                to,
                on,
                off,
                stop,
            } => {
                write!(f, "{letter} → {to} after {}", list(on))?;
                if !off.is_empty() {
                    write!(f, " unless {} comes between", list(off))?;
                }
                if !stop.is_empty() {
                    write!(f, ", not before {}", list(stop))?;
                }
                Ok(())
            }
            // `A → a after a, ı, o, u; e after e, i, ö, ü, none`.
            Change::Harmony {
                tier,
                map,
                adjacent,
            } => {
                let mut classes: Vec<char> = map.iter().map(|e| e.0).collect();
                classes.dedup();
                for (k, class) in classes.iter().enumerate() {
                    let sep = if k == 0 { "" } else { "; " };
                    // A copy: `V → that letter; a after none`.
                    let mine = map.iter().filter(|e| e.0 == *class);
                    if mine.clone().all(|&(_, t, v)| t.is_none_or(|t| t == v)) {
                        let none = mine.filter(|e| e.1.is_none()).map(|e| e.2);
                        write!(f, "{sep}{class} → that letter")?;
                        for v in none {
                            write!(f, "; {v} after none")?;
                        }
                        continue;
                    }
                    let mut values: Vec<(char, Vec<String>)> = Vec::new();
                    for &(_, t, v) in map.iter().filter(|e| e.0 == *class) {
                        let t = t.map_or("none".to_string(), String::from);
                        match values.iter_mut().find(|(w, _)| *w == v) {
                            Some((_, ts)) => ts.push(t),
                            None => values.push((v, vec![t])),
                        }
                    }
                    let values: Vec<String> = values
                        .iter()
                        .map(|(v, ts)| format!("{v} after {}", ts.join(", ")))
                        .collect();
                    write!(f, "{sep}{class} → {}", values.join("; "))?;
                }
                if *adjacent {
                    write!(f, " (the letter just before it, if one of {})", list(tier))
                } else {
                    write!(f, " (the nearest of {} before it, as written)", list(tier))
                }
            }
            Change::Copy { letter, to } => write!(f, "copy of {letter} → {to}"),
            // `t → d after [a|o|u|h], before [o|u]+n$, [o|u]+ss`.
            Change::Inner { shifts, after } => {
                // `.`: any letter; `[^a|e]`: any but these.
                let set = |s: &[char]| match s {
                    ['!'] => ".".to_string(),
                    ['!', but @ ..] => format!("[^{}]", list(but).replace(", ", "|")),
                    [one] => one.to_string(),
                    many => format!("[{}]", list(many).replace(", ", "|")),
                };
                let or = |s: &str| {
                    if s.is_empty() {
                        "∅".to_string()
                    } else {
                        s.to_string()
                    }
                };
                let shifts: Vec<String> = shifts
                    .iter()
                    .map(|(left, from, to)| {
                        format!("{} → {} after {}", or(from), or(to), set(left))
                    })
                    .collect();
                write!(
                    f,
                    "{} in alternating stems ({ALTERNATES})",
                    shifts.join("; ")
                )?;
                let paths: Vec<String> = after
                    .iter()
                    .map(|p| p.iter().map(|s| set(s)).collect())
                    .collect();
                if !paths.is_empty() {
                    write!(f, ", before {}", paths.join(", "))?;
                }
                Ok(())
            }
            // A copy as the pattern writes it: `%ε‹ἀ → ἠ, ὀ → ὠ`.
            Change::Front {
                literal,
                map,
                plain,
            } => {
                let said = |m: &[(String, String)]| -> String {
                    let each: Vec<String> = m.iter().map(|(a, b)| format!("{a} → {b}")).collect();
                    each.join(", ")
                };
                write!(f, "{literal}{FRONT}{}", said(map))?;
                if !plain.is_empty() {
                    write!(f, " ({})", said(plain))?;
                }
                Ok(())
            }
        }
    }
}

impl Change {
    /// Whether this is an unconditioned change at the stem's edge (no
    /// earlier-vowel or grown left/right context).
    fn plain_edge(&self) -> bool {
        matches!(
            self,
            Change::Edge {
                earlier,
                left,
                right,
                ..
            } if earlier.is_empty() && left.is_empty() && right.is_empty()
        )
    }

    /// A change at the stem's edge made only where one of `vowels` comes
    /// earlier in the stem; `None` for any other.
    fn after(&self, vowels: &[char]) -> Option<Change> {
        let mut twin = self.clone();
        match &mut twin {
            Change::Edge { earlier, .. } if earlier.is_empty() && !vowels.is_empty() => {
                *earlier = vowels.to_vec();
                Some(twin)
            }
            _ => None,
        }
    }

    /// Whether a change at the stem's edge may change a build with `window`
    /// around its boundary (see [`window`]); any other, wherever.
    fn meets(&self, (before, after): (&str, &str)) -> bool {
        match self {
            Change::Edge { stem, ending, .. } => {
                after.starts_with(ending.as_str())
                    && stem.iter().any(|l| before.ends_with(l.as_str()))
            }
            _ => true,
        }
    }

    /// Whether its rule may change `built`, a quick test before running
    /// it: a law at the stem's edge, by the letters around the boundary; on
    /// a tier, wherever its letter is; on a copy, wherever it is copied.
    fn applies(&self, built: &str) -> bool {
        match self {
            Change::Edge { .. } => self.meets(window(built)),
            Change::Tier { letter, .. } => built.contains(*letter),
            Change::Harmony { map, .. } => map.iter().any(|e| built.contains(e.0)),
            Change::Copy { letter, .. } => built.contains(&format!("{COPIED}{letter}")),
            Change::Inner { shifts, .. } => {
                built.ends_with(ALTERNATES)
                    && built.split_once(BOUNDARY).is_some_and(|(stem, _)| {
                        shifts
                            .iter()
                            .any(|(_, from, _)| stem.contains(from.as_str()))
                    })
            }
            Change::Front {
                literal,
                map,
                plain,
            } => built
                .split_once(FRONT)
                .filter(|(head, _)| front_matches(head, literal))
                .is_some_and(|(_, stem)| {
                    (map.iter().chain(plain)).any(|(s, _)| stem.starts_with(s.as_str()))
                }),
        }
    }

    /// As `sound-law` states it, as rule `name`.
    fn rule(&self, name: &str) -> Stated {
        let list = |l: &[char]| l.iter().map(char::to_string).collect::<Vec<_>>().join("|");
        match self {
            Change::Edge {
                stem,
                ending,
                to,
                keep,
                earlier,
                left,
                right,
            } => {
                let stem = stem.join("|");
                let (target, to) = if *keep {
                    (format!("{{x:[{stem}]}}"), format!("{{x}}{to}"))
                } else {
                    (stem, to.clone())
                };
                // A vowel, then none until the target.
                let mut before = if earlier.is_empty() {
                    String::new()
                } else {
                    let v = list(earlier);
                    format!("{{[{v}]}}{{![{v}]*}}")
                };
                let set = |s: &Vec<char>| format!("{{[{}]}}", list(s));
                before.extend(left.iter().rev().map(set));
                Stated {
                    target: format!("{target}{BOUNDARY}{ending}"),
                    to,
                    before,
                    after: right.iter().map(set).collect(),
                    ..Stated::default()
                }
            }
            // The letter is the ending's: the stem's are as the dictionary
            // writes them.
            Change::Tier {
                letter,
                to,
                on,
                off,
                stop,
            } => {
                let tier = list(&[on.as_slice(), off.as_slice()].concat());
                Stated {
                    target: letter.to_string(),
                    to: to.to_string(),
                    before: format!(
                        "{{t:[{}]}}{{a:![{tier}]*}}{BOUNDARY}{{b:![{tier}]*}}",
                        list(on)
                    ),
                    stop: if stop.is_empty() {
                        String::new()
                    } else {
                        format!("{{[{}]}}", list(stop))
                    },
                    ..Stated::default()
                }
            }
            // The class letter, the nearest tier letter before it as
            // written (or none), and the gap between: read on the output.
            Change::Harmony {
                tier,
                map,
                adjacent,
            } => {
                let mut classes: Vec<char> = map.iter().map(|e| e.0).collect();
                classes.dedup();
                let t = list(tier);
                Stated {
                    target: format!("{{x:[{}]}}", list(&classes)),
                    to: format!("{{x|{name}[t]}}"),
                    before: if *adjacent {
                        // The letter just before, the build's marks aside
                        // (`unpin+Ting`: the `n`, not the `+`).
                        format!(
                            "{{t:[{t}]?}}{{g:[{BOUNDARY}|{ALTERNATES}|{CHANGED}|{COPIED}|{FRONT}]*}}"
                        )
                    } else {
                        format!("{{t:[{t}]?}}{{g:![{t}]*}}")
                    },
                    agree: map
                        .iter()
                        .map(|(x, t, v)| {
                            (
                                x.to_string(),
                                t.map_or(String::new(), String::from),
                                v.to_string(),
                            )
                        })
                        .collect(),
                    iterative: true,
                    ..Stated::default()
                }
            }
            Change::Copy { letter, to } => Stated {
                target: format!("{COPIED}{letter}"),
                to: to.to_string(),
                ..Stated::default()
            },
            // One shift: its letters; several: a capture, which the law's
            // map gives by the letter before it (as it was where no shift
            // has that letter before it). Before each path's sets, then the
            // rest of the form, which an alternating stem's mark ends.
            Change::Inner { shifts, after } => {
                let (target, to, before, agree) = match shifts.as_slice() {
                    [(left, from, to)] => (
                        from.clone(),
                        format!("{to}{CHANGED}"),
                        format!("{{[{}]}}", list(left)),
                        Vec::new(),
                    ),
                    many => {
                        let mut froms: Vec<&str> = many.iter().map(|s| s.1.as_str()).collect();
                        froms.sort_unstable();
                        froms.dedup();
                        let mut lefts: Vec<char> = many.iter().flat_map(|s| s.0.clone()).collect();
                        lefts.sort_unstable();
                        lefts.dedup();
                        let agree: Vec<(String, String, String)> = froms
                            .iter()
                            .flat_map(|&f| lefts.iter().map(move |&l| (f, l)))
                            .map(|(f, l)| {
                                let to = many
                                    .iter()
                                    .find(|s| s.1 == f && s.0.contains(&l))
                                    .map_or(f.to_string(), |s| format!("{}{CHANGED}", s.2));
                                (f.to_string(), l.to_string(), to)
                            })
                            .collect();
                        (
                            format!("{{x:[{}]}}", froms.join("|")),
                            format!("{{x|{name}[l]}}"),
                            format!("{{l:[{}]}}", list(&lefts)),
                            agree,
                        )
                    }
                };
                let rights: Vec<String> = after
                    .iter()
                    .map(|path| {
                        let mut right = String::new();
                        for set in path {
                            match set.as_slice() {
                                ['$'] => break,
                                [BOUNDARY] => right.push(BOUNDARY),
                                ['!', but @ ..] => {
                                    let marks = [BOUNDARY, ALTERNATES, CHANGED, COPIED, FRONT];
                                    let but: Vec<char> = marks.iter().chain(but).copied().collect();
                                    right.push_str(&format!("{{![{}]}}", list(&but)));
                                }
                                letters => right.push_str(&format!("{{[{}]}}", list(letters))),
                            }
                        }
                        // The change is in the stem: the stem's end follows.
                        if path.last().is_some_and(|s| s.as_slice() == ['$']) {
                            right.push(ALTERNATES);
                        } else {
                            if !path.iter().any(|s| s.as_slice() == [BOUNDARY]) {
                                right.push_str(&format!("{{![{BOUNDARY}]*}}{BOUNDARY}"));
                            }
                            right.push_str(&format!("{{![{ALTERNATES}]*}}{ALTERNATES}"));
                        }
                        right.push('$');
                        right
                    })
                    .collect();
                // No context: nowhere (the mark ends a form once).
                let (after, or) = match rights.split_first() {
                    Some((first, rest)) => (first.clone(), rest.to_vec()),
                    None => (format!("{ALTERNATES}{ALTERNATES}$"), Vec::new()),
                };
                Stated {
                    target,
                    to,
                    before,
                    after,
                    or,
                    agree,
                    ..Stated::default()
                }
            }
            // A capture, whose letters become those the law says.
            Change::Front {
                literal,
                map,
                plain,
            } => {
                let map: Vec<(String, String)> = map.iter().chain(plain).cloned().collect();
                let letters: Vec<&str> = map.iter().map(|(c, _)| c.as_str()).collect();
                let mut front = String::with_capacity(literal.len());
                for c in literal.chars() {
                    if c == pattern::COPY {
                        front.push(COPIED);
                        front.push_str("{.}");
                    } else {
                        front.push(c);
                    }
                }
                Stated {
                    target: format!("^{front}{FRONT}{{x:[{}]}}", letters.join("|")),
                    to: format!("{{x|{name}}}"),
                    map,
                    ..Stated::default()
                }
            }
        }
    }
}

/// A law as `sound-law` states it: what changes into what, what must come
/// before, and what after stops it; the letters a captured letter becomes
/// (`{x|law}`), or becomes by the letter captured before it
/// (`{x|law[t]}`); and whether it reads its own output.
#[derive(Default)]
struct Stated {
    target: String,
    to: String,
    before: String,
    after: String,
    stop: String,
    map: Vec<(String, String)>,
    agree: Vec<(String, String, String)>,
    iterative: bool,
    /// What may follow instead of `after`.
    or: Vec<String>,
}

/// Each law as `sound-law` states it, named `law0`, `law1`, ….
fn stated(changes: &[Change]) -> Vec<(String, Stated)> {
    changes
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let name = format!("law{i}");
            let stated = c.rule(&name);
            (name, stated)
        })
        .collect()
}

/// The laws in `sound-law`'s notation (what `sound_law::sound_laws!` and
/// `flexion::laws!` read), in order: the correspondence maps, the agreement
/// maps, and a rule line per law (`law0: "к+ы" => "к+и";`).
pub struct Notation {
    pub maps: Vec<String>,
    pub agreements: Vec<String>,
    pub rules: Vec<String>,
}

/// `s` as a Rust string literal: quotes and backslashes escaped, every
/// letter and mark as it is.
fn literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The laws written in `sound-law`'s notation (see [`Notation`]): what
/// [`compile`] compiles.
pub fn notation(changes: &[Change]) -> Notation {
    let mut out = Notation {
        maps: Vec::new(),
        agreements: Vec::new(),
        rules: Vec::new(),
    };
    for (name, s) in stated(changes) {
        if !s.map.is_empty() {
            let entries: Vec<String> = s
                .map
                .iter()
                .map(|(a, b)| format!("{} => {}", literal(a), literal(b)))
                .collect();
            out.maps.push(format!("{name} = [{}];", entries.join(", ")));
        } else if !s.agree.is_empty() {
            let entries: Vec<String> = s
                .agree
                .iter()
                .map(|(a, k, b)| format!("({}, {}) => {}", literal(a), literal(k), literal(b)))
                .collect();
            out.agreements
                .push(format!("{name} = [{}];", entries.join(", ")));
        }
        let mut line = name.clone();
        if s.iterative {
            line.push_str("[iterative]");
        }
        line.push_str(&format!(": {} => {}", literal(&s.target), literal(&s.to)));
        if !s.before.is_empty() || !s.after.is_empty() || !s.or.is_empty() {
            line.push_str(&format!(
                " / {} _ {}",
                literal(&s.before),
                literal(&s.after)
            ));
            for or in &s.or {
                line.push_str(&format!(" | {}", literal(or)));
            }
        }
        if !s.stop.is_empty() {
            line.push_str(&format!(" unless \"\" _ {}", literal(&s.stop)));
        }
        line.push(';');
        out.rules.push(line);
    }
    out
}

/// The laws compiled, in order.
pub fn compile(changes: &[Change]) -> Option<Program<'static>> {
    let texts = stated(changes);
    let pairs: Vec<Vec<(&str, &str)>> = texts
        .iter()
        .map(|(_, s)| {
            s.map
                .iter()
                .map(|(a, b)| (a.as_str(), b.as_str()))
                .collect()
        })
        .collect();
    let triples: Vec<Vec<(&str, &str, &str)>> = texts
        .iter()
        .map(|(_, s)| {
            let agree = s.agree.iter();
            agree
                .map(|(a, k, b)| (a.as_str(), k.as_str(), b.as_str()))
                .collect()
        })
        .collect();
    let maps: Vec<Map<'_>> = texts
        .iter()
        .zip(pairs.iter().zip(&triples))
        .filter_map(
            |((name, _), (pairs, triples))| match (pairs.is_empty(), triples.is_empty()) {
                (false, _) => Some(Map::new(name, pairs)),
                (true, false) => Some(Map::keyed(name, triples)),
                (true, true) => None,
            },
        )
        .collect();
    let ors: Vec<Vec<&str>> = texts
        .iter()
        .map(|(_, s)| s.or.iter().map(String::as_str).collect())
        .collect();
    let rules: Vec<Rule<'_>> = texts
        .iter()
        .zip(&ors)
        .map(|((name, s), or)| {
            let rule = Rule::new(name, &s.target, &s.to)
                .in_context(&s.before, &s.after)
                .or_before(or);
            let rule = if s.stop.is_empty() {
                rule
            } else {
                rule.unless_context("", &s.stop)
            };
            if s.iterative { rule.iterative() } else { rule }
        })
        .collect();
    RuleSet::new_with_maps(&[], &maps, &rules).compile().ok()
}

/// A word, as the learner sees it: its letters, and per cell its usual form
/// (`None` where the dictionary has none, or the cell is derived).
#[derive(Debug)]
pub struct Word<'w> {
    pub letters: &'w str,
    pub forms: Vec<Option<&'w str>>,
}

/// The fewest words a law must give forms of.
pub(crate) const MIN_WORDS: usize = 5;
/// Fewest initial-support words for a plain `Change::Edge` candidate: earlier
/// laws in the greedy loop can bring additional words into its paradigm.
const MIN_EDGE_CANDIDATE: usize = 3;
/// Fewest words for a zero-break plain `Change::Edge` law (`breaks == 0`,
/// present in both split halves).
const MIN_WORDS_CLEAN: usize = 4;
/// Fewest forms a zero-break plain `Change::Edge` law below [`MIN_WORDS`]
/// must fix.
const MIN_FORMS_CLEAN: usize = 6;
/// The fewest cells a law must give forms in.
const MIN_CELLS: usize = 2;
/// The most forms a law may break, as a share of the forms it fixes.
const BREAKS: f64 = 0.05;
/// The more general paradigms a word's paradigm is compared with.
const NEIGHBOURS: usize = 4;
/// Discovery budget, raised only if needed to sample every occupied paradigm.
const LAWS_SAMPLE: usize = 15_000;

/// One of the paradigms a word could take, and what it builds: per form
/// the word has, the form marked at the stem's edge, after the laws so far.
#[derive(Clone)]
struct Reading {
    paradigm: usize,
    builds: Vec<String>,
    /// How many of them are the word's forms.
    right: usize,
}

/// A build: its word, its reading, its place among the word's forms.
type At = (usize, usize, usize);

/// A law kept, the words whose forms it gives, and how many forms.
type Kept = (Law, Vec<usize>, usize);

/// Take the first word of every occupied paradigm, then fill the budget
/// with the earliest remaining words. Return indices in corpus order;
/// `None` leaves discovery unsampled.
fn stratified(assignment: &[u16], paradigms: usize, limit: usize) -> Option<Vec<usize>> {
    if assignment.len() <= limit {
        return None;
    }
    let mut seen = vec![false; paradigms];
    let mut selected = Vec::new();
    let mut rest = Vec::new();
    for (i, &p) in assignment.iter().enumerate() {
        let seen = seen.get_mut(usize::from(p))?;
        if !*seen {
            *seen = true;
            selected.push(i);
        } else if selected.len() + rest.len() < limit {
            rest.push(i);
        }
    }
    let limit = limit.max(selected.len());
    if limit >= assignment.len() {
        return None;
    }
    selected.extend(rest.into_iter().take(limit - selected.len()));
    selected.sort_unstable();
    Some(selected)
}

/// The laws, and the paradigms and assignment once the words they explain
/// have joined more general paradigms.
pub fn learn<'s>(
    orthography: &Orthography<'_>,
    words: &[Word<'_>],
    paradigms: Vec<Paradigm<'s>>,
    assignment: Vec<u16>,
    trace: &mut crate::trace::Trace,
) -> (
    Vec<Law>,
    Option<Program<'static>>,
    Vec<Paradigm<'s>>,
    Vec<u16>,
) {
    learn_with_harmony(orthography, words, paradigms, assignment, trace, &[])
}

pub fn learn_with_harmony<'s>(
    orthography: &Orthography<'_>,
    words: &[Word<'_>],
    paradigms: Vec<Paradigm<'s>>,
    assignment: Vec<u16>,
    trace: &mut crate::trace::Trace,
    seed_harmony: &[Law],
) -> (
    Vec<Law>,
    Option<Program<'static>>,
    Vec<Paradigm<'s>>,
    Vec<u16>,
) {
    learn_with_limit_and_harmony(
        orthography,
        words,
        paradigms,
        assignment,
        trace,
        LAWS_SAMPLE,
        seed_harmony,
    )
}

#[cfg(test)]
fn learn_with_limit<'s>(
    orthography: &Orthography<'_>,
    full_words: &[Word<'_>],
    paradigms: Vec<Paradigm<'s>>,
    full_assignment: Vec<u16>,
    trace: &mut crate::trace::Trace,
    limit: usize,
) -> (
    Vec<Law>,
    Option<Program<'static>>,
    Vec<Paradigm<'s>>,
    Vec<u16>,
) {
    learn_with_limit_and_harmony(
        orthography,
        full_words,
        paradigms,
        full_assignment,
        trace,
        limit,
        &[],
    )
}

fn learn_with_limit_and_harmony<'s>(
    orthography: &Orthography<'_>,
    full_words: &[Word<'_>],
    paradigms: Vec<Paradigm<'s>>,
    full_assignment: Vec<u16>,
    trace: &mut crate::trace::Trace,
    limit: usize,
    seed_harmony: &[Law],
) -> (
    Vec<Law>,
    Option<Program<'static>>,
    Vec<Paradigm<'s>>,
    Vec<u16>,
) {
    let selected = (full_words.len() == full_assignment.len())
        .then(|| stratified(&full_assignment, paradigms.len(), limit))
        .flatten();
    let sample_words: Vec<Word<'_>> = selected
        .iter()
        .flatten()
        .filter_map(|&i| full_words.get(i))
        .map(|w| Word {
            letters: w.letters,
            forms: w.forms.clone(),
        })
        .collect();
    let (words, assignment, mut sample) = match selected {
        Some(indices) => {
            let homes = indices
                .iter()
                .filter_map(|&i| full_assignment.get(i).copied())
                .collect();
            (
                sample_words.as_slice(),
                homes,
                Some((indices, full_assignment)),
            )
        }
        None => (full_words, full_assignment, None),
    };
    let original_count = paradigms.len();
    // Harmony first: the other laws see its class letters filled.
    let (harmony, paradigms, assignment) = harmony::learn(
        orthography,
        words,
        full_words,
        paradigms,
        assignment,
        seed_harmony,
    );
    trace.mark("laws: harmony");
    // Harmony maps every member of an original paradigm to the same ID,
    // and the sample contains a member of every occupied paradigm.
    if let Some((indices, homes)) = &mut sample {
        let mut remap = vec![None; original_count];
        for (&i, &new) in indices.iter().zip(&assignment) {
            if let Some(slot) = homes
                .get(i)
                .and_then(|&old| remap.get_mut(usize::from(old)))
            {
                *slot = Some(new);
            }
        }
        for a in homes {
            if let Some(Some(new)) = remap.get(usize::from(*a)) {
                *a = *new;
            }
        }
    }
    let filled: Vec<Change> = harmony.iter().map(|l| l.change.clone()).collect();
    let pre = (!filled.is_empty()).then(|| compile(&filled)).flatten();
    let pre = pre.as_ref();
    let cells = paradigms
        .first()
        .map_or(0, |p| p.table.split('\t').count().saturating_sub(1));
    // A paradigm is more general than another when its lemma fixes fewer
    // letters (`~ω` takes `ποιεω` as well as `λυω`); of equally general
    // ones, the commoner. A paradigm's twin whose stems alternate is as
    // general as it.
    let mut rank: Vec<(usize, usize)> = paradigms
        .iter()
        .enumerate()
        .map(|(i, p)| (p.lemma.chars().filter(|&c| c != '~').count(), i))
        .collect();
    if let Some((_, homes)) = &sample {
        // Harmony compacts by sample counts, which may put a merged
        // paradigm ahead of a commoner one in the full corpus.
        let mut count = vec![0usize; paradigms.len()];
        for &home in homes {
            if let Some(n) = count.get_mut(usize::from(home)) {
                *n += 1;
            }
        }
        let mut order: Vec<_> = (0..paradigms.len()).collect();
        order.sort_by_key(|&p| (std::cmp::Reverse(count.get(p).copied().unwrap_or(0)), p));
        for (commonness, p) in order.into_iter().enumerate() {
            if let Some(r) = rank.get_mut(p) {
                r.1 = commonness;
            }
        }
    }
    let mut neighbours = neighbours(&paradigms, cells, |p| {
        rank.get(p).copied().unwrap_or((usize::MAX, p))
    });
    let originals = paradigms.len();
    let (paradigms, twins) = twins(orthography, words, paradigms, &assignment, pre, &rank);
    trace.mark("laws: twins");
    for (twin, of, _) in &twins {
        rank.push(rank.get(*of).copied().unwrap_or((usize::MAX, *twin)));
    }
    for (twin, _, from) in &twins {
        for &p in from {
            if let Some(n) = neighbours.get_mut(p) {
                n.push(*twin);
            }
        }
    }
    let rank = |p: usize| rank.get(p).copied().unwrap_or((usize::MAX, p));
    let forms: Vec<Vec<&str>> = words
        .iter()
        .map(|w| w.forms.iter().flatten().copied().collect())
        .collect();
    let cells_of: Vec<Vec<usize>> = words
        .iter()
        .map(|w| {
            w.forms
                .iter()
                .enumerate()
                .filter_map(|(c, f)| f.map(|_| c))
                .collect()
        })
        .collect();
    let owned: Vec<(&Word<'_>, &u16)> = words.iter().zip(&assignment).collect();
    let readings: Vec<Vec<Reading>> = crate::par::map(&owned, |&(w, &own)| {
        let own = usize::from(own);

        std::iter::once(own)
            .chain(neighbours.get(own).into_iter().flatten().copied())
            .filter_map(|p| reading(orthography, &paradigms, p, w, pre))
            .filter(|r| r.paradigm < originals || alternates(r, w))
            .collect()
    });
    trace.mark("laws: readings");
    // Every change that would let a word's paradigm (where a change explains
    // the form), or a more general one (all its forms), build a form it has,
    // with the words it would do that for.
    let mut support: HashMap<Change, u32> = HashMap::default();
    let pairs: Vec<(&Vec<Reading>, &Vec<&str>)> = readings.iter().zip(&forms).collect();
    let each = crate::par::map(&pairs, |&(rs, fs)| {
        let Some(own) = rs.first() else {
            return Vec::new();
        };
        let mut mine: Vec<Change> = own
            .builds
            .iter()
            .zip(fs)
            .filter(|(b, f)| !same(b, f))
            .flat_map(|(b, f)| explain_with(b, f, orthography))
            .collect();
        mine.extend(
            rs.iter()
                .skip(1)
                .filter_map(|r| options(own, r, fs, orthography))
                .flatten(),
        );
        mine.sort();
        mine.dedup();
        mine
    });
    for edit in each.into_iter().flatten() {
        *support.entry(edit).or_default() += 1;
    }
    // Where a literal meets the stem: one law per literal.
    let fronts = pooled(&mut support);
    let mut candidates: Vec<(Change, u32)> = classes(&support);
    candidates.extend(fronts);
    // A change inside a stem after several letters is tried after them all
    // only.
    let grouped = lefts(&support);
    let pair = |c: &Change| match c {
        Change::Inner { shifts, .. } => match shifts.as_slice() {
            [(_, from, to)] => Some((from.clone(), to.clone())),
            _ => None,
        },
        _ => None,
    };
    let after_several: crate::HashSet<(String, String)> =
        grouped.iter().filter_map(|(c, _)| pair(c)).collect();
    support.retain(|c, _| pair(c).is_none_or(|p| !after_several.contains(&p)));
    let held: Vec<bool> = words.iter().map(|w| held_out(w.letters)).collect();
    candidates.extend(grouped);
    candidates.extend(support);
    candidates.extend(tiers(&readings, &forms, &held));
    candidates.retain(|(c, n)| {
        let min = if c.plain_edge() {
            MIN_EDGE_CANDIDATE
        } else {
            MIN_WORDS
        };
        *n as usize >= min
    });
    candidates.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    // Each change at the stem's edge also where a vowel comes earlier in the
    // stem, right after it: kept where the change alone breaks too much.
    let mut vowels: Vec<char> = words
        .iter()
        .flat_map(|w| w.letters.chars())
        .filter(|&c| orthography.is_vowel(c))
        .collect();
    vowels.sort_unstable();
    vowels.dedup();
    let candidates: Vec<(Change, u32)> = candidates
        .into_iter()
        .flat_map(|(change, n)| {
            let twin = change.after(&vowels).map(|c| (c, n));
            std::iter::once((change, n)).chain(twin)
        })
        .collect();
    trace.mark("laws: candidates");
    let (laws, moved) = greedy(
        &candidates,
        readings,
        &forms,
        &cells_of,
        assignment.clone(),
        &rank,
        &Halves {
            held: &held,
            vowels: &vowels,
            cells: &cells_of,
        },
        BATCH,
    );
    let kept = laws
        .into_iter()
        .filter(|(l, users, forms)| {
            pays(users.len(), l.breaks, *forms, l.change.plain_edge())
                && (users.len() >= MIN_WORDS || split_supported(users.iter().copied(), &held))
        })
        .map(|(mut law, users, _)| {
            law.words = u32::try_from(users.len()).unwrap_or(u32::MAX);
            law.examples = users
                .iter()
                .take(4)
                .filter_map(|&w| words.get(w).map(|w| w.letters.to_string()))
                .collect();
            law
        });
    let mut laws: Vec<Law> = harmony.into_iter().chain(kept).collect();
    plain(orthography, &mut laws);
    // A word stays where it was unless, under the laws kept, the paradigm
    // it moved to builds its forms as well. Its builds in each, made once:
    // only the laws change.
    let [plain, last] = &moved;
    let tried: Vec<[u16; 3]> = (assignment.iter().zip(plain.iter().zip(last)))
        .map(|(&was, (&mid, &now))| [was, mid, now])
        .collect();
    let builds: Vec<Vec<(u16, Option<Vec<String>>)>> =
        crate::par::map(&tried.iter().zip(words).collect::<Vec<_>>(), |&(ps, w)| {
            let mut out: Vec<(u16, Option<Vec<String>>)> = Vec::new();
            for &p in ps {
                if !out.iter().any(|(q, _)| *q == p) {
                    let r = reading(orthography, &paradigms, usize::from(p), w, None);
                    out.push((p, r.map(|r| r.builds)));
                }
            }
            out
        });
    // Each law compiled alone, by its number (its place in `laws` now).
    let singles: Vec<Option<Program<'static>>> = (laws.iter())
        .map(|l| compile(std::slice::from_ref(&l.change)))
        .collect();
    // The words `who` as `program` (of the laws numbered `names`) settles
    // them, and, where it runs as its laws alone, the laws that changed a
    // build of each: a law that changed none of a word's builds, dropped,
    // leaves it as it was. A word stays where it was unless the paradigm
    // it moved to builds as many of its forms.
    type Settled = ((u16, usize), Option<Vec<usize>>);
    let settle = |program: Option<&Program<'static>>, names: &[usize], who: &[usize]| {
        let each = alone(program, names, &singles);
        crate::par::map(who, |&i| -> Settled {
            let (Some(&[was, mid, now]), Some(builds), Some(w)) =
                (tried.get(i), builds.get(i), words.get(i))
            else {
                return ((0, 0), Some(Vec::new()));
            };
            let mut fired = Vec::new();
            let mut built = |b: &String| match (&each, program) {
                (None, p) => p.map_or_else(|| b.clone(), |p| p.apply(b)),
                (Some(each), _) => in_turn(each, names, b, &mut fired),
            };
            let mut right = |p: u16| {
                let Some((_, Some(builds))) = builds.iter().find(|(q, _)| *q == p) else {
                    return 0;
                };
                let forms = w.forms.iter().flatten();
                (builds.iter().zip(forms))
                    .filter(|(b, f)| same(&built(b), f))
                    .count()
            };
            let mine = right(was);
            let settled = [now, mid]
                .into_iter()
                .filter(|&p| p != was)
                .map(|p| (p, right(p)))
                .find(|&(_, r)| r >= mine)
                .unwrap_or((was, mine));
            (settled, each.is_some().then_some(fired))
        })
    };
    let compiled = |laws: &[Law]| {
        let changes: Vec<Change> = laws.iter().map(|l| l.change.clone()).collect();
        (!laws.is_empty()).then(|| compile(&changes)).flatten()
    };
    // The laws without those of `change`, their numbers and program, and
    // the words settled again: only those the laws dropped changed, where
    // both programs run as their laws alone.
    struct Now {
        laws: Vec<Law>,
        names: Vec<usize>,
        program: Option<Program<'static>>,
        words: Vec<Settled>,
    }
    let without = |now: &Now, change: &Change| {
        let (laws, names, settled) = (&now.laws, &now.names, &now.words);
        let (stay, gone): (Vec<_>, Vec<_>) =
            (laws.iter().zip(names)).partition(|(l, _)| l.change != *change);
        let less: Vec<Law> = stay.iter().map(|e| e.0.clone()).collect();
        let named: Vec<usize> = stay.iter().map(|e| *e.1).collect();
        let p = compiled(&less);
        let all =
            alone(p.as_ref(), &named, &singles).is_none() || settled.iter().any(|s| s.1.is_none());
        let changed =
            |s: &Settled| all || (s.1.iter().flatten()).any(|f| gone.iter().any(|g| g.1 == f));
        let who: Vec<usize> = (0..settled.len())
            .filter(|&i| settled.get(i).is_some_and(changed))
            .collect();
        let mut settled = settled.clone();
        for (&i, s) in who.iter().zip(settle(p.as_ref(), &named, &who)) {
            if let Some(slot) = settled.get_mut(i) {
                *slot = s;
            }
        }
        Now {
            laws: less,
            names: named,
            program: p,
            words: settled,
        }
    };
    let total = |s: &[Settled]| s.iter().map(|s| s.0.1).sum::<usize>();
    let assigned = |s: &[Settled]| s.iter().map(|s| s.0.0).collect::<Vec<u16>>();
    // A law grown context must pay in the end too, with the words where
    // they settled: dropped where the grammar builds as many forms without
    // it.
    trace.mark("laws: greedy");
    let program = compiled(&laws);
    let names: Vec<usize> = (0..laws.len()).collect();
    let settled = settle(
        program.as_ref(),
        &names,
        &(0..words.len()).collect::<Vec<_>>(),
    );
    let mut now = Now {
        laws,
        names,
        program,
        words: settled,
    };
    let grown: Vec<Change> = (now.laws.iter())
        .map(|l| l.change.clone())
        .filter(|c| matches!(c, Change::Edge { left, right, .. } if !left.is_empty() || !right.is_empty()))
        .collect();
    for change in grown {
        let next = without(&now, &change);
        if total(&next.words) >= total(&now.words) {
            now = next;
        }
    }
    // A law inside alternating stems pays in bits (see `crate::bits`): the
    // grammar is shorter with it, its paradigms that have words, its laws
    // and the forms it gets wrong (listed) counted, than without it.
    trace.mark("laws: settle");
    let alphabet: crate::HashSet<char> = forms.iter().flatten().flat_map(|f| f.chars()).collect();
    let prices = crate::bits::Prices::new(alphabet.len(), cells);
    let all: usize = forms.iter().map(Vec::len).sum();
    let letters: usize = forms.iter().flatten().map(|f| f.chars().count()).sum();
    #[allow(clippy::cast_precision_loss)]
    let listed = prices.cell + prices.letter * (letters as f64 / all.max(1) as f64 + 1.0);
    let cost = |laws: &[Law], assignment: &[u16], right: usize| -> f64 {
        let mut used = vec![false; paradigms.len()];
        for &a in assignment {
            if let Some(u) = used.get_mut(usize::from(a)) {
                *u = true;
            }
        }
        let tables: f64 = paradigms
            .iter()
            .zip(&used)
            .filter(|(_, u)| **u)
            .map(|(p, _)| {
                let cells: f64 = p.table.split('\t').map(|c| prices.text(c)).sum();
                crate::bits::ITEM + cells
            })
            .sum();
        let stated: f64 = laws
            .iter()
            .map(|l| crate::bits::ITEM + prices.text(&l.to_string()))
            .sum();
        #[allow(clippy::cast_precision_loss)]
        let wrong = all.saturating_sub(right) as f64 * listed;
        tables + stated + wrong
    };
    let inner: Vec<Change> = (now.laws.iter())
        .map(|l| l.change.clone())
        .filter(|c| matches!(c, Change::Inner { .. }))
        .collect();
    let price = |n: &Now| cost(&n.laws, &assigned(&n.words), total(&n.words));
    for change in inner {
        let next = without(&now, &change);
        if price(&next) <= price(&now) {
            now = next;
        }
    }
    let Now {
        laws,
        program,
        words: settled,
        ..
    } = now;
    let assignment = assigned(&settled);
    let before: Vec<String> = paradigms
        .iter()
        .take(originals)
        .map(|p| p.name.to_string())
        .collect();
    trace.mark("laws: alternating");
    let (laws, program) = merged_program(laws, program, compile);
    let (words, assignment) = if let Some((indices, homes)) = sample {
        // Keep even paradigms emptied by the sample's moves until the rest
        // have been fitted. Rank and neighbours still use discovery IDs.
        for n in &mut neighbours {
            n.sort_by_key(|&p| rank(p));
        }
        let mut sampled = indices.into_iter().zip(assignment).peekable();
        let to_fit: Vec<_> = full_words
            .iter()
            .zip(homes)
            .enumerate()
            .map(|(i, (w, own))| {
                let settled = sampled.next_if(|(j, _)| *j == i).map(|(_, a)| a);
                (w, own, settled)
            })
            .collect();
        let has_post_harmony = laws
            .iter()
            .any(|l| !matches!(l.change, Change::Harmony { .. }));
        let has_inner = laws
            .iter()
            .any(|l| matches!(l.change, Change::Inner { .. }));
        let assignment = crate::par::map(&to_fit, |&(w, own, settled)| {
            if let Some(a) = settled {
                return a;
            }
            let home = usize::from(own);
            let Some(candidates) = neighbours.get(home) else {
                return own;
            };
            if !has_post_harmony || candidates.is_empty() {
                return own;
            }
            let read = |p, program| reading(orthography, &paradigms, p, w, program);
            let mine = read(home, program.as_ref()).map_or(0, |r| r.right);
            let mut improved = mine > read(home, pre).map_or(0, |r| r.right);
            let mut best = None;
            // A twin needs a surviving inner law and evidence of stem
            // alternation before the new laws. As in greedy, a tie moves
            // only if some eligible reading improved.
            for &p in candidates {
                let (Ok(id), Some(before)) = (u16::try_from(p), read(p, pre)) else {
                    continue;
                };
                if !(p < originals || (has_inner && alternates(&before, w))) {
                    continue;
                }
                if let Some(after) = read(p, program.as_ref()) {
                    improved |= after.right > before.right;
                    if best.is_none() && after.right >= mine {
                        best = Some(id);
                    }
                    if improved && let Some(best) = best {
                        return best;
                    }
                }
            }
            own
        });
        trace.mark("laws: assignment");
        (full_words, assignment)
    } else {
        (words, assignment)
    };
    let (mut paradigms, assignment) = drop_empty(paradigms, assignment);
    // A twin with words is named after the word a paradigm it took the
    // words of was named after (commonest first), else its first word no
    // paradigm is named after.
    let mut names: crate::HashSet<String> = paradigms.iter().map(|p| p.name.to_string()).collect();
    for (p, par) in paradigms.iter_mut().enumerate() {
        if !par.lemma.ends_with(ALTERNATES) {
            continue;
        }
        let mine: Vec<&str> = assignment
            .iter()
            .zip(words)
            .filter(|(a, _)| usize::from(**a) == p)
            .map(|(_, w)| w.letters)
            .collect();
        let named = before.iter().find(|n| mine.contains(&n.as_str()));
        let first = mine.iter().find(|n| !names.contains(**n));
        if let Some(name) = named
            .map(String::as_str)
            .filter(|n| !names.contains(*n))
            .or(first.copied())
        {
            names.insert(name.to_string());
            par.name = Cow::Owned(name.to_string());
        }
    }
    (laws, program, paradigms, assignment)
}

/// Laws that are one law, stated once: those that differ only in the stem
/// letters they follow (Russian `ы → и` after `к`, `г`, `х`, `ш`, `ч`, `ж`, `щ`).
fn merged_program(
    laws: Vec<Law>,
    program: Option<Program<'static>>,
    compile: impl Fn(&[Change]) -> Option<Program<'static>>,
) -> (Vec<Law>, Option<Program<'static>>) {
    // The laws stated are the laws run: merged only where the merged compile.
    let merged = merge(&laws);
    if merged.len() == laws.len() {
        return (laws, program);
    }
    let changes: Vec<Change> = merged.iter().map(|l| l.change.clone()).collect();
    match compile(&changes) {
        Some(compiled) => (merged, Some(compiled)),
        None => (laws, program),
    }
}

/// `program` (of the laws numbered `names`) as those laws compiled alone
/// (`singles`, by number), to run in turn (see [`in_turn`]): the same, where
/// its rules are theirs but for their names; `None` where they aren't.
fn alone<'p>(
    program: Option<&Program<'static>>,
    names: &[usize],
    singles: &'p [Option<Program<'static>>],
) -> Option<Vec<&'p Program<'static>>> {
    let rules = program.map_or(&[][..], |p| p.rules());
    let alike = |(&n, rule): (&usize, &CompiledRule<'static>)| {
        let single = singles.get(n)?.as_ref()?;
        let [one] = single.rules() else { return None };
        let mut named = rule.clone();
        named.name.clone_from(&one.name);
        (named == *one).then_some(single)
    };
    (rules.len() == names.len())
        .then(|| names.iter().zip(rules).map(alike).collect())
        .flatten()
}

/// `built` through `laws` (numbered `names`) in turn, as `Program::apply`
/// runs a program's rules, with the number of each that changed it added
/// to `fired`.
fn in_turn(laws: &[&Program<'_>], names: &[usize], built: &str, fired: &mut Vec<usize>) -> String {
    let mut word = built.to_string();
    for (law, &n) in laws.iter().zip(names) {
        let mut required = law.rules().iter().flat_map(|r| r.required.iter());
        if !required.all(|r| word.contains(&**r)) {
            continue;
        }
        let next = law.apply(&word);
        if next != word {
            fired.push(n);
            word = next;
        }
    }
    word
}

/// `laws` with those that are one law stated once (see [`learn`]): an edge
/// law takes in a later one with every field but its stem letters the same,
/// where every law between them is one that neither reads nor writes what
/// they do (a front law is one law per literal already). Laws apart from those don't meet the same letters, so the
/// laws give what they gave.
fn merge(laws: &[Law]) -> Vec<Law> {
    let mut out: Vec<Law> = Vec::with_capacity(laws.len());
    let mut taken = vec![false; laws.len()];
    for (i, law) in laws.iter().enumerate() {
        if taken.get(i) == Some(&true) {
            continue;
        }
        let mut law = law.clone();
        for (j, later) in laws.iter().enumerate().skip(i + 1) {
            if taken.get(j) == Some(&true) {
                continue;
            }
            // The laws between, but those taken in already: they stand here.
            let between: Vec<Law> = (i + 1..j)
                .filter(|&k| taken.get(k) != Some(&true))
                .filter_map(|k| laws.get(k).cloned())
                .collect();
            if let Some(change) = joined(&law.change, &later.change, &between) {
                law.change = change;
                law.words += later.words;
                law.breaks += later.breaks;
                for e in &later.examples {
                    if law.examples.len() < 4 && !law.examples.contains(e) {
                        law.examples.push(e.clone());
                    }
                }
                if let Some(t) = taken.get_mut(j) {
                    *t = true;
                }
            } else if !apart(&law.change, &later.change) {
                // A law that meets the same letters: nothing after it joins.
                break;
            }
        }
        out.push(law);
    }
    out
}

/// `a` and `b` as one law, if they are edge laws that are one but for their
/// stem letters, and every law in `between` is apart from them.
fn joined(a: &Change, b: &Change, between: &[Law]) -> Option<Change> {
    if !between.iter().all(|l| apart(a, &l.change)) {
        return None;
    }
    let (mut a, mut b) = (kept(a), kept(b));
    let (Change::Edge { stem, .. }, Change::Edge { stem: other, .. }) = (&a, &mut b) else {
        return None;
    };
    let more: Vec<String> = other
        .iter()
        .filter(|s| !stem.contains(s))
        .cloned()
        .collect();
    other.clone_from(stem);
    if a != b {
        return None;
    }
    if let Change::Edge { stem, .. } = &mut a {
        stem.extend(more);
    }
    Some(a)
}

/// `change` with the stem letter it writes again kept instead (`к+ы → к+и`
/// is `[к]+ы → +и`): the same law, which joins others kept so.
fn kept(change: &Change) -> Change {
    match change {
        Change::Edge {
            stem,
            to,
            keep: false,
            ..
        } if let [one] = stem.as_slice()
            && let Some(rest) = to.strip_prefix(one.as_str())
            && rest.starts_with(BOUNDARY) =>
        {
            let mut change = change.clone();
            if let Change::Edge { to, keep, .. } = &mut change {
                *to = rest.to_string();
                *keep = true;
            }
            change
        }
        _ => change.clone(),
    }
}

/// Whether law `other` can't meet what `law` reads or writes: an edge law
/// of another ending, whose replacement doesn't write `law`'s ending,
/// beside an edge law; any edge law beside a front law (they meet the
/// stem's two ends); a front law of another literal beside a front law.
fn apart(law: &Change, other: &Change) -> bool {
    match (law, other) {
        (Change::Edge { ending, .. }, Change::Edge { ending: e2, to, .. }) => {
            ending != e2 && !to.contains(ending.as_str())
        }
        (Change::Front { .. }, Change::Edge { .. }) => true,
        // Each reads the literal a form begins with, and writes it away.
        (Change::Front { literal, .. }, Change::Front { literal: l2, .. }) => literal != l2,
        _ => false,
    }
}

/// A twin (see [`twins`]): its place, the paradigm it is a twin of, and
/// the paradigms it may take the words of.
type Twin = (usize, usize, Vec<usize>);

/// The words of a paradigm its more general paradigms are tried on, to find
/// those whose twin with alternating stems builds them (see [`twins`]).
const SAMPLE: usize = 3;
/// The share of those words' forms such a twin must build, or build but
/// for a change inside the stem.
const TWIN_SHARE: f64 = 0.9;

/// Twins of more general paradigms whose stems alternate (see
/// [`ALTERNATES`]): every pattern ends in the mark, and the laws that hold
/// only for such stems change them. A paradigm gets a twin where, for its
/// first words, the twin builds nearly every form, or does but for one
/// change inside the stem (`veto`, `vedon` of `taso`, `tason`: `t → d`),
/// some forms differing so. The paradigms with the twins after them, and
/// per twin its place, the paradigm it is a twin of, and the paradigms it
/// may take the words of (at most [`NEIGHBOURS`] each, the closest).
fn twins<'s>(
    orthography: &Orthography<'_>,
    words: &[Word<'_>],
    mut paradigms: Vec<Paradigm<'s>>,
    assignment: &[u16],
    pre: Option<&Program<'_>>,
    rank: &[(usize, usize)],
) -> (Vec<Paradigm<'s>>, Vec<Twin>) {
    let marked = |p: &Paradigm<'_>| -> Paradigm<'s> {
        let mark = |cell: &str| -> String {
            if cell.is_empty() || cell == flexion::DERIVED {
                return cell.to_string();
            }
            let variants: Vec<String> = pattern::variants(cell)
                .map(|v| format!("{v}{ALTERNATES}"))
                .collect();
            variants.join("|")
        };
        let table: Vec<String> = p.table.split('\t').map(mark).collect();
        Paradigm {
            name: Cow::Owned(format!("{}{ALTERNATES}", p.name)),
            words: 0,
            lemma: Cow::Owned(format!("{}{ALTERNATES}", p.lemma)),
            parent: None,
            inherent: Cow::Owned(p.inherent.to_vec()),
            table: Cow::Owned(table.join("\t")),
            stems: Cow::Owned(p.stems.to_string()),
            reads: None,
            affix: None,
        }
    };
    let originals = paradigms.len();
    // Of paradigms of one stem piece: an alternating stem is the word's.
    let one = |q: usize| {
        paradigms
            .get(q)
            .is_some_and(|p| pattern::pieces(&p.lemma) == 1)
    };
    let twins: Vec<Paradigm<'s>> = paradigms.iter().map(marked).collect();
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); originals];
    for (w, &p) in assignment.iter().enumerate() {
        if let Some(m) = members.get_mut(usize::from(p))
            && m.len() < SAMPLE
        {
            m.push(w);
        }
    }
    // Per paradigm, the twins building its first words' forms, closest
    // first.
    let all: Vec<Paradigm<'s>> = paradigms
        .iter()
        .cloned()
        .chain(twins.iter().cloned())
        .collect();
    let mine: Vec<(usize, &Vec<usize>)> = members.iter().enumerate().collect();
    let close = crate::par::map(&mine, |&(p, mine)| {
        let mut close = Vec::new();
        let Some(&me) = rank.get(p) else {
            return close;
        };
        for q in (0..originals).filter(|&q| one(q) && rank.get(q).is_some_and(|r| *r < me)) {
            let (mut right, mut changed, mut forms) = (0usize, 0usize, 0usize);
            for &w in mine {
                let Some(word) = words.get(w) else { continue };
                let Some(r) = reading(orthography, &all, originals + q, word, pre) else {
                    forms = usize::MAX / 2;
                    break;
                };
                for (built, want) in r.builds.iter().zip(word.forms.iter().flatten()) {
                    forms += 1;
                    if same(built, want) {
                        right += 1;
                    } else if !inners(built, want).is_empty() {
                        changed += 1;
                    }
                }
            }
            #[allow(clippy::cast_precision_loss)]
            let enough = (right + changed) as f64 >= TWIN_SHARE * forms as f64;
            if changed > 0 && forms > 0 && enough {
                close.push(((right + changed, right), q));
            }
        }
        close
    });
    let mut from: Vec<Vec<usize>> = vec![Vec::new(); originals];
    for (p, mut c) in close.into_iter().enumerate() {
        c.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        for (_, q) in c.into_iter().take(NEIGHBOURS) {
            if let Some(f) = from.get_mut(q) {
                f.push(p);
            }
        }
    }
    let mut out = Vec::new();
    for (q, (twin, from)) in twins.into_iter().zip(from).enumerate() {
        if !from.is_empty() {
            out.push((paradigms.len(), q, from));
            paradigms.push(twin);
        }
    }
    (paradigms, out)
}

/// The letters each law where a literal meets the stem (see
/// [`Change::Front`]) also takes, of those it maps that begin with a vowel:
/// them written with fewer of their marks (`α`, `ᾰ` for `ἀ`, `οι` for `οἰ`:
/// inside a compound), with no mark a law's letters have or one written on
/// a word's first letters (a breathing: `ἁ` isn't `ἀ`) that they haven't,
/// and not letters it maps already. What one becomes lacks the marks it
/// lacks (`ἐ‹ἀ → ἠ`, so `α → η`; `οἰ → ᾠ`, so `οι → ῳ`).
fn plain(orthography: &Orthography<'_>, laws: &mut [Law]) {
    use unicode_normalization::UnicodeNormalization;
    let marks = |c: char| -> Vec<char> { c.to_string().nfd().skip(1).collect() };
    // The marks some law's letters have: those the laws tell apart.
    let telling: Vec<char> = laws
        .iter()
        .filter_map(|l| match &l.change {
            Change::Front { map, .. } => Some(map),
            _ => None,
        })
        .flatten()
        .flat_map(|(from, _)| from.chars().flat_map(marks))
        .collect();
    // A letter itself, and written with fewer of its marks: each with the
    // marks it lacks.
    let fewer = |s: char| -> Vec<(char, Vec<char>)> {
        let mine = marks(s);
        let base = orthography.fold(s);
        let others = (orthography.folded.iter())
            .filter(|(_, f)| *f == base)
            .map(|(c, _)| *c)
            .chain(std::iter::once(base))
            .filter(|&c| c != s)
            .filter_map(|c| {
                let theirs = marks(c);
                let fewer = theirs.iter().all(|m| {
                    mine.contains(m) || !(telling.contains(m) || orthography.initial.contains(*m))
                }) && mine.iter().any(|m| !theirs.contains(m));
                let lacks = mine.iter().filter(|m| !theirs.contains(m)).copied();
                fewer.then(|| (c, lacks.collect()))
            });
        std::iter::once((s, Vec::new())).chain(others).collect()
    };
    for law in laws.iter_mut() {
        let Change::Front { map, plain, .. } = &mut law.change else {
            continue;
        };
        for (from, to) in map.iter() {
            let first = from.chars().next().map(|c| orthography.fold(c));
            if !first.is_some_and(|c| orthography.is_vowel(c)) {
                continue;
            }
            // Every way to write its letters, but as they are.
            let mut ways: Vec<(String, Vec<char>)> = vec![(String::new(), Vec::new())];
            for s in from.chars() {
                let each = fewer(s);
                ways = ways
                    .iter()
                    .flat_map(|(w, l)| {
                        each.iter().map(move |(c, lacks)| {
                            (format!("{w}{c}"), [l.as_slice(), lacks].concat())
                        })
                    })
                    .collect();
            }
            for (letters, lacks) in ways.into_iter().filter(|w| !w.1.is_empty()) {
                let taken = |m: &[(String, String)]| m.iter().any(|(f, _)| *f == letters);
                if taken(map) || taken(plain) {
                    continue;
                }
                let becomes: String = to
                    .nfd()
                    .filter(|m| !lacks.contains(m))
                    .collect::<String>()
                    .nfc()
                    .collect();
                plain.push((letters, becomes));
            }
        }
        plain.sort();
    }
}

/// A twin builds the word's forms but for a change inside the stem, and
/// at least one form needs that change.
fn alternates(r: &Reading, w: &Word<'_>) -> bool {
    let mut wrong = r
        .builds
        .iter()
        .zip(w.forms.iter().flatten())
        .filter(|(b, f)| !same(b, f))
        .peekable();
    wrong.peek().is_some() && wrong.all(|(b, f)| !inners(b, f).is_empty())
}

/// What paradigm `p` builds for word `w`, if it can take it, through the
/// given laws (normally just harmony during discovery).
fn reading(
    orthography: &Orthography<'_>,
    paradigms: &[Paradigm<'_>],
    p: usize,
    w: &Word<'_>,
    pre: Option<&Program<'_>>,
) -> Option<Reading> {
    let par = paradigms.get(p)?;
    let stems = par.stems(orthography, w.letters)?;
    let builds: Vec<String> = w
        .forms
        .iter()
        .enumerate()
        .filter(|(_, f)| f.is_some())
        .map(|(cell, _)| {
            par.pattern(paradigms, cell)
                .and_then(|pat| {
                    let v = pattern::variants(&pat).next()?;
                    let built = pattern::fill_marked(v, &stems);
                    Some(pre.map_or_else(|| built.clone(), |p| p.apply(&built)))
                })
                .unwrap_or_default()
        })
        .collect();
    let right = builds
        .iter()
        .zip(w.forms.iter().flatten())
        .filter(|(b, f)| same(b, f))
        .count();
    Some(Reading {
        paradigm: p,
        builds,
        right,
    })
}

/// The laws, tried in turn (the best supported first), and the assignment
/// after the words they explain moved. A law is kept when it fixes forms of
/// enough words, in more than one cell (a sound law applies wherever its
/// letters meet), and breaks few their paradigm gave, on the words `held`
/// out too (see [`Tried::kept`]); one at the stem's edge that breaks too
/// many grows context first (see [`grow`]). With each, the words whose
/// forms it gives (by their place in `forms`) and how many forms; and the
/// words' paradigms after the plain laws, and after all.
#[allow(clippy::too_many_arguments)]
fn greedy(
    candidates: &[(Change, u32)],
    mut readings: Vec<Vec<Reading>>,
    forms: &[Vec<&str>],
    cells_of: &[Vec<usize>],
    mut assignment: Vec<u16>,
    rank: &dyn Fn(usize) -> (usize, usize),
    halves: &Halves<'_>,
    batch: usize,
) -> (Vec<Kept>, [Vec<u16>; 2]) {
    // Builds by the letters around their boundary.
    let numbered = Numbered::new(&readings);
    let mut index = Index::default();
    for (w, rs) in readings.iter().enumerate() {
        for (r, reading) in rs.iter().enumerate() {
            for (k, built) in reading.builds.iter().enumerate() {
                if let Some(id) = numbered.id((w, r, k)) {
                    index.add(id, built);
                }
            }
        }
    }
    let form = |w: usize, k: usize| forms.get(w).and_then(|f| f.get(k)).copied().unwrap_or("");
    let mut laws: Vec<(Law, Vec<At>)> = Vec::new();
    let mut credited: Vec<Kept> = Vec::new();
    let mut plain = Vec::new();
    // Every change as it is first; then those at the stem's edge that broke
    // too many, grown a letter of context at a time while they do (Belth
    // 2024 (11), p. 8): a law with context comes after the laws without.
    // Each pass's laws are credited with the words they gave when it ends.
    let mut later: Vec<usize> = Vec::new();
    for growing in [false, true] {
        let todo = if growing {
            std::mem::take(&mut later)
        } else {
            (0..candidates.len()).collect()
        };
        // In turn, but several at a time over threads, each on the builds
        // as they are: what comes after one kept is tried again. As many as
        // `batch`, twice as many each time none is kept, one after one is;
        // one that may change many builds alone, over threads.
        let mut next = 0;
        let mut size = batch;
        let twin = |b: &usize| {
            let c = candidates.get(*b).map(|c| &c.0);
            matches!(c, Some(Change::Edge { earlier, .. }) if !earlier.is_empty())
        };
        while next < todo.len() {
            let mut board = Board {
                candidates,
                readings: &readings,
                forms,
                cells_of,
                assignment: &assignment,
                found: Found {
                    numbered: &numbered,
                    index: &index,
                },
                laws: &laws,
                halves,
                growing,
                wide: false,
            };
            let mut units: Vec<&[usize]> = Vec::new();
            let mut rest = todo.get(next..).unwrap_or_default();
            let mut n = 0;
            while n < size && !rest.is_empty() && !board.wide {
                // A change and its twin (see [`earlier`]) together.
                let pair = matches!(rest, [a, b, ..] if *b == a + 1 && twin(b));
                let Some((unit, tail)) = rest.split_at_checked(if pair { 2 } else { 1 }) else {
                    break;
                };
                let first = unit.first().and_then(|&i| candidates.get(i));
                let big = first.is_some_and(|(c, _)| board.found.size(c) > CHUNK);
                if big && !units.is_empty() {
                    break;
                }
                units.push(unit);
                n += unit.len();
                rest = tail;
                board.wide = big;
            }
            board.wide |= units.len() == 1;
            let verdicts: Vec<Verdict> = if board.wide {
                units.iter().flat_map(|unit| board.unit(unit)).collect()
            } else {
                let each = crate::par::map(&units, |unit| board.unit(unit));
                each.into_iter().flatten().collect()
            };
            let mut taken = None;
            for verdict in verdicts {
                later.extend(todo.get(next).filter(|_| verdict.later));
                next += 1;
                if verdict.kept.is_some() {
                    taken = verdict.kept;
                    break;
                }
            }
            size = taken.as_ref().map_or((2 * size).min(batch), |_| 1);
            let Some((
                change,
                Tried {
                    changes,
                    fixed,
                    broken,
                },
                into,
            )) = taken
            else {
                continue;
            };
            let breaks = u32::try_from(broken.len()).unwrap_or(u32::MAX);
            let mut fixed_words: Vec<usize> = fixed.iter().map(|a| a.0).collect();
            fixed_words.dedup();
            for ((w, r, k), after) in changes {
                let want = form(w, k);
                let Some(built) =
                    readings
                        .get_mut(w)
                        .and_then(|rs| rs.get_mut(r))
                        .and_then(|reading| {
                            reading.right = (reading.right + usize::from(same(&after, want)))
                                .saturating_sub(usize::from(same(reading.builds.get(k)?, want)));
                            reading.builds.get_mut(k)
                        })
                else {
                    continue;
                };
                if let Some(id) = numbered.id((w, r, k)) {
                    index.add(id, &after);
                }
                *built = after;
            }
            // A word whose forms a more general paradigm now builds as well as
            // its own joins it.
            for &w in &fixed_words {
                let (Some(rs), Some(own)) = (readings.get(w), assignment.get_mut(w)) else {
                    continue;
                };
                let mine = rs
                    .iter()
                    .find(|r| r.paradigm == usize::from(*own))
                    .map_or(0, |r| r.right);
                let best = rs
                    .iter()
                    .filter(|r| r.right >= mine)
                    .map(|r| r.paradigm)
                    .min_by_key(|&p| rank(p));
                if let Some(p) = best.filter(|&p| rank(p) < rank(usize::from(*own)))
                    && let Ok(p) = u16::try_from(p)
                {
                    *own = p;
                }
            }
            // Joined: the law makes its shift too.
            if let Some((law, theirs)) = into.and_then(|j| laws.get_mut(j)) {
                if let (Change::Inner { shifts, .. }, Change::Inner { shifts: mine, .. }) =
                    (&mut law.change, change)
                {
                    shifts.extend(mine);
                }
                law.breaks = law.breaks.saturating_add(breaks);
                theirs.extend(fixed);
                continue;
            }
            let law = Law {
                change,
                words: 0,
                examples: Vec::new(),
                breaks,
            };
            laws.push((law, fixed));
        }
        credited.extend(
            laws.drain(..)
                .map(|l| credit(l, &readings, &assignment, forms)),
        );
        if !growing {
            plain = assignment.clone();
        }
    }
    (credited, [plain, assignment])
}

/// How many candidates greedy tries at once (see [`greedy`]).
const BATCH: usize = 2 * crate::par::THREADS;

/// What greedy reads as it tries a candidate: the builds as they are and
/// where they are found, the words' paradigms, and the laws of the pass.
struct Board<'a> {
    candidates: &'a [(Change, u32)],
    readings: &'a [Vec<Reading>],
    forms: &'a [Vec<&'a str>],
    cells_of: &'a [Vec<usize>],
    assignment: &'a [u16],
    found: Found<'a>,
    laws: &'a [(Law, Vec<At>)],
    halves: &'a Halves<'a>,
    growing: bool,
    /// Whether a law is tried over threads (see [`try_law`]).
    wide: bool,
}

/// A candidate tried (see [`Board::decide`]): whether to grow it later,
/// the law it makes if kept (with the law of the pass it joins), and what
/// it did as it is if not.
#[derive(Default)]
struct Verdict {
    later: bool,
    kept: Option<(Change, Tried, Option<usize>)>,
    first: Option<Tried>,
}

impl Board<'_> {
    /// The candidates of `unit` tried in turn till one is kept: one, or a
    /// change and its twin, which reads what it does off the change's.
    fn unit(&self, unit: &[usize]) -> Vec<Verdict> {
        let mut out = Vec::new();
        let mut given = None;
        for (n, &i) in unit.iter().enumerate() {
            let mut verdict = self.decide(i, given.take());
            given = (verdict.first.take())
                .filter(|_| n + 1 < unit.len())
                .and_then(|t| {
                    let (parent, twin) = (self.candidates.get(i)?, self.candidates.get(i + 1)?);
                    earlier(&parent.0, &twin.0, self.halves.vowels, self.readings, t)
                });
            let kept = verdict.kept.is_some();
            out.push(verdict);
            if kept {
                break;
            }
        }
        out
    }

    /// Candidate `i` tried on the builds as they are (`given`: what it does
    /// to them, if known).
    fn decide(&self, i: usize, mut given: Option<Tried>) -> Verdict {
        let mut verdict = Verdict::default();
        let Some((change, _)) = self.candidates.get(i) else {
            return verdict;
        };
        let (found, readings, forms) = (&self.found, self.readings, self.forms);
        let (assignment, cells_of, halves) = (self.assignment, self.cells_of, self.halves);
        let held = halves.held;
        let mut change = change.clone();
        let mut tried = None;
        // A shift inside a stem learns its context first (it gives
        // nothing without), and joins a law of such shifts whose context
        // gives as many of its forms (consonant gradation: one law).
        let mut into = None;
        if let Change::Inner { shifts, after } = &change
            && let [shift] = shifts.as_slice()
            && after.is_empty()
        {
            let own = context(&change, found, readings, forms, halves);
            let gives = own.as_ref().map_or(0, |own| {
                try_law(own, found, readings, forms, assignment, false, self.wide)
                    .filter(|t| t.kept(cells_of, held, false))
                    .map_or(0, |t| t.fixed.len())
            });
            for (j, (law, _)) in self.laws.iter().enumerate() {
                let Change::Inner {
                    shifts: theirs,
                    after: paths,
                } = &law.change
                else {
                    continue;
                };
                // Not one that changes the same letters after the same
                // letter, and none inserting.
                let clash = |s: &Shift| s.1 == shift.1 && s.0.iter().any(|l| shift.0.contains(l));
                let inserts = |s: &Shift| s.1.is_empty();
                if theirs.iter().any(|s| clash(s) || inserts(s)) || inserts(shift) {
                    continue;
                }
                let trial = Change::Inner {
                    shifts: vec![shift.clone()],
                    after: paths.clone(),
                };
                let t = try_law(&trial, found, readings, forms, assignment, false, self.wide);
                #[allow(clippy::cast_precision_loss)]
                let enough = |t: &Tried| t.fixed.len() as f64 >= (1.0 - BREAKS) * gives as f64;
                if let Some(t) = t.filter(|t| t.kept(cells_of, held, false) && enough(t)) {
                    (into, tried, change) = (Some(j), Some((t, true)), trial);
                    break;
                }
            }
            if into.is_none() {
                match own {
                    Some(c) => change = c,
                    None => return verdict,
                }
            }
        }
        // A literal's law keeps the letters it does well on, each on
        // its own (see [`sifted`]).
        if matches!(change, Change::Front { .. }) {
            change = match sifted(change, found, readings, forms, assignment, held, self.wide) {
                Some(c) => c,
                None => return verdict,
            };
        }
        for _ in 0..=if self.growing { GROWN } else { 0 } {
            if into.is_some() {
                break;
            }
            let t = given.take();
            let Some(t) =
                t.or_else(|| try_law(&change, found, readings, forms, assignment, true, self.wide))
            else {
                break;
            };
            let kept = t.kept(cells_of, held, change.plain_edge());
            let grown = (!kept && self.growing)
                .then(|| grow(&change, &t, readings, halves))
                .flatten();
            if let Some((t, _)) = tried.replace((t, kept)) {
                verdict.first.get_or_insert(t);
            }
            match grown {
                Some(g) => change = g,
                None => break,
            }
        }
        verdict.later = !self.growing
            && matches!(&tried, Some((t, false)) if t.growable(cells_of))
            && matches!(change, Change::Edge { .. });
        match tried {
            Some((t, true)) => verdict.kept = Some((change, t, into)),
            Some((t, false)) => _ = verdict.first.get_or_insert(t),
            None => {}
        }
        verdict
    }
}

/// Canonical key for the literal before [`FRONT`], collapsing each
/// `<COPIED><char>` back to [`pattern::COPY`] so builds sharing a
/// reduplication template pool into one [`Change::Front`] law.
fn front_key(literal: &str) -> String {
    let mut out = String::with_capacity(literal.len());
    let mut chars = literal.chars();
    while let Some(c) = chars.next() {
        if c == COPIED && chars.next().is_some() {
            out.push(pattern::COPY);
        } else {
            out.push(c);
        }
    }
    out
}

/// Whether a built form's prefix `head` (before [`FRONT`]) matches a
/// [`Change::Front`] `literal` (where [`pattern::COPY`] matches
/// `<COPIED><any char>`).
fn front_matches(head: &str, literal: &str) -> bool {
    let (mut h, mut l) = (head.chars(), literal.chars());
    loop {
        match (l.next(), h.next()) {
            (None, None) => return true,
            (Some(lc), Some(hc)) if lc == pattern::COPY => {
                if hc != COPIED || h.next().is_none() {
                    return false;
                }
            }
            (Some(lc), Some(hc)) if lc == hc => {}
            _ => return false,
        }
    }
}

/// Whether `(from, to)` is already implied by a shorter prefix entry in `pool`
/// (`ἀγ → ἠγ` beside `ἀ → ἠ`).
fn implied_front(pool: &[(String, String)], from: &str, to: &str) -> bool {
    pool.iter().any(|(f, t)| {
        f.len() < from.len()
            && from
                .strip_prefix(f.as_str())
                .is_some_and(|rest| to.strip_suffix(rest).is_some_and(|head| head == t.as_str()))
    })
}

/// A law where a literal meets the stem (see [`Change::Front`]) with only
/// the letters it gives forms of and breaks few of, each on its own: as
/// few as a law must (see [`pays`]), on the words held out too (see
/// [`Tried::kept`]). A letter that breaks many goes (`ε`, which the augment
/// makes `η` and as often `ει`), and its two-letter specializations are then
/// tried in turn; the rest stay one law. `None` when none stays.
fn sifted(
    change: Change,
    found: &Found<'_>,
    readings: &[Vec<Reading>],
    forms: &[Vec<&str>],
    assignment: &[u16],
    held: &[bool],
    wide: bool,
) -> Option<Change> {
    let (literal, mut pool, plain) = match change {
        Change::Front {
            literal,
            map,
            plain,
        } => (literal, map, plain),
        other => return Some(other),
    };
    for _ in 0..=pool.len() {
        let active: Vec<(String, String)> = pool
            .iter()
            .filter(|(f, t)| !implied_front(&pool, f, t))
            .cloned()
            .collect();
        if active.is_empty() {
            return None;
        }
        let change = Change::Front {
            literal: literal.clone(),
            map: active.clone(),
            plain: plain.clone(),
        };
        let tried = try_law(&change, found, readings, forms, assignment, false, wide)?;
        // Per letter, the forms it gives and breaks, of all words and of
        // those held out: by the longest letters a build's stem begins with.
        let mut tally = vec![[[0u32; 2]; 2]; active.len()];
        let entry = |&(w, r, k): &At| -> Option<usize> {
            let built = readings.get(w)?.get(r)?.builds.get(k)?;
            let (head, stem) = built.split_once(FRONT)?;
            if !front_matches(head, &literal) {
                return None;
            }
            (active.iter().enumerate())
                .filter(|(_, (from, _))| stem.starts_with(from.as_str()))
                .max_by_key(|(_, (from, _))| from.len())
                .map(|(i, _)| i)
        };
        for (list, gives) in [(&tried.fixed, true), (&tried.broken, false)] {
            for a in list {
                if let Some([fixed, broken]) = entry(a).and_then(|i| tally.get_mut(i)) {
                    let [all, out] = if gives { fixed } else { broken };
                    *all += 1;
                    *out += u32::from(held.get(a.0) == Some(&true));
                }
            }
        }
        let keeps = |&[[fixed, held_fixed], [broken, held_broken]]: &[[u32; 2]; 2]| {
            fixed > 0
                && f64::from(broken) <= BREAKS * f64::from(fixed)
                && harmony::tolerated(held_fixed + held_broken, held_broken)
        };
        let mut dropped = false;
        let mut keep_keys: crate::HashSet<String> = crate::HashSet::default();
        for ((from, _), t) in active.iter().zip(&tally) {
            if keeps(t) {
                keep_keys.insert(from.clone());
            } else {
                dropped = true;
            }
        }
        if !dropped {
            return Some(change);
        }
        let active_keys: crate::HashSet<String> = active.into_iter().map(|(f, _)| f).collect();
        pool.retain(|(f, _)| !active_keys.contains(f) || keep_keys.contains(f));
        if pool.is_empty() {
            return None;
        }
    }
    None
}

/// What a law did for the words that moved, once its pass is over: the
/// forms it fixed (`fixed`) that their new paradigm still builds, and their
/// words.
fn credit(
    (law, fixed): (Law, Vec<At>),
    readings: &[Vec<Reading>],
    assignment: &[u16],
    forms: &[Vec<&str>],
) -> Kept {
    let form = |w: usize, k: usize| forms.get(w).and_then(|f| f.get(k)).copied().unwrap_or("");
    let used: Vec<At> = fixed
        .into_iter()
        .filter(|&(w, r, k)| {
            readings
                .get(w)
                .and_then(|rs| rs.get(r))
                .is_some_and(|reading| {
                    assignment
                        .get(w)
                        .is_some_and(|&p| usize::from(p) == reading.paradigm)
                        && reading.builds.get(k).is_some_and(|b| same(b, form(w, k)))
                })
        })
        .collect();
    let mut users: Vec<usize> = used.iter().map(|a| a.0).collect();
    users.sort_unstable();
    users.dedup();
    (law, users, used.len())
}

/// Whether a word is in the half laws are checked on, not learned from
/// (Rasin & Katzir 2020: what a law must not do, the words it was learned
/// from never pay for).
pub(crate) fn held_out(letters: &str) -> bool {
    crate::eval::hash(&format!("laws\u{1f}{letters}")) % 2 == 1
}

/// Which words laws are learned from and which they are checked on (see
/// [`held_out`]), the vowels their letters have, and per word the cells of
/// its forms.
struct Halves<'a> {
    held: &'a [bool],
    vowels: &'a [char],
    cells: &'a [Vec<usize>],
}

/// How many letters of context a law at the stem's edge may grow.
const GROWN: usize = 2;

/// A law tried on the builds: what it makes of each it changes, those it
/// makes the dictionary's form (`fixed`), and those it makes wrong in the
/// word's own paradigm (`broken`).
#[derive(Default)]
struct Tried {
    changes: Vec<(At, String)>,
    fixed: Vec<At>,
    broken: Vec<At>,
}

impl Tried {
    /// Whether the law is kept: it gives forms in more than one cell, pays
    /// for itself (with both split halves represented when below
    /// [`MIN_WORDS`]), and on the words held out (see [`held_out`]) breaks no
    /// more forms than the tolerance allows.
    fn kept(&self, cells_of: &[Vec<usize>], held: &[bool], edge: bool) -> bool {
        let (words, cells) = self.gives(cells_of);
        let breaks = u32::try_from(self.broken.len()).unwrap_or(u32::MAX);
        let dev = |l: &[At]| l.iter().filter(|a| held.get(a.0) == Some(&true)).count();
        let (fixed, broken) = (dev(&self.fixed), dev(&self.broken));
        let enough = pays(words, breaks, self.fixed.len(), edge)
            && (words >= MIN_WORDS || split_supported(self.fixed.iter().map(|a| a.0), held));
        cells >= MIN_CELLS
            && enough
            && harmony::tolerated(
                u32::try_from(fixed + broken).unwrap_or(u32::MAX),
                u32::try_from(broken).unwrap_or(u32::MAX),
            )
    }
}

impl Tried {
    /// How many words and cells it gives forms of.
    fn gives(&self, cells_of: &[Vec<usize>]) -> (usize, usize) {
        let mut words: Vec<usize> = self.fixed.iter().map(|a| a.0).collect();
        words.dedup();
        let mut cells: Vec<usize> = self
            .fixed
            .iter()
            .filter_map(|&(w, _, k)| cells_of.get(w)?.get(k).copied())
            .collect();
        cells.sort_unstable();
        cells.dedup();
        (words.len(), cells.len())
    }

    /// Whether context could make it a law: it gives enough forms, and
    /// breaks some (context only ever gives fewer).
    fn growable(&self, cells_of: &[Vec<usize>]) -> bool {
        let (words, cells) = self.gives(cells_of);
        words >= MIN_WORDS && cells >= MIN_CELLS && !self.broken.is_empty()
    }
}

/// Every build numbered in order (its word, its reading, its place), so a
/// set of builds is a set of numbers, read back in that order.
struct Numbered {
    at: Vec<At>,
    first: Vec<Vec<usize>>,
}

impl Numbered {
    fn new(readings: &[Vec<Reading>]) -> Numbered {
        let mut at = Vec::new();
        let mut first = Vec::new();
        for (w, rs) in readings.iter().enumerate() {
            let starts = rs.iter().enumerate().map(|(r, reading)| {
                let start = at.len();
                at.extend((0..reading.builds.len()).map(|k| (w, r, k)));
                start
            });
            first.push(starts.collect());
        }
        Numbered { at, first }
    }

    fn id(&self, (w, r, k): At) -> Option<u32> {
        u32::try_from(self.first.get(w)?.get(r)? + k).ok()
    }

    /// Every build with a number (see [`Numbered::id`]), in order.
    fn all(&self) -> &[At] {
        let ids = usize::try_from(u32::MAX).map_or(usize::MAX, |m| m.saturating_add(1));
        self.at.get(..ids).unwrap_or(&self.at)
    }

    /// The builds numbered in `lists`, in order, each once.
    fn gather<'a>(&self, lists: impl Iterator<Item = &'a Vec<u32>>) -> Vec<At> {
        let mut set = vec![0_u64; self.at.len().div_ceil(64)];
        for &id in lists.flatten() {
            let id = usize::try_from(id).unwrap_or(usize::MAX);
            if let Some(bits) = set.get_mut(id / 64) {
                *bits |= 1 << (id % 64);
            }
        }
        let ids = set.iter().enumerate().flat_map(|(i, &bits)| {
            std::iter::successors(Some(bits), |&b| Some(b & b.wrapping_sub(1)))
                .take_while(|&b| b != 0)
                .map(move |b| i * 64 + b.trailing_zeros() as usize)
        });
        ids.filter_map(|id| self.at.get(id).copied()).collect()
    }

    /// The builds numbered in `ids`, as they are.
    fn of<'a>(&'a self, ids: &'a [u32]) -> impl Iterator<Item = At> + 'a {
        ids.iter()
            .filter_map(|&id| self.at.get(usize::try_from(id).ok()?).copied())
    }
}

/// Where the builds a law may change are: by the letters around their
/// boundary (see [`window`]), under the stem's last letter (`edges`); by the
/// literal before [`FRONT`] (`fronted`); and those of alternating stems by
/// the stem's end (`alternating`). Each lists builds a law moved there
/// since, and keeps them where they were too.
#[derive(Default)]
struct Index {
    edges: HashMap<char, HashMap<(String, String), Vec<u32>>>,
    fronted: HashMap<String, Vec<u32>>,
    alternating: HashMap<String, Vec<u32>>,
}

impl Index {
    /// Build `id` listed where `built` is found.
    fn add(&mut self, id: u32, built: &str) {
        let (before, after) = window(built);
        if let Some(last) = before.chars().next_back() {
            let edges = self.edges.entry(last).or_default();
            let key = (before.to_string(), after.to_string());
            edges.entry(key).or_default().push(id);
        }
        if let Some((literal, _)) = built.split_once(FRONT) {
            let fronted = self.fronted.entry(front_key(literal));
            fronted.or_default().push(id);
        }
        if built.ends_with(ALTERNATES) {
            let alternating = self.alternating.entry(stem_end(built));
            alternating.or_default().push(id);
        }
    }
}

/// The builds numbered, and where to find them (see [`Index`]).
struct Found<'a> {
    numbered: &'a Numbered,
    index: &'a Index,
}

impl Found<'_> {
    /// The lists of the builds `change` may change (`None`: every build).
    fn lists<'b>(&'b self, change: &'b Change) -> Option<Vec<&'b Vec<u32>>> {
        let index = self.index;
        match change {
            Change::Inner { shifts, .. } => {
                let near = |end: &String| {
                    shifts.iter().any(|(left, from, _)| {
                        left.iter().any(|l| end.contains(&format!("{l}{from}")))
                    })
                };
                let lists = index.alternating.iter().filter(|(end, _)| near(end));
                Some(lists.map(|(_, v)| v).collect())
            }
            // Under the last letter of each of its stem letters.
            Change::Edge { stem, .. } => {
                let lasts = (stem.iter())
                    .map(|l| l.chars().next_back())
                    .collect::<Option<Vec<char>>>()?;
                let lists = (lasts.iter())
                    .filter_map(|c| index.edges.get(c))
                    .flatten()
                    .filter(|((before, after), _)| change.meets((before, after)));
                Some(lists.map(|(_, v)| v).collect())
            }
            Change::Front { literal, .. } => {
                let key = front_key(literal);
                Some(index.fronted.get(&key).into_iter().collect())
            }
            _ => None,
        }
    }

    /// The builds `change` may change, in order: every build listed where
    /// it would be found (a law on a tier, on a copy: every build).
    fn gather(&self, change: &Change) -> Vec<At> {
        match self.lists(change) {
            Some(lists) => self.numbered.gather(lists.into_iter()),
            None => self.numbered.all().to_vec(),
        }
    }

    /// How many builds `change` may change, at most.
    fn size(&self, change: &Change) -> usize {
        let lists = self.lists(change);
        lists.map_or(self.numbered.all().len(), |l| {
            l.iter().map(|v| v.len()).sum()
        })
    }
}

/// What law `change` does to the builds: `None` if it doesn't compile, or,
/// if `quick`, where it can't give forms of enough words ([`MIN_WORDS_CLEAN`]
/// for a plain edge change, [`MIN_WORDS`] otherwise; it would be neither kept
/// nor grown: see [`Tried::kept`], [`Tried::growable`]).
fn try_law(
    change: &Change,
    found: &Found<'_>,
    readings: &[Vec<Reading>],
    forms: &[Vec<&str>],
    assignment: &[u16],
    quick: bool,
    wide: bool,
) -> Option<Tried> {
    let form = |w: usize, k: usize| forms.get(w).and_then(|f| f.get(k)).copied().unwrap_or("");
    let inner = matches!(change, Change::Inner { .. });
    // Not an entry the laws so far have moved elsewhere.
    let gathered = found.gather(change);
    let at: Vec<(At, &Reading, &String)> = chunked(&gathered, wide, |c| {
        let hit = |&(w, r, k): &At| {
            let reading = readings.get(w)?.get(r)?;
            let built = reading.builds.get(k).filter(|b| change.applies(b))?;
            Some(((w, r, k), reading, built))
        };
        c.iter().filter_map(hit).collect::<Vec<_>>()
    });
    if quick {
        // The words with a form wrong that it could fix.
        let mut wrong: Vec<usize> = chunked(&at, wide, |c| {
            let wrong = c.iter().filter(|((w, _, k), _, b)| !same(b, form(*w, *k)));
            wrong.map(|((w, ..), ..)| *w).collect::<Vec<_>>()
        });
        wrong.dedup();
        if wrong.len()
            < if change.plain_edge() {
                MIN_WORDS_CLEAN
            } else {
                MIN_WORDS
            }
        {
            return None;
        }
    }
    let program = compile(std::slice::from_ref(change))?;
    let literal = literal_edge(change);
    let mut tried = Tried::default();
    for t in chunked(&at, wide, |c| {
        let mut tried = Tried::default();
        for &((w, r, k), reading, built) in c {
            let spliced = literal.then(|| splice(change, built)).flatten();
            let after = spliced.unwrap_or_else(|| program.apply(built));
            if after == *built {
                continue;
            }
            let (was, is) = (same(built, form(w, k)), same(&after, form(w, k)));
            let own = assignment
                .get(w)
                .is_some_and(|&p| usize::from(p) == reading.paradigm);
            // A law inside alternating stems breaks the forms of the twins
            // too: the words it is for may join them.
            if (own || inner) && was && !is {
                tried.broken.push((w, r, k));
            }
            if !was && is {
                tried.fixed.push((w, r, k));
            }
            tried.changes.push(((w, r, k), after));
        }
        [tried]
    }) {
        tried.changes.extend(t.changes);
        tried.fixed.extend(t.fixed);
        tried.broken.extend(t.broken);
    }
    Some(tried)
}

/// `f` of `items` in chunks, over threads if `wide`, joined in order: the
/// same as one pass.
fn chunked<T: Sync, R: Send, C: IntoIterator<Item = R> + Send>(
    items: &[T],
    wide: bool,
    f: impl Fn(&[T]) -> C + Sync,
) -> Vec<R> {
    if !wide {
        return f(items).into_iter().collect();
    }
    let chunks: Vec<&[T]> = items.chunks(CHUNK).collect();
    crate::par::map(&chunks, |c| f(c))
        .into_iter()
        .flatten()
        .collect()
}

/// What `twin`, `parent` made only where a vowel comes earlier in the
/// stem (see [`Change::after`]), does to the builds as they are, read off
/// what `parent` does (`tried`): the changes of those with one of `vowels`
/// anywhere before its stem letters, as the twin's rule reads them. `None`
/// where it can't be read so (see [`literal_edge`], [`boundary`]), or the
/// twin doesn't compile, or one of `vowels` is a letter the notation reads
/// otherwise (see [`special`]).
fn earlier(
    parent: &Change,
    twin: &Change,
    vowels: &[char],
    readings: &[Vec<Reading>],
    mut tried: Tried,
) -> Option<Tried> {
    let twinned = literal_edge(parent)
        && !vowels.iter().any(|&c| special(c))
        && parent.after(vowels).as_ref() == Some(twin);
    let (true, Change::Edge { stem, .. }) = (twinned, parent) else {
        return None;
    };
    compile(std::slice::from_ref(twin))?;
    let mut keeps = Vec::new();
    for &((w, r, k), _) in &tried.changes {
        let (head, _) = boundary(readings.get(w)?.get(r)?.builds.get(k)?)?;
        let before = stem.iter().find_map(|l| head.strip_suffix(l.as_str()))?;
        if before.contains(|c| vowels.contains(&c)) {
            keeps.push((w, r, k));
        }
    }
    let kept = |a: &At| keeps.binary_search(a).is_ok();
    tried.changes.retain(|(a, _)| kept(a));
    tried.fixed.retain(kept);
    tried.broken.retain(kept);
    Some(tried)
}

/// A build's stem and ending, where it has one boundary.
fn boundary(built: &str) -> Option<(&str, &str)> {
    let mut at = built.match_indices(BOUNDARY);
    let (Some((plus, mark)), None) = (at.next(), at.next()) else {
        return None;
    };
    Some((built.get(..plus)?, built.get(plus + mark.len()..)?))
}

/// Whether `sound-law` reads a change at the stem's edge letter for
/// letter, so that [`splice`] makes it: with no context, its stem letters
/// in one place (one, or letters one each), and none of its letters one
/// the notation reads otherwise (or a space).
fn literal_edge(change: &Change) -> bool {
    let Change::Edge {
        stem,
        ending,
        to,
        keep,
        earlier,
        left,
        right,
    } = change
    else {
        return false;
    };
    let plain = |s: &str| !s.contains(special);
    let one = |l: &String| l.chars().count() == 1;
    (stem.len() == 1 || *keep)
        && (!*keep || stem.iter().all(one))
        && earlier.is_empty()
        && left.is_empty()
        && right.is_empty()
        && stem.iter().all(|l| plain(l))
        && plain(ending)
        && plain(to)
}

/// Whether `sound-law` reads letter `c` otherwise than as itself (or it is
/// a space).
fn special(c: char) -> bool {
    c.is_whitespace() || "\\{}^$#[]|!?*:".contains(c)
}

/// What a change at the stem's edge read letter for letter (see
/// [`literal_edge`]) makes of `built`, as its rule does: its stem letter
/// and the ending's first letters at the boundary become `to` (after the
/// stem letter if `keep`). `None` for a build with boundaries but one.
fn splice(change: &Change, built: &str) -> Option<String> {
    let Change::Edge {
        stem,
        ending,
        to,
        keep,
        ..
    } = change
    else {
        return None;
    };
    let (head, tail) = boundary(built)?;
    let rest = tail.strip_prefix(ending.as_str());
    let mut stems = stem.iter().map(String::as_str);
    let Some((l, before, rest)) = stems.find_map(|l| Some((l, head.strip_suffix(l)?, rest?)))
    else {
        return Some(built.to_string());
    };
    let l = if *keep { l } else { "" };
    Some(format!("{before}{l}{to}{rest}"))
}

/// How many builds a thread tries a law on at a time; a candidate that may
/// change more is tried alone, over threads.
const CHUNK: usize = 2048;

/// A law at the stem's edge that breaks too many forms, with one more
/// letter of context: on the side (before its stem letters, or after its
/// ending's) whose letters best tell the forms it gives from those it
/// breaks, the letters there where it breaks few (one in twenty of what
/// it gives, as [`pays`] asks), learned on the words not held out. `None`
/// for any other law, or where no letter helps.
fn grow(
    change: &Change,
    tried: &Tried,
    readings: &[Vec<Reading>],
    halves: &Halves<'_>,
) -> Option<Change> {
    let held = halves.held;
    let Change::Edge {
        stem,
        ending,
        earlier,
        left,
        right,
        ..
    } = change
    else {
        return None;
    };
    if !earlier.is_empty() {
        return None;
    }
    let built = |&(w, r, k): &At| -> Option<&str> {
        readings.get(w)?.get(r)?.builds.get(k).map(String::as_str)
    };
    // The letter `n` past the context on a side of a build's change.
    let letter = |b: &str, before: bool| -> Option<char> {
        let (head, tail) = b.split_once(BOUNDARY)?;
        if before {
            let alt = stem.iter().find(|s| head.ends_with(s.as_str()))?;
            head.chars().rev().nth(alt.chars().count() + left.len())
        } else {
            tail.chars().nth(ending.chars().count() + right.len())
        }
    };
    let mut best: Option<(usize, bool, Vec<char>)> = None;
    for before in [true, false] {
        let mut counts: std::collections::BTreeMap<char, (usize, usize)> = Default::default();
        let learned = |a: &&At| held.get(a.0) != Some(&true);
        for a in tried.fixed.iter().filter(learned) {
            if let Some(c) = built(a).and_then(|b| letter(b, before)) {
                counts.entry(c).or_default().0 += 1;
            }
        }
        for a in tried.broken.iter().filter(learned) {
            if let Some(c) = built(a).and_then(|b| letter(b, before)) {
                counts.entry(c).or_default().1 += 1;
            }
        }
        #[allow(clippy::cast_precision_loss)]
        let set: Vec<char> = counts
            .iter()
            .filter(|(_, (f, b))| *f > 0 && *b as f64 <= BREAKS * *f as f64)
            .map(|(&c, _)| c)
            .collect();
        let gives: usize = set.iter().filter_map(|c| counts.get(c)).map(|e| e.0).sum();
        if !set.is_empty() && best.as_ref().is_none_or(|b| gives > b.0) {
            best = Some((gives, before, set));
        }
    }
    let (_, before, set) = best?;
    let mut grown = change.clone();
    if let Change::Edge { left, right, .. } = &mut grown {
        if before {
            left.push(set)
        } else {
            right.push(set)
        }
    }
    Some(grown)
}

/// The most letters after a change inside a stem its context reads.
const DEPTH: usize = 6;
/// The most letters between a change inside a stem and the stem's end.
const NEAR: usize = 2;

/// A change inside alternating stems (see [`Change::Inner`]) with the
/// context it is made in: what follows it where it gives forms and not
/// where it breaks them, in the builds of alternating stems (`found`
/// finds them by their stem's end) of the words not held out. The letters
/// after the change (the stem's end `+` among them, `$` the form's end)
/// are read one place at a time while they don't yet tell the two apart (a
/// decision tree, Quinlan 1986), the places where they do kept as paths.
/// Finnish weak grades: `kadun` (`katu+nˇ`), `kadussa`, not `katuun`,
/// `katumme`. `None` where no path gives enough forms.
fn context(
    change: &Change,
    found: &Found<'_>,
    readings: &[Vec<Reading>],
    forms: &[Vec<&str>],
    halves: &Halves<'_>,
) -> Option<Change> {
    let Change::Inner { shifts, .. } = change else {
        return None;
    };
    let [(left, from, to)] = shifts.as_slice() else {
        return None;
    };
    let (from, to): (Vec<char>, Vec<char>) = (from.chars().collect(), to.chars().collect());
    let mut examples: Vec<(Vec<char>, bool, usize, usize)> = Vec::new();
    let near = |end: &String| {
        left.iter().any(|l| {
            let mut x = String::from(*l);
            x.extend(&from);
            end.contains(&x)
        })
    };
    for (w, r, k) in (found.index.alternating.iter())
        .filter(|(end, _)| near(end))
        .flat_map(|(_, v)| found.numbered.of(v))
    {
        let (Some(built), Some(want)) = (
            readings.get(w).and_then(|rs| rs.get(r)?.builds.get(k)),
            forms.get(w).and_then(|f| f.get(k)),
        ) else {
            continue;
        };
        if halves.held.get(w) == Some(&true) {
            continue;
        }
        let seq: Vec<char> = built
            .chars()
            .filter(|&c| c != COPIED && c != FRONT)
            .map(|c| if c == ALTERNATES { '$' } else { c })
            .collect();
        let Some(edge) = seq.iter().position(|&c| c == BOUNDARY) else {
            continue;
        };
        // Its last place in the stem, near the stem's end, not one a law
        // has changed.
        let Some(at) = (1..=edge.saturating_sub(from.len())).rev().find(|&i| {
            seq.get(i - 1).is_some_and(|c| left.contains(c))
                && seq.get(i..i + from.len()) == Some(from.as_slice())
                && seq.get(i + from.len()) != Some(&CHANGED)
        }) else {
            continue;
        };
        if edge - at - from.len() > NEAR {
            continue;
        }
        let (Some(head), Some(rest)) = (seq.get(..at), seq.get(at + from.len()..)) else {
            continue;
        };
        let letters = |s: &mut dyn Iterator<Item = &char>| -> String {
            s.filter(|&&c| c != BOUNDARY && c != '$' && c != CHANGED)
                .collect()
        };
        let was = letters(&mut seq.iter()) == **want;
        let is = letters(&mut head.iter().chain(&to).chain(rest)) == **want;
        if was != is {
            let cell = halves
                .cells
                .get(w)
                .and_then(|c| c.get(k))
                .copied()
                .unwrap_or(k);
            examples.push((rest.iter().take(DEPTH).copied().collect(), is, w, cell));
        }
    }
    let places: Vec<Place<'_>> = examples
        .iter()
        .map(|(after, gives, word, cell)| Place {
            after,
            gives: *gives,
            word: *word,
            cell: *cell,
        })
        .collect();
    let mut after = Vec::new();
    flatten(
        &decide(&places, 0, halves.vowels),
        &mut Vec::new(),
        &mut after,
    );
    (!after.is_empty()).then(|| Change::Inner {
        shifts: shifts.clone(),
        after,
    })
}

/// A place a change inside a stem could be made (see [`context`]): what
/// follows it, whether the change gives the form there (else breaks it),
/// and the form's word and cell.
#[derive(Clone, Copy)]
struct Place<'a> {
    after: &'a [char],
    gives: bool,
    word: usize,
    cell: usize,
}

/// A node of the tree [`context`] grows: the change made here, not made, or
/// decided by the next letter (a set of letters each).
#[derive(PartialEq)]
enum Node {
    Made,
    Not,
    By(Vec<(Vec<char>, Node)>),
}

/// Whether letter `c` is one of `set` (a set `!` and letters: any letter
/// but those, the form's end and marks not letters).
fn within(set: &[char], c: char) -> bool {
    match set {
        ['!', but @ ..] => c != '$' && !pattern::is_mark(c) && !but.contains(&c),
        letters => letters.contains(&c),
    }
}

/// The letters of either set (see [`within`]).
fn union(a: &[char], b: &[char]) -> Vec<char> {
    let mut out: Vec<char> = match (a, b) {
        (['!', x @ ..], ['!', y @ ..]) => std::iter::once('!')
            .chain(x.iter().copied().filter(|c| y.contains(c)))
            .collect(),
        (['!', but @ ..], letters) | (letters, ['!', but @ ..]) => std::iter::once('!')
            .chain(but.iter().copied().filter(|c| !letters.contains(c)))
            .collect(),
        (x, y) => x.iter().chain(y).copied().collect(),
    };
    out.sort_unstable();
    out.dedup();
    out
}

/// The places of `places` whose letter at `at` is one of `set`.
fn among<'a>(places: &[Place<'a>], at: usize, set: &[char]) -> Vec<Place<'a>> {
    let has = |p: &&Place<'_>| p.after.get(at).is_some_and(|&c| within(set, c));
    places.iter().filter(has).copied().collect()
}

impl Node {
    /// How many forms it gives.
    fn gives(&self, places: &[Place<'_>], at: usize) -> usize {
        match self {
            Node::Made => places.iter().filter(|p| p.gives).count(),
            Node::Not => 0,
            Node::By(children) => children
                .iter()
                .map(|(set, n)| n.gives(&among(places, at, set), at + 1))
                .sum(),
        }
    }
}

/// Whether the change may be made at all of `places`: it breaks few of the
/// forms it gives (as [`pays`] asks), and, in each cell, the forms of few
/// of the words it gives forms of (a lexical exception), never a cell's
/// forms it gives none of (Finnish `vetoineen`, among the weak `vedoin`).
fn settled(places: &[Place<'_>]) -> bool {
    let gives = places.iter().filter(|p| p.gives).count();
    #[allow(clippy::cast_precision_loss)]
    let few = |breaks: usize, gives: usize| breaks as f64 <= BREAKS * gives as f64;
    if !few(places.len() - gives, gives) {
        return false;
    }
    let mut by: std::collections::BTreeMap<usize, (Vec<usize>, Vec<usize>)> = Default::default();
    for p in places {
        let (g, b) = by.entry(p.cell).or_default();
        if p.gives { g } else { b }.push(p.word);
    }
    by.into_values().all(|(mut g, mut b)| {
        g.sort_unstable();
        g.dedup();
        b.sort_unstable();
        b.dedup();
        b.is_empty() || (!g.is_empty() && (b.len() <= 1 || few(b.len(), g.len())))
    })
}

/// The tree on `places` from place `at`: made where [`settled`] and giving
/// at least [`MIN_WORDS`] forms; not where it gives fewer, or [`DEPTH`]
/// letters don't tell. A place is read as any letter, as a vowel (of
/// `vowels`) or any other letter, or letter by letter (the stem's end and
/// the form's end apart each time): the coarsest that gives as many as
/// any.
fn decide(places: &[Place<'_>], at: usize, vowels: &[char]) -> Node {
    let gives = places.iter().filter(|p| p.gives).count();
    if gives < MIN_WORDS {
        return Node::Not;
    }
    if settled(places) {
        return Node::Made;
    }
    if at >= DEPTH {
        return Node::Not;
    }
    let split = |sets: Vec<Vec<char>>| -> Node {
        let children: Vec<(Vec<char>, Node)> = sets
            .into_iter()
            .filter(|set| !set.is_empty())
            .map(|set| {
                let node = decide(&among(places, at, &set), at + 1, vowels);
                (set, node)
            })
            .filter(|(_, n)| *n != Node::Not)
            .collect();
        if children.is_empty() {
            Node::Not
        } else {
            Node::By(children)
        }
    };
    let mut letters: Vec<char> = places
        .iter()
        .filter_map(|p| p.after.get(at).copied())
        .collect();
    letters.sort_unstable();
    letters.dedup();
    let marks: Vec<char> = letters
        .iter()
        .copied()
        .filter(|&c| c == '$' || c == BOUNDARY)
        .collect();
    let apart = || marks.iter().map(|&c| vec![c]);
    let consonants: Vec<char> = std::iter::once('!').chain(vowels.iter().copied()).collect();
    let readings = [
        apart().chain([vec!['!']]).collect(),
        apart().chain([vowels.to_vec(), consonants]).collect(),
        letters.iter().map(|&c| vec![c]).collect(),
    ]
    .map(split);
    let given: Vec<usize> = readings.iter().map(|n| n.gives(places, at)).collect();
    let most = given.iter().copied().max().unwrap_or(0);
    let coarsest = given.iter().position(|&g| g == most).unwrap_or(0);
    readings.into_iter().nth(coarsest).unwrap_or(Node::Not)
}

/// The paths to where `node` makes the change, after `prefix`: sets whose
/// rest is the same one set (the stem's end and the form's end apart).
fn flatten(node: &Node, prefix: &mut Vec<Vec<char>>, out: &mut Vec<Vec<Vec<char>>>) {
    match node {
        Node::Not => {}
        Node::Made => out.push(prefix.clone()),
        Node::By(children) => {
            let alone = |c: &char| *c == '$' || *c == BOUNDARY;
            let mut groups: Vec<(Vec<char>, &Node)> = Vec::new();
            for (set, n) in children {
                let apart = set.iter().any(alone);
                match groups
                    .iter_mut()
                    .find(|(g, m)| *m == n && !apart && !g.iter().any(alone))
                {
                    Some((g, _)) => *g = union(g, set),
                    None => groups.push((set.clone(), n)),
                }
            }
            for (mut set, n) in groups {
                set.sort_unstable();
                prefix.push(set);
                flatten(n, prefix, out);
                prefix.pop();
            }
        }
    }
}

/// Whether a law pays for itself: it gives `forms` of enough `words` and
/// breaks few, or (for an unconditioned edge change) gives at least
/// [`MIN_FORMS_CLEAN`] forms of at least [`MIN_WORDS_CLEAN`] words with zero
/// breaks.
#[allow(clippy::cast_precision_loss)]
fn pays(words: usize, breaks: u32, forms: usize, edge: bool) -> bool {
    (words >= MIN_WORDS && f64::from(breaks) <= BREAKS * forms as f64)
        || (edge && words >= MIN_WORDS_CLEAN && breaks == 0 && forms >= MIN_FORMS_CLEAN)
}

/// Whether `words` includes at least one word from each split half (`!held`
/// and `held`).
fn split_supported(words: impl Iterator<Item = usize>, held: &[bool]) -> bool {
    let (mut train, mut dev) = (false, false);
    for w in words {
        match held.get(w) {
            Some(&true) => dev = true,
            Some(&false) => train = true,
            None => {}
        }
        if train && dev {
            return true;
        }
    }
    false
}

/// The letters of a build's stem a change inside it may touch, with the one
/// before them: the last [`NEAR`] and four more.
fn stem_end(built: &str) -> String {
    let stem: Vec<char> = built
        .split_once(BOUNDARY)
        .map_or("", |s| s.0)
        .chars()
        .filter(|&c| c != COPIED && c != FRONT)
        .collect();
    let skip = stem.len().saturating_sub(NEAR + 4);
    stem.get(skip..).unwrap_or_default().iter().collect()
}

/// The letters around a build's boundary: up to two before, two after.
fn window(built: &str) -> (&str, &str) {
    let (stem, ending) = built.split_once(BOUNDARY).unwrap_or(("", built));
    let from = stem.char_indices().rev().nth(1).map_or(0, |(i, _)| i);
    let to = ending
        .char_indices()
        .nth(2)
        .map_or(ending.len(), |(i, _)| i);
    (
        stem.get(from..).unwrap_or_default(),
        ending.get(..to).unwrap_or_default(),
    )
}

/// Per paradigm, the more general paradigms with the same number of stem
/// pieces whose cells could build its cells but for a change at the stem's
/// edge (at least half of them), closest first.
fn neighbours(
    paradigms: &[Paradigm<'_>],
    cells: usize,
    rank: impl Fn(usize) -> (usize, usize),
) -> Vec<Vec<usize>> {
    let owned: Vec<Vec<String>> = paradigms
        .iter()
        .map(|p| {
            (0..cells)
                .map(|c| {
                    p.pattern(paradigms, c)
                        .and_then(|p| pattern::variants(&p).next().map(str::to_string))
                        .unwrap_or_default()
                })
                .collect()
        })
        .collect();
    let tables: Vec<Vec<&str>> = owned
        .iter()
        .map(|t| t.iter().map(String::as_str).collect())
        .collect();
    (0..paradigms.len())
        .map(|q| {
            let (Some(mine), Some(me)) = (tables.get(q), paradigms.get(q)) else {
                return Vec::new();
            };
            let mut close: Vec<((usize, usize), usize)> = (0..paradigms.len())
                .filter(|&p| rank(p) < rank(q))
                .filter(|&p| {
                    paradigms.get(p).is_some_and(|p| {
                        pattern::pieces(&p.lemma) == pattern::pieces(&me.lemma)
                            && stem_like(&p.lemma, &me.lemma, mine)
                    })
                })
                .filter_map(|p| {
                    let theirs = tables.get(p)?;
                    let same = theirs.iter().zip(mine).filter(|(a, b)| a == b).count();
                    let near = theirs.iter().zip(mine).filter(|(a, b)| near(a, b)).count();
                    (2 * near >= cells).then_some(((near, same), p))
                })
                .collect();
            close.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            close.into_iter().take(NEIGHBOURS).map(|(_, p)| p).collect()
        })
        .collect()
}

/// Whether what a paradigm with lemma `general` takes as stem and the one
/// with lemma `lemma` (and `cells`) as ending is stem: the letters that
/// begin most of its endings (`γ` of `~γω`, `~γεις`, `~γον`; not `о` of
/// `~о`, `~а`, `~у`).
fn stem_like(general: &str, lemma: &str, cells: &[&str]) -> bool {
    let end = |p: &str| p.rsplit_once('~').map(|(_, e)| e.to_string());
    let Some(moved) = end(lemma)
        .zip(end(general))
        .and_then(|(l, g)| l.strip_suffix(g.as_str()).map(str::to_string))
    else {
        return false;
    };
    let had: Vec<&&str> = cells.iter().filter(|c| !c.is_empty()).collect();
    let begins = had
        .iter()
        .filter(|c| end(c).is_some_and(|e| e.starts_with(&moved)))
        .count();
    moved.is_empty() || 2 * begins >= had.len()
}

/// Whether pattern `p` builds what `q` does but for a change of the stem's
/// last letters and the ending's first two at most, and of its first
/// letters and the last two of a literal before it: the same between the
/// first stem piece and the last, `q`'s ending is `p`'s, its first letters
/// changed (`~ομεν`, `~ουμεν`), and its beginning `p`'s, its last letters
/// changed (`ἐ~ον`, `ἠ~ον`).
fn near(p: &str, q: &str) -> bool {
    // Before the first stem piece, between it and the last, and after.
    let parts = |s: &str| {
        let (head, end) = s.rsplit_once('~')?;
        let (start, middle) = head.split_once('~').unwrap_or((head, ""));
        let chars = |s: &str| s.chars().collect::<Vec<char>>();
        Some((chars(start), middle.to_string(), chars(end)))
    };
    let (Some((p_start, p_middle, p_end)), Some((q_start, q_middle, q_end))) = (parts(p), parts(q))
    else {
        return p == q;
    };
    let end = (0..=2).any(|m| {
        p_end
            .get(m..)
            .is_some_and(|rest| q_end.ends_with(rest) && q_end.len() <= rest.len() + 4)
    });
    let start = (0..=2).any(|m| {
        p_start
            .get(..p_start.len().saturating_sub(m))
            .is_some_and(|rest| q_start.starts_with(rest) && q_start.len() <= rest.len() + 4)
    });
    p_middle == q_middle && start && end
}

/// The changes at the stem's edge that would let reading `r` build the forms
/// the word's `own` reading builds: every way of explaining each (see
/// [`edits`]). `None` when one can't be explained so, or none differs.
fn options(
    own: &Reading,
    r: &Reading,
    forms: &[&str],
    orthography: &Orthography<'_>,
) -> Option<Vec<Change>> {
    let mut out: Vec<Change> = Vec::new();
    for ((built, mine), want) in r.builds.iter().zip(&own.builds).zip(forms) {
        if same(built, want) || !same(mine, want) {
            continue;
        }
        let ways = explain_with(built, want, orthography);
        if ways.is_empty() {
            return None;
        }
        out.extend(ways);
    }
    (!out.is_empty()).then_some(out)
}

/// The changes that turn `built` into `want`: at the stem's edge (see
/// [`edits`]), of a copy (see [`copies`]), or where a literal before the
/// stem meets it (see [`fronts_with`]).
fn explain_with(built: &str, want: &str, orthography: &Orthography<'_>) -> Vec<Change> {
    edits(built, want)
        .into_iter()
        .chain(copies(built, want))
        .chain(fronts_with(built, want, orthography))
        .chain(inners(built, want))
        .collect()
}

/// The change inside an alternating stem (see [`Change::Inner`]) that
/// turns `built` into `want`: the one place they differ, of at most two
/// letters each, in the stem, after the letter before it (`veto+nˇ`,
/// `vedon`: `t → d` after `e`; `paikk+anˇ`, `paikan`: `k → ∅` after `k`).
/// Its context is learned later (see [`paths`]).
fn inners(built: &str, want: &str) -> Vec<Change> {
    if !built.ends_with(ALTERNATES) {
        return Vec::new();
    }
    let letters: Vec<char> = built.chars().filter(|&c| !pattern::is_mark(c)).collect();
    let Some(edge) = built
        .chars()
        .filter(|&c| c == BOUNDARY || !pattern::is_mark(c))
        .position(|c| c == BOUNDARY)
    else {
        return Vec::new();
    };
    let want: Vec<char> = want.chars().collect();
    let head = letters
        .iter()
        .zip(&want)
        .take_while(|(a, b)| a == b)
        .count();
    let most = letters.len().min(want.len()) - head;
    let tail = letters
        .iter()
        .rev()
        .zip(want.iter().rev())
        .take(most)
        .take_while(|(a, b)| a == b)
        .count();
    let (Some(from), Some(to), Some(&left)) = (
        letters.get(head..letters.len() - tail),
        want.get(head..want.len() - tail),
        head.checked_sub(1).and_then(|h| letters.get(h)),
    ) else {
        return Vec::new();
    };
    // In the stem, at most [`NEAR`] letters before its end.
    let end = letters.len() - tail;
    let inside = end <= edge && edge - end <= NEAR;
    if !inside || from.len() > 2 || to.len() > 2 || from == to {
        return Vec::new();
    }
    vec![Change::Inner {
        shifts: vec![(vec![left], from.iter().collect(), to.iter().collect())],
        after: Vec::new(),
    }]
}

/// The changes of the stem's last letters (one or two) and the ending's
/// first (none to two) that turn `built` into `want`: `ε+ο → +ου`. What
/// stays of the stem keeps the boundary after it.
fn edits(built: &str, want: &str) -> Vec<Change> {
    let built: String = built
        .chars()
        .filter(|&c| c != COPIED && c != FRONT && c != ALTERNATES && c != CHANGED)
        .collect();
    let Some((stem, ending)) = built.split_once(BOUNDARY) else {
        return Vec::new();
    };
    let (stem, ending, want): (Vec<char>, Vec<char>, Vec<char>) = (
        stem.chars().collect(),
        ending.chars().collect(),
        want.chars().collect(),
    );
    let mut out = Vec::new();
    for k in 1..=2usize {
        for m in 0..=2usize {
            let Some(h) = stem.len().checked_sub(k) else {
                continue;
            };
            let (Some(head), Some(a), Some(b), Some(tail)) = (
                stem.get(..h),
                stem.get(h..),
                ending.get(..m),
                ending.get(m..),
            ) else {
                continue;
            };
            let Some(middle) = (want.starts_with(head) && want.ends_with(tail))
                .then(|| want.get(head.len()..want.len().checked_sub(tail.len())?))
                .flatten()
            else {
                continue;
            };
            let kept = a.iter().zip(middle).take_while(|(x, y)| x == y).count();
            let (Some(kept_part), Some(rest)) = (middle.get(..kept), middle.get(kept..)) else {
                continue;
            };
            out.push(Change::Edge {
                stem: vec![a.iter().collect()],
                ending: b.iter().collect(),
                to: kept_part.iter().chain(&[BOUNDARY]).chain(rest).collect(),
                keep: false,
                earlier: Vec::new(),
                left: Vec::new(),
                right: Vec::new(),
            });
        }
    }
    out
}

/// The changes of copied letters that `want` has where `built` copies
/// another (`°φεφιλ+ηκα`, `πεφιληκα`: a copy of `φ` is `π`).
fn copies(built: &str, want: &str) -> Vec<Change> {
    let mut want = want.chars();
    let mut out = Vec::new();
    let mut copied = false;
    for c in built.chars().filter(|&c| c != BOUNDARY && c != FRONT) {
        if c == COPIED {
            copied = true;
            continue;
        }
        match want.next() {
            Some(to) if copied && to != c => out.push(Change::Copy { letter: c, to }),
            Some(_) => {}
            None => break,
        }
        copied = false;
    }
    out
}

/// The changes where the literal a form begins with meets the stem (see
/// [`FRONT`]) that turn `built` into `want`: the literal and the stem's
/// first letters (one or two) become what `want` has there (`ἐ‹ἀγ+ον`,
/// `ἠγον`: `ἐ‹ἀ → ἠ`). Any `<COPIED><letter>` in the literal is folded back
/// to [`pattern::COPY`] so reduplicated forms pool across initial letters.
#[cfg(test)]
fn fronts(built: &str, want: &str) -> Vec<Change> {
    fronts_with(built, want, &Orthography::default())
}

fn fronts_with(built: &str, want: &str, orthography: &Orthography<'_>) -> Vec<Change> {
    use unicode_normalization::UnicodeNormalization;
    let Some((literal, stem)) = built.split_once(FRONT) else {
        return Vec::new();
    };
    let key = front_key(literal);
    let (stem, want): (Vec<char>, Vec<char>) = (stem.chars().collect(), want.chars().collect());
    let initial = orthography.initial;
    let has_initial = |c: char| !initial.is_empty() && c.nfd().skip(1).any(|m| initial.contains(m));
    // When a word-initial mark sits on the second vowel of an initial
    // diphthong (Greek `εἰ-`, `εὐ-`, `οἰ-`, `αἰ-`), the bare first vowel
    // alone is only half of the diphthong, not a standalone bare vowel;
    // skip `m == 1` so diphthong stems don't pollute 1-char bare-vowel rules.
    let diphthong_second = stem
        .first()
        .copied()
        .is_some_and(|c| orthography.is_vowel(c) && !has_initial(c))
        && stem
            .get(1)
            .copied()
            .is_some_and(|c| orthography.is_vowel(c) && has_initial(c));
    let mut out = Vec::new();
    for m in 1..=2usize {
        if m == 1 && diphthong_second {
            continue;
        }
        let (Some(first), Some(rest)) = (stem.get(..m), stem.get(m..)) else {
            continue;
        };
        if first.iter().any(|&c| pattern::is_mark(c)) {
            continue;
        }
        let rest: Vec<char> = rest
            .iter()
            .copied()
            .filter(|&c| !pattern::is_mark(c))
            .collect();
        let Some(to) = want
            .len()
            .checked_sub(rest.len())
            .filter(|_| want.ends_with(&rest))
            .and_then(|end| want.get(..end))
        else {
            continue;
        };
        let was: String = literal
            .chars()
            .filter(|&c| c != COPIED)
            .chain(first.iter().copied())
            .collect();
        let to: String = to.iter().collect();
        if to != was {
            out.push(Change::Front {
                literal: key.clone(),
                map: vec![(first.iter().collect(), to)],
                plain: Vec::new(),
            });
        }
    }
    out
}

/// The changes where a literal meets the stem (see [`Change::Front`]),
/// taken out of `support`, as one law per literal: its letters, each
/// becoming what most of the words whose stems begin with them have, with
/// the words of all. Two-letter entries require at least two words when a
/// general (two-or-more-word) one-letter entry for the same initial character
/// also exists, so a single irregular stem cannot override a general
/// one-letter rule. Entries implied by a shorter prefix (`ἀγ → ἠγ` beside
/// `ἀ → ἠ`) are excluded from the word count and pruned in [`sifted`] once
/// surviving prefixes are known.
fn pooled(support: &mut HashMap<Change, u32>) -> Vec<(Change, u32)> {
    type Tos = BTreeMap<String, u32>;
    use std::collections::BTreeMap;
    let mut by: BTreeMap<String, BTreeMap<String, Tos>> = BTreeMap::new();
    support.retain(|change, &mut n| {
        let Change::Front { literal, map, .. } = change else {
            return true;
        };
        for (from, to) in map {
            let tos = by.entry(literal.clone()).or_default();
            *tos.entry(from.clone())
                .or_default()
                .entry(to.clone())
                .or_default() += n;
        }
        false
    });
    by.into_iter()
        .map(|(literal, froms)| {
            // Of equally many words, the first in order.
            let raw: BTreeMap<String, (String, u32)> = froms
                .into_iter()
                .filter_map(|(from, tos)| {
                    let best = tos
                        .into_iter()
                        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))?;
                    Some((from, best))
                })
                .collect();
            let general_singles: crate::HashSet<char> = raw
                .iter()
                .filter_map(|(f, &(_, n))| {
                    let mut chars = f.chars();
                    let first = chars.next()?;
                    (chars.next().is_none() && n >= 2).then_some(first)
                })
                .collect();
            let best: BTreeMap<String, (String, u32)> = raw
                .iter()
                .filter(|(from, (to, n))| {
                    if from.chars().count() > 1
                        && *n < 2
                        && from
                            .chars()
                            .next()
                            .is_some_and(|c| general_singles.contains(&c))
                    {
                        return false;
                    }
                    // A 1-word identity entry on a bare letter (`ο → ο`) must
                    // not shadow a general (>= 2 words) non-identity rule on
                    // the same base letter with marks (`ὀ → ὠ`, `ὁ → ὡ`) when
                    // `plain()` later derives bare-vowel rules. Keep marked
                    // 1-word identities (`ὁ → ὁ`, `ἀ → ἀ`).
                    if *n < 2
                        && *from == to
                        && let Some(c) = from.chars().next()
                        && from.len() == c.len_utf8()
                    {
                        use unicode_normalization::UnicodeNormalization;
                        let mut nfd = c.nfd();
                        if let Some(base) = nfd.next()
                            && nfd.next().is_none()
                        {
                            let shadowed = raw.iter().any(|(of, (ot, on))| {
                                *on >= 2
                                    && of != ot
                                    && of != *from
                                    && of.chars().count() == 1
                                    && of.nfd().next() == Some(base)
                            });
                            if shadowed {
                                return false;
                            }
                        }
                    }
                    true
                })
                .map(|(f, (t, n))| (f.clone(), (t.clone(), *n)))
                .collect();
            let map: Vec<(String, String)> = best
                .iter()
                .map(|(f, (t, _))| (f.clone(), t.clone()))
                .collect();
            let words = best
                .iter()
                .filter(|(f, (t, _))| !implied_front(&map, f, t))
                .map(|e| e.1.1)
                .sum();
            let change = Change::Front {
                literal,
                map,
                plain: Vec::new(),
            };
            (change, words)
        })
        .collect()
}

/// The same change inside alternating stems after one letter or another
/// (`t → d` after `a`, after `u`), as one law after those letters (`t → d`
/// after `[a|u]`), with the words of all of them.
fn lefts(support: &HashMap<Change, u32>) -> Vec<(Change, u32)> {
    let mut by_change: HashMap<(&str, &str), Vec<(u32, char)>> = HashMap::default();
    for (change, &n) in support {
        if let Change::Inner { shifts, .. } = change
            && let [(left, from, to)] = shifts.as_slice()
            && let [l] = left.as_slice()
            && n as usize >= MIN_WORDS
        {
            by_change.entry((from, to)).or_default().push((n, *l));
        }
    }
    by_change
        .into_iter()
        .filter(|(_, letters)| letters.len() > 1)
        .map(|((from, to), mut letters)| {
            letters.sort_unstable_by(|x, y| y.cmp(x));
            let n = letters.iter().map(|l| l.0).sum();
            let mut left: Vec<char> = letters.into_iter().map(|l| l.1).collect();
            left.sort_unstable();
            let change = Change::Inner {
                shifts: vec![(left, from.to_string(), to.to_string())],
                after: Vec::new(),
            };
            (change, n)
        })
        .collect()
}

/// The same change of an ending after one letter or another (`к+ы → к+и`,
/// `г+ы → г+и`), as one law on those letters (`[к|г]+ы → +и`), with the
/// words of all of them.
fn classes(support: &HashMap<Change, u32>) -> Vec<(Change, u32)> {
    let mut by_change: HashMap<(&str, &str), Vec<(u32, &str)>> = HashMap::default();
    for (change, &n) in support {
        if let Change::Edge {
            stem,
            ending,
            to,
            keep: false,
            ..
        } = change
            && let [a] = stem.as_slice()
            && a.chars().count() == 1
            && let Some(rest) = to.strip_prefix(a.as_str())
        {
            by_change.entry((ending, rest)).or_default().push((n, a));
        }
    }
    by_change
        .into_iter()
        .filter(|(_, letters)| letters.len() > 1)
        .map(|((ending, rest), mut letters)| {
            letters.sort_by(|x, y| y.cmp(x));
            let change = Change::Edge {
                stem: letters.iter().map(|l| l.1.to_string()).collect(),
                ending: ending.to_string(),
                to: rest.to_string(),
                keep: true,
                earlier: Vec::new(),
                left: Vec::new(),
                right: Vec::new(),
            };
            (change, letters.iter().map(|l| l.0).sum())
        })
        .collect()
}

/// Discover a conservative seam or tier repair for a fitted ending table.
/// Each tuple holds the lemma, stem, ending and gold surface form.
/// Pairs whose stem or ending already contains a reserved pattern mark are
/// skipped so discovery matches `flexion::join_stem_ending` at runtime.
pub(crate) fn learn_at_seams(pairs: &[(&str, &str, &str, &str)]) -> Vec<Change> {
    let mut by_word = std::collections::BTreeMap::<_, (Vec<String>, Vec<&str>)>::new();
    let mut edges = std::collections::BTreeMap::<Change, std::collections::BTreeSet<&str>>::new();
    for &(lemma, stem, ending, gold) in pairs {
        if stem
            .chars()
            .chain(ending.chars())
            .any(flexion::pattern::is_mark)
        {
            continue;
        }
        let marked = format!("{stem}{BOUNDARY}{ending}");
        if !same(&marked, gold) {
            for edge in edits(&marked, gold) {
                edges.entry(edge).or_default().insert(lemma);
            }
        }
        let (builds, forms) = by_word.entry(lemma).or_default();
        builds.push(marked);
        forms.push(gold);
    }
    let (readings, forms): (Vec<_>, Vec<_>) = by_word
        .into_values()
        .map(|(builds, forms)| {
            (
                vec![Reading {
                    builds,
                    paradigm: 0,
                    right: 0,
                }],
                forms,
            )
        })
        .unzip();
    let candidates = edges
        .into_iter()
        .filter_map(|(c, words)| (words.len() >= MIN_WORDS_CLEAN).then_some(c))
        .chain(tiers(&readings, &forms, &[]).into_iter().map(|(c, _)| c));
    let mut best = None;
    for change in candidates {
        let Some(program) = compile(std::slice::from_ref(&change)) else {
            continue;
        };
        let mut fixes = 0;
        let mut fixed_words = 0;
        let mut breaks = 0;
        for (rs, fs) in readings.iter().zip(&forms) {
            let mut word_fixed = false;
            for (build, gold) in rs.iter().flat_map(|r| &r.builds).zip(fs) {
                match (same(build, gold), same(&program.apply(build), gold)) {
                    (true, false) => breaks += 1,
                    (false, true) => {
                        fixes += 1;
                        word_fixed = true;
                    }
                    _ => (),
                }
            }
            if word_fixed {
                fixed_words += 1;
            }
        }
        if fixed_words >= MIN_WORDS_CLEAN
            && breaks == 0
            && best.as_ref().is_none_or(|(n, _)| fixes > *n)
        {
            best = Some((fixes, change));
        }
    }
    best.into_iter().map(|(_, c)| c).collect()
}

/// A place an ending has the letter a law on a tier may change: the letters
/// before it (the nearest first), the one after it, and whether the
/// dictionary changes it.
type Example = (Vec<char>, Option<char>, bool);

/// Laws on a tier: one letter of an ending becomes another (`न` → `ण`) where
/// the nearest of some letters before it decides (see [`tier`]). Found where
/// the change is away from the stem's edge (a change next to it is a law at
/// the edge). As candidates, with the words that have the change.
fn tiers(readings: &[Vec<Reading>], forms: &[Vec<&str>], held: &[bool]) -> Vec<(Change, u32)> {
    // Filter out held-out words before building `pairs` so change discovery,
    // support counts, and tier fitting are all strictly training-only.
    let words: Vec<_> = readings
        .iter()
        .zip(forms)
        .enumerate()
        .filter(|&(w, _)| held.get(w) != Some(&true))
        .collect();
    let pairs: Vec<(usize, Vec<char>, Vec<char>, usize)> =
        crate::par::map(&words, |&(w, (rs, fs))| {
            rs.iter()
                .flat_map(move |r| {
                    r.builds.iter().zip(fs).filter_map(move |(b, f)| {
                        let edge = b
                            .chars()
                            .filter(|&c| c != COPIED && c != FRONT)
                            .position(|c| c == BOUNDARY)?;
                        let built: Vec<char> =
                            b.chars().filter(|&c| !pattern::is_mark(c)).collect();
                        let form: Vec<char> = f.chars().collect();
                        (built.len() == form.len()).then_some((w, built, form, edge))
                    })
                })
                .collect::<Vec<_>>()
        })
        .into_iter()
        .flatten()
        .collect();
    // The changes of a letter of the ending past its first, and the words
    // with them: a form whose ending differs from its build only by that
    // change, in one letter or more, whatever its stem's edge does (another
    // law's).
    let only = |built: &[char], form: &[char], edge: usize| -> Option<(char, char)> {
        let mut differ = built
            .iter()
            .zip(form)
            .skip(edge + 1)
            .filter(|(a, b)| a != b)
            .map(|(a, b)| (*a, *b));
        let first = differ.next()?;
        differ.all(|d| d == first).then_some(first)
    };
    let mut changes: HashMap<(char, char), Vec<usize>> = HashMap::default();
    for (w, built, form, edge) in &pairs {
        if let Some(change) = only(built, form, *edge) {
            let words = changes.entry(change).or_default();
            if words.last() != Some(w) {
                words.push(*w);
            }
        }
    }
    let changes: Vec<((char, char), usize)> = changes
        .into_iter()
        .filter(|(_, words)| words.len() >= MIN_WORDS)
        .map(|(c, words)| (c, words.len()))
        .collect();
    // Each change's examples, in one pass: every place a letter it changes
    // stands in the ending, in a form whose ending no other change touches.
    let mut by_letter: HashMap<char, Vec<usize>> = HashMap::default();
    for (k, ((letter, _), _)) in changes.iter().enumerate() {
        by_letter.entry(*letter).or_default().push(k);
    }
    // Counted over threads, a share each, each example where it was first
    // met, and added up in that order.
    let shares: Vec<_> = pairs
        .chunks(pairs.len().div_ceil(crate::par::THREADS).max(1))
        .collect();
    type Counted = (HashMap<Example, usize>, Vec<(Example, u32)>);
    let counted = crate::par::map(&shares, |&share| {
        let mut examples: Vec<Counted> = vec![Counted::default(); changes.len()];
        for (_, built, form, edge) in share {
            let theirs = only(built, form, *edge);
            for (i, (&a, &b)) in built.iter().zip(form).enumerate().skip(*edge) {
                let Some(ks) = by_letter.get(&a) else {
                    continue;
                };
                let mut before: Option<Vec<char>> = None;
                for &k in ks {
                    let Some(((_, to), _)) = changes.get(k) else {
                        continue;
                    };
                    if theirs.is_some_and(|c| c != (a, *to)) {
                        continue;
                    }
                    let before = before.get_or_insert_with(|| {
                        built
                            .get(..i)
                            .unwrap_or_default()
                            .iter()
                            .rev()
                            .copied()
                            .collect()
                    });
                    let Some((at, met)) = examples.get_mut(k) else {
                        continue;
                    };
                    let e = (before.clone(), built.get(i + 1).copied(), b == *to);
                    match at.get(&e).and_then(|&j| met.get_mut(j)) {
                        Some((_, n)) => *n = n.saturating_add(1),
                        None => {
                            at.insert(e.clone(), met.len());
                            met.push((e, 1));
                        }
                    }
                }
            }
        }
        examples
    });
    let mut examples: Vec<HashMap<Example, u32>> = vec![HashMap::default(); changes.len()];
    for share in counted {
        for (all, (_, met)) in examples.iter_mut().zip(share) {
            for (e, n) in met {
                let entry = all.entry(e).or_default();
                *entry = entry.saturating_add(n);
            }
        }
    }
    let mut out: Vec<(Change, u32)> = changes
        .into_iter()
        .zip(examples)
        .filter_map(|(((letter, to), words), examples)| {
            let [on, off, stop] = tier(&examples)?;
            let words = u32::try_from(words).unwrap_or(u32::MAX);
            Some((
                Change::Tier {
                    letter,
                    to,
                    on,
                    off,
                    stop,
                },
                words,
            ))
        })
        .collect();
    out.sort();
    out
}

/// What decides whether the change happens: the letters that make it, the
/// letters that don't (with them, the tier: the nearest of them before the
/// letter decides), and the letters after it that stop it. First grown
/// bottom-up a letter at a time while each step predicts at least
/// [`MIN_WORDS`] more `examples` right; when bottom-up stalls with an empty
/// trigger set (e.g. Sanskrit nati where intervening blockers outnumber
/// unblocked triggers), falls back to [`seeded_tier`]. `None` when no letter
/// makes it.
fn tier(examples: &HashMap<Example, u32>) -> Option<[Vec<char>; 3]> {
    let mut examples: Vec<(&Example, u32)> = examples.iter().map(|(e, &n)| (e, n)).collect();
    examples.sort_unstable();
    let mut letters: Vec<char> = examples
        .iter()
        .flat_map(|((before, next, _), _)| before.iter().chain(next))
        .copied()
        .collect();
    letters.sort_unstable();
    letters.dedup();
    let baseline: i64 = examples
        .iter()
        .filter(|((_, _, y), _)| !*y)
        .map(|(_, n)| i64::from(*n))
        .sum();
    #[allow(clippy::cast_possible_wrap)]
    let enough = MIN_WORDS as i64;

    // 1. Bottom-up greedy search from empty sets.
    let mut sets: [Vec<char>; 3] = Default::default();
    loop {
        let [on, off, stop] = &sets;
        let mut right = 0i64;
        let mut more: HashMap<(char, usize), i64> = HashMap::default();
        for ((before, next, y), n) in &examples {
            let n = i64::from(*n);
            let at = before
                .iter()
                .position(|c| on.contains(c) || off.contains(c));
            let stopped = next.is_some_and(|x| stop.contains(&x));
            let was = at
                .and_then(|i| before.get(i))
                .is_some_and(|c| on.contains(c))
                && !stopped;
            let ok = |p: bool| i64::from(p == *y);
            right += n * ok(was);
            let mut first: Vec<char> = Vec::new();
            for &c in before.get(..at.unwrap_or(before.len())).unwrap_or_default() {
                if !first.contains(&c) {
                    first.push(c);
                    *more.entry((c, 0)).or_default() += n * (ok(!stopped) - ok(was));
                    *more.entry((c, 1)).or_default() += n * (ok(false) - ok(was));
                }
            }
            if let Some(x) = next.filter(|x| !stop.contains(x)) {
                *more.entry((x, 2)).or_default() += n * (ok(false) - ok(was));
            }
        }
        let mut step: Option<(i64, char, usize)> = None;
        for &l in &letters {
            for side in 0..3 {
                let free = if side == 2 {
                    !stop.contains(&l)
                } else {
                    !on.contains(&l) && !off.contains(&l)
                };
                let score = right + more.get(&(l, side)).copied().unwrap_or(0);
                if free && step.is_none_or(|s| score > s.0) {
                    step = Some((score, l, side));
                }
            }
        }
        match step {
            Some((score, l, side)) if score >= right + enough => {
                if let Some(set) = sets.get_mut(side) {
                    set.push(l);
                }
            }
            _ => break,
        }
    }
    let best_sets = if !sets[0].is_empty() {
        Some(sets)
    } else {
        // 2. Blocker-seeded fallback (runs only when bottom-up deadlocks at
        // step 0 because intervening blockers outnumber unblocked triggers,
        // e.g. Sanskrit nati). Uses dense letter indices and single-pass exact
        // deltas so runtime stays linear in `examples.len()`.
        seeded_tier(&examples, &letters, baseline, enough)
    };

    let mut sets = best_sets?;
    for set in &mut sets {
        set.sort_unstable();
        set.dedup();
    }
    Some(sets)
}

/// Blocker-seeded tier search for changes where bottom-up greedy search stalls
/// because blocking letters outnumber unblocked triggers when `off` is empty.
fn seeded_tier(
    examples: &[(&Example, u32)],
    letters: &[char],
    baseline: i64,
    enough: i64,
) -> Option<[Vec<char>; 3]> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum TierRole {
        Transparent,
        On,
        Off,
    }
    #[derive(Clone, Copy)]
    enum TierMove {
        Set(TierRole),
        ToggleStop,
    }
    struct Encoded {
        before: Vec<usize>,
        /// Distinct letters in `before` paired with their first position, sorted by position.
        firsts: Vec<(usize, usize)>,
        next: Option<usize>,
        positive: bool,
        weight: i64,
    }
    fn add(slice: &mut [i64], i: usize, delta: i64) {
        if let Some(slot) = slice.get_mut(i) {
            *slot += delta;
        }
    }
    fn add_side(pos: &mut [i64], neg: &mut [i64], positive: bool, i: usize, delta: i64) {
        add(if positive { pos } else { neg }, i, delta);
    }
    let get = |slice: &[i64], i: usize| slice.get(i).copied().unwrap_or(0);
    let role =
        |state: &[TierRole], i: usize| state.get(i).copied().unwrap_or(TierRole::Transparent);
    let nearest = |before: &[usize], state: &[TierRole]| {
        before.iter().enumerate().find_map(|(pos, &c)| {
            let r = role(state, c);
            (r != TierRole::Transparent).then_some((pos, c, r))
        })
    };

    const FP_WEIGHT: i64 = 8;
    let signed_w = |ex: &Encoded| {
        if ex.positive {
            ex.weight
        } else {
            -FP_WEIGHT * ex.weight
        }
    };
    let m = letters.len();
    if m == 0 || examples.is_empty() {
        return None;
    }
    let idx = |c: char| letters.binary_search(&c).ok();
    let encoded: Vec<Encoded> = examples
        .iter()
        .map(|((before, next, y), n)| {
            let before: Vec<usize> = before.iter().filter_map(|&c| idx(c)).collect();
            let mut firsts: Vec<(usize, usize)> = Vec::new();
            for (pos, &c) in before.iter().enumerate() {
                if !firsts.iter().any(|&(_, seen)| seen == c) {
                    firsts.push((pos, c));
                }
            }
            Encoded {
                before,
                firsts,
                next: next.and_then(idx),
                positive: *y,
                weight: i64::from(*n),
            }
        })
        .collect();

    // Top positive trigger seeds: combine the highest raw positive-count
    // triggers with the highest positively enriched triggers so ubiquitous
    // transparent letters cannot crowd out true triggers.
    let (mut trigger_pos, mut trigger_neg) = (vec![0i64; m], vec![0i64; m]);
    let mut seen_in_before = vec![false; m];
    let (mut total_pos, mut total_neg) = (0i64, 0i64);
    for ex in &encoded {
        if ex.positive {
            total_pos += ex.weight;
        } else {
            total_neg += ex.weight;
        }
        for &(_, c) in &ex.firsts {
            if let Some(sb) = seen_in_before.get_mut(c) {
                *sb = true;
            }
            add_side(
                &mut trigger_pos,
                &mut trigger_neg,
                ex.positive,
                c,
                ex.weight,
            );
        }
    }
    let mut by_pos: Vec<(i64, usize)> = trigger_pos
        .iter()
        .enumerate()
        .filter(|&(_, &n)| n >= enough)
        .map(|(i, &n)| (n, i))
        .collect();
    by_pos.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut by_enrich: Vec<(i128, usize)> = trigger_pos
        .iter()
        .zip(&trigger_neg)
        .enumerate()
        .filter(|&(_, (&pos, &neg))| {
            pos >= enough
                && i128::from(pos) * i128::from(total_neg) > i128::from(neg) * i128::from(total_pos)
        })
        .map(|(i, (&pos, &neg))| {
            let score = i128::from(pos) * i128::from(pos) * 1024 / i128::from(pos + neg);
            (score, i)
        })
        .collect();
    by_enrich.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut seed_ids: Vec<usize> = Vec::new();
    for i in by_pos
        .into_iter()
        .take(3)
        .map(|(_, i)| i)
        .chain(by_enrich.into_iter().take(3).map(|(_, i)| i))
    {
        if !seed_ids.contains(&i) {
            seed_ids.push(i);
        }
    }

    let mut best_prec = 0i64;
    let mut best_sets: Option<[Vec<char>; 3]> = None;

    for trigger in seed_ids {
        let (mut next_pos, mut next_neg) = (vec![0i64; m], vec![0i64; m]);
        for ex in &encoded {
            if let Some(nx) = ex.next
                && ex.before.contains(&trigger)
            {
                add_side(&mut next_pos, &mut next_neg, ex.positive, nx, ex.weight);
            }
        }
        let mut is_stop: Vec<bool> = next_pos
            .iter()
            .zip(&next_neg)
            .map(|(&p, &n)| p == 0 && n > 0)
            .collect();
        let is_stopped = |stops: &[bool], ex: &Encoded| {
            ex.next
                .is_some_and(|nx| stops.get(nx).copied().unwrap_or(false))
        };

        // Count intervening letters only on non-stopped examples.
        let (mut bet_pos, mut bet_neg) = (vec![0i64; m], vec![0i64; m]);
        for ex in &encoded {
            if is_stopped(&is_stop, ex) {
                continue;
            }
            let Some(pos) = ex.before.iter().position(|&c| c == trigger) else {
                continue;
            };
            for &(_, c) in ex.firsts.iter().take_while(|&&(p, _)| p < pos) {
                add_side(&mut bet_pos, &mut bet_neg, ex.positive, c, ex.weight);
            }
        }

        // Subset principle: non-trigger letters attested in `before` default
        // to `Off` unless positive examples attest them as `Transparent`
        // (`pos > 0 && pos >= neg`). Characters only in `next` stay `Transparent`.
        let mut state: Vec<TierRole> = (0..m)
            .map(|i| {
                if i == trigger {
                    TierRole::On
                } else if !seen_in_before.get(i).copied().unwrap_or(false)
                    || (get(&bet_pos, i) > 0 && get(&bet_pos, i) >= get(&bet_neg, i))
                {
                    TierRole::Transparent
                } else {
                    TierRole::Off
                }
            })
            .collect();

        // First refine `Off`/`stop` for the seed trigger, then also allow
        // independent triggers into `On`.
        let (mut delta_to_on, mut delta_to_off, mut delta_rm_off, mut delta_stop) =
            (vec![0i64; m], vec![0i64; m], vec![0i64; m], vec![0i64; m]);
        let (mut indep_tp, mut indep_fp) = (vec![0i64; m], vec![0i64; m]);

        for allow_new_triggers in [false, true] {
            for _ in 0..m.min(64) {
                delta_to_on.fill(0);
                delta_to_off.fill(0);
                delta_rm_off.fill(0);
                delta_stop.fill(0);
                if allow_new_triggers {
                    indep_tp.fill(0);
                    indep_fp.fill(0);
                }
                for ex in &encoded {
                    let w = signed_w(ex);
                    let hit = nearest(&ex.before, &state);
                    let was_on = hit.is_some_and(|(_, _, r)| r == TierRole::On);
                    let stopped = is_stopped(&is_stop, ex);
                    let base_w = if was_on && !stopped { w } else { 0 };
                    let on_w = if !stopped { w } else { 0 };
                    let track_indep = allow_new_triggers
                        && !stopped
                        && !ex.before.iter().any(|&c| role(&state, c) == TierRole::On);
                    let cut = hit.map_or(ex.before.len(), |(pos, _, _)| pos);
                    for &(_, c) in ex.firsts.iter().take_while(|&&(p, _)| p < cut) {
                        add(&mut delta_to_on, c, on_w - base_w);
                        add(&mut delta_to_off, c, -base_w);
                        if track_indep {
                            add_side(&mut indep_tp, &mut indep_fp, ex.positive, c, ex.weight);
                        }
                    }

                    // If nearest tier letter `b` is `Off`, compute moving `b`
                    // to `On` or back to `Transparent`.
                    if let Some((pos, b, TierRole::Off)) = hit {
                        add(&mut delta_to_on, b, on_w - base_w);
                        if track_indep {
                            add_side(&mut indep_tp, &mut indep_fp, ex.positive, b, ex.weight);
                        }
                        let after_on = ex
                            .before
                            .get(pos + 1..)
                            .unwrap_or_default()
                            .iter()
                            .copied()
                            .find(|&c| c != b && role(&state, c) != TierRole::Transparent)
                            .is_some_and(|c| role(&state, c) == TierRole::On);
                        let after_w = if after_on && !stopped { w } else { 0 };
                        add(&mut delta_rm_off, b, after_w - base_w);
                    }

                    if let Some(nx) = ex.next {
                        let d = if stopped {
                            (if was_on { w } else { 0 }) - base_w
                        } else {
                            -base_w
                        };
                        add(&mut delta_stop, nx, d);
                    }
                }

                // Pick best improving move: ascending index, then Set(On),
                // Set(Transparent)/Set(Off), ToggleStop; strict `d > best`.
                let mut best_move: Option<(i64, usize, TierMove)> = None;
                let mut consider = |d: i64, i: usize, mv: TierMove| {
                    if best_move.is_none_or(|(b, _, _)| d > b) {
                        best_move = Some((d, i, mv));
                    }
                };
                for i in 0..m {
                    let st = role(&state, i);
                    if allow_new_triggers && st != TierRole::On {
                        let (tp, fp, d) =
                            (get(&indep_tp, i), get(&indep_fp, i), get(&delta_to_on, i));
                        if tp >= 3 && fp * FP_WEIGHT <= tp && d >= 3 {
                            consider(d, i, TierMove::Set(TierRole::On));
                        }
                    }
                    match st {
                        TierRole::Off if get(&delta_rm_off, i) >= 1 => {
                            consider(
                                get(&delta_rm_off, i),
                                i,
                                TierMove::Set(TierRole::Transparent),
                            );
                        }
                        TierRole::Transparent if get(&delta_to_off, i) >= 2 => {
                            consider(get(&delta_to_off, i), i, TierMove::Set(TierRole::Off));
                        }
                        _ => {}
                    }
                    let d = get(&delta_stop, i);
                    let min_gain = if is_stop.get(i).copied().unwrap_or(false) {
                        1
                    } else {
                        2
                    };
                    if d >= min_gain {
                        consider(d, i, TierMove::ToggleStop);
                    }
                }

                match best_move {
                    Some((_, i, TierMove::Set(r))) => {
                        if let Some(slot) = state.get_mut(i) {
                            *slot = r;
                        }
                    }
                    Some((_, i, TierMove::ToggleStop)) => {
                        if let Some(slot) = is_stop.get_mut(i) {
                            *slot = !*slot;
                        }
                    }
                    None => break,
                }
            }
        }

        // Prune redundant `stop` entries in one pass.
        let mut stop_delta = vec![0i64; m];
        for ex in &encoded {
            if let Some(nx) = ex.next
                && is_stopped(&is_stop, ex)
                && nearest(&ex.before, &state).is_some_and(|(_, _, r)| r == TierRole::On)
            {
                add(&mut stop_delta, nx, signed_w(ex));
            }
        }
        for (stop, &delta) in is_stop.iter_mut().zip(&stop_delta) {
            if *stop && delta >= 0 {
                *stop = false;
            }
        }

        // Recompute exact final accuracy and precision score after pruning.
        let (mut final_prec, mut final_acc) = (0i64, 0i64);
        for ex in &encoded {
            let pred = nearest(&ex.before, &state).is_some_and(|(_, _, r)| r == TierRole::On)
                && !is_stopped(&is_stop, ex);
            if pred {
                final_prec += signed_w(ex);
            }
            if pred == ex.positive {
                final_acc += ex.weight;
            }
        }

        if final_acc >= baseline + enough && final_prec > best_prec && final_prec >= enough {
            let (mut on, mut off, mut stop) = (Vec::new(), Vec::new(), Vec::new());
            for (i, &ch) in letters.iter().enumerate() {
                match role(&state, i) {
                    TierRole::On => on.push(ch),
                    TierRole::Off => off.push(ch),
                    TierRole::Transparent => {}
                }
                if is_stop.get(i).copied().unwrap_or(false) {
                    stop.push(ch);
                }
            }
            if !on.is_empty() {
                best_prec = final_prec;
                best_sets = Some([on, off, stop]);
            }
        }
    }

    best_sets
}

/// Whether a form built marked (at the stem's edge, and its copies) is
/// `form`.
fn same(built: &str, form: &str) -> bool {
    built
        .chars()
        .filter(|&c| !pattern::is_mark(c))
        .eq(form.chars())
}

/// The paradigms that still have words, and the assignment renumbered.
pub(crate) fn drop_empty<'s>(
    paradigms: Vec<Paradigm<'s>>,
    assignment: Vec<u16>,
) -> (Vec<Paradigm<'s>>, Vec<u16>) {
    let mut count: Vec<u32> = vec![0; paradigms.len()];
    for &a in &assignment {
        if let Some(n) = count.get_mut(usize::from(a)) {
            *n += 1;
        }
    }
    // Commonest first, as everywhere.
    let mut order: Vec<usize> = (0..paradigms.len())
        .filter(|&p| count.get(p).is_some_and(|&n| n > 0))
        .collect();
    order.sort_by(|&a, &b| count.get(b).cmp(&count.get(a)).then(a.cmp(&b)));
    let mut new_of: Vec<Option<u16>> = vec![None; paradigms.len()];
    for (new, &old) in order.iter().enumerate() {
        if let Some(slot) = new_of.get_mut(old) {
            *slot = u16::try_from(new).ok();
        }
    }
    let mut kept: Vec<Option<Paradigm<'s>>> = paradigms.into_iter().map(Some).collect();
    let paradigms = order
        .iter()
        .filter_map(|&old| {
            let mut p = kept.get_mut(old)?.take()?;
            p.words = count.get(old).copied().unwrap_or(0);
            p.name = Cow::Owned(p.name.into_owned());
            Some(p)
        })
        .collect();
    let assignment = assignment
        .into_iter()
        .map(|a| new_of.get(usize::from(a)).copied().flatten().unwrap_or(0))
        .collect();
    (paradigms, assignment)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_each_paradigm_then_fills_in_corpus_order() {
        let homes = [0, 0, 2, 0, 2, 3, 0, 2];
        assert_eq!(stratified(&homes, 4, 5), Some(vec![0, 1, 2, 3, 5]));
        // Cover all occupied paradigms even when the budget is smaller.
        assert_eq!(stratified(&homes, 4, 2), Some(vec![0, 2, 5]));
        assert_eq!(stratified(&homes, 4, homes.len()), None);
        assert_eq!(stratified(&[0, 2, 3], 4, 2), None);
    }

    fn sample_paradigm(
        name: &'static str,
        lemma: &'static str,
        table: &'static str,
    ) -> Paradigm<'static> {
        Paradigm {
            name: name.into(),
            words: 0,
            lemma: lemma.into(),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: table.into(),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        }
    }

    const SAMPLE_ORTHOGRAPHY: Orthography<'static> = Orthography {
        case: Some(&[]),
        vowels: "aeiouyäöаеиоуы",
        stress_marks: "",
        stressed: &[],
        implicit: "",
        dropped: "",
        mark_monosyllables: false,
        folded: &[],
        prosody: None,
        initial: "",
    };

    #[test]
    fn harmony_merges_and_renumbers_homes_outside_the_sample() {
        let paradigms = vec![
            sample_paradigm("front", "~", "~\t~ssä\t"),
            sample_paradigm("back", "~", "~\t~ssa\t"),
            sample_paradigm("other", "~x", "~x\t~longer\t"),
        ];
        let mut lexicon = Vec::new();
        for (i, a) in "ktpmsnhvlr".chars().enumerate() {
            for b in "ktpmsnhvlr".chars() {
                // Back vowels must decide more than half the sampled
                // forms at a distance; front words take the default.
                let front = ['ä', 'ö']
                    .into_iter()
                    .filter(|_| i < 2)
                    .map(|v| (v, 'ä', 0));
                let back = ['a', 'o', 'u'].into_iter().map(|v| (v, 'a', 1));
                for (v, suffix, p) in front.chain(back) {
                    let lemma = format!("{a}{v}{b}");
                    lexicon.push((lemma.clone(), format!("{lemma}ss{suffix}"), p));
                }
                if i == 0 {
                    lexicon.push((format!("{a}{b}x"), format!("{a}{b}longer"), 2));
                }
            }
        }
        // Only the unsampled tail writes a literal `A`, the first choice
        // for the harmony class if only discovery words are considered.
        lexicon.push(("Atak".into(), "Atakssa".into(), 1));
        let orthography = Orthography {
            case: None,
            ..SAMPLE_ORTHOGRAPHY
        };
        let words: Vec<_> = lexicon
            .iter()
            .map(|(lemma, form, _)| Word {
                letters: lemma,
                forms: vec![Some(lemma), Some(form)],
            })
            .collect();
        let homes: Vec<_> = lexicon.iter().map(|row| row.2).collect();
        assert!(
            !stratified(&homes, paradigms.len(), 170)
                .unwrap()
                .contains(&(words.len() - 1))
        );
        let (laws, program, paradigms, assigned) = learn_with_limit(
            &orthography,
            &words,
            paradigms,
            homes,
            &mut Default::default(),
            170,
        );
        assert!(
            laws.iter()
                .any(|law| matches!(law.change, Change::Harmony { .. }))
        );
        assert_eq!(paradigms.len(), 2);
        assert_eq!(paradigms[0].words, 341);
        assert_eq!(paradigms[1].words, 10);
        assert_eq!(assigned.len(), words.len());
        for ((word, &p), &(_, _, original)) in words.iter().zip(&assigned).zip(&lexicon) {
            assert_eq!(p, u16::from(original == 2));
            let r = reading(
                &orthography,
                &paradigms,
                usize::from(p),
                word,
                program.as_ref(),
            );
            assert_eq!(r.map(|r| r.right), Some(2), "{}", word.letters);
        }
    }

    #[test]
    fn final_laws_move_unsampled_words_but_keep_their_better_home() {
        let paradigms = vec![
            sample_paradigm("regular", "~", "~\t~ы\t~ыми\t~у\t"),
            sample_paradigm("velar", "~к", "~к\t~ки\t~кими\t~ке\t"),
        ];
        let mut lexicon = Vec::new();
        for i in 0..40 {
            for (stem, vowel, p) in [('л', 'ы', 0), ('к', 'и', 1)] {
                let lemma = format!("а{i}{stem}");
                lexicon.push((
                    lemma.clone(),
                    format!("{lemma}{vowel}"),
                    format!("{lemma}{vowel}ми"),
                    p,
                ));
            }
        }
        let mut words: Vec<_> = lexicon
            .iter()
            .map(|(lemma, plural, other, _)| Word {
                letters: lemma,
                forms: vec![Some(lemma), Some(plural), Some(other), None],
            })
            .collect();
        // Its third ending is not explained by the law; its own paradigm
        // must survive even if no sample word stays in it.
        words.push(Word {
            letters: "замок",
            forms: vec![
                Some("замок"),
                Some("замоки"),
                Some("замокими"),
                Some("замоке"),
            ],
        });
        // Both paradigms build its only known cell without any law.
        words.push(Word {
            letters: "брак",
            forms: vec![Some("брак"), None, None, None],
        });
        let homes: Vec<_> = lexicon.iter().map(|row| row.3).chain([1, 1]).collect();
        let selected = stratified(&homes, paradigms.len(), 40).unwrap();
        assert!([79, 80, 81].iter().all(|i| !selected.contains(i)));
        let (laws, program, paradigms, assigned) = learn_with_limit(
            &SAMPLE_ORTHOGRAPHY,
            &words,
            paradigms,
            homes,
            &mut Default::default(),
            40,
        );
        let program = program.expect("the velar spelling law");
        assert!(
            laws.iter()
                .all(|law| law.words > 0 && !law.examples.is_empty())
        );
        assert!(
            laws.iter()
                .flat_map(|law| &law.examples)
                .all(|w| words.iter().take(40).any(|sample| sample.letters == w))
        );
        assert_eq!(assigned.len(), words.len());
        assert!(
            assigned
                .iter()
                .take(80)
                .all(|&p| paradigms[usize::from(p)].lemma == "~")
        );
        for (&p, word) in assigned[80..].iter().zip(&words[80..]) {
            assert_eq!(paradigms[usize::from(p)].lemma, "~к", "{}", word.letters);
        }
        assert_eq!(paradigms[usize::from(assigned[80])].words, 2);
        let r = reading(
            &SAMPLE_ORTHOGRAPHY,
            &paradigms,
            0,
            &words[79],
            Some(&program),
        );
        assert_eq!(r.map(|r| r.right), Some(3));
    }

    #[test]
    fn unsampled_twins_need_alternation_before_the_final_laws() {
        let paradigms = vec![
            sample_paradigm("regular", "~", "~\t~n\t~t\t~na\t"),
            sample_paradigm("specific", "~toa", "~toa\t~doan\t~doat\t~doava\t"),
        ];
        let lexicon: Vec<_> = (0..80)
            .flat_map(|i| {
                [
                    (format!("s{i}o"), format!("s{i}o"), 0),
                    (format!("v{i}etoa"), format!("v{i}edoa"), 1),
                ]
            })
            .map(|(lemma, stem, home)| {
                let essive = format!("{lemma}na");
                (lemma, format!("{stem}n"), format!("{stem}t"), essive, home)
            })
            .collect();
        let mut words: Vec<_> = lexicon
            .iter()
            .map(|(lemma, genitive, plural, essive, _)| Word {
                letters: lemma,
                forms: vec![Some(lemma), Some(genitive), Some(plural), Some(essive)],
            })
            .collect();
        words.extend([
            Word {
                letters: "vetoa",
                forms: vec![Some("vetoa"), Some("vedoan"), Some("vedoat"), None],
            },
            // The extra mismatch is in the ending, so this word fails the
            // twin gate even if the law fixes its other mismatches.
            Word {
                letters: "petoa",
                forms: vec![
                    Some("petoa"),
                    Some("pedoan"),
                    Some("pedoat"),
                    Some("petoalla"),
                ],
            },
        ]);
        let homes: Vec<_> = lexicon.iter().map(|row| row.4).chain([1, 1]).collect();
        let selected = stratified(&homes, paradigms.len(), 100).unwrap();
        assert!([160, 161].iter().all(|i| !selected.contains(i)));
        let (laws, program, paradigms, assigned) = learn_with_limit(
            &SAMPLE_ORTHOGRAPHY,
            &words,
            paradigms,
            homes,
            &mut Default::default(),
            100,
        );
        let twin = usize::from(assigned[160]);
        assert!(
            paradigms[twin].lemma.ends_with(ALTERNATES),
            "laws: {laws:?}"
        );
        let home = usize::from(assigned[161]);
        assert_eq!(paradigms[home].lemma, "~toa");
        let score = |p, w, program| {
            reading(&SAMPLE_ORTHOGRAPHY, &paradigms, p, w, program)
                .unwrap()
                .right
        };
        assert_eq!(score(twin, &words[160], program.as_ref()), 3);
        assert!(score(twin, &words[161], None) < score(twin, &words[161], program.as_ref()));
        assert_eq!(
            score(twin, &words[161], program.as_ref()),
            score(home, &words[161], program.as_ref())
        );
    }

    #[test]
    fn unsampled_alternating_twin_needs_a_surviving_inner_law() {
        let paradigms = vec![
            sample_paradigm("regular", "~", "~\t~rn\t~rt\t~na\t~x\t"),
            sample_paradigm("specific", "~toa", "~toa\t~doarn\t~toart\t~doava\t~roax\t"),
        ];
        let lexicon: Vec<_> = (0..16)
            .map(|i| (format!("s{i}e"), format!("s{i}etn"), format!("s{i}ett")))
            .collect();
        let mut words: Vec<_> = lexicon
            .iter()
            .map(|(lemma, genitive, plural)| Word {
                letters: lemma,
                forms: vec![Some(lemma), Some(genitive), Some(plural), None, None],
            })
            .collect();
        words.extend([
            Word {
                letters: "tetoa",
                forms: vec![Some("tetoa"), Some("tedoarn"), Some("tetoart"), None, None],
            },
            Word {
                letters: "vetoa",
                forms: vec![
                    Some("vetoa"),
                    Some("vedoarn"),
                    Some("vetoart"),
                    Some("vetoana"),
                    Some("vetoax"),
                ],
            },
        ]);
        let mut homes = vec![0; lexicon.len()];
        homes.extend([1, 1]);
        let target = words.len() - 1;
        assert!(
            !stratified(&homes, paradigms.len(), target)
                .unwrap()
                .contains(&target)
        );
        // The sample suggests a twin, but its one alternation cannot
        // support an inner law. The edge law makes the target's home tie
        // the twin, which would otherwise win on generality.
        let (laws, _, paradigms, assigned) = learn_with_limit(
            &SAMPLE_ORTHOGRAPHY,
            &words,
            paradigms,
            homes,
            &mut Default::default(),
            target,
        );
        assert!(laws.iter().any(|l| matches!(l.change, Change::Edge { .. })));
        assert!(
            !laws
                .iter()
                .any(|l| matches!(l.change, Change::Inner { .. }))
        );
        assert_eq!(paradigms[usize::from(assigned[target])].lemma, "~toa");
        assert!(!paradigms.iter().any(|p| p.lemma.ends_with(ALTERNATES)));
    }

    #[test]
    fn a_copy_read_just_before_reads_past_the_build_s_marks() {
        // English `T` (`unpinning`): the stem's last letter is copied, though
        // the build writes the stem's end between them (`unpin+Ting`).
        let tier = vec!['d', 'g', 'm', 'n', 't'];
        let map = tier
            .iter()
            .map(|&c| ('T', Some(c), c))
            .chain([('T', None, 't')])
            .collect();
        let copy = Change::Harmony {
            tier,
            map,
            adjacent: true,
        };
        let program = compile(&[copy]).expect("a program");
        assert_eq!(program.apply("unpin+Ting"), "unpin+ning");
        assert_eq!(program.apply("foxproof+Ted"), "foxproof+ted");
    }

    #[test]
    fn finds_the_change_at_the_stem_edge() {
        let edge = |stem: &str, ending: &str, to: &str| Change::Edge {
            stem: vec![stem.to_string()],
            ending: ending.to_string(),
            to: to.to_string(),
            keep: false,
            earlier: Vec::new(),
            left: Vec::new(),
            right: Vec::new(),
        };
        // Greek contraction: ποιε + ομεν → ποιουμεν.
        assert!(edits("ποιε+ομεν", "ποιουμεν").contains(&edge("ε", "ο", "+ου")));
        // The Russian spelling rule: стрелк + ы → стрелки.
        assert!(edits("стрелк+ы", "стрелки").contains(&edge("к", "ы", "к+и")));
        // A copied letter changed: φιλη, its perfect built φεφιληκα, is
        // πεφιληκα.
        let plain = Change::Copy {
            letter: 'φ',
            to: 'π',
        };
        assert_eq!(
            copies("°φεφιλ+ηκα", "πεφιληκα"),
            std::slice::from_ref(&plain)
        );
        assert!(copies("°λελυ+κα", "λελυκα").is_empty());
        // The augment of a vowel-initial stem: ἐ + ἀγ is ἠγ.
        let front = |literal: &str, stem: &str, to: &str| Change::Front {
            literal: literal.to_string(),
            map: vec![(stem.to_string(), to.to_string())],
            plain: Vec::new(),
        };
        let augment = front("ἐ", "ἀ", "ἠ");
        assert!(fronts("ἐ‹ἀγ+ον", "ἠγον").contains(&augment));
        let perfect = front("%ε", "ἀ", "ἠ");
        assert!(fronts("°ἀε‹ἀρ+χα", "ἠρχα").contains(&perfect));
        let unbreathed = Change::Front {
            literal: "ἐ".into(),
            map: vec![("ἀ".into(), "ἠ".into())],
            plain: vec![("α".into(), "η".into()), ("ᾰ".into(), "η".into())],
        };
        let law = Law {
            change: perfect.clone(),
            words: 0,
            examples: Vec::new(),
            breaks: 0,
        };
        assert_eq!(law.to_string(), "%ε‹ἀ → ἠ");
        // The same change after several letters is one law on all of them.
        let mut support = HashMap::default();
        support.insert(edge("к", "ы", "к+и"), 3);
        support.insert(edge("г", "ы", "г+и"), 2);
        let class = classes(&support);
        let velar = Change::Edge {
            stem: vec!["к".into(), "г".into()],
            ending: "ы".into(),
            to: "+и".into(),
            keep: true,
            earlier: Vec::new(),
            left: Vec::new(),
            right: Vec::new(),
        };
        assert_eq!(class, [(velar.clone(), 5)]);
        // Contraction where a vowel comes earlier in the stem: not in `πλε`.
        let vowels: Vec<char> = "αεηιουω".chars().collect();
        let contract = edge("ε", "ο", "+ου").after(&vowels).expect("an edge law");
        // Context grown on each side: English `-es` after a hushing letter
        // only before `s` (`march+s`, not `march+ing`).
        let grown = Change::Edge {
            stem: vec!["h".into()],
            ending: String::new(),
            to: "h+e".into(),
            keep: false,
            earlier: Vec::new(),
            left: vec![vec!['c', 's']],
            right: vec![vec!['s']],
        };
        let law = |change: &Change| Law {
            change: change.clone(),
            words: 0,
            examples: Vec::new(),
            breaks: 0,
        };
        assert_eq!(law(&grown).to_string(), "h+ → h+e after [c|s] before s");
        for (change, built, after) in [
            (grown.clone(), "march+s", "march+es"),
            (grown.clone(), "march+ing", "march+ing"),
            (grown, "sigh+s", "sigh+s"),
            (velar, "книг+ы", "книг+и"),
            (edge("γ", "σ", "+ξ"), "λεγ+σω", "λε+ξω"),
            (contract.clone(), "φιλε+ομεν", "φιλ+ουμεν"),
            (contract, "πλε+ομεν", "πλε+ομεν"),
            (plain.clone(), "ἐ°φεφιλη+κη", "ἐπεφιλη+κη"),
            (plain, "°λελυ+κα", "°λελυ+κα"),
            (augment.clone(), "ἐ‹ἀγ+ον", "ἠγ+ον"),
            (augment, "ἐ‹λυ+ον", "ἐ‹λυ+ον"),
            (perfect.clone(), "°ἀε‹ἀρ+χα", "ἠρ+χα"),
            // The pluperfect's literal is another.
            (perfect, "ἐ°ἀε‹ἀρ+χειν", "ἐ°ἀε‹ἀρ+χειν"),
            // A stem written without its breathing, inside a compound.
            (unbreathed.clone(), "ἐ‹ᾰρχ+ον", "ηρχ+ον"),
            (unbreathed, "ἐ‹ἀρχ+ον", "ἠρχ+ον"),
        ] {
            let program = compile(std::slice::from_ref(&change)).expect("compiles");
            assert_eq!(program.apply(built), after, "{change:?} on {built}");
        }
    }

    #[test]
    fn learns_a_change_inside_alternating_stems() {
        // Finnish consonant gradation: `veto`, `vedon` (`taso`'s twin
        // builds `veto+nˇ`); a plain paradigm's builds have no such law.
        let found = inners("veto+nˇ", "vedon");
        let bare = Change::Inner {
            shifts: vec![(vec!['e'], "t".into(), "d".into())],
            after: Vec::new(),
        };
        assert_eq!(found, std::slice::from_ref(&bare));
        assert!(inners("veto+n", "vedon").is_empty());
        assert!(inners("paikk+anˇ", "paikan").contains(&Change::Inner {
            shifts: vec![(vec!['k'], "k".into(), String::new())],
            after: Vec::new(),
        }));
        // Where it gives forms (a closed syllable) and where it breaks them
        // (an open one, the illative's long vowel, a possessive `-mme`).
        let mut examples: Vec<(String, bool)> = Vec::new();
        for v in ['o', 'u', 'a'] {
            for (rest, weak) in [
                ("+n$", true),
                ("+ssa$", true),
                ("+lla$", true),
                ("+t$", true),
                ("+issa$", true),
                ("+$", false),
                ("+a$", false),
                ("+na$", false),
                ("+mme$", false),
                ("+nsa$", false),
                ("+", false),
            ] {
                let rest = if rest == "+" {
                    format!("+{v}n$")
                } else {
                    rest.to_string()
                };
                for _ in 0..3 {
                    examples.push((format!("{v}{rest}"), weak));
                }
            }
        }
        let seqs: Vec<(Vec<char>, bool)> = examples
            .iter()
            .map(|(e, y)| (e.chars().collect(), *y))
            .collect();
        let seqs: Vec<Place<'_>> = seqs
            .iter()
            .enumerate()
            .map(|(i, (e, y))| Place {
                after: e,
                gives: *y,
                word: i,
                cell: 0,
            })
            .collect();
        let mut after = Vec::new();
        let vowels: Vec<char> = "aeiouyäö".chars().collect();
        flatten(&decide(&seqs, 0, &vowels), &mut Vec::new(), &mut after);
        // With the geminate's shift, in one law: `kukka`, `kukan`.
        let law = Change::Inner {
            after,
            shifts: vec![
                (vec!['a', 'e', 'u'], "t".into(), "d".into()),
                (vec!['k'], "k".into(), String::new()),
            ],
        };
        let program = compile(std::slice::from_ref(&law)).expect("compiles");
        for (built, after) in [
            ("katu+nˇ", "kadun"),
            ("katu+issaˇ", "kaduissa"),
            ("katu+ˇ", "katu"),
            ("katu+unˇ", "katuun"),
            ("katu+mmeˇ", "katumme"),
            ("katu+nsaˇ", "katunsa"),
            ("katu+naˇ", "katuna"),
            // Not in an alternating stem, nor in the ending.
            ("katu+n", "katun"),
            ("ka+tunˇ", "katun"),
            ("kukka+nˇ", "kukan"),
            ("kukka+naˇ", "kukkana"),
        ] {
            let built_now = program.apply(built);
            assert_eq!(pattern::unmarked(&built_now).0, after, "{law:?} on {built}");
        }
    }

    #[test]
    fn laws_that_differ_only_in_the_stem_letter_are_one_law() {
        // Russian: `ы → и` after `к`, after `г`, …: one law. A law between
        // them of another ending doesn't stop that; one writing `ы` does.
        let edge = |stem: &str, ending: &str, to: &str| Law {
            change: Change::Edge {
                stem: vec![stem.to_string()],
                ending: ending.to_string(),
                to: to.to_string(),
                keep: true,
                earlier: Vec::new(),
                left: Vec::new(),
                right: Vec::new(),
            },
            words: 10,
            examples: vec![stem.to_string()],
            breaks: 0,
        };
        let stems = |law: &Law| match &law.change {
            Change::Edge { stem, .. } => stem.clone(),
            _ => Vec::new(),
        };
        let laws = [
            edge("к", "ы", "и"),
            edge("ц", "о", "е"),
            edge("г", "ы", "и"),
        ];
        let merged = merge(&laws);
        assert_eq!(merged.len(), 2);
        assert_eq!(stems(&merged[0]), vec!["к", "г"]);
        assert_eq!(merged[0].words, 20);
        let laws = [
            edge("к", "ы", "и"),
            edge("б", "и", "ы"),
            edge("г", "ы", "и"),
        ];
        assert_eq!(merge(&laws).len(), 3);
        // As the learner finds them, writing the stem letter again (`к+ы →
        // к+и`): one law all the same.
        let written = |stem: &str| Law {
            change: Change::Edge {
                stem: vec![stem.to_string()],
                ending: "ы".to_string(),
                to: format!("{stem}{BOUNDARY}и"),
                keep: false,
                earlier: Vec::new(),
                left: Vec::new(),
                right: Vec::new(),
            },
            ..edge(stem, "ы", "и")
        };
        let laws = [written("к"), edge("ц", "о", "е"), written("г")];
        assert_eq!(merge(&laws).len(), 2);
        // Nor does a law taken in already, between (`г` before `х`).
        let laws = [written("к"), written("г"), written("х")];
        assert_eq!(merge(&laws).len(), 1);
        // The laws stated are the laws run: merged only where the merged
        // laws compile.
        let laws = vec![edge("к", "ы", "и"), edge("г", "ы", "и")];
        let changes: Vec<Change> = laws.iter().map(|l| l.change.clone()).collect();
        let original = compile(&changes);
        assert_eq!(original.as_ref().map(|p| p.rules().len()), Some(2));
        let (kept, program) = merged_program(laws.clone(), original.clone(), |_| None);
        assert_eq!(kept.len(), 2);
        assert_eq!(program, original);
        let (merged, program) = merged_program(laws, None, compile);
        assert_eq!((merged.len(), program.is_some()), (1, true));
    }

    fn edge(stem: &[&str], ending: &str, to: &str, keep: bool) -> Change {
        Change::Edge {
            stem: stem.iter().map(|s| s.to_string()).collect(),
            ending: ending.into(),
            to: to.into(),
            keep,
            earlier: Vec::new(),
            left: Vec::new(),
            right: Vec::new(),
        }
    }

    /// A word per row of builds, read by paradigm 0 alone, and its forms.
    fn rows(builds: &[Vec<String>], forms: &[Vec<&str>]) -> Vec<Vec<Reading>> {
        let row = |(b, f): (&Vec<String>, &Vec<&str>)| {
            let right = b.iter().zip(f).filter(|(b, f)| same(b, f)).count();
            vec![Reading {
                paradigm: 0,
                builds: b.clone(),
                right,
            }]
        };
        builds.iter().zip(forms).map(row).collect()
    }

    fn with_twins(changes: &[Change], vowels: &[char]) -> Vec<(Change, u32)> {
        let twins = changes
            .iter()
            .flat_map(|c| [Some(c.clone()), c.after(vowels)]);
        twins.flatten().map(|c| (c, 9)).collect()
    }

    #[test]
    fn found_laws_and_twins_read_off_them_do_what_the_program_does() {
        let written: Vec<&str> = "φιλε+ομεν πλε+ομεν ἐ‹πλε+ον °πεπλε+ομεν °πλε+ο ε+ο πλο+ε+ο \
            κνιγ+ы книг+ы ἐ‹ἀγ+ον ἐ‹ᾰρχ+ον ἐ°φεφιλη+κη x.ε+ομεν πλε¦+ο at+s bt+s"
            .split_whitespace()
            .collect();
        let forms: Vec<String> = written.iter().map(|b| pattern::unmarked(b).0).collect();
        let forms: Vec<Vec<&str>> = forms.iter().map(|f| vec![f.as_str()]).collect();
        let changes = [
            edge(&["ε"], "ο", "+ου", false),
            edge(&["λε"], "", "λ+", false),
            edge(&["к", "г"], "ы", "+и", true),
            edge(&["."], "ο", "+", false),
            // It breaks `at+s` and `bt+s`; its twin only the first.
            edge(&["t"], "", "d+", false),
            Change::Front {
                literal: "ἐ".into(),
                map: vec![("ἀ".into(), "ἠ".into())],
                plain: vec![("ᾰ".into(), "η".into())],
            },
        ];
        let vowels: Vec<char> = "αεηιουωᾰἀἐa".chars().collect();
        let candidates = with_twins(&changes, &vowels);
        let assignment = vec![0; forms.len()];
        for wide in [false, true] {
            // Then each build moved (`ε+` to `η+`), listed where it was too.
            let mut index = Index::default();
            let mut builds: Vec<Vec<String>> =
                written.iter().map(|b| vec![b.to_string()]).collect();
            for (id, b) in written.iter().enumerate().filter(|_| wide) {
                index.add(id as u32, b);
                builds[id][0] = b.replace("ε+", "η+");
            }
            for (id, b) in builds.iter().enumerate() {
                index.add(id as u32, &b[0]);
            }
            let readings = rows(&builds, &forms);
            let (numbered, index) = (&Numbered::new(&readings), &index);
            let found = Found { numbered, index };
            let tried =
                |c: &Change| try_law(c, &found, &readings, &forms, &assignment, false, wide);
            let mut spliced = 0;
            for (change, _) in &candidates {
                // What the index finds is what a scan finds, spliced as the
                // program makes it.
                let program = compile(std::slice::from_ref(change));
                let made = |b: &str| program.as_ref().map(|p| p.apply(b));
                let scan: Vec<(At, String)> = (builds.iter().enumerate())
                    .filter(|(_, b)| change.applies(&b[0]))
                    .filter_map(|(w, b)| Some(((w, 0, 0), made(&b[0])?)))
                    .filter(|(a, after)| *after != builds[a.0][0])
                    .collect();
                for b in builds.iter().filter(|_| literal_edge(change)) {
                    let to = splice(change, &b[0]);
                    spliced += usize::from(to.as_ref() != Some(&b[0]));
                    assert!(to.is_none_or(|s| Some(s) == made(&b[0])));
                }
                let t = tried(change);
                assert_eq!(t.as_ref().map(|t| t.changes.clone()), program.map(|_| scan));
            }
            // A twin read off the law it is a twin of, but where a vowel is
            // a letter the notation reads otherwise (`[\|a]` is one: `|a`).
            let (mut derived, mut broken) = (0, 0);
            for (vowels, reads) in [(&vowels[..], true), (&['\\', 'a'][..], false)] {
                for change in &changes {
                    let (Some(twin), Some(t)) = (change.after(vowels), tried(change)) else {
                        continue;
                    };
                    let read = earlier(change, &twin, vowels, &readings, t);
                    assert_eq!(read.is_some(), reads && literal_edge(change), "{change:?}");
                    let Some(read) = read else {
                        continue;
                    };
                    let t = tried(&twin).expect("a twin read off its law compiles");
                    let all = |t: Tried| (t.changes, t.fixed, t.broken);
                    broken += usize::from(!read.broken.is_empty());
                    assert_eq!(all(read), all(t), "{twin:?}");
                    derived += 1;
                }
            }
            assert!(derived >= 3 && broken >= 1 && spliced >= 4);
        }
        let windows = [window("ab+cde"), window("é+"), window("xyz")];
        assert_eq!(windows, [("ab", "cd"), ("é", ""), ("", "xy")]);
    }

    #[test]
    fn laws_tried_a_batch_at_a_time_are_those_tried_one_at_a_time() {
        // `-at`, `-ik` stems take `-e-` before an ending; then `at+ → at+e`
        // would give it twice: not kept, as it would have been before.
        let stems = "bat cat dat fat gat hat bik cik dik fik gik hik".split(' ');
        let words: Vec<Vec<String>> = (stems.clone())
            .map(|s| ["+s", "+n", "es", "en"].map(|e| format!("{s}{e}")).to_vec())
            .collect();
        let builds: Vec<Vec<String>> = words.iter().map(|w| w[..2].to_vec()).collect();
        let forms: Vec<Vec<&str>> = words.iter().map(|w| vec![&w[2][..], &w[3]]).collect();
        let edge = |stem: &str, to: &str| edge(&[stem], "", to, false);
        let changes = [
            edge("t", "t+e"),
            edge("x", "x+u"),
            edge("k", "k+e"),
            edge("at", "at+e"),
            edge("t", "d+"),
        ];
        let vowels = vec!['a', 'e', 'i'];
        let candidates = with_twins(&changes, &vowels);
        let held: Vec<bool> = stems.map(held_out).collect();
        let cells = vec![vec![0, 1]; 12];
        let halves = Halves {
            held: &held,
            vowels: &vowels,
            cells: &cells,
        };
        let run = |batch: usize| {
            let (rank, readings) = (|p| (0, p), rows(&builds, &forms));
            let (laws, moved) = greedy(
                &candidates,
                readings,
                &forms,
                &cells,
                vec![0; 12],
                &rank,
                &halves,
                batch,
            );
            let laws: Vec<(Change, Vec<usize>, usize)> =
                laws.into_iter().map(|(l, w, n)| (l.change, w, n)).collect();
            (laws, moved)
        };
        let (one, many) = (run(1), run(BATCH));
        let kept: Vec<(&Change, usize)> = one.0.iter().map(|l| (&l.0, l.1.len())).collect();
        assert_eq!(kept, [(&changes[0], 6), (&changes[2], 6)]);
        assert_eq!(one, many);
    }

    #[test]
    fn a_law_tried_quickly_is_the_law_tried_in_full() {
        // `t+ → d+` gives both forms of `n` words and breaks both of ten
        // others: never kept, quick-tried from `MIN_WORDS_CLEAN` words on (as
        // a plain edge change), and grown later from `MIN_WORDS` words on.
        let law = edge(&["t"], "", "d+", false);
        for n in [MIN_WORDS_CLEAN - 1, MIN_WORDS_CLEAN, MIN_WORDS] {
            let stems = (b'a'..)
                .take(n + 10)
                .map(|c| format!("p{}t", char::from(c)));
            let builds: Vec<Vec<String>> = (stems.clone())
                .map(|s| vec![format!("{s}+a"), format!("{s}+o")])
                .collect();
            let words: Vec<Vec<String>> = (stems.enumerate())
                .map(|(i, s)| {
                    let s = if i < n { s.replace('t', "d") } else { s };
                    vec![format!("{s}a"), format!("{s}o")]
                })
                .collect();
            let forms: Vec<Vec<&str>> = (words.iter())
                .map(|w| w.iter().map(String::as_str).collect())
                .collect();
            let readings = rows(&builds, &forms);
            let mut index = Index::default();
            for (id, b) in builds.iter().flatten().enumerate() {
                index.add(id as u32, b);
            }
            let numbered = Numbered::new(&readings);
            let found = || Found {
                numbered: &numbered,
                index: &index,
            };
            let (assignment, held) = (vec![0; builds.len()], vec![false; builds.len()]);
            let cells = vec![vec![0, 1]; builds.len()];
            let tried =
                |quick| try_law(&law, &found(), &readings, &forms, &assignment, quick, false);
            let full = tried(false).expect("compiles");
            assert!(!full.kept(&cells, &held, true));
            assert_eq!(full.growable(&cells), n >= MIN_WORDS);
            let all = |t: Tried| (t.changes, t.fixed, t.broken);
            let quick = tried(true);
            assert_eq!(quick.is_some(), n >= MIN_WORDS_CLEAN);
            if let Some(quick) = quick {
                assert_eq!(all(quick), all(full));
            }
            let candidates = [(law.clone(), 9)];
            let halves = Halves {
                held: &held,
                vowels: &[],
                cells: &cells,
            };
            let board = Board {
                candidates: &candidates,
                readings: &readings,
                forms: &forms,
                cells_of: &cells,
                assignment: &assignment,
                found: found(),
                laws: &[],
                halves: &halves,
                growing: false,
                wide: false,
            };
            let verdict = board.decide(0, None);
            assert!(verdict.kept.is_none());
            assert_eq!(verdict.later, n >= MIN_WORDS, "{n} words");
        }
    }

    #[test]
    fn laws_run_alone_in_turn_are_their_program() {
        let tier = vec!['d', 'n', 't'];
        let map = tier
            .iter()
            .map(|&c| ('T', Some(c), c))
            .chain([('T', None, 't')])
            .collect();
        let harmony = Change::Harmony {
            tier,
            map,
            adjacent: true,
        };
        let edge = |(a, b, c)| edge(&[a], b, c, false);
        let [contract, xi, ending, bad] = [
            ("ε", "ο", "+ου"),
            ("γ", "σ", "+ξ"),
            ("ου", "", "ο+"),
            ("{", "ο", "+"),
        ]
        .map(edge);
        let laws = [contract, harmony, xi, ending];
        let singles: Vec<Option<Program<'static>>> = laws
            .iter()
            .map(|c| compile(std::slice::from_ref(c)))
            .collect();
        let names: Vec<usize> = (0..laws.len()).collect();
        let program = compile(&laws).expect("compiles");
        let each = alone(Some(&program), &names, &singles).expect("its laws alone");
        for built in "φιλε+ομεν λεγ+σω unpin+Ting ποιε+ο x".split(' ') {
            let mut fired = Vec::new();
            assert_eq!(
                in_turn(&each, &names, built, &mut fired),
                program.apply(built)
            );
            // Without the laws that didn't change it, it is as it was.
            let less: Vec<Change> = fired.iter().map(|&n| laws[n].clone()).collect();
            let fewer = compile(&less).map_or(built.to_string(), |p| p.apply(built));
            assert_eq!(fewer, program.apply(built), "{built} by {fired:?}");
        }
        // A law that doesn't compile: the program is none, and runs as none.
        assert!(compile(std::slice::from_ref(&bad)).is_none());
        let all: Vec<Change> = laws.iter().cloned().chain([bad]).collect();
        assert!(compile(&all).is_none() && alone(None, &[0, 1, 2, 3, 4], &singles).is_none());
        assert_eq!(alone(None, &[], &singles).map(|e| e.len()), Some(0));
    }

    #[test]
    fn seeded_tier_learns_blocked_long_distance_rule() {
        // Sanskrit-nati-like tier rule: `r` triggers change across transparent
        // vowels/labials (`a, e, v, k, p`) unless a coronal (`t, d, l, s, n`)
        // intervenes or stop char `x` follows. Blocked negative examples
        // outnumber unblocked positives so bottom-up stalls at step 0.
        let mut examples: HashMap<Example, u32> = HashMap::default();
        // Positive examples (12 total): `r` followed by transparent chars, next != 'x'.
        for (before_fwd, next) in [
            ("rava", Some('a')),
            ("raka", Some('a')),
            ("rapa", Some('e')),
            ("reka", Some('i')),
            ("rave", Some('a')),
            ("rape", Some('i')),
        ] {
            let before: Vec<char> = before_fwd.chars().rev().collect();
            examples.insert((before, next, true), 2);
        }
        // Negative examples with `r` (18 total — more than positives!): blocked
        // by coronals `t, d, l, s, n` or stopped by following `'x'`.
        for (before_fwd, next) in [
            ("rata", Some('a')),
            ("rada", Some('a')),
            ("rala", Some('e')),
            ("rasa", Some('i')),
            ("rana", Some('a')),
            ("rava", Some('x')),
            ("raka", Some('x')),
            ("rapa", Some('x')),
            ("reka", Some('x')),
        ] {
            let before: Vec<char> = before_fwd.chars().rev().collect();
            examples.insert((before, next, false), 2);
        }
        // Negative examples without `r`.
        for before_fwd in ["kava", "paka", "tava", "sapa"] {
            let before: Vec<char> = before_fwd.chars().rev().collect();
            examples.insert((before, Some('a'), false), 3);
        }
        let [on, off, stop] = tier(&examples).expect("seeded tier finds blocked rule");
        assert!(on.contains(&'r'), "on={on:?}");
        for blocker in ['t', 'd', 'l', 's', 'n'] {
            assert!(
                off.contains(&blocker),
                "missing blocker {blocker} in {off:?}"
            );
        }
        for transp in ['a', 'e', 'v', 'k', 'p'] {
            assert!(
                !off.contains(&transp),
                "transparent {transp} wrongly in {off:?}"
            );
        }
        // Next-only characters (`i`, `x`) must not leak into `off`.
        assert!(!off.contains(&'x'), "next-only 'x' in {off:?}");
        assert!(!off.contains(&'i'), "next-only 'i' in {off:?}");
        assert!(stop.contains(&'x'), "stop={stop:?}");
    }

    #[test]
    fn tiers_ignores_held_out_words() {
        // Varying held-out words must not change discovered candidates or
        // their support counts.
        let mk = |stem: &str, form: &'static str| {
            (
                vec![Reading {
                    paradigm: 0,
                    builds: vec![format!("{stem}+an")],
                    right: 0,
                }],
                vec![form],
            )
        };
        let mut readings = Vec::new();
        let mut forms = Vec::new();
        let mut held = Vec::new();
        // 6 training words with `r` triggering `n -> q` (`ran -> raq`).
        for (s, f) in [
            ("rak", "rakaq"),
            ("rap", "rapaq"),
            ("rav", "ravaq"),
            ("ram", "ramaq"),
            ("rek", "rekaq"),
            ("rep", "repaq"),
        ] {
            let (r, fs) = mk(s, f);
            readings.push(r);
            forms.push(fs);
            held.push(false);
        }
        // 6 training negative words without `r`.
        for (s, f) in [
            ("kak", "kakan"),
            ("pap", "papan"),
            ("vav", "vavan"),
            ("mam", "maman"),
            ("kek", "kekan"),
            ("pep", "pepan"),
        ] {
            let (r, fs) = mk(s, f);
            readings.push(r);
            forms.push(fs);
            held.push(false);
        }
        // Held-out words: first run keeps `n`, second run changes `n -> q`.
        let mut readings2 = readings.clone();
        let mut forms2 = forms.clone();
        let mut held2 = held.clone();
        for (s, f1, f2) in [
            ("rab", "raban", "rabaq"),
            ("rad", "radan", "radaq"),
            ("rag", "ragan", "ragaq"),
        ] {
            let (r1, fs1) = mk(s, f1);
            readings.push(r1);
            forms.push(fs1);
            held.push(true);
            let (r2, fs2) = mk(s, f2);
            readings2.push(r2);
            forms2.push(fs2);
            held2.push(true);
        }
        let a = tiers(&readings, &forms, &held);
        let b = tiers(&readings2, &forms2, &held2);
        assert!(!a.is_empty());
        assert_eq!(a, b);
    }

    #[test]
    fn clean_plain_edge_law_kept_below_min_words() {
        let plain = edge(&["c"], "a", "+ça", false);
        assert!(plain.plain_edge());
        assert!(!plain.after(&['a']).expect("twin").plain_edge());
        assert!(
            !Change::Edge {
                stem: vec!["c".into()],
                ending: "a".into(),
                to: "+ça".into(),
                keep: false,
                earlier: Vec::new(),
                left: vec![vec!['n']],
                right: Vec::new(),
            }
            .plain_edge()
        );
        assert!(
            !Change::Inner {
                shifts: Vec::new(),
                after: Vec::new(),
            }
            .plain_edge()
        );

        let mk_tried = |words: usize, forms_per_word: usize, breaks: usize| {
            let mut fixed = Vec::new();
            for w in 0..words {
                for k in 0..forms_per_word {
                    fixed.push((w, 0, k));
                }
            }
            let broken = (0..breaks).map(|i| (words + i, 0, 0)).collect();
            let cells: Vec<Vec<usize>> = (0..words + breaks)
                .map(|w| {
                    if forms_per_word == 1 {
                        vec![w % MIN_CELLS]
                    } else {
                        (0..forms_per_word).collect()
                    }
                })
                .collect();
            (
                Tried {
                    changes: Vec::new(),
                    fixed,
                    broken,
                },
                cells,
            )
        };

        // 4 words x 2 cells = 8 forms (>= MIN_FORMS_CLEAN), 0 breaks, 1 held-out word.
        let (clean, cells) = mk_tried(MIN_WORDS_CLEAN, 2, 0);
        let held = vec![false, false, false, true];
        let no_held = vec![false; MIN_WORDS_CLEAN];
        let all_held = vec![true; MIN_WORDS_CLEAN];
        assert!(clean.kept(&cells, &held, true));
        // Rejected without support from both halves (including a short `held` slice).
        assert!(!clean.kept(&cells, &no_held, true));
        assert!(!clean.kept(&cells, &all_held, true));
        assert!(!clean.kept(&cells, &[true], true));
        // Rejected when not a plain edge change (e.g. Inner or context-grown Edge).
        assert!(!clean.kept(&cells, &held, false));
        // Rejected with even 1 break below MIN_WORDS.
        let (noisy, noisy_cells) = mk_tried(MIN_WORDS_CLEAN, 2, 1);
        assert!(!noisy.kept(&noisy_cells, &[false, false, false, true, false], true));
        // Rejected below MIN_FORMS_CLEAN forms (4 words x 1 form = 4 < 6).
        let (sparse, sparse_cells) = mk_tried(MIN_WORDS_CLEAN, 1, 0);
        assert!(!sparse.kept(&sparse_cells, &held, true));
    }

    #[test]
    fn learn_at_seams_requires_clean_distinct_lemma_support() {
        let clean = [
            ("kat", "kat", "da", "kada"),
            ("bat", "bat", "da", "bada"),
            ("mat", "mat", "da", "mada"),
            ("sat", "sat", "da", "sada"),
            ("kal", "kal", "da", "kalda"),
        ];
        let learned = learn_at_seams(&clean);
        assert_eq!(learned.len(), 1);
        let program = compile(&learned).expect("compile seam law");
        for &(_, stem, ending, gold) in &clean {
            let built = program.apply(&format!("{stem}{BOUNDARY}{ending}"));
            assert!(same(&built, gold), "{stem}+{ending} -> {built} != {gold}");
        }

        // Only 2 distinct lemmas (even across 4 rows) must not qualify.
        let too_few_lemmas = [
            ("kat", "kat", "da", "kada"),
            ("kat", "kat", "de", "kade"),
            ("bat", "bat", "da", "bada"),
            ("bat", "bat", "de", "bade"),
        ];
        assert!(learn_at_seams(&too_few_lemmas).is_empty());

        // Even 1 broken attested form rejects the seam law.
        let broken = [
            ("kat", "kat", "da", "kada"),
            ("bat", "bat", "da", "bada"),
            ("mat", "mat", "da", "mada"),
            ("sat", "sat", "da", "sada"),
            ("nat", "nat", "da", "natda"),
        ];
        assert!(learn_at_seams(&broken).is_empty());

        // Pairs containing reserved pattern marks are skipped so discovery
        // cannot claim fixes that `join_stem_ending` refuses to run laws on.
        let mark_bearing = [
            ("k°at", "k°at", "da", "kada"),
            ("b°at", "b°at", "da", "bada"),
            ("m°at", "m°at", "da", "mada"),
            ("s°at", "s°at", "da", "sada"),
        ];
        assert!(learn_at_seams(&mark_bearing).is_empty());
    }

    #[test]
    fn copy_pooled_front_laws_pool_across_initials_and_reject_one_word_overrides() {
        let mut support = HashMap::default();
        for (built, want, words) in [
            ("°ἀε‹ἀρ+χα", "ἠρχα", 5u32),
            ("°ὀε‹ὀρ+χα", "ὠρχα", 3),
            ("°σε‹στενω+κα", "ἐστενωκα", 4),
            ("°ὁε‹ὁμο+κα", "ὡμοκα", 4),
            // 1-word irregular 2-char override must not override `ὁ → ὡ`.
            ("°ὁε‹ὁρα+κα", "ἑωρακα", 1),
        ] {
            for change in fronts(built, want) {
                *support.entry(change).or_default() += words;
            }
        }
        let laws = pooled(&mut support);
        assert_eq!(laws.len(), 1, "all %ε‹ builds must pool into one law");
        let (law, _) = &laws[0];
        let Change::Front { literal, map, .. } = law else {
            panic!("expected Front law");
        };
        assert_eq!(literal, "%ε");
        assert!(map.contains(&("ἀ".into(), "ἠ".into())));
        assert!(map.contains(&("ὀ".into(), "ὠ".into())));
        assert!(map.contains(&("στ".into(), "ἐστ".into())));
        assert!(map.contains(&("ὁ".into(), "ὡ".into())));
        assert!(
            !map.iter().any(|(f, _)| f == "ὁρ"),
            "1-word 2-char override should be excluded from pooled map: {map:?}"
        );
        // After dropping `σ → ἐσ` (which would break σ+vowel stems), `στ → ἐστ`
        // stays active in the compiled program and rewrites all pooled initials.
        let pruned = Change::Front {
            literal: literal.clone(),
            map: map.iter().filter(|(f, _)| f != "σ").cloned().collect(),
            plain: Vec::new(),
        };
        let program = compile(&[pruned]).expect("compile pooled %ε law");
        assert_eq!(program.apply("°ἀε‹ἀρ+χα"), "ἠρ+χα");
        assert_eq!(program.apply("°ὀε‹ὀρ+χα"), "ὠρ+χα");
        assert_eq!(program.apply("°σε‹στενω+κα"), "ἐστενω+κα");
        assert_eq!(program.apply("°ὁε‹ὁρι+κα"), "ὡρι+κα");
        // Pluperfect has a different literal (`ἐ%ε`) and must not match.
        assert_eq!(program.apply("ἐ°ἀε‹ἀρ+χειν"), "ἐ°ἀε‹ἀρ+χειν");
    }

    #[test]
    fn front_matches_checks_copy_marker_and_literal_shape() {
        assert!(front_matches("°ἀε", "%ε"));
        assert!(front_matches("°σε", "%ε"));
        assert!(front_matches("ἐ°ἀε", "ἐ%ε"));
        assert!(front_matches("ἐ", "ἐ"));
        assert!(!front_matches("°", "%"));
        assert!(!front_matches("αε", "%ε"));
        assert!(!front_matches("ἐ°ἀε", "%ε"));
        assert!(!front_matches("°ἀε", "ἐ%ε"));
    }

    #[test]
    fn pooled_keeps_two_word_overrides_and_unshadowed_one_word_digraphs() {
        let mut support = HashMap::default();
        for (built, want, words) in [
            ("°ὁε‹ὁμο+κα", "ὡμοκα", 4u32),
            // 1-word override of existing 1-char `ὁ → ὡ`: dropped.
            ("°ὁε‹ὁρα+κα", "ἑωρακα", 1),
            // 2-word override of existing 1-char `ὁ → ὡ`: kept (`< 2`, not `<= 2`).
            ("°ὁε‹ὁπλ+κα", "ἑωπλκα", 2),
            // 1-word `α → η` (from `αὐλ`) is not a general rule, so 1-word `αἰ → ᾐ`
            // survives alongside it (as in `the_augment_is_one_law_whatever_vowel_it_meets`).
            ("°αε‹αὐλ+ηκα", "ηὐληκα", 1),
            ("°αε‹αἰτ+ηκα", "ᾐτηκα", 1),
        ] {
            for change in fronts(built, want) {
                *support.entry(change).or_default() += words;
            }
        }
        let laws = pooled(&mut support);
        assert_eq!(laws.len(), 1);
        let Change::Front { map, .. } = &laws[0].0 else {
            panic!("expected Front law");
        };
        assert!(!map.iter().any(|(f, _)| f == "ὁρ"), "{map:?}");
        assert!(map.contains(&("ὁπ".into(), "ἑωπ".into())), "{map:?}");
        assert!(map.contains(&("αἰ".into(), "ᾐ".into())), "{map:?}");
    }

    #[test]
    fn sifted_defers_implied_pruning_so_cluster_survives_when_single_letter_drops() {
        // An unpruned pooled Front map where `στ → ἐστ` is initially implied by
        // `σ → ἐσ`. When `σ → ἐσ` breaks σ+vowel stems and is dropped by
        // `sifted`, `στ → ἐστ` must activate and survive alongside `ἀ → ἠ`.
        let entries = [
            ("°σε‹στενω+κα", "ἐστενωκα", false),
            ("°σε‹στελλ+κα", "ἐστελλκα", true),
            ("°σε‹στρεφ+κα", "ἐστρεφκα", false),
            ("°σε‹στιζ+κα", "ἐστιζκα", true),
            ("°σε‹σωζ+κα", "σεσωζκα", false),
            ("°σε‹σημ+κα", "σεσημκα", true),
            ("°σε‹σαλ+κα", "σεσαλκα", false),
            ("°σε‹σιγ+κα", "σεσιγκα", true),
            ("°ἀε‹ἀρχ+κα", "ἠρχκα", false),
            ("°ἀε‹ἀγ+κα", "ἠγκα", true),
        ];
        let builds: Vec<Vec<String>> = entries.iter().map(|(b, _, _)| vec![(*b).into()]).collect();
        let forms: Vec<Vec<&str>> = entries.iter().map(|(_, f, _)| vec![*f]).collect();
        let held: Vec<bool> = entries.iter().map(|(_, _, h)| *h).collect();
        let assignment = vec![0u16; entries.len()];
        let readings = rows(&builds, &forms);
        let mut index = Index::default();
        for (id, (b, _, _)) in entries.iter().enumerate() {
            index.add(id as u32, b);
        }
        let numbered = Numbered::new(&readings);
        let found = Found {
            numbered: &numbered,
            index: &index,
        };
        let change = Change::Front {
            literal: "%ε".into(),
            map: vec![
                ("ἀ".into(), "ἠ".into()),
                ("σ".into(), "ἐσ".into()),
                ("στ".into(), "ἐστ".into()),
            ],
            plain: Vec::new(),
        };
        let kept = sifted(change, &found, &readings, &forms, &assignment, &held, false)
            .expect("sifted law must survive");
        let Change::Front { map, .. } = kept else {
            panic!("expected Front law");
        };
        assert!(
            !map.iter().any(|(f, _)| f == "σ"),
            "breaking `σ → ἐσ` must be dropped: {map:?}"
        );
        assert!(
            map.contains(&("στ".into(), "ἐστ".into())),
            "cluster `στ → ἐστ` must survive after `σ → ἐσ` drops: {map:?}"
        );
        assert!(map.contains(&("ἀ".into(), "ἠ".into())), "{map:?}");
    }

    #[test]
    fn fronts_with_skips_diphthong_half_and_pooled_drops_shadowed_bare_identity() {
        let greek = Orthography {
            vowels: "αεηιουωἀἁἐἑἠἡἰἱὀὁὐὑὠὡ",
            initial: "\u{313}\u{314}",
            ..Orthography::default()
        };
        // `εὐχ+ον` has its breathing on the 2nd vowel (`ὐ`): `m == 1` must be
        // skipped so `εὐ → εὐ` does not pollute 1-char bare `ε → ε`.
        let changes = fronts_with("ἐ‹εὐχ+ον", "εὐχον", &greek);
        assert!(
            changes.iter().any(|c| matches!(
                c,
                Change::Front { map, .. } if map == &[("εὐ".into(), "εὐ".into())]
            )),
            "expected 2-char diphthong rule: {changes:?}"
        );
        assert!(
            !changes.iter().any(|c| matches!(
                c,
                Change::Front { map, .. } if map.iter().any(|(f, _)| f == "ε")
            )),
            "diphthong-half `ε` must not be emitted: {changes:?}"
        );
        // A non-vowel followed by a marked vowel (`κἀλ+ον`) is NOT a diphthong:
        // `m == 1` must NOT be skipped.
        let consonant_marked = fronts_with("ἐ‹κἀλ+ον", "κἀλον", &greek);
        assert!(
            consonant_marked.iter().any(|c| matches!(
                c,
                Change::Front { map, .. } if map == &[("κ".into(), "κ".into())]
            )),
            "non-vowel followed by marked char must still emit 1-char rule: {consonant_marked:?}"
        );
        // A 1-word bare identity `ο → ο` must be dropped when general `ὀ → ὠ`
        // (>= 2 words) exists, allowing `plain()` to derive `ο → ω`, while a
        // marked 1-word identity `ὁ → ὁ` MUST be kept.
        let mut support = HashMap::default();
        for (built, want, words) in [
            ("°ὀε‹ὀρ+χα", "ὠρχα", 5u32),
            ("°οε‹οικ+ηκα", "οικηκα", 1),
            ("°ὁε‹ὁρ+χα", "ὁρχα", 1),
        ] {
            for c in fronts_with(built, want, &greek) {
                *support.entry(c).or_default() += words;
            }
        }
        let laws = pooled(&mut support);
        let Change::Front { map, .. } = &laws[0].0 else {
            panic!("expected Front law");
        };
        assert!(map.contains(&("ὀ".into(), "ὠ".into())), "{map:?}");
        assert!(
            map.contains(&("ὁ".into(), "ὁ".into())),
            "marked 1-word identity `ὁ → ὁ` must be kept: {map:?}"
        );
        assert!(
            !map.iter().any(|(f, t)| f == "ο" && t == "ο"),
            "1-word bare identity `ο → ο` must not shadow `ὀ → ὠ`: {map:?}"
        );
    }
}
