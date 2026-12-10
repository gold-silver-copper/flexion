//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`acc_sg`, `affı- like efkâr`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 60 stems, 98 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"af	acc_sg	affı- like efkâr	2	affı	4	affa
aksu	acc_sg	aksuy- like ufuk
ayıp	acc_sg	aybı- like efkâr	2	aybı	4	ayba
badminton	2	badmintonı
basketbolculuk	acc_sg	basketbolcuğ- like ufuk
boomer	lemma	boomer- like ağız
bozuntu	2	bozuntuyı	15	bozuntumız
bronş	acc_sg	bronşı- like efkâr	2	bronşı
bufalo	2	bufaloyı	15	bufalomız
challenge	lemma	challenge- like ağız
developer	acc_sg	developerı- like efkâr	lemma	developer- like ağız
deyyus	2	deyyusyı	15	deyyusmız
dikkuyruk	acc_sg	kılkuyruğ- like ufuk
dişleklik	acc_sg	dişlekliği- like kiriş
drone	acc_sg	drone- like ufuk	lemma	drone- like ağız
düşmanlık	acc_sg	düşmalığı- like efkâr	2	düşmalığı	4	düşmalığa
düşüncecilik	acc_sg	düşüceciliğ- like kiriş
emîrlik	acc_sg	emirliğ- like kiriş
enjeksiyon	acc_sg	enjeksiyonı- like efkâr	2	enjeksiyonı
esneklik	acc_sg	esneğ- like kiriş
fek	acc_sg	fekk- like kiriş
fen	acc_sg	fenn- like kiriş
fikircilik	acc_sg	fikircliğ- like kiriş
gigabyte	lemma	gigabyte- like ağız
gobit	acc_sg	gobiğ- like kiriş
göğüs	6	göğüste
hac	acc_sg	haccı- like efkâr	2	haccı	4	hacca
had	1	hadler	2	haddi	4	hadde	6	hadde	12	haddim
hak	acc_sg	hakkı- like efkâr	2	hakkı	4	hakka
hat	2	hattı	4	hatta
haz	acc_sg	hazzı- like efkâr	2	hazzı	4	hazza
his	2	hissi	4	hisse	6	histe	12	hissim
hizip	acc_sg	hizb- like kiriş
ihbar	acc_sg	ıtrı- like efkâr	2	ıtrı	4	ıtra
kalp	1	kalpler	2	kalbi	4	kalbe	6	kalpte	12	kalbim
kanama	1	kanamaler	2	kanamayi	4	kanamaye	6	kanamade
karaleylek	acc_sg	karaleyliğ- like kiriş
kavakçılık	acc_sg	karanfilciliğı- like efkâr	2	karanfilciliğı	4	karanfilciliğa
kaval	acc_sg	kaval- like ufuk
kayıp	acc_sg	kaybı- like efkâr	2	kaybı	4	kayba
kayıt	acc_sg	kaydı- like efkâr	2	kaydı	4	kayda
kettle	acc_sg	kettleı- like efkâr	lemma	kettle- like ağız
kolan	1	kolanler	2	kolanyi	4	kolanye	6	kolande	15	kolanmiz
kutup	acc_sg	kutb- like ufuk
lakayıtlık	2	lakaytlığı	4	lakaytlığa
like	acc_sg	likeı- like efkâr	lemma	like- like ağız
medih	acc_sg	meth- like kiriş
mümas	2	mümassı	4	mümassa
nesnellik	acc_sg	objektifliğ- like kiriş
olgunluk	acc_sg	oglunluğ- like ufuk
olma	acc_sg	olmayı- like efkâr	10	olmayın
plâk	acc_sg	plağı- like efkâr	2	plağı	4	plağa
sağlamlık	acc_sg	sağlamliğı- like efkâr	2	sağlamliğı	4	sağlamliğa
selika	1	selikaler	2	selikayi	4	selikaye	6	selikade	15	selikamiz
serpantin	1	serpantinlar	2	serpantinyı	4	serpantinya	6	serpantinda	15	serpantinmız
simgecilik	acc_sg	simgeciliiğ- like kiriş
single	lemma	single- like ağız
siyonizm	acc_sg	siyonizm- like ufuk	lemma	siyonizm- like ağız
su	acc_sg	suy- like ufuk
suizan	2	suizannı	4	suizanna
sübyancılık	acc_sg	sübyancılığı- like efkâr
sır	acc_sg	sırrı- like efkâr	2	sırrı	4	sırra
tacil	acc_sg	tacil- like ufuk	lemma	tacil- like ağız
tebeddül	2	teceddülü	4	teceddüle	12	teceddülüm
tıp	acc_sg	tıbbı- like efkâr	2	tıbbı	4	tıbba
uğursuzluk	acc_sg	yağmursuzluğ- like ufuk
vaat	1	vaatler	2	vaadi	4	vaade	6	vaatte
vecih	acc_sg	veçh- like kiriş
zam	acc_sg	zammı- like efkâr	2	zammı	4	zamma
zorunluluk	acc_sg	zornunluluğ- like ufuk
zül	2	züllü	12	züllüm
zülüf	6	zülüfte
üs	2	üssü	4	üsse	6	üste	12	üssüm
şüpheci	acc_sg	şüpheciliğ- like kiriş
şık	acc_sg	şıkkı- like efkâr	2	şıkkı	4	şıkka
"#,
    ),
};
