//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`adjective_nom_pl`, `aikaansaav- like laiton`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 35 stems, 468 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"aikaansaapa	adjective_nom_pl	aikaansaav- like laiton
aikaavievä	5	aikaavieviä	7	aikaavievissä
ala-	12	alla	14	alta	16	alle	28	alempi	29	alin
apokalyptinen	4	apokalyptista	5	apokalyptisia	6	apokalyptisessa	7	apokalyptisissa
arvostetumpi	1	arvostetummät	4	arvostetumpää	5	arvostetumpiä	10	arvostetumpään
chic	adjective	chic- like abstrakti	adjective_nom_pl	chic- like abstrakti
efferentti	4	efferenttia	5	efferentteja	6	efferentissa	7	efferenteissa	18	efferenttina
emeettinen	4	emeettista	5	emeettisia	6	emeettisessa	7	emeettisissa
ensimmäinenkolmatta	4	ensimmäistäkolmatta	5	ensimmäisiäkolmatta	6	ensimmäisessäkolmatta	7	ensimmäisissäkolmatta	8	ensimmäisestäkolmatta	9	ensimmäisistäkolmatta	18	ensimmäisenäkolmatta	19	ensimmäisinäkolmatta
eri	13	erillään	17	erilleen	21	erikseen
esi-	6	edessä	8	edestä	10	eteen	11	esiin	12	edellä	13	esillä	14	edeltä	15	esiltä	16	edelle	17	esille	24	etenkin
esineellinen	4	esineellista	5	esineellisia	6	esineellisessa	7	esineellisissa
etevin	1	etevimmat	4	etevinta	5	etevimpia	10	etevimpaan
etimmäinen	28	etummaisempi	29	etummaisin
etä-	18	etänä
fäärinkielinen	4	fäärinkielista	5	fäärinkielisia	6	fäärinkielisessa	7	fäärinkielisissa
gurmee	3	gurmeiden	5	gurmeita	7	gurmeissa	10	gurmeehen	11	gurmeihin	25	gurmein	27	gurmeine
halal	adjective	halal- like abstrakti	adjective_nom_pl	halal- like abstrakti
halpa	adjective	halp- like vahva	adjective_nom_pl	halv- like vahva
halpis	4	halpista	5	halpiksia	6	halpiksessa	7	halpiksissa
handsfree	4	handsfreetä	5	handsfreeitä	6	handsfreessä	7	handsfreeissä	10	handsfreehin
hapan	adjective	happam- like matala	adjective_nom_pl	happam- like laiton	4	hapanta
hapanimelä	5	hapanimeliä	7	hapanimelissä
haram	adjective	haram- like abstrakti	adjective_nom_pl	haram- like abstrakti
harhaanvievä	5	harhaanvieviä	7	harhaanvievissä
harras	adjective	harta- like paljas	adjective_nom_pl	harta- like laiton	4	harrasta
heidänlaisensa	4	heidänlaistaan	5	heidänlaisiaan	6	heidänlaisessaan	7	heidänlaisissaan	16	heidänlaiselleen	17	heidänlaisilleen	20	heidänlaisekseen	21	heidänlaisikseen	27	heidänlaisineen
hiljempi	1	hiljemmat	4	hiljempaa	5	hiljempia	10	hiljempaan
hysteerinen	4	hysteerista	5	hysteerisia	6	hysteerisessa	7	hysteerisissa
hyvä	28	parempi	29	paras
hänenlaisensa	4	hänenlaistaan	5	hänenlaisiaan	6	hänenlaisessaan	7	hänenlaisissaan	16	hänenlaiselleen	17	hänenlaisilleen	20	hänenlaisekseen	21	hänenlaisikseen	27	hänenlaisineen
järkeenkäypä	adjective_nom_pl	järkeenkäyv- like laiton
kade	1	kateet	3	kateiden	5	kateita	10	kateeseen	11	kateisiin	27	kateine
kahdeksastoista	1	kahdeksannettoista	3	kahdeksansientoista	4	kahdeksattatoista	5	kahdeksansiatoista	10	kahdeksanteentoista	11	kahdeksansiintoista	27	kahdeksansinetoista
kahdestoista	1	kahdennettoista	3	kahdensientoista	4	kahdettatoista	5	kahdensiatoista	10	kahdenteentoista	11	kahdensiintoista	27	kahdensinetoista
kaikkinielevä	5	kaikkinieleviä	7	kaikkinielevissä
kauko-	4	kaukaa	18	kaukana	20	kauaksi	24	kauan	28	kauempi	29	kauin
kempi	adjective_nom_pl	kemm- like abstrakti	18	kempinä	19	kempeinä
keski-	4	keskeä	12	keskellä	14	keskeltä	16	keskelle	18	keskenään	24	kesken
keskiverto	1	keskiverrot
kestopäällysteinen	4	kestopäällysteista	5	kestopäällysteisia	6	kestopäällysteisessa	7	kestopäällysteisissa
kiirus	1	kiiruut	7	kiiruissa	9	kiiruista	10	kiiruuseen	13	kiiruilla	15	kiiruilta	17	kiiruille	19	kiiruina	21	kiiruiksi	23	kiiruitta	25	kiiruin
kintsana	29	kintsanoin
kivempi	1	kivemmat	4	kivempaa	5	kivempia	10	kivempaan
kolmastoista	1	kolmannettoista	3	kolmansientoista	4	kolmattatoista	5	kolmansiatoista	10	kolmanteentoista	11	kolmansiintoista	27	kolmansinetoista
kompura	29	kompuroin
kreisein	1	kreiseimmat	4	kreiseinta	5	kreiseimpia	10	kreiseimpaan
kretliini	4	kretliinia	5	kretliineja	6	kretliinissa	7	kretliineissa
kukkurapää	4	kukkurapäätä	10	kukkurapäähän	11	kukkurapäihin
kuudestoista	1	kuudennettoista	3	kuudensientoista	4	kuudettatoista	5	kuudensiatoista	10	kuudenteentoista	11	kuudensiintoista	27	kuudensinetoista
kuusikymmenluku	1	kuusikymmenluvut	18	kuusikymmenlukuna	19	kuusikymmenlukuina
kylläisempi	1	kylläisemmat	4	kylläisempaa	5	kylläisempia	10	kylläisempaan
lenko	1	lengot	18	lenkona	19	lenkoina
liki-	12	likellä	14	likeltä	16	likelle
lyhyt	29	lyhin
lähi-	12	lähellä	14	läheltä	16	lähelle	18	läsnä	28	lähempi	29	lähin
läppä	3	läppien	5	läppiä	7	läpissä	11	läppiin	25	läpin	27	läppine
maataviljelevä	5	maataviljeleviä	7	maataviljelevissä
makee	3	makeiden	5	makeita	7	makeissa	10	makeehen	11	makeihin	25	makein	27	makeine
marras	adjective	marta- like paljas	adjective_nom_pl	marta- like laiton	4	marrasta
marto	1	marrot
matta	adjective	matt- like vahva	adjective_nom_pl	mat- like vahva
neljästoista	1	neljännettoista	3	neljänsientoista	4	neljättätoista	5	neljänsiätoista	10	neljänteentoista	11	neljänsiintoista	27	neljänsinetoista
neuroepätyypillisyys	adjective	neuroepätyypillisyyks- like matala	1	neuroepätyypillisyydet	4	neuroepätyypillisyyttä	7	neuroepätyypillisyyksissä	9	neuroepätyypillisyyksistä	10	neuroepätyypillisyyteen	13	neuroepätyypillisyyksillä	15	neuroepätyypillisyyksiltä	17	neuroepätyypillisyyksille	18	neuroepätyypillisyytenä	21	neuroepätyypillisyyksiksi	23	neuroepätyypillisyyksittä	25	neuroepätyypillisyyksin
nirppa	adjective	nirpp- like vahva	adjective_nom_pl	nirp- like vahva
okei	3	okeiden	5	okeita	7	okeissa	10	okeihin	11	okeihin	25	okein	27	okeine
onnetoin	adjective	onnettom- like matala	adjective_nom_pl	onnettom- like laiton	4	onnetointa
pahaenteisempi	1	pahaenteisemmät	4	pahaenteisempää	5	pahaenteisempiä	10	pahaenteisempään
paljo	28	enempi	29	enin
paras	adjective	parha- like paljas	adjective_nom_pl	parha- like laiton	4	parasta
pastellinsävyinen	4	pastellinsävyista	5	pastellinsävyisia	6	pastellinsävyisessa	7	pastellinsävyisissa
peeaa	10	peeaahan	11	peeaihin
peilimäinen	29	peilimäisein
peilityven	adjective	peilityven- like tasainen	3	peilityvenien
pika-	4	pikaa	18	pikana	24	pian
pikkusievä	5	pikkusieviä	7	pikkusievissä
pitkä	28	pidempi	29	pisin
poismennyt	5	poismenneitä	6	poismenneessä	7	poismenneissä
polygeneettinen	4	polygeneettista	5	polygeneettisia	6	polygeneettisessa	7	polygeneettisissa
poppa	3	poppien	5	poppia	7	popissa	11	poppiin	25	popin	27	poppine	28	popempi
pro	10	prohon
psykoanalyyttinen	4	psykoanalyyttista	5	psykoanalyyttisia	6	psykoanalyyttisessa	7	psykoanalyyttisissa
pulleva	28	pullevəmpi
puolituhatta	1	puolettuhannet	2	puolentuhannen	3	puoltentuhansien	4	puoltatuhatta	5	puoliatuhansia	6	puolessatuhannessa	7	puolissatuhansissa	8	puolestatuhannesta	9	puolistatuhansista	10	puoleentuhanteen	11	puoliintuhansiin	12	puolellatuhannella	13	puolillatuhansilla	14	puoleltatuhannelta	15	puoliltatuhansilta	16	puolelletuhannelle	17	puolilletuhansille	18	puolenatuhantena	19	puolinatuhansina	20	puoleksituhanneksi	21	puoliksituhansiksi	22	puolettatuhannetta	23	puolittatuhansitta	25	puolintuhansin	27	puolinetuhansine
pyörein	1	pyöreimmat	4	pyöreinta	5	pyöreimpia	10	pyöreimpaan
railakka	28	railakkaampi	29	railakkain
rampa	adjective_nom_pl	ramm- like vahva	19	rampoina
ravinteinen	28	raviteisempi	29	raviteisin
rela	28	relampi
rietas	1	riettaat	10	riettaaseen
risa	28	risampi
sees	1	sekeet	10	sekeeseen
seisminen	4	seismista	5	seismisia	6	seismisessa	7	seismisissa
seitsemästoista	1	seitsemännettoista	3	seitsemänsientoista	4	seitsemättätoista	5	seitsemänsiätoista	10	seitsemänteentoista	11	seitsemänsiintoista	27	seitsemänsinetoista
seka-	6	seassa	8	seasta	10	sekaan
sikahalpa	adjective	sikahalp- like vahva	adjective_nom_pl	sikahalv- like vahva
sisä-	6	sisässä	8	sisästä	10	sisään	12	sisällä	14	sisältä	16	sisälle	28	sisempi	29	sisin
spesifinen	4	spesifista	5	spesifisia	6	spesifisessa	7	spesifisissa
suklaapäällysteinen	4	suklaapäällysteista	5	suklaapäällysteisia	6	suklaapäällysteisessa	7	suklaapäällysteisissa
suoti	adjective	suot- like abstrakti	adjective_nom_pl	suod- like abstrakti
syndaktylinen	4	syndaktylista	5	syndaktylisia	6	syndaktylisessa	7	syndaktylisissa
taka-	4	takaa	18	takana	20	taakse
tax-free	10	tax-freehin
tuliterä	5	tuliteriä	7	tuliterissä
turta	1	turrat	18	turtana	19	turtina
tuulenpieksemä	5	tuulenpieksemiä	7	tuulenpieksemissä
tylppä	3	tylppien	5	tylppiä	7	tylpissä	11	tylppiin	25	tylpin	27	tylppine	28	tylpempi
tyven	adjective	tyven- like tasainen	3	tyvenien
ulko-	4	ulkoa	12	ulolla	14	ulolta	16	ulolle	18	ulkona	28	ulompi	29	uloin
useanlainen	28	useammanlainen	29	useimmanlainen
vakiotyyppinen	4	vakiotyyppista	5	vakiotyyppisia	6	vakiotyyppisessa	7	vakiotyyppisissa
valantehnyt	5	valantehneitä	6	valantehneessä	7	valantehneissä
vasen	adjective	vasemp- like matala	4	vasenta
viheriä	29	viheriöin
viidesneljättä	4	viidettäneljättä	8	viidennestäneljättä	9	viidensistäneljättä	14	viidenneltäneljättä	15	viidensiltäneljättä	22	viidennettäneljättä	23	viidensittäneljättä
viidestoista	1	viidennettoista	3	viidensientoista	4	viidettätoista	5	viidensiätoista	10	viidenteentoista	11	viidensiintoista	27	viidensinetoista
viidestuhannes	4	viidettätuhannetta	5	viidensiätuhannensia	6	viidennessätuhannennessa	7	viidensissätuhannensissa	8	viidennestätuhannennesta	9	viidensistätuhannensista	18	viidentenätuhannentena	19	viidensinätuhannensina
viilein	1	viileimmat	4	viileinta	5	viileimpia	10	viileimpaan
vinhin	1	vinhimmat	4	vinhinta	5	vinhimpia	10	vinhimpaan
vänkä	adjective_nom_pl	väng- like laiton	18	vänkänä	19	vänkinä
yhdeksästoista	1	yhdeksännettoista	3	yhdeksänsientoista	4	yhdeksättätoista	5	yhdeksänsiätoista	10	yhdeksänteentoista	11	yhdeksänsiintoista	27	yhdeksänsinetoista
yhdestoista	1	yhdennettoista	3	yhdensientoista	4	yhdettätoista	5	yhdensiätoista	10	yhdenteentoista	11	yhdensiintoista	27	yhdensinetoista
yleiskielinen	4	yleiskielista	5	yleiskielisia	6	yleiskielisessa	7	yleiskielisissa
ylä-	10	yleensä	12	yllä	14	yltä	16	ylle	24	ylen	28	ylempi	29	ylin
"#,
    ),
};
