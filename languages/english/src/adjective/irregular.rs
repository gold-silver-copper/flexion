//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with, then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 0 stems, 39 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"bad	1	worse	2	worst
bay	2	bayest
ben	1	benner
bene	1	benar	2	benat
common	1	commoner
coy	2	coyest
def	2	deffest
far	2	farthest
fey	2	feyest
gas	2	gassest
gay	2	gayest
gey	2	geyest
ghey	2	gheyest
good	2	best
gray	2	grayest
grey	2	greyest
hind	1	hinder	2	hindmost
honey	2	honeyest
key	2	keyest
known	1	better known	2	best known
kway	2	kwayest
longlived	2	longestlived
luxe	1	luxier
many	2	most
matching	1	better matching	2	best matching
quay	2	quayest
qway	2	qwayest
stay	2	stayest
thic	2	thiccest
toey	2	toeiest
treey	2	treeiest
utter	2	utmost
verye	2	veriest
well	2	best
"#,
    ),
};
