//! How the language is written: its vowels, and the marks it reads and
//! writes.

use flexion::Orthography;

pub(crate) const ORTHOGRAPHY: Orthography<'static> = Orthography {
    case: Some(&[('İ', 'i'), ('I', 'ı')]),
    vowels: "aeiouâîöûüı",
    stress_marks: "",
    stressed: &[],
    implicit: "",
    dropped: "",
    mark_monosyllables: false,
    folded: &[],
    prosody: None,
    initial: "",
};
