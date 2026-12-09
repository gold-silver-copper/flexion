//! Lossless script-evidence token codecs at the `sig23` input/output boundary.
//!
//! Abugida scripts such as Ethiopic fuse consonant onset and vowel order into a
//! single Unicode scalar (`U+1200..=U+1357`), hiding shared stems and suffixes
//! from character-level aligners. Splitting assigned grid syllables into
//! `(base_consonant, vowel_order)` tokens exposes consonant roots and vowel
//! endings to the existing learner with an exact inverse (`decode(encode(s)) ==
//! Some(nfc(s))`).

use super::{Row, nfc};

const ETHIOPIC_START: u32 = 0x1200;
const ETHIOPIC_ROWS: usize = 43;

/// Per-8-codepoint-row bitmask of assigned `ETHIOPIC SYLLABLE` codepoints in
/// `U+1200..=U+1357` (323 syllables). Unassigned holes and `U+1358..=U+137F`
/// (special `RYA/MYA/FYA`, combining marks, punctuation, numerals) are outside
/// the mask so they never alias valid `(base, order)` pairs.
const ETHIOPIC_ROW_MASK: [u8; ETHIOPIC_ROWS] = [
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x3D, 0x7F, 0x3D, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0x3D, 0xFF, 0xFF, 0xFF, 0xFF, 0x3D, 0x7F, 0x3D, 0xFF, 0x7F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0x3D, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
];

/// Eight alphabetic (`General_Category = Lo`), caseless, NFC-stable vowel-order
/// tokens (`U+10600..=U+10607`, Linear A signs) disjoint from modern scripts
/// and all `flexion` / `sound-law` pattern metacharacters.
const VOWEL_TOK: [char; 8] = [
    '\u{10600}',
    '\u{10601}',
    '\u{10602}',
    '\u{10603}',
    '\u{10604}',
    '\u{10605}',
    '\u{10606}',
    '\u{10607}',
];

/// Alphabetic (`General_Category = Lo`), caseless, NFC-stable inherent-`a`
/// token (`U+10608`, Linear A sign) for Devanagari abugida encoding.
const DEVA_INHERENT_A: char = '\u{10608}';
const DEVA_NUKTA: char = '\u{093C}';
const DEVA_VIRAMA: char = '\u{094D}';
const ZWJ: char = '\u{200D}';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Codec {
    Identity,
    Ethiopic,
    Devanagari,
}

fn is_deva_consonant(c: char) -> bool {
    ('\u{0915}'..='\u{0939}').contains(&c)
        || ('\u{0958}'..='\u{095F}').contains(&c)
        || ('\u{0978}'..='\u{097F}').contains(&c)
}

const DEVA_PRISHTHAMATRA: char = '\u{094E}';

fn is_deva_matra(c: char) -> bool {
    ('\u{093E}'..='\u{094C}').contains(&c)
        || ('\u{0955}'..='\u{0957}').contains(&c)
        || matches!(
            c,
            '\u{093A}'
                | '\u{093B}'
                | '\u{094E}'
                | '\u{094F}'
                | '\u{0962}'
                | '\u{0963}'
                | '\u{A8FF}'
        )
}

fn is_deva_post_sign(c: char) -> bool {
    ('\u{0900}'..='\u{0903}').contains(&c)
        || ('\u{0951}'..='\u{0954}').contains(&c)
        || ('\u{A8E0}'..='\u{A8F1}').contains(&c)
        || ('\u{11366}'..='\u{1136C}').contains(&c)
        || ('\u{11370}'..='\u{11374}').contains(&c)
        || matches!(c, '\u{20F0}' | '\u{113E1}' | '\u{113E2}')
        || (('\u{1CD0}'..='\u{1CFF}').contains(&c)
            && unicode_normalization::char::is_combining_mark(c))
}

fn next_is_zwj_virama(chars: &std::iter::Peekable<std::str::Chars<'_>>) -> bool {
    let mut look = chars.clone();
    look.next() == Some(ZWJ) && look.next() == Some(DEVA_VIRAMA)
}

fn has_precomposed_nukta(c: char) -> bool {
    matches!(c, '\u{0929}' | '\u{0931}' | '\u{0934}')
}

