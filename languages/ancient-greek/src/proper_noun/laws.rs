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
    agreements {
        law0 = [("Ε", "α") => "ε", ("Ε", "ε") => "ε", ("Ε", "η") => "ε", ("Ε", "ο") => "ε", ("Ε", "σ") => "ε", ("Ε", "ἀ") => "ε", ("Ε", "ἁ") => "ῠ", ("Ε", "ἐ") => "ῠ", ("Ε", "ἑ") => "ε", ("Ε", "ὀ") => "ῠ", ("Ε", "ῐ") => "ε", ("Ε", "") => "ε"];
    }
    rules {
        // Ε → ε after α, ε, η, ο, σ, ἀ, ἑ, ῐ, none; ῠ after ἁ, ἐ, ὀ (the nearest of α, ε, η, ο, σ, ἀ, ἁ, ἐ, ἑ, ὀ, ῐ before it, as written): 1,490 words (κῠπρος, λεσβος, χρῑστος, ζευς), 19 forms wrong.
        law0[iterative]: "{x:[Ε]}" => "{x|law0[t]}" / "{t:[α|ε|η|ο|σ|ἀ|ἁ|ἐ|ἑ|ὀ|ῐ]?}{g:![α|ε|η|ο|σ|ἀ|ἁ|ἐ|ἑ|ὀ|ῐ]*}" _ "";
        // [τῐ|λῐ|νῐ|σῐ]+τ → +δ: 25 words (ἀλκηστῐς, μαιωτῐς, πᾰρῠσᾱτῐς, φθῑωτῐς), 0 forms wrong.
        law1: "{x:[τῐ|λῐ|νῐ|σῐ]}+τ" => "{x}+δ";
        // ει+ν → ε+ν: 4 words (σῐμοεις, σολοεις, σᾰτνῐοεις, σελληεις), 0 forms wrong.
        law2: "ει+ν" => "ε+ν";
        // [ρ|π|ν|λ|χ|φ|θ|δ|γ]+ῠ → +ε after [ξ|ρ|ὀ|ᾰ|ῠ][γ|ν|ρ|ω|ῠ]: 5 words (ὀρφευς, ὀρλᾰνδος, ὀθρωνος, ὀξῠλος), 0 forms wrong.
        law3: "{x:[ρ|π|ν|λ|χ|φ|θ|δ|γ]}+ῠ" => "{x}+ε" / "{[ξ|ρ|ὀ|ᾰ|ῠ]}{[γ|ν|ρ|ω|ῠ]}" _ "";
    }
};
