//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`pl`, `äster- like lager`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 241 stems, 133 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"aast	pl	äster- like lager
abiturientia	pl	abiturientien- like platte
ackerboden	2	ackerboden
adstringens	pl	adstrigenzien- like platte
adventsbrauchtum	2	adventsbrauchtum
affenzirkus	2	affenzirkuses
akranius	pl	akranien- like platte
aliud	pl	alia- like platte
amt	pl	ämter- like lager
anakrusis	pl	anakrusen- like platte
angst	2	angst
antifebrile	2	antifebrile
apfelmus	pl	apfelmuse- like lager
aporem	pl	aporemata- like platte
appendix	pl	appendizes- like platte
applaus	pl	applause- like lager
aschug	pl	aschughen- like platte
astralkörper	pl	astralkörperer- like lager
atlas	pl	atlanten- like platte
atze	4	atzen
augenschmaus	pl	augenschmäuse- like lager
ausgangszustand	pl	ausgangzustände- like lager
axt	2	axt
bain-marie	1	bains-marie	2	bain-marie	3	bains-marie	5	bains-marie	7	bains-marie
baiocco	pl	baiocchi- like platte
balley	pl	balleyen- like platte
bamia	pl	bamien- like platte
barbadierin	pl	bardierinnen- like platte
barotrauma	sg	barotrauma- like lager
bauamt	4	bauamte
baunzerl	3	baunzerln	4	baunzerln
bebbi	3	bebbis
beinahe-zusammenstoß	4	beinahe-zusammenstoßes
beisaß	2	beisasses	4	beisassen
belagerungszustand	pl	belagerungzustände- like lager
bestimmungswort	pl	bestimmungwörter- like lager
betondamm	5	betondämme	7	betondämmen
beutelbuch	4	beutelbuche
bey	pl	beye- like lager
biennium	pl	biennien- like platte
bigfoot	pl	bigfeet- like platte
bikini	5	bikinis
biorhythmus	pl	biohythmen- like platte
birchermus	pl	birchermuse- like lager
birnenmus	pl	birnenmuse- like lager
blattlaus	pl	blattläuse- like lager
bluterguß	2	blutergüsse
blutritt	7	blutritten
bootsrumpf	4	bootsrumpfe
brač	pl	bračevi- like platte
bwl-justus	5	bwl-justusen
böse	2	bösen
bücherlaus	pl	bücherläuse- like lager
carboxy	pl	carboxye- like lager
chammer	pl	chamaurem- like platte
chapiteau	pl	chapiteaux- like platte
cheder	pl	chadarim- like platte
chemostat	2	chemostates
chianti	5	chiantis
chilbi	pl	chilbenen- like platte
commenthurey	pl	commenthureyen- like platte
comthurey	pl	comthureyen- like platte
curcuma	pl	curkumen- like platte
daina	pl	dainos- like platte
darmgeräusche	2	darmgeräuschees
dars	pl	durus- like platte
dexiosis	pl	dexioseis- like platte
dezennium	pl	dezennien- like platte
die	pl	dice- like platte
dipsomane	2	dipsomanen
dualis	pl	duale- like lager
dysakusis	sg	dysakusis- like platte
döneken	2	döneken
dönneken	2	dönneken
dötzchen	pl	dötchen- like platte
dōjinshi	3	dōjinshis
einlaß	2	einlasses
einsasse	6	einsassen
elefantenlaus	pl	elefantenläuse- like lager
elephantenlaus	pl	elephantenläuse- like lager
eloah	pl	elohim- like platte
empfangsherr	2	empfangsherrn
epiphania	pl	epiphanien- like platte
erasmus	5	erasmusse
erdnussmus	pl	erdnussmuse- like lager
erhaltungszustand	pl	erhaltungzustände- like lager
euphonium	pl	euphonien- like platte
exerzitium	pl	exerzitien- like platte
eyrir	pl	aurar- like platte
faber	pl	fabri- like platte
fabliau	pl	fabliaux- like platte
fakultas	pl	fakultäten- like platte
falasche	pl	falascha- like platte
falaschin	pl	falascha- like platte
femur	pl	femora- like platte
festschmaus	pl	festschmäuse- like lager
fidibus	2	fidibusses
filzlaus	pl	filzläuse- like lager
fitna	pl	fitan- like platte
flussmuschel	4	flussmuscheln
fruchtmus	pl	fruchtmuse- like lager
fussnotenapparat	pl	fussnotennapparate- like lager
fußgestell	7	fußgestellen
fylgja	pl	fylgjur- like platte
gansert	1	gansert
gefolgsfrau	pl	gefolgs- like landsmann
genieoffizier	4	genieoffiziere
genius	pl	genien- like platte
glacé	pl	glacen- like platte	2	glacen
gley	pl	gleye- like lager
goi	pl	gojim- like platte
gravida	pl	gravidae- like platte
gray	2	grayes
grufti	5	gruftis
grus	pl	gruse- like lager
gubernium	pl	gubernien- like platte
gummi	5	gummis
gynostemium	pl	gynostemien- like platte
harmonium	pl	harmonien- like platte
hauß	pl	häuser- like lager	2	hauses	4	hause
heringschmaus	pl	heringschmäuse- like lager
heringsschmaus	pl	heringsschmäuse- like lager
hondsschwanz	2	hondsschwanzes
hrywnja	pl	hrywni- like platte
hws-trauma	0	hws-trauma	2	hws-traumas	4	hws-trauma	6	hws-trauma
hörgenuss	5	hörgenüsse
idealstadt	5	idealstädte
infus	pl	infuse- like lager
ingenium	pl	ingenien- like platte
interkolumnium	pl	interkolumnien- like platte
interlunium	pl	interlunien- like platte
internuntius	pl	internuntien- like platte
interstitium	pl	interstitien- like platte
inuk	pl	inuit- like platte
jahrzwanzigt	6	jahrzwanzigten	7	jahrzwanzigten
juni	5	junis
justitium	pl	justitien- like platte
kanonikus	pl	kanoniker- like lager
karpfenlaus	pl	karpfenläuse- like lager
kartoffelmus	pl	kartoffelmuse- like lager
katoforite	pl	katforiten- like platte
kaugummi	5	kaugummis
kehillah	pl	kehillot- like platte
kernel	5	kerneln
kilbi	pl	kilbenen- like platte
kindchen	pl	kinderchen- like platte
kindheitstrauma	sg	kindheitstrauma- like lager
kindlein	pl	kinderlein- like platte
kirmes	pl	kirmessen- like platte
klaus	pl	klausen- like platte
kodex	2	kodexes
koine	pl	koinai- like platte
kondominium	pl	kondominien- like platte
konsortium	pl	konsortien- like platte
koog	sg	koog- like lager
kopflaus	pl	kopfläuse- like lager
kothsaß	sg	kothsass- like pilot	0	kothsaß
kraken	2	kraken-s
kranium	pl	kranien- like platte
kriegstrauma	sg	kriegstrauma- like lager
krimi	5	krimis
kurkuma	sg	kurkuma- like platte
künsteley	pl	künsteleyen- like platte
kürbismus	pl	kürbismuse- like lager
land-commenthurey	1	land-commenthureyen	3	land-commenthureyen	5	land-commenthureyen	7	land-commenthureyen
landcomthurey	pl	landcomthureyen- like platte
laus	pl	läuse- like lager
leichenschmaus	pl	leichenschmäuse- like lager
logion	2	logion
macadamia	pl	macadamien- like platte
macehualli	pl	macehualtin- like platte
madame	pl	mesdames- like platte
mademoiselle	pl	mesdemoiselles- like platte
magenulkus	pl	magenulzera- like platte
mainman	pl	mainmanne- like platte
malecón	pl	malecones- like platte
mamma	pl	mammae- like platte
mariachi	5	mariachin
maus	pl	mäuse- like lager
mauß	pl	mäuse- like lager
meningitis	pl	meningitden- like platte
miß	1	misses	3	misses	5	misses	7	misses
mohel	pl	mohalim- like platte
mola	pl	molakana- like platte
monsieur	pl	messieurs- like platte
mottenschildlaus	pl	mottenschildläuse- like lager
mowl	pl	mäuler- like lager
mudjahed	pl	mudjaheddin- like platte
mudschahed	pl	mudschaheddin- like platte
mudschahid	pl	mudschahidin- like platte
mudschahida	pl	mudschahidat- like platte
mus	pl	muse- like lager
mutti	5	muttis
myonium	pl	myonien- like platte
neurocranium	pl	neurocranien- like platte
nikolaus	pl	nikolause- like lager
nuntius	pl	nuntien- like platte
obazda	sg	obazd- like pilot	0	obazda
ofen	pl	öfen- like platte
ohrenschmaus	pl	ohrenschmäuse- like lager
oktopus	pl	oktopoden- like platte
omuramba	pl	omiramba- like platte
ossobuco	pl	ossibuci- like platte
osterbrauchtum	2	osterbrauchtum
panaritium	pl	panaritien- like platte
pandämonium	pl	pandämonien- like platte
pankreas	pl	pankreaten- like platte
panz	2	panz
patrimonium	pl	patrimonien- like platte
patrozinium	pl	patrozinien- like platte
pelagos	pl	pelagien- like platte
penny	pl	pence- like lager
periplus	pl	periploi- like platte
pescher	pl	pescharim- like platte
pfandgeld	pl	pfandhgelder- like lager
pflanzensame	4	pflanzensame
pflaumenmus	pl	pflaumenmuse- like lager
pflegefachmann	2	pflegefachmann
phantasiespaziergang	5	phantasiespaziergänge
phelonium	pl	phelonien- like platte
pinax	pl	pinakes- like platte
pluraletantum	pl	pluraliatantum- like platte
pochtecatl	pl	pochteca- like platte
polis	pl	poleis- like platte
polytrauma	sg	polytrauma- like lager
portfolioumsatz	2	portfolioumsatzes
praeantepaenultima	pl	praeantepaenultimae- like lager
prestling	3	prestlinge
prinzeps	pl	prinzipes- like platte
proszenium	pl	proszenien- like platte
proömium	pl	proömien- like platte
präputium	pl	präputien- like platte
präses	pl	präsides- like platte
pulcinella	sg	pulcinella- like lager
pulpa	pl	pulpae- like platte
punching-ball	3	punching-bälle
punchingball	3	punchingbälle
pus	pl	pura- like platte
qark	pl	qarqe- like lager
qindar	pl	qindarka- like platte
quinquennium	pl	quinquennien- like platte
radiergummi	5	radiergummis
radix	pl	radizes- like platte
reat	3	reaten
reblaus	pl	rebläuse- like lager
reichsführer-ss	1	reichsführer-ss	3	reichsführer-ss	5	reichsführern-ss	7	reichsführer-ss
reinraum	4	reinraume
rheuma	sg	rheuma- like lager
richtschmaus	pl	richtschmäuse- like lager
ringstraße	pl	ringstraße-n- like platte
romni	pl	romnija- like platte
rubberband	3	rubberbänder
röhrenblattlaus	pl	röhrenblattläuse- like lager
samichlaus	pl	samichläuse- like lager
sannyasi	pl	sannyasin- like platte
sanyasi	pl	sanyasin- like platte
sashimi	5	sashimis
sauf-conduit	1	sauf-conduits	4	sauf-conduits	5	sauf-conduits
saufaus	pl	saufause- like lager
schade	pl	schäden- like platte
schas	3	schases
schaumgummi	5	schaumgummis
scherbett	3	scherbetts
schildlaus	pl	schildläuse- like lager
schleudertrauma	sg	schleudertrauma- like lager
schmaus	pl	schmäuse- like lager
schofar	pl	schofaroth- like platte
schokoladennikolaus	pl	schokoladennikoläuse- like lager
schokonikolaus	pl	schokonikolause- like lager
schusterbub	2	schusterbubs
schädeltrauma	sg	schädeltrauma- like lager
scrutinium	pl	scrutinien- like platte
seegfrörni	pl	seegfrörnen- like platte
septennium	pl	septennien- like platte
serviceweg	2	servicewegen
sesammus	pl	sesammuse- like lager
siedlungsraum	4	siedlungsraume
silentium	pl	silentien- like platte
silvesterklaus	pl	silvesterkläuse- like lager
singularetantum	pl	singulariatantum- like platte
skene	pl	skenai- like platte
solstitium	pl	solstitien- like platte
spannungszustand	pl	spannungzustände- like lager
spasti	5	spastis
spatium	pl	spatien- like platte
spirans	pl	spiranten- like platte
sporn	2	sporns
staatsbauamt	4	staatsbauamte
steinlaus	pl	steinläuse- like lager
strafjustizakt	2	strafjustizakten
struma	sg	struma- like platte
städtetag	3	städtetag
sukka	pl	sukkoth- like platte
suser	7	susern
syncytium	pl	syncytien- like platte
synzytium	pl	synzytien- like platte
talib	pl	taliban- like platte
targi	pl	tuareg- like platte
taschengrus	pl	taschengruse- like lager
tendo	sg	tendo- like lager
tertia	pl	tertien- like platte
tomatenstock	5	tomatenstöcke	7	tomatenstöcken
trautonium	pl	trautonien- like platte
triennium	pl	triennien- like platte
trigraph	2	trigraphs
tubel	pl	tuble- like platte
tuberositas	pl	tuberositae- like platte
tupperparty	2	tupperparty
ulkus	pl	ulzera- like platte
unterbeschäftigung	pl	unterbeschäftigungsg- like platte
venustransit	4	venustransite
verbraucherpreisindex	2	verbraucherpreisindexes
vertrauensfrau	pl	vertrauens- like landsmann
verwaltungsrat	2	verwaltungsräte
vinophiler	pl	vinophilen- like platte	2	vinophilen
viscerocranium	pl	viscerocranien- like platte
völva	pl	völvur- like platte
wapiti	5	wapitis
waqf	pl	awqaf- like platte
weinmus	pl	weinmuse- like lager
wellingtonia	pl	wellingtonien- like platte
weltneurose	6	weltneurosen
werschok	pl	werschki- like platte
wimpernschlagfinale	pl	wimpernschlagfinals- like platte
winterlauf	3	winterläufen
wolllaus	pl	wollläuse- like lager
wortatlas	pl	wortatlanten- like platte
zahlungskonto	pl	zahlungkonten- like platte
zamia	pl	zamien- like platte
zoni	5	zonis
zucchini	5	zucchinis
zystitis	pl	zystiden- like platte
ß	pl	ß- like platte	sg	ß- like platte	0	ß	1	ß	2	ß	3	ß	4	ß	5	ß	6	ß	7	ß
ås	pl	åsar- like platte
önophiler	pl	önophilen- like platte	2	önophilen
"#,
    ),
};
