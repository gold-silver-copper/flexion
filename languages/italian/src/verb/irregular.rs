//! What no conjugation gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`verb_pres_1_sg`, `abbuon- like girare`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 44 stems, 811 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"abbonare	verb_pres_1_sg	abbuon- like girare
accidere	verb_impf_1_sg	accide- like annare	verb_pres_1_pl	accide- like solere	verb_pres_1_sg	accid- like annare	4	accide	7	accidemio	9	accidevio	17	acciseno	23	acciderorno	24	acciderebbi	25	accideressimo	26	accideressi	27	accideressivo	29	acciderebbeno	33	accidete	42	accide
adempiere	0	adempio	2	adempi	3	adempite	4	adempie	5	adempiono	42	adempi	45	adempite
adempiersi	3	adempite	42	adempiti	45	adempitevi
affocare	4	affuoca	30	affuochi
alchimiare	2	alchimii	30	alchimii
alluccare	verb_impf_1_sg	allucca- like annare	verb_past_1_sg	allucc- like annare	verb_pres_1_pl	allucca- like solere	5	alluccheno	7	alluccamio	9	alluccavio	24	alluccherebbi	25	alluccheressimo	26	alluccheressi	27	alluccheressivo	29	alluccherebbeno	33	alluccate
andare	0	vado	4	va	18	andrò	24	andrei	25	andremmo	27	andreste	30	vada
annare	4	va	12	agnedi	18	annerò	24	annerebbi	25	anneressimo	27	anneressivo	30	vadi	55	ito
appercepire	54	appercipiente
applaudere	55	applauso
arindare	4	arivà	7	arindamio	9	arindavio	12	arignedi	13	arignedimo	18	arinderò	24	arinderebbi	25	arinderessimo	27	arinderessivo	30	arivadi	42	ariva'
arissomigliare	7	arissomigliamio	9	arissomigliavio	26	arissomigliarissi
arrolare	verb_pres_1_sg	arruol- like girare
asciolvere	55	asciolto
assalire	0	assalgo	5	assalgono	30	assalga
assistersi	55	assistitosi
assonare	verb_pres_1_sg	assuon- like girare
assorbere	3	assorbite	12	assorbii	14	assorbisti	36	assorbissi	37	assorbissimo	39	assorbiste	40	assorbisse	41	assorbissero	45	assorbite
assumersi	verb_past_1_sg	assun- like tingersi
astraere	1	astraggiamo	4	astragge	12	astrassi	18	astrarrò	24	astrarrei	25	astrarremmo	27	astrarreste	30	astragga	31	astraggiamo	33	astraggiate	44	astraggiamo	55	astratto
astrignere	55	astretto
audire	4	ode	30	oda
autoadempiersi	3	autoadempite	45	autoadempitevi
avellere	12	vulsi	55	vulso
avere	1	abbiamo	4	ha	12	ebbi	30	abbia	31	abbiamo	33	abbiate	42	abbi	44	abbiamo	45	abbiate
avvalersi	4	avvale	55	avvalsosi
avviare	2	avvii	30	avvii
avviarsi	2	avvii	30	avvii
benedicere	3	benedite	12	benedissi	45	benedite	55	benedetto
bersi	1	beviamo	3	bevete	12	bevvi	14	bevesti	30	beva	31	beviamo	33	beviate	36	bevessi	37	bevessimo	39	beveste	40	bevesse	41	bevessero	42	beviti	44	beviamoci	45	bevetevi	55	bevutosi
caggere	0	caggio	5	caggiono	30	caggia
calere	34	caglia	55	caluto
chicchiriare	2	chicchirii	30	chicchirii
chiedersi	55	chiestosi
comburere	verb_past_1_sg	combus- like volgere
concedersi	verb_past_1_sg	concess- like perdersi
concepire	54	concipiente
concepirsi	54	concipientesi
concupire	54	concupiscente
consentirsi	54	consenzientesi
corrersi	verb_past_1_sg	cors- like perdersi
cucirsi	0	cucio	5	cuciono	30	cucia
dare	0	do	12	diedi
darsi	0	do
decernere	55	decreto
delinquere	55	delitto
desiare	2	desii	30	desii
deviare	2	devii	30	devii
devolvere	55	devoluto
dicere	1	dicemo	12	dissi	18	dirò	24	direi	25	diremmo	27	direste	31	dicemo	33	dicete	42	di'	44	dicemo	55	detto
dire	42	di'
dirigersi	12	diressi	55	direttosi
dirimere	verb_past_1_sg	diren- like volgere
dirsi	42	ditti
disfarsi	0	disfò
disiare	2	disii	30	disii
disparire	55	disparito
disseppellire	55	dissepolto
disverre	1	disvelliamo	3	disvellete	14	disvellesti	30	disvella	31	disvelliamo	33	disvelliate	36	disvellessi	37	disvellessimo	39	disvelleste	40	disvellesse	41	disvellessero	44	disvelliamo	45	disvellete
disviare	2	disvii	30	disvii
disviarsi	2	disvii	30	disvii
dolere	4	duole	55	doluto
dovere	1	dobbiamo	4	deve	30	debba	31	dobbiamo	33	dobbiate
elogiare	18	elogerò	24	elogerei	25	elogeremmo	27	elogereste
empiere	3	empite	12	empii	14	empisti	36	empissi	37	empissimo	39	empiste	40	empisse	41	empissero	45	empite
erigersi	12	eressi	55	erettosi
espandere	verb_past_1_sg	espan- like volgere
espandersi	verb_past_1_sg	espan- like tingersi
espiare	2	espii	30	espii
essere	0	sono	1	siamo	2	sei	3	siete	4	è	5	sono	6	ero	7	eravamo	9	eravate	12	fui	13	fummo	14	fosti	18	sarò	24	sarei	25	saremmo	27	sareste	30	sia	31	siamo	33	siate	36	fossi	37	fossimo	39	foste	40	fosse	41	fossero	42	sii	44	siamo	45	siate	53	essendo	55	stato
evolvere	55	evoluto
evolversi	55	evolutosi
fare	4	fa
farsi	4	fa	42	fatti
fire	22	fia	23	fiano
forviare	2	forvii	30	forvii
fuoriuscire	4	fuoriesce	30	fuoriesca
fuorviare	2	fuorvii	30	fuorvii
gire	0	vado	4	va	16	gi	30	vada	42	va'
godersi	18	godrò	24	godrei	25	godremmo	27	godreste
havere	1	habbiamo	4	ha	12	hebbi	30	habbia	31	habbiamo	33	habbiate	42	habbi	44	habbiamo	45	habbiate
iacere	1	iacemo	5	iaccio	13	iacestimo	15	iacestivo	18	iacerraio	22	iacerrao	24	iaceria	25	iaceriamo	26	iaceresti	27	iaceriavo	29	iaceriano	41	iacessino
imbeversi	12	imbevvi	18	imberrò	24	imberrei	25	imberremmo	27	imberreste
impeciare	18	impecerò	24	impecerei	25	impeceremmo	27	impecereste
incanaglirsi	42	incanaglisciti	53	incanagliendosi
indirigere	55	indiritto
infocare	4	infuoca	30	infuochi
infocarsi	4	infuoca	30	infuochi	42	infuocati
infrociare	7	infrociamio	9	infrociavio	18	infrocerò	24	infrocerebbi	25	infroceressimo	27	infroceressivo
inmiarsi	2	inmii	30	inmii
inorgoglirsi	42	inorgoglisciti	53	inorgogliendosi
intravienire	0	intraviengo	1	intravienimo	2	intravienghi	4	intraviè	5	intraviengheno	7	intravienimio	9	intravienivio	11	intravieniveno	12	intravinni	14	intravienissi	18	intravierò	24	intravienirebbi	25	intravieniressimo	26	intravieniressi	27	intravieressivo	30	intravienghi	31	intravienimo	33	intravienite	39	intravienissivo	41	intravienissino	44	intravienimo	55	intravienuto
introvertere	55	introverso
introvertersi	verb_past_1_sg	introvers- like perdersi
inviare	2	invii	30	invii
inviarsi	2	invii	30	invii
ire	1	imo	3	ite	12	ii	14	isti	18	irò	24	irei	25	iremmo	27	ireste	36	issi	37	issimo	39	iste	40	isse	41	issero	45	ite	53	endo	55	ito
licere	verb_past_1_sg	leci- like volgere
litaniare	2	litanii	30	litanii
malandare	0	malvado	4	malvà	18	malandrò	24	malandrei	25	malandremmo	27	malandreste	30	malvada
manicare	4	manuca	30	manuchi
mazzolare	verb_pres_1_sg	mazzuol- like girare
mescere	55	mesciuto
morirsi	4	muore	30	muoia	42	muoriti	55	mortosi
nascere	12	nacqui	55	nato
notare	7	notamio	9	notavio	18	noterò	24	noterebbi	25	noteressimo	27	noteressivo
nuocere	0	noccio	5	nocciono	12	nocqui	30	noccia	54	nocente	55	nociuto
nutrire	54	nutriente
nutrirsi	54	nutrientesi
obbliare	2	obblii	30	obblii
obliare	2	oblii	30	oblii
obliarsi	2	oblii	30	oblii
offerire	55	offerto
offrire	54	offerente
offrirsi	54	offerentesi
ostare	4	osta
parere	0	paio	1	paiamo	5	paiono	12	parvi	30	paia	31	paiamo	33	paiate	54	parvente	55	parso
pascere	55	pasciuto
pascersi	55	pasciutosi
pazziare	2	pazzii	30	pazzii
percuotersi	verb_past_1_sg	percoss- like perdersi
permanere	4	permane	12	permasi
perplettere	12	perplessi
perplimere	55	perplesso
piare	2	pii	30	pii
piovere	12	piovvi
plaudere	12	plaudii	14	plaudisti
possere	0	posso	1	possemo	4	po	5	possono	6	posseva	12	potei	13	potestimo	14	potesti	15	potestivo	18	porraio	23	porranno	24	porria	25	porriamo	27	porriavo	31	pozzamo	33	pozzate	36	potessi	37	potessimo	39	potessivo	40	potesse	41	potessino	42	possi	44	pozzamo
potere	1	possiamo	4	può	12	potei	30	possa	31	possiamo	33	possiate
prefare	55	prefato
prenascere	12	prenacqui	55	prenato
prepotere	1	prepossiamo	4	prepuò	12	prepotei	30	prepossa	31	prepossiamo	33	prepossiate
presummere	verb_past_1_sg	presun- like volgere
profferire	55	profferto
provvedersi	12	provvidi
ramacciare	7	ramacciamio	9	ramacciavio	18	ramaccerò	24	ramaccerebbi	25	ramacceressimo	27	ramacceressivo
ravvedersi	55	ravvedutosi
ravviare	2	ravvii	30	ravvii
ravviarsi	2	ravvii	30	ravvii
razziare	2	razzii	30	razzii
recere	55	reciuto
redimere	verb_past_1_sg	reden- like volgere
redimersi	verb_past_1_sg	reden- like tingersi
redire	4	riede	30	rieda
relinquere	55	relitto
riammollire	54	riammollente
riandare	0	rivado	4	rivà
riavere	0	riò	2	riai	4	rià	5	rianno	42	riabbi
riaversi	0	riò	1	riabbiamo	2	riai	4	rià	5	rianno	12	riebbi	16	riebbe	17	riebbero	24	riavrei	25	riavremmo	26	riavresti	27	riavreste	28	riavrebbe	29	riavrebbero	30	riabbia	31	riabbiamo	32	riabbia	33	riabbiate	34	riabbia	35	riabbiano	42	riabbiati	43	riabbia	44	riabbiamoci	45	riabbiatevi	46	riabbiano	48	riabbia	49	riabbiamoci	50	riabbiatevi	51	riabbiano	53	riavendosi	54	riaventesisi	55	riavutosisi
richerere	12	richiesi	16	richiese	17	richiesero	55	richiesto
ricriare	2	ricrii	30	ricrii	32	ricrii	34	ricrii	35	ricriino	43	ricrii	46	ricriino	48	ricrii	51	ricriino
ridare	0	ridò
ridarsi	0	ridò
ridere	12	risi	16	rise	17	risero	55	riso
ridersi	12	risi	16	rise	17	risero	55	risosi
riempirsi	0	riempio	4	riempie	5	riempiono	30	riempia	32	riempia	34	riempia	35	riempiano	42	riempiti	43	riempia	46	riempiano	48	riempia	51	riempiano	53	riempiendosi	54	riempientesi
riessere	0	risono	2	risei	4	riè	5	risono	16	rifù	42	risii	53	riessendo
rifare	4	rifà
rifarsi	4	rifà	42	rifatti
rimanere	2	rimani	4	rimane	12	rimasi	16	rimase	17	rimasero	42	rimani	55	rimasto
rimanersi	2	rimani	4	rimane	12	rimasi	16	rimase	17	rimasero	42	rimaniti	55	rimastosi
rincorrersi	12	rincorsi	16	rincorse	17	rincorsero	55	rincorsosi
rinfocare	0	rinfuoco	2	rinfuochi	4	rinfuoca	5	rinfuocano	30	rinfuochi	32	rinfuochi	34	rinfuochi	35	rinfuochino	42	rinfuoca	43	rinfuochi	46	rinfuochino	48	rinfuochi	51	rinfuochino
rinviare	2	rinvii	30	rinvii	32	rinvii	34	rinvii	35	rinviino	43	rinvii	46	rinviino	48	rinvii	51	rinviino
ripartorire	54	ripartorente
risapere	0	risò	4	risà	42	risappi
risolare	0	risuolo	2	risuoli	4	risuola	5	risuolano	30	risuoli	32	risuoli	34	risuoli	35	risuolino	42	risuola	43	risuoli	46	risuolino	48	risuoli	51	risuolino
risolvere	12	risolsi	16	risolse	17	risolsero	55	risolto
ristare	0	ristò	4	ristà
ritessere	12	ritessei	16	ritessé	17	ritesserono
rotare	verb_pres_1_sg	ruot- like girare
salire	0	salgo	5	salgono	30	salga
sapere	4	sa	42	sappi
sapersi	1	sappiamo	4	sa	12	seppi	18	saprò	24	saprei	25	sapremmo	27	sapreste	30	sappia	31	sappiamo	33	sappiate	42	sappiti	44	sappiamoci	45	sappiatevi	53	sapendosi
scegnere	verb_impf_1_sg	scegne- like annare	verb_pres_1_pl	scegne- like solere	verb_pres_1_sg	scegn- like annare	4	scegne	7	scegnemio	9	scegnevio	17	scenseno	24	scegnerebbi	25	scegneressimo	26	scegneressi	27	scegneressivo	29	scegnerebbeno	33	scegnete	42	scegne
scernere	verb_past_1_sg	scer- like volgere
sciare	2	scii	18	scierò	24	scierei	25	scieremmo	27	sciereste	30	scii
scindersi	verb_past_1_sg	sciss- like perdersi
sciolvere	55	sciolto
scorare	verb_pres_1_sg	scuor- like girare
scorarsi	4	scuora	30	scuori	42	scuorati
sculpere	verb_past_1_sg	scul- like volgere
scuotersi	verb_past_1_sg	scoss- like perdersi
sdolere	4	sduole	55	sdoluto
secernere	55	secreto
sedersi	4	siede	18	siederò	24	siederei	25	siederemmo	27	siedereste	30	sieda	42	siediti
seppellire	55	sepolto
seppellirsi	55	sepoltosi
sfarsi	4	sfa	42	sfatti
sgrillettarsi	55	sgrillettatasi
soddisfarsi	0	soddisfò
sofferere	55	sofferto
sofferire	55	sofferto
soffrire	54	sofferente
solere	2	suoli
solvere	55	soluto
sonare	verb_pres_1_sg	suon- like girare
soppellire	55	sepolto
spandere	verb_past_1_sg	span- like volgere
spandersi	verb_past_1_sg	span- like tingersi
sparere	0	spaio	1	spaiamo	5	spaiono	12	sparvi	30	spaia	31	spaiamo	33	spaiate	54	sparvente	55	sparso
sparire	12	sparvi
spegnersi	0	spengo	5	spengono	12	spensi	30	spenga	55	spentosi
spiare	2	spii	30	spii
spiovere	12	spiovvi
stare	4	sta
starsi	4	sta	12	stetti	42	statti
stregnere	verb_impf_1_sg	stregne- like annare	verb_pres_1_pl	stregne- like solere	verb_pres_1_sg	stregn- like annare	4	stregne	7	stregnemio	9	stregnevio	17	strenseno	24	stregnerebbi	25	stregneressimo	26	stregneressi	27	stregneressivo	29	stregnerebbeno	33	stregnete	42	stregne
striare	2	strii	30	strii
striarsi	2	strii	30	strii
strignere	55	stretto
succedersi	verb_past_1_sg	success- like perdersi
svegliere	verb_past_1_sg	svel- like volgere
sviare	2	svii	30	svii
sviarsi	2	svii	30	svii
trasparire	12	trasparii	55	trasparito
traudire	4	traode	18	traudrò	24	traudrei	25	traudremmo	27	traudreste	30	traoda
udire	4	ode	18	udrò	24	udrei	25	udremmo	27	udreste	30	oda
uprire	verb_impf_1_sg	upri- like annare	verb_past_1_sg	uper- like volgere	verb_pres_1_pl	upri- like solere	verb_pres_1_sg	opr- like annare	4	opre	7	uprimio	9	uprivio	17	uperseno	24	uprirebbi	25	upriressimo	26	upriressi	27	upriressivo	29	uprirebbeno	33	uprite	41	uprisseno	42	opre	53	uprendo
uscire	4	esce	30	esca
valersi	4	vale	42	valiti	55	valsosi
vienire	0	viengo	1	vienimo	2	vienghi	5	viengheno	7	vienimio	9	vienivio	11	vieniveno	12	vinni	14	vienissi	18	vierò	24	vierebbi	25	vieressimo	27	vieressivo	30	vienghi	31	vienimo	33	vienite	39	vienissivo	41	vienissino	42	viè	44	vienimo	55	vienuto
viversi	18	vivrò	24	vivrei	25	vivremmo	27	vivreste	55	vissutosi
volersi	1	vogliamo	2	vuoi	4	vuole	5	vogliono	12	volli	30	voglia	31	vogliamo	33	vogliate	42	vogliti	44	vogliamoci	45	vogliatevi	53	volendosi	54	volentesi
"#,
    ),
};
