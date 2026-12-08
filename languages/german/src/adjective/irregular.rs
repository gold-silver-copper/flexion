//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with, then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 0 stems, 17 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"bahnhofsnah	96	bahnhofsnächster
fit	1	fitte	96	fittester
flächengross	96	flächengrosster
gut	48	besserer	96	bester	145	besser
gutbesucht	146	am besten besucht
guterhalten	146	am besten erhalten
gutgelaunt	146	am besten gelaunt
hip	1	hippe	96	hippster
klageweise	1	mietweise
nahe	48	näherer	96	nächster	145	näher
töricht	96	törichtster
"#,
    ),
};