fn is_prishthamatra_follower(c: char) -> bool {
    matches!(c, '\u{093E}' | '\u{0947}' | '\u{094B}')
}

fn encode_deva_raw(s: &str) -> Option<String> {
    let mut out = String::with_capacity(s.len().saturating_mul(2));
    let mut chars = s.chars().peekable();
    let mut has_host = false;
    while let Some(c) = chars.next() {
        if c == DEVA_INHERENT_A
            || c == DEVA_VIRAMA
            || c == DEVA_NUKTA
            || is_deva_matra(c)
            || (is_deva_post_sign(c) && !has_host)
        {
            return None;
        }
        if is_deva_consonant(c) {
            out.push(c);
            let mut reordered_signs = Vec::new();
            if !has_precomposed_nukta(c) {
                if chars.peek() == Some(&DEVA_NUKTA)
                    && let Some(nukta) = chars.next()
                {
                    out.push(nukta);
                } else {
                    // NFC orders combining marks with ccc < 7 (e.g. Vedic `U+1CD4`)
                    // ahead of nukta (ccc = 7); re-emit them after the vowel token.
                    // The caller's exact round-trip check rejects any case where
                    // NFC would not restore the original order.
                    let mut look = chars.clone();
                    let mut count = 0usize;
                    while look.peek().is_some_and(|&m| is_deva_post_sign(m)) {
                        look.next();
                        count += 1;
                    }
                    if count > 0 && look.peek() == Some(&DEVA_NUKTA) {
                        for _ in 0..count {
                            if let Some(m) = chars.next() {
                                reordered_signs.push(m);
                            }
                        }
                        if let Some(nukta) = chars.next() {
                            out.push(nukta);
                        }
                    }
                }
            }
            if chars.peek() == Some(&DEVA_VIRAMA) {
                chars.next();
            } else if next_is_zwj_virama(&chars) {
                if let Some(z) = chars.next() {
                    out.push(z);
                }
                if let Some(v) = chars.next() {
                    out.push(v);
                }
            } else if chars.peek() == Some(&DEVA_PRISHTHAMATRA)
                && let Some(pm) = chars.next()
            {
                out.push(pm);
                if chars.peek().is_some_and(|&m| is_prishthamatra_follower(m))
                    && let Some(m) = chars.next()
                {
                    out.push(m);
                }
            } else if chars.peek().is_some_and(|&m| is_deva_matra(m))
                && let Some(m) = chars.next()
            {
                out.push(m);
            } else {
                out.push(DEVA_INHERENT_A);
            }
            out.extend(reordered_signs);
            has_host = true;
        } else {
            out.push(c);
            if !unicode_normalization::char::is_combining_mark(c) {
                has_host = c.is_alphanumeric();
            }
        }
    }
    Some(out)
}

fn decode_deva_raw(s: &str) -> Option<String> {
    let mut out = String::with_capacity(s.len().saturating_mul(2));
    let mut chars = s.chars().peekable();
    let mut has_host = false;
    while let Some(c) = chars.next() {
        if c == DEVA_INHERENT_A
            || c == DEVA_VIRAMA
            || c == DEVA_NUKTA
            || is_deva_matra(c)
            || (is_deva_post_sign(c) && !has_host)
        {
            return None;
        }
        if is_deva_consonant(c) {
            out.push(c);
            if !has_precomposed_nukta(c)
                && chars.peek() == Some(&DEVA_NUKTA)
                && let Some(nukta) = chars.next()
            {
                out.push(nukta);
            }
            if chars.peek() == Some(&DEVA_INHERENT_A) {
                chars.next();
            } else if next_is_zwj_virama(&chars) {
                if let Some(z) = chars.next() {
                    out.push(z);
                }
                if let Some(v) = chars.next() {
                    out.push(v);
                }
            } else if chars.peek() == Some(&DEVA_PRISHTHAMATRA)
                && let Some(pm) = chars.next()
            {
                out.push(pm);
                if chars.peek().is_some_and(|&m| is_prishthamatra_follower(m))
                    && let Some(m) = chars.next()
                {
                    out.push(m);
                }
            } else if chars.peek().is_some_and(|&m| is_deva_matra(m))
                && let Some(m) = chars.next()
            {
                out.push(m);
            } else {
                out.push(DEVA_VIRAMA);
            }
            has_host = true;
        } else {
            out.push(c);
            if !unicode_normalization::char::is_combining_mark(c) {
                has_host = c.is_alphanumeric();
            }
        }
    }
    Some(nfc(&out))
}

