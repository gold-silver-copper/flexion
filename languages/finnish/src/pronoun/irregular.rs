//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`nom_pl`, `minu- like meikä`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 7 stems, 423 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"eräs	2	erään	3	eräiden|eräitten	4	erästä	7	eräissä	11	eräisiin	16	eräälle
hän	2	hänen	7	heissä	16	hänelle
ite	2	ittensä	16	itelleen	18	ittenään	20	itekseen|iteks
itsekukin	3	itsekuidenkin|itsekuittenkin	4	itsekutakin	6	itsekussakin	7	itsekuissakin	10	itsekuhunkin
itsemme	4	itseämme	6	itsessämme	8	itsestämme	10	itseemme	12	itsellämme	14	itseltämme	16	itsellemme	18	itsenämme	20	itseksemme	22	itsettämme
itsenne	4	itseänne	6	itsessänne	8	itsestänne	10	itseenne	12	itsellänne	14	itseltänne	16	itsellenne	18	itsenänne	20	itseksenne	22	itsettänne
itsensä	4	itseään|itseänsä	6	itsessään|itsessänsä	8	itsestään|itsestänsä	10	itseensä	12	itsellään|itsellänsä	14	itseltään|itseltänsä	16	itselleen|itsellensä	18	itsenään|itsenänsä	20	itsekseen|itseksensä	22	itsettään|itsettänsä
itsesi	18	itsenäsi
itte	2	ittensä	16	ittelleen	20	ittekseen|itteks
joka	3	joiden|joitten	7	joissa	10	johon	16	jolle
jokin	3	joidenkin|joittenkin	4	jotakin|jotain	5	joitakin|joitain	6	jossakin|jossain	7	joissakin|joissain	8	jostakin|jostain	9	joistakin|joistain	10	johonkin	12	jollakin|jollain	13	joillakin|joillain	14	joltakin|joltain	15	joiltakin|joiltain	18	jonakin|jonain	19	joinakin|joinain
joku	1	jotkut	2	jonkun	3	joidenkuiden|joittenkuitten	4	jotakuta	5	joitakuita	6	jossakussa	7	joissakuissa	8	jostakusta	9	joistakuista	10	johonkuhun	11	joihinkuihin	12	jollakulla	13	joillakuilla	14	joltakulta	15	joiltakuilta	16	jollekulle	17	joillekuille	18	jonakuna	19	joinakuina	20	joksikuksi	21	joiksikuiksi	22	jottakutta	23	joittakuitta	25	joinkuin	27	joinekuine
jompikumpi	1	jommatkummat	2	jommankumman	3	jompienkumpien	4	jompaakumpaa	5	jompiakumpia	6	jommassakummassa	7	jommissakummissa	8	jommastakummasta	9	jommistakummista	10	jompaankumpaan	11	jompiinkumpiin	12	jommallakummalla	13	jommillakummilla	14	jommaltakummalta	15	jommiltakummilta	16	jommallekummalle	17	jommillekummille	18	jompanakumpana	19	jompinakumpina	20	jommaksikummaksi	21	jommiksikummiksi	22	jommattakummatta	23	jommittakummitta	25	jomminkummin	27	jompinekumpine
kaikki	2	kaiken	4	kaikkea	7	kaikissa	10	kaikkeen	16	kaikelle	18	kaikkena	19	kaikkina
kenkin	2	kenenkin	3	keidenkin|keittenkin	6	kenessäkin	7	keissäkin	10	keneenkin|kehenkin	12	kenelläkin|kelläkin	14	keneltäkin|keltäkin	16	kenellekin|kellekin	18	kenenäkin|kenäkin
kuka	1	ketkä	2	kenen	3	keiden|keitten	4	ketä	7	keissä	10	keneen|kehen	12	kenellä|kellä	14	keneltä|keltä	16	kenelle|kelle	18	kenenä|kenä
kukaan	0	kukaan|kenkään	1	ketkään	2	kenenkään	3	keidenkään|keittenkään	4	ketään	5	keitään|keitäkään	6	kenessäkään	7	keissäkään	8	kenestäkään	9	keistäkään	10	keneenkään	12	kenelläkään	13	keilläkään	14	keneltäkään	15	keiltäkään	16	kenellekään	17	keillekään	18	kenenäkään	19	keinäkään	22	kenettäkään	23	keittäkään	25	kuinkaan
kukakin	2	kenenkin	3	keidenkin|keittenkin	6	kenessäkin	7	keissäkin	10	keneenkin|kehenkin	12	kenelläkin|kelläkin	14	keneltäkin|keltäkin	16	kenellekin|kellekin	18	kenenäkin|kenäkin
kukin	3	kuidenkin|kuittenkin	4	kutakin	6	kussakin	7	kuissakin	10	kuhunkin
kumpainenkaan	2	kumpaisenkaan	3	kumpaistenkaan|kumpaisienkaan	4	kumpaistakaan	7	kumpaisissakaan	10	kumpaiseenkaan	16	kumpaisellekaan	18	kumpaisenakaan	19	kumpaisinakaan
kumpikaan	2	kummankaan	3	kumpienkaan	4	kumpaakaan	7	kummissakaan	10	kumpaankaan	16	kummallekaan	18	kumpanakaan	19	kumpinakaan
kumpikin	2	kummankin	3	kumpienkin	4	kumpaakin	5	kumpiakin	7	kummissakin	10	kumpaankin	11	kumpiinkin	16	kummallekin	18	kumpanakin	19	kumpinakin
me	nom_pl	minu- like meikä	nom_sg	minä- like kuka	10	minuun
meikäpoika	2	meikäpojan	4	meikäpoikaa	10	meikäpoikaan	16	meikäpojalle	18	meikäpoikana
meikäreikä	nom_pl	meikäreiä- like meikä	4	meikäreikää	10	meikäreikään	18	meikäreikänä	19	meikäreikinä
meikätyttö	nom_pl	meikätytö- like meikä	4	meikätyttöä	10	meikätyttöön	18	meikätyttönä
meikäukko	2	meikäukon	3	meikäukkojen	4	meikäukkoa	5	meikäukkoja	7	meikäukoissa	10	meikäukkoon	11	meikäukkoihin	16	meikäukolle	18	meikäukkona	19	meikäukkoina
mie	2	miun	4	minuu|miuta|minnuu	10	miuun|miuhun|minnuun	16	miulle	20	miuks
mikin	4	mitäkin	6	missäkin
mikä	10	mihin	11	mihin	16	mille	17	mille
mikäkin	1	mitkäkin	2	minkäkin	3	minkäkin	4	mitäkin	6	missäkin	7	missäkin	10	mihinkin	16	millekin
mikälie	1	mitkälie	6	missälie	8	mistälie	10	mihinlie	11	mihinlie	12	millälie	14	miltälie	16	millelie	17	millelie	18	minälie	20	miksilie	21	miksilie
minä	10	minuun
mones	2	monennen	4	monetta	7	monensissa	10	monenteen	16	monennelle	18	monentena
monesko	1	monennetko	2	monennenko	3	monensienko	4	monettako	5	monensiako	6	monennessako	7	monensissako	8	monennestako	9	monensistako	10	monenteenko	11	monensiinko	12	monennellako	13	monensillako	14	monenneltako	15	monensiltako	16	monennelleko	17	monensilleko	18	monentenako	19	monensinako	20	monenneksiko	21	monensiksiko	22	monennettako	23	monensittako	25	monensinko	27	monensineko
moni	2	monen	4	monta|montaa	7	monissa	10	moneen	16	monelle	18	monena|monna
moniahta	2	moniahdan	7	moniahdoissa	10	moniahtaan	16	moniahdalle
monias	1	moniaat|monikaat	2	moniaan|monikaan	3	moniaiden|moniaitten|monikaiden|monikaitten	4	moniasta	5	moniaita|monikaita	6	moniaassa|monikaassa	7	moniaissa|monikaissa	8	moniaasta|monikaasta	9	moniaista|monikaista	10	moniaaseen|monikaaseen	11	moniaisiin|monikaisiin	12	moniaalla|monikaalla	13	moniailla|monikailla	14	moniaalta|monikaalta	15	moniailta|monikailta	16	moniaalle|monikaalle	17	moniaille|monikaille	18	moniaana|monikaana	19	moniaina|monikaina	20	moniaaksi|monikaaksi	21	moniaiksi|monikaiksi	22	moniaatta|monikaatta	23	moniaitta|monikaitta	25	moniain|monikain	27	moniaine|monikaine
monikahta	2	monikahdan	7	monikahdoissa	10	monikahtaan	16	monikahdalle
muu	3	muiden|muitten	4	muuta	7	muissa	10	muuhun
muuan	2	muutaman	4	muuatta	7	muutamissa	10	muutamaan	16	muutamalle
muudan	2	muutaman	4	muudatta	7	muutamissa	10	muutamaan	16	muutamalle
muutama	7	muutamissa
mää	2	mun	10	muhun	16	mulle
se	1	ne	3	niiden|niitten	4	sitä	6	siinä	7	niissä	8	siitä	10	siihen	12	sillä	16	sille
sinä	1	te	7	teissä	10	sinuun
sää	2	sun	16	sulle
te	nom_pl	sinu- like meikä	nom_sg	sinä- like kuka	1	te
toisemme	3	toistemme|toisiemme	5	toisiamme	7	toisissamme	9	toisistamme	11	toisiimme	13	toisillamme	15	toisiltamme	17	toisillemme	19	toisinamme	21	toisiksemme	23	toisittamme	27	toisinemme
toisenne	3	toistenne|toisienne	5	toisianne	7	toisissanne	9	toisistanne	11	toisiinne	13	toisillanne	15	toisiltanne	17	toisillenne	19	toisinanne	21	toisiksenne	23	toisittanne	27	toisinenne
tuo	1	nuo	3	noiden|noitten	4	tuota	7	noissa	10	tuohon
tämä	1	nämä	3	näiden|näitten	4	tätä	7	näissä	10	tähän	16	tälle
tää	2	tän	16	tälle
yks	2	yhen|yhe	4	yhtä|yht	6	yhessä|yhes	7	yksissä|yksis	8	yhestä|yhest	9	yksistä|yksist	10	yhteen|yhtee	11	yksiin|yksii	12	yhellä|yhel	13	yksillä|yksil	14	yheltä|yhelt	15	yksiltä|yksilt	16	yhelle	18	yhtenä	20	yheksi|yheks	21	yksiksi|yksiks
yksi	nom_pl	yhde- like meikä	4	yhtä	5	yksiä	10	yhteen	18	yhtenä
"#,
    ),
};
