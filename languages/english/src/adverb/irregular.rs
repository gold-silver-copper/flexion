//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with, then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 0 stems, 16 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"bad	2	worst
badly	2	worst
big	2	biggest
far	2	farthest
good	2	best
hot	2	hottest
ill	2	worst
kway	2	kwayest
little	1	less	2	least
much	1	more	2	most
quay	2	quayest
qway	2	qwayest
stay	2	stayest
well	2	best
"#,
    ),
};
