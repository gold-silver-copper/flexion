//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with, then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 0 stems, 222 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"af	12	affım
aksu	12	aksuyum
ayıp	12	aybım
badminton	2	badmintonı	10	badmintonın
basketbolculuk	12	basketbolcuğum
belagat	6	belagatte
biat	6	biatte
boomer	1	boomerlar	2	boomerı	6	boomerda	10	boomerın
bootloader	1	bootloaderlar	2	bootloaderı	6	bootloaderda	10	bootloaderın
bostancılık	6	bostancılıkte	12	bostancılığim	17	bostancılıkleri	18	bostancılıklerim	19	bostancılıklerin	20	bostancılıkleri	21	bostancılıklerimiz	22	bostancılıkleriniz	23	bostancılıkleri	29	bostancılıklerini	30	bostancılıklerimi	33	bostancılıklerimizi	34	bostancılıklerinizi	41	bostancılıklerine	42	bostancılıklerime	45	bostancılıklerimize	46	bostancılıklerinize	53	bostancılıklerinde	54	bostancılıklerimde	57	bostancılıklerimizde	58	bostancılıklerinizde	65	bostancılıklerinden	66	bostancılıklerimden	69	bostancılıklerimizden	70	bostancılıklerinizden	77	bostancılıklerinin	78	bostancılıklerimin	81	bostancılıklerimizin	82	bostancılıklerinizin
bozuntu	2	bozuntuyı	10	bozuntunın	15	bozuntumız
bronş	12	bronşım
bufalo	2	bufaloyı	10	bufalonın	15	bufalomız
cemaat	6	cemaatte
cerahat	6	cerahatte
challenge	1	challengelar	2	challengeı	6	challengeda	10	challengeın
chat	6	chatte
developer	1	developerlar	6	developerda	12	developerım
deyyus	2	deyyusyı	10	deyyusnın	15	deyyusmız
dikkat	6	dikkatte
dikkuyruk	12	kılkuyruğum
dişleklik	12	dişlekliğiim
drone	1	dronelar	2	droneu	6	droneda	10	droneun
düşmanlık	12	düşmalığım
düşüncecilik	2	düşüceciliği	10	düşüceciliğin
emîrlik	2	emirliği	10	emirliğin
enjeksiyon	12	enjeksiyonım
esneklik	12	esneğim
fek	2	fekki	10	fekkin
fen	2	fenni
feragat	6	feragatte
fikircilik	2	fikircliği	10	fikircliğin
gigabyte	1	gigabytelar	2	gigabyteı	6	gigabyteda	10	gigabyteın
gobit	12	gobiğim
göğüs	6	göğüste
hac	12	haccım
had	1	hadler	6	hadde	12	haddim
hak	12	hakkım
hakikat	6	hakikatte
harf	6	harfte
hat	2	hattı	10	hattın
haz	12	hazzım
helak	6	helakte
hilkat	6	hilkatte
his	6	histe	12	hissim
hizip	12	hizbim
hâk	6	hâkte
idrak	6	idrakte
ihbar	12	ıtrım
imsak	6	imsakte
istimlak	6	istimlakte
iştirak	6	iştirakte
kabahat	6	kabahatte
kalp	1	kalpler	6	kalpte	12	kalbim
kanaat	6	kanaatte
kanama	1	kanamaler	2	kanamayi	6	kanamade	10	kanamanin
karaleylek	12	karaleyliğim
kavakçılık	12	karanfilciliğım
kaval	12	kavalum
kayıp	12	kaybım
kayıt	12	kaydım
kettle	1	kettlelar	6	kettleda	12	kettleım
kolan	1	kolanler	2	kolanyi	6	kolande	10	kolannin	15	kolanmiz	36	kolanme
kutup	12	kutbum
kıraat	6	kıraatte
lakayıtlık	2	lakaytlığı	10	lakaytlığın
like	1	likelar	6	likeda	12	likeım
liyakat	6	liyakatte
lügat	6	lügatte
medih	2	methi	10	methin
menfaat	6	menfaatte
mümas	2	mümassı	10	mümassın
nasihat	6	nasihatte
nesnellik	12	objektifliğim
olgunluk	12	oglunluğum
olma	12	olmayım
plâk	12	plağım
podcast	6	podcastte
rabıt	2	raptı	10	raptın
refakat	6	refakatte
saat	6	saatte
sadakat	6	sadakatte
sağlamlık	12	sağlamliğım
selika	1	selikaler	2	selikayi	6	selikade	10	selikanin	15	selikamiz	36	selikame
semahat	6	semahatte
serpantin	1	serpantinlar	2	serpantinyı	6	serpantinda	10	serpantinnın	15	serpantinmız	36	serpantinma	37	serpantinna	49	serpantinnda	61	serpantinndan
seyahat	6	seyahatte
simgecilik	2	simgeciliiği	10	simgeciliiğin
single	1	singlelar	2	singleı	6	singleda	10	singleın
siyonizm	1	siyonizmlar	6	siyonizmda	12	siyonizmum
soğukkanlılık	12	soğukanlılığıım
su	12	suyum
suizan	2	suizannı
sübyancılık	12	sübyancılığım
sürat	6	süratte
sıhhat	6	sıhhatte
sır	12	sırrım
tacil	1	tacillar	2	tacilu	6	tacilda	10	tacilun
takat	6	takatte
tebeddül	12	teceddülüm
tıp	12	tıbbım
uğursuzluk	2	yağmursuzluğu	10	yağmursuzluğun
vaat	1	vaatler	2	vaadi	6	vaatte	10	vaadin
valf	6	valfte
vals	6	valste
vecih	12	veçhim
yurtlu	2	yurtluyı	10	yurtlunın	15	yurtlumız
zam	12	zammım
zorunluluk	12	zornunluluğum
zül	12	züllüm
zülüf	6	zülüfte
üs	6	üste	12	üssüm
şefkat	6	şefkatte
şüpheci	12	şüpheciliğim
şık	12	şıkkım
"#,
    ),
};
