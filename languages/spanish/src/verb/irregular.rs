//! What no conjugation gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`verb_pres_1_sg`, `abield- like echar`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 103 stems, 308 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"abeldar	verb_pres_1_sg	abield- like echar
aborrascarse	57	aborráscate	58	aborrásquese	61	aborrásquense
acender	30	acienda
acertar	verb_pres_1_sg	aciert- like echar
acrecentar	verb_pres_1_sg	acrecient- like echar
adestrar	verb_pres_1_sg	adiestr- like echar
ahincar	verb_pres_1_sg	ahínc- like echar
alentar	verb_pres_1_sg	alient- like echar
almorçar	0	almuerço	2	almuerças	4	almuerça	5	almuerçan	12	almorcé	30	almuerce	31	almorcemos	33	almorcéis	57	almuerça
aneblar	verb_pres_1_sg	aniebl- like echar
apacentar	verb_pres_1_sg	apacient- like echar
aplegar	verb_pres_1_sg	aplieg- like echar
apretar	verb_pres_1_sg	apriet- like echar
apuñuscarse	57	apuñúscate	58	apuñúsquese	61	apuñúsquense
arrendar	verb_pres_1_sg	arriend- like echar
ascender	30	ascienda
asentar	verb_pres_1_sg	asient- like echar
aserrar	verb_pres_1_sg	asierr- like echar
asir	18	asiré	57	ase
atender	30	atienda
aterrar	verb_pres_1_sg	atierr- like echar
atestar	verb_pres_1_sg	atiest- like echar
atravesar	verb_pres_1_sg	atravies- like echar
autoabastecerse	30	autoabastezca	31	autoabastezcamos	33	autoabastezcáis	57	autoabastécete	58	autoabastézcase	59	autoabastezcámonos	61	autoabastézcanse
autoaislarse	verb_pres_1_sg	autoaísl- like echar	57	autoaíslate	58	autoaíslese	61	autoaíslense
autoconvocarse	57	autoconvócate	58	autoconvóquese	61	autoconvóquense
autocorregirse	30	autocorrija	31	autocorrijamos	33	autocorrijáis	57	autocorrígete	58	autocorríjase	59	autocorrijámonos	61	autocorríjanse
autodefenderse	30	autodefienda	57	autodefiéndete	58	autodefiéndase	61	autodefiéndanse
autodescribirse	69	autodescrito
autodisolverse	30	autodisuelva	57	autodisuélvete	58	autodisuélvase	61	autodisuélvanse	69	autodisuelto
autoelegirse	30	autoelija	31	autoelijamos	33	autoelijáis	57	autoelígete	58	autoelíjase	59	autoelijámonos	61	autoelíjanse
autoevaluarse	verb_pres_1_sg	autoevalú- like echar	57	autoevalúate	58	autoevalúese	61	autoevalúense
autoexigirse	30	autoexija	31	autoexijamos	33	autoexijáis	57	autoexígete	58	autoexíjase	59	autoexijámonos	61	autoexíjanse
autogobernarse	verb_pres_1_sg	autogobiern- like echar	57	autogobiérnate	58	autogobiérnese	61	autogobiérnense
autoprotegerse	30	autoproteja	31	autoprotejamos	33	autoprotejáis	57	autoprotégete	58	autoprotéjase	59	autoprotejámonos	61	autoprotéjanse	67	autoprotegerse
autoreconocerse	30	autoreconozca	31	autoreconozcamos	33	autoreconozcáis	57	autoreconócete	58	autoreconózcase	59	autoreconozcámonos	61	autoreconózcanse
autorreconocerse	30	autorreconozca	31	autorreconozcamos	33	autorreconozcáis	57	autorreconócete	58	autorreconózcase	59	autorreconozcámonos	61	autorreconózcanse
aventar	verb_pres_1_sg	avient- like echar
avergonzar	30	avergüence
beldar	verb_pres_1_sg	bield- like echar
bendecir	69	bendecido
caber	0	quepo
cabrahigar	verb_pres_1_sg	cabrahíg- like echar
calentar	verb_pres_1_sg	calient- like echar
cegar	verb_pres_1_sg	cieg- like echar
cerner	30	cierna
cerrar	verb_pres_1_sg	cierr- like echar
cimentar	verb_pres_1_sg	cimient- like echar
cogobernar	verb_pres_1_sg	cogobiern- like echar
cohibir	30	cohíba
comenzar	30	comience
concertar	verb_pres_1_sg	conciert- like echar
confesar	verb_pres_1_sg	confies- like echar
contrahacer	12	contrahíce	16	contrahízo
corroer	55	corroyás
dar	2	das	3	dais	4	da	5	dan	12	di	13	dimos	16	dio	17	dieron	30	dé	32	des	33	deis	35	den	37	diéramos	57	da	61	den	62	des	66	den
decir	57	di
defender	30	defienda
dehender	30	dehienda
denegar	verb_pres_1_sg	denieg- like echar
dentar	verb_pres_1_sg	dient- like echar
derromper	69	derroto
desasir	18	desasiré	57	desase
desatentar	verb_pres_1_sg	desatient- like echar
descender	30	descienda
descocarse	57	descócate	58	descóquese	61	descóquense
descomedirse	30	descomida	57	descomídete	58	descomídase	61	descomídanse
desdar	12	desdí	13	desdimos	16	desdió	17	desdieron	30	desdé	37	desdiéramos
desencontrarse	verb_pres_1_sg	desencuentr- like echar	57	desencuéntrate	58	desencuéntrese	61	desencuéntrense
desentenderse	30	desentienda	57	desentiéndete	58	desentiéndase	61	desentiéndanse
desforzarse	12	desforcé	30	desfuerce	31	desforcemos	33	desforcéis	57	desfuérzate	58	desfuércese	59	desforcémonos	61	desfuércense
deshelar	verb_pres_1_sg	deshiel- like echar
desmedirse	30	desmida	57	desmídete	58	desmídase	61	desmídanse
desmembrar	verb_pres_1_sg	desmiembr- like echar
desosar	verb_pres_1_sg	deshues- like echar
despertar	verb_pres_1_sg	despiert- like echar
desplegar	verb_pres_1_sg	desplieg- like echar
desterrar	verb_pres_1_sg	destierr- like echar
destoserse	57	destósete	58	destósase	61	destósanse
desvaír	2	desvaes	30	desvaya	31	desvayamos	33	desvayáis
desventar	verb_pres_1_sg	desvient- like echar
discerner	30	discierna
dispertar	verb_pres_1_sg	dispiert- like echar
distinguir	30	distinga	31	distingamos	33	distingáis
emparentar	verb_pres_1_sg	emparient- like echar
empedrar	verb_pres_1_sg	empiedr- like echar
enamoriscarse	57	enamoríscate	58	enamorísquese	61	enamorísquense
encender	30	encienda
encerrar	verb_pres_1_sg	encierr- like echar
encomendar	verb_pres_1_sg	encomiend- like echar
encomenzar	30	encomience
enlenzar	30	enlience
enmendar	verb_pres_1_sg	enmiend- like echar
enmerdar	verb_pres_1_sg	enmierd- like echar
ensangrentar	verb_pres_1_sg	ensangrient- like echar
entender	30	entienda
entercarse	57	entércate	58	entérquese	61	entérquense
enterrar	verb_pres_1_sg	entierr- like echar
entredormirse	16	entredurmió	30	entreduerma	31	entredurmamos	33	entredurmáis	37	entredurmiéramos	57	entreduérmete	58	entreduérmase	59	entredurmámonos	61	entreduérmanse	68	entredurmiéndose
envergonzar	30	envergüence
ercer	30	yerza
erguir	16	irguió	30	irga	31	irgamos	33	irgáis	37	irguiéramos	55	yergás	68	irguiendo
errar	verb_pres_1_sg	yerr- like echar
escabullirse	16	escabulló	37	escabulléramos	68	escabulléndose
escarmentar	verb_pres_1_sg	escarmient- like echar
estar	30	esté
estender	30	estienda
estregar	verb_pres_1_sg	estrieg- like echar
extender	30	extienda
extinguir	30	extinga	31	extingamos	33	extingáis
far	3	fais	12	fe	16	fo	33	feis
ferrar	verb_pres_1_sg	fierr- like echar
fregar	verb_pres_1_sg	frieg- like echar
freír	16	frio	33	friais
gobernar	verb_pres_1_sg	gobiern- like echar
gubernar	verb_pres_1_sg	gubiern- like echar
haber	0	he	1	hemos	12	hube	13	hubimos	16	hubo	17	hubieron	30	haya	31	hayamos	33	hayáis	37	hubiéramos	57	habe
hacendar	verb_pres_1_sg	haciend- like echar
heder	30	hieda
helar	verb_pres_1_sg	hiel- like echar
hender	30	hienda
her	3	heis	12	hi	16	hio	33	hais
herbar	verb_pres_1_sg	hierb- like echar
herrar	verb_pres_1_sg	hierr- like echar
herventar	verb_pres_1_sg	hervient- like echar
herver	30	hierva
incensar	verb_pres_1_sg	inciens- like echar
intender	30	intienda
invernar	verb_pres_1_sg	inviern- like echar
jeder	30	jieda
jerber	30	jierba
jerver	30	jierva
jier	3	jieis	13	jiímos	16	jio	33	jiais	69	jiído
kgar	3	kgais	12	kgue	16	kgo	33	kgueis
maldecir	69	maldecido
manifestar	verb_pres_1_sg	manifiest- like echar
melar	verb_pres_1_sg	miel- like echar
mentar	verb_pres_1_sg	mient- like echar
merendar	verb_pres_1_sg	meriend- like echar
miar	3	miais	12	mie	16	mio	33	mieis
negar	verb_pres_1_sg	nieg- like echar
nevar	verb_pres_1_sg	niev- like echar
oler	30	huela
pensar	verb_pres_1_sg	piens- like echar
perder	30	pierda
plegar	verb_pres_1_sg	plieg- like echar
poder	12	pude	13	pudimos	16	pudo	18	podré	30	pueda	37	pudiéramos	68	pudiendo
poner	57	pon
prohibir	30	prohíba
proveer	69	provisto
pudrir	69	podrido
quebrar	verb_pres_1_sg	quiebr- like echar
raer	55	rayás
reasentar	verb_pres_1_sg	reasient- like echar
recentar	verb_pres_1_sg	recient- like echar
recomendar	verb_pres_1_sg	recomiend- like echar
recomenzar	30	recomience
redecir	57	redí
reencender	30	reencienda
reenterrar	verb_pres_1_sg	reentierr- like echar
reerguir	30	reírga	31	reirgamos	33	reirgáis
refregar	verb_pres_1_sg	refrieg- like echar
regar	verb_pres_1_sg	rieg- like echar
regimentar	verb_pres_1_sg	regimient- like echar
regobernar	verb_pres_1_sg	regobiern- like echar
rehacer	12	rehíce	16	rehízo
rehuir	30	rehúya
rehundir	30	rehúnda
remendar	verb_pres_1_sg	remiend- like echar
renegar	verb_pres_1_sg	renieg- like echar
repensar	verb_pres_1_sg	repiens- like echar
replegar	verb_pres_1_sg	replieg- like echar
requebrar	verb_pres_1_sg	requiebr- like echar
resembrar	verb_pres_1_sg	resiembr- like echar
resfriarse	verb_pres_1_sg	resfrí- like echar	57	resfríate	58	resfríese	61	resfríense
restregar	verb_pres_1_sg	restrieg- like echar
retemblar	verb_pres_1_sg	retiembl- like echar
reunir	30	reúna
reventar	verb_pres_1_sg	revient- like echar
reír	16	rio	33	riais
roer	55	royás
romper	69	roto
ruar	33	rueis	56	rua
salpimentar	verb_pres_1_sg	salpimient- like echar
sarmentar	verb_pres_1_sg	sarmient- like echar
satisfacer	57	satisface
segar	verb_pres_1_sg	sieg- like echar
sembrar	verb_pres_1_sg	siembr- like echar
sementar	verb_pres_1_sg	semient- like echar
sentar	verb_pres_1_sg	sient- like echar
ser	0	soy	1	somos	2	eres	4	es	5	son	6	era	7	éramos	12	fui	13	fuimos	16	fue	17	fueron	37	fuéramos	54	sos	57	sé	69	sido
serrar	verb_pres_1_sg	sierr- like echar
sosegar	verb_pres_1_sg	sosieg- like echar
soterrar	verb_pres_1_sg	sotierr- like echar
temblar	verb_pres_1_sg	tiembl- like echar
tender	30	tienda
tener	57	ten
tentar	verb_pres_1_sg	tient- like echar
transcender	30	transcienda
trascender	30	trascienda
travesar	verb_pres_1_sg	travies- like echar
venir	57	ven
ventar	verb_pres_1_sg	vient- like echar
ver	2	ves	3	veis	12	vi	16	vio
verter	30	vierta
"#,
    ),
};
