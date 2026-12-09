//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with, then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 0 stems, 66 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"aikaisin	1	aikaisemmin
alas	1	alemmaksi
ennen	1	ennemmin
epädemokraattisesti	1	epödemokraattisemmin	2	epädemokraattisimmin
esikuvallisesti	1	esikuvallisempi	2	esikuvallisimmin
etäälle	1	etäämmälle
etäällä	1	etäämmällä
etäältä	1	etäämmältä
harvoin	1	harvemmin
hiljaa	1	hiljempaa
hilkulla	1	hilkummalla
hyvin	1	paremmin	2	parhaiten
härkäpäisesti	1	härkäpäisempi	2	härkäpäisin
kauaksi	1	kauemmaksi
kauan	1	kauemmin
kauas	1	kauemmas
korkealla	1	korkeammalla
korkealle	1	korkeammalle
korkealta	1	korkeammalta
kovaa	1	kovempaa
lujaa	1	lujempaa
lähes	1	lähemmäksi
matalalla	1	matalammalla
matalalle	1	matalammalle
matalalta	1	matalammalta
mielellään	1	mieluummin
mieluusti	2	mieluiten
myöhään	1	myöhemmin
nopee	1	nopeemmin
nytten	1	nyttemmin
oikein	1	oikeammin
paljon	1	enemmän
pian	1	pikemmin
pitkään	1	pidempään
ponnekkaasti	1	ponnekkaammmin	2	ponnekkaimmin
pysyväisluonteisesti	1	pysyväisluonteiseemmin
raa'asti	1	raaemmin
sisälle	1	sisemmälle
sisällä	1	sisemmällä
sisältä	1	sisemmältä
sisässä	1	sisemmässä
sisästä	1	sisemmästä
sisään	1	sisempään
sukkelaan	1	sukkelampaan	2	sukkelimpaan
suoraan	1	suoremmin
syvälle	1	syvemmälle
syvällä	1	syvemmällä
syvältä	1	syvemmältä
taakse	1	taemmaksi
takaa	1	taaempaa
tavoitteellisesti	1	tavoitteelliseemmin
todesti	2	tosimmin
ulkona	1	ulompana	2	uloimpana
ulos	2	uloimmas
usein	1	useammin
varhain	1	varhemmin
vähän	1	vähemmän
väärin	1	vääremmin
ylös	1	ylemmäksi
"#,
    ),
};
