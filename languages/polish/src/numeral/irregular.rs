//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with, then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 0 stems, 23 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"dwieście	6	dwustu
jeden	2	jedna	4	jedno	6	jedni	8	jedne	10	jednego	20	jednemu	30	jednego	32	jedną	36	jednych
osiem	6	ośmiu
osiemset	6	ośmiuset
pińcet	6	pińciuset
siedemset	6	siedmiuset
sto	6	stu
wtóry	2	wtóra	4	wtóre	6	wtórzy	10	wtórego	20	wtóremu	30	wtórego	32	wtórą	36	wtórych
"#,
    ),
};
