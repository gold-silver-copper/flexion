//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with, then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 0 stems, 49 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"इदम्	0	अयम्	1	इमौ	3	इयम्	5	इमाः	6	इदम्	9	इमम्	11	इमान्	12	इमाम्	18	अनेन	19	आभ्याम्	20	एभिः	23	आभिः	27	अस्मै	29	एभ्यः	32	आभ्यः	45	अस्य	46	अनयोः	47	एषाम्	50	आसाम्	56	एषु	59	आसु
किम्	0	कः	1	कौ	5	काः	6	किम्	9	कम्	11	कान्	12	काम्	19	काभ्याम्	20	कैः	23	काभिः	27	कस्मै	29	केभ्यः	32	काभ्यः	45	कस्य	56	केषु	59	कासु
तक	2	तकाः	27	तकाय
तद्	0	सः|स	6	तद्	21	तया	54	तस्मिन्|सस्मिन्	60	तस्मिन्|सस्मिन्
त्व	2	त्वाः	6	त्वम्	27	त्वाय
सर्व	6	सर्वम्
स्व	6	स्वम्
"#,
    ),
};