fn split_ethiopic(c: char) -> Option<(char, usize)> {
    let offset = u32::from(c).checked_sub(ETHIOPIC_START)?;
    let row = usize::try_from(offset / 8).ok()?;
    let order = usize::try_from(offset % 8).ok()?;
    let mask = *ETHIOPIC_ROW_MASK.get(row)?;
    if (mask & (1u8 << order)) == 0 {
        return None;
    }
    let base = char::from_u32(ETHIOPIC_START + u32::try_from(row).ok()? * 8)?;
    Some((base, order))
}

fn vowel_order(c: char) -> Option<usize> {
    VOWEL_TOK.iter().position(|&v| v == c)
}

fn ethiopic_base_row(c: char) -> Option<usize> {
    let offset = u32::from(c).checked_sub(ETHIOPIC_START)?;
    if offset % 8 != 0 {
        return None;
    }
    let row = usize::try_from(offset / 8).ok()?;
    (row < ETHIOPIC_ROWS).then_some(row)
}

impl Codec {
    /// Choose a codec purely from unlabeled training lemma script evidence
    /// (never language codes and never gold `form` strings, so held-out gold
    /// forms cannot leak into codec selection or CV fold representations).
    pub(super) fn detect(train: &[impl std::borrow::Borrow<Row>]) -> Self {
        let mut has_ethiopic = false;
        let mut has_deva = false;
        let mut ethiopic_collision = false;
        let mut deva_collision = false;
        for r in train {
            let r = r.borrow();
            for c in r.lemma.chars() {
                if vowel_order(c).is_some() {
                    ethiopic_collision = true;
                }
                if c == DEVA_INHERENT_A {
                    deva_collision = true;
                }
                if split_ethiopic(c).is_some() {
                    has_ethiopic = true;
                }
                if is_deva_consonant(c) {
                    has_deva = true;
                }
            }
        }
        if has_ethiopic && !ethiopic_collision {
            Self::Ethiopic
        } else if has_deva
            && !deva_collision
            && !has_ethiopic
            && train
                .iter()
                .all(|r| Self::Devanagari.encode(&r.borrow().lemma).is_some())
        {
            Self::Devanagari
        } else {
            Self::Identity
        }
    }

