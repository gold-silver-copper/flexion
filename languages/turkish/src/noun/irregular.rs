//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`noun_acc_sg`, `affı- like efkâr`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 60 stems, 98 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"af	noun_acc_sg	affı- like efkâr	2	affı	4	affa
aksu	noun_acc_sg	aksuy- like ufuk
ayıp	noun_acc_sg	aybı- like efkâr	2	aybı	4	ayba
badminton	2	badmintonı
basketbolculuk	noun_acc_sg	basketbolcuğ- like ufuk
boomer	lemma	boomer- like ağız
bozuntu	2	bozuntuyı	15	bozuntumız
bronş	noun_acc_sg	bronşı- like efkâr	2	bronşı
bufalo	2	bufaloyı	15	bufalomız
challenge	lemma	challenge- like ağız
developer	lemma	developer- like ağız	noun_acc_sg	developerı- like efkâr
deyyus	2	deyyusyı	15	deyyusmız
dikkuyruk	noun_acc_sg	kılkuyruğ- like ufuk
dişleklik	noun_acc_sg	dişlekliği- like kiriş
drone	lemma	drone- like ağız	noun_acc_sg	drone- like ufuk
düşmanlık	noun_acc_sg	düşmalığı- like efkâr	2	düşmalığı	4	düşmalığa
düşüncecilik	noun_acc_sg	düşüceciliğ- like kiriş
emîrlik	noun_acc_sg	emirliğ- like kiriş
enjeksiyon	noun_acc_sg	enjeksiyonı- like efkâr	2	enjeksiyonı
esneklik	noun_acc_sg	esneğ- like kiriş
fek	noun_acc_sg	fekk- like kiriş
fen	noun_acc_sg	fenn- like kiriş
fikircilik	noun_acc_sg	fikircliğ- like kiriş
gigabyte	lemma	gigabyte- like ağız
gobit	noun_acc_sg	gobiğ- like kiriş
göğüs	6	göğüste
hac	noun_acc_sg	haccı- like efkâr	2	haccı	4	hacca
had	1	hadler	2	haddi	4	hadde	6	hadde	12	haddim
hak	noun_acc_sg	hakkı- like efkâr	2	hakkı	4	hakka
hat	2	hattı	4	hatta
haz	noun_acc_sg	hazzı- like efkâr	2	hazzı	4	hazza
his	2	hissi	4	hisse	6	histe	12	hissim
hizip	noun_acc_sg	hizb- like kiriş
ihbar	noun_acc_sg	ıtrı- like efkâr	2	ıtrı	4	ıtra
kalp	1	kalpler	2	kalbi	4	kalbe	6	kalpte	12	kalbim
kanama	1	kanamaler	2	kanamayi	4	kanamaye	6	kanamade
karaleylek	noun_acc_sg	karaleyliğ- like kiriş
kavakçılık	noun_acc_sg	karanfilciliğı- like efkâr	2	karanfilciliğı	4	karanfilciliğa
kaval	noun_acc_sg	kaval- like ufuk
kayıp	noun_acc_sg	kaybı- like efkâr	2	kaybı	4	kayba
kayıt	noun_acc_sg	kaydı- like efkâr	2	kaydı	4	kayda
kettle	lemma	kettle- like ağız	noun_acc_sg	kettleı- like efkâr
kolan	1	kolanler	2	kolanyi	4	kolanye	6	kolande	15	kolanmiz
kutup	noun_acc_sg	kutb- like ufuk
lakayıtlık	2	lakaytlığı	4	lakaytlığa
like	lemma	like- like ağız	noun_acc_sg	likeı- like efkâr
medih	noun_acc_sg	meth- like kiriş
mümas	2	mümassı	4	mümassa
nesnellik	noun_acc_sg	objektifliğ- like kiriş
olgunluk	noun_acc_sg	oglunluğ- like ufuk
olma	noun_acc_sg	olmayı- like efkâr	10	olmayın
plâk	noun_acc_sg	plağı- like efkâr	2	plağı	4	plağa
sağlamlık	noun_acc_sg	sağlamliğı- like efkâr	2	sağlamliğı	4	sağlamliğa
selika	1	selikaler	2	selikayi	4	selikaye	6	selikade	15	selikamiz
serpantin	1	serpantinlar	2	serpantinyı	4	serpantinya	6	serpantinda	15	serpantinmız
simgecilik	noun_acc_sg	simgeciliiğ- like kiriş
single	lemma	single- like ağız
siyonizm	lemma	siyonizm- like ağız	noun_acc_sg	siyonizm- like ufuk
su	noun_acc_sg	suy- like ufuk
suizan	2	suizannı	4	suizanna
sübyancılık	noun_acc_sg	sübyancılığı- like efkâr
sır	noun_acc_sg	sırrı- like efkâr	2	sırrı	4	sırra
tacil	lemma	tacil- like ağız	noun_acc_sg	tacil- like ufuk
tebeddül	2	teceddülü	4	teceddüle	12	teceddülüm
tıp	noun_acc_sg	tıbbı- like efkâr	2	tıbbı	4	tıbba
uğursuzluk	noun_acc_sg	yağmursuzluğ- like ufuk
vaat	1	vaatler	2	vaadi	4	vaade	6	vaatte
vecih	noun_acc_sg	veçh- like kiriş
zam	noun_acc_sg	zammı- like efkâr	2	zammı	4	zamma
zorunluluk	noun_acc_sg	zornunluluğ- like ufuk
zül	2	züllü	12	züllüm
zülüf	6	zülüfte
üs	2	üssü	4	üsse	6	üste	12	üssüm
şüpheci	noun_acc_sg	şüpheciliğ- like kiriş
şık	noun_acc_sg	şıkkı- like efkâr	2	şıkkı	4	şıkka
"#,
    ),
};
