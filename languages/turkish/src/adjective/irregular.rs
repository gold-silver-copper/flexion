//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`lemma`, `belagat- like keyif`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 57 stems, 150 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"af	2	affı	12	affım
aksu	10	aksuyun	12	aksuyum	14	aksuyu
ayıp	2	aybı	12	aybım
badminton	2	badmintonı
basketbolculuk	2	basketbolcuğu	12	basketbolcuğum
belagat	lemma	belagat- like keyif
biat	lemma	biat- like keyif
boomer	1	boomerlar	2	boomerı	6	boomerda
bootloader	1	bootloaderlar	2	bootloaderı	6	bootloaderda
bostancılık	acc_sg	bostancılığ- like kiriş	lemma	bostancılık- like keyif
bozuntu	2	bozuntuyı	15	bozuntumız
bronş	2	bronşı	12	bronşım
bufalo	2	bufaloyı	15	bufalomız
cemaat	lemma	cemaat- like keyif
cerahat	lemma	cerahat- like keyif
challenge	1	challengelar	2	challengeı	6	challengeda
chat	lemma	chat- like keyif
developer	1	developerlar	2	developerı	6	developerda	12	developerım
deyyus	2	deyyusyı	15	deyyusmız
dikkat	lemma	dikkat- like keyif
dikkuyruk	2	kılkuyruğu	12	kılkuyruğum
dişleklik	acc_sg	dişlekliği- like kiriş
drone	1	dronelar	2	droneu	6	droneda
düşmanlık	2	düşmalığı	12	düşmalığım
düşüncecilik	acc_sg	düşüceciliğ- like kiriş
emîrlik	acc_sg	emirliğ- like kiriş
enjeksiyon	2	enjeksiyonı	12	enjeksiyonım
esneklik	acc_sg	esneğ- like kiriş
fek	acc_sg	fekk- like kiriş
fen	acc_sg	fenn- like kiriş
feragat	lemma	feragat- like keyif
fikircilik	acc_sg	fikircliğ- like kiriş
gigabyte	1	gigabytelar	2	gigabyteı	6	gigabyteda
gobit	acc_sg	gobiğ- like kiriş
göğüs	6	göğüste
hac	2	haccı	12	haccım
had	1	hadler	2	haddi	6	hadde	12	haddim
hak	2	hakkı	12	hakkım
hakikat	lemma	hakikat- like keyif
harf	lemma	harf- like keyif
hat	2	hattı
haz	2	hazzı	12	hazzım
helak	lemma	helak- like keyif
hilkat	lemma	hilkat- like keyif
his	2	hissi	6	histe	12	hissim
hizip	acc_sg	hizb- like kiriş
hâk	lemma	hâk- like keyif
idrak	lemma	idrak- like keyif
ihbar	2	ıtrı	12	ıtrım
imsak	lemma	imsak- like keyif
istimlak	lemma	istimlak- like keyif
itaat	lemma	itaat- like keyif
iştirak	lemma	iştirak- like keyif
kabahat	lemma	kabahat- like keyif
kalp	acc_sg	kalb- like kiriş	lemma	kalp- like keyif
kanaat	lemma	kanaat- like keyif
kanama	1	kanamaler	2	kanamayi	6	kanamade
karaleylek	acc_sg	karaleyliğ- like kiriş
kavakçılık	2	karanfilciliğı	12	karanfilciliğım
kaval	2	kavalu	12	kavalum
kayıp	2	kaybı	12	kaybım
kayıt	2	kaydı	12	kaydım
kettle	1	kettlelar	2	kettleı	6	kettleda	12	kettleım
kolan	1	kolanler	2	kolanyi	6	kolande	15	kolanmiz	36	kolanme
kutup	2	kutbu	12	kutbum
kıraat	lemma	kıraat- like keyif
lakayıtlık	2	lakaytlığı
like	1	likelar	2	likeı	6	likeda	12	likeım
liyakat	lemma	liyakat- like keyif
lügat	lemma	lügat- like keyif
medih	acc_sg	meth- like kiriş
menfaat	lemma	menfaat- like keyif
mümas	2	mümassı
nasihat	lemma	nasihat- like keyif
nesnellik	acc_sg	objektifliğ- like kiriş
olgunluk	2	oglunluğu	12	oglunluğum
olma	10	olmayın	12	olmayım	14	olmayı
plâk	2	plağı	12	plağım
podcast	lemma	podcast- like keyif
rabıt	2	raptı
refakat	lemma	refakat- like keyif
saat	lemma	saat- like keyif
sadakat	lemma	sadakat- like keyif
sağlamlık	2	sağlamliğı	12	sağlamliğım
selika	1	selikaler	2	selikayi	6	selikade	15	selikamiz	36	selikame
semahat	lemma	semahat- like keyif
serpantin	1	serpantinlar	2	serpantinyı	6	serpantinda	15	serpantinmız	36	serpantinma	37	serpantinna	49	serpantinnda	61	serpantinndan
seyahat	lemma	seyahat- like keyif
simgecilik	acc_sg	simgeciliiğ- like kiriş
single	1	singlelar	2	singleı	6	singleda
siyonizm	1	siyonizmlar	2	siyonizmu	6	siyonizmda	12	siyonizmum
soğukkanlılık	2	soğukanlılığıı	12	soğukanlılığıım
su	10	suyun	12	suyum	14	suyu
suizan	2	suizannı
sübyancılık	12	sübyancılığım	14	sübyancılığı
sürat	lemma	sürat- like keyif
sıhhat	lemma	sıhhat- like keyif
sır	2	sırrı	12	sırrım
tacil	1	tacillar	2	tacilu	6	tacilda
takat	lemma	takat- like keyif
tebeddül	2	teceddülü	12	teceddülüm
tıp	2	tıbbı	12	tıbbım
uğursuzluk	2	yağmursuzluğu
vaat	acc_sg	vaad- like kiriş	lemma	vaat- like keyif
valf	lemma	valf- like keyif
vals	lemma	vals- like keyif
vecih	acc_sg	veçh- like kiriş
yurtlu	2	yurtluyı	15	yurtlumız
zam	2	zammı	12	zammım
zorunluluk	2	zornunluluğu	12	zornunluluğum
zül	2	züllü	12	züllüm
zülüf	6	zülüfte
üs	2	üssü	6	üste	12	üssüm
şefkat	lemma	şefkat- like keyif
şüpheci	acc_sg	şüpheciliğ- like kiriş
şık	2	şıkkı	12	şıkkım
"#,
    ),
};