    /// Explicit vowel tokens for abugida codecs, or empty for `Identity`.
    pub(super) fn vowels(self) -> &'static str {
        match self {
            Self::Identity => "",
            Self::Ethiopic => {
                "\u{10600}\u{10601}\u{10602}\u{10603}\u{10604}\u{10605}\u{10606}\u{10607}"
            }
            Self::Devanagari => {
                "\u{10608}ऄअआइईउऊऋऌऍऎएऐऑऒओऔॠॡॲॳॴॵॶॷ\u{A8FE}ािीुूृॄॅॆेैॉॊोौॢॣ\u{093A}\u{093B}\u{094E}\u{094F}\u{0955}\u{0956}\u{0957}\u{A8FF}"
            }
        }
    }

    /// True iff `s` is strictly canonical in the image of [`Self::encode`]
    /// (NFC-normalized and decodable with exact round-trip `encode(decode(s)) == Some(s)`).
    pub(super) fn is_valid_encoded(self, s: &str) -> bool {
        self.decode(s)
            .is_some_and(|d| self.encode(&d).as_deref() == Some(s))
    }

    pub(super) fn encode(self, s: &str) -> Option<String> {
        let s = nfc(s);
        match self {
            Self::Identity => Some(s),
            Self::Ethiopic => {
                let mut out = String::with_capacity(s.len().saturating_mul(2));
                for c in s.chars() {
                    if vowel_order(c).is_some() {
                        return None;
                    }
                    if let Some((base, order)) = split_ethiopic(c) {
                        out.push(base);
                        out.push(*VOWEL_TOK.get(order)?);
                    } else {
                        out.push(c);
                    }
                }
                Some(out)
            }
            Self::Devanagari => {
                let enc = encode_deva_raw(&s)?;
                // Verify exact NFC-stable bijective round-trip: `enc` must
                // already be in NFC and decode back to `nfc(s)`, guaranteeing
                // injectivity and decodability across all NFC inputs.
                (nfc(&enc) == enc && decode_deva_raw(&enc).as_deref() == Some(s.as_str()))
                    .then_some(enc)
            }
        }
    }

    /// Decode an encoded string back to NFC surface text.
    ///
    /// For `Codec::Devanagari`, `raw` must already be in canonical NFC form
    /// (callers should normalize predictions with `nfc` before calling).
    pub(super) fn decode(self, raw: &str) -> Option<String> {
        let s = nfc(raw);
        match self {
            Self::Identity => Some(s),
            Self::Ethiopic => {
                let mut out = String::with_capacity(s.len());
                let mut chars = s.chars();
                while let Some(c) = chars.next() {
                    if vowel_order(c).is_some() {
                        return None;
                    }
                    if let Some(row) = ethiopic_base_row(c) {
                        let next = chars.next()?;
                        let order = vowel_order(next)?;
                        let mask = *ETHIOPIC_ROW_MASK.get(row)?;
                        if (mask & (1u8 << order)) == 0 {
                            return None;
                        }
                        let cp = ETHIOPIC_START
                            + u32::try_from(row).ok()? * 8
                            + u32::try_from(order).ok()?;
                        out.push(char::from_u32(cp)?);
                    } else if split_ethiopic(c).is_some() {
                        // Raw unsplit assigned grid syllables (e.g. U+1201, U+1207)
                        // are non-canonical in the encoded stream.
                        return None;
                    } else {
                        out.push(c);
                    }
                }
                Some(nfc(&out))
            }
            Self::Devanagari => {
                let dec = decode_deva_raw(&s)?;
                (encode_deva_raw(&dec).as_deref() == Some(raw)).then_some(dec)
            }
        }
    }

    /// Encode every training row: lemmas must encode losslessly (guaranteed by
    /// [`Self::detect`]); any unencodable gold `form` sets `unencodable = true`
    /// while preserving lemma attestation in `fit` so learners skip its target
    /// form and held-out scoring always counts it as a miss.
    pub(super) fn encode_rows(
        self,
        rows: &[impl std::borrow::Borrow<Row>],
    ) -> Result<Vec<Row>, String> {
        rows.iter()
            .map(|r| {
                let r = r.borrow();
                let lemma = self
                    .encode(&r.lemma)
                    .ok_or_else(|| format!("codec {self:?} failed to encode lemma {}", r.lemma))?;
                let (form, unencodable) = match self.encode(&r.form) {
                    Some(encoded) => (encoded, false),
                    None => (String::new(), true),
                };
                Ok(Row {
                    lemma,
                    bundle: r.bundle.clone(),
                    raw: r.raw.clone(),
                    form,
                    unencodable,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::bundle;
    use super::*;

    fn mk_row(lemma: &str, form: &str) -> Row {
        Row {
            lemma: lemma.into(),
            bundle: bundle("N;SG").expect("bundle"),
            raw: "N;SG".into(),
            form: form.into(),
            unencodable: false,
        }
    }

    #[test]
    fn ethiopic_codec_roundtrips_every_codepoint_and_rejects_illegal_pairs() {
        // Independent list of all 21 unassigned Unicode holes in U+1200..=U+1357.
        const EXPECTED_HOLES: [u32; 21] = [
            0x1249, 0x124E, 0x124F, 0x1257, 0x1259, 0x125E, 0x125F, 0x1289, 0x128E, 0x128F, 0x12B1,
            0x12B6, 0x12B7, 0x12BF, 0x12C1, 0x12C6, 0x12C7, 0x12D7, 0x1311, 0x1316, 0x1317,
        ];
        // Every scalar in U+1200..=U+137F (323 grid syllables, 21 holes, special
        // RYA/MYA/FYA, combining marks, punctuation, numerals, and unassigned
        // codepoints) round-trips losslessly with canonical bijection on encoded
        // streams.
        let mut grid_count = 0usize;
        let mut observed_holes = Vec::new();
        for cp in 0x1200u32..=0x137F {
            let Some(c) = char::from_u32(cp) else {
                continue;
            };
            let s = c.to_string();
            let enc = Codec::Ethiopic.encode(&s).expect("encode");
            let dec = Codec::Ethiopic.decode(&enc).expect("decode");
            assert_eq!(dec, nfc(&s));
            assert_eq!(Codec::Ethiopic.encode(&dec).as_deref(), Some(enc.as_str()));
            if split_ethiopic(c).is_some() {
                grid_count += 1;
                assert_eq!(enc.chars().count(), 2);
                assert!(enc.chars().all(char::is_alphabetic));
                // Raw unsplit assigned grid syllables must be rejected by decode.
                assert_eq!(Codec::Ethiopic.decode(&s), None);
            } else if cp <= 0x1357 {
                observed_holes.push(cp);
            }
        }
        assert_eq!(grid_count, 323);
        assert_eq!(observed_holes, EXPECTED_HOLES);
        // Mixed string with syllables, combining mark (U+135F), punctuation, and Latin.
        let mixed = "ሀብቶቿ\u{135F}፡abc";
        let enc = Codec::Ethiopic.encode(mixed).expect("encode mixed");
        assert_eq!(
            Codec::Ethiopic.decode(&enc).as_deref(),
            Some(nfc(mixed).as_str())
        );
        // Illegal hole pairs: row 9 (0x1248 QWA) lacks order 1 (0x1249) and 6 (0x124E);
        // row 10 (0x1250 QHA) lacks order 7 (0x1257).
        assert_eq!(
            Codec::Ethiopic.decode(&format!("\u{1248}{}", VOWEL_TOK[1])),
            None
        );
        assert_eq!(
            Codec::Ethiopic.decode(&format!("\u{1248}{}", VOWEL_TOK[6])),
            None
        );
        assert_eq!(
            Codec::Ethiopic.decode(&format!("\u{1250}{}", VOWEL_TOK[7])),
            None
        );
        // Bare base without vowel order, raw non-base syllable, stray vowel order,
        // and sentinel collision are rejected by decode.
        assert_eq!(Codec::Ethiopic.decode("\u{1200}"), None);
        assert_eq!(Codec::Ethiopic.decode("\u{1201}"), None);
        assert_eq!(Codec::Ethiopic.decode("\u{1207}"), None);
        assert_eq!(Codec::Ethiopic.decode(&VOWEL_TOK[0].to_string()), None);
        assert_eq!(Codec::Ethiopic.encode(&VOWEL_TOK[0].to_string()), None);
        // Non-NFC passthrough (decomposed e + combining acute) decodes consistently
        // with NFC-based scoring (`right`), while `is_valid_encoded` rejects it as
        // non-canonical so imputation never stores unnormalized strings.
        let nfd_mixed = format!("\u{1200}{}e\u{0301}", VOWEL_TOK[1]);
        assert_eq!(Codec::Ethiopic.decode(&nfd_mixed).as_deref(), Some("ሁé"));
        assert!(!Codec::Ethiopic.is_valid_encoded(&nfd_mixed));
        assert!(Codec::Ethiopic.is_valid_encoded(&format!("\u{1200}{}é", VOWEL_TOK[1])));
        // Equivalence between encoded NFC equality (`right`) and decoded surface
        // equality: `nfc(cand) == enc_gold` iff `decode(cand) == Some(nfc(gold))`.
        let enc_gold = Codec::Ethiopic.encode("ሁé").expect("enc_gold");
        assert_eq!(nfc(&nfd_mixed), enc_gold);
        assert_eq!(Codec::Ethiopic.decode(&nfd_mixed).as_deref(), Some("ሁé"));
    }

    #[test]
    fn devanagari_codec_roundtrips_and_rejects_illegal_sequences() {
        for word in [
            "क",
            "क्",
            "का",
            "कअ",
            "क्अ",
            "कं",
            "क्ं",
            "रामः",
            "प्रथीयस्",
            "प्रथीयोभिस्",
            "क्\u{200D}य",
            "क्\u{200C}य",
            "र\u{094D}\u{200D}य",
            "र\u{200D}\u{094D}य",
            "र\u{200D}\u{094D}\u{0951}य",
            "र\u{200D}य",
            "३\u{0952}\u{0951}",
            "r\u{0325}\u{0951}",
            "क़",
            "क़्",
            "क़ा",
            "अग्निः",
            "नदी",
            "पितृ",
            "ॻा",
            "क\u{094E}े",
            "डॉक्टर",
            "अ\u{A8E1}",
            "अ\u{20F0}",
            "देव\u{11366}",
            "देव\u{11370}",
            "देव\u{113E1}",
            "देव\u{1F549}\u{FE0F}",
            "అ\u{0951}",
            "क\u{093C}\u{1CD4}",
            "क\u{1CD4}\u{093C}",
        ] {
            let enc = Codec::Devanagari.encode(word).expect("encode");
            let dec = Codec::Devanagari.decode(&enc).expect("decode");
            assert_eq!(dec, nfc(word), "roundtrip {word}");
            assert!(Codec::Devanagari.is_valid_encoded(&enc));
        }
        // Every matra and every independent vowel is declared in `vowels()`.
        let deva_vowels = Codec::Devanagari.vowels();
        for cp in 0x0900u32..=0x097F {
            if let Some(c) = char::from_u32(cp)
                && is_deva_matra(c)
            {
                assert!(deva_vowels.contains(c), "missing matra U+{cp:04X}");
            }
        }
        for cp in (0x0904u32..=0x0914)
            .chain(0x0960..=0x0961)
            .chain(0x0972..=0x0977)
            .chain([0xA8FE, 0xA8FF])
        {
            let c = char::from_u32(cp).unwrap();
            assert!(deva_vowels.contains(c), "missing vowel U+{cp:04X}");
        }
        // Distinct encodings for live consonant, dead consonant, matra, and independent `अ`.
        let e_ka = Codec::Devanagari.encode("क").unwrap();
        let e_k = Codec::Devanagari.encode("क्").unwrap();
        let e_kaa = Codec::Devanagari.encode("का").unwrap();
        let e_ka_a = Codec::Devanagari.encode("कअ").unwrap();
        assert_ne!(e_ka, e_k);
        assert_ne!(e_ka, e_kaa);
        assert_ne!(e_ka, e_ka_a);
        assert_eq!(e_ka, format!("क{DEVA_INHERENT_A}"));
        assert_eq!(e_k, "क");
        // Distinct encodings for VIRAMA+ZWJ, ZWJ+VIRAMA, and live+ZWJ on RA.
        let e_vz = Codec::Devanagari.encode("र\u{094D}\u{200D}य").unwrap();
        let e_zv = Codec::Devanagari.encode("र\u{200D}\u{094D}य").unwrap();
        let e_lz = Codec::Devanagari.encode("र\u{200D}य").unwrap();
        assert_ne!(e_vz, e_zv);
        assert_ne!(e_zv, e_lz);
        assert_ne!(e_vz, e_lz);

        // Illegal surface/encoded forms (virama+matra, double matra, illegal
        // prishthamatra follower, stray matra, stray virama, stray/misplaced/
        // double nukta including NFC `ऩ\u{093C}`, leading/post-space post-sign,
        // Vedic combining-reorder escape `क\u{1CD4}`, stray/double inherent-a)
        // are rejected.
        for bad in [
            "प्रथीयस्ाभिस्",
            "क्ा",
            "क्\u{A8FF}",
            "काि",
            "क\u{094E}\u{093F}",
            "ाक",
            "्क",
            "\u{093C}",
            "क़\u{093C}",
            "न\u{093C}\u{093C}",
            &format!("क{DEVA_INHERENT_A}\u{093C}"),
            "ंक",
            "क ंक",
            "क।ं",
            "अ \u{1CD4}अ",
            "अ \u{A8E1}अ",
            "\u{20F0}",
            "अ \u{11366}",
            "अ \u{11370}",
            "देव \u{113E1}",
            "देव \u{113E2}",
            "क\u{200D}\u{0951}",
            "\u{200D}\u{0951}",
            "न\u{093C}",
            "क\u{1CD4}",
            &DEVA_INHERENT_A.to_string(),
            &format!("क{DEVA_INHERENT_A}{DEVA_INHERENT_A}"),
        ] {
            assert_eq!(Codec::Devanagari.decode(bad), None, "decode {bad}");
            assert!(!Codec::Devanagari.is_valid_encoded(bad), "valid {bad}");
        }
        assert_eq!(Codec::Devanagari.encode("क्ा"), None);
        assert_eq!(Codec::Devanagari.encode("क्\u{A8FF}"), None);
        assert_eq!(Codec::Devanagari.encode("क\u{094E}\u{093F}"), None);
        assert_eq!(Codec::Devanagari.encode("\u{093C}"), None);
        assert_eq!(Codec::Devanagari.encode("न\u{093C}\u{093C}"), None);
        assert_eq!(Codec::Devanagari.encode("ंक"), None);
        assert_eq!(Codec::Devanagari.encode("क ंक"), None);
        assert_eq!(Codec::Devanagari.encode("क।ं"), None);
        assert_eq!(Codec::Devanagari.encode("अ \u{1CD4}अ"), None);
        assert_eq!(Codec::Devanagari.encode("अ \u{A8E1}अ"), None);
        assert_eq!(Codec::Devanagari.encode("\u{20F0}"), None);
        assert_eq!(Codec::Devanagari.encode("अ \u{11366}"), None);
        assert_eq!(Codec::Devanagari.encode("अ \u{11370}"), None);
        assert_eq!(Codec::Devanagari.encode("देव \u{113E1}"), None);
        assert_eq!(Codec::Devanagari.encode("देव \u{113E2}"), None);
        // Reordered signs that cannot invert back to the exact NFC surface
        // (collision across ccc=0 matra/anusvara, or undecodable dead conjunct)
        // are rejected by `encode` so `detect` falls back safely.
        assert_eq!(Codec::Devanagari.encode("क\u{1CD4}\u{093C}ा"), None);
        assert_eq!(Codec::Devanagari.encode("क\u{0902}\u{093C}"), None);
        assert_eq!(Codec::Devanagari.encode("क\u{093C}\u{094D}\u{1CD4}"), None);
        assert_eq!(Codec::Devanagari.encode(&DEVA_INHERENT_A.to_string()), None);
    }

    #[test]
    fn detect_uses_script_evidence_and_falls_back_on_sentinel_collision() {
        assert_eq!(Codec::detect(&[mk_row("walk", "walked")]), Codec::Identity);
        assert_eq!(Codec::detect(&[mk_row("ሀብት", "ሀብቱ")]), Codec::Ethiopic);
        assert_eq!(Codec::detect(&[mk_row("राम", "रामः")]), Codec::Devanagari);
        // Any sentinel token or malformed Devanagari in a lemma forces Identity fallback.
        let colliding = format!("ሀብት{}", VOWEL_TOK[0]);
        assert_eq!(Codec::detect(&[mk_row(&colliding, "ሀብቱ")]), Codec::Identity);
        let deva_colliding = format!("राम{DEVA_INHERENT_A}");
        assert_eq!(
            Codec::detect(&[mk_row(&deva_colliding, "रामः")]),
            Codec::Identity
        );
        assert_eq!(Codec::detect(&[mk_row("क्ा", "रामः")]), Codec::Identity);
        // Gold forms never influence codec detection (no CV leak from held-out
        // gold). Partition two lemmas in distinct folds and verify that
        // mutating a held-out gold form from `का` to `क्ा` leaves codec
        // detection, fold assignment, and `fit` rows identical, while marking
        // the noisy row `unencodable = true` (scored as a miss in `held`,
        // excluded from form learners in the reverse fold).
        let orth = flexion::Orthography::default();
        let ram_enc = Codec::Devanagari.encode("राम").expect("ram");
        let ram_fold = super::super::fold_of(orth, &ram_enc, 1);
        let other_lemma = ["अग्नि", "सूर्य", "चन्द्र", "जल", "गृह", "नगर", "वन"]
            .into_iter()
            .find(|l| {
                let enc = Codec::Devanagari.encode(l).expect("other");
                super::super::fold_of(orth, &enc, 1) != ram_fold
            })
            .expect("distinct fold lemma");
        let clean = [mk_row("राम", "रामः"), mk_row(other_lemma, "का")];
        let noisy = [mk_row("राम", "रामः"), mk_row(other_lemma, "क्ा")];
        // A held-out gold form containing `DEVA_INHERENT_A` must likewise leave
        // `Codec::detect` as `Devanagari` (would fall back to `Identity` if
        // detection inspected `r.form`) and mark only that row `unencodable`.
        let token_gold = format!("राम{DEVA_INHERENT_A}");
        let noisy_tok = [mk_row("राम", "रामः"), mk_row(other_lemma, &token_gold)];
        assert_eq!(Codec::detect(&clean), Codec::Devanagari);
        assert_eq!(Codec::detect(&noisy), Codec::Devanagari);
        assert_eq!(Codec::detect(&noisy_tok), Codec::Devanagari);
        let enc_tok = Codec::Devanagari.encode_rows(&noisy_tok).expect("tok");
        assert!(!enc_tok[0].unencodable);
        assert!(enc_tok[1].unencodable);
        let enc_clean = Codec::Devanagari.encode_rows(&clean).expect("clean");
        let enc_noisy = Codec::Devanagari.encode_rows(&noisy).expect("noisy");
        let other_fold = super::super::fold_of(orth, &enc_clean[1].lemma, 1);
        assert_ne!(ram_fold, other_fold);
        let clean_refs: Vec<&Row> = enc_clean.iter().collect();
        let noisy_refs: Vec<&Row> = enc_noisy.iter().collect();
        // Hold out `other_lemma`: `fit` is bit-for-bit identical, and the
        // corrupted held-out row is scored as a miss even against `clean`'s
        // encoded form or empty string.
        let (held_c, fit_c) = super::super::partition_fold(orth, &clean_refs, other_fold, 1);
        let (held_n, fit_n) = super::super::partition_fold(orth, &noisy_refs, other_fold, 1);
        assert_eq!(fit_c.len(), 1);
        assert_eq!(fit_n.len(), 1);
        assert_eq!(fit_c[0].lemma, fit_n[0].lemma);
        assert_eq!(fit_c[0].form, fit_n[0].form);
        assert!(!fit_n[0].unencodable);
        assert_eq!(held_c.len(), 1);
        assert_eq!(held_n.len(), 1);
        assert!(held_n[0].unencodable);
        assert_eq!(
            super::super::count_right(&[Some(enc_clean[1].form.clone())], &held_n),
            0
        );
        assert_eq!(
            super::super::count_right(&[Some(String::new())], &held_n),
            0
        );
        // Reverse split: hold out `राम`, so `other_lemma` is in `fit`. Its
        // attestation stays in `fit` (`unencodable == true`) while form
        // learners (`to_samples`) skip it.
        let (_, rev_fit_n) = super::super::partition_fold(orth, &noisy_refs, ram_fold, 1);
        assert_eq!(rev_fit_n.len(), 1);
        assert!(rev_fit_n[0].unencodable);
        assert!(super::super::to_samples(&rev_fit_n).is_empty());
        // Literal U+FFFF is preserved untouched under `Codec::Identity`.
        let lit_ffff = [mk_row("walk", "\u{FFFF}")];
        assert_eq!(Codec::detect(&lit_ffff), Codec::Identity);
        assert_eq!(
            Codec::Identity.encode("\u{FFFF}").as_deref(),
            Some("\u{FFFF}")
        );
        let lit_refs: Vec<&Row> = lit_ffff.iter().collect();
        assert_eq!(super::super::to_samples(&lit_refs).len(), 1);
        assert_eq!(
            super::super::edges::CellRules::learn(super::super::edges::Edge::Suffix, &lit_refs)
                .predict(&lit_ffff[0].bundle, "walk")
                .as_deref(),
            Some("\u{FFFF}")
        );
        // Ethiopic precedence holds on mixed-script rows without token collisions.
        let mixed = mk_row("ሀक", "ሁक");
        assert_eq!(Codec::detect(&[&mixed]), Codec::Ethiopic);
        let enc = Codec::Ethiopic.encode(&mixed.lemma).expect("encode mixed");
        assert_eq!(Codec::Ethiopic.decode(&enc).as_deref(), Some("ሀक"));
    }
}
