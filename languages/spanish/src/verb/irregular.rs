//! What no conjugation gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`verb_pres_1_sg`, `abield- like pasar`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 200 stems, 363 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"abeldar	verb_pres_1_sg	abield- like pasar
ablentar	verb_pres_1_sg	ablient- like pasar
abrirse	30	abra	31	abramos	33	abráis	69	abierto
acender	verb_pres_1_sg	aciend- like curtir
acomendar	verb_pres_1_sg	acomiend- like pasar
adestrar	verb_pres_1_sg	adiestr- like pasar
adormentar	verb_pres_1_sg	adormient- like pasar
aherventar	verb_pres_1_sg	ahervient- like pasar
ahincarse	30	ahínque	57	ahíncate	58	ahínquese	61	ahínquense
alentar	verb_pres_1_sg	alient- like pasar
aliquebrar	verb_pres_1_sg	aliquiebr- like pasar
almorçar	0	almuerço	2	almuerças	4	almuerça	5	almuerçan	12	almorcé	30	almuerce	31	almorcemos	33	almorcéis	57	almuerça
alzarse	57	álzate	58	álcese	61	álcense
amelar	verb_pres_1_sg	amiel- like pasar
amelarchiarse	56	amelarchiáte
andar	verb_pret_1_sg	anduv- like poner
andarse	verb_pret_1_sg	anduv- like poner
aneblar	verb_pres_1_sg	aniebl- like pasar
apacentar	verb_pres_1_sg	apacient- like pasar
apernar	verb_pres_1_sg	apiern- like pasar
aplegar	verb_pres_1_sg	aplieg- like pasar
apretar	verb_pres_1_sg	apriet- like pasar
arderse	6	ardía	30	arda	31	ardamos	33	ardáis	69	ardido
arrendar	verb_pres_1_sg	arriend- like pasar
asentar	verb_pres_1_sg	asient- like pasar
aserrar	verb_pres_1_sg	asierr- like pasar
asir	verb_pres_1_sg	asg- like curtir	verb_subj_1_pl	asg- like conocer	2	ases	57	ase
aspaventar	verb_pres_1_sg	aspavient- like pasar
atender	verb_pres_1_sg	atiend- like curtir
aterrar	verb_pres_1_sg	atierr- like pasar
atestar	verb_pres_1_sg	atiest- like pasar
atravesar	verb_pres_1_sg	atravies- like pasar
aungar	verb_pres_1_sg	aúng- like pasar
autosatisfacerse	57	autosatisfácete
avaharse	56	avaháte
aventar	verb_pres_1_sg	avient- like pasar
avergonzar	30	avergüence	57	avergüenza	58	avergüence	61	avergüencen
avergonzarse	30	avergüence
beldar	verb_pres_1_sg	bield- like pasar
bendecir	69	bendecido
caerse	30	caiga	31	caigamos	33	caigáis
calentar	verb_pres_1_sg	calient- like pasar
cegar	verb_pres_1_sg	cieg- like pasar
cerner	verb_pres_1_sg	ciern- like curtir
cernirse	30	cierna
cerrar	verb_pres_1_sg	cierr- like pasar
chinguiar	verb_pres_1_sg	chingue- like pasar
cimentar	verb_pres_1_sg	cimient- like pasar
cogobernar	verb_pres_1_sg	cogobiern- like pasar
cohibirse	verb_pres_1_sg	cohíb- like freírse
comenzar	30	comience
compungirse	30	compunja	31	compunjamos	33	compunjáis
concertar	verb_pres_1_sg	conciert- like pasar
condolerse	30	conduela
contradecirse	participle	contradicho- like pasar	verb_pres_1_sg	contrad- like seguirse	verb_pret_1_sg	contradij- like reducir	verb_subj_1_pl	contradig- like autoabastecerse	2	contradices	57	contradícete
contrahacer	12	contrahíce	16	contrahízo
contrahacerse	12	contrahíce	16	contrahízo
corroer	55	corroyás
corroerse	57	corróete	58	corróase	61	corróanse
crecentar	verb_pres_1_sg	crecient- like pasar
cubrirse	69	cubierto
dar	3	dais	12	di	13	dimos	16	dio	17	dieron	30	dé	33	deis	37	diéramos	58	dé
darse	12	di	13	dimos	16	dio	17	dieron	30	dé	33	deis	37	diéramos	56	date	57	date	61	dense
decender	verb_pres_1_sg	deciend- like curtir
decernir	16	dicirnió	30	dicierna	31	dicirnamos	33	dicirnáis	37	dicirniéramos	68	dicirniendo
decir	57	di
defender	verb_pres_1_sg	defiend- like curtir
dehender	verb_pres_1_sg	dehiend- like curtir
demonstrar	verb_pres_1_sg	demuestr- like pasar
denegar	verb_pres_1_sg	denieg- like pasar
dentar	verb_pres_1_sg	dient- like pasar
derromper	69	derroto
desacertar	verb_pres_1_sg	desaciert- like pasar
desandar	verb_pret_1_sg	desanduv- like poner
desasentar	verb_pres_1_sg	desasient- like pasar
desasir	30	desasga	31	desasgamos	33	desasgáis
desatentar	verb_pres_1_sg	desatient- like pasar
desaterrar	verb_pres_1_sg	desatierr- like pasar
descender	verb_pres_1_sg	desciend- like curtir
descerrar	verb_pres_1_sg	descierr- like pasar
desdar	12	desdí	13	desdimos	16	desdió	17	desdieron	30	desdé	37	desdiéramos
desdecirse	participle	desdicho- like pasar	verb_pres_1_sg	desd- like seguirse	verb_pret_1_sg	desdij- like reducir	verb_subj_1_pl	desdig- like autoabastecerse	2	desdices	57	desdícete
desencerrar	verb_pres_1_sg	desencierr- like pasar
desferrar	verb_pres_1_sg	desfierr- like pasar
deshelar	verb_pres_1_sg	deshiel- like pasar
desherbar	verb_pres_1_sg	deshierb- like pasar
desherrar	verb_pres_1_sg	deshierr- like pasar
deslendrar	verb_pres_1_sg	desliendr- like pasar
desmelar	verb_pres_1_sg	desmiel- like pasar
desmembrar	verb_pres_1_sg	desmiembr- like pasar
desnevar	verb_pres_1_sg	desniev- like pasar
desosar	verb_pres_1_sg	deshues- like pasar
despedrar	verb_pres_1_sg	despiedr- like pasar
despernar	verb_pres_1_sg	despiern- like pasar
despertar	verb_pres_1_sg	despiert- like pasar
desplegar	verb_pres_1_sg	desplieg- like pasar
despoder	gerund	despudiendo- like pasar	lemma	despod- like querer	verb_pres_1_sg	despued- like curtir	verb_pret_1_sg	despud- like poner
destentar	verb_pres_1_sg	destient- like pasar
desterrar	verb_pres_1_sg	destierr- like pasar
desvaír	verb_pres_1_sg	desvay- like curtir	verb_subj_1_pl	desvay- like conocer	2	desvaes	57	desvae
desventar	verb_pres_1_sg	desvient- like pasar
desvergonzarse	30	desvergüence
desviringuiar	verb_pres_1_sg	desviringue- like pasar
discerner	verb_pres_1_sg	disciern- like curtir
dispertar	verb_pres_1_sg	dispiert- like pasar
distinguirse	30	distinga	31	distingamos	33	distingáis
dolerse	30	duela
emparanoiarse	56	emparanoiáte
emparentar	verb_pres_1_sg	emparient- like pasar
empedrar	verb_pres_1_sg	empiedr- like pasar
encender	verb_pres_1_sg	enciend- like curtir
encomendar	verb_pres_1_sg	encomiend- like pasar
encomenzar	30	encomience
endentar	verb_pres_1_sg	endient- like pasar
engorarse	30	engüere
engrescarse	57	engréscate	58	engrésquese	61	engrésquense
enhestar	verb_pres_1_sg	enhiest- like pasar
enlenzar	30	enlience
enmendar	verb_pres_1_sg	enmiend- like pasar
enmerdar	verb_pres_1_sg	enmierd- like pasar
ensangrentar	verb_pres_1_sg	ensangrient- like pasar
ensarmentar	verb_pres_1_sg	ensarmient- like pasar
entender	verb_pres_1_sg	entiend- like curtir
enterrar	verb_pres_1_sg	entierr- like pasar
entrecerrar	verb_pres_1_sg	entrecierr- like pasar
entredecir	57	entredí
entrepernar	verb_pres_1_sg	entrepiern- like pasar
envergonzar	30	envergüence
equivaler	18	equivaldré	30	equivalga	31	equivalgamos	33	equivalgáis
ercer	30	yerza
erguir	16	irguió	30	irga	31	irgamos	33	irgáis	37	irguiéramos	55	yergás	59	irgamos	68	irguiendo
erguirse	16	irguió	30	yerga	31	irgamos	33	irgáis	37	irguiéramos	68	irguiéndose
errar	verb_pres_1_sg	yerr- like pasar
errarse	30	yerre
escarmentar	verb_pres_1_sg	escarmient- like pasar
eser	0	só	1	sedemos	2	sees	3	seedes	4	siede	5	seyen	6	era	9	érades	12	fu	13	fuemos	15	fuestes	16	fo	17	foron	21	seredes	27	seríades	30	sa	31	samos	33	seades	36	fuera	37	fuéramos	38	fueras	39	fuérades	41	fueran	42	fuese	44	fueses	47	fuesen	48	fuere	50	fueres	51	fuéredes	53	fueren	54	sos	56	seades	57	sé	58	sea	59	seamos	60	seades	61	sean	68	siendo	69	sido
esparcirse	30	esparza	31	esparzamos	33	esparzáis
estar	verb_pret_1_sg	estuv- like poner	30	esté	58	esté
estarse	13	estuvimos	17	estuvieron	30	esté	37	estuviéramos	56	estate	57	estate	61	estense
estender	verb_pres_1_sg	estiend- like curtir
estregar	verb_pres_1_sg	estrieg- like pasar
extender	verb_pres_1_sg	extiend- like curtir
extinguirse	30	extinga	31	extingamos	33	extingáis
far	3	fais	12	fe	16	fo	33	feis
ferrar	verb_pres_1_sg	fierr- like pasar
fregar	verb_pres_1_sg	frieg- like pasar
freír	16	frio	33	friais
freírse	69	frito
fruncirse	30	frunza	31	frunzamos	33	frunzáis
gobernar	verb_pres_1_sg	gobiern- like pasar
gubernar	verb_pres_1_sg	gubiern- like pasar
haber	verb_pres_1_sg	hay- like curtir	verb_pret_1_sg	hub- like poner	verb_subj_1_pl	hay- like conocer	0	he	1	hemos	2	has	57	habe
haberse	verb_pres_1_sg	hay- like curtir	verb_pret_1_sg	hub- like poner	verb_subj_1_pl	hay- like conocer	0	he	1	hemos	2	has	3	habéis	18	habré	54	has
hacendar	verb_pres_1_sg	haciend- like pasar
heder	verb_pres_1_sg	hied- like curtir
helar	verb_pres_1_sg	hiel- like pasar
hender	verb_pres_1_sg	hiend- like curtir
her	3	heis	12	hi	16	hio	33	hais
herbar	verb_pres_1_sg	hierb- like pasar
herrar	verb_pres_1_sg	hierr- like pasar
herventar	verb_pres_1_sg	hervient- like pasar
herver	verb_pres_1_sg	hierv- like curtir
huirse	56	huíte
incensar	verb_pres_1_sg	inciens- like pasar
infernar	verb_pres_1_sg	infiern- like pasar
inflarse	57	ínflate	58	ínflese	61	ínflense
inhestar	30	inhieste	69	inhiesto
intender	verb_pres_1_sg	intiend- like curtir
invernar	verb_pres_1_sg	inviern- like pasar
jamerdar	verb_pres_1_sg	jamierd- like pasar
jeder	verb_pres_1_sg	jied- like curtir
jerber	verb_pres_1_sg	jierb- like curtir
jerver	verb_pres_1_sg	jierv- like curtir
jier	3	jieis	13	jiímos	16	jio	33	jiais	69	jiído
jugarse	30	juegue	58	juéguese	61	juéguense
maldecir	69	maldecido
maloler	verb_pres_1_sg	malhuel- like curtir
malpensar	verb_pres_1_sg	malpiens- like pasar
manifestar	verb_pres_1_sg	manifiest- like pasar
mecerse	30	meza	31	mezamos	33	mezáis
melar	verb_pres_1_sg	miel- like pasar
mentar	verb_pres_1_sg	mient- like pasar
merendar	verb_pres_1_sg	meriend- like pasar
meucar	30	meúque
miar	3	miais	12	mie	16	mio	33	mieis
morderse	30	muerda
negar	verb_pres_1_sg	nieg- like pasar
nevar	verb_pres_1_sg	niev- like pasar
ociarse	57	óciate	58	óciese	61	óciense
ornarse	57	órnate	58	órnese	61	órnense
pensar	verb_pres_1_sg	piens- like pasar
perder	verb_pres_1_sg	pierd- like curtir
perniquebrar	verb_pres_1_sg	perniquiebr- like pasar
plañirse	16	plañó	37	plañéramos	68	plañéndose
plegar	verb_pres_1_sg	plieg- like pasar
poder	gerund	pudiendo- like pasar	lemma	pod- like querer	verb_pres_1_sg	pued- like curtir	verb_pret_1_sg	pud- like poner
podrir	verb_pres_1_sg	pudr- like curtir
podrirse	30	pudra
poner	57	pon
prevaler	18	prevaldré	30	prevalga	31	prevalgamos	33	prevalgáis	57	prevale	58	prevalga	59	prevalgamos
prevalerse	18	prevaldré	30	prevalga	31	prevalgamos	33	prevalgáis	61	preválganse
protegerse	30	proteja	31	protejamos	33	protejáis	67	protegerse
proveer	69	provisto
proveerse	69	provisto
puar	33	pueis	56	pua
pudrir	69	podrido
pudrirse	69	podrido
quebrar	verb_pres_1_sg	quiebr- like pasar
raer	55	rayás
reabrirse	69	reabierto
reapretar	verb_pres_1_sg	reapriet- like pasar
reasentar	verb_pres_1_sg	reasient- like pasar
reaventar	verb_pres_1_sg	reavient- like pasar
recentar	verb_pres_1_sg	recient- like pasar
recomendar	verb_pres_1_sg	recomiend- like pasar
recomenzar	30	recomience
redecir	57	redí
reenterrar	verb_pres_1_sg	reentierr- like pasar
reerguir	verb_pres_1_sg	reírg- like curtir	verb_subj_1_pl	reirg- like conocer
refregar	verb_pres_1_sg	refrieg- like pasar
refrescarse	57	refréscate	58	refrésquese	61	refrésquense
regar	verb_pres_1_sg	rieg- like pasar
regimentar	verb_pres_1_sg	regimient- like pasar
regobernar	verb_pres_1_sg	regobiern- like pasar
rehacer	12	rehíce	16	rehízo
rehacerse	12	rehíce	16	rehízo
rehenchir	verb_pres_1_sg	rehínch- like curtir
rehenchirse	verb_pres_1_sg	rehínch- like freírse
reherrar	verb_pres_1_sg	rehierr- like pasar
rehuir	verb_pres_1_sg	rehúy- like curtir
rehuirse	30	rehúya	56	rehuíte	57	rehúyete	58	rehúyase	61	rehúyanse
rehundir	verb_pres_1_sg	rehúnd- like curtir
remecerse	57	remécete	58	remézase	61	remézanse
remendar	verb_pres_1_sg	remiend- like pasar
remorderse	30	remuerda
rendirse	56	rendite	57	ríndete	58	ríndase	61	ríndanse
renegar	verb_pres_1_sg	renieg- like pasar
replegar	verb_pres_1_sg	replieg- like pasar
repodrir	verb_pres_1_sg	repudr- like curtir
repodrirse	30	repudra
repudrir	69	repodrido
repudrirse	69	repodrido
requebrar	verb_pres_1_sg	requiebr- like pasar
resalir	18	resaldré	30	resalga	31	resalgamos	33	resalgáis
resarcirse	30	resarza	31	resarzamos	33	resarzáis
resegar	verb_pres_1_sg	resieg- like pasar
resembrar	verb_pres_1_sg	resiembr- like pasar
resquebrar	verb_pres_1_sg	resquiebr- like pasar
restregar	verb_pres_1_sg	restrieg- like pasar
retemblar	verb_pres_1_sg	retiembl- like pasar
reunir	verb_pres_1_sg	reún- like curtir
reunirse	verb_pres_1_sg	reún- like freírse
reventar	verb_pres_1_sg	revient- like pasar
reverter	verb_pres_1_sg	reviert- like curtir
reír	16	rio	33	riais
reírse	16	reyó	30	rea	31	reamos	33	reáis	37	reyéramos	68	reyéndose
romper	69	roto
romperse	69	roto
ruar	33	rueis	56	rua
salpimentar	verb_pres_1_sg	salpimient- like pasar
sarmentar	verb_pres_1_sg	sarmient- like pasar
satisfacer	57	satisface
segar	verb_pres_1_sg	sieg- like pasar
sembrar	verb_pres_1_sg	siembr- like pasar
sementar	verb_pres_1_sg	semient- like pasar
ser	0	soy	1	somos	2	eres	4	es	5	son	6	era	12	fui	13	fuimos	16	fue	17	fueron	37	fuéramos	54	sos	57	sé	69	sido
serrar	verb_pres_1_sg	sierr- like pasar
servirse	56	servite	57	sírvete	58	sírvase	61	sírvanse
sobrepensar	verb_pres_1_sg	sobrepiens- like pasar
sobresalir	18	sobresaldré	30	sobresalga	31	sobresalgamos	33	sobresalgáis
sorregar	verb_pres_1_sg	sorrieg- like pasar
sosegar	verb_pres_1_sg	sosieg- like pasar
soterrar	verb_pres_1_sg	sotierr- like pasar
sumergirse	30	sumerja	31	sumerjamos	33	sumerjáis
tar	12	tuve	13	tuvimos	16	tuvo	17	tuvieron	30	té	33	teis	37	tuviéramos	56	ta
temblar	verb_pres_1_sg	tiembl- like pasar
tender	verb_pres_1_sg	tiend- like curtir
tener	57	ten
tentar	verb_pres_1_sg	tient- like pasar
transcender	verb_pres_1_sg	transciend- like curtir
trascender	verb_pres_1_sg	trasciend- like curtir
trasverter	verb_pres_1_sg	trasviert- like curtir
untarse	57	úntate	58	úntese	61	úntense
usarse	57	úsate	58	úsese	61	úsense
venir	57	ven
ventar	verb_pres_1_sg	vient- like pasar
ver	2	ves	3	veis	12	vi	16	vio
verse	2	ves	12	vi	16	vio	54	ves	56	mirate	57	vete
verter	verb_pres_1_sg	viert- like curtir
"#,
    ),
};
