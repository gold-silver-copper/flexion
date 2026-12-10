//! Sound laws where a stem meets its ending (`+`), where a form's first
//! literal meets the stem (`‹`), on a letter a `%` copies (`°`), on a class
//! letter an ending writes (harmony, by the nearest letter of a tier before
//! it as written), or inside a stem that alternates (`ˇ`, by what follows
//! it): every form a declension builds goes through them, in order, so one declension
//! serves words whose stems change its endings. Each with the words whose
//! forms it gives, and how many of the dictionary's forms it gets wrong
//! (those are listed in `irregular.rs`). Written in `sound-law`'s notation
//! (`"target" => "replacement" / "before" _ "after"`; `{x|law3}`, a
//! captured letter through that law's map) and compiled when this crate is
//! built.

use flexion::sound_law::Program;

/// The laws, in order.
pub(super) const LAWS: Program<'static> = flexion::laws! {
    classes {}
    rules {
        // [ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|ργ|υρ|ων|δν|ωρ|δρ|κρ|ρτ|σσ|υλ|λλ|ῡμ|ην|θρ|ιρ|μν|ντ|πν|τρ|υτ|ωπ|ημ|ιμ|γγ|πρ|υκ|ῡσ|λμ|νδ|ρμ|ρφ|ωγ|ωλ|ᾱτ|ῡλ|ῡχ|ιτ|κλ|κν|μβ|πλ|υθ|υχ|χν|χρ|ᾱν|ῑμ|ῑν|ῡρ|ῳ]+ωτ → +οτ: 744 words (ἀρχαιος, ὁμοιος, ῥωμαιος, βῐαιος), 0 forms wrong.
        law0: "{x:[ι|ητ|κτ|ικ|πτ|ηρ|ιν|ωτ|ηλ|ργ|υρ|ων|δν|ωρ|δρ|κρ|ρτ|σσ|υλ|λλ|ῡμ|ην|θρ|ιρ|μν|ντ|πν|τρ|υτ|ωπ|ημ|ιμ|γγ|πρ|υκ|ῡσ|λμ|νδ|ρμ|ρφ|ωγ|ωλ|ᾱτ|ῡλ|ῡχ|ιτ|κλ|κν|μβ|πλ|υθ|υχ|χν|χρ|ᾱν|ῑμ|ῑν|ῡρ|ῳ]}+ωτ" => "{x}+οτ";
        // ου+δ → ο+δ: 8 words (τετρᾰπους, ὀκτωπους, τρῐπους, ὀκτᾰπους), 0 forms wrong.
        law1: "ου+δ" => "ο+δ";
        // ου+σ → ο+σ: 8 words (τετρᾰπους, ὀκτωπους, τρῐπους, ὀκτᾰπους), 0 forms wrong.
        law2: "ου+σ" => "ο+σ";
    }
};
